import { useState } from "react";
import {
  AlertTriangle,
  ArrowRight,
  CheckCircle2,
  ClipboardPaste,
  Clock,
  Download,
  ExternalLink,
  Film,
  FolderOpen,
  Link2,
  Loader2,
  Music,
  Play,
  RotateCcw,
  SlidersHorizontal,
  Sparkles,
  X,
} from "lucide-react";
import downloadGlassIcon from "../../assets/icons/download-glass.webp";
import { formatBytes, getJettKitService } from "../../services";
import type { DownloaderMetadata, JobItem } from "../../services/types";

interface DownloaderViewProps {
  defaultOutputDir: string;
  downloadJobs: JobItem[];
  onEnqueueDownloadDemo: (
    meta: DownloaderMetadata,
    formatLabel: string,
    outputDir: string
  ) => void;
  onCancelJob: (id: string) => void;
  onRetryJob: (id: string) => void;
  onOpenFolderDemo: (dir: string) => void;
}

type TestScenario = "ok" | "invalid" | "offline" | "private" | "restricted";

export function DownloaderView({
  defaultOutputDir,
  downloadJobs,
  onEnqueueDownloadDemo,
  onCancelJob,
  onRetryJob,
  onOpenFolderDemo,
}: DownloaderViewProps) {
  const service = getJettKitService();
  const [url, setUrl] = useState("");
  const [scenario, setScenario] = useState<TestScenario>("ok");
  const [devMenuOpen, setDevMenuOpen] = useState(false);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [metadata, setMetadata] = useState<DownloaderMetadata | null>(null);
  const [selectedFormatId, setSelectedFormatId] = useState("1080p-mp4");
  const [outputDir, setOutputDir] = useState(defaultOutputDir);
  const [duplicateNotice, setDuplicateNotice] = useState<string | null>(null);

  const handleUrlChange = (next: string) => {
    setUrl(next);
    if (metadata) setMetadata(null);
    if (error) setError(null);
    if (duplicateNotice) setDuplicateNotice(null);
  };

  const handlePaste = async () => {
    try {
      const text = await navigator.clipboard.readText();
      if (text.trim()) {
        handleUrlChange(text.trim());
        return;
      }
    } catch {
      // Clipboard API may be blocked in non-HTTPS/headless context
    }
    handleUrlChange("https://www.youtube.com/watch?v=jettkit-demo");
  };

  const handleAnalyze = async (overrideUrl?: string) => {
    const targetUrl = (overrideUrl ?? url).trim();
    if (!targetUrl) {
      setError("Paste an HTTPS link from YouTube, TikTok, or Instagram first.");
      return;
    }
    setLoading(true);
    setError(null);
    setMetadata(null);
    setDuplicateNotice(null);
    try {
      const result = await service.analyzeUrl(targetUrl, scenario);
      setMetadata(result);
      setSelectedFormatId(result.formats[0]?.id ?? "1080p-mp4");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to inspect URL.");
    } finally {
      setLoading(false);
    }
  };

  const selectedFormat = metadata?.formats.find((f) => f.id === selectedFormatId);

  const isDuplicateActive = Boolean(
    metadata &&
      selectedFormat &&
      downloadJobs.some(
        (j) =>
          j.sourceName === metadata.url &&
          j.title.includes(selectedFormat.label) &&
          (j.status === "queued" || j.status === "running" || j.status === "validating")
      )
  );

  const handleStartDownload = () => {
    if (!metadata || !selectedFormat) return;
    if (isDuplicateActive) {
      setDuplicateNotice("This stream is already active in the queue.");
      return;
    }
    setDuplicateNotice(null);
    onEnqueueDownloadDemo(metadata, selectedFormat.label, outputDir);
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
                Auto-detect and download authorized video, audio, or media streams in one step.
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

              <button
                type="submit"
                disabled={loading}
                className="inline-flex h-12 cursor-pointer items-center justify-center gap-2 rounded-[14px] bg-[var(--accent-primary)] px-6 text-[14px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
              >
                {loading ? (
                  <>
                    <Loader2 className="h-4 w-4 animate-spin" aria-hidden="true" />
                    <span>Analyzing</span>
                  </>
                ) : (
                  <>
                    <span>Analyze</span>
                    <ArrowRight className="h-4 w-4" aria-hidden="true" />
                  </>
                )}
              </button>
            </form>

            {/* Quick sample & subtle developer scenario menu */}
            <div className="flex flex-wrap items-center gap-3 text-[13px]">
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
                <span>Try sample link</span>
              </button>

              <span className="text-[var(--text-muted)]">·</span>
              <span className="text-[var(--text-muted)]">
                Supports YouTube, TikTok, Instagram (HTTPS)
              </span>

              <div className="relative ml-auto">
                <button
                  type="button"
                  onClick={() => setDevMenuOpen((v) => !v)}
                  aria-expanded={devMenuOpen}
                  className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-2 py-1 text-[12px] text-[var(--text-muted)] transition-colors hover:bg-[var(--bg-surface)]/70 hover:text-[var(--text-primary)]"
                >
                  <SlidersHorizontal className="h-3.5 w-3.5" aria-hidden="true" />
                  <span>Test scenario{scenario !== "ok" ? `: ${scenario}` : ""}</span>
                </button>

                {devMenuOpen && (
                  <div className="solid-panel absolute right-0 top-9 z-20 w-52 rounded-[14px] p-1.5">
                    {(
                      [
                        ["ok", "Valid stream"],
                        ["invalid", "Invalid URL"],
                        ["offline", "Network offline"],
                        ["private", "Private media"],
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
      {error && (
        <div
          role="alert"
          className="flex flex-wrap items-center justify-between gap-3 rounded-[16px] border border-rose-500/30 bg-rose-500/10 px-5 py-4 text-[14px] text-rose-800 dark:text-rose-200"
        >
          <div className="flex items-start gap-3">
            <AlertTriangle className="mt-0.5 h-5 w-5 shrink-0" aria-hidden="true" />
            <div>
              <p className="font-semibold">Unable to analyze link</p>
              <p className="mt-0.5 text-[13px] opacity-90">{error}</p>
            </div>
          </div>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => void handleAnalyze()}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-[10px] border border-rose-500/35 bg-[var(--bg-surface)] px-3 py-1.5 text-[13px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-elevated)]"
            >
              <RotateCcw className="h-3.5 w-3.5" aria-hidden="true" />
              <span>Retry</span>
            </button>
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

      {/* Loading Skeleton */}
      {loading && (
        <div
          aria-live="polite"
          className="studio-card flex flex-col gap-5 rounded-[22px] p-5 md:flex-row md:items-center"
        >
          <div className="h-36 w-full shrink-0 rounded-[16px] bg-[var(--bg-elevated)] md:w-64" />
          <div className="flex-1 space-y-3">
            <div className="h-6 w-2/3 rounded-lg bg-[var(--bg-elevated)]" />
            <div className="h-4 w-1/2 rounded-lg bg-[var(--bg-elevated)]" />
            <div className="flex gap-2 pt-1">
              <div className="h-9 w-28 rounded-[10px] bg-[var(--bg-elevated)]" />
              <div className="h-9 w-28 rounded-[10px] bg-[var(--bg-elevated)]" />
              <div className="h-9 w-28 rounded-[10px] bg-[var(--bg-elevated)]" />
            </div>
          </div>
        </div>
      )}

      {/* Analyzed Result Card */}
      {metadata && !loading && (
        <section className="studio-card rounded-[22px] p-5 md:p-6">
          <div className="flex flex-col gap-5 lg:flex-row lg:items-center">
            {/* Thumbnail Preview (gradient, no external photo dependency) */}
            <div className="relative flex h-40 w-full shrink-0 items-center justify-center overflow-hidden rounded-[16px] bg-gradient-to-br from-sky-500/80 via-indigo-500/75 to-amber-400/75 lg:w-[272px]">
              <div className="flex h-12 w-12 items-center justify-center rounded-full bg-black/45 text-white backdrop-blur-xs">
                <Play className="ml-0.5 h-5 w-5 fill-current" aria-hidden="true" />
              </div>
              <span className="absolute bottom-2.5 right-2.5 rounded-md bg-black/70 px-2 py-0.5 text-[12px] font-medium text-white">
                {metadata.durationLabel}
              </span>
              <span className="absolute left-2.5 top-2.5 rounded-md bg-black/55 px-2 py-0.5 text-[11px] font-medium text-white">
                {metadata.platform}
              </span>
            </div>

            {/* Metadata & Format Selector */}
            <div className="min-w-0 flex-1 space-y-3.5">
              <div>
                <h3 className="truncate text-[20px] font-bold tracking-tight text-[var(--text-primary)]">
                  {metadata.title}
                </h3>
                <p className="mt-0.5 text-[13px] text-[var(--text-secondary)]">
                  {metadata.channel} · {metadata.durationLabel}
                </p>
              </div>

              <div className="flex flex-wrap gap-2">
                {metadata.formats.map((fmt) => {
                  const isSelected = selectedFormatId === fmt.id;
                  const isAudioOnly = fmt.container === "M4A";
                  return (
                    <button
                      key={fmt.id}
                      type="button"
                      onClick={() => {
                        setSelectedFormatId(fmt.id);
                        setDuplicateNotice(null);
                      }}
                      className={`inline-flex cursor-pointer items-center gap-2 rounded-[11px] border px-3.5 py-2 text-[13px] transition-colors ${
                        isSelected
                          ? "border-[var(--accent-primary)] bg-[var(--accent-primary)] font-semibold text-[var(--accent-primary-fg)]"
                          : "border-[var(--border-subtle)] bg-[var(--bg-elevated)] font-medium text-[var(--text-primary)] hover:border-[var(--border-strong)]"
                      }`}
                    >
                      {isAudioOnly ? (
                        <Music className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
                      ) : (
                        <Film className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
                      )}
                      <span>{fmt.label}</span>
                      <span className="opacity-75">· {fmt.estimatedSizeLabel}</span>
                    </button>
                  );
                })}
              </div>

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
                </div>

                <button
                  type="button"
                  onClick={handleStartDownload}
                  disabled={isDuplicateActive}
                  className="inline-flex h-11 shrink-0 cursor-pointer items-center justify-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-6 text-[14px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-45"
                >
                  <Download className="h-4 w-4" aria-hidden="true" />
                  <span>{isDuplicateActive ? "In Queue" : "Download"}</span>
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
      )}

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
                job.status === "validating";
              const isDone = job.status === "completed";
              const isFailed = job.status === "failed" || job.status === "cancelled";

              return (
                <div
                  key={job.id}
                  className="flex flex-col gap-3 px-5 py-4 sm:flex-row sm:items-center sm:justify-between"
                >
                  <div className="flex min-w-0 items-center gap-3.5">
                    <div className="flex h-11 w-16 shrink-0 items-center justify-center rounded-[10px] bg-gradient-to-br from-sky-500/30 to-indigo-500/30 text-[var(--text-primary)]">
                      <Film className="h-4 w-4" aria-hidden="true" />
                    </div>
                    <div className="min-w-0">
                      <p className="truncate text-[14px] font-semibold text-[var(--text-primary)]">
                        {job.outputName}
                      </p>
                      <p className="truncate text-[13px] text-[var(--text-secondary)]">
                        {job.title} · {formatBytes(job.outputBytes ?? job.inputBytes)}
                      </p>
                    </div>
                  </div>

                  <div className="flex flex-1 items-center gap-4 sm:max-w-md sm:justify-end">
                    <div className="w-full max-w-[180px]">
                      <div className="h-2 w-full overflow-hidden rounded-full bg-[var(--bg-elevated)]">
                        <div
                          className={`h-full rounded-full transition-all duration-300 ${
                            isDone
                              ? "bg-emerald-500"
                              : isFailed
                                ? "bg-rose-500"
                                : "bg-sky-500"
                          }`}
                          style={{ width: `${job.progress ?? 0}%` }}
                        />
                      </div>
                    </div>

                    <span className="w-28 shrink-0 text-right text-[13px] text-[var(--text-secondary)]">
                      {isDone
                        ? "Simulated"
                        : isFailed
                          ? job.status === "cancelled"
                            ? "Cancelled"
                            : "Failed"
                          : `${job.progress ?? 0}%`}
                    </span>

                    <div className="flex shrink-0 items-center gap-1.5">
                      {isActive && (
                        <button
                          type="button"
                          onClick={() => onCancelJob(job.id)}
                          aria-label={`Cancel ${job.outputName}`}
                          title="Cancel"
                          className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                        >
                          <X className="h-4 w-4" aria-hidden="true" />
                        </button>
                      )}
                      {isFailed && (
                        <button
                          type="button"
                          onClick={() => onRetryJob(job.id)}
                          aria-label={`Retry ${job.outputName}`}
                          title="Retry"
                          className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                        >
                          <RotateCcw className="h-4 w-4" aria-hidden="true" />
                        </button>
                      )}
                      {isDone && (
                        <>
                          <button
                            type="button"
                            onClick={() => onOpenFolderDemo(job.outputDir)}
                            aria-label={`Open folder for ${job.outputName}`}
                            title="Open output folder (Demo)"
                            className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                          >
                            <FolderOpen className="h-4 w-4" aria-hidden="true" />
                          </button>
                          <button
                            type="button"
                            onClick={() => onOpenFolderDemo(job.outputDir)}
                            aria-label={`Preview ${job.outputName}`}
                            title="Open file (Demo)"
                            className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                          >
                            <ExternalLink className="h-4 w-4" aria-hidden="true" />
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
