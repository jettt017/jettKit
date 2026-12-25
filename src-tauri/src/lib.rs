pub mod commands;
pub mod engines;
pub mod files;
pub mod jobs;
pub mod storage;

use std::sync::Arc;

use tauri::{Emitter, Manager};

use crate::commands::AppState;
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

            app.manage(AppState { storage, jobs });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_capabilities,
            commands::inspect_input,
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running JettKit Tauri application");
}
