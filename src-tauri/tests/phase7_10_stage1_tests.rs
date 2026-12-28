use std::fs;
use std::sync::atomic::AtomicBool;

use jettkit_lib::engines::downloader::{
    analyze_url_with_binary, classify_yt_dlp_stderr, parse_yt_dlp_metadata,
    resolve_download_filename_stem, sanitize_custom_filename, validate_and_sanitize_url,
    DownloaderError, YtDlpBinary,
};
use jettkit_lib::files::resolve_non_colliding_path;
use jettkit_lib::services::thumbnail_service::{
    is_allowed_thumbnail_host, is_forbidden_ip, redact_url_for_log, validate_redirect_target,
    validate_remote_thumbnail_url, validate_thumbnail_content_type, ThumbnailCacheConfig,
    ThumbnailKind, ThumbnailRequest, ThumbnailService,
};

#[test]
fn filename_sanitization_handles_windows_rules_unicode_reserved_and_traversal() {
    // Windows invalid chars replaced cleanly without ugly underscores
    assert_eq!(
        sanitize_custom_filename("How to: Build a PC? <2026> | \"Fast\" / Guide*"),
        "How to Build a PC 2026 Fast Guide"
    );

    // Unicode preserved cleanly (Japanese, Korean, Emoji, Indonesian)
    assert_eq!(
        sanitize_custom_filename("東京 Vlog 2026 — Café & Musik 🎵"),
        "東京 Vlog 2026 — Café & Musik 🎵"
    );

    // Windows reserved device names guarded (both bare and with dot suffix)
    assert_eq!(sanitize_custom_filename("CON"), "CON_file");
    assert_eq!(sanitize_custom_filename("nul"), "nul_file");
    assert_eq!(sanitize_custom_filename("COM1"), "COM1_file");
    assert_eq!(sanitize_custom_filename("LPT9"), "LPT9_file");
    assert_eq!(sanitize_custom_filename("CON.mp4"), "CON.mp4_file");
    assert_eq!(sanitize_custom_filename("aux.backup"), "aux.backup_file");

    // Path traversal stripped to safe leaf
    assert_eq!(
        sanitize_custom_filename("../../Windows/System32/evil_clip"),
        "evil_clip"
    );
    assert_eq!(
        sanitize_custom_filename(r"C:\Users\secret\..\..\my_video"),
        "my_video"
    );

    // Length cap (120 chars max)
    let long_title = "A".repeat(250);
    assert_eq!(sanitize_custom_filename(&long_title).chars().count(), 120);

    // Default filename resolution uses actual media title instead of "download"
    assert_eq!(
        resolve_download_filename_stem(None, Some("Sunset in Bali: 4K Drone Footage"), Some("mp4")),
        "Sunset in Bali 4K Drone Footage"
    );
    // Preserves custom filename when provided and strips redundant matching extension
    assert_eq!(
        resolve_download_filename_stem(
            Some("My Custom Clip.mp4"),
            Some("Original Media Title"),
            Some("mp4")
        ),
        "My Custom Clip"
    );
    // Falls back to "download" only when both custom and title are empty
    assert_eq!(resolve_download_filename_stem(None, None, Some("mp4")), "download");

    // Collision-safe duplicate naming never overwrites existing files
    let temp = tempfile::tempdir().expect("tempdir");
    let first = resolve_non_colliding_path(temp.path(), "Sunset in Bali", "mp4");
    assert_eq!(first.file_name().unwrap().to_str().unwrap(), "Sunset in Bali.mp4");
    fs::write(&first, b"existing").expect("write first");

    let second = resolve_non_colliding_path(temp.path(), "Sunset in Bali", "mp4");
    assert_eq!(
        second.file_name().unwrap().to_str().unwrap(),
        "Sunset in Bali (1).mp4"
    );
}

#[test]
fn analysis_cancellation_immediately_aborts_before_spawning() {
    let cancel_flag = AtomicBool::new(true);
    let fake_bin = YtDlpBinary {
        path: std::path::PathBuf::from("nonexistent-yt-dlp.exe"),
        version: Some("2026.12.12".to_string()),
        source: "test".to_string(),
    };
    let err = analyze_url_with_binary(
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
        Some(&fake_bin),
        Some(&cancel_flag),
    )
    .expect_err("pre-cancelled analysis must return Cancelled");
    assert!(matches!(err, DownloaderError::Cancelled));
    assert_eq!(err.code(), "cancelled");
}

#[test]
fn instagram_and_tiktok_error_classification_is_precise_and_english() {
    // Instagram photo / carousel post: "No video formats found!"
    let ig_photo_stderr = "ERROR: [Instagram] DhJwPnCIHd_: No video formats found!; please report this issue on https://github.com/yt-dlp/yt-dlp/issues";
    let err = classify_yt_dlp_stderr(ig_photo_stderr);
    assert!(matches!(err, DownloaderError::UnsupportedMediaType(_)));
    assert_eq!(err.code(), "unsupported_media_type");
    assert!(err.to_string().contains("Photo posts"));

    // Login required
    let login_err = classify_yt_dlp_stderr(
        "ERROR: [Instagram] abc123: Requested content is not available, login required or use --cookies",
    );
    assert!(matches!(login_err, DownloaderError::LoginRequired(_)));
    assert_eq!(login_err.code(), "login_required");

    // Private account / video
    let priv_err = classify_yt_dlp_stderr("ERROR: [Instagram] xyz: This account is private");
    assert!(matches!(priv_err, DownloaderError::PrivateContent(_)));
    assert_eq!(priv_err.code(), "private_content");

    // Rate limited
    let rate_err = classify_yt_dlp_stderr("ERROR: HTTP Error 429: Too Many Requests");
    assert!(matches!(rate_err, DownloaderError::RateLimited(_)));
    assert_eq!(rate_err.code(), "rate_limited");

    // Empty media response -> metadata_unavailable
    let meta_err = classify_yt_dlp_stderr("ERROR: [Instagram] abc: Empty media response");
    assert!(matches!(meta_err, DownloaderError::MetadataUnavailable(_)));
    assert_eq!(meta_err.code(), "metadata_unavailable");

    // Geo / age restricted -> access_restricted
    let geo_err = classify_yt_dlp_stderr("ERROR: This video is not available in your country");
    assert!(matches!(geo_err, DownloaderError::AccessRestricted(_)));
    assert_eq!(geo_err.code(), "access_restricted");

    // Network error
    let net_err = classify_yt_dlp_stderr("ERROR: Unable to download webpage: timed out");
    assert!(matches!(net_err, DownloaderError::NetworkError(_)));
    assert_eq!(net_err.code(), "network_error");
}

#[test]
fn metadata_parser_selects_ranked_thumbnail_candidates_and_default_filename() {
    let validated = validate_and_sanitize_url("https://www.youtube.com/watch?v=abc123").unwrap();
    let sample_json = r#"{
        "title": "Demo: Building a Local App? (2026)",
        "uploader": "Jettt",
        "duration": 125.0,
        "thumbnail": "https://i.ytimg.com/vi/abc123/maxresdefault.jpg",
        "thumbnails": [
            { "url": "https://i.ytimg.com/vi/abc123/default.jpg", "width": 120, "height": 90 },
            { "url": "https://i.ytimg.com/vi/abc123/hqdefault.jpg", "width": 480, "height": 360 },
            { "url": "https://i.ytimg.com/vi/abc123/sddefault.jpg", "width": 640, "height": 480 },
            { "url": "http://insecure.example.com/bad.jpg", "width": 800, "height": 600 }
        ],
        "webpage_url": "https://www.youtube.com/watch?v=abc123",
        "extractor_key": "Youtube",
        "formats": [
            { "ext": "mp4", "width": 1920, "height": 1080, "vcodec": "avc1.640028", "acodec": "none", "filesize": 15000000 },
            { "ext": "m4a", "vcodec": "none", "acodec": "mp4a.40.2", "abr": 128.0, "filesize": 2000000 }
        ]
    }"#;

    let parsed = parse_yt_dlp_metadata(sample_json, &validated, true).expect("parse metadata");
    assert_eq!(parsed.default_filename, "Demo Building a Local App (2026)");
    assert!(!parsed.thumbnail_candidates.is_empty());
    assert_eq!(
        parsed.thumbnail_candidates[0],
        "https://i.ytimg.com/vi/abc123/maxresdefault.jpg"
    );
    assert!(parsed
        .thumbnail_candidates
        .iter()
        .all(|u| u.starts_with("https://")));
}

#[tokio::test]
async fn thumbnail_service_remote_ssrf_and_local_cache_integration() {
    assert!(is_allowed_thumbnail_host("i.ytimg.com"));
    assert!(is_allowed_thumbnail_host("scontent.cdninstagram.com"));
    assert!(!is_allowed_thumbnail_host("localhost"));
    assert!(!is_allowed_thumbnail_host("127.0.0.1"));
    assert!(!is_allowed_thumbnail_host("evil.com"));

    assert!(is_forbidden_ip("127.0.0.1".parse().unwrap()));
    assert!(is_forbidden_ip("10.1.2.3".parse().unwrap()));
    assert!(is_forbidden_ip("169.254.169.254".parse().unwrap()));
    assert!(!is_forbidden_ip("1.1.1.1".parse().unwrap()));

    let cur = validate_remote_thumbnail_url("https://i.ytimg.com/vi/xyz/hqdefault.jpg").unwrap();
    assert!(validate_redirect_target(&cur, "https://127.0.0.1/admin").is_err());
    assert!(validate_redirect_target(&cur, "https://i9.ytimg.com/vi/xyz/0.jpg").is_ok());
    assert!(validate_thumbnail_content_type("image/webp").is_ok());
    assert!(validate_thumbnail_content_type("application/javascript").is_err());
    assert_eq!(
        redact_url_for_log("https://i.ytimg.com/a.jpg?sig=secret"),
        "https://i.ytimg.com/a.jpg?[redacted]"
    );

    // End-to-end local cache lifecycle
    let temp = tempfile::tempdir().expect("tempdir");
    let svc = ThumbnailService::new(ThumbnailCacheConfig::with_dir(temp.path().join("thumbs")));
    let img_path = temp.path().join("photo.png");
    image::RgbaImage::new(300, 200)
        .save(&img_path)
        .expect("save png");

    let res = svc
        .get_or_generate_local(ThumbnailRequest {
            source_path: img_path.display().to_string(),
            kind: ThumbnailKind::Image,
            max_width: 160,
            max_height: 160,
            request_id: Some("req-1".to_string()),
        })
        .await
        .expect("thumbnail generated");
    assert_eq!(res.status, "ready");
    assert_eq!(svc.cache_stats().disk_entries, 1);

    let cleared = svc.clear_cache().expect("clear cache");
    assert_eq!(cleared.disk_entries, 0);
    assert!(img_path.is_file(), "clear_cache must never touch original files");
}
