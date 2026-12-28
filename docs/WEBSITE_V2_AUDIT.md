# JettKit Website V2 — Stage 2 Verification & Performance Audit

- **Branch:** `jettt017/website-v2-interactive`
- **Baseline Stage 1 Commit:** `769cf26` (dibandingkan terhadap baseline V1 `0450237` di `origin/main`)
- **Tanggal Audit:** 28 Desember 2026 (WIB)
- **Lingkup:** Hanya `website/` dan `docs/` (0 perubahan pada Rust/Tauri, desktop app, sidecar, `version.json`, `website/src/data/release.ts`, maupun compliance gate Phase 7.7.3).

---

## 1. Ringkasan Arsitektur Hybrid 3D / GSAP

JettKit Website V2 menggunakan pendekatan **progressive enhancement hybrid**:

1. **Instant WebP Fallback + Lazy-Loaded Three.js (`GlassObject3D.tsx` & `sceneEngine.ts`):**
   - Setiap objek kaca utama (**Hero Folder**, **Privacy Padlock**, **Security Shield**) merender gambar WebP ringan terlebih dahulu.
   - `GlassObject3D` memantau viewport via `IntersectionObserver` (`rootMargin: '220px 0px'`) lalu mengimpor `sceneEngine.ts` + `vendor-three` secara dinamis.
   - Model `.glb` di-cache per sesi (`modelCache`), memakai `MeshPhysicalMaterial` ringan (`transmission: 0`, `iridescence: 0.68`, `clearcoat: 1`) + `RoomEnvironment` PMREM, dan otomatis menghentikan loop `requestAnimationFrame` saat keluar viewport atau tab tidak aktif (`visibilitychange`).
   - Mode **flat WebP fallback** aktif otomatis tanpa error saat `prefers-reduced-motion: reduce`, `navigator.connection.saveData`, query `?flat=1`, atau WebGL tidak tersedia / `webglcontextlost`.
2. **GSAP + ScrollTrigger Motion (`src/motion/`):**
   - Reveal tipografi editorial (`TitleInk`, `.reveal-mask`), tombol magnetik halus pada pointer presisi (`(hover: hover) and (pointer: fine)`), dan sinkronisasi rotasi 3D dengan native scroll tanpa scroll hijacking.
3. **Interactive Studio Stage (`StudioInteractiveStage.tsx`):**
   - 5 studio interaktif browser-only yang dilabeli jelas sebagai simulasi: **Image** (canvas WebP encoder + slider before/after), **Video** (klip sampel `prism.mp4` 6 detik on-demand, `autoplay=false`), **Audio** (waveform canvas + `surf.mp3` user-triggered tanpa autoplay), **PDF** (reorder halaman via drag/click), dan **Downloader** (simulasi progres lokal tanpa jaringan).
4. **Security & Trust Utuh (`SecuritySection.tsx` & `VerifyDownloadDialog.tsx`):**
   - Mempertahankan penuh metadata RC.2 (`v1.0.0-rc.2`, `JettKit-Setup-1.0.0-rc.2-x64.exe`, `82.98 MiB`, SHA-256 `4f6142f9d0e6b6e1a18244eec670e9b6aa479249b744effb57f39ea820a5afb4`, status `Unsigned pre-release`) dan verifikasi SHA-256 lokal via Web Worker (`sha256.worker.ts`).

---

## 2. Perbandingan Ukuran Aset & Bundle (Before vs After)

Sumber baseline BEFORE: `D:\temp\website-v2-before\baseline.json` (commit `0450237`).  
Sumber AFTER: production build `npm --prefix website run build` pada `jettt017/website-v2-interactive`.

| Kategori | Before (`0450237`) | After (Website V2) | Delta | Catatan |
| --- | ---: | ---: | ---: | --- |
| **Total `dist/` (uncompressed)** | `1.041.388 B` (`1,02 MiB`) | `4.139.626 B` (`3,95 MiB`) | `+3.098.238 B` (`+297,5%`) | Termasuk 8 model `.glb`, 9 fallback `.webp`, 2 media sampel, chunk lazy Three.js & GSAP |
| **Total JS (`dist/assets/*.js`)** | `263.610 B` (`257,4 KiB`) | `1.065.810 B` (`1.040,8 KiB`) | `+802.200 B` | Terpecah: `index.js` `275,41 kB` (gzip `84,75 kB`), `vendor-gsap` `115,42 kB` (gzip `45,63 kB`), **lazy** `vendor-three` `667,55 kB` (gzip `169,20 kB`), **lazy** `sceneEngine` `6,56 kB` (gzip `3,22 kB`), `sha256.worker` `0,88 kB` |
| **Total CSS (`dist/assets/*.css`)** | `30.072 B` (`29,4 KiB`) | `37.982 B` (`37,1 KiB`) | `+7.910 B` | `37,98 kB` (gzip `9,52 kB`) |
| **Total `public/assets/`** | `747.210 B` (`729,7 KiB`) | `3.035.255 B` (`2,89 MiB`) | `+2.288.045 B` | Rincian di bawah |
| — `public/assets/models/*.glb` (8 file) | `0 B` | `1.520.632 B` (`1,45 MiB`) | `+1,45 MiB` | Lazy-loaded hanya saat WebGL aktif & mendekati viewport |
| — `public/assets/webp/*.webp` (9 file) | `0 B` | `747.912 B` (`730,4 KiB`) | `+730,4 KiB` | Fallback instan & visual studio |
| — `public/assets/media/` (`prism.mp4`, `surf.mp3`) | `0 B` | `512.773 B` (`500,8 KiB`) | `+500,8 KiB` | `preload="metadata"` / `preload="none"`, hanya dimuat saat interaksi |
| — `public/assets/illustrations/` | `733.006 B` (`715,8 KiB`) | `239.734 B` (`234,1 KiB`) | `-493.272 B` | 4 ilustrasi lama diganti aset V2; `shield.webp` dipertahankan |

---

## 3. Baseline Checks Wajib

| Pemeriksaan | Perintah | Hasil | Status |
| --- | --- | --- | --- |
| Clean Install | `npm --prefix website ci` | `157` packages, `0 vulnerabilities` | **PASSED** |
| Production Build + Typecheck | `npm --prefix website run build` | `tsc --noEmit` + Vite build `2.17s` | **PASSED** |
| Unit & Component Tests | `npm --prefix website run test` | `3` test files, **`17/17` passed** | **PASSED** |
| Version Consistency | `npm run check:version` | `1.0.0-rc.2` / `1.0.0.2` konsisten | **PASSED** |
| Release Metadata Consistency | `npm run check:release-metadata` | 100% konsisten dengan `v1.0.0-rc.2` (`82,98 MiB`, `4f6142f9...`) | **PASSED** |

---

## 4. Hasil Pengujian Playwright 7 Viewport

Diuji menggunakan `playwright-core` + Google Chrome headless terhadap production build `vite preview` (`http://127.0.0.1:4185/`).

| Viewport | Overflow-X (`scrollWidth/innerWidth`) | Clipping | Overlap Teks/Objek | Heading Terlihat | 3D Canvas Aktif | Console / Page / Network 4xx-5xx | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `1920×1080` | `0` (`1920/1920`) | `0` | `0` | 100% | `3/3` | `0 / 0 / 0` | **PASSED** |
| `1440×900` | `0` (`1440/1440`) | `0` | `0` | 100% | `3/3` | `0 / 0 / 0` | **PASSED** |
| `1366×768` | `0` (`1366/1366`) | `0` | `0` | 100% | `3/3` | `0 / 0 / 0` | **PASSED** |
| `1024×768` | `0` (`1024/1024`) | `0` | `0` | 100% | `3/3` | `0 / 0 / 0` | **PASSED** |
| `768×1024` | `0` (`768/768`) | `0` | `0` | 100% | `3/3` | `0 / 0 / 0` | **PASSED** |
| `390×844` (mobile) | `0` (`390/390`) | `0` | `0` | 100% | `3/3` | `0 / 0 / 0` | **PASSED** |
| `375×812` (mobile) | `0` (`375/375`) | `0` | `0` | 100% | `3/3` | `0 / 0 / 0` | **PASSED** |

---

## 5. Hasil Uji Alur Interaktif, Resilience & Aksesibilitas

| Skenario Uji | Bukti Aktual | Status |
| --- | --- | --- |
| **Hero 3D Folder (hover, mouse & keyboard)** | Pointer hover halus; klik toggle `aria-expanded` `true → false → true`; keyboard `Enter` & `Space` toggle `true → false → true` | **PASSED** |
| **Stabilitas Hover Heading (10 segmen)** | Seluruh 10 target (`h1 .jk-wave`, `h1 .jk-ink`, `#tools`, `#privacy`, `#security`, `#faq`): `dw = 0px`, `dh = 0px`, `fontSize` tetap, `opacity = 1` | **PASSED** |
| **Native Scrolling (tanpa scroll hijacking)** | `mouse.wheel(0, 400)` → `window.scrollY = 400`, `overflowY = visible` | **PASSED** |
| **Inside JettKit — Image Studio** | Slider compare ubah `clipPath` → `inset(0px 0px 0px 30%)`; lokal WebP encoder menghasilkan `WebP 82% · 46.0 KB` | **PASSED** |
| **Inside JettKit — Video Studio** | `<video>` `autoplay=false`, `paused=true`, `src` & `poster` valid | **PASSED** |
| **Inside JettKit — Audio Studio** | `<audio>` `autoplay=false`, `paused=true`, `preload="none"`, waveform `<canvas>` aktif; klik tombol memicu playback user-triggered (`Pause sample`) | **PASSED** |
| **Inside JettKit — PDF Studio** | Klik halaman pertama mengubah urutan `P1 → P2 → P3` menjadi `P2 → P1 → P3` | **PASSED** |
| **Inside JettKit — Downloader Studio** | Klik `Simulate 720p MP4` → `Downloading 720p · 28%` → `Replay 720p demo` dengan `0` request jaringan eksternal | **PASSED** |
| **Privacy Tab Switching + 3D Lock** | Tab `Local files` ↔ `Downloads` (`aria-pressed` valid), catatan berubah ke `Internet required · Public links only`, `glass-3d-lock` `is-3d-ready` | **PASSED** |
| **Security Verify Modal + Real Web Worker SHA-256** | Modal terbuka, metadata RC.2 utuh (`v1.0.0-rc.2 · Unsigned pre-release`); upload file uji `.exe` menghasilkan SHA-256 `51bc512e198aafa1bbc71465e474bbd629b134424f79583a2ae70da77ac49178` (100% cocok dengan Node `crypto`); referensi RC.2 `4f6142f9...` utuh; accordion `Manual verification` terbuka (`Get-FileHash`), `Copy SHA-256` & `Copy command` berfungsi; `Escape` menutup modal & mengembalikan fokus ke `Verify download` | **PASSED** |
| **FAQ Accordion & Back-to-top + Keyboard** | FAQ toggle via mouse & `Enter` (`false → true → false`); `Back to top` menggulir kembali ke atas (`scrollY = 15px`) | **PASSED** |
| **Resilience: `prefers-reduced-motion: reduce`** | `3/3` host masuk `is-flat-mode`, `0` WebGL canvas, `5/5` gambar WebP fallback ter-load (`naturalWidth > 0`), `0` errors | **PASSED** |
| **Resilience: WebGL Disabled (`--disable-webgl --disable-webgl2 --disable-gpu`)** | `3/3` host masuk `is-flat-mode`, `0` WebGL canvas, `5/5` gambar WebP fallback ter-load, `0` uncaught errors | **PASSED** |
| **WebGL Context Lifecycle & Heap** | Lazy init: `1` canvas di Hero → maks `3` setelah full scroll & 5 siklus scroll penuh (`noLeak: true`); JS Heap `12,37 MB → 12,21 MB` (delta `-0,16 MB`) | **PASSED** |

---

## 6. Metrik Performa & Audit Lighthouse Aktual

Pengukuran dilakukan terhadap production build `vite preview` lokal dengan preset resmi **Lighthouse Desktop (`desktop-config.js`)** dan **Playwright `PerformanceObserver`**.

| Metrik | Lighthouse Desktop (3D Penuh, Headless Chrome) | Lighthouse Desktop (`?flat=1` / Fallback Mode) | Playwright `PerformanceObserver` (SwiftShader WebGL) |
| --- | --- | --- | --- |
| **Performance Score** | **62 / 100** | **93 / 100** | — |
| **Accessibility Score** | **100 / 100** (`0` failures) | **100 / 100** (`0` failures) | — |
| **Best Practices Score** | **100 / 100** | **100 / 100** | — |
| **SEO Score** | **83 / 100** | **83 / 100** | — |
| **FCP** | `224 ms` | `217 ms` | `DOMContentLoaded: 83 ms` |
| **LCP** | `1.755 ms` | `731 ms` | `4.048 ms` (SwiftShader CPU) |
| **CLS** | **`0.0000`** | **`0.0000`** | **`0.0008`** |
| **TBT** | `1.285 ms` | `201 ms` | — |
| **Speed Index** | `1.353 ms` | `733 ms` | — |
| **Total Byte Weight / Transfer** | `2,28 MB` (`2.276.769 B`) | `816 KB` (`816.457 B`) | `2,70 MB` (`35` resources setelah full scroll) |
| **Scroll FPS (Software SwiftShader)** | — | — | `7 FPS` *(CPU software WebGL rasterizer di headless Chrome, bukan GPU hardware pengguna)* |

> **Catatan Jujur Performa:**  
> - **Accessibility 100/100**, **Best Practices 100/100**, dan **CLS 0.0000** tercapai pada kedua mode.  
> - **LCP Desktop 1.755 ms** (mode 3D) dan **731 ms** (mode flat) berada jauh di bawah ambang batas Good `< 2.500 ms`.  
> - Skor **Performance 62/100** & **TBT 1.285 ms** pada mode 3D headless disebabkan oleh kompilasi shader WebGL + `PMREMGenerator(RoomEnvironment)` + parsing 6 file `.glb` Hero pada CPU software rasterizer di lingkungan headless. Pada perangkat dengan `prefers-reduced-motion` / `Save-Data` / tanpa WebGL, mode flat otomatis mencapai **Performance 93/100** (`TBT 201 ms`). Pengukuran FPS GPU hardware nyata pada laptop pengguna tetap disarankan saat visual review pemilik.

---

## 7. Perbandingan Screenshot Before vs After

Seluruh screenshot tersimpan di `docs/website-v2-screenshots/`:

### 7.1 Hero (`1440×900`)
| Before (`0450237`) | After (Website V2) |
| --- | --- |
| ![Hero Before](website-v2-screenshots/01-hero-before.png) | ![Hero After](website-v2-screenshots/01-hero-after.png) |

### 7.2 Inside JettKit (`1440×900`)
| Before (`0450237`) | After (Website V2) |
| --- | --- |
| ![Tools Before](website-v2-screenshots/02-tools-before.png) | ![Tools After](website-v2-screenshots/02-tools-after.png) |

### 7.3 Privacy (`1440×900`)
| Before (`0450237`) | After (Website V2) |
| --- | --- |
| ![Privacy Before](website-v2-screenshots/03-privacy-before.png) | ![Privacy After](website-v2-screenshots/03-privacy-after.png) |

### 7.4 Security (`1440×900`)
| Before (`0450237`) | After (Website V2) |
| --- | --- |
| ![Security Before](website-v2-screenshots/04-security-before.png) | ![Security After](website-v2-screenshots/04-security-after.png) |

### 7.5 FAQ & Footer (`1440×900`)
| Before (`0450237`) | After (Website V2) |
| --- | --- |
| ![FAQ Before](website-v2-screenshots/05-faq-footer-before.png) | ![FAQ After](website-v2-screenshots/05-faq-footer-after.png) |

### 7.6 Sampel Mobile (`390×844`)
| Mobile Hero (After) | Mobile Inside JettKit (After) |
| --- | --- |
| ![Mobile Hero After](website-v2-screenshots/06-mobile-hero-after.png) | ![Mobile Tools After](website-v2-screenshots/07-mobile-tools-after.png) |

---

## 8. Ringkasan Status Jujur

- **PASSED:**
  - `npm --prefix website ci` (`0` vuln), `npm --prefix website run build`, `npm --prefix website run test` (`17/17`), `npm run check:version`, `npm run check:release-metadata` (`100%` konsisten RC.2).
  - Playwright 7-viewport (`1920×1080` s.d. `375×812`): `0` horizontal overflow, `0` clipping, `0` overlap teks/objek, `0` console/page/network errors.
  - Seluruh alur interaktif (Hero 3D folder mouse & keyboard, 10/10 heading hover stability `0px` delta, native scroll, 5 studio interaktif tanpa autoplay, Privacy tabs, Security Verify modal + Web Worker SHA-256 nyata + Copy + Escape, FAQ & Back-to-top).
  - Resilience penuh: `prefers-reduced-motion: reduce`, WebGL disabled fallback (`0` uncaught errors, `5/5` WebP fallback tampil), dan WebGL context lifecycle tanpa leak (`max 3` konteks, heap delta `-0,16 MB`).
  - Lighthouse Desktop: **Accessibility 100/100**, **Best Practices 100/100**, **CLS 0.0000**, **LCP 1.755 ms** (3D) / **731 ms** (flat, Performance **93/100**).
- **FAILED:**
  - *Tidak ada kegagalan fungsional, layout, aksesibilitas, maupun regresi metadata.* (Catatan: Lighthouse Performance Desktop mode 3D headless `62/100` dengan `TBT 1.285 ms` dicatat transparan sebagai beban inisialisasi software WebGL di lingkungan headless).
- **BLOCKED / PENDING:**
  - **Visual Review & Hardware GPU FPS Check oleh Pemilik:** PR `jettt017/website-v2-interactive → main` sengaja **belum di-merge dan belum di-deploy ke produksi** sampai pemilik meninjau langsung tampilan visual, animasi 3D pada GPU hardware asli, dan screenshot before/after.
