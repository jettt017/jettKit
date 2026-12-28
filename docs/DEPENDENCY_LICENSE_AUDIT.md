# Dependency License Audit & GPLv3 Corresponding Source Report (JettKit v1.0.0-rc.2)

**Audit Date:** 28 Desember 2026 (WIB · diperbarui pada Phase 7.7.3 / Milestone 7.7.3.4)  
**Target Baseline:** `v1.0.0-rc.2` (Windows x64)  
**Project License (Original Code):** MIT License (`LICENSE`, `Copyright (c) 2026 Gani Abi Saputra Van Sigu`)  
**Public Distribution License Compliance Status:** **BLOCKED** *(Internal RC only — lihat §2.5 untuk FFmpeg GPLv3 dan §3.1 untuk `yt-dlp.exe` PyInstaller bundle)*

> [!IMPORTANT]
> **Pemisahan Verifikasi Teknis vs Interpretasi Hukum:**  
> Dokumen ini secara ketat memisahkan **Verifikasi Teknis** (fakta empiris yang diamati langsung dari binary aktual, `ffmpeg -version`, `ffmpeg -buildconf`, `ffprobe -version`, `cargo metadata`, `package-lock.json`, skrip NSIS, dan hash SHA-256) dari **Interpretasi Hukum** (ringkasan kewajiban lisensi open-source secara umum berdasarkan teks lisensi resmi). Bagian Interpretasi Hukum **bukan merupakan nasihat hukum resmi (*not formal legal advice*)**.

---

## 1. Ringkasan Eksekutif & Status Kepatuhan

| Lapisan Distribusi | Jumlah Komponen | Hasil Verifikasi Teknis | Status Kepatuhan Distribusi Publik |
| --- | ---: | --- | --- |
| **Source Code Original JettKit** | 1 repo | MIT License aktif (`LICENSE`), seluruh manifest tersinkron | **READY** |
| **FFmpeg & FFprobe (`BtbN win64-gpl-shared`)** | 9 file (`193,35 MiB`) | `GPL-3.0-only`, `--pkg-config-flags=--static`, `76` flag `--enable-*` (`~70` pustaka eksternal static-linked ke 7 DLL) | **BLOCKED** *(Corresponding Source pustaka eksternal BtbN belum lengkap 100% dalam satu arsip mandiri)* |
| **PDFium (`pdfium.dll`)** | 1 file (`7,51 MiB`) | `chromium/8230`, `Apache-2.0 AND BSD-3-Clause`, SHA-256 cocok | **READY** *(wajib pertahankan notice & teks lisensi)* |
| **yt-dlp (`yt-dlp.exe`)** | 1 file (`17,01 MiB`) | `2026.08.19` (`594bd50c2`), PyInstaller `win_exe` (CPython `3.10.11`, OpenSSL `1.1.1t`, `mutagen 1.48.1` `GPL-2.0-or-later`, `certifi` `MPL-2.0`, `pycryptodomex`, `brotli`, `websockets`, `curl_cffi`, `requests`, `urllib3`, `sqlite3`, `yt_dlp_ejs`), SHA-256 cocok | **BLOCKED / ACTION REQUIRED** *(Koreksi M7.7.3.4: bukan Unlicense murni; mengandung `mutagen` GPL-2.0+ & OpenSSL 1.1.1t — lihat §3.1)* |
| **Rust Backend (`src-tauri`, win64)** | 291 crate eksternal | `286` permisif + `5` transitif `MPL-2.0` tak termodifikasi, `0` GPL/LGPL/AGPL | **READY** *(atribusi MPL-2.0 di `NOTICE`)* |
| **Hybrid Launcher (`installer/hybrid/launcher`)** | 93 crate eksternal | `93` permisif (`MIT`/`Apache-2.0`/`Unicode-3.0`/dll.), `0` copyleft | **READY** |
| **npm Frontend Root (`package-lock.json`)** | 174 paket (`6` runtime) | Runtime: `MIT`, `ISC`, `Apache-2.0 OR MIT`; `MPL-2.0`/`CC-BY-4.0` hanya `dev=true` | **READY** |
| **npm Website (`website/package-lock.json`)** | 159 paket (`3` runtime) | Runtime: `MIT` (`react`, `react-dom`, `scheduler`); `MPL-2.0`/`CC-BY-4.0` hanya `dev=true` | **READY** |
| **NSIS Installer Engine** | `v3.10` | `zlib/libpng License` (`MUI2`, `FileFunc`, `LogicLib`, `nsDialogs`, LZMA stub) | **READY** |
| **Microsoft Edge WebView2** | Sistem Windows | Evergreen Runtime milik OS (tidak dibundel ulang / tidak dimodifikasi); fallback NSIS native tersedia | **READY** |
| **Fonts, Icons, Illustrations, Website Assets** | Aset lokal | 0 file font pihak ketiga dibundel, 0 Google Fonts CDN; ikon `lucide-react` (`ISC`) + aset original JettKit (`MIT`) | **READY** |

---

## 2. Audit Teknis FFmpeg & FFprobe GPLv3 Corresponding Source

### 2.1 Verifikasi Teknis: Identitas Binary Aktual (`src-tauri/resources/sidecars/`)

Seluruh pemeriksaan berikut dijalankan langsung terhadap binary FFmpeg & FFprobe yang diunduh oleh `scripts/fetch-sidecars.ps1` dan diverifikasi ketat oleh `scripts/security-verify.ps1` terhadap `scripts/sidecar-manifest.json` (binary identik dengan yang dibundel di installer `v1.0.0-rc.2`):

| Atribut | Nilai Terverifikasi Aktual |
| --- | --- |
| **Upstream FFmpeg Repository** | `https://github.com/FFmpeg/FFmpeg` (`git://source.ffmpeg.org/ffmpeg.git`) |
| **Distribution Provider** | `BtbN/FFmpeg-Builds` (`https://github.com/BtbN/FFmpeg-Builds`, redirect `FFmpeg-Builds/FFmpeg-Builds`) |
| **Provider Release Tag** | `autobuild-2026-12-25-12-42` (dipublikasikan `2026-12-25T12:47:28Z`) |
| **Provider Asset** | `ffmpeg-N-130772-g8f210b5753-win64-gpl-shared.zip` (`95.013.705` B / `90,61 MiB`) |
| **Provider Build-Scripts Commit** | `a205323295fe2ab7b3b7c459c73cd5b025fdce48` (`2026-12-24T13:02:18Z`, *"Update dependencies"*) |
| **Exact FFmpeg/FFprobe Version** | `N-130772-g8f210b5753-20261225` |
| **Exact FFmpeg Upstream Commit** | `8f210b5753b1dc43261f8e0734381f7ee0bf868e` (`2026-12-25T12:09:07Z`) |
| **Compiler & Cross-Toolchain** | `gcc 16.2.0 (crosstool-NG 1.29.0.36_fbb6372)`, `--cross-prefix=x86_64-w64-mingw32-` |
| **Architecture & Target OS** | `x86_64` / `mingw32` (Windows x64) |
| **Linkage Mode** | `--enable-shared --disable-static` untuk pustaka FFmpeg, dengan `--pkg-config-flags=--static` (pustaka eksternal di-link statis ke dalam 7 DLL FFmpeg) |
| **Effective License Flags** | `--enable-gpl --enable-version3` → **GNU GPL v3.0 (`GPL-3.0-only`)** |

### 2.2 Verifikasi Teknis: Shared DLL, ABI Version & SHA-256 Aktual

| File Bundled (`<install_dir>\bin\`) | Versi ABI (`-version`) | Ukuran (Bytes) | SHA-256 Terverifikasi |
| --- | --- | ---: | --- |
| `ffmpeg.exe` | `N-130772-g8f210b5753-20261225` | `585.728` | `60f2dd93bae711c92d898308044411511a804d8b41aca843d0d835e73a74a892` |
| `ffprobe.exe` | `N-130772-g8f210b5753-20261225` | `279.040` | `cf297182ab001311d11266c782788416d05c48b5a0373ae76a06dabe3d7fc4a9` |
| `avcodec-63.dll` | `libavcodec 63.36.102` | `125.533.184` | `728abece801266cc6c7bab567da6cbf27be95238d9e9032ef539bb4abbca5373` |
| `avdevice-63.dll` | `libavdevice 63.6.100` | `8.058.880` | `a3c4e627fb2b3f3a9e3c9d7af9a09f0963d66e6bee5667b44f1a8c5fc9ea7bf1` |
| `avfilter-12.dll` | `libavfilter 12.13.100` | `37.999.104` | `f4d5d19859d65b5a6b114291a27a5becbfa89259e750564339cdc33650d9ce61` |
| `avformat-63.dll` | `libavformat 63.24.100` | `23.864.320` | `ea7416ab5b5524ca8ed31fe3f172fbef3d400e89330dfa7820fc2a4edbd5c245` |
| `avutil-61.dll` | `libavutil 61.22.101` | `3.070.976` | `792d72c3a695abacfac1e65c94d3527b3fae9fe299739fbf3fa9fb77f8bfdc05` |
| `swresample-7.dll` | `libswresample 7.7.100` | `755.200` | `9351aa266e1e9e3ea74d3b4359388daad6d6c9a9bf8848e716752af98e75d0f5` |
| `swscale-10.dll` | `libswscale 10.6.100` | `2.594.816` | `7177f47b8ca93721a56783a08c22ab5f9ed94d9cfd80a03db764b6d731d781a8` |

### 2.3 Verifikasi Teknis: Codec Aktif & Seluruh 76 Flag `--enable-*` (`ffmpeg -buildconf`)

Encoder wajib JettKit v1.0 yang terverifikasi aktif (`[OK]`):
- **Video CPU:** `libx264` (H.264), `libx265` (H.265/HEVC), `libvpx-vp9` (VP9)
- **Video Hardware Acceleration:** `h264_nvenc`, `hevc_nvenc` (NVIDIA), `h264_qsv`, `hevc_qsv` (Intel QSV), `h264_amf`, `hevc_amf` (AMD AMF)
- **Audio & Image:** `aac` (native), `libmp3lame` (MP3), `libopus` (Opus), `flac` (FLAC), `pcm_s16le` (WAV), `libwebp` (WebP)

Pengelompokan seluruh external libraries yang teraktifkan pada `ffmpeg -buildconf` (`--pkg-config-flags=--static`):

| Kategori Lisensi Komponen | Flag `--enable-*` Teramati di `ffmpeg -buildconf` | Catatan Teknis |
| --- | --- | --- |
| **Copyleft Kuat (GPL v2+ / GPL v3)** | `--enable-gpl`, `--enable-version3`, `--enable-libx264`, `--enable-libx265`, `--enable-libxvid`, `--enable-libvidstab`, `--enable-frei0r`, `--enable-librubberband`, `--enable-libdvdread`, `--enable-libdvdnav`, `--enable-libdavs2`, `--enable-libxavs2`, `--enable-avisynth` | Memicu kewajiban **GNU GPL v3.0** pada keseluruhan binary FFmpeg/DLL. `x264`, `x265`, dan `vid.stab` telah di-pin & diarsipkan oleh `scripts/prepare-corresponding-source.ps1`; sisanya (termasuk `xvidcore` SVN rev `2204`) belum diarsipkan mandiri. |
| **Copyleft Lemah (LGPL v2.1+ / LGPL v3 / MPL-2.0)** | `--enable-gmp`, `--enable-iconv`, `--enable-libmp3lame`, `--enable-libtwolame`, `--enable-libaribb24`, `--enable-libbluray`, `--enable-libfribidi`, `--enable-libgme`, `--enable-libplacebo`, `--enable-librsvg`, `--enable-libsoxr`, `--enable-libssh`, `--enable-libvmaf`, `--enable-libzmq`, `--enable-openal`, `--enable-vapoursynth`, `--enable-chromaprint`, `--enable-libsrt` (MPL-2.0), `--enable-libkvazaar` (BSD-3/LGPL) | Di-link secara statis ke dalam DLL FFmpeg; di bawah kombinasi `--enable-gpl --enable-version3`, distribusi binary tunduk pada GPLv3. |
| **Apache-2.0 (Kompatibel GPLv3 via `--enable-version3`)** | `--enable-libopencore-amrnb`, `--enable-libopencore-amrwb` | Memerlukan `--enable-version3` (GPLv3) agar kompatibel dengan GPL. |
| **Permisif (BSD / MIT / ISC / Zlib / FTL / Public Domain)** | `--enable-zlib`, `--enable-lzma`, `--enable-libxml2`, `--enable-libzimg`, `--enable-fontconfig`, `--enable-libfreetype`, `--enable-libharfbuzz`, `--enable-lcms2`, `--enable-libaom`, `--enable-libaribcaption`, `--enable-libass`, `--enable-libcurl`, `--enable-libdav1d`, `--enable-libjxl`, `--enable-liblcevc-dec`, `--enable-liboapv`, `--enable-libopenh264`, `--enable-libopenjpeg`, `--enable-libopenmpt`, `--enable-libopus`, `--enable-librav1e`, `--enable-librist`, `--enable-libsnappy`, `--enable-libsvtav1`, `--enable-libtheora`, `--enable-libuavs3d`, `--enable-libvorbis`, `--enable-libvpl`, `--enable-libvpx`, `--enable-libvvenc`, `--enable-libwebp`, `--enable-lv2`, `--enable-sdl2`, `--enable-libvmaf` | Di-link statis ke dalam DLL FFmpeg; wajib mempertahankan pemberitahuan hak cipta masing-masing bila disyaratkan lisensi. |
| **System / Hardware API Headers & Runtime Flags** | `--enable-amf`, `--enable-ffnvcodec`, `--enable-cuda-llvm`, `--enable-opencl`, `--enable-vulkan`, `--enable-vaapi`, `--enable-schannel`, `--enable-pthreads`, `--enable-shared` | Header API/runtime sistem Windows & akselerasi GPU. |

### 2.4 Otomatisasi Corresponding Source (`scripts/prepare-corresponding-source.ps1` & `verify-corresponding-source.ps1`)

Skrip otomatisasi telah dibuat dan diuji nyata terhadap `v1.0.0-rc.2`:
- **`scripts/prepare-corresponding-source.ps1`**: Mengunduh dari upstream tepercaya, memverifikasi SHA-256 ketat, mengemas `dist-compliance/JettKit-FFmpeg-Corresponding-Source-1.0.0-rc.2.tar.gz` + `.sha256` + `source-manifest.json`, menyertakan `LICENSE.GPLv3`, `ffmpeg-version.txt`, `ffmpeg-buildconf.txt`, `ffprobe-version.txt`, `sidecar-manifest.json`, dan `CORRESPONDING_SOURCE_STATUS.md`, mendukung `-ValidateOnly`, dan membersihkan direktori sementara di `$env:TEMP`.
- **`scripts/verify-corresponding-source.ps1`**: Memverifikasi integritas arsip, `.sha256`, skema `source-manifest.json`, isi tarball via `tar.exe -tzf`, serta menyediakan gate ketat `-FailOnBlockedCompliance` yang **sengaja gagal (`exit 1`)** selama status kepatuhan masih `BLOCKED_FOR_PUBLIC_GPLV3_DISTRIBUTION`.

Arsip sumber yang telah di-pin dan diverifikasi SHA-256 saat ini (5 komponen inti):
1. `FFmpeg/FFmpeg` (`8f210b5753b1dc43261f8e0734381f7ee0bf868e`) — `fcd6bd4073a62447aba540871273fa9e1ec8b0d494d4fac0f64fbfcf4a6e268d`
2. `BtbN/FFmpeg-Builds` (`a205323295fe2ab7b3b7c459c73cd5b025fdce48`, memuat 91 resep `scripts.d/`) — `14fe0fd14362120e6d66b2189e5e6ff4fede579108b1ca29c83c6d21cf9d8a63`
3. `x264` (`0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee`) — `d0967a1348c85dfde363bb52610403be898171493100561efa0dd05d5fd1ae50`
4. `x265` (`39debe9af6a462ca1c6bd091cb58e05c08af96f8`) — `ef49639df2f17b5d8aca58ec6cc0c4f6e5769bf021f08efb18a8b7bf94fe5ce7`
5. `vid.stab` (`e2445c4081658318223762a696eb1c645c2d7168`) — `39506541c073b2be1e376b59fc90e6a79ba4d16cbf4a4a2a58a6badc3a4ce1c3`

### 2.5 Status Jujur: **BLOCKED** untuk Distribusi Publik GPLv3 (Interpretasi Hukum & Solusi)

- **Mengapa BLOCKED:** Rilis `BtbN/FFmpeg-Builds` (`autobuild-2026-12-25-12-42`) **tidak menerbitkan arsip Corresponding Source** di GitHub Release-nya dan menautkan secara statis (`--pkg-config-flags=--static`) sekitar **70 pustaka eksternal** ke dalam 7 DLL FFmpeg. Di bawah **GNU GPLv3 Pasal 1 & Pasal 6(d)**, *Corresponding Source* mencakup seluruh kode sumber non-sistem yang di-link secara statis ke dalam binary yang didistribusikan. Karena ~65 pustaka eksternal BtbN lainnya (termasuk `xvidcore` SVN rev `2204`, pustaka GPL/LGPL seperti `libdvdread`, `libdvdnav`, `frei0r`, `librubberband`, `libdavs2`, `libxavs2`, `gmp`, `libmp3lame`, `libtwolame`, `libopencore-amr`, `libbluray`, `libssh`, `libsoxr`, `libgme`, `libass`, `librsvg`, `libplacebo`, serta crate Rust untuk `librav1e`/`librsvg`) **belum** dikumpulkan ke dalam satu bundel arsip sumber mandiri yang terverifikasi, **kepatuhan distribusi publik GPLv3 untuk binary RC.2 BELUM selesai (`BLOCKED`)**.
- **Solusi Konkret yang Diperlukan Sebelum Rilis Publik `v1.0.0`:**
  1. **Opsi A (Direkomendasikan):** Bangun FFmpeg minimal yang *reproducible* di GitHub Actions khusus untuk codec yang benar-benar dipakai JettKit (`libx264`, `libx265`, `libvpx`, `libmp3lame`, `libopus`, `libwebp`, header NVENC/QSV/AMF) dan hasilkan tarball *Corresponding Source* 100% lengkap dari job build yang sama. Ini juga mengecilkan ukuran installer secara signifikan.
  2. **Opsi B:** Jalankan job mirror penuh untuk seluruh ~70 resep `scripts.d/` milik `BtbN/FFmpeg-Builds` (termasuk `svn checkout` untuk `xvidcore`, submodule git, dan `cargo vendor` untuk `librav1e`/`librsvg`) lalu hosting arsip sumber lengkapnya berdampingan dengan installer pada halaman rilis.
  3. **Opsi C (Alternatif v1.1+):** Beralih ke build FFmpeg LGPL-only (tanpa `libx264`/`libx265`) atau unduhan on-demand melalui Engine Manager.

---

## 3. Audit Teknis Seluruh Dependensi Pihak Ketiga Lainnya

### 3.1 Sidecar Non-FFmpeg (`scripts/sidecar-manifest.json`)

| Komponen | Versi Pinned | Ukuran | SHA-256 Terverifikasi | Lisensi (Verifikasi Teknis) | Status & Catatan Distribusi (Interpretasi Hukum) |
| --- | --- | ---: | --- | --- | --- |
| **PDFium** (`pdfium.dll`) | `chromium/8230` (`bblanchon/pdfium-binaries`) | `7.876.608` B | `1e87882fd4e480fc1ced12d6fb5c1b39f0d920f00a228832422cc8bbc128cb8f` | `Apache-2.0 AND BSD-3-Clause` | **READY** — Boleh didistribusikan secara dinamis (`pdfium-render`); wajib mempertahankan pemberitahuan hak cipta & atribusi (`NOTICE`, `THIRD_PARTY_LICENSES.md`). |
| **yt-dlp** (`yt-dlp.exe`) | `2026.08.19` (`yt-dlp/yt-dlp`, commit `594bd50c2`) | `17.840.399` B | `66674953fe251b89f4d08c5f0e35e0728679bd67ab3d7d05c0562af101dd3e7a` | **Komposit (PyInstaller standalone `win_exe`)** — Source `yt-dlp`: `Unlicense`; namun binary membundel `mutagen 1.48.1` (`GPL-2.0-or-later`), `CPython 3.10.11` (`PSF-2.0`), `OpenSSL 1.1.1t` (`OpenSSL/SSLeay`), `PyInstaller` (`GPL-2.0-or-later` + bootloader exception), `certifi` (`MPL-2.0`), `pycryptodomex` (`BSD-2-Clause`/PD), `brotli` (`MIT`), `websockets` (`BSD-3-Clause`), `requests` (`Apache-2.0`), `urllib3` (`MIT`), `curl_cffi` (`MIT`+`libcurl`/BoringSSL), `sqlite3` (PD), `yt_dlp_ejs` (`Unlicense`+deps permisif). | **BLOCKED / ACTION REQUIRED** *(Koreksi M7.7.3.4 — lihat rincian di bawah; tidak dapat diperlakukan sebagai Unlicense murni)*. |

#### Koreksi Audit Lisensi `yt-dlp.exe` (Milestone 7.7.3.4 — 28 Desember 2026)

##### A. Verifikasi Teknis (Fakta Empiris dari Binary Aktual `src-tauri/resources/sidecars/yt-dlp.exe`)
Pemeriksaan langsung terhadap binary pinned `yt-dlp.exe` (`SHA-256: 66674953fe251b89f4d08c5f0e35e0728679bd67ab3d7d05c0562af101dd3e7a`, ukuran `17.840.399` B, sesuai `scripts/sidecar-manifest.json`) melalui PE `FileVersionInfo` dan eksekusi `yt-dlp.exe -v` mengonfirmasi fakta berikut:
- **Build Identity:** `yt-dlp version stable@2026.08.19 from yt-dlp/yt-dlp [594bd50c2] (win_exe)`, `ProductVersion: 2026.08.19 on Python 3.10.11` (PyInstaller standalone executable).
- **Runtime & Pustaka Terbundel Aktual (terverifikasi dari output `[debug]` `yt-dlp.exe -v`):**

| Komponen Terbundel | Versi Terverifikasi | Lisensi Upstream | Kategori |
| --- | --- | --- | --- |
| `yt-dlp` core | `2026.08.19` (`594bd50c2`) | `Unlicense` | Public Domain |
| `PyInstaller` bootloader | *(standar rilis `win_exe`)* | `GPL-2.0-or-later` + Bootloader Exception | Copyleft dengan pengecualian |
| `CPython` (AMD64 64-bit) | `3.10.11` | `PSF-2.0` | Permisif (wajib notice) |
| `OpenSSL` (dibundel CPython 3.10) | `1.1.1t` (`7 Feb 2023`) | `OpenSSL License` & `Original SSLeay License` | Dual-license (memuat klausul atribusi historis) |
| **`mutagen`** | **`1.48.1`** | **`GPL-2.0-or-later`** | **Strong Copyleft** |
| `pycryptodomex` (`Cryptodome`) | `3.23.0` | `BSD-2-Clause` & Public Domain | Permisif (wajib notice) |
| `certifi` | `2026.07.22` | `MPL-2.0` | Weak Copyleft (file-level) |
| `brotli` | `1.2.0` | `MIT` | Permisif (wajib notice) |
| `websockets` | `16.1.1` | `BSD-3-Clause` | Permisif (wajib notice) |
| `requests` | `2.34.2` | `Apache-2.0` | Permisif (wajib notice) |
| `urllib3` | `2.7.0` | `MIT` | Permisif (wajib notice) |
| `curl_cffi` | `0.16.0` | `MIT` *(membundel `libcurl` curl/MIT-like & BoringSSL OpenSSL/ISC/MIT)* | Permisif (wajib notice) |
| `sqlite3` (dibundel CPython 3.10) | `3.40.1` | Public Domain | Public Domain |
| `yt_dlp_ejs` | `0.8.0` | `Unlicense` *(membundel parser JS permisif seperti ISC/MIT)* | Public Domain / Permisif |

- **Penggunaan Aktual oleh JettKit (`src-tauri/src/engines/downloader.rs`):** JettKit menjalankan `yt-dlp.exe` secara terpisah melalui `Command::new` (`--ignore-config`, `--no-cookies-from-browser`, `--dump-single-json`, `-f ...`, `--ffmpeg-location`, `--merge-output-format mp4`, atau `-x --audio-format mp3|m4a|opus`). Kode JettKit **tidak** mengaktifkan flag `--embed-metadata` atau `--embed-thumbnail` (fitur yang memanggil `mutagen`).
- **Catatan Manifest RC.2:** Field `"license": "Unlicense"` pada `scripts/sidecar-manifest.json` sengaja belum diubah pada baseline `v1.0.0-rc.2` agar tidak mengubah metadata artefak RC.2 secara retroaktif; field tersebut akan diselaraskan bersamaan dengan pembaruan sidecar pada Tahap 2/3 (`v1.0.0-rc.3`).

##### B. Interpretasi Hukum & Kewajiban Redistribusi *(Bukan Nasihat Hukum Resmi / Not Formal Legal Advice)*
1. **Kesalahan Sebelumnya Dikoreksi:** Label sebelumnya yang menyatakan `yt-dlp.exe` berlisensi `Unlicense` murni **tidak akurat**. Berdasarkan dokumentasi resmi `yt-dlp`, lisensi `Unlicense` hanya berlaku untuk kode sumber git, source tarball, dan wheel PyPI murni—bukan untuk executable PyInstaller standalone.
2. **Kewajiban GPL & Corresponding Source:** Karena `yt-dlp.exe` membundel **`mutagen 1.48.1` (`GPL-2.0-or-later`)** di dalam satu binary executable (PyInstaller bundle), redistribusi `yt-dlp.exe` bersama installer publik JettKit secara konservatif tunduk pada kewajiban copyleft GPL (termasuk penyertaan teks lisensi GPL dan penyediaan *Corresponding Source* untuk `yt-dlp`, `mutagen`, dan komponen terkait).
3. **Kewajiban Third-Party Notices:** Bundling `CPython` (`PSF-2.0`), `OpenSSL 1.1.1t` (`OpenSSL/SSLeay`), `certifi` (`MPL-2.0`), `pycryptodomex` (`BSD-2-Clause`), `websockets` (`BSD-3-Clause`), `brotli`/`urllib3`/`curl_cffi` (`MIT`), dan `requests` (`Apache-2.0`) mewajibkan penyertaan pemberitahuan hak cipta dan teks lisensi pihak ketiga di paket distribusi (sejalan dengan `THIRD_PARTY_LICENSES.txt` milik rilis resmi `yt-dlp`).
4. **Catatan Khusus Kompatibilitas OpenSSL 1.1.1t vs GPL:** OpenSSL `1.1.1t` masih menggunakan *OpenSSL/SSLeay License* (yang memiliki klausul advertising historis dan dikenal memiliki friksi kompatibilitas dengan GPL tanpa *OpenSSL linking exception*; OpenSSL baru beralih ke `Apache-2.0` mulai versi `3.0.0`, yang kompatibel dengan `GPLv3`). Hal ini menjadi alasan teknis tambahan untuk tidak menganggap enteng redistribusi binary `yt-dlp.exe` berbasis Python 3.10 / OpenSSL 1.1.1t.
5. **Dampak terhadap Lisensi MIT JettKit:** Tidak berubah. JettKit tidak menautkan (*link*) kode `yt-dlp` atau `mutagen` ke dalam `jettkit.exe`, melainkan mengeksekusinya sebagai proses CLI independen (*separate executable aggregate*).
6. **Jalur Resolusi Sebelum Rilis Publik `v1.0.0`:**
   - **Opsi 1 (Paling Bersih bila tetap membundel `yt-dlp.exe`):** Gunakan atau bangun `yt-dlp.exe` berbasis Python 3.11+ (OpenSSL 3.x `Apache-2.0`) **tanpa `mutagen`** (karena JettKit tidak menggunakan `--embed-metadata`/`--embed-thumbnail`) sambil menyertakan `THIRD_PARTY_LICENSES.txt` lengkap untuk seluruh komponen permisif/MPL-2.0 yang dibundel.
   - **Opsi 2 (Jika tetap membundel `yt-dlp.exe` resmi dengan `mutagen`):** Sertakan teks lisensi GPLv2/GPLv3 dan `THIRD_PARTY_LICENSES.txt` lengkap di installer, serta sediakan paket *Corresponding Source* yang mencakup `yt-dlp` `2026.08.19` + `mutagen 1.48.1` + komponen terbundel terkait (dan evaluasi migrasi ke rilis `yt-dlp` ber-OpenSSL 3.x).
   - **Opsi 3 (Alternatif Distribusi):** Tidak membundel `yt-dlp.exe` di dalam installer publik, melainkan mengunduh binary resmi langsung dari GitHub Releases `yt-dlp/yt-dlp` secara on-demand atas tindakan pengguna (*Engine Manager*, v1.1+).

### 3.2 Rust Crates (`cargo metadata --filter-platform x86_64-pc-windows-msvc`)

- **`src-tauri` (`291` crate eksternal):**
  - `286` crate berlisensi permisif (`MIT OR Apache-2.0`: 144, `MIT`: 48, `Apache-2.0 OR MIT`: 30, `Unicode-3.0`: 18, `MIT/Apache-2.0`: 10, `Unlicense OR MIT`: 5, `BSD-3-Clause`: 4, `MIT OR Apache-2.0 OR Zlib`: 4, `(MIT OR Apache-2.0) AND Unicode-3.0`: 3, `Zlib`/kombinasi BSD/0BSD/CC0/ISC/Apache-2.0: 20). Termasuk `rusqlite 0.44` (`MIT`, membundel SQLite Public Domain) dan `lopdf 0.48` (`MIT`).
  - `5` crate transitif berlisensi **`MPL-2.0`** (ditarik oleh ekosistem `tauri`): `cssparser 0.38.0`, `cssparser-macros 0.7.1`, `dtoa-short 0.3.5`, `option-ext 0.2.0`, `selectors 0.41.0`.
  - **`0` crate** berlisensi GPL/LGPL/AGPL atau tanpa field lisensi.
  - *Interpretasi Hukum:* MPL-2.0 adalah *weak file-level copyleft* (Pasal 3.3 mengizinkan *Larger Work* berlisensi MIT selama file MPL-2.0 tidak dimodifikasi dan atribusi dipertahankan di `NOTICE`).
- **`installer/hybrid/launcher` (`93` crate eksternal):**
  - `93` crate berlisensi permisif (`MIT OR Apache-2.0`: 56, `Unicode-3.0`: 18, `MIT`: 8, `Apache-2.0 OR MIT`: 4, sisanya 7 permisif).
  - **`0` crate** copyleft (0 GPL/LGPL/AGPL/MPL).

### 3.3 Paket npm (`package-lock.json` Root & `website/package-lock.json`)

- **Root (`package-lock.json` — `174` paket total):**
  - **Runtime (`6` paket, masuk ke bundle JS aplikasi):** `@tauri-apps/api 2.13.0` (`Apache-2.0 OR MIT`), `@tauri-apps/plugin-dialog 2.9.0` (`MIT OR Apache-2.0`), `lucide-react 0.475.0` (`ISC`), `react 19.3.1` (`MIT`), `react-dom 19.3.1` (`MIT`), `scheduler 0.28.0` (`MIT`).
  - **Dev/Build-time (`168` paket, `dev=true`, tidak didistribusikan dalam binary runtime):** mayoritas `MIT`/`ISC`/`Apache-2.0`/`BSD-3-Clause`/`0BSD`/`BlueOak-1.0.0`, plus `12` paket `lightningcss* 1.33.0` (`MPL-2.0`) dan `1` paket `caniuse-lite 1.0.30001835` (`CC-BY-4.0`). **`0` paket** GPL/LGPL/AGPL.
- **Website (`website/package-lock.json` — `159` paket total):**
  - **Runtime (`3` paket):** `react 19.3.1` (`MIT`), `react-dom 19.3.1` (`MIT`), `scheduler 0.28.0` (`MIT`).
  - **Dev/Build-time (`156` paket, `dev=true`):** struktur identik dengan root (`12` `lightningcss*` `MPL-2.0`, `1` `caniuse-lite` `CC-BY-4.0`, `0` GPL/LGPL/AGPL).

### 3.4 Komponen NSIS & WebView2 Distribution

- **NSIS (`v3.10`, `D:\tools\nsis\makensis.exe`):** Skrip `installer/hybrid/nsis/jettkit-installer.nsi` hanya menggunakan header standar bawaan NSIS (`MUI2.nsh`, `FileFunc.nsh`, `LogicLib.nsh`, `nsDialogs.nsh`) dan kompresor LZMA solid (`SetCompressor /SOLID lzma`), tanpa plugin pihak ketiga tambahan. Berlisensi **`zlib/libpng License`** (permisif, tidak mengenakan kewajiban copyleft pada installer hasil kompilasi).
- **Microsoft Edge WebView2 Runtime:**
  - *Verifikasi Teknis:* Hybrid Launcher (`installer/hybrid/launcher/src/main.rs`) dan aplikasi utama (`jettkit.exe`) **tidak** membundel binary WebView2 Fixed Version dan **tidak** memodifikasi runtime Microsoft. Hybrid Launcher memeriksa Windows Registry untuk Evergreen Runtime; bila tidak tersedia, otomatis menjalankan fallback wizard NSIS native. File `src-tauri/tauri.conf.json` mencatat `webviewInstallMode.type = "downloadBootstrapper"` untuk jalur bundle standar Tauri.
  - *Interpretasi Hukum:* Tunduk pada Microsoft Software License Terms milik OS Windows 10/11 pengguna; tidak ada redistribusi binary modifikasi oleh JettKit.

### 3.5 Fonts, Icons, Illustrations & Website Assets

- **Fonts:** Verifikasi teknis pada `index.html`, `src/index.css`, `website/index.html`, dan `website/src/index.css` memastikan **0 file font pihak ketiga** (`.woff2`/`.ttf`/`.otf`) dibundel dan **0 panggilan CDN font eksternal** (Google Fonts/gstatic). Aplikasi memakai *local system font stack* (`"Geist", "Inter", "Segoe UI", system-ui, -apple-system, sans-serif`) dan website memakai `Arial, sans-serif`.
- **Icons:** Ikon UI aplikasi menggunakan `lucide-react` (`0.475.0`, lisensi **`ISC`**) serta ikon kategori & logo original JettKit (`src/assets/branding/jettkit-logo.svg`, `src/assets/icons/*.webp/*.png`, `src-tauri/icons/icon.ico`, `website/public/assets/icons/*.svg`, `website/public/assets/brand/*`).
- **Illustrations & Website Assets:** Seluruh ilustrasi (`src/assets/illustrations/`, `src/assets/onboarding/01..05.webp`, `src/assets/motion/jettkit-reveal.svg`, `website/public/assets/illustrations/01..05.webp`) merupakan aset original proyek JettKit (MIT). Folder `refrensi/` hanya acuan desain internal dan tidak pernah masuk ke bundle aplikasi, website, maupun installer.
