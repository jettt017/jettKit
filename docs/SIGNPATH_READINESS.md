# SignPath Foundation & Open-Source Licensing Readiness — JettKit (`v1.0.0-rc.2`)

**Tanggal Evaluasi Ulang:** 27 Desember 2026 (WIB · Phase 7.7)  
**Versi Acuan:** `v1.0.0-rc.2` (Internal Release Candidate — **Unsigned**)  
**Status SignPath:** **BELUM MENDAFTAR & BELUM MENGGUNAKAN SIGNPATH FOUNDATION** *(dokumen ini adalah audit kesiapan jujur sebelum pengajuan resmi, bukan klaim persetujuan atau layanan signing aktif)*

---

## 1. Status Lisensi Open Source & Tata Kelola (Hasil Audit Phase 7.7)

> **Status Lisensi Resmi (`D012`):** File [`LICENSE`](../LICENSE) (**MIT License**, `Copyright (c) 2026 Gani Abi Saputra Van Sigu`) telah resmi disetujui dan diterapkan di root repositori bersama metadata `license = "MIT"` pada seluruh manifest (`package.json`, `website/package.json`, `src-tauri/Cargo.toml`, `installer/hybrid/launcher/Cargo.toml`). Audit lengkap seluruh dependensi tercatat di [`docs/OPEN_SOURCE_GOVERNANCE.md`](OPEN_SOURCE_GOVERNANCE.md).

### Ringkasan Hasil Audit Empiris Dependensi (`v1.0.0-rc.2`)
- **Source code original JettKit** (React/TypeScript frontend, backend Rust/Tauri v2, Hybrid WebView2 Launcher Rust, skrip NSIS, website): **100% milik sendiri** (`Copyright (c) 2026 Gani Abi Saputra Van Sigu`), resmi berlisensi **MIT License** ([`LICENSE`](../LICENSE)).
- **Rust Backend (`src-tauri`, target `x86_64-pc-windows-msvc`):** `291` crate eksternal — `286` permisif (`MIT`, `Apache-2.0`, `BSD-3-Clause`, `Zlib`, `ISC`, `Unlicense`, dll.) + `5` crate transitif **MPL-2.0** tak termodifikasi (`cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors`). **0 crate GPL/LGPL/AGPL**.
- **Hybrid Launcher (`installer/hybrid/launcher`, target `x86_64-pc-windows-msvc`):** `93` crate eksternal — **100% permisif**, **0 crate GPL/LGPL/AGPL/MPL**.
- **npm Packages:** Root (`174` paket) & `website/` (`159` paket) — **0 paket GPL/LGPL/AGPL**; runtime 100% permisif (`MIT`, `ISC`, `Apache-2.0 OR MIT`), hanya `lightningcss*` (`MPL-2.0`) dan `caniuse-lite` (`CC-BY-4.0`) sebagai *build-time devDependencies*.
- **Sidecar `PDFium` (`pdfium.dll`, `chromium/8230`):** **Apache-2.0 AND BSD-3-Clause** — kompatibel penuh dengan MIT (atribusi di `NOTICE` & `THIRD_PARTY_LICENSES.md`).
- **Sidecar `yt-dlp` (`yt-dlp.exe`, `2026.08.19`):** **The Unlicense** — kompatibel penuh dengan MIT.
- **Sidecar `FFmpeg` / `FFprobe` (`BtbN/FFmpeg-Builds` `win64-gpl-shared`, `N-130772-g8f210b5753-20261225`):** **GNU GPL-3.0-only** *(menyertakan `libx264` & `libx265`)*.
  - Dipanggil murni sebagai **proses anak terpisah** (`std::process::Command::new`) tanpa *static/dynamic linking* ke `jettkit.exe` (*GPLv3 Section 5 Aggregate*).
  - **Kewajiban wajib distribusi installer publik:** membundel `licenses/LICENSE.GPLv3` (sudah aktif), mempertahankan atribusi (`NOTICE` & `THIRD_PARTY_LICENSES.md`), serta menyediakan **Corresponding Source** (arsip/mirror sumber + `ffmpeg -buildconf` untuk build exact yang didistribusikan) sesuai GPLv3 Pasal 6(d).

### Perbandingan Singkat Opsi Lisensi OSI-Approved

| Kriteria | **MIT License (Aktif — Resmi Diterapkan)** | **Apache-2.0 License (Alternatif)** | **GNU GPL-3.0-only (Alternatif Konservatif)** |
| --- | --- | --- | --- |
| **OSI-Approved (syarat SignPath)** | Ya | Ya | Ya |
| **Kompatibel dengan seluruh dependensi & FFmpeg separate process** | Ya *(dengan kepatuhan GPLv3 Pasal 6 terpisah untuk FFmpeg)* | Ya *(dengan kepatuhan GPLv3 Pasal 6 terpisah untuk FFmpeg)* | Ya *(seluruh bundel seragam GPLv3)* |
| **Klausul paten eksplisit** | Tidak ada | Ada (Pasal 3) | Ada (Pasal 11) |
| **Status dokumen di repo** | Aktif di root [`LICENSE`](../LICENSE) | Tidak dipilih | Tidak dipilih |

Lihat analisis risiko & rekomendasi lengkap di [`docs/OPEN_SOURCE_GOVERNANCE.md`](OPEN_SOURCE_GOVERNANCE.md).

---

## 2. Re-Audit Checklist Persyaratan SignPath Foundation (Kondisi Aktual 27 Des 2026)

SignPath Foundation menyediakan layanan **Authenticode Code Signing gratis** khusus untuk proyek **Free and Open Source Software (FOSS)** yang non-komersial/transparan serta memenuhi syarat keamanan rantai pasok dan tata kelola.

| # | Persyaratan SignPath Foundation | Status Aktual (`v1.0.0-rc.2`) | Bukti Aktual / Tindakan Tersisa |
| --- | --- | --- | --- |
| 1 | **Model Free & Open Source (non-komersial / tanpa monetisasi tertutup)** | **TERPENUHI** | Keputusan resmi `D011` membatalkan seluruh rencana freemium/monetisasi/subscription/payment gateway (`JettKit_Project_Plan.md`, `docs/workflows/DECISIONS.md`, `README.md`). |
| 2 | **Repositori publik dengan lisensi OSI-approved (`LICENSE` di root)** | **TERPENUHI** | File [`LICENSE`](../LICENSE) (**MIT License**, OSI-approved, `Copyright (c) 2026 Gani Abi Saputra Van Sigu`) resmi diterapkan di root repo (`D012`), selaras dengan metadata `license` pada `package.json`, `website/package.json`, `src-tauri/Cargo.toml`, dan `installer/hybrid/launcher/Cargo.toml`. |
| 3 | **Kebijakan Code Signing publik (ruang lingkup, approver, CI-only, & pernyataan privasi SignPath)** | **TERPENUHI** | [`CODE_SIGNING_POLICY.md`](../CODE_SIGNING_POLICY.md) sudah dibuat di root repo dengan pernyataan privasi standar SignPath (*"This program will not transfer any information to other networked systems unless specifically requested by the user"* + klarifikasi eksplisit Downloader), ruang lingkup artefak, peran approver, dan status unsigned aktual. |
| 4 | **Kebijakan Keamanan & Tata Kelola Open Source publik** | **TERPENUHI** | [`SECURITY.md`](../SECURITY.md), [`CONTRIBUTING.md`](../CONTRIBUTING.md), [`CODE_OF_CONDUCT.md`](../CODE_OF_CONDUCT.md), [`NOTICE`](../NOTICE), [`PRIVACY.md`](../PRIVACY.md), dan [`README.md`](../README.md) telah tersedia di root repo. |
| 5 | **Build 100% dari CI publik yang dapat diaudit (GitHub Actions)** | **TERPENUHI (Terverifikasi CI)** | Workflow `.github/workflows/ci-windows.yml` lulus hijau 4/4 job pada runner publik `windows-latest` (Run [`#52123609822`](https://github.com/jettt017/jettKit/actions/runs/52123609822), commit `d25f7b6`): `npm audit` (`0`), `cargo audit` (`0`), strict SHA-256 11/11 sidecar, `cargo clippy`, `cargo test`, build Tauri + Hybrid NSIS Installer, Microsoft Defender clean (`0` deteksi), dan step SignPath safe no-op (`[SIGNPATH SKIPPED - UNSIGNED]`). |
| 6 | **Tidak ada binary eksternal tak terverifikasi & tidak ada rahasia/kredensial di Git** | **TERPENUHI** | `0` binary eksternal di Git, `0` credentials di repo; manifest pinned `scripts/sidecar-manifest.json` + gate `scripts/security-verify.ps1` (`npm run check:security`) aktif. |
| 7 | **2FA (Two-Factor Authentication) akun GitHub maintainer & branch protection pada `main`** | **PERLU VERIFIKASI PEMILIK (Blocker Tersisa)** | Tidak dapat diverifikasi secara lokal dari Git; pemilik wajib memastikan GitHub 2FA aktif dan mengaktifkan *branch protection* / *required status checks* (`ci-windows.yml`) pada branch `main` di pengaturan GitHub. |
| 8 | **Kematangan proyek & manfaat publik (evaluasi manual SignPath Foundation)** | **PERLU PENGUATAN (Evaluasi Manual)** | Proyek saat ini dikelola solo maintainer (`@jettt017`) pada tahap RC (`v1.0.0-rc.2`). Ketersediaan dokumentasi flagship (`README.md`), CI hijau publik, dan tata kelola FOSS memperkuat aplikasi, namun keputusan akhir tetap melalui tinjauan manual SignPath Foundation. |

---

## 3. Rencana Integrasi Code Signing Opsional

Skrip `scripts/sign-artifact.ps1` tetap dirancang sebagai *safe no-op* secara default dan siap diaktifkan tanpa mengubah arsitektur build:

1. **Mode Tanpa Sertifikat (Saat Ini — Default Aman):**
   - `scripts/sign-artifact.ps1` keluar dengan `exit 0` (`[SIGNING SKIPPED - UNSIGNED]`) tanpa kredensial.
2. **Mode Sertifikat Authenticode PFX / Token EV (Opsional):**
   - Mendukung `JETTKIT_SIGN_PFX_BASE64` + `JETTKIT_SIGN_PFX_PASSWORD` (atau `JETTKIT_SIGN_PFX_PATH` / `JETTKIT_SIGN_THUMBPRINT`) dengan `signtool.exe sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256` + `signtool.exe verify /pa /v`.
3. **Mode SignPath Foundation (Hanya Setelah Pengajuan Resmi Disetujui):**
   - Set `SIGNPATH_EXTERNAL_SIGNING=true` pada workflow release GitHub Actions agar `scripts/sign-artifact.ps1` menunda signing lokal.
   - Hubungkan `signpath/github-action-submit-signing-request` menggunakan GitHub Secrets (`SIGNPATH_API_TOKEN`, `SIGNPATH_ORGANIZATION_ID`, `SIGNPATH_PROJECT_SLUG`, `SIGNPATH_SIGNING_POLICY_SLUG`) dengan *manual approval gate* maintainer.
   - **Larangan Klaim Palsu:** Jangan pernah mencantumkan badge atau pernyataan "Signed by SignPath" sebelum aplikasi resmi disetujui dan artefak rilis benar-benar lolos `signtool verify /pa`.

---

## 4. Langkah Konkret Tersisa Sebelum Pengajuan SignPath Foundation

1. **~~Persetujuan & Penerapan Root `LICENSE`~~ (SELESAI):** Root [`LICENSE`](../LICENSE) (**MIT License**) dan metadata manifest telah resmi diterapkan dan diselaraskan (`D012`).
2. **Pengamanan Repositori GitHub:** Pemilik memverifikasi GitHub 2FA aktif dan mengaktifkan *branch protection* + *required CI checks* (`ci-windows.yml`) pada branch `main`.
3. **Corresponding Source GPLv3 FFmpeg:** Menyiapkan arsip/mirror *Corresponding Source* + `ffmpeg -buildconf` untuk binary FFmpeg yang dibundel sebelum publikasi rilis publik `v1.0.0`.
4. **Pengajuan Resmi SignPath Foundation:** Setelah poin 2–3 selesai, ajukan pendaftaran ke [SignPath Foundation](https://signpath.org/) dengan melampirkan tautan ke `LICENSE`, `CODE_SIGNING_POLICY.md`, `SECURITY.md`, `PRIVACY.md`, dan workflow `.github/workflows/ci-windows.yml`.
