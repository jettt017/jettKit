# Audit Kepatuhan Distribusi & Release Gate — Phase 7.7.3.1 (`v1.0.0-rc.2` · Pre-RC.3)

**Tanggal Audit:** 28 Desember 2026 (WIB)  
**Cakupan:** Phase 7.7.3.1 Stage 1 (`8522fc7`) & Stage 2 — Audit Binary `yt-dlp.exe`, Re-audit FFmpeg Minimal + MinGW Runtime, Pemasangan Notice/Lisensi NSIS, Automated Fail-Closed Release Compliance Gate, Full Regression, Installer Size & Notice Verification, dan Live CI Windows Runner.  
**Versi Repositori:** `1.0.0-rc.2` (`windowsNumeric: 1.0.0.2`, tetap tanpa version bump; aset publik GitHub Release `v1.0.0-rc.2` & `website/src/data/release.ts` tidak dimodifikasi).

> [!IMPORTANT]
> **Pemisahan Verifikasi Teknis vs Interpretasi Hukum:** Dokumen ini merangkum bukti teknis, audit binary/manifest, dan hasil verifikasi skrip otomatis. Dokumen ini **bukan nasihat hukum resmi** (*not formal legal advice*).

---

## 1. Pemisahan Tegas: Kesiapan Teknis vs Kepatuhan Distribusi yang Belum Dapat Dibuktikan

### A. Kesiapan Teknis (Technical Readiness) — `PASSED` (untuk Pre-release `v1.0.0-rc.3`)
1. **FFmpeg Custom Minimal `7.1.3` (`COMPLIANT_COMPLETE`):**
   - Dibangun reproducible di GitHub Actions Run [`52218307406`](https://github.com/jettt017/jettKit/actions/runs/52218307406) (`13` file FFmpeg + 3 MinGW runtime DLL, `43,04 MiB` uncompressed; `13/13` sumber & lisensi terarsip pada `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz`, SHA-256 `d2ab7d1a03807a21700f479e9db8b14efbc8992a7280bd83c12627c6b34afe92`).
   - Re-audit runtime MinGW mengonfirmasi `libgcc_s_seh-1.dll` & `libstdc++-6.dll` (`GPL-3.0-or-later WITH GCC-exception-3.1`) serta `libwinpthread-1.dll` (`MIT AND BSD-3-Clause-Clear`), dengan teks lisensi lengkap terbundel di `licenses/`.
2. **Notice & Teks Lisensi Installer Lengkap:**
   - Root repo & direktori instalasi (`$INSTDIR`) memasang `LICENSE` (MIT), `NOTICE`, `THIRD_PARTY_LICENSES.md`, serta seluruh 9 file pada `$INSTDIR\licenses\` (`LICENSE.GPLv3`, `LICENSE.GPLv2.txt`, `LICENSE.APACHE-2.0.txt`, `LICENSE.MPL-2.0.txt`, `LICENSE.GCC-EXCEPTION-3.1.txt`, `LICENSE.MINGW-W64-WINPTHREADS.txt`, `LICENSE.PYINSTALLER.txt`, `yt-dlp-THIRD_PARTY_LICENSES.txt` hasil ekstraksi langsung dari `yt-dlp.exe`, dan `BUNDLED_PROFILE_NOTICE.txt`).
   - Terverifikasi nyata melalui silent install ke `D:\temp\jettkit-notice-verify` dan uninstall bersih (`0` leftover).
3. **Ukuran Installer Optimal:**
   - Rebuild lokal Stage 2 (`JettKit-Setup-1.0.0-rc.2-x64.exe`, profil `custom-minimal` + seluruh notice/lisensi terbaru): **`38,82 MiB`** (`40.709.532` bytes, SHA-256 `02e11b0760e2fabb292eb33fb259b498438d5a750129ca514f8ff496d4560be1`) — jauh di bawah target `< 70 MiB`.
4. **Automated Fail-Closed Release Compliance Gate:**
   - `scripts/check-release-compliance.ps1` (`npm run check:compliance`) terintegrasi ke `.github/workflows/ci-windows.yml` bersama 3 suite unit test (`test-corresponding-source-gate.ps1` `10/10`, `test-ytdlp-compliance-gate.ps1` `8/8`, `test-release-compliance-gate.ps1` `9/9`).
   - Mode `-Target internal-rc` lulus dengan peringatan eksplisit atas `yt-dlp` `PARTIAL_UPSTREAM_BINARY_PROVENANCE`.
   - Mode `-Target public-release` **secara otomatis gagal (*fail-closed*, exit non-zero)** apabila ada celah arsip sumber, notice/lisensi, profil `btbn`, atau provenans binary yang belum 100% `PROVEN`.
5. **Full Regression & Keamanan Lokal:**
   - `cargo clippy --all-targets` (`src-tauri` & `launcher`): `0` error.
   - `cargo test` (`src-tauri` `90` + `6` ignored; `launcher` `6/6`): `0` failed.
   - `npm run build` & `npm audit` (root & `website/`): lulus, `0` vulnerabilities.
   - `npm run check:version`, `npm run check:release-metadata` (**100% lulus** terhadap published RC.2), `npm run check:security` (`0` failures, `15/15` sidecar SHA-256 PASS).

### B. Kepatuhan Distribusi yang Belum Dapat Dibuktikan (Unproven Distribution Compliance) — `BLOCKED` (untuk Public Stable `v1.0.0`)
1. **`yt-dlp.exe` (`2026.08.19`) — `PARTIAL_UPSTREAM_BINARY_PROVENANCE` (`BLOCKED` untuk `public-release`):**
   - Meskipun arsip sumber upstream (`dist-compliance/JettKit-ytdlp-Compliance-Sources-2026.08.19.tar.gz`) dan notice pihak ketiga (`yt-dlp-THIRD_PARTY_LICENSES.txt`) lengkap dan terverifikasi SHA-256 untuk `yt-dlp`, `mutagen 1.48.1` (`GPL-2.0-or-later`), `certifi 2026.07.22` (`MPL-2.0`), `PyInstaller 6.22.0` (`GPL-2.0-or-later WITH Bootloader-exception`), `CPython 3.10.11` (`PSF-2.0`), dan `OpenSSL 1.1.1t` (`OpenSSL AND SSLeay`), binary `yt-dlp.exe` yang dibundel tetap merupakan **prebuilt upstream PyInstaller executable** yang memuat native wheels/DLL (`curl_cffi`/`libcurl-impersonate`, `pycryptodomex`, `brotli`, `websockets`, `libffi-7.dll`, `sqlite3.dll`, `python310.dll`, `libcrypto-1_1.dll`, `libssl-1_1.dll`, PyInstaller bootloader stub).
   - **Konsekuensi jujur:** *100% exact binary-to-source provenance* **belum dapat dibuktikan** tanpa membangun `yt-dlp.exe` dari source di pipeline kita sendiri, dan terdapat friksi lisensi historis OpenSSL 1.1.1t vs `mutagen` GPL-2.0+. Gate `-Target public-release` sengaja memblokir rilis stabil publik sampai celah ini ditutup (mis. build `yt-dlp.exe` sendiri di GitHub Actions dengan Python 3.11+ / OpenSSL 3.x Apache-2.0 tanpa `mutagen`).
2. **Kewajiban Historis Published Pre-release `v1.0.0-rc.1` & `v1.0.0-rc.2` (`BLOCKED` untuk distribusi lanjutan BtbN):**
   - Aset `v1.0.0-rc.2` yang saat ini terpublikasi (`82,98 MiB`, `4f6142f9...`) masih menggunakan FFmpeg BtbN (~70 pustaka statis) dan belum menyertakan notice Stage 1 di installer. Belum dimodifikasi pada tahap ini menunggu keputusan pemilik (lihat §3).
3. **Verifikasi Eksternal & Rilis Publik yang Masih Tertunda:**
   - Persetujuan Code Signing Authenticode (SignPath Foundation) — **`PENDING`** (formulir belum dikirim oleh pemilik).
   - Uji Clean VM Windows 10/11 (WebView2 tersedia & absen, air-gapped) dan soak test 30–60 menit — **`BLOCKED`** (lingkungan VM tidak tersedia di mesin dev).
   - Aktivasi GitHub *Dependency Graph* & *Dependabot alerts* — **`PENDING`** (keputusan/pengaturan pemilik di GitHub Settings).

---

## 2. Matriks Status Audit Aktual (`PASSED` / `FAILED` / `BLOCKED` / `PENDING`)

| Area / Gate | Status Aktual | Bukti & Catatan Jujur |
| --- | --- | --- |
| FFmpeg Custom Minimal `7.1.3` Corresponding Source (`13/13` sumber + MinGW notices) | **`PASSED`** | Run `52218307406`, `COMPLIANT_COMPLETE`, SHA-256 `d2ab7d1a...`, `test-corresponding-source-gate.ps1` `10/10` PASS. |
| `yt-dlp.exe` Compliance Manifest, Notice Extraction & Source Archive Integrity | **`PASSED`** | `scripts/verify-ytdlp-compliance.ps1` PASS, `test-ytdlp-compliance-gate.ps1` `8/8` PASS, `yt-dlp-THIRD_PARTY_LICENSES.txt` (`248.243` B) terbundel di installer. |
| `yt-dlp.exe` Full Binary-to-Source Provenance (`-FailOnUnprovenBinary`) | **`BLOCKED`** | Status jujur `PARTIAL_UPSTREAM_BINARY_PROVENANCE` (11 komponen prebuilt upstream + friksi OpenSSL 1.1.1t vs GPL). |
| Release Compliance Gate (`-Target internal-rc`) | **`PASSED`** *(with warnings)* | `npm run check:compliance` (`25` PASS, `1` WARN eksplisit `PARTIAL_UPSTREAM_BINARY_PROVENANCE`, `0` FAIL). |
| Release Compliance Gate (`-Target public-release`) | **`FAILED` *(Expected Fail-Closed)*** | Terbukti gagal otomatis (`exit 1`, `FAILED_BLOCKED`) pada repo aktual & unit test `test-release-compliance-gate.ps1` (`9/9` PASS). |
| Installer Size & Silent Install/Uninstall Notice Verification | **`PASSED`** | Installer lokal **`38,82 MiB`** (`< 70 MiB`); silent install ke `D:\temp\jettkit-notice-verify` memasang `LICENSE`, `NOTICE`, `THIRD_PARTY_LICENSES.md`, & `9/9` file `licenses/`; uninstall bersih `0` leftover. |
| Full Regression (`cargo clippy`, `cargo test`, `npm run build`, `npm audit`) | **`PASSED`** | `clippy` `0` error, `cargo test` `96/96` (`90` app + `6` launcher), `npm build` root `4,52s` & website `1,15s`, `npm audit` `0` vuln. |
| Version & Published RC.2 Metadata Consistency (`check:version`, `check:release-metadata`) | **`PASSED`** | `100%` konsisten dengan `v1.0.0-rc.2` (`82,98 MiB`, `4f6142f9...`). |
| Local Security Gate (`check:security`) | **`PASSED` *(2 local env-blocked)*** | `0` failures, `15/15` sidecar SHA-256 PASS; `cargo-audit` & `WinDefend` lokal `BLOCKED` dan diverifikasi penuh di live CI `windows-latest`. |
| Live GitHub Actions CI (`ci-windows.yml`) | **`PENDING` → Diverifikasi pasca-push** | Akan dipantau hingga 100% hijau via `gh run watch` setelah push Stage 1 + Stage 2. |
| Historical RC.1/RC.2 BtbN Public GPLv3 Compliance | **`BLOCKED`** | Menunggu keputusan pemilik (Opsi A/B/C) saat publikasi `v1.0.0-rc.3`. |
| SignPath Foundation Approval & Authenticode Signing | **`PENDING`** | Formulir `docs/SIGNPATH_APPLICATION.md` siap kirim; belum dikirim oleh pemilik. |
| Clean VM Win 10/11 + WebView2-Absent + Air-Gapped + Soak Test 30–60m | **`BLOCKED`** | Memerlukan VM Windows bersih terpisah sebelum `v1.0.0` stabil. |

---

## 3. Opsi Remediasi `v1.0.0-rc.2` untuk Keputusan Pemilik

Detail lengkap tersedia di [`docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md`](RC2_CORRESPONDING_SOURCE_OBLIGATION.md). Ringkasan keputusan yang diperlukan pemilik saat merilis `v1.0.0-rc.3`:
- **Opsi A (Direkomendasikan) — Unpublish / Takedown Binary RC.1 & RC.2 saat RC.3 Terbit:** Publikasikan `v1.0.0-rc.3` (CI-only canonical, Custom Minimal FFmpeg `~39 MiB` + `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz` + arsip `yt-dlp` compliance), arahkan website ke RC.3, dan hapus aset `.exe` dari RC.1 & RC.2 agar distribusi lanjutan BtbN berhenti tuntas.
- **Opsi B (Tidak Direkomendasikan) — Supersede dengan Banner Peringatan:** Membiarkan `.exe` RC.2 tetap dapat diunduh membuat kewajiban GPLv3 Pasal 6 tetap berjalan pada setiap unduhan baru.
- **Opsi C — Retroactive Full Mirror ~70 Resep BtbN:** Beban rekayasa & ukuran arsip sangat besar dan tetap tidak menutup gap `yt-dlp.exe` pada binary lama.

---

## 4. Status Kesiapan Pre-RC.3 & Prasyarat `v1.0.0` Stabil

- **Pre-release `v1.0.0-rc.3` (Internal / Public Pre-release dengan Pengungkapan Jujur):** **SIAP TEKNIS** setelah live CI `ci-windows.yml` lulus 100% hijau dan pemilik memutuskan opsi remediasi RC.2 (Opsi A direkomendasikan).
- **Rilis Publik Stabil `v1.0.0`:** **MASIH `BLOCKED` / `PENDING`** oleh 3 hal yang telah dikunci oleh fail-closed gate:
  1. Penyelesaian `yt-dlp.exe` `PARTIAL_UPSTREAM_BINARY_PROVENANCE` (direkomendasikan membangun `yt-dlp.exe` reproducible di GitHub Actions dengan Python 3.11+ / OpenSSL 3.x Apache-2.0 tanpa `mutagen`).
  2. Persetujuan & aktivasi Code Signing Authenticode (SignPath Foundation).
  3. Uji Clean VM Windows 10/11 (WebView2 tersedia & absen, air-gapped) + soak test 30–60 menit.
