-- JettKit initial SQLite schema (v1)
-- Stores sizes in bytes, timestamps in UTC ISO-8601, and versioned options JSON.
-- Never store cookies, tokens, or sensitive URL query parameters.

CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS jobs (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    operation TEXT NOT NULL,
    operation_label TEXT NOT NULL,
    status TEXT NOT NULL,
    stage_label TEXT NOT NULL,
    progress INTEGER,
    eta_sec INTEGER,
    output_dir TEXT NOT NULL,
    options_json TEXT NOT NULL,
    options_version INTEGER NOT NULL DEFAULT 1,
    error_message TEXT,
    error_code TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS job_inputs (
    id TEXT PRIMARY KEY,
    job_id TEXT NOT NULL,
    source_name TEXT NOT NULL,
    source_path TEXT NOT NULL,
    size_bytes INTEGER NOT NULL,
    mime_type TEXT NOT NULL,
    width INTEGER,
    height INTEGER,
    has_alpha INTEGER,
    FOREIGN KEY (job_id) REFERENCES jobs(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS outputs (
    id TEXT PRIMARY KEY,
    job_id TEXT NOT NULL,
    output_name TEXT NOT NULL,
    output_path TEXT NOT NULL,
    output_dir TEXT NOT NULL,
    size_bytes INTEGER NOT NULL,
    dimensions TEXT,
    completed_at TEXT NOT NULL,
    deleted_from_history INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (job_id) REFERENCES jobs(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_jobs_status ON jobs(status);
CREATE INDEX IF NOT EXISTS idx_jobs_created_at ON jobs(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_job_inputs_job_id ON job_inputs(job_id);
CREATE INDEX IF NOT EXISTS idx_outputs_job_id ON outputs(job_id);
CREATE INDEX IF NOT EXISTS idx_outputs_completed_at ON outputs(completed_at DESC);
