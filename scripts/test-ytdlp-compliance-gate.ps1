<#
.SYNOPSIS
  Unit & negative-case validation suite for scripts/verify-ytdlp-compliance.ps1.
  Covers:
    - Custom Minimal profile (default): 1 positive + all 9 mandatory negative tests:
      (1) Missing source archive, (2) Invalid checksum, (3) Missing dependency license,
      (4) Unknown bundled dependency, (5) Incorrect binary version, (6) Source-to-binary mismatch,
      (7) Missing notices, (8) Invalid build provenance, (9) Unverified executable.
    - Upstream legacy rollback profile: 5 regression tests preserving existing fail-closed rules.
  Runs entirely in $env:TEMP and cleans up after itself.
#>

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$realSidecarManifest = Get-Content (Join-Path $PSScriptRoot 'sidecar-manifest.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$realBuildSpec = Get-Content (Join-Path $PSScriptRoot 'ytdlp-build-sources.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$realUpstreamSpec = Get-Content (Join-Path $PSScriptRoot 'ytdlp-compliance-sources.json') -Raw -Encoding UTF8 | ConvertFrom-Json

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

function New-SyntheticCustomMinimalCase {
  param(
    [string]$CaseName,
    [switch]$OmitSourceArchive,
    [switch]$CorruptChecksum,
    [switch]$MissingDependencyLicense,
    [switch]$UnknownBundledDependency,
    [switch]$IncorrectBinaryVersion,
    [switch]$SourceToBinaryMismatch,
    [switch]$OmitNotices,
    [switch]$InvalidBuildProvenance,
    [switch]$UnverifiedExecutable
  )

  $caseDir = Join-Path $testRoot ("cm-" + $CaseName)
  $scriptsDir = Join-Path $caseDir 'scripts'
  $outDir = Join-Path $caseDir 'out'
  $stageDir = Join-Path $caseDir 'stage'
  $sidecarDir = Join-Path $caseDir 'sidecars'
  New-Item -ItemType Directory -Path $scriptsDir, $outDir, (Join-Path $stageDir 'sources'), (Join-Path $stageDir 'licenses'), (Join-Path $stageDir 'scripts'), $sidecarDir -Force | Out-Null

  # Copy verify script & manifests into isolated test repo
  Copy-Item (Join-Path $PSScriptRoot 'verify-ytdlp-compliance.ps1') (Join-Path $scriptsDir 'verify-ytdlp-compliance.ps1') -Force
  Copy-Item (Join-Path $PSScriptRoot 'ytdlp-build-sources.json') (Join-Path $scriptsDir 'ytdlp-build-sources.json') -Force
  Copy-Item (Join-Path $PSScriptRoot 'ytdlp-compliance-sources.json') (Join-Path $scriptsDir 'ytdlp-compliance-sources.json') -Force

  $cmProf = $realSidecarManifest.ytDlpProfiles.'custom-minimal'
  $pinnedExeSha = $cmProf.files[0].sha256.ToLowerInvariant()

  # Populate dummy source tarballs matching ytdlp-build-sources.json
  $srcFiles = @($realBuildSpec.ytdlp.fileName, $realBuildSpec.pythonRuntime.fileName)
  foreach ($p in $realBuildSpec.runtimePackages) { $srcFiles += $p.sdistFileName }
  foreach ($t in $realBuildSpec.buildTools) { $srcFiles += $t.sdistFileName }
  foreach ($sf in $srcFiles) {
    "src-$sf" | Set-Content (Join-Path $stageDir "sources\$sf") -Encoding ASCII
  }

  # Populate required notices in archive unless omitted (Negative test #7)
  $noticeFiles = @('THIRD_PARTY_LICENSES.txt', 'LICENSE.MPL-2.0.txt', 'LICENSE.APACHE-2.0.txt', 'LICENSE.PYINSTALLER.txt', 'LICENSE.GPLv2.txt')
  foreach ($nf in $noticeFiles) {
    if ($OmitNotices -and $nf -eq 'THIRD_PARTY_LICENSES.txt') { continue }
    "notice-$nf" | Set-Content (Join-Path $stageDir "licenses\$nf") -Encoding UTF8
  }

  $archiveName = 'JettKit-ytdlp-Minimal-Source-Archive.tar.gz'
  $archivePath = Join-Path $outDir $archiveName
  & tar.exe -czf $archivePath -C $stageDir .
  if ($LASTEXITCODE -ne 0) { throw "tar failed for $CaseName" }
  $archiveSha = Get-Sha256Hex $archivePath

  # Write sidecar-manifest.json with synthetic archive SHA pinned
  $manifestCopy = Get-Content (Join-Path $PSScriptRoot 'sidecar-manifest.json') -Raw -Encoding UTF8 | ConvertFrom-Json
  $manifestCopy.ytDlpProfiles.'custom-minimal'.sourceArchiveSha256 = $archiveSha
  $manifestCopy | ConvertTo-Json -Depth 12 | Set-Content (Join-Path $scriptsDir 'sidecar-manifest.json') -Encoding UTF8

  # Write .sha256 & source-manifest.json
  $writtenSha = if ($CorruptChecksum) { '0' * 64 } else { $archiveSha }
  "$writtenSha  $archiveName" | Set-Content "$archivePath.sha256" -Encoding ASCII

  $srcManifest = [ordered]@{
    schemaVersion = 1
    profile = $realBuildSpec.profile
    ytdlpVersion = $cmProf.version
    ytdlpCommit = $cmProf.ytdlpCommit
    outputArchive = [ordered]@{ fileName = $archiveName; sha256 = $writtenSha }
  }
  $srcManifest | ConvertTo-Json -Depth 8 | Set-Content (Join-Path $outDir 'source-manifest.json') -Encoding UTF8

  if ($OmitSourceArchive) {
    Remove-Item -Path $archivePath -Force
  }

  # build-provenance.json (Negative tests #5, #6, #8)
  $provRunId = if ($InvalidBuildProvenance) { '99999999999' } else { $cmProf.githubRunId }
  $provRepro = if ($InvalidBuildProvenance) { $false } else { $true }
  $provVer   = if ($IncorrectBinaryVersion) { '2025.01.01' } else { $cmProf.version }
  $provShaA  = if ($SourceToBinaryMismatch) { 'f' * 64 } else { $pinnedExeSha }
  $prov = [ordered]@{
    schemaVersion = 1
    profile = $realBuildSpec.profile
    builder = [ordered]@{
      githubRepository = $cmProf.githubRepo
      githubRunId = $provRunId
      githubWorkflow = $cmProf.buildWorkflow
      githubSha = $cmProf.githubSha
    }
    inputs = [ordered]@{
      ytdlpVersion = $provVer
      ytdlpCommit = $cmProf.ytdlpCommit
      ytdlpTarballSha256 = $realBuildSpec.ytdlp.sha256
      pythonVersion = $cmProf.pythonVersion
      opensslVersion = $cmProf.opensslVersion
      pyinstallerVersion = $cmProf.pyinstallerVersion
      upxEnabled = $false
    }
    outputs = [ordered]@{
      buildA = [ordered]@{ sha256 = $provShaA }
      buildB = [ordered]@{ sha256 = $pinnedExeSha }
      reproducibility = [ordered]@{
        sha256Identical = $provRepro
        reproducibilityClassification = if ($provRepro) { 'BYTE_FOR_BYTE_REPRODUCIBLE' } else { 'REPEATABLE_NON_IDENTICAL_BYTES' }
      }
    }
  }
  $prov | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $outDir 'build-provenance.json') -Encoding UTF8

  # binary-to-source-mapping.json (Negative test #6)
  $mappings = @(
    [ordered]@{ component = 'yt-dlp'; sourceArchiveFile = $realBuildSpec.ytdlp.fileName; sourceSha256 = $realBuildSpec.ytdlp.sha256 },
    [ordered]@{ component = 'cpython'; sourceArchiveFile = $realBuildSpec.pythonRuntime.fileName; sourceSha256 = $realBuildSpec.pythonRuntime.sha256 }
  )
  foreach ($p in $realBuildSpec.runtimePackages) {
    $mappings += [ordered]@{ component = $p.name; sourceArchiveFile = $p.sdistFileName; sourceSha256 = $p.sdistSha256 }
  }
  $bmap = [ordered]@{
    schemaVersion = 1
    targetBinary = 'yt-dlp.exe'
    targetSha256 = if ($SourceToBinaryMismatch) { 'e' * 64 } else { $pinnedExeSha }
    mappings = $mappings
  }
  $bmap | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $outDir 'binary-to-source-mapping.json') -Encoding UTF8

  # license-inventory.json (Negative tests #3, #4)
  $licComps = @(
    [ordered]@{ id = 'yt-dlp'; license = 'Unlicense'; provenanceStatus = 'PROVEN_SOURCE_BUILT' },
    [ordered]@{ id = 'cpython'; license = 'PSF-2.0'; provenanceStatus = 'UPSTREAM_OFFICIAL_RUNTIME_BINARY' },
    [ordered]@{ id = 'openssl'; license = 'Apache-2.0'; provenanceStatus = 'UPSTREAM_OFFICIAL_RUNTIME_BINARY' },
    [ordered]@{ id = 'pyinstaller-bootloader'; license = 'GPL-2.0-or-later WITH Bootloader-exception'; provenanceStatus = 'PROVEN_PINNED_PYPI_WHEEL_WITH_SDIST' },
    [ordered]@{ id = 'microsoft-crt'; license = 'Microsoft Distributable Code Terms'; provenanceStatus = 'SYSTEM_RUNTIME_PROPRIETARY_NOTICE' }
  )
  foreach ($p in $realBuildSpec.runtimePackages) {
    $licVal = if ($MissingDependencyLicense -and $p.id -eq 'requests') { '' } else { $p.license }
    $licComps += [ordered]@{
      id = $p.id
      license = $licVal
      provenanceStatus = if ($p.nativeExtension) { 'PROVEN_PINNED_PYPI_WHEEL_WITH_SDIST' } else { 'PROVEN_PURE_PYTHON_WITH_SDIST' }
    }
  }
  if ($UnknownBundledDependency) {
    $licComps += [ordered]@{ id = 'mystery-unapproved-pkg'; license = 'MIT'; provenanceStatus = 'PROVEN_PURE_PYTHON_WITH_SDIST' }
  }
  $licInv = [ordered]@{
    schemaVersion = 1
    strongCopyleftRuntimePresent = $false
    mutagenPresent = $false
    openssl11Present = $false
    openssl3Apache20Present = $true
    components = $licComps
  }
  $licInv | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $outDir 'license-inventory.json') -Encoding UTF8

  # inspection-report.json (Negative test #4)
  $distInfos = @('certifi-2026.11.20.dist-info', 'requests-2.34.2.dist-info')
  if ($UnknownBundledDependency) {
    $distInfos += 'mystery_unapproved_pkg-1.0.0.dist-info'
  }
  $insp = [ordered]@{
    buildA = [ordered]@{ sha256 = $pinnedExeSha; distInfos = $distInfos }
    forbiddenChecks = [ordered]@{ passed = $true; hits = @() }
    requiredChecks = [ordered]@{ passed = $true }
    allPassed = $true
  }
  $insp | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $outDir 'inspection-report.json') -Encoding UTF8

  # sbom.cdx.json (Negative tests #3, #5, #6)
  $sbomComps = @()
  foreach ($p in $realBuildSpec.runtimePackages) {
    $sbomComps += [ordered]@{
      type = 'library'
      name = $p.name
      version = $p.version
      licenses = if ($MissingDependencyLicense -and $p.id -eq 'requests') { @() } else { @([ordered]@{ expression = $p.license }) }
    }
  }
  $sbom = [ordered]@{
    bomFormat = 'CycloneDX'
    specVersion = '1.5'
    metadata = [ordered]@{
      component = [ordered]@{
        type = 'application'
        name = 'jettkit-yt-dlp-minimal'
        version = $provVer
        hashes = @([ordered]@{ alg = 'SHA-256'; content = $pinnedExeSha })
      }
    }
    components = $sbomComps
  }
  $sbom | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $outDir 'sbom.cdx.json') -Encoding UTF8

  # Optional tampered executable (Negative test #9)
  $useSidecarDir = ''
  if ($UnverifiedExecutable) {
    'UNVERIFIED-TAMPERED-BINARY' | Set-Content (Join-Path $sidecarDir 'yt-dlp.exe') -Encoding ASCII
    $useSidecarDir = $sidecarDir
  }

  return [pscustomobject]@{
    VerifyScript = (Join-Path $scriptsDir 'verify-ytdlp-compliance.ps1')
    OutDir       = $outDir
    SidecarDir   = $useSidecarDir
  }
}

function New-SyntheticUpstreamCase {
  param(
    [string]$CaseName,
    [string]$OmitSourceId = '',
    [switch]$CorruptShaFile,
    [switch]$DishonestComplete
  )
  $caseDir = Join-Path $testRoot ("up-" + $CaseName)
  $stageParent = Join-Path $caseDir 'stage'
  $outDir = Join-Path $caseDir 'out'
  $bundleRootName = "JettKit-ytdlp-Compliance-Sources-$($realUpstreamSpec.ytdlpVersion)"
  $bDir = Join-Path $stageParent $bundleRootName
  New-Item -ItemType Directory -Path (Join-Path $bDir 'sources'), (Join-Path $bDir 'licenses'), (Join-Path $bDir 'metadata'), $outDir -Force | Out-Null

  "status" | Set-Content (Join-Path $bDir 'YTDLP_COMPLIANCE_STATUS.md') -Encoding UTF8
  Copy-Item (Join-Path $PSScriptRoot 'ytdlp-compliance-sources.json') (Join-Path $bDir 'metadata\ytdlp-compliance-sources.json') -Force
  "THIRD-PARTY LICENSES" | Set-Content (Join-Path $bDir 'licenses\yt-dlp-THIRD_PARTY_LICENSES.txt') -Encoding UTF8

  $includedSources = @()
  foreach ($s in $realUpstreamSpec.sources) {
    if ($s.id -eq $OmitSourceId) { continue }
    "dummy-$($s.id)" | Set-Content (Join-Path $bDir ("sources\" + $s.fileName)) -Encoding ASCII
    $includedSources += [ordered]@{
      id = $s.id; name = $s.name; version = $s.version; license = $s.license
      provenanceStatus = $s.provenanceStatus; archivePath = "sources/$($s.fileName)"; sha256 = $s.sha256
    }
  }
  $overall = if ($DishonestComplete) { 'COMPLIANT_COMPLETE' } else { 'PARTIAL_UPSTREAM_BINARY_PROVENANCE' }
  $manifest = [ordered]@{
    schemaVersion = 1
    ytdlpVersion = $realUpstreamSpec.ytdlpVersion
    ytdlpBinarySha256 = $realUpstreamSpec.ytdlpBinarySha256
    overallComplianceStatus = $overall
    includedSources = $includedSources
    additionalBundledComponents = $realUpstreamSpec.additionalBundledComponents
  }
  $manifest | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $bDir 'ytdlp-compliance-manifest.json') -Encoding UTF8

  $archiveName = "$bundleRootName.tar.gz"
  $archivePath = Join-Path $outDir $archiveName
  & tar.exe -czf $archivePath -C $stageParent $bundleRootName
  if ($LASTEXITCODE -ne 0) { throw "tar failed for upstream $CaseName" }

  $sha = Get-Sha256Hex $archivePath
  $shaWritten = if ($CorruptShaFile) { '0' * 64 } else { $sha }
  "$shaWritten  $archiveName" | Set-Content "$archivePath.sha256" -Encoding ASCII
  $manifest['outputArchive'] = [ordered]@{ fileName = $archiveName; sizeBytes = (Get-Item $archivePath).Length; sha256 = $sha }
  $manifest | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $outDir 'ytdlp-compliance-manifest.json') -Encoding UTF8
  return $outDir
}

function Invoke-YtdlpGate {
  param(
    [string]$VerifyScript,
    [string]$Profile,
    [string]$OutDir,
    [string]$SidecarDir = '',
    [switch]$StrictUnproven
  )
  $argsList = @('-ExecutionPolicy', 'Bypass', '-File', $VerifyScript, '-Profile', $Profile, '-OutputDir', $OutDir, '-RequireArchive')
  if (-not [string]::IsNullOrWhiteSpace($SidecarDir)) { $argsList += @('-SidecarDir', $SidecarDir) }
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
  Write-Host "  yt-dlp Compliance Gate Unit & 9 Mandatory Negative Tests"
  Write-Host "=================================================================="

  # Positive custom-minimal case
  $cOk = New-SyntheticCustomMinimalCase -CaseName 'valid'
  Assert-Exit '0. Valid custom-minimal source archive + provenance + SBOM + licenses passes strict gate' `
    (Invoke-YtdlpGate -VerifyScript $cOk.VerifyScript -Profile 'custom-minimal' -OutDir $cOk.OutDir -StrictUnproven) 0

  # 9 Mandatory Negative Tests
  $c1 = New-SyntheticCustomMinimalCase -CaseName 'neg1-missing-archive' -OmitSourceArchive
  Assert-Exit 'Neg #1. Missing source archive fails gate' `
    (Invoke-YtdlpGate -VerifyScript $c1.VerifyScript -Profile 'custom-minimal' -OutDir $c1.OutDir -StrictUnproven) 1

  $c2 = New-SyntheticCustomMinimalCase -CaseName 'neg2-invalid-checksum' -CorruptChecksum
  Assert-Exit 'Neg #2. Invalid checksum fails gate' `
    (Invoke-YtdlpGate -VerifyScript $c2.VerifyScript -Profile 'custom-minimal' -OutDir $c2.OutDir -StrictUnproven) 1

  $c3 = New-SyntheticCustomMinimalCase -CaseName 'neg3-missing-license' -MissingDependencyLicense
  Assert-Exit 'Neg #3. Missing dependency license fails gate' `
    (Invoke-YtdlpGate -VerifyScript $c3.VerifyScript -Profile 'custom-minimal' -OutDir $c3.OutDir -StrictUnproven) 1

  $c4 = New-SyntheticCustomMinimalCase -CaseName 'neg4-unknown-dep' -UnknownBundledDependency
  Assert-Exit 'Neg #4. Unknown bundled dependency fails gate' `
    (Invoke-YtdlpGate -VerifyScript $c4.VerifyScript -Profile 'custom-minimal' -OutDir $c4.OutDir -StrictUnproven) 1

  $c5 = New-SyntheticCustomMinimalCase -CaseName 'neg5-wrong-version' -IncorrectBinaryVersion
  Assert-Exit 'Neg #5. Incorrect binary version fails gate' `
    (Invoke-YtdlpGate -VerifyScript $c5.VerifyScript -Profile 'custom-minimal' -OutDir $c5.OutDir -StrictUnproven) 1

  $c6 = New-SyntheticCustomMinimalCase -CaseName 'neg6-src-bin-mismatch' -SourceToBinaryMismatch
  Assert-Exit 'Neg #6. Source-to-binary mismatch fails gate' `
    (Invoke-YtdlpGate -VerifyScript $c6.VerifyScript -Profile 'custom-minimal' -OutDir $c6.OutDir -StrictUnproven) 1

  $c7 = New-SyntheticCustomMinimalCase -CaseName 'neg7-missing-notices' -OmitNotices
  Assert-Exit 'Neg #7. Missing notices inside source archive fails gate' `
    (Invoke-YtdlpGate -VerifyScript $c7.VerifyScript -Profile 'custom-minimal' -OutDir $c7.OutDir -StrictUnproven) 1

  $c8 = New-SyntheticCustomMinimalCase -CaseName 'neg8-invalid-provenance' -InvalidBuildProvenance
  Assert-Exit 'Neg #8. Invalid build provenance fails gate' `
    (Invoke-YtdlpGate -VerifyScript $c8.VerifyScript -Profile 'custom-minimal' -OutDir $c8.OutDir -StrictUnproven) 1

  $c9 = New-SyntheticCustomMinimalCase -CaseName 'neg9-unverified-exe' -UnverifiedExecutable
  Assert-Exit 'Neg #9. Unverified executable fails gate' `
    (Invoke-YtdlpGate -VerifyScript $c9.VerifyScript -Profile 'custom-minimal' -OutDir $c9.OutDir -SidecarDir $c9.SidecarDir -StrictUnproven) 1

  # Legacy upstream rollback regression tests (existing rules preserved)
  $realVerifyScript = Join-Path $PSScriptRoot 'verify-ytdlp-compliance.ps1'
  $u1 = New-SyntheticUpstreamCase -CaseName 'valid-partial'
  Assert-Exit 'Upstream #1. Valid honest PARTIAL archive passes non-strict integrity gate' `
    (Invoke-YtdlpGate -VerifyScript $realVerifyScript -Profile 'upstream' -OutDir $u1) 0
  Assert-Exit 'Upstream #2. Honest PARTIAL archive FAILS strict -FailOnUnprovenBinary gate' `
    (Invoke-YtdlpGate -VerifyScript $realVerifyScript -Profile 'upstream' -OutDir $u1 -StrictUnproven) 1

  $u3 = New-SyntheticUpstreamCase -CaseName 'missing-mutagen' -OmitSourceId 'mutagen'
  Assert-Exit 'Upstream #3. Missing mutagen from upstream manifest fails gate' `
    (Invoke-YtdlpGate -VerifyScript $realVerifyScript -Profile 'upstream' -OutDir $u3) 1

  $u4 = New-SyntheticUpstreamCase -CaseName 'corrupt-sha' -CorruptShaFile
  Assert-Exit 'Upstream #4. Corrupted upstream .sha256 fails gate' `
    (Invoke-YtdlpGate -VerifyScript $realVerifyScript -Profile 'upstream' -OutDir $u4) 1

  $u5 = New-SyntheticUpstreamCase -CaseName 'dishonest-complete' -DishonestComplete
  Assert-Exit 'Upstream #5. Dishonest COMPLIANT_COMPLETE on upstream fails gate' `
    (Invoke-YtdlpGate -VerifyScript $realVerifyScript -Profile 'upstream' -OutDir $u5) 1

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
