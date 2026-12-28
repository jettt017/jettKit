export interface ReleaseMetadata {
  readonly semver: string;
  readonly versionTag: string;
  readonly versionLabel: string;
  readonly channel: string;
  readonly statusMessage: string;
  readonly smartScreenNote: string;
  readonly systemRequirements: string;
  readonly installerFileName: string;
  readonly installerSizeMiB: string;
  readonly sha256: string;
  readonly downloadUrl: string;
  readonly releasePageUrl: string;
}

export const RELEASE_METADATA: ReleaseMetadata = {
  semver: '1.0.0-rc.3',
  versionTag: 'v1.0.0-rc.3',
  versionLabel: 'Version 1.0.0-rc.3',
  channel: 'Pre-release',
  statusMessage:
    'Version 1.0.0-rc.3 (Pre-release) is available for Windows 10/11 (64-bit) public testing.',
  smartScreenNote:
    'Unsigned pre-release installer: if Windows SmartScreen displays "Windows protected your PC", verify the SHA-256 below, then click "More info" -> "Run anyway".',
  systemRequirements:
    'Windows 10 (64-bit, 1903+) or Windows 11 (64-bit) · x64 · 150 MiB free disk space (~86.43 MiB installed) · WebView2 Runtime (automatic NSIS native fallback)',
  installerFileName: 'JettKit-Setup-1.0.0-rc.3-x64.exe',
  installerSizeMiB: '40.37 MiB',
  sha256: '0db47e8655932b02c6c243da47b0a2abe835728bbd7ab12436e3087d91cd3e77',
  downloadUrl:
    'https://github.com/jettt017/jettKit/releases/download/v1.0.0-rc.3/JettKit-Setup-1.0.0-rc.3-x64.exe',
  releasePageUrl:
    'https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.3',
};
