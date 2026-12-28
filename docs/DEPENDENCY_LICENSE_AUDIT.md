# Dependency License Audit & Distribution Compliance Report (JettKit v1.0.0-rc.2 → Pre-RC.3)

**Audit Date:** 28 Desember 2026 (WIB · diperbarui pada Phase 7.7.4 Stage 3)  
**Target Baseline:** `v1.0.0-rc.2` (published) → Pre-RC.3 Readiness (Windows x64)  
**Project License (Original Code):** MIT License (`LICENSE`, `Copyright (c) 2026 Gani Abi Saputra Van Sigu`)  
**Public Distribution License Compliance Status:**
- **Published `v1.0.0-rc.2` (BtbN FFmpeg + Upstream `yt-dlp`):** **`BLOCKED_FOR_PUBLIC_GPLV3_DISTRIBUTION`** *(Keputusan resmi pemilik: **Opsi A** — takedown aset binary RC.1/RC.2 saat `v1.0.0-rc.3` terbit; lihat §2A & [`docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md`](RC2_CORRESPONDING_SOURCE_OBLIGATION.md))*
- **Pre-RC.3 Custom Minimal FFmpeg (`7.1.3`):** **`COMPLIANT_COMPLETE` (13/13 sources + MinGW runtime notices)** *(Run `52218307406`, lihat §2B)*
- **Pre-RC.3 Custom Minimal `yt-dlp.exe` (`2026.12.12`, Default):** **`TECHNICALLY_VERIFIED_CUSTOM_MINIMAL` — Lulus `check-release-compliance.ps1 -Target public-release`** *(Run `52242861600`, CPython `3.13.17`, OpenSSL `3.5.9` `Apache-2.0`, `0` `mutagen`, `0` `curl_cffi`, `BYTE_FOR_BYTE_REPRODUCIBLE`, Source Archive `5b0a48f1...`, CycloneDX SBOM & build provenance; lihat §2D)*
- **Legacy Rollback `yt-dlp.exe` (`2026.08.19`, `-YtDlpProfile upstream`):** **`PARTIAL_UPSTREAM_BINARY_PROVENANCE`** *(fail-closed pada `-Target public-release`; lihat §2C)*

> [!IMPORTANT]
> **Pemisahan Verifikasi Teknis vs Interpretasi Hukum:**  
> Dokumen ini secara ketat memisahkan **Verifikasi Teknis** (fakta empiris yang diamati langsung dari binary aktual, PyInstaller CArchive/PYZ, `ffmpeg -buildconf`, `dll-imports.txt`, `cargo metadata`, `package-lock.json`, skrip NSIS, dan hash SHA-256) dari **Interpretasi Hukum** (ringkasan kewajiban lisensi open-source secara umum berdasarkan teks lisensi resmi). Bagian Interpretasi Hukum **bukan merupakan nasihat hukum resmi (*not formal legal advice*)**.

---

## 1. Ringkasan Eksekutif & Status Kepatuhan

| Lapisan Distribusi | Jumlah Komponen | Hasil Verifikasi Teknis | Status Kepatuhan Distribusi Publik |
| --- | ---: | --- | --- |
| **Source Code Original JettKit** | 1 repo | MIT License aktif (`LICENSE`), seluruh manifest tersinkron | **READY** |
| **FFmpeg BtbN (Historis RC.2 / Rollback)** | 9 file (`193,35 MiB`) | `GPL-3.0-only`, `--pkg-config-flags=--static`, `76` flag `--enable-*` (`~70` pustaka eksternal static-linked ke 7 DLL) | **`BLOCKED`** *(hanya historis RC.2 & rollback; lihat §2A)* |
| **FFmpeg Custom Minimal (Default RC.3+)** | 13 file (`43,04 MiB`) | FFmpeg `7.1.3` (`GPL-3.0-only`), 13/13 source tarball + SHA-256 + lisensi terverifikasi Run `52218307406` + 3 MinGW-w64 runtime DLLs (`GCC-exception-3.1` & `MIT/BSD-3-Clause-Clear`) | **`COMPLIANT_COMPLETE`** *(13/13 FFmpeg/codec + notice MinGW runtime di installer; lihat §2B)* |
| **PDFium (`pdfium.dll`)** | 1 file (`7,51 MiB`) | `chromium/8230`, `Apache-2.0 AND BSD-3-Clause`, SHA-256 cocok | **READY** *(notice & `LICENSE.APACHE-2.0.txt` terpasang di installer)* |
| **yt-dlp Custom Minimal (Default RC.3+)** | 1 file (`18,54 MiB`, 130 CArchive entries + PYZ) | `2026.12.12` (`86991dfea...`), Run `52242861600`, `CPython 3.13.17`, **OpenSSL `3.5.9` (`Apache-2.0`)**, `PyInstaller 6.22.3` (`--noupx`, **`BYTE_FOR_BYTE_REPRODUCIBLE`**), 8 runtime packages (`certifi`, `requests`, `urllib3`, `charset-normalizer`, `idna`, `pycryptodomex`, `brotli`, `yt-dlp-ejs`), **`0` `mutagen`, `0` `curl_cffi`, `0` `websockets`, `0` OpenSSL 1.1** | **`COMPLIANT_COMPLETE` (Teknis & Gate `public-release` PASS)** *(11/11 source archive `5b0a48f1...`, CycloneDX SBOM, build provenance, `0` strong-copyleft runtime; lihat §2D)* |
| **yt-dlp Upstream (Historis RC.2 / Rollback)** | 1 file (`17,01 MiB`, 151 CArchive entries + PYZ) | `2026.08.19` (`594bd50c2`), PyInstaller `6.22.0` `win_exe` (CPython `3.10.11`, OpenSSL `1.1.1t`, `mutagen 1.48.1` `GPL-2.0-or-later`, `certifi 2026.07.22` `MPL-2.0`, `curl_cffi 0.16.0` + `libcurl-impersonate 8.21.0`) | **`PARTIAL_UPSTREAM_BINARY_PROVENANCE` (`BLOCKED` untuk `public-release`)** *(hanya historis RC.2 & rollback `-YtDlpProfile upstream`; lihat §2C)* |
| **Rust Backend (`src-tauri`, win64)** | 291 crate eksternal | `286` permisif + `5` transitif `MPL-2.0` tak termodifikasi, `0` GPL/LGPL/AGPL | **READY** *(atribusi MPL-2.0 di `NOTICE` & `licenses/LICENSE.MPL-2.0.txt`)* |
| **Hybrid Launcher (`installer/hybrid/launcher`)** | 93 crate eksternal | `93` permisif (`MIT`/`Apache-2.0`/`Unicode-3.0`/dll.), `0` copyleft | **READY** |
| **npm Frontend Root (`package-lock.json`)** | 174 paket (`6` runtime) | Runtime: `MIT`, `ISC`, `Apache-2.0 OR MIT`; `MPL-2.0`/`CC-BY-4.0` hanya `dev=true` | **READY** |
| **npm Website (`website/package-lock.json`)** | 159 paket (`3` runtime) | Runtime: `MIT` (`react`, `react-dom`, `scheduler`); `MPL-2.0`/`CC-BY-4.0` hanya `dev=true` | **READY** |
| **NSIS Installer Engine** | `v3.10` | `zlib/libpng License` (`MUI2`, `FileFunc`, `LogicLib`, `nsDialogs`, LZMA stub) | **READY** |
| **Microsoft Edge WebView2** | Sistem Windows | Evergreen Runtime milik OS (tidak dibundel ulang / tidak dimodifikasi); fallback NSIS native tersedia | **READY** |
| **Fonts, Icons, Illustrations, Website Assets** | Aset lokal | 0 file font pihak ketiga dibundel, 0 Google Fonts CDN; ikon `lucide-react` (`ISC`) + aset original JettKit (`MIT`) | **READY** |

---

## 2A. Audit FFmpeg Historis BtbN (`v1.0.0-rc.1` / `v1.0.0-rc.2` & Rollback)

- **Identitas Binary:** `BtbN/FFmpeg-Builds` (`autobuild-2026-12-25-12-42`, `ffmpeg-N-130772-g8f210b5753-win64-gpl-shared.zip`, commit build-scripts `a205323295fe2ab7b3b7c459c73cd5b025fdce48`, upstream FFmpeg `8f210b5753b1dc43261f8e0734381f7ee0bf868e`), `9` file (`193,35 MiB`), `--enable-gpl --enable-version3 --pkg-config-flags=--static`.
- **Status Jujur:** **`BLOCKED_FOR_PUBLIC_GPLV3_DISTRIBUTION`**. Sekitar ~70 pustaka eksternal di-link statis ke 7 DLL FFmpeg dan ~65 di antaranya tidak diarsipkan mandiri pada rilis RC.1/RC.2. Gate `scripts/verify-corresponding-source.ps1 -Mode legacy-btbn -FailOnBlockedCompliance` sengaja gagal (`exit 1`).
- **Remediasi:** Lihat [`docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md`](RC2_CORRESPONDING_SOURCE_OBLIGATION.md) (opsi unpublish/takedown aset binary RC.1/RC.2 saat RC.3 terbit).

---

## 2B. Re-Audit Custom Minimal FFmpeg `7.1.3` (Run `52218307406` — Default untuk `v1.0.0-rc.3`+)

### Verifikasi Teknis Silang 13/13 Source & 13/13 File Binary Bundle (Phase 7.7.3.1 Stage 1)

Pemeriksaan ulang langsung terhadap artefak Run [`52218307406`](https://github.com/jettt017/jettKit/actions/runs/52218307406) di `D:\temp\ffmpeg-reaudit`:
- **Corresponding Source Artifact (`18018364514`):** `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz` (`50.298.994` B, SHA-256 `d2ab7d1a03807a21700f479e9db8b14efbc8992a7280bd83c12627c6b34afe92`).
- **Binary Bundle Artifact (`18019157957`):** `JettKit-FFmpeg-Minimal-win64-gpl.zip` (`17.712.674` B, SHA-256 `501dc49ca2b0d485e7ecdc777885b34b8c4ca1f3f856c6061d0e0652756cb9ac`).
- **Hasil Fail-Closed Gate:** `scripts/verify-corresponding-source.ps1 -Mode minimal -RequireArchive -FailOnBlockedCompliance -SidecarDir src-tauri/resources/sidecars` → **`0` failures**, 12/12 flag eksternal live `ffmpeg.exe -buildconf` cocok 100% dengan arsip, `--enable-nonfree` absen, `--enable-gpl --enable-version3` hadir:
  1. `ffmpeg` `7.1.3` (`GPL-3.0-only`) — core tarball + `ffmpeg-LICENSE.txt` + `LICENSE.GPLv3`
  2. `zlib` `1.3.1` (`Zlib`, `--enable-zlib`)
  3. `x264` `0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee` (`GPL-2.0-or-later`, `--enable-libx264`)
  4. `x265` `4.4` (`GPL-2.0-or-later`, `--enable-libx265`)
  5. `libvpx` `1.15.2` (`BSD-3-Clause`, `--enable-libvpx`)
  6. `lame` `3.100` (`LGPL-2.0-or-later`, `--enable-libmp3lame`)
  7. `opus` `1.5.2` (`BSD-3-Clause`, `--enable-libopus`)
  8. `libogg` `1.3.5` (`BSD-3-Clause`, dependensi transitif `libvorbis`)
  9. `libvorbis` `1.3.7` (`BSD-3-Clause`, `--enable-libvorbis`)
  10. `dav1d` `1.5.2` (`BSD-2-Clause`, `--enable-libdav1d`)
  11. `nv-codec-headers` `12.2.72.0` (`MIT`, `--enable-ffnvcodec`, `--enable-nvenc`)
  12. `amf` `1.4.36` (`MIT`, `--enable-amf`)
  13. `libvpl` `2.18.0` (`MIT`, `--enable-libvpl`)

### Temuan Re-Audit pada 3 MinGW-w64 Runtime DLLs & Perbaikannya

Inspeksi `metadata/dll-imports.txt` dan 13 file dalam `bin/` dari Artifact `18019157957` mengonfirmasi bahwa selain 10 binary FFmpeg (`ffmpeg.exe`, `ffprobe.exe`, 8 DLL `av*/postproc/sw*`), bundle menyertakan **3 DLL runtime MinGW-w64/GCC** dari MSYS2 UCRT64 (`gcc 16.2.0 Rev9`):

| File Runtime (`bin\`) | Ukuran | Di-import Oleh | Lisensi Upstream | Temuan Gap pada Run `52218307406` & Remediasi Stage 1 |
| --- | ---: | --- | --- | --- |
| `libgcc_s_seh-1.dll` | `142.827` B | `ffmpeg.exe`, `avfilter-10.dll` | **GPL-3.0-or-later WITH GCC-exception-3.1** | **Gap ditemukan:** Teks *GCC Runtime Library Exception 3.1* belum ada di `licenses/` tarball CS Run `52218307406`. **Perbaikan Stage 1:** Menambahkan `licenses/LICENSE.GCC-EXCEPTION-3.1.txt` ke repo & NSIS installer (profil `custom-minimal`), serta memperbarui `scripts/ffmpeg-build/build-minimal-ffmpeg.sh` agar build FFmpeg berikutnya otomatis menyalin `gcc-runtime-library-exception-3.1.txt` & versi `pacman -Q` ke tarball CS. |
| `libstdc++-6.dll` | `2.659.194` B | `avcodec-61.dll`, `avfilter-10.dll`, `avutil-59.dll` | **GPL-3.0-or-later WITH GCC-exception-3.1** | Sama dengan di atas (`GCC-exception-3.1` mencakup distribusi target code runtime GCC bersama binary hasil kompilasi GCC). |
| `libwinpthread-1.dll` | `73.341` B | `avcodec-61.dll`, `avutil-59.dll` | **MIT AND BSD-3-Clause-Clear** | **Gap ditemukan:** Teks lisensi MinGW-w64 `winpthreads` (`COPYING`) belum ada di `licenses/` tarball CS Run `52218307406`. **Perbaikan Stage 1:** Menambahkan `licenses/LICENSE.MINGW-W64-WINPTHREADS.txt` ke repo & NSIS installer (profil `custom-minimal`), serta memperbarui `build-minimal-ffmpeg.sh` untuk build berikutnya. |

- **Penilaian Jujur:** Untuk 13/13 source FFmpeg & codec/header eksternal, kepatuhan GPLv3 berstatus **`COMPLIANT_COMPLETE`**. Untuk 3 DLL MinGW runtime pada Run `52218307406`, kewajiban notice & teks lisensi `GCC-exception-3.1` + `MIT/BSD-3-Clause-Clear` kini dipenuhi langsung di installer (`licenses\`) dan akan otomatis masuk ke tarball CS pada build FFmpeg berikutnya (atau dapat dihilangkan seluruhnya pada iterasi berikutnya jika static linking `x265`/`libvpl` disetel agar 0 MinGW DLL).

---

## 2C. Audit Penuh Binary Aktual `yt-dlp.exe` (PyInstaller Composite Executable)

### A. Verifikasi Teknis: Inspeksi Langsung PyInstaller CArchive, PYZ, DLL, & `dist-info`

Inspeksi binary langsung terhadap `src-tauri/resources/sidecars/yt-dlp.exe` (`17.840.399` B, SHA-256 `66674953fe251b89f4d08c5f0e35e0728679bd67ab3d7d05c0562af101dd3e7a`, cocok 100% dengan `SHA2-256SUMS` resmi rilis `yt-dlp/yt-dlp` `2026.08.19`):
- **Struktur PyInstaller:** PE Bootloader Stub (`188.416` B), CArchive PKG (`17.651.983` B, `151` entri TOC: `139` binary/data, `5` script, `5` module, `1` option, `1` `PYZ.pyz` berukuran `7.059.909` B), `base_library.zip` (`880.569` B), serta `THIRD_PARTY_LICENSES.txt` internal (`248.243` B / `4.694` baris).
- **Koreksi Temuan CArchive vs `THIRD_PARTY_LICENSES.txt` Internal `yt-dlp.exe`:**
  - Tiga komponen benar-benar ada di dalam `yt-dlp.exe` tetapi **tidak memiliki section** di `THIRD_PARTY_LICENSES.txt` bawaan `yt-dlp.exe`: **`PyInstaller 6.22.0` bootloader** (`188.416` B PE stub + `pyimod01..04`), **`libffi-7.dll`** (`32.792` B, `MIT`), dan **`typing_extensions`** (`PSF-2.0` di `PYZ.pyz`). Ketiganya kini dicatat eksplisit oleh JettKit.
  - Sebaliknya, komponen Linux-only yang tercantum di `THIRD_PARTY_LICENSES.txt` bawaan `yt-dlp.exe` (`ncurses`, `GNU Readline`, `libstdc++`, `libgcc`, `libuuid`, `libintl`, `libidn2`, `libunistring`, `SecretStorage`, `cryptography`, `Jeepney`, `OpenSSL 3.0+`, `Tornado`, `httpx`) **terbukti absen** dari binary Windows x64 `yt-dlp.exe`.

### B. Inventaris Lengkap & Status Provenance Jujur per Komponen

| Komponen Aktual dalam `yt-dlp.exe` | Versi / Bukti Empiris | Lisensi | Kewajiban Utama | Status Provenance Jujur |
| --- | --- | --- | --- | --- |
| `yt-dlp` core | `2026.08.19` (`594bd50c2`) | `Unlicense` | Public Domain (source tarball terpin & terverifikasi SHA-256) | **`PROVEN`** |
| **`mutagen`** | **`1.48.1`** (dalam `PYZ.pyz`) | **`GPL-2.0-or-later`** | **Strong Copyleft:** Teks GPLv2 + *Corresponding Source* (`mutagen-1.48.1.tar.gz` terpin & terverifikasi SHA-256) | **`PROVEN`** *(pure Python sdist)* |
| **`certifi`** | **`2026.07.22`** (`certifi\cacert.pem`) | **`MPL-2.0`** | **Weak Copyleft:** Teks MPL-2.0 + source (`certifi-2026.7.22.tar.gz` terpin & terverifikasi SHA-256) | **`PROVEN`** *(pure Python + PEM)* |
| `requests` | `2.34.2` | `Apache-2.0` | Notice + `LICENSE.APACHE-2.0.txt` (`requests-2.34.2.tar.gz` terpin) | **`PROVEN`** *(pure Python)* |
| `urllib3` | `2.7.0` | `MIT` | Notice (`urllib3-2.7.0.tar.gz` terpin) | **`PROVEN`** *(pure Python)* |
| `yt_dlp_ejs` | `0.8.0` (`core.min.js`, `lib.min.js`) | `Unlicense` (+ Meriyah `ISC`, Astring `MIT`) | Notice Meriyah/Astring (`yt_dlp_ejs-0.8.0.tar.gz` terpin) | **`PROVEN`** *(pure Python + JS)* |
| **`PyInstaller` bootloader** | **`6.22.0`** (`pyproject.toml` pin; PE stub `188.416` B) | **`GPL-2.0-or-later WITH Bootloader-exception`** | Teks `LICENSE.PYINSTALLER.txt` + source (`pyinstaller-6.22.0.tar.gz` terpin), namun PE stub tidak direproduksi dari source oleh JettKit | **`PARTIAL_UPSTREAM_BINARY`** |
| `CPython` & stdlib C exts | `3.10.11` (`python310.dll`, `_bz2.pyd`, `_lzma.pyd`, `pyexpat.pyd`, `_decimal.pyd`, `zlib`) | `PSF-2.0` + `bzip2-1.0.6` + `0BSD` + `MIT` + `BSD-2-Clause` + `Zlib` | Notice lengkap (`Python-3.10.11.tar.xz` terpin), namun DLL/PYD adalah build MSVC `python.org` | **`PARTIAL_UPSTREAM_BINARY`** |
| **`OpenSSL`** | **`1.1.1t`** (`libcrypto-1_1.dll`, `libssl-1_1.dll`) | **`OpenSSL AND SSLeay`** | Notice historis + **friksi kompatibilitas GPL** tanpa linking exception (`openssl-1.1.1t.tar.gz` terpin, namun DLL build `python.org`) | **`PARTIAL_UPSTREAM_BINARY`** |
| `SQLite` | `3.40.1` (`sqlite3.dll`) | `Public Domain` | Tidak ada kewajiban copyleft; binary berasal dari `python.org` | **`PARTIAL_UPSTREAM_BINARY`** |
| `curl_cffi` + `libcurl-impersonate` | `0.16.0` + `libcurl-impersonate-ec8ead0e422fe4ae62a99233a63f6007.dll` (`3,88 MB`, `libcurl/8.21.0-IMPERSONATE`) | `MIT` + `curl` + `BoringSSL` + `nghttp2/ngtcp2/nghttp3` (`MIT`) + `zstd` (`BSD-3-Clause`) + `brotli` (`MIT`) | Notice permisif lengkap di `yt-dlp-THIRD_PARTY_LICENSES.txt`; namun DLL adalah Delvewheel prebuilt tanpa exact commit-to-binary provenance | **`UNPROVEN_UPSTREAM_BINARY`** |
| `pycryptodomex`, `brotli`, `websockets` | `3.23.0` (42 `.pyd`), `1.2.0` (`_brotli.pyd`), `16.1.1` (`speedups.pyd`) | `BSD-2-Clause`/PD, `MIT`, `BSD-3-Clause` | Notice permisif + sdist terpin; ekstensi `.pyd` berasal dari prebuilt PyPI wheels | **`UNPROVEN_UPSTREAM_BINARY`** |
| `libffi`, `cffi`, `pycparser`, `charset_normalizer`, `idna`, `typing_extensions` | `libffi-7.dll`, `_cffi_backend.pyd`, `charset_normalizer/cd,md.pyd`, PYZ | `MIT`, `BSD-3-Clause`, `PSF-2.0` | Notice permisif terdokumentasi di `NOTICE` & `THIRD_PARTY_LICENSES.md`; binary `.dll`/`.pyd` prebuilt upstream | **`UNPROVEN_UPSTREAM_BINARY`** |
| `Microsoft Distributable Code` | `VCRUNTIME140.dll`, `ucrtbase.dll`, 42 `api-ms-win-*` DLLs | Microsoft Distributable Code Terms (Proprietary) | Notice Microsoft dalam `yt-dlp-THIRD_PARTY_LICENSES.txt` | **`SYSTEM_RUNTIME_PROPRIETARY_NOTICE`** |

### C. Pemisahan Tegas: Kesiapan Teknis vs Kepatuhan Distribusi yang Masih Terbuka

1. **Yang SUDAH TERBUKTI & TEROTOMASI (Stage 1):**
   - Seluruh 13 komponen sumber utama `yt-dlp` (termasuk `yt-dlp 2026.08.19`, `mutagen 1.48.1`, `certifi 2026.07.22`, `PyInstaller 6.22.0`, `CPython 3.10.11`, `OpenSSL 1.1.1t`) dipinned dengan SHA-256 aktual di `scripts/ytdlp-compliance-sources.json`, diotomasi oleh `scripts/prepare-ytdlp-compliance.ps1`, diverifikasi oleh `scripts/verify-ytdlp-compliance.ps1`, dan diuji unit test di `scripts/test-ytdlp-compliance-gate.ps1`.
   - Installer NSIS kini otomatis mengekstrak `yt-dlp-THIRD_PARTY_LICENSES.txt` dari `yt-dlp.exe` dan memasangnya bersama `LICENSE.GPLv2.txt`, `LICENSE.PYINSTALLER.txt`, `LICENSE.MPL-2.0.txt`, `NOTICE`, dan `THIRD_PARTY_LICENSES.md`.
2. **Yang BELUM DAPAT DIBUKTIKAN 100% Tanpa Rebuild `yt-dlp.exe` Sendiri (Masih Terbuka untuk `v1.0.0` Stabil):**
   - Menambahkan tarball source `mutagen 1.48.1` saja **tidak** otomatis membuktikan 100% *exact binary-to-source provenance* untuk seluruh executable komposit `yt-dlp.exe` (bootloader PyInstaller `188 KB`, MSVC CPython/OpenSSL DLLs, prebuilt wheel `libcurl-impersonate`).
   - Kombinasi **`mutagen 1.48.1` (`GPL-2.0-or-later`)** dan **`OpenSSL 1.1.1t` (`OpenSSL/SSLeay` tanpa Apache-2.0)** dalam satu binary PyInstaller menyisakan friksi lisensi historis.
   - **Resolusi Phase 7.7.4 (TERLAKSANA):** Rekomendasi di atas telah diimplementasikan penuh melalui `.github/workflows/build-minimal-ytdlp.yml` (Run [`52242861600`](https://github.com/jettt017/jettKit/actions/runs/52242861600)) dan menjadi profil default `custom-minimal` (lihat §2D di bawah).

---

## 2D. Audit Custom Minimal `yt-dlp.exe` (`2026.12.12` — Run `52242861600`, Default untuk `v1.0.0-rc.3`+)

- **Identitas & Provenance CI:** Dibangun mandiri di GitHub Actions `windows-latest` via `.github/workflows/build-minimal-ytdlp.yml` (Run [`52242861600`](https://github.com/jettt017/jettKit/actions/runs/52242861600), commit `e187ac778d3687047376a7fb722d9f754cc16aaa`, Artifact `18029500636` `18,30 MiB` SHA-256 `fa5c42cb...`, Source Archive Artifact `18027883683` `45,06 MiB` SHA-256 `5b0a48f1364e29ddedbdb35c2cd9fce10df8646eb8a2021f6f6fd3ba2f7cdb89`).
- **Reproducibility:** Build A vs Build B (dua direktori & virtualenv terpisah) menghasilkan **`0` byte perbedaan** (`BYTE_FOR_BYTE_REPRODUCIBLE`, SHA-256 `bf35c22ae2e9c926f4923b90631a52c4a5801c3724ae5949ae36ad477227c2dd`, ukuran `19.437.990` B / `18,54 MiB`).
- **Inspeksi Binary Langsung (`inspection-report.json`):**
  - **0 Komponen Terlarang:** `mutagen` (`GPL-2.0-or-later`), `curl_cffi`/`libcurl-impersonate`, `websockets`, `secretstorage`, `cryptography`, `libcrypto-1_1.dll`/`libssl-1_1.dll` (`OpenSSL 1.1.1t` EOL), dan `UPX` seluruhnya **0 hit** (terhapus total).
  - **Komponen Wajib Terverifikasi:** `yt-dlp 2026.12.12` (`Unlicense`), `CPython 3.13.17` (`PSF-2.0`), **OpenSSL `3.5.9` (`Apache-2.0`, `libcrypto-3.dll` & `libssl-3.dll`)**, `PyInstaller 6.22.3` (`GPL-2.0-or-later WITH Bootloader-exception`, `--noupx`), `certifi 2026.11.20` (`MPL-2.0`), `requests 2.34.2` (`Apache-2.0`), `urllib3 2.8.0` (`MIT`), `charset-normalizer 3.5.3` (`MIT`), `idna 3.21` (`BSD-3-Clause`), `pycryptodomex 3.24.2` (`BSD-2-Clause AND Public-Domain`), `brotli 1.2.1` (`MIT`), `yt-dlp-ejs 0.9.0` (`Unlicense AND MIT AND ISC`), serta `THIRD_PARTY_LICENSES.txt` internal.
- **Keamanan & Validasi:** `pip-audit` **`0` vulnerabilities**, Microsoft Defender `MpCmdRun.exe` **`CLEAN` (`0` ancaman)**, dan `scripts/check-release-compliance.ps1 -Target public-release` terhadap artefak nyata Run `52218307406` + `52242861600` lulus **`COMPLIANT_COMPLETE` (26/26 PASS, 0 failures)** bersama 15/15 unit & negative test gate (`test-ytdlp-compliance-gate.ps1` + `test-release-compliance-gate.ps1`).
- **Catatan Jujur Runtime:** `CPython 3.13.17` + `OpenSSL 3.5.9` berasal dari distribusi resmi `python.org` via `actions/setup-python` (klasifikasi `UPSTREAM_OFFICIAL_RUNTIME_BINARY`) dengan tarball sumber resmi `Python-3.13.17.tar.xz` (`6020bd10...`) ikut diarsipkan di `JettKit-ytdlp-Minimal-Source-Archive.tar.gz`, sementara `VCRUNTIME140*.dll`/`ucrtbase.dll` adalah Microsoft Distributable Code (`SYSTEM_RUNTIME_PROPRIETARY_NOTICE`). Tidak ada lagi komponen strong-copyleft runtime (`mutagen`) maupun friksi OpenSSL 1.1.1t di dalam `yt-dlp.exe`.

---

## 3. Audit Teknis Dependensi Non-Sidecar (Ringkasan Terverifikasi)

- **PDFium (`pdfium.dll`, `chromium/8230`, `7.876.608` B):** `Apache-2.0 AND BSD-3-Clause` — **READY** (`NOTICE` & `licenses/LICENSE.APACHE-2.0.txt` terpasang di installer).
- **Rust Backend `src-tauri` (`291` crate eksternal win64):** `286` permisif + `5` transitif `MPL-2.0` tak termodifikasi (`cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors`), `0` GPL/LGPL/AGPL — **READY**.
- **Hybrid Launcher (`93` crate eksternal):** `93` permisif, `0` copyleft — **READY**.
- **npm Root (`174` paket, `6` runtime) & Website (`159` paket, `3` runtime):** Runtime 100% permisif (`MIT`/`ISC`/`Apache-2.0 OR MIT`); `MPL-2.0`/`CC-BY-4.0` hanya `dev=true` — **READY**.
- **NSIS `v3.10` (`zlib/libpng`), WebView2 Evergreen (OS runtime), & Aset Lokal (0 font pihak ketiga/CDN):** **READY**.
