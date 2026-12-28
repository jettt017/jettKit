<#
.SYNOPSIS
  Unit & negative-case validation suite for scripts/check-release-compliance.ps1.
  Proves both:
    - internal-rc mode passes when notices, manifests, FFmpeg COMPLIANT_COMPLETE, and yt-dlp archive are valid
      (while printing explicit warning on PARTIAL_UPSTREAM_BINARY_PROVENANCE).
    - public-release mode FAILS CLOSED (exit != 0) whenever ANY source archive, license notice, manifest,
      btbn profile, or unproven binary provenance (yt-dlp PARTIAL_UPSTREAM_BINARY_PROVENANCE) exists.
    - public-release mode PASSES when a synthetic repo + archives achieve 100% COMPLIANT_COMPLETE / PROVEN.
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
    [switch]$CreateYtdlpArchive,
    [switch]$ForceAllYtdlpProven,
    [string]$OmitLicenseFile = '',
    [switch]$BreakNsisNotice
  )

  $repoDir = Join-Path $testRoot $CaseName
  $scriptsDir = Join-Path $repoDir 'scripts'
  $licensesDir = Join-Path $repoDir 'licenses'
  $nsisDir = Join-Path $repoDir 'installer\hybrid\nsis'
  $compDir = Join-Path $repoDir 'dist-compliance'

  New-Item -ItemType Directory -Path $scriptsDir, $licensesDir, $nsisDir, $compDir -Force | Out-Null

  # Copy required root files
  foreach ($f in @('version.json', 'LICENSE', 'NOTICE', 'THIRD_PARTY_LICENSES.md')) {
    Copy-Item (Join-Path $root $f) (Join-Path $repoDir $f) -Force
  }

  # Copy licenses/
  foreach ($lf in (Get-ChildItem (Join-Path $root 'licenses') -File)) {
    if ($lf.Name -eq $OmitLicenseFile) { continue }
    Copy-Item $lf.FullName (Join-Path $licensesDir $lf.Name) -Force
  }

  # Copy NSIS script
  $nsisDst = Join-Path $nsisDir 'jettkit-installer.nsi'
  Copy-Item (Join-Path $root 'installer\hybrid\nsis\jettkit-installer.nsi') $nsisDst -Force
  if ($BreakNsisNotice) {
    $rawNsis = Get-Content $nsisDst -Raw -Encoding UTF8
    $rawNsis = $rawNsis -replace 'File "\$\{NOTICE_PATH\}"', '; removed NOTICE_PATH for negative test'
    [System.IO.File]::WriteAllText($nsisDst, $rawNsis, [System.Text.UTF8Encoding]::new($false))
  }

  # Copy compliance scripts & manifests
  $scriptFiles = @(
    'check-release-compliance.ps1',
    'verify-corresponding-source.ps1',
    'verify-ytdlp-compliance.ps1',
    'sidecar-manifest.json',
    'ffmpeg-build-sources.json',
    'ytdlp-compliance-sources.json'
  )
  foreach ($sf in $scriptFiles) {
    Copy-Item (Join-Path $PSScriptRoot $sf) (Join-Path $scriptsDir $sf) -Force
  }

  # Optionally update ytdlp-compliance-sources.json to 100% PROVEN
  $ytSpecPath = Join-Path $scriptsDir 'ytdlp-compliance-sources.json'
  $ytSpec = Get-Content $ytSpecPath -Raw -Encoding UTF8 | ConvertFrom-Json
  if ($ForceAllYtdlpProven) {
    $ytSpec.overallComplianceStatus = 'COMPLIANT_COMPLETE'
    foreach ($s in $ytSpec.sources) { $s.provenanceStatus = 'PROVEN' }
    $ytSpec.additionalBundledComponents = @()
    $ytSpec | ConvertTo-Json -Depth 10 | Set-Content $ytSpecPath -Encoding UTF8
  }

  # Optionally synthesize valid FFmpeg minimal Corresponding Source archive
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
    $ffManifest = [ordered]@{
      schemaVersion = 2
      mode = 'minimal'
      releaseVersion = '1.0.0-rc.2'
      complianceStatus = 'COMPLIANT_COMPLETE'
      includedSources = $inc
      blockedGap = $null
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

  # Optionally synthesize valid yt-dlp compliance archive
  if ($CreateYtdlpArchive) {
    $stageParent = Join-Path $repoDir '_stage_yt'
    $bundleRootName = "JettKit-ytdlp-Compliance-Sources-$($ytSpec.ytdlpVersion)"
    $bDir = Join-Path $stageParent $bundleRootName
    New-Item -ItemType Directory -Path (Join-Path $bDir 'sources'), (Join-Path $bDir 'licenses'), (Join-Path $bDir 'metadata') -Force | Out-Null

    "status" | Set-Content (Join-Path $bDir 'YTDLP_COMPLIANCE_STATUS.md') -Encoding UTF8
    Copy-Item $ytSpecPath (Join-Path $bDir 'metadata\ytdlp-compliance-sources.json') -Force
    "THIRD-PARTY LICENSES" | Set-Content (Join-Path $bDir 'licenses\yt-dlp-THIRD_PARTY_LICENSES.txt') -Encoding UTF8

    $inc = @()
    foreach ($s in $ytSpec.sources) {
      "dummy-$($s.id)" | Set-Content (Join-Path $bDir ("sources\" + $s.fileName)) -Encoding ASCII
      $inc += [ordered]@{
        id = $s.id
        name = $s.name
        version = $s.version
        license = $s.license
        provenanceStatus = $s.provenanceStatus
        archivePath = "sources/$($s.fileName)"
        sha256 = $s.sha256
      }
    }
    $ytManifest = [ordered]@{
      schemaVersion = 1
      ytdlpVersion = $ytSpec.ytdlpVersion
      ytdlpBinarySha256 = $ytSpec.ytdlpBinarySha256
      overallComplianceStatus = $ytSpec.overallComplianceStatus
      includedSources = $inc
      additionalBundledComponents = @($ytSpec.additionalBundledComponents)
    }
    $ytManifest | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $bDir 'ytdlp-compliance-manifest.json') -Encoding UTF8

    $archName = "$bundleRootName.tar.gz"
    $archPath = Join-Path $compDir $archName
    & tar.exe -czf $archPath -C $stageParent $bundleRootName
    if ($LASTEXITCODE -ne 0) { throw "tar failed for yt-dlp archive in $CaseName" }
    $sha = Get-Sha256Hex $archPath
    "$sha  $archName" | Set-Content "$archPath.sha256" -Encoding ASCII
    $ytManifest['outputArchive'] = [ordered]@{ fileName = $archName; sizeBytes = (Get-Item $archPath).Length; sha256 = $sha }
    $ytManifest | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $compDir 'ytdlp-compliance-manifest.json') -Encoding UTF8
  }

  return $repoDir
}

function Invoke-ComplianceGate {
  param(
    [string]$GateScript,
    [string]$Target = 'internal-rc',
    [string]$FfmpegProfile = 'custom-minimal',
    [string]$ComplianceDir = '',
    [switch]$RequireArchives
  )
  $argsList = @('-ExecutionPolicy', 'Bypass', '-File', $GateScript, '-Target', $Target, '-FfmpegProfile', $FfmpegProfile)
  if (-not [string]::IsNullOrWhiteSpace($ComplianceDir)) {
    $argsList += @('-ComplianceDir', $ComplianceDir)
  }
  if ($RequireArchives) { $argsList += '-RequireArchives' }
  $out = & powershell @argsList 2>&1
  return [pscustomobject]@{
    ExitCode = $LASTEXITCODE
    Output   = ($out -join "`n")
  }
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
  Write-Host "  Automated Release Compliance Gate Unit Tests"
  Write-Host "=================================================================="

  # 1. Real repo in internal-rc mode -> PASS (0) AND prints explicit warning on yt-dlp PARTIAL_UPSTREAM_BINARY_PROVENANCE
  $r1 = Invoke-ComplianceGate -GateScript $realGateScript -Target 'internal-rc'
  Assert-Case '1. Real repo passes -Target internal-rc with explicit yt-dlp PARTIAL warning' `
    ($r1.ExitCode -eq 0 -and $r1.Output -match '\[WARN\].*PARTIAL_UPSTREAM_BINARY_PROVENANCE') `
    "(exit=$($r1.ExitCode))"

  # 2. Real repo in public-release mode -> FAIL (1) (fail-closed)
  $r2 = Invoke-ComplianceGate -GateScript $realGateScript -Target 'public-release'
  Assert-Case '2. Real repo FAILS CLOSED in -Target public-release' `
    ($r2.ExitCode -ne 0 -and $r2.Output -match 'FAILED_BLOCKED') `
    "(exit=$($r2.ExitCode))"

  # 3. Synthetic repo with valid FFmpeg COMPLIANT_COMPLETE + honest yt-dlp PARTIAL archive -> internal-rc -RequireArchives PASS (0)
  $repo3 = New-SyntheticRepo -CaseName 'full-archives-partial-ytdlp' -CreateFfmpegArchive -CreateYtdlpArchive
  $g3 = Join-Path $repo3 'scripts\check-release-compliance.ps1'
  $r3 = Invoke-ComplianceGate -GateScript $g3 -Target 'internal-rc' -RequireArchives
  Assert-Case '3. Valid FFmpeg + yt-dlp archives pass -Target internal-rc -RequireArchives' `
    ($r3.ExitCode -eq 0 -and $r3.Output -match 'INTERNAL_RC_PASS_WITH_WARNINGS') `
    "(exit=$($r3.ExitCode))"

  # 4. Same synthetic repo (FFmpeg COMPLIANT_COMPLETE + yt-dlp PARTIAL) -> public-release FAILS CLOSED (1)
  $r4 = Invoke-ComplianceGate -GateScript $g3 -Target 'public-release'
  Assert-Case '4. yt-dlp PARTIAL_UPSTREAM_BINARY_PROVENANCE FAILS CLOSED in -Target public-release' `
    ($r4.ExitCode -ne 0 -and $r4.Output -match 'FAILED_BLOCKED') `
    "(exit=$($r4.ExitCode))"

  # 5. Legacy btbn profile in public-release -> FAILS CLOSED (1)
  $r5 = Invoke-ComplianceGate -GateScript $g3 -Target 'public-release' -FfmpegProfile 'btbn'
  Assert-Case '5. Legacy btbn profile FAILS CLOSED in -Target public-release' `
    ($r5.ExitCode -ne 0 -and $r5.Output -match 'BLOCKED for public GPLv3 distribution') `
    "(exit=$($r5.ExitCode))"

  # 6. Missing required license file (licenses/LICENSE.PYINSTALLER.txt) -> FAILS in internal-rc (1)
  $repo6 = New-SyntheticRepo -CaseName 'missing-license' -OmitLicenseFile 'LICENSE.PYINSTALLER.txt'
  $r6 = Invoke-ComplianceGate -GateScript (Join-Path $repo6 'scripts\check-release-compliance.ps1') -Target 'internal-rc'
  Assert-Case '6. Missing licenses/LICENSE.PYINSTALLER.txt fails gate' `
    ($r6.ExitCode -ne 0 -and $r6.Output -match 'LICENSE\.PYINSTALLER\.txt') `
    "(exit=$($r6.ExitCode))"

  # 7. NSIS script missing NOTICE_PATH packaging -> FAILS in internal-rc (1)
  $repo7 = New-SyntheticRepo -CaseName 'broken-nsis-notice' -BreakNsisNotice
  $r7 = Invoke-ComplianceGate -GateScript (Join-Path $repo7 'scripts\check-release-compliance.ps1') -Target 'internal-rc'
  Assert-Case '7. NSIS script missing NOTICE packaging fails gate' `
    ($r7.ExitCode -ne 0 -and $r7.Output -match 'NSIS installs NOTICE_PATH') `
    "(exit=$($r7.ExitCode))"

  # 8. Missing FFmpeg archive in public-release (even with 100% PROVEN yt-dlp) -> FAILS CLOSED (1)
  $repo8 = New-SyntheticRepo -CaseName 'missing-ffmpeg-archive' -CreateYtdlpArchive -ForceAllYtdlpProven
  $r8 = Invoke-ComplianceGate -GateScript (Join-Path $repo8 'scripts\check-release-compliance.ps1') -Target 'public-release'
  Assert-Case '8. Missing FFmpeg Corresponding Source archive FAILS CLOSED in -Target public-release' `
    ($r8.ExitCode -ne 0) `
    "(exit=$($r8.ExitCode))"

  # 9. 100% COMPLIANT_COMPLETE FFmpeg + 100% PROVEN yt-dlp + all notices -> public-release PASSES (0)
  $repo9 = New-SyntheticRepo -CaseName 'fully-compliant-public' -CreateFfmpegArchive -CreateYtdlpArchive -ForceAllYtdlpProven
  $r9 = Invoke-ComplianceGate -GateScript (Join-Path $repo9 'scripts\check-release-compliance.ps1') -Target 'public-release'
  Assert-Case '9. 100% COMPLIANT_COMPLETE synthetic release PASSES -Target public-release' `
    ($r9.ExitCode -eq 0 -and $r9.Output -match 'COMPLIANT_COMPLETE') `
    "(exit=$($r9.ExitCode))"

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
