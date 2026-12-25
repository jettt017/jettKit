import { useRef, useState } from "react";
import {
  AlertTriangle,
  FolderOpen,
  Image as ImageIcon,
  Lock,
  Sparkles,
  Unlock,
} from "lucide-react";
import { formatBytes, getJettKitService } from "../../services";
import type { ImageJobOptions, InspectedInput } from "../../services/types";

interface ImageStudioViewProps {
  activeInput: InspectedInput | null;
  defaultOutputDir: string;
  onSelectInput: (input: InspectedInput) => void;
  onEnqueueImageJob: (input: InspectedInput, options: ImageJobOptions) => void;
}

export function ImageStudioView({
  activeInput,
  defaultOutputDir,
  onSelectInput,
  onEnqueueImageJob,
}: ImageStudioViewProps) {
  const service = getJettKitService();
  const fileRef = useRef<HTMLInputElement>(null);

  const [targetFormat, setTargetFormat] = useState<"webp" | "jpeg" | "png">("webp");
  const [quality, setQuality] = useState(82);
  const [resizeEnabled, setResizeEnabled] = useState(false);
  const [width, setWidth] = useState(activeInput?.width ?? 1920);
  const [height, setHeight] = useState(activeInput?.height ?? 1080);
  const [lockAspectRatio, setLockAspectRatio] = useState(true);
  const [jpegBackground, setJpegBackground] = useState("#FFFFFF");
  const [outputDir, setOutputDir] = useState(defaultOutputDir);
  const [validationError, setValidationError] = useState<string | null>(null);

  const handleFileChange = async (file: File) => {
    const inspected = await service.inspectFile(file);
    onSelectInput(inspected);
    if (inspected.width) setWidth(inspected.width);
    if (inspected.height) setHeight(inspected.height);
    setValidationError(null);
  };

  const handleLoadSample = () => {
    const sample = service.createDemoInput("image");
    onSelectInput(sample);
    if (sample.width) setWidth(sample.width);
    if (sample.height) setHeight(sample.height);
    setValidationError(null);
  };

  const options: ImageJobOptions = {
    targetFormat,
    quality,
    resizeEnabled,
    width,
    height,
    lockAspectRatio,
    jpegBackground,
    outputDir,
  };

  const estimatedBytes = activeInput
    ? service.estimateImageOutputBytes(activeInput, options)
    : 0;

  const handleSubmit = () => {
    if (!activeInput) {
      setValidationError("Select an image or load the sample PNG first.");
      return;
    }
    if (!outputDir.trim()) {
      setValidationError("Output folder cannot be empty.");
      return;
    }
    if (resizeEnabled && (width < 16 || height < 16)) {
      setValidationError("Resize dimensions must be at least 16 × 16 px.");
      return;
    }
    setValidationError(null);
    onEnqueueImageJob(activeInput, options);
  };

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Image Studio</h1>
          <p className="text-sm text-[var(--text-secondary)]">
            Convert PNG, JPEG, and WebP locally. Original file is never overwritten.
          </p>
        </div>
        <span className="rounded-full border border-emerald-500/30 bg-emerald-500/15 px-3 py-1 text-xs font-medium text-emerald-800 dark:text-emerald-300">
          Milestone 1 target · PNG → WebP
        </span>
      </div>

      <div className="grid grid-cols-1 gap-4 lg:grid-cols-12">
        {/* Left: Input & Preview */}
        <div className="glass-panel flex flex-col justify-between rounded-[20px] p-5 lg:col-span-7">
          {!activeInput ? (
            <div className="flex min-h-72 flex-col items-center justify-center rounded-[16px] border border-dashed border-[var(--border-strong)] p-6 text-center">
              <div className="mb-3 flex h-12 w-12 items-center justify-center rounded-2xl bg-[#74dab6]/20 text-[var(--text-primary)]">
                <ImageIcon className="h-6 w-6" aria-hidden="true" />
              </div>
              <p className="text-sm font-medium">No image selected</p>
              <p className="mt-1 max-w-xs text-xs text-[var(--text-secondary)]">
                Choose a PNG, JPEG, or WebP file, or load a sample transparent PNG
                to test the Phase 1 flow.
              </p>
              <div className="mt-4 flex flex-wrap justify-center gap-2">
                <input
                  ref={fileRef}
                  type="file"
                  accept="image/*"
                  className="hidden"
                  onChange={(e) => {
                    const file = e.target.files?.[0];
                    if (file) void handleFileChange(file);
                  }}
                />
                <button
                  type="button"
                  onClick={() => fileRef.current?.click()}
                  className="inline-flex cursor-pointer items-center gap-1.5 rounded-[10px] bg-[var(--accent-primary)] px-3.5 py-2 text-xs font-medium text-[var(--accent-primary-fg)]"
                >
                  <FolderOpen className="h-3.5 w-3.5" aria-hidden="true" />
                  <span>Browse image</span>
                </button>
                <button
                  type="button"
                  onClick={handleLoadSample}
                  className="inline-flex cursor-pointer items-center gap-1.5 rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-solid)] px-3.5 py-2 text-xs font-medium"
                >
                  <Sparkles className="h-3.5 w-3.5 text-emerald-500" aria-hidden="true" />
                  <span>Load sample PNG (Demo)</span>
                </button>
              </div>
            </div>
          ) : (
            <div className="space-y-4">
              {/* Simulated Checkerboard Preview */}
              <div className="relative flex h-56 items-center justify-center overflow-hidden rounded-[16px] border border-[var(--border-glass)] bg-[radial-gradient(#94a3b833_1px,transparent_1px)] [background-size:14px_14px]">
                <div className="rounded-2xl border border-white/30 bg-gradient-to-br from-[#74dab6]/80 via-[#72b7ff]/70 to-[#b29aff]/80 px-6 py-4 text-center text-[#111218] shadow-lg backdrop-blur-sm">
                  <p className="text-xs font-semibold uppercase tracking-wider opacity-80">
                    Preview (Demo)
                  </p>
                  <p className="mt-1 text-sm font-bold">{activeInput.name}</p>
                  <p className="text-xs opacity-80">
                    {activeInput.width ?? 1920} × {activeInput.height ?? 1080} px
                  </p>
                </div>
              </div>

              <div className="grid grid-cols-2 gap-3 rounded-[14px] bg-[var(--bg-elevated)] p-3.5 text-xs sm:grid-cols-4">
                <div>
                  <span className="text-[var(--text-muted)]">Source size</span>
                  <p className="mt-0.5 font-semibold">
                    {formatBytes(activeInput.sizeBytes)}
                  </p>
                </div>
                <div>
                  <span className="text-[var(--text-muted)]">Estimated output</span>
                  <p className="mt-0.5 font-semibold text-emerald-600 dark:text-emerald-400">
                    ~{formatBytes(estimatedBytes)}
                  </p>
                </div>
                <div>
                  <span className="text-[var(--text-muted)]">Alpha channel</span>
                  <p className="mt-0.5 font-semibold">
                    {activeInput.hasAlpha ? "Transparent (RGBA)" : "Opaque"}
                  </p>
                </div>
                <div>
                  <span className="text-[var(--text-muted)]">Dimensions</span>
                  <p className="mt-0.5 font-semibold">
                    {activeInput.width ?? 1920} × {activeInput.height ?? 1080}
                  </p>
                </div>
              </div>

              {activeInput.hasAlpha && targetFormat === "jpeg" && (
                <div
                  role="alert"
                  className="flex items-start gap-2.5 rounded-[12px] border border-amber-500/35 bg-amber-500/12 p-3 text-xs text-amber-900 dark:text-amber-200"
                >
                  <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
                  <div>
                    <p className="font-semibold">Transparency will be flattened</p>
                    <p className="mt-0.5 opacity-90">
                      JPEG does not support alpha transparency. Transparent pixels
                      will be filled with background color {jpegBackground}. Choose
                      WebP to preserve transparency.
                    </p>
                  </div>
                </div>
              )}
            </div>
          )}
        </div>

        {/* Right: Output Controls (Solid panel for crisp form legibility) */}
        <div className="solid-panel flex flex-col justify-between space-y-5 rounded-[20px] p-5 lg:col-span-5">
          <div className="space-y-4">
            <div>
              <label className="text-xs font-semibold uppercase tracking-wider text-[var(--text-muted)]">
                Output format
              </label>
              <div className="mt-2 grid grid-cols-3 gap-2">
                {(["webp", "jpeg", "png"] as const).map((fmt) => (
                  <button
                    key={fmt}
                    type="button"
                    onClick={() => setTargetFormat(fmt)}
                    className={`cursor-pointer rounded-[10px] border py-2 text-xs font-semibold uppercase transition-colors ${
                      targetFormat === fmt
                        ? "border-[var(--accent-primary)] bg-[var(--accent-primary)] text-[var(--accent-primary-fg)]"
                        : "border-[var(--border-glass)] bg-[var(--bg-elevated)] text-[var(--text-primary)]"
                    }`}
                  >
                    {fmt}
                  </button>
                ))}
              </div>
            </div>

            {targetFormat !== "png" && (
              <div>
                <div className="flex items-center justify-between text-xs">
                  <label htmlFor="img-quality" className="font-medium">
                    Compression quality
                  </label>
                  <span className="font-semibold">{quality}%</span>
                </div>
                <input
                  id="img-quality"
                  type="range"
                  min={20}
                  max={100}
                  value={quality}
                  onChange={(e) => setQuality(Number(e.target.value))}
                  className="mt-2 w-full accent-emerald-500"
                />
              </div>
            )}

            {targetFormat === "jpeg" && (
              <div className="flex items-center justify-between text-xs">
                <label htmlFor="jpeg-bg" className="font-medium">
                  Background fill (for transparent PNG)
                </label>
                <input
                  id="jpeg-bg"
                  type="color"
                  value={jpegBackground}
                  onChange={(e) => setJpegBackground(e.target.value)}
                  className="h-7 w-12 cursor-pointer rounded border border-[var(--border-glass)] bg-transparent"
                />
              </div>
            )}

            {/* Resize toggle */}
            <div className="space-y-2 rounded-[12px] border border-[var(--border-glass)] p-3">
              <div className="flex items-center justify-between">
                <label htmlFor="resize-toggle" className="text-xs font-medium">
                  Resize image
                </label>
                <input
                  id="resize-toggle"
                  type="checkbox"
                  checked={resizeEnabled}
                  onChange={(e) => setResizeEnabled(e.target.checked)}
                  className="h-4 w-4 accent-emerald-500"
                />
              </div>

              {resizeEnabled && (
                <div className="grid grid-cols-[1fr_auto_1fr] items-center gap-2 pt-1">
                  <input
                    type="number"
                    aria-label="Width in pixels"
                    value={width}
                    onChange={(e) => {
                      const nextW = Number(e.target.value);
                      setWidth(nextW);
                      if (lockAspectRatio && activeInput?.width && activeInput?.height) {
                        setHeight(
                          Math.round((nextW * activeInput.height) / activeInput.width)
                        );
                      }
                    }}
                    className="w-full rounded-[8px] border border-[var(--border-strong)] bg-[var(--bg-canvas)] px-2.5 py-1.5 text-xs"
                  />
                  <button
                    type="button"
                    onClick={() => setLockAspectRatio((v) => !v)}
                    aria-label={lockAspectRatio ? "Unlock aspect ratio" : "Lock aspect ratio"}
                    className="cursor-pointer rounded-md p-1 text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
                  >
                    {lockAspectRatio ? (
                      <Lock className="h-3.5 w-3.5" aria-hidden="true" />
                    ) : (
                      <Unlock className="h-3.5 w-3.5" aria-hidden="true" />
                    )}
                  </button>
                  <input
                    type="number"
                    aria-label="Height in pixels"
                    value={height}
                    onChange={(e) => setHeight(Number(e.target.value))}
                    className="w-full rounded-[8px] border border-[var(--border-strong)] bg-[var(--bg-canvas)] px-2.5 py-1.5 text-xs"
                  />
                </div>
              )}
            </div>

            {/* Output folder */}
            <div>
              <label
                htmlFor="img-output-dir"
                className="text-xs font-medium text-[var(--text-secondary)]"
              >
                Output folder
              </label>
              <input
                id="img-output-dir"
                type="text"
                value={outputDir}
                onChange={(e) => setOutputDir(e.target.value)}
                className="mt-1.5 w-full rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-canvas)] px-3 py-2 text-xs text-[var(--text-primary)]"
              />
            </div>

            {validationError && (
              <p
                role="alert"
                className="rounded-[10px] border border-rose-500/35 bg-rose-500/12 px-3 py-2 text-xs text-rose-700 dark:text-rose-300"
              >
                {validationError}
              </p>
            )}
          </div>

          <button
            type="button"
            onClick={handleSubmit}
            className="w-full cursor-pointer rounded-[12px] bg-[var(--accent-primary)] px-4 py-3 text-sm font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90"
          >
            Convert & compress image (Demo)
          </button>
        </div>
      </div>
    </div>
  );
}
