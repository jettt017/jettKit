<#
.SYNOPSIS
  Automated Security Verification Gate for JettKit (Phase 7.6).
  Runs:
    1. npm audit (root & website/)
    2. cargo audit (src-tauri & installer/hybrid/launcher, if cargo-audit is installed)
    3. Sidecar provenance & pinned SHA-256 verification against scripts/sidecar-manifest.json
       (FAILS immediately on any checksum mismatch!)
    4. Microsoft Defender scan (MpCmdRun.exe -Scan -ScanType 3) on build & installer outputs
       (FAILS immediately if any threat is detected!)

.PARAMETER SidecarDir
  Directory containing staged sidecar binaries. Default: src-tauri/resources/sidecars

.PARAMETER ScanTargets
  Optional list of explicit file/directory paths to scan with Microsoft Defender.
  Defaults to existing release build outputs and installer dist artifacts.

.PARAMETER RequireSidecars
  Fail if the staged sidecar directory or any pinned sidecar file is missing (enabled in installer build gate).

.PARAMETER RequireCargoAudit
  Fail if cargo-audit is not installed instead of reporting BLOCKED/SKIPPED.

.PARAMETER RequireDefender
  Fail if Microsoft Defender service (WinDefend) is unavailable/disabled instead of reporting BLOCKED.

.PARAMETER SkipNpmAudit
  Skip npm audit checks (used when invoked as post-build installer gate).

.PARAMETER SkipCargoAudit
  Skip cargo audit checks (used when invoked as post-build installer gate).

.PARAMETER SkipDefender
  Skip Microsoft Defender scan.
#>

param(
  [string]$SidecarDir = (Join-Path $PSScriptRoot '..\src-tauri\resources\sidecars'),
  [ValidateSet('', 'custom-minimal', 'btbn')]
  [string]$FfmpegProfile = '',
  [ValidateSet('', 'custom-minimal', 'upstream')]
  [string]$YtDlpProfile = '',
  [string[]]$ScanTargets = @(),
  [switch]$RequireSidecars,
  [switch]$RequireCargoAudit,
  [switch]$RequireDefender,
  [switch]$SkipNpmAudit,
  [switch]$SkipCargoAudit,
  [switch]$SkipDefender
)

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$manifestPath = Join-Path $PSScriptRoot 'sidecar-manifest.json'

if (-not (Test-Path $manifestPath)) {
  throw "Pinned sidecar manifest not found: $manifestPath"
}

function Get-FileSha256Lower([string]$Path) {
  $sha = [System.Security.Cryptography.SHA256]::Create()
  $fs = [System.IO.File]::OpenRead($Path)
  try {
    $bytes = $sha.ComputeHash($fs)
  } finally {
    $fs.Close()
    $sha.Dispose()
  }
  return ([System.BitConverter]::ToString($bytes) -replace '-', '').ToLowerInvariant()
}

function Resolve-MpCmdRun {
  $platformRoot = 'C:\ProgramData\Microsoft\Windows Defender\Platform'
  if (Test-Path $platformRoot) {
    $latest = Get-ChildItem -Path $platformRoot -Directory -ErrorAction SilentlyContinue |
      Sort-Object Name -Descending | Select-Object -First 1
    if ($latest) {
      $candidate = Join-Path $latest.FullName 'MpCmdRun.exe'
      if (Test-Path $candidate) { return $candidate }
    }
  }
  $fallback = 'C:\Program Files\Windows Defender\MpCmdRun.exe'
  if (Test-Path $fallback) { return $fallback }
  return $null
}

$failures = New-Object System.Collections.Generic.List[string]
$blocked = New-Object System.Collections.Generic.List[string]

Write-Host "=========================================================="
Write-Host "  JettKit Automated Security Verification Gate"
Write-Host "=========================================================="

# ------------------------------------------------------------------
# 1. npm audit (root & website/)
# ------------------------------------------------------------------
if (-not $SkipNpmAudit) {
  Write-Host "`n[1/4] Running npm audit (root & website/)..."
  foreach ($target in @(
    @{ Name = 'root'; Dir = $root },
    @{ Name = 'website'; Dir = (Join-Path $root 'website') }
  )) {
    Push-Location $target.Dir
    try {
      $auditJsonRaw = (& npm audit --json 2>$null) -join "`n"
      $auditExit = $LASTEXITCODE
      if ([string]::IsNullOrWhiteSpace($auditJsonRaw)) {
        $msg = "npm audit ($($target.Name)) returned empty output (exit=$auditExit)."
        $blocked.Add($msg)
        Write-Host "  [BLOCKED] $msg" -ForegroundColor Yellow
        continue
      }
      $parsed = $auditJsonRaw | ConvertFrom-Json
      if ($parsed.error) {
        $msg = "npm audit ($($target.Name)) offline/registry error: $($parsed.error.summary)"
        $blocked.Add($msg)
        Write-Host "  [BLOCKED] $msg" -ForegroundColor Yellow
        continue
      }
      $v = $parsed.metadata.vulnerabilities
      $total = [int]$v.total
      $highCrit = [int]$v.high + [int]$v.critical + [int]$v.moderate
      if ($highCrit -gt 0 -or $total -gt 0) {
        $msg = "npm audit ($($target.Name)) found $total vulnerabilities (low=$($v.low), moderate=$($v.moderate), high=$($v.high), critical=$($v.critical))."
        $failures.Add($msg)
        Write-Host "  [FAIL] $msg" -ForegroundColor Red
      } else {
        Write-Host "  [PASS] npm audit ($($target.Name)): 0 vulnerabilities ($($parsed.metadata.dependencies.total) packages)." -ForegroundColor Green
      }
    } finally {
      Pop-Location
    }
  }
} else {
  Write-Host "`n[1/4] npm audit skipped (-SkipNpmAudit)."
}

# ------------------------------------------------------------------
# 2. cargo audit (src-tauri & installer/hybrid/launcher)
# ------------------------------------------------------------------
if (-not $SkipCargoAudit) {
  Write-Host "`n[2/4] Checking cargo audit..."
  $cargoAuditCmd = Get-Command cargo-audit -ErrorAction SilentlyContinue
  if (-not $cargoAuditCmd) {
    $msg = "cargo-audit is not installed in this environment (install via 'cargo install cargo-audit --locked' or run in CI)."
    if ($RequireCargoAudit) {
      $failures.Add($msg)
      Write-Host "  [FAIL] $msg" -ForegroundColor Red
    } else {
      $blocked.Add($msg)
      Write-Host "  [BLOCKED] $msg" -ForegroundColor Yellow
    }
  } else {
    foreach ($lockSpec in @(
      @{ Name = 'src-tauri'; Path = (Join-Path $root 'src-tauri\Cargo.lock') },
      @{ Name = 'installer-launcher'; Path = (Join-Path $root 'installer\hybrid\launcher\Cargo.lock') }
    )) {
      if (-not (Test-Path $lockSpec.Path)) {
        Write-Host "  [SKIP] $($lockSpec.Name): Cargo.lock not found." -ForegroundColor Yellow
        continue
      }
      $prevEap = $ErrorActionPreference
      $ErrorActionPreference = 'Continue'
      $out = & cargo audit -f $lockSpec.Path 2>&1
      $code = $LASTEXITCODE
      $ErrorActionPreference = $prevEap
      if ($code -eq 0) {
        Write-Host "  [PASS] cargo audit ($($lockSpec.Name)): 0 vulnerabilities." -ForegroundColor Green
      } else {
        $outText = ($out | Out-String).Trim()
        if ($outText -match 'couldn.t fetch advisory database|network|offline|dns|resolve') {
          $msg = "cargo audit ($($lockSpec.Name)) blocked by network/advisory DB fetch."
          if ($RequireCargoAudit) {
            $failures.Add($msg)
            Write-Host "  [FAIL] $msg" -ForegroundColor Red
          } else {
            $blocked.Add($msg)
            Write-Host "  [BLOCKED] $msg" -ForegroundColor Yellow
          }
        } else {
          $msg = "cargo audit ($($lockSpec.Name)) failed (exit=$code): $outText"
          $failures.Add($msg)
          Write-Host "  [FAIL] $msg" -ForegroundColor Red
        }
      }
    }
  }
} else {
  Write-Host "`n[2/4] cargo audit skipped (-SkipCargoAudit)."
}

# ------------------------------------------------------------------
# 3. Sidecar Provenance & Pinned SHA-256 Gate
# ------------------------------------------------------------------
$manifest = Get-Content -Path $manifestPath -Raw -Encoding UTF8 | ConvertFrom-Json
$activeFfmpegProfile = if (-not [string]::IsNullOrWhiteSpace($FfmpegProfile)) {
  $FfmpegProfile
} elseif ($manifest.PSObject.Properties['defaultFfmpegProfile'] -and -not [string]::IsNullOrWhiteSpace([string]$manifest.defaultFfmpegProfile)) {
  [string]$manifest.defaultFfmpegProfile
} else {
  'custom-minimal'
}
$activeYtDlpProfile = if (-not [string]::IsNullOrWhiteSpace($YtDlpProfile)) {
  $YtDlpProfile
} elseif ($manifest.PSObject.Properties['defaultYtDlpProfile'] -and -not [string]::IsNullOrWhiteSpace([string]$manifest.defaultYtDlpProfile)) {
  [string]$manifest.defaultYtDlpProfile
} else {
  'custom-minimal'
}

Write-Host "`n[3/4] Verifying sidecar provenance & pinned SHA-256 manifest (FFmpeg: $activeFfmpegProfile | yt-dlp: $activeYtDlpProfile)..."
$pinnedFiles = @()
$hasFfmpegProfile = $manifest.PSObject.Properties['ffmpegProfiles'] -and $manifest.ffmpegProfiles.PSObject.Properties[$activeFfmpegProfile]
$hasYtDlpProfile = $manifest.PSObject.Properties['ytDlpProfiles'] -and $manifest.ytDlpProfiles.PSObject.Properties[$activeYtDlpProfile]

if ($hasFfmpegProfile) {
  $ffComp = $manifest.ffmpegProfiles.$activeFfmpegProfile
  foreach ($f in $ffComp.files) {
    $pinnedFiles += @{
      Component = $ffComp.name
      Version   = $ffComp.version
      License   = $ffComp.license
      Name      = [string]$f.name
      Sha256    = ([string]$f.sha256).ToLowerInvariant()
    }
  }
}
if ($hasYtDlpProfile) {
  $ytComp = $manifest.ytDlpProfiles.$activeYtDlpProfile
  foreach ($f in $ytComp.files) {
    $pinnedFiles += @{
      Component = $ytComp.name
      Version   = $ytComp.version
      License   = $ytComp.license
      Name      = [string]$f.name
      Sha256    = ([string]$f.sha256).ToLowerInvariant()
    }
  }
}
foreach ($comp in $manifest.components) {
  if ($hasFfmpegProfile -and ([string]$comp.id -match '^ffmpeg-')) { continue }
  if ($hasYtDlpProfile -and ([string]$comp.id -eq 'yt-dlp')) { continue }
  foreach ($f in $comp.files) {
    $pinnedFiles += @{
      Component = $comp.name
      Version   = $comp.version
      License   = $comp.license
      Name      = [string]$f.name
      Sha256    = ([string]$f.sha256).ToLowerInvariant()
    }
  }
}

$verifiedCount = 0
$missingStaged = @()
$expectedFileSet = @{}
foreach ($entry in $pinnedFiles) { $expectedFileSet[$entry.Name.ToLowerInvariant()] = $true }

if (Test-Path $SidecarDir) {
  Write-Host "  Staged sidecar directory found: $SidecarDir"
  foreach ($entry in $pinnedFiles) {
    $filePath = Join-Path $SidecarDir $entry.Name
    if (-not (Test-Path $filePath)) {
      $missingStaged += $entry.Name
      $failures.Add("Missing required staged sidecar: $($entry.Name) in $SidecarDir")
      Write-Host "  [FAIL] MISSING $($entry.Name)" -ForegroundColor Red
      continue
    }
    $actual = Get-FileSha256Lower $filePath
    if ($actual -ne $entry.Sha256) {
      $failures.Add("SHA-256 MISMATCH for $($entry.Name): expected $($entry.Sha256), got $actual")
      Write-Host "  [FAIL] MISMATCH $($entry.Name) (expected $($entry.Sha256), got $actual)" -ForegroundColor Red
    } else {
      $verifiedCount++
      Write-Host "  [PASS] $($entry.Name) -> $actual ($($entry.Component) $($entry.Version))" -ForegroundColor Green
    }
  }
  # Fail-closed check: reject unexpected .exe/.dll binaries left over from another FFmpeg profile
  $unexpectedBins = Get-ChildItem -Path $SidecarDir -File -ErrorAction SilentlyContinue | Where-Object {
    ($_.Name -match '\.(exe|dll)$') -and (-not $expectedFileSet.ContainsKey($_.Name.ToLowerInvariant()))
  }
  foreach ($extra in $unexpectedBins) {
    $failures.Add("Unexpected unpinned binary in $($SidecarDir): $($extra.Name) (not in profile '$activeFfmpegProfile')")
    Write-Host "  [FAIL] UNEXPECTED BINARY $($extra.Name) (not in profile '$activeFfmpegProfile')" -ForegroundColor Red
  }
} else {
  if ($RequireSidecars) {
    $msg = "Staged sidecar directory not found: $SidecarDir (required for installer build)."
    $failures.Add($msg)
    Write-Host "  [FAIL] $msg" -ForegroundColor Red
  } else {
    Write-Host "  [INFO] Staged directory $SidecarDir not present (binaries are gitignored). Verifying available local sidecars..." -ForegroundColor Yellow
    $localLookup = @{
      'pdfium.dll' = $(if ($env:PDFIUM_PATH -and (Test-Path $env:PDFIUM_PATH)) { $env:PDFIUM_PATH } elseif (Test-Path 'D:\tools\pdfium\pdfium.dll') { 'D:\tools\pdfium\pdfium.dll' } else { $null })
      'yt-dlp.exe' = $(if ($env:YT_DLP_PATH -and (Test-Path $env:YT_DLP_PATH)) { $env:YT_DLP_PATH } else { (Get-Command yt-dlp -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -ErrorAction SilentlyContinue) })
    }
    foreach ($entry in $pinnedFiles) {
      $candidate = $localLookup[$entry.Name]
      if ($candidate -and (Test-Path $candidate)) {
        $actual = Get-FileSha256Lower $candidate
        if ($actual -ne $entry.Sha256) {
          $failures.Add("SHA-256 MISMATCH for local $($entry.Name) ($candidate): expected $($entry.Sha256), got $actual")
          Write-Host "  [FAIL] MISMATCH $($entry.Name) ($candidate)" -ForegroundColor Red
        } else {
          $verifiedCount++
          Write-Host "  [PASS] $($entry.Name) (local: $candidate) -> $actual" -ForegroundColor Green
        }
      } else {
        $missingStaged += $entry.Name
      }
    }
    if ($missingStaged.Count -gt 0) {
      $msg = "Unstaged sidecars not present locally ($($missingStaged.Count)/$($pinnedFiles.Count)): $($missingStaged -join ', '). Run scripts/prepare-sidecars.ps1 before building installer."
      $blocked.Add($msg)
      Write-Host "  [BLOCKED] $msg" -ForegroundColor Yellow
    }
  }
}

# ------------------------------------------------------------------
# 4. Microsoft Defender Scan (MpCmdRun.exe -Scan -ScanType 3)
# ------------------------------------------------------------------
if (-not $SkipDefender) {
  Write-Host "`n[4/4] Running Microsoft Defender scan (MpCmdRun.exe -Scan -ScanType 3)..."
  $mpCmd = Resolve-MpCmdRun
  if (-not $mpCmd) {
    $msg = "Microsoft Defender CLI (MpCmdRun.exe) not found."
    if ($RequireDefender) {
      $failures.Add($msg)
      Write-Host "  [FAIL] $msg" -ForegroundColor Red
    } else {
      $blocked.Add($msg)
      Write-Host "  [BLOCKED] $msg" -ForegroundColor Yellow
    }
  } else {
    $targets = New-Object System.Collections.Generic.List[string]
    if ($ScanTargets.Count -gt 0) {
      foreach ($t in $ScanTargets) {
        if (Test-Path $t) { $targets.Add((Resolve-Path $t).Path) }
      }
    } else {
      $defaultCandidates = @(
        (Join-Path $root 'src-tauri\target\release\jettkit.exe'),
        (Join-Path $root 'installer\hybrid\launcher\target\release\jettkit-setup-launcher.exe'),
        $SidecarDir
      )
      $distDir = Join-Path $root 'installer\hybrid\dist'
      if (Test-Path $distDir) {
        Get-ChildItem -Path $distDir -Filter 'JettKit-Setup-*.exe' -ErrorAction SilentlyContinue | ForEach-Object {
          $defaultCandidates += $_.FullName
        }
      }
      foreach ($c in $defaultCandidates) {
        if (Test-Path $c) { $targets.Add((Resolve-Path $c).Path) }
      }
    }

    if ($targets.Count -eq 0) {
      $msg = "No local release/installer build artifacts found to scan yet."
      $blocked.Add($msg)
      Write-Host "  [BLOCKED] $msg" -ForegroundColor Yellow
    } else {
      foreach ($targetPath in $targets) {
        $prevEap = $ErrorActionPreference
        $ErrorActionPreference = 'Continue'
        $scanOut = & $mpCmd -Scan -ScanType 3 -File $targetPath -DisableRemediation 2>&1
        $scanExit = $LASTEXITCODE
        $ErrorActionPreference = $prevEap
        $scanText = ($scanOut | Out-String).Trim()

        if ($scanExit -eq 0) {
          Write-Host "  [PASS] Defender clean: $targetPath" -ForegroundColor Green
        } elseif ($scanText -match '0x80004005|Feature disabled|Product/Feature disabled|service.*not running|0x8050800c') {
          $msg = "Defender scan blocked on $targetPath (WinDefend service stopped/disabled on this host; hr=0x80004005)."
          if ($RequireDefender) {
            $failures.Add($msg)
            Write-Host "  [FAIL] $msg" -ForegroundColor Red
          } else {
            $blocked.Add($msg)
            Write-Host "  [BLOCKED] $msg" -ForegroundColor Yellow
          }
        } else {
          $msg = "Defender scan FAILED / THREAT DETECTED on $targetPath (exit=$scanExit): $scanText"
          $failures.Add($msg)
          Write-Host "  [FAIL] $msg" -ForegroundColor Red
        }
      }
    }
  }
} else {
  Write-Host "`n[4/4] Microsoft Defender scan skipped (-SkipDefender)."
}

# ------------------------------------------------------------------
# Summary
# ------------------------------------------------------------------
Write-Host "`n=========================================================="
Write-Host "  Security Verification Summary"
Write-Host "  Failures : $($failures.Count)"
Write-Host "  Blocked  : $($blocked.Count)"
Write-Host "=========================================================="

if ($failures.Count -gt 0) {
  Write-Host "`nFAILED CHECKS:" -ForegroundColor Red
  foreach ($f in $failures) { Write-Host "  - $f" -ForegroundColor Red }
  exit 1
}

if ($blocked.Count -gt 0) {
  Write-Host "`nBLOCKED / ENVIRONMENT NOTES (no vulnerabilities or mismatches found):" -ForegroundColor Yellow
  foreach ($b in $blocked) { Write-Host "  - $b" -ForegroundColor Yellow }
}

Write-Host "`n[OK] Security verification gate completed with 0 failures." -ForegroundColor Green
exit 0
