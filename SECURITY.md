# Security Policy

## Supported Versions

JettKit is currently in Release Candidate stabilization for Windows 10/11 (x64):

| Version | Status | Security Updates |
| --- | --- | --- |
| `v1.0.0-rc.2` | Active Internal Release Candidate | Supported |
| `v1.0.0-rc.1` | Superseded Pre-release | Please upgrade to `v1.0.0-rc.2` |
| `< 1.0.0-rc.1` | Internal development builds | Not supported |

---

## Reporting a Vulnerability

**Please do not report security vulnerabilities through public GitHub Issues, Pull Requests, or Discussions.**

Instead, please report suspected security issues privately using **GitHub Private Vulnerability Reporting (Security Advisories)**:

- Go to **[https://github.com/jettt017/jettKit/security/advisories/new](https://github.com/jettt017/jettKit/security/advisories/new)**

Please include as much of the following information as possible to help us reproduce and assess the report quickly:

- Affected JettKit version (e.g., `v1.0.0-rc.2`) and Windows version (`x64`)
- Component affected (Rust backend IPC, `assetProtocol`, Hybrid Installer launcher, NSIS script, sidecar invocation, or website)
- Step-by-step reproduction instructions or a minimal proof of concept
- Potential security impact and any suggested remediation

### Response Timeline

Because JettKit is currently maintained by a solo open-source maintainer, target response times are:

- **Initial acknowledgement:** Within **72 hours**
- **Triage & severity assessment:** Within **7 days**
- **Remediation & coordinated disclosure:** Prioritized by severity; we will coordinate public disclosure once a verified fix is available.

---

## Security Architecture & Supply-Chain Guarantees

JettKit applies defense-in-depth across its desktop runtime, local engines, and build pipeline (detailed in [docs/SECURITY_AUDIT.md](docs/SECURITY_AUDIT.md)):

- **Zero Telemetry & Local-First Execution:** Image, Video, Audio, and PDF studios run 100% locally with zero network activity. Network access occurs only when explicitly triggered by the user in the **Downloader** module (`yt-dlp` with `--ignore-config` and `--no-cookies-from-browser`).
- **No Shell Execution of User Arguments:** External sidecars (`ffmpeg.exe`, `ffprobe.exe`, `yt-dlp.exe`) are spawned directly via `std::process::Command::new` with validated argument vectors, never via `cmd /C`.
- **Per-File `assetProtocol` Authorization:** Media preview access is scoped strictly via per-file `allow_file(...)` grants for user-selected inputs, job outputs, and history entries — without recursive directory grants.
- **Hardened Hybrid Installer:** The WebView2 installer UI runs unelevated (`asInvoker`) with embedded offline HTML (`0` remote URLs, strict CSP), verifies the embedded NSIS engine via fail-closed SHA-256 (`payload.sha256`), and requests UAC elevation only when installing per-machine.
- **Pinned Sidecar Provenance & Automated CI Scanning:** `0` external binaries are committed to Git. All 11 bundled sidecar files are pinned by SHA-256 in `scripts/sidecar-manifest.json` and verified by `scripts/security-verify.ps1` (`npm run check:security`) alongside `npm audit`, `cargo audit`, and Microsoft Defender scanning in `.github/workflows/ci-windows.yml`.

---

## Code Signing & Verification

For details on artifact integrity, Authenticode signing scope, and our current unsigned RC status, please read [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) and [docs/INSTALLATION.md](docs/INSTALLATION.md).
