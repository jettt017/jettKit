<#
.SYNOPSIS
  Unit & negative-case validation suite for the fail-closed GPLv3 Corresponding Source Gate
  (scripts/verify-corresponding-source.ps1). Runs entirely in $env:TEMP with synthetic archives
  and cleans up after itself.
#>

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$verifyScript = Join-Path $PSScriptRoot 'verify-corresponding-source.ps1'
$sourcesSpec = Get-Content (Join-Path $PSScriptRoot 'ffmpeg-build-sources.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$gplLicense = Join-Path $root 'licenses\LICENSE.GPLv3'

$tempBase = if ($env:TEMP -and (Test-Path $env:TEMP)) { $env:TEMP } else { [System.IO.Path]::GetTempPath() }
$testRoot = Join-Path $tempBase ("jettkit-cs-gate-tests-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $testRoot -Force | Out-Null

function Get-Sha256Hex([string]$filePath) {
  $sha = [System.Security.Cryptography.SHA256]::Create()
  try {
    $fs = [System.IO.File]::OpenRead($filePath)
    try { return ([System.BitConverter]::ToString($sha.ComputeHash($fs)) -replace '-', '').ToLowerInvariant() }
    finally { $fs.Dispose() }
  } finally { $sha.Dispose() }
}

function New-SyntheticArchive {
  param(
    [string]$CaseName,
    [string]$BuildconfOverride = '',
    [string]$OmitSourceId = '',
    [string]$OmitTarballId = '',
    [string]$OmitLicenseId = '',
    [switch]$OmitBuildScript,
    [switch]$CorruptShaFile,
    [string]$ComplianceStatus = 'COMPLIANT_COMPLETE',
    [string]$Mode = 'minimal'
  )

  $caseDir = Join-Path $testRoot $CaseName
  $stageParent = Join-Path $caseDir 'stage'
  $outDir = Join-Path $caseDir 'out'
  $bundleRootName = if ($Mode -eq 'minimal') { 'JettKit-FFmpeg-Corresponding-Source-minimal' } else { "JettKit-FFmpeg-Corresponding-Source-$((Get-Content (Join-Path $root 'version.json') -Raw | ConvertFrom-Json).semver)" }
  $bDir = Join-Path $stageParent $bundleRootName

  New-Item -ItemType Directory -Path (Join-Path $bDir 'sources'), (Join-Path $bDir 'build-scripts'), (Join-Path $bDir 'metadata'), (Join-Path $bDir 'licenses'), (Join-Path $bDir 'patches'), $outDir -Force | Out-Null

  Copy-Item $gplLicense (Join-Path $bDir 'LICENSE.GPLv3') -Force
  Copy-Item $gplLicense (Join-Path $bDir 'licenses\LICENSE.GPLv3') -Force
  "ok" | Set-Content (Join-Path $bDir 'CORRESPONDING_SOURCE_STATUS.md') -Encoding UTF8
  "none" | Set-Content (Join-Path $bDir 'patches\README.txt') -Encoding UTF8
  "ffmpeg version 7.1.3" | Set-Content (Join-Path $bDir 'metadata\ffmpeg-version.txt') -Encoding UTF8
  "ffprobe version 7.1.3" | Set-Content (Join-Path $bDir 'metadata\ffprobe-version.txt') -Encoding UTF8
  "--enable-gpl`n--enable-version3" | Set-Content (Join-Path $bDir 'metadata\ffmpeg-configure-flags.txt') -Encoding UTF8

  if ($Mode -eq 'legacy-btbn') {
    Copy-Item (Join-Path $PSScriptRoot 'sidecar-manifest.json') (Join-Path $bDir 'metadata\sidecar-manifest.json') -Force
  }

  $defaultBuildconf = @"
  configuration:
    --enable-gpl
    --enable-version3
    --disable-nonfree
    --enable-zlib
    --enable-libx264
    --enable-libx265
    --enable-libvpx
    --enable-libmp3lame
    --enable-libopus
    --enable-libvorbis
    --enable-libdav1d
    --enable-ffnvcodec
    --enable-nvenc
    --enable-amf
    --enable-libvpl
"@
  $bc = if ($BuildconfOverride) { $BuildconfOverride } else { $defaultBuildconf }
  [System.IO.File]::WriteAllText((Join-Path $bDir 'metadata\ffmpeg-buildconf.txt'), $bc, [System.Text.UTF8Encoding]::new($false))

  if (-not $OmitBuildScript) {
    "#!/usr/bin/env bash" | Set-Content (Join-Path $bDir 'build-scripts\build-minimal-ffmpeg.sh') -Encoding UTF8
  }
  "{}" | Set-Content (Join-Path $bDir 'build-scripts\ffmpeg-build-sources.json') -Encoding UTF8
  "name: test" | Set-Content (Join-Path $bDir 'build-scripts\build-ffmpeg-windows.yml') -Encoding UTF8

  $includedSources = @()
  foreach ($s in $sourcesSpec.sources) {
    if ($s.id -eq $OmitSourceId) { continue }
    $tarDummy = Join-Path $bDir ("sources\" + $s.fileName)
    $licDummy = Join-Path $bDir ("licenses\" + $s.id + "-LICENSE.txt")
    if ($s.id -ne $OmitTarballId) {
      "dummy-$($s.id)" | Set-Content $tarDummy -Encoding ASCII
    }
    if ($s.id -ne $OmitLicenseId) {
      "license-$($s.id)" | Set-Content $licDummy -Encoding ASCII
    }
    $includedSources += [ordered]@{
      id = $s.id
      name = $s.name
      version = $s.version
      license = $s.license
      ffmpegEnableFlag = $s.ffmpegEnableFlag
      additionalEnableFlags = if ($s.PSObject.Properties['additionalEnableFlags']) { $s.additionalEnableFlags } else { @() }
      archivePath = "sources/$($s.fileName)"
      licenseArchivePath = "licenses/$($s.id)-LICENSE.txt"
      sha256 = $s.sha256
    }
  }

  $manifest = [ordered]@{
    schemaVersion = 2
    mode = $Mode
    releaseVersion = (Get-Content (Join-Path $root 'version.json') -Raw | ConvertFrom-Json).semver
    complianceStatus = $ComplianceStatus
    includedSources = $includedSources
    blockedGap = if ($ComplianceStatus -ne 'COMPLIANT_COMPLETE') { @{ reason = 'Synthetic blocked gap' } } else { $null }
  }
  $manifest | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $bDir 'source-manifest.json') -Encoding UTF8

  $archiveName = "$bundleRootName.tar.gz"
  $archivePath = Join-Path $outDir $archiveName
  & tar.exe -czf $archivePath -C $stageParent $bundleRootName
  if ($LASTEXITCODE -ne 0) { throw "tar failed for $CaseName" }

  $sha = Get-Sha256Hex $archivePath
  $shaWritten = if ($CorruptShaFile) { ('0' * 64) } else { $sha }
  "$shaWritten  $archiveName" | Set-Content "$archivePath.sha256" -Encoding ASCII

  $manifest['outputArchive'] = [ordered]@{
    fileName = $archiveName
    sizeBytes = (Get-Item $archivePath).Length
    sha256 = $sha
  }
  $manifest | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $outDir 'source-manifest.json') -Encoding UTF8

  return $outDir
}

function Invoke-Gate([string]$outDir, [string]$mode = 'minimal') {
  & powershell -ExecutionPolicy Bypass -File $verifyScript -Mode $mode -OutputDir $outDir -RequireArchive -FailOnBlockedCompliance *> $null
  return $LASTEXITCODE
}

$passed = 0
$failed = 0
function Assert-Exit([string]$name, [int]$actual, [int]$expected) {
  if ($actual -eq $expected) {
    Write-Host "  [PASS] $name (exit=$actual)" -ForegroundColor Green
    $script:passed++
  } else {
    Write-Host "  [FAIL] $name (expected exit=$expected, got exit=$actual)" -ForegroundColor Red
    $script:failed++
  }
}

try {
  Write-Host "=================================================================="
  Write-Host "  Corresponding Source Fail-Closed Gate Unit Tests"
  Write-Host "=================================================================="

  # 1. Valid complete minimal archive -> PASS (0)
  $d1 = New-SyntheticArchive -CaseName 'valid-complete'
  Assert-Exit '1. Complete valid minimal archive passes gate' (Invoke-Gate $d1 'minimal') 0

  # 2. Missing external lib in manifest (x265 active in -buildconf) -> FAIL (1)
  $d2 = New-SyntheticArchive -CaseName 'missing-x265-manifest' -OmitSourceId 'x265'
  Assert-Exit '2. Missing x265 from manifest fails gate' (Invoke-Gate $d2 'minimal') 1

  # 3. Extra unlisted external lib in -buildconf (--enable-libass) -> FAIL (1)
  $bcExtra = "  --enable-gpl`n  --enable-version3`n  --enable-libx264`n  --enable-libass"
  $d3 = New-SyntheticArchive -CaseName 'unlisted-libass' -BuildconfOverride $bcExtra
  Assert-Exit '3. Unlisted --enable-libass in -buildconf fails gate' (Invoke-Gate $d3 'minimal') 1

  # 4. --enable-nonfree in -buildconf -> FAIL (1)
  $bcNonfree = "  --enable-gpl`n  --enable-version3`n  --enable-nonfree`n  --enable-libx264"
  $d4 = New-SyntheticArchive -CaseName 'nonfree-flag' -BuildconfOverride $bcNonfree
  Assert-Exit '4. --enable-nonfree in -buildconf fails gate' (Invoke-Gate $d4 'minimal') 1

  # 5. Source tarball missing from .tar.gz -> FAIL (1)
  $d5 = New-SyntheticArchive -CaseName 'missing-tarball' -OmitTarballId 'dav1d'
  Assert-Exit '5. Missing dav1d tarball inside .tar.gz fails gate' (Invoke-Gate $d5 'minimal') 1

  # 6. Build script missing from .tar.gz -> FAIL (1)
  $d6 = New-SyntheticArchive -CaseName 'missing-build-script' -OmitBuildScript
  Assert-Exit '6. Missing build-minimal-ffmpeg.sh fails gate' (Invoke-Gate $d6 'minimal') 1

  # 7. Upstream license file missing from .tar.gz -> FAIL (1)
  $d7 = New-SyntheticArchive -CaseName 'missing-license' -OmitLicenseId 'x264'
  Assert-Exit '7. Missing x264-LICENSE.txt fails gate' (Invoke-Gate $d7 'minimal') 1

  # 8. Corrupted .sha256 sidecar -> FAIL (1)
  $d8 = New-SyntheticArchive -CaseName 'corrupt-sha' -CorruptShaFile
  Assert-Exit '8. Corrupted .sha256 sidecar fails gate' (Invoke-Gate $d8 'minimal') 1

  # 9. Missing transitive dependency (libogg missing while --enable-libvorbis active) -> FAIL (1)
  $d9 = New-SyntheticArchive -CaseName 'missing-transitive-libogg' -OmitSourceId 'libogg'
  Assert-Exit '9. Missing transitive libogg for libvorbis fails gate' (Invoke-Gate $d9 'minimal') 1

  # 10. Legacy BtbN BLOCKED archive fails when -FailOnBlockedCompliance -> FAIL (1)
  $d10 = New-SyntheticArchive -CaseName 'legacy-blocked' -Mode 'legacy-btbn' -ComplianceStatus 'BLOCKED_FOR_PUBLIC_GPLV3_DISTRIBUTION'
  Assert-Exit '10. Legacy BLOCKED archive fails strict release gate' (Invoke-Gate $d10 'legacy-btbn') 1

  Write-Host "`n=================================================================="
  Write-Host "  Gate Unit Tests: $passed passed, $failed failed"
  Write-Host "=================================================================="
  if ($failed -gt 0) { exit 1 }
  exit 0
} finally {
  if (Test-Path $testRoot) {
    Remove-Item -Path $testRoot -Recurse -Force -ErrorAction SilentlyContinue
  }
}
