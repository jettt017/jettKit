# Code Signing Policy

**Project:** JettKit (`https://github.com/jettt017/jettKit`)  
**Maintainer:** Gani Abi Saputra Van Sigu (`@jettt017`)  
**Effective Scope:** Windows x64 Release Builds  
**Current Signing Status:** **UNSIGNED (Pre-release / Internal Release Candidate `v1.0.0-rc.2`)** — JettKit is **not yet enrolled** in SignPath Foundation and does **not** currently ship Authenticode-signed binaries. This policy defines the governance, privacy, build-integrity, and operational signing rules that apply once code signing is enabled.

---

## 1. Privacy & Network Behavior Statement

**This program will not transfer any information to other networked systems unless specifically requested by the user.**

Specifically:
- **Image Studio, Video Studio, Audio Studio, and PDF Studio** execute 100% locally on the user's device and make zero network requests.
- **No telemetry, analytics, crash reporting, ads, account logins, or background update pings** exist in JettKit.
- **Explicit User-Requested Network Activity (Downloader Module):** Network connections are initiated **only** when the user explicitly pastes a supported public media URL (HTTPS allowlist: YouTube, TikTok, public Instagram) and clicks **Analyze** or **Download** in the Downloader module. In that case, `yt-dlp` connects directly to the user-requested media host with `--ignore-config` and `--no-cookies-from-browser` (no browser cookies are read, no DRM is bypassed, and no credentials are exfiltrated).

See [PRIVACY.md](PRIVACY.md) for the complete local-first privacy policy.

---

## 2. Scope of Signed Artifacts (When Enabled)

Once Authenticode code signing is activated (via SignPath Foundation or a dedicated Authenticode certificate), **only** official release artifacts built from this repository's public CI/CD pipeline (`.github/workflows/ci-windows.yml`) on trusted branches/tags (`main` / release tags in `jettt017/jettKit`) will be signed:

1. `jettkit.exe` — Main JettKit desktop application executable (Rust / Tauri v2).
2. `JettKit-Engine.exe` — Embedded NSIS installer engine executable (when signed prior to packaging).
3. `jettkit-setup-launcher.exe` / `JettKit-Setup-<version>-x64.exe` — Official Windows x64 Hybrid Installer executable.

**Excluded from JettKit signing:**
- Third-party bundled sidecar binaries (`ffmpeg.exe`, `ffprobe.exe`, `av*.dll`, `sw*.dll`, `pdfium.dll`, `yt-dlp.exe`) are **never** re-signed with JettKit's certificate; their authenticity is verified exclusively against pinned upstream SHA-256 checksums in `scripts/sidecar-manifest.json`.
- Unofficial local developer builds, pull-request preview builds (especially from forks), and third-party forks are **never** signed.

---

## 3. Team Roles & Approval Process

| Role | Member | Responsibility |
| --- | --- | --- |
| **Project Owner / Maintainer / Approver** | Gani Abi Saputra Van Sigu (`@jettt017`) | Reviews source changes, verifies green CI builds, verifies SHA-256 provenance and security scans, and manually approves release signing requests. |
| **Build System (Author / Submitter)** | GitHub Actions (`windows-latest` GitHub-hosted runner) | Compiles artifacts exclusively from committed Git revisions in `.github/workflows/ci-windows.yml` after passing all automated checks. |

- **No local signing with production secrets:** Production signing keys/tokens must never be stored in the Git repository or on unverified local machines.
- **HSM-backed signing:** When using SignPath Foundation, private signing keys remain exclusively within SignPath's Hardware Security Module (HSM).
- **Manual approval gate:** Every public release signing request requires explicit maintainer review and approval before release publication.
- **Account & repository security:** Maintainer GitHub accounts with signing or release approval privileges enforce Two-Factor Authentication (2FA). The `main` branch is protected by an active GitHub Repository Ruleset (`Protect Main Branch`, blocking deletions and force pushes), with Secret Scanning and Push Protection enabled.

---

## 4. Build Integrity & Supply-Chain Requirements

Every candidate binary eligible for code signing must pass all automated gates in `.github/workflows/ci-windows.yml`:

1. **Single Source of Truth version check:** `npm run check:version` (`version.json` synchronized across manifests, PE `FileVersionInfo`, NSIS, and UI).
2. **Dependency vulnerability audits:** `npm audit` (root & `website/`) and `cargo audit` (`src-tauri` & `installer/hybrid/launcher`) with `0` unpatched vulnerabilities.
3. **Hardened CI execution:** Least-privilege `permissions: { contents: read }`, `persist-credentials: false`, full 40-char commit SHA pinning for all third-party GitHub Actions, and strict isolation of `pull_request` jobs from signing secrets.
4. **Pinned sidecar provenance gate:** `scripts/fetch-sidecars.ps1` + `scripts/security-verify.ps1 -RequireSidecars` verifying exact SHA-256 hashes for all 11 bundled sidecars against `scripts/sidecar-manifest.json` (`0` binaries committed in Git).
5. **Build, lint, and test gates:** `npm run typecheck`, `npm run build`, `cargo clippy --all-targets`, and `cargo test` (`src-tauri` + `installer/hybrid/launcher`).
6. **Malware scanning:** Microsoft Defender scan (`MpCmdRun.exe -Scan -ScanType 3`, `-RequireDefender`) on compiled executables with `0` detections.
7. **Post-signing verification & checksum regeneration:** Once signing is enabled, signed binaries must pass `signtool verify /pa /v` and `Get-AuthenticodeSignature` (`Status == Valid`), undergo a post-signing Defender scan, and have their `.sha256` / `CI-SHA256SUMS.txt` manifests regenerated from the final signed bytes before publication.

See [docs/SIGNPATH_READINESS.md](docs/SIGNPATH_READINESS.md) for the complete technical integration procedure (required GitHub secrets/variables, SignPath project & policy setup, trusted build submission, retrieval, verification, and checksum regeneration).

---

## 5. Verification & Incident Response

- **Current Pre-release Verification (`v1.0.0-rc.2`):** Because `v1.0.0-rc.2` is currently **unsigned**, users must verify the installer's SHA-256 checksum as documented in [docs/INSTALLATION.md](docs/INSTALLATION.md).
- **Post-Signing Verification:** Once signed releases are published, users will be able to verify both the Authenticode digital signature (`Get-AuthenticodeSignature`) and the regenerated SHA-256 checksum published alongside the release.
- **Suspected Compromise:** If a signing credential, CI workflow, or signed artifact is ever suspected of compromise, report it immediately via [SECURITY.md](SECURITY.md) so the release can be withdrawn and signing credentials/certificates revoked promptly.

---

## 6. Acknowledgements (Planned)

JettKit has adopted the OSI-approved [MIT License](LICENSE) and intends to apply for free open-source code signing through **SignPath Foundation** once the maintainer completes submission and external review (tracked in [docs/SIGNPATH_READINESS.md](docs/SIGNPATH_READINESS.md) and [docs/SIGNPATH_APPLICATION.md](docs/SIGNPATH_APPLICATION.md)). No SignPath endorsement or active signing service is claimed prior to formal approval. Once approved and actively signing public releases, JettKit will publish the required attribution: *"Free code signing provided by SignPath.io, certificate by SignPath Foundation."*
