use std::collections::VecDeque;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::UNIX_EPOCH;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{ColorType, ImageFormat, ImageReader, Rgb, RgbImage};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::files::{
    cleanup_temp_file, resolve_non_colliding_path, temp_output_path, validate_output_dir,
};

const MAX_PIXELS: u64 = 64_000_000; // 64 MP safety limit
const MAX_PREVIEW_PIXELS: u64 = 16_000_000; // 16 MP cap for interactive preview RAM safety
const MAX_PREVIEW_CACHE_ENTRIES: usize = 20;
const MAX_PREVIEW_CACHE_BYTES: u64 = 32 * 1024 * 1024; // 32 MiB

#[derive(Debug, Error)]
pub enum ImageEngineError {
    #[error("Source file not found: {0}")]
    SourceNotFound(String),
    #[error("Unsupported image format: {0}")]
    UnsupportedFormat(String),
    #[error("Image exceeds maximum pixel limit (64 MP): {0}x{1}")]
    TooLarge(u32, u32),
    #[error("Failed to decode image: {0}")]
    Decode(String),
    #[error("Failed to encode image: {0}")]
    Encode(String),
    #[error("Output validation failed: {0}")]
    Validation(String),
    #[error("Output folder unavailable: {0}")]
    OutputDir(String),
    #[error("Task cancelled")]
    Cancelled,
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageInspectResult {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub mime_type: String,
    pub width: u32,
    pub height: u32,
    pub has_alpha: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageConvertOptions {
    pub target_format: String,
    pub quality: u8,
    pub resize_enabled: bool,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub lock_aspect_ratio: bool,
    pub jpeg_background: Option<String>,
    pub output_dir: String,
}

#[derive(Debug, Clone)]
pub struct ImageConvertOutput {
    pub output_name: String,
    pub output_path: PathBuf,
    pub output_bytes: u64,
    pub width: u32,
    pub height: u32,
}

pub fn inspect_image(path: &Path) -> Result<ImageInspectResult, ImageEngineError> {
    if !path.exists() {
        return Err(ImageEngineError::SourceNotFound(path.display().to_string()));
    }
    let metadata = fs::metadata(path)?;
    let size_bytes = metadata.len();
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("image")
        .to_string();

    let reader = ImageReader::open(path)
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?
        .with_guessed_format()
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?;

    let format = reader.format();
    let mime_type = match format {
        Some(image::ImageFormat::Png) => "image/png",
        Some(image::ImageFormat::WebP) => "image/webp",
        Some(image::ImageFormat::Jpeg) => "image/jpeg",
        _ => "application/octet-stream",
    }
    .to_string();

    let (width, height) = reader
        .into_dimensions()
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?;

    if (width as u64) * (height as u64) > MAX_PIXELS {
        return Err(ImageEngineError::TooLarge(width, height));
    }

    // Check alpha channel by decoding color type safely for small-to-normal images
    let img = ImageReader::open(path)
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?
        .with_guessed_format()
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?
        .decode()
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?;

    let has_alpha = matches!(
        img.color(),
        ColorType::Rgba8 | ColorType::Rgba16 | ColorType::Rgba32F | ColorType::La8 | ColorType::La16
    );

    Ok(ImageInspectResult {
        name,
        path: path.display().to_string(),
        size_bytes,
        mime_type,
        width,
        height,
        has_alpha,
    })
}

/// Converts a supported raster image to WebP, JPEG (with alpha flattening), or PNG (lossless),
/// writing to a temporary file in the target volume, validating the output, and atomically
/// renaming to a non-colliding filename.
pub fn convert_image<F>(
    job_id: &str,
    source_path: &Path,
    options: &ImageConvertOptions,
    cancel_flag: &AtomicBool,
    mut on_progress: F,
) -> Result<ImageConvertOutput, ImageEngineError>
where
    F: FnMut(&str, u8),
{
    let normalized_fmt = options.target_format.trim().to_lowercase();
    let (ext, expected_format) = match normalized_fmt.as_str() {
        "webp" => ("webp", ImageFormat::WebP),
        "jpeg" | "jpg" => ("jpg", ImageFormat::Jpeg),
        "png" => ("png", ImageFormat::Png),
        _ => {
            return Err(ImageEngineError::UnsupportedFormat(
                options.target_format.clone(),
            ));
        }
    };

    if cancel_flag.load(Ordering::SeqCst) {
        return Err(ImageEngineError::Cancelled);
    }

    if !source_path.exists() {
        return Err(ImageEngineError::SourceNotFound(
            source_path.display().to_string(),
        ));
    }

    let output_dir = PathBuf::from(&options.output_dir);
    validate_output_dir(&output_dir).map_err(|e| ImageEngineError::OutputDir(e.to_string()))?;

    on_progress("Decoding source image", 15);
    let reader = ImageReader::open(source_path)
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?
        .with_guessed_format()
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?;

    let (orig_w, orig_h) = reader
        .into_dimensions()
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?;
    if (orig_w as u64) * (orig_h as u64) > MAX_PIXELS {
        return Err(ImageEngineError::TooLarge(orig_w, orig_h));
    }

    let mut img = ImageReader::open(source_path)
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?
        .with_guessed_format()
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?
        .decode()
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?;

    if cancel_flag.load(Ordering::SeqCst) {
        return Err(ImageEngineError::Cancelled);
    }

    if options.resize_enabled {
        on_progress("Resizing image", 35);
        let (target_w, target_h) = compute_resize_dimensions(
            orig_w,
            orig_h,
            options.width,
            options.height,
            options.lock_aspect_ratio,
        );
        if target_w != orig_w || target_h != orig_h {
            img = img.resize_exact(target_w, target_h, FilterType::Lanczos3);
        }
    }

    if cancel_flag.load(Ordering::SeqCst) {
        return Err(ImageEngineError::Cancelled);
    }

    let (out_w, out_h) = (img.width(), img.height());
    let encoded_bytes: Vec<u8> = match expected_format {
        ImageFormat::WebP => {
            on_progress("Encoding WebP (preserving RGBA)", 60);
            let rgba = img.to_rgba8();
            let encoder = webp::Encoder::from_rgba(rgba.as_raw(), out_w, out_h);
            let quality = options.quality.clamp(1, 100);
            let webp_memory = if quality >= 100 {
                encoder.encode_lossless()
            } else {
                encoder.encode(quality as f32)
            };
            if webp_memory.is_empty() {
                return Err(ImageEngineError::Encode(
                    "WebP encoder produced empty output".to_string(),
                ));
            }
            webp_memory.to_vec()
        }
        ImageFormat::Jpeg => {
            on_progress("Encoding JPEG (flattening alpha)", 60);
            let bg = parse_hex_rgb(options.jpeg_background.as_deref());
            let rgb = flatten_rgba_to_rgb(&img.to_rgba8(), bg);
            let mut buf = Vec::new();
            let quality = options.quality.clamp(1, 100);
            let mut encoder = JpegEncoder::new_with_quality(&mut buf, quality);
            encoder
                .encode(rgb.as_raw(), out_w, out_h, ColorType::Rgb8.into())
                .map_err(|e| ImageEngineError::Encode(e.to_string()))?;
            if buf.is_empty() {
                return Err(ImageEngineError::Encode(
                    "JPEG encoder produced empty output".to_string(),
                ));
            }
            buf
        }
        ImageFormat::Png => {
            on_progress("Encoding PNG (lossless)", 60);
            let mut buf = Vec::new();
            img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)
                .map_err(|e| ImageEngineError::Encode(e.to_string()))?;
            if buf.is_empty() {
                return Err(ImageEngineError::Encode(
                    "PNG encoder produced empty output".to_string(),
                ));
            }
            buf
        }
        _ => {
            return Err(ImageEngineError::UnsupportedFormat(
                options.target_format.clone(),
            ));
        }
    };

    if cancel_flag.load(Ordering::SeqCst) {
        return Err(ImageEngineError::Cancelled);
    }

    let temp_path = temp_output_path(&output_dir, job_id, ext);
    on_progress("Writing temporary output", 80);
    if let Err(e) = fs::write(&temp_path, &encoded_bytes) {
        cleanup_temp_file(&temp_path);
        return Err(ImageEngineError::Io(e));
    }

    if cancel_flag.load(Ordering::SeqCst) {
        cleanup_temp_file(&temp_path);
        return Err(ImageEngineError::Cancelled);
    }

    // Validate the written file before committing
    let validate_label = match expected_format {
        ImageFormat::WebP => "Validating WebP output",
        ImageFormat::Jpeg => "Validating JPEG output",
        ImageFormat::Png => "Validating PNG output",
        _ => "Validating output",
    };
    on_progress(validate_label, 92);
    if let Err(err) = validate_image_file(&temp_path, expected_format, out_w, out_h) {
        cleanup_temp_file(&temp_path);
        return Err(err);
    }

    if cancel_flag.load(Ordering::SeqCst) {
        cleanup_temp_file(&temp_path);
        return Err(ImageEngineError::Cancelled);
    }

    let stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("image");
    let final_path = resolve_non_colliding_path(&output_dir, stem, ext);

    if let Err(e) = fs::rename(&temp_path, &final_path) {
        cleanup_temp_file(&temp_path);
        return Err(ImageEngineError::Io(e));
    }

    let output_bytes = fs::metadata(&final_path)?.len();
    let default_name = format!("output.{}", ext);
    let output_name = final_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&default_name)
        .to_string();

    on_progress("Completed", 100);

    Ok(ImageConvertOutput {
        output_name,
        output_path: final_path,
        output_bytes,
        width: out_w,
        height: out_h,
    })
}

/// Backwards-compatible wrapper for WebP conversion (Phase 2 API).
pub fn convert_to_webp<F>(
    job_id: &str,
    source_path: &Path,
    options: &ImageConvertOptions,
    cancel_flag: &AtomicBool,
    on_progress: F,
) -> Result<ImageConvertOutput, ImageEngineError>
where
    F: FnMut(&str, u8),
{
    if options.target_format.trim().to_lowercase() != "webp" {
        return Err(ImageEngineError::UnsupportedFormat(
            options.target_format.clone(),
        ));
    }
    convert_image(job_id, source_path, options, cancel_flag, on_progress)
}

fn parse_hex_rgb(hex: Option<&str>) -> [u8; 3] {
    let raw = match hex {
        Some(s) => s.trim().trim_start_matches('#'),
        None => return [255, 255, 255],
    };
    if raw.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&raw[0..2], 16),
            u8::from_str_radix(&raw[2..4], 16),
            u8::from_str_radix(&raw[4..6], 16),
        ) {
            return [r, g, b];
        }
    }
    [255, 255, 255]
}

fn flatten_rgba_to_rgb(rgba: &image::RgbaImage, bg: [u8; 3]) -> RgbImage {
    let (w, h) = rgba.dimensions();
    let mut rgb = RgbImage::new(w, h);
    for (x, y, px) in rgba.enumerate_pixels() {
        let a = px[3] as u16;
        let inv_a = 255 - a;
        let r = ((px[0] as u16 * a + bg[0] as u16 * inv_a + 127) / 255) as u8;
        let g = ((px[1] as u16 * a + bg[1] as u16 * inv_a + 127) / 255) as u8;
        let b = ((px[2] as u16 * a + bg[2] as u16 * inv_a + 127) / 255) as u8;
        rgb.put_pixel(x, y, Rgb([r, g, b]));
    }
    rgb
}

fn validate_image_file(
    path: &Path,
    expected_format: ImageFormat,
    expected_w: u32,
    expected_h: u32,
) -> Result<(), ImageEngineError> {
    let meta = fs::metadata(path).map_err(|e| ImageEngineError::Validation(e.to_string()))?;
    if meta.len() == 0 {
        return Err(ImageEngineError::Validation(
            "Output image file is 0 bytes".to_string(),
        ));
    }

    let reader = ImageReader::open(path)
        .map_err(|e| ImageEngineError::Validation(e.to_string()))?
        .with_guessed_format()
        .map_err(|e| ImageEngineError::Validation(e.to_string()))?;

    if reader.format() != Some(expected_format) {
        return Err(ImageEngineError::Validation(format!(
            "Output file header does not match expected format {:?}",
            expected_format
        )));
    }

    let (w, h) = reader
        .into_dimensions()
        .map_err(|e| ImageEngineError::Validation(e.to_string()))?;

    if w != expected_w || h != expected_h {
        return Err(ImageEngineError::Validation(format!(
            "Output dimensions {}x{} do not match expected {}x{}",
            w, h, expected_w, expected_h
        )));
    }

    Ok(())
}

fn compute_resize_dimensions(
    orig_w: u32,
    orig_h: u32,
    req_w: Option<u32>,
    req_h: Option<u32>,
    lock_aspect: bool,
) -> (u32, u32) {
    let orig_w = orig_w.max(1);
    let orig_h = orig_h.max(1);
    match (req_w, req_h) {
        (Some(w), Some(h)) if !lock_aspect => (w.max(1), h.max(1)),
        (Some(w), _) => {
            let w = w.max(1);
            let h = ((orig_h as f64) * (w as f64) / (orig_w as f64))
                .round()
                .max(1.0) as u32;
            (w, h)
        }
        (None, Some(h)) => {
            let h = h.max(1);
            let w = ((orig_w as f64) * (h as f64) / (orig_h as f64))
                .round()
                .max(1.0) as u32;
            (w, h)
        }
        (None, None) => (orig_w, orig_h),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImagePreviewOptions {
    pub target_format: String,
    pub quality: u8,
    pub resize_enabled: bool,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub lock_aspect_ratio: bool,
    pub jpeg_background: Option<String>,
    /// Optional maximum edge in pixels for fast low-res preview while dragging sliders.
    pub max_preview_edge: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImagePreviewResult {
    pub preview_path: String,
    pub mime_type: String,
    pub original_bytes: u64,
    pub preview_bytes: u64,
    pub width: u32,
    pub height: u32,
    pub is_scaled: bool,
    pub cache_hit: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PreviewCacheKey {
    source_path: String,
    modified_ms: u128,
    source_bytes: u64,
    target_format: String,
    quality: u8,
    target_w: u32,
    target_h: u32,
    jpeg_bg: [u8; 3],
    max_preview_edge: Option<u32>,
}

struct PreviewCacheEntry {
    key: PreviewCacheKey,
    preview_path: PathBuf,
    mime_type: String,
    original_bytes: u64,
    preview_bytes: u64,
    width: u32,
    height: u32,
    is_scaled: bool,
}

struct ImagePreviewCache {
    entries: VecDeque<PreviewCacheEntry>,
    total_bytes: u64,
}

impl ImagePreviewCache {
    fn new() -> Self {
        Self {
            entries: VecDeque::new(),
            total_bytes: 0,
        }
    }

    fn get(&mut self, key: &PreviewCacheKey) -> Option<ImagePreviewResult> {
        let pos = self.entries.iter().position(|e| &e.key == key)?;
        let entry = self.entries.remove(pos)?;
        if !entry.preview_path.exists() {
            self.total_bytes = self.total_bytes.saturating_sub(entry.preview_bytes);
            return None;
        }
        let result = ImagePreviewResult {
            preview_path: entry.preview_path.display().to_string(),
            mime_type: entry.mime_type.clone(),
            original_bytes: entry.original_bytes,
            preview_bytes: entry.preview_bytes,
            width: entry.width,
            height: entry.height,
            is_scaled: entry.is_scaled,
            cache_hit: true,
        };
        self.entries.push_back(entry);
        Some(result)
    }

    fn insert(&mut self, entry: PreviewCacheEntry) {
        if let Some(pos) = self.entries.iter().position(|e| e.key == entry.key) {
            if let Some(old) = self.entries.remove(pos) {
                self.total_bytes = self.total_bytes.saturating_sub(old.preview_bytes);
                if old.preview_path != entry.preview_path {
                    cleanup_temp_file(&old.preview_path);
                }
            }
        }
        self.total_bytes = self.total_bytes.saturating_add(entry.preview_bytes);
        self.entries.push_back(entry);

        while self.entries.len() > MAX_PREVIEW_CACHE_ENTRIES
            || (self.total_bytes > MAX_PREVIEW_CACHE_BYTES && self.entries.len() > 1)
        {
            if let Some(evicted) = self.entries.pop_front() {
                self.total_bytes = self.total_bytes.saturating_sub(evicted.preview_bytes);
                cleanup_temp_file(&evicted.preview_path);
            } else {
                break;
            }
        }
    }
}

static IMAGE_PREVIEW_CACHE: OnceLock<Mutex<ImagePreviewCache>> = OnceLock::new();

fn preview_cache() -> &'static Mutex<ImagePreviewCache> {
    IMAGE_PREVIEW_CACHE.get_or_init(|| Mutex::new(ImagePreviewCache::new()))
}

pub fn image_preview_cache_dir() -> PathBuf {
    let dir = std::env::temp_dir().join("jettkit-image-preview-cache");
    let _ = fs::create_dir_all(&dir);
    dir
}

/// Generates a real encoded preview image (WebP/JPEG/PNG) in a bounded temporary cache.
/// Never modifies the source file.
pub fn generate_image_preview(
    source_path: &Path,
    options: &ImagePreviewOptions,
) -> Result<ImagePreviewResult, ImageEngineError> {
    if !source_path.exists() {
        return Err(ImageEngineError::SourceNotFound(
            source_path.display().to_string(),
        ));
    }

    let normalized_fmt = options.target_format.trim().to_lowercase();
    let (ext, expected_format, mime_type) = match normalized_fmt.as_str() {
        "webp" => ("webp", ImageFormat::WebP, "image/webp"),
        "jpeg" | "jpg" => ("jpg", ImageFormat::Jpeg, "image/jpeg"),
        "png" => ("png", ImageFormat::Png, "image/png"),
        _ => {
            return Err(ImageEngineError::UnsupportedFormat(
                options.target_format.clone(),
            ));
        }
    };

    let meta = fs::metadata(source_path)?;
    let original_bytes = meta.len();
    let modified_ms = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis())
        .unwrap_or(0);

    let reader = ImageReader::open(source_path)
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?
        .with_guessed_format()
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?;

    let (orig_w, orig_h) = reader
        .into_dimensions()
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?;
    if (orig_w as u64) * (orig_h as u64) > MAX_PIXELS {
        return Err(ImageEngineError::TooLarge(orig_w, orig_h));
    }

    let (desired_w, desired_h) = if options.resize_enabled {
        compute_resize_dimensions(
            orig_w,
            orig_h,
            options.width,
            options.height,
            options.lock_aspect_ratio,
        )
    } else {
        (orig_w, orig_h)
    };

    let quality = options.quality.clamp(1, 100);
    let bg = parse_hex_rgb(options.jpeg_background.as_deref());
    let clamped_max_edge = options.max_preview_edge.map(|e| e.clamp(128, 2048));

    let cache_key = PreviewCacheKey {
        source_path: source_path.display().to_string(),
        modified_ms,
        source_bytes: original_bytes,
        target_format: normalized_fmt.clone(),
        quality,
        target_w: desired_w,
        target_h: desired_h,
        jpeg_bg: bg,
        max_preview_edge: clamped_max_edge,
    };

    if let Ok(mut guard) = preview_cache().lock() {
        if let Some(hit) = guard.get(&cache_key) {
            return Ok(hit);
        }
    }

    let mut img = ImageReader::open(source_path)
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?
        .with_guessed_format()
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?
        .decode()
        .map_err(|e| ImageEngineError::Decode(e.to_string()))?;

    let mut is_scaled = false;
    let mut final_w = desired_w;
    let mut final_h = desired_h;

    // Apply interactive low-res cap when dragging slider
    if let Some(max_edge) = clamped_max_edge {
        let longest = final_w.max(final_h);
        if longest > max_edge {
            let scale = (max_edge as f64) / (longest as f64);
            final_w = ((final_w as f64) * scale).round().max(1.0) as u32;
            final_h = ((final_h as f64) * scale).round().max(1.0) as u32;
            is_scaled = true;
        }
    }

    // Enforce preview memory safety cap (16 MP)
    let px_count = (final_w as u64) * (final_h as u64);
    if px_count > MAX_PREVIEW_PIXELS {
        let scale = ((MAX_PREVIEW_PIXELS as f64) / (px_count as f64)).sqrt();
        final_w = ((final_w as f64) * scale).round().max(1.0) as u32;
        final_h = ((final_h as f64) * scale).round().max(1.0) as u32;
        is_scaled = true;
    }

    if final_w != img.width() || final_h != img.height() {
        let filter = if is_scaled {
            FilterType::Triangle
        } else {
            FilterType::Lanczos3
        };
        img = img.resize_exact(final_w, final_h, filter);
    }

    let (out_w, out_h) = (img.width(), img.height());
    let encoded_bytes: Vec<u8> = match expected_format {
        ImageFormat::WebP => {
            let rgba = img.to_rgba8();
            let encoder = webp::Encoder::from_rgba(rgba.as_raw(), out_w, out_h);
            let webp_memory = if quality >= 100 {
                encoder.encode_lossless()
            } else {
                encoder.encode(quality as f32)
            };
            if webp_memory.is_empty() {
                return Err(ImageEngineError::Encode(
                    "WebP preview encoder produced empty output".to_string(),
                ));
            }
            webp_memory.to_vec()
        }
        ImageFormat::Jpeg => {
            let rgb = flatten_rgba_to_rgb(&img.to_rgba8(), bg);
            let mut buf = Vec::new();
            let mut encoder = JpegEncoder::new_with_quality(&mut buf, quality);
            encoder
                .encode(rgb.as_raw(), out_w, out_h, ColorType::Rgb8.into())
                .map_err(|e| ImageEngineError::Encode(e.to_string()))?;
            if buf.is_empty() {
                return Err(ImageEngineError::Encode(
                    "JPEG preview encoder produced empty output".to_string(),
                ));
            }
            buf
        }
        ImageFormat::Png => {
            let mut buf = Vec::new();
            img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)
                .map_err(|e| ImageEngineError::Encode(e.to_string()))?;
            if buf.is_empty() {
                return Err(ImageEngineError::Encode(
                    "PNG preview encoder produced empty output".to_string(),
                ));
            }
            buf
        }
        _ => {
            return Err(ImageEngineError::UnsupportedFormat(
                options.target_format.clone(),
            ));
        }
    };

    let cache_dir = image_preview_cache_dir();
    let preview_path = cache_dir.join(format!("preview-{}.{}", uuid::Uuid::new_v4(), ext));
    fs::write(&preview_path, &encoded_bytes)?;
    let preview_bytes = encoded_bytes.len() as u64;

    let result = ImagePreviewResult {
        preview_path: preview_path.display().to_string(),
        mime_type: mime_type.to_string(),
        original_bytes,
        preview_bytes,
        width: out_w,
        height: out_h,
        is_scaled,
        cache_hit: false,
    };

    if let Ok(mut guard) = preview_cache().lock() {
        guard.insert(PreviewCacheEntry {
            key: cache_key,
            preview_path,
            mime_type: mime_type.to_string(),
            original_bytes,
            preview_bytes,
            width: out_w,
            height: out_h,
            is_scaled,
        });
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn preview_encode_generates_real_webp_and_hits_cache() {
        let dir = std::env::temp_dir().join(format!("jettkit-img-test-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("sample.png");
        let mut img = RgbaImage::new(320, 240);
        for (x, y, px) in img.enumerate_pixels_mut() {
            *px = Rgba([(x % 255) as u8, (y % 255) as u8, 128, 255]);
        }
        img.save(&src).unwrap();
        let src_bytes_before = fs::read(&src).unwrap();

        let opts = ImagePreviewOptions {
            target_format: "webp".to_string(),
            quality: 75,
            resize_enabled: false,
            width: None,
            height: None,
            lock_aspect_ratio: true,
            jpeg_background: None,
            max_preview_edge: None,
        };

        let first = generate_image_preview(&src, &opts).unwrap();
        assert!(!first.cache_hit);
        assert!(!first.is_scaled);
        assert_eq!(first.width, 320);
        assert_eq!(first.height, 240);
        assert!(first.preview_bytes > 0);
        assert!(PathBuf::from(&first.preview_path).exists());

        let second = generate_image_preview(&src, &opts).unwrap();
        assert!(second.cache_hit);
        assert_eq!(second.preview_path, first.preview_path);

        let scaled_opts = ImagePreviewOptions {
            max_preview_edge: Some(160),
            ..opts
        };
        let scaled = generate_image_preview(&src, &scaled_opts).unwrap();
        assert!(scaled.is_scaled);
        assert_eq!(scaled.width, 160);
        assert_eq!(scaled.height, 120);

        // Source file must remain untouched
        assert_eq!(fs::read(&src).unwrap(), src_bytes_before);
        let _ = fs::remove_dir_all(&dir);
    }
}
