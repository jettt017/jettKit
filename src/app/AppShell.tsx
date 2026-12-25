import { useEffect, useState } from "react";
import {
  ChevronRight,
  Download,
  FileText,
  Film,
  FlaskConical,
  History,
  Home,
  Image as ImageIcon,
  ListChecks,
  Minus,
  Moon,
  Music,
  PanelLeftClose,
  PanelLeftOpen,
  Search,
  Settings,
  Square,
  Sun,
  X,
} from "lucide-react";
import type { NavRoute, ThemeMode } from "../services/types";

interface AppShellProps {
  activeRoute: NavRoute;
  onNavigate: (route: NavRoute) => void;
  resolvedTheme: "light" | "dark";
  themeMode: ThemeMode;
  onToggleTheme: () => void;
  activeQueueCount: number;
  isDemoMode: boolean;
  children: React.ReactNode;
}

const NAV_ITEMS: Array<{
  id: NavRoute;
  label: string;
  group: "main" | "tools" | "activity";
  icon: typeof Home;
}> = [
  { id: "home", label: "Home", group: "main", icon: Home },
  { id: "downloader", label: "Downloader", group: "tools", icon: Download },
  { id: "video", label: "Video Studio", group: "tools", icon: Film },
  { id: "audio", label: "Audio Studio", group: "tools", icon: Music },
  { id: "image", label: "Image Studio", group: "tools", icon: ImageIcon },
  { id: "pdf", label: "PDF Studio", group: "tools", icon: FileText },
  { id: "queue", label: "Queue", group: "activity", icon: ListChecks },
  { id: "history", label: "History", group: "activity", icon: History },
];

const ROUTE_TITLES: Record<NavRoute, string> = {
  home: "Home",
  downloader: "Downloader",
  video: "Video Studio",
  audio: "Audio Studio",
  image: "Image Studio",
  pdf: "PDF Studio",
  queue: "Queue",
  history: "History",
  settings: "Settings",
};

export function AppShell({
  activeRoute,
  onNavigate,
  resolvedTheme,
  onToggleTheme,
  activeQueueCount,
  isDemoMode,
  children,
}: AppShellProps) {
  const [sidebarExpanded, setSidebarExpanded] = useState(false);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [paletteQuery, setPaletteQuery] = useState("");

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPaletteOpen((prev) => !prev);
      } else if (e.key === "Escape") {
        setPaletteOpen(false);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  const allCommands: Array<{ id: NavRoute; label: string; hint: string }> = [
    { id: "home", label: "Go to Home", hint: "Smart Drop & quick tools" },
    { id: "image", label: "Open Image Studio", hint: "Compress, PNG to WebP, resize" },
    { id: "video", label: "Open Video Studio", hint: "Target MB compression, convert" },
    { id: "downloader", label: "Open Downloader", hint: "Analyze HTTPS URL (YouTube, TikTok, IG)" },
    { id: "audio", label: "Open Audio Studio", hint: "MP3, WAV, FLAC, AAC" },
    { id: "pdf", label: "Open PDF Studio", hint: "Merge, split, export" },
    { id: "queue", label: "Open Queue", hint: "Active tasks, cancel & retry" },
    { id: "history", label: "Open History", hint: "Completed outputs & file status" },
    { id: "settings", label: "Open Settings", hint: "Theme, output folder, accessibility" },
  ];

  const filteredCommands = allCommands.filter(
    (cmd) =>
      cmd.label.toLowerCase().includes(paletteQuery.toLowerCase()) ||
      cmd.hint.toLowerCase().includes(paletteQuery.toLowerCase())
  );

  return (
    <div className="relative flex h-full w-full flex-col overflow-hidden bg-[var(--bg-canvas)] text-[var(--text-primary)]">
      {/* Subtle ambient background glow */}
      <div
        aria-hidden="true"
        className="ambient-decor pointer-events-none fixed inset-0 overflow-hidden"
      >
        <div className="absolute -left-24 -top-24 h-80 w-80 rounded-full bg-[#72b7ff]/12 blur-3xl dark:bg-[#72b7ff]/10" />
        <div className="absolute -bottom-24 right-12 h-96 w-96 rounded-full bg-[#b29aff]/14 blur-3xl dark:bg-[#b29aff]/10" />
      </div>

      {/* Custom Windows-style Title Bar */}
      <header className="relative z-20 flex h-12 shrink-0 items-center justify-between border-b border-[var(--border-glass)] bg-[var(--bg-sidebar)] px-3 backdrop-blur-md">
        <div className="flex items-center gap-2.5">
          <div className="flex h-7 w-7 items-center justify-center rounded-lg bg-gradient-to-br from-[#72b7ff] via-[#b29aff] to-[#74dab6] text-xs font-bold text-[#111218] shadow-sm">
            JK
          </div>
          <span className="text-sm font-semibold tracking-tight">JettKit</span>
          <ChevronRight
            className="h-3.5 w-3.5 text-[var(--text-muted)]"
            aria-hidden="true"
          />
          <span className="text-sm text-[var(--text-secondary)]">
            {ROUTE_TITLES[activeRoute]}
          </span>
          {isDemoMode && (
            <span
              title="Browser preview using simulated data. No local files are modified."
              className="ml-1 inline-flex items-center gap-1 rounded-full border border-amber-500/30 bg-amber-500/15 px-2.5 py-0.5 text-[11px] font-medium text-amber-800 dark:text-amber-300"
            >
              <FlaskConical className="h-3 w-3" aria-hidden="true" />
              <span>Demo Preview</span>
            </span>
          )}
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => setPaletteOpen(true)}
            aria-label="Open command search (Ctrl+K)"
            className="hidden cursor-pointer items-center gap-2 rounded-[10px] border border-[var(--border-glass)] bg-[var(--bg-solid)] px-3 py-1.5 text-xs text-[var(--text-secondary)] transition-colors hover:border-[var(--border-strong)] hover:text-[var(--text-primary)] sm:inline-flex"
          >
            <Search className="h-3.5 w-3.5" aria-hidden="true" />
            <span>Search tools & history</span>
            <kbd className="rounded border border-[var(--border-glass)] bg-[var(--bg-elevated)] px-1.5 py-0.5 text-[10px] font-medium">
              Ctrl+K
            </kbd>
          </button>

          <button
            type="button"
            onClick={onToggleTheme}
            aria-label={`Switch to ${resolvedTheme === "dark" ? "light" : "dark"} theme`}
            title={`Theme: ${resolvedTheme === "dark" ? "Dark" : "Light"}`}
            className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-[10px] border border-[var(--border-glass)] bg-[var(--bg-solid)] text-[var(--text-secondary)] transition-colors hover:text-[var(--text-primary)]"
          >
            {resolvedTheme === "dark" ? (
              <Sun className="h-4 w-4" aria-hidden="true" />
            ) : (
              <Moon className="h-4 w-4" aria-hidden="true" />
            )}
          </button>

          {/* Desktop window controls preview (non-blocking) */}
          <div
            className="ml-1 hidden items-center gap-0.5 border-l border-[var(--border-glass)] pl-2 md:flex"
            aria-hidden="true"
          >
            <span className="flex h-7 w-7 items-center justify-center rounded-md text-[var(--text-muted)]">
              <Minus className="h-3.5 w-3.5" />
            </span>
            <span className="flex h-7 w-7 items-center justify-center rounded-md text-[var(--text-muted)]">
              <Square className="h-3 w-3" />
            </span>
            <span className="flex h-7 w-7 items-center justify-center rounded-md text-[var(--text-muted)]">
              <X className="h-3.5 w-3.5" />
            </span>
          </div>
        </div>
      </header>

      {/* Main Workspace */}
      <div className="relative z-10 flex min-h-0 flex-1 gap-3 p-3">
        {/* Floating Glass Sidebar */}
        <aside
          aria-label="Primary navigation"
          className={`glass-sidebar flex shrink-0 flex-col justify-between rounded-[20px] p-2 transition-all duration-200 ${
            sidebarExpanded ? "w-52" : "w-15"
          }`}
        >
          <div className="space-y-1">
            <button
              type="button"
              onClick={() => setSidebarExpanded((v) => !v)}
              aria-label={sidebarExpanded ? "Collapse sidebar" : "Expand sidebar"}
              title={sidebarExpanded ? "Collapse sidebar" : "Expand sidebar"}
              className="mb-2 flex h-9 w-full cursor-pointer items-center justify-center rounded-[10px] text-[var(--text-secondary)] transition-colors hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
            >
              {sidebarExpanded ? (
                <div className="flex w-full items-center justify-between px-2 text-xs font-medium">
                  <span>Navigation</span>
                  <PanelLeftClose className="h-4 w-4" aria-hidden="true" />
                </div>
              ) : (
                <PanelLeftOpen className="h-4 w-4" aria-hidden="true" />
              )}
            </button>

            {NAV_ITEMS.map((item, idx) => {
              const Icon = item.icon;
              const isActive = activeRoute === item.id;
              const prevGroup = idx > 0 ? NAV_ITEMS[idx - 1].group : item.group;
              return (
                <div key={item.id}>
                  {idx > 0 && prevGroup !== item.group && (
                    <div className="my-2 border-t border-[var(--border-glass)]" />
                  )}
                  <button
                    type="button"
                    onClick={() => onNavigate(item.id)}
                    aria-current={isActive ? "page" : undefined}
                    aria-label={item.label}
                    title={sidebarExpanded ? undefined : item.label}
                    className={`relative flex h-10 w-full cursor-pointer items-center rounded-[12px] px-2.5 text-sm font-medium transition-all ${
                      sidebarExpanded ? "gap-3 justify-start" : "justify-center"
                    } ${
                      isActive
                        ? "bg-[var(--accent-primary)] text-[var(--accent-primary-fg)] shadow-sm"
                        : "text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                    }`}
                  >
                    <Icon className="h-4 w-4 shrink-0" aria-hidden="true" />
                    {sidebarExpanded && (
                      <span className="truncate">{item.label}</span>
                    )}
                    {item.id === "queue" && activeQueueCount > 0 && (
                      <span
                        className={`flex h-4 min-w-4 items-center justify-center rounded-full bg-sky-500 px-1 text-[10px] font-semibold text-white ${
                          sidebarExpanded
                            ? "ml-auto"
                            : "absolute right-1 top-1"
                        }`}
                      >
                        {activeQueueCount}
                      </span>
                    )}
                  </button>
                </div>
              );
            })}
          </div>

          <div className="border-t border-[var(--border-glass)] pt-2">
            <button
              type="button"
              onClick={() => onNavigate("settings")}
              aria-current={activeRoute === "settings" ? "page" : undefined}
              aria-label="Settings"
              title={sidebarExpanded ? undefined : "Settings"}
              className={`flex h-10 w-full cursor-pointer items-center rounded-[12px] px-2.5 text-sm font-medium transition-all ${
                sidebarExpanded ? "gap-3 justify-start" : "justify-center"
              } ${
                activeRoute === "settings"
                  ? "bg-[var(--accent-primary)] text-[var(--accent-primary-fg)] shadow-sm"
                  : "text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
              }`}
            >
              <Settings className="h-4 w-4 shrink-0" aria-hidden="true" />
              {sidebarExpanded && <span>Settings</span>}
            </button>
          </div>
        </aside>

        {/* Scrollable Content Canvas */}
        <main className="min-w-0 flex-1 overflow-y-auto pr-1">
          <div className="mx-auto max-w-6xl pb-6">{children}</div>
        </main>
      </div>

      {/* Command Palette (Ctrl+K) */}
      {paletteOpen && (
        <div
          role="dialog"
          aria-modal="true"
          aria-label="Command palette"
          className="fixed inset-0 z-50 flex items-start justify-center bg-black/45 p-4 pt-20 backdrop-blur-xs"
          onClick={() => setPaletteOpen(false)}
        >
          <div
            className="solid-panel w-full max-w-lg overflow-hidden rounded-[20px]"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-center gap-2.5 border-b border-[var(--border-glass)] px-4 py-3">
              <Search
                className="h-4 w-4 text-[var(--text-muted)]"
                aria-hidden="true"
              />
              <input
                type="text"
                autoFocus
                value={paletteQuery}
                onChange={(e) => setPaletteQuery(e.target.value)}
                placeholder="Jump to studio, queue, history, or settings..."
                className="w-full bg-transparent text-sm text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
              />
              <kbd className="rounded border border-[var(--border-glass)] px-1.5 py-0.5 text-[10px] text-[var(--text-muted)]">
                Esc
              </kbd>
            </div>

            <div className="max-h-72 overflow-y-auto p-2">
              {filteredCommands.length === 0 ? (
                <p className="px-3 py-6 text-center text-sm text-[var(--text-muted)]">
                  No matching tools found.
                </p>
              ) : (
                filteredCommands.map((cmd) => (
                  <button
                    key={cmd.id}
                    type="button"
                    onClick={() => {
                      onNavigate(cmd.id);
                      setPaletteOpen(false);
                      setPaletteQuery("");
                    }}
                    className="flex w-full cursor-pointer items-center justify-between rounded-[12px] px-3 py-2.5 text-left transition-colors hover:bg-[var(--bg-elevated)]"
                  >
                    <div>
                      <div className="text-sm font-medium text-[var(--text-primary)]">
                        {cmd.label}
                      </div>
                      <div className="text-xs text-[var(--text-secondary)]">
                        {cmd.hint}
                      </div>
                    </div>
                    <ChevronRight
                      className="h-4 w-4 text-[var(--text-muted)]"
                      aria-hidden="true"
                    />
                  </button>
                ))
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
