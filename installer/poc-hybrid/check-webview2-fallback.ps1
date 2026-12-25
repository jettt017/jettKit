<#
.SYNOPSIS
  Verifikasi PoC Hybrid WebView2 + NSIS Fallback pada mesin Windows lokal.
  1) Memeriksa ketersediaan Microsoft Edge WebView2 Runtime di registry (HKLM/HKCU).
  2) Memverifikasi bahwa installer/poc-hybrid/jettkit-hybrid-poc.html bebas URL remote (offline murni).
#>

$ErrorActionPreference = 'Stop'

$clientId = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
$regPaths = @(
  "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$clientId",
  "HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$clientId",
  "HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$clientId"
)

$wv2Version = $null
foreach ($p in $regPaths) {
  if (Test-Path $p) {
    $pv = (Get-ItemProperty -Path $p -Name 'pv' -ErrorAction SilentlyContinue).pv
    if ($pv -and $pv -ne '0.0.0.0') {
      $wv2Version = $pv
      break
    }
  }
}

if ($wv2Version) {
  Write-Host "[OK] WebView2 Runtime terdeteksi: v$wv2Version -> Jalur Hybrid WebView2 UI aktif."
} else {
  Write-Host "[FALLBACK] WebView2 Runtime tidak terdeteksi -> Jalur NSIS Native Fallback aktif."
}

$pocHtml = Join-Path $PSScriptRoot 'jettkit-hybrid-poc.html'
if (-not (Test-Path $pocHtml)) {
  throw "File PoC tidak ditemukan: $pocHtml"
}

$content = Get-Content -Path $pocHtml -Raw
$remoteMatches = [regex]::Matches($content, 'https?://', 'IgnoreCase')
if ($remoteMatches.Count -gt 0) {
  throw "Ditemukan $($remoteMatches.Count) URL remote di $pocHtml! PoC harus 100% offline."
}

if ($content -notmatch "default-src 'none'") {
  throw "CSP ketat (default-src 'none') tidak ditemukan di $pocHtml!"
}

Write-Host "[OK] Audit offline & CSP ketat lulus untuk $pocHtml (0 URL remote, ukuran $((Get-Item $pocHtml).Length) bytes)."
