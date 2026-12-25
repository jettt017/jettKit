import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type CSSProperties,
  type KeyboardEvent,
  type MouseEvent,
} from "react";
import {
  ArrowRight,
  ArrowUpRight,
  Folder,
  Monitor,
  Moon,
  Sun,
} from "lucide-react";
import "../../assets/onboarding/glow.css";
import artWelcome from "../../assets/onboarding/01-welcome.webp";
import artDownloader from "../../assets/onboarding/02-downloader.webp";
import artMedia from "../../assets/onboarding/03-media.webp";
import artPdf from "../../assets/onboarding/04-pdf.webp";
import artPersonalization from "../../assets/onboarding/05-personalization.webp";
import type { AppSettings, ThemeMode } from "../../services/types";

interface OnboardingStep {
  number: string;
  label: string;
  artKey: "welcome" | "downloader" | "media" | "pdf" | "personalization";
  image: string;
  headlinePrimary: string;
  headlineSerif: string;
  description: string;
}

const ONBOARDING_STEPS: OnboardingStep[] = [
  {
    number: "01",
    label: "WELCOME",
    artKey: "welcome",
    image: artWelcome,
    headlinePrimary: "Everything you need.",
    headlineSerif: "In one place.",
    description:
      "Download, convert and compress your files in one desktop app.",
  },
  {
    number: "02",
    label: "DOWNLOADER",
    artKey: "downloader",
    image: artDownloader,
    headlinePrimary: "Save what",
    headlineSerif: "inspires you.",
    description: "Download videos you own or have permission to save.",
  },
  {
    number: "03",
    label: "MEDIA STUDIO",
    artKey: "media",
    image: artMedia,
    headlinePrimary: "Create more.",
    headlineSerif: "With less effort.",
    description:
      "Trim videos, resize images and convert audio in one workspace.",
  },
  {
    number: "04",
    label: "PDF STUDIO",
    artKey: "pdf",
    image: artPdf,
    headlinePrimary: "Documents,",
    headlineSerif: "simplified.",
    description: "Merge, split and compress PDFs, or turn pages into images.",
  },
  {
    number: "05",
    label: "PERSONALIZATION",
    artKey: "personalization",
    image: artPersonalization,
    headlinePrimary: "Your files.",
    headlineSerif: "Your control.",
    description: "Process files on your device and choose where to save them.",
  },
];

const THEME_OPTIONS: Array<{
  value: ThemeMode;
  label: string;
  Icon: typeof Monitor;
}> = [
  { value: "system", label: "System", Icon: Monitor },
  { value: "light", label: "Light", Icon: Sun },
  { value: "dark", label: "Dark", Icon: Moon },
];

function getFolderDisplayName(fullPath: string): string {
  const trimmed = fullPath.trim().replace(/[\\/]+$/, "");
  if (!trimmed) return "Output";
  const parts = trimmed.split(/[\\/]/).filter(Boolean);
  return parts[parts.length - 1] || trimmed;
}

export interface OnboardingViewProps {
  initialStep: number;
  settings: AppSettings;
  resolvedTheme: "light" | "dark";
  isDemoMode: boolean;
  isReplay: boolean;
  onStepChange: (stepIndex: number) => void;
  onUpdateSettings: (patch: Partial<AppSettings>) => boolean;
  onSaveComplete: () => boolean;
  onFinishTransition: () => void;
  onContinueForSession: () => void;
  onSkip: () => void;
}

export function OnboardingView({
  initialStep,
  settings,
  resolvedTheme,
  isDemoMode,
  isReplay,
  onStepChange,
  onUpdateSettings,
  onSaveComplete,
  onFinishTransition,
  onContinueForSession,
  onSkip,
}: OnboardingViewProps) {
  const clampedInitial = Math.max(
    0,
    Math.min(ONBOARDING_STEPS.length - 1, initialStep)
  );
  const [stepIndex, setStepIndex] = useState<number>(clampedInitial);
  const [direction, setDirection] = useState<"forward" | "backward">("forward");
  const [isExiting, setIsExiting] = useState(false);
  const [editingFolder, setEditingFolder] = useState(false);
  const [folderNotice, setFolderNotice] = useState<string | null>(null);
  const [saveError, setSaveError] = useState<string | null>(null);

  const headingRef = useRef<HTMLHeadingElement | null>(null);
  const parallaxRef = useRef<HTMLDivElement | null>(null);
  const themeGroupRef = useRef<HTMLDivElement | null>(null);
  const hasMountedRef = useRef(false);

  const currentStep = ONBOARDING_STEPS[stepIndex];
  const isFirst = stepIndex === 0;
  const isLast = stepIndex === ONBOARDING_STEPS.length - 1;

  const prefersReducedMotion =
    settings.reducedMotion ||
    (typeof window !== "undefined" &&
      window.matchMedia("(prefers-reduced-motion: reduce)").matches);

  const goToStep = useCallback(
    (nextIndex: number) => {
      const target = Math.max(
        0,
        Math.min(ONBOARDING_STEPS.length - 1, nextIndex)
      );
      if (target === stepIndex) return;
      setDirection(target > stepIndex ? "forward" : "backward");
      setStepIndex(target);
      setSaveError(null);
      setFolderNotice(null);
      setEditingFolder(false);
      onStepChange(target);
    },
    [onStepChange, stepIndex]
  );

  // Move focus to the step heading after step transitions for keyboard/screen reader users
  useEffect(() => {
    if (!hasMountedRef.current) {
      hasMountedRef.current = true;
      return;
    }
    headingRef.current?.focus();
  }, [stepIndex]);

  // Global Left/Right arrow navigation, disabled when inside theme radiogroup or inputs
  useEffect(() => {
    const onKeyDown = (e: globalThis.KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      if (
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.isContentEditable ||
          target.closest('[role="radiogroup"]'))
      ) {
        return;
      }
      if (e.key === "ArrowRight" && !isLast) {
        e.preventDefault();
        goToStep(stepIndex + 1);
      } else if (e.key === "ArrowLeft" && !isFirst) {
        e.preventDefault();
        goToStep(stepIndex - 1);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [goToStep, isFirst, isLast, stepIndex]);

  const handleMouseMove = (e: MouseEvent<HTMLDivElement>) => {
    if (prefersReducedMotion || !parallaxRef.current) return;
    const rect = e.currentTarget.getBoundingClientRect();
    const normX = (e.clientX - rect.left) / rect.width - 0.5;
    const normY = (e.clientY - rect.top) / rect.height - 0.5;
    parallaxRef.current.style.setProperty("--ob-px", `${(-normX * 14).toFixed(1)}px`);
    parallaxRef.current.style.setProperty("--ob-py", `${(-normY * 10).toFixed(1)}px`);
  };

  const handleMouseLeave = () => {
    if (!parallaxRef.current) return;
    parallaxRef.current.style.setProperty("--ob-px", "0px");
    parallaxRef.current.style.setProperty("--ob-py", "0px");
  };

  const triggerExit = (action: () => void) => {
    if (prefersReducedMotion) {
      action();
      return;
    }
    setIsExiting(true);
    window.setTimeout(action, 180);
  };

  const handleSkipClick = () => {
    triggerExit(onSkip);
  };

  const handleFinishClick = () => {
    setSaveError(null);
    const saved = onSaveComplete();
    if (!saved) {
      setSaveError(
        "Could not save your preferences locally. You can try again or continue for this session."
      );
      return;
    }
    triggerExit(onFinishTransition);
  };

  const handleThemeKeyDown = (
    e: KeyboardEvent<HTMLButtonElement>,
    idx: number
  ) => {
    if (e.key === "ArrowRight" || e.key === "ArrowDown") {
      e.preventDefault();
      e.stopPropagation();
      const next = THEME_OPTIONS[(idx + 1) % THEME_OPTIONS.length];
      onUpdateSettings({ theme: next.value });
      const buttons =
        themeGroupRef.current?.querySelectorAll<HTMLButtonElement>(
          '[role="radio"]'
        );
      buttons?.[(idx + 1) % THEME_OPTIONS.length]?.focus();
    } else if (e.key === "ArrowLeft" || e.key === "ArrowUp") {
      e.preventDefault();
      e.stopPropagation();
      const prevIdx =
        (idx - 1 + THEME_OPTIONS.length) % THEME_OPTIONS.length;
      const prev = THEME_OPTIONS[prevIdx];
      onUpdateSettings({ theme: prev.value });
      const buttons =
        themeGroupRef.current?.querySelectorAll<HTMLButtonElement>(
          '[role="radio"]'
        );
      buttons?.[prevIdx]?.focus();
    }
  };

  const handleChangeFolder = () => {
    if (isDemoMode) {
      setEditingFolder((prev) => !prev);
      setFolderNotice(
        "Browser preview cannot open the Windows folder picker. You can edit the path here or continue without changing it."
      );
      return;
    }
    setEditingFolder((prev) => !prev);
    setFolderNotice(
      "Native folder picker will open in desktop builds. You can also edit the path directly."
    );
  };

  const glowIntensity = settings.reducedTransparency
    ? "0"
    : resolvedTheme === "dark"
      ? "0.22"
      : "0.38";

  const revealClass =
    direction === "forward" ? "ob-reveal-forward" : "ob-reveal-backward";
  const artEnterClass =
    direction === "forward" ? "ob-art-enter-forward" : "ob-art-enter-backward";

  return (
    <div
      onMouseMove={handleMouseMove}
      onMouseLeave={handleMouseLeave}
      className={`relative flex h-screen w-screen flex-col justify-between overflow-x-hidden overflow-y-auto bg-[var(--bg-canvas)] text-[var(--text-primary)] transition-opacity duration-200 select-none lg:overflow-hidden ${
        isExiting ? "opacity-0" : "opacity-100"
      }`}
      style={{
        paddingInline: "clamp(24px, 3.4vw, 56px)",
        paddingBlock: "clamp(20px, 3vh, 38px)",
      }}
    >
      {/* Top Header: Logo left, Skip right */}
      <header
        data-tauri-drag-region
        className="relative z-20 flex shrink-0 items-center justify-between"
      >
        <div
          data-brand-target="onboarding"
          className="flex items-center gap-2.5"
        >
          <span
            aria-hidden="true"
            className="jettkit-logo-mask inline-block h-7 w-7 text-[var(--text-primary)]"
          />
          <span className="text-[22px] font-bold tracking-[-0.03em] text-[var(--text-primary)]">
            JettKit
          </span>
        </div>

        {!isLast ? (
          <button
            type="button"
            onClick={handleSkipClick}
            className="inline-flex cursor-pointer items-center gap-1 rounded-full px-3 py-1.5 text-[15px] font-medium text-[var(--text-primary)] transition-opacity hover:opacity-70"
          >
            <span>{isReplay ? "Close" : "Skip"}</span>
            <ArrowUpRight className="h-4 w-4" strokeWidth={2} aria-hidden="true" />
          </button>
        ) : isReplay ? (
          <button
            type="button"
            onClick={handleSkipClick}
            className="inline-flex cursor-pointer items-center gap-1 rounded-full px-3 py-1.5 text-[15px] font-medium text-[var(--text-secondary)] transition-colors hover:text-[var(--text-primary)]"
          >
            Cancel
          </button>
        ) : (
          <div aria-hidden="true" className="h-8 w-16" />
        )}
      </header>

      {/* Main Content: 46% copy left, 54% 3D illustration right */}
      <main className="relative z-10 my-auto flex flex-1 flex-col items-center justify-center gap-8 py-4 lg:flex-row lg:items-center lg:justify-between lg:gap-6 lg:py-0">
        {/* Left Copy Column */}
        <div
          key={`copy-${stepIndex}`}
          className="flex w-full max-w-[540px] flex-col items-start lg:w-[46%] lg:max-w-none lg:pr-6"
        >
          <p
            className={`${revealClass} mb-4 text-[12px] font-semibold tracking-[0.22em] text-[var(--text-primary)] uppercase`}
            style={{ animationDelay: "0ms" }}
          >
            {currentStep.number}
            <span className="mx-3 opacity-60">/</span>
            {currentStep.label}
          </p>

          <h1
            ref={headingRef}
            tabIndex={-1}
            className={`${revealClass} mb-5 tracking-[-0.03em] text-[var(--text-primary)] focus:outline-none`}
            style={{ animationDelay: "45ms" }}
          >
            <span
              className="block font-bold leading-[1.03] lg:whitespace-nowrap"
              style={{ fontSize: "clamp(36px, 4.1vw, 72px)" }}
            >
              {currentStep.headlinePrimary}
            </span>
            <span
              className="font-onboarding-serif block leading-[1.04] tracking-[-0.015em] lg:whitespace-nowrap"
              style={{ fontSize: "clamp(40px, 4.6vw, 78px)" }}
            >
              {currentStep.headlineSerif}
            </span>
          </h1>

          <p
            className={`${revealClass} max-w-[500px] text-[15px] leading-[1.55] text-[#626262] dark:text-[var(--text-secondary)] sm:text-[16px]`}
            style={{ animationDelay: "90ms" }}
          >
            {currentStep.description}
          </p>

          {/* Step 5 Personalization Controls */}
          {isLast && (
            <div
              className={`${revealClass} mt-7 flex w-full max-w-[420px] flex-col gap-3.5`}
              style={{ animationDelay: "130ms" }}
            >
              {/* Theme Segmented Pill */}
              <div
                ref={themeGroupRef}
                role="radiogroup"
                aria-label="Theme"
                className="grid grid-cols-3 items-center rounded-full border border-[var(--border-strong)] bg-[var(--bg-surface)]/90 p-1.5 dark:bg-white/[0.04]"
              >
                {THEME_OPTIONS.map((opt, idx) => {
                  const isSelected = settings.theme === opt.value;
                  const Icon = opt.Icon;
                  return (
                    <button
                      key={opt.value}
                      type="button"
                      role="radio"
                      aria-checked={isSelected}
                      tabIndex={isSelected ? 0 : -1}
                      onClick={() => onUpdateSettings({ theme: opt.value })}
                      onKeyDown={(e) => handleThemeKeyDown(e, idx)}
                      className={`inline-flex h-9 cursor-pointer items-center justify-center gap-2 rounded-full px-3 text-[13.5px] font-medium transition-all ${
                        isSelected
                          ? "border border-black/8 bg-white text-[var(--text-primary)] shadow-[0_2px_8px_rgba(17,19,24,0.08)] dark:border-white/15 dark:bg-white/14 dark:shadow-none"
                          : "border border-transparent text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                      }`}
                    >
                      <Icon className="h-4 w-4 shrink-0" strokeWidth={1.8} aria-hidden="true" />
                      <span>{opt.label}</span>
                    </button>
                  );
                })}
              </div>

              {/* Default Output Folder Pill */}
              <div className="rounded-full border border-[var(--border-strong)] bg-[var(--bg-surface)]/90 px-4 py-2 dark:bg-white/[0.04]">
                <div className="flex items-center justify-between gap-3">
                  <div
                    className="flex min-w-0 flex-1 items-center gap-2.5"
                    title={settings.defaultOutputDir}
                  >
                    <Folder
                      className="h-4 w-4 shrink-0 text-[var(--text-primary)]"
                      strokeWidth={1.8}
                      aria-hidden="true"
                    />
                    {editingFolder ? (
                      <input
                        type="text"
                        aria-label="Default output folder path"
                        value={settings.defaultOutputDir}
                        onChange={(e) =>
                          onUpdateSettings({ defaultOutputDir: e.target.value })
                        }
                        className="w-full min-w-0 bg-transparent text-[13.5px] text-[var(--text-primary)] focus:outline-none"
                        autoFocus
                      />
                    ) : (
                      <span className="truncate text-[14px] font-medium text-[var(--text-primary)]">
                        {getFolderDisplayName(settings.defaultOutputDir)}
                      </span>
                    )}
                  </div>

                  <span
                    aria-hidden="true"
                    className="h-5 w-px shrink-0 bg-[var(--border-subtle)]"
                  />

                  <button
                    type="button"
                    onClick={handleChangeFolder}
                    className="inline-flex h-8 shrink-0 cursor-pointer items-center rounded-full border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-4 text-[13px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)] dark:bg-white/[0.06] dark:hover:bg-white/[0.12]"
                  >
                    {editingFolder ? "Done" : "Change"}
                  </button>
                </div>
              </div>

              {folderNotice && (
                <p className="px-2 text-[12px] leading-relaxed text-[var(--text-secondary)]">
                  {folderNotice}
                </p>
              )}

              {saveError && (
                <div
                  role="alert"
                  className="rounded-2xl border border-rose-500/30 bg-rose-500/8 px-3.5 py-2.5 text-[12.5px] text-[var(--text-primary)]"
                >
                  <p className="mb-2">{saveError}</p>
                  <div className="flex flex-wrap gap-2">
                    <button
                      type="button"
                      onClick={handleFinishClick}
                      className="cursor-pointer rounded-full bg-[var(--accent-primary)] px-3 py-1 text-[12px] font-medium text-[var(--accent-primary-fg)]"
                    >
                      Try again
                    </button>
                    <button
                      type="button"
                      onClick={() => triggerExit(onContinueForSession)}
                      className="cursor-pointer rounded-full border border-[var(--border-strong)] px-3 py-1 text-[12px] font-medium text-[var(--text-primary)]"
                    >
                      Continue for this session
                    </button>
                  </div>
                </div>
              )}
            </div>
          )}
        </div>

        {/* Right 3D Illustration Column */}
        <div className="relative flex w-full items-center justify-center lg:w-[54%] lg:justify-end">
          <div
            ref={parallaxRef}
            className="ob-parallax relative flex items-center justify-center"
          >
            <div
              key={`art-${stepIndex}`}
              className={`${artEnterClass} ob-float`}
            >
              <div
                className="jk-art"
                data-art={currentStep.artKey}
                style={
                  {
                    width: "min(50vw, 70vh, 720px)",
                    height: "min(50vw, 70vh, 720px)",
                    "--jk-glow": glowIntensity,
                  } as CSSProperties
                }
              >
                <img
                  src={currentStep.image}
                  alt=""
                  aria-hidden="true"
                  draggable={false}
                />
              </div>
            </div>
          </div>
        </div>
      </main>

      {/* Bottom Footer: Pagination indicators left, Navigation right */}
      <footer className="relative z-20 flex shrink-0 items-center justify-between pt-4">
        {/* Step indicators */}
        <nav
          aria-label="Onboarding steps"
          className="flex items-center gap-2.5"
        >
          {ONBOARDING_STEPS.map((step, idx) => {
            const isActive = idx === stepIndex;
            return (
              <button
                key={step.number}
                type="button"
                aria-label={`Step ${idx + 1}: ${step.label.toLowerCase()}`}
                aria-current={isActive ? "step" : undefined}
                onClick={() => goToStep(idx)}
                className={`h-2 cursor-pointer rounded-full transition-all duration-300 ${
                  isActive
                    ? "w-7 bg-[var(--accent-primary)]"
                    : "w-2 bg-black/22 hover:bg-black/40 dark:bg-white/25 dark:hover:bg-white/45"
                }`}
              />
            );
          })}
        </nav>

        {/* Action buttons */}
        <div className="flex items-center gap-6">
          {!isFirst && (
            <button
              type="button"
              onClick={() => goToStep(stepIndex - 1)}
              className="cursor-pointer rounded-full px-2 py-2 text-[15px] font-medium text-[var(--text-primary)] transition-opacity hover:opacity-70"
            >
              Back
            </button>
          )}

          {isFirst ? (
            <button
              type="button"
              onClick={() => goToStep(1)}
              className="inline-flex h-12 cursor-pointer items-center gap-2.5 rounded-full bg-[var(--accent-primary)] px-7 text-[15px] font-medium text-[var(--accent-primary-fg)] shadow-sm transition-transform hover:scale-[1.015] active:scale-[0.99]"
            >
              <span>Get started</span>
              <ArrowRight className="h-4 w-4" strokeWidth={2} aria-hidden="true" />
            </button>
          ) : !isLast ? (
            <button
              type="button"
              onClick={() => goToStep(stepIndex + 1)}
              className="inline-flex h-12 cursor-pointer items-center gap-2.5 rounded-full bg-[var(--accent-primary)] px-7 text-[15px] font-medium text-[var(--accent-primary-fg)] shadow-sm transition-transform hover:scale-[1.015] active:scale-[0.99]"
            >
              <span>Next</span>
              <ArrowRight className="h-4 w-4" strokeWidth={2} aria-hidden="true" />
            </button>
          ) : (
            <button
              type="button"
              onClick={handleFinishClick}
              className="inline-flex h-12 cursor-pointer items-center gap-2.5 rounded-full bg-[var(--accent-primary)] px-7 text-[15px] font-medium text-[var(--accent-primary-fg)] shadow-sm transition-transform hover:scale-[1.015] active:scale-[0.99]"
            >
              <span>Start using JettKit</span>
              <ArrowRight className="h-4 w-4" strokeWidth={2} aria-hidden="true" />
            </button>
          )}
        </div>
      </footer>
    </div>
  );
}
