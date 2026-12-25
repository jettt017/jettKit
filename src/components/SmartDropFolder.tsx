import { useRef, useState } from "react";
import { FolderOpen, Link2, Sparkles } from "lucide-react";

interface SmartDropFolderProps {
  onFilesSelected: (files: FileList) => void;
  onPasteUrlClick: () => void;
  onTrySampleImage: () => void;
}

export function SmartDropFolder({
  onFilesSelected,
  onPasteUrlClick,
  onTrySampleImage,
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
      className={`glass-panel relative overflow-hidden rounded-[24px] p-6 transition-all duration-200 sm:p-7 ${
        isDragging
          ? "ring-2 ring-sky-400/80 border-sky-400/60"
          : "hover:border-[var(--border-strong)]"
      }`}
    >
      {/* Subtle purple frosted tile accent (disabled in reduced-transparency via .ambient-decor) */}
      <div
        aria-hidden="true"
        className="ambient-decor frosted-tile-grid pointer-events-none absolute inset-0 opacity-70"
      />
      <div
        aria-hidden="true"
        className="ambient-decor pointer-events-none absolute -right-12 -top-12 h-48 w-48 rounded-full bg-[#b29aff]/20 blur-3xl"
      />

      <div className="relative flex flex-col items-start gap-6 md:flex-row md:items-center">
        {/* Layered Taski-inspired Smart Drop folder graphic */}
        <div
          className="relative flex h-28 w-36 shrink-0 select-none items-end justify-center"
          aria-hidden="true"
        >
          {/* Back folder body */}
          <div className="absolute bottom-1 left-2 h-22 w-30 rounded-2xl bg-gradient-to-br from-sky-400 to-blue-600 shadow-lg" />
          {/* Folder tab */}
          <div className="absolute left-2 top-3 h-5 w-12 rounded-t-xl bg-sky-400" />
          {/* Fanned sheets that open slightly on drag-over */}
          <div
            className={`absolute bottom-5 left-5 h-16 w-24 rounded-xl border border-white/40 bg-gradient-to-br from-[#b29aff] to-[#72b7ff] shadow-md transition-transform duration-200 ${
              isDragging ? "-translate-y-3 rotate-6" : "-translate-y-1 rotate-3"
            }`}
          />
          <div
            className={`absolute bottom-5 left-4 h-16 w-24 rounded-xl border border-white/50 bg-gradient-to-br from-[#74dab6] to-[#72b7ff] shadow-md transition-transform duration-200 ${
              isDragging ? "-translate-y-2 -rotate-3" : "translate-y-0 -rotate-2"
            }`}
          />
          {/* Front glass pocket */}
          <div
            className={`absolute bottom-1 left-2 flex h-17 w-30 flex-col justify-between rounded-2xl border border-white/40 bg-gradient-to-br from-sky-400/90 to-blue-600/95 p-3 text-white shadow-xl backdrop-blur-md transition-transform duration-200 ${
              isDragging ? "translate-y-0.5 scale-[1.02]" : ""
            }`}
          >
            <span className="text-[10px] font-semibold uppercase tracking-wider text-white/85">
              Smart Drop
            </span>
            <span className="text-xs font-medium text-white">
              {isDragging ? "Release to inspect" : "Media & PDF"}
            </span>
          </div>
        </div>

        {/* Copy and primary actions */}
        <div className="flex-1 space-y-3">
          <div>
            <h1 className="text-2xl font-semibold tracking-tight text-[var(--text-primary)] sm:text-[28px]">
              Drop files or paste a URL
            </h1>
            <p className="mt-1 max-w-xl text-sm leading-relaxed text-[var(--text-secondary)]">
              Auto-detects images, video, audio, or PDF and routes to the right
              studio. Original files stay untouched.
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2.5 pt-1">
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
              onClick={() => inputRef.current?.click()}
              className="inline-flex cursor-pointer items-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-4 py-2.5 text-sm font-medium text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90"
            >
              <FolderOpen className="h-4 w-4" aria-hidden="true" />
              <span>Browse files</span>
            </button>

            <button
              type="button"
              onClick={onPasteUrlClick}
              className="inline-flex cursor-pointer items-center gap-2 rounded-[12px] border border-[var(--border-strong)] bg-[var(--bg-solid)] px-4 py-2.5 text-sm font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)]"
            >
              <Link2 className="h-4 w-4" aria-hidden="true" />
              <span>Paste URL</span>
            </button>

            <button
              type="button"
              onClick={onTrySampleImage}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-[12px] px-3 py-2.5 text-sm font-medium text-[var(--text-secondary)] transition-colors hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
            >
              <Sparkles className="h-4 w-4 text-emerald-500" aria-hidden="true" />
              <span>Try sample PNG (Demo)</span>
            </button>
          </div>
        </div>
      </div>
    </section>
  );
}
