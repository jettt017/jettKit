# Phase 7.7.3 Final Audit — Custom Minimal FFmpeg, Full Regression & RC.3 Readiness

**Tanggal Audit:** 28 Desember 2026 (WIB)  
**Baseline:** `v1.0.0-rc.2` (tetap, tanpa bump versi, tanpa mengubah metadata publik RC.2)  
**Cakupan:** Milestone 7.7.3.5 (Integrasi Sidecar, Installer & Benchmark) dan Milestone 7.7.3.6 (Full Regression Testing, Defender Scan, Live CI Windows & Final Audit)

---

## 1. Ringkasan Status Jujur (`PASSED` / `FAILED` / `BLOCKED`)

| Kategori Pengujian / Audit | Status | Ringkasan Bukti Aktual |
| --- | --- | --- |
| **Custom Minimal FFmpeg Provenance & Gate** | **`PASSED`** | Run [`52218307406`](https://github.com/jettt017/jettKit/actions/runs/52218307406): `JettKit-FFmpeg-Minimal-win64-gpl.zip` (`16,89 MiB`, SHA-256 `501dc49c...`) & `Corresponding-Source` (`47,97 MiB`, SHA-256 `d2ab7d1a...`) cocok 100%; `verify-corresponding-source.ps1 -Mode minimal -FailOnBlockedCompliance` lulus **`COMPLIANT_COMPLETE`** (`0` failures); `test-corresponding-source-gate.ps1` lulus **`10/10`**. |
| **Sidecar Staging & Strict SHA-256 (`15/15`)** | **`PASSED`** | `scripts/prepare-sidecars.ps1` + `scripts/security-verify.ps1` memverifikasi **15/15** sidecar (`13` FFmpeg minimal + `pdfium.dll` + `yt-dlp.exe`), `0` DLL sisa profil lama, eksekusi terisolasi `PATH=""` lulus untuk `ffmpeg.exe` & `ffprobe.exe`. |
| **Hybrid Installer Build & Benchmark** | **`PASSED`** | Installer lokal **`38,78 MiB`** (`-53,27%` vs `82,98 MiB`, target `< 70 MiB`), installed footprint **`84,77 MiB`** (`-63,78%` vs `234,07 MiB`), silent install Unicode+spasi Drive D (`7,53s`) & uninstall bersih (`leftover=False`). |
| **Rust Regression & Clippy (dengan Minimal FFmpeg)** | **`PASSED`** | `cargo clippy --all-targets` (`src-tauri` & `launcher`): **`0` error**; `cargo test`: **`96 passed`** (`90` `src-tauri` + `6` `launcher`), **`0 failed`**, `6` opt-in `#[ignore]`. Mencakup video merge, audio, cancel/retry, Unicode/longpath, disk space guard, corrupt input, missing DLL, dan downloader recovery. |
| **Matriks Fungsional Stripped-PATH (Video/Audio/DL)** | **`PASSED`** | **`20/20`** lulus pada binary terinstal (`PATH = C:\Windows\System32;C:\Windows`) — lihat §2. |
| **Frontend, Website, Version & Release Metadata** | **`PASSED`** | `npm run build` (root `3,27s`, website `1,58s`), `npm audit` (root `174` pkg `0` vuln, website `224` pkg `0` vuln), `npm run check:version` PASS, `npm run check:release-metadata` **100% PASS** (metadata RC.2 terpublikasi tidak berubah). |
| **Microsoft Defender Scan & `cargo audit` (Host Dev Lokal)** | **`BLOCKED` (Lokal) → Diverifikasi di CI** | Di host dev lokal, service `WinDefend` berstatus `Stopped` (`hr=0x80004005`) dan `cargo-audit` tidak terpasang lokal. Keduanya diverifikasi penuh (fail-closed `-RequireDefender`) pada live GitHub Actions `ci-windows.yml` (`windows-latest`). |
| **Clean VM Windows 10/11 (WebView2 absent & air-gapped) + Soak Test 30–60m** | **`BLOCKED`** | Memerlukan VM Windows bersih tanpa dev toolchain (tetap terbuka sebelum public `v1.0.0`). |
| **Kepatuhan Distribusi Publik `yt-dlp.exe` (`2026.08.19`)** | **`BLOCKED` (Pre-v1.0.0)** | Koreksi audit M7.7.3.4: binary PyInstaller `win_exe` membundel `mutagen 1.48.1` (`GPL-2.0-or-later`), `CPython 3.10.11`, `OpenSSL 1.1.1t`, `certifi` (`MPL-2.0`). Wajib diselesaikan sebelum rilis publik `v1.0.0`. |
| **SignPath Foundation Authenticode Signing** | **`PENDING EXTERNAL APPROVAL`** | Formulir [`docs/SIGNPATH_APPLICATION.md`](SIGNPATH_APPLICATION.md) siap dikirim pemilik; installer tetap unsigned hingga persetujuan resmi. |

**Total `FAILED`:** **`0`**.

---

## 2. Matriks Kompatibilitas Fungsional (Custom Minimal FFmpeg `7.1.3`, Stripped-PATH)

| # | Skenario Uji | Metode Verifikasi | Status |
| --- | --- | --- | --- |
| 1 | Video H.264 MP4 (`libx264` + `aac`) | Binary terinstal + `ffprobe` | **PASSED** (`1.106,3 ms`) |
| 2 | Video H.265 MKV (`libx265` + `aac`) | Binary terinstal + `ffprobe` | **PASSED** (`2.520,5 ms`) |
| 3 | Video WebM VP9 + Opus (`libvpx-vp9` + `libopus`) | Binary terinstal + `ffprobe` | **PASSED** (`1.785,3 ms`) |
| 4 | Video MOV Container (`libx264` + `aac`) | Binary terinstal + `ffprobe` | **PASSED** (`638,2 ms`) |
| 5 | Video Target MB Compression | Binary terinstal (`392,1 KiB`) + `video_compress_target_size_accuracy` | **PASSED** (`938,0 ms`) |
| 6 | Video Trim (`-ss`/`-to`) | Binary terinstal + `video_convert_trim_and_extract_audio` | **PASSED** (`651,2 ms`) |
| 7 | Video Merge Resolusi Campuran + Silent (`setsar=1` + `anullsrc`) | Binary terinstal (`1.701,6 ms`) + `video_merge_integration` (`5/5`) | **PASSED** |
| 8 | Audio MP3 (`libmp3lame`) | Binary terinstal + `ffprobe` | **PASSED** (`266,5 ms`) |
| 9 | Audio WAV (`pcm_s16le`) | Binary terinstal + `ffprobe` | **PASSED** (`227,6 ms`) |
| 10 | Audio AAC (`.aac`) | Binary terinstal + `ffprobe` | **PASSED** (`415,8 ms`) |
| 11 | Audio M4A (`aac`) | Binary terinstal + `ffprobe` | **PASSED** (`346,8 ms`) |
| 12 | Audio FLAC (`flac`) | Binary terinstal + `ffprobe` | **PASSED** (`127,7 ms`) |
| 13 | Audio OGG Vorbis (`libvorbis`) | Binary terinstal + `ffprobe` | **PASSED** (`221,2 ms`) |
| 14 | Audio OGG Opus (`libopus`) | Binary terinstal + `ffprobe` | **PASSED** (`164,4 ms`) |
| 15 | Audio Loudnorm Normalization (`loudnorm`) | Binary terinstal + `ffprobe` | **PASSED** (`251,8 ms`) |
| 16 | Downloader V+A Mux (`-c copy -movflags +faststart`) | Binary terinstal (`131,2 ms`) + `phase6_resilience` E2E retry | **PASSED** |
| 17 | HW Accel Probe (`h264_nvenc`/`qsv`/`amf`) + CPU Fallback | Binary terinstal (`CPU_FALLBACK_TRIGGERED` → `libx264` `365,3 ms`) | **PASSED** |
| 18 | Cancel & Retry Bersih (0 orphan, 0 temp) | `video_cancel_leaves_no_temp_files` + `phase6_resilience` | **PASSED** |
| 19 | Path Unicode & Spasi (`Café 日本語`) | Silent install Drive D + encode (`556,4 ms`) + `phase6_resilience` | **PASSED** |
| 20 | Missing DLL (`0xC0000135`), Corrupt Input & Disk Space Guard | Binary terinstal (`exit=-1073741515` & `-1094995529`) + `phase7_5_hotfix_regression` + `phase6_resilience` | **PASSED** |

---

## 3. Status Kepatuhan Lisensi per Dependensi (Jujur & Terpisah)

| Komponen | Versi / Sumber | Lisensi Aktual | Status Kepatuhan Distribusi Publik |
| --- | --- | --- | --- |
| **JettKit Original Code** | `v1.0.0-rc.2` (repo publik) | `MIT` (`LICENSE`) | **`READY`** |
| **FFmpeg Custom Minimal (Default baru / RC.3+)** | `7.1.3` (`Run 52218307406`, 13 file) | `GPL-3.0-only` (`--disable-nonfree`) | **`COMPLIANT_COMPLETE`** — Corresponding Source (`47,97 MiB`, `d2ab7d1a...`) lulus gate fail-closed 13/13 sumber & lisensi. |
| **FFmpeg BtbN Legacy (Historical RC.2)** | `N-130772-g8f210b5753-20261225` (9 file) | `GPL-3.0-only` (~70 lib eksternal) | **`HISTORICAL RC.2 OBLIGATION` (Terpisah)** — Tetap berstatus `BLOCKED` untuk rilis publik stabil; dipertahankan hanya sebagai profil rollback `-FfmpegProfile btbn`. |
| **PDFium (`pdfium.dll`)** | `chromium/8230` (`bblanchon/pdfium-binaries`) | `Apache-2.0 AND BSD-3-Clause` | **`READY`** (atribusi di `NOTICE` & `THIRD_PARTY_LICENSES.md`). |
| **`yt-dlp.exe`** | `2026.08.19` (`yt-dlp/yt-dlp` `win_exe`) | Komposit PyInstaller (`Unlicense` + `mutagen 1.48.1` `GPL-2.0+`, `CPython 3.10.11` `PSF-2.0`, `OpenSSL 1.1.1t`, `certifi` `MPL-2.0`) | **`BLOCKED / ACTION REQUIRED`** — Tidak boleh diperlakukan sebagai Unlicense murni sebelum rilis publik `v1.0.0` (opsi: arsip Corresponding Source `mutagen` + notice lengkap, atau migrasi ke on-demand Engine Manager). |
| **Rust Crates (`src-tauri` & `launcher`)** | `291` + `93` crate win64 | Permisif + `5` transitif `MPL-2.0` tak termodifikasi (`0` GPL/LGPL/AGPL) | **`READY`** |
| **npm Packages (root & `website/`)** | `174` + `224` paket | Runtime permisif (`MIT`/`ISC`/`Apache-2.0`), `0` vuln | **`READY`** |

---

## 4. SignPath Foundation Readiness & Rekomendasi RC.3

1. **SignPath Foundation:** Prasyarat teknis repositori, CI least-privilege + SHA-pinning, kebijakan signing (`CODE_SIGNING_POLICY.md`), dan kepatuhan GPLv3 FFmpeg untuk build baru kini telah siap. Tindakan tersisa berada di pihak pemilik: melengkapi email kontak pada [`docs/SIGNPATH_APPLICATION.md`](SIGNPATH_APPLICATION.md), mengirim pengajuan manual di `https://signpath.org/apply`, serta mengaktifkan *Dependency Graph* & *Dependabot alerts* di GitHub Settings.
2. **Rekomendasi `v1.0.0-rc.3` (Pre-release CI-Only Canonical):**
   - **SIAP UNTUK RC.3 INTERNAL/PRE-RELEASE** begitu live CI `ci-windows.yml` lulus hijau penuh (`15/15` sidecar SHA-256 + `cargo audit` + Defender clean pada `jettkit.exe`, `ffmpeg.exe`, `ffprobe.exe`, dan installer `~39 MiB`).
   - Pada `v1.0.0-rc.3`, publikasikan installer kanonis hasil CI **berdampingan** dengan arsip `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz` + `.sha256` pada halaman GitHub Release yang sama.
3. **Blocker Tersisa Sebelum Public Stable `v1.0.0`:**
   - Menyelesaikan kepatuhan distribusi `yt-dlp.exe` (`mutagen` GPL-2.0+ & OpenSSL/CPython notices, atau unduhan on-demand).
   - Uji clean VM Windows 10/11 x64 (WebView2 tersedia & absen, air-gapped offline) + soak test 30–60 menit.
   - Persetujuan sertifikat Authenticode SignPath Foundation & review visual pemilik.
