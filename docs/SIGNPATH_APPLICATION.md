# SignPath Foundation Application Draft — JettKit

**Prepared:** December 27, 2026  
**Target Program:** [SignPath Foundation](https://signpath.org/apply) (Free Open Source Code Signing)  
**Application Status:** **DRAFT READY FOR OWNER SUBMISSION** *(Do not claim SignPath approval until formally reviewed and accepted by SignPath Foundation.)*  
**Action Required by Owner:** Complete Field #13 (`[OWNER TO COMPLETE]` — Contact Email), review all 18 fields below, and submit manually at `https://signpath.org/apply`.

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
`[OWNER TO COMPLETE]`

### 14. Build System / CI Platform
- **Build System:** `GitHub Actions` (GitHub-hosted `windows-latest` runners only)
- **Workflow File:** `https://github.com/jettt017/jettKit/blob/main/.github/workflows/ci-windows.yml`
- **CI Security Controls:** Least-privilege `permissions: { contents: read }` at workflow and all 4 jobs, `persist-credentials: false`, full 40-character commit SHA pinning on all 7 third-party actions, strict pull-request isolation with zero secrets exposed to PR jobs, automated `npm audit` and `cargo audit` (`0` vulnerabilities), strict SHA-256 verification of all 11 bundled sidecars against `scripts/sidecar-manifest.json`, full Rust Clippy & regression test suites, and automated Microsoft Defender scanning (`MpCmdRun.exe -Scan -ScanType 3`, `0` detections).

### 15. Artifact Types & Signing Scope
- **Artifacts to be Signed:** Only official Windows x64 PE executables compiled from committed source in GitHub Actions:
  - `jettkit.exe` (Tauri v2 / Rust desktop application)
  - `JettKit-Engine.exe` (embedded NSIS installer engine)
  - `JettKit-Setup-<version>-x64.exe` (Hybrid WebView2 + NSIS Windows x64 installer)
- **Excluded Artifacts:** Third-party sidecars (`ffmpeg.exe`, `ffprobe.exe`, `av*.dll`, `sw*.dll`, `pdfium.dll`, `yt-dlp.exe`), local developer builds, and pull-request/fork builds are never signed.

### 16. Project Reputation & Adoption Evidence (Actual Verified Metrics)
> **Transparency Statement:** JettKit is a newly launched, actively developed open-source project currently in its public pre-release testing stage (`v1.0.0-rc.2`, first published December 2026). All figures below are exact, uninflated metrics retrieved directly from the GitHub API on December 27, 2026:

- **Repository Metrics (`jettt017/jettKit`):**
  - **Visibility:** Public (`created_at: 2026-12-25`)
  - **Stars:** `0`
  - **Forks:** `0`
  - **Contributors:** `1` (`@jettt017`, `56` GitHub-indexed contributions; `58` total commits on `main` prior to this application commit)
- **Public Releases & Download Counts (`gh api repos/jettt017/jettKit/releases`):**
  - **`v1.0.0-rc.2`** (Pre-release, published `2026-12-26`): `JettKit-Setup-1.0.0-rc.2-x64.exe` (`87,015,031` bytes) — **4 downloads**; `JettKit-Setup-1.0.0-rc.2-x64.exe.sha256` — **1 download**
  - **`v1.0.0-rc.1`** (Pre-release, published `2026-12-26`): `JettKit-Setup-1.0.0-rc.1-x64.exe` (`87,027,469` bytes) — **4 downloads**; `JettKit-Setup-1.0.0-rc.1-x64.exe.sha256` — **1 download**
  - **Total Verified Asset Downloads:** **8 installer downloads** (**10 total asset downloads** including `.sha256` files)
- **Verifiable Engineering & Governance Signals:**
  - **Public Green CI Runs:** 3 consecutive passing `Windows CI & Installer Build` runs on `main` (`#52123609822`, `#52126131304`, `#52128276103`), building the complete Windows x64 installer end-to-end with `0` audit vulnerabilities and `0` Defender detections.
  - **Complete Public Documentation & Policies:** Public `README.md` with architecture & screenshots, `LICENSE` (MIT), `PRIVACY.md`, `SECURITY.md`, `CODE_SIGNING_POLICY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `NOTICE`, `THIRD_PARTY_LICENSES.md`, `docs/SECURITY_AUDIT.md`, `docs/DEPENDENCY_LICENSE_AUDIT.md`, `docs/INSTALLATION.md`, `docs/TROUBLESHOOTING.md`, and `docs/ROLLBACK.md`.
  - **Live Project Website:** `https://jettkit.vercel.app/` with transparent SHA-256 verification instructions and honest unsigned pre-release disclosures.

### 17. How Did You Hear About SignPath Foundation? (Discovery Channel)
`ChatGPT by OpenAI`

### 18. Additional Notes (Security Posture, Governance & Release Readiness)
- **Repository Security:** The `main` branch is protected by an active GitHub Repository Ruleset (`Protect Main Branch`, ID `30635293`) blocking branch deletion and force pushes with zero bypass actors. GitHub Secret Scanning and Push Protection are enabled, default workflow permissions are set to `read`, and `0` secrets or binaries are committed to the repository. Maintainer GitHub 2FA is enabled (owner-confirmed).
- **Privacy & Network Guarantee:** In accordance with SignPath Foundation's transparency expectations, JettKit does not transfer any information to networked systems unless explicitly requested by the user (only when the user pastes a public media URL and clicks Analyze/Download in the Downloader module).
- **Pre-`v1.0.0` Compliance Disclosure:** JettKit is currently in `v1.0.0-rc.2` pre-release. Before publishing the final stable `v1.0.0` release, the maintainer will also complete full standalone GPLv3 Corresponding Source archiving for the bundled FFmpeg build (either via a minimal reproducible CI FFmpeg build or a full dependency source mirror) as documented in `docs/DEPENDENCY_LICENSE_AUDIT.md`.

---

## Practical Recommendations for Building Reputation Before/During Review

Because SignPath Foundation manually reviews project reputation and community trust—and JettKit currently has `0` stars, `0` forks, and `8` installer downloads—there is a realistic chance SignPath Foundation may defer approval until the project demonstrates broader organic community adoption. To strengthen the application:

1. **Publish a Clean CI-Built Stable Release (`v1.0.0` or `v1.0.0-rc.3`) After Closing GPLv3 Corresponding Source:** Ensure every public release is built canonically in GitHub Actions with verifiable SHA-256 checksums, GitHub Artifact Attestations (`actions/attest-build-provenance`), and a complete FFmpeg GPLv3 Corresponding Source archive.
2. **Enable GitHub Repository Security Features:** Turn on **Dependency Graph**, **Dependabot alerts**, and **Dependabot security updates** in GitHub Settings → *Code security* (all free for public repositories).
3. **Add a Concise GitHub Repository Description & Topics:** Currently `description` is `null` in GitHub metadata; adding a clear description and relevant topics (`tauri`, `rust`, `windows`, `ffmpeg`, `pdf`, `open-source`, `local-first`) improves discoverability and reviewer clarity.
4. **Build Organic Community Usage & Feedback:** Share JettKit authentically on developer and open-source communities (e.g., Reddit `r/opensource`, `r/rust`, `r/tauri`, Hacker News *Show HN*, Dev.to / GitHub Discussions), collect real user feedback and issue reports, and consider submitting a package manifest to **Winget** (`microsoft/winget-pkgs`) or **Scoop** once `v1.0.0` is ready.
5. **Maintain Active Commit & Release Cadence:** Consistent maintenance, transparent changelogs, and responsive issue handling demonstrate long-term stewardship to SignPath Foundation reviewers.
