# SignPath Foundation & Open-Source Licensing Readiness — JettKit (`v1.0.0-rc.2`)

**Tanggal Evaluasi:** 27 Desember 2026 (WIB)  
**Versi Acuan:** `v1.0.0-rc.2` (Internal / Public Pre-release — **Unsigned**)  
**Status SignPath:** **BELUM MENDAFTAR & BELUM MENGGUNAKAN SIGNPATH FOUNDATION** *(dokumen ini adalah evaluasi kesiapan jujur sebelum pengajuan, bukan klaim persetujuan)*

---

## 1. Evaluasi Lisensi Open Source (MIT vs Apache-2.0 vs GPL-3.0)

> **Catatan Kepatuhan Pemilik:** File `LICENSE` **BELUM** diterapkan ke repositori. Keputusan pemilihan lisensi sepenuhnya berada di tangan pemilik proyek.

### Kondisi Arsitektur JettKit Saat Ini
- **Kode sumber JettKit sendiri** (React/TypeScript frontend, backend Rust/Tauri v2, Hybrid WebView2 Launcher Rust, skrip NSIS) seluruhnya menggunakan pustaka permisif (**MIT**, **Apache-2.0**, **ISC**, **zlib/libpng**).
- **Sidecar `pdfium.dll`** berlisensi **Apache-2.0 / BSD-3-Clause** (kompatibel dengan seluruh opsi lisensi).
- **Sidecar `yt-dlp.exe`** berlisensi **The Unlicense** (domain publik, kompatibel dengan seluruh opsi lisensi).
- **Sidecar `FFmpeg` / `FFprobe` (`BtbN/FFmpeg-Builds` `win64-gpl-shared` dengan `libx264` & `libx265`)** berlisensi **GNU GPL v3.0**.
  - JettKit memanggil `ffmpeg.exe` dan `ffprobe.exe` sebagai **proses eksternal terpisah** (`std::process::Command::new`), **bukan** *static/dynamic linking* ke binary `jettkit.exe`.
  - Namun, karena installer `JettKit-Setup-*.exe` **membundel** binary FFmpeg GPLv3 di dalam paket yang sama (`bin/`), distribusi publik installer tetap wajib memenuhi Pasal 6 GNU GPL v3 untuk komponen FFmpeg (menyertakan `licenses/LICENSE.GPLv3`, atribusi, serta *Corresponding Source* / *Written Source Offer*).

### Perbandingan Objektif 3 Opsi Lisensi OSI-Approved

| Kriteria | **MIT License** | **Apache-2.0 License** | **GNU GPL-3.0-only / GPL-3.0-or-later** |
| --- | --- | --- | --- |
| **Status OSI-Approved (syarat SignPath Foundation)** | Ya | Ya | Ya |
| **Kompatibilitas dengan sidecar FFmpeg GPLv3 (separate process / aggregate)** | Kompatibel *(kode JettKit tetap MIT; komponen FFmpeg di `bin/` tetap tunduk pada GPLv3 beserta teks lisensi & source offer terpisah)* | Kompatibel *(Apache-2.0 secara eksplisit kompatibel satu arah dengan GPLv3)* | Kompatibel penuh *(seluruh paket seragam GPLv3; nol ambiguitas batas "aggregate vs combined work")* |
| **Perlindungan paten eksplisit** | Tidak ada klausul paten eksplisit | **Ada** (Pasal 3 Patent Grant & Patent Retaliation) | **Ada** (Pasal 11 Patent Grant) |
| **Kemudahan kontribusi & adopsi ekosistem Rust/Tauri** | Sangat tinggi (standar paling sederhana) | Sangat tinggi (selaras dengan dual-license ekosistem Rust/Tauri) | Sedang (copyleft kuat; membatasi reuse kode JettKit ke proyek non-GPL) |
| **Kewajiban bagi pihak yang memodifikasi & meredistribusi ulang JettKit** | Hanya mempertahankan copyright & notice MIT | Mempertahankan notice + `NOTICE` + catatan perubahan | Wajib membuka seluruh source code turunan di bawah GPLv3 |
| **Kewajiban FFmpeg GPLv3 saat membundel `win64-gpl-shared`** | **Tetap wajib** (`LICENSE.GPLv3` + Corresponding Source / Written Offer untuk FFmpeg) | **Tetap wajib** (`LICENSE.GPLv3` + Corresponding Source / Written Offer untuk FFmpeg) | **Wajib** (seragam untuk seluruh bundel termasuk JettKit & FFmpeg) |

### Ringkasan Rekomendasi Teknis (Untuk Keputusan Pemilik)
1. **Opsi 1 — Apache-2.0 (atau MIT) untuk kode JettKit + kepatuhan GPLv3 eksplisit untuk sidecar FFmpeg:** pilihan paling umum untuk aplikasi desktop open source yang memanggil FFmpeg sebagai *external CLI process* terpisah. **Apache-2.0** lebih unggul daripada MIT bila menginginkan perlindungan paten eksplisit dan selaras dengan `pdfium.dll` serta ekosistem Rust/Tauri.
2. **Opsi 2 — GPL-3.0-only (atau GPL-3.0-or-later):** pilihan paling konservatif secara hukum jika pemilik menginginkan seluruh distribusi (kode JettKit + sidecar FFmpeg) berada di bawah satu payung copyleft yang seragam dan memastikan fork pihak ketiga tetap open source.
3. **Catatan Alternatif di Masa Depan:** jika kelak pemilik ingin menghindari kewajiban GPLv3 sama sekali pada installer, opsi teknisnya adalah mengganti sidecar ke build FFmpeg **LGPL** (tanpa `libx264`/`libx265`, memakai OpenH264/SVT-AV1/HW encoder), namun hal tersebut mengubah spesifikasi encoder v1.0 sehingga **tidak** dilakukan di v1.0.

---

## 2. Checklist Persyaratan SignPath Foundation (Evaluasi Jujur)

SignPath Foundation menyediakan layanan **Authenticode Code Signing gratis** khusus untuk proyek **Free and Open Source Software (FOSS)** yang memenuhi kebijakan transparansi, keamanan rantai pasok, dan tata kelola.

| # | Persyaratan SignPath Foundation | Status Aktual JettKit (`v1.0.0-rc.2`) | Kekurangan / Tindakan yang Masih Diperlukan |
| --- | --- | --- | --- |
| 1 | **Repositori publik dengan lisensi OSI-approved (`LICENSE` di root)** | **BELUM TERPENUHI** | Belum ada file `LICENSE` di root repo (menunggu keputusan pemilik: MIT vs Apache-2.0 vs GPL-3.0). |
| 2 | **Kebijakan Code Signing publik (mis. `CODE_SIGNING_POLICY.md` atau bagian di `SECURITY.md` / `README.md`)** | **BELUM TERPENUHI** | Wajib menyatakan ruang lingkup penandatanganan, siapa *approver*, bahwa hanya rilis resmi dari CI yang ditandatangani, dan kebijakan privasi ("This program will not transfer any information to other networked systems unless specifically requested by the user" — atau pengecualian eksplisit untuk fitur Downloader). |
| 3 | **Build 100% dari CI publik yang dapat diaudit (GitHub Actions)** | **TERPENUHI (Terverifikasi CI)** | Workflow `.github/workflows/ci-windows.yml` lulus hijau 4/4 job pada runner publik `windows-latest` (Run [`#52123609822`](https://github.com/jettt017/jettKit/actions/runs/52123609822), commit `d25f7b6`): `npm audit`, `cargo audit` (`0` vuln), strict SHA-256 11/11 sidecar, `cargo clippy` & `cargo test`, build Tauri + Hybrid NSIS Installer (`JettKit-Setup-1.0.0-rc.2-x64.exe`), Microsoft Defender clean, upload artifact (`17982821325`), dan step SignPath safe no-op (`[SIGNPATH SKIPPED - UNSIGNED]`, `0` credentials). |
| 4 | **Tidak ada binary eksternal tak terverifikasi di Git; seluruh sidecar diverifikasi provenance & SHA-256** | **TERPENUHI (Siap)** | `0` binary di Git; manifest pinned `scripts/sidecar-manifest.json` + gate `scripts/security-verify.ps1` sudah aktif. |
| 5 | **Tidak ada rahasia/kredensial di repositori** | **TERPENUHI** | `0` credentials di repo; `scripts/sign-artifact.ps1` hanya membaca env/CI secrets. |
| 6 | **Kebijakan privasi jelas & sesuai perilaku aktual aplikasi** | **TERPENUHI** | `PRIVACY.md` + section Security & Trust pada `website/` secara transparan menjelaskan mode lokal vs Downloader publik. |
| 7 | **Tim/Maintainer & rekam jejak proyek open source publik (komunitas, kontribusi, issue tracker, riwayat rilis)** | **PERLU PENGUATAN** | Proyek masih solo maintainer dan berstatus RC awal (`v1.0.0-rc.2`). SignPath Foundation mengevaluasi kematangan & manfaat publik proyek secara manual. |
| 8 | **2FA (Two-Factor Authentication) pada akun GitHub maintainer & branch protection pada `main`** | **PERLU VERIFIKASI PEMILIK** | Pemilik perlu memastikan GitHub 2FA aktif dan mengaktifkan *branch protection* / *required checks* pada `main` sebelum mengajukan. |

---

## 3. Rencana Integrasi Code Signing Opsional

Skrip `scripts/sign-artifact.ps1` sudah dirancang agar **siap pakai tanpa mengubah arsitektur build** baik untuk sertifikat OV/EV pribadi maupun SignPath Foundation di masa mendatang:

1. **Mode Tanpa Sertifikat (Saat Ini — Default Aman):**
   - `scripts/sign-artifact.ps1` berjalan sebagai *safe no-op* (`exit 0`, mencetak `[SIGNING SKIPPED - UNSIGNED]`).
   - Build lokal dan CI tetap lulus tanpa kredensial.
2. **Mode Sertifikat PFX / Token EV (Masa Depan — Lokal atau CI Secret):**
   - Set environment variable `JETTKIT_SIGN_PFX_BASE64` + `JETTKIT_SIGN_PFX_PASSWORD` (atau `JETTKIT_SIGN_PFX_PATH` / `JETTKIT_SIGN_THUMBPRINT`).
   - Skrip otomatis memanggil Windows SDK `signtool.exe sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256` lalu memverifikasi dengan `signtool.exe verify /pa /v`.
3. **Mode SignPath Foundation (Setelah Pengajuan Disetujui):**
   - Set `SIGNPATH_EXTERNAL_SIGNING=true` pada job build CI agar `scripts/sign-artifact.ps1` menunda signing lokal.
   - Tambahkan step resmi `signpath/github-action-submit-signing-request` pada workflow release GitHub Actions menggunakan GitHub Secrets (`SIGNPATH_API_TOKEN`, `SIGNPATH_ORGANIZATION_ID`, `SIGNPATH_PROJECT_SLUG`, `SIGNPATH_SIGNING_POLICY_SLUG`) dengan *approval gate* manual sebelum publikasi rilis.
   - **Penting:** jangan pernah mengklaim JettKit ditandatangani oleh SignPath sebelum pengajuan resmi disetujui dan artefak rilis benar-benar memiliki tanda tangan Authenticode yang terverifikasi oleh `signtool verify /pa`.

---

## 4. Langkah Konkret Menuju Pengajuan SignPath Foundation

1. Pemilik memutuskan dan menerapkan file `LICENSE` (OSI-approved: Apache-2.0, MIT, atau GPL-3.0).
2. ~~Aktifkan GitHub Actions CI/CD publik dengan provenance gate, `npm audit`, `cargo audit`, dan Microsoft Defender scan (Phase 7.6 Bagian 2).~~ **SELESAI** — terverifikasi lulus hijau pada Run [`#52123609822`](https://github.com/jettt017/jettKit/actions/runs/52123609822).
3. Tambahkan kebijakan keamanan & code signing (`SECURITY.md`) serta aktifkan 2FA + *branch protection* pada branch `main`.
4. Siapkan halaman rilis publik `v1.0.0` dengan *Corresponding Source* / *Written Source Offer* GPLv3 untuk FFmpeg.
5. Ajukan pendaftaran ke **SignPath Foundation** setelah syarat 1–4 terpenuhi, lalu hubungkan workflow release ke `signpath/github-action-submit-signing-request`.
