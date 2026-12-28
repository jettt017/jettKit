# Prosedur Rollback & Pemulihan (JettKit v1.0.0-rc.4)

Dokumen ini menjelaskan langkah aman untuk melakukan **rollback** instalasi aplikasi, pemulihan database SQLite lokal, maupun pembatalan rilis internal jika ditemukan regresi kritis.

---

## 1. Rollback untuk Pengguna / Penguji Internal

### A. Kembali ke Versi Sebelumnya (Tanpa Kehilangan Pengaturan & Riwayat)
1. Tutup aplikasi **JettKit** sepenuhnya (pastikan tidak ada tugas aktif di Queue).
2. **Cadangkan database lokal** terlebih dahulu:
   ```powershell
   Copy-Item "$env:APPDATA\com.jettt.jettkit\jettkit.db" "$env:APPDATA\com.jettt.jettkit\jettkit.db.bak" -Force
   ```
3. Jalankan uninstaller versi bermasalah:
   - Melalui *Windows Settings → Apps → JettKit → Uninstall*, **atau**
   - Jalankan `<install_dir>\Uninstall.exe /S`.
   - *(Uninstall tidak menghapus `%APPDATA%\com.jettt.jettkit\`.)*
4. Verifikasi tidak ada proses tersisa (`jettkit.exe`, `ffmpeg.exe`, `ffprobe.exe`, `yt-dlp.exe`) dan tidak ada file sementara `.jettkit-*` di `%TEMP%`.
5. Pasang kembali installer versi sebelumnya yang telah terverifikasi SHA-256-nya.

### B. Pemulihan Database Jika Terjadi Kerusakan Skema
Jika versi baru mengubah skema SQLite dan Anda ingin kembali ke cadangan sebelumnya:
1. Tutup JettKit.
2. Ganti `%APPDATA%\com.jettt.jettkit\jettkit.db` dengan file cadangan `jettkit.db.bak`.
3. Jalankan kembali JettKit.

---

## 2. Rollback untuk Tim Pengembang / Release Manager

1. **Hentikan Distribusi Artefak RC:** Tarik tautan distribusi `JettKit-Setup-1.0.0-rc.4-x64.exe` dan beri status *Superseded / Withdrawn*. Rilis sebelumnya [`v1.0.0-rc.3`](https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.3) dipertahankan utuh sebagai rollback release.
2. **Jangan Hapus Riwayat Git (`force push` dilarang):** Gunakan `git revert <commit-hash>` pada branch `main` untuk membatalkan commit yang menyebabkan regresi.
3. **Audit & Verifikasi Ulang:**
   ```powershell
   cargo test --manifest-path src-tauri/Cargo.toml
   cargo test --manifest-path installer/hybrid/launcher/Cargo.toml
   cargo clippy --all-targets --manifest-path src-tauri/Cargo.toml
   npm run build
   ```
4. **Terbitkan RC Berikutnya (`v1.0.0-rc.2`):** Bangun ulang installer menggunakan `scripts/build-hybrid-installer.ps1`, catat SHA-256 baru, dan perbarui `CHANGELOG.md` serta `docs/RELEASE_CHECKLIST.md`.
