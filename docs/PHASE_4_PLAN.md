# Rencana Implementasi Fase 4 · PDF Studio (JettKit)

Dokumen ini adalah rencana teknis dan operasional untuk **Fase 4 · PDF Studio** berdasarkan [JettKit_Project_Plan.md](../JettKit_Project_Plan.md), hasil uji Fase 0 (`lopdf 0.34.0`), serta kondisi repositori terkini pasca **Fase 3.6 (Video, Audio & Image Studio lengkap + Video Merge)**.

> [!IMPORTANT]
> Dokumen ini disusun untuk ditinjau terlebih dahulu oleh pemilik proyek sebelum implementasi kode Fase 4 dimulai.

---

## 1. Tujuan & Kriteria Kelulusan Fase 4

Mengacu pada Bagian 2, 4, dan 5 `JettKit_Project_Plan.md`:
1. **Manipulasi PDF Native (Lokal)**:
   - **Merge PDF**: menggabungkan banyak PDF sesuai urutan drag-and-drop / tombol naik-turun, menjaga struktur halaman & metadata dasar.
   - **Split PDF**: memisahkan halaman berdasarkan rentang halaman (mis. `1-3, 5, 8-10`) atau per halaman individu ke folder tujuan.
   - **Reorder / Delete Pages**: mengatur ulang urutan halaman dan menghapus halaman tertentu sebelum ekspor.
2. **Konversi Dua Arah dengan Gambar**:
   - **Images → PDF**: menggabungkan banyak gambar (PNG, JPEG, WebP) menjadi satu PDF dengan opsi ukuran halaman (`Auto / Fit Image`, `A4`, `Letter`), orientasi, dan margin.
   - **PDF → Images**: mengekspor halaman PDF menjadi PNG/JPEG/WebP dengan pilihan **DPI** (`72`, `150`, `300`) dan kualitas kompresi.
3. **Kompresi PDF (Preset)**:
   - Preset `Low (High Quality)`, `Balanced`, dan `High (Smallest Size)` dengan optimasi stream Flate/object deduplication serta downsampling gambar tertanam.
   - **Aturan keamanan hasil**: jika hasil kompresi lebih besar dari file sumber, pertahankan file sumber dan tampilkan peringatan/pilihan ke pengguna.
4. **Thumbnail & Pratinjau Halaman**:
   - Render thumbnail halaman PDF secara **per halaman (lazy/on-demand)** dengan batas piksel dekode agar memori tetap ringan pada dokumen besar.
5. **Penanganan Edge Cases Wajib**:
   - PDF rusak (*corrupt / invalid xref / truncated*), PDF terenkripsi/berkata sandi (*password-protected*), PDF bertanda tangan digital (*signed PDF* — tampilkan peringatan bahwa modifikasi dapat membatalkan tanda tangan), serta halaman berdimensi sangat besar (*oversized page*).
   - Pembatalan bersih tanpa meninggalkan file sementara `.jettkit-tmp-*`, validasi output sebelum atomic rename, serta pencatatan di Queue & History SQLite.

---

## 2. Pemilihan Mesin PDF (Berdasarkan Evaluasi Fase 0)

| Kebutuhan | Mesin Pilihan | Alasan & Lisensi |
|---|---|---|
| **Struktur PDF (Inspect, Merge, Split, Reorder, Compress object/stream, Images → PDF)** | **`lopdf` (`0.34+`, MIT)** + `image` crate (sudah terpasang) | Sudah teruji nyata pada Fase 0 di Windows x64, 100% pure Rust tanpa dependensi eksternal/Office, ukuran binary kecil, lisensi MIT. |
| **Rendering Halaman (Thumbnail & PDF → Images)** | **`pdfium-render` (Apache-2.0 / MIT) + `pdfium.dll` lokal** *(atau fallback rasterizer ringan jika `pdfium.dll` belum terpasang)* | Kualitas render teks, font, dan vektor paling akurat di Windows; mendukung render per halaman dengan batas dimensi piksel. Deteksi runtime via `get_capabilities` (`connected` vs `partial/unavailable` untuk render). |

> [!NOTE]
> Jika `pdfium.dll` belum tersedia di lingkungan lokal saat pengembangan awal, operasi struktural (`inspect`, `merge`, `split`, `compress`, `images_to_pdf`) tetap berjalan penuh menggunakan `lopdf`, sementara UI menampilkan status kemampuan render secara transparan di `Settings > Engines`.

---

## 3. Arsitektur & Kontrak Teknis

### 3.1 Backend Rust (`src-tauri/src/`)

| Modul | Tanggung Jawab Baru di Fase 4 |
|---|---|
| `engines/pdf.rs` *(baru)* | `inspect_pdf` (jumlah halaman, status enkripsi, deteksi tanda tangan digital, ukuran halaman), `merge_pdfs`, `split_pdf` (parser rentang halaman `1-3,5`), `reorder_pdf`, `compress_pdf` (preset + cek ukuran vs sumber), `images_to_pdf`, `pdf_to_images` + `render_pdf_thumbnail` (per halaman dengan batas piksel), validasi output `lopdf::Document::load`, atomic rename, dan cek `cancel_flag` di setiap halaman. |
| `jobs/mod.rs` | Tambah cabang `pdf_merge`, `pdf_split`, `pdf_compress`, `pdf_to_images`, `images_to_pdf` ke `process_single_job` dengan pelaporan progres per halaman (`Page X of Y`) dan pembatalan bersih. |
| `commands/mod.rs` & `lib.rs` | Perbarui `get_capabilities` (status aktual `pdf`: `lopdf` + status `pdfium`), perluas `inspect_input` untuk `.pdf` (mengembalikan `pageCount`, `isEncrypted`, `hasSignature`), tambah command `enqueue_pdf_job` dan `render_pdf_page_thumbnail`. |

### 3.2 Frontend React + TypeScript (`src/`)

| Area | Perubahan |
|---|---|
| `services/types.ts`, `tauriAdapter.ts`, `demoAdapter.ts` | Tambah `PdfJobOptions`, `PdfPageRange`, `pickPdfFile`, `pickPdfFiles`, `pickImageFiles`, `enqueuePdfJob`, `renderPdfThumbnail`; perluas `InspectedInput` (`pageCount`, `isEncrypted`, `hasSignature`). Pertahankan simulasi `demoAdapter` untuk browser. |
| `features/pdf/PdfStudioView.tsx` | Hubungkan ke native picker & `inspectPath`, tab operasi (`Compress`, `Merge`, `Split`, `PDF → Images`, `Images → PDF`), grid thumbnail halaman dengan drag-and-drop & tombol naik/turun keyboard, input rentang halaman tervalidasi, preset kompresi & DPI, peringatan PDF terenkripsi/bertanda tangan, serta picker folder output native. |
| `app/App.tsx` | Hubungkan `handleEnqueuePdf` ke `tauriAdapter.enqueuePdfJob` pada mode native dan simulasi antrean pada mode demo browser. |

---

## 4. Urutan Kerja (Milestone)

1. **Milestone 4.1 — Fondasi `engines/pdf.rs` (Inspect, Merge, Split, Reorder)**
   - Tambah `lopdf` ke `src-tauri/Cargo.toml`, implementasi inspeksi PDF (jumlah halaman, enkripsi, tanda tangan), parser rentang halaman, merge, split, dan reorder dengan validasi output & pembatalan bersih.
   - Uji integrasi: merge multi-PDF, split rentang halaman, PDF rusak, dan PDF terenkripsi.
2. **Milestone 4.2 — Konversi Dua Arah (`Images → PDF` & `PDF → Images`) + Thumbnail**
   - Implementasi `images_to_pdf` (PNG/JPEG/WebP → PDF) dan integrasi render halaman/thumbnail (`pdf_to_images` dengan pilihan DPI & kualitas).
   - Uji integrasi: konversi gambar ke PDF, ekspor PDF ke PNG/JPEG, dan batas memori pada halaman besar.
3. **Milestone 4.3 — Kompresi PDF (Preset & Guard Ukuran)**
   - Implementasi 3 preset kompresi (`low`, `balanced`, `high`) + guard bila hasil lebih besar dari sumber + peringatan tanda tangan digital.
   - Uji integrasi: kompresi dokumen teks & campuran, verifikasi validitas output.
4. **Milestone 4.4 — Integrasi Frontend `PdfStudioView.tsx` & IPC**
   - Hubungkan `PdfStudioView.tsx`, `tauriAdapter.ts`, `demoAdapter.ts`, `jobs/mod.rs`, `commands/mod.rs`, dan `App.tsx` dengan mempertahankan tema terang/gelap, glassmorphism, keyboard navigation, dan motion system.
5. **Milestone 4.5 — Verifikasi, Benchmark & Audit Fase 4**
   - Uji penuh seluruh edge cases (PDF rusak, terenkripsi, bertanda tangan, halaman besar, pembatalan di tengah proses), `cargo test`, `npm run build`, dan `cargo build --release`.

---

## 5. Risiko & Mitigasi

- **PDF terenkripsi / ber-password**: Deteksi di `inspect_pdf` sebelum antrean berjalan; tampilkan pesan jelas bahwa PDF terenkripsi belum didukung untuk dimodifikasi tanpa dekripsi.
- **PDF rusak (*corrupt*)**: Tangkap error parse `lopdf` secara anggun, laporkan status `failed` dengan `errorCode: "decode_error"`, pastikan tidak ada panic atau temp file tertinggal.
- **Halaman sangat besar / dokumen ratusan halaman**: Render thumbnail secara lazy per halaman dengan batas dimensi maksimum (mis. 320px lebar untuk thumbnail, clamp DPI untuk ekspor) dan cek `cancel_flag` di setiap iterasi halaman.
- **Tanda tangan digital rusak**: Deteksi keberadaan kamus `/Sig` atau `/AcroForm` pada `inspect_pdf` dan tampilkan banner peringatan sebelum pengguna menjalankan Compress/Merge/Split.

---

## 6. Daftar Konfirmasi Pemilik Sebelum Mulai Implementasi

1. Apakah strategi mesin **hybrid `lopdf` (pure Rust untuk struktur/merge/split/compress/images-to-pdf) + `pdfium-render` (opsional/lokal untuk render thumbnail & PDF-to-Images)** sudah sesuai?
2. Untuk PDF terenkripsi di v1.0, apakah cukup menampilkan pesan penolakan yang jelas (tanpa input password dekripsi terlebih dahulu), atau perlu input password di Fase 4?
