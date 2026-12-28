<#
.SYNOPSIS
  Skrip build & audit Production Hybrid Installer JettKit v1.0 (D009 Pendekatan 3):
  - Meng-embed aset resmi (installer/assets/icon.png & installer/assets/welcome.webp) ke UI offline standalone
  - Memverifikasi CSP ketat, 0 URL remote, 0 placeholder JK, dan 0 simulated progress timer
  - Membangun frontend (npm run build) & jettkit.exe release dengan --features custom-protocol (100% offline bundle dist/)
  - Menguji & membangun Rust Hybrid Launcher (installer/hybrid/launcher) dengan WebView2 UI + UAC elevation + NSIS fallback
  - Mengompilasi NSIS Engine (JettKit-Engine.exe) & menggabungkan ke single-file JettKit-Setup-1.0.0-x64.exe + payload.sha256
#>

param(
  [ValidateSet('custom-minimal', 'btbn')]
  [string]$FfmpegProfile = 'custom-minimal',
  [ValidateSet('custom-minimal', 'upstream')]
  [string]$YtDlpProfile = 'custom-minimal',
  [switch]$SkipAppBuild,
  [switch]$SkipRustBuild,
  [switch]$UiOnly
)

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$uiSrc = Join-Path $root 'installer\hybrid\ui\index.html'
$iconPng = Join-Path $root 'installer\assets\icon.png'
$welcomeWebp = Join-Path $root 'installer\assets\welcome.webp'
$iconIco = Join-Path $root 'src-tauri\icons\icon.ico'
$outDir = Join-Path $root 'installer\hybrid\dist'

foreach ($req in @($uiSrc, $iconPng, $welcomeWebp, $iconIco)) {
  if (-not (Test-Path $req)) { throw "Aset wajib tidak ditemukan: $req" }
}

function Get-FileSha256Hex([string]$Path) {
  $sha256 = [System.Security.Cryptography.SHA256]::Create()
  $fs = [System.IO.File]::OpenRead($Path)
  try {
    $hashBytes = $sha256.ComputeHash($fs)
  } finally {
    $fs.Dispose()
    $sha256.Dispose()
  }
  return ([BitConverter]::ToString($hashBytes)).Replace('-', '').ToLowerInvariant()
}

function Read-Int32BE([byte[]]$buf, [int]$offset) {
  return ([int]$buf[$offset] -shl 24) -bor ([int]$buf[$offset + 1] -shl 16) -bor ([int]$buf[$offset + 2] -shl 8) -bor ([int]$buf[$offset + 3])
}

function Extract-PyInstallerEntry([string]$ExePath, [string]$EntryName, [string]$OutFile) {
  $data = [System.IO.File]::ReadAllBytes($ExePath)
  $magic = [byte[]](0x4d, 0x45, 0x49, 0x0c, 0x0b, 0x0a, 0x0b, 0x0e)
  $idx = -1
  for ($i = $data.Length - 88; $i -ge 0; $i--) {
    $match = $true
    for ($j = 0; $j -lt 8; $j++) {
      if ($data[$i + $j] -ne $magic[$j]) { $match = $false; break }
    }
    if ($match) { $idx = $i; break }
  }
  if ($idx -lt 0) { return $false }

  $pkgLen = Read-Int32BE $data ($idx + 8)
  $tocOffset = Read-Int32BE $data ($idx + 12)
  $tocLen = Read-Int32BE $data ($idx + 16)
  $overlayPos = $idx + 88 - $pkgLen
  $tocStart = $overlayPos + $tocOffset
  $tocEnd = $tocStart + $tocLen

  $pos = $tocStart
  while ($pos -lt $tocEnd) {
    $entrySize = Read-Int32BE $data $pos
    $dpos = Read-Int32BE $data ($pos + 4)
    $dlen = Read-Int32BE $data ($pos + 8)
    $cflag = $data[$pos + 16]
    $name = [System.Text.Encoding]::UTF8.GetString($data, $pos + 18, $entrySize - 18).TrimEnd([char]0)
    if ($name -eq $EntryName) {
      $rawStart = $overlayPos + $dpos
      if ($cflag -ne 0) {
        $ms = New-Object System.IO.MemoryStream($data, ($rawStart + 2), ($dlen - 2))
        $ds = New-Object System.IO.Compression.DeflateStream($ms, [System.IO.Compression.CompressionMode]::Decompress)
        $outMs = New-Object System.IO.MemoryStream
        try {
          $ds.CopyTo($outMs)
          [System.IO.File]::WriteAllBytes($OutFile, $outMs.ToArray())
        } finally {
          $outMs.Dispose(); $ds.Dispose(); $ms.Dispose()
        }
      } else {
        $slice = New-Object byte[] $dlen
        [Array]::Copy($data, $rawStart, $slice, 0, $dlen)
        [System.IO.File]::WriteAllBytes($OutFile, $slice)
      }
      return $true
    }
    $pos += $entrySize
  }
  return $false
}

Write-Host "=== JettKit Production Hybrid Installer Build & Security Audit ==="

# 0. Automated Single Source of Truth Version Consistency Check
$checkVersionScript = Join-Path $PSScriptRoot 'check-version.ps1'
& powershell -ExecutionPolicy Bypass -File $checkVersionScript
if ($LASTEXITCODE -ne 0) { throw "Version consistency check gagal." }

$versionJson = Get-Content (Join-Path $root 'version.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$appVersion = [string]$versionJson.semver
$winNumericVersion = [string]$versionJson.windowsNumeric
$installerFileName = "JettKit-Setup-$appVersion-x64.exe"

# 1. Embed official assets into standalone offline HTML (zero external files/URLs)
New-Item -ItemType Directory -Path $outDir -Force | Out-Null
$iconB64 = [Convert]::ToBase64String([System.IO.File]::ReadAllBytes($iconPng))
$welcomeB64 = [Convert]::ToBase64String([System.IO.File]::ReadAllBytes($welcomeWebp))

$html = Get-Content -Path $uiSrc -Raw -Encoding UTF8
$html = $html.Replace('../../assets/icon.png', "data:image/png;base64,$iconB64")
$html = $html.Replace('../../assets/welcome.webp', "data:image/webp;base64,$welcomeB64")

$standaloneHtml = Join-Path $outDir 'jettkit-setup-offline.html'
[System.IO.File]::WriteAllText($standaloneHtml, $html, [System.Text.UTF8Encoding]::new($false))

# 2. Automated Security & Visual Fidelity Audit
$hasRemoteUrl = $html -match 'https?://'
$hasStrictCsp = $html -match "default-src 'none'"
$hasSimTimer = $html -match 'setInterval\s*\('
$hasJkPlaceholder = $html -match '>JK<'

if ($hasRemoteUrl) { throw "[AUDIT GAGAL] Ditemukan URL remote (http/https) di UI offline!" }
if (-not $hasStrictCsp) { throw "[AUDIT GAGAL] CSP ketat default-src 'none' tidak ditemukan!" }
if ($hasSimTimer) { throw "[AUDIT GAGAL] Ditemukan simulated progress timer (setInterval) di UI produksi!" }
if ($hasJkPlaceholder) { throw "[AUDIT GAGAL] Masih ditemukan placeholder JK!" }

Write-Host "  [OK] Offline UI standalone dibuat: $standaloneHtml ($([math]::Round((Get-Item $standaloneHtml).Length / 1KB, 1)) KB)"
Write-Host "  [OK] Security Audit: 0 URL remote, CSP ketat aktif, 0 simulated timer, aset resmi tersemat."

if ($UiOnly) {
  Write-Host "`n[OK] Mode -UiOnly selesai."
  exit 0
}

# 3. Build frontend dist/ and jettkit.exe release WITH custom-protocol (100% offline bundle, NO localhost:1420)
if (-not $SkipAppBuild) {
  Write-Host "`nMembangun frontend produksi (npm run build)..."
  Push-Location $root
  try {
    npm run build
    if ($LASTEXITCODE -ne 0) { throw "npm run build gagal." }
  } finally {
    Pop-Location
  }

  $appManifest = Join-Path $root 'src-tauri\Cargo.toml'
  Write-Host "`nMembangun jettkit.exe release dengan --features custom-protocol..."
  cargo build --manifest-path $appManifest --release --features custom-protocol
  if ($LASTEXITCODE -ne 0) { throw "cargo build --release --features custom-protocol gagal." }
  Write-Host "  [OK] jettkit.exe release (custom-protocol / offline dist/) selesai."
}

# 4. Build & Test Rust Hybrid Launcher (embeds jettkit-setup-offline.html)
$launcherManifest = Join-Path $root 'installer\hybrid\launcher\Cargo.toml'
$launcherExe = Join-Path $root 'installer\hybrid\launcher\target\release\jettkit-setup-launcher.exe'
if (-not $SkipRustBuild) {
  Write-Host "`nMenjalankan unit test Rust Hybrid Launcher..."
  cargo test --manifest-path $launcherManifest
  if ($LASTEXITCODE -ne 0) { throw "cargo test pada jettkit-setup-launcher gagal." }
  Write-Host "  [OK] Semua unit test jettkit-setup-launcher lulus."

  Write-Host "`nMembangun Rust Hybrid Launcher release..."
  cargo build --manifest-path $launcherManifest --release
  if ($LASTEXITCODE -ne 0) { throw "cargo build --release pada jettkit-setup-launcher gagal." }
  Write-Host "  [OK] jettkit-setup-launcher.exe selesai ($([math]::Round((Get-Item $launcherExe).Length / 1MB, 2)) MiB)."
}

# 5. Check NSIS makensis availability, compile JettKit-Engine.exe & bundle into single-file JettKit-Setup-1.0.0-x64.exe
$makensisCmd = Get-Command makensis -ErrorAction SilentlyContinue
$makensisPath = $null
if ($makensisCmd) {
  $makensisPath = $makensisCmd.Source
} elseif (Test-Path 'D:\tools\nsis\makensis.exe') {
  $makensisPath = 'D:\tools\nsis\makensis.exe'
} elseif (Test-Path 'C:\Program Files (x86)\NSIS\makensis.exe') {
  $makensisPath = 'C:\Program Files (x86)\NSIS\makensis.exe'
}

if ($makensisPath) {
  Write-Host "`n  [OK] makensis ditemukan: $makensisPath"
  $nsiScript = Join-Path $root 'installer\hybrid\nsis\jettkit-installer.nsi'
  $releaseDir = Join-Path $root 'src-tauri\target\release'
  $sidecarDir = Join-Path $root 'src-tauri\resources\sidecars'
  $rootLicensePath = Join-Path $root 'LICENSE'
  $noticePath = Join-Path $root 'NOTICE'
  $licensePath = Join-Path $root 'THIRD_PARTY_LICENSES.md'
  $licensesRepoDir = Join-Path $root 'licenses'
  $gplLicensePath = Join-Path $licensesRepoDir 'LICENSE.GPLv3'
  $stagedLicensesDir = Join-Path $outDir 'staged-licenses'
  $engineExe = Join-Path $outDir 'JettKit-Engine.exe'
  $installerExe = Join-Path $outDir $installerFileName

  if (-not (Test-Path (Join-Path $releaseDir 'jettkit.exe'))) {
    throw "Release binary tidak ditemukan di $releaseDir\jettkit.exe."
  }
  if (-not (Test-Path $launcherExe)) {
    throw "Hybrid Launcher binary tidak ditemukan di $launcherExe."
  }
  foreach ($reqLic in @($rootLicensePath, $noticePath, $licensePath, $gplLicensePath)) {
    if (-not (Test-Path $reqLic)) {
      throw "File lisensi/notice wajib tidak ditemukan di $reqLic."
    }
  }

  # 5a. Provenance & Pinned SHA-256 Gate for all bundled sidecars (fails on mismatch/missing)
  Write-Host "`nMenjalankan Provenance & SHA-256 Sidecar Gate (FFmpeg: $FfmpegProfile | yt-dlp: $YtDlpProfile)..."
  $securityVerifyScript = Join-Path $PSScriptRoot 'security-verify.ps1'
  & powershell -ExecutionPolicy Bypass -File $securityVerifyScript -SidecarDir $sidecarDir -FfmpegProfile $FfmpegProfile -YtDlpProfile $YtDlpProfile -RequireSidecars -SkipNpmAudit -SkipCargoAudit -SkipDefender
  if ($LASTEXITCODE -ne 0) { throw "Sidecar provenance & SHA-256 verification gate GAGAL." }

  # 5b. Optional Authenticode signing of jettkit.exe prior to NSIS packaging (safe no-op if unsigned)
  $signScript = Join-Path $PSScriptRoot 'sign-artifact.ps1'
  if (Test-Path $signScript) {
    & powershell -ExecutionPolicy Bypass -File $signScript -Path (Join-Path $releaseDir 'jettkit.exe')
    if ($LASTEXITCODE -ne 0) { throw "Authenticode signing untuk jettkit.exe gagal." }
  }

  # 5b-2. Stage profile-accurate licenses/ directory for NSIS packaging
  if (Test-Path $stagedLicensesDir) { Remove-Item $stagedLicensesDir -Recurse -Force }
  New-Item -ItemType Directory -Path $stagedLicensesDir -Force | Out-Null
  foreach ($f in (Get-ChildItem $licensesRepoDir -File)) {
    if ($FfmpegProfile -eq 'btbn' -and $f.Name -in @('LICENSE.GCC-EXCEPTION-3.1.txt', 'LICENSE.MINGW-W64-WINPTHREADS.txt')) {
      continue
    }
    Copy-Item $f.FullName (Join-Path $stagedLicensesDir $f.Name) -Force
  }
  $ytdlpExePath = Join-Path $sidecarDir 'yt-dlp.exe'
  if (Test-Path $ytdlpExePath) {
    $ytdlpTplOut = Join-Path $stagedLicensesDir 'yt-dlp-THIRD_PARTY_LICENSES.txt'
    $extracted = Extract-PyInstallerEntry $ytdlpExePath 'THIRD_PARTY_LICENSES.txt' $ytdlpTplOut
    if (-not $extracted) {
      throw "Gagal mengekstrak THIRD_PARTY_LICENSES.txt dari $ytdlpExePath."
    }
    Write-Host "  [OK] Staged yt-dlp internal THIRD_PARTY_LICENSES.txt ($((Get-Item $ytdlpTplOut).Length) B)"
  }
  $ytDlpNoticeLine = if ($YtDlpProfile -eq 'custom-minimal') {
    "yt-dlp         : custom-minimal 2026.12.12 (JettKit CI Run 52242861600, Python 3.13.17 + OpenSSL 3.5.9 Apache-2.0, no mutagen/curl_cffi, byte-for-byte reproducible; see yt-dlp-THIRD_PARTY_LICENSES.txt, NOTICE, and THIRD_PARTY_LICENSES.md)"
  } else {
    "yt-dlp         : upstream 2026.08.19 legacy rollback PyInstaller composite executable (see yt-dlp-THIRD_PARTY_LICENSES.txt, NOTICE, and THIRD_PARTY_LICENSES.md)"
  }
  $profileSummary = if ($FfmpegProfile -eq 'custom-minimal') {
@"
JettKit Bundled Sidecar Profile Notice
======================================
App Version    : $appVersion
FFmpeg Profile : custom-minimal (JettKit Custom Minimal FFmpeg 7.1.3 win64-gpl-shared)
FFmpeg License : GNU GPL v3.0 (GPL-3.0-only)
MinGW Runtime  : libgcc_s_seh-1.dll & libstdc++-6.dll (GPL-3.0-or-later WITH GCC-exception-3.1),
                 libwinpthread-1.dll (MIT AND BSD-3-Clause-Clear)
FFmpeg CS Gate : COMPLIANT_COMPLETE (13/13 pinned codec/header sources from build Run 52218307406)
PDFium         : chromium/8230 (Apache-2.0 AND BSD-3-Clause)
$ytDlpNoticeLine
"@
  } else {
@"
JettKit Bundled Sidecar Profile Notice
======================================
App Version    : $appVersion
FFmpeg Profile : btbn (Legacy Rollback — BtbN win64-gpl-shared N-130772-g8f210b5753-20261225)
FFmpeg License : GNU GPL v3.0 (GPL-3.0-only)
FFmpeg CS Gate : BLOCKED_FOR_PUBLIC_GPLV3_DISTRIBUTION (Internal rollback only; ~70 static libs)
PDFium         : chromium/8230 (Apache-2.0 AND BSD-3-Clause)
$ytDlpNoticeLine
"@
  }
  [System.IO.File]::WriteAllText((Join-Path $stagedLicensesDir 'BUNDLED_PROFILE_NOTICE.txt'), $profileSummary, [System.Text.UTF8Encoding]::new($false))
  Write-Host "  [OK] Staged $((Get-ChildItem $stagedLicensesDir -File).Count) license/notice files for profile '$FfmpegProfile'."

  Write-Host "Mengompilasi NSIS Engine: $engineExe (v$appVersion / $winNumericVersion, profile=$FfmpegProfile) ..."
  & $makensisPath `
    "/DAPP_VERSION=$appVersion" `
    "/DWIN_NUMERIC_VERSION=$winNumericVersion" `
    "/DOUT_FILE=$engineExe" `
    "/DSOURCE_DIR=$releaseDir" `
    "/DSIDECAR_DIR=$sidecarDir" `
    "/DICON_PATH=$iconIco" `
    "/DROOT_LICENSE_PATH=$rootLicensePath" `
    "/DNOTICE_PATH=$noticePath" `
    "/DLICENSE_PATH=$licensePath" `
    "/DSTAGED_LICENSES_DIR=$stagedLicensesDir" `
    "/DFFMPEG_PROFILE=$FfmpegProfile" `
    $nsiScript
  if ($LASTEXITCODE -ne 0) { throw "makensis gagal dengan exit code $LASTEXITCODE." }
  Remove-Item $stagedLicensesDir -Recurse -Force -ErrorAction SilentlyContinue

  # Bundle single-file Hybrid Setup: [launcher.exe] + [engine.exe] + [8B len LE + 64B engine sha256 + 16B magic]
  Write-Host "Menggabungkan Hybrid WebView2 Launcher + NSIS Engine ke $installerExe ..."
  $engineSha = Get-FileSha256Hex $engineExe
  $engineLen = (Get-Item $engineExe).Length
  $lenBytes = [BitConverter]::GetBytes([UInt64]$engineLen)
  $shaBytes = [System.Text.Encoding]::ASCII.GetBytes($engineSha)
  $magicBytes = [System.Text.Encoding]::ASCII.GetBytes("JETTKIT_HYBRID1`0")

  $outStream = [System.IO.File]::Create($installerExe)
  try {
    foreach ($part in @($launcherExe, $engineExe)) {
      $inStream = [System.IO.File]::OpenRead($part)
      try { $inStream.CopyTo($outStream) } finally { $inStream.Dispose() }
    }
    $outStream.Write($lenBytes, 0, $lenBytes.Length)
    $outStream.Write($shaBytes, 0, $shaBytes.Length)
    $outStream.Write($magicBytes, 0, $magicBytes.Length)
  } finally {
    $outStream.Dispose()
  }

  # Remove intermediate engine binary so dist/ stays clean
  Remove-Item $engineExe -Force -ErrorAction SilentlyContinue

  # 5c. Optional Authenticode signing of final single-file installer (safe no-op if unsigned)
  if (Test-Path $signScript) {
    & powershell -ExecutionPolicy Bypass -File $signScript -Path $installerExe
    if ($LASTEXITCODE -ne 0) { throw "Authenticode signing untuk $installerFileName gagal." }
  }

  # 5d. Microsoft Defender scan gate on final installer (fails on any detected threat)
  Write-Host "`nMenjalankan Microsoft Defender scan pada $installerFileName..."
  & powershell -ExecutionPolicy Bypass -File $securityVerifyScript -SidecarDir $sidecarDir -FfmpegProfile $FfmpegProfile -YtDlpProfile $YtDlpProfile -ScanTargets @($installerExe) -SkipNpmAudit -SkipCargoAudit
  if ($LASTEXITCODE -ne 0) { throw "Microsoft Defender scan gate GAGAL untuk $installerFileName." }

  $hash = Get-FileSha256Hex $installerExe
  $shaFile = Join-Path $outDir 'payload.sha256'
  $installerShaFile = Join-Path $outDir "$installerFileName.sha256"
  [System.IO.File]::WriteAllText($shaFile, "$hash  $installerFileName`n", [System.Text.UTF8Encoding]::new($false))
  [System.IO.File]::WriteAllText($installerShaFile, "$hash  $installerFileName`n", [System.Text.UTF8Encoding]::new($false))
  $sizeMb = [math]::Round((Get-Item $installerExe).Length / 1MB, 2)
  Write-Host "  [OK] Single-file Hybrid Installer selesai: $installerExe ($sizeMb MiB)"
  Write-Host "  [OK] Engine SHA-256 (tertanam): $engineSha"
  Write-Host "  [OK] Installer SHA-256: $hash"
} else {
  Write-Warning "makensis (NSIS) belum terpasang di PATH atau D:\tools\nsis. Skrip NSIS siap di installer/hybrid/nsis/jettkit-installer.nsi untuk tahap kompilasi .exe."
}

Write-Host "`n[OK] Build & audit Production Hybrid Installer selesai."
