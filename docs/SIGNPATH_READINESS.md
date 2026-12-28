# SignPath Foundation Readiness & Code Signing Integration Guide — JettKit (`v1.0.0-rc.4`)

**Tanggal Evaluasi:** 28 Desember 2026 (WIB · diperbarui pada Phase 7.12 Stage 2)  
**Versi Acuan:** `v1.0.0-rc.4` (Published GitHub Pre-release · CI-Only Canonical — **Unsigned**)  
**Status SignPath Foundation:** **`APPLICATION DECLINED — INSUFFICIENT PUBLIC REPUTATION AND COMMUNITY VISIBILITY`** *(Balasan resmi SignPath Foundation diterima pada 28 Desember 2026. SignPath mengizinkan pengajuan ulang di masa mendatang setelah proyek memperoleh pengakuan publik & visibilitas komunitas yang lebih luas. JettKit tetap 100% FOSS tanpa layanan code signing berbayar, mempertahankan pipeline signing opsional, dan tidak mengirim ulang formulir saat ini.)*  
**Formulir Pengajuan (Arsip Referensi Bahasa Inggris):** [`docs/SIGNPATH_APPLICATION.md`](SIGNPATH_APPLICATION.md)

> [!IMPORTANT]
> Dokumen ini menyajikan status kesiapan yang **100% jujur dan berbasis bukti aktual** terhadap persyaratan resmi [SignPath Foundation](https://signpath.org/) (`signpath.org`, `/terms`, `/apply`, dan [docs.signpath.io](https://docs.signpath.io/)). Aplikasi SignPath Foundation yang dikirim pada 28 Desember 2026 menerima keputusan resmi **`APPLICATION DECLINED — INSUFFICIENT PUBLIC REPUTATION AND COMMUNITY VISIBILITY`** pada tanggal yang sama. SignPath Foundation mengizinkan pengajuan ulang setelah proyek memperoleh pengakuan publik dan visibilitas komunitas yang lebih luas (adopsi pengguna, bintang GitHub, dan aktivitas komunitas). JettKit **tidak** menggunakan layanan berbayar, **tidak** mengirim ulang formulir saat ini, tetap menjaga transparansi penuh bahwa seluruh rilis saat ini **unsigned** dengan verifikasi SHA-256 publik, dan mempertahankan pipeline signing opsional (`scripts/sign-artifact.ps1`) untuk pengajuan ulang di masa mendatang.

---

## 1. Ringkasan Status Persyaratan Resmi SignPath Foundation

SignPath Foundation menyediakan layanan **Authenticode Code Signing gratis** (termasuk sertifikat yang diterbitkan atas nama *SignPath Foundation*) khusus bagi proyek **Free and Open Source Software (FOSS)** yang memenuhi syarat eligibilitas, keamanan rantai pasok (*Trusted Build System*), transparansi kebijakan, dan tinjauan manual reputasi.

### Keterangan Label Status
- **`PASSED`** — Terbukti terpenuhi secara teknis/aktual dan diverifikasi langsung dari repositori, CI, atau GitHub API.
- **`FAILED`** — Tidak terpenuhi saat audit.
- **`BLOCKED`** — Terhambat prasyarat teknis/kepatuhan yang belum selesai sebelum rilis publik.
- **`OWNER CONFIRMED`** — Dikonfirmasi oleh pemilik proyek secara manual; tidak dapat diaudit secara independen dari endpoint publik.
- **`PENDING EXTERNAL APPROVAL`** — Memerlukan tindakan/keputusan pihak eksternal (SignPath Foundation) setelah pengajuan dikirim oleh pemilik.
- **`NOT INDEPENDENTLY VERIFIED`** — Tidak dapat diverifikasi secara otomatis dari API publik/mesin lokal saat ini.

### Checklist Lengkap Kesiapan SignPath Foundation

| # | Kategori & Persyaratan Resmi SignPath Foundation | Status Aktual (`2026-12-27`) | Bukti Aktual / Tindakan Tersisa |
| --- | --- | --- | --- |
| 1 | **Model Free & Open Source murni (tanpa *commercial dual-licensing* & tanpa komponen proprietary)** | **`PASSED`** | Keputusan `D011` membatalkan permanen seluruh monetisasi/freemium/subscription (`JettKit_Project_Plan.md`, `DECISIONS.md`, `README.md`). 100% source code original adalah FOSS; seluruh runtime dependency permisif (`0` kode proprietary). |
| 2 | **Lisensi OSI-Approved di root repositori (`LICENSE`) & konsistensi manifest** | **`PASSED`** | Root [`LICENSE`](../LICENSE) (**MIT License**, `Copyright (c) 2026 Gani Abi Saputra Van Sigu`) aktif (`D012`), selaras dengan `package.json`, `website/package.json`, `src-tauri/Cargo.toml`, dan `installer/hybrid/launcher/Cargo.toml`. |
| 3 | **Repositori sumber publik & dapat diaudit penuh** | **`PASSED`** | `https://github.com/jettt017/jettKit` terverifikasi `visibility: public`, `default_branch: main`, `58` commit, `0` binary eksternal di Git, `0` kredensial di repo. |
| 4 | **Dokumentasi publik, halaman unduhan & kebijakan privasi** | **`PASSED`** | Homepage [`https://jettkit.vercel.app/`](https://jettkit.vercel.app/), GitHub Releases [`/releases`](https://github.com/jettt017/jettKit/releases), [`README.md`](../README.md), [`PRIVACY.md`](../PRIVACY.md), [`SECURITY.md`](../SECURITY.md), [`CONTRIBUTING.md`](../CONTRIBUTING.md), [`CODE_OF_CONDUCT.md`](../CODE_OF_CONDUCT.md), [`NOTICE`](../NOTICE), dan [`THIRD_PARTY_LICENSES.md`](../THIRD_PARTY_LICENSES.md) publik dan aktif. |
| 5 | **Kebijakan Code Signing publik (ruang lingkup, peran tim, privasi jaringan, & larangan re-sign pihak ketiga)** | **`PASSED`** | [`CODE_SIGNING_POLICY.md`](../CODE_SIGNING_POLICY.md) tersedia di root repo, memuat pernyataan privasi jaringan standar SignPath, ruang lingkup artefak JettKit, pengecualian sidecar pihak ketiga, peran approver, dan catatan atribusi pasca-persetujuan. |
| 6 | **Build otomatis 100% dari *Trusted Build System* publik (GitHub Actions `windows-latest`)** | **`PASSED`** | `.github/workflows/ci-windows.yml` berjalan di runner publik GitHub-hosted `windows-latest`; `v1.0.0-rc.4` dipublikasikan 100% dari artefak kanonik CI Run [`#52297846695`](https://github.com/jettt017/jettKit/actions/runs/52297846695) (`4/4` jobs lulus). |
| 7 | **Pengerasan keamanan CI/CD (least-privilege, SHA-pinning, isolasi fork PR, zero secrets di PR)** | **`PASSED`** | Commit `1a20448`: `permissions: { contents: read }` top-level + seluruh 4 job, `persist-credentials: false`, **7/7** GitHub Actions di-pin ke full 40-char commit SHA, isolasi step `pull_request` tanpa env `secrets.*`, `0` script injection, `0` secrets/variables tersimpan saat ini. |
| 8 | **Bebas malware/PUP & verifikasi integritas rantai pasok (audit dependensi + SHA-256 + Defender)** | **`PASSED`** | `npm audit` (`0` vuln root & website), `cargo audit` (`0` vuln `src-tauri` & `launcher`), strict SHA-256 **15/15** sidecar (`scripts/sidecar-manifest.json`), automated compliance gate (`26/26 PASS`), dan Microsoft Defender scan gate (`MpCmdRun.exe -Scan -ScanType 3`, `0` ancaman pada CI `windows-latest`). |
| 9 | **Proteksi branch `main` (blokir deletion & force push) & Secret Scanning** | **`PASSED`** | Terverifikasi read-only via GitHub API: Ruleset aktif `#30635293` (`Protect Main Branch`, `enforcement: active`, `deletion` & `non_fast_forward` diblokir, `bypass_actors: []`), `secret_scanning: enabled`, `secret_scanning_push_protection: enabled`, `default_workflow_permissions: read`. |
| 10 | **GitHub Account 2FA (Two-Factor Authentication) maintainer** | **`OWNER CONFIRMED` / `NOT INDEPENDENTLY VERIFIED`** | Dikonfirmasi oleh pemilik akun `@jettt017`; endpoint GitHub REST API publik untuk repositori personal tidak mengekspos status 2FA akun individu sehingga tidak dapat diverifikasi otomatis dari luar. |
| 11 | **Dependency Graph & Dependabot Security Alerts (rekomendasi penguatan keamanan repo)** | **`NOT INDEPENDENTLY VERIFIED` *(Teramati `NOT ENABLED` via API)*** | Read-only GitHub API melaporkan `dependency-graph/sbom` HTTP 404 dan `vulnerability-alerts` HTTP 404. Disarankan diaktifkan pemilik di Settings → Code security (gratis untuk repo publik) guna memperkuat profil keamanan aplikasi. |
| 12 | **Kepatuhan Distribusi Publik GPLv3 *Corresponding Source* FFmpeg & Custom Minimal `yt-dlp.exe`** | **`PASSED` (`v1.0.0-rc.3` `COMPLIANT_COMPLETE` + Opsi A RC.1/RC.2 Dieksekusi)** | `v1.0.0-rc.3` terpublikasi lengkap dengan `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz` (`d2ab7d1a...`), `JettKit-ytdlp-Minimal-Source-Archive.tar.gz` (`5b0a48f1...`), CycloneDX SBOM, dan `JettKit-Third-Party-Licenses-1.0.0-rc.3.zip` (`26/26 PASS`). Aset `.exe` lama pada `v1.0.0-rc.1` & `v1.0.0-rc.2` telah ditarik (Opsi A) sambil mempertahankan tag, `.sha256`, dan catatan historis di [`docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md`](RC2_CORRESPONDING_SOURCE_OBLIGATION.md). |
| 13 | **Rilis publik dalam format target signing (`v1.0.0-rc.4` `.exe` kanonik CI tersedia; `v1.0.0` stabil belum rilis)** | **`PASSED` (Pre-release) / `BLOCKED` (Stable `v1.0.0`)** | GitHub Pre-release kanonik [`v1.0.0-rc.4`](https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.4) (`40,55 MiB`, SHA-256 `2d8bda43...`) aktif dan tersinkronisasi 100% dengan Website; `v1.0.0-rc.3` dipertahankan sebagai rollback release. Rilis stabil `v1.0.0` menunggu clean VM Win 10/11, soak test 30–60 menit, dan signing. |
| 14 | **Reputasi & adopsi komunitas (tinjauan manual SignPath Foundation)** | **`FAILED / DECLINED` *(Alasan Penolakan 28 Des 2026)*** | Data aktual `gh api` (28 Des 2026): `0` stars, `0` forks, `1` kontributor (`@jettt017`). Menjadi alasan utama penolakan awal SignPath Foundation (*Insufficient public reputation and community visibility*). Pengajuan ulang direncanakan setelah adopsi pengguna, bintang, dan visibilitas komunitas berkembang. |
| 15 | **Pengajuan formulir resmi, instalasi SignPath GitHub App & persetujuan sertifikat** | **`APPLICATION DECLINED — INSUFFICIENT PUBLIC REPUTATION AND COMMUNITY VISIBILITY`** | Aplikasi 28 Desember 2026 ditolak resmi oleh SignPath Foundation dengan izin pengajuan ulang di masa mendatang. **Tidak** mengirim ulang formulir sekarang, **tidak** menggunakan layanan berbayar, mempertahankan pipeline opsional (`scripts/sign-artifact.ps1`) dan transparansi installer unsigned. |

---

## 2. Panduan Integrasi SignPath Foundation Tahap Berikutnya (Pasca-Persetujuan)

> [!CAUTION]
> **Jangan** menambahkan kredensial nyata ke Git, **jangan** mengaktifkan klaim *"Signed by SignPath"* sebelum persetujuan resmi, dan **jangan** pernah mengeksekusi step signing pada event `pull_request` (terutama dari fork).

Setelah aplikasi disetujui oleh SignPath Foundation, ikuti urutan integrasi terverifikasi berikut berdasarkan [SignPath GitHub Actions Integration Docs](https://docs.signpath.io/):

### 2.1 Konfigurasi di Portal SignPath.io & GitHub
1. **Install SignPath GitHub App:** Pasang **SignPath GitHub App** pada repositori `jettt017/jettKit` agar SignPath dapat memverifikasi asal (*origin verification*) commit, branch, workflow, dan GitHub-hosted runner secara langsung dari API GitHub.
2. **Trusted Build System (`GitHub.com`):** Gunakan definisi *Trusted Build System* bawaan `GitHub.com` pada organisasi SignPath, lalu tautkan ke SignPath Project JettKit (`jettkit`).
3. **Konfigurasi Project & Artifact Configuration:**
   - **Project Slug:** mis. `jettkit` (menyesuaikan slug yang ditetapkan di portal SignPath).
   - **Artifact Configuration:** Konfigurasikan aturan ekstraksi/penandatanganan khusus hanya untuk executable milik JettKit (`jettkit.exe`, `JettKit-Engine.exe`, `JettKit-Setup-<version>-x64.exe`). **Kecualikan** secara eksplisit seluruh sidecar pihak ketiga (`ffmpeg.exe`, `ffprobe.exe`, `av*.dll`, `sw*.dll`, `pdfium.dll`, `yt-dlp.exe`) agar tidak pernah di-re-sign dengan sertifikat JettKit.
4. **Konfigurasi Signing Policy:**
   - **`release-signing` (Produksi / Rilis):**
     - Diizinkan **hanya** dari branch `main` atau tag rilis `v*` pada repositori `jettt017/jettKit` dan workflow `.github/workflows/ci-windows.yml` (atau workflow rilis khusus).
     - Wajib **Manual Approval Gate** oleh approver terdaftar (`Gani Abi Saputra Van Sigu` / `@jettt017`) di portal SignPath sebelum sertifikat produksi diterapkan.
   - **`test-signing` (Opsional / Validasi Alur):**
     - Menggunakan sertifikat test SignPath untuk menguji integrasi CI tanpa menerbitkan binary ber-sertifikat produksi.

### 2.2 Konfigurasi GitHub Secrets & Variables (Repo `jettt017/jettKit`)

Konfigurasikan nilai berikut **hanya** di GitHub Repository Settings → *Secrets and variables* → *Actions* (atau *Environment* khusus `release` dengan *Required Reviewers*):

| Nama | Jenis GitHub | Deskripsi | Catatan Keamanan |
| --- | --- | --- | --- |
| `SIGNPATH_API_TOKEN` | **Repository/Environment Secret** | API token milik akun SignPath dengan izin *Submitter* (bukan *Approver* jika dipisah). | Jangan pernah dicetak ke log; rotasi berkala; jangan diberikan ke job `pull_request`. |
| `SIGNPATH_ORGANIZATION_ID` | **Repository Variable** *(atau Secret)* | UUID Organisasi di portal SignPath.io. | Tidak sensitif secara kriptografis, tetapi tetap dibatasi pada job trusted-only. |
| `SIGNPATH_PROJECT_SLUG` | **Repository Variable** | Slug proyek SignPath (mis. `jettkit`). | Harus cocok persis dengan konfigurasi di SignPath.io. |
| `SIGNPATH_SIGNING_POLICY_SLUG` | **Repository Variable** | Slug kebijakan signing (mis. `release-signing`). | Memaksa aturan branch & approval gate yang benar. |

### 2.3 Alur Submission, Approval & Retrieval di GitHub Actions

Alur integrasi yang direkomendasikan pada workflow rilis trusted (`if: github.event_name != 'pull_request' && github.repository == 'jettt017/jettKit'`):

1. **Build Unsigned Artifact (Trusted Runner):**
   - Jalankan seluruh gate wajib: `npm run check:version`, `npm audit`, `cargo audit`, `scripts/fetch-sidecars.ps1` (strict SHA-256 11/11), `cargo clippy`, `cargo test`, `cargo build --release --features custom-protocol`, dan `scripts/build-hybrid-installer.ps1 -SkipAppBuild` dengan `SIGNPATH_EXTERNAL_SIGNING=true` (agar `scripts/sign-artifact.ps1` tetap menunda signing lokal).
2. **Upload Unsigned Artifact ke GitHub Actions:**
   - Unggah artefak unsigned memakai `actions/upload-artifact@<pinned-full-sha>` dan catat `steps.<id>.outputs.artifact-id`. SignPath menarik artefak langsung dari GitHub menggunakan `github-artifact-id` untuk menjamin integritas asal (*Trusted Build*).
3. **Submit Signing Request ke SignPath:**
   - Panggil action resmi `signpath/github-action-submit-signing-request@<pinned-full-commit-sha>` (wajib di-pin ke full 40-char commit SHA, bukan tag bergerak) dengan parameter:
     - `api-token: ${{ secrets.SIGNPATH_API_TOKEN }}`
     - `organization-id: ${{ vars.SIGNPATH_ORGANIZATION_ID }}`
     - `project-slug: ${{ vars.SIGNPATH_PROJECT_SLUG }}`
     - `signing-policy-slug: ${{ vars.SIGNPATH_SIGNING_POLICY_SLUG }}`
     - `github-artifact-id: ${{ steps.upload_unsigned.outputs.artifact-id }}`
     - `wait-for-completion: true`
     - `output-artifact-directory: './signed-artifacts'`
4. **Manual Approval oleh Maintainer:**
   - Maintainer menerima notifikasi permintaan signing di SignPath, memverifikasi commit SHA, log CI hijau, dan hasil scan Defender, lalu menyetujui (*Approve*) permintaan di portal SignPath.
   - Setelah disetujui, SignPath menandatangani artefak di dalam HSM (private key tidak pernah keluar dari HSM) dan mengembalikan binary tertandatangani ke `./signed-artifacts`.

### 2.4 Verifikasi Authenticode, Defender Re-Scan & Regenerasi Checksum

> [!IMPORTANT]
> Penandatanganan Authenticode **mengubah byte file PE**. Oleh karena itu, file `.sha256` dan `CI-SHA256SUMS.txt` **wajib dihitung ulang** dari binary yang sudah tertandatangani—jangan pernah menerbitkan checksum pre-signing untuk binary pasca-signing.

Setelah artefak tertandatangani kembali ke `./signed-artifacts`, jalankan 4 langkah fail-closed berikut sebelum publikasi:

1. **Verifikasi Digital Signature Authenticode (Fail-Closed):**
   ```powershell
   # Verifikasi rantai sertifikat & timestamp RFC 3161 dengan signtool.exe
   signtool.exe verify /pa /v ".\signed-artifacts\JettKit-Setup-<version>-x64.exe"
   if ($LASTEXITCODE -ne 0) { throw "Authenticode signtool verification failed." }

   # Verifikasi tambahan lewat PowerShell Get-AuthenticodeSignature
   $sig = Get-AuthenticodeSignature ".\signed-artifacts\JettKit-Setup-<version>-x64.exe"
   if ($sig.Status -ne 'Valid') {
     throw "Invalid Authenticode signature status: $($sig.Status) ($($sig.StatusMessage))"
   }
   ```
2. **Pemindaian Ulang Microsoft Defender:**
   - Jalankan `scripts/security-verify.ps1 -ScanTargets @(".\signed-artifacts\JettKit-Setup-<version>-x64.exe") -RequireDefender -SkipNpmAudit -SkipCargoAudit` untuk memastikan artefak final pasca-signing lolos `0` deteksi.
3. **Regenerasi Checksum SHA-256 Kanonis:**
   - Hitung ulang hash SHA-256 untuk artefak tertandatangani (`Get-FileHash -Algorithm SHA256`), tulis ulang `JettKit-Setup-<version>-x64.exe.sha256` dan `CI-SHA256SUMS.txt`, serta sinkronkan hash final tersebut ke `website/src/data/release.ts` dan catatan rilis GitHub.
4. **Atribusi Resmi SignPath Foundation (Hanya Setelah Aktif):**
   - Setelah sertifikat SignPath Foundation benar-benar menandatangani rilis publik, tambahkan pemberitahuan atribusi resmi yang disyaratkan SignPath pada `README.md`, `CODE_SIGNING_POLICY.md`, dan halaman unduhan:
     > *"Free code signing provided by SignPath.io, certificate by SignPath Foundation."*

---

## 3. Jalur Alternatif yang Sudah Siap (`scripts/sign-artifact.ps1`)

Selain SignPath Foundation, skrip [`scripts/sign-artifact.ps1`](../scripts/sign-artifact.ps1) mendukung:
1. **Default Aman (Saat Ini):** keluar `exit 0` (`[SIGNING SKIPPED - UNSIGNED]`) bila tidak ada secret/sertifikat.
2. **Authenticode PFX / Hardware Token (Opsional):** jika pemilik memilih sertifikat Authenticode mandiri (`JETTKIT_SIGN_PFX_BASE64` + `JETTKIT_SIGN_PFX_PASSWORD` atau thumbprint token), skrip menandatangani dengan `SHA256` + RFC 3161 timestamp lalu memverifikasi dengan `signtool verify /pa /v`.
