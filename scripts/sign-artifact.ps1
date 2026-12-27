<#
.SYNOPSIS
  Optional Authenticode Code Signing pipeline for JettKit Windows binaries & installers.
  - Zero credentials stored in repository; reads all secrets from environment variables.
  - Safe no-op (exit 0, leaves artifact unsigned) when no signing credentials are configured,
    unless -RequireSigning is explicitly specified.
  - Designed for future EV/OV Authenticode certificates and SignPath Foundation CI integration.

.DESCRIPTION
  Supported signing modes (evaluated in order):
    1. SignPath CI external mode:
       When SIGNPATH_EXTERNAL_SIGNING=true is set (e.g. GitHub Actions workflow using
       signpath/github-action-submit-signing-request), skips local signtool and defers
       signing to the dedicated SignPath CI step.
    2. Local/CI PFX file or Base64 PFX:
       - JETTKIT_SIGN_PFX_PATH (path to .pfx/.p12) OR JETTKIT_SIGN_PFX_BASE64 (base64 PFX)
       - JETTKIT_SIGN_PFX_PASSWORD (certificate password)
    3. Windows Certificate Store / Hardware Token (EV USB/HSM):
       - JETTKIT_SIGN_THUMBPRINT (SHA-1/SHA-256 cert thumbprint in CurrentUser\My or LocalMachine\My)

  Optional settings:
    - JETTKIT_TIMESTAMP_URL (default: http://timestamp.digicert.com)
    - JETTKIT_SIGN_DESCRIPTION (default: JettKit)
    - JETTKIT_SIGN_URL (default: https://github.com/jettt017/jettKit)

.PARAMETER Path
  Absolute or relative path to the PE binary (.exe / .dll) to sign.

.PARAMETER RequireSigning
  If set, exits with code 1 when no signing credentials are provided.
#>

param(
  [Parameter(Mandatory = $true)]
  [string]$Path,

  [switch]$RequireSigning
)

$ErrorActionPreference = 'Stop'

if (-not (Test-Path $Path)) {
  throw "Artifact to sign not found: $Path"
}

$resolvedPath = (Resolve-Path $Path).Path
$timestampUrl = if ($env:JETTKIT_TIMESTAMP_URL) { $env:JETTKIT_TIMESTAMP_URL } else { 'http://timestamp.digicert.com' }
$description = if ($env:JETTKIT_SIGN_DESCRIPTION) { $env:JETTKIT_SIGN_DESCRIPTION } else { 'JettKit' }
$infoUrl = if ($env:JETTKIT_SIGN_URL) { $env:JETTKIT_SIGN_URL } else { 'https://github.com/jettt017/jettKit' }

function Resolve-SignTool {
  $cmd = Get-Command signtool.exe -ErrorAction SilentlyContinue
  if ($cmd -and (Test-Path $cmd.Source)) { return $cmd.Source }

  $kitsRoot = 'C:\Program Files (x86)\Windows Kits\10\bin'
  if (Test-Path $kitsRoot) {
    $found = Get-ChildItem -Path $kitsRoot -Filter 'signtool.exe' -Recurse -ErrorAction SilentlyContinue |
      Where-Object { $_.FullName -match '\\x64\\signtool\.exe$' } |
      Sort-Object FullName -Descending |
      Select-Object -First 1
    if ($found) { return $found.FullName }
  }
  return $null
}

# Mode 1: Deferred to SignPath Foundation GitHub Action step in CI
if ($env:SIGNPATH_EXTERNAL_SIGNING -eq 'true') {
  Write-Host "[SIGNING DEFERRED] SIGNPATH_EXTERNAL_SIGNING=true — artifact '$resolvedPath' will be submitted to SignPath in the CI signing stage." -ForegroundColor Cyan
  exit 0
}

$pfxPath = $env:JETTKIT_SIGN_PFX_PATH
$pfxBase64 = $env:JETTKIT_SIGN_PFX_BASE64
$pfxPassword = $env:JETTKIT_SIGN_PFX_PASSWORD
$thumbprint = $env:JETTKIT_SIGN_THUMBPRINT

$hasPfx = (-not [string]::IsNullOrWhiteSpace($pfxPath)) -or (-not [string]::IsNullOrWhiteSpace($pfxBase64))
$hasThumbprint = -not [string]::IsNullOrWhiteSpace($thumbprint)

if (-not $hasPfx -and -not $hasThumbprint) {
  if ($RequireSigning) {
    throw "Code signing required (-RequireSigning) but no certificate environment variables (JETTKIT_SIGN_PFX_PATH, JETTKIT_SIGN_PFX_BASE64, or JETTKIT_SIGN_THUMBPRINT) are set."
  }
  Write-Host "[SIGNING SKIPPED - UNSIGNED] No Authenticode certificate configured in environment. Artifact remains unsigned: $resolvedPath" -ForegroundColor Yellow
  exit 0
}

$signtool = Resolve-SignTool
if (-not $signtool) {
  throw "signtool.exe not found in PATH or Windows 10/11 SDK."
}

$tempPfx = $null
try {
  $signArgs = @(
    'sign',
    '/fd', 'SHA256',
    '/tr', $timestampUrl,
    '/td', 'SHA256',
    '/d', $description,
    '/du', $infoUrl
  )

  if ($hasPfx) {
    if (-not [string]::IsNullOrWhiteSpace($pfxBase64)) {
      $tempRoot = if ($env:TEMP -and (Test-Path $env:TEMP)) { $env:TEMP } else { [System.IO.Path]::GetTempPath() }
      $tempPfx = Join-Path $tempRoot ("jettkit-sign-" + [Guid]::NewGuid().ToString('N') + '.pfx')
      [System.IO.File]::WriteAllBytes($tempPfx, [Convert]::FromBase64String($pfxBase64))
      $activePfx = $tempPfx
    } else {
      if (-not (Test-Path $pfxPath)) {
        throw "JETTKIT_SIGN_PFX_PATH does not exist: $pfxPath"
      }
      $activePfx = (Resolve-Path $pfxPath).Path
    }
    $signArgs += @('/f', $activePfx)
    if (-not [string]::IsNullOrWhiteSpace($pfxPassword)) {
      $signArgs += @('/p', $pfxPassword)
    }
  } else {
    $signArgs += @('/sha1', $thumbprint)
  }

  $signArgs += $resolvedPath

  Write-Host "Signing artifact with Authenticode SHA-256 + RFC 3161 timestamp: $resolvedPath"
  & $signtool @signArgs
  if ($LASTEXITCODE -ne 0) {
    throw "signtool sign failed with exit code $LASTEXITCODE."
  }

  Write-Host "Verifying Authenticode signature..."
  & $signtool verify /pa /v $resolvedPath
  if ($LASTEXITCODE -ne 0) {
    throw "signtool verify failed with exit code $LASTEXITCODE."
  }

  Write-Host "[OK] Artifact signed and verified: $resolvedPath" -ForegroundColor Green
} finally {
  if ($tempPfx -and (Test-Path $tempPfx)) {
    Remove-Item -Path $tempPfx -Force -ErrorAction SilentlyContinue
  }
}
