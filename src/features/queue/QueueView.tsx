import { Ban, RotateCcw, Sparkles } from "lucide-react";
import { StatusBadge } from "../../components/StatusBadge";
import { formatBytes } from "../../services";
import type { JobItem } from "../../services/types";

interface QueueViewProps {
  jobs: JobItem[];
  onCancelJob: (id: string) => void;
  onRetryJob: (id: string) => void;
  onSimulateFailedJob: () => void;
}

export function QueueView({
  jobs,
  onCancelJob,
  onRetryJob,
  onSimulateFailedJob,
}: QueueViewProps) {
  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Queue</h1>
          <p className="text-sm text-[var(--text-secondary)]">
            Navigating between studios never interrupts active tasks. Heavy jobs run 1 at a time by default.
          </p>
        </div>
        <button
          type="button"
          onClick={onSimulateFailedJob}
          className="inline-flex cursor-pointer items-center gap-1.5 rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-solid)] px-3 py-1.5 text-xs font-medium text-[var(--text-primary)] hover:bg-[var(--bg-elevated)]"
        >
          <Sparkles className="h-3.5 w-3.5 text-rose-500" aria-hidden="true" />
          <span>Simulate failed task (Demo)</span>
        </button>
      </div>

      <div className="solid-panel overflow-hidden rounded-[20px]">
        {jobs.length === 0 ? (
          <div className="p-8 text-center">
            <p className="text-sm font-medium">Queue is empty</p>
            <p className="mt-1 text-xs text-[var(--text-secondary)]">
              Start an image, video, or URL task to monitor progress here.
            </p>
          </div>
        ) : (
          <ul className="divide-y divide-[var(--border-glass)]">
            {jobs.map((job) => {
              const isActive =
                job.status === "queued" ||
                job.status === "running" ||
                job.status === "validating";
              const canRetry =
                job.status === "failed" ||
                job.status === "cancelled" ||
                job.status === "interrupted";

              return (
                <li key={job.id} className="space-y-2.5 p-4">
                  <div className="flex flex-wrap items-start justify-between gap-3">
                    <div className="min-w-0 flex-1">
                      <div className="flex flex-wrap items-center gap-2">
                        <span className="truncate text-sm font-semibold">
                          {job.title}
                        </span>
                        <StatusBadge status={job.status} />
                        {job.isDemo && (
                          <span className="rounded bg-[var(--bg-elevated)] px-1.5 py-0.5 text-[10px] font-medium text-[var(--text-muted)]">
                            Demo
                          </span>
                        )}
                      </div>
                      <p className="mt-0.5 text-xs text-[var(--text-secondary)]">
                        {job.stageLabel} · Output: {job.outputDir}
                        {job.outputBytes
                          ? ` · ${formatBytes(job.inputBytes)} → ${formatBytes(job.outputBytes)}`
                          : ` · Input: ${formatBytes(job.inputBytes)}`}
                      </p>
                      {job.errorMessage && (
                        <p className="mt-1 text-xs text-rose-600 dark:text-rose-400">
                          {job.errorMessage}
                        </p>
                      )}
                    </div>

                    <div className="flex items-center gap-2">
                      {isActive && (
                        <button
                          type="button"
                          onClick={() => onCancelJob(job.id)}
                          className="inline-flex cursor-pointer items-center gap-1 rounded-[10px] border border-amber-500/35 bg-amber-500/12 px-3 py-1.5 text-xs font-medium text-amber-800 dark:text-amber-300"
                        >
                          <Ban className="h-3.5 w-3.5" aria-hidden="true" />
                          <span>Cancel</span>
                        </button>
                      )}
                      {canRetry && (
                        <button
                          type="button"
                          onClick={() => onRetryJob(job.id)}
                          className="inline-flex cursor-pointer items-center gap-1 rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-elevated)] px-3 py-1.5 text-xs font-medium"
                        >
                          <RotateCcw className="h-3.5 w-3.5" aria-hidden="true" />
                          <span>Retry</span>
                        </button>
                      )}
                    </div>
                  </div>

                  {/* Progress bar */}
                  {isActive && (
                    <div className="space-y-1">
                      <div className="h-2 w-full overflow-hidden rounded-full bg-[var(--bg-elevated)]">
                        <div
                          className="h-full rounded-full bg-gradient-to-r from-[#72b7ff] to-[#74dab6] transition-all duration-200"
                          style={{ width: `${job.progress ?? 35}%` }}
                        />
                      </div>
                      <div className="flex justify-between text-[11px] text-[var(--text-muted)]">
                        <span>{job.stageLabel}</span>
                        <span>
                          {job.progress !== null ? `${job.progress}%` : "Working..."}
                        </span>
                      </div>
                    </div>
                  )}
                </li>
              );
            })}
          </ul>
        )}
      </div>
    </div>
  );
}
