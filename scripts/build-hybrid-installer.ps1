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
  $licensePath = Join-Path $root 'THIRD_PARTY_LICENSES.md'
  $gplLicensePath = Join-Path $root 'licenses\LICENSE.GPLv3'
  $engineExe = Join-Path $outDir 'JettKit-Engine.exe'
  $installerExe = Join-Path $outDir $installerFileName

  if (-not (Test-Path (Join-Path $releaseDir 'jettkit.exe'))) {
    throw "Release binary tidak ditemukan di $releaseDir\jettkit.exe."
  }
  if (-not (Test-Path $launcherExe)) {
    throw "Hybrid Launcher binary tidak ditemukan di $launcherExe."
  }
  if (-not (Test-Path $gplLicensePath)) {
    throw "File lisensi wajib tidak ditemukan di $gplLicensePath."
  }

  # 5a. Provenance & Pinned SHA-256 Gate for all bundled sidecars (fails on mismatch/missing)
  Write-Host "`nMenjalankan Provenance & SHA-256 Sidecar Gate (FFmpeg profile: $FfmpegProfile)..."
  $securityVerifyScript = Join-Path $PSScriptRoot 'security-verify.ps1'
  & powershell -ExecutionPolicy Bypass -File $securityVerifyScript -SidecarDir $sidecarDir -FfmpegProfile $FfmpegProfile -RequireSidecars -SkipNpmAudit -SkipCargoAudit -SkipDefender
  if ($LASTEXITCODE -ne 0) { throw "Sidecar provenance & SHA-256 verification gate GAGAL." }

  # 5b. Optional Authenticode signing of jettkit.exe prior to NSIS packaging (safe no-op if unsigned)
  $signScript = Join-Path $PSScriptRoot 'sign-artifact.ps1'
  if (Test-Path $signScript) {
    & powershell -ExecutionPolicy Bypass -File $signScript -Path (Join-Path $releaseDir 'jettkit.exe')
    if ($LASTEXITCODE -ne 0) { throw "Authenticode signing untuk jettkit.exe gagal." }
  }

  Write-Host "Mengompilasi NSIS Engine: $engineExe (v$appVersion / $winNumericVersion) ..."
  & $makensisPath `
    "/DAPP_VERSION=$appVersion" `
    "/DWIN_NUMERIC_VERSION=$winNumericVersion" `
    "/DOUT_FILE=$engineExe" `
    "/DSOURCE_DIR=$releaseDir" `
    "/DSIDECAR_DIR=$sidecarDir" `
    "/DICON_PATH=$iconIco" `
    "/DLICENSE_PATH=$licensePath" `
    "/DGPL_LICENSE_PATH=$gplLicensePath" `
    $nsiScript
  if ($LASTEXITCODE -ne 0) { throw "makensis gagal dengan exit code $LASTEXITCODE." }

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
  & powershell -ExecutionPolicy Bypass -File $securityVerifyScript -SidecarDir $sidecarDir -FfmpegProfile $FfmpegProfile -ScanTargets @($installerExe) -SkipNpmAudit -SkipCargoAudit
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
