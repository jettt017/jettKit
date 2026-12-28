<#
.SYNOPSIS
  Downloads and verifies (fail-closed SHA-256) all pinned sources for JettKit Custom Minimal yt-dlp:
    - Official yt-dlp release source tarball (2026.12.12)
    - All pinned runtime Python package sdists (certifi, requests, urllib3, charset-normalizer, idna, pycryptodomex, brotli, yt-dlp-ejs)
    - PyInstaller sdist (6.22.3)
    - Official CPython source tarball (Python-3.13.17.tar.xz)
  Extracts yt-dlp source into the requested ExtractDir(s) and verifies version integrity.
#>

param(
  [Parameter(Mandatory = $true)]
  [string]$SourcesCacheDir,
  [string]$ExtractDirsCsv = '',
  [string]$ManifestPath = ''
)

$ErrorActionPreference = 'Stop'

$ExtractDirs = @()
if (-not [string]::IsNullOrWhiteSpace($ExtractDirsCsv)) {
  $ExtractDirs = @($ExtractDirsCsv -split '[,;]' | ForEach-Object { $_.Trim() } | Where-Object { -not [string]::IsNullOrWhiteSpace($_) })
}

if ([string]::IsNullOrWhiteSpace($ManifestPath)) {
  $ManifestPath = Join-Path $PSScriptRoot 'ytdlp-build-sources.json'
}

if (-not (Test-Path $ManifestPath)) {
  throw "Pinned sources manifest not found: $ManifestPath"
}

$manifest = Get-Content $ManifestPath -Raw -Encoding UTF8 | ConvertFrom-Json
New-Item -ItemType Directory -Path $SourcesCacheDir -Force | Out-Null

function Get-Sha256Hex([string]$Path) {
  $sha = [System.Security.Cryptography.SHA256]::Create()
  try {
    $fs = [System.IO.File]::OpenRead($Path)
    try {
      return ([System.BitConverter]::ToString($sha.ComputeHash($fs)) -replace '-', '').ToLowerInvariant()
    } finally {
      $fs.Dispose()
    }
  } finally {
    $sha.Dispose()
  }
}

function Ensure-PinnedFile {
  param(
    [string]$Label,
    [string]$Url,
    [string]$FileName,
    [string]$ExpectedSha256
  )

  $destPath = Join-Path $SourcesCacheDir $FileName
  $expectedLower = $ExpectedSha256.Trim().ToLowerInvariant()

  if (Test-Path $destPath) {
    $existingHash = Get-Sha256Hex $destPath
    if ($existingHash -eq $expectedLower) {
      Write-Host "  [CACHED-OK] $Label -> $FileName ($existingHash)" -ForegroundColor Green
      return $destPath
    }
    Write-Host "  [HASH-MISMATCH-CACHE] Re-downloading $FileName..." -ForegroundColor Yellow
    Remove-Item -Path $destPath -Force
  }

  Write-Host "  [FETCH] $Label -> $Url"
  $tmpPath = "$destPath.downloading"
  if (Test-Path $tmpPath) { Remove-Item -Path $tmpPath -Force }

  $maxAttempts = 3
  for ($attempt = 1; $attempt -le $maxAttempts; $attempt++) {
    try {
      & curl.exe -fL --retry 3 --retry-delay 2 --connect-timeout 30 -o $tmpPath $Url
      if ($LASTEXITCODE -ne 0) {
        throw "curl.exe exited with code $LASTEXITCODE"
      }
      break
    } catch {
      if ($attempt -eq $maxAttempts) {
        if (Test-Path $tmpPath) { Remove-Item -Path $tmpPath -Force }
        throw "Failed to download $Label ($Url) after $maxAttempts attempts: $($_.Exception.Message)"
      }
      Start-Sleep -Seconds (2 * $attempt)
    }
  }

  $actualHash = Get-Sha256Hex $tmpPath
  if ($actualHash -ne $expectedLower) {
    Remove-Item -Path $tmpPath -Force
    throw "FAIL-CLOSED SHA-256 MISMATCH for $Label ($FileName)! Expected=$expectedLower Actual=$actualHash"
  }

  Move-Item -Path $tmpPath -Destination $destPath -Force
  $sizeBytes = (Get-Item $destPath).Length
  Write-Host "  [VERIFIED] $Label -> $FileName ($sizeBytes B, sha256=$actualHash)" -ForegroundColor Green
  return $destPath
}

Write-Host "=================================================================="
Write-Host "  Preparing & Verifying Pinned Sources for Custom Minimal yt-dlp"
Write-Host "  yt-dlp Version : $($manifest.ytdlp.version) (commit $($manifest.ytdlp.commit))"
Write-Host "  Python Runtime : $($manifest.pythonRuntime.version)"
Write-Host "  Cache Dir      : $SourcesCacheDir"
Write-Host "=================================================================="

# 1. Core yt-dlp source tarball
$ytdlpTarball = Ensure-PinnedFile `
  -Label "yt-dlp $($manifest.ytdlp.version)" `
  -Url $manifest.ytdlp.tarballUrl `
  -FileName $manifest.ytdlp.fileName `
  -ExpectedSha256 $manifest.ytdlp.sha256

# 2. CPython source tarball
$null = Ensure-PinnedFile `
  -Label "CPython $($manifest.pythonRuntime.version)" `
  -Url $manifest.pythonRuntime.sourceUrl `
  -FileName $manifest.pythonRuntime.fileName `
  -ExpectedSha256 $manifest.pythonRuntime.sha256

# 3. Runtime Python package sdists
foreach ($pkg in @($manifest.runtimePackages)) {
  $null = Ensure-PinnedFile `
    -Label "$($pkg.name) $($pkg.version) ($($pkg.license))" `
    -Url $pkg.sdistUrl `
    -FileName $pkg.sdistFileName `
    -ExpectedSha256 $pkg.sdistSha256
}

# 4. Build tools (PyInstaller) sdist
foreach ($tool in @($manifest.buildTools)) {
  $null = Ensure-PinnedFile `
    -Label "$($tool.name) $($tool.version) ($($tool.license))" `
    -Url $tool.sdistUrl `
    -FileName $tool.sdistFileName `
    -ExpectedSha256 $tool.sdistSha256
}

# 5. Extract yt-dlp source into each requested ExtractDir
foreach ($dir in $ExtractDirs) {
  if ([string]::IsNullOrWhiteSpace($dir)) { continue }
  if (Test-Path $dir) { Remove-Item -Path $dir -Recurse -Force }
  New-Item -ItemType Directory -Path $dir -Force | Out-Null

  Write-Host "`n[EXTRACT] Extracting $($manifest.ytdlp.fileName) -> $dir"
  & tar.exe -xzf $ytdlpTarball -C $dir
  if ($LASTEXITCODE -ne 0) {
    throw "tar.exe failed to extract $ytdlpTarball into $dir (exit=$LASTEXITCODE)"
  }

  # Locate yt_dlp/__main__.py (either directly in $dir or inside a single top-level folder like yt-dlp/)
  $srcRoot = $dir
  if (-not (Test-Path (Join-Path $srcRoot 'yt_dlp\__main__.py'))) {
    $sub = Get-ChildItem -Path $dir -Directory | Where-Object { Test-Path (Join-Path $_.FullName 'yt_dlp\__main__.py') } | Select-Object -First 1
    if (-not $sub) {
      throw "Could not locate yt_dlp/__main__.py after extracting $ytdlpTarball into $dir"
    }
    $srcRoot = $sub.FullName
  }

  $versionFile = Join-Path $srcRoot 'yt_dlp\version.py'
  if (-not (Test-Path $versionFile)) {
    throw "Missing yt_dlp/version.py in $srcRoot"
  }
  $versionContent = Get-Content $versionFile -Raw -Encoding UTF8
  if ($versionContent -notmatch [regex]::Escape($manifest.ytdlp.version)) {
    throw "Extracted yt_dlp/version.py does not match pinned version $($manifest.ytdlp.version)"
  }

  $hasLazy = Test-Path (Join-Path $srcRoot 'yt_dlp\extractor\lazy_extractors.py')
  Write-Host "  [OK] Verified yt-dlp $($manifest.ytdlp.version) source at $srcRoot (lazy_extractors=$hasLazy)" -ForegroundColor Green
}

Write-Host "`nAll pinned yt-dlp sources downloaded and SHA-256 verified successfully." -ForegroundColor Green
