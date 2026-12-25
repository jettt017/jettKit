# Audit Lisensi & Atribusi Pihak Ketiga (JettKit v1.0)

Dokumen ini merupakan audit lisensi distribusi resmi untuk seluruh sidecar eksternal, pustaka Rust, paket frontend npm, dan runtime sistem yang digunakan atau direferensikan oleh **JettKit v1.0** pada Windows x64.

> [!IMPORTANT]
> Sebelum distribusi publik (di luar penggunaan pribadi/internal), pastikan kepatuhan kewajiban distribusi tiap komponen di bawah — khususnya **FFmpeg build GPL v3** (penyertaan teks lisensi GPL v3 & tautan kode sumber/build config) serta **Code Signing Authenticode** untuk installer Windows.

---

## 1. Sidecar & Binary Eksternal (Distribusi Paket Standard)

| Komponen | Sumber / Varian Build | Lisensi | Kewajiban Distribusi | Status Audit v1.0 |
|---|---|---|---|---|
| **FFmpeg & FFprobe** (`ffmpeg.exe`, `ffprobe.exe`, `av*.dll`, `sw*.dll`) | `BtbN/FFmpeg-Builds` (`win64-gpl-shared`) | **GPL v3.0** *(karena menyertakan `libx264`, `libx265`)* | Sertakan salinan teks GPL v3, tautan sumber resmi (`https://github.com/BtbN/FFmpeg-Builds` & `https://ffmpeg.org`), serta catatan konfigurasi build. Jika di kemudian hari ingin memaketkan di bawah LGPL v2.1+, encoder GPL (`libx264`/`libx265`) harus dilepas atau dipisahkan. | **Tervalidasi** — seluruh codec inti (`H.264`, `H.265`, `VP9`, `AAC`, `MP3`, `Opus`, `FLAC`, `WAV`, `WebP`) & HW accel (`nvenc`, `qsv`, `amf`) aktif. |
| **PDFium** (`pdfium.dll`) | `bblanchon/pdfium-binaries` (`chromium/8230` win-x64) | **Apache-2.0** & **BSD-3-Clause** (bagian komponen Chromium/PDFium) | Sertakan pemberitahuan hak cipta & salinan lisensi Apache-2.0 / BSD-3-Clause dalam paket distribusi. Bebas didistribusikan bersama aplikasi desktop. | **Tervalidasi** (`7,51 MiB`, `D:\tools\pdfium\pdfium.dll`). |
| **yt-dlp** (`yt-dlp.exe`) | `yt-dlp/yt-dlp` (rilis resmi Windows x64) | **The Unlicense** (Domain Publik) | Tidak ada kewajiban atribusi wajib, namun tetap dicantumkan tautan repositori resmi (`https://github.com/yt-dlp/yt-dlp`) dan peringatan kepatuhan hak cipta/ketentuan layanan platform. | **Tervalidasi** (bebas cookie/bypass DRM pada v1.0). |
| **Microsoft Edge WebView2 Runtime** | Sistem operasi Windows 11 / Windows 10 (atau Evergreen Bootstrapper resmi Microsoft) | **Microsoft Software License Terms** | Tidak memodifikasi binary Microsoft; gunakan Evergreen Runtime terpasang atau bootstrapper resmi Microsoft saat diperlukan. Installer Hybrid JettKit tetap menyediakan fallback NSIS Native bila WebView2 tidak tersedia. | **Tervalidasi** (`v159.0.4402.78` pada mesin uji). |
| **NSIS (Nullsoft Scriptable Install System)** | NSIS v3.x (Engine installer) | **zlib/libpng License** | Bebas didistribusikan sebagai stub installer `.exe` tanpa kewajiban copyleft pada aplikasi yang dipasang. | **Tervalidasi** (digunakan sebagai NSIS Engine pada Hybrid Installer `D009`). |

---

## 2. Pustaka Backend Rust (`src-tauri/Cargo.toml`)

Seluruh crate Rust inti pada `src-tauri` menggunakan lisensi permisif yang kompatibel dengan distribusi desktop Windows:

| Crate | Kegunaan | Lisensi |
|---|---|---|
| `tauri` (v2) & `tauri-plugin-dialog` | Framework desktop Windows & dialog folder/file native | MIT / Apache-2.0 |
| `tokio` | Runtime asinkron & worker queue | MIT |
| `rusqlite` (`bundled`) | Database SQLite lokal (`jettkit.db`) | MIT |
| `image` | Pemrosesan gambar lokal (PNG, JPEG, WebP) | MIT / Apache-2.0 |
| `lopdf` | Manipulasi struktur PDF lossless (merge, split, reorder, rotate, compress) | MIT |
| `pdfium-render` | Binding lazy ke `pdfium.dll` untuk thumbnail & ekspor gambar | MIT / Apache-2.0 |
| `serde`, `serde_json`, `thiserror`, `chrono`, `uuid` | Serialisasi IPC, error handling, timestamp, ID job | MIT / Apache-2.0 |

---

## 3. Paket Frontend (`package.json`)

| Paket | Kegunaan | Lisensi |
|---|---|---|
| `react`, `react-dom` | UI framework | MIT |
| `lucide-react` | Ikon antarmuka | ISC |
| `tailwindcss` | Styling utility | MIT |
| `vite`, `typescript`, `@tauri-apps/api`, `@tauri-apps/cli` | Build toolchain & bridge IPC | MIT / Apache-2.0 |

---

## 4. Ringkasan Kepatuhan Distribusi

1. **Tidak ada binary besar di Git**: Seluruh sidecar (`ffmpeg.exe`, `ffprobe.exe`, `av*.dll`, `sw*.dll`, `pdfium.dll`, `yt-dlp.exe`) dan hasil installer berada di luar repositori Git (`.gitignore`) dan disiapkan secara reproducible melalui `scripts/prepare-sidecars.ps1` dengan verifikasi `SHA256SUMS.txt`.
2. **Integritas Payload**: Installer memverifikasi checksum **SHA-256** payload sebelum mengeksekusi instalasi.
3. **Kepatuhan GPL v3 (FFmpeg)**: Apabila rilis publik menggunakan build `win64-gpl-shared`, salinan teks lisensi GPL v3 (`LICENSE.GPLv3`) dan dokumen ini wajib disertakan di direktori instalasi aplikasi (`<install_dir>\THIRD_PARTY_LICENSES.md`).
