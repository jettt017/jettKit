# Shared Media Thumbnail Service Architecture

**Module:** `src-tauri/src/services/thumbnail_service.rs` (Backend) · `src/services/thumbnailService.ts` & `src/components/MediaThumbnail.tsx` (Frontend)  
**Introduced:** Phase 7.10 · Milestone 7.10.1  
**Related Docs:** [MEDIA_TIMELINE_ARCHITECTURE.md](MEDIA_TIMELINE_ARCHITECTURE.md) · [PHASE_7_10_BENCHMARK.md](PHASE_7_10_BENCHMARK.md) · [SECURITY_AUDIT.md](SECURITY_AUDIT.md)

---

## 1. Design Goals

Prior to Phase 7.10, JettKit's Downloader, History, and Queue views either displayed generic placeholder icons or attempted unsafe/broken direct external image loading. The Shared Media Thumbnail Service unifies preview generation across all media types (Video, Image, Audio, PDF, and Downloader remote media) with strict local privacy, bounded resource usage, and SSRF hardening.

---

## 2. Two-Tier Bounded Caching & Invalidation

1. **Tier 1 — In-Memory LRU Cache:**
   - Capacity: `128` entries (`DEFAULT_MEMORY_MAX_ENTRIES`).
   - Keyed by SHA-256 of `(normalized_source_path, mtime_secs, mtime_nanos, size_bytes, resolved_kind, max_width, max_height)`.
   - Average hit latency: **`0.37–0.74 ms`**.
2. **Tier 2 — Bounded Disk Cache (`%LOCALAPPDATA%\com.jettt.jettkit\cache\thumbnails`):**
   - Capacity: **`64 MiB`** (`DEFAULT_DISK_MAX_BYTES`) and **`500` entries** (`DEFAULT_DISK_MAX_ENTRIES`), enforced via LRU eviction after writes.
   - Atomic write pattern (`.tmp` -> `fs::rename`) prevents partial/corrupt cached JPEGs on crash or cancellation.
   - Persists across app restarts (verified disk hit latency: **`0.79 ms`**).
3. **Cache Invalidation & Missing-File Guards:**
   - Every local lookup checks `fs::metadata(&source_path)` first. If the original file was deleted or moved, `ThumbnailService` returns `ThumbnailError::SourceNotFound` instead of serving stale cached bytes, and purges stale entries.
   - Deleting a History item calls `invalidate_for_source()` (removes cached thumbnails only — **never deletes user media files**).
   - **Settings -> Storage -> Preview Cache** exposes live disk usage (`get_thumbnail_cache_stats`) and one-click `Clear preview cache` (`clear_thumbnail_cache`).

---

## 3. Media Type Generation Pipelines

| Media Kind | Engine | Strategy & Safety Caps |
| --- | --- | --- |
| **Image** (`png`, `jpg`, `webp`, `bmp`, `gif`, `tiff`) | Rust `image` crate | Header dimension pre-check capped at **64 MP** (`MAX_LOCAL_IMAGE_PIXELS`); Lanczos/Triangle resize -> JPEG. |
| **Video** (`mp4`, `mkv`, `mov`, `webm`, `avi`) | Bundled `ffmpeg.exe` + `ffprobe.exe` | Fast input-side seek (`-ss` before `-i`) at 10% / 25% / 50% with black-frame luma/stddev skip (`luma < 14.0 && stddev < 8.0`), `CREATE_NO_WINDOW`, 15s timeout, process-tree termination on cancel. |
| **PDF** (`pdf`) | Bundled `pdfium.dll` (lazy) | Renders page 1 via `render_pdf_thumbnail`; gracefully returns `status: "fallback"` if `pdfium.dll` is unavailable or PDF is encrypted. |
| **Audio** (`mp3`, `wav`, `flac`, `m4a`, `ogg`, `opus`) | Bundled `ffmpeg.exe` | Extracts embedded cover art stream if present; otherwise returns `status: "fallback"` for clean audio icon presentation. |
| **Downloader (Remote)** | Native Rust HTTP (`reqwest` / rustls) | Backend-only fetch of `yt-dlp` candidate URLs; **never accepts arbitrary frontend URLs**. |

---

## 4. Concurrency, Deduplication & Cancellation

- **Bounded Concurrency Semaphores:**
  - `LIGHT_CONCURRENCY_LIMIT = 4` (local images & cache lookups).
  - `HEAVY_CONCURRENCY_LIMIT = 2` (FFmpeg video extraction, filmstrips, waveforms, PDFium).
- **In-Flight Deduplication:** Simultaneous requests for the same cache key coalesce via `tokio::sync::Notify` so FFmpeg is never spawned twice for the same file.
- **Per-Request Cancellation:** Optional `request_id` registers an `AtomicBool` cancel flag controllable via IPC `cancel_thumbnail_request(request_id)`.

---

## 5. Remote Thumbnail Security Model (Anti-SSRF)

`fetch_and_cache_remote_thumbnail` enforces defense-in-depth before any remote image is saved to disk and exposed via Tauri `assetProtocol`:
1. **Strict HTTPS only** (`http://`, `file://`, `data:`, credentials in URL rejected).
2. **Allowlisted CDN Hostnames:** Only verified YouTube (`i.ytimg.com`, `i9.ytimg.com`, `yt3.ggpht.com`), TikTok (`*.tiktokcdn.com`, `*.tiktokcdn-us.com`, `*.muscdn.com`), and Instagram/Meta (`*.cdninstagram.com`, `*.fbcdn.net`) hosts are permitted.
3. **DNS Resolution & Private IP Blocking (`is_forbidden_ip`):** Blocks IPv4 loopback (`127.0.0.0/8`), RFC1918 private ranges, link-local/cloud metadata (`169.254.0.0/16`), CGNAT (`100.64.0.0/10`), IPv6 loopback/ULA/link-local, and IPv4-mapped IPv6 addresses on every initial request and redirect hop (max `3` redirects).
4. **Content-Type & Size/Pixel Caps:** Requires `image/*` MIME header, enforces `5 MiB` download cap (`MAX_REMOTE_THUMBNAIL_BYTES`) and `16 MP` decoded cap (`MAX_REMOTE_DECODE_PIXELS`), re-encodes to clean local JPEG (stripping metadata/payloads), and grants per-file `assetProtocol` scope via `allow_file(...)`.
5. **Log Redaction:** `redact_url_for_log` strips query parameters (signatures/tokens) before any error logging.
