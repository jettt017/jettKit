# Proof of Concept — Hybrid WebView2 UI (Offline) + NSIS Engine (`D009`)

Direktori ini berisi **Proof of Concept (PoC)** untuk **Pendekatan 3 (`D009`)**: antarmuka instalasi modern berbasis **WebView2 offline/lokal** (mengikuti `JettKit-Setup.html`) yang berpasangan dengan **NSIS Engine Tauri v2** dan **fallback otomatis ke NSIS Native** apabila WebView2 Runtime belum terpasang.

## Arsitektur & Model Keamanan

```text
[JettKit-Setup.exe (Launcher ringan ~1 MB, asInvoker / unelevated)]
        │
        ├─ Cek Registry WebView2 Runtime (HKLM & HKCU {F3017226-...})
        │
        ├── WebView2 TIDAK ada (Win10 bersih)
        │       └── Jalankan NSIS Engine mode Native UI secara langsung
        │           (MUI2 + unduh WebView2 Bootstrapper untuk aplikasi utama)
        │
        └── WebView2 TERSEDIA (Win11 & Win10 terbaru)
                └── Buka WebView2 UI Offline (jettkit-hybrid-poc.html, CSP ketat, 0 remote URL)
                        │
                        ├─ Pilih lokasi:
                        │   • Per-user  (%LOCALAPPDATA%\Programs\JettKit) → tanpa UAC
                        │   • Per-machine (C:\Program Files\JettKit)      → UAC hanya pada NSIS Engine
                        │
                        └─ Jalankan NSIS Engine:
                            JettKit_1.0.0_x64-setup.exe /S /DESKTOP=1 /STARTMENU=1 /PROGRESS_FILE="%TEMP%\jk-prog.json" /D=<TargetDir>
                            (Hybrid UI membaca progress nyata dari jk-prog.json hingga 100%)
```

## File dalam PoC Ini

1. **`jettkit-hybrid-poc.html`**: UI offline berbasis `JettKit-Setup.html` dengan CSP ketat (`default-src 'none'`), pemisahan mode per-user vs per-machine (indikator UAC), validasi path Windows, dan kontrak bridge `window.chrome.webview.postMessage` (otomatis jatuh ke mode pratinjau simulasi berlabel jelas saat dibuka di browser biasa).
2. **`jettkit-engine-hook.nsi`**: Contoh hook NSIS Engine yang menulis milestone progress aktual (`progress.json`) saat dijalankan dalam mode `/S` oleh Hybrid UI, sambil tetap menjaga keamanan data pengguna saat upgrade/uninstall.
3. **`check-webview2-fallback.ps1`**: Skrip verifikasi nyata di Windows untuk menguji deteksi registry WebView2 Runtime, jalur keputusan Hybrid vs NSIS Fallback, serta audit bebas konten remote pada `jettkit-hybrid-poc.html`.
