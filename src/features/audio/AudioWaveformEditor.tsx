import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  Play,
  Repeat,
  RotateCcw,
  Scissors,
  ZoomIn,
  ZoomOut,
} from "lucide-react";
import { getJettKitService } from "../../services";
import type { AudioWaveformResult } from "../../services/types";

export interface AudioWaveformEditorProps {
  sourcePath: string;
  sourceId: string;
  durationSec: number;
  isTrimMode: boolean;
  startSec: number;
  endSec: number;
  playheadSec: number;
  isPlaying: boolean;
  loopSelection: boolean;
  audioElRef: React.RefObject<HTMLAudioElement | null>;
  onSeek: (timeSec: number) => void;
  onRangeChange: (startSec: number, endSec: number) => void;
  onPlaySelection: () => void;
  onToggleLoopSelection: () => void;
  onResetSelection: () => void;
}

const MIN_TRIM_SEC = 0.1;
const HANDLE_HIT_PX = 10;
const PLAYHEAD_HIT_PX = 8;

type DragKind =
  | "left-handle"
  | "right-handle"
  | "move-range"
  | "new-selection"
  | "scrub-playhead"
  | null;

function formatPreciseClock(sec: number, showTenths = true): string {
  const safe = Number.isFinite(sec) ? Math.max(0, sec) : 0;
  const h = Math.floor(safe / 3600);
  const m = Math.floor((safe % 3600) / 60);
  const s = Math.floor(safe % 60);
  const tenths = Math.floor((safe - Math.floor(safe)) * 10);
  const core =
    h > 0
      ? `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`
      : `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  return showTenths ? `${core}.${tenths}` : core;
}

function roundMs(sec: number): number {
  return Math.round(sec * 100) / 100;
}

export function AudioWaveformEditor({
  sourcePath,
  sourceId,
  durationSec,
  isTrimMode,
  startSec,
  endSec,
  playheadSec,
  isPlaying,
  loopSelection,
  audioElRef,
  onSeek,
  onRangeChange,
  onPlaySelection,
  onToggleLoopSelection,
  onResetSelection,
}: AudioWaveformEditorProps) {
  const service = getJettKitService();
  const isNative = service.mode === "native";

  const wrapperRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);

  const [canvasWidth, setCanvasWidth] = useState(640);
  const [waveform, setWaveform] = useState<AudioWaveformResult | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const [fallbackReason, setFallbackReason] = useState<string | null>(null);

  // Horizontal zoom (1x .. 16x) and viewport start (seconds)
  const [zoom, setZoom] = useState(1);
  const [viewStartSec, setViewStartSec] = useState(0);

  // Hover state
  const [hoverInfo, setHoverInfo] = useState<{ x: number; timeSec: number } | null>(null);
  const [cursorClass, setCursorClass] = useState<string>("cursor-pointer");
  const [hoveredHandle, setHoveredHandle] = useState<"left" | "right" | null>(null);

  // Pointer drag state stored in refs for zero-lag 60fps interaction
  const dragKindRef = useRef<DragKind>(null);
  const dragStartClientXRef = useRef(0);
  const dragMovedRef = useRef(false);
  const anchorTimeRef = useRef(0);
  const moveOffsetRef = useRef({ offsetSec: 0, spanSec: 0 });
  const livePlayheadRef = useRef(playheadSec);

  const safeDuration = Math.max(
    0.1,
    Number.isFinite(durationSec) && durationSec > 0 ? durationSec : 0.1
  );
  const clampedStart = Math.max(0, Math.min(startSec, safeDuration));
  const clampedEnd = Math.max(clampedStart, Math.min(endSec, safeDuration));
  const selectionValid = clampedEnd - clampedStart >= MIN_TRIM_SEC;
  const selectedDuration = Math.max(0, clampedEnd - clampedStart);

  // Visible window based on zoom
  const visibleDuration = safeDuration / zoom;
  const maxViewStart = Math.max(0, safeDuration - visibleDuration);
  const clampedViewStart = Math.max(0, Math.min(viewStartSec, maxViewStart));
  const viewEndSec = Math.min(safeDuration, clampedViewStart + visibleDuration);

  // Keep livePlayheadRef updated when React prop changes (e.g. external seek)
  useEffect(() => {
    livePlayheadRef.current = playheadSec;
  }, [playheadSec]);

  // Reset zoom when switching audio file
  useEffect(() => {
    setZoom(1);
    setViewStartSec(0);
  }, [sourceId]);

  // Observe canvas container width
  useEffect(() => {
    const el = wrapperRef.current;
    if (!el || typeof ResizeObserver === "undefined") return;
    const obs = new ResizeObserver((entries) => {
      const w = Math.round(entries[0]?.contentRect.width || 640);
      setCanvasWidth(Math.max(240, w));
    });
    obs.observe(el);
    setCanvasWidth(Math.max(240, Math.round(el.getBoundingClientRect().width || 640)));
    return () => obs.disconnect();
  }, []);

  // Fetch real FFmpeg waveform envelope in native mode with cancellation
  useEffect(() => {
    setWaveform(null);
    setFallbackReason(null);

    if (!isNative || !sourcePath || !service.generateAudioWaveform) {
      setIsLoading(false);
      return;
    }

    let cancelled = false;
    const reqId = `wf-${sourceId}-${Date.now()}`;
    setIsLoading(true);

    // Request enough resolution for zooming (up to 1200 buckets)
    const buckets = 720;

    void service
      .generateAudioWaveform(sourcePath, buckets, reqId)
      .then((res) => {
        if (cancelled) return;
        if (res.status === "ready" && res.peaks.length > 0) {
          setWaveform(res);
          setFallbackReason(null);
        } else {
          setFallbackReason(res.fallbackReason ?? "waveform_unavailable");
        }
      })
      .catch((err) => {
        if (!cancelled) {
          const msg = err instanceof Error ? err.message : String(err);
          if (!msg.toLowerCase().includes("cancelled")) {
            setFallbackReason(msg);
          }
        }
      })
      .finally(() => {
        if (!cancelled) setIsLoading(false);
      });

    return () => {
      cancelled = true;
      if (service.cancelThumbnailRequest) {
        void service.cancelThumbnailRequest(reqId).catch(() => {});
      }
    };
  }, [isNative, sourcePath, sourceId, service]);

  const timeToX = useCallback(
    (t: number, width: number): number => {
      if (visibleDuration <= 0) return 0;
      return ((t - clampedViewStart) / visibleDuration) * width;
    },
    [clampedViewStart, visibleDuration]
  );

  const xToTime = useCallback(
    (x: number, width: number): number => {
      if (width <= 0) return clampedViewStart;
      const ratio = Math.max(0, Math.min(1, x / width));
      return Math.max(0, Math.min(safeDuration, clampedViewStart + ratio * visibleDuration));
    },
    [clampedViewStart, visibleDuration, safeDuration]
  );

  // Imperative canvas renderer (called on state changes AND inside requestAnimationFrame while playing)
  const drawCanvas = useCallback(
    (currentPlayhead: number) => {
      const canvas = canvasRef.current;
      if (!canvas) return;
      const ctx = canvas.getContext("2d");
      if (!ctx) return;

      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      const width = canvasWidth;
      const height = 148;

      if (canvas.width !== Math.round(width * dpr) || canvas.height !== Math.round(height * dpr)) {
        canvas.width = Math.round(width * dpr);
        canvas.height = Math.round(height * dpr);
      }

      ctx.save();
      ctx.scale(dpr, dpr);

      const isDark = document.documentElement.classList.contains("dark");
      const midY = height / 2;
      const maxAmpHeight = height * 0.42;

      // Clear background
      ctx.clearRect(0, 0, width, height);

      // Subtle horizontal center line & quarter guides
      ctx.strokeStyle = isDark ? "rgba(255,255,255,0.08)" : "rgba(15,23,42,0.08)";
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.moveTo(0, midY);
      ctx.lineTo(width, midY);
      ctx.stroke();

      const selStartX = timeToX(clampedStart, width);
      const selEndX = timeToX(clampedEnd, width);

      // Selection highlight fill (existing JettKit orange accent)
      if (isTrimMode && selectionValid) {
        const sx = Math.max(0, Math.min(width, selStartX));
        const ex = Math.max(0, Math.min(width, selEndX));
        if (ex > sx) {
          ctx.fillStyle = isDark ? "rgba(249, 115, 22, 0.16)" : "rgba(249, 115, 22, 0.13)";
          ctx.fillRect(sx, 0, ex - sx, height);
        }
      }

      // Draw real waveform peaks & RMS
      if (waveform && waveform.peaks.length > 0) {
        const peaks = waveform.peaks;
        const rms = waveform.rms;
        const totalBuckets = peaks.length;

        const barStep = 3;
        const barWidth = 2;
        const barCount = Math.max(1, Math.floor(width / barStep));

        for (let i = 0; i < barCount; i++) {
          const x = i * barStep + 0.5;
          const t0 = xToTime(i * barStep, width);
          const t1 = xToTime((i + 1) * barStep, width);
          const b0 = Math.max(0, Math.min(totalBuckets - 1, Math.floor((t0 / safeDuration) * totalBuckets)));
          const b1 = Math.max(b0, Math.min(totalBuckets - 1, Math.floor((t1 / safeDuration) * totalBuckets)));

          let peak = 0;
          let rmsVal = 0;
          for (let b = b0; b <= b1; b++) {
            if (peaks[b] > peak) peak = peaks[b];
            if ((rms[b] ?? 0) > rmsVal) rmsVal = rms[b] ?? 0;
          }

          const inSelection = !isTrimMode || (selectionValid && t0 >= clampedStart && t0 <= clampedEnd);
          const peakH = Math.max(peak > 0.002 ? 2 : 1, peak * maxAmpHeight);
          const rmsH = Math.max(rmsVal > 0.002 ? 1.5 : 0.5, rmsVal * maxAmpHeight);

          // Outer peak bar
          ctx.fillStyle = inSelection
            ? isDark
              ? "rgba(251, 146, 60, 0.55)"
              : "rgba(249, 115, 22, 0.45)"
            : isDark
              ? "rgba(148, 163, 184, 0.24)"
              : "rgba(100, 116, 139, 0.24)";
          ctx.fillRect(x, midY - peakH, barWidth, peakH * 2);

          // Inner RMS core bar
          if (rmsVal > 0.002) {
            ctx.fillStyle = inSelection
              ? isDark
                ? "#fb923c"
                : "#ea580c"
              : isDark
                ? "rgba(148, 163, 184, 0.36)"
                : "rgba(100, 116, 139, 0.36)";
            ctx.fillRect(x, midY - rmsH, barWidth, rmsH * 2);
          }
        }
      }

      // Trim mode: dim outside selection + draw draggable orange handles
      if (isTrimMode && selectionValid) {
        const sx = Math.max(0, Math.min(width, selStartX));
        const ex = Math.max(0, Math.min(width, selEndX));

        ctx.fillStyle = isDark ? "rgba(9, 11, 18, 0.52)" : "rgba(15, 23, 42, 0.14)";
        if (sx > 0) ctx.fillRect(0, 0, sx, height);
        if (ex < width) ctx.fillRect(ex, 0, width - ex, height);

        // Top & bottom selection borders
        ctx.fillStyle = "#f97316";
        ctx.fillRect(sx, 0, Math.max(0, ex - sx), 2);
        ctx.fillRect(sx, height - 2, Math.max(0, ex - sx), 2);

        // Left trim handle
        if (selStartX >= -8 && selStartX <= width + 8) {
          const hx = Math.max(0, Math.min(width - 4, selStartX));
          ctx.fillStyle = hoveredHandle === "left" ? "#fb923c" : "#f97316";
          ctx.fillRect(hx - 2, 0, 4, height);
          // Handle grip pill
          ctx.beginPath();
          ctx.roundRect(hx - 5, midY - 16, 10, 32, 4);
          ctx.fill();
          ctx.fillStyle = "#ffffff";
          ctx.fillRect(hx - 1, midY - 7, 2, 14);
        }

        // Right trim handle
        if (selEndX >= -8 && selEndX <= width + 8) {
          const hx = Math.max(4, Math.min(width, selEndX));
          ctx.fillStyle = hoveredHandle === "right" ? "#fb923c" : "#f97316";
          ctx.fillRect(hx - 2, 0, 4, height);
          ctx.beginPath();
          ctx.roundRect(hx - 5, midY - 16, 10, 32, 4);
          ctx.fill();
          ctx.fillStyle = "#ffffff";
          ctx.fillRect(hx - 1, midY - 7, 2, 14);
        }
      }

      // Playhead line
      const px = timeToX(currentPlayhead, width);
      if (px >= -2 && px <= width + 2) {
        ctx.fillStyle = isDark ? "#f8fafc" : "#0f172a";
        ctx.fillRect(px - 1, 0, 2, height);
        // Playhead top diamond/cap
        ctx.beginPath();
        ctx.moveTo(px - 5, 0);
        ctx.lineTo(px + 5, 0);
        ctx.lineTo(px, 7);
        ctx.closePath();
        ctx.fill();
      }

      ctx.restore();
    },
    [
      canvasWidth,
      waveform,
      isTrimMode,
      selectionValid,
      clampedStart,
      clampedEnd,
      hoveredHandle,
      safeDuration,
      timeToX,
      xToTime,
    ]
  );

  // Redraw whenever waveform/selection/zoom/playhead prop changes
  useEffect(() => {
    drawCanvas(livePlayheadRef.current);
  }, [drawCanvas, playheadSec]);

  // Smooth 60fps playhead animation via requestAnimationFrame without React re-renders
  useEffect(() => {
    if (!isPlaying) return;
    let rafId = 0;
    const tick = () => {
      const el = audioElRef.current;
      if (el) {
        livePlayheadRef.current = el.currentTime;
      }
      drawCanvas(livePlayheadRef.current);
      rafId = window.requestAnimationFrame(tick);
    };
    rafId = window.requestAnimationFrame(tick);
    return () => window.cancelAnimationFrame(rafId);
  }, [isPlaying, audioElRef, drawCanvas]);

  const hitTest = useCallback(
    (localX: number): DragKind => {
      const selStartX = timeToX(clampedStart, canvasWidth);
      const selEndX = timeToX(clampedEnd, canvasWidth);
      const playheadX = timeToX(livePlayheadRef.current, canvasWidth);

      if (isTrimMode) {
        if (Math.abs(localX - selStartX) <= HANDLE_HIT_PX) return "left-handle";
        if (Math.abs(localX - selEndX) <= HANDLE_HIT_PX) return "right-handle";
      }
      if (Math.abs(localX - playheadX) <= PLAYHEAD_HIT_PX) return "scrub-playhead";
      if (isTrimMode && selectionValid && localX > selStartX + HANDLE_HIT_PX && localX < selEndX - HANDLE_HIT_PX) {
        return "move-range";
      }
      return isTrimMode ? "new-selection" : "scrub-playhead";
    },
    [canvasWidth, clampedStart, clampedEnd, isTrimMode, selectionValid, timeToX]
  );

  const handlePointerDown = (e: React.PointerEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    e.preventDefault();
    const rect = canvas.getBoundingClientRect();
    const localX = Math.max(0, Math.min(rect.width, e.clientX - rect.left));
    const t = xToTime(localX, rect.width);

    const kind = hitTest(localX);
    dragKindRef.current = kind;
    dragStartClientXRef.current = e.clientX;
    dragMovedRef.current = false;
    anchorTimeRef.current = t;

    try {
      canvas.setPointerCapture(e.pointerId);
    } catch {
      // Ignore
    }

    if (kind === "move-range") {
      moveOffsetRef.current = {
        offsetSec: t - clampedStart,
        spanSec: Math.max(MIN_TRIM_SEC, clampedEnd - clampedStart),
      };
      setCursorClass("cursor-grabbing");
    } else if (kind === "left-handle" || kind === "right-handle") {
      setCursorClass("cursor-ew-resize");
    } else if (kind === "scrub-playhead") {
      livePlayheadRef.current = t;
      onSeek(roundMs(t));
      drawCanvas(t);
    }
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    const localX = Math.max(0, Math.min(rect.width, e.clientX - rect.left));
    const t = xToTime(localX, rect.width);

    setHoverInfo({ x: localX, timeSec: t });

    const active = dragKindRef.current;
    if (!active) {
      // Update hover cursor & handle feedback
      const selStartX = timeToX(clampedStart, rect.width);
      const selEndX = timeToX(clampedEnd, rect.width);
      if (isTrimMode && Math.abs(localX - selStartX) <= HANDLE_HIT_PX) {
        setCursorClass("cursor-ew-resize");
        setHoveredHandle("left");
      } else if (isTrimMode && Math.abs(localX - selEndX) <= HANDLE_HIT_PX) {
        setCursorClass("cursor-ew-resize");
        setHoveredHandle("right");
      } else if (
        isTrimMode &&
        selectionValid &&
        localX > selStartX + HANDLE_HIT_PX &&
        localX < selEndX - HANDLE_HIT_PX
      ) {
        setCursorClass("cursor-grab");
        setHoveredHandle(null);
      } else {
        setCursorClass("cursor-crosshair");
        setHoveredHandle(null);
      }
      return;
    }

    if (Math.abs(e.clientX - dragStartClientXRef.current) > 3) {
      dragMovedRef.current = true;
    }

    if (active === "left-handle") {
      const nextStart = roundMs(Math.max(0, Math.min(t, clampedEnd - MIN_TRIM_SEC)));
      onRangeChange(nextStart, clampedEnd);
      livePlayheadRef.current = nextStart;
      onSeek(nextStart);
    } else if (active === "right-handle") {
      const nextEnd = roundMs(Math.min(safeDuration, Math.max(t, clampedStart + MIN_TRIM_SEC)));
      onRangeChange(clampedStart, nextEnd);
      livePlayheadRef.current = nextEnd;
      onSeek(nextEnd);
    } else if (active === "move-range") {
      if (!dragMovedRef.current) return;
      const { offsetSec, spanSec } = moveOffsetRef.current;
      const nextStart = roundMs(Math.max(0, Math.min(safeDuration - spanSec, t - offsetSec)));
      const nextEnd = roundMs(Math.min(safeDuration, nextStart + spanSec));
      onRangeChange(nextStart, nextEnd);
    } else if (active === "new-selection") {
      if (!dragMovedRef.current) return;
      const a = anchorTimeRef.current;
      const s = roundMs(Math.min(a, t));
      const en = roundMs(Math.max(a, t));
      if (en - s >= MIN_TRIM_SEC) {
        onRangeChange(s, en);
      }
    } else if (active === "scrub-playhead") {
      livePlayheadRef.current = t;
      onSeek(roundMs(t));
      drawCanvas(t);
    }
  };

  const handlePointerUp = (e: React.PointerEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    const active = dragKindRef.current;
    dragKindRef.current = null;

    if (canvas && canvas.hasPointerCapture(e.pointerId)) {
      try {
        canvas.releasePointerCapture(e.pointerId);
      } catch {
        // Ignore
      }
    }

    // If the user clicked without dragging inside move-range or new-selection, treat as seek!
    if ((active === "move-range" || active === "new-selection") && !dragMovedRef.current && canvas) {
      const rect = canvas.getBoundingClientRect();
      const localX = Math.max(0, Math.min(rect.width, e.clientX - rect.left));
      const t = roundMs(xToTime(localX, rect.width));
      livePlayheadRef.current = t;
      onSeek(t);
      drawCanvas(t);
    }

    setCursorClass("cursor-pointer");
  };

  const handleZoomChange = (nextZoom: number) => {
    const clampedZoom = Math.max(1, Math.min(16, nextZoom));
    const center = Math.max(clampedViewStart, Math.min(viewEndSec, livePlayheadRef.current));
    const nextVisible = safeDuration / clampedZoom;
    const nextStart = Math.max(0, Math.min(safeDuration - nextVisible, center - nextVisible / 2));
    setZoom(clampedZoom);
    setViewStartSec(clampedZoom === 1 ? 0 : nextStart);
  };

  const rulerMarks = useMemo(() => {
    return [0, 0.25, 0.5, 0.75, 1].map((frac) => clampedViewStart + visibleDuration * frac);
  }, [clampedViewStart, visibleDuration]);

  return (
    <div ref={wrapperRef} className="space-y-2.5">
      {/* Top Bar: Selection Summary + Zoom & Trim Action Controls */}
      <div className="flex flex-wrap items-center justify-between gap-2 text-[11px]">
        <div className="flex flex-wrap items-center gap-2 text-[var(--text-secondary)]">
          {isTrimMode ? (
            <>
              <span className="inline-flex items-center gap-1 font-semibold text-orange-600 dark:text-orange-400">
                <Scissors className="h-3.5 w-3.5" aria-hidden="true" />
                <span>Selection</span>
              </span>
              <span className="tabular-nums text-[var(--text-primary)]">
                {formatPreciseClock(clampedStart)} – {formatPreciseClock(clampedEnd)}
              </span>
              <span className="rounded bg-orange-500/12 px-1.5 py-0.5 font-semibold tabular-nums text-orange-700 dark:text-orange-300">
                {formatPreciseClock(selectedDuration)}
              </span>
            </>
          ) : (
            <span className="font-medium text-[var(--text-muted)]">
              {isNative
                ? isLoading
                  ? "Analyzing audio waveform…"
                  : waveform
                    ? "Real audio waveform"
                    : "Audio timeline"
                : "Audio timeline (Demo)"}
            </span>
          )}
        </div>

        <div className="flex flex-wrap items-center gap-1.5">
          {isTrimMode && (
            <>
              <button
                type="button"
                disabled={!selectionValid}
                onClick={onPlaySelection}
                className="inline-flex h-6 cursor-pointer items-center gap-1 rounded-md border border-orange-500/35 bg-orange-500/12 px-2 text-[11px] font-semibold text-orange-700 transition-colors hover:bg-orange-500/20 disabled:cursor-not-allowed disabled:opacity-45 dark:text-orange-300"
              >
                <Play className="h-3 w-3 fill-current" aria-hidden="true" />
                <span>Play selection</span>
              </button>
              <button
                type="button"
                onClick={onToggleLoopSelection}
                aria-pressed={loopSelection}
                className={`inline-flex h-6 cursor-pointer items-center gap-1 rounded-md border px-2 text-[11px] font-medium transition-colors ${
                  loopSelection
                    ? "border-orange-500 bg-orange-500 text-white"
                    : "border-[var(--border-subtle)] bg-[var(--bg-surface)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                }`}
              >
                <Repeat className="h-3 w-3" aria-hidden="true" />
                <span>Loop</span>
              </button>
              <button
                type="button"
                onClick={onResetSelection}
                className="inline-flex h-6 cursor-pointer items-center gap-1 rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-2 text-[11px] font-medium text-[var(--text-secondary)] transition-colors hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
              >
                <RotateCcw className="h-3 w-3" aria-hidden="true" />
                <span>Reset</span>
              </button>
            </>
          )}

          {/* Zoom Controls */}
          <div className="ml-1 flex items-center gap-0.5 rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-0.5">
            <button
              type="button"
              disabled={zoom <= 1}
              onClick={() => handleZoomChange(zoom / 2)}
              aria-label="Zoom out waveform"
              className="inline-flex h-5 w-5 cursor-pointer items-center justify-center rounded text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)] disabled:cursor-not-allowed disabled:opacity-35"
            >
              <ZoomOut className="h-3 w-3" aria-hidden="true" />
            </button>
            <button
              type="button"
              onClick={() => handleZoomChange(1)}
              aria-label="Reset waveform zoom"
              className="cursor-pointer px-1.5 text-[10px] font-semibold tabular-nums text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
            >
              {zoom}x
            </button>
            <button
              type="button"
              disabled={zoom >= 16}
              onClick={() => handleZoomChange(zoom * 2)}
              aria-label="Zoom in waveform"
              className="inline-flex h-5 w-5 cursor-pointer items-center justify-center rounded text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)] disabled:cursor-not-allowed disabled:opacity-35"
            >
              <ZoomIn className="h-3 w-3" aria-hidden="true" />
            </button>
          </div>
        </div>
      </div>

      {/* Time Ruler */}
      <div className="flex items-center justify-between text-[11px] tabular-nums text-[var(--text-muted)]">
        {rulerMarks.map((t, idx) => (
          <span key={idx}>{formatPreciseClock(t, zoom > 2)}</span>
        ))}
      </div>

      {/* HTML5 Canvas Real Waveform Surface */}
      <div className="relative overflow-hidden rounded-[14px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)]">
        <canvas
          ref={canvasRef}
          role="slider"
          tabIndex={0}
          aria-label="Interactive audio waveform editor"
          aria-valuemin={0}
          aria-valuemax={Math.round(safeDuration)}
          aria-valuenow={Math.round(playheadSec)}
          onKeyDown={(e) => {
            const step = e.shiftKey ? 0.1 : 1;
            if (e.key === "ArrowLeft") {
              e.preventDefault();
              onSeek(roundMs(Math.max(0, livePlayheadRef.current - step)));
            } else if (e.key === "ArrowRight") {
              e.preventDefault();
              onSeek(roundMs(Math.min(safeDuration, livePlayheadRef.current + step)));
            }
          }}
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={handlePointerUp}
          onPointerCancel={handlePointerUp}
          onPointerLeave={() => {
            if (!dragKindRef.current) {
              setHoverInfo(null);
              setHoveredHandle(null);
            }
          }}
          className={`block h-[148px] w-full select-none touch-none ${cursorClass}`}
        />

        {/* Loading / Demo / Fallback Status Pill */}
        {(isLoading || !waveform) && (
          <span className="pointer-events-none absolute left-3 top-2 rounded bg-[var(--bg-surface)]/90 px-2 py-0.5 text-[10px] font-medium text-[var(--text-muted)]">
            {isLoading
              ? "Decoding waveform…"
              : !isNative
                ? "Waveform requires native FFmpeg (Demo mode)"
                : fallbackReason
                  ? "Waveform unavailable — timeline active"
                  : "Timeline"}
          </span>
        )}

        {/* Live Hover / Drag Timestamp Tooltip */}
        {hoverInfo && (
          <div
            aria-hidden="true"
            className="pointer-events-none absolute top-2 z-20 -translate-x-1/2 rounded bg-black/85 px-1.5 py-0.5 text-[10px] font-semibold tabular-nums text-white shadow"
            style={{
              left: `${Math.max(28, Math.min(canvasWidth - 28, hoverInfo.x))}px`,
            }}
          >
            {formatPreciseClock(hoverInfo.timeSec, true)}
          </div>
        )}
      </div>

      {/* Horizontal Pan Scrollbar when zoomed in (> 1x) */}
      {zoom > 1 && (
        <div className="flex items-center gap-2 text-[11px] text-[var(--text-muted)]">
          <span>Pan</span>
          <input
            type="range"
            aria-label="Pan zoomed waveform"
            min={0}
            max={Math.max(0.01, maxViewStart)}
            step={0.05}
            value={clampedViewStart}
            onChange={(e) => setViewStartSec(Number(e.target.value))}
            className="h-1.5 flex-1 cursor-pointer accent-orange-500"
          />
        </div>
      )}
    </div>
  );
}
