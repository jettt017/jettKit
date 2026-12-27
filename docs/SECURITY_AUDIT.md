# Security Audit & Supply-Chain Verification Report — JettKit (`v1.0.0-rc.2`)

**Tanggal Audit:** 27 Desember 2026 (WIB)  
**Cakupan:** Backend Rust (`src-tauri/`), Konfigurasi Tauri v2 (`tauri.conf.json`, `capabilities/default.json`), Frontend (`src/`), Hybrid Installer Launcher (`installer/hybrid/launcher/`), Skrip NSIS (`installer/hybrid/nsis/jettkit-installer.nsi`), Website (`website/`), Dependensi Eksternal (`npm` & `Cargo`), Provenance Sidecar, dan Pemindaian Microsoft Defender.  
**Versi:** `v1.0.0-rc.2` (tetap, tanpa perubahan versi)

---

## 1. Ringkasan Eksekutif & Matriks Status

| Area Audit | Status | Temuan & Bukti Aktual |
| --- | --- | --- |
| **Rust Backend & Filesystem Permissions** | **PASSED (Diperketat)** | Ditemukan & diperbaiki 3 temuan nyata: validasi `is_dir()` + path absolut `%SystemRoot%\explorer.exe` pada `open_in_explorer`, validasi `is_file()` sebelum `allow_asset_file` di `inspect_input`, serta penghapusan pencarian `current_dir()` pada `find_pdfium_library()` untuk mencegah DLL planting. |
| **Tauri v2 IPC, Capabilities & CSP** | **PASSED** | `capabilities/default.json` minimal (hanya window controls + `dialog:default`), `assetProtocol.scope` default `[]` dan dinamis per-file (`allow_file`), CSP ketat tanpa remote script/connect (`default-src 'self'; script-src 'self'`). |
| **Frontend (`src/` & `website/src/`)** | **PASSED** | `0` penggunaan `dangerouslySetInnerHTML`, `innerHTML`, `eval()`, atau `new Function()`. Seluruh link `target="_blank"` memiliki `rel="noopener noreferrer"`. |
| **Downloader & Temporary Files** | **PASSED** | `engines/downloader.rs` memaksa HTTPS only, menolak localhost/IP/non-443/userinfo, allowlist domain publik (YouTube/TikTok/Instagram), validasi redirect, `--ignore-config` + `--no-cookies-from-browser`, sanitasi parameter sensitif sebelum SQLite/log, dan pembersihan temp `.jettkit-*` terisolasi. |
| **Hybrid Installer Launcher & NSIS** | **PASSED (Diperketat)** | Ditemukan & diperbaiki 4 pengerasan pada `installer/hybrid/launcher/src/main.rs`: direktori temp unik non-prediktif (`create_secure_temp_dir`) + `create_new(true)` saat ekstrak engine, kewajiban `payload.sha256` pada fallback side-by-side (fail-closed), path absolut `%SystemRoot%\System32\reg.exe`, dan penggunaan path tervalidasi yang di-trim. UI offline lulus audit `0` URL remote, CSP `default-src 'none'`, `0` simulated timer. |
| **SQLite Storage (`rusqlite`)** | **PASSED** | Seluruh query menggunakan *parameterized queries* (`params![...]`), `0` interpolasi SQL string dari input pengguna. |
| **Dependensi Frontend (`npm audit`)** | **PASSED** | Root (`174` paket): **0 vulnerabilities**. Website (`159` paket): **0 vulnerabilities**. |
| **Dependensi Rust (`cargo audit`)** | **BLOCKED (Lokal)** | `cargo-audit` belum terpasang pada mesin dev lokal (`scripts/security-verify.ps1` mendukung eksekusi otomatis saat terpasang / di GitHub Actions CI Bagian 2). |
| **Provenance & SHA-256 Sidecar** | **PARTIAL / BLOCKED (Staged Dir Absen)** | Manifest pinned `scripts/sidecar-manifest.json` dibuat (11 file). Verifikasi lokal terhadap file tersedia: `pdfium.dll` (`1e87882f...`) & `yt-dlp.exe` (`66674953...`) **PASSED (100% cocok)**. 9 file FFmpeg shared-DLL belum di-stage di `src-tauri/resources/sidecars/` pada workspace lokal ini (`0` binary di Git). Gate `build-hybrid-installer.ps1` kini **GAGAL** otomatis bila ada checksum sidecar yang tidak cocok atau hilang. |
| **Microsoft Defender Scan (`MpCmdRun.exe -Scan -ScanType 3`)** | **BLOCKED (Lokal)** | `MpCmdRun.exe` tersedia, tetapi service `WinDefend` pada mesin dev berstatus `Stopped / Manual` (`WARN: Product/Feature disabled`, `hr = 0x80004005`). Tidak menonaktifkan/memodifikasi antivirus sistem. Skrip `scripts/security-verify.ps1` otomatis gagal jika ditemukan ancaman dan mendukung `-RequireDefender` untuk CI `windows-latest` (Bagian 2). |

---

## 2. Detail Temuan Keamanan & Perbaikan yang Diterapkan

### F-01 (Medium/High) — Potensi Eksekusi File via `open_in_explorer` & Path Relatif `explorer.exe`
- **Lokasi:** `src-tauri/src/files/mod.rs` (`open_in_explorer`)
- **Masalah:** Sebelumnya fungsi hanya memeriksa `!dir.exists()` sebelum memanggil `Command::new("explorer.exe").arg(dir)`. Jika argumen `dir` dari IPC menunjuk ke file executable (bukan direktori), `explorer.exe` akan mengeksekusi file tersebut. Selain itu, pemanggilan `"explorer.exe"` relatif rentan terhadap *binary planting* di working directory.
- **Perbaikan:** Memvalidasi `!dir.is_dir()` di awal fungsi (menolak path non-direktori) dan meresolusi path absolut `%SystemRoot%\explorer.exe` via `system_explorer_path()`. Ditambahkan unit test `open_in_explorer_rejects_file_path_as_directory` (**PASSED**).

### F-02 (Medium) — Risiko DLL Planting via `current_dir()` pada `pdfium.dll`
- **Lokasi:** `src-tauri/src/engines/pdf.rs` (`find_pdfium_library`)
- **Masalah:** Sebelumnya pencarian `pdfium.dll` memeriksa `std::env::current_dir()`. Jika pengguna meluncurkan aplikasi dengan working directory di folder unduhan tak tepercaya (mis. `Downloads`), DLL berbahaya bernama `pdfium.dll` dapat termuat bila bundled DLL belum ditemukan.
- **Perbaikan:** Menghapus pencarian `std::env::current_dir()` sepenuhnya dan memprioritaskan `PDFIUM_PATH`, lalu `<exe_dir>\bin\pdfium.dll` (bundled), `<exe_dir>\resources\pdfium.dll`, `<exe_dir>\pdfium.dll`, kemudian `PATH`.

### F-03 (Low/Medium) — `inspect_input` Mengizinkan Path Sebelum Validasi `is_file()`
- **Lokasi:** `src-tauri/src/commands/mod.rs` (`inspect_input`)
- **Masalah:** Sebelumnya `inspect_input` memeriksa `pb.exists()` lalu langsung memanggil `allow_asset_file(&app, &pb)`.
- **Perbaikan:** Diperketat menjadi `if !pb.is_file()` sehingga hanya file biasa yang dapat didaftarkan ke `assetProtocol` scope.

### F-04 (Medium) — Prediksi Temp Dir, Silent Bypass SHA-256 Side-by-Side, & Relative `reg.exe` pada Hybrid Launcher
- **Lokasi:** `installer/hybrid/launcher/src/main.rs`
- **Masalah:**
  1. Direktori temp memakai nama prediktif `jettkit-setup-<PID>` di `%TEMP%` dan `File::create` menimpa file eksisting sebelum kemungkinan eksekusi `runas` (UAC elevated).
  2. Fallback side-by-side `JettKit-Engine.exe` melewati verifikasi SHA-256 jika `payload.sha256` absen.
  3. Deteksi WebView2 memanggil `Command::new("reg")` tanpa path absolut.
  4. `StartInstall` memakai `PathBuf::from(&install_path)` mentah tanpa memanfaatkan hasil trim `validate_windows_path_syntax`.
- **Perbaikan:**
  1. Menambahkan `create_secure_temp_dir()` (PID + timestamp nanodetik unik + `fs::create_dir` atomik) dan `OpenOptions::new().write(true).create_new(true)` saat mengekstrak engine. Ditambahkan unit test `creates_unique_non_preexisting_temp_dirs` (**PASSED**).
  2. Mewajibkan `payload.sha256` (fail-closed) pada mode fallback side-by-side.
  3. Meresolusi `%SystemRoot%\System32\reg.exe` untuk query registry WebView2.
  4. Menggunakan hasil `validate_windows_path_syntax(&install_path)` untuk `target_dir`.

---

## 3. Audit Area yang Sudah Aman (Tanpa Perubahan Destruktif)

- **Eksekusi Subproses Tanpa Shell:** Seluruh pemanggilan `ffmpeg.exe`, `ffprobe.exe`, `yt-dlp.exe`, dan `JettKit-Engine.exe` menggunakan `std::process::Command::new(...)` dengan argumen terpisah dan flag `CREATE_NO_WINDOW`, tanpa `cmd.exe /C` atau `powershell`.
- **NSIS Script (`installer/hybrid/nsis/jettkit-installer.nsi`):** Menggunakan `RequestExecutionLevel user` (per-user default tanpa UAC), `Unicode true`, memvalidasi izin tulis pada `DirectoryPageLeave`, dan bagian `Uninstall` hanya menghapus file aplikasi/sidecar serta kunci registry milik JettKit tanpa menyentuh `%APPDATA%\com.jettt.jettkit` (`jettkit.db`) atau folder output pengguna.
- **CSP & Asset Scope (`src-tauri/tauri.conf.json`):** `csp` melarang remote script dan remote `connect-src`; `assetProtocol.scope` kosong secara statis (`[]`) dan hanya diberi izin per-file saat dibutuhkan.
- **Kredensial & Binary di Git:** `0` kredensial, `0` sertifikat/private key, dan `0` binary `.exe`/`.dll` di repositori Git.

---

## 4. Pipeline Verifikasi & Signing Otomatis yang Ditambahkan

1. **`scripts/sidecar-manifest.json`** — Manifest provenance & SHA-256 pinned untuk seluruh 11 sidecar (`BtbN/FFmpeg-Builds` `win64-gpl-shared` `N-130772-g8f210b5753-20261225`, `bblanchon/pdfium-binaries` `chromium/8230`, `yt-dlp` `2026.08.19`).
2. **`scripts/security-verify.ps1` (`npm run check:security`)** — Menjalankan `npm audit` (root & `website/`), `cargo audit` (bila tersedia), verifikasi SHA-256 sidecar terhadap manifest pinned (gagal pada mismatch), dan pemindaian Microsoft Defender (`MpCmdRun.exe -Scan -ScanType 3`, gagal bila ada ancaman).
3. **`scripts/build-hybrid-installer.ps1`** — Terintegrasi dengan sidecar SHA-256 gate (sebelum `makensis`), optional Authenticode signing (`scripts/sign-artifact.ps1`), dan Defender scan gate (setelah single-file installer dibuat).
4. **`scripts/sign-artifact.ps1`** — Pipeline Authenticode opsional (`SHA256` + RFC 3161 timestamp) berbasis environment/CI secrets, aman sebagai *no-op* (`exit 0`) saat sertifikat belum dikonfigurasi, kompatibel dengan PFX/EV token dan SignPath Foundation di masa mendatang.

---

## 5. Hasil Pengujian & Verifikasi Aktual (27 Desember 2026)

| Perintah | Hasil | Catatan |
| --- | --- | --- |
| `cargo test --manifest-path src-tauri/Cargo.toml` | **PASSED** | `90 passed`, `0 failed` (`6` opt-in/benchmark `#[ignore]`), termasuk test baru `open_in_explorer_rejects_file_path_as_directory`. |
| `cargo test --manifest-path installer/hybrid/launcher/Cargo.toml` | **PASSED** | `6 passed`, `0 failed`, termasuk test baru `creates_unique_non_preexisting_temp_dirs`. |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets` | **PASSED** | `0` error. |
| `cargo clippy --manifest-path installer/hybrid/launcher/Cargo.toml --all-targets` | **PASSED** | `0` error, `0` warning. |
| `npm run build` (root) | **PASSED** | `tsc --noEmit && vite build` lulus (`6,06s`). |
| `website/` `npm run build` | **PASSED** | `tsc --noEmit && vite build` lulus (`1,56s`, termasuk `SecuritySection.tsx`). |
| `npm run check:version` | **PASSED** | Seluruh target konsisten `1.0.0-rc.2` / `1.0.0.2`. |
| `npm run check:release-metadata` | **PASSED** | 100% dokumen rilis & `website/src/data/release.ts` konsisten. |
| `npm run check:security` | **PASSED (0 failures, 3 env-blocked)** | `npm audit` root & website `0` vuln; `pdfium.dll` & `yt-dlp.exe` SHA-256 cocok 100%; `cargo-audit`, 9 sidecar FFmpeg belum di-stage, & Defender (`WinDefend` stopped) dilaporkan jujur sebagai `BLOCKED`. |
| `scripts/sign-artifact.ps1 -Path package.json` | **PASSED (no-op)** | Exit `0` dengan `[SIGNING SKIPPED - UNSIGNED]`. |
