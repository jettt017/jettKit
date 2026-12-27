# JettKit | Rencana produk dan pengembangan desktop

**Pemilik proyek** Gani Abi Saputra Van Sigu (Jettt)  
**Revisi** 1.1 · 25 Desember 2026 · Dokumen perencanaan  
**Target** Windows 10 dan 11 x64 · Penggunaan pribadi terlebih dahulu

JettKit membantu pengguna mengunduh media yang diizinkan, mengubah format, dan memperkecil file dari satu aplikasi desktop. Pengguna dapat melihat apa yang akan berubah, memilih tempat penyimpanan, lalu membuka hasil tanpa kehilangan file asli.

**Milestone pertama** adalah mengubah satu PNG menjadi WebP melalui aplikasi desktop, melihat progres di Queue, membuka hasil dari History, dan memastikan PNG asli tetap utuh. Alur kecil ini menguji desain, komunikasi React dan Rust, pemrosesan lokal, serta penyimpanan riwayat sebelum fitur lain dibangun.

## 1. Cara menggunakan dokumen

Letakkan dokumen di root repositori bersama folder `refrensi/`. Nama folder sengaja mengikuti ejaan pemilik proyek. Enam gambar akan ditambahkan oleh pemilik. Nama file gambar bebas. Baca seluruh gambar sebelum membuat keputusan visual, lalu catat pemetaan berdasarkan isi gambar di `docs/design.md`. Jika folder belum terisi, gunakan deskripsi di bagian 3 dan tandai peninjauan visual sebagai tertunda.

Prototipe HTML awal hanya menggambarkan navigasi dan simulasi. Implementasi baru memakai React sejak fase desain agar komponen yang lolos review bisa langsung dipakai di Tauri. Pisahkan data contoh dari pemrosesan sungguhan. Status aktual dicatat di [CURRENT_STATE.md](docs/workflows/CURRENT_STATE.md).

## 2. Keputusan produk dan lingkup

- **Free & Open Source (Pembatalan Monetisasi — `D011`).** Seluruh rencana freemium, fitur premium berbayar, strategi monetisasi, langganan (*subscription*), dan integrasi *payment gateway* **dibatalkan secara permanen**. JettKit dikembangkan sebagai perangkat lunak **Free & Open Source**: *local-first*, berfokus pada privasi, tanpa iklan (*no ads*), tanpa batasan penggunaan buatan (*no artificial usage limits*), tanpa akun wajib (*no mandatory account*), dan tanpa watermark (*no watermark*).
- **Lokal secara default.** Tidak perlu akun JettKit, server pribadi, layanan pemrosesan berbayar, atau API key untuk kompresi dan konversi lokal. File pengguna tetap di perangkat. Tidak ada watermark tambahan atau kuota harian buatan aplikasi.
- **Jaringan sesuai tindakan pengguna.** Unduhan media, pemasangan komponen tambahan, dan pembaruan memerlukan internet. Platform sumber dapat meminta autentikasi atau token dan dapat mengubah dukungannya. Hindari janji bahwa semua URL selalu dapat diunduh.
- **Ringan saat diam.** Jalankan proses eksternal ketika ada pekerjaan. Gunakan ulang satu distribusi FFmpeg untuk video dan audio. Batasi pekerjaan berat agar UI responsif. Ukur semua proses anak, termasuk WebView2.
- **Distribusi awal.** Usulan utama berupa installer Standard yang membawa komponen inti v1.0. Periksa ketersediaan WebView2 saat instalasi. Jika runtime belum ada dan harus diunduh, jelaskan kebutuhan internet sebelum melanjutkan. Evaluasi Lite setelah mengukur ukuran Standard.
- **Prioritas ketika ada konflik.** Keutuhan file, hasil valid, dan kontrol pengguna didahulukan. Setelah itu optimalkan kecepatan, ukuran paket, lalu efek visual.

| Modul v1.0 | Fungsi | Batas dan perilaku |
|---|---|---|
| Home | Smart Drop, Browse files, Paste URL, Quick tools, Recent activity | Deteksi jenis file dan tawarkan tindakan yang cocok. Pilihan campuran dikelompokkan sebelum diproses. |
| Downloader | YouTube, TikTok, Instagram untuk media yang diizinkan | Analisis URL, tampilkan metadata dan pilihan format yang benar-benar tersedia, pilih tujuan, unduh dan gabungkan stream bila perlu. |
| Video Studio | Kompres berdasarkan target MB, konversi, trim, gabung, ekstrak audio | Mulai dari MP4 H.264 + AAC jika encoder tersedia. Periksa kompatibilitas codec dan container untuk MOV, MKV, WebM, AVI. |
| Audio Studio | Konversi, kompres, trim, gabung | Prioritaskan MP3, WAV, FLAC, AAC. Sembunyikan pengaturan bitrate yang tidak berlaku untuk format terpilih. |
| Image Studio | Kompres, konversi, resize | Mulai dengan JPEG, PNG, WebP. AVIF menyusul jika lolos uji ukuran dan performa. Pertahankan rasio aspek secara default. |
| PDF Studio | Kompres, gabung, pisah, PDF ke gambar, gambar ke PDF | Pratinjau urutan halaman, rentang, DPI, kualitas dan jumlah file hasil. |
| Queue | Status, progres, batal, coba lagi, jeda dan lanjut jika didukung | Navigasi antarhalaman tidak menghentikan proses. Jangan tampilkan kontrol yang tidak didukung mesin. |
| History | Nama, operasi, waktu, ukuran awal dan akhir, status, buka lokasi | Jika hasil dipindahkan, tampilkan status file tidak ditemukan. Hapus riwayat hanya menghapus catatan. |
| Settings | Tema, lokasi, batas pekerjaan, akselerasi, gerak dan transparansi | Simpan preferensi lokal. Validasi izin tulis saat memilih folder dan saat menjalankan tugas. |

**Di luar v1.0 (dan dibatalkan permanen):** integrasi AI, sinkronisasi cloud, akun wajib, aplikasi seluler, serta konversi Office berada di luar v1.0. Seluruh konsep **freemium, fitur premium berbayar, strategi monetisasi, langganan (*subscription*), iklan, dan *payment gateway*** dibatalkan secara permanen (`D011`). Hindari memasang dependensi fitur tersebut di repositori maupun paket distribusi.

## 3. Arah visual dan pengalaman pengguna

### Membaca enam referensi

| Ciri visual di folder `refrensi/` | Penerapan di JettKit |
|---|---|
| Dashboard Channel Analytics gelap | Sidebar mengambang dengan ikon, panel kaca, hierarki kartu utama dan sekunder. |
| Dashboard kesehatan terang | Ruang kosong, tipografi yang mudah dipindai, susunan informasi dan tema terang. |
| Enam kartu layanan dengan objek transparan | Ilustrasi kaca khas per kategori. Sisakan area teks yang tenang dan tombol yang jelas. |
| Susunan kotak kaca ungu | Lapisan buram sebagai aksen latar Home. Batasi pola agar tidak mengganggu teks. |
| Folder Taski biru berlapis | Bentuk folder bertumpuk untuk Smart Drop. Saat file diseret, lapisan terbuka sedikit dan tujuan disorot. |
| Kartu Color, Imagery, Radii | Gradasi lembut, tekstur tipis, dan warna kategori yang konsisten dalam dua tema. |

Gunakan gambar sebagai acuan komposisi dan material. Buat ikon, ilustrasi, dan identitas JettKit sendiri. Kecualikan folder referensi dari hasil build. Tema awal mengikuti sistem sebagai usulan sampai kedua versi direview.

### Sistem desain awal

| Elemen | Usulan untuk diuji |
|---|---|
| Warna dasar | Gelap #111218 dan terang #F6F7FA. Teks utama #F6F6FA atau #161721. |
| Warna ilustrasi | Downloader biru #72B7FF, Video lavender #B29AFF, Audio peach #FFB481, Image mint #74DAB6, PDF coral #FF8D98. Gunakan warna teks terpisah sesuai kontras. |
| Tipografi | Geist atau Manrope lokal dengan Segoe UI sebagai cadangan. Judul 28–32 px, bagian 16–18 px, isi 14 px, metadata 12 px. |
| Bentuk dan spasi | Grid 8 px, sela 16 px, panel 18–28 px, kontrol 10–12 px. Tepi kaca 1 px dengan sorotan halus. |
| Material | Blur awal 12–20 px pada permukaan utama. Gunakan panel lebih pekat untuk formulir, tabel dan pesan galat. Hindari tumpukan blur bertingkat. |
| Gerak | Transisi pendek 150–220 ms. Parallax hanya saat pointer berada di kartu. Matikan gerak dekoratif pada mode reduced motion. |
| Ilustrasi | Mulai dengan aset SVG atau WebP lokal yang memberi kesan 3D. Hindari render 3D terus-menerus saat idle. |

### Susunan layar

1. **App shell.** Title bar dengan kontrol Windows, sidebar ikon dengan tooltip dan opsi perluas, breadcrumb, pencarian Ctrl+K, dan pengalih tema. Area drag jendela tidak menutup tombol.
2. **Home.** Smart Drop menjadi fokus. Tampilkan Browse files dan Paste URL berdampingan. Di bawahnya tampilkan kartu kategori serta tiga aktivitas terakhir. Saat instalasi baru, berikan panduan singkat di area kosong.
3. **Studio.** Di kiri tampilkan input dan preview. Di kanan tampilkan opsi keluaran, perkiraan ukuran jika tersedia, lokasi tujuan dan tombol aksi spesifik seperti “Compress video”. Pada jendela sempit, susun vertikal.
4. **Downloader.** Tempel tautan, analisis, tampilkan judul dan sumber jika tersedia, pilih kualitas, lalu konfirmasi. Tangani tautan tidak valid, jaringan terputus, media privat, dan pembatasan layanan secara terpisah.
5. **Queue dan History.** Tampilkan tahap, nama file, progres, dan kontrol. Gunakan indikator tanpa persentase ketika durasi belum diketahui. Hasil sukses menampilkan ukuran aktual dan tombol buka folder.
6. **Settings.** Kelompokkan Appearance, Output, Performance, dan About. Tunjukkan mesin yang tersedia beserta versi dan keterbatasannya.

**Review desain** dilakukan pada 1366×768, 1920×1080 dan jendela sempit, termasuk skala Windows 125% dan 150%. Periksa navigasi Tab, Enter, Esc, fokus terlihat, label aksesibel untuk ikon, kontras teks biasa minimal 4,5:1, serta status yang tetap terbaca tanpa warna. Sediakan opsi mengurangi transparansi. Usulan bahasa UI awal adalah Inggris mengikuti prototipe, dengan teks terpusat untuk terjemahan Indonesia.

## 4. Arsitektur teknis

| Lapisan | Pilihan | Tanggung jawab |
|---|---|---|
| Desktop | Tauri v2, Rust, Tokio | Jendela, IPC, validasi, izin, pekerjaan latar, lifecycle proses |
| UI | React, Vite, TypeScript, Tailwind CSS | Komponen, navigasi, formulir dan preview |
| Interaksi | shadcn/ui, Lucide, Motion, Zustand sesuai kebutuhan | Kontrol aksesibel, ikon, animasi dan state tampilan |
| Penyimpanan | SQLite lokal dengan migrasi | Tugas, hasil, preferensi, versi skema |
| Media | FFmpeg, FFprobe, yt-dlp | Inspeksi file, encoding, metadata dan unduhan |
| Gambar | Rust image dan encoder yang diuji | Decode, orientasi, resize dan encode |
| PDF | Evaluasi lopdf, PDFium dan mesin kompresi | Manipulasi halaman, render, optimasi. Pilih setelah uji kualitas, ukuran dan lisensi. |

React memanggil perintah Tauri dengan objek bertipe. Rust menjadi sumber status tugas, memilih mesin yang tersedia, dan mengirim event kembali ke UI. File besar diproses lewat path yang diizinkan atau streaming. Hindari mengirim seluruh isi file melalui IPC.

### Struktur repositori yang diusulkan

```text
JettKit/
  AGENTS.md                  # Instruksi kerja lintas sesi
  JettKit_Project_Plan.md
  refrensi/                  # Enam acuan visual dari pemilik
  docs/
    design.md
    architecture.md
    workflows/               # Status, keputusan dan catatan sesi
  src/
    app/                     # Navigasi, tema, app shell
    components/              # Panel, kartu, file picker, kontrol
    features/                # home, downloader, video, audio, image, pdf, queue, history, settings
    services/                # Kontrak, adapter browser demo dan adapter Tauri
    assets/                  # Aset produk yang siap didistribusikan
  src-tauri/
    capabilities/            # Izin minimal per jendela
    binaries/                # Sidecar per target, versi dan checksum tercatat
    migrations/
    src/
      commands/              # API untuk UI
      jobs/                  # Scheduler, status, pembatalan
      engines/               # Adapter media, gambar, PDF, downloader
      storage/               # SQLite dan preferensi
      files/                 # Validasi, temp, output dan pembersihan
  tests/fixtures/            # Contoh kecil milik sendiri untuk pengujian
  scripts/                   # Persiapan komponen dan pemeriksaan paket
```

### Kontrak pemrosesan

- Perintah awal meliputi `inspect_input`, `get_capabilities`, `enqueue_job`, `list_jobs`, `cancel_job`, `retry_job`, `list_history` dan `open_output_folder`. Tambahkan `pause_job` dan `resume_job` sesuai kemampuan mesin.
- Permintaan tugas memuat jenis operasi, ID input tervalidasi, opsi dan tujuan. Event `job_progress` memuat ID, tahap, progres opsional dan estimasi waktu bila dapat dihitung. UI memuat ulang snapshot saat dibuka kembali.
- Alur normal `queued → running → validating → completed`. Cabang lain mencakup `paused`, `cancelling → cancelled`, `failed` dan `interrupted`. Tandai tugas aktif yang tertinggal setelah crash sebagai interrupted. Tawarkan coba lagi tanpa menimpa hasil.
- Tabel awal mencakup `jobs`, `job_inputs`, `outputs` dan `settings`. Simpan ukuran dalam byte, waktu UTC dan opsi berversi. Jangan menyimpan cookie, token, atau query URL sensitif di riwayat maupun log.
- Mulai dari satu tugas berat sekaligus. Jalankan pekerjaan CPU berat di worker terpisah dari UI. Batasi event progres sekitar 4–10 kali per detik. Hentikan proses beserta anaknya saat dibatalkan.
- Tulis hasil sementara di volume tujuan, validasi, lalu pindahkan ke nama akhir yang belum dipakai. Jika nama bentrok, gunakan akhiran seperti `video (1).mp4`. Bersihkan hanya file sementara milik tugas terkait. Saat keluar dengan pekerjaan aktif, tawarkan kembali ke aplikasi atau batalkan dan keluar.

### Keputusan algoritma penting

**Kompresi video.** Baca durasi dan stream melalui FFprobe. Gunakan MB desimal secara konsisten. Perkiraan bitrate video dalam kbps adalah `(target_MB × 8000 × 0,97 / durasi_detik) − bitrate_audio_kbps`. Cadangan 3% merupakan asumsi awal untuk overhead. Contoh 100 MB selama 300 detik dengan audio 128 kbps menghasilkan sekitar 2.459 kbps untuk video. Jika target tidak masuk akal, tawarkan resolusi lebih rendah atau target lebih besar. Uji two-pass untuk encoder yang mendukung. Periksa ukuran nyata setelah encoding. Jangan menjanjikan ukuran tepat. Uji NVENC, Quick Sync dan AMF sebelum menawarkan masing-masing opsi. Sediakan fallback CPU.

**Gambar dan PDF.** Peringatkan jika konversi menghilangkan transparansi, animasi atau metadata penting. Batasi jumlah piksel yang didekode sekaligus. Render PDF per halaman. Uji dokumen teks, scan, campuran, dan bertanda tangan. Beri peringatan bila perubahan dapat memengaruhi tanda tangan. Jika hasil kompresi lebih besar, pertahankan sumber dan tampilkan pilihan pengguna.

**Unduhan.** Terima URL HTTPS dari sumber yang didukung. Jalankan executable tepercaya memakai argumen terpisah, tanpa shell dan tanpa flag bebas dari UI. Periksa dependensi ekstraksi per platform. Tangani akses ditolak secara jelas dan hentikan pekerjaan bila konten dibatasi. Jangan mengambil kredensial browser otomatis. Gunakan konten uji milik sendiri atau berizin.

## 5. Roadmap berbasis hasil

Urutan berikut adalah usulan untuk pengembangan solo. Selesaikan kriteria tiap fase sebelum memperluas lingkup. Setelah fase 2, modul lokal dan downloader dapat dikembangkan terpisah karena memakai kontrak tugas yang sama.

### Fase 0 · Validasi teknis dan referensi

- Petakan enam gambar ke keputusan desain. Buat dua sketsa Home untuk tema terang dan gelap.
- Siapkan toolchain Windows, Node.js, Rust, build tools C++ dan WebView2. Jalankan aplikasi Tauri minimal dan ukur baseline release.
- Uji satu operasi nyata untuk FFmpeg, gambar, PDF dan downloader. Catat ukuran binary, dependensi, lisensi, serta fitur yang belum teruji.

**Selesai bila** jendela desktop dapat dibuka dan daftar risiko mesin, keputusan awal, serta baseline tersimpan di docs.

### Fase 1 · Prototype React dan review UX

- Implementasikan token visual, sidebar, title bar, Home, Image Studio, Queue dan History dengan data contoh berlabel Demo.
- Buat alur drag and drop, Ctrl+K, tema, status kosong, validasi, sukses, gagal dan batal. Tambahkan contoh layar pengaturan video dan URL.
- Review kedua tema pada ukuran laptop. Cek apakah pengguna bisa menemukan cara kompres dan lokasi output tanpa petunjuk lisan.

**Selesai bila** alur pilih file sampai buka detail hasil dapat disimulasikan di browser dan tata letak utama sudah disepakati. Simulasi tidak membuat klaim bahwa file telah diproses.

### Fase 2 · Fondasi native dan hasil pertama

- Hubungkan React ke Rust melalui adapter Tauri, buat migrasi SQLite dan satu worker antrean.
- Implementasikan PNG ke WebP, lokasi output, penanganan nama bentrok, pembatalan, retry, dan history persisten.
- Pisahkan mode demo dari build desktop. Nonaktifkan aksi yang belum didukung.

**Selesai bila** WebP valid bisa dibuka dari History setelah aplikasi di-restart, sumber tidak berubah, dan pembatalan tidak meninggalkan hasil rusak.

### Fase 3 · Video, audio dan gambar

- Lengkapi Image Studio. Integrasikan FFprobe, FFmpeg, progres, estimasi target MB dan pembatalan.
- Tambahkan convert, trim, merge, extract audio serta preset. Periksa kompatibilitas sebelum menggabungkan file.
- Uji fallback CPU dan pengaturan beban. Ukur ukuran hasil, durasi, sinkronisasi audio serta pemakaian RAM.

**Selesai bila** setiap operasi yang ditampilkan menghasilkan file yang dapat dibuka. Penyimpangan target kompresi tercatat pada kumpulan uji dan pengguna diberi tahu bila hasil melebihi target.

### Fase 4 · PDF Studio

- Pilih mesin berdasarkan hasil fase 0. Implementasikan thumbnail, pengurutan, merge, split dan ekspor dua arah dengan gambar.
- Tambahkan preset kompresi. Tangani PDF rusak, terenkripsi, dan halaman sangat besar.

**Selesai bila** jumlah dan urutan halaman benar, dokumen tetap terbaca, hasil dapat dibuka di pembaca lain dan kegagalan tidak mengubah sumber.

### Fase 5 · Downloader

- Integrasikan analisis URL, metadata, pemilihan stream, pengunduhan berizin, penggabungan dan pembatalan.
- Uji per platform dengan jaringan lambat, terputus, tautan salah, akses terbatas, dan mesin belum tersedia.

**Selesai bila** matriks dukungan setiap platform berisi hasil uji aktual. Platform yang belum lulus diberi status belum tersedia. Kegagalan jaringan tidak mengganggu fitur lokal.

### Fase 6 · Beta, performa dan aksesibilitas

- Lengkapi Settings, riwayat, status interrupted, batas concurrency, reduced motion dan mode transparansi rendah.
- Profilkan idle, startup, CPU, RAM, GPU dan ukuran paket. Hapus dependensi ganda serta aset contoh.
- Uji nama Unicode, path panjang, disk penuh, folder read-only, file hilang, antrean campuran, crash dan pembatalan berulang.

**Selesai bila** tidak ada masalah terbuka yang menyebabkan kehilangan data, tugas palsu berstatus sukses, atau proses anak yang tertinggal. Catat target performa yang meleset dan keputusan perbaikannya.

### Fase 7 · Distribusi Windows v1.0 *(Status: INTERNAL RELEASE CANDIDATE COMPLETE / PUBLIC RELEASE PENDING)*

- Buat installer NSIS .exe. MSI opsional. Periksa versi, checksum, izin distribusi, pemberitahuan lisensi dan kebutuhan penandatanganan sebelum rilis publik.
- Uji instalasi bersih di Windows 10 dan 11 x64 tanpa Node.js atau Rust, kondisi WebView2 tersedia dan belum tersedia, upgrade serta uninstall.
- Jalankan semua alur lokal tanpa internet setelah dependensi terpasang. Buat README, daftar keterbatasan, changelog dan prosedur rollback.

**Selesai bila** installer dapat digunakan di mesin bersih, file keluaran tetap aman saat uninstall, dan seluruh fitur v1.0 yang diumumkan memiliki bukti uji. *(Catatan 26 Desember 2026: Internal RC `v1.0.0-rc.1` selesai dengan Single Source of Truth `version.json`, `licenses/LICENSE.GPLv3` terbundel, dan verifikasi penuh; rilis publik `v1.0.0` menunggu clean VM Win 10/11, uji fallback WebView2 absen, air-gapped UI test, soak test 30–60 menit, review visual pemilik, dan Code Signing Authenticode.)*

## 6. Anggaran performa dan pengujian

Semua angka di bawah merupakan sasaran desain. Belum ada hasil benchmark JettKit. Ukuran installer terkompresi, ruang instalasi, ruang sementara dan RAM harus dilaporkan terpisah.

| Metrik | Sasaran awal | Cara memeriksa |
|---|---|---|
| Core tanpa mesin eksternal | 15–35 MB | Ukur folder release inti dengan aset UI. |
| Installer Standard | <120 MB | Ukur NSIS final. Catat terpisah jika menyertakan installer offline WebView2. |
| Instalasi Standard | <350 MB | Ukur file aplikasi beserta sidecar, tanpa hasil pengguna dan runtime bersama. |
| RAM idle | 60–120 MB sebagai target awal | Setelah 60 detik tanpa tugas, ukur total private working set proses aplikasi dan turunannya. Laporkan per tema. |
| CPU idle | <1% rata-rata | Sampel 60 detik saat Home diam. Pastikan tidak ada encoder aktif. |
| Startup | <2 detik | Ukur dari launch sampai Home menerima input. Pisahkan cold dan warm start, minimal lima kali per kondisi. |

Gunakan build release di laptop acuan dan catat CPU, RAM, GPU, versi Windows, WebView2 serta versi mesin. Bandingkan baseline kosong, UI dengan efek, UI tanpa efek, satu tugas aktif dan beberapa tugas. Pakai input identik. Bila ukuran terlalu besar, evaluasi komponen opsional sebelum mengurangi fungsi. Rust sendiri tidak menjamin angka di atas.

### Matriks uji minimum

| Skenario | Hasil yang diharapkan |
|---|---|
| PNG transparan ke WebP dan JPEG | Alpha terjaga pada WebP yang mendukung. JPEG meminta pilihan latar. |
| Video panjang, tanpa audio, dan target terlalu kecil | Perhitungan menyesuaikan stream. Opsi yang tidak layak dijelaskan sebelum encode. |
| Audio dipotong di luar durasi | Validasi menghentikan pekerjaan dan menunjukkan batas valid. |
| Gabung PDF lalu pisah kembali | Urutan dan jumlah halaman sesuai. Halaman pertama dan terakhir diperiksa. |
| Dua tugas menulis nama sama | Kedua hasil tersimpan tanpa overwrite. |
| Cancel ketika worker aktif, lalu restart | Sumber tetap utuh, file sementara dibersihkan, status riwayat konsisten. |
| Putus internet saat unduh | Tugas bisa dicoba ulang. Kompresi lokal tetap berfungsi. |
| Buka history setelah hasil dipindah | UI memberi keterangan yang jelas tanpa crash. |

**Standar selesai setiap fitur.** Tambahkan unit test untuk validasi dan logika, integration test menggunakan file nyata kecil, serta uji UI untuk alur utama dan kegagalan. Jalankan pemeriksaan TypeScript, lint, build frontend, Cargo fmt, Clippy dan Cargo test. Cocokkan perintah dengan skrip aktual repositori. Simpan hasil uji dan keterbatasan di catatan perubahan.

## 7. Cara menjalankan dan meninjau

Setelah proyek dibuat dan skrip npm tersedia, gunakan alur berikut dari root repositori.

| Perintah | Kegunaan |
|---|---|
| `npm run dev` | Review cepat komponen React di browser dengan adapter demo. |
| `npm run tauri dev` | Review jendela Windows dan uji fungsi Rust serta file asli. |
| `npm run tauri build` | Buat build release dan installer sesuai konfigurasi pada Windows. |

Tidak perlu membuat installer setiap kali mengubah desain. Gunakan versi desktop sejak fase 2 untuk menguji akses file dan perilaku Windows. Jika UI sudah berjalan di browser tetapi belum menghasilkan file valid di desktop, implementasi native masih terbuka.

## 8. Pengembangan setelah v1.0

**v1.1 · Produktivitas.** Prioritaskan batch lanjutan, preset berulang, workflow otomatis dan Engine Manager untuk instalasi, verifikasi, update serta rollback komponen. Contoh workflow berupa konversi video milik sendiri ke MP4, kompres ke target MB, lalu simpan ke folder pilihan. Pertimbangkan tray, notifikasi, komponen Lite, GIF, dan proteksi PDF (seluruhnya tetap gratis & open source tanpa *paywall*, tanpa *watermark* paksa, dan tanpa fitur terkunci langganan sesuai `D011`). Evaluasi PDF ke Word, Excel dan PowerPoint secara terpisah dengan dokumen tabel, multikolom, dan scan. Jangan menjanjikan kesetiaan tata letak sebelum pengujian.

**v2.0 · AI lokal opsional.** Kandidat meliputi U²-Net untuk pemisahan latar, Real-ESRGAN untuk upscale, PaddleOCR atau Tesseract untuk OCR, Whisper untuk transkripsi dan Restormer untuk denoising. Tinjau lisensi model, ukuran, kualitas, CPU, GPU, RAM dan akses unduh. Pilih model yang dapat dijalankan lokal tanpa biaya per permintaan. Tampilkan ukuran sebelum instalasi dan sediakan penghapusan model. Tidak ada model AI pada v1.0.

**Platform berikutnya.** Evaluasi macOS dan Linux setelah versi Windows stabil. Pisahkan akses OS dan penemuan binary dari logika operasi agar porting lebih mudah.

## 9. Dokumentasi lintas sesi

Ikuti [AGENTS.md](AGENTS.md) dari root. Dokumen ini menjelaskan ruang lingkup dan kriteria penerimaan. Perbarui rencana hanya jika arah, scope atau kriteria berubah. Gunakan [PROGRESS.md](docs/workflows/PROGRESS.md) sebagai satu-satunya checklist aktif untuk delapan fase di bagian 5.

| Pertanyaan saat melanjutkan pekerjaan | Sumber |
|---|---|
| Sedang sampai mana dan langkah terdekat apa? | [CURRENT_STATE.md](docs/workflows/CURRENT_STATE.md) |
| Mengapa pendekatan ini dipilih? | [DECISIONS.md](docs/workflows/DECISIONS.md) |
| Perubahan apa yang memengaruhi pengguna atau pengembang? | [CHANGELOG.md](docs/workflows/CHANGELOG.md) |
| Bug mana yang bisa direproduksi? | [BUGS.md](docs/workflows/BUGS.md) |
| File apa yang berubah dan apa hasil pengujiannya? | [Catatan sesi](docs/workflows/sessions/TEMPLATE.md) |
| Bagaimana keputusan UI dan implementasi dicatat? | [Desain](docs/design.md) dan [arsitektur](docs/architecture.md) |

Contoh untuk pekerjaan PNG ke WebP di fase 2. Jika preview React sudah berfungsi tetapi konversi Rust belum diuji, catat keberhasilan preview di sesi, biarkan checklist native terbuka dan tulis uji konversi sebagai langkah berikutnya. Hindari mengulang seluruh log di status terkini.

## 10. Instruksi untuk memulai atau melanjutkan

> Baca AGENTS.md dan catatan terkini. Cocokkan dengan kondisi repositori. Jika proyek masih pada tahap perencanaan, mulai fase 0 dengan memetakan enam gambar di refrensi/ dan mengukur baseline Tauri jika Windows tersedia. Jika pekerjaan sudah berjalan, lanjutkan tugas pertama yang belum selesai sesuai prioritas pengguna. Catat hasil, pengujian dan langkah berikutnya sesuai AGENTS.md.
