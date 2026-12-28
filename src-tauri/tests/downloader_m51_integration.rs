use std::path::Path;
use std::sync::atomic::AtomicBool;

use jettkit_lib::commands::get_capabilities;
use jettkit_lib::engines::downloader::{
    analyze_url_with_binary, classify_yt_dlp_stderr, get_downloader_capabilities,
    parse_yt_dlp_metadata, resolve_yt_dlp_binary_with_override, sanitize_url_for_storage,
    validate_and_sanitize_url, validate_download_output_dir, validate_redirect_url,
    DownloaderError, QualityPresetId, SupportedPlatform,
};

#[test]
fn m51_validate_supported_https_urls_and_reject_unsafe_inputs() {
    // Valid public platforms
    let yt = validate_and_sanitize_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ").unwrap();
    assert_eq!(yt.platform, SupportedPlatform::Youtube);
    assert_eq!(yt.host, "www.youtube.com");

    let yt_short = validate_and_sanitize_url("https://youtu.be/dQw4w9WgXcQ").unwrap();
    assert_eq!(yt_short.platform, SupportedPlatform::Youtube);

    let tt = validate_and_sanitize_url("https://www.tiktok.com/@creator/video/1234567890").unwrap();
    assert_eq!(tt.platform, SupportedPlatform::Tiktok);

    let ig = validate_and_sanitize_url("https://www.instagram.com/reel/ABC123xyz/").unwrap();
    assert_eq!(ig.platform, SupportedPlatform::Instagram);

    // Reject HTTP, file://, javascript:, argument injection, userinfo, IP, localhost
    for bad in [
        "",
        "   ",
        "http://www.youtube.com/watch?v=abc",
        "file:///C:/Windows/System32/cmd.exe",
        "javascript:alert(1)",
        "--exec=calc.exe",
        "https://user:pass@www.youtube.com/watch?v=abc",
        "https://localhost/video",
        "https://127.0.0.1/video",
        "https://www.youtube.com/watch?v=abc\n--version",
        "https://www.youtube.com:8443/watch?v=abc",
    ] {
        let err = validate_and_sanitize_url(bad).expect_err(&format!("must reject: {}", bad));
        assert_eq!(err.code(), "invalid_url", "bad input: {}", bad);
    }

    // Reject unsupported domains
    let err = validate_and_sanitize_url("https://example.com/video.mp4").unwrap_err();
    assert_eq!(err.code(), "unsupported_platform");
}

#[test]
fn m51_sanitize_sensitive_query_params_and_fragments() {
    let raw = "https://www.youtube.com/watch?v=abc123&token=secret99&sig=deadbeef&auth=xyz&expires=999999&cookie=sid1&t=42s#frag";
    let sanitized = sanitize_url_for_storage(raw).unwrap();
    assert_eq!(sanitized, "https://www.youtube.com/watch?v=abc123&t=42s");
    assert!(!sanitized.contains("token"));
    assert!(!sanitized.contains("sig"));
    assert!(!sanitized.contains("auth"));
    assert!(!sanitized.contains("expires"));
    assert!(!sanitized.contains("cookie"));
    assert!(!sanitized.contains("#frag"));
}

#[test]
fn m51_redirect_validation_blocks_escape_from_allowlist() {
    let ok = validate_redirect_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ&token=leak").unwrap();
    assert_eq!(ok.platform, SupportedPlatform::Youtube);
    assert_eq!(ok.sanitized_url, "https://www.youtube.com/watch?v=dQw4w9WgXcQ");

    let err = validate_redirect_url("https://evil.example.org/phish").unwrap_err();
    assert_eq!(err.code(), "unsupported_platform");

    let err_http = validate_redirect_url("http://www.youtube.com/watch?v=abc").unwrap_err();
    assert_eq!(err_http.code(), "invalid_url");
}

#[test]
fn m51_validate_download_output_dir_guards_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let validated = validate_download_output_dir(tmp.path()).unwrap();
    assert!(validated.exists());

    let empty_err = validate_download_output_dir(Path::new("")).unwrap_err();
    assert_eq!(empty_err.code(), "invalid_output_path");
}

#[test]
fn m51_parse_metadata_exposes_only_actually_available_qualities() {
    let validated = validate_and_sanitize_url("https://www.youtube.com/watch?v=sample123").unwrap();
    let sample_json = r#"{
        "title": "Demo Public Video",
        "uploader": "JettKit Channel",
        "duration": 120.0,
        "thumbnail": "https://i.ytimg.com/vi/sample123/hqdefault.jpg",
        "webpage_url": "https://www.youtube.com/watch?v=sample123&sig=should_be_stripped",
        "extractor_key": "Youtube",
        "formats": [
            {"format_id": "140", "ext": "m4a", "vcodec": "none", "acodec": "mp4a.40.2", "abr": 128.0, "filesize": 1920000},
            {"format_id": "134", "ext": "mp4", "width": 640, "height": 360, "fps": 30.0, "vcodec": "avc1.4d401e", "acodec": "none", "filesize": 5000000},
            {"format_id": "136", "ext": "mp4", "width": 1280, "height": 720, "fps": 30.0, "vcodec": "avc1.4d401f", "acodec": "none", "filesize": 15000000},
            {"format_id": "137", "ext": "mp4", "width": 1920, "height": 1080, "fps": 60.0, "vcodec": "avc1.640028", "acodec": "none", "filesize": 32000000}
        ]
    }"#;

    let parsed = parse_yt_dlp_metadata(sample_json, &validated, true).unwrap();
    assert_eq!(parsed.title, "Demo Public Video");
    assert_eq!(parsed.uploader.as_deref(), Some("JettKit Channel"));
    assert_eq!(parsed.platform, SupportedPlatform::Youtube);
    assert_eq!(parsed.webpage_url, "https://www.youtube.com/watch?v=sample123");
    assert!(!parsed.webpage_url.contains("sig="));

    let ids: Vec<QualityPresetId> = parsed.formats.iter().map(|f| f.id).collect();
    // Only Best Available, 1080p, 720p, 360p, Audio Only exist in sample_json.
    // 2160p, 1440p, 480p MUST NOT appear.
    assert_eq!(
        ids,
        vec![
            QualityPresetId::BestAvailable,
            QualityPresetId::P1080,
            QualityPresetId::P720,
            QualityPresetId::P360,
            QualityPresetId::AudioOnly,
        ]
    );
    assert!(parsed.formats[0].requires_ffmpeg_merge);
    assert_eq!(parsed.formats[0].estimated_size_bytes, Some(33_920_000));
    assert_eq!(parsed.formats.last().unwrap().kind, "audio");
    assert_eq!(parsed.formats.last().unwrap().estimated_size_bytes, Some(1_920_000));
}

#[test]
fn m51_classify_stderr_taxonomy() {
    let login_age = classify_yt_dlp_stderr("ERROR: [youtube] Sign in to confirm your age.");
    assert_eq!(login_age.code(), "login_required");

    let login = classify_yt_dlp_stderr("ERROR: [instagram] Login required to view this content.");
    assert_eq!(login.code(), "login_required");

    let geo = classify_yt_dlp_stderr("ERROR: [youtube] This video is not available in your country.");
    assert_eq!(geo.code(), "access_restricted");

    let network = classify_yt_dlp_stderr("ERROR: Unable to download webpage: <urlopen error [Errno 11001] getaddrinfo failed>");
    assert_eq!(network.code(), "network_error");

    let not_found = classify_yt_dlp_stderr("ERROR: [youtube] Video unavailable");
    assert_eq!(not_found.code(), "media_unavailable");
}

#[test]
fn m51_graceful_when_yt_dlp_missing_and_local_engines_remain_active() {
    // Invalid override path must resolve to None gracefully
    let missing = resolve_yt_dlp_binary_with_override(Some(Path::new("C:\\nonexistent\\yt-dlp.exe")));
    assert!(missing.is_none());

    // analyze_url_with_binary(None) must return engine_unavailable without panicking
    let cancel = AtomicBool::new(false);
    let err = analyze_url_with_binary(
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
        None,
        Some(&cancel),
    )
    .unwrap_err();
    assert!(matches!(err, DownloaderError::EngineUnavailable(_)));
    assert_eq!(err.code(), "engine_unavailable");

    // Local engines (Image, PDF) remain connected regardless of downloader / network state
    let caps = get_capabilities(None);
    let image_cap = caps.iter().find(|c| c.id == "image").unwrap();
    let pdf_cap = caps.iter().find(|c| c.id == "pdf").unwrap();
    let ytdlp_cap = caps.iter().find(|c| c.id == "ytdlp").unwrap();
    assert_eq!(image_cap.status, "connected");
    assert_eq!(pdf_cap.status, "connected");
    assert!(
        ytdlp_cap.status == "connected"
            || ytdlp_cap.status == "unavailable"
            || ytdlp_cap.status == "error"
    );

    let dl_caps = get_downloader_capabilities();
    assert_eq!(dl_caps.available, ytdlp_cap.status == "connected");
}
