# JettKit · Phase 1.5

## Prompt untuk Codex

> Baca AGENTS.md, status terbaru di docs/workflows/ dan seluruh REDESIGN_GUIDE.md. Buka refrensi/JettKit-Home.png sebagai target visual utama. Implementasikan AppShell dan Home React menggunakan aset lokal di bawah. Periksa perubahan lokal terlebih dahulu. Pertahankan navigasi, keyboard, data dan adapter yang sudah berjalan. Uji kedua tema di browser, ambil screenshot hasil, bandingkan dengan target, perbaiki selisih dan perbarui catatan sesi. Laporkan tes yang berjalan dan yang masih tertunda. Jangan mengubah backend, commit atau push.

## Komposisi dan aset

- Periksa src/app/AppShell.tsx, src/features/home/HomeView.tsx dan src/index.css pada checkout aktual. Buat Home fleksibel tanpa batas max-w-6xl global, sambil mempertahankan lebar baca halaman lain. Sidebar 200–240 px, toolbar 56–64 px, gutter 24–36 px. Sediakan mode ringkas untuk jendela sempit.
- Pakai src/assets/branding/jettkit-logo.svg sebagai mask CSS dengan background currentColor, ukuran 30 px di samping teks JettKit. Hitam pada tema terang dan putih pada tema gelap.
- Smart Drop memakai gradasi radial sian, lavender, peach di kanan. Di kiri tulis “Drop files here”, “Images, video, audio and PDFs”, Browse files dan Paste URL. Judul 36–56 px. Tinggi panel clamp(230px, 32vh, 360px). Pasang src/assets/illustrations/hero-folder.webp di kanan dalam area 45% lebar dengan object-fit contain. Beri bayangan lembut lewat CSS dan pointer-events none. Saat drag aktif sorot batas dan angkat folder 4 px.
- Gunakan WebP untuk runtime. PNG transparan adalah sumber resolusi penuh. Hindari glob yang membundel dua versi. Jangan impor screenshot ke aplikasi. Terapkan latar terang #fafafa atau gelap #111318, lalu sesuaikan kontras gradasi di belakang teks.
- Quick actions memakai lima tombol tanpa bingkai dalam satu baris desktop. Kotak gambar 100–136 px dengan object-fit contain. Samakan ukuran optis, perkecil PDF dan Download bila terlihat dominan. Teks 15–18 px. Pada lebar terbatas gunakan grid adaptif. Hover naik 3 px selama 180 ms. Hormati reduced motion dan fokus keyboard.

| src/assets/icons/ | Label | Tujuan |
|---|---|---|
| video-glass.webp | Compress video | Video Studio, kompres |
| image-glass.webp | Convert image | Image Studio, konversi |
| pdf-glass.webp | Merge PDF | PDF Studio, gabung |
| audio-glass.webp | Extract audio | Video Studio, ekstrak audio |
| download-glass.webp | Download | Downloader |

Gunakan tombol semantik dan alt kosong untuk ilustrasi berlabel. Jika aksi belum tersedia, jelaskan statusnya. Pertahankan satu indikator Demo. Recent activity menampilkan maksimal tiga pekerjaan aktual dari adapter, dengan thumbnail atau ikon cadangan, nama, operasi, ukuran, waktu dan aksi folder sesuai kemampuan. Tangani daftar kosong. Jangan menyalin angka contoh mockup.

## Pemeriksaan

Uji 1366×768 dan 1920×1080 di dua tema serta jendela sempit. Cek label tidak terpotong, urutan Tab, Ctrl+K, pilihan file, drag and drop, Paste URL, kelima shortcut, View history, pergantian tema dan build frontend. Catat hasil review Home sebelum menerapkan pola visual ke halaman Studio.
