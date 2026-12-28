use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::engines::ffmpeg::{
    get_ffmpeg_binaries, probe_media_with_binary, terminate_process_tree, ActiveProcessRegistry,
    FfmpegBinaries,
};
use crate::files::{resolve_non_colliding_path, validate_output_dir};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const ANALYZE_TIMEOUT_SECS: u64 = 30;
const VERSION_TIMEOUT_SECS: u64 = 20;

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
    #[error("Unsupported media type: {0}")]
    UnsupportedMediaType(String),
    #[error("Network error: {0}")]
    NetworkError(String),
    #[error("Access restricted: {0}")]
    AccessRestricted(String),
    #[error("Login required: {0}")]
    LoginRequired(String),
    #[error("Private content: {0}")]
    PrivateContent(String),
    #[error("Media unavailable: {0}")]
    MediaUnavailable(String),
    #[error("Metadata unavailable: {0}")]
    MetadataUnavailable(String),
    #[error("Rate limited: {0}")]
    RateLimited(String),
    #[error("Extractor error: {0}")]
    ExtractorError(String),
    #[error("Downloader engine unavailable: {0}")]
    EngineUnavailable(String),
    #[error("Invalid output path: {0}")]
    InvalidOutputPath(String),
    #[error("Analysis timed out: {0}")]
    Timeout(String),
    #[error("Metadata parse error: {0}")]
    ParseError(String),
    #[error("Output validation failed: {0}")]
    ValidationFailed(String),
    #[error("Download process failed: {0}")]
    ProcessError(String),
    #[error("Insufficient storage: {0}")]
    InsufficientStorage(String),
    #[error("Operation cancelled")]
    Cancelled,
}

impl DownloaderError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidUrl(_) => "invalid_url",
            Self::UnsupportedPlatform(_) => "unsupported_platform",
            Self::UnsupportedMediaType(_) => "unsupported_media_type",
            Self::NetworkError(_) => "network_error",
            Self::AccessRestricted(_) => "access_restricted",
            Self::LoginRequired(_) => "login_required",
            Self::PrivateContent(_) => "private_content",
            Self::MediaUnavailable(_) => "media_unavailable",
            Self::MetadataUnavailable(_) => "metadata_unavailable",
            Self::RateLimited(_) => "rate_limited",
            Self::ExtractorError(_) => "extractor_error",
            Self::EngineUnavailable(_) => "engine_unavailable",
            Self::InvalidOutputPath(_) => "invalid_output_path",
            Self::Timeout(_) => "timeout",
            Self::ParseError(_) => "parse_error",
            Self::ValidationFailed(_) => "validation_failed",
            Self::ProcessError(_) => "process_error",
            Self::InsufficientStorage(_) => "insufficient_storage",
            Self::Cancelled => "cancelled",
        }
    }

    /// Returns `true` only for transient network/timeout/rate-limit failures where
    /// retaining partial `.part` files enables resumable retry via `--continue`.
    pub fn is_retryable_network_failure(&self) -> bool {
        matches!(
            self,
            Self::NetworkError(_) | Self::Timeout(_) | Self::RateLimited(_)
        )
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_path: Option<String>,
    #[serde(skip_serializing, default)]
    pub thumbnail_candidates: Vec<String>,
    pub default_filename: String,
    pub platform: SupportedPlatform,
    pub extractor: Option<String>,
    pub sanitized_url: String,
    pub webpage_url: String,
    pub formats: Vec<DownloadFormatOption>,
    pub ffmpeg_merge_available: bool,
}

static YT_DLP_CACHE: OnceLock<Option<YtDlpBinary>> = OnceLock::new();
static YT_DLP_CAP_CACHE: OnceLock<YtDlpCapabilityCache> = OnceLock::new();

const YT_DLP_SUCCESS_TTL_SECS: u64 = 300;
const YT_DLP_FAILURE_TTL_SECS: u64 = 30;

#[derive(Debug, Clone)]
struct CachedYtDlpEntry {
    binary: Option<YtDlpBinary>,
    probed_at: Instant,
}

/// Thread-safe, TTL-bounded capability cache with in-flight probe deduplication.
/// Prevents redundant `yt-dlp.exe --version` spawns during UI navigation, concurrent calls,
/// or repeated settings/downloader checks (reducing PyInstaller `--onefile` temp extractions).
pub struct YtDlpCapabilityCache {
    state: std::sync::Mutex<Option<CachedYtDlpEntry>>,
    probe_lock: std::sync::Mutex<()>,
    success_ttl: Duration,
    failure_ttl: Duration,
}

impl YtDlpCapabilityCache {
    pub fn new(success_ttl: Duration, failure_ttl: Duration) -> Self {
        Self {
            state: std::sync::Mutex::new(None),
            probe_lock: std::sync::Mutex::new(()),
            success_ttl,
            failure_ttl,
        }
    }

    pub fn cached_fresh(&self) -> Option<Option<YtDlpBinary>> {
        let guard = self.state.lock().ok()?;
        let entry = guard.as_ref()?;
        let ttl = if entry.binary.is_some() {
            self.success_ttl
        } else {
            self.failure_ttl
        };
        if entry.probed_at.elapsed() < ttl {
            Some(entry.binary.clone())
        } else {
            None
        }
    }

    pub fn invalidate(&self) {
        if let Ok(mut guard) = self.state.lock() {
            *guard = None;
        }
    }

    pub fn get_or_probe_with<F>(&self, force_refresh: bool, probe_fn: F) -> Option<YtDlpBinary>
    where
        F: FnOnce() -> Option<YtDlpBinary>,
    {
        if !force_refresh {
            if let Some(hit) = self.cached_fresh() {
                return hit;
            }
        }

        // Deduplicate concurrent probes so two simultaneous callers never spawn two yt-dlp processes.
        let _probe_guard = self.probe_lock.lock().ok();
        if !force_refresh {
            if let Some(hit) = self.cached_fresh() {
                return hit;
            }
        }

        let probed = probe_fn();
        if let Ok(mut guard) = self.state.lock() {
            *guard = Some(CachedYtDlpEntry {
                binary: probed.clone(),
                probed_at: Instant::now(),
            });
        }
        probed
    }
}

fn global_yt_dlp_cap_cache() -> &'static YtDlpCapabilityCache {
    YT_DLP_CAP_CACHE.get_or_init(|| {
        YtDlpCapabilityCache::new(
            Duration::from_secs(YT_DLP_SUCCESS_TTL_SECS),
            Duration::from_secs(YT_DLP_FAILURE_TTL_SECS),
        )
    })
}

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
        .stderr(Stdio::piped());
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
                let mut stdout_buf = String::new();
                if let Some(mut out) = child.stdout.take() {
                    let _ = std::io::Read::read_to_string(&mut out, &mut stdout_buf);
                }
                let version = stdout_buf.trim().to_string();
                if version.is_empty() {
                    return None;
                }
                return Some(version);
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    terminate_process_tree(child.id());
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(_) => {
                terminate_process_tree(child.id());
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

fn to_clean_absolute_path(path: &Path) -> PathBuf {
    let abs = if let Ok(canon) = fs::canonicalize(path) {
        canon
    } else {
        path.to_path_buf()
    };
    #[cfg(target_os = "windows")]
    {
        let s = abs.to_string_lossy();
        if let Some(stripped) = s.strip_prefix(r"\\?\") {
            return PathBuf::from(stripped);
        }
    }
    abs
}

fn find_in_path_env_with(path_var: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    let path_var = path_var?;
    #[cfg(target_os = "windows")]
    let candidates = ["yt-dlp.exe"];
    #[cfg(not(target_os = "windows"))]
    let candidates = ["yt-dlp"];

    for dir in std::env::split_paths(path_var) {
        // Security hardening: NEVER search relative directories (e.g. "." or empty PATH entries)
        // to prevent CWD binary hijacking on Windows.
        if !dir.is_absolute() {
            continue;
        }
        for name in candidates {
            let candidate = dir.join(name);
            if is_valid_yt_dlp_file(&candidate) {
                return Some(to_clean_absolute_path(&candidate));
            }
        }
    }
    None
}

fn find_in_path_env() -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH");
    find_in_path_env_with(path_var.as_deref())
}

fn find_in_local_bin_dir_with(exe_dir: Option<&Path>) -> Option<PathBuf> {
    let exe_dir = exe_dir?;
    if !exe_dir.is_absolute() {
        return None;
    }
    #[cfg(target_os = "windows")]
    let candidates = [
        exe_dir.join("bin").join("yt-dlp.exe"),
        exe_dir.join("yt-dlp.exe"),
        exe_dir.join("resources").join("sidecars").join("yt-dlp.exe"),
    ];
    #[cfg(not(target_os = "windows"))]
    let candidates = [
        exe_dir.join("bin").join("yt-dlp"),
        exe_dir.join("yt-dlp"),
        exe_dir.join("resources").join("sidecars").join("yt-dlp"),
    ];

    candidates
        .into_iter()
        .find(|p| is_valid_yt_dlp_file(p))
        .map(|p| to_clean_absolute_path(&p))
}

fn find_in_local_bin_dir() -> Option<PathBuf> {
    let exe_path = std::env::current_exe().ok()?;
    find_in_local_bin_dir_with(exe_path.parent())
}

/// Testable resolver with explicit roots enforcing bundled-first priority and strict
/// CWD-hijack prevention (relative `YT_DLP_PATH` and relative `PATH` entries are ignored).
pub fn resolve_yt_dlp_binary_with_roots(
    override_path: Option<&Path>,
    yt_dlp_env: Option<&str>,
    exe_dir: Option<&Path>,
    path_env: Option<&std::ffi::OsStr>,
) -> Option<YtDlpBinary> {
    if let Some(path) = override_path {
        if is_valid_yt_dlp_file(path) {
            let abs = to_clean_absolute_path(path);
            let version = probe_yt_dlp_version(&abs)?;
            return Some(YtDlpBinary {
                path: abs,
                version: Some(version),
                source: "override".to_string(),
            });
        }
        return None;
    }

    if let Some(env_val) = yt_dlp_env {
        let trimmed = env_val.trim();
        if !trimmed.is_empty() {
            let candidate = PathBuf::from(trimmed);
            // Security hardening: reject relative YT_DLP_PATH values to prevent CWD hijacking.
            if candidate.is_absolute() && is_valid_yt_dlp_file(&candidate) {
                let abs = to_clean_absolute_path(&candidate);
                if let Some(version) = probe_yt_dlp_version(&abs) {
                    return Some(YtDlpBinary {
                        path: abs,
                        version: Some(version),
                        source: "YT_DLP_PATH".to_string(),
                    });
                }
            }
        }
    }

    if let Some(local_bin) = find_in_local_bin_dir_with(exe_dir) {
        if let Some(version) = probe_yt_dlp_version(&local_bin) {
            return Some(YtDlpBinary {
                path: local_bin,
                version: Some(version),
                source: "local_bin".to_string(),
            });
        }
    }

    if let Some(path_bin) = find_in_path_env_with(path_env) {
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

/// Resolves `yt-dlp` using explicit override (for tests) or the standard local priority:
/// 1. `YT_DLP_PATH` env var (absolute paths only)
/// 2. `<exe_dir>/bin/yt-dlp.exe` (bundled-first)
/// 3. Validated `PATH` lookup (absolute directories only; never CWD)
pub fn resolve_yt_dlp_binary_with_override(override_path: Option<&Path>) -> Option<YtDlpBinary> {
    let env_val = std::env::var("YT_DLP_PATH").ok();
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let path_env = std::env::var_os("PATH");
    resolve_yt_dlp_binary_with_roots(
        override_path,
        env_val.as_deref(),
        exe_dir.as_deref(),
        path_env.as_deref(),
    )
}

/// Lazy-initialized singleton lookup for local `yt-dlp`.
pub fn get_yt_dlp_binary() -> Option<&'static YtDlpBinary> {
    YT_DLP_CACHE
        .get_or_init(|| resolve_yt_dlp_binary_with_override(None))
        .as_ref()
}

fn find_first_yt_dlp_candidate() -> Option<(PathBuf, &'static str)> {
    if let Ok(env_val) = std::env::var("YT_DLP_PATH") {
        let trimmed = env_val.trim();
        if !trimmed.is_empty() {
            let candidate = PathBuf::from(trimmed);
            if candidate.is_absolute() && is_valid_yt_dlp_file(&candidate) {
                return Some((to_clean_absolute_path(&candidate), "YT_DLP_PATH"));
            }
        }
    }
    if let Some(local_bin) = find_in_local_bin_dir() {
        return Some((local_bin, "local_bin"));
    }
    if let Some(path_bin) = find_in_path_env() {
        return Some((path_bin, "PATH"));
    }
    None
}

/// Passive filesystem lookup for `yt-dlp` that NEVER spawns `yt-dlp.exe`.
/// Enforces the exact same bundled-first, CWD-safe priority as `resolve_yt_dlp_binary_with_override`.
pub fn resolve_yt_dlp_passive() -> Option<YtDlpBinary> {
    let (path, source) = find_first_yt_dlp_candidate()?;
    Some(YtDlpBinary {
        path,
        version: None,
        source: source.to_string(),
    })
}

/// Resolves `yt-dlp` for actual Analyze/Download execution without triggering a redundant
/// `--version` pre-probe (eliminating back-to-back PyInstaller `--onefile` temp extractions).
pub fn get_yt_dlp_binary_for_execution() -> Option<YtDlpBinary> {
    if let Some(Some(cached)) = global_yt_dlp_cap_cache().cached_fresh() {
        return Some(cached);
    }
    resolve_yt_dlp_passive()
}

/// Reports current downloader engine readiness passively (0 `yt-dlp.exe` spawns).
/// Uses any fresh cached probe result if available; otherwise checks binary presence on disk
/// so opening Settings or Downloader never spawns `yt-dlp.exe --version`.
pub fn get_downloader_capabilities() -> DownloaderCapabilities {
    let ffmpeg_merge_available = get_ffmpeg_binaries().is_some();
    if let Some(cached) = global_yt_dlp_cap_cache().cached_fresh() {
        return build_downloader_capabilities(cached.as_ref(), ffmpeg_merge_available, true);
    }
    let passive = resolve_yt_dlp_passive();
    build_downloader_capabilities(passive.as_ref(), ffmpeg_merge_available, false)
}

/// Explicitly probes `yt-dlp.exe --version` with in-flight deduplication and TTL caching.
/// Intended ONLY for explicit user-triggered "Refresh engine status" actions.
pub fn refresh_downloader_capabilities() -> DownloaderCapabilities {
    let ffmpeg_merge_available = get_ffmpeg_binaries().is_some();
    let probed = global_yt_dlp_cap_cache()
        .get_or_probe_with(true, || resolve_yt_dlp_binary_with_override(None));
    build_downloader_capabilities(probed.as_ref(), ffmpeg_merge_available, true)
}

fn build_downloader_capabilities(
    bin: Option<&YtDlpBinary>,
    ffmpeg_merge_available: bool,
    was_probed: bool,
) -> DownloaderCapabilities {
    match bin {
        Some(bin) => {
            let merge_note = if ffmpeg_merge_available {
                "FFmpeg merge ready"
            } else {
                "FFmpeg unavailable (progressive formats only)"
            };
            let readiness = if was_probed {
                "verified"
            } else {
                "ready (lazy-initialized on demand)"
            };
            DownloaderCapabilities {
                available: true,
                binary_path: Some(bin.path.display().to_string()),
                version: bin.version.clone(),
                source: Some(bin.source.clone()),
                ffmpeg_merge_available,
                notes: format!(
                    "Local yt-dlp {} via {} ({}). Offline local tools remain independent.",
                    readiness, bin.source, merge_note
                ),
            }
        }
        None => {
            if let Some((candidate_path, source)) = find_first_yt_dlp_candidate() {
                DownloaderCapabilities {
                    available: false,
                    binary_path: Some(candidate_path.display().to_string()),
                    version: None,
                    source: Some(source.to_string()),
                    ffmpeg_merge_available,
                    notes: format!(
                        "yt-dlp binary found via {} ({}), but failed to execute (possibly blocked by antivirus/security software). Offline local tools remain independent.",
                        source,
                        candidate_path.display()
                    ),
                }
            } else {
                DownloaderCapabilities {
                    available: false,
                    binary_path: None,
                    version: None,
                    source: None,
                    ffmpeg_merge_available,
                    notes: "yt-dlp not found via YT_DLP_PATH, local bin/, or PATH. Image, Video, Audio, and PDF tools remain available offline.".to_string(),
                }
            }
        }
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

/// Classifies `yt-dlp` stderr text into a structured, user-friendly English `DownloaderError`
/// without leaking raw cookies or credentials.
pub fn classify_yt_dlp_stderr(stderr: &str) -> DownloaderError {
    let lower = stderr.to_ascii_lowercase();

    if lower.contains("http error 429")
        || lower.contains("too many requests")
        || lower.contains("rate-limit")
        || lower.contains("rate limit")
        || lower.contains("ratelimit")
    {
        return DownloaderError::RateLimited(
            "Requests are temporarily rate-limited by the platform (HTTP 429). Please wait a moment and try again.".to_string(),
        );
    }

    if lower.contains("no video formats found")
        || lower.contains("no video in this")
        || lower.contains("there is no video")
        || (lower.contains("tiktok") && lower.contains("/photo/"))
    {
        return DownloaderError::UnsupportedMediaType(
            "Photo posts and image slideshows are not supported for this link. JettKit Downloader currently supports public video and audio streams only.".to_string(),
        );
    }

    if lower.contains("private video")
        || lower.contains("this video is private")
        || lower.contains("account is private")
        || lower.contains("private account")
        || lower.contains("members-only")
    {
        return DownloaderError::PrivateContent(
            "This content is private or restricted to specific accounts and cannot be downloaded.".to_string(),
        );
    }

    if lower.contains("sign in to confirm")
        || lower.contains("login required")
        || lower.contains("requires authentication")
        || lower.contains("cookies")
        || lower.contains("http error 401")
    {
        return DownloaderError::LoginRequired(
            "This platform requires additional access or login to retrieve this media. JettKit does not read browser cookies or private accounts.".to_string(),
        );
    }

    if lower.contains("age-restricted")
        || lower.contains("confirm your age")
        || lower.contains("not available in your country")
        || lower.contains("geo-restricted")
        || lower.contains("http error 403")
    {
        return DownloaderError::AccessRestricted(
            "This media is restricted by region, age, or platform access policy.".to_string(),
        );
    }

    if lower.contains("no space left on device")
        || lower.contains("not enough space")
        || lower.contains("disk full")
        || lower.contains("os error 112")
        || lower.contains("winerror 112")
        || lower.contains("errno 28")
    {
        return DownloaderError::InsufficientStorage(
            "Not enough free disk space in the destination folder to complete the download. Free up space and try again.".to_string(),
        );
    }

    if lower.contains("unable to resolve")
        || lower.contains("getaddrinfo failed")
        || lower.contains("temporary failure in name resolution")
        || lower.contains("timed out")
        || lower.contains("connection refused")
        || lower.contains("connection reset")
        || lower.contains("connection aborted")
        || lower.contains("connection broken")
        || lower.contains("remote end closed connection")
        || lower.contains("incomplete read")
        || lower.contains("incompleteread")
        || lower.contains("unexpected eof")
        || lower.contains("eof occurred in violation of protocol")
        || lower.contains("broken pipe")
        || lower.contains("did not get any data blocks")
        || lower.contains("giving up after")
        || lower.contains("unable to download video data")
        || lower.contains("unable to download webpage")
        || lower.contains("chunkedencodingerror")
        || lower.contains("winerror 10054")
        || lower.contains("winerror 10053")
        || lower.contains("network is unreachable")
        || lower.contains("failed to establish a new connection")
        || lower.contains("http error 502")
        || lower.contains("http error 503")
        || lower.contains("http error 504")
    {
        return DownloaderError::NetworkError(
            "Could not connect to the source server (connection interrupted, DNS failure, or timeout). Partial files are kept so you can retry.".to_string(),
        );
    }

    if lower.contains("unsupported url") {
        return DownloaderError::UnsupportedPlatform(
            "This URL is not supported by the public platform extractor.".to_string(),
        );
    }

    if lower.contains("video unavailable")
        || lower.contains("http error 404")
        || lower.contains("does not exist")
        || lower.contains("has been removed")
        || lower.contains("post isn't available")
        || lower.contains("page isn't available")
        || lower.contains("content isn't available")
        || lower.contains("this video is unavailable")
    {
        return DownloaderError::MediaUnavailable(
            "This media is unavailable, has been removed, or the link could not be found.".to_string(),
        );
    }

    if lower.contains("not a valid url") {
        return DownloaderError::InvalidUrl("The URL format is not valid.".to_string());
    }

    if lower.contains("ffmpeg is not installed")
        || lower.contains("ffmpeg not found")
        || lower.contains("ffprobe not found")
        || lower.contains("cannot find ffmpeg")
        || lower.contains("ffmpeg location")
        || (lower.contains("merging of multiple formats") && lower.contains("ffmpeg"))
    {
        return DownloaderError::EngineUnavailable(
            "Local FFmpeg was not found or could not be accessed by yt-dlp to merge video/audio streams.".to_string(),
        );
    }

    if lower.contains("postprocessing:")
        || lower.contains("error: postprocessing")
        || lower.contains("ffmpeg exited with")
        || lower.contains("conversion failed")
    {
        let snippet = summarize_yt_dlp_stderr(stderr);
        return DownloaderError::ProcessError(format!(
            "FFmpeg merge or conversion failed: {}",
            snippet
        ));
    }

    if lower.contains("requested format is not available")
        || lower.contains("requested format not available")
    {
        return DownloaderError::MediaUnavailable(
            "The selected quality or format is not available for this link. Try choosing Best Available.".to_string(),
        );
    }

    if lower.contains("empty media response") {
        return DownloaderError::MetadataUnavailable(
            "Media metadata could not be retrieved from the platform. Public unauthenticated access may be restricted for this post.".to_string(),
        );
    }

    if lower.contains("unable to extract")
        || lower.contains("extractor error")
        || lower.contains("please report this issue")
    {
        return DownloaderError::ExtractorError(
            "Could not extract media metadata from this platform link.".to_string(),
        );
    }

    let snippet = summarize_yt_dlp_stderr(stderr);
    DownloaderError::ProcessError(format!("yt-dlp failed to process media: {}", snippet))
}

/// Sanitizes a `yt-dlp` stderr snippet so sensitive headers (`Authorization`, `Cookie`,
/// `Set-Cookie`, `Proxy-Authorization`), URL userinfo (`user:pass@`), and sensitive query
/// parameters are never leaked to UI errors or logs.
pub fn sanitize_stderr_snippet(raw: &str) -> String {
    let mut sanitized = raw.replace(['\r', '\n'], " ");

    // Redact sensitive HTTP header values if echoed in stderr
    for header in [
        "authorization:",
        "proxy-authorization:",
        "set-cookie:",
        "cookie:",
    ] {
        let lower = sanitized.to_ascii_lowercase();
        if let Some(idx) = lower.find(header) {
            let prefix_end = idx + header.len();
            sanitized.truncate(prefix_end);
            sanitized.push_str(" [redacted]");
        }
    }

    // Redact URL userinfo (scheme://user:pass@host) and sensitive query strings in embedded URLs
    let tokens: Vec<String> = sanitized
        .split_whitespace()
        .map(|tok| {
            let trimmed_tok = tok.trim_matches(|c| matches!(c, '\'' | '"' | '(' | ')' | '[' | ']' | '<' | '>' | ',' | ';'));
            let lower_tok = trimmed_tok.to_ascii_lowercase();
            if lower_tok.starts_with("http://") || lower_tok.starts_with("https://") {
                let mut url_clean = trimmed_tok.to_string();
                if let Some(scheme_pos) = url_clean.find("://") {
                    let after_scheme = scheme_pos + 3;
                    let path_start = url_clean[after_scheme..]
                        .find('/')
                        .map(|p| after_scheme + p)
                        .unwrap_or(url_clean.len());
                    if let Some(at_rel) = url_clean[after_scheme..path_start].rfind('@') {
                        let at_abs = after_scheme + at_rel;
                        url_clean = format!(
                            "{}[redacted]@{}",
                            &url_clean[..after_scheme],
                            &url_clean[at_abs + 1..]
                        );
                    }
                }
                if let Some(q_idx) = url_clean.find('?') {
                    let query = &url_clean[q_idx + 1..];
                    let has_sensitive = query.split('&').any(|pair| {
                        let key = pair.split('=').next().unwrap_or("");
                        is_sensitive_query_key(key)
                    });
                    if has_sensitive {
                        url_clean.truncate(q_idx);
                        url_clean.push_str("?[redacted]");
                    }
                }
                tok.replace(trimmed_tok, &url_clean)
            } else {
                tok.to_string()
            }
        })
        .collect();
    sanitized = tokens.join(" ");

    if sanitized.chars().count() > 240 {
        let truncated: String = sanitized.chars().take(240).collect();
        format!("{}...", truncated.trim_end())
    } else {
        sanitized
    }
}

fn summarize_yt_dlp_stderr(stderr: &str) -> String {
    let preferred = stderr
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .rev()
        .find(|line| line.to_ascii_lowercase().contains("error:"))
        .or_else(|| {
            stderr
                .lines()
                .map(str::trim)
                .rev()
                .find(|line| !line.is_empty())
        })
        .unwrap_or("Unknown yt-dlp error");

    sanitize_stderr_snippet(preferred)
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
struct RawYtDlpThumbnail {
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    width: Option<u32>,
    #[serde(default)]
    height: Option<u32>,
    #[serde(default)]
    preference: Option<i32>,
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
    thumbnails: Vec<RawYtDlpThumbnail>,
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

fn map_resolution_to_preset(width: Option<u32>, height: u32) -> Option<QualityPresetId> {
    // Use the shorter dimension for vertical videos (Shorts, TikTok, Reels) so 1080x1920 -> 1080p.
    let effective = match width {
        Some(w) if w > 0 => w.min(height),
        _ => height,
    };
    match effective {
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

    let thumbnail_url = raw.thumbnail.as_deref().and_then(|t| {
        let trimmed = t.trim();
        if trimmed.starts_with("https://") && !trimmed.chars().any(|c| c.is_whitespace()) {
            Some(trimmed.to_string())
        } else {
            None
        }
    });

    // Build ordered, deduplicated HTTPS thumbnail candidates (preferring ~480-1280px wide)
    let mut ranked_thumbs: Vec<(i64, String)> = Vec::new();
    for thumb in &raw.thumbnails {
        let Some(ref u) = thumb.url else { continue };
        let trimmed = u.trim();
        if !trimmed.starts_with("https://") || trimmed.chars().any(|c| c.is_whitespace()) {
            continue;
        }
        let w = thumb.width.unwrap_or(0) as i64;
        let h = thumb.height.unwrap_or(0) as i64;
        let pref = thumb.preference.unwrap_or(0) as i64;
        let size_score = if (480..=1280).contains(&w) {
            1000 + w
        } else if w > 1280 {
            900 - (w - 1280).min(400)
        } else if w > 0 {
            w
        } else if h > 0 {
            h
        } else {
            200
        };
        // Prefer JPEG/WebP/PNG over unknown extensions
        let lower = trimmed.to_ascii_lowercase();
        let ext_bonus = if lower.contains(".jpg") || lower.contains(".jpeg") || lower.contains(".webp") || lower.contains(".png") {
            100
        } else {
            0
        };
        ranked_thumbs.push((size_score + ext_bonus + pref * 10, trimmed.to_string()));
    }
    ranked_thumbs.sort_by(|a, b| b.0.cmp(&a.0));

    let mut thumbnail_candidates: Vec<String> = Vec::new();
    let mut seen_thumbs: HashSet<String> = HashSet::new();
    if let Some(ref primary) = thumbnail_url {
        if seen_thumbs.insert(primary.clone()) {
            thumbnail_candidates.push(primary.clone());
        }
    }
    for (_, u) in ranked_thumbs {
        if seen_thumbs.insert(u.clone()) {
            thumbnail_candidates.push(u);
        }
        if thumbnail_candidates.len() >= 6 {
            break;
        }
    }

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

        if let Some(preset) = map_resolution_to_preset(fmt.width, height) {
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

    let default_filename = resolve_download_filename_stem(None, Some(&title), None);

    let uploader = raw
        .uploader
        .or(raw.channel)
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty());

    if options.is_empty() {
        return Err(DownloaderError::UnsupportedMediaType(
            "No downloadable video or audio streams were found for this link.".to_string(),
        ));
    }

    Ok(DownloadAnalysisResult {
        title,
        uploader,
        duration_sec: raw.duration,
        thumbnail_url,
        thumbnail_path: None,
        thumbnail_candidates,
        default_filename,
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
    let bin = get_yt_dlp_binary_for_execution();
    analyze_url_with_binary_and_progress(raw_url, bin.as_ref(), cancel_flag, |_, _| {})
}

/// Analyzes a public media URL and reports real backend stages (`validating`,
/// `retrieving`, `checking_formats`) via `on_stage`.
pub fn analyze_url_with_progress<F>(
    raw_url: &str,
    cancel_flag: Option<&AtomicBool>,
    on_stage: F,
) -> Result<DownloadAnalysisResult, DownloaderError>
where
    F: FnMut(&'static str, &'static str),
{
    let bin = get_yt_dlp_binary_for_execution();
    analyze_url_with_binary_and_progress(raw_url, bin.as_ref(), cancel_flag, on_stage)
}

/// Testable entry point allowing explicit injection of `Option<&YtDlpBinary>`.
pub fn analyze_url_with_binary(
    raw_url: &str,
    binary: Option<&YtDlpBinary>,
    cancel_flag: Option<&AtomicBool>,
) -> Result<DownloadAnalysisResult, DownloaderError> {
    analyze_url_with_binary_and_progress(raw_url, binary, cancel_flag, |_, _| {})
}

/// Testable entry point with real stage reporting.
pub fn analyze_url_with_binary_and_progress<F>(
    raw_url: &str,
    binary: Option<&YtDlpBinary>,
    cancel_flag: Option<&AtomicBool>,
    mut on_stage: F,
) -> Result<DownloadAnalysisResult, DownloaderError>
where
    F: FnMut(&'static str, &'static str),
{
    on_stage("validating", "Analyzing link...");
    let validated = validate_and_sanitize_url(raw_url)?;

    // Reject obvious photo-only URLs early where yt-dlp cannot extract video/audio
    if validated.platform == SupportedPlatform::Tiktok
        && validated.raw_url.to_ascii_lowercase().contains("/photo/")
    {
        return Err(DownloaderError::UnsupportedMediaType(
            "Photo posts and image slideshows are not supported for this link. JettKit Downloader currently supports public video and audio streams only.".to_string(),
        ));
    }

    let bin = binary.ok_or_else(|| {
        DownloaderError::EngineUnavailable(
            "yt-dlp engine not found (check YT_DLP_PATH, local bin/, or Windows PATH). Local studios remain available offline.".to_string(),
        )
    })?;

    if let Some(flag) = cancel_flag {
        if flag.load(Ordering::Relaxed) {
            return Err(DownloaderError::Cancelled);
        }
    }

    on_stage("retrieving", "Retrieving media information...");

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

    // Drain stdout and stderr concurrently to avoid OS pipe-buffer deadlock
    // (YouTube --dump-single-json easily exceeds the 4 KB Windows pipe buffer).
    let stdout_handle = child.stdout.take().map(|mut out| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = std::io::Read::read_to_end(&mut out, &mut buf);
            buf
        })
    });
    let stderr_handle = child.stderr.take().map(|mut err| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = std::io::Read::read_to_end(&mut err, &mut buf);
            buf
        })
    });

    let start = Instant::now();
    let timeout = Duration::from_secs(ANALYZE_TIMEOUT_SECS);

    loop {
        if let Some(flag) = cancel_flag {
            if flag.load(Ordering::Relaxed) {
                terminate_process_tree(child.id());
                let _ = child.kill();
                let _ = child.wait();
                return Err(DownloaderError::Cancelled);
            }
        }

        match child.try_wait() {
            Ok(Some(status)) => {
                let stdout_bytes = stdout_handle
                    .and_then(|h| h.join().ok())
                    .unwrap_or_default();
                let stderr_bytes = stderr_handle
                    .and_then(|h| h.join().ok())
                    .unwrap_or_default();

                if let Some(flag) = cancel_flag {
                    if flag.load(Ordering::Relaxed) {
                        return Err(DownloaderError::Cancelled);
                    }
                }

                if !status.success() {
                    let stderr = String::from_utf8_lossy(&stderr_bytes);
                    return Err(classify_yt_dlp_stderr(&stderr));
                }

                on_stage("checking_formats", "Checking available formats...");
                let stdout = String::from_utf8_lossy(&stdout_bytes);
                let ffmpeg_merge_available = get_ffmpeg_binaries().is_some();
                return parse_yt_dlp_metadata(&stdout, &validated, ffmpeg_merge_available);
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    terminate_process_tree(child.id());
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(DownloaderError::Timeout(format!(
                        "Link analysis timed out after {} seconds. Please check your connection and try again.",
                        ANALYZE_TIMEOUT_SECS
                    )));
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                terminate_process_tree(child.id());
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

// ============================================================================
// Milestone 5.2 — Media Download Engine, FFmpeg Merge, Progress & Cancellation
// ============================================================================

const PROGRESS_THROTTLE_MS: u64 = 150;
const DOWNLOAD_PROGRESS_PREFIX: &str = "JETTKIT_DL|";
const POSTPROCESS_PROGRESS_PREFIX: &str = "JETTKIT_PP|";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadMediaMode {
    Video,
    AudioOnly,
}

impl Default for DownloadMediaMode {
    fn default() -> Self {
        Self::Video
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioOutputFormat {
    Mp3,
    M4a,
    Opus,
}

impl Default for AudioOutputFormat {
    fn default() -> Self {
        Self::Mp3
    }
}

impl AudioOutputFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Mp3 => "mp3",
            Self::M4a => "m4a",
            Self::Opus => "opus",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadStage {
    Preparing,
    Downloading,
    Merging,
    Validating,
    Completed,
}

impl DownloadStage {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Preparing => "Preparing download",
            Self::Downloading => "Downloading media",
            Self::Merging => "Merging streams",
            Self::Validating => "Validating output",
            Self::Completed => "Completed",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadMediaOptions {
    pub url: String,
    pub output_dir: PathBuf,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub mode: DownloadMediaMode,
    #[serde(default = "default_quality_preset")]
    pub quality: QualityPresetId,
    #[serde(default)]
    pub audio_format: AudioOutputFormat,
    #[serde(default)]
    pub custom_filename: Option<String>,
    #[serde(default)]
    pub estimated_bytes: Option<u64>,
}

fn default_quality_preset() -> QualityPresetId {
    QualityPresetId::BestAvailable
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgressUpdate {
    pub stage: DownloadStage,
    pub stage_label: String,
    pub progress: Option<u8>,
    pub downloaded_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub speed_bytes_per_sec: Option<f64>,
    pub eta_sec: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadMediaResult {
    pub output_path: PathBuf,
    pub file_name: String,
    pub size_bytes: u64,
    pub duration_sec: Option<f64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub sanitized_url: String,
    pub platform: SupportedPlatform,
    pub elapsed_ms: u64,
}

fn is_windows_reserved_device_name(stem: &str) -> bool {
    let base = stem.split('.').next().unwrap_or(stem).trim();
    let upper = base.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

/// Sanitizes a media title or user-supplied custom filename stem so it is safe on Windows,
/// preserves Unicode characters cleanly, prevents path traversal, caps length, and guards
/// against Windows reserved device names (including `CON.mp4` / `NUL.txt`).
pub fn sanitize_custom_filename(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "download".to_string();
    }

    // Prevent path traversal: if input looks like a filesystem path (drive prefix, leading slash,
    // or parent-dir traversal), take only the final path segment; otherwise preserve full media
    // titles that contain slashes (e.g., "10/10 Review" or "Fast / Guide").
    let looks_like_path = trimmed.starts_with('/')
        || trimmed.starts_with('\\')
        || trimmed.contains("../")
        || trimmed.contains("..\\")
        || (trimmed.len() >= 3
            && trimmed.as_bytes()[0].is_ascii_alphabetic()
            && trimmed.as_bytes()[1] == b':'
            && matches!(trimmed.as_bytes()[2], b'\\' | b'/'));
    let leaf = if looks_like_path {
        trimmed
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(trimmed)
            .trim()
    } else {
        trimmed
    };

    // Strip control characters and Unicode bidi/zero-width overrides; replace Windows-forbidden chars
    let mut cleaned = String::with_capacity(leaf.len());
    let mut prev_space = false;
    for c in leaf.chars() {
        if c.is_control()
            || matches!(
                c,
                '\u{200B}'
                    | '\u{200C}'
                    | '\u{200D}'
                    | '\u{FEFF}'
                    | '\u{202A}'..='\u{202E}'
                    | '\u{2066}'..='\u{2069}'
            )
        {
            continue;
        }
        let mapped = match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => ' ',
            _ if c.is_whitespace() => ' ',
            _ => c,
        };
        if mapped == ' ' {
            if !prev_space {
                cleaned.push(' ');
                prev_space = true;
            }
        } else {
            cleaned.push(mapped);
            prev_space = false;
        }
    }

    while cleaned.contains("..") {
        cleaned = cleaned.replace("..", ".");
    }
    let cleaned = cleaned.trim().trim_matches(['.', ' ']).to_string();

    if cleaned.is_empty() {
        return "download".to_string();
    }

    // Enforce safe max stem length (120 Unicode scalar values)
    let mut truncated: String = cleaned.chars().take(120).collect();
    truncated = truncated.trim().trim_end_matches(['.', ' ']).to_string();
    if truncated.is_empty() {
        return "download".to_string();
    }

    if is_windows_reserved_device_name(&truncated) {
        format!("{}_file", truncated)
    } else {
        truncated
    }
}

/// Resolves the final output filename stem for a download:
/// 1. Preserves non-empty `custom_filename` if provided by the user.
/// 2. Falls back to the actual `media_title` (sanitized for Windows).
/// 3. Falls back to `"download"` only if neither is usable.
pub fn resolve_download_filename_stem(
    custom_filename: Option<&str>,
    media_title: Option<&str>,
    target_ext: Option<&str>,
) -> String {
    let strip_matching_ext = |input: &str| -> String {
        let trimmed = input.trim();
        if let Some(ext) = target_ext {
            let clean_ext = ext.trim().trim_start_matches('.').to_ascii_lowercase();
            if !clean_ext.is_empty() {
                let suffix = format!(".{}", clean_ext);
                if trimmed.to_ascii_lowercase().ends_with(&suffix)
                    && trimmed.len() > suffix.len()
                {
                    return trimmed[..trimmed.len() - suffix.len()].to_string();
                }
            }
        }
        trimmed.to_string()
    };

    if let Some(custom) = custom_filename.map(str::trim).filter(|s| !s.is_empty()) {
        let stripped = strip_matching_ext(custom);
        return sanitize_custom_filename(&stripped);
    }
    if let Some(title) = media_title.map(str::trim).filter(|s| !s.is_empty()) {
        let stripped = strip_matching_ext(title);
        return sanitize_custom_filename(&stripped);
    }
    "download".to_string()
}

/// Builds the `yt-dlp` format selector string for the requested mode and quality.
/// Video defaults to MP4 (H.264 + AAC when available) and falls back cleanly.
pub fn build_format_selector(
    mode: DownloadMediaMode,
    quality: QualityPresetId,
    ffmpeg_available: bool,
) -> String {
    match mode {
        DownloadMediaMode::AudioOnly => "ba/b".to_string(),
        DownloadMediaMode::Video => {
            if let Some(h) = quality.target_height() {
                if ffmpeg_available {
                    format!(
                        "bv*[height<={h}][vcodec^=avc1]+ba[acodec^=mp4a]/bv*[width<={h}][vcodec^=avc1]+ba[acodec^=mp4a]/bv*[height<={h}][ext=mp4]+ba[ext=m4a]/bv*[width<={h}][ext=mp4]+ba[ext=m4a]/bv*[height<={h}]+ba/bv*[width<={h}]+ba/b[height<={h}][ext=mp4]/b[width<={h}][ext=mp4]/b[height<={h}]/b[width<={h}]"
                    )
                } else {
                    format!("b[height<={h}][ext=mp4]/b[width<={h}][ext=mp4]/b[height<={h}]/b[width<={h}]")
                }
            } else if ffmpeg_available {
                "bv*[vcodec^=avc1]+ba[acodec^=mp4a]/bv*[ext=mp4]+ba[ext=m4a]/bv*+ba/b[ext=mp4]/b"
                    .to_string()
            } else {
                "b[ext=mp4]/b".to_string()
            }
        }
    }
}

/// Builds the exact `yt-dlp` argument vector (no shell, no user-controlled raw flags,
/// no browser cookies, reusing Phase 3 FFmpeg via `--ffmpeg-location`).
pub fn build_download_args(
    validated_url: &ValidatedUrl,
    options: &DownloadMediaOptions,
    temp_dir: &Path,
    ffmpeg_bins: Option<&FfmpegBinaries>,
) -> Result<Vec<String>, DownloaderError> {
    let ffmpeg_available = ffmpeg_bins.is_some();
    if options.mode == DownloadMediaMode::AudioOnly && !ffmpeg_available {
        return Err(DownloaderError::EngineUnavailable(
            "Local FFmpeg not found for audio extraction (MP3/M4A/Opus).".to_string(),
        ));
    }

    let output_template = temp_dir.join("media.%(ext)s");
    let format_selector = build_format_selector(options.mode, options.quality, ffmpeg_available);

    let mut args = vec![
        "--ignore-config".to_string(),
        "--no-cookies-from-browser".to_string(),
        "--no-playlist".to_string(),
        "--no-warnings".to_string(),
        "--continue".to_string(),
        "--newline".to_string(),
        "--socket-timeout".to_string(),
        "15".to_string(),
        "--retries".to_string(),
        "3".to_string(),
        "--fragment-retries".to_string(),
        "3".to_string(),
        "--progress-template".to_string(),
        format!(
            "download:{}%(progress.status)s|%(progress._percent_str)s|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s",
            DOWNLOAD_PROGRESS_PREFIX
        ),
        "--progress-template".to_string(),
        format!(
            "postprocess:{}%(progress.status)s|%(progress.postprocessor)s",
            POSTPROCESS_PROGRESS_PREFIX
        ),
        "-f".to_string(),
        format_selector,
        "-o".to_string(),
        output_template.display().to_string(),
    ];

    if let Some(bins) = ffmpeg_bins {
        if let Some(ffmpeg_dir) = bins.ffmpeg_path.parent() {
            args.push("--ffmpeg-location".to_string());
            args.push(ffmpeg_dir.display().to_string());
        }
    }

    match options.mode {
        DownloadMediaMode::Video => {
            if ffmpeg_available {
                args.push("--merge-output-format".to_string());
                args.push("mp4".to_string());
            }
        }
        DownloadMediaMode::AudioOnly => {
            args.push("-x".to_string());
            args.push("--audio-format".to_string());
            args.push(options.audio_format.as_str().to_string());
            args.push("--audio-quality".to_string());
            args.push("0".to_string());
        }
    }

    args.push("--".to_string());
    args.push(validated_url.raw_url.clone());

    Ok(args)
}

fn parse_optional_u64(raw: &str) -> Option<u64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("NA") || trimmed.eq_ignore_ascii_case("none")
    {
        return None;
    }
    trimmed.parse::<f64>().ok().and_then(|v| {
        if v.is_finite() && v >= 0.0 {
            Some(v.round() as u64)
        } else {
            None
        }
    })
}

fn parse_optional_f64(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("NA") || trimmed.eq_ignore_ascii_case("none")
    {
        return None;
    }
    trimmed.parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0)
}

fn parse_optional_u32(raw: &str) -> Option<u32> {
    parse_optional_f64(raw).map(|v| v.round() as u32)
}

fn parse_percent_str(raw: &str) -> Option<u8> {
    let cleaned = raw.trim().trim_end_matches('%').trim();
    let val = cleaned.parse::<f64>().ok()?;
    if !val.is_finite() {
        return None;
    }
    Some(val.clamp(0.0, 100.0).round() as u8)
}

/// Parses a single stdout line from `yt-dlp` into a structured `DownloadProgressUpdate`.
/// Supports JettKit's structured `--progress-template` lines as well as standard `[Merger]` /
/// `[ExtractAudio]` stage markers.
pub fn parse_yt_dlp_progress_line(line: &str) -> Option<DownloadProgressUpdate> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some(rest) = trimmed.strip_prefix(DOWNLOAD_PROGRESS_PREFIX) {
        let parts: Vec<&str> = rest.split('|').collect();
        if parts.len() >= 7 {
            let status = parts[0].trim();
            let pct = parse_percent_str(parts[1]);
            let downloaded = parse_optional_u64(parts[2]);
            let total = parse_optional_u64(parts[3]).or_else(|| parse_optional_u64(parts[4]));
            let speed = parse_optional_f64(parts[5]);
            let eta = parse_optional_u32(parts[6]);

            let computed_pct = pct.or_else(|| match (downloaded, total) {
                (Some(d), Some(t)) if t > 0 => {
                    Some(((d as f64 / t as f64) * 100.0).clamp(0.0, 100.0).round() as u8)
                }
                _ => None,
            });

            if status.eq_ignore_ascii_case("finished") {
                return Some(DownloadProgressUpdate {
                    stage: DownloadStage::Downloading,
                    stage_label: "Download finished, preparing merge".to_string(),
                    progress: Some(95),
                    downloaded_bytes: downloaded.or(total),
                    total_bytes: total.or(downloaded),
                    speed_bytes_per_sec: speed,
                    eta_sec: Some(0),
                });
            }

            // Scale download progress into 0..=92 so merging (95%) and validating (98%) have clear headroom
            let scaled_pct = computed_pct.map(|p| ((p as f64) * 0.92).round() as u8);
            return Some(DownloadProgressUpdate {
                stage: DownloadStage::Downloading,
                stage_label: DownloadStage::Downloading.label().to_string(),
                progress: scaled_pct,
                downloaded_bytes: downloaded,
                total_bytes: total,
                speed_bytes_per_sec: speed,
                eta_sec: eta,
            });
        }
    }

    if let Some(rest) = trimmed.strip_prefix(POSTPROCESS_PROGRESS_PREFIX) {
        let parts: Vec<&str> = rest.split('|').collect();
        let status = parts.first().copied().unwrap_or("").trim();
        let stage_label = if status.eq_ignore_ascii_case("finished") {
            "Merge completed".to_string()
        } else {
            DownloadStage::Merging.label().to_string()
        };
        return Some(DownloadProgressUpdate {
            stage: DownloadStage::Merging,
            stage_label,
            progress: Some(96),
            downloaded_bytes: None,
            total_bytes: None,
            speed_bytes_per_sec: None,
            eta_sec: Some(0),
        });
    }

    if trimmed.starts_with("[Merger]")
        || trimmed.starts_with("[ExtractAudio]")
        || trimmed.starts_with("[Fixup")
    {
        return Some(DownloadProgressUpdate {
            stage: DownloadStage::Merging,
            stage_label: DownloadStage::Merging.label().to_string(),
            progress: Some(95),
            downloaded_bytes: None,
            total_bytes: None,
            speed_bytes_per_sec: None,
            eta_sec: Some(0),
        });
    }

    None
}

const TEMP_DIR_PREFIX: &str = ".jettkit-dl-tmp-";
const RESUME_METADATA_FILE: &str = ".jettkit-resume.json";
const RESUME_METADATA_VERSION: u32 = 1;
pub const DEFAULT_PARTIAL_TTL_SECS: u64 = 24 * 60 * 60; // 24 hours
const MIN_FREE_SPACE_HEADROOM_BYTES: u64 = 20 * 1024 * 1024; // 20 MiB

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DownloadResumeMetadata {
    pub version: u32,
    pub job_id: String,
    pub source_hash: String,
    pub sanitized_source: String,
    pub mode: DownloadMediaMode,
    pub quality: QualityPresetId,
    pub audio_format: AudioOutputFormat,
    pub output_dir_hash: String,
    pub created_at_epoch_secs: u64,
    pub updated_at_epoch_secs: u64,
}

fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Deterministic 64-bit FNV-1a hex hash for resume signature validation without extra dependencies.
fn fnv1a_hash_hex(input: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in input.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{:016x}", hash)
}

fn normalized_dir_hash(dir: &Path) -> String {
    let canonical = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    fnv1a_hash_hex(&canonical.to_string_lossy().to_ascii_lowercase())
}

pub fn build_resume_metadata(
    job_id: &str,
    validated: &ValidatedUrl,
    options: &DownloadMediaOptions,
    output_dir: &Path,
) -> DownloadResumeMetadata {
    let now = now_epoch_secs();
    // Never persist raw URLs with tokens/cookies; hash and store only the sanitized URL.
    let source_hash = fnv1a_hash_hex(&validated.sanitized_url);
    DownloadResumeMetadata {
        version: RESUME_METADATA_VERSION,
        job_id: job_id.to_string(),
        source_hash,
        sanitized_source: validated.sanitized_url.clone(),
        mode: options.mode,
        quality: options.quality,
        audio_format: options.audio_format,
        output_dir_hash: normalized_dir_hash(output_dir),
        created_at_epoch_secs: now,
        updated_at_epoch_secs: now,
    }
}

fn read_resume_metadata(temp_dir: &Path) -> Option<DownloadResumeMetadata> {
    let path = temp_dir.join(RESUME_METADATA_FILE);
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<DownloadResumeMetadata>(&raw).ok()
}

fn write_resume_metadata(temp_dir: &Path, meta: &DownloadResumeMetadata) {
    let path = temp_dir.join(RESUME_METADATA_FILE);
    if let Ok(json) = serde_json::to_string_pretty(meta) {
        let _ = fs::write(path, json);
    }
}

fn has_partial_download_files(temp_dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(temp_dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name == RESUME_METADATA_FILE {
            continue;
        }
        if entry.metadata().map(|m| m.len()).unwrap_or(0) > 0 {
            return true;
        }
    }
    false
}

fn resume_metadata_matches(
    existing: &DownloadResumeMetadata,
    expected: &DownloadResumeMetadata,
    ttl_secs: u64,
) -> bool {
    if existing.version != RESUME_METADATA_VERSION {
        return false;
    }
    if existing.source_hash != expected.source_hash
        || existing.mode != expected.mode
        || existing.quality != expected.quality
        || existing.audio_format != expected.audio_format
        || existing.output_dir_hash != expected.output_dir_hash
    {
        return false;
    }
    let now = now_epoch_secs();
    now.saturating_sub(existing.updated_at_epoch_secs) <= ttl_secs
}

pub fn temp_download_dir(output_dir: &Path, job_id: &str) -> PathBuf {
    let safe_id: String = job_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let suffix = if safe_id.is_empty() {
        uuid::Uuid::new_v4().to_string()
    } else {
        safe_id
    };
    output_dir.join(format!("{}{}", TEMP_DIR_PREFIX, suffix))
}

fn cleanup_temp_dir(dir: &Path) {
    if let Ok(meta) = fs::symlink_metadata(dir) {
        // Security hardening: never recursively follow symlinks/junctions when cleaning temp dirs.
        if meta.file_type().is_symlink() {
            let _ = fs::remove_dir(dir).or_else(|_| fs::remove_file(dir));
        } else {
            let _ = fs::remove_dir_all(dir);
        }
    }
}

/// Removes the JettKit temporary download directory for a specific job (used on user cancel/delete).
pub fn cleanup_job_download_temp(output_dir: &Path, job_id: &str) {
    let dir = temp_download_dir(output_dir, job_id);
    cleanup_temp_dir(&dir);
}

/// Cleans up expired JettKit partial download directories (`.jettkit-dl-tmp-*`) older than `ttl`.
/// Never touches non-JettKit folders/files and never removes directories belonging to `active_job_ids`.
pub fn cleanup_expired_partial_downloads(
    output_dir: &Path,
    ttl: Duration,
    active_job_ids: &HashSet<String>,
) -> usize {
    let Ok(entries) = fs::read_dir(output_dir) else {
        return 0;
    };

    let active_dir_names: HashSet<String> = active_job_ids
        .iter()
        .filter_map(|id| {
            temp_download_dir(output_dir, id)
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_string())
        })
        .collect();

    let now_secs = now_epoch_secs();
    let ttl_secs = ttl.as_secs();
    let mut removed = 0usize;

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.starts_with(TEMP_DIR_PREFIX) {
            continue;
        }
        if active_dir_names.contains(name) {
            continue;
        }

        let is_expired = if let Some(meta) = read_resume_metadata(&path) {
            if active_job_ids.contains(&meta.job_id) {
                continue;
            }
            now_secs.saturating_sub(meta.updated_at_epoch_secs) > ttl_secs
        } else {
            entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|modified| SystemTime::now().duration_since(modified).ok())
                .map(|age| age > ttl)
                .unwrap_or(false)
        };

        if is_expired && fs::remove_dir_all(&path).is_ok() {
            removed += 1;
        }
    }

    removed
}

#[cfg(target_os = "windows")]
pub fn available_disk_space_bytes(dir: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;

    extern "system" {
        fn GetDiskFreeSpaceExW(
            lp_directory_name: *const u16,
            lp_free_bytes_available_to_caller: *mut u64,
            lp_total_number_of_bytes: *mut u64,
            lp_total_number_of_free_bytes: *mut u64,
        ) -> i32;
    }

    let wide: Vec<u16> = dir
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut free_bytes_available: u64 = 0;
    let mut total_bytes: u64 = 0;
    let mut total_free_bytes: u64 = 0;

    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free_bytes_available,
            &mut total_bytes,
            &mut total_free_bytes,
        )
    };
    if ok != 0 {
        Some(free_bytes_available)
    } else {
        None
    }
}

#[cfg(not(target_os = "windows"))]
pub fn available_disk_space_bytes(_dir: &Path) -> Option<u64> {
    None
}

/// Checks whether `dir` has at least `required_bytes` of free space available.
pub fn check_available_disk_space(dir: &Path, required_bytes: u64) -> Result<u64, DownloaderError> {
    if let Some(available) = available_disk_space_bytes(dir) {
        if required_bytes > 0 && available < required_bytes {
            let avail_mb = available as f64 / (1024.0 * 1024.0);
            let req_mb = required_bytes as f64 / (1024.0 * 1024.0);
            return Err(DownloaderError::InsufficientStorage(format!(
                "Not enough free disk space in {} ({:.1} MB available, ~{:.1} MB required). Free up space and try again.",
                dir.display(),
                avail_mb,
                req_mb
            )));
        }
        return Ok(available);
    }
    Ok(u64::MAX)
}

fn is_temp_artifact_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == RESUME_METADATA_FILE
        || lower.ends_with(".part")
        || lower.ends_with(".ytdl")
        || lower.ends_with(".temp")
        || lower.contains(".part-frag")
}

fn stderr_indicates_resume_unsupported(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("http error 416")
        || lower.contains("requested range not satisfiable")
        || lower.contains("unable to resume")
        || lower.contains("server does not support resume")
        || lower.contains("restarting from the beginning")
        || lower.contains("retrying from the beginning")
        || lower.contains("giving up resuming")
}

fn locate_downloaded_file(temp_dir: &Path) -> Result<PathBuf, DownloaderError> {
    let entries = fs::read_dir(temp_dir).map_err(|e| {
        DownloaderError::ProcessError(format!("Failed to inspect temporary download folder: {}", e))
    })?;

    let mut candidates: Vec<(PathBuf, u64)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if is_temp_artifact_name(name) {
            continue;
        }
        let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
        if size > 0 {
            candidates.push((path, size));
        }
    }

    candidates.sort_by(|a, b| b.1.cmp(&a.1));
    candidates
        .into_iter()
        .next()
        .map(|(p, _)| p)
        .ok_or_else(|| {
            DownloaderError::ValidationFailed(
                "No valid media output file was produced by yt-dlp.".to_string(),
            )
        })
}

/// Downloads media from a validated public URL using local `yt-dlp` and Phase 3 FFmpeg.
pub fn download_media<F>(
    job_id: &str,
    options: &DownloadMediaOptions,
    cancel_flag: &AtomicBool,
    registry: Option<&ActiveProcessRegistry>,
    on_progress: F,
) -> Result<DownloadMediaResult, DownloaderError>
where
    F: FnMut(DownloadProgressUpdate),
{
    let bin = get_yt_dlp_binary_for_execution();
    download_media_with_binaries(
        job_id,
        options,
        bin.as_ref(),
        get_ffmpeg_binaries(),
        cancel_flag,
        registry,
        on_progress,
    )
}

/// Testable entry point for `download_media` allowing explicit binary injection.
#[allow(clippy::too_many_arguments)]
pub fn download_media_with_binaries<F>(
    job_id: &str,
    options: &DownloadMediaOptions,
    yt_dlp_bin: Option<&YtDlpBinary>,
    ffmpeg_bins: Option<&FfmpegBinaries>,
    cancel_flag: &AtomicBool,
    registry: Option<&ActiveProcessRegistry>,
    on_progress: F,
) -> Result<DownloadMediaResult, DownloaderError>
where
    F: FnMut(DownloadProgressUpdate),
{
    let validated = validate_and_sanitize_url(&options.url)?;
    execute_download_with_binaries(
        job_id,
        &validated,
        options,
        yt_dlp_bin,
        ffmpeg_bins,
        cancel_flag,
        registry,
        on_progress,
    )
}

/// Core download execution with validated URL, resumable partial-file recovery,
/// signature validation, TTL cleanup, and disk-space guard.
#[allow(clippy::too_many_arguments)]
pub fn execute_download_with_binaries<F>(
    job_id: &str,
    validated: &ValidatedUrl,
    options: &DownloadMediaOptions,
    yt_dlp_bin: Option<&YtDlpBinary>,
    ffmpeg_bins: Option<&FfmpegBinaries>,
    cancel_flag: &AtomicBool,
    registry: Option<&ActiveProcessRegistry>,
    mut on_progress: F,
) -> Result<DownloadMediaResult, DownloaderError>
where
    F: FnMut(DownloadProgressUpdate),
{
    let started = Instant::now();
    let output_dir = validate_download_output_dir(&options.output_dir)?;

    let bin = yt_dlp_bin.ok_or_else(|| {
        DownloaderError::EngineUnavailable(
            "yt-dlp engine not found (check YT_DLP_PATH, local bin/, or Windows PATH). Local studios remain available offline.".to_string(),
        )
    })?;

    if cancel_flag.load(Ordering::Relaxed) {
        cleanup_job_download_temp(&output_dir, job_id);
        return Err(DownloaderError::Cancelled);
    }

    // Check available disk space before starting (estimated_bytes + headroom, or minimum headroom)
    let required_space = options
        .estimated_bytes
        .unwrap_or(0)
        .saturating_add(MIN_FREE_SPACE_HEADROOM_BYTES);
    check_available_disk_space(&output_dir, required_space)?;

    // Clean up expired partial directories in output_dir while protecting the current active job
    let mut active_ids = HashSet::new();
    active_ids.insert(job_id.to_string());
    let _ = cleanup_expired_partial_downloads(
        &output_dir,
        Duration::from_secs(DEFAULT_PARTIAL_TTL_SECS),
        &active_ids,
    );

    let temp_dir = temp_download_dir(&output_dir, job_id);
    let expected_meta = build_resume_metadata(job_id, validated, options, &output_dir);
    let mut resumed_from_partial = false;

    if let Ok(meta) = fs::symlink_metadata(&temp_dir) {
        if meta.file_type().is_symlink() {
            return Err(DownloaderError::InvalidOutputPath(
                "Temporary download directory cannot be a symbolic link or junction.".to_string(),
            ));
        }
        let can_resume = read_resume_metadata(&temp_dir)
            .map(|existing| {
                resume_metadata_matches(&existing, &expected_meta, DEFAULT_PARTIAL_TTL_SECS)
            })
            .unwrap_or(false)
            && has_partial_download_files(&temp_dir);

        if can_resume {
            resumed_from_partial = true;
            write_resume_metadata(&temp_dir, &expected_meta);
        } else {
            cleanup_temp_dir(&temp_dir);
            fs::create_dir_all(&temp_dir).map_err(|e| {
                DownloaderError::InvalidOutputPath(format!(
                    "Failed to create temporary download directory: {}",
                    e
                ))
            })?;
            write_resume_metadata(&temp_dir, &expected_meta);
        }
    } else {
        fs::create_dir_all(&temp_dir).map_err(|e| {
            DownloaderError::InvalidOutputPath(format!(
                "Failed to create temporary download directory: {}",
                e
            ))
        })?;
        write_resume_metadata(&temp_dir, &expected_meta);
    }

    let args = match build_download_args(validated, options, &temp_dir, ffmpeg_bins) {
        Ok(a) => a,
        Err(e) => {
            cleanup_temp_dir(&temp_dir);
            return Err(e);
        }
    };

    on_progress(DownloadProgressUpdate {
        stage: DownloadStage::Preparing,
        stage_label: if resumed_from_partial {
            "Resuming partial download".to_string()
        } else {
            DownloadStage::Preparing.label().to_string()
        },
        progress: Some(0),
        downloaded_bytes: None,
        total_bytes: None,
        speed_bytes_per_sec: None,
        eta_sec: None,
    });

    // Execute yt-dlp; if resuming fails because the server does not support Range/resume
    // (e.g. HTTP 416), cleanly reset partial files and retry once from the beginning.
    let mut attempt_resumed = resumed_from_partial;
    loop {
        let mut cmd = Command::new(&bin.path);
        cmd.args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        configure_no_window(&mut cmd);

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                cleanup_temp_dir(&temp_dir);
                return Err(DownloaderError::EngineUnavailable(format!(
                    "Failed to launch yt-dlp: {}",
                    e
                )));
            }
        };

        let pid = child.id();
        if let Some(reg) = registry {
            reg.register(job_id, pid);
        }

        let (progress_tx, progress_rx) = mpsc::channel::<DownloadProgressUpdate>();
        let stdout_handle = child.stdout.take().map(|stdout| {
            std::thread::spawn(move || {
                let reader = BufReader::new(stdout);
                let mut saw_resume_fallback = false;
                for line in reader.lines().map_while(Result::ok) {
                    if stderr_indicates_resume_unsupported(&line) {
                        saw_resume_fallback = true;
                    }
                    if let Some(update) = parse_yt_dlp_progress_line(&line) {
                        let _ = progress_tx.send(update);
                    }
                }
                saw_resume_fallback
            })
        });

        let stderr_handle = child.stderr.take().map(|stderr| {
            std::thread::spawn(move || {
                let reader = BufReader::new(stderr);
                let mut collected = String::new();
                for line in reader.lines().map_while(Result::ok) {
                    if collected.len() < 8192 {
                        if !collected.is_empty() {
                            collected.push('\n');
                        }
                        collected.push_str(&line);
                    }
                }
                collected
            })
        });

        let mut last_emit = Instant::now() - Duration::from_millis(PROGRESS_THROTTLE_MS);
        let mut last_stage = DownloadStage::Preparing;
        let mut cancelled = false;
        let mut exit_status = None;

        loop {
            while let Ok(update) = progress_rx.try_recv() {
                let stage_changed = update.stage != last_stage;
                if stage_changed || last_emit.elapsed() >= Duration::from_millis(PROGRESS_THROTTLE_MS)
                {
                    last_stage = update.stage;
                    last_emit = Instant::now();
                    on_progress(update);
                }
            }

            if cancel_flag.load(Ordering::Relaxed) {
                cancelled = true;
                terminate_process_tree(pid);
                let _ = child.kill();
                let _ = child.wait();
                break;
            }

            match child.try_wait() {
                Ok(Some(status)) => {
                    exit_status = Some(status);
                    break;
                }
                Ok(None) => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(e) => {
                    terminate_process_tree(pid);
                    let _ = child.kill();
                    let _ = child.wait();
                    if let Some(reg) = registry {
                        reg.unregister(job_id);
                    }
                    if let Some(h) = stdout_handle {
                        let _ = h.join();
                    }
                    if let Some(h) = stderr_handle {
                        let _ = h.join();
                    }
                    cleanup_temp_dir(&temp_dir);
                    return Err(DownloaderError::ProcessError(format!(
                        "Failed to monitor yt-dlp process: {}",
                        e
                    )));
                }
            }
        }

        if let Some(reg) = registry {
            reg.unregister(job_id);
        }

        let stdout_saw_resume_fallback = stdout_handle
            .and_then(|h| h.join().ok())
            .unwrap_or(false);
        while let Ok(update) = progress_rx.try_recv() {
            if !cancelled {
                on_progress(update);
            }
        }
        let stderr_text = stderr_handle
            .and_then(|h| h.join().ok())
            .unwrap_or_default();

        if cancelled || cancel_flag.load(Ordering::Relaxed) {
            cleanup_temp_dir(&temp_dir);
            return Err(DownloaderError::Cancelled);
        }

        let status = match exit_status {
            Some(s) => s,
            None => {
                cleanup_temp_dir(&temp_dir);
                return Err(DownloaderError::ProcessError(
                    "yt-dlp exited unexpectedly without status.".to_string(),
                ));
            }
        };

        if !status.success() {
            // If we attempted to resume and the server rejected the Range request (e.g. HTTP 416),
            // reset partial files and restart cleanly from the beginning once.
            if attempt_resumed
                && (stdout_saw_resume_fallback || stderr_indicates_resume_unsupported(&stderr_text))
            {
                attempt_resumed = false;
                cleanup_temp_dir(&temp_dir);
                fs::create_dir_all(&temp_dir).map_err(|e| {
                    DownloaderError::InvalidOutputPath(format!(
                        "Failed to recreate temporary download directory: {}",
                        e
                    ))
                })?;
                write_resume_metadata(&temp_dir, &expected_meta);
                on_progress(DownloadProgressUpdate {
                    stage: DownloadStage::Preparing,
                    stage_label: "Server does not support resume — restarting from beginning"
                        .to_string(),
                    progress: Some(0),
                    downloaded_bytes: Some(0),
                    total_bytes: None,
                    speed_bytes_per_sec: None,
                    eta_sec: None,
                });
                continue;
            }

            let classified = classify_yt_dlp_stderr(&stderr_text);
            if classified.is_retryable_network_failure() {
                // Retain partial files & refresh metadata timestamp so retry can resume via --continue.
                write_resume_metadata(&temp_dir, &expected_meta);
            } else {
                // Permanent failure: clean up temporary artifacts immediately.
                cleanup_temp_dir(&temp_dir);
            }
            return Err(classified);
        }

        if attempt_resumed
            && (stdout_saw_resume_fallback || stderr_indicates_resume_unsupported(&stderr_text))
        {
            on_progress(DownloadProgressUpdate {
                stage: DownloadStage::Downloading,
                stage_label: "Server does not support resume — restarted from beginning"
                    .to_string(),
                progress: Some(95),
                downloaded_bytes: None,
                total_bytes: None,
                speed_bytes_per_sec: None,
                eta_sec: Some(0),
            });
        }

        break;
    }

    // Stage: Validating output via FFprobe before atomic rename
    on_progress(DownloadProgressUpdate {
        stage: DownloadStage::Validating,
        stage_label: DownloadStage::Validating.label().to_string(),
        progress: Some(98),
        downloaded_bytes: None,
        total_bytes: None,
        speed_bytes_per_sec: None,
        eta_sec: Some(0),
    });

    let produced_file = match locate_downloaded_file(&temp_dir) {
        Ok(f) => f,
        Err(e) => {
            cleanup_temp_dir(&temp_dir);
            return Err(e);
        }
    };

    let (size_bytes, duration_sec, width, height, video_codec, audio_codec) =
        if let Some(bins) = ffmpeg_bins {
            let probe = match probe_media_with_binary(&bins.ffprobe_path, &produced_file) {
                Ok(p) => p,
                Err(e) => {
                    cleanup_temp_dir(&temp_dir);
                    return Err(DownloaderError::ValidationFailed(format!(
                        "FFprobe validation failed: {}",
                        e
                    )));
                }
            };

            if probe.size_bytes == 0 {
                cleanup_temp_dir(&temp_dir);
                return Err(DownloaderError::ValidationFailed(
                    "Downloaded file is empty (0 bytes).".to_string(),
                ));
            }
            if options.mode == DownloadMediaMode::Video && !probe.has_video {
                cleanup_temp_dir(&temp_dir);
                return Err(DownloaderError::ValidationFailed(
                    "Downloaded video output does not contain a valid video stream.".to_string(),
                ));
            }
            if options.mode == DownloadMediaMode::AudioOnly && !probe.has_audio {
                cleanup_temp_dir(&temp_dir);
                return Err(DownloaderError::ValidationFailed(
                    "Downloaded audio output does not contain a valid audio stream.".to_string(),
                ));
            }

            (
                probe.size_bytes,
                probe.duration_sec,
                probe.width,
                probe.height,
                probe.video_codec,
                probe.audio_codec,
            )
        } else {
            let meta = match fs::metadata(&produced_file) {
                Ok(m) if m.len() > 0 => m,
                _ => {
                    cleanup_temp_dir(&temp_dir);
                    return Err(DownloaderError::ValidationFailed(
                        "Downloaded file is empty or unreadable.".to_string(),
                    ));
                }
            };
            (meta.len(), None, None, None, None, None)
        };

    // Resolve collision-safe final path & atomically move out of temp_dir
    let final_ext = produced_file
        .extension()
        .and_then(|e| e.to_str())
        .filter(|e| !e.trim().is_empty())
        .unwrap_or(match options.mode {
            DownloadMediaMode::Video => "mp4",
            DownloadMediaMode::AudioOnly => options.audio_format.as_str(),
        });

    let stem = resolve_download_filename_stem(
        options.custom_filename.as_deref(),
        options.title.as_deref(),
        Some(final_ext),
    );

    let final_path = resolve_non_colliding_path(&output_dir, &stem, final_ext);
    if let Err(e) = fs::rename(&produced_file, &final_path) {
        cleanup_temp_dir(&temp_dir);
        return Err(DownloaderError::InvalidOutputPath(format!(
            "Failed to move validated output to destination: {}",
            e
        )));
    }

    cleanup_temp_dir(&temp_dir);

    let file_name = final_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("download")
        .to_string();

    on_progress(DownloadProgressUpdate {
        stage: DownloadStage::Completed,
        stage_label: DownloadStage::Completed.label().to_string(),
        progress: Some(100),
        downloaded_bytes: Some(size_bytes),
        total_bytes: Some(size_bytes),
        speed_bytes_per_sec: None,
        eta_sec: Some(0),
    });

    Ok(DownloadMediaResult {
        output_path: final_path,
        file_name,
        size_bytes,
        duration_sec,
        width,
        height,
        video_codec,
        audio_codec,
        sanitized_url: validated.sanitized_url.clone(),
        platform: validated.platform,
        elapsed_ms: started.elapsed().as_millis() as u64,
    })
}
