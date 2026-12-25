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
  outputName: string;
  outputDir: string;
  operation: JobOperation;
  operationLabel?: string;
  status: JobStatus;
  stageLabel: string;
  progress: number | null;
  etaSec?: number;
  inputBytes: number;
  outputBytes?: number;
  createdAt: string;
  errorMessage?: string;
  errorCode?:
    | "output_folder_unavailable"
    | "decode_error"
    | "pdf_encrypted"
    | "pdfium_unavailable"
    | "unknown";
  isDemo: boolean;
}

export interface HistoryItem {
  id: string;
  sourceName: string;
  outputName: string;
  outputDir: string;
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
  status: "connected" | "not_connected" | "unavailable";
  notes?: string;
}

export interface AppSettings {
  theme: ThemeMode;
  defaultOutputDir: string;
  maxConcurrency: number;
  reducedMotion: boolean;
  reducedTransparency: boolean;
  hardwareAcceleration: "auto" | "cpu_only";
}

export interface JobProgressEvent {
  id: string;
  status: JobStatus;
  stageLabel: string;
  progress: number | null;
  etaSec?: number;
}

export interface JettKitService {
  readonly mode: "demo" | "native";
  getCapabilities(): Promise<EngineCapability[]>;
  inspectFile(file: File): Promise<InspectedInput>;
  inspectPath?(path: string): Promise<InspectedInput>;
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
  enqueueVideoJob?(sourcePath: string, options: VideoJobOptions): Promise<JobItem>;
  enqueueAudioJob?(sourcePath: string, options: AudioJobOptions): Promise<JobItem>;
  enqueuePdfJob?(sourcePath: string, options: PdfJobOptions): Promise<JobItem>;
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
