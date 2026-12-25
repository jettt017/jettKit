use std::sync::Arc;
use std::time::Duration;

use jettkit_lib::commands::AppSettingsDto;
use jettkit_lib::jobs::{clamp_concurrency, JobManager, NoopEventSink};
use jettkit_lib::storage::{NewJob, NewJobInput, Storage};

fn temp_test_dir(prefix: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("jettkit-m61-{}-{}", prefix, uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("create temp test dir");
    dir
}

fn sample_job(id: &str, output_dir: &str) -> NewJob {
    NewJob {
        id: id.to_string(),
        title: format!("Test Job {}", id),
        operation: "image_convert".to_string(),
        operation_label: "Convert to WebP".to_string(),
        output_dir: output_dir.to_string(),
        options_json: r##"{"targetFormat":"webp","quality":82,"resizeEnabled":false,"lockAspectRatio":true,"jpegBackground":"#ffffff","outputDir":""}"##.to_string(),
        input: NewJobInput {
            id: format!("in-{}", id),
            source_name: "sample.png".to_string(),
            source_path: "C:\\nonexistent\\sample.png".to_string(),
            size_bytes: 1024,
            mime_type: "image/png".to_string(),
            width: Some(100),
            height: Some(100),
            has_alpha: Some(true),
        },
    }
}

#[test]
fn test_settings_normalization_and_legacy_compatibility() {
    let def = AppSettingsDto::default();
    assert_eq!(def.max_concurrency, 1);
    assert_eq!(def.transparency_mode, "system");
    assert!(!def.reduced_transparency);
    assert_eq!(def.hardware_acceleration, "auto");

    // Legacy JSON without transparencyMode (reducedTransparency = true -> "reduced")
    let legacy_reduced: AppSettingsDto = serde_json::from_str(
        r#"{"theme":"dark","defaultOutputDir":"C:\\Out","maxConcurrency":5,"reducedMotion":true,"reducedTransparency":true,"hardwareAcceleration":"invalid"}"#,
    )
    .expect("parse legacy json");
    let norm = legacy_reduced.normalize(true);
    assert_eq!(norm.max_concurrency, 2);
    assert_eq!(norm.transparency_mode, "reduced");
    assert!(norm.reduced_transparency);
    assert_eq!(norm.hardware_acceleration, "auto");

    // Legacy JSON without transparencyMode (reducedTransparency = false -> "system")
    let legacy_default: AppSettingsDto = serde_json::from_str(
        r#"{"theme":"system","defaultOutputDir":"C:\\Out","maxConcurrency":0,"reducedMotion":false,"reducedTransparency":false,"hardwareAcceleration":"cpu_only"}"#,
    )
    .expect("parse legacy json");
    let norm2 = legacy_default.normalize(true);
    assert_eq!(norm2.max_concurrency, 1);
    assert_eq!(norm2.transparency_mode, "system");
    assert!(!norm2.reduced_transparency);
    assert_eq!(norm2.hardware_acceleration, "cpu_only");

    // Explicit Full Transparency mode
    let mut full = AppSettingsDto::default();
    full.transparency_mode = "full".to_string();
    full.reduced_transparency = true; // should be synced to false
    let norm_full = full.normalize(false);
    assert_eq!(norm_full.transparency_mode, "full");
    assert!(!norm_full.reduced_transparency);
}

#[tokio::test]
async fn test_job_manager_concurrency_default_and_clamping() {
    assert_eq!(clamp_concurrency(0), 1);
    assert_eq!(clamp_concurrency(1), 1);
    assert_eq!(clamp_concurrency(2), 2);
    assert_eq!(clamp_concurrency(3), 2);
    assert_eq!(clamp_concurrency(99), 2);

    let dir = temp_test_dir("concurrency");
    let db_path = dir.join("jettkit.db");
    let storage = Arc::new(Storage::open(&db_path).expect("open db"));

    // Default concurrency is 1
    let manager = JobManager::start(Arc::clone(&storage), Arc::new(NoopEventSink));
    assert_eq!(manager.max_concurrency(), 1);
    assert!(!manager.has_active_jobs());

    // Dynamic update respects 1..=2 bounds
    assert_eq!(manager.set_max_concurrency(2), 2);
    assert_eq!(manager.max_concurrency(), 2);
    assert_eq!(manager.set_max_concurrency(5), 2);
    assert_eq!(manager.max_concurrency(), 2);
    assert_eq!(manager.set_max_concurrency(0), 1);
    assert_eq!(manager.max_concurrency(), 1);

    // Persisted setting in SQLite is loaded and clamped on next JobManager::start
    storage
        .set_setting(
            "app_settings",
            r#"{"theme":"light","defaultOutputDir":"C:\\Out","maxConcurrency":9,"reducedMotion":false,"reducedTransparency":false,"transparencyMode":"system","hardwareAcceleration":"auto"}"#,
        )
        .expect("save setting");
    let manager2 = JobManager::start(Arc::clone(&storage), Arc::new(NoopEventSink));
    assert_eq!(manager2.max_concurrency(), 2);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_storage_claim_next_queued_job_is_atomic_and_unique() {
    let dir = temp_test_dir("claim");
    let db_path = dir.join("jettkit.db");
    let storage = Storage::open(&db_path).expect("open db");

    storage
        .insert_job(&sample_job("job-a", &dir.display().to_string()))
        .expect("insert job-a");
    storage
        .insert_job(&sample_job("job-b", &dir.display().to_string()))
        .expect("insert job-b");

    let first = storage.claim_next_queued_job().expect("claim 1");
    let second = storage.claim_next_queued_job().expect("claim 2");
    let third = storage.claim_next_queued_job().expect("claim 3");

    assert!(first.is_some());
    assert!(second.is_some());
    assert_ne!(first, second);
    assert!(third.is_none());
    assert_eq!(storage.count_active_jobs().expect("count active"), 2);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_startup_interrupted_recovery_and_requeue() {
    let dir = temp_test_dir("interrupted");
    let db_path = dir.join("jettkit.db");
    {
        let storage = Storage::open(&db_path).expect("open db");
        storage
            .insert_job(&sample_job("job-crash", &dir.display().to_string()))
            .expect("insert job");
        storage
            .update_job_state("job-crash", "running", "Encoding...", Some(42), Some(10), None, None)
            .expect("mark running");
    }

    // Reopen simulates app restart after crash
    let storage = Storage::open(&db_path).expect("reopen db");
    let recovered = storage
        .get_job("job-crash")
        .expect("get job")
        .expect("job exists");
    assert_eq!(recovered.status, "interrupted");
    assert!(recovered.error_message.is_some());

    let requeued = storage
        .requeue_job("job-crash", None)
        .expect("requeue interrupted job");
    assert_eq!(requeued.status, "queued");
    assert!(requeued.error_message.is_none());

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn test_preflight_output_dir_validation_rejects_unwritable_path() {
    let dir = temp_test_dir("preflight");
    let db_path = dir.join("jettkit.db");
    // Create a regular file and pass it as output_dir so create_dir_all / write probe must fail
    let file_as_dir = dir.join("not-a-directory.txt");
    std::fs::write(&file_as_dir, b"blocking file").expect("write blocking file");

    let storage = Arc::new(Storage::open(&db_path).expect("open db"));
    let manager = JobManager::start(Arc::clone(&storage), Arc::new(NoopEventSink));

    manager
        .enqueue(&sample_job("job-bad-dir", &file_as_dir.display().to_string()))
        .expect("enqueue job");

    // Wait briefly for worker to run pre-flight check
    let mut final_status = String::new();
    let mut final_code = None;
    for _ in 0..30 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        if let Ok(Some(j)) = storage.get_job("job-bad-dir") {
            if j.status == "failed" {
                final_status = j.status;
                final_code = j.error_code;
                break;
            }
        }
    }

    assert_eq!(final_status, "failed");
    assert_eq!(final_code.as_deref(), Some("output_folder_unavailable"));
    assert!(!manager.has_active_jobs());

    let _ = std::fs::remove_dir_all(&dir);
}
