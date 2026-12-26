# Third-Party Licenses & Distribution Audit (JettKit v1.0.0-rc.1)

Dokumen ini merupakan audit lisensi, atribusi, kewajiban redistribusi, status penandatanganan kode (*code signing*), dan verifikasi integritas **SHA-256** untuk seluruh sidecar eksternal, pustaka Rust, paket frontend npm, serta runtime sistem yang digunakan atau dibundel dalam **JettKit v1.0.0-rc.1** (Windows x64).

---

## 1. Status Code Signing & Distribusi Internal

| Atribut | Status Aktual (`v1.0.0-rc.1`) |
| --- | --- |
| **Tipe Rilis** | **Internal Release Candidate** (bukan rilis publik) |
| **Status Code Signing** | **Unsigned (Belum Ditandatangani Authenticode)** |
| **Dampak Windows SmartScreen** | Windows Defender SmartScreen dapat menampilkan peringatan *"Windows protected your PC"* pada mesin baru hingga sertifikat Code Signing Authenticode (OV/EV) diterapkan sebelum rilis publik. |
| **Integritas Payload** | Hybrid Installer memverifikasi **SHA-256** NSIS Engine tertanam secara otomatis sebelum ekstraksi & instalasi. |

---

## 2. Sidecar & Binary Eksternal yang Dibundel

Seluruh binary di bawah ini ditempatkan di `<install_dir>\bin\` saat instalasi (dan **tidak pernah di-commit** ke repositori Git):

| Komponen | Sumber / Versi Terverifikasi | Lisensi | Kewajiban Redistribusi & Atribusi |
| --- | --- | --- | --- |
| **FFmpeg & FFprobe** (`ffmpeg.exe`, `ffprobe.exe`, `avcodec-63.dll`, `avdevice-63.dll`, `avfilter-12.dll`, `avformat-63.dll`, `avutil-61.dll`, `swresample-7.dll`, `swscale-10.dll`) | `BtbN/FFmpeg-Builds` (`win64-gpl-shared`, `N-130772-g8f210b5753-20261225`) | **GNU GPL v3.0** *(menyertakan `libx264`, `libx265`)* | **Wajib saat redistribusi publik:** (1) Menyertakan salinan lengkap teks lisensi **GNU GPL v3.0** (`LICENSE.GPLv3`) dan pemberitahuan hak cipta dalam paket instalasi; (2) Menyertakan atribusi dan tautan sumber resmi ([FFmpeg.org](https://ffmpeg.org) & [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds)); (3) Menyediakan *Corresponding Source* atau penawaran tertulis (*Written Source Offer*) sesuai Pasal 6 GPL v3 untuk binary FFmpeg yang didistribusikan (konfigurasi build `win64-gpl-shared` dapat dilihat lewat `ffmpeg -buildconf`). JettKit memanggil FFmpeg/FFprobe sebagai proses eksternal terpisah (*separate executable*), bukan *static/dynamic linking* ke binary Rust. |
| **PDFium** (`pdfium.dll`) | `bblanchon/pdfium-binaries` (`chromium/8230` win-x64, `7,51 MiB`) | **Apache-2.0** & **BSD-3-Clause** | Sertakan pemberitahuan hak cipta dan salinan lisensi Apache-2.0 / BSD-3-Clause ([PDFium](https://pdfium.googlesource.com/pdfium/) & [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries)). Bebas didistribusikan bersama aplikasi desktop. |
| **yt-dlp** (`yt-dlp.exe`) | `yt-dlp/yt-dlp` (rilis resmi Windows x64, `2026.08.19`) | **The Unlicense** (Domain Publik) | Tidak ada kewajiban atribusi hukum, namun atribusi resmi tetap dicantumkan ([yt-dlp/yt-dlp](https://github.com/yt-dlp/yt-dlp)). Penggunaan tunduk pada kepatuhan hak cipta dan ketentuan layanan platform terkait. |
| **Microsoft Edge WebView2 Runtime** | Sistem Windows 10/11 (Evergreen Runtime) | **Microsoft Software License Terms** | Tidak dimodifikasi dan tidak dibundel ulang sebagai binary modifikasi. JettKit memanfaatkan Evergreen Runtime yang terpasang di Windows, dengan fallback NSIS native pada installer bila WebView2 tidak tersedia. |
| **NSIS (Nullsoft Scriptable Install System)** | NSIS `v3.10` (Engine installer) | **zlib/libpng License** | Bebas didistribusikan sebagai stub installer `.exe` tanpa kewajiban copyleft pada aplikasi yang dipasang. |

---

## 3. Checksum SHA-256 Sidecar & Artefak RC (`v1.0.0-rc.1`)

### A. Artefak Installer RC (`v1.0.0-rc.1`)

| File | Ukuran | SHA-256 |
| --- | ---: | --- |
| `JettKit-Setup-1.0.0-rc.1-x64.exe` | `86.984.026` B (`82,95 MiB`) | `64c507fbd9832dd45c0bf18f744197851470afb3f6616b1e12a9cf12c4a76aff` |
| `JettKit-Engine.exe` *(tertanam di dalam installer)* | `85.430.530` B (`81,47 MiB`) | `6ad8681c6939f8478bb7282f2828a9b1b8bb636aa768ee3331c8267ed817b886` |

### B. Sidecar Bundled (`src-tauri/resources/sidecars/SHA256SUMS.txt`)

| File Sidecar | SHA-256 |
| --- | --- |
| `ffmpeg.exe` | `60f2dd93bae711c92d898308044411511a804d8b41aca843d0d835e73a74a892` |
| `ffprobe.exe` | `cf297182ab001311d11266c782788416d05c48b5a0373ae76a06dabe3d7fc4a9` |
| `avcodec-63.dll` | `728abece801266cc6c7bab567da6cbf27be95238d9e9032ef539bb4abbca5373` |
| `avdevice-63.dll` | `a3c4e627fb2b3f3a9e3c9d7af9a09f0963d66e6bee5667b44f1a8c5fc9ea7bf1` |
| `avfilter-12.dll` | `f4d5d19859d65b5a6b114291a27a5becbfa89259e750564339cdc33650d9ce61` |
| `avformat-63.dll` | `ea7416ab5b5524ca8ed31fe3f172fbef3d400e89330dfa7820fc2a4edbd5c245` |
| `avutil-61.dll` | `792d72c3a695abacfac1e65c94d3527b3fae9fe299739fbf3fa9fb77f8bfdc05` |
| `swresample-7.dll` | `9351aa266e1e9e3ea74d3b4359388daad6d6c9a9bf8848e716752af98e75d0f5` |
| `swscale-10.dll` | `7177f47b8ca93721a56783a08c22ab5f9ed94d9cfd80a03db764b6d731d781a8` |
| `pdfium.dll` | `1e87882fd4e480fc1ced12d6fb5c1b39f0d920f00a228832422cc8bbc128cb8f` |
| `yt-dlp.exe` | `66674953fe251b89f4d08c5f0e35e0728679bd67ab3d7d05c0562af101dd3e7a` |

---

## 4. Pustaka Backend Rust (`src-tauri/Cargo.toml`)

Seluruh crate Rust inti menggunakan lisensi permisif yang kompatibel dengan distribusi desktop:

| Crate | Versi | Kegunaan | Lisensi |
| --- | --- | --- | --- |
| `tauri`, `tauri-build` | `2` | Framework aplikasi desktop & IPC | MIT / Apache-2.0 |
| `tauri-plugin-dialog` | `2` | Dialog pemilih file & folder native Windows | MIT / Apache-2.0 |
| `tokio` | `1` | Runtime asinkron & worker queue | MIT |
| `rusqlite` (`bundled`) | `0.32` | Database lokal SQLite (`jettkit.db`, SQLite Public Domain) | MIT |
| `image` | `0.25` | Dekode/enkode gambar PNG, JPEG, WebP | MIT / Apache-2.0 |
| `webp` | `0.3` | Enkoder WebP lokal (`libwebp` BSD-3-Clause) | MIT / Apache-2.0 |
| `lopdf` | `0.34` | Manipulasi struktur PDF lossless | MIT |
| `pdfium-render` | `0.8` | Binding lazy ke `pdfium.dll` | MIT / Apache-2.0 |
| `serde`, `serde_json` | `1` | Serialisasi JSON & IPC | MIT / Apache-2.0 |
| `uuid` | `1` | Generasi ID job unik (UUID v4) | MIT / Apache-2.0 |
| `chrono` | `0.4` | Timestamp lokal/UTC | MIT / Apache-2.0 |
| `thiserror` | `2` | Definisi error terstruktur | MIT / Apache-2.0 |

---

## 5. Paket Frontend (`package.json`)

| Paket | Versi | Kegunaan | Lisensi |
| --- | --- | --- | --- |
| `react`, `react-dom` | `^19.0.0` | UI framework | MIT |
| `@tauri-apps/api`, `@tauri-apps/plugin-dialog` | `^2.13.0` / `^2.9.0` | Bridge IPC & dialog native | MIT / Apache-2.0 |
| `lucide-react` | `^0.475.0` | Ikon antarmuka | ISC |
| `tailwindcss`, `@tailwindcss/vite` | `^4.0.9` | Styling utility (dev/build) | MIT |
| `vite`, `@vitejs/plugin-react`, `typescript` | `^6.2.0` / `^5.7.3` | Build toolchain (dev/build) | MIT / Apache-2.0 |

---

## 6. Kepatuhan Sebelum Rilis Publik

1. ~~Sertakan file teks lengkap **GNU GPL v3.0** (`LICENSE.GPLv3`)~~ **Terpenuhi di `v1.0.0-rc.1`:** `licenses/LICENSE.GPLv3` (`35.147` bytes) dan `THIRD_PARTY_LICENSES.md` kini otomatis dibundel ke direktori instalasi (`<install_dir>\licenses\LICENSE.GPLv3` dan `<install_dir>\THIRD_PARTY_LICENSES.md`).
2. **Tersisa sebelum rilis publik:** Cantumkan tautan *Corresponding Source* / *Written Source Offer* (GPL v3 Pasal 6) beserta konfigurasi build `BtbN/FFmpeg-Builds` (`win64-gpl-shared`) pada halaman rilis publik.
3. **Tersisa sebelum rilis publik:** Terapkan **Code Signing Authenticode** pada `jettkit.exe` dan `JettKit-Setup-*.exe` sebelum distribusi publik.
