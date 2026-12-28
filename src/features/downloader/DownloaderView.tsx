import { useEffect, useRef, useState } from "react";
import {
  AlertTriangle,
  ArrowRight,
  CheckCircle2,
  ClipboardPaste,
  Clock,
  Download,
  FileText,
  Film,
  FolderOpen,
  ImageOff,
  Link2,
  Loader2,
  Lock,
  Music,
  RotateCcw,
  SlidersHorizontal,
  Sparkles,
  WifiOff,
  X,
} from "lucide-react";
import downloadGlassIcon from "../../assets/icons/download-glass.webp";
import { GlassSelect } from "../../components/GlassSelect";
import { formatBytes, getJettKitService } from "../../services";
import { resolveMediaUrl } from "../../services/mediaUrl";
import { thumbnailService } from "../../services/thumbnailService";
import type {
  DownloadAnalysisResult,
  DownloadAudioFormat,
  DownloadJobOptions,
  DownloadQualityPresetId,
  EngineCapability,
  JobItem,
} from "../../services/types";

interface DownloaderViewProps {
  defaultOutputDir: string;
  downloadJobs: JobItem[];
  onEnqueueDownload: (options: DownloadJobOptions) => void;
  onCancelJob: (id: string) => void;
  onRetryJob: (id: string) => void;
  onOpenFolder: (dir: string, fileName?: string) => void;
  onOpenInStudio: (job: JobItem, target: "video" | "audio") => void;
}

type TestScenario = "ok" | "invalid" | "offline" | "private" | "restricted";

interface ParsedErrorInfo {
  code: string | null;
  title: string;
  message: string;
  canRetry: boolean;
}

const AUDIO_FORMAT_OPTIONS = [
  { value: "mp3" as const, label: "MP3 (Universal)" },
  { value: "m4a" as const, label: "M4A (AAC)" },
  { value: "opus" as const, label: "Opus (Compact)" },
];

const PLATFORM_LABELS: Record<DownloadAnalysisResult["platform"], string> = {
  youtube: "YouTube",
  tiktok: "TikTok",
  instagram: "Instagram",
};

function formatDuration(sec?: number): string {
  if (!sec || !Number.isFinite(sec) || sec <= 0) return "—";
  const total = Math.round(sec);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  if (h > 0) {
    return `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  }
  return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

function formatSpeed(bytesPerSec?: number): string | null {
  if (!bytesPerSec || !Number.isFinite(bytesPerSec) || bytesPerSec <= 0) return null;
  if (bytesPerSec >= 1024 * 1024) {
    return `${(bytesPerSec / (1024 * 1024)).toFixed(1)} MB/s`;
  }
  if (bytesPerSec >= 1024) {
    return `${Math.round(bytesPerSec / 1024)} KB/s`;
  }
  return `${Math.round(bytesPerSec)} B/s`;
}

function formatEta(etaSec?: number): string | null {
  if (etaSec === undefined || etaSec === null || !Number.isFinite(etaSec) || etaSec <= 0) {
    return null;
  }
  const s = Math.round(etaSec);
  if (s < 60) return `${s}s left`;
  const m = Math.floor(s / 60);
  const rem = s % 60;
  return `${m}m ${rem}s left`;
}

function parseErrorMessage(raw: string): ParsedErrorInfo {
  const match = raw.match(/^\[([a-z_]+)\]\s*(.+)$/i);
  const code = match ? match[1].toLowerCase() : null;
  const cleaned = match ? match[2].trim() : raw.trim();

  switch (code) {
    case "unsupported_media_type":
      return {
        code,
        title: "Photo posts are not supported",
        message:
          cleaned ||
          "Photo posts and image slideshows are not supported for this link. JettKit Downloader supports public video and audio streams only.",
        canRetry: false,
      };
    case "login_required":
      return {
        code,
        title: "Login required by platform",
        message:
          cleaned ||
          "This platform requires additional access or login to retrieve this media.",
        canRetry: false,
      };
    case "private_content":
      return {
        code,
        title: "Private content",
        message:
          cleaned ||
          "This content is private and cannot be downloaded without account authorization.",
        canRetry: false,
      };
    case "access_restricted":
      return {
        code,
        title: "Access restricted",
        message: cleaned,
        canRetry: false,
      };
    case "media_unavailable":
      return {
        code,
        title: "Media unavailable",
        message: cleaned,
        canRetry: false,
      };
    case "metadata_unavailable":
      return {
        code,
        title: "Metadata unavailable",
        message:
          cleaned ||
          "Media metadata could not be retrieved from the platform.",
        canRetry: true,
      };
    case "rate_limited":
      return {
        code,
        title: "Rate limited by platform",
        message: cleaned,
        canRetry: true,
      };
    case "extractor_error":
      return {
        code,
        title: "Unable to read media structure",
        message: cleaned,
        canRetry: true,
      };
    case "network_error":
    case "timeout":
      return {
        code,
        title: "Network connection issue",
        message: cleaned,
        canRetry: true,
      };
    case "engine_unavailable":
      return {
        code,
        title: "Downloader engine unavailable",
        message: cleaned,
        canRetry: false,
      };
    case "insufficient_storage":
      return {
        code,
        title: "Insufficient disk space",
        message: cleaned,
        canRetry: true,
      };
    case "invalid_url":
    case "unsupported_platform":
      return {
        code,
        title: "Unsupported or invalid link",
        message: cleaned,
        canRetry: false,
      };
    case "cancelled":
      return {
        code,
        title: "Analysis cancelled",
        message: "Link analysis was cancelled.",
        canRetry: true,
      };
    default:
      return {
        code,
        title: "Unable to analyze link",
        message: cleaned || "Failed to inspect URL.",
        canRetry: true,
      };
  }
}

function isAudioFileName(fileName: string): boolean {
  return /\.(mp3|m4a|opus|wav|flac|aac|ogg)$/i.test(fileName);
}

function joinOutputPath(dir: string, fileName: string): string {
  const cleanDir = dir.replace(/[\\/]+$/, "");
  return `${cleanDir}\\${fileName}`;
}

function DownloadJobThumb({
  job,
  isAudioOutput,
  isNative,
}: {
  job: JobItem;
  isAudioOutput: boolean;
  isNative: boolean;
}) {
  const [src, setSrc] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);

  const outputPath =
    isNative && job.status === "completed" && job.outputDir && job.outputName
      ? job.outputPath || joinOutputPath(job.outputDir, job.outputName)
      : "";
  const directThumbUrl =
    isNative && job.thumbnailPath ? resolveMediaUrl(job.thumbnailPath) : null;

  useEffect(() => {
    if (!outputPath) {
      setSrc(directThumbUrl);
      return;
    }
    let active = true;
    setFailed(false);
    void thumbnailService
      .getLocalThumbnail(outputPath, {
        kind: isAudioOutput ? "audio" : "video",
        maxWidth: 160,
        maxHeight: 112,
      })
      .then((res) => {
        if (!active) return;
        setSrc(res.status === "ready" && res.src ? res.src : directThumbUrl);
      });
    return () => {
      active = false;
    };
  }, [outputPath, isAudioOutput, directThumbUrl]);

  return (
    <div className="relative flex h-11 w-16 shrink-0 items-center justify-center overflow-hidden rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-elevated)] text-[var(--text-secondary)]">
      {src && !failed ? (
        <img
          src={src}
          alt=""
          aria-hidden="true"
          onError={() => setFailed(true)}
          className="h-full w-full object-cover"
        />
      ) : isAudioOutput ? (
        <Music className="h-4 w-4" aria-hidden="true" />
      ) : (
        <Film className="h-4 w-4" aria-hidden="true" />
      )}
    </div>
  );
}

export function DownloaderView({
  defaultOutputDir,
  downloadJobs,
  onEnqueueDownload,
  onCancelJob,
  onRetryJob,
  onOpenFolder,
  onOpenInStudio,
}: DownloaderViewProps) {
  const service = getJettKitService();
  const isNative = service.mode === "native";

  const [url, setUrl] = useState("");
  const [scenario, setScenario] = useState<TestScenario>("ok");
  const [devMenuOpen, setDevMenuOpen] = useState(false);
  const [loading, setLoading] = useState(false);
  const [analysisStageLabel, setAnalysisStageLabel] = useState("Analyzing link...");
  const [elapsedMs, setElapsedMs] = useState(0);
  const [errorInfo, setErrorInfo] = useState<ParsedErrorInfo | null>(null);
  const [analysis, setAnalysis] = useState<DownloadAnalysisResult | null>(null);
  const [thumbLoaded, setThumbLoaded] = useState(false);
  const [thumbFailed, setThumbFailed] = useState(false);
  const [selectedQuality, setSelectedQuality] =
    useState<DownloadQualityPresetId>("best_available");
  const [audioFormat, setAudioFormat] = useState<DownloadAudioFormat>("mp3");
  const [customFilename, setCustomFilename] = useState("");
  const [outputDir, setOutputDir] = useState(defaultOutputDir);
  const [duplicateNotice, setDuplicateNotice] = useState<string | null>(null);
  const [ytDlpCap, setYtDlpCap] = useState<EngineCapability | null>(null);
  const [ffmpegCap, setFfmpegCap] = useState<EngineCapability | null>(null);

  const activeRequestIdRef = useRef<string | null>(null);
  const analysisStartRef = useRef<number>(0);

  useEffect(() => {
    setOutputDir(defaultOutputDir);
  }, [defaultOutputDir]);

  useEffect(() => {
    let active = true;
    void service.getCapabilities().then((caps) => {
      if (!active) return;
      setYtDlpCap(caps.find((c) => c.id === "ytdlp") ?? null);
      setFfmpegCap(caps.find((c) => c.id === "ffmpeg") ?? null);
    });
    return () => {
      active = false;
    };
  }, [service]);

  // Subscribe to real backend analysis stage events
  useEffect(() => {
    if (!isNative || !service.subscribeDownloadAnalysisProgress) return;
    let unlisten: (() => void) | null = null;
    let active = true;
    void service
      .subscribeDownloadAnalysisProgress((evt) => {
        if (!active) return;
        if (evt.requestId && evt.requestId === activeRequestIdRef.current) {
          setAnalysisStageLabel(evt.label || "Analyzing link...");
        }
      })
      .then((fn) => {
        if (active) {
          unlisten = fn;
        } else {
          fn();
        }
      });
    return () => {
      active = false;
      unlisten?.();
    };
  }, [isNative, service]);

  // Live elapsed timer during active analysis so the UI visibly stays alive
  useEffect(() => {
    if (!loading) {
      setElapsedMs(0);
      return;
    }
    analysisStartRef.current = performance.now();
    setElapsedMs(0);
    const id = window.setInterval(() => {
      setElapsedMs(Math.max(0, performance.now() - analysisStartRef.current));
    }, 100);
    return () => {
      window.clearInterval(id);
    };
  }, [loading]);

  // Cancel any in-flight backend analysis when leaving the view
  useEffect(() => {
    return () => {
      const pendingId = activeRequestIdRef.current;
      activeRequestIdRef.current = null;
      if (pendingId && service.cancelDownloadAnalysis) {
        void service.cancelDownloadAnalysis(pendingId).catch(() => {});
      }
    };
  }, [service]);

  const cancelActiveAnalysis = (silent = false) => {
    const pendingId = activeRequestIdRef.current;
    activeRequestIdRef.current = null;
    if (pendingId && service.cancelDownloadAnalysis) {
      void service.cancelDownloadAnalysis(pendingId).catch(() => {});
    }
    setLoading(false);
    if (!silent) {
      setErrorInfo({
        code: "cancelled",
        title: "Analysis cancelled",
        message: "Link analysis was stopped. You can edit the URL or try again.",
        canRetry: true,
      });
    }
  };

  const handleUrlChange = (next: string) => {
    setUrl(next);
    // Guard against stale requests: if URL changes mid-analysis, cancel the old request
    if (activeRequestIdRef.current) {
      cancelActiveAnalysis(true);
    }
    if (analysis) setAnalysis(null);
    if (errorInfo) setErrorInfo(null);
    if (duplicateNotice) setDuplicateNotice(null);
    setThumbFailed(false);
    setThumbLoaded(false);
  };

  const handlePaste = async () => {
    try {
      const text = await navigator.clipboard.readText();
      if (text.trim()) {
        handleUrlChange(text.trim());
        return;
      }
    } catch {
      // Clipboard API may be blocked in headless/non-HTTPS browser context
    }
    if (!isNative) {
      handleUrlChange("https://www.youtube.com/watch?v=jettkit-demo");
    }
  };

  const handleAnalyze = async (overrideUrl?: string) => {
    const targetUrl = (overrideUrl ?? url).trim();
    if (!targetUrl) {
      setErrorInfo({
        code: "invalid_url",
        title: "Link required",
        message: "Paste an HTTPS link from YouTube, TikTok, or Instagram first.",
        canRetry: false,
      });
      return;
    }

    // Prevent duplicate concurrent analysis for the same request
    if (loading && activeRequestIdRef.current) {
      return;
    }

    const requestId = `an-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
    activeRequestIdRef.current = requestId;

    setLoading(true);
    setAnalysisStageLabel("Analyzing link...");
    setErrorInfo(null);
    setAnalysis(null);
    setDuplicateNotice(null);
    setThumbFailed(false);
    setThumbLoaded(false);

    try {
      if (!service.analyzeDownloadUrl) {
        throw new Error("[engine_unavailable] Downloader analyzer is not available.");
      }
      const result = await service.analyzeDownloadUrl(targetUrl, scenario, requestId);
      // Stale request guard: discard result if URL changed or request was cancelled
      if (activeRequestIdRef.current !== requestId) {
        return;
      }
      setAnalysis(result);
      const firstId = result.formats[0]?.id ?? "best_available";
      setSelectedQuality(firstId);
      setCustomFilename("");
    } catch (err) {
      if (activeRequestIdRef.current !== requestId) {
        return;
      }
      const raw = err instanceof Error ? err.message : String(err);
      const parsed = parseErrorMessage(raw);
      if (parsed.code !== "cancelled") {
        setErrorInfo(parsed);
      }
    } finally {
      if (activeRequestIdRef.current === requestId) {
        activeRequestIdRef.current = null;
        setLoading(false);
      }
    }
  };

  const handleBrowseOutputDir = async () => {
    if (!service.pickOutputFolder) return;
    const picked = await service.pickOutputFolder(outputDir);
    if (picked) {
      setOutputDir(picked);
    }
  };

  const selectedFormat = analysis?.formats.find((f) => f.id === selectedQuality);
  const isAudioMode = selectedQuality === "audio_only" || selectedFormat?.kind === "audio";

  const isDuplicateActive = Boolean(
    analysis &&
      selectedFormat &&
      downloadJobs.some(
        (j) =>
          j.sourceName === analysis.sanitizedUrl &&
          (j.status === "queued" || j.status === "running" || j.status === "validating")
      )
  );

  const handleStartDownload = () => {
    if (!analysis || !selectedFormat) return;
    if (isDuplicateActive) {
      setDuplicateNotice("This media URL is already active in the download queue.");
      return;
    }
    setDuplicateNotice(null);
    onEnqueueDownload({
      url: analysis.sanitizedUrl,
      title: analysis.title,
      mode: isAudioMode ? "audio_only" : "video",
      quality: selectedFormat.id,
      audioFormat,
      customFilename: customFilename.trim() || undefined,
      outputDir: outputDir.trim() || defaultOutputDir,
      estimatedBytes: selectedFormat.estimatedSizeBytes,
      thumbnailPath: analysis.thumbnailPath,
    });
  };

  return (
    <div className="space-y-5">
      {/* Hero Banner */}
      <section className="studio-banner-downloader relative overflow-hidden rounded-[24px] px-6 py-7 md:px-9 md:py-9">
        <div className="relative z-10 flex flex-col gap-6 lg:flex-row lg:items-center lg:justify-between">
          <div className="max-w-2xl flex-1 space-y-4">
            <div>
              <h2 className="text-[28px] font-bold leading-tight tracking-tight text-[var(--text-primary)] md:text-[32px]">
                Paste a link
              </h2>
              <p className="mt-1.5 text-[15px] text-[var(--text-secondary)]">
                Analyze and download authorized video or audio streams locally with yt-dlp and FFmpeg.
              </p>
            </div>

            {/* URL Input + Analyze */}
            <form
              onSubmit={(e) => {
                e.preventDefault();
                void handleAnalyze();
              }}
              className="flex flex-col gap-2.5 sm:flex-row"
            >
              <div className="relative flex flex-1 items-center rounded-[14px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] shadow-xs transition-colors focus-within:border-[var(--border-strong)]">
                <Link2
                  className="pointer-events-none ml-3.5 h-4 w-4 shrink-0 text-[var(--text-muted)]"
                  aria-hidden="true"
                />
                <input
                  type="url"
                  aria-label="Media HTTPS URL"
                  value={url}
                  onChange={(e) => handleUrlChange(e.target.value)}
                  placeholder="https://www.youtube.com/watch?v=..."
                  className="h-12 w-full bg-transparent px-3 text-[14px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
                />
                {url && (
                  <button
                    type="button"
                    onClick={() => handleUrlChange("")}
                    aria-label="Clear URL"
                    className="mr-1 inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg text-[var(--text-muted)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                  >
                    <X className="h-4 w-4" aria-hidden="true" />
                  </button>
                )}
                <button
                  type="button"
                  onClick={() => void handlePaste()}
                  aria-label="Paste from clipboard"
                  title="Paste link"
                  className="mr-2 inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg text-[var(--text-secondary)] transition-colors hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                >
                  <ClipboardPaste className="h-4 w-4" aria-hidden="true" />
                </button>
              </div>

              <div className="flex shrink-0 items-center gap-2">
                <button
                  type="submit"
                  disabled={loading}
                  className="inline-flex h-12 flex-1 cursor-pointer items-center justify-center gap-2 rounded-[14px] bg-[var(--accent-primary)] px-6 text-[14px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-75 sm:flex-initial"
                >
                  {loading ? (
                    <>
                      <Loader2 className="h-4 w-4 animate-spin" aria-hidden="true" />
                      <span>Analyzing…</span>
                    </>
                  ) : (
                    <>
                      <span>Analyze</span>
                      <ArrowRight className="h-4 w-4" aria-hidden="true" />
                    </>
                  )}
                </button>
                {loading && (
                  <button
                    type="button"
                    onClick={() => cancelActiveAnalysis(false)}
                    className="inline-flex h-12 cursor-pointer items-center justify-center gap-1.5 rounded-[14px] border border-[var(--border-strong)] bg-[var(--bg-surface)] px-4 text-[14px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)]"
                  >
                    <X className="h-4 w-4" aria-hidden="true" />
                    <span>Cancel</span>
                  </button>
                )}
              </div>
            </form>

            {/* Supported platforms & Demo-only scenario controls */}
            <div className="flex flex-wrap items-center gap-3 text-[13px]">
              {!isNative && (
                <>
                  <button
                    type="button"
                    onClick={() => {
                      const sample = "https://www.youtube.com/watch?v=bali-at-dusk";
                      handleUrlChange(sample);
                      void handleAnalyze(sample);
                    }}
                    className="inline-flex cursor-pointer items-center gap-1.5 font-medium text-[var(--text-secondary)] underline-offset-4 hover:text-[var(--text-primary)] hover:underline"
                  >
                    <Sparkles className="h-3.5 w-3.5 text-sky-500" aria-hidden="true" />
                    <span>Try sample link (Demo)</span>
                  </button>
                  <span className="text-[var(--text-muted)]">·</span>
                </>
              )}

              <span className="text-[var(--text-muted)]">
                Supports YouTube, TikTok, Instagram (HTTPS · public media only)
              </span>

              {isNative && ytDlpCap && (
                <span
                  className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[11px] font-medium ${
                    ytDlpCap.status === "connected"
                      ? "border-emerald-500/25 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300"
                      : "border-amber-500/30 bg-amber-500/10 text-amber-800 dark:text-amber-300"
                  }`}
                >
                  <span
                    className={`h-1.5 w-1.5 rounded-full ${
                      ytDlpCap.status === "connected" ? "bg-emerald-500" : "bg-amber-500"
                    }`}
                  />
                  {ytDlpCap.status === "connected"
                    ? `yt-dlp ${ytDlpCap.version ?? "ready"}${ffmpegCap?.status === "connected" ? " · FFmpeg merge ready" : " · Progressive only"}`
                    : "yt-dlp unavailable · Local studios remain offline-ready"}
                </span>
              )}

              {!isNative && (
                <div className="relative ml-auto">
                  <button
                    type="button"
                    onClick={() => setDevMenuOpen((v) => !v)}
                    aria-expanded={devMenuOpen}
                    className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-2 py-1 text-[12px] text-[var(--text-muted)] transition-colors hover:bg-[var(--bg-surface)]/70 hover:text-[var(--text-primary)]"
                  >
                    <SlidersHorizontal className="h-3.5 w-3.5" aria-hidden="true" />
                    <span>Demo scenario{scenario !== "ok" ? `: ${scenario}` : ""}</span>
                  </button>

                  {devMenuOpen && (
                    <div className="solid-panel absolute right-0 top-9 z-20 w-52 rounded-[14px] p-1.5">
                      {(
                        [
                          ["ok", "Valid stream"],
                          ["invalid", "Invalid URL"],
                          ["offline", "Network offline"],
                          ["private", "Login required"],
                          ["restricted", "Restricted access"],
                        ] as const
                      ).map(([id, label]) => (
                        <button
                          key={id}
                          type="button"
                          onClick={() => {
                            setScenario(id);
                            setDevMenuOpen(false);
                          }}
                          className={`flex w-full cursor-pointer items-center justify-between rounded-[10px] px-3 py-2 text-left text-[13px] transition-colors ${
                            scenario === id
                              ? "bg-[var(--nav-active-bg)] font-medium text-[var(--text-primary)]"
                              : "text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
                          }`}
                        >
                          <span>{label}</span>
                          {scenario === id && (
                            <CheckCircle2 className="h-3.5 w-3.5 text-sky-500" aria-hidden="true" />
                          )}
                        </button>
                      ))}
                    </div>
                  )}
                </div>
              )}
            </div>
          </div>

          {/* Right glass illustration */}
          <div className="pointer-events-none hidden shrink-0 lg:flex lg:w-[190px] lg:justify-center">
            <img
              src={downloadGlassIcon}
              alt=""
              aria-hidden="true"
              className="h-[156px] w-[156px] select-none object-contain drop-shadow-[0_14px_24px_rgba(37,99,235,0.18)]"
            />
          </div>
        </div>
      </section>

      {/* Error State */}
      {errorInfo && (
        <div
          role="alert"
          className="flex flex-wrap items-center justify-between gap-3 rounded-[16px] border border-rose-500/30 bg-rose-500/10 px-5 py-4 text-[14px] text-rose-800 dark:text-rose-200"
        >
          <div className="flex items-start gap-3">
            {errorInfo.code === "network_error" || errorInfo.code === "timeout" ? (
              <WifiOff className="mt-0.5 h-5 w-5 shrink-0" aria-hidden="true" />
            ) : errorInfo.code === "access_restricted" ||
              errorInfo.code === "login_required" ||
              errorInfo.code === "private_content" ? (
              <Lock className="mt-0.5 h-5 w-5 shrink-0" aria-hidden="true" />
            ) : errorInfo.code === "unsupported_media_type" ? (
              <ImageOff className="mt-0.5 h-5 w-5 shrink-0" aria-hidden="true" />
            ) : (
              <AlertTriangle className="mt-0.5 h-5 w-5 shrink-0" aria-hidden="true" />
            )}
            <div>
              <p className="font-semibold">{errorInfo.title}</p>
              <p className="mt-0.5 text-[13px] opacity-90">{errorInfo.message}</p>
            </div>
          </div>
          <div className="flex items-center gap-2">
            {errorInfo.canRetry && (
              <button
                type="button"
                onClick={() => void handleAnalyze()}
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-[10px] border border-rose-500/35 bg-[var(--bg-surface)] px-3 py-1.5 text-[13px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-elevated)]"
              >
                <RotateCcw className="h-3.5 w-3.5" aria-hidden="true" />
                <span>Retry</span>
              </button>
            )}
            <button
              type="button"
              onClick={() => handleUrlChange("")}
              className="cursor-pointer rounded-[10px] px-3 py-1.5 text-[13px] font-medium hover:bg-rose-500/15"
            >
              Clear
            </button>
          </div>
        </div>
      )}

      {/* Live Analysis Card (immediate feedback, real backend stages, elapsed time, cancel, layout-matched skeleton) */}
      {loading && (
        <section
          role="status"
          aria-live="polite"
          aria-label={analysisStageLabel}
          className="studio-card relative overflow-hidden rounded-[22px] p-5 md:p-6"
        >
          {/* Subtle indeterminate progress bar (no fake percentages) */}
          <div className="absolute inset-x-0 top-0 h-[3px] overflow-hidden bg-[var(--bg-elevated)]">
            <div className="jk-progress-indeterminate h-full rounded-full bg-sky-500/85" />
          </div>

          <div className="mb-4 flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-2.5 text-[14px] font-medium text-[var(--text-primary)]">
              <Loader2 className="h-4 w-4 animate-spin text-sky-500" aria-hidden="true" />
              <span>{analysisStageLabel}</span>
            </div>
            <div className="flex items-center gap-3">
              <span className="font-mono text-[12px] text-[var(--text-muted)]">
                {(elapsedMs / 1000).toFixed(1)}s
              </span>
              <button
                type="button"
                onClick={() => cancelActiveAnalysis(false)}
                className="inline-flex cursor-pointer items-center gap-1 rounded-lg border border-[var(--border-subtle)] px-2.5 py-1 text-[12px] font-medium text-[var(--text-secondary)] transition-colors hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
              >
                <X className="h-3.5 w-3.5" aria-hidden="true" />
                <span>Cancel</span>
              </button>
            </div>
          </div>

          {/* Layout-matched skeleton mirroring the analyzed media card */}
          <div className="flex flex-col gap-5 lg:flex-row lg:items-start">
            <div className="jk-skeleton aspect-video w-full shrink-0 rounded-[16px] lg:w-[276px]" />
            <div className="min-w-0 flex-1 space-y-4">
              <div className="space-y-2">
                <div className="jk-skeleton h-6 w-3/4 rounded-lg" />
                <div className="jk-skeleton h-4 w-1/3 rounded-md" />
              </div>
              <div className="flex flex-wrap gap-2">
                <div className="jk-skeleton h-9 w-32 rounded-[11px]" />
                <div className="jk-skeleton h-9 w-24 rounded-[11px]" />
                <div className="jk-skeleton h-9 w-24 rounded-[11px]" />
                <div className="jk-skeleton h-9 w-28 rounded-[11px]" />
              </div>
              <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                <div className="jk-skeleton h-10 rounded-[10px]" />
                <div className="jk-skeleton h-10 rounded-[10px]" />
              </div>
              <div className="jk-skeleton h-11 w-full rounded-[12px]" />
            </div>
          </div>
        </section>
      )}

      {/* Analyzed Result Card */}
      {analysis && !loading && (() => {
        const resolvedThumbSrc = analysis.thumbnailPath
          ? resolveMediaUrl(analysis.thumbnailPath)
          : !isNative && analysis.thumbnailUrl
            ? analysis.thumbnailUrl
            : null;
        const defaultExt = isAudioMode ? audioFormat : "mp4";
        const defaultNamePreview = `${analysis.defaultFilename || "media"}.${defaultExt}`;

        return (
          <section className="studio-card jk-success-enter rounded-[22px] p-5 md:p-6">
            <div className="flex flex-col gap-5 lg:flex-row lg:items-start">
              {/* Real Thumbnail Preview (no decorative non-functional play button) */}
              <div className="relative flex aspect-video w-full shrink-0 items-center justify-center overflow-hidden rounded-[16px] border border-[var(--border-subtle)] bg-[var(--bg-elevated)] lg:w-[276px]">
                {resolvedThumbSrc && !thumbFailed ? (
                  <>
                    {!thumbLoaded && (
                      <div className="jk-skeleton absolute inset-0" aria-hidden="true" />
                    )}
                    <img
                      src={resolvedThumbSrc}
                      alt={analysis.title}
                      onLoad={() => setThumbLoaded(true)}
                      onError={() => {
                        setThumbFailed(true);
                        setThumbLoaded(true);
                      }}
                      className={`h-full w-full object-contain bg-black/5 transition-opacity duration-200 dark:bg-black/30 ${
                        thumbLoaded ? "opacity-100" : "opacity-0"
                      }`}
                    />
                  </>
                ) : (
                  <div className="flex flex-col items-center justify-center gap-1.5 text-[var(--text-muted)]">
                    {isAudioMode ? (
                      <Music className="h-7 w-7 opacity-75" aria-hidden="true" />
                    ) : (
                      <Film className="h-7 w-7 opacity-75" aria-hidden="true" />
                    )}
                    <span className="text-[11px] font-medium">
                      {PLATFORM_LABELS[analysis.platform]} preview
                    </span>
                  </div>
                )}
                {analysis.durationSec && analysis.durationSec > 0 ? (
                  <span className="absolute bottom-2.5 right-2.5 rounded-md bg-black/75 px-2 py-0.5 text-[12px] font-medium text-white">
                    {formatDuration(analysis.durationSec)}
                  </span>
                ) : null}
                <span className="absolute left-2.5 top-2.5 rounded-md bg-black/65 px-2 py-0.5 text-[11px] font-medium text-white">
                  {PLATFORM_LABELS[analysis.platform]}
                  {analysis.isDemo ? " · Demo" : ""}
                </span>
              </div>

              {/* Metadata & Stream Selector */}
              <div className="min-w-0 flex-1 space-y-4">
                <div>
                  <h3 className="line-clamp-2 text-[20px] font-bold tracking-tight text-[var(--text-primary)]">
                    {analysis.title}
                  </h3>
                  <p className="mt-1 text-[13px] text-[var(--text-secondary)]">
                    {analysis.uploader ?? "Unknown creator"} · {formatDuration(analysis.durationSec)}
                    {selectedFormat?.estimatedSizeBytes
                      ? ` · Est. ${formatBytes(selectedFormat.estimatedSizeBytes)}`
                      : ""}
                  </p>
                </div>

                {/* Actual Available Qualities Only */}
                <div className="space-y-2">
                  <p className="text-[12px] font-semibold uppercase tracking-wide text-[var(--text-muted)]">
                    Available quality
                  </p>
                  <div className="flex flex-wrap gap-2">
                    {analysis.formats.map((fmt) => {
                      const isSelected = selectedQuality === fmt.id;
                      const isAudioOpt = fmt.id === "audio_only" || fmt.kind === "audio";
                      return (
                        <button
                          key={fmt.id}
                          type="button"
                          onClick={() => {
                            setSelectedQuality(fmt.id);
                            setDuplicateNotice(null);
                          }}
                          className={`inline-flex cursor-pointer items-center gap-2 rounded-[11px] border px-3.5 py-2 text-[13px] transition-colors ${
                            isSelected
                              ? "border-[var(--accent-primary)] bg-[var(--accent-primary)] font-semibold text-[var(--accent-primary-fg)]"
                              : "border-[var(--border-subtle)] bg-[var(--bg-elevated)] font-medium text-[var(--text-primary)] hover:border-[var(--border-strong)]"
                          }`}
                        >
                          {isAudioOpt ? (
                            <Music className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
                          ) : (
                            <Film className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
                          )}
                          <span>{fmt.label}</span>
                          {fmt.estimatedSizeBytes ? (
                            <span className="opacity-75">
                              · ~{formatBytes(fmt.estimatedSizeBytes)}
                            </span>
                          ) : null}
                        </button>
                      );
                    })}
                  </div>
                </div>

                {/* Format & Custom Filename Row */}
                <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                  <div className="space-y-1.5">
                    <label
                      htmlFor="dl-format"
                      className="block text-[12px] font-medium text-[var(--text-secondary)]"
                    >
                      Output format
                    </label>
                    {isAudioMode ? (
                      <GlassSelect
                        id="dl-format"
                        ariaLabel="Audio output format"
                        value={audioFormat}
                        options={AUDIO_FORMAT_OPTIONS}
                        onChange={setAudioFormat}
                        className="w-full"
                      />
                    ) : (
                      <div className="flex h-[38px] items-center justify-between rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 text-[13px] text-[var(--text-primary)]">
                        <span className="font-medium">MP4 (H.264 + AAC)</span>
                        {selectedFormat?.requiresFfmpegMerge && (
                          <span className="text-[11px] text-[var(--text-muted)]">
                            FFmpeg merge
                          </span>
                        )}
                      </div>
                    )}
                  </div>

                  <div className="space-y-1.5">
                    <label
                      htmlFor="dl-filename"
                      className="block text-[12px] font-medium text-[var(--text-secondary)]"
                    >
                      Output filename (optional override)
                    </label>
                    <div className="flex h-[38px] items-center gap-2 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 focus-within:border-[var(--border-strong)]">
                      <FileText
                        className="h-3.5 w-3.5 shrink-0 text-[var(--text-muted)]"
                        aria-hidden="true"
                      />
                      <input
                        id="dl-filename"
                        type="text"
                        value={customFilename}
                        onChange={(e) => setCustomFilename(e.target.value)}
                        placeholder={defaultNamePreview}
                        className="w-full bg-transparent text-[13px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
                      />
                    </div>
                  </div>
                </div>

                {/* Output Folder & Action Button */}
                <div className="flex flex-col gap-3 pt-1 sm:flex-row sm:items-center">
                  <div className="flex flex-1 items-center gap-2 rounded-[11px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-2">
                    <FolderOpen
                      className="h-4 w-4 shrink-0 text-[var(--text-muted)]"
                      aria-hidden="true"
                    />
                    <input
                      id="dl-out"
                      type="text"
                      aria-label="Output folder"
                      value={outputDir}
                      onChange={(e) => setOutputDir(e.target.value)}
                      className="w-full bg-transparent text-[13px] text-[var(--text-primary)] focus:outline-none"
                    />
                    {isNative && service.pickOutputFolder && (
                      <button
                        type="button"
                        onClick={() => void handleBrowseOutputDir()}
                        className="shrink-0 cursor-pointer rounded-md px-2 py-0.5 text-[12px] font-medium text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                      >
                        Browse
                      </button>
                    )}
                  </div>

                  <button
                    type="button"
                    onClick={handleStartDownload}
                    disabled={isDuplicateActive}
                    className="inline-flex h-11 shrink-0 cursor-pointer items-center justify-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-6 text-[14px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-45"
                  >
                    <Download className="h-4 w-4" aria-hidden="true" />
                    <span>
                      {isDuplicateActive
                        ? "In Queue"
                        : isAudioMode
                          ? `Download ${audioFormat.toUpperCase()}`
                          : "Download video"}
                    </span>
                  </button>
                </div>

                {duplicateNotice && (
                  <p className="text-[13px] text-amber-700 dark:text-amber-300">
                    {duplicateNotice}
                  </p>
                )}
              </div>
            </div>
          </section>
        );
      })()}

      {/* Active & Recent Downloads */}
      <section className="space-y-3">
        <div className="flex items-center justify-between">
          <h3 className="text-[16px] font-semibold text-[var(--text-primary)]">
            Downloads
          </h3>
          {downloadJobs.length > 0 && (
            <span className="text-[13px] text-[var(--text-muted)]">
              {downloadJobs.length} {downloadJobs.length === 1 ? "item" : "items"}
            </span>
          )}
        </div>

        {downloadJobs.length === 0 ? (
          <div className="studio-card flex flex-col items-center justify-center rounded-[20px] px-6 py-10 text-center">
            <Clock className="h-6 w-6 text-[var(--text-muted)]" aria-hidden="true" />
            <p className="mt-2.5 text-[14px] font-medium text-[var(--text-primary)]">
              No downloads yet
            </p>
            <p className="mt-1 max-w-sm text-[13px] text-[var(--text-secondary)]">
              Paste a link above and click Analyze to inspect available video or audio streams.
            </p>
          </div>
        ) : (
          <div className="studio-card divide-y divide-[var(--border-subtle)] overflow-hidden rounded-[20px]">
            {downloadJobs.map((job) => {
              const isActive =
                job.status === "queued" ||
                job.status === "running" ||
                job.status === "validating" ||
                job.status === "cancelling";
              const isDone = job.status === "completed";
              const isFailed =
                job.status === "failed" ||
                job.status === "cancelled" ||
                job.status === "interrupted";
              const isAudioOutput = isAudioFileName(job.outputName);
              const speedText = formatSpeed(job.speedBytesPerSec);
              const etaText = formatEta(job.etaSec);

              return (
                <div
                  key={job.id}
                  className="flex flex-col gap-3 px-5 py-4 sm:flex-row sm:items-center sm:justify-between"
                >
                  <div className="flex min-w-0 items-center gap-3.5">
                    <DownloadJobThumb
                      job={job}
                      isAudioOutput={isAudioOutput}
                      isNative={isNative}
                    />
                    <div className="min-w-0">
                      <p
                        className="truncate text-[14px] font-semibold text-[var(--text-primary)]"
                        title={job.outputName || job.title}
                      >
                        {job.outputName || job.title}
                      </p>
                      <p
                        className="truncate text-[13px] text-[var(--text-secondary)]"
                        title={job.operationLabel ?? job.stageLabel}
                      >
                        {job.operationLabel ?? job.stageLabel}
                        {(job.outputBytes ?? job.inputBytes) > 0
                          ? ` · ${formatBytes(job.outputBytes ?? job.inputBytes)}`
                          : ""}
                        {job.isDemo ? " · Demo" : ""}
                      </p>
                      {isActive && (speedText || etaText || job.stageLabel) && (
                        <p className="mt-0.5 truncate text-[12px] text-[var(--text-muted)]">
                          {[job.stageLabel, speedText, etaText].filter(Boolean).join(" · ")}
                        </p>
                      )}
                      {job.status === "cancelled" && (
                        <p className="mt-0.5 truncate text-[12px] text-[var(--text-secondary)]">
                          Cancelled by user
                        </p>
                      )}
                      {job.status === "failed" && job.errorMessage && (
                        <p
                          className="mt-0.5 truncate text-[12px] text-rose-600 dark:text-rose-300"
                          title={job.errorMessage}
                        >
                          {job.errorMessage}
                        </p>
                      )}
                    </div>
                  </div>

                  <div className="flex flex-wrap items-center gap-3 sm:justify-end">
                    {isActive && (
                      <div className="flex items-center gap-3">
                        <div className="w-32">
                          <div className="h-2 w-full overflow-hidden rounded-full bg-[var(--bg-elevated)]">
                            <div
                              className="h-full rounded-full bg-sky-500 transition-all duration-300"
                              style={{ width: `${job.progress ?? 0}%` }}
                            />
                          </div>
                        </div>
                        <span className="w-10 text-right text-[12px] font-medium text-[var(--text-secondary)]">
                          {job.progress !== null ? `${job.progress}%` : "…"}
                        </span>
                      </div>
                    )}

                    {isFailed && (
                      <span
                        className={`rounded-md px-2 py-0.5 text-[12px] font-medium ${
                          job.status === "cancelled"
                            ? "bg-[var(--bg-elevated)] text-[var(--text-secondary)]"
                            : job.status === "interrupted"
                              ? "bg-amber-500/12 text-amber-700 dark:text-amber-300"
                              : "bg-rose-500/12 text-rose-700 dark:text-rose-300"
                        }`}
                      >
                        {job.status === "cancelled"
                          ? "Cancelled"
                          : job.status === "interrupted"
                            ? "Interrupted"
                            : "Failed"}
                      </span>
                    )}

                    <div className="flex shrink-0 items-center gap-1.5">
                      {isActive && (
                        <button
                          type="button"
                          onClick={() => onCancelJob(job.id)}
                          aria-label={`Cancel ${job.outputName || job.title}`}
                          title="Cancel download"
                          className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                        >
                          <X className="h-4 w-4" aria-hidden="true" />
                        </button>
                      )}

                      {isFailed && (
                        <button
                          type="button"
                          onClick={() => onRetryJob(job.id)}
                          aria-label={`Retry ${job.outputName || job.title}`}
                          title="Retry download"
                          className="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-subtle)] px-2.5 text-[12px] font-medium text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                        >
                          <RotateCcw className="h-3.5 w-3.5" aria-hidden="true" />
                          <span>Retry</span>
                        </button>
                      )}

                      {isDone && (
                        <>
                          <button
                            type="button"
                            onClick={() =>
                              onOpenInStudio(job, isAudioOutput ? "audio" : "video")
                            }
                            className="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-elevated)] px-3 text-[12px] font-medium text-[var(--text-primary)] transition-colors hover:border-[var(--border-strong)] hover:bg-[var(--bg-surface)]"
                          >
                            {isAudioOutput ? (
                              <>
                                <Music className="h-3.5 w-3.5" aria-hidden="true" />
                                <span>Open in Audio Studio</span>
                              </>
                            ) : (
                              <>
                                <Film className="h-3.5 w-3.5" aria-hidden="true" />
                                <span>Open in Video Studio</span>
                              </>
                            )}
                          </button>

                          <button
                            type="button"
                            onClick={() => onOpenFolder(job.outputDir, job.outputName)}
                            aria-label={`Open folder for ${job.outputName}`}
                            title="Open output folder"
                            className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                          >
                            <FolderOpen className="h-4 w-4" aria-hidden="true" />
                          </button>
                        </>
                      )}
                    </div>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>
    </div>
  );
}
