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
| **Dependensi Rust (`cargo audit`)** | **PASSED (CI `windows-latest`)** | Run GitHub Actions [`#52123609822`](https://github.com/jettt017/jettKit/actions/runs/52123609822) (commit `d25f7b6`): `src-tauri/Cargo.lock` (`453` crates) **0 vulnerabilities** (`1` allowed warning: `chrono 0.4.46` unmaintained `RUSTSEC-2026-0543`, no fixed upgrade); `installer/hybrid/launcher/Cargo.lock` (`293` crates) **0 vulnerabilities**, `0` warnings. *(Menutup 2 temuan pada run awal `#52120888358`: `libsqlite3-sys 0.30.1` `RUSTSEC-2026-0459` & `lopdf 0.34.0` `RUSTSEC-2026-0187` via bump `rusqlite 0.44` & `lopdf 0.48`.)* |
| **Provenance & SHA-256 Sidecar** | **PASSED (CI `windows-latest`, 11/11 cocok)** | Manifest pinned `scripts/sidecar-manifest.json` diverifikasi ketat (`-RequireSidecars`) oleh `scripts/fetch-sidecars.ps1` & `scripts/security-verify.ps1` pada CI Run [`#52123609822`](https://github.com/jettt017/jettKit/actions/runs/52123609822): seluruh **11/11 file** (`ffmpeg.exe`, `ffprobe.exe`, 7 FFmpeg shared DLL, `pdfium.dll`, `yt-dlp.exe`) **PASSED 100% cocok** dengan `0` binary di Git. |
| **Microsoft Defender Scan (`MpCmdRun.exe -Scan -ScanType 3`)** | **PASSED (CI `windows-latest`, 0 ancaman)** | Diverifikasi nyata pada runner `windows-latest` (Run [`#52123609822`](https://github.com/jettt017/jettKit/actions/runs/52123609822), `-RequireDefender`, `Failures: 0`, `Blocked: 0`): `[PASS] Defender clean` untuk `JettKit-Setup-1.0.0-rc.2-x64.exe` (`83.25 MiB`) dan `jettkit.exe` (`16.93 MiB`). *(Pada mesin dev lokal, service `WinDefend` tetap `Stopped/Manual` sehingga berstatus `BLOCKED` lokal.)* |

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

---

## 6. Verifikasi GitHub Actions CI/CD Windows Runner (`windows-latest`)

- **Workflow:** `.github/workflows/ci-windows.yml` (`Windows CI & Installer Build`)
- **Run Lulus Hijau:** [`52123609822`](https://github.com/jettt017/jettKit/actions/runs/52123609822) (commit `d25f7b6`, durasi total `17m44s`, **4/4 job PASSED**)
- **Perbaikan Advisory dari Run Awal (`52120888358`):**
  - Run awal [`52120888358`](https://github.com/jettt017/jettKit/actions/runs/52120888358) (commit `5b92a16`) menangkap 2 kerentanan nyata pada `src-tauri/Cargo.lock`: `libsqlite3-sys 0.30.1` (`RUSTSEC-2026-0459`, medium 6.8, CVE-2026-119375) dan `lopdf 0.34.0` (`RUSTSEC-2026-0187`, high 7.5, stack overflow pada objek PDF bersarang dalam).
  - Diperbaiki pada commit `d25f7b6` dengan menaikkan `rusqlite` `0.32` → `0.44` (`libsqlite3-sys 0.41.0`) dan `lopdf` `0.34` → `0.48` (+ penyesuaian `Object::Real(f64)` di `src-tauri/src/engines/pdf.rs`), lalu lulus penuh `cargo clippy --all-targets`, `cargo test`, dan `cargo audit`.

| Job CI (`52123609822`) | Status | Durasi | Bukti Hasil Aktual |
| --- | --- | --- | --- |
| `Frontend Build, Version Check & npm Audit` (`161173917770`) | **PASSED** | `57s` | `npm ci` (root & `website/`), `npm run check:version`, `typecheck`, `build` (root & `website/`), `npm audit` `0` vulnerabilities, upload `frontend-dist`. |
| `Rust Dependency Security Audit (cargo-audit)` (`161173918160`) | **PASSED** | `29s` | `src-tauri/Cargo.lock` (`453` crates): **0 vulnerabilities** (`1` allowed warning `chrono 0.4.46` `RUSTSEC-2026-0543`); `installer/hybrid/launcher/Cargo.lock` (`293` crates): **0 vulnerabilities**, `0` warnings. |
| `Rust Regression Tests & Clippy` (`161174310521`) | **PASSED** | `4m18s` | `-UiOnly` audit UI offline, download/staging + strict SHA-256 11/11 sidecar, `cargo clippy --all-targets` (`0` error), `cargo test` (`src-tauri` & `installer/hybrid/launcher`). |
| `Build Tauri + Hybrid NSIS Installer & Defender Scan` (`161175991603`) | **PASSED** | `12m13s` | Build `jettkit.exe` (`--features custom-protocol`) & `JettKit-Setup-1.0.0-rc.2-x64.exe`, `[SIGNPATH SKIPPED - UNSIGNED]` (safe no-op, `0` credentials), Microsoft Defender clean (`0` failures, `0` blocked), upload artifact `jettkit-windows-x64-installer`. |

### Artefak & Checksum CI (`Run #52123609822`)
- **Artifact:** `jettkit-windows-x64-installer` (Artifact ID `17982821325`, `86.440.365` bytes, 4 file: `.exe`, `.exe.sha256`, `payload.sha256`, `CI-SHA256SUMS.txt`)
- **`JettKit-Setup-1.0.0-rc.2-x64.exe`:** `83.25 MiB` | SHA-256: `eab19932be58e31f1099447695630072f853ea21ffd20a140dc9a03dac41fdc4` (Defender: **CLEAN**)
- **`JettKit-Engine.exe` (tertanam):** SHA-256: `1e6aaa81d4b883128e804f3263d180509ffbc3353bde2aced453c297b91bde7c`
- **`jettkit.exe`:** `16.93 MiB` | SHA-256: `93864baa2aad4c5a967c5a41a39b380d03eb6445d7e0ab5671b5a813b22672b8` (Defender: **CLEAN**)
