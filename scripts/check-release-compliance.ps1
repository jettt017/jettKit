<#
.SYNOPSIS
  Automated Fail-Closed Release Compliance Gate for JettKit.
  Validates:
    1. Manifest presence & completeness (sidecar-manifest.json, ffmpeg-build-sources.json, ytdlp-compliance-sources.json)
    2. Required license & notice files in repo AND in NSIS installer script (jettkit-installer.nsi)
    3. FFmpeg Corresponding Source compliance (fail-closed for custom-minimal; btbn blocked for public-release)
    4. yt-dlp composite executable compliance manifest/archive & honest provenance status
    5. Target-specific policy:
       - internal-rc    : passes when all notices, manifests, FFmpeg COMPLIANT_COMPLETE, and yt-dlp compliance
                          integrity checks pass, while emitting explicit warnings for PARTIAL_UPSTREAM_BINARY_PROVENANCE
                          (or legacy btbn profile if selected).
       - public-release : FAIL-CLOSED (exits non-zero) if ANY source archive, license notice, manifest,
                          or public distribution provenance (such as yt-dlp PARTIAL_UPSTREAM_BINARY_PROVENANCE
                          or btbn profile) is not 100% proven complete.

.PARAMETER Target
  'internal-rc' (default) or 'public-release'.

.PARAMETER FfmpegProfile
  'custom-minimal' (default) or 'btbn'.

.PARAMETER ComplianceDir
  Directory containing generated compliance archives (defaults to <repoRoot>\dist-compliance).

.PARAMETER SidecarDir
  Optional directory containing live sidecars (e.g. ffmpeg.exe) for live -buildconf cross-check.

.PARAMETER RequireArchives
  Requires both FFmpeg Corresponding Source archive and yt-dlp compliance archive to exist on disk.
  Always enforced automatically when -Target public-release is specified.
#>

param(
  [ValidateSet('internal-rc', 'public-release')]
  [string]$Target = 'internal-rc',
  [ValidateSet('custom-minimal', 'btbn')]
  [string]$FfmpegProfile = 'custom-minimal',
  [string]$ComplianceDir = '',
  [string]$SidecarDir = '',
  [switch]$RequireArchives
)

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
if ([string]::IsNullOrWhiteSpace($ComplianceDir)) {
  $ComplianceDir = Join-Path $root 'dist-compliance'
}

$isPublicRelease = ($Target -eq 'public-release')
$mustHaveArchives = $RequireArchives.IsPresent -or $isPublicRelease

$passes = 0
$warnings = 0
$failures = 0

function Pass([string]$msg) {
  Write-Host "  [PASS] $msg" -ForegroundColor Green
  $script:passes++
}
function Warn([string]$msg) {
  Write-Host "  [WARN] $msg" -ForegroundColor Yellow
  $script:warnings++
}
function Fail([string]$msg) {
  Write-Host "  [FAIL] $msg" -ForegroundColor Red
  $script:failures++
}

Write-Host "=================================================================="
Write-Host "  JettKit Automated Release Compliance Gate"
Write-Host "  Target         : $Target"
Write-Host "  FFmpeg Profile : $FfmpegProfile"
Write-Host "  Compliance Dir : $ComplianceDir"
Write-Host "  Require Archive: $mustHaveArchives"
Write-Host "=================================================================="

# ------------------------------------------------------------------
# 1. Manifest Presence & Completeness
# ------------------------------------------------------------------
Write-Host "`n[1/4] Checking Compliance & Provenance Manifests..."

$sidecarManifestPath = Join-Path $PSScriptRoot 'sidecar-manifest.json'
$ffmpegSourcesPath   = Join-Path $PSScriptRoot 'ffmpeg-build-sources.json'
$ytdlpSourcesPath    = Join-Path $PSScriptRoot 'ytdlp-compliance-sources.json'

$sidecarManifest = $null
$ffmpegSources   = $null
$ytdlpSources    = $null

if (-not (Test-Path $sidecarManifestPath)) {
  Fail "Missing manifest: scripts/sidecar-manifest.json"
} else {
  try {
    $sidecarManifest = Get-Content $sidecarManifestPath -Raw -Encoding UTF8 | ConvertFrom-Json
    if ([int]$sidecarManifest.schemaVersion -lt 2) {
      Fail "scripts/sidecar-manifest.json schemaVersion must be >= 2 (got $($sidecarManifest.schemaVersion))"
    } elseif (-not $sidecarManifest.ffmpegProfiles -or -not $sidecarManifest.ffmpegProfiles.PSObject.Properties[$FfmpegProfile]) {
      Fail "scripts/sidecar-manifest.json missing ffmpegProfiles.$FfmpegProfile"
    } else {
      $profileObj = $sidecarManifest.ffmpegProfiles.$FfmpegProfile
      $badSidecarHashes = 0
      foreach ($f in @($profileObj.files)) {
        if ($f.sha256 -notmatch '^[0-9a-fA-F]{64}$') { $badSidecarHashes++ }
      }
      $pdfComp = $sidecarManifest.components | Where-Object { $_.id -eq 'pdfium-binaries' } | Select-Object -First 1
      $ytComp  = $sidecarManifest.components | Where-Object { $_.id -eq 'yt-dlp' } | Select-Object -First 1
      if ($badSidecarHashes -gt 0) {
        Fail "scripts/sidecar-manifest.json has $badSidecarHashes invalid SHA-256 entries in profile $FfmpegProfile"
      } elseif (-not $pdfComp -or -not $ytComp) {
        Fail "scripts/sidecar-manifest.json missing pdfium-binaries or yt-dlp component"
      } else {
        Pass "sidecar-manifest.json valid (schemaVersion=$($sidecarManifest.schemaVersion), profile=$FfmpegProfile, $($profileObj.files.Count) FFmpeg files + pdfium + yt-dlp)"
      }
    }
  } catch {
    Fail "Failed to parse scripts/sidecar-manifest.json: $($_.Exception.Message)"
  }
}

if (-not (Test-Path $ffmpegSourcesPath)) {
  Fail "Missing manifest: scripts/ffmpeg-build-sources.json"
} else {
  try {
    $ffmpegSources = Get-Content $ffmpegSourcesPath -Raw -Encoding UTF8 | ConvertFrom-Json
    $srcCount = @($ffmpegSources.sources).Count
    $coreFfmpeg = $ffmpegSources.sources | Where-Object { $_.id -eq 'ffmpeg' } | Select-Object -First 1
    $badFfmpegHashes = @($ffmpegSources.sources | Where-Object { $_.sha256 -notmatch '^[0-9a-fA-F]{64}$' -or [string]::IsNullOrWhiteSpace($_.license) -or [string]::IsNullOrWhiteSpace($_.licenseFileInTarball) }).Count
    if ($srcCount -eq 0 -or -not $coreFfmpeg -or $badFfmpegHashes -gt 0) {
      Fail "scripts/ffmpeg-build-sources.json incomplete (sources=$srcCount, badEntries=$badFfmpegHashes)"
    } else {
      Pass "ffmpeg-build-sources.json valid (FFmpeg $($ffmpegSources.ffmpegVersion), $srcCount pinned sources)"
    }
  } catch {
    Fail "Failed to parse scripts/ffmpeg-build-sources.json: $($_.Exception.Message)"
  }
}

if (-not (Test-Path $ytdlpSourcesPath)) {
  Fail "Missing manifest: scripts/ytdlp-compliance-sources.json"
} else {
  try {
    $ytdlpSources = Get-Content $ytdlpSourcesPath -Raw -Encoding UTF8 | ConvertFrom-Json
    $reqIds = @('yt-dlp', 'mutagen', 'certifi', 'pyinstaller')
    $missingReq = @()
    foreach ($rid in $reqIds) {
      $found = $ytdlpSources.sources | Where-Object { $_.id -eq $rid -and $_.sha256 -match '^[0-9a-fA-F]{64}$' } | Select-Object -First 1
      if (-not $found) { $missingReq += $rid }
    }
    if ($missingReq.Count -gt 0) {
      Fail "scripts/ytdlp-compliance-sources.json missing/invalid required sources: $($missingReq -join ', ')"
    } elseif ($sidecarManifest) {
      $ytSidecar = $sidecarManifest.components | Where-Object { $_.id -eq 'yt-dlp' } | Select-Object -First 1
      if ($ytSidecar -and ($ytSidecar.files[0].sha256.ToLowerInvariant() -ne $ytdlpSources.ytdlpBinarySha256.ToLowerInvariant())) {
        Fail "yt-dlp.exe SHA-256 mismatch between sidecar-manifest.json and ytdlp-compliance-sources.json"
      } else {
        Pass "ytdlp-compliance-sources.json valid (yt-dlp $($ytdlpSources.ytdlpVersion), status=$($ytdlpSources.overallComplianceStatus), $(@($ytdlpSources.sources).Count) pinned sources)"
      }
    }
  } catch {
    Fail "Failed to parse scripts/ytdlp-compliance-sources.json: $($_.Exception.Message)"
  }
}

# ------------------------------------------------------------------
# 2. Required License & Notice Files (Repo + NSIS Installer Script)
# ------------------------------------------------------------------
Write-Host "`n[2/4] Checking Required License & Notice Files (Repo + NSIS)..."

$requiredRootNotices = @(
  @{ Path = 'LICENSE'; MinBytes = 500 },
  @{ Path = 'NOTICE'; MinBytes = 500 },
  @{ Path = 'THIRD_PARTY_LICENSES.md'; MinBytes = 1000 }
)

foreach ($item in $requiredRootNotices) {
  $fullPath = Join-Path $root $item.Path
  if (-not (Test-Path $fullPath)) {
    Fail "Missing required root notice/license file: $($item.Path)"
  } else {
    $len = (Get-Item $fullPath).Length
    if ($len -lt $item.MinBytes) {
      Fail "Required file appears truncated: $($item.Path) ($len bytes < $($item.MinBytes))"
    } else {
      Pass "Present: $($item.Path) ($len bytes)"
    }
  }
}

$requiredLicensesDirFiles = @(
  @{ Name = 'LICENSE.GPLv3'; MinBytes = 30000 },
  @{ Name = 'LICENSE.GPLv2.txt'; MinBytes = 15000 },
  @{ Name = 'LICENSE.APACHE-2.0.txt'; MinBytes = 1000 },
  @{ Name = 'LICENSE.MPL-2.0.txt'; MinBytes = 15000 },
  @{ Name = 'LICENSE.GCC-EXCEPTION-3.1.txt'; MinBytes = 1000 },
  @{ Name = 'LICENSE.MINGW-W64-WINPTHREADS.txt'; MinBytes = 500 },
  @{ Name = 'LICENSE.PYINSTALLER.txt'; MinBytes = 15000 }
)

foreach ($lic in $requiredLicensesDirFiles) {
  $fullPath = Join-Path $root ("licenses\" + $lic.Name)
  if (-not (Test-Path $fullPath)) {
    Fail "Missing required license file: licenses/$($lic.Name)"
  } else {
    $len = (Get-Item $fullPath).Length
    if ($len -lt $lic.MinBytes) {
      Fail "License file appears truncated: licenses/$($lic.Name) ($len bytes < $($lic.MinBytes))"
    } else {
      Pass "Present: licenses/$($lic.Name) ($len bytes)"
    }
  }
}

# Verify NSIS installer script packages and uninstalls all notices & licenses/
$nsisScriptPath = Join-Path $root 'installer\hybrid\nsis\jettkit-installer.nsi'
if (-not (Test-Path $nsisScriptPath)) {
  Fail "Missing NSIS installer script: installer/hybrid/nsis/jettkit-installer.nsi"
} else {
  $nsisContent = Get-Content $nsisScriptPath -Raw -Encoding UTF8
  $nsisChecks = @(
    @{ Name = 'NSIS defines ROOT_LICENSE_PATH'; Pattern = 'ROOT_LICENSE_PATH' },
    @{ Name = 'NSIS defines NOTICE_PATH'; Pattern = 'NOTICE_PATH' },
    @{ Name = 'NSIS defines LICENSE_PATH (THIRD_PARTY_LICENSES.md)'; Pattern = 'THIRD_PARTY_LICENSES\.md' },
    @{ Name = 'NSIS defines STAGED_LICENSES_DIR'; Pattern = 'STAGED_LICENSES_DIR' },
    @{ Name = 'NSIS installs ROOT_LICENSE_PATH'; Pattern = 'File\s+"\$\{ROOT_LICENSE_PATH\}"' },
    @{ Name = 'NSIS installs NOTICE_PATH'; Pattern = 'File\s+"\$\{NOTICE_PATH\}"' },
    @{ Name = 'NSIS installs LICENSE_PATH'; Pattern = 'File\s+"\$\{LICENSE_PATH\}"' },
    @{ Name = 'NSIS installs STAGED_LICENSES_DIR into $INSTDIR\licenses'; Pattern = 'SetOutPath\s+"\$INSTDIR\\licenses"[\s\S]*?File\s+"\$\{STAGED_LICENSES_DIR\}\\\*\.\*"' },
    @{ Name = 'NSIS uninstall removes LICENSE, NOTICE, THIRD_PARTY_LICENSES.md & licenses/'; Pattern = 'RMDir\s+/r\s+"\$INSTDIR\\licenses"[\s\S]*?Delete\s+"\$INSTDIR\\LICENSE"[\s\S]*?Delete\s+"\$INSTDIR\\NOTICE"[\s\S]*?Delete\s+"\$INSTDIR\\THIRD_PARTY_LICENSES\.md"' }
  )
  foreach ($chk in $nsisChecks) {
    if ($nsisContent -match $chk.Pattern) {
      Pass $chk.Name
    } else {
      Fail "NSIS packaging check failed: $($chk.Name)"
    }
  }
}

# ------------------------------------------------------------------
# 3. FFmpeg Corresponding Source Verification (Fail-Closed)
# ------------------------------------------------------------------
Write-Host "`n[3/4] Verifying FFmpeg Corresponding Source Compliance ($FfmpegProfile)..."

$verifyFfmpegScript = Join-Path $PSScriptRoot 'verify-corresponding-source.ps1'
if (-not (Test-Path $verifyFfmpegScript)) {
  Fail "Missing script: scripts/verify-corresponding-source.ps1"
} elseif ($sidecarManifest -and $sidecarManifest.ffmpegProfiles.PSObject.Properties[$FfmpegProfile]) {
  $profileObj = $sidecarManifest.ffmpegProfiles.$FfmpegProfile
  $ffmpegStatus = [string]$profileObj.complianceStatus

  if ($FfmpegProfile -eq 'custom-minimal') {
    if ($ffmpegStatus -ne 'COMPLIANT_COMPLETE') {
      Fail "FFmpeg custom-minimal complianceStatus must be COMPLIANT_COMPLETE (got: '$ffmpegStatus')"
    } elseif ($profileObj.correspondingSourceSha256 -notmatch '^[0-9a-fA-F]{64}$') {
      Fail "FFmpeg custom-minimal missing valid correspondingSourceSha256 in sidecar-manifest.json"
    } else {
      Pass "FFmpeg custom-minimal manifest status is COMPLIANT_COMPLETE (Corresponding Source SHA-256 pinned: $($profileObj.correspondingSourceSha256))"
    }
  } else {
    # btbn legacy profile
    if ($isPublicRelease) {
      Fail "FAIL-CLOSED (public-release): FFmpeg profile 'btbn' has status '$ffmpegStatus' and is BLOCKED for public GPLv3 distribution."
    } else {
      Warn "FFmpeg profile 'btbn' selected in internal-rc mode (status: $ffmpegStatus). Public GPLv3 distribution is BLOCKED with btbn."
    }
  }

  $ffmpegMode = if ($FfmpegProfile -eq 'custom-minimal') { 'minimal' } else { 'legacy-btbn' }
  $ffArgs = @('-ExecutionPolicy', 'Bypass', '-File', $verifyFfmpegScript, '-Mode', $ffmpegMode, '-OutputDir', $ComplianceDir)
  if (-not [string]::IsNullOrWhiteSpace($SidecarDir)) {
    $ffArgs += @('-SidecarDir', $SidecarDir)
  }
  if ($mustHaveArchives) {
    $ffArgs += '-RequireArchive'
  } else {
    $ffArgs += '-ValidateOnly'
  }
  if ($isPublicRelease -or $FfmpegProfile -eq 'custom-minimal') {
    $ffArgs += '-FailOnBlockedCompliance'
  }

  $ffOutput = & powershell @ffArgs 2>&1
  $ffExit = $LASTEXITCODE
  if ($ffExit -ne 0) {
    Fail "verify-corresponding-source.ps1 (-Mode $ffmpegMode) FAILED (exit=$ffExit)"
    foreach ($line in $ffOutput) {
      if ("$line" -match '\[FAIL\]') { Write-Host "    $line" -ForegroundColor Red }
    }
  } else {
    Pass "verify-corresponding-source.ps1 (-Mode $ffmpegMode, RequireArchive=$mustHaveArchives) PASSED"
  }
}

# ------------------------------------------------------------------
# 4. yt-dlp Composite Executable Compliance Verification
# ------------------------------------------------------------------
Write-Host "`n[4/4] Verifying yt-dlp Compliance Manifest, Archive & Provenance..."

$verifyYtdlpScript = Join-Path $PSScriptRoot 'verify-ytdlp-compliance.ps1'
if (-not (Test-Path $verifyYtdlpScript)) {
  Fail "Missing script: scripts/verify-ytdlp-compliance.ps1"
} elseif ($ytdlpSources) {
  $ytStatus = [string]$ytdlpSources.overallComplianceStatus

  $ytArgs = @('-ExecutionPolicy', 'Bypass', '-File', $verifyYtdlpScript, '-OutputDir', $ComplianceDir)
  if ($mustHaveArchives) {
    $ytArgs += '-RequireArchive'
  } else {
    $ytArgs += '-ValidateOnly'
  }
  if ($isPublicRelease) {
    $ytArgs += '-FailOnUnprovenBinary'
  }

  $ytOutput = & powershell @ytArgs 2>&1
  $ytExit = $LASTEXITCODE

  if ($ytExit -ne 0) {
    Fail "verify-ytdlp-compliance.ps1 (Target=$Target, RequireArchive=$mustHaveArchives) FAILED (exit=$ytExit)"
    foreach ($line in $ytOutput) {
      if ("$line" -match '\[FAIL\]') { Write-Host "    $line" -ForegroundColor Red }
    }
  } else {
    Pass "verify-ytdlp-compliance.ps1 integrity verification PASSED"
  }

  # Explicit provenance gate & warning policy
  $unprovenList = New-Object System.Collections.Generic.List[string]
  foreach ($s in @($ytdlpSources.sources)) {
    if ($s.provenanceStatus -in @('PARTIAL_UPSTREAM_BINARY', 'UNPROVEN_UPSTREAM_BINARY')) {
      $unprovenList.Add("$($s.id) ($($s.provenanceStatus))")
    }
  }
  foreach ($a in @($ytdlpSources.additionalBundledComponents)) {
    if ($a.provenanceStatus -in @('PARTIAL_UPSTREAM_BINARY', 'UNPROVEN_UPSTREAM_BINARY')) {
      $unprovenList.Add("$($a.id) ($($a.provenanceStatus))")
    }
  }

  if ($ytStatus -ne 'COMPLIANT_COMPLETE' -or $unprovenList.Count -gt 0) {
    if ($isPublicRelease) {
      if ($ytExit -eq 0) {
        Fail "FAIL-CLOSED (public-release): yt-dlp overallComplianceStatus is '$ytStatus' with $($unprovenList.Count) partial/unproven upstream binary components ($($unprovenList -join ', ')). Public stable release requires 100% PROVEN binary-to-source provenance."
      }
    } else {
      Warn "yt-dlp.exe provenance status is '$ytStatus' ($($unprovenList.Count) upstream prebuilt components: $($unprovenList -join ', ')). Allowed ONLY for internal-rc pre-release; public-release target WILL FAIL CLOSED until yt-dlp.exe is built from source or provenance is 100% PROVEN."
    }
  } else {
    Pass "yt-dlp compliance provenance is 100% COMPLIANT_COMPLETE"
  }
}

# ------------------------------------------------------------------
# Final Summary & Verdict
# ------------------------------------------------------------------
$verdict = if ($failures -gt 0) {
  'FAILED_BLOCKED'
} elseif ($warnings -gt 0) {
  'INTERNAL_RC_PASS_WITH_WARNINGS'
} else {
  'COMPLIANT_COMPLETE'
}

Write-Host "`n=================================================================="
Write-Host "  Release Compliance Gate Summary (Target: $Target)"
Write-Host "  Passes   : $passes"
Write-Host "  Warnings : $warnings"
Write-Host "  Failures : $failures"
Write-Host "  Verdict  : $verdict"
Write-Host "=================================================================="

if ($failures -gt 0) { exit 1 }
exit 0
