# JettKit Phase 7 | Installer Windows dan ikon aplikasi

Kerjakan integrasi di repo JettKit setelah Phase 6 disetujui dan Phase 7 diizinkan. Jika belum, cukup pelajari paket dan laporkan kesiapan tanpa mengubah repo. Baca AGENTS.md, JettKit_Project_Plan.md, docs/PHASE_7_PLAN.md, docs/workflows/CURRENT_STATE.md, serta konfigurasi Tauri dan NSIS yang aktif. Periksa git status dan pertahankan perubahan pengguna.

## Acuan desain

- Buka JettKit-Setup.html untuk mencoba alur secara offline. Sumber modular ada di installer/index.html dan installer/assets/. Gunakan welcome.webp sebagai ilustrasi kaca pastel dan icon.png sebagai ikon kecil pada header.
- Pertahankan latar putih netral, panel ilustrasi di kiri, teks di kanan, aksen serif, tombol hitam, ruang kosong dan urutan empat layar. Pertahankan bahasa Inggris sesuai prototype.
- Gunakan JettKit.png sebagai master 1024 px. Bandingkan lalu integrasikan aset src-tauri/icons/ ke lokasi yang sama di repo. icon.ico memuat 10 ukuran. Gunakan untuk executable, jendela, shortcut dan installer sejauh didukung. Pertahankan logo sidebar, splash dan onboarding.

## Implementasi

1. Targetkan installer Standard Windows x64 .exe menggunakan Tauri v2 dan NSIS. Evaluasi template atau halaman kustom NSIS lebih dulu. Buat tampilan native sedekat mungkin dengan acuan. Dokumentasikan selisih visual atau batasan teknis. Jika perlu bootstrapper atau runtime tambahan, laporkan konsekuensi ukuran dan pemeliharaan untuk persetujuan sebelum menambahkannya.
2. Welcome menampilkan versi build aktual dan Get started. Choose your setup menyediakan Back, Browse folder Windows asli, opsi shortcut desktop dan Start Menu. Hormati pilihan drive termasuk D bila tersedia. Validasi izin tulis dan ruang kosong untuk instalasi serta ekstraksi sementara. Sesuaikan lokasi awal dengan hak instalasi pengguna.
3. Installing menampilkan tahapan dan progres nyata. Jika persentase belum tersedia, gunakan indikator tanpa persentase. Tangani Cancel dengan konfirmasi dan pembersihan aman. Lindungi file pengguna dan instalasi sebelumnya jika proses gagal.
4. Tampilkan All set hanya setelah sukses. Open JettKit menjalankan aplikasi sekali, Finish menutup installer jika peluncuran tidak dipilih. Pertahankan status onboarding saat upgrade. Hilangkan Replay, label preview, folder contoh, angka 320 MB, timer simulasi dan versi hardcoded dari produk.
5. Ikuti rencana distribusi engine dan WebView2 yang disetujui. Hindari dependensi ganda. Gunakan aset lokal saat setup. Jangan commit binary engine, installer hasil build, kredensial atau kunci signing.

## Verifikasi dan penyerahan

Jalankan pengujian Rust, build frontend dan build installer sesuai skrip repo. Uji install bersih, lokasi alternatif, jalur berspasi dan Unicode, pembatalan, ruang terbatas, upgrade, peluncuran dan uninstall di lingkungan Windows uji. Periksa ikon pada Explorer, taskbar, Alt+Tab dan shortcut. Periksa navigasi keyboard, layar 1366×768 dan scaling 100–200% bila tersedia.

Sertakan screenshot empat tahap, lokasi artefak, ukuran installer dan ukuran terpasang, SHA-256, status signing, serta hasil pengujian termasuk yang dilewati atau terblokir. Perbarui docs/workflows sesuai AGENTS.md. Pisahkan perubahan ikon dan installer dalam commit yang mudah ditinjau setelah verifikasi. Jangan publikasikan rilis atau push tanpa otorisasi untuk Phase 7.
