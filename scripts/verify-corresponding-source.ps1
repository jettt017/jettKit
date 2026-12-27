<#
.SYNOPSIS
  Verifies JettKit GPLv3 Corresponding Source artifacts (archive SHA-256, .sha256 sidecar,
  source-manifest.json schema & pinned source entries, tarball contents, and compliance status).

.PARAMETER OutputDir
  Directory containing JettKit-FFmpeg-Corresponding-Source-{version}.tar.gz, .sha256, and source-manifest.json.
  Default: dist-compliance

.PARAMETER ValidateOnly
  Validates repository metadata (version.json, scripts/sidecar-manifest.json, licenses/LICENSE.GPLv3)
  and, if present in OutputDir, verifies the generated Corresponding Source artifacts.

.PARAMETER RequireArchive
  Fails with non-zero exit code if the generated .tar.gz / .sha256 / source-manifest.json
  are missing in OutputDir.

.PARAMETER FailOnBlockedCompliance
  Optional strict public-release gate: fails if source-manifest.json reports a BLOCKED
  compliance status (e.g. PARTIAL / BLOCKED_FOR_PUBLIC_GPLV3_DISTRIBUTION).
#>

param(
  [string]$OutputDir = (Join-Path $PSScriptRoot '..\dist-compliance'),
  [switch]$ValidateOnly,
  [switch]$RequireArchive,
  [switch]$FailOnBlockedCompliance
)

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$versionPath = Join-Path $root 'version.json'
$sidecarManifestPath = Join-Path $PSScriptRoot 'sidecar-manifest.json'
$gplLicensePath = Join-Path $root 'licenses\LICENSE.GPLv3'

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

$failures = 0
function Fail([string]$msg) {
  Write-Host "  [FAIL] $msg" -ForegroundColor Red
  $script:failures++
}
function Pass([string]$msg) {
  Write-Host "  [PASS] $msg" -ForegroundColor Green
}

Write-Host "=================================================================="
Write-Host "  JettKit GPLv3 Corresponding Source Verification Gate"
Write-Host "=================================================================="

# 1. Repository metadata checks
if (-not (Test-Path $versionPath)) { Fail "Missing version.json"; exit 1 }
if (-not (Test-Path $sidecarManifestPath)) { Fail "Missing scripts/sidecar-manifest.json"; exit 1 }
if (-not (Test-Path $gplLicensePath)) { Fail "Missing licenses/LICENSE.GPLv3"; exit 1 }

$versionJson = Get-Content $versionPath -Raw | ConvertFrom-Json
$releaseVersion = $versionJson.semver
$sidecarManifest = Get-Content $sidecarManifestPath -Raw | ConvertFrom-Json
$ffmpegComponent = $sidecarManifest.components | Where-Object { $_.id -eq 'ffmpeg-btbn-gpl-shared' } | Select-Object -First 1

if (-not $ffmpegComponent) {
  Fail "Missing ffmpeg-btbn-gpl-shared entry in scripts/sidecar-manifest.json"
} else {
  Pass "Pinned FFmpeg component found: $($ffmpegComponent.version) ($($ffmpegComponent.files.Count) binary files)"
}

$gplSize = (Get-Item $gplLicensePath).Length
if ($gplSize -lt 30000) {
  Fail "licenses/LICENSE.GPLv3 appears truncated ($gplSize bytes)"
} else {
  Pass "Full GPLv3 license text present ($gplSize bytes)"
}

# 2. Check generated Corresponding Source artifacts
$bundleRootName = "JettKit-FFmpeg-Corresponding-Source-$releaseVersion"
$archiveName = "$bundleRootName.tar.gz"
$archivePath = Join-Path $OutputDir $archiveName
$shaFilePath = "$archivePath.sha256"
$manifestPath = Join-Path $OutputDir 'source-manifest.json'

$hasArchive = (Test-Path $archivePath) -and (Test-Path $shaFilePath) -and (Test-Path $manifestPath)

if (-not $hasArchive) {
  if ($RequireArchive -or (-not $ValidateOnly)) {
    Fail "Corresponding Source artifacts not found in $OutputDir. Run scripts/prepare-corresponding-source.ps1 first."
  } else {
    Write-Host "  [INFO] No generated archive in $OutputDir (-ValidateOnly mode; repo metadata checks passed)."
  }
} else {
  Write-Host "`nVerifying generated Corresponding Source artifacts in $OutputDir..."
  $actualSha = Get-Sha256Hex $archivePath
  $shaLine = (Get-Content $shaFilePath -Raw).Trim()
  $expectedShaFromFile = ($shaLine -split '\s+')[0].ToLowerInvariant()
  if ($actualSha -ne $expectedShaFromFile) {
    Fail "SHA-256 mismatch between $archiveName ($actualSha) and .sha256 file ($expectedShaFromFile)"
  } else {
    Pass "Archive SHA-256 matches $archiveName.sha256 ($actualSha)"
  }

  $manifest = Get-Content $manifestPath -Raw | ConvertFrom-Json
  if ($manifest.releaseVersion -ne $releaseVersion) {
    Fail "Manifest releaseVersion ($($manifest.releaseVersion)) != version.json ($releaseVersion)"
  } else {
    Pass "Manifest releaseVersion matches $releaseVersion"
  }

  if ($manifest.outputArchive.sha256.ToLowerInvariant() -ne $actualSha) {
    Fail "Manifest outputArchive.sha256 ($($manifest.outputArchive.sha256)) != actual archive SHA-256 ($actualSha)"
  } else {
    Pass "Manifest outputArchive.sha256 matches actual archive"
  }

  if ($manifest.binaryProvenance.ffmpegVersion -ne $ffmpegComponent.version) {
    Fail "Manifest ffmpegVersion ($($manifest.binaryProvenance.ffmpegVersion)) != sidecar-manifest.json ($($ffmpegComponent.version))"
  } else {
    Pass "Manifest ffmpegVersion matches sidecar-manifest.json ($($ffmpegComponent.version))"
  }

  # Inspect tarball contents
  $tarEntries = & tar.exe -tzf $archivePath
  if ($LASTEXITCODE -ne 0) {
    Fail "tar.exe -tzf failed on $archivePath (exit=$LASTEXITCODE)"
  } else {
    $requiredEntries = @(
      "$bundleRootName/LICENSE.GPLv3",
      "$bundleRootName/source-manifest.json",
      "$bundleRootName/CORRESPONDING_SOURCE_STATUS.md",
      "$bundleRootName/metadata/sidecar-manifest.json"
    )
    foreach ($src in $manifest.includedSources) {
      $requiredEntries += "$bundleRootName/$($src.archivePath)"
    }
    foreach ($req in $requiredEntries) {
      if ($tarEntries -contains $req) {
        Pass "Archive contains $req"
      } else {
        Fail "Archive missing required entry: $req"
      }
    }
  }

  Write-Host "`nCompliance Status : $($manifest.complianceStatus)"
  if ($manifest.complianceStatus -ne 'COMPLETE') {
    Write-Warning "BLOCKED FOR PUBLIC GPLv3 RELEASE: $($manifest.blockedGap.reason)"
    if ($FailOnBlockedCompliance) {
      Fail "-FailOnBlockedCompliance is set and complianceStatus is $($manifest.complianceStatus)"
    }
  }
}

Write-Host "`n=================================================================="
Write-Host "  Verification Failures: $failures"
Write-Host "=================================================================="

if ($failures -gt 0) { exit 1 }
exit 0
