# JettKit Custom Minimal FFmpeg — Benchmark Before vs After (`Phase 7.7.3`)

**Tanggal Pengukuran:** 28 Desember 2026 (WIB)  
**Baseline Perbandingan (Before):** `v1.0.0-rc.2` Published (`BtbN/FFmpeg-Builds` `win64-gpl-shared` `N-130772-g8f210b5753-20261225`, 9 file)  
**Target Pengukuran (After):** JettKit Custom Minimal FFmpeg `7.1.3` (`win64-gpl-shared`, GitHub Actions Run [`52218307406`](https://github.com/jettt017/jettKit/actions/runs/52218307406), commit `0997a3d`, 13 file termasuk 3 MinGW runtime DLL)  
**Lingkungan Uji Lokal:** Windows x64, Drive D (`$env:TEMP = D:\temp`), isolasi `PATH = C:\Windows\System32;C:\Windows` (stripped-PATH tanpa FFmpeg/yt-dlp/PDFium global).

---

## 1. Identitas & Provenance Artefak FFmpeg Minimal

| Artefak | Run ID / Artifact ID | Ukuran | SHA-256 Terverifikasi |
| --- | --- | ---: | --- |
| `JettKit-FFmpeg-Minimal-win64-gpl.zip` | Run `52218307406` / Artifact `18019157957` | `17.712.674` B (`16,89 MiB`) | `501dc49ca2b0d485e7ecdc777885b34b8c4ca1f3f856c6061d0e0652756cb9ac` |
| `JettKit-FFmpeg-Corresponding-Source-minimal.tar.gz` | Run `52218307406` / Artifact `18018364514` | `50.298.994` B (`47,97 MiB`) | `d2ab7d1a03807a21700f479e9db8b14efbc8992a7280bd83c12627c6b34afe92` |
| Corresponding Source Gate (`verify-corresponding-source.ps1 -Mode minimal`) | Run `52218307406` | `13/13` sumber | **`COMPLIANT_COMPLETE`** (`0` failures, `0` nonfree) |

---

## 2. Tabel Benchmark Utama — Before vs After

| Metrik | Before (BtbN `win64-gpl-shared`, RC.2) | After (Custom Minimal `7.1.3`) | Perubahan (Delta) | Target | Status |
| --- | ---: | ---: | ---: | --- | --- |
| **FFmpeg Uncompressed (`bin/`)** | `193,35 MiB` (`202.741.248` B, 9 file) | **`43,04 MiB`** (`45.133.794` B, 13 file) | **`-150,31 MiB` (`-77,74%`)** | `< 60 MiB` | **PASSED** |
| **FFmpeg Archive (`.zip`)** | `90,61 MiB` (`95.013.705` B) | **`16,89 MiB`** (`17.712.674` B) | **`-73,72 MiB` (`-81,36%`)** | `< 25 MiB` | **PASSED** |
| **Hybrid Installer (`.exe`, lokal)** | `82,98 MiB` (`87.015.031` B) | **`38,78 MiB`** (`40.667.223` B) | **`-44,20 MiB` (`-53,27%`)** | **`< 70 MiB`** | **PASSED (jauh di bawah target)** |
| **Installed Footprint di Disk** | `234,07 MiB` | **`84,77 MiB`** (`88.888.311` B, 20 file) | **`-149,30 MiB` (`-63,78%`)** | `< 150 MiB` | **PASSED** |
| **Installed `bin/` Sidecars Total** | `~217,87 MiB` (11 file + `SHA256SUMS.txt`) | **`67,57 MiB`** (`70.852.030` B, 15 file + `SHA256SUMS.txt`) | **`-150,30 MiB` (`-68,99%`)** | `< 100 MiB` | **PASSED** |
| **Silent Install Time (Unicode+spasi Drive D)** | `~10–15 s` | **`7,53 s`** (exit `0`, uninstall bersih `leftover=False`) | Lebih cepat | `< 30 s` | **PASSED** |
| **Full Local Build Time (`build-hybrid-installer.ps1`)** | — | **`431,42 s`** (`7m 11s`, full Vite + Rust release + Launcher + NSIS LZMA) | — | — | **OBSERVED** |
| **FFmpeg Cold Startup (`-version`, stripped PATH)** | — | **`235,2 ms`** | — | `< 500 ms` | **PASSED** |
| **FFmpeg Warm Startup (`-version`, 5× median)** | — | **`101,4 ms`** (`[100.3, 101.4, 100.7, 105.1, 111.3] ms`) | — | `< 200 ms` | **PASSED** |

> [!NOTE]
> Installer benchmark lokal (`JettKit-Setup-1.0.0-rc.2-x64.exe`, `38,78 MiB`, SHA-256 `93fd74898a0383765c5b05379b3f1d633713df5684c51a037e0e4ac08b0b2623`, Engine SHA-256 `0e12b590fbd633edccc6a64bb5164798f1171b2b441ad174446bb803d9429a15`) dibangun semata untuk verifikasi & benchmark Stage 3 tanpa mengubah metadata publik RC.2 (`82,98 MiB`, `4f6142f9...`).

---

## 3. Rincian Ukuran 13 File Custom Minimal FFmpeg (`43,04 MiB`)

| File (`<install_dir>\bin\`) | Ukuran (Bytes) | Ukuran (MiB) | SHA-256 |
| --- | ---: | ---: | --- |
| `avcodec-61.dll` | `32.031.232` | `30,55` | `e5257ad3a2b5519f658e22f441edbb9d368bfd050c6d86ccc0ad3290817d7a4f` |
| `avfilter-10.dll` | `4.915.200` | `4,69` | `d0e08b8a6c2db6d21e6019e2d2a0e096914041feceec99124771a6ba12a4c225` |
| `libstdc++-6.dll` | `2.659.194` | `2,54` | `5dddfa2e7086725b427e9953e1462fc28bde40caff50882a6db583e5c4509708` |
| `avformat-61.dll` | `2.353.152` | `2,24` | `6c0af664aa88df74e0fba9172dcd4055f7c9206e121406fc2a4a8c3834e05781` |
| `avutil-59.dll` | `1.444.352` | `1,38` | `b6c1b13c8547c9cc7203973c36afd2ea763c8d9a7562a5e538a95dadee2df42c` |
| `swscale-8.dll` | `658.432` | `0,63` | `3d182d6628262596ef13c14ef846c9bc2a294058daa09513180002cd0d1c34e3` |
| `ffmpeg.exe` | `386.560` | `0,37` | `573d6c690adec50b0ca3d5bd8f6d413314a173d83aed8683ad3d5d515052a442` |
| `ffprobe.exe` | `203.776` | `0,19` | `6333052479205ccebf4621e912b4076075b604c21773aaff6d1297b849c561e8` |
| `libgcc_s_seh-1.dll` | `142.827` | `0,14` | `be9b0aba1ac0da55fd899a0467281e0617091d0e6800f669a62bea75e02b07d7` |
| `swresample-5.dll` | `119.808` | `0,11` | `f87c500a998e7c2b1348ef771320dd10d8b9c32d0a602bdb4e87d8d9ef5be980` |
| `postproc-58.dll` | `80.384` | `0,08` | `ef612382398952fa4551d928fd8a8ca80d3b547af87e3a9050dde9ede6324f79` |
| `libwinpthread-1.dll` | `73.341` | `0,07` | `1070b545a15ba4a15b03b5dd2a20052a2536099a9c6e1aa189db38726231e060` |
| `avdevice-61.dll` | `65.536` | `0,06` | `47cc1348aa5c8d1c83a71107b300d5582cec9c701d594b2bef66d0f53602501c` |
| **Total FFmpeg Minimal (13 file)** | **`45.133.794`** | **`43,04`** | **13/13 SHA-256 Verified** |

Sidecar non-FFmpeg tetap tidak berubah: `pdfium.dll` (`7,51 MiB`) + `yt-dlp.exe` (`17,01 MiB`) + `jettkit.exe` (`16,92 MiB`).

---

## 4. Benchmark Encode / Decode Sampel Nyata (Stripped-PATH Isolation)

Sumber uji: `src_720p.mp4` (`1280x720` @ 30 fps, 5 detik, `libx264` + `aac` 48 kHz, `1.987,18 KiB`) dan `src_480p_silent.mp4` (`854x480` @ 24 fps, 3 detik, tanpa audio, `32,00 KiB`), dieksekusi langsung dari `<install_dir>\bin\ffmpeg.exe` & `ffprobe.exe` dengan `PATH = C:\Windows\System32;C:\Windows`.

| Skenario Encode / Decode | Waktu (ms) | Ukuran Output | Validasi `ffprobe` |
| --- | ---: | ---: | --- |
| Video H.264 MP4 (`libx264 -preset medium -crf 24` + `aac`) | `1.106,3 ms` | `1.716,7 KiB` | **PASS** |
| Video H.265 MKV (`libx265 -preset fast -crf 28` + `aac`) | `2.520,5 ms` | `1.263,1 KiB` | **PASS** |
| Video WebM VP9+Opus (`libvpx-vp9 -cpu-used 4`, 2s) | `1.785,3 ms` | `843,7 KiB` | **PASS** |
| Video MOV Container (`libx264` + `aac`, 2s) | `638,2 ms` | `732,9 KiB` | **PASS** |
| Video Target MB (`~0,4 MiB` constrained bitrate) | `938,0 ms` | `392,1 KiB` | **PASS** |
| Video Trim (`1.0s` – `3.5s`) | `651,2 ms` | `957,0 KiB` | **PASS** |
| Video Merge Resolusi Campuran (`720p+audio` + `480p silent`, `setsar=1` + `anullsrc`) | `1.701,6 ms` | `1.981,2 KiB` | **PASS** |
| Audio MP3 (`libmp3lame 192k`) | `266,5 ms` | `118,8 KiB` | **PASS** |
| Audio WAV (`pcm_s16le`) | `227,6 ms` | `470,1 KiB` | **PASS** |
| Audio AAC (`.aac` 160k) | `415,8 ms` | `79,9 KiB` | **PASS** |
| Audio M4A (`aac 160k`) | `346,8 ms` | `79,9 KiB` | **PASS** |
| Audio FLAC (`flac`) | `127,7 ms` | `280,2 KiB` | **PASS** |
| Audio OGG Vorbis (`libvorbis -q:a 4`) | `221,2 ms` | `12,8 KiB` | **PASS** |
| Audio OGG Opus (`libopus 128k`) | `164,4 ms` | `90,8 KiB` | **PASS** |
| Audio Loudnorm (`loudnorm=I=-16:TP=-1.5:LRA=11`) | `251,8 ms` | `100,7 KiB` | **PASS** |
| Downloader V+A Mux (`-c copy -movflags +faststart`) | `131,2 ms` | `1.987,2 KiB` | **PASS** |
| Path Unicode + Spasi (`uji spasi Café 日本語.mp4`) | `556,4 ms` | `732,8 KiB` | **PASS** |

---

## 5. Kesimpulan Benchmark

1. **Pengurangan ukuran jauh melampaui target:** Installer turun dari **`82,98 MiB` → `38,78 MiB` (`-53,27%`)**, menembus target `< 70 MiB` dengan margin `31,22 MiB`. Installed footprint turun **`-63,78%`** (`234,07 MiB` → `84,77 MiB`).
2. **Nol kehilangan fitur v1.0:** Seluruh 9 encoder wajib (`libx264`, `libx265`, `libvpx-vp9`, `aac`, `libmp3lame`, `libopus`, `libvorbis`, `flac`, `pcm_s16le`), 6/6 HW accel headers (`NVENC`/`QSV`/`AMF`), serta seluruh 96 test regresi Rust dan 20 skenario fungsional stripped-PATH lulus 100%.
3. **Rollback eksplisit tetap terjaga:** Profil `btbn` tetap tersedia melalui parameter `-FfmpegProfile btbn` pada `scripts/fetch-sidecars.ps1`, `scripts/prepare-sidecars.ps1`, `scripts/security-verify.ps1`, dan `scripts/build-hybrid-installer.ps1`.
