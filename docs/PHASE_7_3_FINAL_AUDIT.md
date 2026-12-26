# Phase 7.3 & 7.3.1 Final Audit — Hybrid Installer & Application Reliability

**Tanggal audit:** 26 Desember 2026 (WIB)  
**Cakupan:** Fase 7 Milestone 7.3 + 7.3.1 (Bagian 1 & Bagian 2) — Build & Verifikasi `JettKit-Setup-1.0.0-x64.exe`, Native Media Preview/Playback (`assetProtocol` + Rust Image Preview), Reliabilitas Installer & Aplikasi, Metrik Performa Nyata, dan Kesiapan Internal Testing.  
**Status rilis:** **Internal Testing Ready — BELUM Public Release** (Phase 7.4 belum dimulai; pengujian clean VM Windows 10/11 & WebView2-absent masih Blocked).

---

## 1. Artefak Build & Checksum SHA-256 Terbaru

| Artefak | Ukuran Eksak | Ukuran (MiB) | SHA-256 |
| --- | ---: | ---: | --- |
| `installer/hybrid/dist/JettKit-Setup-1.0.0-x64.exe` | `86,759,864` B | `82.74 MiB` | `3812fb4ffc194772aec762a6b1ed3a24658fa2d7d0f79344e338a9312af2065f` |
| `JettKit-Engine.exe` (NSIS LZMA embedded) | `85,416,800` B | `81.46 MiB` | `835319ed4b207f4a358051d4004569e2a18c50746cd6229ef54e45d05f5473c9` |
| `src-tauri/target/release/jettkit.exe` | `16,731,648` B | `15.96 MiB` | _(dibundle di dalam NSIS Engine)_ |
| `jettkit-setup-launcher.exe` (Rust WebView2) | `1,342,976` B | `1.28 MiB` | _(host binary untuk overlay engine)_ |
| Installed footprint (`D:\jettkit-uji-spasi Café`) | `245,443,160` B (15 file) | `234.07 MiB` | Terverifikasi `jettkit.exe`, `Uninstall.exe`, `THIRD_PARTY_LICENSES.md`, `bin\ffmpeg.exe`, `bin\ffprobe.exe`, `bin\pdfium.dll`, `bin\yt-dlp.exe` |

> **Catatan keamanan Git:** 0 binary installer/sidecar (`.exe`/`.dll`) di-commit ke repositori Git.

---

## 2. Metrik Performa Nyata & Perbandingan

Pengukuran dilakukan langsung pada hasil instalasi nyata `D:\jettkit-uji-spasi Café\jettkit.exe` (5× run berturut-turut; Run #1 sebagai Cold Start, Run #2–#5 sebagai Warm Start; idle settling 6 detik + sampling CPU 5 detik pada 12 logical cores).

| Metrik | Baseline Fase 6 (M6.4) | Fase 7.3 (26 Des 2026) | Fase 7.3.1 Final (Saat Ini) | Delta / Catatan |
| --- | --- | --- | --- | --- |
| Ukuran `jettkit.exe` | `14.83 MiB` | `15.89 MiB` | `15.96 MiB` | `+1.13 MiB` vs M6.4 (efek bundling `custom-protocol` offline `dist/` + `assetProtocol` + Rust Image Preview) |
| Ukuran `JettKit-Setup-1.0.0-x64.exe` | — | `82.74 MiB` | `82.74 MiB` | Stabil (`86,759,864` B, kompresi LZMA 34.7%) |
| Installed Size | — | `234.01 MiB` | `234.07 MiB` | `+0.06 MiB` (15 file termasuk sidecar FFmpeg shared-DLL, PDFium, yt-dlp) |
| Cold Start (Run #1) | `172 ms` (dev release) | — | `537 ms` | Instalasi baru di drive D (`D:\jettkit-uji-spasi Café\jettkit.exe`) |
| Warm Start Median (Run #2–#5) | `124 ms` | — | `97.0 ms` (`108, 86, 109, 84 ms`) | **Lebih cepat `-27 ms` (`-21.8%`)** |
| Idle RAM Main (`jettkit.exe` Private) | `4.91 MiB` | — | `5.58 MiB` | `+0.67 MiB` (sangat ringan) |
| Idle RAM Main (`jettkit.exe` WorkingSet) | `27.3 MiB` (M4.5) | — | `28.62 MiB` | Stabil |
| Idle RAM Total (7 proses + WebView2) Private | `151.23 MiB` | — | `226.92 MiB` | **Naik `+75.69 MiB`** (overhead WebView2 runtime `v159.0.4402.78` + `custom-protocol`/`assetProtocol`) |
| Idle RAM Total (7 proses + WebView2) WorkingSet | `342.64 MiB` | — | `394.40 MiB` | `+51.76 MiB` (termasuk shared DLL WebView2) |
| Idle CPU (5.0s, 12 cores) | `0.25%` | — | `0.13%` | **Lebih rendah `-48%`** |
| Orphan Processes / Temp `.jettkit-*` | `0` / `0` | `0` / `0` | `0` / `0` | Bersih setelah exit & uninstall |

---

## 3. Checklist Verifikasi Terpisah (Passed / Failed / Skipped / Blocked)

### A. PASSED (Terbukti dengan Eksekusi Nyata)

- [x] **Frontend Production Build (`npm run build`)**: Lulus `tsc --noEmit && vite build` (`3.02s` / `3.39s`), 0 error TypeScript/Vite.
- [x] **Rust Main Test Suite (`cargo test --manifest-path src-tauri/Cargo.toml`)**: **85/85 passed**, 0 failed (unit tests + seluruh integration tests Fase 2–7.3.1: Image Studio + real Rust preview cache, FFmpeg/FFprobe, Video Studio & Merge, Audio Studio, PDF Studio & Queue, Downloader M5.1/M5.2/Queue/Recovery, Settings/Concurrency, Phase 6 Resilience).
- [x] **Rust Hybrid Launcher Test Suite (`cargo test --manifest-path installer/hybrid/launcher/Cargo.toml`)**: **5/5 passed**, 0 failed (argumen NSIS `/D=` terakhir, validasi path Drive D & anti-injection, strict IPC allowlist, SHA-256 payload integrity, embedded overlay extraction).
- [x] **Rust Clippy (`cargo clippy --all-targets`)**: Lulus dengan **0 error** pada `src-tauri` dan `installer/hybrid/launcher`.
- [x] **Rebuild Hybrid Installer (`scripts/build-hybrid-installer.ps1`)**: Lulus penuh; Security Audit offline UI (`0` URL remote, CSP ketat, `0` simulated timer), `jettkit.exe` `--features custom-protocol`, NSIS LZMA, dan penggabungan single-file `JettKit-Setup-1.0.0-x64.exe` (`82.74 MiB`).
- [x] **Instalasi di Drive D dengan Unicode Path & Spasi (`D:\jettkit-uji-spasi Café`)**: Silent install `/S /D=D:\jettkit-uji-spasi Café` menghasilkan `ExitCode: 0`, 15 file (`234.07 MiB`), seluruh binary & sidecar lengkap, aplikasi berjalan normal (`window=True` pada 5/5 run).
- [x] **Uji Upgrade (In-Place Re-Install) dengan Existing Settings & History**: Re-install di atas `D:\jettkit-uji-spasi Café` menghasilkan `ExitCode: 0`; `%APPDATA%\com.jettt.jettkit\jettkit.db` (`61,440` B) tetap utuh 100%.
- [x] **Uji Uninstall Bersih Tanpa Menghapus Data Pengguna**: `Uninstall.exe /S` menghasilkan `ExitCode: 0`; `jettkit.exe`, `bin\`, dan folder instalasi `D:\jettkit-uji-spasi Café` terhapus bersih (`False`), sementara `%APPDATA%\com.jettt.jettkit` dan `jettkit.db` (`61,440` B) tetap utuh (`True`).
- [x] **Fitur Lokal Tanpa Internet (Engine-Level Offline Verification)**: Seluruh engine lokal (Image WebP/JPEG/PNG + real Rust preview, Video compress/convert/trim/merge/extract, Audio convert/compress/trim/merge, PDF merge/split/reorder/rotate/compress/images_to_pdf/pdf_to_images) terverifikasi lulus 100% lokal melalui `cargo test` (85/85) tanpa akses jaringan eksternal.
- [x] **Cek Orphan Process & Temp Files**: `0` orphan process (`jettkit`, `ffmpeg`, `ffprobe`, `yt-dlp`) setelah exit/cancel/uninstall dan `0` file sisa `.jettkit-*` di `%TEMP%`.

### B. FAILED

- [ ] **Idle RAM Total (`PrivateMemorySize64`) vs Target Awal Fase 6 (`≤ 155 MiB`)**: Tercatat `226.92 MiB` (7 proses, didominasi child WebView2 runtime `v159.0.4402.78`), meski `jettkit.exe` main process sendiri hanya `5.58 MiB`. Dicatat jujur sebagai regresi metrik RAM total WebView2 untuk evaluasi optimasi sebelum rilis publik.

### C. SKIPPED

- [ ] **`phase3_benchmark::benchmark_phase3_media_engines` (`#[ignore]`)**: Sengaja dilewati pada `cargo test` default (benchmark berat opt-in yang sudah diaudit pada Fase 3.5).
- [ ] **Clippy Style Warnings Cleanup**: 18 style warnings di `src-tauri` (mis. `derivable_impls`, `too_many_arguments`, `let_unit_value`) dan 1 warning di launcher (`bool_assert_comparison`) tidak diubah pada sesi audit ini karena 0 error dan di luar cakupan perubahan fungsional.

### D. BLOCKED (Membutuhkan Lingkungan Terpisah yang Tidak Tersedia di Mesin Ini)

- [ ] **Clean Windows 10 x64 VM (tanpa Rust, Node.js, FFmpeg, yt-dlp global)**: Blocked — tidak tersedia VM Windows 10 bersih pada mesin ini.
- [ ] **Clean Windows 11 x64 VM (tanpa Rust, Node.js, FFmpeg, yt-dlp global)**: Blocked — tidak tersedia VM Windows 11 bersih pada mesin ini.
- [ ] **Uji Fallback Installer saat WebView2 Runtime Tidak Terpasang**: Blocked — mesin host memiliki WebView2 Runtime terpasang (`v159.0.4402.78`) dan tidak dapat dicopot untuk uji fallback NSIS native murni.
- [ ] **Uji Air-Gapped Penuh (NIC Fisik Dimatikan di UI Desktop)**: Blocked — mematikan NIC mesin host akan memutus sesi agent/Orca; verifikasi offline dilakukan pada level engine lokal & bundle `custom-protocol`.
- [ ] **Soak Test 30–60 Menit Penuh (Memory Leak Jangka Panjang)**: Blocked — di luar batas durasi sesi otomatis ini; baru terverifikasi pada siklus pendek (5× launch + cancel + batch integration tests, `0` orphan / `0` temp).

---

## 4. Known Issues & Catatan Sebelum Phase 7.4

1. **Idle RAM Total WebView2 (`226.92 MiB` Private)**: Naik dari `151.23 MiB` (M6.4) akibat overhead runtime WebView2 `v159` + `custom-protocol`/`assetProtocol`. Perlu dipantau di mesin bersih Windows 10/11.
2. **Code Signing belum diterapkan**: `JettKit-Setup-1.0.0-x64.exe` belum ditandatangani (SmartScreen akan menampilkan peringatan pada rilis publik hingga sertifikat code signing tersedia di Phase 7.4).
3. **19 Clippy Style Warnings**: Tidak berdampak pada runtime, dapat dibersihkan sebelum tag `v1.0.0`.
4. **Sisa file instalasi lama di root repo**: Di working tree lokal terdeteksi file untracked `jettkit.exe`, `Uninstall.exe`, `THIRD_PARTY_LICENSES.md`, dan `bin/` (tidak di-track Git dan tidak di-commit). Pemilik dapat membersihkannya bila tidak lagi diperlukan.
