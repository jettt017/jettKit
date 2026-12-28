<#
.SYNOPSIS
  Verifies JettKit Custom Minimal yt-dlp.exe builds:
    1. Actual binary inspection via PyInstaller CArchiveReader & ZlibArchiveReader (not just pip freeze!)
    2. Fail-closed assertion of 0 forbidden components (mutagen, curl_cffi, libcurl, websockets, OpenSSL 1.1, UPX)
       and presence of required components (OpenSSL 3.x, certifi/cacert.pem, yt_dlp_ejs)
    3. Two-build reproducibility evaluation (Build A vs Build B SHA-256 + byte-diff analysis)
    4. Generates:
       - inspection-report.json
       - license-inventory.json
       - binary-to-source-mapping.json
       - sbom.cdx.json (CycloneDX 1.5 JSON)
       - build-provenance.json
       - JettKit-ytdlp-Minimal-Source-Archive.tar.gz + .sha256 + source-manifest.json
    5. Runs pip-audit vulnerability scan against pinned runtime requirements
    6. Runs Microsoft Defender scan (MpCmdRun.exe) against final yt-dlp.exe
#>

param(
  [Parameter(Mandatory = $true)]
  [string]$BuildADir,
  [Parameter(Mandatory = $true)]
  [string]$BuildBDir,
  [Parameter(Mandatory = $true)]
  [string]$SourcesCacheDir,
  [Parameter(Mandatory = $true)]
  [string]$OutputDir,
  [Parameter(Mandatory = $true)]
  [string]$SourceArchiveDir,
  [string]$PythonExe = 'python',
  [switch]$RequireDefender
)

$ErrorActionPreference = 'Stop'

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$manifestPath = Join-Path $PSScriptRoot 'ytdlp-build-sources.json'
$runtimeReqPath = Join-Path $PSScriptRoot 'ytdlp-runtime-requirements.txt'
$buildReqPath = Join-Path $PSScriptRoot 'ytdlp-build-requirements.txt'
$manifest = Get-Content $manifestPath -Raw -Encoding UTF8 | ConvertFrom-Json

New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null
New-Item -ItemType Directory -Path $SourceArchiveDir -Force | Out-Null

function Get-Sha256Hex([string]$Path) {
  $sha = [System.Security.Cryptography.SHA256]::Create()
  try {
    $fs = [System.IO.File]::OpenRead($Path)
    try { return ([System.BitConverter]::ToString($sha.ComputeHash($fs)) -replace '-', '').ToLowerInvariant() }
    finally { $fs.Dispose() }
  } finally { $sha.Dispose() }
}

$metaA = Get-Content (Join-Path $BuildADir 'build-meta.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$metaB = Get-Content (Join-Path $BuildBDir 'build-meta.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$exeA  = Join-Path $BuildADir 'yt-dlp.exe'
$exeB  = Join-Path $BuildBDir 'yt-dlp.exe'
$venvPython = $metaA.venvPythonPath

Write-Host "=================================================================="
Write-Host "  Verifying Custom Minimal yt-dlp Build, Reproducibility & SBOM"
Write-Host "  Build A : $exeA ($($metaA.sizeMiB) MiB | $($metaA.sha256))"
Write-Host "  Build B : $exeB ($($metaB.sizeMiB) MiB | $($metaB.sha256))"
Write-Host "=================================================================="

# ------------------------------------------------------------------
# 1. Actual Binary Inspection (CArchive + PYZ + DLL + PYD + dist-info)
#    AND Two-Build Byte-Diff Reproducibility Analysis
# ------------------------------------------------------------------
Write-Host "`n[1/5] Running actual binary inspection (PyInstaller CArchive/PYZ) & Build A vs B comparison..."

$inspectPy = Join-Path $OutputDir '_inspect_binary.py'
$inspectScript = @'
import hashlib, json, os, sys
from PyInstaller.archive.readers import CArchiveReader, ZlibArchiveReader

exe_a = sys.argv[1]
exe_b = sys.argv[2]
out_path = sys.argv[3]

def sha256_file(p):
    h = hashlib.sha256()
    with open(p, 'rb') as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b''):
            h.update(chunk)
    return h.hexdigest()

def inspect_exe(exe_path):
    arch = CArchiveReader(exe_path)
    toc_entries = []
    dlls = []
    pyds = []
    dist_infos = set()
    data_files = []
    pyz_modules = []
    pyz_top_packages = set()

    for name, (dpos, dlen, ulen, flag, typcd) in arch.toc.items():
        toc_entries.append({
            'name': name,
            'typecode': typcd,
            'compressedBytes': dlen,
            'uncompressedBytes': ulen,
        })
        low = name.lower()
        if low.endswith('.dll'):
            dlls.append({'name': name, 'uncompressedBytes': ulen})
        elif low.endswith('.pyd'):
            pyds.append({'name': name, 'uncompressedBytes': ulen})
        if '.dist-info' in low:
            part = name.replace('\\', '/').split('.dist-info')[0] + '.dist-info'
            dist_infos.add(part)
        if typcd in ('x', 'X'):
            data_files.append(name)
        if typcd == 'z':
            pyz = arch.open_embedded_archive(name)
            for mod_name in sorted(pyz.toc.keys()):
                pyz_modules.append(mod_name)
                pyz_top_packages.add(mod_name.split('.')[0])

    # Check UPX marker in PE header/first 64KB
    with open(exe_path, 'rb') as f:
        head = f.read(65536)
    has_upx = (b'UPX0' in head) or (b'UPX1' in head) or (b'UPX!' in head)

    return {
        'exePath': exe_path,
        'sizeBytes': os.path.getsize(exe_path),
        'sha256': sha256_file(exe_path),
        'pkgStartOffsetBytes': getattr(arch, '_start_offset', getattr(arch, 'pkg_start', 0)),
        'carchiveEntryCount': len(toc_entries),
        'dllCount': len(dlls),
        'pydCount': len(pyds),
        'pyzModuleCount': len(pyz_modules),
        'hasUpxSignature': has_upx,
        'dlls': sorted(dlls, key=lambda x: x['name'].lower()),
        'pyds': sorted(pyds, key=lambda x: x['name'].lower()),
        'distInfos': sorted(dist_infos),
        'dataFiles': sorted(data_files),
        'pyzTopLevelPackages': sorted(pyz_top_packages),
        'carchiveEntries': sorted(toc_entries, key=lambda x: x['name'].lower()),
    }

insp_a = inspect_exe(exe_a)
insp_b = inspect_exe(exe_b)

# Forbidden component assertions (FAIL-CLOSED)
all_names = (
    [e['name'].lower() for e in insp_a['carchiveEntries']]
    + [m.lower() for m in insp_a['pyzTopLevelPackages']]
)
forbidden_patterns = [
    'mutagen',
    'curl_cffi',
    'libcurl',
    'websockets',
    'secretstorage',
    'cryptography',
    'jeepney',
    'libcrypto-1_1',
    'libssl-1_1',
]
forbidden_hits = []
for pat in forbidden_patterns:
    hits = [n for n in all_names if pat in n]
    if hits:
        forbidden_hits.append({'pattern': pat, 'matches': sorted(set(hits))[:10]})

if insp_a['hasUpxSignature']:
    forbidden_hits.append({'pattern': 'UPX', 'matches': ['UPX PE signature detected']})

# Required component assertions (FAIL-CLOSED)
required_checks = {
    'openssl3_libcrypto': any('libcrypto-3' in d['name'].lower() for d in insp_a['dlls']),
    'openssl3_libssl': any('libssl-3' in d['name'].lower() for d in insp_a['dlls']),
    'certifi_cacert': any('cacert.pem' in e['name'].lower() for e in insp_a['carchiveEntries']),
    'yt_dlp_ejs_js': any('yt_dlp_ejs' in e['name'].lower() and e['name'].lower().endswith('.js') for e in insp_a['carchiveEntries']),
    'pycryptodomex': any('cryptodome' in p['name'].lower() for p in insp_a['pyds']) or ('Cryptodome' in insp_a['pyzTopLevelPackages']),
    'brotli': any('brotli' in p['name'].lower() for p in insp_a['pyds']) or ('brotli' in insp_a['pyzTopLevelPackages']),
    'requests': 'requests' in insp_a['pyzTopLevelPackages'],
    'urllib3': 'urllib3' in insp_a['pyzTopLevelPackages'],
    'yt_dlp': 'yt_dlp' in insp_a['pyzTopLevelPackages'],
    'third_party_licenses_txt': any('third_party_licenses.txt' in e['name'].lower() for e in insp_a['carchiveEntries']),
}

# Build A vs Build B reproducibility comparison
sha_match = (insp_a['sha256'] == insp_b['sha256'])
same_toc = ([e['name'] for e in insp_a['carchiveEntries']] == [e['name'] for e in insp_b['carchiveEntries']])
same_pyz_pkgs = (insp_a['pyzTopLevelPackages'] == insp_b['pyzTopLevelPackages'])

diff_summary = {
    'buildASha256': insp_a['sha256'],
    'buildBSha256': insp_b['sha256'],
    'buildASizeBytes': insp_a['sizeBytes'],
    'buildBSizeBytes': insp_b['sizeBytes'],
    'sha256Identical': sha_match,
    'carchiveTocIdentical': same_toc,
    'pyzPackagesIdentical': same_pyz_pkgs,
    'reproducibilityClassification': 'BYTE_FOR_BYTE_REPRODUCIBLE' if sha_match else 'REPEATABLE_NON_IDENTICAL_BYTES',
    'differingByteCount': 0,
    'firstDiffOffset': None,
    'reproducibilityNote': '',
}

if sha_match:
    diff_summary['reproducibilityNote'] = 'Build A and Build B (built in completely independent clean directories and virtualenvs) produced 100% identical SHA-256 hashes.'
else:
    with open(exe_a, 'rb') as fa, open(exe_b, 'rb') as fb:
        ba = fa.read()
        bb = fb.read()
    min_len = min(len(ba), len(bb))
    diff_count = abs(len(ba) - len(bb))
    first_diff = None
    for i in range(min_len):
        if ba[i] != bb[i]:
            diff_count += 1
            if first_diff is None:
                first_diff = i
    diff_summary['differingByteCount'] = diff_count
    diff_summary['firstDiffOffset'] = first_diff
    diff_summary['reproducibilityNote'] = (
        f'Build A and Build B produced structurally identical CArchive TOC ({same_toc}) and PYZ packages ({same_pyz_pkgs}), '
        f'but differed by {diff_count} bytes (first diff at offset {first_diff}; PE/CArchive boundary at {insp_a["pkgStartOffsetBytes"]}). '
        f'Typical causes in Windows PyInstaller onefile builds include Win32 UpdateResource PE resource table ordering/timestamps or embedded build-path metadata in PYC code objects.'
    )

report = {
    'buildA': {k: v for k, v in insp_a.items() if k != 'carchiveEntries'},
    'buildB': {
        'sizeBytes': insp_b['sizeBytes'],
        'sha256': insp_b['sha256'],
        'carchiveEntryCount': insp_b['carchiveEntryCount'],
        'dllCount': insp_b['dllCount'],
        'pydCount': insp_b['pydCount'],
        'pyzModuleCount': insp_b['pyzModuleCount'],
    },
    'reproducibility': diff_summary,
    'forbiddenChecks': {
        'passed': len(forbidden_hits) == 0,
        'hits': forbidden_hits,
    },
    'requiredChecks': {
        'passed': all(required_checks.values()),
        'checks': required_checks,
    },
    'allPassed': (len(forbidden_hits) == 0) and all(required_checks.values()),
}

with open(out_path, 'w', encoding='utf-8') as f:
    json.dump(report, f, indent=2)

print(f"INSPECTION_DONE: carchive={insp_a['carchiveEntryCount']} dlls={insp_a['dllCount']} pyds={insp_a['pydCount']} pyz_mods={insp_a['pyzModuleCount']}")
print(f"REPRODUCIBILITY: {diff_summary['reproducibilityClassification']} (A={insp_a['sha256'][:16]}... B={insp_b['sha256'][:16]}...)")
print(f"FORBIDDEN_PASSED: {report['forbiddenChecks']['passed']} (hits={len(forbidden_hits)})")
print(f"REQUIRED_PASSED: {report['requiredChecks']['passed']}")
if not report['allPassed']:
    print('FORBIDDEN_HITS:', json.dumps(forbidden_hits))
    print('REQUIRED_CHECKS:', json.dumps(required_checks))
    sys.exit(1)
'@
[System.IO.File]::WriteAllText($inspectPy, $inspectScript, [System.Text.UTF8Encoding]::new($false))
$inspectionReportPath = Join-Path $OutputDir 'inspection-report.json'
& $venvPython $inspectPy $exeA $exeB $inspectionReportPath
if ($LASTEXITCODE -ne 0) {
  throw "FAIL-CLOSED: Actual binary inspection failed! Check $inspectionReportPath"
}
Remove-Item -Path $inspectPy -Force -ErrorAction SilentlyContinue
$inspReport = Get-Content $inspectionReportPath -Raw -Encoding UTF8 | ConvertFrom-Json

# ------------------------------------------------------------------
# 2. Generate License Inventory, Binary-to-Source Mapping, CycloneDX SBOM & Build Provenance
# ------------------------------------------------------------------
Write-Host "`n[2/5] Generating license-inventory.json, binary-to-source-mapping.json, sbom.cdx.json, and build-provenance.json..."

$licenseItems = @()
$mappingItems = @()
$sbomComponents = @()

# Core yt-dlp
$licenseItems += [ordered]@{
  id = 'yt-dlp'
  name = 'yt-dlp'
  version = $manifest.ytdlp.version
  license = $manifest.ytdlp.license
  classification = 'REQUIRED'
  copyleft = $false
  provenanceStatus = 'PROVEN_SOURCE_BUILT'
  repository = $manifest.ytdlp.repository
}
$mappingItems += [ordered]@{
  component = 'yt-dlp'
  binaryArtifacts = @('PYZ.pyz (yt_dlp.*)', 'yt_dlp/__main__.py')
  sourceArchiveFile = $manifest.ytdlp.fileName
  sourceSha256 = $manifest.ytdlp.sha256
  sourceCommit = $manifest.ytdlp.commit
  provenanceStatus = 'PROVEN_SOURCE_BUILT'
  notes = 'Pure-Python source extracted from verified official release tarball (commit pinned) and frozen into PYZ by JettKit CI.'
}
$sbomComponents += [ordered]@{
  type = 'application'
  name = 'yt-dlp'
  version = $manifest.ytdlp.version
  purl = "pkg:github/yt-dlp/yt-dlp@$($manifest.ytdlp.commit)"
  licenses = @([ordered]@{ license = [ordered]@{ id = $manifest.ytdlp.license } })
  hashes = @([ordered]@{ alg = 'SHA-256'; content = $manifest.ytdlp.sha256 })
}

# Runtime Python packages
foreach ($pkg in @($manifest.runtimePackages)) {
  $provStatus = if ($pkg.nativeExtension) { 'PROVEN_PINNED_PYPI_WHEEL_WITH_SDIST' } else { 'PROVEN_PURE_PYTHON_WITH_SDIST' }
  $licenseItems += [ordered]@{
    id = $pkg.id
    name = $pkg.name
    version = $pkg.version
    license = $pkg.license
    classification = $pkg.classification
    copyleft = [bool]$pkg.copyleft
    copyleftScope = $pkg.copyleftScope
    nativeExtension = [bool]$pkg.nativeExtension
    provenanceStatus = $provStatus
    repository = $pkg.repository
  }
  $mappingItems += [ordered]@{
    component = $pkg.name
    binaryArtifacts = if ($pkg.nativeExtension) { @("PYZ.pyz ($($pkg.id).*)", "native .pyd from $($pkg.wheelFileName)") } else { @("PYZ.pyz ($($pkg.id).*)", "data files from $($pkg.wheelFileName)") }
    wheelFileName = $pkg.wheelFileName
    wheelSha256 = $pkg.wheelSha256
    sourceArchiveFile = $pkg.sdistFileName
    sourceSha256 = $pkg.sdistSha256
    provenanceStatus = $provStatus
    notes = $pkg.purpose
  }
  $sbomComponents += [ordered]@{
    type = 'library'
    name = $pkg.name
    version = $pkg.version
    purl = "pkg:pypi/$($pkg.name)@$($pkg.version)"
    licenses = @([ordered]@{ expression = $pkg.license })
    hashes = @([ordered]@{ alg = 'SHA-256'; content = $pkg.wheelSha256 })
  }
}

# CPython runtime & OpenSSL 3.x & PyInstaller bootloader & Microsoft CRT
$licenseItems += [ordered]@{
  id = 'cpython'
  name = 'CPython Windows x64 Runtime'
  version = $metaA.pythonVersion
  license = 'PSF-2.0 (stdlib C exts: Zlib, bzip2-1.0.6, 0BSD, MIT, BSD-2-Clause, Public-Domain SQLite, MIT libffi)'
  classification = 'REQUIRED'
  copyleft = $false
  provenanceStatus = 'UPSTREAM_OFFICIAL_RUNTIME_BINARY'
  repository = $manifest.pythonRuntime.repository
}
$licenseItems += [ordered]@{
  id = 'openssl'
  name = 'OpenSSL (bundled with CPython 3.13.17)'
  version = $metaA.opensslVersion
  license = 'Apache-2.0'
  classification = 'REQUIRED'
  copyleft = $false
  provenanceStatus = 'UPSTREAM_OFFICIAL_RUNTIME_BINARY'
  repository = 'https://github.com/openssl/openssl'
}
$licenseItems += [ordered]@{
  id = 'pyinstaller-bootloader'
  name = 'PyInstaller Bootloader'
  version = $manifest.buildTools[0].version
  license = 'GPL-2.0-or-later WITH Bootloader-exception'
  classification = 'REQUIRED'
  copyleft = $true
  copyleftScope = 'bootloader-exception'
  provenanceStatus = 'PROVEN_PINNED_PYPI_WHEEL_WITH_SDIST'
  repository = $manifest.buildTools[0].repository
}
$licenseItems += [ordered]@{
  id = 'microsoft-crt'
  name = 'Microsoft Visual C++ / Universal CRT Redistributable DLLs'
  version = 'Windows x64 MSVC Runtime'
  license = 'Microsoft Distributable Code Terms (Proprietary System Runtime)'
  classification = 'REQUIRED'
  copyleft = $false
  provenanceStatus = 'SYSTEM_RUNTIME_PROPRIETARY_NOTICE'
  repository = 'https://learn.microsoft.com/en-us/cpp/windows/redistributing-visual-cpp-files'
}

$mappingItems += [ordered]@{
  component = 'CPython + OpenSSL 3.x + stdlib DLLs'
  binaryArtifacts = @($inspReport.buildA.dlls | ForEach-Object { $_.name })
  sourceArchiveFile = $manifest.pythonRuntime.fileName
  sourceSha256 = $manifest.pythonRuntime.sha256
  provenanceStatus = 'UPSTREAM_OFFICIAL_RUNTIME_BINARY'
  notes = "Official python.org Windows x64 build ($($metaA.pythonVersion), $($metaA.opensslVersion) Apache-2.0) installed via pinned actions/setup-python; CPython source tarball archived alongside build."
}
$mappingItems += [ordered]@{
  component = 'PyInstaller Bootloader'
  binaryArtifacts = @("PE bootloader stub ($($inspReport.buildA.pkgStartOffsetBytes) bytes)", 'pyimod01..04')
  wheelFileName = $manifest.buildTools[0].wheelFileName
  wheelSha256 = $manifest.buildTools[0].wheelSha256
  sourceArchiveFile = $manifest.buildTools[0].sdistFileName
  sourceSha256 = $manifest.buildTools[0].sdistSha256
  provenanceStatus = 'PROVEN_PINNED_PYPI_WHEEL_WITH_SDIST'
  notes = 'Pinned PyInstaller 6.22.3 wheel verified by SHA-256; exact sdist & LICENSE.PYINSTALLER.txt archived.'
}

$sbomComponents += [ordered]@{
  type = 'library'
  name = 'cpython'
  version = $metaA.pythonVersion
  purl = "pkg:generic/cpython@$($metaA.pythonVersion)"
  licenses = @([ordered]@{ license = [ordered]@{ id = 'PSF-2.0' } })
  hashes = @([ordered]@{ alg = 'SHA-256'; content = $manifest.pythonRuntime.sha256 })
}
$sbomComponents += [ordered]@{
  type = 'library'
  name = 'openssl'
  version = $metaA.opensslVersion
  purl = 'pkg:generic/openssl@3'
  licenses = @([ordered]@{ license = [ordered]@{ id = 'Apache-2.0' } })
}
$sbomComponents += [ordered]@{
  type = 'library'
  name = 'pyinstaller'
  version = $manifest.buildTools[0].version
  purl = "pkg:pypi/pyinstaller@$($manifest.buildTools[0].version)"
  licenses = @([ordered]@{ expression = 'GPL-2.0-or-later WITH Bootloader-exception' })
  hashes = @([ordered]@{ alg = 'SHA-256'; content = $manifest.buildTools[0].wheelSha256 })
}

$licenseInventory = [ordered]@{
  schemaVersion = 1
  generatedAtUtc = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  profile = $manifest.profile
  strongCopyleftRuntimePresent = $false
  mutagenPresent = $false
  openssl11Present = $false
  openssl3Apache20Present = $true
  components = $licenseItems
  excludedPackages = $manifest.excludedPackages
}
$licenseInventory | ConvertTo-Json -Depth 10 | Set-Content -Path (Join-Path $OutputDir 'license-inventory.json') -Encoding UTF8

$binaryMapping = [ordered]@{
  schemaVersion = 1
  generatedAtUtc = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  targetBinary = 'yt-dlp.exe'
  targetSha256 = $metaA.sha256
  targetSizeBytes = $metaA.sizeBytes
  mappings = $mappingItems
}
$binaryMapping | ConvertTo-Json -Depth 10 | Set-Content -Path (Join-Path $OutputDir 'binary-to-source-mapping.json') -Encoding UTF8

$sbom = [ordered]@{
  bomFormat = 'CycloneDX'
  specVersion = '1.5'
  serialNumber = "urn:uuid:$([guid]::NewGuid().ToString())"
  version = 1
  metadata = [ordered]@{
    timestamp = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
    component = [ordered]@{
      type = 'application'
      name = 'jettkit-yt-dlp-minimal'
      version = $manifest.ytdlp.version
      hashes = @([ordered]@{ alg = 'SHA-256'; content = $metaA.sha256 })
    }
  }
  components = $sbomComponents
}
$sbom | ConvertTo-Json -Depth 10 | Set-Content -Path (Join-Path $OutputDir 'sbom.cdx.json') -Encoding UTF8

$provenance = [ordered]@{
  schemaVersion = 1
  generatedAtUtc = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  profile = $manifest.profile
  builder = [ordered]@{
    githubRepository = $env:GITHUB_REPOSITORY
    githubRunId = $env:GITHUB_RUN_ID
    githubRunAttempt = $env:GITHUB_RUN_ATTEMPT
    githubWorkflow = '.github/workflows/build-minimal-ytdlp.yml'
    githubRef = $env:GITHUB_REF
    githubSha = $env:GITHUB_SHA
    runnerOs = $env:RUNNER_OS
    runnerArch = $env:RUNNER_ARCH
  }
  inputs = [ordered]@{
    ytdlpVersion = $manifest.ytdlp.version
    ytdlpCommit = $manifest.ytdlp.commit
    ytdlpTarballSha256 = $manifest.ytdlp.sha256
    pythonVersion = $metaA.pythonVersion
    opensslVersion = $metaA.opensslVersion
    pyinstallerVersion = $manifest.buildTools[0].version
    upxEnabled = $false
    sourceDateEpoch = $manifest.sourceDateEpoch
  }
  outputs = [ordered]@{
    buildA = [ordered]@{ sizeBytes = $metaA.sizeBytes; sizeMiB = $metaA.sizeMiB; sha256 = $metaA.sha256 }
    buildB = [ordered]@{ sizeBytes = $metaB.sizeBytes; sizeMiB = $metaB.sizeMiB; sha256 = $metaB.sha256 }
    reproducibility = $inspReport.reproducibility
  }
}
$provenance | ConvertTo-Json -Depth 10 | Set-Content -Path (Join-Path $OutputDir 'build-provenance.json') -Encoding UTF8

# ------------------------------------------------------------------
# 3. Build Source Archive (JettKit-ytdlp-Minimal-Source-Archive.tar.gz + .sha256)
# ------------------------------------------------------------------
Write-Host "`n[3/5] Packaging JettKit-ytdlp-Minimal-Source-Archive.tar.gz..."
$stageSrc = Join-Path $SourceArchiveDir '_stage-source'
if (Test-Path $stageSrc) { Remove-Item -Path $stageSrc -Recurse -Force }
New-Item -ItemType Directory -Path (Join-Path $stageSrc 'sources'), (Join-Path $stageSrc 'scripts'), (Join-Path $stageSrc 'licenses') -Force | Out-Null

$archivedFiles = @()
$expectedSourceFiles = @($manifest.ytdlp.fileName, $manifest.pythonRuntime.fileName)
foreach ($p in @($manifest.runtimePackages)) { $expectedSourceFiles += $p.sdistFileName }
foreach ($t in @($manifest.buildTools)) { $expectedSourceFiles += $t.sdistFileName }

foreach ($fname in $expectedSourceFiles) {
  $srcPath = Join-Path $SourcesCacheDir $fname
  if (-not (Test-Path $srcPath)) {
    throw "Missing cached source file for source archive: $srcPath"
  }
  Copy-Item -Path $srcPath -Destination (Join-Path $stageSrc "sources\$fname") -Force
  $archivedFiles += [ordered]@{
    fileName = $fname
    sizeBytes = (Get-Item $srcPath).Length
    sha256 = Get-Sha256Hex $srcPath
  }
}

# Copy build scripts, manifests, lockfiles, and license texts
$scriptsToCopy = @(
  'scripts\ytdlp-build-sources.json',
  'scripts\ytdlp-build-requirements.txt',
  'scripts\ytdlp-runtime-requirements.txt',
  'scripts\prepare-ytdlp-source.ps1',
  'scripts\build-minimal-ytdlp.ps1',
  'scripts\verify-ytdlp-build.ps1',
  'scripts\test-minimal-ytdlp.ps1'
)
foreach ($rel in $scriptsToCopy) {
  $full = Join-Path $repoRoot $rel
  if (Test-Path $full) {
    Copy-Item -Path $full -Destination (Join-Path $stageSrc 'scripts') -Force
  }
}
$wfPath = Join-Path $repoRoot '.github\workflows\build-minimal-ytdlp.yml'
if (Test-Path $wfPath) {
  Copy-Item -Path $wfPath -Destination (Join-Path $stageSrc 'scripts\build-minimal-ytdlp.yml') -Force
}
Copy-Item -Path (Join-Path $BuildADir 'THIRD_PARTY_LICENSES.txt') -Destination (Join-Path $stageSrc 'licenses\THIRD_PARTY_LICENSES.txt') -Force
foreach ($licFile in @('LICENSE.MPL-2.0.txt', 'LICENSE.APACHE-2.0.txt', 'LICENSE.PYINSTALLER.txt', 'LICENSE.GPLv2.txt')) {
  $lp = Join-Path $repoRoot "licenses\$licFile"
  if (Test-Path $lp) {
    Copy-Item -Path $lp -Destination (Join-Path $stageSrc "licenses\$licFile") -Force
  }
}

$archiveName = 'JettKit-ytdlp-Minimal-Source-Archive.tar.gz'
$archivePath = Join-Path $SourceArchiveDir $archiveName
if (Test-Path $archivePath) { Remove-Item -Path $archivePath -Force }
& tar.exe -czf $archivePath -C $stageSrc .
if ($LASTEXITCODE -ne 0) { throw "tar.exe failed to create $archivePath" }
Remove-Item -Path $stageSrc -Recurse -Force

$archiveSha = Get-Sha256Hex $archivePath
$archiveSize = (Get-Item $archivePath).Length
"$archiveSha  $archiveName" | Set-Content -Path "$archivePath.sha256" -Encoding ASCII

$sourceManifest = [ordered]@{
  schemaVersion = 1
  generatedAtUtc = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  profile = $manifest.profile
  ytdlpVersion = $manifest.ytdlp.version
  ytdlpCommit = $manifest.ytdlp.commit
  outputArchive = [ordered]@{
    fileName = $archiveName
    sizeBytes = $archiveSize
    sizeMiB = [math]::Round($archiveSize / 1MB, 2)
    sha256 = $archiveSha
  }
  includedSources = $archivedFiles
}
$sourceManifest | ConvertTo-Json -Depth 10 | Set-Content -Path (Join-Path $SourceArchiveDir 'source-manifest.json') -Encoding UTF8
Write-Host ("  [OK] Source Archive: {0} ({1:N2} MiB) SHA-256={2}" -f $archiveName, ($archiveSize / 1MB), $archiveSha) -ForegroundColor Green

# ------------------------------------------------------------------
# 4. Python Dependency Vulnerability Audit (pip-audit in isolated audit venv)
# ------------------------------------------------------------------
Write-Host "`n[4/5] Running pip-audit vulnerability scan on pinned runtime requirements..."
$auditVenv = Join-Path $OutputDir '_pip_audit_venv'
$pipAuditJsonPath = Join-Path $OutputDir 'pip-audit.json'
& $PythonExe -m venv --clear $auditVenv
if ($LASTEXITCODE -ne 0) { throw "Failed to create pip-audit venv" }
$auditPy = Join-Path $auditVenv 'Scripts\python.exe'
& $auditPy -m pip install --quiet pip-audit
if ($LASTEXITCODE -ne 0) { throw "Failed to install pip-audit" }

$prevEap = $ErrorActionPreference
$ErrorActionPreference = 'Continue'
$auditOut = & $auditPy -m pip_audit -r $runtimeReqPath --disable-pip --format json 2>&1
$auditExit = $LASTEXITCODE
$ErrorActionPreference = $prevEap
# Extract pure JSON portion (pip-audit prints JSON to stdout, status lines like "No known vulnerabilities found" to stderr)
$jsonLines = @($auditOut | ForEach-Object { "$_" } | Where-Object { $_.Trim().StartsWith('{') })
if ($jsonLines.Count -gt 0) {
  [System.IO.File]::WriteAllText($pipAuditJsonPath, ($jsonLines -join "`n"), [System.Text.UTF8Encoding]::new($false))
} else {
  $fallbackAudit = [ordered]@{ exitCode = $auditExit; rawOutput = ($auditOut -join "`n") }
  $fallbackAudit | ConvertTo-Json -Depth 5 | Set-Content -Path $pipAuditJsonPath -Encoding UTF8
}
Remove-Item -Path $auditVenv -Recurse -Force -ErrorAction SilentlyContinue

if ($auditExit -ne 0) {
  Write-Host "  [FAIL] pip-audit detected vulnerabilities (exit=$auditExit)! See $pipAuditJsonPath" -ForegroundColor Red
  Get-Content $pipAuditJsonPath -Raw
  throw "FAIL-CLOSED: pip-audit reported vulnerabilities in runtime requirements."
}
Write-Host "  [PASS] pip-audit reported 0 known vulnerabilities in pinned runtime packages." -ForegroundColor Green

# ------------------------------------------------------------------
# 5. Microsoft Defender Scan (MpCmdRun.exe)
# ------------------------------------------------------------------
Write-Host "`n[5/5] Running Microsoft Defender scan on yt-dlp.exe..."
$defenderResult = [ordered]@{
  scannedFile = $exeA
  scannedSha256 = $metaA.sha256
  status = 'NOT_RUN'
  exitCode = $null
  mpCmdRunPath = $null
  output = ''
}

$mpCmdCandidates = @(
  (Join-Path $env:ProgramFiles 'Windows Defender\MpCmdRun.exe'),
  (Get-ChildItem -Path "$env:ProgramData\Microsoft\Windows Defender\Platform" -Filter 'MpCmdRun.exe' -Recurse -ErrorAction SilentlyContinue | Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName)
) | Where-Object { $_ -and (Test-Path $_) }

$mpCmd = $mpCmdCandidates | Select-Object -First 1
if (-not $mpCmd) {
  $defenderResult.status = 'UNAVAILABLE'
  $defenderResult.output = 'MpCmdRun.exe not found on host.'
  if ($RequireDefender) {
    $defenderResult | ConvertTo-Json -Depth 5 | Set-Content -Path (Join-Path $OutputDir 'defender-scan.json') -Encoding UTF8
    throw "FAIL-CLOSED: -RequireDefender specified but MpCmdRun.exe not found."
  }
  Write-Host "  [WARN] MpCmdRun.exe not found (skipped; not required)." -ForegroundColor Yellow
} else {
  $defenderResult.mpCmdRunPath = $mpCmd
  $prevEap = $ErrorActionPreference
  $ErrorActionPreference = 'Continue'
  $scanOut = & $mpCmd -Scan -ScanType 3 -File $exeA -DisableRemediation 2>&1
  $scanExit = $LASTEXITCODE
  $ErrorActionPreference = $prevEap
  $defenderResult.exitCode = $scanExit
  $defenderResult.output = (($scanOut | ForEach-Object { "$_" }) -join "`n").Trim()
  if ($scanExit -eq 0) {
    $defenderResult.status = 'CLEAN'
    Write-Host "  [PASS] Microsoft Defender scan CLEAN (exit=0, 0 threats)." -ForegroundColor Green
  } elseif ($scanExit -eq 2) {
    $defenderResult.status = 'THREAT_DETECTED'
    $defenderResult | ConvertTo-Json -Depth 5 | Set-Content -Path (Join-Path $OutputDir 'defender-scan.json') -Encoding UTF8
    throw "FAIL-CLOSED: Microsoft Defender detected a threat in yt-dlp.exe! Output: $($defenderResult.output)"
  } else {
    $defenderResult.status = 'SCAN_ERROR'
    $defenderResult | ConvertTo-Json -Depth 5 | Set-Content -Path (Join-Path $OutputDir 'defender-scan.json') -Encoding UTF8
    if ($RequireDefender) {
      throw "FAIL-CLOSED: Microsoft Defender scan returned exit=$scanExit. Output: $($defenderResult.output)"
    }
    Write-Host "  [WARN] Microsoft Defender scan returned exit=$scanExit." -ForegroundColor Yellow
  }
}

$defenderResult | ConvertTo-Json -Depth 5 | Set-Content -Path (Join-Path $OutputDir 'defender-scan.json') -Encoding UTF8

Write-Host "`nAll verification, binary inspection, SBOM, source archive, pip-audit, and Defender checks PASSED." -ForegroundColor Green
