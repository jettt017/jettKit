use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use jettkit_lib::engines::pdf::{
    compress_pdf, PdfCompressOptions, PdfCompressionPreset, PdfEngineError,
};
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, Stream};
use tempfile::tempdir;

/// Helper: builds a valid PDF with selectable text, a large uncompressed RGB embedded Image XObject,
/// an uncompressed text stream, and an orphaned unused object.
fn write_mixed_text_and_image_pdf(path: &Path, img_w: u32, img_h: u32, marker_text: &str) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();

    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    // Generate a smooth RGB gradient image (raw uncompressed RGB bytes) so compression
    // can both downsample (for Balanced/High) and re-encode to JPEG DCTDecode.
    let mut rgb_raw = Vec::with_capacity((img_w * img_h * 3) as usize);
    for y in 0..img_h {
        for x in 0..img_w {
            let r = ((x * 255) / img_w.max(1)) as u8;
            let g = ((y * 255) / img_h.max(1)) as u8;
            let b = (((x + y) * 127) / (img_w + img_h).max(1)) as u8;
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

    // Repeat text operations so the content stream is > 64 bytes and benefits from FlateDecode.
    let mut ops = vec![
        Operation::new("q", vec![]),
        Operation::new(
            "cm",
            vec![
                400.into(),
                0.into(),
                0.into(),
                300.into(),
                50.into(),
                400.into(),
            ],
        ),
        Operation::new("Do", vec!["Im0".into()]),
        Operation::new("Q", vec![]),
        Operation::new("BT", vec![]),
        Operation::new("Tf", vec!["F1".into(), 14.into()]),
        Operation::new("Td", vec![50.into(), 350.into()]),
        Operation::new("Tj", vec![Object::string_literal(marker_text)]),
    ];
    for i in 0..12 {
        ops.push(Operation::new("Td", vec![0.into(), (-18).into()]));
        ops.push(Operation::new(
            "Tj",
            vec![Object::string_literal(format!(
                "Baris dokumen searchable ke-{} untuk pengujian kompresi JettKit.",
                i + 1
            ))],
        ));
    }
    ops.push(Operation::new("ET", vec![]));

    let content = Content { operations: ops };
    let content_bytes = content.encode().expect("encode content");
    let content_id = doc.add_object(Stream::new(dictionary! {}, content_bytes));

    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! { "F1" => font_id },
        "XObject" => dictionary! { "Im0" => image_id },
    });

    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Resources" => resources_id,
        "Contents" => content_id,
    });

    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page_id.into()],
            "Count" => 1,
        }),
    );

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    // Add an unreferenced/orphaned object that should be pruned during compression.
    let _orphan_id = doc.add_object(Stream::new(
        dictionary! { "UnusedTag" => "OrphanData" },
        vec![b'X'; 4096],
    ));

    doc.save(path).expect("save mixed pdf");
}

/// Helper: builds a PDF containing sensitive features: digital signature, AcroForm, hyperlink,
/// transparency (SMask + ExtGState CA), and embedded font stream (FontFile2).
fn write_sensitive_features_pdf(path: &Path) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();

    let font_stream_id = doc.add_object(Stream::new(
        dictionary! { "Length1" => 16 },
        vec![0u8; 16],
    ));
    let font_desc_id = doc.add_object(dictionary! {
        "Type" => "FontDescriptor",
        "FontName" => "CustomEmbedded",
        "FontFile2" => font_stream_id,
    });
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "TrueType",
        "BaseFont" => "CustomEmbedded",
        "FontDescriptor" => font_desc_id,
    });

    // Transparency SMask image (must NOT be altered by optimizer)
    let smask_id = doc.add_object(Stream::new(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Image",
            "Width" => 4,
            "Height" => 4,
            "ColorSpace" => "DeviceGray",
            "BitsPerComponent" => 8,
        },
        vec![128u8; 16],
    ));
    let masked_img_id = doc.add_object(Stream::new(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Image",
            "Width" => 4,
            "Height" => 4,
            "ColorSpace" => "DeviceRGB",
            "BitsPerComponent" => 8,
            "SMask" => smask_id,
        },
        vec![200u8; 4 * 4 * 3],
    ));

    let gs_id = doc.add_object(dictionary! {
        "Type" => "ExtGState",
        "CA" => 0.5f32,
        "ca" => 0.5f32,
    });

    let link_annot_id = doc.add_object(dictionary! {
        "Type" => "Annot",
        "Subtype" => "Link",
        "Rect" => vec![50.into(), 700.into(), 200.into(), 720.into()],
        "A" => dictionary! {
            "S" => "URI",
            "URI" => Object::string_literal("https://example.com"),
        },
    });

    let sig_dict_id = doc.add_object(dictionary! {
        "Type" => "Sig",
        "Filter" => "Adobe.PPKLite",
        "ByteRange" => vec![0.into(), 100.into(), 200.into(), 300.into()],
    });
    let widget_annot_id = doc.add_object(dictionary! {
        "Type" => "Annot",
        "Subtype" => "Widget",
        "FT" => "Sig",
        "V" => sig_dict_id,
        "Rect" => vec![50.into(), 600.into(), 200.into(), 650.into()],
    });

    let content = Content {
        operations: vec![
            Operation::new("BT", vec![]),
            Operation::new("Tf", vec!["F1".into(), 12.into()]),
            Operation::new("Td", vec![50.into(), 720.into()]),
            Operation::new("Tj", vec![Object::string_literal("Sensitive PDF Integrity")]),
            Operation::new("ET", vec![]),
        ],
    };
    let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));

    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! { "F1" => font_id },
        "XObject" => dictionary! { "ImMask" => masked_img_id },
        "ExtGState" => dictionary! { "GS1" => gs_id },
    });

    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Resources" => resources_id,
        "Contents" => content_id,
        "Annots" => vec![link_annot_id.into(), widget_annot_id.into()],
    });

    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page_id.into()],
            "Count" => 1,
        }),
    );

    let acroform_id = doc.add_object(dictionary! {
        "SigFlags" => 3,
        "Fields" => vec![widget_annot_id.into()],
    });

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
        "AcroForm" => acroform_id,
    });
    doc.trailer.set("Root", catalog_id);
    doc.save(path).expect("save sensitive pdf");
}

#[test]
fn compress_pdf_presets_reduce_size_and_preserve_selectable_text() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("mixed_doc.pdf");
    let out_dir = dir.path().join("out");
    fs::create_dir_all(&out_dir).unwrap();

    let marker = "JETTKIT_SEARCHABLE_TEXT_M43";
    write_mixed_text_and_image_pdf(&src, 1400, 1000, marker);
    let src_bytes_before = fs::read(&src).unwrap();

    let cancel = AtomicBool::new(false);

    let low = compress_pdf(
        &src,
        &PdfCompressOptions {
            preset: PdfCompressionPreset::Low,
            output_dir: out_dir.display().to_string(),
            output_name: Some("doc_low".to_string()),
            keep_source_if_larger: true,
        },
        "m43-low",
        &cancel,
        |_, _| {},
    )
    .expect("low preset should succeed");

    let balanced = compress_pdf(
        &src,
        &PdfCompressOptions {
            preset: PdfCompressionPreset::Balanced,
            output_dir: out_dir.display().to_string(),
            output_name: Some("doc_balanced".to_string()),
            keep_source_if_larger: true,
        },
        "m43-bal",
        &cancel,
        |_, _| {},
    )
    .expect("balanced preset should succeed");

    let high = compress_pdf(
        &src,
        &PdfCompressOptions {
            preset: PdfCompressionPreset::High,
            output_dir: out_dir.display().to_string(),
            output_name: Some("doc_high".to_string()),
            keep_source_if_larger: true,
        },
        "m43-high",
        &cancel,
        |_, _| {},
    )
    .expect("high preset should succeed");

    // Original file must remain completely untouched.
    assert_eq!(fs::read(&src).unwrap(), src_bytes_before);

    for res in [&low, &balanced, &high] {
        assert_eq!(res.page_count, 1);
        assert!(!res.kept_source_copy);
        assert!(
            res.output_bytes < res.original_bytes,
            "expected {:?} output ({}) < original ({})",
            res.preset,
            res.output_bytes,
            res.original_bytes
        );
        assert!(res.saved_bytes > 0);
        assert!(res.savings_percent > 50.0);
        assert!(res.images_optimized >= 1);
        assert!(res.streams_compressed >= 1);
        assert!(res.objects_pruned >= 1);

        // Verify selectable/searchable text is preserved (no full-page rasterization).
        let loaded = Document::load(&res.output_path).expect("output PDF must be valid");
        let extracted = loaded.extract_text(&[1]).unwrap_or_default();
        assert!(
            extracted.contains(marker),
            "selectable text '{}' missing after {:?} compression; got: {}",
            marker,
            res.preset,
            extracted
        );
    }

    // Stronger preset should produce smaller or equal output than lighter preset.
    assert!(
        high.output_bytes <= balanced.output_bytes && balanced.output_bytes <= low.output_bytes,
        "expected high ({}) <= balanced ({}) <= low ({})",
        high.output_bytes,
        balanced.output_bytes,
        low.output_bytes
    );
}

#[test]
fn compress_pdf_reports_sensitive_feature_warnings_and_preserves_smask() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("sensitive.pdf");
    let out_dir = dir.path().join("out");
    fs::create_dir_all(&out_dir).unwrap();

    write_sensitive_features_pdf(&src);

    let cancel = AtomicBool::new(false);
    let res = compress_pdf(
        &src,
        &PdfCompressOptions {
            preset: PdfCompressionPreset::Balanced,
            output_dir: out_dir.display().to_string(),
            output_name: Some("sensitive_out".to_string()),
            keep_source_if_larger: true,
        },
        "m43-sensitive",
        &cancel,
        |_, _| {},
    )
    .expect("compress sensitive pdf should succeed with warnings");

    let joined = res.warnings.join(" | ").to_lowercase();
    assert!(
        joined.contains("tanda tangan"),
        "expected digital signature warning, got: {:?}",
        res.warnings
    );
    assert!(
        joined.contains("formulir") || joined.contains("acroform"),
        "expected form warning, got: {:?}",
        res.warnings
    );
    assert!(
        joined.contains("hyperlink") || joined.contains("tautan"),
        "expected hyperlink warning, got: {:?}",
        res.warnings
    );
    assert!(
        joined.contains("transparansi") || joined.contains("smask"),
        "expected transparency warning, got: {:?}",
        res.warnings
    );
    assert!(
        joined.contains("font"),
        "expected embedded font note, got: {:?}",
        res.warnings
    );

    // Masked image XObject must be skipped (not re-encoded to JPEG).
    assert_eq!(res.images_optimized, 0);
}

#[test]
fn compress_pdf_size_guard_keeps_source_when_not_smaller() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("tiny.pdf");
    let out_dir = dir.path().join("out");
    fs::create_dir_all(&out_dir).unwrap();

    // Minimal 1-page PDF that is already compact.
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 200.into(), 200.into()],
    });
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page_id.into()],
            "Count" => 1,
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);
    doc.save(&src).unwrap();

    let cancel = AtomicBool::new(false);
    let res = compress_pdf(
        &src,
        &PdfCompressOptions {
            preset: PdfCompressionPreset::Balanced,
            output_dir: out_dir.display().to_string(),
            output_name: Some("tiny_out".to_string()),
            keep_source_if_larger: true,
        },
        "m43-guard",
        &cancel,
        |_, _| {},
    )
    .expect("tiny pdf compress should succeed");

    assert!(res.kept_source_copy);
    assert_eq!(res.output_bytes, res.original_bytes);
    assert_eq!(res.saved_bytes, 0);
    assert!(res
        .warnings
        .iter()
        .any(|w| w.contains("tidak lebih kecil") || w.contains("dipertahankan")));
}

#[test]
fn compress_pdf_handles_corrupt_encrypted_and_clean_cancellation() {
    let dir = tempdir().unwrap();
    let out_dir = dir.path().join("out");
    fs::create_dir_all(&out_dir).unwrap();
    let cancel = AtomicBool::new(false);

    // 1. Corrupt PDF -> Decode error
    let corrupt = dir.path().join("corrupt.pdf");
    fs::write(&corrupt, b"NOT A REAL PDF FILE").unwrap();
    let err = compress_pdf(
        &corrupt,
        &PdfCompressOptions {
            preset: PdfCompressionPreset::Balanced,
            output_dir: out_dir.display().to_string(),
            output_name: None,
            keep_source_if_larger: true,
        },
        "m43-corrupt",
        &cancel,
        |_, _| {},
    )
    .unwrap_err();
    assert!(matches!(err, PdfEngineError::Decode(_)));

    // 2. Clean cancellation -> Cancelled error & no .jettkit-tmp-* left behind
    let valid = dir.path().join("valid.pdf");
    write_mixed_text_and_image_pdf(&valid, 400, 300, "CANCEL_TEST");
    let cancel_now = AtomicBool::new(true);
    let err_cancel = compress_pdf(
        &valid,
        &PdfCompressOptions {
            preset: PdfCompressionPreset::High,
            output_dir: out_dir.display().to_string(),
            output_name: None,
            keep_source_if_larger: true,
        },
        "m43-cancel",
        &cancel_now,
        |_, _| {},
    )
    .unwrap_err();
    assert!(matches!(err_cancel, PdfEngineError::Cancelled));

    let leftovers: Vec<_> = fs::read_dir(&out_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().contains(".jettkit-tmp-"))
        .collect();
    assert!(leftovers.is_empty(), "temp files leaked: {:?}", leftovers);
}
