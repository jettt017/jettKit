# JettKit Official Website

Landing page resmi **JettKit** sebagai project standalone berbasis **React 19 + TypeScript (`.tsx`) + Vite 6 + Tailwind CSS v4** dengan Root Directory = `website`.

## Pengembangan Lokal

```bash
cd website
npm install
npm run dev
```

## Build Produksi

```bash
cd website
npm run build
npm run preview
```

Output build berada di `website/dist/` (tidak di-commit ke Git). Untuk deploy ke Vercel, Netlify, atau Cloudflare Pages, cukup atur:

- **Root Directory**: `website`
- **Build Command**: `npm run build`
- **Output Directory**: `dist`

## Struktur Project

- `index.html` — entry HTML Vite
- `src/main.tsx` — bootstrap React
- `src/App.tsx` — komposisi halaman utama & state pilihan tool dan dialog verifikasi
- `src/index.css` — Tailwind CSS v4 + gaya visual asli JettKit
- `src/data/release.ts` — metadata rilis terpusat (versi, nama installer, ukuran MiB, SHA-256, persyaratan Windows), tervalidasi otomatis oleh `npm run check:release-metadata` di root repo
- `src/data/content.ts` — data demo interaktif tool dan daftar FAQ
- `src/components/` — komponen modular (`Navbar.tsx`, `Hero.tsx`, `ToolsDemo.tsx`, `PrivacySection.tsx`, `FaqSection.tsx`, `Footer.tsx`, `FeatureTour.tsx`, `FooterWaves.tsx`, `VerifyDownloadDialog.tsx`)
- `public/assets/` — aset brand, ikon SVG, dan ilustrasi WebP asli JettKit

## Hero dan footer interaktif

**Download for Windows** memakai URL installer dari metadata rilis. **Verify download** membuka pemeriksa SHA-256 yang juga digunakan di Security. **Watch demo** memuat tur ilustrasi lima fitur saat diminta. Slider **Inside JettKit** tetap menggunakan contoh pengaturan.

Tombol pada folder mengikuti proyeksi pusat model GLB. Buka URL lokal dengan parameter `?flat` untuk menguji navigasi pada poster WebP. Mode pengurangan gerak memakai poster, memulai tur dalam keadaan dijeda, dan menampilkan dekorasi footer statis.

Jalankan `npm run typecheck`, `npm test` dan `npm run build` dari direktori ini. Setelah mengubah posisi model, periksa kembali semua tombol dengan pointer, sentuhan dan keyboard, terutama pertemuan ikon Video dan Audio.
