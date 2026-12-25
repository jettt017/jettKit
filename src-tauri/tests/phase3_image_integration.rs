use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

use image::{ImageBuffer, ImageFormat, ImageReader, Rgba};
use jettkit_lib::engines::image::{
    convert_image, inspect_image, ImageConvertOptions, ImageEngineError,
};
use jettkit_lib::jobs::{JobManager, NoopEventSink};
use jettkit_lib::storage::{NewJob, NewJobInput, Storage};
use tempfile::TempDir;

/// Helper to create a real RGBA PNG with transparent, semi-transparent, and opaque regions.
fn create_test_rgba_png(path: &Path, width: u32, height: u32) -> Vec<u8> {
    let img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::from_fn(width, height, |x, y| {
        if x < width / 2 {
            // Semi-transparent mint pixel
            Rgba([116, 218, 182, 128])
        } else if y < height / 2 {
            // Fully transparent pixel on top-right
            Rgba([0, 0, 0, 0])
        } else {
            // Opaque indigo pixel on bottom-right
            Rgba([99, 102, 241, 255])
        }
    });
    img.save(path).expect("failed to save test PNG");
    fs::read(path).expect("failed to read test PNG bytes")
}

#[tokio::test]
async fn test_png_to_jpeg_flattens_alpha_with_custom_background() {
    let temp = TempDir::new().unwrap();
    let db_path = temp.path().join("jettkit.db");
    let output_dir = temp.path().join("output");
    let source_path = temp.path().join("badge-alpha.png");
    let original_bytes = create_test_rgba_png(&source_path, 64, 48);

    let inspected = inspect_image(&source_path).expect("inspect_image should succeed");
    assert!(inspected.has_alpha);

    let storage = Arc::new(Storage::open(&db_path).expect("open storage"));
    let manager = JobManager::start(Arc::clone(&storage), Arc::new(NoopEventSink));

    let opts = ImageConvertOptions {
        target_format: "jpeg".to_string(),
        quality: 92,
        resize_enabled: false,
        width: None,
        height: None,
        lock_aspect_ratio: true,
        jpeg_background: Some("#FF0000".to_string()),
        output_dir: output_dir.display().to_string(),
    };

    let job = NewJob {
        id: "job-jpeg-1".to_string(),
        title: inspected.name.clone(),
        operation: "image_convert".to_string(),
        operation_label: "Convert image to JPEG".to_string(),
        output_dir: output_dir.display().to_string(),
        options_json: serde_json::to_string(&opts).unwrap(),
        input: NewJobInput {
            id: "in-jpeg-1".to_string(),
            source_name: inspected.name.clone(),
            source_path: inspected.path.clone(),
            size_bytes: inspected.size_bytes,
            mime_type: inspected.mime_type.clone(),
            width: Some(inspected.width),
            height: Some(inspected.height),
            has_alpha: Some(inspected.has_alpha),
        },
    };
    manager.enqueue(&job).expect("enqueue JPEG job");

    for _ in 0..100 {
        let current = storage.get_job("job-jpeg-1").unwrap().unwrap();
        if current.status == "completed" || current.status == "failed" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let final_job = storage.get_job("job-jpeg-1").unwrap().unwrap();
    assert_eq!(
        final_job.status, "completed",
        "JPEG job should complete, error: {:?}",
        final_job.error_message
    );

    // Source PNG must remain untouched
    assert_eq!(original_bytes, fs::read(&source_path).unwrap());

    let out_path = output_dir.join("badge-alpha.jpg");
    assert!(out_path.exists(), "Expected JPEG output badge-alpha.jpg");

    let reader = ImageReader::open(&out_path)
        .unwrap()
        .with_guessed_format()
        .unwrap();
    assert_eq!(reader.format(), Some(ImageFormat::Jpeg));
    let decoded = reader.decode().unwrap().to_rgb8();
    assert_eq!(decoded.dimensions(), (64, 48));

    // Top-right quadrant was fully transparent -> should be flattened to #FF0000 (red)
    let px = decoded.get_pixel(50, 10);
    assert!(px[0] > 220, "Expected red channel > 220, got {}", px[0]);
    assert!(px[1] < 35, "Expected green channel < 35, got {}", px[1]);
    assert!(px[2] < 35, "Expected blue channel < 35, got {}", px[2]);

    // History should record the JPEG output
    let history = storage.list_history().unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].output_name, "badge-alpha.jpg");
    assert!(history[0].file_exists);
}

#[tokio::test]
async fn test_png_to_png_lossless_resize_preserves_alpha() {
    let temp = TempDir::new().unwrap();
    let db_path = temp.path().join("jettkit.db");
    let output_dir = temp.path().join("output");
    let source_path = temp.path().join("sprite.png");
    let original_bytes = create_test_rgba_png(&source_path, 64, 48);

    let inspected = inspect_image(&source_path).expect("inspect_image should succeed");
    let storage = Arc::new(Storage::open(&db_path).expect("open storage"));
    let manager = JobManager::start(Arc::clone(&storage), Arc::new(NoopEventSink));

    let opts = ImageConvertOptions {
        target_format: "png".to_string(),
        quality: 100,
        resize_enabled: true,
        width: Some(32),
        height: Some(24),
        lock_aspect_ratio: true,
        jpeg_background: None,
        output_dir: output_dir.display().to_string(),
    };

    let job = NewJob {
        id: "job-png-1".to_string(),
        title: inspected.name.clone(),
        operation: "image_convert".to_string(),
        operation_label: "Convert image to PNG".to_string(),
        output_dir: output_dir.display().to_string(),
        options_json: serde_json::to_string(&opts).unwrap(),
        input: NewJobInput {
            id: "in-png-1".to_string(),
            source_name: inspected.name.clone(),
            source_path: inspected.path.clone(),
            size_bytes: inspected.size_bytes,
            mime_type: inspected.mime_type.clone(),
            width: Some(inspected.width),
            height: Some(inspected.height),
            has_alpha: Some(inspected.has_alpha),
        },
    };
    manager.enqueue(&job).expect("enqueue PNG job");

    for _ in 0..100 {
        let current = storage.get_job("job-png-1").unwrap().unwrap();
        if current.status == "completed" || current.status == "failed" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let final_job = storage.get_job("job-png-1").unwrap().unwrap();
    assert_eq!(
        final_job.status, "completed",
        "PNG job should complete, error: {:?}",
        final_job.error_message
    );

    // Source PNG must remain untouched
    assert_eq!(original_bytes, fs::read(&source_path).unwrap());

    let out_path = output_dir.join("sprite.png");
    assert!(out_path.exists(), "Expected PNG output sprite.png");

    let reader = ImageReader::open(&out_path)
        .unwrap()
        .with_guessed_format()
        .unwrap();
    assert_eq!(reader.format(), Some(ImageFormat::Png));
    let decoded = reader.decode().unwrap();
    assert_eq!(decoded.width(), 32);
    assert_eq!(decoded.height(), 24);

    let rgba = decoded.to_rgba8();
    // Top-right quadrant remains fully transparent
    assert_eq!(rgba.get_pixel(25, 5)[3], 0, "PNG must preserve transparency");
    // Bottom-right quadrant remains opaque
    assert_eq!(rgba.get_pixel(25, 20)[3], 255, "PNG must preserve opaque alpha");
}

#[test]
fn test_jpeg_and_png_cancellation_and_unsupported_format() {
    let temp = TempDir::new().unwrap();
    let output_dir = temp.path().join("out");
    let source_path = temp.path().join("cancel-src.png");
    create_test_rgba_png(&source_path, 32, 32);

    for fmt in ["jpeg", "png"] {
        let opts = ImageConvertOptions {
            target_format: fmt.to_string(),
            quality: 85,
            resize_enabled: false,
            width: None,
            height: None,
            lock_aspect_ratio: true,
            jpeg_background: Some("#FFFFFF".to_string()),
            output_dir: output_dir.display().to_string(),
        };
        let cancel_flag = AtomicBool::new(true);
        let res = convert_image(
            &format!("job-cancel-{}", fmt),
            &source_path,
            &opts,
            &cancel_flag,
            |_, _| {},
        );
        assert!(matches!(res, Err(ImageEngineError::Cancelled)));
    }

    if output_dir.exists() {
        let entries: Vec<_> = fs::read_dir(&output_dir).unwrap().collect();
        assert!(entries.is_empty(), "Cancelled jobs must not leave temp or partial files");
    }

    let bad_opts = ImageConvertOptions {
        target_format: "bmp".to_string(),
        quality: 85,
        resize_enabled: false,
        width: None,
        height: None,
        lock_aspect_ratio: true,
        jpeg_background: None,
        output_dir: output_dir.display().to_string(),
    };
    let res = convert_image(
        "job-bad-fmt",
        &source_path,
        &bad_opts,
        &AtomicBool::new(false),
        |_, _| {},
    );
    assert!(matches!(res, Err(ImageEngineError::UnsupportedFormat(_))));
}
