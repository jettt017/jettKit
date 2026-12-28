<#
.SYNOPSIS
  Verifies yt-dlp compliance metadata, source archive SHA-256, SBOM, build provenance,
  license inventory, binary-to-source mapping, live executable integrity/version, and
  honest provenance classification for both:
    - custom-minimal (default): JettKit Custom Minimal yt-dlp (Run 52242861600, CPython 3.13.17,
      OpenSSL 3.5.9 Apache-2.0, no mutagen/curl_cffi, byte-for-byte reproducible).
    - upstream (legacy rollback): Upstream prebuilt yt-dlp 2026.08.19 (PARTIAL_UPSTREAM_BINARY_PROVENANCE).

.PARAMETER Profile
  'custom-minimal' (default) or 'upstream'.

.PARAMETER OutputDir
  Directory containing compliance source archives (.tar.gz, .sha256, source-manifest.json / ytdlp-compliance-manifest.json).

.PARAMETER MetadataDir
  Optional directory containing custom-minimal verification metadata
  (build-provenance.json, sbom.cdx.json, license-inventory.json, inspection-report.json, binary-to-source-mapping.json).
  Defaults to OutputDir when omitted.

.PARAMETER SidecarDir
  Optional directory containing live yt-dlp.exe for SHA-256 & --version verification.

.PARAMETER ValidateOnly
  Validates repository manifests and, if archives/metadata exist in OutputDir, verifies them.

.PARAMETER RequireArchive
  Fails closed if the source archive, .sha256, manifest, or (for custom-minimal) required provenance/SBOM/license metadata is missing.

.PARAMETER FailOnUnprovenBinary
  Strict fail-closed gate:
    - For upstream: always FAILS because upstream prebuilt yt-dlp.exe has PARTIAL_UPSTREAM_BINARY_PROVENANCE.
    - For custom-minimal: requires complete source archive + provenance + SBOM + license inventory + inspection report
      with 0 forbidden/unproven components and BYTE_FOR_BYTE_REPRODUCIBLE verification.
#>

param(
  [ValidateSet('custom-minimal', 'upstream')]
  [string]$Profile = 'custom-minimal',
  [string]$OutputDir = (Join-Path $PSScriptRoot '..\dist-compliance'),
  [string]$MetadataDir = '',
  [string]$SidecarDir = '',
  [switch]$ValidateOnly,
  [switch]$RequireArchive,
  [switch]$FailOnUnprovenBinary
)

$ErrorActionPreference = 'Stop'

if ([string]::IsNullOrWhiteSpace($MetadataDir)) {
  $MetadataDir = $OutputDir
}

$sidecarManifestPath = Join-Path $PSScriptRoot 'sidecar-manifest.json'
$buildSourcesPath    = Join-Path $PSScriptRoot 'ytdlp-build-sources.json'
$upstreamSpecPath    = Join-Path $PSScriptRoot 'ytdlp-compliance-sources.json'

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
Write-Host "  Profile     : $Profile"
Write-Host "  OutputDir   : $OutputDir"
Write-Host "  MetadataDir : $MetadataDir"
if (-not [string]::IsNullOrWhiteSpace($SidecarDir)) {
  Write-Host "  SidecarDir  : $SidecarDir"
}
Write-Host "=================================================================="

if (-not (Test-Path $sidecarManifestPath)) { Fail "Missing scripts/sidecar-manifest.json"; exit 1 }
$sidecarManifest = Get-Content $sidecarManifestPath -Raw -Encoding UTF8 | ConvertFrom-Json

# ==================================================================
# MODE A: CUSTOM-MINIMAL PROFILE (DEFAULT — PHASE 7.7.4)
# ==================================================================
if ($Profile -eq 'custom-minimal') {
  if (-not (Test-Path $buildSourcesPath)) { Fail "Missing scripts/ytdlp-build-sources.json"; exit 1 }
  $buildSpec = Get-Content $buildSourcesPath -Raw -Encoding UTF8 | ConvertFrom-Json

  if (-not $sidecarManifest.ytDlpProfiles -or -not $sidecarManifest.ytDlpProfiles.PSObject.Properties['custom-minimal']) {
    Fail "scripts/sidecar-manifest.json missing ytDlpProfiles.custom-minimal"
    exit 1
  }
  $ytProfile = $sidecarManifest.ytDlpProfiles.'custom-minimal'
  $pinnedExeSha = [string]$ytProfile.files[0].sha256
  $pinnedExeShaLower = $pinnedExeSha.ToLowerInvariant()

  # 1. Cross-check sidecar-manifest.json vs ytdlp-build-sources.json
  if ($pinnedExeShaLower -notmatch '^[0-9a-f]{64}$') {
    Fail "Invalid pinned yt-dlp.exe SHA-256 in sidecar-manifest.json"
  } else {
    Pass "Pinned custom-minimal yt-dlp.exe SHA-256: $pinnedExeShaLower"
  }

  $defaultComp = $sidecarManifest.components | Where-Object { $_.id -eq 'yt-dlp' } | Select-Object -First 1
  if ($sidecarManifest.defaultYtDlpProfile -eq 'custom-minimal') {
    if (-not $defaultComp -or $defaultComp.files[0].sha256.ToLowerInvariant() -ne $pinnedExeShaLower) {
      Fail "Default components[yt-dlp] SHA-256 does not match ytDlpProfiles.custom-minimal"
    } else {
      Pass "Default components[yt-dlp] matches custom-minimal profile"
    }
  }

  if ($ytProfile.version -ne $buildSpec.ytdlp.version) {
    Fail "yt-dlp version mismatch: sidecar-manifest=$($ytProfile.version) vs ytdlp-build-sources=$($buildSpec.ytdlp.version)"
  } else {
    Pass "yt-dlp version pinned: $($ytProfile.version)"
  }

  if ($ytProfile.ytdlpCommit -ne $buildSpec.ytdlp.commit) {
    Fail "yt-dlp commit mismatch: sidecar-manifest=$($ytProfile.ytdlpCommit) vs ytdlp-build-sources=$($buildSpec.ytdlp.commit)"
  } else {
    Pass "yt-dlp commit pinned: $($ytProfile.ytdlpCommit)"
  }

  if ($ytProfile.pythonVersion -ne $buildSpec.pythonRuntime.version) {
    Fail "Python version mismatch: sidecar-manifest=$($ytProfile.pythonVersion) vs ytdlp-build-sources=$($buildSpec.pythonRuntime.version)"
  } else {
    Pass "CPython runtime pinned: $($ytProfile.pythonVersion)"
  }

  if ($ytProfile.opensslVersion -notmatch '^OpenSSL 3\.' -or [int]$buildSpec.pythonRuntime.expectedOpenSslMajor -ne 3 -or $buildSpec.pythonRuntime.expectedOpenSslLicense -ne 'Apache-2.0') {
    Fail "OpenSSL must be 3.x Apache-2.0 (got version='$($ytProfile.opensslVersion)', major=$($buildSpec.pythonRuntime.expectedOpenSslMajor), license=$($buildSpec.pythonRuntime.expectedOpenSslLicense))"
  } else {
    Pass "OpenSSL 3.x Apache-2.0 verified: $($ytProfile.opensslVersion)"
  }

  if ($ytProfile.upxEnabled -ne $false) {
    Fail "UPX must be disabled (upxEnabled=false) for custom-minimal yt-dlp"
  } else {
    Pass "UPX disabled (--noupx)"
  }

  if ($ytProfile.reproducibility -ne 'BYTE_FOR_BYTE_REPRODUCIBLE') {
    Fail "Expected reproducibility=BYTE_FOR_BYTE_REPRODUCIBLE (got '$($ytProfile.reproducibility)')"
  } else {
    Pass "Reproducibility pinned: $($ytProfile.reproducibility)"
  }

  if ([string]::IsNullOrWhiteSpace($ytProfile.githubRunId) -or $ytProfile.githubSha -notmatch '^[0-9a-fA-F]{40}$' -or $ytProfile.buildWorkflow -ne '.github/workflows/build-minimal-ytdlp.yml') {
    Fail "Invalid CI build provenance in sidecar-manifest.json (runId=$($ytProfile.githubRunId), sha=$($ytProfile.githubSha), workflow=$($ytProfile.buildWorkflow))"
  } else {
    Pass "CI build provenance pinned (Run $($ytProfile.githubRunId), sha=$($ytProfile.githubSha.Substring(0,12))...)"
  }

  if ($ytProfile.sourceArchiveSha256 -notmatch '^[0-9a-fA-F]{64}$') {
    Fail "Invalid sourceArchiveSha256 in sidecar-manifest.json"
  } else {
    Pass "Source archive SHA-256 pinned: $($ytProfile.sourceArchiveSha256)"
  }

  # Validate all runtimePackages & buildTools have licenses and valid hashes, and no forbidden packages
  $forbiddenIds = @('mutagen', 'curl_cffi', 'curl-cffi', 'libcurl', 'websockets', 'secretstorage', 'cryptography')
  $allowedPkgIds = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
  foreach ($baseId in @('yt-dlp', 'cpython', 'openssl', 'pyinstaller-bootloader', 'microsoft-crt')) {
    [void]$allowedPkgIds.Add($baseId)
  }

  $expectedSourceFiles = New-Object System.Collections.Generic.List[string]
  $expectedSourceShaMap = @{}
  $expectedSourceFiles.Add($buildSpec.ytdlp.fileName)
  $expectedSourceShaMap[$buildSpec.ytdlp.fileName] = $buildSpec.ytdlp.sha256.ToLowerInvariant()
  $expectedSourceFiles.Add($buildSpec.pythonRuntime.fileName)
  $expectedSourceShaMap[$buildSpec.pythonRuntime.fileName] = $buildSpec.pythonRuntime.sha256.ToLowerInvariant()

  foreach ($pkg in @($buildSpec.runtimePackages)) {
    if ($forbiddenIds -contains $pkg.id.ToLowerInvariant()) {
      Fail "Forbidden package present in ytdlp-build-sources.json runtimePackages: $($pkg.id)"
    }
    if ([string]::IsNullOrWhiteSpace($pkg.license)) {
      Fail "Missing dependency license in ytdlp-build-sources.json for runtimePackage: $($pkg.id)"
    }
    if ($pkg.sdistSha256 -notmatch '^[0-9a-fA-F]{64}$' -or $pkg.wheelSha256 -notmatch '^[0-9a-fA-F]{64}$') {
      Fail "Invalid sdist/wheel SHA-256 in ytdlp-build-sources.json for: $($pkg.id)"
    }
    [void]$allowedPkgIds.Add($pkg.id)
    [void]$allowedPkgIds.Add($pkg.name)
    $expectedSourceFiles.Add($pkg.sdistFileName)
    $expectedSourceShaMap[$pkg.sdistFileName] = $pkg.sdistSha256.ToLowerInvariant()
  }

  foreach ($tool in @($buildSpec.buildTools)) {
    if ([string]::IsNullOrWhiteSpace($tool.license)) {
      Fail "Missing dependency license in ytdlp-build-sources.json for buildTool: $($tool.id)"
    }
    if ($tool.sdistSha256 -notmatch '^[0-9a-fA-F]{64}$' -or $tool.wheelSha256 -notmatch '^[0-9a-fA-F]{64}$') {
      Fail "Invalid sdist/wheel SHA-256 in ytdlp-build-sources.json for buildTool: $($tool.id)"
    }
    $expectedSourceFiles.Add($tool.sdistFileName)
    $expectedSourceShaMap[$tool.sdistFileName] = $tool.sdistSha256.ToLowerInvariant()
  }
  Pass "Validated $(@($buildSpec.runtimePackages).Count) runtimePackages + $(@($buildSpec.buildTools).Count) buildTools (0 forbidden packages, all licenses & hashes pinned)"

  # 2. Optional live executable check (Negative tests #5 Incorrect binary version & #9 Unverified executable)
  if (-not [string]::IsNullOrWhiteSpace($SidecarDir)) {
    $liveExe = Join-Path $SidecarDir 'yt-dlp.exe'
    if (-not (Test-Path $liveExe)) {
      Fail "Unverified executable: yt-dlp.exe not found in SidecarDir ($SidecarDir)"
    } else {
      $liveSha = Get-Sha256Hex $liveExe
      if ($liveSha -ne $pinnedExeShaLower) {
        Fail "Unverified executable: live yt-dlp.exe SHA-256 ($liveSha) does not match pinned manifest ($pinnedExeShaLower)"
      } else {
        Pass "Live yt-dlp.exe SHA-256 matches pinned custom-minimal manifest ($liveSha)"
      }

      try {
        $prevEap = $ErrorActionPreference
        $ErrorActionPreference = 'Continue'
        $verOut = (& $liveExe --ignore-config --version 2>&1 | Out-String).Trim()
        $verExit = $LASTEXITCODE
        $ErrorActionPreference = $prevEap
        if ($verExit -ne 0 -or $verOut -ne $ytProfile.version) {
          Fail "Incorrect binary version: live yt-dlp.exe returned '$verOut' (exit=$verExit), expected '$($ytProfile.version)'"
        } else {
          Pass "Live yt-dlp.exe --version verified: $verOut"
        }
      } catch {
        Fail "Incorrect binary version: failed to execute live yt-dlp.exe: $($_.Exception.Message)"
      }
    }
  }

  # 3. Source archive & verification metadata checks
  $archiveName = if ($ytProfile.sourceArchiveName) { $ytProfile.sourceArchiveName } else { 'JettKit-ytdlp-Minimal-Source-Archive.tar.gz' }
  $archivePath = Join-Path $OutputDir $archiveName
  $shaFilePath = "$archivePath.sha256"
  $srcManifestPath = Join-Path $OutputDir 'ytdlp-source-manifest.json'
  if (-not (Test-Path $srcManifestPath)) {
    $srcManifestPath = Join-Path $OutputDir 'source-manifest.json'
  }

  $provPath = Join-Path $MetadataDir 'build-provenance.json'
  $sbomPath = Join-Path $MetadataDir 'sbom.cdx.json'
  $licInvPath = Join-Path $MetadataDir 'license-inventory.json'
  $inspPath = Join-Path $MetadataDir 'inspection-report.json'
  $mapPath = Join-Path $MetadataDir 'binary-to-source-mapping.json'

  $hasArchive = (Test-Path $archivePath) -and (Test-Path $shaFilePath)
  $mustVerifyBundle = $RequireArchive.IsPresent -or $FailOnUnprovenBinary.IsPresent -or (-not $ValidateOnly.IsPresent)

  if (-not $hasArchive) {
    if ($mustVerifyBundle) {
      Fail "Missing source archive: $archiveName (or .sha256) not found in $OutputDir"
    } else {
      Write-Host "  [INFO] No generated custom-minimal source archive in $OutputDir (-ValidateOnly mode; repo manifest checks passed)."
    }
  } else {
    Write-Host "`nVerifying custom-minimal yt-dlp source archive in $OutputDir..."
    $actualSha = Get-Sha256Hex $archivePath
    $expectedShaFile = ((Get-Content $shaFilePath -Raw -Encoding UTF8).Trim() -split '\s+')[0].ToLowerInvariant()
    $pinnedArchiveSha = $ytProfile.sourceArchiveSha256.ToLowerInvariant()

    if ($actualSha -ne $expectedShaFile) {
      Fail "Invalid checksum: $archiveName actual SHA-256 ($actualSha) != .sha256 file ($expectedShaFile)"
    } elseif ($actualSha -ne $pinnedArchiveSha) {
      Fail "Invalid checksum: $archiveName actual SHA-256 ($actualSha) != sidecar-manifest sourceArchiveSha256 ($pinnedArchiveSha)"
    } else {
      Pass "Source archive SHA-256 matches .sha256 and sidecar-manifest ($actualSha)"
    }

    if (Test-Path $srcManifestPath) {
      $srcMan = Get-Content $srcManifestPath -Raw -Encoding UTF8 | ConvertFrom-Json
      if ($srcMan.ytdlpVersion -and $srcMan.ytdlpVersion -ne $ytProfile.version) {
        Fail "Incorrect binary version in source-manifest.json: $($srcMan.ytdlpVersion) != $($ytProfile.version)"
      }
      if (-not $srcMan.outputArchive -or $srcMan.outputArchive.sha256.ToLowerInvariant() -ne $actualSha) {
        Fail "Invalid checksum: source-manifest.json outputArchive.sha256 does not match actual archive"
      } else {
        Pass "source-manifest.json outputArchive.sha256 matches actual archive"
      }
    } elseif ($mustVerifyBundle) {
      Fail "Missing source-manifest.json in $OutputDir"
    }

    # Inspect tar.gz contents
    $tarEntries = @(& tar.exe -tzf $archivePath)
    if ($LASTEXITCODE -ne 0) {
      Fail "tar.exe -tzf failed on $archivePath (exit=$LASTEXITCODE)"
    } else {
      $tarSet = New-Object 'System.Collections.Generic.HashSet[string]'
      foreach ($e in $tarEntries) { [void]$tarSet.Add(($e -replace '^\./', '')) }

      foreach ($sf in $expectedSourceFiles) {
        $tarRel = "sources/$sf"
        if (-not $tarSet.Contains($tarRel)) {
          Fail "Missing source archive entry: $tarRel not found in $archiveName"
        }
      }
      Pass "Verified $($expectedSourceFiles.Count)/$($expectedSourceFiles.Count) pinned source tarballs inside $archiveName"

      $requiredNotices = @(
        'licenses/THIRD_PARTY_LICENSES.txt',
        'licenses/LICENSE.MPL-2.0.txt',
        'licenses/LICENSE.APACHE-2.0.txt',
        'licenses/LICENSE.PYINSTALLER.txt',
        'licenses/LICENSE.GPLv2.txt'
      )
      foreach ($rn in $requiredNotices) {
        if (-not $tarSet.Contains($rn)) {
          Fail "Missing notices: $rn not found inside $archiveName"
        }
      }
      Pass "Verified $($requiredNotices.Count)/$($requiredNotices.Count) required license/notice files inside $archiveName"
    }
  }

  # 4. Verify provenance, SBOM, license inventory, inspection report, and binary-to-source mapping
  $anyMetaPresent = (Test-Path $provPath) -or (Test-Path $sbomPath) -or (Test-Path $licInvPath) -or (Test-Path $inspPath) -or (Test-Path $mapPath)
  if ($mustVerifyBundle -or $anyMetaPresent) {
    Write-Host "`nVerifying custom-minimal yt-dlp provenance, SBOM, license inventory & inspection metadata..."

    # 4a. build-provenance.json (Negative tests #5, #6, #8)
    if (-not (Test-Path $provPath)) {
      Fail "Invalid build provenance: missing build-provenance.json in $MetadataDir"
    } else {
      $prov = Get-Content $provPath -Raw -Encoding UTF8 | ConvertFrom-Json
      if (-not $prov.builder -or
          $prov.builder.githubRepository -ne $ytProfile.githubRepo -or
          [string]$prov.builder.githubRunId -ne [string]$ytProfile.githubRunId -or
          $prov.builder.githubWorkflow -ne $ytProfile.buildWorkflow -or
          $prov.builder.githubSha -ne $ytProfile.githubSha) {
        Fail "Invalid build provenance: builder identity mismatch in build-provenance.json (repo=$($prov.builder.githubRepository), runId=$($prov.builder.githubRunId), workflow=$($prov.builder.githubWorkflow))"
      } elseif (-not $prov.inputs -or $prov.inputs.ytdlpVersion -ne $ytProfile.version) {
        Fail "Incorrect binary version in build-provenance.json: '$($prov.inputs.ytdlpVersion)' != '$($ytProfile.version)'"
      } elseif ($prov.inputs.ytdlpCommit -ne $ytProfile.ytdlpCommit -or
                $prov.inputs.ytdlpTarballSha256.ToLowerInvariant() -ne $buildSpec.ytdlp.sha256.ToLowerInvariant() -or
                $prov.inputs.upxEnabled -ne $false) {
        Fail "Invalid build provenance: inputs mismatch in build-provenance.json (commit/tarballSha256/upxEnabled)"
      } elseif (-not $prov.outputs -or -not $prov.outputs.reproducibility -or
                $prov.outputs.reproducibility.sha256Identical -ne $true -or
                $prov.outputs.reproducibility.reproducibilityClassification -ne 'BYTE_FOR_BYTE_REPRODUCIBLE') {
        Fail "Invalid build provenance: reproducibility check failed in build-provenance.json"
      } elseif ($prov.outputs.buildA.sha256.ToLowerInvariant() -ne $pinnedExeShaLower -or
                $prov.outputs.buildB.sha256.ToLowerInvariant() -ne $pinnedExeShaLower) {
        Fail "Source-to-binary mismatch: build-provenance.json buildA/buildB SHA-256 does not match pinned yt-dlp.exe ($pinnedExeShaLower)"
      } else {
        Pass "build-provenance.json verified (Run $($prov.builder.githubRunId), BYTE_FOR_BYTE_REPRODUCIBLE, SHA-256 matches pinned executable)"
      }
    }

    # 4b. binary-to-source-mapping.json (Negative test #6)
    if (-not (Test-Path $mapPath)) {
      Fail "Source-to-binary mismatch: missing binary-to-source-mapping.json in $MetadataDir"
    } else {
      $bmap = Get-Content $mapPath -Raw -Encoding UTF8 | ConvertFrom-Json
      if ($bmap.targetSha256.ToLowerInvariant() -ne $pinnedExeShaLower) {
        Fail "Source-to-binary mismatch: binary-to-source-mapping.json targetSha256 ($($bmap.targetSha256)) != pinned yt-dlp.exe ($pinnedExeShaLower)"
      } else {
        $badMap = 0
        foreach ($m in @($bmap.mappings)) {
          if (-not $m.sourceArchiveFile -or -not $expectedSourceShaMap.ContainsKey($m.sourceArchiveFile)) {
            Fail "Source-to-binary mismatch: unpinned sourceArchiveFile '$($m.sourceArchiveFile)' for component '$($m.component)'"
            $badMap++
          } elseif ($m.sourceSha256.ToLowerInvariant() -ne $expectedSourceShaMap[$m.sourceArchiveFile]) {
            Fail "Source-to-binary mismatch: sourceSha256 mismatch for '$($m.component)' ($($m.sourceArchiveFile))"
            $badMap++
          }
        }
        if ($badMap -eq 0) {
          Pass "binary-to-source-mapping.json verified ($(@($bmap.mappings).Count) mappings match pinned sources & executable)"
        }
      }
    }

    # 4c. license-inventory.json (Negative tests #3 Missing dependency license & #4 Unknown bundled dependency)
    if (-not (Test-Path $licInvPath)) {
      Fail "Missing dependency license metadata: license-inventory.json not found in $MetadataDir"
    } else {
      $licInv = Get-Content $licInvPath -Raw -Encoding UTF8 | ConvertFrom-Json
      if ($licInv.strongCopyleftRuntimePresent -ne $false -or $licInv.mutagenPresent -ne $false -or $licInv.openssl11Present -ne $false -or $licInv.openssl3Apache20Present -ne $true) {
        Fail "License policy violation in license-inventory.json (strongCopyleft=$($licInv.strongCopyleftRuntimePresent), mutagen=$($licInv.mutagenPresent), openssl11=$($licInv.openssl11Present), openssl3=$($licInv.openssl3Apache20Present))"
      }
      $allowedProvStatuses = @(
        'PROVEN_SOURCE_BUILT',
        'PROVEN_PURE_PYTHON_WITH_SDIST',
        'PROVEN_PINNED_PYPI_WHEEL_WITH_SDIST',
        'UPSTREAM_OFFICIAL_RUNTIME_BINARY',
        'SYSTEM_RUNTIME_PROPRIETARY_NOTICE'
      )
      $unknownDeps = @()
      $missingLicDeps = @()
      $unprovenDeps = @()
      foreach ($comp in @($licInv.components)) {
        if (-not $allowedPkgIds.Contains([string]$comp.id)) {
          $unknownDeps += [string]$comp.id
        }
        if ([string]::IsNullOrWhiteSpace([string]$comp.license) -or ([string]$comp.license).Trim().ToUpperInvariant() -eq 'UNKNOWN') {
          $missingLicDeps += [string]$comp.id
        }
        if ($allowedProvStatuses -notcontains [string]$comp.provenanceStatus) {
          $unprovenDeps += "$($comp.id) ($($comp.provenanceStatus))"
        }
      }
      if ($unknownDeps.Count -gt 0) {
        Fail "Unknown bundled dependency in license-inventory.json: $($unknownDeps -join ', ')"
      }
      if ($missingLicDeps.Count -gt 0) {
        Fail "Missing dependency license in license-inventory.json: $($missingLicDeps -join ', ')"
      }
      if ($unprovenDeps.Count -gt 0) {
        Fail "Unproven/invalid provenanceStatus in license-inventory.json: $($unprovenDeps -join ', ')"
      }
      if ($unknownDeps.Count -eq 0 -and $missingLicDeps.Count -eq 0 -and $unprovenDeps.Count -eq 0) {
        Pass "license-inventory.json verified ($(@($licInv.components).Count) known components, 0 missing licenses, 0 mutagen/OpenSSL 1.1)"
      }
    }

    # 4d. inspection-report.json (Negative test #4 Unknown bundled dependency & #6 Source-to-binary mismatch)
    if (-not (Test-Path $inspPath)) {
      Fail "Missing actual binary inspection report: inspection-report.json not found in $MetadataDir"
    } else {
      $insp = Get-Content $inspPath -Raw -Encoding UTF8 | ConvertFrom-Json
      if (-not $insp.allPassed -or -not $insp.forbiddenChecks.passed -or -not $insp.requiredChecks.passed) {
        Fail "Binary inspection-report.json did not pass forbidden/required checks"
      } elseif ($insp.buildA.sha256.ToLowerInvariant() -ne $pinnedExeShaLower) {
        Fail "Source-to-binary mismatch: inspection-report.json buildA.sha256 ($($insp.buildA.sha256)) != pinned yt-dlp.exe ($pinnedExeShaLower)"
      } else {
        # Check distInfos against allowed package names
        $allowedDistPrefixes = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
        [void]$allowedDistPrefixes.Add('yt_dlp')
        [void]$allowedDistPrefixes.Add('yt-dlp')
        foreach ($p in @($buildSpec.runtimePackages)) {
          [void]$allowedDistPrefixes.Add(($p.name -replace '-', '_'))
          [void]$allowedDistPrefixes.Add($p.name)
        }
        $unknownDists = @()
        foreach ($di in @($insp.buildA.distInfos)) {
          $leaf = ($di -replace '^.*/', '')
          $pkgPrefix = ($leaf -split '-\d')[0]
          if (-not $allowedDistPrefixes.Contains($pkgPrefix)) {
            $unknownDists += $di
          }
        }
        if ($unknownDists.Count -gt 0) {
          Fail "Unknown bundled dependency detected in inspection-report.json distInfos: $($unknownDists -join ', ')"
        } else {
          Pass "inspection-report.json verified (allPassed=true, 0 forbidden components, 0 unknown dist-infos)"
        }
      }
    }

    # 4e. sbom.cdx.json (Negative test #3, #5, #6)
    if (-not (Test-Path $sbomPath)) {
      Fail "Missing CycloneDX SBOM: sbom.cdx.json not found in $MetadataDir"
    } else {
      $sbom = Get-Content $sbomPath -Raw -Encoding UTF8 | ConvertFrom-Json
      if ($sbom.bomFormat -ne 'CycloneDX') {
        Fail "Invalid SBOM format in sbom.cdx.json (expected CycloneDX, got '$($sbom.bomFormat)')"
      } elseif ($sbom.metadata.component.version -ne $ytProfile.version) {
        Fail "Incorrect binary version in sbom.cdx.json: '$($sbom.metadata.component.version)' != '$($ytProfile.version)'"
      } elseif (-not $sbom.metadata.component.hashes -or $sbom.metadata.component.hashes[0].content.ToLowerInvariant() -ne $pinnedExeShaLower) {
        Fail "Source-to-binary mismatch: sbom.cdx.json component hash does not match pinned yt-dlp.exe ($pinnedExeShaLower)"
      } else {
        $sbomMissingLic = @()
        foreach ($sc in @($sbom.components)) {
          if (-not $sc.licenses -or @($sc.licenses).Count -eq 0) {
            $sbomMissingLic += [string]$sc.name
          }
        }
        if ($sbomMissingLic.Count -gt 0) {
          Fail "Missing dependency license in sbom.cdx.json for: $($sbomMissingLic -join ', ')"
        } else {
          Pass "sbom.cdx.json verified (CycloneDX $($sbom.specVersion), $(@($sbom.components).Count) components with licenses & hashes)"
        }
      }
    }
  }

  Write-Host "`n=================================================================="
  Write-Host "  yt-dlp Compliance Verification Failures ($Profile): $failures"
  Write-Host "=================================================================="
  if ($failures -gt 0) { exit 1 }
  exit 0
}

# ==================================================================
# MODE B: UPSTREAM LEGACY ROLLBACK PROFILE (EXISTING RULES PRESERVED)
# ==================================================================
if (-not (Test-Path $upstreamSpecPath)) { Fail "Missing scripts/ytdlp-compliance-sources.json"; exit 1 }
$spec = Get-Content $upstreamSpecPath -Raw -Encoding UTF8 | ConvertFrom-Json

$ytdlpUpstream = $null
if ($sidecarManifest.ytDlpProfiles -and $sidecarManifest.ytDlpProfiles.PSObject.Properties['upstream']) {
  $ytdlpUpstream = $sidecarManifest.ytDlpProfiles.upstream
} else {
  $ytdlpUpstream = $sidecarManifest.components | Where-Object { $_.id -eq 'yt-dlp' } | Select-Object -First 1
}

if (-not $ytdlpUpstream) {
  Fail "Missing yt-dlp upstream profile in scripts/sidecar-manifest.json"
} else {
  $sidecarSha = $ytdlpUpstream.files[0].sha256.ToLowerInvariant()
  if ($sidecarSha -ne $spec.ytdlpBinarySha256.ToLowerInvariant()) {
    Fail "yt-dlp.exe SHA-256 mismatch between ytdlp-compliance-sources.json and sidecar-manifest.json (upstream profile)"
  } else {
    Pass "Pinned upstream yt-dlp.exe SHA-256 matches sidecar-manifest.json ($sidecarSha)"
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
Write-Host "  yt-dlp Compliance Verification Failures ($Profile): $failures"
Write-Host "=================================================================="
if ($failures -gt 0) { exit 1 }
exit 0
