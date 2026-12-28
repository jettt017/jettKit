use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tokio::sync::mpsc;

use crate::engines::audio::{process_audio, AudioEngineError, AudioJobOptions};
use crate::engines::downloader::{
    cleanup_job_download_temp, download_media, execute_download_with_binaries,
    get_yt_dlp_binary_for_execution, DownloadMediaOptions, DownloadMediaResult, DownloadStage,
    DownloaderError, SupportedPlatform, ValidatedUrl,
};
use crate::engines::ffmpeg::{get_ffmpeg_binaries, ActiveProcessRegistry, HardwareAccelMode};
use crate::engines::image::{convert_image, ImageConvertOptions, ImageEngineError};
use crate::engines::pdf::{process_pdf_job, PdfEngineError, PdfJobOptions};
use crate::engines::video::{process_video, VideoEngineError, VideoJobOptions};
use crate::files::validate_output_dir;
use crate::storage::{JobRecord, NewJob, Storage, StorageError};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobProgressEvent {
    pub id: String,
    pub status: String,
    pub stage_label: String,
    pub progress: Option<u8>,
    pub eta_sec: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed_bytes_per_sec: Option<f64>,
}

pub trait JobEventSink: Send + Sync + 'static {
    fn emit_progress(&self, event: JobProgressEvent);
    fn emit_job_updated(&self, job: JobRecord);
}

pub struct NoopEventSink;

impl JobEventSink for NoopEventSink {
    fn emit_progress(&self, _event: JobProgressEvent) {}
    fn emit_job_updated(&self, _job: JobRecord) {}
}

enum WorkerSignal {
    Wake,
}

pub const DEFAULT_MAX_CONCURRENCY: usize = 1;
pub const MAX_ALLOWED_CONCURRENCY: usize = 2;

pub fn clamp_concurrency(val: usize) -> usize {
    val.clamp(DEFAULT_MAX_CONCURRENCY, MAX_ALLOWED_CONCURRENCY)
}

fn read_max_concurrency(storage: &Storage) -> usize {
    if let Ok(Some(raw)) = storage.get_setting("app_settings") {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(n) = val.get("maxConcurrency").and_then(|v| v.as_u64()) {
                return clamp_concurrency(n as usize);
            }
        }
    }
    DEFAULT_MAX_CONCURRENCY
}

pub struct JobManager {
    storage: Arc<Storage>,
    tx: mpsc::UnboundedSender<WorkerSignal>,
    cancel_flags: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    active_processes: ActiveProcessRegistry,
    max_concurrency: Arc<AtomicUsize>,
    active_workers: Arc<AtomicUsize>,
    sink: Arc<dyn JobEventSink>,
}

impl JobManager {
    pub fn start(storage: Arc<Storage>, sink: Arc<dyn JobEventSink>) -> Self {
        Self::start_internal(storage, sink, false)
    }

    /// Test-only constructor that allows `http://127.0.0.1:` loopback URLs for deterministic
    /// end-to-end Downloader Queue + Retry integration tests without weakening production URL checks.
    #[doc(hidden)]
    pub fn start_for_loopback_test(storage: Arc<Storage>, sink: Arc<dyn JobEventSink>) -> Self {
        Self::start_internal(storage, sink, true)
    }

    fn start_internal(
        storage: Arc<Storage>,
        sink: Arc<dyn JobEventSink>,
        allow_loopback_downloads: bool,
    ) -> Self {
        let (tx, mut rx) = mpsc::unbounded_channel::<WorkerSignal>();
        let cancel_flags: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>> =
            Arc::new(Mutex::new(HashMap::new()));
        let active_processes = ActiveProcessRegistry::new();
        let initial_concurrency = read_max_concurrency(&storage);
        let max_concurrency = Arc::new(AtomicUsize::new(initial_concurrency));
        let active_workers = Arc::new(AtomicUsize::new(0));

        let worker_storage = Arc::clone(&storage);
        let worker_flags = Arc::clone(&cancel_flags);
        let worker_processes = active_processes.clone();
        let worker_sink = Arc::clone(&sink);
        let worker_max = Arc::clone(&max_concurrency);
        let worker_active = Arc::clone(&active_workers);
        let worker_tx = tx.clone();

        // Bounded heavy-job queue dispatcher (default max_concurrency = 1, max = 2).
        // Sleeps completely on rx.recv().await when idle (0% CPU, no background polling).
        let worker_loop = async move {
            loop {
                loop {
                    let limit = clamp_concurrency(worker_max.load(Ordering::SeqCst));
                    let current = worker_active.load(Ordering::SeqCst);
                    if current >= limit {
                        break;
                    }

                    let claimed = match worker_storage.claim_next_queued_job() {
                        Ok(Some(id)) => id,
                        _ => break,
                    };

                    worker_active.fetch_add(1, Ordering::SeqCst);
                    let job_storage = Arc::clone(&worker_storage);
                    let job_flags = Arc::clone(&worker_flags);
                    let job_processes = worker_processes.clone();
                    let job_sink = Arc::clone(&worker_sink);
                    let job_active = Arc::clone(&worker_active);
                    let job_tx = worker_tx.clone();

                    let task = async move {
                        process_single_job(
                            &job_storage,
                            &job_flags,
                            &job_processes,
                            &job_sink,
                            &claimed,
                            allow_loopback_downloads,
                        )
                        .await;
                        job_active.fetch_sub(1, Ordering::SeqCst);
                        let _ = job_tx.send(WorkerSignal::Wake);
                    };

                    if let Ok(handle) = tokio::runtime::Handle::try_current() {
                        handle.spawn(task);
                    } else {
                        tauri::async_runtime::spawn(task);
                    }
                }

                if rx.recv().await.is_none() {
                    break;
                }
            }
        };

        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            handle.spawn(worker_loop);
        } else {
            tauri::async_runtime::spawn(worker_loop);
        }

        let manager = Self {
            storage,
            tx,
            cancel_flags,
            active_processes,
            max_concurrency,
            active_workers,
            sink,
        };
        let _ = manager.tx.send(WorkerSignal::Wake);
        manager
    }

    pub fn max_concurrency(&self) -> usize {
        clamp_concurrency(self.max_concurrency.load(Ordering::SeqCst))
    }

    pub fn set_max_concurrency(&self, max: usize) -> usize {
        let clamped = clamp_concurrency(max);
        self.max_concurrency.store(clamped, Ordering::SeqCst);
        let _ = self.tx.send(WorkerSignal::Wake);
        clamped
    }

    pub fn active_worker_count(&self) -> usize {
        self.active_workers.load(Ordering::SeqCst)
    }

    pub fn has_active_jobs(&self) -> bool {
        if self.active_workers.load(Ordering::SeqCst) > 0 {
            return true;
        }
        self.storage.count_active_jobs().unwrap_or(0) > 0
    }

    /// Cleanly cancels all currently running/validating jobs and terminates their child process trees.
    pub fn cancel_all_active(&self) -> usize {
        let mut cancelled = 0usize;
        if let Ok(flags) = self.cancel_flags.lock() {
            for (job_id, flag) in flags.iter() {
                flag.store(true, Ordering::SeqCst);
                self.active_processes.terminate_job(job_id);
                let _ = self.storage.update_job_state(
                    job_id,
                    "cancelled",
                    "Cancelled on exit",
                    None,
                    None,
                    None,
                    None,
                );
                cancelled += 1;
            }
        }
        cancelled
    }

    pub fn active_processes(&self) -> ActiveProcessRegistry {
        self.active_processes.clone()
    }

    pub fn enqueue(&self, new_job: &NewJob) -> Result<JobRecord, StorageError> {
        let record = self.storage.insert_job(new_job)?;
        self.sink.emit_job_updated(record.clone());
        let _ = self.tx.send(WorkerSignal::Wake);
        Ok(record)
    }

    /// Batch-ready enqueue helper: inserts multiple jobs into the persistent queue
    /// and wakes the single heavy-job worker once.
    pub fn enqueue_batch(&self, new_jobs: &[NewJob]) -> Result<Vec<JobRecord>, StorageError> {
        let mut records = Vec::with_capacity(new_jobs.len());
        for new_job in new_jobs {
            let record = self.storage.insert_job(new_job)?;
            self.sink.emit_job_updated(record.clone());
            records.push(record);
        }
        if !records.is_empty() {
            let _ = self.tx.send(WorkerSignal::Wake);
        }
        Ok(records)
    }

    pub fn cancel(&self, job_id: &str) -> Result<JobRecord, StorageError> {
        let existing = self
            .storage
            .get_job(job_id)?
            .ok_or_else(|| StorageError::NotFound(job_id.to_string()))?;

        if existing.status == "queued" {
            if existing.operation == "media_download" {
                cleanup_job_download_temp(&PathBuf::from(&existing.output_dir), job_id);
            }
            self.storage.update_job_state(
                job_id,
                "cancelled",
                "Cancelled by user",
                None,
                None,
                None,
                Some("cancelled"),
            )?;
            let updated = self
                .storage
                .get_job(job_id)?
                .ok_or_else(|| StorageError::NotFound(job_id.to_string()))?;
            self.sink.emit_job_updated(updated.clone());
            return Ok(updated);
        }

        if existing.status == "running" || existing.status == "validating" {
            if let Ok(flags) = self.cancel_flags.lock() {
                if let Some(flag) = flags.get(job_id) {
                    flag.store(true, Ordering::SeqCst);
                }
            }
            self.active_processes.terminate_job(job_id);
            self.storage.update_job_state(
                job_id,
                "cancelling",
                "Cancelling...",
                existing.progress,
                None,
                None,
                None,
            )?;
            let updated = self
                .storage
                .get_job(job_id)?
                .ok_or_else(|| StorageError::NotFound(job_id.to_string()))?;
            self.sink.emit_job_updated(updated.clone());
            return Ok(updated);
        }

        if existing.operation == "media_download"
            && matches!(existing.status.as_str(), "failed" | "interrupted" | "cancelled")
        {
            cleanup_job_download_temp(&PathBuf::from(&existing.output_dir), job_id);
        }

        Ok(existing)
    }

    pub fn retry(&self, job_id: &str, new_output_dir: Option<&str>) -> Result<JobRecord, StorageError> {
        let updated = self.storage.requeue_job(job_id, new_output_dir)?;
        self.sink.emit_job_updated(updated.clone());
        let _ = self.tx.send(WorkerSignal::Wake);
        Ok(updated)
    }
}

enum UnifiedJobResult {
    Image(Result<crate::engines::image::ImageConvertOutput, ImageEngineError>),
    Video(Result<crate::engines::video::VideoProcessOutput, VideoEngineError>),
    Audio(Result<crate::engines::audio::AudioProcessOutput, AudioEngineError>),
    Pdf(Result<crate::engines::pdf::PdfJobOutput, PdfEngineError>),
    Download(Result<DownloadMediaResult, DownloaderError>),
}

fn read_hw_accel_mode(storage: &Storage) -> HardwareAccelMode {
    if let Ok(Some(raw)) = storage.get_setting("app_settings") {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(hw) = val.get("hardwareAcceleration").and_then(|v| v.as_str()) {
                return HardwareAccelMode::from_setting(hw);
            }
        }
    }
    HardwareAccelMode::Auto
}

async fn process_single_job(
    storage: &Arc<Storage>,
    cancel_flags: &Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    active_processes: &ActiveProcessRegistry,
    sink: &Arc<dyn JobEventSink>,
    job_id: &str,
    allow_loopback_downloads: bool,
) {
    let job = match storage.get_job(job_id) {
        Ok(Some(j)) => j,
        _ => return,
    };

    if job.status != "queued" && job.status != "running" {
        return;
    }

    let cancel_flag = Arc::new(AtomicBool::new(false));
    if let Ok(mut map) = cancel_flags.lock() {
        map.insert(job_id.to_string(), Arc::clone(&cancel_flag));
    }

    let _ = storage.update_job_state(job_id, "running", "Starting...", Some(5), None, None, None);
    if let Ok(Some(updated)) = storage.get_job(job_id) {
        sink.emit_job_updated(updated);
    }

    // Pre-flight output directory write permission check before invoking any heavy engine.
    if let Err(err) = validate_output_dir(&PathBuf::from(&job.output_dir)) {
        let msg = format!(
            "Output folder is not writable ({}): {}",
            job.output_dir, err
        );
        let _ = storage.update_job_state(
            job_id,
            "failed",
            "Output folder unavailable",
            None,
            None,
            Some(&msg),
            Some("output_folder_unavailable"),
        );
        if let Ok(mut map) = cancel_flags.lock() {
            map.remove(job_id);
        }
        if let Ok(Some(updated)) = storage.get_job(job_id) {
            sink.emit_job_updated(updated);
        }
        return;
    }

    let result = if job.operation == "image_convert" {
        let parsed_options: Result<ImageConvertOptions, _> =
            serde_json::from_str(&job.options_json);
        let img_res = match parsed_options {
            Ok(mut opts) => {
                opts.output_dir = job.output_dir.clone();
                let source_path = PathBuf::from(&job.source_path);
                let job_id_owned = job_id.to_string();
                let flag_clone = Arc::clone(&cancel_flag);
                let storage_clone = Arc::clone(storage);
                let sink_clone = Arc::clone(sink);

                tokio::task::spawn_blocking(move || {
                    let mut last_emit = Instant::now() - Duration::from_secs(1);
                    convert_image(
                        &job_id_owned,
                        &source_path,
                        &opts,
                        &flag_clone,
                        |stage, progress| {
                            let status = if stage.starts_with("Validating") {
                                "validating"
                            } else {
                                "running"
                            };
                            let _ = storage_clone.update_job_state(
                                &job_id_owned,
                                status,
                                stage,
                                Some(progress),
                                None,
                                None,
                                None,
                            );
                            // Throttle progress events (~10/sec max, always emit validating/100%)
                            if last_emit.elapsed() >= Duration::from_millis(100)
                                || progress >= 92
                            {
                                last_emit = Instant::now();
                                sink_clone.emit_progress(JobProgressEvent {
                                    id: job_id_owned.clone(),
                                    status: status.to_string(),
                                    stage_label: stage.to_string(),
                                    progress: Some(progress),
                                    eta_sec: None,
                                    speed_bytes_per_sec: None,
                                });
                            }
                        },
                    )
                })
                .await
                .unwrap_or_else(|e| Err(ImageEngineError::Encode(e.to_string())))
            }
            Err(e) => Err(ImageEngineError::Decode(format!(
                "Invalid job options: {}",
                e
            ))),
        };
        UnifiedJobResult::Image(img_res)
    } else if matches!(
        job.operation.as_str(),
        "video_compress" | "video_convert" | "video_trim" | "video_merge" | "video_extract_audio"
    ) {
        let parsed_options: Result<VideoJobOptions, _> = serde_json::from_str(&job.options_json);
        let vid_res = match parsed_options {
            Ok(mut opts) => {
                opts.output_dir = job.output_dir.clone();
                let source_path = PathBuf::from(&job.source_path);
                let job_id_owned = job_id.to_string();
                let flag_clone = Arc::clone(&cancel_flag);
                let storage_clone = Arc::clone(storage);
                let sink_clone = Arc::clone(sink);
                let registry_clone = active_processes.clone();
                let hw_mode = read_hw_accel_mode(storage);

                tokio::task::spawn_blocking(move || {
                    let mut last_emit = Instant::now() - Duration::from_secs(1);
                    process_video(
                        &job_id_owned,
                        &source_path,
                        &opts,
                        hw_mode,
                        &flag_clone,
                        Some(&registry_clone),
                        |stage, progress, eta_sec| {
                            let status = if stage.starts_with("Validating") {
                                "validating"
                            } else {
                                "running"
                            };
                            let _ = storage_clone.update_job_state(
                                &job_id_owned,
                                status,
                                stage,
                                progress,
                                eta_sec,
                                None,
                                None,
                            );
                            if last_emit.elapsed() >= Duration::from_millis(120)
                                || progress.unwrap_or(0) >= 95
                            {
                                last_emit = Instant::now();
                                sink_clone.emit_progress(JobProgressEvent {
                                    id: job_id_owned.clone(),
                                    status: status.to_string(),
                                    stage_label: stage.to_string(),
                                    progress,
                                    eta_sec,
                                    speed_bytes_per_sec: None,
                                });
                            }
                        },
                    )
                })
                .await
                .unwrap_or_else(|e| Err(VideoEngineError::Validation(e.to_string())))
            }
            Err(e) => Err(VideoEngineError::InvalidOptions(format!(
                "Invalid video job options: {}",
                e
            ))),
        };
        UnifiedJobResult::Video(vid_res)
    } else if matches!(
        job.operation.as_str(),
        "audio_convert" | "audio_compress" | "audio_trim" | "audio_merge"
    ) {
        let parsed_options: Result<AudioJobOptions, _> = serde_json::from_str(&job.options_json);
        let aud_res = match parsed_options {
            Ok(mut opts) => {
                opts.output_dir = job.output_dir.clone();
                let source_path = PathBuf::from(&job.source_path);
                let job_id_owned = job_id.to_string();
                let flag_clone = Arc::clone(&cancel_flag);
                let storage_clone = Arc::clone(storage);
                let sink_clone = Arc::clone(sink);
                let registry_clone = active_processes.clone();

                tokio::task::spawn_blocking(move || {
                    let mut last_emit = Instant::now() - Duration::from_secs(1);
                    process_audio(
                        &job_id_owned,
                        &source_path,
                        &opts,
                        &flag_clone,
                        Some(&registry_clone),
                        |stage, progress, eta_sec| {
                            let status = if stage.starts_with("Validating") {
                                "validating"
                            } else {
                                "running"
                            };
                            let _ = storage_clone.update_job_state(
                                &job_id_owned,
                                status,
                                stage,
                                progress,
                                eta_sec,
                                None,
                                None,
                            );
                            if last_emit.elapsed() >= Duration::from_millis(120)
                                || progress.unwrap_or(0) >= 95
                            {
                                last_emit = Instant::now();
                                sink_clone.emit_progress(JobProgressEvent {
                                    id: job_id_owned.clone(),
                                    status: status.to_string(),
                                    stage_label: stage.to_string(),
                                    progress,
                                    eta_sec,
                                    speed_bytes_per_sec: None,
                                });
                            }
                        },
                    )
                })
                .await
                .unwrap_or_else(|e| Err(AudioEngineError::Validation(e.to_string())))
            }
            Err(e) => Err(AudioEngineError::InvalidOptions(format!(
                "Invalid audio job options: {}",
                e
            ))),
        };
        UnifiedJobResult::Audio(aud_res)
    } else if matches!(
        job.operation.as_str(),
        "pdf_merge"
            | "pdf_split"
            | "pdf_reorder"
            | "pdf_rotate"
            | "pdf_images_to_pdf"
            | "pdf_to_images"
            | "pdf_compress"
    ) {
        let parsed_options: Result<PdfJobOptions, _> = serde_json::from_str(&job.options_json);
        let pdf_res = match parsed_options {
            Ok(mut opts) => {
                opts.output_dir = job.output_dir.clone();
                let source_path = PathBuf::from(&job.source_path);
                let job_id_owned = job_id.to_string();
                let flag_clone = Arc::clone(&cancel_flag);
                let storage_clone = Arc::clone(storage);
                let sink_clone = Arc::clone(sink);

                tokio::task::spawn_blocking(move || {
                    let mut last_emit = Instant::now() - Duration::from_secs(1);
                    process_pdf_job(
                        &job_id_owned,
                        &source_path,
                        &opts,
                        &flag_clone,
                        |stage, progress| {
                            let status = if stage.starts_with("Validating") {
                                "validating"
                            } else {
                                "running"
                            };
                            let _ = storage_clone.update_job_state(
                                &job_id_owned,
                                status,
                                stage,
                                Some(progress),
                                None,
                                None,
                                None,
                            );
                            if last_emit.elapsed() >= Duration::from_millis(100) || progress >= 95 {
                                last_emit = Instant::now();
                                sink_clone.emit_progress(JobProgressEvent {
                                    id: job_id_owned.clone(),
                                    status: status.to_string(),
                                    stage_label: stage.to_string(),
                                    progress: Some(progress),
                                    eta_sec: None,
                                    speed_bytes_per_sec: None,
                                });
                            }
                        },
                    )
                })
                .await
                .unwrap_or_else(|e| Err(PdfEngineError::Validation(e.to_string())))
            }
            Err(e) => Err(PdfEngineError::InvalidInput(format!(
                "Invalid PDF job options: {}",
                e
            ))),
        };
        UnifiedJobResult::Pdf(pdf_res)
    } else if job.operation == "media_download" {
        let parsed_options: Result<DownloadMediaOptions, _> =
            serde_json::from_str(&job.options_json);
        let dl_res = match parsed_options {
            Ok(mut opts) => {
                opts.output_dir = PathBuf::from(&job.output_dir);
                let job_id_owned = job_id.to_string();
                let flag_clone = Arc::clone(&cancel_flag);
                let storage_clone = Arc::clone(storage);
                let sink_clone = Arc::clone(sink);
                let registry_clone = active_processes.clone();

                tokio::task::spawn_blocking(move || {
                    let mut progress_cb = |update: crate::engines::downloader::DownloadProgressUpdate| {
                        let status = match update.stage {
                            DownloadStage::Validating => "validating",
                            _ => "running",
                        };
                        let _ = storage_clone.update_job_state(
                            &job_id_owned,
                            status,
                            &update.stage_label,
                            update.progress,
                            update.eta_sec,
                            None,
                            None,
                        );
                        sink_clone.emit_progress(JobProgressEvent {
                            id: job_id_owned.clone(),
                            status: status.to_string(),
                            stage_label: update.stage_label,
                            progress: update.progress,
                            eta_sec: update.eta_sec,
                            speed_bytes_per_sec: update.speed_bytes_per_sec,
                        });
                    };

                    if allow_loopback_downloads && opts.url.starts_with("http://127.0.0.1:") {
                        let validated = ValidatedUrl {
                            raw_url: opts.url.clone(),
                            sanitized_url: opts.url.clone(),
                            platform: SupportedPlatform::Youtube,
                            host: "127.0.0.1".to_string(),
                        };
                        let yt_bin = get_yt_dlp_binary_for_execution();
                        execute_download_with_binaries(
                            &job_id_owned,
                            &validated,
                            &opts,
                            yt_bin.as_ref(),
                            get_ffmpeg_binaries(),
                            &flag_clone,
                            Some(&registry_clone),
                            &mut progress_cb,
                        )
                    } else {
                        download_media(
                            &job_id_owned,
                            &opts,
                            &flag_clone,
                            Some(&registry_clone),
                            &mut progress_cb,
                        )
                    }
                })
                .await
                .unwrap_or_else(|e| Err(DownloaderError::ProcessError(e.to_string())))
            }
            Err(e) => Err(DownloaderError::ParseError(format!(
                "Invalid download job options: {}",
                e
            ))),
        };
        UnifiedJobResult::Download(dl_res)
    } else {
        UnifiedJobResult::Image(Err(ImageEngineError::UnsupportedFormat(
            job.operation.clone(),
        )))
    };

    if let Ok(mut map) = cancel_flags.lock() {
        map.remove(job_id);
    }

    match result {
        UnifiedJobResult::Image(Ok(out)) => {
            let output_id = format!("out-{}", uuid::Uuid::new_v4());
            let dims = format!("{}×{}", out.width, out.height);
            let _ = storage.record_output(
                &output_id,
                job_id,
                &out.output_name,
                &out.output_path.display().to_string(),
                &job.output_dir,
                out.output_bytes,
                Some(&dims),
            );
            let _ = storage.update_job_state(
                job_id,
                "completed",
                "Completed",
                Some(100),
                None,
                None,
                None,
            );
        }
        UnifiedJobResult::Image(Err(ImageEngineError::Cancelled))
        | UnifiedJobResult::Video(Err(VideoEngineError::Cancelled))
        | UnifiedJobResult::Audio(Err(AudioEngineError::Cancelled))
        | UnifiedJobResult::Pdf(Err(PdfEngineError::Cancelled))
        | UnifiedJobResult::Download(Err(DownloaderError::Cancelled)) => {
            let _ = storage.update_job_state(
                job_id,
                "cancelled",
                "Cancelled by user",
                None,
                None,
                None,
                Some("cancelled"),
            );
        }
        UnifiedJobResult::Image(Err(err)) => {
            let error_code = match &err {
                ImageEngineError::OutputDir(_) => "output_folder_unavailable",
                ImageEngineError::Decode(_) => "decode_error",
                _ => "unknown",
            };
            let _ = storage.update_job_state(
                job_id,
                "failed",
                "Failed",
                None,
                None,
                Some(&err.to_string()),
                Some(error_code),
            );
        }
        UnifiedJobResult::Video(Ok(out)) => {
            let output_id = format!("out-{}", uuid::Uuid::new_v4());
            let dims = match (out.width, out.height) {
                (Some(w), Some(h)) => Some(format!("{}×{}", w, h)),
                _ => None,
            };
            let _ = storage.record_output(
                &output_id,
                job_id,
                &out.output_name,
                &out.output_path.display().to_string(),
                &job.output_dir,
                out.output_bytes,
                dims.as_deref(),
            );
            let final_stage = if out.exceeded_target {
                "Completed (exceeded target size)"
            } else {
                "Completed"
            };
            let _ = storage.update_job_state(
                job_id,
                "completed",
                final_stage,
                Some(100),
                Some(0),
                None,
                None,
            );
        }
        UnifiedJobResult::Video(Err(err)) => {
            let error_code = match &err {
                VideoEngineError::OutputDir(_) => "output_folder_unavailable",
                VideoEngineError::InvalidOptions(_) => "decode_error",
                _ => "unknown",
            };
            let _ = storage.update_job_state(
                job_id,
                "failed",
                "Failed",
                None,
                None,
                Some(&err.to_string()),
                Some(error_code),
            );
        }
        UnifiedJobResult::Audio(Ok(out)) => {
            let output_id = format!("out-{}", uuid::Uuid::new_v4());
            let _ = storage.record_output(
                &output_id,
                job_id,
                &out.output_name,
                &out.output_path.display().to_string(),
                &job.output_dir,
                out.output_bytes,
                None,
            );
            let _ = storage.update_job_state(
                job_id,
                "completed",
                "Completed",
                Some(100),
                Some(0),
                None,
                None,
            );
        }
        UnifiedJobResult::Audio(Err(err)) => {
            let error_code = match &err {
                AudioEngineError::OutputDir(_) => "output_folder_unavailable",
                AudioEngineError::InvalidOptions(_) => "decode_error",
                _ => "unknown",
            };
            let _ = storage.update_job_state(
                job_id,
                "failed",
                "Failed",
                None,
                None,
                Some(&err.to_string()),
                Some(error_code),
            );
        }
        UnifiedJobResult::Pdf(Ok(out)) => {
            let output_id = format!("out-{}", uuid::Uuid::new_v4());
            let _ = storage.record_output(
                &output_id,
                job_id,
                &out.output_name,
                &out.output_path.display().to_string(),
                &job.output_dir,
                out.output_bytes,
                out.detail.as_deref(),
            );
            let _ = storage.update_job_state(
                job_id,
                "completed",
                &out.stage_label,
                Some(100),
                Some(0),
                None,
                None,
            );
        }
        UnifiedJobResult::Pdf(Err(err)) => {
            let error_code = match &err {
                PdfEngineError::OutputDir(_) => "output_folder_unavailable",
                PdfEngineError::Decode(_) => "decode_error",
                PdfEngineError::Encrypted(_) => "pdf_encrypted",
                PdfEngineError::PdfiumUnavailable(_) => "pdfium_unavailable",
                _ => "unknown",
            };
            let _ = storage.update_job_state(
                job_id,
                "failed",
                "Failed",
                None,
                None,
                Some(&err.to_string()),
                Some(error_code),
            );
        }
        UnifiedJobResult::Download(Ok(out)) => {
            let output_id = format!("out-{}", uuid::Uuid::new_v4());
            let dims = match (out.width, out.height) {
                (Some(w), Some(h)) => Some(format!("{}×{}", w, h)),
                _ => out.audio_codec.clone(),
            };
            let _ = storage.record_output(
                &output_id,
                job_id,
                &out.file_name,
                &out.output_path.display().to_string(),
                &job.output_dir,
                out.size_bytes,
                dims.as_deref(),
            );
            let _ = storage.update_job_state(
                job_id,
                "completed",
                "Completed",
                Some(100),
                Some(0),
                None,
                None,
            );
        }
        UnifiedJobResult::Download(Err(err)) => {
            let error_code = match &err {
                DownloaderError::InvalidOutputPath(_) => "output_folder_unavailable",
                other => other.code(),
            };
            let _ = storage.update_job_state(
                job_id,
                "failed",
                "Failed",
                None,
                None,
                Some(&err.to_string()),
                Some(error_code),
            );
        }
    }

    if let Ok(Some(final_job)) = storage.get_job(job_id) {
        sink.emit_job_updated(final_job);
    }
}
