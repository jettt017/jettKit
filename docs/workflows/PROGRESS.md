# Perkembangan per fase

Centang setelah ada bukti. Tambahkan tautan relatif ke catatan sesi untuk setiap kelompok pekerjaan. Kriteria kelulusan mengikuti bagian 5 project plan.

### Fase 0 · Validasi teknis dan referensi

- [x] Petakan enam gambar ke keputusan desain. Buat dua sketsa Home untuk tema terang dan gelap. ([2026-12-25-02](sessions/2026-12-25-02.md))
- [x] Siapkan toolchain Windows, Node.js, Rust, build tools C++ dan WebView2. Jalankan aplikasi Tauri minimal dan ukur baseline release. ([2026-12-25-08](sessions/2026-12-25-08.md))
- [x] Uji satu operasi nyata untuk FFmpeg, gambar, PDF dan downloader. Catat ukuran binary, dependensi, lisensi, serta fitur yang belum teruji. ([2026-12-25-02](sessions/2026-12-25-02.md), [2026-12-25-08](sessions/2026-12-25-08.md))

### Fase 1 · Prototype React dan review UX

- [x] Implementasikan token visual, sidebar, title bar, Home, Image Studio, Queue dan History dengan data contoh berlabel Demo. ([2026-12-25-03](sessions/2026-12-25-03.md))
- [x] Buat alur drag and drop, Ctrl+K, tema, status kosong, validasi, sukses, gagal dan batal. Tambahkan contoh layar pengaturan video dan URL. ([2026-12-25-03](sessions/2026-12-25-03.md))
- [ ] Review kedua tema pada ukuran laptop. Cek apakah pengguna bisa menemukan cara kompres dan lokasi output tanpa petunjuk lisan.

### Fase 2 · Fondasi native dan hasil pertama

- [x] Hubungkan React ke Rust melalui adapter Tauri, buat migrasi SQLite dan satu worker antrean. ([2026-12-25-11](sessions/2026-12-25-11.md))
- [x] Implementasikan PNG ke WebP, lokasi output, penanganan nama bentrok, pembatalan, retry, dan history persisten. ([2026-12-25-11](sessions/2026-12-25-11.md))
- [x] Pisahkan mode demo dari build desktop. Nonaktifkan aksi yang belum didukung. ([2026-12-25-11](sessions/2026-12-25-11.md))

### Fase 3 · Video, audio dan gambar

- [x] Lengkapi Image Studio. Integrasikan FFprobe, FFmpeg, progres, estimasi target MB dan pembatalan. ([2026-12-25-13](sessions/2026-12-25-13.md), [2026-12-25-14](sessions/2026-12-25-14.md), [2026-12-25-17](sessions/2026-12-25-17.md))
- [x] Tambahkan convert, trim, merge, extract audio serta preset. Periksa kompatibilitas sebelum menggabungkan file. ([2026-12-25-15](sessions/2026-12-25-15.md), [2026-12-25-16](sessions/2026-12-25-16.md), [2026-12-25-17](sessions/2026-12-25-17.md), [2026-12-25-18](sessions/2026-12-25-18.md))
- [x] Uji fallback CPU dan pengaturan beban. Ukur ukuran hasil, durasi, sinkronisasi audio serta pemakaian RAM. ([2026-12-25-17](sessions/2026-12-25-17.md))

### Fase 4 · PDF Studio

- [x] Pilih mesin berdasarkan hasil fase 0. Implementasikan thumbnail, pengurutan, merge, split dan ekspor dua arah dengan gambar. ([2026-12-25-19](sessions/2026-12-25-19.md), [2026-12-25-20](sessions/2026-12-25-20.md), [2026-12-25-22](sessions/2026-12-25-22.md), [2026-12-25-23](sessions/2026-12-25-23.md))
- [x] Tambahkan preset kompresi. Tangani PDF rusak, terenkripsi, dan halaman sangat besar. ([2026-12-25-21](sessions/2026-12-25-21.md), [2026-12-25-22](sessions/2026-12-25-22.md), [2026-12-25-23](sessions/2026-12-25-23.md))

### Fase 5 · Downloader

- [x] Integrasikan analisis URL, metadata, pemilihan stream, pengunduhan berizin, penggabungan dan pembatalan. ([2026-12-25-25](sessions/2026-12-25-25.md), [2026-12-25-26](sessions/2026-12-25-26.md), [2026-12-25-27](sessions/2026-12-25-27.md))
- [x] Uji per platform dengan jaringan lambat, terputus, tautan salah, akses terbatas, dan mesin belum tersedia. ([2026-12-25-28](sessions/2026-12-25-28.md))

### Fase 6 · Beta, performa dan aksesibilitas

- [x] Lengkapi Settings, riwayat, status interrupted, batas concurrency, reduced motion dan mode transparansi rendah. ([2026-12-25-31](sessions/2026-12-25-31.md))
- [x] Profilkan idle, startup, CPU, RAM, GPU dan ukuran paket. Hapus dependensi ganda serta aset contoh. ([2026-12-25-34](sessions/2026-12-25-34.md))
- [x] Uji nama Unicode, path panjang, disk penuh, folder read-only, file hilang, antrean campuran, crash dan pembatalan berulang. ([2026-12-25-33](sessions/2026-12-25-33.md))

### Fase 7 · Distribusi Windows v1.0 *(INTERNAL RELEASE CANDIDATE COMPLETE / PUBLIC RELEASE PENDING)*

- [x] Buat installer NSIS .exe. MSI opsional. Periksa versi, checksum, izin distribusi, pemberitahuan lisensi dan kebutuhan penandatanganan sebelum rilis publik. ([2026-12-26-06](sessions/2026-12-26-06.md), [2026-12-26-08](sessions/2026-12-26-08.md), [2026-12-26-09](sessions/2026-12-26-09.md), [2026-12-27-01](sessions/2026-12-27-01.md), [2026-12-27-02](sessions/2026-12-27-02.md), [2026-12-27-03](sessions/2026-12-27-03.md), [2026-12-27-04](sessions/2026-12-27-04.md), [2026-12-27-05](sessions/2026-12-27-05.md), [2026-12-28-01](sessions/2026-12-28-01.md), [2026-12-28-02](sessions/2026-12-28-02.md), [2026-12-28-04](sessions/2026-12-28-04.md) — Single Source of Truth `version.json`, PE `FileVersionInfo`, seluruh notice & 9 file `licenses/` terbundel dan terverifikasi silent install/uninstall (`40,37 MiB`), security hardening + provenance gate + Automated Fail-Closed Release Compliance Gate + 9 negative test wajib (`D015`, `D016`) lulus `-Target public-release` `COMPLIANT_COMPLETE` (`26/26 PASS`), root `LICENSE` MIT resmi aktif (`D012`), Custom Minimal FFmpeg `7.1.3` (`D014`) + Custom Minimal `yt-dlp.exe` `2026.12.12` (`D016`, OpenSSL `3.5.9`, `0` `mutagen`, `BYTE_FOR_BYTE_REPRODUCIBLE`) terintegrasi, prosedur Opsi A RC.1/RC.2 siap, dan draf aplikasi SignPath Foundation siap kirim (`D013`); eksekusi Opsi A saat RC.3 terbit & persetujuan SignPath tetap wajib sebelum rilis publik `v1.0.0`)
- [ ] Uji instalasi bersih di Windows 10 dan 11 x64 tanpa Node.js atau Rust, kondisi WebView2 tersedia dan belum tersedia, upgrade serta uninstall. *(Install Unicode+spasi Drive D, upgrade terisolasi & uninstall lulus di mesin dev; clean VM Win 10/11 & WebView2-absent masih Blocked)*
- [ ] Jalankan semua alur lokal tanpa internet setelah dependensi terpasang. Buat README, daftar keterbatasan, changelog dan prosedur rollback. *(9 dokumen rilis & engine offline test lulus di [2026-12-26-08](sessions/2026-12-26-08.md); air-gapped UI test penuh & soak test 30–60 menit masih Blocked)*

### Fase 9 · Official Website (`website/`)

- [x] Integrasi, migrasi React 19 + TypeScript + Vite 6 + Tailwind CSS v4, direct download RC, dan Security Verify modal. ([2026-12-26-11](sessions/2026-12-26-11.md), [2026-12-26-12](sessions/2026-12-26-12.md), [2026-12-27-06](sessions/2026-12-27-06.md))
- [ ] Website V2 Interactive 3D & GSAP (`jettt017/website-v2-interactive`): implementasi Stage 1 (`769cf26`) & verifikasi penuh Stage 2 (7 viewport, interaktif, fallback, Lighthouse, 12 screenshot before/after di [docs/WEBSITE_V2_AUDIT.md](../WEBSITE_V2_AUDIT.md)) selesai ([2026-12-28-03](sessions/2026-12-28-03.md)); menunggu visual review pemilik sebelum merge & deploy.
