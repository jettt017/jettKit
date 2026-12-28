import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Film, Play, RotateCcw, Scissors } from "lucide-react";
import { getJettKitService } from "../../services";
import { resolveMediaUrl } from "../../services/mediaUrl";
import type { FilmstripFrame } from "../../services/types";

export interface VideoFilmstripTimelineProps {
  sourcePath: string;
  sourceId: string;
  durationSec: number;
  currentTime: number;
  isTrimMode: boolean;
  trimStart: number;
  trimEnd: number;
  isPlaying: boolean;
  onSeek: (timeSec: number) => void;
  onTrimChange: (startSec: number, endSec: number) => void;
  onPreviewSelection?: () => void;
  onResetSelection?: () => void;
}

const MIN_TRIM_GAP_SEC = 0.2;

function formatTimestamp(sec: number, showTenths = false): string {
  const safe = Number.isFinite(sec) ? Math.max(0, sec) : 0;
  const mins = Math.floor(safe / 60);
  const secs = Math.floor(safe % 60);
  const tenths = Math.floor((safe - Math.floor(safe)) * 10);
  const base = `${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
  return showTenths ? `${base}.${tenths}` : base;
}

type DragMode = "scrub" | "trim-start" | "trim-end" | "trim-range" | null;

export function VideoFilmstripTimeline({
  sourcePath,
  sourceId,
  durationSec,
  currentTime,
  isTrimMode,
  trimStart,
  trimEnd,
  isPlaying,
  onSeek,
  onTrimChange,
  onPreviewSelection,
  onResetSelection,
}: VideoFilmstripTimelineProps) {
  const service = getJettKitService();
  const isNative = service.mode === "native";

  const containerRef = useRef<HTMLDivElement>(null);
  const trackRef = useRef<HTMLDivElement>(null);

  const [containerWidth, setContainerWidth] = useState(640);
  const [framesByIndex, setFramesByIndex] = useState<Record<number, FilmstripFrame>>({});
  const [isLoading, setIsLoading] = useState(false);
  const [fallbackReason, setFallbackReason] = useState<string | null>(null);

  // Hover tooltip state
  const [hoverX, setHoverX] = useState<number | null>(null);
  const [hoverTime, setHoverTime] = useState<number | null>(null);

  // Active pointer drag state
  const dragModeRef = useRef<DragMode>(null);
  const rangeDragOffsetRef = useRef<{ offsetSec: number; spanSec: number }>({
    offsetSec: 0,
    spanSec: 0,
  });
  const pendingSeekRef = useRef<number | null>(null);
  const seekRafRef = useRef<number | null>(null);

  const safeDuration = Math.max(0.1, Number.isFinite(durationSec) && durationSec > 0 ? durationSec : 0.1);

  // Adaptive thumbnail count based on container width (6..16)
  const targetCount = useMemo(() => {
    const raw = Math.floor(containerWidth / 88);
    return Math.max(6, Math.min(16, raw));
  }, [containerWidth]);

  // Observe container width with slight debounce so window resize doesn't spam FFmpeg
  useEffect(() => {
    const el = containerRef.current;
    if (!el || typeof ResizeObserver === "undefined") return;
    let timer: number | null = null;
    const observer = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (!entry) return;
      const nextWidth = Math.round(entry.contentRect.width);
      if (timer !== null) window.clearTimeout(timer);
      timer = window.setTimeout(() => {
        setContainerWidth((prev) => (Math.abs(prev - nextWidth) >= 64 ? nextWidth : prev));
      }, 180);
    });
    observer.observe(el);
    setContainerWidth(Math.round(el.getBoundingClientRect().width || 640));
    return () => {
      observer.disconnect();
      if (timer !== null) window.clearTimeout(timer);
    };
  }, []);

  // Fetch real filmstrip frames in native mode with progressive updates & cancellation
  useEffect(() => {
    setFramesByIndex({});
    setFallbackReason(null);

    if (!isNative || !sourcePath || !service.generateVideoFilmstrip) {
      setIsLoading(false);
      return;
    }

    let cancelled = false;
    const reqId = `fs-${sourceId}-${targetCount}-${Date.now()}`;
    let unlisten: (() => void) | null = null;

    setIsLoading(true);

    const run = async () => {
      if (service.subscribeVideoFilmstripFrame) {
        try {
          unlisten = await service.subscribeVideoFilmstripFrame((evt) => {
            if (cancelled || evt.requestId !== reqId) return;
            setFramesByIndex((prev) => ({
              ...prev,
              [evt.frame.index]: evt.frame,
            }));
          });
        } catch {
          // Ignore listener failure; final invoke result will still populate frames
        }
      }

      if (cancelled) return;

      try {
        const res = await service.generateVideoFilmstrip!(sourcePath, targetCount, 180, reqId);
        if (cancelled) return;
        if (res.status === "ready" && res.frames.length > 0) {
          const map: Record<number, FilmstripFrame> = {};
          for (const f of res.frames) {
            map[f.index] = f;
          }
          setFramesByIndex(map);
          setFallbackReason(null);
        } else {
          setFallbackReason(res.fallbackReason ?? "filmstrip_unavailable");
        }
      } catch (err) {
        if (!cancelled) {
          const msg = err instanceof Error ? err.message : String(err);
          if (!msg.toLowerCase().includes("cancelled")) {
            setFallbackReason(msg);
          }
        }
      } finally {
        if (!cancelled) {
          setIsLoading(false);
        }
      }
    };

    void run();

    return () => {
      cancelled = true;
      if (unlisten) unlisten();
      if (service.cancelThumbnailRequest) {
        void service.cancelThumbnailRequest(reqId).catch(() => {});
      }
    };
  }, [isNative, sourcePath, sourceId, targetCount, service]);

  // Cancel any pending seek RAF on unmount
  useEffect(() => {
    return () => {
      if (seekRafRef.current !== null) {
        window.cancelAnimationFrame(seekRafRef.current);
      }
    };
  }, []);

  const scheduleSeek = useCallback(
    (timeSec: number) => {
      pendingSeekRef.current = Math.max(0, Math.min(safeDuration, timeSec));
      if (seekRafRef.current !== null) return;
      seekRafRef.current = window.requestAnimationFrame(() => {
        seekRafRef.current = null;
        if (pendingSeekRef.current !== null) {
          onSeek(pendingSeekRef.current);
          pendingSeekRef.current = null;
        }
      });
    },
    [onSeek, safeDuration]
  );

  const clientXToTime = useCallback(
    (clientX: number): number => {
      const el = trackRef.current;
      if (!el) return 0;
      const rect = el.getBoundingClientRect();
      if (rect.width <= 0) return 0;
      const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width));
      return Math.round(ratio * safeDuration * 100) / 100;
    },
    [safeDuration]
  );

  const clampedStart = Math.max(0, Math.min(trimStart, safeDuration));
  const clampedEnd = Math.max(clampedStart, Math.min(trimEnd, safeDuration));
  const selectionValid = clampedEnd - clampedStart >= MIN_TRIM_GAP_SEC;
  const selectedDuration = Math.max(0, clampedEnd - clampedStart);

  const startPct = (clampedStart / safeDuration) * 100;
  const endPct = (clampedEnd / safeDuration) * 100;
  const playheadPct = Math.max(0, Math.min(100, (currentTime / safeDuration) * 100));

  const currentSegmentIdx = Math.min(
    targetCount - 1,
    Math.max(0, Math.floor((currentTime / safeDuration) * targetCount))
  );

  const startDrag = (mode: DragMode, e: React.PointerEvent<HTMLElement>) => {
    e.preventDefault();
    e.stopPropagation();
    dragModeRef.current = mode;
    const track = trackRef.current;
    if (track) {
      try {
        track.setPointerCapture(e.pointerId);
      } catch {
        // Ignore if pointer capture is unavailable
      }
    }

    const t = clientXToTime(e.clientX);
    if (mode === "scrub") {
      scheduleSeek(t);
    } else if (mode === "trim-range") {
      rangeDragOffsetRef.current = {
        offsetSec: t - clampedStart,
        spanSec: Math.max(MIN_TRIM_GAP_SEC, clampedEnd - clampedStart),
      };
    } else if (mode === "trim-start") {
      const nextStart = Math.max(0, Math.min(t, clampedEnd - MIN_TRIM_GAP_SEC));
      onTrimChange(Math.round(nextStart * 100) / 100, clampedEnd);
      scheduleSeek(nextStart);
    } else if (mode === "trim-end") {
      const nextEnd = Math.min(safeDuration, Math.max(t, clampedStart + MIN_TRIM_GAP_SEC));
      onTrimChange(clampedStart, Math.round(nextEnd * 100) / 100);
      scheduleSeek(nextEnd);
    }
  };

  const handleTrackPointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    const el = trackRef.current;
    if (el) {
      const rect = el.getBoundingClientRect();
      const relX = Math.max(0, Math.min(rect.width, e.clientX - rect.left));
      setHoverX(relX);
      setHoverTime(clientXToTime(e.clientX));
    }

    const activeMode = dragModeRef.current;
    if (!activeMode) return;

    const t = clientXToTime(e.clientX);
    if (activeMode === "scrub") {
      scheduleSeek(t);
    } else if (activeMode === "trim-start") {
      const nextStart = Math.max(0, Math.min(t, clampedEnd - MIN_TRIM_GAP_SEC));
      const rounded = Math.round(nextStart * 100) / 100;
      onTrimChange(rounded, clampedEnd);
      scheduleSeek(rounded);
    } else if (activeMode === "trim-end") {
      const nextEnd = Math.min(safeDuration, Math.max(t, clampedStart + MIN_TRIM_GAP_SEC));
      const rounded = Math.round(nextEnd * 100) / 100;
      onTrimChange(clampedStart, rounded);
      scheduleSeek(rounded);
    } else if (activeMode === "trim-range") {
      const { offsetSec, spanSec } = rangeDragOffsetRef.current;
      let nextStart = t - offsetSec;
      nextStart = Math.max(0, Math.min(safeDuration - spanSec, nextStart));
      const nextEnd = Math.min(safeDuration, nextStart + spanSec);
      const rStart = Math.round(nextStart * 100) / 100;
      const rEnd = Math.round(nextEnd * 100) / 100;
      onTrimChange(rStart, rEnd);
      scheduleSeek(rStart);
    }
  };

  const endDrag = (e: React.PointerEvent<HTMLDivElement>) => {
    if (dragModeRef.current) {
      dragModeRef.current = null;
      const track = trackRef.current;
      if (track && track.hasPointerCapture(e.pointerId)) {
        try {
          track.releasePointerCapture(e.pointerId);
        } catch {
          // Ignore
        }
      }
    }
  };

  const slots = useMemo(() => Array.from({ length: targetCount }, (_, i) => i), [targetCount]);
  const loadedCount = Object.keys(framesByIndex).length;

  return (
    <div ref={containerRef} className="studio-card rounded-[16px] p-3.5">
      {/* Header row for Trim summary or Filmstrip status */}
      <div className="mb-2 flex flex-wrap items-center justify-between gap-2 text-[11px]">
        <div className="flex items-center gap-2 text-[var(--text-secondary)]">
          {isTrimMode ? (
            <>
              <span className="inline-flex items-center gap-1 font-semibold text-violet-600 dark:text-violet-400">
                <Scissors className="h-3.5 w-3.5" aria-hidden="true" />
                <span>Trim selection</span>
              </span>
              <span className="tabular-nums text-[var(--text-primary)]">
                {formatTimestamp(clampedStart, true)} – {formatTimestamp(clampedEnd, true)}
              </span>
              <span className="rounded bg-violet-500/12 px-1.5 py-0.5 font-semibold tabular-nums text-violet-700 dark:text-violet-300">
                {formatTimestamp(selectedDuration, true)}
              </span>
            </>
          ) : (
            <span className="inline-flex items-center gap-1.5 font-medium">
              <Film className="h-3.5 w-3.5 text-violet-500" aria-hidden="true" />
              <span>
                {isNative
                  ? isLoading
                    ? `Loading filmstrip (${loadedCount}/${targetCount})…`
                    : loadedCount > 0
                      ? "Video filmstrip"
                      : "Timeline"
                  : "Timeline preview (Demo)"}
              </span>
            </span>
          )}
        </div>

        {isTrimMode && (
          <div className="flex items-center gap-1.5">
            {onPreviewSelection && (
              <button
                type="button"
                disabled={!selectionValid}
                onClick={onPreviewSelection}
                className="inline-flex h-6 cursor-pointer items-center gap-1 rounded-md border border-violet-500/35 bg-violet-500/12 px-2 text-[11px] font-semibold text-violet-700 transition-colors hover:bg-violet-500/20 disabled:cursor-not-allowed disabled:opacity-45 dark:text-violet-300"
              >
                <Play className="h-3 w-3 fill-current" aria-hidden="true" />
                <span>{isPlaying ? "Restart preview" : "Preview range"}</span>
              </button>
            )}
            {onResetSelection && (
              <button
                type="button"
                onClick={onResetSelection}
                className="inline-flex h-6 cursor-pointer items-center gap-1 rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-2 text-[11px] font-medium text-[var(--text-secondary)] transition-colors hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
              >
                <RotateCcw className="h-3 w-3" aria-hidden="true" />
                <span>Reset</span>
              </button>
            )}
          </div>
        )}
      </div>

      {/* Interactive Filmstrip Track */}
      <div
        ref={trackRef}
        role="slider"
        tabIndex={0}
        aria-label="Video filmstrip timeline"
        aria-valuemin={0}
        aria-valuemax={Math.round(safeDuration)}
        aria-valuenow={Math.round(currentTime)}
        onKeyDown={(e) => {
          if (e.key === "ArrowLeft") {
            e.preventDefault();
            onSeek(Math.max(0, currentTime - (e.shiftKey ? 1 : 5)));
          } else if (e.key === "ArrowRight") {
            e.preventDefault();
            onSeek(Math.min(safeDuration, currentTime + (e.shiftKey ? 1 : 5)));
          }
        }}
        onPointerDown={(e) => startDrag("scrub", e)}
        onPointerMove={handleTrackPointerMove}
        onPointerUp={endDrag}
        onPointerCancel={endDrag}
        onPointerLeave={() => {
          if (!dragModeRef.current) {
            setHoverX(null);
            setHoverTime(null);
          }
        }}
        className="relative h-16 w-full select-none touch-none overflow-hidden rounded-[10px] border border-[var(--border-subtle)] bg-[#0f1118] cursor-pointer"
      >
        {/* Filmstrip Frame Grid */}
        <div
          className="grid h-full w-full"
          style={{ gridTemplateColumns: `repeat(${targetCount}, minmax(0, 1fr))` }}
        >
          {slots.map((idx) => {
            const frame = framesByIndex[idx];
            const frameSrc = frame ? resolveMediaUrl(frame.thumbnailPath, null) : null;
            const isCurrent = idx === currentSegmentIdx;
            return (
              <div
                key={idx}
                className={`relative h-full w-full overflow-hidden border-r border-white/10 last:border-r-0 ${
                  isCurrent ? "ring-1 ring-inset ring-violet-400/80" : ""
                }`}
              >
                {frameSrc ? (
                  <img
                    src={frameSrc}
                    alt=""
                    aria-hidden="true"
                    draggable={false}
                    loading="eager"
                    className="h-full w-full object-cover"
                  />
                ) : (
                  <div
                    className={`flex h-full w-full items-center justify-center ${
                      isLoading
                        ? "animate-pulse bg-white/10"
                        : "bg-gradient-to-br from-slate-800 via-slate-900 to-slate-800"
                    }`}
                  >
                    {!isLoading && fallbackReason && idx === 0 ? (
                      <Film className="h-3.5 w-3.5 text-white/35" aria-hidden="true" />
                    ) : null}
                  </div>
                )}
              </div>
            );
          })}
        </div>

        {/* Trim Mode: Dimmed regions outside selection + draggable selection body + handles */}
        {isTrimMode && (
          <>
            {/* Dimmed left */}
            <div
              aria-hidden="true"
              className="pointer-events-none absolute inset-y-0 left-0 bg-black/60"
              style={{ width: `${startPct}%` }}
            />
            {/* Dimmed right */}
            <div
              aria-hidden="true"
              className="pointer-events-none absolute inset-y-0 right-0 bg-black/60"
              style={{ width: `${Math.max(0, 100 - endPct)}%` }}
            />
            {/* Selected range body (draggable to shift range) */}
            <div
              onPointerDown={(e) => startDrag("trim-range", e)}
              title="Drag to move selected range"
              className="absolute inset-y-0 z-10 cursor-grab border-y-2 border-violet-500 bg-violet-500/12 active:cursor-grabbing"
              style={{
                left: `${startPct}%`,
                width: `${Math.max(0, endPct - startPct)}%`,
              }}
            />
            {/* Left Trim Handle (Start) */}
            <div
              role="slider"
              tabIndex={0}
              aria-label="Trim start handle"
              aria-valuemin={0}
              aria-valuemax={Math.round(clampedEnd * 10) / 10}
              aria-valuenow={Math.round(clampedStart * 10) / 10}
              onPointerDown={(e) => startDrag("trim-start", e)}
              onKeyDown={(e) => {
                const step = e.shiftKey ? 1 : 0.2;
                if (e.key === "ArrowLeft") {
                  e.preventDefault();
                  e.stopPropagation();
                  const next = Math.max(0, Math.round((clampedStart - step) * 100) / 100);
                  onTrimChange(next, clampedEnd);
                  onSeek(next);
                } else if (e.key === "ArrowRight") {
                  e.preventDefault();
                  e.stopPropagation();
                  const next = Math.min(
                    clampedEnd - MIN_TRIM_GAP_SEC,
                    Math.round((clampedStart + step) * 100) / 100
                  );
                  onTrimChange(next, clampedEnd);
                  onSeek(next);
                }
              }}
              className="absolute inset-y-0 z-20 flex w-3 -translate-x-1/2 cursor-ew-resize items-center justify-center rounded-l-sm bg-violet-500 shadow-[0_0_8px_rgba(139,92,246,0.75)] hover:bg-violet-400"
              style={{ left: `${startPct}%` }}
            >
              <span className="h-5 w-0.5 rounded-full bg-white" />
            </div>
            {/* Right Trim Handle (End) */}
            <div
              role="slider"
              tabIndex={0}
              aria-label="Trim end handle"
              aria-valuemin={Math.round(clampedStart * 10) / 10}
              aria-valuemax={Math.round(safeDuration * 10) / 10}
              aria-valuenow={Math.round(clampedEnd * 10) / 10}
              onPointerDown={(e) => startDrag("trim-end", e)}
              onKeyDown={(e) => {
                const step = e.shiftKey ? 1 : 0.2;
                if (e.key === "ArrowLeft") {
                  e.preventDefault();
                  e.stopPropagation();
                  const next = Math.max(
                    clampedStart + MIN_TRIM_GAP_SEC,
                    Math.round((clampedEnd - step) * 100) / 100
                  );
                  onTrimChange(clampedStart, next);
                  onSeek(next);
                } else if (e.key === "ArrowRight") {
                  e.preventDefault();
                  e.stopPropagation();
                  const next = Math.min(safeDuration, Math.round((clampedEnd + step) * 100) / 100);
                  onTrimChange(clampedStart, next);
                  onSeek(next);
                }
              }}
              className="absolute inset-y-0 z-20 flex w-3 -translate-x-1/2 cursor-ew-resize items-center justify-center rounded-r-sm bg-violet-500 shadow-[0_0_8px_rgba(139,92,246,0.75)] hover:bg-violet-400"
              style={{ left: `${endPct}%` }}
            >
              <span className="h-5 w-0.5 rounded-full bg-white" />
            </div>
          </>
        )}

        {/* Hover Timestamp Tooltip */}
        {hoverX !== null && hoverTime !== null && (
          <div
            aria-hidden="true"
            className="pointer-events-none absolute top-1 z-30 -translate-x-1/2 rounded bg-black/85 px-1.5 py-0.5 text-[10px] font-semibold tabular-nums text-white shadow"
            style={{
              left: `${Math.max(24, Math.min(containerWidth - 52, hoverX))}px`,
            }}
          >
            {formatTimestamp(hoverTime, true)}
          </div>
        )}

        {/* Playhead Needle */}
        <div
          aria-hidden="true"
          className="pointer-events-none absolute inset-y-0 z-30 w-0.5 bg-white shadow-[0_0_8px_rgba(139,92,246,0.95)]"
          style={{ left: `${playheadPct}%` }}
        >
          <span className="absolute -left-[4px] top-0 h-2.5 w-2.5 rounded-b-sm bg-violet-400 ring-1 ring-white" />
        </div>
      </div>

      {/* Time Ruler Labels */}
      <div className="mt-2 flex justify-between text-[11px] tabular-nums text-[var(--text-muted)]">
        <span>00:00</span>
        <span>{formatTimestamp(safeDuration * 0.25)}</span>
        <span>{formatTimestamp(safeDuration * 0.5)}</span>
        <span>{formatTimestamp(safeDuration * 0.75)}</span>
        <span>{formatTimestamp(safeDuration)}</span>
      </div>
    </div>
  );
}
