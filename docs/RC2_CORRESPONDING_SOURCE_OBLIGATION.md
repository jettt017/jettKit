# Kewajiban GPLv3 Corresponding Source untuk Pre-release `v1.0.0-rc.2` (dan `v1.0.0-rc.1`)

**Tanggal:** 28 Desember 2026 (WIB · Phase 7.7.3 / Milestone 7.7.3.3)  
**Status Dokumen:** Catatan kepatuhan teknis/rilis terpisah — **tanpa memodifikasi GitHub Release `v1.0.0-rc.2` maupun `website/src/data/release.ts` yang sudah terbit.**

> [!IMPORTANT]
> **Pemisahan Teknis vs Interpretasi Hukum:** Dokumen ini adalah prosedur kepatuhan teknis dan tata kelola rilis, bukan nasihat hukum resmi (*not formal legal advice*).

---

## 1. Mengapa RC.2 Memiliki Kewajiban Terpisah dari Custom Minimal FFmpeg

- Mulai Milestone 7.7.3.2 & 7.7.3.3, JettKit memiliki pipeline build **Custom Minimal FFmpeg Windows x64** (`.github/workflows/build-ffmpeg-windows.yml`) yang menghasilkan binary minimal dan arsip *Corresponding Source* 100% lengkap (`COMPLIANT_COMPLETE`) secara otomatis dari job yang sama.
- Namun, **beralih ke Custom Minimal FFmpeg untuk rilis berikutnya (`v1.0.0-rc.3` / `v1.0.0`) tidak menghapus kewajiban GNU GPLv3 Pasal 6 atas binary `v1.0.0-rc.1` dan `v1.0.0-rc.2` yang sudah pernah didistribusikan secara publik**.
- Baik `v1.0.0-rc.1` maupun `v1.0.0-rc.2` membundel binary pra-kompilasi `BtbN/FFmpeg-Builds` (`win64-gpl-shared`, `N-130772-g8f210b5753-20261225`, commit `a205323295fe2ab7b3b7c459c73cd5b025fdce48`) yang menautkan secara statis (`--pkg-config-flags=--static`) **~70 pustaka eksternal**.

## 2. Status Saat Ini (Tanpa Mengubah Aset RC.2 yang Sudah Terbit)

- Aset GitHub Release `v1.0.0-rc.2` dan metadata `website/src/data/release.ts` **tidak diubah** pada tahap ini agar integritas checksum historis tetap terjaga.
- Status kepatuhan distribusi publik GPLv3 untuk binary RC.2 tetap tercatat jujur sebagai **`BLOCKED_FOR_PUBLIC_GPLV3_DISTRIBUTION`** pada:
  - [`docs/DEPENDENCY_LICENSE_AUDIT.md`](DEPENDENCY_LICENSE_AUDIT.md)
  - `scripts/prepare-corresponding-source.ps1 -Mode legacy-btbn`
  - `scripts/verify-corresponding-source.ps1 -Mode legacy-btbn -FailOnBlockedCompliance` (wajib gagal / fail-closed).

## 3. Rencana Remediasi Resmi Saat Transisi ke `v1.0.0-rc.3` / `v1.0.0`

Pemilik proyek memilih salah satu dari dua jalur remediasi berikut begitu `v1.0.0-rc.3` (Custom Minimal FFmpeg + arsip *Corresponding Source* 100% `COMPLIANT_COMPLETE`) selesai diintegrasikan dan diverifikasi pada Stage 3:

1. **Opsi A — Penghentian Distribusi Pre-release Historis (Direkomendasikan):**
   - Publikasikan `v1.0.0-rc.3` (menggunakan Custom Minimal FFmpeg) beserta aset `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz` + `.sha256` + `source-manifest.json` di halaman GitHub Release yang sama.
   - Arahkan website resmi (`website/src/data/release.ts`) sepenuhnya ke `v1.0.0-rc.3`.
   - Hentikan distribusi lanjutan binary `.exe` pre-release `v1.0.0-rc.1` dan `v1.0.0-rc.2` (tarik aset installer lama atau tandai *deprecated/superseded* sesuai prinsip remediasi GPLv3 Pasal 8).
   - Simpan catatan provenance BtbN (`a205323295fe2ab7b3b7c459c73cd5b025fdce48`) dan skrip `prepare-corresponding-source.ps1 -Mode legacy-btbn` untuk menanggapi permintaan sumber dari pengguna pre-release bila muncul.
2. **Opsi B — Jika Aset Binary RC.1/RC.2 Tetap Dipertahankan Publik:**
   - Jalankan satu kali job mirror penuh untuk seluruh ~70 resep `scripts.d/` pada `BtbN/FFmpeg-Builds@a205323295fe2ab7b3b7c459c73cd5b025fdce48` (termasuk `xvidcore` SVN rev `2204`, seluruh submodule, dan `cargo vendor`), lalu lampirkan arsip sumber lengkapnya pada halaman GitHub Release `v1.0.0-rc.1` dan `v1.0.0-rc.2`.

## 4. Batasan Fail-Closed Release Gate

- Mulai rilis berikutnya, `scripts/verify-corresponding-source.ps1 -Mode minimal -RequireArchive -FailOnBlockedCompliance` menjadi gerbang wajib (*fail-closed*):
  - **GAGAL** jika ada flag library eksternal yang aktif di `ffmpeg -buildconf` tetapi source tarball, checksum SHA-256, build script, atau lisensi upstream-nya tidak ada di manifest/arsip.
  - **GAGAL** jika `--enable-nonfree` ditemukan di `ffmpeg -buildconf`.
  - **GAGAL** jika checksum `.sha256` atau `source-manifest.json` tidak cocok dengan arsip `.tar.gz`.
