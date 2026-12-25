import { useState } from "react";
import { AlertTriangle, Film, Sparkles } from "lucide-react";
import { formatBytes, getJettKitService } from "../../services";
import type { InspectedInput, VideoJobOptions } from "../../services/types";

interface VideoStudioViewProps {
  defaultOutputDir: string;
  onEnqueueVideoDemo: (input: InspectedInput, options: VideoJobOptions) => void;
}

export function VideoStudioView({
  defaultOutputDir,
  onEnqueueVideoDemo,
}: VideoStudioViewProps) {
  const service = getJettKitService();
  const [sampleVideo] = useState<InspectedInput>(() =>
    service.createDemoInput("video")
  );
  const [mode, setMode] = useState<VideoJobOptions["mode"]>("compress");
  const [targetMb, setTargetMb] = useState(50);
  const [codec, setCodec] = useState<VideoJobOptions["codec"]>("h264_aac");
  const [audioBitrateKbps, setAudioBitrateKbps] = useState(128);
  const [outputDir, setOutputDir] = useState(defaultOutputDir);

  const calc = service.calculateVideoBitrateKbps(
    targetMb,
    sampleVideo.durationSec ?? 300,
    audioBitrateKbps
  );

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Video Studio</h1>
          <p className="text-sm text-[var(--text-secondary)]">
            Phase 1 settings preview · Target MB bitrate estimator with FFmpeg H.264 + AAC.
          </p>
        </div>
        <span className="rounded-full border border-violet-500/30 bg-violet-500/15 px-3 py-1 text-xs font-medium text-violet-800 dark:text-violet-300">
          Phase 1 UI Preview · Native in Phase 3
        </span>
      </div>

      <div className="grid grid-cols-1 gap-4 lg:grid-cols-12">
        <div className="glass-panel space-y-4 rounded-[20px] p-5 lg:col-span-7">
          <div className="flex items-center gap-3 rounded-[14px] bg-[var(--bg-elevated)] p-4">
            <div className="flex h-11 w-11 items-center justify-center rounded-xl bg-[#b29aff]/25">
              <Film className="h-5 w-5" aria-hidden="true" />
            </div>
            <div className="min-w-0 flex-1">
              <p className="truncate text-sm font-semibold">{sampleVideo.name}</p>
              <p className="text-xs text-[var(--text-secondary)]">
                {formatBytes(sampleVideo.sizeBytes)} · 1920×1080 · 05:00 (300s) · Sample Demo
              </p>
            </div>
            <Sparkles className="h-4 w-4 text-violet-400" aria-hidden="true" />
          </div>

          <div className="rounded-[14px] border border-[var(--border-glass)] bg-[var(--bg-solid)] p-4 text-xs space-y-2">
            <p className="font-semibold text-[var(--text-primary)]">
              Bitrate estimation formula (decimal MB, 3% container overhead)
            </p>
            <p className="text-[var(--text-secondary)]">
              Estimated video bitrate:{" "}
              <strong className="text-[var(--text-primary)]">
                {calc.videoBitrateKbps} kbps
              </strong>{" "}
              (Audio: {audioBitrateKbps} kbps)
            </p>
            {!calc.feasible && calc.warning && (
              <div
                role="alert"
                className="flex items-start gap-2 rounded-[10px] border border-amber-500/35 bg-amber-500/12 p-2.5 text-amber-900 dark:text-amber-200"
              >
                <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
                <span>{calc.warning}</span>
              </div>
            )}
          </div>
        </div>

        <div className="solid-panel flex flex-col justify-between space-y-4 rounded-[20px] p-5 lg:col-span-5">
          <div className="space-y-4">
            <div className="grid grid-cols-2 gap-2">
              {(
                [
                  ["compress", "Compress MB"],
                  ["convert", "Convert"],
                  ["trim", "Trim"],
                  ["extract_audio", "Extract Audio"],
                ] as const
              ).map(([id, label]) => (
                <button
                  key={id}
                  type="button"
                  onClick={() => setMode(id)}
                  className={`cursor-pointer rounded-[10px] border py-2 text-xs font-medium ${
                    mode === id
                      ? "border-[var(--accent-primary)] bg-[var(--accent-primary)] text-[var(--accent-primary-fg)]"
                      : "border-[var(--border-glass)] bg-[var(--bg-elevated)]"
                  }`}
                >
                  {label}
                </button>
              ))}
            </div>

            <div>
              <div className="flex justify-between text-xs">
                <label htmlFor="target-mb" className="font-medium">
                  Target size (MB)
                </label>
                <span className="font-semibold">{targetMb} MB</span>
              </div>
              <input
                id="target-mb"
                type="number"
                min={5}
                max={2000}
                value={targetMb}
                onChange={(e) => setTargetMb(Number(e.target.value))}
                className="mt-1.5 w-full rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-canvas)] px-3 py-2 text-xs"
              />
            </div>

            <div className="grid grid-cols-2 gap-3">
              <div>
                <label htmlFor="vid-codec" className="text-xs font-medium">
                  Encoder preset
                </label>
                <select
                  id="vid-codec"
                  value={codec}
                  onChange={(e) =>
                    setCodec(e.target.value as VideoJobOptions["codec"])
                  }
                  className="mt-1.5 w-full rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-canvas)] px-2.5 py-2 text-xs"
                >
                  <option value="h264_aac">MP4 (H.264 + AAC)</option>
                  <option value="h265_aac">MP4 (H.265 + AAC)</option>
                  <option value="webm_vp9">WebM (VP9 + Opus)</option>
                </select>
              </div>
              <div>
                <label htmlFor="vid-audio" className="text-xs font-medium">
                  Audio bitrate
                </label>
                <select
                  id="vid-audio"
                  value={audioBitrateKbps}
                  onChange={(e) => setAudioBitrateKbps(Number(e.target.value))}
                  className="mt-1.5 w-full rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-canvas)] px-2.5 py-2 text-xs"
                >
                  <option value={96}>96 kbps</option>
                  <option value={128}>128 kbps</option>
                  <option value={192}>192 kbps</option>
                </select>
              </div>
            </div>

            <div>
              <label htmlFor="vid-out" className="text-xs font-medium">
                Output folder
              </label>
              <input
                id="vid-out"
                type="text"
                value={outputDir}
                onChange={(e) => setOutputDir(e.target.value)}
                className="mt-1.5 w-full rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-canvas)] px-3 py-2 text-xs"
              />
            </div>
          </div>

          <button
            type="button"
            disabled={!calc.feasible}
            onClick={() =>
              onEnqueueVideoDemo(sampleVideo, {
                mode,
                targetMb,
                codec,
                audioBitrateKbps,
                outputDir,
              })
            }
            className="w-full cursor-pointer rounded-[12px] bg-[var(--accent-primary)] px-4 py-3 text-sm font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-45"
          >
            Compress video (Demo)
          </button>
        </div>
      </div>
    </div>
  );
}
