# Open Source Licensing, Dependency Audit & Governance — JettKit

**Owner & Copyright Holder:** Gani Abi Saputra Van Sigu (`@jettt017`)  
**Audit Date:** 27 Desember 2026 (WIB)  
**Target Release Baseline:** `v1.0.0-rc.2` (Windows x64)  
**License File Status:** **AKTIF — MIT License** ([`LICENSE`](../LICENSE) di root repositori, `Copyright (c) 2026 Gani Abi Saputra Van Sigu`) — Disetujui resmi oleh pemilik proyek pada 27 Desember 2026 (`D012`).

---

## 1. Komitmen Free & Open Source (Pembatalan Monetisasi — `D011`)

Sesuai keputusan resmi proyek **`D011`** (tercatat di `docs/workflows/DECISIONS.md` dan `JettKit_Project_Plan.md`), seluruh rencana **freemium, fitur premium berbayar, strategi monetisasi, langganan (*subscription*), dan integrasi *payment gateway*** dibatalkan secara permanen.

JettKit berkomitmen penuh sebagai perangkat lunak **Free & Open Source**:
- **Local-First & Privacy-Focused:** Seluruh pemrosesan gambar, video, audio, dan PDF berjalan 100% lokal di perangkat pengguna.
- **No Ads:** Tidak ada iklan, sponsor injeksi, atau promosi komersial di dalam aplikasi maupun installer.
- **No Artificial Usage Limits:** Tidak ada batas jumlah konversi, batas ukuran file buatan, atau kuota harian.
- **No Mandatory Account:** Tidak memerlukan login, registrasi, atau aktivasi lisensi daring.
- **No Watermark:** Output pengguna tidak pernah diberi watermark oleh JettKit.

---

## 2. Audit Menyeluruh Lisensi Dependensi (`v1.0.0-rc.2`)

Audit dilakukan secara empiris langsung terhadap `Cargo.toml`/`Cargo.lock` (via `cargo metadata --filter-platform x86_64-pc-windows-msvc`), `package-lock.json` (root dan `website/`), serta manifest sidecar pinned `scripts/sidecar-manifest.json`.

### 2.1 Ringkasan Kompatibilitas per Lapisan

| Lapisan / Komponen | Total Dependensi | Distribusi Lisensi Terverifikasi | Temuan Copyleft Kuat (GPL/LGPL/AGPL) | Kompatibilitas dengan MIT |
| --- | ---: | --- | --- | --- |
| **Source Code Original JettKit** (React/TS, Rust backend, Hybrid Launcher, NSIS script, website) | Milik sendiri | **MIT License** (`Copyright (c) 2026 Gani Abi Saputra Van Sigu`, aktif di root `LICENSE`) | Tidak ada | **100% Kompatibel** |
| **Rust Backend (`src-tauri`, win64)** | `291` crate eksternal | `286` permisif (`MIT`, `Apache-2.0`, `MIT OR Apache-2.0`, `BSD-3-Clause`, `Zlib`, `ISC`, `Unlicense`, `CC0-1.0`, `0BSD`, `Unicode-3.0`, `Apache-2.0 WITH LLVM-exception`) + `5` **MPL-2.0** transitif | **0 crate** GPL/LGPL/AGPL | **Kompatibel** *(lihat catatan MPL-2.0 §2.2)* |
| **Hybrid Launcher (`installer/hybrid/launcher`, win64)** | `93` crate eksternal | `93` permisif (`MIT`, `Apache-2.0`, `BSD-3-Clause`, `Zlib`, `ISC`, `Unlicense`, `Unicode-3.0`) | **0 crate** GPL/LGPL/AGPL/MPL | **100% Kompatibel** |
| **npm Root (`package-lock.json`)** | `174` paket | Runtime: `MIT`, `ISC`, `Apache-2.0 OR MIT`; Dev/Build-time: `12` `lightningcss*` (**MPL-2.0**) + `1` `caniuse-lite` (**CC-BY-4.0**) | **0 paket** GPL/LGPL/AGPL | **100% Kompatibel** *(MPL/CC-BY hanya build-time)* |
| **npm Website (`website/package-lock.json`)** | `159` paket | Runtime: `react`, `react-dom` (**MIT**); Dev/Build-time: `12` `lightningcss*` (**MPL-2.0**) + `1` `caniuse-lite` (**CC-BY-4.0**) | **0 paket** GPL/LGPL/AGPL | **100% Kompatibel** *(MPL/CC-BY hanya build-time)* |
| **Sidecar `PDFium` (`pdfium.dll`)** | `1` file (`chromium/8230`) | **Apache-2.0 AND BSD-3-Clause** (dynamic load lazy via `pdfium-render`) | Tidak ada | **Kompatibel** *(wajib simpan copyright & notice)* |
| **Sidecar `yt-dlp` (`yt-dlp.exe`)** | `1` file (`2026.08.19`) | **The Unlicense** (Public Domain, child process terpisah) | Tidak ada | **100% Kompatibel** |
| **NSIS Engine (`v3.10`)** | Installer stub | **zlib/libpng License** | Tidak ada | **100% Kompatibel** |
| **Sidecar `FFmpeg` & `FFprobe` (`BtbN win64-gpl-shared`)** | `9` file (`ffmpeg.exe`, `ffprobe.exe`, `7` DLL) | **GNU GPL-3.0-only** *(menyertakan `libx264`, `libx265`)* | **YA — GPL-3.0-only** | **Kompatibel sebagai Separate Process / Aggregate**, dengan **kewajiban ketat GPLv3 Pasal 6** untuk distribusi installer *(lihat §3)* |

### 2.2 Detail Crate Transitif MPL-2.0 di `src-tauri` (Windows x64)

Audit `cargo metadata --filter-platform x86_64-pc-windows-msvc` mendeteksi 5 crate transitif (ditarik oleh `tauri` / `kuchikiki` / `dirs-sys`) berlisensi **MPL-2.0**:
- `cssparser 0.38.0`
- `cssparser-macros 0.7.1`
- `dtoa-short 0.3.5`
- `option-ext 0.2.0`
- `selectors 0.41.0`

**Analisis Hukum MPL-2.0:** MPL-2.0 adalah *weak file-level copyleft*. Pasal 3.3 MPL-2.0 (*Distribution of a Larger Work*) secara eksplisit mengizinkan penggabungan file MPL-2.0 yang **tidak dimodifikasi** ke dalam *Larger Work* berlisensi MIT tanpa melisensikan ulang source code original JettKit ke MPL-2.0. Kewajiban yang diperlukan hanyalah mempertahankan atribusi/pemberitahuan MPL-2.0 (sudah dicantumkan di `NOTICE`) dan menyediakan source code bila file MPL-2.0 dimodifikasi (JettKit tidak memodifikasi satu pun crate tersebut; seluruhnya berasal utuh dari `crates.io`).

---

## 3. Batas Tegas: MIT License (Source Code Original) vs GNU GPLv3 (Bundled FFmpeg)

Ini adalah aspek hukum paling krusial dalam distribusi JettKit Windows Installer (`JettKit-Setup-*.exe`).

### 3.1 Mengapa Source Code Original JettKit Tetap Boleh Berlisensi MIT

1. **Pemisahan Proses Penuh (*Separate Child Process*):**
   - `jettkit.exe` **tidak** melakukan *static linking* maupun *dynamic linking* (`LoadLibrary`/FFI) terhadap `avcodec-63.dll`, `avformat-63.dll`, `avutil-61.dll`, atau pustaka FFmpeg lainnya.
   - Seluruh interaksi di `src-tauri/src/engines/ffmpeg.rs`, `video.rs`, `audio.rs`, dan `downloader.rs` dilakukan melalui pemanggilan executable mandiri (`std::process::Command::new`) menggunakan argumen baris perintah standar, pipa `stdout`/`stderr`, dan path file di disk.
2. **Doktrin *Aggregate* (GNU GPLv3 Pasal 5 & FSF GPL FAQ):**
   - Menurut GNU GPLv3 Pasal 5 (*"A compilation of a covered work with other separate and independent works..."*) dan FSF GPL FAQ (*Mere Aggregation* / *Pipes, sockets and command-line arguments*), menyertakan executable GPLv3 independen bersama aplikasi independen di dalam satu installer yang sama merupakan **Aggregate**, bukan *Combined Derivative Work*, selama kedua program berkomunikasi di batas proses standar tanpa berbagi struktur data internal atau alamat memori.
   - Selain itu, JettKit tetap berfungsi independen untuk Image Studio (`image`/`webp` Rust) dan PDF Studio (`lopdf`/`PDFium`) tanpa memanggil FFmpeg.
3. **Konsekuensi:**
   - **Source code original JettKit** (di repositori Git `jettt017/jettKit`) sah dan bersih untuk dilisensikan di bawah **MIT License**.
   - **Binary FFmpeg & FFprobe** di dalam `<install_dir>\bin\` tetap tunduk 100% pada **GNU GPL v3.0** dan **tidak pernah** diklaim berlisensi MIT.

### 3.2 Kewajiban Wajib GPLv3 Pasal 6 Saat Mendistribusikan Installer Windows

Setiap kali pemilik mendistribusikan `JettKit-Setup-*.exe` secara publik (mis. GitHub Releases atau website resmi) yang membundel `ffmpeg.exe`, `ffprobe.exe`, dan 7 DLL `BtbN/FFmpeg-Builds` (`win64-gpl-shared`), JettKit **WAJIB** memenuhi seluruh kewajiban **GNU GPLv3 Pasal 6**:

1. **Bundling Teks Lisensi GPLv3 Penuh:**
   - Menyertakan salinan utuh teks GNU GPL v3.0 (`licenses/LICENSE.GPLv3`, `35.147` bytes) di dalam paket instalasi.
   - **Status Saat Ini:** **TERPENUHI** (otomatis dipasang ke `<install_dir>\licenses\LICENSE.GPLv3` oleh `jettkit-installer.nsi`).
2. **Pemberitahuan Hak Cipta & Atribusi Jelas:**
   - Menyatakan secara eksplisit bahwa FFmpeg/FFprobe berlisensi GPLv3 (termasuk `libx264` dan `libx265`), menampilkan tautan proyek resmi, dan tidak menghapus banner/copyright FFmpeg.
   - **Status Saat Ini:** **TERPENUHI** (terdokumentasi di `NOTICE` dan `THIRD_PARTY_LICENSES.md`).
3. **Corresponding Source (Kewajiban Paling Sering Terlewat — WAJIB Sebelum Rilis Publik):**
   - Berdasarkan **GPLv3 Pasal 6(d)**, jika Anda mendistribusikan binary FFmpeg melalui unduhan jaringan (GitHub Releases / website), Anda wajib menyediakan akses ke **Corresponding Source** (source code FFmpeg + dependensi GPL/LGPL yang dikompilasi seperti `x264`/`x265` + skrip build / konfigurasi `ffmpeg -buildconf`) dari server yang setara (atau menyediakan **Written Offer** minimal 3 tahun di bawah Pasal 6(b) bila relevan, namun untuk distribusi internet publik Pasal 6(d) adalah standar terbaik).
   - **Peringatan Penting:** Sekadar menautkan ke `https://github.com/BtbN/FFmpeg-Builds` **berisiko tidak cukup** jika rilis rolling `N-130772-g8f210b5753-20261225` suatu saat terhapus/dipangkas oleh upstream!
   - **Solusi Konkret Sebelum Public Release `v1.0.0`:**
     - Unggah atau mirror arsip *Corresponding Source* / metadata kompilasi exact (`ffmpeg -buildconf`, commit hash FFmpeg + skrip build `BtbN/FFmpeg-Builds` atau tarball sumber lengkap) sebagai aset pendamping di halaman GitHub Release `v1.0.0` (atau repositori mirror khusus `jettKit-third-party-sources`) yang tetap tersedia selama binary installer tersebut dapat diunduh.
     - Sertakan pemberitahuan *Corresponding Source* secara gamblang pada deskripsi GitHub Release dan halaman download website.

---

## 4. Audit Risiko & Mitigasi Objektif

| # | Risiko | Tingkat | Penjelasan Objektif | Mitigasi |
| --- | --- | --- | --- | --- |
| R1 | **Hilangnya Corresponding Source FFmpeg di Upstream** | **Tinggi (Saat Rilis Publik)** | `BtbN/FFmpeg-Builds` adalah *rolling autobuild*; rilis lama dapat dihapus otomatis, membuat tautan upstream mati dan melanggar GPLv3 Pasal 6(d). | Arsipkan/mirror exact source tarball + build config (`ffmpeg -buildconf`) untuk versi FFmpeg yang dipinned sebelum publikasi rilis `v1.0.0`, atau pindah ke rilis FFmpeg bertag stabil (*tagged release*). |
| R2 | **Ambiguitas Batas "Aggregate vs Combined Work"** | **Rendah–Sedang** | Beberapa penafsir GPL sangat konservatif mempertanyakan bundling executable GPLv3 dalam satu installer dengan aplikasi non-GPL. | Pertahankan pemisahan mutlak: nol linking (`libav*`/`libsw*`), komunikasi murni CLI/file, pisahkan notice MIT vs GPLv3 secara eksplisit di `NOTICE` dan `THIRD_PARTY_LICENSES.md`, serta cantumkan informasi sumber FFmpeg di setiap rilis. |
| R3 | **Tidak Adanya Klausul Paten Eksplisit pada MIT** | **Rendah** | Berbeda dengan Apache-2.0 (Pasal 3 Patent Grant), MIT License tidak memiliki klausul lisensi paten dan *patent retaliation* eksplisit. | Dapat diterima untuk proyek utilitas desktop independen; jika pemilik mengutamakan proteksi paten eksplisit, **Apache-2.0** tetap merupakan alternatif yang 100% kompatibel dengan seluruh dependensi saat ini. |
| R4 | **SignPath Foundation Memerlukan Root `LICENSE` OSI-Approved** | **Terselesaikan** | Root `LICENSE` (MIT — OSI-Approved) telah resmi diterapkan dan field `license` telah diselaraskan di seluruh manifest (`package.json`, `website/package.json`, `src-tauri/Cargo.toml`, `installer/hybrid/launcher/Cargo.toml`). | Pertahankan konsistensi teks `LICENSE` dan metadata manifest di setiap rilis. |
| R5 | **Hygiene Crate Transitif MPL-2.0 (`src-tauri`)** | **Sangat Rendah** | 5 crate transitif (`cssparser`, `selectors`, dll.) berlisensi MPL-2.0. | Jangan memodifikasi kode crate MPL-2.0 secara vendor lokal tanpa membuka perubahan; pertahankan atribusi di `NOTICE`. |

---

## 5. Rekomendasi Akhir (Objektif)

1. **Rekomendasi Utama (Disetujui Secara Teknis):** **MIT License** adalah pilihan yang **sah, bersih, kompatibel penuh secara teknis, dan disetujui OSI** untuk seluruh **source code original JettKit** (`Copyright (c) 2026 Gani Abi Saputra Van Sigu`), dengan catatan ketat:
   - Pemisahan proses eksternal (*separate child process* tanpa linking) terhadap FFmpeg/FFprobe wajib dijaga secara permanen.
   - Distribusi installer Windows yang membundel FFmpeg GPLv3 **wajib** menyertakan `licenses/LICENSE.GPLv3`, `NOTICE`, `THIRD_PARTY_LICENSES.md`, serta **Corresponding Source** yang terpelihara (mirror/arsip exact source + build config) pada halaman rilis publik.
2. **Alternatif Valid untuk Pertimbangan Pemilik:**
   - **Apache-2.0:** Jika pemilik menginginkan klausul *patent grant* eksplisit dan keselarasan penuh dengan ekosistem Rust/Tauri/PDFium (kewajiban GPLv3 FFmpeg tetap identik).
   - **GNU GPL-3.0-only:** Jika pemilik menginginkan copyleft seragam untuk seluruh bundel tanpa batas aggregate dan mewajibkan semua fork pihak ketiga tetap open source.
   - **Masa Depan (v1.1+):** Jika suatu saat ingin menghilangkan kewajiban GPLv3 sama sekali dari installer, sidecar FFmpeg dapat dialihkan ke build **LGPL** (tanpa `libx264`/`libx265`) atau diunduh terpisah melalui Engine Manager.

---

## 6. Tata Kelola Proyek (*Governance*)

- **Model Tata Kelola:** *Benevolent Maintainer* (proyek open source independen yang dikelola oleh pemilik proyek, **Gani Abi Saputra Van Sigu**).
- **Pengambilan Keputusan:** Keputusan arsitektur, keamanan, dan lisensi didokumentasikan secara transparan di `docs/workflows/DECISIONS.md`.
- **Keamanan & Rantai Pasok:** Kebijakan pelaporan kerentanan di `SECURITY.md`; kebijakan Code Signing di `CODE_SIGNING_POLICY.md`; kode etik komunitas di `CODE_OF_CONDUCT.md`; panduan kontribusi di `CONTRIBUTING.md`.

---

## 7. Checklist Penerapan Root `LICENSE` & Tindak Lanjut Pra-Rilis Publik

> [!NOTE]
> **RESMI DITERAPKAN (`D012`):** Pemilik proyek telah menyetujui penerapan **MIT License** pada 27 Desember 2026. Root [`LICENSE`](../LICENSE) aktif dan seluruh manifest telah mencantumkan `MIT`.

- [x] Pemilik menyetujui pemilihan **MIT License** (`Copyright (c) 2026 Gani Abi Saputra Van Sigu`).
- [x] Promosikan `docs/drafts/LICENSE.MIT.draft` menjadi `LICENSE` di root repositori (hapus draft) dan perbarui `NOTICE`, `README.md`, `CONTRIBUTING.md`, serta dokumen tata kelola untuk menghapus label *draft*.
- [x] Tambahkan field `"license": "MIT"` / `license = "MIT"` pada `package.json`, `website/package.json`, `src-tauri/Cargo.toml`, dan `installer/hybrid/launcher/Cargo.toml`.
- [ ] Selesaikan status **BLOCKED** *Corresponding Source* FFmpeg GPLv3 (`N-130772-g8f210b5753-20261225` — lihat [`docs/DEPENDENCY_LICENSE_AUDIT.md`](DEPENDENCY_LICENSE_AUDIT.md) dan `scripts/verify-corresponding-source.ps1 -FailOnBlockedCompliance`) melalui build FFmpeg minimal *reproducible* atau mirror lengkap seluruh ~70 pustaka eksternal `BtbN/FFmpeg-Builds` sebelum publikasi GitHub Release `v1.0.0`.
- [ ] Aktifkan GitHub 2FA & *branch protection* pada `main`, lalu lanjutkan pengajuan **SignPath Foundation** sesuai `docs/SIGNPATH_READINESS.md`.

---

## 8. Lampiran: Salinan Teks Lisensi Aktif ([`LICENSE`](../LICENSE))

```text
MIT License

Copyright (c) 2026 Gani Abi Saputra Van Sigu

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
