import { FolderOpen, X } from "lucide-react";

export interface SuccessNotification {
  id: string;
  title: string;
  summary: string;
  outputDir: string;
  isDemo?: boolean;
  allDone?: boolean;
}

interface SuccessFeedbackProps {
  notification: SuccessNotification | null;
  reducedMotion: boolean;
  onOpenFolder: (dir: string) => void;
  onDismiss: () => void;
}

/**
 * Non-blocking completion banner with animated checkmark (800 ms total).
 * Never steals keyboard focus from the user and allows immediate access to output.
 */
export function SuccessFeedback({
  notification,
  reducedMotion,
  onOpenFolder,
  onDismiss,
}: SuccessFeedbackProps) {
  if (!notification) return null;

  return (
    <div
      key={notification.id}
      role="status"
      aria-live="polite"
      className="solid-panel jk-success-enter fixed top-16 right-6 z-40 flex w-full max-w-[380px] items-center gap-3.5 rounded-[18px] p-4 shadow-xl"
    >
      <div
        className={`flex h-11 w-11 shrink-0 items-center justify-center rounded-full bg-gradient-to-br from-[#78e7b5] to-[#139869] shadow-[0_8px_24px_rgba(35,198,141,0.28)] ${
          reducedMotion ? "" : "jk-check-circle"
        }`}
        aria-hidden="true"
      >
        <svg className="h-6 w-6" viewBox="0 0 24 24">
          <path
            d="M4 12l5 5L20 6"
            fill="none"
            stroke="white"
            strokeWidth="2.6"
            strokeLinecap="round"
            strokeLinejoin="round"
            strokeDasharray="30"
            className={reducedMotion ? "" : "jk-check-path"}
          />
        </svg>
      </div>

      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2">
          <p className="truncate text-[14px] font-semibold tracking-tight text-[var(--text-primary)]">
            {notification.allDone ? (
              <>
                All <span className="font-onboarding-serif text-[16px]">done.</span>
              </>
            ) : (
              notification.title || "Task completed"
            )}
          </p>
          {notification.isDemo && (
            <span className="rounded bg-[var(--pill-bg)] px-1.5 py-0.5 text-[10px] font-medium text-[var(--text-secondary)]">
              Demo
            </span>
          )}
        </div>
        <p
          className="mt-0.5 truncate text-[12px] text-[var(--text-secondary)]"
          title={notification.summary}
        >
          {notification.summary}
        </p>
        <div className="mt-2 flex items-center gap-2">
          <button
            type="button"
            onClick={() => onOpenFolder(notification.outputDir)}
            className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg bg-[var(--bg-elevated)] px-2.5 py-1 text-[12px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--nav-active-bg)]"
          >
            <FolderOpen className="h-3.5 w-3.5" aria-hidden="true" />
            <span>Open folder</span>
          </button>
        </div>
      </div>

      <button
        type="button"
        onClick={onDismiss}
        aria-label="Dismiss completion notice"
        className="inline-flex h-7 w-7 shrink-0 cursor-pointer items-center justify-center rounded-lg text-[var(--text-muted)] transition-colors hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
      >
        <X className="h-4 w-4" aria-hidden="true" />
      </button>
    </div>
  );
}
