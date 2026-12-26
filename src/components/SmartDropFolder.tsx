import { useRef, useState } from "react";
import { Folder, Link2 } from "lucide-react";
import heroFolderWebp from "../assets/illustrations/hero-folder.webp";

interface SmartDropFolderProps {
  onFilesSelected: (files: FileList) => void;
  onBrowseNative?: () => void;
  onPasteUrlClick: () => void;
}

export function SmartDropFolder({
  onFilesSelected,
  onBrowseNative,
  onPasteUrlClick,
}: SmartDropFolderProps) {
  const [isDragging, setIsDragging] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);

  const handleDragOver = (e: React.DragEvent) => {
    e.preventDefault();
    if (!isDragging) setIsDragging(true);
  };

  const handleDragLeave = (e: React.DragEvent) => {
    if (!e.currentTarget.contains(e.relatedTarget as Node | null)) {
      setIsDragging(false);
    }
  };

  const handleDrop = (e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(false);
    if (e.dataTransfer.files && e.dataTransfer.files.length > 0) {
      onFilesSelected(e.dataTransfer.files);
    }
  };

  return (
    <section
      aria-label="Smart Drop zone"
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
      className={`smart-drop-hero relative flex h-[clamp(224px,30vh,320px)] w-full items-center overflow-hidden rounded-[20px] transition-all duration-200 ${
        isDragging
          ? "ring-2 ring-sky-400/90 border-sky-400/70"
          : ""
      }`}
    >
      {/* Left Copy & Actions */}
      <div className="relative z-10 flex w-full flex-col justify-center px-7 py-6 sm:px-10 md:w-[58%]">
        <h2 className="text-[clamp(36px,3.8vw,54px)] font-bold leading-[1.06] tracking-[-0.03em] text-[var(--text-primary)]">
          Drop files here
        </h2>
        <p className="mt-2.5 text-[clamp(17px,1.75vw,24px)] font-normal leading-snug text-[var(--text-primary)]/85">
          Images, video, audio and PDFs
        </p>

        <div className="mt-6 flex flex-wrap items-center gap-3">
          <input
            ref={inputRef}
            type="file"
            multiple
            className="hidden"
            onChange={(e) => {
              if (e.target.files && e.target.files.length > 0) {
                onFilesSelected(e.target.files);
                e.target.value = "";
              }
            }}
          />
          <button
            type="button"
            onClick={() => {
              if (onBrowseNative) {
                onBrowseNative();
              } else {
                inputRef.current?.click();
              }
            }}
            className="inline-flex h-11 cursor-pointer items-center gap-2.5 rounded-[10px] bg-[var(--accent-primary)] px-5 text-[14px] font-medium text-[var(--accent-primary-fg)] shadow-xs transition-opacity hover:opacity-90"
          >
            <Folder className="h-[17px] w-[17px]" strokeWidth={1.8} aria-hidden="true" />
            <span>Browse files</span>
          </button>

          <button
            type="button"
            onClick={onPasteUrlClick}
            className="inline-flex h-11 cursor-pointer items-center gap-2.5 rounded-[10px] border border-[var(--border-subtle)] bg-white/80 px-5 text-[14px] font-medium text-[#111318] backdrop-blur-xs transition-colors hover:bg-white dark:bg-white/10 dark:text-[#f5f6fa] dark:hover:bg-white/15"
          >
            <Link2 className="h-[17px] w-[17px]" strokeWidth={1.8} aria-hidden="true" />
            <span>Paste URL</span>
          </button>
        </div>
      </div>

      {/* Right Hero Folder Illustration (45% width area, pointer-events none) */}
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-y-0 right-0 hidden w-[45%] items-center justify-center p-4 sm:flex sm:pr-6 md:pr-8"
      >
        <img
          src={heroFolderWebp}
          alt=""
          className={`max-h-[92%] max-w-full object-contain drop-shadow-[0_18px_28px_rgba(37,99,235,0.22)] transition-transform duration-200 ${
            isDragging ? "-translate-y-1" : "translate-y-0"
          }`}
        />
      </div>
    </section>
  );
}
