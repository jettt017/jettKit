<#
.SYNOPSIS
  Prepares and packages pinned FFmpeg GPLv3 Corresponding Source artifacts for JettKit
  (JettKit-FFmpeg-Corresponding-Source-{version}.tar.gz + .sha256 + source-manifest.json)
  with strict SHA-256 verification, -ValidateOnly mode, clean temp handling, and honest
  reporting of any BLOCKED external-library source gaps in upstream BtbN builds.

.PARAMETER OutputDir
  Local output directory (ignored by .gitignore). Default: dist-compliance

.PARAMETER SidecarDir
  Optional staged sidecar directory containing ffmpeg.exe/ffprobe.exe.
  Default: src-tauri/resources/sidecars

.PARAMETER ValidateOnly
  Validates version.json, scripts/sidecar-manifest.json, licenses/LICENSE.GPLv3,
  pinned source metadata, and staged sidecar binaries (if present) without downloading
  upstream archives or generating the output tarball.
#>

param(
  [string]$OutputDir = (Join-Path $PSScriptRoot '..\dist-compliance'),
  [string]$SidecarDir = (Join-Path $PSScriptRoot '..\src-tauri\resources\sidecars'),
  [switch]$ValidateOnly
)

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$versionPath = Join-Path $root 'version.json'
$sidecarManifestPath = Join-Path $PSScriptRoot 'sidecar-manifest.json'
$gplLicensePath = Join-Path $root 'licenses\LICENSE.GPLv3'

if (-not (Test-Path $versionPath)) { throw "Missing version.json: $versionPath" }
if (-not (Test-Path $sidecarManifestPath)) { throw "Missing sidecar-manifest.json: $sidecarManifestPath" }
if (-not (Test-Path $gplLicensePath)) { throw "Missing GPLv3 license text: $gplLicensePath" }

$versionJson = Get-Content $versionPath -Raw | ConvertFrom-Json
$sidecarManifest = Get-Content $sidecarManifestPath -Raw | ConvertFrom-Json
$releaseVersion = $versionJson.semver
$ffmpegComponent = $sidecarManifest.components | Where-Object { $_.id -eq 'ffmpeg-btbn-gpl-shared' } | Select-Object -First 1
if (-not $ffmpegComponent) {
  throw "Component 'ffmpeg-btbn-gpl-shared' not found in scripts/sidecar-manifest.json"
}

function Get-Sha256Hex([string]$filePath) {
  $sha = [System.Security.Cryptography.SHA256]::Create()
  try {
    $stream = [System.IO.File]::OpenRead($filePath)
    try {
      $bytes = $sha.ComputeHash($stream)
      return ([System.BitConverter]::ToString($bytes) -replace '-', '').ToLowerInvariant()
    } finally {
      $stream.Dispose()
    }
  } finally {
    $sha.Dispose()
  }
}

# Pinned trusted upstream source archives corresponding to BtbN autobuild-2026-12-25-12-42
# (FFmpeg N-130772-g8f210b5753-20261225, BtbN/FFmpeg-Builds commit a205323295fe2ab7b3b7c459c73cd5b025fdce48)
$pinnedSources = @(
  [ordered]@{
    id = 'ffmpeg-upstream'
    name = 'FFmpeg'
    repository = 'https://github.com/FFmpeg/FFmpeg'
    commit = '8f210b5753b1dc43261f8e0734381f7ee0bf868e'
    versionTag = 'N-130772-g8f210b5753'
    license = 'GPL-3.0-only (configured with --enable-gpl --enable-version3)'
    url = 'https://github.com/FFmpeg/FFmpeg/archive/8f210b5753b1dc43261f8e0734381f7ee0bf868e.tar.gz'
    fileName = 'ffmpeg-8f210b5753b1dc43261f8e0734381f7ee0bf868e.tar.gz'
    expectedSha256 = 'fcd6bd4073a62447aba540871273fa9e1ec8b0d494d4fac0f64fbfcf4a6e268d'
  },
  [ordered]@{
    id = 'btbn-ffmpeg-builds-scripts'
    name = 'BtbN/FFmpeg-Builds (Build Scripts & scripts.d Pinned Commits)'
    repository = 'https://github.com/BtbN/FFmpeg-Builds'
    commit = 'a205323295fe2ab7b3b7c459c73cd5b025fdce48'
    versionTag = 'autobuild-2026-12-25-12-42'
    license = 'MIT (build scripts)'
    url = 'https://github.com/BtbN/FFmpeg-Builds/archive/a205323295fe2ab7b3b7c459c73cd5b025fdce48.tar.gz'
    fileName = 'btbn-ffmpeg-builds-a205323295fe2ab7b3b7c459c73cd5b025fdce48.tar.gz'
    expectedSha256 = '14fe0fd14362120e6d66b2189e5e6ff4fede579108b1ca29c83c6d21cf9d8a63'
  },
  [ordered]@{
    id = 'x264'
    name = 'x264 (H.264/AVC Encoder, GPLv2+)'
    repository = 'https://code.videolan.org/videolan/x264'
    commit = '0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee'
    versionTag = 'btbn-scripts.d-50-x264'
    license = 'GPL-2.0-or-later'
    url = 'https://code.videolan.org/videolan/x264/-/archive/0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee/x264-0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee.tar.gz'
    fileName = 'x264-0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee.tar.gz'
    expectedSha256 = 'd0967a1348c85dfde363bb52610403be898171493100561efa0dd05d5fd1ae50'
  },
  [ordered]@{
    id = 'x265'
    name = 'x265 (H.265/HEVC Encoder, GPLv2+)'
    repository = 'https://github.com/Multicorewareinc/x265'
    commit = '39debe9af6a462ca1c6bd091cb58e05c08af96f8'
    versionTag = 'btbn-scripts.d-50-x265'
    license = 'GPL-2.0-or-later'
    url = 'https://github.com/Multicorewareinc/x265/archive/39debe9af6a462ca1c6bd091cb58e05c08af96f8.tar.gz'
    fileName = 'x265-39debe9af6a462ca1c6bd091cb58e05c08af96f8.tar.gz'
    expectedSha256 = 'ef49639df2f17b5d8aca58ec6cc0c4f6e5769bf021f08efb18a8b7bf94fe5ce7'
  },
  [ordered]@{
    id = 'vidstab'
    name = 'vid.stab (Video Stabilization Filter, GPLv2+)'
    repository = 'https://github.com/georgmartius/vid.stab'
    commit = 'e2445c4081658318223762a696eb1c645c2d7168'
    versionTag = 'btbn-scripts.d-50-vidstab'
    license = 'GPL-2.0-or-later'
    url = 'https://github.com/georgmartius/vid.stab/archive/e2445c4081658318223762a696eb1c645c2d7168.tar.gz'
    fileName = 'vidstab-e2445c4081658318223762a696eb1c645c2d7168.tar.gz'
    expectedSha256 = '39506541c073b2be1e376b59fc90e6a79ba4d16cbf4a4a2a58a6badc3a4ce1c3'
  }
)

# Honest compliance boundary for BtbN win64-gpl-shared (--pkg-config-flags=--static)
$blockedExternalLibsSummary = [ordered]@{
  status = 'BLOCKED_FOR_PUBLIC_GPLV3_DISTRIBUTION'
  reason = 'BtbN/FFmpeg-Builds win64-gpl-shared statically links ~70 external libraries (--pkg-config-flags=--static) into avcodec/avformat/avfilter/avdevice/avutil/swresample/swscale DLLs. While exact FFmpeg source, BtbN build scripts (with 91 scripts.d recipes), x264, x265, and vid.stab are archived and SHA-256 verified here, the remaining ~65 statically-linked external libraries (including SVN-only xvidcore@2204, GPL/LGPL libraries such as libdvdread, libdvdnav, frei0r, librubberband, libdavs2, libxavs2, gmp, libmp3lame, libtwolame, libopencore-amr, libbluray, libssh, libsoxr, libgme, libass, libfreetype, libharfbuzz, libfribidi, librsvg, libplacebo, and Rust crates for librav1e/librsvg) are NOT yet mirrored into a single self-contained Corresponding Source bundle.'
  requiredResolutionBeforePublicRelease = @(
    'Option A (Recommended): Build a minimal reproducible FFmpeg in GitHub Actions with only the codecs JettKit needs (libx264, libx265, libvpx, libmp3lame, libopus, libwebp, hardware headers) and emit the complete Corresponding Source tarball from the exact same build job.',
    'Option B: Run a full mirror job for all ~70 BtbN scripts.d dependencies (including SVN checkout for xvidcore, git submodules, and cargo vendor for librav1e/librsvg) and host the complete archive alongside the installer release.',
    'Option C (v1.1+): Switch to an LGPL-only FFmpeg build or on-demand user-installed FFmpeg via Engine Manager.'
  )
}

Write-Host "=================================================================="
Write-Host "  JettKit GPLv3 Corresponding Source Preparation ($releaseVersion)"
Write-Host "=================================================================="
Write-Host "Pinned FFmpeg binary : $($ffmpegComponent.version) ($($ffmpegComponent.upstream))"
Write-Host "Pinned source items  : $($pinnedSources.Count) upstream archives"
Write-Host "Compliance status    : $($blockedExternalLibsSummary.status)"

# Verify staged binaries if available
$stagedFfmpeg = Join-Path $SidecarDir 'ffmpeg.exe'
$stagedFfprobe = Join-Path $SidecarDir 'ffprobe.exe'
$stagedVerified = $false
$capturedFfmpegVersion = $null
$capturedFfmpegBuildconf = $null
$capturedFfprobeVersion = $null

function Invoke-CaptureProcess([string]$exePath, [string]$arguments) {
  $psi = New-Object System.Diagnostics.ProcessStartInfo
  $psi.FileName = $exePath
  $psi.Arguments = $arguments
  $psi.WorkingDirectory = (Split-Path $exePath -Parent)
  $psi.UseShellExecute = $false
  $psi.RedirectStandardOutput = $true
  $psi.RedirectStandardError = $true
  $psi.CreateNoWindow = $true
  $proc = [System.Diagnostics.Process]::Start($psi)
  $stdout = $proc.StandardOutput.ReadToEnd()
  $stderr = $proc.StandardError.ReadToEnd()
  $proc.WaitForExit(15000) | Out-Null
  if (-not $proc.HasExited) {
    $proc.Kill()
    throw "Process timed out: $exePath $arguments"
  }
  if ($proc.ExitCode -ne 0) {
    throw "Process failed (exit=$($proc.ExitCode)): $exePath $arguments`n$stderr"
  }
  if ($stdout -and $stderr) { return ($stderr.TrimEnd() + "`n" + $stdout.TrimEnd()) }
  if ($stdout) { return $stdout.TrimEnd() }
  return $stderr.TrimEnd()
}

if ((Test-Path $stagedFfmpeg) -and (Test-Path $stagedFfprobe)) {
  Write-Host "`nChecking staged FFmpeg/FFprobe binaries against scripts/sidecar-manifest.json..."
  foreach ($f in $ffmpegComponent.files) {
    $fp = Join-Path $SidecarDir $f.name
    if (-not (Test-Path $fp)) {
      throw "Staged sidecar missing: $fp"
    }
    $actual = Get-Sha256Hex $fp
    if ($actual -ne $f.sha256.ToLowerInvariant()) {
      throw "SHA-256 mismatch for staged $($f.name): expected $($f.sha256), got $actual"
    }
  }
  Write-Host "  [PASS] All $($ffmpegComponent.files.Count) staged FFmpeg binaries match pinned SHA-256."
  $stagedVerified = $true

  $capturedFfmpegVersion = Invoke-CaptureProcess $stagedFfmpeg '-version'
  $capturedFfmpegBuildconf = Invoke-CaptureProcess $stagedFfmpeg '-buildconf'
  $capturedFfprobeVersion = Invoke-CaptureProcess $stagedFfprobe '-version'
} else {
  Write-Warning "Staged sidecars not found at $SidecarDir; skipping live binary SHA-256 & -buildconf capture."
}

if ($ValidateOnly) {
  Write-Host "`n[OK] -ValidateOnly checks passed."
  Write-Warning "COMPLIANCE NOTICE: $($blockedExternalLibsSummary.status) - Full public GPLv3 distribution remains BLOCKED until all statically-linked external libraries are mirrored or replaced by a minimal reproducible FFmpeg build."
  exit 0
}

# Prepare clean temporary workspace (respecting $env:TEMP / D:\temp)
$tempBase = if ($env:TEMP -and (Test-Path $env:TEMP)) { $env:TEMP } else { [System.IO.Path]::GetTempPath() }
$workDir = Join-Path $tempBase ("jettkit-cs-" + [Guid]::NewGuid().ToString('N'))
$bundleRootName = "JettKit-FFmpeg-Corresponding-Source-$releaseVersion"
$bundleDir = Join-Path $workDir $bundleRootName
$sourcesDir = Join-Path $bundleDir 'sources'
$metaDir = Join-Path $bundleDir 'metadata'

New-Item -ItemType Directory -Path $sourcesDir -Force | Out-Null
New-Item -ItemType Directory -Path $metaDir -Force | Out-Null
New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null

function Invoke-DownloadAndVerify([hashtable]$item, [string]$destDir) {
  $destPath = Join-Path $destDir $item.fileName
  Write-Host "Downloading $($item.id) ($($item.commit.Substring(0, 12)))..."
  & curl.exe -fsSL --retry 4 --retry-delay 3 --retry-all-errors -o $destPath $item.url
  if ($LASTEXITCODE -ne 0 -or -not (Test-Path $destPath)) {
    throw "Failed to download $($item.id) from $($item.url) (curl exit=$LASTEXITCODE)"
  }
  $actualHash = Get-Sha256Hex $destPath
  $expectedHash = $item.expectedSha256.ToLowerInvariant()
  if ($actualHash -ne $expectedHash) {
    throw "SHA-256 verification FAILED for $($item.id): expected $expectedHash, got $actualHash"
  }
  $sizeBytes = (Get-Item $destPath).Length
  Write-Host ("  [PASS] {0} ({1:N2} MiB) SHA-256={2}" -f $item.fileName, ($sizeBytes / 1MB), $actualHash)
  return [ordered]@{
    id = $item.id
    name = $item.name
    repository = $item.repository
    commit = $item.commit
    versionTag = $item.versionTag
    license = $item.license
    url = $item.url
    archivePath = "sources/$($item.fileName)"
    sizeBytes = $sizeBytes
    sha256 = $actualHash
    verified = $true
  }
}

try {
  Write-Host "`nDownloading and verifying pinned upstream source archives..."
  $verifiedSources = @()
  foreach ($src in $pinnedSources) {
    $verifiedSources += (Invoke-DownloadAndVerify $src $sourcesDir)
  }

  # Copy compliance & build provenance metadata into bundle
  Copy-Item -Path $gplLicensePath -Destination (Join-Path $bundleDir 'LICENSE.GPLv3') -Force
  Copy-Item -Path $sidecarManifestPath -Destination (Join-Path $metaDir 'sidecar-manifest.json') -Force
  if ($capturedFfmpegVersion) {
    $capturedFfmpegVersion | Set-Content -Path (Join-Path $metaDir 'ffmpeg-version.txt') -Encoding UTF8
    $capturedFfmpegBuildconf | Set-Content -Path (Join-Path $metaDir 'ffmpeg-buildconf.txt') -Encoding UTF8
    $capturedFfprobeVersion | Set-Content -Path (Join-Path $metaDir 'ffprobe-version.txt') -Encoding UTF8
  }

  $statusDoc = @"
# JettKit FFmpeg GPLv3 Corresponding Source Status ($releaseVersion)

- **Distribution Status:** $($blockedExternalLibsSummary.status)
- **Bundled FFmpeg Build:** $($ffmpegComponent.version) (`BtbN/FFmpeg-Builds` `autobuild-2026-12-25-12-42`, `win64-gpl-shared`)
- **FFmpeg Upstream Commit:** `8f210b5753b1dc43261f8e0734381f7ee0bf868e`
- **BtbN Build-Scripts Commit:** `a205323295fe2ab7b3b7c459c73cd5b025fdce48`
- **Staged Binaries Verified:** $stagedVerified

## Included & SHA-256 Verified Sources
1. `FFmpeg/FFmpeg` (`8f210b5753b1dc43261f8e0734381f7ee0bf868e`)
2. `BtbN/FFmpeg-Builds` (`a205323295fe2ab7b3b7c459c73cd5b025fdce48`, containing all 91 `scripts.d/` dependency recipes)
3. `x264` (`0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee`)
4. `x265` (`39debe9af6a462ca1c6bd091cb58e05c08af96f8`)
5. `vid.stab` (`e2445c4081658318223762a696eb1c645c2d7168`)

## Why Full Public GPLv3 Compliance Is Currently BLOCKED
$($blockedExternalLibsSummary.reason)

## Required Resolution Before Public Release
- $($blockedExternalLibsSummary.requiredResolutionBeforePublicRelease -join "`n- ")
"@
  $statusDoc | Set-Content -Path (Join-Path $bundleDir 'CORRESPONDING_SOURCE_STATUS.md') -Encoding UTF8

  $manifestObj = [ordered]@{
    schemaVersion = 1
    product = 'JettKit'
    releaseVersion = $releaseVersion
    generatedAtUtc = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
    complianceStatus = $blockedExternalLibsSummary.status
    binaryProvenance = [ordered]@{
      componentId = $ffmpegComponent.id
      provider = 'BtbN/FFmpeg-Builds'
      releaseTag = 'autobuild-2026-12-25-12-42'
      ffmpegVersion = $ffmpegComponent.version
      ffmpegCommit = '8f210b5753b1dc43261f8e0734381f7ee0bf868e'
      license = $ffmpegComponent.license
      stagedBinariesVerified = $stagedVerified
      files = $ffmpegComponent.files
    }
    includedSources = $verifiedSources
    blockedGap = $blockedExternalLibsSummary
  }

  $bundleManifestPath = Join-Path $bundleDir 'source-manifest.json'
  $manifestObj | ConvertTo-Json -Depth 10 | Set-Content -Path $bundleManifestPath -Encoding UTF8

  $archiveName = "$bundleRootName.tar.gz"
  $archivePath = Join-Path $OutputDir $archiveName
  $shaFilePath = "$archivePath.sha256"
  $outManifestPath = Join-Path $OutputDir 'source-manifest.json'

  if (Test-Path $archivePath) { Remove-Item -Path $archivePath -Force }
  if (Test-Path $shaFilePath) { Remove-Item -Path $shaFilePath -Force }

  Write-Host "`nCreating Corresponding Source archive: $archivePath"
  & tar.exe -czf $archivePath -C $workDir $bundleRootName
  if ($LASTEXITCODE -ne 0 -or -not (Test-Path $archivePath)) {
    throw "Failed to create source archive with tar.exe (exit=$LASTEXITCODE)"
  }

  $archiveSha256 = Get-Sha256Hex $archivePath
  $archiveSize = (Get-Item $archivePath).Length
  "$archiveSha256  $archiveName" | Set-Content -Path $shaFilePath -Encoding ASCII

  $manifestObj['outputArchive'] = [ordered]@{
    fileName = $archiveName
    sizeBytes = $archiveSize
    sha256 = $archiveSha256
  }
  $manifestObj | ConvertTo-Json -Depth 10 | Set-Content -Path $outManifestPath -Encoding UTF8

  Write-Host ("`n[OK] Generated: {0} ({1:N2} MiB)" -f $archivePath, ($archiveSize / 1MB))
  Write-Host "[OK] SHA-256  : $archiveSha256"
  Write-Host "[OK] Checksum : $shaFilePath"
  Write-Host "[OK] Manifest : $outManifestPath"
  Write-Warning "COMPLIANCE STATUS: $($blockedExternalLibsSummary.status). Do NOT publish RC.2 binaries publicly until the remaining BtbN external library source gap is resolved."
} finally {
  if (Test-Path $workDir) {
    Remove-Item -Path $workDir -Recurse -Force -ErrorAction SilentlyContinue
  }
}
