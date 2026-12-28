# Kewajiban Distribusi & Opsi Remediasi Pre-release `v1.0.0-rc.2` (dan `v1.0.0-rc.1`)

**Tanggal:** 28 Desember 2026 (WIB · diperbarui pada Phase 7.7.3.1 Stage 1)  
**Status Dokumen:** Analisis risiko aktual & rekomendasi remediasi untuk keputusan pemilik — **tanpa memodifikasi GitHub Release `v1.0.0-rc.2` maupun `website/src/data/release.ts` pada tahap ini.**

> [!IMPORTANT]
> **Pemisahan Verifikasi Teknis vs Interpretasi Hukum:** Dokumen ini berisi analisis fakta teknis dan prosedur tata kelola rilis open-source, bukan nasihat hukum resmi (*not formal legal advice*).

---

## 1. Fakta Teknis & Analisis Risiko Aktual Pre-release `v1.0.0-rc.1` dan `v1.0.0-rc.2`

Beralih ke **Custom Minimal FFmpeg 7.1.3** pada rilis mendatang (`v1.0.0-rc.3`+) **tidak secara otomatis menghapus** kewajiban lisensi atas binary pre-release `v1.0.0-rc.1` dan `v1.0.0-rc.2` yang sudah pernah terpublikasi di GitHub Releases. Dua risiko kepatuhan aktual yang masih terbuka pada aset binary `v1.0.0-rc.1` dan `v1.0.0-rc.2`:

| Komponen pada Binary RC.1 / RC.2 | Fakta Teknis Terverifikasi | Risiko Kepatuhan Terbuka |
| --- | --- | --- |
| **FFmpeg `BtbN win64-gpl-shared`** (`N-130772-g8f210b5753-20261225`, commit `a205323295fe2ab7b3b7c459c73cd5b025fdce48`) | Terkompilasi `--enable-gpl --enable-version3 --pkg-config-flags=--static`, menautkan statis `~70` pustaka eksternal ke 7 DLL FFmpeg. GitHub Release RC.1 & RC.2 tidak menyertakan arsip *Corresponding Source* lengkap untuk `~65` pustaka eksternal BtbN tersebut. | **Tinggi (GPLv3 Pasal 6):** Selama binary RC.1/RC.2 terus tersedia untuk diunduh publik tanpa arsip *Corresponding Source* penuh, distribusi lanjutan tetap berstatus `BLOCKED_FOR_PUBLIC_GPLV3_DISTRIBUTION`. |
| **`yt-dlp.exe` (`2026.08.19`)** (PyInstaller standalone executable) | Hasil inspeksi CArchive/PYZ membuktikan executable membundel `mutagen 1.48.1` (`GPL-2.0-or-later`), `PyInstaller 6.22.0` bootloader (`GPL-2.0-or-later WITH Bootloader-exception`), `certifi 2026.07.22` (`MPL-2.0`), `CPython 3.10.11` (`PSF-2.0`), `OpenSSL 1.1.1t` (`OpenSSL/SSLeay`), `curl_cffi 0.16.0` (`libcurl-impersonate`/BoringSSL), `libffi-7.dll`, dll. Installer RC.1/RC.2 belum memasang `NOTICE` maupun `yt-dlp-THIRD_PARTY_LICENSES.txt` ke `$INSTDIR`. | **Sedang–Tinggi (GPL-2.0+ / MPL-2.0 / Notice):** Selain kekurangan notice di direktori instalasi RC.1/RC.2, binary prebuilt upstream belum memiliki bukti *binary-to-source provenance* 100% (`PARTIAL_UPSTREAM_BINARY_PROVENANCE`) dan memuat friksi lisensi OpenSSL 1.1.1t vs GPL. |

**Paparan Aktual Saat Ini (metrik `gh api` 28 Desember 2026):**
- Total unduhan historis lintas `v1.0.0-rc.1` dan `v1.0.0-rc.2` masih sangat kecil (`< 15` unduhan), keduanya bertanda *Pre-release* (bukan rilis stabil `v1.0.0`).
- Semakin cepat distribusi lanjutan binary RC.1/RC.2 dihentikan saat `v1.0.0-rc.3` terbit, semakin kecil paparan kepatuhan dan semakin selaras dengan prinsip pemulihan (*cure*) GPLv3 Pasal 8.

---

## 2. Status Saat Ini (Tidak Ada Perubahan pada RC.2 Publik)

Sesuai batasan Stage 1:
- Aset GitHub Release `v1.0.0-rc.2` (`JettKit-Setup-1.0.0-rc.2-x64.exe`, `82,98 MiB`, SHA-256 `4f6142f9d0e6b6e1a18244eec670e9b6aa479249b744effb57f39ea820a5afb4`) dan `website/src/data/release.ts` **tidak diubah** pada tahap ini.
- `npm run check:release-metadata` tetap **100% konsisten** dengan published RC.2.
- Status kepatuhan RC.2 tetap tercatat jujur sebagai **`BLOCKED_FOR_PUBLIC_GPLV3_DISTRIBUTION`** pada `docs/DEPENDENCY_LICENSE_AUDIT.md`, `THIRD_PARTY_LICENSES.md`, dan `scripts/verify-corresponding-source.ps1 -Mode legacy-btbn -FailOnBlockedCompliance`.

---

## 3. Matriks Opsi Remediasi Konkret untuk Keputusan Pemilik

Pemilik proyek perlu memilih salah satu opsi berikut saat mempublikasikan `v1.0.0-rc.3` (yang membawa **Custom Minimal FFmpeg 7.1.3** `COMPLIANT_COMPLETE` + notice installer lengkap):

| Opsi | Tindakan Konkret | Kelebihan | Kekurangan / Batasan | Rekomendasi |
| --- | --- | --- | --- | --- |
| **Opsi A — Unpublish / Takedown Binary RC.1 & RC.2 saat RC.3 Terbit** | 1. Publikasikan `v1.0.0-rc.3` (Custom Minimal FFmpeg + `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz` + `.sha256` + arsip `yt-dlp` compliance sources/notices).<br>2. Arahkan `website/src/data/release.ts` ke `v1.0.0-rc.3`.<br>3. Hapus aset `.exe` dari GitHub Release `v1.0.0-rc.1` dan `v1.0.0-rc.2` (atau ubah status rilis menjadi *draft/unpublished*), sambil menyisakan catatan rilis historis + tautan ke `v1.0.0-rc.3` serta pernyataan kesediaan menyediakan sumber BtbN bagi pengunduh historis.<br>4. Simpan commit provenance BtbN (`a205323295fe2ab7b3b7c459c73cd5b025fdce48`) & skrip `prepare-corresponding-source.ps1 -Mode legacy-btbn`. | Menghentikan distribusi lanjutan binary BtbN tak-patuh secara tuntas (selaras prinsip remediasi GPLv3 Pasal 8); beban pemeliharaan paling rendah; tidak perlu mirror ~70 repositori BtbN. | Tautan unduhan langsung lama (`.../v1.0.0-rc.2/JettKit-Setup-1.0.0-rc.2-x64.exe`) tidak lagi dapat diunduh; pengunduh historis tetap berhak meminta sumber bila pernah mengunduh. | **DIREKOMENDASIKAN** |
| **Opsi B — Supersede dengan RC.3 + Notice Eksplisit (Aset RC.2 Tetap Ada Sementara)** | 1. Publikasikan `v1.0.0-rc.3` & arahkan website ke RC.3.<br>2. Tambahkan banner peringatan `DEPRECATED / SUPERSEDED — DO NOT REDISTRIBUTE` di release notes RC.1 & RC.2, sementara file `.exe` tetap ada. | Tidak mematahkan tautan historis RC.2. | **Risiko tetap aktif:** Selama file `.exe` RC.1/RC.2 masih dapat diunduh publik tanpa *Corresponding Source* ~70 pustaka BtbN, kewajiban GPLv3 Pasal 6 terus berjalan setiap kali ada unduhan baru. | **TIDAK DIREKOMENDASIKAN** untuk jangka panjang |
| **Opsi C — Retroactive Full Mirror BtbN (~70 Resep) pada RC.1 & RC.2** | Jalankan job khusus untuk mem-mirror seluruh ~70 resep `scripts.d/` milik `BtbN/FFmpeg-Builds@a205323295fe2ab7b3b7c459c73cd5b025fdce48` (termasuk `xvidcore` SVN rev `2204`, seluruh submodule git, dan `cargo vendor` untuk `librav1e`/`librsvg`), lalu unggah arsip sumber raksasa tersebut ke halaman GitHub Release `v1.0.0-rc.1` dan `v1.0.0-rc.2`. | Memenuhi *Corresponding Source* FFmpeg RC.1/RC.2 secara penuh tanpa menghapus aset lama. | Upaya rekayasa & ukuran arsip sangat besar (ratusan MiB–GiB), rentan URL upstream berubah, dan tetap tidak menutup gap `PARTIAL_UPSTREAM_BINARY_PROVENANCE` pada `yt-dlp.exe` lama. | Hanya jika pemilik wajib mempertahankan unduhan RC.1/RC.2 |

### Catatan Tambahan Khusus `yt-dlp.exe` Sebelum `v1.0.0` Stabil
Baik Opsi A, B, maupun C menyelesaikan masalah **FFmpeg BtbN RC.2**. Untuk **`yt-dlp.exe`**, arsip `dist-compliance/JettKit-ytdlp-Compliance-Sources-2026.08.19.tar.gz` dan notice installer Stage 1 meningkatkan transparansi & pemenuhan notice secara signifikan, tetapi statusnya tetap jujur **`PARTIAL_UPSTREAM_BINARY_PROVENANCE`** selama menggunakan binary prebuilt `yt-dlp.exe` (Python 3.10 / OpenSSL 1.1.1t / `mutagen` GPL-2.0+ / prebuilt `curl_cffi` wheel). Sebelum rilis publik stabil `v1.0.0`, pemilik perlu memutuskan apakah akan:
1. **Membangun `yt-dlp.exe` sendiri di GitHub Actions** (Python 3.11+ dengan OpenSSL 3.x `Apache-2.0`, **tanpa `mutagen`** karena JettKit tidak memakai `--embed-metadata`/`--embed-thumbnail`, dan dengan arsip source lengkap), atau
2. Menerima risiko residu distribusi binary upstream `yt-dlp.exe` (dengan arsip source + notice lengkap yang dihasilkan `scripts/prepare-ytdlp-compliance.ps1`) hanya untuk pre-release sambil tetap mempertahankan instalasi standalone.

---

## 4. Fail-Closed Release Gate untuk Rilis Berikutnya

- **FFmpeg Custom Minimal (`v1.0.0-rc.3`+):** `scripts/verify-corresponding-source.ps1 -Mode minimal -RequireArchive -FailOnBlockedCompliance` wajib lulus (`0` failures, `COMPLIANT_COMPLETE`).
- **yt-dlp Compliance (`v1.0.0-rc.3`+):** `scripts/verify-ytdlp-compliance.ps1 -RequireArchive` memverifikasi integritas arsip source & notice `yt-dlp`, sementara flag ketat `-FailOnUnprovenBinary` sengaja fail-closed hingga binary-to-source provenance `yt-dlp.exe` mencapai 100% `PROVEN`.
