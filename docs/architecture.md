# Arsitektur JettKit

Rancangan awal mengikuti [bagian 4 project plan](../JettKit_Project_Plan.md). Audit lingkungan lokal dan uji mesin awal dilakukan pada **25 Desember 2026**.

## 1. Prinsip arsitektur inti

- Browser memakai adapter demo. Desktop memakai IPC Tauri v2 untuk menjalankan perintah Rust.
- Rust menjadi sumber kebenaran status tugas, mengelola antrean, validasi hasil, pembatalan, dan riwayat SQLite. UI menerima event progres.
- Alur milestone pertama menguji konversi PNG ke WebP, pencegahan overwrite, pembatalan, dan riwayat persisten setelah restart.

## 2. Audit lingkungan & toolchain Windows (25 Desember 2026)

- **Lingkungan uji**: Windows 11 Pro `10.0.26200` (64-bit), CPU AMD Ryzen 5 PRO 5650U, GPU AMD Radeon(TM) Graphics, RAM 15,31 GB.
- **Tersedia (terverifikasi penuh · [D008](workflows/DECISIONS.md))**:
  - Visual Studio C++ Build Tools `18.13.2` (`D:\VSBuildTools`, MSVC `14.52.37025\bin\Hostx64\x64\link.exe`) & Windows SDK `10.0.26100.0`
  - Rust `1.101.0` (`rustc`, `cargo`, `rustup 1.29.4`, target `x86_64-pc-windows-msvc`) — lulus uji kompilasi native
  - Node.js `v24.16.0` & npm `11.13.0`
  - WebView2 Runtime `159.0.4402.78`
  - Git (`D:\Progams\Git\cmd\git.exe`)
  - FFmpeg & FFprobe (`N-126374-g089a48eb36-20260831`, WinGet `yt-dlp.FFmpeg`)
  - yt-dlp (`2026.08.19`, WinGet `yt-dlp.yt-dlp`)

## 3. Hasil uji mesin & risiko awal (Fase 0)

| Mesin | Versi & sumber | Ukuran binary | Lisensi | Hasil uji nyata | Risiko & catatan |
|---|---|---|---|---|---|
| FFmpeg + FFprobe | `N-126374` (`yt-dlp.FFmpeg`, static) | `ffmpeg.exe` 139,1 MB + `ffprobe.exe` 138,9 MB = **278,0 MB** | GPL v3 | Encode 2 detik 640×360 H.264+AAC (`47.741` B) dalam `517 ms`; inspeksi `ffprobe` valid. | **Risiko ukuran & lisensi**: 278 MB mendekati batas instalasi Standard (<350 MB). Perlu evaluasi build lebih ramping/shared sebelum distribusi (lihat [D005](workflows/DECISIONS.md)). |
| Gambar (PNG→WebP) | Uji awal via FFmpeg `libwebp` (target native: Rust `image` + `webp`) | — (termasuk di binary Rust) | MIT / Apache-2.0 | PNG `879` B → WebP `192` B dalam `212 ms`. | Default `libwebp` FFmpeg menghasilkan `yuv420p` (alpha hilang tanpa `yuva420p`). Implementasi native wajib menjaga alpha RGBA di Rust. |
| Downloader (`yt-dlp`) | `2026.08.19` (WinGet) | `yt-dlp.exe` **17,01 MB** | Unlicense | Ekstraksi metadata `--skip-download` YouTube sukses (`3.452 ms`). | Bergantung pada perubahan platform sumber; uji unduhan nyata & penggabungan stream menyusul di Fase 5. |
| PDF (`lopdf`) | `lopdf 0.34.0` (crates.io, Rust native) | **0,76 MB** (standalone release) | MIT | Create 2 PDF (`2,56 ms`), Merge 5 hal (`3,18 ms`, `1.731` B), Compress (`2,95 ms`), Split 2 hal (`1,65 ms`, `859` B). | Sangat ringan & cepat untuk manipulasi struktur PDF, tetapi belum memiliki rasterizer (PDF→gambar/thumbnail). Evaluasi PDFium untuk render menyusul di Fase 4 (lihat [D006](workflows/DECISIONS.md)). |

## 4. Baseline release Tauri

Diukur pada **25 Desember 2026** menggunakan `cargo build --release --features tauri/custom-protocol` (sudah mem-bundle aset UI Phase 1.5 dari `dist/`):

| Metrik | Hasil aktual | Sasaran awal | Status & catatan |
|---|---|---|---|
| Ukuran binary release (`jettkit.exe`) | **8,35 MB** (`8.758.784` B) | 15–35 MB | **Lolos** (jauh di bawah anggaran Core). |
| Startup (Cold start) | **909 ms** (~0,91 dtk) | <2 detik | **Lolos** (sampai `MainWindowHandle` aktif). |
| Startup (Warm start, 2x) | **108–297 ms** | <2 detik | **Lolos**. |
| RAM idle (15 dtk, 7 proses termasuk WebView2) | **255,44 MB** Private / **421 MB** WS | 60–120 MB | **Di atas target** — dipengaruhi multi-proses WebView2 + efek blur glassmorphism; menjadi fokus profil & mode transparansi rendah di Fase 6. |
