<#
.SYNOPSIS
  Unit & negative-case validation suite for scripts/check-release-compliance.ps1.
  Covers both custom-minimal (default) and legacy btbn/upstream rollback policies,
  including end-to-end verification of all 9 mandatory negative tests:
    (1) Missing source archive, (2) Invalid checksum, (3) Missing dependency license,
    (4) Unknown bundled dependency, (5) Incorrect binary version, (6) Source-to-binary mismatch,
    (7) Missing notices, (8) Invalid build provenance, (9) Unverified executable.
  Runs entirely in $env:TEMP and cleans up after itself.
#>

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$realGateScript = Join-Path $PSScriptRoot 'check-release-compliance.ps1'

$tempBase = if ($env:TEMP -and (Test-Path $env:TEMP)) { $env:TEMP } else { [System.IO.Path]::GetTempPath() }
$testRoot = Join-Path $tempBase ("jettkit-release-compliance-tests-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $testRoot -Force | Out-Null

function Get-Sha256Hex([string]$filePath) {
  $sha = [System.Security.Cryptography.SHA256]::Create()
  try {
    $fs = [System.IO.File]::OpenRead($filePath)
    try { return ([System.BitConverter]::ToString($sha.ComputeHash($fs)) -replace '-', '').ToLowerInvariant() }
    finally { $fs.Dispose() }
  } finally { $sha.Dispose() }
}

function New-SyntheticRepo {
  param(
    [string]$CaseName,
    [switch]$CreateFfmpegArchive,
    [switch]$CreateYtdlpCustomArchive,
    [switch]$CorruptYtdlpChecksum,
    [switch]$MissingDepLicense,
    [switch]$UnknownBundledDep,
    [switch]$IncorrectBinaryVersion,
    [switch]$SourceToBinaryMismatch,
    [switch]$InvalidBuildProvenance,
    [switch]$UnverifiedExecutable,
    [string]$OmitLicenseFile = '',
    [switch]$BreakNsisNotice
  )

  $repoDir = Join-Path $testRoot $CaseName
  $scriptsDir = Join-Path $repoDir 'scripts'
  $licensesDir = Join-Path $repoDir 'licenses'
  $nsisDir = Join-Path $repoDir 'installer\hybrid\nsis'
  $compDir = Join-Path $repoDir 'dist-compliance'
  $sidecarDir = Join-Path $repoDir 'sidecars'

  New-Item -ItemType Directory -Path $scriptsDir, $licensesDir, $nsisDir, $compDir, $sidecarDir -Force | Out-Null

  foreach ($f in @('version.json', 'LICENSE', 'NOTICE', 'THIRD_PARTY_LICENSES.md')) {
    Copy-Item (Join-Path $root $f) (Join-Path $repoDir $f) -Force
  }
  foreach ($lf in (Get-ChildItem (Join-Path $root 'licenses') -File)) {
    if ($lf.Name -eq $OmitLicenseFile) { continue }
    Copy-Item $lf.FullName (Join-Path $licensesDir $lf.Name) -Force
  }

  $nsisDst = Join-Path $nsisDir 'jettkit-installer.nsi'
  Copy-Item (Join-Path $root 'installer\hybrid\nsis\jettkit-installer.nsi') $nsisDst -Force
  if ($BreakNsisNotice) {
    $rawNsis = Get-Content $nsisDst -Raw -Encoding UTF8
    $rawNsis = $rawNsis -replace 'File "\$\{NOTICE_PATH\}"', '; removed NOTICE_PATH for negative test'
    [System.IO.File]::WriteAllText($nsisDst, $rawNsis, [System.Text.UTF8Encoding]::new($false))
  }

  $scriptFiles = @(
    'check-release-compliance.ps1',
    'verify-corresponding-source.ps1',
    'verify-ytdlp-compliance.ps1',
    'sidecar-manifest.json',
    'ffmpeg-build-sources.json',
    'ytdlp-build-sources.json',
    'ytdlp-compliance-sources.json'
  )
  foreach ($sf in $scriptFiles) {
    Copy-Item (Join-Path $PSScriptRoot $sf) (Join-Path $scriptsDir $sf) -Force
  }

  $sidecarManifestPath = Join-Path $scriptsDir 'sidecar-manifest.json'
  $sidecarManifest = Get-Content $sidecarManifestPath -Raw -Encoding UTF8 | ConvertFrom-Json

  if ($CreateFfmpegArchive) {
    $ffSpec = Get-Content (Join-Path $scriptsDir 'ffmpeg-build-sources.json') -Raw -Encoding UTF8 | ConvertFrom-Json
    $stageParent = Join-Path $repoDir '_stage_ff'
    $bundleRootName = 'JettKit-FFmpeg-Corresponding-Source-minimal'
    $bDir = Join-Path $stageParent $bundleRootName
    New-Item -ItemType Directory -Path (Join-Path $bDir 'sources'), (Join-Path $bDir 'build-scripts'), (Join-Path $bDir 'metadata'), (Join-Path $bDir 'licenses'), (Join-Path $bDir 'patches') -Force | Out-Null

    Copy-Item (Join-Path $root 'licenses\LICENSE.GPLv3') (Join-Path $bDir 'LICENSE.GPLv3') -Force
    Copy-Item (Join-Path $root 'licenses\LICENSE.GPLv3') (Join-Path $bDir 'licenses\LICENSE.GPLv3') -Force
    "ok" | Set-Content (Join-Path $bDir 'CORRESPONDING_SOURCE_STATUS.md') -Encoding UTF8
    "none" | Set-Content (Join-Path $bDir 'patches\README.txt') -Encoding UTF8
    "ffmpeg version 7.1.3" | Set-Content (Join-Path $bDir 'metadata\ffmpeg-version.txt') -Encoding UTF8
    "ffprobe version 7.1.3" | Set-Content (Join-Path $bDir 'metadata\ffprobe-version.txt') -Encoding UTF8
    "--enable-gpl`n--enable-version3" | Set-Content (Join-Path $bDir 'metadata\ffmpeg-configure-flags.txt') -Encoding UTF8
    $bc = @"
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
    [System.IO.File]::WriteAllText((Join-Path $bDir 'metadata\ffmpeg-buildconf.txt'), $bc, [System.Text.UTF8Encoding]::new($false))
    "#!/usr/bin/env bash" | Set-Content (Join-Path $bDir 'build-scripts\build-minimal-ffmpeg.sh') -Encoding UTF8
    "{}" | Set-Content (Join-Path $bDir 'build-scripts\ffmpeg-build-sources.json') -Encoding UTF8
    "name: test" | Set-Content (Join-Path $bDir 'build-scripts\build-ffmpeg-windows.yml') -Encoding UTF8

    $inc = @()
    foreach ($s in $ffSpec.sources) {
      "dummy-$($s.id)" | Set-Content (Join-Path $bDir ("sources\" + $s.fileName)) -Encoding ASCII
      "lic-$($s.id)" | Set-Content (Join-Path $bDir ("licenses\" + $s.id + "-LICENSE.txt")) -Encoding ASCII
      $inc += [ordered]@{
        id = $s.id; name = $s.name; version = $s.version; license = $s.license
        ffmpegEnableFlag = $s.ffmpegEnableFlag
        additionalEnableFlags = if ($s.PSObject.Properties['additionalEnableFlags']) { $s.additionalEnableFlags } else { @() }
        archivePath = "sources/$($s.fileName)"
        licenseArchivePath = "licenses/$($s.id)-LICENSE.txt"
        sha256 = $s.sha256
      }
    }
    $ffManifest = [ordered]@{
      schemaVersion = 2; mode = 'minimal'; releaseVersion = '1.0.0-rc.2'
      complianceStatus = 'COMPLIANT_COMPLETE'; includedSources = $inc; blockedGap = $null
    }
    $ffManifest | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $bDir 'source-manifest.json') -Encoding UTF8

    $archName = "$bundleRootName.tar.gz"
    $archPath = Join-Path $compDir $archName
    & tar.exe -czf $archPath -C $stageParent $bundleRootName
    if ($LASTEXITCODE -ne 0) { throw "tar failed for FFmpeg archive in $CaseName" }
    $sha = Get-Sha256Hex $archPath
    "$sha  $archName" | Set-Content "$archPath.sha256" -Encoding ASCII
    $ffManifest['outputArchive'] = [ordered]@{ fileName = $archName; sizeBytes = (Get-Item $archPath).Length; sha256 = $sha }
    $ffManifest | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $compDir 'source-manifest.json') -Encoding UTF8
  }

  if ($CreateYtdlpCustomArchive) {
    $ytBuildSpec = Get-Content (Join-Path $scriptsDir 'ytdlp-build-sources.json') -Raw -Encoding UTF8 | ConvertFrom-Json
    $cmProf = $sidecarManifest.ytDlpProfiles.'custom-minimal'
    $pinnedExeSha = $cmProf.files[0].sha256.ToLowerInvariant()

    $stageYt = Join-Path $repoDir '_stage_yt_cm'
    New-Item -ItemType Directory -Path (Join-Path $stageYt 'sources'), (Join-Path $stageYt 'licenses') -Force | Out-Null
    $srcFiles = @($ytBuildSpec.ytdlp.fileName, $ytBuildSpec.pythonRuntime.fileName)
    foreach ($p in $ytBuildSpec.runtimePackages) { $srcFiles += $p.sdistFileName }
    foreach ($t in $ytBuildSpec.buildTools) { $srcFiles += $t.sdistFileName }
    foreach ($sf in $srcFiles) { "src-$sf" | Set-Content (Join-Path $stageYt "sources\$sf") -Encoding ASCII }
    foreach ($nf in @('THIRD_PARTY_LICENSES.txt', 'LICENSE.MPL-2.0.txt', 'LICENSE.APACHE-2.0.txt', 'LICENSE.PYINSTALLER.txt', 'LICENSE.GPLv2.txt')) {
      "notice-$nf" | Set-Content (Join-Path $stageYt "licenses\$nf") -Encoding UTF8
    }

    $ytArchName = 'JettKit-ytdlp-Minimal-Source-Archive.tar.gz'
    $ytArchPath = Join-Path $compDir $ytArchName
    & tar.exe -czf $ytArchPath -C $stageYt .
    if ($LASTEXITCODE -ne 0) { throw "tar failed for yt-dlp archive in $CaseName" }
    $ytArchSha = Get-Sha256Hex $ytArchPath
    $sidecarManifest.ytDlpProfiles.'custom-minimal'.sourceArchiveSha256 = $ytArchSha
    $sidecarManifest | ConvertTo-Json -Depth 12 | Set-Content $sidecarManifestPath -Encoding UTF8

    $writtenYtSha = if ($CorruptYtdlpChecksum) { '0' * 64 } else { $ytArchSha }
    "$writtenYtSha  $ytArchName" | Set-Content "$ytArchPath.sha256" -Encoding ASCII
    ([ordered]@{
      schemaVersion = 1; profile = $ytBuildSpec.profile; ytdlpVersion = $cmProf.version; ytdlpCommit = $cmProf.ytdlpCommit
      outputArchive = [ordered]@{ fileName = $ytArchName; sha256 = $writtenYtSha }
    }) | ConvertTo-Json -Depth 8 | Set-Content (Join-Path $compDir 'ytdlp-source-manifest.json') -Encoding UTF8

    $provVer = if ($IncorrectBinaryVersion) { '2025.01.01' } else { $cmProf.version }
    $provRun = if ($InvalidBuildProvenance) { '00000000000' } else { $cmProf.githubRunId }
    $provShaA = if ($SourceToBinaryMismatch) { 'a' * 64 } else { $pinnedExeSha }
    ([ordered]@{
      schemaVersion = 1; profile = $ytBuildSpec.profile
      builder = [ordered]@{ githubRepository = $cmProf.githubRepo; githubRunId = $provRun; githubWorkflow = $cmProf.buildWorkflow; githubSha = $cmProf.githubSha }
      inputs = [ordered]@{ ytdlpVersion = $provVer; ytdlpCommit = $cmProf.ytdlpCommit; ytdlpTarballSha256 = $ytBuildSpec.ytdlp.sha256; pythonVersion = $cmProf.pythonVersion; opensslVersion = $cmProf.opensslVersion; pyinstallerVersion = $cmProf.pyinstallerVersion; upxEnabled = $false }
      outputs = [ordered]@{ buildA = [ordered]@{ sha256 = $provShaA }; buildB = [ordered]@{ sha256 = $pinnedExeSha }; reproducibility = [ordered]@{ sha256Identical = $true; reproducibilityClassification = 'BYTE_FOR_BYTE_REPRODUCIBLE' } }
    }) | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $compDir 'build-provenance.json') -Encoding UTF8

    $mappings = @(
      [ordered]@{ component = 'yt-dlp'; sourceArchiveFile = $ytBuildSpec.ytdlp.fileName; sourceSha256 = $ytBuildSpec.ytdlp.sha256 },
      [ordered]@{ component = 'cpython'; sourceArchiveFile = $ytBuildSpec.pythonRuntime.fileName; sourceSha256 = $ytBuildSpec.pythonRuntime.sha256 }
    )
    foreach ($p in $ytBuildSpec.runtimePackages) { $mappings += [ordered]@{ component = $p.name; sourceArchiveFile = $p.sdistFileName; sourceSha256 = $p.sdistSha256 } }
    ([ordered]@{
      schemaVersion = 1; targetBinary = 'yt-dlp.exe'; targetSha256 = if ($SourceToBinaryMismatch) { 'b' * 64 } else { $pinnedExeSha }; mappings = $mappings
    }) | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $compDir 'binary-to-source-mapping.json') -Encoding UTF8

    $licComps = @(
      [ordered]@{ id = 'yt-dlp'; license = 'Unlicense'; provenanceStatus = 'PROVEN_SOURCE_BUILT' },
      [ordered]@{ id = 'cpython'; license = 'PSF-2.0'; provenanceStatus = 'UPSTREAM_OFFICIAL_RUNTIME_BINARY' },
      [ordered]@{ id = 'openssl'; license = 'Apache-2.0'; provenanceStatus = 'UPSTREAM_OFFICIAL_RUNTIME_BINARY' },
      [ordered]@{ id = 'pyinstaller-bootloader'; license = 'GPL-2.0-or-later WITH Bootloader-exception'; provenanceStatus = 'PROVEN_PINNED_PYPI_WHEEL_WITH_SDIST' },
      [ordered]@{ id = 'microsoft-crt'; license = 'Microsoft Distributable Code Terms'; provenanceStatus = 'SYSTEM_RUNTIME_PROPRIETARY_NOTICE' }
    )
    foreach ($p in $ytBuildSpec.runtimePackages) {
      $licComps += [ordered]@{ id = $p.id; license = if ($MissingDepLicense -and $p.id -eq 'urllib3') { '' } else { $p.license }; provenanceStatus = if ($p.nativeExtension) { 'PROVEN_PINNED_PYPI_WHEEL_WITH_SDIST' } else { 'PROVEN_PURE_PYTHON_WITH_SDIST' } }
    }
    if ($UnknownBundledDep) { $licComps += [ordered]@{ id = 'rogue-dep'; license = 'MIT'; provenanceStatus = 'PROVEN_PURE_PYTHON_WITH_SDIST' } }
    ([ordered]@{
      schemaVersion = 1; strongCopyleftRuntimePresent = $false; mutagenPresent = $false; openssl11Present = $false; openssl3Apache20Present = $true; components = $licComps
    }) | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $compDir 'license-inventory.json') -Encoding UTF8

    ([ordered]@{
      buildA = [ordered]@{ sha256 = $pinnedExeSha; distInfos = @('certifi-2026.11.20.dist-info') }
      forbiddenChecks = [ordered]@{ passed = $true; hits = @() }; requiredChecks = [ordered]@{ passed = $true }; allPassed = $true
    }) | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $compDir 'inspection-report.json') -Encoding UTF8

    $sbomComps = @()
    foreach ($p in $ytBuildSpec.runtimePackages) {
      $sbomComps += [ordered]@{ type = 'library'; name = $p.name; version = $p.version; licenses = @([ordered]@{ expression = $p.license }) }
    }
    ([ordered]@{
      bomFormat = 'CycloneDX'; specVersion = '1.5'
      metadata = [ordered]@{ component = [ordered]@{ type = 'application'; name = 'jettkit-yt-dlp-minimal'; version = $provVer; hashes = @([ordered]@{ alg = 'SHA-256'; content = $pinnedExeSha }) } }
      components = $sbomComps
    }) | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $compDir 'sbom.cdx.json') -Encoding UTF8
  }

  $useSidecar = ''
  if ($UnverifiedExecutable) {
    'TAMPERED-YTDLP' | Set-Content (Join-Path $sidecarDir 'yt-dlp.exe') -Encoding ASCII
    $useSidecar = $sidecarDir
  }

  return [pscustomobject]@{
    RepoDir    = $repoDir
    GateScript = (Join-Path $scriptsDir 'check-release-compliance.ps1')
    SidecarDir = $useSidecar
  }
}

function Invoke-ComplianceGate {
  param(
    [string]$GateScript,
    [string]$Target = 'internal-rc',
    [string]$FfmpegProfile = 'custom-minimal',
    [string]$YtDlpProfile = 'custom-minimal',
    [string]$SidecarDir = '',
    [switch]$RequireArchives
  )
  $argsList = @('-ExecutionPolicy', 'Bypass', '-File', $GateScript, '-Target', $Target, '-FfmpegProfile', $FfmpegProfile, '-YtDlpProfile', $YtDlpProfile)
  if (-not [string]::IsNullOrWhiteSpace($SidecarDir)) { $argsList += @('-SidecarDir', $SidecarDir) }
  if ($RequireArchives) { $argsList += '-RequireArchives' }
  $out = & powershell @argsList 2>&1
  return [pscustomobject]@{ ExitCode = $LASTEXITCODE; Output = ($out -join "`n") }
}

$passed = 0
$failed = 0
function Assert-Case([string]$name, [bool]$condition, [string]$detail = '') {
  if ($condition) {
    Write-Host "  [PASS] $name" -ForegroundColor Green
    $script:passed++
  } else {
    Write-Host "  [FAIL] $name $detail" -ForegroundColor Red
    $script:failed++
  }
}

try {
  Write-Host "=================================================================="
  Write-Host "  Automated Release Compliance Gate Unit & Negative Tests"
  Write-Host "=================================================================="

  # 1. Real repo in internal-rc mode (custom-minimal default) -> PASS (0)
  $r1 = Invoke-ComplianceGate -GateScript $realGateScript -Target 'internal-rc'
  Assert-Case '1. Real repo passes -Target internal-rc (custom-minimal FFmpeg + custom-minimal yt-dlp)' `
    ($r1.ExitCode -eq 0) "(exit=$($r1.ExitCode))"

  # 2. Real repo in upstream rollback internal-rc mode -> PASS with PARTIAL warning; public-release -> FAIL CLOSED
  $r2a = Invoke-ComplianceGate -GateScript $realGateScript -Target 'internal-rc' -YtDlpProfile 'upstream'
  Assert-Case '2a. Upstream rollback passes -Target internal-rc with PARTIAL warning' `
    ($r2a.ExitCode -eq 0 -and $r2a.Output -match '\[WARN\].*PARTIAL_UPSTREAM_BINARY_PROVENANCE') "(exit=$($r2a.ExitCode))"
  $r2b = Invoke-ComplianceGate -GateScript $realGateScript -Target 'public-release' -YtDlpProfile 'upstream'
  Assert-Case '2b. Upstream rollback FAILS CLOSED in -Target public-release' `
    ($r2b.ExitCode -ne 0 -and $r2b.Output -match 'FAILED_BLOCKED') "(exit=$($r2b.ExitCode))"

  # 3. Legacy btbn FFmpeg profile in public-release -> FAIL CLOSED
  $r3 = Invoke-ComplianceGate -GateScript $realGateScript -Target 'public-release' -FfmpegProfile 'btbn'
  Assert-Case '3. Legacy btbn FFmpeg profile FAILS CLOSED in -Target public-release' `
    ($r3.ExitCode -ne 0 -and $r3.Output -match 'BLOCKED for public GPLv3 distribution') "(exit=$($r3.ExitCode))"

  # 4. Positive end-to-end public-release with FFmpeg minimal + yt-dlp custom-minimal archives & metadata -> PASS (0)
  $okRepo = New-SyntheticRepo -CaseName 'full-public-pass' -CreateFfmpegArchive -CreateYtdlpCustomArchive
  $rOk = Invoke-ComplianceGate -GateScript $okRepo.GateScript -Target 'public-release'
  Assert-Case '4. Complete custom-minimal FFmpeg + yt-dlp archives & metadata PASSES -Target public-release' `
    ($rOk.ExitCode -eq 0 -and $rOk.Output -match 'COMPLIANT_COMPLETE') "(exit=$($rOk.ExitCode))"

  # --- All 9 Mandatory Negative Tests through check-release-compliance.ps1 -Target public-release ---
  $n1 = New-SyntheticRepo -CaseName 'neg1-missing-archive' -CreateFfmpegArchive
  $rn1 = Invoke-ComplianceGate -GateScript $n1.GateScript -Target 'public-release'
  Assert-Case 'Neg #1. Missing source archive FAILS CLOSED in public-release' ($rn1.ExitCode -ne 0) "(exit=$($rn1.ExitCode))"

  $n2 = New-SyntheticRepo -CaseName 'neg2-invalid-checksum' -CreateFfmpegArchive -CreateYtdlpCustomArchive -CorruptYtdlpChecksum
  $rn2 = Invoke-ComplianceGate -GateScript $n2.GateScript -Target 'public-release'
  Assert-Case 'Neg #2. Invalid checksum FAILS CLOSED in public-release' ($rn2.ExitCode -ne 0) "(exit=$($rn2.ExitCode))"

  $n3 = New-SyntheticRepo -CaseName 'neg3-missing-dep-license' -CreateFfmpegArchive -CreateYtdlpCustomArchive -MissingDepLicense
  $rn3 = Invoke-ComplianceGate -GateScript $n3.GateScript -Target 'public-release'
  Assert-Case 'Neg #3. Missing dependency license FAILS CLOSED in public-release' ($rn3.ExitCode -ne 0) "(exit=$($rn3.ExitCode))"

  $n4 = New-SyntheticRepo -CaseName 'neg4-unknown-dep' -CreateFfmpegArchive -CreateYtdlpCustomArchive -UnknownBundledDep
  $rn4 = Invoke-ComplianceGate -GateScript $n4.GateScript -Target 'public-release'
  Assert-Case 'Neg #4. Unknown bundled dependency FAILS CLOSED in public-release' ($rn4.ExitCode -ne 0) "(exit=$($rn4.ExitCode))"

  $n5 = New-SyntheticRepo -CaseName 'neg5-wrong-version' -CreateFfmpegArchive -CreateYtdlpCustomArchive -IncorrectBinaryVersion
  $rn5 = Invoke-ComplianceGate -GateScript $n5.GateScript -Target 'public-release'
  Assert-Case 'Neg #5. Incorrect binary version FAILS CLOSED in public-release' ($rn5.ExitCode -ne 0) "(exit=$($rn5.ExitCode))"

  $n6 = New-SyntheticRepo -CaseName 'neg6-src-bin-mismatch' -CreateFfmpegArchive -CreateYtdlpCustomArchive -SourceToBinaryMismatch
  $rn6 = Invoke-ComplianceGate -GateScript $n6.GateScript -Target 'public-release'
  Assert-Case 'Neg #6. Source-to-binary mismatch FAILS CLOSED in public-release' ($rn6.ExitCode -ne 0) "(exit=$($rn6.ExitCode))"

  $n7a = New-SyntheticRepo -CaseName 'neg7a-missing-license-file' -OmitLicenseFile 'LICENSE.PYINSTALLER.txt'
  $rn7a = Invoke-ComplianceGate -GateScript $n7a.GateScript -Target 'internal-rc'
  Assert-Case 'Neg #7a. Missing notices (licenses/LICENSE.PYINSTALLER.txt) FAILS gate' ($rn7a.ExitCode -ne 0) "(exit=$($rn7a.ExitCode))"

  $n7b = New-SyntheticRepo -CaseName 'neg7b-broken-nsis-notice' -BreakNsisNotice
  $rn7b = Invoke-ComplianceGate -GateScript $n7b.GateScript -Target 'internal-rc'
  Assert-Case 'Neg #7b. Missing notices in NSIS packaging FAILS gate' ($rn7b.ExitCode -ne 0) "(exit=$($rn7b.ExitCode))"

  $n8 = New-SyntheticRepo -CaseName 'neg8-invalid-provenance' -CreateFfmpegArchive -CreateYtdlpCustomArchive -InvalidBuildProvenance
  $rn8 = Invoke-ComplianceGate -GateScript $n8.GateScript -Target 'public-release'
  Assert-Case 'Neg #8. Invalid build provenance FAILS CLOSED in public-release' ($rn8.ExitCode -ne 0) "(exit=$($rn8.ExitCode))"

  $n9 = New-SyntheticRepo -CaseName 'neg9-unverified-exe' -CreateFfmpegArchive -CreateYtdlpCustomArchive -UnverifiedExecutable
  $rn9 = Invoke-ComplianceGate -GateScript $n9.GateScript -Target 'public-release' -SidecarDir $n9.SidecarDir
  Assert-Case 'Neg #9. Unverified executable FAILS CLOSED in public-release' ($rn9.ExitCode -ne 0) "(exit=$($rn9.ExitCode))"

  Write-Host "`n=================================================================="
  Write-Host "  Release Compliance Gate Unit Tests: $passed passed, $failed failed"
  Write-Host "=================================================================="
  if ($failed -gt 0) { exit 1 }
  exit 0
} finally {
  if (Test-Path $testRoot) {
    Remove-Item -Path $testRoot -Recurse -Force -ErrorAction SilentlyContinue
  }
}
