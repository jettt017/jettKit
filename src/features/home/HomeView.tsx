import {
  ArrowRight,
  Download,
  FileText,
  Film,
  FolderOpen,
  Image as ImageIcon,
  Music,
} from "lucide-react";
import { SmartDropFolder } from "../../components/SmartDropFolder";
import { StatusBadge } from "../../components/StatusBadge";
import { formatBytes } from "../../services";
import type { HistoryItem, NavRoute } from "../../services/types";

interface HomeViewProps {
  recentHistory: HistoryItem[];
  onNavigate: (route: NavRoute) => void;
  onFilesSelected: (files: FileList) => void;
  onTrySampleImage: () => void;
  onOpenFolderDemo: (dir: string) => void;
}

const QUICK_TOOLS: Array<{
  id: NavRoute;
  tag: string;
  title: string;
  description: string;
  accent: string;
  tintClass: string;
  icon: typeof Film;
}> = [
  {
    id: "video",
    tag: "01 · Video",
    title: "Video Studio",
    description: "Compress to target MB, convert MP4/WebM, trim, or extract audio.",
    accent: "#b29aff",
    tintClass: "from-[#b29aff]/18 via-transparent to-transparent",
    icon: Film,
  },
  {
    id: "image",
    tag: "02 · Image",
    title: "Image Studio",
    description: "Convert PNG to WebP/JPEG, compress quality, and resize with ratio lock.",
    accent: "#74dab6",
    tintClass: "from-[#74dab6]/18 via-transparent to-transparent",
    icon: ImageIcon,
  },
  {
    id: "pdf",
    tag: "03 · PDF",
    title: "PDF Studio",
    description: "Merge, split, reorder pages, compress, and export PDF to images.",
    accent: "#ff8d98",
    tintClass: "from-[#ff8d98]/18 via-transparent to-transparent",
    icon: FileText,
  },
  {
    id: "audio",
    tag: "04 · Audio",
    title: "Audio Studio",
    description: "Convert and compress MP3, WAV, FLAC, and AAC with clean presets.",
    accent: "#ffb481",
    tintClass: "from-[#ffb481]/18 via-transparent to-transparent",
    icon: Music,
  },
  {
    id: "downloader",
    tag: "05 · URL",
    title: "Downloader",
    description: "Inspect authorized YouTube, TikTok, or Instagram links and pick streams.",
    accent: "#72b7ff",
    tintClass: "from-[#72b7ff]/18 via-transparent to-transparent",
    icon: Download,
  },
];

export function HomeView({
  recentHistory,
  onNavigate,
  onFilesSelected,
  onTrySampleImage,
  onOpenFolderDemo,
}: HomeViewProps) {
  return (
    <div className="space-y-6">
      <SmartDropFolder
        onFilesSelected={onFilesSelected}
        onPasteUrlClick={() => onNavigate("downloader")}
        onTrySampleImage={onTrySampleImage}
      />

      {/* Quick Tools Grid */}
      <section aria-labelledby="quick-tools-heading" className="space-y-3">
        <div className="flex items-center justify-between">
          <h2
            id="quick-tools-heading"
            className="text-base font-semibold tracking-tight text-[var(--text-primary)]"
          >
            Quick tools
          </h2>
          <span className="text-xs text-[var(--text-muted)]">
            Local-first processing · No cloud upload
          </span>
        </div>

        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
          {QUICK_TOOLS.map((tool) => {
            const Icon = tool.icon;
            return (
              <button
                key={tool.id}
                type="button"
                onClick={() => onNavigate(tool.id)}
                className="glass-panel group relative flex cursor-pointer flex-col justify-between overflow-hidden rounded-[20px] p-5 text-left transition-all duration-200 hover:-translate-y-0.5 hover:border-[var(--border-strong)]"
              >
                <div
                  aria-hidden="true"
                  className={`ambient-decor pointer-events-none absolute inset-0 bg-gradient-to-bl ${tool.tintClass} opacity-90`}
                />

                <div className="relative flex items-start justify-between gap-3">
                  <div className="space-y-1.5">
                    <span className="text-[11px] font-medium uppercase tracking-wider text-[var(--text-muted)]">
                      {tool.tag}
                    </span>
                    <h3 className="text-base font-semibold text-[var(--text-primary)]">
                      {tool.title}
                    </h3>
                    <p className="text-xs leading-relaxed text-[var(--text-secondary)]">
                      {tool.description}
                    </p>
                  </div>

                  {/* Translucent glass category emblem */}
                  <div
                    aria-hidden="true"
                    className="flex h-11 w-11 shrink-0 items-center justify-center rounded-2xl border border-white/30 shadow-sm"
                    style={{
                      background: `linear-gradient(135deg, ${tool.accent}55, ${tool.accent}20)`,
                    }}
                  >
                    <Icon
                      className="h-5 w-5 text-[var(--text-primary)]"
                      aria-hidden="true"
                    />
                  </div>
                </div>

                <div className="relative mt-4 flex items-center justify-between pt-2">
                  <span className="inline-flex h-8 w-8 items-center justify-center rounded-full border border-[var(--border-glass)] bg-[var(--bg-solid)] text-[var(--text-primary)] transition-transform duration-200 group-hover:translate-x-0.5">
                    <ArrowRight className="h-4 w-4" aria-hidden="true" />
                  </span>
                  <span className="text-xs font-medium text-[var(--text-secondary)] group-hover:text-[var(--text-primary)]">
                    Open studio
                  </span>
                </div>
              </button>
            );
          })}
        </div>
      </section>

      {/* Recent Activity */}
      <section aria-labelledby="recent-activity-heading" className="space-y-3">
        <div className="flex items-center justify-between">
          <h2
            id="recent-activity-heading"
            className="text-base font-semibold tracking-tight text-[var(--text-primary)]"
          >
            Recent activity
          </h2>
          <button
            type="button"
            onClick={() => onNavigate("history")}
            className="inline-flex cursor-pointer items-center gap-1 text-xs font-medium text-[var(--text-secondary)] transition-colors hover:text-[var(--text-primary)]"
          >
            <span>View History</span>
            <ArrowRight className="h-3.5 w-3.5" aria-hidden="true" />
          </button>
        </div>

        <div className="solid-panel overflow-hidden rounded-[20px]">
          {recentHistory.length === 0 ? (
            <div className="p-6 text-center">
              <p className="text-sm font-medium text-[var(--text-primary)]">
                No recent outputs yet
              </p>
              <p className="mt-1 text-xs text-[var(--text-secondary)]">
                Drop a file into Smart Drop above or try a sample PNG to preview
                the workflow.
              </p>
            </div>
          ) : (
            <ul className="divide-y divide-[var(--border-glass)]">
              {recentHistory.slice(0, 3).map((item) => (
                <li
                  key={item.id}
                  className="flex flex-wrap items-center justify-between gap-3 px-4 py-3.5 text-sm"
                >
                  <div className="min-w-0 flex-1">
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="truncate font-medium text-[var(--text-primary)]">
                        {item.sourceName} → {item.outputName}
                      </span>
                      <StatusBadge status={item.status} />
                      {item.isDemo && (
                        <span className="rounded bg-[var(--bg-elevated)] px-1.5 py-0.5 text-[10px] font-medium text-[var(--text-muted)]">
                          Demo
                        </span>
                      )}
                    </div>
                    <p className="mt-0.5 text-xs text-[var(--text-secondary)]">
                      {item.operationLabel} · {formatBytes(item.inputBytes)} →{" "}
                      {formatBytes(item.outputBytes)} · {item.completedAt}
                    </p>
                  </div>

                  <button
                    type="button"
                    onClick={() => onOpenFolderDemo(item.outputDir)}
                    className="inline-flex cursor-pointer items-center gap-1.5 rounded-[10px] border border-[var(--border-glass)] bg-[var(--bg-elevated)] px-3 py-1.5 text-xs font-medium text-[var(--text-primary)] transition-colors hover:border-[var(--border-strong)]"
                  >
                    <FolderOpen className="h-3.5 w-3.5" aria-hidden="true" />
                    <span>Open folder</span>
                  </button>
                </li>
              ))}
            </ul>
          )}
        </div>
      </section>
    </div>
  );
}
