# Instagram & Photo Slideshow Media Support — Feasibility Audit (`v1.0.0-rc.3`)

**Audit Date:** December 28, 2026 (Phase 7.10 Stage 1 · Milestone 7.10.6)  
**Engine Tested:** JettKit Custom Minimal `yt-dlp.exe` `2026.12.12` (`--ignore-config --no-cookies-from-browser`)  
**Policy Enforced:** Strictly local, public URLs only — **no browser cookie extraction, no login prompts, no password handling, no private-account access, no login/rate-limit bypasses, and no untrusted or paid third-party APIs.**

---

## 1. Executive Summary

Under JettKit's strict **no-cookie, privacy-first policy**, **Instagram single-photo posts, Instagram photo-only carousels, and TikTok photo slideshows cannot be reliably extracted** by `yt-dlp 2026.12.12`.

Rather than forcing fragile scraping workarounds or violating JettKit's zero-cookie privacy policy, JettKit **does not enable photo/carousel downloading in v1.0.0-rc.3**, and instead provides **accurate backend error classification and clear English user messaging** explaining the exact reason when a user pastes an unsupported photo post or login-gated link.

---

## 2. Empirical Feasibility Matrix (`yt-dlp 2026.12.12`, No-Cookie)

| Media Type | Test / Observed Behavior (`--ignore-config --no-cookies-from-browser`) | Reliable Under No-Cookie Policy? | JettKit Behavior |
| --- | --- | --- | --- |
| **Instagram Public Photo Carousel** (tested live: `https://www.instagram.com/p/DhJwTE8iOVK/`, 9 images) | `yt-dlp` detects `"_type": "playlist"` (`playlist_count: 9`) with `"entries": [null, null, ...]` and emits `ERROR: [Instagram] <id>: No video formats found!; please report this issue...` for every image item (exit code `1`), even with `--flat-playlist --dump-single-json`. Zero image download URLs are exposed. | **No** | Classified as `unsupported_media_type`: *"Photo posts and image slideshows are not supported for this link. JettKit Downloader currently supports public video and audio streams only."* |
| **Instagram Single Photo Post (`/p/...`)** | Same `InstagramIE` behavior: `yt-dlp` is a video/audio extractor and raises `No video formats found!` for image-only `GraphImage` nodes (or returns `login_required` / `rate_limited` when Instagram gates unauthenticated traffic). | **No** | Classified as `unsupported_media_type` (or `login_required` / `rate_limited` when gated by Instagram). |
| **Instagram Mixed Carousel (Photo + Video)** | Image entries fail with `No video formats found!`; video entries are frequently blocked behind Instagram's unauthenticated rate limit or login wall without session cookies. | **No** (not reliably extractable without cookies) | Video-only posts may succeed when publicly accessible; photo-only entries are clearly rejected with `unsupported_media_type`. |
| **Instagram Public Video / Reels (`/reel/...`)** | Supported by `yt-dlp` when Instagram allows unauthenticated access, though Instagram frequently enforces IP-based rate limits or login walls (`login_required` / `empty media response`). | **Best-effort (platform-dependent)** | Downloads normally when public & unauthenticated; otherwise surfaces `login_required`, `rate_limited`, or `metadata_unavailable` in clear English. |
| **TikTok Photo Slideshow (`/photo/...`)** | Photo-only slideshow URLs contain static images rather than standard video streams; `yt-dlp` fails with `No video formats found!` or unsupported format. | **No** | Detected early and classified as `unsupported_media_type` with clear English guidance. |

---

## 3. Root Cause of the Previous RC.3 Bug

In `v1.0.0-rc.3` prior to Phase 7.10:
1. `classify_yt_dlp_stderr` in `src-tauri/src/engines/downloader.rs` grouped `no video formats found` together with generic `extractor error` and returned a mixed Indonesian/English string:
   `Extractor error: Ekstraktor platform gagal membaca struktur media (kemungkinan perubahan dari platform sumber).`
2. As a result, pasting a valid public Instagram photo post such as `https://www.instagram.com/p/DhJwTE8iOVK/` looked like a broken extractor bug rather than an unsupported media type.

---

## 4. Implemented Error Classification (`src-tauri/src/engines/downloader.rs` & `DownloaderView.tsx`)

All Downloader backend and UI error messages have been standardized to clear, accurate English with distinct error codes:

| Error Code | Trigger Condition | User-Facing English Message |
| --- | --- | --- |
| `unsupported_media_type` | `No video formats found`, TikTok `/photo/`, or zero video/audio streams | *"Photo posts and image slideshows are not supported for this link. JettKit Downloader currently supports public video and audio streams only."* |
| `login_required` | `login required`, `sign in to confirm`, `requires authentication`, `cookies`, HTTP 401 | *"This platform requires additional access or login to retrieve this media. JettKit does not read browser cookies or private accounts."* |
| `private_content` | `private video`, `account is private`, `members-only` | *"This content is private or restricted to specific accounts and cannot be downloaded."* |
| `access_restricted` | `age-restricted`, `geo-restricted`, `not available in your country`, HTTP 403 | *"This media is restricted by region, age, or platform access policy."* |
| `rate_limited` | HTTP 429, `too many requests`, `rate-limit` | *"Requests are temporarily rate-limited by the platform (HTTP 429). Please wait a moment and try again."* |
| `metadata_unavailable` | `empty media response` | *"Media metadata could not be retrieved from the platform. Public unauthenticated access may be restricted for this post."* |
| `extractor_error` | `unable to extract`, `extractor error` | *"Could not extract media metadata from this platform link."* |
| `network_error` | DNS failure, timeout, connection reset, HTTP 502/503/504 | *"Could not connect to the source server (connection interrupted, DNS failure, or timeout). Partial files are kept so you can retry."* |

---

## 5. Future Consideration (Post-v1.0)

Supporting Instagram photo posts and carousels reliably would require either an officially documented public media API or user-managed authentication, neither of which aligns with JettKit v1.0's strictly offline/no-cookie architecture. This decision may be revisited in a future post-v1.0 milestone only if a reliable, policy-compliant public extraction path becomes available.
