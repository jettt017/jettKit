use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

use image::{ImageBuffer, ImageReader, Rgba};
use jettkit_lib::engines::image::{convert_to_webp, inspect_image, ImageConvertOptions, ImageEngineError};
use jettkit_lib::jobs::{JobManager, NoopEventSink};
use jettkit_lib::storage::{NewJob, NewJobInput, Storage};
use tempfile::TempDir;

/// Helper to create a real RGBA PNG with transparent and opaque pixels.
fn create_test_rgba_png(path: &Path, width: u32, height: u32) -> Vec<u8> {
    let img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::from_fn(width, height, |x, y| {
        if x < width / 2 {
            // Semi-transparent mint pixel
            Rgba([116, 218, 182, 128])
        } else {
            // Fully transparent pixel on top half, opaque indigo on bottom half
            if y < height / 2 {
                Rgba([0, 0, 0, 0])
            } else {
                Rgba([99, 102, 241, 255])
            }
        }
    });
    img.save(path).expect("failed to save test PNG");
    fs::read(path).expect("failed to read test PNG bytes")
}

#[tokio::test]
async fn test_png_to_webp_worker_collision_and_persistent_history_after_restart() {
    let temp = TempDir::new().unwrap();
    let db_path = temp.path().join("jettkit.db");
    let output_dir = temp.path().join("output");
    let source_path = temp.path().join("hero-logo.png");
    let original_bytes = create_test_rgba_png(&source_path, 64, 48);

    // 1. Inspect PNG
    let inspected = inspect_image(&source_path).expect("inspect_image should succeed");
    assert_eq!(inspected.width, 64);
    assert_eq!(inspected.height, 48);
    assert!(inspected.has_alpha, "PNG should report alpha channel");

    // 2. Start Storage + single-worker JobManager
    let storage = Arc::new(Storage::open(&db_path).expect("open storage"));
    let manager = JobManager::start(Arc::clone(&storage), Arc::new(NoopEventSink));

    let opts = ImageConvertOptions {
        target_format: "webp".to_string(),
        quality: 85,
        resize_enabled: false,
        width: None,
        height: None,
        lock_aspect_ratio: true,
        jpeg_background: None,
        output_dir: output_dir.display().to_string(),
    };
    let opts_json = serde_json::to_string(&opts).unwrap();

    // Enqueue two jobs with the same source to test non-colliding output naming
    for idx in 1..=2 {
        let job = NewJob {
            id: format!("job-test-{}", idx),
            title: inspected.name.clone(),
            operation: "image_convert".to_string(),
            operation_label: "Convert image to WebP".to_string(),
            output_dir: output_dir.display().to_string(),
            options_json: opts_json.clone(),
            input: NewJobInput {
                id: format!("in-test-{}", idx),
                source_name: inspected.name.clone(),
                source_path: inspected.path.clone(),
                size_bytes: inspected.size_bytes,
                mime_type: inspected.mime_type.clone(),
                width: Some(inspected.width),
                height: Some(inspected.height),
                has_alpha: Some(inspected.has_alpha),
            },
        };
        manager.enqueue(&job).expect("enqueue should succeed");
    }

    // Wait for both jobs to complete
    for _ in 0..100 {
        let jobs = storage.list_jobs().unwrap();
        if jobs.iter().all(|j| j.status == "completed") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let jobs = storage.list_jobs().unwrap();
    assert_eq!(jobs.len(), 2);
    assert!(jobs.iter().all(|j| j.status == "completed"));

    // Verify source file is completely untouched
    let after_bytes = fs::read(&source_path).unwrap();
    assert_eq!(original_bytes, after_bytes, "Original PNG must remain untouched");

    // Verify both non-colliding outputs exist and are valid WebP with alpha
    let first_out = output_dir.join("hero-logo.webp");
    let second_out = output_dir.join("hero-logo (1).webp");
    assert!(first_out.exists(), "First output hero-logo.webp should exist");
    assert!(second_out.exists(), "Second output hero-logo (1).webp should exist");

    let decoded = ImageReader::open(&first_out)
        .unwrap()
        .with_guessed_format()
        .unwrap()
        .decode()
        .unwrap();
    assert_eq!(decoded.width(), 64);
    assert_eq!(decoded.height(), 48);
    let rgba = decoded.to_rgba8();
    // Top-right quadrant was fully transparent (alpha == 0)
    assert_eq!(rgba.get_pixel(50, 10)[3], 0, "WebP must preserve transparency");
    // Bottom-right quadrant was opaque (alpha == 255)
    assert_eq!(rgba.get_pixel(50, 40)[3], 255, "WebP must preserve opaque alpha");

    // Simulate application restart: drop manager & storage, reopen SQLite DB
    drop(manager);
    drop(storage);

    let reopened = Storage::open(&db_path).expect("reopen storage after restart");
    let history = reopened.list_history().expect("list history after restart");
    assert_eq!(history.len(), 2);
    assert!(history.iter().all(|h| h.file_exists));
    assert!(history.iter().any(|h| h.output_name == "hero-logo.webp"));
    assert!(history.iter().any(|h| h.output_name == "hero-logo (1).webp"));
}

#[test]
fn test_cancellation_leaves_no_temp_or_corrupt_output() {
    let temp = TempDir::new().unwrap();
    let output_dir = temp.path().join("out");
    let source_path = temp.path().join("cancel-me.png");
    let original_bytes = create_test_rgba_png(&source_path, 32, 32);

    let opts = ImageConvertOptions {
        target_format: "webp".to_string(),
        quality: 80,
        resize_enabled: false,
        width: None,
        height: None,
        lock_aspect_ratio: true,
        jpeg_background: None,
        output_dir: output_dir.display().to_string(),
    };

    let cancel_flag = AtomicBool::new(true);
    let res = convert_to_webp("job-cancel-1", &source_path, &opts, &cancel_flag, |_, _| {});
    assert!(matches!(res, Err(ImageEngineError::Cancelled)));

    // Ensure no output or temp file exists
    if output_dir.exists() {
        let entries: Vec<_> = fs::read_dir(&output_dir).unwrap().collect();
        assert!(entries.is_empty(), "Cancelled job must not leave temp or partial files");
    }
    assert_eq!(original_bytes, fs::read(&source_path).unwrap());
}

#[tokio::test]
async fn test_startup_marks_active_jobs_interrupted_and_retry_succeeds() {
    let temp = TempDir::new().unwrap();
    let db_path = temp.path().join("jettkit.db");
    let output_dir = temp.path().join("out");
    let source_path = temp.path().join("recover.png");
    create_test_rgba_png(&source_path, 40, 40);

    let opts = ImageConvertOptions {
        target_format: "webp".to_string(),
        quality: 80,
        resize_enabled: false,
        width: None,
        height: None,
        lock_aspect_ratio: true,
        jpeg_background: None,
        output_dir: output_dir.display().to_string(),
    };

    {
        let storage = Storage::open(&db_path).unwrap();
        let job = NewJob {
            id: "job-crash-1".to_string(),
            title: "recover.png".to_string(),
            operation: "image_convert".to_string(),
            operation_label: "Convert image to WebP".to_string(),
            output_dir: output_dir.display().to_string(),
            options_json: serde_json::to_string(&opts).unwrap(),
            input: NewJobInput {
                id: "in-crash-1".to_string(),
                source_name: "recover.png".to_string(),
                source_path: source_path.display().to_string(),
                size_bytes: fs::metadata(&source_path).unwrap().len(),
                mime_type: "image/png".to_string(),
                width: Some(40),
                height: Some(40),
                has_alpha: Some(true),
            },
        };
        storage.insert_job(&job).unwrap();
        storage
            .update_job_state("job-crash-1", "running", "Encoding", Some(50), None, None, None)
            .unwrap();
    }

    // Reopen storage simulating restart after crash
    let storage = Arc::new(Storage::open(&db_path).unwrap());
    let crashed = storage.get_job("job-crash-1").unwrap().unwrap();
    assert_eq!(crashed.status, "interrupted");

    // Retry the interrupted job
    let manager = JobManager::start(Arc::clone(&storage), Arc::new(NoopEventSink));
    manager.retry("job-crash-1", None).unwrap();

    for _ in 0..100 {
        let current = storage.get_job("job-crash-1").unwrap().unwrap();
        if current.status == "completed" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let final_job = storage.get_job("job-crash-1").unwrap().unwrap();
    assert_eq!(final_job.status, "completed");
    assert!(output_dir.join("recover.webp").exists());
}
