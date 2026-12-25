import { FileText, Music } from "lucide-react";

interface StudioPlaceholderViewProps {
  kind: "audio" | "pdf";
}

export function StudioPlaceholderView({ kind }: StudioPlaceholderViewProps) {
  const isAudio = kind === "audio";
  const Icon = isAudio ? Music : FileText;

  return (
    <div className="glass-panel flex min-h-80 flex-col items-center justify-center rounded-[24px] p-8 text-center">
      <div
        className="mb-4 flex h-14 w-14 items-center justify-center rounded-2xl"
        style={{
          background: isAudio
            ? "linear-gradient(135deg, #ffb48155, #ffb48120)"
            : "linear-gradient(135deg, #ff8d9855, #ff8d9820)",
        }}
      >
        <Icon className="h-7 w-7 text-[var(--text-primary)]" aria-hidden="true" />
      </div>
      <h1 className="text-xl font-semibold">
        {isAudio ? "Audio Studio" : "PDF Studio"}
      </h1>
      <p className="mt-2 max-w-md text-sm text-[var(--text-secondary)]">
        {isAudio
          ? "Convert, compress, trim, and merge MP3, WAV, FLAC, and AAC. Scheduled for Phase 3 with FFmpeg native integration."
          : "Merge, split, reorder pages, compress, and export PDF ↔ Images. Scheduled for Phase 4 after PDF engine selection (pending MSVC)."}
      </p>
      <span className="mt-4 rounded-full border border-[var(--border-strong)] bg-[var(--bg-solid)] px-3 py-1 text-xs font-medium text-[var(--text-muted)]">
        Planned · Not yet enabled in Phase 1 prototype
      </span>
    </div>
  );
}
