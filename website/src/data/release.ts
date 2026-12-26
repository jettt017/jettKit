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
  semver: '1.0.0-rc.1',
  versionTag: 'v1.0.0-rc.1',
  versionLabel: 'Version 1.0.0-rc.1',
  channel: 'Pre-release',
  statusMessage:
    'Version 1.0.0-rc.1 (Pre-release) is available for Windows 10/11 (64-bit) public testing.',
  smartScreenNote:
    'Unsigned pre-release installer: if Windows SmartScreen displays "Windows protected your PC", verify the SHA-256 below, then click "More info" -> "Run anyway".',
  systemRequirements:
    'Windows 10 (64-bit, 1903+) or Windows 11 (64-bit) · x64 · 320 MiB free disk space (~234 MiB installed) · WebView2 Runtime (automatic NSIS native fallback)',
  installerFileName: 'JettKit-Setup-1.0.0-rc.1-x64.exe',
  installerSizeMiB: '83.00 MiB',
  sha256: '527419080d51d39f7e82caee7d48cfc5b09e4095fdfeb4646879c78072d9802e',
  downloadUrl:
    'https://github.com/jettt017/jettKit/releases/download/v1.0.0-rc.1/JettKit-Setup-1.0.0-rc.1-x64.exe',
  releasePageUrl:
    'https://github.com/jettt017/jettKit/releases/tag/v1.0.0-rc.1',
};
