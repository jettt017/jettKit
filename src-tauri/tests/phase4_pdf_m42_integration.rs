use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use image::{ImageFormat, Rgba, RgbaImage};
use jettkit_lib::engines::pdf::{
    clear_pdf_thumbnail_cache, compute_bounded_render_size, get_pdf_capabilities, images_to_pdf,
    inspect_pdf, pdf_thumbnail_cache_stats, pdf_to_images, render_pdf_thumbnail, rotate_pdf,
    ImagesToPdfOptions, PdfEngineError, PdfImageFormat, PdfPageOrientation, PdfPageSize,
    PdfRotateOptions, PdfToImagesOptions, MAX_RENDER_DIMENSION_PX, MAX_RENDER_PIXELS,
    MAX_THUMBNAIL_PIXELS, MAX_THUMBNAIL_WIDTH_PX,
};
use lopdf::{dictionary, Document, Object, Stream};
use tempfile::tempdir;

fn create_text_pdf(path: &Path, page_texts: &[&str]) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    let mut page_ids = Vec::with_capacity(page_texts.len());
    for text in page_texts {
        let content_str = format!("BT /F1 14 Tf 72 720 Td ({}) Tj ET", text);
        let content_id = doc.add_object(Stream::new(dictionary! {}, content_str.into_bytes()));
        let resources = dictionary! {
            "Font" => dictionary! {
                "F1" => Object::Reference(font_id),
            },
        };
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => Object::Reference(pages_id),
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
            "Resources" => Object::Dictionary(resources),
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
    doc.save(path).expect("failed to save synthetic PDF");
}

fn create_sample_images(dir: &Path) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
    let png_path = dir.join("sample_alpha.png");
    let jpg_path = dir.join("sample_photo.jpg");
    let webp_path = dir.join("sample_modern.webp");

    // 1. PNG with alpha transparency (200x100 landscape)
    let mut rgba = RgbaImage::new(200, 100);
    for (x, y, px) in rgba.enumerate_pixels_mut() {
        let alpha = if x < 100 { 128 } else { 255 };
        *px = Rgba([(x % 255) as u8, (y % 255) as u8, 180, alpha]);
    }
    rgba.save_with_format(&png_path, ImageFormat::Png)
        .expect("write png");

    // 2. JPEG (120x180 portrait)
    let rgb = image::RgbImage::from_fn(120, 180, |x, y| {
        image::Rgb([(x % 255) as u8, 80, (y % 255) as u8])
    });
    rgb.save_with_format(&jpg_path, ImageFormat::Jpeg)
        .expect("write jpg");

    // 3. WebP (160x120)
    let webp_rgba = RgbaImage::from_pixel(160, 120, Rgba([40, 160, 220, 255]));
    let encoder = webp::Encoder::from_rgba(webp_rgba.as_raw(), 160, 120);
    let webp_mem = encoder.encode(85.0);
    fs::write(&webp_path, &*webp_mem).expect("write webp");

    (png_path, jpg_path, webp_path)
}

#[test]
fn test_images_to_pdf_png_jpg_webp_page_sizes_orientation_margin() {
    let dir = tempdir().expect("tempdir");
    let (png_path, jpg_path, webp_path) = create_sample_images(dir.path());
    let out_dir = dir.path().join("out");
    fs::create_dir_all(&out_dir).expect("mkdir out");

    let cancel = AtomicBool::new(false);
    let mut progress_steps = Vec::new();

    // Case 1: A4 Landscape with 36 pt margin
    let opts_a4 = ImagesToPdfOptions {
        page_size: PdfPageSize::A4,
        orientation: PdfPageOrientation::Landscape,
        margin_pt: 36.0,
        output_dir: out_dir.display().to_string(),
        output_name: Some("gallery_a4_land".to_string()),
    };
    let result = images_to_pdf(
        &[png_path.clone(), jpg_path.clone(), webp_path.clone()],
        &opts_a4,
        "job-img2pdf-1",
        &cancel,
        |done, total| progress_steps.push((done, total)),
    )
    .expect("images_to_pdf A4 landscape should succeed");

    assert_eq!(result.page_count, 3);
    assert!(result.output_path.exists());
    assert!(result.output_bytes > 0);
    assert_eq!(progress_steps, vec![(1, 3), (2, 3), (3, 3)]);

    let inspected = inspect_pdf(&result.output_path).expect("inspect generated PDF");
    assert_eq!(inspected.page_count, 3);
    assert!(!inspected.is_encrypted);
    // A4 Landscape: ~841.89 x 595.28 pt
    for dim in &inspected.page_dimensions {
        assert!((dim.width_pt - 841.89).abs() < 1.0, "width_pt={}", dim.width_pt);
        assert!((dim.height_pt - 595.28).abs() < 1.0, "height_pt={}", dim.height_pt);
    }

    // Case 2: Auto fit-image with 10 pt margin
    let opts_auto = ImagesToPdfOptions {
        page_size: PdfPageSize::Auto,
        orientation: PdfPageOrientation::Auto,
        margin_pt: 10.0,
        output_dir: out_dir.display().to_string(),
        output_name: Some("gallery_auto".to_string()),
    };
    let auto_res = images_to_pdf(
        &[png_path, jpg_path, webp_path],
        &opts_auto,
        "job-img2pdf-2",
        &cancel,
        |_, _| {},
    )
    .expect("images_to_pdf Auto should succeed");

    let auto_inspected = inspect_pdf(&auto_res.output_path).expect("inspect Auto PDF");
    assert_eq!(auto_inspected.page_count, 3);
    // Page 1 (200x100 + 2*10 margin = 220x120)
    assert!((auto_inspected.page_dimensions[0].width_pt - 220.0).abs() < 1.0);
    assert!((auto_inspected.page_dimensions[0].height_pt - 120.0).abs() < 1.0);
    // Page 2 (120x180 + 2*10 margin = 140x200)
    assert!((auto_inspected.page_dimensions[1].width_pt - 140.0).abs() < 1.0);
    assert!((auto_inspected.page_dimensions[1].height_pt - 200.0).abs() < 1.0);

    // Case 3: Invalid inputs (empty list, negative margin)
    let err_empty = images_to_pdf(&[], &opts_a4, "job-empty", &cancel, |_, _| {});
    assert!(matches!(err_empty, Err(PdfEngineError::InvalidInput(_))));

    let bad_margin = ImagesToPdfOptions {
        margin_pt: -5.0,
        ..opts_a4
    };
    let err_margin = images_to_pdf(&[dir.path().join("sample_alpha.png")], &bad_margin, "job-neg", &cancel, |_, _| {});
    assert!(matches!(err_margin, Err(PdfEngineError::InvalidInput(_))));
}

#[test]
fn test_images_to_pdf_cancellation_leaves_no_temp_files() {
    let dir = tempdir().expect("tempdir");
    let (png_path, _, _) = create_sample_images(dir.path());
    let out_dir = dir.path().join("out");
    fs::create_dir_all(&out_dir).expect("mkdir out");

    let cancel = AtomicBool::new(true);
    let opts = ImagesToPdfOptions {
        page_size: PdfPageSize::Letter,
        orientation: PdfPageOrientation::Portrait,
        margin_pt: 24.0,
        output_dir: out_dir.display().to_string(),
        output_name: Some("cancelled_out".to_string()),
    };

    let res = images_to_pdf(&[png_path], &opts, "job-cancel-img", &cancel, |_, _| {});
    assert!(matches!(res, Err(PdfEngineError::Cancelled)));

    let leftover: Vec<_> = fs::read_dir(&out_dir)
        .expect("read_dir")
        .filter_map(|e| e.ok())
        .collect();
    assert!(leftover.is_empty(), "No temp or partial files should remain after cancel");
}

#[test]
fn test_rotate_pdf_90_180_270_without_rasterization_preserves_text() {
    let dir = tempdir().expect("tempdir");
    let src_pdf = dir.path().join("searchable.pdf");
    create_text_pdf(&src_pdf, &["Page One Text", "Page Two Text", "Page Three Text"]);
    let orig_bytes = fs::read(&src_pdf).expect("read original");

    let out_dir = dir.path().join("out");
    fs::create_dir_all(&out_dir).expect("mkdir out");
    let cancel = AtomicBool::new(false);

    // 1. Rotate pages 1 and 3 by 90 degrees
    let rot90 = rotate_pdf(
        &src_pdf,
        &PdfRotateOptions {
            angle: 90,
            page_ranges: Some("1, 3".to_string()),
            output_dir: out_dir.display().to_string(),
            output_name: Some("rot_90".to_string()),
        },
        "job-rot-90",
        &cancel,
        |_, _| {},
    )
    .expect("rotate 90 should succeed");

    // Original file must remain untouched
    assert_eq!(fs::read(&src_pdf).expect("re-read original"), orig_bytes);

    let doc90 = Document::load(&rot90.output_path).expect("load rot90");
    let pages90 = doc90.get_pages();
    assert_eq!(pages90.len(), 3);
    assert_eq!(
        doc90.get_object(pages90[&1]).unwrap().as_dict().unwrap().get(b"Rotate").unwrap().as_i64().unwrap(),
        90
    );
    assert!(doc90.get_object(pages90[&2]).unwrap().as_dict().unwrap().get(b"Rotate").is_err());
    assert_eq!(
        doc90.get_object(pages90[&3]).unwrap().as_dict().unwrap().get(b"Rotate").unwrap().as_i64().unwrap(),
        90
    );
    // Verify searchable text is preserved (no rasterization)
    let text_p1 = doc90.extract_text(&[1]).unwrap_or_default();
    assert!(text_p1.contains("Page One Text"), "Selectable text must be preserved, got: {}", text_p1);

    // 2. Rotate all pages of rot90 by 180 degrees -> pages 1 & 3 become 270, page 2 becomes 180
    let rot180 = rotate_pdf(
        &rot90.output_path,
        &PdfRotateOptions {
            angle: 180,
            page_ranges: None,
            output_dir: out_dir.display().to_string(),
            output_name: Some("rot_180".to_string()),
        },
        "job-rot-180",
        &cancel,
        |_, _| {},
    )
    .expect("rotate 180 should succeed");

    let doc180 = Document::load(&rot180.output_path).expect("load rot180");
    let pages180 = doc180.get_pages();
    assert_eq!(
        doc180.get_object(pages180[&1]).unwrap().as_dict().unwrap().get(b"Rotate").unwrap().as_i64().unwrap(),
        270
    );
    assert_eq!(
        doc180.get_object(pages180[&2]).unwrap().as_dict().unwrap().get(b"Rotate").unwrap().as_i64().unwrap(),
        180
    );

    // 3. Rotate by 270 degrees -> page 1 wraps (270+270)%360 = 180, page 2 wraps (180+270)%360 = 90
    let rot270 = rotate_pdf(
        &rot180.output_path,
        &PdfRotateOptions {
            angle: 270,
            page_ranges: Some("1-2".to_string()),
            output_dir: out_dir.display().to_string(),
            output_name: Some("rot_270".to_string()),
        },
        "job-rot-270",
        &cancel,
        |_, _| {},
    )
    .expect("rotate 270 should succeed");

    let doc270 = Document::load(&rot270.output_path).expect("load rot270");
    let pages270 = doc270.get_pages();
    assert_eq!(
        doc270.get_object(pages270[&1]).unwrap().as_dict().unwrap().get(b"Rotate").unwrap().as_i64().unwrap(),
        180
    );
    assert_eq!(
        doc270.get_object(pages270[&2]).unwrap().as_dict().unwrap().get(b"Rotate").unwrap().as_i64().unwrap(),
        90
    );

    // 4. Reject invalid angle (e.g., 45)
    let err_angle = rotate_pdf(
        &src_pdf,
        &PdfRotateOptions {
            angle: 45,
            page_ranges: None,
            output_dir: out_dir.display().to_string(),
            output_name: None,
        },
        "job-rot-bad",
        &cancel,
        |_, _| {},
    );
    assert!(matches!(err_angle, Err(PdfEngineError::InvalidInput(_))));
}

#[test]
fn test_bounded_render_size_memory_guard() {
    // Standard A4 (595.28 x 841.89 pt) at 150 DPI -> ~1240 x 1754 px (no clamp)
    let (w, h, clamped) = compute_bounded_render_size(
        595.28,
        841.89,
        150,
        MAX_RENDER_DIMENSION_PX,
        MAX_RENDER_PIXELS,
    );
    assert!(!clamped);
    assert!((w as i32 - 1240).abs() <= 2);
    assert!((h as i32 - 1754).abs() <= 2);

    // Oversized architectural sheet (5000 x 5000 pt) at 300 DPI -> must clamp within RAM limits
    let (ow, oh, o_clamped) = compute_bounded_render_size(
        5000.0,
        5000.0,
        300,
        MAX_RENDER_DIMENSION_PX,
        MAX_RENDER_PIXELS,
    );
    assert!(o_clamped);
    assert!(ow <= MAX_RENDER_DIMENSION_PX);
    assert!(oh <= MAX_RENDER_DIMENSION_PX);
    assert!((ow as u64) * (oh as u64) <= MAX_RENDER_PIXELS);

    // Thumbnail guard
    let (tw, th, _) = compute_bounded_render_size(
        612.0,
        792.0,
        72,
        MAX_THUMBNAIL_WIDTH_PX,
        MAX_THUMBNAIL_PIXELS,
    );
    assert!(tw <= MAX_THUMBNAIL_WIDTH_PX);
    assert!((tw as u64) * (th as u64) <= MAX_THUMBNAIL_PIXELS);
}

#[test]
fn test_pdf_to_images_and_thumbnail_graceful_pdfium_behavior() {
    clear_pdf_thumbnail_cache();
    assert_eq!(pdf_thumbnail_cache_stats(), (0, 0));

    let dir = tempdir().expect("tempdir");
    let src_pdf = dir.path().join("render_test.pdf");
    create_text_pdf(&src_pdf, &["Render Page 1", "Render Page 2"]);
    let out_dir = dir.path().join("out");
    fs::create_dir_all(&out_dir).expect("mkdir out");

    let caps = get_pdf_capabilities();
    let cancel = AtomicBool::new(false);

    if !caps.pdfium_available {
        // Graceful fallback when pdfium.dll is absent
        let thumb_err = render_pdf_thumbnail(&src_pdf, 1, 240);
        match thumb_err {
            Err(err @ PdfEngineError::PdfiumUnavailable(_)) => {
                assert_eq!(err.error_code(), "pdfium_unavailable");
                assert!(err.to_string().contains("pdfium.dll"));
            }
            other => panic!("Expected PdfiumUnavailable, got {:?}", other),
        }

        let export_err = pdf_to_images(
            &src_pdf,
            &PdfToImagesOptions {
                format: PdfImageFormat::Png,
                dpi: 150,
                quality: 85,
                page_ranges: Some("1".to_string()),
                output_dir: out_dir.display().to_string(),
                output_prefix: None,
            },
            "job-pdf2img-unavail",
            &cancel,
            |_, _| {},
        );
        match export_err {
            Err(err @ PdfEngineError::PdfiumUnavailable(_)) => {
                assert_eq!(err.error_code(), "pdfium_unavailable");
            }
            other => panic!("Expected PdfiumUnavailable, got {:?}", other),
        }

        // Non-PDFium features must still work seamlessly
        let inspected = inspect_pdf(&src_pdf).expect("inspect_pdf still works without pdfium");
        assert_eq!(inspected.page_count, 2);
    } else {
        // Full PDFium path: lazy thumbnail + bounded cache + PDF-to-Images
        let t1 = render_pdf_thumbnail(&src_pdf, 1, 240).expect("render thumb 1");
        assert!(!t1.cache_hit);
        assert!(!t1.bytes.is_empty());
        assert!(t1.width_px <= 240);

        let t2 = render_pdf_thumbnail(&src_pdf, 1, 240).expect("render thumb 1 cached");
        assert!(t2.cache_hit);
        let (entries, bytes) = pdf_thumbnail_cache_stats();
        assert_eq!(entries, 1);
        assert!(bytes > 0);

        clear_pdf_thumbnail_cache();
        assert_eq!(pdf_thumbnail_cache_stats(), (0, 0));

        let exported = pdf_to_images(
            &src_pdf,
            &PdfToImagesOptions {
                format: PdfImageFormat::Png,
                dpi: 72,
                quality: 85,
                page_ranges: Some("1-2".to_string()),
                output_dir: out_dir.display().to_string(),
                output_prefix: Some("exp".to_string()),
            },
            "job-pdf2img-ok",
            &cancel,
            |_, _| {},
        )
        .expect("pdf_to_images should succeed when pdfium.dll is available");
        assert_eq!(exported.outputs.len(), 2);
        for item in &exported.outputs {
            assert!(item.output_path.exists());
            assert!(item.output_bytes > 0);
        }
    }
}
