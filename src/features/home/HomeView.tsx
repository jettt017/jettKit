import { FileText, Film, Folder, Image as ImageIcon, Music } from "lucide-react";
import { SmartDropFolder } from "../../components/SmartDropFolder";
import { formatBytes } from "../../services";
import type { HistoryItem, NavRoute } from "../../services/types";

import videoGlassIcon from "../../assets/icons/video-glass.webp";
import imageGlassIcon from "../../assets/icons/image-glass.webp";
import pdfGlassIcon from "../../assets/icons/pdf-glass.webp";
import audioGlassIcon from "../../assets/icons/audio-glass.webp";
import downloadGlassIcon from "../../assets/icons/download-glass.webp";

interface HomeViewProps {
  recentHistory: HistoryItem[];
  onNavigate: (route: NavRoute) => void;
  onFilesSelected: (files: FileList) => void;
  onBrowseNative?: () => void;
  onOpenFolderDemo: (dir: string) => void;
}

const QUICK_ACTIONS: Array<{
  id: string;
  route: NavRoute;
  label: string;
  iconSrc: string;
  opticalScaleClass: string;
}> = [
  {
    id: "compress-video",
    route: "video",
    label: "Compress video",
    iconSrc: videoGlassIcon,
    opticalScaleClass: "scale-100",
  },
  {
    id: "convert-image",
    route: "image",
    label: "Convert image",
    iconSrc: imageGlassIcon,
    opticalScaleClass: "scale-100",
  },
  {
    id: "merge-pdf",
    route: "pdf",
    label: "Merge PDF",
    iconSrc: pdfGlassIcon,
    opticalScaleClass: "scale-[0.94]",
  },
  {
    id: "extract-audio",
    route: "video",
    label: "Extract audio",
    iconSrc: audioGlassIcon,
    opticalScaleClass: "scale-[0.96]",
  },
  {
    id: "download",
    route: "downloader",
    label: "Download",
    iconSrc: downloadGlassIcon,
    opticalScaleClass: "scale-[0.92]",
  },
];

function ActivityThumb({ item }: { item: HistoryItem }) {
  const lower = item.sourceName.toLowerCase();
  if (/\.(mp4|mov|mkv|webm|avi)$/.test(lower)) {
    return (
      <div
        aria-hidden="true"
        className="flex h-10 w-16 shrink-0 items-center justify-center rounded-lg bg-gradient-to-br from-violet-500/20 via-sky-500/15 to-amber-400/20 text-[var(--text-primary)]"
      >
        <Film className="h-4 w-4 opacity-80" strokeWidth={1.75} />
      </div>
    );
  }
  if (/\.(png|jpe?g|webp|avif|gif)$/.test(lower)) {
    return (
      <div
        aria-hidden="true"
        className="flex h-10 w-16 shrink-0 items-center justify-center rounded-lg bg-gradient-to-br from-emerald-400/20 via-cyan-400/20 to-sky-500/20 text-[var(--text-primary)]"
      >
        <ImageIcon className="h-4 w-4 opacity-80" strokeWidth={1.75} />
      </div>
    );
  }
  if (/\.pdf$/.test(lower)) {
    return (
      <div
        aria-hidden="true"
        className="flex h-10 w-16 shrink-0 items-center justify-center rounded-lg bg-gradient-to-br from-rose-400/20 via-orange-300/15 to-slate-400/15 text-[var(--text-primary)]"
      >
        <FileText className="h-4 w-4 opacity-80" strokeWidth={1.75} />
      </div>
    );
  }
  return (
    <div
      aria-hidden="true"
      className="flex h-10 w-16 shrink-0 items-center justify-center rounded-lg bg-gradient-to-br from-amber-400/20 via-orange-400/15 to-rose-400/15 text-[var(--text-primary)]"
    >
      <Music className="h-4 w-4 opacity-80" strokeWidth={1.75} />
    </div>
  );
}

export function HomeView({
  recentHistory,
  onNavigate,
  onFilesSelected,
  onBrowseNative,
  onOpenFolderDemo,
}: HomeViewProps) {
  return (
    <div className="space-y-5">
      <SmartDropFolder
        onFilesSelected={onFilesSelected}
        onBrowseNative={onBrowseNative}
        onPasteUrlClick={() => onNavigate("downloader")}
      />

      {/* Quick Actions: 5 frameless buttons in one desktop row */}
      <section aria-labelledby="quick-actions-heading" className="space-y-3">
        <h2
          id="quick-actions-heading"
          className="text-[19px] font-semibold tracking-tight text-[var(--text-primary)]"
        >
          Quick actions
        </h2>

        <div className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-5">
          {QUICK_ACTIONS.map((action) => (
            <button
              key={action.id}
              type="button"
              onClick={() => onNavigate(action.route)}
              className="group flex cursor-pointer flex-col items-center rounded-[16px] px-2 py-1.5 text-center transition-transform duration-[180ms] ease-out hover:-translate-y-[3px] focus-visible:outline-2"
            >
              <div className="flex h-[108px] w-[108px] items-center justify-center sm:h-[118px] sm:w-[118px]">
                <img
                  src={action.iconSrc}
                  alt=""
                  className={`h-full w-full object-contain drop-shadow-[0_10px_18px_rgba(17,19,24,0.10)] dark:drop-shadow-[0_10px_20px_rgba(0,0,0,0.45)] ${action.opticalScaleClass}`}
                />
              </div>
              <span className="mt-2.5 text-[15px] font-medium text-[var(--text-primary)] sm:text-[16px]">
                {action.label}
              </span>
            </button>
          ))}
        </div>
      </section>

      {/* Recent Activity: max 3 actual jobs from adapter */}
      <section aria-labelledby="recent-activity-heading" className="space-y-3">
        <div className="flex items-center justify-between">
          <h2
            id="recent-activity-heading"
            className="text-[19px] font-semibold tracking-tight text-[var(--text-primary)]"
          >
            Recent activity
          </h2>
          <button
            type="button"
            onClick={() => onNavigate("history")}
            className="cursor-pointer text-[14px] font-medium text-[var(--text-primary)] underline decoration-[var(--border-strong)] underline-offset-4 transition-colors hover:decoration-[var(--text-primary)]"
          >
            View history
          </button>
        </div>

        {recentHistory.length === 0 ? (
          <div className="rounded-[16px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-6 py-8 text-center">
            <p className="text-[15px] font-medium text-[var(--text-primary)]">
              No recent activity yet
            </p>
            <p className="mt-1 text-[13px] text-[var(--text-secondary)]">
              Drop a file into Smart Drop above or pick a quick action to start.
            </p>
          </div>
        ) : (
          <ul className="divide-y divide-[var(--border-subtle)]">
            {recentHistory.slice(0, 3).map((item) => (
              <li
                key={item.id}
                className="grid grid-cols-[auto_minmax(0,1.4fr)_auto] items-center gap-4 py-2.5 text-[14px] sm:grid-cols-[auto_minmax(0,1.25fr)_minmax(0,1.1fr)_minmax(0,0.9fr)_auto_auto]"
              >
                <ActivityThumb item={item} />

                <span className="truncate font-medium text-[var(--text-primary)]">
                  {item.sourceName}
                </span>

                <span className="hidden truncate text-[var(--text-secondary)] sm:block">
                  {item.operationLabel}
                </span>

                <span className="hidden truncate tabular-nums text-[var(--text-secondary)] sm:block">
                  {formatBytes(item.inputBytes)} → {formatBytes(item.outputBytes)}
                </span>

                <span className="hidden whitespace-nowrap text-[var(--text-secondary)] sm:block">
                  {item.completedAt}
                </span>

                <button
                  type="button"
                  onClick={() => onOpenFolderDemo(item.outputDir)}
                  aria-label={`Open output folder for ${item.sourceName}`}
                  title={`Open folder: ${item.outputDir}`}
                  className="inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-lg text-[var(--text-secondary)] transition-colors hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                >
                  <Folder className="h-[18px] w-[18px]" strokeWidth={1.75} aria-hidden="true" />
                </button>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}
