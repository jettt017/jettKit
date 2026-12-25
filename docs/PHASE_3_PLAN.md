# Rencana Implementasi Fase 3 · Video, Audio, dan Gambar (JettKit)

Dokumen ini adalah rencana teknis dan operasional untuk **Fase 3 · Video, audio dan gambar** berdasarkan [JettKit_Project_Plan.md](../JettKit_Project_Plan.md) serta kondisi repositori pasca-audit akhir Fase 2.

> [!IMPORTANT]
> Dokumen ini disusun untuk ditinjau terlebih dahulu oleh pemilik proyek sebelum implementasi kode Fase 3 dimulai.

---

## 1. Tujuan & Kriteria Kelulusan Fase 3

Mengacu pada Bagian 5 `JettKit_Project_Plan.md`:
1. **Lengkapi Image Studio**: dukung konversi/kompresi/resize native ke **WebP, JPEG (dengan pengisian latar alpha), dan PNG (lossless)** dengan tetap menjaga file sumber utuh.
2. **Integrasikan FFprobe & FFmpeg**: deteksi binary lokal/sidecar, inspeksi metadata nyata (durasi, resolusi, codec, bitrate audio/video, deteksi ada/tidaknya stream audio), pelaporan progres real-time (`-progress pipe:1`), estimasi target MB, dan pembatalan bersih tanpa meninggalkan proses anak (*orphan process*).
3. **Tambahkan operasi Video & Audio**:
   - **Video Studio**: Compress (target MB dengan kalkulasi bitrate & peringatan jika tidak layak), Convert (MP4 H.264+AAC, H.265+AAC, WebM VP9), Trim (start/end tervalidasi terhadap durasi), Merge (dengan pemeriksaan kompatibilitas codec/resolusi/FPS sebelum gabung), dan Extract Audio.
   - **Audio Studio**: Convert (MP3, WAV, FLAC, AAC/M4A, OGG), Compress/Bitrate preset, Trim (validasi batas durasi), dan Merge.
4. **Fallback CPU & Pengaturan Beban**: hormati pengaturan `hardwareAcceleration` (`auto` vs `cpu_only`) dengan fallback otomatis ke encoder CPU (`libx264`/`libx265`) bila NVENC/QSV/AMF gagal atau tidak tersedia, serta hormati `maxConcurrency` / batas tugas berat.
5. **Validasi & Pengukuran**: setiap output tervalidasi (non-zero bytes, header/stream terbaca oleh FFprobe) sebelum atomic rename; catat penyimpangan ukuran terhadap target MB, durasi, sinkronisasi audio, dan pemakaian RAM pada kumpulan uji.

---

## 2. Arsitektur & Kontrak Teknis

### 2.1 Backend Rust (`src-tauri/src/`)

| Modul | Tanggung Jawab Baru di Fase 3 |
|---|---|
| `engines/image.rs` | Tambah encoder native **JPEG** (flatten RGBA ke warna `jpeg_background` hex sebelum encode) dan **PNG** (lossless), plus validasi header/dimensi masing-masing format sebelum atomic rename. |
| `engines/ffmpeg.rs` *(baru)* | Penemuan binary `ffmpeg.exe` & `ffprobe.exe` (sidecar / PATH tervalidasi), eksekusi `Command::new` langsung **tanpa shell** (`CREATE_NO_WINDOW` di Windows), parsing JSON `ffprobe`, streaming `-progress pipe:1` (`out_time_us` → persen & ETA), terminasi proses anak saat `cancel_flag` aktif, dan pembersihan file sementara `.jettkit-tmp-*`. |
| `engines/video.rs` *(baru)* | Kalkulasi bitrate target MB (memperhitungkan durasi, ada/tidaknya audio, overhead muxing, serta peringatan *infeasible* bila bitrate video terlalu rendah), preset H.264/H.265/VP9, probing hardware encoder (`h264_nvenc`, `h264_qsv`, `h264_amf`) dengan fallback otomatis ke `libx264`, operasi `compress`, `convert`, `trim`, `merge` (cek kompatibilitas), dan `extract_audio`. |
| `engines/audio.rs` *(baru)* | Operasi `convert`, `compress`, `trim` (validasi `start < end <= duration`), dan `merge` menggunakan FFmpeg dengan validasi output FFprobe. |
| `jobs/mod.rs` | Perluas `process_single_job` untuk menangani `image_convert` (WebP/JPEG/PNG), `video_compress`, `video_convert`, `video_trim`, `video_merge`, `video_extract_audio`, `audio_convert`, `audio_trim`, `audio_merge`. Simpan handle proses aktif agar `cancel_job` langsung menghentikan `ffmpeg.exe` dan membersihkan file sementara. |
| `commands/mod.rs` | Perbarui `get_capabilities` (status aktual `ffmpeg`/`ffprobe` + versi), perluas `inspect_input` (memanggil `ffprobe` untuk video/audio agar mengembalikan `durationSec`, `width`, `height`, `audioBitrateKbps`, `hasAudio`, `codec`), tambah command `enqueue_video_job`, `enqueue_audio_job`, dan `check_merge_compatibility`. |
| `storage/mod.rs` & `migrations/` | Evaluasi migrasi `002_phase3_media.sql` (jika diperlukan kolom metadata tambahan seperti `target_bytes` / `deviation_pct` / `encoder_used` atau cukup di `options_json` + `outputs` metadata). |

### 2.2 Frontend React + TypeScript (`src/`)

| Area | Perubahan |
|---|---|
| `services/types.ts` & `services/tauriAdapter.ts` | Tambah `pickVideoFile`, `pickAudioFile`, `pickMultipleMediaFiles`, `enqueueVideoJob`, `enqueueAudioJob`, `checkMergeCompatibility`; perluas `InspectedInput` (`hasAudio`, `videoCodec`, `audioCodec`, `fps`). |
| `features/image/ImageStudioView.tsx` | Aktifkan tombol format `JPEG` dan `PNG` pada mode native (`isNative`), pertahankan peringatan alpha flattening saat memilih JPEG. |
| `features/video/VideoStudioView.tsx` | Hubungkan ke `pickVideoFile` + `inspectPath` (FFprobe nyata), tampilkan durasi/codec/resolusi/audio, kalkulasi target MB dengan warning bila tidak layak, dukung mode `compress`, `convert`, `trim`, `merge`, `extract_audio`, serta picker folder output native. |
| `features/audio/AudioStudioView.tsx` | Hubungkan ke `pickAudioFile` + `inspectPath`, validasi trim terhadap durasi asli, dukung format MP3/WAV/FLAC/AAC/OGG, dan picker folder output native. |
| `features/queue/QueueView.tsx` & `App.tsx` | Tampilkan progres real-time & ETA dari FFmpeg, notifikasi bila ukuran hasil melebihi target MB, serta dukungan retry/cancel yang membersihkan proses anak. |

---

## 3. Urutan Kerja (Milestone)

1. **Milestone 3.1 — Image Studio Lengkap (JPEG & PNG Native)**
   - Implementasi encode & validasi JPEG (dengan alpha fill) dan PNG di `engines/image.rs`.
   - Aktifkan pilihan JPEG/PNG di `ImageStudioView.tsx` mode native.
   - Tambah integration test PNG→JPEG (alpha flattened) dan PNG→PNG (resize/lossless).
2. **Milestone 3.2 — Fondasi FFprobe & FFmpeg Runner + Pembatalan Bersih**
   - Implementasi `engines/ffmpeg.rs` (resolusi binary, `ffprobe` JSON, runner progres `-progress pipe:1`, kill proses anak saat cancel, `CREATE_NO_WINDOW`).
   - Perbarui `get_capabilities` dan `inspect_input` untuk video/audio.
   - Uji unit & integrasi inspeksi video/audio nyata serta pembatalan di tengah proses tanpa orphan process.
3. **Milestone 3.3 — Video Studio Native (Compress Target MB, Convert, Trim, Merge, Extract Audio)**
   - Implementasi `engines/video.rs` termasuk deteksi HW encoder + fallback CPU (`libx264`) dan pengecekan kompatibilitas Merge.
   - Hubungkan `VideoStudioView.tsx` dan `tauriAdapter.ts`.
   - Tambahkan notifikasi deviasi target MB bila hasil melebihi target.
4. **Milestone 3.4 — Audio Studio Native (Convert, Compress, Trim, Merge)**
   - Implementasi `engines/audio.rs` dengan validasi batas durasi trim.
   - Hubungkan `AudioStudioView.tsx` dan `tauriAdapter.ts`.
5. **Milestone 3.5 — Verifikasi, Benchmark & Audit Fase 3**
   - Jalankan seluruh matriks uji minimum Fase 3 (PNG transparan ke WebP/JPEG, video panjang/tanpa audio/target terlalu kecil, audio trim di luar durasi, cancel saat FFmpeg aktif lalu restart).
   - Ukur ukuran hasil vs target MB, durasi, sinkronisasi audio, pemakaian RAM, dan verifikasi `cargo test`, `npm run build`, `cargo build --release`.

---

## 4. Risiko & Mitigasi

- **Binary FFmpeg/FFprobe tidak ditemukan di mesin pengguna**: `get_capabilities` melaporkan status `unavailable` dengan pesan jelas di UI tanpa crash; operasi Video/Audio dinonaktifkan secara anggun sementara Image Studio lokal tetap berjalan.
- **Hardware encoder gagal di GPU tertentu**: Tangkap exit code non-zero pada percobaan HW encoder saat `hardwareAcceleration = "auto"`, log alasan, dan otomatis fallback ke CPU (`libx264`) dalam tugas yang sama.
- **Orphan `ffmpeg.exe` saat cancel atau app exit**: Simpan `Child` handle / PID dalam struktur sinkronisasi di `JobManager`, panggil `kill()` + `wait()` saat cancel, dan bersihkan file `.jettkit-tmp-*` sebelum melaporkan status `cancelled`.
- **Target MB tidak realistis**: Validasi bitrate minimum sebelum encode dimulai; tampilkan peringatan jelas di UI dan catat penyimpangan hasil aktual setelah selesai.

---

## 5. Daftar Konfirmasi Pemilik Sebelum Mulai Implementasi

1. Apakah strategi binary FFmpeg/FFprobe untuk pengembangan Fase 3 menggunakan binary lokal yang sudah terpasang di PATH Windows terlebih dahulu (sebelum bundling sidecar di Fase 7)?
2. Apakah ruang lingkup operasi Video (`compress`, `convert`, `trim`, `merge`, `extract_audio`) dan Audio (`convert`, `compress`, `trim`, `merge`) sudah sesuai prioritas?
