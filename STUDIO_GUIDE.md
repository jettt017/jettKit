# JettKit Phase 1.5 | Downloader dan Studio

## Prompt untuk Codex

> Baca AGENTS.md, docs/workflows/CURRENT_STATE.md dan panduan ini. Periksa kelima mockup di refrensi/studios/ serta implementasi terkini. Redesign Downloader, Video Studio, Audio Studio, Image Studio dan PDF Studio di frontend React. Gunakan Home yang sudah disetujui, AppShell dan aset WebP lokal yang ada. Pertahankan perilaku aktif, navigasi, state dan adapter demo. Lakukan review visual di browser dan perbaiki perbedaan. Catat hasil pengujian aktual di workflows. Jangan commit atau push.

## Aturan bersama

Pertahankan Home, sidebar, tema, pencarian dan title bar. Gunakan satu judul halaman dan satu badge Demo. Pindahkan kontrol skenario pengujian ke menu developer. Hapus label fase, milestone dan formula dari UI utama. Mockup hanya panduan visual. Jangan impor ke bundle, salin nilai contoh sebagai data nyata atau gunakan screenshot sebagai latar.

Gunakan urutan Video.png untuk keempat Studio meski urutan gambar lain berbeda. Ringkasan file dengan ikon kaca dan gradasi tipis, tab operasi, kemudian preview fleksibel dan panel output 320–420 px. Atur padding 20–32 px. Hindari batas max-w-6xl bersama. Pada lebar konten di bawah 880 px susun panel vertikal. Jaga ukuran teks isi 14–16 px. Gunakan ikon yang sesuai dari src/assets/icons/. Prioritaskan keterbacaan tema gelap. Hindari blur bertumpuk dan animasi terus-menerus.

Sebelum memilih file tampilkan area drop dan Browse files, format didukung dan opsi contoh di mode demo. Setelah input valid tampilkan preview, Replace dan Remove. Pertahankan pilihan saat ada galat. Tampilkan alasan dan aksi pemulihan di area terkait. Jangan menyatakan file tersimpan dari simulasi. Fitur yang belum didukung diberi alasan atau simulasi eksplisit. Lepaskan object URL saat input diganti.

## Detail layar

- Downloader.png · Gunakan panah biru, input kosong, Paste dan Analyze. Tampilkan hasil setelah analisis sukses, dengan pilihan format dan resolusi yang tersedia untuk media berizin. Jika URL berubah, reset hasil lama. Tangani offline, privat, URL salah dan akses terbatas. Gunakan antrean yang ada agar tidak ada unduhan ganda.
- Video.png · File lavender, player 16:9, timeline dan posisi playback sinkron. Compress, Convert, Trim, Extract audio. Pertahankan Merge jika tersedia. Tampilkan estimasi untuk target valid saja. Tempatkan detail bitrate di Advanced.
- Audio.png · Gunakan bentuk gelombang oranye dari file atau sampel demo berlabel. Sinkronkan selection, input waktu dan playhead. Validasi 0 ≤ awal < akhir ≤ durasi. Satu pemilih format saja. Tanpa cover art gunakan gradasi, jangan menambahkan foto acak. Opsi fade hanya bila didukung.
- Image.png · Gradasi mint, Convert, Compress, Resize. Slider pembanding menggeser batas dua versi gambar pada posisi dan zoom identik. Jika belum ada hasil preview, tampilkan Original saja. Sesuaikan pengaturan kualitas dengan encoder dan beri tahu jika transparansi akan hilang.
- PDF.png · Aksen koral, Merge, Split, Compress, Export. Satu tombol Add files, kelompok halaman per dokumen, pindah urutan lewat drag atau keyboard, preview besar sesuai halaman terpilih. Satukan opsi keluaran dalam satu panel. Disable Merge jika kurang dari dua dokumen. Jangan menjanjikan preservasi bookmark tanpa dukungan mesin.

## Verifikasi

Uji 1366×768 dan 1920×1080, kedua tema dan jendela sempit. Cek keyboard, kontras, teks panjang, kondisi kosong, input valid dan gagal, pembatalan serta perpindahan dari Quick Actions. Jalankan lint dan build yang tersedia. Simpan screenshot per layar. Pisahkan hasil review UI dari pengujian native yang masih tertunda.
