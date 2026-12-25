# JettKit Production Hybrid Installer (`D009` Pendekatan 3)

Direktori ini berisi implementasi produksi **Hybrid WebView2 Offline UI + NSIS Engine dengan Native NSIS Fallback** sesuai keputusan `D009`.

## Arsitektur & Komponen

1. **`ui/index.html` (Offline WebView2 UI)**
   - Sumber kebenaran visual: `JettKit-Setup.html` & `installer/index.html`.
   - Menggunakan aset resmi `installer/assets/welcome.webp`, `installer/assets/icon.png`, dan `src-tauri/icons/icon.ico` (tanpa placeholder `JK`).
   - CSP ketat (`default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src 'self' data:`), 0 URL remote.
   - **Tanpa simulated progress berbasis timer**: progress hanya diperbarui melalui event IPC aktual dari NSIS Engine (`progress.json`) atau indikator indeterminate bila persentase belum tersedia.
   - Layar sukses (`All set.`) **hanya** tampil setelah NSIS selesai (`exitCode == 0`) dan host memverifikasi keberadaan `jettkit.exe`.

2. **`launcher/` (Rust Native Host — Unelevated `asInvoker`)**
   - **Native NSIS Fallback**: memeriksa registry WebView2 Runtime sebelum membuka UI; jika tidak tersedia, langsung menjalankan `JettKit-Engine.exe` dalam mode interaktif native.
   - **Privilege Separation**: UI WebView2 selalu berjalan **unelevated (`asInvoker`)**. Elevasi UAC (`runas`) hanya diminta untuk proses `JettKit-Engine.exe` apabila pengguna memilih direktori per-machine (mis. `C:\Program Files\JettKit`).
   - **Validasi Integritas Payload (SHA-256)**: memverifikasi SHA-256 `JettKit-Engine.exe` terhadap manifest `payload.sha256` sebelum dieksekusi.
   - **Validasi IPC & Argumen Ketat**: allowlist aksi (`init`, `browse_folder`, `validate_path`, `start_install`, `cancel_install`, `finish_install`, `close_window`), tanpa akses shell bebas di WebView2, validasi path Windows (termasuk drive `D:\`, Unicode, izin tulis, dan ruang disk kosong aktual).

3. **`nsis/jettkit-installer.nsi` (NSIS Engine + Native Fallback)**
   - Mode Hybrid (`/S /PROGRESS_FILE=... /DESKTOP=... /STARTMENU=... /D=...`) menulis progres aktual ke file JSON lokal.
   - Mode Native Fallback (tanpa `/S`) menampilkan wizard MUI2 + nsDialogs native dengan `icon.ico` resmi.
   - Proteksi data pengguna: Uninstaller **tidak pernah** menghapus `%APPDATA%\com.jettt.jettkit` (`jettkit.db`) atau folder output pengguna.
