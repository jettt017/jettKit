# Phase 7.7.4 Final Audit — Custom Minimal `yt-dlp`, Compliance Gate, Installer Verification & Release Readiness

**Tanggal Audit:** 28 Desember 2026 (WIB)  
**Target Versi Repo:** `v1.0.0-rc.2` (tetap, tanpa version bump & tanpa perubahan `website/` maupun metadata publik RC.2)  
**Cakupan:** Phase 7.7.4 Stage 1–3 (Custom Minimal `yt-dlp` CI Build, Integration & Security Hardening, Functional Matrix & Benchmark, Automated Compliance Gate + 9 Negative Tests, Hybrid Installer Rebuild & Clean-Env Verification, Prosedur Opsi A RC.1/RC.2, Full Regression & Live CI Windows).

> [!IMPORTANT]
> **Pemisahan Verifikasi Teknis vs Interpretasi Hukum:** Dokumen ini menyajikan fakta teknis empiris dari build CI, inspeksi binary CArchive/PYZ, pengujian otomatis, dan verifikasi installer. Ringkasan kepatuhan lisensi bukan merupakan nasihat hukum resmi (*not formal legal advice*).

---

## 1. Enam Status Kesiapan Eksplisit

| # | Kategori Status | Verdict Aktual | Penjelasan & Bukti Jujur |
| --- | --- | --- | --- |
| 1 | **`CUSTOM YT-DLP BUILD READY`** | **`PASSED / READY`** | GitHub Actions Run [`#52242861600`](https://github.com/jettt017/jettKit/actions/runs/52242861600) (`build-minimal-ytdlp.yml`) menghasilkan `yt-dlp.exe` `2026.12.12` (`18,54 MiB`, SHA-256 `bf35c22a...`, `CPython 3.13.17`, **OpenSSL `3.5.9` Apache-2.0**, `0` `mutagen`, `0` `curl_cffi`, `0` `websockets`, `--noupx`, **`BYTE_FOR_BYTE_REPRODUCIBLE`** Build A == Build B `0` byte diff, `pip-audit 0` vuln, Microsoft Defender `CLEAN`, Source Archive `5b0a48f1...`, CycloneDX SBOM & build provenance). |
| 2 | **`TECHNICAL READINESS`** | **`PASSED / READY (Dev & CI)`** | Full regression lulus: `cargo check`, `cargo clippy --all-targets` (`0` error), `cargo test` (`src-tauri` seluruh suite + `7/7` `phase7_7_4_security_hardening`, `launcher` `6/6`), `npm audit` (`0` vuln), `npm run build`, `check:version`, `check:release-metadata` (`100%`), `check:security` (`15/15` sidecar SHA-256 PASS), functional matrix `17/18` PASS (`1` YouTube progressive format 18 `BLOCKED` eksternal tanpa JS runtime; DASH V+A muxing & TikTok progressive `PASSED`), serta Hybrid Installer `40,37 MiB` lulus verifikasi Drive D (fresh, upgrade preservasi `jettkit.db`, Unicode+spasi, stripped-PATH launch, uninstall `0` leftover). |
| 3 | **`DISTRIBUTION COMPLIANCE`** | **`COMPLIANT_COMPLETE` (Pre-RC.3+) · `BLOCKED` (Historical RC.1/RC.2 hingga Opsi A dieksekusi)** | Kedua sidecar berat kini dibangun mandiri: Custom Minimal FFmpeg `7.1.3` (`COMPLIANT_COMPLETE`, Run `52218307406`) + Custom Minimal `yt-dlp.exe` `2026.12.12` (Run `52242861600`). `scripts/check-release-compliance.ps1 -Target public-release` lulus **`COMPLIANT_COMPLETE` (`26/26 PASS`, `0` failures)** terhadap artefak CI nyata, dan seluruh **9/9 negative test wajib** terbukti fail-closed. Rilis historis `v1.0.0-rc.1`/`v1.0.0-rc.2` masih tersedia publik sampai pemilik mengeksekusi **Opsi A** saat `v1.0.0-rc.3` terbit (`docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md`). |
| 4 | **`SIGNPATH APPLICATION READINESS`** | **`READY TO SUBMIT (PENDING OWNER SUBMISSION & EXTERNAL APPROVAL)`** | Seluruh prasyarat teknis FOSS, MIT `LICENSE`, `CODE_SIGNING_POLICY.md`, CI SHA-pinned & PR-isolated, Defender clean, serta kepatuhan FFmpeg & `yt-dlp` telah terpenuhi; draf 18-field siap kirim di `docs/SIGNPATH_APPLICATION.md`. Formulir belum dikirim (menunggu pengiriman oleh pemilik & tinjauan eksternal SignPath Foundation). |
| 5 | **`RC.3 RELEASE READINESS`** | **`READY (Menunggu Persetujuan Pemilik untuk Bump & Publish)`** | Pipeline CI `ci-windows.yml`, arsip sumber FFmpeg (`d2ab7d1a...`) & `yt-dlp` (`5b0a48f1...`), installer `~40,37 MiB` (`-51,35%` vs RC.2), notice lengkap (`9` file `licenses/`), serta runbook Opsi A (`docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md`) seluruhnya siap. Tidak ada tag/release baru dibuat tanpa persetujuan pemilik. |
| 6 | **`PUBLIC STABLE RELEASE READINESS`** | **`PENDING / BLOCKED (4 Prasyarat Eksternal/VM)`** | Rilis stabil `v1.0.0` **belum siap** karena 4 prasyarat wajib masih terbuka: (1) **Clean Windows 10 & 11 x64 end-user VM test** (WebView2 hadir & absen + air-gapped UI; *GitHub Actions `windows-latest` & host dev BUKAN pengganti clean end-user VM*), (2) **Soak test 30–60 menit**, (3) **Authenticode Code Signing** (persetujuan SignPath Foundation), dan (4) **Review visual pemilik** + eksekusi **Opsi A** remediasi RC.1/RC.2. |

---

## 2. Ringkasan Artefak Custom Minimal `yt-dlp` & Benchmark (`docs/YTDLP_BENCHMARK.md`)

| Metrik | Before (Upstream `2026.08.19` + Minimal FFmpeg) | After (Custom Minimal `2026.12.12` + Minimal FFmpeg) | Delta / Catatan |
| --- | ---: | ---: | --- |
| **`yt-dlp.exe` Size** | `17,01 MiB` (`17.840.399` B) | **`18,54 MiB`** (`19.437.990` B) | `+1,53 MiB` vs `2026.08.19`; **`-4,04 MiB` (`-17,90%`)** vs upstream `2026.12.12` (`22,58 MiB`); migrasi CPython `3.13.17` + OpenSSL `3.5.9` (`--noupx`), `0` `mutagen`/`curl_cffi` |
| **Installer Size (lokal)** | `38,82 MiB` *(Published RC.2 BtbN: `82,98 MiB`)* | **`40,37 MiB`** (`42.334.286` B) | **`-51,35%`** vs Published RC.2 (`margin 29,63 MiB` di bawah target `< 70 MiB`) |
| **Installed Footprint** | `84,77 MiB` *(Published RC.2 BtbN: `234,07 MiB`)* | **`86,42 MiB`** (`30` file) | **`-63,08%`** vs Published RC.2 |
| **URL Analysis Latency** | `5.132,26 ms` | **`4.408,86 ms`** | **`-14,09%` lebih cepat** (`24` format) |
| **Peak Private RAM (Analysis)** | `51,38 MiB` | **`52,16 MiB`** | `+0,78 MiB` (nyaris identik) |
| **Warm Startup (5× median)** | `1.321,33 ms` *(host lokal)* | **`1.215,78 ms`** *(CI `windows-latest`)* / `3.028,59 ms` *(host lokal)* | `-7,99%` di runner bersih `windows-latest` |
| **Cancellation Latency** | — | **`259,05 ms`** | `0` orphan process, `0` temp leftover |

---

## 3. Ringkasan Matriks Fungsional (`D:\temp\phase-7-7-4-functional.json`)

Diukur pada **28 Desember 2026** di bawah stripped `PATH = C:\Windows\System32;C:\Windows` bersama Custom Minimal FFmpeg `7.1.3`:
- **Total Skenario:** `18` (`17 PASSED`, `1 BLOCKED` eksternal, `0 FAILED`)
- **YouTube:** Metadata & thumbnail (`PASSED`, `4.408,86 ms`, `24` format), Audio MP3 (`PASSED`, `5.210,38 ms`, `331 KiB`), Audio M4A (`PASSED`, `5.321,46 ms`, `522 KiB`), Audio Opus (`PASSED`, `5.276,99 ms`, `247 KiB`), Multi-tier 360p–4K (`PASSED`, `12` resolusi hingga `2160p`), Separate V+A DASH + FFmpeg MP4 muxing (`PASSED`, `5.942,42 ms`, `av1+opus`, A/V sync `0,088s`), Shorts (`PASSED`).
  - *Catatan Jujur (`YT-PROG` — `BLOCKED`):* YouTube progressive format `18` tidak tersedia tanpa external JS runtime/SABR pada video uji; progressive MP4 tetap terbukti `PASSED` pada TikTok `1080×1920` & local HTTP fixtures, sementara YouTube DASH V+A + FFmpeg muxing `PASSED`.
- **TikTok & Instagram:** TikTok public `1080×1920` `hevc+aac` sync `0,011s` (`PASSED`), Instagram anonymous no-cookie terklasifikasi akurat sebagai `access_restricted` (`PASSED`).
- **Reliability & Security:** Unicode+spasi path (`uji spasi Café 日本語\clip spasi Café.mp4`, `PASSED`), HTTP 429 rate-limit detection (`PASSED`), live cancel `259,05 ms` (`0` orphan, `0` temp, `PASSED`), Rust integration suites `downloader_m51` (`7/7`), `downloader_m52` (`7/7`), `downloader_queue` (`2/2`), `phase5_6_recovery` (`5/5` Range 206 resume & 416 fallback), dan `phase7_7_4_security_hardening` (`7/7`).

---

## 4. Verifikasi Release Compliance Gate & 9 Negative Tests Wajib (Section 9)

Skrip `scripts/verify-ytdlp-compliance.ps1` dan `scripts/check-release-compliance.ps1` diperbarui mendukung profil default `custom-minimal` (`yt-dlp 2026.12.12`, Run `52242861600`, OpenSSL `3.5.9` Apache-2.0, `0` `mutagen`, `BYTE_FOR_BYTE_REPRODUCIBLE`, Source Archive `5b0a48f1...`, CycloneDX SBOM, build provenance, license inventory, inspection report, binary-to-source mapping, dan live executable check) sambil mempertahankan aturan fail-closed rollback `upstream` & `btbn`:

| # | Negative Test Wajib | `test-ytdlp-compliance-gate.ps1` | `test-release-compliance-gate.ps1` |
| --- | --- | --- | --- |
| 1 | **Missing source archive** | **PASS** (exit=1) | **PASS** (FAILS CLOSED) |
| 2 | **Invalid checksum** | **PASS** (exit=1) | **PASS** (FAILS CLOSED) |
| 3 | **Missing dependency license** | **PASS** (exit=1) | **PASS** (FAILS CLOSED) |
| 4 | **Unknown bundled dependency** | **PASS** (exit=1) | **PASS** (FAILS CLOSED) |
| 5 | **Incorrect binary version** | **PASS** (exit=1) | **PASS** (FAILS CLOSED) |
| 6 | **Source-to-binary mismatch** | **PASS** (exit=1) | **PASS** (FAILS CLOSED) |
| 7 | **Missing notices** (archive / repo / NSIS) | **PASS** (exit=1) | **PASS** (`7a` & `7b` FAILS) |
| 8 | **Invalid build provenance** | **PASS** (exit=1) | **PASS** (FAILS CLOSED) |
| 9 | **Unverified executable** | **PASS** (exit=1) | **PASS** (FAILS CLOSED) |

- **Eksekusi Gate Nyata:**
  - `-Target internal-rc -SidecarDir src-tauri\resources\sidecars`: **`INTERNAL_RC_PASS_WITH_WARNINGS`** (`25 PASS, 1 WARN, 0 FAIL`, exit `0`).
  - `-Target public-release` (default `dist-compliance/` tanpa arsip minimal ter-stage): **`FAILED_BLOCKED`** (`exit 1`, fail-closed jujur).
  - `-Target public-release` (terhadap artefak CI nyata Run `52218307406` + Run `52242861600` + live sidecars): **`COMPLIANT_COMPLETE`** (`26 PASS, 0 WARN, 0 FAIL`, exit `0`).

---

## 5. Verifikasi Rebuild Hybrid Installer & Clean Environment Drive D (Section 10)

- **Artefak Lokal Verifikasi:** `JettKit-Setup-1.0.0-rc.2-x64.exe` (`40,37 MiB`, Installer SHA-256 `8cda48489f742de64db693a7537180de549725673a9afaf5daa8de9358434d9b`, Embedded Engine SHA-256 `4aa75bf03b4628d4291d3a13927ebd9c0105d3d619e67aa0f4a3a670210723aa`, dipindahkan ke `D:\temp\` — `0` binary/installer di Git).
- **Skenario Drive D (`D:\temp\jettkit-774-verify`):**
  1. **Fresh Silent Install:** `exit=0` (`8,80s`), `86,42 MiB` (`30` file), `5/5` root files (`jettkit.exe`, `Uninstall.exe`, `LICENSE`, `NOTICE`, `THIRD_PARTY_LICENSES.md`), `9/9` file `licenses/`, `15/15` sidecar SHA-256 **PASS**.
  2. **Upgrade dari Versi Sebelumnya (`38,82 MiB` upstream `66674953...` → `40,37 MiB` custom-minimal `bf35c22a...`):** `exit=0`, `15/15` sidecar SHA-256 **PASS**, `%APPDATA%\com.jettt.jettkit\jettkit.db` **100% utuh** (SHA-256 identik `7be447d17a8a6559a855f88b292e8fc65df814df9f63af8917a7528208a70e78`).
  3. **Unicode + Spasi Path (`JettKit Uji Spasi Café 日本語`) + Stripped `PATH` (`C:\Windows\System32;C:\Windows`):** `ffmpeg 7.1.3`, `ffprobe 7.1.3`, `yt-dlp 2026.12.12`, `pdfium.dll` eksis, dan launch `jettkit.exe` hidup stabil (`aliveAfter4s=True`).
  4. **Clean Uninstall (3/3 instalasi):** `exit=0`, **`0` leftover**, `jettkit.db` tetap utuh.
- **Catatan Jujur Lingkungan:** Pengujian di host dev dengan stripped `PATH` maupun di runner GitHub Actions `windows-latest` **BUKAN pengganti** uji clean Windows 10/11 end-user VM (tanpa dev tools, WebView2 tersedia/absen, dan air-gapped).

---

## 6. Prosedur Remediasi Historis RC.1/RC.2 (Section 11) & Full Regression (Section 12)

- **Remediasi RC.1/RC.2 (Opsi A):** Pilihan resmi pemilik (**Opsi A** — takedown aset binary lama `v1.0.0-rc.1` [Asset `944723304`, `4` unduhan] & `v1.0.0-rc.2` [Asset `946129778`, `4` unduhan] saat `v1.0.0-rc.3` terbit) beserta runbook langkah demi langkah dan kewajiban historis tercatat lengkap di [`docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md`](RC2_CORRESPONDING_SOURCE_OBLIGATION.md) tanpa menghapus aset/tag saat ini.
- **Full Regression Suite:**
  - `cargo check --manifest-path src-tauri/Cargo.toml`: **PASS**
  - `cargo clippy --all-targets` (`src-tauri` & `installer/hybrid/launcher`): **PASS (`0` error)**
  - `cargo test` (`src-tauri` seluruh suite termasuk `7/7` `phase7_7_4_security_hardening` + `installer/hybrid/launcher` `6/6`): **PASS (`0` failed)**
  - `npm audit` (root): **PASS (`0` vulnerabilities)**
  - `npm run build` (root): **PASS**
  - `npm run check:version`: **PASS** (`1.0.0-rc.2` / `1.0.0.2`)
  - `npm run check:release-metadata`: **PASS (100% konsisten dengan published RC.2)**
  - `npm run check:security`: **PASS (`0` failures, `15/15` sidecar SHA-256 PASS)**
  - `npm run check:compliance`: **PASS (`INTERNAL_RC_PASS_WITH_WARNINGS`)**
  - `test-corresponding-source-gate.ps1`: **10/10 PASS**
  - `test-ytdlp-compliance-gate.ps1`: **15/15 PASS**
  - `test-release-compliance-gate.ps1`: **15/15 PASS**
