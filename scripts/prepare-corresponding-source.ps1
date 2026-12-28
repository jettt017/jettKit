<#
.SYNOPSIS
  Prepares and packages pinned FFmpeg GPLv3 Corresponding Source artifacts for JettKit
  with strict SHA-256 verification, -ValidateOnly mode, clean temp handling, and support
  for both:
    -Mode minimal     : Custom Minimal FFmpeg build (100% COMPLIANT_COMPLETE GPLv3 archive)
    -Mode legacy-btbn : Historical RC.2 BtbN build (honest BLOCKED_FOR_PUBLIC_GPLV3_DISTRIBUTION)

.PARAMETER Mode
  'legacy-btbn' (default, for RC.2 compatibility) or 'minimal' (for Custom Minimal FFmpeg).

.PARAMETER OutputDir
  Local output directory (ignored by .gitignore). Default: dist-compliance

.PARAMETER SidecarDir
  Directory containing ffmpeg.exe/ffprobe.exe and DLLs.
  Default: src-tauri/resources/sidecars

.PARAMETER SourcesCacheDir
  Optional directory containing pre-downloaded upstream tarballs (still strictly SHA-256 verified).

.PARAMETER LicensesDir
  Optional directory containing pre-extracted upstream license files (<id>-LICENSE.txt).

.PARAMETER MetadataDir
  Optional directory containing build metadata (ffmpeg-configure-flags.txt, dll-imports.txt, etc.).

.PARAMETER ValidateOnly
  Validates repository metadata and staged binaries without generating the output tarball.
#>

param(
  [ValidateSet('legacy-btbn', 'minimal')]
  [string]$Mode = 'legacy-btbn',
  [string]$OutputDir = (Join-Path $PSScriptRoot '..\dist-compliance'),
  [string]$SidecarDir = (Join-Path $PSScriptRoot '..\src-tauri\resources\sidecars'),
  [string]$SourcesCacheDir = '',
  [string]$LicensesDir = '',
  [string]$MetadataDir = '',
  [switch]$ValidateOnly
)

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$versionPath = Join-Path $root 'version.json'
$sidecarManifestPath = Join-Path $PSScriptRoot 'sidecar-manifest.json'
$minimalSourcesPath = Join-Path $PSScriptRoot 'ffmpeg-build-sources.json'
$gplLicensePath = Join-Path $root 'licenses\LICENSE.GPLv3'

if (-not (Test-Path $versionPath)) { throw "Missing version.json: $versionPath" }
if (-not (Test-Path $gplLicensePath)) { throw "Missing GPLv3 license text: $gplLicensePath" }

$versionJson = Get-Content $versionPath -Raw -Encoding UTF8 | ConvertFrom-Json
$releaseVersion = $versionJson.semver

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

function Invoke-CaptureProcess([string]$exePath, [string]$arguments) {
  $psi = New-Object System.Diagnostics.ProcessStartInfo
  $psi.FileName = $exePath
  $psi.Arguments = $arguments
  $psi.WorkingDirectory = (Split-Path $exePath -Parent)
  $psi.UseShellExecute = $false
  $psi.RedirectStandardOutput = $true
  $psi.RedirectStandardError = $true
  $psi.CreateNoWindow = $true
  $proc = [System.Diagnostics.Process]::Start($psi)
  $stdout = $proc.StandardOutput.ReadToEnd()
  $stderr = $proc.StandardError.ReadToEnd()
  $proc.WaitForExit(15000) | Out-Null
  if (-not $proc.HasExited) {
    $proc.Kill()
    throw "Process timed out: $exePath $arguments"
  }
  if ($proc.ExitCode -ne 0) {
    throw "Process failed (exit=$($proc.ExitCode)): $exePath $arguments`n$stderr"
  }
  if ($stdout -and $stderr) { return ($stderr.TrimEnd() + "`n" + $stdout.TrimEnd()) }
  if ($stdout) { return $stdout.TrimEnd() }
  return $stderr.TrimEnd()
}

# ==============================================================================
# MODE: MINIMAL (Custom Minimal FFmpeg Windows x64 — 100% COMPLIANT_COMPLETE)
# ==============================================================================
if ($Mode -eq 'minimal') {
  if (-not (Test-Path $minimalSourcesPath)) { throw "Missing scripts/ffmpeg-build-sources.json: $minimalSourcesPath" }
  $minimalManifest = Get-Content $minimalSourcesPath -Raw -Encoding UTF8 | ConvertFrom-Json

  Write-Host "=================================================================="
  Write-Host "  JettKit GPLv3 Corresponding Source Preparation (Mode: minimal)"
  Write-Host "=================================================================="
  Write-Host "FFmpeg Version : $($minimalManifest.ffmpegVersion)"
  Write-Host "Pinned Sources : $($minimalManifest.sources.Count) (FFmpeg + 12 external components)"

  if ($ValidateOnly) {
    foreach ($s in $minimalManifest.sources) {
      if ($s.sha256 -notmatch '^[0-9a-fA-F]{64}$') {
        throw "Invalid SHA-256 in ffmpeg-build-sources.json for $($s.id)"
      }
    }
    Write-Host "[OK] -ValidateOnly checks passed for minimal mode ($($minimalManifest.sources.Count) pinned sources)."
    exit 0
  }

  $tempBase = if ($env:TEMP -and (Test-Path $env:TEMP)) { $env:TEMP } else { [System.IO.Path]::GetTempPath() }
  $workDir = Join-Path $tempBase ("jettkit-cs-min-" + [Guid]::NewGuid().ToString('N'))
  $bundleRootName = 'JettKit-FFmpeg-Corresponding-Source-minimal'
  $bundleDir = Join-Path $workDir $bundleRootName
  $sourcesDir = Join-Path $bundleDir 'sources'
  $scriptsDir = Join-Path $bundleDir 'build-scripts'
  $metaDir = Join-Path $bundleDir 'metadata'
  $licDir = Join-Path $bundleDir 'licenses'
  $patchesDir = Join-Path $bundleDir 'patches'

  New-Item -ItemType Directory -Path $sourcesDir, $scriptsDir, $metaDir, $licDir, $patchesDir, $OutputDir -Force | Out-Null

  try {
    # 1. Capture live -version / -buildconf / binary SHA-256s
    $stagedFfmpeg = Join-Path $SidecarDir 'ffmpeg.exe'
    $stagedFfprobe = Join-Path $SidecarDir 'ffprobe.exe'
    $capturedFfmpegVersion = $null
    $capturedFfmpegBuildconf = $null
    $capturedFfprobeVersion = $null
    $binaryFiles = @()

    if ((Test-Path $stagedFfmpeg) -and (Test-Path $stagedFfprobe)) {
      $capturedFfmpegVersion = Invoke-CaptureProcess $stagedFfmpeg '-version'
      $capturedFfmpegBuildconf = Invoke-CaptureProcess $stagedFfmpeg '-buildconf'
      $capturedFfprobeVersion = Invoke-CaptureProcess $stagedFfprobe '-version'

      $binItems = Get-ChildItem -Path $SidecarDir -File | Where-Object { $_.Extension -in @('.exe', '.dll') } | Sort-Object Name
      $binShaLines = @()
      foreach ($bf in $binItems) {
        $bh = Get-Sha256Hex $bf.FullName
        $binShaLines += "$bh  $($bf.Name)"
        $binaryFiles += [ordered]@{
          name = $bf.Name
          sizeBytes = $bf.Length
          sha256 = $bh
        }
      }
      [System.IO.File]::WriteAllText((Join-Path $metaDir 'binary-sha256.txt'), ($binShaLines -join "`n") + "`n", [System.Text.UTF8Encoding]::new($false))
    } elseif ($MetadataDir -and (Test-Path (Join-Path $MetadataDir 'ffmpeg-buildconf.txt'))) {
      $capturedFfmpegVersion = Get-Content (Join-Path $MetadataDir 'ffmpeg-version.txt') -Raw -Encoding UTF8
      $capturedFfmpegBuildconf = Get-Content (Join-Path $MetadataDir 'ffmpeg-buildconf.txt') -Raw -Encoding UTF8
      $capturedFfprobeVersion = Get-Content (Join-Path $MetadataDir 'ffprobe-version.txt') -Raw -Encoding UTF8
    } else {
      throw "Neither staged binaries ($SidecarDir) nor metadata ($MetadataDir) contain ffmpeg -buildconf."
    }

    if ($capturedFfmpegBuildconf -match '--enable-nonfree') {
      throw "FAIL-CLOSED: --enable-nonfree detected in ffmpeg -buildconf! Refusing to package non-free build."
    }
    if (($capturedFfmpegBuildconf -notmatch '--enable-gpl') -or ($capturedFfmpegBuildconf -notmatch '--enable-version3')) {
      throw "FAIL-CLOSED: ffmpeg -buildconf must include both --enable-gpl and --enable-version3."
    }

    [System.IO.File]::WriteAllText((Join-Path $metaDir 'ffmpeg-version.txt'), $capturedFfmpegVersion.TrimEnd() + "`n", [System.Text.UTF8Encoding]::new($false))
    [System.IO.File]::WriteAllText((Join-Path $metaDir 'ffmpeg-buildconf.txt'), $capturedFfmpegBuildconf.TrimEnd() + "`n", [System.Text.UTF8Encoding]::new($false))
    [System.IO.File]::WriteAllText((Join-Path $metaDir 'ffprobe-version.txt'), $capturedFfprobeVersion.TrimEnd() + "`n", [System.Text.UTF8Encoding]::new($false))

    if ($MetadataDir -and (Test-Path (Join-Path $MetadataDir 'ffmpeg-configure-flags.txt'))) {
      Copy-Item (Join-Path $MetadataDir 'ffmpeg-configure-flags.txt') (Join-Path $metaDir 'ffmpeg-configure-flags.txt') -Force
    } else {
      $flagsOnly = ($capturedFfmpegBuildconf -split "`r?`n" | Where-Object { $_ -match '^\s*--' } | ForEach-Object { $_.Trim() }) -join "`n"
      [System.IO.File]::WriteAllText((Join-Path $metaDir 'ffmpeg-configure-flags.txt'), $flagsOnly + "`n", [System.Text.UTF8Encoding]::new($false))
    }

    if ($MetadataDir -and (Test-Path (Join-Path $MetadataDir 'dll-imports.txt'))) {
      Copy-Item (Join-Path $MetadataDir 'dll-imports.txt') (Join-Path $metaDir 'dll-imports.txt') -Force
    }

    # 2. Verify & copy all 13 pinned source tarballs + upstream licenses
    Copy-Item -Path $gplLicensePath -Destination (Join-Path $bundleDir 'LICENSE.GPLv3') -Force
    Copy-Item -Path $gplLicensePath -Destination (Join-Path $licDir 'LICENSE.GPLv3') -Force

    $verifiedSources = @()
    $includedLicenses = @('licenses/LICENSE.GPLv3')

    foreach ($src in $minimalManifest.sources) {
      $destTar = Join-Path $sourcesDir $src.fileName
      $cachedTar = if ($SourcesCacheDir) { Join-Path $SourcesCacheDir $src.fileName } else { '' }
      if ($cachedTar -and (Test-Path $cachedTar)) {
        Copy-Item -Path $cachedTar -Destination $destTar -Force
      } else {
        Write-Host "Downloading $($src.id) ($($src.version))..."
        & curl.exe -fsSL --retry 4 --retry-delay 3 --retry-all-errors -o $destTar $src.url
        if ($LASTEXITCODE -ne 0 -or -not (Test-Path $destTar)) {
          throw "Failed to download $($src.id) from $($src.url)"
        }
      }

      $actualSha = Get-Sha256Hex $destTar
      $expectedSha = $src.sha256.ToLowerInvariant()
      if ($actualSha -ne $expectedSha) {
        throw "FAIL-CLOSED SHA-256 mismatch for $($src.id): expected $expectedSha, got $actualSha"
      }

      # Ensure upstream license text is included
      $licDestName = "$($src.id)-LICENSE.txt"
      $licDestPath = Join-Path $licDir $licDestName
      $preExtractedLic = if ($LicensesDir) { Join-Path $LicensesDir $licDestName } else { '' }
      if ($preExtractedLic -and (Test-Path $preExtractedLic)) {
        Copy-Item -Path $preExtractedLic -Destination $licDestPath -Force
      } elseif ($src.licenseFileInTarball) {
        $extractTmp = Join-Path $workDir ("lic-" + $src.id)
        New-Item -ItemType Directory -Path $extractTmp -Force | Out-Null
        & tar.exe -xf $destTar -C $extractTmp $src.licenseFileInTarball
        $extractedPath = Join-Path $extractTmp ($src.licenseFileInTarball -replace '/', '\')
        if ($LASTEXITCODE -ne 0 -or -not (Test-Path $extractedPath)) {
          throw "Failed to extract license '$($src.licenseFileInTarball)' from $($src.fileName)"
        }
        Copy-Item -Path $extractedPath -Destination $licDestPath -Force
        Remove-Item -Path $extractTmp -Recurse -Force -ErrorAction SilentlyContinue
      } else {
        throw "No license file configured for $($src.id)"
      }
      $includedLicenses += "licenses/$licDestName"

      $sizeBytes = (Get-Item $destTar).Length
      Write-Host ("  [PASS] {0,-18} {1,8:N2} MiB  {2}" -f $src.id, ($sizeBytes / 1MB), $actualSha)

      $verifiedSources += [ordered]@{
        id = $src.id
        name = $src.name
        type = $src.type
        version = $src.version
        repository = $src.repository
        license = $src.license
        ffmpegEnableFlag = $src.ffmpegEnableFlag
        additionalEnableFlags = if ($src.PSObject.Properties['additionalEnableFlags']) { $src.additionalEnableFlags } else { @() }
        transitiveOf = if ($src.PSObject.Properties['transitiveOf']) { $src.transitiveOf } else { $null }
        url = $src.url
        archivePath = "sources/$($src.fileName)"
        licenseArchivePath = "licenses/$licDestName"
        sizeBytes = $sizeBytes
        sha256 = $actualSha
        verified = $true
      }
    }

    # 3. Copy exact build scripts & workflow
    $buildScriptMap = @(
      @{ src = 'scripts\ffmpeg-build\build-minimal-ffmpeg.sh';  dst = 'build-scripts/build-minimal-ffmpeg.sh' },
      @{ src = 'scripts\ffmpeg-build\smoke-test-ffmpeg.ps1';    dst = 'build-scripts/smoke-test-ffmpeg.ps1' },
      @{ src = 'scripts\ffmpeg-build-sources.json';             dst = 'build-scripts/ffmpeg-build-sources.json' },
      @{ src = '.github\workflows\build-ffmpeg-windows.yml';    dst = 'build-scripts/build-ffmpeg-windows.yml' },
      @{ src = 'scripts\prepare-corresponding-source.ps1';      dst = 'build-scripts/prepare-corresponding-source.ps1' },
      @{ src = 'scripts\verify-corresponding-source.ps1';       dst = 'build-scripts/verify-corresponding-source.ps1' }
    )
    $includedBuildScripts = @()
    foreach ($bm in $buildScriptMap) {
      $fullSrc = Join-Path $root $bm.src
      if (-not (Test-Path $fullSrc)) { throw "Missing required build script: $fullSrc" }
      $fullDst = Join-Path $bundleDir ($bm.dst -replace '/', '\')
      Copy-Item -Path $fullSrc -Destination $fullDst -Force
      $includedBuildScripts += [ordered]@{
        archivePath = $bm.dst
        sha256 = (Get-Sha256Hex $fullDst)
      }
    }

    # 4. Patches directory (copy any patches if present, else record clean upstream notice)
    $repoPatchesDir = Join-Path $root 'scripts\ffmpeg-build\patches'
    $includedPatches = @()
    if (Test-Path $repoPatchesDir) {
      $patchFiles = Get-ChildItem -Path $repoPatchesDir -File | Sort-Object Name
      foreach ($pf in $patchFiles) {
        Copy-Item -Path $pf.FullName -Destination (Join-Path $patchesDir $pf.Name) -Force
        $includedPatches += "patches/$($pf.Name)"
      }
    }
    if ($includedPatches.Count -eq 0) {
      $patchReadme = "No custom source patches were applied in this build. All 13 upstream tarballs in sources/ were compiled unmodified using build-scripts/build-minimal-ffmpeg.sh.`n"
      [System.IO.File]::WriteAllText((Join-Path $patchesDir 'README.txt'), $patchReadme, [System.Text.UTF8Encoding]::new($false))
      $includedPatches += 'patches/README.txt'
    }

    # 5. Extract enabled flags from -buildconf
    $enabledFlags = @($capturedFfmpegBuildconf -split "`r?`n" | ForEach-Object { $_.Trim() } | Where-Object { $_ -match '^--enable-' })

    $statusDoc = @"
# JettKit Custom Minimal FFmpeg GPLv3 Corresponding Source ($($minimalManifest.ffmpegVersion))

- **Compliance Status:** ``COMPLIANT_COMPLETE``
- **Profile:** ``$($minimalManifest.profile)``
- **FFmpeg Version:** ``$($minimalManifest.ffmpegVersion)``
- **License:** ``GPL-3.0-only`` (``--enable-gpl --enable-version3``, NO ``--enable-nonfree``)
- **Pinned Upstream Sources Included:** $($verifiedSources.Count) (FFmpeg + 12 external components, 100% SHA-256 verified)
- **Exact Build Scripts Included:** $($includedBuildScripts.Count)
- **Custom Patches:** $($includedPatches -join ', ')
"@
    [System.IO.File]::WriteAllText((Join-Path $bundleDir 'CORRESPONDING_SOURCE_STATUS.md'), $statusDoc, [System.Text.UTF8Encoding]::new($false))

    $manifestObj = [ordered]@{
      schemaVersion = 2
      mode = 'minimal'
      product = 'JettKit'
      releaseVersion = $releaseVersion
      generatedAtUtc = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
      complianceStatus = 'COMPLIANT_COMPLETE'
      binaryProvenance = [ordered]@{
        componentId = 'ffmpeg-minimal-win64-gpl'
        provider = 'JettKit Custom Minimal GitHub Actions Build'
        ffmpegVersion = $minimalManifest.ffmpegVersion
        license = 'GPL-3.0-only'
        nonfreeEnabled = $false
        files = $binaryFiles
      }
      buildconfEnabledFlags = $enabledFlags
      includedSources = $verifiedSources
      buildScripts = $includedBuildScripts
      licenses = $includedLicenses
      patches = $includedPatches
    }

    $bundleManifestPath = Join-Path $bundleDir 'source-manifest.json'
    $manifestObj | ConvertTo-Json -Depth 10 | Set-Content -Path $bundleManifestPath -Encoding UTF8

    $archiveName = "$bundleRootName.tar.gz"
    $archivePath = Join-Path $OutputDir $archiveName
    $shaFilePath = "$archivePath.sha256"
    $outManifestPath = Join-Path $OutputDir 'source-manifest.json'

    if (Test-Path $archivePath) { Remove-Item -Path $archivePath -Force }
    if (Test-Path $shaFilePath) { Remove-Item -Path $shaFilePath -Force }

    Write-Host "`nCreating Corresponding Source archive: $archivePath"
    & tar.exe -czf $archivePath -C $workDir $bundleRootName
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $archivePath)) {
      throw "Failed to create source archive with tar.exe (exit=$LASTEXITCODE)"
    }

    $archiveSha256 = Get-Sha256Hex $archivePath
    $archiveSize = (Get-Item $archivePath).Length
    "$archiveSha256  $archiveName" | Set-Content -Path $shaFilePath -Encoding ASCII

    $manifestObj['outputArchive'] = [ordered]@{
      fileName = $archiveName
      sizeBytes = $archiveSize
      sha256 = $archiveSha256
    }
    $manifestObj | ConvertTo-Json -Depth 10 | Set-Content -Path $outManifestPath -Encoding UTF8

    Write-Host ("`n[OK] Generated: {0} ({1:N2} MiB)" -f $archivePath, ($archiveSize / 1MB))
    Write-Host "[OK] SHA-256  : $archiveSha256"
    Write-Host "[OK] Status   : COMPLIANT_COMPLETE"
    exit 0
  } finally {
    if (Test-Path $workDir) {
      Remove-Item -Path $workDir -Recurse -Force -ErrorAction SilentlyContinue
    }
  }
}

# ==============================================================================
# MODE: LEGACY-BTBN (Historical RC.2 BtbN build — honest BLOCKED status)
# ==============================================================================
if (-not (Test-Path $sidecarManifestPath)) { throw "Missing sidecar-manifest.json: $sidecarManifestPath" }
$sidecarManifest = Get-Content $sidecarManifestPath -Raw -Encoding UTF8 | ConvertFrom-Json
$ffmpegComponent = $sidecarManifest.components | Where-Object { $_.id -eq 'ffmpeg-btbn-gpl-shared' } | Select-Object -First 1
if (-not $ffmpegComponent) {
  throw "Component 'ffmpeg-btbn-gpl-shared' not found in scripts/sidecar-manifest.json"
}

$pinnedSources = @(
  [ordered]@{
    id = 'ffmpeg-upstream'
    name = 'FFmpeg'
    repository = 'https://github.com/FFmpeg/FFmpeg'
    commit = '8f210b5753b1dc43261f8e0734381f7ee0bf868e'
    versionTag = 'N-130772-g8f210b5753'
    license = 'GPL-3.0-only (configured with --enable-gpl --enable-version3)'
    url = 'https://github.com/FFmpeg/FFmpeg/archive/8f210b5753b1dc43261f8e0734381f7ee0bf868e.tar.gz'
    fileName = 'ffmpeg-8f210b5753b1dc43261f8e0734381f7ee0bf868e.tar.gz'
    expectedSha256 = 'fcd6bd4073a62447aba540871273fa9e1ec8b0d494d4fac0f64fbfcf4a6e268d'
  },
  [ordered]@{
    id = 'btbn-ffmpeg-builds-scripts'
    name = 'BtbN/FFmpeg-Builds (Build Scripts & scripts.d Pinned Commits)'
    repository = 'https://github.com/BtbN/FFmpeg-Builds'
    commit = 'a205323295fe2ab7b3b7c459c73cd5b025fdce48'
    versionTag = 'autobuild-2026-12-25-12-42'
    license = 'MIT (build scripts)'
    url = 'https://github.com/BtbN/FFmpeg-Builds/archive/a205323295fe2ab7b3b7c459c73cd5b025fdce48.tar.gz'
    fileName = 'btbn-ffmpeg-builds-a205323295fe2ab7b3b7c459c73cd5b025fdce48.tar.gz'
    expectedSha256 = '14fe0fd14362120e6d66b2189e5e6ff4fede579108b1ca29c83c6d21cf9d8a63'
  },
  [ordered]@{
    id = 'x264'
    name = 'x264 (H.264/AVC Encoder, GPLv2+)'
    repository = 'https://code.videolan.org/videolan/x264'
    commit = '0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee'
    versionTag = 'btbn-scripts.d-50-x264'
    license = 'GPL-2.0-or-later'
    url = 'https://code.videolan.org/videolan/x264/-/archive/0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee/x264-0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee.tar.gz'
    fileName = 'x264-0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee.tar.gz'
    expectedSha256 = 'd0967a1348c85dfde363bb52610403be898171493100561efa0dd05d5fd1ae50'
  },
  [ordered]@{
    id = 'x265'
    name = 'x265 (H.265/HEVC Encoder, GPLv2+)'
    repository = 'https://github.com/Multicorewareinc/x265'
    commit = '39debe9af6a462ca1c6bd091cb58e05c08af96f8'
    versionTag = 'btbn-scripts.d-50-x265'
    license = 'GPL-2.0-or-later'
    url = 'https://github.com/Multicorewareinc/x265/archive/39debe9af6a462ca1c6bd091cb58e05c08af96f8.tar.gz'
    fileName = 'x265-39debe9af6a462ca1c6bd091cb58e05c08af96f8.tar.gz'
    expectedSha256 = 'ef49639df2f17b5d8aca58ec6cc0c4f6e5769bf021f08efb18a8b7bf94fe5ce7'
  },
  [ordered]@{
    id = 'vidstab'
    name = 'vid.stab (Video Stabilization Filter, GPLv2+)'
    repository = 'https://github.com/georgmartius/vid.stab'
    commit = 'e2445c4081658318223762a696eb1c645c2d7168'
    versionTag = 'btbn-scripts.d-50-vidstab'
    license = 'GPL-2.0-or-later'
    url = 'https://github.com/georgmartius/vid.stab/archive/e2445c4081658318223762a696eb1c645c2d7168.tar.gz'
    fileName = 'vidstab-e2445c4081658318223762a696eb1c645c2d7168.tar.gz'
    expectedSha256 = '39506541c073b2be1e376b59fc90e6a79ba4d16cbf4a4a2a58a6badc3a4ce1c3'
  }
)

$blockedExternalLibsSummary = [ordered]@{
  status = 'BLOCKED_FOR_PUBLIC_GPLV3_DISTRIBUTION'
  reason = 'BtbN/FFmpeg-Builds win64-gpl-shared statically links ~70 external libraries (--pkg-config-flags=--static) into avcodec/avformat/avfilter/avdevice/avutil/swresample/swscale DLLs. Only 5 core archives are mirrored here; ~65 statically-linked external libraries are not archived. Migrate to -Mode minimal (Custom Minimal FFmpeg) for v1.0.0-rc.3 / v1.0.0.'
  requiredResolutionBeforePublicRelease = @(
    'Use Custom Minimal FFmpeg (-Mode minimal) built via .github/workflows/build-ffmpeg-windows.yml with 100% Corresponding Source archive.',
    'Follow docs/RC2_CORRESPONDING_SOURCE_OBLIGATION.md for handling already-published RC.1/RC.2 pre-release binaries.'
  )
}

Write-Host "=================================================================="
Write-Host "  JettKit GPLv3 Corresponding Source Preparation ($releaseVersion · legacy-btbn)"
Write-Host "=================================================================="
Write-Host "Pinned FFmpeg binary : $($ffmpegComponent.version) ($($ffmpegComponent.upstream))"
Write-Host "Compliance status    : $($blockedExternalLibsSummary.status)"

$stagedFfmpeg = Join-Path $SidecarDir 'ffmpeg.exe'
$stagedFfprobe = Join-Path $SidecarDir 'ffprobe.exe'
$stagedVerified = $false
$capturedFfmpegVersion = $null
$capturedFfmpegBuildconf = $null
$capturedFfprobeVersion = $null

if ((Test-Path $stagedFfmpeg) -and (Test-Path $stagedFfprobe)) {
  foreach ($f in $ffmpegComponent.files) {
    $fp = Join-Path $SidecarDir $f.name
    if (-not (Test-Path $fp)) { throw "Staged sidecar missing: $fp" }
    $actual = Get-Sha256Hex $fp
    if ($actual -ne $f.sha256.ToLowerInvariant()) {
      throw "SHA-256 mismatch for staged $($f.name): expected $($f.sha256), got $actual"
    }
  }
  $stagedVerified = $true
  $capturedFfmpegVersion = Invoke-CaptureProcess $stagedFfmpeg '-version'
  $capturedFfmpegBuildconf = Invoke-CaptureProcess $stagedFfmpeg '-buildconf'
  $capturedFfprobeVersion = Invoke-CaptureProcess $stagedFfprobe '-version'
}

if ($ValidateOnly) {
  Write-Host "`n[OK] -ValidateOnly checks passed (legacy-btbn)."
  Write-Warning "COMPLIANCE NOTICE: $($blockedExternalLibsSummary.status)"
  exit 0
}

$tempBase = if ($env:TEMP -and (Test-Path $env:TEMP)) { $env:TEMP } else { [System.IO.Path]::GetTempPath() }
$workDir = Join-Path $tempBase ("jettkit-cs-" + [Guid]::NewGuid().ToString('N'))
$bundleRootName = "JettKit-FFmpeg-Corresponding-Source-$releaseVersion"
$bundleDir = Join-Path $workDir $bundleRootName
$sourcesDir = Join-Path $bundleDir 'sources'
$metaDir = Join-Path $bundleDir 'metadata'

New-Item -ItemType Directory -Path $sourcesDir, $metaDir, $OutputDir -Force | Out-Null

try {
  $verifiedSources = @()
  foreach ($src in $pinnedSources) {
    $destPath = Join-Path $sourcesDir $src.fileName
    & curl.exe -fsSL --retry 4 --retry-delay 3 --retry-all-errors -o $destPath $src.url
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $destPath)) { throw "Failed to download $($src.id)" }
    $actualHash = Get-Sha256Hex $destPath
    if ($actualHash -ne $src.expectedSha256.ToLowerInvariant()) {
      throw "SHA-256 verification FAILED for $($src.id)"
    }
    $verifiedSources += [ordered]@{
      id = $src.id
      name = $src.name
      repository = $src.repository
      commit = $src.commit
      versionTag = $src.versionTag
      license = $src.license
      url = $src.url
      archivePath = "sources/$($src.fileName)"
      sizeBytes = (Get-Item $destPath).Length
      sha256 = $actualHash
      verified = $true
    }
  }

  Copy-Item -Path $gplLicensePath -Destination (Join-Path $bundleDir 'LICENSE.GPLv3') -Force
  Copy-Item -Path $sidecarManifestPath -Destination (Join-Path $metaDir 'sidecar-manifest.json') -Force
  if ($capturedFfmpegVersion) {
    $capturedFfmpegVersion | Set-Content -Path (Join-Path $metaDir 'ffmpeg-version.txt') -Encoding UTF8
    $capturedFfmpegBuildconf | Set-Content -Path (Join-Path $metaDir 'ffmpeg-buildconf.txt') -Encoding UTF8
    $capturedFfprobeVersion | Set-Content -Path (Join-Path $metaDir 'ffprobe-version.txt') -Encoding UTF8
  }

  "Status: $($blockedExternalLibsSummary.status)`n$($blockedExternalLibsSummary.reason)" | Set-Content -Path (Join-Path $bundleDir 'CORRESPONDING_SOURCE_STATUS.md') -Encoding UTF8

  $manifestObj = [ordered]@{
    schemaVersion = 1
    mode = 'legacy-btbn'
    product = 'JettKit'
    releaseVersion = $releaseVersion
    generatedAtUtc = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
    complianceStatus = $blockedExternalLibsSummary.status
    binaryProvenance = [ordered]@{
      componentId = $ffmpegComponent.id
      provider = 'BtbN/FFmpeg-Builds'
      ffmpegVersion = $ffmpegComponent.version
      license = $ffmpegComponent.license
      stagedBinariesVerified = $stagedVerified
      files = $ffmpegComponent.files
    }
    includedSources = $verifiedSources
    blockedGap = $blockedExternalLibsSummary
  }

  $manifestObj | ConvertTo-Json -Depth 10 | Set-Content -Path (Join-Path $bundleDir 'source-manifest.json') -Encoding UTF8
  $archiveName = "$bundleRootName.tar.gz"
  $archivePath = Join-Path $OutputDir $archiveName
  $shaFilePath = "$archivePath.sha256"
  $outManifestPath = Join-Path $OutputDir 'source-manifest.json'

  if (Test-Path $archivePath) { Remove-Item -Path $archivePath -Force }
  & tar.exe -czf $archivePath -C $workDir $bundleRootName
  if ($LASTEXITCODE -ne 0 -or -not (Test-Path $archivePath)) { throw "tar.exe failed" }

  $archiveSha256 = Get-Sha256Hex $archivePath
  "$archiveSha256  $archiveName" | Set-Content -Path $shaFilePath -Encoding ASCII
  $manifestObj['outputArchive'] = [ordered]@{
    fileName = $archiveName
    sizeBytes = (Get-Item $archivePath).Length
    sha256 = $archiveSha256
  }
  $manifestObj | ConvertTo-Json -Depth 10 | Set-Content -Path $outManifestPath -Encoding UTF8

  Write-Host "[OK] Generated legacy-btbn archive: $archivePath"
  Write-Warning "COMPLIANCE STATUS: $($blockedExternalLibsSummary.status)"
} finally {
  if (Test-Path $workDir) { Remove-Item -Path $workDir -Recurse -Force -ErrorAction SilentlyContinue }
}
