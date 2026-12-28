# Third-Party Licenses & Distribution Audit (JettKit v1.0.0-rc.2)

Dokumen ini merupakan audit lisensi, atribusi, kewajiban redistribusi, status penandatanganan kode (*code signing*), dan verifikasi integritas **SHA-256** untuk seluruh sidecar eksternal, pustaka Rust, paket frontend npm, serta runtime sistem yang digunakan atau dibundel dalam **JettKit v1.0.0-rc.2** (Windows x64).

---

## 1. Status Code Signing & Distribusi Internal

| Atribut | Status Aktual (`v1.0.0-rc.2`) |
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
| **FFmpeg & FFprobe** (`ffmpeg.exe`, `ffprobe.exe`, `avcodec-63.dll`, `avdevice-63.dll`, `avfilter-12.dll`, `avformat-63.dll`, `avutil-61.dll`, `swresample-7.dll`, `swscale-10.dll`) | `BtbN/FFmpeg-Builds` (`autobuild-2026-12-25-12-42`, `win64-gpl-shared`, `N-130772-g8f210b5753-20261225`, upstream commit `8f210b5753b1dc43261f8e0734381f7ee0bf868e`) | **GNU GPL v3.0** *(statically links ~70 external libraries including `libx264`, `libx265`, `libxvid`, `libvidstab`)* | **Wajib saat redistribusi publik (Saat ini BLOCKED untuk rilis publik — lihat `docs/DEPENDENCY_LICENSE_AUDIT.md`):** (1) Menyertakan salinan lengkap teks lisensi **GNU GPL v3.0** (`licenses/LICENSE.GPLv3`) dan pemberitahuan hak cipta dalam paket instalasi; (2) Menyertakan atribusi dan tautan sumber resmi ([FFmpeg.org](https://ffmpeg.org) & [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds)); (3) Menyediakan *Corresponding Source* lengkap (Pasal 6 GPLv3) termasuk seluruh pustaka eksternal yang di-link statis (`--pkg-config-flags=--static`). Skrip verifikasi tersedia di `scripts/prepare-corresponding-source.ps1` dan `scripts/verify-corresponding-source.ps1`. JettKit memanggil FFmpeg/FFprobe sebagai proses eksternal terpisah (*separate executable*), bukan *static/dynamic linking* ke binary Rust. |
| **PDFium** (`pdfium.dll`) | `bblanchon/pdfium-binaries` (`chromium/8230` win-x64, `7,51 MiB`) | **Apache-2.0** & **BSD-3-Clause** | Sertakan pemberitahuan hak cipta dan salinan lisensi Apache-2.0 / BSD-3-Clause ([PDFium](https://pdfium.googlesource.com/pdfium/) & [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries)). Bebas didistribusikan bersama aplikasi desktop. |
| **yt-dlp** (`yt-dlp.exe`) | `yt-dlp/yt-dlp` (rilis resmi Windows x64 PyInstaller standalone executable, `2026.08.19`, commit `594bd50c2`, Python `3.10.11`) | **Komposit (bukan hanya Unlicense):** source `yt-dlp` **The Unlicense**, namun binary PyInstaller standalone membundel **CPython 3.10.11 (`PSF-2.0`)**, **OpenSSL 1.1.1t (`OpenSSL/SSLeay`)**, **`mutagen 1.48.1` (`GPL-2.0-or-later`)**, **PyInstaller (`GPL-2.0-or-later` + bootloader exception)**, **`certifi 2026.07.22` (`MPL-2.0`)**, **`pycryptodomex 3.23.0` (`BSD-2-Clause` / Public Domain)**, **`brotli 1.2.0` (`MIT`)**, **`websockets 16.1.1` (`BSD-3-Clause`)**, **`requests 2.34.2` (`Apache-2.0`)**, **`urllib3 2.7.0` (`MIT`)**, **`curl_cffi 0.16.0` (`MIT` + `libcurl`/BoringSSL)**, **`sqlite3 3.40.1` (Public Domain)**, dan **`yt_dlp_ejs 0.8.0` (`Unlicense` + deps permisif)**. | **Wajib saat redistribusi publik (ACTION REQUIRED — lihat `docs/DEPENDENCY_LICENSE_AUDIT.md` §3.1):** Karena executable standalone membundel `mutagen` (`GPL-2.0-or-later`) serta berbagai pustaka pihak ketiga, redistribusi `yt-dlp.exe` **tidak dapat diperlakukan sebagai Unlicense murni**. Wajib: (1) mempertahankan pemberitahuan hak cipta & daftar lisensi pihak ketiga (mengacu `THIRD_PARTY_LICENSES.txt` upstream [yt-dlp/yt-dlp](https://github.com/yt-dlp/yt-dlp)); (2) menyertakan teks lisensi GPL dan memenuhi kewajiban *Corresponding Source* atas komponen GPL terbundel (atau beralih ke build tanpa `mutagen` / distribusi on-demand sebelum rilis publik `v1.0.0`). JettKit memanggil `yt-dlp.exe` sebagai proses eksternal terpisah (*separate executable*), bukan linking ke `jettkit.exe`. Penggunaan tunduk pada kepatuhan hak cipta dan ketentuan layanan platform terkait. |
| **Microsoft Edge WebView2 Runtime** | Sistem Windows 10/11 (Evergreen Runtime) | **Microsoft Software License Terms** | Tidak dimodifikasi dan tidak dibundel ulang sebagai binary modifikasi. JettKit memanfaatkan Evergreen Runtime yang terpasang di Windows, dengan fallback NSIS native pada installer bila WebView2 tidak tersedia. |
| **NSIS (Nullsoft Scriptable Install System)** | NSIS `v3.10` (Engine installer) | **zlib/libpng License** | Bebas didistribusikan sebagai stub installer `.exe` tanpa kewajiban copyleft pada aplikasi yang dipasang. |

---

## 3. Checksum SHA-256 Sidecar & Artefak RC (`v1.0.0-rc.2`)

### A. Artefak Installer RC (`v1.0.0-rc.2`)

| File | Ukuran | SHA-256 |
| --- | ---: | --- |
| `JettKit-Setup-1.0.0-rc.2-x64.exe` | `87.015.031` B (`82,98 MiB`) | `4f6142f9d0e6b6e1a18244eec670e9b6aa479249b744effb57f39ea820a5afb4` |
| `JettKit-Engine.exe` *(tertanam di dalam installer)* | `85.473.973` B (`81,51 MiB`) | `32828055e548a33c6c9fdef9f571b59a3ec5750fd00d3089343d07f8826ae0dd` |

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
| `rusqlite` (`bundled`) | `0.44` | Database lokal SQLite (`jettkit.db`, SQLite Public Domain) | MIT |
| `image` | `0.25` | Dekode/enkode gambar PNG, JPEG, WebP | MIT / Apache-2.0 |
| `webp` | `0.3` | Enkoder WebP lokal (`libwebp` BSD-3-Clause) | MIT / Apache-2.0 |
| `lopdf` | `0.48` | Manipulasi struktur PDF lossless | MIT |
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

1. Sertakan file teks lengkap **GNU GPL v3.0** (`licenses/LICENSE.GPLv3`), teks lisensi pihak ketiga relevan (termasuk GPLv2/PSF-2.0/OpenSSL/MPL-2.0/BSD/Apache-2.0 untuk komponen terbundel), dan dokumen `THIRD_PARTY_LICENSES.md` di direktori instalasi aplikasi.
2. **Selesaikan status BLOCKED Corresponding Source FFmpeg GPLv3** sebelum distribusi publik (lihat audit lengkap di [`docs/DEPENDENCY_LICENSE_AUDIT.md`](docs/DEPENDENCY_LICENSE_AUDIT.md), [`docs/FFMPEG_COMPATIBILITY_MATRIX.md`](docs/FFMPEG_COMPATIBILITY_MATRIX.md), dan [`docs/FFMPEG_BUILD_PLAN.md`](docs/FFMPEG_BUILD_PLAN.md)): ganti build BtbN dengan build FFmpeg minimal *reproducible* yang menghasilkan arsip *Corresponding Source* 100% lengkap, atau mirror seluruh ~70 dependensi statis `scripts.d/` BtbN secara utuh.
3. **Selesaikan kepatuhan redistribusi `yt-dlp.exe` (PyInstaller standalone executable)** sebelum distribusi publik (lihat [`docs/DEPENDENCY_LICENSE_AUDIT.md`](docs/DEPENDENCY_LICENSE_AUDIT.md) §3.1): lengkapi third-party notices & paket *Corresponding Source* untuk komponen GPL terbundel (`mutagen 1.48.1`), atau evaluasi build tanpa `mutagen` / upgrade ke runtime OpenSSL 3.x (Apache-2.0) / opsi unduhan on-demand.
4. Terapkan **Code Signing Authenticode** pada `jettkit.exe` dan `JettKit-Setup-*.exe` sebelum distribusi publik.
