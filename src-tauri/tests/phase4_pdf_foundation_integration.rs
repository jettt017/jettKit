use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use jettkit_lib::engines::pdf::{
    get_pdf_capabilities, inspect_pdf, merge_pdfs, parse_page_ranges, reorder_pdf, split_pdf,
    PdfEngineError, PdfMergeOptions, PdfReorderOptions, PdfSplitMode, PdfSplitOptions,
};
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, Stream};
use tempfile::TempDir;

/// Helper: generates a valid multi-page PDF with real selectable Helvetica text on each page.
fn create_text_pdf(path: &Path, page_texts: &[&str]) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();

    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! {
            "F1" => font_id,
        },
    });

    let mut kids = Vec::new();
    for text in page_texts {
        let content = Content {
            operations: vec![
                Operation::new("BT", vec![]),
                Operation::new("Tf", vec!["F1".into(), 18.into()]),
                Operation::new("Td", vec![72.into(), 720.into()]),
                Operation::new("Tj", vec![Object::string_literal(*text)]),
                Operation::new("ET", vec![]),
            ],
        };
        let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
            "Resources" => resources_id,
            "Contents" => content_id,
        });
        kids.push(Object::Reference(page_id));
    }

    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids,
            "Count" => page_texts.len() as i64,
        }),
    );

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);
    doc.save(path).expect("failed to save test pdf");
}

#[test]
fn test_pdf_capabilities_lazy_init_works_without_pdfium() {
    let caps = get_pdf_capabilities();
    assert_eq!(caps.lopdf_version, "0.34");
    assert!(caps.structural_ops_available);
    assert!(!caps.notes.is_empty());
}

#[test]
fn test_parse_page_ranges_valid_and_invalid() {
    assert_eq!(
        parse_page_ranges("1-3, 5, 8-10", 10).unwrap(),
        vec![1, 2, 3, 5, 8, 9, 10]
    );
    // Deduplication preserving order
    assert_eq!(parse_page_ranges("3, 1-2, 2, 3", 5).unwrap(), vec![3, 1, 2]);

    // Invalid cases
    assert!(matches!(
        parse_page_ranges("", 5),
        Err(PdfEngineError::InvalidPageRange(_))
    ));
    assert!(matches!(
        parse_page_ranges("0-2", 5),
        Err(PdfEngineError::InvalidPageRange(_))
    ));
    assert!(matches!(
        parse_page_ranges("4-2", 5),
        Err(PdfEngineError::InvalidPageRange(_))
    ));
    assert!(matches!(
        parse_page_ranges("1-6", 5),
        Err(PdfEngineError::InvalidPageRange(_))
    ));
    assert!(matches!(
        parse_page_ranges("abc", 5),
        Err(PdfEngineError::InvalidPageRange(_))
    ));
}

#[test]
fn test_inspect_and_merge_multi_pdf_preserves_text_and_originals() {
    let dir = TempDir::new().unwrap();
    let pdf1 = dir.path().join("doc1.pdf");
    let pdf2 = dir.path().join("doc2.pdf");
    let out_dir = dir.path().join("out");

    create_text_pdf(&pdf1, &["Alpha Page 1", "Alpha Page 2"]);
    create_text_pdf(&pdf2, &["Beta Page 1"]);

    let orig1_bytes = fs::read(&pdf1).unwrap();
    let orig2_bytes = fs::read(&pdf2).unwrap();

    let info1 = inspect_pdf(&pdf1).unwrap();
    assert_eq!(info1.page_count, 2);
    assert!(!info1.is_encrypted);
    assert!(!info1.has_signature);

    let cancel = AtomicBool::new(false);
    let mut progress_steps = Vec::new();
    let result = merge_pdfs(
        &[pdf1.clone(), pdf2.clone()],
        &PdfMergeOptions {
            output_dir: out_dir.display().to_string(),
            output_name: Some("combined".to_string()),
        },
        "job-merge-1",
        &cancel,
        |done, total| progress_steps.push((done, total)),
    )
    .unwrap();

    assert_eq!(result.page_count, 3);
    assert!(result.output_path.exists());
    assert_eq!(progress_steps.last(), Some(&(3, 3)));

    // Verify selectable text is preserved on all 3 pages
    let merged_doc = Document::load(&result.output_path).unwrap();
    assert_eq!(merged_doc.get_pages().len(), 3);
    let text_p1 = merged_doc.extract_text(&[1]).unwrap();
    let text_p2 = merged_doc.extract_text(&[2]).unwrap();
    let text_p3 = merged_doc.extract_text(&[3]).unwrap();
    assert!(text_p1.contains("Alpha Page 1"), "p1 text: {}", text_p1);
    assert!(text_p2.contains("Alpha Page 2"), "p2 text: {}", text_p2);
    assert!(text_p3.contains("Beta Page 1"), "p3 text: {}", text_p3);

    // Originals must never be overwritten
    assert_eq!(fs::read(&pdf1).unwrap(), orig1_bytes);
    assert_eq!(fs::read(&pdf2).unwrap(), orig2_bytes);
}

#[test]
fn test_split_pdf_range_and_per_page() {
    let dir = TempDir::new().unwrap();
    let src = dir.path().join("four_pages.pdf");
    let out_dir = dir.path().join("out");

    create_text_pdf(&src, &["One", "Two", "Three", "Four"]);
    let cancel = AtomicBool::new(false);

    // 1) Range mode: extract pages 1-2, 4
    let range_res = split_pdf(
        &src,
        &PdfSplitOptions {
            mode: PdfSplitMode::Range,
            page_ranges: Some("1-2, 4".to_string()),
            output_dir: out_dir.display().to_string(),
            output_prefix: Some("subset".to_string()),
        },
        "job-split-range",
        &cancel,
        |_, _| {},
    )
    .unwrap();

    assert_eq!(range_res.outputs.len(), 1);
    assert_eq!(range_res.outputs[0].page_count, 3);
    let loaded = Document::load(&range_res.outputs[0].output_path).unwrap();
    assert!(loaded.extract_text(&[1]).unwrap().contains("One"));
    assert!(loaded.extract_text(&[2]).unwrap().contains("Two"));
    assert!(loaded.extract_text(&[3]).unwrap().contains("Four"));

    // 2) PerPage mode: split pages 2-3 into separate PDFs
    let per_page_res = split_pdf(
        &src,
        &PdfSplitOptions {
            mode: PdfSplitMode::PerPage,
            page_ranges: Some("2-3".to_string()),
            output_dir: out_dir.display().to_string(),
            output_prefix: Some("single".to_string()),
        },
        "job-split-perpage",
        &cancel,
        |_, _| {},
    )
    .unwrap();

    assert_eq!(per_page_res.outputs.len(), 2);
    let p2 = Document::load(&per_page_res.outputs[0].output_path).unwrap();
    let p3 = Document::load(&per_page_res.outputs[1].output_path).unwrap();
    assert!(p2.extract_text(&[1]).unwrap().contains("Two"));
    assert!(p3.extract_text(&[1]).unwrap().contains("Three"));
}

#[test]
fn test_reorder_and_delete_pdf_pages() {
    let dir = TempDir::new().unwrap();
    let src = dir.path().join("order.pdf");
    let out_dir = dir.path().join("out");

    create_text_pdf(&src, &["First", "Second", "Third"]);
    let cancel = AtomicBool::new(false);

    let res = reorder_pdf(
        &src,
        &PdfReorderOptions {
            page_order: vec![3, 1],
            output_dir: out_dir.display().to_string(),
            output_name: Some("reordered".to_string()),
        },
        "job-reorder-1",
        &cancel,
        |_, _| {},
    )
    .unwrap();

    assert_eq!(res.page_count, 2);
    let loaded = Document::load(&res.output_path).unwrap();
    assert!(loaded.extract_text(&[1]).unwrap().contains("Third"));
    assert!(loaded.extract_text(&[2]).unwrap().contains("First"));
}

#[test]
fn test_reject_corrupt_pdf_gracefully() {
    let dir = TempDir::new().unwrap();
    let corrupt = dir.path().join("corrupt.pdf");
    fs::write(&corrupt, b"%PDF-1.5\nthis is not a valid pdf xref").unwrap();

    let err = inspect_pdf(&corrupt).unwrap_err();
    assert_eq!(err.error_code(), "decode_error");
}

#[test]
fn test_detect_and_reject_encrypted_pdf() {
    let dir = TempDir::new().unwrap();
    let enc_path = dir.path().join("encrypted.pdf");
    let out_dir = dir.path().join("out");

    create_text_pdf(&enc_path, &["Secret"]);
    // Inject /Encrypt dictionary into trailer to simulate an encrypted PDF
    let mut doc = Document::load(&enc_path).unwrap();
    let encrypt_id = doc.add_object(dictionary! {
        "Filter" => "Standard",
        "V" => 2,
        "R" => 3,
        "Length" => 128,
        "P" => -4,
    });
    doc.trailer.set("Encrypt", Object::Reference(encrypt_id));
    doc.save(&enc_path).unwrap();

    let inspected = inspect_pdf(&enc_path).unwrap();
    assert!(inspected.is_encrypted);
    assert!(inspected
        .warnings
        .iter()
        .any(|w| w.to_lowercase().contains("encrypted")));

    let cancel = AtomicBool::new(false);
    let merge_err = merge_pdfs(
        &[enc_path.clone(), enc_path.clone()],
        &PdfMergeOptions {
            output_dir: out_dir.display().to_string(),
            output_name: None,
        },
        "job-enc-merge",
        &cancel,
        |_, _| {},
    )
    .unwrap_err();
    assert_eq!(merge_err.error_code(), "pdf_encrypted");

    let split_err = split_pdf(
        &enc_path,
        &PdfSplitOptions {
            mode: PdfSplitMode::PerPage,
            page_ranges: None,
            output_dir: out_dir.display().to_string(),
            output_prefix: None,
        },
        "job-enc-split",
        &cancel,
        |_, _| {},
    )
    .unwrap_err();
    assert_eq!(split_err.error_code(), "pdf_encrypted");

    let reorder_err = reorder_pdf(
        &enc_path,
        &PdfReorderOptions {
            page_order: vec![1],
            output_dir: out_dir.display().to_string(),
            output_name: None,
        },
        "job-enc-reorder",
        &cancel,
        |_, _| {},
    )
    .unwrap_err();
    assert_eq!(reorder_err.error_code(), "pdf_encrypted");
}

#[test]
fn test_detect_signature_forms_hyperlinks_warnings() {
    let dir = TempDir::new().unwrap();
    let rich_pdf = dir.path().join("rich.pdf");
    create_text_pdf(&rich_pdf, &["Signed & Linked"]);

    let mut doc = Document::load(&rich_pdf).unwrap();
    let sig_id = doc.add_object(dictionary! {
        "Type" => "Sig",
        "Filter" => "Adobe.PPKLite",
        "ByteRange" => vec![0.into(), 10.into(), 20.into(), 30.into()],
    });
    let acro_id = doc.add_object(dictionary! {
        "SigFlags" => 3,
        "Fields" => vec![Object::Reference(sig_id)],
    });
    let _link_id = doc.add_object(dictionary! {
        "Type" => "Annot",
        "Subtype" => "Link",
        "A" => dictionary! {
            "S" => "URI",
            "URI" => Object::string_literal("https://example.com"),
        },
    });

    if let Ok(catalog_id) = doc.trailer.get(b"Root").and_then(|o| o.as_reference()) {
        if let Ok(Object::Dictionary(cat)) = doc.get_object_mut(catalog_id) {
            cat.set("AcroForm", Object::Reference(acro_id));
        }
    }
    doc.save(&rich_pdf).unwrap();

    let info = inspect_pdf(&rich_pdf).unwrap();
    assert!(info.has_signature);
    assert!(info.has_forms);
    assert!(info.has_hyperlinks);
    assert!(info.warnings.len() >= 3);
}

#[test]
fn test_clean_cancellation_leaves_no_temp_files() {
    let dir = TempDir::new().unwrap();
    let pdf1 = dir.path().join("a.pdf");
    let pdf2 = dir.path().join("b.pdf");
    let out_dir = dir.path().join("out");

    create_text_pdf(&pdf1, &["A"]);
    create_text_pdf(&pdf2, &["B"]);

    let cancel = AtomicBool::new(true);
    let err = merge_pdfs(
        &[pdf1, pdf2],
        &PdfMergeOptions {
            output_dir: out_dir.display().to_string(),
            output_name: Some("should_not_exist".to_string()),
        },
        "job-cancel-1",
        &cancel,
        |_, _| {},
    )
    .unwrap_err();
    assert_eq!(err.error_code(), "cancelled");

    let leftovers: Vec<PathBuf> = fs::read_dir(&out_dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with(".jettkit-tmp-"))
                .unwrap_or(false)
        })
        .collect();
    assert!(leftovers.is_empty(), "leftover temp files: {:?}", leftovers);
}
