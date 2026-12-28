<#
.SYNOPSIS
  Downloads official pinned Windows x64 sidecars (FFmpeg custom-minimal or legacy BtbN rollback,
  PDFium, yt-dlp), stages them via scripts/prepare-sidecars.ps1, and enforces strict SHA-256
  verification against scripts/sidecar-manifest.json (fails immediately on any mismatch).

.PARAMETER StagingDir
  Destination directory for staged sidecars. Default: src-tauri/resources/sidecars

.PARAMETER FfmpegProfile
  FFmpeg profile to fetch and stage: 'custom-minimal' (default) or 'btbn' (explicit rollback).

.PARAMETER FfmpegZipPath
  Optional local path to a pre-downloaded FFmpeg zip archive (skips network download for FFmpeg
  while still enforcing strict SHA-256 verification against scripts/sidecar-manifest.json).

.PARAMETER FfmpegRunId
  Optional GitHub Actions Run ID override for custom-minimal FFmpeg artifact download. Defaults to
  the pinned githubRunId in scripts/sidecar-manifest.json (52218307406).

.PARAMETER YtDlpProfile
  yt-dlp profile to fetch and stage: 'custom-minimal' (default) or 'upstream' (explicit rollback 2026.08.19).

.PARAMETER YtDlpZipPath
  Optional local path to a pre-downloaded JettKit-ytdlp-Minimal-win64.zip archive (skips network download
  while still enforcing strict SHA-256 verification against scripts/sidecar-manifest.json).

.PARAMETER YtDlpRunId
  Optional GitHub Actions Run ID override for custom-minimal yt-dlp artifact download. Defaults to
  the pinned githubRunId in scripts/sidecar-manifest.json (52242861600).
#>

param(
  [string]$StagingDir = (Join-Path $PSScriptRoot '..\src-tauri\resources\sidecars'),
  [ValidateSet('custom-minimal', 'btbn')]
  [string]$FfmpegProfile = 'custom-minimal',
  [ValidateSet('custom-minimal', 'upstream')]
  [string]$YtDlpProfile = 'custom-minimal',
  [string]$FfmpegZipPath = '',
  [string]$FfmpegRunId = '',
  [string]$YtDlpZipPath = '',
  [string]$YtDlpRunId = ''
)

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$manifestPath = Join-Path $PSScriptRoot 'sidecar-manifest.json'
$prepareScript = Join-Path $PSScriptRoot 'prepare-sidecars.ps1'
$securityScript = Join-Path $PSScriptRoot 'security-verify.ps1'

if (-not (Test-Path $manifestPath)) { throw "Manifest not found: $manifestPath" }
$manifest = Get-Content -Path $manifestPath -Raw -Encoding UTF8 | ConvertFrom-Json

function Get-FileSha256Lower([string]$Path) {
  $sha = [System.Security.Cryptography.SHA256]::Create()
  $fs = [System.IO.File]::OpenRead($Path)
  try {
    return ([System.BitConverter]::ToString($sha.ComputeHash($fs)) -replace '-', '').ToLowerInvariant()
  } finally {
    $fs.Close()
    $sha.Dispose()
  }
}

# Pinned official upstream release URLs matching scripts/sidecar-manifest.json
$pdfiumUrl = 'https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F8230/pdfium-win-x64.tgz'

$tempBase = if ($env:RUNNER_TEMP -and (Test-Path $env:RUNNER_TEMP)) {
  $env:RUNNER_TEMP
} elseif ($env:TEMP -and (Test-Path $env:TEMP)) {
  $env:TEMP
} else {
  [System.IO.Path]::GetTempPath()
}
$workDir = Join-Path $tempBase ("jettkit-sidecars-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $workDir -Force | Out-Null

function Invoke-DownloadFile([string]$Url, [string]$OutFile) {
  Write-Host "Downloading: $Url"
  & curl.exe -fsSL --retry 4 --retry-delay 3 --retry-all-errors -o $OutFile $Url
  if ($LASTEXITCODE -ne 0 -or -not (Test-Path $OutFile)) {
    throw "Failed to download $Url (curl exit=$LASTEXITCODE)"
  }
  $sizeMb = [math]::Round((Get-Item $OutFile).Length / 1MB, 2)
  Write-Host "  [OK] Downloaded $(Split-Path $OutFile -Leaf) ($sizeMb MiB)"
}

function Resolve-CustomMinimalArtifactZip([object]$ProfileSpec, [string]$WorkDir, [string]$ExplicitZip, [string]$EnvVarName, [string]$OverrideRunId, [string]$Label, [string]$SubDirName) {
  $expectedZipSha = ([string]$ProfileSpec.binaryZipSha256).ToLowerInvariant()
  $zipName = [string]$ProfileSpec.binaryZipName

  if (-not $ExplicitZip -and $EnvVarName) {
    $envVal = [Environment]::GetEnvironmentVariable($EnvVarName)
    if ($envVal -and (Test-Path $envVal)) {
      $ExplicitZip = $envVal
    }
  }

  if ($ExplicitZip) {
    if (-not (Test-Path $ExplicitZip)) { throw "$Label zip path not found: $ExplicitZip" }
    Write-Host "Using local custom-minimal $Label zip: $ExplicitZip"
    $actual = Get-FileSha256Lower $ExplicitZip
    if ($actual -ne $expectedZipSha) {
      throw "SHA-256 MISMATCH for local $ExplicitZip`: expected $expectedZipSha, got $actual"
    }
    Write-Host "  [OK] Verified local $Label zip SHA-256: $actual" -ForegroundColor Green
    return (Resolve-Path $ExplicitZip).Path
  }

  $repo = [string]$ProfileSpec.githubRepo
  $runId = if ($OverrideRunId) { $OverrideRunId } else { [string]$ProfileSpec.githubRunId }
  $artifactName = [string]$ProfileSpec.binaryArtifactName
  $artifactDlDir = Join-Path $WorkDir $SubDirName
  New-Item -ItemType Directory -Path $artifactDlDir -Force | Out-Null

  Write-Host "Downloading custom-minimal $Label artifact '$artifactName' from $repo Run #$runId..."
  $ghCmd = Get-Command gh -ErrorAction SilentlyContinue
  if ($ghCmd) {
    & gh run download $runId --repo $repo --name $artifactName --dir $artifactDlDir
    if ($LASTEXITCODE -ne 0) {
      throw "gh run download failed for $repo Run #$runId artifact '$artifactName' (exit=$LASTEXITCODE). Ensure GH_TOKEN/GITHUB_TOKEN has actions:read or pass local zip path."
    }
  } else {
    $token = if ($env:GH_TOKEN) { $env:GH_TOKEN } elseif ($env:GITHUB_TOKEN) { $env:GITHUB_TOKEN } else { '' }
    if ([string]::IsNullOrWhiteSpace($token)) {
      throw "Neither gh CLI nor GH_TOKEN/GITHUB_TOKEN is available to download GitHub Actions artifact '$artifactName' from Run #$runId. Provide local zip path or set GH_TOKEN."
    }
    $artifactId = [string]$ProfileSpec.binaryArtifactId
    $apiUrl = "https://api.github.com/repos/$repo/actions/artifacts/$artifactId/zip"
    $outerZip = Join-Path $WorkDir "$SubDirName-wrapper.zip"
    & curl.exe -fsSL --retry 4 --retry-delay 3 -H "Authorization: Bearer $token" -H "Accept: application/vnd.github+json" -o $outerZip $apiUrl
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $outerZip)) {
      throw "Failed to download GitHub Actions artifact $artifactId via API (curl exit=$LASTEXITCODE)."
    }
    & tar.exe -xf $outerZip -C $artifactDlDir
    if ($LASTEXITCODE -ne 0) { throw "Failed to extract artifact wrapper zip (tar exit=$LASTEXITCODE)." }
  }

  $foundZip = Get-ChildItem -Path $artifactDlDir -Filter $zipName -Recurse | Select-Object -First 1
  if (-not $foundZip) {
    throw "Expected archive '$zipName' not found inside downloaded artifact '$artifactName'."
  }

  $actualSha = Get-FileSha256Lower $foundZip.FullName
  if ($actualSha -ne $expectedZipSha) {
    throw "SHA-256 MISMATCH for downloaded $zipName`: expected $expectedZipSha, got $actualSha (fail-closed)."
  }
  $sizeMb = [math]::Round($foundZip.Length / 1MB, 2)
  Write-Host "  [OK] Downloaded & SHA-256 verified $zipName ($sizeMb MiB): $actualSha" -ForegroundColor Green
  return $foundZip.FullName
}

try {
  Write-Host "=== JettKit Official Sidecar Download & Strict Provenance Staging (FFmpeg: $FfmpegProfile | yt-dlp: $YtDlpProfile) ==="

  $profileSpec = $manifest.ffmpegProfiles.$FfmpegProfile
  if (-not $profileSpec) {
    throw "Unknown FFmpeg profile '$FfmpegProfile' in scripts/sidecar-manifest.json"
  }
  $ytDlpSpec = $manifest.ytDlpProfiles.$YtDlpProfile
  if (-not $ytDlpSpec) {
    throw "Unknown yt-dlp profile '$YtDlpProfile' in scripts/sidecar-manifest.json"
  }

  $ffmpegZip = $null
  if ($FfmpegProfile -eq 'custom-minimal') {
    $ffmpegZip = Resolve-CustomMinimalArtifactZip -ProfileSpec $profileSpec -WorkDir $workDir -ExplicitZip $FfmpegZipPath -EnvVarName 'JETTKIT_FFMPEG_ZIP_PATH' -OverrideRunId $FfmpegRunId -Label 'FFmpeg' -SubDirName 'gh-artifact-ffmpeg'
  } else {
    $ffmpegZip = Join-Path $workDir 'ffmpeg-btbn-shared.zip'
    if ($FfmpegZipPath -and (Test-Path $FfmpegZipPath)) {
      $ffmpegZip = (Resolve-Path $FfmpegZipPath).Path
      Write-Host "Using local BtbN FFmpeg zip: $ffmpegZip"
    } else {
      Invoke-DownloadFile ([string]$profileSpec.downloadUrl) $ffmpegZip
    }
  }

  $pdfiumTgz = Join-Path $workDir 'pdfium-win-x64.tgz'
  Invoke-DownloadFile $pdfiumUrl $pdfiumTgz

  $ytDlpExe = $null
  if ($YtDlpProfile -eq 'custom-minimal') {
    $ytDlpZip = Resolve-CustomMinimalArtifactZip -ProfileSpec $ytDlpSpec -WorkDir $workDir -ExplicitZip $YtDlpZipPath -EnvVarName 'JETTKIT_YTDLP_ZIP_PATH' -OverrideRunId $YtDlpRunId -Label 'yt-dlp' -SubDirName 'gh-artifact-ytdlp'
    $ytDlpExtractDir = Join-Path $workDir 'ytdlp-extract'
    New-Item -ItemType Directory -Path $ytDlpExtractDir -Force | Out-Null
    Write-Host "`nExtracting custom-minimal yt-dlp archive..."
    & tar.exe -xf $ytDlpZip -C $ytDlpExtractDir
    if ($LASTEXITCODE -ne 0) { throw "Failed to extract $ytDlpZip (tar exit=$LASTEXITCODE)" }
    $ytDlpExeItem = Get-ChildItem -Path $ytDlpExtractDir -Filter 'yt-dlp.exe' -Recurse | Select-Object -First 1
    if (-not $ytDlpExeItem) { throw "yt-dlp.exe not found after extracting $ytDlpZip" }
    $ytDlpExe = $ytDlpExeItem.FullName
  } else {
    $ytDlpExe = Join-Path $workDir 'yt-dlp.exe'
    Invoke-DownloadFile ([string]$ytDlpSpec.downloadUrl) $ytDlpExe
  }

  $ffmpegExtractDir = Join-Path $workDir 'ffmpeg-extract'
  $pdfiumExtractDir = Join-Path $workDir 'pdfium-extract'
  New-Item -ItemType Directory -Path $ffmpegExtractDir -Force | Out-Null
  New-Item -ItemType Directory -Path $pdfiumExtractDir -Force | Out-Null

  Write-Host "`nExtracting FFmpeg archive ($FfmpegProfile)..."
  & tar.exe -xf $ffmpegZip -C $ffmpegExtractDir
  if ($LASTEXITCODE -ne 0) { throw "Failed to extract $ffmpegZip (tar exit=$LASTEXITCODE)" }

  Write-Host "Extracting PDFium archive..."
  & tar.exe -xzf $pdfiumTgz -C $pdfiumExtractDir
  if ($LASTEXITCODE -ne 0) { throw "Failed to extract $pdfiumTgz (tar exit=$LASTEXITCODE)" }

  $ffmpegExeItem = Get-ChildItem -Path $ffmpegExtractDir -Filter 'ffmpeg.exe' -Recurse | Select-Object -First 1
  if (-not $ffmpegExeItem) { throw "ffmpeg.exe not found after extracting $ffmpegZip" }
  $ffmpegBinDir = $ffmpegExeItem.DirectoryName

  $pdfiumDllItem = Get-ChildItem -Path $pdfiumExtractDir -Filter 'pdfium.dll' -Recurse | Select-Object -First 1
  if (-not $pdfiumDllItem) { throw "pdfium.dll not found after extracting $pdfiumTgz" }

  Write-Host "`nStaging sidecars & validating codecs via scripts/prepare-sidecars.ps1..."
  & powershell -ExecutionPolicy Bypass -File $prepareScript `
    -StagingDir $StagingDir `
    -FfmpegProfile $FfmpegProfile `
    -YtDlpProfile $YtDlpProfile `
    -FfmpegDir $ffmpegBinDir `
    -PdfiumPath $pdfiumDllItem.FullName `
    -YtDlpPath $ytDlpExe
  if ($LASTEXITCODE -ne 0) { throw "scripts/prepare-sidecars.ps1 failed (exit=$LASTEXITCODE)" }

  Write-Host "`nEnforcing strict SHA-256 verification against scripts/sidecar-manifest.json..."
  & powershell -ExecutionPolicy Bypass -File $securityScript `
    -SidecarDir $StagingDir `
    -FfmpegProfile $FfmpegProfile `
    -YtDlpProfile $YtDlpProfile `
    -RequireSidecars `
    -SkipNpmAudit `
    -SkipCargoAudit `
    -SkipDefender
  if ($LASTEXITCODE -ne 0) { throw "Strict sidecar SHA-256 provenance check FAILED (exit=$LASTEXITCODE)" }

  $expectedCount = @($profileSpec.files).Count + @($ytDlpSpec.files).Count + 1
  Write-Host "`n[OK] All $expectedCount official sidecars (ffmpeg=$FfmpegProfile, ytdlp=$YtDlpProfile) downloaded, staged, and SHA-256 verified."
} finally {
  if (Test-Path $workDir) {
    Remove-Item -Path $workDir -Recurse -Force -ErrorAction SilentlyContinue
  }
}
