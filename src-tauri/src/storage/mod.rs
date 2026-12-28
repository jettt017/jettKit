use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use thiserror::Error;

const MIGRATION_001: &str = include_str!("../../migrations/001_initial.sql");

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Database lock poisoned")]
    LockPoisoned,
    #[error("Job not found: {0}")]
    NotFound(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobRecord {
    pub id: String,
    pub title: String,
    pub source_name: String,
    pub source_path: String,
    pub output_name: String,
    pub output_dir: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail_path: Option<String>,
    pub operation: String,
    pub operation_label: String,
    pub status: String,
    pub stage_label: String,
    pub progress: Option<u8>,
    pub eta_sec: Option<u32>,
    pub input_bytes: u64,
    pub output_bytes: Option<u64>,
    pub created_at: String,
    pub error_message: Option<String>,
    pub error_code: Option<String>,
    pub options_json: String,
    pub is_demo: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryRecord {
    pub id: String,
    pub job_id: String,
    pub source_name: String,
    pub output_name: String,
    pub output_dir: String,
    pub output_path: String,
    pub operation: String,
    pub operation_label: String,
    pub source_detail: String,
    pub dimensions: Option<String>,
    pub completed_at: String,
    pub completed_at_iso: String,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub status: String,
    pub file_exists: bool,
    pub is_demo: bool,
}

#[derive(Debug, Clone)]
pub struct NewJobInput {
    pub id: String,
    pub source_name: String,
    pub source_path: String,
    pub size_bytes: u64,
    pub mime_type: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub has_alpha: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct NewJob {
    pub id: String,
    pub title: String,
    pub operation: String,
    pub operation_label: String,
    pub output_dir: String,
    pub options_json: String,
    pub input: NewJobInput,
}

pub struct Storage {
    conn: Mutex<Connection>,
    db_path: PathBuf,
}

impl Storage {
    pub fn open(db_path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let db_path = db_path.as_ref().to_path_buf();
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(&db_path)?;
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;",
        )?;

        let storage = Self {
            conn: Mutex::new(conn),
            db_path,
        };
        storage.run_migrations()?;
        storage.mark_interrupted_jobs()?;
        Ok(storage)
    }

    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    fn run_migrations(&self) -> Result<(), StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL
            );",
        )?;

        let applied: Option<i64> = conn
            .query_row(
                "SELECT version FROM schema_migrations WHERE version = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;

        if applied.is_none() {
            conn.execute_batch(MIGRATION_001)?;
            conn.execute(
                "INSERT INTO schema_migrations (version, applied_at) VALUES (1, ?1)",
                params![Utc::now().to_rfc3339()],
            )?;
        }

        Ok(())
    }

    /// Marks any active jobs left behind after an unexpected shutdown as `interrupted`.
    pub fn mark_interrupted_jobs(&self) -> Result<usize, StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let now = Utc::now().to_rfc3339();
        let affected = conn.execute(
            "UPDATE jobs
             SET status = 'interrupted',
                 stage_label = 'Interrupted',
                 progress = NULL,
                 eta_sec = NULL,
                 error_message = 'Application closed while task was active. Retry to run again.',
                 updated_at = ?1
             WHERE status IN ('running', 'validating', 'cancelling')",
            params![now],
        )?;
        Ok(affected)
    }

    pub fn insert_job(&self, new_job: &NewJob) -> Result<JobRecord, StorageError> {
        let mut conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let now = Utc::now().to_rfc3339();
        let tx = conn.transaction()?;

        tx.execute(
            "INSERT INTO jobs (
                id, title, operation, operation_label, status, stage_label,
                progress, eta_sec, output_dir, options_json, options_version,
                error_message, error_code, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, 'queued', 'Waiting', 0, NULL, ?5, ?6, 1, NULL, NULL, ?7, ?7)",
            params![
                new_job.id,
                new_job.title,
                new_job.operation,
                new_job.operation_label,
                new_job.output_dir,
                new_job.options_json,
                now
            ],
        )?;

        tx.execute(
            "INSERT INTO job_inputs (
                id, job_id, source_name, source_path, size_bytes, mime_type, width, height, has_alpha
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                new_job.input.id,
                new_job.id,
                new_job.input.source_name,
                new_job.input.source_path,
                new_job.input.size_bytes as i64,
                new_job.input.mime_type,
                new_job.input.width.map(|v| v as i64),
                new_job.input.height.map(|v| v as i64),
                new_job.input.has_alpha.map(|b| if b { 1i64 } else { 0i64 }),
            ],
        )?;

        tx.commit()?;
        drop(conn);

        self.get_job(&new_job.id)?
            .ok_or_else(|| StorageError::NotFound(new_job.id.clone()))
    }

    pub fn get_job(&self, job_id: &str) -> Result<Option<JobRecord>, StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let mut stmt = conn.prepare(
            "SELECT
                j.id, j.title, i.source_name, i.source_path,
                COALESCE(o.output_name, '') as output_name,
                j.output_dir, j.operation, j.operation_label,
                j.status, j.stage_label, j.progress, j.eta_sec,
                i.size_bytes as input_bytes,
                o.size_bytes as output_bytes,
                j.created_at, j.error_message, j.error_code, j.options_json,
                o.output_path
             FROM jobs j
             INNER JOIN job_inputs i ON i.job_id = j.id
             LEFT JOIN outputs o ON o.job_id = j.id
             WHERE j.id = ?1
             ORDER BY o.completed_at DESC
             LIMIT 1",
        )?;

        let record = stmt
            .query_row(params![job_id], map_job_row)
            .optional()?;
        Ok(record)
    }

    pub fn list_jobs(&self) -> Result<Vec<JobRecord>, StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let mut stmt = conn.prepare(
            "SELECT
                j.id, j.title, i.source_name, i.source_path,
                COALESCE(
                    (SELECT o.output_name FROM outputs o WHERE o.job_id = j.id ORDER BY o.completed_at DESC LIMIT 1),
                    ''
                ) as output_name,
                j.output_dir, j.operation, j.operation_label,
                j.status, j.stage_label, j.progress, j.eta_sec,
                i.size_bytes as input_bytes,
                (SELECT o.size_bytes FROM outputs o WHERE o.job_id = j.id ORDER BY o.completed_at DESC LIMIT 1) as output_bytes,
                j.created_at, j.error_message, j.error_code, j.options_json,
                (SELECT o.output_path FROM outputs o WHERE o.job_id = j.id ORDER BY o.completed_at DESC LIMIT 1) as output_path
             FROM jobs j
             INNER JOIN job_inputs i ON i.job_id = j.id
             ORDER BY j.created_at DESC",
        )?;

        let rows = stmt.query_map([], map_job_row)?;
        let mut jobs = Vec::new();
        for row in rows {
            jobs.push(row?);
        }
        Ok(jobs)
    }

    pub fn next_queued_job_id(&self) -> Result<Option<String>, StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let id = conn
            .query_row(
                "SELECT id FROM jobs WHERE status = 'queued' ORDER BY created_at ASC LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        Ok(id)
    }

    /// Atomically claims the oldest queued job and transitions it to `running`
    /// so concurrent workers (max_concurrency = 2) can never pick the same job.
    pub fn claim_next_queued_job(&self) -> Result<Option<String>, StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let id: Option<String> = conn
            .query_row(
                "SELECT id FROM jobs WHERE status = 'queued' ORDER BY created_at ASC LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()?;

        if let Some(ref job_id) = id {
            let now = Utc::now().to_rfc3339();
            let affected = conn.execute(
                "UPDATE jobs
                 SET status = 'running',
                     stage_label = 'Starting...',
                     progress = 5,
                     updated_at = ?2
                 WHERE id = ?1 AND status = 'queued'",
                params![job_id, now],
            )?;
            if affected == 0 {
                return Ok(None);
            }
        }
        Ok(id)
    }

    /// Counts jobs currently in an active execution state (`running`, `validating`, `cancelling`).
    pub fn count_active_jobs(&self) -> Result<usize, StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM jobs WHERE status IN ('running', 'validating', 'cancelling')",
            [],
            |row| row.get(0),
        )?;
        Ok(count.max(0) as usize)
    }

    pub fn update_job_state(
        &self,
        job_id: &str,
        status: &str,
        stage_label: &str,
        progress: Option<u8>,
        eta_sec: Option<u32>,
        error_message: Option<&str>,
        error_code: Option<&str>,
    ) -> Result<(), StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let now = Utc::now().to_rfc3339();
        let affected = conn.execute(
            "UPDATE jobs
             SET status = ?2,
                 stage_label = ?3,
                 progress = ?4,
                 eta_sec = ?5,
                 error_message = ?6,
                 error_code = ?7,
                 updated_at = ?8
             WHERE id = ?1",
            params![
                job_id,
                status,
                stage_label,
                progress.map(|p| p as i64),
                eta_sec.map(|e| e as i64),
                error_message,
                error_code,
                now
            ],
        )?;
        if affected == 0 {
            return Err(StorageError::NotFound(job_id.to_string()));
        }
        Ok(())
    }

    pub fn record_output(
        &self,
        output_id: &str,
        job_id: &str,
        output_name: &str,
        output_path: &str,
        output_dir: &str,
        size_bytes: u64,
        dimensions: Option<&str>,
    ) -> Result<(), StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO outputs (
                id, job_id, output_name, output_path, output_dir, size_bytes, dimensions, completed_at, deleted_from_history
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0)",
            params![
                output_id,
                job_id,
                output_name,
                output_path,
                output_dir,
                size_bytes as i64,
                dimensions,
                now
            ],
        )?;
        Ok(())
    }

    pub fn requeue_job(
        &self,
        job_id: &str,
        new_output_dir: Option<&str>,
    ) -> Result<JobRecord, StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let now = Utc::now().to_rfc3339();
        let affected = if let Some(dir) = new_output_dir {
            conn.execute(
                "UPDATE jobs
                 SET status = 'queued',
                     stage_label = 'Waiting',
                     progress = 0,
                     eta_sec = NULL,
                     output_dir = ?2,
                     error_message = NULL,
                     error_code = NULL,
                     updated_at = ?3
                 WHERE id = ?1",
                params![job_id, dir, now],
            )?
        } else {
            conn.execute(
                "UPDATE jobs
                 SET status = 'queued',
                     stage_label = 'Waiting',
                     progress = 0,
                     eta_sec = NULL,
                     error_message = NULL,
                     error_code = NULL,
                     updated_at = ?2
                 WHERE id = ?1",
                params![job_id, now],
            )?
        };
        drop(conn);

        if affected == 0 {
            return Err(StorageError::NotFound(job_id.to_string()));
        }
        self.get_job(job_id)?
            .ok_or_else(|| StorageError::NotFound(job_id.to_string()))
    }

    pub fn list_history(&self) -> Result<Vec<HistoryRecord>, StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let mut stmt = conn.prepare(
            "SELECT
                o.id, o.job_id, i.source_name, o.output_name, o.output_dir, o.output_path,
                j.operation, j.operation_label, o.dimensions, o.completed_at,
                i.size_bytes as input_bytes, o.size_bytes as output_bytes, j.status
             FROM outputs o
             INNER JOIN jobs j ON j.id = o.job_id
             INNER JOIN job_inputs i ON i.job_id = j.id
             WHERE o.deleted_from_history = 0
             ORDER BY o.completed_at DESC",
        )?;

        let rows = stmt.query_map([], |row| {
            let output_path: String = row.get(5)?;
            let completed_iso: String = row.get(9)?;
            let source_name: String = row.get(2)?;
            let file_exists = Path::new(&output_path).exists();
            let completed_short = format_short_time(&completed_iso);
            Ok(HistoryRecord {
                id: row.get(0)?,
                job_id: row.get(1)?,
                source_detail: format!("From {}", source_name),
                source_name,
                output_name: row.get(3)?,
                output_dir: row.get(4)?,
                output_path,
                operation: row.get(6)?,
                operation_label: row.get(7)?,
                dimensions: row.get(8)?,
                completed_at: completed_short,
                completed_at_iso: completed_iso,
                input_bytes: row.get::<_, i64>(10)?.max(0) as u64,
                output_bytes: row.get::<_, i64>(11)?.max(0) as u64,
                status: row.get(12)?,
                file_exists,
                is_demo: false,
            })
        })?;

        let mut items = Vec::new();
        for row in rows {
            items.push(row?);
        }
        Ok(items)
    }

    pub fn get_history_output_paths(&self, ids: &[String]) -> Result<Vec<String>, StorageError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let mut paths = Vec::new();
        for id in ids {
            if let Some(p) = conn
                .query_row(
                    "SELECT output_path FROM outputs WHERE id = ?1",
                    params![id],
                    |row| row.get::<_, String>(0),
                )
                .optional()?
            {
                if !p.trim().is_empty() {
                    paths.push(p);
                }
            }
        }
        Ok(paths)
    }

    pub fn delete_history_item(&self, history_id: &str) -> Result<(), StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        conn.execute(
            "UPDATE outputs SET deleted_from_history = 1 WHERE id = ?1",
            params![history_id],
        )?;
        Ok(())
    }

    pub fn clear_history(&self, ids: &[String]) -> Result<usize, StorageError> {
        let mut conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let tx = conn.transaction()?;
        let mut total = 0usize;
        for id in ids {
            total += tx.execute(
                "UPDATE outputs SET deleted_from_history = 1 WHERE id = ?1",
                params![id],
            )?;
        }
        tx.commit()?;
        Ok(total)
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let val = conn
            .query_row(
                "SELECT value_json FROM settings WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()?;
        Ok(val)
    }

    pub fn set_setting(&self, key: &str, value_json: &str) -> Result<(), StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::LockPoisoned)?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO settings (key, value_json, updated_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
            params![key, value_json, now],
        )?;
        Ok(())
    }
}

fn derive_pending_output_name(
    title: &str,
    source_name: &str,
    operation: &str,
    options_json: &str,
) -> String {
    let opts = serde_json::from_str::<serde_json::Value>(options_json).ok();

    let stem_from_source = || {
        Path::new(source_name)
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("output")
            .to_string()
    };

    let append_ext_if_missing = |stem: &str, ext: &str| -> String {
        let clean_ext = ext.trim().trim_start_matches('.').to_ascii_lowercase();
        if clean_ext.is_empty() {
            return stem.to_string();
        }
        let suffix = format!(".{}", clean_ext);
        if stem.to_ascii_lowercase().ends_with(&suffix) {
            stem.to_string()
        } else {
            format!("{}{}", stem, suffix)
        }
    };

    match operation {
        "media_download" => {
            let mode = opts
                .as_ref()
                .and_then(|v| v.get("mode"))
                .and_then(|v| v.as_str())
                .unwrap_or("video");
            let ext = if mode == "audio_only" {
                opts.as_ref()
                    .and_then(|v| v.get("audioFormat"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("mp3")
            } else {
                "mp4"
            };
            let stem = opts
                .as_ref()
                .and_then(|v| v.get("customFilename"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .or_else(|| {
                    let t = title.trim();
                    if !t.is_empty() {
                        Some(t)
                    } else {
                        None
                    }
                })
                .unwrap_or("download");
            append_ext_if_missing(stem, ext)
        }
        "image_convert" => {
            let target_fmt = opts
                .as_ref()
                .and_then(|v| v.get("targetFormat"))
                .and_then(|v| v.as_str())
                .unwrap_or("webp");
            let ext = match target_fmt.to_ascii_lowercase().as_str() {
                "jpeg" | "jpg" => "jpg",
                "png" => "png",
                _ => "webp",
            };
            append_ext_if_missing(&stem_from_source(), ext)
        }
        "video_extract_audio" => {
            let ext = opts
                .as_ref()
                .and_then(|v| v.get("audioFormat").or_else(|| v.get("format")))
                .and_then(|v| v.as_str())
                .unwrap_or("mp3");
            append_ext_if_missing(&stem_from_source(), ext)
        }
        op if op.starts_with("video_") => {
            let ext = opts
                .as_ref()
                .and_then(|v| v.get("targetFormat").or_else(|| v.get("format")))
                .and_then(|v| v.as_str())
                .unwrap_or("mp4");
            append_ext_if_missing(&stem_from_source(), ext)
        }
        op if op.starts_with("audio_") => {
            let ext = opts
                .as_ref()
                .and_then(|v| v.get("format"))
                .and_then(|v| v.as_str())
                .unwrap_or("mp3");
            append_ext_if_missing(&stem_from_source(), ext)
        }
        "pdf_to_images" => {
            let ext = opts
                .as_ref()
                .and_then(|v| v.get("imageFormat"))
                .and_then(|v| v.as_str())
                .unwrap_or("png");
            append_ext_if_missing(&stem_from_source(), ext)
        }
        op if op.starts_with("pdf_") => append_ext_if_missing(&stem_from_source(), "pdf"),
        _ => {
            if !title.trim().is_empty() {
                title.trim().to_string()
            } else {
                source_name.to_string()
            }
        }
    }
}

fn map_job_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<JobRecord> {
    let title: String = row.get(1)?;
    let source_name: String = row.get(2)?;
    let raw_output_name: String = row.get(4)?;
    let operation: String = row.get(6)?;
    let options_json: String = row.get(17)?;
    let output_name = if raw_output_name.is_empty() {
        derive_pending_output_name(&title, &source_name, &operation, &options_json)
    } else {
        raw_output_name
    };
    let created_iso: String = row.get(14)?;
    let output_path: Option<String> = row.get::<_, Option<String>>(18)?.filter(|s| !s.trim().is_empty());
    let thumbnail_path: Option<String> = serde_json::from_str::<serde_json::Value>(&options_json)
        .ok()
        .and_then(|v| {
            v.get("thumbnailPath")
                .and_then(|t| t.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        });

    Ok(JobRecord {
        id: row.get(0)?,
        title,
        source_name,
        source_path: row.get(3)?,
        output_name,
        output_dir: row.get(5)?,
        output_path,
        thumbnail_path,
        operation,
        operation_label: row.get(7)?,
        status: row.get(8)?,
        stage_label: row.get(9)?,
        progress: row.get::<_, Option<i64>>(10)?.map(|v| v.clamp(0, 100) as u8),
        eta_sec: row.get::<_, Option<i64>>(11)?.map(|v| v.max(0) as u32),
        input_bytes: row.get::<_, i64>(12)?.max(0) as u64,
        output_bytes: row.get::<_, Option<i64>>(13)?.map(|v| v.max(0) as u64),
        created_at: format_short_time(&created_iso),
        error_message: row.get(15)?,
        error_code: row.get(16)?,
        options_json,
        is_demo: false,
    })
}

fn format_short_time(iso: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(iso)
        .map(|dt| dt.with_timezone(&chrono::Local).format("%H:%M").to_string())
        .unwrap_or_else(|_| iso.to_string())
}
