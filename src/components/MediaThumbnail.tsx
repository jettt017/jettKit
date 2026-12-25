import videoGlass from "../assets/icons/video-glass.webp";
import imageGlass from "../assets/icons/image-glass.webp";
import audioGlass from "../assets/icons/audio-glass.webp";
import pdfGlass from "../assets/icons/pdf-glass.webp";
import downloadGlass from "../assets/icons/download-glass.webp";
import type { JobOperation } from "../services/types";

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
