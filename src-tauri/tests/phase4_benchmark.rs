use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use image::{ImageFormat, Rgb, RgbImage};
use jettkit_lib::engines::pdf::{
    compress_pdf, images_to_pdf, merge_pdfs, reorder_pdf, rotate_pdf, split_pdf,
    ImagesToPdfOptions, PdfCompressOptions, PdfCompressionPreset, PdfMergeOptions,
    PdfPageOrientation, PdfPageSize, PdfReorderOptions, PdfRotateOptions, PdfSplitMode,
    PdfSplitOptions,
};
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, Stream};
use tempfile::tempdir;

fn create_multipage_text_pdf(path: &Path, page_count: usize, prefix: &str) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    let mut page_ids = Vec::with_capacity(page_count);
    for idx in 1..=page_count {
        let content_str = format!(
            "BT /F1 12 Tf 72 720 Td ({} - Page {} of {} - JettKit Benchmark) Tj ET",
            prefix, idx, page_count
        );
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
    doc.save(path).expect("failed to save synthetic text PDF");
}

fn create_mixed_image_text_pdf(path: &Path, pages: usize, img_w: u32, img_h: u32) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    let mut page_ids = Vec::with_capacity(pages);
    for p in 0..pages {
        let mut rgb_raw = Vec::with_capacity((img_w * img_h * 3) as usize);
        for y in 0..img_h {
            for x in 0..img_w {
                let r = (((x + (p as u32 * 29)) * 255) / img_w.max(1)) as u8;
                let g = ((y * 255) / img_h.max(1)) as u8;
                let b = (((x ^ y) & 0xFF) as u8).wrapping_add((p * 17) as u8);
                rgb_raw.push(r);
                rgb_raw.push(g);
                rgb_raw.push(b);
            }
        }
        let image_stream = Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Image",
                "Width" => img_w as i64,
                "Height" => img_h as i64,
                "ColorSpace" => "DeviceRGB",
                "BitsPerComponent" => 8,
                "Length" => rgb_raw.len() as i64,
            },
            rgb_raw,
        );
        let image_id = doc.add_object(image_stream);

        let mut ops = vec![
            Operation::new("q", vec![]),
            Operation::new(
                "cm",
                vec![
                    420.into(),
                    0.into(),
                    0.into(),
                    280.into(),
                    60.into(),
                    420.into(),
                ],
            ),
            Operation::new("Do", vec!["Im0".into()]),
            Operation::new("Q", vec![]),
            Operation::new("BT", vec![]),
            Operation::new("Tf", vec!["F1".into(), 12.into()]),
            Operation::new("Td", vec![60.into(), 360.into()]),
            Operation::new(
                "Tj",
                vec![Object::string_literal(format!(
                    "JettKit Phase 4 Compression Benchmark - Page {}",
                    p + 1
                ))],
            ),
        ];
        for line in 0..10 {
            ops.push(Operation::new("Td", vec![0.into(), (-16).into()]));
            ops.push(Operation::new(
                "Tj",
                vec![Object::string_literal(format!(
                    "Searchable vector text line {} preserved without rasterization.",
                    line + 1
                ))],
            ));
        }
        ops.push(Operation::new("ET", vec![]));

        let content_bytes = Content { operations: ops }.encode().expect("encode content");
        let content_id = doc.add_object(Stream::new(dictionary! {}, content_bytes));

        let resources = dictionary! {
            "Font" => dictionary! { "F1" => Object::Reference(font_id) },
            "XObject" => dictionary! { "Im0" => Object::Reference(image_id) },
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
    doc.save(path).expect("failed to save mixed PDF");
}

#[test]
#[ignore]
fn benchmark_phase4_pdf_engine() {
    let tmp = tempdir().expect("tempdir");
    let out_str = tmp.path().to_string_lossy().to_string();
    let cancel = AtomicBool::new(false);

    // Prepare fixtures
    let pdf_a = tmp.path().join("doc_a_20p.pdf");
    let pdf_b = tmp.path().join("doc_b_20p.pdf");
    create_multipage_text_pdf(&pdf_a, 20, "DocA");
    create_multipage_text_pdf(&pdf_b, 20, "DocB");

    // 1. Merge (2 x 20 pages = 40 pages)
    let t0 = Instant::now();
    let merged = merge_pdfs(
        &[pdf_a.clone(), pdf_b.clone()],
        &PdfMergeOptions {
            output_dir: out_str.clone(),
            output_name: Some("merged_40p.pdf".to_string()),
        },
        "bench-merge",
        &cancel,
        |_, _| {},
    )
    .expect("merge_pdfs");
    let merge_ms = t0.elapsed().as_millis();
    println!(
        "[BENCH] MERGE (2x20p -> {}p): {} ms, output={} bytes",
        merged.page_count, merge_ms, merged.output_bytes
    );

    // 2. Split Range (1-10, 15, 20-25 -> 17 pages)
    let t0 = Instant::now();
    let split_range = split_pdf(
        &merged.output_path,
        &PdfSplitOptions {
            mode: PdfSplitMode::Range,
            page_ranges: Some("1-10, 15, 20-25".to_string()),
            output_dir: out_str.clone(),
            output_prefix: Some("split_range".to_string()),
        },
        "bench-split-range",
        &cancel,
        |_, _| {},
    )
    .expect("split_pdf range");
    let split_range_ms = t0.elapsed().as_millis();
    println!(
        "[BENCH] SPLIT_RANGE (40p -> {}p): {} ms, output={} bytes",
        split_range.outputs[0].page_count, split_range_ms, split_range.total_bytes
    );

    // 3. Split PerPage (20p doc -> 20 individual files)
    let per_page_dir = tmp.path().join("per_page");
    fs::create_dir_all(&per_page_dir).unwrap();
    let t0 = Instant::now();
    let split_per_page = split_pdf(
        &pdf_a,
        &PdfSplitOptions {
            mode: PdfSplitMode::PerPage,
            page_ranges: None,
            output_dir: per_page_dir.to_string_lossy().to_string(),
            output_prefix: Some("page".to_string()),
        },
        "bench-split-per-page",
        &cancel,
        |_, _| {},
    )
    .expect("split_pdf per_page");
    let split_per_page_ms = t0.elapsed().as_millis();
    println!(
        "[BENCH] SPLIT_PER_PAGE (20p -> {} files): {} ms, total={} bytes",
        split_per_page.outputs.len(),
        split_per_page_ms,
        split_per_page.total_bytes
    );

    // 4. Reorder (reverse 40 pages, drop 5 -> 35 pages)
    let order: Vec<u32> = (6..=40).rev().collect();
    let t0 = Instant::now();
    let reordered = reorder_pdf(
        &merged.output_path,
        &PdfReorderOptions {
            page_order: order,
            output_dir: out_str.clone(),
            output_name: Some("reordered_35p.pdf".to_string()),
        },
        "bench-reorder",
        &cancel,
        |_, _| {},
    )
    .expect("reorder_pdf");
    let reorder_ms = t0.elapsed().as_millis();
    println!(
        "[BENCH] REORDER (40p -> {}p): {} ms, output={} bytes",
        reordered.page_count, reorder_ms, reordered.output_bytes
    );

    // 5. Rotate (40 pages, 90 degrees clockwise)
    let t0 = Instant::now();
    let rotated = rotate_pdf(
        &merged.output_path,
        &PdfRotateOptions {
            angle: 90,
            page_ranges: None,
            output_dir: out_str.clone(),
            output_name: Some("rotated_40p.pdf".to_string()),
        },
        "bench-rotate",
        &cancel,
        |_, _| {},
    )
    .expect("rotate_pdf");
    let rotate_ms = t0.elapsed().as_millis();
    println!(
        "[BENCH] ROTATE_90 (40p): {} ms, output={} bytes",
        rotate_ms, rotated.output_bytes
    );

    // 6. Images-to-PDF (5 x 1920x1080 PNG -> A4 PDF)
    let mut img_paths = Vec::new();
    for i in 0..5 {
        let p = tmp.path().join(format!("img_{}.png", i));
        let img = RgbImage::from_fn(1920, 1080, |x, y| {
            Rgb([
                ((x + i * 31) % 255) as u8,
                ((y + i * 17) % 255) as u8,
                ((x ^ y) % 255) as u8,
            ])
        });
        img.save_with_format(&p, ImageFormat::Png).unwrap();
        img_paths.push(p);
    }
    let t0 = Instant::now();
    let img_pdf = images_to_pdf(
        &img_paths,
        &ImagesToPdfOptions {
            page_size: PdfPageSize::A4,
            orientation: PdfPageOrientation::Auto,
            margin_pt: 24.0,
            output_dir: out_str.clone(),
            output_name: Some("images_5p.pdf".to_string()),
        },
        "bench-images-to-pdf",
        &cancel,
        |_, _| {},
    )
    .expect("images_to_pdf");
    let img_pdf_ms = t0.elapsed().as_millis();
    println!(
        "[BENCH] IMAGES_TO_PDF (5x1920x1080 PNG -> {}p A4): {} ms, output={} bytes",
        img_pdf.page_count, img_pdf_ms, img_pdf.output_bytes
    );

    // 7. Compress PDF (3 presets on 2-page mixed 1600x1200 RGB + text PDF)
    let mixed_pdf = tmp.path().join("mixed_source.pdf");
    create_mixed_image_text_pdf(&mixed_pdf, 2, 1600, 1200);
    let src_bytes = fs::metadata(&mixed_pdf).unwrap().len();
    println!(
        "[BENCH] COMPRESS_SOURCE (2p 1600x1200 RGB+Text): {} bytes",
        src_bytes
    );

    for (label, preset) in [
        ("LOW", PdfCompressionPreset::Low),
        ("BALANCED", PdfCompressionPreset::Balanced),
        ("HIGH", PdfCompressionPreset::High),
    ] {
        let out_dir = tmp.path().join(format!("compress_{}", label.to_lowercase()));
        fs::create_dir_all(&out_dir).unwrap();
        let t0 = Instant::now();
        let res = compress_pdf(
            &mixed_pdf,
            &PdfCompressOptions {
                preset,
                keep_source_if_larger: true,
                output_dir: out_dir.to_string_lossy().to_string(),
                output_name: Some(format!("compressed_{}.pdf", label.to_lowercase())),
            },
            &format!("bench-compress-{}", label.to_lowercase()),
            &cancel,
            |_, _| {},
        )
        .expect("compress_pdf");
        let ms = t0.elapsed().as_millis();
        println!(
            "[BENCH] COMPRESS_{}: {} ms, orig={} B, out={} B, saved={} B ({:.2}%), imgs_opt={}, streams_comp={}, kept_src={}",
            label,
            ms,
            res.original_bytes,
            res.output_bytes,
            res.saved_bytes,
            res.savings_percent,
            res.images_optimized,
            res.streams_compressed,
            res.kept_source_copy
        );
    }
}
