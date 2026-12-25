use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tokio::sync::mpsc;

use crate::engines::ffmpeg::ActiveProcessRegistry;
use crate::engines::image::{convert_image, ImageConvertOptions, ImageEngineError};
use crate::storage::{JobRecord, NewJob, Storage, StorageError};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobProgressEvent {
    pub id: String,
    pub status: String,
    pub stage_label: String,
    pub progress: Option<u8>,
    pub eta_sec: Option<u32>,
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

pub struct JobManager {
    storage: Arc<Storage>,
    tx: mpsc::UnboundedSender<WorkerSignal>,
    cancel_flags: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    active_processes: ActiveProcessRegistry,
    sink: Arc<dyn JobEventSink>,
}

impl JobManager {
    pub fn start(storage: Arc<Storage>, sink: Arc<dyn JobEventSink>) -> Self {
        let (tx, mut rx) = mpsc::unbounded_channel::<WorkerSignal>();
        let cancel_flags: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>> =
            Arc::new(Mutex::new(HashMap::new()));
        let active_processes = ActiveProcessRegistry::new();

        let worker_storage = Arc::clone(&storage);
        let worker_flags = Arc::clone(&cancel_flags);
        let worker_sink = Arc::clone(&sink);

        // Single-worker queue loop (default maxConcurrency = 1 for heavy jobs)
        let worker_loop = async move {
            loop {
                // Drain all queued jobs sequentially before waiting for next wake signal
                while let Ok(Some(job_id)) = worker_storage.next_queued_job_id() {
                    process_single_job(&worker_storage, &worker_flags, &worker_sink, &job_id).await;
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
            sink,
        };
        let _ = manager.tx.send(WorkerSignal::Wake);
        manager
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
            self.storage.update_job_state(
                job_id,
                "cancelled",
                "Cancelled",
                None,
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

        Ok(existing)
    }

    pub fn retry(&self, job_id: &str, new_output_dir: Option<&str>) -> Result<JobRecord, StorageError> {
        let updated = self.storage.requeue_job(job_id, new_output_dir)?;
        self.sink.emit_job_updated(updated.clone());
        let _ = self.tx.send(WorkerSignal::Wake);
        Ok(updated)
    }
}

async fn process_single_job(
    storage: &Arc<Storage>,
    cancel_flags: &Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    sink: &Arc<dyn JobEventSink>,
    job_id: &str,
) {
    let job = match storage.get_job(job_id) {
        Ok(Some(j)) => j,
        _ => return,
    };

    if job.status != "queued" {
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

    let result = if job.operation == "image_convert" {
        let parsed_options: Result<ImageConvertOptions, _> =
            serde_json::from_str(&job.options_json);
        match parsed_options {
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
        }
    } else {
        Err(ImageEngineError::UnsupportedFormat(job.operation.clone()))
    };

    if let Ok(mut map) = cancel_flags.lock() {
        map.remove(job_id);
    }

    match result {
        Ok(out) => {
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
        Err(ImageEngineError::Cancelled) => {
            let _ = storage.update_job_state(
                job_id,
                "cancelled",
                "Cancelled",
                None,
                None,
                None,
                None,
            );
        }
        Err(err) => {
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
    }

    if let Ok(Some(final_job)) = storage.get_job(job_id) {
        sink.emit_job_updated(final_job);
    }
}
