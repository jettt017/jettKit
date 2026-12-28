use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::engines::ffmpeg::{
    probe_media, run_ffmpeg_streaming, ActiveProcessRegistry, FfmpegError, FfmpegProgressUpdate,
};
use crate::files::{
    cleanup_temp_file, resolve_non_colliding_path, temp_output_path, validate_output_dir,
    FileError,
};

#[derive(Debug, Error)]
pub enum AudioEngineError {
    #[error("Output folder error: {0}")]
    OutputDir(#[from] FileError),
    #[error("FFmpeg error: {0}")]
    Ffmpeg(#[from] FfmpegError),
    #[error("Invalid audio options: {0}")]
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
pub struct AudioJobOptions {
    pub mode: String,
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default)]
    pub bitrate_kbps: Option<u32>,
    #[serde(default)]
    pub sample_rate_hz: Option<u32>,
    #[serde(default)]
    pub channels: Option<u8>,
    #[serde(default)]
    pub start_sec: Option<f64>,
    #[serde(default)]
    pub end_sec: Option<f64>,
    #[serde(default)]
    pub merge_paths: Option<Vec<String>>,
    #[serde(default)]
    pub normalize: Option<bool>,
    pub output_dir: String,
}

fn default_format() -> String {
    "mp3".to_string()
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioProcessOutput {
    pub output_path: PathBuf,
    pub output_name: String,
    pub output_bytes: u64,
    pub duration_sec: Option<f64>,
    pub format: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioFormat {
    Mp3,
    Wav,
    Flac,
    M4a,
    Ogg,
}

impl AudioFormat {
    pub fn parse(raw: &str) -> Result<Self, AudioEngineError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "mp3" => Ok(Self::Mp3),
            "wav" => Ok(Self::Wav),
            "flac" => Ok(Self::Flac),
            "aac" | "m4a" => Ok(Self::M4a),
            "ogg" | "vorbis" => Ok(Self::Ogg),
            other => Err(AudioEngineError::InvalidOptions(format!(
                "Unsupported audio format: {}. Supported: MP3, WAV, FLAC, M4A, OGG.",
                other
            ))),
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Mp3 => "mp3",
            Self::Wav => "wav",
            Self::Flac => "flac",
            Self::M4a => "m4a",
            Self::Ogg => "ogg",
        }
    }

    pub fn codec_args(self, bitrate_kbps: u32) -> Vec<String> {
        match self {
            Self::Mp3 => vec![
                "-c:a".to_string(),
                "libmp3lame".to_string(),
                "-b:a".to_string(),
                format!("{}k", bitrate_kbps),
            ],
            Self::Wav => vec!["-c:a".to_string(), "pcm_s16le".to_string()],
            Self::Flac => vec![
                "-c:a".to_string(),
                "flac".to_string(),
                "-compression_level".to_string(),
                "8".to_string(),
            ],
            Self::M4a => vec![
                "-c:a".to_string(),
                "aac".to_string(),
                "-b:a".to_string(),
                format!("{}k", bitrate_kbps),
                "-movflags".to_string(),
                "+faststart".to_string(),
            ],
            Self::Ogg => vec![
                "-c:a".to_string(),
                "libvorbis".to_string(),
                "-b:a".to_string(),
                format!("{}k", bitrate_kbps),
            ],
        }
    }
}

pub fn validate_trim_range(
    start_sec: f64,
    end_sec: f64,
    duration_sec: Option<f64>,
) -> Result<(f64, f64), AudioEngineError> {
    if !start_sec.is_finite() || !end_sec.is_finite() {
        return Err(AudioEngineError::InvalidOptions(
            "Trim start and end times must be finite numbers.".to_string(),
        ));
    }
    if start_sec < 0.0 || end_sec <= start_sec {
        return Err(AudioEngineError::InvalidOptions(
            "Trim range must satisfy 0 <= start < end.".to_string(),
        ));
    }
    if end_sec - start_sec < 0.05 {
        return Err(AudioEngineError::InvalidOptions(
            "Trim selection must be at least 0.05 seconds long.".to_string(),
        ));
    }
    if let Some(dur) = duration_sec {
        if dur > 0.0 && end_sec > dur + 0.05 {
            return Err(AudioEngineError::InvalidOptions(format!(
                "Trim end ({:.2}s) exceeds audio duration ({:.2}s).",
                end_sec, dur
            )));
        }
    }
    Ok((start_sec, end_sec))
}

fn default_bitrate_for(mode: &str, format: AudioFormat) -> u32 {
    if mode == "compress" {
        match format {
            AudioFormat::Mp3 => 128,
            AudioFormat::M4a => 128,
            AudioFormat::Ogg => 128,
            AudioFormat::Wav | AudioFormat::Flac => 192,
        }
    } else {
        match format {
            AudioFormat::Mp3 => 320,
            AudioFormat::M4a => 256,
            AudioFormat::Ogg => 192,
            AudioFormat::Wav | AudioFormat::Flac => 320,
        }
    }
}

pub fn process_audio<F>(
    job_id: &str,
    source_path: &Path,
    options: &AudioJobOptions,
    cancel_flag: &AtomicBool,
    registry: Option<&ActiveProcessRegistry>,
    mut on_progress: F,
) -> Result<AudioProcessOutput, AudioEngineError>
where
    F: FnMut(&str, Option<u8>, Option<u32>),
{
    if cancel_flag.load(Ordering::SeqCst) {
        return Err(AudioEngineError::Cancelled);
    }

    let output_dir = PathBuf::from(&options.output_dir);
    validate_output_dir(&output_dir)?;

    let mode = options.mode.trim().to_ascii_lowercase();
    if !matches!(mode.as_str(), "convert" | "compress" | "trim" | "merge") {
        return Err(AudioEngineError::InvalidOptions(format!(
            "Unsupported audio mode: {}",
            options.mode
        )));
    }

    let format = AudioFormat::parse(&options.format)?;
    let bitrate_kbps = options
        .bitrate_kbps
        .unwrap_or_else(|| default_bitrate_for(&mode, format))
        .clamp(32, 512);

    on_progress("Inspecting audio...", Some(5), None);
    let probed = probe_media(source_path)?;
    if !probed.has_audio {
        return Err(AudioEngineError::Validation(
            "Input file does not contain an audio stream.".to_string(),
        ));
    }

    let mut expected_duration_sec = probed.duration_sec;
    let mut args: Vec<String> = vec!["-y".to_string()];

    if mode == "merge" {
        let mut inputs: Vec<PathBuf> = vec![source_path.to_path_buf()];
        if let Some(extra) = &options.merge_paths {
            for p in extra {
                let pb = PathBuf::from(p);
                if pb != source_path {
                    inputs.push(pb);
                }
            }
        }
        if inputs.len() < 2 {
            return Err(AudioEngineError::InvalidOptions(
                "Merge requires at least 2 audio files.".to_string(),
            ));
        }

        let mut total_dur = 0.0;
        let mut all_have_dur = true;
        for path in &inputs {
            if !path.exists() {
                return Err(AudioEngineError::InvalidOptions(format!(
                    "Merge input file not found: {}",
                    path.display()
                )));
            }
            let info = probe_media(path)?;
            if !info.has_audio {
                return Err(AudioEngineError::Validation(format!(
                    "Merge input has no audio stream: {}",
                    path.display()
                )));
            }
            if let Some(d) = info.duration_sec {
                total_dur += d;
            } else {
                all_have_dur = false;
            }
            args.push("-i".to_string());
            args.push(path.to_string_lossy().to_string());
        }

        if all_have_dur && total_dur > 0.0 {
            expected_duration_sec = Some(total_dur);
        }

        let mut filter = String::new();
        for i in 0..inputs.len() {
            filter.push_str(&format!("[{}:a]", i));
        }
        filter.push_str(&format!("concat=n={}:v=0:a=1", inputs.len()));
        if options.normalize.unwrap_or(false) {
            filter.push_str(",loudnorm");
        }
        filter.push_str("[aout]");

        args.push("-filter_complex".to_string());
        args.push(filter);
        args.push("-map".to_string());
        args.push("[aout]".to_string());
    } else {
        if mode == "trim" {
            let start = options.start_sec.unwrap_or(0.0);
            let end = options
                .end_sec
                .or(probed.duration_sec)
                .ok_or_else(|| {
                    AudioEngineError::InvalidOptions(
                        "End time is required when audio duration is unknown.".to_string(),
                    )
                })?;
            let (valid_start, valid_end) = validate_trim_range(start, end, probed.duration_sec)?;
            let clip_duration = (valid_end - valid_start).max(0.05);
            expected_duration_sec = Some(clip_duration);

            if valid_start > 0.0 {
                args.push("-ss".to_string());
                args.push(format!("{:.3}", valid_start));
            }
            args.push("-i".to_string());
            args.push(source_path.to_string_lossy().to_string());
            args.push("-t".to_string());
            args.push(format!("{:.3}", clip_duration));
            args.push("-vn".to_string());
        } else {
            args.push("-i".to_string());
            args.push(source_path.to_string_lossy().to_string());
            args.push("-vn".to_string());
        }

        if options.normalize.unwrap_or(false) {
            args.push("-af".to_string());
            args.push("loudnorm".to_string());
        }
    }

    if let Some(sr) = options.sample_rate_hz {
        if (8_000..=192_000).contains(&sr) {
            args.push("-ar".to_string());
            args.push(sr.to_string());
        }
    }

    if let Some(ch) = options.channels {
        if ch == 1 || ch == 2 {
            args.push("-ac".to_string());
            args.push(ch.to_string());
        }
    }

    args.extend(format.codec_args(bitrate_kbps));

    let ext = format.extension();
    let stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("audio");
    let suffix = match mode.as_str() {
        "trim" => format!("{}-trimmed", stem),
        "compress" => format!("{}-compressed", stem),
        "merge" => format!("{}-merged", stem),
        _ => stem.to_string(),
    };

    let final_path = resolve_non_colliding_path(&output_dir, &suffix, ext);
    let temp_path = temp_output_path(&output_dir, job_id, ext);
    args.push(temp_path.to_string_lossy().to_string());

    if cancel_flag.load(Ordering::SeqCst) {
        cleanup_temp_file(&temp_path);
        return Err(AudioEngineError::Cancelled);
    }

    let stage_label = match mode.as_str() {
        "trim" => "Trimming audio...",
        "compress" => "Compressing audio...",
        "merge" => "Merging audio...",
        _ => "Converting audio...",
    };

    on_progress(stage_label, Some(10), None);
    let run_res = run_ffmpeg_streaming(
        job_id,
        &args,
        Some(&temp_path),
        expected_duration_sec,
        cancel_flag,
        registry,
        |update: FfmpegProgressUpdate| {
            let scaled = update
                .progress_pct
                .map(|p| 10 + ((p as u16 * 82) / 100) as u8);
            on_progress(stage_label, scaled, update.eta_sec);
        },
    );

    if let Err(err) = run_res {
        cleanup_temp_file(&temp_path);
        return match err {
            FfmpegError::Cancelled => Err(AudioEngineError::Cancelled),
            other => Err(AudioEngineError::Ffmpeg(other)),
        };
    }

    if cancel_flag.load(Ordering::SeqCst) {
        cleanup_temp_file(&temp_path);
        return Err(AudioEngineError::Cancelled);
    }

    on_progress("Validating output...", Some(95), Some(0));
    let out_meta = fs::metadata(&temp_path).map_err(|e| {
        cleanup_temp_file(&temp_path);
        AudioEngineError::Io(e)
    })?;
    if out_meta.len() == 0 {
        cleanup_temp_file(&temp_path);
        return Err(AudioEngineError::Validation(
            "Encoded audio file is empty (0 bytes).".to_string(),
        ));
    }

    let out_probe = probe_media(&temp_path).map_err(|e| {
        cleanup_temp_file(&temp_path);
        AudioEngineError::Validation(format!("Output validation via FFprobe failed: {}", e))
    })?;
    if !out_probe.has_audio {
        cleanup_temp_file(&temp_path);
        return Err(AudioEngineError::Validation(
            "Output file contains no valid audio stream.".to_string(),
        ));
    }
    if out_probe.duration_sec.unwrap_or(0.0) <= 0.0 {
        cleanup_temp_file(&temp_path);
        return Err(AudioEngineError::Validation(
            "Output audio duration is invalid (0s).".to_string(),
        ));
    }

    fs::rename(&temp_path, &final_path).map_err(|e| {
        cleanup_temp_file(&temp_path);
        AudioEngineError::Io(e)
    })?;

    let output_name = final_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("output.mp3")
        .to_string();

    on_progress("Completed", Some(100), Some(0));

    Ok(AudioProcessOutput {
        output_path: final_path,
        output_name,
        output_bytes: out_meta.len(),
        duration_sec: out_probe.duration_sec,
        format: ext.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engines::ffmpeg::{get_ffmpeg_binaries, run_ffmpeg_streaming};
    use std::sync::atomic::AtomicBool;

    fn generate_test_wav(path: &Path, duration_sec: u32, freq_hz: u32) {
        let cancel = AtomicBool::new(false);
        let args = vec![
            "-y".to_string(),
            "-f".to_string(),
            "lavfi".to_string(),
            "-i".to_string(),
            format!("sine=frequency={}:duration={}", freq_hz, duration_sec),
            "-ar".to_string(),
            "44100".to_string(),
            "-ac".to_string(),
            "2".to_string(),
            "-c:a".to_string(),
            "pcm_s16le".to_string(),
            path.to_string_lossy().to_string(),
        ];
        run_ffmpeg_streaming(
            "gen-test-wav",
            &args,
            None,
            Some(duration_sec as f64),
            &cancel,
            None,
            |_| {},
        )
        .expect("failed to generate test wav");
    }

    #[test]
    fn validate_trim_rejects_out_of_bounds() {
        assert!(validate_trim_range(-1.0, 2.0, Some(5.0)).is_err());
        assert!(validate_trim_range(3.0, 3.0, Some(5.0)).is_err());
        assert!(validate_trim_range(4.0, 2.0, Some(5.0)).is_err());
        assert!(validate_trim_range(1.0, 6.0, Some(5.0)).is_err());
        assert!(validate_trim_range(1.0, 1.01, Some(5.0)).is_err());
        assert!(validate_trim_range(0.5, 4.5, Some(5.0)).is_ok());
        assert!(validate_trim_range(2.25, 7.75, Some(20.0)).is_ok());
    }

    #[test]
    fn audio_convert_wav_to_mp3_flac_m4a_ogg() {
        if get_ffmpeg_binaries().is_none() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("jettkit-aud-conv-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("sample.wav");
        generate_test_wav(&src, 2, 440);
        let src_size = fs::metadata(&src).unwrap().len();

        for fmt in ["mp3", "flac", "m4a", "ogg"] {
            let cancel = AtomicBool::new(false);
            let opts = AudioJobOptions {
                mode: "convert".to_string(),
                format: fmt.to_string(),
                bitrate_kbps: Some(192),
                sample_rate_hz: Some(48_000),
                channels: Some(2),
                start_sec: None,
                end_sec: None,
                merge_paths: None,
                normalize: Some(false),
                output_dir: dir.display().to_string(),
            };
            let out = process_audio(
                &format!("job-conv-{}", fmt),
                &src,
                &opts,
                &cancel,
                None,
                |_, _, _| {},
            )
            .unwrap_or_else(|e| panic!("convert to {} failed: {}", fmt, e));

            assert!(out.output_path.exists());
            assert!(out.output_bytes > 0);
            assert_eq!(out.format, fmt);
            assert!(out.duration_sec.unwrap_or(0.0) >= 1.5);
        }

        // Source file must remain intact
        assert_eq!(fs::metadata(&src).unwrap().len(), src_size);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn audio_trim_and_compress_native() {
        if get_ffmpeg_binaries().is_none() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("jettkit-aud-trim-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("tone.wav");
        generate_test_wav(&src, 3, 523);

        let cancel = AtomicBool::new(false);
        let trim_opts = AudioJobOptions {
            mode: "trim".to_string(),
            format: "mp3".to_string(),
            bitrate_kbps: Some(128),
            sample_rate_hz: Some(44_100),
            channels: Some(1),
            start_sec: Some(0.5),
            end_sec: Some(2.0),
            merge_paths: None,
            normalize: Some(false),
            output_dir: dir.display().to_string(),
        };
        let trimmed = process_audio("job-trim", &src, &trim_opts, &cancel, None, |_, _, _| {})
            .expect("trim audio failed");
        assert!(trimmed.output_path.exists());
        let dur = trimmed.duration_sec.unwrap_or(0.0);
        assert!(dur >= 1.2 && dur <= 1.8, "expected ~1.5s, got {}s", dur);

        let comp_opts = AudioJobOptions {
            mode: "compress".to_string(),
            format: "mp3".to_string(),
            bitrate_kbps: Some(96),
            sample_rate_hz: Some(44_100),
            channels: Some(2),
            start_sec: None,
            end_sec: None,
            merge_paths: None,
            normalize: Some(false),
            output_dir: dir.display().to_string(),
        };
        let compressed =
            process_audio("job-comp", &src, &comp_opts, &cancel, None, |_, _, _| {})
                .expect("compress audio failed");
        assert!(compressed.output_bytes < fs::metadata(&src).unwrap().len());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn audio_merge_two_files_native() {
        if get_ffmpeg_binaries().is_none() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("jettkit-aud-merge-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let src1 = dir.join("part1.wav");
        let src2 = dir.join("part2.wav");
        generate_test_wav(&src1, 1, 440);
        generate_test_wav(&src2, 1, 660);

        let cancel = AtomicBool::new(false);
        let opts = AudioJobOptions {
            mode: "merge".to_string(),
            format: "wav".to_string(),
            bitrate_kbps: None,
            sample_rate_hz: Some(44_100),
            channels: Some(2),
            start_sec: None,
            end_sec: None,
            merge_paths: Some(vec![src2.display().to_string()]),
            normalize: Some(false),
            output_dir: dir.display().to_string(),
        };
        let merged = process_audio("job-merge", &src1, &opts, &cancel, None, |_, _, _| {})
            .expect("merge audio failed");
        assert!(merged.output_path.exists());
        let dur = merged.duration_sec.unwrap_or(0.0);
        assert!(dur >= 1.8 && dur <= 2.3, "expected ~2.0s, got {}s", dur);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn audio_cancel_cleans_temp_file() {
        if get_ffmpeg_binaries().is_none() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("jettkit-aud-cancel-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("cancel.wav");
        generate_test_wav(&src, 1, 440);

        let cancel = AtomicBool::new(true);
        let opts = AudioJobOptions {
            mode: "convert".to_string(),
            format: "mp3".to_string(),
            bitrate_kbps: Some(128),
            sample_rate_hz: None,
            channels: None,
            start_sec: None,
            end_sec: None,
            merge_paths: None,
            normalize: None,
            output_dir: dir.display().to_string(),
        };
        let res = process_audio("job-cancel", &src, &opts, &cancel, None, |_, _, _| {});
        assert!(matches!(res, Err(AudioEngineError::Cancelled)));

        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".jettkit-tmp-"))
            .collect();
        assert!(leftovers.is_empty());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn audio_trim_20s_range_3s_to_15s_and_subsecond_verified_by_ffprobe() {
        if get_ffmpeg_binaries().is_none() {
            return;
        }
        let dir =
            std::env::temp_dir().join(format!("jettkit-aud-trim20-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("twenty_sec.wav");
        generate_test_wav(&src, 20, 440);

        let cancel = AtomicBool::new(false);

        // 1. 20s audio, Start 3.0s, End 15.0s -> ~12.0s MP3 verified by ffprobe
        let mp3_opts = AudioJobOptions {
            mode: "trim".to_string(),
            format: "mp3".to_string(),
            bitrate_kbps: Some(192),
            sample_rate_hz: Some(44_100),
            channels: Some(2),
            start_sec: Some(3.0),
            end_sec: Some(15.0),
            merge_paths: None,
            normalize: Some(false),
            output_dir: dir.display().to_string(),
        };
        let mp3_out = process_audio("job-trim-20s-mp3", &src, &mp3_opts, &cancel, None, |_, _, _| {})
            .expect("20s trim to mp3 failed");
        let mp3_probe = probe_media(&mp3_out.output_path).expect("ffprobe mp3 output");
        let mp3_dur = mp3_probe.duration_sec.unwrap_or(0.0);
        assert!(
            (11.85..=12.15).contains(&mp3_dur),
            "expected MP3 trimmed duration ~12.0s (within encoder delay), got {:.4}s",
            mp3_dur
        );

        // 2. 20s audio, Start 3.0s, End 15.0s -> exact 12.0s WAV verified by ffprobe
        let wav_opts = AudioJobOptions {
            mode: "trim".to_string(),
            format: "wav".to_string(),
            bitrate_kbps: None,
            sample_rate_hz: Some(44_100),
            channels: Some(2),
            start_sec: Some(3.0),
            end_sec: Some(15.0),
            merge_paths: None,
            normalize: Some(false),
            output_dir: dir.display().to_string(),
        };
        let wav_out = process_audio("job-trim-20s-wav", &src, &wav_opts, &cancel, None, |_, _, _| {})
            .expect("20s trim to wav failed");
        let wav_probe = probe_media(&wav_out.output_path).expect("ffprobe wav output");
        let wav_dur = wav_probe.duration_sec.unwrap_or(0.0);
        assert!(
            (11.98..=12.02).contains(&wav_dur),
            "expected WAV trimmed duration 12.00s, got {:.4}s",
            wav_dur
        );

        // 3. Sub-second precision: Start 2.250s, End 7.750s -> 5.50s WAV verified by ffprobe
        let sub_opts = AudioJobOptions {
            mode: "trim".to_string(),
            format: "wav".to_string(),
            bitrate_kbps: None,
            sample_rate_hz: Some(44_100),
            channels: Some(2),
            start_sec: Some(2.25),
            end_sec: Some(7.75),
            merge_paths: None,
            normalize: Some(false),
            output_dir: dir.display().to_string(),
        };
        let sub_out = process_audio("job-trim-subsec", &src, &sub_opts, &cancel, None, |_, _, _| {})
            .expect("sub-second trim failed");
        let sub_probe = probe_media(&sub_out.output_path).expect("ffprobe subsec output");
        let sub_dur = sub_probe.duration_sec.unwrap_or(0.0);
        assert!(
            (5.48..=5.52).contains(&sub_dur),
            "expected sub-second WAV trimmed duration 5.50s, got {:.4}s",
            sub_dur
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
