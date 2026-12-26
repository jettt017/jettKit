import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  AudioLines,
  ChevronRight,
  Clock,
  Copy,
  Download,
  FileText,
  Film,
  Home,
  Image as ImageIcon,
  Layers,
  Minus,
  Moon,
  PanelLeftClose,
  PanelLeftOpen,
  Search,
  Settings,
  Square,
  Sun,
  X,
} from "lucide-react";
import { isTauriRuntime } from "../services";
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
  group: "main" | "activity";
  icon: typeof Home;
}> = [
  { id: "home", label: "Home", group: "main", icon: Home },
  { id: "downloader", label: "Downloader", group: "main", icon: Download },
  { id: "video", label: "Video Studio", group: "main", icon: Film },
  { id: "audio", label: "Audio Studio", group: "main", icon: AudioLines },
  { id: "image", label: "Image Studio", group: "main", icon: ImageIcon },
  { id: "pdf", label: "PDF Studio", group: "main", icon: FileText },
  { id: "queue", label: "Queue", group: "activity", icon: Layers },
  { id: "history", label: "History", group: "activity", icon: Clock },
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
  const [sidebarCompact, setSidebarCompact] = useState(false);
  const [isMaximized, setIsMaximized] = useState(false);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [paletteQuery, setPaletteQuery] = useState("");
  const [paletteActiveIdx, setPaletteActiveIdx] = useState(0);
  const searchTriggerRef = useRef<HTMLButtonElement>(null);

  const mainRef = useRef<HTMLElement>(null);

  // Reset main scroll container to top whenever route changes
  useEffect(() => {
    mainRef.current?.scrollTo({ top: 0, behavior: "auto" });
  }, [activeRoute]);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    let active = true;
    let unlisten: (() => void) | undefined;

    const appWindow = getCurrentWindow();
    const syncMaximized = () => {
      void appWindow
        .isMaximized()
        .then((maximized) => {
          if (active) setIsMaximized(maximized);
        })
        .catch(() => {});
    };

    syncMaximized();
    void appWindow
      .onResized(() => {
        syncMaximized();
      })
      .then((fn) => {
        if (active) {
          unlisten = fn;
        } else {
          fn();
        }
      })
      .catch(() => {});

    return () => {
      active = false;
      if (unlisten) unlisten();
    };
  }, []);

  const handleMinimize = useCallback(() => {
    if (!isTauriRuntime()) return;
    void getCurrentWindow()
      .minimize()
      .catch(() => {});
  }, []);

  const handleToggleMaximize = useCallback(() => {
    if (!isTauriRuntime()) return;
    const appWindow = getCurrentWindow();
    void appWindow
      .toggleMaximize()
      .then(() => appWindow.isMaximized())
      .then(setIsMaximized)
      .catch(() => {});
  }, []);

  const handleClose = useCallback(() => {
    if (!isTauriRuntime()) return;
    void getCurrentWindow()
      .close()
      .catch(() => {});
  }, []);

  const closePalette = useCallback((restoreFocus = true) => {
    setPaletteOpen(false);
    setPaletteQuery("");
    setPaletteActiveIdx(0);
    if (restoreFocus) {
      requestAnimationFrame(() => {
        searchTriggerRef.current?.focus();
      });
    }
  }, []);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPaletteOpen((prev) => {
          if (prev) {
            setPaletteQuery("");
            setPaletteActiveIdx(0);
            return false;
          }
          setPaletteActiveIdx(0);
          return true;
        });
      } else if (e.key === "Escape" && paletteOpen) {
        e.preventDefault();
        closePalette(true);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [closePalette, paletteOpen]);

  const allCommands = useMemo<Array<{ id: NavRoute; label: string; hint: string }>>(
    () => [
      { id: "home", label: "Go to Home", hint: "Smart Drop & quick actions" },
      { id: "image", label: "Open Image Studio", hint: "Compress, PNG to WebP, resize" },
      { id: "video", label: "Open Video Studio", hint: "Target MB compression, convert" },
      { id: "downloader", label: "Open Downloader", hint: "Analyze HTTPS URL (YouTube, TikTok, IG)" },
      { id: "audio", label: "Open Audio Studio", hint: "MP3, WAV, FLAC, AAC" },
      { id: "pdf", label: "Open PDF Studio", hint: "Merge, split, export" },
      { id: "queue", label: "Open Queue", hint: "Active tasks, cancel & retry" },
      { id: "history", label: "Open History", hint: "Completed outputs & file status" },
      { id: "settings", label: "Open Settings", hint: "Theme, output folder, accessibility" },
    ],
    []
  );

  const filteredCommands = useMemo(
    () =>
      allCommands.filter(
        (cmd) =>
          cmd.label.toLowerCase().includes(paletteQuery.toLowerCase()) ||
          cmd.hint.toLowerCase().includes(paletteQuery.toLowerCase())
      ),
    [allCommands, paletteQuery]
  );

  return (
    <div className="flex h-full w-full overflow-hidden bg-[var(--bg-canvas)] text-[var(--text-primary)]">
      <a
        href="#main-content"
        className="sr-only focus:not-sr-only focus:fixed focus:left-4 focus:top-3 focus:z-[100] focus:rounded-[10px] focus:bg-[var(--accent-primary)] focus:px-3.5 focus:py-2 focus:text-[13px] focus:font-semibold focus:text-[var(--accent-primary-fg)] focus:shadow-lg"
      >
        Skip to main content
      </a>
      {/* Left Sidebar (220px desktop, compact mode on narrow viewports or toggle) */}
      <aside
        aria-label="Primary navigation"
        className={`glass-sidebar flex shrink-0 flex-col justify-between transition-[width] duration-200 ${
          sidebarCompact ? "w-[68px]" : "w-[68px] md:w-[220px]"
        }`}
      >
        <div className="flex flex-col">
          {/* Brand Header aligned with 60px top toolbar */}
          <div
            data-tauri-drag-region
            className={`flex h-[60px] shrink-0 items-center ${
              sidebarCompact
                ? "justify-center px-2"
                : "justify-center px-2 md:justify-between md:px-5"
            }`}
          >
            <button
              type="button"
              onClick={() => onNavigate("home")}
              aria-label="JettKit Home"
              data-brand-target="sidebar"
              className="flex cursor-pointer items-center gap-2.5 rounded-lg text-[var(--text-primary)] focus-visible:outline-2"
            >
              <span
                aria-hidden="true"
                className="jettkit-logo-mask inline-block h-[30px] w-[30px] shrink-0"
              />
              {!sidebarCompact && (
                <span className="hidden text-[19px] font-bold tracking-tight md:inline">
                  JettKit
                </span>
              )}
            </button>

            <button
              type="button"
              onClick={() => setSidebarCompact((v) => !v)}
              aria-label={sidebarCompact ? "Expand sidebar" : "Collapse sidebar"}
              title={sidebarCompact ? "Expand sidebar" : "Collapse sidebar"}
              className="hidden h-7 w-7 cursor-pointer items-center justify-center rounded-md text-[var(--text-muted)] transition-colors hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)] md:inline-flex"
            >
              {sidebarCompact ? (
                <PanelLeftOpen className="h-4 w-4" aria-hidden="true" />
              ) : (
                <PanelLeftClose className="h-4 w-4" aria-hidden="true" />
              )}
            </button>
          </div>

          {/* Navigation Items */}
          <nav className="mt-2 flex flex-col gap-0.5 px-2.5">
            {NAV_ITEMS.map((item, idx) => {
              const Icon = item.icon;
              const isActive = activeRoute === item.id;
              const prevGroup = idx > 0 ? NAV_ITEMS[idx - 1].group : item.group;
              return (
                <div key={item.id}>
                  {idx > 0 && prevGroup !== item.group && (
                    <div className="my-3.5 border-t border-[var(--border-subtle)]" />
                  )}
                  <button
                    type="button"
                    onClick={() => onNavigate(item.id)}
                    aria-current={isActive ? "page" : undefined}
                    aria-label={item.label}
                    title={sidebarCompact ? item.label : undefined}
                    className={`relative flex h-10 w-full cursor-pointer items-center rounded-[10px] px-3 text-[14px] transition-colors ${
                      sidebarCompact
                        ? "justify-center"
                        : "justify-center md:justify-start md:gap-3"
                    } ${
                      isActive
                        ? "bg-[var(--nav-active-bg)] font-medium text-[var(--text-primary)]"
                        : "font-normal text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
                    }`}
                  >
                    <Icon
                      className="h-[18px] w-[18px] shrink-0"
                      strokeWidth={1.75}
                      aria-hidden="true"
                    />
                    {!sidebarCompact && (
                      <span className="hidden truncate md:inline">
                        {item.label}
                      </span>
                    )}
                    {item.id === "queue" && activeQueueCount > 0 && (
                      <span
                        aria-label={`${activeQueueCount} active tasks`}
                        className={`flex h-4 min-w-4 items-center justify-center rounded-full bg-sky-700 px-1 text-[10px] font-semibold text-white dark:bg-sky-600 ${
                          sidebarCompact
                            ? "absolute right-1.5 top-1.5"
                            : "absolute right-1.5 top-1.5 md:static md:ml-auto"
                        }`}
                      >
                        {activeQueueCount}
                      </span>
                    )}
                  </button>
                </div>
              );
            })}
          </nav>
        </div>

        {/* Bottom Settings */}
        <div className="p-2.5 pb-4">
          <button
            type="button"
            onClick={() => onNavigate("settings")}
            aria-current={activeRoute === "settings" ? "page" : undefined}
            aria-label="Settings"
            title={sidebarCompact ? "Settings" : undefined}
            className={`flex h-10 w-full cursor-pointer items-center rounded-[10px] px-3 text-[14px] transition-colors ${
              sidebarCompact
                ? "justify-center"
                : "justify-center md:justify-start md:gap-3"
            } ${
              activeRoute === "settings"
                ? "bg-[var(--nav-active-bg)] font-medium text-[var(--text-primary)]"
                : "font-normal text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
            }`}
          >
            <Settings
              className="h-[18px] w-[18px] shrink-0"
              strokeWidth={1.75}
              aria-hidden="true"
            />
            {!sidebarCompact && (
              <span className="hidden md:inline">Settings</span>
            )}
          </button>
        </div>
      </aside>

      {/* Right Column: Top Toolbar + Scrollable Content */}
      <div className="flex min-w-0 flex-1 flex-col overflow-hidden">
        {/* Top Toolbar (60px) */}
        <header
          data-tauri-drag-region
          className="flex h-[60px] shrink-0 select-none items-center justify-between gap-4 px-6 md:px-8"
        >
          <div
            data-tauri-drag-region
            className="flex min-w-0 flex-1 items-center gap-2.5"
          >
            <h1
              data-tauri-drag-region
              className="truncate text-[20px] font-semibold tracking-tight text-[var(--text-primary)]"
            >
              {ROUTE_TITLES[activeRoute]}
            </h1>
            {isDemoMode && (
              <span
                title="Browser preview using simulated data. No local files are modified."
                className="inline-flex shrink-0 items-center rounded-md bg-[var(--pill-bg)] px-2 py-0.5 text-[12px] font-medium text-[var(--text-secondary)]"
              >
                Demo
              </span>
            )}
          </div>

          <div className="flex shrink-0 items-center gap-2.5">
            <button
              ref={searchTriggerRef}
              type="button"
              onClick={() => {
                setPaletteActiveIdx(0);
                setPaletteOpen(true);
              }}
              aria-label="Search tools (Ctrl+K)"
              className="hidden h-9 w-[220px] cursor-pointer items-center justify-between rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3 text-[13px] text-[var(--text-secondary)] transition-colors hover:border-[var(--border-strong)] hover:text-[var(--text-primary)] sm:inline-flex lg:w-[248px]"
            >
              <span className="flex items-center gap-2">
                <Search className="h-4 w-4 text-[var(--text-muted)]" aria-hidden="true" />
                <span>Search tools</span>
              </span>
              <kbd className="rounded-md bg-[var(--bg-elevated)] px-1.5 py-0.5 text-[11px] font-medium text-[var(--text-secondary)]">
                Ctrl K
              </kbd>
            </button>

            <button
              type="button"
              onClick={() => {
                setPaletteActiveIdx(0);
                setPaletteOpen(true);
              }}
              aria-label="Search tools (Ctrl+K)"
              title="Search tools (Ctrl+K)"
              className="inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)] sm:hidden"
            >
              <Search className="h-4 w-4" aria-hidden="true" />
            </button>

            <button
              type="button"
              onClick={onToggleTheme}
              aria-label={`Switch to ${resolvedTheme === "dark" ? "light" : "dark"} theme`}
              title={`Theme: ${resolvedTheme === "dark" ? "Dark" : "Light"}`}
              className="inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-[10px] text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)]"
            >
              {resolvedTheme === "dark" ? (
                <Sun className="h-[18px] w-[18px]" strokeWidth={1.75} aria-hidden="true" />
              ) : (
                <Moon className="h-[18px] w-[18px]" strokeWidth={1.75} aria-hidden="true" />
              )}
            </button>

            {/* Desktop window controls */}
            <div className="ml-1 flex items-center gap-1">
              <button
                type="button"
                onClick={handleMinimize}
                aria-label="Minimize window"
                title="Minimize"
                className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-md text-[var(--text-secondary)] transition-colors hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)] focus-visible:outline-2"
              >
                <Minus className="h-4 w-4" strokeWidth={1.75} aria-hidden="true" />
              </button>
              <button
                type="button"
                onClick={handleToggleMaximize}
                aria-label={isMaximized ? "Restore window" : "Maximize window"}
                title={isMaximized ? "Restore" : "Maximize"}
                className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-md text-[var(--text-secondary)] transition-colors hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)] focus-visible:outline-2"
              >
                {isMaximized ? (
                  <Copy className="h-3.5 w-3.5" strokeWidth={1.75} aria-hidden="true" />
                ) : (
                  <Square className="h-3.5 w-3.5" strokeWidth={1.75} aria-hidden="true" />
                )}
              </button>
              <button
                type="button"
                onClick={handleClose}
                aria-label="Close window"
                title="Close"
                className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-md text-[var(--text-secondary)] transition-colors hover:bg-red-500/90 hover:text-white focus-visible:outline-2"
              >
                <X className="h-4 w-4" strokeWidth={1.75} aria-hidden="true" />
              </button>
            </div>
          </div>
        </header>

        {/* Scrollable Content Canvas */}
        <main
          id="main-content"
          ref={mainRef}
          tabIndex={-1}
          className="min-w-0 flex-1 overflow-y-auto px-5 pb-8 pt-1 focus:outline-none md:px-7"
        >
          <div className="mx-auto w-full max-w-[1680px]">{children}</div>
        </main>
      </div>

      {/* Command Palette (Ctrl+K) */}
      {paletteOpen && (
        <div
          role="dialog"
          aria-modal="true"
          aria-label="Command palette"
          className="fixed inset-0 z-50 flex items-start justify-center bg-black/45 p-4 pt-20 backdrop-blur-xs"
          onClick={() => closePalette(true)}
        >
          <div
            className="solid-panel w-full max-w-lg overflow-hidden rounded-[20px]"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-center gap-2.5 border-b border-[var(--border-subtle)] px-4 py-3">
              <Search
                className="h-4 w-4 text-[var(--text-muted)]"
                aria-hidden="true"
              />
              <input
                type="text"
                autoFocus
                aria-label="Search tools and views"
                value={paletteQuery}
                onChange={(e) => {
                  setPaletteQuery(e.target.value);
                  setPaletteActiveIdx(0);
                }}
                onKeyDown={(e) => {
                  if (filteredCommands.length === 0) return;
                  if (e.key === "ArrowDown") {
                    e.preventDefault();
                    setPaletteActiveIdx((i) => (i + 1) % filteredCommands.length);
                  } else if (e.key === "ArrowUp") {
                    e.preventDefault();
                    setPaletteActiveIdx(
                      (i) => (i - 1 + filteredCommands.length) % filteredCommands.length
                    );
                  } else if (e.key === "Enter") {
                    e.preventDefault();
                    const chosen = filteredCommands[paletteActiveIdx] ?? filteredCommands[0];
                    if (chosen) {
                      onNavigate(chosen.id);
                      closePalette(false);
                    }
                  }
                }}
                placeholder="Jump to studio, queue, history, or settings..."
                className="w-full bg-transparent text-sm text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
              />
              <kbd className="rounded border border-[var(--border-subtle)] px-1.5 py-0.5 text-[10px] text-[var(--text-muted)]">
                Esc
              </kbd>
            </div>

            <div className="max-h-72 overflow-y-auto p-2" role="listbox" aria-label="Available commands">
              {filteredCommands.length === 0 ? (
                <p className="px-3 py-6 text-center text-sm text-[var(--text-muted)]">
                  No matching tools found.
                </p>
              ) : (
                filteredCommands.map((cmd, idx) => {
                  const isHighlighted = idx === paletteActiveIdx;
                  return (
                    <button
                      key={cmd.id}
                      type="button"
                      role="option"
                      aria-selected={isHighlighted}
                      onMouseEnter={() => setPaletteActiveIdx(idx)}
                      onClick={() => {
                        onNavigate(cmd.id);
                        closePalette(false);
                      }}
                      className={`flex w-full cursor-pointer items-center justify-between rounded-[12px] px-3 py-2.5 text-left transition-colors ${
                        isHighlighted
                          ? "bg-[var(--nav-active-bg)]"
                          : "hover:bg-[var(--bg-elevated)]"
                      }`}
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
                  );
                })
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
