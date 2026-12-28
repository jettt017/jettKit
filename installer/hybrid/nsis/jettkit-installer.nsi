; JettKit v1.0 Production NSIS Engine Script (D009 Hybrid + Native Fallback)
;
; Dual-mode operation:
; 1. Hybrid Mode (called by unelevated WebView2 launcher):
;    JettKit-Engine.exe /S /DESKTOP=1 /STARTMENU=1 /PROGRESS_FILE="C:\...\progress.json" /D=D:\Apps\JettKit
;    - Writes real atomic progress milestones to PROGRESS_FILE.
; 2. Native NSIS Fallback Mode (when WebView2 Runtime is unavailable):
;    JettKit-Engine.exe
;    - Shows native 4-step MUI2 + nsDialogs wizard with official icon.ico.
;
; User Data Protection:
; - Upgrade & Uninstall NEVER touch %APPDATA%\com.jettt.jettkit (jettkit.db) or user output folders.

Unicode true
!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"
!include "nsDialogs.nsh"

!ifndef APP_VERSION
  !define APP_VERSION "1.0.0-rc.4"
!endif
!ifndef WIN_NUMERIC_VERSION
  !define WIN_NUMERIC_VERSION "1.0.0.4"
!endif
!ifndef OUT_FILE
  !define OUT_FILE "..\dist\JettKit-Setup-${APP_VERSION}-x64.exe"
!endif
!ifndef SOURCE_DIR
  !define SOURCE_DIR "..\..\..\src-tauri\target\release"
!endif
!ifndef SIDECAR_DIR
  !define SIDECAR_DIR "..\..\..\src-tauri\resources\sidecars"
!endif
!ifndef ICON_PATH
  !define ICON_PATH "..\..\..\src-tauri\icons\icon.ico"
!endif
!ifndef ROOT_LICENSE_PATH
  !define ROOT_LICENSE_PATH "..\..\..\LICENSE"
!endif
!ifndef NOTICE_PATH
  !define NOTICE_PATH "..\..\..\NOTICE"
!endif
!ifndef LICENSE_PATH
  !define LICENSE_PATH "..\..\..\THIRD_PARTY_LICENSES.md"
!endif
!ifndef STAGED_LICENSES_DIR
  !define STAGED_LICENSES_DIR "..\..\..\licenses"
!endif
!ifndef FFMPEG_PROFILE
  !define FFMPEG_PROFILE "custom-minimal"
!endif

VIProductVersion "${WIN_NUMERIC_VERSION}"
VIAddVersionKey "ProductName" "JettKit"
VIAddVersionKey "ProductVersion" "${APP_VERSION}"
VIAddVersionKey "FileVersion" "${WIN_NUMERIC_VERSION}"
VIAddVersionKey "CompanyName" "Gani Abi Saputra Van Sigu (Jettt)"
VIAddVersionKey "FileDescription" "JettKit Setup Engine"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 JettKit"

Name "JettKit ${APP_VERSION}"
OutFile "${OUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\JettKit"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define MUI_ICON "${ICON_PATH}"
!define MUI_UNICON "${ICON_PATH}"
!define MUI_ABORTWARNING

Var ProgressFile
Var CreateDesktop
Var CreateStartMenu
Var ChkDesktopHwnd
Var ChkStartMenuHwnd

!macro WRITE_PROGRESS PERCENT STAGE
  ${If} $ProgressFile != ""
    FileOpen $0 $ProgressFile w
    ${If} $0 != ""
      FileWrite $0 '{"percent":${PERCENT},"stage":"${STAGE}"}'
      FileClose $0
    ${EndIf}
  ${EndIf}
!macroend

Function .onInit
  StrCpy $CreateDesktop "1"
  StrCpy $CreateStartMenu "1"
  StrCpy $ProgressFile ""

  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/PROGRESS_FILE=" $ProgressFile
  IfErrors 0 +2
    StrCpy $ProgressFile ""

  ClearErrors
  ${GetOptions} $R0 "/DESKTOP=" $R1
  IfErrors +2 0
    StrCpy $CreateDesktop $R1

  ClearErrors
  ${GetOptions} $R0 "/STARTMENU=" $R2
  IfErrors +2 0
    StrCpy $CreateStartMenu $R2
FunctionEnd

; Native Fallback Pages (skipped automatically in /S Hybrid Mode)
!insertmacro MUI_PAGE_WELCOME
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE DirectoryPageLeave
!insertmacro MUI_PAGE_DIRECTORY
Page custom ShortcutsPageCreate ShortcutsPageLeave
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\jettkit.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch JettKit after setup"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function DirectoryPageLeave
  ; Validate write permission before installation begins in Native Fallback mode
  CreateDirectory "$INSTDIR"
  ClearErrors
  FileOpen $0 "$INSTDIR\.jettkit-write-test.tmp" w
  IfErrors 0 +4
    MessageBox MB_ICONSTOP|MB_OK "Cannot write to '$INSTDIR'.$\r$\n$\r$\nPlease choose a writable folder (such as $LOCALAPPDATA\Programs\JettKit) or run JettKit Setup as Administrator."
    Abort
  FileClose $0
  Delete "$INSTDIR\.jettkit-write-test.tmp"
FunctionEnd

Function ShortcutsPageCreate
  !insertmacro MUI_HEADER_TEXT "Choose your setup" "Select shortcuts for JettKit."
  nsDialogs::Create 1018
  Pop $0
  ${If} $0 == error
    Abort
  ${EndIf}

  ${NSD_CreateCheckbox} 0 12u 100% 14u "Create a desktop shortcut"
  Pop $ChkDesktopHwnd
  ${If} $CreateDesktop == "1"
    ${NSD_Check} $ChkDesktopHwnd
  ${EndIf}

  ${NSD_CreateCheckbox} 0 32u 100% 14u "Add to Start menu"
  Pop $ChkStartMenuHwnd
  ${If} $CreateStartMenu == "1"
    ${NSD_Check} $ChkStartMenuHwnd
  ${EndIf}

  nsDialogs::Show
FunctionEnd

Function ShortcutsPageLeave
  ${NSD_GetState} $ChkDesktopHwnd $0
  ${If} $0 == ${BST_CHECKED}
    StrCpy $CreateDesktop "1"
  ${Else}
    StrCpy $CreateDesktop "0"
  ${EndIf}

  ${NSD_GetState} $ChkStartMenuHwnd $0
  ${If} $0 == ${BST_CHECKED}
    StrCpy $CreateStartMenu "1"
  ${Else}
    StrCpy $CreateStartMenu "0"
  ${EndIf}
FunctionEnd

Section "Install"
  !insertmacro WRITE_PROGRESS 10 "Preparing files…"
  SetOutPath "$INSTDIR"
  File "${SOURCE_DIR}\jettkit.exe"
  File "${ROOT_LICENSE_PATH}"
  File "${NOTICE_PATH}"
  File "${LICENSE_PATH}"
  ; Clean stale bundled licenses and sidecars on upgrade (prevents leftover legacy BtbN DLLs)
  RMDir /r "$INSTDIR\licenses"
  SetOutPath "$INSTDIR\licenses"
  File "${STAGED_LICENSES_DIR}\*.*"

  !insertmacro WRITE_PROGRESS 45 "Installing media tools…"
  RMDir /r "$INSTDIR\bin"
  SetOutPath "$INSTDIR\bin"
  File "${SIDECAR_DIR}\ffmpeg.exe"
  File "${SIDECAR_DIR}\ffprobe.exe"
  File /nonfatal "${SIDECAR_DIR}\*.dll"
  File "${SIDECAR_DIR}\yt-dlp.exe"

  !insertmacro WRITE_PROGRESS 75 "Setting up PDF Studio…"
  File "${SIDECAR_DIR}\pdfium.dll"
  File /nonfatal "${SIDECAR_DIR}\SHA256SUMS.txt"

  !insertmacro WRITE_PROGRESS 88 "Creating shortcuts…"
  ${If} $CreateDesktop == "1"
    CreateShortCut "$DESKTOP\JettKit.lnk" "$INSTDIR\jettkit.exe" "" "$INSTDIR\jettkit.exe" 0
  ${EndIf}
  ${If} $CreateStartMenu == "1"
    CreateDirectory "$SMPROGRAMS\JettKit"
    CreateShortCut "$SMPROGRAMS\JettKit\JettKit.lnk" "$INSTDIR\jettkit.exe" "" "$INSTDIR\jettkit.exe" 0
    CreateShortCut "$SMPROGRAMS\JettKit\Uninstall JettKit.lnk" "$INSTDIR\Uninstall.exe"
  ${EndIf}

  !insertmacro WRITE_PROGRESS 95 "Finishing setup…"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ; Register Add/Remove Programs (HKCU for per-user, HKLM when elevated)
  WriteRegStr SHCTX "Software\Microsoft\Windows\CurrentVersion\Uninstall\JettKit" "DisplayName" "JettKit"
  WriteRegStr SHCTX "Software\Microsoft\Windows\CurrentVersion\Uninstall\JettKit" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr SHCTX "Software\Microsoft\Windows\CurrentVersion\Uninstall\JettKit" "Publisher" "Gani Abi Saputra Van Sigu (Jettt)"
  WriteRegStr SHCTX "Software\Microsoft\Windows\CurrentVersion\Uninstall\JettKit" "InstallLocation" "$INSTDIR"
  WriteRegStr SHCTX "Software\Microsoft\Windows\CurrentVersion\Uninstall\JettKit" "DisplayIcon" "$INSTDIR\jettkit.exe,0"
  WriteRegStr SHCTX "Software\Microsoft\Windows\CurrentVersion\Uninstall\JettKit" "UninstallString" '"$INSTDIR\Uninstall.exe"'

  !insertmacro WRITE_PROGRESS 100 "Completed"
SectionEnd

Section "Uninstall"
  ; Strictly remove ONLY installed application & sidecar files.
  ; NEVER remove %APPDATA%\com.jettt.jettkit (jettkit.db) or user output folders.
  Delete "$DESKTOP\JettKit.lnk"
  Delete "$SMPROGRAMS\JettKit\JettKit.lnk"
  Delete "$SMPROGRAMS\JettKit\Uninstall JettKit.lnk"
  RMDir "$SMPROGRAMS\JettKit"

  RMDir /r "$INSTDIR\bin"
  RMDir /r "$INSTDIR\licenses"
  Delete "$INSTDIR\jettkit.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\NOTICE"
  Delete "$INSTDIR\THIRD_PARTY_LICENSES.md"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  DeleteRegKey SHCTX "Software\Microsoft\Windows\CurrentVersion\Uninstall\JettKit"
SectionEnd
