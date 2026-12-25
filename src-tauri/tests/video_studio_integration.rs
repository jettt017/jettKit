use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use jettkit_lib::engines::ffmpeg::{
    get_ffmpeg_binaries, probe_media, ActiveProcessRegistry, HardwareAccelMode,
};
use jettkit_lib::engines::video::{process_video, VideoEngineError, VideoJobOptions};

fn generate_sample_video(out_path: &PathBuf, duration_sec: u32) -> bool {
    let Some(bins) = get_ffmpeg_binaries() else {
        return false;
    };
    let status = Command::new(&bins.ffmpeg_path)
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            &format!("testsrc2=size=640x360:rate=24:duration={}", duration_sec),
            "-f",
            "lavfi",
            "-i",
            &format!("sine=frequency=440:duration={}", duration_sec),
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-crf",
            "20",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "128k",
        ])
        .arg(out_path)
        .status();

    matches!(status, Ok(s) if s.success()) && out_path.exists()
}

#[test]
fn video_compress_target_size_accuracy() {
    if get_ffmpeg_binaries().is_none() {
        eprintln!("Skipping video_compress_target_size_accuracy: ffmpeg not in PATH");
        return;
    }

    let tmp_dir = std::env::temp_dir().join(format!("jettkit-vid-comp-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let input_path = tmp_dir.join("sample.mp4");
    assert!(
        generate_sample_video(&input_path, 4),
        "Failed to generate synthetic sample video"
    );

    let cancel_flag = AtomicBool::new(false);
    let registry = ActiveProcessRegistry::new();
    let mut progress_seen = false;

    let target_mb = 0.5_f64;
    let opts = VideoJobOptions {
        mode: "compress".to_string(),
        target_mb: Some(target_mb),
        codec: "h264_aac".to_string(),
        resolution: Some("original".to_string()),
        preset: Some("fast".to_string()),
        audio_bitrate_kbps: 96,
        trim_start_sec: None,
        trim_end_sec: None,
        merge_paths: None,
        merge_strategy: None,
        output_dir: tmp_dir.display().to_string(),
    };

    let out = process_video(
        "test-compress-1",
        &input_path,
        &opts,
        HardwareAccelMode::Auto,
        &cancel_flag,
        Some(&registry),
        |_stage, pct, _eta| {
            if pct.is_some() {
                progress_seen = true;
            }
        },
    )
    .expect("video compress should succeed");

    assert!(out.output_path.exists());
    assert!(out.output_bytes > 0);
    assert!(progress_seen);

    let probed = probe_media(&out.output_path).expect("output should probe cleanly");
    assert!(probed.has_video);
    assert!(probed.has_audio);

    // Target size accuracy: 0.5 MB = 500,000 bytes; allow reasonable VBR tolerance (<= 750 KB)
    assert!(
        out.output_bytes <= 750_000,
        "Compressed output {} bytes exceeded reasonable tolerance for 0.5 MB target",
        out.output_bytes
    );

    // No temp files left behind
    let leftovers: Vec<_> = std::fs::read_dir(&tmp_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().starts_with(".jettkit-tmp-"))
        .collect();
    assert!(leftovers.is_empty(), "Leftover temp files found: {:?}", leftovers);

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn video_convert_trim_and_extract_audio() {
    if get_ffmpeg_binaries().is_none() {
        eprintln!("Skipping video_convert_trim_and_extract_audio: ffmpeg not in PATH");
        return;
    }

    let tmp_dir = std::env::temp_dir().join(format!("jettkit-vid-ops-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let input_path = tmp_dir.join("clip.mp4");
    assert!(generate_sample_video(&input_path, 4));

    let cancel_flag = AtomicBool::new(false);
    let registry = ActiveProcessRegistry::new();

    // 1. Trim 0.5s .. 2.5s -> ~2.0s output
    let trim_opts = VideoJobOptions {
        mode: "trim".to_string(),
        target_mb: None,
        codec: "h264_aac".to_string(),
        resolution: Some("original".to_string()),
        preset: Some("fast".to_string()),
        audio_bitrate_kbps: 128,
        trim_start_sec: Some(0.5),
        trim_end_sec: Some(2.5),
        merge_paths: None,
        merge_strategy: None,
        output_dir: tmp_dir.display().to_string(),
    };
    let trimmed = process_video(
        "test-trim-1",
        &input_path,
        &trim_opts,
        HardwareAccelMode::CpuOnly,
        &cancel_flag,
        Some(&registry),
        |_, _, _| {},
    )
    .expect("video trim should succeed");

    assert!(trimmed.output_path.exists());
    let trim_dur = trimmed.duration_sec.unwrap_or(0.0);
    assert!(
        (1.5..=2.6).contains(&trim_dur),
        "Trimmed duration {:.2}s out of expected ~2.0s range",
        trim_dur
    );

    // 2. Extract audio -> M4A with audio stream and no video stream
    let audio_opts = VideoJobOptions {
        mode: "extract_audio".to_string(),
        target_mb: None,
        codec: "h264_aac".to_string(),
        resolution: None,
        preset: None,
        audio_bitrate_kbps: 128,
        trim_start_sec: None,
        trim_end_sec: None,
        merge_paths: None,
        merge_strategy: None,
        output_dir: tmp_dir.display().to_string(),
    };
    let extracted = process_video(
        "test-audio-1",
        &input_path,
        &audio_opts,
        HardwareAccelMode::CpuOnly,
        &cancel_flag,
        Some(&registry),
        |_, _, _| {},
    )
    .expect("extract audio should succeed");

    assert!(extracted.output_path.exists());
    assert!(extracted.output_name.ends_with(".m4a"));
    let probed_audio = probe_media(&extracted.output_path).unwrap();
    assert!(probed_audio.has_audio);
    assert!(!probed_audio.has_video);

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn video_cancel_leaves_no_temp_files() {
    if get_ffmpeg_binaries().is_none() {
        eprintln!("Skipping video_cancel_leaves_no_temp_files: ffmpeg not in PATH");
        return;
    }

    let tmp_dir = std::env::temp_dir().join(format!("jettkit-vid-cancel-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let input_path = tmp_dir.join("long.mp4");
    assert!(generate_sample_video(&input_path, 6));

    let cancel_flag = Arc::new(AtomicBool::new(false));
    let registry = ActiveProcessRegistry::new();
    let flag_trigger = Arc::clone(&cancel_flag);
    let reg_trigger = registry.clone();

    let job_id = "test-cancel-video-1";
    let handle = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(120));
        flag_trigger.store(true, Ordering::SeqCst);
        reg_trigger.terminate_job(job_id);
    });

    let opts = VideoJobOptions {
        mode: "convert".to_string(),
        target_mb: None,
        codec: "h264_aac".to_string(),
        resolution: Some("original".to_string()),
        preset: Some("high".to_string()),
        audio_bitrate_kbps: 128,
        trim_start_sec: None,
        trim_end_sec: None,
        merge_paths: None,
        merge_strategy: None,
        output_dir: tmp_dir.display().to_string(),
    };

    let started = Instant::now();
    let res = process_video(
        job_id,
        &input_path,
        &opts,
        HardwareAccelMode::CpuOnly,
        &cancel_flag,
        Some(&registry),
        |_, _, _| {},
    );
    let _ = handle.join();

    // Either cancelled cleanly or finished very fast; in both cases, zero leftover temp files!
    match res {
        Err(VideoEngineError::Cancelled) => {
            assert!(started.elapsed() < Duration::from_secs(10));
        }
        Ok(_) => {}
        Err(other) => panic!("Unexpected error on cancel test: {}", other),
    }

    let leftovers: Vec<_> = std::fs::read_dir(&tmp_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().starts_with(".jettkit-tmp-"))
        .collect();
    assert!(leftovers.is_empty(), "Leftover temp files found: {:?}", leftovers);

    let _ = std::fs::remove_dir_all(&tmp_dir);
}
