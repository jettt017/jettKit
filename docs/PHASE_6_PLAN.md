# Rencana Implementasi Fase 6 · Beta, Performa & Aksesibilitas (JettKit)

Dokumen ini adalah rencana teknis, operasional, dan pengujian untuk **Fase 6 · Beta, Performa & Aksesibilitas** berdasarkan [JettKit_Project_Plan.md](../JettKit_Project_Plan.md) (Bagian 2, 3, 4, 5, dan 6), checklist [PROGRESS.md](workflows/PROGRESS.md), serta temuan audit akhir Fase 5 pada [sessions/2026-12-25-28.md](workflows/sessions/2026-12-25-28.md).

> [!IMPORTANT]
> Dokumen ini disusun untuk ditinjau terlebih dahulu oleh pemilik proyek sebelum implementasi kode Fase 6 dimulai. **Jangan mulai implementasi kode Fase 6 sebelum ada persetujuan pemilik.**

---

## 1. Tujuan & Kriteria Kelulusan Fase 6

Mengacu pada Bagian 5 & 6 `JettKit_Project_Plan.md` serta temuan audit Fase 5.4:

1. **Settings Lengkap & Preferensi Persisten**:
   - Lengkapi seluruh grup Settings: **Appearance** (Tema Terang/Gelap/Sistem, **Reduced Motion**, **Reduced Transparency / Low-Blur Mode**), **Output** (folder default tervalidasi izin tulis, kebijakan bentrok nama), **Performance** (batas concurrency tugas berat `1` default hingga batas aman, opsi akselerasi perangkat keras + fallback CPU), dan **About / Engines** (status aktual, versi, lokasi, dan keterbatasan FFmpeg, FFprobe, PDFium, yt-dlp).
   - Validasi izin tulis folder output baik saat memilih folder di Settings maupun sesaat sebelum tugas dijalankan di backend Rust.
2. **Ketangguhan Riwayat, Status `interrupted`, & Lifecycle Aplikasi**:
   - Recovery status `interrupted` saat startup untuk tugas aktif yang tertinggal pasca-crash, dengan opsi **Retry** yang aman tanpa menimpa file asli maupun hasil sebelumnya.
   - Deteksi file hasil yang dipindahkan/dihapus di **History** (tampilkan status *"File tidak ditemukan"* secara jelas tanpa crash; hapus riwayat hanya menghapus catatan SQLite, bukan file pengguna).
   - Konfirmasi keluar aplikasi (*close guard*) ketika masih ada pekerjaan aktif di antrean: tawarkan kembali ke aplikasi atau batalkan proses secara bersih (`ActiveProcessRegistry`) lalu keluar.
3. **Optimasi Performa & Pengurangan Jejak GPU/RAM WebView2**:
   - Menindaklanjuti temuan audit Idle RAM Fase 5.4 (`wv2:gpu-process` memakan **`68,67 MiB`** atau **43,5%** dari total `157,98 MiB` `PrivateMemorySize64` akibat `backdrop-filter: blur(...)`):
     - Terapkan **Reduced Transparency / Low-Blur Mode** (mengganti/menonaktifkan `backdrop-filter: blur(...)` bertingkat menjadi permukaan solid/semi-transparan ringan) untuk menekan konsumsi `wv2:gpu-process`.
     - Audit dan pastikan pembersihan `URL.createObjectURL`, cache thumbnail kanvas, dan listener saat berpindah tampilan (`PDFStudioView`, `MediaThumbnail`, `ImageStudioView`).
     - Audit dan hapus dependensi ganda, impor tak terpakai, serta aset contoh/dummy dari build produksi (sambil mempertahankan `demoAdapter.ts` terpisah untuk mode browser `npm run dev`).
4. **Aksesibilitas & Kualitas UX Lintas Resolusi**:
   - Uji dan perbaiki navigasi keyboard penuh (`Tab`, `Shift+Tab`, `Enter`, `Esc`, `Ctrl+K`), indikator fokus terlihat jelas, `aria-label` untuk tombol ikon, kontras teks minimal **4,5:1** pada tema terang & gelap, serta status yang tetap terbaca tanpa bergantung pada warna saja.
   - Verifikasi tata letak pada resolusi laptop **`1366×768`**, **`1920×1080`**, jendela sempit, serta skala Windows **`125%`** dan **`150%`**.
5. **Pengujian Stress, Edge Cases & Reliabilitas**:
   - Uji nyata untuk: nama file **Unicode** (CJK, emoji, aksen, spasi ganda), **path panjang** Windows (`>240` karakter / `\\?\`), **disk penuh** (simulasi / ruang terbatas), **folder read-only**, **file input hilang saat antre**, **antrean campuran** (Image + Video + Audio + PDF + Downloader), **simulasi crash & recovery `interrupted`**, serta **pembatalan berulang** (memastikan `0` orphan process dan `0` file sementara tertinggal).

**Kriteria Kelulusan Utama Fase 6** (Bagian 5 `JettKit_Project_Plan.md`):
> Tidak ada masalah terbuka yang menyebabkan kehilangan data, tugas palsu berstatus sukses, atau proses anak yang tertinggal. Seluruh target performa yang meleset (jika ada) beserta keputusan perbaikannya terdokumentasi secara transparan.

---

## 2. Target Metrik Nyata & Standar Pengukuran

Mengacu pada Bagian 6 `JettKit_Project_Plan.md` dan baseline aktual Fase 5.4 (`sessions/2026-12-25-28.md`), seluruh benchmark Fase 6 wajib melaporkan **`PrivateMemorySize64` (RAM aktual non-duplikat)** dan **`WorkingSet64` (referensi OS)** secara terpisah:

| Metrik | Baseline Fase 5.4 | Target Fase 6 | Metode Pengukuran |
|---|---:|---:|---|
| **Binary Core (`jettkit.exe` release)** | `14,69 MiB` | `15–35 MB` (tetap `≤ 20 MiB`) | Ukuran file `src-tauri/target/release/jettkit.exe` |
| **Bundle Frontend (`dist/`)** | `index.js 317,55 kB` (`95,68 kB` gzip) | Pangkas dependensi/aset tak terpakai (`≤ 300 kB` main chunk) | `npm run build` + analisis chunk Vite |
| **Cold Start (Launch → Home siap)** | `1.044 ms` | `< 2.000 ms` (5× sampel) | Pengukuran release build terpisah dari warm start |
| **Warm Start (Launch → Home siap)** | `93 ms` (median) | `< 500 ms` (5× sampel) | Pengukuran release build berulang |
| **Idle CPU (60 detik, Home diam)** | `0,30%` (jendela 3s) | `< 1,0%` rata-rata (sampel 60 detik) | Tanpa encoder/worker aktif; 12 logical cores |
| **Idle RAM Total (`PrivateMemorySize64`) — Mode Normal** | `157,98 MiB` (`jettkit.exe`: `5,05 MiB`, `wv2:gpu-process`: `68,67 MiB`) | `≤ 155 MiB` (target ideal `60–120 MiB` dievaluasi per tema) | Total 7 proses tree setelah 60s diam, per tema Terang & Gelap |
| **Idle RAM Total (`PrivateMemorySize64`) — Mode Low-Blur / Reduced Transparency** | *(belum ada)* | **Turun ≥ 20–35 MiB** pada `wv2:gpu-process` (`< 45 MiB` GPU process, total `< 135 MiB`) | Perbandingan langsung Mode Normal vs Reduced Transparency di mesin & input identik |
| **Orphan Process & Temp File Pasca-Cancel / Crash** | `0` orphan / `0` temp | **Mutlak `0` orphan & `0` `.jettkit-*-tmp-*`/`.part`** | Uji pembatalan berulang (≥ 5× berturut-turut) & simulasi crash |

---

## 3. Urutan Kerja (Milestone Fase 6)

### Milestone 6.1 — Settings Lengkap, Preferensi Persisten, Concurrency & Lifecycle Guard
- **Backend Rust (`src-tauri/src/`)**:
  - Lengkapi skema & persistensi `settings` di SQLite: `theme` (`system`/`light`/`dark`), `reduced_motion` (`bool`), `reduced_transparency` (`bool`), `default_output_dir`, `max_concurrency` (`1..=2` dengan default `1` untuk tugas berat), `hw_accel_preference` (`auto`/`cpu`).
  - Tambah validasi izin tulis folder (`validate_output_directory`) pada pemilihan folder Settings dan pre-flight sebelum eksekusi job.
  - Perbarui `JobManager` agar menghormati `max_concurrency` secara aman (menjaga isolasi `ActiveProcessRegistry` dan pembatalan per-job).
  - Verifikasi & perkuat recovery `interrupted` saat startup serta *close guard* jendela Tauri ketika ada job aktif (`running`/`validating`/`cancelling`).
- **Frontend React (`src/`)**:
  - Lengkapi `SettingsView.tsx` (Appearance, Output, Performance, About/Engines) terhubung penuh ke `tauriAdapter.ts` dan `demoAdapter.ts`.
  - Terapkan kelas global CSS untuk **Reduced Motion** (mematikan transisi/animasi dekoratif & menghormati `prefers-reduced-motion`) dan **Reduced Transparency / Low-Blur Mode** (mengganti `backdrop-filter: blur(...)` menjadi permukaan matte/solid berkinerja tinggi).
  - Perkuat `HistoryView.tsx` & `QueueView.tsx`: deteksi file output yang dipindah/dihapus (`file_missing` tanpa crash), aksi Retry untuk job `interrupted`/`failed`, dan konfirmasi hapus riwayat yang menegaskan file asli/output tidak ikut terhapus.

### Milestone 6.2 — Optimasi Performa, Memori WebView2 & Pembersihan Paket
- **Audit & Optimasi Memori UI**:
  - Pastikan semua `URL.createObjectURL` di `ImageStudioView`, `PDFStudioView`, dan `MediaThumbnail` selalu di-`revokeObjectURL` saat unmount atau ganti file.
  - Pastikan cache thumbnail kanvas/LRU dibersihkan atau dibatasi ketat saat berpindah modul agar RAM kembali turun ke baseline idle.
  - Optimalkan layer compositing CSS (hindari tumpukan `backdrop-filter` bertingkat pada kartu/modal di atas panel kaca).
- **Pembersihan Dependensi & Bundle**:
  - Audit `package.json` dan `src-tauri/Cargo.toml` untuk menghapus dependensi ganda, impor tak terpakai, serta aset contoh yang tidak diperlukan di build produksi.
  - Pastikan folder `refrensi/` dan file uji sementara tidak pernah ikut terbundel ke `dist/` atau `target/release/`.

### Milestone 6.3 — Aksesibilitas (WCAG AA) & Verifikasi Layout Multi-Resolusi
- **Aksesibilitas Keyboard & Screen Reader**:
  - Audit urutan `Tab` / `Shift+Tab`, `Enter`, `Esc` (tutup modal/palette/dropdown), dan `Ctrl+K` di seluruh view (Home, Image, Video, Audio, PDF, Downloader, Queue, History, Settings).
  - Pastikan setiap tombol ikon memiliki `aria-label` dan tooltip, fokus keyboard (`focus-visible`) terlihat jelas di tema terang & gelap, serta indikator status memiliki teks/ikon (tidak hanya warna).
  - Audit kontras warna teks biasa (`≥ 4,5:1`) dan teks besar/UI (`≥ 3:1`) pada tema terang, tema gelap, dan mode Reduced Transparency.
- **Verifikasi Responsivitas & DPI Windows**:
  - Uji tampilan pada `1366×768`, `1920×1080`, jendela sempit, serta skala DPI `125%` dan `150%` (pastikan tidak ada overflow horizontal, tombol terpotong, atau title bar drag region menutupi tombol kontrol).

### Milestone 6.4 — Stress Testing, Edge Cases Windows & Profiling Akhir Fase 6
- **Suite Pengujian Edge Cases (`src-tauri/tests/phase6_resilience.rs`)**:
  - Nama file **Unicode** (CJK, emoji, karakter beraksen, spasi/simbol aman) & **path panjang** Windows.
  - **Folder output read-only** & **simulasi disk penuh / write error** (harus gagal bersih dengan pesan ramah, tidak ada status sukses palsu, tidak ada file korup).
  - **File input hilang** saat berada di antrean (`queued` → file dihapus sebelum giliran eksekusi).
  - **Antrean campuran** (Image + Video + Audio + PDF) berjalan berurutan/sesuai batas concurrency tanpa deadlock.
  - **Simulasi crash & startup recovery** (job `running` di SQLite otomatis berubah menjadi `interrupted` dan dapat di-retry bersih).
  - **Pembatalan berulang** (cancel cepat berturut-turut) → verifikasi `0` orphan process & `0` file sementara.
  - **Matriks uji minimum** Bagian 6 `JettKit_Project_Plan.md` (8 skenario penuh).
- **Profiling & Final Audit Fase 6**:
  - Jalankan benchmark release build 60 detik idle (`PrivateMemorySize64` & `WorkingSet64`) untuk 4 kondisi: Terang Normal, Gelap Normal, Terang Low-Blur, Gelap Low-Blur.
  - Jalankan 5× Cold Start & 5× Warm Start, serta pengukuran CPU idle 60 detik.
  - Full regression: `cargo fmt --check`, `cargo clippy`, `cargo test`, `npm run build`, dan `cargo build --release`.
  - Susun laporan audit akhir Fase 6 & rencanakan **Fase 7 (Distribusi Windows v1.0)**.

---

## 4. Acceptance Criteria (Kriteria Penerimaan)

| Area | Acceptance Criteria |
|---|---|
| **Settings & Persistensi** | Seluruh preferensi (Tema, Reduced Motion, Reduced Transparency, Default Output Dir, Concurrency, HW Accel) tersimpan di SQLite dan bertahan setelah restart aplikasi. Folder read-only ditolak dengan pesan jelas. |
| **Reduced Transparency / Low-Blur** | Mengaktifkan mode ini menghilangkan `backdrop-filter: blur` berat secara instan tanpa merusak keterbacaan/kontras, dan terbukti menurunkan `PrivateMemorySize64` pada `wv2:gpu-process` dalam benchmark nyata. |
| **History & Interrupted Recovery** | Restart pasca-crash menandai job aktif sebagai `interrupted` dengan tombol Retry berfungsi; file hasil yang dipindah/dihapus menampilkan status *"File tidak ditemukan"* tanpa crash. |
| **Aksesibilitas & Layout** | Seluruh alur utama dapat dioperasikan via keyboard (`Tab`/`Enter`/`Esc`/`Ctrl+K`), kontras teks ≥ 4,5:1, dan tidak ada elemen terpotong pada `1366×768` (100%/125%/150%) maupun `1920×1080`. |
| **Edge Cases & Keamanan Data** | 100% lulus uji Unicode, path panjang, folder read-only, file hilang, antrean campuran, crash recovery, dan cancel berulang; `0` data hilang, `0` sukses palsu, `0` orphan process, `0` temp file tertinggal. |
| **Regresi & Build** | `cargo test` (termasuk seluruh 64 test Fase 2–5 + test baru Fase 6), `cargo clippy`, `npm run build`, dan `cargo build --release` lulus tanpa error. |

---

## 5. Risiko & Mitigasi

| Risiko | Dampak | Mitigasi |
|---|---|---|
| **Overhead baseline WebView2 Chromium tetap > 120 MiB Private RAM** | Target awal `60–120 MB` di Project Plan mungkin sulit dicapai penuh pada mode glassmorphism standar karena baseline Chromium (`browser` + `renderer` + `gpu-process`). | Optimalkan via **Reduced Transparency / Low-Blur Mode** + pembersihan object URL/kanvas; dokumentasikan secara jujur angka `PrivateMemorySize64` vs `WorkingSet64` untuk kedua mode sebagai dasar evaluasi. |
| **Concurrency > 1 memicu lonjakan RAM/CPU pada laptop spesifikasi menengah** | Encoding video/FFmpeg paralel dapat membuat UI tersendat atau RAM melonjak > 1 GB. | Pertahankan **default `max_concurrency = 1`** untuk tugas berat; beri peringatan jelas di Settings jika pengguna menaikkan ke `2`, dan tetap jalankan di thread worker terpisah dari UI. |
| **Path panjang Windows (`> 260` karakter)** | Sebagian utilitas/Win32 API gagal tanpa prefix extended-length path (`\\?\`) atau manifest `longPathAware`. | Uji nyata path panjang pada Rust `std::fs`, `lopdf`, dan `ffmpeg`; tangani/normalisasi path atau tampilkan validasi ramah jika tool eksternal menolak path ekstrem. |
| **Regresi visual saat menonaktifkan blur (Low-Blur Mode)** | Kartu kaca bisa kehilangan batas visual atau kontras teks menurun. | Rancang token warna permukaan solid/matte khusus untuk `[data-reduced-transparency="true"]` pada tema terang & gelap dengan border 1px yang jelas dan kontras ≥ 4,5:1. |

---

## 6. Daftar Konfirmasi Pemilik Sebelum Mulai Implementasi

1. **Batas Concurrency di Settings**: Apakah batas opsi concurrency tugas berat ditetapkan **`1` (default) hingga `2` (maksimum)** agar tetap aman bagi RAM/CPU laptop, atau pemilik menginginkan batas lain?
2. **Mode Reduced Transparency / Low-Blur**: Apakah mode ini sebaiknya **nonaktif secara default** (mempertahankan tampilan glassmorphism penuh secara default, dengan toggle manual di Settings), atau otomatis aktif jika OS Windows mengaktifkan *Transparency effects = Off*?
3. **Target Idle RAM**: Mengingat baseline WebView2 Chromium saat ini berada di `157,98 MiB` Private RAM (`68,67 MiB` di `wv2:gpu-process`), apakah target **menurunkan `wv2:gpu-process` sebesar ≥ 20–35 MiB pada mode Low-Blur** sudah sesuai sebagai kriteria kelulusan Fase 6?
