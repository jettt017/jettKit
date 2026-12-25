use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::engines::ffmpeg::get_ffmpeg_binaries;
use crate::files::validate_output_dir;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const ANALYZE_TIMEOUT_SECS: u64 = 30;
const VERSION_TIMEOUT_SECS: u64 = 10;

/// Supported public media platforms for JettKit v1.0 Downloader.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SupportedPlatform {
    Youtube,
    Tiktok,
    Instagram,
}

impl SupportedPlatform {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Youtube => "youtube",
            Self::Tiktok => "tiktok",
            Self::Instagram => "instagram",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Youtube => "YouTube",
            Self::Tiktok => "TikTok",
            Self::Instagram => "Instagram",
        }
    }
}

/// Structured error taxonomy for the Downloader engine.
#[derive(Debug, Error)]
pub enum DownloaderError {
    #[error("Invalid URL: {0}")]
    InvalidUrl(String),
    #[error("Unsupported platform: {0}")]
    UnsupportedPlatform(String),
    #[error("Network error: {0}")]
    NetworkError(String),
    #[error("Access restricted: {0}")]
    AccessRestricted(String),
    #[error("Downloader engine unavailable: {0}")]
    EngineUnavailable(String),
    #[error("Invalid output path: {0}")]
    InvalidOutputPath(String),
    #[error("Analysis timed out: {0}")]
    Timeout(String),
    #[error("Metadata parse error: {0}")]
    ParseError(String),
    #[error("Operation cancelled")]
    Cancelled,
}

impl DownloaderError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidUrl(_) => "invalid_url",
            Self::UnsupportedPlatform(_) => "unsupported_platform",
            Self::NetworkError(_) => "network_error",
            Self::AccessRestricted(_) => "access_restricted",
            Self::EngineUnavailable(_) => "engine_unavailable",
            Self::InvalidOutputPath(_) => "invalid_output_path",
            Self::Timeout(_) => "timeout",
            Self::ParseError(_) => "parse_error",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YtDlpBinary {
    pub path: PathBuf,
    pub version: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloaderCapabilities {
    pub available: bool,
    pub binary_path: Option<String>,
    pub version: Option<String>,
    pub source: Option<String>,
    pub ffmpeg_merge_available: bool,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidatedUrl {
    pub raw_url: String,
    pub sanitized_url: String,
    pub host: String,
    pub platform: SupportedPlatform,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QualityPresetId {
    BestAvailable,
    P2160,
    P1440,
    P1080,
    P720,
    P480,
    P360,
    AudioOnly,
}

impl QualityPresetId {
    pub fn label(&self) -> &'static str {
        match self {
            Self::BestAvailable => "Best Available",
            Self::P2160 => "2160p",
            Self::P1440 => "1440p",
            Self::P1080 => "1080p",
            Self::P720 => "720p",
            Self::P480 => "480p",
            Self::P360 => "360p",
            Self::AudioOnly => "Audio Only",
        }
    }

    pub fn target_height(&self) -> Option<u32> {
        match self {
            Self::P2160 => Some(2160),
            Self::P1440 => Some(1440),
            Self::P1080 => Some(1080),
            Self::P720 => Some(720),
            Self::P480 => Some(480),
            Self::P360 => Some(360),
            Self::BestAvailable | Self::AudioOnly => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadFormatOption {
    pub id: QualityPresetId,
    pub label: String,
    pub kind: String,
    pub format_selector: String,
    pub container: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fps: Option<f64>,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub audio_bitrate_kbps: Option<u32>,
    pub estimated_size_bytes: Option<u64>,
    pub requires_ffmpeg_merge: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadAnalysisResult {
    pub title: String,
    pub uploader: Option<String>,
    pub duration_sec: Option<f64>,
    pub thumbnail_url: Option<String>,
    pub platform: SupportedPlatform,
    pub extractor: Option<String>,
    pub sanitized_url: String,
    pub webpage_url: String,
    pub formats: Vec<DownloadFormatOption>,
    pub ffmpeg_merge_available: bool,
}

static YT_DLP_CACHE: OnceLock<Option<YtDlpBinary>> = OnceLock::new();

/// Sensitive query parameter keys (lowercase) that must never be persisted to SQLite, History, or logs.
const SENSITIVE_QUERY_KEYS: &[&str] = &[
    "token",
    "access_token",
    "id_token",
    "refresh_token",
    "auth",
    "auth_token",
    "sig",
    "signature",
    "lsig",
    "key",
    "api_key",
    "apikey",
    "expires",
    "expire",
    "exp",
    "cookie",
    "cookies",
    "session",
    "sessionid",
    "sid",
    "passwd",
    "password",
    "secret",
    "credential",
    "credentials",
    "x-amz-signature",
    "x-amz-credential",
    "x-amz-security-token",
    "policy",
    "key-pair-id",
    "oe",
    "oh",
];

fn configure_no_window(cmd: &mut Command) {
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = cmd;
    }
}

fn is_valid_yt_dlp_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    let lower = file_name.to_ascii_lowercase();
    #[cfg(target_os = "windows")]
    {
        lower == "yt-dlp.exe" || lower == "yt-dlp_x86.exe"
    }
    #[cfg(not(target_os = "windows"))]
    {
        lower == "yt-dlp"
    }
}

fn probe_yt_dlp_version(path: &Path) -> Option<String> {
    let mut cmd = Command::new(path);
    cmd.args(["--ignore-config", "--version"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    configure_no_window(&mut cmd);

    let mut child = cmd.spawn().ok()?;
    let start = Instant::now();
    let timeout = Duration::from_secs(VERSION_TIMEOUT_SECS);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return None;
                }
                let output = child.wait_with_output().ok()?;
                let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if version.is_empty() {
                    return None;
                }
                return Some(version);
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

fn find_in_path_env() -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    #[cfg(target_os = "windows")]
    let candidates = ["yt-dlp.exe"];
    #[cfg(not(target_os = "windows"))]
    let candidates = ["yt-dlp"];

    for dir in std::env::split_paths(&path_var) {
        for name in candidates {
            let candidate = dir.join(name);
            if is_valid_yt_dlp_file(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

fn find_in_local_bin_dir() -> Option<PathBuf> {
    let exe_path = std::env::current_exe().ok()?;
    let exe_dir = exe_path.parent()?;
    #[cfg(target_os = "windows")]
    let candidates = [exe_dir.join("bin").join("yt-dlp.exe"), exe_dir.join("yt-dlp.exe")];
    #[cfg(not(target_os = "windows"))]
    let candidates = [exe_dir.join("bin").join("yt-dlp"), exe_dir.join("yt-dlp")];

    candidates.into_iter().find(|p| is_valid_yt_dlp_file(p))
}

/// Resolves `yt-dlp` using explicit override (for tests) or the standard local priority:
/// 1. `YT_DLP_PATH` env var
/// 2. `<exe_dir>/bin/yt-dlp.exe` (or `<exe_dir>/yt-dlp.exe`)
/// 3. Validated `PATH` lookup
pub fn resolve_yt_dlp_binary_with_override(override_path: Option<&Path>) -> Option<YtDlpBinary> {
    if let Some(path) = override_path {
        if is_valid_yt_dlp_file(path) {
            let version = probe_yt_dlp_version(path)?;
            return Some(YtDlpBinary {
                path: path.to_path_buf(),
                version: Some(version),
                source: "override".to_string(),
            });
        }
        return None;
    }

    if let Ok(env_val) = std::env::var("YT_DLP_PATH") {
        let trimmed = env_val.trim();
        if !trimmed.is_empty() {
            let candidate = PathBuf::from(trimmed);
            if is_valid_yt_dlp_file(&candidate) {
                if let Some(version) = probe_yt_dlp_version(&candidate) {
                    return Some(YtDlpBinary {
                        path: candidate,
                        version: Some(version),
                        source: "YT_DLP_PATH".to_string(),
                    });
                }
            }
        }
    }

    if let Some(local_bin) = find_in_local_bin_dir() {
        if let Some(version) = probe_yt_dlp_version(&local_bin) {
            return Some(YtDlpBinary {
                path: local_bin,
                version: Some(version),
                source: "local_bin".to_string(),
            });
        }
    }

    if let Some(path_bin) = find_in_path_env() {
        if let Some(version) = probe_yt_dlp_version(&path_bin) {
            return Some(YtDlpBinary {
                path: path_bin,
                version: Some(version),
                source: "PATH".to_string(),
            });
        }
    }

    None
}

/// Lazy-initialized singleton lookup for local `yt-dlp`.
pub fn get_yt_dlp_binary() -> Option<&'static YtDlpBinary> {
    YT_DLP_CACHE
        .get_or_init(|| resolve_yt_dlp_binary_with_override(None))
        .as_ref()
}

/// Reports current downloader engine readiness without blocking offline/local features.
pub fn get_downloader_capabilities() -> DownloaderCapabilities {
    let ffmpeg_merge_available = get_ffmpeg_binaries().is_some();
    match get_yt_dlp_binary() {
        Some(bin) => {
            let merge_note = if ffmpeg_merge_available {
                "FFmpeg merge ready"
            } else {
                "FFmpeg unavailable (progressive formats only)"
            };
            DownloaderCapabilities {
                available: true,
                binary_path: Some(bin.path.display().to_string()),
                version: bin.version.clone(),
                source: Some(bin.source.clone()),
                ffmpeg_merge_available,
                notes: format!(
                    "Local yt-dlp detected via {} ({}). Offline local tools remain independent.",
                    bin.source, merge_note
                ),
            }
        }
        None => DownloaderCapabilities {
            available: false,
            binary_path: None,
            version: None,
            source: None,
            ffmpeg_merge_available,
            notes: "yt-dlp not found via YT_DLP_PATH, local bin/, or PATH. Image, Video, Audio, and PDF tools remain available offline.".to_string(),
        },
    }
}

fn classify_host(host: &str) -> Result<SupportedPlatform, DownloaderError> {
    let lower = host.to_ascii_lowercase();
    if lower.is_empty()
        || lower == "localhost"
        || lower.ends_with(".local")
        || lower.ends_with(".internal")
        || lower.parse::<std::net::IpAddr>().is_ok()
    {
        return Err(DownloaderError::InvalidUrl(
            "Localhost, internal hostnames, and IP addresses are not allowed.".to_string(),
        ));
    }

    match lower.as_str() {
        "youtube.com"
        | "www.youtube.com"
        | "m.youtube.com"
        | "music.youtube.com"
        | "youtu.be" => Ok(SupportedPlatform::Youtube),
        "tiktok.com"
        | "www.tiktok.com"
        | "m.tiktok.com"
        | "vm.tiktok.com"
        | "vt.tiktok.com" => Ok(SupportedPlatform::Tiktok),
        "instagram.com" | "www.instagram.com" | "m.instagram.com" => {
            Ok(SupportedPlatform::Instagram)
        }
        _ => Err(DownloaderError::UnsupportedPlatform(format!(
            "Domain '{}' is not supported. Supported public platforms: YouTube, TikTok, Instagram.",
            lower
        ))),
    }
}

fn parse_https_components(raw: &str) -> Result<(&str, &str, Option<&str>), DownloaderError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(DownloaderError::InvalidUrl("URL is empty.".to_string()));
    }
    if trimmed.starts_with('-') {
        return Err(DownloaderError::InvalidUrl(
            "URL must not start with '-'.".to_string(),
        ));
    }
    if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(DownloaderError::InvalidUrl(
            "URL contains whitespace or control characters.".to_string(),
        ));
    }
    if trimmed.len() > 2048 {
        return Err(DownloaderError::InvalidUrl(
            "URL exceeds maximum length (2048 characters).".to_string(),
        ));
    }

    let rest = trimmed.strip_prefix("https://").ok_or_else(|| {
        DownloaderError::InvalidUrl("Only HTTPS URLs (https://) are allowed.".to_string())
    })?;

    // Strip fragment first
    let without_fragment = rest.split('#').next().unwrap_or(rest);
    let (authority_and_path, query) = match without_fragment.split_once('?') {
        Some((left, q)) => (left, Some(q)),
        None => (without_fragment, None),
    };

    let (authority, path) = match authority_and_path.split_once('/') {
        Some((auth, p)) => (auth, p),
        None => (authority_and_path, ""),
    };

    if authority.is_empty() {
        return Err(DownloaderError::InvalidUrl("URL host is missing.".to_string()));
    }
    if authority.contains('@') {
        return Err(DownloaderError::InvalidUrl(
            "Credentials/userinfo in URL are not allowed.".to_string(),
        ));
    }
    if authority.contains('[') || authority.contains(']') {
        return Err(DownloaderError::InvalidUrl(
            "IPv6 literal hosts are not allowed.".to_string(),
        ));
    }

    let host = match authority.split_once(':') {
        Some((h, port)) => {
            if port != "443" {
                return Err(DownloaderError::InvalidUrl(
                    "Non-standard ports are not allowed.".to_string(),
                ));
            }
            h
        }
        None => authority,
    };

    if !host
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
    {
        return Err(DownloaderError::InvalidUrl(
            "URL host contains invalid characters.".to_string(),
        ));
    }

    Ok((host, path, query))
}

fn is_sensitive_query_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    if SENSITIVE_QUERY_KEYS.contains(&lower.as_str()) {
        return true;
    }
    lower.contains("token")
        || lower.contains("cookie")
        || lower.contains("secret")
        || lower.contains("passwd")
        || lower.contains("password")
        || lower.contains("signature")
        || lower.contains("credential")
}

/// Removes sensitive query parameters (tokens, signatures, keys, auth, cookies, etc.)
/// and URL fragments before storing in SQLite History or writing to logs.
pub fn sanitize_url_for_storage(raw: &str) -> Result<String, DownloaderError> {
    let (host, path, query) = parse_https_components(raw)?;
    let lower_host = host.to_ascii_lowercase();

    let mut sanitized = if path.is_empty() {
        format!("https://{}", lower_host)
    } else {
        format!("https://{}/{}", lower_host, path)
    };

    if let Some(q) = query {
        let kept: Vec<&str> = q
            .split('&')
            .filter(|pair| !pair.is_empty())
            .filter(|pair| {
                let key = pair.split('=').next().unwrap_or("");
                !is_sensitive_query_key(key)
            })
            .collect();
        if !kept.is_empty() {
            sanitized.push('?');
            sanitized.push_str(&kept.join("&"));
        }
    }

    Ok(sanitized)
}

/// Validates that a URL is HTTPS, belongs to an allowlisted public platform,
/// and returns both the validated raw URL and its sanitized storage form.
pub fn validate_and_sanitize_url(raw: &str) -> Result<ValidatedUrl, DownloaderError> {
    let trimmed = raw.trim();
    let (host, _path, _query) = parse_https_components(trimmed)?;
    let platform = classify_host(host)?;
    let sanitized_url = sanitize_url_for_storage(trimmed)?;

    Ok(ValidatedUrl {
        raw_url: trimmed.to_string(),
        sanitized_url,
        host: host.to_ascii_lowercase(),
        platform,
    })
}

/// Validates a redirected URL reported by `yt-dlp` (`webpage_url`) so redirects
/// cannot escape the allowlisted public domains.
pub fn validate_redirect_url(redirect_url: &str) -> Result<ValidatedUrl, DownloaderError> {
    validate_and_sanitize_url(redirect_url)
}

/// Validates the target download directory before any download job is enqueued or executed.
pub fn validate_download_output_dir(output_dir: &Path) -> Result<PathBuf, DownloaderError> {
    let raw_str = output_dir.to_string_lossy();
    if raw_str.trim().is_empty() {
        return Err(DownloaderError::InvalidOutputPath(
            "Output directory cannot be empty.".to_string(),
        ));
    }
    if raw_str.contains('\0') {
        return Err(DownloaderError::InvalidOutputPath(
            "Output directory contains null byte.".to_string(),
        ));
    }
    validate_output_dir(output_dir)
        .map_err(|e| DownloaderError::InvalidOutputPath(e.to_string()))?;
    Ok(output_dir.to_path_buf())
}

/// Classifies `yt-dlp` stderr text into a structured, user-friendly `DownloaderError`
/// without leaking raw cookies or credentials.
pub fn classify_yt_dlp_stderr(stderr: &str) -> DownloaderError {
    let lower = stderr.to_ascii_lowercase();

    if lower.contains("sign in to confirm")
        || lower.contains("login required")
        || lower.contains("requires authentication")
        || lower.contains("cookies")
        || lower.contains("private video")
        || lower.contains("this video is private")
        || lower.contains("members-only")
        || lower.contains("age-restricted")
        || lower.contains("confirm your age")
        || lower.contains("not available in your country")
        || lower.contains("geo-restricted")
        || lower.contains("http error 401")
        || lower.contains("http error 403")
        || lower.contains("account is private")
    {
        return DownloaderError::AccessRestricted(
            "Konten ini bersifat privat, dibatasi wilayah/usia, atau memerlukan login (tidak didukung di v1.0).".to_string(),
        );
    }

    if lower.contains("unable to resolve")
        || lower.contains("getaddrinfo failed")
        || lower.contains("temporary failure in name resolution")
        || lower.contains("timed out")
        || lower.contains("connection refused")
        || lower.contains("connection reset")
        || lower.contains("network is unreachable")
        || lower.contains("failed to establish a new connection")
        || lower.contains("http error 429")
        || lower.contains("too many requests")
        || lower.contains("http error 502")
        || lower.contains("http error 503")
        || lower.contains("http error 504")
    {
        return DownloaderError::NetworkError(
            "Gagal terhubung ke server sumber (koneksi terputus, timeout, atau rate-limit). Fitur lokal tetap berjalan normal.".to_string(),
        );
    }

    if lower.contains("unsupported url") {
        return DownloaderError::UnsupportedPlatform(
            "URL ini tidak didukung oleh ekstraktor platform publik.".to_string(),
        );
    }

    if lower.contains("video unavailable")
        || lower.contains("not a valid url")
        || lower.contains("http error 404")
        || lower.contains("does not exist")
        || lower.contains("has been removed")
    {
        return DownloaderError::InvalidUrl(
            "Media tidak ditemukan atau tautan tidak valid.".to_string(),
        );
    }

    DownloaderError::NetworkError(
        "Gagal menganalisis URL. Pastikan tautan publik valid dan koneksi internet stabil.".to_string(),
    )
}

#[derive(Debug, Deserialize)]
struct RawYtDlpFormat {
    #[serde(default)]
    ext: Option<String>,
    #[serde(default)]
    width: Option<u32>,
    #[serde(default)]
    height: Option<u32>,
    #[serde(default)]
    fps: Option<f64>,
    #[serde(default)]
    vcodec: Option<String>,
    #[serde(default)]
    acodec: Option<String>,
    #[serde(default)]
    abr: Option<f64>,
    #[serde(default)]
    tbr: Option<f64>,
    #[serde(default)]
    filesize: Option<u64>,
    #[serde(default)]
    filesize_approx: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct RawYtDlpMetadata {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    uploader: Option<String>,
    #[serde(default)]
    channel: Option<String>,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    thumbnail: Option<String>,
    #[serde(default)]
    webpage_url: Option<String>,
    #[serde(default)]
    extractor_key: Option<String>,
    #[serde(default)]
    formats: Vec<RawYtDlpFormat>,
}

fn is_codec_present(codec: &Option<String>) -> bool {
    match codec {
        Some(c) => {
            let trimmed = c.trim();
            !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("none")
        }
        None => false,
    }
}

fn estimate_format_size(fmt: &RawYtDlpFormat, duration_sec: Option<f64>) -> Option<u64> {
    if let Some(sz) = fmt.filesize.or(fmt.filesize_approx) {
        if sz > 0 {
            return Some(sz);
        }
    }
    if let (Some(tbr_kbps), Some(dur)) = (fmt.tbr.or(fmt.abr), duration_sec) {
        if tbr_kbps > 0.0 && dur > 0.0 {
            return Some(((tbr_kbps * 1000.0 / 8.0) * dur) as u64);
        }
    }
    None
}

fn map_height_to_preset(height: u32) -> Option<QualityPresetId> {
    match height {
        2000..=2300 => Some(QualityPresetId::P2160),
        1300..=1600 => Some(QualityPresetId::P1440),
        1000..=1200 => Some(QualityPresetId::P1080),
        680..=800 => Some(QualityPresetId::P720),
        440..=540 => Some(QualityPresetId::P480),
        320..=400 => Some(QualityPresetId::P360),
        _ => None,
    }
}

fn codec_preference_score(vcodec: &Option<String>, ext: &Option<String>) -> u32 {
    let mut score = 0;
    if let Some(vc) = vcodec {
        let lower = vc.to_ascii_lowercase();
        if lower.starts_with("avc1") || lower.contains("h264") {
            score += 30;
        } else if lower.starts_with("vp9") || lower.starts_with("av01") {
            score += 15;
        }
    }
    if let Some(e) = ext {
        if e.eq_ignore_ascii_case("mp4") {
            score += 20;
        }
    }
    score
}

/// Parses `yt-dlp --dump-single-json` stdout into `DownloadAnalysisResult`,
/// exposing only quality tiers that actually exist in the stream list.
pub fn parse_yt_dlp_metadata(
    json_str: &str,
    validated_input: &ValidatedUrl,
    ffmpeg_merge_available: bool,
) -> Result<DownloadAnalysisResult, DownloaderError> {
    let raw: RawYtDlpMetadata = serde_json::from_str(json_str)
        .map_err(|e| DownloaderError::ParseError(format!("Failed to parse yt-dlp JSON: {}", e)))?;

    // Validate redirected webpage_url if present so redirects cannot escape allowlisted domains.
    let (final_platform, final_webpage_url) = if let Some(ref wp) = raw.webpage_url {
        let checked = validate_redirect_url(wp)?;
        (checked.platform, checked.sanitized_url)
    } else {
        (validated_input.platform, validated_input.sanitized_url.clone())
    };

    let thumbnail_url = raw.thumbnail.and_then(|t| {
        let trimmed = t.trim();
        if trimmed.starts_with("https://") && !trimmed.chars().any(|c| c.is_whitespace()) {
            Some(trimmed.to_string())
        } else {
            None
        }
    });

    // Find best audio-only stream for merge estimation and Audio Only option.
    let best_audio = raw
        .formats
        .iter()
        .filter(|f| !is_codec_present(&f.vcodec) && is_codec_present(&f.acodec))
        .max_by(|a, b| {
            let a_br = a.abr.or(a.tbr).unwrap_or(0.0);
            let b_br = b.abr.or(b.tbr).unwrap_or(0.0);
            a_br.partial_cmp(&b_br).unwrap_or(std::cmp::Ordering::Equal)
        });

    let best_audio_size = best_audio.and_then(|a| estimate_format_size(a, raw.duration));
    let best_audio_codec = best_audio.and_then(|a| a.acodec.clone());
    let best_audio_bitrate = best_audio
        .and_then(|a| a.abr.or(a.tbr))
        .map(|v| v.round() as u32);

    // Group video streams by actual supported quality tier.
    // Key is descending height order via BTreeMap<u32, ...>
    let mut best_by_tier: BTreeMap<u32, (&RawYtDlpFormat, QualityPresetId, u32)> = BTreeMap::new();
    let mut overall_best_video: Option<&RawYtDlpFormat> = None;

    for fmt in &raw.formats {
        if !is_codec_present(&fmt.vcodec) {
            continue;
        }
        let Some(height) = fmt.height else {
            continue;
        };
        if height == 0 {
            continue;
        }

        let has_audio = is_codec_present(&fmt.acodec);
        let requires_merge = !has_audio;
        if requires_merge && best_audio.is_none() && !ffmpeg_merge_available {
            // Keep video-only only if we have audio or progressive; skip unusable silent-only when no audio stream exists.
        }

        // Track overall best video stream (highest height, then codec preference, then bitrate)
        let replace_overall = match overall_best_video {
            None => true,
            Some(cur) => {
                let cur_h = cur.height.unwrap_or(0);
                if height != cur_h {
                    height > cur_h
                } else {
                    let cur_score = codec_preference_score(&cur.vcodec, &cur.ext);
                    let new_score = codec_preference_score(&fmt.vcodec, &fmt.ext);
                    if new_score != cur_score {
                        new_score > cur_score
                    } else {
                        fmt.tbr.unwrap_or(0.0) > cur.tbr.unwrap_or(0.0)
                    }
                }
            }
        };
        if replace_overall {
            overall_best_video = Some(fmt);
        }

        if let Some(preset) = map_height_to_preset(height) {
            let tier_key = preset.target_height().unwrap_or(height);
            let score = codec_preference_score(&fmt.vcodec, &fmt.ext)
                + if has_audio { 5 } else { 0 };
            let replace_tier = match best_by_tier.get(&tier_key) {
                None => true,
                Some((cur, _, cur_score)) => {
                    if score != *cur_score {
                        score > *cur_score
                    } else {
                        fmt.tbr.unwrap_or(0.0) > cur.tbr.unwrap_or(0.0)
                    }
                }
            };
            if replace_tier {
                best_by_tier.insert(tier_key, (fmt, preset, score));
            }
        }
    }

    let mut options: Vec<DownloadFormatOption> = Vec::new();

    // 1. Best Available (if any video stream exists)
    if let Some(best_v) = overall_best_video {
        let has_audio = is_codec_present(&best_v.acodec);
        let requires_merge = !has_audio && best_audio.is_some();
        let v_size = estimate_format_size(best_v, raw.duration);
        let est_size = match (v_size, requires_merge, best_audio_size) {
            (Some(v), true, Some(a)) => Some(v.saturating_add(a)),
            (Some(v), _, _) => Some(v),
            _ => None,
        };
        options.push(DownloadFormatOption {
            id: QualityPresetId::BestAvailable,
            label: QualityPresetId::BestAvailable.label().to_string(),
            kind: "video".to_string(),
            format_selector: "bv*+ba/b".to_string(),
            container: "mp4".to_string(),
            width: best_v.width,
            height: best_v.height,
            fps: best_v.fps,
            video_codec: best_v.vcodec.clone(),
            audio_codec: if has_audio {
                best_v.acodec.clone()
            } else {
                best_audio_codec.clone()
            },
            audio_bitrate_kbps: best_audio_bitrate,
            estimated_size_bytes: est_size,
            requires_ffmpeg_merge: requires_merge,
        });
    }

    // 2. Actual available resolution tiers from highest (2160p) to lowest (360p)
    for (&tier_height, (fmt, preset, _)) in best_by_tier.iter().rev() {
        let has_audio = is_codec_present(&fmt.acodec);
        let requires_merge = !has_audio && best_audio.is_some();
        let v_size = estimate_format_size(fmt, raw.duration);
        let est_size = match (v_size, requires_merge, best_audio_size) {
            (Some(v), true, Some(a)) => Some(v.saturating_add(a)),
            (Some(v), _, _) => Some(v),
            _ => None,
        };
        options.push(DownloadFormatOption {
            id: *preset,
            label: preset.label().to_string(),
            kind: "video".to_string(),
            format_selector: format!(
                "bv*[height<={h}]+ba/b[height<={h}]",
                h = tier_height
            ),
            container: "mp4".to_string(),
            width: fmt.width,
            height: fmt.height,
            fps: fmt.fps,
            video_codec: fmt.vcodec.clone(),
            audio_codec: if has_audio {
                fmt.acodec.clone()
            } else {
                best_audio_codec.clone()
            },
            audio_bitrate_kbps: best_audio_bitrate,
            estimated_size_bytes: est_size,
            requires_ffmpeg_merge: requires_merge,
        });
    }

    // 3. Audio Only (if any audio stream or progressive stream with audio exists)
    let has_any_audio = best_audio.is_some()
        || raw
            .formats
            .iter()
            .any(|f| is_codec_present(&f.acodec));

    if has_any_audio {
        options.push(DownloadFormatOption {
            id: QualityPresetId::AudioOnly,
            label: QualityPresetId::AudioOnly.label().to_string(),
            kind: "audio".to_string(),
            format_selector: "ba/b".to_string(),
            container: "m4a".to_string(),
            width: None,
            height: None,
            fps: None,
            video_codec: None,
            audio_codec: best_audio_codec,
            audio_bitrate_kbps: best_audio_bitrate,
            estimated_size_bytes: best_audio_size,
            requires_ffmpeg_merge: false,
        });
    }

    let title = raw
        .title
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| "Untitled Media".to_string());

    let uploader = raw
        .uploader
        .or(raw.channel)
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty());

    Ok(DownloadAnalysisResult {
        title,
        uploader,
        duration_sec: raw.duration,
        thumbnail_url,
        platform: final_platform,
        extractor: raw.extractor_key,
        sanitized_url: validated_input.sanitized_url.clone(),
        webpage_url: final_webpage_url,
        formats: options,
        ffmpeg_merge_available,
    })
}

/// Analyzes a public media URL using local `yt-dlp` without shell invocation,
/// ignoring external configs and browser cookies.
pub fn analyze_url(
    raw_url: &str,
    cancel_flag: Option<&AtomicBool>,
) -> Result<DownloadAnalysisResult, DownloaderError> {
    analyze_url_with_binary(raw_url, get_yt_dlp_binary(), cancel_flag)
}

/// Testable entry point allowing explicit injection of `Option<&YtDlpBinary>`
/// (e.g., to test graceful `EngineUnavailable` behavior even when `yt-dlp` is installed locally).
pub fn analyze_url_with_binary(
    raw_url: &str,
    binary: Option<&YtDlpBinary>,
    cancel_flag: Option<&AtomicBool>,
) -> Result<DownloadAnalysisResult, DownloaderError> {
    let validated = validate_and_sanitize_url(raw_url)?;

    let bin = binary.ok_or_else(|| {
        DownloaderError::EngineUnavailable(
            "Mesin yt-dlp belum ditemukan (cek YT_DLP_PATH, folder bin/, atau PATH Windows). Fitur lokal tetap dapat digunakan.".to_string(),
        )
    })?;

    if let Some(flag) = cancel_flag {
        if flag.load(Ordering::Relaxed) {
            return Err(DownloaderError::Cancelled);
        }
    }

    let mut cmd = Command::new(&bin.path);
    cmd.args([
        "--ignore-config",
        "--no-cookies-from-browser",
        "--no-playlist",
        "--dump-single-json",
        "--no-warnings",
        "--socket-timeout",
        "15",
        "--",
        &validated.raw_url,
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    configure_no_window(&mut cmd);

    let mut child = cmd.spawn().map_err(|e| {
        DownloaderError::EngineUnavailable(format!("Failed to launch yt-dlp: {}", e))
    })?;

    let start = Instant::now();
    let timeout = Duration::from_secs(ANALYZE_TIMEOUT_SECS);

    loop {
        if let Some(flag) = cancel_flag {
            if flag.load(Ordering::Relaxed) {
                let _ = child.kill();
                let _ = child.wait();
                return Err(DownloaderError::Cancelled);
            }
        }

        match child.try_wait() {
            Ok(Some(status)) => {
                let output = child.wait_with_output().map_err(|e| {
                    DownloaderError::NetworkError(format!("Failed to read yt-dlp output: {}", e))
                })?;

                if !status.success() {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    return Err(classify_yt_dlp_stderr(&stderr));
                }

                let stdout = String::from_utf8_lossy(&output.stdout);
                let ffmpeg_merge_available = get_ffmpeg_binaries().is_some();
                return parse_yt_dlp_metadata(&stdout, &validated, ffmpeg_merge_available);
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(DownloaderError::Timeout(format!(
                        "Analisis URL melebihi batas waktu {} detik.",
                        ANALYZE_TIMEOUT_SECS
                    )));
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(DownloaderError::NetworkError(format!(
                    "Failed to monitor yt-dlp process: {}",
                    e
                )));
            }
        }
    }
}
