# Changelog

Seluruh perubahan penting pada **JettKit** dicatat pada dokumen ini mengikuti format [Keep a Changelog](https://keepachangelog.com/id/1.0.0/).

---

## [1.0.0-rc.4] - 2026-12-28 (Published GitHub Pre-release · Media Previews & Interactive Editing, CI-Only Canonical)

> [!NOTE]
> Ini adalah **Published GitHub Pre-release (`v1.0.0-rc.4`)** yang dibangun secara kanonik 100% di GitHub Actions CI (`windows-latest`, Run [`#52297846695`](https://github.com/jettt017/jettKit/actions/runs/52297846695), commit `ba3adf9`). Masih **unsigned** dan belum menjadi rilis stabil `v1.0.0`. Rilis sebelumnya [`v1.0.0-rc.3`](https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.3) dipertahankan utuh sebagai rollback release.

### Artefak Kanonik CI & Metrik Terverifikasi
- **Installer Kanonik:** `JettKit-Setup-1.0.0-rc.4-x64.exe` (`40,55 MiB` / `42.516.649` bytes)
- **Installer SHA-256:** `2d8bda439578eeef5faaf7f53374d3cd9a5bb3f225de1d238ab66537d6ca7fb4`
- **Installed Footprint:** `87,16 MiB` (`91.395.101` bytes; `15/15` sidecar SHA-256 cocok, `9/9` file `licenses\`)
- **Arsip Kepatuhan Terlampir di GitHub Pre-release `v1.0.0-rc.4`:**
  - `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz` (`50.298.994` B, SHA-256 `d2ab7d1a03807a21700f479e9db8b14efbc8992a7280bd83c12627c6b34afe92`)
  - `JettKit-ytdlp-Minimal-Source-Archive.tar.gz` (`47.252.901` B, SHA-256 `5b0a48f1364e29ddedbdb35c2cd9fce10df8646eb8a2021f6f6fd3ba2f7cdb89`)
  - `JettKit-ytdlp-Minimal-1.0.0-rc.4-sbom.cdx.json` (`11.828` B, SHA-256 `94e96935b55400f397209339fd7dde4348fcf880c0572f6d61595c991b2461fb`)
  - `JettKit-Third-Party-Licenses-1.0.0-rc.4.zip` (`53.897` B, SHA-256 `8796c3c794c8c32c923f94f8e71b233e6652d24e44db067bd53a48275804d6b2`)
  - `SHA256SUMS.txt`

### Ditambahkan & Disinkronkan (Phase 7.10, 7.11 & 7.12)
- **Rilis Publik Pre-release `v1.0.0-rc.4`:** Merilis seluruh peningkatan Phase 7.10 (Shared Media Thumbnail Service, Video Filmstrip & interactive trim handles, Audio Waveform canvas, Downloader real thumbnail + live Analyzing UX + title-based filenames, History/Queue real previews + missing-file guard, `Cancelled` status fix, 100% English UX, passive `yt-dlp.exe` discovery) yang telah dikonfirmasi secara manual oleh pemilik (`OWNER CONFIRMED`).
- **GitHub Issue Forms:** Menambahkan `.github/ISSUE_TEMPLATE/bug_report.yml`, `feature_request.yml`, dan `config.yml` lengkap dengan peringatan privasi untuk public testing.
- **Sinkronisasi Website Production (`https://jettkit.vercel.app/`):** Memperbarui `website/src/data/release.ts` ke `v1.0.0-rc.4` (`40.55 MiB`, SHA-256 `2d8bda43...`), menambahkan tautan *Report a bug* (`issues/new/choose`) di footer dan metadata hero, sambil mempertahankan 100% desain Phase 7.11.
- **Panduan Public Testing & Audit Akhir:** Menambahkan [`docs/PUBLIC_TESTING_GUIDE.md`](docs/PUBLIC_TESTING_GUIDE.md) dan [`docs/PHASE_7_12_FINAL_AUDIT.md`](docs/PHASE_7_12_FINAL_AUDIT.md).

---

## [1.0.0-rc.3] - 2026-12-28 (Published GitHub Pre-release · CI-Only Canonical, Custom Minimal FFmpeg & yt-dlp, Option A Remediation)

> [!NOTE]
> Ini adalah **Published GitHub Pre-release (`v1.0.0-rc.3`)** yang dibangun secara kanonik 100% di GitHub Actions CI (`windows-latest`, Run [`#52254617350`](https://github.com/jettt017/jettKit/actions/runs/52254617350), commit `f86f257`). Masih **unsigned** dan belum menjadi rilis stabil `v1.0.0`.

### Artefak Kanonik CI & Metrik Terverifikasi
- **Installer Kanonik:** `JettKit-Setup-1.0.0-rc.3-x64.exe` (`40,37 MiB` / `42.335.821` bytes — turun `-51,3%` dari `82,98 MiB` pada RC.2)
- **Installer SHA-256:** `0db47e8655932b02c6c243da47b0a2abe835728bbd7ab12436e3087d91cd3e77`
- **Installed Footprint:** `86,43 MiB` (`90.630.348` bytes — turun `-63,1%` dari `234,17 MiB` pada RC.2)
- **Arsip Kepatuhan Terlampir di GitHub Pre-release `v1.0.0-rc.3`:**
  - `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz` (`50.298.994` B, SHA-256 `d2ab7d1a03807a21700f479e9db8b14efbc8992a7280bd83c12627c6b34afe92`)
  - `JettKit-ytdlp-Minimal-Source-Archive.tar.gz` (`47.252.901` B, SHA-256 `5b0a48f1364e29ddedbdb35c2cd9fce10df8646eb8a2021f6f6fd3ba2f7cdb89`)
  - `JettKit-ytdlp-Minimal-1.0.0-rc.3-sbom.cdx.json` (`11.828` B, SHA-256 `94e96935b55400f397209339fd7dde4348fcf880c0572f6d61595c991b2461fb`)
  - `JettKit-Third-Party-Licenses-1.0.0-rc.3.zip` (`53.542` B, SHA-256 `b16621f676e0bb4440614ab4dd052a97c9cc51cea0011f17d98fa7d66459df5a`)
  - `SHA256SUMS.txt`

### Ditambahkan & Diperbaiki
- **Custom Minimal FFmpeg `7.1.3` & Custom Minimal `yt-dlp.exe` `2026.12.12` (Default):** Seluruh rilis RC.3 membundel sidecar minimal terpin (`15/15` SHA-256 PASS), `0` `mutagen`, OpenSSL `3.5.9` Apache-2.0, `BYTE_FOR_BYTE_REPRODUCIBLE`, dan lulus fail-closed compliance gate (`COMPLIANT_COMPLETE` `26/26 PASS`).
- **Pembersihan Stale Legacy DLL saat NSIS Upgrade (`f86f257`):** Upgrade RC.2 → RC.3 dan RC.1 → RC.3 terverifikasi `PASS` menghapus seluruh legacy BtbN DLL (`0` leftover) sambil mempertahankan `jettkit.db` dan preferensi pengguna.
- **Sinkronisasi Website & Remediasi Historis Opsi A:** `website/src/data/release.ts` dialihkan ke artefak kanonik `v1.0.0-rc.3`; aset `.exe` lama pada `v1.0.0-rc.1` dan `v1.0.0-rc.2` dihapus sesuai Opsi A sambil mempertahankan tag, source code, `.sha256`, dan release notes dengan banner *Superseded*.
- **Laporan Audit Akhir Phase 7.8:** Lihat [`docs/PHASE_7_8_FINAL_AUDIT.md`](docs/PHASE_7_8_FINAL_AUDIT.md).

### Phase 7.10 — Media Previews, Interactive Timelines, English UX & Antivirus Lifecycle Hardening (Unpublished Dev Improvements on `1.0.0-rc.3`)
- **Shared Media Thumbnail Service (M7.10.1):** Layanan thumbnail lokal & remote terpadu (`src-tauri/src/services/thumbnail_service.rs`) dengan dua lapis cache LRU (memori `128` entri + disk `64 MiB` / `500` entri), tulis atomik, izin `assetProtocol` per-file, SSRF protection ketat, serta kontrol cache pratinjau di Settings (`docs/MEDIA_THUMBNAIL_SERVICE.md`).
- **Downloader Native Thumbnails, Live Analyzing UX & Title-Based Filenames (M7.10.2):** Pengambilan thumbnail remote aman via backend Rust, status loading *Analyzing...* beranimasi dengan timer & tombol *Cancel*, serta penamaan file default berbasis judul media yang aman untuk Windows (`sanitize_custom_filename` + collision-safe `(1)`).
- **Video Filmstrip Timeline & Audio Waveform Canvas Editor (M7.10.3 & M7.10.4):** Filmstrip video FFmpeg nyata (O(1) `-ss` fast seek) dengan handle trim interaktif & `Preview range`, serta waveform audio `<canvas>` streaming PCM O(buckets) RAM dengan seleksi drag sub-detik, hover tooltip, zoom, dan loop (`docs/MEDIA_TIMELINE_ARCHITECTURE.md`).
- **History/Queue Real Previews, Missing-File Guards & `Cancelled` Status (M7.10.5):** Pratinjau media nyata pada History dan Queue, guard `file_exists` agar file hilang tidak menampilkan cache basi atau terhapus, serta pemisahan tegas status `Cancelled` dari `Failed`.
- **Instagram No-Cookie Audit & 100% English UX (M7.10.6 & M7.10.7):** Audit empiris `yt-dlp` tanpa cookie (`docs/INSTAGRAM_MEDIA_SUPPORT.md`) dengan klasifikasi error akurat (`unsupported_media_type`, `login_required`, `private_content`, `rate_limited`, `metadata_unavailable`) dan standardisasi 100% pesan/tooltip berbahasa Inggris.
- **Passive `yt-dlp.exe` Discovery & AV Compatibility Audit (Stage 3):** Menurunkan spawn `yt-dlp.exe` saat membuka Settings/Downloader dari `1–2` ke `0` lewat deteksi filesystem pasif & cache TTL (`docs/ANTIVIRUS_COMPATIBILITY_AUDIT.md`).
- **Stress Test Benchmark & Final Audit (M7.10.8–M7.10.10):** Lihat [`docs/PHASE_7_10_BENCHMARK.md`](docs/PHASE_7_10_BENCHMARK.md) dan [`docs/PHASE_7_10_FINAL_AUDIT.md`](docs/PHASE_7_10_FINAL_AUDIT.md).

---

## [1.0.0-rc.2] - 2026-12-26 (Superseded · Binary Removed via Option A)

> [!NOTE]
> Ini adalah **Internal Release Candidate (`v1.0.0-rc.2`)** untuk pengujian internal. Belum dipublikasikan sebagai public GitHub Release dan belum memiliki tag final `v1.0.0`.

### Artefak Internal RC & Metrik Terverifikasi
- **Installer RC:** `installer/hybrid/dist/JettKit-Setup-1.0.0-rc.2-x64.exe` (`82,98 MiB` / `87.015.031` bytes, LZMA 34,7%, unsigned internal)
- **Installer SHA-256:** `4f6142f9d0e6b6e1a18244eec670e9b6aa479249b744effb57f39ea820a5afb4`
- **Embedded NSIS Engine SHA-256:** `32828055e548a33c6c9fdef9f571b59a3ec5750fd00d3089343d07f8826ae0dd`
- **Pengujian Terisolasi Tanpa Global PATH (`PATH=C:\Windows\System32;C:\Windows`):** Silent install ke Drive D, verifikasi `ffmpeg.exe`, `ffprobe.exe`, 8 shared DLL, `yt-dlp.exe`, `pdfium.dll`, `licenses\LICENSE.GPLv3`, uji nyata download video YouTube MP4, audio extraction MP3, compress video H.264+AAC, audio conversion MP3→M4A, validasi `ffprobe`, serta uninstall bersih seluruhnya lulus.

### Diperbaiki
- **Bundled-First FFmpeg/FFprobe Resolver (`52bf4e5`):** Memprioritaskan binary sidecar terbundel di `<app_dir>\bin\` sebelum global `PATH` sehingga mesin pengguna tanpa FFmpeg/Python/yt-dlp global tetap bekerja penuh.
- **MP4 Job Naming & Downloader Error Taxonomy (`52bf4e5`):** Penamaan job MP4 lebih akurat serta pemisahan kategori error Downloader lebih tegas.

### Tata Kelola Open Source, Keamanan CI & Kesiapan SignPath (Phase 7.7 & 7.7.1 — 2026-12-27)
- **Pembatalan Monetisasi (`D011`):** Membatalkan permanen seluruh rencana freemium, premium features, subscription, dan payment gateway; menegaskan komitmen Free & Open Source murni (local-first, tanpa iklan, tanpa batas penggunaan buatan, tanpa akun wajib, tanpa watermark).
- **Audit Lisensi, Penerapan MIT License Resmi & Dokumen Tata Kelola (`D012`):** Menyelesaikan audit empiris lisensi seluruh Rust crates (`src-tauri` & `launcher`), paket npm (root & `website/`), dan sidecar (`FFmpeg` GPLv3, `PDFium`, `yt-dlp`); menerapkan resmi root `LICENSE` (**MIT License**, `Copyright (c) 2026 Gani Abi Saputra Van Sigu`) bersama field `license: "MIT"` di `package.json`, `website/package.json`, `src-tauri/Cargo.toml`, dan `installer/hybrid/launcher/Cargo.toml`, serta menyusun `NOTICE`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `CODE_SIGNING_POLICY.md`, dan `docs/OPEN_SOURCE_GOVERNANCE.md`.
- **GPLv3 Corresponding Source Gate & Audit Dependensi (`1740db8`):** Menambahkan `docs/DEPENDENCY_LICENSE_AUDIT.md` (memisahkan Verifikasi Teknis vs Interpretasi Hukum) serta skrip `scripts/prepare-corresponding-source.ps1` dan `scripts/verify-corresponding-source.ps1`; secara jujur menandai kepatuhan distribusi publik GPLv3 FFmpeg RC.2 sebagai `BLOCKED` sampai seluruh pustaka statis FFmpeg terarsip mandiri atau dialihkan ke build minimal reproducible di CI.
- **Pengerasan CI/CD Windows & Audit Keamanan Repo (`1a20448`):** Memperketat `.github/workflows/ci-windows.yml` (least-privilege `permissions: { contents: read }` pada 4/4 job, `persist-credentials: false`, full 40-char commit SHA pinning pada 7/7 actions, isolasi PR dari secrets, fail-closed checksum & Defender scan), mencatat verifikasi read-only keamanan repo (`Protect Main Branch` Ruleset `#30635293`, Secret Scanning & Push Protection aktif) di `docs/SECURITY_AUDIT.md`, dan menyelaraskan konsistensi metadata Published RC.2 vs CI RC.2 di `website/` dan dokumen rilis.
- **Kesiapan & Draf Aplikasi SignPath Foundation (`D013`):** Memperbarui `docs/SIGNPATH_READINESS.md` (checklist jujur 15 item + panduan teknis integrasi SignPath pasca-persetujuan), menyelaraskan `CODE_SIGNING_POLICY.md`, dan menyusun draf aplikasi bahasa Inggris 18-field siap kirim di `docs/SIGNPATH_APPLICATION.md` berbasis metrik aktual GitHub API.

### Custom Minimal FFmpeg, Custom Minimal `yt-dlp` & Automated Compliance Gate (Phase 7.7.3 – 7.7.4 — 2026-12-28)
- **Custom Minimal FFmpeg `7.1.3` (`D014`):** Membangun FFmpeg minimal *reproducible* di GitHub Actions Run `52218307406` (`43,04 MiB`, `13/13` source tarball & lisensi `COMPLIANT_COMPLETE`, Corresponding Source `d2ab7d1a...`), menurunkan ukuran installer dari `82,98 MiB` menjadi `~39–40 MiB` (`-51%`), dan menyimpan rollback eksplisit `-FfmpegProfile btbn`.
- **Custom Minimal `yt-dlp.exe` `2026.12.12` (`D016`):** Membangun `yt-dlp.exe` mandiri *byte-for-byte reproducible* di GitHub Actions Run `52242861600` (`CPython 3.13.17`, **OpenSSL `3.5.9` Apache-2.0**, `0` `mutagen` GPL-2.0+, `0` `curl_cffi`/`libcurl-impersonate`, `0` `websockets`, `--noupx`, `pip-audit 0` vuln, Defender CLEAN, Source Archive `5b0a48f1...`, CycloneDX SBOM & build provenance) sebagai profil default `custom-minimal` pada `scripts/sidecar-manifest.json` (`schemaVersion: 3`, 15/15 sidecar SHA-256), dengan rollback `-YtDlpProfile upstream`.
- **Automated Fail-Closed Release Compliance Gate & 9 Negative Tests (`D015`, `D016`):** Meng-upgrade `scripts/check-release-compliance.ps1` & `scripts/verify-ytdlp-compliance.ps1` mendukung profil default `custom-minimal` beserta 9 negative test wajib (`test-ytdlp-compliance-gate.ps1` `15/15`, `test-release-compliance-gate.ps1` `15/15`); `-Target public-release` lulus `COMPLIANT_COMPLETE` (`26/26 PASS`) terhadap artefak CI nyata Run `52218307406` + `52242861600`.
- **Prosedur Remediasi Historis RC.1/RC.2 (Opsi A):** Mendokumentasikan pilihan resmi pemilik (Opsi A — takedown aset binary lama RC.1/RC.2 saat `v1.0.0-rc.3` terbit) pada `docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md` tanpa mengubah metadata publik RC.2 (`npm run check:release-metadata` 100% PASS).
- **Laporan Audit Akhir Phase 7.7.4:** Menyusun [`docs/PHASE_7_7_4_FINAL_AUDIT.md`](docs/PHASE_7_7_4_FINAL_AUDIT.md) dan [`docs/YTDLP_BENCHMARK.md`](docs/YTDLP_BENCHMARK.md) dengan pemisahan eksplisit 6 status kesiapan.

---

## [1.0.0-rc.1] - 2026-12-26 (Internal Release Candidate · Feature Freeze)

> [!NOTE]
> Ini adalah **Internal Release Candidate (`v1.0.0-rc.1`)** untuk pengujian internal. Belum dipublikasikan sebagai public GitHub Release dan belum memiliki tag final `v1.0.0`.

### Artefak Internal RC & Metrik Terverifikasi
- **Installer RC:** `installer/hybrid/dist/JettKit-Setup-1.0.0-rc.1-x64.exe` (`83,00 MiB` / `87.027.469` bytes, LZMA 34,7%, unsigned internal)
- **Installer SHA-256:** `527419080d51d39f7e82caee7d48cfc5b09e4095fdfeb4646879c78072d9802e`
- **Embedded NSIS Engine SHA-256:** `e672a0e8c2987bf18e601e3933c4a7b1c38f5db831557483c1242463fcbe52f6`
- **Installed Size:** `234,11 MiB` (`16` file termasuk `jettkit.exe`, `Uninstall.exe`, `THIRD_PARTY_LICENSES.md`, `licenses\LICENSE.GPLv3`, dan sidecar `bin\`)
- **Performa Terukur (5× Profiling):**
  - Startup: Cold `537 ms` (instalasi baru Drive D), Warm median `97,0 ms` (`84–109 ms`)
  - Idle RAM (`PrivateMemorySize64`, 7 proses + WebView2, 5× profiling 60s terkontrol): Fresh median `150,05 MiB`, Idle 60s median `149,29 MiB` (`≤ 155 MiB`, delta `-0,76` s.d. `-1,74 MiB`, `rust-main` `4,87 MiB`; stabil selama 60s, *soak test 30–60 menit tetap wajib sebelum rilis publik*)
  - Idle CPU: `0,13%` (12 logical cores)
- **Pengujian Otomatis:** `npm run check:version` lulus, `cargo test` `85/85` lulus (`1` benchmark opt-in `#[ignore]`), launcher `5/5` lulus, `cargo clippy --all-targets` `0` error, `npm run build` lulus (`3,64s`).

### Ditambahkan
- **Single Source of Truth Versioning (`version.json` + `scripts/check-version.ps1`):** Sinkronisasi versi `1.0.0-rc.1` (`windowsNumeric` `1.0.0.1`) di `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `installer/hybrid/launcher/Cargo.toml`, `launcher/build.rs` (PE `FileVersionInfo` + ikon), NSIS `VIProductVersion`/`DisplayVersion`, UI installer, dan About di `SettingsView.tsx` (tanpa hardcode).
- **Bundling Lisensi GPL v3 (`licenses/LICENSE.GPLv3`):** Teks lengkap GNU GPL v3.0 (`35.147` bytes) disertakan di repositori dan otomatis dibundel ke `<install_dir>\licenses\LICENSE.GPLv3` oleh installer.
- **Dokumentasi Rilis Lengkap (9 Dokumen):** `README.md`, `CHANGELOG.md`, `THIRD_PARTY_LICENSES.md`, `PRIVACY.md`, `KNOWN_ISSUES.md`, `docs/INSTALLATION.md`, `docs/TROUBLESHOOTING.md`, `docs/ROLLBACK.md`, dan `docs/RELEASE_CHECKLIST.md`.
- **Hybrid Installer Windows x64 (`D009` Pendekatan 3):** UI WebView2 offline standalone (0 URL remote, CSP `default-src 'none'`), verifikasi SHA-256 payload tertanam, UAC elevation, dukungan silent install (`/S /D=<path>`), fallback NSIS native bila WebView2 tidak tersedia, serta uninstaller bersih yang menjaga data pengguna di `%APPDATA%\com.jettt.jettkit`.
- **Image Studio Native:** Konversi & kompresi WebP, JPEG (alpha flattening), PNG (lossless + resize), real-time Rust preview cache, zoom, split comparison, dan batch processing.
- **Video Studio Native:** Kompresi target MB, konversi H.264/H.265/VP9, trim, merge multi-file (stream copy & re-encode otomatis), extract audio, akselerasi GPU (`NVENC`/`QSV`/`AMF`) + fallback CPU otomatis, playback native.
- **Audio Studio Native:** Konversi MP3/WAV/FLAC/M4A/OGG, kompresi bitrate, trim presisi, merge multi-file, sample rate/channels, normalisasi loudness, playback native.
- **PDF Studio Native:** Merge, Split (`Range` & `PerPage`), Reorder drag-and-drop, Rotate lossless (90°/180°/270°), Images → PDF, PDF → Images via lazy PDFium (`pdfium.dll`, bounded LRU cache), Kompresi 3 preset (*Low/Balanced/High*) tanpa rasterisasi teks, dan deteksi fitur sensitif.
- **Downloader Native:** Analisis URL on-demand (YouTube, TikTok, Instagram publik), pemilihan stream aktual, unduh MP4 (H.264+AAC) / MP3 / M4A / Opus, real-time speed/progress/ETA, resume HTTP `Range` (`206 Partial Content`), tanpa cookie browser/DRM bypass, serta handoff ke Video/Audio Studio.
- **Queue, History & Settings Persisten:** SQLite (`jettkit.db`) dengan recovery status `interrupted` saat startup, concurrency `1–2`, tema Light/Dark, *Reduced Motion*, *Transparency Mode*, *Hardware Acceleration*, *Close Guard*, dan navigasi keyboard penuh (`Ctrl+K`).

### Keamanan & Reliabilitas
- **Per-File `assetProtocol` Scope:** Menghapus seluruh `allow_directory(..., true)` rekursif dan membatasi otorisasi aset media hanya pada file input/output/history yang secara eksplisit dipilih (`allow_file`), plus direktori temp cache preview non-rekursif.
- **Dependency Isolation:** Terverifikasi seluruh sidecar bundled (`ffmpeg.exe`, `ffprobe.exe`, `yt-dlp.exe`, `pdfium.dll`) bekerja mandiri tanpa ketergantungan global `PATH`.
- **Clean Cancellation:** Terminasi process tree Win32 native (`CreateToolhelp32Snapshot` + `TerminateProcess`) menghasilkan `0` orphan process dan `0` file sementara `.jettkit-*` tersisa.
