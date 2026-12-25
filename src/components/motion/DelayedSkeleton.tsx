import { useEffect, useState } from "react";
import { RotateCcw } from "lucide-react";

interface DelayedSkeletonProps {
  /** Delay before showing skeleton (default 200 ms per MOTION_GUIDE.md). */
  delayMs?: number;
  variant?: "home" | "studio" | "list";
  label?: string;
}

/**
 * Delayed skeleton loader: renders nothing if content resolves within 200 ms,
 * avoiding flash on fast local loads. Shimmer runs at 1500 ms only while visible
 * and stops automatically under Reduced Motion.
 */
export function DelayedSkeleton({
  delayMs = 200,
  variant = "studio",
  label = "Loading view",
}: DelayedSkeletonProps) {
  const [visible, setVisible] = useState(delayMs <= 0);

  useEffect(() => {
    if (delayMs <= 0) {
      setVisible(true);
      return;
    }
    const id = window.setTimeout(() => setVisible(true), delayMs);
    return () => window.clearTimeout(id);
  }, [delayMs]);

  if (!visible) return null;

  return (
    <div
      role="status"
      aria-live="polite"
      aria-label={label}
      className="space-y-6 py-2"
    >
      {variant === "home" ? (
        <>
          <div className="jk-skeleton h-[210px] w-full rounded-[22px]" />
          <div className="space-y-3">
            <div className="jk-skeleton h-5 w-36 rounded-lg" />
            <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
              {Array.from({ length: 5 }).map((_, idx) => (
                <div
                  key={idx}
                  className="jk-skeleton h-[116px] rounded-[18px]"
                />
              ))}
            </div>
          </div>
          <div className="space-y-2.5">
            <div className="jk-skeleton h-5 w-40 rounded-lg" />
            <div className="jk-skeleton h-14 w-full rounded-[14px]" />
            <div className="jk-skeleton h-14 w-full rounded-[14px]" />
          </div>
        </>
      ) : variant === "list" ? (
        <>
          <div className="jk-skeleton h-8 w-44 rounded-xl" />
          <div className="jk-skeleton h-[140px] w-full rounded-[22px]" />
          <div className="space-y-2.5">
            <div className="jk-skeleton h-16 w-full rounded-[16px]" />
            <div className="jk-skeleton h-16 w-full rounded-[16px]" />
            <div className="jk-skeleton h-16 w-full rounded-[16px]" />
          </div>
        </>
      ) : (
        <>
          <div className="jk-skeleton h-[150px] w-full rounded-[22px]" />
          <div className="grid grid-cols-1 gap-5 lg:grid-cols-12">
            <div className="jk-skeleton h-[320px] rounded-[22px] lg:col-span-7" />
            <div className="jk-skeleton h-[320px] rounded-[22px] lg:col-span-5" />
          </div>
        </>
      )}
    </div>
  );
}

interface ViewLoadErrorProps {
  message?: string;
  onRetry: () => void;
}

export function ViewLoadError({
  message = "This section could not be loaded.",
  onRetry,
}: ViewLoadErrorProps) {
  return (
    <div
      role="alert"
      className="studio-card flex flex-col items-center justify-center rounded-[22px] px-6 py-14 text-center"
    >
      <p className="text-[16px] font-semibold text-[var(--text-primary)]">
        {message}
      </p>
      <p className="mt-1 text-[13px] text-[var(--text-secondary)]">
        Your active queue and local files remain untouched.
      </p>
      <button
        type="button"
        onClick={onRetry}
        className="mt-5 inline-flex h-10 cursor-pointer items-center gap-2 rounded-[11px] bg-[var(--accent-primary)] px-4 text-[14px] font-medium text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90"
      >
        <RotateCcw className="h-4 w-4" aria-hidden="true" />
        <span>Retry</span>
      </button>
    </div>
  );
}
