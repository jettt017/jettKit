import { memo, useEffect, useRef, useState } from "react";
import { AlertTriangle, Music } from "lucide-react";
import videoGlass from "../assets/icons/video-glass.webp";
import imageGlass from "../assets/icons/image-glass.webp";
import audioGlass from "../assets/icons/audio-glass.webp";
import pdfGlass from "../assets/icons/pdf-glass.webp";
import downloadGlass from "../assets/icons/download-glass.webp";
import { resolveMediaUrl } from "../services/mediaUrl";
import { thumbnailService } from "../services/thumbnailService";
import type {
  HistoryItem,
  JobItem,
  JobOperation,
  ThumbnailKind,
} from "../services/types";

export const OPERATION_META: Record<
  JobOperation,
  {
    label: string;
    iconSrc: string;
    bannerClass: string;
    thumbGradient: string;
    selectedRowClass: string;
  }
> = {
  video_compress: {
    label: "Video Studio",
    iconSrc: videoGlass,
    bannerClass: "studio-banner-video",
    thumbGradient:
      "from-violet-500/35 via-indigo-400/25 to-amber-400/30 dark:from-violet-500/30 dark:via-indigo-500/20 dark:to-amber-500/20",
    selectedRowClass:
      "bg-violet-500/10 dark:bg-violet-400/12",
  },
  video_convert: {
    label: "Video Studio",
    iconSrc: videoGlass,
    bannerClass: "studio-banner-video",
    thumbGradient:
      "from-violet-500/35 via-indigo-400/25 to-amber-400/30 dark:from-violet-500/30 dark:via-indigo-500/20 dark:to-amber-500/20",
    selectedRowClass:
      "bg-violet-500/10 dark:bg-violet-400/12",
  },
  video_trim: {
    label: "Video Studio",
    iconSrc: videoGlass,
    bannerClass: "studio-banner-video",
    thumbGradient:
      "from-violet-500/35 via-indigo-400/25 to-amber-400/30 dark:from-violet-500/30 dark:via-indigo-500/20 dark:to-amber-500/20",
    selectedRowClass:
      "bg-violet-500/10 dark:bg-violet-400/12",
  },
  video_merge: {
    label: "Video Studio",
    iconSrc: videoGlass,
    bannerClass: "studio-banner-video",
    thumbGradient:
      "from-violet-500/35 via-indigo-400/25 to-amber-400/30 dark:from-violet-500/30 dark:via-indigo-500/20 dark:to-amber-500/20",
    selectedRowClass:
      "bg-violet-500/10 dark:bg-violet-400/12",
  },
  video_extract_audio: {
    label: "Video Studio",
    iconSrc: videoGlass,
    bannerClass: "studio-banner-video",
    thumbGradient:
      "from-violet-500/35 via-indigo-400/25 to-amber-400/30 dark:from-violet-500/30 dark:via-indigo-500/20 dark:to-amber-500/20",
    selectedRowClass:
      "bg-violet-500/10 dark:bg-violet-400/12",
  },
  image_convert: {
    label: "Image Studio",
    iconSrc: imageGlass,
    bannerClass: "studio-banner-image",
    thumbGradient:
      "from-emerald-400/35 via-teal-400/25 to-sky-400/30 dark:from-emerald-500/28 dark:via-teal-500/20 dark:to-sky-500/22",
    selectedRowClass:
      "bg-emerald-500/10 dark:bg-emerald-400/12",
  },
  audio_convert: {
    label: "Audio Studio",
    iconSrc: audioGlass,
    bannerClass: "studio-banner-audio",
    thumbGradient:
      "from-amber-400/35 via-orange-400/25 to-sky-400/25 dark:from-amber-500/28 dark:via-orange-500/20 dark:to-sky-500/20",
    selectedRowClass:
      "bg-amber-500/10 dark:bg-amber-400/12",
  },
  audio_compress: {
    label: "Audio Studio",
    iconSrc: audioGlass,
    bannerClass: "studio-banner-audio",
    thumbGradient:
      "from-amber-400/35 via-orange-400/25 to-sky-400/25 dark:from-amber-500/28 dark:via-orange-500/20 dark:to-sky-500/20",
    selectedRowClass:
      "bg-amber-500/10 dark:bg-amber-400/12",
  },
  audio_trim: {
    label: "Audio Studio",
    iconSrc: audioGlass,
    bannerClass: "studio-banner-audio",
    thumbGradient:
      "from-amber-400/35 via-orange-400/25 to-sky-400/25 dark:from-amber-500/28 dark:via-orange-500/20 dark:to-sky-500/20",
    selectedRowClass:
      "bg-amber-500/10 dark:bg-amber-400/12",
  },
  audio_merge: {
    label: "Audio Studio",
    iconSrc: audioGlass,
    bannerClass: "studio-banner-audio",
    thumbGradient:
      "from-amber-400/35 via-orange-400/25 to-sky-400/25 dark:from-amber-500/28 dark:via-orange-500/20 dark:to-sky-500/20",
    selectedRowClass:
      "bg-amber-500/10 dark:bg-amber-400/12",
  },
  pdf_merge: {
    label: "PDF Studio",
    iconSrc: pdfGlass,
    bannerClass: "studio-banner-pdf",
    thumbGradient:
      "from-rose-400/35 via-pink-400/25 to-violet-400/25 dark:from-rose-500/28 dark:via-pink-500/20 dark:to-violet-500/20",
    selectedRowClass:
      "bg-rose-500/10 dark:bg-rose-400/12",
  },
  pdf_split: {
    label: "PDF Studio",
    iconSrc: pdfGlass,
    bannerClass: "studio-banner-pdf",
    thumbGradient:
      "from-rose-400/35 via-pink-400/25 to-violet-400/25 dark:from-rose-500/28 dark:via-pink-500/20 dark:to-violet-500/20",
    selectedRowClass:
      "bg-rose-500/10 dark:bg-rose-400/12",
  },
  pdf_reorder: {
    label: "PDF Studio",
    iconSrc: pdfGlass,
    bannerClass: "studio-banner-pdf",
    thumbGradient:
      "from-rose-400/35 via-pink-400/25 to-violet-400/25 dark:from-rose-500/28 dark:via-pink-500/20 dark:to-violet-500/20",
    selectedRowClass:
      "bg-rose-500/10 dark:bg-rose-400/12",
  },
  pdf_rotate: {
    label: "PDF Studio",
    iconSrc: pdfGlass,
    bannerClass: "studio-banner-pdf",
    thumbGradient:
      "from-rose-400/35 via-pink-400/25 to-violet-400/25 dark:from-rose-500/28 dark:via-pink-500/20 dark:to-violet-500/20",
    selectedRowClass:
      "bg-rose-500/10 dark:bg-rose-400/12",
  },
  pdf_images_to_pdf: {
    label: "PDF Studio",
    iconSrc: pdfGlass,
    bannerClass: "studio-banner-pdf",
    thumbGradient:
      "from-rose-400/35 via-pink-400/25 to-violet-400/25 dark:from-rose-500/28 dark:via-pink-500/20 dark:to-violet-500/20",
    selectedRowClass:
      "bg-rose-500/10 dark:bg-rose-400/12",
  },
  pdf_to_images: {
    label: "PDF Studio",
    iconSrc: pdfGlass,
    bannerClass: "studio-banner-pdf",
    thumbGradient:
      "from-rose-400/35 via-pink-400/25 to-violet-400/25 dark:from-rose-500/28 dark:via-pink-500/20 dark:to-violet-500/20",
    selectedRowClass:
      "bg-rose-500/10 dark:bg-rose-400/12",
  },
  pdf_compress: {
    label: "PDF Studio",
    iconSrc: pdfGlass,
    bannerClass: "studio-banner-pdf",
    thumbGradient:
      "from-rose-400/35 via-pink-400/25 to-violet-400/25 dark:from-rose-500/28 dark:via-pink-500/20 dark:to-violet-500/20",
    selectedRowClass:
      "bg-rose-500/10 dark:bg-rose-400/12",
  },
  media_download: {
    label: "Downloader",
    iconSrc: downloadGlass,
    bannerClass: "studio-banner-downloader",
    thumbGradient:
      "from-sky-400/35 via-cyan-400/25 to-indigo-400/25 dark:from-sky-500/28 dark:via-cyan-500/20 dark:to-indigo-500/20",
    selectedRowClass:
      "bg-sky-500/10 dark:bg-sky-400/12",
  },
};

export function inferOperationFromLabel(
  label: string,
  outputName?: string
): JobOperation {
  const text = `${label} ${outputName ?? ""}`.toLowerCase();
  if (text.includes("video") || text.endsWith(".mp4") || text.endsWith(".mkv")) {
    return "video_compress";
  }
  if (text.includes("audio") || text.endsWith(".mp3") || text.endsWith(".wav") || text.endsWith(".flac")) {
    return "audio_convert";
  }
  if (text.includes("pdf") || text.endsWith(".pdf")) {
    return "pdf_merge";
  }
  if (text.includes("download")) {
    return "media_download";
  }
  return "image_convert";
}

interface OperationGlassIconProps {
  operation: JobOperation;
  size?: "sm" | "md" | "lg";
  className?: string;
}

export function OperationGlassIcon({
  operation,
  size = "md",
  className = "",
}: OperationGlassIconProps) {
  const meta = OPERATION_META[operation];
  const sizeClass =
    size === "sm"
      ? "h-8 w-8"
      : size === "lg"
        ? "h-12 w-12"
        : "h-10 w-10";

  return (
    <img
      src={meta.iconSrc}
      alt=""
      aria-hidden="true"
      className={`${sizeClass} shrink-0 object-contain select-none ${className}`}
      draggable={false}
    />
  );
}

export function joinFilePath(dir: string, fileName: string): string {
  const cleanDir = dir.trim().replace(/[\\/]+$/, "");
  const cleanName = fileName.trim().replace(/^[\\/]+/, "");
  if (!cleanDir || !cleanName) return "";
  return `${cleanDir}\\${cleanName}`;
}

export function inferThumbnailKind(
  operation: JobOperation,
  fileName?: string
): ThumbnailKind {
  const lower = (fileName ?? "").toLowerCase();
  if (/\.(mp4|mov|mkv|webm|avi|m4v)$/.test(lower)) return "video";
  if (/\.(png|jpe?g|webp|avif|gif|bmp)$/.test(lower)) return "image";
  if (/\.(mp3|wav|flac|m4a|ogg|opus|aac)$/.test(lower)) return "audio";
  if (/\.pdf$/.test(lower)) return "pdf";

  if (operation === "video_extract_audio" || operation.startsWith("audio_")) {
    return "audio";
  }
  if (operation.startsWith("video_")) return "video";
  if (operation === "image_convert" || operation === "pdf_to_images") return "image";
  if (operation.startsWith("pdf_")) return "pdf";
  if (operation === "media_download") return "download";
  return "auto";
}

export function resolveHistoryMediaPath(item: HistoryItem): string {
  if (item.outputPath && item.outputPath.trim()) {
    return item.outputPath.trim();
  }
  return joinFilePath(item.outputDir, item.outputName);
}

export interface QueueMediaPreviewTarget {
  sourcePath: string | null;
  directThumbPath: string | null;
  kind: ThumbnailKind;
}

export function resolveQueueMediaPreview(job: JobItem): QueueMediaPreviewTarget {
  // Completed jobs prioritize the output file so History and Queue stay consistent.
  if (job.status === "completed") {
    const outPath =
      job.outputPath?.trim() ||
      (job.outputDir && job.outputName
        ? joinFilePath(job.outputDir, job.outputName)
        : "");
    if (outPath) {
      return {
        sourcePath: outPath,
        directThumbPath: job.thumbnailPath?.trim() || null,
        kind: inferThumbnailKind(job.operation, job.outputName),
      };
    }
  }

  // Active / queued / failed / cancelled downloader jobs use the cached analysis thumbnail.
  if (job.operation === "media_download") {
    return {
      sourcePath: null,
      directThumbPath: job.thumbnailPath?.trim() || null,
      kind: inferThumbnailKind(job.operation, job.outputName),
    };
  }

  // Local studio jobs preview the source media file.
  const srcPath = job.sourcePath?.trim() || null;
  return {
    sourcePath: srcPath,
    directThumbPath: null,
    kind: inferThumbnailKind(job.operation, job.sourceName || job.outputName),
  };
}

export interface MediaThumbnailProps {
  sourcePath?: string | null;
  directThumbPath?: string | null;
  operation: JobOperation;
  kind?: ThumbnailKind;
  fileExists?: boolean;
  maxWidth?: number;
  maxHeight?: number;
  showOperationBadge?: boolean;
  missingLabel?: string;
  className?: string;
  iconSize?: "sm" | "md" | "lg";
}

export const MediaThumbnail = memo(function MediaThumbnail({
  sourcePath,
  directThumbPath,
  operation,
  kind,
  fileExists = true,
  maxWidth = 320,
  maxHeight = 180,
  showOperationBadge = true,
  missingLabel,
  className = "",
  iconSize = "sm",
}: MediaThumbnailProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const [isVisible, setIsVisible] = useState(
    () => typeof IntersectionObserver === "undefined"
  );
  const [resolvedSrc, setResolvedSrc] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [imgError, setImgError] = useState(false);

  const meta = OPERATION_META[operation];
  const resolvedKind = kind ?? inferThumbnailKind(operation);
  const cleanSource = fileExists ? (sourcePath?.trim() || "") : "";
  const cleanDirect = fileExists ? (directThumbPath?.trim() || "") : "";

  useEffect(() => {
    if (isVisible) return;
    const node = containerRef.current;
    if (!node || typeof IntersectionObserver === "undefined") {
      setIsVisible(true);
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) {
          setIsVisible(true);
          observer.disconnect();
        }
      },
      { rootMargin: "120px" }
    );
    observer.observe(node);
    return () => observer.disconnect();
  }, [isVisible]);

  useEffect(() => {
    setImgError(false);

    // Never display cached or generated previews when the file is known to be missing.
    if (!fileExists) {
      setResolvedSrc(null);
      setLoading(false);
      return;
    }

    if (!isVisible) return;

    let active = true;
    const directUrl = cleanDirect ? resolveMediaUrl(cleanDirect) : null;

    if (!cleanSource) {
      setResolvedSrc(directUrl);
      setLoading(false);
      return;
    }

    setLoading(true);
    void thumbnailService
      .getLocalThumbnail(cleanSource, {
        kind: resolvedKind,
        maxWidth,
        maxHeight,
      })
      .then((res) => {
        if (!active) return;
        if (res.status === "ready" && res.src) {
          setResolvedSrc(res.src);
        } else {
          setResolvedSrc(directUrl);
        }
      })
      .catch(() => {
        if (!active) return;
        setResolvedSrc(directUrl);
      })
      .finally(() => {
        if (active) setLoading(false);
      });

    return () => {
      active = false;
    };
  }, [fileExists, isVisible, cleanSource, cleanDirect, resolvedKind, maxWidth, maxHeight]);

  if (!fileExists) {
    return (
      <div
        ref={containerRef}
        className={`relative flex shrink-0 flex-col items-center justify-center gap-1.5 overflow-hidden border border-amber-500/30 bg-amber-500/10 text-center ${className}`}
      >
        <AlertTriangle
          className={
            missingLabel
              ? "h-8 w-8 text-amber-600 dark:text-amber-400"
              : "h-4 w-4 text-amber-600 dark:text-amber-400"
          }
          aria-hidden="true"
        />
        {missingLabel && (
          <span className="px-2 text-[12px] font-medium text-amber-800 dark:text-amber-300">
            {missingLabel}
          </span>
        )}
      </div>
    );
  }

  const showImage = Boolean(resolvedSrc) && !imgError;

  return (
    <div
      ref={containerRef}
      className={`relative flex shrink-0 items-center justify-center overflow-hidden border border-[var(--border-subtle)] bg-gradient-to-br ${meta.thumbGradient} ${className}`}
    >
      {showImage ? (
        <img
          src={resolvedSrc!}
          alt=""
          aria-hidden="true"
          loading="lazy"
          decoding="async"
          onError={() => setImgError(true)}
          className="h-full w-full object-cover"
        />
      ) : loading ? (
        <div
          aria-hidden="true"
          className="h-full w-full animate-pulse bg-[var(--bg-elevated)]/70"
        />
      ) : resolvedKind === "audio" ? (
        <div className="flex flex-col items-center justify-center gap-1 text-[var(--text-primary)]/80">
          <Music
            className={iconSize === "lg" ? "h-7 w-7" : "h-4 w-4"}
            aria-hidden="true"
          />
          <div className="flex items-end gap-0.5" aria-hidden="true">
            <span className="h-1.5 w-0.5 rounded-full bg-current opacity-60" />
            <span className="h-3 w-0.5 rounded-full bg-current opacity-85" />
            <span className="h-2 w-0.5 rounded-full bg-current opacity-70" />
            <span className="h-3.5 w-0.5 rounded-full bg-current opacity-90" />
            <span className="h-1.5 w-0.5 rounded-full bg-current opacity-60" />
          </div>
        </div>
      ) : (
        <OperationGlassIcon
          operation={operation}
          size={iconSize}
          className={
            iconSize === "lg"
              ? "h-14 w-14 drop-shadow-md"
              : iconSize === "md"
                ? "h-8 w-8 drop-shadow-xs"
                : "h-6 w-6"
          }
        />
      )}

      {showOperationBadge && showImage && (
        <span
          aria-hidden="true"
          className="pointer-events-none absolute right-1 bottom-1 flex h-5 w-5 items-center justify-center rounded-md border border-white/25 bg-black/55 backdrop-blur-xs"
        >
          <OperationGlassIcon
            operation={operation}
            size="sm"
            className="h-3.5 w-3.5"
          />
        </span>
      )}
    </div>
  );
});
