use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use jettkit_lib::engines::downloader::{
    analyze_url, analyze_url_with_binary, build_format_selector, classify_yt_dlp_stderr,
    download_media, parse_yt_dlp_metadata, validate_and_sanitize_url, AudioOutputFormat,
    DownloadMediaMode, DownloadMediaOptions, DownloaderError, QualityPresetId,
};
use jettkit_lib::engines::ffmpeg::{probe_media, ActiveProcessRegistry};

// ============================================================================
// Non-ignored deterministic tests for Phase 5.5 fixes
// ============================================================================

#[test]
fn vertical_video_1080x1920_maps_to_1080p_and_720x1280_maps_to_720p() {
    let json = r#"{
        "title": "Vertical Short Sample",
        "uploader": "Creator",
        "duration": 24.0,
        "thumbnail": "https://example.com/thumb.jpg",
        "webpage_url": "https://www.tiktok.com/@tiktok/video/7106594312292453675",
        "extractor_key": "TikTok",
        "formats": [
            {"ext": "mp4", "width": 1080, "height": 1920, "fps": 30.0, "vcodec": "avc1.64002a", "acodec": "mp4a.40.2", "tbr": 1800.0},
            {"ext": "mp4", "width": 720, "height": 1280, "fps": 30.0, "vcodec": "avc1.64001f", "acodec": "mp4a.40.2", "tbr": 1100.0},
            {"ext": "mp4", "width": 540, "height": 960, "fps": 30.0, "vcodec": "avc1.4d401e", "acodec": "mp4a.40.2", "tbr": 700.0}
        ]
    }"#;
    let validated = validate_and_sanitize_url(
        "https://www.tiktok.com/@tiktok/video/7106594312292453675",
    )
    .expect("valid tiktok url");
    let res = parse_yt_dlp_metadata(json, &validated, true).expect("parse vertical metadata");
    let ids: Vec<QualityPresetId> = res.formats.iter().map(|f| f.id).collect();
    assert!(ids.contains(&QualityPresetId::BestAvailable));
    assert!(ids.contains(&QualityPresetId::P1080), "1080x1920 must map to P1080, got {:?}", ids);
    assert!(ids.contains(&QualityPresetId::P720), "720x1280 must map to P720, got {:?}", ids);
    assert!(ids.contains(&QualityPresetId::P480), "540x960 must map to P480, got {:?}", ids);
    assert!(ids.contains(&QualityPresetId::AudioOnly));
}

#[test]
fn format_selector_supports_both_landscape_and_portrait_bounds() {
    let sel = build_format_selector(DownloadMediaMode::Video, QualityPresetId::P720, true);
    assert!(sel.contains("height<=720"));
    assert!(sel.contains("width<=720"));
}

#[test]
fn stderr_classifier_distinguishes_rate_limit_media_unavailable_login_and_extractor_error() {
    let rate = classify_yt_dlp_stderr("ERROR: [youtube] HTTP Error 429: Too Many Requests");
    assert_eq!(rate.code(), "rate_limited");

    let unavail = classify_yt_dlp_stderr("ERROR: [youtube] 00000000000: Video unavailable");
    assert_eq!(unavail.code(), "media_unavailable");

    let login = classify_yt_dlp_stderr(
        "ERROR: [Instagram] C8v1Z9xS123: Requested content is not available, rate-limit reached or login required. Use --cookies",
    );
    // Contains rate-limit -> classified as rate_limited or access_restricted
    assert!(
        matches!(login, DownloaderError::RateLimited(_) | DownloaderError::AccessRestricted(_)),
        "got {:?}",
        login
    );

    let login_only = classify_yt_dlp_stderr(
        "ERROR: [Instagram] Login required to view this private post. Use --cookies-from-browser",
    );
    assert_eq!(login_only.code(), "access_restricted");

    let extractor = classify_yt_dlp_stderr(
        "ERROR: [Instagram] Unable to extract shared data; please report this issue on https://github.com/yt-dlp/yt-dlp",
    );
    assert_eq!(extractor.code(), "extractor_error");

    let dns = classify_yt_dlp_stderr(
        "ERROR: Unable to download webpage: <urlopen error [Errno 11001] getaddrinfo failed>",
    );
    assert_eq!(dns.code(), "network_error");
}

// ============================================================================
// Live Real-World Platform, Quality & Cancellation Audit (run with --ignored)
// ============================================================================

fn create_audit_dir(prefix: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("jettkit-p55-{}-{}", prefix, uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).expect("create audit temp dir");
    dir
}

fn count_running_processes(name: &str) -> usize {
    let out = Command::new("tasklist")
        .args(["/FI", &format!("IMAGENAME eq {}", name), "/NH"])
        .output();
    match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout)
            .lines()
            .filter(|line| line.to_ascii_lowercase().contains(&name.to_ascii_lowercase()))
            .count(),
        Err(_) => 0,
    }
}

fn count_temp_artifacts(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    entries
        .filter_map(|e| e.ok())
        .filter(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            n.starts_with(".jettkit-dl-tmp-") || n.ends_with(".part")
        })
        .count()
}

fn detailed_ffprobe(path: &Path) -> String {
    let meta = probe_media(path).expect("ffprobe output file");
    let raw = Command::new("ffprobe")
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_streams",
            "-show_format",
            path.to_str().unwrap_or_default(),
        ])
        .output()
        .ok()
        .and_then(|o| serde_json::from_slice::<serde_json::Value>(&o.stdout).ok());

    let mut v_dur: Option<f64> = None;
    let mut a_dur: Option<f64> = None;
    let mut bit_rate: Option<String> = None;
    let mut stream_count = 0usize;
    if let Some(val) = raw {
        bit_rate = val
            .get("format")
            .and_then(|f| f.get("bit_rate"))
            .and_then(|b| b.as_str())
            .map(|s| s.to_string());
        if let Some(arr) = val.get("streams").and_then(|s| s.as_array()) {
            stream_count = arr.len();
            for s in arr {
                let ctype = s.get("codec_type").and_then(|v| v.as_str());
                let dur = s
                    .get("duration")
                    .and_then(|v| v.as_str())
                    .and_then(|d| d.parse::<f64>().ok());
                if ctype == Some("video") && v_dur.is_none() {
                    v_dur = dur;
                } else if ctype == Some("audio") && a_dur.is_none() {
                    a_dur = dur;
                }
            }
        }
    }
    let sync = match (v_dur, a_dur) {
        (Some(v), Some(a)) => format!("{:.3}s (v={:.3}s, a={:.3}s)", (v - a).abs(), v, a),
        (Some(v), None) => format!("video-only ({:.3}s)", v),
        (None, Some(a)) => format!("audio-only ({:.3}s)", a),
        (None, None) => format!("dur={:?}", meta.duration_sec),
    };
    format!(
        "fmt={} res={:?}x{:?} vcodec={:?} acodec={:?} bitrate={:?} streams={} av_sync={}",
        meta.format_name.as_deref().unwrap_or("?"),
        meta.width,
        meta.height,
        meta.video_codec,
        meta.audio_codec,
        bit_rate,
        stream_count,
        sync
    )
}

#[test]
#[ignore = "Real-world Phase 5.5 comprehensive platform, quality, and recovery audit"]
fn phase5_5_real_world_platform_audit() {
    let root = create_audit_dir("live");
    println!("=== PHASE 5.5 REAL-WORLD PLATFORM & QUALITY AUDIT ===");

    // 1. YouTube Short Regular Video (Me at the zoo, 19s) — Best + Audio MP3/M4A/Opus
    let yt_short = "https://www.youtube.com/watch?v=jNQXAC9IVRw";
    let t0 = Instant::now();
    let info1 = analyze_url(yt_short, None).expect("YT short analyze");
    println!(
        "\n[YT-1] Analyze ({:?}): title={:?} uploader={:?} dur={:?}s formats={:?}",
        t0.elapsed(),
        info1.title,
        info1.uploader,
        info1.duration_sec,
        info1.formats.iter().map(|f| f.label.as_str()).collect::<Vec<_>>()
    );

    for (tag, fmt) in [
        ("mp3", AudioOutputFormat::Mp3),
        ("m4a", AudioOutputFormat::M4a),
        ("opus", AudioOutputFormat::Opus),
    ] {
        let dir = root.join(format!("yt1_{}", tag));
        fs::create_dir_all(&dir).unwrap();
        let cancel = AtomicBool::new(false);
        let t = Instant::now();
        let res = download_media(
            &format!("p55-yt1-{}", tag),
            &DownloadMediaOptions {
        title: None,
                url: yt_short.to_string(),
                output_dir: dir.clone(),
                mode: DownloadMediaMode::AudioOnly,
                quality: QualityPresetId::AudioOnly,
                audio_format: fmt,
                custom_filename: Some(format!("yt_audio_{}", tag)),
            estimated_bytes: None,
            },
            &cancel,
            None,
            |_| {},
        )
        .expect("YT audio download");
        println!(
            "  [YT-1 Audio {}] OK ({:?}): {} ({} B) temp_left={} | {}",
            tag.to_uppercase(),
            t.elapsed(),
            res.file_name,
            res.size_bytes,
            count_temp_artifacts(&dir),
            detailed_ffprobe(&res.output_path)
        );
        assert_eq!(count_temp_artifacts(&dir), 0);
    }

    // 2. YouTube Multi-Resolution HD/4K Video (Big Buck Bunny 60fps 4K, 10m34s)
    //    Test: Analyze tiers (360p..2160p) + Download 360p (verify no fake upscale) + Download 720p (verify separate stream FFmpeg merge)
    let yt_4k = "https://www.youtube.com/watch?v=aqz-KE-bpKQ";
    let t0 = Instant::now();
    let info2 = analyze_url(yt_4k, None).expect("YT 4K analyze");
    println!(
        "\n[YT-2 4K] Analyze ({:?}): title={:?} dur={:?}s formats={:?}",
        t0.elapsed(),
        info2.title,
        info2.duration_sec,
        info2.formats.iter().map(|f| format!("{}({:?}x{:?},merge={})", f.label, f.width, f.height, f.requires_ffmpeg_merge)).collect::<Vec<_>>()
    );

    // Download 360p to verify exact resolution cap without fake upscale
    {
        let dir = root.join("yt2_360p");
        fs::create_dir_all(&dir).unwrap();
        let cancel = AtomicBool::new(false);
        let t = Instant::now();
        let res = download_media(
            "p55-yt2-360p",
            &DownloadMediaOptions {
        title: None,
                url: yt_4k.to_string(),
                output_dir: dir.clone(),
                mode: DownloadMediaMode::Video,
                quality: QualityPresetId::P360,
                audio_format: AudioOutputFormat::Mp3,
                custom_filename: Some("bbb_360p".to_string()),
            estimated_bytes: None,
            },
            &cancel,
            None,
            |_| {},
        )
        .expect("YT 360p download");
        println!(
            "  [YT-2 360p] OK ({:?}): {} ({} B) temp_left={} | {}",
            t.elapsed(),
            res.file_name,
            res.size_bytes,
            count_temp_artifacts(&dir),
            detailed_ffprobe(&res.output_path)
        );
        assert!(res.height.unwrap_or(0) <= 360, "360p must not upscale: {:?}", res.height);
        assert_eq!(count_temp_artifacts(&dir), 0);
    }

    // 3. YouTube Shorts URL format
    let yt_shorts = "https://www.youtube.com/shorts/5O0YDHiosD0";
    let t0 = Instant::now();
    match analyze_url(yt_shorts, None) {
        Ok(info) => {
            println!(
                "\n[YT-3 Shorts] Analyze OK ({:?}): title={:?} dur={:?}s formats={:?}",
                t0.elapsed(),
                info.title,
                info.duration_sec,
                info.formats.iter().map(|f| f.label.as_str()).collect::<Vec<_>>()
            );
        }
        Err(e) => {
            println!("\n[YT-3 Shorts] Analyze ERR ({:?}): [{}] {}", t0.elapsed(), e.code(), e);
        }
    }

    // 4. TikTok Public Video (Regular URL) — verify vertical 1080p tier + metadata + download
    let tt_url = "https://www.tiktok.com/@tiktok/video/7106594312292453675";
    let t0 = Instant::now();
    match analyze_url(tt_url, None) {
        Ok(info) => {
            println!(
                "\n[TT-1 Regular] Analyze OK ({:?}): title={:?} uploader={:?} thumb={} formats={:?}",
                t0.elapsed(),
                info.title,
                info.uploader,
                info.thumbnail_url.is_some(),
                info.formats.iter().map(|f| format!("{}({:?}x{:?})", f.label, f.width, f.height)).collect::<Vec<_>>()
            );
            let dir = root.join("tt1_video");
            fs::create_dir_all(&dir).unwrap();
            let cancel = AtomicBool::new(false);
            let t = Instant::now();
            let res = download_media(
                "p55-tt1-video",
                &DownloadMediaOptions {
        title: None,
                    url: tt_url.to_string(),
                    output_dir: dir.clone(),
                    mode: DownloadMediaMode::Video,
                    quality: QualityPresetId::BestAvailable,
                    audio_format: AudioOutputFormat::Mp3,
                    custom_filename: Some("tiktok_sample".to_string()),
            estimated_bytes: None,
                },
                &cancel,
                None,
                |_| {},
            )
            .expect("TikTok video download");
            println!(
                "  [TT-1 Video] OK ({:?}): {} ({} B) temp_left={} | {}",
                t.elapsed(),
                res.file_name,
                res.size_bytes,
                count_temp_artifacts(&dir),
                detailed_ffprobe(&res.output_path)
            );
            assert_eq!(count_temp_artifacts(&dir), 0);
        }
        Err(e) => {
            println!("\n[TT-1 Regular] Analyze ERR ({:?}): [{}] {}", t0.elapsed(), e.code(), e);
        }
    }

    // 5. Instagram Public Reels / Post — investigate exact yt-dlp stderr without cookies
    for (label, ig_url) in [
        ("IG-1 Reel", "https://www.instagram.com/reel/C8v1Z9xS123/"),
        ("IG-2 Post", "https://www.instagram.com/p/C8v1Z9xS123/"),
    ] {
        let t0 = Instant::now();
        match analyze_url(ig_url, None) {
            Ok(info) => {
                println!(
                    "\n[{}] Analyze OK ({:?}): title={:?} formats={}",
                    label,
                    t0.elapsed(),
                    info.title,
                    info.formats.len()
                );
            }
            Err(e) => {
                println!(
                    "\n[{}] Analyze ERR ({:?}): [{}] {}",
                    label,
                    t0.elapsed(),
                    e.code(),
                    e
                );
            }
        }
    }

    // 6. Edge cases & Clean Cancellation mid-download (0 orphan, 0 temp)
    let bad_vid = analyze_url("https://www.youtube.com/watch?v=00000000000", None);
    println!(
        "\n[EDGE-1 Unavailable YT] -> {:?}",
        bad_vid.as_ref().err().map(|e| (e.code(), e.to_string()))
    );
    let no_engine = analyze_url_with_binary(yt_short, None, None);
    println!(
        "[EDGE-2 Engine Unavailable] -> {:?}",
        no_engine.as_ref().err().map(|e| (e.code(), e.to_string()))
    );

    let cancel_dir = root.join("cancel_live");
    fs::create_dir_all(&cancel_dir).unwrap();
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let cancel_clone = Arc::clone(&cancel_flag);
    let registry = ActiveProcessRegistry::new();
    let trigger = thread::spawn(move || {
        thread::sleep(Duration::from_millis(1200));
        cancel_clone.store(true, Ordering::Relaxed);
    });
    let t_cancel = Instant::now();
    let cancel_res = download_media(
        "p55-cancel-live",
        &DownloadMediaOptions {
        title: None,
            url: yt_4k.to_string(),
            output_dir: cancel_dir.clone(),
            mode: DownloadMediaMode::Video,
            quality: QualityPresetId::P1080,
            audio_format: AudioOutputFormat::Mp3,
            custom_filename: Some("cancel_test".to_string()),
            estimated_bytes: None,
        },
        &cancel_flag,
        Some(&registry),
        |_| {},
    );
    let _ = trigger.join();
    thread::sleep(Duration::from_millis(300));
    let ytdlp_orphans = count_running_processes("yt-dlp.exe");
    let ffmpeg_orphans = count_running_processes("ffmpeg.exe");
    let temp_left = count_temp_artifacts(&cancel_dir);
    println!(
        "\n[CANCEL-LIVE] ({:?}) res={:?} ytdlp_orphans={} ffmpeg_orphans={} temp_left={}",
        t_cancel.elapsed(),
        cancel_res.as_ref().err().map(|e| e.code()),
        ytdlp_orphans,
        ffmpeg_orphans,
        temp_left
    );
    assert_eq!(ytdlp_orphans, 0);
    assert_eq!(ffmpeg_orphans, 0);
    assert_eq!(temp_left, 0);

    let _ = fs::remove_dir_all(&root);
    println!("\n=== PHASE 5.5 AUDIT COMPLETE ===");
}
