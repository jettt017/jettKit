use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use image::codecs::jpeg::JpegEncoder;
use image::{GenericImageView, Rgb, RgbImage};
use jettkit_lib::engines::pdf::{
    clear_pdf_thumbnail_cache, compress_pdf, get_pdf_capabilities, inspect_pdf, merge_pdfs,
    pdf_thumbnail_cache_stats, pdf_to_images, render_pdf_thumbnail, reorder_pdf, rotate_pdf,
    split_pdf, PdfCompressOptions, PdfCompressionPreset, PdfEngineError, PdfImageFormat,
    PdfMergeOptions, PdfReorderOptions, PdfRotateOptions, PdfSplitMode, PdfSplitOptions,
    PdfToImagesOptions,
};
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, Stream, StringFormat};
use tempfile::tempdir;

fn assert_image_valid_and_non_blank(path: &Path, expected_format: image::ImageFormat) -> (u32, u32) {
    let bytes = fs::read(path).expect("read rendered image");
    assert!(!bytes.is_empty(), "rendered image should not be empty");
    let guessed = image::guess_format(&bytes).expect("guess image format");
    assert_eq!(guessed, expected_format, "image format mismatch for {:?}", path);
    let img = image::load_from_memory(&bytes).expect("decode rendered image");
    let (w, h) = img.dimensions();
    assert!(w > 0 && h > 0, "image dimensions must be positive");

    // Verify image is not completely uniform/blank (has visual content)
    let rgb = img.to_rgb8();
    let first = rgb.get_pixel(0, 0);
    let has_variation = rgb.pixels().any(|p| p != first);
    assert!(
        has_variation,
        "rendered image {:?} appears completely blank/uniform",
        path
    );
    (w, h)
}

/// (a) 120-page report PDF with headings, body text, hyperlinks, and bookmarks
fn create_report_120p_pdf(path: &Path) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    let mut page_ids = Vec::with_capacity(120);
    for idx in 1..=120 {
        let content_str = format!(
            "BT /F1 18 Tf 72 740 Td (Annual Technical Report - Chapter {}) Tj /F1 11 Tf 0 -28 Td (Page {} of 120: JettKit Phase 4.6 Real-World PDFium Audit & Benchmark.) Tj 0 -18 Td (Selectable text integrity check token: REPORT_PAGE_{:03}) Tj ET 0.2 0.4 0.8 rg 72 650 468 4 re f",
            (idx - 1) / 10 + 1,
            idx,
            idx
        );
        let content_id = doc.add_object(Stream::new(dictionary! {}, content_str.into_bytes()));

        // Add a clickable URI hyperlink annotation on every 10th page (12 links total)
        let mut page_dict = dictionary! {
            "Type" => "Page",
            "Parent" => Object::Reference(pages_id),
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
            "Resources" => dictionary! {
                "Font" => dictionary! {
                    "F1" => Object::Reference(font_id),
                },
            },
            "Contents" => Object::Reference(content_id),
        };

        if idx % 10 == 1 {
            let action_id = doc.add_object(dictionary! {
                "Type" => "Action",
                "S" => "URI",
                "URI" => Object::String(
                    format!("https://example.com/report/page/{}", idx).into_bytes(),
                    StringFormat::Literal,
                ),
            });
            let annot_id = doc.add_object(dictionary! {
                "Type" => "Annot",
                "Subtype" => "Link",
                "Rect" => vec![72.into(), 660.into(), 320.into(), 680.into()],
                "Border" => vec![0.into(), 0.into(), 0.into()],
                "A" => Object::Reference(action_id),
            });
            page_dict.set("Annots", vec![Object::Reference(annot_id)]);
        }

        let page_id = doc.add_object(page_dict);
        page_ids.push(page_id);
    }

    let kids: Vec<Object> = page_ids.iter().map(|&id| Object::Reference(id)).collect();
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Count" => page_ids.len() as i64,
            "Kids" => kids,
        }),
    );

    let outlines_id = doc.add_object(dictionary! {
        "Type" => "Outlines",
        "Count" => 1,
    });
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => Object::Reference(pages_id),
        "Outlines" => Object::Reference(outlines_id),
    });
    doc.trailer.set("Root", Object::Reference(catalog_id));
    doc.save(path).expect("save report_120p.pdf");
}

/// (b) Simulated scanned PDF: 10 pages of high-res uncompressed grayscale raster images (no text layer)
fn create_scanned_pdf(path: &Path) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let img_w = 600u32;
    let img_h = 800u32;

    let mut page_ids = Vec::with_capacity(10);
    for p in 0..10u32 {
        let mut gray = Vec::with_capacity((img_w * img_h) as usize);
        for y in 0..img_h {
            for x in 0..img_w {
                // Simulate paper grain + dark horizontal text-like scan lines
                let is_line = (y % 28 >= 10 && y % 28 <= 14) && (x > 50 && x < 550);
                let val = if is_line {
                    ((x.wrapping_mul(13) ^ y.wrapping_mul(7) ^ p) % 45 + 20) as u8
                } else {
                    (242u8).saturating_sub(((x + y + p) % 12) as u8)
                };
                gray.push(val);
            }
        }
        let img_id = doc.add_object(Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Image",
                "Width" => img_w as i64,
                "Height" => img_h as i64,
                "ColorSpace" => "DeviceGray",
                "BitsPerComponent" => 8,
                "Length" => gray.len() as i64,
            },
            gray,
        ));
        let ops = vec![
            Operation::new("q", vec![]),
            Operation::new(
                "cm",
                vec![595.into(), 0.into(), 0.into(), 842.into(), 0.into(), 0.into()],
            ),
            Operation::new("Do", vec!["Im0".into()]),
            Operation::new("Q", vec![]),
        ];
        let content_id = doc.add_object(Stream::new(
            dictionary! {},
            Content { operations: ops }.encode().unwrap(),
        ));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => Object::Reference(pages_id),
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            "Resources" => dictionary! {
                "XObject" => dictionary! { "Im0" => Object::Reference(img_id) },
            },
            "Contents" => Object::Reference(content_id),
        });
        page_ids.push(page_id);
    }

    let kids: Vec<Object> = page_ids.iter().map(|&id| Object::Reference(id)).collect();
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Count" => page_ids.len() as i64,
            "Kids" => kids,
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => Object::Reference(pages_id),
    });
    doc.trailer.set("Root", Object::Reference(catalog_id));
    doc.save(path).expect("save scanned_doc.pdf");
}

/// (c) Photo-heavy PDF: 12 pages with large colorful RGB images + captions
fn create_photo_heavy_pdf(path: &Path) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let img_w = 640u32;
    let img_h = 480u32;

    let mut page_ids = Vec::with_capacity(12);
    for p in 0..12u32 {
        let mut rgb = Vec::with_capacity((img_w * img_h * 3) as usize);
        for y in 0..img_h {
            for x in 0..img_w {
                let r = (((x + p * 23) * 255) / img_w) as u8;
                let g = (((y + p * 17) * 255) / img_h) as u8;
                let b = (((x ^ y) + p * 31) & 0xFF) as u8;
                rgb.push(r);
                rgb.push(g);
                rgb.push(b);
            }
        }
        let img_id = doc.add_object(Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Image",
                "Width" => img_w as i64,
                "Height" => img_h as i64,
                "ColorSpace" => "DeviceRGB",
                "BitsPerComponent" => 8,
                "Length" => rgb.len() as i64,
            },
            rgb,
        ));
        let ops = vec![
            Operation::new("q", vec![]),
            Operation::new(
                "cm",
                vec![480.into(), 0.into(), 0.into(), 360.into(), 66.into(), 360.into()],
            ),
            Operation::new("Do", vec!["Im0".into()]),
            Operation::new("Q", vec![]),
            Operation::new("BT", vec![]),
            Operation::new("Tf", vec!["F1".into(), 12.into()]),
            Operation::new("Td", vec![66.into(), 320.into()]),
            Operation::new(
                "Tj",
                vec![Object::string_literal(format!("Photo Gallery Caption - Plate {}", p + 1))],
            ),
            Operation::new("ET", vec![]),
        ];
        let content_id = doc.add_object(Stream::new(
            dictionary! {},
            Content { operations: ops }.encode().unwrap(),
        ));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => Object::Reference(pages_id),
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
            "Resources" => dictionary! {
                "Font" => dictionary! { "F1" => Object::Reference(font_id) },
                "XObject" => dictionary! { "Im0" => Object::Reference(img_id) },
            },
            "Contents" => Object::Reference(content_id),
        });
        page_ids.push(page_id);
    }

    let kids: Vec<Object> = page_ids.iter().map(|&id| Object::Reference(id)).collect();
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Count" => page_ids.len() as i64,
            "Kids" => kids,
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => Object::Reference(pages_id),
    });
    doc.trailer.set("Root", Object::Reference(catalog_id));
    doc.save(path).expect("save photo_heavy.pdf");
}

/// (d) Tables & embedded font descriptor PDF (8 pages) with vector grid lines, text cells, and hyperlinks
fn create_tables_embedded_font_pdf(path: &Path) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();

    // Standard Helvetica for visible rendering + an embedded font descriptor object so inspect_pdf detects embedded fonts
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let font_file_stream_id = doc.add_object(Stream::new(
        dictionary! { "Length1" => 16 },
        vec![0u8, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    ));
    let font_desc_id = doc.add_object(dictionary! {
        "Type" => "FontDescriptor",
        "FontName" => "JettKitCustomSans",
        "Flags" => 32,
        "FontFile2" => Object::Reference(font_file_stream_id),
    });
    let custom_font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "TrueType",
        "BaseFont" => "JettKitCustomSans",
        "FontDescriptor" => Object::Reference(font_desc_id),
    });

    let mut page_ids = Vec::with_capacity(8);
    for p in 1..=8 {
        // Draw a 4-row x 3-col vector table + text cells
        let mut content = String::from("0.15 0.15 0.15 RG 1 w ");
        for r in 0..=4 {
            let y = 700 - r * 30;
            content.push_str(&format!("72 {} m 540 {} l S ", y, y));
        }
        for c in [72, 228, 384, 540] {
            content.push_str(&format!("{} 700 m {} 580 l S ", c, c));
        }
        content.push_str(&format!(
            "BT /F1 12 Tf 80 715 Td (Financial Table - Sheet {}) Tj ",
            p
        ));
        for r in 0..4 {
            let y = 680 - r * 30;
            content.push_str(&format!(
                "1 0 0 1 80 {} Tm (Item {}-{}) Tj 1 0 0 1 236 {} Tm (Metric {}) Tj 1 0 0 1 392 {} Tm ($ {}.00) Tj ",
                y, p, r + 1, y, r + 1, y, (p * 100 + r * 25)
            ));
        }
        content.push_str("ET");

        let content_id = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
        let action_id = doc.add_object(dictionary! {
            "Type" => "Action",
            "S" => "URI",
            "URI" => Object::String(
                format!("https://example.com/tables/sheet/{}", p).into_bytes(),
                StringFormat::Literal,
            ),
        });
        let annot_id = doc.add_object(dictionary! {
            "Type" => "Annot",
            "Subtype" => "Link",
            "Rect" => vec![72.into(), 710.into(), 260.into(), 730.into()],
            "A" => Object::Reference(action_id),
        });

        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => Object::Reference(pages_id),
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
            "Resources" => dictionary! {
                "Font" => dictionary! {
                    "F1" => Object::Reference(font_id),
                    "F2" => Object::Reference(custom_font_id),
                },
            },
            "Contents" => Object::Reference(content_id),
            "Annots" => vec![Object::Reference(annot_id)],
        });
        page_ids.push(page_id);
    }

    let kids: Vec<Object> = page_ids.iter().map(|&id| Object::Reference(id)).collect();
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Count" => page_ids.len() as i64,
            "Kids" => kids,
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => Object::Reference(pages_id),
    });
    doc.trailer.set("Root", Object::Reference(catalog_id));
    doc.save(path).expect("save tables_embedded_font.pdf");
}

/// (e) Already-compressed PDF: JPEG DCTDecode images + compressed streams
fn create_already_compressed_pdf(path: &Path) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    // Encode a small 320x240 JPEG at quality 45 (already heavily compressed)
    let img = RgbImage::from_fn(320, 240, |x, y| {
        Rgb([(x % 255) as u8, (y % 255) as u8, ((x + y) % 255) as u8])
    });
    let mut jpeg_buf = Vec::new();
    let mut enc = JpegEncoder::new_with_quality(&mut jpeg_buf, 45);
    enc.encode_image(&img).expect("encode jpeg");

    let img_id = doc.add_object(Stream::new(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Image",
            "Width" => 320,
            "Height" => 240,
            "ColorSpace" => "DeviceRGB",
            "BitsPerComponent" => 8,
            "Filter" => "DCTDecode",
            "Length" => jpeg_buf.len() as i64,
        },
        jpeg_buf,
    ));

    let mut page_ids = Vec::with_capacity(4);
    for p in 1..=4 {
        let ops = vec![
            Operation::new("q", vec![]),
            Operation::new(
                "cm",
                vec![320.into(), 0.into(), 0.into(), 240.into(), 146.into(), 420.into()],
            ),
            Operation::new("Do", vec!["Im0".into()]),
            Operation::new("Q", vec![]),
            Operation::new("BT", vec![]),
            Operation::new("Tf", vec!["F1".into(), 12.into()]),
            Operation::new("Td", vec![146.into(), 380.into()]),
            Operation::new(
                "Tj",
                vec![Object::string_literal(format!("Pre-compressed Page {}", p))],
            ),
            Operation::new("ET", vec![]),
        ];
        let content_id = doc.add_object(Stream::new(
            dictionary! {},
            Content { operations: ops }.encode().unwrap(),
        ));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => Object::Reference(pages_id),
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
            "Resources" => dictionary! {
                "Font" => dictionary! { "F1" => Object::Reference(font_id) },
                "XObject" => dictionary! { "Im0" => Object::Reference(img_id) },
            },
            "Contents" => Object::Reference(content_id),
        });
        page_ids.push(page_id);
    }

    let kids: Vec<Object> = page_ids.iter().map(|&id| Object::Reference(id)).collect();
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Count" => page_ids.len() as i64,
            "Kids" => kids,
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => Object::Reference(pages_id),
    });
    doc.trailer.set("Root", Object::Reference(catalog_id));
    doc.compress();
    doc.save(path).expect("save already_compressed.pdf");
}

#[test]
#[ignore]
fn audit_phase4_6_real_pdfium_rendering_and_cancellation() {
    let caps = get_pdf_capabilities();
    assert!(
        caps.pdfium_available,
        "Phase 4.6 audit REQUIRES active pdfium.dll! Set PDFIUM_PATH=D:\\tools\\pdfium\\pdfium.dll. Notes: {}",
        caps.notes
    );
    println!(
        "[AUDIT] PDFium ACTIVE: path={:?}, notes={}",
        caps.pdfium_path, caps.notes
    );

    let tmp = tempdir().expect("tempdir");
    let pdf_path = tmp.path().join("render_audit_10p.pdf");
    create_photo_heavy_pdf(&pdf_path);
    let out_dir = tmp.path().join("out");
    fs::create_dir_all(&out_dir).unwrap();

    // 1. Thumbnail (240px) + Zoom preview (1024px) + Lazy LRU cache
    clear_pdf_thumbnail_cache();
    assert_eq!(pdf_thumbnail_cache_stats(), (0, 0));

    let t0 = Instant::now();
    let thumb1 = render_pdf_thumbnail(&pdf_path, 1, 240).expect("render thumb 240px");
    let thumb1_ms = t0.elapsed().as_millis();
    assert!(!thumb1.cache_hit);
    assert!(thumb1.width_px <= 240 && thumb1.width_px > 100);
    assert!(!thumb1.bytes.is_empty());
    let thumb_img = image::load_from_memory(&thumb1.bytes).expect("decode thumb png");
    assert_eq!(thumb_img.dimensions(), (thumb1.width_px, thumb1.height_px));

    let t1 = Instant::now();
    let thumb1_cached = render_pdf_thumbnail(&pdf_path, 1, 240).expect("render thumb cached");
    let thumb1_cached_ms = t1.elapsed().as_millis();
    assert!(thumb1_cached.cache_hit);
    assert_eq!(thumb1_cached.bytes.len(), thumb1.bytes.len());

    // Zoom preview (1024px)
    let zoom = render_pdf_thumbnail(&pdf_path, 1, 1024).expect("render zoom 1024px");
    assert!(!zoom.cache_hit);
    assert!(zoom.width_px > thumb1.width_px, "Zoom preview must be larger than thumbnail");
    let (entries, cache_bytes) = pdf_thumbnail_cache_stats();
    assert_eq!(entries, 2);
    assert!(cache_bytes > 0);
    println!(
        "[AUDIT] THUMBNAIL & ZOOM: thumb={}x{} ({} B, {} ms, cached={} ms) | zoom={}x{} ({} B) | cache=({} entries, {} B)",
        thumb1.width_px,
        thumb1.height_px,
        thumb1.bytes.len(),
        thumb1_ms,
        thumb1_cached_ms,
        zoom.width_px,
        zoom.height_px,
        zoom.bytes.len(),
        entries,
        cache_bytes
    );

    // 2. PDF to PNG / JPEG / WebP
    let cancel = AtomicBool::new(false);
    for (fmt, img_fmt, label) in [
        (PdfImageFormat::Png, image::ImageFormat::Png, "PNG"),
        (PdfImageFormat::Jpeg, image::ImageFormat::Jpeg, "JPEG"),
        (PdfImageFormat::Webp, image::ImageFormat::WebP, "WebP"),
    ] {
        let fmt_dir = out_dir.join(label);
        fs::create_dir_all(&fmt_dir).unwrap();
        let t_fmt = Instant::now();
        let res = pdf_to_images(
            &pdf_path,
            &PdfToImagesOptions {
                format: fmt,
                dpi: 150,
                quality: 85,
                page_ranges: Some("1-2".to_string()),
                output_dir: fmt_dir.to_string_lossy().to_string(),
                output_prefix: Some(label.to_lowercase()),
            },
            &format!("audit-{}", label),
            &cancel,
            |_, _| {},
        )
        .expect("pdf_to_images format test");
        assert_eq!(res.outputs.len(), 2);
        let (w, h) = assert_image_valid_and_non_blank(&res.outputs[0].output_path, img_fmt);
        println!(
            "[AUDIT] PDF->{} (150 DPI, 2p): {} ms, {}x{}, total={} bytes",
            label,
            t_fmt.elapsed().as_millis(),
            w,
            h,
            res.total_bytes
        );
    }

    // 3. Export DPI 72 / 150 / 300 scaling verification
    let mut dpi_dims = Vec::new();
    for dpi in [72u32, 150u32, 300u32] {
        let dpi_dir = out_dir.join(format!("dpi_{}", dpi));
        fs::create_dir_all(&dpi_dir).unwrap();
        let t_dpi = Instant::now();
        let res = pdf_to_images(
            &pdf_path,
            &PdfToImagesOptions {
                format: PdfImageFormat::Png,
                dpi,
                quality: 85,
                page_ranges: Some("1".to_string()),
                output_dir: dpi_dir.to_string_lossy().to_string(),
                output_prefix: Some(format!("p_dpi{}", dpi)),
            },
            &format!("audit-dpi-{}", dpi),
            &cancel,
            |_, _| {},
        )
        .expect("pdf_to_images dpi test");
        assert_eq!(res.outputs.len(), 1);
        let (w, h) = assert_image_valid_and_non_blank(&res.outputs[0].output_path, image::ImageFormat::Png);
        dpi_dims.push((dpi, w, h, res.total_bytes, t_dpi.elapsed().as_millis()));
    }
    assert!(dpi_dims[1].1 > dpi_dims[0].1 && dpi_dims[2].1 > dpi_dims[1].1, "DPI widths must scale: {:?}", dpi_dims);
    for (dpi, w, h, bytes, ms) in &dpi_dims {
        println!("[AUDIT] DPI {}: {}x{} px, {} bytes, {} ms", dpi, w, h, bytes, ms);
    }

    // 4. Cancellation mid-rendering
    let cancel_dir = out_dir.join("cancel_test");
    fs::create_dir_all(&cancel_dir).unwrap();
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let cancel_clone = Arc::clone(&cancel_flag);
    let cancel_res = pdf_to_images(
        &pdf_path,
        &PdfToImagesOptions {
            format: PdfImageFormat::Png,
            dpi: 150,
            quality: 85,
            page_ranges: Some("1-12".to_string()),
            output_dir: cancel_dir.to_string_lossy().to_string(),
            output_prefix: Some("cancel".to_string()),
        },
        "audit-cancel",
        &cancel_flag,
        move |done, _total| {
            if done >= 2 {
                cancel_clone.store(true, Ordering::SeqCst);
            }
        },
    );
    assert!(
        matches!(cancel_res, Err(PdfEngineError::Cancelled)),
        "Expected Cancelled error, got {:?}",
        cancel_res
    );
    let leftovers: Vec<_> = fs::read_dir(&cancel_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().contains(".jettkit-tmp-"))
        .collect();
    assert!(leftovers.is_empty(), "No .jettkit-tmp-* leftovers allowed after cancel");
    println!("[AUDIT] CANCEL MID-RENDER: clean Cancelled returned, 0 temp leftovers");
}

#[test]
#[ignore]
fn benchmark_phase4_6_five_representative_documents() {
    let caps = get_pdf_capabilities();
    assert!(caps.pdfium_available, "PDFIUM_PATH must be active for 5-doc benchmark");

    let tmp = tempdir().expect("tempdir");
    let out_dir = tmp.path().join("bench_out");
    fs::create_dir_all(&out_dir).unwrap();
    let cancel = AtomicBool::new(false);

    // --- (a) 120-page report ---
    let doc_a = tmp.path().join("a_report_120p.pdf");
    create_report_120p_pdf(&doc_a);
    let a_size = fs::metadata(&doc_a).unwrap().len();
    let a_info = inspect_pdf(&doc_a).expect("inspect doc_a");
    assert_eq!(a_info.page_count, 120);
    assert!(a_info.has_hyperlinks, "doc_a must have hyperlinks");

    let t0 = Instant::now();
    let a_comp = compress_pdf(
        &doc_a,
        &PdfCompressOptions {
            preset: PdfCompressionPreset::Balanced,
            keep_source_if_larger: true,
            output_dir: out_dir.to_string_lossy().to_string(),
            output_name: Some("a_report_120p_compressed.pdf".to_string()),
        },
        "bench-a-comp",
        &cancel,
        |_, _| {},
    )
    .expect("compress doc_a");
    let a_comp_ms = t0.elapsed().as_millis();

    // Verify selectable text, page count, hyperlinks, and PDFium render on compressed 120p report
    let a_loaded = Document::load(&a_comp.output_path).expect("lopdf load a_comp");
    assert_eq!(a_loaded.get_pages().len(), 120);
    let txt_p1 = a_loaded.extract_text(&[1]).unwrap_or_default();
    let txt_p120 = a_loaded.extract_text(&[120]).unwrap_or_default();
    assert!(txt_p1.contains("REPORT_PAGE_001"), "p1 text preserved");
    assert!(txt_p120.contains("REPORT_PAGE_120"), "p120 text preserved");
    let a_comp_info = inspect_pdf(&a_comp.output_path).expect("inspect a_comp");
    assert!(a_comp_info.has_hyperlinks, "hyperlinks preserved after compress");

    // Render pages 1, 60, 120 with PDFium to prove valid PDF + lazy rendering on 120p doc
    let t_ren = Instant::now();
    for pg in [1u32, 60u32, 120u32] {
        let th = render_pdf_thumbnail(&a_comp.output_path, pg, 240).expect("render 120p thumb");
        assert!(!th.bytes.is_empty());
    }
    let a_ren_ms = t_ren.elapsed().as_millis();

    println!(
        "[BENCH-5DOC] (a) Report 120p: in={} B -> out={} B (saved {:.2}%, {} ms) | text=OK, links=OK, PDFium 3-page render={} ms",
        a_size, a_comp.output_bytes, a_comp.savings_percent, a_comp_ms, a_ren_ms
    );

    // --- (b) Scanned PDF (10p) ---
    let doc_b = tmp.path().join("b_scanned_10p.pdf");
    create_scanned_pdf(&doc_b);
    let b_size = fs::metadata(&doc_b).unwrap().len();
    let t0 = Instant::now();
    let b_comp = compress_pdf(
        &doc_b,
        &PdfCompressOptions {
            preset: PdfCompressionPreset::High,
            keep_source_if_larger: true,
            output_dir: out_dir.to_string_lossy().to_string(),
            output_name: Some("b_scanned_10p_high.pdf".to_string()),
        },
        "bench-b-comp",
        &cancel,
        |_, _| {},
    )
    .expect("compress doc_b");
    let b_comp_ms = t0.elapsed().as_millis();
    let b_th = render_pdf_thumbnail(&b_comp.output_path, 1, 240).expect("render b_comp");
    assert!(!b_th.bytes.is_empty());
    println!(
        "[BENCH-5DOC] (b) Scanned 10p: in={} B -> out={} B (saved {:.2}%, {} ms) | PDFium render={}x{} OK",
        b_size, b_comp.output_bytes, b_comp.savings_percent, b_comp_ms, b_th.width_px, b_th.height_px
    );

    // --- (c) Photo-heavy PDF (12p) ---
    let doc_c = tmp.path().join("c_photo_heavy_12p.pdf");
    create_photo_heavy_pdf(&doc_c);
    let c_size = fs::metadata(&doc_c).unwrap().len();
    let t0 = Instant::now();
    let c_comp = compress_pdf(
        &doc_c,
        &PdfCompressOptions {
            preset: PdfCompressionPreset::Balanced,
            keep_source_if_larger: true,
            output_dir: out_dir.to_string_lossy().to_string(),
            output_name: Some("c_photo_heavy_12p_bal.pdf".to_string()),
        },
        "bench-c-comp",
        &cancel,
        |_, _| {},
    )
    .expect("compress doc_c");
    let c_comp_ms = t0.elapsed().as_millis();
    let c_th = render_pdf_thumbnail(&c_comp.output_path, 1, 240).expect("render c_comp");
    assert!(!c_th.bytes.is_empty());
    println!(
        "[BENCH-5DOC] (c) Photo-heavy 12p: in={} B -> out={} B (saved {:.2}%, {} ms) | PDFium render={}x{} OK",
        c_size, c_comp.output_bytes, c_comp.savings_percent, c_comp_ms, c_th.width_px, c_th.height_px
    );

    // --- (d) Tables & embedded font (8p) ---
    let doc_d = tmp.path().join("d_tables_font_8p.pdf");
    create_tables_embedded_font_pdf(&doc_d);
    let d_size = fs::metadata(&doc_d).unwrap().len();
    let d_info = inspect_pdf(&doc_d).expect("inspect doc_d");
    assert!(d_info.has_hyperlinks, "doc_d has hyperlinks");

    let t0 = Instant::now();
    let d_comp = compress_pdf(
        &doc_d,
        &PdfCompressOptions {
            preset: PdfCompressionPreset::Balanced,
            keep_source_if_larger: true,
            output_dir: out_dir.to_string_lossy().to_string(),
            output_name: Some("d_tables_font_8p_bal.pdf".to_string()),
        },
        "bench-d-comp",
        &cancel,
        |_, _| {},
    )
    .expect("compress doc_d");
    let d_comp_ms = t0.elapsed().as_millis();
    let d_loaded = Document::load(&d_comp.output_path).expect("load d_comp");
    assert_eq!(d_loaded.get_pages().len(), 8);
    assert!(d_loaded.extract_text(&[1]).unwrap_or_default().contains("Financial Table - Sheet 1"));
    let d_th = render_pdf_thumbnail(&d_comp.output_path, 1, 240).expect("render d_comp");
    assert!(!d_th.bytes.is_empty());

    // Also test reorder + rotate + split + merge roundtrip on doc_d
    let d_reordered = reorder_pdf(
        &d_comp.output_path,
        &PdfReorderOptions {
            page_order: vec![8, 7, 6, 5, 4, 3, 2, 1],
            output_dir: out_dir.to_string_lossy().to_string(),
            output_name: Some("d_reordered.pdf".to_string()),
        },
        "bench-d-reorder",
        &cancel,
        |_, _| {},
    )
    .expect("reorder doc_d");
    let d_re_doc = Document::load(&d_reordered.output_path).unwrap();
    assert!(d_re_doc.extract_text(&[1]).unwrap_or_default().contains("Sheet 8"));
    let d_rot = rotate_pdf(
        &d_reordered.output_path,
        &PdfRotateOptions {
            angle: 90,
            page_ranges: Some("1-2".to_string()),
            output_dir: out_dir.to_string_lossy().to_string(),
            output_name: Some("d_rot.pdf".to_string()),
        },
        "bench-d-rot",
        &cancel,
        |_, _| {},
    )
    .expect("rotate doc_d");
    let d_split = split_pdf(
        &d_rot.output_path,
        &PdfSplitOptions {
            mode: PdfSplitMode::Range,
            page_ranges: Some("1-4".to_string()),
            output_dir: out_dir.to_string_lossy().to_string(),
            output_prefix: Some("d_split".to_string()),
        },
        "bench-d-split",
        &cancel,
        |_, _| {},
    )
    .expect("split doc_d");
    let d_merged = merge_pdfs(
        &[d_split.outputs[0].output_path.clone(), d_comp.output_path.clone()],
        &PdfMergeOptions {
            output_dir: out_dir.to_string_lossy().to_string(),
            output_name: Some("d_merged_12p.pdf".to_string()),
        },
        "bench-d-merge",
        &cancel,
        |_, _| {},
    )
    .expect("merge doc_d");
    assert_eq!(d_merged.page_count, 12);

    println!(
        "[BENCH-5DOC] (d) Tables+Font 8p: in={} B -> out={} B (saved {:.2}%, {} ms) | text=OK, links=OK, reorder/rotate/split/merge=OK, PDFium={}x{} OK",
        d_size, d_comp.output_bytes, d_comp.savings_percent, d_comp_ms, d_th.width_px, d_th.height_px
    );

    // --- (e) Already-compressed PDF (4p) ---
    let doc_e = tmp.path().join("e_already_compressed_4p.pdf");
    create_already_compressed_pdf(&doc_e);
    let e_size = fs::metadata(&doc_e).unwrap().len();
    let t0 = Instant::now();
    let e_comp = compress_pdf(
        &doc_e,
        &PdfCompressOptions {
            preset: PdfCompressionPreset::Balanced,
            keep_source_if_larger: true,
            output_dir: out_dir.to_string_lossy().to_string(),
            output_name: Some("e_already_compressed_out.pdf".to_string()),
        },
        "bench-e-comp",
        &cancel,
        |_, _| {},
    )
    .expect("compress doc_e");
    let e_comp_ms = t0.elapsed().as_millis();
    assert!(
        e_comp.output_bytes <= e_size,
        "keep_source_if_larger must guarantee output <= input ({} vs {})",
        e_comp.output_bytes,
        e_size
    );
    let e_th = render_pdf_thumbnail(&e_comp.output_path, 1, 240).expect("render e_comp");
    assert!(!e_th.bytes.is_empty());
    println!(
        "[BENCH-5DOC] (e) Already-compressed 4p: in={} B -> out={} B (kept_source={}, saved {:.2}%, {} ms) | PDFium={}x{} OK",
        e_size, e_comp.output_bytes, e_comp.kept_source_copy, e_comp.savings_percent, e_comp_ms, e_th.width_px, e_th.height_px
    );
}
