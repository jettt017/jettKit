# Known Issues & Keterbatasan (JettKit v1.0.0-rc.3)

Dokumen ini mencatat seluruh keterbatasan yang diketahui, pengujian yang masih berstatus *Blocked*, serta perilaku non-blocking pada **JettKit `v1.0.0-rc.3`** secara jujur berdasarkan hasil audit aktual.

---

## 1. Distribusi & Keamanan Windows

1. **Installer Belum Ditandatangani (Unsigned Pre-release `v1.0.0-rc.3`)**
   - **Dampak:** Windows Defender SmartScreen dapat menampilkan peringatan *"Windows protected your PC"* saat menjalankan `JettKit-Setup-1.0.0-rc.3-x64.exe` di perangkat baru.
   - **Rencana:** Terapkan sertifikat Code Signing Authenticode (SignPath Foundation) sebelum rilis publik `v1.0.0`.
   - **Workaround:** Verifikasi checksum SHA-256 terlebih dahulu (`0db47e8655932b02c6c243da47b0a2abe835728bbd7ab12436e3087d91cd3e77`, lihat [docs/INSTALLATION.md](docs/INSTALLATION.md)), lalu klik *More info* → *Run anyway*.

2. **Kanonisasi Artefak CI (`v1.0.0-rc.3`)**
   - **Status:** Mulai `v1.0.0-rc.3`, ketidakcocokan checksum antara build lokal dan build CI telah diselesaikan sepenuhnya: satu artefak kanonik GitHub Actions CI Run `#52254617350` (`40,37 MiB`, SHA-256 `0db47e8655932b02c6c243da47b0a2abe835728bbd7ab12436e3087d91cd3e77`) menjadi satu-satunya sumber unduhan di GitHub Releases maupun Website.

---

## 2. Platform & Fitur

2. **Instagram pada Downloader (No-Cookie Policy v1.0)**
   - **Perilaku:** Tautan Instagram yang memerlukan login atau dibatasi oleh platform akan mengembalikan error terstruktur `access_restricted` (sesuai desain privasi v1.0 yang melarang `--cookies-from-browser` dan bypass autentikasi).
   - **Workaround:** Hanya tautan publik yang tidak dibatasi login oleh platform yang dapat diunduh tanpa cookie.

3. **PDF Terenkripsi / Berpassword**
   - **Perilaku:** JettKit v1.0 secara sengaja menolak PDF terenkripsi dengan pesan jelas agar tidak merusak struktur enkripsi atau gagal diam-diam.

4. **Mode Reduced Transparency & Baseline RAM WebView2**
   - **Perilaku:** Pada mode *Reduced Transparency*, Idle CPU turun ~48% (`0,13%`) dan warm start lebih cepat (`79–97 ms`), namun `PrivateMemorySize64` total tetap berada di kisaran `~149–152 MiB` (di bawah target `≤ 155 MiB`, dengan `rust-main` hanya `4,87 MiB`) karena baseline memori proses GPU Chromium/WebView2 tidak dapat ditekan di bawah `~61 MiB`.
   - **Catatan Instalasi Baru:** Pada peluncuran pertama di direktori instalasi baru, WebView2 dapat mengalami lonjakan sementara RAM (`~226 MiB`) saat membangun profil/shader cache awal, lalu kembali stabil ke median `149,29 MiB` pada peluncuran berikutnya.

---

## 3. Pengujian yang Masih Berstatus Blocked (Sebelum Public Release)

Pengujian berikut belum dapat dijalankan pada mesin pengembang saat ini dan **wajib diselesaikan sebelum rilis publik `v1.0.0`**:

1. **Clean Windows 10 x64 VM** (tanpa Rust, Node.js, FFmpeg, atau yt-dlp global).
2. **Clean Windows 11 x64 VM** (tanpa Rust, Node.js, FFmpeg, atau yt-dlp global).
3. **Uji Fallback Installer saat WebView2 Runtime Tidak Terpasang** (mesin pengembang memiliki WebView2 `v159.0.4402.78` bawaan).
4. **Uji Air-Gapped Penuh di UI Desktop** (NIC fisik dimatikan total; saat ini verifikasi offline dilakukan pada level engine lokal & bundle `custom-protocol`).
5. **Soak Test 30–60 Menit Penuh** (saat ini baru terverifikasi pada profiling 5× terkontrol 60 detik per run dengan delta `-0,76` s.d. `-1,74 MiB` dan `0` orphan process).

---

## 4. Teknis Non-Blocking

6. **19 Clippy Style Warnings (Non-Error)**
   - `cargo clippy --all-targets` lulus dengan **0 error**, namun masih terdapat 19 *style warnings* (`derivable_impls`, `too_many_arguments`, `manual_div_ceil`, dll.) yang tidak memengaruhi stabilitas atau performa runtime.
7. **Review Visual Pemilik (Fase 1)**
   - Item review visual dua tema pada layar laptop di `docs/workflows/PROGRESS.md` masih terbuka menunggu konfirmasi langsung dari pemilik proyek.
