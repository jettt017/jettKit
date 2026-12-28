# JettKit Public Testing Guide (`v1.0.0-rc.4`)

Thank you for helping test **JettKit**! JettKit is a free, open-source, local-first Windows desktop utility for Images, Video, Audio, PDFs, and on-demand media downloading.

> **Pre-release Notice:** `v1.0.0-rc.4` is a **public testing pre-release**, not the final `v1.0.0` stable release. Your real-world feedback helps us verify reliability before stable `v1.0.0`.

---

## 1. System Requirements

- **OS:** Windows 10 (64-bit, version 1903 or newer) or Windows 11 (64-bit)
- **Architecture:** `x64`
- **Free Disk Space:** At least `150 MiB` free for installation (`~87.16 MiB` installed footprint) plus space for your exported media/PDF files
- **Runtime:** Microsoft Edge WebView2 Runtime (pre-installed on Windows 11 and most Windows 10 systems; automatic NSIS native installer fallback if absent)

---

## 2. Download & Verify Integrity (Recommended)

Always download JettKit only from one of the two official channels:

- **Official Website:** [https://jettkit.vercel.app/](https://jettkit.vercel.app/)
- **Official GitHub Pre-release:** [https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.4](https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.4)

### Expected Checksum (`v1.0.0-rc.4`)

- **File:** `JettKit-Setup-1.0.0-rc.4-x64.exe`
- **Size:** `40.55 MiB` (`42,516,649` bytes)
- **SHA-256:** `2d8bda439578eeef5faaf7f53374d3cd9a5bb3f225de1d238ab66537d6ca7fb4`

### How to Verify Your Download

1. **In your browser (local, no upload):** Open [https://jettkit.vercel.app/#security](https://jettkit.vercel.app/#security), click **Verify download**, and drop `JettKit-Setup-1.0.0-rc.4-x64.exe` into the dialog. Your file stays on your computer and is hashed locally via Web Crypto API.
2. **Or in PowerShell:**
   ```powershell
   (Get-FileHash .\JettKit-Setup-1.0.0-rc.4-x64.exe -Algorithm SHA256).Hash.ToLower()
   ```
   Confirm the output matches `2d8bda439578eeef5faaf7f53374d3cd9a5bb3f225de1d238ab66537d6ca7fb4` character-for-character.

> **Security Note:** If the checksum does **not** match, delete the file and download a fresh copy from the official release page. Never run a modified or mismatched installer.

---

## 3. About Unsigned Pre-release Warnings

`v1.0.0-rc.4` is currently an **unsigned** pre-release installer built transparently on GitHub Actions ([CI Run #52297846695](https://github.com/jettt017/jettKit/actions/runs/52297846695)) and scanned clean by Microsoft Defender on the CI runner.

Because it is not yet Authenticode-signed, Windows Defender SmartScreen may show a blue *"Windows protected your PC"* notice when you first open the installer:

- **Do not disable your antivirus or turn off Windows Defender.**
- Verify the SHA-256 checksum first using Step 2 above.
- Only proceed if you verified the checksum matches the official release and you trust the source.
- If you prefer to inspect the source or build from source yourself, the full MIT-licensed source code and corresponding third-party source archives are publicly available on GitHub.

---

## 4. What to Test in `v1.0.0-rc.4`

We especially welcome feedback on these areas:

1. **Installer & Upgrade:**
   - Fresh install (default path or custom folder/drive).
   - Upgrade over `v1.0.0-rc.3` (verify your Settings and History remain intact).
   - Clean uninstall via Windows Settings → Apps.
2. **Video Studio:**
   - Filmstrip timeline loading on short and long videos.
   - Dragging start/end trim handles and using **Preview range**.
   - Target-MB compression, format conversion, merge, and audio extraction.
3. **Audio Studio:**
   - Waveform canvas rendering, click/drag trim selection, and playback.
   - Format conversion (`MP3`, `WAV`, `FLAC`, `M4A`, `OGG`) and loudness normalization.
4. **Image Studio & PDF Studio:**
   - Image conversion (`WebP`, `JPEG`, `PNG`), resize, and Original vs. Preview comparison.
   - PDF thumbnails, drag/keyboard reorder, rotate, merge, split, compress, and Images ↔ PDF.
5. **Downloader:**
   - Live Analyzing animation, real thumbnail preview, title-based filename suggestion, and cancel behavior.
   - Video (`MP4`) and audio (`MP3` / `M4A` / `Opus`) downloads on public YouTube/TikTok URLs.
6. **Queue, History & Settings:**
   - Real thumbnails in Queue & History, missing-file guard (when an output is moved/deleted), `Cancelled` status accuracy, Light/Dark themes, and `Ctrl+K` Command Palette.

---

## 5. How to Report a Bug or Share Feedback

Use our structured GitHub Issue Forms:

- **[Open Bug Report or Feature Request](https://github.com/jettt017/jettKit/issues/new/choose)**

Please include:
- Your JettKit version (`1.0.0-rc.4`) and Windows version (`winver`).
- The affected tool and clear steps to reproduce.
- Optional screenshot or sanitized error message.

> **Privacy Reminder:** Never include passwords, browser cookies, authentication tokens, private personal files, or sensitive URLs in bug reports or screenshots.

---

## 6. Rollback & Clean Uninstall

- **Rollback to `v1.0.0-rc.3`:** If you encounter a blocking regression, [`v1.0.0-rc.3`](https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.3) remains available as a rollback release. See [`docs/ROLLBACK.md`](ROLLBACK.md) for safe rollback steps.
- **Clean Uninstall:** Uninstall via *Windows Settings → Apps → Installed apps → JettKit*. Your personal exported files are never deleted, and your local history database (`%APPDATA%\com.jettt.jettkit\`) is preserved unless you delete it manually.
