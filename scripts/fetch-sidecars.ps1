<#
.SYNOPSIS
  Downloads official pinned Windows x64 sidecars (FFmpeg shared-DLL, PDFium, yt-dlp),
  stages them via scripts/prepare-sidecars.ps1, and enforces strict SHA-256 verification
  against scripts/sidecar-manifest.json (fails immediately on any mismatch).
#>

param(
  [string]$StagingDir = (Join-Path $PSScriptRoot '..\src-tauri\resources\sidecars')
)

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$manifestPath = Join-Path $PSScriptRoot 'sidecar-manifest.json'
$prepareScript = Join-Path $PSScriptRoot 'prepare-sidecars.ps1'
$securityScript = Join-Path $PSScriptRoot 'security-verify.ps1'

if (-not (Test-Path $manifestPath)) { throw "Manifest not found: $manifestPath" }

# Pinned official upstream release URLs matching scripts/sidecar-manifest.json
$ffmpegUrl = 'https://github.com/BtbN/FFmpeg-Builds/releases/download/autobuild-2026-12-25-12-42/ffmpeg-N-130772-g8f210b5753-win64-gpl-shared.zip'
$pdfiumUrl = 'https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F8230/pdfium-win-x64.tgz'
$ytDlpUrl  = 'https://github.com/yt-dlp/yt-dlp/releases/download/2026.08.19/yt-dlp.exe'

$tempBase = if ($env:RUNNER_TEMP -and (Test-Path $env:RUNNER_TEMP)) { $env:RUNNER_TEMP } else { [System.IO.Path]::GetTempPath() }
$workDir = Join-Path $tempBase ("jettkit-sidecars-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $workDir -Force | Out-Null

function Invoke-DownloadFile([string]$Url, [string]$OutFile) {
  Write-Host "Downloading: $Url"
  & curl.exe -fsSL --retry 4 --retry-delay 3 --retry-all-errors -o $OutFile $Url
  if ($LASTEXITCODE -ne 0 -or -not (Test-Path $OutFile)) {
    throw "Failed to download $Url (curl exit=$LASTEXITCODE)"
  }
  $sizeMb = [math]::Round((Get-Item $OutFile).Length / 1MB, 2)
  Write-Host "  [OK] Downloaded $(Split-Path $OutFile -Leaf) ($sizeMb MiB)"
}

try {
  Write-Host "=== JettKit Official Sidecar Download & Strict Provenance Staging ==="

  $ffmpegZip = Join-Path $workDir 'ffmpeg-shared.zip'
  $pdfiumTgz = Join-Path $workDir 'pdfium-win-x64.tgz'
  $ytDlpExe  = Join-Path $workDir 'yt-dlp.exe'

  Invoke-DownloadFile $ffmpegUrl $ffmpegZip
  Invoke-DownloadFile $pdfiumUrl $pdfiumTgz
  Invoke-DownloadFile $ytDlpUrl  $ytDlpExe

  $ffmpegExtractDir = Join-Path $workDir 'ffmpeg-extract'
  $pdfiumExtractDir = Join-Path $workDir 'pdfium-extract'
  New-Item -ItemType Directory -Path $ffmpegExtractDir -Force | Out-Null
  New-Item -ItemType Directory -Path $pdfiumExtractDir -Force | Out-Null

  Write-Host "`nExtracting FFmpeg shared-DLL archive..."
  & tar.exe -xf $ffmpegZip -C $ffmpegExtractDir
  if ($LASTEXITCODE -ne 0) { throw "Failed to extract $ffmpegZip (tar exit=$LASTEXITCODE)" }

  Write-Host "Extracting PDFium archive..."
  & tar.exe -xzf $pdfiumTgz -C $pdfiumExtractDir
  if ($LASTEXITCODE -ne 0) { throw "Failed to extract $pdfiumTgz (tar exit=$LASTEXITCODE)" }

  $ffmpegExeItem = Get-ChildItem -Path $ffmpegExtractDir -Filter 'ffmpeg.exe' -Recurse | Select-Object -First 1
  if (-not $ffmpegExeItem) { throw "ffmpeg.exe not found after extracting $ffmpegZip" }
  $ffmpegBinDir = $ffmpegExeItem.DirectoryName

  $pdfiumDllItem = Get-ChildItem -Path $pdfiumExtractDir -Filter 'pdfium.dll' -Recurse | Select-Object -First 1
  if (-not $pdfiumDllItem) { throw "pdfium.dll not found after extracting $pdfiumTgz" }

  Write-Host "`nStaging sidecars & validating codecs via scripts/prepare-sidecars.ps1..."
  & powershell -ExecutionPolicy Bypass -File $prepareScript `
    -StagingDir $StagingDir `
    -FfmpegDir $ffmpegBinDir `
    -PdfiumPath $pdfiumDllItem.FullName `
    -YtDlpPath $ytDlpExe
  if ($LASTEXITCODE -ne 0) { throw "scripts/prepare-sidecars.ps1 failed (exit=$LASTEXITCODE)" }

  Write-Host "`nEnforcing strict SHA-256 verification against scripts/sidecar-manifest.json..."
  & powershell -ExecutionPolicy Bypass -File $securityScript `
    -SidecarDir $StagingDir `
    -RequireSidecars `
    -SkipNpmAudit `
    -SkipCargoAudit `
    -SkipDefender
  if ($LASTEXITCODE -ne 0) { throw "Strict sidecar SHA-256 provenance check FAILED (exit=$LASTEXITCODE)" }

  Write-Host "`n[OK] All 11 official sidecars downloaded, staged, and SHA-256 verified."
} finally {
  if (Test-Path $workDir) {
    Remove-Item -Path $workDir -Recurse -Force -ErrorAction SilentlyContinue
  }
}
