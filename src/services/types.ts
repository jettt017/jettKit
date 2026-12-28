export type NavRoute =
  | "home"
  | "downloader"
  | "video"
  | "audio"
  | "image"
  | "pdf"
  | "queue"
  | "history"
  | "settings";

export type ThemeMode = "system" | "light" | "dark";

export type TransparencyMode = "system" | "full" | "reduced";

export type OnboardingStatus = "pending" | "completed" | "skipped";

export interface OnboardingState {
  status: OnboardingStatus;
  lastStep: number;
}

export type JobStatus =
  | "queued"
  | "running"
  | "paused"
  | "validating"
  | "cancelling"
  | "completed"
  | "cancelled"
  | "failed"
  | "interrupted";

export type JobOperation =
  | "image_convert"
  | "video_compress"
  | "video_convert"
  | "video_trim"
  | "video_merge"
  | "video_extract_audio"
  | "audio_convert"
  | "audio_compress"
  | "audio_trim"
  | "audio_merge"
  | "pdf_merge"
  | "pdf_split"
  | "pdf_reorder"
  | "pdf_rotate"
  | "pdf_images_to_pdf"
  | "pdf_to_images"
  | "pdf_compress"
  | "media_download";

export interface InspectedInput {
  id: string;
  name: string;
  path: string;
  sizeBytes: number;
  kind: "image" | "video" | "audio" | "pdf" | "unknown";
  mimeType: string;
  width?: number;
  height?: number;
  hasAlpha?: boolean;
  durationSec?: number;
  audioBitrateKbps?: number;
  audioSampleRateHz?: number;
  audioChannels?: number;
  hasAudio?: boolean;
  videoCodec?: string;
  audioCodec?: string;
  fps?: number;
  pageCount?: number;
  isEncrypted?: boolean;
  hasSignature?: boolean;
  pdfWarnings?: string[];
}

export interface ImageJobOptions {
  targetFormat: "webp" | "jpeg" | "png";
  quality: number;
  resizeEnabled: boolean;
  width?: number;
  height?: number;
  lockAspectRatio: boolean;
  jpegBackground: string;
  outputDir: string;
}

export interface ImagePreviewOptions {
  targetFormat: "webp" | "jpeg" | "png";
  quality: number;
  resizeEnabled: boolean;
  width?: number;
  height?: number;
  lockAspectRatio: boolean;
  jpegBackground?: string;
  maxPreviewEdge?: number;
}

export interface ImagePreviewResult {
  previewPath: string;
  mimeType: string;
  originalBytes: number;
  previewBytes: number;
  width: number;
  height: number;
  isScaled: boolean;
  cacheHit: boolean;
}

export interface VideoMergeCompatibility {
  compatible: boolean;
  recommendedStrategy: "stream_copy" | "reencode";
  reasons: string[];
  totalDurationSec: number;
  totalSizeBytes: number;
  hasAnyAudio: boolean;
  allHaveAudio: boolean;
  targetWidth?: number;
  targetHeight?: number;
  targetFps?: number;
}

export interface VideoJobOptions {
  mode: "compress" | "convert" | "trim" | "merge" | "extract_audio";
  targetMb: number;
  codec: "h264_aac" | "h265_aac" | "webm_vp9";
  resolution?: "original" | "1080p" | "720p";
  preset?: "balanced" | "high" | "fast";
  audioBitrateKbps: number;
  trimStartSec?: number;
  trimEndSec?: number;
  mergePaths?: string[];
  mergeStrategy?: "auto" | "stream_copy" | "reencode";
  outputDir: string;
}

export interface AudioJobOptions {
  mode: "trim" | "convert" | "compress" | "merge";
  format: "wav" | "mp3" | "flac" | "m4a" | "ogg";
  sampleRate: string;
  bitrateKbps?: number;
  channels: "Stereo" | "Mono";
  startSec: number;
  endSec: number;
  mergePaths?: string[];
  normalize?: boolean;
  outputDir: string;
}

export type PdfOperationMode =
  | "merge"
  | "split"
  | "reorder"
  | "rotate"
  | "images_to_pdf"
  | "pdf_to_images"
  | "compress";

export interface PdfJobOptions {
  mode: PdfOperationMode;
  outputDir: string;
  outputName?: string;
  outputPrefix?: string;
  mergePaths?: string[];
  splitMode?: "range" | "per_page";
  pageRanges?: string;
  pageOrder?: number[];
  rotateAngle?: 90 | 180 | 270;
  pageSize?: "auto" | "a4" | "letter";
  orientation?: "auto" | "portrait" | "landscape";
  marginPt?: number;
  imageFormat?: "png" | "jpeg" | "webp";
  dpi?: number;
  quality?: number;
  compressionPreset?: "low" | "balanced" | "high";
  keepSourceIfLarger?: boolean;
}

export interface PdfThumbnailResponse {
  page: number;
  widthPx: number;
  heightPx: number;
  dataUrl: string;
  cacheHit: boolean;
}

export interface JobItem {
  id: string;
  title: string;
  sourceName: string;
  sourcePath?: string;
  outputName: string;
  outputDir: string;
  outputPath?: string;
  thumbnailPath?: string;
  operation: JobOperation;
  operationLabel?: string;
  status: JobStatus;
  stageLabel: string;
  progress: number | null;
  etaSec?: number;
  speedBytesPerSec?: number;
  inputBytes: number;
  outputBytes?: number;
  createdAt: string;
  errorMessage?: string;
  errorCode?:
    | "output_folder_unavailable"
    | "decode_error"
    | "pdf_encrypted"
    | "pdfium_unavailable"
    | "invalid_url"
    | "unsupported_platform"
    | "unsupported_media_type"
    | "network_error"
    | "access_restricted"
    | "login_required"
    | "private_content"
    | "media_unavailable"
    | "metadata_unavailable"
    | "rate_limited"
    | "extractor_error"
    | "engine_unavailable"
    | "timeout"
    | "parse_error"
    | "validation_failed"
    | "process_error"
    | "insufficient_storage"
    | "cancelled"
    | "unknown";
  isDemo: boolean;
}

export interface HistoryItem {
  id: string;
  sourceName: string;
  outputName: string;
  outputDir: string;
  outputPath?: string;
  operation?: JobOperation;
  operationLabel: string;
  sourceDetail?: string;
  dimensions?: string;
  completedAt: string;
  completedAtIso?: string;
  inputBytes: number;
  outputBytes: number;
  status: "completed" | "failed" | "cancelled";
  fileExists: boolean;
  isDemo: boolean;
}

export type DownloadQualityPresetId =
  | "best_available"
  | "p2160"
  | "p1440"
  | "p1080"
  | "p720"
  | "p480"
  | "p360"
  | "audio_only";

export type DownloadMediaMode = "video" | "audio_only";

export type DownloadAudioFormat = "mp3" | "m4a" | "opus";

export interface DownloadFormatOption {
  id: DownloadQualityPresetId;
  label: string;
  kind: "video" | "audio";
  formatSelector: string;
  container: string;
  width?: number;
  height?: number;
  fps?: number;
  videoCodec?: string;
  audioCodec?: string;
  audioBitrateKbps?: number;
  estimatedSizeBytes?: number;
  requiresFfmpegMerge: boolean;
}

export type ThumbnailKind = "auto" | "video" | "image" | "audio" | "pdf" | "download";

export interface ThumbnailRequest {
  sourcePath: string;
  kind?: ThumbnailKind;
  maxWidth?: number;
  maxHeight?: number;
  requestId?: string;
}

export interface ThumbnailResult {
  status: "ready" | "fallback";
  cacheKey: string;
  resolvedKind: string;
  thumbnailPath?: string;
  width?: number;
  height?: number;
  sizeBytes?: number;
  mimeType?: string;
  cacheHit: boolean;
  fallbackReason?: string;
}

export interface ThumbnailCacheStats {
  cacheDir: string;
  diskBytes: number;
  diskEntries: number;
  memoryEntries: number;
  maxDiskBytes: number;
}

export interface FilmstripFrame {
  index: number;
  timestampSec: number;
  thumbnailPath: string;
  width: number;
  height: number;
}

export interface VideoFilmstripResult {
  status: "ready" | "fallback";
  durationSec: number;
  frames: FilmstripFrame[];
  cacheHit: boolean;
  fallbackReason?: string;
}

export interface VideoFilmstripFrameEvent {
  requestId: string;
  frame: FilmstripFrame;
}

export interface AudioWaveformResult {
  status: "ready" | "fallback";
  durationSec: number;
  sampleRateHz?: number;
  channels?: number;
  buckets: number;
  peaks: number[];
  rms: number[];
  cacheHit: boolean;
  fallbackReason?: string;
}

export interface DownloadAnalysisProgressEvent {
  requestId: string;
  stage: "validating" | "retrieving" | "checking_formats" | "finalizing" | string;
  label: string;
}

export interface DownloadAnalysisResult {
  title: string;
  uploader?: string;
  durationSec?: number;
  thumbnailUrl?: string;
  thumbnailPath?: string;
  defaultFilename?: string;
  platform: "youtube" | "tiktok" | "instagram";
  extractor?: string;
  sanitizedUrl: string;
  webpageUrl: string;
  formats: DownloadFormatOption[];
  ffmpegMergeAvailable: boolean;
  isDemo?: boolean;
}

export interface DownloadJobOptions {
  url: string;
  title?: string;
  mode: DownloadMediaMode;
  quality: DownloadQualityPresetId;
  audioFormat: DownloadAudioFormat;
  customFilename?: string;
  outputDir: string;
  estimatedBytes?: number;
  thumbnailPath?: string;
}

export interface DownloaderFormat {
  id: string;
  label: string;
  container: string;
  estimatedSizeLabel: string;
  hasAudio: boolean;
}

export interface DownloaderMetadata {
  url: string;
  platform: "YouTube" | "TikTok" | "Instagram";
  title: string;
  channel: string;
  durationLabel: string;
  formats: DownloaderFormat[];
  isDemo: boolean;
}

export interface EngineCapability {
  id: string;
  name: string;
  version?: string;
  status: "connected" | "not_connected" | "unavailable" | "error";
  notes?: string;
}

export interface AppSettings {
  theme: ThemeMode;
  defaultOutputDir: string;
  maxConcurrency: number;
  reducedMotion: boolean;
  reducedTransparency: boolean;
  transparencyMode: TransparencyMode;
  hardwareAcceleration: "auto" | "cpu_only";
}

export interface JobProgressEvent {
  id: string;
  status: JobStatus;
  stageLabel: string;
  progress: number | null;
  etaSec?: number;
  speedBytesPerSec?: number;
}

export interface JettKitService {
  readonly mode: "demo" | "native";
  getCapabilities(forceRefresh?: boolean): Promise<EngineCapability[]>;
  inspectFile(file: File): Promise<InspectedInput>;
  inspectPath?(path: string): Promise<InspectedInput>;
  pickSupportedFiles?(): Promise<string[]>;
  pickImageFile?(): Promise<string | null>;
  pickVideoFile?(): Promise<string | null>;
  pickVideoFiles?(): Promise<string[]>;
  checkMergeCompatibility?(paths: string[]): Promise<VideoMergeCompatibility>;
  pickAudioFile?(): Promise<string | null>;
  pickAudioFiles?(): Promise<string[]>;
  pickPdfFile?(): Promise<string | null>;
  pickPdfFiles?(): Promise<string[]>;
  pickImageFiles?(): Promise<string[]>;
  pickOutputFolder?(defaultDir?: string): Promise<string | null>;
  enqueueImageJob?(sourcePath: string, options: ImageJobOptions): Promise<JobItem>;
  previewImageEncode?(
    sourcePath: string,
    options: ImagePreviewOptions
  ): Promise<ImagePreviewResult>;
  enqueueVideoJob?(sourcePath: string, options: VideoJobOptions): Promise<JobItem>;
  enqueueAudioJob?(sourcePath: string, options: AudioJobOptions): Promise<JobItem>;
  enqueuePdfJob?(sourcePath: string, options: PdfJobOptions): Promise<JobItem>;
  analyzeDownloadUrl?(
    url: string,
    scenario?: "ok" | "invalid" | "offline" | "private" | "restricted",
    requestId?: string
  ): Promise<DownloadAnalysisResult>;
  cancelDownloadAnalysis?(requestId: string): Promise<boolean>;
  subscribeDownloadAnalysisProgress?(
    onProgress: (event: DownloadAnalysisProgressEvent) => void
  ): Promise<() => void>;
  getMediaThumbnail?(request: ThumbnailRequest): Promise<ThumbnailResult>;
  cancelThumbnailRequest?(requestId: string): Promise<boolean>;
  getThumbnailCacheStats?(): Promise<ThumbnailCacheStats>;
  clearThumbnailCache?(): Promise<ThumbnailCacheStats>;
  generateVideoFilmstrip?(
    path: string,
    count: number,
    width: number,
    requestId?: string
  ): Promise<VideoFilmstripResult>;
  subscribeVideoFilmstripFrame?(
    onFrame: (event: VideoFilmstripFrameEvent) => void
  ): Promise<() => void>;
  generateAudioWaveform?(
    path: string,
    buckets?: number,
    requestId?: string
  ): Promise<AudioWaveformResult>;
  enqueueDownloadJob?(options: DownloadJobOptions): Promise<JobItem>;
  renderPdfThumbnail?(
    path: string,
    page: number,
    maxWidth?: number
  ): Promise<PdfThumbnailResponse>;
  listJobs?(): Promise<JobItem[]>;
  cancelJob?(jobId: string): Promise<JobItem>;
  retryJob?(jobId: string, newOutputDir?: string): Promise<JobItem>;
  listHistory?(): Promise<HistoryItem[]>;
  deleteHistoryItem?(historyId: string): Promise<void>;
  clearHistory?(ids: string[]): Promise<number>;
  openOutputFolder?(dir: string, fileName?: string): Promise<void>;
  validateOutputFolder?(dir: string): Promise<void>;
  getSettings?(): Promise<AppSettings>;
  saveSettings?(settings: AppSettings): Promise<AppSettings>;
  confirmForceCloseApp?(): Promise<void>;
  subscribeCloseGuard?(
    onRequested: (activeCount: number) => void
  ): Promise<() => void>;
  subscribeJobEvents?(handlers: {
    onProgress: (event: JobProgressEvent) => void;
    onUpdated: (job: JobItem) => void;
  }): Promise<() => void>;
  createDemoInput(kind: "image" | "video" | "audio" | "pdf"): InspectedInput;
  analyzeUrl(
    url: string,
    scenario?: "ok" | "invalid" | "offline" | "private" | "restricted"
  ): Promise<DownloaderMetadata>;
  estimateImageOutputBytes(input: InspectedInput, options: ImageJobOptions): number;
  calculateVideoBitrateKbps(
    targetMb: number,
    durationSec: number,
    audioBitrateKbps: number
  ): { videoBitrateKbps: number; feasible: boolean; warning?: string };
}
