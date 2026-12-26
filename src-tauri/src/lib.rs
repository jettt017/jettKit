pub mod commands;
pub mod engines;
pub mod files;
pub mod jobs;
pub mod storage;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tauri::{Emitter, Manager, WindowEvent};

use crate::commands::AppState;
use crate::engines::image::image_preview_cache_dir;
use crate::files::default_output_dir;
use crate::jobs::{JobEventSink, JobManager, JobProgressEvent};
use crate::storage::{JobRecord, Storage};

struct TauriEventSink {
    app_handle: tauri::AppHandle,
}

impl JobEventSink for TauriEventSink {
    fn emit_progress(&self, event: JobProgressEvent) {
        let _ = self.app_handle.emit("job_progress", event);
    }

    fn emit_job_updated(&self, job: JobRecord) {
        if job.status == "completed" && !job.output_dir.trim().is_empty() {
            let out_dir = PathBuf::from(&job.output_dir);
            let _ = self.app_handle.asset_protocol_scope().allow_directory(&out_dir, true);
            if !job.output_name.trim().is_empty() {
                let _ = self
                    .app_handle
                    .asset_protocol_scope()
                    .allow_file(out_dir.join(&job.output_name));
            }
        }
        let _ = self.app_handle.emit("job_updated", job);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve JettKit app data directory");
            let db_path = app_data_dir.join("jettkit.db");
            let storage = Arc::new(
                Storage::open(&db_path).expect("failed to initialize JettKit SQLite database"),
            );

            let sink = Arc::new(TauriEventSink {
                app_handle: app.handle().clone(),
            });
            let jobs = Arc::new(JobManager::start(Arc::clone(&storage), sink));

            // Dynamic assetProtocol scope initialization (strictly scoped, no global "**")
            let scope = app.asset_protocol_scope();
            let preview_dir = image_preview_cache_dir();
            let _ = scope.allow_directory(&preview_dir, true);
            let _ = scope.allow_directory(default_output_dir(), true);
            if let Ok(Some(raw)) = storage.get_setting("app_settings") {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                    if let Some(dir) = val.get("defaultOutputDir").and_then(|v| v.as_str()) {
                        if !dir.trim().is_empty() {
                            let _ = scope.allow_directory(PathBuf::from(dir), true);
                        }
                    }
                }
            }
            if let Ok(history_items) = storage.list_history() {
                for item in history_items {
                    if !item.output_dir.trim().is_empty() {
                        let out_dir = PathBuf::from(&item.output_dir);
                        let _ = scope.allow_directory(&out_dir, true);
                        if !item.output_name.trim().is_empty() {
                            let _ = scope.allow_file(out_dir.join(&item.output_name));
                        }
                    }
                }
            }

            app.manage(AppState {
                storage,
                jobs,
                allow_force_close: Arc::new(AtomicBool::new(false)),
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<AppState>();
                if !state.allow_force_close.load(Ordering::SeqCst) && state.jobs.has_active_jobs() {
                    api.prevent_close();
                    let active_count = state.storage.count_active_jobs().unwrap_or(1).max(1);
                    let _ = window.emit("app_close_requested_with_active_jobs", active_count);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_capabilities,
            commands::inspect_input,
            commands::preview_image_encode,
            commands::enqueue_job,
            commands::enqueue_video_job,
            commands::check_merge_compatibility,
            commands::enqueue_audio_job,
            commands::enqueue_pdf_job,
            commands::render_pdf_page_thumbnail,
            commands::analyze_download_url,
            commands::enqueue_download_job,
            commands::list_jobs,
            commands::cancel_job,
            commands::retry_job,
            commands::list_history,
            commands::delete_history_item,
            commands::clear_history,
            commands::open_output_folder,
            commands::validate_output_folder,
            commands::get_settings,
            commands::save_settings,
            commands::confirm_force_close_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running JettKit Tauri application");
}
