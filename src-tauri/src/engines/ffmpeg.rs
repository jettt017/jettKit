use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::files::cleanup_temp_file;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Error)]
pub enum FfmpegError {
    #[error("FFmpeg binary not found in bundled bin/, resources/, or system PATH")]
    FfmpegNotFound,
    #[error("FFprobe binary not found in bundled bin/, resources/, or system PATH")]
    FfprobeNotFound,
    #[error("Input file not found: {0}")]
    InputNotFound(String),
    #[error("Failed to spawn process: {0}")]
    SpawnFailed(String),
    #[error("FFprobe failed: {0}")]
    ProbeFailed(String),
    #[error("FFmpeg failed (exit code {code:?}): {stderr}")]
    ExecutionFailed { code: Option<i32>, stderr: String },
    #[error("Output validation failed: {0}")]
    ValidationFailed(String),
    #[error("Job cancelled")]
    Cancelled,
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HardwareAccelMode {
    Auto,
    CpuOnly,
}

impl HardwareAccelMode {
    pub fn from_setting(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "cpu_only" | "cpu" | "off" => Self::CpuOnly,
            _ => Self::Auto,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VideoCodecFamily {
    H264,
    H265,
    Vp9,
}

impl VideoCodecFamily {
    pub fn cpu_encoder(&self) -> &'static str {
        match self {
            Self::H264 => "libx264",
            Self::H265 => "libx265",
            Self::Vp9 => "libvpx-vp9",
        }
    }

    pub fn hw_candidates(&self) -> &'static [&'static str] {
        match self {
            Self::H264 => &["h264_nvenc", "h264_qsv", "h264_amf"],
            Self::H265 => &["hevc_nvenc", "hevc_qsv", "hevc_amf"],
            Self::Vp9 => &["vp9_qsv"],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FfmpegBinarySource {
    BundledBin,
    BundledResources,
    SystemPath,
}

impl FfmpegBinarySource {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::BundledBin => "bundled_bin",
            Self::BundledResources => "bundled_resources",
            Self::SystemPath => "system_path",
        }
    }

    pub fn display_label(&self) -> &'static str {
        match self {
            Self::BundledBin => "Bundled bin/",
            Self::BundledResources => "Bundled resources/",
            Self::SystemPath => "System PATH (dev fallback)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FfmpegProbeStatus {
    Ok,
    FileMissing,
    DllMissing,
    ExecutionFailure,
}

impl FfmpegProbeStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::FileMissing => "file_missing",
            Self::DllMissing => "dll_missing",
            Self::ExecutionFailure => "execution_failure",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegBinaries {
    pub ffmpeg_path: PathBuf,
    pub ffprobe_path: PathBuf,
    pub version: Option<String>,
    pub source: FfmpegBinarySource,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegDiscoveryReport {
    pub binaries: Option<FfmpegBinaries>,
    pub status: FfmpegProbeStatus,
    pub source: Option<FfmpegBinarySource>,
    pub candidate_ffmpeg_path: Option<PathBuf>,
    pub candidate_ffprobe_path: Option<PathBuf>,
    pub exit_code: Option<i32>,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvailableHwEncoders {
    pub h264: Vec<String>,
    pub h265: Vec<String>,
    pub vp9: Vec<String>,
}

impl AvailableHwEncoders {
    pub fn preferred_for(&self, family: VideoCodecFamily) -> Option<&str> {
        let list = match family {
            VideoCodecFamily::H264 => &self.h264,
            VideoCodecFamily::H265 => &self.h265,
            VideoCodecFamily::Vp9 => &self.vp9,
        };
        list.first().map(|s| s.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaProbeInfo {
    pub path: String,
    pub size_bytes: u64,
    pub format_name: Option<String>,
    pub duration_sec: Option<f64>,
    pub bit_rate_bps: Option<u64>,
    pub has_video: bool,
    pub has_audio: bool,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fps: Option<f64>,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub audio_bitrate_kbps: Option<u32>,
    pub sample_rate_hz: Option<u32>,
    pub channels: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegProgressUpdate {
    pub out_time_us: u64,
    pub progress_pct: Option<u8>,
    pub eta_sec: Option<u32>,
    pub speed: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegRunResult {
    pub encoder_used: String,
    pub fallback_used: bool,
    pub fallback_reason: Option<String>,
    pub elapsed_ms: u64,
}

/// Tracks active child process PIDs by job_id so cancellation can terminate
/// the running process tree immediately without waiting for the next poll tick.
#[derive(Debug, Default, Clone)]
pub struct ActiveProcessRegistry {
    pids: Arc<Mutex<HashMap<String, u32>>>,
}

impl ActiveProcessRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&self, job_id: &str, pid: u32) {
        if let Ok(mut map) = self.pids.lock() {
            map.insert(job_id.to_string(), pid);
        }
    }

    pub fn unregister(&self, job_id: &str) {
        if let Ok(mut map) = self.pids.lock() {
            map.remove(job_id);
        }
    }

    pub fn terminate_job(&self, job_id: &str) -> bool {
        let pid = self
            .pids
            .lock()
            .ok()
            .and_then(|map| map.get(job_id).copied());
        if let Some(pid) = pid {
            terminate_process_tree(pid);
            true
        } else {
            false
        }
    }
}

/// Lazily initialized media engine state (binary paths + HW encoder probe).
/// Nothing is spawned at app startup until a media operation or capability check runs.
static CACHED_DISCOVERY: OnceLock<FfmpegDiscoveryReport> = OnceLock::new();
static CACHED_HW_ENCODERS: OnceLock<AvailableHwEncoders> = OnceLock::new();

pub fn get_ffmpeg_discovery_report() -> &'static FfmpegDiscoveryReport {
    CACHED_DISCOVERY.get_or_init(discover_ffmpeg_report)
}

pub fn get_ffmpeg_binaries() -> Option<&'static FfmpegBinaries> {
    get_ffmpeg_discovery_report().binaries.as_ref()
}

pub fn get_available_hw_encoders() -> &'static AvailableHwEncoders {
    CACHED_HW_ENCODERS.get_or_init(|| {
        if let Some(bins) = get_ffmpeg_binaries() {
            detect_hw_encoders(&bins.ffmpeg_path)
        } else {
            AvailableHwEncoders {
                h264: Vec::new(),
                h265: Vec::new(),
                vp9: Vec::new(),
            }
        }
    })
}

/// Windows NTSTATUS codes indicating missing or incompatible shared DLLs.
const STATUS_DLL_NOT_FOUND_I32: i32 = -1073741515; // 0xC0000135
const STATUS_ENTRYPOINT_NOT_FOUND_I32: i32 = -1073741511; // 0xC0000139
const STATUS_INVALID_IMAGE_FORMAT_I32: i32 = -1073741701; // 0xC000007B

pub fn is_dll_missing_exit_code(code: Option<i32>) -> bool {
    matches!(
        code,
        Some(STATUS_DLL_NOT_FOUND_I32)
            | Some(STATUS_ENTRYPOINT_NOT_FOUND_I32)
            | Some(STATUS_INVALID_IMAGE_FORMAT_I32)
    )
}

fn to_clean_absolute_path(path: &Path) -> PathBuf {
    let abs = if let Ok(canon) = std::fs::canonicalize(path) {
        canon
    } else if path.is_absolute() {
        path.to_path_buf()
    } else if let Ok(cwd) = std::env::current_dir() {
        cwd.join(path)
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

/// Verifies a single binary by running `-version` and distinguishing
/// `Ok`, `FileMissing`, `DllMissing` (e.g. 0xC0000135), and `ExecutionFailure`.
pub fn verify_ffmpeg_binary(binary_path: &Path) -> (FfmpegProbeStatus, Option<String>, Option<i32>, String) {
    if !binary_path.is_file() {
        return (
            FfmpegProbeStatus::FileMissing,
            None,
            None,
            format!("Binary file not found: {}", binary_path.display()),
        );
    }

    let output = match new_command(binary_path)
        .arg("-version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
    {
        Ok(o) => o,
        Err(e) => {
            return (
                FfmpegProbeStatus::ExecutionFailure,
                None,
                None,
                format!("Failed to launch {}: {}", binary_path.display(), e),
            );
        }
    };

    let code = output.status.code();
    if !output.status.success() {
        if is_dll_missing_exit_code(code) {
            return (
                FfmpegProbeStatus::DllMissing,
                None,
                code,
                format!(
                    "Required shared DLLs are missing or incompatible for {} (exit code {:?})",
                    binary_path.display(),
                    code
                ),
            );
        }
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let detail = if stderr.is_empty() {
            format!(
                "{} exited with status {:?}",
                binary_path.display(),
                code
            )
        } else {
            format!("{} failed ({:?}): {}", binary_path.display(), code, stderr)
        };
        return (FfmpegProbeStatus::ExecutionFailure, None, code, detail);
    }

    let first_line = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    let parts: Vec<&str> = first_line.split_whitespace().collect();
    let version = if parts.len() >= 3
        && (parts[0].eq_ignore_ascii_case("ffmpeg") || parts[0].eq_ignore_ascii_case("ffprobe"))
        && parts[1] == "version"
    {
        Some(parts[2].to_string())
    } else if !first_line.is_empty() {
        Some(first_line)
    } else {
        None
    };

    (
        FfmpegProbeStatus::Ok,
        version,
        code,
        "Verified via -version".to_string(),
    )
}

/// Resolves `ffmpeg` and `ffprobe` with strict bundled-first priority:
/// 1. Bundled application `bin/` directory (`<exe_dir>/bin/`)
/// 2. Bundled `resources/` directory (`<exe_dir>/resources/bin/` or `<exe_dir>/resources/sidecars/`)
/// 3. System `PATH` (development fallback only)
pub fn discover_ffmpeg_report() -> FfmpegDiscoveryReport {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let path_env = std::env::var_os("PATH");
    discover_ffmpeg_report_with_roots(exe_dir.as_deref(), path_env.as_deref())
}

/// Testable bundled-first resolver allowing explicit `exe_dir` and `PATH` injection
/// (e.g. for isolated tests with an empty `PATH`).
pub fn discover_ffmpeg_report_with_roots(
    exe_dir: Option<&Path>,
    path_env: Option<&std::ffi::OsStr>,
) -> FfmpegDiscoveryReport {
    let ffmpeg_name = if cfg!(target_os = "windows") {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    let ffprobe_name = if cfg!(target_os = "windows") {
        "ffprobe.exe"
    } else {
        "ffprobe"
    };

    let mut candidate_dirs: Vec<(PathBuf, FfmpegBinarySource)> = Vec::new();

    if let Some(dir) = exe_dir {
        // (a) Bundled application bin/ directory next to jettkit.exe
        candidate_dirs.push((dir.join("bin"), FfmpegBinarySource::BundledBin));
        // (b) Bundled resources/ directories
        candidate_dirs.push((
            dir.join("resources").join("bin"),
            FfmpegBinarySource::BundledResources,
        ));
        candidate_dirs.push((
            dir.join("resources").join("sidecars"),
            FfmpegBinarySource::BundledResources,
        ));
    }

    // (c) System PATH as development fallback only (strictly absolute directories — never CWD)
    if let Some(path_var) = path_env {
        for dir in std::env::split_paths(path_var) {
            if dir.is_absolute() {
                candidate_dirs.push((dir, FfmpegBinarySource::SystemPath));
            }
        }
    }

    let mut first_failure: Option<FfmpegDiscoveryReport> = None;

    for (dir, source) in candidate_dirs {
        let ffmpeg_cand = dir.join(ffmpeg_name);
        let ffprobe_cand = dir.join(ffprobe_name);

        let has_ffmpeg = ffmpeg_cand.is_file();
        let has_ffprobe = ffprobe_cand.is_file();
        if !has_ffmpeg && !has_ffprobe {
            continue;
        }

        if !has_ffmpeg || !has_ffprobe {
            if first_failure.is_none() {
                let missing_which = if !has_ffmpeg { ffmpeg_name } else { ffprobe_name };
                first_failure = Some(FfmpegDiscoveryReport {
                    binaries: None,
                    status: FfmpegProbeStatus::FileMissing,
                    source: Some(source),
                    candidate_ffmpeg_path: has_ffmpeg.then(|| to_clean_absolute_path(&ffmpeg_cand)),
                    candidate_ffprobe_path: has_ffprobe.then(|| to_clean_absolute_path(&ffprobe_cand)),
                    exit_code: None,
                    detail: format!(
                        "Incomplete FFmpeg bundle in {} ({}): {} is missing.",
                        dir.display(),
                        source.display_label(),
                        missing_which
                    ),
                });
            }
            continue;
        }

        let abs_ffmpeg = to_clean_absolute_path(&ffmpeg_cand);
        let abs_ffprobe = to_clean_absolute_path(&ffprobe_cand);

        let (ffmpeg_status, ffmpeg_ver, ffmpeg_code, ffmpeg_detail) =
            verify_ffmpeg_binary(&abs_ffmpeg);
        if ffmpeg_status != FfmpegProbeStatus::Ok {
            if first_failure.is_none() {
                first_failure = Some(FfmpegDiscoveryReport {
                    binaries: None,
                    status: ffmpeg_status,
                    source: Some(source),
                    candidate_ffmpeg_path: Some(abs_ffmpeg),
                    candidate_ffprobe_path: Some(abs_ffprobe),
                    exit_code: ffmpeg_code,
                    detail: ffmpeg_detail,
                });
            }
            continue;
        }

        let (ffprobe_status, _ffprobe_ver, ffprobe_code, ffprobe_detail) =
            verify_ffmpeg_binary(&abs_ffprobe);
        if ffprobe_status != FfmpegProbeStatus::Ok {
            if first_failure.is_none() {
                first_failure = Some(FfmpegDiscoveryReport {
                    binaries: None,
                    status: ffprobe_status,
                    source: Some(source),
                    candidate_ffmpeg_path: Some(abs_ffmpeg),
                    candidate_ffprobe_path: Some(abs_ffprobe),
                    exit_code: ffprobe_code,
                    detail: ffprobe_detail,
                });
            }
            continue;
        }

        return FfmpegDiscoveryReport {
            binaries: Some(FfmpegBinaries {
                ffmpeg_path: abs_ffmpeg.clone(),
                ffprobe_path: abs_ffprobe.clone(),
                version: ffmpeg_ver,
                source,
            }),
            status: FfmpegProbeStatus::Ok,
            source: Some(source),
            candidate_ffmpeg_path: Some(abs_ffmpeg),
            candidate_ffprobe_path: Some(abs_ffprobe),
            exit_code: Some(0),
            detail: format!(
                "Verified FFmpeg & FFprobe via {} ({})",
                source.display_label(),
                dir.display()
            ),
        };
    }

    first_failure.unwrap_or_else(|| FfmpegDiscoveryReport {
        binaries: None,
        status: FfmpegProbeStatus::FileMissing,
        source: None,
        candidate_ffmpeg_path: None,
        candidate_ffprobe_path: None,
        exit_code: None,
        detail: "FFmpeg/FFprobe not found in bundled bin/, bundled resources/, or system PATH."
            .to_string(),
    })
}

/// Resolves `ffmpeg` and `ffprobe` using bundled-first priority without invoking a shell.
pub fn discover_ffmpeg_binaries() -> Option<FfmpegBinaries> {
    discover_ffmpeg_report().binaries
}

fn new_command(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Queries `ffmpeg -hide_banner -encoders` to discover which hardware encoders
/// are compiled into the local FFmpeg build.
pub fn detect_hw_encoders(ffmpeg_path: &Path) -> AvailableHwEncoders {
    let output = match new_command(ffmpeg_path)
        .args(["-hide_banner", "-encoders"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
    {
        Ok(o) if o.status.success() => o,
        _ => {
            return AvailableHwEncoders {
                h264: Vec::new(),
                h265: Vec::new(),
                vp9: Vec::new(),
            };
        }
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut h264 = Vec::new();
    let mut h265 = Vec::new();
    let mut vp9 = Vec::new();

    for line in stdout.lines() {
        let trimmed = line.trim();
        let mut parts = trimmed.split_whitespace();
        let _flags = match parts.next() {
            Some(f) if f.starts_with('V') => f,
            _ => continue,
        };
        let Some(name) = parts.next() else {
            continue;
        };
        if VideoCodecFamily::H264.hw_candidates().contains(&name) {
            h264.push(name.to_string());
        } else if VideoCodecFamily::H265.hw_candidates().contains(&name) {
            h265.push(name.to_string());
        } else if VideoCodecFamily::Vp9.hw_candidates().contains(&name) {
            vp9.push(name.to_string());
        }
    }

    // Preserve priority order defined in VideoCodecFamily::hw_candidates
    let sort_by_priority = |list: &mut Vec<String>, family: VideoCodecFamily| {
        let candidates = family.hw_candidates();
        list.sort_by_key(|name| {
            candidates
                .iter()
                .position(|c| *c == name.as_str())
                .unwrap_or(usize::MAX)
        });
    };
    sort_by_priority(&mut h264, VideoCodecFamily::H264);
    sort_by_priority(&mut h265, VideoCodecFamily::H265);
    sort_by_priority(&mut vp9, VideoCodecFamily::Vp9);

    AvailableHwEncoders { h264, h265, vp9 }
}

/// Selects the ordered encoder attempt list for a given codec family and HW acceleration mode.
/// Always ends with the CPU encoder for the same codec family so codec is preserved on fallback.
pub fn resolve_encoder_plan(
    family: VideoCodecFamily,
    mode: HardwareAccelMode,
    available_hw: &AvailableHwEncoders,
) -> Vec<String> {
    let mut plan = Vec::new();
    if mode == HardwareAccelMode::Auto {
        if let Some(hw) = available_hw.preferred_for(family) {
            plan.push(hw.to_string());
        }
    }
    plan.push(family.cpu_encoder().to_string());
    plan
}

#[derive(Debug, Deserialize)]
struct FfprobeOutput {
    format: Option<FfprobeFormat>,
    #[serde(default)]
    streams: Vec<FfprobeStream>,
}

#[derive(Debug, Deserialize)]
struct FfprobeFormat {
    format_name: Option<String>,
    duration: Option<String>,
    size: Option<String>,
    bit_rate: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FfprobeStream {
    codec_type: Option<String>,
    codec_name: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    avg_frame_rate: Option<String>,
    r_frame_rate: Option<String>,
    bit_rate: Option<String>,
    sample_rate: Option<String>,
    channels: Option<u32>,
    duration: Option<String>,
}

/// Inspects a video or audio file using `ffprobe` JSON output without loading the file into RAM.
pub fn probe_media(path: &Path) -> Result<MediaProbeInfo, FfmpegError> {
    if !path.exists() {
        return Err(FfmpegError::InputNotFound(path.display().to_string()));
    }
    let bins = get_ffmpeg_binaries().ok_or(FfmpegError::FfprobeNotFound)?;
    probe_media_with_binary(&bins.ffprobe_path, path)
}

pub fn probe_media_with_binary(
    ffprobe_path: &Path,
    path: &Path,
) -> Result<MediaProbeInfo, FfmpegError> {
    if !path.exists() {
        return Err(FfmpegError::InputNotFound(path.display().to_string()));
    }

    let output = new_command(ffprobe_path)
        .args([
            "-v",
            "error",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| FfmpegError::SpawnFailed(e.to_string()))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(FfmpegError::ProbeFailed(if stderr.is_empty() {
            format!("ffprobe exited with {:?}", output.status.code())
        } else {
            stderr
        }));
    }

    let parsed: FfprobeOutput = serde_json::from_slice(&output.stdout)
        .map_err(|e| FfmpegError::ProbeFailed(format!("Invalid ffprobe JSON: {}", e)))?;

    let fs_size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let format = parsed.format.as_ref();

    let size_bytes = format
        .and_then(|f| f.size.as_deref())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(fs_size);

    let mut duration_sec = format
        .and_then(|f| f.duration.as_deref())
        .and_then(|d| d.parse::<f64>().ok())
        .filter(|d| d.is_finite() && *d > 0.0);

    let bit_rate_bps = format
        .and_then(|f| f.bit_rate.as_deref())
        .and_then(|b| b.parse::<u64>().ok());

    let mut has_video = false;
    let mut has_audio = false;
    let mut width = None;
    let mut height = None;
    let mut fps = None;
    let mut video_codec = None;
    let mut audio_codec = None;
    let mut audio_bitrate_kbps = None;
    let mut sample_rate_hz = None;
    let mut channels = None;

    for stream in &parsed.streams {
        match stream.codec_type.as_deref() {
            Some("video") if !has_video => {
                has_video = true;
                width = stream.width;
                height = stream.height;
                video_codec = stream.codec_name.clone();
                fps = stream
                    .avg_frame_rate
                    .as_deref()
                    .and_then(parse_fraction_fps)
                    .or_else(|| stream.r_frame_rate.as_deref().and_then(parse_fraction_fps));
                if duration_sec.is_none() {
                    duration_sec = stream
                        .duration
                        .as_deref()
                        .and_then(|d| d.parse::<f64>().ok())
                        .filter(|d| d.is_finite() && *d > 0.0);
                }
            }
            Some("audio") if !has_audio => {
                has_audio = true;
                audio_codec = stream.codec_name.clone();
                audio_bitrate_kbps = stream
                    .bit_rate
                    .as_deref()
                    .and_then(|b| b.parse::<u64>().ok())
                    .map(|bps| ((bps + 500) / 1000) as u32);
                sample_rate_hz = stream
                    .sample_rate
                    .as_deref()
                    .and_then(|s| s.parse::<u32>().ok());
                channels = stream.channels;
                if duration_sec.is_none() {
                    duration_sec = stream
                        .duration
                        .as_deref()
                        .and_then(|d| d.parse::<f64>().ok())
                        .filter(|d| d.is_finite() && *d > 0.0);
                }
            }
            _ => {}
        }
    }

    Ok(MediaProbeInfo {
        path: path.display().to_string(),
        size_bytes,
        format_name: format.and_then(|f| f.format_name.clone()),
        duration_sec,
        bit_rate_bps,
        has_video,
        has_audio,
        width,
        height,
        fps,
        video_codec,
        audio_codec,
        audio_bitrate_kbps,
        sample_rate_hz,
        channels,
    })
}

fn parse_fraction_fps(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "0/0" {
        return None;
    }
    if let Some((num_s, den_s)) = trimmed.split_once('/') {
        let num = num_s.parse::<f64>().ok()?;
        let den = den_s.parse::<f64>().ok()?;
        if den > 0.0 && num > 0.0 {
            let val = num / den;
            if val.is_finite() {
                return Some((val * 1000.0).round() / 1000.0);
            }
        }
        None
    } else {
        let val = trimmed.parse::<f64>().ok()?;
        if val.is_finite() && val > 0.0 {
            Some((val * 1000.0).round() / 1000.0)
        } else {
            None
        }
    }
}

/// Terminates a single process immediately using native Win32 `TerminateProcess` (< 1 ms)
/// without spawning external `taskkill.exe`.
#[cfg(target_os = "windows")]
fn terminate_single_pid_win32(pid: u32) {
    const PROCESS_TERMINATE: u32 = 0x0001;
    type HANDLE = *mut core::ffi::c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: i32, dwProcessId: u32) -> HANDLE;
        fn TerminateProcess(hProcess: HANDLE, uExitCode: u32) -> i32;
        fn CloseHandle(hObject: HANDLE) -> i32;
    }

    unsafe {
        let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if !handle.is_null() {
            let _ = TerminateProcess(handle, 1);
            let _ = CloseHandle(handle);
        }
    }
}

/// Collects descendant PIDs of `root_pid` using Win32 `CreateToolhelp32Snapshot`
/// so process-tree termination completes in a few milliseconds even under heavy CPU load,
/// without spawning `taskkill.exe`.
#[cfg(target_os = "windows")]
fn collect_descendant_pids_win32(root_pid: u32) -> Vec<u32> {
    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    const INVALID_HANDLE_VALUE: *mut core::ffi::c_void = -1isize as *mut core::ffi::c_void;
    type HANDLE = *mut core::ffi::c_void;

    #[repr(C)]
    struct PROCESSENTRY32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; 260],
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateToolhelp32Snapshot(dwFlags: u32, th32ProcessID: u32) -> HANDLE;
        fn Process32FirstW(hSnapshot: HANDLE, lppe: *mut PROCESSENTRY32W) -> i32;
        fn Process32NextW(hSnapshot: HANDLE, lppe: *mut PROCESSENTRY32W) -> i32;
        fn CloseHandle(hObject: HANDLE) -> i32;
    }

    let mut parent_map: Vec<(u32, u32)> = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap.is_null() || snap == INVALID_HANDLE_VALUE {
            return Vec::new();
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dw_size = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                parent_map.push((entry.th32_process_id, entry.th32_parent_process_id));
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }

    let mut descendants = Vec::new();
    let mut stack = vec![root_pid];
    while let Some(parent) = stack.pop() {
        for &(pid, ppid) in &parent_map {
            if ppid == parent && pid != root_pid && !descendants.contains(&pid) {
                descendants.push(pid);
                stack.push(pid);
            }
        }
    }
    descendants
}

/// Terminates a process and its entire process tree cleanly and deterministically.
/// On Windows, uses native Win32 Toolhelp snapshot + `TerminateProcess` instead of
/// spawning `taskkill.exe` (which can stall >5s under high CPU contention).
pub fn terminate_process_tree(pid: u32) {
    #[cfg(target_os = "windows")]
    {
        let descendants = collect_descendant_pids_win32(pid);
        for child_pid in descendants.into_iter().rev() {
            terminate_single_pid_win32(child_pid);
        }
        terminate_single_pid_win32(pid);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = Command::new("kill")
            .args(["-9", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn kill_and_reap(child: &mut Child) {
    let pid = child.id();
    let _ = child.kill();
    terminate_process_tree(pid);
    let _ = child.wait();
}

/// Runs FFmpeg with `-progress pipe:1`, streaming progress updates, clean cancellation
/// (terminating process tree + cleaning temp output), and no shell invocation.
pub fn run_ffmpeg_streaming<F>(
    job_id: &str,
    args: &[String],
    temp_output_path: Option<&Path>,
    expected_duration_sec: Option<f64>,
    cancel_flag: &AtomicBool,
    registry: Option<&ActiveProcessRegistry>,
    mut on_progress: F,
) -> Result<u64, FfmpegError>
where
    F: FnMut(FfmpegProgressUpdate),
{
    let bins = get_ffmpeg_binaries().ok_or(FfmpegError::FfmpegNotFound)?;
    run_ffmpeg_streaming_with_binary(
        &bins.ffmpeg_path,
        job_id,
        args,
        temp_output_path,
        expected_duration_sec,
        cancel_flag,
        registry,
        &mut on_progress,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn run_ffmpeg_streaming_with_binary<F>(
    ffmpeg_path: &Path,
    job_id: &str,
    args: &[String],
    temp_output_path: Option<&Path>,
    expected_duration_sec: Option<f64>,
    cancel_flag: &AtomicBool,
    registry: Option<&ActiveProcessRegistry>,
    on_progress: &mut F,
) -> Result<u64, FfmpegError>
where
    F: FnMut(FfmpegProgressUpdate),
{
    if cancel_flag.load(Ordering::SeqCst) {
        if let Some(tmp) = temp_output_path {
            cleanup_temp_file(tmp);
        }
        return Err(FfmpegError::Cancelled);
    }

    let started = Instant::now();
    let mut cmd = new_command(ffmpeg_path);
    cmd.args(["-hide_banner", "-nostats", "-loglevel", "error", "-progress", "pipe:1"]);
    cmd.args(args);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| FfmpegError::SpawnFailed(e.to_string()))?;

    let pid = child.id();
    if let Some(reg) = registry {
        reg.register(job_id, pid);
    }

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    // Drain stderr on a small background thread to prevent pipe buffer deadlock.
    let stderr_handle = std::thread::spawn(move || {
        let mut buf = String::new();
        if let Some(mut err) = stderr {
            use std::io::Read;
            let _ = err.read_to_string(&mut buf);
        }
        buf
    });

    // Spawn a lightweight cancel-watcher thread so cancellation kills the process tree
    // immediately even if FFmpeg has not flushed a progress line yet.
    let finished_flag = Arc::new(AtomicBool::new(false));
    let finished_clone = Arc::clone(&finished_flag);
    let terminated_flag = Arc::new(AtomicBool::new(false));
    let terminated_clone = Arc::clone(&terminated_flag);
    let cancel_ptr = cancel_flag as *const AtomicBool as usize;
    // Note: watcher thread is always joined before this function returns, so `cancel_flag`
    // outlives the watcher thread safely.
    let watcher_handle = std::thread::spawn(move || {
        // SAFETY: `watcher_handle.join()` is called unconditionally before `run_ffmpeg_streaming_with_binary` returns.
        let flag = unsafe { &*(cancel_ptr as *const AtomicBool) };
        while !finished_clone.load(Ordering::SeqCst) {
            if flag.load(Ordering::SeqCst) {
                if !terminated_clone.swap(true, Ordering::SeqCst) {
                    terminate_process_tree(pid);
                }
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    });

    let mut current_out_time_us: u64 = 0;
    let mut current_speed: Option<String> = None;

    if let Some(out) = stdout {
        let reader = BufReader::new(out);
        for line in reader.lines() {
            if cancel_flag.load(Ordering::SeqCst) {
                if !terminated_flag.swap(true, Ordering::SeqCst) {
                    kill_and_reap(&mut child);
                } else {
                    let _ = child.kill();
                    let _ = child.wait();
                }
                finished_flag.store(true, Ordering::SeqCst);
                let _ = watcher_handle.join();
                let _ = stderr_handle.join();
                if let Some(reg) = registry {
                    reg.unregister(job_id);
                }
                if let Some(tmp) = temp_output_path {
                    cleanup_temp_file(tmp);
                }
                return Err(FfmpegError::Cancelled);
            }

            let Ok(line) = line else {
                break;
            };
            let trimmed = line.trim();
            if let Some(val) = trimmed.strip_prefix("out_time_us=") {
                if let Ok(us) = val.parse::<i64>() {
                    if us >= 0 {
                        current_out_time_us = us as u64;
                    }
                }
            } else if let Some(val) = trimmed.strip_prefix("out_time_ms=") {
                // Note: FFmpeg's `out_time_ms` is actually microseconds in many builds
                if current_out_time_us == 0 {
                    if let Ok(us) = val.parse::<i64>() {
                        if us >= 0 {
                            current_out_time_us = us as u64;
                        }
                    }
                }
            } else if let Some(val) = trimmed.strip_prefix("speed=") {
                let s = val.trim();
                if !s.is_empty() && s != "N/A" {
                    current_speed = Some(s.to_string());
                }
            } else if let Some(val) = trimmed.strip_prefix("progress=") {
                let (progress_pct, eta_sec) = compute_progress_and_eta(
                    current_out_time_us,
                    expected_duration_sec,
                    started.elapsed().as_secs_f64(),
                    val == "end",
                );
                on_progress(FfmpegProgressUpdate {
                    out_time_us: current_out_time_us,
                    progress_pct,
                    eta_sec,
                    speed: current_speed.clone(),
                });
            }
        }
    }

    let status = child.wait();
    finished_flag.store(true, Ordering::SeqCst);
    let _ = watcher_handle.join();
    let stderr_text = stderr_handle.join().unwrap_or_default();

    if let Some(reg) = registry {
        reg.unregister(job_id);
    }

    if cancel_flag.load(Ordering::SeqCst) {
        if let Some(tmp) = temp_output_path {
            cleanup_temp_file(tmp);
        }
        return Err(FfmpegError::Cancelled);
    }

    let status = status?;
    if !status.success() {
        if let Some(tmp) = temp_output_path {
            cleanup_temp_file(tmp);
        }
        return Err(FfmpegError::ExecutionFailed {
            code: status.code(),
            stderr: stderr_text.trim().to_string(),
        });
    }

    Ok(started.elapsed().as_millis() as u64)
}

/// Runs FFmpeg with automatic hardware encoder selection and CPU fallback that preserves
/// the requested `VideoCodecFamily`.
#[allow(clippy::too_many_arguments)]
pub fn run_ffmpeg_with_hw_fallback<B, F>(
    job_id: &str,
    family: VideoCodecFamily,
    hw_mode: HardwareAccelMode,
    temp_output_path: &Path,
    expected_duration_sec: Option<f64>,
    cancel_flag: &AtomicBool,
    registry: Option<&ActiveProcessRegistry>,
    mut build_args: B,
    mut on_progress: F,
) -> Result<FfmpegRunResult, FfmpegError>
where
    B: FnMut(&str) -> Vec<String>,
    F: FnMut(FfmpegProgressUpdate),
{
    let available = get_available_hw_encoders();
    let plan = resolve_encoder_plan(family, hw_mode, available);
    run_ffmpeg_with_encoder_plan(
        job_id,
        &plan,
        temp_output_path,
        expected_duration_sec,
        cancel_flag,
        registry,
        &mut build_args,
        &mut on_progress,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn run_ffmpeg_with_encoder_plan<B, F>(
    job_id: &str,
    encoder_plan: &[String],
    temp_output_path: &Path,
    expected_duration_sec: Option<f64>,
    cancel_flag: &AtomicBool,
    registry: Option<&ActiveProcessRegistry>,
    build_args: &mut B,
    on_progress: &mut F,
) -> Result<FfmpegRunResult, FfmpegError>
where
    B: FnMut(&str) -> Vec<String>,
    F: FnMut(FfmpegProgressUpdate),
{
    let mut last_error: Option<FfmpegError> = None;
    let mut fallback_reason: Option<String> = None;

    for (idx, encoder) in encoder_plan.iter().enumerate() {
        let args = build_args(encoder);
        match run_ffmpeg_streaming(
            job_id,
            &args,
            Some(temp_output_path),
            expected_duration_sec,
            cancel_flag,
            registry,
            |update| on_progress(update),
        ) {
            Ok(elapsed_ms) => {
                return Ok(FfmpegRunResult {
                    encoder_used: encoder.clone(),
                    fallback_used: idx > 0,
                    fallback_reason,
                    elapsed_ms,
                });
            }
            Err(FfmpegError::Cancelled) => {
                return Err(FfmpegError::Cancelled);
            }
            Err(err) => {
                cleanup_temp_file(temp_output_path);
                let has_next = idx + 1 < encoder_plan.len();
                if has_next {
                    fallback_reason = Some(format!("{} failed: {}", encoder, err));
                    last_error = Some(err);
                    continue;
                }
                return Err(err);
            }
        }
    }

    Err(last_error.unwrap_or(FfmpegError::ExecutionFailed {
        code: None,
        stderr: "No encoder candidates available".to_string(),
    }))
}

fn compute_progress_and_eta(
    out_time_us: u64,
    expected_duration_sec: Option<f64>,
    elapsed_sec: f64,
    is_end: bool,
) -> (Option<u8>, Option<u32>) {
    if is_end {
        return (Some(99), Some(0));
    }
    let Some(dur) = expected_duration_sec else {
        return (None, None);
    };
    if dur <= 0.0 || !dur.is_finite() {
        return (None, None);
    }
    let out_sec = out_time_us as f64 / 1_000_000.0;
    let ratio = (out_sec / dur).clamp(0.0, 0.99);
    let pct = (ratio * 100.0).round() as u8;
    let eta = if ratio > 0.02 && elapsed_sec > 0.2 {
        let total_est = elapsed_sec / ratio;
        let remaining = (total_est - elapsed_sec).max(0.0);
        Some(remaining.round() as u32)
    } else {
        None
    };
    (Some(pct.min(99)), eta)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoder_plan_preserves_codec_family_on_auto_and_cpu_only() {
        let hw = AvailableHwEncoders {
            h264: vec!["h264_nvenc".to_string(), "h264_amf".to_string()],
            h265: vec!["hevc_amf".to_string()],
            vp9: vec![],
        };

        assert_eq!(
            resolve_encoder_plan(VideoCodecFamily::H264, HardwareAccelMode::Auto, &hw),
            vec!["h264_nvenc", "libx264"]
        );
        assert_eq!(
            resolve_encoder_plan(VideoCodecFamily::H264, HardwareAccelMode::CpuOnly, &hw),
            vec!["libx264"]
        );
        assert_eq!(
            resolve_encoder_plan(VideoCodecFamily::H265, HardwareAccelMode::Auto, &hw),
            vec!["hevc_amf", "libx265"]
        );
        assert_eq!(
            resolve_encoder_plan(VideoCodecFamily::Vp9, HardwareAccelMode::Auto, &hw),
            vec!["libvpx-vp9"]
        );
    }

    #[test]
    fn fraction_fps_parser_handles_standard_rates() {
        assert_eq!(parse_fraction_fps("30/1"), Some(30.0));
        assert_eq!(parse_fraction_fps("30000/1001"), Some(29.97));
        assert_eq!(parse_fraction_fps("0/0"), None);
        assert_eq!(parse_fraction_fps(""), None);
    }

    #[test]
    fn progress_and_eta_calculation_clamps_properly() {
        let (pct, eta) = compute_progress_and_eta(5_000_000, Some(10.0), 2.0, false);
        assert_eq!(pct, Some(50));
        assert_eq!(eta, Some(2));

        let (end_pct, end_eta) = compute_progress_and_eta(10_000_000, Some(10.0), 4.0, true);
        assert_eq!(end_pct, Some(99));
        assert_eq!(end_eta, Some(0));
    }
}
