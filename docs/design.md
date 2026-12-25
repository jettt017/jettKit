# Desain JettKit

Acuan awal ada di [bagian 3 project plan](../JettKit_Project_Plan.md). Seluruh enam gambar di folder `refrensi/` telah ditinjau pada **25 Desember 2026** dan dipetakan ke keputusan desain JettKit di bawah ini. Folder `refrensi/` hanya sebagai acuan internal dan dikecualikan dari hasil build produksi.

## 1. Pemetaan enam gambar referensi

| Gambar | Nama file di `refrensi/` | Ciri visual utama | Penerapan konkret di JettKit |
|---|---|---|---|
| Channel Analytics | `4434fbce-4f8d-4900-ae3c-6331eb0660be.webp` | Tema gelap pekat dengan ambient glow hangat tipis, sidebar ikon mengambang di kiri (ikon aktif dalam pil kaca), panel kaca bertingkat, hierarki kartu utama (hero) & sekunder, tabel aktivitas dengan baris rounded. | **App shell & tema gelap**: sidebar ikon vertikal mengambang dengan tooltip dan opsi perluas, panel kaca utama (`blur 16px`), hierarki kartu Home dan baris Queue/History yang terpisah jelas. |
| Dashboard kesehatan (Neka) | `edc9081b-a8ea-4226-b95c-ff637b6b300d.webp` | Tema terang bersih (`#F6F7FA`), ruang kosong lega, sidebar putih dengan kotak pencarian `Ctrl+K`, sapaan tipografi tegas, kartu metrik bergradasi pastel lembut (hijau/peach/lavender), timeline & daftar insight di bawah. | **Tema terang & keterbacaan**: kanvas terang lapang, tombol pencarian `Ctrl+K` di sidebar/header, tipografi mudah dipindai, tint pastel sangat tipis pada kartu kategori, dan daftar Recent Activity yang rapi. |
| Kartu layanan (Solutions digitales) | `047e737f-6c1b-4095-b858-4e2cc55ce35b.webp` | Grid 3×2 kartu layanan berlatar lembut, nomor/label kategori kecil, judul tegas dan deskripsi tenang di sisi kiri, objek kaca/3D tembus pandang di sisi kanan, tombol panah melingkar di kiri bawah. | **Quick Tools (kartu kategori)**: 5–6 kartu modul (Downloader, Video, Audio, Image, PDF) dengan area teks bersih di kiri, aset ilustrasi SVG/WebP bergaya kaca di kanan, dan tombol aksi yang jelas. |
| Kotak ungu (Design Inspiration) | `8d58f874-7e52-4cc4-9847-30fc62b3105f.webp` | Susunan ubin kotak kaca buram (frosted tile grid) dengan gradasi ungu lembut yang memudar ke kanvas. | **Aksen latar Home**: lapisan ubin kaca buram beropasitas rendah di sudut belakang hero Smart Drop. Dinonaktifkan pada mode *reduced transparency* dan tidak pernah ditempatkan di belakang tabel atau teks padat. |
| Taski | `926058f8-0677-4973-8d36-46911e95c63f.webp` | Folder biru berlapis dengan tab kecil di atas dan lembar-lembar warna (biru/ungu/teal) yang mengipas keluar di sisi kanan. | **Smart Drop**: komponen utama Home berbentuk folder bertumpuk berlapis. Saat file diseret (*drag-over*), lapisan lembar membuka sedikit (150–220 ms) dan border tujuan disorot. |
| Kartu gradasi (PodiumOS) | `4a990a40-c456-474a-847a-fcee62632e41.webp` | Enam kartu warna (biru, ungu/lavender, hijau/mint, coral/merah muda) dengan gradasi mesh lembut dan tekstur *noise/grain* sangat tipis serta pil label putih. | **Sistem warna kategori & tekstur**: palet konsisten per modul (Downloader `#72B7FF`, Video `#B29AFF`, Audio `#FFB481`, Image `#74DAB6`, PDF `#FF8D98`) dengan tekstur grain halus dan warna teks kontras terpisah (minimal 4,5:1). |

## 2. Token visual awal (untuk Fase 1)

- **Kanvas & permukaan**
  - Tema Gelap: kanvas `#111218`, permukaan kaca `rgba(26, 28, 38, 0.72)` + `backdrop-filter: blur(16px)`, permukaan pekat (form/tabel/error) `#1A1C26`, border `rgba(255, 255, 255, 0.08)`, teks utama `#F6F6FA`, teks sekunder `#A1A6B8`.
  - Tema Terang: kanvas `#F6F7FA`, permukaan kaca `rgba(255, 255, 255, 0.78)` + `backdrop-filter: blur(16px)`, permukaan pekat `#FFFFFF`, border `rgba(22, 23, 33, 0.08)`, teks utama `#161721`, teks sekunder `#555A6E`.
- **Warna kategori (ilustrasi & aksen, bukan langsung untuk teks kecil)**
  - Downloader: `#72B7FF` · Video: `#B29AFF` · Audio: `#FFB481` · Image: `#74DAB6` · PDF: `#FF8D98`.
- **Tipografi & spasi**
  - Font: Geist atau Manrope lokal, fallback `Segoe UI, sans-serif`.
  - Skala: Judul halaman 28–32 px, subjudul bagian 16–18 px, isi 14 px, metadata 12 px.
  - Grid 8 px, sela antar kartu 16 px, radius panel 18–24 px, radius kontrol 10–12 px.
- **Aksesibilitas & performa visual**
  - Kontras teks biasa minimal 4,5:1 pada kedua tema.
  - Fokus keyboard (`Tab`, `Enter`, `Esc`) terlihat jelas dengan ring fokus kontras tinggi.
  - Sediakan toggle *Reduced Motion* (mematikan parallax & animasi dekoratif) dan *Reduced Transparency* (mengganti blur kaca menjadi permukaan solid).

## 3. Sketsa layar Home (Tema Terang & Tema Gelap)

Kedua sketsa mengikuti struktur identik agar perpindahan tema konsisten dan pengguna langsung menemukan Smart Drop, tombol Browse/Paste URL, Quick Tools, dan Recent Activity pada resolusi laptop (1366×768 dan 1920×1080).

### A. Sketsa Home — Tema Terang (`#F6F7FA`)

```text
+------------------------------------------------------------------------------------------------+
| [JettKit]  Home                              [ Search tools & history   Ctrl+K ]  [☀] [─][□][×] |
+--------+---------------------------------------------------------------------------------------+
|        |  +---------------------------------------------------------------------------------+  |
|  [⌂]   |  |  ::: aksen ubin kaca tipis di sudut kanan atas :::                              |  |
|  Home  |  |                                                                                 |  |
|        |  |               +-------------------------+                                       |  |
|  [↓]   |  |               | [Media / Files]  ====\  |   Drop files or paste a URL           |  |
|  [▶]   |  |               |  Smart Drop Folder    | |   Auto-detects video, audio, image,   |  |
|  [♪]   |  |               |  (biru berlapis)      | |   or PDF. Original files stay safe.   |  |
|  [▣]   |  |               +-----------------------+-+                                       |  |
|  [▤]   |  |                                             [ Browse files ]  [ Paste URL ]     |  |
|        |  +---------------------------------------------------------------------------------+  |
|  ----  |                                                                                       |
|  [≡]   |  Quick tools                                                                          |
|  [↺]   |  +----------------------+  +----------------------+  +----------------------+         |
|        |  | Video Studio    (▶)  |  | Image Studio    (▣)  |  | PDF Studio      (▤)  |         |
|        |  | Compress, trim, etc  |  | PNG→WebP, resize     |  | Merge, split, export |         |
|        |  | [→]  [tint lavender] |  | [→]      [tint mint] |  | [→]     [tint coral] |         |
|        |  +----------------------+  +----------------------+  +----------------------+         |
|        |  +----------------------+  +----------------------+                                   |
|        |  | Audio Studio    (♪)  |  | Downloader      (↓)  |                                   |
|        |  | MP3, WAV, FLAC, AAC  |  | YouTube, TikTok, IG  |                                   |
|        |  | [→]     [tint peach] |  | [→]      [tint biru] |                                   |
|        |  +----------------------+  +----------------------+                                   |
|        |                                                                                       |
|  [⚙]   |  Recent activity                                                    View History →    |
|        |  +---------------------------------------------------------------------------------+  |
|        |  | ● hero.png → hero.webp · Image Convert · 2.4 MB → 420 KB · [Open folder]       |  |
|        |  | (Pada instalasi baru: panduan singkat "Mulai dengan menyeret 1 file ke atas")   |  |
|        |  +---------------------------------------------------------------------------------+  |
+--------+---------------------------------------------------------------------------------------+
```

**Catatan material Tema Terang:** kanvas `#F6F7FA`, sidebar putih transparan dengan garis pemisah tipis `#E5E7EF`, kartu Quick Tools putih bersih dengan gradasi pastel sudut kanan beropasitas 12–18%, teks utama `#161721`, tombol primer solid gelap `#161721` dengan teks putih untuk kontras tinggi.

### B. Sketsa Home — Tema Gelap (`#111218`)

```text
+------------------------------------------------------------------------------------------------+
| [JettKit]  Home                              [ Search tools & history   Ctrl+K ]  [☾] [─][□][×] |
+--------+---------------------------------------------------------------------------------------+
|        |  +---------------------------------------------------------------------------------+  |
|  (⌂)   |  |  ::: aksen ubin kaca ungu gelap lembut di latar belakang :::                    |  |
|  pil   |  |                                                                                 |  |
|  aktif |  |               +-------------------------+                                       |  |
|  [↓]   |  |               | [Media / Files]  ====\  |   Drop files or paste a URL           |  |
|  [▶]   |  |               |  Smart Drop Folder    | |   Auto-detects video, audio, image,   |  |
|  [♪]   |  |               |  (biru glow berlapis) | |   or PDF. Original files stay safe.   |  |
|  [▣]   |  |               +-----------------------+-+                                       |  |
|  [▤]   |  |                                             [ Browse files ]  [ Paste URL ]     |  |
|        |  +---------------------------------------------------------------------------------+  |
|  ----  |                                                                                       |
|  [≡]   |  Quick tools                                                                          |
|  [↺]   |  +----------------------+  +----------------------+  +----------------------+         |
|        |  | Video Studio    (▶)  |  | Image Studio    (▣)  |  | PDF Studio      (▤)  |         |
|        |  | Compress, trim, etc  |  | PNG→WebP, resize     |  | Merge, split, export |         |
|        |  | [→]  [glow lavender] |  | [→]      [glow mint] |  | [→]     [glow coral] |         |
|        |  +----------------------+  +----------------------+  +----------------------+         |
|        |  +----------------------+  +----------------------+                                   |
|        |  | Audio Studio    (♪)  |  | Downloader      (↓)  |                                   |
|        |  | MP3, WAV, FLAC, AAC  |  | YouTube, TikTok, IG  |                                   |
|        |  | [→]     [glow peach] |  | [→]      [glow biru] |                                   |
|        |  +----------------------+  +----------------------+                                   |
|        |                                                                                       |
|  [⚙]   |  Recent activity                                                    View History →    |
|        |  +---------------------------------------------------------------------------------+  |
|        |  | ● hero.png → hero.webp · Image Convert · 2.4 MB → 420 KB · [Open folder]       |  |
|        |  | (Pada instalasi baru: panduan singkat "Mulai dengan menyeret 1 file ke atas")   |  |
|        |  +---------------------------------------------------------------------------------+  |
+--------+---------------------------------------------------------------------------------------+
```

**Catatan material Tema Gelap:** kanvas `#111218` dengan ambient glow lembut, sidebar mengambang gelap (`rgba(20, 22, 30, 0.85)`) dengan pil kaca aktif mengikuti referensi Channel Analytics, kartu Quick Tools menggunakan panel kaca `rgba(26, 28, 38, 0.72)` dengan tepi 1 px `rgba(255,255,255,0.08)` dan sorotan warna kategori halus, tombol primer solid terang `#F6F6FA` dengan teks `#111218`.

## 4. Log review desain

Belum ada review UI interaktif (dijadwalkan di Fase 1). Catat hasil review dengan tanggal, layar, tema, resolusi (1366×768, 1920×1080, jendela sempit), skala Windows (125%, 150%), kontras, fokus keyboard, reduced motion, serta mode transparansi rendah.
