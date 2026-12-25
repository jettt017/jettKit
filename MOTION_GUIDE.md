# JettKit | Phase 1.7 · Motion Design & Loading

Buka [Motion Playground](refrensi/motion/JettKit_Motion.html) langsung di browser. Pilih adegan, kecepatan dan tema lalu tekan Replay. File ini mandiri dan berisi aset lokal tertanam. Angka, durasi tunggu, preview Studio dan hasil ekspor hanyalah contoh. Gunakan [SVG](src/assets/motion/jettkit-reveal.svg) sebagai sumber logo. Salin [prompt](CODEX_PROMPT.md) ke Codex pada repositori lokal.

## Urutan gerak

| Adegan | Timing pada 1× | Implementasi |
|---|---|---|
| Splash | 0–680 ms | Tiga bidang logo masuk bergantian dengan rotasi ringan. |
| Wordmark | 510–1200 ms | Geser simbol ke kiri lalu ungkap tulisan JettKit melalui mask overflow hidden. |
| Tagline | 1120–1500 ms | Tampilkan *One app. Every tool.* memakai serif italic. |
| Handoff | 1800–2400 ms | Logo berpindah ke pojok kiri atas sambil Welcome masuk. Pada kunjungan berikutnya arahkan ke Home dan persingkat sesuai kesiapan aplikasi. |
| Onboarding selesai | 0–1600 ms | Logo dan *You're all set.* lalu menuju sidebar Home. Skip cukup fade singkat. |
| Skeleton | ambang 200 ms | Batalkan timer saat data siap. Shimmer 1500 ms per siklus hanya selama menunggu. |
| Navigasi | 110 + 190 ms | Panel isi keluar 12 px lalu panel baru masuk. Sidebar tetap. Durasi contoh 1200 ms mencakup waktu melihat kedua layar. |
| Proses dan sukses | sesuai event + 800 ms | Ikuti progres engine. Setelah output divalidasi, gambar centang dan tampilkan hasil. Jangan menunda akses hasil. |

## Integrasi

- React + TypeScript. Gunakan Motion bila sudah tersedia atau Web Animations API dan CSS seperti contoh. Hindari dua library animasi. Gunakan easing cubic-bezier(.2,.8,.2,1). Prioritaskan transform dan opacity.
- Gunakan satu lapisan splash di dalam jendela. Inisialisasi preferensi dan adapter secara paralel. Batas 2,4 detik adalah acuan kreatif. Jika siap lebih cepat, potong bagian diam dan langsung lakukan transisi. Untuk penggunaan rutin target maksimal 0,8–1,2 detik dan jangan tahan interaksi hanya untuk animasi. Jika lambat, tampilkan status indeterminate dan opsi pemulihan saat gagal.
- Mount SVG satu kali per pembukaan. Untuk inline JSX sesuaikan className, style dan nama atribut SVG. Ubah --jk-time untuk mempercepat. SVG eksternal memakai preferensi OS. Bila tema aplikasi berbeda gunakan inline currentColor dan nonaktifkan animasi path saat Reduce motion aktif.
- Ukur bounding box sumber dan tujuan setelah layout stabil. Sembunyikan logo tujuan dengan visibility selama perpindahan. Gunakan satu elemen sementara dengan transform-origin kiri atas. Setelah selesai, tampilkan logo tujuan dan bersihkan overlay. Saat resize, target hilang atau sidebar terlipat, gunakan fade aman.
- Jangan memicu ulang splash saat mengganti tema, berpindah rute atau melakukan replay onboarding. Simpan preferensi sebelum konfirmasi selesai. Untuk mode demo tetap beri indikator Demo.
- React.lazy dan Suspense untuk halaman berat. Gunakan placeholder lokal untuk data dan thumbnail. Pertahankan data lama saat refresh. Jangan menyembunyikan seluruh aplikasi. Hentikan shimmer saat selesai atau tersembunyi. Jika gagal tampilkan pesan dan Retry.
- Queue harus tetap berjalan saat navigasi. Gunakan event per job, tampilkan persen dan ETA hanya jika valid. Gunakan progress indeterminate bila tidak diketahui. Cegah dua notifikasi untuk ID yang sama. Sukses cukup tampil dalam panel hasil atau toast. Jangan mengambil fokus dari pengguna yang pindah halaman.
- Bersihkan timer, requestAnimationFrame, animasi dan listener saat unmount. Hindari eksekusi ganda di StrictMode. Hormati preferensi gerak OS dan Settings. Reduced Motion menghilangkan gerak dekoratif, shimmer, rotasi dan perpindahan spasial. Reduced Transparency meniadakan glow. Gunakan role=status untuk transisi penting dan progressbar untuk tugas.

## Uji penerimaan

- [ ] First launch menuju Welcome, peluncuran berikut ke Home tanpa flash dan logo ganda.
- [ ] Finish, Skip, dan Replay dari Settings mempertahankan preferensi serta antrean.
- [ ] Data siap dalam 100 ms tanpa skeleton. Uji juga 500 ms, kegagalan dan retry.
- [ ] Pergantian rute cepat, resize dan tema saat logo bergerak tidak meninggalkan overlay.
- [ ] Uji cancel, gagal, durasi tak diketahui dan hasil valid. Tampilkan konfirmasi sekali.
- [ ] Periksa tema terang dan gelap, keyboard, Reduced Motion, 1366×768 serta 1920×1080. Catat hasil browser dan native terpisah.
