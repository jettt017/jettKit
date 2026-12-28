use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use jettkit_lib::engines::downloader::{
    build_download_args, build_format_selector, download_media_with_binaries,
    parse_yt_dlp_progress_line, sanitize_custom_filename, validate_and_sanitize_url,
    AudioOutputFormat, DownloadMediaMode, DownloadMediaOptions, DownloadProgressUpdate,
    DownloadStage, DownloaderError, QualityPresetId, YtDlpBinary,
};
use jettkit_lib::engines::ffmpeg::{get_ffmpeg_binaries, ActiveProcessRegistry};

fn create_test_dir(prefix: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "jettkit-{}-{}",
        prefix,
        uuid::Uuid::new_v4()
    ));
    fs::create_dir_all(&dir).expect("create test dir");
    dir
}

#[test]
fn custom_filename_sanitization_and_windows_reserved_names() {
    assert_eq!(sanitize_custom_filename("  My:Cool*Video?.mp4  "), "My Cool Video .mp4");
    assert_eq!(sanitize_custom_filename("../../etc/passwd"), "passwd");
    assert_eq!(sanitize_custom_filename("C:\\Windows\\System32\\evil"), "evil");
    assert_eq!(sanitize_custom_filename("CON"), "CON_file");
    assert_eq!(sanitize_custom_filename("nul"), "nul_file");
    assert_eq!(sanitize_custom_filename("   ...   "), "download");

    let long_name = "a".repeat(200);
    assert_eq!(sanitize_custom_filename(&long_name).len(), 120);
}

#[test]
fn build_download_args_video_mp4_h264_aac_and_audio_formats() {
    let validated = validate_and_sanitize_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ")
        .expect("valid youtube url");
    let temp_dir = create_test_dir("m52-args");
    let ffmpeg_bins = get_ffmpeg_binaries().expect("FFmpeg must be installed for Phase 3/5");

    // 1. Video default: MP4 H.264 + AAC + --ffmpeg-location + --merge-output-format mp4
    let video_opts = DownloadMediaOptions {
        title: None,
        url: validated.raw_url.clone(),
        output_dir: temp_dir.clone(),
        mode: DownloadMediaMode::Video,
        quality: QualityPresetId::P1080,
        audio_format: AudioOutputFormat::Mp3,
        custom_filename: Some("Demo Clip".to_string()),
            estimated_bytes: None,
    };
    let args = build_download_args(&validated, &video_opts, &temp_dir, Some(ffmpeg_bins))
        .expect("build video args");
    assert!(args.contains(&"--ignore-config".to_string()));
    assert!(args.contains(&"--no-cookies-from-browser".to_string()));
    assert!(args.contains(&"--ffmpeg-location".to_string()));
    assert!(args.contains(&"--merge-output-format".to_string()));
    assert!(args.contains(&"mp4".to_string()));
    let selector = build_format_selector(DownloadMediaMode::Video, QualityPresetId::P1080, true);
    assert!(selector.contains("height<=1080"));
    assert!(selector.contains("avc1"));
    assert!(selector.contains("mp4a"));

    // 2. Audio Only: MP3 (default), M4A, Opus
    for (fmt, expected_ext) in [
        (AudioOutputFormat::Mp3, "mp3"),
        (AudioOutputFormat::M4a, "m4a"),
        (AudioOutputFormat::Opus, "opus"),
    ] {
        let audio_opts = DownloadMediaOptions {
        title: None,
            url: validated.raw_url.clone(),
            output_dir: temp_dir.clone(),
            mode: DownloadMediaMode::AudioOnly,
            quality: QualityPresetId::AudioOnly,
            audio_format: fmt,
            custom_filename: None,
            estimated_bytes: None,
        };
        let audio_args = build_download_args(&validated, &audio_opts, &temp_dir, Some(ffmpeg_bins))
            .expect("build audio args");
        assert!(audio_args.contains(&"-x".to_string()));
        assert!(audio_args.contains(&"--audio-format".to_string()));
        assert!(audio_args.contains(&expected_ext.to_string()));
    }

    // 3. Audio Only without FFmpeg fails cleanly with EngineUnavailable
    let audio_opts = DownloadMediaOptions {
        title: None,
        url: validated.raw_url.clone(),
        output_dir: temp_dir.clone(),
        mode: DownloadMediaMode::AudioOnly,
        quality: QualityPresetId::AudioOnly,
        audio_format: AudioOutputFormat::Mp3,
        custom_filename: None,
            estimated_bytes: None,
    };
    let err = build_download_args(&validated, &audio_opts, &temp_dir, None)
        .expect_err("audio extraction requires ffmpeg");
    assert_eq!(err.code(), "engine_unavailable");

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn parse_realtime_progress_speed_eta_and_merge_stages() {
    let dl = parse_yt_dlp_progress_line(
        "JETTKIT_DL|downloading| 50.0%|5242880|10485760|NA|2621440.5|2",
    )
    .expect("parse downloading line");
    assert_eq!(dl.stage, DownloadStage::Downloading);
    assert_eq!(dl.progress, Some(46)); // 50% * 0.92 = 46%
    assert_eq!(dl.downloaded_bytes, Some(5_242_880));
    assert_eq!(dl.total_bytes, Some(10_485_760));
    assert_eq!(dl.speed_bytes_per_sec, Some(2_621_440.5));
    assert_eq!(dl.eta_sec, Some(2));

    let finished = parse_yt_dlp_progress_line(
        "JETTKIT_DL|finished|100.0%|10485760|10485760|NA|NA|0",
    )
    .expect("parse finished line");
    assert_eq!(finished.stage, DownloadStage::Downloading);
    assert_eq!(finished.progress, Some(95));
    assert_eq!(finished.eta_sec, Some(0));

    let merge = parse_yt_dlp_progress_line("JETTKIT_PP|started|Merger")
        .expect("parse postprocess merge line");
    assert_eq!(merge.stage, DownloadStage::Merging);
    assert_eq!(merge.progress, Some(96));

    let fallback_merge = parse_yt_dlp_progress_line("[Merger] Merging formats into \"out.mp4\"")
        .expect("parse standard merger line");
    assert_eq!(fallback_merge.stage, DownloadStage::Merging);
}

#[cfg(target_os = "windows")]
#[test]
fn download_media_end_to_end_with_ffprobe_validation_and_collision_safety() {
    let ffmpeg_bins = get_ffmpeg_binaries().expect("FFmpeg must be available");
    let work_dir = create_test_dir("m52-e2e");
    let out_dir = work_dir.join("out");
    fs::create_dir_all(&out_dir).expect("create out dir");

    // Pre-create an existing file to verify collision-safe atomic output (never overwrite user file)
    let existing_file = out_dir.join("My Video.mp4");
    fs::write(&existing_file, b"original-user-file").expect("write existing file");

    // Create a mock yt-dlp.cmd that prints progress lines and uses real FFmpeg to produce a valid MP4
    let mock_script = work_dir.join("mock_yt_dlp.cmd");
    let ffmpeg_exe = ffmpeg_bins.ffmpeg_path.display().to_string();
    let expected_temp_file = out_dir
        .join(".jettkit-dl-tmp-job-m52-e2e")
        .join("media.mp4")
        .display()
        .to_string();
    let script_body = format!(
        "@echo off\r\n\
         echo JETTKIT_DL^|downloading^| 40.0%%^|4000^|10000^|NA^|2000^|3\r\n\
         echo JETTKIT_DL^|finished^|100.0%%^|10000^|10000^|NA^|2000^|0\r\n\
         echo JETTKIT_PP^|started^|Merger\r\n\
         \"{ffmpeg}\" -y -f lavfi -i color=c=blue:s=320x240:d=1 -f lavfi -i anullsrc=r=44100:cl=stereo -t 1 -c:v libx264 -pix_fmt yuv420p -c:a aac \"{out_file}\" >nul 2>&1\r\n\
         echo JETTKIT_PP^|finished^|Merger\r\n\
         exit /b %ERRORLEVEL%\r\n",
        ffmpeg = ffmpeg_exe,
        out_file = expected_temp_file
    );
    fs::write(&mock_script, script_body).expect("write mock script");

    let mock_bin = YtDlpBinary {
        path: mock_script,
        version: Some("mock-2026".to_string()),
        source: "test".to_string(),
    };

    let options = DownloadMediaOptions {
        title: None,
        url: "https://www.youtube.com/watch?v=test123&token=SECRET_TOKEN&sig=SECRET_SIG".to_string(),
        output_dir: out_dir.clone(),
        mode: DownloadMediaMode::Video,
        quality: QualityPresetId::BestAvailable,
        audio_format: AudioOutputFormat::Mp3,
        custom_filename: Some("My Video".to_string()),
            estimated_bytes: None,
    };

    let cancel_flag = AtomicBool::new(false);
    let registry = ActiveProcessRegistry::new();
    let mut updates: Vec<DownloadProgressUpdate> = Vec::new();

    let result = download_media_with_binaries(
        "job-m52-e2e",
        &options,
        Some(&mock_bin),
        Some(ffmpeg_bins),
        &cancel_flag,
        Some(&registry),
        |u| updates.push(u),
    )
    .expect("download_media should succeed");

    // Collision-safe output: original untouched, new file is "My Video (1).mp4"
    assert_eq!(fs::read(&existing_file).unwrap(), b"original-user-file");
    assert_eq!(result.file_name, "My Video (1).mp4");
    assert!(result.output_path.exists());
    assert!(result.size_bytes > 0);
    assert_eq!(result.width, Some(320));
    assert_eq!(result.height, Some(240));
    assert!(result.video_codec.is_some());
    assert!(result.audio_codec.is_some());

    // Sensitive query params stripped from result.sanitized_url
    assert!(!result.sanitized_url.contains("SECRET_TOKEN"));
    assert!(!result.sanitized_url.contains("SECRET_SIG"));
    assert!(result.sanitized_url.contains("v=test123"));

    // Progress stages observed
    assert!(updates.iter().any(|u| u.stage == DownloadStage::Preparing));
    assert!(updates.iter().any(|u| u.stage == DownloadStage::Validating));
    assert!(updates.iter().any(|u| u.stage == DownloadStage::Completed));

    // Zero leftover temp directories
    let has_temp = fs::read_dir(&out_dir)
        .unwrap()
        .flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with(".jettkit-dl-tmp-"));
    assert!(!has_temp, "temp download directory must be cleaned up");

    let _ = fs::remove_dir_all(&work_dir);
}

#[cfg(target_os = "windows")]
#[test]
fn download_media_rejects_corrupt_output_via_ffprobe_and_cleans_temp() {
    let ffmpeg_bins = get_ffmpeg_binaries().expect("FFmpeg must be available");
    let work_dir = create_test_dir("m52-corrupt");
    let out_dir = work_dir.join("out");
    fs::create_dir_all(&out_dir).expect("create out dir");

    let mock_script = work_dir.join("mock_corrupt.cmd");
    let expected_temp_file = out_dir
        .join(".jettkit-dl-tmp-job-m52-corrupt")
        .join("media.mp4")
        .display()
        .to_string();
    let script_body = format!(
        "@echo off\r\n\
         echo not-a-real-mp4-file > \"{out_file}\"\r\n\
         exit /b 0\r\n",
        out_file = expected_temp_file
    );
    fs::write(&mock_script, script_body).expect("write mock corrupt script");

    let mock_bin = YtDlpBinary {
        path: mock_script,
        version: Some("mock-2026".to_string()),
        source: "test".to_string(),
    };

    let options = DownloadMediaOptions {
        title: None,
        url: "https://www.youtube.com/watch?v=corrupt123".to_string(),
        output_dir: out_dir.clone(),
        mode: DownloadMediaMode::Video,
        quality: QualityPresetId::BestAvailable,
        audio_format: AudioOutputFormat::Mp3,
        custom_filename: Some("Corrupt".to_string()),
            estimated_bytes: None,
    };

    let cancel_flag = AtomicBool::new(false);
    let err = download_media_with_binaries(
        "job-m52-corrupt",
        &options,
        Some(&mock_bin),
        Some(ffmpeg_bins),
        &cancel_flag,
        None,
        |_| {},
    )
    .expect_err("corrupt file must fail FFprobe validation");

    assert_eq!(err.code(), "validation_failed");
    assert_eq!(fs::read_dir(&out_dir).unwrap().count(), 0, "no output or temp files should remain");

    let _ = fs::remove_dir_all(&work_dir);
}

#[cfg(target_os = "windows")]
#[test]
fn download_media_clean_cancellation_terminates_process_tree_and_cleans_temp() {
    let ffmpeg_bins = get_ffmpeg_binaries().expect("FFmpeg must be available");
    let work_dir = create_test_dir("m52-cancel");
    let out_dir = work_dir.join("out");
    fs::create_dir_all(&out_dir).expect("create out dir");

    // Mock yt-dlp writes a .part file and sleeps 20s to simulate an active download/merge
    let mock_script = work_dir.join("mock_slow.cmd");
    let expected_part_file = out_dir
        .join(".jettkit-dl-tmp-job-m52-cancel")
        .join("media.mp4.part")
        .display()
        .to_string();
    let script_body = format!(
        "@echo off\r\n\
         echo partial-data > \"{part_file}\"\r\n\
         echo JETTKIT_DL^|downloading^| 10.0%%^|1000^|10000^|NA^|500^|18\r\n\
         ping -n 20 127.0.0.1 >nul\r\n\
         exit /b 0\r\n",
        part_file = expected_part_file
    );
    fs::write(&mock_script, script_body).expect("write mock slow script");

    let mock_bin = YtDlpBinary {
        path: mock_script,
        version: Some("mock-2026".to_string()),
        source: "test".to_string(),
    };

    let options = DownloadMediaOptions {
        title: None,
        url: "https://www.youtube.com/watch?v=slow123".to_string(),
        output_dir: out_dir.clone(),
        mode: DownloadMediaMode::Video,
        quality: QualityPresetId::BestAvailable,
        audio_format: AudioOutputFormat::Mp3,
        custom_filename: Some("SlowClip".to_string()),
            estimated_bytes: None,
    };

    let cancel_flag = Arc::new(AtomicBool::new(false));
    let registry = ActiveProcessRegistry::new();
    let cancel_clone = Arc::clone(&cancel_flag);
    let reg_clone = registry.clone();

    let cancel_thread = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        cancel_clone.store(true, Ordering::Relaxed);
        reg_clone.terminate_job("job-m52-cancel");
    });

    let started = Instant::now();
    let err = download_media_with_binaries(
        "job-m52-cancel",
        &options,
        Some(&mock_bin),
        Some(ffmpeg_bins),
        &cancel_flag,
        Some(&registry),
        |_| {},
    )
    .expect_err("job must be cancelled");

    cancel_thread.join().expect("join cancel thread");

    assert!(matches!(err, DownloaderError::Cancelled));
    assert_eq!(err.code(), "cancelled");
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "cancellation should terminate promptly without waiting for 20s sleep"
    );
    assert!(
        !registry.terminate_job("job-m52-cancel"),
        "process must be unregistered from ActiveProcessRegistry after cancel"
    );
    assert_eq!(
        fs::read_dir(&out_dir).unwrap().count(),
        0,
        "all .jettkit-dl-tmp-* and .part files must be cleaned up on cancel"
    );

    let _ = fs::remove_dir_all(&work_dir);
}

#[cfg(target_os = "windows")]
#[test]
fn download_media_maps_access_restricted_network_errors_and_missing_engine() {
    let work_dir = create_test_dir("m52-errors");
    let out_dir = work_dir.join("out");
    fs::create_dir_all(&out_dir).expect("create out dir");

    let base_opts = DownloadMediaOptions {
        title: None,
        url: "https://www.youtube.com/watch?v=err123".to_string(),
        output_dir: out_dir.clone(),
        mode: DownloadMediaMode::Video,
        quality: QualityPresetId::BestAvailable,
        audio_format: AudioOutputFormat::Mp3,
        custom_filename: None,
            estimated_bytes: None,
    };
    let cancel_flag = AtomicBool::new(false);

    // 1. Missing yt-dlp engine
    let err_missing = download_media_with_binaries(
        "job-missing",
        &base_opts,
        None,
        None,
        &cancel_flag,
        None,
        |_| {},
    )
    .expect_err("missing yt-dlp");
    assert_eq!(err_missing.code(), "engine_unavailable");

    // 2. Access restricted (private/login-required)
    let private_script = work_dir.join("mock_private.cmd");
    fs::write(
        &private_script,
        "@echo off\r\necho ERROR: Private video. Sign in to confirm your age 1>&2\r\nexit /b 1\r\n",
    )
    .unwrap();
    let private_bin = YtDlpBinary {
        path: private_script,
        version: Some("mock".to_string()),
        source: "test".to_string(),
    };
    let err_private = download_media_with_binaries(
        "job-private",
        &base_opts,
        Some(&private_bin),
        None,
        &cancel_flag,
        None,
        |_| {},
    )
    .expect_err("private video");
    assert_eq!(err_private.code(), "private_content");

    // 3. Network error
    let net_script = work_dir.join("mock_net.cmd");
    fs::write(
        &net_script,
        "@echo off\r\necho ERROR: Unable to resolve host: temporary failure in name resolution 1>&2\r\nexit /b 1\r\n",
    )
    .unwrap();
    let net_bin = YtDlpBinary {
        path: net_script,
        version: Some("mock".to_string()),
        source: "test".to_string(),
    };
    let err_net = download_media_with_binaries(
        "job-net",
        &base_opts,
        Some(&net_bin),
        None,
        &cancel_flag,
        None,
        |_| {},
    )
    .expect_err("network error");
    assert_eq!(err_net.code(), "network_error");

    let _ = fs::remove_dir_all(&work_dir);
}
