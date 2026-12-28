# Media Timeline Architecture — Video Filmstrip & Audio Waveform

**Components:**
- Video Filmstrip: `src-tauri/src/services/thumbnail_service.rs` (`generate_video_filmstrip`) + `src/features/video/VideoFilmstripTimeline.tsx` + `src/features/video/VideoStudioView.tsx`
- Audio Waveform: `src-tauri/src/services/thumbnail_service.rs` (`generate_audio_waveform`) + `src/features/audio/AudioWaveformEditor.tsx` + `src/features/audio/AudioStudioView.tsx`

**Introduced:** Phase 7.10 · Milestones 7.10.3 & 7.10.4  
**Related Docs:** [MEDIA_THUMBNAIL_SERVICE.md](MEDIA_THUMBNAIL_SERVICE.md) · [PHASE_7_10_BENCHMARK.md](PHASE_7_10_BENCHMARK.md)

---

## 1. Video Filmstrip Timeline Architecture

### Backend (`generate_video_filmstrip`)
1. **Duration Probe & Timestamp Distribution:** `compute_filmstrip_timestamps(duration_sec, count)` computes `2..=24` evenly spaced timestamps across the clip duration (avoiding exact EOF seeking failures).
2. **O(1) Input-Side Fast Seeking:** Each frame is extracted using `ffmpeg -ss <timestamp> -i <source> -frames:v 1 -vf scale=<width>:-2` with `CREATE_NO_WINDOW`. Because `-ss` precedes `-i`, FFmpeg jumps directly to the nearest keyframe — making a **1-hour video (`2,890.6 ms`)** as fast as a **3-minute video (`2,777.0 ms`)**.
3. **Per-Frame Disk Caching & Progressive Events:** Frames are cached individually in the bounded thumbnail cache and emitted progressively so the UI can paint frames as they arrive.
4. **Bounded Concurrency & Clean Cancellation:** Acquires a single `heavy_sem` permit for the strip, respects `cancel_request(request_id)` (verified cancellation latency **`80.1 ms`**), and terminates child FFmpeg process trees with `0` orphans.

### Frontend (`VideoFilmstripTimeline.tsx`)
- Renders real `<img>` filmstrip tiles resolved via Tauri `assetProtocol` (`convertFileSrc`).
- Interactive pointer & keyboard (`role="slider"`, `aria-label="Trim start handle"` / `"Trim end handle"`, `ArrowLeft`/`ArrowRight`, `Shift` for coarse step) trim handles with dimmed out-of-range masks.
- Live playhead scrubber synchronized with `<video>` playback, `Preview range` (plays strictly `[trimStart, trimEnd]`), `Reset`, and millisecond-accurate duration readout.
- Graceful fallback banner when the built-in WebView2 `<video>` player lacks a codec (e.g., HEVC/MKV) while still allowing full FFmpeg filmstrip trimming and export.

---

## 2. Audio Waveform Canvas Editor Architecture

### Backend (`generate_audio_waveform`)
1. **Streaming Constant-Memory PCM Decoding:** Spawns `ffmpeg -i <source> -ac 1 -ar 8000 -f f32le pipe:1` (`CREATE_NO_WINDOW`) and reads raw 32-bit float samples in streaming chunks directly into `target_buckets` (`32..=2400`, default `240`) peak and RMS accumulators.
2. **O(buckets) RAM Footprint:** Even a **10-minute audio file** (`1,125.5 ms` cold) or 1-hour podcast never buffers the full PCM stream in memory.
3. **JSON Disk Caching:** Serializes `AudioWaveformResult` (`peaks`, `rms`, `durationSec`, `sampleRate`, `channels`) into the bounded disk cache (`0.62–1.28 ms` cache hit across MP3, WAV, FLAC, AAC, M4A, OGG, Opus).
4. **Silence & Corrupt Handling:** Pure silence produces `max_peak = 0.000` cleanly; corrupt files fail fast (`193.6 ms`) with clear English errors and `0` orphan processes.

### Frontend (`AudioWaveformEditor.tsx`)
- **Imperative `<canvas>` Renderer (`drawCanvas`):** Scales cleanly with `window.devicePixelRatio` via `ResizeObserver` and updates playhead smoothly inside `requestAnimationFrame` during playback without React re-render overhead.
- **Interactive Drag Selection & Handles:** Users can click-and-drag directly on the waveform to create a sub-second trim selection, drag start/end trim handles, hover to see live timestamp tooltips (e.g., `02:17.9`), zoom (`1x`+), `Play selection`, `Loop`, and `Reset`.
- **Keyboard Accessibility & Precision Inputs:** Synchronized numeric `Start (sec)` / `End (sec)` inputs with sub-second precision (e.g., `68.4` – `186.4`) and full keyboard focus rings.
