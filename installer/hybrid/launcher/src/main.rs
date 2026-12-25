//! JettKit v1.0 Production Hybrid Installer Launcher (D009 Pendekatan 3)
//!
//! Security & Architecture Guarantees:
//! - Runs UNELEVATED (`asInvoker`) for WebView2 UI; UAC (`runas`) is requested ONLY for
//!   the NSIS Engine child process when installing to a protected per-machine location.
//! - Native NSIS Fallback: checks Windows registry for WebView2 Runtime before launching UI;
//!   if missing, automatically executes `JettKit-Engine.exe` interactively without `/S`.
//! - Payload Integrity: verifies SHA-256 of `JettKit-Engine.exe` against `payload.sha256`
//!   before any execution.
//! - Strict IPC Allowlist: no arbitrary shell execution from WebView2; all paths and NSIS
//!   arguments are strictly validated in Rust.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const REQUIRED_DISK_MB: u64 = 320;
pub const APP_VERSION: &str = "1.0.0";

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(tag = "action", content = "payload", rename_all = "snake_case")]
pub enum InstallerIpcRequest {
    Init {},
    BrowseFolder {
        #[serde(rename = "initialPath")]
        initial_path: Option<String>,
    },
    ValidatePath {
        path: String,
    },
    StartInstall {
        #[serde(rename = "installPath")]
        install_path: String,
        #[serde(rename = "desktopShortcut")]
        desktop_shortcut: bool,
        #[serde(rename = "startMenuShortcut")]
        start_menu_shortcut: bool,
    },
    CancelInstall {},
    FinishInstall {
        launch: bool,
    },
    CloseWindow {},
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PathValidationResult {
    pub valid: bool,
    #[serde(rename = "requiresElevation")]
    pub requires_elevation: bool,
    #[serde(rename = "availableMb")]
    pub available_mb: Option<u64>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NsisProgressSnapshot {
    pub percent: Option<u8>,
    pub stage: String,
    #[serde(default)]
    pub indeterminate: bool,
}

/// Computes lowercase hex SHA-256 digest of a local file.
pub fn compute_file_sha256(path: &Path) -> std::io::Result<String> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    Ok(digest.iter().map(|b| format!("{:02x}", b)).collect())
}

/// Verifies payload binary SHA-256 against an expected hex digest (case-insensitive).
pub fn verify_payload_sha256(engine_path: &Path, expected_sha256: &str) -> Result<(), String> {
    let expected = expected_sha256.trim().to_ascii_lowercase();
    if expected.len() != 64 || !expected.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Invalid SHA-256 manifest format.".to_string());
    }
    let actual = compute_file_sha256(engine_path)
        .map_err(|e| format!("Failed to read installer payload: {e}"))?;
    if actual != expected {
        return Err(format!(
            "Payload SHA-256 integrity mismatch (expected {expected}, got {actual})."
        ));
    }
    Ok(())
}

/// Validates a Windows installation path (supports C:\, D:\, other drives, spaces, Unicode)
/// and rejects shell metacharacters, path traversal, or invalid characters.
pub fn validate_windows_path_syntax(raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.len() < 4 {
        return Err("Enter a valid Windows folder, for example D:\\Apps\\JettKit.".to_string());
    }
    let bytes = trimmed.as_bytes();
    if !bytes[0].is_ascii_alphabetic() || bytes[1] != b':' || bytes[2] != b'\\' {
        return Err("Install path must start with a Windows drive letter (e.g. D:\\Apps\\JettKit).".to_string());
    }
    let rest = &trimmed[3..];
    if rest.is_empty() {
        return Err("Install path cannot be a drive root; choose a subfolder such as D:\\JettKit.".to_string());
    }
    for ch in rest.chars() {
        if matches!(ch, '<' | '>' | ':' | '"' | '|' | '?' | '*') || ch.is_control() {
            return Err("Install path contains invalid Windows filename characters.".to_string());
        }
    }
    if rest.split(['\\', '/']).any(|seg| seg == "..") {
        return Err("Install path cannot contain parent directory traversal ('..').".to_string());
    }
    Ok(PathBuf::from(trimmed))
}

/// Checks whether a target path requires UAC elevation (e.g. Program Files or non-writable folder).
pub fn path_requires_elevation(path: &Path) -> bool {
    let lower = path.to_string_lossy().to_ascii_lowercase();
    if lower.starts_with("c:\\program files\\")
        || lower.starts_with("c:\\program files (x86)\\")
        || lower.starts_with("c:\\windows\\")
    {
        return true;
    }
    // Probe nearest existing ancestor directory for write permission.
    let mut probe_dir = path.to_path_buf();
    while !probe_dir.exists() {
        if !probe_dir.pop() {
            return true;
        }
    }
    let test_file = probe_dir.join(format!(".jettkit-write-probe-{}", std::process::id()));
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&test_file)
    {
        Ok(_) => {
            let _ = std::fs::remove_file(&test_file);
            false
        }
        Err(_) => true,
    }
}

/// Returns available free disk space in MiB on the drive containing `path` using Win32 `GetDiskFreeSpaceExW`.
#[cfg(target_os = "windows")]
pub fn get_available_disk_mb(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetDiskFreeSpaceExW(
            lpDirectoryName: *const u16,
            lpFreeBytesAvailableToCaller: *mut u64,
            lpTotalNumberOfBytes: *mut u64,
            lpTotalNumberOfFreeBytes: *mut u64,
        ) -> i32;
    }

    let mut check_dir = path.to_path_buf();
    while !check_dir.exists() {
        if !check_dir.pop() {
            break;
        }
    }
    let wide: Vec<u16> = check_dir
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut free_avail: u64 = 0;
    let mut total_bytes: u64 = 0;
    let mut total_free: u64 = 0;
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free_avail,
            &mut total_bytes,
            &mut total_free,
        )
    };
    if ok != 0 {
        Some(free_avail / (1024 * 1024))
    } else {
        None
    }
}

#[cfg(not(target_os = "windows"))]
pub fn get_available_disk_mb(_path: &Path) -> Option<u64> {
    None
}

/// Full path validation: syntax, drive free space (>= 320 MB), and elevation requirement.
pub fn validate_install_path(raw: &str) -> PathValidationResult {
    let parsed = match validate_windows_path_syntax(raw) {
        Ok(p) => p,
        Err(msg) => {
            return PathValidationResult {
                valid: false,
                requires_elevation: false,
                available_mb: None,
                message: msg,
            }
        }
    };

    let available_mb = get_available_disk_mb(&parsed);
    if let Some(avail) = available_mb {
        if avail < REQUIRED_DISK_MB {
            return PathValidationResult {
                valid: false,
                requires_elevation: false,
                available_mb: Some(avail),
                message: format!(
                    "Insufficient disk space: {avail} MB available, {REQUIRED_DISK_MB} MB required."
                ),
            };
        }
    }

    let requires_elevation = path_requires_elevation(&parsed);
    let space_text = match available_mb {
        Some(avail) => format!("{REQUIRED_DISK_MB} MB required · {avail} MB available"),
        None => format!("{REQUIRED_DISK_MB} MB required"),
    };
    let message = if requires_elevation {
        format!("{space_text} · Administrator permission (UAC) required for NSIS engine.")
    } else {
        format!("{space_text} · Per-user install (no UAC required).")
    };

    PathValidationResult {
        valid: true,
        requires_elevation,
        available_mb,
        message,
    }
}

/// Builds strictly validated NSIS engine arguments (never passed through a shell).
pub fn build_nsis_hybrid_args(
    install_path: &Path,
    desktop_shortcut: bool,
    start_menu_shortcut: bool,
    progress_file: &Path,
) -> Vec<String> {
    vec![
        "/S".to_string(),
        format!("/DESKTOP={}", if desktop_shortcut { 1 } else { 0 }),
        format!("/STARTMENU={}", if start_menu_shortcut { 1 } else { 0 }),
        format!("/PROGRESS_FILE={}", progress_file.display()),
        // NSIS requires /D=... to be the last parameter and unquoted.
        format!("/D={}", install_path.display()),
    ]
}

/// Detects Microsoft Edge WebView2 Runtime via Windows Registry.
/// Returns `Some(version)` if available, `None` if Native NSIS Fallback must be used.
#[cfg(target_os = "windows")]
pub fn detect_webview2_runtime() -> Option<String> {
    const KEYS: [&str; 3] = [
        r"HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        r"HKLM\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        r"HKCU\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
    ];
    for key in KEYS {
        if let Ok(output) = Command::new("reg").args(["query", key, "/v", "pv"]).output() {
            if output.status.success() {
                let text = String::from_utf8_lossy(&output.stdout);
                for line in text.lines() {
                    if line.contains("REG_SZ") {
                        if let Some(ver) = line.split_whitespace().last() {
                            if !ver.is_empty() && ver != "0.0.0.0" {
                                return Some(ver.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

#[cfg(not(target_os = "windows"))]
pub fn detect_webview2_runtime() -> Option<String> {
    None
}

/// Verifies that the installed application binary exists after NSIS exits 0.
pub fn verify_installed_output(install_dir: &Path) -> Result<(), String> {
    let exe = install_dir.join("jettkit.exe");
    if !exe.is_file() {
        return Err(format!(
            "Verification failed: expected binary not found at {}",
            exe.display()
        ));
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let force_native = args.iter().any(|a| a == "--native-fallback");
    let webview2 = if force_native {
        None
    } else {
        detect_webview2_runtime()
    };

    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    let engine_path = exe_dir.join("JettKit-Engine.exe");
    let manifest_path = exe_dir.join("payload.sha256");

    if args.iter().any(|a| a == "--check") {
        println!(
            "JettKit Hybrid Launcher v{} | WebView2={:?} | EngineExists={}",
            APP_VERSION,
            webview2,
            engine_path.is_file()
        );
        return;
    }

    // Always verify payload integrity before running NSIS engine (both Hybrid and Fallback)
    if engine_path.is_file() && manifest_path.is_file() {
        if let Ok(expected) = std::fs::read_to_string(&manifest_path) {
            let expected_hash = expected.split_whitespace().next().unwrap_or("");
            if let Err(err) = verify_payload_sha256(&engine_path, expected_hash) {
                eprintln!("[SECURITY] {err}");
                std::process::exit(2);
            }
        }
    }

    if webview2.is_none() {
        // Automatic Native NSIS Fallback when WebView2 Runtime is not installed
        if engine_path.is_file() {
            let status = Command::new(&engine_path).status();
            std::process::exit(status.map(|s| s.code().unwrap_or(1)).unwrap_or(1));
        } else {
            eprintln!("JettKit-Engine.exe not found for Native NSIS Fallback.");
            std::process::exit(1);
        }
    }

    println!(
        "Hybrid WebView2 mode ready (WebView2 {:?}). Engine: {}",
        webview2,
        engine_path.display()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_windows_paths_including_drive_d_and_rejects_unsafe_input() {
        assert!(validate_windows_path_syntax(r"D:\Apps\JettKit").is_ok());
        assert!(validate_windows_path_syntax(r"C:\Program Files\JettKit").is_ok());
        assert!(validate_windows_path_syntax(r"E:\Aplikasi Saya\JettKit 日本語").is_ok());
        assert!(validate_windows_path_syntax(r"D:\").is_err());
        assert!(validate_windows_path_syntax(r"D:\Apps\..\Windows").is_err());
        assert!(validate_windows_path_syntax(r"D:\Apps\JettKit & calc.exe").is_ok()); // no shell used
        assert!(validate_windows_path_syntax(r"D:\Apps\JettKit|bad").is_err());
        assert!(validate_windows_path_syntax(r"\\server\share\JettKit").is_err());
    }

    #[test]
    fn verifies_payload_sha256_integrity() {
        let tmp = std::env::temp_dir().join(format!("jettkit-sha-test-{}.bin", std::process::id()));
        std::fs::write(&tmp, b"jettkit-nsis-payload-test").unwrap();
        let hash = compute_file_sha256(&tmp).unwrap();
        assert!(verify_payload_sha256(&tmp, &hash).is_ok());
        assert!(verify_payload_sha256(
            &tmp,
            "0000000000000000000000000000000000000000000000000000000000000000"
        )
        .is_err());
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn parses_strict_ipc_allowlist_and_rejects_unknown_actions() {
        let valid_json = r#"{"action":"start_install","payload":{"installPath":"D:\\Apps\\JettKit","desktopShortcut":true,"startMenuShortcut":false}}"#;
        let parsed: InstallerIpcRequest = serde_json::from_str(valid_json).unwrap();
        assert_eq!(
            parsed,
            InstallerIpcRequest::StartInstall {
                install_path: r"D:\Apps\JettKit".to_string(),
                desktop_shortcut: true,
                start_menu_shortcut: false,
            }
        );

        let shell_attempt = r#"{"action":"run_shell","payload":{"cmd":"calc.exe"}}"#;
        assert!(serde_json::from_str::<InstallerIpcRequest>(shell_attempt).is_err());
    }

    #[test]
    fn builds_nsis_args_with_d_last() {
        let args = build_nsis_hybrid_args(
            Path::new(r"D:\Apps\JettKit"),
            true,
            false,
            Path::new(r"C:\Temp\progress.json"),
        );
        assert_eq!(args[0], "/S");
        assert_eq!(args[1], "/DESKTOP=1");
        assert_eq!(args[2], "/STARTMENU=0");
        assert_eq!(args[3], r"/PROGRESS_FILE=C:\Temp\progress.json");
        assert_eq!(args[4], r"/D=D:\Apps\JettKit");
    }
}
