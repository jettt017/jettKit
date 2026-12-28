# Audit Visual & Teknis — JettKit Website Opal Spectrum

Branch review: `jettt017/website-opal-spectrum` (dari `origin/main` `6ff657d`)  
Cakupan perubahan: **hanya `website/` dan `docs/`** (0 perubahan pada desktop/Rust/Tauri, `release.ts`/`version.json`, CI, maupun lisensi; tanpa merge ke `main` atau deploy).

---

## 1. Ringkasan Perubahan Utama

### A. Prioritas Visual #1 — Warna Opal Penuh Sejak Frame 1 (`scrollY=0`)
- **Akar masalah sebelumnya yang diperbaiki:**
  1. `sceneEngine.ts` sebelumnya menggunakan `MeshPhysicalMaterial` + `RoomEnvironment` + `THREE.ACESFilmicToneMapping` + `SRGBColorSpace` tanpa shader Opal `material.js`, sehingga warna terlihat pudar/washed out.
  2. `.hero-art` memiliki atribut `data-reveal-item=""` yang membuat GSAP menganimasikan `opacity: 0 → 1` sejak `scrollY=0`.
  3. Lapisan poster WebP dan `<canvas>` WebGL sempat tampil bersamaan selama transisi `opacity` CSS.
- **Perbaikan yang diterapkan:**
  - Mengadaptasi `material.js`, `main.js`, dan `lock/main.js` dari paket `JettKit-Opal-Spectrum.zip` menjadi modul TypeScript bersih dan lazy-loaded:
    - [`website/src/components/three/opalMaterial.ts`](../website/src/components/three/opalMaterial.ts) (`createOpalMaterial` & `createLockOpalMaterial`, `toneMapped: false`)
    - [`website/src/components/three/opalScene.ts`](../website/src/components/three/opalScene.ts) (`THREE.NoToneMapping`, tanpa tone mapping/konversi gamma ganda, `preserveDrawingBuffer: true`)
    - [`website/src/components/three/GlassObject3D.tsx`](../website/src/components/three/GlassObject3D.tsx)
  - Menghapus `data-reveal-item=""` dari `.hero-art`, `.privacy-visual`, dan `.security-visual` serta memisahkan `.hero-art-backdrop` di belakang objek (`z-index: 0`).
  - Render frame pertama WebGL dilakukan secara sinkron sebelum memasang `<canvas>` dan langsung melepas `.glass-poster-layer` dari DOM (`posterCount = 0`), sehingga poster dan canvas **tidak pernah tampil bersamaan**.

### B. Hero, Privacy & Security
- **Hero (`Hero.tsx`):** Komposisi folder Opal lengkap (`folder.glb` + `video`/`pdf`/`image`/`audio`/`download.glb` + emblem `J` pearlescent), langsung terbuka (`t = 1`) sejak frame pertama (`scrollY=0`), mendukung buka/tutup via klik mouse & keyboard (`Enter`/`Space`) serta pointer follow halus.
- **Privacy (`PrivacySection.tsx`):** Mengadaptasi `lock/main.js` + `lock/Opal.glb` (`website/public/assets/models/lock.glb`) dengan animasi shackle buka/tutup mengikuti tab `Local files` ↔ `Downloads`.
- **Security (`SecuritySection.tsx`):** Menggunakan `shield.glb` + shader Opal Spectrum (serta fallback `shield.webp` dari paket Opal Spectrum). Mempertahankan 100% modal `Verify your download`, Web Worker SHA-256 (`sha256.worker.ts`), `Manual verification` PowerShell, tombol copy checksum/perintah, dan metadata `release.ts` (`v1.0.0-rc.2`).

### C. Inside JettKit (`ToolsDemo.tsx`)
- Dikembalikan ke pengalaman editorial ringan sebelum simulasi browser (menghapus `StudioInteractiveStage.tsx`, `prism.mp4`, `surf.mp3`, video player, audio waveform demo, simulasi PDF reorder, simulasi downloader, dan before/after comparison).
- Menggunakan ikon WebP transparan dari paket Opal Spectrum per studio (`image.webp`, `video.webp`, `audio.webp`, `pdf.webp`, `download.webp`), hover tilt halus (`usePointerTilt`), sliding indicator, pergantian tab mulus, dan kontrol range ringan.

### D. Fallback, Performa & Resource Hygiene
- Fallback otomatis ke WebP (`folder.webp`/`closed.webp`, `lock.webp`, `shield.webp`) saat WebGL tidak didukung, `navigator.connection.saveData` aktif, atau `prefers-reduced-motion: reduce`.
- DPR dibatasi (`≤ 2` desktop, `≤ 1.5` mobile, maks dimensi `1200px`/`1152px`), render *on-demand* hanya saat ada perubahan/interaksi/animasi, pause otomatis saat offscreen (`IntersectionObserver`) dan tab tersembunyi (`visibilitychange`), serta `dispose()` penuh untuk seluruh geometry, material, texture, observer, listener, dan renderer saat unmount.

---

## 2. Verifikasi Build, Test & Metadata

| Pemeriksaan | Hasil | Detail |
| --- | --- | --- |
| `npm --prefix website run build` | **PASS** | `tsc --noEmit && vite build` (`2.48s`), lazy chunk `opalScene` (`9.99 kB`) + `vendor-three` terpisah |
| `npm --prefix website run test` | **PASS (17/17)** | `checksumVerifier.test.ts` (6), `VerifyDownloadDialog.test.tsx` (8), `SecuritySection.test.tsx` (3) |
| `npm run check:version` | **PASS** | 100% konsisten dengan `version.json` (`1.0.0-rc.2` / `1.0.0.2`) |
| `npm run check:release-metadata` | **PASS** | 100% konsisten dengan `JettKit-Setup-1.0.0-rc.2-x64.exe` (`82,98 MiB`, SHA-256 `4f6142f9...`) |

---

## 3. Verifikasi Playwright & Perbandingan Visual Terhadap Referensi

Seluruh skenario dijalankan terhadap `vite preview` (`http://127.0.0.1:4173/`):
- **Viewport:** Desktop `1440×900`, `1920×1080` & Mobile `390×844`, `375×812` → **0 console errors, 0 page errors, 0 failed network requests, 0px horizontal overflow**.
- **Hero state checks (`1440×900`):**
  - `scrollY=0` awal: `ready=true`, `posterCount=0`, `heroArtOpacity=1`, `canvasOpacity=1`, `filter=none`, `mixBlendMode=normal` — warna, sorotan rim, gradasi spektral, dan logo `J` cocok 1:1 dengan `png/folder.png`.
  - Setelah hard reload (`02-hero-after-reload.png`): tetap `ready=true`, `posterCount=0`, warna Opal penuh sejak frame pertama.
  - Tutup folder (klik mouse, `03-hero-folder-closed.png`) & buka kembali (keyboard `Enter`, `04-hero-folder-reopened.png`): animasi engsel & ikon halus, warna tetap penuh.
  - Scroll sampai footer lalu klik logo `#top` (`08-hero-after-top.png`): `scrollY=0`, `heroArtOpacity=1`, `posterCount=0`, warna Opal penuh tanpa pudar.
- **Inside JettKit (`05-inside-jettkit-image.png`, `05b-inside-jettkit-video.png`):** 5/5 tab studio menampilkan ikon WebP transparan Opal (`loaded=true`, `hasVideo=false`, `hasAudioCanvas=false`).
- **Privacy (`06-privacy-locked.png`, `06b-privacy-unlocked.png`):** Gembok Opal (`Opal.glb`) cocok dengan `lock/Closed.png` & `lock/Open.png`; shackle terbuka mulus saat tab berpindah ke `Downloads`.
- **Security (`07-security-shield.png`):** Shield Opal cocok dengan `png/shield.png`; modal `Verify your download`, accordion `Manual verification` PowerShell, dan tombol `Escape` berfungsi penuh.
- **Fallback:** WebGL disabled (`11-fallback-no-webgl.png`) menampilkan `assets/webp/folder.webp` dan berganti ke `assets/webp/closed.webp` saat diklik (`0` error); `prefers-reduced-motion: reduce` masuk mode flat WebP bersih (`0` error).

### Galeri Screenshot Review (`docs/website-opal-screenshots/`)
- `01-hero-scroll0.png` & `01b-hero-art-crop.png` — Hero `scrollY=0` (pembanding langsung `png/folder.png`)
- `02-hero-after-reload.png` — Hero setelah hard reload
- `03-hero-folder-closed.png` — Hero folder tertutup (klik mouse)
- `04-hero-folder-reopened.png` — Hero folder terbuka kembali (keyboard `Enter`)
- `05-inside-jettkit-image.png` & `05b-inside-jettkit-video.png` — Inside JettKit editorial ringan
- `06-privacy-locked.png` & `06b-privacy-unlocked.png` — Privacy Opal Lock (`Local files` ↔ `Downloads`)
- `07-security-shield.png` — Security Opal Shield
- `08-hero-after-top.png` — Hero setelah scroll ke footer & klik logo `#top`
- `09-mobile-hero-390.png` & `10-mobile-tools-390.png` — Mobile `390×844`
- `11-fallback-no-webgl.png` — Fallback WebGL nonaktif

---

## 4. Cara Preview Lokal

```powershell
git checkout jettt017/website-opal-spectrum
npm --prefix website run build
npm --prefix website run preview
```
Buka URL lokal yang ditampilkan Vite (`http://localhost:4173/`). Untuk menguji mode fallback WebP secara cepat, tambahkan query `?flat` pada URL.
