import { AlertTriangle, FolderOpen, Trash2 } from "lucide-react";
import { StatusBadge } from "../../components/StatusBadge";
import { formatBytes } from "../../services";
import type { HistoryItem } from "../../services/types";

interface HistoryViewProps {
  items: HistoryItem[];
  onOpenFolderDemo: (dir: string) => void;
  onRemoveHistoryItem: (id: string) => void;
}

export function HistoryView({
  items,
  onOpenFolderDemo,
  onRemoveHistoryItem,
}: HistoryViewProps) {
  return (
    <div className="space-y-4">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">History</h1>
        <p className="text-sm text-[var(--text-secondary)]">
          Removing a history entry only deletes the record—never your files.
        </p>
      </div>

      <div className="solid-panel overflow-hidden rounded-[20px]">
        {items.length === 0 ? (
          <div className="p-8 text-center">
            <p className="text-sm font-medium">No history records</p>
            <p className="mt-1 text-xs text-[var(--text-secondary)]">
              Completed tasks will appear here with before/after sizes and output location.
            </p>
          </div>
        ) : (
          <ul className="divide-y divide-[var(--border-glass)]">
            {items.map((item) => (
              <li
                key={item.id}
                className="flex flex-wrap items-center justify-between gap-3 p-4"
              >
                <div className="min-w-0 flex-1 space-y-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="truncate text-sm font-semibold">
                      {item.sourceName} → {item.outputName}
                    </span>
                    <StatusBadge status={item.status} />
                    {item.isDemo && (
                      <span className="rounded bg-[var(--bg-elevated)] px-1.5 py-0.5 text-[10px] font-medium text-[var(--text-muted)]">
                        Demo
                      </span>
                    )}
                  </div>
                  <p className="text-xs text-[var(--text-secondary)]">
                    {item.operationLabel} · {formatBytes(item.inputBytes)} →{" "}
                    {formatBytes(item.outputBytes)} · {item.completedAt}
                  </p>
                  <p className="truncate text-[11px] text-[var(--text-muted)]">
                    {item.outputDir}
                  </p>
                  {!item.fileExists && (
                    <p className="inline-flex items-center gap-1 text-xs font-medium text-amber-700 dark:text-amber-300">
                      <AlertTriangle className="h-3.5 w-3.5" aria-hidden="true" />
                      <span>Output file not found (moved or deleted on disk)</span>
                    </p>
                  )}
                </div>

                <div className="flex items-center gap-2">
                  <button
                    type="button"
                    disabled={!item.fileExists}
                    onClick={() => onOpenFolderDemo(item.outputDir)}
                    className="inline-flex cursor-pointer items-center gap-1.5 rounded-[10px] border border-[var(--border-glass)] bg-[var(--bg-elevated)] px-3 py-1.5 text-xs font-medium disabled:cursor-not-allowed disabled:opacity-45"
                  >
                    <FolderOpen className="h-3.5 w-3.5" aria-hidden="true" />
                    <span>Open folder</span>
                  </button>
                  <button
                    type="button"
                    aria-label={`Remove ${item.outputName} from history`}
                    onClick={() => onRemoveHistoryItem(item.id)}
                    className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-[10px] border border-[var(--border-glass)] text-[var(--text-secondary)] hover:border-rose-500/40 hover:text-rose-600"
                  >
                    <Trash2 className="h-3.5 w-3.5" aria-hidden="true" />
                  </button>
                </div>
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}
