<#
.SYNOPSIS
  Verifies yt-dlp composite executable compliance metadata, archive SHA-256,
  ytdlp-compliance-manifest.json, required copyleft/notice sources, and honest
  provenance classification (PROVEN vs PARTIAL_UPSTREAM_BINARY vs UNPROVEN_UPSTREAM_BINARY).

.PARAMETER OutputDir
  Directory containing JettKit-ytdlp-Compliance-Sources-*.tar.gz, .sha256, and ytdlp-compliance-manifest.json.

.PARAMETER ValidateOnly
  Validates repository metadata (ytdlp-compliance-sources.json + sidecar-manifest.json) and,
  if an archive exists in OutputDir, verifies it.

.PARAMETER RequireArchive
  Fails if the archive, .sha256, or ytdlp-compliance-manifest.json is missing.

.PARAMETER FailOnUnprovenBinary
  Strict fail-closed gate: fails if overallComplianceStatus is not COMPLIANT_COMPLETE or
  if any component has PARTIAL_UPSTREAM_BINARY or UNPROVEN_UPSTREAM_BINARY provenance.
#>

param(
  [string]$OutputDir = (Join-Path $PSScriptRoot '..\dist-compliance'),
  [switch]$ValidateOnly,
  [switch]$RequireArchive,
  [switch]$FailOnUnprovenBinary
)

$ErrorActionPreference = 'Stop'

$specPath = Join-Path $PSScriptRoot 'ytdlp-compliance-sources.json'
$sidecarManifestPath = Join-Path $PSScriptRoot 'sidecar-manifest.json'

function Get-Sha256Hex([string]$filePath) {
  $sha = [System.Security.Cryptography.SHA256]::Create()
  try {
    $fs = [System.IO.File]::OpenRead($filePath)
    try {
      $bytes = $sha.ComputeHash($fs)
      return ([System.BitConverter]::ToString($bytes) -replace '-', '').ToLowerInvariant()
    } finally {
      $fs.Dispose()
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
Write-Host "  JettKit yt-dlp Compliance Verification Gate"
Write-Host "=================================================================="

if (-not (Test-Path $specPath)) { Fail "Missing scripts/ytdlp-compliance-sources.json"; exit 1 }
if (-not (Test-Path $sidecarManifestPath)) { Fail "Missing scripts/sidecar-manifest.json"; exit 1 }

$spec = Get-Content $specPath -Raw -Encoding UTF8 | ConvertFrom-Json
$sidecarManifest = Get-Content $sidecarManifestPath -Raw -Encoding UTF8 | ConvertFrom-Json

$ytdlpComp = $sidecarManifest.components | Where-Object { $_.id -eq 'yt-dlp' } | Select-Object -First 1
if (-not $ytdlpComp) {
  Fail "Missing yt-dlp component in scripts/sidecar-manifest.json"
} else {
  $sidecarSha = $ytdlpComp.files[0].sha256.ToLowerInvariant()
  if ($sidecarSha -ne $spec.ytdlpBinarySha256.ToLowerInvariant()) {
    Fail "yt-dlp.exe SHA-256 mismatch between ytdlp-compliance-sources.json and sidecar-manifest.json"
  } else {
    Pass "Pinned yt-dlp.exe SHA-256 matches sidecar-manifest.json ($sidecarSha)"
  }
}

# Validate required copyleft & core entries exist in pinned spec
$requiredIds = @('yt-dlp', 'mutagen', 'certifi', 'pyinstaller')
foreach ($reqId in $requiredIds) {
  $entry = $spec.sources | Where-Object { $_.id -eq $reqId } | Select-Object -First 1
  if (-not $entry) {
    Fail "Pinned spec missing required component: $reqId"
  } elseif ($entry.sha256 -notmatch '^[0-9a-fA-F]{64}$') {
    Fail "Pinned spec has invalid SHA-256 for: $reqId"
  } else {
    Pass "Spec pins $reqId ($($entry.version), $($entry.license), status=$($entry.provenanceStatus))"
  }
}

$bundleRootName = "JettKit-ytdlp-Compliance-Sources-$($spec.ytdlpVersion)"
$archiveName = "$bundleRootName.tar.gz"
$archivePath = Join-Path $OutputDir $archiveName
$shaFilePath = "$archivePath.sha256"
$manifestPath = Join-Path $OutputDir 'ytdlp-compliance-manifest.json'

$hasArchive = (Test-Path $archivePath) -and (Test-Path $shaFilePath) -and (Test-Path $manifestPath)
if (-not $hasArchive) {
  if ($RequireArchive -or (-not $ValidateOnly)) {
    Fail "yt-dlp compliance archive artifacts not found in $OutputDir ($archiveName, .sha256, ytdlp-compliance-manifest.json)."
  } else {
    Write-Host "  [INFO] No generated archive in $OutputDir (-ValidateOnly mode; repo metadata checks passed)."
    if ($FailOnUnprovenBinary -and $spec.overallComplianceStatus -ne 'COMPLIANT_COMPLETE') {
      Fail "-FailOnUnprovenBinary is set and spec overallComplianceStatus is $($spec.overallComplianceStatus)"
    }
  }
} else {
  Write-Host "`nVerifying yt-dlp compliance archive in $OutputDir..."

  $actualSha = Get-Sha256Hex $archivePath
  $expectedSha = ((Get-Content $shaFilePath -Raw -Encoding UTF8).Trim() -split '\s+')[0].ToLowerInvariant()
  if ($actualSha -ne $expectedSha) {
    Fail "Archive SHA-256 mismatch: actual=$actualSha vs .sha256=$expectedSha"
  } else {
    Pass "Archive SHA-256 matches $archiveName.sha256 ($actualSha)"
  }

  $manifest = Get-Content $manifestPath -Raw -Encoding UTF8 | ConvertFrom-Json
  if (-not $manifest.outputArchive -or $manifest.outputArchive.sha256.ToLowerInvariant() -ne $actualSha) {
    Fail "Manifest outputArchive.sha256 mismatch against actual archive"
  } else {
    Pass "Manifest outputArchive.sha256 matches actual archive"
  }

  $tarEntries = @(& tar.exe -tzf $archivePath)
  if ($LASTEXITCODE -ne 0) {
    Fail "tar.exe -tzf failed on $archivePath (exit=$LASTEXITCODE)"
  } else {
    $tarSet = New-Object 'System.Collections.Generic.HashSet[string]'
    foreach ($e in $tarEntries) { [void]$tarSet.Add(($e -replace '^\./', '')) }

    $requiredStatic = @(
      "$bundleRootName/ytdlp-compliance-manifest.json",
      "$bundleRootName/YTDLP_COMPLIANCE_STATUS.md",
      "$bundleRootName/licenses/yt-dlp-THIRD_PARTY_LICENSES.txt",
      "$bundleRootName/metadata/ytdlp-compliance-sources.json"
    )
    foreach ($req in $requiredStatic) {
      if ($tarSet.Contains($req)) { Pass "Archive contains $req" }
      else { Fail "Archive missing required file: $req" }
    }

    # Check required copyleft & core sources in manifest + tarball
    foreach ($reqId in $requiredIds) {
      $mEntry = $manifest.includedSources | Where-Object { $_.id -eq $reqId } | Select-Object -First 1
      if (-not $mEntry) {
        Fail "Manifest missing required source entry: $reqId"
        continue
      }
      if ($mEntry.sha256 -notmatch '^[0-9a-fA-F]{64}$') {
        Fail "Invalid SHA-256 in manifest for $reqId"
      }
      $expectedTarPath = "$bundleRootName/$($mEntry.archivePath)"
      if (-not $tarSet.Contains($expectedTarPath)) {
        Fail "Archive missing source tarball for ${reqId}: $expectedTarPath"
      } else {
        Pass "Verified $reqId ($($mEntry.version)) [tarball + SHA-256 + provenance=$($mEntry.provenanceStatus)]"
      }
    }

    # Check honest provenance status
    $allowedStatuses = @('PROVEN', 'PARTIAL_UPSTREAM_BINARY', 'UNPROVEN_UPSTREAM_BINARY', 'SYSTEM_RUNTIME_PROPRIETARY_NOTICE')
    $unprovenFound = New-Object System.Collections.Generic.List[string]
    $allComps = New-Object System.Collections.Generic.List[object]
    if ($manifest.includedSources) {
      foreach ($item in @($manifest.includedSources)) {
        if ($item -and $item.PSObject.Properties['id'] -and -not [string]::IsNullOrWhiteSpace($item.id)) {
          $allComps.Add($item)
        }
      }
    }
    if ($manifest.additionalBundledComponents) {
      foreach ($item in @($manifest.additionalBundledComponents)) {
        if ($item -and $item.PSObject.Properties['id'] -and -not [string]::IsNullOrWhiteSpace($item.id)) {
          $allComps.Add($item)
        }
      }
    }
    foreach ($c in $allComps) {
      if ($allowedStatuses -notcontains $c.provenanceStatus) {
        Fail "Invalid provenanceStatus '$($c.provenanceStatus)' for component '$($c.id)'"
      }
      if ($c.provenanceStatus -in @('PARTIAL_UPSTREAM_BINARY', 'UNPROVEN_UPSTREAM_BINARY')) {
        $unprovenFound.Add("$($c.id) ($($c.provenanceStatus))")
      }
    }

    Write-Host "`n  Overall Compliance Status : $($manifest.overallComplianceStatus)"
    if ($unprovenFound.Count -gt 0 -and $manifest.overallComplianceStatus -eq 'COMPLIANT_COMPLETE') {
      Fail "Dishonest complianceStatus: marked COMPLIANT_COMPLETE while $($unprovenFound.Count) component(s) are PARTIAL/UNPROVEN"
    }
    if ($FailOnUnprovenBinary) {
      if ($manifest.overallComplianceStatus -ne 'COMPLIANT_COMPLETE' -or $unprovenFound.Count -gt 0) {
        Fail "-FailOnUnprovenBinary is set: $($unprovenFound.Count) component(s) lack full binary-to-source provenance: $($unprovenFound -join ', ')"
      } else {
        Pass "Strict -FailOnUnprovenBinary gate PASSED (100% PROVEN)"
      }
    }
  }
}

Write-Host "`n=================================================================="
Write-Host "  yt-dlp Compliance Verification Failures: $failures"
Write-Host "=================================================================="
if ($failures -gt 0) { exit 1 }
exit 0
