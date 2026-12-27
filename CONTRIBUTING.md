# Contributing to JettKit

Thank you for your interest in contributing to **JettKit**! JettKit is a **Free and Open Source**, local-first desktop utility for Windows 10/11 (x64) built with React, TypeScript, Tauri v2, and Rust.

By participating in this project, you agree to abide by our [Code of Conduct](CODE_OF_CONDUCT.md).

---

## Core Project Principles

Before opening an issue or pull request, please keep JettKit's non-negotiable principles in mind:

- **100% Local-First & Privacy-Focused:** Media and PDF processing must run locally on the user's machine. Do not introduce telemetry, analytics, mandatory accounts, cloud uploads, ads, watermarks, or artificial usage limits.
- **No Unverified Binaries or Secrets in Git:** External sidecar binaries (`ffmpeg.exe`, `ffprobe.exe`, `av*.dll`, `sw*.dll`, `pdfium.dll`, `yt-dlp.exe`), compiled installers, certificates, and credentials must **never** be committed to Git.
- **Data Safety First:** Never overwrite or delete original user files. Validate native outputs before atomic rename and clean up only job-owned temporary files on cancellation or failure.
- **No Shell Injection:** Invoke external binaries via direct process spawning (`Command::new`) with explicit argument vectors — never through `cmd /C` or shell interpolation of user input.

---

## Ways to Contribute

- **Bug Reports:** Open a GitHub Issue with your Windows version, JettKit version (e.g., `v1.0.0-rc.2`), clear reproduction steps, expected vs. actual behavior, and non-sensitive logs.
- **Documentation & Governance:** Improvements to guides, troubleshooting steps, translations, and architecture docs are always welcome.
- **Code Contributions:** Bug fixes, tests, accessibility improvements, and performance optimizations. For major features, please open an issue first to discuss scope and alignment with the project roadmap.

---

## Local Development Setup (Windows x64)

### Prerequisites

- **Windows 10 (1903+) or Windows 11 (64-bit)**
- **Node.js 20+** and **npm**
- **Rust toolchain** (`rustup`, `cargo`, `clippy`)
- **Visual Studio Build Tools (C++ Desktop Development / MSVC)** & **Windows 10/11 SDK**
- **NSIS 3.10+** *(only required if building the Windows installer)*

### Running & Testing Locally

```powershell
# 1. Install frontend dependencies
npm install

# 2. Run browser UI preview (demo adapter — no native file execution)
npm run dev

# 3. Typecheck and build the React/TypeScript frontend
npm run build

# 4. Run all Rust tests and Clippy lints
cargo test --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path installer/hybrid/launcher/Cargo.toml
cargo clippy --all-targets --manifest-path src-tauri/Cargo.toml

# 5. Validate Single Source of Truth version & release metadata consistency
npm run check:version
npm run check:release-metadata
```

### Preparing Sidecars Locally (Optional for Full Native/Installer Testing)

Sidecars are verified against the pinned SHA-256 manifest in `scripts/sidecar-manifest.json`:

```powershell
# Download & verify pinned sidecars into src-tauri/resources/sidecars/
powershell -ExecutionPolicy Bypass -File scripts/fetch-sidecars.ps1

# Run provenance & security verification gate
npm run check:security
```

---

## Pull Request Guidelines

1. **Fork and branch** from `main` using a descriptive branch name (e.g., `fix/pdf-split-range` or `docs/update-troubleshooting`).
2. **Keep PRs focused:** One logical fix or improvement per pull request.
3. **Add or update tests:**
   - Rust backend changes should include unit or integration tests covering success, failure, and cancellation paths.
   - UI changes should be checked in both Light and Dark themes, keyboard navigation (`Tab`, `Enter`, `Escape`, `Ctrl+K`), and standard laptop resolutions (`1366x768`, `1920x1080`).
4. **Ensure all checks pass** before requesting review:
   - `npm run build`
   - `cargo test --manifest-path src-tauri/Cargo.toml`
   - `cargo test --manifest-path installer/hybrid/launcher/Cargo.toml`
   - `cargo clippy --all-targets --manifest-path src-tauri/Cargo.toml`
   - `npm run check:version`
   - `npm run check:release-metadata`
5. **Commit messages:** Use clear, conventional-style messages (e.g., `fix(pdf): handle empty page range`, `docs(security): clarify reporting process`).

---

## Licensing of Contributions

JettKit's open-source licensing model is currently finalized in draft form (`docs/drafts/LICENSE.MIT.draft` — MIT License candidate) pending final repository owner approval as documented in [docs/OPEN_SOURCE_GOVERNANCE.md](docs/OPEN_SOURCE_GOVERNANCE.md).

Once the root `LICENSE` file is officially adopted, all contributions submitted to this repository will be licensed under the repository's adopted open-source license without additional terms or conditions.
