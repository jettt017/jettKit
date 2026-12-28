use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use jettkit_lib::commands::{get_capabilities, inspect_input_path as inspect_input};
use jettkit_lib::engines::ffmpeg::{
    detect_hw_encoders, get_ffmpeg_binaries, probe_media, run_ffmpeg_streaming,
    run_ffmpeg_with_encoder_plan, ActiveProcessRegistry, FfmpegError,
};
use jettkit_lib::files::temp_output_path;
use tempfile::TempDir;

#[test]
fn capabilities_detects_local_ffmpeg_via_path() {
    let bins = get_ffmpeg_binaries().expect("FFmpeg/FFprobe should be available in Windows PATH");
    assert!(bins.ffmpeg_path.is_file());
    assert!(bins.ffprobe_path.is_file());
    assert!(bins.version.as_deref().map(|v| !v.is_empty()).unwrap_or(false));

    let caps = get_capabilities(None);
    let ffmpeg_cap = caps
        .iter()
        .find(|c| c.id == "ffmpeg")
        .expect("ffmpeg capability entry must exist");
    assert_eq!(ffmpeg_cap.status, "connected");
    assert!(ffmpeg_cap.version.is_some());
}

#[test]
fn ffprobe_inspects_real_video_audio_and_silent_video() {
    let dir = TempDir::new().unwrap();
    let cancel = AtomicBool::new(false);

    // 1) Generate synthetic MP4 with video (320x240, 25fps, 1.5s) + AAC audio
    let video_path = dir.path().join("sample_av.mp4");
    let args_av: Vec<String> = [
        "-y",
        "-f",
        "lavfi",
        "-i",
        "testsrc=duration=1.5:size=320x240:rate=25",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=440:duration=1.5",
        "-c:v",
        "libx264",
        "-preset",
        "ultrafast",
        "-pix_fmt",
        "yuv420p",
        "-c:a",
        "aac",
        "-b:a",
        "128k",
        video_path.to_str().unwrap(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();

    let mut progress_ticks = 0usize;
    run_ffmpeg_streaming(
        "test-gen-av",
        &args_av,
        Some(&video_path),
        Some(1.5),
        &cancel,
        None,
        |_u| {
            progress_ticks += 1;
        },
    )
    .expect("synthetic video generation should succeed");
    assert!(progress_ticks > 0, "expected at least one -progress pipe:1 update");

    let probed = probe_media(&video_path).expect("probe_media should parse video");
    assert!(probed.has_video);
    assert!(probed.has_audio);
    assert_eq!(probed.width, Some(320));
    assert_eq!(probed.height, Some(240));
    assert_eq!(probed.video_codec.as_deref(), Some("h264"));
    assert_eq!(probed.audio_codec.as_deref(), Some("aac"));
    assert!(probed.duration_sec.unwrap_or(0.0) >= 1.0);
    assert!((probed.fps.unwrap_or(0.0) - 25.0).abs() < 0.5);

    let inspected = inspect_input(video_path.display().to_string()).expect("inspect_input video");
    assert_eq!(inspected.kind, "video");
    assert_eq!(inspected.width, Some(320));
    assert_eq!(inspected.height, Some(240));
    assert_eq!(inspected.has_audio, Some(true));
    assert_eq!(inspected.video_codec.as_deref(), Some("h264"));
    assert_eq!(inspected.audio_codec.as_deref(), Some("aac"));

    // 2) Generate silent video (no audio stream)
    let silent_path = dir.path().join("silent.mp4");
    let args_silent: Vec<String> = [
        "-y",
        "-f",
        "lavfi",
        "-i",
        "testsrc=duration=1.0:size=160x120:rate=20",
        "-an",
        "-c:v",
        "libx264",
        "-preset",
        "ultrafast",
        silent_path.to_str().unwrap(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    run_ffmpeg_streaming("test-gen-silent", &args_silent, Some(&silent_path), Some(1.0), &cancel, None, |_| {})
        .expect("silent video generation should succeed");

    let inspected_silent = inspect_input(silent_path.display().to_string()).expect("inspect silent");
    assert_eq!(inspected_silent.kind, "video");
    assert_eq!(inspected_silent.has_audio, Some(false));
    assert!(inspected_silent.audio_codec.is_none());

    // 3) Generate audio-only WAV/MP3
    let audio_path = dir.path().join("sample.mp3");
    let args_audio: Vec<String> = [
        "-y",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=523:duration=1.2",
        "-c:a",
        "libmp3lame",
        "-b:a",
        "128k",
        audio_path.to_str().unwrap(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    run_ffmpeg_streaming("test-gen-audio", &args_audio, Some(&audio_path), Some(1.2), &cancel, None, |_| {})
        .expect("audio generation should succeed");

    let inspected_audio = inspect_input(audio_path.display().to_string()).expect("inspect audio");
    assert_eq!(inspected_audio.kind, "audio");
    assert_eq!(inspected_audio.has_audio, Some(true));
    assert_eq!(inspected_audio.audio_codec.as_deref(), Some("mp3"));
    assert!(inspected_audio.duration_sec.unwrap_or(0.0) >= 1.0);
}

#[test]
fn hw_accel_detection_and_cpu_fallback_preserves_codec() {
    let bins = get_ffmpeg_binaries().expect("FFmpeg must be in PATH");
    let _hw = detect_hw_encoders(&bins.ffmpeg_path);

    let dir = TempDir::new().unwrap();
    let temp_out = temp_output_path(dir.path(), "job-fallback", "mp4");
    let cancel = AtomicBool::new(false);

    // Simulate a failing HW encoder followed by CPU fallback preserving H.264
    let plan = vec![
        "nonexistent_hw_h264_encoder".to_string(),
        "libx264".to_string(),
    ];

    let result = run_ffmpeg_with_encoder_plan(
        "job-fallback",
        &plan,
        &temp_out,
        Some(1.0),
        &cancel,
        None,
        &mut |encoder| {
            vec![
                "-y".to_string(),
                "-f".to_string(),
                "lavfi".to_string(),
                "-i".to_string(),
                "testsrc=duration=1.0:size=160x120:rate=24".to_string(),
                "-c:v".to_string(),
                encoder.to_string(),
                "-pix_fmt".to_string(),
                "yuv420p".to_string(),
                temp_out.to_str().unwrap().to_string(),
            ]
        },
        &mut |_u| {},
    )
    .expect("fallback to libx264 should succeed");

    assert_eq!(result.encoder_used, "libx264");
    assert!(result.fallback_used);
    assert!(result.fallback_reason.is_some());

    let probed = probe_media(&temp_out).expect("fallback output must be valid media");
    assert_eq!(probed.video_codec.as_deref(), Some("h264"));
}

#[test]
fn cancel_mid_ffmpeg_terminates_cleanly_without_orphan_or_temp_file() {
    let dir = TempDir::new().unwrap();
    let job_id = "job-cancel-ffmpeg";
    let temp_out = temp_output_path(dir.path(), job_id, "mp4");
    let cancel = Arc::new(AtomicBool::new(false));
    let registry = ActiveProcessRegistry::new();

    // Long synthetic encode that would take many seconds if not cancelled
    let args: Vec<String> = [
        "-y",
        "-f",
        "lavfi",
        "-i",
        "testsrc2=duration=60:size=640x480:rate=30",
        "-c:v",
        "libx264",
        "-preset",
        "slow",
        temp_out.to_str().unwrap(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();

    let cancel_trigger = Arc::clone(&cancel);
    let registry_trigger = registry.clone();
    let trigger_thread = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        cancel_trigger.store(true, Ordering::SeqCst);
        registry_trigger.terminate_job(job_id);
    });

    let started = Instant::now();
    let res = run_ffmpeg_streaming(
        job_id,
        &args,
        Some(&temp_out),
        Some(60.0),
        &cancel,
        Some(&registry),
        |_| {},
    );
    let _ = trigger_thread.join();

    assert!(
        matches!(res, Err(FfmpegError::Cancelled)),
        "expected Cancelled error, got {:?}",
        res
    );
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "cancellation should terminate promptly, took {:?}",
        started.elapsed()
    );
    assert!(
        !temp_out.exists(),
        "temporary output file must be cleaned up after cancellation"
    );
    assert!(
        !registry.terminate_job(job_id),
        "job PID must be unregistered after cancellation"
    );
}
