# Panduan Instalasi JettKit (v1.0.0-rc.4 · Windows x64)

## 1. Persyaratan Sistem

- **OS:** Windows 10 (64-bit, versi 1903+) atau Windows 11 (64-bit).
- **Arsitektur:** `x64`.
- **Ruang Disk:** Minimal `150 MiB` kosong saat instalasi (`~87,16 MiB` ukuran terpasang + ruang sementara ekstraksi) + ruang untuk file output media/PDF.
- **Runtime:** Microsoft Edge WebView2 Runtime (bawaan Windows 11 / sebagian besar Windows 10; bila absen, installer otomatis jatuh ke mode NSIS native).

---

## 2. Verifikasi Integritas Checksum (SHA-256)

Sebelum menjalankan installer pre-release `JettKit-Setup-1.0.0-rc.4-x64.exe`, pastikan checksum SHA-256 cocok 100%:

```powershell
# PowerShell (Windows)
(Get-FileHash -Algorithm SHA256 .\JettKit-Setup-1.0.0-rc.4-x64.exe).Hash.ToLower()
```

Atau menggunakan `certutil`:

```cmd
certutil -hashfile JettKit-Setup-1.0.0-rc.4-x64.exe SHA256
```

**Checksum Resmi Kanonik Published GitHub Pre-release `v1.0.0-rc.4` (Website & GitHub Releases — CI Run `#52297846695`):**

- **File:** `JettKit-Setup-1.0.0-rc.4-x64.exe`
- **Ukuran:** `42.516.649` bytes (`40,55 MiB`)
- **SHA-256:** `2d8bda439578eeef5faaf7f53374d3cd9a5bb3f225de1d238ab66537d6ca7fb4`

> [!NOTE]
> Installer publik `v1.0.0-rc.4` pada Website dan GitHub Releases berasal **100% dari satu artefak kanonik GitHub Actions CI** (Run `#52297846695`, commit `ba3adf9`) lengkap dengan arsip *Corresponding Source* FFmpeg minimal (`d2ab7d1a...`), *Source Archive* yt-dlp minimal (`5b0a48f1...`), CycloneDX SBOM, dan `SHA256SUMS.txt`. Lihat juga [Public Testing Guide](PUBLIC_TESTING_GUIDE.md).

> [!WARNING]
> Jangan jalankan installer jika checksum tidak cocok.

---

## 3. Instalasi Interaktif (GUI)

1. Klik ganda `JettKit-Setup-1.0.0-rc.4-x64.exe`.
2. Karena ini adalah build **Pre-release (unsigned)**, Windows SmartScreen mungkin menampilkan peringatan *"Windows protected your PC"*. Setelah memastikan SHA-256 valid, klik **More info** → **Run anyway**.
3. Pada layar **Welcome**, klik **Next**.
4. Pilih direktori instalasi (mendukung drive lain seperti `D:\Apps\JettKit`, spasi, maupun karakter Unicode) dan opsi shortcut Desktop/Start Menu.
5. Konfirmasi UAC jika memasang ke `C:\Program Files\JettKit`.
6. Tunggu ekstraksi dan verifikasi selesai, lalu klik **Finish** (opsional centang *Launch JettKit*).

---

## 4. Instalasi Silent (CLI / Otomasi)

Installer mendukung argumen silent NSIS standar (pastikan `/D=` selalu diletakkan paling akhir tanpa tanda kutip):

```powershell
.\JettKit-Setup-1.0.0-rc.4-x64.exe /S /D=D:\Apps\JettKit
```

---

## 5. Upgrade & Uninstall

- **In-Place Upgrade:** Jalankan installer versi baru ke direktori instalasi yang sama. Pengaturan dan riwayat di `%APPDATA%\com.jettt.jettkit\jettkit.db` akan tetap utuh.
- **Uninstall:** Buka *Windows Settings → Apps → Installed apps → JettKit → Uninstall*, atau jalankan `<install_dir>\Uninstall.exe` (mendukung `/S` untuk silent uninstall).
- **Data Pengguna:** Uninstall menghapus binary aplikasi & sidecar (`bin\`) secara bersih tanpa menghapus `%APPDATA%\com.jettt.jettkit\`. Hapus folder tersebut secara manual jika ingin menghapus seluruh riwayat & pengaturan.
