# Release Readiness Checklist — JettKit v1.0.0-rc.1

**Tanggal:** 26 Desember 2026 (WIB)  
**Status Rilis:** **Internal Release Candidate (`v1.0.0-rc.1`) — Feature Freeze**  
**Keputusan Go/No-Go:** **GO untuk Internal RC Testing · NO-GO untuk Public Release `v1.0.0`** (menunggu penutupan item *Blocked* di bawah & Code Signing Authenticode).

---

## 1. Identitas Artefak RC & Checksum SHA-256

| Atribut | Nilai Aktual Terverifikasi |
| --- | --- |
| **Versi RC** | `v1.0.0-rc.1` (Internal Release Candidate, tanpa tag `v1.0.0` & tanpa public GitHub Release) |
| **Path Installer RC** | `D:\jettKit\installer\hybrid\dist\JettKit-Setup-1.0.0-rc.1-x64.exe` |
| **Ukuran Installer** | `82,74 MiB` (`86.760.138` bytes, kompresi LZMA 34,7%) |
| **Installer SHA-256** | `bd59ca3508f79596bdb5a6e25942851aac8f2debd5c7b46a63f914afeb825f6f` |
| **Embedded NSIS Engine SHA-256** | `d7ca8198d8d6bfc95003306533a83faf1dfc311d5db0ca658523421b0ad1e076` |
| **Installed Size** | `234,07 MiB` (`15` file termasuk `jettkit.exe`, `Uninstall.exe`, `THIRD_PARTY_LICENSES.md`, `bin\*`) |
| **Status Code Signing** | Unsigned (Internal RC) |
| **Binary di Git** | `0` file `.exe`/`.dll` di-commit ke repositori Git |

---

## 2. Metrik Performa Aktual (Profiling 5× Terkontrol)

| Metrik | Hasil Aktual | Target / Acuan | Status |
| --- | --- | --- | --- |
| **Cold Start** (instalasi baru Drive D) | `537 ms` | `< 1.500 ms` | **PASS** |
| **Warm Start Median** (Run #2–#5) | `97,0 ms` (`84–109 ms`) | `< 300 ms` | **PASS** |
| **Idle RAM Fresh Median** (7 proses + WebView2, `PrivateMemorySize64`, 5×) | `150,05 MiB` (`149,50–152,48 MiB`) | `≤ 155 MiB` | **PASS** |
| **Idle RAM 60s Median** (7 proses + WebView2, `PrivateMemorySize64`, 5×) | `149,29 MiB` (`148,13–150,99 MiB`) | `≤ 155 MiB` | **PASS** |
| **Memory Leak Delta (60s, 5×)** | `-0,76` s.d. `-1,74 MiB` (median `-1,49 MiB`) | `≤ 0` / stabil | **PASS** |
| **Idle RAM `rust-main` (`jettkit.exe`)** | `4,87 MiB` Private (`28,62 MiB` WS) | `< 30 MiB` | **PASS** |
| **Idle CPU** (5.0s, 12 logical cores) | `0,13%` | `< 1%` | **PASS** |
| **Orphan Process & Temp `.jettkit-*`** | `0` / `0` | `0` / `0` | **PASS** |

---

## 3. Checklist Kualitas, Keamanan & Dokumentasi

### A. PASSED (Terbukti dengan Eksekusi Nyata)
- [x] **Full Regression Rust (`cargo test --manifest-path src-tauri/Cargo.toml`)**: `85/85` passed (`0` failed, `1` benchmark opt-in `#[ignore]`).
- [x] **Hybrid Launcher Tests (`cargo test --manifest-path installer/hybrid/launcher/Cargo.toml`)**: `5/5` passed (`0` failed).
- [x] **Rust Clippy (`cargo clippy --all-targets`)**: `0` error.
- [x] **Frontend Production Build (`npm run build`)**: lulus (`3,15s`, `0` error TypeScript/Vite).
- [x] **Release Binary (`cargo build --release --features custom-protocol`)**: lulus (100% offline bundle `dist/`).
- [x] **Hybrid Installer Build & Security Audit (`scripts/build-hybrid-installer.ps1`)**: lulus (`0` URL remote, CSP `default-src 'none'`, `0` simulated timer, SHA-256 payload tertanam).
- [x] **Final Security Review (`assetProtocol`)**: seluruh `allow_directory(..., true)` rekursif dihapus; diganti per-file `allow_file(...)` + direktori cache preview non-rekursif.
- [x] **Dependency Isolation**: terverifikasi mandiri tanpa global `PATH` (`ffmpeg.exe`, `ffprobe.exe`, `yt-dlp.exe`, `pdfium.dll`).
- [x] **Install Unicode+Spasi Drive D, In-Place Upgrade & Clean Uninstall**: lulus penuh pada M7.3.1 (`jettkit.db` utuh saat upgrade & uninstall).
- [x] **9 Dokumen Rilis Lengkap**: `README.md`, `CHANGELOG.md`, `THIRD_PARTY_LICENSES.md`, `PRIVACY.md`, `KNOWN_ISSUES.md`, `docs/INSTALLATION.md`, `docs/TROUBLESHOOTING.md`, `docs/ROLLBACK.md`, `docs/RELEASE_CHECKLIST.md`.

### B. BLOCKED / WAJIB SEBELUM PUBLIC RELEASE `v1.0.0`
- [ ] **Clean Windows 10 x64 VM Test** (tanpa Rust, Node.js, FFmpeg, yt-dlp global).
- [ ] **Clean Windows 11 x64 VM Test** (tanpa Rust, Node.js, FFmpeg, yt-dlp global).
- [ ] **Fallback Installer Test saat WebView2 Runtime Absen**.
- [ ] **Air-Gapped UI Desktop Test** (NIC fisik dimatikan total).
- [ ] **Soak Test 30–60 Menit Penuh**.
- [ ] **Code Signing Authenticode** (OV/EV) pada `jettkit.exe` & `JettKit-Setup-1.0.0-x64.exe`.
- [ ] **Review Visual Pemilik** (2 tema pada ukuran layar laptop).
- [ ] **Bundling File `LICENSE.GPLv3` Penuh** di paket installer publik untuk kepatuhan redistribusi FFmpeg GPL v3.
