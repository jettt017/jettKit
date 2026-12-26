# Kebijakan Privasi & Pemrosesan Lokal (JettKit)

**Berlaku untuk:** JettKit `v1.0.0-rc.2` (Windows x64)  
**Prinsip Utama:** **Local-First, Zero Telemetry, Zero Account.**

---

## 1. Pemrosesan 100% Lokal

Seluruh operasi pada modul **Image Studio**, **Video Studio**, **Audio Studio**, dan **PDF Studio** dijalankan sepenuhnya di komputer Anda menggunakan mesin lokal (Rust, FFmpeg, FFprobe, `lopdf`, dan PDFium):

- **Tidak ada unggah file ke server/cloud.** File gambar, video, audio, dan PDF Anda tidak pernah meninggalkan perangkat Anda.
- **Tidak ada akun atau login wajib.** JettKit tidak mengumpulkan alamat email, nama pengguna, atau identitas pribadi.
- **Tidak ada telemetri, analitik, atau crash reporting otomatis.** JettKit tidak mengirim data penggunaan ke pihak pertama maupun pihak ketiga.

---

## 2. Kapan Jaringan Digunakan?

JettKit hanya mengakses internet dalam **satu kondisi eksplisit**:

- Saat Anda secara sadar memasukkan URL dan menekan tombol **Analyze** atau **Download** pada modul **Downloader** (`yt-dlp`).
- Komunikasi jaringan terjadi langsung antara perangkat Anda dan platform sumber media yang Anda masukkan (allowlist HTTPS: YouTube, TikTok, Instagram publik).
- JettKit menjalankan `yt-dlp` dengan flag `--ignore-config` dan `--no-cookies-from-browser`, sehingga **tidak membaca cookie browser Anda** dan **tidak melewati mekanisme DRM/login**.
- Parameter query sensitif pada URL disanitasi sebelum disimpan ke database lokal `jettkit.db`.

---

## 3. Data yang Disimpan Secara Lokal

JettKit menyimpan data konfigurasi dan riwayat tugas hanya di komputer Anda pada lokasi berikut:

- **Database & Pengaturan:** `%APPDATA%\com.jettt.jettkit\jettkit.db`
  - Berisi preferensi aplikasi (tema, *reduced motion*, *transparency mode*, *default output folder*, *max concurrency*, *hardware acceleration*) serta daftar antrean/riwayat tugas (path file lokal, status, ukuran, dan durasi).
- **File Sementara:** `%TEMP%\.jettkit-*` dan cache preview gambar lokal.
  - File sementara dibersihkan otomatis saat tugas selesai, dibatalkan, atau saat TTL cleanup berjalan.
- **File Output:** Hanya ditulis ke folder output yang Anda pilih, dengan proteksi anti-timpa (*collision-safe naming* seperti `file (1).webp`) sehingga file asli Anda tidak pernah ditimpa atau dihapus.

---

## 4. Keamanan Akses File (`assetProtocol`)

Untuk menampilkan preview gambar, audio, dan video secara native di antarmuka:

- JettKit menerapkan otorisasi **per-file (`allow_file`)** secara ketat hanya untuk file input yang Anda pilih, file output hasil tugas, dan entri yang tercatat di History.
- JettKit tidak membuka akses direktori rekursif ke seluruh drive atau folder sistem.

---

## 5. Penghapusan Data

- Menjalankan **Uninstall** akan menghapus binary aplikasi dan sidecar, namun **sengaja mempertahankan** `%APPDATA%\com.jettt.jettkit\` agar pengaturan dan riwayat Anda aman saat upgrade.
- Jika Anda ingin menghapus seluruh jejak data lokal secara permanen, hapus folder `%APPDATA%\com.jettt.jettkit\` secara manual setelah uninstall.
