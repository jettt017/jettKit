; JettKit Hybrid NSIS Engine Progress Hook (PoC - D009)
; Digunakan bersama template NSIS Tauri v2:
; - Saat dijalankan langsung (fallback bila WebView2 tidak ada), MUI2 native tampil normal.
; - Saat dijalankan oleh Hybrid WebView2 UI (/S /PROGRESS_FILE=...), hook ini menulis
;   status JSON aktual per tahap agar UI menampilkan progress nyata tanpa simulasi.

!include "FileFunc.nsh"

Var ProgressFile

!macro WRITE_PROGRESS PERCENT STAGE
  ${If} $ProgressFile != ""
    FileOpen $0 $ProgressFile w
    ${If} $0 != ""
      FileWrite $0 '{"percent":${PERCENT},"stage":"${STAGE}"}'
      FileClose $0
    ${EndIf}
  ${EndIf}
!macroend

Function InitHybridProgress
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/PROGRESS_FILE=" $ProgressFile
  IfErrors 0 +2
    StrCpy $ProgressFile ""
FunctionEnd

; Contoh pemanggilan di dalam Section utama NSIS:
;   !insertmacro WRITE_PROGRESS 15 "Preparing files..."
;   !insertmacro WRITE_PROGRESS 55 "Installing media tools..."
;   !insertmacro WRITE_PROGRESS 80 "Setting up PDF Studio..."
;   !insertmacro WRITE_PROGRESS 95 "Creating shortcuts..."
;   !insertmacro WRITE_PROGRESS 100 "Completed"
;
; Proteksi data pengguna saat uninstall:
;   Uninstall HANYA menghapus $INSTDIR (aplikasi + sidecar) dan shortcut.
;   Folder output pengguna serta %APPDATA%\com.jettt.jettkit (jettkit.db) TIDAK dihapus.
