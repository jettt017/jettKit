use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;

use image::{ImageBuffer, Rgba};
use jettkit_lib::engines::downloader::{
    analyze_url_with_binary, classify_yt_dlp_stderr, validate_and_sanitize_url, DownloaderError,
    YtDlpBinary,
};
use jettkit_lib::services::thumbnail_service::{
    ThumbnailCacheConfig, ThumbnailKind, ThumbnailRequest, ThumbnailService,
};
use jettkit_lib::storage::{NewJob, NewJobInput, Storage};

fn bundled_ffmpeg() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let sidecar = manifest_dir
        .join("resources")
        .join("sidecars")
        .join("ffmpeg.exe");
    if sidecar.is_file() {
        sidecar
    } else {
        PathBuf::from("ffmpeg")
    }
}

fn run_ffmpeg(ffmpeg: &Path, args: &[&str]) {
    let status = Command::new(ffmpeg)
        .args(args)
        .status()
        .expect("spawn ffmpeg for fixture");
    assert!(status.success(), "ffmpeg failed for args: {:?}", args);
}

#[tokio::test]
#[ignore = "Heavy Phase 7.10 M7.10.8 stress test & benchmark — run explicitly with --ignored --nocapture"]
async fn phase7_10_m8_full_stress_and_benchmark() {
    let stress_root = PathBuf::from(r"D:\temp\phase-7-10-stress");
    if stress_root.exists() {
        let _ = fs::remove_dir_all(&stress_root);
    }
    fs::create_dir_all(&stress_root).expect("create stress root");

    let video_dir = stress_root.join("video");
    let audio_dir = stress_root.join("audio");
    let img_dir = stress_root.join("images");
    let cache_dir = stress_root.join("thumb_cache");
    let db_dir = stress_root.join("db");
    fs::create_dir_all(&video_dir).unwrap();
    fs::create_dir_all(&audio_dir).unwrap();
    fs::create_dir_all(&img_dir).unwrap();
    fs::create_dir_all(&cache_dir).unwrap();
    fs::create_dir_all(&db_dir).unwrap();

    let ffmpeg = bundled_ffmpeg();
    println!("=== PHASE 7.10 M7.10.8 STRESS TEST & BENCHMARK ===");
    println!("FFmpeg: {}", ffmpeg.display());

    // -------------------------------------------------------------------------
    // 1. Generate Video Fixtures
    // -------------------------------------------------------------------------
    let t_gen = Instant::now();
    let v_10s = video_dir.join("video_10s_720p.mp4");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "testsrc2=size=1280x720:rate=30:duration=10",
            "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=10",
            "-c:v", "libx264", "-preset", "ultrafast", "-g", "30", "-pix_fmt", "yuv420p",
            "-c:a", "aac", "-b:a", "128k",
            v_10s.to_str().unwrap(),
        ],
    );

    let v_3m = video_dir.join("video_3m_720p.mp4");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-stream_loop", "17", "-i", v_10s.to_str().unwrap(),
            "-c", "copy", "-t", "180",
            v_3m.to_str().unwrap(),
        ],
    );

    let v_30m = video_dir.join("video_30m_720p.mp4");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-stream_loop", "179", "-i", v_10s.to_str().unwrap(),
            "-c", "copy", "-t", "1800",
            v_30m.to_str().unwrap(),
        ],
    );

    let v_1h = video_dir.join("video_1h_720p.mp4");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-stream_loop", "359", "-i", v_10s.to_str().unwrap(),
            "-c", "copy", "-t", "3600",
            v_1h.to_str().unwrap(),
        ],
    );

    let v_1080p = video_dir.join("video_1080p.mp4");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "testsrc2=size=1920x1080:rate=30:duration=8",
            "-f", "lavfi", "-i", "sine=frequency=520:sample_rate=48000:duration=8",
            "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p",
            "-c:a", "aac", "-b:a", "128k",
            v_1080p.to_str().unwrap(),
        ],
    );

    let v_4k = video_dir.join("video_4k.mp4");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "testsrc2=size=3840x2160:rate=24:duration=4",
            "-f", "lavfi", "-i", "sine=frequency=600:sample_rate=48000:duration=4",
            "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p",
            "-c:a", "aac", "-b:a", "128k",
            v_4k.to_str().unwrap(),
        ],
    );

    let v_portrait = video_dir.join("video_portrait_720x1280.mp4");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "testsrc2=size=720x1280:rate=30:duration=8",
            "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=8",
            "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p",
            "-c:a", "aac", "-b:a", "128k",
            v_portrait.to_str().unwrap(),
        ],
    );

    let v_silent = video_dir.join("video_silent.mp4");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "testsrc2=size=1280x720:rate=30:duration=8",
            "-an", "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p",
            v_silent.to_str().unwrap(),
        ],
    );

    let v_vfr = video_dir.join("video_vfr.mp4");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "testsrc2=size=1280x720:rate=30:duration=8",
            "-vf", "mpdecimate,setpts=N/FRAME_RATE/TB",
            "-vsync", "vfr", "-an",
            "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p",
            v_vfr.to_str().unwrap(),
        ],
    );

    let v_corrupt = video_dir.join("video_corrupt.mp4");
    fs::write(&v_corrupt, b"NOT_A_VALID_MP4_HEADER_CORRUPT_DATA_1234567890").unwrap();

    // -------------------------------------------------------------------------
    // 2. Generate Audio Fixtures
    // -------------------------------------------------------------------------
    let a_mp3 = audio_dir.join("audio_short_stereo.mp3");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=44100:duration=10",
            "-ac", "2", "-c:a", "libmp3lame", "-b:a", "192k",
            a_mp3.to_str().unwrap(),
        ],
    );

    let a_vbr_mp3 = audio_dir.join("audio_vbr.mp3");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "sine=frequency=523:sample_rate=44100:duration=10",
            "-ac", "2", "-c:a", "libmp3lame", "-q:a", "4",
            a_vbr_mp3.to_str().unwrap(),
        ],
    );

    let a_long_mp3 = audio_dir.join("audio_long_10m.mp3");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-stream_loop", "59", "-i", a_mp3.to_str().unwrap(),
            "-c", "copy", "-t", "600",
            a_long_mp3.to_str().unwrap(),
        ],
    );

    let a_wav_mono = audio_dir.join("audio_mono.wav");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "sine=frequency=330:sample_rate=44100:duration=10",
            "-ac", "1", "-c:a", "pcm_s16le",
            a_wav_mono.to_str().unwrap(),
        ],
    );

    let a_flac = audio_dir.join("audio_stereo.flac");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=10",
            "-ac", "2", "-c:a", "flac",
            a_flac.to_str().unwrap(),
        ],
    );

    let a_aac = audio_dir.join("audio_stereo.aac");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=10",
            "-ac", "2", "-c:a", "aac", "-b:a", "128k",
            a_aac.to_str().unwrap(),
        ],
    );

    let a_m4a = audio_dir.join("audio_stereo.m4a");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=10",
            "-ac", "2", "-c:a", "aac", "-b:a", "128k",
            a_m4a.to_str().unwrap(),
        ],
    );

    let a_ogg = audio_dir.join("audio_stereo.ogg");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=10",
            "-ac", "2", "-c:a", "libvorbis", "-q:a", "4",
            a_ogg.to_str().unwrap(),
        ],
    );

    let a_opus = audio_dir.join("audio_stereo.opus");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=10",
            "-ac", "2", "-c:a", "libopus", "-b:a", "96k",
            a_opus.to_str().unwrap(),
        ],
    );

    let a_silence = audio_dir.join("audio_silence.wav");
    run_ffmpeg(
        &ffmpeg,
        &[
            "-y", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "anullsrc=r=44100:cl=stereo",
            "-t", "10", "-c:a", "pcm_s16le",
            a_silence.to_str().unwrap(),
        ],
    );

    let a_corrupt = audio_dir.join("audio_corrupt.mp3");
    fs::write(&a_corrupt, b"CORRUPT_AUDIO_PAYLOAD_NOT_MP3").unwrap();

    println!("Fixtures generated in {:.2}s", t_gen.elapsed().as_secs_f64());

    // -------------------------------------------------------------------------
    // 3. Benchmark Video Thumbnails & Filmstrips
    // -------------------------------------------------------------------------
    let svc = Arc::new(ThumbnailService::new(ThumbnailCacheConfig::with_dir(
        cache_dir.clone(),
    )));

    println!("\n--- VIDEO THUMBNAIL & FILMSTRIP BENCHMARK ---");
    let video_cases: Vec<(&str, &Path, bool)> = vec![
        ("10s 720p landscape", &v_10s, true),
        ("3m 720p", &v_3m, true),
        ("30m 720p", &v_30m, true),
        ("1h 720p", &v_1h, true),
        ("1080p", &v_1080p, true),
        ("4K (3840x2160)", &v_4k, true),
        ("Portrait (720x1280)", &v_portrait, true),
        ("Silent (no audio)", &v_silent, true),
        ("VFR", &v_vfr, true),
        ("Corrupt MP4", &v_corrupt, false),
    ];

    for (label, path, expect_ok) in &video_cases {
        let t0 = Instant::now();
        let res = svc
            .get_or_generate_local(ThumbnailRequest {
                source_path: path.display().to_string(),
                kind: ThumbnailKind::Video,
                max_width: 320,
                max_height: 180,
                request_id: None,
            })
            .await;
        let cold_ms = t0.elapsed().as_secs_f64() * 1000.0;

        let t1 = Instant::now();
        let res_cached = svc
            .get_or_generate_local(ThumbnailRequest {
                source_path: path.display().to_string(),
                kind: ThumbnailKind::Video,
                max_width: 320,
                max_height: 180,
                request_id: None,
            })
            .await;
        let cached_ms = t1.elapsed().as_secs_f64() * 1000.0;

        if *expect_ok {
            let r = res.expect("video thumb ok");
            let rc = res_cached.expect("video thumb cached ok");
            assert_eq!(r.status, "ready", "expected ready for {}", label);
            assert!(rc.cache_hit, "expected cache hit for {}", label);

            // Filmstrip (10 frames)
            let tf0 = Instant::now();
            let fs_res = svc
                .generate_video_filmstrip(
                    &path.display().to_string(),
                    10,
                    160,
                    None,
                    |_| {},
                )
                .await
                .expect("filmstrip ok");
            let fs_cold_ms = tf0.elapsed().as_secs_f64() * 1000.0;

            let tf1 = Instant::now();
            let fs_cached = svc
                .generate_video_filmstrip(
                    &path.display().to_string(),
                    10,
                    160,
                    None,
                    |_| {},
                )
                .await
                .expect("filmstrip cached ok");
            let fs_cached_ms = tf1.elapsed().as_secs_f64() * 1000.0;

            assert!(!fs_res.frames.is_empty(), "filmstrip frames > 0 for {}", label);
            println!(
                "VIDEO | {:20} | thumb cold={:6.1}ms | thumb hit={:5.2}ms | filmstrip(10) cold={:7.1}ms | hit={:5.1}ms | frames={}",
                label, cold_ms, cached_ms, fs_cold_ms, fs_cached_ms, fs_cached.frames.len()
            );
        } else {
            let ok_fallback = match res {
                Ok(r) => r.status == "fallback",
                Err(_) => true,
            };
            assert!(ok_fallback, "corrupt video must fail or fallback cleanly");
            println!(
                "VIDEO | {:20} | graceful_reject/fallback={:.1}ms | PASS",
                label, cold_ms
            );
        }
    }

    // Mid-flight Filmstrip Cancellation Latency
    let cancel_req_id = "bench-cancel-filmstrip".to_string();
    let svc_c = Arc::clone(&svc);
    let v_4k_str = v_4k.display().to_string();
    let req_id_clone = cancel_req_id.clone();
    // Clear cache first so filmstrip actually runs FFmpeg
    let _ = svc.clear_cache();
    let handle = tokio::spawn(async move {
        svc_c
            .generate_video_filmstrip(&v_4k_str, 16, 160, Some(req_id_clone), |_| {})
            .await
    });
    tokio::time::sleep(std::time::Duration::from_millis(80)).await;
    let tc = Instant::now();
    let cancelled = svc.cancel_request(&cancel_req_id);
    let _ = handle.await;
    let cancel_latency_ms = tc.elapsed().as_secs_f64() * 1000.0;
    println!(
        "CANCEL | filmstrip mid-flight | triggered={} | latency={:.1}ms",
        cancelled, cancel_latency_ms
    );

    // -------------------------------------------------------------------------
    // 4. Benchmark Audio Waveforms (All Formats)
    // -------------------------------------------------------------------------
    println!("\n--- AUDIO WAVEFORM BENCHMARK ---");
    let audio_cases: Vec<(&str, &Path, bool, bool)> = vec![
        ("MP3 CBR 10s stereo", &a_mp3, true, false),
        ("MP3 VBR 10s stereo", &a_vbr_mp3, true, false),
        ("MP3 Long 10m stereo", &a_long_mp3, true, false),
        ("WAV 10s mono", &a_wav_mono, true, false),
        ("FLAC 10s stereo", &a_flac, true, false),
        ("AAC 10s stereo", &a_aac, true, false),
        ("M4A 10s stereo", &a_m4a, true, false),
        ("OGG 10s stereo", &a_ogg, true, false),
        ("Opus 10s stereo", &a_opus, true, false),
        ("WAV Silence 10s", &a_silence, true, true),
        ("Corrupt MP3", &a_corrupt, false, false),
    ];

    for (label, path, expect_ok, is_silence) in &audio_cases {
        let t0 = Instant::now();
        let res = svc
            .generate_audio_waveform(&path.display().to_string(), 240, None)
            .await;
        let cold_ms = t0.elapsed().as_secs_f64() * 1000.0;

        if *expect_ok {
            let wf = res.unwrap_or_else(|e| panic!("waveform failed for {}: {}", label, e));
            assert_eq!(wf.peaks.len(), 240, "expected 240 buckets for {}", label);
            let max_peak = wf.peaks.iter().copied().fold(0.0_f32, f32::max);
            if *is_silence {
                assert!(max_peak < 0.01, "silence max_peak should be ~0, got {}", max_peak);
            } else {
                assert!(max_peak > 0.1, "tone max_peak should be >0.1, got {}", max_peak);
            }

            let t1 = Instant::now();
            let wf_hit = svc
                .generate_audio_waveform(&path.display().to_string(), 240, None)
                .await
                .expect("waveform cache hit");
            let hit_ms = t1.elapsed().as_secs_f64() * 1000.0;
            assert!(wf_hit.cache_hit, "expected disk cache hit for {}", label);

            println!(
                "AUDIO | {:20} | cold={:6.1}ms | cache_hit={:5.2}ms | buckets={} | max_peak={:.3}",
                label, cold_ms, hit_ms, wf.peaks.len(), max_peak
            );
        } else {
            assert!(res.is_err(), "corrupt audio must fail cleanly");
            println!(
                "AUDIO | {:20} | graceful_reject={:.1}ms | PASS",
                label, cold_ms
            );
        }
    }

    // -------------------------------------------------------------------------
    // 5. History & Queue Scale Benchmark (10, 100, 500, 1000 items) + Concurrent Thumbs
    // -------------------------------------------------------------------------
    println!("\n--- HISTORY & QUEUE SCALE BENCHMARK ---");
    // Create 32 real PNGs for concurrent thumbnail generation
    let mut sample_imgs = Vec::new();
    for i in 0..32u32 {
        let p = img_dir.join(format!("img_{:02}.png", i));
        let img = ImageBuffer::from_fn(256, 144, |x, y| {
            Rgba([
                ((x + i * 7) % 255) as u8,
                ((y + i * 11) % 255) as u8,
                160,
                255,
            ])
        });
        img.save(&p).unwrap();
        sample_imgs.push(p);
    }

    for &scale in &[10usize, 100, 500, 1000] {
        let db_path = db_dir.join(format!("bench_{}.db", scale));
        let storage = Storage::open(&db_path).expect("open db");
        let t_ins = Instant::now();
        for i in 0..scale {
            let img_path = &sample_imgs[i % sample_imgs.len()];
            let jid = format!("job-{}-{}", scale, i);
            storage
                .insert_job(&NewJob {
                    id: jid.clone(),
                    title: format!("media-{}.png", i),
                    operation: "image_convert".to_string(),
                    operation_label: "Convert to WebP".to_string(),
                    output_dir: img_dir.display().to_string(),
                    options_json: "{}".to_string(),
                    input: NewJobInput {
                        id: format!("in-{}-{}", scale, i),
                        source_name: format!("src-{}.png", i),
                        source_path: img_path.display().to_string(),
                        size_bytes: 2048,
                        mime_type: "image/png".to_string(),
                        width: Some(256),
                        height: Some(144),
                        has_alpha: Some(true),
                    },
                })
                .unwrap();
            storage
                .update_job_state(&jid, "completed", "Completed", Some(100), None, None, None)
                .unwrap();
            storage
                .record_output(
                    &format!("out-{}-{}", scale, i),
                    &jid,
                    &format!("media-{}.png", i),
                    &img_path.display().to_string(),
                    &img_dir.display().to_string(),
                    1024,
                    Some("256x144"),
                )
                .unwrap();
        }
        let ins_ms = t_ins.elapsed().as_secs_f64() * 1000.0;

        let t_jobs = Instant::now();
        let jobs = storage.list_jobs().unwrap();
        let list_jobs_ms = t_jobs.elapsed().as_secs_f64() * 1000.0;

        let t_hist = Instant::now();
        let hist = storage.list_history().unwrap();
        let list_hist_ms = t_hist.elapsed().as_secs_f64() * 1000.0;

        assert_eq!(jobs.len(), scale);
        assert_eq!(hist.len(), scale);
        println!(
            "SCALE | {:4} items | insert={:7.1}ms | list_jobs={:5.2}ms | list_history={:5.2}ms",
            scale, ins_ms, list_jobs_ms, list_hist_ms
        );
    }

    // Concurrent 32-thumbnail burst + invalidation + restart persistence + clear
    let t_conc = Instant::now();
    let mut handles = Vec::new();
    for p in &sample_imgs {
        let s = Arc::clone(&svc);
        let sp = p.display().to_string();
        handles.push(tokio::spawn(async move {
            s.get_or_generate_local(ThumbnailRequest {
                source_path: sp,
                kind: ThumbnailKind::Image,
                max_width: 160,
                max_height: 100,
                request_id: None,
            })
            .await
        }));
    }
    for h in handles {
        let r = h.await.unwrap().expect("concurrent thumb ok");
        assert_eq!(r.status, "ready");
    }
    let conc_ms = t_conc.elapsed().as_secs_f64() * 1000.0;
    let stats_before = svc.cache_stats();

    // Restart persistence check: new ThumbnailService pointing to same cache_dir
    let svc_restarted = ThumbnailService::new(ThumbnailCacheConfig::with_dir(cache_dir.clone()));
    let t_restart_hit = Instant::now();
    let hit_after_restart = svc_restarted
        .get_or_generate_local(ThumbnailRequest {
            source_path: sample_imgs[0].display().to_string(),
            kind: ThumbnailKind::Image,
            max_width: 160,
            max_height: 100,
            request_id: None,
        })
        .await
        .expect("restart disk cache hit");
    let restart_hit_ms = t_restart_hit.elapsed().as_secs_f64() * 1000.0;
    assert!(hit_after_restart.cache_hit, "must hit disk cache after restart");

    let invalidated = svc_restarted.invalidate_for_source(&sample_imgs[0].display().to_string());
    let stats_cleared = svc_restarted.clear_cache().expect("clear cache");
    assert_eq!(stats_cleared.disk_entries, 0);
    println!(
        "CACHE | 32 concurrent imgs={:.1}ms | disk_entries={} ({} bytes) | restart_hit={:.2}ms | invalidated={} | post_clear_entries={}",
        conc_ms, stats_before.disk_entries, stats_before.disk_bytes, restart_hit_ms, invalidated, stats_cleared.disk_entries
    );

    // -------------------------------------------------------------------------
    // 6. Downloader Stress (Zero live yt-dlp.exe spam)
    // -------------------------------------------------------------------------
    println!("\n--- DOWNLOADER STRESS & EDGE CASES ---");
    assert!(validate_and_sanitize_url("not-a-url").is_err());
    assert!(validate_and_sanitize_url("http://www.youtube.com/watch?v=abc").is_err());
    assert!(validate_and_sanitize_url("https://evil.example.com/video").is_err());
    assert!(validate_and_sanitize_url("https://www.tiktok.com/@user/photo/12345").is_ok());

    // Rapid URL change & cancellation latency (50 iterations)
    let fake_bin = YtDlpBinary {
        path: PathBuf::from("nonexistent-yt-dlp.exe"),
        version: Some("2026.12.12".to_string()),
        source: "bench".to_string(),
    };
    let t_rapid = Instant::now();
    for i in 0..50 {
        let flag = AtomicBool::new(true);
        let url = format!("https://www.youtube.com/watch?v=dQw4w9WgX{:02}", i);
        let err = analyze_url_with_binary(&url, Some(&fake_bin), Some(&flag)).unwrap_err();
        assert!(matches!(err, DownloaderError::Cancelled));
    }
    let rapid_us = t_rapid.elapsed().as_micros() as f64 / 50.0;

    // Thumbnail SSRF & unavailable tests
    let ssrf_err = svc.fetch_and_cache_remote_thumbnail(
        &["https://127.0.0.1/thumb.jpg".to_string()],
        320,
        180,
    );
    assert!(ssrf_err.is_err());
    let bad_host_err = svc.fetch_and_cache_remote_thumbnail(
        &["https://untrusted.example.org/thumb.jpg".to_string()],
        320,
        180,
    );
    assert!(bad_host_err.is_err());

    // Unsupported media & Instagram restricted classifications
    assert_eq!(
        classify_yt_dlp_stderr("ERROR: [Instagram] abc: No video formats found!").code(),
        "unsupported_media_type"
    );
    assert_eq!(
        classify_yt_dlp_stderr("ERROR: [Instagram] abc: login required").code(),
        "login_required"
    );
    assert_eq!(
        classify_yt_dlp_stderr("ERROR: [Instagram] abc: HTTP Error 429: Too Many Requests").code(),
        "rate_limited"
    );
    assert_eq!(
        classify_yt_dlp_stderr("ERROR: [Instagram] abc: empty media response").code(),
        "metadata_unavailable"
    );
    println!(
        "DOWNLOADER | 50x rapid URL cancel avg={:.1}us | invalid/SSRF/unsupported/IG-restricted=ALL PASS",
        rapid_us
    );

    // -------------------------------------------------------------------------
    // 7. Cleanup D:\temp\phase-7-10-stress
    // -------------------------------------------------------------------------
    fs::remove_dir_all(&stress_root).expect("cleanup stress root");
    assert!(!stress_root.exists(), "stress root must be cleanly removed");
    println!("CLEANUP | D:\\temp\\phase-7-10-stress removed | temp_leftovers=0");
}
