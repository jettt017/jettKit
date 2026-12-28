<div align="center">

<img src="src-tauri/icons/128x128.png" alt="JettKit Icon" width="96" height="96" />

# JettKit

**One app. Every tool.**

A fast, local-first, privacy-focused desktop media & document utility for **Windows 10/11 (x64)** — built with **React 19, TypeScript, Tauri v2, and Rust**.

[![Version](https://img.shields.io/badge/version-v1.0.0--rc.4-blue?style=flat-square)](version.json)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6?style=flat-square&logo=windows)](docs/INSTALLATION.md)
[![Windows CI](https://img.shields.io/github/actions/workflow/status/jettt017/jettKit/ci-windows.yml?branch=main&label=Windows%20CI&style=flat-square)](https://github.com/jettt017/jettKit/actions/workflows/ci-windows.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](LICENSE)

</div>

---

> [!NOTE]
> **Release Status (`v1.0.0-rc.4` — Published GitHub Pre-release, CI-Only Canonical, Unsigned):** JettKit has not yet published a final `v1.0.0` stable release. The canonical GitHub Pre-release installer ([`v1.0.0-rc.4`](https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.4), CI Run [`#52297846695`](https://github.com/jettt017/jettKit/actions/runs/52297846695), `40.55 MiB`, SHA-256 `2d8bda439578eeef5faaf7f53374d3cd9a5bb3f225de1d238ab66537d6ca7fb4`) ships with JettKit's self-built Custom Minimal FFmpeg 7.1.3 & Custom Minimal yt-dlp 2026.12.12 plus full corresponding source archives and CycloneDX SBOM, and is currently **unsigned** (Windows SmartScreen may display a warning until Authenticode code signing is enabled before `v1.0.0`). See the [Public Testing Guide](docs/PUBLIC_TESTING_GUIDE.md) or [report an issue](https://github.com/jettt017/jettKit/issues/new/choose). Original JettKit source code is licensed under the **[MIT License](LICENSE)** (see [docs/OPEN_SOURCE_GOVERNANCE.md](docs/OPEN_SOURCE_GOVERNANCE.md)).

---

## Why JettKit?

Everyday media and PDF tasks shouldn't require uploading private files to shady web converters, paying recurring subscriptions, or juggling a dozen CLI flags. **JettKit** brings image optimization, video/audio processing, PDF manipulation, and on-demand media downloading into one cohesive native Windows desktop application:

- **100% Local-First Processing** — Image, Video, Audio, and PDF operations execute entirely on your machine. Your files never leave your device.
- **Free & Open Source by Principle** — No ads, no subscriptions, no paywalls, no artificial usage limits, no mandatory accounts, and no watermarks.
- **Safe by Construction** — Original files are never overwritten (collision-safe atomic output), outputs are validated before commit, and cancelled jobs terminate child process trees cleanly with zero orphaned processes or leftover temp files.
- **Bundled-First Reliability** — The Windows installer bundles pinned, SHA-256-verified local engines (`FFmpeg`, `FFprobe`, `PDFium`, `yt-dlp`) so everything works out of the box without requiring global `PATH` setup or Microsoft Office.

---

## Feature Overview (`v1.0.0-rc.4`)

| Module | Verified Capabilities | Local Engine |
| --- | --- | --- |
| **Image Studio** | Convert & compress **WebP**, **JPEG** (with alpha flattening), and **PNG** (lossless); resize with aspect-ratio preservation; real-time Rust preview cache (Original vs. Preview, zoom, split comparison); batch processing | Rust `image` + `webp` |
| **Video Studio** | Target-MB compression, convert (**H.264, H.265, VP9**), trim, multi-file merge (automatic stream copy vs. re-encode for mismatched streams), extract audio, GPU acceleration (`NVENC` / `QSV` / `AMF`) with automatic CPU fallback, native playback | Bundled **FFmpeg & FFprobe** |
| **Audio Studio** | Convert (**MP3, WAV, FLAC, M4A, OGG**), bitrate compression, duration-validated trim, multi-file merge, sample-rate & channel configuration, loudness normalization, native playback | Bundled **FFmpeg & FFprobe** |
| **PDF Studio** | Merge, Split (page ranges & per-page), drag-and-drop & keyboard Reorder, lossless Rotate (`90°/180°/270°`), Images → PDF, PDF → Images (`PNG/JPEG/WebP` at `72/150/300` DPI), 3-tier Compression (*Low / Balanced / High*) preserving selectable text, virtualized lazy thumbnails & zoom | Rust `lopdf` + Bundled **PDFium** |
| **Downloader** | On-demand URL analysis (shows only actually available streams), download **MP4 (H.264+AAC)** & audio (**MP3/M4A/Opus**), custom filename & output folder, real-time speed/progress/ETA, HTTP `Range` resume on transient network errors, direct handoff to Video/Audio Studio | Bundled **yt-dlp** + **FFmpeg** |
| **Queue & History** | Persistent SQLite job queue (`jettkit.db`), configurable heavy-task concurrency (`1–2`), clean Win32 process-tree cancellation (`0` orphan processes), automatic crash recovery (`interrupted` state with safe retry) | Rust **Tokio** + **SQLite** (`rusqlite`) |
| **Settings & Accessibility** | Light & Dark themes, *Reduced Motion*, *Transparency Mode* (`System` / `Full` / `Reduced`), *Hardware Acceleration* (`Auto` / `CPU Only`), full keyboard navigation (`Ctrl+K` Command Palette), WCAG AA contrast, Close Guard when jobs are active | React 19 + Tauri v2 |

---

## Screenshots

### Desktop Interface Previews *(Design & Studio Views)*

| Home Dashboard | Image Studio |
| :---: | :---: |
| ![JettKit Home](refrensi/JettKit-Home.png) | ![JettKit Image Studio](refrensi/studios/Image.png) |

| Video Studio | PDF Studio |
| :---: | :---: |
| ![JettKit Video Studio](refrensi/studios/Video.png) | ![JettKit PDF Studio](refrensi/studios/PDF.png) |

### Windows Hybrid Installer *(Captured from `v1.0.0` Hybrid WebView2 + NSIS Installer)*

| Welcome Screen | Destination & Options |
| :---: | :---: |
| ![Installer Welcome](docs/workflows/screenshots/installer-01-welcome.png) | ![Installer Options](docs/workflows/screenshots/installer-02-destination-options.png) |

---

## Architecture

JettKit separates presentation, job orchestration, and native media execution cleanly across a typed Tauri v2 IPC boundary:

```mermaid
flowchart LR
    UI["React 19 + TypeScript UI\n(Tailwind CSS v4 · WebView2)"]
    Adapter["Service Adapter Layer\n(tauriAdapter.ts / demoAdapter.ts)"]
    IPC["Tauri v2 Typed IPC\n& Per-File assetProtocol"]
    Queue["Rust JobManager\n(Tokio Queue · SQLite jettkit.db\nWin32 Process Registry)"]

    subgraph Native["In-Process Rust Engines"]
        Img["Image Engine\n(image + webp)"]
        PdfRust["PDF Structure Engine\n(lopdf)"]
        Pdfium["Lazy PDFium Render\n(pdfium.dll · LRU Cache)"]
    end

    subgraph Sidecars["Isolated Child Processes (No Shell)"]
        FF["FFmpeg / FFprobe\n(Video & Audio)"]
        YTDLP["yt-dlp\n(User-Triggered URLs Only)"]
    end

    UI --> Adapter --> IPC --> Queue
    Queue --> Img
    Queue --> PdfRust
    Queue --> Pdfium
    Queue --> FF
    Queue --> YTDLP
```

### Key Technical Highlights

- **Dual-Adapter Frontend:** `src/services/demoAdapter.ts` enables rapid browser UI inspection (`npm run dev`), strictly separated from `src/services/tauriAdapter.ts` used in desktop builds.
- **Bundled-First Sidecar Resolution:** Engines resolve bundled binaries under `<install_dir>\bin\` before falling back to system `PATH`, ensuring zero-dependency reliability on clean Windows installations.
- **Hybrid Windows Installer (`installer/hybrid/`):** An unelevated (`asInvoker`) Rust + WebView2 offline UI embeds `JettKit-Engine.exe` (NSIS v3.10), verifies its SHA-256 (`payload.sha256`) fail-closed before extraction, requests UAC elevation only for per-machine installs, and falls back to native NSIS UI if WebView2 is absent.
- **Single Source of Truth Versioning:** `version.json` drives `package.json`, `Cargo.toml`, `tauri.conf.json`, PE `FileVersionInfo`, NSIS metadata, installer UI, and Settings About — automatically enforced by `npm run check:version`.

---

## Installation & System Requirements

### System Requirements

- **OS:** Windows 10 (64-bit, version 1903+) or Windows 11 (64-bit)
- **Architecture:** `x64` (`x86_64`)
- **UI Runtime:** Microsoft Edge WebView2 Evergreen Runtime *(pre-installed on Windows 11 and most Windows 10 systems; the installer falls back to native NSIS UI if absent)*
- **Disk Space:** `~235 MiB` for the application and bundled sidecars, plus free space for your output files
- **Internet:** **Not required** for Image, Video, Audio, or PDF studios. Required only when explicitly using the **Downloader** module.

### Installing & Verifying (`v1.0.0-rc.2`)

1. Obtain `JettKit-Setup-1.0.0-rc.2-x64.exe` from the official release channel (or build from source below).
2. Verify the installer's SHA-256 checksum before running:
   ```powershell
   Get-FileHash .\JettKit-Setup-1.0.0-rc.2-x64.exe -Algorithm SHA256
   ```
3. Run the installer. Because RC builds are currently **unsigned**, Windows Defender SmartScreen may prompt before execution — see [docs/INSTALLATION.md](docs/INSTALLATION.md) and [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) for verification details.

---

## Development Guide

### Prerequisites (Windows x64)

- **Node.js 20+** & **npm**
- **Rust toolchain** (`rustup`, `cargo`, `clippy`)
- **Visual Studio Build Tools** (Desktop development with C++ / MSVC) & **Windows 10/11 SDK**
- **NSIS 3.10+** *(optional — only needed to package the Windows installer)*

### Quick Start

```powershell
# 1. Install frontend dependencies
npm install

# 2. Launch browser UI preview (demo adapter — no native file execution)
npm run dev

# 3. Typecheck and build frontend
npm run build

# 4. Run Rust test suites & Clippy lints
cargo test --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path installer/hybrid/launcher/Cargo.toml
cargo clippy --all-targets --manifest-path src-tauri/Cargo.toml

# 5. Validate Single Source of Truth version & release metadata consistency
npm run check:version
npm run check:release-metadata
```

### Preparing Sidecars & Building the Windows Installer

External binaries (`ffmpeg.exe`, `ffprobe.exe`, `av*.dll`, `sw*.dll`, `pdfium.dll`, `yt-dlp.exe`) and compiled `.exe` installers are intentionally excluded from Git (`.gitignore`).

```powershell
# 1. Fetch & verify all 11 pinned sidecars against scripts/sidecar-manifest.json
powershell -ExecutionPolicy Bypass -File scripts/fetch-sidecars.ps1

# 2. Run provenance & security verification gate
npm run check:security

# 3. Build the Windows x64 Hybrid Installer (requires NSIS)
powershell -ExecutionPolicy Bypass -File scripts/build-hybrid-installer.ps1
```

---

## Security & Privacy

- **Zero Telemetry & Zero Account:** No analytics, crash reporting, tracking beacons, or cloud uploads.
- **Per-File `assetProtocol` Authorization:** Native media previews grant read access strictly per selected/output/history file (`allow_file`), never recursively across drives.
- **No Shell Execution of User Input:** Sidecars are invoked directly via `std::process::Command::new` with validated argument arrays. `yt-dlp` runs with `--ignore-config` and `--no-cookies-from-browser`.
- **Verifiable Supply Chain:** `0` binaries and `0` credentials in Git; `.github/workflows/ci-windows.yml` runs `npm audit`, `cargo audit`, strict 11/11 sidecar SHA-256 verification, `cargo clippy`, `cargo test`, and Microsoft Defender scanning on every CI run.

Read more in [PRIVACY.md](PRIVACY.md), [SECURITY.md](SECURITY.md), [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md), and [docs/SECURITY_AUDIT.md](docs/SECURITY_AUDIT.md).

---

## Open-Source Principles & Licensing

JettKit is permanently committed to being **Free & Open Source** (Decision `D011`):
- No monetization paywalls, freemium tiers, subscriptions, or payment gateways
- No ads, no watermarks, no artificial usage limits, and no mandatory accounts

### Licensing Status

- **Original JettKit Source Code:** Copyright (c) 2026 Gani Abi Saputra Van Sigu. Licensed under the **[MIT License](LICENSE)** — see full dependency and legal compliance audit at [docs/OPEN_SOURCE_GOVERNANCE.md](docs/OPEN_SOURCE_GOVERNANCE.md).
- **Third-Party Bundled Components:** Bundled installer binaries remain under their respective licenses — notably **FFmpeg & FFprobe** under **GNU GPL v3.0** (`licenses/LICENSE.GPLv3`, invoked strictly as separate child processes), **PDFium** under **Apache-2.0 / BSD-3-Clause**, **yt-dlp** under **The Unlicense**, and **NSIS** under **zlib/libpng**. See [NOTICE](NOTICE) and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) for complete attributions and SHA-256 checksums.

---

## Documentation

| Document | Purpose |
| --- | --- |
| [docs/INSTALLATION.md](docs/INSTALLATION.md) | Installation steps, SHA-256 verification, and SmartScreen guidance |
| [PRIVACY.md](PRIVACY.md) | Local-first privacy guarantees and local storage paths |
| [SECURITY.md](SECURITY.md) | Supported versions and private vulnerability reporting |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) | Code signing governance, privacy statement, and build integrity |
| [docs/OPEN_SOURCE_GOVERNANCE.md](docs/OPEN_SOURCE_GOVERNANCE.md) | Full dependency license audit, MIT vs. GPLv3 boundary, and governance |
| [docs/SIGNPATH_READINESS.md](docs/SIGNPATH_READINESS.md) | Honest readiness checklist for SignPath Foundation code signing |
| [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) | Bundled sidecar attributions, SHA-256 manifests, and crate licenses |
| [CONTRIBUTING.md](CONTRIBUTING.md) & [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Contribution workflow and community standards |
| [KNOWN_ISSUES.md](KNOWN_ISSUES.md) & [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) | Known limitations and troubleshooting steps |
| [docs/ROLLBACK.md](docs/ROLLBACK.md) & [CHANGELOG.md](CHANGELOG.md) | Recovery procedure and release history |

---

## Acknowledgements

JettKit stands on the shoulders of outstanding open-source projects:

- **[Tauri](https://tauri.app/)** & **[Rust](https://www.rust-lang.org/)** — Lightweight, memory-safe native desktop foundation
- **[React](https://react.dev/)**, **[Vite](https://vite.dev/)**, **[Tailwind CSS](https://tailwindcss.com/)**, & **[Lucide](https://lucide.dev/)** — Responsive UI & design system
- **[FFmpeg](https://ffmpeg.org/)** & **[BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds)** — Industry-standard local video & audio processing
- **[PDFium](https://pdfium.googlesource.com/pdfium/)** & **[bblanchon/pdfium-binaries](https://github.com/bblanchon/pdfium-binaries)** + **[lopdf](https://github.com/J-F-Liu/lopdf)** — Local PDF rendering and lossless manipulation
- **[yt-dlp](https://github.com/yt-dlp/yt-dlp)** — Community-maintained media extractor
- **[NSIS](https://nsis.sourceforge.io/)** — Reliable Windows packaging engine
