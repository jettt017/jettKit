<#
.SYNOPSIS
  Automated functional smoke tests for JettKit Custom Minimal yt-dlp.exe under STRIPPED PATH
  (C:\Windows\System32;C:\Windows only — proving 0 missing DLLs and 0 dependency on host Python/PATH).
  Tests:
    1. --ignore-config --version (exact version match + 5x startup median latency)
    2. --ignore-config --help (exit 0)
    3. Deterministic local HTTP server download (127.0.0.1) + SHA-256 byte-for-byte match
    4. Live public YouTube --dump-single-json probe (honestly distinguishes LIVE_PASS vs DATACENTER_IP_BOT_CHECK)
#>

param(
  [Parameter(Mandatory = $true)]
  [string]$ExePath,
  [Parameter(Mandatory = $true)]
  [string]$ExpectedVersion,
  [Parameter(Mandatory = $true)]
  [string]$ReportPath
)

$ErrorActionPreference = 'Stop'

if (-not (Test-Path $ExePath)) {
  throw "yt-dlp.exe not found at $ExePath"
}

function Get-Sha256Hex([string]$Path) {
  $sha = [System.Security.Cryptography.SHA256]::Create()
  try {
    $fs = [System.IO.File]::OpenRead($Path)
    try { return ([System.BitConverter]::ToString($sha.ComputeHash($fs)) -replace '-', '').ToLowerInvariant() }
    finally { $fs.Dispose() }
  } finally { $sha.Dispose() }
}

function Invoke-StrippedPathProcess {
  param(
    [string]$FilePath,
    [string]$Arguments,
    [int]$TimeoutMs = 30000
  )
  $psi = New-Object System.Diagnostics.ProcessStartInfo
  $psi.FileName = $FilePath
  $psi.Arguments = $Arguments
  $psi.UseShellExecute = $false
  $psi.CreateNoWindow = $true
  $psi.RedirectStandardOutput = $true
  $psi.RedirectStandardError = $true
  # Strict stripped PATH: only Windows system directories (no Python, no MSYS2, no dev tools)
  $psi.EnvironmentVariables['PATH'] = "$env:SystemRoot\System32;$env:SystemRoot"

  $sw = [System.Diagnostics.Stopwatch]::StartNew()
  $proc = [System.Diagnostics.Process]::Start($psi)
  $stdoutTask = $proc.StandardOutput.ReadToEndAsync()
  $stderrTask = $proc.StandardError.ReadToEndAsync()
  $exited = $proc.WaitForExit($TimeoutMs)
  if (-not $exited) {
    try { $proc.Kill() } catch {}
    $sw.Stop()
    return [ordered]@{
      exitCode = -1
      timedOut = $true
      elapsedMs = [math]::Round($sw.Elapsed.TotalMilliseconds, 2)
      stdout = ''
      stderr = "Timed out after $TimeoutMs ms"
    }
  }
  $sw.Stop()
  return [ordered]@{
    exitCode = $proc.ExitCode
    timedOut = $false
    elapsedMs = [math]::Round($sw.Elapsed.TotalMilliseconds, 2)
    stdout = $stdoutTask.Result
    stderr = $stderrTask.Result
  }
}

Write-Host "=================================================================="
Write-Host "  Stripped-PATH Functional Smoke Tests for Custom Minimal yt-dlp"
Write-Host "  Binary          : $ExePath"
Write-Host "  Expected Version: $ExpectedVersion"
Write-Host "  Stripped PATH   : $env:SystemRoot\System32;$env:SystemRoot"
Write-Host "=================================================================="

$failures = 0

# Test 1: --version (5 runs for median startup latency)
Write-Host "`n[1/4] Testing --ignore-config --version (5 runs)..."
$startupRuns = @()
$reportedVersion = ''
for ($i = 0; $i -lt 5; $i++) {
  $res = Invoke-StrippedPathProcess -FilePath $ExePath -Arguments '--ignore-config --version'
  if ($res.exitCode -ne 0) {
    Write-Host "  [FAIL] --version run #$($i+1) exited $($res.exitCode): $($res.stderr)" -ForegroundColor Red
    $failures++
  } else {
    $reportedVersion = $res.stdout.Trim()
    $startupRuns += $res.elapsedMs
  }
}
$sortedRuns = $startupRuns | Sort-Object
$medianStartupMs = if ($sortedRuns.Count -ge 3) { $sortedRuns[[math]::Floor($sortedRuns.Count / 2)] } elseif ($sortedRuns.Count -gt 0) { $sortedRuns[0] } else { -1 }
if ($reportedVersion -ne $ExpectedVersion) {
  Write-Host "  [FAIL] Version mismatch: expected '$ExpectedVersion', got '$reportedVersion'" -ForegroundColor Red
  $failures++
} else {
  Write-Host "  [PASS] Version=$reportedVersion | Startup median=$medianStartupMs ms (runs: $($startupRuns -join ', '))" -ForegroundColor Green
}

# Test 2: --help
Write-Host "`n[2/4] Testing --ignore-config --help..."
$helpRes = Invoke-StrippedPathProcess -FilePath $ExePath -Arguments '--ignore-config --help'
if ($helpRes.exitCode -ne 0 -or $helpRes.stdout -notmatch 'Usage:') {
  Write-Host "  [FAIL] --help failed (exit=$($helpRes.exitCode))" -ForegroundColor Red
  $failures++
} else {
  Write-Host "  [PASS] --help succeeded ($($helpRes.elapsedMs) ms)" -ForegroundColor Green
}

# Test 3: Deterministic Local HTTP Download + Byte-for-Byte SHA-256 Match
Write-Host "`n[3/4] Testing deterministic local HTTP download (127.0.0.1)..."
$smokeTmp = Join-Path ([System.IO.Path]::GetTempPath()) ("jettkit-ytdlp-smoke-" + [guid]::NewGuid().ToString('N').Substring(0, 8))
New-Item -ItemType Directory -Path $smokeTmp -Force | Out-Null
$localHttpPass = $false
$localHttpNote = ''
try {
  # Create synthetic 256 KiB payload with MP4 ftyp header so yt-dlp generic HTTP downloader accepts it cleanly
  $payloadPath = Join-Path $smokeTmp 'source-sample.mp4'
  $bytes = New-Object byte[] (256 * 1024)
  $rng = [System.Random]::new(42)
  $rng.NextBytes($bytes)
  # Standard MP4 ftyp box header (20 bytes)
  $ftyp = [byte[]]@(0x00,0x00,0x00,0x14, 0x66,0x74,0x79,0x70, 0x69,0x73,0x6F,0x6D, 0x00,0x00,0x02,0x00, 0x69,0x73,0x6F,0x6D)
  [Array]::Copy($ftyp, 0, $bytes, 0, $ftyp.Length)
  [System.IO.File]::WriteAllBytes($payloadPath, $bytes)
  $expectedPayloadSha = Get-Sha256Hex $payloadPath

  # Pick an ephemeral TCP port and start a tiny single-file HttpListener in a background PowerShell runspace
  $tcp = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, 0)
  $tcp.Start()
  $port = ([System.Net.IPEndPoint]$tcp.LocalEndpoint).Port
  $tcp.Stop()

  $serverScript = {
    param($port, $payloadPath)
    $listener = [System.Net.HttpListener]::new()
    $listener.Prefixes.Add("http://127.0.0.1:$port/")
    $listener.Start()
    try {
      $data = [System.IO.File]::ReadAllBytes($payloadPath)
      $deadline = (Get-Date).AddSeconds(25)
      while ((Get-Date) -lt $deadline) {
        $async = $listener.BeginGetContext($null, $null)
        if ($async.AsyncWaitHandle.WaitOne(500)) {
          $ctx = $listener.EndGetContext($async)
          $ctx.Response.StatusCode = 200
          $ctx.Response.ContentType = 'video/mp4'
          $ctx.Response.ContentLength64 = $data.Length
          if ($ctx.Request.HttpMethod -ne 'HEAD') {
            $ctx.Response.OutputStream.Write($data, 0, $data.Length)
          }
          $ctx.Response.Close()
        }
      }
    } finally {
      $listener.Stop()
      $listener.Close()
    }
  }
  $psSrv = [powershell]::Create().AddScript($serverScript).AddArgument($port).AddArgument($payloadPath)
  $srvHandle = $psSrv.BeginInvoke()
  Start-Sleep -Milliseconds 300

  $dlOut = Join-Path $smokeTmp 'downloaded.mp4'
  $dlArgs = "--ignore-config --no-cookies-from-browser --no-playlist --no-warnings --socket-timeout 10 -o `"$dlOut`" -- http://127.0.0.1:$port/sample.mp4"
  $dlRes = Invoke-StrippedPathProcess -FilePath $ExePath -Arguments $dlArgs -TimeoutMs 25000

  try { $psSrv.Stop(); $psSrv.Dispose() } catch {}

  if ($dlRes.exitCode -eq 0 -and (Test-Path $dlOut)) {
    $actualSha = Get-Sha256Hex $dlOut
    if ($actualSha -eq $expectedPayloadSha) {
      $localHttpPass = $true
      $localHttpNote = "Downloaded 256 KiB from 127.0.0.1:$port in $($dlRes.elapsedMs) ms; SHA-256 matched ($actualSha)"
      Write-Host "  [PASS] $localHttpNote" -ForegroundColor Green
    } else {
      $localHttpNote = "SHA-256 mismatch: expected=$expectedPayloadSha actual=$actualSha"
      Write-Host "  [FAIL] $localHttpNote" -ForegroundColor Red
      $failures++
    }
  } else {
    $localHttpNote = "yt-dlp local HTTP download failed (exit=$($dlRes.exitCode)): $($dlRes.stderr)"
    Write-Host "  [FAIL] $localHttpNote" -ForegroundColor Red
    $failures++
  }
} finally {
  if (Test-Path $smokeTmp) { Remove-Item -Path $smokeTmp -Recurse -Force -ErrorAction SilentlyContinue }
}

# Test 4: Live Public YouTube --dump-single-json (honest handling of Azure/GitHub runner IP bot-check)
Write-Host "`n[4/4] Testing live public YouTube --dump-single-json (https://www.youtube.com/watch?v=jNQXAC9IVRw)..."
$ytUrl = 'https://www.youtube.com/watch?v=jNQXAC9IVRw'
$ytArgs = "--ignore-config --no-cookies-from-browser --no-playlist --dump-single-json --no-warnings --socket-timeout 15 -- $ytUrl"
$ytRes = Invoke-StrippedPathProcess -FilePath $ExePath -Arguments $ytArgs -TimeoutMs 35000
$ytStatus = 'FAILED'
$ytTitle = ''
$ytFormats = 0
$ytNote = ''
if ($ytRes.exitCode -eq 0 -and -not [string]::IsNullOrWhiteSpace($ytRes.stdout)) {
  try {
    $parsed = $ytRes.stdout | ConvertFrom-Json
    $ytTitle = [string]$parsed.title
    $ytFormats = @($parsed.formats).Count
    $ytStatus = 'LIVE_YOUTUBE_PASS'
    $ytNote = "Title='$ytTitle', formats=$ytFormats, latency=$($ytRes.elapsedMs) ms"
    Write-Host "  [PASS] $ytNote" -ForegroundColor Green
  } catch {
    $ytStatus = 'PARSE_ERROR'
    $ytNote = "JSON parse error: $($_.Exception.Message)"
    Write-Host "  [FAIL] $ytNote" -ForegroundColor Red
    $failures++
  }
} elseif ($ytRes.stderr -match 'Sign in to confirm|bot|429|Too Many Requests') {
  $ytStatus = 'DATACENTER_IP_BOT_CHECK'
  $ytNote = "YouTube returned datacenter IP bot-check on CI runner (expected on Azure IPs; binary executed cleanly with 0 missing DLLs): $($ytRes.stderr.Substring(0, [math]::Min(200, $ytRes.stderr.Length)))"
  Write-Host "  [INFO] $ytNote" -ForegroundColor Yellow
} else {
  $ytStatus = 'LIVE_YOUTUBE_ERROR'
  $ytNote = "Exit=$($ytRes.exitCode): $($ytRes.stderr.Substring(0, [math]::Min(300, $ytRes.stderr.Length)))"
  Write-Host "  [FAIL] $ytNote" -ForegroundColor Red
  $failures++
}

$report = [ordered]@{
  generatedAtUtc = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  exePath = $ExePath
  strippedPath = "$env:SystemRoot\System32;$env:SystemRoot"
  expectedVersion = $ExpectedVersion
  reportedVersion = $reportedVersion
  startupRunsMs = $startupRuns
  startupMedianMs = $medianStartupMs
  helpExitCode = $helpRes.exitCode
  localHttpDownload = [ordered]@{
    passed = $localHttpPass
    note = $localHttpNote
  }
  liveYoutubeAnalysis = [ordered]@{
    url = $ytUrl
    status = $ytStatus
    title = $ytTitle
    formatCount = $ytFormats
    latencyMs = $ytRes.elapsedMs
    note = $ytNote
  }
  totalFailures = $failures
  verdict = if ($failures -eq 0) { 'PASSED' } else { 'FAILED' }
}

$reportDir = Split-Path -Parent $ReportPath
if ($reportDir) { New-Item -ItemType Directory -Path $reportDir -Force | Out-Null }
$report | ConvertTo-Json -Depth 10 | Set-Content -Path $ReportPath -Encoding UTF8

Write-Host "`nSmoke Test Verdict: $($report.verdict) (failures=$failures)"
if ($failures -gt 0) { exit 1 }
exit 0
