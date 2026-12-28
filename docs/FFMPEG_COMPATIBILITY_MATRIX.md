# FFmpeg & FFprobe Compatibility Matrix — JettKit (`v1.0.0-rc.2` Baseline)

**Tanggal Audit:** 28 Desember 2026 (WIB · Phase 7.7.3 / Milestone 7.7.3.1)  
**Baseline Kode:** Commit `8d2e785` (`v1.0.0-rc.2`, Windows x64)  
**Cakupan Audit:** Seluruh pemanggilan `ffmpeg` dan `ffprobe` di `src-tauri/src/` (`engines/ffmpeg.rs`, `engines/video.rs`, `engines/audio.rs`, `engines/downloader.rs`, `commands/mod.rs`, `jobs/mod.rs`), integration tests (`src-tauri/tests/*.rs`), dan skrip validasi (`scripts/prepare-sidecars.ps1`).

> [!NOTE]
> Dokumen ini mencatat **kebutuhan aktual berdasarkan kode sumber JettKit**, bukan asumsi teoritis. Setiap encoder, decoder, muxer, demuxer, filter, protokol, dan akselerasi perangkat keras yang tercantum di bawah ini merujuk langsung ke file dan fungsi yang memanggilnya.

---

## 1. Ringkasan Modul yang Menggunakan FFmpeg / FFprobe

| Modul / File | Menggunakan `ffmpeg.exe` | Menggunakan `ffprobe.exe` | Peran Aktual |
| --- | :---: | :---: | --- |
| `src-tauri/src/engines/ffmpeg.rs` | Ya | Ya | Discovery bundled-first, `-version`, `-encoders`, `probe_media`, runner streaming `-progress pipe:1`, HW accel auto + CPU fallback, Win32 process-tree cancel. |
| `src-tauri/src/engines/video.rs` | Ya | Ya | Video Studio: `compress` (target MB), `convert`, `trim`, `merge` (stream copy & re-encode), `extract_audio`, validasi output. |
| `src-tauri/src/engines/audio.rs` | Ya | Ya | Audio Studio: `convert`, `compress`, `trim`, `merge`, `loudnorm`, resample/channels, validasi output. |
| `src-tauri/src/engines/downloader.rs` | Ya *(via `yt-dlp --ffmpeg-location`)* | Ya *(langsung)* | Merge video+audio MP4 (`--merge-output-format mp4`), ekstraksi audio (`-x --audio-format mp3/m4a/opus`), dan validasi pasca-unduh via `ffprobe`. |
| `src-tauri/src/commands/mod.rs` | Tidak langsung | Ya *(via `probe_media`)* | `get_capabilities` (status & versi FFmpeg), `inspect_input` (video/audio metadata), guard ketersediaan FFmpeg sebelum enqueue job. |
| `src-tauri/src/jobs/mod.rs` | Tidak langsung | Tidak langsung | Membaca pengaturan `hardwareAcceleration` (`auto`/`cpu_only`), meneruskan `get_ffmpeg_binaries()` ke downloader & `ActiveProcessRegistry` ke worker. |
| `src-tauri/src/engines/image.rs` | **Tidak** | **Tidak** | 100% Rust native (`image 0.25` + `webp 0.3`). |
| `src-tauri/src/engines/pdf.rs` | **Tidak** | **Tidak** | 100% Rust `lopdf 0.48` + `pdfium-render 0.8` (`pdfium.dll`). |
| `src-tauri/tests/*.rs` & `audio.rs` tests | Ya | Ya | Membuat fixture media sintetis deterministik menggunakan `-f lavfi` (`testsrc`, `testsrc2`, `color`, `sine`, `anullsrc`) serta menguji seluruh fitur. |

---

## 2. Resolusi Binary, Metadata Inspection & Progress Tracking

### 2.1 Binary Discovery & Verifikasi (`engines/ffmpeg.rs`)
- **Urutan pencarian (bundled-first):**
  1. `<exe_dir>\bin\ffmpeg.exe` & `ffprobe.exe` (`FfmpegBinarySource::BundledBin`)
  2. `<exe_dir>\resources\bin\` dan `<exe_dir>\resources\sidecars\` (`FfmpegBinarySource::BundledResources`)
  3. System `PATH` (`FfmpegBinarySource::SystemPath`, fallback dev)
- **Eksekusi:** `std::process::Command::new(binary_path)` dengan `CREATE_NO_WINDOW` (`0x0800_0000`), tanpa shell (`cmd.exe`/`powershell`).
- **Verifikasi startup (lazy via `OnceLock`):**
  - `ffmpeg.exe -version` dan `ffprobe.exe -version` (parsing token ke-3 baris pertama: `ffmpeg version <ver>`).
  - Deteksi khusus error shared DLL Windows: `0xC0000135` (`STATUS_DLL_NOT_FOUND`), `0xC0000139` (`STATUS_ENTRYPOINT_NOT_FOUND`), `0xC000007B` (`STATUS_INVALID_IMAGE_FORMAT`) → dipetakan ke `FfmpegProbeStatus::DllMissing`.

### 2.2 Metadata Inspection (`probe_media_with_binary`)
- **Perintah aktual:**
  ```text
  ffprobe.exe -v error -print_format json -show_format -show_streams <input_path>
  ```
- **Field JSON yang diparsing:**
  - `format`: `format_name`, `duration`, `size`, `bit_rate`
  - `streams[]`: `codec_type` (`video`/`audio`), `codec_name`, `width`, `height`, `avg_frame_rate`, `r_frame_rate`, `bit_rate`, `sample_rate`, `channels`, `duration`
- **Ekstensi input yang diarahkan ke `probe_media` di `commands/mod.rs` (`inspect_input`):**
  - Video: `.mp4`, `.mov`, `.mkv`, `.webm`, `.avi`, `.m4v`, `.flv`, `.wmv`
  - Audio: `.mp3`, `.wav`, `.flac`, `.aac`, `.m4a`, `.ogg`, `.opus`, `.wma`

### 2.3 Progress Tracking & Cancellation (`run_ffmpeg_streaming_with_binary`)
- **Flag global wajib yang selalu ditambahkan di awal argumen `ffmpeg.exe`:**
  ```text
  -hide_banner -nostats -loglevel error -progress pipe:1
  ```
- **Parser stdout (`pipe:1`):**
  - Membaca baris `out_time_us=<i64>` (fallback `out_time_ms=<i64>` bila `out_time_us == 0`), `speed=<str>`, dan `progress=<continue|end>`.
  - Menghitung persentase (`0..=99`, `99` saat `progress=end`) dan ETA detik berdasarkan `expected_duration_sec` dan `elapsed_sec`.
- **Stderr:** Di-drain di thread terpisah agar tidak terjadi deadlock pipe buffer Windows.
- **Pembatalan:** Watcher thread (polling 20 ms) + `ActiveProcessRegistry::terminate_job` memanggil Win32 `CreateToolhelp32Snapshot` + `TerminateProcess` untuk menghentikan seluruh process tree dan menghapus file sementara `.jettkit-tmp-*`.

---

## 3. Inventaris Lengkap Argumen Command & Preset Aktual

### 3.1 Video Studio (`src-tauri/src/engines/video.rs`)

| Operasi | Pola Argumen Aktual (setelah flag progress global) | Catatan |
| --- | --- | --- |
| **`compress`** | `-y -i <src> [-vf scale=-2:'min(1080\|720\|480,ih)'] -c:v <enc> -b:v <V>k -maxrate <1.15V>k -bufsize <2V>k [encoder opts] [-pix_fmt yuv420p] [-c:a aac\|libopus -b:a <A>k \| -an] [-movflags +faststart] <tmp>` | Target bitrate `V = round((target_mb * 8000 * 0.94 / dur) - audio_kbps)`, minimal 150 kbps. Audio bitrate clamp `64..=320` kbps. `-pix_fmt yuv420p` dan `-movflags +faststart` hanya untuk non-VP9 (`mp4`). |
| **`convert`** | `-y -i <src> [-vf ...] -c:v <enc> [CRF/CQ + preset opts] [-pix_fmt yuv420p] [-c:a aac\|libopus -b:a <A>k \| -an] [-movflags +faststart] <tmp>` | Output `.mp4` (H.264/H.265) atau `.webm` (VP9). |
| **`trim`** | `-y [-ss <start:.3>] -i <src> [-t <dur:.3>] [-vf ...] -c:v <enc> ... <tmp>` | Fast input seeking (`-ss` sebelum `-i`), durasi `-t` setelah `-i`. |
| **`extract_audio`** | `-y -i <src> -vn -c:a libmp3lame -b:a <A>k <tmp.mp3>` atau `-y -i <src> -vn -c:a aac -b:a <A>k -movflags +faststart <tmp.m4a>` | Format `.mp3` jika `codec == "webm_vp9" \|\| "mp3"`, selain itu `.m4a`. |
| **`merge` (stream copy)** | `-y -f concat -safe 0 -i <.jettkit-tmp-concat-{id}.txt> -c copy [-movflags +faststart] <tmp>` | Dipakai bila semua klip kompatibel (codec video, resolusi, FPS ±0.5, ada/tidaknya audio, codec audio sama). Ekstensi mempertahankan klip pertama (`mp4`/`mkv`/`mov`/`webm`). |
| **`merge` (re-encode)** | `-y -i <p0> -i <p1> ... -filter_complex "<graph>" -map [outv] [-map [outa]] -c:v <enc> [quality/preset opts] [-pix_fmt yuv420p] [-c:a aac\|libopus -b:a <A>k \| -an] [-movflags +faststart] <tmp>` | Filter graph menormalisasi resolusi (`scale` + `pad` + `setsar=1`), FPS (`fps`), pixel format (`format=yuv420p`), audio (`aresample=async=1:first_pts=0,aformat=sample_rates=48000:channel_layouts=stereo` atau `anullsrc` + `atrim` + `asetpts=PTS-STARTPTS` untuk klip bisu), lalu `concat=n=N:v=1:a=1\|0`. |

**Pemetaan Preset & Rate-Control per Video Encoder (`video.rs`):**

| Encoder | Mode `compress` (Target MB) | Mode `convert` / `trim` / `merge` (Quality) |
| --- | --- | --- |
| `libx264` | `-b:v`, `-maxrate`, `-bufsize`, `-preset` (`fast`→`veryfast`, `balanced`→`medium`, `high`→`slow`) | `-crf` (`fast`→`25`, `balanced`→`22`, `high`→`19`), `-preset` (`veryfast`/`medium`/`slow`) |
| `libx265` | `-b:v`, `-maxrate`, `-bufsize`, `-preset` (`veryfast`/`medium`/`slow`) | `-crf` (`fast`→`28`, `balanced`→`25`, `high`→`22`), `-preset` (`veryfast`/`medium`/`slow`) |
| `libvpx-vp9` | `-b:v`, `-maxrate`, `-bufsize`, `-deadline good -cpu-used 2` | `-crf 30 -b:v 0 -deadline good -cpu-used 2` |
| `h264_nvenc` / `hevc_nvenc` | `-b:v`, `-maxrate`, `-bufsize`, `-preset p4` | `-preset p4 -cq 23` |
| `h264_qsv` / `hevc_qsv` / `vp9_qsv` | `-b:v`, `-maxrate`, `-bufsize` *(tanpa flag preset khusus)* | Default encoder *(tanpa flag preset/cq khusus)* |
| `h264_amf` / `hevc_amf` | `-b:v`, `-maxrate`, `-bufsize` *(tanpa flag preset khusus)* | Default encoder *(tanpa flag preset/cq khusus)* |

### 3.2 Audio Studio (`src-tauri/src/engines/audio.rs`)

| Operasi | Pola Argumen Aktual (setelah flag progress global) |
| --- | --- |
| **`convert` / `compress`** | `-y -i <src> -vn [-af loudnorm] [-ar <8000..=192000>] [-ac <1\|2>] <codec_args> <tmp>` |
| **`trim`** | `-y -ss <start:.3> -to <end:.3> -i <src> -vn [-af loudnorm] [-ar ...] [-ac ...] <codec_args> <tmp>` |
| **`merge`** | `-y -i <p0> -i <p1> ... -filter_complex "[0:a][1:a]...concat=n=N:v=0:a=1[,loudnorm][aout]" -map [aout] [-ar ...] [-ac ...] <codec_args> <tmp>` |

**Pemetaan `codec_args` Audio (`AudioFormat::codec_args`):**
- `mp3`: `-c:a libmp3lame -b:a <32..=512>k` (default `compress`: 128k, `convert`: 320k)
- `wav`: `-c:a pcm_s16le`
- `flac`: `-c:a flac -compression_level 8`
- `m4a` (`aac`): `-c:a aac -b:a <32..=512>k -movflags +faststart` (default `compress`: 128k, `convert`: 256k)
- `ogg` (`vorbis`): `-c:a libvorbis -b:a <32..=512>k` (default `compress`: 128k, `convert`: 192k)

### 3.3 Downloader (`src-tauri/src/engines/downloader.rs`)
- `yt-dlp.exe` dipanggil dengan `--ffmpeg-location <dir_ffmpeg>`:
  - **Video mode:** `--merge-output-format mp4` (menggabungkan stream video+audio terpisah seperti `avc1+mp4a`, `vp9+opus`, `av01+opus` ke kontainer MP4; FFmpeg melakukan remux atau transcode audio/video bila kontainer membutuhkan).
  - **AudioOnly mode:** `-x --audio-format <mp3|m4a|opus> --audio-quality 0` (FFmpeg mengekstrak & mengodekan ke `libmp3lame` / `aac` / `libopus` serta membungkus ke kontainer `.mp3`, `.m4a`, `.opus`).
- Pasca-unduh, JettKit memanggil `ffprobe.exe` secara langsung (`probe_media_with_binary`) untuk memverifikasi stream & metadata sebelum atomic rename.

---

## 4. Matriks Hardware Acceleration & CPU Fallback (Sesuai Kode Aktual)

Pemeriksaan kode aktual (`src-tauri/src/engines/ffmpeg.rs`, baris 58–82 & 564–638):

| Mekanisme HW Accel | Digunakan di Kode Aktual? | Daftar Encoder / Detail Implementasi | Pustaka / Header Build FFmpeg |
| --- | :---: | --- | --- |
| **NVIDIA NVENC** | **Ya** | `h264_nvenc`, `hevc_nvenc` (prioritas #1 pada `Auto`) | `nv-codec-headers` (`--enable-ffnvcodec`, MIT, header-only; memuat `nvEncodeAPI64.dll` runtime dari driver) |
| **Intel Quick Sync (QSV)** | **Ya** | `h264_qsv`, `hevc_qsv`, `vp9_qsv` (prioritas #2 untuk H.264/H.265, #1 untuk VP9) | `libvpl` (`--enable-libvpl`, MIT; dispatcher runtime Intel GPU) |
| **AMD AMF** | **Ya** | `h264_amf`, `hevc_amf` (prioritas #3 untuk H.264/H.265) | `AMF` headers (`--enable-amf`, MIT, header-only; memuat `amfrt64.dll` runtime dari driver) |
| **Direct3D 11 (`d3d11va`)** | **Tidak** | Tidak ada flag `-hwaccel d3d11va` di seluruh codebase. | Tidak wajib untuk v1.0 *(built-in Windows SDK bila dibiarkan default)*. |
| **DXVA2 (`dxva2`)** | **Tidak** | Tidak ada flag `-hwaccel dxva2` di seluruh codebase. | Tidak wajib untuk v1.0. |
| **Windows MediaFoundation (`*_mf`)** | **Tidak** | `h264_mf` / `hevc_mf` tidak tercantum di `VideoCodecFamily::hw_candidates()`. | Tidak wajib untuk v1.0. |

**Perilaku CPU Fallback (`resolve_encoder_plan` & `run_ffmpeg_with_encoder_plan`):**
1. Mode `HardwareAccelMode::Auto`: memilih **maksimal 1** HW encoder teratas yang terdeteksi dari `ffmpeg -hide_banner -encoders` sesuai urutan prioritas (`nvenc` → `qsv` → `amf`), lalu selalu menambahkan CPU encoder dari **codec family yang sama** di akhir plan:
   - `H264` → `[<hw_h264>, "libx264"]`
   - `H265` → `[<hw_h265>, "libx265"]`
   - `Vp9` → `[<hw_vp9>, "libvpx-vp9"]`
2. Mode `HardwareAccelMode::CpuOnly`: langsung `["libx264"]`, `["libx265"]`, atau `["libvpx-vp9"]`.
3. Jika percobaan HW encoder gagal saat runtime (mis. driver GPU tidak tersedia atau input tidak didukung HW), file sementara dihapus (`cleanup_temp_file`), alasan dicatat ke `fallback_reason`, dan eksekusi otomatis diulang dengan CPU encoder tanpa mengubah codec keluaran.

---

## 5. Matriks Kebutuhan Komponen FFmpeg untuk Custom Build Minimal

### 5.1 Encoders

| Kategori | Encoder | Prioritas | Sumber / External Lib | Dipakai Oleh |
| --- | --- | --- | --- | --- |
| Video CPU | `libx264` | **Wajib (Produksi)** | `x264` (GPL-2.0-or-later) | `video.rs` (H.264), semua integration tests |
| Video CPU | `libx265` | **Wajib (Produksi)** | `x265` (GPL-2.0-or-later) | `video.rs` (H.265/HEVC) |
| Video CPU | `libvpx_vp9` (`libvpx-vp9`) | **Wajib (Produksi)** | `libvpx` (BSD-3-Clause) | `video.rs` (WebM VP9) |
| Video HW | `h264_nvenc`, `hevc_nvenc` | **Wajib (Produksi)** | `nv-codec-headers` (MIT) | `ffmpeg.rs` / `video.rs` |
| Video HW | `h264_qsv`, `hevc_qsv`, `vp9_qsv` | **Wajib (Produksi)** | `libvpl` (MIT) | `ffmpeg.rs` / `video.rs` |
| Video HW | `h264_amf`, `hevc_amf` | **Wajib (Produksi)** | `AMF` headers (MIT) | `ffmpeg.rs` / `video.rs` |
| Audio | `aac` | **Wajib (Produksi)** | Built-in FFmpeg (native) | `video.rs`, `audio.rs` (M4A), `downloader.rs` |
| Audio | `libmp3lame` | **Wajib (Produksi)** | `lame` (LGPL-2.0-or-later) | `audio.rs` (MP3), `video.rs` (`extract_audio`), `downloader.rs` |
| Audio | `libopus` | **Wajib (Produksi)** | `opus` (BSD-3-Clause) | `video.rs` (WebM), `downloader.rs` (`--audio-format opus`) |
| Audio | `libvorbis` | **Wajib (Produksi)** | `libvorbis` + `libogg` (BSD-3-Clause) | `audio.rs` (`AudioFormat::Ogg`) — *temuan audit: sebelumnya belum dicek di `prepare-sidecars.ps1`* |
| Audio | `flac` | **Wajib (Produksi)** | Built-in FFmpeg (native) | `audio.rs` (`AudioFormat::Flac`) |
| Audio | `pcm_s16le` | **Wajib (Produksi)** | Built-in FFmpeg (native) | `audio.rs` (`AudioFormat::Wav`), unit tests |
| Image | `libwebp` | **Opsional / Legacy Check** | `libwebp` (BSD-3-Clause) | **Tidak dipakai** di `src-tauri/src/` (Image Studio pakai Rust `webp 0.3`), namun saat ini dicek di `scripts/prepare-sidecars.ps1`. |

### 5.2 Decoders
- **Video:** `h264`, `hevc`, `vp8`, `vp9`, `libdav1d` *(AV1 software decoder — penting untuk video YouTube/TikTok modern yang menggunakan `av01`)*, `mpeg4`, `msmpeg4v1/v2/v3`, `flv`, `wmv1`, `wmv2`, `wmv3`, `vc1`, `mpeg2video`, `mpeg1video`, `mjpeg`, `png`, `rawvideo`, `wrapped_avframe` (untuk `lavfi`).
- **Audio:** `aac`, `mp3`, `mp3float`, `opus` (`libopus` / native `opus`), `vorbis`, `flac`, `pcm_s16le`, `pcm_s16be`, `pcm_s24le`, `pcm_s32le`, `pcm_u8`, `pcm_f32le`, `pcm_f64le`, `wmav1`, `wmav2`, `alac`, `ac3`, `eac3`, `dts`.
- **Pendekatan Konfigurasi:** Membiarkan decoder built-in FFmpeg aktif secara default (zero external lib overhead, kecuali `libdav1d` BSD-2-Clause dan `zlib` Zlib untuk PNG/compressed headers) adalah pendekatan paling aman agar semua input pengguna di `inspect_input` (`.mp4`, `.mov`, `.mkv`, `.webm`, `.avi`, `.m4v`, `.flv`, `.wmv`, `.mp3`, `.wav`, `.flac`, `.aac`, `.m4a`, `.ogg`, `.opus`, `.wma`) dapat didekode tanpa regresi.

### 5.3 Muxers, Demuxers & Input Devices
- **Muxers Wajib:** `mp4`, `mov`, `matroska`, `webm`, `ipod` (M4A), `mp3`, `wav`, `flac`, `ogg`, `opus`, `null`.
- **Demuxers Wajib:** `mov` (`mov,mp4,m4a,3gp,3g2,mj2`), `matroska` (`matroska,webm`), `avi`, `flv`, `asf` (`wmv`/`wma`), `mp3`, `wav`, `flac`, `aac`, `ogg`, `concat` (`-f concat -safe 0`), `mpegts` (fragmen HLS/DASH), `image2`, `mjpeg`, `png_pipe`.
- **Input Devices (`libavdevice`):** `lavfi` **WAJIB** untuk seluruh integration tests (`cargo test` menggunakan `-f lavfi -i testsrc/testsrc2/color/sine/anullsrc`). Device lain (`dshow`, `gdigrab`, `vfwcap`) tidak dipakai.

### 5.4 Filters (`libavfilter`)
- **Wajib Produksi (`video.rs` & `audio.rs`):**
  - Video: `scale`, `pad`, `setsar`, `fps`, `format`, `concat`, `null`, `buffersrc`, `buffersink`
  - Audio: `aresample`, `aformat`, `anullsrc`, `atrim`, `asetpts`, `concat`, `loudnorm`, `anull`, `abuffersrc`, `abuffersink`
- **Wajib Test Suite (`src-tauri/tests/*.rs` & `audio.rs` tests):**
  - `testsrc`, `testsrc2`, `color`, `sine`, `anullsrc`

### 5.5 Protocols (`libavformat`)
- **Wajib:** `file` (baca/tulis berkas lokal), `pipe` (`-progress pipe:1` dan piping internal), `concat` (dukungan concat), `crypto` (opsional, untuk segmen HLS lokal jika `yt-dlp` meneruskan manifest).
- **Tidak Diperlukan untuk v1.0:** `rtmp`, `rtsp`, `srt`, `rist`, `ssh`, `zmq`, `smb`, `ftp`, `gopher`. JettKit tidak melakukan streaming jaringan melalui FFmpeg (seluruh unduhan jaringan ditangani `yt-dlp` lewat Python/`curl_cffi`).

### 5.6 BSFs (Bitstream Filters) & Parsers
- Pertahankan parser standar (`h264`, `hevc`, `vp8`, `vp9`, `av1`, `aac`, `mpegaudio`, `opus`, `vorbis`, `flac`) dan BSF standar (`aac_adtstoasc`, `h264_mp4toannexb`, `hevc_mp4toannexb`, `extract_extradata`, `null`) yang digunakan saat remux/merge MP4 oleh `yt-dlp` dan `video.rs` stream copy.
