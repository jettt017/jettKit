use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use jettkit_lib::engines::downloader::{classify_yt_dlp_stderr, DownloaderError};
use jettkit_lib::engines::ffmpeg::{
    discover_ffmpeg_report_with_roots, is_dll_missing_exit_code, FfmpegBinarySource,
    FfmpegProbeStatus,
};
use jettkit_lib::storage::{NewJob, NewJobInput, Storage};

fn link_or_copy(src: &Path, dst: &Path) {
    if fs::hard_link(src, dst).is_err() {
        fs::copy(src, dst).unwrap_or_else(|e| {
            panic!("failed to copy {} -> {}: {}", src.display(), dst.display(), e)
        });
    }
}

fn copy_ffmpeg_bundle(src_dir: &Path, dst_dir: &Path) -> bool {
    let ffmpeg_src = src_dir.join("ffmpeg.exe");
    let ffprobe_src = src_dir.join("ffprobe.exe");
    if !ffmpeg_src.is_file() || !ffprobe_src.is_file() {
        return false;
    }
    fs::create_dir_all(dst_dir).expect("create dst_dir");
    link_or_copy(&ffmpeg_src, &dst_dir.join("ffmpeg.exe"));
    link_or_copy(&ffprobe_src, &dst_dir.join("ffprobe.exe"));

    if let Ok(entries) = fs::read_dir(src_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    if ext.eq_ignore_ascii_case("dll") {
                        if let Some(name) = path.file_name() {
                            link_or_copy(&path, &dst_dir.join(name));
                        }
                    }
                }
            }
        }
    }
    true
}

fn find_source_ffmpeg_dir() -> Option<PathBuf> {
    let sidecars = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("resources")
        .join("sidecars");
    if sidecars.join("ffmpeg.exe").is_file() && sidecars.join("ffprobe.exe").is_file() {
        return Some(sidecars);
    }
    jettkit_lib::engines::ffmpeg::get_ffmpeg_binaries()
        .and_then(|b| b.ffmpeg_path.parent().map(|p| p.to_path_buf()))
}

#[test]
fn ffmpeg_resolver_prefers_bundled_bin_and_resources_with_empty_path() {
    let Some(src_dir) = find_source_ffmpeg_dir() else {
        eprintln!("Skipping bundled-first test: no local ffmpeg/ffprobe available");
        return;
    };

    // Place temp root on the same drive as CARGO_MANIFEST_DIR (target/) so hard_link is instant and zero-copy
    let tmp_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!(
            "jettkit-test-ffmpeg-resolver-{}",
            uuid::Uuid::new_v4()
        ));
    let bin_dir = tmp_root.join("bin");
    assert!(copy_ffmpeg_bundle(&src_dir, &bin_dir));

    // (a) Bundled bin/ with completely empty PATH
    let report = discover_ffmpeg_report_with_roots(Some(&tmp_root), Some(OsStr::new("")));
    assert_eq!(report.status, FfmpegProbeStatus::Ok, "detail: {}", report.detail);
    assert_eq!(report.source, Some(FfmpegBinarySource::BundledBin));
    let bins = report.binaries.expect("binaries must be resolved");
    assert!(bins.ffmpeg_path.is_absolute());
    assert!(bins.ffprobe_path.is_absolute());
    assert!(bins.ffmpeg_path.starts_with(&bin_dir));
    assert!(bins.ffprobe_path.starts_with(&bin_dir));
    assert!(bins.version.is_some());

    // (b) Bundled resources/bin/ when bin/ is absent and PATH is empty
    let _ = fs::remove_dir_all(&bin_dir);
    let res_bin_dir = tmp_root.join("resources").join("bin");
    assert!(copy_ffmpeg_bundle(&src_dir, &res_bin_dir));

    let res_report = discover_ffmpeg_report_with_roots(Some(&tmp_root), Some(OsStr::new("")));
    assert_eq!(
        res_report.status,
        FfmpegProbeStatus::Ok,
        "detail: {}",
        res_report.detail
    );
    assert_eq!(res_report.source, Some(FfmpegBinarySource::BundledResources));
    let res_bins = res_report.binaries.expect("resources binaries must resolve");
    assert!(res_bins.ffmpeg_path.is_absolute());
    assert!(res_bins.ffmpeg_path.starts_with(&res_bin_dir));

    let _ = fs::remove_dir_all(&tmp_root);
}

#[test]
fn ffmpeg_resolver_distinguishes_file_missing_dll_missing_and_execution_failure() {
    // 1. File missing when both exe_dir and PATH are empty
    let empty_root = std::env::temp_dir().join(format!(
        "jettkit-test-ffmpeg-empty-{}",
        uuid::Uuid::new_v4()
    ));
    fs::create_dir_all(&empty_root).expect("create empty_root");
    let missing_report =
        discover_ffmpeg_report_with_roots(Some(&empty_root), Some(OsStr::new("")));
    assert!(missing_report.binaries.is_none());
    assert_eq!(missing_report.status, FfmpegProbeStatus::FileMissing);

    // 2. DLL missing exit code classification (0xC0000135 / -1073741515)
    assert!(is_dll_missing_exit_code(Some(-1073741515)));
    assert!(is_dll_missing_exit_code(Some(-1073741511)));
    assert!(is_dll_missing_exit_code(Some(-1073741701)));
    assert!(!is_dll_missing_exit_code(Some(0)));
    assert!(!is_dll_missing_exit_code(Some(1)));
    assert!(!is_dll_missing_exit_code(None));

    // 3. Execution failure when corrupt/non-executable dummy binaries exist in bundled bin/
    let broken_bin = empty_root.join("bin");
    fs::create_dir_all(&broken_bin).expect("create broken_bin");
    fs::write(broken_bin.join("ffmpeg.exe"), b"not-a-valid-pe-binary").expect("write dummy ffmpeg");
    fs::write(broken_bin.join("ffprobe.exe"), b"not-a-valid-pe-binary")
        .expect("write dummy ffprobe");

    let exec_fail_report =
        discover_ffmpeg_report_with_roots(Some(&empty_root), Some(OsStr::new("")));
    assert!(exec_fail_report.binaries.is_none());
    assert_eq!(exec_fail_report.status, FfmpegProbeStatus::ExecutionFailure);
    assert_eq!(exec_fail_report.source, Some(FfmpegBinarySource::BundledBin));

    let _ = fs::remove_dir_all(&empty_root);
}

#[test]
fn pending_download_and_media_job_names_never_default_to_webp() {
    let db_path = std::env::temp_dir().join(format!(
        "jettkit-test-job-naming-{}.db",
        uuid::Uuid::new_v4()
    ));
    let storage = Storage::open(&db_path).expect("open temp sqlite");

    let mp4_job = storage
        .insert_job(&NewJob {
            id: "job-dl-mp4".to_string(),
            title: "My Awesome Video".to_string(),
            operation: "media_download".to_string(),
            operation_label: "Download video (1080p MP4)".to_string(),
            output_dir: "C:\\Temp".to_string(),
            options_json: serde_json::json!({
                "url": "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
                "outputDir": "C:\\Temp",
                "mode": "video",
                "quality": "p1080",
                "audioFormat": "mp3"
            })
            .to_string(),
            input: NewJobInput {
                id: "in-dl-mp4".to_string(),
                source_name: "https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string(),
                source_path: "https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string(),
                size_bytes: 0,
                mime_type: "video/mp4".to_string(),
                width: None,
                height: None,
                has_alpha: None,
            },
        })
        .expect("insert mp4 download job");

    assert_eq!(mp4_job.output_name, "My Awesome Video.mp4");
    assert!(!mp4_job.output_name.ends_with(".webp"));

    let audio_job = storage
        .insert_job(&NewJob {
            id: "job-dl-opus".to_string(),
            title: "Podcast Episode".to_string(),
            operation: "media_download".to_string(),
            operation_label: "Download audio (OPUS)".to_string(),
            output_dir: "C:\\Temp".to_string(),
            options_json: serde_json::json!({
                "url": "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
                "outputDir": "C:\\Temp",
                "mode": "audio_only",
                "quality": "audio_only",
                "audioFormat": "opus",
                "customFilename": "custom-podcast"
            })
            .to_string(),
            input: NewJobInput {
                id: "in-dl-opus".to_string(),
                source_name: "https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string(),
                source_path: "https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string(),
                size_bytes: 0,
                mime_type: "audio/ogg".to_string(),
                width: None,
                height: None,
                has_alpha: None,
            },
        })
        .expect("insert opus download job");

    assert_eq!(audio_job.output_name, "custom-podcast.opus");
    assert!(!audio_job.output_name.ends_with(".webp"));

    let _ = fs::remove_file(&db_path);
}

#[test]
fn downloader_error_taxonomy_never_masks_ffmpeg_or_process_errors_as_network_error() {
    let missing_ffmpeg = classify_yt_dlp_stderr(
        "ERROR: You have requested merging of multiple formats but ffmpeg is not installed. Aborting due to --abort-on-error",
    );
    assert!(matches!(missing_ffmpeg, DownloaderError::EngineUnavailable(_)));
    assert_eq!(missing_ffmpeg.code(), "engine_unavailable");

    let postproc_fail =
        classify_yt_dlp_stderr("ERROR: Postprocessing: ffmpeg exited with code 1");
    assert!(matches!(postproc_fail, DownloaderError::ProcessError(_)));
    assert_eq!(postproc_fail.code(), "process_error");

    let format_unavail = classify_yt_dlp_stderr(
        "ERROR: [youtube] abc123: Requested format is not available. Use --list-formats for a list of available formats",
    );
    assert!(matches!(format_unavail, DownloaderError::MediaUnavailable(_)));
    assert_eq!(format_unavail.code(), "media_unavailable");

    let unknown_err = classify_yt_dlp_stderr("ERROR: Unexpected internal yt-dlp failure");
    assert!(matches!(unknown_err, DownloaderError::ProcessError(_)));
    assert_eq!(unknown_err.code(), "process_error");
    assert!(unknown_err
        .to_string()
        .contains("Unexpected internal yt-dlp failure"));

    let real_network = classify_yt_dlp_stderr(
        "ERROR: Unable to download webpage: <urlopen error [Errno 11001] getaddrinfo failed>",
    );
    assert!(matches!(real_network, DownloaderError::NetworkError(_)));
    assert_eq!(real_network.code(), "network_error");
}
