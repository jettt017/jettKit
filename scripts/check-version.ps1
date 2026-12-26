<#
.SYNOPSIS
  Automated Single Source of Truth version consistency check for JettKit.
  Reads version.json at repo root and verifies all version targets match.
#>

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$versionJsonPath = Join-Path $root 'version.json'

if (-not (Test-Path $versionJsonPath)) {
  throw "Single source of truth tidak ditemukan: $versionJsonPath"
}

$ver = Get-Content -Path $versionJsonPath -Raw -Encoding UTF8 | ConvertFrom-Json
$semver = [string]$ver.semver
$winNumeric = [string]$ver.windowsNumeric

if ([string]::IsNullOrWhiteSpace($semver)) {
  throw "version.json: field 'semver' kosong."
}
if ($winNumeric -notmatch '^\d+\.\d+\.\d+\.\d+$') {
  throw "version.json: field 'windowsNumeric' harus berformat X.Y.Z.W (nilai saat ini: '$winNumeric')."
}

Write-Host "=== JettKit Version Consistency Check ==="
Write-Host "  Source of truth : version.json"
Write-Host "  SemVer          : $semver"
Write-Host "  Windows Numeric : $winNumeric"

$errors = New-Object System.Collections.Generic.List[string]

function Assert-Match([string]$Label, [string]$Actual, [string]$Expected) {
  if ($Actual -ne $Expected) {
    $errors.Add("[$Label] mismatch: ditemukan '$Actual', diharapkan '$Expected'")
    Write-Host "  [FAIL] $Label -> '$Actual' (expected '$Expected')" -ForegroundColor Red
  } else {
    Write-Host "  [OK]   $Label -> '$Actual'" -ForegroundColor Green
  }
}

# 1. package.json
$pkg = Get-Content (Join-Path $root 'package.json') -Raw -Encoding UTF8 | ConvertFrom-Json
Assert-Match 'package.json' ([string]$pkg.version) $semver

# 2. src-tauri/Cargo.toml
$tauriCargo = Get-Content (Join-Path $root 'src-tauri\Cargo.toml') -Raw -Encoding UTF8
if ($tauriCargo -match '(?m)^version\s*=\s*"([^"]+)"') {
  Assert-Match 'src-tauri/Cargo.toml' $Matches[1] $semver
} else {
  $errors.Add('[src-tauri/Cargo.toml] tidak menemukan field version')
}

# 3. src-tauri/tauri.conf.json
$tauriConf = Get-Content (Join-Path $root 'src-tauri\tauri.conf.json') -Raw -Encoding UTF8 | ConvertFrom-Json
Assert-Match 'src-tauri/tauri.conf.json' ([string]$tauriConf.version) $semver

# 4. installer/hybrid/launcher/Cargo.toml
$launcherCargo = Get-Content (Join-Path $root 'installer\hybrid\launcher\Cargo.toml') -Raw -Encoding UTF8
if ($launcherCargo -match '(?m)^version\s*=\s*"([^"]+)"') {
  Assert-Match 'installer/hybrid/launcher/Cargo.toml' $Matches[1] $semver
} else {
  $errors.Add('[installer/hybrid/launcher/Cargo.toml] tidak menemukan field version')
}

# 5. installer/hybrid/launcher/src/main.rs (must use env!("CARGO_PKG_VERSION"))
$launcherMain = Get-Content (Join-Path $root 'installer\hybrid\launcher\src\main.rs') -Raw -Encoding UTF8
if ($launcherMain -match 'pub const APP_VERSION:\s*&str\s*=\s*env!\("CARGO_PKG_VERSION"\);') {
  Write-Host "  [OK]   installer/hybrid/launcher/src/main.rs -> env!(`"CARGO_PKG_VERSION`")" -ForegroundColor Green
} else {
  $errors.Add('[installer/hybrid/launcher/src/main.rs] APP_VERSION harus menggunakan env!("CARGO_PKG_VERSION")')
  Write-Host "  [FAIL] installer/hybrid/launcher/src/main.rs -> APP_VERSION tidak menggunakan env!(`"CARGO_PKG_VERSION`")" -ForegroundColor Red
}

# 6. installer/hybrid/nsis/jettkit-installer.nsi
$nsi = Get-Content (Join-Path $root 'installer\hybrid\nsis\jettkit-installer.nsi') -Raw -Encoding UTF8
if ($nsi -match '!define\s+APP_VERSION\s+"([^"]+)"') {
  Assert-Match 'NSIS APP_VERSION' $Matches[1] $semver
} else {
  $errors.Add('[NSIS] tidak menemukan !define APP_VERSION')
}
if ($nsi -match '!define\s+WIN_NUMERIC_VERSION\s+"([^"]+)"') {
  Assert-Match 'NSIS WIN_NUMERIC_VERSION' $Matches[1] $winNumeric
} else {
  $errors.Add('[NSIS] tidak menemukan !define WIN_NUMERIC_VERSION')
}

# 7. installer/hybrid/ui/index.html
$uiHtml = Get-Content (Join-Path $root 'installer\hybrid\ui\index.html') -Raw -Encoding UTF8
if ($uiHtml -match "version:\s*'([^']+)'") {
  Assert-Match 'installer/hybrid/ui/index.html (state.version)' $Matches[1] $semver
} else {
  $errors.Add('[installer/hybrid/ui/index.html] tidak menemukan state.version')
}
if ($uiHtml -match 'id="footerMeta">Version\s+([^\s<]+)') {
  Assert-Match 'installer/hybrid/ui/index.html (footerMeta)' $Matches[1] $semver
} else {
  $errors.Add('[installer/hybrid/ui/index.html] tidak menemukan footerMeta version')
}

if ($errors.Count -gt 0) {
  Write-Error ("Version consistency check GAGAL ($($errors.Count) masalah):`n - " + ($errors -join "`n - "))
  exit 1
}

Write-Host "`n[OK] Semua target versi konsisten dengan version.json ($semver / $winNumeric)." -ForegroundColor Green
