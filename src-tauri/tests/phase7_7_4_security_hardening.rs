use std::ffi::OsString;
use std::fs;
use std::path::Path;

use jettkit_lib::engines::downloader::{
    build_download_args, classify_yt_dlp_stderr, resolve_yt_dlp_binary_with_roots,
    sanitize_custom_filename, sanitize_stderr_snippet, validate_and_sanitize_url,
    AudioOutputFormat, DownloadMediaMode, DownloadMediaOptions, DownloaderError, QualityPresetId,
};
use jettkit_lib::engines::ffmpeg::{discover_ffmpeg_report_with_roots, FfmpegProbeStatus};

#[test]
fn cwd_yt_dlp_is_never_loaded_via_relative_path_or_env() {
    // Even if PATH contains "." or empty entries, or YT_DLP_PATH is a relative path,
    // resolver MUST ignore all relative locations and never load yt-dlp.exe from CWD.
    let relative_path_env = OsString::from(".;.\\bin;;relative_dir");
    let resolved = resolve_yt_dlp_binary_with_roots(
        None,
        Some("yt-dlp.exe"),
        None,
        Some(relative_path_env.as_os_str()),
    );
    assert!(
        resolved.is_none(),
        "Resolver must never load yt-dlp.exe from relative YT_DLP_PATH or relative PATH entries"
    );

    let resolved_dot = resolve_yt_dlp_binary_with_roots(
        None,
        Some(".\\yt-dlp.exe"),
        None,
        Some(OsString::from(".").as_os_str()),
    );
    assert!(
        resolved_dot.is_none(),
        "Resolver must reject .\\yt-dlp.exe in YT_DLP_PATH and '.' in PATH"
    );
}

#[test]
fn cwd_ffmpeg_is_never_loaded_via_relative_path() {
    let relative_path_env = OsString::from(".;.\\bin;;relative_dir");
    let report = discover_ffmpeg_report_with_roots(None, Some(relative_path_env.as_os_str()));
    assert!(
        report.binaries.is_none(),
        "FFmpeg resolver must never load ffmpeg.exe/ffprobe.exe from relative PATH entries"
    );
    assert_eq!(report.status, FfmpegProbeStatus::FileMissing);
}

#[test]
fn bundled_yt_dlp_takes_priority_over_path() {
    let staged_ytdlp = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("resources")
        .join("sidecars")
        .join("yt-dlp.exe");
    if !staged_ytdlp.is_file() {
        // Staged sidecar not present in bare checkout; skip bundled priority probe.
        return;
    }

    let tmp_root = tempfile::tempdir().expect("create temp dir");
    let bundled_bin = tmp_root.path().join("bin");
    let fake_path_dir = tmp_root.path().join("other_path");
    fs::create_dir_all(&bundled_bin).expect("create bundled bin");
    fs::create_dir_all(&fake_path_dir).expect("create other path");

    let bundled_exe = bundled_bin.join("yt-dlp.exe");
    fs::copy(&staged_ytdlp, &bundled_exe).expect("copy staged yt-dlp.exe");
    fs::write(fake_path_dir.join("yt-dlp.exe"), b"not-a-valid-pe").expect("write decoy");

    let path_env = OsString::from(fake_path_dir.as_os_str());
    let resolved = resolve_yt_dlp_binary_with_roots(
        None,
        None,
        Some(tmp_root.path()),
        Some(path_env.as_os_str()),
    )
    .expect("bundled yt-dlp.exe should resolve cleanly");

    assert_eq!(resolved.source, "local_bin");
    let resolved_canon = fs::canonicalize(&resolved.path).expect("canonicalize resolved path");
    let bundled_canon = fs::canonicalize(&bundled_exe).expect("canonicalize bundled path");
    assert_eq!(
        resolved_canon.to_string_lossy().to_ascii_lowercase(),
        bundled_canon.to_string_lossy().to_ascii_lowercase()
    );
    assert!(resolved.path.is_absolute());
    assert!(resolved.version.as_deref().unwrap_or("").starts_with("202"));
}

#[test]
fn argument_injection_and_url_validation_hardening() {
    let rejected_urls = [
        "",
        "   ",
        "--exec=calc.exe",
        "-o evil.mp4 https://www.youtube.com/watch?v=jNQXAC9IVRw",
        "https://www.youtube.com/watch?v=jNQXAC9IVRw\n--exec=calc",
        "http://www.youtube.com/watch?v=jNQXAC9IVRw",
        "https://user:pass@www.youtube.com/watch?v=jNQXAC9IVRw",
        "https://[::1]/watch?v=1",
        "https://localhost/watch?v=1",
        "https://127.0.0.1/watch?v=1",
        "https://169.254.169.254/latest/meta-data/",
        "https://www.youtube.com:8443/watch?v=jNQXAC9IVRw",
        "https://evil.example.com/watch?v=1",
        "file:///C:/Windows/System32/cmd.exe",
    ];

    for bad in rejected_urls {
        assert!(
            validate_and_sanitize_url(bad).is_err(),
            "URL must be rejected: {:?}",
            bad
        );
    }

    let valid = validate_and_sanitize_url(
        "https://www.youtube.com/watch?v=jNQXAC9IVRw&token=secret123&sig=abc&cookie=xyz#frag",
    )
    .expect("valid public YouTube URL should pass");
    assert_eq!(
        valid.sanitized_url,
        "https://www.youtube.com/watch?v=jNQXAC9IVRw"
    );

    let tmp_dir = tempfile::tempdir().expect("temp dir");
    let opts = DownloadMediaOptions {
        title: None,
        url: valid.raw_url.clone(),
        output_dir: tmp_dir.path().to_path_buf(),
        mode: DownloadMediaMode::Video,
        quality: QualityPresetId::P720,
        audio_format: AudioOutputFormat::Mp3,
        custom_filename: Some("safe_clip".to_string()),
        estimated_bytes: None,
    };
    let args = build_download_args(&valid, &opts, tmp_dir.path(), None).expect("build args");

    assert!(args.contains(&"--ignore-config".to_string()));
    assert!(args.contains(&"--no-cookies-from-browser".to_string()));
    assert!(args.contains(&"--no-playlist".to_string()));

    // Verify "--" separator immediately precedes the URL as the final two arguments
    assert!(args.len() >= 2);
    assert_eq!(args[args.len() - 2], "--");
    assert_eq!(args[args.len() - 1], valid.raw_url);

    // Ensure forbidden/unused flags are never emitted
    for forbidden in [
        "--cookies-from-browser",
        "--cookies",
        "--embed-metadata",
        "--embed-thumbnail",
        "--add-metadata",
        "--remote-components",
        "--exec",
    ] {
        assert!(
            !args.iter().any(|a| a == forbidden),
            "Forbidden flag '{}' must never appear in download args",
            forbidden
        );
    }
}

#[test]
fn stderr_log_sanitization_redacts_headers_userinfo_and_sensitive_queries() {
    let s1 = sanitize_stderr_snippet(
        "ERROR: HTTP Error 403 while requesting https://alice:s3cr3t@www.youtube.com/watch?v=1&api_key=XYZ&x-amz-signature=DEAD",
    );
    assert!(!s1.contains("alice:s3cr3t"));
    assert!(!s1.contains("XYZ"));
    assert!(!s1.contains("DEAD"));
    assert!(s1.contains("[redacted]@www.youtube.com"));
    assert!(s1.contains("?[redacted]"));

    let s2 = sanitize_stderr_snippet("ERROR: Request failed Authorization: Bearer eyJhbGciOiJIUzI1NiJ9.secret");
    assert!(!s2.contains("eyJhbGciOiJIUzI1NiJ9"));
    assert!(s2.contains("Authorization: [redacted]"));

    let s3 = sanitize_stderr_snippet("ERROR: Upstream rejected Cookie: sessionid=supersecret123; sid=999");
    assert!(!s3.contains("supersecret123"));
    assert!(s3.contains("Cookie: [redacted]"));
}

#[test]
fn path_traversal_and_reserved_names_are_sanitized() {
    assert_eq!(
        sanitize_custom_filename("..\\..\\Windows\\System32\\cmd"),
        "cmd"
    );
    assert_eq!(sanitize_custom_filename("../../../etc/passwd"), "passwd");
    assert_eq!(sanitize_custom_filename("CON"), "CON_file");
    assert_eq!(sanitize_custom_filename("nul"), "nul_file");
    assert_eq!(sanitize_custom_filename("a..b..c..."), "a.b.c");
    assert_eq!(sanitize_custom_filename("   \t\r\n   "), "download");
}

#[test]
fn error_taxonomy_classifies_rate_limit_and_access_restrictions() {
    let e429 = classify_yt_dlp_stderr("ERROR: HTTP Error 429: Too Many Requests");
    assert!(matches!(e429, DownloaderError::RateLimited(_)));
    assert_eq!(e429.code(), "rate_limited");
    assert!(e429.is_retryable_network_failure());

    let e401 = classify_yt_dlp_stderr("ERROR: [Instagram] Sign in to confirm your age or login required");
    assert!(matches!(e401, DownloaderError::LoginRequired(_)));
    assert_eq!(e401.code(), "login_required");
    assert!(!e401.is_retryable_network_failure());

    let e403 = classify_yt_dlp_stderr("ERROR: HTTP Error 403: Forbidden (geo-restricted)");
    assert!(matches!(e403, DownloaderError::AccessRestricted(_)));
    assert_eq!(e403.code(), "access_restricted");
    assert!(!e403.is_retryable_network_failure());

    let e_disk = classify_yt_dlp_stderr("ERROR: [Errno 28] No space left on device");
    assert!(matches!(e_disk, DownloaderError::InsufficientStorage(_)));
    assert_eq!(e_disk.code(), "insufficient_storage");
}
