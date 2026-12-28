use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use jettkit_lib::engines::downloader::{
    check_available_disk_space, get_yt_dlp_binary, temp_download_dir, AudioOutputFormat,
    DownloadMediaMode, DownloadMediaOptions, DownloaderError, QualityPresetId,
};
use jettkit_lib::engines::ffmpeg::{get_ffmpeg_binaries, probe_media};
use jettkit_lib::files::validate_output_dir;
use jettkit_lib::jobs::{JobManager, NoopEventSink};
use jettkit_lib::storage::{JobRecord, NewJob, NewJobInput, Storage};

fn temp_test_dir(prefix: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "jettkit-m63-{}-{}",
        prefix,
        uuid::Uuid::new_v4()
    ));
    fs::create_dir_all(&dir).expect("create temp test dir");
    dir
}

fn create_valid_png(path: &Path, width: u32, height: u32) -> Vec<u8> {
    let img = image::RgbaImage::from_fn(width, height, |x, y| {
        image::Rgba([(x % 256) as u8, (y % 256) as u8, 180, 255])
    });
    img.save(path).expect("save valid png");
    fs::read(path).expect("read saved png")
}

fn image_convert_job(id: &str, source_path: &Path, output_dir: &Path) -> NewJob {
    let source_name = source_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("input.png")
        .to_string();
    let size_bytes = fs::metadata(source_path).map(|m| m.len()).unwrap_or(0);
    NewJob {
        id: id.to_string(),
        title: format!("Image Job {}", id),
        operation: "image_convert".to_string(),
        operation_label: "Convert to WebP".to_string(),
        output_dir: output_dir.display().to_string(),
        options_json: r##"{"targetFormat":"webp","quality":82,"resizeEnabled":false,"lockAspectRatio":true,"jpegBackground":"#ffffff","outputDir":""}"##.to_string(),
        input: NewJobInput {
            id: format!("in-{}", id),
            source_name,
            source_path: source_path.display().to_string(),
            size_bytes,
            mime_type: "image/png".to_string(),
            width: Some(64),
            height: Some(64),
            has_alpha: Some(true),
        },
    }
}

async fn wait_for_terminal_status(storage: &Storage, job_id: &str, timeout: Duration) -> JobRecord {
    let deadline = Instant::now() + timeout;
    loop {
        if let Ok(Some(j)) = storage.get_job(job_id) {
            if matches!(j.status.as_str(), "completed" | "failed" | "cancelled") {
                return j;
            }
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for job {} to finish",
            job_id
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

fn count_temp_entries(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.starts_with(".jettkit-tmp-")
                || name.starts_with(".jettkit-dl-tmp-")
                || name.ends_with(".part")
        })
        .count()
}

fn generate_test_mp4(dest: &Path, duration_secs: u32) -> Vec<u8> {
    let ffmpeg = get_ffmpeg_binaries()
        .expect("FFmpeg must be installed locally for resilience integration tests");
    let status = Command::new(&ffmpeg.ffmpeg_path)
        .args([
            "-y",
            "-f",
            "lavfi",
            "-i",
            &format!("testsrc2=size=640x360:rate=30:duration={}", duration_secs),
            "-f",
            "lavfi",
            "-i",
            &format!("sine=frequency=440:duration={}", duration_secs),
            "-c:v",
            "libx264",
            "-b:v",
            "3500k",
            "-minrate",
            "3500k",
            "-maxrate",
            "3500k",
            "-bufsize",
            "1000k",
            "-c:a",
            "aac",
            "-b:a",
            "128k",
            "-movflags",
            "+faststart",
        ])
        .arg(dest)
        .status()
        .expect("failed to run ffmpeg");
    assert!(status.success(), "ffmpeg failed to generate test MP4");
    fs::read(dest).expect("failed to read generated MP4")
}

// ============================================================================
// (a) Crash Recovery & Interrupted Jobs on SQLite Restart
// ============================================================================

#[tokio::test]
async fn m63_crash_recovery_marks_active_jobs_interrupted_and_retries_cleanly() {
    let root = temp_test_dir("crash-recovery");
    let db_path = root.join("jettkit.db");
    let out_dir = root.join("out");
    fs::create_dir_all(&out_dir).unwrap();

    let src_png = root.join("original.png");
    let original_bytes = create_valid_png(&src_png, 96, 96);

    // Simulate app running 3 active jobs when a sudden crash occurs
    {
        let storage = Storage::open(&db_path).expect("open db before crash");
        for (id, state) in [
            ("crash-running", "running"),
            ("crash-validating", "validating"),
            ("crash-cancelling", "cancelling"),
        ] {
            storage
                .insert_job(&image_convert_job(id, &src_png, &out_dir))
                .expect("insert job");
            storage
                .update_job_state(id, state, "In progress...", Some(55), Some(4), None, None)
                .expect("set active state");
        }
    }

    // Reopen SQLite (simulating app restart after crash)
    let storage = Arc::new(Storage::open(&db_path).expect("reopen db after crash"));
    for id in ["crash-running", "crash-validating", "crash-cancelling"] {
        let rec = storage.get_job(id).unwrap().unwrap();
        assert_eq!(
            rec.status, "interrupted",
            "job {} should be marked interrupted on startup",
            id
        );
        assert!(rec.error_message.is_some());
    }

    // Retry one interrupted job via JobManager and verify full completion
    let manager = JobManager::start(Arc::clone(&storage), Arc::new(NoopEventSink));
    let requeued = manager
        .retry("crash-running", None)
        .expect("retry interrupted job");
    assert_eq!(requeued.status, "queued");

    let completed = wait_for_terminal_status(&storage, "crash-running", Duration::from_secs(15)).await;
    assert_eq!(completed.status, "completed");
    assert!(!completed.output_name.is_empty());
    let out_path = PathBuf::from(&completed.output_dir).join(&completed.output_name);
    assert!(out_path.exists(), "output WebP should exist");
    assert_eq!(
        fs::read(&src_png).unwrap(),
        original_bytes,
        "original file must remain untouched"
    );
    assert_eq!(count_temp_entries(&out_dir), 0, "0 temp files after retry");

    let _ = fs::remove_dir_all(&root);
}

// ============================================================================
// (b) Storage Full / Disk Guard, Corrupt Files, Missing Input, Read-Only Dir
// ============================================================================

#[test]
fn m63_disk_space_guard_rejects_unrealistic_requirement_and_allows_small() {
    let root = temp_test_dir("disk-guard");
    let small_res = check_available_disk_space(&root, 1024);
    assert!(small_res.is_ok(), "1 KB check should succeed: {:?}", small_res);

    let huge_res = check_available_disk_space(&root, u64::MAX / 2);
    match huge_res {
        Err(DownloaderError::InsufficientStorage(msg)) => {
            assert!(!msg.is_empty());
        }
        other => panic!("expected InsufficientStorage error, got {:?}", other),
    }

    let _ = fs::remove_dir_all(&root);
}

#[tokio::test]
async fn m63_corrupt_files_and_missing_input_fail_cleanly_without_false_success() {
    let root = temp_test_dir("corrupt-missing");
    let db_path = root.join("jettkit.db");
    let out_dir = root.join("out");
    fs::create_dir_all(&out_dir).unwrap();

    let corrupt_png = root.join("corrupt.png");
    fs::write(&corrupt_png, b"definitely-not-a-valid-png-header").unwrap();

    let corrupt_pdf = root.join("corrupt.pdf");
    fs::write(&corrupt_pdf, b"%PDF-1.4\n%%corrupted-body-without-xref").unwrap();

    let missing_png = root.join("deleted_before_run.png");
    create_valid_png(&missing_png, 32, 32);

    let storage = Arc::new(Storage::open(&db_path).expect("open db"));
    let manager = JobManager::start(Arc::clone(&storage), Arc::new(NoopEventSink));

    // 1. Corrupt PNG
    manager
        .enqueue(&image_convert_job("job-corrupt-png", &corrupt_png, &out_dir))
        .unwrap();
    let res_png = wait_for_terminal_status(&storage, "job-corrupt-png", Duration::from_secs(10)).await;
    assert_eq!(res_png.status, "failed");
    assert!(res_png.output_bytes.is_none());
    assert!(res_png.error_message.is_some());

    // 2. Corrupt PDF
    let pdf_job = NewJob {
        id: "job-corrupt-pdf".to_string(),
        title: "Corrupt PDF".to_string(),
        operation: "pdf_compress".to_string(),
        operation_label: "Compress PDF".to_string(),
        output_dir: out_dir.display().to_string(),
        options_json: serde_json::json!({
            "operation": "compress",
            "inputPaths": [corrupt_pdf.display().to_string()],
            "outputDir": out_dir.display().to_string(),
            "compressionPreset": "balanced"
        })
        .to_string(),
        input: NewJobInput {
            id: "in-corrupt-pdf".to_string(),
            source_name: "corrupt.pdf".to_string(),
            source_path: corrupt_pdf.display().to_string(),
            size_bytes: 40,
            mime_type: "application/pdf".to_string(),
            width: None,
            height: None,
            has_alpha: None,
        },
    };
    manager.enqueue(&pdf_job).unwrap();
    let res_pdf = wait_for_terminal_status(&storage, "job-corrupt-pdf", Duration::from_secs(10)).await;
    assert_eq!(res_pdf.status, "failed");
    assert!(res_pdf.output_bytes.is_none());

    // 3. Missing input file (deleted before execution)
    let job_missing = image_convert_job("job-missing-input", &missing_png, &out_dir);
    fs::remove_file(&missing_png).unwrap();
    manager.enqueue(&job_missing).unwrap();
    let res_missing =
        wait_for_terminal_status(&storage, "job-missing-input", Duration::from_secs(10)).await;
    assert_eq!(res_missing.status, "failed");
    assert!(res_missing.output_bytes.is_none());

    assert_eq!(count_temp_entries(&out_dir), 0, "0 temp files left behind");
    let _ = fs::remove_dir_all(&root);
}

#[tokio::test]
async fn m63_readonly_output_folder_rejected_cleanly() {
    let root = temp_test_dir("readonly-dir");
    let db_path = root.join("jettkit.db");
    let ro_dir = root.join("locked_out");
    fs::create_dir_all(&ro_dir).unwrap();

    let src_png = root.join("sample.png");
    create_valid_png(&src_png, 32, 32);

    // Deny write permission on Windows via icacls (Everyone: Write, CreateFiles, CreateDirs)
    let acl_applied = Command::new("icacls")
        .arg(&ro_dir)
        .args(["/deny", "*S-1-1-0:(OI)(CI)(W,WD,AD)"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if acl_applied {
        assert!(
            validate_output_dir(&ro_dir).is_err(),
            "validate_output_dir must reject ACL write-denied folder"
        );

        let storage = Arc::new(Storage::open(&db_path).expect("open db"));
        let manager = JobManager::start(Arc::clone(&storage), Arc::new(NoopEventSink));
        manager
            .enqueue(&image_convert_job("job-ro", &src_png, &ro_dir))
            .unwrap();
        let res = wait_for_terminal_status(&storage, "job-ro", Duration::from_secs(10)).await;
        assert_eq!(res.status, "failed");
        assert_eq!(res.error_code.as_deref(), Some("output_folder_unavailable"));
        assert!(res.output_bytes.is_none());

        // Restore ACL so cleanup succeeds
        let _ = Command::new("icacls")
            .arg(&ro_dir)
            .args(["/remove:d", "*S-1-1-0"])
            .status();
    }

    let _ = fs::remove_dir_all(&root);
}

// ============================================================================
// (c) Unicode Filenames (Emoji, CJK, Spaces, Special Chars) & Long Path Windows
// ============================================================================

#[tokio::test]
async fn m63_unicode_filenames_and_long_windows_path_processing() {
    let root = temp_test_dir("unicode-longpath");
    let db_path = root.join("jettkit.db");

    // 1. Unicode directory & filename (emoji + CJK + accented + double spaces + brackets)
    let unicode_in_dir = root.join("📁 输出  café");
    let unicode_out_dir = root.join("📦 hasil  日本語");
    fs::create_dir_all(&unicode_in_dir).unwrap();
    fs::create_dir_all(&unicode_out_dir).unwrap();

    let unicode_png = unicode_in_dir.join("🎬 テスト  café_naïve [2026] (v1).png");
    let original_bytes = create_valid_png(&unicode_png, 80, 60);

    let storage = Arc::new(Storage::open(&db_path).expect("open db"));
    let manager = JobManager::start(Arc::clone(&storage), Arc::new(NoopEventSink));

    manager
        .enqueue(&image_convert_job("job-unicode", &unicode_png, &unicode_out_dir))
        .unwrap();
    let res = wait_for_terminal_status(&storage, "job-unicode", Duration::from_secs(15)).await;
    assert_eq!(res.status, "completed", "Unicode job failed: {:?}", res.error_message);
    assert!(!res.output_name.is_empty());
    let out_webp = PathBuf::from(&res.output_dir).join(&res.output_name);
    assert!(out_webp.exists());
    let decoded = image::open(&out_webp).expect("decode Unicode WebP output");
    assert_eq!(decoded.width(), 80);
    assert_eq!(decoded.height(), 60);
    assert_eq!(fs::read(&unicode_png).unwrap(), original_bytes);
    assert_eq!(count_temp_entries(&unicode_out_dir), 0);

    // 2. Long Windows path (> 245 chars) using extended-length prefix \\?\
    let mut deep_dir = root.clone();
    for i in 0..8 {
        deep_dir = deep_dir.join(format!("nested_segment_long_folder_name_{:02}", i));
    }
    let extended_deep = PathBuf::from(format!("\\\\?\\{}", deep_dir.display()));
    assert!(
        extended_deep.to_string_lossy().len() > 245,
        "test path should exceed 245 chars, got {}",
        extended_deep.to_string_lossy().len()
    );
    fs::create_dir_all(&extended_deep).expect("create deep extended path");
    assert!(
        validate_output_dir(&extended_deep).is_ok(),
        "validate_output_dir should succeed on extended long path"
    );

    let long_png = extended_deep.join("long_path_source_image.png");
    create_valid_png(&long_png, 48, 48);
    manager
        .enqueue(&image_convert_job("job-longpath", &long_png, &extended_deep))
        .unwrap();
    let res_long = wait_for_terminal_status(&storage, "job-longpath", Duration::from_secs(15)).await;
    assert_eq!(
        res_long.status, "completed",
        "Long path job failed: {:?}",
        res_long.error_message
    );
    assert!(!res_long.output_name.is_empty());
    assert!(PathBuf::from(&res_long.output_dir).join(&res_long.output_name).exists());
    assert_eq!(count_temp_entries(&extended_deep), 0);

    let _ = fs::remove_dir_all(&extended_deep);
    let _ = fs::remove_dir_all(&root);
}

// ============================================================================
// (d) Concurrent Heavy Jobs (max = 2) & Clean Mid-Execution Cancellation
// ============================================================================

#[tokio::test]
async fn m63_concurrent_heavy_jobs_max_2_and_clean_cancellation_zero_orphans() {
    if get_ffmpeg_binaries().is_none() {
        eprintln!("Skipping concurrent FFmpeg test: FFmpeg not installed");
        return;
    }

    let root = temp_test_dir("concurrent-cancel");
    let db_path = root.join("jettkit.db");
    let out_dir = root.join("out");
    fs::create_dir_all(&out_dir).unwrap();

    let vid1 = root.join("clip1.mp4");
    let vid2 = root.join("clip2.mp4");
    let _ = generate_test_mp4(&vid1, 2);
    let _ = generate_test_mp4(&vid2, 2);

    let storage = Arc::new(Storage::open(&db_path).expect("open db"));
    let manager = JobManager::start(Arc::clone(&storage), Arc::new(NoopEventSink));
    assert_eq!(manager.set_max_concurrency(2), 2);

    let make_video_job = |id: &str, src: &Path, preset: &str| NewJob {
        id: id.to_string(),
        title: format!("Video {}", id),
        operation: "video_convert".to_string(),
        operation_label: "Convert Video".to_string(),
        output_dir: out_dir.display().to_string(),
        options_json: serde_json::json!({
            "mode": "convert",
            "codec": "h264",
            "preset": preset,
            "audioBitrateKbps": 128,
            "outputDir": out_dir.display().to_string()
        })
        .to_string(),
        input: NewJobInput {
            id: format!("in-{}", id),
            source_name: src.file_name().unwrap().to_string_lossy().to_string(),
            source_path: src.display().to_string(),
            size_bytes: fs::metadata(src).unwrap().len(),
            mime_type: "video/mp4".to_string(),
            width: Some(640),
            height: Some(360),
            has_alpha: None,
        },
    };

    // Enqueue 2 heavy video jobs concurrently (max_concurrency = 2)
    manager.enqueue(&make_video_job("vid-par-1", &vid1, "fast")).unwrap();
    manager.enqueue(&make_video_job("vid-par-2", &vid2, "fast")).unwrap();

    let (r1, r2) = tokio::join!(
        wait_for_terminal_status(&storage, "vid-par-1", Duration::from_secs(60)),
        wait_for_terminal_status(&storage, "vid-par-2", Duration::from_secs(60)),
    );
    assert_eq!(r1.status, "completed", "vid-par-1 failed: {:?}", r1.error_message);
    assert_eq!(r2.status, "completed", "vid-par-2 failed: {:?}", r2.error_message);
    assert!(!r1.output_name.is_empty());
    assert!(!r2.output_name.is_empty());
    assert!(probe_media(&PathBuf::from(&r1.output_dir).join(&r1.output_name)).is_ok());
    assert!(probe_media(&PathBuf::from(&r2.output_dir).join(&r2.output_name)).is_ok());
    assert_eq!(count_temp_entries(&out_dir), 0);

    // Mid-execution cancellation on a heavier encode job
    let vid_long = root.join("clip_long.mp4");
    let _ = generate_test_mp4(&vid_long, 6);
    manager
        .enqueue(&make_video_job("vid-cancel-mid", &vid_long, "veryslow"))
        .unwrap();

    // Wait until job starts running
    let start_deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < start_deadline {
        if let Ok(Some(j)) = storage.get_job("vid-cancel-mid") {
            if j.status == "running" {
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
    tokio::time::sleep(Duration::from_millis(150)).await;

    manager.cancel("vid-cancel-mid").expect("cancel running video job");
    let cancelled =
        wait_for_terminal_status(&storage, "vid-cancel-mid", Duration::from_secs(15)).await;
    assert_eq!(cancelled.status, "cancelled");
    assert!(cancelled.output_bytes.is_none());
    assert!(!manager.has_active_jobs());

    // Allow brief OS handle release, then assert 0 temp files
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(
        count_temp_entries(&out_dir),
        0,
        "0 temp files must remain after mid-execution cancel"
    );

    let _ = fs::remove_dir_all(&root);
}

// ============================================================================
// (e) End-to-End Downloader Recovery via JobManager Queue + Retry (Range 206)
// ============================================================================

struct LoopbackStats {
    requests: Mutex<Vec<Option<u64>>>,
    bytes_sent: Mutex<Vec<usize>>,
    allow_resume: AtomicBool,
    stop: AtomicBool,
}

fn spawn_drop_then_resume_server(
    payload: Arc<Vec<u8>>,
) -> (String, Arc<LoopbackStats>, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback server");
    let addr = listener.local_addr().unwrap();
    listener.set_nonblocking(true).unwrap();

    let stats = Arc::new(LoopbackStats {
        requests: Mutex::new(Vec::new()),
        bytes_sent: Mutex::new(Vec::new()),
        allow_resume: AtomicBool::new(false),
        stop: AtomicBool::new(false),
    });
    let stats_c = Arc::clone(&stats);
    let get_count = Arc::new(AtomicUsize::new(0));
    let dropped_once = Arc::new(AtomicBool::new(false));

    let handle = thread::spawn(move || {
        while !stats_c.stop.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

                    let mut reader = BufReader::new(stream.try_clone().unwrap());
                    let mut req_line = String::new();
                    if reader.read_line(&mut req_line).is_err() || req_line.is_empty() {
                        continue;
                    }
                    let is_head = req_line.starts_with("HEAD ");
                    let mut range_start: Option<u64> = None;
                    loop {
                        let mut line = String::new();
                        if reader.read_line(&mut line).unwrap_or(0) == 0 {
                            break;
                        }
                        let trimmed = line.trim();
                        if trimmed.is_empty() {
                            break;
                        }
                        if let Some(val) = trimmed
                            .strip_prefix("Range:")
                            .or_else(|| trimmed.strip_prefix("range:"))
                        {
                            if let Some(spec) = val.trim().strip_prefix("bytes=") {
                                if let Some(s) = spec.split('-').next() {
                                    if let Ok(n) = s.trim().parse::<u64>() {
                                        range_start = Some(n);
                                    }
                                }
                            }
                        }
                    }

                    let total = payload.len();
                    if is_head {
                        let hdr = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                            total
                        );
                        let _ = stream.write_all(hdr.as_bytes());
                        let _ = stream.flush();
                        continue;
                    }

                    let idx = get_count.fetch_add(1, Ordering::SeqCst);
                    stats_c.requests.lock().unwrap().push(range_start);
                    let mut sent = 0usize;

                    if let Some(start) = range_start {
                        if !stats_c.allow_resume.load(Ordering::SeqCst) {
                            // Keep dropping during attempt 1's internal yt-dlp retries so
                            // attempt 1 terminates as a real transient failure in SQLite.
                            drop(stream);
                            stats_c.bytes_sent.lock().unwrap().push(0);
                            continue;
                        }
                        let start_u = (start as usize).min(total);
                        let rem = &payload[start_u..];
                        let hdr = format!(
                            "HTTP/1.1 206 Partial Content\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nContent-Range: bytes {}-{}/{}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                            rem.len(),
                            start_u,
                            total.saturating_sub(1),
                            total
                        );
                        let _ = stream.write_all(hdr.as_bytes());
                        for chunk in rem.chunks(64 * 1024) {
                            if stream.write_all(chunk).is_err() {
                                break;
                            }
                            sent += chunk.len();
                        }
                        let _ = stream.flush();
                    } else if idx == 0 {
                        // First GET: yt-dlp generic extractor probe
                        let hdr = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                            total
                        );
                        let _ = stream.write_all(hdr.as_bytes());
                        for chunk in payload.chunks(32 * 1024) {
                            if stream.write_all(chunk).is_err() {
                                break;
                            }
                            sent += chunk.len();
                        }
                        let _ = stream.flush();
                    } else {
                        // Download GET: stream ~45% then drop TCP abruptly
                        let cut = (total * 45) / 100;
                        let hdr = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                            total
                        );
                        let _ = stream.write_all(hdr.as_bytes());
                        let mut should_drop = false;
                        for chunk in payload.chunks(32 * 1024) {
                            if stream.write_all(chunk).is_err() {
                                break;
                            }
                            sent += chunk.len();
                            if sent >= cut && !dropped_once.swap(true, Ordering::SeqCst) {
                                should_drop = true;
                                break;
                            }
                        }
                        let _ = stream.flush();
                        if should_drop {
                            drop(stream);
                        }
                    }

                    stats_c.bytes_sent.lock().unwrap().push(sent);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(15));
                }
                Err(_) => break,
            }
        }
    });

    (format!("http://{}/resume-sample.mp4", addr), stats, handle)
}

#[tokio::test]
async fn m63_e2e_downloader_queue_retry_range_resume_via_job_manager() {
    if get_yt_dlp_binary().is_none() || get_ffmpeg_binaries().is_none() {
        eprintln!("Skipping E2E downloader test: yt-dlp or FFmpeg not installed");
        return;
    }

    let root = temp_test_dir("e2e-dl-retry");
    let db_path = root.join("jettkit.db");
    let out_dir = root.join("out");
    fs::create_dir_all(&out_dir).unwrap();

    let src_mp4 = root.join("source.mp4");
    let payload = Arc::new(generate_test_mp4(&src_mp4, 4));
    assert!(payload.len() >= 1_000_000, "test MP4 must be >= 1 MB");

    let (url, stats, server_handle) = spawn_drop_then_resume_server(Arc::clone(&payload));

    let storage = Arc::new(Storage::open(&db_path).expect("open db"));
    let manager = JobManager::start_for_loopback_test(Arc::clone(&storage), Arc::new(NoopEventSink));

    let job_id = "job-e2e-dl-resume";
    let opts = DownloadMediaOptions {
        title: None,
        url: url.clone(),
        output_dir: out_dir.clone(),
        mode: DownloadMediaMode::Video,
        quality: QualityPresetId::BestAvailable,
        audio_format: AudioOutputFormat::Mp3,
        custom_filename: Some("resumed-e2e-video".to_string()),
        estimated_bytes: Some(payload.len() as u64),
    };

    let new_job = NewJob {
        id: job_id.to_string(),
        title: "E2E Resume Video".to_string(),
        operation: "media_download".to_string(),
        operation_label: "Download video (Best MP4)".to_string(),
        output_dir: out_dir.display().to_string(),
        options_json: serde_json::to_string(&opts).unwrap(),
        input: NewJobInput {
            id: "in-e2e-dl".to_string(),
            source_name: url.clone(),
            source_path: url.clone(),
            size_bytes: payload.len() as u64,
            mime_type: "video/mp4".to_string(),
            width: None,
            height: None,
            has_alpha: None,
        },
    };

    // Attempt 1 via JobManager Queue -> expected transient failure with preserved .part
    manager.enqueue(&new_job).expect("enqueue download job");
    let first_res = wait_for_terminal_status(&storage, job_id, Duration::from_secs(30)).await;
    assert_eq!(
        first_res.status, "failed",
        "first attempt should fail due to simulated TCP drop"
    );
    assert_eq!(first_res.error_code.as_deref(), Some("network_error"));

    let job_tmp_dir = temp_download_dir(&out_dir, job_id);
    assert!(
        job_tmp_dir.exists(),
        "partial download temp dir must be retained after transient failure"
    );
    let has_part = fs::read_dir(&job_tmp_dir)
        .unwrap()
        .flatten()
        .any(|e| e.file_name().to_string_lossy().ends_with(".part"));
    assert!(has_part, "partial .part file must exist for retry resume");
    assert!(
        job_tmp_dir.join(".jettkit-resume.json").exists(),
        ".jettkit-resume.json metadata must exist"
    );

    // Attempt 2 via JobManager::retry -> allow server to serve 206 Partial Content
    stats.allow_resume.store(true, Ordering::SeqCst);
    let reqs_before_retry = stats.requests.lock().unwrap().len();
    let retried = manager.retry(job_id, None).expect("retry failed download job");
    assert_eq!(retried.status, "queued");

    let second_res = wait_for_terminal_status(&storage, job_id, Duration::from_secs(30)).await;
    assert_eq!(
        second_res.status, "completed",
        "retry attempt should succeed: {:?}",
        second_res.error_message
    );
    assert!(!second_res.output_name.is_empty());

    // Verify Range resume actually occurred on retry
    let requests = stats.requests.lock().unwrap().clone();
    let retry_reqs = &requests[reqs_before_retry..];
    let resumed_offset = retry_reqs
        .iter()
        .filter_map(|r| *r)
        .find(|&offset| offset > 0);
    assert!(
        resumed_offset.is_some(),
        "expected HTTP Range: bytes=N- (N>0) during Queue+Retry, got {:?}",
        retry_reqs
    );

    // Verify output file matches source MP4 byte-for-byte & temp dir is cleaned
    let final_path = PathBuf::from(&second_res.output_dir).join(&second_res.output_name);
    assert!(final_path.exists());
    let final_bytes = fs::read(&final_path).unwrap();
    assert_eq!(
        final_bytes.len(),
        payload.len(),
        "resumed file size must match source"
    );
    assert_eq!(final_bytes, *payload, "resumed file must match source byte-for-byte");
    assert!(
        !job_tmp_dir.exists(),
        "temp download dir must be cleaned after completion"
    );
    assert_eq!(count_temp_entries(&out_dir), 0);

    stats.stop.store(true, Ordering::Relaxed);
    let _ = server_handle.join();
    let _ = fs::remove_dir_all(&root);
}
