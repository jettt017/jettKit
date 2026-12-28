# JettKit Custom Minimal `yt-dlp` Build — Architecture, Dependency Classification & Provenance (Phase 7.7.4)

**Tanggal:** 28 Desember 2026 (WIB)  
**Target Versi Repositori:** `1.0.0-rc.2` *(tanpa bump versi; metadata rilis publik RC.2 tidak diubah)*  
**Profil Build:** `custom-minimal-no-mutagen-no-curl-cffi`  
**Workflow CI:** [`.github/workflows/build-minimal-ytdlp.yml`](../.github/workflows/build-minimal-ytdlp.yml)  
**Pinned Sources Manifest:** [`scripts/ytdlp-build-sources.json`](../scripts/ytdlp-build-sources.json)  
**Lockfiles (`--require-hashes`):** [`scripts/ytdlp-build-requirements.txt`](../scripts/ytdlp-build-requirements.txt), [`scripts/ytdlp-runtime-requirements.txt`](../scripts/ytdlp-runtime-requirements.txt)

> [!IMPORTANT]
> **Pemisahan Tegas Verifikasi Teknis vs Tinjauan Hukum (*Not Formal Legal Advice*):**  
> Dokumen ini secara ketat memisahkan fakta teknis empiris (**`TECHNICALLY VERIFIED`**), pemenuhan artefak/notice lisensi secara teknis (**`LICENSE REQUIREMENTS SATISFIED`**), area yang tetap memerlukan peninjauan hukum manusia (**`REQUIRES HUMAN LEGAL REVIEW`**), serta hal yang masih terblokir (**`BLOCKED`**).

---

## 1. Baseline Aktual (Upstream Prebuilt `yt-dlp.exe` `2026.08.19`)

Pengukuran empiris baseline aktual sebelum integrasi custom build (disimpan di `D:\temp\phase-7-7-4-baseline.json` pada commit `f1e4054`):

| Metrik Baseline | Nilai Aktual Terukur |
| --- | --- |
| **Binary Acuan** | `yt-dlp.exe` upstream `2026.08.19` (`src-tauri/resources/sidecars/yt-dlp.exe`) |
| **Ukuran Binary** | **`17,01 MiB`** (`17.840.399` bytes) |
| **SHA-256** | `66674953fe251b89f4d08c5f0e35e0728679bd67ab3d7d05c0562af101dd3e7a` |
| **Startup Latency (`--ignore-config --version`, 5×)** | Median **`1.321,33 ms`** (`1.254,79` – `1.399,64 ms`) |
| **URL Analysis Latency (`--dump-single-json`, YouTube `jNQXAC9IVRw`)** | **`5.132,26 ms`** (`Me at the zoo`, `24` format) |
| **Peak RAM saat Analisis (parent + child)** | `68,83 MiB` WorkingSet / `51,38 MiB` PrivateMemorySize (`0,375 s` parent CPU) |
| **Installer Terakhir (`custom-minimal` FFmpeg + upstream `yt-dlp`)** | `JettKit-Setup-1.0.0-rc.2-x64.exe` **`38,82 MiB`** (`40.709.532` bytes), installed footprint **`84,77 MiB`** |
| **Runtime & Lisensi Bermasalah pada Upstream `2026.08.19`** | CPython `3.10.11` + **OpenSSL `1.1.1t` EOL (`OpenSSL/SSLeay`)** + **`mutagen 1.48.1` (`GPL-2.0-or-later`)** + **`curl_cffi`/`libcurl-impersonate` (`3,88 MiB` opaque Delvewheel)** |

### Audit Argumen Aktual `src-tauri/src/engines/downloader.rs`

Inspeksi langsung [`src-tauri/src/engines/downloader.rs`](../src-tauri/src/engines/downloader.rs) membuktikan JettKit **hanya** memanggil:
- Probe versi: `--ignore-config --version`
- Analisis URL: `--ignore-config --no-cookies-from-browser --no-playlist --dump-single-json --no-warnings --socket-timeout 15 -- <url>`
- Unduh media: `--ignore-config --no-cookies-from-browser --no-playlist --no-warnings --continue --newline --socket-timeout 15 --retries 3 --fragment-retries 3 --progress-template ... -f <selector> -o <template> --ffmpeg-location <dir> [--merge-output-format mp4 | -x --audio-format mp3|m4a|opus --audio-quality 0] -- <url>`
- **Kesimpulan empiris:** JettKit **TIDAK PERNAH** menggunakan `--embed-metadata`, `--embed-thumbnail`, `--add-metadata`, `--cookies-from-browser`, maupun `--remote-components`. Oleh karena itu, `mutagen` (`GPL-2.0-or-later`) **100% tidak diperlukan** dan penghapusannya tidak menyebabkan regresi fitur apa pun pada JettKit v1.0.

---

## 2. Evaluasi & Klasifikasi Dependensi Custom Minimal `yt-dlp`

Target upstream resmi: **`yt-dlp/yt-dlp` `2026.12.12`** (commit penuh `86991dfea6bcfd83eb25c29579026f60460aed13`, `Unlicense`) di atas **CPython `3.13.17` Windows x64** (didukung hingga Oktober 2029) yang menggunakan **OpenSSL `3.x` (`Apache-2.0`)** — menggantikan total OpenSSL `1.1.1t` EOL.

| Komponen | Versi Pinned | Lisensi | Klasifikasi | Keputusan & Alasan Jujur |
| --- | --- | --- | --- | --- |
| **`yt-dlp`** | `2026.12.12` (`86991dfea6bcfd83eb25c29579026f60460aed13`) | `Unlicense` | **`REQUIRED`** | Engine inti Downloader. Diambil dari tarball resmi ber-SHA-256 terverifikasi (0 patch lokal). |
| **`certifi`** | `2026.11.20` | `MPL-2.0` | **`REQUIRED`** | Bundle root CA Mozilla (`cacert.pem`) untuk verifikasi TLS HTTPS pada Windows tanpa ketergantungan store OS. Weak copyleft (file-level): notice, `LICENSE.MPL-2.0.txt`, & sdist diarsipkan. |
| **`requests`** | `2.34.2` | `Apache-2.0` | **`REQUIRED`** | Backend klien HTTP/HTTPS utama `yt-dlp`. Pure Python, permisif. |
| **`urllib3`** | `2.8.0` | `MIT` | **`REQUIRED`** | Connection pooling, TLS transport, dan retry untuk `yt-dlp` & `requests`. Pure Python, permisif. |
| **`charset-normalizer`** | `3.5.3` | `MIT` | **`REQUIRED`** | Dependensi transitif wajib `requests` untuk deteksi encoding. Permisif (pinned wheel + sdist). |
| **`idna`** | `3.21` | `BSD-3-Clause` | **`REQUIRED`** | Dependensi transitif wajib `requests` untuk domain internasional (IDNA). Pure Python, permisif. |
| **`pycryptodomex`** | `3.24.2` | `BSD-2-Clause AND Public-Domain` | **`REQUIRED`** | Dekripsi segmen HLS AES-128 pada stream media modern. Permisif (pinned ABI3 wheel + sdist). |
| **`brotli`** | `1.2.1` | `MIT` | **`OPTIONAL`** *(Disertakan)* | Dekompresi HTTP `Content-Encoding: br` untuk respons web YouTube/TikTok (~371 KiB wheel, MIT). |
| **`yt-dlp-ejs`** | `0.9.0` | `Unlicense AND MIT AND ISC` | **`OPTIONAL`** *(Disertakan)* | Skrip lokal solver JS challenge YouTube (`core.min.js`/`lib.min.js`, ~48 KiB, Meriyah `ISC` + Astring `MIT`) agar `yt-dlp` **tidak pernah** mengunduh komponen/executable remote secara diam-diam saat runtime. Runtime JS eksternal (`deno` ~100+ MiB) **tidak** dibundel dan `--remote-components` tidak pernah diaktifkan. |
| **`mutagen`** | `1.48.1` | **`GPL-2.0-or-later`** | **`REMOVABLE`** *(DIHAPUS)* | Tidak dipakai sama sekali oleh `downloader.rs`. Penghapusan membersihkan 100% strong-copyleft GPL dari runtime `yt-dlp.exe` tanpa regresi fitur. |
| **`curl_cffi` + `libcurl-impersonate`** | `0.16.0` / `0.17.0` | `MIT` + `curl` + `BoringSSL` + `nghttp2/3` + `zstd` + `brotli` | **`REMOVABLE`** *(DIHAPUS)* | Delvewheel prebuilt DLL `3,88 MiB` (`UNPROVEN_UPSTREAM_BINARY`) + menarik `cffi`, `pycparser`, dan `libffi`. Menghapusnya memangkas ukuran binary secara signifikan dan menutup celah provenance DLL prebuilt. |
| **`websockets`** | `17.4` | `BSD-3-Clause` | **`REMOVABLE`** *(DIHAPUS)* | Hanya untuk protokol websocket livestream di luar cakupan JettKit v1.0; `yt-dlp` menangani ketiadaannya dengan aman. |
| **`secretstorage`, `cryptography`, `jeepney`, `deno`** | — | `BSD-3-Clause` / `Apache-2.0` / `MIT` | **`REMOVABLE`** *(DIHAPUS)* | Dependensi keyring Linux-only (`--no-cookies-from-browser` selalu aktif) dan runtime Deno (~100+ MiB). |
| **`CPython` + `OpenSSL 3.x` + `SQLite` + `libffi` + stdlib C** | `3.13.17` (`OpenSSL 3.x`) | `PSF-2.0`, `Apache-2.0`, `Public Domain`, `MIT`, `Zlib`, `bzip2-1.0.6`, `0BSD`, `BSD-2-Clause` | **`REQUIRED` / `REQUIRES LEGAL REVIEW`** | Runtime Python resmi `python.org` Windows x64 (di-pin via `actions/setup-python`). OpenSSL `3.x` berlisensi `Apache-2.0` (bebas friksi OpenSSL 1.1.1t). Transparan dicatat sebagai binary runtime resmi upstream (sdist `Python-3.13.17.tar.xz` ikut diarsipkan). |
| **`PyInstaller` Bootloader** | `6.22.3` (NO UPX) | `GPL-2.0-or-later WITH Bootloader-exception` | **`REQUIRED` / `REQUIRES LEGAL REVIEW`** | Membungkus `yt-dlp.exe` tanpa UPX (`--noupx`). Lisensi resmi PyInstaller menyertakan *Bootloader Exception* untuk distribusi executable terkompilasi; `LICENSE.PYINSTALLER.txt` dan sdist `pyinstaller-6.22.3.tar.gz` diarsipkan penuh. |
| **Microsoft VC++ / UCRT DLLs** | Windows x64 | Microsoft Distributable Code Terms | **`REQUIRED` / `REQUIRES LEGAL REVIEW`** | Runtime DLL Windows standar (`VCRUNTIME140.dll`, dll.) yang dibundel bersama CPython Windows; notice disertakan. |

---

## 3. Arsitektur Build Pipeline & Verifikasi Otomatis

Pipeline dijalankan 100% di runner publik GitHub Actions `windows-latest` (`.github/workflows/build-minimal-ytdlp.yml`) dengan:
- **Zero credentials & least-privilege:** `permissions: { contents: read }`, `persist-credentials: false`, seluruh GitHub Actions di-pin ke full 40-char commit SHA (`actions/checkout`, `actions/setup-python`, `actions/upload-artifact`).
- **4 skrip modular terpisah:**
  1. [`scripts/prepare-ytdlp-source.ps1`](../scripts/prepare-ytdlp-source.ps1) — Mengunduh & memverifikasi SHA-256 (fail-closed) `yt-dlp-2026.12.12.tar.gz`, `Python-3.13.17.tar.xz`, seluruh sdist paket runtime, dan `pyinstaller-6.22.3.tar.gz`.
  2. [`scripts/build-minimal-ytdlp.ps1`](../scripts/build-minimal-ytdlp.ps1) — Membuat venv terisolasi, `pip install --require-hashes --no-deps --only-binary=:all:`, memastikan OpenSSL `3.x` & `0` paket terlarang, menjalankan PyInstaller `--onefile --noupx` dengan `PYTHONHASHSEED=0` & `SOURCE_DATE_EPOCH`, serta menerapkan PE `FileVersionInfo`.
  3. [`scripts/verify-ytdlp-build.ps1`](../scripts/verify-ytdlp-build.ps1) — Menjalankan **inspeksi binary aktual** (`CArchiveReader` & `ZlibArchiveReader`), membandingkan **Build A vs Build B** (reproducibility vs repeatability), menghasilkan `inspection-report.json`, `license-inventory.json`, `binary-to-source-mapping.json`, `sbom.cdx.json`, `build-provenance.json`, `JettKit-ytdlp-Minimal-Source-Archive.tar.gz` + `.sha256`, menjalankan **`pip-audit`** pada venv terpisah, dan memindai **`MpCmdRun.exe` (Microsoft Defender)**.
  4. [`scripts/test-minimal-ytdlp.ps1`](../scripts/test-minimal-ytdlp.ps1) — Menjalankan smoke test otomatis pada `PATH` terisolasi (`C:\Windows\System32;C:\Windows` saja): `--version` (5× median startup), `--help`, unduhan HTTP lokal deterministik (`127.0.0.1`) + verifikasi SHA-256 byte-for-byte, dan uji `--dump-single-json` YouTube publik.

---

## 4. Hasil Live GitHub Actions Verification & Reproducibility

Terverifikasi 100% hijau pada live GitHub Actions runner publik `windows-latest`:

- **GitHub Actions Run ID & URL:** [`#52242861600`](https://github.com/jettt017/jettKit/actions/runs/52242861600) (`conclusion: success`, durasi `2m8s`, commit `e187ac778d3687047376a7fb722d9f754cc16aaa`)
- **Artifact IDs:**
  - `jettkit-ytdlp-minimal-win64`: **`18029500636`** (`19.208.412` B — berisi `JettKit-ytdlp-Minimal-win64.zip` + `.sha256` + `binary-manifest.json` + seluruh laporan inspeksi/SBOM/provenance/Defender/`pip-audit`/smoke test)
  - `jettkit-ytdlp-minimal-source-archive`: **`18027883683`** (`47.268.845` B — berisi `JettKit-ytdlp-Minimal-Source-Archive.tar.gz` + `.sha256` + `source-manifest.json`)

### A. Perbandingan Ukuran & Checksum Artefak

| Artefak | Ukuran | SHA-256 | Catatan |
| --- | ---: | --- | --- |
| **Custom Minimal `yt-dlp.exe` (`2026.12.12`)** | **`18,54 MiB`** (`19.437.990` B) | `bf35c22ae2e9c926f4923b90631a52c4a5801c3724ae5949ae36ad477227c2dd` | **`-4,04 MiB` (`-17,90%`) lebih kecil** dari upstream `2026.12.12` (`22,58 MiB` / `23.676.803` B); `+1,53 MiB` dibanding upstream lama `2026.08.19` (`17,01 MiB`) karena peningkatan ke CPython `3.13.17` + OpenSSL `3.5.9` (`libcrypto-3.dll` `6,02 MB` vs `libcrypto-1_1.dll` EOL) tanpa UPX. |
| **Binary Bundle `JettKit-ytdlp-Minimal-win64.zip`** | **`18,30 MiB`** (`19.190.455` B) | `fa5c42cba093ffa5ce1ab5a2f1fc08637bf8f20265872e6b2fde4472af50fff6` | Berisi `bin/yt-dlp.exe`, `licenses/yt-dlp-THIRD_PARTY_LICENSES.txt`, & seluruh metadata/SBOM/laporan. |
| **Source Archive `JettKit-ytdlp-Minimal-Source-Archive.tar.gz`** | **`45,06 MiB`** (`47.252.901` B) | `5b0a48f1364e29ddedbdb35c2cd9fce10df8646eb8a2021f6f6fd3ba2f7cdb89` | Memuat `yt-dlp-2026.12.12.tar.gz`, `Python-3.13.17.tar.xz`, `pyinstaller-6.22.3.tar.gz`, seluruh 8 sdist paket runtime (termasuk `certifi` MPL-2.0), skrip build, lockfile, & teks lisensi. |

### B. Hasil Evaluasi 2-Build Reproducibility (Build A vs Build B)

| Metrik Reproducibility | Hasil Empiris Aktual |
| --- | --- |
| **Status Klasifikasi** | **`BYTE_FOR_BYTE_REPRODUCIBLE`** |
| **Build A (`C:\ytbuild\out-a\yt-dlp.exe`)** | `19.437.990` B · SHA-256 `bf35c22ae2e9c926f4923b90631a52c4a5801c3724ae5949ae36ad477227c2dd` |
| **Build B (`C:\ytbuild\out-b\yt-dlp.exe`)** | `19.437.990` B · SHA-256 `bf35c22ae2e9c926f4923b90631a52c4a5801c3724ae5949ae36ad477227c2dd` |
| **Perbedaan Byte (`differingByteCount`)** | **`0` bytes** (`sha256Identical: true`, `carchiveTocIdentical: true`, `pyzPackagesIdentical: true`) |

*Dua build bersih terpisah pada direktori sumber, venv, dan direktori kerja independen (`src-a`/`work-a` vs `src-b`/`work-b`) dengan `PYTHONHASHSEED=0`, `SOURCE_DATE_EPOCH=1797121004`, dan `--noupx` menghasilkan hash SHA-256 **100% identik byte-per-byte**.*

### C. Hasil Inspeksi Binary Aktual (`inspection-report.json`)

Inspeksi langsung terhadap CArchive/PYZ/DLL/PYD pada `yt-dlp.exe` final (bukan sekadar `pip freeze`):
- **Struktur Binary:** PE Bootloader stub `355.840` B, `130` entri CArchive TOC, `50` DLL (`8` non-API-set + `42` `api-ms-win-*`), `63` `.pyd`, `1.422` modul di `PYZ.pyz`, **`hasUpxSignature: false`**.
- **8 DLL Non-API-Set Aktual:**
  1. `python313.dll` (`6.142.688` B — CPython `3.13.17`, `PSF-2.0`)
  2. `libcrypto-3.dll` (`6.021.880` B — `OpenSSL 3.5.9 29 Sep 2026`, `Apache-2.0`)
  3. `libssl-3.dll` (`1.308.920` B — `OpenSSL 3.5.9 29 Sep 2026`, `Apache-2.0`)
  4. `sqlite3.dll` (`1.584.864` B — `Public Domain`)
  5. `libffi-8.dll` (`39.696` B — `MIT`)
  6. `ucrtbase.dll` (`1.361.448` B — Microsoft Distributable Code Terms)
  7. `VCRUNTIME140.dll` (`178.616` B — Microsoft Distributable Code Terms)
  8. `VCRUNTIME140_1.dll` (`50.112` B — Microsoft Distributable Code Terms)
- **Komponen Terlarang (`forbiddenChecks.passed: true`, `0` hits):** `mutagen`, `curl_cffi`, `libcurl`, `websockets`, `secretstorage`, `cryptography`, `jeepney`, `libcrypto-1_1`, `libssl-1_1`, `UPX` — **100% ABSEN**.
- **Komponen Wajib (`requiredChecks.passed: true`, `10/10`):** `openssl3_libcrypto`, `openssl3_libssl`, `certifi_cacert`, `yt_dlp_ejs_js`, `pycryptodomex`, `brotli`, `requests`, `urllib3`, `yt_dlp`, `third_party_licenses_txt` — **100% HADIR**.

### D. Hasil Keamanan & Smoke Test Terisolasi

- **`pip-audit` (`pip-audit.json`):** **PASS — `0` kerentanan** pada seluruh 8 paket runtime terpin (`certifi`, `requests`, `urllib3`, `charset-normalizer`, `idna`, `pycryptodomex`, `brotli`, `yt-dlp-ejs`).
- **Microsoft Defender (`MpCmdRun.exe -Scan -ScanType 3`):** **`CLEAN`** (`exit=0`, `"Scanning C:\ytbuild\out-a\yt-dlp.exe found no threats."`).
- **Stripped-PATH Smoke Tests (`C:\Windows\System32;C:\Windows` saja):** **`PASSED`** (`0` failures):
  - `--ignore-config --version`: `2026.12.12`, startup median **`1.215,78 ms`** (lebih cepat dari baseline upstream `1.321,33 ms`).
  - `--ignore-config --help`: `exit=0`.
  - Unduhan HTTP lokal deterministik (`127.0.0.1`, 256 KiB): **PASS** (`1.728,98 ms`, SHA-256 100% cocok byte-per-byte).
  - Analisis YouTube publik di runner CI: `DATACENTER_IP_BOT_CHECK` (binary berjalan normal tanpa missing DLL; IP datacenter Azure memicu pemeriksaan bot YouTube — pengujian live YouTube/TikTok/Instagram penuh dilakukan pada Stage 2 di lingkungan lokal).

---

## 5. Pemisahan Tegas Status Kepatuhan & Kesiapan

| Kategori Status | Item | Penjelasan Jujur |
| --- | --- | --- |
| **`TECHNICALLY VERIFIED`** | Pipeline build terisolasi, hash verification (`--require-hashes`), penghapusan `mutagen`/`curl_cffi`/`websockets`/OpenSSL 1.1.1t, inspeksi CArchive/PYZ aktual, `pip-audit`, Microsoft Defender, stripped-PATH smoke test, dan 2-build evaluation | Dibuktikan secara empiris langsung dari log & artefak GitHub Actions runner `windows-latest`. |
| **`LICENSE REQUIREMENTS SATISFIED`** | Atribusi & teks lisensi lengkap (`Unlicense`, `MPL-2.0`, `Apache-2.0`, `MIT`, `BSD-2/3-Clause`, `PSF-2.0`, `GPL-2.0-or-later WITH Bootloader-exception`), arsip sumber `JettKit-ytdlp-Minimal-Source-Archive.tar.gz` + `.sha256`, SBOM CycloneDX 1.5, & `binary-to-source-mapping.json` | Seluruh kewajiban notice dan arsip sumber untuk paket Python/PyInstaller/yt-dlp/CPython terotomasi dan terverifikasi SHA-256. |
| **`REQUIRES HUMAN LEGAL REVIEW`** | Interpretasi hukum *PyInstaller Bootloader Exception*, distribusi binary runtime resmi `python.org` (CPython/OpenSSL 3.x DLL) & wheel native permisif (`pycryptodomex`, `brotli`, `charset-normalizer`), serta *Microsoft Distributable Code Terms* | Verifikasi teknis tidak menggantikan nasihat hukum resmi; seluruh binary upstream tersebut didokumentasikan secara transparan (tidak diklaim dikompilasi dari C oleh JettKit). |
| **`BLOCKED`** | Integrasi ke `sidecar-manifest.json`, rebuild installer, benchmark Stage 2, dan rilis publik `v1.0.0` | Integrasi sidecar & benchmark dilakukan pada **Phase 7.7.4 Stage 2** setelah Stage 1 lulus 100% hijau; `v1.0.0` stabil tetap menunggu SignPath Foundation & uji Clean VM. |
