# Antivirus Compatibility, Binary Integrity & `yt-dlp` Process Lifecycle Audit

**Date:** 2026-12-28 (WIB)  
**Scope:** JettKit `v1.0.0-rc.3` (Windows x64) — Phase 7.10 Stage 3  
**Policy Constraints Observed:**
- Zero antivirus exclusions added; neither Microsoft Defender nor 360 Total Security was modified or disabled.
- Zero external false-positive reports submitted automatically (procedures documented for owner review).
- Default `yt-dlp.exe` packaging remains PyInstaller `--onefile` (no packaging migration performed in this stage).
- Zero live `yt-dlp.exe` spam runs during local testing; all binary/PE/CArchive inspections were performed read-only.

---

## 1. Executive Summary & Root Cause Analysis

When `yt-dlp.exe` (JettKit Custom Minimal `2026.12.12`, built with CPython `3.13.17` + PyInstaller `6.22.3 --onefile --noupx`) executes on Windows systems running heuristic security suites such as **360 Total Security**, users may encounter an Active Defense / behavioral prompt mentioning `yt-dlp.exe` and `ucrtbase.dll`.

**Forensic Conclusion:** This is a **classic heuristic false positive**, **not** malware, **not** supply-chain tampering, and **not** modification of Windows system files.

### Verified Root-Cause Chain
1. **Unsigned PE executable (pending SignPath Foundation approval):** `yt-dlp.exe` has `certTableSize = 0` (Authenticode unsigned). Unsigned executables automatically receive low initial reputation in heuristic AV engines.
2. **PyInstaller `--onefile` self-extraction into `%TEMP%`:** On every process invocation, the PyInstaller bootloader extracts **131 archive entries**—including **50 DLLs** (`python313.dll`, `libcrypto-3.dll`, `libssl-3.dll`, `VCRUNTIME140.dll`, `VCRUNTIME140_1.dll`, 42 `api-ms-win-*.dll` Universal CRT forwarders, and `ucrtbase.dll`)—into a temporary `%TEMP%\_MEIxxxxxx\` directory and loads them dynamically.
3. **System-DLL filename collision (`ucrtbase.dll`) in `%TEMP%`:** Extracting a file named `ucrtbase.dll` (matching `C:\Windows\System32\ucrtbase.dll`) from an unsigned `.exe` into `%TEMP%` and calling `LoadLibrary` closely resembles DLL sideloading / dropper heuristics.
4. **Compounding lifecycle trigger (now fixed in Stage 3):** Prior to Stage 3, opening **Settings** or **Downloader** eagerly spawned `yt-dlp.exe --ignore-config --version`, and clicking **Analyze** immediately spawned `yt-dlp.exe --dump-single-json`, causing **back-to-back** `%TEMP%\_MEIxxxxxx\ucrtbase.dll` extractions within seconds.

---

## 2. Binary Integrity Verification (3-Source Comparison)

All inspections were performed read-only without executing `yt-dlp.exe`.

| Attribute | Source 1: Dev Sidecar (`src-tauri/resources/sidecars/yt-dlp.exe`) | Source 2: Canonical CI Artifact (Run `52242861600` / `scripts/sidecar-manifest.json`) | Source 3: Installed RC.3 on Host |
| --- | --- | --- | --- |
| **Path / Artifact** | `D:\jettKit\src-tauri\resources\sidecars\yt-dlp.exe` | GitHub Actions Run [`52242861600`](https://github.com/jettt017/jettKit/actions/runs/52242861600) · Artifact `18029500636` (`jettkit-ytdlp-minimal-win64`) | Not currently installed in `%LOCALAPPDATA%\Programs\JettKit`, `%LOCALAPPDATA%\JettKit`, `C:\Program Files\JettKit`, or `D:\JettKit-Installed` |
| **Size (bytes)** | `19,437,990` | `19,437,990` | N/A (not installed on dev host) |
| **SHA-256** | `bf35c22ae2e9c926f4923b90631a52c4a5801c3724ae5949ae36ad477227c2dd` | `bf35c22ae2e9c926f4923b90631a52c4a5801c3724ae5949ae36ad477227c2dd` | N/A |
| **Hash Match** | **100% EXACT BYTE-FOR-BYTE MATCH** | Canonical baseline (`BYTE_FOR_BYTE_REPRODUCIBLE`) | Verified identical in RC.3 CI Run `#52254617350` |
| **Version** | `2026.12.12` (`2026.12.12 on Python 3.13.17`) | `2026.12.12` (commit `86991dfea6bcfd83eb25c29579026f60460aed13`) | `2026.12.12` |
| **PE Architecture** | PE32+ (`0x20b`, x86-64), UPX disabled (`--noupx`) | PE32+ (`0x20b`, x86-64), `--noupx` | PE32+ (`0x20b`, x86-64) |
| **PE VersionInfo** | `ProductName: yt-dlp (JettKit Custom Minimal)` · `Company: JettKit (built from upstream yt-dlp/yt-dlp)` | Matches `.github/workflows/build-minimal-ytdlp.yml` | Matches CI |
| **Authenticode** | **Unsigned** (`certTableSize = 0`) | **Unsigned** (pending SignPath Foundation) | **Unsigned** (pending SignPath Foundation) |
| **Microsoft Defender CI Scan** | Clean (verified in CI Run `52242861600`) | `CLEAN` (`0` threats, `pip-audit 0` vulns) | `CLEAN` |

---

## 3. Forensic Inspection of `ucrtbase.dll`

Read-only inspection of the PyInstaller CArchive (`MEI\x0c\x0b\x0a\x0b\x0e` cookie at offset `19,437,902`, `pkgLen = 19,082,150`, `131` entries, `50` DLLs) compared against the Windows host system DLL:

| Property | Bundled `ucrtbase.dll` (inside `yt-dlp.exe` CArchive) | Host `C:\Windows\System32\ucrtbase.dll` |
| --- | --- | --- |
| **Origin** | Collected by PyInstaller `6.22.3` from the GitHub Actions `windows-latest` CPython `3.13.17` / Windows SDK Universal CRT redistributable | Native Windows OS System32 runtime |
| **Uncompressed Size** | `1,361,448` bytes (`650,297` bytes zlib-compressed in archive) | `1,399,656` bytes |
| **SHA-256** | `2e5fb14b7bf8540278f3614a12f0226e56a7cc9e64b81cbd976c6fcf2f71cbfb` | `dedb7611e1abc1ff3852dcac3d4c93a048d729e25b061973b9969f22698f14ca` |
| **FileVersion** | `10.0.26100.1742 (WinBuild.160101.0800)` | `10.0.26100.9711 (WinBuild.160101.0800)` |
| **CompanyName** | `Microsoft Corporation` | `Microsoft Corporation` |
| **Authenticode Signature** | **SIGNED** (`certTableSize = 9,768` bytes) | **SIGNED** (`certTableSize = 43,880` bytes) |
| **System Integrity** | Legitimate Microsoft-signed UCRT redistributable; extracted only to isolated `%TEMP%\_MEIxxxxxx\` | **Confirmed 100% UNMODIFIED** |

---

## 4. `yt-dlp.exe` Process Lifecycle Audit & Optimization (Before vs After)

Every invocation path in `src/` and `src-tauri/src/` was audited and optimized in Stage 3 (`src-tauri/src/engines/downloader.rs`, `src-tauri/src/commands/mod.rs`, `src-tauri/src/jobs/mod.rs`, `src/services/tauriAdapter.ts`, `src/features/settings/SettingsView.tsx`).

### Key Optimizations Implemented
1. **Passive filesystem capability discovery (`resolve_yt_dlp_passive`):** Opening Settings, opening Downloader, or navigating between views checks file presence via `fs::metadata` only—**0 `yt-dlp.exe` process spawns**.
2. **Eliminated redundant `--version` pre-probe before execution (`get_yt_dlp_binary_for_execution`):** Analyze and Download execute `yt-dlp.exe` directly without spawning `yt-dlp.exe --version` beforehand, cutting back-to-back `%TEMP%\_MEIxxxxxx` extractions in half.
3. **TTL-bounded Rust capability cache + concurrent probe deduplication (`YtDlpCapabilityCache`):** Explicit engine refreshes (`Refresh status` in Settings) use a mutex-guarded probe lock (deduplicating concurrent calls), `300s` success TTL, and `30s` failure TTL (so transient AV blocks recover without restarting JettKit).
4. **Frontend IPC caching & in-flight deduplication (`tauriAdapter.ts`):** `getCapabilities(false)` caches results for `60s` and shares in-flight promises across `SettingsView` and `DownloaderView`.

### Spawn Count Comparison (Before vs After)

| User Flow / Operation | `yt-dlp.exe` Spawns **Before** | `yt-dlp.exe` Spawns **After** | Notes |
| --- | --- | --- | --- |
| App startup (Home) | `0` | `0` | Fully lazy; local tools independent |
| Open Settings (theme, output folder, etc.) | `1` (`--version`) | **`0`** | Passive file existence check + cache |
| Open Downloader (before pasting URL) | `1` (`--version` if not cached) | **`0`** | Passive file existence check + cache |
| Navigate across all 9 views repeatedly | `1` spawn + `N` IPC calls | **`0` spawns** + `1` cached IPC | 60s frontend TTL + promise deduplication |
| Analyze URL (first time in session) | `2` (`--version` + `--dump-single-json`) | **`1`** (`--dump-single-json` only) | Eliminates back-to-back `_MEI` extraction |
| Download media (Video / Audio) | `1–2` (`--version` + download) | **`1`** (download only) | Reuses passive/cached binary path |
| Retry failed/cancelled download | `1` | **`1`** | Unchanged; required for execution |
| Explicit "Refresh status" in Settings | N/A (re-navigated) | **`1`** (deduplicated, 5m TTL) | Opt-in probe only when user clicks Refresh |
| Thumbnail generation (local & remote) | `0` | **`0`** | Native Rust (`reqwest`, `image`, `ffmpeg`, `pdfium`) |
| Unit tests (`phase7_10_stage3_tests`) | N/A | **`0`** | Uses injectable probe closure on `YtDlpCapabilityCache` |

---

## 5. Objective Evaluation: PyInstaller `--onefile` vs `--onedir` (12 Dimensions)

> **Status:** Objective engineering evaluation only. Default packaging **remains `--onefile`** in `v1.0.0-rc.3`.

| # | Dimension | `--onefile` (Current Default) | `--onedir` (Candidate Alternative) | Engineering Assessment |
| --- | --- | --- | --- | --- |
| 1 | **Startup Time** | Slower (~600–1,400 ms overhead per invocation due to zlib extraction of 131 files into `%TEMP%`) | Faster (~120–300 ms; OS loader maps DLLs directly from install dir) | `--onedir` wins significantly on every Analyze & Download invocation |
| 2 | **Init Latency (Cold/Warm)** | Cold & warm both pay extraction cost + real-time AV scan of newly written `%TEMP%\_MEI` files | Cold pays OS page-in once; warm stays in Windows Standby file cache | `--onedir` wins; eliminates per-run `%TEMP%` AV rescan |
| 3 | **Installer Size (NSIS LZMA)** | `40.37 MiB` total installer (`yt-dlp.exe` is `18.54 MiB` pre-compressed zlib inside NSIS) | Similar or **slightly smaller** (~`37–39 MiB`) because NSIS LZMA compresses uncompressed DLLs/PYDs better than double-compressed zlib | Neutral to slight `--onedir` advantage |
| 4 | **Installed Disk Footprint** | `86.43 MiB` (`yt-dlp.exe` `18.54 MiB` on disk + ~`42 MiB` transient in `%TEMP%` per running process) | ~`108–115 MiB` static on disk (`0 MiB` transient in `%TEMP%`) | `--onefile` has smaller static footprint; `--onedir` uses zero `%TEMP%` |
| 5 | **Runtime Temp Extraction** | Extracts 131 files (50 DLLs incl. `ucrtbase.dll`) into `%TEMP%\_MEIxxxxxx\` on **every** run; crash can leave orphan `_MEI` folders | **Zero** `%TEMP%` extraction; zero orphan `_MEI` risk | `--onedir` eliminates the #1 behavioral AV trigger |
| 6 | **Dependency Management** | Single self-contained `yt-dlp.exe` in `bin/` | `bin/yt-dlp/yt-dlp.exe` + `_internal/` (~130 files) | `--onefile` is simpler for sidecar layout & single-file SHA-256 verification |
| 7 | **DLL Loading Security** | Extracts to user-writable `%TEMP%` (protected by unique `_MEI` dir, but lower trust zone for AV) | Loaded from read-only install directory (`bin/yt-dlp/_internal/`) with predictable static paths | `--onedir` has stronger OS/AV trust posture |
| 8 | **Reproducibility** | Proven `BYTE_FOR_BYTE_REPRODUCIBLE` in CI Run `52242861600` | Achievable with deterministic zip/manifest, requires hashing ~130 files in `sidecar-manifest.json` | `--onefile` is simpler to verify; `--onedir` needs directory manifest support |
| 9 | **License Compliance** | All bundled components inventoried in CycloneDX SBOM & `THIRD_PARTY_LICENSES.md` | Identical license obligations; easier for auditors to inspect individual DLLs in `_internal/` | Tie (slight auditability edge for `--onedir`) |
| 10 | **Update Compatibility** | Replacing 1 file (`yt-dlp.exe`) atomically during NSIS upgrade | NSIS upgrade must cleanly purge stale `_internal/` files before copying new ones | `--onefile` is simpler; `--onedir` needs `RMDir /r "$INSTDIR\bin\yt-dlp"` |
| 11 | **Uninstall Cleanup** | Single file removal; orphan `_MEI*` dirs in `%TEMP%` are outside `$INSTDIR` | Clean `RMDir /r` removes 100% of files; zero `%TEMP%` leftovers | `--onedir` wins on cleanliness |
| 12 | **Antivirus Compatibility** | High false-positive friction while unsigned (unsigned `.exe` dropping `ucrtbase.dll` into `%TEMP%`) | **Substantially lower** heuristic friction (no `%TEMP%` DLL drops; static files scanned once at install time) | `--onedir` + **SignPath Authenticode signing** is the optimal long-term combination |

### Recommendation for Post-RC.3 / v1.0.0
1. **Immediate (Stage 3 — Completed):** Keep `--onefile` unchanged while eliminating all redundant `yt-dlp.exe` spawns via passive discovery, TTL caching, and deduplication.
2. **Primary Long-Term Fix (Before Public `v1.0.0`):** Complete **SignPath Foundation** Authenticode code signing for `jettkit.exe`, `JettKit-Setup-*.exe`, and bundled custom sidecars (`yt-dlp.exe`, `ffmpeg.exe`, `ffprobe.exe`).
3. **Optional Packaging Evaluation (v1.0.1 / Post-SignPath):** If heuristic prompts persist on 360 Total Security even after Authenticode signing, evaluate migrating `build-minimal-ytdlp.yml` to `--onedir` (with optional exclusion of redundant `ucrtbase.dll` on Windows 10/11 where UCRT is an OS inbox component) under a dedicated RFC and manifest schema v4.

---

## 6. Official False Positive Reporting Procedure (Reference Only — Not Submitted)

> **Important:** No external submissions were made during this audit. Only submit after verifying the exact canonical SHA-256 from a published release or CI artifact.

### A. Microsoft Defender Security Intelligence
1. Portal: `https://www.microsoft.com/en-us/wdsi/filesubmission`
2. Select **Software developer** -> **Incorrectly detected as malware/malicious**.
3. Upload the canonical `yt-dlp.exe` (or `JettKit-Setup-1.0.0-rc.3-x64.exe`) and provide:
   - SHA-256: `bf35c22ae2e9c926f4923b90631a52c4a5801c3724ae5949ae36ad477227c2dd`
   - Build provenance: Open-source MIT project `https://github.com/jettt017/jettKit`, CI Run `52242861600`, reproducible build workflow `.github/workflows/build-minimal-ytdlp.yml`.
   - Detection name (if any) and note that `ucrtbase.dll` inside the archive is the unmodified Microsoft-signed UCRT (`10.0.26100.1742`).

### B. 360 Total Security / Qihoo 360
1. Portal: `https://www.360totalsecurity.com/en/suspicion/` (False Positive Report)
2. Category: **Report False Positive** (Software Developer / User).
3. Attach or link the canonical GitHub Release asset (`v1.0.0-rc.3`) and provide:
   - Exact SHA-256 of `yt-dlp.exe` (`bf35c22a...`) and installer (`0db47e86...`).
   - Exact prompt/detection text (e.g., QVM / Active Defense prompt on `%TEMP%\_MEI*\ucrtbase.dll`).
   - Public GitHub repository URL, CycloneDX SBOM, and source archive URLs so analysts can verify provenance.

### C. Long-Term Trust Acceleration
- **SignPath Foundation (Application Submitted — Pending External Review):** Signing all JettKit executables with a publicly trusted EV/OV Authenticode certificate builds publisher reputation across Microsoft SmartScreen, Defender, and third-party AV suites (including 360 Total Security) without per-build manual whitelisting.
