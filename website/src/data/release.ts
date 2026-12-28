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
  semver: '1.0.0-rc.4',
  versionTag: 'v1.0.0-rc.4',
  versionLabel: 'Version 1.0.0-rc.4',
  channel: 'Pre-release',
  statusMessage:
    'Version 1.0.0-rc.4 (Pre-release) is available for Windows 10/11 (64-bit) public testing.',
  smartScreenNote:
    'Unsigned pre-release installer: if Windows SmartScreen displays "Windows protected your PC", verify the SHA-256 below, then click "More info" -> "Run anyway".',
  systemRequirements:
    'Windows 10 (64-bit, 1903+) or Windows 11 (64-bit) · x64 · 150 MiB free disk space (~87.16 MiB installed) · WebView2 Runtime (automatic NSIS native fallback)',
  installerFileName: 'JettKit-Setup-1.0.0-rc.4-x64.exe',
  installerSizeMiB: '40.55 MiB',
  sha256: '2d8bda439578eeef5faaf7f53374d3cd9a5bb3f225de1d238ab66537d6ca7fb4',
  downloadUrl:
    'https://github.com/jettt017/jettKit/releases/download/v1.0.0-rc.4/JettKit-Setup-1.0.0-rc.4-x64.exe',
  releasePageUrl:
    'https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.4',
};
