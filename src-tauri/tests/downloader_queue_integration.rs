use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use jettkit_lib::engines::downloader::{
    validate_and_sanitize_url, AudioOutputFormat, DownloadMediaMode, DownloadMediaOptions,
    QualityPresetId,
};
use jettkit_lib::jobs::{JobManager, NoopEventSink};
use jettkit_lib::storage::{NewJob, NewJobInput, Storage};

fn temp_test_dir(prefix: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "jettkit-{}-{}",
        prefix,
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&dir).expect("create temp test dir");
    dir
}

#[tokio::test]
async fn downloader_queue_sanitizes_sensitive_url_before_sqlite_persistence() {
    let root = temp_test_dir("dl-queue-sanitize");
    let db_path = root.join("test.db");
    let out_dir = root.join("out");
    std::fs::create_dir_all(&out_dir).unwrap();

    let storage = Arc::new(Storage::open(&db_path).expect("open sqlite"));
    let raw_url = "https://www.youtube.com/watch?v=dQw4w9WgXcQ&token=SECRET_TOK&sig=PRIVATE_SIG&cookie=MY_COOKIE";
    let validated = validate_and_sanitize_url(raw_url).expect("valid youtube url");

    assert!(!validated.sanitized_url.contains("SECRET_TOK"));
    assert!(!validated.sanitized_url.contains("PRIVATE_SIG"));
    assert!(!validated.sanitized_url.contains("MY_COOKIE"));
    assert!(validated.sanitized_url.contains("v=dQw4w9WgXcQ"));

    let opts = DownloadMediaOptions {
        title: None,
        url: validated.sanitized_url.clone(),
        output_dir: out_dir.clone(),
        mode: DownloadMediaMode::Video,
        quality: QualityPresetId::P720,
        audio_format: AudioOutputFormat::Mp3,
        custom_filename: Some("safe-clip".to_string()),
            estimated_bytes: None,
    };

    let job_id = format!("job-{}", uuid::Uuid::new_v4());
    let new_job = NewJob {
        id: job_id.clone(),
        title: "Safe Clip".to_string(),
        operation: "media_download".to_string(),
        operation_label: "Download video (720p MP4)".to_string(),
        output_dir: out_dir.display().to_string(),
        options_json: serde_json::to_string(&opts).unwrap(),
        input: NewJobInput {
            id: format!("in-{}", uuid::Uuid::new_v4()),
            source_name: validated.sanitized_url.clone(),
            source_path: validated.sanitized_url.clone(),
            size_bytes: 0,
            mime_type: "video/mp4".to_string(),
            width: None,
            height: None,
            has_alpha: None,
        },
    };

    let inserted = storage.insert_job(&new_job).expect("insert job");
    assert_eq!(inserted.operation, "media_download");
    assert!(!inserted.source_name.contains("SECRET_TOK"));
    assert!(!inserted.source_path.contains("PRIVATE_SIG"));
    assert!(!inserted.options_json.contains("MY_COOKIE"));

    let _ = std::fs::remove_dir_all(&root);
}

#[tokio::test]
async fn downloader_worker_handles_invalid_options_gracefully_and_marks_failed() {
    let root = temp_test_dir("dl-queue-worker");
    let db_path = root.join("test.db");
    let out_dir = root.join("out");
    std::fs::create_dir_all(&out_dir).unwrap();

    let storage = Arc::new(Storage::open(&db_path).expect("open sqlite"));
    let manager = JobManager::start(Arc::clone(&storage), Arc::new(NoopEventSink));

    let job_id = format!("job-{}", uuid::Uuid::new_v4());
    let new_job = NewJob {
        id: job_id.clone(),
        title: "Broken Download".to_string(),
        operation: "media_download".to_string(),
        operation_label: "Download video (Best Available MP4)".to_string(),
        output_dir: out_dir.display().to_string(),
        options_json: "{invalid-json".to_string(),
        input: NewJobInput {
            id: format!("in-{}", uuid::Uuid::new_v4()),
            source_name: "https://www.youtube.com/watch?v=test".to_string(),
            source_path: "https://www.youtube.com/watch?v=test".to_string(),
            size_bytes: 0,
            mime_type: "video/mp4".to_string(),
            width: None,
            height: None,
            has_alpha: None,
        },
    };

    manager.enqueue(&new_job).expect("enqueue job");

    let deadline = Instant::now() + Duration::from_secs(5);
    let final_job = loop {
        if let Ok(Some(j)) = storage.get_job(&job_id) {
            if j.status == "failed" || j.status == "completed" || j.status == "cancelled" {
                break j;
            }
        }
        assert!(Instant::now() < deadline, "timed out waiting for worker");
        tokio::time::sleep(Duration::from_millis(50)).await;
    };

    assert_eq!(final_job.status, "failed");
    assert_eq!(final_job.error_code.as_deref(), Some("parse_error"));
    assert!(final_job.error_message.is_some());

    let _ = std::fs::remove_dir_all(&root);
}
