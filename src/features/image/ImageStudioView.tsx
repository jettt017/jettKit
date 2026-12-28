import { useEffect, useRef, useState } from "react";
import {
  AlertTriangle,
  ArrowDown,
  FolderOpen,
  Image as ImageIcon,
  Layers,
  Loader2,
  Lock,
  Maximize2,
  MoveHorizontal,
  RefreshCw,
  Sparkles,
  Trash2,
  Unlock,
  Upload,
  ZoomIn,
  ZoomOut,
} from "lucide-react";
import imageGlassIcon from "../../assets/icons/image-glass.webp";
import { formatBytes, getJettKitService } from "../../services";
import { resolveMediaUrl } from "../../services/mediaUrl";
import type {
  ImageJobOptions,
  ImagePreviewResult,
  InspectedInput,
} from "../../services/types";

interface ImageStudioViewProps {
  activeInput: InspectedInput | null;
  defaultOutputDir: string;
  onSelectInput: (input: InspectedInput | null) => void;
  onEnqueueImageJob: (input: InspectedInput, options: ImageJobOptions) => void;
}

type ImageMode = "convert" | "compress" | "resize";

export function ImageStudioView({
  activeInput,
  defaultOutputDir,
  onSelectInput,
  onEnqueueImageJob,
}: ImageStudioViewProps) {
  const service = getJettKitService();
  const isNative = service.mode === "native";
  const fileRef = useRef<HTMLInputElement>(null);

  const [objectUrl, setObjectUrl] = useState<string | null>(null);
  const [isDragging, setIsDragging] = useState(false);
  const [mode, setMode] = useState<ImageMode>("convert");
  const [targetFormat, setTargetFormat] = useState<"webp" | "jpeg" | "png">("webp");
  const [quality, setQuality] = useState(82);
  const [resizeEnabled, setResizeEnabled] = useState(false);
  const [width, setWidth] = useState(activeInput?.width ?? 2560);
  const [height, setHeight] = useState(activeInput?.height ?? 1440);
  const [lockAspectRatio, setLockAspectRatio] = useState(true);
  const [jpegBackground, setJpegBackground] = useState("#FFFFFF");
  const [outputDir, setOutputDir] = useState(defaultOutputDir);
  const [validationError, setValidationError] = useState<string | null>(null);

  // Preview comparison & zoom state
  const [comparePosition, setComparePosition] = useState(50);
  const [zoomPct, setZoomPct] = useState(100);
  const [previewReady, setPreviewReady] = useState(true);
  const [imageLoadError, setImageLoadError] = useState(false);

  // Real Rust-encoded preview state
  const [isDraggingQuality, setIsDraggingQuality] = useState(false);
  const [previewResult, setPreviewResult] = useState<ImagePreviewResult | null>(null);
  const [previewLoading, setPreviewLoading] = useState(false);
  const [previewError, setPreviewError] = useState<string | null>(null);
  const previewReqIdRef = useRef(0);

  const mediaSrc = resolveMediaUrl(activeInput?.path, objectUrl);
  const previewSrc = previewResult?.previewPath
    ? resolveMediaUrl(previewResult.previewPath)
    : null;

  useEffect(() => {
    setImageLoadError(false);
    setPreviewResult(null);
    setPreviewError(null);
  }, [activeInput?.id, mediaSrc]);

  // Debounced real Rust image encoding preview (350ms settle, 300ms low-res while dragging)
  useEffect(() => {
    if (!isNative || !service.previewImageEncode || !activeInput?.path) {
      setPreviewResult(null);
      setPreviewLoading(false);
      setPreviewError(null);
      return;
    }

    const effectiveResize = resizeEnabled || mode === "resize";
    if (effectiveResize && (width < 16 || height < 16)) {
      return;
    }

    const reqId = ++previewReqIdRef.current;
    setPreviewLoading(true);
    setPreviewError(null);

    const delayMs = isDraggingQuality ? 300 : 350;
    const timer = window.setTimeout(() => {
      void service
        .previewImageEncode?.(activeInput.path, {
          targetFormat,
          quality,
          resizeEnabled: effectiveResize,
          width: effectiveResize ? width : undefined,
          height: effectiveResize ? height : undefined,
          lockAspectRatio,
          jpegBackground: targetFormat === "jpeg" ? jpegBackground : undefined,
          maxPreviewEdge: isDraggingQuality ? 800 : undefined,
        })
        .then((res) => {
          if (previewReqIdRef.current !== reqId) return;
          setPreviewResult(res);
          setPreviewLoading(false);
          setPreviewError(null);
        })
        .catch((err) => {
          if (previewReqIdRef.current !== reqId) return;
          setPreviewLoading(false);
          setPreviewError(
            err instanceof Error ? err.message : "Failed to generate encoded preview."
          );
        });
    }, delayMs);

    return () => {
      window.clearTimeout(timer);
    };
  }, [
    isNative,
    service,
    activeInput?.path,
    targetFormat,
    quality,
    resizeEnabled,
    mode,
    width,
    height,
    lockAspectRatio,
    jpegBackground,
    isDraggingQuality,
  ]);

  useEffect(() => {
    setOutputDir(defaultOutputDir);
  }, [defaultOutputDir]);

  useEffect(() => {
    if (activeInput?.width) setWidth(activeInput.width);
    if (activeInput?.height) setHeight(activeInput.height);
    setValidationError(null);
  }, [activeInput?.id, activeInput?.width, activeInput?.height]);

  useEffect(() => {
    return () => {
      if (objectUrl) URL.revokeObjectURL(objectUrl);
    };
  }, [objectUrl]);

  const handleFileChange = async (file: File) => {
    const inspected = await service.inspectFile(file);
    if (inspected.kind !== "image") {
      setValidationError(
        `Unsupported file "${file.name}". Please select a PNG, JPEG, WebP, or AVIF image.`
      );
      return;
    }
    if (objectUrl) URL.revokeObjectURL(objectUrl);
    setObjectUrl(URL.createObjectURL(file));
    onSelectInput(inspected);
    setPreviewReady(true);
    setValidationError(null);
  };

  const handleBrowseClick = async () => {
    if (isNative && service.pickImageFile && service.inspectPath) {
      try {
        const pickedPath = await service.pickImageFile();
        if (!pickedPath) return;
        const inspected = await service.inspectPath(pickedPath);
        if (inspected.kind !== "image") {
          setValidationError(
            `Unsupported file "${inspected.name}". Please select a PNG, JPEG, or WebP image.`
          );
          return;
        }
        if (objectUrl) {
          URL.revokeObjectURL(objectUrl);
          setObjectUrl(null);
        }
        onSelectInput(inspected);
        setPreviewReady(true);
        setValidationError(null);
      } catch (err) {
        setValidationError(
          err instanceof Error ? err.message : "Failed to inspect selected image."
        );
      }
      return;
    }
    fileRef.current?.click();
  };

  const handleLoadSample = () => {
    if (objectUrl) {
      URL.revokeObjectURL(objectUrl);
      setObjectUrl(null);
    }
    const sample = service.createDemoInput("image");
    onSelectInput(sample);
    setPreviewReady(true);
    setValidationError(null);
  };

  const handleRemove = () => {
    if (objectUrl) {
      URL.revokeObjectURL(objectUrl);
      setObjectUrl(null);
    }
    onSelectInput(null);
    setValidationError(null);
  };

  const options: ImageJobOptions = {
    targetFormat,
    quality,
    resizeEnabled: resizeEnabled || mode === "resize",
    width,
    height,
    lockAspectRatio,
    jpegBackground,
    outputDir,
  };

  const estimatedBytes = activeInput
    ? service.estimateImageOutputBytes(activeInput, options)
    : 0;

  const hasExactPreviewSize = Boolean(previewResult && !previewResult.isScaled);
  const displayedOutputBytes = hasExactPreviewSize
    ? previewResult!.previewBytes
    : estimatedBytes;

  const savingsPct =
    activeInput && activeInput.sizeBytes > 0
      ? Math.round(((activeInput.sizeBytes - displayedOutputBytes) / activeInput.sizeBytes) * 100)
      : 0;

  const handleSubmit = () => {
    if (!activeInput) {
      setValidationError(
        isNative ? "Select an image first." : "Select an image or load the sample PNG first."
      );
      return;
    }
    if (!outputDir.trim()) {
      setValidationError("Output folder cannot be empty.");
      return;
    }
    if ((resizeEnabled || mode === "resize") && (width < 16 || height < 16)) {
      setValidationError("Resize dimensions must be at least 16 × 16 px.");
      return;
    }
    setValidationError(null);
    onEnqueueImageJob(activeInput, options);
  };

  const actionLabel =
    mode === "convert"
      ? "Convert image"
      : mode === "compress"
        ? "Compress image"
        : "Resize image";

  return (
    <div className="space-y-4">
      <input
        ref={fileRef}
        type="file"
        accept="image/*,.png,.jpg,.jpeg,.webp,.avif"
        className="hidden"
        onChange={(e) => {
          const file = e.target.files?.[0];
          if (file) void handleFileChange(file);
          e.target.value = "";
        }}
      />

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
            const file = e.dataTransfer.files?.[0];
            if (file) void handleFileChange(file);
          }}
          className={`studio-banner-image flex min-h-[340px] flex-col items-center justify-center rounded-[24px] p-8 text-center transition-all ${
            isDragging ? "ring-2 ring-emerald-500 ring-offset-2 ring-offset-[var(--bg-canvas)]" : ""
          }`}
        >
          <img
            src={imageGlassIcon}
            alt=""
            aria-hidden="true"
            className="h-24 w-24 select-none object-contain drop-shadow-[0_12px_20px_rgba(16,185,129,0.18)]"
          />
          <h2 className="mt-4 text-[24px] font-bold tracking-tight text-[var(--text-primary)]">
            Drop an image to convert or compress
          </h2>
          <p className="mt-1.5 max-w-md text-[14px] text-[var(--text-secondary)]">
            Convert PNG, JPEG, and WebP locally with live size estimates. Original files are never overwritten.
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
              onClick={() => void handleBrowseClick()}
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
                <Sparkles className="h-4 w-4 text-emerald-500" aria-hidden="true" />
                <span>Load sample PNG (Demo)</span>
              </button>
            )}
          </div>
        </section>
      ) : (
        <>
          {/* 1. File Summary Banner (Video.png order) */}
          <section className="studio-banner-image flex flex-wrap items-center justify-between gap-4 rounded-[20px] px-5 py-4">
            <div className="flex min-w-0 items-center gap-4">
              <img
                src={imageGlassIcon}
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
                  {activeInput.name.split(".").pop()?.toUpperCase() ?? "PNG"} ·{" "}
                  {activeInput.width ?? 2560} × {activeInput.height ?? 1440} ·{" "}
                  {formatBytes(activeInput.sizeBytes)}
                  {activeInput.hasAlpha ? " · Alpha" : ""}
                </p>
              </div>
            </div>

            <div className="flex shrink-0 items-center gap-2">
              <button
                type="button"
                onClick={() => void handleBrowseClick()}
                className="inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-surface)]/90 px-3.5 text-[13px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-surface)]"
              >
                <RefreshCw className="h-3.5 w-3.5" aria-hidden="true" />
                <span>Replace</span>
              </button>
              <button
                type="button"
                onClick={handleRemove}
                aria-label="Remove image"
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
            aria-label="Image operations"
            className="studio-card grid grid-cols-3 gap-1.5 rounded-[16px] p-1.5"
          >
            {(
              [
                ["convert", "Convert", RefreshCw],
                ["compress", "Compress", Layers],
                ["resize", "Resize", Maximize2],
              ] as const
            ).map(([id, label, Icon]) => {
              const active = mode === id;
              return (
                <button
                  key={id}
                  role="tab"
                  type="button"
                  aria-selected={active}
                  onClick={() => {
                    setMode(id);
                    if (id === "resize") setResizeEnabled(true);
                  }}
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

          {/* 3. Main Workspace: Comparison Preview + 360px Output Panel */}
          <div className="grid grid-cols-1 gap-4 min-[880px]:grid-cols-[minmax(0,1fr)_360px]">
            {/* Left: Comparison Canvas */}
            <div className="studio-card flex flex-col justify-between rounded-[20px] p-4">
              <div className="relative h-[380px] w-full overflow-hidden rounded-[16px] border border-[var(--border-subtle)] bg-[radial-gradient(#94a3b833_1px,transparent_1px)] [background-size:14px_14px]">
                {/* Base Layer: Original */}
                <div
                  className="absolute inset-0 flex items-center justify-center transition-transform duration-150"
                  style={{
                    transform: `scale(${zoomPct / 100})`,
                    clipPath: previewReady
                      ? `inset(0 ${100 - comparePosition}% 0 0)`
                      : undefined,
                  }}
                >
                  {mediaSrc && !imageLoadError ? (
                    <img
                      src={mediaSrc}
                      alt={`Original ${activeInput.name}`}
                      onError={() => setImageLoadError(true)}
                      className="h-full w-full object-contain"
                    />
                  ) : (
                    <div className="flex h-full w-full flex-col items-center justify-center bg-gradient-to-br from-emerald-500/35 via-sky-500/30 to-indigo-500/35 p-6 text-center">
                      <ImageIcon className="h-12 w-12 text-[var(--text-primary)] opacity-80" aria-hidden="true" />
                      <p className="mt-3 text-[16px] font-bold text-[var(--text-primary)]">
                        {activeInput.name}
                      </p>
                      <p className="mt-1 text-[13px] text-[var(--text-secondary)]">
                        {imageLoadError
                          ? "Preview unavailable for this image format"
                          : `Original · ${activeInput.width ?? 2560} × ${activeInput.height ?? 1440} px`}
                      </p>
                    </div>
                  )}
                </div>

                {/* Top Layer: Preview (clipped by comparePosition, identical position & zoom) */}
                {previewReady && (
                  <div
                    className="absolute inset-0 flex items-center justify-center transition-transform duration-150"
                    style={{
                      transform: `scale(${zoomPct / 100})`,
                      clipPath: `inset(0 0 0 ${comparePosition}%)`,
                    }}
                  >
                    {(previewSrc || mediaSrc) && !imageLoadError ? (
                      <img
                        src={previewSrc ?? mediaSrc ?? undefined}
                        alt={`Encoded preview ${activeInput.name}`}
                        onError={() => setImageLoadError(true)}
                        className="h-full w-full object-contain"
                      />
                    ) : (
                      <div
                        className="flex h-full w-full flex-col items-center justify-center p-6 text-center"
                        style={{
                          background:
                            targetFormat === "jpeg" && activeInput.hasAlpha
                              ? jpegBackground
                              : "linear-gradient(135deg, rgba(16,185,129,0.42), rgba(56,189,248,0.36), rgba(139,92,246,0.4))",
                        }}
                      >
                        <ImageIcon className="h-12 w-12 text-[var(--text-primary)] opacity-80" aria-hidden="true" />
                        <p className="mt-3 text-[16px] font-bold text-[var(--text-primary)]">
                          {activeInput.name.replace(/\.[^.]+$/, `.${targetFormat}`)}
                        </p>
                        <p className="mt-1 text-[13px] text-[var(--text-secondary)]">
                          {imageLoadError
                            ? "Preview unavailable"
                            : `Preview (${targetFormat.toUpperCase()} · ${targetFormat === "png" ? "Lossless" : `${quality}%`})`}
                        </p>
                      </div>
                    )}
                  </div>
                )}

                {/* Labels */}
                <span className="pointer-events-none absolute left-3 top-3 rounded-lg bg-black/60 px-2.5 py-1 text-[12px] font-medium text-white backdrop-blur-xs">
                  Original
                </span>
                {previewReady && (
                  <span className="pointer-events-none absolute right-3 top-3 inline-flex items-center gap-1.5 rounded-lg bg-black/65 px-2.5 py-1 text-[12px] font-medium text-white backdrop-blur-xs">
                    {previewLoading && (
                      <Loader2 className="h-3.5 w-3.5 animate-spin" aria-hidden="true" />
                    )}
                    <span>
                      {previewLoading
                        ? `Encoding ${targetFormat.toUpperCase()}…`
                        : previewResult?.isScaled
                          ? `Low-res preview (${targetFormat.toUpperCase()} · ${previewResult.width}×${previewResult.height})`
                          : previewResult
                            ? `Actual preview (${targetFormat.toUpperCase()})`
                            : `Preview (${targetFormat.toUpperCase()})`}
                    </span>
                  </span>
                )}

                {/* Divider & Slider Handle */}
                {previewReady && (
                  <>
                    <div
                      aria-hidden="true"
                      className="pointer-events-none absolute inset-y-0 w-0.5 bg-white shadow-[0_0_8px_rgba(0,0,0,0.45)]"
                      style={{ left: `${comparePosition}%` }}
                    >
                      <div className="absolute left-1/2 top-1/2 flex h-9 w-9 -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-full bg-white text-[#111318] shadow-md">
                        <MoveHorizontal className="h-4 w-4" aria-hidden="true" />
                      </div>
                    </div>
                    <input
                      type="range"
                      aria-label="Compare original and preview"
                      min={5}
                      max={95}
                      value={comparePosition}
                      onChange={(e) => setComparePosition(Number(e.target.value))}
                      className="absolute inset-0 h-full w-full cursor-ew-resize opacity-0"
                    />
                  </>
                )}

                {/* Bottom Zoom Controls */}
                <div className="absolute bottom-3 left-3 z-10 flex items-center gap-1 rounded-[10px] bg-black/60 px-2 py-1 text-[12px] font-medium text-white backdrop-blur-xs">
                  <button
                    type="button"
                    onClick={() => setZoomPct((z) => Math.max(50, z - 25))}
                    aria-label="Zoom out"
                    className="cursor-pointer rounded p-1 hover:bg-white/15"
                  >
                    <ZoomOut className="h-3.5 w-3.5" aria-hidden="true" />
                  </button>
                  <span className="min-w-[42px] text-center">{zoomPct}%</span>
                  <button
                    type="button"
                    onClick={() => setZoomPct((z) => Math.min(200, z + 25))}
                    aria-label="Zoom in"
                    className="cursor-pointer rounded p-1 hover:bg-white/15"
                  >
                    <ZoomIn className="h-3.5 w-3.5" aria-hidden="true" />
                  </button>
                </div>

                <button
                  type="button"
                  onClick={() => setPreviewReady((v) => !v)}
                  className="absolute bottom-3 right-3 z-10 cursor-pointer rounded-[10px] bg-black/60 px-2.5 py-1.5 text-[12px] font-medium text-white backdrop-blur-xs hover:bg-black/75"
                >
                  {previewReady ? "Original only" : "Compare preview"}
                </button>
              </div>

              {activeInput.hasAlpha && targetFormat === "jpeg" && (
                <div
                  role="alert"
                  className="mt-3 flex items-start gap-2.5 rounded-[12px] border border-amber-500/35 bg-amber-500/12 p-3 text-[13px] text-amber-900 dark:text-amber-200"
                >
                  <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
                  <div>
                    <p className="font-semibold">Transparency will be flattened</p>
                    <p className="mt-0.5 text-[12px] opacity-90">
                      JPEG does not support alpha transparency. Transparent areas will be filled with{" "}
                      {jpegBackground}. Switch to WebP or PNG to preserve transparency.
                    </p>
                  </div>
                </div>
              )}
            </div>

            {/* Right: Output Panel (360px) */}
            <aside className="studio-card flex flex-col justify-between gap-5 rounded-[20px] p-5">
              <div className="space-y-4">
                {/* Format Selector */}
                <div className="grid grid-cols-3 gap-2">
                  {(["webp", "jpeg", "png"] as const).map((fmt) => (
                    <button
                      key={fmt}
                      type="button"
                      onClick={() => setTargetFormat(fmt)}
                      className={`inline-flex h-10 cursor-pointer items-center justify-center rounded-[11px] border text-[13px] font-semibold uppercase transition-colors ${
                        targetFormat === fmt
                          ? "border-[var(--accent-primary)] bg-[var(--accent-primary)] text-[var(--accent-primary-fg)]"
                          : "border-[var(--border-subtle)] bg-[var(--bg-canvas)] text-[var(--text-primary)] hover:bg-[var(--bg-elevated)]"
                      }`}
                    >
                      {fmt}
                    </button>
                  ))}
                </div>

                {/* Quality Slider (lossy encoders only) */}
                {targetFormat !== "png" ? (
                  <div>
                    <div className="flex items-center justify-between text-[14px]">
                      <label htmlFor="img-quality" className="font-medium text-[var(--text-primary)]">
                        Quality
                      </label>
                      <span className="font-semibold text-[var(--text-primary)]">{quality}%</span>
                    </div>
                    <input
                      id="img-quality"
                      type="range"
                      min={20}
                      max={100}
                      value={quality}
                      onPointerDown={() => setIsDraggingQuality(true)}
                      onPointerUp={() => setIsDraggingQuality(false)}
                      onPointerCancel={() => setIsDraggingQuality(false)}
                      onBlur={() => setIsDraggingQuality(false)}
                      onChange={(e) => setQuality(Number(e.target.value))}
                      className="mt-2 h-1.5 w-full cursor-pointer accent-emerald-500"
                    />
                  </div>
                ) : (
                  <p className="rounded-[10px] bg-[var(--bg-elevated)] px-3 py-2 text-[13px] text-[var(--text-secondary)]">
                    PNG uses lossless compression. Quality slider applies to WebP and JPEG.
                  </p>
                )}

                {/* JPEG Background Fill */}
                {targetFormat === "jpeg" && (
                  <div className="flex items-center justify-between text-[13px]">
                    <label htmlFor="jpeg-bg" className="font-medium text-[var(--text-secondary)]">
                      Alpha background fill
                    </label>
                    <input
                      id="jpeg-bg"
                      type="color"
                      value={jpegBackground}
                      onChange={(e) => setJpegBackground(e.target.value)}
                      className="h-8 w-12 cursor-pointer rounded-md border border-[var(--border-subtle)] bg-transparent"
                    />
                  </div>
                )}

                {/* Dimensions */}
                <div className="space-y-2">
                  <div className="flex items-center justify-between">
                    <label htmlFor="img-resize-toggle" className="text-[14px] font-medium text-[var(--text-primary)]">
                      Dimensions
                    </label>
                    <div className="flex items-center gap-2">
                      <button
                        type="button"
                        onClick={() => setLockAspectRatio((v) => !v)}
                        aria-label={lockAspectRatio ? "Unlock aspect ratio" : "Lock aspect ratio"}
                        className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
                      >
                        {lockAspectRatio ? (
                          <Lock className="h-3.5 w-3.5" aria-hidden="true" />
                        ) : (
                          <Unlock className="h-3.5 w-3.5" aria-hidden="true" />
                        )}
                      </button>
                      <input
                        id="img-resize-toggle"
                        type="checkbox"
                        checked={resizeEnabled || mode === "resize"}
                        onChange={(e) => setResizeEnabled(e.target.checked)}
                        className="h-4 w-4 accent-emerald-500"
                      />
                    </div>
                  </div>

                  <div className="grid grid-cols-[1fr_auto_1fr_auto] items-center gap-2">
                    <input
                      type="number"
                      aria-label="Width in pixels"
                      disabled={!resizeEnabled && mode !== "resize"}
                      value={width}
                      onChange={(e) => {
                        const nextW = Number(e.target.value);
                        setWidth(nextW);
                        if (lockAspectRatio && activeInput.width && activeInput.height) {
                          setHeight(Math.round((nextW * activeInput.height) / activeInput.width));
                        }
                      }}
                      className="w-full rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-2 text-[14px] disabled:opacity-55"
                    />
                    <span className="text-[13px] text-[var(--text-muted)]">×</span>
                    <input
                      type="number"
                      aria-label="Height in pixels"
                      disabled={!resizeEnabled && mode !== "resize"}
                      value={height}
                      onChange={(e) => setHeight(Number(e.target.value))}
                      className="w-full rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-2 text-[14px] disabled:opacity-55"
                    />
                    <span className="text-[13px] text-[var(--text-muted)]">px</span>
                  </div>
                </div>

                {/* Original vs Encoded / Estimated Size */}
                <div className="space-y-1.5 border-y border-[var(--border-subtle)] py-3">
                  <div className="flex items-center justify-between text-[13px]">
                    <span className="text-[var(--text-secondary)]">Original size</span>
                    <span className="font-medium text-[var(--text-primary)]">
                      {formatBytes(activeInput.sizeBytes)}
                    </span>
                  </div>
                  <div className="flex items-center justify-between">
                    <span className="text-[14px] text-[var(--text-secondary)]">
                      {hasExactPreviewSize
                        ? "Actual output size"
                        : previewResult?.isScaled
                          ? "Estimated size (low-res preview)"
                          : "Estimated size"}
                    </span>
                    <div className="flex items-center gap-2">
                      <span className="text-[15px] font-bold text-[var(--text-primary)]">
                        {hasExactPreviewSize
                          ? formatBytes(displayedOutputBytes)
                          : `~${formatBytes(displayedOutputBytes)}`}
                      </span>
                      {savingsPct > 0 && (
                        <span className="inline-flex items-center gap-0.5 rounded-md bg-emerald-500/15 px-2 py-0.5 text-[12px] font-semibold text-emerald-700 dark:text-emerald-300">
                          <ArrowDown className="h-3 w-3" aria-hidden="true" />
                          <span>-{savingsPct}%</span>
                        </span>
                      )}
                      {savingsPct < 0 && (
                        <span className="inline-flex items-center gap-0.5 rounded-md bg-amber-500/15 px-2 py-0.5 text-[12px] font-semibold text-amber-700 dark:text-amber-300">
                          <span>+{Math.abs(savingsPct)}%</span>
                        </span>
                      )}
                    </div>
                  </div>
                  {previewError && (
                    <p className="text-[12px] text-amber-700 dark:text-amber-300">
                      Preview fallback: {previewError}
                    </p>
                  )}
                </div>

                {/* Output Folder */}
                <div>
                  <label htmlFor="img-output-dir" className="text-[13px] font-medium text-[var(--text-secondary)]">
                    Output folder
                  </label>
                  <div className="mt-1.5 flex items-center gap-2 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-2">
                    <FolderOpen className="h-4 w-4 shrink-0 text-[var(--text-muted)]" aria-hidden="true" />
                    <input
                      id="img-output-dir"
                      type="text"
                      value={outputDir}
                      onChange={(e) => setOutputDir(e.target.value)}
                      className="w-full bg-transparent text-[13px] text-[var(--text-primary)] focus:outline-none"
                    />
                    {isNative && service.pickOutputFolder && (
                      <button
                        type="button"
                        onClick={() => {
                          void service.pickOutputFolder?.(outputDir).then((picked) => {
                            if (picked) setOutputDir(picked);
                          });
                        }}
                        className="shrink-0 cursor-pointer rounded-md border border-[var(--border-subtle)] px-2 py-0.5 text-[12px] font-medium text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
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
                onClick={handleSubmit}
                className="inline-flex h-12 w-full cursor-pointer items-center justify-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-4 text-[14px] font-semibold text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90"
              >
                <RefreshCw className="h-4 w-4" aria-hidden="true" />
                <span>{actionLabel}</span>
              </button>
            </aside>
          </div>
        </>
      )}
    </div>
  );
}
