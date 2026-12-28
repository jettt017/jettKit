# Third-Party Licenses & Distribution Audit (JettKit v1.0.0-rc.4)

Dokumen ini merupakan audit lisensi, atribusi, kewajiban redistribusi, status penandatanganan kode (*code signing*), dan verifikasi integritas **SHA-256** untuk seluruh sidecar eksternal, pustaka Rust, paket frontend npm, serta runtime sistem yang digunakan atau dibundel dalam **JettKit** (Windows x64).

> [!IMPORTANT]
> Dokumen ini secara tegas memisahkan **3 lapisan sidecar media/downloader**:
> 1. **Bagian 2A — BtbN FFmpeg Historis (`v1.0.0-rc.1` / `v1.0.0-rc.2` & Rollback):** tetap dipertahankan sebagai catatan historis rilis RC.2 yang sudah terbit (`BLOCKED_FOR_PUBLIC_GPLV3_DISTRIBUTION`).
> 2. **Bagian 2B — JettKit Custom Minimal FFmpeg (`7.1.3`, Default untuk `v1.0.0-rc.3`+):** build minimal *reproducible* (`COMPLIANT_COMPLETE` 13/13 source + notice 3 MinGW runtime DLL).
> 3. **Bagian 2C — JettKit Custom Minimal `yt-dlp.exe` (`2026.12.12`, Default untuk `v1.0.0-rc.3`+):** build mandiri *byte-for-byte reproducible* di GitHub Actions Run `52242861600` (`CPython 3.13.17`, **OpenSSL `3.5.9` Apache-2.0**, `0` `mutagen`, `0` `curl_cffi`, `--noupx`, CycloneDX SBOM + Source Archive `5b0a48f1...`), dengan profil rollback historis `upstream` (`2026.08.19`) tetap terdokumentasi.

---

## 1. Status Code Signing & Distribusi Internal

| Atribut | Status Aktual (`v1.0.0-rc.4`) |
| --- | --- |
| **Tipe Rilis** | **Published GitHub Pre-release (`v1.0.0-rc.4`, CI-Only Canonical)** (bukan rilis publik stabil `v1.0.0`) |
| **Status Code Signing** | **Unsigned (Belum Ditandatangani Authenticode)** |
| **Dampak Windows SmartScreen** | Windows Defender SmartScreen dapat menampilkan peringatan *"Windows protected your PC"* pada mesin baru hingga sertifikat Code Signing Authenticode (OV/EV / SignPath Foundation) diterapkan sebelum rilis publik. |
| **Integritas Payload** | Hybrid Installer memverifikasi **SHA-256** NSIS Engine tertanam secara otomatis sebelum ekstraksi & instalasi. |
| **File Notice di Direktori Instalasi** | Mulai Phase 7.7.3.1 Stage 1, installer NSIS otomatis memasang `LICENSE`, `NOTICE`, `THIRD_PARTY_LICENSES.md`, serta folder `licenses\` (termasuk `LICENSE.GPLv3`, `LICENSE.GPLv2.txt`, `LICENSE.MPL-2.0.txt`, `LICENSE.APACHE-2.0.txt`, `LICENSE.PYINSTALLER.txt`, `yt-dlp-THIRD_PARTY_LICENSES.txt`, `BUNDLED_PROFILE_NOTICE.txt`, dan khusus profil `custom-minimal`: `LICENSE.GCC-EXCEPTION-3.1.txt` & `LICENSE.MINGW-W64-WINPTHREADS.txt`). |

---

## 2. Sidecar & Binary Eksternal yang Dibundel

Seluruh binary di bawah ini ditempatkan di `<install_dir>\bin\` saat instalasi (dan **tidak pernah di-commit** ke repositori Git):

### 2A. BtbN FFmpeg Historis (`v1.0.0-rc.1` / `v1.0.0-rc.2` & Rollback `-FfmpegProfile btbn`)

| Komponen | Sumber / Versi Terverifikasi | Lisensi | Kewajiban Redistribusi & Status |
| --- | --- | --- | --- |
| **FFmpeg & FFprobe (BtbN)** (`ffmpeg.exe`, `ffprobe.exe`, `avcodec-63.dll`, `avdevice-63.dll`, `avfilter-12.dll`, `avformat-63.dll`, `avutil-61.dll`, `swresample-7.dll`, `swscale-10.dll`) | `BtbN/FFmpeg-Builds` (`autobuild-2026-12-25-12-42`, `win64-gpl-shared`, `N-130772-g8f210b5753-20261225`, upstream commit `8f210b5753b1dc43261f8e0734381f7ee0bf868e`) | **GNU GPL v3.0** *(statically links ~70 external libraries including `libx264`, `libx265`, `libxvid`, `libvidstab`)* | **`BLOCKED_FOR_PUBLIC_GPLV3_DISTRIBUTION`:** Hanya untuk dokumentasi historis `v1.0.0-rc.2` dan rollback lokal darurat. Wajib menyertakan `licenses/LICENSE.GPLv3` dan *Corresponding Source* lengkap untuk ~70 pustaka statis jika didistribusikan publik. Lihat [`docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md`](docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md). |

### 2B. JettKit Custom Minimal FFmpeg (`7.1.3` — Default Profil `custom-minimal` untuk `v1.0.0-rc.3`+)

| Komponen | Sumber / Versi Terverifikasi | Lisensi | Kewajiban Redistribusi & Status |
| --- | --- | --- | --- |
| **FFmpeg & FFprobe (Custom Minimal)** (`ffmpeg.exe`, `ffprobe.exe`, `avcodec-61.dll`, `avdevice-61.dll`, `avfilter-10.dll`, `avformat-61.dll`, `avutil-59.dll`, `postproc-58.dll`, `swresample-5.dll`, `swscale-8.dll`) | `.github/workflows/build-ffmpeg-windows.yml` (Run [`52218307406`](https://github.com/jettt017/jettKit/actions/runs/52218307406), Artifact `18019157957` & CS Artifact `18018364514`), FFmpeg `7.1.3` (`--enable-gpl --enable-version3 --disable-nonfree --disable-autodetect`), menautkan statis **13/13** pustaka/header terpin (`ffmpeg`, `zlib 1.3.1`, `x264`, `x265 4.4`, `libvpx 1.15.2`, `LAME 3.100`, `Opus 1.5.2`, `libogg 1.3.5`, `libvorbis 1.3.7`, `dav1d 1.5.2`, `nv-codec-headers 12.2.72.0`, `AMF 1.4.36`, `libvpl 2.18.0`) | **GNU GPL v3.0 (`GPL-3.0-only`)** | **`COMPLIANT_COMPLETE` (13/13):** Seluruh 13 tarball sumber, SHA-256, skrip build, `ffmpeg -buildconf`, dan 13 lisensi upstream terverifikasi oleh `scripts/verify-corresponding-source.ps1 -Mode minimal -RequireArchive -FailOnBlockedCompliance`. Wajib mendistribusikan `licenses/LICENSE.GPLv3` bersama installer dan mengunggah `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz` + `.sha256` berdampingan dengan rilis `v1.0.0-rc.3`+. JettKit memanggil FFmpeg/FFprobe sebagai proses CLI terpisah (*aggregate*). |
| **MinGW-w64 / GCC Runtime DLLs** (`libgcc_s_seh-1.dll`, `libstdc++-6.dll`, `libwinpthread-1.dll`) | Toolchain MSYS2 UCRT64 (`gcc 16.2.0 Rev9`), dibundel otomatis ke `bin\` oleh `build-minimal-ffmpeg.sh` | `libgcc_s_seh-1.dll` & `libstdc++-6.dll`: **GPL-3.0-or-later WITH GCC-exception-3.1**; `libwinpthread-1.dll`: **MIT AND BSD-3-Clause-Clear** | Wajib menyertakan `licenses/LICENSE.GCC-EXCEPTION-3.1.txt` dan `licenses/LICENSE.MINGW-W64-WINPTHREADS.txt` di installer (sudah otomatis dipasang untuk profil `custom-minimal`). Skrip `build-minimal-ffmpeg.sh` juga diperbarui agar menyalin kedua lisensi & metadata `pacman -Q` pada build FFmpeg berikutnya. |

### 2C. JettKit Custom Minimal `yt-dlp.exe` (`2026.12.12` — Default) & Sidecar Non-FFmpeg Lainnya

| Komponen | Sumber / Versi Terverifikasi | Lisensi | Kewajiban Redistribusi & Status |
| --- | --- | --- | --- |
| **yt-dlp (Custom Minimal — Default)** (`yt-dlp.exe`, `19.437.990` B / `18,54 MiB`) | `.github/workflows/build-minimal-ytdlp.yml` (Run [`52242861600`](https://github.com/jettt017/jettKit/actions/runs/52242861600), Artifact `18029500636`, Source Archive `18027883683` SHA-256 `5b0a48f1...`), `yt-dlp 2026.12.12` (`86991dfea...`), `CPython 3.13.17`, **OpenSSL `3.5.9` (`Apache-2.0`)**, `PyInstaller 6.22.3` (`--noupx`, **`BYTE_FOR_BYTE_REPRODUCIBLE`**) | **Komposit (0 strong-copyleft runtime):** `yt-dlp` (`Unlicense`), `PyInstaller 6.22.3` bootloader (`GPL-2.0-or-later WITH Bootloader-exception`), `certifi 2026.11.20` (`MPL-2.0`), `CPython 3.13.17` (`PSF-2.0`), **`OpenSSL 3.5.9` (`Apache-2.0`)**, `requests 2.34.2` (`Apache-2.0`), `urllib3 2.8.0` (`MIT`), `charset-normalizer 3.5.3` (`MIT`), `idna 3.21` (`BSD-3-Clause`), `pycryptodomex 3.24.2` (`BSD-2-Clause`/PD), `brotli 1.2.1` (`MIT`), `yt-dlp-ejs 0.9.0` (`Unlicense`/`MIT`/`ISC`), `libffi-8.dll` (`MIT`), `sqlite3.dll` (PD), `Microsoft Distributable Code`. **`mutagen` (`GPL-2.0+`), `curl_cffi`/`libcurl-impersonate`, `websockets`, dan `OpenSSL 1.1.1t` EOL dihapus 100%.** | **`TECHNICALLY_VERIFIED_CUSTOM_MINIMAL` (Lulus `check-release-compliance.ps1 -Target public-release` bersama arsip sumber & metadata Run `52242861600`):** 11/11 source tarball (yt-dlp, CPython, 8 runtime sdists, PyInstaller), CycloneDX SBOM, `build-provenance.json`, `license-inventory.json`, `inspection-report.json`, dan notice installer (`yt-dlp-THIRD_PARTY_LICENSES.txt`, `LICENSE.APACHE-2.0.txt`, `LICENSE.MPL-2.0.txt`, `LICENSE.PYINSTALLER.txt`, `LICENSE.GPLv2.txt`) terverifikasi penuh. JettKit memanggil `yt-dlp.exe` sebagai proses CLI terpisah (*aggregate*). *(Profil rollback historis `-YtDlpProfile upstream` `2026.08.19` tetap berstatus `PARTIAL_UPSTREAM_BINARY_PROVENANCE` dan fail-closed pada `public-release`.)* |
| **PDFium** (`pdfium.dll`, `7.876.608` B) | `bblanchon/pdfium-binaries` (`chromium/8230` win-x64, `7,51 MiB`) | **Apache-2.0 AND BSD-3-Clause** | **READY** — Wajib mempertahankan pemberitahuan hak cipta (`NOTICE`, `licenses/LICENSE.APACHE-2.0.txt`). |
| **Microsoft Edge WebView2 Runtime** | Sistem Windows 10/11 (Evergreen Runtime) | **Microsoft Software License Terms** | **READY** — Tidak dimodifikasi dan tidak dibundel ulang sebagai binary modifikasi; fallback NSIS native tersedia. |
| **NSIS (Nullsoft Scriptable Install System)** | NSIS `v3.10` (Engine installer) | **zlib/libpng License** | **READY** — Bebas didistribusikan sebagai stub installer `.exe` tanpa kewajiban copyleft pada aplikasi yang dipasang. |

---

## 3. Checksum SHA-256 Artefak RC.4 Kanonik & Profil Sidecar

### A. Artefak Installer Kanonik `v1.0.0-rc.4` (GitHub Actions CI Run `#52297846695` — Published Pre-release & Website)

| File | Ukuran | SHA-256 |
| --- | ---: | --- |
| `JettKit-Setup-1.0.0-rc.4-x64.exe` | `42.516.649` B (`40,55 MiB`) | `2d8bda439578eeef5faaf7f53374d3cd9a5bb3f225de1d238ab66537d6ca7fb4` |
| `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz` | `50.298.994` B (`47,97 MiB`) | `d2ab7d1a03807a21700f479e9db8b14efbc8992a7280bd83c12627c6b34afe92` |
| `JettKit-ytdlp-Minimal-Source-Archive.tar.gz` | `47.252.901` B (`45,06 MiB`) | `5b0a48f1364e29ddedbdb35c2cd9fce10df8646eb8a2021f6f6fd3ba2f7cdb89` |
| `JettKit-ytdlp-Minimal-1.0.0-rc.4-sbom.cdx.json` | `11.828` B (`11,55 KiB`) | `94e96935b55400f397209339fd7dde4348fcf880c0572f6d61595c991b2461fb` |
| `JettKit-Third-Party-Licenses-1.0.0-rc.4.zip` | `53.897` B (`52,63 KiB`) | `8796c3c794c8c32c923f94f8e71b233e6652d24e44db067bd53a48275804d6b2` |

*(Catatan rollback: Pre-release sebelumnya [`v1.0.0-rc.3`](https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.3) (`JettKit-Setup-1.0.0-rc.3-x64.exe`, `42.335.821` B / `40,37 MiB`, SHA-256 `0db47e8655932b02c6c243da47b0a2abe835728bbd7ab12436e3087d91cd3e77`) tetap dipertahankan utuh sebagai rollback release. Installer lama `JettKit-Setup-1.0.0-rc.2-x64.exe` (`87.015.031` B / `82,98 MiB`, SHA-256 `4f6142f9d0e6b6e1a18244eec670e9b6aa479249b744effb57f39ea820a5afb4`) telah ditarik melalui Opsi A pada 28 Desember 2026; lihat [`docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md`](docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md).)*

### B. Sidecar Bundled — Profil Default `custom-minimal` (`scripts/sidecar-manifest.json` Schema v3, 15 File)

| File Sidecar | Ukuran (Bytes) | SHA-256 |
| --- | ---: | --- |
| `ffmpeg.exe` | `386.560` | `573d6c690adec50b0ca3d5bd8f6d413314a173d83aed8683ad3d5d515052a442` |
| `ffprobe.exe` | `203.776` | `6333052479205ccebf4621e912b4076075b604c21773aaff6d1297b849c561e8` |
| `avcodec-61.dll` | `32.031.232` | `e5257ad3a2b5519f658e22f441edbb9d368bfd050c6d86ccc0ad3290817d7a4f` |
| `avdevice-61.dll` | `65.536` | `47cc1348aa5c8d1c83a71107b300d5582cec9c701d594b2bef66d0f53602501c` |
| `avfilter-10.dll` | `4.915.200` | `d0e08b8a6c2db6d21e6019e2d2a0e096914041feceec99124771a6ba12a4c225` |
| `avformat-61.dll` | `2.353.152` | `6c0af664aa88df74e0fba9172dcd4055f7c9206e121406fc2a4a8c3834e05781` |
| `avutil-59.dll` | `1.444.352` | `b6c1b13c8547c9cc7203973c36afd2ea763c8d9a7562a5e538a95dadee2df42c` |
| `postproc-58.dll` | `80.384` | `ef612382398952fa4551d928fd8a8ca80d3b547af87e3a9050dde9ede6324f79` |
| `swresample-5.dll` | `119.808` | `f87c500a998e7c2b1348ef771320dd10d8b9c32d0a602bdb4e87d8d9ef5be980` |
| `swscale-8.dll` | `658.432` | `3d182d6628262596ef13c14ef846c9bc2a294058daa09513180002cd0d1c34e3` |
| `libgcc_s_seh-1.dll` | `142.827` | `be9b0aba1ac0da55fd899a0467281e0617091d0e6800f669a62bea75e02b07d7` |
| `libstdc++-6.dll` | `2.659.194` | `5dddfa2e7086725b427e9953e1462fc28bde40caff50882a6db583e5c4509708` |
| `libwinpthread-1.dll` | `73.341` | `1070b545a15ba4a15b03b5dd2a20052a2536099a9c6e1aa189db38726231e060` |
| `pdfium.dll` | `7.876.608` | `1e87882fd4e480fc1ced12d6fb5c1b39f0d920f00a228832422cc8bbc128cb8f` |
| `yt-dlp.exe` | `19.437.990` | `bf35c22ae2e9c926f4923b90631a52c4a5801c3724ae5949ae36ad477227c2dd` |

*(Checksum lengkap 9 file FFmpeg BtbN historis `v1.0.0-rc.2` tetap tercatat pada `scripts/sidecar-manifest.json` di bawah `ffmpegProfiles.btbn` dan di [`docs/DEPENDENCY_LICENSE_AUDIT.md`](docs/DEPENDENCY_LICENSE_AUDIT.md) §2A.)*

---

## 4. Pustaka Backend Rust (`src-tauri/Cargo.toml`)

Seluruh crate Rust inti menggunakan lisensi permisif yang kompatibel dengan distribusi desktop (plus `5` crate transitif `MPL-2.0` tak termodifikasi via Tauri yang dicatat di `NOTICE`):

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

## 6. Status Kepatuhan Menuju Rilis Publik `v1.0.0`

1. **Notice & Lisensi di Direktori Instalasi:** **SELESAI** — Installer NSIS otomatis memasang `LICENSE`, `NOTICE`, `THIRD_PARTY_LICENSES.md`, serta `licenses\*` yang akurat mengikuti profil FFmpeg yang dibundel.
2. **Corresponding Source FFmpeg GPLv3 (`v1.0.0-rc.3`+):** **SELESAI (`COMPLIANT_COMPLETE`)** via Custom Minimal FFmpeg `7.1.3` (13/13 source + notice MinGW runtime). Remediasi rilis historis RC.1/RC.2 ditetapkan ke **Opsi A** (takedown aset binary lama saat `v1.0.0-rc.3` terbit; lihat [`docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md`](docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md)).
3. **Kepatuhan Distribusi `yt-dlp.exe` (`v1.0.0-rc.3`+):** **SELESAI SECARA TEKNIS (`TECHNICALLY_VERIFIED_CUSTOM_MINIMAL`, lulus `check-release-compliance.ps1 -Target public-release`)** via Custom Minimal `yt-dlp.exe` `2026.12.12` (Run `52242861600`, `CPython 3.13.17`, OpenSSL `3.5.9` `Apache-2.0`, `0` `mutagen`, `0` `curl_cffi`, `BYTE_FOR_BYTE_REPRODUCIBLE`, Source Archive `5b0a48f1...`, CycloneDX SBOM & build provenance). Profil rollback `upstream` tetap fail-closed untuk rilis publik.
4. **Code Signing Authenticode:** **PENDING** — Pengajuan SignPath Foundation menunggu konfirmasi & pengiriman formulir oleh pemilik.
