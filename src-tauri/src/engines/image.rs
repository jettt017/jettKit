use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{ColorType, ImageFormat, ImageReader, Rgb, RgbImage};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::files::{
    cleanup_temp_file, resolve_non_colliding_path, temp_output_path, validate_output_dir,
};

const MAX_PIXELS: u64 = 64_000_000; // 64 MP safety limit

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
