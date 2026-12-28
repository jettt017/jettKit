import { useEffect, useRef, useState } from "react";
import {
  AlertTriangle,
  ArrowDown,
  ArrowUp,
  AudioLines,
  CheckCircle2,
  ChevronDown,
  ChevronUp,
  Combine,
  Film,
  FolderOpen,
  GripVertical,
  Layers,
  Leaf,
  Maximize2,
  Monitor,
  Pause,
  Play,
  Plus,
  RefreshCw,
  RotateCcw,
  RotateCw,
  Scissors,
  SkipBack,
  SkipForward,
  Sparkles,
  Target,
  Trash2,
  Upload,
  Volume2,
  VolumeX,
  X,
} from "lucide-react";
import videoGlassIcon from "../../assets/icons/video-glass.webp";
import { GlassSelect } from "../../components/GlassSelect";
import { VideoFilmstripTimeline } from "./VideoFilmstripTimeline";
import { formatBytes, getJettKitService } from "../../services";
import { resolveMediaUrl } from "../../services/mediaUrl";
import type {
  InspectedInput,
  VideoJobOptions,
  VideoMergeCompatibility,
} from "../../services/types";

interface VideoStudioViewProps {
  activeInput: InspectedInput | null;
  defaultOutputDir: string;
  onSelectInput: (input: InspectedInput | null) => void;
  onEnqueueVideoDemo: (input: InspectedInput, options: VideoJobOptions) => void;
}

function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return true;
  if (target.isContentEditable) return true;
  return Boolean(target.closest("[contenteditable='true']"));
}

function formatTime(sec: number): string {
  const clamped = Math.max(0, Math.floor(sec));
  const m = Math.floor(clamped / 60);
  const s = clamped % 60;
  return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

export function VideoStudioView({
  activeInput,
  defaultOutputDir,
  onSelectInput,
  onEnqueueVideoDemo,
}: VideoStudioViewProps) {
  const service = getJettKitService();
  const isNative = service.mode === "native";
  const fileRef = useRef<HTMLInputElement>(null);
  const mergeFileRef = useRef<HTMLInputElement>(null);
  const videoElRef = useRef<HTMLVideoElement>(null);

  const [objectUrl, setObjectUrl] = useState<string | null>(null);
  const [isDragging, setIsDragging] = useState(false);
  const [mode, setMode] = useState<VideoJobOptions["mode"]>("compress");
  const [targetMb, setTargetMb] = useState(50);
  const [codec, setCodec] = useState<VideoJobOptions["codec"]>("h264_aac");
  const [resolution, setResolution] = useState<"original" | "1080p" | "720p">("original");
  const [preset, setPreset] = useState<"balanced" | "high" | "fast">("balanced");
  const [audioBitrateKbps, setAudioBitrateKbps] = useState(192);
  const [outputDir, setOutputDir] = useState(defaultOutputDir);
  const [advancedOpen, setAdvancedOpen] = useState(false);
  const [validationError, setValidationError] = useState<string | null>(null);

  // Merge state
  const [mergeClips, setMergeClips] = useState<InspectedInput[]>([]);
  const [mergeStrategy, setMergeStrategy] = useState<"auto" | "stream_copy" | "reencode">("auto");
  const [mergeCompat, setMergeCompat] = useState<VideoMergeCompatibility | null>(null);
  const [checkingCompat, setCheckingCompat] = useState(false);
  const [dragIndex, setDragIndex] = useState<number | null>(null);

  // Playback & timeline state
  const durationSec = activeInput?.durationSec ?? 156;
  const [currentTime, setCurrentTime] = useState(0);
  const [isPlaying, setIsPlaying] = useState(false);
  const [isMuted, setIsMuted] = useState(false);
  const [trimStart, setTrimStart] = useState(0);
  const [trimEnd, setTrimEnd] = useState(durationSec);
  const [videoLoadError, setVideoLoadError] = useState(false);
  const previewRangeActiveRef = useRef(false);
  const mediaSrc = resolveMediaUrl(activeInput?.path, objectUrl);

  useEffect(() => {
    setVideoLoadError(false);
    setIsPlaying(false);
    setCurrentTime(0);
    if (videoElRef.current) {
      videoElRef.current.pause();
      videoElRef.current.currentTime = 0;
    }
  }, [activeInput?.id, mediaSrc]);

  // Only release the <video> element on full unmount so replacing mediaSrc never strips the new src.
  useEffect(() => {
    return () => {
      const el = videoElRef.current;
      if (el) {
        el.pause();
        el.removeAttribute("src");
        el.load();
      }
    };
  }, []);

  // Keyboard shortcuts: Space (Play/Pause), ArrowLeft/ArrowRight (±5s)
  useEffect(() => {
    if (!activeInput || mode === "merge") return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey || e.altKey) return;
      if (isEditableTarget(e.target)) return;

      if (e.code === "Space") {
        e.preventDefault();
        if (videoElRef.current && mediaSrc && !videoLoadError) {
          if (videoElRef.current.paused) {
            void videoElRef.current
              .play()
              .then(() => setIsPlaying(true))
              .catch(() => setIsPlaying(false));
          } else {
            videoElRef.current.pause();
            setIsPlaying(false);
          }
        } else if (!isNative) {
          setIsPlaying((p) => !p);
        }
      } else if (e.key === "ArrowLeft") {
        e.preventDefault();
        const cur = videoElRef.current && mediaSrc ? videoElRef.current.currentTime : currentTime;
        const next = Math.max(0, cur - 5);
        setCurrentTime(next);
        if (videoElRef.current && mediaSrc) {
          videoElRef.current.currentTime = next;
        }
      } else if (e.key === "ArrowRight") {
        e.preventDefault();
        const cur = videoElRef.current && mediaSrc ? videoElRef.current.currentTime : currentTime;
        const next = Math.min(durationSec, cur + 5);
        setCurrentTime(next);
        if (videoElRef.current && mediaSrc) {
          videoElRef.current.currentTime = next;
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [activeInput, mode, mediaSrc, videoLoadError, isNative, currentTime, durationSec]);

  useEffect(() => {
    setCurrentTime(0);
    setIsPlaying(false);
    setTrimStart(0);
    setTrimEnd(activeInput?.durationSec ?? 156);
    setValidationError(null);
    if (activeInput) {
      setMergeClips((prev) => {
        if (prev.length === 0) return [activeInput];
        if (prev.some((c) => c.path === activeInput.path)) return prev;
        return [activeInput, ...prev.slice(1)];
      });
    } else {
      setMergeClips([]);
      setMergeCompat(null);
    }
  }, [activeInput?.id, activeInput?.durationSec, activeInput]);

  useEffect(() => {
    if (mode !== "merge" || mergeClips.length < 2 || !service.checkMergeCompatibility) {
      setMergeCompat(null);
      return;
    }
    let cancelled = false;
    setCheckingCompat(true);
    void service
      .checkMergeCompatibility(mergeClips.map((c) => c.path))
      .then((res) => {
        if (!cancelled) {
          setMergeCompat(res);
          setValidationError(null);
        }
      })
      .catch((err) => {
        if (!cancelled) {
          setMergeCompat(null);
          setValidationError(
            err instanceof Error ? err.message : "Failed to check clip compatibility."
          );
        }
      })
      .finally(() => {
        if (!cancelled) setCheckingCompat(false);
      });
    return () => {
      cancelled = true;
    };
  }, [mode, mergeClips, service]);

  useEffect(() => {
    return () => {
      if (objectUrl) URL.revokeObjectURL(objectUrl);
    };
  }, [objectUrl]);

  // Smooth playhead synchronization with <video> playback via requestAnimationFrame
  useEffect(() => {
    if (!isPlaying || !mediaSrc) return;
    let rafId = 0;
    const tick = () => {
      const el = videoElRef.current;
      if (el) {
        const cur = el.currentTime;
        if (previewRangeActiveRef.current && cur >= trimEnd) {
          el.pause();
          el.currentTime = trimEnd;
          previewRangeActiveRef.current = false;
          setCurrentTime(trimEnd);
          setIsPlaying(false);
          return;
        }
        setCurrentTime(cur);
      }
      rafId = window.requestAnimationFrame(tick);
    };
    rafId = window.requestAnimationFrame(tick);
    return () => window.cancelAnimationFrame(rafId);
  }, [isPlaying, mediaSrc, trimEnd]);

  // Simulated playback timer when using demo sample (no real video element src)
  useEffect(() => {
    if (!isPlaying || mediaSrc) return;
    const id = window.setInterval(() => {
      setCurrentTime((prev) => {
        const stopAt = previewRangeActiveRef.current ? trimEnd : durationSec;
        if (prev + 1 >= stopAt) {
          previewRangeActiveRef.current = false;
          setIsPlaying(false);
          return mode === "trim" ? trimStart : 0;
        }
        return prev + 1;
      });
    }, 1000);
    return () => window.clearInterval(id);
  }, [isPlaying, mediaSrc, durationSec, mode, trimStart, trimEnd]);

  const handleBrowseNativeOrFile = async () => {
    if (isNative && service.pickVideoFile && service.inspectPath) {
      try {
        const selectedPath = await service.pickVideoFile();
        if (!selectedPath) return;
        const inspected = await service.inspectPath(selectedPath);
        if (inspected.kind !== "video") {
          setValidationError(
            `Unsupported file "${inspected.name}". Please select an MP4, MOV, MKV, or WebM video.`
          );
          return;
        }
        if (objectUrl) {
          URL.revokeObjectURL(objectUrl);
          setObjectUrl(null);
        }
        onSelectInput(inspected);
        setValidationError(null);
      } catch (err) {
        setValidationError(
          err instanceof Error ? err.message : "Failed to inspect selected video."
        );
      }
      return;
    }
    fileRef.current?.click();
  };

  const handleBrowseOutputFolder = async () => {
    if (!isNative || !service.pickOutputFolder) return;
    try {
      const picked = await service.pickOutputFolder(outputDir);
      if (picked) setOutputDir(picked);
    } catch {
      // Ignore cancelled folder dialog
    }
  };

  const handleFilePicked = async (file: File) => {
    const inspected = await service.inspectFile(file);
    if (inspected.kind !== "video") {
      setValidationError(
        `Unsupported file "${file.name}". Please select an MP4, MOV, MKV, or WebM video.`
      );
      return;
    }
    if (objectUrl) URL.revokeObjectURL(objectUrl);
    const nextUrl = URL.createObjectURL(file);
    setObjectUrl(nextUrl);
    onSelectInput(inspected);
    setValidationError(null);
  };

  const handleLoadSample = () => {
    if (objectUrl) {
      URL.revokeObjectURL(objectUrl);
      setObjectUrl(null);
    }
    const sample = service.createDemoInput("video");
    onSelectInput(sample);
    setCurrentTime(58);
    setValidationError(null);
  };

  const handleRemove = () => {
    if (objectUrl) {
      URL.revokeObjectURL(objectUrl);
      setObjectUrl(null);
    }
    setIsPlaying(false);
    setCurrentTime(0);
    onSelectInput(null);
    setValidationError(null);
  };

  const seekTo = (nextSec: number) => {
    const clamped = Math.max(0, Math.min(durationSec, nextSec));
    setCurrentTime(clamped);
    if (videoElRef.current && mediaSrc) {
      videoElRef.current.currentTime = clamped;
    }
  };

  const togglePlay = () => {
    previewRangeActiveRef.current = false;
    if (videoElRef.current && mediaSrc) {
      if (isPlaying) {
        videoElRef.current.pause();
        setIsPlaying(false);
      } else {
        void videoElRef.current
          .play()
          .then(() => setIsPlaying(true))
          .catch(() => setIsPlaying(false));
      }
    } else {
      setIsPlaying((p) => !p);
    }
  };

  const handleTrimRangeChange = (nextStart: number, nextEnd: number) => {
    const safeDur = Math.max(0.1, durationSec);
    const clampedS = Math.max(0, Math.min(nextStart, safeDur));
    const clampedE = Math.max(clampedS, Math.min(nextEnd, safeDur));
    setTrimStart(clampedS);
    setTrimEnd(clampedE);
  };

  const handlePreviewSelection = () => {
    if (!trimValid) return;
    previewRangeActiveRef.current = true;
    seekTo(trimStart);
    if (videoElRef.current && mediaSrc) {
      void videoElRef.current
        .play()
        .then(() => setIsPlaying(true))
        .catch(() => {
          previewRangeActiveRef.current = false;
          setIsPlaying(false);
        });
    } else {
      setIsPlaying(true);
    }
  };

  const handleResetSelection = () => {
    previewRangeActiveRef.current = false;
    setTrimStart(0);
    setTrimEnd(durationSec);
    seekTo(0);
  };

  const effectiveAudioKbps = activeInput?.hasAudio === false ? 0 : audioBitrateKbps;
  const calc = service.calculateVideoBitrateKbps(
    targetMb,
    durationSec,
    effectiveAudioKbps
  );

  const sourceMb = activeInput ? activeInput.sizeBytes / 1_000_000 : 0;
  const savingsPct =
    activeInput && calc.feasible && sourceMb > 0
      ? Math.max(0, Math.round(((sourceMb - targetMb) / sourceMb) * 1000) / 10)
      : null;

  const trimValid = trimStart >= 0 && trimStart < trimEnd && trimEnd <= durationSec;

  const handleAddMergeVideos = async () => {
    if (isNative && service.pickVideoFiles && service.inspectPath) {
      try {
        const selectedPaths = await service.pickVideoFiles();
        if (selectedPaths.length === 0) return;
        const inspectedList: InspectedInput[] = [];
        for (const p of selectedPaths) {
          const info = await service.inspectPath(p);
          if (info.kind === "video") {
            inspectedList.push(info);
          }
        }
        if (inspectedList.length === 0) {
          setValidationError("No valid video files were selected.");
          return;
        }
        setMergeClips((prev) => [...prev, ...inspectedList]);
        setValidationError(null);
      } catch (err) {
        setValidationError(
          err instanceof Error ? err.message : "Failed to inspect selected videos."
        );
      }
      return;
    }
    mergeFileRef.current?.click();
  };

  const handleMergeFilesPicked = async (files: FileList) => {
    const inspectedList: InspectedInput[] = [];
    for (const f of Array.from(files)) {
      const info = await service.inspectFile(f);
      if (info.kind === "video") {
        inspectedList.push(info);
      }
    }
    if (inspectedList.length > 0) {
      setMergeClips((prev) => [...prev, ...inspectedList]);
      setValidationError(null);
    }
  };

  const handleReorderMergeClip = (fromIdx: number, toIdx: number) => {
    if (fromIdx === toIdx || toIdx < 0 || toIdx >= mergeClips.length) return;
    setMergeClips((prev) => {
      const next = [...prev];
      const [moved] = next.splice(fromIdx, 1);
      if (moved) next.splice(toIdx, 0, moved);
      return next;
    });
  };

  const handleRemoveMergeClip = (idx: number) => {
    setMergeClips((prev) => prev.filter((_, i) => i !== idx));
  };

  const handleSubmit = () => {
    if (!activeInput) return;
    if (!outputDir.trim()) {
      setValidationError("Output folder cannot be empty.");
      return;
    }
    if (mode === "compress" && !calc.feasible) {
      setValidationError(calc.warning ?? "Target size is not feasible for this video.");
      return;
    }
    if (mode === "trim" && !trimValid) {
      setValidationError("Trim start time must be less than end time.");
      return;
    }
    if (mode === "merge") {
      if (mergeClips.length < 2) {
        setValidationError("Add at least 2 video clips to merge.");
        return;
      }
      if (mergeStrategy === "stream_copy" && mergeCompat && !mergeCompat.compatible) {
        setValidationError(
          "Selected clips are not compatible for Stream Copy. Switch to Auto or Re-encode."
        );
        return;
      }
    }
    if (mode === "extract_audio" && activeInput.hasAudio === false) {
      setValidationError("This video does not contain an audio track to extract.");
      return;
    }
    setValidationError(null);
    const primaryInput = mode === "merge" && mergeClips[0] ? mergeClips[0] : activeInput;
    onEnqueueVideoDemo(primaryInput, {
      mode,
      targetMb,
      codec,
      resolution,
      preset,
      audioBitrateKbps,
      trimStartSec: mode === "trim" ? trimStart : undefined,
      trimEndSec: mode === "trim" ? trimEnd : undefined,
      mergePaths: mode === "merge" ? mergeClips.map((c) => c.path) : undefined,
      mergeStrategy: mode === "merge" ? mergeStrategy : undefined,
      outputDir,
    });
  };

  const actionLabel =
    mode === "compress"
      ? "Compress video"
      : mode === "convert"
        ? "Convert video"
        : mode === "trim"
          ? "Trim video"
          : mode === "merge"
            ? `Merge ${mergeClips.length} videos`
            : "Extract audio";

  return (
    <div className="space-y-4">
      <input
        ref={fileRef}
        type="file"
        accept="video/*,.mp4,.mov,.mkv,.webm"
        className="hidden"
        onChange={(e) => {
          const f = e.target.files?.[0];
          if (f) void handleFilePicked(f);
          e.target.value = "";
        }}
      />
      <input
        ref={mergeFileRef}
        type="file"
        multiple
        accept="video/*,.mp4,.mov,.mkv,.webm"
        className="hidden"
        onChange={(e) => {
          if (e.target.files && e.target.files.length > 0) {
            void handleMergeFilesPicked(e.target.files);
          }
          e.target.value = "";
        }}
      />

      {/* Empty State */}
      {!activeInput ? (
        <section
          onDragOver={(e) => {
            e.preventDefault();
            setIsDragging(true);
          }}
          onDragLeave={() => setIsDragging(false)}
          onDrop={(e) => {
            e.preventDefault();
            setIsDragging(false);
            const f = e.dataTransfer.files?.[0];
            if (f) void handleFilePicked(f);
          }}
          className={`studio-banner-video flex min-h-[340px] flex-col items-center justify-center rounded-[24px] p-8 text-center transition-all ${
            isDragging ? "ring-2 ring-violet-500 ring-offset-2 ring-offset-[var(--bg-canvas)]" : ""
          }`}
        >
          <img
            src={videoGlassIcon}
            alt=""
            aria-hidden="true"
            className="h-24 w-24 select-none object-contain drop-shadow-[0_12px_20px_rgba(124,58,237,0.18)]"
          />
          <h2 className="mt-4 text-[24px] font-bold tracking-tight text-[var(--text-primary)]">
            Drop a video to get started
          </h2>
          <p className="mt-1.5 max-w-md text-[14px] text-[var(--text-secondary)]">
            Compress to target MB, convert codecs, trim clips, or extract audio locally. Supports MP4, MOV, MKV, and WebM.
          </p>

          {validationError && (
            <div
              role="alert"
              className="mt-4 flex items-center gap-2 rounded-[12px] border border-rose-500/30 bg-rose-500/10 px-4 py-2.5 text-[13px] text-rose-700 dark:text-rose-200"
            >
              <AlertTriangle className="h-4 w-4 shrink-0" aria-hidden="true" />
              <span>{validationError}</span>
            </div>
          )}

          <div className="mt-6 flex flex-wrap justify-center gap-3">
            <button
              type="button"
              onClick={() => void handleBrowseNativeOrFile()}
              className="inline-flex h-11 cursor-pointer items-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-5 text-[14px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90"
            >
              <Upload className="h-4 w-4" aria-hidden="true" />
              <span>Browse files</span>
            </button>
            {!isNative && (
              <button
                type="button"
                onClick={handleLoadSample}
                className="inline-flex h-11 cursor-pointer items-center gap-2 rounded-[12px] border border-[var(--border-strong)] bg-[var(--bg-surface)] px-5 text-[14px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)]"
              >
                <Sparkles className="h-4 w-4 text-violet-500" aria-hidden="true" />
                <span>Load sample video (Demo)</span>
              </button>
            )}
          </div>
        </section>
      ) : (
        <>
          {/* 1. File Summary Banner */}
          <section className="studio-banner-video flex flex-wrap items-center justify-between gap-4 rounded-[20px] px-5 py-4">
            <div className="flex min-w-0 items-center gap-4">
              <img
                src={videoGlassIcon}
                alt=""
                aria-hidden="true"
                className="h-14 w-14 shrink-0 select-none object-contain"
              />
              <div className="min-w-0">
                <h2
                  className="truncate text-[20px] font-bold tracking-tight text-[var(--text-primary)]"
                  title={activeInput.name}
                >
                  {activeInput.name}
                </h2>
                <p className="mt-0.5 text-[13px] text-[var(--text-secondary)]">
                  {formatBytes(activeInput.sizeBytes)} ·{" "}
                  {activeInput.videoCodec?.toUpperCase() ??
                    activeInput.name.split(".").pop()?.toUpperCase() ??
                    "MP4"}{" "}
                  · {activeInput.width ?? 1920} × {activeInput.height ?? 1080} ·{" "}
                  {formatTime(durationSec)}
                  {activeInput.hasAudio === false ? " · No audio" : ""}
                </p>
              </div>
            </div>

            <div className="flex shrink-0 items-center gap-2">
              <button
                type="button"
                onClick={() => void handleBrowseNativeOrFile()}
                className="inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-surface)]/90 px-3.5 text-[13px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-surface)]"
              >
                <RefreshCw className="h-3.5 w-3.5" aria-hidden="true" />
                <span>Replace</span>
              </button>
              <button
                type="button"
                onClick={handleRemove}
                aria-label="Remove video"
                className="inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-surface)]/90 px-3 text-[13px] font-medium text-[var(--text-secondary)] transition-colors hover:bg-rose-500/10 hover:text-rose-600 dark:hover:text-rose-300"
              >
                <Trash2 className="h-3.5 w-3.5" aria-hidden="true" />
                <span>Remove</span>
              </button>
            </div>
          </section>

          {/* 2. Operation Tabs */}
          <div
            role="tablist"
            aria-label="Video operations"
            className="studio-card grid grid-cols-2 gap-1.5 rounded-[16px] p-1.5 sm:grid-cols-5"
          >
            {(
              [
                ["compress", "Compress", Layers],
                ["convert", "Convert", RefreshCw],
                ["trim", "Trim", Scissors],
                ["merge", "Merge", Combine],
                ["extract_audio", "Extract audio", AudioLines],
              ] as const
            ).map(([id, label, Icon]) => {
              const active = mode === id;
              return (
                <button
                  key={id}
                  role="tab"
                  type="button"
                  aria-selected={active}
                  onClick={() => setMode(id)}
                  className={`inline-flex h-10 cursor-pointer items-center justify-center gap-2 rounded-[11px] px-3 text-[14px] transition-colors ${
                    active
                      ? "bg-[var(--accent-primary)] font-semibold text-[var(--accent-primary-fg)]"
                      : "font-medium text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                  }`}
                >
                  <Icon className="h-4 w-4 shrink-0" aria-hidden="true" />
                  <span>{label}</span>
                </button>
              );
            })}
          </div>

          {/* 3. Main Workspace: Flexible Preview + 360px Output Panel */}
          <div className="grid grid-cols-1 gap-4 min-[880px]:grid-cols-[minmax(0,1fr)_360px]">
            {/* Left: Merge Clip Queue OR 16:9 Player + Controls + Timeline */}
            {mode === "merge" ? (
              <div className="studio-card flex flex-col gap-4 rounded-[20px] p-5">
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <div>
                    <h3 className="text-[16px] font-semibold text-[var(--text-primary)]">
                      Clip sequence ({mergeClips.length})
                    </h3>
                    <p className="text-[12px] text-[var(--text-secondary)]">
                      Drag clips or use arrows to set the merge order.
                    </p>
                  </div>
                  <button
                    type="button"
                    onClick={() => void handleAddMergeVideos()}
                    className="inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-[10px] bg-[var(--accent-primary)] px-3.5 text-[13px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90"
                  >
                    <Plus className="h-4 w-4" aria-hidden="true" />
                    <span>Add videos</span>
                  </button>
                </div>

                {/* Compatibility Banner */}
                {mergeClips.length >= 2 && (
                  <div
                    className={`rounded-[12px] border px-3.5 py-2.5 text-[12px] ${
                      checkingCompat
                        ? "border-[var(--border-subtle)] bg-[var(--bg-canvas)] text-[var(--text-secondary)]"
                        : mergeCompat?.compatible
                          ? "border-emerald-500/30 bg-emerald-500/10 text-emerald-800 dark:text-emerald-200"
                          : "border-amber-500/35 bg-amber-500/10 text-amber-900 dark:text-amber-200"
                    }`}
                  >
                    {checkingCompat ? (
                      <span>Inspecting clip compatibility via FFprobe...</span>
                    ) : mergeCompat?.compatible ? (
                      <div className="flex items-center gap-2">
                        <CheckCircle2 className="h-4 w-4 shrink-0" aria-hidden="true" />
                        <span>
                          All clips match codec, resolution, FPS, and audio. Fast{" "}
                          <strong>Stream Copy</strong> is available.
                        </span>
                      </div>
                    ) : mergeCompat ? (
                      <div className="space-y-1">
                        <div className="flex items-center gap-2 font-semibold">
                          <AlertTriangle className="h-4 w-4 shrink-0" aria-hidden="true" />
                          <span>Re-encode recommended for clean A/V sync</span>
                        </div>
                        <ul className="list-disc pl-5 text-[11px] opacity-90">
                          {mergeCompat.reasons.map((reason) => (
                            <li key={reason}>{reason}</li>
                          ))}
                        </ul>
                      </div>
                    ) : null}
                  </div>
                )}

                {/* Draggable Clip List */}
                <div className="space-y-2">
                  {mergeClips.map((clip, idx) => (
                    <div
                      key={`${clip.id}-${idx}`}
                      draggable
                      onDragStart={() => setDragIndex(idx)}
                      onDragOver={(e) => e.preventDefault()}
                      onDrop={() => {
                        if (dragIndex !== null) {
                          handleReorderMergeClip(dragIndex, idx);
                        }
                        setDragIndex(null);
                      }}
                      onDragEnd={() => setDragIndex(null)}
                      className={`flex items-center justify-between gap-3 rounded-[12px] border border-[var(--border-subtle)] bg-[var(--bg-surface)]/80 px-3 py-2.5 transition-colors ${
                        dragIndex === idx ? "opacity-50 ring-2 ring-violet-500" : ""
                      }`}
                    >
                      <div className="flex min-w-0 items-center gap-2.5">
                        <GripVertical
                          className="h-4 w-4 shrink-0 cursor-grab text-[var(--text-muted)]"
                          aria-hidden="true"
                        />
                        <span className="inline-flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-violet-500/15 text-[12px] font-bold text-violet-700 dark:text-violet-300">
                          {idx + 1}
                        </span>
                        <div className="min-w-0">
                          <p
                            className="truncate text-[13px] font-semibold text-[var(--text-primary)]"
                            title={clip.name}
                          >
                            {clip.name}
                          </p>
                          <p className="text-[11px] text-[var(--text-secondary)]">
                            {formatBytes(clip.sizeBytes)} ·{" "}
                            {clip.videoCodec?.toUpperCase() ?? "VIDEO"} ·{" "}
                            {clip.width ?? "?"}×{clip.height ?? "?"} ·{" "}
                            {clip.fps ? `${Math.round(clip.fps)} fps` : "? fps"} ·{" "}
                            {formatTime(clip.durationSec ?? 0)}
                            {clip.hasAudio === false ? " · Silent" : ""}
                          </p>
                        </div>
                      </div>
                      <div className="flex shrink-0 items-center gap-1">
                        <button
                          type="button"
                          disabled={idx === 0}
                          onClick={() => handleReorderMergeClip(idx, idx - 1)}
                          aria-label={`Move ${clip.name} up`}
                          className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] disabled:opacity-30"
                        >
                          <ArrowUp className="h-3.5 w-3.5" aria-hidden="true" />
                        </button>
                        <button
                          type="button"
                          disabled={idx === mergeClips.length - 1}
                          onClick={() => handleReorderMergeClip(idx, idx + 1)}
                          aria-label={`Move ${clip.name} down`}
                          className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] disabled:opacity-30"
                        >
                          <ArrowDown className="h-3.5 w-3.5" aria-hidden="true" />
                        </button>
                        <button
                          type="button"
                          onClick={() => handleRemoveMergeClip(idx)}
                          aria-label={`Remove ${clip.name}`}
                          className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md text-[var(--text-secondary)] hover:bg-rose-500/10 hover:text-rose-600"
                        >
                          <X className="h-3.5 w-3.5" aria-hidden="true" />
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              </div>
            ) : (
            <div className="space-y-3">
              {/* 16:9 Video Viewport */}
              <div className="relative aspect-video w-full overflow-hidden rounded-[20px] border border-[var(--border-subtle)] bg-[#0f1118]">
                {mediaSrc && !videoLoadError ? (
                  <video
                    key={mediaSrc}
                    ref={videoElRef}
                    src={mediaSrc}
                    muted={isMuted}
                    preload="metadata"
                    onDoubleClick={() => {
                      if (document.fullscreenElement) {
                        void document.exitFullscreen?.();
                      } else {
                        void videoElRef.current?.requestFullscreen?.();
                      }
                    }}
                    onLoadedMetadata={(e) => {
                      setVideoLoadError(false);
                      setCurrentTime(e.currentTarget.currentTime || 0);
                    }}
                    onCanPlay={() => setVideoLoadError(false)}
                    onTimeUpdate={(e) => setCurrentTime(e.currentTarget.currentTime)}
                    onPlay={() => setIsPlaying(true)}
                    onPause={() => setIsPlaying(false)}
                    onEnded={() => setIsPlaying(false)}
                    onError={() => {
                      setIsPlaying(false);
                      setVideoLoadError(true);
                    }}
                    className="h-full w-full cursor-pointer object-contain"
                  />
                ) : (
                  <div className="flex h-full w-full flex-col items-center justify-center bg-gradient-to-br from-[#231942] via-[#3b2f63] to-[#6b4c7a] p-6 text-center text-white">
                    <div className="flex h-14 w-14 items-center justify-center rounded-full bg-white/15 backdrop-blur-xs">
                      <Film className="h-6 w-6" aria-hidden="true" />
                    </div>
                    <p className="mt-3 text-[15px] font-semibold">
                      {activeInput.name}
                    </p>
                    <p className="mt-1 max-w-md text-[13px] text-white/80">
                      {videoLoadError
                        ? "Preview codec is not supported by the built-in player. You can still compress, convert, trim, or extract audio with FFmpeg."
                        : isNative
                          ? `${isPlaying ? "Playing" : "Paused"} at ${formatTime(currentTime)}`
                          : `Demo preview · ${isPlaying ? "Playing" : "Paused"} at ${formatTime(currentTime)}`}
                    </p>
                  </div>
                )}

                {/* Bottom overlay */}
                <div className="pointer-events-none absolute inset-x-0 bottom-0 flex items-center justify-between bg-gradient-to-t from-black/70 to-transparent px-4 py-3 text-[12px] font-medium text-white">
                  <span>
                    {formatTime(currentTime)} / {formatTime(durationSec)}
                  </span>
                  <div className="pointer-events-auto flex items-center gap-2">
                    <span className="rounded border border-white/30 px-1.5 py-0.5 text-[11px]">
                      {(() => {
                        const w = activeInput.width ?? 0;
                        const h = activeInput.height ?? 0;
                        if (w <= 0 || h <= 0) return "Auto";
                        const ratio = w / h;
                        const known: Array<[number, string]> = [
                          [16 / 9, "16:9"],
                          [9 / 16, "9:16"],
                          [4 / 3, "4:3"],
                          [3 / 4, "3:4"],
                          [1, "1:1"],
                          [21 / 9, "21:9"],
                          [4 / 5, "4:5"],
                        ];
                        for (const [target, label] of known) {
                          if (Math.abs(ratio - target) < 0.03) return label;
                        }
                        const gcd = (a: number, b: number): number => (b === 0 ? a : gcd(b, a % b));
                        const g = gcd(w, h);
                        return `${Math.round(w / g)}:${Math.round(h / g)}`;
                      })()}
                    </span>
                    <button
                      type="button"
                      onClick={() => setIsMuted((m) => !m)}
                      aria-label={isMuted ? "Unmute" : "Mute"}
                      className="cursor-pointer rounded p-1 hover:bg-white/15"
                    >
                      {isMuted ? (
                        <VolumeX className="h-4 w-4" aria-hidden="true" />
                      ) : (
                        <Volume2 className="h-4 w-4" aria-hidden="true" />
                      )}
                    </button>
                    <button
                      type="button"
                      onClick={() => videoElRef.current?.requestFullscreen?.()}
                      aria-label="Fullscreen"
                      className="cursor-pointer rounded p-1 hover:bg-white/15"
                    >
                      <Maximize2 className="h-4 w-4" aria-hidden="true" />
                    </button>
                  </div>
                </div>
              </div>

              {/* Playback Transport Bar */}
              <div className="studio-card flex items-center gap-3 rounded-[16px] px-4 py-3">
                <div className="flex items-center gap-1">
                  <button
                    type="button"
                    onClick={() => seekTo(0)}
                    aria-label="Jump to start"
                    className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                  >
                    <SkipBack className="h-4 w-4" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    onClick={() => seekTo(currentTime - 10)}
                    aria-label="Back 10 seconds"
                    className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                  >
                    <RotateCcw className="h-4 w-4" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    onClick={togglePlay}
                    aria-label={isPlaying ? "Pause" : "Play"}
                    className="inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-full bg-[var(--accent-primary)] text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90"
                  >
                    {isPlaying ? (
                      <Pause className="h-4 w-4 fill-current" aria-hidden="true" />
                    ) : (
                      <Play className="ml-0.5 h-4 w-4 fill-current" aria-hidden="true" />
                    )}
                  </button>
                  <button
                    type="button"
                    onClick={() => seekTo(currentTime + 10)}
                    aria-label="Forward 10 seconds"
                    className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                  >
                    <RotateCw className="h-4 w-4" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    onClick={() => seekTo(durationSec)}
                    aria-label="Jump to end"
                    className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                  >
                    <SkipForward className="h-4 w-4" aria-hidden="true" />
                  </button>
                </div>

                <input
                  type="range"
                  aria-label="Playback position"
                  min={0}
                  max={durationSec}
                  value={Math.floor(currentTime)}
                  onChange={(e) => seekTo(Number(e.target.value))}
                  className="h-1.5 flex-1 cursor-pointer accent-violet-500"
                />
              </div>

              {/* Real Filmstrip Timeline & Trim Handles */}
              <VideoFilmstripTimeline
                sourcePath={activeInput.path}
                sourceId={activeInput.id}
                durationSec={durationSec}
                currentTime={currentTime}
                isTrimMode={mode === "trim"}
                trimStart={trimStart}
                trimEnd={trimEnd}
                isPlaying={isPlaying}
                onSeek={seekTo}
                onTrimChange={handleTrimRangeChange}
                onPreviewSelection={handlePreviewSelection}
                onResetSelection={handleResetSelection}
              />
            </div>
            )}

            {/* Right: Output Panel (360px) */}
            <aside className="studio-card flex flex-col justify-between gap-5 rounded-[20px] p-5">
              <div className="space-y-4">
                {/* Target size (Compress mode) */}
                {mode === "merge" && (
                  <div className="flex items-center justify-between gap-3">
                    <label htmlFor="vid-merge-strategy" className="flex items-center gap-2 text-[14px] font-medium text-[var(--text-secondary)]">
                      <Combine className="h-4 w-4" aria-hidden="true" />
                      <span>Merge mode</span>
                    </label>
                    <GlassSelect
                      id="vid-merge-strategy"
                      ariaLabel="Merge strategy"
                      value={mergeStrategy}
                      onChange={(val) => setMergeStrategy(val)}
                      className="w-44"
                      align="right"
                      options={[
                        { value: "auto", label: "Auto (recommended)" },
                        { value: "stream_copy", label: "Stream copy (fast)" },
                        { value: "reencode", label: "Re-encode (safe)" },
                      ]}
                    />
                  </div>
                )}

                {mode === "compress" && (
                  <div className="flex items-center justify-between gap-3 rounded-[14px] bg-violet-500/10 px-4 py-3">
                    <div className="flex items-center gap-2.5">
                      <Target className="h-4 w-4 text-violet-600 dark:text-violet-400" aria-hidden="true" />
                      <label htmlFor="vid-target-mb" className="text-[14px] font-semibold">
                        Target size
                      </label>
                    </div>
                    <div className="flex items-center gap-1.5 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-2.5 py-1.5">
                      <input
                        id="vid-target-mb"
                        type="number"
                        min={5}
                        max={2000}
                        value={targetMb}
                        onChange={(e) => setTargetMb(Number(e.target.value))}
                        className="w-16 bg-transparent text-right text-[14px] font-semibold text-[var(--text-primary)] focus:outline-none"
                      />
                      <span className="text-[13px] text-[var(--text-secondary)]">MB</span>
                    </div>
                  </div>
                )}

                {/* Trim range inputs */}
                {mode === "trim" && (
                  <div className="space-y-2.5 rounded-[14px] bg-[var(--bg-elevated)] p-3.5">
                    <div className="grid grid-cols-2 gap-3">
                      <div>
                        <label htmlFor="trim-start" className="text-[12px] font-medium text-[var(--text-secondary)]">
                          Start (sec)
                        </label>
                        <input
                          id="trim-start"
                          type="number"
                          step={0.1}
                          min={0}
                          max={Math.max(0, durationSec - 0.2)}
                          value={Math.round(trimStart * 100) / 100}
                          onChange={(e) => {
                            const v = Number(e.target.value);
                            if (!Number.isFinite(v)) return;
                            const clamped = Math.max(0, Math.min(v, durationSec));
                            setTrimStart(clamped);
                            if (clamped < trimEnd) seekTo(clamped);
                          }}
                          className="mt-1 w-full rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3 py-2 text-[14px] tabular-nums"
                        />
                      </div>
                      <div>
                        <label htmlFor="trim-end" className="text-[12px] font-medium text-[var(--text-secondary)]">
                          End (sec)
                        </label>
                        <input
                          id="trim-end"
                          type="number"
                          step={0.1}
                          min={0.2}
                          max={durationSec}
                          value={Math.round(trimEnd * 100) / 100}
                          onChange={(e) => {
                            const v = Number(e.target.value);
                            if (!Number.isFinite(v)) return;
                            const clamped = Math.max(0, Math.min(v, durationSec));
                            setTrimEnd(clamped);
                            if (clamped > trimStart) seekTo(clamped);
                          }}
                          className="mt-1 w-full rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3 py-2 text-[14px] tabular-nums"
                        />
                      </div>
                    </div>
                    <div className="flex items-center justify-between text-[12px] text-[var(--text-secondary)]">
                      <span>Selected duration</span>
                      <strong className="tabular-nums text-[var(--text-primary)]">
                        {trimValid ? `${(trimEnd - trimStart).toFixed(1)}s` : "Invalid range"}
                      </strong>
                    </div>
                  </div>
                )}

                {/* Format */}
                <div className="flex items-center justify-between gap-3">
                  <label htmlFor="vid-codec" className="flex items-center gap-2 text-[14px] font-medium text-[var(--text-secondary)]">
                    <Film className="h-4 w-4" aria-hidden="true" />
                    <span>Format</span>
                  </label>
                  <GlassSelect
                    id="vid-codec"
                    ariaLabel="Format"
                    value={codec}
                    onChange={(val) => setCodec(val)}
                    className="w-44"
                    align="right"
                    options={
                      mode === "extract_audio"
                        ? [
                            { value: "h264_aac", label: "M4A (AAC)" },
                            { value: "webm_vp9", label: "MP3 (320 kbps)" },
                          ]
                        : [
                            { value: "h264_aac", label: "MP4 (H.264)" },
                            { value: "h265_aac", label: "MP4 (H.265)" },
                            { value: "webm_vp9", label: "WebM (VP9)" },
                          ]
                    }
                  />
                </div>

                {/* Resolution */}
                {mode !== "extract_audio" && (
                  <div className="flex items-center justify-between gap-3">
                    <label htmlFor="vid-res" className="flex items-center gap-2 text-[14px] font-medium text-[var(--text-secondary)]">
                      <Monitor className="h-4 w-4" aria-hidden="true" />
                      <span>Resolution</span>
                    </label>
                    <GlassSelect
                      id="vid-res"
                      ariaLabel="Resolution"
                      value={resolution}
                      onChange={(val) => setResolution(val)}
                      className="w-44"
                      align="right"
                      options={[
                        { value: "original", label: "Keep original" },
                        { value: "1080p", label: "1080p (1920 × 1080)" },
                        { value: "720p", label: "720p (1280 × 720)" },
                      ]}
                    />
                  </div>
                )}

                {/* Preset */}
                {mode !== "extract_audio" && (
                  <div className="flex items-center justify-between gap-3">
                    <label htmlFor="vid-preset" className="flex items-center gap-2 text-[14px] font-medium text-[var(--text-secondary)]">
                      <Sparkles className="h-4 w-4" aria-hidden="true" />
                      <span>Preset</span>
                    </label>
                    <GlassSelect
                      id="vid-preset"
                      ariaLabel="Preset"
                      value={preset}
                      onChange={(val) => setPreset(val)}
                      className="w-44"
                      align="right"
                      options={[
                        { value: "balanced", label: "Balanced" },
                        { value: "high", label: "High quality" },
                        { value: "fast", label: "Fast encode" },
                      ]}
                    />
                  </div>
                )}

                {/* Audio bitrate */}
                <div className="flex items-center justify-between gap-3">
                  <label htmlFor="vid-audio" className="flex items-center gap-2 text-[14px] font-medium text-[var(--text-secondary)]">
                    <AudioLines className="h-4 w-4" aria-hidden="true" />
                    <span>Audio bitrate</span>
                  </label>
                  <GlassSelect
                    id="vid-audio"
                    ariaLabel="Audio bitrate"
                    value={audioBitrateKbps}
                    onChange={(val) => setAudioBitrateKbps(val)}
                    className="w-44"
                    align="right"
                    options={[
                      { value: 96, label: "96 kbps (AAC)" },
                      { value: 128, label: "128 kbps (AAC)" },
                      { value: 192, label: "192 kbps (AAC)" },
                    ]}
                  />
                </div>

                {/* Estimated savings (only when valid) */}
                {mode === "compress" && calc.feasible && savingsPct !== null && (
                  <div className="flex items-center justify-between rounded-[14px] bg-emerald-500/10 px-4 py-3">
                    <div className="flex items-center gap-2 text-[13px] font-medium text-emerald-700 dark:text-emerald-300">
                      <Leaf className="h-4 w-4" aria-hidden="true" />
                      <span>Estimated savings</span>
                    </div>
                    <div className="text-right">
                      <p className="text-[14px] font-bold text-emerald-700 dark:text-emerald-300">
                        ≈ {savingsPct}%
                      </p>
                      <p className="text-[11px] text-[var(--text-secondary)]">
                        {formatBytes(activeInput.sizeBytes)} → {targetMb}.0 MB
                      </p>
                    </div>
                  </div>
                )}

                {/* Warning when target is not feasible */}
                {mode === "compress" && !calc.feasible && calc.warning && (
                  <div
                    role="alert"
                    className="flex items-start gap-2 rounded-[12px] border border-amber-500/35 bg-amber-500/12 p-3 text-[13px] text-amber-900 dark:text-amber-200"
                  >
                    <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
                    <span>{calc.warning}</span>
                  </div>
                )}

                {/* Advanced collapsible for bitrate details */}
                <div className="rounded-[12px] border border-[var(--border-subtle)]">
                  <button
                    type="button"
                    onClick={() => setAdvancedOpen((v) => !v)}
                    aria-expanded={advancedOpen}
                    className="flex w-full cursor-pointer items-center justify-between px-3.5 py-2.5 text-[13px] font-medium text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                  >
                    <span>Advanced bitrate details</span>
                    {advancedOpen ? (
                      <ChevronUp className="h-4 w-4" aria-hidden="true" />
                    ) : (
                      <ChevronDown className="h-4 w-4" aria-hidden="true" />
                    )}
                  </button>
                  {advancedOpen && (
                    <div className="border-t border-[var(--border-subtle)] px-3.5 py-2.5 text-[12px] text-[var(--text-secondary)]">
                      <div className="flex justify-between">
                        <span>Estimated video bitrate</span>
                        <span className="font-semibold text-[var(--text-primary)]">
                          {calc.feasible ? `${calc.videoBitrateKbps} kbps` : "Unavailable"}
                        </span>
                      </div>
                      <div className="mt-1 flex justify-between">
                        <span>Audio track</span>
                        <span className="font-semibold text-[var(--text-primary)]">
                          {audioBitrateKbps} kbps
                        </span>
                      </div>
                    </div>
                  )}
                </div>

                {/* Output folder */}
                <div>
                  <label htmlFor="vid-out" className="text-[13px] font-medium text-[var(--text-secondary)]">
                    Output folder
                  </label>
                  <div className="mt-1.5 flex items-center gap-2 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-2">
                    <FolderOpen className="h-4 w-4 shrink-0 text-[var(--text-muted)]" aria-hidden="true" />
                    <input
                      id="vid-out"
                      type="text"
                      value={outputDir}
                      onChange={(e) => setOutputDir(e.target.value)}
                      className="w-full bg-transparent text-[13px] text-[var(--text-primary)] focus:outline-none"
                    />
                    {isNative && (
                      <button
                        type="button"
                        onClick={() => void handleBrowseOutputFolder()}
                        className="shrink-0 cursor-pointer rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-2 py-1 text-[11px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-elevated)]"
                      >
                        Browse
                      </button>
                    )}
                  </div>
                </div>

                {validationError && (
                  <p
                    role="alert"
                    className="rounded-[10px] border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-[13px] text-rose-700 dark:text-rose-200"
                  >
                    {validationError}
                  </p>
                )}
              </div>

              <button
                type="button"
                disabled={
                  (mode === "compress" && !calc.feasible) ||
                  (mode === "trim" && !trimValid) ||
                  (mode === "merge" && mergeClips.length < 2)
                }
                onClick={handleSubmit}
                className="inline-flex h-12 w-full cursor-pointer items-center justify-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-4 text-[14px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-45"
              >
                <Layers className="h-4 w-4" aria-hidden="true" />
                <span>{actionLabel}</span>
              </button>
            </aside>
          </div>
        </>
      )}
    </div>
  );
}
