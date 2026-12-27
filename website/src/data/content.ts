import { RELEASE_METADATA } from './release';

export interface ToolDemoItem {
  readonly id: string;
  readonly name: string;
  readonly shortName: string;
  readonly icon: string;
  readonly title: string;
  readonly description: string;
  readonly illustration: string;
  readonly tint: string;
  readonly controlLabel: string;
  readonly defaultValue: number;
  readonly min: number;
  readonly max: number;
  readonly step?: number;
  readonly unit: string;
  readonly discreteValues?: readonly number[];
}

export interface FaqItem {
  readonly question: string;
  readonly answer: string;
}

export const TOOLS_DEMO: readonly ToolDemoItem[] = [
  {
    id: 'image',
    name: 'Image Studio',
    shortName: 'Image',
    icon: 'assets/icons/image.svg',
    title: 'Smaller images, same dimensions.',
    description:
      'Convert PNG to WebP, resize a photo, or choose how much detail to keep.',
    illustration: 'assets/illustrations/03-media.webp',
    tint: '#daf8ed',
    controlLabel: 'WebP quality',
    defaultValue: 82,
    min: 1,
    max: 100,
    unit: '%',
  },
  {
    id: 'video',
    name: 'Video Studio',
    shortName: 'Video',
    icon: 'assets/icons/video.svg',
    title: 'Make it fit.',
    description:
      'Set a target size for a video, trim a clip, or pull out the audio track.',
    illustration: 'assets/illustrations/03-media.webp',
    tint: '#e4ddff',
    controlLabel: 'Target size',
    defaultValue: 25,
    min: 5,
    max: 100,
    unit: ' MB',
  },
  {
    id: 'audio',
    name: 'Audio Studio',
    shortName: 'Audio',
    icon: 'assets/icons/audio.svg',
    title: 'Fine-tune your sound.',
    description:
      'Trim recordings, merge tracks, or convert a WAV file to MP3.',
    illustration: 'assets/illustrations/03-media.webp',
    tint: '#ffe4ca',
    controlLabel: 'MP3 bitrate',
    defaultValue: 192,
    min: 64,
    max: 320,
    step: 32,
    unit: ' kbps',
  },
  {
    id: 'pdf',
    name: 'PDF Studio',
    shortName: 'PDF',
    icon: 'assets/icons/pdf.svg',
    title: 'Put pages in order.',
    description:
      'Rearrange, rotate, or split pages. Export a document as individual images.',
    illustration: 'assets/illustrations/04-pdf.webp',
    tint: '#ffe0e9',
    controlLabel: 'Export resolution',
    defaultValue: 150,
    min: 0,
    max: 2,
    unit: ' DPI',
    discreteValues: [72, 150, 300],
  },
  {
    id: 'downloader',
    name: 'Downloader',
    shortName: 'Save',
    icon: 'assets/icons/download.svg',
    title: 'Save a clip for later.',
    description:
      'Preview the available formats and choose a resolution for a permitted download.',
    illustration: 'assets/illustrations/02-downloader.webp',
    tint: '#d5efff',
    controlLabel: 'Sample resolution',
    defaultValue: 720,
    min: 0,
    max: 3,
    unit: 'p',
    discreteValues: [360, 480, 720, 1080],
  },
];

export const FAQ_ITEMS: readonly FaqItem[] = [
  {
    question: 'Why does Windows show a security warning?',
    answer:
      'Windows Defender SmartScreen often warns on new or unsigned desktop installers that have not built download reputation yet. Always download from the official GitHub Releases page and verify the SHA-256 checksum before deciding whether to run setup.',
  },
  {
    question: 'How can I verify my download?',
    answer:
      "Click Verify download in the Security section to compute your installer's SHA-256 locally in your browser, or open Manual verification to compare it with PowerShell's Get-FileHash command against the published release checksum.",
  },
  {
    question: 'Is JettKit digitally signed?',
    answer:
      'Not yet. Current pre-release installers are unsigned while code-signing infrastructure is being prepared for future stable releases. Until signing is active, verify the official SHA-256 checksum before installing.',
  },
  {
    question: 'Can I download JettKit today?',
    answer: `Yes. The ${RELEASE_METADATA.versionTag} pre-release installer for Windows 10/11 (64-bit) is available on GitHub Releases for public testing. The final v1.0.0 release is still pending full release checks.`,
  },
  {
    question: 'Does it work offline?',
    answer:
      'Yes. Image, Video, Audio, and PDF Studio work locally after setup. Downloads and some installation steps need internet access.',
  },
  {
    question: 'Which links can I use?',
    answer:
      'You can try public YouTube and TikTok links for media you have permission to download. Instagram support is limited. Content requiring sign-in is unsupported in this version.',
  },
  {
    question: 'Do I need an account?',
    answer: 'No JettKit account or API key is required for local tools.',
  },
];
