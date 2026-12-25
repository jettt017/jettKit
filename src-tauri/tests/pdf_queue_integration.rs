use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use jettkit_lib::engines::pdf::{
    encode_base64, PdfCompressionPreset, PdfJobOptions, PdfSplitMode,
};
use jettkit_lib::jobs::{JobManager, NoopEventSink};
use jettkit_lib::storage::{NewJob, NewJobInput, Storage};
use lopdf::{dictionary, content::Content, Document, Object, Stream};

fn create_sample_pdf(path: &PathBuf, pages: usize) {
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
    for i in 1..=pages {
        let content = Content {
            operations: vec![
                lopdf::content::Operation::new("BT", vec![]),
                lopdf::content::Operation::new("Tf", vec!["F1".into(), 14.into()]),
                lopdf::content::Operation::new("Td", vec![72.into(), 720.into()]),
                lopdf::content::Operation::new(
                    "Tj",
                    vec![Object::string_literal(format!("JettKit Queue Page {}", i))],
                ),
                lopdf::content::Operation::new("ET", vec![]),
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
        kids.push(page_id.into());
    }

    let pages_dict = dictionary! {
        "Type" => "Pages",
        "Kids" => kids,
        "Count" => pages as i64,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages_dict));

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);
    doc.save(path).expect("failed to save sample pdf");
}

async fn wait_for_terminal(storage: &Storage, job_id: &str) -> jettkit_lib::storage::JobRecord {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let rec = storage
            .get_job(job_id)
            .expect("db read failed")
            .expect("job not found");
        if matches!(rec.status.as_str(), "completed" | "failed" | "cancelled") {
            return rec;
        }
        assert!(
            Instant::now() < deadline,
            "Timed out waiting for job {} (last status: {})",
            job_id,
            rec.status
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[tokio::test]
async fn pdf_queue_executes_merge_rotate_compress_and_records_history() {
    let temp = tempfile::tempdir().expect("tempdir");
    let db_path = temp.path().join("queue_pdf_test.db");
    let out_dir = temp.path().join("out");
    std::fs::create_dir_all(&out_dir).unwrap();

    let pdf_a = temp.path().join("doc_a.pdf");
    let pdf_b = temp.path().join("doc_b.pdf");
    create_sample_pdf(&pdf_a, 2);
    create_sample_pdf(&pdf_b, 2);

    let storage = Arc::new(Storage::open(&db_path).expect("open sqlite"));
    let manager = JobManager::start(Arc::clone(&storage), Arc::new(NoopEventSink));

    // 1. Merge job
    let merge_opts = PdfJobOptions {
        mode: "merge".to_string(),
        output_dir: out_dir.display().to_string(),
        output_name: Some("merged_q.pdf".to_string()),
        output_prefix: None,
        merge_paths: Some(vec![
            pdf_a.display().to_string(),
            pdf_b.display().to_string(),
        ]),
        split_mode: None,
        page_ranges: None,
        page_order: None,
        rotate_angle: None,
        page_size: None,
        orientation: None,
        margin_pt: None,
        image_format: None,
        dpi: None,
        quality: None,
        compression_preset: None,
        keep_source_if_larger: None,
    };

    let merge_job_id = "job-pdf-merge-1".to_string();
    manager
        .enqueue(&NewJob {
            id: merge_job_id.clone(),
            title: "doc_a.pdf".to_string(),
            operation: "pdf_merge".to_string(),
            operation_label: "Merge PDFs".to_string(),
            output_dir: out_dir.display().to_string(),
            options_json: serde_json::to_string(&merge_opts).unwrap(),
            input: NewJobInput {
                id: "in-merge-1".to_string(),
                source_name: "doc_a.pdf".to_string(),
                source_path: pdf_a.display().to_string(),
                size_bytes: std::fs::metadata(&pdf_a).unwrap().len(),
                mime_type: "application/pdf".to_string(),
                width: None,
                height: None,
                has_alpha: None,
            },
        })
        .expect("enqueue merge");

    let merge_done = wait_for_terminal(&storage, &merge_job_id).await;
    assert_eq!(merge_done.status, "completed", "merge failed: {:?}", merge_done.error_message);

    // 2. Rotate 90 deg job
    let rotate_opts = PdfJobOptions {
        mode: "rotate".to_string(),
        output_dir: out_dir.display().to_string(),
        output_name: Some("rotated_q.pdf".to_string()),
        output_prefix: None,
        merge_paths: None,
        split_mode: None,
        page_ranges: Some("1-2".to_string()),
        page_order: None,
        rotate_angle: Some(90),
        page_size: None,
        orientation: None,
        margin_pt: None,
        image_format: None,
        dpi: None,
        quality: None,
        compression_preset: None,
        keep_source_if_larger: None,
    };

    let rotate_job_id = "job-pdf-rotate-1".to_string();
    manager
        .enqueue(&NewJob {
            id: rotate_job_id.clone(),
            title: "doc_a.pdf".to_string(),
            operation: "pdf_rotate".to_string(),
            operation_label: "Rotate PDF pages".to_string(),
            output_dir: out_dir.display().to_string(),
            options_json: serde_json::to_string(&rotate_opts).unwrap(),
            input: NewJobInput {
                id: "in-rotate-1".to_string(),
                source_name: "doc_a.pdf".to_string(),
                source_path: pdf_a.display().to_string(),
                size_bytes: std::fs::metadata(&pdf_a).unwrap().len(),
                mime_type: "application/pdf".to_string(),
                width: None,
                height: None,
                has_alpha: None,
            },
        })
        .expect("enqueue rotate");

    let rotate_done = wait_for_terminal(&storage, &rotate_job_id).await;
    assert_eq!(rotate_done.status, "completed", "rotate failed: {:?}", rotate_done.error_message);

    // 3. Compress job
    let compress_opts = PdfJobOptions {
        mode: "compress".to_string(),
        output_dir: out_dir.display().to_string(),
        output_name: Some("compressed_q.pdf".to_string()),
        output_prefix: None,
        merge_paths: None,
        split_mode: None,
        page_ranges: None,
        page_order: None,
        rotate_angle: None,
        page_size: None,
        orientation: None,
        margin_pt: None,
        image_format: None,
        dpi: None,
        quality: None,
        compression_preset: Some(PdfCompressionPreset::Balanced),
        keep_source_if_larger: Some(true),
    };

    let compress_job_id = "job-pdf-compress-1".to_string();
    manager
        .enqueue(&NewJob {
            id: compress_job_id.clone(),
            title: "doc_a.pdf".to_string(),
            operation: "pdf_compress".to_string(),
            operation_label: "Compress PDF".to_string(),
            output_dir: out_dir.display().to_string(),
            options_json: serde_json::to_string(&compress_opts).unwrap(),
            input: NewJobInput {
                id: "in-compress-1".to_string(),
                source_name: "doc_a.pdf".to_string(),
                source_path: pdf_a.display().to_string(),
                size_bytes: std::fs::metadata(&pdf_a).unwrap().len(),
                mime_type: "application/pdf".to_string(),
                width: None,
                height: None,
                has_alpha: None,
            },
        })
        .expect("enqueue compress");

    let compress_done = wait_for_terminal(&storage, &compress_job_id).await;
    assert_eq!(compress_done.status, "completed", "compress failed: {:?}", compress_done.error_message);

    // 4. Split job (Range)
    let split_opts = PdfJobOptions {
        mode: "split".to_string(),
        output_dir: out_dir.display().to_string(),
        output_name: None,
        output_prefix: Some("split_q".to_string()),
        merge_paths: None,
        split_mode: Some(PdfSplitMode::Range),
        page_ranges: Some("1".to_string()),
        page_order: None,
        rotate_angle: None,
        page_size: None,
        orientation: None,
        margin_pt: None,
        image_format: None,
        dpi: None,
        quality: None,
        compression_preset: None,
        keep_source_if_larger: None,
    };

    let split_job_id = "job-pdf-split-1".to_string();
    manager
        .enqueue(&NewJob {
            id: split_job_id.clone(),
            title: "doc_a.pdf".to_string(),
            operation: "pdf_split".to_string(),
            operation_label: "Split PDF".to_string(),
            output_dir: out_dir.display().to_string(),
            options_json: serde_json::to_string(&split_opts).unwrap(),
            input: NewJobInput {
                id: "in-split-1".to_string(),
                source_name: "doc_a.pdf".to_string(),
                source_path: pdf_a.display().to_string(),
                size_bytes: std::fs::metadata(&pdf_a).unwrap().len(),
                mime_type: "application/pdf".to_string(),
                width: None,
                height: None,
                has_alpha: None,
            },
        })
        .expect("enqueue split");

    let split_done = wait_for_terminal(&storage, &split_job_id).await;
    assert_eq!(split_done.status, "completed", "split failed: {:?}", split_done.error_message);

    // Verify all 4 jobs are recorded in persistent History
    let history = storage.list_history().expect("list history");
    assert_eq!(history.len(), 4);
    assert!(history.iter().all(|h| h.file_exists));
}

#[test]
fn base64_encoder_matches_rfc4648_vectors() {
    assert_eq!(encode_base64(b""), "");
    assert_eq!(encode_base64(b"f"), "Zg==");
    assert_eq!(encode_base64(b"fo"), "Zm8=");
    assert_eq!(encode_base64(b"foo"), "Zm9v");
    assert_eq!(encode_base64(b"JettKit"), "SmV0dEtpdA==");
}
