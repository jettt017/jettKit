use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::engines::ffmpeg::{
    probe_media, run_ffmpeg_streaming, run_ffmpeg_with_hw_fallback, ActiveProcessRegistry,
    FfmpegError, FfmpegProgressUpdate, HardwareAccelMode, MediaProbeInfo, VideoCodecFamily,
};
use crate::files::{
    cleanup_temp_file, resolve_non_colliding_path, temp_output_path, validate_output_dir,
    FileError,
};

#[derive(Debug, Error)]
pub enum VideoEngineError {
    #[error("Output folder error: {0}")]
    OutputDir(#[from] FileError),
    #[error("FFmpeg error: {0}")]
    Ffmpeg(#[from] FfmpegError),
    #[error("Invalid video options: {0}")]
    InvalidOptions(String),
    #[error("Validation error: {0}")]
    Validation(String),
    #[error("Job cancelled")]
    Cancelled,
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoJobOptions {
    pub mode: String,
    #[serde(default)]
    pub target_mb: Option<f64>,
    #[serde(default = "default_codec")]
    pub codec: String,
    #[serde(default)]
    pub resolution: Option<String>,
    #[serde(default)]
    pub preset: Option<String>,
    #[serde(default = "default_audio_bitrate")]
    pub audio_bitrate_kbps: u32,
    #[serde(default)]
    pub trim_start_sec: Option<f64>,
    #[serde(default)]
    pub trim_end_sec: Option<f64>,
    #[serde(default)]
    pub merge_paths: Option<Vec<String>>,
    #[serde(default)]
    pub merge_strategy: Option<String>,
    pub output_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoMergeCompatibility {
    pub compatible: bool,
    pub recommended_strategy: String,
    pub reasons: Vec<String>,
    pub total_duration_sec: f64,
    pub total_size_bytes: u64,
    pub has_any_audio: bool,
    pub all_have_audio: bool,
    pub target_width: Option<u32>,
    pub target_height: Option<u32>,
    pub target_fps: Option<f64>,
}

fn default_codec() -> String {
    "h264_aac".to_string()
}

fn default_audio_bitrate() -> u32 {
    128
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetBitrateCalculation {
    pub video_bitrate_kbps: i64,
    pub effective_audio_kbps: u32,
    pub feasible: bool,
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoProcessOutput {
    pub output_path: PathBuf,
    pub output_name: String,
    pub output_bytes: u64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub duration_sec: Option<f64>,
    pub encoder_used: String,
    pub fallback_used: bool,
    pub target_bytes: Option<u64>,
    pub exceeded_target: bool,
}

/// Calculates the target video bitrate (kbps) to fit within `target_mb` for `duration_sec`.
/// Uses a 0.94 container/muxing overhead factor so actual output stays close to target size.
pub fn calculate_target_bitrate(
    target_mb: f64,
    duration_sec: f64,
    audio_bitrate_kbps: u32,
    has_audio: bool,
) -> TargetBitrateCalculation {
    let effective_audio_kbps = if has_audio { audio_bitrate_kbps } else { 0 };
    if !target_mb.is_finite() || target_mb <= 0.0 || !duration_sec.is_finite() || duration_sec <= 0.0
    {
        return TargetBitrateCalculation {
            video_bitrate_kbps: 0,
            effective_audio_kbps,
            feasible: false,
            warning: Some("Target MB and video duration must be greater than zero.".to_string()),
        };
    }

    // 1 MB = 8,000 kilobits (decimal MB matching UI display)
    let total_kbps = (target_mb * 8000.0 * 0.94) / duration_sec;
    let video_bitrate_kbps = (total_kbps - effective_audio_kbps as f64).round() as i64;

    if video_bitrate_kbps < 150 {
        return TargetBitrateCalculation {
            video_bitrate_kbps,
            effective_audio_kbps,
            feasible: false,
            warning: Some(
                "Target size is too small for this duration. Increase target MB or lower audio bitrate."
                    .to_string(),
            ),
        };
    }

    TargetBitrateCalculation {
        video_bitrate_kbps,
        effective_audio_kbps,
        feasible: true,
        warning: None,
    }
}

pub fn parse_codec_family(codec: &str) -> Result<VideoCodecFamily, VideoEngineError> {
    match codec.trim().to_ascii_lowercase().as_str() {
        "h264_aac" | "h264" | "mp4" => Ok(VideoCodecFamily::H264),
        "h265_aac" | "h265" | "hevc" => Ok(VideoCodecFamily::H265),
        "webm_vp9" | "vp9" | "webm" => Ok(VideoCodecFamily::Vp9),
        other => Err(VideoEngineError::InvalidOptions(format!(
            "Unsupported video codec preset: {}",
            other
        ))),
    }
}

pub fn output_extension_for(mode: &str, codec: &str) -> &'static str {
    if mode == "extract_audio" {
        if codec == "webm_vp9" || codec == "mp3" {
            return "mp3";
        }
        return "m4a";
    }
    if codec == "webm_vp9" {
        "webm"
    } else {
        "mp4"
    }
}

fn scale_filter_for(resolution: Option<&str>) -> Option<&'static str> {
    match resolution.unwrap_or("original").trim().to_ascii_lowercase().as_str() {
        "1080p" => Some("scale=-2:'min(1080,ih)'"),
        "720p" => Some("scale=-2:'min(720,ih)'"),
        "480p" => Some("scale=-2:'min(480,ih)'"),
        _ => None,
    }
}

fn cpu_preset_for(preset: Option<&str>) -> &'static str {
    match preset.unwrap_or("balanced").trim().to_ascii_lowercase().as_str() {
        "fast" => "veryfast",
        "high" => "slow",
        _ => "medium",
    }
}

fn build_video_ffmpeg_args(
    source_path: &Path,
    temp_path: &Path,
    options: &VideoJobOptions,
    probed: &MediaProbeInfo,
    encoder: &str,
    target_video_kbps: Option<u32>,
) -> Vec<String> {
    let mut args: Vec<String> = vec!["-y".to_string()];

    // Trim seeking before input for fast seek when trim mode is active
    if options.mode == "trim" {
        if let Some(start) = options.trim_start_sec {
            if start > 0.0 {
                args.push("-ss".to_string());
                args.push(format!("{:.3}", start));
            }
        }
    }

    args.push("-i".to_string());
    args.push(source_path.display().to_string());

    if options.mode == "trim" {
        if let (Some(start), Some(end)) = (options.trim_start_sec, options.trim_end_sec) {
            let dur = (end - start).max(0.1);
            args.push("-t".to_string());
            args.push(format!("{:.3}", dur));
        }
    }

    // Optional downscale filter preserving aspect ratio and even dimensions
    if let Some(vf) = scale_filter_for(options.resolution.as_deref()) {
        args.push("-vf".to_string());
        args.push(vf.to_string());
    }

    // Video encoder settings
    args.push("-c:v".to_string());
    args.push(encoder.to_string());

    let is_vp9 = encoder == "libvpx-vp9" || encoder == "vp9_qsv";
    let is_cpu_x26x = encoder == "libx264" || encoder == "libx265";
    let is_nvenc = encoder.ends_with("_nvenc");

    if let Some(v_kbps) = target_video_kbps {
        // Compress / target-size mode: constrained VBR around calculated bitrate
        let max_kbps = ((v_kbps as f64) * 1.15).round() as u32;
        let buf_kbps = v_kbps.saturating_mul(2);
        args.push("-b:v".to_string());
        args.push(format!("{}k", v_kbps));
        args.push("-maxrate".to_string());
        args.push(format!("{}k", max_kbps));
        args.push("-bufsize".to_string());
        args.push(format!("{}k", buf_kbps));
        if is_cpu_x26x {
            args.push("-preset".to_string());
            args.push(cpu_preset_for(options.preset.as_deref()).to_string());
        } else if is_nvenc {
            args.push("-preset".to_string());
            args.push("p4".to_string());
        } else if encoder == "libvpx-vp9" {
            args.push("-deadline".to_string());
            args.push("good".to_string());
            args.push("-cpu-used".to_string());
            args.push("2".to_string());
        }
    } else {
        // Convert / Trim mode: quality-targeted encoding
        if is_cpu_x26x {
            let crf = match options.preset.as_deref().unwrap_or("balanced") {
                "high" => {
                    if encoder == "libx265" {
                        "22"
                    } else {
                        "19"
                    }
                }
                "fast" => {
                    if encoder == "libx265" {
                        "28"
                    } else {
                        "25"
                    }
                }
                _ => {
                    if encoder == "libx265" {
                        "25"
                    } else {
                        "22"
                    }
                }
            };
            args.push("-crf".to_string());
            args.push(crf.to_string());
            args.push("-preset".to_string());
            args.push(cpu_preset_for(options.preset.as_deref()).to_string());
        } else if is_nvenc {
            args.push("-preset".to_string());
            args.push("p4".to_string());
            args.push("-cq".to_string());
            args.push("23".to_string());
        } else if encoder == "libvpx-vp9" {
            args.push("-crf".to_string());
            args.push("30".to_string());
            args.push("-b:v".to_string());
            args.push("0".to_string());
            args.push("-deadline".to_string());
            args.push("good".to_string());
            args.push("-cpu-used".to_string());
            args.push("2".to_string());
        }
    }

    if !is_vp9 {
        args.push("-pix_fmt".to_string());
        args.push("yuv420p".to_string());
    }

    // Audio stream handling
    if probed.has_audio {
        let a_kbps = options.audio_bitrate_kbps.clamp(64, 320);
        if is_vp9 {
            args.push("-c:a".to_string());
            args.push("libopus".to_string());
            args.push("-b:a".to_string());
            args.push(format!("{}k", a_kbps));
        } else {
            args.push("-c:a".to_string());
            args.push("aac".to_string());
            args.push("-b:a".to_string());
            args.push(format!("{}k", a_kbps));
        }
    } else {
        args.push("-an".to_string());
    }

    if !is_vp9 {
        args.push("-movflags".to_string());
        args.push("+faststart".to_string());
    }

    args.push(temp_path.display().to_string());
    args
}

/// Checks whether multiple video files can be merged using fast stream copy
/// or require re-encoding (mixed codec, resolution, FPS, or audio presence/codec).
pub fn check_video_merge_compatibility(
    paths: &[PathBuf],
) -> Result<(VideoMergeCompatibility, Vec<MediaProbeInfo>), VideoEngineError> {
    if paths.len() < 2 {
        return Err(VideoEngineError::InvalidOptions(
            "Video merge requires at least 2 video files.".to_string(),
        ));
    }

    let mut probes = Vec::with_capacity(paths.len());
    let mut total_duration_sec = 0.0_f64;
    let mut total_size_bytes = 0_u64;
    let mut has_any_audio = false;
    let mut all_have_audio = true;

    for path in paths {
        if !path.exists() {
            return Err(VideoEngineError::InvalidOptions(format!(
                "Video file not found: {}",
                path.display()
            )));
        }
        let info = probe_media(path)?;
        if !info.has_video {
            return Err(VideoEngineError::InvalidOptions(format!(
                "File does not contain a video stream: {}",
                path.display()
            )));
        }
        total_duration_sec += info.duration_sec.unwrap_or(0.0);
        total_size_bytes = total_size_bytes.saturating_add(info.size_bytes);
        if info.has_audio {
            has_any_audio = true;
        } else {
            all_have_audio = false;
        }
        probes.push(info);
    }

    let first = &probes[0];
    let mut reasons: Vec<String> = Vec::new();
    let mut video_codec_diff = false;
    let mut resolution_diff = false;
    let mut fps_diff = false;
    let mut audio_presence_diff = false;
    let mut audio_codec_diff = false;

    for info in &probes[1..] {
        if info.video_codec != first.video_codec {
            video_codec_diff = true;
        }
        if info.width != first.width || info.height != first.height {
            resolution_diff = true;
        }
        if let (Some(f1), Some(f2)) = (first.fps, info.fps) {
            if (f1 - f2).abs() > 0.5 {
                fps_diff = true;
            }
        }
        if info.has_audio != first.has_audio {
            audio_presence_diff = true;
        } else if info.has_audio && info.audio_codec != first.audio_codec {
            audio_codec_diff = true;
        }
    }

    if video_codec_diff {
        reasons.push("Video codecs differ across selected clips.".to_string());
    }
    if resolution_diff {
        reasons.push("Video resolutions differ across selected clips.".to_string());
    }
    if fps_diff {
        reasons.push("Frame rates (FPS) differ across selected clips.".to_string());
    }
    if audio_presence_diff {
        reasons.push("Some clips have audio while others are silent.".to_string());
    }
    if audio_codec_diff {
        reasons.push("Audio codecs differ across selected clips.".to_string());
    }

    let compatible = reasons.is_empty();
    let recommended_strategy = if compatible {
        "stream_copy".to_string()
    } else {
        "reencode".to_string()
    };

    Ok((
        VideoMergeCompatibility {
            compatible,
            recommended_strategy,
            reasons,
            total_duration_sec,
            total_size_bytes,
            has_any_audio,
            all_have_audio,
            target_width: first.width,
            target_height: first.height,
            target_fps: first.fps,
        },
        probes,
    ))
}

fn escape_concat_path(path: &Path) -> String {
    path.display()
        .to_string()
        .replace('\\', "/")
        .replace('\'', "'\\''")
}

fn resolve_merge_dimensions(
    resolution: Option<&str>,
    compat: &VideoMergeCompatibility,
) -> (u32, u32) {
    match resolution.unwrap_or("original").trim().to_ascii_lowercase().as_str() {
        "1080p" => (1920, 1080),
        "720p" => (1280, 720),
        "480p" => (854, 480),
        _ => {
            let w = compat.target_width.unwrap_or(1280).max(2);
            let h = compat.target_height.unwrap_or(720).max(2);
            // Ensure even dimensions for yuv420p
            (w - (w % 2), h - (h % 2))
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn build_video_merge_reencode_args(
    merge_paths: &[PathBuf],
    probes: &[MediaProbeInfo],
    compat: &VideoMergeCompatibility,
    temp_path: &Path,
    options: &VideoJobOptions,
    encoder: &str,
) -> Vec<String> {
    let mut args: Vec<String> = vec!["-y".to_string()];
    for p in merge_paths {
        args.push("-i".to_string());
        args.push(p.display().to_string());
    }

    let (target_w, target_h) = resolve_merge_dimensions(options.resolution.as_deref(), compat);
    let target_fps = compat.target_fps.unwrap_or(30.0).clamp(15.0, 60.0);

    let mut filter_parts: Vec<String> = Vec::new();
    let mut concat_inputs = String::new();

    for (idx, probe) in probes.iter().enumerate() {
        filter_parts.push(format!(
            "[{idx}:v]scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1,fps={fps:.3},format=yuv420p[v{idx}]",
            idx = idx,
            w = target_w,
            h = target_h,
            fps = target_fps
        ));

        if compat.has_any_audio {
            if probe.has_audio {
                filter_parts.push(format!(
                    "[{idx}:a]aresample=async=1:first_pts=0,aformat=sample_rates=48000:channel_layouts=stereo[a{idx}]",
                    idx = idx
                ));
            } else {
                let dur = probe.duration_sec.unwrap_or(1.0).max(0.1);
                filter_parts.push(format!(
                    "anullsrc=channel_layout=stereo:sample_rate=48000,atrim=duration={dur:.3},asetpts=PTS-STARTPTS[a{idx}]",
                    dur = dur,
                    idx = idx
                ));
            }
            concat_inputs.push_str(&format!("[v{idx}][a{idx}]", idx = idx));
        } else {
            concat_inputs.push_str(&format!("[v{idx}]", idx = idx));
        }
    }

    if compat.has_any_audio {
        filter_parts.push(format!(
            "{}concat=n={}:v=1:a=1[outv][outa]",
            concat_inputs,
            merge_paths.len()
        ));
    } else {
        filter_parts.push(format!(
            "{}concat=n={}:v=1:a=0[outv]",
            concat_inputs,
            merge_paths.len()
        ));
    }

    args.push("-filter_complex".to_string());
    args.push(filter_parts.join(";"));
    args.push("-map".to_string());
    args.push("[outv]".to_string());
    if compat.has_any_audio {
        args.push("-map".to_string());
        args.push("[outa]".to_string());
    }

    args.push("-c:v".to_string());
    args.push(encoder.to_string());

    let is_vp9 = encoder == "libvpx-vp9" || encoder == "vp9_qsv";
    let is_cpu_x26x = encoder == "libx264" || encoder == "libx265";
    let is_nvenc = encoder.ends_with("_nvenc");

    if is_cpu_x26x {
        let crf = match options.preset.as_deref().unwrap_or("balanced") {
            "high" => if encoder == "libx265" { "22" } else { "19" },
            "fast" => if encoder == "libx265" { "28" } else { "25" },
            _ => if encoder == "libx265" { "25" } else { "22" },
        };
        args.push("-crf".to_string());
        args.push(crf.to_string());
        args.push("-preset".to_string());
        args.push(cpu_preset_for(options.preset.as_deref()).to_string());
    } else if is_nvenc {
        args.push("-preset".to_string());
        args.push("p4".to_string());
        args.push("-cq".to_string());
        args.push("23".to_string());
    } else if encoder == "libvpx-vp9" {
        args.push("-crf".to_string());
        args.push("30".to_string());
        args.push("-b:v".to_string());
        args.push("0".to_string());
        args.push("-deadline".to_string());
        args.push("good".to_string());
        args.push("-cpu-used".to_string());
        args.push("2".to_string());
    }

    if !is_vp9 {
        args.push("-pix_fmt".to_string());
        args.push("yuv420p".to_string());
    }

    if compat.has_any_audio {
        let a_kbps = options.audio_bitrate_kbps.clamp(64, 320);
        args.push("-c:a".to_string());
        args.push(if is_vp9 { "libopus" } else { "aac" }.to_string());
        args.push("-b:a".to_string());
        args.push(format!("{}k", a_kbps));
    } else {
        args.push("-an".to_string());
    }

    if !is_vp9 {
        args.push("-movflags".to_string());
        args.push("+faststart".to_string());
    }

    args.push(temp_path.display().to_string());
    args
}

#[allow(clippy::too_many_arguments)]
fn process_video_merge<F>(
    job_id: &str,
    source_path: &Path,
    options: &VideoJobOptions,
    hw_mode: HardwareAccelMode,
    cancel_flag: &AtomicBool,
    registry: Option<&ActiveProcessRegistry>,
    mut on_progress: F,
) -> Result<VideoProcessOutput, VideoEngineError>
where
    F: FnMut(&str, Option<u8>, Option<u32>),
{
    let output_dir = PathBuf::from(&options.output_dir);
    validate_output_dir(&output_dir)?;

    let merge_paths: Vec<PathBuf> = options
        .merge_paths
        .as_ref()
        .map(|list| list.iter().map(PathBuf::from).collect())
        .unwrap_or_else(|| vec![source_path.to_path_buf()]);

    on_progress("Checking clip compatibility", Some(2), None);
    let (compat, probes) = check_video_merge_compatibility(&merge_paths)?;

    let requested_strategy = options
        .merge_strategy
        .as_deref()
        .unwrap_or("auto")
        .trim()
        .to_ascii_lowercase();

    let use_stream_copy = match requested_strategy.as_str() {
        "stream_copy" => {
            if !compat.compatible {
                return Err(VideoEngineError::InvalidOptions(format!(
                    "Stream copy merge is not possible: {}",
                    compat.reasons.join(" ")
                )));
            }
            true
        }
        "reencode" => false,
        _ => compat.compatible,
    };

    let ext = if use_stream_copy {
        merge_paths[0]
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .filter(|e| matches!(e.as_str(), "mp4" | "mkv" | "mov" | "webm"))
            .unwrap_or_else(|| "mp4".to_string())
    } else {
        output_extension_for("merge", &options.codec).to_string()
    };

    let source_stem = merge_paths[0]
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("video");
    let final_stem = format!("{} (merged)", source_stem);
    let temp_path = temp_output_path(&output_dir, job_id, &ext);
    let expected_duration_sec = if compat.total_duration_sec > 0.0 {
        Some(compat.total_duration_sec)
    } else {
        None
    };

    let stage_label = if use_stream_copy {
        "Merging videos (stream copy)"
    } else {
        "Merging videos (re-encoding)"
    };
    on_progress(stage_label, Some(5), None);

    let (encoder_used, fallback_used) = if use_stream_copy {
        let concat_list_path =
            output_dir.join(format!(".jettkit-tmp-concat-{}.txt", job_id));
        let list_content = merge_paths
            .iter()
            .map(|p| format!("file '{}'", escape_concat_path(p)))
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(&concat_list_path, list_content)?;

        let mut args = vec![
            "-y".to_string(),
            "-f".to_string(),
            "concat".to_string(),
            "-safe".to_string(),
            "0".to_string(),
            "-i".to_string(),
            concat_list_path.display().to_string(),
            "-c".to_string(),
            "copy".to_string(),
        ];
        if ext != "webm" {
            args.push("-movflags".to_string());
            args.push("+faststart".to_string());
        }
        args.push(temp_path.display().to_string());

        let run_res = run_ffmpeg_streaming(
            job_id,
            &args,
            Some(&temp_path),
            expected_duration_sec,
            cancel_flag,
            registry,
            |upd: FfmpegProgressUpdate| {
                on_progress(stage_label, upd.progress_pct, upd.eta_sec);
            },
        );
        cleanup_temp_file(&concat_list_path);

        run_res.map_err(|e| match e {
            FfmpegError::Cancelled => VideoEngineError::Cancelled,
            other => VideoEngineError::Ffmpeg(other),
        })?;

        ("stream_copy".to_string(), false)
    } else {
        let family = parse_codec_family(&options.codec)?;
        let run_res = run_ffmpeg_with_hw_fallback(
            job_id,
            family,
            hw_mode,
            &temp_path,
            expected_duration_sec,
            cancel_flag,
            registry,
            |encoder| {
                build_video_merge_reencode_args(
                    &merge_paths,
                    &probes,
                    &compat,
                    &temp_path,
                    options,
                    encoder,
                )
            },
            |upd: FfmpegProgressUpdate| {
                on_progress(stage_label, upd.progress_pct, upd.eta_sec);
            },
        )
        .map_err(|e| match e {
            FfmpegError::Cancelled => VideoEngineError::Cancelled,
            other => VideoEngineError::Ffmpeg(other),
        })?;

        (run_res.encoder_used, run_res.fallback_used)
    };

    if cancel_flag.load(Ordering::SeqCst) {
        cleanup_temp_file(&temp_path);
        return Err(VideoEngineError::Cancelled);
    }

    on_progress("Validating output", Some(96), Some(0));
    let meta = fs::metadata(&temp_path).map_err(|e| {
        cleanup_temp_file(&temp_path);
        VideoEngineError::Validation(format!("Output file missing: {}", e))
    })?;
    if meta.len() == 0 {
        cleanup_temp_file(&temp_path);
        return Err(VideoEngineError::Validation(
            "Merged output file is empty (0 bytes).".to_string(),
        ));
    }

    let validated = probe_media(&temp_path).map_err(|e| {
        cleanup_temp_file(&temp_path);
        VideoEngineError::Validation(format!("FFprobe validation failed: {}", e))
    })?;

    if !validated.has_video {
        cleanup_temp_file(&temp_path);
        return Err(VideoEngineError::Validation(
            "Merged output contains no video stream.".to_string(),
        ));
    }
    if compat.has_any_audio && !validated.has_audio {
        cleanup_temp_file(&temp_path);
        return Err(VideoEngineError::Validation(
            "Merged output is missing expected audio stream.".to_string(),
        ));
    }

    let final_path = resolve_non_colliding_path(&output_dir, &final_stem, &ext);
    if let Err(e) = fs::rename(&temp_path, &final_path) {
        cleanup_temp_file(&temp_path);
        return Err(VideoEngineError::Io(e));
    }

    let output_name = final_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("merged.mp4")
        .to_string();

    on_progress("Completed", Some(100), Some(0));

    Ok(VideoProcessOutput {
        output_path: final_path,
        output_name,
        output_bytes: meta.len(),
        width: validated.width,
        height: validated.height,
        duration_sec: validated.duration_sec,
        encoder_used,
        fallback_used,
        target_bytes: None,
        exceeded_target: false,
    })
}

/// Processes a video job (compress, convert, trim, merge, or extract_audio) locally using FFmpeg.
/// Never loads the entire video into RAM, supports real-time progress + ETA, automatic HW accel
/// with codec-preserving CPU fallback, FFprobe validation, atomic rename, and clean cancellation.
#[allow(clippy::too_many_arguments)]
pub fn process_video<F>(
    job_id: &str,
    source_path: &Path,
    options: &VideoJobOptions,
    hw_mode: HardwareAccelMode,
    cancel_flag: &AtomicBool,
    registry: Option<&ActiveProcessRegistry>,
    mut on_progress: F,
) -> Result<VideoProcessOutput, VideoEngineError>
where
    F: FnMut(&str, Option<u8>, Option<u32>),
{
    if cancel_flag.load(Ordering::SeqCst) {
        return Err(VideoEngineError::Cancelled);
    }

    let mode = options.mode.trim().to_ascii_lowercase();
    if mode == "merge" {
        return process_video_merge(
            job_id,
            source_path,
            options,
            hw_mode,
            cancel_flag,
            registry,
            on_progress,
        );
    }

    let output_dir = PathBuf::from(&options.output_dir);
    validate_output_dir(&output_dir)?;

    on_progress("Probing media", Some(2), None);
    let probed = probe_media(source_path)?;

    if !probed.has_video && options.mode != "extract_audio" {
        return Err(VideoEngineError::InvalidOptions(
            "Input file does not contain a video stream.".to_string(),
        ));
    }

    let expected_duration_sec = match mode.as_str() {
        "trim" => {
            let dur = probed.duration_sec.ok_or_else(|| {
                VideoEngineError::InvalidOptions(
                    "Cannot trim video with unknown duration.".to_string(),
                )
            })?;
            let start = options.trim_start_sec.unwrap_or(0.0);
            let end = options.trim_end_sec.unwrap_or(dur);
            if !start.is_finite()
                || !end.is_finite()
                || start < 0.0
                || start >= end
                || end > dur + 0.5
            {
                return Err(VideoEngineError::InvalidOptions(format!(
                    "Invalid trim range {:.2}s..{:.2}s for video duration {:.2}s.",
                    start, end, dur
                )));
            }
            Some((end - start).max(0.1))
        }
        _ => probed.duration_sec,
    };

    let (target_video_kbps, target_bytes) = if mode == "compress" {
        let target_mb = options.target_mb.ok_or_else(|| {
            VideoEngineError::InvalidOptions("Target MB is required for compress mode.".to_string())
        })?;
        let dur = probed.duration_sec.ok_or_else(|| {
            VideoEngineError::InvalidOptions(
                "Cannot calculate target bitrate without video duration.".to_string(),
            )
        })?;
        let calc = calculate_target_bitrate(
            target_mb,
            dur,
            options.audio_bitrate_kbps,
            probed.has_audio,
        );
        if !calc.feasible {
            return Err(VideoEngineError::InvalidOptions(
                calc.warning
                    .unwrap_or_else(|| "Target size is not feasible.".to_string()),
            ));
        }
        let target_b = (target_mb * 1_000_000.0).round() as u64;
        (Some(calc.video_bitrate_kbps as u32), Some(target_b))
    } else {
        (None, None)
    };

    if mode == "extract_audio" && !probed.has_audio {
        return Err(VideoEngineError::InvalidOptions(
            "Input video does not have an audio stream to extract.".to_string(),
        ));
    }

    let ext = output_extension_for(&mode, &options.codec);
    let source_stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("video");
    let suffix = match mode.as_str() {
        "compress" => " (compressed)",
        "trim" => " (trimmed)",
        "extract_audio" => " (audio)",
        _ => "",
    };
    let final_stem = format!("{}{}", source_stem, suffix);
    let temp_path = temp_output_path(&output_dir, job_id, ext);

    let stage_label = match mode.as_str() {
        "compress" => "Compressing video",
        "convert" => "Converting video",
        "trim" => "Trimming video",
        "extract_audio" => "Extracting audio",
        other => {
            return Err(VideoEngineError::InvalidOptions(format!(
                "Unsupported video mode: {}",
                other
            )));
        }
    };

    on_progress(stage_label, Some(5), None);

    let (encoder_used, fallback_used) = if mode == "extract_audio" {
        let a_kbps = options.audio_bitrate_kbps.clamp(64, 320);
        let mut args = vec![
            "-y".to_string(),
            "-i".to_string(),
            source_path.display().to_string(),
            "-vn".to_string(),
        ];
        if ext == "mp3" {
            args.extend([
                "-c:a".to_string(),
                "libmp3lame".to_string(),
                "-b:a".to_string(),
                format!("{}k", a_kbps),
            ]);
        } else {
            args.extend([
                "-c:a".to_string(),
                "aac".to_string(),
                "-b:a".to_string(),
                format!("{}k", a_kbps),
                "-movflags".to_string(),
                "+faststart".to_string(),
            ]);
        }
        args.push(temp_path.display().to_string());

        run_ffmpeg_streaming(
            job_id,
            &args,
            Some(&temp_path),
            expected_duration_sec,
            cancel_flag,
            registry,
            |upd: FfmpegProgressUpdate| {
                on_progress(stage_label, upd.progress_pct, upd.eta_sec);
            },
        )
        .map_err(|e| match e {
            FfmpegError::Cancelled => VideoEngineError::Cancelled,
            other => VideoEngineError::Ffmpeg(other),
        })?;

        (if ext == "mp3" { "libmp3lame" } else { "aac" }.to_string(), false)
    } else {
        let family = parse_codec_family(&options.codec)?;
        let run_res = run_ffmpeg_with_hw_fallback(
            job_id,
            family,
            hw_mode,
            &temp_path,
            expected_duration_sec,
            cancel_flag,
            registry,
            |encoder| {
                build_video_ffmpeg_args(
                    source_path,
                    &temp_path,
                    options,
                    &probed,
                    encoder,
                    target_video_kbps,
                )
            },
            |upd: FfmpegProgressUpdate| {
                on_progress(stage_label, upd.progress_pct, upd.eta_sec);
            },
        )
        .map_err(|e| match e {
            FfmpegError::Cancelled => VideoEngineError::Cancelled,
            other => VideoEngineError::Ffmpeg(other),
        })?;

        (run_res.encoder_used, run_res.fallback_used)
    };

    if cancel_flag.load(Ordering::SeqCst) {
        cleanup_temp_file(&temp_path);
        return Err(VideoEngineError::Cancelled);
    }

    // Validate output before atomic rename
    on_progress("Validating output", Some(96), Some(0));
    let meta = fs::metadata(&temp_path).map_err(|e| {
        cleanup_temp_file(&temp_path);
        VideoEngineError::Validation(format!("Output file missing: {}", e))
    })?;
    if meta.len() == 0 {
        cleanup_temp_file(&temp_path);
        return Err(VideoEngineError::Validation(
            "Output file is empty (0 bytes).".to_string(),
        ));
    }

    let validated = probe_media(&temp_path).map_err(|e| {
        cleanup_temp_file(&temp_path);
        VideoEngineError::Validation(format!("FFprobe validation failed: {}", e))
    })?;

    if mode == "extract_audio" {
        if !validated.has_audio {
            cleanup_temp_file(&temp_path);
            return Err(VideoEngineError::Validation(
                "Extracted output contains no audio stream.".to_string(),
            ));
        }
    } else if !validated.has_video {
        cleanup_temp_file(&temp_path);
        return Err(VideoEngineError::Validation(
            "Encoded output contains no video stream.".to_string(),
        ));
    }

    let final_path = resolve_non_colliding_path(&output_dir, &final_stem, ext);
    if let Err(e) = fs::rename(&temp_path, &final_path) {
        cleanup_temp_file(&temp_path);
        return Err(VideoEngineError::Io(e));
    }

    let output_name = final_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("output.mp4")
        .to_string();

    let output_bytes = meta.len();
    let exceeded_target = target_bytes
        .map(|tb| output_bytes > (tb as f64 * 1.05) as u64)
        .unwrap_or(false);

    on_progress("Completed", Some(100), Some(0));

    Ok(VideoProcessOutput {
        output_path: final_path,
        output_name,
        output_bytes,
        width: validated.width,
        height: validated.height,
        duration_sec: validated.duration_sec,
        encoder_used,
        fallback_used,
        target_bytes,
        exceeded_target,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_bitrate_calculation_handles_audio_and_silent_videos() {
        let with_audio = calculate_target_bitrate(50.0, 120.0, 128, true);
        assert!(with_audio.feasible);
        assert_eq!(with_audio.effective_audio_kbps, 128);
        assert!(with_audio.video_bitrate_kbps > 2500);

        let silent = calculate_target_bitrate(50.0, 120.0, 128, false);
        assert!(silent.feasible);
        assert_eq!(silent.effective_audio_kbps, 0);
        assert_eq!(
            silent.video_bitrate_kbps - with_audio.video_bitrate_kbps,
            128
        );

        let too_small = calculate_target_bitrate(1.0, 600.0, 192, true);
        assert!(!too_small.feasible);
        assert!(too_small.warning.is_some());
    }

    #[test]
    fn output_extension_maps_modes_and_codecs() {
        assert_eq!(output_extension_for("compress", "h264_aac"), "mp4");
        assert_eq!(output_extension_for("convert", "h265_aac"), "mp4");
        assert_eq!(output_extension_for("convert", "webm_vp9"), "webm");
        assert_eq!(output_extension_for("extract_audio", "h264_aac"), "m4a");
        assert_eq!(output_extension_for("extract_audio", "webm_vp9"), "mp3");
    }
}
