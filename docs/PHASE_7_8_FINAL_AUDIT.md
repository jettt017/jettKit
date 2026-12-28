# Phase 7.8 Final Audit — Canonical Pre-release `v1.0.0-rc.3`, Website Sync, Option A Historical Remediation & Live Verification

**Tanggal:** 28 Desember 2026 (WIB)  
**Versi:** `v1.0.0-rc.3` (`windowsNumeric: 1.0.0.3`) — **Published GitHub Pre-release (CI-Only Canonical, Unsigned)**  
**Status `v1.0.0` Stable:** **PENDING / BELUM DIRILIS** *(Menunggu Clean Windows 10/11 VM, Soak Test 30–60 menit, Review Visual Pemilik, & Code Signing SignPath Foundation)*

---

## 1. Ringkasan Eksekutif & 12 Poin Verifikasi Kanonik (Section 10)

| # | Parameter | Nilai Aktual Terverifikasi |
| --- | --- | --- |
| 1 | **Commit SHA (Version Bump & Kanonik RC.3)** | `f86f257f6b4ea539781078f356bce5d28f8f696f` (`f86f257`) |
| 2 | **GitHub Actions CI Run URL (Kanonik RC.3)** | [`https://github.com/jettt017/jettKit/actions/runs/52254617350`](https://github.com/jettt017/jettKit/actions/runs/52254617350) (`4/4` jobs **PASS**, Defender `CLEAN`, `cargo-audit` `0` vuln, `15/15` sidecar SHA-256) |
| 3 | **GitHub Pre-release URL** | [`https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.3`](https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.3) (`isPrerelease: true`, **6** aset terlampir) |
| 4 | **Direct Download URL** | `https://github.com/jettt017/jettKit/releases/download/v1.0.0-rc.3/JettKit-Setup-1.0.0-rc.3-x64.exe` (terverifikasi unduh langsung ke `D:\temp` 100% SHA-256 identik) |
| 5 | **Installer Size Aktual** | **`40,37 MiB`** (`42.335.821` bytes — turun `-51,3%` dari `82,98 MiB` pada RC.2) |
| 6 | **SHA-256 Aktual (Installer)** | `0db47e8655932b02c6c243da47b0a2abe835728bbd7ab12436e3087d91cd3e77` |
| 7 | **Installed Footprint Aktual** | **`86,43 MiB`** (`90.630.348` bytes — turun `-63,1%` dari `234,17 MiB` pada RC.2; `16` file di `bin\`, `9` file di `licenses\`) |
| 8 | **Hasil Upgrade RC.2 → RC.3 & RC.1 → RC.3** | **PASS (keduanya):** RC.2 (`234,17 MiB`) → RC.3 (`86,43 MiB`) dan RC.1 (`234,23 MiB`) → RC.3 (`86,43 MiB`) menghapus `100%` legacy BtbN DLL (`0` leftover), `15/15` sidecar SHA-256 PASS, `jettkit.db` & preferensi SHA-256 identik, stripped-PATH launch stabil, Downloader analyze PASS (`24` format), uninstall `0` leftover. |
| 9 | **Verifikasi Website Production Vercel** | **PASS 100%:** `https://jettkit.vercel.app/` (bundle live `index-o-YQDYwu.js`, desain Opal Spectrum 100% utuh) menampilkan `v1.0.0-rc.3`, `40.37 MiB`, dan SHA-256 `0db47e86...`; unduhan langsung dari URL pada halaman website menghasilkan `42.335.821` B dengan SHA-256 **100% identik** dengan GitHub Release `v1.0.0-rc.3`; Vitest `17/17 PASS`, Vite build `PASS`. |
| 10 | **Status Remediasi RC.1 & RC.2 (Opsi A)** | **SELESAI DIEKSEKUSI** pasca-verifikasi RC.3: hanya `JettKit-Setup-1.0.0-rc.1-x64.exe` & `JettKit-Setup-1.0.0-rc.2-x64.exe` yang dihapus; tag, source code, `.sha256`, dan release notes (dengan banner *SUPERSEDED BY `v1.0.0-rc.3`*) dipertahankan. Kewajiban historis 8 pengunduh terdahulu didokumentasikan jujur di [`docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md`](RC2_CORRESPONDING_SOURCE_OBLIGATION.md). |
| 11 | **Status SignPath Readiness** | **READY FOR OWNER SUBMISSION (`NOT SUBMITTED`)** — [`docs/SIGNPATH_APPLICATION.md`](SIGNPATH_APPLICATION.md) & [`docs/SIGNPATH_READINESS.md`](SIGNPATH_READINESS.md) diperbarui untuk `v1.0.0-rc.3`; formulir tidak dikirim otomatis, menunggu email & pengiriman manual pemilik di `https://signpath.org/apply`. |
| 12 | **Remaining Blockers Sebelum `v1.0.0` Stable** | (1) Clean Windows 10 & Windows 11 x64 end-user VM test (WebView2 tersedia & absen, air-gapped); (2) Soak test 30–60 menit penuh; (3) Review visual pemilik (2 tema ukuran laptop); (4) Pengajuan & persetujuan Authenticode Code Signing SignPath Foundation. |

---

## 2. Manifest Lengkap Aset GitHub Pre-release `v1.0.0-rc.3`

| Aset | Ukuran | SHA-256 |
| --- | ---: | --- |
| `JettKit-Setup-1.0.0-rc.3-x64.exe` | `42.335.821` B (`40,37 MiB`) | `0db47e8655932b02c6c243da47b0a2abe835728bbd7ab12436e3087d91cd3e77` |
| `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz` | `50.298.994` B (`47,97 MiB`) | `d2ab7d1a03807a21700f479e9db8b14efbc8992a7280bd83c12627c6b34afe92` |
| `JettKit-ytdlp-Minimal-Source-Archive.tar.gz` | `47.252.901` B (`45,06 MiB`) | `5b0a48f1364e29ddedbdb35c2cd9fce10df8646eb8a2021f6f6fd3ba2f7cdb89` |
| `JettKit-ytdlp-Minimal-1.0.0-rc.3-sbom.cdx.json` | `11.828` B (`11,55 KiB`) | `94e96935b55400f397209339fd7dde4348fcf880c0572f6d61595c991b2461fb` |
| `JettKit-Third-Party-Licenses-1.0.0-rc.3.zip` | `53.542` B (`52,29 KiB`) | `b16621f676e0bb4440614ab4dd052a97c9cc51cea0011f17d98fa7d66459df5a` |
| `SHA256SUMS.txt` | `554` B | Manifest integritas seluruh 5 aset di atas |

---

## 3. Verifikasi Live Deployment & Live CI (Pasca-Push Stage 2)

- **Live Vercel Production (`https://jettkit.vercel.app/`):** **PASS 100%** — Bundle live `https://jettkit.vercel.app/assets/index-o-YQDYwu.js` terverifikasi memuat `v1.0.0-rc.3`, `40.37 MiB`, dan `0db47e8655932b02c6c243da47b0a2abe835728bbd7ab12436e3087d91cd3e77`. Unduhan langsung dari URL yang diekstrak dari halaman live Vercel menghasilkan `42.335.821` bytes dengan SHA-256 `0db47e8655932b02c6c243da47b0a2abe835728bbd7ab12436e3087d91cd3e77` (**100% identik** dengan GitHub Pre-release `v1.0.0-rc.3`).
- **Live GitHub Actions CI (`ci-windows.yml`, commit `e265490`):** **PASS 4/4 JOBS HIJAU** — Run [`#52259329779`](https://github.com/jettt017/jettKit/actions/runs/52259329779) (`9m1s`):
  1. `Rust Dependency Security Audit (cargo-audit)` — `success` (`35s`)
  2. `Frontend Build, Version Check & npm Audit` — `success` (`2m7s`)
  3. `Rust Regression Tests & Clippy` — `success` (`3m38s`)
  4. `Build Tauri + Hybrid NSIS Installer & Defender Scan` — `success` (`3m34s`)

---

## 4. Matriks Status Jujur (`PASSED` / `FAILED` / `BLOCKED` / `PENDING`)

### PASSED
- **CI Canonical Build RC.3 (Run `#52254617350`):** `4/4` jobs hijau, Defender `CLEAN`, `cargo-audit` `0` vuln, `15/15` sidecar SHA-256.
- **Automated Release Compliance Gate (`-Target public-release`):** `COMPLIANT_COMPLETE` (`26/26 PASS`, `0` warnings, `0` failures).
- **GitHub Pre-release `v1.0.0-rc.3` (`--prerelease`):** Tag `v1.0.0-rc.3` pada `f86f257`, 6 aset terpublikasi, direct download terverifikasi `100%` SHA-256 identik (`0db47e86...`).
- **Upgrade & Fresh Install Matrix (Stage 1):** RC.2 → RC.3 (`PASS`), RC.1 → RC.3 (`PASS`), Fresh RC.3 (`PASS`, `86,43 MiB`, `0` leftover).
- **Website Metadata Sync & Unit Tests:** `website/src/data/release.ts` & `VerifyDownloadDialog.test.tsx` selaras RC.3 tanpa perubahan desain Opal Spectrum; `npm --prefix website run test` (`17/17 PASS`), `npm --prefix website run build` (`PASS`), `npm run check:version` (`PASS`), `npm run check:release-metadata` (`PASS`).
- **Historical Remediation (Option A):** Aset `.exe` lama di `v1.0.0-rc.1` dan `v1.0.0-rc.2` dihapus; tag, `.sha256`, dan release notes *Superseded* dipertahankan.

### FAILED
- **Tidak ada (`0` kegagalan aktif).**

### BLOCKED
- **Clean Windows 10 & Windows 11 x64 End-User VM Test** (WebView2 tersedia & absen, air-gapped offline UI) — membutuhkan lingkungan VM bersih di luar host dev & GitHub Actions runner.
- **Soak Test 30–60 Menit Penuh** — belum dijalankan pada sesi ini.

### PENDING
- **Pengajuan & Persetujuan SignPath Foundation:** Menunggu pemilik melengkapi email di `docs/SIGNPATH_APPLICATION.md` dan mengajukan manual di `https://signpath.org/apply`.
- **Review Visual Pemilik:** Review 2 tema pada ukuran layar laptop (`docs/workflows/PROGRESS.md`).
- **Promosi ke `v1.0.0` Stable:** Tetap ditunda sampai seluruh item *Blocked* & *Pending* di atas selesai.
