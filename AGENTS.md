# Panduan kerja JettKit

JettKit adalah aplikasi utilitas desktop Windows dengan React, TypeScript, Tauri v2 dan Rust. Gunakan bahasa Indonesia untuk catatan dan laporan kepada pemilik proyek.

## Mulai sesi

1. Baca permintaan terbaru, [status terkini](docs/workflows/CURRENT_STATE.md), [checklist](docs/workflows/PROGRESS.md) dan bagian relevan dari [project plan](JettKit_Project_Plan.md). Ikuti tautan ke sesi terakhir bila tersedia.
2. Periksa struktur direktori, instruksi yang berlaku di subfolder, skrip yang tersedia dan kondisi file. Jika memakai Git, cek git status --short, git diff dan git diff --cached. Periksa juga file baru yang relevan. Pisahkan perubahan pengguna dari pekerjaan sesi ini.
3. Cocokkan catatan dengan kode dan hasil uji. Jika berbeda, jelaskan perbedaan dan koreksi status berdasarkan bukti. Jangan menghapus pekerjaan pengguna, mereset repositori, atau melakukan commit dan push tanpa permintaan.
4. Untuk UI, baca docs/design.md dan tinjau gambar di refrensi/. Untuk perubahan teknis baca docs/architecture.md dan keputusan terkait. Baca hanya bug dan log lama yang relevan.

## Saat bekerja

- Fokus pada tugas pengguna. Untuk permintaan umum “lanjutkan”, mulai dari langkah aktif di CURRENT_STATE.md. Hindari menginisialisasi ulang proyek yang sudah ada.
- Pertahankan pemrosesan lokal, mesin sesuai kebutuhan dan batas tugas berat. Jangan menambah AI, login wajib, layanan cloud atau dependensi Office ke v1.0.
- Pisahkan adapter demo browser dari native. Labeli simulasi secara jelas. Jangan menampilkan status sukses sebelum output native lolos validasi.
- Lindungi file asli dan perubahan pengguna. Validasi input di Rust, hindari shell untuk argumen pengguna, dan bersihkan hanya file sementara milik tugas.
- Uji sesuai perubahan dan skrip yang tersedia. Untuk UI cek tema, keyboard dan ukuran laptop. Untuk Rust uji hasil, kegagalan dan pembatalan. Untuk dokumentasi cek tautan dan konsistensi. Tandai pengujian yang belum dijalankan beserta alasannya.

## Akhiri sesi yang mengubah proyek

1. Periksa kembali diff dan daftar file baru. Buat satu catatan di docs/workflows/sessions/YYYY-MM-DD-NN.md memakai TEMPLATE.md. Gunakan tanggal WIB dan nomor berikutnya yang belum dipakai. Lanjutkan entri yang sama untuk satu sesi. Jangan menimpa sesi sebelumnya.
2. Ringkas hasil, keputusan, file, pengujian nyata, kendala dan langkah berikutnya. Jangan menyimpan kredensial, cookie, token, URL privat, lokasi pribadi atau percakapan mentah.
3. Perbarui CURRENT_STATE.md dan tautkan sesi terakhir. Jaga agar status cukup singkat untuk dibaca sekali lihat. Centang PROGRESS.md hanya jika pekerjaan terbukti selesai. Bila sebagian selesai, tulis sisanya di status.
4. Perbarui CHANGELOG.md untuk perubahan yang berdampak. Gunakan DECISIONS.md untuk pilihan penting berikut alasannya dan BUGS.md untuk masalah teramati. Perbarui design.md atau architecture.md jika keputusan terkait berubah. Jangan menyalin isi sesi ke semua file.
5. Laporkan hasil, tes yang dijalankan, keterbatasan dan langkah berikutnya. Jika berhenti karena kendala, simpan titik lanjut yang spesifik.

Untuk tanya jawab tanpa perubahan, tidak perlu membuat log. Jika pengguna meminta pekerjaan hanya-baca, jangan mengubah file. Dokumentasi diperbarui selama sesi kerja dan tidak memantau editor di latar belakang.
