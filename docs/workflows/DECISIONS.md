# Keputusan proyek

| ID | Tanggal | Status | Keputusan dan alasan | Konsekuensi |
|---|---|---|---|---|
| D001 | 2026-12-25 | Disepakati | Tauri v2, Rust dan React untuk Windows lebih dulu agar UI dapat direview di browser dan proses file berjalan lokal. | Ukur WebView2 dan proses anak pada build release. |
| D002 | 2026-12-25 | Disepakati | Tunda AI agar versi awal fokus pada alat inti. | Paket v1.0 tidak memuat model AI. |
| D003 | 2026-12-25 | Disepakati | Gunakan glassmorphism berdasarkan enam referensi. | Uji kontras, keterbacaan dan beban blur. Tema awal masih usulan. |
| D004 | 2026-12-25 | Usulan | Installer Standard membawa mesin inti agar fitur lokal siap setelah instalasi. | Bandingkan ukuran dan lisensi sebelum menetapkan distribusi. |
| D005 | 2026-12-25 | Usulan | Evaluasi build FFmpeg yang lebih ramping (atau shared library bersama FFprobe) sebelum Fase 7, karena build static WinGet saat ini mencapai 278 MB (GPL v3). | Mengurangi risiko melampaui anggaran instalasi Standard (<350 MB) dan memperjelas kepatuhan lisensi GPL/LGPL. |
| D006 | 2026-12-25 | Usulan | Tunda penetapan mesin PDF final sampai Rust toolchain terpasang untuk menguji `lopdf` dan mengevaluasi PDFium pada dokumen teks, scan, dan campuran. | Menghindari pemilihan mesin PDF tanpa bukti kualitas render dan ukuran binary. |
| D007 | 2026-12-25 | Digantikan oleh D008 | Tunda instalasi Visual Studio C++ Build Tools (MSVC) sementara karena keterbatasan storage perangkat. Tandai item Fase 0 berbasis MSVC sebagai pending dan lanjutkan pengembangan frontend Fase 1 di browser (`npm run dev`) dengan pemisahan adapter Demo dan stub Tauri. | Pengembangan UI/UX dan arsitektur frontend tetap berjalan sambil menjaga kesiapan struktur `src-tauri/` untuk integrasi native di Fase 2. |
| D008 | 2026-12-25 | Disepakati | MSVC C++ Build Tools (`18.13.2`, linker `14.52.37025`) dan Windows SDK (`10.0.26100.0`) telah terpasang dan terverifikasi. Tutup seluruh item Fase 0 setelah build release Tauri v2 (`8,35 MB`), benchmark baseline, dan uji nyata `lopdf 0.34.0` (MIT) selesai. | Seluruh prasyarat native Fase 2 terpenuhi; optimasi RAM idle WebView2 (`255,44 MB` private) dan evaluasi rasterizer PDFium dijadwalkan di Fase 4 & 6. |

Untuk revisi keputusan, tambahkan ID baru dan tandai entri lama sebagai digantikan oleh ID tersebut.
