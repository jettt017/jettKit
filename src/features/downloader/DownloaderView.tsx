import { useState } from "react";
import { AlertTriangle, Download, Link2, Loader2 } from "lucide-react";
import { getJettKitService } from "../../services";
import type { DownloaderMetadata } from "../../services/types";

interface DownloaderViewProps {
  defaultOutputDir: string;
  onEnqueueDownloadDemo: (
    meta: DownloaderMetadata,
    formatLabel: string,
    outputDir: string
  ) => void;
}

export function DownloaderView({
  defaultOutputDir,
  onEnqueueDownloadDemo,
}: DownloaderViewProps) {
  const service = getJettKitService();
  const [url, setUrl] = useState("https://www.youtube.com/watch?v=dQw4w9WgXcQ");
  const [scenario, setScenario] = useState<
    "ok" | "invalid" | "offline" | "private" | "restricted"
  >("ok");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [metadata, setMetadata] = useState<DownloaderMetadata | null>(null);
  const [selectedFormatId, setSelectedFormatId] = useState("1080p-mp4");
  const [outputDir, setOutputDir] = useState(defaultOutputDir);

  const handleAnalyze = async () => {
    setLoading(true);
    setError(null);
    setMetadata(null);
    try {
      const result = await service.analyzeUrl(url, scenario);
      setMetadata(result);
      setSelectedFormatId(result.formats[0]?.id ?? "1080p-mp4");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to inspect URL.");
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Downloader</h1>
          <p className="text-sm text-[var(--text-secondary)]">
            Paste an authorized HTTPS link from YouTube, TikTok, or Instagram to inspect available streams.
          </p>
        </div>
        <span className="rounded-full border border-sky-500/30 bg-sky-500/15 px-3 py-1 text-xs font-medium text-sky-800 dark:text-sky-300">
          Phase 1 URL Preview · Native yt-dlp in Phase 5
        </span>
      </div>

      <div className="solid-panel space-y-4 rounded-[20px] p-5">
        <div className="flex flex-col gap-2.5 sm:flex-row">
          <div className="relative flex-1">
            <Link2
              className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-[var(--text-muted)]"
              aria-hidden="true"
            />
            <input
              type="url"
              aria-label="Media HTTPS URL"
              value={url}
              onChange={(e) => setUrl(e.target.value)}
              placeholder="https://www.youtube.com/watch?v=..."
              className="w-full rounded-[12px] border border-[var(--border-strong)] bg-[var(--bg-canvas)] py-2.5 pl-9 pr-3 text-sm"
            />
          </div>
          <button
            type="button"
            onClick={() => void handleAnalyze()}
            disabled={loading}
            className="inline-flex cursor-pointer items-center justify-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-5 py-2.5 text-sm font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90 disabled:opacity-50"
          >
            {loading && <Loader2 className="h-4 w-4 animate-spin" aria-hidden="true" />}
            <span>Analyze URL</span>
          </button>
        </div>

        {/* Phase 1 demo scenario selector */}
        <div className="flex flex-wrap items-center gap-2 text-xs">
          <span className="text-[var(--text-muted)]">Demo scenario:</span>
          {(
            [
              ["ok", "Valid stream"],
              ["invalid", "Invalid URL"],
              ["offline", "Network offline"],
              ["private", "Private media"],
              ["restricted", "Restricted"],
            ] as const
          ).map(([id, label]) => (
            <button
              key={id}
              type="button"
              onClick={() => setScenario(id)}
              className={`cursor-pointer rounded-full border px-2.5 py-1 transition-colors ${
                scenario === id
                  ? "border-sky-500/50 bg-sky-500/15 text-sky-800 dark:text-sky-300"
                  : "border-[var(--border-glass)] bg-[var(--bg-elevated)] text-[var(--text-secondary)]"
              }`}
            >
              {label}
            </button>
          ))}
        </div>

        {error && (
          <div
            role="alert"
            className="flex items-start gap-2.5 rounded-[12px] border border-rose-500/35 bg-rose-500/12 p-3.5 text-xs text-rose-800 dark:text-rose-200"
          >
            <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
            <span>{error}</span>
          </div>
        )}
      </div>

      {metadata && (
        <div className="glass-panel space-y-4 rounded-[20px] p-5">
          <div className="flex flex-wrap items-start justify-between gap-3">
            <div>
              <span className="rounded-full bg-[#72b7ff]/20 px-2.5 py-0.5 text-[11px] font-semibold text-sky-800 dark:text-sky-300">
                {metadata.platform} · {metadata.durationLabel}
              </span>
              <h2 className="mt-2 text-base font-semibold">{metadata.title}</h2>
              <p className="text-xs text-[var(--text-secondary)]">
                {metadata.channel}
              </p>
            </div>
          </div>

          <div className="grid grid-cols-1 gap-2 sm:grid-cols-3">
            {metadata.formats.map((fmt) => (
              <button
                key={fmt.id}
                type="button"
                onClick={() => setSelectedFormatId(fmt.id)}
                className={`cursor-pointer rounded-[12px] border p-3 text-left text-xs transition-colors ${
                  selectedFormatId === fmt.id
                    ? "border-sky-500 bg-sky-500/12"
                    : "border-[var(--border-glass)] bg-[var(--bg-solid)]"
                }`}
              >
                <p className="font-semibold">{fmt.label}</p>
                <p className="mt-0.5 text-[var(--text-secondary)]">
                  {fmt.container} · {fmt.estimatedSizeLabel}
                </p>
              </button>
            ))}
          </div>

          <div className="flex flex-col gap-3 sm:flex-row sm:items-end">
            <div className="flex-1">
              <label htmlFor="dl-out" className="text-xs font-medium">
                Destination folder
              </label>
              <input
                id="dl-out"
                type="text"
                value={outputDir}
                onChange={(e) => setOutputDir(e.target.value)}
                className="mt-1 w-full rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-solid)] px-3 py-2 text-xs"
              />
            </div>
            <button
              type="button"
              onClick={() => {
                const chosen =
                  metadata.formats.find((f) => f.id === selectedFormatId)?.label ??
                  "1080p";
                onEnqueueDownloadDemo(metadata, chosen, outputDir);
              }}
              className="inline-flex cursor-pointer items-center justify-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-5 py-2.5 text-sm font-semibold text-[var(--accent-primary-fg)]"
            >
              <Download className="h-4 w-4" aria-hidden="true" />
              <span>Start download (Demo)</span>
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
