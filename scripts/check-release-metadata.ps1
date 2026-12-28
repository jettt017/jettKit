<#
.SYNOPSIS
  Automated release metadata consistency check for JettKit.
  Validates that all active release documentation matches the latest RC artifact
  (version, installer filename, byte/MiB size, and SHA-256 checksum).
#>

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$versionJsonPath = Join-Path $root 'version.json'

if (-not (Test-Path $versionJsonPath)) {
  throw "Single source of truth tidak ditemukan: $versionJsonPath"
}

$ver = Get-Content -Path $versionJsonPath -Raw -Encoding UTF8 | ConvertFrom-Json
$candidateSemver = [string]$ver.semver
if ([string]::IsNullOrWhiteSpace($candidateSemver)) {
  throw "version.json: field 'semver' kosong."
}

$semver = $candidateSemver
$installerFileName = "JettKit-Setup-$semver-x64.exe"
$distDir = Join-Path $root 'installer\hybrid\dist'
$installerPath = Join-Path $distDir $installerFileName
$isTransitionMode = $false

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

function Format-BytesId([long]$Bytes) {
  return $Bytes.ToString('N0', [System.Globalization.CultureInfo]::GetCultureInfo('id-ID'))
}

function Format-MiBId([long]$Bytes) {
  $mib = [math]::Round($Bytes / 1MB, 2)
  return $mib.ToString('F2', [System.Globalization.CultureInfo]::GetCultureInfo('id-ID'))
}

$errors = New-Object System.Collections.Generic.List[string]

$expectedSha256 = $null
$expectedBytesDot = $null
$expectedMiBComma = $null
$sourceLabel = $null

if (Test-Path $installerPath) {
  $fileInfo = Get-Item $installerPath
  $expectedSha256 = Get-FileSha256Lower $installerPath
  $expectedBytesDot = Format-BytesId $fileInfo.Length
  $expectedMiBComma = Format-MiBId $fileInfo.Length
  $sourceLabel = "Artefak lokal ($installerFileName)"
} else {
  $checklistPath = Join-Path $root 'docs\RELEASE_CHECKLIST.md'
  if (-not (Test-Path $checklistPath)) {
    throw "Installer lokal tidak ditemukan di $installerPath dan docs/RELEASE_CHECKLIST.md juga tidak ada."
  }
  $checklistRaw = Get-Content -Path $checklistPath -Raw -Encoding UTF8
  if ($checklistRaw -match 'Nama Installer RC\*\*\s*\|\s*`JettKit-Setup-([0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?)-x64\.exe`') {
    $publishedSemver = $Matches[1]
    if ($publishedSemver -ne $candidateSemver) {
      $websiteReleasePath = Join-Path $root 'website\src\data\release.ts'
      if (-not (Test-Path $websiteReleasePath)) {
        throw "Mode transisi gagal: website/src/data/release.ts tidak ditemukan."
      }
      $websiteRaw = Get-Content -Path $websiteReleasePath -Raw -Encoding UTF8
      if ($websiteRaw -notmatch "semver:\s*'$([regex]::Escape($publishedSemver))'") {
        throw "Mode transisi gagal: docs/RELEASE_CHECKLIST.md menunjuk v$publishedSemver tetapi website/src/data/release.ts tidak cocok."
      }
      $isTransitionMode = $true
      $semver = $publishedSemver
      $installerFileName = "JettKit-Setup-$semver-x64.exe"
    }
  }
  if ($checklistRaw -match 'Installer SHA-256\*\*\s*\|\s*`([0-9a-f]{64})`') {
    $expectedSha256 = $Matches[1].ToLowerInvariant()
  }
  if ($checklistRaw -match 'Ukuran Installer\*\*\s*\|\s*`([0-9,]+)\s*MiB`\s*\(`([0-9\.]+)`\s*bytes') {
    $expectedMiBComma = $Matches[1]
    $expectedBytesDot = $Matches[2]
  }
  if (-not $expectedSha256 -or -not $expectedBytesDot -or -not $expectedMiBComma) {
    throw "Gagal mengekstrak metadata kanonis dari docs/RELEASE_CHECKLIST.md saat artefak lokal absen."
  }
  if ($isTransitionMode) {
    $sourceLabel = "Manifest published docs/RELEASE_CHECKLIST.md (transisi pra-publikasi: candidate version.json = v$candidateSemver, published = v$semver)"
    Write-Host "[INFO] Mode transisi pra-publikasi terdeteksi: version.json = v$candidateSemver, memvalidasi konsistensi penuh rilis publik aktif v$semver." -ForegroundColor Cyan
  } else {
    $sourceLabel = "Manifest docs/RELEASE_CHECKLIST.md (artefak lokal absen)"
    Write-Warning "Artefak lokal $installerPath tidak ditemukan; validasi menggunakan manifest docs/RELEASE_CHECKLIST.md."
  }
}

$expectedMiBDot = $expectedMiBComma.Replace(',', '.')

Write-Host "=== JettKit Release Metadata Consistency Check ==="
Write-Host "  Source of truth : $sourceLabel"
Write-Host "  Version         : v$semver"
Write-Host "  Installer       : $installerFileName"
Write-Host "  Size            : $expectedBytesDot bytes ($expectedMiBComma MiB)"
Write-Host "  SHA-256         : $expectedSha256"

function Assert-Contains([string]$RelPath, [string]$Content, [string]$Needle, [string]$Label) {
  if ($Content.Contains($Needle)) {
    Write-Host "  [OK]   $RelPath -> $Label" -ForegroundColor Green
  } else {
    $errors.Add("[$RelPath] tidak memuat $Label ('$Needle')")
    Write-Host "  [FAIL] $RelPath -> $Label (expected '$Needle')" -ForegroundColor Red
  }
}

# Verify sidecar .sha256 manifests in dist/ if present
foreach ($manifestName in @('payload.sha256', "$installerFileName.sha256")) {
  $manifestPath = Join-Path $distDir $manifestName
  if (Test-Path $manifestPath) {
    $manifestRaw = (Get-Content -Path $manifestPath -Raw -Encoding UTF8).Trim()
    $expectedLine = "$expectedSha256  $installerFileName"
    if ($manifestRaw -eq $expectedLine) {
      Write-Host "  [OK]   installer/hybrid/dist/$manifestName -> cocok" -ForegroundColor Green
    } else {
      $errors.Add("[installer/hybrid/dist/$manifestName] mismatch: '$manifestRaw' != '$expectedLine'")
      Write-Host "  [FAIL] installer/hybrid/dist/$manifestName -> '$manifestRaw' (expected '$expectedLine')" -ForegroundColor Red
    }
  }
}

# Active release documentation checks (historical session logs in docs/workflows/sessions/ are intentionally excluded)
$docSpecs = @(
  @{ Path = 'README.md'; Needles = @(
      @{ Label = "versi v$semver"; Value = "v$semver" }
    )
  },
  @{ Path = 'CHANGELOG.md'; Needles = @(
      @{ Label = "heading [$semver]"; Value = "[$semver]" },
      @{ Label = "nama installer"; Value = $installerFileName },
      @{ Label = "ukuran bytes"; Value = $expectedBytesDot },
      @{ Label = "ukuran MiB"; Value = "$expectedMiBComma MiB" },
      @{ Label = "SHA-256"; Value = $expectedSha256 }
    )
  },
  @{ Path = 'THIRD_PARTY_LICENSES.md'; Needles = @(
      @{ Label = "versi v$semver"; Value = "v$semver" },
      @{ Label = "nama installer"; Value = $installerFileName },
      @{ Label = "ukuran bytes"; Value = $expectedBytesDot },
      @{ Label = "ukuran MiB"; Value = "$expectedMiBComma MiB" },
      @{ Label = "SHA-256"; Value = $expectedSha256 }
    )
  },
  @{ Path = 'PRIVACY.md'; Needles = @(
      @{ Label = "versi v$semver"; Value = "v$semver" }
    )
  },
  @{ Path = 'KNOWN_ISSUES.md'; Needles = @(
      @{ Label = "versi v$semver"; Value = "v$semver" },
      @{ Label = "nama installer"; Value = $installerFileName }
    )
  },
  @{ Path = 'docs/INSTALLATION.md'; Needles = @(
      @{ Label = "versi v$semver"; Value = "v$semver" },
      @{ Label = "nama installer"; Value = $installerFileName },
      @{ Label = "ukuran bytes"; Value = $expectedBytesDot },
      @{ Label = "ukuran MiB"; Value = "$expectedMiBComma MiB" },
      @{ Label = "SHA-256"; Value = $expectedSha256 }
    )
  },
  @{ Path = 'docs/TROUBLESHOOTING.md'; Needles = @(
      @{ Label = "versi v$semver"; Value = "v$semver" },
      @{ Label = "nama installer"; Value = $installerFileName }
    )
  },
  @{ Path = 'docs/ROLLBACK.md'; Needles = @(
      @{ Label = "versi v$semver"; Value = "v$semver" },
      @{ Label = "nama installer"; Value = $installerFileName }
    )
  },
  @{ Path = 'docs/RELEASE_CHECKLIST.md'; Needles = @(
      @{ Label = "versi v$semver"; Value = "v$semver" },
      @{ Label = "nama installer"; Value = $installerFileName },
      @{ Label = "ukuran bytes"; Value = $expectedBytesDot },
      @{ Label = "ukuran MiB"; Value = "$expectedMiBComma MiB" },
      @{ Label = "SHA-256"; Value = $expectedSha256 }
    )
  },
  @{ Path = 'docs/workflows/CURRENT_STATE.md'; Needles = @(
      @{ Label = "versi v$semver"; Value = "v$semver" },
      @{ Label = "nama installer"; Value = $installerFileName },
      @{ Label = "ukuran MiB"; Value = "$expectedMiBComma MiB" },
      @{ Label = "SHA-256"; Value = $expectedSha256 }
    )
  },
  @{ Path = 'website/src/data/release.ts'; Needles = @(
      @{ Label = "versi v$semver"; Value = "v$semver" },
      @{ Label = "versi $semver"; Value = "Version $semver" },
      @{ Label = "nama installer"; Value = $installerFileName },
      @{ Label = "ukuran MiB (en)"; Value = "$expectedMiBDot MiB" },
      @{ Label = "SHA-256"; Value = $expectedSha256 }
    )
  }
)

foreach ($spec in $docSpecs) {
  $fullPath = Join-Path $root $spec.Path
  if (-not (Test-Path $fullPath)) {
    $errors.Add("[$($spec.Path)] file tidak ditemukan")
    Write-Host "  [FAIL] $($spec.Path) -> file tidak ditemukan" -ForegroundColor Red
    continue
  }
  $raw = Get-Content -Path $fullPath -Raw -Encoding UTF8
  foreach ($needle in $spec.Needles) {
    Assert-Contains $spec.Path $raw $needle.Value $needle.Label
  }
}

if ($errors.Count -gt 0) {
  Write-Error ("Release metadata consistency check GAGAL ($($errors.Count) masalah):`n - " + ($errors -join "`n - "))
  exit 1
}

Write-Host "`n[OK] Seluruh dokumentasi rilis aktif konsisten 100% dengan $installerFileName ($expectedBytesDot bytes / $expectedMiBComma MiB / $expectedSha256)." -ForegroundColor Green
