use std::collections::HashSet;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use jettkit_lib::engines::downloader::{
    build_resume_metadata, check_available_disk_space, cleanup_expired_partial_downloads,
    execute_download_with_binaries, get_yt_dlp_binary, temp_download_dir, AudioOutputFormat,
    DownloadMediaMode, DownloadMediaOptions, DownloaderError, QualityPresetId, SupportedPlatform,
    ValidatedUrl,
};
use jettkit_lib::engines::ffmpeg::{get_ffmpeg_binaries, ActiveProcessRegistry};
use tempfile::tempdir;

/// Generates a real valid MP4 file (~1.5–2.5 MB) using local FFmpeg so yt-dlp + FFprobe
/// validate it end-to-end and TCP buffers do not swallow the entire file before interruption.
fn generate_test_mp4(dest: &Path) -> Vec<u8> {
    let ffmpeg = get_ffmpeg_binaries()
        .expect("FFmpeg must be installed locally for recovery integration tests");
    let status = Command::new(&ffmpeg.ffmpeg_path)
        .args([
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=640x360:rate=30:duration=4",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=4",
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
    let bytes = fs::read(dest).expect("failed to read generated MP4");
    assert!(
        bytes.len() >= 1_000_000,
        "generated test MP4 should be >= 1 MB, got {} bytes",
        bytes.len()
    );
    bytes
}

#[derive(Clone, Copy)]
enum ServerMode {
    /// First GET drops connection at ~45%; subsequent GET with Range returns 206 Partial Content.
    DropFirstThenResume206,
    /// First GET drops connection at ~40%; subsequent GET with Range returns 416; GET without Range returns 200 full.
    DropFirstThenRejectRange416,
    /// Always serves full 200 OK slowly (for cancellation test).
    SlowFullStream,
    /// Always serves 200 OK immediately (for signature mismatch test).
    NormalFullStream,
}

struct ServerStats {
    requests: Mutex<Vec<Option<u64>>>,
    bytes_sent_per_request: Mutex<Vec<usize>>,
    stop: AtomicBool,
}

fn spawn_local_media_server(
    payload: Arc<Vec<u8>>,
    mode: ServerMode,
) -> (String, Arc<ServerStats>, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local test server");
    let addr = listener.local_addr().unwrap();
    listener
        .set_nonblocking(true)
        .expect("set nonblocking listener");

    let stats = Arc::new(ServerStats {
        requests: Mutex::new(Vec::new()),
        bytes_sent_per_request: Mutex::new(Vec::new()),
        stop: AtomicBool::new(false),
    });
    let stats_clone = Arc::clone(&stats);
    let get_count = Arc::new(AtomicUsize::new(0));
    let dropped_once = Arc::new(AtomicBool::new(false));

    let handle = thread::spawn(move || {
        while !stats_clone.stop.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

                    let mut reader = BufReader::new(stream.try_clone().unwrap());
                    let mut request_line = String::new();
                    if reader.read_line(&mut request_line).is_err() || request_line.is_empty() {
                        continue;
                    }
                    let is_head = request_line.starts_with("HEAD ");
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
                            if let Some(bytes_spec) = val.trim().strip_prefix("bytes=") {
                                if let Some(start_str) = bytes_spec.split('-').next() {
                                    if let Ok(parsed) = start_str.trim().parse::<u64>() {
                                        range_start = Some(parsed);
                                    }
                                }
                            }
                        }
                    }

                    if is_head {
                        let header = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                            payload.len()
                        );
                        let _ = stream.write_all(header.as_bytes());
                        let _ = stream.flush();
                        continue;
                    }

                    let req_idx = get_count.fetch_add(1, Ordering::SeqCst);
                    stats_clone.requests.lock().unwrap().push(range_start);

                    let total = payload.len();
                    let mut sent_bytes = 0usize;

                    match mode {
                        ServerMode::DropFirstThenResume206 => {
                            if let Some(start) = range_start {
                                let start_usize = (start as usize).min(total);
                                let remaining = &payload[start_usize..];
                                let header = format!(
                                    "HTTP/1.1 206 Partial Content\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nContent-Range: bytes {}-{}/{}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                                    remaining.len(),
                                    start_usize,
                                    total.saturating_sub(1),
                                    total
                                );
                                let _ = stream.write_all(header.as_bytes());
                                for chunk in remaining.chunks(64 * 1024) {
                                    if stream.write_all(chunk).is_err() {
                                        break;
                                    }
                                    sent_bytes += chunk.len();
                                }
                                let _ = stream.flush();
                            } else if req_idx == 0 {
                                // First GET is yt-dlp's generic extractor probe: serve cleanly
                                let header = format!(
                                    "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                                    total
                                );
                                let _ = stream.write_all(header.as_bytes());
                                for chunk in payload.chunks(32 * 1024) {
                                    if stream.write_all(chunk).is_err() {
                                        break;
                                    }
                                    sent_bytes += chunk.len();
                                }
                                let _ = stream.flush();
                            } else {
                                // Download GET: stream ~45% then abruptly drop TCP to simulate transient network drop
                                let cut = (total * 45) / 100;
                                let header = format!(
                                    "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                                    total
                                );
                                let _ = stream.write_all(header.as_bytes());
                                let mut should_drop = false;
                                for chunk in payload.chunks(32 * 1024) {
                                    if stream.write_all(chunk).is_err() {
                                        break;
                                    }
                                    sent_bytes += chunk.len();
                                    if sent_bytes >= cut && !dropped_once.swap(true, Ordering::SeqCst) {
                                        should_drop = true;
                                        break;
                                    }
                                }
                                let _ = stream.flush();
                                if should_drop {
                                    drop(stream);
                                }
                            }
                        }
                        ServerMode::DropFirstThenRejectRange416 => {
                            if range_start.is_some() {
                                let header = format!(
                                    "HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                                    total
                                );
                                let _ = stream.write_all(header.as_bytes());
                                let _ = stream.flush();
                            } else {
                                let header = format!(
                                    "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                    total
                                );
                                let _ = stream.write_all(header.as_bytes());
                                if stream.write_all(&payload).is_ok() {
                                    sent_bytes = total;
                                }
                                let _ = stream.flush();
                            }
                        }
                        ServerMode::SlowFullStream => {
                            let header = format!(
                                "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                                total
                            );
                            let _ = stream.write_all(header.as_bytes());
                            for chunk in payload.chunks(16 * 1024) {
                                if stats_clone.stop.load(Ordering::Relaxed)
                                    || stream.write_all(chunk).is_err()
                                {
                                    break;
                                }
                                sent_bytes += chunk.len();
                                thread::sleep(Duration::from_millis(35));
                            }
                            let _ = stream.flush();
                        }
                        ServerMode::NormalFullStream => {
                            let header = format!(
                                "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                                total
                            );
                            let _ = stream.write_all(header.as_bytes());
                            if stream.write_all(&payload).is_ok() {
                                sent_bytes = total;
                            }
                            let _ = stream.flush();
                        }
                    }

                    stats_clone
                        .bytes_sent_per_request
                        .lock()
                        .unwrap()
                        .push(sent_bytes);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(15));
                }
                Err(_) => break,
            }
        }
    });

    (format!("http://{}/sample.mp4", addr), stats, handle)
}

#[test]
fn phase5_6_real_resume_reuses_partial_bytes_and_matches_source_bytes() {
    let Some(yt_dlp) = get_yt_dlp_binary() else {
        eprintln!("Skipping test: yt-dlp not installed");
        return;
    };
    let ffmpeg = get_ffmpeg_binaries();

    let dir = tempdir().unwrap();
    let src_path = dir.path().join("source.mp4");
    let payload = Arc::new(generate_test_mp4(&src_path));
    let out_dir = dir.path().join("out");
    fs::create_dir_all(&out_dir).unwrap();

    let (url, stats, server_handle) =
        spawn_local_media_server(Arc::clone(&payload), ServerMode::DropFirstThenResume206);

    let validated = ValidatedUrl {
        raw_url: url.clone(),
        sanitized_url: url.clone(),
        host: "127.0.0.1".to_string(),
        platform: SupportedPlatform::Youtube,
    };
    let options = DownloadMediaOptions {
        title: None,
        url: url.clone(),
        output_dir: out_dir.clone(),
        mode: DownloadMediaMode::Video,
        quality: QualityPresetId::BestAvailable,
        audio_format: AudioOutputFormat::Mp3,
        custom_filename: Some("recovered_video".to_string()),
        estimated_bytes: Some(payload.len() as u64),
    };

    let job_id = "job-recovery-206";
    let cancel = AtomicBool::new(false);
    let registry = ActiveProcessRegistry::new();

    // Attempt 1: Connection drops at ~45%. yt-dlp may retry internally or fail with NetworkError.
    // Even if yt-dlp internally retries within --retries 3, our server records the Range header
    // on request #2! Let's verify both cases cleanly:
    let first_res = execute_download_with_binaries(
        job_id,
        &validated,
        &options,
        Some(yt_dlp),
        ffmpeg,
        &cancel,
        Some(&registry),
        |_| {},
    );

    let final_res = match first_res {
        Ok(res) => res,
        Err(err) => {
            assert!(
                err.is_retryable_network_failure(),
                "Expected retryable network failure, got: {:?}",
                err
            );
            // Verify partial file & metadata are retained on disk before retry
            let tdir = temp_download_dir(&out_dir, job_id);
            assert!(tdir.exists(), "temp_dir must be retained on retryable failure");
            let meta_path = tdir.join(".jettkit-resume.json");
            assert!(meta_path.exists(), "resume metadata must exist");
            let has_part = fs::read_dir(&tdir)
                .unwrap()
                .flatten()
                .any(|e| e.file_name().to_string_lossy().ends_with(".part"));
            assert!(has_part, "partial .part file must be retained before retry");

            // Attempt 2: Retry with the same job_id -> must resume using Range header
            execute_download_with_binaries(
                job_id,
                &validated,
                &options,
                Some(yt_dlp),
                ffmpeg,
                &cancel,
                Some(&registry),
                |_| {},
            )
            .expect("Retry after transient drop must succeed")
        }
    };

    stats.stop.store(true, Ordering::Relaxed);
    let _ = server_handle.join();

    // Prove that Range header with offset > 0 was sent and fewer bytes than full file were transferred on resume
    let reqs = stats.requests.lock().unwrap();
    let sent = stats.bytes_sent_per_request.lock().unwrap();
    let resumed_idx = reqs
        .iter()
        .position(|r| r.is_some())
        .expect("At least one retry GET must include Range header");
    let resumed_offset = reqs[resumed_idx].unwrap();
    assert!(
        resumed_offset > 0 && (resumed_offset as usize) < payload.len(),
        "Range offset must be > 0 and < total ({}), got {}",
        payload.len(),
        resumed_offset
    );
    assert!(
        sent[resumed_idx] < payload.len(),
        "Resumed transfer ({}) must be strictly smaller than full payload ({})",
        sent[resumed_idx],
        payload.len()
    );
    eprintln!(
        "[PROOF] Real resume verified: total={} B, Range offset={} B, resumed_transfer={} B (saved {} B)",
        payload.len(),
        resumed_offset,
        sent[resumed_idx],
        payload.len().saturating_sub(sent[resumed_idx])
    );

    // Verify byte-for-byte output integrity & 0 leftover temp directory
    let downloaded_bytes = fs::read(&final_res.output_path).expect("read final output");
    assert_eq!(
        downloaded_bytes.len(),
        payload.len(),
        "Output size must match source"
    );
    assert_eq!(
        downloaded_bytes, *payload,
        "Output bytes must match source byte-for-byte"
    );
    assert!(
        !temp_download_dir(&out_dir, job_id).exists(),
        "Temporary download directory must be cleaned up after completion"
    );
}

#[test]
fn phase5_6_resume_unsupported_server_falls_back_to_fresh_download() {
    let Some(yt_dlp) = get_yt_dlp_binary() else {
        eprintln!("Skipping test: yt-dlp not installed");
        return;
    };
    let ffmpeg = get_ffmpeg_binaries();

    let dir = tempdir().unwrap();
    let src_path = dir.path().join("source.mp4");
    let payload = Arc::new(generate_test_mp4(&src_path));
    let out_dir = dir.path().join("out");
    fs::create_dir_all(&out_dir).unwrap();

    let (url, stats, server_handle) = spawn_local_media_server(
        Arc::clone(&payload),
        ServerMode::DropFirstThenRejectRange416,
    );

    let validated = ValidatedUrl {
        raw_url: url.clone(),
        sanitized_url: url.clone(),
        host: "127.0.0.1".to_string(),
        platform: SupportedPlatform::Youtube,
    };
    let options = DownloadMediaOptions {
        title: None,
        url: url.clone(),
        output_dir: out_dir.clone(),
        mode: DownloadMediaMode::Video,
        quality: QualityPresetId::BestAvailable,
        audio_format: AudioOutputFormat::Mp3,
        custom_filename: Some("fallback_fresh".to_string()),
        estimated_bytes: Some(payload.len() as u64),
    };

    let job_id = "job-fallback-416";
    let cancel = AtomicBool::new(false);
    let stages = Arc::new(Mutex::new(Vec::<String>::new()));

    // Pre-seed a valid partial file & matching resume metadata to force a Range request on a server that returns 416
    let tdir = temp_download_dir(&out_dir, job_id);
    fs::create_dir_all(&tdir).unwrap();
    let meta = build_resume_metadata(job_id, &validated, &options, &out_dir);
    fs::write(
        tdir.join(".jettkit-resume.json"),
        serde_json::to_string_pretty(&meta).unwrap(),
    )
    .unwrap();
    let cut = (payload.len() * 40) / 100;
    fs::write(tdir.join("media.mp4.part"), &payload[..cut]).unwrap();

    let stages_clone = Arc::clone(&stages);
    let first_attempt = execute_download_with_binaries(
        job_id,
        &validated,
        &options,
        Some(yt_dlp),
        ffmpeg,
        &cancel,
        None,
        |upd| {
            stages_clone.lock().unwrap().push(upd.stage_label);
        },
    );

    let final_res = match first_attempt {
        Ok(res) => res,
        Err(_) => execute_download_with_binaries(
            job_id,
            &validated,
            &options,
            Some(yt_dlp),
            ffmpeg,
            &cancel,
            None,
            |upd| {
                stages_clone.lock().unwrap().push(upd.stage_label);
            },
        )
        .expect("Fallback fresh download must succeed"),
    };

    stats.stop.store(true, Ordering::Relaxed);
    let _ = server_handle.join();

    let downloaded_bytes = fs::read(&final_res.output_path).expect("read final output");
    assert_eq!(
        downloaded_bytes, *payload,
        "Fallback fresh download must match source byte-for-byte"
    );
    assert!(
        !temp_download_dir(&out_dir, job_id).exists(),
        "Temp dir must be cleaned up after fallback download"
    );
}

#[test]
fn phase5_6_resume_signature_mismatch_resets_partial_dir() {
    let Some(yt_dlp) = get_yt_dlp_binary() else {
        eprintln!("Skipping test: yt-dlp not installed");
        return;
    };
    let ffmpeg = get_ffmpeg_binaries();

    let dir = tempdir().unwrap();
    let src_path = dir.path().join("source.mp4");
    let payload = Arc::new(generate_test_mp4(&src_path));
    let out_dir = dir.path().join("out");
    fs::create_dir_all(&out_dir).unwrap();

    let (url, stats, server_handle) =
        spawn_local_media_server(Arc::clone(&payload), ServerMode::NormalFullStream);

    let validated = ValidatedUrl {
        raw_url: url.clone(),
        sanitized_url: url.clone(),
        host: "127.0.0.1".to_string(),
        platform: SupportedPlatform::Youtube,
    };
    let options = DownloadMediaOptions {
        title: None,
        url: url.clone(),
        output_dir: out_dir.clone(),
        mode: DownloadMediaMode::Video,
        quality: QualityPresetId::BestAvailable,
        audio_format: AudioOutputFormat::Mp3,
        custom_filename: Some("sig_mismatch".to_string()),
        estimated_bytes: Some(payload.len() as u64),
    };

    let job_id = "job-sig-mismatch";
    let tdir = temp_download_dir(&out_dir, job_id);
    fs::create_dir_all(&tdir).unwrap();

    // Write metadata for a DIFFERENT source URL so signature validation must reject resume
    let other_validated = ValidatedUrl {
        raw_url: "https://www.youtube.com/watch?v=DIFFERENT".to_string(),
        sanitized_url: "https://www.youtube.com/watch?v=DIFFERENT".to_string(),
        host: "www.youtube.com".to_string(),
        platform: SupportedPlatform::Youtube,
    };
    let wrong_meta = build_resume_metadata(job_id, &other_validated, &options, &out_dir);
    fs::write(
        tdir.join(".jettkit-resume.json"),
        serde_json::to_string_pretty(&wrong_meta).unwrap(),
    )
    .unwrap();
    fs::write(tdir.join("media.mp4.part"), b"corrupt-partial-from-other-url").unwrap();

    let cancel = AtomicBool::new(false);
    let res = execute_download_with_binaries(
        job_id,
        &validated,
        &options,
        Some(yt_dlp),
        ffmpeg,
        &cancel,
        None,
        |_| {},
    )
    .expect("Download after signature mismatch reset must succeed");

    stats.stop.store(true, Ordering::Relaxed);
    let _ = server_handle.join();

    // Server must NOT have received any Range header because partial dir was reset
    let reqs = stats.requests.lock().unwrap();
    assert!(!reqs.is_empty());
    assert!(
        reqs.iter().all(|r| r.is_none()),
        "Signature mismatch must not send Range header, got {:?}",
        *reqs
    );
    assert_eq!(fs::read(&res.output_path).unwrap(), *payload);
    assert!(!temp_download_dir(&out_dir, job_id).exists());
}

#[test]
fn phase5_6_cancellation_cleans_up_partial_and_zero_orphans() {
    let Some(yt_dlp) = get_yt_dlp_binary() else {
        eprintln!("Skipping test: yt-dlp not installed");
        return;
    };
    let ffmpeg = get_ffmpeg_binaries();

    let dir = tempdir().unwrap();
    let src_path = dir.path().join("source.mp4");
    let payload = Arc::new(generate_test_mp4(&src_path));
    let out_dir = dir.path().join("out");
    fs::create_dir_all(&out_dir).unwrap();

    let (url, stats, server_handle) =
        spawn_local_media_server(Arc::clone(&payload), ServerMode::SlowFullStream);

    let validated = ValidatedUrl {
        raw_url: url.clone(),
        sanitized_url: url.clone(),
        host: "127.0.0.1".to_string(),
        platform: SupportedPlatform::Youtube,
    };
    let options = DownloadMediaOptions {
        title: None,
        url: url.clone(),
        output_dir: out_dir.clone(),
        mode: DownloadMediaMode::Video,
        quality: QualityPresetId::BestAvailable,
        audio_format: AudioOutputFormat::Mp3,
        custom_filename: Some("cancelled_dl".to_string()),
        estimated_bytes: Some(payload.len() as u64),
    };

    let job_id = "job-cancel-clean";
    let cancel = Arc::new(AtomicBool::new(false));
    let cancel_trigger = Arc::clone(&cancel);
    let registry = ActiveProcessRegistry::new();

    let canceller = thread::spawn(move || {
        thread::sleep(Duration::from_millis(600));
        cancel_trigger.store(true, Ordering::SeqCst);
    });

    let res = execute_download_with_binaries(
        job_id,
        &validated,
        &options,
        Some(yt_dlp),
        ffmpeg,
        &cancel,
        Some(&registry),
        |_| {},
    );

    let _ = canceller.join();
    stats.stop.store(true, Ordering::Relaxed);
    let _ = server_handle.join();

    assert!(
        matches!(res, Err(DownloaderError::Cancelled)),
        "Expected Cancelled error, got: {:?}",
        res
    );
    assert!(
        !temp_download_dir(&out_dir, job_id).exists(),
        "Temp directory & partial files must be deleted on user cancellation"
    );
    let leftover_entries: Vec<_> = fs::read_dir(&out_dir).unwrap().flatten().collect();
    assert!(
        leftover_entries.is_empty(),
        "Expected 0 leftover files in output_dir after cancel, found {}",
        leftover_entries.len()
    );
}

#[test]
fn phase5_6_ttl_cleanup_and_storage_guard() {
    let dir = tempdir().unwrap();
    let out_dir = dir.path();

    // 1. Expired JettKit partial folder (48h old)
    let expired_dir = temp_download_dir(out_dir, "job-expired");
    fs::create_dir_all(&expired_dir).unwrap();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let old_ts = now.saturating_sub(48 * 3600);
    fs::write(
        expired_dir.join(".jettkit-resume.json"),
        format!(
            r#"{{"version":1,"jobId":"job-expired","sourceHash":"abc","sanitizedSource":"https://www.youtube.com/watch?v=1","mode":"video","quality":"best_available","audioFormat":"mp3","outputDirHash":"def","createdAtEpochSecs":{0},"updatedAtEpochSecs":{0}}}"#,
            old_ts
        ),
    )
    .unwrap();
    fs::write(expired_dir.join("media.mp4.part"), b"stale").unwrap();

    // 2. Active JettKit partial folder (even if old timestamp, must NOT be deleted)
    let active_dir = temp_download_dir(out_dir, "job-active");
    fs::create_dir_all(&active_dir).unwrap();
    fs::write(
        active_dir.join(".jettkit-resume.json"),
        format!(
            r#"{{"version":1,"jobId":"job-active","sourceHash":"abc","sanitizedSource":"https://www.youtube.com/watch?v=2","mode":"video","quality":"best_available","audioFormat":"mp3","outputDirHash":"def","createdAtEpochSecs":{0},"updatedAtEpochSecs":{0}}}"#,
            old_ts
        ),
    )
    .unwrap();

    // 3. Non-JettKit user folder (must NEVER be touched)
    let user_dir = out_dir.join("my-personal-videos");
    fs::create_dir_all(&user_dir).unwrap();
    fs::write(user_dir.join("keep.txt"), b"important").unwrap();

    let mut active_ids = HashSet::new();
    active_ids.insert("job-active".to_string());

    let removed = cleanup_expired_partial_downloads(out_dir, Duration::from_secs(24 * 3600), &active_ids);
    assert_eq!(removed, 1, "Only the expired JettKit temp dir should be removed");
    assert!(!expired_dir.exists(), "Expired temp dir must be removed");
    assert!(active_dir.exists(), "Active job temp dir must be protected");
    assert!(user_dir.exists(), "Non-JettKit user folder must never be touched");

    // 4. Insufficient storage guard
    let space_err = check_available_disk_space(out_dir, u64::MAX / 2);
    assert!(
        matches!(space_err, Err(DownloaderError::InsufficientStorage(_))),
        "Expected InsufficientStorage error, got {:?}",
        space_err
    );
}
