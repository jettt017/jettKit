<#
.SYNOPSIS
  Prepares and verifies the yt-dlp composite executable compliance source & notice archive
  in dist-compliance/ (gitignored) based on scripts/ytdlp-compliance-sources.json.

.PARAMETER OutputDir
  Output directory (default: dist-compliance/).

.PARAMETER SidecarDir
  Directory containing yt-dlp.exe (default: src-tauri/resources/sidecars).

.PARAMETER CoreCopyleftOnly
  Only download core + copyleft/notice-critical sources (yt-dlp, mutagen, certifi, pyinstaller)
  for faster local dry-runs; default downloads all pinned sources in ytdlp-compliance-sources.json.

.PARAMETER ValidateOnly
  Only validate scripts/ytdlp-compliance-sources.json and yt-dlp.exe SHA-256 without downloading.
#>

param(
  [string]$OutputDir = (Join-Path $PSScriptRoot '..\dist-compliance'),
  [string]$SidecarDir = (Join-Path $PSScriptRoot '..\src-tauri\resources\sidecars'),
  [switch]$CoreCopyleftOnly,
  [switch]$ValidateOnly
)

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$specPath = Join-Path $PSScriptRoot 'ytdlp-compliance-sources.json'
$sidecarManifestPath = Join-Path $PSScriptRoot 'sidecar-manifest.json'

if (-not (Test-Path $specPath)) { throw "Missing manifest: $specPath" }
if (-not (Test-Path $sidecarManifestPath)) { throw "Missing sidecar manifest: $sidecarManifestPath" }

$spec = Get-Content $specPath -Raw -Encoding UTF8 | ConvertFrom-Json
$sidecarManifest = Get-Content $sidecarManifestPath -Raw -Encoding UTF8 | ConvertFrom-Json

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

function Read-Int32BE([byte[]]$buf, [int]$offset) {
  return ([int]$buf[$offset] -shl 24) -bor ([int]$buf[$offset + 1] -shl 16) -bor ([int]$buf[$offset + 2] -shl 8) -bor ([int]$buf[$offset + 3])
}

function Extract-PyInstallerEntry {
  param(
    [string]$ExePath,
    [string]$EntryName,
    [string]$OutFile
  )
  $data = [System.IO.File]::ReadAllBytes($ExePath)
  $magic = [byte[]](0x4d, 0x45, 0x49, 0x0c, 0x0b, 0x0a, 0x0b, 0x0e)
  $idx = -1
  for ($i = $data.Length - 88; $i -ge 0; $i--) {
    $match = $true
    for ($j = 0; $j -lt 8; $j++) {
      if ($data[$i + $j] -ne $magic[$j]) { $match = $false; break }
    }
    if ($match) { $idx = $i; break }
  }
  if ($idx -lt 0) { throw "PyInstaller MEI cookie not found in $ExePath" }

  $pkgLen = Read-Int32BE $data ($idx + 8)
  $tocOffset = Read-Int32BE $data ($idx + 12)
  $tocLen = Read-Int32BE $data ($idx + 16)
  $overlayPos = $idx + 88 - $pkgLen
  $tocStart = $overlayPos + $tocOffset
  $tocEnd = $tocStart + $tocLen

  $pos = $tocStart
  while ($pos -lt $tocEnd) {
    $entrySize = Read-Int32BE $data $pos
    $dpos = Read-Int32BE $data ($pos + 4)
    $dlen = Read-Int32BE $data ($pos + 8)
    $cflag = $data[$pos + 16]
    $nameLen = $entrySize - 18
    $name = [System.Text.Encoding]::UTF8.GetString($data, $pos + 18, $nameLen).TrimEnd([char]0)
    if ($name -eq $EntryName) {
      $rawStart = $overlayPos + $dpos
      if ($cflag -ne 0) {
        # Skip 2-byte zlib header (0x78 ...) and inflate raw deflate stream
        $ms = New-Object System.IO.MemoryStream($data, ($rawStart + 2), ($dlen - 2))
        $ds = New-Object System.IO.Compression.DeflateStream($ms, [System.IO.Compression.CompressionMode]::Decompress)
        $outMs = New-Object System.IO.MemoryStream
        try {
          $ds.CopyTo($outMs)
          [System.IO.File]::WriteAllBytes($OutFile, $outMs.ToArray())
        } finally {
          $outMs.Dispose()
          $ds.Dispose()
          $ms.Dispose()
        }
      } else {
        $slice = New-Object byte[] $dlen
        [Array]::Copy($data, $rawStart, $slice, 0, $dlen)
        [System.IO.File]::WriteAllBytes($OutFile, $slice)
      }
      return $true
    }
    $pos += $entrySize
  }
  return $false
}

Write-Host "=================================================================="
Write-Host "  JettKit yt-dlp Compliance Archive Preparation (v$($spec.ytdlpVersion))"
Write-Host "=================================================================="

# 1. Cross-check pinned yt-dlp binary SHA-256 against sidecar-manifest.json
$ytdlpComp = $sidecarManifest.components | Where-Object { $_.id -eq 'yt-dlp' } | Select-Object -First 1
if (-not $ytdlpComp) { throw "yt-dlp component missing in scripts/sidecar-manifest.json" }
$manifestSha = $ytdlpComp.files[0].sha256.ToLowerInvariant()
if ($manifestSha -ne $spec.ytdlpBinarySha256.ToLowerInvariant()) {
  throw "yt-dlp.exe SHA-256 mismatch between ytdlp-compliance-sources.json ($($spec.ytdlpBinarySha256)) and sidecar-manifest.json ($manifestSha)"
}
Write-Host "  [PASS] ytdlp-compliance-sources.json matches sidecar-manifest.json ($manifestSha)" -ForegroundColor Green

$ytdlpExePath = Join-Path $SidecarDir $spec.ytdlpBinaryName
if (Test-Path $ytdlpExePath) {
  $actualExeSha = Get-Sha256Hex $ytdlpExePath
  if ($actualExeSha -ne $spec.ytdlpBinarySha256.ToLowerInvariant()) {
    throw "Local yt-dlp.exe SHA-256 mismatch: expected $($spec.ytdlpBinarySha256), got $actualExeSha"
  }
  Write-Host "  [PASS] Local $ytdlpExePath verified ($actualExeSha)" -ForegroundColor Green
} else {
  Write-Warning "Local yt-dlp.exe not found at $ytdlpExePath; skipping live binary extraction."
}

if ($ValidateOnly) {
  Write-Host "`n[OK] -ValidateOnly checks passed ($($spec.sources.Count) pinned source entries)."
  exit 0
}

$selectedSources = if ($CoreCopyleftOnly) {
  @($spec.sources | Where-Object { $_.id -in @('yt-dlp', 'mutagen', 'certifi', 'pyinstaller') })
} else {
  @($spec.sources)
}

$tempBase = if ($env:TEMP -and (Test-Path $env:TEMP)) { $env:TEMP } else { [System.IO.Path]::GetTempPath() }
$stageRoot = Join-Path $tempBase ("jettkit-ytdlp-compliance-" + [Guid]::NewGuid().ToString('N'))
$bundleRootName = "JettKit-ytdlp-Compliance-Sources-$($spec.ytdlpVersion)"
$bundleDir = Join-Path $stageRoot $bundleRootName
$srcDir = Join-Path $bundleDir 'sources'
$licDir = Join-Path $bundleDir 'licenses'
$metaDir = Join-Path $bundleDir 'metadata'

New-Item -ItemType Directory -Path $srcDir, $licDir, $metaDir, $OutputDir -Force | Out-Null

try {
  # 2. Download & strictly verify SHA-256 of pinned sources
  $includedSources = @()
  foreach ($s in $selectedSources) {
    $dest = Join-Path $srcDir $s.fileName
    Write-Host "Downloading $($s.id) ($($s.version))..."
    & curl.exe -fsSL --retry 4 --retry-delay 3 -o $dest $s.url
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $dest)) {
      throw "Failed to download $($s.id) from $($s.url)"
    }
    $actualSha = Get-Sha256Hex $dest
    if ($actualSha -ne $s.sha256.ToLowerInvariant()) {
      throw "SHA-256 MISMATCH for $($s.id): expected $($s.sha256), got $actualSha"
    }
    $actualSize = (Get-Item $dest).Length
    Write-Host "  [PASS] $($s.id) ($actualSize B) $actualSha" -ForegroundColor Green

    $includedSources += [ordered]@{
      id = $s.id
      name = $s.name
      version = $s.version
      license = $s.license
      category = $s.category
      copyleft = [bool]$s.copyleft
      provenanceStatus = $s.provenanceStatus
      provenanceReason = $s.provenanceReason
      repository = $s.repository
      url = $s.url
      archivePath = "sources/$($s.fileName)"
      sizeBytes = $actualSize
      sha256 = $actualSha
    }
  }

  # 3. Extract internal THIRD_PARTY_LICENSES.txt from yt-dlp.exe (if present) and copy repo license texts
  $extractedTpl = Join-Path $licDir 'yt-dlp-THIRD_PARTY_LICENSES.txt'
  $tplExtracted = $false
  if (Test-Path $ytdlpExePath) {
    $tplExtracted = Extract-PyInstallerEntry -ExePath $ytdlpExePath -EntryName 'THIRD_PARTY_LICENSES.txt' -OutFile $extractedTpl
    if ($tplExtracted) {
      Write-Host "  [PASS] Extracted internal THIRD_PARTY_LICENSES.txt from yt-dlp.exe ($((Get-Item $extractedTpl).Length) B)" -ForegroundColor Green
    }
  }
  if (-not $tplExtracted) {
    $repoTplFallback = Join-Path $root 'licenses\LICENSE.YTDLP-THIRD-PARTY.txt'
    if (Test-Path $repoTplFallback) {
      Copy-Item $repoTplFallback $extractedTpl -Force
      Write-Host "  [PASS] Copied fallback THIRD_PARTY_LICENSES notice from repo." -ForegroundColor Green
    } else {
      throw "Could not extract THIRD_PARTY_LICENSES.txt from yt-dlp.exe and no fallback exists."
    }
  }

  foreach ($licFile in @('LICENSE.GPLv3', 'LICENSE.GPLv2.txt', 'LICENSE.MPL-2.0.txt')) {
    $srcLic = Join-Path $root "licenses\$licFile"
    if (Test-Path $srcLic) {
      Copy-Item $srcLic (Join-Path $licDir $licFile) -Force
    }
  }

  Copy-Item $specPath (Join-Path $metaDir 'ytdlp-compliance-sources.json') -Force

  # 4. Compute honest provenance summary
  $allComponents = @($includedSources) + @($spec.additionalBundledComponents)
  $provenCount = (@($allComponents | Where-Object { $_.provenanceStatus -eq 'PROVEN' })).Count
  $partialCount = (@($allComponents | Where-Object { $_.provenanceStatus -eq 'PARTIAL_UPSTREAM_BINARY' })).Count
  $unprovenCount = (@($allComponents | Where-Object { $_.provenanceStatus -eq 'UNPROVEN_UPSTREAM_BINARY' })).Count
  $proprietaryCount = (@($allComponents | Where-Object { $_.provenanceStatus -eq 'SYSTEM_RUNTIME_PROPRIETARY_NOTICE' })).Count

  $overallStatus = if ($partialCount -eq 0 -and $unprovenCount -eq 0) { 'COMPLIANT_COMPLETE' } else { 'PARTIAL_UPSTREAM_BINARY_PROVENANCE' }

  $statusMd = @"
# yt-dlp Composite Executable Compliance Status ($($spec.ytdlpVersion))

- **Binary:** ``$($spec.ytdlpBinaryName)`` (SHA-256: ``$($spec.ytdlpBinarySha256)``)
- **Overall Compliance Status:** **$overallStatus**
- **Provenance Breakdown:**
  - ``PROVEN``: $provenCount
  - ``PARTIAL_UPSTREAM_BINARY``: $partialCount
  - ``UNPROVEN_UPSTREAM_BINARY``: $unprovenCount
  - ``SYSTEM_RUNTIME_PROPRIETARY_NOTICE``: $proprietaryCount

## Honest Assessment

$($spec.honestAssessmentNote)
"@
  [System.IO.File]::WriteAllText((Join-Path $bundleDir 'YTDLP_COMPLIANCE_STATUS.md'), $statusMd, [System.Text.UTF8Encoding]::new($false))

  $manifest = [ordered]@{
    schemaVersion = 1
    generatedAtUtc = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
    ytdlpVersion = $spec.ytdlpVersion
    ytdlpCommit = $spec.ytdlpCommit
    ytdlpBinaryName = $spec.ytdlpBinaryName
    ytdlpBinarySha256 = $spec.ytdlpBinarySha256
    overallComplianceStatus = $overallStatus
    honestAssessmentNote = $spec.honestAssessmentNote
    provenanceSummary = [ordered]@{
      PROVEN = $provenCount
      PARTIAL_UPSTREAM_BINARY = $partialCount
      UNPROVEN_UPSTREAM_BINARY = $unprovenCount
      SYSTEM_RUNTIME_PROPRIETARY_NOTICE = $proprietaryCount
    }
    includedSources = $includedSources
    additionalBundledComponents = $spec.additionalBundledComponents
    includedLicenses = @(Get-ChildItem $licDir -File | Sort-Object Name | ForEach-Object { "licenses/$($_.Name)" })
  }

  $manifestJson = $manifest | ConvertTo-Json -Depth 10
  [System.IO.File]::WriteAllText((Join-Path $bundleDir 'ytdlp-compliance-manifest.json'), $manifestJson, [System.Text.UTF8Encoding]::new($false))

  # 5. Package archive + .sha256 + manifest
  $archiveName = "$bundleRootName.tar.gz"
  $archivePath = Join-Path $OutputDir $archiveName
  & tar.exe -czf $archivePath -C $stageRoot $bundleRootName
  if ($LASTEXITCODE -ne 0) { throw "tar.exe failed with exit code $LASTEXITCODE" }

  $archiveSha = Get-Sha256Hex $archivePath
  $archiveSize = (Get-Item $archivePath).Length
  [System.IO.File]::WriteAllText("$archivePath.sha256", "$archiveSha  $archiveName`n", [System.Text.UTF8Encoding]::new($false))

  $manifest['outputArchive'] = [ordered]@{
    fileName = $archiveName
    sizeBytes = $archiveSize
    sha256 = $archiveSha
  }
  [System.IO.File]::WriteAllText((Join-Path $OutputDir 'ytdlp-compliance-manifest.json'), ($manifest | ConvertTo-Json -Depth 10), [System.Text.UTF8Encoding]::new($false))

  Write-Host "`n  [OK] Archive created : $archivePath ($([math]::Round($archiveSize / 1MB, 2)) MiB)" -ForegroundColor Green
  Write-Host "  [OK] Archive SHA-256 : $archiveSha" -ForegroundColor Green
  Write-Host "  [INFO] Overall Status: $overallStatus (PROVEN=$provenCount, PARTIAL=$partialCount, UNPROVEN=$unprovenCount, PROPRIETARY_CRT=$proprietaryCount)" -ForegroundColor Yellow
} finally {
  if (Test-Path $stageRoot) {
    Remove-Item -Path $stageRoot -Recurse -Force -ErrorAction SilentlyContinue
  }
}
