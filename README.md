# JettKit

**One app. Every tool.**

JettKit adalah aplikasi utilitas media dan dokumen lokal untuk **Windows 10/11 (x64)** yang dibangun menggunakan **React, TypeScript, Tauri v2, dan Rust**. Seluruh pemrosesan gambar, video, audio, dan PDF berjalan **100% lokal di perangkat Anda** tanpa unggah cloud, tanpa login wajib, tanpa telemetri, dan tanpa ketergantungan Microsoft Office.

> [!NOTE]
> Status saat ini: **Internal Release Candidate (`v1.0.0-rc.2`) — Feature Freeze**. Belum dirilis secara publik dan installer belum ditandatangani dengan sertifikat Authenticode (unsigned internal build).

---

## Fitur Utama (v1.0.0-rc.2)

| Modul | Kemampuan Terverifikasi | Mesin Lokal |
| --- | --- | --- |
| **Image Studio** | Konversi & kompresi **WebP, JPEG** (alpha flattening), **PNG** (lossless), resize dimensi, real-time Rust preview (Original vs Preview, zoom, split comparison), batch processing | Rust `image` + `webp` |
| **Video Studio** | Kompresi target ukuran (MB), konversi (**H.264, H.265, VP9**), trim durasi, merge multi-file (stream copy / re-encode otomatis), extract audio, akselerasi GPU (`NVENC`/`QSV`/`AMF`) dengan fallback CPU otomatis, playback native | Bundled **FFmpeg & FFprobe** |
| **Audio Studio** | Konversi (**MP3, WAV, FLAC, M4A, OGG**), kompresi bitrate, trim presisi, merge multi-file, pengaturan sample rate/channel, normalisasi loudness, playback native | Bundled **FFmpeg & FFprobe** |
| **PDF Studio** | Merge, Split (rentang halaman / per halaman), Reorder drag-and-drop, Rotate (90°/180°/270° lossless), Images → PDF, PDF → Images (PNG/JPEG/WebP, 72/150/300 DPI), Kompresi 3 preset (*Low / Balanced / High*) tanpa rasterisasi teks, virtualized thumbnail & zoom | Rust **lopdf** + Bundled **PDFium** |
| **Downloader** | Analisis URL on-demand (hanya menampilkan kualitas stream yang benar-benar tersedia), unduh video **MP4 (H.264+AAC)** & audio (**MP3/M4A/Opus**), custom filename & folder, speed/progress/ETA real-time, auto-resume HTTP `Range`, handoff ke Video/Audio Studio | Bundled **yt-dlp** + **FFmpeg** |
| **Queue & History** | Antrean persisten SQLite (`jettkit.db`), batas concurrency `1–2` tugas berat, pembatalan bersih (`0` orphan process / `0` temp file), recovery otomatis status `interrupted` pasca-crash | Rust Tokio + SQLite (`rusqlite`) |
| **Settings & Aksesibilitas** | Tema Light/Dark, *Reduced Motion*, *Transparency Mode* (`System`/`Full`/`Reduced`), *Hardware Acceleration* (`Auto`/`CPU Only`), *Default Output Folder*, navigasi keyboard penuh (`Ctrl+K` Command Palette), Close Guard saat tugas aktif | React 19 + Tauri v2 |

---

## Persyaratan Sistem

- **Sistem Operasi:** Windows 10 (64-bit, versi 1903+) atau Windows 11 (64-bit).
- **Arsitektur:** `x64` (`x86_64`).
- **Runtime UI:** Microsoft Edge WebView2 Runtime (sudah terpasang bawaan di Windows 11 dan mayoritas Windows 10; installer menyediakan fallback NSIS native bila WebView2 tidak tersedia).
- **Ruang Disk:** ±`235 MiB` untuk instalasi aplikasi & sidecar bundled, ditambah ruang kosong untuk file output Anda.
- **Koneksi Internet:** **Tidak diperlukan** untuk Image Studio, Video Studio, Audio Studio, dan PDF Studio. Koneksi internet hanya digunakan secara eksplisit saat memakai fitur **Downloader**.

---

## Dokumentasi Rilis

- [Panduan Instalasi & Verifikasi Checksum](docs/INSTALLATION.md)
- [Kebijakan Privasi & Pemrosesan Lokal](PRIVACY.md)
- [Lisensi Pihak Ketiga & Kewajiban Redistribusi](THIRD_PARTY_LICENSES.md)
- [Daftar Masalah yang Diketahui (Known Issues)](KNOWN_ISSUES.md)
- [Panduan Pemecahan Masalah (Troubleshooting)](docs/TROUBLESHOOTING.md)
- [Prosedur Rollback & Pemulihan](docs/ROLLBACK.md)
- [Checklist Kesiapan Rilis v1.0.0-rc.2](docs/RELEASE_CHECKLIST.md)
- [Riwayat Perubahan (CHANGELOG)](CHANGELOG.md)

---

## Pengembangan Lokal (Developer)

```powershell
# 1. Pasang dependensi frontend
npm install

# 2. Jalankan mode demo browser (tanpa Tauri native)
npm run dev

# 3. Verifikasi build frontend & seluruh test Rust
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path installer/hybrid/launcher/Cargo.toml
cargo clippy --all-targets --manifest-path src-tauri/Cargo.toml

# 4. Bangun Hybrid Installer Windows x64 (memerlukan sidecar di src-tauri/resources/sidecars/ & NSIS)
powershell -ExecutionPolicy Bypass -File scripts/build-hybrid-installer.ps1
```

> [!IMPORTANT]
> Binary eksternal (`ffmpeg.exe`, `ffprobe.exe`, `av*.dll`, `sw*.dll`, `pdfium.dll`, `yt-dlp.exe`) dan artefak installer `.exe` sengaja dikecualikan dari repositori Git (`.gitignore`). Gunakan `scripts/prepare-sidecars.ps1` untuk menyiapkan dan memvalidasi sidecar secara lokal.

---

## Lisensi

Hak cipta © 2026 Gani Abi Saputra Van Sigu (Jettt).  
Komponen pihak ketiga yang dibundel (termasuk FFmpeg/FFprobe GPL v3, PDFium Apache-2.0/BSD-3-Clause, dan yt-dlp Unlicense) tunduk pada lisensi masing-masing. Lihat [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) untuk rincian lengkap.
