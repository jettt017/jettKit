# Panduan Pemecahan Masalah (Troubleshooting) — JettKit v1.0.0-rc.4

Dokumen ini merangkum gejala umum yang mungkin ditemui pada Windows 10/11 x64 beserta langkah perbaikannya.

---

## 1. Windows SmartScreen Memblokir Installer

- **Gejala:** Muncul dialog *"Windows protected your PC"* saat menjalankan `JettKit-Setup-1.0.0-rc.4-x64.exe`.
- **Penyebab:** Build `v1.0.0-rc.4` (Published GitHub Pre-release kanonik CI Run `#52297846695`, `40,55 MiB`) belum ditandatangani dengan sertifikat Code Signing Authenticode.
- **Solusi:**
  1. Verifikasi SHA-256 file installer yang Anda unduh sesuai [docs/INSTALLATION.md](INSTALLATION.md) (`2d8bda439578eeef5faaf7f53374d3cd9a5bb3f225de1d238ab66537d6ca7fb4`) atau [docs/PUBLIC_TESTING_GUIDE.md](PUBLIC_TESTING_GUIDE.md).
  2. Jangan menonaktifkan antivirus; lanjutkan hanya jika checksum cocok 100% dengan rilis resmi.

---

## 2. Downloader Mengembalikan `access_restricted` (Instagram / Konten Privat)

- **Gejala:** Analisis atau unduhan tautan Instagram/YouTube menampilkan error `access_restricted`.
- **Penyebab:** JettKit v1.0 menerapkan kebijakan privasi *no-cookie* (`--no-cookies-from-browser`) dan tidak melewati login/DRM. Konten yang memerlukan akun atau dibatasi usia/wilayah tidak dapat diunduh.
- **Solusi:** Pastikan tautan bersifat publik dan dapat diakses tanpa login di browser mode Incognito.

---

## 3. Downloader Gagal di Tengah Jalan (Jaringan Terputus)

- **Gejala:** Status tugas menjadi `failed` dengan error jaringan (`network_error`, `timeout`, atau `rate_limited`).
- **Solusi:** Klik **Retry** pada halaman **Queue**. JettKit secara otomatis mempertahankan file parsial `.part` dan melanjutkan unduhan menggunakan HTTP `Range` (`206 Partial Content`) jika server mendukungnya, tanpa mengunduh ulang dari nol.

---

## 4. Video Studio Gagal pada Akselerasi GPU (`NVENC` / `QSV` / `AMF`)

- **Gejala:** Encoding GPU gagal pada driver lama atau kartu grafis tertentu.
- **Solusi:**
  - JettKit secara otomatis melakukan **fallback ke CPU** sambil mempertahankan codec target.
  - Anda juga dapat memaksa mode CPU secara permanen melalui **Settings → Hardware Acceleration → CPU Only**.

---

## 5. Error `output_folder_unavailable` atau `insufficient_storage`

- **Gejala:** Tugas ditolak sebelum berjalan karena folder tujuan tidak dapat ditulis atau ruang disk tidak mencukupi.
- **Solusi:**
  1. Buka **Settings → Default Output Folder** dan pilih folder yang memiliki izin tulis (bukan folder sistem read-only).
  2. Pastikan drive tujuan memiliki ruang kosong yang cukup untuk file output dan file sementara.

---

## 6. Aplikasi Ditutup Paksa atau Crash Saat Tugas Berjalan

- **Gejala:** Saat JettKit dibuka kembali, tugas sebelumnya berstatus `interrupted`.
- **Solusi:** Ini adalah perilaku proteksi data normal (SQLite crash recovery). Buka halaman **Queue** lalu klik **Retry** untuk menjalankan ulang tugas tersebut secara aman. File asli Anda tidak pernah dimodifikasi.

---

## 7. Thumbnail PDF atau PDF → Images Tidak Tersedia (`pdfium_unavailable`)

- **Gejala:** Operasi struktur PDF (Merge, Split, Rotate, Compress) berjalan normal, tetapi thumbnail/ekspor gambar menampilkan peringatan PDFium tidak tersedia.
- **Penyebab:** File `bin\pdfium.dll` hilang atau dikarantina antivirus.
- **Solusi:** Periksa karantina Windows Security/antivirus untuk `<install_dir>\bin\pdfium.dll`, atau lakukan *in-place reinstall* menggunakan installer JettKit.

---

## 8. Membersihkan Cache / Reset Pengaturan

Jika ingin mengatur ulang pengaturan dan riwayat JettKit sepenuhnya:
1. Tutup JettKit (pastikan tidak ada proses `jettkit.exe` di Task Manager).
2. Cadangkan atau hapus file `%APPDATA%\com.jettt.jettkit\jettkit.db`.
3. Buka kembali JettKit; database bersih akan dibuat otomatis.
