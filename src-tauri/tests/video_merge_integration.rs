use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use jettkit_lib::engines::ffmpeg::{
    get_ffmpeg_binaries, probe_media, ActiveProcessRegistry, HardwareAccelMode,
};
use jettkit_lib::engines::video::{
    check_video_merge_compatibility, process_video, VideoEngineError, VideoJobOptions,
};

fn unique_test_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "jettkit-vmerge-{}-{}",
        label,
        uuid::Uuid::new_v4()
    ));
    fs::create_dir_all(&dir).expect("create temp test dir");
    dir
}

fn generate_test_video(
    out_path: &Path,
    width: u32,
    height: u32,
    fps: u32,
    duration_sec: u32,
    with_audio: bool,
) {
    let bins = get_ffmpeg_binaries().expect("FFmpeg must be installed for integration tests");
    let mut cmd = Command::new(&bins.ffmpeg_path);
    cmd.arg("-y")
        .arg("-f")
        .arg("lavfi")
        .arg("-i")
        .arg(format!("testsrc=duration={}:size={}x{}:rate={}", duration_sec, width, height, fps));

    if with_audio {
        cmd.arg("-f")
            .arg("lavfi")
            .arg("-i")
            .arg(format!("sine=frequency=440:duration={}", duration_sec))
            .arg("-c:a")
            .arg("aac")
            .arg("-b:a")
            .arg("128k");
    }

    cmd.arg("-c:v")
        .arg("libx264")
        .arg("-preset")
        .arg("ultrafast")
        .arg("-pix_fmt")
        .arg("yuv420p")
        .arg(out_path);

    let output = cmd.output().expect("run ffmpeg fixture generator");
    assert!(
        output.status.success(),
        "Failed to generate test video {}: {}",
        out_path.display(),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn video_merge_compatible_clips_uses_stream_copy() {
    if get_ffmpeg_binaries().is_none() {
        return;
    }
    let dir = unique_test_dir("stream-copy");
    let clip1 = dir.join("clip1.mp4");
    let clip2 = dir.join("clip2.mp4");
    let out_dir = dir.join("out");
    fs::create_dir_all(&out_dir).unwrap();

    generate_test_video(&clip1, 640, 360, 30, 3, true);
    generate_test_video(&clip2, 640, 360, 30, 4, true);

    let (compat, _) = check_video_merge_compatibility(&[clip1.clone(), clip2.clone()])
        .expect("compatibility check");
    assert!(compat.compatible, "Expected compatible clips, got: {:?}", compat.reasons);
    assert_eq!(compat.recommended_strategy, "stream_copy");

    let opts = VideoJobOptions {
        mode: "merge".to_string(),
        target_mb: None,
        codec: "h264_aac".to_string(),
        resolution: Some("original".to_string()),
        preset: Some("fast".to_string()),
        audio_bitrate_kbps: 128,
        trim_start_sec: None,
        trim_end_sec: None,
        merge_paths: Some(vec![clip1.display().to_string(), clip2.display().to_string()]),
        merge_strategy: Some("auto".to_string()),
        output_dir: out_dir.display().to_string(),
    };

    let cancel = AtomicBool::new(false);
    let result = process_video(
        "job-merge-copy",
        &clip1,
        &opts,
        HardwareAccelMode::CpuOnly,
        &cancel,
        None,
        |_, _, _| {},
    )
    .expect("stream copy merge should succeed");

    assert_eq!(result.encoder_used, "stream_copy");
    assert!(result.output_path.exists());
    let probed = probe_media(&result.output_path).expect("probe merged output");
    assert!(probed.has_video);
    assert!(probed.has_audio);
    let dur = probed.duration_sec.unwrap_or(0.0);
    assert!((dur - 7.0).abs() < 0.8, "Expected ~7s duration, got {:.2}s", dur);

    // Ensure no temp files left behind
    let leftovers: Vec<_> = fs::read_dir(&out_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().starts_with(".jettkit-tmp-"))
        .collect();
    assert!(leftovers.is_empty(), "Unexpected temp files: {:?}", leftovers);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn video_merge_mixed_resolution_and_fps_reencodes_cleanly() {
    if get_ffmpeg_binaries().is_none() {
        return;
    }
    let dir = unique_test_dir("mixed-res");
    let clip1 = dir.join("hd.mp4");
    let clip2 = dir.join("sd.mp4");
    let out_dir = dir.join("out");
    fs::create_dir_all(&out_dir).unwrap();

    generate_test_video(&clip1, 1280, 720, 30, 3, true);
    generate_test_video(&clip2, 640, 360, 24, 3, true);

    let (compat, _) = check_video_merge_compatibility(&[clip1.clone(), clip2.clone()])
        .expect("compatibility check");
    assert!(!compat.compatible);
    assert_eq!(compat.recommended_strategy, "reencode");
    assert!(compat.reasons.iter().any(|r| r.contains("resolutions")));

    let opts = VideoJobOptions {
        mode: "merge".to_string(),
        target_mb: None,
        codec: "h264_aac".to_string(),
        resolution: Some("720p".to_string()),
        preset: Some("fast".to_string()),
        audio_bitrate_kbps: 128,
        trim_start_sec: None,
        trim_end_sec: None,
        merge_paths: Some(vec![clip1.display().to_string(), clip2.display().to_string()]),
        merge_strategy: Some("auto".to_string()),
        output_dir: out_dir.display().to_string(),
    };

    let cancel = AtomicBool::new(false);
    let result = process_video(
        "job-merge-mixed",
        &clip1,
        &opts,
        HardwareAccelMode::CpuOnly,
        &cancel,
        None,
        |_, _, _| {},
    )
    .expect("mixed resolution merge should succeed via re-encode");

    assert_ne!(result.encoder_used, "stream_copy");
    let probed = probe_media(&result.output_path).expect("probe merged output");
    assert_eq!(probed.width, Some(1280));
    assert_eq!(probed.height, Some(720));
    assert!(probed.has_audio);
    let dur = probed.duration_sec.unwrap_or(0.0);
    assert!((dur - 6.0).abs() < 0.8, "Expected ~6s duration, got {:.2}s", dur);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn video_merge_silent_and_audio_clips_preserves_av_sync() {
    if get_ffmpeg_binaries().is_none() {
        return;
    }
    let dir = unique_test_dir("mixed-audio");
    let clip_audio = dir.join("with_audio.mp4");
    let clip_silent = dir.join("silent.mp4");
    let out_dir = dir.join("out");
    fs::create_dir_all(&out_dir).unwrap();

    generate_test_video(&clip_audio, 640, 360, 30, 3, true);
    generate_test_video(&clip_silent, 640, 360, 30, 3, false);

    let (compat, _) = check_video_merge_compatibility(&[clip_audio.clone(), clip_silent.clone()])
        .expect("compatibility check");
    assert!(!compat.compatible);
    assert!(compat.has_any_audio);
    assert!(!compat.all_have_audio);

    let opts = VideoJobOptions {
        mode: "merge".to_string(),
        target_mb: None,
        codec: "h264_aac".to_string(),
        resolution: Some("original".to_string()),
        preset: Some("fast".to_string()),
        audio_bitrate_kbps: 128,
        trim_start_sec: None,
        trim_end_sec: None,
        merge_paths: Some(vec![
            clip_audio.display().to_string(),
            clip_silent.display().to_string(),
        ]),
        merge_strategy: Some("auto".to_string()),
        output_dir: out_dir.display().to_string(),
    };

    let cancel = AtomicBool::new(false);
    let result = process_video(
        "job-merge-silent",
        &clip_audio,
        &opts,
        HardwareAccelMode::CpuOnly,
        &cancel,
        None,
        |_, _, _| {},
    )
    .expect("mixed audio/silent merge should succeed");

    let probed = probe_media(&result.output_path).expect("probe merged output");
    assert!(probed.has_video);
    assert!(probed.has_audio, "Merged output must contain audio stream");
    let dur = probed.duration_sec.unwrap_or(0.0);
    assert!((dur - 6.0).abs() < 0.8, "Expected ~6s duration, got {:.2}s", dur);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn video_merge_corrupt_file_fails_cleanly() {
    if get_ffmpeg_binaries().is_none() {
        return;
    }
    let dir = unique_test_dir("corrupt");
    let good = dir.join("good.mp4");
    let corrupt = dir.join("corrupt.mp4");
    let out_dir = dir.join("out");
    fs::create_dir_all(&out_dir).unwrap();

    generate_test_video(&good, 640, 360, 30, 2, true);
    fs::write(&corrupt, b"not a valid mp4 container").unwrap();

    let opts = VideoJobOptions {
        mode: "merge".to_string(),
        target_mb: None,
        codec: "h264_aac".to_string(),
        resolution: Some("original".to_string()),
        preset: Some("fast".to_string()),
        audio_bitrate_kbps: 128,
        trim_start_sec: None,
        trim_end_sec: None,
        merge_paths: Some(vec![good.display().to_string(), corrupt.display().to_string()]),
        merge_strategy: Some("auto".to_string()),
        output_dir: out_dir.display().to_string(),
    };

    let cancel = AtomicBool::new(false);
    let res = process_video(
        "job-merge-corrupt",
        &good,
        &opts,
        HardwareAccelMode::CpuOnly,
        &cancel,
        None,
        |_, _, _| {},
    );
    assert!(res.is_err(), "Corrupt input must fail merge");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn video_merge_long_clips_and_mid_flight_cancellation() {
    if get_ffmpeg_binaries().is_none() {
        return;
    }
    let dir = unique_test_dir("long-cancel");
    let clip1 = dir.join("long1.mp4");
    let clip2 = dir.join("long2.mp4");
    let out_dir = dir.join("out");
    fs::create_dir_all(&out_dir).unwrap();

    // Two 12-second clips (24s total) to verify long merge & mid-flight cancel
    generate_test_video(&clip1, 640, 360, 30, 12, true);
    generate_test_video(&clip2, 640, 360, 30, 12, true);

    // 1) Long merge success (stream copy)
    let opts_ok = VideoJobOptions {
        mode: "merge".to_string(),
        target_mb: None,
        codec: "h264_aac".to_string(),
        resolution: Some("original".to_string()),
        preset: Some("fast".to_string()),
        audio_bitrate_kbps: 128,
        trim_start_sec: None,
        trim_end_sec: None,
        merge_paths: Some(vec![clip1.display().to_string(), clip2.display().to_string()]),
        merge_strategy: Some("auto".to_string()),
        output_dir: out_dir.display().to_string(),
    };
    let cancel_ok = AtomicBool::new(false);
    let merged = process_video(
        "job-merge-long",
        &clip1,
        &opts_ok,
        HardwareAccelMode::CpuOnly,
        &cancel_ok,
        None,
        |_, _, _| {},
    )
    .expect("long video merge should succeed");
    let probed = probe_media(&merged.output_path).expect("probe long merged output");
    let dur = probed.duration_sec.unwrap_or(0.0);
    assert!((dur - 24.0).abs() < 1.0, "Expected ~24s duration, got {:.2}s", dur);

    // 2) Cancellation during re-encode merge
    let cancel_dir = dir.join("out-cancel");
    fs::create_dir_all(&cancel_dir).unwrap();
    let opts_cancel = VideoJobOptions {
        mode: "merge".to_string(),
        target_mb: None,
        codec: "h264_aac".to_string(),
        resolution: Some("1080p".to_string()),
        preset: Some("high".to_string()),
        audio_bitrate_kbps: 128,
        trim_start_sec: None,
        trim_end_sec: None,
        merge_paths: Some(vec![clip1.display().to_string(), clip2.display().to_string()]),
        merge_strategy: Some("reencode".to_string()),
        output_dir: cancel_dir.display().to_string(),
    };

    let cancel_flag = Arc::new(AtomicBool::new(false));
    let registry = ActiveProcessRegistry::new();
    let flag_trigger = Arc::clone(&cancel_flag);
    let reg_trigger = registry.clone();

    let killer = thread::spawn(move || {
        thread::sleep(Duration::from_millis(450));
        flag_trigger.store(true, Ordering::SeqCst);
        reg_trigger.terminate_job("job-merge-cancel");
    });

    let cancel_res = process_video(
        "job-merge-cancel",
        &clip1,
        &opts_cancel,
        HardwareAccelMode::CpuOnly,
        &cancel_flag,
        Some(&registry),
        |_, _, _| {},
    );
    let _ = killer.join();

    assert!(
        matches!(cancel_res, Err(VideoEngineError::Cancelled)),
        "Expected Cancelled error, got: {:?}",
        cancel_res
    );

    // Verify no leftover temp files
    let leftovers: Vec<_> = fs::read_dir(&cancel_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().starts_with(".jettkit-tmp-"))
        .collect();
    assert!(leftovers.is_empty(), "Temp files leaked after cancel: {:?}", leftovers);

    let _ = fs::remove_dir_all(&dir);
}
