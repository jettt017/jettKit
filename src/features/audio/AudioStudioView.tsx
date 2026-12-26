import { useEffect, useMemo, useRef, useState } from "react";
import {
  AlertTriangle,
  AudioLines,
  FolderOpen,
  Layers,
  Link2,
  Pause,
  Play,
  RefreshCw,
  Scissors,
  SkipBack,
  SkipForward,
  Sparkles,
  Trash2,
  Upload,
  Volume2,
} from "lucide-react";
import audioGlassIcon from "../../assets/icons/audio-glass.webp";
import { GlassSelect } from "../../components/GlassSelect";
import { formatBytes, getJettKitService } from "../../services";
import { resolveMediaUrl } from "../../services/mediaUrl";
import type { AudioJobOptions, InspectedInput } from "../../services/types";

export type { AudioJobOptions };

interface AudioStudioViewProps {
  activeInput: InspectedInput | null;
  defaultOutputDir: string;
  onSelectInput: (input: InspectedInput | null) => void;
  onEnqueueAudioDemo: (input: InspectedInput, options: AudioJobOptions) => void;
}

function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return true;
  if (target.isContentEditable) return true;
  return Boolean(target.closest("[contenteditable='true']"));
}

function formatClock(sec: number): string {
  const clamped = Math.max(0, sec);
  const h = Math.floor(clamped / 3600);
  const m = Math.floor((clamped % 3600) / 60);
  const s = Math.floor(clamped % 60);
  return `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

export function AudioStudioView({
  activeInput,
  defaultOutputDir,
  onSelectInput,
  onEnqueueAudioDemo,
}: AudioStudioViewProps) {
  const service = getJettKitService();
  const isNative = service.mode === "native";
  const fileRef = useRef<HTMLInputElement>(null);
  const audioElRef = useRef<HTMLAudioElement>(null);

  const [objectUrl, setObjectUrl] = useState<string | null>(null);
  const [isDragging, setIsDragging] = useState(false);
  const [mode, setMode] = useState<AudioJobOptions["mode"]>("trim");
  const [format, setFormat] = useState<AudioJobOptions["format"]>("mp3");
  const [bitrateKbps, setBitrateKbps] = useState<number>(192);
  const [sampleRate, setSampleRate] = useState("48.0 kHz");
  const [channels, setChannels] = useState<"Stereo" | "Mono">("Stereo");
  const [normalize, setNormalize] = useState(false);
  const [mergePaths, setMergePaths] = useState<string[]>([]);
  const [outputDir, setOutputDir] = useState(defaultOutputDir);
  const [validationError, setValidationError] = useState<string | null>(null);

  const durationSec = activeInput?.durationSec ?? 270;
  const [startSec, setStartSec] = useState(30);
  const [endSec, setEndSec] = useState(195);
  const [playheadSec, setPlayheadSec] = useState(30);
  const [isPlaying, setIsPlaying] = useState(false);
  const [volume, setVolume] = useState(80);
  const [audioLoadError, setAudioLoadError] = useState(false);
  const mediaSrc = resolveMediaUrl(activeInput?.path, objectUrl);

  // Neutral timeline ruler ticks (not a fake amplitude waveform)
  const timelineTicks = useMemo(() => {
    return Array.from({ length: 60 }, (_, i) => (i % 5 === 0 ? 52 : 28));
  }, []);

  const sourceSampleRateLabel = activeInput?.audioSampleRateHz
    ? `${(activeInput.audioSampleRateHz / 1000).toFixed(1)} kHz`
    : null;

  const sourceChannelsLabel =
    activeInput?.audioChannels === 1
      ? "Mono"
      : activeInput?.audioChannels === 2
        ? "Stereo"
        : activeInput?.audioChannels
          ? `${activeInput.audioChannels} ch`
          : null;

  useEffect(() => {
    const dur = activeInput?.durationSec ?? 270;
    const defaultStart = Math.min(30, Math.floor(dur * 0.15));
    const defaultEnd = Math.max(defaultStart + 5, Math.floor(dur * 0.78));
    setStartSec(defaultStart);
    setEndSec(Math.min(dur, defaultEnd));
    setPlayheadSec(defaultStart);
    setIsPlaying(false);
    setAudioLoadError(false);
    setValidationError(null);
    if (audioElRef.current) {
      audioElRef.current.pause();
      audioElRef.current.currentTime = 0;
    }
  }, [activeInput?.id, activeInput?.durationSec]);

  useEffect(() => {
    return () => {
      if (objectUrl) URL.revokeObjectURL(objectUrl);
    };
  }, [objectUrl]);

  useEffect(() => {
    if (audioElRef.current) {
      audioElRef.current.volume = volume / 100;
    }
  }, [volume, mediaSrc]);

  useEffect(() => {
    const el = audioElRef.current;
    return () => {
      if (el) {
        el.pause();
        el.currentTime = 0;
        el.removeAttribute("src");
        el.load();
      }
    };
  }, [mediaSrc]);

  // Keyboard shortcuts: Space (Play/Pause), ArrowLeft/ArrowRight (±5s)
  useEffect(() => {
    if (!activeInput) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey || e.altKey) return;
      if (isEditableTarget(e.target)) return;

      if (e.code === "Space") {
        e.preventDefault();
        if (audioElRef.current && mediaSrc && !audioLoadError) {
          const el = audioElRef.current;
          if (el.paused) {
            el.volume = volume / 100;
            void el
              .play()
              .then(() => setIsPlaying(true))
              .catch(() => setIsPlaying(false));
          } else {
            el.pause();
            setIsPlaying(false);
          }
        } else if (!isNative) {
          setIsPlaying((p) => !p);
        }
      } else if (e.key === "ArrowLeft") {
        e.preventDefault();
        const cur = audioElRef.current && mediaSrc ? audioElRef.current.currentTime : playheadSec;
        const next = Math.max(0, cur - 5);
        setPlayheadSec(next);
        if (audioElRef.current && mediaSrc) {
          audioElRef.current.currentTime = next;
        }
      } else if (e.key === "ArrowRight") {
        e.preventDefault();
        const cur = audioElRef.current && mediaSrc ? audioElRef.current.currentTime : playheadSec;
        const next = Math.min(durationSec, cur + 5);
        setPlayheadSec(next);
        if (audioElRef.current && mediaSrc) {
          audioElRef.current.currentTime = next;
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [activeInput, mediaSrc, audioLoadError, isNative, volume, playheadSec, durationSec]);

  useEffect(() => {
    if (!isPlaying || mediaSrc) return;
    const id = window.setInterval(() => {
      setPlayheadSec((prev) => {
        const limit = mode === "trim" ? endSec : durationSec;
        if (prev + 1 >= limit) {
          setIsPlaying(false);
          return mode === "trim" ? startSec : 0;
        }
        return prev + 1;
      });
    }, 1000);
    return () => window.clearInterval(id);
  }, [isPlaying, mediaSrc, mode, startSec, endSec, durationSec]);

  const handleBrowseNativeOrFile = async () => {
    if (isNative && service.pickAudioFile && service.inspectPath) {
      try {
        const selectedPath = await service.pickAudioFile();
        if (!selectedPath) return;
        const inspected = await service.inspectPath(selectedPath);
        if (inspected.kind !== "audio") {
          setValidationError(
            `Unsupported file "${inspected.name}". Please select a WAV, MP3, FLAC, M4A, or OGG audio file.`
          );
          return;
        }
        if (objectUrl) {
          URL.revokeObjectURL(objectUrl);
          setObjectUrl(null);
        }
        onSelectInput(inspected);
        setMergePaths([]);
        setValidationError(null);
      } catch (err) {
        setValidationError(
          err instanceof Error ? err.message : "Failed to inspect selected audio."
        );
      }
      return;
    }
    fileRef.current?.click();
  };

  const handleAddMergeFiles = async () => {
    if (isNative && service.pickAudioFiles) {
      try {
        const picked = await service.pickAudioFiles();
        if (picked.length > 0) {
          setMergePaths((prev) => {
            const set = new Set([...prev, ...picked]);
            if (activeInput?.path) set.delete(activeInput.path);
            return Array.from(set);
          });
          setValidationError(null);
        }
      } catch (err) {
        setValidationError(
          err instanceof Error ? err.message : "Failed to pick additional audio files."
        );
      }
    }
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
    if (inspected.kind !== "audio") {
      setValidationError(
        `Unsupported file "${file.name}". Please select a WAV, MP3, FLAC, M4A, or OGG audio file.`
      );
      return;
    }
    if (objectUrl) URL.revokeObjectURL(objectUrl);
    setObjectUrl(URL.createObjectURL(file));
    onSelectInput({
      ...inspected,
      durationSec: inspected.durationSec ?? 210,
      audioBitrateKbps: inspected.audioBitrateKbps ?? 1411,
    });
    setValidationError(null);
  };

  const handleLoadSample = () => {
    if (objectUrl) {
      URL.revokeObjectURL(objectUrl);
      setObjectUrl(null);
    }
    onSelectInput(service.createDemoInput("audio"));
    setValidationError(null);
  };

  const handleRemove = () => {
    if (objectUrl) {
      URL.revokeObjectURL(objectUrl);
      setObjectUrl(null);
    }
    setIsPlaying(false);
    onSelectInput(null);
    setValidationError(null);
  };

  const seekTo = (next: number) => {
    const clamped = Math.max(0, Math.min(durationSec, next));
    setPlayheadSec(clamped);
    if (audioElRef.current && mediaSrc) {
      audioElRef.current.currentTime = clamped;
    }
  };

  const togglePlay = () => {
    if (audioElRef.current && mediaSrc) {
      const el = audioElRef.current;
      if (isPlaying) {
        el.pause();
        setIsPlaying(false);
      } else {
        el.volume = volume / 100;
        if (mode === "trim" && rangeValid && (el.currentTime < startSec || el.currentTime >= endSec)) {
          el.currentTime = startSec;
          setPlayheadSec(startSec);
        }
        void el
          .play()
          .then(() => setIsPlaying(true))
          .catch(() => setIsPlaying(false));
      }
    } else {
      setIsPlaying((p) => !p);
    }
  };

  const rangeValid = startSec >= 0 && startSec < endSec && endSec <= durationSec;
  const selectedDuration = rangeValid ? endSec - startSec : 0;

  const isLossyFormat = format === "mp3" || format === "m4a" || format === "ogg";
  const effectiveDuration =
    mode === "trim" && rangeValid ? selectedDuration : Math.max(1, durationSec);

  const estimatedBytes = activeInput
    ? isLossyFormat
      ? Math.max(16_000, Math.round((bitrateKbps * 1000 * effectiveDuration) / 8))
      : Math.max(
          40_000,
          Math.round(
            activeInput.sizeBytes *
              (mode === "trim" && rangeValid ? selectedDuration / Math.max(1, durationSec) : 1) *
              (format === "flac" ? 0.58 : 1)
          )
        )
    : 0;

  const savingsPct =
    activeInput && activeInput.sizeBytes > 0
      ? Math.round(((activeInput.sizeBytes - estimatedBytes) / activeInput.sizeBytes) * 100)
      : 0;

  const handleSubmit = () => {
    if (!activeInput) return;
    if (!outputDir.trim()) {
      setValidationError("Output folder cannot be empty.");
      return;
    }
    if (mode === "trim" && !rangeValid) {
      setValidationError("Ensure 0 ≤ start time < end time ≤ audio duration.");
      return;
    }
    if (mode === "merge" && isNative && mergePaths.length === 0) {
      setValidationError("Select at least one additional audio file to merge.");
      return;
    }
    setValidationError(null);
    onEnqueueAudioDemo(activeInput, {
      mode,
      format,
      sampleRate,
      bitrateKbps: isLossyFormat ? bitrateKbps : undefined,
      channels,
      startSec,
      endSec,
      mergePaths: mode === "merge" ? mergePaths : undefined,
      normalize,
      outputDir,
    });
  };

  const actionLabel =
    mode === "trim"
      ? "Trim audio"
      : mode === "convert"
        ? "Convert audio"
        : mode === "compress"
          ? "Compress audio"
          : "Merge audio";

  return (
    <div className="space-y-4">
      <input
        ref={fileRef}
        type="file"
        accept="audio/*,.wav,.mp3,.flac,.aac,.m4a,.ogg"
        className="hidden"
        onChange={(e) => {
          const f = e.target.files?.[0];
          if (f) void handleFilePicked(f);
          e.target.value = "";
        }}
      />

      {mediaSrc && (
        <audio
          ref={audioElRef}
          src={mediaSrc}
          preload="metadata"
          onLoadedMetadata={(e) => {
            e.currentTarget.volume = volume / 100;
          }}
          onTimeUpdate={(e) => {
            const current = e.currentTarget.currentTime;
            if (mode === "trim" && rangeValid && current >= endSec) {
              e.currentTarget.pause();
              e.currentTarget.currentTime = startSec;
              setPlayheadSec(startSec);
              setIsPlaying(false);
              return;
            }
            setPlayheadSec(current);
          }}
          onPlay={() => setIsPlaying(true)}
          onPause={() => setIsPlaying(false)}
          onEnded={() => setIsPlaying(false)}
          onError={() => {
            setIsPlaying(false);
            setAudioLoadError(true);
          }}
          className="hidden"
        />
      )}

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
          className={`studio-banner-audio flex min-h-[340px] flex-col items-center justify-center rounded-[24px] p-8 text-center transition-all ${
            isDragging ? "ring-2 ring-orange-500 ring-offset-2 ring-offset-[var(--bg-canvas)]" : ""
          }`}
        >
          <img
            src={audioGlassIcon}
            alt=""
            aria-hidden="true"
            className="h-24 w-24 select-none object-contain drop-shadow-[0_12px_20px_rgba(234,88,12,0.18)]"
          />
          <h2 className="mt-4 text-[24px] font-bold tracking-tight text-[var(--text-primary)]">
            Drop an audio file to edit
          </h2>
          <p className="mt-1.5 max-w-md text-[14px] text-[var(--text-secondary)]">
            Trim waveforms, convert between WAV, MP3, FLAC, and AAC, or compress audio locally.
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
                <Sparkles className="h-4 w-4 text-orange-500" aria-hidden="true" />
                <span>Load sample audio (Demo)</span>
              </button>
            )}
          </div>
        </section>
      ) : (
        <>
          {/* 1. File Summary Banner */}
          <section className="studio-banner-audio flex flex-wrap items-center justify-between gap-4 rounded-[20px] px-5 py-4">
            <div className="flex min-w-0 items-center gap-4">
              <img
                src={audioGlassIcon}
                alt=""
                aria-hidden="true"
                className="h-14 w-14 shrink-0 select-none object-contain"
              />
              <div className="min-w-0">
                <h2 className="truncate text-[20px] font-bold tracking-tight text-[var(--text-primary)]">
                  {activeInput.name}
                </h2>
                <p className="mt-0.5 text-[13px] text-[var(--text-secondary)]">
                  {activeInput.name.split(".").pop()?.toUpperCase() ?? "AUDIO"}
                  {sourceSampleRateLabel ? ` · ${sourceSampleRateLabel}` : ""}
                  {sourceChannelsLabel ? ` · ${sourceChannelsLabel}` : ""} ·{" "}
                  {formatBytes(activeInput.sizeBytes)} · {formatClock(durationSec)}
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
                aria-label="Remove audio"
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
            aria-label="Audio operations"
            className="studio-card grid grid-cols-2 gap-1.5 rounded-[16px] p-1.5 sm:grid-cols-4"
          >
            {(
              [
                ["trim", "Trim", Scissors],
                ["convert", "Convert", RefreshCw],
                ["compress", "Compress", Layers],
                ["merge", "Merge", Link2],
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

          {/* 3. Main Workspace: Waveform + Output Panel */}
          <div className="grid grid-cols-1 gap-4 min-[880px]:grid-cols-[minmax(0,1fr)_360px]">
            {/* Left: Waveform Editor & Gradient Preview Card */}
            <div className="space-y-4">
              <div className="studio-card rounded-[20px] p-5">
                <div className="mb-3 flex items-center justify-between text-[12px] text-[var(--text-muted)]">
                  <span>00:00:00</span>
                  <span>{formatClock(durationSec * 0.25)}</span>
                  <span>{formatClock(durationSec * 0.5)}</span>
                  <span>{formatClock(durationSec * 0.75)}</span>
                  <span>{formatClock(durationSec)}</span>
                </div>

                {/* Interactive Orange Waveform */}
                <div
                  role="slider"
                  tabIndex={0}
                  aria-label="Audio timeline playhead"
                  aria-valuemin={0}
                  aria-valuemax={durationSec}
                  aria-valuenow={Math.floor(playheadSec)}
                  onKeyDown={(e) => {
                    if (e.key === "ArrowRight") seekTo(playheadSec + 5);
                    if (e.key === "ArrowLeft") seekTo(playheadSec - 5);
                  }}
                  onClick={(e) => {
                    const rect = e.currentTarget.getBoundingClientRect();
                    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
                    seekTo(Math.round(ratio * durationSec));
                  }}
                  className="relative flex h-36 cursor-pointer items-center justify-between gap-[3px] overflow-hidden rounded-[14px] bg-[var(--bg-canvas)] px-3 py-6"
                >
                  <span className="pointer-events-none absolute left-3 top-2 z-20 rounded bg-[var(--bg-surface)]/85 px-1.5 py-0.5 text-[10px] font-medium text-[var(--text-muted)]">
                    Timeline preview
                  </span>
                  {/* Selection Region */}
                  {rangeValid && (
                    <div
                      aria-hidden="true"
                      className="pointer-events-none absolute inset-y-0 border-x-2 border-orange-500 bg-orange-500/14"
                      style={{
                        left: `${(startSec / Math.max(1, durationSec)) * 100}%`,
                        width: `${((endSec - startSec) / Math.max(1, durationSec)) * 100}%`,
                      }}
                    />
                  )}

                  {/* Neutral timeline ruler ticks */}
                  {timelineTicks.map((heightPct, idx) => {
                    const tickSec = (idx / timelineTicks.length) * durationSec;
                    const inSelection =
                      rangeValid && tickSec >= startSec && tickSec <= endSec;
                    return (
                      <span
                        key={idx}
                        aria-hidden="true"
                        className={`relative z-10 w-full rounded-full transition-colors ${
                          inSelection
                            ? "bg-orange-500 dark:bg-orange-400"
                            : "bg-orange-400/35 dark:bg-orange-400/25"
                        }`}
                        style={{ height: `${heightPct}%` }}
                      />
                    );
                  })}

                  {/* Playhead line */}
                  <div
                    aria-hidden="true"
                    className="pointer-events-none absolute inset-y-0 z-20 w-0.5 bg-[var(--text-primary)]"
                    style={{
                      left: `${(playheadSec / Math.max(1, durationSec)) * 100}%`,
                    }}
                  />
                </div>

                {/* Transport Controls */}
                {audioLoadError && (
                  <div
                    role="status"
                    className="mt-3 flex items-center gap-2 rounded-[10px] border border-amber-500/35 bg-amber-500/12 px-3 py-2 text-[12px] text-amber-900 dark:text-amber-200"
                  >
                    <AlertTriangle className="h-4 w-4 shrink-0" aria-hidden="true" />
                    <span>
                      Audio preview codec is not supported by the built-in player. You can still trim, convert, compress, or merge with FFmpeg.
                    </span>
                  </div>
                )}
                <div className="mt-4 flex flex-wrap items-center justify-between gap-3">
                  <div className="flex items-center gap-2">
                    <button
                      type="button"
                      onClick={togglePlay}
                      aria-label={isPlaying ? "Pause audio" : "Play audio"}
                      className="inline-flex h-10 w-10 cursor-pointer items-center justify-center rounded-full bg-[var(--accent-primary)] text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90"
                    >
                      {isPlaying ? (
                        <Pause className="h-4 w-4 fill-current" aria-hidden="true" />
                      ) : (
                        <Play className="ml-0.5 h-4 w-4 fill-current" aria-hidden="true" />
                      )}
                    </button>
                    <button
                      type="button"
                      onClick={() => seekTo(mode === "trim" ? startSec : 0)}
                      aria-label="Jump to selection start"
                      className="inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                    >
                      <SkipBack className="h-4 w-4" aria-hidden="true" />
                    </button>
                    <button
                      type="button"
                      onClick={() => seekTo(mode === "trim" ? endSec : durationSec)}
                      aria-label="Jump to selection end"
                      className="inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                    >
                      <SkipForward className="h-4 w-4" aria-hidden="true" />
                    </button>
                    <span className="ml-1 text-[13px] font-medium text-[var(--text-primary)]">
                      {formatClock(playheadSec)}{" "}
                      <span className="text-[var(--text-muted)]">
                        / {formatClock(durationSec)}
                      </span>
                    </span>
                  </div>

                  <div className="flex items-center gap-2">
                    <Volume2 className="h-4 w-4 text-[var(--text-secondary)]" aria-hidden="true" />
                    <input
                      type="range"
                      aria-label="Volume"
                      min={0}
                      max={100}
                      value={volume}
                      onChange={(e) => setVolume(Number(e.target.value))}
                      className="h-1.5 w-24 cursor-pointer accent-orange-500"
                    />
                    <span className="w-9 text-right text-[12px] text-[var(--text-secondary)]">
                      {volume}%
                    </span>
                  </div>
                </div>
              </div>

              {/* Output Summary Card (gradient cover, no random photo) */}
              <div className="studio-card flex flex-col gap-4 rounded-[20px] p-5 sm:flex-row sm:items-center">
                <div className="flex h-28 w-full shrink-0 items-center justify-center rounded-[14px] bg-gradient-to-br from-orange-400/80 via-amber-300/70 to-sky-400/70 sm:w-44">
                  <AudioLines className="h-9 w-9 text-white drop-shadow-sm" aria-hidden="true" />
                </div>
                <div className="min-w-0 flex-1 space-y-2">
                  <div>
                    <h3 className="text-[16px] font-bold text-[var(--text-primary)]">
                      Output preview
                    </h3>
                    <p className="text-[13px] text-[var(--text-secondary)]">
                      {mode === "trim" ? "Trimmed audio segment" : `${actionLabel} preset`}
                      {!isNative ? " (Demo)" : ""}
                    </p>
                  </div>
                  <div className="flex flex-wrap gap-1.5 text-[12px]">
                    <span className="rounded-md bg-[var(--bg-elevated)] px-2.5 py-1 font-medium uppercase">
                      {format}
                    </span>
                    {isLossyFormat && (
                      <span className="rounded-md bg-[var(--bg-elevated)] px-2.5 py-1 font-medium">
                        {bitrateKbps} kbps
                      </span>
                    )}
                    <span className="rounded-md bg-[var(--bg-elevated)] px-2.5 py-1 font-medium">
                      {sampleRate}
                    </span>
                    <span className="rounded-md bg-[var(--bg-elevated)] px-2.5 py-1 font-medium">
                      {channels}
                    </span>
                  </div>
                  <div className="flex flex-wrap gap-6 pt-1 text-[13px]">
                    <div>
                      <span className="text-[var(--text-muted)]">Duration: </span>
                      <strong className="text-[var(--text-primary)]">
                        {formatClock(mode === "trim" ? selectedDuration : durationSec)}
                      </strong>
                    </div>
                    <div>
                      <span className="text-[var(--text-muted)]">Estimated size: </span>
                      <strong className="text-[var(--text-primary)]">
                        ~{formatBytes(estimatedBytes)}
                      </strong>
                      {savingsPct > 0 && (
                        <span className="ml-1.5 font-medium text-emerald-600 dark:text-emerald-400">
                          (-{savingsPct}%)
                        </span>
                      )}
                    </div>
                  </div>
                </div>
              </div>
            </div>

            {/* Right: Unified Output Controls Panel (360px) */}
            <aside className="studio-card flex flex-col justify-between gap-5 rounded-[20px] p-5">
              <div className="space-y-4">
                {/* Selection range (Trim mode) */}
                {mode === "trim" && (
                  <div className="space-y-3 rounded-[14px] bg-[var(--bg-elevated)]/70 p-3.5">
                    <div className="flex items-center justify-between gap-3">
                      <label htmlFor="aud-start" className="text-[13px] font-medium text-[var(--text-secondary)]">
                        Start (sec)
                      </label>
                      <input
                        id="aud-start"
                        type="number"
                        min={0}
                        max={durationSec - 1}
                        value={startSec}
                        onChange={(e) => {
                          const v = Number(e.target.value);
                          setStartSec(v);
                          if (v >= 0 && v < endSec) seekTo(v);
                        }}
                        className="w-32 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3 py-1.5 text-right text-[14px] font-medium"
                      />
                    </div>
                    <div className="flex items-center justify-between gap-3">
                      <label htmlFor="aud-end" className="text-[13px] font-medium text-[var(--text-secondary)]">
                        End (sec)
                      </label>
                      <input
                        id="aud-end"
                        type="number"
                        min={1}
                        max={durationSec}
                        value={endSec}
                        onChange={(e) => setEndSec(Number(e.target.value))}
                        className="w-32 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3 py-1.5 text-right text-[14px] font-medium"
                      />
                    </div>
                    <div className="flex items-center justify-between text-[13px]">
                      <span className="text-[var(--text-secondary)]">Selection</span>
                      <span className="font-semibold text-[var(--text-primary)]">
                        {rangeValid ? formatClock(selectedDuration) : "Invalid range"}
                      </span>
                    </div>
                  </div>
                )}

                {!rangeValid && mode === "trim" && (
                  <div
                    role="alert"
                    className="flex items-start gap-2 rounded-[12px] border border-amber-500/35 bg-amber-500/12 p-3 text-[13px] text-amber-900 dark:text-amber-200"
                  >
                    <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
                    <span>Start time must be less than end time and within total duration.</span>
                  </div>
                )}

                {/* Merge extra files (Merge mode) */}
                {mode === "merge" && isNative && (
                  <div className="space-y-2 rounded-[14px] bg-[var(--bg-elevated)]/70 p-3.5">
                    <div className="flex items-center justify-between gap-2">
                      <span className="text-[13px] font-medium text-[var(--text-secondary)]">
                        Additional tracks ({mergePaths.length})
                      </span>
                      <button
                        type="button"
                        onClick={() => void handleAddMergeFiles()}
                        className="cursor-pointer rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-2.5 py-1 text-[12px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-elevated)]"
                      >
                        + Add files
                      </button>
                    </div>
                    {mergePaths.length > 0 && (
                      <ul className="max-h-24 space-y-1 overflow-y-auto text-[12px] text-[var(--text-secondary)]">
                        {mergePaths.map((p) => (
                          <li key={p} className="flex items-center justify-between gap-2 truncate">
                            <span className="truncate">{p.split(/[\\/]/).pop()}</span>
                            <button
                              type="button"
                              onClick={() =>
                                setMergePaths((prev) => prev.filter((item) => item !== p))
                              }
                              className="shrink-0 cursor-pointer text-rose-500 hover:underline"
                            >
                              Remove
                            </button>
                          </li>
                        ))}
                      </ul>
                    )}
                  </div>
                )}

                {/* Single Format Selector */}
                <div className="flex items-center justify-between gap-3">
                  <label htmlFor="aud-format" className="text-[14px] font-medium text-[var(--text-secondary)]">
                    Format
                  </label>
                  <GlassSelect
                    id="aud-format"
                    ariaLabel="Format"
                    value={format}
                    onChange={(val) => setFormat(val)}
                    className="w-44"
                    align="right"
                    options={[
                      { value: "mp3", label: "MP3" },
                      { value: "wav", label: "WAV (Lossless)" },
                      { value: "flac", label: "FLAC (Lossless)" },
                      { value: "m4a", label: "M4A (AAC)" },
                      { value: "ogg", label: "OGG (Vorbis)" },
                    ]}
                  />
                </div>

                {/* Bitrate (for lossy formats) */}
                {isLossyFormat && (
                  <div className="flex items-center justify-between gap-3">
                    <label htmlFor="aud-br" className="text-[14px] font-medium text-[var(--text-secondary)]">
                      Bitrate
                    </label>
                    <GlassSelect
                      id="aud-br"
                      ariaLabel="Bitrate"
                      value={String(bitrateKbps)}
                      onChange={(val) => setBitrateKbps(Number(val))}
                      className="w-44"
                      align="right"
                      options={[
                        { value: "64", label: "64 kbps" },
                        { value: "96", label: "96 kbps" },
                        { value: "128", label: "128 kbps" },
                        { value: "192", label: "192 kbps" },
                        { value: "256", label: "256 kbps" },
                        { value: "320", label: "320 kbps" },
                      ]}
                    />
                  </div>
                )}

                {/* Sample Rate */}
                <div className="flex items-center justify-between gap-3">
                  <label htmlFor="aud-sr" className="text-[14px] font-medium text-[var(--text-secondary)]">
                    Sample rate
                  </label>
                  <GlassSelect
                    id="aud-sr"
                    ariaLabel="Sample rate"
                    value={sampleRate}
                    onChange={(val) => setSampleRate(val)}
                    className="w-44"
                    align="right"
                    options={[
                      { value: "44.1 kHz", label: "44.1 kHz" },
                      { value: "48.0 kHz", label: "48.0 kHz" },
                      { value: "96.0 kHz", label: "96.0 kHz" },
                    ]}
                  />
                </div>

                {/* Channels */}
                <div className="flex items-center justify-between gap-3">
                  <label htmlFor="aud-ch" className="text-[14px] font-medium text-[var(--text-secondary)]">
                    Channels
                  </label>
                  <GlassSelect
                    id="aud-ch"
                    ariaLabel="Channels"
                    value={channels}
                    onChange={(val) => setChannels(val)}
                    className="w-44"
                    align="right"
                    options={[
                      { value: "Stereo", label: "Stereo" },
                      { value: "Mono", label: "Mono" },
                    ]}
                  />
                </div>

                {/* Normalize Loudness */}
                <label className="flex cursor-pointer items-center justify-between gap-3 text-[13px] font-medium text-[var(--text-secondary)]">
                  <span>Normalize loudness</span>
                  <input
                    type="checkbox"
                    checked={normalize}
                    onChange={(e) => setNormalize(e.target.checked)}
                    className="h-4 w-4 cursor-pointer accent-orange-500"
                  />
                </label>

                {/* Output Folder */}
                <div>
                  <label htmlFor="aud-out" className="text-[13px] font-medium text-[var(--text-secondary)]">
                    Output folder
                  </label>
                  <div className="mt-1.5 flex items-center gap-2 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-2">
                    <FolderOpen className="h-4 w-4 shrink-0 text-[var(--text-muted)]" aria-hidden="true" />
                    <input
                      id="aud-out"
                      type="text"
                      value={outputDir}
                      onChange={(e) => setOutputDir(e.target.value)}
                      className="w-full bg-transparent text-[13px] text-[var(--text-primary)] focus:outline-none"
                    />
                    {isNative && (
                      <button
                        type="button"
                        onClick={() => void handleBrowseOutputFolder()}
                        className="shrink-0 cursor-pointer rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-2 py-0.5 text-[11px] font-medium text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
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
                disabled={mode === "trim" && !rangeValid}
                onClick={handleSubmit}
                className="inline-flex h-12 w-full cursor-pointer items-center justify-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-4 text-[14px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-45"
              >
                <Scissors className="h-4 w-4" aria-hidden="true" />
                <span>{actionLabel}</span>
              </button>
            </aside>
          </div>
        </>
      )}
    </div>
  );
}
