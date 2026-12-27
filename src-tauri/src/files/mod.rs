use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum FileError {
    #[error("Output folder path is empty")]
    EmptyPath,
    #[error("Output folder is not writable: {0}")]
    NotWritable(String),
    #[error("Target path does not exist: {0}")]
    NotFound(String),
    #[error("Failed to open folder in Explorer: {0}")]
    ExplorerFailed(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Returns the default output directory for JettKit on Windows.
pub fn default_output_dir() -> PathBuf {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let pictures = PathBuf::from(&profile).join("Pictures").join("JettKit");
        return pictures;
    }
    PathBuf::from("C:\\Users\\Public\\JettKit")
}

/// Validates that the output directory exists (creating it if needed) and is writable.
pub fn validate_output_dir(dir: &Path) -> Result<(), FileError> {
    if dir.as_os_str().is_empty() {
        return Err(FileError::EmptyPath);
    }

    fs::create_dir_all(dir).map_err(|e| FileError::NotWritable(format!("{}: {}", dir.display(), e)))?;

    // Write and immediately remove a probe file to confirm real write permissions.
    let probe_name = format!(".jettkit-write-probe-{}", uuid::Uuid::new_v4());
    let probe_path = dir.join(probe_name);
    fs::write(&probe_path, b"ok")
        .map_err(|e| FileError::NotWritable(format!("{}: {}", dir.display(), e)))?;
    let _ = fs::remove_file(&probe_path);

    Ok(())
}

/// Resolves a non-colliding output file path: `stem.ext`, `stem (1).ext`, `stem (2).ext`, ...
pub fn resolve_non_colliding_path(output_dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let clean_stem = sanitize_filename_stem(stem);
    let clean_ext = ext.trim_start_matches('.');
    let first = output_dir.join(format!("{}.{}", clean_stem, clean_ext));
    if !first.exists() {
        return first;
    }

    for counter in 1u32..10_000 {
        let candidate = output_dir.join(format!("{} ({}).{}", clean_stem, counter, clean_ext));
        if !candidate.exists() {
            return candidate;
        }
    }

    output_dir.join(format!(
        "{}-{}.{}",
        clean_stem,
        uuid::Uuid::new_v4(),
        clean_ext
    ))
}

/// Creates a deterministic temporary file path inside the target output directory
/// so the final rename is atomic on the same volume.
pub fn temp_output_path(output_dir: &Path, job_id: &str, ext: &str) -> PathBuf {
    let clean_ext = ext.trim_start_matches('.');
    output_dir.join(format!(".jettkit-tmp-{}.{}", job_id, clean_ext))
}

/// Safely removes a temporary file belonging to a specific job.
pub fn cleanup_temp_file(path: &Path) {
    if path.exists() {
        let _ = fs::remove_file(path);
    }
}

#[cfg(target_os = "windows")]
fn system_explorer_path() -> PathBuf {
    if let Ok(sysroot) = std::env::var("SystemRoot") {
        let candidate = PathBuf::from(sysroot).join("explorer.exe");
        if candidate.is_file() {
            return candidate;
        }
    }
    PathBuf::from("explorer.exe")
}

/// Opens a folder (or highlights a specific file) in Windows File Explorer without using a shell.
/// Strictly requires `dir` to be an existing directory so `explorer.exe` can never be tricked
/// into executing a file path.
pub fn open_in_explorer(dir: &Path, file_name: Option<&str>) -> Result<(), FileError> {
    if !dir.is_dir() {
        return Err(FileError::NotFound(dir.display().to_string()));
    }

    if let Some(name) = file_name {
        // Guard against path traversal: only allow a single normal filename component
        let name_path = Path::new(name);
        let is_safe_filename = !name.is_empty()
            && !name.contains('/')
            && !name.contains('\\')
            && name != "."
            && name != ".."
            && name_path.components().count() == 1
            && matches!(
                name_path.components().next(),
                Some(std::path::Component::Normal(_))
            );
        if is_safe_filename {
            let full_file = dir.join(name);
            if full_file.exists() {
                #[cfg(target_os = "windows")]
                {
                    Command::new(system_explorer_path())
                        .arg(format!("/select,{}", full_file.display()))
                        .spawn()
                        .map_err(|e| FileError::ExplorerFailed(e.to_string()))?;
                    return Ok(());
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        Command::new(system_explorer_path())
            .arg(dir)
            .spawn()
            .map_err(|e| FileError::ExplorerFailed(e.to_string()))?;
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        Err(FileError::ExplorerFailed(
            "Explorer is only available on Windows".to_string(),
        ))
    }
}

fn sanitize_filename_stem(stem: &str) -> String {
    let cleaned: String = stem
        .trim()
        .trim_end_matches(['.', ' '])
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            _ => c,
        })
        .collect();

    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        return "output".to_string();
    }

    let upper = cleaned.to_ascii_uppercase();
    let is_windows_reserved = matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    );

    if is_windows_reserved {
        format!("_{}", cleaned)
    } else {
        cleaned
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_in_explorer_rejects_file_path_as_directory() {
        let tmp = tempfile::NamedTempFile::new().expect("create temp file");
        let err = open_in_explorer(tmp.path(), None)
            .expect_err("open_in_explorer must reject non-directory paths");
        assert!(matches!(err, FileError::NotFound(_)));
    }
}
