# SignPath Foundation Application Draft — JettKit

**Prepared:** December 28, 2026 (Updated for `v1.0.0-rc.3` · Phase 7.10 Stage 4)  
**Target Program:** [SignPath Foundation](https://signpath.org/apply) (Free Open Source Code Signing)  
**Application Status:** **`APPLICATION DECLINED — INSUFFICIENT PUBLIC REPUTATION AND COMMUNITY VISIBILITY`** *(Official response received from SignPath Foundation on December 28, 2026. SignPath permits re-application once the project achieves broader public recognition and community visibility.)*  
**Re-application Policy & Plan:** Do **not** resubmit immediately and do **not** adopt paid code-signing services. Keep JettKit's optional signing pipeline (`scripts/sign-artifact.ps1`) and transparent unsigned-installer SHA-256 verification intact; plan a future re-application to SignPath Foundation once organic GitHub stars, community adoption, releases, and public visibility grow sufficiently.

---

## Application Form Fields (18 Fields)

### 1. Project Name
`JettKit`

### 2. Project Summary / Description
JettKit is a free, open-source, local-first Windows (x64) desktop utility for everyday media and document processing, built with React 19, TypeScript, Tauri v2, and Rust. It unifies five core local studios in a single native application: **Image Studio** (WebP/JPEG/PNG conversion, compression, resize, live preview), **Video Studio** (target-MB compression, H.264/H.265/VP9 conversion, trim, merge, audio extraction, GPU/CPU acceleration), **Audio Studio** (MP3/WAV/FLAC/M4A/OGG conversion, bitrate compression, trim, merge, loudness normalization), **PDF Studio** (merge, split, reorder, lossless rotate, images-to-PDF, PDF-to-images, 3-tier compression preserving selectable text), and an on-demand **Downloader** (`yt-dlp` for user-initiated public URLs only, with `--ignore-config` and `--no-cookies-from-browser`). JettKit has zero telemetry, zero ads, zero accounts, and zero cloud uploads.

### 3. Source Code Repository URL
`https://github.com/jettt017/jettKit`

### 4. Homepage / Project Website URL
`https://jettkit.vercel.app/`

### 5. Download Page URL
`https://github.com/jettt017/jettKit/releases`

### 6. Privacy Policy URL
`https://github.com/jettt017/jettKit/blob/main/PRIVACY.md`

### 7. Code Signing Policy URL
`https://github.com/jettt017/jettKit/blob/main/CODE_SIGNING_POLICY.md`

### 8. Open Source License
- **License Name:** MIT License (OSI-approved)
- **License URL:** `https://github.com/jettt017/jettKit/blob/main/LICENSE`
- **No Commercial Dual-Licensing / No Proprietary Code:** Confirmed. JettKit is strictly Free & Open Source with no commercial edition, paywall, subscription, or proprietary modules.
- **Third-Party Sidecar Transparency Note:** The Windows installer bundles pinned, SHA-256-verified open-source third-party executables invoked strictly as separate child processes (`FFmpeg`/`FFprobe` under GNU GPL-3.0-only, `PDFium` under Apache-2.0 AND BSD-3-Clause, and `yt-dlp` under The Unlicense). Third-party binaries will **never** be re-signed with JettKit's/SignPath's certificate. Full dependency and license audit: `https://github.com/jettt017/jettKit/blob/main/docs/DEPENDENCY_LICENSE_AUDIT.md`.

### 9. Wikipedia Page
`Not applicable`

### 10. Maintainer / Applicant Name
`Gani Abi Saputra Van Sigu` (GitHub: `@jettt017`, `https://github.com/jettt017`)

### 11. Maintainer Type
`Individual / Independent Developer`

### 12. Company / Organization
`Independent personal project`

### 13. Contact Email
`[Submitted privately by owner on December 28, 2026 — omitted from public Git repository for privacy]`

### 14. Build System / CI Platform
- **Build System:** `GitHub Actions` (GitHub-hosted `windows-latest` runners only)
- **Workflow File:** `https://github.com/jettt017/jettKit/blob/main/.github/workflows/ci-windows.yml`
- **CI Security Controls:** Least-privilege `permissions: { contents: read }` at workflow and all 4 jobs, `persist-credentials: false`, full 40-character commit SHA pinning on all 7 third-party actions, strict pull-request isolation with zero secrets exposed to PR jobs, automated `npm audit` and `cargo audit` (`0` vulnerabilities), strict SHA-256 verification of all 15 bundled sidecars against `scripts/sidecar-manifest.json` (Custom Minimal FFmpeg 7.1.3 + Custom Minimal yt-dlp 2026.12.12 + PDFium chromium/8230), automated fail-closed release compliance gate (`26/26 PASS`), full Rust Clippy & regression test suites, and automated Microsoft Defender scanning (`MpCmdRun.exe -Scan -ScanType 3`, `0` detections).

### 15. Artifact Types & Signing Scope
- **Artifacts to be Signed:** Only official Windows x64 PE executables compiled from committed source in GitHub Actions:
  - `jettkit.exe` (Tauri v2 / Rust desktop application)
  - `JettKit-Engine.exe` (embedded NSIS installer engine)
  - `JettKit-Setup-<version>-x64.exe` (Hybrid WebView2 + NSIS Windows x64 installer)
- **Excluded Artifacts:** Third-party sidecars (`ffmpeg.exe`, `ffprobe.exe`, `av*.dll`, `sw*.dll`, `pdfium.dll`, `yt-dlp.exe`), local developer builds, and pull-request/fork builds are never signed.

### 16. Project Reputation & Adoption Evidence (Actual Verified Metrics)
> **Transparency Statement:** JettKit is a newly launched, actively developed open-source project currently in its public pre-release testing stage (`v1.0.0-rc.3`, published December 28, 2026). All figures below are exact, uninflated metrics retrieved directly from the GitHub API on December 28, 2026:

- **Repository Metrics (`jettt017/jettKit`):**
  - **Visibility:** Public (`created_at: 2026-12-25`)
  - **Stars:** `0`
  - **Forks:** `0`
  - **Contributors:** `1` (`@jettt017`; `90+` total commits on `main`)
- **Public Releases & Download Counts (`gh api repos/jettt017/jettKit/releases`):**
  - **`v1.0.0-rc.3`** (Pre-release, published `2026-12-28`, CI-only canonical Run `#52254617350`): `JettKit-Setup-1.0.0-rc.3-x64.exe` (`42,335,821` bytes / `40.37 MiB`, SHA-256 `0db47e8655932b02c6c243da47b0a2abe835728bbd7ab12436e3087d91cd3e77`) accompanied by `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz`, `JettKit-ytdlp-Minimal-Source-Archive.tar.gz`, `JettKit-ytdlp-Minimal-1.0.0-rc.3-sbom.cdx.json`, `JettKit-Third-Party-Licenses-1.0.0-rc.3.zip`, and `SHA256SUMS.txt`.
  - **`v1.0.0-rc.2` & `v1.0.0-rc.1`** (Historical pre-releases, published `2026-12-26`): Legacy `.exe` installer assets (previously `8` combined installer downloads: `4` RC.1 + `4` RC.2) were withdrawn under Option A historical remediation once `v1.0.0-rc.3` was published, while preserving tags, `.sha256` records, and release notes with *Superseded* notices.
- **Verifiable Engineering & Governance Signals:**
  - **Public Green CI Runs:** Passing `Windows CI & Installer Build` runs on `main` including canonical RC.3 build Run `#52254617350` (`4/4` jobs passed, `0` audit vulnerabilities, `0` Defender detections, `15/15` pinned sidecar SHA-256).
  - **Self-Built Minimal Sidecars & Compliance:** Self-built Custom Minimal FFmpeg 7.1.3 (Run `#52218307406`, `COMPLIANT_COMPLETE`) and byte-for-byte reproducible Custom Minimal `yt-dlp.exe` 2026.12.12 (Run `#52242861600`, OpenSSL 3.5.9 Apache-2.0, zero `mutagen`, CycloneDX SBOM).
  - **Complete Public Documentation & Policies:** Public `README.md` with architecture & screenshots, `LICENSE` (MIT), `PRIVACY.md`, `SECURITY.md`, `CODE_SIGNING_POLICY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `NOTICE`, `THIRD_PARTY_LICENSES.md`, `docs/SECURITY_AUDIT.md`, `docs/DEPENDENCY_LICENSE_AUDIT.md`, `docs/PHASE_7_8_FINAL_AUDIT.md`, `docs/INSTALLATION.md`, `docs/TROUBLESHOOTING.md`, and `docs/ROLLBACK.md`.
  - **Live Project Website:** `https://jettkit.vercel.app/` with interactive client-side Web Worker SHA-256 verification against `v1.0.0-rc.3` and honest unsigned pre-release disclosures.

### 17. How Did You Hear About SignPath Foundation? (Discovery Channel)
`ChatGPT by OpenAI`

### 18. Additional Notes (Security Posture, Governance & Release Readiness)
- **Repository Security:** The `main` branch is protected by an active GitHub Repository Ruleset (`Protect Main Branch`, ID `30635293`) blocking branch deletion and force pushes with zero bypass actors. GitHub Secret Scanning and Push Protection are enabled, default workflow permissions are set to `read`, and `0` secrets or binaries are committed to the repository. Maintainer GitHub 2FA is enabled (owner-confirmed).
- **Privacy & Network Guarantee:** In accordance with SignPath Foundation's transparency expectations, JettKit does not transfer any information to networked systems unless explicitly requested by the user (only when the user pastes a public media URL and clicks Analyze/Download in the Downloader module).
- **Pre-`v1.0.0` Compliance Disclosure:** JettKit is currently in `v1.0.0-rc.3` pre-release. Full GPLv3 Corresponding Source archiving for FFmpeg 7.1.3 and full source + CycloneDX SBOM archiving for Custom Minimal `yt-dlp.exe` 2026.12.12 are now **complete and published** directly on `v1.0.0-rc.3`, and legacy RC.1/RC.2 `.exe` assets have been withdrawn (Option A). Before promoting to stable `v1.0.0`, the maintainer will complete clean Windows 10/11 VM testing, 30–60 minute soak testing, and Authenticode code signing.

---

## Practical Recommendations for Building Reputation Before/During Review

Because SignPath Foundation manually reviews project reputation and community trust—and JettKit currently has `0` stars, `0` forks, and `8` installer downloads—there is a realistic chance SignPath Foundation may defer approval until the project demonstrates broader organic community adoption. To strengthen the application:

1. **Publish a Clean CI-Built Stable Release (`v1.0.0` or `v1.0.0-rc.3`) After Closing GPLv3 Corresponding Source:** Ensure every public release is built canonically in GitHub Actions with verifiable SHA-256 checksums, GitHub Artifact Attestations (`actions/attest-build-provenance`), and a complete FFmpeg GPLv3 Corresponding Source archive.
2. **Enable GitHub Repository Security Features:** Turn on **Dependency Graph**, **Dependabot alerts**, and **Dependabot security updates** in GitHub Settings → *Code security* (all free for public repositories).
3. **Add a Concise GitHub Repository Description & Topics:** Currently `description` is `null` in GitHub metadata; adding a clear description and relevant topics (`tauri`, `rust`, `windows`, `ffmpeg`, `pdf`, `open-source`, `local-first`) improves discoverability and reviewer clarity.
4. **Build Organic Community Usage & Feedback:** Share JettKit authentically on developer and open-source communities (e.g., Reddit `r/opensource`, `r/rust`, `r/tauri`, Hacker News *Show HN*, Dev.to / GitHub Discussions), collect real user feedback and issue reports, and consider submitting a package manifest to **Winget** (`microsoft/winget-pkgs`) or **Scoop** once `v1.0.0` is ready.
5. **Maintain Active Commit & Release Cadence:** Consistent maintenance, transparent changelogs, and responsive issue handling demonstrate long-term stewardship to SignPath Foundation reviewers.
