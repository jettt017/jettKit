use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use jettkit_lib::engines::downloader::{
    analyze_url, analyze_url_with_binary, download_media, AudioOutputFormat, DownloadMediaMode,
    DownloadMediaOptions, DownloadStage, QualityPresetId,
};
use jettkit_lib::engines::ffmpeg::{probe_media, ActiveProcessRegistry};

fn create_audit_dir(prefix: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("jettkit-m54-{}-{}", prefix, uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).expect("create audit temp dir");
    dir
}

fn count_running_processes(name: &str) -> usize {
    let out = Command::new("tasklist")
        .args(["/FI", &format!("IMAGENAME eq {}", name), "/NH"])
        .output();
    match out {
        Ok(o) => {
            let s = String::from_utf8_lossy(&o.stdout);
            s.lines()
                .filter(|line| line.to_ascii_lowercase().contains(&name.to_ascii_lowercase()))
                .count()
        }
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

fn probe_av_sync(path: &Path) -> String {
    let meta = probe_media(path).expect("ffprobe output file");
    let raw = Command::new("ffprobe")
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_streams",
            path.to_str().unwrap_or_default(),
        ])
        .output()
        .ok()
        .and_then(|o| serde_json::from_slice::<serde_json::Value>(&o.stdout).ok());

    let mut v_dur: Option<f64> = None;
    let mut a_dur: Option<f64> = None;
    let mut stream_count = 0usize;
    if let Some(val) = raw {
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
    let sync_delta = match (v_dur, a_dur) {
        (Some(v), Some(a)) => format!("{:.3}s (v={:.3}s, a={:.3}s)", (v - a).abs(), v, a),
        (Some(v), None) => format!("video-only (v={:.3}s)", v),
        (None, Some(a)) => format!("audio-only (a={:.3}s)", a),
        (None, None) => format!("format_dur={:?}", meta.duration_sec),
    };
    format!(
        "format={} dur={:?}s streams={} video={:?}x{:?} audio_codec={:?} av_sync={}",
        meta.format_name.as_deref().unwrap_or("?"),
        meta.duration_sec,
        stream_count,
        meta.width,
        meta.height,
        meta.audio_codec,
        sync_delta
    )
}

#[test]
#[ignore = "Real-world network matrix audit for Milestone 5.4"]
fn m54_platform_matrix_youtube_tiktok_instagram_and_edge_cases() {
    let root = create_audit_dir("matrix");
    println!("=== MILESTONE 5.4 REAL-WORLD PLATFORM MATRIX AUDIT ===");
    println!("Audit dir: {}", root.display());

    // -----------------------------------------------------------------------
    // 1. YouTube Public (Me at the zoo - 19s)
    // -----------------------------------------------------------------------
    let yt_url = "https://www.youtube.com/watch?v=jNQXAC9IVRw";
    println!("\n[1] YouTube Analyze: {}", yt_url);
    let t0 = Instant::now();
    match analyze_url(yt_url, None) {
        Ok(info) => {
            println!(
                "  OK ({:?}): title={:?}, dur={:?}s, formats={}",
                t0.elapsed(),
                info.title,
                info.duration_sec,
                info.formats.len()
            );
            for f in &info.formats {
                println!(
                    "    - {:?} | {} | {} | est={:?}",
                    f.id, f.label, f.container, f.estimated_size_bytes
                );
            }

            // 1a. YouTube Video (Best / MP4)
            let yt_vid_dir = root.join("yt_video");
            fs::create_dir_all(&yt_vid_dir).unwrap();
            let cancel = AtomicBool::new(false);
            let reg = ActiveProcessRegistry::new();
            let t_dl = Instant::now();
            let mut max_prog = 0u8;
            let res = download_media(
                "m54-yt-video",
                &DownloadMediaOptions {
        title: None,
                    url: yt_url.to_string(),
                    output_dir: yt_vid_dir.clone(),
                    mode: DownloadMediaMode::Video,
                    quality: QualityPresetId::BestAvailable,
                    audio_format: AudioOutputFormat::Mp3,
                    custom_filename: Some("yt_zoo_best".to_string()),
            estimated_bytes: None,
                },
                &cancel,
                Some(&reg),
                |u| {
                    if let Some(p) = u.progress {
                        max_prog = max_prog.max(p);
                    }
                },
            );
            match res {
                Ok(r) => {
                    println!(
                        "  [1a] YT Video Best OK ({:?}): file={} size={}B max_prog={}% temp_left={}",
                        t_dl.elapsed(),
                        r.output_path.display(),
                        r.size_bytes,
                        max_prog,
                        count_temp_artifacts(&yt_vid_dir)
                    );
                    println!("       FFprobe: {}", probe_av_sync(&r.output_path));
                }
                Err(e) => println!("  [1a] YT Video Best ERR [{}]: {}", e.code(), e),
            }

            // 1b. YouTube Audio Only (MP3)
            let yt_mp3_dir = root.join("yt_mp3");
            fs::create_dir_all(&yt_mp3_dir).unwrap();
            let t_dl = Instant::now();
            let res = download_media(
                "m54-yt-mp3",
                &DownloadMediaOptions {
        title: None,
                    url: yt_url.to_string(),
                    output_dir: yt_mp3_dir.clone(),
                    mode: DownloadMediaMode::AudioOnly,
                    quality: QualityPresetId::AudioOnly,
                    audio_format: AudioOutputFormat::Mp3,
                    custom_filename: Some("yt_zoo_audio".to_string()),
            estimated_bytes: None,
                },
                &cancel,
                Some(&reg),
                |_| {},
            );
            match res {
                Ok(r) => {
                    println!(
                        "  [1b] YT Audio MP3 OK ({:?}): file={} size={}B temp_left={}",
                        t_dl.elapsed(),
                        r.output_path.display(),
                        r.size_bytes,
                        count_temp_artifacts(&yt_mp3_dir)
                    );
                    println!("       FFprobe: {}", probe_av_sync(&r.output_path));
                }
                Err(e) => println!("  [1b] YT Audio MP3 ERR [{}]: {}", e.code(), e),
            }

            // 1c. YouTube Audio Only (M4A)
            let yt_m4a_dir = root.join("yt_m4a");
            fs::create_dir_all(&yt_m4a_dir).unwrap();
            let t_dl = Instant::now();
            let res = download_media(
                "m54-yt-m4a",
                &DownloadMediaOptions {
        title: None,
                    url: yt_url.to_string(),
                    output_dir: yt_m4a_dir.clone(),
                    mode: DownloadMediaMode::AudioOnly,
                    quality: QualityPresetId::AudioOnly,
                    audio_format: AudioOutputFormat::M4a,
                    custom_filename: Some("yt_zoo_audio_m4a".to_string()),
            estimated_bytes: None,
                },
                &cancel,
                Some(&reg),
                |_| {},
            );
            match res {
                Ok(r) => {
                    println!(
                        "  [1c] YT Audio M4A OK ({:?}): file={} size={}B temp_left={}",
                        t_dl.elapsed(),
                        r.output_path.display(),
                        r.size_bytes,
                        count_temp_artifacts(&yt_m4a_dir)
                    );
                    println!("       FFprobe: {}", probe_av_sync(&r.output_path));
                }
                Err(e) => println!("  [1c] YT Audio M4A ERR [{}]: {}", e.code(), e),
            }
        }
        Err(e) => println!("  ERR ({:?}) [{}]: {}", t0.elapsed(), e.code(), e),
    }

    // -----------------------------------------------------------------------
    // 2. TikTok Public
    // -----------------------------------------------------------------------
    let tt_url = "https://www.tiktok.com/@tiktok/video/7106594312292453675";
    println!("\n[2] TikTok Analyze: {}", tt_url);
    let t0 = Instant::now();
    match analyze_url(tt_url, None) {
        Ok(info) => {
            println!(
                "  OK ({:?}): title={:?}, dur={:?}s, formats={}",
                t0.elapsed(),
                info.title,
                info.duration_sec,
                info.formats.len()
            );
            let tt_vid_dir = root.join("tt_video");
            fs::create_dir_all(&tt_vid_dir).unwrap();
            let cancel = AtomicBool::new(false);
            let reg = ActiveProcessRegistry::new();
            let t_dl = Instant::now();
            let res = download_media(
                "m54-tt-video",
                &DownloadMediaOptions {
        title: None,
                    url: tt_url.to_string(),
                    output_dir: tt_vid_dir.clone(),
                    mode: DownloadMediaMode::Video,
                    quality: QualityPresetId::BestAvailable,
                    audio_format: AudioOutputFormat::Mp3,
                    custom_filename: Some("tt_public_best".to_string()),
            estimated_bytes: None,
                },
                &cancel,
                Some(&reg),
                |_| {},
            );
            match res {
                Ok(r) => {
                    println!(
                        "  [2a] TikTok Video OK ({:?}): file={} size={}B temp_left={}",
                        t_dl.elapsed(),
                        r.output_path.display(),
                        r.size_bytes,
                        count_temp_artifacts(&tt_vid_dir)
                    );
                    println!("       FFprobe: {}", probe_av_sync(&r.output_path));
                }
                Err(e) => println!("  [2a] TikTok Video ERR [{}]: {}", e.code(), e),
            }

            let tt_aud_dir = root.join("tt_audio");
            fs::create_dir_all(&tt_aud_dir).unwrap();
            let t_dl = Instant::now();
            let res = download_media(
                "m54-tt-audio",
                &DownloadMediaOptions {
        title: None,
                    url: tt_url.to_string(),
                    output_dir: tt_aud_dir.clone(),
                    mode: DownloadMediaMode::AudioOnly,
                    quality: QualityPresetId::AudioOnly,
                    audio_format: AudioOutputFormat::Mp3,
                    custom_filename: Some("tt_public_audio".to_string()),
            estimated_bytes: None,
                },
                &cancel,
                Some(&reg),
                |_| {},
            );
            match res {
                Ok(r) => {
                    println!(
                        "  [2b] TikTok Audio MP3 OK ({:?}): file={} size={}B temp_left={}",
                        t_dl.elapsed(),
                        r.output_path.display(),
                        r.size_bytes,
                        count_temp_artifacts(&tt_aud_dir)
                    );
                    println!("       FFprobe: {}", probe_av_sync(&r.output_path));
                }
                Err(e) => println!("  [2b] TikTok Audio MP3 ERR [{}]: {}", e.code(), e),
            }
        }
        Err(e) => println!("  ERR ({:?}) [{}]: {}", t0.elapsed(), e.code(), e),
    }

    // -----------------------------------------------------------------------
    // 3. Instagram Public (tanpa login/cookie)
    // -----------------------------------------------------------------------
    let ig_url = "https://www.instagram.com/reel/C8v1Z9xS123/";
    println!("\n[3] Instagram Analyze (no-cookie): {}", ig_url);
    let t0 = Instant::now();
    match analyze_url(ig_url, None) {
        Ok(info) => println!("  OK ({:?}): title={:?}", t0.elapsed(), info.title),
        Err(e) => println!("  EXPECTED/OBSERVED ERR ({:?}) [{}]: {}", t0.elapsed(), e.code(), e),
    }

    // -----------------------------------------------------------------------
    // 4. Edge Cases: URL salah, domain tidak didukung, video tidak ada, engine absen
    // -----------------------------------------------------------------------
    println!("\n[4] Edge Cases:");
    for (label, url) in [
        ("invalid_scheme_http", "http://www.youtube.com/watch?v=jNQXAC9IVRw"),
        ("invalid_syntax", "not-a-valid-url"),
        ("unsupported_domain", "https://example.com/video.mp4"),
        ("nonexistent_yt_video", "https://www.youtube.com/watch?v=00000000000"),
    ] {
        let res = analyze_url(url, None);
        match res {
            Ok(_) => println!("  {}: UNEXPECTED OK", label),
            Err(e) => println!("  {}: [{}] {}", label, e.code(), e),
        }
    }
    let no_engine = analyze_url_with_binary(yt_url, None, None);
    println!(
        "  engine_unavailable: [{}] {:?}",
        no_engine.as_ref().unwrap_err().code(),
        no_engine.unwrap_err().to_string()
    );

    // -----------------------------------------------------------------------
    // 5. Real Cancellation Mid-Download (YouTube) + Orphan & Temp Check
    // -----------------------------------------------------------------------
    println!("\n[5] Real Cancellation Mid-Download:");
    let cancel_dir = root.join("cancel_live");
    fs::create_dir_all(&cancel_dir).unwrap();
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let reg = Arc::new(ActiveProcessRegistry::new());
    let cancel_clone = Arc::clone(&cancel_flag);
    let reg_clone = Arc::clone(&reg);

    let killer = thread::spawn(move || {
        thread::sleep(Duration::from_millis(1200));
        cancel_clone.store(true, Ordering::SeqCst);
        let _ = reg_clone.terminate_job("m54-live-cancel");
    });

    let t_cancel = Instant::now();
    let cancel_res = download_media(
        "m54-live-cancel",
        &DownloadMediaOptions {
        title: None,
            url: "https://www.youtube.com/watch?v=aqz-KE-bpKQ".to_string(),
            output_dir: cancel_dir.clone(),
            mode: DownloadMediaMode::Video,
            quality: QualityPresetId::P1080,
            audio_format: AudioOutputFormat::Mp3,
            custom_filename: Some("bbb_cancel".to_string()),
            estimated_bytes: None,
        },
        &cancel_flag,
        Some(&reg),
        |u| {
            if u.stage == DownloadStage::Downloading {
                // progress observed
            }
        },
    );
    killer.join().unwrap();
    thread::sleep(Duration::from_millis(500));

    let yt_orphans = count_running_processes("yt-dlp.exe");
    let ff_orphans = count_running_processes("ffmpeg.exe");
    let temp_left = count_temp_artifacts(&cancel_dir);
    println!(
        "  Cancel result ({:?}): {:?} | yt-dlp orphans={} | ffmpeg orphans={} | temp_left={}",
        t_cancel.elapsed(),
        cancel_res.as_ref().map(|_| "OK").map_err(|e| e.code()),
        yt_orphans,
        ff_orphans,
        temp_left
    );
    assert_eq!(cancel_res.unwrap_err().code(), "cancelled");
    assert_eq!(yt_orphans, 0, "yt-dlp.exe orphan detected!");
    assert_eq!(ff_orphans, 0, "ffmpeg.exe orphan detected!");
    assert_eq!(temp_left, 0, "temp/part files left behind!");

    let _ = fs::remove_dir_all(&root);
    println!("\n=== MILESTONE 5.4 MATRIX AUDIT COMPLETE ===");
}
