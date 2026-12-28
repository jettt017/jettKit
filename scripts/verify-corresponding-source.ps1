<#
.SYNOPSIS
  Fail-closed GPLv3 Corresponding Source Release Gate for JettKit.
  Verifies archive SHA-256, .sha256 sidecar, source-manifest.json, tarball contents,
  exact build scripts, licenses, non-free prohibition, and cross-checks EVERY external
  library enabled in ffmpeg -buildconf against the archived source tarballs & licenses.

.PARAMETER Mode
  'legacy-btbn' (default, RC.2 compatibility) or 'minimal' (Custom Minimal FFmpeg release gate).

.PARAMETER OutputDir
  Directory containing the Corresponding Source .tar.gz, .sha256, and source-manifest.json.

.PARAMETER SidecarDir
  Optional directory containing live ffmpeg.exe to cross-check live -buildconf against the archive.

.PARAMETER ValidateOnly
  Validates repository metadata and, if present in OutputDir, verifies the generated archive.

.PARAMETER RequireArchive
  Fails if the archive, .sha256, or source-manifest.json is missing.

.PARAMETER FailOnBlockedCompliance
  Fail-closed release gate: fails if complianceStatus is not COMPLIANT_COMPLETE.
#>

param(
  [ValidateSet('legacy-btbn', 'minimal')]
  [string]$Mode = 'legacy-btbn',
  [string]$OutputDir = (Join-Path $PSScriptRoot '..\dist-compliance'),
  [string]$SidecarDir = '',
  [switch]$ValidateOnly,
  [switch]$RequireArchive,
  [switch]$FailOnBlockedCompliance
)

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$versionPath = Join-Path $root 'version.json'
$sidecarManifestPath = Join-Path $PSScriptRoot 'sidecar-manifest.json'
$minimalSourcesPath = Join-Path $PSScriptRoot 'ffmpeg-build-sources.json'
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

function Get-ExternalLibraryFlagsFromBuildconf([string]$buildconfText) {
  # Known external-library / external-SDK configure flags in FFmpeg
  $knownNonLibExternalFlags = @(
    '--enable-zlib', '--enable-bzlib', '--enable-lzma', '--enable-iconv',
    '--enable-ffnvcodec', '--enable-amf', '--enable-cuda', '--enable-cuda-nvcc',
    '--enable-cuda-llvm', '--enable-cuvid', '--enable-nvenc', '--enable-nvdec',
    '--enable-openssl', '--enable-gnutls', '--enable-mbedtls', '--enable-sdl2',
    '--enable-gmp', '--enable-frei0r', '--enable-ladspa', '--enable-chromaprint',
    '--enable-avisynth', '--enable-vapoursynth', '--enable-openal',
    '--enable-opencl', '--enable-opengl', '--enable-vulkan', '--enable-vaapi',
    '--enable-vdpau', '--enable-decklink', '--enable-gcrypt'
  )

  $found = New-Object System.Collections.Generic.List[string]
  $tokens = [regex]::Matches($buildconfText, '--enable-[a-zA-Z0-9_-]+') | ForEach-Object { $_.Value } | Select-Object -Unique
  foreach ($tok in $tokens) {
    if ($tok -match '^--enable-lib' -or ($knownNonLibExternalFlags -contains $tok)) {
      $found.Add($tok)
    }
  }
  return $found.ToArray()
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
Write-Host "  JettKit GPLv3 Corresponding Source Gate (Mode: $Mode)"
Write-Host "=================================================================="

if (-not (Test-Path $versionPath)) { Fail "Missing version.json"; exit 1 }
if (-not (Test-Path $gplLicensePath)) { Fail "Missing licenses/LICENSE.GPLv3"; exit 1 }

$versionJson = Get-Content $versionPath -Raw -Encoding UTF8 | ConvertFrom-Json
$releaseVersion = $versionJson.semver

$gplSize = (Get-Item $gplLicensePath).Length
if ($gplSize -lt 30000) {
  Fail "licenses/LICENSE.GPLv3 appears truncated ($gplSize bytes)"
} else {
  Pass "Full GPLv3 license text present ($gplSize bytes)"
}

if ($Mode -eq 'minimal') {
  if (-not (Test-Path $minimalSourcesPath)) { Fail "Missing scripts/ffmpeg-build-sources.json"; exit 1 }
  $minimalSourcesSpec = Get-Content $minimalSourcesPath -Raw -Encoding UTF8 | ConvertFrom-Json
  Pass "Pinned minimal sources spec loaded ($($minimalSourcesSpec.sources.Count) entries, FFmpeg $($minimalSourcesSpec.ffmpegVersion))"
  $bundleRootName = 'JettKit-FFmpeg-Corresponding-Source-minimal'
} else {
  if (-not (Test-Path $sidecarManifestPath)) { Fail "Missing scripts/sidecar-manifest.json"; exit 1 }
  $sidecarManifest = Get-Content $sidecarManifestPath -Raw -Encoding UTF8 | ConvertFrom-Json
  $ffmpegComponent = $sidecarManifest.components | Where-Object { $_.id -eq 'ffmpeg-btbn-gpl-shared' } | Select-Object -First 1
  if (-not $ffmpegComponent) {
    Fail "Missing ffmpeg-btbn-gpl-shared entry in scripts/sidecar-manifest.json"
  } else {
    Pass "Pinned legacy FFmpeg component found: $($ffmpegComponent.version)"
  }
  $bundleRootName = "JettKit-FFmpeg-Corresponding-Source-$releaseVersion"
}

$archiveName = "$bundleRootName.tar.gz"
$archivePath = Join-Path $OutputDir $archiveName
$shaFilePath = "$archivePath.sha256"
$manifestPath = Join-Path $OutputDir 'source-manifest.json'

$hasArchive = (Test-Path $archivePath) -and (Test-Path $shaFilePath) -and (Test-Path $manifestPath)

if (-not $hasArchive) {
  if ($RequireArchive -or (-not $ValidateOnly)) {
    Fail "Corresponding Source artifacts not found in $OutputDir ($archiveName, .sha256, source-manifest.json)."
  } else {
    Write-Host "  [INFO] No generated archive in $OutputDir (-ValidateOnly mode; repo metadata checks passed)."
  }
} else {
  Write-Host "`nVerifying Corresponding Source artifacts in $OutputDir..."

  # 1. Verify archive SHA-256 against .sha256 sidecar and manifest
  $actualSha = Get-Sha256Hex $archivePath
  $shaLine = (Get-Content $shaFilePath -Raw -Encoding UTF8).Trim()
  $expectedShaFromFile = ($shaLine -split '\s+')[0].ToLowerInvariant()
  if ($actualSha -ne $expectedShaFromFile) {
    Fail "SHA-256 mismatch between $archiveName ($actualSha) and .sha256 sidecar ($expectedShaFromFile)"
  } else {
    Pass "Archive SHA-256 matches $archiveName.sha256 ($actualSha)"
  }

  $manifest = Get-Content $manifestPath -Raw -Encoding UTF8 | ConvertFrom-Json
  if (-not $manifest.outputArchive -or $manifest.outputArchive.sha256.ToLowerInvariant() -ne $actualSha) {
    Fail "Manifest outputArchive.sha256 mismatch against actual archive ($actualSha)"
  } else {
    Pass "Manifest outputArchive.sha256 matches actual archive"
  }

  # 2. List tarball entries
  $tarEntries = @(& tar.exe -tzf $archivePath)
  if ($LASTEXITCODE -ne 0) {
    Fail "tar.exe -tzf failed on $archivePath (exit=$LASTEXITCODE)"
  } else {
    $tarSet = New-Object 'System.Collections.Generic.HashSet[string]'
    foreach ($e in $tarEntries) { [void]$tarSet.Add(($e -replace '^\./', '')) }

    if ($Mode -eq 'minimal') {
      # 3. Fail-closed checks for minimal mode
      $requiredStatic = @(
        "$bundleRootName/LICENSE.GPLv3",
        "$bundleRootName/licenses/LICENSE.GPLv3",
        "$bundleRootName/source-manifest.json",
        "$bundleRootName/CORRESPONDING_SOURCE_STATUS.md",
        "$bundleRootName/metadata/ffmpeg-version.txt",
        "$bundleRootName/metadata/ffmpeg-buildconf.txt",
        "$bundleRootName/metadata/ffmpeg-configure-flags.txt",
        "$bundleRootName/metadata/ffprobe-version.txt",
        "$bundleRootName/build-scripts/build-minimal-ffmpeg.sh",
        "$bundleRootName/build-scripts/ffmpeg-build-sources.json",
        "$bundleRootName/build-scripts/build-ffmpeg-windows.yml"
      )
      foreach ($req in $requiredStatic) {
        if ($tarSet.Contains($req)) {
          Pass "Archive contains $req"
        } else {
          Fail "Archive missing required file: $req"
        }
      }

      # Ensure patches directory has at least one file (either patches or patches/README.txt)
      $hasPatchEntry = ($tarEntries | Where-Object { $_ -like "$bundleRootName/patches/*" -and $_ -notlike "*/" }).Count -gt 0
      if ($hasPatchEntry) {
        Pass "Archive contains patches/ documentation or patch files"
      } else {
        Fail "Archive missing patches/ content"
      }

      # Extract metadata/ffmpeg-buildconf.txt from the tarball to inspect actual buildconf
      $tempBase = if ($env:TEMP -and (Test-Path $env:TEMP)) { $env:TEMP } else { [System.IO.Path]::GetTempPath() }
      $inspectTmp = Join-Path $tempBase ("jettkit-cs-verify-" + [Guid]::NewGuid().ToString('N'))
      New-Item -ItemType Directory -Path $inspectTmp -Force | Out-Null
      try {
        $buildconfRel = "$bundleRootName/metadata/ffmpeg-buildconf.txt"
        $archivedBuildconf = ''
        if ($tarSet.Contains($buildconfRel)) {
          & tar.exe -xf $archivePath -C $inspectTmp $buildconfRel
          $extractedBc = Join-Path $inspectTmp ($buildconfRel -replace '/', '\')
          if (Test-Path $extractedBc) {
            $archivedBuildconf = Get-Content $extractedBc -Raw -Encoding UTF8
          }
        }

        if ([string]::IsNullOrWhiteSpace($archivedBuildconf)) {
          Fail "Archived metadata/ffmpeg-buildconf.txt is missing or empty"
        } else {
          # License & nonfree guard
          if ($archivedBuildconf -match '--enable-nonfree') {
            Fail "FAIL-CLOSED: --enable-nonfree detected in archived ffmpeg-buildconf.txt!"
          } else {
            Pass "Archived buildconf does NOT contain --enable-nonfree"
          }
          if (($archivedBuildconf -match '--enable-gpl') -and ($archivedBuildconf -match '--enable-version3')) {
            Pass "Archived buildconf contains --enable-gpl and --enable-version3"
          } else {
            Fail "Archived buildconf missing --enable-gpl or --enable-version3"
          }

          # Cross-check live ffmpeg.exe -buildconf if SidecarDir provided
          if ($SidecarDir -and (Test-Path (Join-Path $SidecarDir 'ffmpeg.exe'))) {
            $psi = New-Object System.Diagnostics.ProcessStartInfo
            $psi.FileName = (Join-Path $SidecarDir 'ffmpeg.exe')
            $psi.Arguments = '-buildconf'
            $psi.WorkingDirectory = $SidecarDir
            $psi.UseShellExecute = $false
            $psi.RedirectStandardOutput = $true
            $psi.RedirectStandardError = $true
            $psi.CreateNoWindow = $true
            $proc = [System.Diagnostics.Process]::Start($psi)
            $outT = $proc.StandardOutput.ReadToEndAsync()
            $errT = $proc.StandardError.ReadToEndAsync()
            $proc.WaitForExit(15000) | Out-Null
            if (-not $proc.HasExited -or $proc.ExitCode -ne 0) {
              Fail "Live ffmpeg.exe -buildconf failed (exit=$($proc.ExitCode))"
            } else {
              $liveBc = $outT.GetAwaiter().GetResult() + "`n" + $errT.GetAwaiter().GetResult()
              $liveExt = Get-ExternalLibraryFlagsFromBuildconf $liveBc
              $archExt = Get-ExternalLibraryFlagsFromBuildconf $archivedBuildconf
              $missingInArch = $liveExt | Where-Object { $archExt -notcontains $_ }
              if ($missingInArch.Count -gt 0) {
                Fail "Live ffmpeg.exe has external flags missing from archived buildconf: $($missingInArch -join ', ')"
              } else {
                Pass "Live ffmpeg.exe -buildconf external flags match archived buildconf ($($liveExt.Count) flags)"
              }
            }
          }

          # Core FFmpeg source check
          $coreSrc = $manifest.includedSources | Where-Object { $_.id -eq 'ffmpeg' } | Select-Object -First 1
          if (-not $coreSrc) {
            Fail "Core 'ffmpeg' source entry missing from source-manifest.json"
          } else {
            if ($coreSrc.sha256 -notmatch '^[0-9a-fA-F]{64}$') { Fail "Invalid SHA-256 for core ffmpeg source" }
            if (-not $tarSet.Contains("$bundleRootName/$($coreSrc.archivePath)")) {
              Fail "Core ffmpeg tarball missing from archive: $($coreSrc.archivePath)"
            } else {
              Pass "Core ffmpeg source tarball present & checksummed"
            }
          }

          # FAIL-CLOSED: Every external library enabled in -buildconf MUST have source tarball + checksum + license
          $enabledExternalFlags = Get-ExternalLibraryFlagsFromBuildconf $archivedBuildconf
          if ($enabledExternalFlags.Count -eq 0) {
            Fail "No external library flags detected in archived buildconf (unexpected for minimal build)"
          } else {
            Write-Host "`nCross-checking $($enabledExternalFlags.Count) external library flags from -buildconf..."
          }

          foreach ($flag in $enabledExternalFlags) {
            $srcEntry = $manifest.includedSources | Where-Object {
              $_.ffmpegEnableFlag -eq $flag -or
              ($_.PSObject.Properties['additionalEnableFlags'] -and ($_.additionalEnableFlags -contains $flag))
            } | Select-Object -First 1
            if (-not $srcEntry) {
              Fail "FAIL-CLOSED: External library flag '$flag' is enabled in -buildconf, but NO matching source entry exists in source-manifest.json!"
              continue
            }
            if ([string]::IsNullOrWhiteSpace($srcEntry.sha256) -or ($srcEntry.sha256 -notmatch '^[0-9a-fA-F]{64}$')) {
              Fail "FAIL-CLOSED: Missing/invalid SHA-256 checksum for '$($srcEntry.id)' ($flag)"
            }
            if ([string]::IsNullOrWhiteSpace($srcEntry.archivePath) -or (-not $tarSet.Contains("$bundleRootName/$($srcEntry.archivePath)"))) {
              Fail "FAIL-CLOSED: Source tarball missing in archive for '$($srcEntry.id)' ($flag): $($srcEntry.archivePath)"
            }
            if ([string]::IsNullOrWhiteSpace($srcEntry.licenseArchivePath) -or (-not $tarSet.Contains("$bundleRootName/$($srcEntry.licenseArchivePath)"))) {
              Fail "FAIL-CLOSED: License file missing in archive for '$($srcEntry.id)' ($flag): $($srcEntry.licenseArchivePath)"
            }
            if ($tarSet.Contains("$bundleRootName/$($srcEntry.archivePath)") -and $tarSet.Contains("$bundleRootName/$($srcEntry.licenseArchivePath)") -and ($srcEntry.sha256 -match '^[0-9a-fA-F]{64}$')) {
              Pass "Verified $flag -> $($srcEntry.id) ($($srcEntry.version)) [tarball + SHA-256 + license]"
            }

            # Check transitive dependencies declared in ffmpeg-build-sources.json (e.g. libogg for libvorbis)
            $transitiveSpecs = $minimalSourcesSpec.sources | Where-Object { $_.PSObject.Properties['transitiveOf'] -and $_.transitiveOf -eq $srcEntry.id }
            foreach ($ts in $transitiveSpecs) {
              $tEntry = $manifest.includedSources | Where-Object { $_.id -eq $ts.id } | Select-Object -First 1
              if (-not $tEntry) {
                Fail "FAIL-CLOSED: Transitive dependency '$($ts.id)' (required by '$($srcEntry.id)') missing from source-manifest.json!"
              } elseif (-not $tarSet.Contains("$bundleRootName/$($tEntry.archivePath)") -or -not $tarSet.Contains("$bundleRootName/$($tEntry.licenseArchivePath)") -or ($tEntry.sha256 -notmatch '^[0-9a-fA-F]{64}$')) {
                Fail "FAIL-CLOSED: Transitive dependency '$($ts.id)' missing tarball/checksum/license in archive!"
              } else {
                Pass "Verified transitive dep $($tEntry.id) ($($tEntry.version)) for $($srcEntry.id) [tarball + SHA-256 + license]"
              }
            }
          }
        }
      } finally {
        if (Test-Path $inspectTmp) { Remove-Item -Path $inspectTmp -Recurse -Force -ErrorAction SilentlyContinue }
      }

      if ($manifest.complianceStatus -ne 'COMPLIANT_COMPLETE') {
        Fail "Manifest complianceStatus must be COMPLIANT_COMPLETE in minimal mode (got: $($manifest.complianceStatus))"
      } else {
        Pass "Compliance Status: COMPLIANT_COMPLETE"
      }
    } else {
      # Legacy BtbN checks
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
        if ($tarSet.Contains($req)) { Pass "Archive contains $req" }
        else { Fail "Archive missing required entry: $req" }
      }
      Write-Host "`nCompliance Status : $($manifest.complianceStatus)"
      if ($manifest.complianceStatus -notin @('COMPLETE', 'COMPLIANT_COMPLETE')) {
        Write-Warning "BLOCKED FOR PUBLIC GPLv3 RELEASE: $($manifest.blockedGap.reason)"
        if ($FailOnBlockedCompliance) {
          Fail "-FailOnBlockedCompliance is set and complianceStatus is $($manifest.complianceStatus)"
        }
      }
    }
  }
}

Write-Host "`n=================================================================="
Write-Host "  Verification Failures: $failures"
Write-Host "=================================================================="

if ($failures -gt 0) { exit 1 }
exit 0
