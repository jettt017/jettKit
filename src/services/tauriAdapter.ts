import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import { demoAdapter } from "./demoAdapter";
import type {
  AppSettings,
  AudioJobOptions,
  AudioWaveformResult,
  DownloadAnalysisProgressEvent,
  DownloadAnalysisResult,
  DownloadJobOptions,
  EngineCapability,
  HistoryItem,
  ImageJobOptions,
  ImagePreviewOptions,
  ImagePreviewResult,
  InspectedInput,
  JettKitService,
  JobItem,
  JobProgressEvent,
  PdfJobOptions,
  PdfThumbnailResponse,
  ThumbnailCacheStats,
  ThumbnailRequest,
  ThumbnailResult,
  VideoFilmstripFrameEvent,
  VideoFilmstripResult,
  VideoJobOptions,
  VideoMergeCompatibility,
} from "./types";

const CAPABILITIES_CACHE_TTL_MS = 60_000;
let cachedCapabilities: { data: EngineCapability[]; fetchedAt: number } | null = null;
let inFlightCapabilities: Promise<EngineCapability[]> | null = null;

/**
 * Phase 2 native Tauri v2 IPC adapter.
 * Communicates directly with Rust commands, SQLite storage, and the single-worker queue.
 */
export const tauriAdapter: JettKitService = {
  mode: "native",

  async getCapabilities(forceRefresh = false): Promise<EngineCapability[]> {
    if (
      !forceRefresh &&
      cachedCapabilities &&
      Date.now() - cachedCapabilities.fetchedAt < CAPABILITIES_CACHE_TTL_MS
    ) {
      return cachedCapabilities.data;
    }
    if (!forceRefresh && inFlightCapabilities) {
      return inFlightCapabilities;
    }
    const req = invoke<EngineCapability[]>("get_capabilities", {
      forceRefresh,
    })
      .then((data) => {
        cachedCapabilities = { data, fetchedAt: Date.now() };
        return data;
      })
      .finally(() => {
        if (inFlightCapabilities === req) {
          inFlightCapabilities = null;
        }
      });
    inFlightCapabilities = req;
    return req;
  },

  async inspectFile(file: File): Promise<InspectedInput> {
    const maybePath = (file as File & { path?: string }).path;
    if (maybePath) {
      return invoke<InspectedInput>("inspect_input", { path: maybePath });
    }
    throw new Error(
      "Native file path is unavailable. Use Browse files or drag and drop directly from Windows Explorer."
    );
  },

  async inspectPath(path: string): Promise<InspectedInput> {
    return invoke<InspectedInput>("inspect_input", { path });
  },

  async pickSupportedFiles(): Promise<string[]> {
    const selected = await open({
      multiple: true,
      directory: false,
      filters: [
        {
          name: "Supported Media & PDF",
          extensions: [
            "png",
            "webp",
            "jpg",
            "jpeg",
            "mp4",
            "mov",
            "mkv",
            "webm",
            "avi",
            "m4v",
            "mp3",
            "wav",
            "flac",
            "aac",
            "m4a",
            "ogg",
            "opus",
            "pdf",
          ],
        },
      ],
    });
    if (Array.isArray(selected)) {
      return selected.filter((item): item is string => typeof item === "string");
    }
    if (typeof selected === "string") return [selected];
    return [];
  },

  async pickImageFile(): Promise<string | null> {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [
        {
          name: "Images (PNG, WebP, JPEG)",
          extensions: ["png", "webp", "jpg", "jpeg"],
        },
      ],
    });
    if (typeof selected === "string") return selected;
    return null;
  },

  async pickVideoFile(): Promise<string | null> {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [
        {
          name: "Videos (MP4, MOV, MKV, WebM)",
          extensions: ["mp4", "mov", "mkv", "webm", "avi", "m4v"],
        },
      ],
    });
    if (typeof selected === "string") return selected;
    return null;
  },

  async pickVideoFiles(): Promise<string[]> {
    const selected = await open({
      multiple: true,
      directory: false,
      filters: [
        {
          name: "Videos (MP4, MOV, MKV, WebM)",
          extensions: ["mp4", "mov", "mkv", "webm", "avi", "m4v"],
        },
      ],
    });
    if (Array.isArray(selected)) {
      return selected.filter((item): item is string => typeof item === "string");
    }
    if (typeof selected === "string") return [selected];
    return [];
  },

  async checkMergeCompatibility(paths: string[]): Promise<VideoMergeCompatibility> {
    return invoke<VideoMergeCompatibility>("check_merge_compatibility", { paths });
  },

  async pickAudioFile(): Promise<string | null> {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [
        {
          name: "Audio (MP3, WAV, FLAC, M4A, OGG)",
          extensions: ["mp3", "wav", "flac", "aac", "m4a", "ogg", "opus"],
        },
      ],
    });
    if (typeof selected === "string") return selected;
    return null;
  },

  async pickAudioFiles(): Promise<string[]> {
    const selected = await open({
      multiple: true,
      directory: false,
      filters: [
        {
          name: "Audio (MP3, WAV, FLAC, M4A, OGG)",
          extensions: ["mp3", "wav", "flac", "aac", "m4a", "ogg", "opus"],
        },
      ],
    });
    if (Array.isArray(selected)) {
      return selected.filter((item): item is string => typeof item === "string");
    }
    if (typeof selected === "string") return [selected];
    return [];
  },

  async pickPdfFile(): Promise<string | null> {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [{ name: "PDF Documents", extensions: ["pdf"] }],
    });
    if (typeof selected === "string") return selected;
    return null;
  },

  async pickPdfFiles(): Promise<string[]> {
    const selected = await open({
      multiple: true,
      directory: false,
      filters: [{ name: "PDF Documents", extensions: ["pdf"] }],
    });
    if (Array.isArray(selected)) {
      return selected.filter((item): item is string => typeof item === "string");
    }
    if (typeof selected === "string") return [selected];
    return [];
  },

  async pickImageFiles(): Promise<string[]> {
    const selected = await open({
      multiple: true,
      directory: false,
      filters: [
        {
          name: "Images (PNG, JPEG, WebP)",
          extensions: ["png", "jpg", "jpeg", "webp"],
        },
      ],
    });
    if (Array.isArray(selected)) {
      return selected.filter((item): item is string => typeof item === "string");
    }
    if (typeof selected === "string") return [selected];
    return [];
  },

  async pickOutputFolder(defaultDir?: string): Promise<string | null> {
    const selected = await open({
      multiple: false,
      directory: true,
      defaultPath: defaultDir,
    });
    if (typeof selected === "string") return selected;
    return null;
  },

  async enqueueImageJob(
    sourcePath: string,
    options: ImageJobOptions
  ): Promise<JobItem> {
    return invoke<JobItem>("enqueue_job", {
      request: {
        sourcePath,
        options,
      },
    });
  },

  async previewImageEncode(
    sourcePath: string,
    options: ImagePreviewOptions
  ): Promise<ImagePreviewResult> {
    return invoke<ImagePreviewResult>("preview_image_encode", {
      sourcePath,
      options,
    });
  },

  async enqueueVideoJob(
    sourcePath: string,
    options: VideoJobOptions
  ): Promise<JobItem> {
    return invoke<JobItem>("enqueue_video_job", {
      request: {
        sourcePath,
        options,
      },
    });
  },

  async enqueueAudioJob(
    sourcePath: string,
    options: AudioJobOptions
  ): Promise<JobItem> {
    const sampleRateHz = options.sampleRate.includes("96")
      ? 96_000
      : options.sampleRate.includes("44.1")
        ? 44_100
        : 48_000;
    const channels = options.channels === "Mono" ? 1 : 2;
    return invoke<JobItem>("enqueue_audio_job", {
      request: {
        sourcePath,
        options: {
          mode: options.mode,
          format: options.format,
          bitrateKbps: options.bitrateKbps,
          sampleRateHz,
          channels,
          startSec: options.mode === "trim" ? options.startSec : undefined,
          endSec: options.mode === "trim" ? options.endSec : undefined,
          mergePaths: options.mode === "merge" ? options.mergePaths : undefined,
          normalize: options.normalize ?? false,
          outputDir: options.outputDir,
        },
      },
    });
  },

  async enqueuePdfJob(
    sourcePath: string,
    options: PdfJobOptions
  ): Promise<JobItem> {
    return invoke<JobItem>("enqueue_pdf_job", {
      request: {
        sourcePath,
        options,
      },
    });
  },

  async analyzeDownloadUrl(
    url: string,
    _scenario?: "ok" | "invalid" | "offline" | "private" | "restricted",
    requestId?: string
  ): Promise<DownloadAnalysisResult> {
    return invoke<DownloadAnalysisResult>("analyze_download_url", {
      url,
      requestId: requestId ?? null,
    });
  },

  async cancelDownloadAnalysis(requestId: string): Promise<boolean> {
    return invoke<boolean>("cancel_download_analysis", { requestId });
  },

  async subscribeDownloadAnalysisProgress(
    onProgress: (event: DownloadAnalysisProgressEvent) => void
  ): Promise<() => void> {
    const unlisten = await listen<DownloadAnalysisProgressEvent>(
      "download_analysis_progress",
      (event) => onProgress(event.payload)
    );
    return () => {
      unlisten();
    };
  },

  async getMediaThumbnail(request: ThumbnailRequest): Promise<ThumbnailResult> {
    return invoke<ThumbnailResult>("get_media_thumbnail", { request });
  },

  async cancelThumbnailRequest(requestId: string): Promise<boolean> {
    return invoke<boolean>("cancel_thumbnail_request", { requestId });
  },

  async getThumbnailCacheStats(): Promise<ThumbnailCacheStats> {
    return invoke<ThumbnailCacheStats>("get_thumbnail_cache_stats");
  },

  async clearThumbnailCache(): Promise<ThumbnailCacheStats> {
    return invoke<ThumbnailCacheStats>("clear_thumbnail_cache");
  },

  async generateVideoFilmstrip(
    path: string,
    count: number,
    width: number,
    requestId?: string
  ): Promise<VideoFilmstripResult> {
    return invoke<VideoFilmstripResult>("generate_video_filmstrip", {
      path,
      count,
      width,
      requestId: requestId ?? null,
    });
  },

  async subscribeVideoFilmstripFrame(
    onFrame: (event: VideoFilmstripFrameEvent) => void
  ): Promise<() => void> {
    const unlisten = await listen<VideoFilmstripFrameEvent>(
      "video_filmstrip_frame",
      (event) => onFrame(event.payload)
    );
    return () => {
      unlisten();
    };
  },

  async generateAudioWaveform(
    path: string,
    buckets = 360,
    requestId?: string
  ): Promise<AudioWaveformResult> {
    return invoke<AudioWaveformResult>("generate_audio_waveform", {
      path,
      buckets,
      requestId: requestId ?? null,
    });
  },

  async enqueueDownloadJob(options: DownloadJobOptions): Promise<JobItem> {
    return invoke<JobItem>("enqueue_download_job", {
      request: options,
    });
  },

  async renderPdfThumbnail(
    path: string,
    page: number,
    maxWidth = 280
  ): Promise<PdfThumbnailResponse> {
    return invoke<PdfThumbnailResponse>("render_pdf_page_thumbnail", {
      path,
      page,
      maxWidth,
    });
  },

  async listJobs(): Promise<JobItem[]> {
    return invoke<JobItem[]>("list_jobs");
  },

  async cancelJob(jobId: string): Promise<JobItem> {
    return invoke<JobItem>("cancel_job", { jobId });
  },

  async retryJob(jobId: string, newOutputDir?: string): Promise<JobItem> {
    return invoke<JobItem>("retry_job", {
      jobId,
      newOutputDir: newOutputDir ?? null,
    });
  },

  async listHistory(): Promise<HistoryItem[]> {
    return invoke<HistoryItem[]>("list_history");
  },

  async deleteHistoryItem(historyId: string): Promise<void> {
    return invoke<void>("delete_history_item", { historyId });
  },

  async clearHistory(ids: string[]): Promise<number> {
    return invoke<number>("clear_history", { ids });
  },

  async openOutputFolder(dir: string, fileName?: string): Promise<void> {
    return invoke<void>("open_output_folder", {
      dir,
      fileName: fileName ?? null,
    });
  },

  async validateOutputFolder(dir: string): Promise<void> {
    return invoke<void>("validate_output_folder", { dir });
  },

  async getSettings(): Promise<AppSettings> {
    return invoke<AppSettings>("get_settings");
  },

  async saveSettings(settings: AppSettings): Promise<AppSettings> {
    return invoke<AppSettings>("save_settings", { settings });
  },

  async confirmForceCloseApp(): Promise<void> {
    return invoke<void>("confirm_force_close_app");
  },

  async subscribeCloseGuard(
    onRequested: (activeCount: number) => void
  ): Promise<() => void> {
    const unlisten = await listen<number>(
      "app_close_requested_with_active_jobs",
      (event) => onRequested(typeof event.payload === "number" ? event.payload : 1)
    );
    return () => {
      unlisten();
    };
  },

  async subscribeJobEvents(handlers: {
    onProgress: (event: JobProgressEvent) => void;
    onUpdated: (job: JobItem) => void;
  }): Promise<() => void> {
    const unlistenProgress = await listen<JobProgressEvent>(
      "job_progress",
      (event) => handlers.onProgress(event.payload)
    );
    const unlistenUpdated = await listen<JobItem>("job_updated", (event) =>
      handlers.onUpdated(event.payload)
    );
    return () => {
      unlistenProgress();
      unlistenUpdated();
    };
  },

  createDemoInput(kind) {
    return demoAdapter.createDemoInput(kind);
  },

  async analyzeUrl(url: string) {
    const res = await invoke<DownloadAnalysisResult>("analyze_download_url", { url });
    const platformMap = {
      youtube: "YouTube",
      tiktok: "TikTok",
      instagram: "Instagram",
    } as const;
    const durSec = Math.max(0, Math.round(res.durationSec ?? 0));
    const mins = Math.floor(durSec / 60);
    const secs = durSec % 60;
    return {
      url: res.sanitizedUrl,
      platform: platformMap[res.platform],
      title: res.title,
      channel: res.uploader ?? "Unknown creator",
      durationLabel: durSec > 0 ? `${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}` : "—",
      formats: res.formats.map((f) => ({
        id: f.id,
        label: f.label,
        container: f.container.toUpperCase(),
        estimatedSizeLabel: f.estimatedSizeBytes
          ? `~${(f.estimatedSizeBytes / (1024 * 1024)).toFixed(1)} MB`
          : "Size unknown",
        hasAudio: true,
      })),
      isDemo: false,
    };
  },

  estimateImageOutputBytes(input, options) {
    return demoAdapter.estimateImageOutputBytes(input, options);
  },

  calculateVideoBitrateKbps(targetMb, durationSec, audioBitrateKbps) {
    return demoAdapter.calculateVideoBitrateKbps(targetMb, durationSec, audioBitrateKbps);
  },
};
