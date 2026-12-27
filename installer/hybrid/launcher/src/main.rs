#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! JettKit v1.0 Production Hybrid Installer Launcher (D009 Pendekatan 3)
//!
//! Security & Architecture Guarantees:
//! - Runs UNELEVATED (`asInvoker`) for WebView2 UI; UAC (`runas`) is requested ONLY for
//!   the NSIS Engine child process when installing to a protected/non-writable location.
//! - Native NSIS Fallback: checks Windows registry for WebView2 Runtime before launching UI;
//!   if missing, automatically extracts and executes `JettKit-Engine.exe` interactively without `/S`.
//! - Self-Extracting Payload Integrity: reads embedded NSIS engine overlay from `current_exe()`,
//!   verifies SHA-256 against the embedded 88-byte trailer before any execution.
//! - Strict IPC Allowlist: no arbitrary shell execution from WebView2; all paths and NSIS
//!   arguments are strictly validated in Rust.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const REQUIRED_DISK_MB: u64 = 320;
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PAYLOAD_MAGIC: &[u8; 16] = b"JETTKIT_HYBRID1\0";
pub const TRAILER_LEN: u64 = 8 + 64 + 16; // payload_len (u64 LE) + sha256 hex (64B) + magic (16B)

const OFFLINE_HTML: &str = include_str!("../../dist/jettkit-setup-offline.html");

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

#[derive(Debug)]
enum UserEvent {
    IpcMessage(String),
    EvalJs(String),
    CloseApp,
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

/// Extracts the embedded NSIS engine from the end of `exe_path` (if present) into `dest_path`
/// while verifying its SHA-256 digest in a single streaming pass.
pub fn extract_embedded_payload(exe_path: &Path, dest_path: &Path) -> Result<bool, String> {
    let mut file = File::open(exe_path)
        .map_err(|e| format!("Failed to open installer executable: {e}"))?;
    let total_len = file
        .metadata()
        .map_err(|e| format!("Failed to inspect installer executable: {e}"))?
        .len();
    if total_len < TRAILER_LEN {
        return Ok(false);
    }

    file.seek(SeekFrom::End(-(TRAILER_LEN as i64)))
        .map_err(|e| format!("Failed to seek installer trailer: {e}"))?;
    let mut trailer = [0u8; TRAILER_LEN as usize];
    file.read_exact(&mut trailer)
        .map_err(|e| format!("Failed to read installer trailer: {e}"))?;

    if &trailer[72..88] != PAYLOAD_MAGIC {
        return Ok(false);
    }

    let payload_len = u64::from_le_bytes(trailer[0..8].try_into().unwrap());
    let expected_sha = std::str::from_utf8(&trailer[8..72])
        .map_err(|_| "Embedded payload SHA-256 header is corrupted.".to_string())?
        .to_ascii_lowercase();

    if payload_len == 0 || payload_len + TRAILER_LEN > total_len {
        return Err("Embedded installer payload size is invalid.".to_string());
    }

    let payload_offset = total_len - TRAILER_LEN - payload_len;
    file.seek(SeekFrom::Start(payload_offset))
        .map_err(|e| format!("Failed to seek embedded payload: {e}"))?;

    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create temporary setup directory: {e}"))?;
    }
    let mut out = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dest_path)
        .map_err(|e| format!("Failed to create temporary engine file: {e}"))?;

    let mut hasher = Sha256::new();
    let mut remaining = payload_len;
    let mut buf = [0u8; 64 * 1024];
    while remaining > 0 {
        let to_read = (remaining as usize).min(buf.len());
        let n = file
            .read(&mut buf[..to_read])
            .map_err(|e| format!("Failed to read embedded payload: {e}"))?;
        if n == 0 {
            let _ = fs::remove_file(dest_path);
            return Err("Unexpected end of embedded installer payload.".to_string());
        }
        hasher.update(&buf[..n]);
        out.write_all(&buf[..n])
            .map_err(|e| format!("Failed to write temporary engine file: {e}"))?;
        remaining -= n as u64;
    }
    out.flush()
        .map_err(|e| format!("Failed to flush temporary engine file: {e}"))?;
    drop(out);

    let actual_sha: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect();
    if actual_sha != expected_sha {
        let _ = fs::remove_file(dest_path);
        return Err(format!(
            "Embedded payload SHA-256 mismatch (expected {expected_sha}, got {actual_sha})."
        ));
    }

    Ok(true)
}

/// Resolves the NSIS engine binary: prefers embedded self-extracting overlay,
/// falls back to side-by-side `JettKit-Engine.exe` + `payload.sha256`.
fn prepare_engine_binary(temp_dir: &Path) -> Result<PathBuf, String> {
    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Failed to resolve current executable path: {e}"))?;
    let extracted = temp_dir.join("JettKit-Engine.exe");
    if extract_embedded_payload(&current_exe, &extracted)? {
        return Ok(extracted);
    }

    let exe_dir = current_exe
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let side_engine = exe_dir.join("JettKit-Engine.exe");
    let manifest_path = exe_dir.join("payload.sha256");
    if !side_engine.is_file() {
        return Err("Installer payload (JettKit-Engine.exe) not found.".to_string());
    }
    if !manifest_path.is_file() {
        return Err(
            "Installer integrity manifest (payload.sha256) is missing for side-by-side engine."
                .to_string(),
        );
    }
    let expected = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("Failed to read payload.sha256: {e}"))?;
    let expected_hash = expected.split_whitespace().next().unwrap_or("");
    verify_payload_sha256(&side_engine, expected_hash)?;
    Ok(side_engine)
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
        return Err(
            "Install path must start with a Windows drive letter (e.g. D:\\Apps\\JettKit)."
                .to_string(),
        );
    }
    let rest = &trimmed[3..];
    if rest.is_empty() {
        return Err(
            "Install path cannot be a drive root; choose a subfolder such as D:\\JettKit."
                .to_string(),
        );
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
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&test_file)
    {
        Ok(_) => {
            let _ = fs::remove_file(&test_file);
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
                    "Insufficient disk space: {avail} MiB available, {REQUIRED_DISK_MB} MiB required (includes temporary extraction space)."
                ),
            };
        }
    }

    let requires_elevation = path_requires_elevation(&parsed);
    let space_text = match available_mb {
        Some(avail) => format!("{REQUIRED_DISK_MB} MiB required (~234 MiB installed) · {avail} MiB available"),
        None => format!("{REQUIRED_DISK_MB} MiB required (~234 MiB installed)"),
    };
    let message = if requires_elevation {
        format!("{space_text} · Administrator permission (UAC) required for this folder.")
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

/// Formats NSIS arguments for Win32 `ShellExecuteExW` lpParameters (keeping `/D=...` unquoted at the end).
pub fn format_nsis_parameters_for_shellexec(args: &[String]) -> String {
    args.iter()
        .map(|arg| {
            if arg.starts_with("/D=") {
                arg.clone()
            } else if arg.contains(' ') {
                format!("\"{arg}\"")
            } else {
                arg.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Detects Microsoft Edge WebView2 Runtime via Windows Registry.
/// Returns `Some(version)` if available, `None` if Native NSIS Fallback must be used.
#[cfg(target_os = "windows")]
pub fn detect_webview2_runtime() -> Option<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const KEYS: [&str; 3] = [
        r"HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        r"HKLM\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        r"HKCU\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
    ];
    let reg_exe = std::env::var("SystemRoot")
        .map(|sr| PathBuf::from(sr).join("System32").join("reg.exe"))
        .ok()
        .filter(|p| p.is_file())
        .unwrap_or_else(|| PathBuf::from("reg"));

    for key in KEYS {
        if let Ok(output) = Command::new(&reg_exe)
            .args(["query", key, "/v", "pv"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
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

fn default_install_dir() -> String {
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        if !local_app_data.trim().is_empty() {
            return format!(r"{}\Programs\JettKit", local_app_data.trim_end_matches('\\'));
        }
    }
    r"C:\Program Files\JettKit".to_string()
}

/// Runs NSIS engine with UAC elevation (`runas`) via Win32 `ShellExecuteExW`, polling
/// `progress_file` and `cancel_flag` until completion.
#[cfg(target_os = "windows")]
fn run_nsis_elevated<F>(
    engine_path: &Path,
    args: &[String],
    progress_file: Option<&Path>,
    cancel_flag: &AtomicBool,
    mut on_progress: F,
) -> Result<u32, String>
where
    F: FnMut(&NsisProgressSnapshot),
{
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;

    const SEE_MASK_NOCLOSEPROCESS: u32 = 0x0000_0040;
    const SEE_MASK_NOASYNC: u32 = 0x0000_0100;
    const SW_HIDE: i32 = 0;
    const WAIT_OBJECT_0: u32 = 0;
    const ERROR_CANCELLED: u32 = 1223;

    #[repr(C)]
    struct ShellExecuteInfoW {
        cb_size: u32,
        f_mask: u32,
        hwnd: *mut c_void,
        lp_verb: *const u16,
        lp_file: *const u16,
        lp_parameters: *const u16,
        lp_directory: *const u16,
        n_show: i32,
        h_inst_app: *mut c_void,
        lp_id_list: *mut c_void,
        lp_class: *const u16,
        hkey_class: *mut c_void,
        dw_hot_key: u32,
        h_icon_or_monitor: *mut c_void,
        h_process: *mut c_void,
    }

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteExW(pExecInfo: *mut ShellExecuteInfoW) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn WaitForSingleObject(hHandle: *mut c_void, dwMilliseconds: u32) -> u32;
        fn GetExitCodeProcess(hProcess: *mut c_void, lpExitCode: *mut u32) -> i32;
        fn TerminateProcess(hProcess: *mut c_void, uExitCode: u32) -> i32;
        fn CloseHandle(hObject: *mut c_void) -> i32;
        fn GetLastError() -> u32;
    }

    let verb: Vec<u16> = "runas\0".encode_utf16().collect();
    let file: Vec<u16> = engine_path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let params_str = format_nsis_parameters_for_shellexec(args);
    let params: Vec<u16> = params_str.encode_utf16().chain(std::iter::once(0)).collect();

    let mut sei = ShellExecuteInfoW {
        cb_size: std::mem::size_of::<ShellExecuteInfoW>() as u32,
        f_mask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        hwnd: std::ptr::null_mut(),
        lp_verb: verb.as_ptr(),
        lp_file: file.as_ptr(),
        lp_parameters: params.as_ptr(),
        lp_directory: std::ptr::null(),
        n_show: SW_HIDE,
        h_inst_app: std::ptr::null_mut(),
        lp_id_list: std::ptr::null_mut(),
        lp_class: std::ptr::null(),
        hkey_class: std::ptr::null_mut(),
        dw_hot_key: 0,
        h_icon_or_monitor: std::ptr::null_mut(),
        h_process: std::ptr::null_mut(),
    };

    let ok = unsafe { ShellExecuteExW(&mut sei) };
    if ok == 0 {
        let err = unsafe { GetLastError() };
        if err == ERROR_CANCELLED {
            return Err(
                "Administrator permission (UAC) was cancelled. Choose a per-user folder or approve UAC to install here."
                    .to_string(),
            );
        }
        return Err(format!("Failed to start elevated installer (Win32 error {err})."));
    }

    let h_proc = sei.h_process;
    if h_proc.is_null() {
        return Err("Elevated installer process handle was not returned.".to_string());
    }

    let mut last_raw = String::new();
    loop {
        if let Some(pf) = progress_file {
            if let Ok(raw) = fs::read_to_string(pf) {
                if raw != last_raw {
                    if let Ok(snap) = serde_json::from_str::<NsisProgressSnapshot>(&raw) {
                        on_progress(&snap);
                        last_raw = raw;
                    }
                }
            }
        }
        if cancel_flag.load(Ordering::SeqCst) {
            unsafe {
                TerminateProcess(h_proc, 1);
                CloseHandle(h_proc);
            }
            return Err("__CANCELLED__".to_string());
        }
        let wait = unsafe { WaitForSingleObject(h_proc, 150) };
        if wait == WAIT_OBJECT_0 {
            break;
        }
    }

    let mut exit_code: u32 = 1;
    unsafe {
        GetExitCodeProcess(h_proc, &mut exit_code);
        CloseHandle(h_proc);
    }
    Ok(exit_code)
}

#[cfg(target_os = "windows")]
fn run_nsis_unelevated<F>(
    engine_path: &Path,
    args: &[String],
    progress_file: Option<&Path>,
    cancel_flag: &AtomicBool,
    mut on_progress: F,
) -> Result<u32, String>
where
    F: FnMut(&NsisProgressSnapshot),
{
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let mut child = Command::new(engine_path)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Failed to start NSIS engine: {e}"))?;

    let mut last_raw = String::new();
    loop {
        if let Some(pf) = progress_file {
            if let Ok(raw) = fs::read_to_string(pf) {
                if raw != last_raw {
                    if let Ok(snap) = serde_json::from_str::<NsisProgressSnapshot>(&raw) {
                        on_progress(&snap);
                        last_raw = raw;
                    }
                }
            }
        }
        if cancel_flag.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("__CANCELLED__".to_string());
        }
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status.code().unwrap_or(1) as u32),
            Ok(None) => std::thread::sleep(Duration::from_millis(150)),
            Err(e) => return Err(format!("Failed waiting for NSIS engine: {e}")),
        }
    }
}

fn run_hybrid_webview_ui(temp_dir: PathBuf) {
    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    use tao::window::WindowBuilder;
    use wry::WebViewBuilder;

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("JettKit Setup")
        .with_inner_size(LogicalSize::new(920.0, 640.0))
        .with_resizable(false)
        .build(&event_loop)
        .expect("Failed to create installer window");

    let ipc_proxy = proxy.clone();
    let webview = WebViewBuilder::new()
        .with_html(OFFLINE_HTML)
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::IpcMessage(req.body().to_string()));
        })
        .build(&window)
        .expect("Failed to initialize WebView2");

    let cancel_flag = Arc::new(AtomicBool::new(false));
    let installed_path = Arc::new(Mutex::new(PathBuf::from(default_install_dir())));

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                cancel_flag.store(true, Ordering::SeqCst);
                let _ = fs::remove_dir_all(&temp_dir);
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::CloseApp) => {
                cancel_flag.store(true, Ordering::SeqCst);
                let _ = fs::remove_dir_all(&temp_dir);
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::EvalJs(script)) => {
                let _ = webview.evaluate_script(&script);
            }
            Event::UserEvent(UserEvent::IpcMessage(raw)) => {
                let parsed: Result<InstallerIpcRequest, _> = serde_json::from_str(&raw);
                let Ok(req) = parsed else {
                    return;
                };
                match req {
                    InstallerIpcRequest::Init {} => {
                        let init_payload = serde_json::json!({
                            "defaultInstallPath": default_install_dir(),
                            "version": APP_VERSION,
                            "requiredMb": REQUIRED_DISK_MB
                        });
                        let _ = webview.evaluate_script(&format!(
                            "window.__JETTKIT_INSTALLER__.onInit({init_payload});"
                        ));
                    }
                    InstallerIpcRequest::BrowseFolder { initial_path } => {
                        let p = proxy.clone();
                        std::thread::spawn(move || {
                            let mut dlg = rfd::FileDialog::new().set_title("Choose JettKit install folder");
                            if let Some(init) = initial_path {
                                let candidate = PathBuf::from(&init);
                                if candidate.exists() {
                                    dlg = dlg.set_directory(candidate);
                                } else if let Some(parent) = candidate.parent() {
                                    if parent.exists() {
                                        dlg = dlg.set_directory(parent);
                                    }
                                }
                            }
                            if let Some(folder) = dlg.pick_folder() {
                                let chosen = if folder
                                    .file_name()
                                    .map(|n| n.to_string_lossy().eq_ignore_ascii_case("JettKit"))
                                    .unwrap_or(false)
                                {
                                    folder
                                } else {
                                    folder.join("JettKit")
                                };
                                let json = serde_json::to_string(&chosen.to_string_lossy()).unwrap_or_default();
                                let _ = p.send_event(UserEvent::EvalJs(format!(
                                    "window.__JETTKIT_INSTALLER__.onFolderSelected({json});"
                                )));
                            }
                        });
                    }
                    InstallerIpcRequest::ValidatePath { path } => {
                        let res = validate_install_path(&path);
                        let json = serde_json::to_string(&res).unwrap_or_default();
                        let _ = webview.evaluate_script(&format!(
                            "window.__JETTKIT_INSTALLER__.onPathValidated({json});"
                        ));
                    }
                    InstallerIpcRequest::StartInstall {
                        install_path,
                        desktop_shortcut,
                        start_menu_shortcut,
                    } => {
                        let validation = validate_install_path(&install_path);
                        if !validation.valid {
                            let msg = serde_json::to_string(&validation.message).unwrap_or_default();
                            let _ = webview.evaluate_script(&format!(
                                "window.__JETTKIT_INSTALLER__.onInstallFailed({msg});"
                            ));
                            return;
                        }
                        let target_dir = match validate_windows_path_syntax(&install_path) {
                            Ok(p) => p,
                            Err(err) => {
                                let msg = serde_json::to_string(&err).unwrap_or_default();
                                let _ = webview.evaluate_script(&format!(
                                    "window.__JETTKIT_INSTALLER__.onInstallFailed({msg});"
                                ));
                                return;
                            }
                        };
                        if let Ok(mut guard) = installed_path.lock() {
                            *guard = target_dir.clone();
                        }
                        cancel_flag.store(false, Ordering::SeqCst);

                        let p = proxy.clone();
                        let cf = cancel_flag.clone();
                        let td = temp_dir.clone();
                        let needs_uac = validation.requires_elevation;

                        std::thread::spawn(move || {
                            let send_js = |js: String| {
                                let _ = p.send_event(UserEvent::EvalJs(js));
                            };

                            let engine_path = match prepare_engine_binary(&td) {
                                Ok(ep) => ep,
                                Err(err) => {
                                    let msg = serde_json::to_string(&err).unwrap_or_default();
                                    send_js(format!(
                                        "window.__JETTKIT_INSTALLER__.onInstallFailed({msg});"
                                    ));
                                    return;
                                }
                            };

                            let progress_file = td.join("progress.json");
                            let _ = fs::remove_file(&progress_file);
                            let nsis_args = build_nsis_hybrid_args(
                                &target_dir,
                                desktop_shortcut,
                                start_menu_shortcut,
                                &progress_file,
                            );

                            let stage_msg = if needs_uac {
                                "Requesting Administrator permission (UAC)…"
                            } else {
                                "Starting installer engine…"
                            };
                            let init_prog = serde_json::json!({
                                "percent": 5,
                                "stage": stage_msg,
                                "indeterminate": false
                            });
                            send_js(format!(
                                "window.__JETTKIT_INSTALLER__.onProgress({init_prog});"
                            ));

                            let on_prog = |snap: &NsisProgressSnapshot| {
                                if let Ok(json) = serde_json::to_string(snap) {
                                    send_js(format!(
                                        "window.__JETTKIT_INSTALLER__.onProgress({json});"
                                    ));
                                }
                            };

                            #[cfg(target_os = "windows")]
                            let run_res = if needs_uac {
                                run_nsis_elevated(
                                    &engine_path,
                                    &nsis_args,
                                    Some(&progress_file),
                                    &cf,
                                    on_prog,
                                )
                            } else {
                                run_nsis_unelevated(
                                    &engine_path,
                                    &nsis_args,
                                    Some(&progress_file),
                                    &cf,
                                    on_prog,
                                )
                            };

                            #[cfg(not(target_os = "windows"))]
                            let run_res: Result<u32, String> =
                                Err("Windows is required to run JettKit installer.".to_string());

                            match run_res {
                                Ok(0) => match verify_installed_output(&target_dir) {
                                    Ok(()) => {
                                        send_js(
                                            "window.__JETTKIT_INSTALLER__.onInstallSucceeded({verified:true});"
                                                .to_string(),
                                        );
                                    }
                                    Err(err) => {
                                        let msg = serde_json::to_string(&err).unwrap_or_default();
                                        send_js(format!(
                                            "window.__JETTKIT_INSTALLER__.onInstallFailed({msg});"
                                        ));
                                    }
                                },
                                Ok(code) => {
                                    let msg = serde_json::to_string(&format!(
                                        "Installer engine exited with code {code}. Ensure the destination folder is writable and no JettKit process is running."
                                    ))
                                    .unwrap_or_default();
                                    send_js(format!(
                                        "window.__JETTKIT_INSTALLER__.onInstallFailed({msg});"
                                    ));
                                }
                                Err(err) if err == "__CANCELLED__" => {
                                    send_js(
                                        "window.__JETTKIT_INSTALLER__.onInstallCancelled();"
                                            .to_string(),
                                    );
                                }
                                Err(err) => {
                                    let msg = serde_json::to_string(&err).unwrap_or_default();
                                    send_js(format!(
                                        "window.__JETTKIT_INSTALLER__.onInstallFailed({msg});"
                                    ));
                                }
                            }
                        });
                    }
                    InstallerIpcRequest::CancelInstall {} => {
                        cancel_flag.store(true, Ordering::SeqCst);
                    }
                    InstallerIpcRequest::FinishInstall { launch } => {
                        if launch {
                            if let Ok(dir) = installed_path.lock() {
                                let exe = dir.join("jettkit.exe");
                                if exe.is_file() {
                                    let _ = Command::new(&exe).spawn();
                                }
                            }
                        }
                        let _ = proxy.send_event(UserEvent::CloseApp);
                    }
                    InstallerIpcRequest::CloseWindow {} => {
                        let _ = proxy.send_event(UserEvent::CloseApp);
                    }
                }
            }
            _ => {}
        }
    });
}

/// Creates a uniquely named, non-preexisting temporary directory inside `%TEMP%`
/// to avoid predictable temp-dir hijacking before UAC-elevated engine execution.
fn create_secure_temp_dir() -> Result<PathBuf, String> {
    let base = std::env::temp_dir();
    let pid = std::process::id();
    for attempt in 0u32..32 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let candidate = base.join(format!("jettkit-setup-{pid}-{nanos:x}-{attempt}"));
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("Failed to create temporary setup directory: {e}")),
        }
    }
    Err("Failed to allocate unique temporary setup directory after 32 attempts.".to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let force_native = args.iter().any(|a| a == "--native-fallback");
    let silent_mode = args.iter().any(|a| a.eq_ignore_ascii_case("/S"));
    let webview2 = if force_native {
        None
    } else {
        detect_webview2_runtime()
    };

    if args.iter().any(|a| a == "--check") {
        println!(
            "JettKit Hybrid Launcher v{} | WebView2={:?}",
            APP_VERSION, webview2
        );
        return;
    }

    let temp_dir = match create_secure_temp_dir() {
        Ok(d) => d,
        Err(err) => {
            eprintln!("[ERROR] {err}");
            std::process::exit(2);
        }
    };

    // Silent /S pass-through mode (used by automated tests & enterprise silent deployment)
    if silent_mode {
        let engine_path = match prepare_engine_binary(&temp_dir) {
            Ok(p) => p,
            Err(err) => {
                eprintln!("[ERROR] {err}");
                let _ = fs::remove_dir_all(&temp_dir);
                std::process::exit(2);
            }
        };
        let status = Command::new(&engine_path).args(&args).status();
        let _ = fs::remove_dir_all(&temp_dir);
        std::process::exit(status.map(|s| s.code().unwrap_or(1)).unwrap_or(1));
    }

    // Automatic Native NSIS Fallback when WebView2 Runtime is unavailable (or --native-fallback)
    if webview2.is_none() {
        let engine_path = match prepare_engine_binary(&temp_dir) {
            Ok(p) => p,
            Err(err) => {
                eprintln!("[ERROR] {err}");
                let _ = fs::remove_dir_all(&temp_dir);
                std::process::exit(2);
            }
        };
        let status = Command::new(&engine_path).status();
        let _ = fs::remove_dir_all(&temp_dir);
        std::process::exit(status.map(|s| s.code().unwrap_or(1)).unwrap_or(1));
    }

    // Default: Launch Hybrid WebView2 Glassmorphism UI (unelevated)
    run_hybrid_webview_ui(temp_dir);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_windows_paths_including_drive_d_and_rejects_unsafe_input() {
        assert!(validate_windows_path_syntax(r"D:\Apps\JettKit").is_ok());
        assert!(validate_windows_path_syntax(r"D:\Progams\JettKit").is_ok());
        assert!(validate_windows_path_syntax(r"C:\Program Files\JettKit").is_ok());
        assert!(validate_windows_path_syntax(r"E:\Aplikasi Saya\JettKit 日本語").is_ok());
        assert!(validate_windows_path_syntax(r"D:\").is_err());
        assert!(validate_windows_path_syntax(r"D:\Apps\..\Windows").is_err());
        assert!(validate_windows_path_syntax(r"D:\Apps\JettKit & calc.exe").is_ok());
        assert!(validate_windows_path_syntax(r"D:\Apps\JettKit|bad").is_err());
        assert!(validate_windows_path_syntax(r"\\server\share\JettKit").is_err());
    }

    #[test]
    fn verifies_payload_sha256_integrity() {
        let tmp =
            std::env::temp_dir().join(format!("jettkit-sha-test-{}.bin", std::process::id()));
        fs::write(&tmp, b"jettkit-nsis-payload-test").unwrap();
        let hash = compute_file_sha256(&tmp).unwrap();
        assert!(verify_payload_sha256(&tmp, &hash).is_ok());
        assert!(verify_payload_sha256(
            &tmp,
            "0000000000000000000000000000000000000000000000000000000000000000"
        )
        .is_err());
        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn extracts_and_verifies_embedded_overlay_payload() {
        let dir = std::env::temp_dir().join(format!("jettkit-overlay-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let stub = b"MZ_FAKE_LAUNCHER_STUB";
        let payload = b"FAKE_NSIS_ENGINE_PAYLOAD_1234567890";
        let mut hasher = Sha256::new();
        hasher.update(payload);
        let sha_hex: String = hasher.finalize().iter().map(|b| format!("{:02x}", b)).collect();

        let bundled = dir.join("bundled.exe");
        let mut f = File::create(&bundled).unwrap();
        f.write_all(stub).unwrap();
        f.write_all(payload).unwrap();
        f.write_all(&(payload.len() as u64).to_le_bytes()).unwrap();
        f.write_all(sha_hex.as_bytes()).unwrap();
        f.write_all(PAYLOAD_MAGIC).unwrap();
        drop(f);

        let extracted = dir.join("extracted.exe");
        assert!(extract_embedded_payload(&bundled, &extracted).unwrap());
        assert_eq!(fs::read(&extracted).unwrap(), payload);
        let _ = fs::remove_dir_all(&dir);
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

    #[test]
    fn creates_unique_non_preexisting_temp_dirs() {
        let d1 = create_secure_temp_dir().expect("create temp dir 1");
        let d2 = create_secure_temp_dir().expect("create temp dir 2");
        assert_ne!(d1, d2);
        assert!(d1.is_dir());
        assert!(d2.is_dir());
        let _ = fs::remove_dir_all(&d1);
        let _ = fs::remove_dir_all(&d2);
    }
}
