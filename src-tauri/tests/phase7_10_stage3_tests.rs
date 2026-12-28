use std::fs;
use std::sync::Arc;

use image::{ImageBuffer, Rgba};
use jettkit_lib::jobs::{JobManager, NoopEventSink};
use jettkit_lib::services::thumbnail_service::{
    ThumbnailCacheConfig, ThumbnailError, ThumbnailKind, ThumbnailRequest, ThumbnailService,
};
use jettkit_lib::storage::{NewJob, NewJobInput, Storage};

fn write_test_png(path: &std::path::Path) {
    let img = ImageBuffer::from_fn(32, 32, |x, y| {
        Rgba([(x * 8) as u8, (y * 8) as u8, 180, 255])
    });
    img.save(path).expect("save test png");
}

#[tokio::test]
async fn history_missing_file_detection_and_cache_invalidation_preserves_original_file() {
    let temp = tempfile::tempdir().expect("tempdir");
    let db_path = temp.path().join("jettkit.db");
    let cache_dir = temp.path().join("thumbs");
    let out_dir = temp.path().join("out");
    fs::create_dir_all(&out_dir).expect("create out dir");

    let storage = Storage::open(&db_path).expect("open storage");
    let thumbs = ThumbnailService::new(ThumbnailCacheConfig::with_dir(cache_dir));

    // 1. Create a real output PNG and record it in History
    let file_a = out_dir.join("sample-a.png");
    write_test_png(&file_a);

    storage
        .insert_job(&NewJob {
            id: "job-a".to_string(),
            title: "sample-a.png".to_string(),
            operation: "image_convert".to_string(),
            operation_label: "Convert image to PNG".to_string(),
            output_dir: out_dir.display().to_string(),
            options_json: "{}".to_string(),
            input: NewJobInput {
                id: "in-a".to_string(),
                source_name: "sample-a.jpg".to_string(),
                source_path: file_a.display().to_string(),
                size_bytes: 1024,
                mime_type: "image/png".to_string(),
                width: Some(32),
                height: Some(32),
                has_alpha: Some(true),
            },
        })
        .expect("insert job-a");
    storage
        .update_job_state("job-a", "completed", "Completed", Some(100), None, None, None)
        .expect("complete job-a");
    storage
        .record_output(
            "out-a",
            "job-a",
            "sample-a.png",
            &file_a.display().to_string(),
            &out_dir.display().to_string(),
            512,
            Some("32×32"),
        )
        .expect("record output-a");

    let hist = storage.list_history().expect("list history");
    assert_eq!(hist.len(), 1);
    assert!(hist[0].file_exists, "existing output file must report file_exists=true");
    assert_eq!(hist[0].output_path, file_a.display().to_string());

    // Generate and cache real thumbnail while file exists
    let thumb_res = thumbs
        .get_or_generate_local(ThumbnailRequest {
            source_path: file_a.display().to_string(),
            kind: ThumbnailKind::Image,
            max_width: 160,
            max_height: 100,
            request_id: None,
        })
        .await
        .expect("generate thumbnail");
    assert_eq!(thumb_res.status, "ready");
    assert!(thumb_res.thumbnail_path.is_some());

    // 2. Delete the file on disk -> History must report file_exists=false and ThumbnailService must NOT serve stale cache
    fs::remove_file(&file_a).expect("delete file_a");
    let hist_after_delete = storage.list_history().expect("list history after delete");
    assert_eq!(hist_after_delete.len(), 1);
    assert!(
        !hist_after_delete[0].file_exists,
        "deleted output file must report file_exists=false"
    );

    let missing_err = thumbs
        .get_or_generate_local(ThumbnailRequest {
            source_path: file_a.display().to_string(),
            kind: ThumbnailKind::Image,
            max_width: 160,
            max_height: 100,
            request_id: None,
        })
        .await
        .expect_err("missing file must not return cached preview");
    assert!(matches!(missing_err, ThumbnailError::SourceNotFound(_)));

    // 3. Removing a history record invalidates cache without ever deleting the original output file on disk
    let file_b = out_dir.join("sample-b.png");
    write_test_png(&file_b);
    storage
        .insert_job(&NewJob {
            id: "job-b".to_string(),
            title: "sample-b.png".to_string(),
            operation: "image_convert".to_string(),
            operation_label: "Convert image to PNG".to_string(),
            output_dir: out_dir.display().to_string(),
            options_json: "{}".to_string(),
            input: NewJobInput {
                id: "in-b".to_string(),
                source_name: "sample-b.jpg".to_string(),
                source_path: file_b.display().to_string(),
                size_bytes: 1024,
                mime_type: "image/png".to_string(),
                width: Some(32),
                height: Some(32),
                has_alpha: Some(true),
            },
        })
        .expect("insert job-b");
    storage
        .update_job_state("job-b", "completed", "Completed", Some(100), None, None, None)
        .expect("complete job-b");
    storage
        .record_output(
            "out-b",
            "job-b",
            "sample-b.png",
            &file_b.display().to_string(),
            &out_dir.display().to_string(),
            512,
            Some("32×32"),
        )
        .expect("record output-b");

    let paths = storage
        .get_history_output_paths(&["out-b".to_string()])
        .expect("get history paths");
    for p in paths {
        thumbs.invalidate_for_source(&p);
    }
    storage
        .delete_history_item("out-b")
        .expect("delete history item");

    assert!(
        file_b.exists(),
        "deleting a history record must NEVER delete the original file on disk"
    );
    let remaining = storage.list_history().expect("list remaining history");
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id, "out-a");
}

#[tokio::test]
async fn queue_cancelled_status_is_distinct_from_failed_and_persists_thumbnail_path() {
    let temp = tempfile::tempdir().expect("tempdir");
    let db_path = temp.path().join("jettkit.db");
    let storage = Arc::new(Storage::open(&db_path).expect("open storage"));

    let thumb_path = temp.path().join("cached_dl_thumb.jpg");
    fs::write(&thumb_path, b"fake-jpeg").expect("write fake thumb");
    let opts_json = serde_json::json!({
        "url": "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
        "thumbnailPath": thumb_path.display().to_string()
    })
    .to_string();

    // Insert job directly via storage so it stays in 'queued' before cancel()
    let inserted = storage
        .insert_job(&NewJob {
            id: "job-cancel-test".to_string(),
            title: "Sample Download".to_string(),
            operation: "media_download".to_string(),
            operation_label: "Download video (1080p MP4)".to_string(),
            output_dir: temp.path().display().to_string(),
            options_json: opts_json,
            input: NewJobInput {
                id: "in-cancel".to_string(),
                source_name: "https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string(),
                source_path: "https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string(),
                size_bytes: 0,
                mime_type: "video/mp4".to_string(),
                width: None,
                height: None,
                has_alpha: None,
            },
        })
        .expect("insert queued job");

    assert_eq!(
        inserted.thumbnail_path.as_deref(),
        Some(thumb_path.to_string_lossy().as_ref()),
        "JobRecord must expose persisted thumbnailPath from options_json"
    );

    // Cancel via JobManager (queued -> cancelled)
    let manager = JobManager::start(Arc::clone(&storage), Arc::new(NoopEventSink));
    let cancelled = manager
        .cancel("job-cancel-test")
        .expect("cancel queued job");

    assert_eq!(cancelled.status, "cancelled");
    assert_eq!(cancelled.stage_label, "Cancelled by user");
    assert_eq!(cancelled.error_code.as_deref(), Some("cancelled"));
    assert!(
        cancelled.error_message.is_none(),
        "user cancellation must not carry a generic failure error_message"
    );

    // Compare against an actual failed job
    storage
        .insert_job(&NewJob {
            id: "job-fail-test".to_string(),
            title: "Corrupt Image".to_string(),
            operation: "image_convert".to_string(),
            operation_label: "Convert image to WebP".to_string(),
            output_dir: temp.path().display().to_string(),
            options_json: "{}".to_string(),
            input: NewJobInput {
                id: "in-fail".to_string(),
                source_name: "corrupt.png".to_string(),
                source_path: temp.path().join("corrupt.png").display().to_string(),
                size_bytes: 128,
                mime_type: "image/png".to_string(),
                width: None,
                height: None,
                has_alpha: None,
            },
        })
        .expect("insert fail job");
    storage
        .update_job_state(
            "job-fail-test",
            "failed",
            "Failed",
            None,
            None,
            Some("Failed to decode image header"),
            Some("decode_error"),
        )
        .expect("mark failed");

    let failed = storage
        .get_job("job-fail-test")
        .expect("get fail job")
        .expect("exists");
    assert_eq!(failed.status, "failed");
    assert_eq!(failed.error_code.as_deref(), Some("decode_error"));
    assert_eq!(
        failed.error_message.as_deref(),
        Some("Failed to decode image header")
    );
    assert_ne!(cancelled.status, failed.status);
    assert_ne!(cancelled.error_code, failed.error_code);
}

#[test]
fn pdf_and_downloader_user_facing_errors_are_consistent_english() {
    use jettkit_lib::engines::downloader::classify_yt_dlp_stderr;

    let samples = [
        classify_yt_dlp_stderr("ERROR: Private video. Sign in if you've been granted access"),
        classify_yt_dlp_stderr("ERROR: Video unavailable"),
        classify_yt_dlp_stderr("ERROR: HTTP Error 429: Too Many Requests"),
        classify_yt_dlp_stderr("ERROR: Unable to download webpage: timed out"),
        classify_yt_dlp_stderr("ERROR: [Instagram] Login required to view this media"),
    ];

    let forbidden_indonesian = [
        "tidak ",
        "gagal ",
        "silakan",
        "berkata sandi",
        "tanda tangan",
        "folder output tidak",
        "akses terbatas",
    ];

    for err in samples {
        let msg = err.to_string().to_lowercase();
        assert!(!msg.is_empty(), "error message must not be empty");
        for word in forbidden_indonesian {
            assert!(
                !msg.contains(word),
                "user-facing error must be pure English, found '{}' in: {}",
                word,
                msg
            );
        }
    }
}

#[test]
fn yt_dlp_capability_cache_deduplicates_concurrent_probes_and_respects_ttl() {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    use jettkit_lib::engines::downloader::{YtDlpBinary, YtDlpCapabilityCache};

    let cache = Arc::new(YtDlpCapabilityCache::new(
        Duration::from_secs(60),
        Duration::from_millis(40),
    ));
    let probe_calls = Arc::new(AtomicUsize::new(0));

    // 1. Concurrent deduplication: 4 threads racing on an empty cache must invoke probe_fn EXACTLY ONCE.
    let mut handles = Vec::new();
    for _ in 0..4 {
        let c = Arc::clone(&cache);
        let calls = Arc::clone(&probe_calls);
        handles.push(std::thread::spawn(move || {
            c.get_or_probe_with(false, || {
                calls.fetch_add(1, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(30));
                Some(YtDlpBinary {
                    path: PathBuf::from(r"D:\jettKit\src-tauri\resources\sidecars\yt-dlp.exe"),
                    version: Some("2026.12.12".to_string()),
                    source: "test".to_string(),
                })
            })
        }));
    }
    for h in handles {
        let res = h.join().expect("thread join");
        assert_eq!(res.unwrap().version.as_deref(), Some("2026.12.12"));
    }
    assert_eq!(
        probe_calls.load(Ordering::SeqCst),
        1,
        "concurrent callers must deduplicate into a single probe"
    );

    // 2. Cached hit within TTL: 0 additional probes
    let hit = cache.get_or_probe_with(false, || {
        probe_calls.fetch_add(1, Ordering::SeqCst);
        None
    });
    assert!(hit.is_some());
    assert_eq!(probe_calls.load(Ordering::SeqCst), 1);

    // 3. Explicit force_refresh bypasses TTL and updates cache
    let refreshed = cache.get_or_probe_with(true, || {
        probe_calls.fetch_add(1, Ordering::SeqCst);
        None
    });
    assert!(refreshed.is_none());
    assert_eq!(probe_calls.load(Ordering::SeqCst), 2);

    // 4. Short failure TTL expires cleanly so transient AV blocks recover without restart
    std::thread::sleep(Duration::from_millis(55));
    let recovered = cache.get_or_probe_with(false, || {
        probe_calls.fetch_add(1, Ordering::SeqCst);
        Some(YtDlpBinary {
            path: PathBuf::from(r"D:\jettKit\src-tauri\resources\sidecars\yt-dlp.exe"),
            version: Some("2026.12.12".to_string()),
            source: "test".to_string(),
        })
    });
    assert!(recovered.is_some());
    assert_eq!(probe_calls.load(Ordering::SeqCst), 3);
}
