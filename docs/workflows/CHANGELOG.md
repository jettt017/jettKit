# Riwayat perubahan

## Belum dirilis

### 25 Desember 2026

- **Ditambahkan**: Fase 3 Milestone 3.1 — Image Studio native lengkap untuk **WebP, JPEG (alpha flattening warna `jpeg_background`), dan PNG (lossless + resize)** di `engines/image.rs`, pengaktifan tombol JPEG/PNG di `ImageStudioView.tsx` mode native, serta integration test `phase3_image_integration.rs` (`cargo test` 6/6 lulus).
- **Diperbaiki**: Final Audit Fase 2 — sinkronisasi `SplashOverlay` (`isAppReady`) ke kesiapan bootstrap native dengan fallback timeout aman, proteksi path traversal pada `open_in_explorer` serta sanitasi nama tercadang Windows di `files/mod.rs`, perbaikan tombol Replace & Browse folder native di `ImageStudioView`, penyelarasan status `cancelling` di `JobStatus`/`StatusBadge`, serta penyusunan `docs/PHASE_3_PLAN.md`.
- **Ditambahkan**: Fase 2 Fondasi native dan hasil pertama — backend Rust/Tauri v2 (`13` IPC command + `tauri-plugin-dialog`), migrasi SQLite (`001_initial.sql`: `jobs`, `job_inputs`, `outputs`, `settings` + recovery `interrupted`), single-worker queue Tokio, konversi PNG→WebP native dengan penjagaan alpha RGBA, validasi output sebelum atomic rename, penanganan nama bentrok `name (1).webp`, pembatalan bersih, retry, history persisten, serta pemisahan penuh `tauriAdapter.ts` vs `demoAdapter.ts`.
- **Ditambahkan**: Phase 1.7 Motion Design & Loading Experience — `SplashOverlay` (geometric logo reveal dari `jettkit-reveal.svg`, masking wordmark `JettKit`, tagline *One app. Every tool.*, shared-element FLIP handoff ke Welcome/Sidebar), `OnboardingCompleteOverlay` (*You're all set.* → Sidebar), `React.lazy` + `DelayedSkeleton` (ambang 200 ms, shimmer 1500 ms) + `ViewErrorBoundary`, `PageTransition` konten 190 ms, dukungan progress indeterminate di Queue, serta `SuccessFeedback` checkmark 800 ms dengan deduplikasi ID dan dukungan penuh Dark Mode, Reduced Motion, dan Reduced Transparency.
- **Ditambahkan**: Phase 1.6 Onboarding Experience — alur onboarding 5 langkah (`Welcome`, `Downloader`, `Media Studio`, `PDF Studio`, `Personalization`) menggunakan WebP transparan & `glow.css`, animasi ringan dengan dukungan `reducedMotion`, persistensi progres lokal, sinkronisasi tema & default output folder, serta tombol **Replay onboarding** di Settings tanpa mereset data pengguna.
- **Ditambahkan**: Penutupan Fase 0 (`D008`): verifikasi Visual Studio C++ Build Tools (`18.13.2`) & Windows SDK (`10.0.26100.0`), ikon baseline `src-tauri/icons/icon.ico`, build release Tauri v2 (`jettkit.exe` 8,35 MB, cold start 909 ms, warm start 108–297 ms, idle RAM 255,44 MB private / 421 MB WS), serta uji nyata Rust PDF Engine (`lopdf 0.34.0`, MIT: merge/compress/split <4 ms).
- **Ditambahkan**: Prototipe frontend Fase 1 (React 19, Vite 6, TypeScript, Tailwind CSS v4) bergaya glassmorphism (Light & Dark theme, Smart Drop, Quick Tools, Image Studio, Video Studio preview, Downloader URL preview, Queue, History, Settings, `Ctrl+K`) dengan pemisahan `demoAdapter.ts` vs `tauriAdapter.ts` serta skeleton `src-tauri/`.
- **Diubah**: Mencatat verifikasi Rust `1.101.0`, menandai item Fase 0 berbasis MSVC sebagai pending (`D007`), dan memperbarui status proyek ke Fase 1 (menunggu review UX).
- **Ditambahkan**: Pemetaan 6 gambar referensi di `refrensi/`, token visual awal, dan sketsa layar Home (tema terang & gelap) di `docs/design.md`.
- **Ditambahkan**: Hasil audit toolchain Windows, uji mesin awal (FFmpeg, FFprobe, PNG→WebP, `yt-dlp`), dan analisis risiko ukuran/lisensi di `docs/architecture.md` serta keputusan `D005`–`D006` di `docs/workflows/DECISIONS.md`.
- Menambahkan panduan kerja Codex dan dokumentasi lintas sesi.
- Memindahkan checklist aktif fase 0–7 dari project plan ke PROGRESS.md. Cakupan fitur tetap sama.

Kelompokkan entri baru berdasarkan tanggal dan kategori Ditambahkan, Diubah, Diperbaiki atau Dihapus. Saat rilis, pindahkan entri terkait ke versi yang sesuai.
