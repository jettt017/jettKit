use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use image::{ImageBuffer, Rgba};
use jettkit_lib::engines::audio::{process_audio, AudioJobOptions};
use jettkit_lib::engines::ffmpeg::{
    get_ffmpeg_binaries, probe_media, ActiveProcessRegistry, HardwareAccelMode,
};
use jettkit_lib::engines::image::{convert_image, ImageConvertOptions};
use jettkit_lib::engines::video::{process_video, VideoJobOptions};

fn generate_video(out_path: &PathBuf, size: &str, duration_sec: u32, with_audio: bool) -> bool {
    let Some(bins) = get_ffmpeg_binaries() else {
        return false;
    };
    let mut cmd = Command::new(&bins.ffmpeg_path);
    cmd.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-y",
        "-f",
        "lavfi",
        "-i",
        &format!("testsrc2=size={}:rate=30:duration={}", size, duration_sec),
    ]);
    if with_audio {
        cmd.args([
            "-f",
            "lavfi",
            "-i",
            &format!("sine=frequency=440:sample_rate=44100:duration={}", duration_sec),
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-crf",
            "18",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "128k",
        ]);
    } else {
        cmd.args([
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-crf",
            "18",
            "-pix_fmt",
            "yuv420p",
            "-an",
        ]);
    }
    cmd.arg(out_path);
    matches!(cmd.status(), Ok(s) if s.success()) && out_path.exists()
}

fn generate_wav(out_path: &PathBuf, duration_sec: u32, freq: u32) -> bool {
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
            &format!("sine=frequency={}:sample_rate=44100:duration={}", freq, duration_sec),
            "-ac",
            "2",
            "-c:a",
            "pcm_s16le",
        ])
        .arg(out_path)
        .status();
    matches!(status, Ok(s) if s.success()) && out_path.exists()
}

#[test]
#[ignore]
fn benchmark_phase3_media_engines() {
    let tmp_dir = std::env::temp_dir().join(format!("jettkit-bench-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let cancel = AtomicBool::new(false);
    let registry = ActiveProcessRegistry::new();

    println!("=== IMAGE BENCHMARK (1920x1080 RGBA PNG) ===");
    let png_path = tmp_dir.join("sample_1080p.png");
    let img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::from_fn(1920, 1080, |x, y| {
        let r = ((x * 255) / 1920) as u8;
        let g = ((y * 255) / 1080) as u8;
        let b = (((x + y) * 127) / 3000) as u8;
        let a = if x < 400 && y < 400 { 128 } else { 255 };
        Rgba([r, g, b, a])
    });
    img.save(&png_path).unwrap();
    let png_bytes = std::fs::metadata(&png_path).unwrap().len();
    println!("IMAGE_SRC|bytes={}", png_bytes);

    for (fmt, resize, w, h, bg) in [
        ("webp", false, None, None, None),
        ("jpeg", false, None, None, Some("#FFFFFF".to_string())),
        ("png", true, Some(1280), Some(720), None),
    ] {
        let out_dir = tmp_dir.join(format!("img_{}", fmt));
        let opts = ImageConvertOptions {
            target_format: fmt.to_string(),
            quality: 82,
            resize_enabled: resize,
            width: w,
            height: h,
            lock_aspect_ratio: true,
            jpeg_background: bg,
            output_dir: out_dir.display().to_string(),
        };
        let t0 = Instant::now();
        let res = convert_image(&format!("bench-img-{}", fmt), &png_path, &opts, &cancel, |_, _| {})
            .expect("image convert failed");
        let ms = t0.elapsed().as_millis();
        println!(
            "IMAGE|fmt={}|ms={}|out_bytes={}|dims={}x{}",
            fmt, ms, res.output_bytes, res.width, res.height
        );
    }

    if get_ffmpeg_binaries().is_none() {
        println!("FFMPEG_UNAVAILABLE");
        let _ = std::fs::remove_dir_all(&tmp_dir);
        return;
    }

    println!("=== VIDEO BENCHMARK (1280x720 30fps 10s) ===");
    let vid_path = tmp_dir.join("sample_720p_10s.mp4");
    assert!(generate_video(&vid_path, "1280x720", 10, true));
    let vid_bytes = std::fs::metadata(&vid_path).unwrap().len();
    println!("VIDEO_SRC|bytes={}", vid_bytes);

    for target_mb in [2.0_f64, 1.0_f64] {
        let out_dir = tmp_dir.join(format!("vid_comp_{}", target_mb));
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
            output_dir: out_dir.display().to_string(),
        };
        let t0 = Instant::now();
        let res = process_video(
            "bench-vid-comp",
            &vid_path,
            &opts,
            HardwareAccelMode::Auto,
            &cancel,
            Some(&registry),
            |_, _, _| {},
        )
        .expect("video compress failed");
        let ms = t0.elapsed().as_millis();
        let probed = probe_media(&res.output_path).unwrap();
        let actual_mb = res.output_bytes as f64 / (1024.0 * 1024.0);
        let dev_pct = ((actual_mb - target_mb) / target_mb) * 100.0;
        println!(
            "VIDEO_COMPRESS|target_mb={:.2}|actual_mb={:.3}|dev_pct={:+.2}%|ms={}|encoder={}|dur={:.2}s|has_audio={}",
            target_mb,
            actual_mb,
            dev_pct,
            ms,
            res.encoder_used,
            probed.duration_sec.unwrap_or(0.0),
            probed.has_audio
        );
    }

    // Silent video compress
    let silent_vid = tmp_dir.join("sample_silent_10s.mp4");
    assert!(generate_video(&silent_vid, "1280x720", 10, false));
    {
        let out_dir = tmp_dir.join("vid_silent_comp");
        let opts = VideoJobOptions {
            mode: "compress".to_string(),
            target_mb: Some(1.0),
            codec: "h264_aac".to_string(),
            resolution: Some("original".to_string()),
            preset: Some("fast".to_string()),
            audio_bitrate_kbps: 96,
            trim_start_sec: None,
            trim_end_sec: None,
            merge_paths: None,
            merge_strategy: None,
            output_dir: out_dir.display().to_string(),
        };
        let t0 = Instant::now();
        let res = process_video(
            "bench-vid-silent",
            &silent_vid,
            &opts,
            HardwareAccelMode::Auto,
            &cancel,
            Some(&registry),
            |_, _, _| {},
        )
        .expect("silent video compress failed");
        let ms = t0.elapsed().as_millis();
        let actual_mb = res.output_bytes as f64 / (1024.0 * 1024.0);
        let dev_pct = ((actual_mb - 1.0) / 1.0) * 100.0;
        println!(
            "VIDEO_SILENT_COMPRESS|target_mb=1.00|actual_mb={:.3}|dev_pct={:+.2}%|ms={}|encoder={}",
            actual_mb, dev_pct, ms, res.encoder_used
        );
    }

    // Video trim 2s..6s
    {
        let out_dir = tmp_dir.join("vid_trim");
        let opts = VideoJobOptions {
            mode: "trim".to_string(),
            target_mb: None,
            codec: "h264_aac".to_string(),
            resolution: Some("original".to_string()),
            preset: Some("fast".to_string()),
            audio_bitrate_kbps: 128,
            trim_start_sec: Some(2.0),
            trim_end_sec: Some(6.0),
            merge_paths: None,
            merge_strategy: None,
            output_dir: out_dir.display().to_string(),
        };
        let t0 = Instant::now();
        let res = process_video(
            "bench-vid-trim",
            &vid_path,
            &opts,
            HardwareAccelMode::Auto,
            &cancel,
            Some(&registry),
            |_, _, _| {},
        )
        .expect("video trim failed");
        let ms = t0.elapsed().as_millis();
        let probed = probe_media(&res.output_path).unwrap();
        println!(
            "VIDEO_TRIM|ms={}|out_bytes={}|dur={:.2}s",
            ms,
            res.output_bytes,
            probed.duration_sec.unwrap_or(0.0)
        );
    }

    // Video extract audio
    {
        let out_dir = tmp_dir.join("vid_extract");
        let opts = VideoJobOptions {
            mode: "extract_audio".to_string(),
            target_mb: None,
            codec: "h264_aac".to_string(),
            resolution: None,
            preset: None,
            audio_bitrate_kbps: 192,
            trim_start_sec: None,
            trim_end_sec: None,
            merge_paths: None,
            merge_strategy: None,
            output_dir: out_dir.display().to_string(),
        };
        let t0 = Instant::now();
        let res = process_video(
            "bench-vid-extract",
            &vid_path,
            &opts,
            HardwareAccelMode::Auto,
            &cancel,
            Some(&registry),
            |_, _, _| {},
        )
        .expect("video extract audio failed");
        let ms = t0.elapsed().as_millis();
        println!("VIDEO_EXTRACT_AUDIO|ms={}|out_bytes={}", ms, res.output_bytes);
    }

    println!("=== AUDIO BENCHMARK (15s 44.1kHz Stereo WAV) ===");
    let wav1 = tmp_dir.join("sample_15s.wav");
    let wav2 = tmp_dir.join("sample_5s.wav");
    assert!(generate_wav(&wav1, 15, 440));
    assert!(generate_wav(&wav2, 5, 660));
    let wav_bytes = std::fs::metadata(&wav1).unwrap().len();
    println!("AUDIO_SRC|bytes={}", wav_bytes);

    for fmt in ["mp3", "flac", "m4a", "ogg"] {
        let out_dir = tmp_dir.join(format!("aud_{}", fmt));
        let opts = AudioJobOptions {
            mode: "convert".to_string(),
            format: fmt.to_string(),
            bitrate_kbps: Some(192),
            sample_rate_hz: None,
            channels: None,
            normalize: Some(false),
            start_sec: None,
            end_sec: None,
            merge_paths: None,
            output_dir: out_dir.display().to_string(),
        };
        let t0 = Instant::now();
        let res = process_audio(
            "bench-aud-conv",
            &wav1,
            &opts,
            &cancel,
            Some(&registry),
            |_, _, _| {},
        )
        .expect("audio convert failed");
        let ms = t0.elapsed().as_millis();
        println!("AUDIO_CONVERT|fmt={}|ms={}|out_bytes={}", fmt, ms, res.output_bytes);
    }

    // Audio trim 3s..10s
    {
        let out_dir = tmp_dir.join("aud_trim");
        let opts = AudioJobOptions {
            mode: "trim".to_string(),
            format: "mp3".to_string(),
            bitrate_kbps: Some(128),
            sample_rate_hz: None,
            channels: None,
            normalize: Some(false),
            start_sec: Some(3.0),
            end_sec: Some(10.0),
            merge_paths: None,
            output_dir: out_dir.display().to_string(),
        };
        let t0 = Instant::now();
        let res = process_audio(
            "bench-aud-trim",
            &wav1,
            &opts,
            &cancel,
            Some(&registry),
            |_, _, _| {},
        )
        .expect("audio trim failed");
        let ms = t0.elapsed().as_millis();
        let probed = probe_media(&res.output_path).unwrap();
        println!(
            "AUDIO_TRIM|ms={}|out_bytes={}|dur={:.2}s",
            ms,
            res.output_bytes,
            probed.duration_sec.unwrap_or(0.0)
        );
    }

    // Audio merge (15s + 5s = 20s)
    {
        let out_dir = tmp_dir.join("aud_merge");
        let opts = AudioJobOptions {
            mode: "merge".to_string(),
            format: "mp3".to_string(),
            bitrate_kbps: Some(192),
            sample_rate_hz: None,
            channels: None,
            normalize: Some(false),
            start_sec: None,
            end_sec: None,
            merge_paths: Some(vec![wav1.display().to_string(), wav2.display().to_string()]),
            output_dir: out_dir.display().to_string(),
        };
        let t0 = Instant::now();
        let res = process_audio(
            "bench-aud-merge",
            &wav1,
            &opts,
            &cancel,
            Some(&registry),
            |_, _, _| {},
        )
        .expect("audio merge failed");
        let ms = t0.elapsed().as_millis();
        let probed = probe_media(&res.output_path).unwrap();
        println!(
            "AUDIO_MERGE|ms={}|out_bytes={}|dur={:.2}s",
            ms,
            res.output_bytes,
            probed.duration_sec.unwrap_or(0.0)
        );
    }

    let _ = std::fs::remove_dir_all(&tmp_dir);
}
