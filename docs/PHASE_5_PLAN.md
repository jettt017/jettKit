# Rencana Implementasi Fase 5 · Downloader (JettKit)

Dokumen ini adalah rencana teknis dan operasional untuk **Fase 5 · Downloader** berdasarkan [JettKit_Project_Plan.md](../JettKit_Project_Plan.md) (Bagian 2, 3, 4, dan 5) serta kondisi repositori terkini pasca **Fase 4.6 (Real-World Validation & PDFium Integration Audit)**.

> [!IMPORTANT]
> Dokumen ini disusun untuk ditinjau terlebih dahulu oleh pemilik proyek sebelum implementasi kode Fase 5 dimulai. **Jangan mulai implementasi Fase 5 sebelum ada persetujuan pemilik.**

---

## 1. Tujuan & Kriteria Kelulusan Fase 5

Mengacu pada Bagian 2, 4, dan 5 `JettKit_Project_Plan.md`:
1. **Analisis URL & Metadata Nyata (Lokal via `yt-dlp`)**:
   - Menerima URL HTTPS dari sumber yang didukung (**YouTube, TikTok, Instagram** untuk media yang diizinkan).
   - Menjalankan `yt-dlp --dump-single-json --no-playlist` (atau mode tervalidasi) untuk mengambil judul, durasi, uploader, thumbnail URL, serta daftar format/stream yang **benar-benar tersedia** (resolusi video, codec, bitrate audio, perkiraan ukuran file).
   - Tidak menjanjikan bahwa semua URL selalu dapat diunduh; tangani tautan tidak valid, media privat, pembatasan wilayah/usia, login wajib, atau rate-limit secara eksplisit dan ramah pengguna.
2. **Pemilihan Stream & Pengunduhan Berizin**:
   - Pilihan mode: **Video + Audio** (resolusi terbaik / 1080p / 720p / 480p sesuai ketersediaan aktual) atau **Audio Only** (MP3 / M4A / Opus).
   - Penggabungan stream terpisah (video + audio) otomatis memakai **FFmpeg lokal yang sudah ada di Fase 3** (`--ffmpeg-location`) agar tidak ada dependensi ganda.
   - Progress real-time (`percentage`, kecepatan unduh, ETA, tahap `downloading → merging → validating → completed`) dengan pembatasan frekuensi event 4–10 kali/detik.
3. **Keamanan, Privasi & Keandalan**:
   - **Tanpa shell** (`Command::new` argumen terpisah), **tanpa flag bebas dari UI**, validasi skema URL ketat (`https://` only, allowlist domain/ekstraktor).
   - **Jangan mengambil kredensial/cookie browser otomatis** (`--no-cookies-from-browser`).
   - **Jangan menyimpan cookie, token, atau query URL sensitif** di SQLite History maupun log (sanitasi URL sebelum disimpan).
   - Pembatalan bersih: hentikan process tree `yt-dlp` (+ `ffmpeg` anak jika sedang merge) via `ActiveProcessRegistry` dan bersihkan file sementara `.part` / `.jettkit-tmp-*` milik tugas tersebut.
   - **Isolasi kegagalan jaringan**: putus internet atau ketiadaan `yt-dlp` tidak boleh mengganggu fitur lokal (Image, Video, Audio, PDF Studio).
4. **Matriks Uji Per Platform (Kriteria Kelulusan Wajib)**:
   - Setiap platform target (YouTube, TikTok, Instagram) diuji dengan konten uji milik sendiri/berizin pada skenario: normal, jaringan lambat/terputus (retry), tautan salah, akses terbatas/privat, dan `yt-dlp` belum tersedia.
   - Platform yang belum lulus uji nyata diberi status **"Belum tersedia / Terbatas"** secara transparan di UI dan matriks dukungan.

---

## 2. Pemilihan & Manajemen Mesin Downloader

| Komponen | Pilihan | Peran & Keterangan |
|---|---|---|
| **Ekstraktor & Downloader** | **`yt-dlp` (Unlicense / Public Domain)** | Deteksi lazy lokal via `YT_DLP_PATH`, folder exe (`bin/yt-dlp.exe`), atau `PATH` Windows. Status & versi dilaporkan di `get_capabilities` (`Settings > Engines`). |
| **Muxing / Merge Stream** | **FFmpeg lokal (sudah terintegrasi di `engines/ffmpeg.rs`)** | Dipakai ulang untuk menggabungkan stream video+audio terpisah dan ekstraksi audio; tanpa distribusi FFmpeg kedua. |

---

## 3. Arsitektur & Kontrak Teknis

### 3.1 Backend Rust (`src-tauri/src/`)

| Modul | Tanggung Jawab Baru di Fase 5 |
|---|---|
| `engines/downloader.rs` *(baru)* | Deteksi lazy `yt-dlp` (`get_downloader_capabilities`), validasi & sanitasi URL HTTPS (`validate_and_sanitize_url`), `analyze_url` (JSON metadata + daftar format nyata, timeout terukur, `CREATE_NO_WINDOW`), `download_media` (runner `yt-dlp` dengan argumen terpisah, `--ffmpeg-location`, parser progres terstruktur, cek `cancel_flag`, terminasi process tree, pembersihan `.part`/temp, validasi output FFprobe & atomic rename). |
| `jobs/mod.rs` | Tambah cabang `download_media` ke `process_single_job` terintegrasi dengan `ActiveProcessRegistry` untuk pembatalan bersih, pelaporan progres/ETA, dan pencatatan ke SQLite `jobs` + `outputs` (URL tersanitasi). |
| `commands/mod.rs` & `lib.rs` | Perbarui `get_capabilities` (status aktual & versi `yt-dlp`), tambah command `analyze_download_url` dan `enqueue_download_job`. |

### 3.2 Frontend React + TypeScript (`src/`)

| Area | Perubahan |
|---|---|
| `services/types.ts`, `tauriAdapter.ts`, `demoAdapter.ts` | Tambah `DownloadAnalysisResult`, `DownloadFormatOption`, `DownloadJobOptions`, `analyzeDownloadUrl`, `enqueueDownloadJob`. Pertahankan simulasi berlabel Demo di `demoAdapter.ts` untuk browser. |
| `features/downloader/DownloaderView.tsx` | Input URL + Paste button, state analisis (`DelayedSkeleton`), pratinjau metadata (judul, durasi, platform, thumbnail), pemilih format/kualitas nyata dari hasil analisis, pemilih folder output native, peringatan jelas untuk URL tidak valid / akses terbatas / `yt-dlp` belum tersedia, serta tombol aksi spesifik ("Download video" / "Download audio"). |
| `features/home/HomeView.tsx` & `app/App.tsx` | Hubungkan alur "Paste URL" dari Home langsung ke `DownloaderView` dengan prefill URL & opsi analisis cepat. |

---

## 4. Urutan Kerja (Milestone)

1. **Milestone 5.1 — Fondasi `engines/downloader.rs` (Deteksi `yt-dlp`, Validasi URL & `analyze_url`)**
   - Implementasi deteksi lazy `yt-dlp`, validasi/sanitasi URL HTTPS, parser metadata & daftar format nyata, serta error taxonomy terpisah (`invalid_url`, `unsupported_platform`, `network_error`, `access_restricted`, `engine_unavailable`, `cancelled`).
   - Unit & integration tests untuk validasi URL, sanitasi query sensitif, dan perilaku graceful saat `yt-dlp` absen.
2. **Milestone 5.2 — Engine Pengunduhan, Merge FFmpeg, Progres & Clean Cancellation**
   - Implementasi `download_media` dengan `CREATE_NO_WINDOW`, `--ffmpeg-location`, parsing progres real-time, terminasi process tree saat batal, pembersihan `.part`/temp, validasi output via FFprobe, dan atomic rename tanpa menimpa file yang sudah ada.
3. **Milestone 5.3 — Integrasi Worker Queue, IPC & `DownloaderView.tsx`**
   - Hubungkan `jobs/mod.rs`, `commands/mod.rs`, `tauriAdapter.ts`, `demoAdapter.ts`, `DownloaderView.tsx`, dan alur Paste URL di `HomeView.tsx`.
4. **Milestone 5.4 — Uji Matriks Per Platform, Edge Cases Jaringan & Audit Fase 5**
   - Uji nyata per platform (YouTube, TikTok, Instagram) pada konten berizin: normal, jaringan lambat/putus + retry, tautan salah, akses terbatas/privat, dan `yt-dlp` absen; pastikan fitur lokal tetap berjalan saat offline.
   - Full regression `cargo test`, `npm run build`, `cargo build --release`, dan dokumentasi matriks dukungan aktual.

---

## 5. Risiko & Mitigasi

- **Perubahan ekstraktor platform (YouTube/TikTok/Instagram)**: Gunakan `yt-dlp` versi terbaru yang terdeteksi lokal; tampilkan pesan error yang jelas dan jangan mengklaim dukungan 100% permanen.
- **Kebocoran kredensial/query sensitif**: Larang `--cookies-from-browser`, bersihkan parameter query sensitif (`token`, `sig`, `key`, `auth`, `expires`) sebelum menulis ke SQLite History atau log.
- **Orphan process saat pembatalan**: Daftarkan PID `yt-dlp` ke `ActiveProcessRegistry` dan hentikan seluruh process tree (`taskkill /PID ... /T /F`) saat `cancel_job` dipanggil.
- **Blokir fitur lokal saat offline**: Semua operasi lokal (Image/Video/Audio/PDF) tetap independen; `analyze_download_url` memiliki timeout dan tidak memblokir worker antrean.

---

## 6. Daftar Konfirmasi Pemilik Sebelum Mulai Implementasi

1. Apakah strategi deteksi lokal `yt-dlp` (via `YT_DLP_PATH` / `bin/yt-dlp.exe` / `PATH`, tanpa membundel binary besar ke repo Git) sudah sesuai?
2. Untuk platform yang memerlukan login/cookie (misal sebagian konten Instagram/TikTok), apakah di v1.0 cukup menampilkan status **"Akses terbatas / memerlukan login (tidak didukung di v1.0)"** tanpa fitur impor cookie?
3. Apakah format output default **MP4 (H.264/AAC bila tersedia)** untuk Video dan **MP3 / M4A** untuk Audio Only sudah sesuai?
