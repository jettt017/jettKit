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
- `src/App.tsx` — komposisi halaman utama & state dialog rilis
- `src/index.css` — Tailwind CSS v4 + gaya visual asli JettKit
- `src/data/release.ts` — metadata rilis terpusat (`v1.0.0-rc.1`, nama installer, ukuran MiB, SHA-256, persyaratan Windows), tervalidasi otomatis oleh `npm run check:release-metadata` di root repo
- `src/data/content.ts` — data demo interaktif tool dan daftar FAQ
- `src/components/` — komponen modular (`Navbar.tsx`, `Hero.tsx`, `ToolsDemo.tsx`, `PrivacySection.tsx`, `FaqSection.tsx`, `Footer.tsx`, `ReleaseDialog.tsx`)
- `public/assets/` — aset brand, ikon SVG, dan ilustrasi WebP asli JettKit

> Catatan: Slider pada bagian **Inside JettKit** adalah demo interaktif pengaturan contoh. Tombol unduh publik tetap menampilkan dialog status **Internal RC** lengkap dengan tombol salin SHA-256 hingga rilis publik `v1.0.0` dibuka.
