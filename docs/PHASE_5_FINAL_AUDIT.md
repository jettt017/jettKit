# Phase 5.5 — Final Audit Report: Downloader Completion, Real-World Validation & Reliability Audit

**Tanggal Audit:** 25 Desember 2026 (WIB)  
**Lingkup:** Fase 5 (Downloader) & Fase 5.5 (Completion, Real-World Validation & Reliability Audit)  
**Status Fase 6:** Ditunda (`docs/PHASE_6_PLAN.md` tetap sebagai rencana yang belum dieksekusi)

---

## 1. Requirement Gap Audit Checklist

Status legenda: **Implemented & Verified** | **Implemented but Untested** | **Partially Implemented** | **Blocked by Platform** | **Missing**

| # | Area / Requirement Fase 5 | Implementasi Aktual | Status | Bukti Uji / Catatan |
|---|---|---|---|---|
| 1 | **Deteksi Lazy `yt-dlp` & Reuse FFmpeg Fase 3** | `engines/downloader.rs` (`YT_DLP_PATH` → `bin/yt-dlp.exe` → `PATH`), `--ffmpeg-location` | **Implemented & Verified** | `get_downloader_capabilities()`, `m51_graceful_when_yt_dlp_missing_and_local_engines_remain_active` |
| 2 | **Tampilan Engine Version & Availability di UI** | `SettingsView.tsx` + badge status/versi `yt-dlp` & FFmpeg di `DownloaderView.tsx` | **Implemented & Verified** | Ditambahkan di Phase 5.5; aplikasi tetap berjalan offline saat `yt-dlp` tidak tersedia |
| 3 | **Keamanan URL, Tanpa Shell, Tanpa Cookie Browser** | `Command::new` argumen terpisah, `--ignore-config`, `--no-cookies-from-browser`, allowlist HTTPS, sanitasi query sensitif sebelum SQLite | **Implemented & Verified** | `m51_validate_supported_https_urls_and_reject_unsafe_inputs`, `m51_sanitize_sensitive_query_params_and_fragments`, `downloader_queue_sanitizes_sensitive_url_before_sqlite_persistence` |
| 4 | **Analisis URL & Metadata Nyata (`--dump-single-json`)** | Judul, kreator/uploader, durasi, thumbnail HTTPS, daftar kualitas aktual saja | **Implemented & Verified** | Live audit YT-1, YT-2 (4K), YT-3 (Shorts), TT-1; pipe-buffer deadlock sudah diperbaiki |
| 5 | **Pemetaan Kualitas Video Vertikal (Shorts / TikTok / Reels)** | `map_resolution_to_preset(width, height)` memakai sisi terpendek `min(w, h)` & selector `height<=h` / `width<=h` | **Implemented & Verified** | **Bug ditemukan & diperbaiki di Phase 5.5**: `1080x1920` kini terdeteksi sebagai `1080p` & `720x1280` sebagai `720p` |
| 6 | **Unduh Video MP4 (H.264/AAC) & Merge Stream Terpisah** | `build_format_selector`, `--merge-output-format mp4`, remux tanpa re-encode tak perlu | **Implemented & Verified** | Live audit YT-2 360p (`640x360`, `h264`, `aac`, `av_sync=0.058s`), TT-1 (`1080x1920`, `av_sync=0.011s`) |
| 7 | **Unduh Audio Only (MP3 / M4A / Opus)** | `-x --audio-format mp3/m4a/opus --audio-quality 0` | **Implemented & Verified** | Live audit YT-1: MP3 (`139 kbps`), M4A (`aac 43.8 kbps`), Opus (`ogg/opus 103.9 kbps`) |
| 8 | **Custom Filename, Output Folder & Anti-Overwrite** | `sanitize_custom_filename`, `resolve_non_colliding_path`, folder picker native | **Implemented & Verified** | `custom_filename_sanitization_and_windows_reserved_names`, `download_media_end_to_end_with_ffprobe_validation_and_collision_safety` |
| 9 | **Progress Real-Time, Speed, ETA & Throttling** | `--progress-template` (`JETTKIT_DL\|`, `JETTKIT_PP\|`), throttle 150 ms, `speed_bytes_per_sec` | **Implemented & Verified** | `parse_realtime_progress_speed_eta_and_merge_stages`, UI `DownloaderView.tsx` |
| 10 | **Clean Cancellation (Download & Merge) — 0 Orphan & 0 Temp** | `ActiveProcessRegistry` + `terminate_process_tree` + `cleanup_temp_dir` | **Implemented & Verified** | Live cancel YT 1080p @1,2s: `yt-dlp.exe=0`, `ffmpeg.exe=0`, `temp_left=0`; merge cancel di `downloader_m52_integration.rs` |
| 11 | **Error Taxonomy Terpisah & Retry/Resume** | `invalid_url`, `unsupported_platform`, `media_unavailable`, `access_restricted`, `rate_limited`, `extractor_error`, `network_error`, `timeout`, `engine_unavailable`; `--continue`, `--retries 3`, `--fragment-retries 3`, tombol Retry | **Implemented & Verified** | **Ditingkatkan di Phase 5.5**: pemisahan tegas `media_unavailable`, `rate_limited`, `extractor_error`, `access_restricted`, `network_error` |
| 12 | **Downloader UX & Studio Handoff** | Paste & Analyze, thumbnail, metadata, kualitas aktual, estimasi ukuran, custom filename/folder, Open folder, Open in Video Studio, Open in Audio Studio, Queue & History persistence | **Implemented & Verified** | `DownloaderView.tsx`, `App.tsx`, `tauriAdapter.ts`, `downloader_queue_integration.rs` |
| 13 | **Instagram Publik Tanpa Cookie (v1.0)** | Deteksi domain & ekstraksi `yt-dlp --no-cookies-from-browser` | **Blocked by Platform** | Instagram API menolak permintaan anonim (`Instagram API is not granting access` / `empty media response`). Ditangani transparan sebagai `access_restricted` tanpa bypass/cookie |

---

## 2. Matriks Hasil Pengujian Platform Nyata (`phase5_5_audit.rs`)

Lingkungan uji: Windows x64, `yt-dlp 2026.08.19`, `ffmpeg N-126374-g089a48eb36-20260831`, `ffprobe` lokal.

| # | Platform & Skenario | Sampel URL | Status | Durasi | Validasi FFprobe & Bukti Aktual |
|---|---|---|---|---|---|
| 1 | **YouTube · Video Pendek (Analyze)** | `https://www.youtube.com/watch?v=jNQXAC9IVRw` (*Me at the zoo*, 19s) | **LULUS** | `5,51 s` | Title, uploader `jawed`, durasi `19s`, 2 format aktual (`Best Available`, `Audio Only`) |
| 2 | **YouTube · Audio MP3** | idem (`AudioOnly / mp3`) | **LULUS** | `4,65 s` | `331.004 B`, `mp3`, `139,3 kbps`, `19,006s`, `temp_left=0` |
| 3 | **YouTube · Audio M4A** | idem (`AudioOnly / m4a`) | **LULUS** | `4,67 s` | `103.978 B`, `aac`, `43,8 kbps`, `19,006s`, `temp_left=0` |
| 4 | **YouTube · Audio Opus** | idem (`AudioOnly / opus`) | **LULUS** | `4,33 s` | `247.109 B`, `ogg/opus`, `103,9 kbps`, `19,020s`, `temp_left=0` |
| 5 | **YouTube · 4K Multi-Tier (Analyze)** | `https://www.youtube.com/watch?v=aqz-KE-bpKQ` (*Big Buck Bunny 4K*, 10m35s) | **LULUS** | `3,78 s` | Terdeteksi lengkap: `Best Available (3840x2160)`, `2160p`, `1440p`, `1080p`, `720p`, `480p`, `360p`, `Audio Only` (`merge=true` untuk stream terpisah) |
| 6 | **YouTube · 360p Separate Merge** | idem (`P360`) | **LULUS** | `11,37 s` | `30.413.841 B`, `640x360` (**tanpa upscale palsu**), `h264` + `aac`, `383,4 kbps`, 2 stream, `av_sync=0,058s (v=634,567s, a=634,625s)`, `temp_left=0` |
| 7 | **YouTube · Shorts** | `https://www.youtube.com/shorts/5O0YDHiosD0` | **LULUS** | `5,85 s` | Metadata lengkap, tier `Best Available`, `1080p`, `720p`, `480p`, `360p`, `Audio Only` |
| 8 | **TikTok · Publik Reguler (Analyze & Download)** | `https://www.tiktok.com/@tiktok/video/7106594312292453675` (24s) | **LULUS** | `3,55 s` / `4,24 s` | **Setelah fix vertikal**: terdeteksi `1080p (1080x1920)` & `720p (720x1280)` + thumbnail + uploader `tiktok`. Output `3.360.445 B`, `1080x1920`, `hevc` + `aac`, `1,10 Mbps`, `av_sync=0,011s`, `temp_left=0` |
| 9 | **Instagram · Reel Publik (No-Cookie)** | `https://www.instagram.com/reel/C8v1Z9xS123/` | **Blocked by Platform** | `4,59 s` | Raw stderr: `Instagram API is not granting access` / `empty media response` (meminta `--cookies`). Diklasifikasikan bersih sebagai `[access_restricted]` |
| 10 | **Instagram · Post Publik (No-Cookie)** | `https://www.instagram.com/p/C8v1Z9xS123/` | **Blocked by Platform** | `3,86 s` | Sama dengan Reel: ditolak API Instagram tanpa login/cookie → `[access_restricted]` |
| 11 | **Edge · Media Tidak Ada** | `https://www.youtube.com/watch?v=00000000000` | **LULUS** | — | Diklasifikasikan akurat sebagai `[media_unavailable]` |
| 12 | **Edge · `yt-dlp` Absen** | `analyze_url_with_binary(..., None, None)` | **LULUS** | `<1 ms` | `[engine_unavailable]`, fitur lokal (Image/Video/Audio/PDF) tetap berjalan |
| 13 | **Clean Cancellation Mid-Download** | YT 1080p (`aqz-KE-bpKQ`) dibatalkan @1,2s | **LULUS** | `2,58 s` | `Err("cancelled")`, **`yt-dlp.exe` orphan = 0**, **`ffmpeg.exe` orphan = 0**, **`temp_left = 0`** |

---

## 3. Bug yang Ditemukan & Diperbaiki di Phase 5.5

1. **Bug Pemetaan Kualitas Video Vertikal (`src-tauri/src/engines/downloader.rs`)**:
   - **Masalah**: `map_height_to_preset(height)` hanya memeriksa `height`. Untuk video vertikal (`1080x1920` atau `720x1280` di TikTok/Shorts/Reels), `height = 1920` atau `1280` jatuh ke `_ => None` sehingga opsi `1080p`/`720p` hilang, dan selector `height<=1080` menyaring keluar stream vertikal `1080x1920`.
   - **Perbaikan**: Diganti menjadi `map_resolution_to_preset(width, height)` memakai `min(width, height)` serta `build_format_selector` kini mendukung batas `height<=h` maupun `width<=h`. Terverifikasi pada unit test & live TikTok `1080x1920`.
2. **Pemisahan Error Taxonomy (`src-tauri/src/engines/downloader.rs` & `src/features/downloader/DownloaderView.tsx`)**:
   - **Masalah**: `rate_limited` (HTTP 429) sebelumnya tergabung ke `network_error`, `media_unavailable` (404/removed) tergabung ke `invalid_url`, dan `extractor_error` jatuh ke `network_error`.
   - **Perbaikan**: Ditambahkan varian `MediaUnavailable`, `RateLimited`, dan `ExtractorError` beserta pemetaan UI di `DownloaderView.tsx`.
3. **Indikator Ketersediaan & Versi Engine di `DownloaderView.tsx`**:
   - **Perbaikan**: Menampilkan status & versi `yt-dlp` + kesiapan FFmpeg merge langsung pada halaman Downloader (selain di Settings), serta pesan transparan saat engine tidak tersedia.
4. **Dukungan Resume Eksplisit (`--continue`)**:
   - **Perbaikan**: Menambahkan flag `--continue` secara eksplisit pada `build_download_args` bersama `--retries 3` dan `--fragment-retries 3`.

---

## 4. Hasil Verifikasi Build & Pengujian Wajib

| Perintah | Hasil | Keterangan |
|---|---|---|
| `cargo test --manifest-path src-tauri/Cargo.toml` | **LULUS (`67/67`)** | 64 tes regresi + 3 tes deterministik Phase 5.5 baru (0 gagal) |
| `cargo test --test phase5_5_audit -- --ignored --nocapture` | **LULUS (`1/1`)** | Uji nyata multi-sampel YouTube (pendek, 4K, 360p merge, Shorts, MP3/M4A/Opus), TikTok, Instagram, edge case, & clean cancellation |
| `npm run build` (`tsc --noEmit && vite build`) | **LULUS (`5,51 s`)** | 1.632 modul, 0 error TypeScript |
| `cargo build --release --manifest-path src-tauri/Cargo.toml` | **LULUS** | Binary produksi `src-tauri/target/release/jettkit.exe` |

---

## 5. Known Limitations & Fitur yang Belum Terverifikasi

1. **Instagram Tanpa Autentikasi (v1.0)**: Instagram saat ini menolak akses API anonim (`Instagram API is not granting access` / `empty media response`). Sesuai batasan privasi & keamanan v1.0 (tanpa pembacaan cookie browser / tanpa bypass), Instagram berstatus **Terbatas / Blocked by Platform** dan ditangani sebagai `access_restricted`.
2. **TikTok Short Link (`vt.tiktok.com` / `vm.tiktok.com`)**: Domain allowlist & redirect validator (`validate_redirect_url`) sudah mendukung dan teruji di unit test (`m51_validate_supported_https_urls_and_reject_unsafe_inputs`), namun sampel live short link publik tidak dicantumkan permanen karena tautan pendek pihak ketiga cepat kedaluwarsa.
3. **Pemutusan Jaringan Fisik Global**: Tidak dipicu pada antarmuka jaringan host agar tidak memutus sesi kerja; jalur kegagalan DNS/timeout/rate-limit diverifikasi melalui classifier test, live unavailable URL, dan integration test terisolasi.
