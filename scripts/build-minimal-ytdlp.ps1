<#
.SYNOPSIS
  Builds an isolated, minimal, UPX-free Windows x64 yt-dlp.exe from verified source.
  - Creates a clean isolated Python venv
  - Installs ONLY hash-verified packages via pip --require-hashes --no-deps
  - Enforces CPython 3.13.x + OpenSSL 3.x (Apache-2.0) — fails closed on OpenSSL 1.1.x
  - Enforces absence of mutagen (GPL-2.0-or-later), curl_cffi, websockets, secretstorage
  - Generates accurate THIRD_PARTY_LICENSES.txt for the minimal build
  - Runs PyInstaller (--onefile --noupx) with deterministic PYTHONHASHSEED=0 & SOURCE_DATE_EPOCH
  - Applies Windows PE VersionInfo matching yt-dlp 2026.12.12
#>

param(
  [Parameter(Mandatory = $true)]
  [string]$SourceDir,
  [Parameter(Mandatory = $true)]
  [string]$BuildWorkDir,
  [Parameter(Mandatory = $true)]
  [string]$OutputDir,
  [string]$BuildLabel = 'build-a',
  [string]$PythonExe = 'python',
  [string]$ManifestPath = '',
  [string]$RequirementsPath = ''
)

$ErrorActionPreference = 'Stop'

if ([string]::IsNullOrWhiteSpace($ManifestPath)) {
  $ManifestPath = Join-Path $PSScriptRoot 'ytdlp-build-sources.json'
}
if ([string]::IsNullOrWhiteSpace($RequirementsPath)) {
  $RequirementsPath = Join-Path $PSScriptRoot 'ytdlp-build-requirements.txt'
}

$manifest = Get-Content $ManifestPath -Raw -Encoding UTF8 | ConvertFrom-Json

# Locate extracted yt-dlp source root
$ytSrcRoot = $SourceDir
if (-not (Test-Path (Join-Path $ytSrcRoot 'yt_dlp\__main__.py'))) {
  $sub = Get-ChildItem -Path $SourceDir -Directory | Where-Object { Test-Path (Join-Path $_.FullName 'yt_dlp\__main__.py') } | Select-Object -First 1
  if (-not $sub) {
    throw "Could not find yt_dlp/__main__.py under $SourceDir"
  }
  $ytSrcRoot = $sub.FullName
}

if (Test-Path $BuildWorkDir) { Remove-Item -Path $BuildWorkDir -Recurse -Force }
New-Item -ItemType Directory -Path $BuildWorkDir -Force | Out-Null
New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null

$venvDir = Join-Path $BuildWorkDir 'venv'
$pyiWorkDir = Join-Path $BuildWorkDir 'pyi-work'
$pyiDistDir = Join-Path $BuildWorkDir 'pyi-dist'
$pyiSpecDir = Join-Path $BuildWorkDir 'pyi-spec'
New-Item -ItemType Directory -Path $pyiWorkDir, $pyiDistDir, $pyiSpecDir -Force | Out-Null

Write-Host "=================================================================="
Write-Host "  JettKit Custom Minimal yt-dlp Build [$BuildLabel]"
Write-Host "  Source Root : $ytSrcRoot"
Write-Host "  Work Dir    : $BuildWorkDir"
Write-Host "  Output Dir  : $OutputDir"
Write-Host "=================================================================="

# 1. Create clean isolated virtual environment
Write-Host "`n[1/6] Creating isolated Python virtual environment..."
& $PythonExe -m venv --clear $venvDir
if ($LASTEXITCODE -ne 0) { throw "Failed to create Python venv at $venvDir" }

$venvPython = Join-Path $venvDir 'Scripts\python.exe'
$venvPip    = Join-Path $venvDir 'Scripts\pip.exe'

# 2. Verify Python & OpenSSL 3.x (FAIL-CLOSED against OpenSSL 1.1.x EOL)
Write-Host "`n[2/6] Verifying CPython & OpenSSL 3.x runtime..."
$pyCheckScript = @"
import json, platform, ssl, sys
info = {
    'pythonVersion': platform.python_version(),
    'pythonImplementation': platform.python_implementation(),
    'architecture': platform.architecture()[0],
    'opensslVersion': ssl.OPENSSL_VERSION,
    'opensslVersionInfo': list(ssl.OPENSSL_VERSION_INFO),
    'executable': sys.executable,
}
print(json.dumps(info))
"@
$runtimeJson = & $venvPython -c $pyCheckScript
if ($LASTEXITCODE -ne 0) { throw "Python runtime inspection failed" }
$runtimeInfo = $runtimeJson | ConvertFrom-Json
Write-Host "  Python  : $($runtimeInfo.pythonVersion) ($($runtimeInfo.architecture))"
Write-Host "  OpenSSL : $($runtimeInfo.opensslVersion)"

if ($runtimeInfo.pythonVersion -ne $manifest.pythonRuntime.version) {
  throw "FAIL-CLOSED: Expected Python $($manifest.pythonRuntime.version), got $($runtimeInfo.pythonVersion)"
}
if ($runtimeInfo.opensslVersionInfo[0] -lt [int]$manifest.pythonRuntime.expectedOpenSslMajor) {
  throw "FAIL-CLOSED: OpenSSL major version must be >= $($manifest.pythonRuntime.expectedOpenSslMajor) (Apache-2.0), got $($runtimeInfo.opensslVersion)"
}

# 3. Install ONLY hash-pinned packages into isolated venv
Write-Host "`n[3/6] Installing hash-pinned packages (--require-hashes --no-deps)..."
$env:PIP_DISABLE_PIP_VERSION_CHECK = '1'
$env:PIP_NO_CACHE_DIR = '1'
& $venvPython -m pip install --require-hashes --no-deps --only-binary=:all: -r $RequirementsPath
if ($LASTEXITCODE -ne 0) { throw "pip install --require-hashes failed (exit=$LASTEXITCODE)" }

# Verify forbidden packages are NOT installed
$forbiddenCheck = @"
import importlib.util, sys
forbidden = ['mutagen', 'curl_cffi', 'cffi', 'pycparser', 'websockets', 'secretstorage', 'cryptography', 'jeepney']
found = [m for m in forbidden if importlib.util.find_spec(m) is not None]
if found:
    print('FORBIDDEN_FOUND:' + ','.join(found))
    sys.exit(1)
print('FORBIDDEN_CHECK_PASS:0_FOUND')
"@
$forbOut = & $venvPython -c $forbiddenCheck
if ($LASTEXITCODE -ne 0) { throw "FAIL-CLOSED: Forbidden packages detected in build venv: $forbOut" }
Write-Host "  [PASS] $forbOut" -ForegroundColor Green

# 4. Generate lazy extractors if not already present in source tarball
Write-Host "`n[4/6] Checking lazy_extractors.py & generating minimal THIRD_PARTY_LICENSES.txt..."
$lazyFile = Join-Path $ytSrcRoot 'yt_dlp\extractor\lazy_extractors.py'
if (-not (Test-Path $lazyFile)) {
  Write-Host "  Generating yt_dlp/extractor/lazy_extractors.py..."
  Push-Location $ytSrcRoot
  try {
    & $venvPython devscripts/make_lazy_extractors.py
    if ($LASTEXITCODE -ne 0) { throw "make_lazy_extractors.py failed" }
  } finally {
    Pop-Location
  }
} else {
  Write-Host "  [OK] lazy_extractors.py already present in verified source tarball."
}

# Generate accurate minimal THIRD_PARTY_LICENSES.txt
$thirdPartyNoticePath = Join-Path $BuildWorkDir 'THIRD_PARTY_LICENSES.txt'
$noticeLines = @(
  "JettKit Custom Minimal yt-dlp ($($manifest.ytdlp.version)) — Third-Party License Notices",
  "==========================================================================",
  "Profile : $($manifest.profile)",
  "Built by: JettKit GitHub Actions (.github/workflows/build-minimal-ytdlp.yml)",
  "Python  : CPython $($runtimeInfo.pythonVersion) ($($runtimeInfo.architecture)) — PSF-2.0",
  "OpenSSL : $($runtimeInfo.opensslVersion) — Apache-2.0",
  "Packager: PyInstaller 6.22.3 (NO UPX) — GPL-2.0-or-later WITH Bootloader-exception",
  "",
  "Explicitly EXCLUDED from this build:",
  "  - mutagen (GPL-2.0-or-later) — REMOVED (unused by JettKit)",
  "  - curl_cffi / libcurl-impersonate / cffi / pycparser — REMOVED",
  "  - websockets, secretstorage, cryptography, jeepney, deno — REMOVED",
  "",
  "Included Components & Licenses:",
  "  1. yt-dlp $($manifest.ytdlp.version) (commit $($manifest.ytdlp.commit)) — Unlicense",
  "     https://github.com/yt-dlp/yt-dlp",
  "  2. CPython $($runtimeInfo.pythonVersion) & stdlib C extensions (zlib Zlib, bzip2 bzip2-1.0.6, xz/liblzma 0BSD, Expat MIT, mpdecimal BSD-2-Clause, libffi MIT, SQLite Public Domain) — PSF-2.0",
  "     https://github.com/python/cpython",
  "  3. $($runtimeInfo.opensslVersion) — Apache-2.0",
  "     https://github.com/openssl/openssl",
  "  4. PyInstaller 6.22.3 Bootloader — GPL-2.0-or-later WITH Bootloader-exception",
  "     https://github.com/pyinstaller/pyinstaller",
  "  5. Microsoft Visual C++ / Universal CRT Redistributable DLLs (VCRUNTIME140.dll / ucrtbase.dll) — Microsoft Distributable Code Terms"
)
$idx = 6
foreach ($pkg in @($manifest.runtimePackages)) {
  $noticeLines += "  $idx. $($pkg.name) $($pkg.version) — $($pkg.license)"
  $noticeLines += "     $($pkg.repository)"
  $idx++
}
[System.IO.File]::WriteAllText($thirdPartyNoticePath, ($noticeLines -join "`n") + "`n", [System.Text.UTF8Encoding]::new($false))

# 5. Run PyInstaller (--onefile --noupx) with deterministic flags
Write-Host "`n[5/6] Running isolated PyInstaller build (--onefile --noupx, PYTHONHASHSEED=0)..."
$env:PYTHONHASHSEED = '0'
$env:SOURCE_DATE_EPOCH = [string]$manifest.sourceDateEpoch

$iconPath = Join-Path $ytSrcRoot 'devscripts\logo.ico'
$entryScript = Join-Path $ytSrcRoot 'yt_dlp\__main__.py'

$pyiArgs = @(
  '-m', 'PyInstaller',
  '--onefile',
  '--noupx',
  '--noconfirm',
  '--clean',
  '--name=yt-dlp',
  "--distpath=$pyiDistDir",
  "--workpath=$pyiWorkDir",
  "--specpath=$pyiSpecDir",
  "--paths=$ytSrcRoot",
  "--add-data=$thirdPartyNoticePath;.",
  '--collect-data=certifi',
  '--collect-data=yt_dlp_ejs',
  '--collect-submodules=requests',
  '--collect-submodules=urllib3',
  '--hidden-import=yt_dlp.compat._legacy',
  '--hidden-import=yt_dlp.compat._deprecated',
  '--hidden-import=yt_dlp.utils._legacy',
  '--hidden-import=yt_dlp.utils._deprecated',
  '--hidden-import=Cryptodome',
  '--hidden-import=brotli',
  '--hidden-import=certifi',
  '--exclude-module=mutagen',
  '--exclude-module=curl_cffi',
  '--exclude-module=cffi',
  '--exclude-module=pycparser',
  '--exclude-module=websockets',
  '--exclude-module=secretstorage',
  '--exclude-module=cryptography',
  '--exclude-module=jeepney',
  '--exclude-module=setuptools',
  '--exclude-module=packaging',
  '--exclude-module=pkg_resources',
  '--exclude-module=youtube_dl',
  '--exclude-module=youtube_dlc',
  '--exclude-module=test',
  '--exclude-module=ytdlp_plugins',
  '--exclude-module=devscripts',
  '--exclude-module=bundle',
  '--exclude-module=tkinter',
  '--exclude-module=unittest',
  '--exclude-module=pydoc'
)
if (Test-Path $iconPath) {
  $pyiArgs += "--icon=$iconPath"
}
$pyiArgs += $entryScript

Push-Location $ytSrcRoot
try {
  & $venvPython @pyiArgs
  if ($LASTEXITCODE -ne 0) { throw "PyInstaller build failed (exit=$LASTEXITCODE)" }
} finally {
  Pop-Location
}

$builtExe = Join-Path $pyiDistDir 'yt-dlp.exe'
if (-not (Test-Path $builtExe)) {
  throw "Expected built executable not found: $builtExe"
}

# 6. Apply Windows PE VersionInfo (matching yt-dlp 2026.12.12 + JettKit Custom Minimal)
Write-Host "`n[6/6] Applying Windows PE VersionInfo & computing SHA-256..."
$setVerScript = @"
import platform, sys
from PyInstaller.utils.win32.versioninfo import (
    FixedFileInfo, StringFileInfo, StringStruct, StringTable,
    VarFileInfo, VarStruct, VSVersionInfo, write_version_info_to_executable
)
exe_path = sys.argv[1]
version = sys.argv[2]
ver_list = list(map(int, version.split('.')))
ver_list = ver_list + [0] * (4 - len(ver_list))
write_version_info_to_executable(exe_path, VSVersionInfo(
    ffi=FixedFileInfo(
        filevers=tuple(ver_list),
        prodvers=tuple(ver_list),
        mask=0x3F,
        flags=0x0,
        OS=0x4,
        fileType=0x1,
        subtype=0x0,
        date=(0, 0),
    ),
    kids=[
        StringFileInfo([StringTable('040904B0', [
            StringStruct('Comments', 'yt-dlp Custom Minimal build for JettKit (no mutagen, no curl_cffi, OpenSSL 3.x)'),
            StringStruct('CompanyName', 'JettKit (built from upstream yt-dlp/yt-dlp)'),
            StringStruct('FileDescription', 'yt-dlp (JettKit Custom Minimal x64)'),
            StringStruct('FileVersion', version),
            StringStruct('InternalName', 'yt-dlp'),
            StringStruct('OriginalFilename', 'yt-dlp.exe'),
            StringStruct('ProductName', 'yt-dlp (JettKit Custom Minimal)'),
            StringStruct('ProductVersion', f'{version} on Python {platform.python_version()}'),
        ])]),
        VarFileInfo([VarStruct('Translation', [0, 1200])]),
    ],
))
print('PE_VERSION_INFO_APPLIED')
"@
& $venvPython -c $setVerScript $builtExe $manifest.ytdlp.version
if ($LASTEXITCODE -ne 0) { throw "Failed to apply Windows PE VersionInfo" }

$finalExe = Join-Path $OutputDir 'yt-dlp.exe'
Copy-Item -Path $builtExe -Destination $finalExe -Force
Copy-Item -Path $thirdPartyNoticePath -Destination (Join-Path $OutputDir 'THIRD_PARTY_LICENSES.txt') -Force

# Compute SHA-256
$sha = [System.Security.Cryptography.SHA256]::Create()
$fs = [System.IO.File]::OpenRead($finalExe)
$exeSha = ([System.BitConverter]::ToString($sha.ComputeHash($fs)) -replace '-', '').ToLowerInvariant()
$fs.Dispose(); $sha.Dispose()
$exeSize = (Get-Item $finalExe).Length

$buildMeta = [ordered]@{
  buildLabel = $BuildLabel
  ytdlpVersion = $manifest.ytdlp.version
  ytdlpCommit = $manifest.ytdlp.commit
  profile = $manifest.profile
  pythonVersion = $runtimeInfo.pythonVersion
  opensslVersion = $runtimeInfo.opensslVersion
  pyinstallerVersion = $manifest.buildTools[0].version
  upxEnabled = $false
  sourceDateEpoch = $manifest.sourceDateEpoch
  pythonHashSeed = '0'
  outputExePath = $finalExe
  sizeBytes = $exeSize
  sizeMiB = [math]::Round($exeSize / 1MB, 2)
  sha256 = $exeSha
  venvPythonPath = $venvPython
  builtAtUtc = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
}
$buildMeta | ConvertTo-Json -Depth 10 | Set-Content -Path (Join-Path $OutputDir 'build-meta.json') -Encoding UTF8

Write-Host "`n=== Build [$BuildLabel] Complete ===" -ForegroundColor Green
Write-Host ("  Executable : {0} ({1:N2} MiB / {2} B)" -f $finalExe, ($exeSize / 1MB), $exeSize)
Write-Host ("  SHA-256    : {0}" -f $exeSha)
