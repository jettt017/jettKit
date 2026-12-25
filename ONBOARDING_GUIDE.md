# JettKit | First launch

## Prompt siap tempel ke Codex

Baca AGENTS.md, status di docs/workflows/ dan ONBOARDING_GUIDE.md. Periksa perubahan lokal dan lima mockup PNG di refrensi/onboarding/. Implementasikan onboarding lima langkah di React + TypeScript berdasarkan panduan ini. Gunakan WebP transparan di src/assets/onboarding/ dan logo JettKit yang sudah ada. Buat teks, tombol, indikator dan pengaturan sebagai elemen interaktif. Pertahankan fungsi utama, tema dan preferensi pengguna. Uji alur di browser, bandingkan tiap layar dengan mockup, perbaiki perbedaan lalu perbarui dokumentasi workflows. Laporkan tes yang dilakukan dan keterbatasannya. Jangan commit atau push.

## Urutan dan konten

| Langkah | WebP | Baris utama | Serif miring | Deskripsi |
|---|---|---|---|---|
| 01 / Welcome | 01-welcome.webp | Everything you need. | In one place. | Download, convert and compress your files in one desktop app. |
| 02 / Downloader | 02-downloader.webp | Save what | inspires you. | Download videos you own or have permission to save. |
| 03 / Media Studio | 03-media.webp | Create more. | With less effort. | Trim videos, resize images and convert audio in one workspace. |
| 04 / PDF Studio | 04-pdf.webp | Documents, | simplified. | Merge, split and compress PDFs, or turn pages into images. |
| 05 / Personalization | 05-personalization.webp | Your files. | Your control. | Process files on your device and choose where to save them. |

## Komposisi

- Render satu komponen dengan data lima langkah. Mockup dan masters PNG hanya untuk review. Satu ilustrasi utuh per layar. Jangan memuat mockup sebagai latar. Gunakan logo dari src/assets/branding/jettkit-logo.svg bila tersedia dan wordmark JettKit terpisah.
- Isi jendela tanpa sidebar. Pertahankan kontrol jendela native dan area drag jika title bar kustom. Latar terang #FAFAFA, teks #101010 dan #626262. Gunakan token aplikasi untuk mode gelap. Padding sekitar 3.4vw. Header logo kiri dan Skip kanan. Bagian utama 46% teks dan 54% ilustrasi. Footer tetap terlihat dengan lima indikator di kiri dan navigasi kanan.
- Gunakan sans UI yang tersedia, judul tebal clamp(40px,5vw,82px), baris kedua Instrument Serif Italic lokal bila tersedia atau Georgia italic. Jangan mengambil font dari jaringan. Pada layar pendek kecilkan ilustrasi dan judul. Pada jendela sempit susun vertikal dan izinkan konten bergulir.
- Impor glow.css. Bungkus img dekoratif alt kosong dalam div className="jk-art" data-art="media" dengan ukuran persegi responsif. Nilai data-art sama dengan nama WebP tanpa angka, tanda hubung awal dan ekstensi. Set --jk-glow ke .22 pada tema gelap atau 0 untuk reduced transparency. Batasi overflow dekorasi. Gunakan slide 16px dan fade 240ms sesuai arah, tanpa animasi berulang. Hormati reduced motion.
- Setiap indikator dapat dipilih dengan keyboard dan berlabel. Tandai langkah aktif dengan aria-current="step". Setelah berpindah, fokuskan judul. Hindari tombol panah global ketika pengguna memilih tema.

## Perilaku

1. Tampilkan sebelum Home saat pertama kali dibuka. Simpan status lokal melalui layanan preferensi yang ada. Jika ditutup sebelum selesai, lanjutkan dari langkah tersimpan. Hindari kilatan Home saat membaca status.
2. Get started membuka langkah 2. Back dan Next mengubah langkah. Skip pada langkah 1–4 menyimpan status dilewati, mempertahankan preferensi lama dan membuka Home.
3. Pada langkah 5 tampilkan System, Light, Dark dan folder output dengan Change. Isi dari Settings. Gunakan dialog folder native jika tersedia. Dalam browser jelaskan batasan dan izinkan pengguna melanjutkan tanpa mengubah folder. Start using JettKit menyimpan pilihan dan status selesai, lalu membuka Home. Jika penyimpanan gagal, tawarkan coba lagi atau lanjut untuk sesi ini.
4. Tambahkan Replay onboarding di Settings tanpa mereset data atau antrean. Jika replay dibatalkan, pulihkan preferensi dan kembali ke Settings. Jangan tampilkan demo seolah-olah backend telah berfungsi.

## Verifikasi

Uji instalasi baru, reload di langkah 3, Skip, Back, Next, penyelesaian, buka ulang, replay, perubahan tema, pembatalan pemilih folder dan navigasi keyboard. Cek 1366×768, 1920×1080 serta jendela sempit. Jalankan lint dan build sesuai skrip proyek. Jangan tandai integrasi native lulus berdasarkan browser.
