# Release Readiness Checklist — JettKit v1.0.0-rc.2

**Tanggal:** 28 Desember 2026 (WIB · diperbarui pada Phase 7.7.4 Stage 3)  
**Status Rilis:** **Internal Release Candidate (`v1.0.0-rc.2`) — Feature Freeze**  
**Keputusan Go/No-Go:** **GO untuk Internal RC Testing · NO-GO untuk Public Release `v1.0.0`** (menunggu penutupan item *Blocked* di bawah & Code Signing Authenticode).

---

## 1. Identitas Artefak RC & Checksum SHA-256

| Atribut | Nilai Aktual Terverifikasi |
| --- | --- |
| **Versi RC** | `v1.0.0-rc.2` (Published GitHub Pre-release untuk pengujian; tanpa tag `v1.0.0` final & tanpa public release `v1.0.0`) |
| **Path Installer RC** | `D:\jettKit\installer\hybrid\dist\JettKit-Setup-1.0.0-rc.2-x64.exe` *(Published GitHub Pre-release & Website)* |
| **Ukuran Installer** | `82,98 MiB` (`87.015.031` bytes, kompresi LZMA 34,7%) |
| **Installer SHA-256** | `4f6142f9d0e6b6e1a18244eec670e9b6aa479249b744effb57f39ea820a5afb4` |
| **Embedded NSIS Engine SHA-256** | `32828055e548a33c6c9fdef9f571b59a3ec5750fd00d3089343d07f8826ae0dd` |
| **Artefak CI RC.2 Terpisah** | GitHub Actions Run `#52123609822` (`83,25 MiB`, SHA-256 `eab19932be58e31f1099447695630072f853ea21ffd20a140dc9a03dac41fdc4`) — build verifikasi CI `windows-latest` pasca-hardening 7.6, **tidak** menggantikan Published Pre-release `v1.0.0-rc.2` (lihat [docs/SECURITY_AUDIT.md](SECURITY_AUDIT.md)) |
| **Installed Size** | `234,11 MiB` (`16` file termasuk `jettkit.exe`, `Uninstall.exe`, `THIRD_PARTY_LICENSES.md`, `licenses\LICENSE.GPLv3`, `bin\*`) |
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
| **Idle RAM Delta (60s profiling, 5×)** | `-0,76` s.d. `-1,74 MiB` (median `-1,49 MiB`) | Stabil selama 60s *(bukan pengganti soak test 30–60 menit)* | **PASS (60s)** |
| **Idle RAM `rust-main` (`jettkit.exe`)** | `4,87 MiB` Private (`28,62 MiB` WS) | `< 30 MiB` | **PASS** |
| **Idle CPU** (5.0s, 12 logical cores) | `0,13%` | `< 1%` | **PASS** |
| **Orphan Process & Temp `.jettkit-*`** | `0` / `0` | `0` / `0` | **PASS** |

---

## 3. Checklist Kualitas, Keamanan & Dokumentasi

### A. PASSED (Terbukti dengan Eksekusi Nyata)
- [x] **Single Source of Truth Versioning (`version.json` + `scripts/check-version.ps1`)**: seluruh target tersinkronisasi (`1.0.0-rc.2` / `1.0.0.2`), PE `FileVersionInfo` (`jettkit.exe` & `JettKit-Setup-1.0.0-rc.2-x64.exe`), Registry `DisplayVersion=1.0.0-rc.2`, serta About UI di `SettingsView.tsx` membaca versi dinamis tanpa hardcode.
- [x] **Bundling Teks Lengkap `licenses/LICENSE.GPLv3`** (`35.147` bytes): terbundel ke `<install_dir>\licenses\LICENSE.GPLv3` dan terhapus bersih saat uninstall.
- [x] **Full Regression Rust (`cargo test --manifest-path src-tauri/Cargo.toml`)**: `85/85` passed (`0` failed, `1` benchmark opt-in `#[ignore]`).
- [x] **Hybrid Launcher Tests (`cargo test --manifest-path installer/hybrid/launcher/Cargo.toml`)**: `5/5` passed (`0` failed).
- [x] **Rust Clippy (`cargo clippy --all-targets`)**: `0` error.
- [x] **Frontend Production Build (`npm run build`)**: lulus (`3,64s`, `0` error TypeScript/Vite).
- [x] **Release Binary (`cargo build --release --features custom-protocol`)**: lulus (100% offline bundle `dist/`).
- [x] **Hybrid Installer Build & Security Audit (`scripts/build-hybrid-installer.ps1`)**: lulus (`0` URL remote, CSP `default-src 'none'`, `0` simulated timer, SHA-256 payload tertanam).
- [x] **Final Security Review (`assetProtocol`)**: seluruh `allow_directory(..., true)` rekursif dihapus; diganti per-file `allow_file(...)` + direktori cache preview non-rekursif.
- [x] **Dependency Isolation**: terverifikasi mandiri tanpa global `PATH` (`ffmpeg.exe`, `ffprobe.exe`, `yt-dlp.exe`, `pdfium.dll`).
- [x] **Install Unicode+Spasi Drive D, In-Place Upgrade & Clean Uninstall**: lulus penuh pada M7.3.1 (`jettkit.db` utuh saat upgrade & uninstall).
- [x] **9 Dokumen Rilis Lengkap**: `README.md`, `CHANGELOG.md`, `THIRD_PARTY_LICENSES.md`, `PRIVACY.md`, `KNOWN_ISSUES.md`, `docs/INSTALLATION.md`, `docs/TROUBLESHOOTING.md`, `docs/ROLLBACK.md`, `docs/RELEASE_CHECKLIST.md`.

- [x] **Automated Release Compliance Gate & 9 Negative Tests (Phase 7.7.4):** `scripts/check-release-compliance.ps1 -Target public-release` lulus `26/26 PASS` (`COMPLIANT_COMPLETE`) dengan artefak CI nyata Run `52218307406` (Custom Minimal FFmpeg `7.1.3`) + Run `52242861600` (Custom Minimal `yt-dlp.exe` `2026.12.12`, CPython `3.13.17`, OpenSSL `3.5.9` `Apache-2.0`, `0` `mutagen`, `BYTE_FOR_BYTE_REPRODUCIBLE`, Source Archive `5b0a48f1...`, CycloneDX SBOM). Seluruh 9/9 negative test wajib lulus (`test-ytdlp-compliance-gate.ps1` `15/15`, `test-release-compliance-gate.ps1` `15/15`).
- [x] **Hybrid Installer Rebuild (`40,37 MiB`) & Clean-Env Verification Drive D (Phase 7.7.4):** Fresh silent install, upgrade dari versi sebelumnya (mempertahankan `jettkit.db`), Unicode+spasi path (`JettKit Uji Spasi Café 日本語`), stripped-PATH launch & engine status, `15/15` sidecar SHA-256, `LICENSE`/`NOTICE`/`THIRD_PARTY_LICENSES.md`/`9` file `licenses/`, dan uninstall `0` leftover seluruhnya lulus. *(Catatan jujur: host dev & GitHub Actions `windows-latest` BUKAN pengganti clean Windows 10/11 end-user VM.)*

### B. BLOCKED / WAJIB SEBELUM PUBLIC RELEASE `v1.0.0`
- [ ] **Clean Windows 10 x64 VM Test** (tanpa Rust, Node.js, FFmpeg, yt-dlp global — host dev & GitHub Actions `windows-latest` bukan pengganti clean end-user VM).
- [ ] **Clean Windows 11 x64 VM Test** (tanpa Rust, Node.js, FFmpeg, yt-dlp global).
- [ ] **Fallback Installer Test saat WebView2 Runtime Absen**.
- [ ] **Air-Gapped UI Desktop Test** (NIC fisik dimatikan total).
- [ ] **Soak Test 30–60 Menit Penuh** *(profiling 60s idle sudah stabil, namun klaim bebas memory leak jangka panjang hanya boleh diberikan setelah soak test 30–60 menit lulus)*.
- [ ] **Code Signing Authenticode** (SignPath Foundation — formulir siap di `docs/SIGNPATH_APPLICATION.md`, menunggu pengiriman & persetujuan eksternal).
- [ ] **Review Visual Pemilik** (2 tema pada ukuran layar laptop).
- [ ] **Eksekusi Opsi A Remediasi Historis RC.1/RC.2 saat `v1.0.0-rc.3` Terbit** (takedown aset binary lama RC.1/RC.2 + publikasi arsip Corresponding Source FFmpeg minimal & yt-dlp minimal pada `v1.0.0-rc.3`; lihat [`docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md`](RC2_CORRESPONDING_SOURCE_OBLIGATION.md)).
