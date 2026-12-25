use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::engines::image::{inspect_image, ImageConvertOptions};
use crate::files::{default_output_dir, open_in_explorer, validate_output_dir};
use crate::jobs::JobManager;
use crate::storage::{HistoryRecord, JobRecord, NewJob, NewJobInput, Storage};

pub struct AppState {
    pub storage: Arc<Storage>,
    pub jobs: Arc<JobManager>,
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
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnqueueImageJobRequest {
    pub source_path: String,
    pub options: ImageConvertOptions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingsDto {
    pub theme: String,
    pub default_output_dir: String,
    pub max_concurrency: u8,
    pub reduced_motion: bool,
    pub reduced_transparency: bool,
    pub hardware_acceleration: String,
}

impl Default for AppSettingsDto {
    fn default() -> Self {
        Self {
            theme: "light".to_string(),
            default_output_dir: default_output_dir().display().to_string(),
            max_concurrency: 1,
            reduced_motion: false,
            reduced_transparency: false,
            hardware_acceleration: "auto".to_string(),
        }
    }
}

#[tauri::command]
pub fn get_capabilities() -> Vec<EngineCapability> {
    vec![
        EngineCapability {
            id: "image".to_string(),
            name: "Rust Image + WebP Engine".to_string(),
            version: Some("image 0.25 + webp 0.3".to_string()),
            status: "connected".to_string(),
            notes: Some("Native WebP, JPEG (alpha fill), and PNG lossless conversion & resize".to_string()),
        },
        EngineCapability {
            id: "ffmpeg".to_string(),
            name: "FFmpeg / FFprobe".to_string(),
            version: None,
            status: "not_connected".to_string(),
            notes: Some("Scheduled for Phase 3 (Video & Audio Studio)".to_string()),
        },
        EngineCapability {
            id: "pdf".to_string(),
            name: "PDF Engine (lopdf)".to_string(),
            version: None,
            status: "not_connected".to_string(),
            notes: Some("Scheduled for Phase 4 (PDF Studio)".to_string()),
        },
        EngineCapability {
            id: "ytdlp".to_string(),
            name: "Downloader (yt-dlp)".to_string(),
            version: None,
            status: "not_connected".to_string(),
            notes: Some("Scheduled for Phase 5 (Downloader)".to_string()),
        },
    ]
}

#[tauri::command]
pub fn inspect_input(path: String) -> Result<InspectedInputDto, String> {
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
            })
        }
        "mp4" | "mov" | "mkv" | "webm" | "avi" => {
            let size_bytes = std::fs::metadata(&pb).map(|m| m.len()).unwrap_or(0);
            let name = pb
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("video")
                .to_string();
            Ok(InspectedInputDto {
                id: format!("in-{}", uuid::Uuid::new_v4()),
                name,
                path,
                size_bytes,
                kind: "video".to_string(),
                mime_type: "video/mp4".to_string(),
                width: None,
                height: None,
                has_alpha: None,
            })
        }
        "mp3" | "wav" | "flac" | "aac" | "m4a" | "ogg" => {
            let size_bytes = std::fs::metadata(&pb).map(|m| m.len()).unwrap_or(0);
            let name = pb
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("audio")
                .to_string();
            Ok(InspectedInputDto {
                id: format!("in-{}", uuid::Uuid::new_v4()),
                name,
                path,
                size_bytes,
                kind: "audio".to_string(),
                mime_type: "audio/mpeg".to_string(),
                width: None,
                height: None,
                has_alpha: None,
            })
        }
        "pdf" => {
            let size_bytes = std::fs::metadata(&pb).map(|m| m.len()).unwrap_or(0);
            let name = pb
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("document.pdf")
                .to_string();
            Ok(InspectedInputDto {
                id: format!("in-{}", uuid::Uuid::new_v4()),
                name,
                path,
                size_bytes,
                kind: "pdf".to_string(),
                mime_type: "application/pdf".to_string(),
                width: None,
                height: None,
                has_alpha: None,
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
            })
        }
    }
}

#[tauri::command]
pub fn enqueue_job(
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
pub fn list_jobs(state: State<'_, AppState>) -> Result<Vec<JobRecord>, String> {
    state.storage.list_jobs().map_err(|e| e.to_string())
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
pub fn list_history(state: State<'_, AppState>) -> Result<Vec<HistoryRecord>, String> {
    state.storage.list_history().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_history_item(state: State<'_, AppState>, history_id: String) -> Result<(), String> {
    state
        .storage
        .delete_history_item(&history_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clear_history(state: State<'_, AppState>, ids: Vec<String>) -> Result<usize, String> {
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
    validate_output_dir(&pb).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettingsDto, String> {
    if let Some(raw) = state
        .storage
        .get_setting("app_settings")
        .map_err(|e| e.to_string())?
    {
        if let Ok(parsed) = serde_json::from_str::<AppSettingsDto>(&raw) {
            return Ok(parsed);
        }
    }
    Ok(AppSettingsDto::default())
}

#[tauri::command]
pub fn save_settings(
    state: State<'_, AppState>,
    settings: AppSettingsDto,
) -> Result<AppSettingsDto, String> {
    let raw = serde_json::to_string(&settings).map_err(|e| e.to_string())?;
    state
        .storage
        .set_setting("app_settings", &raw)
        .map_err(|e| e.to_string())?;
    Ok(settings)
}
