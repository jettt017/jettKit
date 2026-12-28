# Kewajiban Distribusi & Prosedur Remediasi Historis Pre-release `v1.0.0-rc.1` & `v1.0.0-rc.2` (Opsi A — Keputusan Resmi Pemilik)

**Tanggal:** 28 Desember 2026 (WIB · diperbarui & dieksekusi pada Phase 7.8 Stage 2)  
**Keputusan Resmi Pemilik:** **Opsi A — Unpublish / Takedown Aset Binary `v1.0.0-rc.1` dan `v1.0.0-rc.2` setelah `v1.0.0-rc.3` Diterbitkan & Terverifikasi**  
**Status Eksekusi Saat Ini:** **SELESAI DIEKSEKUSI (28 Desember 2026, ~15:40 WIB)** — Setelah GitHub Pre-release [`v1.0.0-rc.3`](https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.3) terpublikasi dan direct download URL-nya terverifikasi SHA-256 identik (`0db47e8655932b02c6c243da47b0a2abe835728bbd7ab12436e3087d91cd3e77`), **HANYA aset `.exe` lama** pada `v1.0.0-rc.1` dan `v1.0.0-rc.2` yang dihapus via `gh release delete-asset`. Tag Git, source code, file `.sha256` historis, dan release notes (dengan banner *Superseded by `v1.0.0-rc.3`*) seluruhnya dipertahankan.

> [!IMPORTANT]
> **Pemisahan Verifikasi Teknis vs Interpretasi Hukum:** Dokumen ini memuat inventaris teknis terverifikasi dan prosedur tata kelola rilis open-source, bukan nasihat hukum resmi (*not formal legal advice*).

---

## 1. Inventaris Lengkap Aset Publik Lama (`v1.0.0-rc.1` & `v1.0.0-rc.2`)

Diambil secara *read-only* via `gh release view --repo jettt017/jettKit` pada **28 Desember 2026**:

| Tag / Release | Status | Published (UTC) | Nama Aset | Asset ID | Ukuran | SHA-256 | Unduhan |
| --- | --- | --- | --- | --- | ---: | --- | ---: |
| `v1.0.0-rc.1` | Pre-release (Publik) | `2026-12-26T05:48:02Z` | `JettKit-Setup-1.0.0-rc.1-x64.exe` | `944723304` | `87.027.469` B (`83,00 MiB`) | `527419080d51d39f7e82caee7d48cfc5b09e4095fdfeb4646879c78072d9802e` | `4` |
| `v1.0.0-rc.1` | Pre-release (Publik) | `2026-12-26T05:48:02Z` | `JettKit-Setup-1.0.0-rc.1-x64.exe.sha256` | `944723305` | `99` B | `f7dd4460ffc467265dfdf8e4215af09f11d7d1fa50a1b9b65d2d61ec497548ba` | `1` |
| `v1.0.0-rc.2` | Pre-release (Publik) | `2026-12-26T11:39:56Z` | `JettKit-Setup-1.0.0-rc.2-x64.exe` | `946129778` | `87.015.031` B (`82,98 MiB`) | `4f6142f9d0e6b6e1a18244eec670e9b6aa479249b744effb57f39ea820a5afb4` | `4` |
| `v1.0.0-rc.2` | Pre-release (Publik) | `2026-12-26T11:39:56Z` | `JettKit-Setup-1.0.0-rc.2-x64.exe.sha256` | `946129755` | `99` B | `e3a45730568a5629da5fe105b1b8dbd09a74a8fd3fa4295959895bb65ee31bf4` | `2` |

**Total paparan unduhan historis installer lama:** **`8` unduhan** (`4` untuk RC.1 + `4` untuk RC.2).

### Akar Masalah Kepatuhan pada Aset Lama RC.1 / RC.2
1. **FFmpeg `BtbN win64-gpl-shared` (`N-130772-g8f210b5753-20261225`, commit `a205323295fe2ab7b3b7c459c73cd5b025fdce48`):** Menautkan statis `~70` pustaka eksternal ke 7 DLL FFmpeg tanpa arsip *Corresponding Source* lengkap di GitHub Releases RC.1/RC.2 (`BLOCKED_FOR_PUBLIC_GPLV3_DISTRIBUTION`).
2. **Upstream Prebuilt `yt-dlp.exe` (`2026.08.19`):** Membundel `mutagen 1.48.1` (`GPL-2.0-or-later`), `OpenSSL 1.1.1t` EOL (`OpenSSL/SSLeay`), dan `curl_cffi`/`libcurl-impersonate` (`3,88 MiB`) dengan status `PARTIAL_UPSTREAM_BINARY_PROVENANCE`; installer RC.1/RC.2 juga belum memasang `NOTICE` maupun `licenses/yt-dlp-THIRD_PARTY_LICENSES.txt` di `$INSTDIR`.

> Kedua masalah di atas telah diselesaikan secara teknis pada pipeline rilis berikutnya (`v1.0.0-rc.3`+) melalui **JettKit Custom Minimal FFmpeg 7.1.3** (`COMPLIANT_COMPLETE`, Run `52218307406`) dan **JettKit Custom Minimal `yt-dlp.exe` 2026.12.12** (`CPython 3.13.17`, **OpenSSL `3.5.9` Apache-2.0**, `0` `mutagen`, `0` `curl_cffi`, `BYTE_FOR_BYTE_REPRODUCIBLE`, Run `52242861600`, Source Archive `5b0a48f1...`).

---

## 2. Keputusan Resmi Pemilik: Opsi A

Pemilik proyek telah memilih **Opsi A**: menghentikan distribusi lanjutan installer lama `v1.0.0-rc.1` dan `v1.0.0-rc.2` begitu `v1.0.0-rc.3` (dibangun dari CI dengan Custom Minimal FFmpeg + Custom Minimal yt-dlp + seluruh arsip sumber & notice lengkap) diterbitkan.

Ringkasan alasan pemilihan Opsi A dibanding Opsi B (membiarkan aset lama tetap aktif) dan Opsi C (mirror retroaktif ~70 repositori BtbN):
- Menghentikan distribusi lanjutan binary tak-patuh secara tuntas, selaras dengan prinsip pemulihan (*cure*) GPLv3 Pasal 8.
- Menghindari beban pemeliharaan mirror ~70 repositori eksternal BtbN yang tidak lagi digunakan oleh JettKit.
- Mempertahankan catatan rilis & tag historis `v1.0.0-rc.1` / `v1.0.0-rc.2` sebagai jejak audit sambil menghapus tautan unduhan binary lama.

---

## 3. Prosedur Langkah demi Langkah Penghentian Distribusi RC.1/RC.2 & Migrasi ke `v1.0.0-rc.3`

> [!WARNING]
> **JANGAN dijalankan sebelum pemilik menyetujui pembuatan rilis `v1.0.0-rc.3`!** Seluruh perintah di bawah adalah *runbook* siap eksekusi saat jendela rilis `v1.0.0-rc.3` dibuka.

### Tahap 1 — Persiapan & Build Kanonik `v1.0.0-rc.3` di GitHub Actions
1. Bump versi melalui Single Source of Truth `version.json` (`1.0.0-rc.2` → `1.0.0-rc.3`, `1.0.0.2` → `1.0.0.3`), sinkronkan seluruh target, dan pastikan `npm run check:version` lulus 100%.
2. Push ke `origin/main` dan tunggu workflow `.github/workflows/ci-windows.yml` lulus **100% HIJAU** (termasuk `cargo-audit`, `npm audit`, `cargo clippy`, `cargo test`, build Tauri + Hybrid NSIS Installer, dan Microsoft Defender scan clean).
3. Unduh artefak kanonik dari GitHub Actions (jangan gunakan binary build lokal untuk publikasi):
   - `JettKit-Setup-1.0.0-rc.3-x64.exe` + `.sha256` (dari run `ci-windows.yml` terbaru)
   - `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz` + `.sha256` + `source-manifest.json` (dari Run `52218307406` atau rebuild FFmpeg terbaru)
   - `JettKit-ytdlp-Minimal-Source-Archive.tar.gz` + `.sha256` + `source-manifest.json` + metadata provenance/SBOM (`build-provenance.json`, `sbom.cdx.json`, `license-inventory.json`, `inspection-report.json`, `binary-to-source-mapping.json`) (dari Run `52242861600` atau rebuild yt-dlp terbaru)
4. Jalankan fail-closed compliance gate secara penuh terhadap direktori staging rilis sebelum publikasi:
   ```powershell
   powershell -ExecutionPolicy Bypass -File scripts/check-release-compliance.ps1 `
     -Target public-release `
     -FfmpegProfile custom-minimal `
     -YtDlpProfile custom-minimal `
     -ComplianceDir <staging-compliance-dir> `
     -SidecarDir src-tauri\resources\sidecars
   ```
   **Syarat wajib:** Exit code `0` (`Verdict: COMPLIANT_COMPLETE`, `0` failures).

### Tahap 2 — Publikasi GitHub Pre-release `v1.0.0-rc.3` (Lengkap dengan Arsip Sumber)
1. Buat tag `v1.0.0-rc.3` dan publikasikan GitHub Pre-release `v1.0.0-rc.3` yang melampirkan seluruh aset berikut secara berdampingan:
   - `JettKit-Setup-1.0.0-rc.3-x64.exe`
   - `JettKit-Setup-1.0.0-rc.3-x64.exe.sha256`
   - `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz`
   - `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz.sha256`
   - `JettKit-ytdlp-Minimal-Source-Archive.tar.gz`
   - `JettKit-ytdlp-Minimal-Source-Archive.tar.gz.sha256`
   - `ytdlp-sbom.cdx.json` dan `ytdlp-build-provenance.json` (opsional/direkomendasikan untuk transparansi penuh)
2. Verifikasi seluruh URL unduhan dan SHA-256 pada halaman GitHub Release `v1.0.0-rc.3`.

### Tahap 3 — Pengalihan Website ke `v1.0.0-rc.3`
1. Perbarui `website/src/data/release.ts` (versi, ukuran, SHA-256, dan URL unduhan) ke aset kanonik `v1.0.0-rc.3`.
2. Jalankan `npm run check:release-metadata` dan `website/` `npm run build` + `npm test`, pastikan 100% lulus dan deploy website.

### Tahap 4 — Penghentian Distribusi Aset Binary Lama `v1.0.0-rc.1` & `v1.0.0-rc.2` (Eksekusi Opsi A)
Setelah `v1.0.0-rc.3` aktif dan dapat diunduh publik:
1. Hapus aset installer lama dari GitHub Release `v1.0.0-rc.1` dan `v1.0.0-rc.2` (tetap pertahankan tag & halaman release sebagai catatan historis):
   ```powershell
   gh release delete-asset v1.0.0-rc.1 JettKit-Setup-1.0.0-rc.1-x64.exe --repo jettt017/jettKit --yes
   gh release delete-asset v1.0.0-rc.1 JettKit-Setup-1.0.0-rc.1-x64.exe.sha256 --repo jettt017/jettKit --yes
   gh release delete-asset v1.0.0-rc.2 JettKit-Setup-1.0.0-rc.2-x64.exe --repo jettt017/jettKit --yes
   gh release delete-asset v1.0.0-rc.2 JettKit-Setup-1.0.0-rc.2-x64.exe.sha256 --repo jettt017/jettKit --yes
   ```
2. Perbarui deskripsi (release notes) `v1.0.0-rc.1` dan `v1.0.0-rc.2` dengan banner eksplisit:
   > **SUPERSEDED / BINARY REMOVED:** Pre-release installer assets for `v1.0.0-rc.1` / `v1.0.0-rc.2` have been withdrawn to stop ongoing distribution of legacy third-party prebuilt FFmpeg/yt-dlp bundles. Please download **[`v1.0.0-rc.3`](https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.3)** (custom minimal FFmpeg + custom minimal yt-dlp with full corresponding source archives). Historical downloaders of RC.1/RC.2 may request corresponding source details via GitHub Issues referencing commit `a205323295fe2ab7b3b7c459c73cd5b025fdce48`.
3. Verifikasi via `gh release view v1.0.0-rc.1` dan `gh release view v1.0.0-rc.2` bahwa `assets` sudah kosong (`[]`).

### Verifikasi Pra-Penghapusan & Pasca-Eksekusi Opsi A (28 Desember 2026)

1. **Snapshot Pra-Penghapusan (`historical-inventory.json`, `2026-12-28T15:11:41+07:00`):**
   - `v1.0.0-rc.1` — `JettKit-Setup-1.0.0-rc.1-x64.exe` (`87.027.469` B / `83,00 MiB`, SHA-256 `527419080d51d39f7e82caee7d48cfc5b09e4095fdfeb4646879c78072d9802e`, `4` unduhan) & `.sha256` (`99` B, `1` unduhan).
   - `v1.0.0-rc.2` — `JettKit-Setup-1.0.0-rc.2-x64.exe` (`87.015.031` B / `82,98 MiB`, SHA-256 `4f6142f9d0e6b6e1a18244eec670e9b6aa479249b744effb57f39ea820a5afb4`, `4` unduhan) & `.sha256` (`99` B, `2` unduhan).
2. **Eksekusi Penghapusan Terbatas (Hanya `.exe`):**
   - `gh release delete-asset v1.0.0-rc.1 JettKit-Setup-1.0.0-rc.1-x64.exe --repo jettt017/jettKit --yes` → **BERHASIL**
   - `gh release delete-asset v1.0.0-rc.2 JettKit-Setup-1.0.0-rc.2-x64.exe --repo jettt017/jettKit --yes` → **BERHASIL**
3. **Verifikasi Pasca-Eksekusi (`gh release view`):**
   - `v1.0.0-rc.1`: `isPrerelease: true`, aset tersisa: `["JettKit-Setup-1.0.0-rc.1-x64.exe.sha256"]` (0 binary `.exe`); release notes diperbarui dengan banner *SUPERSEDED BY `v1.0.0-rc.3`*.
   - `v1.0.0-rc.2`: `isPrerelease: true`, aset tersisa: `["JettKit-Setup-1.0.0-rc.2-x64.exe.sha256"]` (0 binary `.exe`); release notes diperbarui dengan banner *SUPERSEDED BY `v1.0.0-rc.3`*.

---

## 4. Kewajiban Historis yang Tersisa

Menghentikan distribusi baru via Opsi A menghentikan pelanggaran berkelanjutan, namun **tidak menghapus** kewajiban historis terhadap **`8` pengunduh sebelumnya** (`4` RC.1 + `4` RC.2) apabila salah satu dari mereka mengajukan permintaan sumber secara tertulis:
1. **Simpan jejak provenance historis di repositori:**
   - Commit BtbN FFmpeg RC.1/RC.2 (`BtbN/FFmpeg-Builds@a205323295fe2ab7b3b7c459c73cd5b025fdce48`) dan profil rollback `btbn` di `scripts/sidecar-manifest.json` + `scripts/prepare-corresponding-source.ps1 -Mode legacy-btbn`.
   - Manifest `scripts/ytdlp-compliance-sources.json` (yt-dlp `2026.08.19`) dan profil rollback `upstream` di `scripts/sidecar-manifest.json`.
2. **Komitmen respons cepat:** Jika ada penerima historis RC.1/RC.2 yang meminta *Corresponding Source* atas binary lama yang telah mereka unduh, pemilik proyek berkomitmen merespons dan menyusun/mengirimkan arsip sumber historis atau memandu migrasi ke `v1.0.0-rc.3`+ dalam kerangka waktu pemulihan (*cure*) GPLv3 Pasal 8.
3. **Retensi dokumen:** Dokumen ini (`docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md`) dan `docs/DEPENDENCY_LICENSE_AUDIT.md` dipertahankan di repositori sebagai bukti itikad baik (*good-faith compliance record*).
