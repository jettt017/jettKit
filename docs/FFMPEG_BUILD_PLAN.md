# Custom Minimal Reproducible FFmpeg Build Plan (Windows x64)

**Tanggal Penyusunan:** 28 Desember 2026 (WIB · Phase 7.7.3 / Milestone 7.7.3.1)  
**Target Baseline:** Persiapan penggantian sidecar `BtbN/FFmpeg-Builds` menuju `v1.0.0-rc.3` / `v1.0.0` (tanpa mengubah metadata/artefak publik `v1.0.0-rc.2`)  
**Acuan Kebutuhan Aktual:** [`docs/FFMPEG_COMPATIBILITY_MATRIX.md`](FFMPEG_COMPATIBILITY_MATRIX.md)

---

## 1. Latar Belakang & Tujuan

Pada `v1.0.0-rc.2`, JettKit membundel binary pra-kompilasi `BtbN/FFmpeg-Builds` (`win64-gpl-shared`, `N-130772-g8f210b5753-20261225`, `193,35 MiB` uncompressed). Audit di [`docs/DEPENDENCY_LICENSE_AUDIT.md`](DEPENDENCY_LICENSE_AUDIT.md) menunjukkan bahwa build BtbN tersebut menautkan secara statis (`--pkg-config-flags=--static`) **~70 pustaka eksternal** ke dalam 7 DLL FFmpeg tanpa menerbitkan arsip *Corresponding Source* mandiri, sehingga status distribusi publik GPLv3 untuk `v1.0.0-rc.2` berstatus **`BLOCKED`**.

**Tujuan Build Plan ini:**
1. Membangun **FFmpeg & FFprobe Windows x64 minimal dan *reproducible*** langsung dari kode sumber resmi (*pinned upstream source* + *verified SHA-256*) melalui **GitHub Actions**.
2. Memenuhi **100% kewajiban GNU GPLv3 *Corresponding Source*** secara otomatis dengan menghasilkan arsip sumber lengkap (`JettKit-FFmpeg-Corresponding-Source-<tag>.tar.gz` + `.sha256` + `source-manifest.json`) dari **job build yang sama** yang mengompilasi binary.
3. **Menjaga nol kompromi non-free** (dilarang keras `--enable-nonfree`) dan **100% kompatibilitas** dengan seluruh fitur produksi & test suite JettKit.
4. Memangkas ukuran sidecar FFmpeg secara drastis (dari `193,35 MiB` uncompressed / ~70 external libs menjadi estimasi **`30–48 MiB` uncompressed** / **12 komponen eksternal**).

---

## 2. Keputusan Lisensi & Batasan Keras

| Parameter | Ketentuan | Alasan |
| --- | --- | --- |
| **Flag Lisensi FFmpeg** | `--enable-gpl --enable-version3` | Selaras dengan teks lisensi `licenses/LICENSE.GPLv3` yang sudah dibundel di installer JettKit. Seluruh komponen eksternal (GPL-2.0-or-later, LGPL-2.0-or-later, BSD-2/3-Clause, MIT, Zlib) kompatibel penuh dengan GPLv3. |
| **Non-free Guard** | **DILARANG `--enable-nonfree`** | Memastikan binary 100% bebas redistribusi FOSS. Tidak ada `libfdk-aac`, tidak ada OpenSSL/nonfree CUDA SDK. |
| **Pinning Sumber** | **100% Pinned Release Tag / Commit SHA + SHA-256** | Disimpan dalam manifest JSON (`scripts/ffmpeg-build-sources.json` pada Tahap 2). Build gagal (*fail-closed*) jika ada 1 tarball pun yang SHA-256-nya tidak cocok. |
| **Komitmen Repo Git** | **0 binary / arsip besar di Git** | Binary hasil build dan tarball *Corresponding Source* dipublikasikan sebagai GitHub Actions Artifact / GitHub Release asset, tidak pernah di-commit ke Git. |
| **Lingkup JettKit** | **MIT License tetap utuh** | JettKit tetap memanggil `ffmpeg.exe` & `ffprobe.exe` sebagai proses eksternal terpisah (*separate executable aggregate*), tidak melakukan static/dynamic linking ke `libav*`/`libsw*`. |

---

## 3. Daftar Minimal External Libraries & Headers

Berdasarkan audit kode aktual di [`docs/FFMPEG_COMPATIBILITY_MATRIX.md`](FFMPEG_COMPATIBILITY_MATRIX.md), berikut daftar minimal **12 komponen eksternal** yang diperlukan (dibandingkan ~70 pustaka pada BtbN):

| # | Komponen | Flag FFmpeg | Tipe | Lisensi Upstream | Sumber Upstream Resmi | Alasan Kebutuhan di JettKit |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | **`zlib`** | `--enable-zlib` | Static lib | `Zlib` | `https://github.com/madler/zlib` | Atom MP4/MOV terkompresi, header Matroska, dekode cover art PNG. |
| 2 | **`x264`** | `--enable-libx264` | Static lib | `GPL-2.0-or-later` | `https://code.videolan.org/videolan/x264` | Encoder CPU H.264 wajib (`video.rs` & seluruh test suite). |
| 3 | **`x265`** | `--enable-libx265` | Static lib | `GPL-2.0-or-later` | `https://bitbucket.org/multicoreware/x265_git` *(mirror GitHub resmi)* | Encoder CPU H.265/HEVC wajib (`video.rs`). |
| 4 | **`libvpx`** | `--enable-libvpx` | Static lib | `BSD-3-Clause` | `https://chromium.googlesource.com/webm/libvpx` *(mirror GitHub resmi)* | Encoder CPU VP9 (`libvpx-vp9`) wajib (`video.rs` WebM). |
| 5 | **`lame`** | `--enable-libmp3lame` | Static lib | `LGPL-2.0-or-later` | `https://sourceforge.net/projects/lame/` | Encoder MP3 wajib (`audio.rs`, `video.rs extract_audio`, `downloader.rs`). |
| 6 | **`opus`** | `--enable-libopus` | Static lib | `BSD-3-Clause` | `https://github.com/xiph/opus` | Encoder/decoder Opus wajib (`video.rs` WebM, `downloader.rs`). |
| 7 | **`libogg`** | *(dep `libvorbis`)* | Static lib | `BSD-3-Clause` | `https://github.com/xiph/ogg` | Pustaka container Ogg yang dibutuhkan `libvorbis`. |
| 8 | **`libvorbis`** | `--enable-libvorbis` | Static lib | `BSD-3-Clause` | `https://github.com/xiph/vorbis` | Encoder OGG Vorbis wajib (`audio.rs` `AudioFormat::Ogg`). |
| 9 | **`dav1d`** | `--enable-libdav1d` | Static lib | `BSD-2-Clause` | `https://code.videolan.org/videolan/dav1d` | Decoder software AV1 (`av01`) untuk video YouTube/TikTok modern. |
| 10 | **`nv-codec-headers`** | `--enable-ffnvcodec` | Header-only | `MIT` | `https://github.com/FFmpeg/nv-codec-headers` | Mengaktifkan `h264_nvenc` & `hevc_nvenc` (memuat DLL driver NVIDIA saat runtime). |
| 11 | **`AMF`** | `--enable-amf` | Header-only | `MIT` | `https://github.com/GPUOpen-LibrariesAndSDKs/AMF` | Mengaktifkan `h264_amf` & `hevc_amf` (memuat DLL driver AMD saat runtime). |
| 12 | **`libvpl`** | `--enable-libvpl` | Static lib | `MIT` | `https://github.com/intel/libvpl` | Dispatcher runtime untuk `h264_qsv`, `hevc_qsv`, `vp9_qsv` (driver Intel). |

### Catatan Khusus: `libwebp` & Built-in FFmpeg
- **Built-in FFmpeg (0 external lib tambahan):** `aac` encoder/decoder, `flac` encoder/decoder, `pcm_s16le` encoder/decoder, semua filter wajib (`scale`, `pad`, `setsar`, `fps`, `format`, `aresample`, `aformat`, `anullsrc`, `atrim`, `asetpts`, `concat`, `loudnorm`, `testsrc`, `testsrc2`, `color`, `sine`), `lavfi` indev, dan protokol `file`/`pipe`/`concat`.
- **Evaluasi `libwebp`:** Kode Rust `src-tauri/src/` **tidak** memakai FFmpeg untuk WebP (Image Studio memakai Rust `image 0.25` + `webp 0.3`). Saat ini hanya `scripts/prepare-sidecars.ps1` yang masih mengecek `\blibwebp\b`. Pada Tahap 2, kita dapat:
  - **Opsi direkomendasikan:** Menghapus pengecekan wajib `libwebp` dari `prepare-sidecars.ps1` dan menambahkan pengecekan wajib **`libvorbis`** (yang benar-benar dipakai `audio.rs`), sehingga jumlah external libs tetap 12.
  - Alternatif: Jika suatu saat `yt-dlp` memerlukan konversi thumbnail WebP via FFmpeg, `libwebp` (BSD-3-Clause) berukuran kecil dan mudah ditambahkan dengan pinning SHA-256.

---

## 4. Evaluasi Objektif: Shared-DLL vs Static Build

| Kriteria | **Shared-DLL (`--enable-shared --disable-static`)** *(Direkomendasikan)* | **Static (`--enable-static --disable-shared`)** |
| --- | --- | --- |
| **Jumlah File di `bin/`** | 9 file (`ffmpeg.exe`, `ffprobe.exe`, 7 DLL: `avcodec`, `avdevice`, `avfilter`, `avformat`, `avutil`, `swresample`, `swscale`). | 2 file (`ffmpeg.exe`, `ffprobe.exe`). |
| **Ukuran Uncompressed di Disk Pengguna** | **Lebih kecil (~30–48 MiB estimasi)** karena kode `libavcodec`/`libavformat`/`libavutil` tidak diduplikasi antara `ffmpeg.exe` dan `ffprobe.exe`. | **~1.7×–2× lebih besar (~55–85 MiB estimasi)** karena kedua `.exe` menanamkan salinan penuh `libav*`. |
| **Ukuran Installer NSIS (Solid LZMA)** | Sangat efisien (~12–20 MiB kontribusi FFmpeg). | Mendekati Shared-DLL berkat `/SOLID lzma` deduplication, tetapi ekstraksi & ruang terpasang tetap ~2× lebih besar. |
| **Kompatibilitas Kode & Skrip JettKit** | **100% kompatibel langsung** dengan `scripts/prepare-sidecars.ps1`, `scripts/security-verify.ps1`, `jettkit-installer.nsi`, dan deteksi `FfmpegProbeStatus::DllMissing` di `engines/ffmpeg.rs`. | Memerlukan penyesuaian skrip staging (`prepare-sidecars.ps1`) dan manifest sidecar. |
| **Kewajiban GPLv3 Corresponding Source** | **Identik** (kedua mode menautkan statis 12 external libs via `--pkg-config-flags=--static`, sehingga seluruh 12 sumber + FFmpeg tetap wajib diarsipkan). | **Identik**. |
| **Risiko Runtime DLL** | Rendah bila seluruh 7 DLL berada di folder `<install_dir>\bin\` yang sama dengan `ffmpeg.exe`/`ffprobe.exe` dan divalidasi dengan isolated `PATH=""` smoke test (sudah ada di `prepare-sidecars.ps1`). | Nol risiko DLL missing. |

**Keputusan Arsitektur:** Memilih **Shared-DLL (`--enable-shared --disable-static`) dengan `--pkg-config-flags=--static`** (external libs static-linked ke dalam DLL FFmpeg, tanpa ketergantungan DLL MinGW eksternal seperti `libgcc_s`/`libstdc++`/`libwinpthread` melalui `-static-libgcc -static-libstdc++ -Wl,-Bstatic -lwinpthread -Wl,-Bdynamic` atau `w32threads`).

> [!TIP]
> **Catatan Threading Windows (`w32threads` vs `pthreads`):**  
> Menggunakan `--enable-w32threads --disable-pthreads` untuk FFmpeg dan menautkan `winpthread` secara statis hanya jika dibutuhkan `x264`/`x265` (atau memakai Win32 native threads di `x264`/`x265`) mencegah munculnya dependensi runtime `libwinpthread-1.dll` yang sering menyebabkan error `0xC0000135` pada mesin Windows bersih. Verifikasi isolated `PATH=""` wajib dijalankan pada Windows runner setelah kompilasi.

---

## 5. Rancangan Pipeline Build GitHub Actions

### 5.1 Pemilihan Build Host: Cross-Compile di `ubuntu-24.04` vs Native MSYS2 di `windows-latest`
- **Pilihan Utama (Direkomendasikan): Cross-Compile `x86_64-w64-mingw32` di `ubuntu-24.04` + Verifikasi Binary di `windows-latest`.**
  - **Alasan:** Kompilasi autotools/cmake/meson di Linux `ubuntu-24.04` (`mingw-w64`) 3–5× lebih cepat daripada MSYS2 di Windows, bebas overhead fork Cygwin/MSYS, lebih deterministik, mudah mengemas tarball `.tar.gz` Corresponding Source secara bersih, lalu artefak `.zip` diuji langsung di job terpisah pada `windows-latest` dengan `PATH=""` dan `cargo test`.
- **Keamanan Workflow:**
  - `permissions: { contents: read }` (least privilege), `persist-credentials: false`.
  - Seluruh third-party GitHub Actions di-pin ke full 40-char commit SHA.
  - Trigger: `workflow_dispatch` (manual) dan/atau `push` pada perubahan `scripts/ffmpeg-build/**`.

### 5.2 Draft Flag `./configure` FFmpeg Minimal

```bash
./configure \
  --prefix=/build/prefix \
  --arch=x86_64 \
  --target-os=mingw32 \
  --cross-prefix=x86_64-w64-mingw32- \
  --pkg-config=pkg-config \
  --pkg-config-flags="--static" \
  --enable-gpl \
  --enable-version3 \
  --disable-nonfree \
  --enable-shared \
  --disable-static \
  --disable-debug \
  --disable-doc \
  --disable-ffplay \
  --disable-autodetect \
  --enable-w32threads \
  --enable-zlib \
  --enable-libx264 \
  --enable-libx265 \
  --enable-libvpx \
  --enable-libmp3lame \
  --enable-libopus \
  --enable-libvorbis \
  --enable-libdav1d \
  --enable-ffnvcodec \
  --enable-amf \
  --enable-libvpl \
  --disable-outdevs \
  --disable-indevs \
  --enable-indev=lavfi \
  --disable-network \
  --extra-ldflags="-static-libgcc -static-libstdc++"
```

> [!NOTE]
> Flag `--disable-autodetect` memastikan tidak ada pustaka sistem runner yang ikut ter-link secara tidak sengaja. `--disable-network` memastikan FFmpeg tidak menautkan stack TLS/network pihak ketiga (karena seluruh unduhan jaringan ditangani `yt-dlp`). Semua flag di atas akan diuji penuh di Tahap 2 terhadap seluruh test suite (`cargo test`) termasuk `video_studio_integration`, `video_merge_integration`, `audio`, `phase3_ffmpeg_integration`, `downloader_m52_integration`, dan `phase5_6_recovery_integration`.

### 5.3 Struktur Output Artefak Berpasangan (1 Build Run = 1 Binary Bundle + 1 Corresponding Source Bundle)

Setiap run build menghasilkan 2 arsip terverifikasi SHA-256:
1. **Binary Bundle:** `JettKit-FFmpeg-Minimal-<ffmpeg_ver>-win64-gpl-shared.zip` + `.sha256`
   - `bin/ffmpeg.exe`, `bin/ffprobe.exe`, 7 DLL FFmpeg (`avcodec-*.dll`, `avdevice-*.dll`, `avfilter-*.dll`, `avformat-*.dll`, `avutil-*.dll`, `swresample-*.dll`, `swscale-*.dll`)
   - `metadata/ffmpeg-version.txt`, `metadata/ffmpeg-buildconf.txt`, `metadata/ffprobe-version.txt`, `metadata/SHA256SUMS.txt`
   - `licenses/LICENSE.GPLv3` + teks lisensi masing-masing pustaka eksternal
2. **Corresponding Source Bundle (100% Lengkap):** `JettKit-FFmpeg-Corresponding-Source-<ffmpeg_ver>.tar.gz` + `.sha256` + `source-manifest.json`
   - `sources/`: seluruh 13 tarball upstream exact yang dipakai saat build (FFmpeg + 12 komponen eksternal), 100% cocok SHA-256 dengan `ffmpeg-build-sources.json`
   - `build-scripts/`: salinan exact skrip build & workflow yang mengompilasi binary tersebut
   - `metadata/`: `ffmpeg-version.txt`, `ffmpeg-buildconf.txt`, `ffprobe-version.txt`, `binary-sha256.txt`, `source-manifest.json`
   - `licenses/`: `LICENSE.GPLv3` + seluruh lisensi upstream terkait

### 5.4 Gate Verifikasi Otomatis di Windows Runner (Tahap 2 & 3)
1. **Strict Non-free Check:** Pastikan `ffmpeg -buildconf` **tidak** memuat `--enable-nonfree` dan **memuat** `--enable-gpl --enable-version3`.
2. **Isolated Runtime Check (`PATH=""`):** Pastikan `ffmpeg.exe -version` dan `ffprobe.exe -version` keluar `0` tanpa DLL MinGW/sistem tambahan.
3. **Compatibility Matrix Check:** Validasi seluruh 14 encoder (CPU + HW), decoder AV1 (`libdav1d`), filter (`scale`, `pad`, `setsar`, `fps`, `format`, `aresample`, `aformat`, `anullsrc`, `atrim`, `asetpts`, `concat`, `loudnorm`, `testsrc`, `testsrc2`, `color`, `sine`), demuxer `concat` & `lavfi`, serta muxer `mp4`/`webm`/`mp3`/`wav`/`flac`/`ogg`/`opus`.
4. **Full Rust Integration Test Suite:** Jalankan `cargo test --manifest-path src-tauri/Cargo.toml` menggunakan binary custom FFmpeg tersebut.
5. **Corresponding Source Gate:** Jalankan `scripts/verify-corresponding-source.ps1 -FailOnBlockedCompliance` → wajib **PASS (`exit 0`, status `COMPLIANT_COMPLETE`)**.

---

## 6. Penanganan Kewajiban Distribusi `v1.0.0-rc.2` (dan `v1.0.0-rc.1`) yang Sudah Beredar

> [!IMPORTANT]
> **Pemisahan Teknis vs Interpretasi Hukum:** Bagian ini adalah rancangan prosedur kepatuhan teknis/rilis, bukan nasihat hukum resmi (*not formal legal advice*).

Beralih ke Custom Minimal FFmpeg pada rilis mendatang (`v1.0.0-rc.3` / `v1.0.0`) **menyelesaikan kepatuhan untuk rilis baru**, tetapi **tidak secara otomatis menghapus kewajiban GPLv3 atas binary `v1.0.0-rc.1` dan `v1.0.0-rc.2` yang sudah pernah didistribusikan** (keduanya membundel `BtbN/FFmpeg-Builds` `win64-gpl-shared`).

Rencana penanganan terpisah untuk rilis pre-release yang sudah beredar (tanpa mengubah metadata installer RC.2 secara diam-diam saat ini):

1. **Selama Tahap Transisi (Saat Ini — Pre-release RC.2):**
   - Pertahankan status jujur **`BLOCKED`** untuk distribusi publik RC.2 di [`docs/DEPENDENCY_LICENSE_AUDIT.md`](DEPENDENCY_LICENSE_AUDIT.md), [`THIRD_PARTY_LICENSES.md`](../THIRD_PARTY_LICENSES.md), dan `scripts/verify-corresponding-source.ps1`.
   - Jangan menerbitkan rilis stabil `v1.0.0` maupun mempromosikan binary RC.2 sebagai rilis publik yang patuh GPLv3.
2. **Setelah `v1.0.0-rc.3` (Custom Minimal FFmpeg + 100% Corresponding Source) Lulus Verifikasi:**
   - **Opsi Remediasi A (Direkomendasikan untuk Pre-release Historis):**
     - Publikasikan `v1.0.0-rc.3` sebagai satu-satunya unduhan aktif di website & GitHub Releases beserta arsip *Corresponding Source* 100% lengkap.
     - Hentikan distribusi lanjutan binary installer `v1.0.0-rc.1` dan `v1.0.0-rc.2` (tarik aset `.exe` pre-release lama atau tandai *deprecated/superseded* sesuai prinsip perbaikan kepatuhan GPLv3 Pasal 8) agar tidak ada distribusi baru atas binary BtbN yang arsip sumbernya belum lengkap.
     - Simpan arsip parsial & manifest BtbN (`a205323295fe2ab7b3b7c459c73cd5b025fdce48`) + catatan prosedur untuk menanggapi permintaan sumber dari pengguna awal bila ada.
   - **Opsi Remediasi B (Jika Aset Binary RC.1/RC.2 Tetap Dipertahankan Publik):**
     - Jalankan job mirror penuh satu kali untuk seluruh `~70` resep `scripts.d/` pada `BtbN/FFmpeg-Builds@a205323295fe2ab7b3b7c459c73cd5b025fdce48` (termasuk `xvidcore` SVN rev `2204`, submodule, dan `cargo vendor`), lalu lampirkan tarball *Corresponding Source* lengkapnya langsung pada halaman GitHub Release `v1.0.0-rc.2` (dan `v1.0.0-rc.1`).
3. **Catatan Tambahan untuk `yt-dlp.exe`:**
   - Audit terpisah pada Milestone 7.7.3.4 juga menemukan bahwa `yt-dlp.exe` (PyInstaller standalone executable) membundel pustaka pihak ketiga termasuk `mutagen` (`GPL-2.0-or-later`) dan `OpenSSL 1.1.1t`. Oleh karena itu, rencana kepatuhan rilis publik `v1.0.0` harus mencakup baik Custom Minimal FFmpeg maupun strategi kepatuhan `yt-dlp.exe` (lihat [`docs/DEPENDENCY_LICENSE_AUDIT.md`](DEPENDENCY_LICENSE_AUDIT.md) §3.1).
