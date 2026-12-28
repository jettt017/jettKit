<#
.SYNOPSIS
  Skrip persiapan, staging, validasi codec, dan checksum SHA-256 untuk sidecar JettKit v1.0
  (FFmpeg/FFprobe custom-minimal atau rollback BtbN, pdfium.dll, yt-dlp.exe) tanpa meng-commit binary ke Git.

.PARAMETER StagingDir
  Direktori staging lokal (diabaikan oleh .gitignore). Default: src-tauri/resources/sidecars

.PARAMETER FfmpegProfile
  Profil FFmpeg yang digunakan: 'custom-minimal' (default, GPLv3 COMPLIANT_COMPLETE) atau 'btbn' (rollback legacy).

.PARAMETER YtDlpProfile
  Profil yt-dlp yang digunakan: 'custom-minimal' (default, Python 3.13.17 + OpenSSL 3.5.9, tanpa mutagen/curl_cffi) atau 'upstream' (rollback legacy 2026.08.19).

.PARAMETER YtDlpZipPath
  Opsional. Path ke arsip JettKit-ytdlp-Minimal-win64.zip. Akan diverifikasi SHA-256 terhadap scripts/sidecar-manifest.json (jika profil custom-minimal) sebelum diekstrak.

.PARAMETER FfmpegDir
  Opsional. Direktori sumber FFmpeg/FFprobe (mendukung build shared-DLL *.dll atau static).
  Jika kosong, otomatis mendeteksi dari FfmpegZipPath, cache lokal, atau PATH sistem.

.PARAMETER FfmpegZipPath
  Opsional. Path ke arsip JettKit-FFmpeg-Minimal-win64-gpl.zip (atau arsip zip FFmpeg shared-DLL).
  Akan diverifikasi SHA-256 terhadap scripts/sidecar-manifest.json (jika profil custom-minimal) sebelum diekstrak.

.PARAMETER PdfiumPath
  Opsional. Path ke pdfium.dll. Default: $env:PDFIUM_PATH atau D:\tools\pdfium\pdfium.dll.

.PARAMETER YtDlpPath
  Opsional. Path ke yt-dlp.exe. Default: $env:YT_DLP_PATH atau PATH sistem.

.PARAMETER ValidateOnly
  Jika diset, hanya memvalidasi ketersediaan binary, tipe build FFmpeg (shared-DLL vs static),
  codec wajib, serta estimasi ukuran paket tanpa menyalin file.
#>

param(
  [string]$StagingDir = (Join-Path $PSScriptRoot '..\src-tauri\resources\sidecars'),
  [ValidateSet('custom-minimal', 'btbn')]
  [string]$FfmpegProfile = 'custom-minimal',
  [ValidateSet('custom-minimal', 'upstream')]
  [string]$YtDlpProfile = 'custom-minimal',
  [string]$FfmpegDir = '',
  [string]$FfmpegZipPath = '',
  [string]$PdfiumPath = '',
  [string]$YtDlpPath = '',
  [string]$YtDlpZipPath = '',
  [switch]$ValidateOnly
)

$ErrorActionPreference = 'Stop'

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

function Resolve-BinaryPath([string]$explicit, [string]$envVar, [string]$cmdName, [string[]]$fallbacks = @()) {
  if ($explicit -and (Test-Path $explicit)) { return (Resolve-Path $explicit).Path }
  $envVal = [Environment]::GetEnvironmentVariable($envVar)
  if ($envVal -and (Test-Path $envVal)) { return (Resolve-Path $envVal).Path }
  if ($cmdName) {
    $cmd = Get-Command $cmdName -ErrorAction SilentlyContinue
    if ($cmd -and $cmd.Source -and (Test-Path $cmd.Source)) { return $cmd.Source }
  }
  foreach ($fb in $fallbacks) {
    if ($fb -and (Test-Path $fb)) { return (Resolve-Path $fb).Path }
  }
  return $null
}

Write-Host "=== JettKit Sidecar Preparation & Codec Validation (FFmpeg: $FfmpegProfile | yt-dlp: $YtDlpProfile) ==="

$manifestPath = Join-Path $PSScriptRoot 'sidecar-manifest.json'
$manifest = if (Test-Path $manifestPath) { Get-Content -Path $manifestPath -Raw -Encoding UTF8 | ConvertFrom-Json } else { $null }

$tempExtractDir = $null
$tempYtDlpExtractDir = $null
try {
  # 0. Jika -FfmpegZipPath diberikan (atau tersedia di env), verifikasi SHA-256 & ekstrak ke temp
  if (-not $FfmpegDir -and -not $FfmpegZipPath -and $env:JETTKIT_FFMPEG_ZIP_PATH -and (Test-Path $env:JETTKIT_FFMPEG_ZIP_PATH)) {
    $FfmpegZipPath = $env:JETTKIT_FFMPEG_ZIP_PATH
  }

  if (-not $FfmpegDir -and $FfmpegZipPath) {
    if (-not (Test-Path $FfmpegZipPath)) { throw "FfmpegZipPath tidak ditemukan: $FfmpegZipPath" }
    if ($FfmpegProfile -eq 'custom-minimal' -and $manifest -and $manifest.ffmpegProfiles.'custom-minimal'.binaryZipSha256) {
      $expectedZipSha = ([string]$manifest.ffmpegProfiles.'custom-minimal'.binaryZipSha256).ToLowerInvariant()
      $actualZipSha = Get-Sha256Hex $FfmpegZipPath
      if ($actualZipSha -ne $expectedZipSha) {
        throw "SHA-256 MISMATCH pada $FfmpegZipPath`: expected $expectedZipSha, got $actualZipSha"
      }
      Write-Host "  [OK] Zip SHA-256 verified: $actualZipSha" -ForegroundColor Green
    }
    $tempBase = if ($env:TEMP -and (Test-Path $env:TEMP)) { $env:TEMP } else { [System.IO.Path]::GetTempPath() }
    $tempExtractDir = Join-Path $tempBase ("jettkit-ffmpeg-stage-" + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $tempExtractDir -Force | Out-Null
    & tar.exe -xf $FfmpegZipPath -C $tempExtractDir
    if ($LASTEXITCODE -ne 0) { throw "Gagal mengekstrak $FfmpegZipPath (tar exit=$LASTEXITCODE)" }
    $foundExe = Get-ChildItem -Path $tempExtractDir -Filter 'ffmpeg.exe' -Recurse | Select-Object -First 1
    if (-not $foundExe) { throw "ffmpeg.exe tidak ditemukan di dalam $FfmpegZipPath" }
    $FfmpegDir = $foundExe.DirectoryName
  }

  # 0b. Jika -YtDlpZipPath diberikan (atau tersedia di env), verifikasi SHA-256 & ekstrak yt-dlp.exe ke temp
  if (-not $YtDlpPath -and -not $YtDlpZipPath -and $env:JETTKIT_YTDLP_ZIP_PATH -and (Test-Path $env:JETTKIT_YTDLP_ZIP_PATH)) {
    $YtDlpZipPath = $env:JETTKIT_YTDLP_ZIP_PATH
  }
  if (-not $YtDlpPath -and $YtDlpZipPath) {
    if (-not (Test-Path $YtDlpZipPath)) { throw "YtDlpZipPath tidak ditemukan: $YtDlpZipPath" }
    if ($YtDlpProfile -eq 'custom-minimal' -and $manifest -and $manifest.ytDlpProfiles.'custom-minimal'.binaryZipSha256) {
      $expectedYtZipSha = ([string]$manifest.ytDlpProfiles.'custom-minimal'.binaryZipSha256).ToLowerInvariant()
      $actualYtZipSha = Get-Sha256Hex $YtDlpZipPath
      if ($actualYtZipSha -ne $expectedYtZipSha) {
        throw "SHA-256 MISMATCH pada $YtDlpZipPath`: expected $expectedYtZipSha, got $actualYtZipSha"
      }
      Write-Host "  [OK] yt-dlp Zip SHA-256 verified: $actualYtZipSha" -ForegroundColor Green
    }
    $tempBase = if ($env:TEMP -and (Test-Path $env:TEMP)) { $env:TEMP } else { [System.IO.Path]::GetTempPath() }
    $tempYtDlpExtractDir = Join-Path $tempBase ("jettkit-ytdlp-stage-" + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $tempYtDlpExtractDir -Force | Out-Null
    & tar.exe -xf $YtDlpZipPath -C $tempYtDlpExtractDir
    if ($LASTEXITCODE -ne 0) { throw "Gagal mengekstrak $YtDlpZipPath (tar exit=$LASTEXITCODE)" }
    $foundYtExe = Get-ChildItem -Path $tempYtDlpExtractDir -Filter 'yt-dlp.exe' -Recurse | Select-Object -First 1
    if (-not $foundYtExe) { throw "yt-dlp.exe tidak ditemukan di dalam $YtDlpZipPath" }
    $YtDlpPath = $foundYtExe.FullName
  }

  # 1. Resolusi binary sumber
  $ffmpegExe = if ($FfmpegDir) { Join-Path $FfmpegDir 'ffmpeg.exe' } else { Resolve-BinaryPath '' 'FFMPEG_PATH' 'ffmpeg' }
  $ffprobeExe = if ($FfmpegDir) { Join-Path $FfmpegDir 'ffprobe.exe' } else { Resolve-BinaryPath '' 'FFPROBE_PATH' 'ffprobe' }
  $pdfiumDll = Resolve-BinaryPath $PdfiumPath 'PDFIUM_PATH' '' @('D:\tools\pdfium\pdfium.dll')
  $ytDlpExe = Resolve-BinaryPath $YtDlpPath 'YT_DLP_PATH' 'yt-dlp'

  if (-not $ffmpegExe -or -not (Test-Path $ffmpegExe)) { throw "ffmpeg.exe tidak ditemukan." }
  if (-not $ffprobeExe -or -not (Test-Path $ffprobeExe)) { throw "ffprobe.exe tidak ditemukan." }
  if (-not $pdfiumDll -or -not (Test-Path $pdfiumDll)) { throw "pdfium.dll tidak ditemukan." }
  if (-not $ytDlpExe -or -not (Test-Path $ytDlpExe)) { throw "yt-dlp.exe tidak ditemukan." }

  # 2. Deteksi tipe build FFmpeg (shared-DLL + MinGW runtime DLLs vs static)
  $ffmpegFolder = Split-Path $ffmpegExe -Parent
  $sharedDlls = Get-ChildItem -Path $ffmpegFolder -Filter '*.dll' -ErrorAction SilentlyContinue | Where-Object {
    $_.Name -match '^(avcodec|avdevice|avfilter|avformat|avutil|postproc|swresample|swscale)-.*\.dll$' -or
    $_.Name -match '^(libgcc_s_seh|libstdc\+\+|libwinpthread)-.*\.dll$'
  }
  $isSharedBuild = ($sharedDlls.Count -gt 0)

  $ffmpegBytes = (Get-Item $ffmpegExe).Length
  $ffprobeBytes = (Get-Item $ffprobeExe).Length
  $sharedDllBytes = ($sharedDlls | Measure-Object -Property Length -Sum).Sum
  if (-not $sharedDllBytes) { $sharedDllBytes = 0 }
  $ffmpegTotalBytes = $ffmpegBytes + $ffprobeBytes + $sharedDllBytes
  $pdfiumBytes = (Get-Item $pdfiumDll).Length
  $ytDlpBytes = (Get-Item $ytDlpExe).Length
  $grandTotalBytes = $ffmpegTotalBytes + $pdfiumBytes + $ytDlpBytes

  Write-Host ("FFmpeg Profile : {0}" -f $FfmpegProfile)
  Write-Host ("yt-dlp Profile : {0}" -f $YtDlpProfile)
  Write-Host ("FFmpeg  : {0} ({1:N2} MiB)" -f $ffmpegExe, ($ffmpegBytes / 1MB))
  Write-Host ("FFprobe : {0} ({1:N2} MiB)" -f $ffprobeExe, ($ffprobeBytes / 1MB))
  Write-Host ("Build   : {0} (shared/runtime DLLs: {1}, total FFmpeg+FFprobe: {2:N2} MiB)" -f ($(if ($isSharedBuild) { 'Shared-DLL (Optimal)' } else { 'Static (Besar - perlu shared-DLL untuk rilis)' }), $sharedDlls.Count, ($ffmpegTotalBytes / 1MB)))
  Write-Host ("PDFium  : {0} ({1:N2} MiB)" -f $pdfiumDll, ($pdfiumBytes / 1MB))
  Write-Host ("yt-dlp  : {0} ({1:N2} MiB)" -f $ytDlpExe, ($ytDlpBytes / 1MB))
  Write-Host ("Total uncompressed sidecars: {0:N2} MiB" -f ($grandTotalBytes / 1MB))

  if (-not $isSharedBuild -and ($ffmpegTotalBytes / 1MB) -gt 180) {
    Write-Warning "FFmpeg saat ini adalah build STATIC (>180 MiB). Gunakan custom-minimal atau BtbN shared-DLL via -FfmpegDir / -FfmpegZipPath."
  }

  # 3. Validasi seluruh codec v1.0 (H.264, H.265, VP9, AAC, MP3, Opus, Vorbis, FLAC, WAV) + HW acceleration
  Write-Host "`nMemvalidasi encoder wajib FFmpeg (H.264, H.265, VP9, AAC, MP3, Opus, Vorbis, FLAC, WAV)..."
  $encodersOutput = (& $ffmpegExe -hide_banner -encoders 2>&1) -join "`n"
  $requiredEncoders = @(
    @{ Name = 'H.264 (libx264)'; Pattern = '\blibx264\b' },
    @{ Name = 'H.265 (libx265)'; Pattern = '\blibx265\b' },
    @{ Name = 'VP9 (libvpx-vp9)'; Pattern = '\blibvpx-vp9\b' },
    @{ Name = 'AAC (aac)'; Pattern = '\baac\b' },
    @{ Name = 'MP3 (libmp3lame)'; Pattern = '\blibmp3lame\b' },
    @{ Name = 'Opus (libopus)'; Pattern = '\blibopus\b' },
    @{ Name = 'Vorbis (libvorbis)'; Pattern = '\blibvorbis\b' },
    @{ Name = 'FLAC (flac)'; Pattern = '\bflac\b' },
    @{ Name = 'WAV (pcm_s16le)'; Pattern = '\bpcm_s16le\b' }
  )

  $missingEncoders = @()
  foreach ($enc in $requiredEncoders) {
    if ($encodersOutput -match $enc.Pattern) {
      Write-Host "  [OK] $($enc.Name)"
    } else {
      Write-Host "  [MISSING] $($enc.Name)" -ForegroundColor Red
      $missingEncoders += $enc.Name
    }
  }

  Write-Host "`nMemeriksa dukungan encoder Hardware Acceleration (NVENC, QSV, AMF)..."
  $hwEncoders = @(
    @{ Name = 'NVIDIA NVENC H.264 (h264_nvenc)'; Pattern = '\bh264_nvenc\b' },
    @{ Name = 'NVIDIA NVENC H.265 (hevc_nvenc)'; Pattern = '\bhevc_nvenc\b' },
    @{ Name = 'Intel QSV H.264 (h264_qsv)'; Pattern = '\bh264_qsv\b' },
    @{ Name = 'Intel QSV H.265 (hevc_qsv)'; Pattern = '\bhevc_qsv\b' },
    @{ Name = 'AMD AMF H.264 (h264_amf)'; Pattern = '\bh264_amf\b' },
    @{ Name = 'AMD AMF H.265 (hevc_amf)'; Pattern = '\bhevc_amf\b' }
  )
  foreach ($hw in $hwEncoders) {
    if ($encodersOutput -match $hw.Pattern) {
      Write-Host "  [OK] $($hw.Name)"
    } else {
      Write-Host "  [UNAVAILABLE] $($hw.Name)" -ForegroundColor Yellow
    }
  }

  if ($missingEncoders.Count -gt 0) {
    throw "Encoder wajib tidak lengkap: $($missingEncoders -join ', ')"
  }

  if ($ValidateOnly) {
    Write-Host "`n[OK] Mode -ValidateOnly selesai. Tidak ada file yang disalin."
    exit 0
  }

  # 4. Bersihkan staging lama agar tidak ada DLL sisa dari profil berbeda, lalu salin sidecar + buat SHA256SUMS.txt
  New-Item -ItemType Directory -Path $StagingDir -Force | Out-Null
  Get-ChildItem -Path $StagingDir -File -ErrorAction SilentlyContinue | Where-Object {
    $_.Name -match '\.(exe|dll)$' -or $_.Name -eq 'SHA256SUMS.txt'
  } | Remove-Item -Force -ErrorAction SilentlyContinue

  $stagedFiles = @()

  Copy-Item -Path $ffmpegExe -Destination (Join-Path $StagingDir 'ffmpeg.exe') -Force
  $stagedFiles += (Join-Path $StagingDir 'ffmpeg.exe')

  Copy-Item -Path $ffprobeExe -Destination (Join-Path $StagingDir 'ffprobe.exe') -Force
  $stagedFiles += (Join-Path $StagingDir 'ffprobe.exe')

  foreach ($dll in $sharedDlls) {
    $dest = Join-Path $StagingDir $dll.Name
    Copy-Item -Path $dll.FullName -Destination $dest -Force
    $stagedFiles += $dest
  }

  Copy-Item -Path $pdfiumDll -Destination (Join-Path $StagingDir 'pdfium.dll') -Force
  $stagedFiles += (Join-Path $StagingDir 'pdfium.dll')

  Copy-Item -Path $ytDlpExe -Destination (Join-Path $StagingDir 'yt-dlp.exe') -Force
  $stagedFiles += (Join-Path $StagingDir 'yt-dlp.exe')

  $checksumLines = foreach ($file in $stagedFiles | Sort-Object) {
    $hash = Get-Sha256Hex $file
    "$hash  $(Split-Path $file -Leaf)"
  }

  $checksumPath = Join-Path $StagingDir 'SHA256SUMS.txt'
  $checksumLines | Set-Content -Path $checksumPath -Encoding ASCII

  # 5. Verifikasi eksekusi terisolasi (tanpa PATH global) untuk memastikan seluruh shared + MinGW DLL & yt-dlp mandiri
  Write-Host "`nMemverifikasi eksekusi terisolasi ffmpeg.exe, ffprobe.exe & yt-dlp.exe dari $StagingDir (PATH kosong)..."
  foreach ($binSpec in @(
    @{ Name = 'ffmpeg.exe'; Args = '-version' },
    @{ Name = 'ffprobe.exe'; Args = '-version' },
    @{ Name = 'yt-dlp.exe'; Args = '--ignore-config --version' }
  )) {
    $binName = $binSpec.Name
    $binPath = Join-Path $StagingDir $binName
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $binPath
    $psi.Arguments = $binSpec.Args
    $psi.WorkingDirectory = $StagingDir
    $psi.UseShellExecute = $false
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.CreateNoWindow = $true
    $psi.EnvironmentVariables['PATH'] = ''
    $proc = [System.Diagnostics.Process]::Start($psi)
    $stdout = $proc.StandardOutput.ReadToEnd()
    $stderr = $proc.StandardError.ReadToEnd()
    $proc.WaitForExit(20000) | Out-Null
    if (-not $proc.HasExited) {
      $proc.Kill()
      throw "Verifikasi terisolasi $binName timeout (>20s)."
    }
    if ($proc.ExitCode -ne 0) {
      throw "Verifikasi terisolasi $binName gagal (exit code $($proc.ExitCode), kemungkinan shared/runtime DLL kurang): $stderr"
    }
    $firstLine = ($stdout -split "`r?`n")[0]
    Write-Host "  [OK] $binName (isolated): $firstLine"
  }

  Write-Host "`n[OK] Staging selesai di $StagingDir ($($stagedFiles.Count) file, ffmpeg=$FfmpegProfile, ytdlp=$YtDlpProfile) + SHA256SUMS.txt dibuat."
} finally {
  if ($tempExtractDir -and (Test-Path $tempExtractDir)) {
    Remove-Item -Path $tempExtractDir -Recurse -Force -ErrorAction SilentlyContinue
  }
  if ($tempYtDlpExtractDir -and (Test-Path $tempYtDlpExtractDir)) {
    Remove-Item -Path $tempYtDlpExtractDir -Recurse -Force -ErrorAction SilentlyContinue
  }
}
