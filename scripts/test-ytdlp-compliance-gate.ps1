<#
.SYNOPSIS
  Unit & negative-case validation suite for scripts/verify-ytdlp-compliance.ps1.
  Runs entirely in $env:TEMP with synthetic archives and cleans up after itself.
#>

$ErrorActionPreference = 'Stop'

$verifyScript = Join-Path $PSScriptRoot 'verify-ytdlp-compliance.ps1'
$spec = Get-Content (Join-Path $PSScriptRoot 'ytdlp-compliance-sources.json') -Raw -Encoding UTF8 | ConvertFrom-Json

$tempBase = if ($env:TEMP -and (Test-Path $env:TEMP)) { $env:TEMP } else { [System.IO.Path]::GetTempPath() }
$testRoot = Join-Path $tempBase ("jettkit-ytdlp-gate-tests-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $testRoot -Force | Out-Null

function Get-Sha256Hex([string]$filePath) {
  $sha = [System.Security.Cryptography.SHA256]::Create()
  try {
    $fs = [System.IO.File]::OpenRead($filePath)
    try { return ([System.BitConverter]::ToString($sha.ComputeHash($fs)) -replace '-', '').ToLowerInvariant() }
    finally { $fs.Dispose() }
  } finally { $sha.Dispose() }
}

function New-SyntheticYtdlpArchive {
  param(
    [string]$CaseName,
    [string]$OmitSourceId = '',
    [string]$OmitTarballId = '',
    [switch]$OmitThirdPartyNotices,
    [switch]$CorruptShaFile,
    [switch]$ForceAllProven,
    [switch]$DishonestComplete
  )

  $caseDir = Join-Path $testRoot $CaseName
  $stageParent = Join-Path $caseDir 'stage'
  $outDir = Join-Path $caseDir 'out'
  $bundleRootName = "JettKit-ytdlp-Compliance-Sources-$($spec.ytdlpVersion)"
  $bDir = Join-Path $stageParent $bundleRootName

  New-Item -ItemType Directory -Path (Join-Path $bDir 'sources'), (Join-Path $bDir 'licenses'), (Join-Path $bDir 'metadata'), $outDir -Force | Out-Null

  "status" | Set-Content (Join-Path $bDir 'YTDLP_COMPLIANCE_STATUS.md') -Encoding UTF8
  Copy-Item (Join-Path $PSScriptRoot 'ytdlp-compliance-sources.json') (Join-Path $bDir 'metadata\ytdlp-compliance-sources.json') -Force
  if (-not $OmitThirdPartyNotices) {
    "THIRD-PARTY LICENSES" | Set-Content (Join-Path $bDir 'licenses\yt-dlp-THIRD_PARTY_LICENSES.txt') -Encoding UTF8
  }

  $includedSources = @()
  foreach ($s in $spec.sources) {
    if ($s.id -eq $OmitSourceId) { continue }
    $tarDummy = Join-Path $bDir ("sources\" + $s.fileName)
    if ($s.id -ne $OmitTarballId) {
      "dummy-$($s.id)" | Set-Content $tarDummy -Encoding ASCII
    }
    $prov = if ($ForceAllProven) { 'PROVEN' } else { $s.provenanceStatus }
    $includedSources += [ordered]@{
      id = $s.id
      name = $s.name
      version = $s.version
      license = $s.license
      provenanceStatus = $prov
      archivePath = "sources/$($s.fileName)"
      sha256 = $s.sha256
    }
  }

  $extraComps = if ($ForceAllProven) { @() } else { $spec.additionalBundledComponents }
  $overall = if ($ForceAllProven -or $DishonestComplete) { 'COMPLIANT_COMPLETE' } else { 'PARTIAL_UPSTREAM_BINARY_PROVENANCE' }

  $manifest = [ordered]@{
    schemaVersion = 1
    ytdlpVersion = $spec.ytdlpVersion
    ytdlpBinarySha256 = $spec.ytdlpBinarySha256
    overallComplianceStatus = $overall
    includedSources = $includedSources
    additionalBundledComponents = $extraComps
  }
  $manifest | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $bDir 'ytdlp-compliance-manifest.json') -Encoding UTF8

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
  $manifest | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $outDir 'ytdlp-compliance-manifest.json') -Encoding UTF8

  return $outDir
}

function Invoke-YtdlpGate([string]$outDir, [switch]$StrictUnproven) {
  $argsList = @('-ExecutionPolicy', 'Bypass', '-File', $verifyScript, '-OutputDir', $outDir, '-RequireArchive')
  if ($StrictUnproven) { $argsList += '-FailOnUnprovenBinary' }
  & powershell @argsList *> $null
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
  Write-Host "  yt-dlp Compliance Gate Unit Tests"
  Write-Host "=================================================================="

  # 1. Valid honest PARTIAL archive passes non-strict integrity gate -> PASS (0)
  $d1 = New-SyntheticYtdlpArchive -CaseName 'valid-partial'
  Assert-Exit '1. Valid honest PARTIAL archive passes integrity gate' (Invoke-YtdlpGate $d1) 0

  # 2. Same honest PARTIAL archive FAILS strict -FailOnUnprovenBinary gate -> FAIL (1)
  Assert-Exit '2. PARTIAL/UNPROVEN archive fails strict -FailOnUnprovenBinary gate' (Invoke-YtdlpGate $d1 -StrictUnproven) 1

  # 3. Missing mutagen source from manifest -> FAIL (1)
  $d3 = New-SyntheticYtdlpArchive -CaseName 'missing-mutagen' -OmitSourceId 'mutagen'
  Assert-Exit '3. Missing mutagen from manifest fails gate' (Invoke-YtdlpGate $d3) 1

  # 4. Missing certifi tarball inside .tar.gz -> FAIL (1)
  $d4 = New-SyntheticYtdlpArchive -CaseName 'missing-certifi-tarball' -OmitTarballId 'certifi'
  Assert-Exit '4. Missing certifi tarball inside .tar.gz fails gate' (Invoke-YtdlpGate $d4) 1

  # 5. Missing THIRD_PARTY_LICENSES.txt -> FAIL (1)
  $d5 = New-SyntheticYtdlpArchive -CaseName 'missing-tpl' -OmitThirdPartyNotices
  Assert-Exit '5. Missing THIRD_PARTY_LICENSES.txt fails gate' (Invoke-YtdlpGate $d5) 1

  # 6. Corrupted .sha256 sidecar -> FAIL (1)
  $d6 = New-SyntheticYtdlpArchive -CaseName 'corrupt-sha' -CorruptShaFile
  Assert-Exit '6. Corrupted .sha256 sidecar fails gate' (Invoke-YtdlpGate $d6) 1

  # 7. Dishonest COMPLIANT_COMPLETE while components are PARTIAL/UNPROVEN -> FAIL (1)
  $d7 = New-SyntheticYtdlpArchive -CaseName 'dishonest-complete' -DishonestComplete
  Assert-Exit '7. Dishonest COMPLIANT_COMPLETE with unproven binaries fails gate' (Invoke-YtdlpGate $d7) 1

  # 8. Synthetic 100% PROVEN archive passes strict -FailOnUnprovenBinary gate -> PASS (0)
  $d8 = New-SyntheticYtdlpArchive -CaseName 'synthetic-all-proven' -ForceAllProven
  Assert-Exit '8. Synthetic 100% PROVEN archive passes strict gate' (Invoke-YtdlpGate $d8 -StrictUnproven) 0

  Write-Host "`n=================================================================="
  Write-Host "  yt-dlp Gate Unit Tests: $passed passed, $failed failed"
  Write-Host "=================================================================="
  if ($failed -gt 0) { exit 1 }
  exit 0
} finally {
  if (Test-Path $testRoot) {
    Remove-Item -Path $testRoot -Recurse -Force -ErrorAction SilentlyContinue
  }
}
