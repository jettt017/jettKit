import { useEffect, useState } from "react";
import { getJettKitService } from "../../services";
import type { AppSettings, EngineCapability, ThemeMode } from "../../services/types";

interface SettingsViewProps {
  settings: AppSettings;
  onUpdateSettings: (patch: Partial<AppSettings>) => void;
}

export function SettingsView({ settings, onUpdateSettings }: SettingsViewProps) {
  const [capabilities, setCapabilities] = useState<EngineCapability[]>([]);

  useEffect(() => {
    void getJettKitService().getCapabilities().then(setCapabilities);
  }, []);

  return (
    <div className="space-y-5">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Settings</h1>
        <p className="text-sm text-[var(--text-secondary)]">
          Local preferences for appearance, output location, performance, and engine status.
        </p>
      </div>

      {/* Appearance */}
      <section className="solid-panel space-y-4 rounded-[20px] p-5">
        <h2 className="text-sm font-semibold uppercase tracking-wider text-[var(--text-muted)]">
          Appearance & Accessibility
        </h2>

        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <p className="text-sm font-medium">Theme</p>
            <p className="text-xs text-[var(--text-secondary)]">
              Follow Windows system theme or force Light / Dark mode.
            </p>
          </div>
          <div className="flex gap-1.5">
            {(["system", "light", "dark"] as ThemeMode[]).map((mode) => (
              <button
                key={mode}
                type="button"
                onClick={() => onUpdateSettings({ theme: mode })}
                className={`cursor-pointer rounded-[10px] border px-3 py-1.5 text-xs font-medium capitalize ${
                  settings.theme === mode
                    ? "border-[var(--accent-primary)] bg-[var(--accent-primary)] text-[var(--accent-primary-fg)]"
                    : "border-[var(--border-glass)] bg-[var(--bg-elevated)]"
                }`}
              >
                {mode}
              </button>
            ))}
          </div>
        </div>

        <label className="flex cursor-pointer items-center justify-between gap-3 border-t border-[var(--border-glass)] pt-3">
          <div>
            <p className="text-sm font-medium">Reduced motion</p>
            <p className="text-xs text-[var(--text-secondary)]">
              Disables decorative transitions and hover parallax.
            </p>
          </div>
          <input
            type="checkbox"
            checked={settings.reducedMotion}
            onChange={(e) =>
              onUpdateSettings({ reducedMotion: e.target.checked })
            }
            className="h-4 w-4 accent-sky-500"
          />
        </label>

        <label className="flex cursor-pointer items-center justify-between gap-3 border-t border-[var(--border-glass)] pt-3">
          <div>
            <p className="text-sm font-medium">Reduced transparency</p>
            <p className="text-xs text-[var(--text-secondary)]">
              Replaces glass blur surfaces and ambient glow with solid panels.
            </p>
          </div>
          <input
            type="checkbox"
            checked={settings.reducedTransparency}
            onChange={(e) =>
              onUpdateSettings({ reducedTransparency: e.target.checked })
            }
            className="h-4 w-4 accent-sky-500"
          />
        </label>
      </section>

      {/* Output & Performance */}
      <section className="solid-panel space-y-4 rounded-[20px] p-5">
        <h2 className="text-sm font-semibold uppercase tracking-wider text-[var(--text-muted)]">
          Output & Performance
        </h2>

        <div>
          <label htmlFor="default-out-dir" className="text-sm font-medium">
            Default output folder
          </label>
          <input
            id="default-out-dir"
            type="text"
            value={settings.defaultOutputDir}
            onChange={(e) =>
              onUpdateSettings({ defaultOutputDir: e.target.value })
            }
            className="mt-1.5 w-full rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-canvas)] px-3 py-2 text-xs"
          />
        </div>

        <div className="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--border-glass)] pt-3">
          <div>
            <p className="text-sm font-medium">Max heavy jobs in parallel</p>
            <p className="text-xs text-[var(--text-secondary)]">
              Defaults to 1 so the UI stays responsive on laptops.
            </p>
          </div>
          <select
            aria-label="Max heavy jobs in parallel"
            value={settings.maxConcurrency}
            onChange={(e) =>
              onUpdateSettings({ maxConcurrency: Number(e.target.value) })
            }
            className="rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-canvas)] px-3 py-1.5 text-xs"
          >
            <option value={1}>1 (Recommended)</option>
            <option value={2}>2</option>
          </select>
        </div>
      </section>

      {/* About & Engines */}
      <section className="solid-panel space-y-3 rounded-[20px] p-5">
        <h2 className="text-sm font-semibold uppercase tracking-wider text-[var(--text-muted)]">
          About & Engine Status
        </h2>
        <div className="divide-y divide-[var(--border-glass)]">
          {capabilities.map((cap) => (
            <div
              key={cap.id}
              className="flex flex-wrap items-center justify-between gap-2 py-2.5 text-xs"
            >
              <div>
                <p className="font-semibold text-[var(--text-primary)]">
                  {cap.name}{" "}
                  <span className="font-normal text-[var(--text-muted)]">
                    ({cap.version})
                  </span>
                </p>
                <p className="text-[var(--text-secondary)]">{cap.notes}</p>
              </div>
              <span
                className={`rounded-full px-2.5 py-0.5 text-[11px] font-medium ${
                  cap.status === "ready"
                    ? "bg-emerald-500/15 text-emerald-800 dark:text-emerald-300"
                    : "bg-amber-500/15 text-amber-800 dark:text-amber-300"
                }`}
              >
                {cap.status === "ready" ? "Audited" : "Pending MSVC"}
              </span>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
