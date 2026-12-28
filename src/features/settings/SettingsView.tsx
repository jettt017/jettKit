import { useEffect, useState } from "react";
import {
  AlertTriangle,
  Check,
  Cpu,
  FileText,
  Film,
  FolderOpen,
  HardDrive,
  Image as ImageIcon,
  Layers,
  Link2,
  Rocket,
  RotateCcw,
  Trash2,
  Wind,
} from "lucide-react";
import { getVersion } from "@tauri-apps/api/app";
import packageJson from "../../../package.json";
import heroFolder from "../../assets/illustrations/hero-folder.webp";
import { GlassSelect } from "../../components/GlassSelect";
import { formatBytes, getJettKitService } from "../../services";
import { thumbnailService } from "../../services/thumbnailService";
import type {
  AppSettings,
  EngineCapability,
  ThemeMode,
  ThumbnailCacheStats,
  TransparencyMode,
} from "../../services/types";

interface SettingsViewProps {
  settings: AppSettings;
  isDemoMode: boolean;
  onUpdateSettings: (patch: Partial<AppSettings>) => void;
  onReplayOnboarding: () => void;
  onShowNotice: (msg: string) => void;
}

const THEME_OPTIONS: Array<{ value: ThemeMode; label: string }> = [
  { value: "system", label: "System" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];

function ThemePreviewThumbnail({ mode }: { mode: ThemeMode }) {
  const isDark = mode === "dark";
  const isSystem = mode === "system";

  return (
    <div
      className={`relative aspect-[16/10] w-full overflow-hidden rounded-[16px] p-3.5 ${
        isDark
          ? "bg-gradient-to-br from-sky-400/35 via-indigo-400/25 to-violet-400/35 dark:from-sky-500/25 dark:via-indigo-500/20 dark:to-violet-500/25"
          : "bg-gradient-to-br from-sky-300/45 via-blue-200/45 to-violet-300/45 dark:from-sky-500/25 dark:via-indigo-400/20 dark:to-violet-400/25"
      }`}
    >
      {/* Mini app window frame */}
      <div
        className={`relative flex h-full w-full overflow-hidden rounded-[10px] border shadow-md ${
          isDark
            ? "border-white/15 bg-[#151822]"
            : "border-black/10 bg-[#f7f8fc]"
        }`}
      >
        {/* Left mini sidebar */}
        <div
          className={`flex w-[28%] flex-col gap-1.5 border-r p-2 ${
            isDark || isSystem
              ? "border-white/10 bg-[#181c28]"
              : "border-black/8 bg-white/90"
          }`}
        >
          <span
            className={`mb-1 h-2.5 w-2.5 rounded-sm ${
              isDark || isSystem ? "bg-white/90" : "bg-[#111318]"
            }`}
          />
          <span
            className={`h-1.5 w-8 rounded-full ${
              isDark || isSystem ? "bg-white/25" : "bg-black/20"
            }`}
          />
          <span
            className={`h-1.5 w-6 rounded-full ${
              isDark || isSystem ? "bg-white/15" : "bg-black/12"
            }`}
          />
          <span
            className={`h-1.5 w-7 rounded-full ${
              isDark || isSystem ? "bg-white/15" : "bg-black/12"
            }`}
          />
        </div>

        {/* Right mini canvas */}
        <div
          className={`relative flex flex-1 flex-col justify-between p-2 ${
            isDark
              ? "bg-gradient-to-br from-[#161a26] via-[#1c2336] to-[#23203a]"
              : "bg-gradient-to-br from-[#eef4fc] via-[#e9f0fd] to-[#f4edf9]"
          }`}
        >
          {/* System split overlay (left dark diagonal, right light) */}
          {isSystem && (
            <div
              aria-hidden="true"
              className="pointer-events-none absolute inset-0 bg-[#151822]"
              style={{
                clipPath: "polygon(0 0, 42% 0, 12% 100%, 0 100%)",
              }}
            />
          )}

          {/* Mini window controls */}
          <div className="relative z-10 flex justify-end gap-1">
            <span
              className={`h-1 w-1.5 rounded-full ${
                isDark ? "bg-white/40" : "bg-black/30"
              }`}
            />
            <span
              className={`h-1 w-1 rounded-xs ${
                isDark ? "bg-white/40" : "bg-black/30"
              }`}
            />
            <span
              className={`h-1 w-1 rounded-full ${
                isDark ? "bg-white/40" : "bg-black/30"
              }`}
            />
          </div>

          {/* Local hero-folder.webp */}
          <div className="relative z-10 flex flex-1 items-center justify-center">
            <img
              src={heroFolder}
              alt=""
              aria-hidden="true"
              draggable={false}
              className="h-[74%] w-auto object-contain drop-shadow-md select-none"
            />
          </div>
        </div>
      </div>
    </div>
  );
}

function ToggleSwitch({
  id,
  checked,
  onChange,
  ariaLabel,
}: {
  id: string;
  checked: boolean;
  onChange: (next: boolean) => void;
  ariaLabel: string;
}) {
  return (
    <button
      id={id}
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={ariaLabel}
      onClick={() => onChange(!checked)}
      className={`relative inline-flex h-7 w-12 shrink-0 cursor-pointer items-center rounded-full border transition-colors ${
        checked
          ? "border-[var(--accent-primary)] bg-[var(--accent-primary)]"
          : "border-[var(--border-strong)] bg-[var(--bg-elevated)]"
      }`}
    >
      <span
        className={`inline-block h-5 w-5 rounded-full bg-white shadow-sm transition-transform dark:bg-[#111318] ${
          checked
            ? "translate-x-6 dark:bg-[#111318]"
            : "translate-x-0.5 dark:bg-[#f5f6fa]"
        }`}
      />
    </button>
  );
}

function EngineIcon({ id }: { id: string }) {
  if (id === "ffmpeg") {
    return <Film className="h-5 w-5 text-[var(--text-secondary)]" aria-hidden="true" />;
  }
  if (id === "ytdlp") {
    return <Link2 className="h-5 w-5 text-[var(--text-secondary)]" aria-hidden="true" />;
  }
  if (id === "image-rust") {
    return (
      <ImageIcon className="h-5 w-5 text-[var(--text-secondary)]" aria-hidden="true" />
    );
  }
  return <FileText className="h-5 w-5 text-[var(--text-secondary)]" aria-hidden="true" />;
}

export function SettingsView({
  settings,
  isDemoMode,
  onUpdateSettings,
  onReplayOnboarding,
  onShowNotice,
}: SettingsViewProps) {
  const [capabilities, setCapabilities] = useState<EngineCapability[]>([]);
  const [appVersion, setAppVersion] = useState<string>(packageJson.version);
  const [folderHint, setFolderHint] = useState<string | null>(null);
  const [folderError, setFolderError] = useState<string | null>(null);
  const [cacheStats, setCacheStats] = useState<ThumbnailCacheStats | null>(null);
  const [clearingCache, setClearingCache] = useState(false);
  const [refreshingCaps, setRefreshingCaps] = useState(false);

  useEffect(() => {
    let active = true;
    void getJettKitService()
      .getCapabilities()
      .then((caps) => {
        if (active) setCapabilities(caps);
      });
    if (!isDemoMode) {
      void getVersion()
        .then((ver) => {
          if (active && ver) setAppVersion(ver);
        })
        .catch(() => {
          // Fallback to packageJson.version
        });
      void thumbnailService.getCacheStats().then((stats) => {
        if (active && stats) setCacheStats(stats);
      });
    }
    return () => {
      active = false;
    };
  }, [isDemoMode]);

  const handleRefreshCapabilities = async () => {
    setRefreshingCaps(true);
    try {
      const caps = await getJettKitService().getCapabilities(true);
      setCapabilities(caps);
      onShowNotice("Engine status refreshed.");
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      onShowNotice(`Failed to refresh engine status: ${msg}`);
    } finally {
      setRefreshingCaps(false);
    }
  };

  const handleClearPreviewCache = async () => {
    if (isDemoMode) {
      onShowNotice("Preview cache is only used in the native desktop app.");
      return;
    }
    setClearingCache(true);
    try {
      const updated = await thumbnailService.clearCache();
      if (updated) {
        setCacheStats(updated);
      }
      onShowNotice("Preview cache cleared. Your media files were not affected.");
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      onShowNotice(`Failed to clear preview cache: ${msg}`);
    } finally {
      setClearingCache(false);
    }
  };

  const handleThemeKeyDown = (
    e: React.KeyboardEvent<HTMLButtonElement>,
    idx: number
  ) => {
    if (e.key === "ArrowRight" || e.key === "ArrowDown") {
      e.preventDefault();
      const next = THEME_OPTIONS[(idx + 1) % THEME_OPTIONS.length];
      onUpdateSettings({ theme: next.value });
    } else if (e.key === "ArrowLeft" || e.key === "ArrowUp") {
      e.preventDefault();
      const prev =
        THEME_OPTIONS[(idx - 1 + THEME_OPTIONS.length) % THEME_OPTIONS.length];
      onUpdateSettings({ theme: prev.value });
    }
  };

  const handleBrowseFolder = async () => {
    setFolderError(null);
    if (isDemoMode) {
      const msg =
        "Browser preview cannot open a native Windows folder picker. Edit the path directly or run the desktop app.";
      setFolderHint(msg);
      onShowNotice(msg);
      return;
    }
    const service = getJettKitService();
    try {
      const picked = await service.pickOutputFolder?.(settings.defaultOutputDir);
      if (!picked) return;
      if (service.validateOutputFolder) {
        await service.validateOutputFolder(picked);
      }
      setFolderHint(null);
      setFolderError(null);
      onUpdateSettings({ defaultOutputDir: picked });
      onShowNotice("Default output folder updated.");
    } catch (err) {
      const msg =
        err instanceof Error
          ? err.message
          : typeof err === "string"
            ? err
            : "Selected folder is not writable.";
      setFolderError(msg);
      onShowNotice(msg);
    }
  };

  const handleValidateManualFolder = async () => {
    if (isDemoMode || !settings.defaultOutputDir.trim()) return;
    const service = getJettKitService();
    if (!service.validateOutputFolder) return;
    try {
      await service.validateOutputFolder(settings.defaultOutputDir);
      setFolderError(null);
    } catch (err) {
      const msg =
        err instanceof Error
          ? err.message
          : typeof err === "string"
            ? err
            : "Folder is not writable.";
      setFolderError(msg);
    }
  };

  return (
    <div className="space-y-9 pb-8">
      {/* Appearance */}
      <section className="space-y-5" aria-labelledby="settings-appearance-heading">
        <h2
          id="settings-appearance-heading"
          className="text-[22px] font-bold tracking-tight text-[var(--text-primary)]"
        >
          Appearance
        </h2>

        {/* Theme Radio Group with visual previews */}
        <div
          role="radiogroup"
          aria-label="Theme preference"
          className="grid grid-cols-1 gap-5 sm:grid-cols-3"
        >
          {THEME_OPTIONS.map((opt, idx) => {
            const isSelected = settings.theme === opt.value;
            return (
              <button
                key={opt.value}
                type="button"
                role="radio"
                aria-checked={isSelected}
                onClick={() => onUpdateSettings({ theme: opt.value })}
                onKeyDown={(e) => handleThemeKeyDown(e, idx)}
                className="group flex cursor-pointer flex-col items-center gap-3 text-center focus-visible:outline-none"
              >
                <div
                  className={`w-full rounded-[20px] p-1.5 transition-all ${
                    isSelected
                      ? "ring-2 ring-[var(--accent-primary)]"
                      : "ring-1 ring-transparent hover:ring-[var(--border-strong)]"
                  } group-focus-visible:ring-2 group-focus-visible:ring-[var(--focus-ring)]`}
                >
                  <ThemePreviewThumbnail mode={opt.value} />
                </div>

                <span className="inline-flex items-center gap-2 text-[15px] font-medium text-[var(--text-primary)]">
                  <span
                    className={`flex h-5 w-5 items-center justify-center rounded-full border transition-colors ${
                      isSelected
                        ? "border-[var(--accent-primary)] bg-[var(--accent-primary)] text-[var(--accent-primary-fg)]"
                        : "border-[var(--border-strong)] bg-transparent"
                    }`}
                  >
                    {isSelected && (
                      <Check className="h-3.5 w-3.5" strokeWidth={2.5} aria-hidden="true" />
                    )}
                  </span>
                  <span>{opt.label}</span>
                </span>
              </button>
            );
          })}
        </div>

        {/* Accessibility toggles */}
        <div className="divide-y divide-[var(--border-subtle)] border-y border-[var(--border-subtle)]">
          <div className="flex items-center justify-between gap-4 py-4">
            <div className="flex min-w-0 items-center gap-3.5">
              <Wind
                className="h-5 w-5 shrink-0 text-[var(--text-secondary)]"
                aria-hidden="true"
              />
              <div className="min-w-0">
                <label
                  htmlFor="toggle-reduce-motion"
                  className="block cursor-pointer text-[15px] font-semibold text-[var(--text-primary)]"
                >
                  Reduce motion
                </label>
                <p className="text-[13px] text-[var(--text-secondary)]">
                  Minimize animations in the interface.
                </p>
              </div>
            </div>
            <ToggleSwitch
              id="toggle-reduce-motion"
              checked={settings.reducedMotion}
              onChange={(val) => onUpdateSettings({ reducedMotion: val })}
              ariaLabel="Reduce motion"
            />
          </div>

          <div className="flex flex-col gap-3 py-4 sm:flex-row sm:items-center sm:justify-between">
            <div className="flex min-w-0 items-center gap-3.5">
              <Layers
                className="h-5 w-5 shrink-0 text-[var(--text-secondary)]"
                aria-hidden="true"
              />
              <div className="min-w-0">
                <p className="text-[15px] font-semibold text-[var(--text-primary)]">
                  Transparency mode
                </p>
                <p className="text-[13px] text-[var(--text-secondary)]">
                  Follow Windows settings, keep full glass blur, or reduce blur to lower WebView2 GPU load.
                </p>
              </div>
            </div>
            <div className="w-56 shrink-0">
              <GlassSelect<TransparencyMode>
                ariaLabel="Transparency mode"
                value={settings.transparencyMode}
                onChange={(val) =>
                  onUpdateSettings({
                    transparencyMode: val,
                    reducedTransparency: val === "reduced",
                  })
                }
                size="sm"
                align="right"
                options={[
                  { value: "system", label: "System (default)" },
                  { value: "full", label: "Full Transparency" },
                  { value: "reduced", label: "Reduced Transparency" },
                ]}
              />
            </div>
          </div>

          <div className="flex items-center justify-between gap-4 py-4">
            <div className="flex min-w-0 items-center gap-3.5">
              <RotateCcw
                className="h-5 w-5 shrink-0 text-[var(--text-secondary)]"
                aria-hidden="true"
              />
              <div className="min-w-0">
                <p className="text-[15px] font-semibold text-[var(--text-primary)]">
                  Onboarding walkthrough
                </p>
                <p className="text-[13px] text-[var(--text-secondary)]">
                  Revisit the 5-step welcome tour without resetting your files or queue.
                </p>
              </div>
            </div>
            <button
              type="button"
              onClick={onReplayOnboarding}
              className="inline-flex h-10 shrink-0 cursor-pointer items-center rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-surface)] px-4 text-[14px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)]"
            >
              Replay onboarding
            </button>
          </div>
        </div>
      </section>

      {/* Output & performance */}
      <section className="space-y-4" aria-labelledby="settings-output-heading">
        <h2
          id="settings-output-heading"
          className="text-[22px] font-bold tracking-tight text-[var(--text-primary)]"
        >
          Output & performance
        </h2>

        <div className="divide-y divide-[var(--border-subtle)] border-y border-[var(--border-subtle)]">
          {/* Default output folder */}
          <div className="space-y-2 py-4">
            <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
              <div className="flex min-w-[200px] items-center gap-3.5">
                <FolderOpen
                  className="h-5 w-5 shrink-0 text-[var(--text-secondary)]"
                  aria-hidden="true"
                />
                <label
                  htmlFor="default-out-dir"
                  className="text-[15px] font-semibold text-[var(--text-primary)]"
                >
                  Default output folder
                </label>
              </div>

              <div className="flex flex-1 items-center gap-2.5 sm:max-w-xl">
                <input
                  id="default-out-dir"
                  type="text"
                  value={settings.defaultOutputDir}
                  onChange={(e) => {
                    setFolderHint(null);
                    setFolderError(null);
                    onUpdateSettings({ defaultOutputDir: e.target.value });
                  }}
                  onBlur={() => void handleValidateManualFolder()}
                  className="h-10 min-w-0 flex-1 rounded-[10px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3.5 text-[14px] text-[var(--text-primary)] focus:border-[var(--border-strong)]"
                />
                <button
                  type="button"
                  onClick={() => void handleBrowseFolder()}
                  className="inline-flex h-10 shrink-0 cursor-pointer items-center rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-surface)] px-4 text-[14px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)]"
                >
                  Browse
                </button>
              </div>
            </div>
            {folderError && (
              <p
                role="alert"
                className="flex items-center gap-1.5 text-[12px] font-medium text-rose-600 dark:text-rose-400 sm:pl-9"
              >
                <AlertTriangle className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
                <span>{folderError}</span>
              </p>
            )}
            {folderHint && !folderError && (
              <p className="text-[12px] text-[var(--text-secondary)] sm:pl-9">
                {folderHint}
              </p>
            )}
          </div>

          {/* Parallel tasks */}
          <div className="space-y-2 py-4">
            <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
              <div className="flex min-w-0 items-center gap-3.5">
                <Rocket
                  className="h-5 w-5 shrink-0 text-[var(--text-secondary)]"
                  aria-hidden="true"
                />
                <div className="min-w-0">
                  <p className="text-[15px] font-semibold text-[var(--text-primary)]">
                    Parallel heavy tasks
                  </p>
                  <p className="text-[13px] text-[var(--text-secondary)]">
                    Maximum number of heavy media jobs running at the same time (1 default, max 2).
                  </p>
                </div>
              </div>

              <div className="w-56 shrink-0">
                <GlassSelect<number>
                  ariaLabel="Parallel heavy tasks"
                  value={Math.min(2, Math.max(1, settings.maxConcurrency))}
                  onChange={(val) => onUpdateSettings({ maxConcurrency: val })}
                  size="sm"
                  align="right"
                  options={[
                    { value: 1, label: "1 (recommended)" },
                    { value: 2, label: "2 (higher RAM/CPU)" },
                  ]}
                />
              </div>
            </div>
            {settings.maxConcurrency >= 2 && (
              <p className="flex items-center gap-1.5 text-[12px] text-amber-700 dark:text-amber-300 sm:pl-9">
                <AlertTriangle className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
                <span>
                  Running 2 heavy jobs concurrently increases RAM and CPU usage on laptops.
                </span>
              </p>
            )}
          </div>

          {/* Hardware acceleration */}
          <div className="flex flex-col gap-3 py-4 sm:flex-row sm:items-center sm:justify-between">
            <div className="flex min-w-0 items-center gap-3.5">
              <Cpu
                className="h-5 w-5 shrink-0 text-[var(--text-secondary)]"
                aria-hidden="true"
              />
              <div className="min-w-0">
                <p className="text-[15px] font-semibold text-[var(--text-primary)]">
                  Hardware acceleration
                </p>
                <p className="text-[13px] text-[var(--text-secondary)]">
                  Use GPU encoding when available with automatic CPU fallback.
                </p>
              </div>
            </div>

            <div className="w-56 shrink-0">
              <GlassSelect<"auto" | "cpu_only">
                ariaLabel="Hardware acceleration"
                value={settings.hardwareAcceleration}
                onChange={(val) => onUpdateSettings({ hardwareAcceleration: val })}
                size="sm"
                align="right"
                options={[
                  { value: "auto", label: "Auto (GPU + fallback)" },
                  { value: "cpu_only", label: "CPU only" },
                ]}
              />
            </div>
          </div>

          {/* Preview cache */}
          <div className="flex flex-col gap-3 py-4 sm:flex-row sm:items-center sm:justify-between">
            <div className="flex min-w-0 items-center gap-3.5">
              <HardDrive
                className="h-5 w-5 shrink-0 text-[var(--text-secondary)]"
                aria-hidden="true"
              />
              <div className="min-w-0">
                <p className="text-[15px] font-semibold text-[var(--text-primary)]">
                  Preview cache
                </p>
                <p className="text-[13px] text-[var(--text-secondary)]">
                  {isDemoMode
                    ? "Local thumbnail cache is active in the Windows desktop app."
                    : cacheStats
                      ? `${formatBytes(cacheStats.diskBytes)} used across ${cacheStats.diskEntries} cached ${cacheStats.diskEntries === 1 ? "preview" : "previews"} (limit ${formatBytes(cacheStats.maxDiskBytes)}).`
                      : "Stores local media thumbnails for faster browsing. Never deletes original files."}
                </p>
              </div>
            </div>

            <button
              type="button"
              disabled={clearingCache || isDemoMode}
              onClick={() => void handleClearPreviewCache()}
              className="inline-flex h-10 shrink-0 cursor-pointer items-center gap-2 rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-surface)] px-4 text-[14px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)] disabled:cursor-not-allowed disabled:opacity-50"
            >
              <Trash2 className="h-4 w-4 text-[var(--text-secondary)]" aria-hidden="true" />
              <span>{clearingCache ? "Clearing..." : "Clear preview cache"}</span>
            </button>
          </div>
        </div>
      </section>

      {/* Engine status */}
      <section className="space-y-4" aria-labelledby="settings-engine-heading">
        <div className="flex items-center justify-between gap-3">
          <h2
            id="settings-engine-heading"
            className="text-[22px] font-bold tracking-tight text-[var(--text-primary)]"
          >
            Engine status
          </h2>
          <button
            type="button"
            disabled={refreshingCaps}
            onClick={() => void handleRefreshCapabilities()}
            className="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-[9px] border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3 text-[12px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)] disabled:cursor-not-allowed disabled:opacity-50"
          >
            <span>{refreshingCaps ? "Checking…" : "Refresh status"}</span>
          </button>
        </div>

        <div className="divide-y divide-[var(--border-subtle)] border-t border-[var(--border-subtle)]">
          {capabilities.map((cap) => {
            const isConnected = cap.status === "connected";
            return (
              <div
                key={cap.id}
                className="flex items-center justify-between gap-4 py-3.5"
              >
                <div className="flex min-w-0 items-center gap-3.5">
                  <EngineIcon id={cap.id} />
                  <div className="min-w-0">
                    <span className="text-[15px] font-semibold text-[var(--text-primary)]">
                      {cap.name}
                    </span>
                    {cap.version && (
                      <span className="ml-2 text-[13px] text-[var(--text-muted)]">
                        {cap.version}
                      </span>
                    )}
                    {cap.notes && (
                      <p className="mt-0.5 text-[12px] text-[var(--text-secondary)]">
                        {cap.notes}
                      </p>
                    )}
                  </div>
                </div>

                <span className="inline-flex shrink-0 items-center gap-2 text-[14px] text-[var(--text-secondary)]">
                  <span
                    aria-hidden="true"
                    className={`h-2.5 w-2.5 rounded-full ${
                      isConnected
                        ? "bg-emerald-500"
                        : cap.status === "error"
                          ? "bg-amber-500"
                          : "bg-[var(--text-muted)]/60"
                    }`}
                  />
                  <span>
                    {isConnected
                      ? "Connected"
                      : cap.status === "error"
                        ? "Failed to run"
                        : cap.status === "unavailable"
                          ? "Unavailable"
                          : "Not connected"}
                  </span>
                </span>
              </div>
            );
          })}
        </div>
      </section>
      {/* About */}
      <section className="space-y-3" aria-labelledby="settings-about-heading">
        <h2
          id="settings-about-heading"
          className="text-[22px] font-bold tracking-tight text-[var(--text-primary)]"
        >
          About
        </h2>
        <div className="flex flex-wrap items-center justify-between gap-3 border-y border-[var(--border-subtle)] py-3.5 text-[14px]">
          <div className="min-w-0">
            <p className="font-semibold text-[var(--text-primary)]">JettKit</p>
            <p className="text-[12px] text-[var(--text-secondary)]">
              Local-first desktop utility for Windows x64
            </p>
          </div>
          <span
            data-testid="app-version"
            className="rounded-full border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3 py-1 font-mono text-[13px] font-medium text-[var(--text-primary)]"
          >
            v{appVersion}
          </span>
        </div>
      </section>
    </div>
  );
}
