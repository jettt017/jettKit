# Panduan Instalasi JettKit (v1.0.0-rc.2 · Windows x64)

## 1. Persyaratan Sistem

- **OS:** Windows 10 (64-bit, versi 1903+) atau Windows 11 (64-bit).
- **Arsitektur:** `x64`.
- **Ruang Disk:** Minimal `320 MiB` kosong saat instalasi (`~234 MiB` ukuran terpasang + ruang sementara ekstraksi) + ruang untuk file output media/PDF.
- **Runtime:** Microsoft Edge WebView2 Runtime (bawaan Windows 11 / sebagian besar Windows 10; bila absen, installer otomatis jatuh ke mode NSIS native).

---

## 2. Verifikasi Integritas Checksum (SHA-256)

Sebelum menjalankan installer RC internal `JettKit-Setup-1.0.0-rc.2-x64.exe`, pastikan checksum SHA-256 cocok 100%:

```powershell
# PowerShell (Windows)
(Get-FileHash -Algorithm SHA256 .\JettKit-Setup-1.0.0-rc.2-x64.exe).Hash.ToLower()
```

Atau menggunakan `certutil`:

```cmd
certutil -hashfile JettKit-Setup-1.0.0-rc.2-x64.exe SHA256
```

**Checksum Resmi Published GitHub Pre-release `v1.0.0-rc.2` (Website & GitHub Releases):**

- **File:** `JettKit-Setup-1.0.0-rc.2-x64.exe`
- **Ukuran:** `87.015.031` bytes (`82,98 MiB`)
- **SHA-256:** `4f6142f9d0e6b6e1a18244eec670e9b6aa479249b744effb57f39ea820a5afb4`

> [!NOTE]
> Checksum di atas adalah milik installer **Published Pre-release `v1.0.0-rc.2`** yang diunduh dari Website dan GitHub Releases. Artefak build verifikasi GitHub Actions CI berikutnya pada `main` (mis. Run `#52123609822`, `83,25 MiB`, SHA-256 `eab19932be58e31f1099447695630072f853ea21ffd20a140dc9a03dac41fdc4`) adalah build CI internal yang berbeda dan tidak menggantikan file publik `v1.0.0-rc.2` (lihat [docs/SECURITY_AUDIT.md](SECURITY_AUDIT.md)).

> [!WARNING]
> Jangan jalankan installer jika checksum tidak cocok.

---

## 3. Instalasi Interaktif (GUI)

1. Klik ganda `JettKit-Setup-1.0.0-rc.2-x64.exe`.
2. Karena ini adalah build **Internal RC (unsigned)**, Windows SmartScreen mungkin menampilkan peringatan *"Windows protected your PC"*. Setelah memastikan SHA-256 valid, klik **More info** → **Run anyway**.
3. Pada layar **Welcome**, klik **Next**.
4. Pilih direktori instalasi (mendukung drive lain seperti `D:\Apps\JettKit`, spasi, maupun karakter Unicode) dan opsi shortcut Desktop/Start Menu.
5. Konfirmasi UAC jika memasang ke `C:\Program Files\JettKit`.
6. Tunggu ekstraksi dan verifikasi selesai, lalu klik **Finish** (opsional centang *Launch JettKit*).

---

## 4. Instalasi Silent (CLI / Otomasi)

Installer mendukung argumen silent NSIS standar (pastikan `/D=` selalu diletakkan paling akhir tanpa tanda kutip):

```powershell
.\JettKit-Setup-1.0.0-rc.2-x64.exe /S /D=D:\Apps\JettKit
```

---

## 5. Upgrade & Uninstall

- **In-Place Upgrade:** Jalankan installer versi baru ke direktori instalasi yang sama. Pengaturan dan riwayat di `%APPDATA%\com.jettt.jettkit\jettkit.db` akan tetap utuh.
- **Uninstall:** Buka *Windows Settings → Apps → Installed apps → JettKit → Uninstall*, atau jalankan `<install_dir>\Uninstall.exe` (mendukung `/S` untuk silent uninstall).
- **Data Pengguna:** Uninstall menghapus binary aplikasi & sidecar (`bin\`) secara bersih tanpa menghapus `%APPDATA%\com.jettt.jettkit\`. Hapus folder tersebut secara manual jika ingin menghapus seluruh riwayat & pengaturan.
