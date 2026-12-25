# Arsitektur JettKit

Rancangan awal mengikuti [bagian 4 project plan](../JettKit_Project_Plan.md). Audit lingkungan lokal dan uji mesin awal dilakukan pada **25 Desember 2026**.

## 1. Prinsip arsitektur inti

- Browser memakai adapter demo. Desktop memakai IPC Tauri v2 untuk menjalankan perintah Rust.
- Rust menjadi sumber kebenaran status tugas, mengelola antrean, validasi hasil, pembatalan, dan riwayat SQLite. UI menerima event progres.
- Alur milestone pertama menguji konversi PNG ke WebP, pencegahan overwrite, pembatalan, dan riwayat persisten setelah restart.

## 2. Audit lingkungan & toolchain Windows (25 Desember 2026)

- **Lingkungan uji**: Windows 11 Pro `10.0.26200` (64-bit), CPU AMD Ryzen 5 PRO 5650U, GPU AMD Radeon(TM) Graphics, RAM 15,31 GB.
- **Tersedia**:
  - Rust `1.101.0` (`rustc`, `cargo`, `rustup 1.29.4`, target `x86_64-pc-windows-msvc`)
  - Node.js `v24.16.0` & npm `11.13.0`
  - WebView2 Runtime `159.0.4402.78`
  - Git (`D:\Progams\Git\cmd\git.exe`)
  - FFmpeg & FFprobe (`N-126374-g089a48eb36-20260831`, WinGet `yt-dlp.FFmpeg`)
  - yt-dlp (`2026.08.19`, WinGet `yt-dlp.yt-dlp`)
- **Ditunda sementara (pending MSVC · [D007](workflows/DECISIONS.md))**:
  - Visual Studio C++ Build Tools (MSVC `link.exe` & Windows SDK) ditunda oleh pemilik karena keterbatasan storage perangkat.
  - Skeleton proyek Tauri v2 + Rust telah disiapkan di `src-tauri/` dan frontend memakai pemisahan adapter `src/services/demoAdapter.ts` (browser) vs `src/services/tauriAdapter.ts` (stub native) agar siap dikompilasi begitu MSVC terpasang.

## 3. Hasil uji mesin & risiko awal (Fase 0)

| Mesin | Versi & sumber | Ukuran binary | Lisensi | Hasil uji nyata | Risiko & catatan |
|---|---|---|---|---|---|
| FFmpeg + FFprobe | `N-126374` (`yt-dlp.FFmpeg`, static) | `ffmpeg.exe` 139,1 MB + `ffprobe.exe` 138,9 MB = **278,0 MB** | GPL v3 | Encode 2 detik 640×360 H.264+AAC (`47.741` B) dalam `517 ms`; inspeksi `ffprobe` valid. | **Risiko ukuran & lisensi**: 278 MB mendekati batas instalasi Standard (<350 MB). Perlu evaluasi build lebih ramping/shared sebelum distribusi (lihat [D005](workflows/DECISIONS.md)). |
| Gambar (PNG→WebP) | Uji awal via FFmpeg `libwebp` (target native: Rust `image` + `webp`) | — (termasuk di binary Rust) | MIT / Apache-2.0 | PNG `879` B → WebP `192` B dalam `212 ms`. | Default `libwebp` FFmpeg menghasilkan `yuv420p` (alpha hilang tanpa `yuva420p`). Implementasi native wajib menjaga alpha RGBA di Rust. |
| Downloader (`yt-dlp`) | `2026.08.19` (WinGet) | `yt-dlp.exe` **17,01 MB** | Unlicense | Ekstraksi metadata `--skip-download` YouTube sukses (`3.452 ms`). | Bergantung pada perubahan platform sumber; uji unduhan nyata & penggabungan stream menyusul di Fase 5. |
| PDF | Belum terpasang (`qpdf`, `gs`, `mutool`, Rust `lopdf`/PDFium belum ada) | Belum diukur | Belum ditetapkan | **Belum diuji** (menunggu Rust toolchain untuk uji `lopdf` & evaluasi PDFium). | Risiko kualitas render & ukuran binary PDFium; keputusan mesin ditetapkan setelah uji nyata di Fase 0 lanjutan (lihat [D006](workflows/DECISIONS.md)). |

## 4. Baseline release Tauri

Belum diukur karena proyek Tauri minimal belum dapat dikompilasi sebelum Rust dan MSVC C++ Build Tools terpasang. Setelah terpasang, catat ukuran binary release, RAM idle, CPU idle, dan waktu startup di bagian ini.
