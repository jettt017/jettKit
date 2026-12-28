# Release Readiness Checklist — JettKit v1.0.0-rc.4

**Tanggal:** 28 Desember 2026 (WIB · diperbarui pada Phase 7.12 Stage 2)  
**Status Rilis:** **Published GitHub Pre-release (`v1.0.0-rc.4`) — CI-Only Canonical, Unsigned**  
**Keputusan Go/No-Go:** **GO untuk Public Pre-release Testing (`v1.0.0-rc.4`) · NO-GO untuk Public Stable `v1.0.0`** (menunggu penutupan item *Blocked* di bawah & strategi Code Signing Authenticode pasca-keputusan SignPath 28 Des 2026).

---

## 1. Identitas Artefak RC & Checksum SHA-256

| Atribut | Nilai Aktual Terverifikasi |
| --- | --- |
| **Versi RC** | `v1.0.0-rc.4` (Published GitHub Pre-release kanonik dari CI Run `#52297846695`; tanpa tag `v1.0.0` final & tanpa public stable release `v1.0.0`; `v1.0.0-rc.3` dipertahankan utuh sebagai rollback release) |
| **Nama Installer RC** | `JettKit-Setup-1.0.0-rc.4-x64.exe` *(Sumber Tunggal Kanonik: GitHub Actions CI Run `#52297846695`, GitHub Pre-release & Website)* |
| **Ukuran Installer** | `40,55 MiB` (`42.516.649` bytes) |
| **Installer SHA-256** | `2d8bda439578eeef5faaf7f53374d3cd9a5bb3f225de1d238ab66537d6ca7fb4` |
| **Installed Size** | `87,16 MiB` (`91.395.101` bytes; `15/15` sidecar SHA-256 cocok + `jettkit.exe`, `Uninstall.exe`, `LICENSE`, `NOTICE`, `THIRD_PARTY_LICENSES.md`, `9` file `licenses\`) |
| **Arsip Kepatuhan Terlampir di RC.4** | `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz` (`d2ab7d1a...`), `JettKit-ytdlp-Minimal-Source-Archive.tar.gz` (`5b0a48f1...`), `JettKit-ytdlp-Minimal-1.0.0-rc.4-sbom.cdx.json` (`94e96935...`), `JettKit-Third-Party-Licenses-1.0.0-rc.4.zip` (`8796c3c7...`), `SHA256SUMS.txt` |
| **Status Code Signing** | Unsigned (Pre-release) |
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

- [x] **Remediasi Historis RC.1/RC.2 (Opsi A — Phase 7.8 Stage 2):** Aset `.exe` lama pada `v1.0.0-rc.1` dan `v1.0.0-rc.2` telah dihapus setelah `v1.0.0-rc.3` terverifikasi SHA-256; tag, source code, `.sha256`, dan release notes dengan banner *Superseded* tetap dipertahankan (lihat [`docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md`](RC2_CORRESPONDING_SOURCE_OBLIGATION.md)).
- [x] **Upgrade Matrix RC.2 → RC.3 & RC.1 → RC.3 (Phase 7.8 Stage 1):** Terverifikasi `PASS` dengan `0` legacy BtbN DLL tersisa, `15/15` sidecar SHA-256 cocok, `jettkit.db` & preferensi utuh, dan uninstall `0` leftover.
- [x] **Phase 7.10 Media Preview, Timeline, UX & AV Lifecycle Hardening (`OWNER CONFIRMED`):** Shared Media Thumbnail Service (`MEDIA_THUMBNAIL_SERVICE.md`), Video Filmstrip & Audio Waveform Canvas (`MEDIA_TIMELINE_ARCHITECTURE.md`), History/Queue real previews & `Cancelled` status fix, Instagram no-cookie audit (`INSTAGRAM_MEDIA_SUPPORT.md`), 100% English UX, passive `yt-dlp.exe` discovery (`ANTIVIRUS_COMPATIBILITY_AUDIT.md`), stress benchmark `phase7_10_benchmark.rs`, serta konfirmasi pengujian manual pemilik (`OWNER CONFIRMED`).
- [x] **Phase 7.12 Canonical `v1.0.0-rc.4` Release, Upgrade Matrix RC.3→RC.4, GitHub Issue Forms & Public Testing Guide:** CI Run `#52297846695` (`4/4` jobs, `40,55 MiB`, SHA-256 `2d8bda43...`), compliance gate `26/26 PASS`, fresh install & upgrade RC.3→RC.4 & clean uninstall `PASS`, GitHub Pre-release `v1.0.0-rc.4` (6 aset terverifikasi 100% SHA-256), `v1.0.0-rc.3` rollback utuh, `.github/ISSUE_TEMPLATE/`, `website/` sync, `docs/PUBLIC_TESTING_GUIDE.md`, dan `docs/PHASE_7_12_FINAL_AUDIT.md`.

### B. BLOCKED / WAJIB SEBELUM PUBLIC RELEASE `v1.0.0`
- [ ] **Clean Windows 10 x64 VM Test** (tanpa Rust, Node.js, FFmpeg, yt-dlp global — host dev & GitHub Actions `windows-latest` bukan pengganti clean end-user VM).
- [ ] **Clean Windows 11 x64 VM Test** (tanpa Rust, Node.js, FFmpeg, yt-dlp global).
- [ ] **Fallback Installer Test saat WebView2 Runtime Absen**.
- [ ] **Air-Gapped UI Desktop Test** (NIC fisik dimatikan total).
- [ ] **Soak Test 30–60 Menit Penuh** *(profiling 60s idle sudah stabil, namun klaim bebas memory leak jangka panjang hanya boleh diberikan setelah soak test 30–60 menit lulus)*.
- [ ] **Code Signing Authenticode (SignPath Foundation — `APPLICATION DECLINED` 28 Des 2026):** Pengajuan awal ditolak karena *Insufficient public reputation and community visibility*; SignPath mengizinkan pengajuan ulang setelah adopsi/bintang/komunitas berkembang. Pipeline opsional (`scripts/sign-artifact.ps1`) dipertahankan, tanpa layanan berbayar, tanpa pengajuan ulang sekarang.
- [ ] **Review Visual Pemilik** (2 tema pada ukuran layar laptop + review 8 screenshot AFTER Phase 7.10 di `docs/phase-7-10-screenshots/`).
