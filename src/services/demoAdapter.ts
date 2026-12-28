import type {
  DownloadAnalysisResult,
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
    status: "not_connected",
  },
  {
    id: "ytdlp",
    name: "yt-dlp",
    status: "not_connected",
  },
  {
    id: "image-rust",
    name: "Image engine",
    status: "not_connected",
  },
  {
    id: "pdf-rust",
    name: "PDF engine",
    status: "not_connected",
  },
];

function makeLocalIso(daysAgo: number, hours: number, minutes: number): string {
  const d = new Date();
  d.setDate(d.getDate() - daysAgo);
  d.setHours(hours, minutes, 0, 0);
  return d.toISOString();
}

export const INITIAL_DEMO_HISTORY: HistoryItem[] = [
  {
    id: "hist-demo-1",
    sourceName: "Bali Sunset-raw.mp4",
    outputName: "Bali Sunset.mp4",
    outputDir: "C:\\Users\\JettKit\\Output",
    operation: "video_compress",
    operationLabel: "Compressed video",
    sourceDetail: "Compressed from MP4 (H.264)",
    dimensions: "1920 × 1080",
    completedAt: "10:24",
    completedAtIso: makeLocalIso(0, 10, 24),
    inputBytes: 146_200_000,
    outputBytes: 28_500_000,
    status: "completed",
    fileExists: true,
    isDemo: true,
  },
  {
    id: "hist-demo-2",
    sourceName: "Cover.png",
    outputName: "Cover.webp",
    outputDir: "C:\\Users\\JettKit\\Output",
    operation: "image_convert",
    operationLabel: "Converted image",
    sourceDetail: "Converted from PNG",
    dimensions: "3840 × 2160",
    completedAt: "09:57",
    completedAtIso: makeLocalIso(0, 9, 57),
    inputBytes: 5_800_000,
    outputBytes: 1_200_000,
    status: "completed",
    fileExists: true,
    isDemo: true,
  },
  {
    id: "hist-demo-3",
    sourceName: "Ambient.wav",
    outputName: "Ambient.mp3",
    outputDir: "C:\\Users\\JettKit\\Output",
    operation: "audio_convert",
    operationLabel: "Extracted audio",
    sourceDetail: "Converted from WAV",
    completedAt: "09:41",
    completedAtIso: makeLocalIso(0, 9, 41),
    inputBytes: 72_500_000,
    outputBytes: 3_600_000,
    status: "completed",
    fileExists: true,
    isDemo: true,
  },
  {
    id: "hist-demo-4",
    sourceName: "Trip Photo.png",
    outputName: "Trip Photo.jpg",
    outputDir: "C:\\Users\\JettKit\\Output",
    operation: "image_convert",
    operationLabel: "Converted image",
    sourceDetail: "Converted from PNG",
    dimensions: "2560 × 1440",
    completedAt: "Yesterday 16:48",
    completedAtIso: makeLocalIso(1, 16, 48),
    inputBytes: 8_400_000,
    outputBytes: 2_100_000,
    status: "completed",
    fileExists: true,
    isDemo: true,
  },
  {
    id: "hist-demo-5",
    sourceName: "Itinerary-parts.pdf",
    outputName: "Itinerary.pdf",
    outputDir: "C:\\Users\\JettKit\\Output",
    operation: "pdf_merge",
    operationLabel: "Merged 3 PDFs",
    sourceDetail: "3 PDF documents",
    completedAt: "Yesterday 14:20",
    completedAtIso: makeLocalIso(1, 14, 20),
    inputBytes: 2_400_000,
    outputBytes: 2_700_000,
    status: "completed",
    fileExists: true,
    isDemo: true,
  },
  {
    id: "hist-demo-6",
    sourceName: "Laporan-draft.pdf",
    outputName: "Laporan.pdf",
    outputDir: "C:\\Users\\JettKit\\Documents\\Exports",
    operation: "pdf_merge",
    operationLabel: "Merged 2 PDFs",
    sourceDetail: "2 PDF documents",
    completedAt: "Yesterday 11:03",
    completedAtIso: makeLocalIso(1, 11, 3),
    inputBytes: 6_120_000,
    outputBytes: 5_840_000,
    status: "completed",
    fileExists: false,
    isDemo: true,
  },
];

export const INITIAL_DEMO_JOBS: JobItem[] = [
  {
    id: "job-demo-active",
    title: "Bali Sunset.mp4",
    sourceName: "Bali Sunset.mp4",
    outputName: "Bali Sunset (compressed).mp4",
    outputDir: "C:\\Users\\JettKit\\Output",
    operation: "video_compress",
    operationLabel: "Compress video",
    status: "running",
    stageLabel: "Compressing video",
    progress: 68,
    etaSec: 42,
    inputBytes: 146_200_000,
    outputBytes: 28_500_000,
    createdAt: "10:24",
    isDemo: true,
  },
  {
    id: "job-demo-next-1",
    title: "Cover.png",
    sourceName: "Cover.png",
    outputName: "Cover.jpg",
    outputDir: "C:\\Users\\JettKit\\Output",
    operation: "image_convert",
    operationLabel: "Convert image to JPG",
    status: "queued",
    stageLabel: "Waiting",
    progress: 0,
    inputBytes: 5_800_000,
    outputBytes: 1_200_000,
    createdAt: "10:25",
    isDemo: true,
  },
  {
    id: "job-demo-next-2",
    title: "Ocean.wav",
    sourceName: "Ocean.wav",
    outputName: "Ocean.mp3",
    outputDir: "C:\\Users\\JettKit\\Output",
    operation: "audio_convert",
    operationLabel: "Extract audio",
    status: "queued",
    stageLabel: "Waiting",
    progress: 0,
    inputBytes: 48_200_000,
    outputBytes: 4_100_000,
    createdAt: "10:26",
    isDemo: true,
  },
  {
    id: "job-demo-fail-1",
    title: "Report.pdf",
    sourceName: "Report.pdf",
    outputName: "Report-compressed.pdf",
    outputDir: "Z:\\Unavailable\\Exports",
    operation: "pdf_merge",
    operationLabel: "Compress PDF",
    status: "failed",
    stageLabel: "Failed",
    progress: null,
    inputBytes: 4_900_000,
    createdAt: "10:15",
    errorMessage: "Output folder unavailable",
    errorCode: "output_folder_unavailable",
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

    if (kind === "pdf") {
      return {
        ...base,
        pageCount: 6,
        isEncrypted: false,
        hasSignature: false,
      };
    }

    return base;
  },

  async checkMergeCompatibility(paths: string[]) {
    return {
      compatible: paths.length >= 2,
      recommendedStrategy: "stream_copy" as const,
      reasons: [],
      totalDurationSec: paths.length * 120,
      totalSizeBytes: paths.length * 48_000_000,
      hasAnyAudio: true,
      allHaveAudio: true,
      targetWidth: 1920,
      targetHeight: 1080,
      targetFps: 30,
    };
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

  async analyzeDownloadUrl(
    url: string,
    scenario: "ok" | "invalid" | "offline" | "private" | "restricted" = "ok"
  ): Promise<DownloadAnalysisResult> {
    await new Promise((r) => setTimeout(r, 380));
    const trimmed = url.trim();
    if (scenario === "invalid" || !/^https:\/\/.+/i.test(trimmed)) {
      throw new Error(
        "[invalid_url] Invalid URL: enter a valid HTTPS link from YouTube, TikTok, or Instagram."
      );
    }
    if (scenario === "offline") {
      throw new Error(
        "[network_error] Network offline: cannot inspect URL. Local compression tools remain available."
      );
    }
    if (scenario === "private") {
      throw new Error(
        "[access_restricted] Access restricted or login required (not supported in v1.0)."
      );
    }
    if (scenario === "restricted") {
      throw new Error(
        "[access_restricted] Platform restriction: stream extraction is currently limited for this URL."
      );
    }

    const lower = trimmed.toLowerCase();
    const platform: DownloadAnalysisResult["platform"] = lower.includes("tiktok")
      ? "tiktok"
      : lower.includes("instagram")
        ? "instagram"
        : "youtube";

    return {
      title:
        platform === "youtube"
          ? "JettKit Local-First Desktop Architecture Walkthrough (Demo)"
          : platform === "tiktok"
            ? "Glassmorphism UI Micro-Interactions Showcase (Demo)"
            : "Product Design Reel 1080p (Demo)",
      uploader: "JettKit Studio (Demo)",
      durationSec: platform === "youtube" ? 504 : 45,
      thumbnailUrl: undefined,
      platform,
      extractor: platform === "youtube" ? "Youtube" : platform === "tiktok" ? "TikTok" : "Instagram",
      sanitizedUrl: trimmed.split("?")[0] + (trimmed.includes("v=") ? `?v=${trimmed.split("v=")[1]?.split("&")[0] ?? "demo"}` : ""),
      webpageUrl: trimmed,
      ffmpegMergeAvailable: true,
      isDemo: true,
      formats: [
        {
          id: "best_available",
          label: "Best Available",
          kind: "video",
          formatSelector: "bv*+ba/b",
          container: "mp4",
          width: 1920,
          height: 1080,
          fps: 60,
          videoCodec: "avc1",
          audioCodec: "mp4a",
          audioBitrateKbps: 192,
          estimatedSizeBytes: 64_200_000,
          requiresFfmpegMerge: true,
        },
        {
          id: "p1080",
          label: "1080p",
          kind: "video",
          formatSelector: "bv*[height<=1080]+ba/b[height<=1080]",
          container: "mp4",
          width: 1920,
          height: 1080,
          fps: 30,
          videoCodec: "avc1",
          audioCodec: "mp4a",
          audioBitrateKbps: 192,
          estimatedSizeBytes: 52_400_000,
          requiresFfmpegMerge: true,
        },
        {
          id: "p720",
          label: "720p",
          kind: "video",
          formatSelector: "bv*[height<=720]+ba/b[height<=720]",
          container: "mp4",
          width: 1280,
          height: 720,
          fps: 30,
          videoCodec: "avc1",
          audioCodec: "mp4a",
          audioBitrateKbps: 128,
          estimatedSizeBytes: 28_600_000,
          requiresFfmpegMerge: false,
        },
        {
          id: "p480",
          label: "480p",
          kind: "video",
          formatSelector: "bv*[height<=480]+ba/b[height<=480]",
          container: "mp4",
          width: 854,
          height: 480,
          fps: 30,
          videoCodec: "avc1",
          audioCodec: "mp4a",
          audioBitrateKbps: 128,
          estimatedSizeBytes: 15_200_000,
          requiresFfmpegMerge: false,
        },
        {
          id: "audio_only",
          label: "Audio Only",
          kind: "audio",
          formatSelector: "ba/b",
          container: "m4a",
          audioCodec: "mp4a",
          audioBitrateKbps: 192,
          estimatedSizeBytes: 11_500_000,
          requiresFfmpegMerge: false,
        },
      ],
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
