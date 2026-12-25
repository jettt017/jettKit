import { useEffect, useMemo, useRef, useState } from "react";
import {
  AlertTriangle,
  Calendar,
  ChevronDown,
  ChevronRight,
  FolderOpen,
  LayoutGrid,
  MoreHorizontal,
  Search,
  Trash2,
  X,
} from "lucide-react";
import { GlassSelect } from "../../components/GlassSelect";
import {
  OPERATION_META,
  OperationGlassIcon,
  inferOperationFromLabel,
} from "../../components/MediaThumbnail";
import { formatBytes } from "../../services";
import type { HistoryItem, JobOperation } from "../../services/types";

interface HistoryViewProps {
  items: HistoryItem[];
  onOpenFolderDemo: (dir: string) => void;
  onRemoveHistoryItem: (id: string) => void;
  onClearHistory: (ids: string[]) => void;
}

type ToolFilter = "all" | JobOperation;
type DateFilter = "all" | "today" | "yesterday" | "week";

function getLocalDateBucket(iso?: string, fallbackLabel?: string): {
  key: string;
  label: string;
  sortOrder: number;
} {
  if (iso) {
    const d = new Date(iso);
    if (!Number.isNaN(d.getTime())) {
      const now = new Date();
      const startToday = new Date(
        now.getFullYear(),
        now.getMonth(),
        now.getDate()
      ).getTime();
      const startItem = new Date(
        d.getFullYear(),
        d.getMonth(),
        d.getDate()
      ).getTime();
      const diffDays = Math.round((startToday - startItem) / 86_400_000);
      if (diffDays === 0) return { key: "today", label: "Today", sortOrder: 0 };
      if (diffDays === 1)
        return { key: "yesterday", label: "Yesterday", sortOrder: 1 };
      const formatted = d.toLocaleDateString(undefined, {
        month: "short",
        day: "numeric",
        year: d.getFullYear() !== now.getFullYear() ? "numeric" : undefined,
      });
      return { key: `date-${startItem}`, label: formatted, sortOrder: diffDays };
    }
  }
  const lower = (fallbackLabel ?? "").toLowerCase();
  if (lower.includes("yesterday")) {
    return { key: "yesterday", label: "Yesterday", sortOrder: 1 };
  }
  return { key: "today", label: "Today", sortOrder: 0 };
}

function formatDetailTime(item: HistoryItem): string {
  const bucket = getLocalDateBucket(item.completedAtIso, item.completedAt);
  if (item.completedAt.toLowerCase().startsWith(bucket.label.toLowerCase())) {
    return item.completedAt;
  }
  return `${bucket.label} ${item.completedAt}`;
}

export function HistoryView({
  items,
  onOpenFolderDemo,
  onRemoveHistoryItem,
  onClearHistory,
}: HistoryViewProps) {
  const [query, setQuery] = useState("");
  const [toolFilter, setToolFilter] = useState<ToolFilter>("all");
  const [dateFilter, setDateFilter] = useState<DateFilter>("all");
  const [selectedId, setSelectedId] = useState<string | null>(
    items[0]?.id ?? null
  );
  const [mobileDrawerOpen, setMobileDrawerOpen] = useState(false);
  const [collapsedGroups, setCollapsedGroups] = useState<Set<string>>(new Set());
  const [openRowMenuId, setOpenRowMenuId] = useState<string | null>(null);
  const [clearDialogOpen, setClearDialogOpen] = useState(false);

  const lastFocusedRowRef = useRef<HTMLElement | null>(null);
  const drawerCloseRef = useRef<HTMLButtonElement>(null);

  // Close row menu on outside click / Escape
  useEffect(() => {
    if (!openRowMenuId) return;
    const onDown = () => setOpenRowMenuId(null);
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpenRowMenuId(null);
    };
    window.addEventListener("mousedown", onDown);
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("mousedown", onDown);
      window.removeEventListener("keydown", onKey);
    };
  }, [openRowMenuId]);

  // Close drawer or clear dialog on Escape & restore focus
  useEffect(() => {
    if (!mobileDrawerOpen && !clearDialogOpen) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        if (clearDialogOpen) {
          setClearDialogOpen(false);
        } else if (mobileDrawerOpen) {
          setMobileDrawerOpen(false);
          lastFocusedRowRef.current?.focus();
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [mobileDrawerOpen, clearDialogOpen]);

  useEffect(() => {
    if (mobileDrawerOpen) {
      drawerCloseRef.current?.focus();
    }
  }, [mobileDrawerOpen]);

  const filteredItems = useMemo(() => {
    const q = query.trim().toLowerCase();
    return items
      .filter((item) => {
        if (q) {
          const matchesName =
            item.sourceName.toLowerCase().includes(q) ||
            item.outputName.toLowerCase().includes(q) ||
            item.operationLabel.toLowerCase().includes(q);
          if (!matchesName) return false;
        }
        if (toolFilter !== "all") {
          const op =
            item.operation ??
            inferOperationFromLabel(item.operationLabel, item.outputName);
          if (op !== toolFilter) return false;
        }
        if (dateFilter !== "all") {
          const bucket = getLocalDateBucket(item.completedAtIso, item.completedAt);
          if (dateFilter === "today" && bucket.key !== "today") return false;
          if (dateFilter === "yesterday" && bucket.key !== "yesterday")
            return false;
          if (dateFilter === "week" && bucket.sortOrder > 7) return false;
        }
        return true;
      })
      .sort((a, b) => {
        const ta = a.completedAtIso ? new Date(a.completedAtIso).getTime() : 0;
        const tb = b.completedAtIso ? new Date(b.completedAtIso).getTime() : 0;
        return tb - ta;
      });
  }, [items, query, toolFilter, dateFilter]);

  const groupedItems = useMemo(() => {
    const map = new Map<
      string,
      { key: string; label: string; sortOrder: number; items: HistoryItem[] }
    >();
    for (const item of filteredItems) {
      const bucket = getLocalDateBucket(item.completedAtIso, item.completedAt);
      const existing = map.get(bucket.key);
      if (existing) {
        existing.items.push(item);
      } else {
        map.set(bucket.key, {
          key: bucket.key,
          label: bucket.label,
          sortOrder: bucket.sortOrder,
          items: [item],
        });
      }
    }
    return Array.from(map.values()).sort((a, b) => a.sortOrder - b.sortOrder);
  }, [filteredItems]);

  const selectedItem =
    filteredItems.find((i) => i.id === selectedId) ?? filteredItems[0] ?? null;

  const hasActiveFilters =
    query.trim().length > 0 || toolFilter !== "all" || dateFilter !== "all";

  const handleSelectRow = (item: HistoryItem, el?: HTMLElement | null) => {
    setSelectedId(item.id);
    if (el) lastFocusedRowRef.current = el;
    if (window.innerWidth < 1024) {
      setMobileDrawerOpen(true);
    }
  };

  const toggleGroup = (key: string) => {
    setCollapsedGroups((prev) => {
      const next = new Set(prev);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  };

  const renderDetailContent = (item: HistoryItem) => {
    const op =
      item.operation ??
      inferOperationFromLabel(item.operationLabel, item.outputName);
    const meta = OPERATION_META[op];

    return (
      <div className="flex h-full flex-col gap-5">
        {/* Large preview */}
        {item.fileExists ? (
          <div
            className={`relative aspect-[4/3] w-full overflow-hidden rounded-[16px] border border-[var(--border-subtle)] bg-gradient-to-br ${meta.thumbGradient}`}
          >
            <div className="flex h-full w-full items-center justify-center">
              <OperationGlassIcon
                operation={op}
                size="lg"
                className="h-16 w-16 drop-shadow-md"
              />
            </div>
          </div>
        ) : (
          <div className="flex aspect-[4/3] w-full flex-col items-center justify-center gap-2 rounded-[16px] border border-amber-500/30 bg-amber-500/10 p-4 text-center">
            <AlertTriangle
              className="h-9 w-9 text-amber-600 dark:text-amber-400"
              aria-hidden="true"
            />
            <span className="text-[13px] font-medium text-amber-800 dark:text-amber-300">
              File missing on disk
            </span>
          </div>
        )}

        {/* Title */}
        <div className="flex items-center gap-3">
          <OperationGlassIcon operation={op} size="sm" />
          <h3
            className="min-w-0 truncate text-[18px] font-bold tracking-tight text-[var(--text-primary)]"
            title={item.outputName}
          >
            {item.outputName}
          </h3>
        </div>

        {/* Metadata rows */}
        <dl className="divide-y divide-[var(--border-subtle)] text-[13px]">
          <div className="flex items-center justify-between gap-3 py-2.5">
            <dt className="text-[var(--text-secondary)]">Operation</dt>
            <dd className="truncate font-medium text-[var(--text-primary)]">
              {item.operationLabel}
            </dd>
          </div>
          <div className="flex items-center justify-between gap-3 py-2.5">
            <dt className="text-[var(--text-secondary)]">Source</dt>
            <dd
              className="truncate font-medium text-[var(--text-primary)]"
              title={item.sourceName}
            >
              {item.sourceDetail ?? item.sourceName}
            </dd>
          </div>
          {item.dimensions && (
            <div className="flex items-center justify-between gap-3 py-2.5">
              <dt className="text-[var(--text-secondary)]">Dimensions</dt>
              <dd className="font-medium text-[var(--text-primary)] tabular-nums">
                {item.dimensions}
              </dd>
            </div>
          )}
          <div className="flex items-center justify-between gap-3 py-2.5">
            <dt className="text-[var(--text-secondary)]">Size</dt>
            <dd className="font-medium text-[var(--text-primary)] tabular-nums">
              {item.fileExists
                ? `${formatBytes(item.inputBytes)} to ${formatBytes(item.outputBytes)}`
                : "—"}
            </dd>
          </div>
          <div className="flex items-center justify-between gap-3 py-2.5">
            <dt className="text-[var(--text-secondary)]">Time</dt>
            <dd className="font-medium text-[var(--text-primary)]">
              {formatDetailTime(item)}
            </dd>
          </div>
          {!item.fileExists && (
            <div className="flex items-center justify-between gap-3 py-2.5">
              <dt className="text-[var(--text-secondary)]">Status</dt>
              <dd className="inline-flex items-center gap-1 font-medium text-amber-700 dark:text-amber-400">
                <AlertTriangle className="h-3.5 w-3.5" aria-hidden="true" />
                <span>File missing</span>
              </dd>
            </div>
          )}
        </dl>

        {/* Actions */}
        <div className="mt-auto space-y-2 pt-2">
          <button
            type="button"
            disabled={!item.fileExists}
            onClick={() => onOpenFolderDemo(item.outputDir)}
            className="flex h-11 w-full cursor-pointer items-center justify-center gap-2 rounded-[12px] bg-[var(--accent-primary)] px-4 text-[14px] font-medium text-[var(--accent-primary-fg)] transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-40"
          >
            <FolderOpen className="h-4 w-4" aria-hidden="true" />
            <span>Open folder</span>
          </button>
          <button
            type="button"
            onClick={() => {
              onRemoveHistoryItem(item.id);
              setMobileDrawerOpen(false);
            }}
            className="flex h-9 w-full cursor-pointer items-center justify-center gap-1.5 rounded-[10px] text-[13px] font-medium text-[var(--text-secondary)] transition-colors hover:bg-[var(--bg-elevated)] hover:text-rose-600 dark:hover:text-rose-400"
          >
            <Trash2 className="h-3.5 w-3.5" aria-hidden="true" />
            <span>Remove from history</span>
          </button>
        </div>
      </div>
    );
  };

  return (
    <div className="flex items-start gap-6 pb-6">
      {/* Left main list column */}
      <div className="min-w-0 flex-1 space-y-4">
        {/* Filter bar */}
        <div className="flex flex-wrap items-center gap-2.5">
          <div className="relative min-w-[180px] flex-1">
            <Search
              className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-[var(--text-muted)]"
              aria-hidden="true"
            />
            <input
              type="search"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Search files"
              aria-label="Search history files"
              className="h-10 w-full rounded-[11px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] pl-9 pr-3 text-[14px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] transition-colors focus:border-[var(--border-strong)] focus:outline-none"
            />
          </div>

          <div className="w-[144px]">
            <GlassSelect<ToolFilter>
              ariaLabel="Filter by tool"
              value={toolFilter}
              onChange={setToolFilter}
              size="sm"
              options={[
                { value: "all", label: "All tools" },
                { value: "video_compress", label: "Video Studio" },
                { value: "image_convert", label: "Image Studio" },
                { value: "audio_convert", label: "Audio Studio" },
                { value: "pdf_merge", label: "PDF Studio" },
                { value: "media_download", label: "Downloader" },
              ]}
            />
          </div>

          <div className="w-[132px]">
            <GlassSelect<DateFilter>
              ariaLabel="Filter by date"
              value={dateFilter}
              onChange={setDateFilter}
              size="sm"
              options={[
                { value: "all", label: "All dates" },
                { value: "today", label: "Today" },
                { value: "yesterday", label: "Yesterday" },
                { value: "week", label: "Last 7 days" },
              ]}
            />
          </div>

          <div className="hidden h-6 w-px bg-[var(--border-subtle)] sm:block" />

          <button
            type="button"
            disabled={filteredItems.length === 0}
            onClick={() => setClearDialogOpen(true)}
            className="inline-flex h-10 cursor-pointer items-center gap-2 rounded-[11px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3.5 text-[13px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)] disabled:cursor-not-allowed disabled:opacity-40"
          >
            <Trash2 className="h-4 w-4 text-[var(--text-secondary)]" aria-hidden="true" />
            <span>Clear history</span>
          </button>
        </div>

        {/* Column headers */}
        {filteredItems.length > 0 && (
          <div className="hidden grid-cols-[minmax(0,2.1fr)_minmax(0,1.1fr)_minmax(0,1.45fr)_96px_68px] items-center gap-3 rounded-[10px] bg-[var(--bg-elevated)]/60 px-4 py-2 text-[12px] font-medium text-[var(--text-secondary)] md:grid">
            <span>File</span>
            <span>Operation</span>
            <span>Size</span>
            <span>Time</span>
            <span className="sr-only">Actions</span>
          </div>
        )}

        {/* Empty states: truly empty vs no search results */}
        {items.length === 0 ? (
          <div className="studio-card flex flex-col items-center justify-center rounded-[20px] px-6 py-16 text-center">
            <div className="mb-3 flex h-12 w-12 items-center justify-center rounded-2xl bg-[var(--bg-elevated)] text-[var(--text-muted)]">
              <LayoutGrid className="h-6 w-6" aria-hidden="true" />
            </div>
            <h2 className="text-[18px] font-semibold text-[var(--text-primary)]">
              No history yet
            </h2>
            <p className="mt-1 max-w-sm text-[14px] text-[var(--text-secondary)]">
              Completed tasks will appear here with before and after file sizes
              and quick folder access.
            </p>
          </div>
        ) : filteredItems.length === 0 ? (
          <div className="studio-card flex flex-col items-center justify-center rounded-[20px] px-6 py-14 text-center">
            <div className="mb-3 flex h-12 w-12 items-center justify-center rounded-2xl bg-[var(--bg-elevated)] text-[var(--text-muted)]">
              <Calendar className="h-6 w-6" aria-hidden="true" />
            </div>
            <h2 className="text-[18px] font-semibold text-[var(--text-primary)]">
              No matching results
            </h2>
            <p className="mt-1 max-w-sm text-[14px] text-[var(--text-secondary)]">
              Try adjusting your search query, tool filter, or date range.
            </p>
            {hasActiveFilters && (
              <button
                type="button"
                onClick={() => {
                  setQuery("");
                  setToolFilter("all");
                  setDateFilter("all");
                }}
                className="mt-4 inline-flex h-9 cursor-pointer items-center rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-surface)] px-3.5 text-[13px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-elevated)]"
              >
                Reset filters
              </button>
            )}
          </div>
        ) : (
          <div className="space-y-5">
            {groupedItems.map((group) => {
              const isCollapsed = collapsedGroups.has(group.key);
              return (
                <section key={group.key} className="space-y-1.5">
                  <button
                    type="button"
                    onClick={() => toggleGroup(group.key)}
                    aria-expanded={!isCollapsed}
                    className="flex cursor-pointer items-center gap-1.5 py-1 text-[16px] font-bold tracking-tight text-[var(--text-primary)]"
                  >
                    {isCollapsed ? (
                      <ChevronRight
                        className="h-4 w-4 text-[var(--text-muted)]"
                        aria-hidden="true"
                      />
                    ) : (
                      <ChevronDown
                        className="h-4 w-4 text-[var(--text-muted)]"
                        aria-hidden="true"
                      />
                    )}
                    <span>
                      {group.label} ({group.items.length})
                    </span>
                  </button>

                  {!isCollapsed && (
                    <ul className="divide-y divide-[var(--border-subtle)] border-t border-[var(--border-subtle)]">
                      {group.items.map((item) => {
                        const op =
                          item.operation ??
                          inferOperationFromLabel(
                            item.operationLabel,
                            item.outputName
                          );
                        const meta = OPERATION_META[op];
                        const isSelected = selectedItem?.id === item.id;
                        const menuOpen = openRowMenuId === item.id;

                        return (
                          <li key={item.id} className="relative py-1">
                            <div
                              role="button"
                              tabIndex={0}
                              aria-pressed={isSelected}
                              onClick={(e) =>
                                handleSelectRow(item, e.currentTarget)
                              }
                              onKeyDown={(e) => {
                                if (e.key === "Enter" || e.key === " ") {
                                  e.preventDefault();
                                  handleSelectRow(item, e.currentTarget);
                                }
                              }}
                              className={`grid cursor-pointer grid-cols-[minmax(0,1fr)_auto] items-center gap-3 rounded-[14px] px-3 py-2.5 transition-colors md:grid-cols-[minmax(0,2.1fr)_minmax(0,1.1fr)_minmax(0,1.45fr)_96px_68px] ${
                                isSelected
                                  ? meta.selectedRowClass
                                  : "hover:bg-[var(--bg-elevated)]/65"
                              }`}
                            >
                              {/* File cell: thumbnail + icon + outputName */}
                              <div className="flex min-w-0 items-center gap-3">
                                {item.fileExists ? (
                                  <div
                                    className={`hidden h-11 w-[72px] shrink-0 items-center justify-center overflow-hidden rounded-[9px] border border-[var(--border-subtle)] bg-gradient-to-br sm:flex ${meta.thumbGradient}`}
                                  >
                                    <OperationGlassIcon
                                      operation={op}
                                      size="sm"
                                      className="h-6 w-6"
                                    />
                                  </div>
                                ) : (
                                  <div className="hidden h-11 w-[72px] shrink-0 items-center justify-center rounded-[9px] border border-amber-500/30 bg-amber-500/12 sm:flex">
                                    <AlertTriangle
                                      className="h-5 w-5 text-amber-600 dark:text-amber-400"
                                      aria-hidden="true"
                                    />
                                  </div>
                                )}

                                <OperationGlassIcon
                                  operation={op}
                                  size="sm"
                                  className="shrink-0"
                                />

                                <div className="min-w-0 flex-1">
                                  <p
                                    className="truncate text-[14px] font-semibold text-[var(--text-primary)]"
                                    title={item.outputName}
                                  >
                                    {item.outputName}
                                  </p>
                                  <p className="truncate text-[12px] text-[var(--text-secondary)] md:hidden">
                                    {item.operationLabel} · {item.completedAt}
                                  </p>
                                </div>
                              </div>

                              {/* Operation cell (preserves original operation; File missing shown as separate status) */}
                              <div className="hidden min-w-0 md:block">
                                <p className="truncate text-[13px] text-[var(--text-secondary)]">
                                  {item.operationLabel}
                                </p>
                                {!item.fileExists && (
                                  <span className="mt-0.5 inline-flex items-center gap-1 text-[11px] font-medium text-amber-700 dark:text-amber-400">
                                    <AlertTriangle
                                      className="h-3 w-3 shrink-0"
                                      aria-hidden="true"
                                    />
                                    <span>File missing</span>
                                  </span>
                                )}
                              </div>

                              {/* Size cell */}
                              <div className="hidden truncate text-[13px] text-[var(--text-secondary)] tabular-nums md:block">
                                {item.fileExists
                                  ? `${formatBytes(item.inputBytes)} → ${formatBytes(item.outputBytes)}`
                                  : "—"}
                              </div>

                              {/* Time cell (single time label per row) */}
                              <div className="hidden truncate text-[13px] text-[var(--text-secondary)] tabular-nums md:block">
                                {item.completedAt}
                              </div>

                              {/* Row actions */}
                              <div
                                className="flex shrink-0 items-center justify-end gap-1"
                                onClick={(e) => e.stopPropagation()}
                              >
                                <button
                                  type="button"
                                  disabled={!item.fileExists}
                                  aria-label={`Open folder for ${item.outputName}`}
                                  title={
                                    item.fileExists
                                      ? "Open folder"
                                      : "File missing"
                                  }
                                  onClick={() =>
                                    onOpenFolderDemo(item.outputDir)
                                  }
                                  className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-[8px] text-[var(--text-secondary)] transition-colors hover:bg-[var(--bg-surface)] hover:text-[var(--text-primary)] disabled:cursor-not-allowed disabled:opacity-35"
                                >
                                  <FolderOpen
                                    className="h-4 w-4"
                                    aria-hidden="true"
                                  />
                                </button>
                                <button
                                  type="button"
                                  aria-label={`More actions for ${item.outputName}`}
                                  aria-expanded={menuOpen}
                                  aria-haspopup="menu"
                                  onClick={() =>
                                    setOpenRowMenuId(menuOpen ? null : item.id)
                                  }
                                  className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-[8px] text-[var(--text-secondary)] transition-colors hover:bg-[var(--bg-surface)] hover:text-[var(--text-primary)]"
                                >
                                  <MoreHorizontal
                                    className="h-4 w-4"
                                    aria-hidden="true"
                                  />
                                </button>
                              </div>
                            </div>

                            {/* Row action popover */}
                            {menuOpen && (
                              <div
                                role="menu"
                                onMouseDown={(e) => e.stopPropagation()}
                                className="glass-select-popover absolute right-3 top-12 z-30 w-48 rounded-[12px] p-1"
                              >
                                <button
                                  type="button"
                                  role="menuitem"
                                  onClick={() => {
                                    onRemoveHistoryItem(item.id);
                                    setOpenRowMenuId(null);
                                  }}
                                  className="flex w-full cursor-pointer items-center gap-2 rounded-[9px] px-2.5 py-2 text-left text-[13px] font-medium text-rose-600 transition-colors hover:bg-rose-500/10 dark:text-rose-400"
                                >
                                  <Trash2
                                    className="h-4 w-4"
                                    aria-hidden="true"
                                  />
                                  <span>Remove from history</span>
                                </button>
                              </div>
                            )}
                          </li>
                        );
                      })}
                    </ul>
                  )}
                </section>
              );
            })}
          </div>
        )}
      </div>

      {/* Desktop right detail panel (280-340px) */}
      {selectedItem && (
        <aside
          aria-label="Selected history item details"
          className="studio-card sticky top-2 hidden w-[308px] shrink-0 rounded-[20px] p-5 lg:block xl:w-[328px]"
        >
          {renderDetailContent(selectedItem)}
        </aside>
      )}

      {/* Narrow viewport slide-over drawer */}
      {mobileDrawerOpen && selectedItem && (
        <div
          role="dialog"
          aria-modal="true"
          aria-label={`Details for ${selectedItem.outputName}`}
          className="fixed inset-0 z-50 flex justify-end bg-black/45 backdrop-blur-xs lg:hidden"
          onClick={() => {
            setMobileDrawerOpen(false);
            lastFocusedRowRef.current?.focus();
          }}
        >
          <div
            className="solid-panel flex h-full w-full max-w-[340px] flex-col overflow-y-auto p-5"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="mb-3 flex items-center justify-between">
              <span className="text-[14px] font-semibold text-[var(--text-primary)]">
                File details
              </span>
              <button
                ref={drawerCloseRef}
                type="button"
                aria-label="Close details"
                onClick={() => {
                  setMobileDrawerOpen(false);
                  lastFocusedRowRef.current?.focus();
                }}
                className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-[9px] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
              >
                <X className="h-4 w-4" aria-hidden="true" />
              </button>
            </div>
            {renderDetailContent(selectedItem)}
          </div>
        </div>
      )}

      {/* Clear history confirmation modal */}
      {clearDialogOpen && (
        <div
          role="dialog"
          aria-modal="true"
          aria-labelledby="clear-history-title"
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/45 p-4 backdrop-blur-xs"
          onClick={() => setClearDialogOpen(false)}
        >
          <div
            className="solid-panel w-full max-w-md rounded-[20px] p-6"
            onClick={(e) => e.stopPropagation()}
          >
            <h2
              id="clear-history-title"
              className="text-[18px] font-semibold text-[var(--text-primary)]"
            >
              Clear {hasActiveFilters ? "filtered" : "all"} history?
            </h2>
            <p className="mt-2 text-[14px] text-[var(--text-secondary)]">
              This will remove{" "}
              <strong className="font-semibold text-[var(--text-primary)]">
                {filteredItems.length}{" "}
                {filteredItems.length === 1 ? "record" : "records"}
              </strong>{" "}
              from your history list. Your output files on disk will never be
              deleted.
            </p>
            <div className="mt-6 flex items-center justify-end gap-2.5">
              <button
                type="button"
                onClick={() => setClearDialogOpen(false)}
                className="inline-flex h-9 cursor-pointer items-center rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-surface)] px-4 text-[13px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-elevated)]"
              >
                Cancel
              </button>
              <button
                type="button"
                onClick={() => {
                  onClearHistory(filteredItems.map((i) => i.id));
                  setClearDialogOpen(false);
                }}
                className="inline-flex h-9 cursor-pointer items-center rounded-[10px] bg-rose-600 px-4 text-[13px] font-medium text-white hover:bg-rose-700"
              >
                Clear {filteredItems.length}{" "}
                {filteredItems.length === 1 ? "record" : "records"}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
