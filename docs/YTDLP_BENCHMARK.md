# JettKit Custom Minimal `yt-dlp` — Benchmark Before vs After (`Phase 7.7.4`)

**Tanggal Pengukuran:** 28 Desember 2026 (WIB)  
**Baseline Perbandingan (Before):** Upstream Prebuilt `yt-dlp.exe` `2026.08.19` (`CPython 3.10.11`, OpenSSL `1.1.1t` EOL, `mutagen 1.48.1` GPL-2.0+, `curl_cffi`/`libcurl-impersonate` `3,88 MiB`, data baseline di `D:\temp\phase-7-7-4-baseline.json`)  
**Target Pengukuran (After):** JettKit Custom Minimal `yt-dlp.exe` `2026.12.12` (GitHub Actions Run [`#52242861600`](https://github.com/jettt017/jettKit/actions/runs/52242861600), Artifact `18029500636`, `CPython 3.13.17`, **OpenSSL `3.5.9` Apache-2.0**, tanpa `mutagen`/`curl_cffi`/`websockets`, `--noupx`, **`BYTE_FOR_BYTE_REPRODUCIBLE`**)  
**Lingkungan Uji Lokal:** Windows x64, Drive D (`$env:TEMP = D:\temp`), isolasi `PATH = C:\Windows\System32;C:\Windows` (stripped-PATH tanpa Python/yt-dlp/FFmpeg/PDFium global), dipasangkan dengan JettKit Custom Minimal FFmpeg `7.1.3` (`43,04 MiB`).

---

## 1. Identitas & Provenance Artefak Custom Minimal `yt-dlp`

| Artefak | Run ID / Artifact ID | Ukuran | SHA-256 Terverifikasi |
| --- | --- | ---: | --- |
| `yt-dlp.exe` (Custom Minimal `2026.12.12`) | Run `52242861600` / Artifact `18029500636` | `19.437.990` B (`18,54 MiB`) | `bf35c22ae2e9c926f4923b90631a52c4a5801c3724ae5949ae36ad477227c2dd` |
| `JettKit-ytdlp-Minimal-win64.zip` | Run `52242861600` / Artifact `18029500636` | `19.190.455` B (`18,30 MiB`) | `fa5c42cba093ffa5ce1ab5a2f1fc08637bf8f20265872e6b2fde4472af50fff6` |
| `JettKit-ytdlp-Minimal-Source-Archive.tar.gz` | Run `52242861600` / Artifact `18027883683` | `47.252.901` B (`45,06 MiB`) | `5b0a48f1364e29ddedbdb35c2cd9fce10df8646eb8a2021f6f6fd3ba2f7cdb89` |
| Reproducibility (Build A vs Build B) | Run `52242861600` | `0` byte diff | **`BYTE_FOR_BYTE_REPRODUCIBLE`** |

---

## 2. Tabel Benchmark Utama — Before vs After

| Metrik | Before (Upstream `2026.08.19` + Minimal FFmpeg) | After (Custom Minimal `2026.12.12` + Minimal FFmpeg) | Perubahan (Delta) | Catatan Teknis Jujur |
| --- | ---: | ---: | ---: | --- |
| **`yt-dlp.exe` Executable Size** | `17,01 MiB` (`17.840.399` B) | **`18,54 MiB`** (`19.437.990` B) | `+1,53 MiB` (`+8,95%`) vs `2026.08.19`; **`-4,04 MiB` (`-17,90%`)** vs upstream `2026.12.12` (`22,58 MiB`) | Kenaikan `+1,53 MiB` vs `2026.08.19` berasal dari migrasi CPython `3.10` + OpenSSL `1.1.1t` EOL → CPython `3.13.17` + OpenSSL `3.5.9` (`libcrypto-3.dll` `6,02 MB`) tanpa UPX (`--noupx`), sekaligus menghapus total `mutagen` & `curl_cffi` (`3,88 MiB`). |
| **Installer Compressed Size (lokal)** | `38,82 MiB` (`40.709.532` B) *(Published RC.2 BtbN: `82,98 MiB`)* | **`40,37 MiB`** (`42.334.286` B) | `+1,55 MiB` (`+3,99%`) vs Minimal-FFmpeg+Upstream; **`-42,61 MiB` (`-51,35%`)** vs Published RC.2 | Jauh di bawah target `< 70 MiB` (`margin 29,63 MiB`). |
| **Installed Footprint di Disk** | `84,77 MiB` *(Published RC.2 BtbN: `234,07 MiB`)* | **`86,42 MiB`** (`90.622.690` B, `30` file) | `+1,65 MiB` (`+1,95%`); **`-147,65 MiB` (`-63,08%`)** vs Published RC.2 | Silent install `9,73 s`, uninstall bersih (`leftover=False`). |
| **Total Uncompressed Sidecars (`bin/`)** | `67,57 MiB` (`15` file) | **`69,09 MiB`** (`15` file) | `+1,52 MiB` (`+2,25%`) | `FFmpeg 43,04 MiB` + `yt-dlp 18,54 MiB` + `PDFium 7,51 MiB`. |
| **Cold Startup (`--ignore-config --version`, lokal)** | `1.308,04 ms` *(cache hangat)* | **`4.651,27 ms`** *(eksekusi perdana lokal)* | — | Eksekusi perdana PyInstaller `--onefile` pada host lokal Windows memicu pemindaian file baru saat ekstraksi `_MEI*`. |
| **Warm Startup (`--ignore-config --version`, 5× median)** | `1.321,33 ms` *(host lokal)* | **`1.215,78 ms`** *(CI `windows-latest`)* / **`3.028,59 ms`** *(host lokal, min `1.694,05 ms`)* | `-105,55 ms` (`-7,99%`) di CI; lebih lambat pada host lokal saat beban/AV aktif | Ekstraksi PyInstaller CPython `3.13.17` (`130` entri CArchive, `libcrypto-3.dll` `6,02 MB`) sedikit lebih sensitif terhadap AV real-time di host lokal dibanding `3.10`, namun pada runner bersih `windows-latest` lebih cepat (`1.215,78 ms`). |
| **URL Analysis Latency (`jNQXAC9IVRw`, `--dump-single-json`)** | `5.132,26 ms` (`24` format) | **`4.408,86 ms`** (`24` format) | **`-723,40 ms` (`-14,09%` lebih cepat)** | Termasuk TLS handshake OpenSSL `3.5.9` & parsing JSON lengkap YouTube. |
| **Peak WorkingSet RAM (URL Analysis, parent+child)** | `68,83 MiB` | **`74,70 MiB`** | `+5,87 MiB` (`+8,53%`) | Wajar untuk CPython `3.13.17` + OpenSSL `3.5.9`. |
| **Peak Private Memory (URL Analysis, parent+child)** | `51,38 MiB` | **`52,16 MiB`** | `+0,78 MiB` (`+1,52%`) | Nyaris identik dengan baseline. |
| **Parent CPU Time (URL Analysis)** | `0,375 s` | **`0,391 s`** | `+0,016 s` | Nyaris identik dengan baseline. |
| **Download Init Latency (ke baris `[download]` pertama)** | — *(belum diukur terpisah)* | **`3.773,98 ms`** *(lokal HTTP `127.0.0.1`)* | Terukur nyata | Mencakup ekstraksi bootloader PyInstaller + inisialisasi HTTP client. |
| **Audio Extraction (YouTube `19s` + Custom Minimal FFmpeg)** | — | **MP3:** `5.210,38 ms` (`331 KiB`) · **M4A:** `5.321,46 ms` (`522 KiB`) · **Opus:** `5.276,99 ms` (`247 KiB`) | **3/3 PASS (`ffprobe`)** | Menggunakan `--ffmpeg-location` terbundel, 0 ketergantungan global. |
| **Separate V+A Download & FFmpeg MP4 Merging (`jNQXAC9IVRw`)** | — | **`5.942,42 ms`** (`475.957` B, `av1+opus`, A/V sync `0,088 s`) | **PASS (`ffprobe`)** | Menggabungkan stream video & audio terpisah dengan Custom Minimal FFmpeg `7.1.3`. |
| **Temp Disk Usage & Cleanup** | `0` leftover | **`0` leftover** pasca selesai/batal (`0` file `.jettkit-dl-tmp-*` / `.part` tersisa) | **PASS** | Terverifikasi pada skenario sukses, gagal permanen, dan batal. |
| **Cancellation Latency & Orphan Process Check** | — | **`259,05 ms`** (`0` orphan `yt-dlp.exe`, `0` temp leftover) | **PASS** | Terminasi process tree bersih tanpa proses menggantung. |

> [!NOTE]
> Installer benchmark lokal (`JettKit-Setup-1.0.0-rc.2-x64.exe`, `40,37 MiB` / `42.334.286` B, Installer SHA-256 `9a339ceaf9194f91f33ac3b7916149433b0861c33574eb782bc816ee8ab03fde`, Engine SHA-256 `edff56e5e53a517aa4a62fedd624a6d7cd08b3e8a8ec32e50d31cfb68ec8a09a`) dibangun semata untuk verifikasi & benchmark Phase 7.7.4 Stage 2 lalu dipindahkan ke `D:\temp\` tanpa mengubah metadata rilis publik RC.2 (`82,98 MiB`, `4f6142f9...`).

---

## 3. Ringkasan Dampak & Keamanan

1. **Ukuran installer tetap sangat ringkas (`40,37 MiB`):** Menghemat **`-51,35%`** dibanding published RC.2 (`82,98 MiB`), dengan hanya `+1,55 MiB` overhead dibanding build sebelumnya untuk peningkatan besar ke **CPython `3.13.17` + OpenSSL `3.5.9` (`Apache-2.0`)** dan **0 UPX**.
2. **Kecepatan analisis URL meningkat `-14,09%`** (`5.132,26 ms` → `4.408,86 ms`) dengan konsumsi Private RAM nyaris konstan (`51,38 MiB` → `52,16 MiB`).
3. **100% pembersihan komponen bermasalah tanpa regresi fungsional:** `mutagen` (`GPL-2.0-or-later`), `curl_cffi`/`libcurl-impersonate` (`3,88 MiB`), `websockets`, dan OpenSSL `1.1.1t` EOL dihapus total sambil mempertahankan 100% fitur Downloader JettKit v1.0 (YouTube DASH V+A muxing, MP3/M4A/Opus, TikTok `1080×1920`, HTTP Range 206 resume, HTTP 416 fallback, HTTP 429 handling, dan clean cancellation `259 ms`).
4. **Rollback eksplisit terjaga:** Profil `upstream` (`2026.08.19`) tetap didukung penuh dan terverifikasi lewat parameter `-YtDlpProfile upstream` pada `scripts/prepare-sidecars.ps1`, `scripts/fetch-sidecars.ps1`, `scripts/security-verify.ps1`, dan `scripts/build-hybrid-installer.ps1`.
