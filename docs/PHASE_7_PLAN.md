# Rencana Implementasi Fase 7 · Distribusi Windows v1.0 (JettKit)

Dokumen ini adalah rencana teknis, operasional, dan pengujian untuk **Fase 7 · Distribusi Windows v1.0** berdasarkan [JettKit_Project_Plan.md](../JettKit_Project_Plan.md) (Bagian 2, 5, 6, dan 7), checklist [PROGRESS.md](workflows/PROGRESS.md), serta hasil akhir audit Fase 6 pada [sessions/2026-12-25-34.md](workflows/sessions/2026-12-25-34.md).

> [!NOTE]
> Analisis kelayakan teknis berbasis aset resmi `JettKit-Phase7` (`CODEX_PROMPT.md`, `JettKit-Setup.html`, `installer/`, dan `src-tauri/icons/`) telah diselesaikan. Milestone 7.1 (integrasi ikon multi-size & fondasi konfigurasi bundle) dimulai sambil menunggu konfirmasi pemilik untuk opsi visual NSIS vs custom bootstrapper dan paket sidecar.

---

## 0. Analisis Kelayakan Teknis (Design Reference `JettKit-Phase7` vs Tauri v2 / NSIS)

### 0.1 Perbandingan Prototype (`installer/index.html`) vs Kemampuan NSIS Native (Tauri v2)

| Aspek | Acuan `installer/index.html` & `CODEX_PROMPT.md` | Kemampuan Tauri v2 + NSIS Native (`MUI2` + `nsDialogs`) | Status |
|---|---|---|---|
| **Alur 4 Layar** | Welcome → Choose your setup → Installing → All set | Didukung penuh melalui custom `.nsi` template (`bundle.windows.nsis.template`) | **Penuh** |
| **Lokasi & Drive** | Browse folder Windows asli, drive `D:\`, spasi & Unicode, validasi izin tulis & ruang kosong | Didukung penuh (`Unicode true`, `nsDialogs::SelectFolderDialog`, cek disk space & write test) | **Penuh** |
| **Shortcut & Launch** | Checkbox Desktop & Start Menu, checkbox `Launch JettKit after setup` (`Open JettKit` / `Finish`) | Didukung penuh pada halaman setup & finish NSIS | **Penuh** |
| **Progres & Cancel** | Progres nyata + tahapan, konfirmasi Cancel + pembersihan aman, proteksi data saat upgrade/uninstall | Didukung penuh (NSIS progress bar, `onUserAbort`, proteksi `%APPDATA%` & folder output pengguna) | **Penuh** |
| **Ikon Multi-Size** | `icon.ico` (10 ukuran: 256 s.d. 16 px) untuk `.exe`, jendela, shortcut, dan installer | Didukung penuh melalui `bundle.icon` dan `bundle.windows.nsis.installerIcon` | **Penuh** |
| **Visual & Styling** | Frameless rounded 21px, tombol hitam `#16171a`, campuran *Georgia Italic*, animasi CSS float, 4-dot footer | **Batasan Win32 Native**: title bar OS standar, tombol Win32 standar, ilustrasi kiri via BMP (`MUI_WELCOMEFINISHPAGE_BITMAP` 164×314 px), tanpa animasi CSS | **Parsial (selisih visual terdokumentasi)** |
| **WebView2 Runtime** | Pemeriksaan otomatis saat instalasi | Didukung bawaan Tauri v2 (`webviewInstallMode: downloadBootstrapper`, fallback offline opsional) | **Penuh** |

### 0.2 Matriks Perbandingan Objektif 3 Pendekatan Installer (`D009`)

Sebelum finalisasi visual installer v1.0, dilakukan evaluasi objektif terhadap 3 pendekatan:
1. **Pendekatan 1 — NSIS Native Custom Template (`MUI2` + `nsDialogs`)**
2. **Pendekatan 2 — Custom Rust/WebView2 Bootstrapper (Standalone, tanpa NSIS Engine)**
3. **Pendekatan 3 — Hybrid WebView2 UI (`JettKit-Setup.html` offline/lokal) + NSIS Engine** *(dengan fallback otomatis ke NSIS Native bila WebView2 tidak ada, tanpa konten remote)*

| Dimensi Evaluasi | (1) NSIS Native Custom Template | (2) Custom Rust/WebView2 Bootstrapper | (3) Hybrid WebView2 UI (Offline) + NSIS Engine *(Rekomendasi)* |
|---|---|---|---|
| **Visual fidelity terhadap `JettKit-Setup.html`** | **Parsial (~55%)**: Alur 4 layar sama, tetapi title bar Win32 standar, tombol OS native, ilustrasi BMP statis 164×314 px, tanpa font *Georgia Italic* campuran atau rounded 21px. | **Penuh (100%)**: Pixel-perfect sesuai `JettKit-Setup.html`. | **Penuh (100%)** saat WebView2 tersedia (Windows 11 & Win10 terbaru); **Parsial (~55%)** saat fallback ke NSIS Native pada Win10 bersih tanpa WebView2. |
| **Ukuran tambahan aktual / estimasi** | **~0,15–0,3 MB** (stub NSIS bawaan Tauri v2). | **+3,0–6,0 MB** (binary Rust + WebView2 loader + crate ekstraksi LZMA/zip + uninstaller terpisah). | **+0,8–1,5 MB** (launcher WebView2 ringan + `~110 KB` HTML offline) di atas stub NSIS bawaan. Tetap jauh di bawah batas `< 120 MB`. |
| **Kompleksitas implementasi** | **Rendah**: Memanfaatkan template `.nsi` Tauri v2 + `nsDialogs`. | **Tinggi**: Harus menulis ulang ekstraktor arsip, registrasi Add/Remove Programs (ARP), deteksi upgrade, rollback file terkunci, dan uninstaller dari nol. | **Sedang**: NSIS menangani seluruh ekstraksi, ARP, upgrade, dan uninstall; launcher ringan hanya menyajikan UI offline, meneruskan argumen (`/D=`, `/DESKTOP=`, `/STARTMENU=`, `/PROGRESS_FILE=`), dan memantau progress nyata. |
| **Dukungan animasi & glassmorphism** | **Tidak ada**: Win32 GDI statis tanpa CSS backdrop-filter/keyframe. | **Penuh**: CSS modern, glassmorphism, gradasi, `prefers-reduced-motion`, animasi float. | **Penuh** pada mode WebView2 (otomatis mematuhi `prefers-reduced-motion`); degradasi anggun (graceful) ke Win32 native saat fallback. |
| **Progress instalasi aktual** | **Penuh (Native)**: Langsung dari NSIS `InstFiles`. | **Penuh (Manual)**: Perlu implementasi hitung byte & callback ekstraksi sendiri. | **Penuh (Aktual via IPC/Status File)**: Custom `.nsi` menulis milestone & persentase aktual ke file status lokal per tahap (`Preparing`, `Installing media tools`, `Setting up PDF Studio`, `Creating shortcuts`, `Finishing`) yang dibaca real-time oleh Hybrid UI. |
| **Keamanan & privilege elevation (UAC/UIPI/per-user vs per-machine)** | **Sangat Baik**: `RequestExecutionLevel user` (per-user) atau elevasi standar NSIS `both` tanpa permukaan serangan browser engine. | **Berisiko jika tidak dipisah**: Menjalankan proses WebView2/Chromium sebagai Administrator (elevated) melanggar praktik terbaik Microsoft (risiko UIPI & sandbox Chromium). | **Sangat Baik (Privilege Separation)**: UI WebView2 **selalu berjalan unelevated (`asInvoker`)** dengan HTML lokal tersemat (CSP ketat, nol konten remote). Elevasi UAC (`runas`) **hanya** diterapkan pada NSIS Engine bila pengguna memilih lokasi per-machine (`C:\Program Files\...`); lokasi per-user (`%LOCALAPPDATA%\Programs\JettKit`) berjalan tanpa UAC. |
| **Kemudahan maintenance** | **Sangat Mudah**: Satu file `.nsi` standar Tauri v2. | **Sulit**: Memelihara engine instalasi & uninstaller kustom di luar ekosistem Tauri v2. | **Mudah–Sedang**: Engine instalasi tetap 100% NSIS Tauri v2; UI cukup memperbarui HTML/CSS offline (`installer/poc-hybrid/`) dan kontrak argumen sederhana. |
| **Kompatibilitas Windows 10 & 11** | **100%**: Berjalan di semua Win10/11 bahkan tanpa WebView2 (NSIS mengunduh WebView2 untuk aplikasi utama). | **Terbatas (Chicken-and-egg)**: Gagal menampilkan UI di Win10 bersih tanpa WebView2 kecuali membundel WebView2 Fixed Version (`+130 MB+`) atau fallback Win32 terpisah. | **100%**: Deteksi registry WebView2 Runtime sebelum membuka UI; jika tidak ada, otomatis meluncurkan NSIS Native UI secara transparan tanpa gagal. |

- **Keputusan Rekomendasi (`D009`)**: Gunakan **Pendekatan 3 — Hybrid WebView2 UI (Offline/Lokal) + NSIS Engine dengan Fallback NSIS Native** sebagai target utama v1.0. Pendekatan ini memberikan pengalaman visual premium setara `JettKit-Setup.html` tanpa mengorbankan keandalan NSIS, keamanan UAC/UIPI, ataupun kompatibilitas Windows 10 bersih. Proof of Concept (PoC) tersedia di `installer/poc-hybrid/` untuk ditinjau pemilik sebelum integrasi penuh.

### 0.3 Ketersediaan Toolchain & Sidecar Saat Ini (Audit Mesin)
- **Ikon Resmi**: Lengkap dan terverifikasi di `src-tauri/icons/` (`icon.ico` 10 frame 32-bit: 256, 128, 96, 64, 48, 40, 32, 24, 20, 16 px; `32x32.png`; `128x128.png`; `128x128@2x.png`; `icon.png` 512×512; master `JettKit.png` 1024×1024).
- **Tauri CLI & NSIS**: `@tauri-apps/cli` (`cargo-tauri`), `makensis` (NSIS), dan `wix`/`candle`/`light` **belum terpasang** di mesin ini. Diperlukan pemasangan `@tauri-apps/cli` (devDependency) dan NSIS (otomatis via Tauri CLI atau WinGet `NSIS.NSIS`) pada Milestone 7.2.
- **Sidecar Lokal**: `ffmpeg.exe` & `ffprobe.exe` saat ini masih build static WinGet GPL v3 (`~278 MB` total), `pdfium.dll` (`7,51 MiB`) di `D:\tools\pdfium\pdfium.dll`, `yt-dlp.exe` di WinGet. Diperlukan staging build FFmpeg lebih ringkas (essentials/shared) + verifikasi SHA-256 pada Milestone 7.2 agar memenuhi target `< 120 MB` installer & `< 350 MB` terpasang.

---

## 1. Tujuan & Kriteria Kelulusan Fase 7

Mengacu pada Bagian 2, 5, dan 6 `JettKit_Project_Plan.md`:

1. **Packaging & Installer Windows v1.0 (NSIS `.exe` Utama, MSI Opsional)**:
   - Konfigurasi `src-tauri/tauri.conf.json` untuk build produksi v1.0.0 (`bundle.targets: ["nsis"]`, opsi `msi` terpisah bila dibutuhkan), ikon aplikasi lengkap (`.ico` multi-resolusi), metadata versi Windows, `longPathAware` manifest, dan pemeriksaan ketersediaan **WebView2 Runtime** saat instalasi (tampilkan penjelasan kebutuhan internet bila bootstrapper WebView2 harus diunduh).
   - Target ukuran installer Standard `< 120 MB` (terkompresi NSIS) dan ruang instalasi `< 350 MB` (tanpa file keluaran pengguna dan runtime bersama). Laporkan ukuran terkompresi, ukuran terpasang, dan opsi offline WebView2 secara terpisah.
2. **Manajemen Dependensi & Sidecar (`FFmpeg`, `FFprobe`, `PDFium`, `yt-dlp`)**:
   - Skrip persiapan dependensi reproducible (`scripts/prepare-sidecars.ps1` atau setara) yang mengunduh/memverifikasi **versi pin** dan **SHA-256 checksum** untuk `ffmpeg.exe`, `ffprobe.exe`, `pdfium.dll`, dan `yt-dlp.exe` ke direktori staging lokal (tetap di luar Git).
   - Resolusi binary yang konsisten di lingkungan terpasang (`<install_dir>/bin/` atau Tauri resource dir → fallback `YT_DLP_PATH`/`PDFIUM_PATH`/`PATH`).
   - Dokumentasi **pemberitahuan lisensi & atribusi pihak ketiga** (`THIRD_PARTY_LICENSES.md` / `LICENSE`) yang mencakup FFmpeg (LGPL/GPL sesuai build yang dipilih), PDFium (Apache-2.0/BSD), yt-dlp (Unlicense), serta crate Rust & paket npm utama.
3. **Verifikasi Instalasi Bersih, Upgrade, Uninstall & Mode Offline**:
   - Uji instalasi bersih pada **Windows 10 dan Windows 11 x64** tanpa Node.js atau Rust terpasang (mencakup kondisi WebView2 sudah tersedia dan skenario WebView2 belum tersedia).
   - Uji **upgrade** dari versi sebelumnya (memastikan `jettkit.db` SQLite, preferensi Settings, dan riwayat tetap utuh) serta **uninstall** (memastikan file aplikasi/sidecar dibersihkan, sementara **file keluaran pengguna tetap aman 100%**).
   - Uji seluruh alur lokal (**Image Studio, Video Studio, Audio Studio, PDF Studio**) dalam kondisi **tanpa internet (offline)** setelah dependensi terpasang.
4. **Dokumentasi Rilis v1.0 & Prosedur Rollback**:
   - Lengkapi `README.md` pengguna akhir (fitur v1.0, spesifikasi minimum, cara instalasi, cara penggunaan singkat, dan batasan).
   - Susun daftar keterbatasan / **Known Issues v1.0** (termasuk baseline GPU WebView2 `~62 MiB`, Instagram no-cookie `access_restricted`, dan kebutuhan internet untuk Downloader).
   - Finalisasi `CHANGELOG.md` untuk rilis `v1.0.0`, catatan **kebutuhan Code Signing** (SmartScreen Windows) sebelum distribusi publik, serta **prosedur rollback** (downgrade installer & backup/restore `jettkit.db`).

**Kriteria Kelulusan Utama Fase 7** (Bagian 5 `JettKit_Project_Plan.md`):
> Installer dapat digunakan di mesin bersih, file keluaran tetap aman saat uninstall, dan seluruh fitur v1.0 yang diumumkan memiliki bukti uji.

---

## 2. Urutan Kerja (Milestone Fase 7)

### Milestone 7.1 — Manajemen Sidecar, Checksum, Lisensi & Konfigurasi Bundle
- Audit versi & lisensi binary eksternal yang akan dibundel di paket Standard (`ffmpeg.exe`, `ffprobe.exe`, `pdfium.dll`, `yt-dlp.exe`); evaluasi build FFmpeg yang lebih ringkas (mis. essentials vs full) agar total installer NSIS tetap `< 120 MB` dan instalasi `< 350 MB`.
- Buat skrip `scripts/prepare-sidecars.ps1` + manifest checksum (`SHA256SUMS.txt` / JSON) agar proses staging sidecar reproducible tanpa mengomit binary besar ke Git.
- Pastikan resolusi path sidecar di Rust (`engines/ffmpeg.rs`, `engines/pdf.rs`, `engines/downloader.rs`) memprioritaskan direktori resource/install aplikasi sebelum `PATH` sistem.
- Tambahkan `THIRD_PARTY_LICENSES.md` dan verifikasi kelengkapan ikon/metadata di `src-tauri/tauri.conf.json`.

### Milestone 7.2 — Build Installer NSIS (`.exe`) & Pengukuran Ukuran Paket
- Konfigurasi NSIS di `src-tauri/tauri.conf.json` (versi `1.0.0`, mode instalasi per-user/per-machine, pengecekan WebView2, hook uninstall yang tidak menyentuh folder output pengguna).
- Jalankan `npm run tauri build` dan hasilkan installer NSIS `.exe` (+ evaluasi MSI opsional).
- Ukur dan laporkan secara terpisah: ukuran `jettkit.exe`, ukuran installer NSIS terkompresi, ruang disk terpasang, serta SHA-256 installer.

### Milestone 7.3 — Matriks Uji Mesin Bersih, Upgrade, Uninstall & Offline
- Jalankan pengujian pada lingkungan bersih Windows 10 & Windows 11 x64 (VM/Sandbox tanpa Node.js/Rust):
  - Instalasi bersih (WebView2 tersedia & tidak tersedia).
  - Seluruh alur lokal **offline** (Image, Video, Audio, PDF) + verifikasi Downloader saat online.
  - Uji **upgrade** (database SQLite & Settings bertahan) dan **uninstall** (file output pengguna tetap utuh).
  - Cek manual monitor fisik (1366×768, 1920×1080, 4K, DPI 125%–200%) dan soak test stabilitas.

### Milestone 7.4 — Dokumentasi Rilis v1.0, Prosedur Rollback & Sign-Off
- Perbarui `README.md`, `CHANGELOG.md` (`v1.0.0`), daftar keterbatasan / Known Issues, checklist Code Signing (EV/OV Authenticode sebelum rilis publik), dan dokumen prosedur rollback.
- Full regression `cargo test`, `npm run build`, dan build installer final.

---

## 3. Risiko & Mitigasi

| Risiko | Dampak | Mitigasi |
|---|---|---|
| **Ukuran FFmpeg full build (~139 MB × 2)** | Melebihi target installer `< 120 MB` dan instalasi `< 350 MB`. | Evaluasi build FFmpeg essentials/shared-DLL (`ffmpeg` + `ffprobe` berbagi `avcodec`/`avformat` DLL) agar ukuran turun drastis tanpa mengurangi codec inti v1.0. |
| **Peringatan Windows SmartScreen** | Installer tanpa tanda tangan digital menampilkan peringatan *Unknown publisher*. | Dokumentasikan prosedur Code Signing (Authenticode) untuk rilis publik dan sediakan SHA-256 checksum resmi untuk penggunaan pribadi/beta. |
| **Izin distribusi lisensi GPL vs LGPL FFmpeg** | Risiko kepatuhan lisensi jika rilis publik. | Catat jelas jenis build FFmpeg (GPL v3 vs LGPL) dan sertakan teks lisensi + tautan sumber di `THIRD_PARTY_LICENSES.md`. |

---

## 4. Daftar Konfirmasi Pemilik Sebelum Mulai Fase 7

1. **Varian Paket v1.0**: Apakah Fase 7 langsung memaketkan **Installer Standard** (dengan FFmpeg shared/essentials, PDFium, dan yt-dlp) sekaligus, atau memisahkan installer Core + unduh sidecar?
2. **Target Format Installer**: Apakah cukup **NSIS `.exe`** saja untuk v1.0, atau perlu sekaligus menghasilkan **MSI**?
3. **Code Signing**: Untuk rilis v1.0 ini (penggunaan pribadi terlebih dahulu), apakah unsigned installer + SHA-256 checksum sudah mencukupi sebelum sertifikat Code Signing disiapkan untuk rilis publik?
