import { useEffect, useRef, useState } from "react";
import {
  AlertCircle,
  Clock,
  FolderOpen,
  MoreHorizontal,
  Pause,
  Play,
  RotateCcw,
  Sparkles,
  X,
} from "lucide-react";
import {
  OPERATION_META,
  OperationGlassIcon,
} from "../../components/MediaThumbnail";
import type { JobItem } from "../../services/types";

interface QueueViewProps {
  jobs: JobItem[];
  defaultOutputDir: string;
  onPauseJob: (id: string) => void;
  onResumeJob: (id: string) => void;
  onCancelJob: (id: string) => void;
  onRetryJob: (id: string, newOutputDir?: string) => void;
  onSimulateFailedJob: () => void;
  onBrowseFiles: () => void;
  onViewHistory: () => void;
}

function formatEta(etaSec?: number): string | null {
  if (etaSec === undefined || etaSec === null || etaSec <= 0) return null;
  if (etaSec < 60) return `${etaSec}s remaining`;
  const mins = Math.floor(etaSec / 60);
  const secs = etaSec % 60;
  return secs > 0 ? `${mins}m ${secs}s remaining` : `${mins}m remaining`;
}

export function QueueView({
  jobs,
  defaultOutputDir,
  onPauseJob,
  onResumeJob,
  onCancelJob,
  onRetryJob,
  onSimulateFailedJob,
  onBrowseFiles,
  onViewHistory,
}: QueueViewProps) {
  const [devMenuOpen, setDevMenuOpen] = useState(false);
  const [editingFolderJobId, setEditingFolderJobId] = useState<string | null>(
    null
  );
  const [folderDraft, setFolderDraft] = useState("");
  const [busyJobIds, setBusyJobIds] = useState<Set<string>>(new Set());
  const devMenuRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!devMenuOpen) return;
    const onPointerDown = (e: MouseEvent) => {
      if (devMenuRef.current && !devMenuRef.current.contains(e.target as Node)) {
        setDevMenuOpen(false);
      }
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") setDevMenuOpen(false);
    };
    window.addEventListener("mousedown", onPointerDown);
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("mousedown", onPointerDown);
      window.removeEventListener("keydown", onKeyDown);
    };
  }, [devMenuOpen]);

  const processingJobs = jobs.filter(
    (j) =>
      j.status === "running" ||
      j.status === "paused" ||
      j.status === "validating"
  );
  const upNextJobs = jobs.filter((j) => j.status === "queued");
  const attentionJobs = jobs.filter(
    (j) =>
      j.status === "failed" ||
      j.status === "interrupted" ||
      j.status === "cancelled"
  );

  const isEmpty =
    processingJobs.length === 0 &&
    upNextJobs.length === 0 &&
    attentionJobs.length === 0;

  const primaryJob = processingJobs[0] ?? null;
  const secondaryProcessingJobs = processingJobs.slice(1);

  const handleSafeRetry = (job: JobItem, customDir?: string) => {
    if (busyJobIds.has(job.id)) return;
    setBusyJobIds((prev) => new Set(prev).add(job.id));
    onRetryJob(job.id, customDir);
    setEditingFolderJobId(null);
    window.setTimeout(() => {
      setBusyJobIds((prev) => {
        const next = new Set(prev);
        next.delete(job.id);
        return next;
      });
    }, 500);
  };

  return (
    <div className="space-y-8 pb-6">
      {/* Subtle developer testing menu aligned top-right */}
      <div className="flex items-center justify-between">
        <div className="min-w-0">
          {!isEmpty && processingJobs.length > 0 && (
            <h2 className="text-[22px] font-bold tracking-tight text-[var(--text-primary)]">
              Processing
            </h2>
          )}
        </div>

        <div className="relative" ref={devMenuRef}>
          <button
            type="button"
            onClick={() => setDevMenuOpen((v) => !v)}
            aria-label="Queue developer options"
            aria-expanded={devMenuOpen}
            aria-haspopup="menu"
            title="Developer options"
            className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-[10px] text-[var(--text-muted)] transition-colors hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
          >
            <MoreHorizontal className="h-4 w-4" aria-hidden="true" />
          </button>

          {devMenuOpen && (
            <div
              role="menu"
              className="glass-select-popover absolute right-0 top-10 z-40 w-56 rounded-[14px] p-1.5"
            >
              <p className="px-2.5 py-1 text-[11px] font-medium uppercase tracking-wider text-[var(--text-muted)]">
                Developer testing
              </p>
              <button
                type="button"
                role="menuitem"
                onClick={() => {
                  onSimulateFailedJob();
                  setDevMenuOpen(false);
                }}
                className="flex w-full cursor-pointer items-center gap-2 rounded-[10px] px-2.5 py-2 text-left text-[13px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)]"
              >
                <Sparkles
                  className="h-4 w-4 text-rose-500"
                  aria-hidden="true"
                />
                <span>Simulate failed task</span>
              </button>
            </div>
          )}
        </div>
      </div>

      {/* Empty state */}
      {isEmpty && (
        <section className="studio-card flex flex-col items-center justify-center rounded-[22px] px-6 py-16 text-center">
          <div className="mb-4 flex h-14 w-14 items-center justify-center rounded-2xl bg-[var(--bg-elevated)] text-[var(--text-muted)]">
            <Clock className="h-7 w-7" strokeWidth={1.6} aria-hidden="true" />
          </div>
          <h2 className="text-[20px] font-semibold tracking-tight text-[var(--text-primary)]">
            Queue is empty
          </h2>
          <p className="mt-1.5 max-w-md text-[14px] text-[var(--text-secondary)]">
            Start a conversion, compression, or download from any Studio to
            monitor live progress here.
          </p>
          <div className="mt-6 flex flex-wrap items-center justify-center gap-3">
            <button
              type="button"
              onClick={onBrowseFiles}
              className="inline-flex h-10 cursor-pointer items-center gap-2 rounded-[11px] bg-[var(--accent-primary)] px-4 text-[14px] font-medium text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90"
            >
              <FolderOpen className="h-4 w-4" aria-hidden="true" />
              <span>Browse files</span>
            </button>
            <button
              type="button"
              onClick={onViewHistory}
              className="inline-flex h-10 cursor-pointer items-center gap-2 rounded-[11px] border border-[var(--border-strong)] bg-[var(--bg-surface)] px-4 text-[14px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)]"
            >
              <span>View history</span>
            </button>
          </div>
        </section>
      )}

      {/* Processing Section */}
      {primaryJob && (
        <section className="-mt-4 space-y-3" aria-label="Processing tasks">
          {(() => {
            const meta = OPERATION_META[primaryJob.operation];
            const isIndeterminate = primaryJob.progress === null;
            const pct = isIndeterminate
              ? 0
              : Math.max(0, Math.min(100, Math.round(primaryJob.progress ?? 0)));
            const etaLabel =
              primaryJob.status === "paused"
                ? "Paused"
                : isIndeterminate
                  ? "Estimating…"
                  : formatEta(primaryJob.etaSec);

            return (
              <div
                className={`${meta.bannerClass} rounded-[22px] p-5 transition-colors sm:p-6`}
              >
                <div className="flex flex-col gap-5 sm:flex-row sm:items-center">
                  {/* 16:9 Thumbnail */}
                  <div
                    className={`relative aspect-video w-full shrink-0 overflow-hidden rounded-[14px] border border-black/10 bg-gradient-to-br sm:w-[220px] dark:border-white/10 ${meta.thumbGradient}`}
                  >
                    <div className="flex h-full w-full items-center justify-center">
                      <OperationGlassIcon
                        operation={primaryJob.operation}
                        size="lg"
                        className="drop-shadow-md"
                      />
                    </div>
                  </div>

                  {/* Details & Progress */}
                  <div className="min-w-0 flex-1 space-y-3">
                    <div className="min-w-0">
                      <h3
                        className="truncate text-[20px] font-bold tracking-tight text-[var(--text-primary)]"
                        title={primaryJob.title}
                      >
                        {primaryJob.title}
                      </h3>
                      <p className="mt-0.5 truncate text-[15px] text-[var(--text-secondary)]">
                        {primaryJob.operationLabel ?? primaryJob.stageLabel}
                      </p>
                    </div>

                    <div className="flex flex-wrap items-center gap-3 pt-1">
                      {/* Progress bar with synchronized percentage or indeterminate state */}
                      <div className="relative h-5 min-w-[160px] flex-1 overflow-hidden rounded-full bg-black/8 dark:bg-white/10">
                        {isIndeterminate ? (
                          <div
                            role="progressbar"
                            aria-label={`${primaryJob.title} progress`}
                            aria-valuetext="Working"
                            className="jk-progress-indeterminate h-full rounded-full bg-gradient-to-r from-[#7c5dfa] to-[#8b6bff]"
                          />
                        ) : (
                          <>
                            <div
                              role="progressbar"
                              aria-valuenow={pct}
                              aria-valuemin={0}
                              aria-valuemax={100}
                              aria-label={`${primaryJob.title} progress`}
                              className="flex h-full items-center justify-end rounded-full bg-gradient-to-r from-[#7c5dfa] to-[#8b6bff] pr-2.5 text-[11px] font-semibold text-white transition-[width] duration-300"
                              style={{ width: `${pct}%` }}
                            >
                              {pct >= 16 && <span>{pct}%</span>}
                            </div>
                            {pct < 16 && (
                              <span className="absolute inset-y-0 left-2.5 flex items-center text-[11px] font-semibold text-[var(--text-primary)]">
                                {pct}%
                              </span>
                            )}
                          </>
                        )}
                      </div>

                      {/* ETA (hidden if unavailable) */}
                      {etaLabel && (
                        <span className="shrink-0 text-[13px] font-medium text-[var(--text-secondary)] tabular-nums">
                          {etaLabel}
                        </span>
                      )}

                      {/* Pause/Resume & Cancel icon buttons */}
                      <div className="flex shrink-0 items-center gap-2">
                        {primaryJob.status === "paused" ? (
                          <button
                            type="button"
                            disabled={!primaryJob.isDemo}
                            onClick={() => onResumeJob(primaryJob.id)}
                            aria-label={`Resume ${primaryJob.title}`}
                            title={
                              primaryJob.isDemo
                                ? "Resume"
                                : "Pause/Resume is not supported for native tasks."
                            }
                            className="inline-flex h-10 w-10 cursor-pointer items-center justify-center rounded-[12px] border border-[var(--border-strong)] bg-[var(--bg-surface)] text-[var(--text-primary)] shadow-xs transition-colors hover:bg-[var(--bg-elevated)] disabled:cursor-not-allowed disabled:opacity-45"
                          >
                            <Play
                              className="h-4 w-4 fill-current"
                              aria-hidden="true"
                            />
                          </button>
                        ) : (
                          <button
                            type="button"
                            disabled={!primaryJob.isDemo}
                            onClick={() => onPauseJob(primaryJob.id)}
                            aria-label={
                              primaryJob.isDemo
                                ? `Pause ${primaryJob.title}`
                                : `Pause unavailable for native task ${primaryJob.title}`
                            }
                            title={
                              primaryJob.isDemo
                                ? "Pause"
                                : "Pause is not supported for native tasks. Use Cancel to stop."
                            }
                            className="inline-flex h-10 w-10 cursor-pointer items-center justify-center rounded-[12px] border border-[var(--border-strong)] bg-[var(--bg-surface)] text-[var(--text-primary)] shadow-xs transition-colors hover:bg-[var(--bg-elevated)] disabled:cursor-not-allowed disabled:opacity-45"
                          >
                            <Pause className="h-4 w-4" aria-hidden="true" />
                          </button>
                        )}
                        <button
                          type="button"
                          onClick={() => onCancelJob(primaryJob.id)}
                          aria-label={`Cancel ${primaryJob.title}`}
                          title="Cancel"
                          className="inline-flex h-10 w-10 cursor-pointer items-center justify-center rounded-[12px] border border-[var(--border-strong)] bg-[var(--bg-surface)] text-[var(--text-primary)] shadow-xs transition-colors hover:border-rose-500/40 hover:text-rose-600 dark:hover:text-rose-400"
                        >
                          <X className="h-4 w-4" aria-hidden="true" />
                        </button>
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            );
          })()}

          {/* Compact rows for parallel processing tasks */}
          {secondaryProcessingJobs.length > 0 && (
            <div className="divide-y divide-[var(--border-subtle)] border-y border-[var(--border-subtle)]">
              {secondaryProcessingJobs.map((job) => {
                const pct = Math.max(
                  0,
                  Math.min(100, Math.round(job.progress ?? 0))
                );
                const etaLabel =
                  job.status === "paused" ? "Paused" : formatEta(job.etaSec);

                return (
                  <div
                    key={job.id}
                    className="flex flex-wrap items-center justify-between gap-4 py-3.5"
                  >
                    <div className="flex min-w-0 flex-1 items-center gap-3.5">
                      <OperationGlassIcon operation={job.operation} size="md" />
                      <div className="min-w-0 flex-1">
                        <p
                          className="truncate text-[15px] font-semibold text-[var(--text-primary)]"
                          title={job.title}
                        >
                          {job.title}
                        </p>
                        <p className="truncate text-[13px] text-[var(--text-secondary)]">
                          {job.operationLabel ?? job.stageLabel}
                        </p>
                      </div>
                    </div>

                    <div className="flex items-center gap-3">
                      <div className="w-32 overflow-hidden rounded-full bg-[var(--bg-elevated)]">
                        <div
                          role="progressbar"
                          aria-valuenow={pct}
                          aria-valuemin={0}
                          aria-valuemax={100}
                          className="h-2 rounded-full bg-[#7c5dfa] transition-[width] duration-300"
                          style={{ width: `${pct}%` }}
                        />
                      </div>
                      <span className="w-9 text-right text-[12px] font-medium text-[var(--text-secondary)] tabular-nums">
                        {pct}%
                      </span>
                      {etaLabel && (
                        <span className="hidden text-[12px] text-[var(--text-muted)] sm:inline">
                          {etaLabel}
                        </span>
                      )}
                      {job.status === "paused" ? (
                        <button
                          type="button"
                          disabled={!job.isDemo}
                          onClick={() => onResumeJob(job.id)}
                          aria-label={`Resume ${job.title}`}
                          title={
                            job.isDemo
                              ? "Resume"
                              : "Pause/Resume is not supported for native tasks."
                          }
                          className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-[9px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] text-[var(--text-primary)] hover:bg-[var(--bg-elevated)] disabled:cursor-not-allowed disabled:opacity-45"
                        >
                          <Play className="h-3.5 w-3.5" aria-hidden="true" />
                        </button>
                      ) : (
                        <button
                          type="button"
                          disabled={!job.isDemo}
                          onClick={() => onPauseJob(job.id)}
                          aria-label={
                            job.isDemo
                              ? `Pause ${job.title}`
                              : `Pause unavailable for native task ${job.title}`
                          }
                          title={
                            job.isDemo
                              ? "Pause"
                              : "Pause is not supported for native tasks. Use Cancel to stop."
                          }
                          className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-[9px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] text-[var(--text-primary)] hover:bg-[var(--bg-elevated)] disabled:cursor-not-allowed disabled:opacity-45"
                        >
                          <Pause className="h-3.5 w-3.5" aria-hidden="true" />
                        </button>
                      )}
                      <button
                        type="button"
                        onClick={() => onCancelJob(job.id)}
                        aria-label={`Cancel ${job.title}`}
                        className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-[9px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] text-[var(--text-secondary)] hover:border-rose-500/40 hover:text-rose-600"
                      >
                        <X className="h-3.5 w-3.5" aria-hidden="true" />
                      </button>
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </section>
      )}

      {/* Up next Section */}
      {upNextJobs.length > 0 && (
        <section className="space-y-3" aria-label="Up next tasks">
          <h2 className="text-[22px] font-bold tracking-tight text-[var(--text-primary)]">
            Up next
          </h2>
          <ul className="divide-y divide-[var(--border-subtle)] border-t border-[var(--border-subtle)]">
            {upNextJobs.map((job) => (
              <li
                key={job.id}
                className="group flex items-center justify-between gap-4 py-4"
              >
                <div className="flex min-w-0 flex-1 items-center gap-4">
                  <OperationGlassIcon operation={job.operation} size="md" />
                  <div className="min-w-0 flex-1">
                    <p
                      className="truncate text-[16px] font-semibold text-[var(--text-primary)]"
                      title={job.title}
                    >
                      {job.title}
                    </p>
                    <p className="mt-0.5 truncate text-[14px] text-[var(--text-secondary)]">
                      {job.operationLabel ?? job.stageLabel}
                    </p>
                  </div>
                </div>

                <div className="flex shrink-0 items-center gap-2.5">
                  <span className="inline-flex items-center rounded-full bg-emerald-500/12 px-3.5 py-1 text-[13px] font-medium text-emerald-700 dark:bg-emerald-400/15 dark:text-emerald-300">
                    Waiting
                  </span>
                  <button
                    type="button"
                    onClick={() => onCancelJob(job.id)}
                    aria-label={`Cancel ${job.title}`}
                    title="Cancel"
                    className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-[9px] text-[var(--text-muted)] opacity-70 transition-all hover:bg-[var(--bg-elevated)] hover:text-rose-600 focus-visible:opacity-100 group-hover:opacity-100 dark:hover:text-rose-400"
                  >
                    <X className="h-4 w-4" aria-hidden="true" />
                  </button>
                </div>
              </li>
            ))}
          </ul>
        </section>
      )}

      {/* Needs attention Section */}
      {attentionJobs.length > 0 && (
        <section className="space-y-3" aria-label="Tasks needing attention">
          <div className="flex items-center justify-between gap-3">
            <h2 className="text-[22px] font-bold tracking-tight text-[var(--text-primary)]">
              Needs attention
            </h2>
            <button
              type="button"
              onClick={onViewHistory}
              className="cursor-pointer text-[14px] font-medium text-[var(--text-primary)] underline underline-offset-4 transition-opacity hover:opacity-75"
            >
              View history
            </button>
          </div>

          <ul className="divide-y divide-[var(--border-subtle)] border-t border-[var(--border-subtle)]">
            {attentionJobs.map((job) => {
              const isFolderIssue = job.errorCode === "output_folder_unavailable";
              const isEditingFolder = editingFolderJobId === job.id;
              const isBusy = busyJobIds.has(job.id);

              return (
                <li key={job.id} className="space-y-3 py-4">
                  <div className="flex flex-wrap items-center justify-between gap-4">
                    <div className="flex min-w-0 flex-1 items-center gap-4">
                      <OperationGlassIcon operation={job.operation} size="md" />
                      <div className="min-w-0 shrink-0 sm:min-w-[160px]">
                        <p
                          className="truncate text-[16px] font-semibold text-[var(--text-primary)]"
                          title={job.title}
                        >
                          {job.title}
                        </p>
                        <p className="mt-0.5 inline-flex items-center gap-1.5 text-[14px] font-medium text-rose-600 dark:text-rose-400">
                          <AlertCircle
                            className="h-4 w-4 shrink-0"
                            aria-hidden="true"
                          />
                          <span>
                            {job.status === "cancelled"
                              ? "Cancelled"
                              : job.status === "interrupted"
                                ? "Interrupted"
                                : "Failed"}
                          </span>
                        </p>
                      </div>

                      <div className="hidden h-9 w-px bg-[var(--border-subtle)] sm:block" />

                      <p className="min-w-0 flex-1 truncate text-[14px] text-[var(--text-secondary)]">
                        {job.errorMessage ?? "Task could not be completed"}
                      </p>
                    </div>

                    <div className="flex shrink-0 items-center gap-2">
                      {isFolderIssue && !isEditingFolder && (
                        <button
                          type="button"
                          onClick={() => {
                            setEditingFolderJobId(job.id);
                            setFolderDraft(defaultOutputDir);
                          }}
                          className="inline-flex h-10 cursor-pointer items-center gap-1.5 rounded-[11px] border border-[var(--border-strong)] bg-[var(--bg-surface)] px-3.5 text-[14px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)]"
                        >
                          <FolderOpen
                            className="h-4 w-4"
                            aria-hidden="true"
                          />
                          <span>Change folder</span>
                        </button>
                      )}
                      <button
                        type="button"
                        disabled={isBusy}
                        onClick={() =>
                          handleSafeRetry(
                            job,
                            isEditingFolder && folderDraft.trim()
                              ? folderDraft.trim()
                              : undefined
                          )
                        }
                        className="inline-flex h-10 cursor-pointer items-center gap-2 rounded-[11px] bg-[var(--accent-primary)] px-4 text-[14px] font-medium text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
                      >
                        <RotateCcw className="h-4 w-4" aria-hidden="true" />
                        <span>Retry</span>
                      </button>
                    </div>
                  </div>

                  {/* Inline folder recovery editor when Change folder is clicked */}
                  {isEditingFolder && (
                    <div className="flex flex-wrap items-center gap-2.5 rounded-[12px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3">
                      <label
                        htmlFor={`folder-${job.id}`}
                        className="text-[13px] font-medium text-[var(--text-secondary)]"
                      >
                        New output folder:
                      </label>
                      <input
                        id={`folder-${job.id}`}
                        type="text"
                        value={folderDraft}
                        onChange={(e) => setFolderDraft(e.target.value)}
                        className="min-w-[200px] flex-1 rounded-[9px] border border-[var(--border-strong)] bg-[var(--bg-canvas)] px-3 py-1.5 text-[13px] text-[var(--text-primary)]"
                      />
                      <button
                        type="button"
                        onClick={() => setEditingFolderJobId(null)}
                        className="cursor-pointer rounded-[9px] px-2.5 py-1.5 text-[13px] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
                      >
                        Cancel
                      </button>
                    </div>
                  )}
                </li>
              );
            })}
          </ul>
        </section>
      )}
    </div>
  );
}
