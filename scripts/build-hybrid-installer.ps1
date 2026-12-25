<#
.SYNOPSIS
  Skrip build & audit Production Hybrid Installer JettKit v1.0 (D009 Pendekatan 3):
  - Meng-embed aset resmi (installer/assets/icon.png & installer/assets/welcome.webp) ke UI offline standalone
  - Memverifikasi CSP ketat, 0 URL remote, 0 placeholder JK, dan 0 simulated progress timer
  - Menguji & membangun Rust Hybrid Launcher (installer/hybrid/launcher)
  - Jika makensis tersedia, mengompilasi NSIS Engine + menghasilkan payload.sha256
#>

param(
  [switch]$SkipRustBuild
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

Write-Host "=== JettKit Production Hybrid Installer Build & Security Audit ==="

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

# 3. Build & Test Rust Hybrid Launcher
if (-not $SkipRustBuild) {
  $launcherManifest = Join-Path $root 'installer\hybrid\launcher\Cargo.toml'
  Write-Host "`nMenjalankan unit test Rust Hybrid Launcher..."
  cargo test --manifest-path $launcherManifest
  if ($LASTEXITCODE -ne 0) { throw "cargo test pada jettkit-setup-launcher gagal." }
  Write-Host "  [OK] Semua unit test jettkit-setup-launcher lulus."
}

# 4. Check NSIS makensis availability & compile JettKit-Setup-1.0.0-x64.exe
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
  $licensePath = Join-Path $root 'docs\THIRD_PARTY_LICENSES.md'
  $installerExe = Join-Path $outDir 'JettKit-Setup-1.0.0-x64.exe'

  if (-not (Test-Path (Join-Path $releaseDir 'jettkit.exe'))) {
    throw "Release binary tidak ditemukan di $releaseDir\jettkit.exe. Jalankan cargo build --release terlebih dahulu."
  }

  Write-Host "Mengompilasi installer NSIS: $installerExe ..."
  & $makensisPath `
    "/DAPP_VERSION=1.0.0" `
    "/DOUT_FILE=$installerExe" `
    "/DSOURCE_DIR=$releaseDir" `
    "/DSIDECAR_DIR=$sidecarDir" `
    "/DICON_PATH=$iconIco" `
    "/DLICENSE_PATH=$licensePath" `
    $nsiScript
  if ($LASTEXITCODE -ne 0) { throw "makensis gagal dengan exit code $LASTEXITCODE." }

  $sha256 = [System.Security.Cryptography.SHA256]::Create()
  $fs = [System.IO.File]::OpenRead($installerExe)
  try {
    $hashBytes = $sha256.ComputeHash($fs)
  } finally {
    $fs.Dispose()
    $sha256.Dispose()
  }
  $hash = ([BitConverter]::ToString($hashBytes)).Replace('-', '').ToLowerInvariant()
  $shaFile = Join-Path $outDir 'payload.sha256'
  [System.IO.File]::WriteAllText($shaFile, "$hash  JettKit-Setup-1.0.0-x64.exe`n", [System.Text.UTF8Encoding]::new($false))
  $sizeMb = [math]::Round((Get-Item $installerExe).Length / 1MB, 2)
  Write-Host "  [OK] Installer selesai: $installerExe ($sizeMb MiB)"
  Write-Host "  [OK] SHA-256: $hash"
} else {
  Write-Warning "makensis (NSIS) belum terpasang di PATH atau D:\tools\nsis. Skrip NSIS siap di installer/hybrid/nsis/jettkit-installer.nsi untuk tahap kompilasi .exe."
}

Write-Host "`n[OK] Build & audit Production Hybrid Installer selesai."
