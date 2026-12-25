# JettKit Phase 1.5 | Queue, History, Settings

## Prompt Codex

> Baca AGENTS.md, status di docs/workflows/, ACTIVITY_GUIDE.md dan tiga PNG di refrensi/activity/. Periksa kode terbaru dan perubahan lokal. Implementasikan redesign frontend Queue, History dan Settings sesuai panduan ini. Pertahankan AppShell, Home, Studio, navigasi dan adapter yang ada. Cek interaksi, kedua tema dan tampilan melalui browser. Bandingkan screenshot dengan acuan, perbaiki selisih, jalankan pengujian yang tersedia dan catat hasil aktual di workflows. Jangan commit atau push.

## Prinsip bersama

Gunakan mockup sebagai acuan komposisi. Jangan memasukkan screenshot ke bundle atau menyalin data contoh ke state produksi. Gunakan ikon WebP lokal dari src/assets/icons/ sebagai cadangan bila preview tidak tersedia. Pertahankan satu indikator Demo. Pindahkan Simulate failed task ke menu pengembang yang tetap bisa diakses untuk pengujian. Gunakan padding 24–32 px, teks isi 14–16 px, garis pemisah tipis dan aksen kategori yang mengikuti Studio. Pertahankan ukuran shell sesuai Home yang sudah berjalan. Gunakan komponen bersama untuk gambar file, status dan aksi ikon dengan label aksesibel.

## Queue

- Processing menampilkan tugas berjalan dan dijeda, dengan thumbnail 16:9, nama, operasi dan progres. Gunakan satu panel beraksen untuk tugas pertama dan baris ringkas untuk tugas paralel. Persentase teks dan lebar progress bar wajib berasal dari nilai yang sama. Sembunyikan ETA jika tidak tersedia.
- Up next memuat tugas menunggu sesuai urutan scheduler. Tampilkan Pause, Resume dan Cancel sesuai kemampuan adapter. Navigasi tidak menghentikan proses. Tugas selesai masuk ke History satu kali.
- Needs attention menampilkan penyebab dan pemulihan. Untuk folder tidak tersedia, tawarkan Change folder sebelum Retry. Cegah klik ganda. Sembunyikan grup tanpa isi. Bila kosong, tampilkan Queue is empty dengan Browse files dan View history.

## History

- Gabungkan pencarian nama sumber dan hasil dengan filter alat dan tanggal lokal. Urutkan terbaru dahulu dalam grup Today, Yesterday dan tanggal sebelumnya. Gunakan satu keterangan waktu per baris. Bedakan hasil pencarian kosong dan riwayat kosong.
- Klik atau Enter memilih baris. Panel kanan 280–340 px menampilkan preview, operasi, nama sumber, ukuran sebelum dan sesudah, waktu dan Open folder. Pada layar sempit gunakan drawer dengan Esc dan kembalikan fokus saat ditutup. Tampilkan ikon cadangan jika thumbnail tidak tersedia.
- Pertahankan operasi asli saat file hilang. Tampilkan File missing sebagai status terpisah dan nonaktifkan aksi yang tidak tersedia. Menu baris menyediakan Remove from history. Clear history wajib mengonfirmasi cakupan dan jumlah catatan. Kedua aksi hanya menghapus catatan, tidak pernah file di disk.

## Settings

- Buat tiga miniatur System, Light dan Dark dengan CSS dan hero-folder.webp lokal. Gunakan radio group, tanda centang dan fokus keyboard. System mengikuti perubahan tema OS. Pastikan pilihan sinkron dengan tombol tema di toolbar.
- Reduce motion menonaktifkan animasi dekoratif. Reduce transparency mengganti kaca dengan latar solid. Terapkan perubahan langsung, simpan melalui layanan preferensi yang ada dan laporkan jika gagal.
- Output & performance menampilkan folder dan batas tugas berat. Gunakan satu sebagai default awal. Jangan menimpa preferensi tersimpan. Perubahan batas berlaku saat menjadwalkan tugas berikutnya. Jika browser tidak mendukung pemilih path native, jelaskan batasan mode demo.
- Engine status membaca kemampuan aktual. Bedakan hasil audit lama dari ketersediaan runtime. Tampilkan versi hanya bila diketahui. Simpan informasi fase dan kebutuhan MSVC di dokumentasi.

## Uji penerimaan

Uji pada 1366×768, 1920×1080 dan jendela sempit. Pastikan nama panjang tidak menutupi aksi. Uji keyboard, kontras, preferensi setelah reload, antrean aktif saat berganti halaman, gagal dan retry, file hilang, filter gabungan serta pembatalan dialog hapus. Pastikan data pada Home dan History tetap sinkron. Laporkan keterbatasan pengujian native secara terpisah.
