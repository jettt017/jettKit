# Security Audit & Supply-Chain Verification Report — JettKit (`v1.0.0-rc.4`)

**Tanggal Audit:** 28 Desember 2026 (WIB · diperbarui pada Phase 7.12 Stage 2)  
**Cakupan:** Backend Rust (`src-tauri/`), Shared Media Thumbnail Service (`thumbnail_service.rs`), Konfigurasi Tauri v2 (`tauri.conf.json`, `capabilities/default.json`), Frontend (`src/`), Hybrid Installer Launcher (`installer/hybrid/launcher/`), Skrip NSIS (`installer/hybrid/nsis/jettkit-installer.nsi`), Website (`website/`), Dependensi Eksternal (`npm` & `Cargo`), Provenance Sidecar, Antivirus Compatibility (`ANTIVIRUS_COMPATIBILITY_AUDIT.md`), dan Pemindaian Microsoft Defender.  
**Versi:** `v1.0.0-rc.4` (Published GitHub Pre-release · CI-Only Canonical, Unsigned)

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
| **Provenance & SHA-256 Sidecar** | **PASSED (15/15 cocok, Schema v3)** | Manifest pinned `scripts/sidecar-manifest.json` (`schemaVersion: 3`) memverifikasi ketat **15/15 file** (`custom-minimal` FFmpeg `7.1.3` Run `52218307406` 13 file + `custom-minimal` `yt-dlp.exe` `2026.12.12` Run `52242861600` 1 file + `pdfium.dll` `chromium/8230` 1 file) dengan `0` binary di Git. |
| **Custom Minimal `yt-dlp.exe` Hardening (Phase 7.7.4)** | **PASSED** | Menghapus **OpenSSL `1.1.1t` EOL**, `mutagen` (`GPL-2.0+`), `curl_cffi`/`libcurl-impersonate`, `websockets`, dan UPX; bermigrasi ke **CPython `3.13.17` + OpenSSL `3.5.9` (`Apache-2.0`)**, `BYTE_FOR_BYTE_REPRODUCIBLE` (Run `52242861600`), `pip-audit` `0` vuln, Defender CLEAN, CycloneDX SBOM, dan 7/7 Rust security hardening tests (`phase7_7_4_security_hardening.rs`: no CWD lookup, bundled-first, arg injection, stderr redaction, path traversal, HTTP 429 taxonomy). |
| **Microsoft Defender Scan (`MpCmdRun.exe -Scan -ScanType 3`)** | **PASSED (CI `windows-latest`, 0 ancaman)** | Diverifikasi nyata pada runner `windows-latest` (Run [`#52297846695`](https://github.com/jettt017/jettKit/actions/runs/52297846695), `-RequireDefender`, `Failures: 0`, `Blocked: 0`): `[PASS] Defender clean` untuk `JettKit-Setup-1.0.0-rc.4-x64.exe` (`40.55 MiB`, SHA-256 `2d8bda43...`) dan `jettkit.exe`. *(Pada mesin dev lokal, service `WinDefend` tetap `Stopped/Manual` sehingga berstatus `BLOCKED` lokal.)* |
| **Remote Thumbnail Fetcher & SSRF Guard (Phase 7.10)** | **PASSED** | `thumbnail_service.rs` (`fetch_and_cache_remote_thumbnail`) hanya menerima URL dari backend `yt-dlp` (bukan input frontend bebas), memaksa HTTPS-only, CDN allowlist (YouTube/TikTok/Instagram), blokir IP loopback/RFC1918/link-local/CGNAT pada setiap redirect (maks `3`), batas `5 MiB` & `16 MP`, re-encode JPEG lokal, serta izin `assetProtocol` per-file (`allow_file`). |
| **Antivirus Compatibility & `yt-dlp.exe` Lifecycle (Phase 7.10)** | **PASSED (Audited)** | Audit forensik 3 sumber (`ANTIVIRUS_COMPATIBILITY_AUDIT.md`) membuktikan `yt-dlp.exe` identik 100% SHA-256 dengan CI Run `52242861600`, `ucrtbase.dll` di CArchive adalah redistributable resmi Microsoft bertanda tangan, dan `System32\ucrtbase.dll` 100% tak termodifikasi. Passive capability discovery menurunkan spawn `yt-dlp.exe` ke `0` saat membuka Settings/Downloader. |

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

---

## 7. Audit & Pengerasan Keamanan GitHub Actions (`.github/workflows/ci-windows.yml`)

Audit lanjutan (Fase 7.7.1 Bagian 2) dilakukan terhadap satu-satunya workflow aktif di repositori (`.github/workflows/ci-windows.yml`).

### 7.1 Kontrol Keamanan yang Diterapkan

| Kontrol Keamanan | Status | Detail Implementasi |
| --- | --- | --- |
| **Least-Privilege Permissions** | **PASSED (Diperketat)** | Top-level `permissions: { contents: read }` ditambah deklarasi eksplisit `permissions: { contents: read }` di **seluruh 4 job** (`frontend-and-audit`, `rust-security-audit`, `rust-test-and-clippy`, `build-installer-and-scan`). Seluruh `actions/checkout` memakai `persist-credentials: false`. |
| **Pinning Full Commit SHA (7/7 Actions)** | **PASSED (Diperketat)** | Seluruh third-party GitHub Actions di-pin ke full 40-char commit SHA dengan komentar versi agar mudah dibaca (lihat tabel di bawah). |
| **Isolasi Fork Pull Request** | **PASSED (Diperketat)** | Build installer pada event `pull_request` dipisahkan ke step terisolasi (`if: github.event_name == 'pull_request'`) tanpa env `secrets.*` sama sekali. Step build dengan secrets dan step `Optional SignPath Foundation Signing` hanya berjalan pada `if: github.event_name != 'pull_request' && github.repository == 'jettt017/jettKit'`. |
| **Pencegahan Script Injection** | **PASSED** | `0` interpolasi `${{ github.event.* }}` (judul PR, nama branch, pesan commit, body, dsb.) di dalam blok `run:` shell script. |
| **Artifact Retention Days** | **PASSED** | `frontend-dist` (`retention-days: 1`) dan `jettkit-windows-x64-installer` (`retention-days: 14`, `if-no-files-found: error`). |
| **Fail-Closed Checksum & Defender Gate** | **PASSED (Diperketat)** | `scripts/fetch-sidecars.ps1` + `scripts/security-verify.ps1 -RequireSidecars` menggagalkan build langsung pada mismatch SHA-256 11/11 sidecar tanpa bypass; step `Verify & generate SHA-256 checksums` juga memverifikasi kecocokan `payload.sha256` & `JettKit-Setup-*.exe.sha256` (fail-closed); Microsoft Defender (`-RequireDefender`, `MpCmdRun.exe -Scan -ScanType 3`) tidak pernah dinonaktifkan. |

### 7.2 Daftar Third-Party Actions Pinned ke Full Commit SHA

| Action | Ref Asal | Full Commit SHA Terverifikasi |
| --- | --- | --- |
| `actions/checkout` | `v4` | `11d5960a326750d5838078e36cf38b85af677262` |
| `actions/setup-node` | `v4` | `49933ea5288caeca8642d1e84afbd3f7d6820020` |
| `actions/upload-artifact` | `v4` | `ea165f8d65b6e75b540449e92b4886f43607fa02` |
| `actions/download-artifact` | `v4` | `d3f86a106a0bac45b974a628896c90dbdf5c8093` |
| `taiki-e/install-action` | `cargo-audit` | `06c1a4e3e46be9c062e26aedf7573d8775c3eef9` |
| `dtolnay/rust-toolchain` | `stable` | `e3de266d830a87de7ef0d2a8fd0427848d6e58f1` |
| `Swatinem/rust-cache` | `v2` (annotated tag dereferenced) | `d1527c8f67ef9af357290475d4af4b0fab8f12e0` |

### 7.3 Evaluasi Objektif: GitHub Artifact Attestations (`actions/attest-build-provenance`) & SBOM Gratis

Evaluasi ini disusun secara objektif tanpa mengubah izin workflow aktif saat ini:

1. **GitHub Artifact Attestations (`actions/attest-build-provenance`)**
   - **Biaya & Mekanisme:** Gratis untuk repositori publik; menerbitkan bukti kriptografis SLSA Build Level 2 berbasis Sigstore/OIDC yang mengikat `JettKit-Setup-*.exe` ke commit SHA dan run workflow GitHub Actions tertentu (dapat diverifikasi pengguna lewat `gh attestation verify`).
   - **Kebutuhan Izin & Risiko:** Memerlukan tambahan `id-token: write` dan `attestations: write` pada job rilis/build. Demi menjaga isolasi fork PR dan prinsip *least privilege*, izin ini sebaiknya **tidak** diberikan pada job PR, melainkan ditempatkan di job terpisah atau workflow rilis khusus (`push` ke `main`/tag pada `jettt017/jettKit`).
   - **Batasan Penting:** Artifact Attestation membuktikan *provenance* build GitHub, tetapi **tidak menggantikan** sertifikat Windows Authenticode untuk menghilangkan peringatan Windows SmartScreen.
   - **Rekomendasi:** Adopsi pada rilis `v1.0.0-rc.3` / `v1.0.0` (job trusted-only, dipin ke full commit SHA) sebagai pelengkap SHA-256 dan Authenticode.

2. **SBOM (Software Bill of Materials) Gratis**
   - **Opsi A — GitHub Dependency Graph SBOM:** Ekspor SPDX gratis via `gh api repos/jettt017/jettKit/dependency-graph/sbom` (saat ini belum aktif di repositori — HTTP 404; memerlukan aktivasi *Dependency Graph* di GitHub Settings).
   - **Opsi B — CI CycloneDX/SPDX Artifact:** Menghasilkan SBOM CycloneDX/SPDX dari `Cargo.lock` dan `package-lock.json` (`npm sbom` + `cargo-cyclonedx` atau `anchore/sbom-action` ter-pin SHA) lalu mengunggahnya bersama `CI-SHA256SUMS.txt` tanpa tambahan izin write.
   - **Rekomendasi:** Aktifkan *Dependency Graph* + *Dependabot alerts* di repositori publik (gratis), dan pertimbangkan lampiran SBOM CycloneDX/SPDX otomatis pada rilis `v1.0.0-rc.3`.

---

## 8. Verifikasi Keamanan Repositori (`jettt017/jettKit` — Read-Only GitHub API)

Seluruh pemeriksaan dilakukan secara **read-only** via `gh repo view` dan `gh api` pada 27 Desember 2026 tanpa mengubah konfigurasi akun maupun repositori.

| Kontrol Repositori | Status Verifikasi | Bukti Aktual GitHub API |
| --- | --- | --- |
| **Visibility & Default Branch** | **PASSED** | `visibility: PUBLIC` (`private: false`, `allow_forking: true`), `defaultBranchRef: main`. |
| **Active Rulesets (`main`)** | **PASSED** | Ruleset ID `30635293` (`"Protect Main Branch"`, target `branch`, `enforcement: active`, `include: ["~DEFAULT_BRANCH"]`, `bypass_actors: []`, `current_user_can_bypass: never`). *(Classic `branches/main/protection` HTTP 404 — normal karena proteksi memakai Rulesets.)* |
| **Restrict Deletions** | **PASSED** | Aktif pada Ruleset `30635293` (`{"type":"deletion"}`). |
| **Block Force Pushes** | **PASSED** | Aktif pada Ruleset `30635293` (`{"type":"non_fast_forward"}`). |
| **GitHub Actions Default Permissions** | **PASSED** | `enabled: true`, `default_workflow_permissions: "read"`, `can_approve_pull_request_reviews: false`. (`allowed_actions: "all"`, `sha_pinning_required: false`.) |
| **Actions Secrets & Variables** | **PASSED** | `0` secrets, `0` variables (`total_count: 0`) — tidak ada kredensial signing tersimpan di repo saat ini. |
| **Security Policy (`SECURITY.md`)** | **PASSED** | Terdeteksi aktif di `https://github.com/jettt017/jettKit/security/policy`. |
| **Secret Scanning & Push Protection** | **PASSED** | `secret_scanning: enabled`, `secret_scanning_push_protection: enabled` (`non_provider_patterns` & `validity_checks`: `disabled`). |
| **Dependency Graph (SBOM API)** | **NOT ENABLED (Verified via API)** | `GET /repos/jettt017/jettKit/dependency-graph/sbom` mengembalikan `HTTP 404 Not Found`. |
| **Dependabot Alerts & Security Updates** | **NOT ENABLED (Verified via API)** | `GET /vulnerability-alerts` `HTTP 404`; `dependabot_security_updates: disabled`; `automated-security-fixes: {"enabled": false, "paused": false}`. |
| **Account 2FA (Pemilik Akun)** | **OWNER CONFIRMED / NOT INDEPENDENTLY VERIFIED** | API repositori personal GitHub tidak mengekspos status 2FA akun individu secara publik; verifikasi independen tidak tersedia melalui endpoint repo. |

---

## 9. Audit Konsistensi Metadata Rilis & Website (`Published RC.2` vs `CI RC.2`)

Verifikasi silang dilakukan antara aset publik GitHub Pre-release `v1.0.0-rc.2` (`gh release view v1.0.0-rc.2 -R jettt017/jettKit`), `website/src/data/release.ts`, seluruh dokumentasi rilis, dan artefak build CI Run `#52123609822`.

### 9.1 Perbandingan Eksplisit Published RC.2 vs GitHub Actions CI RC.2

| Atribut | Published GitHub Pre-release `v1.0.0-rc.2` (Website & GitHub Releases) | Previous GitHub Actions CI `v1.0.0-rc.2` Build (Run `#52123609822`) |
| --- | --- | --- |
| **URL / Sumber** | [`releases/tag/v1.0.0-rc.2`](https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.2) (published `2026-12-26T11:39:56Z`) | [`actions/runs/52123609822`](https://github.com/jettt017/jettKit/actions/runs/52123609822) (commit `d25f7b6`, Artifact ID `17982821325`) |
| **Nama File** | `JettKit-Setup-1.0.0-rc.2-x64.exe` | `JettKit-Setup-1.0.0-rc.2-x64.exe` |
| **Ukuran Aktual** | **`82.98 MiB`** (`87,015,031` bytes) | **`83.25 MiB`** |
| **SHA-256 Aktual** | `4f6142f9d0e6b6e1a18244eec670e9b6aa479249b744effb57f39ea820a5afb4` | `eab19932be58e31f1099447695630072f853ea21ffd20a140dc9a03dac41fdc4` |
| **Verifikasi `.sha256` Publik** | `JettKit-Setup-1.0.0-rc.2-x64.exe.sha256` (`99` bytes) cocok 100% | `CI-SHA256SUMS.txt` dalam artifact CI (retensi 14 hari) |
| **Status Distribusi** | **File publik yang diunduh pengguna dari Website & GitHub Releases** | **Artefak verifikasi CI internal** (mencakup bump `rusqlite 0.44` / `lopdf 0.48` & hardening 7.6; tidak menggantikan Published RC.2) |
| **Digital Signature** | **Unsigned** (tidak ada klaim Authenticode) | **Unsigned** (`[SIGNPATH SKIPPED - UNSIGNED]`) |

### 9.2 Hasil Audit Konsistensi Lintas Dokumen & Website

- **`website/src/data/release.ts` & `SecuritySection.tsx` & `ReleaseDialog.tsx`:** **PASSED** — URL unduhan (`https://github.com/jettt017/jettKit/releases/download/v1.0.0-rc.2/JettKit-Setup-1.0.0-rc.2-x64.exe`), ukuran (`82.98 MiB`), dan SHA-256 (`4f6142f9...`) cocok **100%** dengan aset publik GitHub Pre-release `v1.0.0-rc.2`. Tidak ada klaim digital signature palsu.
- **`website/src/data/content.ts` (FAQ):** Ditemukan & diperbaiki 1 teks usang pada FAQ *"Can I download JettKit today?"* yang sebelumnya masih menyatakan installer belum tersedia, diselaraskan menjadi deskripsi akurat pre-release `v1.0.0-rc.2` (unsigned) yang dapat diunduh sambil menunggu rilis final `v1.0.0`.
- **`README.md`, `docs/INSTALLATION.md`, `docs/TROUBLESHOOTING.md`, `docs/RELEASE_CHECKLIST.md`, `KNOWN_ISSUES.md`:** Seluruhnya diaudit dan diselaraskan sehingga perbedaan antara **Published Pre-release RC.2** (`82.98 MiB`, `4f6142f9...`) dan **CI RC.2 Build** (`83.25 MiB`, `eab19932...`) eksplisit 100%, tidak ada klaim digital signature yang belum tersedia, dan `npm run check:release-metadata` lulus penuh.

### 9.3 Rekomendasi Distribusi untuk `v1.0.0-rc.3` Berikutnya

1. **Satu Sumber Artefak Kanonis (CI-Only Release):** Terbitkan `v1.0.0-rc.3` langsung dari artefak build bersih GitHub Actions `windows-latest` (setelah lulus `npm audit`, `cargo audit`, strict 11/11 sidecar SHA-256, `cargo test`, dan Microsoft Defender scan) agar **tidak pernah lagi** ada dua hash berbeda antara build lokal dan build CI untuk versi yang sama.
2. **Sertakan Bundel Bukti Integritas di GitHub Release:** Unggah `JettKit-Setup-1.0.0-rc.3-x64.exe`, `JettKit-Setup-1.0.0-rc.3-x64.exe.sha256`, `CI-SHA256SUMS.txt`, serta (jika diaktifkan) GitHub Artifact Attestation (`actions/attest-build-provenance`) dan SBOM.
3. **Sinkronisasi Otomatis Website & Dokumen:** Perbarui `version.json`, `website/src/data/release.ts`, dan dokumen rilis memakai hash kanonis dari artefak CI `v1.0.0-rc.3`, lalu validasi dengan `npm run check:version` dan `npm run check:release-metadata` sebelum menandai rilis publik.
4. **Kepatuhan GPLv3 & Code Signing:** Lampirkan tautan arsip/mirror *Corresponding Source* FFmpeg GPLv3 pada catatan rilis, dan aktifkan Authenticode/SignPath hanya setelah persetujuan resmi tanpa mengubah kebijakan isolasi fork PR.

---

## 10. Pembaruan Keamanan & Provenance — Phase 7.7.3 Stage 3 (28 Desember 2026)

- **Upgrade Manifest Sidecar (`scripts/sidecar-manifest.json` `schemaVersion: 2`):** Profil default beralih ke `custom-minimal` (**15/15** sidecar pinned SHA-256: `13` file FFmpeg Minimal `7.1.3` dari GitHub Actions Run [`52218307406`](https://github.com/jettt017/jettKit/actions/runs/52218307406) / Artifact `18019157957` + `pdfium.dll` + `yt-dlp.exe`), lengkap dengan SHA-256 arsip Corresponding Source (`d2ab7d1a...`, `COMPLIANT_COMPLETE`) dan profil rollback eksplisit `-FfmpegProfile btbn`.
- **Pengerasan `security-verify.ps1` & `prepare-sidecars.ps1`:** Menolak file `.exe`/`.dll` asing yang tidak terdaftar di profil aktif (*fail-closed* mencegah DLL sisa lintas profil), memverifikasi SHA-256 arsip zip sebelum ekstraksi, serta memverifikasi eksekusi terisolasi `PATH=""`.
- **Pengerasan `.github/workflows/ci-windows.yml`:** Menambahkan permission minimal `actions: read` hanya pada job `rust-test-and-clippy` dan `build-installer-and-scan` untuk mengunduh artifact `build-ffmpeg-windows.yml` tanpa izin tulis, serta memperluas Microsoft Defender Scan Gate agar mencakup `jettkit.exe`, `ffmpeg.exe`, `ffprobe.exe`, dan `JettKit-Setup-1.0.0-rc.2-x64.exe`.
- **Verifikasi Lokal Stage 3:** `npm audit` (`0` vuln root & website), `npm run check:security` (`0` failures, `15/15` sidecar SHA-256 PASS; `cargo-audit` & `WinDefend` lokal berstatus `BLOCKED` dan diverifikasi penuh di live CI `windows-latest`), `npm run check:release-metadata` (**100% PASS**, metadata publik RC.2 tidak berubah), `test-corresponding-source-gate.ps1` (`10/10` PASS), `cargo clippy --all-targets` (`0` error), dan `cargo test` (`96/96` PASS). Lihat laporan lengkap di [`docs/PHASE_7_7_3_FINAL_AUDIT.md`](PHASE_7_7_3_FINAL_AUDIT.md) & [`docs/FFMPEG_BENCHMARK.md`](FFMPEG_BENCHMARK.md).

---

## 11. Pembaruan Automated Release Compliance Gate — Phase 7.7.3.1 Stage 1 & 2 (28 Desember 2026)

- **Audit Binary `yt-dlp.exe` & Re-audit MinGW Runtime (`8522fc7`):** Inspeksi empiris PyInstaller CArchive/PYZ pada `yt-dlp.exe` (`2026.08.19`), pembuatan manifest & generator arsip kepatuhan (`scripts/ytdlp-compliance-sources.json`, `scripts/prepare-ytdlp-compliance.ps1`, `scripts/verify-ytdlp-compliance.ps1`, `scripts/test-ytdlp-compliance-gate.ps1` `8/8` PASS), serta pelengkapan seluruh teks lisensi di `licenses/` dan pemaketan NSIS (`LICENSE`, `NOTICE`, `THIRD_PARTY_LICENSES.md`, `9/9` file di `licenses/` termasuk ekstraksi `yt-dlp-THIRD_PARTY_LICENSES.txt`).
- **Automated Fail-Closed Release Compliance Gate (`scripts/check-release-compliance.ps1` / `npm run check:compliance`):** Memvalidasi kelengkapan seluruh manifest, notice repo & NSIS, FFmpeg Corresponding Source (`COMPLIANT_COMPLETE`), dan `yt-dlp` compliance. Mode `-Target internal-rc` lulus (`25` PASS, `0` FAIL) dengan peringatan eksplisit atas `PARTIAL_UPSTREAM_BINARY_PROVENANCE`; mode `-Target public-release` terbukti **fail-closed** (`exit 1`) melalui unit test `scripts/test-release-compliance-gate.ps1` (`9/9` PASS) dan terintegrasi langsung pada `.github/workflows/ci-windows.yml`.
- **Verifikasi Installer & Regresi Stage 2:** Rebuild installer lokal **`38,82 MiB`** (`40.709.532` bytes, SHA-256 `02e11b07...`), silent install terisolasi ke `D:\temp\jettkit-notice-verify` memverifikasi seluruh notice/lisensi & `16` file `bin/`, silent uninstall bersih `0` leftover, `npm run check:release-metadata` **100% PASS**, `npm run check:security` `0` failures (`15/15` sidecar SHA-256 PASS), `cargo clippy` `0` error, dan `cargo test` `96/96` PASS. Lihat [`docs/PHASE_7_7_3_1_COMPLIANCE_AUDIT.md`](PHASE_7_7_3_1_COMPLIANCE_AUDIT.md).
