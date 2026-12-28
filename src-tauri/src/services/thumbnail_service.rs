use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io::Cursor;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{ColorType, DynamicImage, GenericImageView, ImageDecoder, ImageFormat, ImageReader};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::sync::{Notify, Semaphore};

use crate::engines::ffmpeg::{get_ffmpeg_binaries, probe_media, terminate_process_tree};
use crate::engines::pdf::render_pdf_thumbnail;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const DEFAULT_MEMORY_MAX_ENTRIES: usize = 128;
const DEFAULT_DISK_MAX_BYTES: u64 = 64 * 1024 * 1024; // 64 MiB
const DEFAULT_DISK_MAX_ENTRIES: usize = 500;
const MAX_LOCAL_IMAGE_PIXELS: u64 = 64_000_000; // 64 MP safety cap
const MAX_REMOTE_THUMBNAIL_BYTES: usize = 5 * 1024 * 1024; // 5 MiB download cap
const MAX_REMOTE_DECODE_PIXELS: u64 = 16_000_000; // 16 MP decoded cap
const MAX_REMOTE_REDIRECTS: usize = 3;
const FFMPEG_THUMB_TIMEOUT_SECS: u64 = 15;
const HEAVY_CONCURRENCY_LIMIT: usize = 2;
const LIGHT_CONCURRENCY_LIMIT: usize = 4;
const BLACK_FRAME_LUMA_THRESHOLD: f64 = 14.0;
const BLACK_FRAME_STDDEV_THRESHOLD: f64 = 8.0;

#[derive(Debug, Error)]
pub enum ThumbnailError {
    #[error("Source file not found: {0}")]
    SourceNotFound(String),
    #[error("Invalid thumbnail request: {0}")]
    InvalidRequest(String),
    #[error("Remote thumbnail blocked by security policy: {0}")]
    SecurityBlocked(String),
    #[error("Remote thumbnail fetch failed: {0}")]
    FetchFailed(String),
    #[error("Thumbnail generation failed: {0}")]
    GenerationFailed(String),
    #[error("Thumbnail request cancelled")]
    Cancelled,
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThumbnailKind {
    #[default]
    Auto,
    Video,
    Image,
    Audio,
    Pdf,
    Download,
}

impl ThumbnailKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Video => "video",
            Self::Image => "image",
            Self::Audio => "audio",
            Self::Pdf => "pdf",
            Self::Download => "download",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThumbnailRequest {
    pub source_path: String,
    #[serde(default)]
    pub kind: ThumbnailKind,
    #[serde(default = "default_thumb_width")]
    pub max_width: u32,
    #[serde(default = "default_thumb_height")]
    pub max_height: u32,
    #[serde(default)]
    pub request_id: Option<String>,
}

fn default_thumb_width() -> u32 {
    320
}

fn default_thumb_height() -> u32 {
    180
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThumbnailResult {
    /// `"ready"` when a cached thumbnail file exists on disk, `"fallback"` when no visual thumbnail
    /// could be produced (e.g. audio without embedded art, missing PDFium, unsupported file).
    pub status: String,
    pub cache_key: String,
    pub resolved_kind: String,
    pub thumbnail_path: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub size_bytes: Option<u64>,
    pub mime_type: Option<String>,
    pub cache_hit: bool,
    pub fallback_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThumbnailCacheStats {
    pub cache_dir: String,
    pub disk_bytes: u64,
    pub disk_entries: usize,
    pub memory_entries: usize,
    pub max_disk_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilmstripFrame {
    pub index: u32,
    pub timestamp_sec: f64,
    pub thumbnail_path: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoFilmstripResult {
    pub status: String,
    pub duration_sec: f64,
    pub frames: Vec<FilmstripFrame>,
    pub cache_hit: bool,
    pub fallback_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioWaveformResult {
    pub status: String,
    pub duration_sec: f64,
    pub sample_rate_hz: Option<u32>,
    pub channels: Option<u32>,
    pub buckets: usize,
    pub peaks: Vec<f32>,
    pub rms: Vec<f32>,
    pub cache_hit: bool,
    pub fallback_reason: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ThumbnailCacheConfig {
    pub cache_dir: PathBuf,
    pub memory_max_entries: usize,
    pub disk_max_bytes: u64,
    pub disk_max_entries: usize,
}

impl ThumbnailCacheConfig {
    pub fn with_dir(cache_dir: PathBuf) -> Self {
        Self {
            cache_dir,
            memory_max_entries: DEFAULT_MEMORY_MAX_ENTRIES,
            disk_max_bytes: DEFAULT_DISK_MAX_BYTES,
            disk_max_entries: DEFAULT_DISK_MAX_ENTRIES,
        }
    }
}

#[derive(Debug, Clone)]
struct MemoryEntry {
    result: ThumbnailResult,
    source_tag: String,
}

struct MemoryLruCache {
    max_entries: usize,
    entries: HashMap<String, MemoryEntry>,
    order: VecDeque<String>,
}

impl MemoryLruCache {
    fn new(max_entries: usize) -> Self {
        Self {
            max_entries: max_entries.max(1),
            entries: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    fn get(&mut self, key: &str) -> Option<ThumbnailResult> {
        let entry = self.entries.get(key)?.clone();
        // Verify backing disk file still exists for "ready" entries
        if let Some(ref p) = entry.result.thumbnail_path {
            if !Path::new(p).is_file() {
                self.entries.remove(key);
                self.order.retain(|k| k != key);
                return None;
            }
        }
        self.order.retain(|k| k != key);
        self.order.push_back(key.to_string());
        let mut res = entry.result;
        res.cache_hit = true;
        Some(res)
    }

    fn insert(&mut self, key: String, result: ThumbnailResult, source_tag: String) {
        if self.entries.contains_key(&key) {
            self.order.retain(|k| k != &key);
        }
        self.entries.insert(key.clone(), MemoryEntry { result, source_tag });
        self.order.push_back(key);
        while self.entries.len() > self.max_entries {
            if let Some(oldest) = self.order.pop_front() {
                self.entries.remove(&oldest);
            } else {
                break;
            }
        }
    }

    fn remove_by_source_tag(&mut self, source_tag: &str) -> Vec<PathBuf> {
        let keys_to_remove: Vec<String> = self
            .entries
            .iter()
            .filter(|(_, v)| v.source_tag.eq_ignore_ascii_case(source_tag))
            .map(|(k, _)| k.clone())
            .collect();
        let mut paths = Vec::new();
        for key in keys_to_remove {
            if let Some(removed) = self.entries.remove(&key) {
                if let Some(p) = removed.result.thumbnail_path {
                    paths.push(PathBuf::from(p));
                }
            }
            self.order.retain(|k| k != &key);
        }
        paths
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
    }

    fn len(&self) -> usize {
        self.entries.len()
    }
}

/// Unified Shared Media Thumbnail Service for JettKit.
/// Manages memory LRU cache, bounded disk cache, request deduplication,
/// bounded concurrency, cancellation, and safe native remote thumbnail fetching.
pub struct ThumbnailService {
    config: ThumbnailCacheConfig,
    memory: Mutex<MemoryLruCache>,
    in_flight: Mutex<HashMap<String, Arc<Notify>>>,
    cancel_flags: Mutex<HashMap<String, Arc<AtomicBool>>>,
    heavy_sem: Arc<Semaphore>,
    light_sem: Arc<Semaphore>,
}

impl ThumbnailService {
    pub fn new(config: ThumbnailCacheConfig) -> Self {
        let _ = fs::create_dir_all(&config.cache_dir);
        let mem_limit = config.memory_max_entries;
        Self {
            config,
            memory: Mutex::new(MemoryLruCache::new(mem_limit)),
            in_flight: Mutex::new(HashMap::new()),
            cancel_flags: Mutex::new(HashMap::new()),
            heavy_sem: Arc::new(Semaphore::new(HEAVY_CONCURRENCY_LIMIT)),
            light_sem: Arc::new(Semaphore::new(LIGHT_CONCURRENCY_LIMIT)),
        }
    }

    pub fn cache_dir(&self) -> &Path {
        &self.config.cache_dir
    }

    pub fn cancel_request(&self, request_id: &str) -> bool {
        if let Ok(map) = self.cancel_flags.lock() {
            if let Some(flag) = map.get(request_id) {
                flag.store(true, Ordering::SeqCst);
                return true;
            }
        }
        false
    }

    /// Computes live disk and memory usage of the thumbnail cache.
    pub fn cache_stats(&self) -> ThumbnailCacheStats {
        let (disk_bytes, disk_entries) = scan_disk_cache(&self.config.cache_dir);
        let memory_entries = self.memory.lock().map(|m| m.len()).unwrap_or(0);
        ThumbnailCacheStats {
            cache_dir: self.config.cache_dir.display().to_string(),
            disk_bytes,
            disk_entries,
            memory_entries,
            max_disk_bytes: self.config.disk_max_bytes,
        }
    }

    /// Clears all cached thumbnails from memory and disk without touching any user files.
    pub fn clear_cache(&self) -> Result<ThumbnailCacheStats, ThumbnailError> {
        if let Ok(mut mem) = self.memory.lock() {
            mem.clear();
        }
        if self.config.cache_dir.is_dir() {
            if let Ok(entries) = fs::read_dir(&self.config.cache_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() && is_thumbnail_cache_file(&path) {
                        let _ = fs::remove_file(&path);
                    }
                }
            }
        }
        Ok(self.cache_stats())
    }

    /// Removes cached thumbnails associated with a deleted history output path
    /// without ever touching the original media file.
    pub fn invalidate_for_source(&self, source_path: &str) -> usize {
        let normalized = normalize_source_tag(source_path);
        let prefix = source_hash_prefix(&normalized);
        let mut removed = 0usize;

        if let Ok(mut mem) = self.memory.lock() {
            let paths = mem.remove_by_source_tag(&normalized);
            for p in paths {
                if p.starts_with(&self.config.cache_dir) && fs::remove_file(&p).is_ok() {
                    removed += 1;
                }
            }
        }

        if let Ok(entries) = fs::read_dir(&self.config.cache_dir) {
            let expected_prefix = format!("thumb_{}_", prefix);
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if name.starts_with(&expected_prefix) && fs::remove_file(&path).is_ok() {
                        removed += 1;
                    }
                }
            }
        }
        removed
    }

    /// Gets or generates a thumbnail for a local media file (Video, Image, Audio, PDF).
    pub async fn get_or_generate_local(
        &self,
        request: ThumbnailRequest,
    ) -> Result<ThumbnailResult, ThumbnailError> {
        let source_pb = PathBuf::from(request.source_path.trim());
        if request.source_path.trim().is_empty() || !source_pb.is_file() {
            return Err(ThumbnailError::SourceNotFound(request.source_path));
        }

        let max_w = request.max_width.clamp(48, 1280);
        let max_h = request.max_height.clamp(48, 1280);
        let resolved_kind = resolve_thumbnail_kind(&source_pb, request.kind);
        let source_tag = normalize_source_tag(&request.source_path);

        let meta = fs::metadata(&source_pb)?;
        let size_bytes = meta.len();
        let (mtime_secs, mtime_nanos) = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| (d.as_secs(), d.subsec_nanos()))
            .unwrap_or((0, 0));

        let cache_key = compute_local_cache_key(
            &source_tag,
            mtime_secs,
            mtime_nanos,
            size_bytes,
            resolved_kind,
            max_w,
            max_h,
        );

        // 1. Fast memory LRU check
        if let Ok(mut mem) = self.memory.lock() {
            if let Some(hit) = mem.get(&cache_key) {
                return Ok(hit);
            }
        }

        // 2. Disk cache check before deduplication/generation
        if let Some(disk_hit) = self.find_on_disk(&cache_key, resolved_kind.as_str()) {
            if let Ok(mut mem) = self.memory.lock() {
                mem.insert(cache_key.clone(), disk_hit.clone(), source_tag.clone());
            }
            return Ok(disk_hit);
        }

        // 3. Request deduplication: wait if another caller is already generating this exact key
        let maybe_waiter = {
            let mut map = self
                .in_flight
                .lock()
                .map_err(|_| ThumbnailError::GenerationFailed("Lock poisoned".to_string()))?;
            if let Some(existing) = map.get(&cache_key) {
                Some(Arc::clone(existing))
            } else {
                map.insert(cache_key.clone(), Arc::new(Notify::new()));
                None
            }
        };

        if let Some(waiter) = maybe_waiter {
            waiter.notified().await;
            if let Ok(mut mem) = self.memory.lock() {
                if let Some(hit) = mem.get(&cache_key) {
                    return Ok(hit);
                }
            }
            if let Some(disk_hit) = self.find_on_disk(&cache_key, resolved_kind.as_str()) {
                return Ok(disk_hit);
            }
        }

        // Ensure in-flight waiter is ALWAYS notified on exit
        struct InFlightGuard<'a> {
            service: &'a ThumbnailService,
            key: String,
        }
        impl Drop for InFlightGuard<'_> {
            fn drop(&mut self) {
                if let Ok(mut map) = self.service.in_flight.lock() {
                    if let Some(notify) = map.remove(&self.key) {
                        notify.notify_waiters();
                    }
                }
            }
        }
        let _in_flight_guard = InFlightGuard {
            service: self,
            key: cache_key.clone(),
        };

        // Register optional cancellation flag
        let cancel_flag = Arc::new(AtomicBool::new(false));
        if let Some(ref req_id) = request.request_id {
            if let Ok(mut flags) = self.cancel_flags.lock() {
                flags.insert(req_id.clone(), Arc::clone(&cancel_flag));
            }
        }
        struct CancelGuard<'a> {
            service: &'a ThumbnailService,
            req_id: Option<String>,
        }
        impl Drop for CancelGuard<'_> {
            fn drop(&mut self) {
                if let Some(ref id) = self.req_id {
                    if let Ok(mut flags) = self.service.cancel_flags.lock() {
                        flags.remove(id);
                    }
                }
            }
        }
        let _cancel_guard = CancelGuard {
            service: self,
            req_id: request.request_id.clone(),
        };

        // Acquire bounded concurrency permit
        let sem = match resolved_kind {
            ThumbnailKind::Video | ThumbnailKind::Audio | ThumbnailKind::Pdf => {
                Arc::clone(&self.heavy_sem)
            }
            _ => Arc::clone(&self.light_sem),
        };
        let _permit = sem
            .acquire_owned()
            .await
            .map_err(|_| ThumbnailError::Cancelled)?;

        if cancel_flag.load(Ordering::SeqCst) {
            return Err(ThumbnailError::Cancelled);
        }

        let cache_dir = self.config.cache_dir.clone();
        let cache_key_clone = cache_key.clone();
        let flag_clone = Arc::clone(&cancel_flag);
        let generated = tokio::task::spawn_blocking(move || {
            generate_local_thumbnail_blocking(
                &source_pb,
                resolved_kind,
                max_w,
                max_h,
                &cache_dir,
                &cache_key_clone,
                &flag_clone,
            )
        })
        .await
        .map_err(|e| ThumbnailError::GenerationFailed(format!("Task join error: {}", e)))??;

        self.evict_disk_cache_if_needed();

        if let Ok(mut mem) = self.memory.lock() {
            mem.insert(cache_key, generated.clone(), source_tag);
        }

        Ok(generated)
    }

    /// Generates an evenly distributed video filmstrip using bounded background FFmpeg
    /// fast-seeking (`-ss` before `-i`), disk-cached per frame, with cancellation and
    /// progressive per-frame callback support.
    pub async fn generate_video_filmstrip<F>(
        &self,
        source_path: &str,
        count: u32,
        width: u32,
        request_id: Option<String>,
        on_frame: F,
    ) -> Result<VideoFilmstripResult, ThumbnailError>
    where
        F: FnMut(&FilmstripFrame) + Send + 'static,
    {
        let source_pb = PathBuf::from(source_path.trim());
        if source_path.trim().is_empty() || !source_pb.is_file() {
            return Err(ThumbnailError::SourceNotFound(source_path.to_string()));
        }

        let frame_count = count.clamp(2, 24);
        let max_edge = width.clamp(64, 320);
        let source_tag = normalize_source_tag(source_path);

        let meta = fs::metadata(&source_pb)?;
        let size_bytes = meta.len();
        let (mtime_secs, mtime_nanos) = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| (d.as_secs(), d.subsec_nanos()))
            .unwrap_or((0, 0));

        // Register optional cancellation flag so `cancel_request(request_id)` works seamlessly
        let cancel_flag = Arc::new(AtomicBool::new(false));
        if let Some(ref req_id) = request_id {
            if let Ok(mut flags) = self.cancel_flags.lock() {
                flags.insert(req_id.clone(), Arc::clone(&cancel_flag));
            }
        }
        struct FilmstripCancelGuard<'a> {
            service: &'a ThumbnailService,
            req_id: Option<String>,
        }
        impl Drop for FilmstripCancelGuard<'_> {
            fn drop(&mut self) {
                if let Some(ref id) = self.req_id {
                    if let Ok(mut flags) = self.service.cancel_flags.lock() {
                        flags.remove(id);
                    }
                }
            }
        }
        let _cancel_guard = FilmstripCancelGuard {
            service: self,
            req_id: request_id,
        };

        // Acquire single heavy concurrency permit for the entire filmstrip to avoid
        // spawning many concurrent FFmpeg processes.
        let _permit = self
            .heavy_sem
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| ThumbnailError::Cancelled)?;

        if cancel_flag.load(Ordering::SeqCst) {
            return Err(ThumbnailError::Cancelled);
        }

        let cache_dir = self.config.cache_dir.clone();
        let flag_clone = Arc::clone(&cancel_flag);

        let result = tokio::task::spawn_blocking(move || {
            generate_video_filmstrip_blocking(
                &source_pb,
                &source_tag,
                mtime_secs,
                mtime_nanos,
                size_bytes,
                frame_count,
                max_edge,
                &cache_dir,
                &flag_clone,
                on_frame,
            )
        })
        .await
        .map_err(|e| ThumbnailError::GenerationFailed(format!("Filmstrip task join error: {}", e)))??;

        self.evict_disk_cache_if_needed();
        Ok(result)
    }

    /// Generates a real peak/RMS audio waveform envelope using chunked streaming PCM decoding
    /// via FFmpeg (constant O(buckets) RAM regardless of audio length), cached on disk with
    /// cancellation and bounded concurrency.
    pub async fn generate_audio_waveform(
        &self,
        source_path: &str,
        buckets: u32,
        request_id: Option<String>,
    ) -> Result<AudioWaveformResult, ThumbnailError> {
        let source_pb = PathBuf::from(source_path.trim());
        if source_path.trim().is_empty() || !source_pb.is_file() {
            return Err(ThumbnailError::SourceNotFound(source_path.to_string()));
        }

        let target_buckets = (buckets as usize).clamp(32, 2400);
        let source_tag = normalize_source_tag(source_path);

        let meta = fs::metadata(&source_pb)?;
        let size_bytes = meta.len();
        let (mtime_secs, mtime_nanos) = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| (d.as_secs(), d.subsec_nanos()))
            .unwrap_or((0, 0));

        let cache_key = compute_waveform_cache_key(
            &source_tag,
            mtime_secs,
            mtime_nanos,
            size_bytes,
            target_buckets,
        );
        let cache_file = self.config.cache_dir.join(format!("{}.json", cache_key));

        // Fast disk cache hit check
        if cache_file.is_file() {
            if let Ok(raw) = fs::read_to_string(&cache_file) {
                if let Ok(mut cached) = serde_json::from_str::<AudioWaveformResult>(&raw) {
                    if cached.status == "ready" && cached.peaks.len() == target_buckets {
                        cached.cache_hit = true;
                        return Ok(cached);
                    }
                }
            }
        }

        // Register optional cancellation flag
        let cancel_flag = Arc::new(AtomicBool::new(false));
        if let Some(ref req_id) = request_id {
            if let Ok(mut flags) = self.cancel_flags.lock() {
                flags.insert(req_id.clone(), Arc::clone(&cancel_flag));
            }
        }
        struct WaveformCancelGuard<'a> {
            service: &'a ThumbnailService,
            req_id: Option<String>,
        }
        impl Drop for WaveformCancelGuard<'_> {
            fn drop(&mut self) {
                if let Some(ref id) = self.req_id {
                    if let Ok(mut flags) = self.service.cancel_flags.lock() {
                        flags.remove(id);
                    }
                }
            }
        }
        let _cancel_guard = WaveformCancelGuard {
            service: self,
            req_id: request_id,
        };

        let _permit = self
            .heavy_sem
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| ThumbnailError::Cancelled)?;

        if cancel_flag.load(Ordering::SeqCst) {
            return Err(ThumbnailError::Cancelled);
        }

        let cache_dir = self.config.cache_dir.clone();
        let flag_clone = Arc::clone(&cancel_flag);
        let generated = tokio::task::spawn_blocking(move || {
            generate_audio_waveform_blocking(
                &source_pb,
                target_buckets,
                &cache_dir,
                &cache_key,
                &flag_clone,
            )
        })
        .await
        .map_err(|e| ThumbnailError::GenerationFailed(format!("Waveform task join error: {}", e)))??;

        self.evict_disk_cache_if_needed();
        Ok(generated)
    }

    /// Safely fetches a remote media thumbnail from an allowlisted CDN (only called from backend
    /// with URLs produced by verified `yt-dlp` analysis — NEVER from arbitrary frontend input),
    /// validates every redirect & resolved IP (anti-SSRF), decodes with pixel caps, and stores
    /// the resized thumbnail in the bounded local cache.
    pub fn fetch_and_cache_remote_thumbnail(
        &self,
        candidate_urls: &[String],
        max_width: u32,
        max_height: u32,
    ) -> Result<ThumbnailResult, ThumbnailError> {
        let max_w = max_width.clamp(64, 1280);
        let max_h = max_height.clamp(64, 1280);
        let mut last_err = ThumbnailError::FetchFailed("No valid thumbnail candidates".to_string());

        for raw_url in candidate_urls {
            let trimmed = raw_url.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Err(err) = validate_remote_thumbnail_url(trimmed) {
                last_err = err;
                continue;
            }

            let cache_key = compute_remote_cache_key(trimmed, max_w, max_h);
            let source_tag = format!("remote:{}", redact_url_for_log(trimmed));

            if let Ok(mut mem) = self.memory.lock() {
                if let Some(hit) = mem.get(&cache_key) {
                    return Ok(hit);
                }
            }
            if let Some(disk_hit) = self.find_on_disk(&cache_key, "download") {
                if let Ok(mut mem) = self.memory.lock() {
                    mem.insert(cache_key.clone(), disk_hit.clone(), source_tag);
                }
                return Ok(disk_hit);
            }

            match fetch_remote_image_bytes_safe(trimmed) {
                Ok((bytes, _content_type)) => {
                    match decode_and_save_thumbnail_bytes(
                        &bytes,
                        max_w,
                        max_h,
                        MAX_REMOTE_DECODE_PIXELS,
                        &self.config.cache_dir,
                        &cache_key,
                        "download",
                    ) {
                        Ok(result) => {
                            self.evict_disk_cache_if_needed();
                            if let Ok(mut mem) = self.memory.lock() {
                                mem.insert(cache_key, result.clone(), source_tag);
                            }
                            return Ok(result);
                        }
                        Err(e) => {
                            last_err = e;
                        }
                    }
                }
                Err(e) => {
                    last_err = e;
                }
            }
        }

        Err(last_err)
    }

    fn find_on_disk(&self, cache_key: &str, resolved_kind: &str) -> Option<ThumbnailResult> {
        for (ext, mime) in [("webp", "image/webp"), ("jpg", "image/jpeg"), ("png", "image/png")] {
            let path = self.config.cache_dir.join(format!("{}.{}", cache_key, ext));
            if path.is_file() {
                let meta = fs::metadata(&path).ok()?;
                if meta.len() == 0 {
                    let _ = fs::remove_file(&path);
                    continue;
                }
                let dims = ImageReader::open(&path)
                    .ok()
                    .and_then(|r| r.with_guessed_format().ok())
                    .and_then(|r| r.into_dimensions().ok());
                return Some(ThumbnailResult {
                    status: "ready".to_string(),
                    cache_key: cache_key.to_string(),
                    resolved_kind: resolved_kind.to_string(),
                    thumbnail_path: Some(path.display().to_string()),
                    width: dims.map(|(w, _)| w),
                    height: dims.map(|(_, h)| h),
                    size_bytes: Some(meta.len()),
                    mime_type: Some(mime.to_string()),
                    cache_hit: true,
                    fallback_reason: None,
                });
            }
        }
        None
    }

    fn evict_disk_cache_if_needed(&self) {
        let Ok(entries) = fs::read_dir(&self.config.cache_dir) else {
            return;
        };
        let mut files: Vec<(PathBuf, u64, SystemTime)> = Vec::new();
        let mut total_bytes: u64 = 0;

        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() || !is_thumbnail_cache_file(&path) {
                continue;
            }
            if let Ok(meta) = entry.metadata() {
                let sz = meta.len();
                let mtime = meta.modified().unwrap_or(UNIX_EPOCH);
                total_bytes = total_bytes.saturating_add(sz);
                files.push((path, sz, mtime));
            }
        }

        if total_bytes <= self.config.disk_max_bytes && files.len() <= self.config.disk_max_entries
        {
            return;
        }

        // Oldest modified first (LRU eviction)
        files.sort_by_key(|(_, _, mtime)| *mtime);

        let mut remaining_count = files.len();
        for (path, sz, _) in files {
            if total_bytes <= self.config.disk_max_bytes
                && remaining_count <= self.config.disk_max_entries
            {
                break;
            }
            if fs::remove_file(&path).is_ok() {
                total_bytes = total_bytes.saturating_sub(sz);
                remaining_count = remaining_count.saturating_sub(1);
            }
        }
    }
}

fn is_thumbnail_cache_file(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    name.starts_with("thumb_")
        && (name.ends_with(".webp")
            || name.ends_with(".jpg")
            || name.ends_with(".png")
            || name.ends_with(".json"))
}

fn scan_disk_cache(dir: &Path) -> (u64, usize) {
    let Ok(entries) = fs::read_dir(dir) else {
        return (0, 0);
    };
    let mut bytes = 0u64;
    let mut count = 0usize;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() && is_thumbnail_cache_file(&path) {
            if let Ok(meta) = entry.metadata() {
                bytes = bytes.saturating_add(meta.len());
                count += 1;
            }
        }
    }
    (bytes, count)
}

fn normalize_source_tag(source_path: &str) -> String {
    let pb = PathBuf::from(source_path.trim());
    let canonical = fs::canonicalize(&pb).unwrap_or(pb);
    canonical.to_string_lossy().to_ascii_lowercase()
}

fn fnv1a_64(input: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in input.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn source_hash_prefix(normalized_source: &str) -> String {
    format!("{:016x}", fnv1a_64(normalized_source))
}

fn compute_local_cache_key(
    normalized_source: &str,
    mtime_secs: u64,
    mtime_nanos: u32,
    size_bytes: u64,
    kind: ThumbnailKind,
    max_w: u32,
    max_h: u32,
) -> String {
    let src_hash = source_hash_prefix(normalized_source);
    let params_str = format!(
        "{}|{}|{}|{}|{}x{}",
        mtime_secs,
        mtime_nanos,
        size_bytes,
        kind.as_str(),
        max_w,
        max_h
    );
    let params_hash = format!("{:016x}", fnv1a_64(&params_str));
    format!("thumb_{}_{}", src_hash, params_hash)
}

fn compute_remote_cache_key(url: &str, max_w: u32, max_h: u32) -> String {
    let u_hash = format!("{:016x}", fnv1a_64(url));
    let p_hash = format!("{:016x}", fnv1a_64(&format!("remote|{}x{}", max_w, max_h)));
    format!("thumb_dl_{}_{}", u_hash, p_hash)
}

/// Computes evenly distributed representative timestamps (in seconds) across a video's duration.
/// Each timestamp sits at the center of its segment `((i + 0.5) / count) * duration`, avoiding
/// black lead-in at exact `0.0` and EOF seek failures at exact `duration`.
pub fn compute_filmstrip_timestamps(duration_sec: f64, count: u32) -> Vec<f64> {
    let n = count.clamp(1, 24);
    if !duration_sec.is_finite() || duration_sec <= 0.0 {
        return vec![0.0; n as usize];
    }
    let safe_max = (duration_sec - 0.05).max(0.0);
    (0..n)
        .map(|i| {
            let frac = (i as f64 + 0.5) / (n as f64);
            let ts = (frac * duration_sec).clamp(0.0, safe_max);
            (ts * 1000.0).round() / 1000.0
        })
        .collect()
}

fn compute_filmstrip_frame_key(
    normalized_source: &str,
    mtime_secs: u64,
    mtime_nanos: u32,
    size_bytes: u64,
    count: u32,
    max_edge: u32,
    index: u32,
) -> String {
    let src_hash = source_hash_prefix(normalized_source);
    let params_str = format!(
        "filmstrip|{}|{}|{}|{}|{}|{}",
        mtime_secs, mtime_nanos, size_bytes, count, max_edge, index
    );
    let params_hash = format!("{:016x}", fnv1a_64(&params_str));
    format!("thumb_{}_fs_{}_{:02}", src_hash, params_hash, index)
}

#[allow(clippy::too_many_arguments)]
fn generate_video_filmstrip_blocking<F>(
    source_path: &Path,
    source_tag: &str,
    mtime_secs: u64,
    mtime_nanos: u32,
    size_bytes: u64,
    count: u32,
    max_edge: u32,
    cache_dir: &Path,
    cancel_flag: &AtomicBool,
    mut on_frame: F,
) -> Result<VideoFilmstripResult, ThumbnailError>
where
    F: FnMut(&FilmstripFrame),
{
    if cancel_flag.load(Ordering::SeqCst) {
        return Err(ThumbnailError::Cancelled);
    }

    let Some(bins) = get_ffmpeg_binaries() else {
        return Ok(VideoFilmstripResult {
            status: "fallback".to_string(),
            duration_sec: 0.0,
            frames: Vec::new(),
            cache_hit: false,
            fallback_reason: Some("ffmpeg_unavailable".to_string()),
        });
    };

    let probed = probe_media(source_path).map_err(|e| {
        ThumbnailError::GenerationFailed(format!("Failed to probe video for filmstrip: {}", e))
    })?;
    let duration_sec = probed
        .duration_sec
        .filter(|d| d.is_finite() && *d > 0.0)
        .unwrap_or(0.0);

    if duration_sec <= 0.0 {
        return Ok(VideoFilmstripResult {
            status: "fallback".to_string(),
            duration_sec: 0.0,
            frames: Vec::new(),
            cache_hit: false,
            fallback_reason: Some("unknown_duration".to_string()),
        });
    }

    let timestamps = compute_filmstrip_timestamps(duration_sec, count);
    let mut frames = Vec::with_capacity(timestamps.len());
    let mut all_cache_hits = true;

    for (idx, ts) in timestamps.iter().copied().enumerate() {
        if cancel_flag.load(Ordering::SeqCst) {
            return Err(ThumbnailError::Cancelled);
        }

        let frame_key = compute_filmstrip_frame_key(
            source_tag,
            mtime_secs,
            mtime_nanos,
            size_bytes,
            count,
            max_edge,
            idx as u32,
        );

        // Check disk cache first for this frame
        let mut cached_frame: Option<FilmstripFrame> = None;
        for ext in ["webp", "jpg", "png"] {
            let p = cache_dir.join(format!("{}.{}", frame_key, ext));
            if p.is_file() {
                if let Ok(m) = fs::metadata(&p) {
                    if m.len() > 0 {
                        let (w, h) = ImageReader::open(&p)
                            .ok()
                            .and_then(|r| r.with_guessed_format().ok())
                            .and_then(|r| r.into_dimensions().ok())
                            .unwrap_or((max_edge, max_edge));
                        cached_frame = Some(FilmstripFrame {
                            index: idx as u32,
                            timestamp_sec: ts,
                            thumbnail_path: p.display().to_string(),
                            width: w,
                            height: h,
                        });
                        break;
                    } else {
                        let _ = fs::remove_file(&p);
                    }
                }
            }
        }

        if let Some(frame) = cached_frame {
            on_frame(&frame);
            frames.push(frame);
            continue;
        }

        all_cache_hits = false;

        // Extract single frame via fast input seeking (never decodes whole video to RAM).
        // FFmpeg autorotates portrait/rotation metadata by default; scale preserves aspect ratio.
        let extracted = extract_video_frame_ffmpeg(
            &bins.ffmpeg_path,
            source_path,
            ts,
            max_edge,
            max_edge,
            cancel_flag,
        )
        .or_else(|| {
            if cancel_flag.load(Ordering::SeqCst) {
                return None;
            }
            let fallback_ts = (ts - 0.5).max(0.0);
            extract_video_frame_ffmpeg(
                &bins.ffmpeg_path,
                source_path,
                fallback_ts,
                max_edge,
                max_edge,
                cancel_flag,
            )
        });

        if cancel_flag.load(Ordering::SeqCst) {
            return Err(ThumbnailError::Cancelled);
        }

        if let Some(frame_bytes) = extracted {
            if let Ok(img) = image::load_from_memory(&frame_bytes) {
                if let Ok(saved) = save_resized_dynamic_image(
                    &img,
                    max_edge,
                    max_edge,
                    cache_dir,
                    &frame_key,
                    "video",
                ) {
                    if let Some(thumb_path) = saved.thumbnail_path {
                        let frame = FilmstripFrame {
                            index: idx as u32,
                            timestamp_sec: ts,
                            thumbnail_path: thumb_path,
                            width: saved.width.unwrap_or(max_edge),
                            height: saved.height.unwrap_or(max_edge),
                        };
                        on_frame(&frame);
                        frames.push(frame);
                    }
                }
            }
        }
    }

    if frames.is_empty() {
        return Ok(VideoFilmstripResult {
            status: "fallback".to_string(),
            duration_sec,
            frames: Vec::new(),
            cache_hit: false,
            fallback_reason: Some("filmstrip_extraction_failed".to_string()),
        });
    }

    Ok(VideoFilmstripResult {
        status: "ready".to_string(),
        duration_sec,
        frames,
        cache_hit: all_cache_hits,
        fallback_reason: None,
    })
}

fn compute_waveform_cache_key(
    normalized_source: &str,
    mtime_secs: u64,
    mtime_nanos: u32,
    size_bytes: u64,
    buckets: usize,
) -> String {
    let src_hash = source_hash_prefix(normalized_source);
    let params_str = format!("waveform|{}|{}|{}|{}", mtime_secs, mtime_nanos, size_bytes, buckets);
    let params_hash = format!("{:016x}", fnv1a_64(&params_str));
    format!("thumb_{}_wf_{}", src_hash, params_hash)
}

fn generate_audio_waveform_blocking(
    source_path: &Path,
    buckets: usize,
    cache_dir: &Path,
    cache_key: &str,
    cancel_flag: &AtomicBool,
) -> Result<AudioWaveformResult, ThumbnailError> {
    use std::io::Read;

    if cancel_flag.load(Ordering::SeqCst) {
        return Err(ThumbnailError::Cancelled);
    }

    let Some(bins) = get_ffmpeg_binaries() else {
        return Ok(AudioWaveformResult {
            status: "fallback".to_string(),
            duration_sec: 0.0,
            sample_rate_hz: None,
            channels: None,
            buckets,
            peaks: Vec::new(),
            rms: Vec::new(),
            cache_hit: false,
            fallback_reason: Some("ffmpeg_unavailable".to_string()),
        });
    };

    let probed = probe_media(source_path).map_err(|e| {
        ThumbnailError::GenerationFailed(format!("Failed to probe audio for waveform: {}", e))
    })?;
    if !probed.has_audio {
        return Ok(AudioWaveformResult {
            status: "fallback".to_string(),
            duration_sec: probed.duration_sec.unwrap_or(0.0),
            sample_rate_hz: probed.sample_rate_hz,
            channels: probed.channels,
            buckets,
            peaks: Vec::new(),
            rms: Vec::new(),
            cache_hit: false,
            fallback_reason: Some("no_audio_stream".to_string()),
        });
    }

    let duration_sec = probed
        .duration_sec
        .filter(|d| d.is_finite() && *d > 0.0)
        .unwrap_or(0.0);

    // Choose adaptive downsampled analysis rate so long files stream fast with minimal CPU/RAM
    let analysis_rate: u32 = if duration_sec > 1800.0 {
        2000
    } else if duration_sec > 300.0 {
        4000
    } else {
        8000
    };

    let mut cmd = Command::new(&bins.ffmpeg_path);
    cmd.args(["-hide_banner", "-loglevel", "error", "-i"])
        .arg(source_path)
        .args([
            "-vn",
            "-ac",
            "1",
            "-ar",
            &analysis_rate.to_string(),
            "-f",
            "f32le",
            "pipe:1",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    configure_no_window(&mut cmd);

    let mut child = cmd
        .spawn()
        .map_err(|e| ThumbnailError::GenerationFailed(format!("Failed to spawn FFmpeg: {}", e)))?;
    let pid = child.id();
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| ThumbnailError::GenerationFailed("Missing FFmpeg stdout pipe".to_string()))?;

    let expected_samples: f64 = if duration_sec > 0.0 {
        (duration_sec * analysis_rate as f64).max(buckets as f64)
    } else {
        (analysis_rate as f64) * 60.0
    };

    let mut max_abs = vec![0.0_f32; buckets];
    let mut sum_sq = vec![0.0_f64; buckets];
    let mut counts = vec![0_u64; buckets];

    let mut chunk = [0_u8; 16_384];
    let mut carry = [0_u8; 4];
    let mut carry_len: usize = 0;
    let mut sample_idx: u64 = 0;

    loop {
        if cancel_flag.load(Ordering::SeqCst) {
            terminate_process_tree(pid);
            let _ = child.kill();
            let _ = child.wait();
            return Err(ThumbnailError::Cancelled);
        }

        let n = match stdout.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => {
                terminate_process_tree(pid);
                let _ = child.kill();
                let _ = child.wait();
                return Err(ThumbnailError::Io(e));
            }
        };

        let mut offset = 0usize;
        if carry_len > 0 {
            let needed = 4 - carry_len;
            if n < needed {
                carry[carry_len..carry_len + n].copy_from_slice(&chunk[..n]);
                carry_len += n;
                continue;
            }
            carry[carry_len..4].copy_from_slice(&chunk[..needed]);
            let val = f32::from_le_bytes(carry);
            if val.is_finite() {
                let b = (((sample_idx as f64) / expected_samples) * (buckets as f64))
                    .floor()
                    .clamp(0.0, (buckets - 1) as f64) as usize;
                let a = val.abs().min(1.0);
                if a > max_abs[b] {
                    max_abs[b] = a;
                }
                sum_sq[b] += (a as f64) * (a as f64);
                counts[b] += 1;
            }
            sample_idx += 1;
            carry_len = 0;
            offset = needed;
        }

        let usable = n - offset;
        let full_samples = usable / 4;
        for i in 0..full_samples {
            let base = offset + i * 4;
            let val = f32::from_le_bytes([
                chunk[base],
                chunk[base + 1],
                chunk[base + 2],
                chunk[base + 3],
            ]);
            if val.is_finite() {
                let b = (((sample_idx as f64) / expected_samples) * (buckets as f64))
                    .floor()
                    .clamp(0.0, (buckets - 1) as f64) as usize;
                let a = val.abs().min(1.0);
                if a > max_abs[b] {
                    max_abs[b] = a;
                }
                sum_sq[b] += (a as f64) * (a as f64);
                counts[b] += 1;
            }
            sample_idx += 1;
        }

        let rem = usable % 4;
        if rem > 0 {
            carry[..rem].copy_from_slice(&chunk[n - rem..n]);
            carry_len = rem;
        }
    }

    let status = child
        .wait()
        .map_err(|e| ThumbnailError::GenerationFailed(format!("FFmpeg wait error: {}", e)))?;

    if cancel_flag.load(Ordering::SeqCst) {
        return Err(ThumbnailError::Cancelled);
    }

    if !status.success() || sample_idx == 0 {
        return Ok(AudioWaveformResult {
            status: "fallback".to_string(),
            duration_sec,
            sample_rate_hz: probed.sample_rate_hz,
            channels: probed.channels,
            buckets,
            peaks: Vec::new(),
            rms: Vec::new(),
            cache_hit: false,
            fallback_reason: Some("waveform_decode_failed".to_string()),
        });
    }

    let effective_duration = if duration_sec > 0.0 {
        duration_sec
    } else {
        (sample_idx as f64) / (analysis_rate as f64)
    };

    let peaks: Vec<f32> = max_abs
        .iter()
        .map(|&v| (v.clamp(0.0, 1.0) * 10_000.0).round() / 10_000.0)
        .collect();
    let rms: Vec<f32> = (0..buckets)
        .map(|i| {
            if counts[i] == 0 {
                0.0
            } else {
                let r = (sum_sq[i] / (counts[i] as f64)).sqrt().clamp(0.0, 1.0) as f32;
                (r * 10_000.0).round() / 10_000.0
            }
        })
        .collect();

    let result = AudioWaveformResult {
        status: "ready".to_string(),
        duration_sec: effective_duration,
        sample_rate_hz: probed.sample_rate_hz,
        channels: probed.channels,
        buckets,
        peaks,
        rms,
        cache_hit: false,
        fallback_reason: None,
    };

    // Persist compact JSON envelope atomically to disk cache
    let _ = fs::create_dir_all(cache_dir);
    if let Ok(json) = serde_json::to_string(&result) {
        let final_path = cache_dir.join(format!("{}.json", cache_key));
        let tmp_path = cache_dir.join(format!(".tmp-{}-{}.json", cache_key, uuid::Uuid::new_v4()));
        if fs::write(&tmp_path, json).is_ok() && fs::rename(&tmp_path, &final_path).is_err() {
            let _ = fs::remove_file(&tmp_path);
        }
    }

    Ok(result)
}

pub fn resolve_thumbnail_kind(path: &Path, requested: ThumbnailKind) -> ThumbnailKind {
    if requested != ThumbnailKind::Auto && requested != ThumbnailKind::Download {
        return requested;
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" => ThumbnailKind::Image,
        "mp4" | "mov" | "mkv" | "webm" | "avi" | "m4v" | "flv" | "wmv" => ThumbnailKind::Video,
        "mp3" | "wav" | "flac" | "m4a" | "aac" | "ogg" | "opus" | "wma" => ThumbnailKind::Audio,
        "pdf" => ThumbnailKind::Pdf,
        _ => ThumbnailKind::Image,
    }
}

fn fallback_result(cache_key: &str, kind: ThumbnailKind, reason: &str) -> ThumbnailResult {
    ThumbnailResult {
        status: "fallback".to_string(),
        cache_key: cache_key.to_string(),
        resolved_kind: kind.as_str().to_string(),
        thumbnail_path: None,
        width: None,
        height: None,
        size_bytes: None,
        mime_type: None,
        cache_hit: false,
        fallback_reason: Some(reason.to_string()),
    }
}

fn generate_local_thumbnail_blocking(
    source_path: &Path,
    kind: ThumbnailKind,
    max_w: u32,
    max_h: u32,
    cache_dir: &Path,
    cache_key: &str,
    cancel_flag: &AtomicBool,
) -> Result<ThumbnailResult, ThumbnailError> {
    if cancel_flag.load(Ordering::SeqCst) {
        return Err(ThumbnailError::Cancelled);
    }

    match kind {
        ThumbnailKind::Image => {
            generate_image_thumbnail(source_path, max_w, max_h, cache_dir, cache_key, cancel_flag)
        }
        ThumbnailKind::Video => {
            generate_video_thumbnail(source_path, max_w, max_h, cache_dir, cache_key, cancel_flag)
        }
        ThumbnailKind::Audio => {
            generate_audio_thumbnail(source_path, max_w, max_h, cache_dir, cache_key, cancel_flag)
        }
        ThumbnailKind::Pdf => {
            generate_pdf_first_page_thumbnail(source_path, max_w, max_h, cache_dir, cache_key)
        }
        ThumbnailKind::Auto | ThumbnailKind::Download => {
            let inferred = resolve_thumbnail_kind(source_path, ThumbnailKind::Auto);
            generate_local_thumbnail_blocking(
                source_path,
                inferred,
                max_w,
                max_h,
                cache_dir,
                cache_key,
                cancel_flag,
            )
        }
    }
}

fn generate_image_thumbnail(
    source_path: &Path,
    max_w: u32,
    max_h: u32,
    cache_dir: &Path,
    cache_key: &str,
    cancel_flag: &AtomicBool,
) -> Result<ThumbnailResult, ThumbnailError> {
    let reader = ImageReader::open(source_path)
        .map_err(|e| ThumbnailError::GenerationFailed(e.to_string()))?
        .with_guessed_format()
        .map_err(|e| ThumbnailError::GenerationFailed(e.to_string()))?;

    let (w, h) = reader
        .into_dimensions()
        .map_err(|e| ThumbnailError::GenerationFailed(e.to_string()))?;
    if (w as u64) * (h as u64) > MAX_LOCAL_IMAGE_PIXELS {
        return Ok(fallback_result(cache_key, ThumbnailKind::Image, "image_too_large"));
    }

    if cancel_flag.load(Ordering::SeqCst) {
        return Err(ThumbnailError::Cancelled);
    }

    let reader2 = ImageReader::open(source_path)
        .map_err(|e| ThumbnailError::GenerationFailed(e.to_string()))?
        .with_guessed_format()
        .map_err(|e| ThumbnailError::GenerationFailed(e.to_string()))?;
    let mut decoder = reader2
        .into_decoder()
        .map_err(|e| ThumbnailError::GenerationFailed(e.to_string()))?;
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decoder)
        .map_err(|e| ThumbnailError::GenerationFailed(e.to_string()))?;
    img.apply_orientation(orientation);

    if cancel_flag.load(Ordering::SeqCst) {
        return Err(ThumbnailError::Cancelled);
    }

    save_resized_dynamic_image(&img, max_w, max_h, cache_dir, cache_key, "image")
}

fn generate_video_thumbnail(
    source_path: &Path,
    max_w: u32,
    max_h: u32,
    cache_dir: &Path,
    cache_key: &str,
    cancel_flag: &AtomicBool,
) -> Result<ThumbnailResult, ThumbnailError> {
    let Some(bins) = get_ffmpeg_binaries() else {
        return Ok(fallback_result(cache_key, ThumbnailKind::Video, "ffmpeg_unavailable"));
    };

    let duration_sec = probe_media(source_path)
        .ok()
        .and_then(|p| p.duration_sec)
        .filter(|d| d.is_finite() && *d > 0.0);

    // Candidate seek timestamps to avoid intro black frames
    let candidates: Vec<f64> = match duration_sec {
        Some(dur) if dur >= 10.0 => vec![(dur * 0.12).min(15.0), (dur * 0.30).min(45.0), 1.0, 0.0],
        Some(dur) if dur >= 2.0 => vec![dur * 0.25, dur * 0.50, 0.2, 0.0],
        Some(dur) => vec![(dur * 0.35).max(0.0), 0.0],
        None => vec![1.5, 4.0, 0.0],
    };

    let mut best_fallback_img: Option<DynamicImage> = None;

    for ts in candidates {
        if cancel_flag.load(Ordering::SeqCst) {
            return Err(ThumbnailError::Cancelled);
        }
        if let Some(frame_bytes) =
            extract_video_frame_ffmpeg(&bins.ffmpeg_path, source_path, ts, max_w, max_h, cancel_flag)
        {
            if let Ok(img) = image::load_from_memory(&frame_bytes) {
                if !is_likely_black_frame(&img) {
                    return save_resized_dynamic_image(
                        &img,
                        max_w,
                        max_h,
                        cache_dir,
                        cache_key,
                        "video",
                    );
                }
                if best_fallback_img.is_none() {
                    best_fallback_img = Some(img);
                }
            }
        }
    }

    if let Some(img) = best_fallback_img {
        return save_resized_dynamic_image(&img, max_w, max_h, cache_dir, cache_key, "video");
    }

    Ok(fallback_result(
        cache_key,
        ThumbnailKind::Video,
        "video_frame_extraction_failed",
    ))
}

fn extract_video_frame_ffmpeg(
    ffmpeg_path: &Path,
    source_path: &Path,
    seek_sec: f64,
    max_w: u32,
    max_h: u32,
    cancel_flag: &AtomicBool,
) -> Option<Vec<u8>> {
    let scale_filter = format!(
        "scale=w='min({},iw)':h='min({},ih)':force_original_aspect_ratio=decrease",
        max_w, max_h
    );
    let mut cmd = Command::new(ffmpeg_path);
    cmd.args(["-hide_banner", "-loglevel", "error"]);
    if seek_sec > 0.05 {
        cmd.args(["-ss", &format!("{:.3}", seek_sec)]);
    }
    cmd.arg("-i")
        .arg(source_path)
        .args([
            "-frames:v",
            "1",
            "-vf",
            &scale_filter,
            "-f",
            "image2pipe",
            "-vcodec",
            "mjpeg",
            "-q:v",
            "4",
            "-",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    configure_no_window(&mut cmd);

    run_command_capture_stdout(cmd, Duration::from_secs(FFMPEG_THUMB_TIMEOUT_SECS), cancel_flag)
}

fn generate_audio_thumbnail(
    source_path: &Path,
    max_w: u32,
    max_h: u32,
    cache_dir: &Path,
    cache_key: &str,
    cancel_flag: &AtomicBool,
) -> Result<ThumbnailResult, ThumbnailError> {
    let Some(bins) = get_ffmpeg_binaries() else {
        return Ok(fallback_result(cache_key, ThumbnailKind::Audio, "no_artwork"));
    };

    // Extract embedded album art (attached picture stream) if present
    let mut cmd = Command::new(&bins.ffmpeg_path);
    cmd.args(["-hide_banner", "-loglevel", "error"])
        .arg("-i")
        .arg(source_path)
        .args([
            "-an",
            "-map",
            "0:v:0",
            "-frames:v",
            "1",
            "-f",
            "image2pipe",
            "-vcodec",
            "png",
            "-",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    configure_no_window(&mut cmd);

    if let Some(bytes) =
        run_command_capture_stdout(cmd, Duration::from_secs(FFMPEG_THUMB_TIMEOUT_SECS), cancel_flag)
    {
        if !bytes.is_empty() {
            if let Ok(img) = image::load_from_memory(&bytes) {
                return save_resized_dynamic_image(
                    &img,
                    max_w,
                    max_h,
                    cache_dir,
                    cache_key,
                    "audio",
                );
            }
        }
    }

    Ok(fallback_result(cache_key, ThumbnailKind::Audio, "no_artwork"))
}

fn generate_pdf_first_page_thumbnail(
    source_path: &Path,
    max_w: u32,
    max_h: u32,
    cache_dir: &Path,
    cache_key: &str,
) -> Result<ThumbnailResult, ThumbnailError> {
    let edge = max_w.max(max_h).clamp(64, 1024);
    match render_pdf_thumbnail(source_path, 1, edge) {
        Ok(rendered) => decode_and_save_thumbnail_bytes(
            &rendered.bytes,
            max_w,
            max_h,
            MAX_LOCAL_IMAGE_PIXELS,
            cache_dir,
            cache_key,
            "pdf",
        ),
        Err(err) => Ok(fallback_result(cache_key, ThumbnailKind::Pdf, err.error_code())),
    }
}

fn run_command_capture_stdout(
    mut cmd: Command,
    timeout: Duration,
    cancel_flag: &AtomicBool,
) -> Option<Vec<u8>> {
    let mut child = cmd.spawn().ok()?;
    let pid = child.id();
    let stdout_handle = child.stdout.take().map(|mut out| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = std::io::Read::read_to_end(&mut out, &mut buf);
            buf
        })
    });

    let start = Instant::now();
    loop {
        if cancel_flag.load(Ordering::SeqCst) {
            terminate_process_tree(pid);
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                let data = stdout_handle.and_then(|h| h.join().ok()).unwrap_or_default();
                if status.success() && !data.is_empty() {
                    return Some(data);
                }
                return None;
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    terminate_process_tree(pid);
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(_) => {
                terminate_process_tree(pid);
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

fn is_likely_black_frame(img: &DynamicImage) -> bool {
    let small = img.thumbnail(64, 64).to_rgb8();
    let mut sum = 0.0f64;
    let mut sum_sq = 0.0f64;
    let mut count = 0u64;
    for px in small.pixels() {
        let luma = 0.299 * (px[0] as f64) + 0.587 * (px[1] as f64) + 0.114 * (px[2] as f64);
        sum += luma;
        sum_sq += luma * luma;
        count += 1;
    }
    if count == 0 {
        return true;
    }
    let mean = sum / (count as f64);
    let variance = (sum_sq / (count as f64) - mean * mean).max(0.0);
    let stddev = variance.sqrt();
    mean < BLACK_FRAME_LUMA_THRESHOLD && stddev < BLACK_FRAME_STDDEV_THRESHOLD
}

fn decode_and_save_thumbnail_bytes(
    bytes: &[u8],
    max_w: u32,
    max_h: u32,
    max_pixels: u64,
    cache_dir: &Path,
    cache_key: &str,
    resolved_kind: &str,
) -> Result<ThumbnailResult, ThumbnailError> {
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| ThumbnailError::GenerationFailed(e.to_string()))?;
    let (w, h) = reader
        .into_dimensions()
        .map_err(|e| ThumbnailError::GenerationFailed(e.to_string()))?;
    if w == 0 || h == 0 || (w as u64).saturating_mul(h as u64) > max_pixels {
        return Err(ThumbnailError::SecurityBlocked(format!(
            "Image dimensions {}x{} exceed allowed pixel limit.",
            w, h
        )));
    }

    let reader2 = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| ThumbnailError::GenerationFailed(e.to_string()))?;
    let mut decoder = reader2
        .into_decoder()
        .map_err(|e| ThumbnailError::GenerationFailed(e.to_string()))?;
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decoder)
        .map_err(|e| ThumbnailError::GenerationFailed(e.to_string()))?;
    img.apply_orientation(orientation);

    save_resized_dynamic_image(&img, max_w, max_h, cache_dir, cache_key, resolved_kind)
}

fn save_resized_dynamic_image(
    img: &DynamicImage,
    max_w: u32,
    max_h: u32,
    cache_dir: &Path,
    cache_key: &str,
    resolved_kind: &str,
) -> Result<ThumbnailResult, ThumbnailError> {
    fs::create_dir_all(cache_dir)?;

    let (orig_w, orig_h) = img.dimensions();
    let resized = if orig_w > max_w || orig_h > max_h {
        img.resize(max_w, max_h, FilterType::Triangle)
    } else {
        img.clone()
    };
    let (out_w, out_h) = resized.dimensions();

    let has_alpha = matches!(
        resized.color(),
        ColorType::Rgba8 | ColorType::Rgba16 | ColorType::Rgba32F | ColorType::La8 | ColorType::La16
    );

    // Encode WebP (supports transparency & very compact); fallback to JPEG if WebP fails
    let (encoded, ext, mime) = {
        let rgba = resized.to_rgba8();
        let encoder = webp::Encoder::from_rgba(rgba.as_raw(), out_w, out_h);
        let webp_mem = encoder.encode(80.0);
        if !webp_mem.is_empty() {
            (webp_mem.to_vec(), "webp", "image/webp")
        } else if has_alpha {
            let mut buf = Vec::new();
            resized
                .write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)
                .map_err(|e| ThumbnailError::GenerationFailed(e.to_string()))?;
            (buf, "png", "image/png")
        } else {
            let rgb = resized.to_rgb8();
            let mut buf = Vec::new();
            let mut enc = JpegEncoder::new_with_quality(&mut buf, 82);
            enc.encode(rgb.as_raw(), out_w, out_h, ColorType::Rgb8.into())
                .map_err(|e| ThumbnailError::GenerationFailed(e.to_string()))?;
            (buf, "jpg", "image/jpeg")
        }
    };

    let final_path = cache_dir.join(format!("{}.{}", cache_key, ext));
    let tmp_path = cache_dir.join(format!(".tmp-{}-{}.{}", cache_key, uuid::Uuid::new_v4(), ext));
    fs::write(&tmp_path, &encoded)?;
    if let Err(e) = fs::rename(&tmp_path, &final_path) {
        // Fallback if target was written concurrently
        let _ = fs::remove_file(&tmp_path);
        if !final_path.is_file() {
            return Err(ThumbnailError::Io(e));
        }
    }

    let size_bytes = fs::metadata(&final_path)
        .map(|m| m.len())
        .unwrap_or(encoded.len() as u64);

    Ok(ThumbnailResult {
        status: "ready".to_string(),
        cache_key: cache_key.to_string(),
        resolved_kind: resolved_kind.to_string(),
        thumbnail_path: Some(final_path.display().to_string()),
        width: Some(out_w),
        height: Some(out_h),
        size_bytes: Some(size_bytes),
        mime_type: Some(mime.to_string()),
        cache_hit: false,
        fallback_reason: None,
    })
}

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

// ============================================================================
// Secure Remote Thumbnail Fetcher (Anti-SSRF, Allowlisted CDNs, Redirect Guard)
// ============================================================================

/// Strictly allowlisted CDN host suffixes for YouTube, TikTok, and Instagram thumbnails.
const ALLOWED_THUMBNAIL_DOMAIN_SUFFIXES: &[&str] = &[
    // YouTube / Google image CDNs
    "ytimg.com",
    "ggpht.com",
    "googleusercontent.com",
    // TikTok image CDNs
    "tiktokcdn.com",
    "tiktokcdn-us.com",
    "tiktokcdn-eu.com",
    "tiktokv.com",
    "ibytedtos.com",
    "ibyteimg.com",
    "muscdn.com",
    // Instagram / Meta image CDNs
    "cdninstagram.com",
    "fbcdn.net",
];

pub fn is_allowed_thumbnail_host(host: &str) -> bool {
    let lower = host.trim().trim_end_matches('.').to_ascii_lowercase();
    if lower.is_empty()
        || lower == "localhost"
        || lower.ends_with(".local")
        || lower.ends_with(".internal")
        || lower.ends_with(".localhost")
        || lower.parse::<IpAddr>().is_ok()
    {
        return false;
    }
    ALLOWED_THUMBNAIL_DOMAIN_SUFFIXES
        .iter()
        .any(|suffix| lower == *suffix || lower.ends_with(&format!(".{}", suffix)))
}

/// Returns `true` if `ip` is loopback, private, link-local, CGNAT, ULA, multicast, or unspecified.
pub fn is_forbidden_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_forbidden_ipv4(v4),
        IpAddr::V6(v6) => is_forbidden_ipv6(v6),
    }
}

fn is_forbidden_ipv4(v4: Ipv4Addr) -> bool {
    let octets = v4.octets();
    v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_broadcast()
        || v4.is_documentation()
        || v4.is_multicast()
        || v4.is_unspecified()
        // CGNAT 100.64.0.0/10
        || (octets[0] == 100 && (octets[1] & 0b1100_0000) == 64)
        // Current network 0.0.0.0/8
        || octets[0] == 0
        // Benchmarking 198.18.0.0/15
        || (octets[0] == 198 && (octets[1] == 18 || octets[1] == 19))
        // Reserved 240.0.0.0/4
        || octets[0] >= 240
}

fn is_forbidden_ipv6(v6: Ipv6Addr) -> bool {
    if let Some(mapped) = v6.to_ipv4_mapped() {
        return is_forbidden_ipv4(mapped);
    }
    let segs = v6.segments();
    v6.is_loopback()
        || v6.is_unspecified()
        || v6.is_multicast()
        // Unique Local Addresses fc00::/7
        || (segs[0] & 0xfe00) == 0xfc00
        // Link-local fe80::/10
        || (segs[0] & 0xffc0) == 0xfe80
        // Site-local deprecated fec0::/10
        || (segs[0] & 0xffc0) == 0xfec0
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedHttpsUrl {
    pub host: String,
    pub port: u16,
    pub path_and_query: String,
}

/// Validates a remote thumbnail URL: strictly HTTPS, no userinfo, standard port 443,
/// allowlisted CDN host, no IP literals or internal hostnames.
pub fn validate_remote_thumbnail_url(raw: &str) -> Result<ParsedHttpsUrl, ThumbnailError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 2048 {
        return Err(ThumbnailError::SecurityBlocked(
            "Thumbnail URL is empty or exceeds max length.".to_string(),
        ));
    }
    if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(ThumbnailError::SecurityBlocked(
            "Thumbnail URL contains whitespace or control characters.".to_string(),
        ));
    }
    let rest = trimmed.strip_prefix("https://").ok_or_else(|| {
        ThumbnailError::SecurityBlocked("Only HTTPS thumbnail URLs are allowed.".to_string())
    })?;

    let without_fragment = rest.split('#').next().unwrap_or(rest);
    let (authority, path_and_query) = match without_fragment.find(['/', '?']) {
        Some(idx) => {
            let auth = &without_fragment[..idx];
            let tail = &without_fragment[idx..];
            if tail.starts_with('?') {
                (auth, format!("/{}", tail))
            } else {
                (auth, tail.to_string())
            }
        }
        None => (without_fragment, "/".to_string()),
    };

    if authority.is_empty() || authority.contains('@') || authority.contains('[') || authority.contains(']') {
        return Err(ThumbnailError::SecurityBlocked(
            "Invalid authority in thumbnail URL.".to_string(),
        ));
    }

    let (host, port) = match authority.split_once(':') {
        Some((h, p)) => {
            if p != "443" {
                return Err(ThumbnailError::SecurityBlocked(
                    "Non-standard HTTPS port is not allowed for thumbnails.".to_string(),
                ));
            }
            (h, 443u16)
        }
        None => (authority, 443u16),
    };

    if !host
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
    {
        return Err(ThumbnailError::SecurityBlocked(
            "Thumbnail host contains invalid characters.".to_string(),
        ));
    }

    if !is_allowed_thumbnail_host(host) {
        return Err(ThumbnailError::SecurityBlocked(format!(
            "Thumbnail domain '{}' is not in the allowlisted media CDN list.",
            host.to_ascii_lowercase()
        )));
    }

    Ok(ParsedHttpsUrl {
        host: host.to_ascii_lowercase(),
        port,
        path_and_query,
    })
}

/// Resolves a redirect `Location` header relative to the current URL and validates it
/// against the exact same HTTPS + allowlisted CDN policy.
pub fn validate_redirect_target(
    current: &ParsedHttpsUrl,
    location: &str,
) -> Result<String, ThumbnailError> {
    let loc = location.trim();
    if loc.is_empty() {
        return Err(ThumbnailError::SecurityBlocked(
            "Empty redirect Location header.".to_string(),
        ));
    }
    let candidate = if loc.starts_with("https://") || loc.starts_with("http://") {
        loc.to_string()
    } else if loc.starts_with("//") {
        format!("https:{}", loc)
    } else if loc.starts_with('/') {
        format!("https://{}{}", current.host, loc)
    } else {
        return Err(ThumbnailError::SecurityBlocked(
            "Relative non-root redirect target is not allowed.".to_string(),
        ));
    };

    validate_remote_thumbnail_url(&candidate)?;
    Ok(candidate)
}

pub fn validate_thumbnail_content_type(content_type: &str) -> Result<(), ThumbnailError> {
    let mime = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    match mime.as_str() {
        "image/jpeg" | "image/jpg" | "image/png" | "image/webp" | "image/gif" => Ok(()),
        _ => Err(ThumbnailError::SecurityBlocked(format!(
            "Unsupported thumbnail Content-Type '{}'.",
            mime
        ))),
    }
}

/// Redacts query parameters from remote CDN URLs so signed tokens (`oh`, `oe`, `sig`, etc.)
/// never appear in logs or error messages.
pub fn redact_url_for_log(raw: &str) -> String {
    let without_frag = raw.split('#').next().unwrap_or(raw);
    match without_frag.split_once('?') {
        Some((base, _)) => format!("{}?[redacted]", base),
        None => without_frag.to_string(),
    }
}

fn verify_dns_resolved_ips(host: &str, port: u16) -> Result<(), ThumbnailError> {
    let addrs = (host, port)
        .to_socket_addrs()
        .map_err(|e| ThumbnailError::FetchFailed(format!("DNS resolution failed: {}", e)))?;
    let mut saw_any = false;
    for addr in addrs {
        saw_any = true;
        if is_forbidden_ip(addr.ip()) {
            return Err(ThumbnailError::SecurityBlocked(format!(
                "Resolved IP for '{}' is in a forbidden/private range.",
                host
            )));
        }
    }
    if !saw_any {
        return Err(ThumbnailError::FetchFailed(
            "DNS resolution returned no addresses.".to_string(),
        ));
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn fetch_remote_image_bytes_safe(initial_url: &str) -> Result<(Vec<u8>, String), ThumbnailError> {
    let mut current_url = initial_url.to_string();

    for _hop in 0..=MAX_REMOTE_REDIRECTS {
        let parsed = validate_remote_thumbnail_url(&current_url)?;
        verify_dns_resolved_ips(&parsed.host, parsed.port)?;

        let resp = winhttp_get_single_hop(&parsed)?;
        if matches!(resp.status_code, 301 | 302 | 303 | 307 | 308) {
            let location = resp.location.ok_or_else(|| {
                ThumbnailError::FetchFailed("Redirect response missing Location header.".to_string())
            })?;
            current_url = validate_redirect_target(&parsed, &location)?;
            continue;
        }
        if resp.status_code != 200 {
            return Err(ThumbnailError::FetchFailed(format!(
                "Remote CDN returned HTTP {} for {}",
                resp.status_code,
                redact_url_for_log(&current_url)
            )));
        }
        let ct = resp.content_type.unwrap_or_default();
        validate_thumbnail_content_type(&ct)?;
        if resp.body.is_empty() {
            return Err(ThumbnailError::FetchFailed(
                "Remote thumbnail body is empty.".to_string(),
            ));
        }
        return Ok((resp.body, ct));
    }

    Err(ThumbnailError::SecurityBlocked(
        "Exceeded maximum redirect hops for remote thumbnail.".to_string(),
    ))
}

#[cfg(not(target_os = "windows"))]
fn fetch_remote_image_bytes_safe(_initial_url: &str) -> Result<(Vec<u8>, String), ThumbnailError> {
    Err(ThumbnailError::FetchFailed(
        "WinHTTP native fetcher is only available on Windows.".to_string(),
    ))
}

#[cfg(target_os = "windows")]
struct WinHttpResponse {
    status_code: u32,
    content_type: Option<String>,
    location: Option<String>,
    body: Vec<u8>,
}

#[cfg(target_os = "windows")]
fn winhttp_get_single_hop(parsed: &ParsedHttpsUrl) -> Result<WinHttpResponse, ThumbnailError> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;

    type HInternet = *mut c_void;

    const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
    const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
    const WINHTTP_OPTION_DISABLE_FEATURE: u32 = 63;
    const WINHTTP_DISABLE_REDIRECTS: u32 = 0x0000_0002;
    const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
    const WINHTTP_QUERY_CONTENT_TYPE: u32 = 1;
    const WINHTTP_QUERY_LOCATION: u32 = 33;
    const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;

    #[link(name = "winhttp")]
    extern "system" {
        fn WinHttpOpen(
            psz_agent_w: *const u16,
            dw_access_type: u32,
            psz_proxy_w: *const u16,
            psz_proxy_bypass_w: *const u16,
            dw_flags: u32,
        ) -> HInternet;
        fn WinHttpSetTimeouts(
            h_internet: HInternet,
            n_resolve_timeout: i32,
            n_connect_timeout: i32,
            n_send_timeout: i32,
            n_receive_timeout: i32,
        ) -> i32;
        fn WinHttpConnect(
            h_session: HInternet,
            pswz_server_name: *const u16,
            n_server_port: u16,
            dw_reserved: u32,
        ) -> HInternet;
        fn WinHttpOpenRequest(
            h_connect: HInternet,
            pwsz_verb: *const u16,
            pwsz_object_name: *const u16,
            pwsz_version: *const u16,
            pwsz_referrer: *const u16,
            ppwsz_accept_types: *const *const u16,
            dw_flags: u32,
        ) -> HInternet;
        fn WinHttpSetOption(
            h_internet: HInternet,
            dw_option: u32,
            lp_buffer: *const c_void,
            dw_buffer_length: u32,
        ) -> i32;
        fn WinHttpSendRequest(
            h_request: HInternet,
            lpsz_headers: *const u16,
            dw_headers_length: u32,
            lp_optional: *const c_void,
            dw_optional_length: u32,
            dw_total_length: u32,
            dw_context: usize,
        ) -> i32;
        fn WinHttpReceiveResponse(h_request: HInternet, lp_reserved: *mut c_void) -> i32;
        fn WinHttpQueryHeaders(
            h_request: HInternet,
            dw_info_level: u32,
            pwsz_name: *const u16,
            lp_buffer: *mut c_void,
            lpdw_buffer_length: *mut u32,
            lpdw_index: *mut u32,
        ) -> i32;
        fn WinHttpReadData(
            h_request: HInternet,
            lp_buffer: *mut c_void,
            dw_number_of_bytes_to_read: u32,
            lpdw_number_of_bytes_read: *mut u32,
        ) -> i32;
        fn WinHttpCloseHandle(h_internet: HInternet) -> i32;
    }

    struct HandleGuard(HInternet);
    impl Drop for HandleGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    WinHttpCloseHandle(self.0);
                }
            }
        }
    }

    fn to_wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    fn query_header_string(h_req: HInternet, level: u32) -> Option<String> {
        let mut buf = vec![0u16; 1024];
        let mut byte_len = (buf.len() * 2) as u32;
        let ok = unsafe {
            WinHttpQueryHeaders(
                h_req,
                level,
                std::ptr::null(),
                buf.as_mut_ptr() as *mut c_void,
                &mut byte_len,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return None;
        }
        let u16_len = (byte_len as usize) / 2;
        let slice = &buf[..u16_len.min(buf.len())];
        let trimmed = slice.iter().take_while(|&&c| c != 0).copied().collect::<Vec<u16>>();
        Some(String::from_utf16_lossy(&trimmed))
    }

    let agent = to_wide("JettKit/1.0");
    let h_session = unsafe {
        WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        )
    };
    if h_session.is_null() {
        return Err(ThumbnailError::FetchFailed(
            "WinHttpOpen failed.".to_string(),
        ));
    }
    let _session_guard = HandleGuard(h_session);

    unsafe {
        WinHttpSetTimeouts(h_session, 5_000, 5_000, 5_000, 10_000);
    }

    let host_w = to_wide(&parsed.host);
    let h_connect = unsafe { WinHttpConnect(h_session, host_w.as_ptr(), parsed.port, 0) };
    if h_connect.is_null() {
        return Err(ThumbnailError::FetchFailed(
            "WinHttpConnect failed.".to_string(),
        ));
    }
    let _connect_guard = HandleGuard(h_connect);

    let verb_w = to_wide("GET");
    let path_w = to_wide(&parsed.path_and_query);
    let h_request = unsafe {
        WinHttpOpenRequest(
            h_connect,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        )
    };
    if h_request.is_null() {
        return Err(ThumbnailError::FetchFailed(
            "WinHttpOpenRequest failed.".to_string(),
        ));
    }
    let _request_guard = HandleGuard(h_request);

    // Strictly disable automatic redirects so EVERY hop is validated by our allowlist + SSRF guard
    let disable_redirects = WINHTTP_DISABLE_REDIRECTS;
    let opt_ok = unsafe {
        WinHttpSetOption(
            h_request,
            WINHTTP_OPTION_DISABLE_FEATURE,
            &disable_redirects as *const u32 as *const c_void,
            std::mem::size_of::<u32>() as u32,
        )
    };
    if opt_ok == 0 {
        return Err(ThumbnailError::FetchFailed(
            "Failed to disable WinHTTP automatic redirects.".to_string(),
        ));
    }

    let send_ok = unsafe {
        WinHttpSendRequest(
            h_request,
            std::ptr::null(),
            0,
            std::ptr::null(),
            0,
            0,
            0,
        )
    };
    if send_ok == 0 {
        return Err(ThumbnailError::FetchFailed(
            "WinHttpSendRequest failed.".to_string(),
        ));
    }

    let recv_ok = unsafe { WinHttpReceiveResponse(h_request, std::ptr::null_mut()) };
    if recv_ok == 0 {
        return Err(ThumbnailError::FetchFailed(
            "WinHttpReceiveResponse failed.".to_string(),
        ));
    }

    let mut status_code: u32 = 0;
    let mut status_size = std::mem::size_of::<u32>() as u32;
    let st_ok = unsafe {
        WinHttpQueryHeaders(
            h_request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            &mut status_code as *mut u32 as *mut c_void,
            &mut status_size,
            std::ptr::null_mut(),
        )
    };
    if st_ok == 0 {
        return Err(ThumbnailError::FetchFailed(
            "Failed to read HTTP status code.".to_string(),
        ));
    }

    let content_type = query_header_string(h_request, WINHTTP_QUERY_CONTENT_TYPE);
    let location = query_header_string(h_request, WINHTTP_QUERY_LOCATION);

    if matches!(status_code, 301 | 302 | 303 | 307 | 308) {
        return Ok(WinHttpResponse {
            status_code,
            content_type,
            location,
            body: Vec::new(),
        });
    }

    let mut body = Vec::new();
    let mut chunk = [0u8; 16_384];
    loop {
        let mut bytes_read: u32 = 0;
        let ok = unsafe {
            WinHttpReadData(
                h_request,
                chunk.as_mut_ptr() as *mut c_void,
                chunk.len() as u32,
                &mut bytes_read,
            )
        };
        if ok == 0 {
            return Err(ThumbnailError::FetchFailed(
                "WinHttpReadData failed.".to_string(),
            ));
        }
        if bytes_read == 0 {
            break;
        }
        if body.len().saturating_add(bytes_read as usize) > MAX_REMOTE_THUMBNAIL_BYTES {
            return Err(ThumbnailError::SecurityBlocked(
                "Remote thumbnail exceeds 5 MiB download limit.".to_string(),
            ));
        }
        body.extend_from_slice(&chunk[..bytes_read as usize]);
    }

    Ok(WinHttpResponse {
        status_code,
        content_type,
        location,
        body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[tokio::test]
    async fn local_image_thumbnail_generation_caching_invalidation_and_eviction() {
        let temp = tempfile::tempdir().expect("tempdir");
        let cache_dir = temp.path().join("cache");
        let service = ThumbnailService::new(ThumbnailCacheConfig {
            cache_dir: cache_dir.clone(),
            memory_max_entries: 2,
            disk_max_bytes: 512 * 1024,
            disk_max_entries: 2,
        });

        let img_path = temp.path().join("sample.png");
        let mut img = RgbaImage::new(640, 360);
        for (x, y, px) in img.enumerate_pixels_mut() {
            *px = Rgba([(x % 255) as u8, (y % 255) as u8, 180, 200]);
        }
        img.save(&img_path).expect("save sample png");

        // 1. First generation (cache miss)
        let r1 = service
            .get_or_generate_local(ThumbnailRequest {
                source_path: img_path.display().to_string(),
                kind: ThumbnailKind::Auto,
                max_width: 240,
                max_height: 180,
                request_id: None,
            })
            .await
            .expect("generate thumbnail");
        assert_eq!(r1.status, "ready");
        assert!(!r1.cache_hit);
        assert!(r1.width.unwrap_or(0) <= 240);
        assert!(r1.height.unwrap_or(0) <= 180);
        assert!(Path::new(r1.thumbnail_path.as_ref().unwrap()).is_file());

        // 2. Second request (memory LRU cache hit)
        let r2 = service
            .get_or_generate_local(ThumbnailRequest {
                source_path: img_path.display().to_string(),
                kind: ThumbnailKind::Auto,
                max_width: 240,
                max_height: 180,
                request_id: None,
            })
            .await
            .expect("cached thumbnail");
        assert!(r2.cache_hit);
        assert_eq!(r2.cache_key, r1.cache_key);

        // 3. Modify file size -> cache key must invalidate automatically
        let mut bigger = RgbaImage::new(700, 400);
        for (x, y, px) in bigger.enumerate_pixels_mut() {
            *px = Rgba([((x * 3) % 255) as u8, ((y * 5) % 255) as u8, 90, 255]);
        }
        bigger.save(&img_path).expect("overwrite sample png");
        let r3 = service
            .get_or_generate_local(ThumbnailRequest {
                source_path: img_path.display().to_string(),
                kind: ThumbnailKind::Auto,
                max_width: 240,
                max_height: 180,
                request_id: None,
            })
            .await
            .expect("regenerated thumbnail");
        assert_ne!(r3.cache_key, r1.cache_key);
        assert!(!r3.cache_hit);

        // 4. Generate a 3rd distinct file -> disk_max_entries=2 must evict oldest
        let img2 = temp.path().join("second.png");
        img.save(&img2).expect("save second");
        let _r4 = service
            .get_or_generate_local(ThumbnailRequest {
                source_path: img2.display().to_string(),
                kind: ThumbnailKind::Image,
                max_width: 160,
                max_height: 160,
                request_id: None,
            })
            .await
            .expect("third thumbnail");

        let stats = service.cache_stats();
        assert!(stats.disk_entries <= 2);
        assert!(stats.memory_entries <= 2);

        // 5. Invalidate for source must remove cache without deleting original file
        service.invalidate_for_source(&img_path.display().to_string());
        assert!(img_path.is_file(), "Original user file must NEVER be deleted");

        // 6. Missing file returns SourceNotFound
        let err = service
            .get_or_generate_local(ThumbnailRequest {
                source_path: temp.path().join("missing.png").display().to_string(),
                kind: ThumbnailKind::Auto,
                max_width: 200,
                max_height: 200,
                request_id: None,
            })
            .await
            .expect_err("missing file must error");
        assert!(matches!(err, ThumbnailError::SourceNotFound(_)));

        // 7. Clear cache empties disk & memory
        let cleared = service.clear_cache().expect("clear cache");
        assert_eq!(cleared.disk_entries, 0);
        assert_eq!(cleared.disk_bytes, 0);
        assert_eq!(cleared.memory_entries, 0);
    }

    #[test]
    fn remote_thumbnail_ssrf_domain_and_redirect_validation() {
        // Allowed CDNs
        assert!(validate_remote_thumbnail_url("https://i.ytimg.com/vi/abc123/hqdefault.jpg").is_ok());
        assert!(validate_remote_thumbnail_url("https://p16-sign-sg.tiktokcdn.com/obj/thumb.jpeg?x-expires=123").is_ok());
        assert!(validate_remote_thumbnail_url("https://scontent-sin6-2.cdninstagram.com/v/t51.2885-15/img.jpg").is_ok());

        // Blocked schemes, non-allowlisted domains, localhost, private IPs, userinfo, non-443 ports
        assert!(validate_remote_thumbnail_url("http://i.ytimg.com/vi/abc/hqdefault.jpg").is_err());
        assert!(validate_remote_thumbnail_url("https://evil.example.com/thumb.jpg").is_err());
        assert!(validate_remote_thumbnail_url("https://localhost/thumb.jpg").is_err());
        assert!(validate_remote_thumbnail_url("https://127.0.0.1/thumb.jpg").is_err());
        assert!(validate_remote_thumbnail_url("https://169.254.169.254/latest/meta-data/").is_err());
        assert!(validate_remote_thumbnail_url("https://user:pass@i.ytimg.com/a.jpg").is_err());
        assert!(validate_remote_thumbnail_url("https://i.ytimg.com:8443/a.jpg").is_err());
        assert!(validate_remote_thumbnail_url("https://notytimg.com/a.jpg").is_err());

        // Forbidden IP ranges (SSRF)
        assert!(is_forbidden_ip("127.0.0.1".parse().unwrap()));
        assert!(is_forbidden_ip("10.0.0.1".parse().unwrap()));
        assert!(is_forbidden_ip("172.16.5.1".parse().unwrap()));
        assert!(is_forbidden_ip("192.168.1.1".parse().unwrap()));
        assert!(is_forbidden_ip("169.254.169.254".parse().unwrap()));
        assert!(is_forbidden_ip("100.64.0.1".parse().unwrap()));
        assert!(is_forbidden_ip("::1".parse().unwrap()));
        assert!(is_forbidden_ip("fe80::1".parse().unwrap()));
        assert!(is_forbidden_ip("fc00::1".parse().unwrap()));
        assert!(!is_forbidden_ip("8.8.8.8".parse().unwrap()));
        assert!(!is_forbidden_ip("142.250.190.78".parse().unwrap()));

        // Redirect validation blocks escaping allowlist or downgrading to HTTP
        let cur = validate_remote_thumbnail_url("https://i.ytimg.com/vi/abc/maxresdefault.jpg").unwrap();
        assert!(validate_redirect_target(&cur, "https://i9.ytimg.com/vi/abc/hqdefault.jpg").is_ok());
        assert!(validate_redirect_target(&cur, "/vi/abc/hqdefault.jpg").is_ok());
        assert!(validate_redirect_target(&cur, "http://i.ytimg.com/vi/abc/hqdefault.jpg").is_err());
        assert!(validate_redirect_target(&cur, "https://127.0.0.1/secret").is_err());
        assert!(validate_redirect_target(&cur, "https://attacker.com/steal.jpg").is_err());

        // Content-Type & URL redaction
        assert!(validate_thumbnail_content_type("image/jpeg; charset=utf-8").is_ok());
        assert!(validate_thumbnail_content_type("image/webp").is_ok());
        assert!(validate_thumbnail_content_type("text/html").is_err());
        assert_eq!(
            redact_url_for_log("https://scontent.cdninstagram.com/a.jpg?oh=secret123&oe=456"),
            "https://scontent.cdninstagram.com/a.jpg?[redacted]"
        );
    }

    #[test]
    fn filmstrip_timestamps_are_evenly_distributed_and_bounded() {
        let ts = compute_filmstrip_timestamps(12.0, 6);
        assert_eq!(ts.len(), 6);
        // Expected segment centers: 1.0, 3.0, 5.0, 7.0, 9.0, 11.0
        for (i, expected) in [1.0, 3.0, 5.0, 7.0, 9.0, 11.0].iter().enumerate() {
            assert!(
                (ts[i] - expected).abs() < 0.01,
                "frame {} expected {}, got {}",
                i,
                expected,
                ts[i]
            );
        }
        // Strictly monotonic and within bounds
        for w in ts.windows(2) {
            assert!(w[0] < w[1]);
        }
        assert!(ts.last().copied().unwrap() < 12.0);

        // Zero / non-finite duration falls back safely
        assert_eq!(compute_filmstrip_timestamps(0.0, 4), vec![0.0; 4]);
        assert_eq!(compute_filmstrip_timestamps(f64::NAN, 3), vec![0.0; 3]);
    }

    #[tokio::test]
    async fn video_filmstrip_extraction_caching_portrait_rotation_and_cancel() {
        let Some(bins) = get_ffmpeg_binaries() else {
            return;
        };

        let temp = tempfile::tempdir().expect("tempdir");
        let cache_dir = temp.path().join("cache");
        let service = Arc::new(ThumbnailService::new(ThumbnailCacheConfig {
            cache_dir: cache_dir.clone(),
            memory_max_entries: 16,
            disk_max_bytes: 16 * 1024 * 1024,
            disk_max_entries: 100,
        }));

        // 1. Landscape 6s video (320x180)
        let landscape_path = temp.path().join("landscape.mp4");
        let status = Command::new(&bins.ffmpeg_path)
            .args([
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=320x180:rate=15:duration=6",
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-pix_fmt",
                "yuv420p",
            ])
            .arg(&landscape_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("ffmpeg landscape");
        assert!(status.success(), "failed to create landscape test video");

        let progressive_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let prog_clone = Arc::clone(&progressive_count);
        let res1 = service
            .generate_video_filmstrip(
                &landscape_path.display().to_string(),
                6,
                160,
                Some("req-land-1".to_string()),
                move |_| {
                    prog_clone.fetch_add(1, Ordering::SeqCst);
                },
            )
            .await
            .expect("filmstrip landscape");

        assert_eq!(res1.status, "ready");
        assert!(!res1.cache_hit);
        assert_eq!(res1.frames.len(), 6);
        assert_eq!(progressive_count.load(Ordering::SeqCst), 6);
        assert!((res1.duration_sec - 6.0).abs() < 0.5);
        for (i, frame) in res1.frames.iter().enumerate() {
            assert_eq!(frame.index, i as u32);
            assert!(Path::new(&frame.thumbnail_path).is_file());
            assert!(
                frame.width > frame.height,
                "expected landscape frame, got {}x{}",
                frame.width,
                frame.height
            );
            assert!(frame.width <= 160);
        }

        // Second call must hit disk cache
        let res2 = service
            .generate_video_filmstrip(
                &landscape_path.display().to_string(),
                6,
                160,
                Some("req-land-2".to_string()),
                |_| {},
            )
            .await
            .expect("filmstrip landscape cached");
        assert_eq!(res2.status, "ready");
        assert!(res2.cache_hit);
        assert_eq!(res2.frames.len(), 6);

        // 2. Rotated video (320x180 encoded with 90-degree display rotation -> portrait output)
        let rotated_path = temp.path().join("rotated_portrait.mp4");
        let status_rot = Command::new(&bins.ffmpeg_path)
            .args([
                "-y",
                "-display_rotation",
                "90",
                "-i",
            ])
            .arg(&landscape_path)
            .args(["-c", "copy"])
            .arg(&rotated_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("ffmpeg rotated");
        assert!(status_rot.success(), "failed to create rotated video");

        let res_rot = service
            .generate_video_filmstrip(
                &rotated_path.display().to_string(),
                4,
                160,
                Some("req-rot-1".to_string()),
                |_| {},
            )
            .await
            .expect("filmstrip rotated");
        assert_eq!(res_rot.status, "ready");
        assert_eq!(res_rot.frames.len(), 4);
        for frame in &res_rot.frames {
            assert!(
                frame.height > frame.width,
                "expected autorotated portrait frame (height > width), got {}x{}",
                frame.width,
                frame.height
            );
            assert!(frame.height <= 160);
        }

        // 3. Cancellation test: cancel immediately after starting a fresh uncached request
        let svc_cancel = Arc::clone(&service);
        let path_cancel = landscape_path.display().to_string();
        let req_cancel = "req-cancel-mid".to_string();
        let req_cancel_trigger = req_cancel.clone();

        // Trigger cancellation as soon as frame 0 is emitted (guarantees mid-flight cancellation)
        let svc_for_cb = Arc::clone(&service);
        let cancel_result = svc_cancel
            .generate_video_filmstrip(
                &path_cancel,
                12,
                140,
                Some(req_cancel),
                move |_| {
                    svc_for_cb.cancel_request(&req_cancel_trigger);
                },
            )
            .await;

        assert!(
            matches!(cancel_result, Err(ThumbnailError::Cancelled)),
            "expected Cancelled error, got {:?}",
            cancel_result
        );
    }

    #[tokio::test]
    async fn audio_waveform_peak_rms_silence_amplitude_changes_and_cache() {
        let Some(bins) = get_ffmpeg_binaries() else {
            return;
        };

        let temp = tempfile::tempdir().expect("tempdir");
        let cache_dir = temp.path().join("cache");
        let service = ThumbnailService::new(ThumbnailCacheConfig {
            cache_dir,
            memory_max_entries: 16,
            disk_max_bytes: 16 * 1024 * 1024,
            disk_max_entries: 100,
        });

        // 6-second stereo WAV: [0..2s] silence, [2..4s] quiet (0.15), [4..6s] loud (0.85)
        let audio_path = temp.path().join("dynamic_envelope.wav");
        let status = Command::new(&bins.ffmpeg_path)
            .args([
                "-y",
                "-f",
                "lavfi",
                "-i",
                "anullsrc=r=44100:cl=stereo:d=2",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:sample_rate=44100:duration=2,volume=1.2",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:sample_rate=44100:duration=2,volume=6.8",
                "-filter_complex",
                "[0:a][1:a][2:a]concat=n=3:v=0:a=1[out]",
                "-map",
                "[out]",
                "-ar",
                "44100",
                "-ac",
                "2",
                "-c:a",
                "pcm_s16le",
            ])
            .arg(&audio_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("ffmpeg dynamic wav");
        assert!(status.success(), "failed to create dynamic test wav");

        let wf1 = service
            .generate_audio_waveform(&audio_path.display().to_string(), 60, Some("wf-1".to_string()))
            .await
            .expect("waveform generation");

        assert_eq!(wf1.status, "ready");
        assert!(!wf1.cache_hit);
        assert_eq!(wf1.buckets, 60);
        assert_eq!(wf1.peaks.len(), 60);
        assert_eq!(wf1.rms.len(), 60);
        assert!((wf1.duration_sec - 6.0).abs() < 0.2);

        // Segment 0..2s (buckets 2..18) must be near-zero silence
        let silence_max = wf1.peaks[2..18].iter().copied().fold(0.0_f32, f32::max);
        assert!(
            silence_max < 0.01,
            "expected silence peak < 0.01, got {}",
            silence_max
        );

        // Segment 2..4s (buckets 22..38) quiet ~0.15 peak
        let quiet_avg: f32 = wf1.peaks[22..38].iter().sum::<f32>() / 16.0;
        assert!(
            (0.08..=0.25).contains(&quiet_avg),
            "expected quiet peak avg ~0.15, got {}",
            quiet_avg
        );

        // Segment 4..6s (buckets 42..58) loud ~0.85 peak, rms ~0.60
        let loud_avg: f32 = wf1.peaks[42..58].iter().sum::<f32>() / 16.0;
        let loud_rms_avg: f32 = wf1.rms[42..58].iter().sum::<f32>() / 16.0;
        assert!(
            loud_avg > 0.70,
            "expected loud peak avg > 0.70, got {}",
            loud_avg
        );
        assert!(
            loud_rms_avg > 0.45 && loud_rms_avg < loud_avg,
            "expected loud rms between 0.45 and peak ({}), got {}",
            loud_avg,
            loud_rms_avg
        );
        assert!(loud_avg > quiet_avg * 3.0);

        // Second call must hit disk cache
        let wf2 = service
            .generate_audio_waveform(&audio_path.display().to_string(), 60, Some("wf-2".to_string()))
            .await
            .expect("waveform cache hit");
        assert!(wf2.cache_hit);
        assert_eq!(wf2.peaks, wf1.peaks);
    }
}
