# Phase 7.10 Performance & Stress Test Benchmark (`v1.0.0-rc.3`)

**Date:** 2026-12-28 (WIB)  
**Test Suite:** `src-tauri/tests/phase7_10_benchmark.rs` (`cargo test --test phase7_10_benchmark -- --ignored --nocapture`)  
**Engine:** Bundled JettKit Custom Minimal FFmpeg `7.1.3` (`src-tauri/resources/sidecars/ffmpeg.exe`)  
**Workspace / Temp Isolation:** `$env:TEMP = D:\temp`, `$env:TMP = D:\temp`, fixtures in `D:\temp\phase-7-10-stress` (cleaned up at test completion)  
**Related Docs:** [MEDIA_THUMBNAIL_SERVICE.md](MEDIA_THUMBNAIL_SERVICE.md) · [MEDIA_TIMELINE_ARCHITECTURE.md](MEDIA_TIMELINE_ARCHITECTURE.md) · [ANTIVIRUS_COMPATIBILITY_AUDIT.md](ANTIVIRUS_COMPATIBILITY_AUDIT.md) · [PHASE_7_10_FINAL_AUDIT.md](PHASE_7_10_FINAL_AUDIT.md)

---

## 1. Before (RC.3 Baseline) vs After (Phase 7.10 Internal Dev Build)

| Metric | Before (RC.3 Baseline) | After (Phase 7.10 Dev Build) | Delta / Assessment |
| --- | --- | --- | --- |
| **Installer Size (Hybrid NSIS x64)** | `40.37 MiB` (`42,335,821 B`, CI RC.3) | `40.55 MiB` (`42,517,732 B`, local dev) | `+0.18 MiB` (`+0.45%`) — well under `<70 MiB` budget |
| **Installed Footprint (Drive D)** | `86.43 MiB` | `87.15 MiB` (`91,388,157 B`) | `+0.72 MiB` |
| **App Binary (`jettkit.exe`)** | `16.95 MiB` | `17.68 MiB` | `+0.73 MiB` (Shared Thumbnail Service + Filmstrip + Waveform) |
| **Cold Startup (Run #1, stripped PATH)** | `537–767 ms` (host-dependent) | **`767 ms`** | Within target `< 1,000 ms` |
| **Warm Startup (Runs #2–#3, stripped PATH)** | `97.0 ms` median | **`108 ms` / `79 ms`** (median **`93.5 ms`**) | **-3.6%** faster warm start |
| **Idle RAM — `jettkit.exe` Main Process** | `5.58 MiB` Private / `28.62 MiB` WS | **`6.15 MiB` Private** / `31.12 MiB` WS | Stable (`+0.57 MiB` for thumbnail cache registry) |
| **Idle RAM — Total (Main + 6 WebView2)** | `150.05–226.92 MiB` Private (warm idle vs fresh splash) | **`267.97 MiB` Private** / `428.39 MiB` WS (4s post-cold launch) | Elevated right after cold splash; 30–60 min soak test remains `NOT TESTED` |
| **Idle CPU (2s window, stripped PATH)** | `0.13%` | **`0.07%`** | **-46%** lower idle CPU |
| **Video Thumbnail Gen (Cold / Cached)** | Not implemented (generic icon) | **`460–720 ms` cold** / **`0.37–0.74 ms` cached** | Real FFmpeg frame with black-frame skip & sub-ms cache hit |
| **Video Filmstrip (10 frames, Cold / Cached)** | Static fake colored bar | **`2,777–5,407 ms` cold** / **`171–239 ms` cached** | O(1) `-ss` seek: 1h video (`2,890 ms`) ≈ 3m video (`2,777 ms`) |
| **Audio Waveform (240 buckets, Cold / Cached)** | Static fake CSS bars | **`350–439 ms` (10s)** / **`1,125 ms` (10m)** / **`0.62–1.28 ms` cached** | Constant O(buckets) streaming PCM RAM |
| **Timeline / Canvas UI Render Settle** | N/A | Video filmstrip `802.5 ms`; Audio `<canvas>` `672×148` DPR-scaled | Responsive interactive trim & drag selection |
| **Preview Cache Disk Usage (42 entries)** | N/A | **`46,925 B` (`45.8 KiB`)** (capped at `64 MiB` / `500` entries) | Strict LRU eviction + Settings manual clear |
| **Mid-Flight Cancellation Latency** | N/A | Filmstrip **`80.1 ms`**; Rapid URL cancel **`14.1 µs`** avg | Immediate abort without UI freeze |
| **`yt-dlp.exe` Spawns (Settings / Downloader / Nav)** | `1–2` spawns per visit/analyze | **`0` spawns** on Settings/Downloader/Nav; **`1`** on Analyze | Eliminates redundant `%TEMP%\_MEI` extraction |
| **Orphan Processes (`ffmpeg`/`ffprobe`/`yt-dlp`)** | `0` | **`0`** | Verified after stress suite & GUI lifecycle |
| **Temp Leftovers (`D:\temp\phase-7-10-stress`)** | `0` | **`0`** | Verified clean removal |

---

## 2. Video Stress Matrix (Generated FFmpeg Fixtures)

All 10 fixtures were generated locally via bundled `ffmpeg.exe` (`libx264` ultrafast + `aac`, with `-stream_loop` stream-copy for 3m, 30m, and 1h durations; total fixture generation time `34.14s`).

| Video Fixture | Thumb Cold | Thumb Cache Hit | Filmstrip (10f) Cold | Filmstrip (10f) Hit | Frames | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `10s 720p landscape` (first cold FFmpeg warm-up) | `1,149.7 ms` | `0.49 ms` | `3,060.5 ms` | `236.5 ms` | `10` | **PASSED** |
| `3m 720p` | `509.3 ms` | `0.37 ms` | `2,777.0 ms` | `178.8 ms` | `10` | **PASSED** |
| `30m 720p` | `531.7 ms` | `0.43 ms` | `2,844.7 ms` | `180.6 ms` | `10` | **PASSED** |
| `1h 720p` (3,600s) | `593.3 ms` | `0.74 ms` | `2,890.6 ms` | `205.4 ms` | `10` | **PASSED** |
| `1080p` (`1920×1080`) | `591.8 ms` | `0.40 ms` | `3,801.2 ms` | `239.0 ms` | `10` | **PASSED** |
| `4K` (`3840×2160`) | `720.0 ms` | `0.48 ms` | `5,406.8 ms` | `235.7 ms` | `10` | **PASSED** |
| `Portrait` (`720×1280`) | `494.7 ms` | `0.72 ms` | `3,423.6 ms` | `204.2 ms` | `10` | **PASSED** |
| `Silent` (no audio stream) | `488.4 ms` | `0.39 ms` | `3,366.8 ms` | `171.7 ms` | `10` | **PASSED** |
| `VFR` (variable frame rate) | `460.6 ms` | `0.39 ms` | `3,096.0 ms` | `190.3 ms` | `10` | **PASSED** |
| `Corrupt MP4` (truncated/invalid header) | `772.3 ms` | — | Graceful fallback/error | — | `0` | **PASSED** |
| **Mid-flight Filmstrip Cancel (4K 16f)** | — | — | Triggered=`true`, Latency=`80.1 ms` | — | — | **PASSED** |

**Key Observation:** Using input-side fast seeking (`-ss <t> -i <file>`) keeps thumbnail and filmstrip generation time virtually **O(1) with respect to video duration** — a **1-hour video (`2,890.6 ms`)** takes almost the exact same time as a **3-minute video (`2,777.0 ms`)**.

---

## 3. Audio Waveform Stress Matrix (All Supported Formats)

All 11 audio fixtures were decoded via chunked streaming PCM (`f32le` mono 8 kHz via FFmpeg stdout pipe) into `240` peak/RMS buckets.

| Audio Fixture | Waveform Cold | Disk Cache Hit | Buckets | Max Peak | Status |
| --- | ---: | ---: | ---: | ---: | --- |
| `MP3 CBR 10s stereo` (192 kbps) | `355.9 ms` | `0.74 ms` | `240` | `0.121` | **PASSED** |
| `MP3 VBR 10s stereo` (`-q:a 4`) | `370.9 ms` | `0.65 ms` | `240` | `0.128` | **PASSED** |
| `MP3 Long 10m stereo` (600s) | `1,125.5 ms` | `1.28 ms` | `240` | `0.121` | **PASSED** |
| `WAV 10s mono` (`pcm_s16le`) | `434.6 ms` | `0.62 ms` | `240` | `0.125` | **PASSED** |
| `FLAC 10s stereo` | `350.2 ms` | `0.77 ms` | `240` | `0.125` | **PASSED** |
| `AAC 10s stereo` (ADTS) | `371.6 ms` | `1.18 ms` | `240` | `0.129` | **PASSED** |
| `M4A 10s stereo` (MP4/AAC) | `397.0 ms` | `0.87 ms` | `240` | `0.130` | **PASSED** |
| `OGG 10s stereo` (Vorbis) | `380.3 ms` | `0.92 ms` | `240` | `0.127` | **PASSED** |
| `Opus 10s stereo` | `414.0 ms` | `1.10 ms` | `240` | `0.126` | **PASSED** |
| `WAV Silence 10s` (`anullsrc`) | `439.1 ms` | `0.68 ms` | `240` | `0.000` | **PASSED** |
| `Corrupt MP3` (invalid bytes) | `193.6 ms` | — | Graceful error | — | **PASSED** |

---

## 4. History & Queue Scale Benchmark + Cache Lifecycle

| Scale (Items) | SQLite Insert (Jobs + Outputs) | `list_jobs()` | `list_history()` (incl. `file_exists` check) | Status |
| ---: | ---: | ---: | ---: | --- |
| `10` items | `7.6 ms` | `0.41 ms` | `1.42 ms` | **PASSED** |
| `100` items | `62.0 ms` | `2.03 ms` | `12.60 ms` | **PASSED** |
| `500` items | `283.9 ms` | `7.48 ms` | `52.33 ms` | **PASSED** |
| `1,000` items | `667.3 ms` | `15.06 ms` | `102.80 ms` | **PASSED** |

- **32 Concurrent Image Thumbnails:** `525.8 ms` total under bounded concurrency (`LIGHT_CONCURRENCY_LIMIT = 4`, `HEAVY_CONCURRENCY_LIMIT = 2`).
- **Disk Cache Persistence Across Restart:** Re-instantiating `ThumbnailService` on the same cache directory served cached thumbnails in **`0.79 ms`** (`cache_hit = true`).
- **Source Invalidation & Cache Clear:** `invalidate_for_source()` removed `1` targeted entry without touching original media files; `clear_cache()` reduced disk entries to **`0`**.

---

## 5. Downloader Stress & Edge Cases (Zero Live `yt-dlp.exe` Spam)

To avoid triggering repetitive heuristic prompts from 360 Total Security on the dev host, Downloader stress scenarios exercised the native Rust validator, cancellation flags, SSRF thumbnail guard, and `yt-dlp` stderr taxonomy directly:

| Scenario | Result | Observed Metric / Behavior |
| --- | --- | --- |
| Invalid URL / non-HTTPS (`http://`) / disallowed host | **PASSED** | Immediate rejection before process spawn |
| Rapid URL changes & pre-spawn cancellation (50× loop) | **PASSED** | Average **`14.1 µs`** per cancel (`DownloaderError::Cancelled`) |
| Remote thumbnail SSRF (`https://127.0.0.1/...`) & untrusted CDN | **PASSED** | Blocked by `SecurityBlocked` before network I/O |
| Unsupported media (Instagram `No video formats found!`, TikTok `/photo/`) | **PASSED** | Classified as `unsupported_media_type` in clear English |
| Instagram restricted (`login_required`, `rate_limited`, `metadata_unavailable`) | **PASSED** | Distinct English error codes & actionable messages |
| Live repeated YouTube/TikTok/Instagram downloads via `yt-dlp.exe` on dev host | **BLOCKED** | Intentionally avoided to prevent 360 Total Security Active Defense prompt storms (covered by CI & prior M5.4/M5.6 integration tests) |
