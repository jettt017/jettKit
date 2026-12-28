<#
.SYNOPSIS
  Comprehensive isolated-PATH smoke test for JettKit Custom Minimal FFmpeg & FFprobe (Windows x64).
  Verifies GPLv3/non-nonfree buildconf, zero missing DLLs under clean Windows PATH,
  every required encoder/decoder/muxer/demuxer/filter from docs/FFMPEG_COMPATIBILITY_MATRIX.md,
  and real encode/decode/probe operations.
#>

param(
  [Parameter(Mandatory = $true)]
  [string]$BinDir
)

$ErrorActionPreference = 'Stop'

$resolvedBin = (Resolve-Path $BinDir).Path
$ffmpeg = Join-Path $resolvedBin 'ffmpeg.exe'
$ffprobe = Join-Path $resolvedBin 'ffprobe.exe'

if (-not (Test-Path $ffmpeg)) { throw "Missing ffmpeg.exe at $ffmpeg" }
if (-not (Test-Path $ffprobe)) { throw "Missing ffprobe.exe at $ffprobe" }

$tempBase = if ($env:TEMP -and (Test-Path $env:TEMP)) { $env:TEMP } else { [System.IO.Path]::GetTempPath() }
$workDir = Join-Path $tempBase ("jettkit-ffmpeg-smoke-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $workDir -Force | Out-Null

function Invoke-Isolated([string]$exe, [string]$arguments) {
  $psi = New-Object System.Diagnostics.ProcessStartInfo
  $psi.FileName = $exe
  $psi.Arguments = $arguments
  $psi.WorkingDirectory = $workDir
  $psi.UseShellExecute = $false
  $psi.RedirectStandardOutput = $true
  $psi.RedirectStandardError = $true
  $psi.CreateNoWindow = $true
  # Strict isolated PATH: ONLY Windows system directories (no MSYS2/MinGW/system ffmpeg)
  $psi.EnvironmentVariables['PATH'] = "$env:SystemRoot\System32;$env:SystemRoot"

  $proc = [System.Diagnostics.Process]::Start($psi)
  $stdoutTask = $proc.StandardOutput.ReadToEndAsync()
  $stderrTask = $proc.StandardError.ReadToEndAsync()
  if (-not $proc.WaitForExit(60000)) {
    try { $proc.Kill() } catch {}
    throw "Timed out running: $exe $arguments"
  }
  $stdout = $stdoutTask.GetAwaiter().GetResult()
  $stderr = $stderrTask.GetAwaiter().GetResult()
  return [PSCustomObject]@{
    ExitCode = $proc.ExitCode
    StdOut   = $stdout
    StdErr   = $stderr
    Combined = ($stdout + "`n" + $stderr)
  }
}

$failures = 0
function Assert-Pass([bool]$condition, [string]$label, [string]$detail = '') {
  if ($condition) {
    Write-Host "  [PASS] $label" -ForegroundColor Green
  } else {
    Write-Host "  [FAIL] $label $detail" -ForegroundColor Red
    $script:failures++
  }
}

try {
  Write-Host "=================================================================="
  Write-Host "  JettKit Minimal FFmpeg Isolated-PATH Smoke Test"
  Write-Host "=================================================================="
  Write-Host "BinDir : $resolvedBin"

  # 1. Version & isolated DLL loading
  $ver = Invoke-Isolated $ffmpeg '-version'
  Assert-Pass ($ver.ExitCode -eq 0) 'ffmpeg.exe -version exits 0 under isolated PATH' "exit=$($ver.ExitCode)"
  $pver = Invoke-Isolated $ffprobe '-version'
  Assert-Pass ($pver.ExitCode -eq 0) 'ffprobe.exe -version exits 0 under isolated PATH' "exit=$($pver.ExitCode)"

  # 2. License & buildconf compliance
  $bc = Invoke-Isolated $ffmpeg '-buildconf'
  Assert-Pass ($bc.ExitCode -eq 0) 'ffmpeg.exe -buildconf exits 0'
  Assert-Pass ($bc.Combined -match '--enable-gpl') 'buildconf contains --enable-gpl'
  Assert-Pass ($bc.Combined -match '--enable-version3') 'buildconf contains --enable-version3'
  Assert-Pass ($bc.Combined -notmatch '--enable-nonfree') 'buildconf does NOT contain --enable-nonfree'

  # 3. Required encoders
  Write-Host "`n--- Checking Encoders ---"
  $enc = (Invoke-Isolated $ffmpeg '-hide_banner -encoders').Combined
  $requiredEncoders = @(
    'libx264', 'libx265', 'libvpx-vp9',
    'h264_nvenc', 'hevc_nvenc',
    'h264_qsv', 'hevc_qsv', 'vp9_qsv',
    'h264_amf', 'hevc_amf',
    'aac', 'libmp3lame', 'libopus', 'libvorbis', 'flac', 'pcm_s16le'
  )
  foreach ($e in $requiredEncoders) {
    Assert-Pass ($enc -match "(?m)\s$([regex]::Escape($e))\s") "Encoder registered: $e"
  }

  # 4. Required decoders
  Write-Host "`n--- Checking Decoders ---"
  $dec = (Invoke-Isolated $ffmpeg '-hide_banner -decoders').Combined
  $requiredDecoders = @('h264', 'hevc', 'vp9', 'libdav1d', 'aac', 'mp3', 'opus', 'vorbis', 'flac', 'png', 'mjpeg')
  foreach ($d in $requiredDecoders) {
    Assert-Pass ($dec -match "(?m)\s$([regex]::Escape($d))\s") "Decoder registered: $d"
  }

  # 5. Required muxers & demuxers
  Write-Host "`n--- Checking Muxers & Demuxers ---"
  $mux = (Invoke-Isolated $ffmpeg '-hide_banner -muxers').Combined
  foreach ($m in @('mp4', 'mov', 'matroska', 'webm', 'ipod', 'mp3', 'wav', 'flac', 'ogg', 'opus', 'null')) {
    Assert-Pass ($mux -match "(?m)\s$([regex]::Escape($m))(\s|,)") "Muxer registered: $m"
  }
  $demux = (Invoke-Isolated $ffmpeg '-hide_banner -demuxers').Combined
  foreach ($dm in @('mov', 'matroska', 'avi', 'flv', 'asf', 'mp3', 'wav', 'flac', 'aac', 'ogg', 'concat', 'lavfi')) {
    Assert-Pass ($demux -match "(?m)\s$([regex]::Escape($dm))(\s|,)") "Demuxer registered: $dm"
  }

  # 6. Required filters
  Write-Host "`n--- Checking Filters ---"
  $flt = (Invoke-Isolated $ffmpeg '-hide_banner -filters').Combined
  $requiredFilters = @(
    'scale', 'pad', 'setsar', 'fps', 'format',
    'aresample', 'aformat', 'anullsrc', 'atrim', 'asetpts',
    'concat', 'loudnorm', 'testsrc', 'testsrc2', 'color', 'sine'
  )
  foreach ($f in $requiredFilters) {
    Assert-Pass ($flt -match "(?m)\s$([regex]::Escape($f))\s") "Filter registered: $f"
  }

  # 7. Real encode / decode / filter / ffprobe tests
  Write-Host "`n--- Running Real Encode/Decode/Probe Tests ---"

  # 7a. H.264 + AAC MP4
  $mp4H264 = Join-Path $workDir 'test_h264.mp4'
  $r = Invoke-Isolated $ffmpeg "-y -hide_banner -loglevel error -f lavfi -i testsrc2=size=320x240:rate=24:duration=1 -f lavfi -i sine=frequency=440:sample_rate=48000:duration=1 -c:v libx264 -preset veryfast -crf 25 -pix_fmt yuv420p -c:a aac -b:a 128k -movflags +faststart `"$mp4H264`""
  Assert-Pass ($r.ExitCode -eq 0 -and (Test-Path $mp4H264) -and (Get-Item $mp4H264).Length -gt 1000) 'Encode H.264 + AAC MP4 (lavfi)' $r.StdErr

  # 7b. FFprobe JSON on H.264 MP4
  $pr = Invoke-Isolated $ffprobe "-v error -print_format json -show_format -show_streams `"$mp4H264`""
  $probeOk = $false
  if ($pr.ExitCode -eq 0) {
    try {
      $pj = $pr.StdOut | ConvertFrom-Json
      $vStream = $pj.streams | Where-Object { $_.codec_type -eq 'video' } | Select-Object -First 1
      $aStream = $pj.streams | Where-Object { $_.codec_type -eq 'audio' } | Select-Object -First 1
      $probeOk = ($vStream.codec_name -eq 'h264' -and $aStream.codec_name -eq 'aac' -and $vStream.width -eq 320)
    } catch { $probeOk = $false }
  }
  Assert-Pass $probeOk 'FFprobe JSON inspection on H.264+AAC MP4' $pr.StdErr

  # 7c. H.265 MP4
  $mp4Hevc = Join-Path $workDir 'test_hevc.mp4'
  $r = Invoke-Isolated $ffmpeg "-y -hide_banner -loglevel error -i `"$mp4H264`" -c:v libx265 -preset ultrafast -crf 28 -pix_fmt yuv420p -an -movflags +faststart `"$mp4Hevc`""
  Assert-Pass ($r.ExitCode -eq 0 -and (Test-Path $mp4Hevc) -and (Get-Item $mp4Hevc).Length -gt 500) 'Transcode H.265/HEVC MP4 (libx265)' $r.StdErr

  # 7d. VP9 + Opus WebM
  $webm = Join-Path $workDir 'test_vp9.webm'
  $r = Invoke-Isolated $ffmpeg "-y -hide_banner -loglevel error -i `"$mp4H264`" -c:v libvpx-vp9 -crf 35 -b:v 0 -deadline realtime -cpu-used 8 -c:a libopus -b:a 96k `"$webm`""
  Assert-Pass ($r.ExitCode -eq 0 -and (Test-Path $webm) -and (Get-Item $webm).Length -gt 500) 'Transcode VP9 + Opus WebM (libvpx-vp9 + libopus)' $r.StdErr

  # 7e. Audio: MP3, OGG Vorbis, FLAC, WAV, loudnorm
  $mp3 = Join-Path $workDir 'test.mp3'
  $r = Invoke-Isolated $ffmpeg "-y -hide_banner -loglevel error -i `"$mp4H264`" -vn -af loudnorm -c:a libmp3lame -b:a 128k `"$mp3`""
  Assert-Pass ($r.ExitCode -eq 0 -and (Test-Path $mp3) -and (Get-Item $mp3).Length -gt 500) 'Extract MP3 with loudnorm (libmp3lame)' $r.StdErr

  $ogg = Join-Path $workDir 'test.ogg'
  $r = Invoke-Isolated $ffmpeg "-y -hide_banner -loglevel error -i `"$mp4H264`" -vn -c:a libvorbis -b:a 128k `"$ogg`""
  Assert-Pass ($r.ExitCode -eq 0 -and (Test-Path $ogg) -and (Get-Item $ogg).Length -gt 500) 'Extract OGG Vorbis (libvorbis)' $r.StdErr

  $flac = Join-Path $workDir 'test.flac'
  $r = Invoke-Isolated $ffmpeg "-y -hide_banner -loglevel error -i `"$mp4H264`" -vn -c:a flac `"$flac`""
  Assert-Pass ($r.ExitCode -eq 0 -and (Test-Path $flac) -and (Get-Item $flac).Length -gt 500) 'Extract FLAC (native flac)' $r.StdErr

  $wav = Join-Path $workDir 'test.wav'
  $r = Invoke-Isolated $ffmpeg "-y -hide_banner -loglevel error -i `"$mp4H264`" -vn -c:a pcm_s16le `"$wav`""
  Assert-Pass ($r.ExitCode -eq 0 -and (Test-Path $wav) -and (Get-Item $wav).Length -gt 500) 'Extract WAV (pcm_s16le)' $r.StdErr

  # 7f. Filter complex: scale + concat
  $merged = Join-Path $workDir 'test_concat.mp4'
  $r = Invoke-Isolated $ffmpeg "-y -hide_banner -loglevel error -i `"$mp4H264`" -i `"$mp4H264`" -filter_complex `"[0:v]scale=160:120,setsar=1,format=yuv420p[v0];[1:v]scale=160:120,setsar=1,format=yuv420p[v1];[v0][0:a][v1][1:a]concat=n=2:v=1:a=1[outv][outa]`" -map `"[outv]`" -map `"[outa]`" -c:v libx264 -preset ultrafast -c:a aac `"$merged`""
  Assert-Pass ($r.ExitCode -eq 0 -and (Test-Path $merged) -and (Get-Item $merged).Length -gt 1000) 'Filter complex scale + concat merge' $r.StdErr

  # 7g. Decode verification to null
  $r = Invoke-Isolated $ffmpeg "-hide_banner -loglevel error -i `"$webm`" -f null -"
  Assert-Pass ($r.ExitCode -eq 0) 'Decode WebM (VP9+Opus) to null' $r.StdErr

  Write-Host "`n=================================================================="
  Write-Host "  Smoke Test Failures: $failures"
  Write-Host "=================================================================="

  if ($failures -gt 0) { exit 1 }
  exit 0
} finally {
  if (Test-Path $workDir) {
    Remove-Item -Path $workDir -Recurse -Force -ErrorAction SilentlyContinue
  }
}
