use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let idx = json.find(&needle)?;
    let rest = &json[idx + needle.len()..];
    let colon = rest.find(':')?;
    let after_colon = rest[colon + 1..].trim_start();
    if !after_colon.starts_with('"') {
        return None;
    }
    let content = &after_colon[1..];
    let end = content.find('"')?;
    Some(content[..end].to_string())
}

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(output) = Command::new("where").arg("rc.exe").output() {
        if output.status.success() {
            if let Ok(stdout) = String::from_utf8(output.stdout) {
                if let Some(first) = stdout.lines().next() {
                    let p = PathBuf::from(first.trim());
                    if p.exists() {
                        return Some(p);
                    }
                }
            }
        }
    }

    let kits_root = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = fs::read_dir(kits_root) {
        let mut versions: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path().join("x64").join("rc.exe"))
            .filter(|p| p.exists())
            .collect();
        versions.sort();
        if let Some(latest) = versions.pop() {
            return Some(latest);
        }
    }
    None
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let repo_root = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .expect("Failed to locate repository root");

    let version_json_path = repo_root.join("version.json");
    let icon_path = repo_root.join("src-tauri").join("icons").join("icon.ico");

    println!("cargo:rerun-if-changed={}", version_json_path.display());
    println!("cargo:rerun-if-changed={}", icon_path.display());

    let version_json = fs::read_to_string(&version_json_path)
        .expect("Failed to read version.json at repository root");
    let semver = extract_json_string(&version_json, "semver")
        .unwrap_or_else(|| env::var("CARGO_PKG_VERSION").unwrap());
    let win_numeric = extract_json_string(&version_json, "windowsNumeric")
        .unwrap_or_else(|| "1.0.0.1".to_string());
    let win_commas = win_numeric.replace('.', ",");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc_path = out_dir.join("jettkit-setup-launcher.rc");
    let res_path = out_dir.join("jettkit-setup-launcher.res");

    let icon_escaped = icon_path.to_string_lossy().replace('\\', "\\\\");
    let rc_content = format!(
        r#"1 ICON "{icon}"

1 VERSIONINFO
FILEVERSION {win_commas}
PRODUCTVERSION {win_commas}
FILEOS 0x40004L
FILETYPE 0x1L
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "CompanyName", "Gani Abi Saputra Van Sigu (Jettt)\0"
      VALUE "FileDescription", "JettKit Setup\0"
      VALUE "FileVersion", "{win_numeric}\0"
      VALUE "InternalName", "JettKit-Setup\0"
      VALUE "LegalCopyright", "Copyright (c) 2026 JettKit\0"
      VALUE "OriginalFilename", "JettKit-Setup-{semver}-x64.exe\0"
      VALUE "ProductName", "JettKit\0"
      VALUE "ProductVersion", "{semver}\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#,
        icon = icon_escaped,
        win_commas = win_commas,
        win_numeric = win_numeric,
        semver = semver
    );

    fs::write(&rc_path, rc_content).expect("Failed to write .rc file");

    let rc_exe = find_rc_exe().expect("rc.exe not found in PATH or Windows Kits");
    let status = Command::new(&rc_exe)
        .args([
            "/nologo",
            "/fo",
            res_path.to_str().unwrap(),
            rc_path.to_str().unwrap(),
        ])
        .status()
        .expect("Failed to execute rc.exe");

    assert!(status.success(), "rc.exe failed to compile installer resource");
    println!("cargo:rustc-link-arg-bins={}", res_path.display());
}
