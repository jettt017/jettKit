import type {
  DownloaderMetadata,
  EngineCapability,
  HistoryItem,
  ImageJobOptions,
  InspectedInput,
  JettKitService,
  JobItem,
} from "./types";

const DEMO_CAPABILITIES: EngineCapability[] = [
  {
    id: "ffmpeg",
    name: "FFmpeg + FFprobe",
    version: "N-126374-g089a48eb36-20260831",
    status: "ready",
    notes: "Audited in Phase 0 (278 MB static GPL v3). Native IPC wired in Phase 3.",
  },
  {
    id: "ytdlp",
    name: "yt-dlp",
    version: "2026.08.19",
    status: "ready",
    notes: "Audited in Phase 0 (17.01 MB Unlicense). Native integration in Phase 5.",
  },
  {
    id: "image-rust",
    name: "Rust Image Engine (image + webp)",
    version: "Phase 2 target",
    status: "pending_msvc",
    notes: "Deferred until MSVC C++ Build Tools is installed.",
  },
  {
    id: "pdf-rust",
    name: "PDF Engine (lopdf / PDFium)",
    version: "Phase 0 pending",
    status: "pending_msvc",
    notes: "Benchmark & selection deferred until MSVC C++ Build Tools is installed.",
  },
];

export const INITIAL_DEMO_HISTORY: HistoryItem[] = [
  {
    id: "hist-demo-1",
    sourceName: "hero-banner.png",
    outputName: "hero-banner.webp",
    outputDir: "C:\\Users\\Demo\\Downloads\\JettKit",
    operationLabel: "Image Convert (PNG → WebP)",
    completedAt: "Today, 11:10",
    inputBytes: 2_480_000,
    outputBytes: 428_000,
    status: "completed",
    fileExists: true,
    isDemo: true,
  },
  {
    id: "hist-demo-2",
    sourceName: "product-demo.mp4",
    outputName: "product-demo (compressed).mp4",
    outputDir: "C:\\Users\\Demo\\Downloads\\JettKit",
    operationLabel: "Video Compress (Target 25 MB)",
    completedAt: "Today, 10:42",
    inputBytes: 84_500_000,
    outputBytes: 23_900_000,
    status: "completed",
    fileExists: true,
    isDemo: true,
  },
  {
    id: "hist-demo-3",
    sourceName: "slides-draft.pdf",
    outputName: "slides-draft-merged.pdf",
    outputDir: "C:\\Users\\Demo\\Documents\\Exports",
    operationLabel: "PDF Merge (3 files)",
    completedAt: "Yesterday, 19:15",
    inputBytes: 6_120_000,
    outputBytes: 5_840_000,
    status: "completed",
    fileExists: false,
    isDemo: true,
  },
];

export const INITIAL_DEMO_JOBS: JobItem[] = [
  {
    id: "job-demo-1",
    title: "hero-banner.png → hero-banner.webp",
    sourceName: "hero-banner.png",
    outputName: "hero-banner.webp",
    outputDir: "C:\\Users\\Demo\\Downloads\\JettKit",
    operation: "image_convert",
    status: "completed",
    stageLabel: "Completed (Demo simulation)",
    progress: 100,
    inputBytes: 2_480_000,
    outputBytes: 428_000,
    createdAt: "11:10",
    isDemo: true,
  },
];

function detectKind(name: string, mimeType: string): InspectedInput["kind"] {
  const lower = name.toLowerCase();
  if (mimeType.startsWith("image/") || /\.(png|jpe?g|webp|avif|gif)$/.test(lower)) {
    return "image";
  }
  if (mimeType.startsWith("video/") || /\.(mp4|mov|mkv|webm|avi)$/.test(lower)) {
    return "video";
  }
  if (mimeType.startsWith("audio/") || /\.(mp3|wav|flac|aac|m4a)$/.test(lower)) {
    return "audio";
  }
  if (mimeType === "application/pdf" || lower.endsWith(".pdf")) {
    return "pdf";
  }
  return "unknown";
}

export const demoAdapter: JettKitService = {
  mode: "demo",

  async getCapabilities() {
    return DEMO_CAPABILITIES;
  },

  async inspectFile(file: File): Promise<InspectedInput> {
    const kind = detectKind(file.name, file.type);
    const base: InspectedInput = {
      id: `in-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
      name: file.name,
      path: `Demo Browser File / ${file.name}`,
      sizeBytes: file.size || 1_450_000,
      kind,
      mimeType: file.type || "application/octet-stream",
    };

    if (kind === "image") {
      return {
        ...base,
        width: 1920,
        height: 1080,
        hasAlpha: file.name.toLowerCase().endsWith(".png"),
      };
    }

    if (kind === "video") {
      return {
        ...base,
        width: 1920,
        height: 1080,
        durationSec: 185,
        audioBitrateKbps: 128,
      };
    }

    return base;
  },

  createDemoInput(kind): InspectedInput {
    if (kind === "image") {
      return {
        id: `demo-img-${Date.now()}`,
        name: "landing-hero-transparent.png",
        path: "C:\\Users\\Demo\\Pictures\\landing-hero-transparent.png",
        sizeBytes: 2_640_000,
        kind: "image",
        mimeType: "image/png",
        width: 2560,
        height: 1440,
        hasAlpha: true,
      };
    }
    if (kind === "video") {
      return {
        id: `demo-vid-${Date.now()}`,
        name: "screen-recording-1080p.mp4",
        path: "C:\\Users\\Demo\\Videos\\screen-recording-1080p.mp4",
        sizeBytes: 142_000_000,
        kind: "video",
        mimeType: "video/mp4",
        width: 1920,
        height: 1080,
        durationSec: 300,
        audioBitrateKbps: 128,
      };
    }
    if (kind === "audio") {
      return {
        id: `demo-aud-${Date.now()}`,
        name: "podcast-master.wav",
        path: "C:\\Users\\Demo\\Music\\podcast-master.wav",
        sizeBytes: 48_200_000,
        kind: "audio",
        mimeType: "audio/wav",
        durationSec: 270,
        audioBitrateKbps: 1411,
      };
    }
    return {
      id: `demo-pdf-${Date.now()}`,
      name: "q4-product-deck.pdf",
      path: "C:\\Users\\Demo\\Documents\\q4-product-deck.pdf",
      sizeBytes: 9_400_000,
      kind: "pdf",
      mimeType: "application/pdf",
    };
  },

  async analyzeUrl(url, scenario = "ok"): Promise<DownloaderMetadata> {
    await new Promise((r) => setTimeout(r, 420));

    const trimmed = url.trim();
    if (scenario === "invalid" || !/^https:\/\/.+/i.test(trimmed)) {
      throw new Error("Invalid URL: enter a valid HTTPS link from YouTube, TikTok, or Instagram.");
    }
    if (scenario === "offline") {
      throw new Error("Network offline: cannot inspect URL. Local compression tools remain available.");
    }
    if (scenario === "private") {
      throw new Error("Private media: this content requires authentication and cannot be downloaded without permission.");
    }
    if (scenario === "restricted") {
      throw new Error("Platform restriction: stream extraction is currently limited for this URL.");
    }

    const lower = trimmed.toLowerCase();
    const platform: DownloaderMetadata["platform"] = lower.includes("tiktok")
      ? "TikTok"
      : lower.includes("instagram")
        ? "Instagram"
        : "YouTube";

    return {
      url: trimmed,
      platform,
      title:
        platform === "YouTube"
          ? "JettKit Local-First Desktop Architecture Walkthrough (Demo)"
          : platform === "TikTok"
            ? "Glassmorphism UI Micro-Interactions Showcase (Demo)"
            : "Product Design Reel 1080p (Demo)",
      channel: "Jettt Studio (Sample)",
      durationLabel: platform === "YouTube" ? "08:24" : "00:45",
      formats: [
        {
          id: "1080p-mp4",
          label: "1080p Full HD (H.264 + AAC)",
          container: "MP4",
          estimatedSizeLabel: "~64.2 MB",
          hasAudio: true,
        },
        {
          id: "720p-mp4",
          label: "720p HD (H.264 + AAC)",
          container: "MP4",
          estimatedSizeLabel: "~31.8 MB",
          hasAudio: true,
        },
        {
          id: "audio-m4a",
          label: "Audio Only (AAC 192 kbps)",
          container: "M4A",
          estimatedSizeLabel: "~11.5 MB",
          hasAudio: true,
        },
      ],
      isDemo: true,
    };
  },

  estimateImageOutputBytes(input, options: ImageJobOptions): number {
    const qualityFactor = Math.max(0.15, options.quality / 100);
    const resizeFactor =
      options.resizeEnabled && input.width && options.width
        ? Math.min(1, Math.pow(options.width / input.width, 2))
        : 1;
    const formatFactor =
      options.targetFormat === "webp" ? 0.24 : options.targetFormat === "jpeg" ? 0.32 : 0.88;
    return Math.max(12_000, Math.round(input.sizeBytes * formatFactor * qualityFactor * resizeFactor));
  },

  calculateVideoBitrateKbps(targetMb, durationSec, audioBitrateKbps) {
    if (durationSec <= 0 || targetMb <= 0) {
      return {
        videoBitrateKbps: 0,
        feasible: false,
        warning: "Target MB and video duration must be greater than zero.",
      };
    }
    const videoBitrateKbps = Math.round((targetMb * 8000 * 0.97) / durationSec - audioBitrateKbps);
    if (videoBitrateKbps < 250) {
      return {
        videoBitrateKbps,
        feasible: false,
        warning:
          "Target size is too small for this duration. Increase target MB or lower output resolution.",
      };
    }
    return { videoBitrateKbps, feasible: true };
  },
};
