import { useEffect, useRef, useState } from "react";
import {
  AlertTriangle,
  AudioLines,
  ChevronDown,
  ChevronUp,
  Film,
  FolderOpen,
  Layers,
  Leaf,
  Maximize2,
  Monitor,
  Pause,
  Play,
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
} from "lucide-react";
import videoGlassIcon from "../../assets/icons/video-glass.webp";
import { GlassSelect } from "../../components/GlassSelect";
import { formatBytes, getJettKitService } from "../../services";
import type { InspectedInput, VideoJobOptions } from "../../services/types";

interface VideoStudioViewProps {
  activeInput: InspectedInput | null;
  defaultOutputDir: string;
  onSelectInput: (input: InspectedInput | null) => void;
  onEnqueueVideoDemo: (input: InspectedInput, options: VideoJobOptions) => void;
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
  const fileRef = useRef<HTMLInputElement>(null);
  const videoElRef = useRef<HTMLVideoElement>(null);

  const [objectUrl, setObjectUrl] = useState<string | null>(null);
  const [isDragging, setIsDragging] = useState(false);
  const [mode, setMode] = useState<VideoJobOptions["mode"]>("compress");
  const [targetMb, setTargetMb] = useState(50);
  const [codec, setCodec] = useState<VideoJobOptions["codec"]>("h264_aac");
  const [resolution, setResolution] = useState("1080p");
  const [audioBitrateKbps, setAudioBitrateKbps] = useState(192);
  const [outputDir, setOutputDir] = useState(defaultOutputDir);
  const [advancedOpen, setAdvancedOpen] = useState(false);
  const [validationError, setValidationError] = useState<string | null>(null);

  // Playback & timeline state
  const durationSec = activeInput?.durationSec ?? 156;
  const [currentTime, setCurrentTime] = useState(0);
  const [isPlaying, setIsPlaying] = useState(false);
  const [isMuted, setIsMuted] = useState(false);
  const [trimStart, setTrimStart] = useState(0);
  const [trimEnd, setTrimEnd] = useState(durationSec);

  useEffect(() => {
    setCurrentTime(0);
    setIsPlaying(false);
    setTrimStart(0);
    setTrimEnd(activeInput?.durationSec ?? 156);
    setValidationError(null);
  }, [activeInput?.id, activeInput?.durationSec]);

  useEffect(() => {
    return () => {
      if (objectUrl) URL.revokeObjectURL(objectUrl);
    };
  }, [objectUrl]);

  // Simulated playback timer when using demo sample (no real video element src)
  useEffect(() => {
    if (!isPlaying || objectUrl) return;
    const id = window.setInterval(() => {
      setCurrentTime((prev) => {
        if (prev + 1 >= durationSec) {
          setIsPlaying(false);
          return 0;
        }
        return prev + 1;
      });
    }, 1000);
    return () => window.clearInterval(id);
  }, [isPlaying, objectUrl, durationSec]);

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
    if (videoElRef.current && objectUrl) {
      videoElRef.current.currentTime = clamped;
    }
  };

  const togglePlay = () => {
    if (videoElRef.current && objectUrl) {
      if (isPlaying) {
        videoElRef.current.pause();
        setIsPlaying(false);
      } else {
        void videoElRef.current.play();
        setIsPlaying(true);
      }
    } else {
      setIsPlaying((p) => !p);
    }
  };

  const calc = service.calculateVideoBitrateKbps(
    targetMb,
    durationSec,
    audioBitrateKbps
  );

  const sourceMb = activeInput ? activeInput.sizeBytes / 1_000_000 : 0;
  const savingsPct =
    activeInput && calc.feasible && sourceMb > 0
      ? Math.max(0, Math.round(((sourceMb - targetMb) / sourceMb) * 1000) / 10)
      : null;

  const trimValid = trimStart >= 0 && trimStart < trimEnd && trimEnd <= durationSec;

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
    setValidationError(null);
    onEnqueueVideoDemo(activeInput, {
      mode,
      targetMb,
      codec,
      audioBitrateKbps,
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
              onClick={() => fileRef.current?.click()}
              className="inline-flex h-11 cursor-pointer items-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-5 text-[14px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90"
            >
              <Upload className="h-4 w-4" aria-hidden="true" />
              <span>Browse files</span>
            </button>
            <button
              type="button"
              onClick={handleLoadSample}
              className="inline-flex h-11 cursor-pointer items-center gap-2 rounded-[12px] border border-[var(--border-strong)] bg-[var(--bg-surface)] px-5 text-[14px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)]"
            >
              <Sparkles className="h-4 w-4 text-violet-500" aria-hidden="true" />
              <span>Load sample video (Demo)</span>
            </button>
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
                <h2 className="truncate text-[20px] font-bold tracking-tight text-[var(--text-primary)]">
                  {activeInput.name}
                </h2>
                <p className="mt-0.5 text-[13px] text-[var(--text-secondary)]">
                  {formatBytes(activeInput.sizeBytes)} ·{" "}
                  {activeInput.name.split(".").pop()?.toUpperCase() ?? "MP4"} ·{" "}
                  {activeInput.width ?? 1920} × {activeInput.height ?? 1080} ·{" "}
                  {formatTime(durationSec)}
                </p>
              </div>
            </div>

            <div className="flex shrink-0 items-center gap-2">
              <button
                type="button"
                onClick={() => fileRef.current?.click()}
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
            className="studio-card grid grid-cols-2 gap-1.5 rounded-[16px] p-1.5 sm:grid-cols-4"
          >
            {(
              [
                ["compress", "Compress", Layers],
                ["convert", "Convert", RefreshCw],
                ["trim", "Trim", Scissors],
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
            {/* Left: 16:9 Player + Controls + Timeline */}
            <div className="space-y-3">
              {/* 16:9 Video Viewport */}
              <div className="relative aspect-video w-full overflow-hidden rounded-[20px] border border-[var(--border-subtle)] bg-[#0f1118]">
                {objectUrl ? (
                  <video
                    ref={videoElRef}
                    src={objectUrl}
                    muted={isMuted}
                    onTimeUpdate={(e) => setCurrentTime(e.currentTarget.currentTime)}
                    onEnded={() => setIsPlaying(false)}
                    className="h-full w-full object-contain"
                  />
                ) : (
                  <div className="flex h-full w-full flex-col items-center justify-center bg-gradient-to-br from-[#231942] via-[#3b2f63] to-[#6b4c7a] p-6 text-center text-white">
                    <div className="flex h-14 w-14 items-center justify-center rounded-full bg-white/15 backdrop-blur-xs">
                      <Film className="h-6 w-6" aria-hidden="true" />
                    </div>
                    <p className="mt-3 text-[15px] font-semibold">
                      {activeInput.name}
                    </p>
                    <p className="mt-1 text-[13px] text-white/75">
                      Demo preview · {isPlaying ? "Playing" : "Paused"} at{" "}
                      {formatTime(currentTime)}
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
                      16:9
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

              {/* Synchronized Timeline Strip */}
              <div className="studio-card rounded-[16px] p-3.5">
                <div className="relative grid grid-cols-6 gap-1.5 overflow-hidden rounded-[10px]">
                  {[0, 1, 2, 3, 4, 5].map((idx) => {
                    const segStart = (durationSec / 6) * idx;
                    const segEnd = (durationSec / 6) * (idx + 1);
                    const isCurrent =
                      currentTime >= segStart && currentTime <= segEnd;
                    return (
                      <button
                        key={idx}
                        type="button"
                        onClick={() => seekTo(segStart)}
                        className={`h-14 cursor-pointer rounded-[8px] border transition-colors ${
                          isCurrent
                            ? "border-violet-500 ring-1 ring-violet-500/40"
                            : "border-transparent opacity-80 hover:opacity-100"
                        } bg-gradient-to-br from-violet-500/30 via-indigo-500/25 to-sky-500/25`}
                        aria-label={`Jump to ${formatTime(segStart)}`}
                      />
                    );
                  })}

                  {/* Playhead indicator */}
                  <div
                    aria-hidden="true"
                    className="pointer-events-none absolute inset-y-0 w-0.5 bg-violet-500 shadow-[0_0_8px_rgba(139,92,246,0.9)]"
                    style={{
                      left: `${Math.min(100, (currentTime / Math.max(1, durationSec)) * 100)}%`,
                    }}
                  />
                </div>

                <div className="mt-2 flex justify-between text-[11px] text-[var(--text-muted)]">
                  <span>00:00</span>
                  <span>{formatTime(durationSec * 0.25)}</span>
                  <span>{formatTime(durationSec * 0.5)}</span>
                  <span>{formatTime(durationSec * 0.75)}</span>
                  <span>{formatTime(durationSec)}</span>
                </div>
              </div>
            </div>

            {/* Right: Output Panel (360px) */}
            <aside className="studio-card flex flex-col justify-between gap-5 rounded-[20px] p-5">
              <div className="space-y-4">
                {/* Target size (Compress mode) */}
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
                  <div className="grid grid-cols-2 gap-3 rounded-[14px] bg-[var(--bg-elevated)] p-3.5">
                    <div>
                      <label htmlFor="trim-start" className="text-[12px] font-medium text-[var(--text-secondary)]">
                        Start (sec)
                      </label>
                      <input
                        id="trim-start"
                        type="number"
                        min={0}
                        max={durationSec - 1}
                        value={trimStart}
                        onChange={(e) => {
                          const v = Number(e.target.value);
                          setTrimStart(v);
                          seekTo(v);
                        }}
                        className="mt-1 w-full rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3 py-2 text-[14px]"
                      />
                    </div>
                    <div>
                      <label htmlFor="trim-end" className="text-[12px] font-medium text-[var(--text-secondary)]">
                        End (sec)
                      </label>
                      <input
                        id="trim-end"
                        type="number"
                        min={1}
                        max={durationSec}
                        value={trimEnd}
                        onChange={(e) => setTrimEnd(Number(e.target.value))}
                        className="mt-1 w-full rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3 py-2 text-[14px]"
                      />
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
                        { value: "1080p", label: "1080p (1920 × 1080)" },
                        { value: "720p", label: "720p (1280 × 720)" },
                        { value: "original", label: "Keep original" },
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
                disabled={(mode === "compress" && !calc.feasible) || (mode === "trim" && !trimValid)}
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
