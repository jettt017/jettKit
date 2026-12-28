use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tauri::{Emitter, Manager, State};

use crate::engines::audio::AudioJobOptions;
use crate::engines::downloader::{
    analyze_url_with_progress, get_downloader_capabilities, refresh_downloader_capabilities,
    validate_and_sanitize_url, AudioOutputFormat, DownloadAnalysisResult, DownloadMediaMode,
    DownloadMediaOptions, QualityPresetId,
};
use crate::engines::ffmpeg::{
    get_ffmpeg_binaries, get_ffmpeg_discovery_report, probe_media, FfmpegProbeStatus,
};
use crate::engines::image::{
    generate_image_preview, image_preview_cache_dir, inspect_image, ImageConvertOptions,
    ImagePreviewOptions, ImagePreviewResult,
};
use crate::engines::pdf::{
    encode_base64, get_pdf_capabilities, inspect_pdf, render_pdf_thumbnail, PdfJobOptions,
};
use crate::engines::video::{
    check_video_merge_compatibility, VideoJobOptions, VideoMergeCompatibility,
};
use crate::files::{default_output_dir, open_in_explorer, validate_output_dir};
use crate::jobs::JobManager;
use crate::services::thumbnail_service::{
    AudioWaveformResult, FilmstripFrame, ThumbnailCacheStats, ThumbnailRequest, ThumbnailResult,
    ThumbnailService, VideoFilmstripResult,
};
use crate::storage::{HistoryRecord, JobRecord, NewJob, NewJobInput, Storage};

pub struct AppState {
    pub storage: Arc<Storage>,
    pub jobs: Arc<JobManager>,
    pub thumbnails: Arc<ThumbnailService>,
    pub analysis_cancellations: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    pub allow_force_close: Arc<AtomicBool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadAnalysisProgressEvent {
    pub request_id: String,
    pub stage: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoFilmstripFrameEvent {
    pub request_id: String,
    pub frame: FilmstripFrame,
}

fn allow_asset_file(app: &tauri::AppHandle, path: &Path) {
    let _ = app.asset_protocol_scope().allow_file(path);
}

fn allow_preview_cache_dir(app: &tauri::AppHandle) {
    let _ = app
        .asset_protocol_scope()
        .allow_directory(&image_preview_cache_dir(), false);
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineCapability {
    pub id: String,
    pub name: String,
    pub version: Option<String>,
    pub status: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InspectedInputDto {
    pub id: String,
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub kind: String,
    pub mime_type: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub has_alpha: Option<bool>,
    pub duration_sec: Option<f64>,
    pub audio_bitrate_kbps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_sample_rate_hz: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_channels: Option<u32>,
    pub has_audio: Option<bool>,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub fps: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_encrypted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_signature: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pdf_warnings: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnqueueImageJobRequest {
    pub source_path: String,
    pub options: ImageConvertOptions,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnqueueVideoJobRequest {
    pub source_path: String,
    pub options: VideoJobOptions,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnqueueAudioJobRequest {
    pub source_path: String,
    pub options: AudioJobOptions,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnqueuePdfJobRequest {
    pub source_path: String,
    pub options: PdfJobOptions,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnqueueDownloadJobRequest {
    pub url: String,
    pub title: Option<String>,
    #[serde(default)]
    pub mode: DownloadMediaMode,
    #[serde(default = "default_download_quality")]
    pub quality: QualityPresetId,
    #[serde(default)]
    pub audio_format: AudioOutputFormat,
    #[serde(default)]
    pub custom_filename: Option<String>,
    pub output_dir: String,
    #[serde(default)]
    pub estimated_bytes: Option<u64>,
    #[serde(default)]
    pub thumbnail_path: Option<String>,
}

fn default_download_quality() -> QualityPresetId {
    QualityPresetId::BestAvailable
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfThumbnailResponseDto {
    pub page: u32,
    pub width_px: u32,
    pub height_px: u32,
    pub data_url: String,
    pub cache_hit: bool,
}

fn default_transparency_mode() -> String {
    "system".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingsDto {
    pub theme: String,
    pub default_output_dir: String,
    pub max_concurrency: u8,
    pub reduced_motion: bool,
    #[serde(default)]
    pub reduced_transparency: bool,
    #[serde(default = "default_transparency_mode")]
    pub transparency_mode: String,
    pub hardware_acceleration: String,
}

impl AppSettingsDto {
    /// Normalizes settings values to safe bounds and maintains backward compatibility
    /// between legacy `reducedTransparency` boolean and `transparencyMode` (`system`/`full`/`reduced`).
    pub fn normalize(mut self, legacy_missing_mode: bool) -> Self {
        if !matches!(self.theme.as_str(), "system" | "light" | "dark") {
            self.theme = "light".to_string();
        }
        if self.default_output_dir.trim().is_empty() {
            self.default_output_dir = default_output_dir().display().to_string();
        }
        self.max_concurrency = self.max_concurrency.clamp(1, 2);

        if legacy_missing_mode {
            self.transparency_mode = if self.reduced_transparency {
                "reduced".to_string()
            } else {
                "system".to_string()
            };
        } else if !matches!(self.transparency_mode.as_str(), "system" | "full" | "reduced") {
            self.transparency_mode = if self.reduced_transparency {
                "reduced".to_string()
            } else {
                "system".to_string()
            };
        }
        self.reduced_transparency = self.transparency_mode == "reduced";

        if !matches!(self.hardware_acceleration.as_str(), "auto" | "cpu_only") {
            self.hardware_acceleration = "auto".to_string();
        }
        self
    }
}

impl Default for AppSettingsDto {
    fn default() -> Self {
        Self {
            theme: "light".to_string(),
            default_output_dir: default_output_dir().display().to_string(),
            max_concurrency: 1,
            reduced_motion: false,
            reduced_transparency: false,
            transparency_mode: "system".to_string(),
            hardware_acceleration: "auto".to_string(),
        }
    }
}

#[tauri::command]
pub fn get_capabilities(force_refresh: Option<bool>) -> Vec<EngineCapability> {
    let ffmpeg_report = get_ffmpeg_discovery_report();
    let ffmpeg_cap = match &ffmpeg_report.binaries {
        Some(bins) => EngineCapability {
            id: "ffmpeg".to_string(),
            name: "FFmpeg / FFprobe".to_string(),
            version: bins.version.clone(),
            status: "connected".to_string(),
            notes: Some(format!(
                "{} detected (Video Studio & Audio Studio native active)",
                bins.source.display_label()
            )),
        },
        None => {
            let (status, notes) = match ffmpeg_report.status {
                FfmpegProbeStatus::DllMissing => (
                    "error".to_string(),
                    format!("[dll_missing] {}", ffmpeg_report.detail),
                ),
                FfmpegProbeStatus::ExecutionFailure => (
                    "error".to_string(),
                    format!("[execution_failure] {}", ffmpeg_report.detail),
                ),
                FfmpegProbeStatus::FileMissing | FfmpegProbeStatus::Ok => (
                    "unavailable".to_string(),
                    format!(
                        "[file_missing] {} Image Studio remains available locally.",
                        ffmpeg_report.detail
                    ),
                ),
            };
            EngineCapability {
                id: "ffmpeg".to_string(),
                name: "FFmpeg / FFprobe".to_string(),
                version: None,
                status,
                notes: Some(notes),
            }
        }
    };

    let pdf_caps = get_pdf_capabilities();
    let pdf_cap = EngineCapability {
        id: "pdf".to_string(),
        name: if pdf_caps.pdfium_available {
            "PDF Engine (lopdf + PDFium)".to_string()
        } else {
            "PDF Engine (lopdf)".to_string()
        },
        version: Some(format!("lopdf {}", pdf_caps.lopdf_version)),
        status: "connected".to_string(),
        notes: Some(pdf_caps.notes.clone()),
    };

    let ytdlp_caps = if force_refresh.unwrap_or(false) {
        refresh_downloader_capabilities()
    } else {
        get_downloader_capabilities()
    };
    let ytdlp_cap = EngineCapability {
        id: "ytdlp".to_string(),
        name: "Downloader (yt-dlp)".to_string(),
        version: ytdlp_caps.version.clone(),
        status: if ytdlp_caps.available {
            "connected".to_string()
        } else if ytdlp_caps.binary_path.is_some() {
            "error".to_string()
        } else {
            "unavailable".to_string()
        },
        notes: Some(ytdlp_caps.notes.clone()),
    };

    vec![
        EngineCapability {
            id: "image".to_string(),
            name: "Rust Image + WebP Engine".to_string(),
            version: Some("image 0.25 + webp 0.3".to_string()),
            status: "connected".to_string(),
            notes: Some("Native WebP, JPEG (alpha fill), and PNG lossless conversion & resize".to_string()),
        },
        ffmpeg_cap,
        pdf_cap,
        ytdlp_cap,
    ]
}

#[tauri::command]
pub fn inspect_input(app: tauri::AppHandle, path: String) -> Result<InspectedInputDto, String> {
    let pb = PathBuf::from(&path);
    if !pb.is_file() {
        return Err(format!("File not found: {}", path));
    }
    allow_asset_file(&app, &pb);
    inspect_input_path(path)
}

pub fn inspect_input_path(path: String) -> Result<InspectedInputDto, String> {
    let pb = PathBuf::from(&path);
    if !pb.exists() {
        return Err(format!("File not found: {}", path));
    }

    let ext = pb
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "png" | "webp" | "jpg" | "jpeg" => {
            let info = inspect_image(&pb).map_err(|e| e.to_string())?;
            Ok(InspectedInputDto {
                id: format!("in-{}", uuid::Uuid::new_v4()),
                name: info.name,
                path: info.path,
                size_bytes: info.size_bytes,
                kind: "image".to_string(),
                mime_type: info.mime_type,
                width: Some(info.width),
                height: Some(info.height),
                has_alpha: Some(info.has_alpha),
                duration_sec: None,
                audio_bitrate_kbps: None,
                audio_sample_rate_hz: None,
                audio_channels: None,
                has_audio: None,
                video_codec: None,
                audio_codec: None,
                fps: None,
                page_count: None,
                is_encrypted: None,
                has_signature: None,
                pdf_warnings: None,
            })
        }
        "mp4" | "mov" | "mkv" | "webm" | "avi" | "m4v" | "flv" | "wmv" => {
            let name = pb
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("video")
                .to_string();
            let mime_type = match ext.as_str() {
                "webm" => "video/webm",
                "mov" => "video/quicktime",
                "mkv" => "video/x-matroska",
                "avi" => "video/x-msvideo",
                _ => "video/mp4",
            }
            .to_string();

            match probe_media(&pb) {
                Ok(probed) => Ok(InspectedInputDto {
                    id: format!("in-{}", uuid::Uuid::new_v4()),
                    name,
                    path,
                    size_bytes: probed.size_bytes,
                    kind: "video".to_string(),
                    mime_type,
                    width: probed.width,
                    height: probed.height,
                    has_alpha: None,
                    duration_sec: probed.duration_sec,
                    audio_bitrate_kbps: probed.audio_bitrate_kbps,
                    audio_sample_rate_hz: probed.sample_rate_hz,
                    audio_channels: probed.channels,
                    has_audio: Some(probed.has_audio),
                    video_codec: probed.video_codec,
                    audio_codec: probed.audio_codec,
                    fps: probed.fps,
                    page_count: None,
                    is_encrypted: None,
                    has_signature: None,
                    pdf_warnings: None,
                }),
                Err(crate::engines::ffmpeg::FfmpegError::FfprobeNotFound) => {
                    let size_bytes = std::fs::metadata(&pb).map(|m| m.len()).unwrap_or(0);
                    Ok(InspectedInputDto {
                        id: format!("in-{}", uuid::Uuid::new_v4()),
                        name,
                        path,
                        size_bytes,
                        kind: "video".to_string(),
                        mime_type,
                        width: None,
                        height: None,
                        has_alpha: None,
                        duration_sec: None,
                        audio_bitrate_kbps: None,
                        audio_sample_rate_hz: None,
                        audio_channels: None,
                        has_audio: None,
                        video_codec: None,
                        audio_codec: None,
                        fps: None,
                        page_count: None,
                        is_encrypted: None,
                        has_signature: None,
                        pdf_warnings: None,
                    })
                }
                Err(err) => Err(err.to_string()),
            }
        }
        "mp3" | "wav" | "flac" | "aac" | "m4a" | "ogg" | "opus" | "wma" => {
            let name = pb
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("audio")
                .to_string();
            let mime_type = match ext.as_str() {
                "wav" => "audio/wav",
                "flac" => "audio/flac",
                "aac" | "m4a" => "audio/mp4",
                "ogg" | "opus" => "audio/ogg",
                _ => "audio/mpeg",
            }
            .to_string();

            match probe_media(&pb) {
                Ok(probed) => Ok(InspectedInputDto {
                    id: format!("in-{}", uuid::Uuid::new_v4()),
                    name,
                    path,
                    size_bytes: probed.size_bytes,
                    kind: "audio".to_string(),
                    mime_type,
                    width: None,
                    height: None,
                    has_alpha: None,
                    duration_sec: probed.duration_sec,
                    audio_bitrate_kbps: probed.audio_bitrate_kbps,
                    audio_sample_rate_hz: probed.sample_rate_hz,
                    audio_channels: probed.channels,
                    has_audio: Some(probed.has_audio),
                    video_codec: None,
                    audio_codec: probed.audio_codec,
                    fps: None,
                    page_count: None,
                    is_encrypted: None,
                    has_signature: None,
                    pdf_warnings: None,
                }),
                Err(crate::engines::ffmpeg::FfmpegError::FfprobeNotFound) => {
                    let size_bytes = std::fs::metadata(&pb).map(|m| m.len()).unwrap_or(0);
                    Ok(InspectedInputDto {
                        id: format!("in-{}", uuid::Uuid::new_v4()),
                        name,
                        path,
                        size_bytes,
                        kind: "audio".to_string(),
                        mime_type,
                        width: None,
                        height: None,
                        has_alpha: None,
                        duration_sec: None,
                        audio_bitrate_kbps: None,
                        audio_sample_rate_hz: None,
                        audio_channels: None,
                        has_audio: None,
                        video_codec: None,
                        audio_codec: None,
                        fps: None,
                        page_count: None,
                        is_encrypted: None,
                        has_signature: None,
                        pdf_warnings: None,
                    })
                }
                Err(err) => Err(err.to_string()),
            }
        }
        "pdf" => {
            let info = inspect_pdf(&pb).map_err(|e| e.to_string())?;
            Ok(InspectedInputDto {
                id: format!("in-{}", uuid::Uuid::new_v4()),
                name: info.name,
                path: info.path,
                size_bytes: info.size_bytes,
                kind: "pdf".to_string(),
                mime_type: "application/pdf".to_string(),
                width: None,
                height: None,
                has_alpha: None,
                duration_sec: None,
                audio_bitrate_kbps: None,
                audio_sample_rate_hz: None,
                audio_channels: None,
                has_audio: None,
                video_codec: None,
                audio_codec: None,
                fps: None,
                page_count: Some(info.page_count),
                is_encrypted: Some(info.is_encrypted),
                has_signature: Some(info.has_signature),
                pdf_warnings: if info.warnings.is_empty() {
                    None
                } else {
                    Some(info.warnings)
                },
            })
        }
        _ => {
            let size_bytes = std::fs::metadata(&pb).map(|m| m.len()).unwrap_or(0);
            let name = pb
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file")
                .to_string();
            Ok(InspectedInputDto {
                id: format!("in-{}", uuid::Uuid::new_v4()),
                name,
                path,
                size_bytes,
                kind: "unknown".to_string(),
                mime_type: "application/octet-stream".to_string(),
                width: None,
                height: None,
                has_alpha: None,
                duration_sec: None,
                audio_bitrate_kbps: None,
                audio_sample_rate_hz: None,
                audio_channels: None,
                has_audio: None,
                video_codec: None,
                audio_codec: None,
                fps: None,
                page_count: None,
                is_encrypted: None,
                has_signature: None,
                pdf_warnings: None,
            })
        }
    }
}

#[tauri::command]
pub async fn preview_image_encode(
    app: tauri::AppHandle,
    source_path: String,
    options: ImagePreviewOptions,
) -> Result<ImagePreviewResult, String> {
    let pb = PathBuf::from(&source_path);
    if !pb.exists() {
        return Err(format!("Source image not found: {}", source_path));
    }
    allow_asset_file(&app, &pb);
    allow_preview_cache_dir(&app);

    let result = tokio::task::spawn_blocking(move || {
        generate_image_preview(&pb, &options).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("Image preview task failed: {}", e))??;

    allow_asset_file(&app, &PathBuf::from(&result.preview_path));
    Ok(result)
}

#[tauri::command]
pub fn enqueue_job(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    request: EnqueueImageJobRequest,
) -> Result<JobRecord, String> {
    let normalized_fmt = request.options.target_format.trim().to_lowercase();
    let format_label = match normalized_fmt.as_str() {
        "webp" => "WebP",
        "jpeg" | "jpg" => "JPEG",
        "png" => "PNG",
        _ => {
            return Err(format!(
                "Unsupported image target format: {}. Supported formats: WebP, JPEG, PNG.",
                request.options.target_format
            ));
        }
    };

    let source_pb = PathBuf::from(&request.source_path);
    let inspected = inspect_image(&source_pb).map_err(|e| e.to_string())?;

    let output_dir = if request.options.output_dir.trim().is_empty() {
        default_output_dir().display().to_string()
    } else {
        request.options.output_dir.clone()
    };

    let mut normalized_options = request.options.clone();
    normalized_options.target_format = normalized_fmt;
    normalized_options.output_dir = output_dir.clone();
    allow_asset_file(&app, &source_pb);
    let options_json = serde_json::to_string(&normalized_options).map_err(|e| e.to_string())?;

    let job_id = format!("job-{}", uuid::Uuid::new_v4());
    let new_job = NewJob {
        id: job_id,
        title: inspected.name.clone(),
        operation: "image_convert".to_string(),
        operation_label: format!("Convert image to {}", format_label),
        output_dir,
        options_json,
        input: NewJobInput {
            id: format!("in-{}", uuid::Uuid::new_v4()),
            source_name: inspected.name,
            source_path: inspected.path,
            size_bytes: inspected.size_bytes,
            mime_type: inspected.mime_type,
            width: Some(inspected.width),
            height: Some(inspected.height),
            has_alpha: Some(inspected.has_alpha),
        },
    };

    state.jobs.enqueue(&new_job).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn enqueue_video_job(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    request: EnqueueVideoJobRequest,
) -> Result<JobRecord, String> {
    if get_ffmpeg_binaries().is_none() {
        return Err(
            "FFmpeg/FFprobe not found in Windows PATH. Please install FFmpeg to use Video Studio."
                .to_string(),
        );
    }

    let source_pb = PathBuf::from(&request.source_path);
    if !source_pb.exists() {
        return Err(format!("Video file not found: {}", request.source_path));
    }

    let probed = probe_media(&source_pb).map_err(|e| e.to_string())?;
    let name = source_pb
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("video.mp4")
        .to_string();

    let mode = request.options.mode.trim().to_ascii_lowercase();
    let (operation, operation_label) = match mode.as_str() {
        "compress" => ("video_compress", "Compress video"),
        "convert" => ("video_convert", "Convert video"),
        "trim" => ("video_trim", "Trim video"),
        "merge" => ("video_merge", "Merge videos"),
        "extract_audio" => ("video_extract_audio", "Extract audio"),
        other => {
            return Err(format!("Unsupported video mode: {}", other));
        }
    };

    if mode == "merge" {
        let count = request
            .options
            .merge_paths
            .as_ref()
            .map(|list| list.len())
            .unwrap_or(0);
        if count < 2 {
            return Err("Video merge requires at least 2 video files.".to_string());
        }
    }

    let output_dir = if request.options.output_dir.trim().is_empty() {
        default_output_dir().display().to_string()
    } else {
        request.options.output_dir.clone()
    };

    let mut normalized_options = request.options.clone();
    normalized_options.mode = mode;
    normalized_options.output_dir = output_dir.clone();
    allow_asset_file(&app, &source_pb);
    if let Some(paths) = &normalized_options.merge_paths {
        for p in paths {
            allow_asset_file(&app, &PathBuf::from(p));
        }
    }
    let options_json = serde_json::to_string(&normalized_options).map_err(|e| e.to_string())?;

    let job_id = format!("job-{}", uuid::Uuid::new_v4());
    let new_job = NewJob {
        id: job_id,
        title: name.clone(),
        operation: operation.to_string(),
        operation_label: operation_label.to_string(),
        output_dir,
        options_json,
        input: NewJobInput {
            id: format!("in-{}", uuid::Uuid::new_v4()),
            source_name: name,
            source_path: request.source_path,
            size_bytes: probed.size_bytes,
            mime_type: "video/mp4".to_string(),
            width: probed.width,
            height: probed.height,
            has_alpha: None,
        },
    };

    state.jobs.enqueue(&new_job).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn check_merge_compatibility(paths: Vec<String>) -> Result<VideoMergeCompatibility, String> {
    if get_ffmpeg_binaries().is_none() {
        return Err(
            "FFmpeg/FFprobe not found in Windows PATH. Please install FFmpeg to check merge compatibility."
                .to_string(),
        );
    }
    let path_bufs: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    let (compat, _) = check_video_merge_compatibility(&path_bufs).map_err(|e| e.to_string())?;
    Ok(compat)
}

#[tauri::command]
pub fn enqueue_audio_job(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    request: EnqueueAudioJobRequest,
) -> Result<JobRecord, String> {
    if get_ffmpeg_binaries().is_none() {
        return Err(
            "FFmpeg/FFprobe not found in Windows PATH. Please install FFmpeg to use Audio Studio."
                .to_string(),
        );
    }

    let source_pb = PathBuf::from(&request.source_path);
    if !source_pb.exists() {
        return Err(format!("Audio file not found: {}", request.source_path));
    }

    let probed = probe_media(&source_pb).map_err(|e| e.to_string())?;
    if !probed.has_audio {
        return Err("Selected file does not contain an audio stream.".to_string());
    }

    let name = source_pb
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("audio.wav")
        .to_string();

    let mode = request.options.mode.trim().to_ascii_lowercase();
    let fmt_upper = request.options.format.trim().to_ascii_uppercase();
    let (operation, operation_label) = match mode.as_str() {
        "convert" => ("audio_convert", format!("Convert audio to {}", fmt_upper)),
        "compress" => ("audio_compress", format!("Compress audio ({})", fmt_upper)),
        "trim" => ("audio_trim", format!("Trim audio ({})", fmt_upper)),
        "merge" => ("audio_merge", format!("Merge audio ({})", fmt_upper)),
        other => {
            return Err(format!("Unsupported audio mode: {}", other));
        }
    };

    let output_dir = if request.options.output_dir.trim().is_empty() {
        default_output_dir().display().to_string()
    } else {
        request.options.output_dir.clone()
    };

    let mut normalized_options = request.options.clone();
    normalized_options.mode = mode;
    normalized_options.output_dir = output_dir.clone();
    allow_asset_file(&app, &source_pb);
    if let Some(paths) = &normalized_options.merge_paths {
        for p in paths {
            allow_asset_file(&app, &PathBuf::from(p));
        }
    }
    let options_json = serde_json::to_string(&normalized_options).map_err(|e| e.to_string())?;

    let job_id = format!("job-{}", uuid::Uuid::new_v4());
    let new_job = NewJob {
        id: job_id,
        title: name.clone(),
        operation: operation.to_string(),
        operation_label,
        output_dir,
        options_json,
        input: NewJobInput {
            id: format!("in-{}", uuid::Uuid::new_v4()),
            source_name: name,
            source_path: request.source_path,
            size_bytes: probed.size_bytes,
            mime_type: "audio/mpeg".to_string(),
            width: None,
            height: None,
            has_alpha: None,
        },
    };

    state.jobs.enqueue(&new_job).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn enqueue_pdf_job(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    request: EnqueuePdfJobRequest,
) -> Result<JobRecord, String> {
    let mode = request.options.mode.trim().to_ascii_lowercase();
    let (operation, operation_label) = match mode.as_str() {
        "merge" => ("pdf_merge", "Merge PDFs"),
        "split" => ("pdf_split", "Split PDF"),
        "reorder" => ("pdf_reorder", "Reorder PDF pages"),
        "rotate" => ("pdf_rotate", "Rotate PDF pages"),
        "images_to_pdf" => ("pdf_images_to_pdf", "Images to PDF"),
        "pdf_to_images" => ("pdf_to_images", "Export PDF to images"),
        "compress" => ("pdf_compress", "Compress PDF"),
        other => {
            return Err(format!("Unsupported PDF mode: {}", other));
        }
    };

    if mode == "pdf_to_images" && !get_pdf_capabilities().pdfium_available {
        return Err(
            "PDFium runtime (pdfium.dll) is not available locally. PDF-to-Images export requires pdfium.dll."
                .to_string(),
        );
    }

    let source_pb = PathBuf::from(&request.source_path);
    if !source_pb.exists() {
        return Err(format!("Source file not found: {}", request.source_path));
    }

    let (source_name, size_bytes, mime_type) = if mode == "images_to_pdf" {
        let count = request
            .options
            .merge_paths
            .as_ref()
            .map(|v| v.len())
            .unwrap_or(1);
        if count == 0 {
            return Err("Images to PDF requires at least 1 image file.".to_string());
        }
        let name = source_pb
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("images")
            .to_string();
        let bytes: u64 = if let Some(paths) = &request.options.merge_paths {
            paths
                .iter()
                .map(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0))
                .sum()
        } else {
            std::fs::metadata(&source_pb).map(|m| m.len()).unwrap_or(0)
        };
        (name, bytes, "image/png".to_string())
    } else {
        let mut total_merge_bytes: Option<u64> = None;
        if mode == "merge" {
            let count = request
                .options
                .merge_paths
                .as_ref()
                .map(|v| v.len())
                .unwrap_or(0);
            if count < 2 {
                return Err("PDF merge requires at least 2 PDF files.".to_string());
            }
            if let Some(paths) = &request.options.merge_paths {
                let mut sum: u64 = 0;
                for p in paths {
                    let info = inspect_pdf(&PathBuf::from(p)).map_err(|e| e.to_string())?;
                    if info.is_encrypted {
                        return Err(format!(
                            "PDF \"{}\" is encrypted/password-protected and cannot be modified.",
                            info.name
                        ));
                    }
                    sum = sum.saturating_add(info.size_bytes);
                }
                total_merge_bytes = Some(sum);
            }
        }
        let inspected = inspect_pdf(&source_pb).map_err(|e| e.to_string())?;
        if inspected.is_encrypted {
            return Err(format!(
                "PDF \"{}\" is encrypted/password-protected and cannot be modified.",
                inspected.name
            ));
        }
        (
            inspected.name,
            total_merge_bytes.unwrap_or(inspected.size_bytes),
            "application/pdf".to_string(),
        )
    };

    let output_dir = if request.options.output_dir.trim().is_empty() {
        default_output_dir().display().to_string()
    } else {
        request.options.output_dir.clone()
    };

    let mut normalized_options = request.options.clone();
    normalized_options.mode = mode;
    normalized_options.output_dir = output_dir.clone();
    allow_asset_file(&app, &source_pb);
    if let Some(paths) = &normalized_options.merge_paths {
        for p in paths {
            allow_asset_file(&app, &PathBuf::from(p));
        }
    }
    let options_json = serde_json::to_string(&normalized_options).map_err(|e| e.to_string())?;

    let job_id = format!("job-{}", uuid::Uuid::new_v4());
    let new_job = NewJob {
        id: job_id,
        title: source_name.clone(),
        operation: operation.to_string(),
        operation_label: operation_label.to_string(),
        output_dir,
        options_json,
        input: NewJobInput {
            id: format!("in-{}", uuid::Uuid::new_v4()),
            source_name,
            source_path: request.source_path,
            size_bytes,
            mime_type,
            width: None,
            height: None,
            has_alpha: None,
        },
    };

    state.jobs.enqueue(&new_job).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn render_pdf_page_thumbnail(
    path: String,
    page: u32,
    max_width: Option<u32>,
) -> Result<PdfThumbnailResponseDto, String> {
    let width = max_width.unwrap_or(280).clamp(64, 1200);
    tokio::task::spawn_blocking(move || {
        let pb = PathBuf::from(&path);
        let thumb = render_pdf_thumbnail(&pb, page, width)
            .map_err(|e| format!("[{}] {}", e.error_code(), e))?;
        let b64 = encode_base64(&thumb.bytes);
        Ok(PdfThumbnailResponseDto {
            page: thumb.page,
            width_px: thumb.width_px,
            height_px: thumb.height_px,
            data_url: format!("data:{};base64,{}", thumb.mime_type, b64),
            cache_hit: thumb.cache_hit,
        })
    })
    .await
    .map_err(|e| format!("Thumbnail render task failed: {}", e))?
}

#[tauri::command]
pub async fn get_media_thumbnail(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    request: ThumbnailRequest,
) -> Result<ThumbnailResult, String> {
    let result = state
        .thumbnails
        .get_or_generate_local(request)
        .await
        .map_err(|e| e.to_string())?;
    if let Some(ref thumb_path) = result.thumbnail_path {
        allow_asset_file(&app, &PathBuf::from(thumb_path));
    }
    Ok(result)
}

#[tauri::command]
pub fn cancel_thumbnail_request(
    state: State<'_, AppState>,
    request_id: String,
) -> Result<bool, String> {
    Ok(state.thumbnails.cancel_request(&request_id))
}

#[tauri::command]
pub fn get_thumbnail_cache_stats(
    state: State<'_, AppState>,
) -> Result<ThumbnailCacheStats, String> {
    Ok(state.thumbnails.cache_stats())
}

#[tauri::command]
pub fn clear_thumbnail_cache(state: State<'_, AppState>) -> Result<ThumbnailCacheStats, String> {
    state.thumbnails.clear_cache().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn generate_video_filmstrip(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    path: String,
    count: Option<u32>,
    width: Option<u32>,
    request_id: Option<String>,
) -> Result<VideoFilmstripResult, String> {
    let pb = PathBuf::from(&path);
    if !pb.is_file() {
        return Err(format!("Video file not found: {}", path));
    }
    allow_asset_file(&app, &pb);

    let req_id = request_id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("fs-{}", uuid::Uuid::new_v4()));

    let app_for_cb = app.clone();
    let req_id_for_cb = req_id.clone();

    let result = state
        .thumbnails
        .generate_video_filmstrip(
            &path,
            count.unwrap_or(8),
            width.unwrap_or(180),
            Some(req_id),
            move |frame| {
                allow_asset_file(&app_for_cb, &PathBuf::from(&frame.thumbnail_path));
                let _ = app_for_cb.emit(
                    "video_filmstrip_frame",
                    VideoFilmstripFrameEvent {
                        request_id: req_id_for_cb.clone(),
                        frame: frame.clone(),
                    },
                );
            },
        )
        .await
        .map_err(|e| e.to_string())?;

    for frame in &result.frames {
        allow_asset_file(&app, &PathBuf::from(&frame.thumbnail_path));
    }

    Ok(result)
}

#[tauri::command]
pub async fn generate_audio_waveform(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    path: String,
    buckets: Option<u32>,
    request_id: Option<String>,
) -> Result<AudioWaveformResult, String> {
    let pb = PathBuf::from(&path);
    if !pb.is_file() {
        return Err(format!("Audio file not found: {}", path));
    }
    allow_asset_file(&app, &pb);

    state
        .thumbnails
        .generate_audio_waveform(&path, buckets.unwrap_or(240), request_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn analyze_download_url(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    url: String,
    request_id: Option<String>,
) -> Result<DownloadAnalysisResult, String> {
    let req_id = request_id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("an-{}", uuid::Uuid::new_v4()));

    let cancel_flag = Arc::new(AtomicBool::new(false));
    if let Ok(mut map) = state.analysis_cancellations.lock() {
        map.insert(req_id.clone(), Arc::clone(&cancel_flag));
    }

    let cancellations = Arc::clone(&state.analysis_cancellations);
    let thumbnails = Arc::clone(&state.thumbnails);
    let app_clone = app.clone();
    let req_id_clone = req_id.clone();
    let flag_clone = Arc::clone(&cancel_flag);

    let result = tokio::task::spawn_blocking(move || {
        let emit_stage = |stage: &'static str, label: &'static str| {
            let _ = app_clone.emit(
                "download_analysis_progress",
                DownloadAnalysisProgressEvent {
                    request_id: req_id_clone.clone(),
                    stage: stage.to_string(),
                    label: label.to_string(),
                },
            );
        };

        let mut analysis = analyze_url_with_progress(&url, Some(&flag_clone), emit_stage)
            .map_err(|e| format!("[{}] {}", e.code(), e))?;

        if flag_clone.load(Ordering::SeqCst) {
            return Err("[cancelled] Analysis cancelled by user.".to_string());
        }

        if !analysis.thumbnail_candidates.is_empty() {
            emit_stage("finalizing", "Finalizing preview...");
            if let Ok(thumb_res) =
                thumbnails.fetch_and_cache_remote_thumbnail(&analysis.thumbnail_candidates, 640, 360)
            {
                if let Some(ref thumb_path) = thumb_res.thumbnail_path {
                    allow_asset_file(&app_clone, &PathBuf::from(thumb_path));
                    analysis.thumbnail_path = Some(thumb_path.clone());
                }
            }
        }

        if flag_clone.load(Ordering::SeqCst) {
            return Err("[cancelled] Analysis cancelled by user.".to_string());
        }

        Ok(analysis)
    })
    .await
    .map_err(|e| format!("[process_error] Analysis task failed: {}", e))?;

    if let Ok(mut map) = cancellations.lock() {
        map.remove(&req_id);
    }

    result
}

#[tauri::command]
pub fn cancel_download_analysis(
    state: State<'_, AppState>,
    request_id: String,
) -> Result<bool, String> {
    if let Ok(map) = state.analysis_cancellations.lock() {
        if let Some(flag) = map.get(&request_id) {
            flag.store(true, Ordering::SeqCst);
            return Ok(true);
        }
    }
    Ok(false)
}

#[tauri::command]
pub fn enqueue_download_job(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    request: EnqueueDownloadJobRequest,
) -> Result<JobRecord, String> {
    let validated = validate_and_sanitize_url(&request.url)
        .map_err(|e| format!("[{}] {}", e.code(), e))?;

    let caps = get_downloader_capabilities();
    if !caps.available {
        return Err(if caps.binary_path.is_some() {
            "[engine_execution_failed] yt-dlp binary was found locally but failed to execute (possibly blocked by antivirus/security software). Local tools remain available."
                .to_string()
        } else {
            "[engine_unavailable] yt-dlp engine not found (check YT_DLP_PATH, local bin/, or Windows PATH). Local tools remain available."
                .to_string()
        });
    }
    if request.mode == DownloadMediaMode::AudioOnly && !caps.ffmpeg_merge_available {
        return Err(
            "[engine_unavailable] Local FFmpeg not found for audio extraction (MP3/M4A/Opus)."
                .to_string(),
        );
    }

    let output_dir = if request.output_dir.trim().is_empty() {
        default_output_dir().display().to_string()
    } else {
        request.output_dir.clone()
    };
    validate_output_dir(&PathBuf::from(&output_dir))
        .map_err(|e| format!("[output_folder_unavailable] {}", e))?;

    let clean_custom_filename = request
        .custom_filename
        .as_deref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let display_title: String = request
        .title
        .as_deref()
        .map(|s| s.chars().filter(|c| !c.is_control()).collect::<String>())
        .map(|s| s.trim().chars().take(200).collect::<String>())
        .filter(|s| !s.is_empty())
        .or_else(|| clean_custom_filename.clone())
        .unwrap_or_else(|| format!("{} media", validated.platform.display_name()));

    // Always persist ONLY the sanitized URL (sensitive query params stripped).
    let normalized_options = DownloadMediaOptions {
        url: validated.sanitized_url.clone(),
        output_dir: PathBuf::from(&output_dir),
        title: Some(display_title.clone()),
        mode: request.mode,
        quality: request.quality,
        audio_format: request.audio_format,
        custom_filename: clean_custom_filename.clone(),
        estimated_bytes: request.estimated_bytes,
    };
    let mut options_val = serde_json::to_value(&normalized_options).map_err(|e| e.to_string())?;
    if let Some(ref thumb) = request.thumbnail_path {
        let trimmed = thumb.trim();
        if !trimmed.is_empty() {
            let pb = PathBuf::from(trimmed);
            if pb.is_file() {
                allow_asset_file(&app, &pb);
                if let Some(obj) = options_val.as_object_mut() {
                    obj.insert(
                        "thumbnailPath".to_string(),
                        serde_json::Value::String(trimmed.to_string()),
                    );
                }
            }
        }
    }
    let options_json = serde_json::to_string(&options_val).map_err(|e| e.to_string())?;

    let operation_label = match request.mode {
        DownloadMediaMode::AudioOnly => format!(
            "Download audio ({})",
            request.audio_format.as_str().to_uppercase()
        ),
        DownloadMediaMode::Video => format!("Download video ({} MP4)", request.quality.label()),
    };

    let mime_type = match request.mode {
        DownloadMediaMode::AudioOnly => match request.audio_format {
            AudioOutputFormat::Mp3 => "audio/mpeg",
            AudioOutputFormat::M4a => "audio/mp4",
            AudioOutputFormat::Opus => "audio/ogg",
        },
        DownloadMediaMode::Video => "video/mp4",
    }
    .to_string();

    let job_id = format!("job-{}", uuid::Uuid::new_v4());
    let new_job = NewJob {
        id: job_id,
        title: display_title,
        operation: "media_download".to_string(),
        operation_label,
        output_dir,
        options_json,
        input: NewJobInput {
            id: format!("in-{}", uuid::Uuid::new_v4()),
            source_name: validated.sanitized_url.clone(),
            source_path: validated.sanitized_url,
            size_bytes: request.estimated_bytes.unwrap_or(0),
            mime_type,
            width: None,
            height: None,
            has_alpha: None,
        },
    };

    state.jobs.enqueue(&new_job).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_jobs(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<JobRecord>, String> {
    let jobs = state.storage.list_jobs().map_err(|e| e.to_string())?;
    for job in &jobs {
        if let Some(ref thumb) = job.thumbnail_path {
            let pb = PathBuf::from(thumb);
            if pb.is_file() {
                allow_asset_file(&app, &pb);
            }
        }
        if let Some(ref out) = job.output_path {
            let pb = PathBuf::from(out);
            if pb.is_file() {
                allow_asset_file(&app, &pb);
            }
        }
        if job.operation != "media_download" && !job.source_path.trim().is_empty() {
            let pb = PathBuf::from(&job.source_path);
            if pb.is_file() {
                allow_asset_file(&app, &pb);
            }
        }
    }
    Ok(jobs)
}

#[tauri::command]
pub fn cancel_job(state: State<'_, AppState>, job_id: String) -> Result<JobRecord, String> {
    state.jobs.cancel(&job_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn retry_job(
    state: State<'_, AppState>,
    job_id: String,
    new_output_dir: Option<String>,
) -> Result<JobRecord, String> {
    state
        .jobs
        .retry(&job_id, new_output_dir.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_history(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<HistoryRecord>, String> {
    let items = state.storage.list_history().map_err(|e| e.to_string())?;
    for item in &items {
        if !item.output_dir.trim().is_empty() && !item.output_name.trim().is_empty() {
            let dir = PathBuf::from(&item.output_dir);
            allow_asset_file(&app, &dir.join(&item.output_name));
        }
    }
    Ok(items)
}

#[tauri::command]
pub fn delete_history_item(state: State<'_, AppState>, history_id: String) -> Result<(), String> {
    if let Ok(paths) = state.storage.get_history_output_paths(&[history_id.clone()]) {
        for p in paths {
            state.thumbnails.invalidate_for_source(&p);
        }
    }
    state
        .storage
        .delete_history_item(&history_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clear_history(state: State<'_, AppState>, ids: Vec<String>) -> Result<usize, String> {
    if let Ok(paths) = state.storage.get_history_output_paths(&ids) {
        for p in paths {
            state.thumbnails.invalidate_for_source(&p);
        }
    }
    state.storage.clear_history(&ids).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_output_folder(dir: String, file_name: Option<String>) -> Result<(), String> {
    let pb = PathBuf::from(&dir);
    open_in_explorer(&pb, file_name.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn validate_output_folder(dir: String) -> Result<(), String> {
    let pb = PathBuf::from(&dir);
    validate_output_dir(&pb).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettingsDto, String> {
    if let Some(raw) = state
        .storage
        .get_setting("app_settings")
        .map_err(|e| e.to_string())?
    {
        let legacy_missing_mode = serde_json::from_str::<serde_json::Value>(&raw)
            .ok()
            .map(|v| v.get("transparencyMode").is_none())
            .unwrap_or(false);
        if let Ok(parsed) = serde_json::from_str::<AppSettingsDto>(&raw) {
            return Ok(parsed.normalize(legacy_missing_mode));
        }
    }
    Ok(AppSettingsDto::default())
}

#[tauri::command]
pub fn save_settings(
    state: State<'_, AppState>,
    settings: AppSettingsDto,
) -> Result<AppSettingsDto, String> {
    let normalized = settings.normalize(false);

    // Validate write permissions for the chosen default output folder before persisting.
    let out_dir_pb = PathBuf::from(&normalized.default_output_dir);
    validate_output_dir(&out_dir_pb)
        .map_err(|e| format!("Output folder is not writable: {}", e))?;

    let raw = serde_json::to_string(&normalized).map_err(|e| e.to_string())?;
    state
        .storage
        .set_setting("app_settings", &raw)
        .map_err(|e| e.to_string())?;

    // Apply concurrency limit immediately to the active JobManager (clamped 1..=2).
    state
        .jobs
        .set_max_concurrency(normalized.max_concurrency as usize);

    Ok(normalized)
}

#[tauri::command]
pub fn confirm_force_close_app(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.jobs.cancel_all_active();
    state.allow_force_close.store(true, Ordering::SeqCst);
    app.exit(0);
    Ok(())
}
