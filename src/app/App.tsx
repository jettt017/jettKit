import { Suspense, lazy, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AppShell } from "./AppShell";
import { HomeView } from "../features/home/HomeView";
import { OnboardingView } from "../features/onboarding/OnboardingView";
import { SplashOverlay } from "../components/motion/SplashOverlay";
import { OnboardingCompleteOverlay } from "../components/motion/OnboardingCompleteOverlay";
import { DelayedSkeleton } from "../components/motion/DelayedSkeleton";
import { PageTransition } from "../components/motion/PageTransition";
import {
  SuccessFeedback,
  type SuccessNotification,
} from "../components/motion/SuccessFeedback";
import { ViewErrorBoundary } from "../components/motion/ViewErrorBoundary";
import type { AudioJobOptions } from "../features/audio/AudioStudioView";
import type { PdfStudioSubmitPayload } from "../features/pdf/PDFStudioView";

const ImageStudioView = lazy(() =>
  import("../features/image/ImageStudioView").then((m) => ({
    default: m.ImageStudioView,
  }))
);
const VideoStudioView = lazy(() =>
  import("../features/video/VideoStudioView").then((m) => ({
    default: m.VideoStudioView,
  }))
);
const DownloaderView = lazy(() =>
  import("../features/downloader/DownloaderView").then((m) => ({
    default: m.DownloaderView,
  }))
);
const AudioStudioView = lazy(() =>
  import("../features/audio/AudioStudioView").then((m) => ({
    default: m.AudioStudioView,
  }))
);
const PDFStudioView = lazy(() =>
  import("../features/pdf/PDFStudioView").then((m) => ({
    default: m.PDFStudioView,
  }))
);
const QueueView = lazy(() =>
  import("../features/queue/QueueView").then((m) => ({
    default: m.QueueView,
  }))
);
const HistoryView = lazy(() =>
  import("../features/history/HistoryView").then((m) => ({
    default: m.HistoryView,
  }))
);
const SettingsView = lazy(() =>
  import("../features/settings/SettingsView").then((m) => ({
    default: m.SettingsView,
  }))
);
import { getJettKitService } from "../services";
import { thumbnailService } from "../services/thumbnailService";
import { resolveHistoryMediaPath } from "../components/MediaThumbnail";
import {
  INITIAL_DEMO_HISTORY,
  INITIAL_DEMO_JOBS,
} from "../services/demoAdapter";
import type {
  AppSettings,
  DownloadJobOptions,
  HistoryItem,
  ImageJobOptions,
  InspectedInput,
  JobItem,
  NavRoute,
  OnboardingState,
  VideoJobOptions,
} from "../services/types";

const SETTINGS_STORAGE_KEY = "jettkit.settings.v1";
const ONBOARDING_STORAGE_KEY = "jettkit.onboarding.v1";

const DEFAULT_ONBOARDING: OnboardingState = {
  status: "pending",
  lastStep: 0,
};

function loadInitialOnboarding(): {
  state: OnboardingState;
  visible: boolean;
} {
  let saved: OnboardingState = { ...DEFAULT_ONBOARDING };
  if (typeof window !== "undefined") {
    try {
      const raw = window.localStorage.getItem(ONBOARDING_STORAGE_KEY);
      if (raw) {
        const parsed = JSON.parse(raw) as Partial<OnboardingState>;
        if (
          parsed &&
          (parsed.status === "pending" ||
            parsed.status === "completed" ||
            parsed.status === "skipped")
        ) {
          saved = {
            status: parsed.status,
            lastStep:
              typeof parsed.lastStep === "number" &&
              parsed.lastStep >= 0 &&
              parsed.lastStep <= 4
                ? Math.floor(parsed.lastStep)
                : 0,
          };
        }
      }
    } catch {
      // Fall back to default pending state
    }

    const params = new URLSearchParams(window.location.search);
    const paramOnboarding = params.get("onboarding");
    const paramStep = params.get("step");
    if (paramStep) {
      const parsedStep = Number.parseInt(paramStep, 10);
      if (!Number.isNaN(parsedStep) && parsedStep >= 1 && parsedStep <= 5) {
        saved = { ...saved, lastStep: parsedStep - 1 };
      }
    }
    if (paramOnboarding === "1") {
      return { state: saved, visible: true };
    }
    if (paramOnboarding === "0") {
      return { state: saved, visible: false };
    }
  }

  return {
    state: saved,
    visible: saved.status === "pending",
  };
}

function persistOnboardingState(next: OnboardingState): boolean {
  try {
    window.localStorage.setItem(ONBOARDING_STORAGE_KEY, JSON.stringify(next));
    return true;
  } catch {
    return false;
  }
}

const DEFAULT_SETTINGS: AppSettings = {
  theme: "light",
  defaultOutputDir: "C:\\Users\\JettKit\\Output",
  maxConcurrency: 1,
  reducedMotion: false,
  reducedTransparency: false,
  transparencyMode: "system",
  hardwareAcceleration: "auto",
};

function loadInitialSettings(): AppSettings {
  const paramTheme =
    typeof window !== "undefined"
      ? new URLSearchParams(window.location.search).get("theme")
      : null;

  let saved: Partial<AppSettings> = {};
  if (typeof window !== "undefined") {
    try {
      const raw = window.localStorage.getItem(SETTINGS_STORAGE_KEY);
      if (raw) {
        const parsed = JSON.parse(raw) as Partial<AppSettings>;
        if (parsed && typeof parsed === "object") {
          saved = parsed;
        }
      }
    } catch {
      // Fall back to defaults if localStorage is unavailable or corrupt
    }
  }

  const resolvedTransparencyMode =
    saved.transparencyMode === "system" ||
    saved.transparencyMode === "full" ||
    saved.transparencyMode === "reduced"
      ? saved.transparencyMode
      : saved.reducedTransparency
        ? "reduced"
        : "system";

  const merged: AppSettings = {
    ...DEFAULT_SETTINGS,
    ...saved,
    maxConcurrency: Math.min(2, Math.max(1, saved.maxConcurrency ?? 1)),
    transparencyMode: resolvedTransparencyMode,
    reducedTransparency: resolvedTransparencyMode === "reduced",
  };

  if (paramTheme === "dark" || paramTheme === "light" || paramTheme === "system") {
    merged.theme = paramTheme;
  }

  return merged;
}

function formatCurrentTime(): string {
  const now = new Date();
  return now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
}

export function App() {
  const service = getJettKitService();
  const isNative = service.mode === "native";
  const [activeRoute, setActiveRoute] = useState<NavRoute>(() => {
    const paramRoute =
      typeof window !== "undefined"
        ? new URLSearchParams(window.location.search).get("route")
        : null;
    const validRoutes: NavRoute[] = [
      "home",
      "downloader",
      "video",
      "audio",
      "image",
      "pdf",
      "queue",
      "history",
      "settings",
    ];
    return paramRoute && validRoutes.includes(paramRoute as NavRoute)
      ? (paramRoute as NavRoute)
      : "home";
  });

  const [settings, setSettings] = useState<AppSettings>(loadInitialSettings);

  const initialOnboardingRef = useRef(loadInitialOnboarding());
  const [onboardingState, setOnboardingState] = useState<OnboardingState>(
    initialOnboardingRef.current.state
  );
  const [showOnboarding, setShowOnboarding] = useState<boolean>(
    initialOnboardingRef.current.visible
  );
  const [isReplayingOnboarding, setIsReplayingOnboarding] = useState(false);
  const replaySettingsSnapshotRef = useRef<AppSettings | null>(null);

  const [systemDark, setSystemDark] = useState<boolean>(() =>
    typeof window !== "undefined"
      ? window.matchMedia("(prefers-color-scheme: dark)").matches
      : false
  );

  const wantsSample =
    typeof window !== "undefined" &&
    new URLSearchParams(window.location.search).get("sample") === "1";

  const [activeImageInput, setActiveImageInput] =
    useState<InspectedInput | null>(() =>
      !isNative && wantsSample ? service.createDemoInput("image") : null
    );
  const [activeVideoInput, setActiveVideoInput] =
    useState<InspectedInput | null>(() =>
      !isNative && wantsSample ? service.createDemoInput("video") : null
    );
  const [activeAudioInput, setActiveAudioInput] =
    useState<InspectedInput | null>(() =>
      !isNative && wantsSample ? service.createDemoInput("audio") : null
    );
  const [jobs, setJobs] = useState<JobItem[]>(() =>
    isNative ? [] : INITIAL_DEMO_JOBS
  );
  const [history, setHistory] = useState<HistoryItem[]>(() =>
    isNative ? [] : INITIAL_DEMO_HISTORY
  );
  const [toast, setToast] = useState<string | null>(null);
  const [successNotice, setSuccessNotice] = useState<SuccessNotification | null>(null);
  const recordedHistoryIdsRef = useRef<Set<string>>(new Set());
  const notifiedSuccessIdsRef = useRef<Set<string>>(new Set());

  const [osReducedMotion, setOsReducedMotion] = useState<boolean>(() =>
    typeof window !== "undefined"
      ? window.matchMedia("(prefers-reduced-motion: reduce)").matches
      : false
  );
  const [osReducedTransparency, setOsReducedTransparency] = useState<boolean>(() =>
    typeof window !== "undefined"
      ? window.matchMedia("(prefers-reduced-transparency: reduce)").matches
      : false
  );
  const [closeGuardActiveCount, setCloseGuardActiveCount] = useState<number | null>(
    null
  );
  const toastTimerRef = useRef<number | null>(null);

  // Single-mount splash state: never re-triggered by theme, route, or onboarding replay
  const [showSplash, setShowSplash] = useState<boolean>(() => {
    if (typeof window === "undefined") return false;
    const params = new URLSearchParams(window.location.search);
    if (params.get("splash") === "0") return false;
    return true;
  });
  const [isAppReady, setIsAppReady] = useState<boolean>(() => !isNative);
  const [showOnboardingComplete, setShowOnboardingComplete] = useState(false);

  const handleSplashComplete = useCallback(() => {
    setShowSplash(false);
  }, []);

  const handleOnboardingCompleteDone = useCallback(() => {
    setShowOnboardingComplete(false);
  }, []);

  const effectiveReducedMotion = settings.reducedMotion || osReducedMotion;
  const effectiveReducedTransparency =
    settings.transparencyMode === "reduced"
      ? true
      : settings.transparencyMode === "full"
        ? false
        : osReducedTransparency;

  const resolvedTheme: "light" | "dark" =
    settings.theme === "system"
      ? systemDark
        ? "dark"
        : "light"
      : settings.theme;

  useEffect(() => {
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const listener = (e: MediaQueryListEvent) => setSystemDark(e.matches);
    mq.addEventListener("change", listener);

    const rmq = window.matchMedia("(prefers-reduced-motion: reduce)");
    const rmListener = (e: MediaQueryListEvent) => setOsReducedMotion(e.matches);
    rmq.addEventListener("change", rmListener);

    const rtq = window.matchMedia("(prefers-reduced-transparency: reduce)");
    const rtListener = (e: MediaQueryListEvent) =>
      setOsReducedTransparency(e.matches);
    rtq.addEventListener("change", rtListener);

    return () => {
      mq.removeEventListener("change", listener);
      rmq.removeEventListener("change", rmListener);
      rtq.removeEventListener("change", rtListener);
    };
  }, []);

  useEffect(() => {
    if (!isNative || !service.subscribeCloseGuard) return;
    let active = true;
    let unlisten: (() => void) | null = null;
    void service
      .subscribeCloseGuard((count) => {
        if (active) setCloseGuardActiveCount(count);
      })
      .then((fn) => {
        if (active) {
          unlisten = fn;
        } else {
          fn();
        }
      });
    return () => {
      active = false;
      unlisten?.();
    };
  }, [isNative, service]);

  useEffect(() => {
    return () => {
      if (toastTimerRef.current !== null) {
        window.clearTimeout(toastTimerRef.current);
      }
    };
  }, []);

  useEffect(() => {
    const root = document.documentElement;
    root.classList.toggle("dark", resolvedTheme === "dark");
    root.classList.toggle("reduced-motion", effectiveReducedMotion);
    root.classList.toggle("reduced-transparency", effectiveReducedTransparency);
    root.dataset.transparencyMode = settings.transparencyMode;
  }, [
    resolvedTheme,
    effectiveReducedMotion,
    effectiveReducedTransparency,
    settings.transparencyMode,
  ]);

  const showToast = useCallback((msg: string) => {
    setToast(msg);
    if (toastTimerRef.current !== null) {
      window.clearTimeout(toastTimerRef.current);
    }
    toastTimerRef.current = window.setTimeout(() => {
      toastTimerRef.current = null;
      setToast((current) => (current === msg ? null : current));
    }, 3200);
  }, []);

  const updateSettings = useCallback(
    (patch: Partial<AppSettings>): boolean => {
      let savedOk = true;
      setSettings((prev) => {
        const nextTransparencyMode =
          patch.transparencyMode ??
          (patch.reducedTransparency !== undefined
            ? patch.reducedTransparency
              ? "reduced"
              : "full"
            : prev.transparencyMode);
        const next: AppSettings = {
          ...prev,
          ...patch,
          maxConcurrency: Math.min(
            2,
            Math.max(1, patch.maxConcurrency ?? prev.maxConcurrency)
          ),
          transparencyMode: nextTransparencyMode,
          reducedTransparency: nextTransparencyMode === "reduced",
        };
        try {
          window.localStorage.setItem(SETTINGS_STORAGE_KEY, JSON.stringify(next));
        } catch {
          savedOk = false;
          showToast("Failed to save preferences to local storage.");
        }
        if (isNative) {
          void service.saveSettings?.(next).catch((err) => {
            const detail =
              err instanceof Error
                ? err.message
                : typeof err === "string"
                  ? err
                  : "Failed to persist settings to SQLite.";
            showToast(detail);
          });
        }
        return next;
      });
      return savedOk;
    },
    [isNative, service, showToast]
  );

  const handleOnboardingStepChange = useCallback(
    (stepIndex: number) => {
      setOnboardingState((prev) => {
        const next: OnboardingState = { ...prev, lastStep: stepIndex };
        if (!isReplayingOnboarding) {
          persistOnboardingState(next);
        }
        return next;
      });
    },
    [isReplayingOnboarding]
  );

  const handleOnboardingSaveComplete = useCallback((): boolean => {
    try {
      window.localStorage.setItem(SETTINGS_STORAGE_KEY, JSON.stringify(settings));
    } catch {
      return false;
    }
    const nextState: OnboardingState = { status: "completed", lastStep: 4 };
    const saved = persistOnboardingState(nextState);
    if (!saved) return false;
    setOnboardingState(nextState);
    return true;
  }, [settings]);

  const handleOnboardingFinishTransition = useCallback(() => {
    replaySettingsSnapshotRef.current = null;
    setIsReplayingOnboarding(false);
    setShowOnboarding(false);
    setActiveRoute("home");
    setShowOnboardingComplete(true);
  }, []);

  const handleOnboardingContinueForSession = useCallback(() => {
    replaySettingsSnapshotRef.current = null;
    setIsReplayingOnboarding(false);
    setShowOnboarding(false);
    setActiveRoute("home");
  }, []);

  const handleOnboardingSkip = useCallback(() => {
    if (isReplayingOnboarding) {
      const snapshot = replaySettingsSnapshotRef.current;
      if (snapshot) {
        setSettings(snapshot);
        try {
          window.localStorage.setItem(
            SETTINGS_STORAGE_KEY,
            JSON.stringify(snapshot)
          );
        } catch {
          // Ignore storage error on restore
        }
      }
      replaySettingsSnapshotRef.current = null;
      setIsReplayingOnboarding(false);
      setShowOnboarding(false);
      setActiveRoute("settings");
      return;
    }

    const nextState: OnboardingState = {
      status: "skipped",
      lastStep: onboardingState.lastStep,
    };
    persistOnboardingState(nextState);
    setOnboardingState(nextState);
    setShowOnboarding(false);
    setActiveRoute("home");
  }, [isReplayingOnboarding, onboardingState.lastStep]);

  const handleReplayOnboarding = useCallback(() => {
    replaySettingsSnapshotRef.current = { ...settings };
    setIsReplayingOnboarding(true);
    setOnboardingState((prev) => ({ ...prev, lastStep: 0 }));
    setShowOnboarding(true);
  }, [settings]);

  // Native desktop bootstrap: load SQLite snapshot (settings, jobs, history)
  // and subscribe to real-time Rust worker events.
  useEffect(() => {
    if (!isNative) {
      setIsAppReady(true);
      return;
    }
    let active = true;
    let unlisten: (() => void) | null = null;
    const readyFallbackTimer = window.setTimeout(() => {
      if (active) setIsAppReady(true);
    }, 3500);

    void (async () => {
      try {
        const [savedSettings, initialJobs, initialHistory] = await Promise.all([
          service.getSettings?.(),
          service.listJobs?.(),
          service.listHistory?.(),
        ]);
        if (!active) return;
        if (savedSettings) {
          setSettings(savedSettings);
        }
        if (initialJobs) {
          setJobs(initialJobs);
        }
        if (initialHistory) {
          setHistory(initialHistory);
        }

        if (service.subscribeJobEvents) {
          unlisten = await service.subscribeJobEvents({
            onProgress: (ev) => {
              setJobs((prev) =>
                prev.map((j) =>
                  j.id === ev.id
                    ? {
                        ...j,
                        status: ev.status,
                        stageLabel: ev.stageLabel,
                        progress: ev.progress,
                        etaSec: ev.etaSec,
                        speedBytesPerSec: ev.speedBytesPerSec,
                      }
                    : j
                )
              );
            },
            onUpdated: (updatedJob) => {
              let remainingActive = 0;
              setJobs((prev) => {
                const exists = prev.some((j) => j.id === updatedJob.id);
                const next = exists
                  ? prev.map((j) => (j.id === updatedJob.id ? updatedJob : j))
                  : [updatedJob, ...prev];
                remainingActive = next.filter((j) =>
                  ["queued", "running", "validating", "paused", "cancelling"].includes(j.status)
                ).length;
                return next;
              });

              if (updatedJob.status === "completed") {
                void service.listHistory?.().then((fresh) => {
                  if (fresh) setHistory(fresh);
                });
                if (!notifiedSuccessIdsRef.current.has(updatedJob.id)) {
                  notifiedSuccessIdsRef.current.add(updatedJob.id);
                  const fmtSize = (b: number) =>
                    b >= 1_048_576 ? `${(b / 1_048_576).toFixed(2)} MiB` : `${(b / 1024).toFixed(1)} KB`;
                  const inLabel = fmtSize(updatedJob.inputBytes);
                  const outLabel = fmtSize(updatedJob.outputBytes ?? 0);
                  setSuccessNotice({
                    id: updatedJob.id,
                    title: remainingActive === 0 ? "All done" : `${updatedJob.operationLabel} completed`,
                    summary: `${updatedJob.outputName} · ${inLabel} → ${outLabel}${
                      remainingActive > 0 ? ` · ${remainingActive} remaining` : ""
                    }`,
                    outputDir: updatedJob.outputDir,
                    isDemo: false,
                    allDone: remainingActive === 0,
                  });
                }
              }
            },
          });
        }
      } catch (err) {
        if (active) {
          showToast(
            err instanceof Error
              ? `Failed to initialize desktop backend: ${err.message}`
              : "Failed to initialize desktop backend."
          );
        }
      } finally {
        window.clearTimeout(readyFallbackTimer);
        if (active) setIsAppReady(true);
      }
    })();

    return () => {
      active = false;
      window.clearTimeout(readyFallbackTimer);
      unlisten?.();
    };
  }, [isNative, service, showToast]);

  // Background demo queue scheduler: respects maxConcurrency, supports pause/resume,
  // never stops on route change, and records each completed job to History exactly once.
  useEffect(() => {
    if (isNative) return;
    const interval = window.setInterval(() => {
      const newlyCompleted: JobItem[] = [];

      setJobs((prev) => {
        let changed = false;
        let runningCount = prev.filter(
          (j) => j.status === "running" || j.status === "validating"
        ).length;

        const next = prev.map((job) => {
          if (job.status === "running") {
            const currentProgress = job.progress ?? 0;
            const nextProgress = Math.min(100, currentProgress + 2);
            changed = true;
            if (nextProgress >= 100) {
              const completedJob: JobItem = {
                ...job,
                status: "completed",
                progress: 100,
                etaSec: undefined,
                outputBytes:
                  job.outputBytes ?? Math.max(120_000, Math.round(job.inputBytes * 0.35)),
                stageLabel: "Completed",
              };
              newlyCompleted.push(completedJob);
              runningCount = Math.max(0, runningCount - 1);
              return completedJob;
            }
            const remainingRatio = (100 - nextProgress) / 100;
            return {
              ...job,
              progress: nextProgress,
              etaSec: Math.max(1, Math.round(remainingRatio * 120)),
            };
          }
          return job;
        });

        // Promote queued jobs up to maxConcurrency
        const promoted = next.map((job) => {
          if (job.status === "queued" && runningCount < settings.maxConcurrency) {
            runningCount += 1;
            changed = true;
            return {
              ...job,
              status: "running" as const,
              progress: job.progress && job.progress > 0 ? job.progress : 4,
              etaSec: 45,
              stageLabel: job.operationLabel ?? "Processing",
            };
          }
          return job;
        });

        return changed ? promoted : prev;
      });

      if (newlyCompleted.length > 0) {
        const toAdd: HistoryItem[] = [];
        for (const done of newlyCompleted) {
          if (recordedHistoryIdsRef.current.has(done.id)) continue;
          recordedHistoryIdsRef.current.add(done.id);
          toAdd.push({
            id: `hist-${done.id}`,
            sourceName: done.sourceName,
            outputName: done.outputName,
            outputDir: done.outputDir,
            operation: done.operation,
            operationLabel: done.operationLabel ?? done.stageLabel,
            sourceDetail: `From ${done.sourceName}`,
            completedAt: formatCurrentTime(),
            completedAtIso: new Date().toISOString(),
            inputBytes: done.inputBytes,
            outputBytes: done.outputBytes ?? Math.round(done.inputBytes * 0.35),
            status: "completed",
            fileExists: true,
            isDemo: done.isDemo,
          });
        }
        if (toAdd.length > 0) {
          setHistory((prev) => [...toAdd, ...prev]);
          const latest = newlyCompleted[newlyCompleted.length - 1];
          if (latest && !notifiedSuccessIdsRef.current.has(latest.id)) {
            notifiedSuccessIdsRef.current.add(latest.id);
            const inMb = (latest.inputBytes / 1_000_000).toFixed(1);
            const outMb = (
              (latest.outputBytes ?? Math.round(latest.inputBytes * 0.35)) /
              1_000_000
            ).toFixed(1);
            setSuccessNotice({
              id: latest.id,
              title: `${latest.operationLabel} completed`,
              summary: `${latest.outputName} · ${inMb} MB → ${outMb} MB`,
              outputDir: latest.outputDir,
              isDemo: latest.isDemo,
              allDone: true,
            });
          }
        }
      }
    }, 1000);

    return () => window.clearInterval(interval);
  }, [isNative, settings.maxConcurrency]);

  const enqueueJob = (job: JobItem) => {
    setJobs((prev) => [...prev, job]);
  };

  const openInspectedInput = useCallback(
    (inspected: InspectedInput) => {
      if (inspected.kind === "image") {
        setActiveImageInput(inspected);
        setActiveRoute("image");
        showToast(`Loaded "${inspected.name}" into Image Studio.`);
      } else if (inspected.kind === "video") {
        setActiveVideoInput(inspected);
        setActiveRoute("video");
        showToast(`Loaded "${inspected.name}" into Video Studio.`);
      } else if (inspected.kind === "audio") {
        setActiveAudioInput(inspected);
        setActiveRoute("audio");
        showToast(`Loaded "${inspected.name}" into Audio Studio.`);
      } else if (inspected.kind === "pdf") {
        setActiveRoute("pdf");
        showToast(`Opened PDF Studio for "${inspected.name}".`);
      } else {
        showToast(`Unsupported file type "${inspected.name}".`);
      }
    },
    [showToast]
  );

  const handleNativePathsSelected = useCallback(
    async (paths: string[]) => {
      const firstPath = paths[0];
      if (!firstPath || !service.inspectPath) return;
      try {
        const inspected = await service.inspectPath(firstPath);
        openInspectedInput(inspected);
      } catch (err) {
        showToast(
          err instanceof Error
            ? `Could not inspect file: ${err.message}`
            : "Could not inspect selected file."
        );
      }
    },
    [openInspectedInput, service, showToast]
  );

  const handleBrowseHomeNative = useCallback(async () => {
    if (!service.pickSupportedFiles) return;
    try {
      const paths = await service.pickSupportedFiles();
      if (paths.length > 0) {
        await handleNativePathsSelected(paths);
      }
    } catch (err) {
      showToast(
        err instanceof Error
          ? `Could not open file picker: ${err.message}`
          : "Could not open file picker."
      );
    }
  }, [handleNativePathsSelected, service, showToast]);

  // Native Windows Explorer drag-and-drop on Home preserves full filesystem paths in Tauri v2.
  useEffect(() => {
    if (!isNative || activeRoute !== "home") return;
    let active = true;
    let unlisten: (() => void) | null = null;
    void import("@tauri-apps/api/webview")
      .then(({ getCurrentWebview }) =>
        getCurrentWebview().onDragDropEvent((event) => {
          if (!active) return;
          if (event.payload.type === "drop" && event.payload.paths.length > 0) {
            void handleNativePathsSelected(event.payload.paths);
          }
        })
      )
      .then((fn) => {
        if (active) {
          unlisten = fn;
        } else {
          fn();
        }
      })
      .catch(() => {
        // Ignore if webview drag-drop API is unavailable in current runtime.
      });
    return () => {
      active = false;
      unlisten?.();
    };
  }, [activeRoute, handleNativePathsSelected, isNative]);

  const handleFilesSelected = async (files: FileList) => {
    const first = files[0];
    if (!first) return;
    try {
      const inspected = await service.inspectFile(first);
      openInspectedInput(inspected);
    } catch (err) {
      showToast(
        err instanceof Error
          ? err.message
          : "Could not inspect selected file."
      );
    }
  };

  const handleOpenFolder = useCallback(
    (dir: string, fileName?: string) => {
      if (isNative) {
        void service.openOutputFolder?.(dir, fileName).catch((err) => {
          showToast(
            err instanceof Error
              ? `Could not open folder: ${err.message}`
              : "Could not open output folder."
          );
        });
        return;
      }
      showToast(`Demo preview: would open folder "${dir}" on Windows.`);
    },
    [isNative, service, showToast]
  );

  const handleEnqueueImageJob = (
    input: InspectedInput,
    options: ImageJobOptions
  ) => {
    if (isNative) {
      if (!service.enqueueImageJob) return;
      void service
        .enqueueImageJob(input.path, options)
        .then((created) => {
          setJobs((prev) => {
            const exists = prev.some((j) => j.id === created.id);
            return exists
              ? prev.map((j) => (j.id === created.id ? created : j))
              : [created, ...prev];
          });
          setActiveRoute("queue");
          showToast("Task added to native Queue.");
        })
        .catch((err) => {
          showToast(
            err instanceof Error
              ? `Cannot enqueue task: ${err.message}`
              : "Cannot enqueue image task."
          );
        });
      return;
    }

    const baseName = input.name.replace(/\.[^.]+$/, "");
    const outputName = `${baseName}.${options.targetFormat}`;
    const estBytes = service.estimateImageOutputBytes(input, options);
    enqueueJob({
      id: `job-${Date.now()}`,
      title: input.name,
      sourceName: input.name,
      outputName,
      outputDir: options.outputDir,
      operation: "image_convert",
      operationLabel: `Convert image to ${options.targetFormat.toUpperCase()}`,
      status: "queued",
      stageLabel: "Waiting",
      progress: 0,
      inputBytes: input.sizeBytes,
      outputBytes: estBytes,
      createdAt: formatCurrentTime(),
      isDemo: true,
    });
    setActiveRoute("queue");
    showToast("Task added to Queue.");
  };

  const handleEnqueueVideoDemo = (
    input: InspectedInput,
    options: VideoJobOptions
  ) => {
    if (isNative) {
      if (!service.enqueueVideoJob) return;
      void service
        .enqueueVideoJob(input.path, options)
        .then((created) => {
          setJobs((prev) => {
            const exists = prev.some((j) => j.id === created.id);
            return exists
              ? prev.map((j) => (j.id === created.id ? created : j))
              : [created, ...prev];
          });
          setActiveRoute("queue");
          showToast("Video task added to native Queue.");
        })
        .catch((err) => {
          showToast(
            err instanceof Error
              ? `Cannot enqueue video task: ${err.message}`
              : "Cannot enqueue video task."
          );
        });
      return;
    }
    const isMerge = options.mode === "merge";
    const outputName = isMerge
      ? input.name.replace(/\.[^.]+$/, " (merged).mp4")
      : input.name.replace(/\.[^.]+$/, ` (${options.targetMb}MB).mp4`);
    enqueueJob({
      id: `job-${Date.now()}`,
      title: input.name,
      sourceName: input.name,
      outputName,
      outputDir: options.outputDir,
      operation: isMerge
        ? "video_merge"
        : options.mode === "convert"
          ? "video_convert"
          : options.mode === "trim"
            ? "video_trim"
            : options.mode === "extract_audio"
              ? "video_extract_audio"
              : "video_compress",
      operationLabel: isMerge
        ? `Merge ${options.mergePaths?.length ?? 2} videos`
        : options.mode === "convert"
          ? "Convert video"
          : options.mode === "trim"
            ? "Trim video"
            : options.mode === "extract_audio"
              ? "Extract audio"
              : "Compress video",
      status: "queued",
      stageLabel: "Waiting",
      progress: 0,
      inputBytes: input.sizeBytes,
      outputBytes: isMerge
        ? Math.round(input.sizeBytes * 1.6)
        : Math.round(options.targetMb * 960_000),
      createdAt: formatCurrentTime(),
      isDemo: true,
    });
    setActiveRoute("queue");
    showToast("Video task added to Queue.");
  };

  const handleEnqueueDownload = (options: DownloadJobOptions) => {
    if (isNative) {
      if (!service.enqueueDownloadJob) return;
      void service
        .enqueueDownloadJob(options)
        .then((created) => {
          setJobs((prev) => {
            const exists = prev.some((j) => j.id === created.id);
            return exists
              ? prev.map((j) => (j.id === created.id ? created : j))
              : [created, ...prev];
          });
          showToast("Download added to native Queue.");
        })
        .catch((err) => {
          showToast(
            err instanceof Error
              ? `Cannot start download: ${err.message}`
              : "Cannot start download."
          );
        });
      return;
    }

    const ext = options.mode === "audio_only" ? options.audioFormat : "mp4";
    const stem = (options.customFilename?.trim() || options.title?.trim() || "jettkit-download")
      .replace(/[<>:"/\\|?*]+/g, "_")
      .slice(0, 80);
    const outputName = `${stem}.${ext}`;
    const opLabel =
      options.mode === "audio_only"
        ? `Download audio (${options.audioFormat.toUpperCase()})`
        : `Download video (${options.quality.replace(/^p/, "")} MP4)`;

    enqueueJob({
      id: `job-${Date.now()}`,
      title: options.title?.trim() || stem,
      sourceName: options.url,
      outputName,
      outputDir: options.outputDir,
      operation: "media_download",
      operationLabel: opLabel,
      status: "queued",
      stageLabel: "Waiting",
      progress: 0,
      inputBytes: options.estimatedBytes ?? 48_000_000,
      outputBytes: options.estimatedBytes ?? 48_000_000,
      createdAt: formatCurrentTime(),
      isDemo: true,
    });
    showToast("Download added to Queue (Demo).");
  };

  const handleOpenDownloadedInStudio = async (
    job: JobItem,
    target: "video" | "audio"
  ) => {
    const cleanDir = job.outputDir.replace(/[\\/]+$/, "");
    const fullPath = `${cleanDir}\\${job.outputName}`;

    if (isNative && service.inspectPath) {
      try {
        const inspected = await service.inspectPath(fullPath);
        if (target === "video") {
          setActiveVideoInput(inspected);
          setActiveRoute("video");
          showToast(`Opened "${job.outputName}" in Video Studio.`);
        } else {
          setActiveAudioInput(inspected);
          setActiveRoute("audio");
          showToast(`Opened "${job.outputName}" in Audio Studio.`);
        }
      } catch (err) {
        showToast(
          err instanceof Error
            ? `Unable to open file in Studio: ${err.message}`
            : "Unable to open file in Studio."
        );
      }
      return;
    }

    const demoInput: InspectedInput = {
      ...service.createDemoInput(target),
      id: `dl-handoff-${Date.now()}`,
      name: job.outputName,
      path: fullPath,
      sizeBytes: job.outputBytes ?? job.inputBytes,
      kind: target,
    };
    if (target === "video") {
      setActiveVideoInput(demoInput);
      setActiveRoute("video");
      showToast(`Opened "${job.outputName}" in Video Studio (Demo).`);
    } else {
      setActiveAudioInput(demoInput);
      setActiveRoute("audio");
      showToast(`Opened "${job.outputName}" in Audio Studio (Demo).`);
    }
  };

  const handleEnqueueAudioDemo = (
    input: InspectedInput,
    options: AudioJobOptions
  ) => {
    if (isNative) {
      if (!service.enqueueAudioJob) return;
      void service
        .enqueueAudioJob(input.path, options)
        .then((created) => {
          setJobs((prev) => {
            const exists = prev.some((j) => j.id === created.id);
            return exists
              ? prev.map((j) => (j.id === created.id ? created : j))
              : [created, ...prev];
          });
          setActiveRoute("queue");
          showToast("Audio task added to native Queue.");
        })
        .catch((err) => {
          showToast(
            err instanceof Error
              ? `Cannot enqueue audio task: ${err.message}`
              : "Cannot enqueue audio task."
          );
        });
      return;
    }
    const baseName = input.name.replace(/\.[^.]+$/, "");
    const outputName = `${baseName}-${options.mode}.${options.format}`;
    enqueueJob({
      id: `job-${Date.now()}`,
      title: input.name,
      sourceName: input.name,
      outputName,
      outputDir: options.outputDir,
      operation: "audio_convert",
      operationLabel: `Convert audio to ${options.format.toUpperCase()}`,
      status: "queued",
      stageLabel: "Waiting",
      progress: 0,
      inputBytes: input.sizeBytes,
      outputBytes: Math.round(input.sizeBytes * 0.45),
      createdAt: formatCurrentTime(),
      isDemo: true,
    });
    setActiveRoute("queue");
    showToast("Audio task added to Queue.");
  };

  const handleEnqueuePdf = async (payload: PdfStudioSubmitPayload) => {
    if (isNative && service.enqueuePdfJob) {
      try {
        const record = await service.enqueuePdfJob(payload.sourcePath, payload.options);
        setJobs((prev) => [record, ...prev.filter((j) => j.id !== record.id)]);
        setActiveRoute("queue");
        showToast(`PDF job queued: ${record.operationLabel ?? record.title}`);
      } catch (err) {
        showToast(err instanceof Error ? err.message : String(err));
      }
      return;
    }

    const opMap: Record<string, JobItem["operation"]> = {
      merge: "pdf_merge",
      split: "pdf_split",
      reorder: "pdf_reorder",
      rotate: "pdf_rotate",
      images_to_pdf: "pdf_images_to_pdf",
      pdf_to_images: "pdf_to_images",
      compress: "pdf_compress",
    };

    enqueueJob({
      id: `job-${Date.now()}`,
      title: payload.summary.title,
      sourceName: payload.summary.sourceName,
      outputName: payload.summary.outputName,
      outputDir: payload.options.outputDir,
      operation: opMap[payload.options.mode] ?? "pdf_merge",
      operationLabel: `PDF ${payload.options.mode} (${payload.summary.fileCount} files)`,
      status: "queued",
      stageLabel: "Waiting",
      progress: 0,
      inputBytes: payload.summary.totalBytes,
      outputBytes: Math.round(payload.summary.totalBytes * 0.72),
      createdAt: formatCurrentTime(),
      isDemo: true,
    });
    setActiveRoute("queue");
    showToast("PDF task added to Queue (Demo).");
  };

  const handlePauseJob = (id: string) => {
    if (isNative) return;
    setJobs((prev) =>
      prev.map((j) =>
        j.id === id && j.isDemo && j.status === "running"
          ? { ...j, status: "paused", stageLabel: "Paused" }
          : j
      )
    );
  };

  const handleResumeJob = (id: string) => {
    if (isNative) return;
    setJobs((prev) =>
      prev.map((j) =>
        j.id === id && j.isDemo && j.status === "paused"
          ? { ...j, status: "running", stageLabel: j.operationLabel ?? "Processing" }
          : j
      )
    );
  };

  const handleCancelJob = (id: string) => {
    if (isNative) {
      void service
        .cancelJob?.(id)
        .then((updated) => {
          setJobs((prev) => prev.map((j) => (j.id === updated.id ? updated : j)));
          showToast("Cancellation requested.");
        })
        .catch((err) => {
          showToast(
            err instanceof Error ? `Cancel failed: ${err.message}` : "Cancel failed."
          );
        });
      return;
    }
    setJobs((prev) => prev.filter((j) => j.id !== id));
    showToast("Task cancelled.");
  };

  const handleRetryJob = (id: string, newOutputDir?: string) => {
    if (isNative) {
      void service
        .retryJob?.(id, newOutputDir)
        .then((updated) => {
          setJobs((prev) => prev.map((j) => (j.id === updated.id ? updated : j)));
          showToast(
            newOutputDir
              ? `Output folder updated to "${newOutputDir}" and task requeued.`
              : "Task requeued."
          );
        })
        .catch((err) => {
          showToast(
            err instanceof Error ? `Retry failed: ${err.message}` : "Retry failed."
          );
        });
      return;
    }
    setJobs((prev) =>
      prev.map((j) =>
        j.id === id
          ? {
              ...j,
              status: "queued",
              progress: 0,
              etaSec: undefined,
              outputDir: newOutputDir ?? j.outputDir,
              errorMessage: undefined,
              errorCode: undefined,
              stageLabel: "Waiting",
            }
          : j
      )
    );
    showToast(
      newOutputDir
        ? `Output folder updated to "${newOutputDir}" and task requeued.`
        : "Task requeued."
    );
  };

  const handleSimulateFailedJob = () => {
    if (isNative) {
      showToast("Simulated errors are disabled in native desktop mode.");
      return;
    }
    const failedJob: JobItem = {
      id: `job-fail-${Date.now()}`,
      title: "corrupted-input.png",
      sourceName: "corrupted-input.png",
      outputName: "corrupted-input.webp",
      outputDir: settings.defaultOutputDir,
      operation: "image_convert",
      operationLabel: "Convert image to WebP",
      status: "failed",
      stageLabel: "Failed",
      progress: null,
      inputBytes: 1_240_000,
      createdAt: formatCurrentTime(),
      errorMessage: "Input header invalid — original file untouched",
      errorCode: "decode_error",
      isDemo: true,
    };
    setJobs((prev) => [failedJob, ...prev]);
    showToast("Simulated failed task added to Needs attention.");
  };

  // Refresh History on route visit so missing-file status stays accurate if files moved/deleted on disk.
  useEffect(() => {
    if (!isNative || (activeRoute !== "history" && activeRoute !== "home")) return;
    let active = true;
    void service.listHistory?.().then((fresh) => {
      if (!active || !fresh) return;
      for (const item of fresh) {
        if (!item.fileExists) {
          const p = resolveHistoryMediaPath(item);
          if (p) thumbnailService.invalidateFrontendMemo(p);
        }
      }
      setHistory(fresh);
    });
    return () => {
      active = false;
    };
  }, [activeRoute, isNative, service]);

  const activeQueueCount = useMemo(
    () =>
      jobs.filter(
        (j) =>
          j.status === "queued" ||
          j.status === "running" ||
          j.status === "paused" ||
          j.status === "validating"
      ).length,
    [jobs]
  );

  const downloadJobs = useMemo(
    () => jobs.filter((j) => j.operation === "media_download"),
    [jobs]
  );

  const pdfJobs = useMemo(
    () => jobs.filter((j) => j.operation.startsWith("pdf_")),
    [jobs]
  );

  useEffect(() => {
    if (closeGuardActiveCount === null) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        setCloseGuardActiveCount(null);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [closeGuardActiveCount]);

  if (showOnboarding) {
    return (
      <>
        <OnboardingView
          initialStep={isReplayingOnboarding ? 0 : onboardingState.lastStep}
          settings={settings}
          resolvedTheme={resolvedTheme}
          isDemoMode={service.mode === "demo"}
          isReplay={isReplayingOnboarding}
          onStepChange={handleOnboardingStepChange}
          onUpdateSettings={updateSettings}
          onSaveComplete={handleOnboardingSaveComplete}
          onFinishTransition={handleOnboardingFinishTransition}
          onContinueForSession={handleOnboardingContinueForSession}
          onSkip={handleOnboardingSkip}
        />
        {showSplash && (
          <SplashOverlay
            isFirstLaunch={true}
            isAppReady={isAppReady}
            targetBrand="onboarding"
            reducedMotion={effectiveReducedMotion}
            reducedTransparency={effectiveReducedTransparency}
            onComplete={handleSplashComplete}
          />
        )}
      </>
    );
  }

  return (
    <>
      <AppShell
        activeRoute={activeRoute}
        onNavigate={setActiveRoute}
        resolvedTheme={resolvedTheme}
        themeMode={settings.theme}
        onToggleTheme={() =>
          updateSettings({
            theme: resolvedTheme === "dark" ? "light" : "dark",
          })
        }
        activeQueueCount={activeQueueCount}
        isDemoMode={service.mode === "demo"}
      >
        <ViewErrorBoundary resetKey={activeRoute}>
          <PageTransition
            routeKey={activeRoute}
            reducedMotion={effectiveReducedMotion}
          >
            <Suspense
              fallback={
                <DelayedSkeleton
                  delayMs={200}
                  variant={
                    activeRoute === "home"
                      ? "home"
                      : activeRoute === "queue" ||
                          activeRoute === "history" ||
                          activeRoute === "settings"
                        ? "list"
                        : "studio"
                  }
                />
              }
            >
              {activeRoute === "home" && (
                <HomeView
                  recentHistory={history}
                  onNavigate={setActiveRoute}
                  onFilesSelected={(files) => void handleFilesSelected(files)}
                  onBrowseNative={
                    isNative ? () => void handleBrowseHomeNative() : undefined
                  }
                  onOpenFolderDemo={(dir) => handleOpenFolder(dir)}
                />
              )}

              {activeRoute === "image" && (
                <ImageStudioView
                  activeInput={activeImageInput}
                  defaultOutputDir={settings.defaultOutputDir}
                  onSelectInput={setActiveImageInput}
                  onEnqueueImageJob={handleEnqueueImageJob}
                />
              )}

              {activeRoute === "video" && (
                <VideoStudioView
                  activeInput={activeVideoInput}
                  defaultOutputDir={settings.defaultOutputDir}
                  onSelectInput={setActiveVideoInput}
                  onEnqueueVideoDemo={handleEnqueueVideoDemo}
                />
              )}

              {activeRoute === "downloader" && (
                <DownloaderView
                  defaultOutputDir={settings.defaultOutputDir}
                  downloadJobs={downloadJobs}
                  onEnqueueDownload={handleEnqueueDownload}
                  onCancelJob={handleCancelJob}
                  onRetryJob={(id) => handleRetryJob(id)}
                  onOpenFolder={(dir, fileName) => handleOpenFolder(dir, fileName)}
                  onOpenInStudio={(job, target) =>
                    void handleOpenDownloadedInStudio(job, target)
                  }
                />
              )}

              {activeRoute === "audio" && (
                <AudioStudioView
                  activeInput={activeAudioInput}
                  defaultOutputDir={settings.defaultOutputDir}
                  onSelectInput={setActiveAudioInput}
                  onEnqueueAudioDemo={handleEnqueueAudioDemo}
                />
              )}

              {activeRoute === "pdf" && (
                <PDFStudioView
                  defaultOutputDir={settings.defaultOutputDir}
                  recentPdfJobs={pdfJobs}
                  initialDocs={
                    wantsSample
                      ? [
                          {
                            id: "pdf-sample-1",
                            name: "Indonesia Highlights.pdf",
                            sizeBytes: 4_820_000,
                            pageCount: 6,
                            accent: "from-sky-500/20 via-indigo-500/15 to-amber-500/20",
                          },
                          {
                            id: "pdf-sample-2",
                            name: "Indonesia Islands Guide.pdf",
                            sizeBytes: 3_640_000,
                            pageCount: 4,
                            accent: "from-rose-500/20 via-violet-500/15 to-emerald-500/20",
                          },
                        ]
                      : undefined
                  }
                  onEnqueuePdf={handleEnqueuePdf}
                />
              )}

              {activeRoute === "queue" && (
                <QueueView
                  jobs={jobs}
                  defaultOutputDir={settings.defaultOutputDir}
                  onPauseJob={handlePauseJob}
                  onResumeJob={handleResumeJob}
                  onCancelJob={handleCancelJob}
                  onRetryJob={handleRetryJob}
                  onSimulateFailedJob={handleSimulateFailedJob}
                  onBrowseFiles={() => setActiveRoute("home")}
                  onViewHistory={() => setActiveRoute("history")}
                  onOpenFolder={(dir, fileName) => handleOpenFolder(dir, fileName)}
                />
              )}

              {activeRoute === "history" && (
                <HistoryView
                  items={history}
                  onOpenFolderDemo={(dir) => handleOpenFolder(dir)}
                  onRemoveHistoryItem={(id) => {
                    const target = history.find((item) => item.id === id);
                    if (target) {
                      const p = resolveHistoryMediaPath(target);
                      if (p) thumbnailService.invalidateFrontendMemo(p);
                    }
                    if (isNative) {
                      void service.deleteHistoryItem?.(id).catch((err) => {
                        showToast(
                          err instanceof Error
                            ? `Failed to remove history: ${err.message}`
                            : "Failed to remove history record."
                        );
                      });
                    }
                    setHistory((prev) => prev.filter((item) => item.id !== id));
                    showToast("History record removed (files untouched).");
                  }}
                  onClearHistory={(ids) => {
                    const idSet = new Set(ids);
                    for (const item of history) {
                      if (idSet.has(item.id)) {
                        const p = resolveHistoryMediaPath(item);
                        if (p) thumbnailService.invalidateFrontendMemo(p);
                      }
                    }
                    if (isNative) {
                      void service.clearHistory?.(ids).catch((err) => {
                        showToast(
                          err instanceof Error
                            ? `Failed to clear history: ${err.message}`
                            : "Failed to clear history records."
                        );
                      });
                    }
                    setHistory((prev) => prev.filter((item) => !idSet.has(item.id)));
                    showToast(
                      `Cleared ${ids.length} history ${ids.length === 1 ? "record" : "records"} (files untouched).`
                    );
                  }}
                />
              )}

              {activeRoute === "settings" && (
                <SettingsView
                  settings={settings}
                  isDemoMode={service.mode === "demo"}
                  onUpdateSettings={updateSettings}
                  onReplayOnboarding={handleReplayOnboarding}
                  onShowNotice={showToast}
                />
              )}
            </Suspense>
          </PageTransition>
        </ViewErrorBoundary>
      </AppShell>

      {showSplash && (
        <SplashOverlay
          isFirstLaunch={false}
          isAppReady={isAppReady}
          targetBrand="sidebar"
          reducedMotion={effectiveReducedMotion}
          reducedTransparency={effectiveReducedTransparency}
          onComplete={handleSplashComplete}
        />
      )}

      {showOnboardingComplete && (
        <OnboardingCompleteOverlay
          reducedMotion={effectiveReducedMotion}
          reducedTransparency={effectiveReducedTransparency}
          onComplete={handleOnboardingCompleteDone}
        />
      )}

      {/* Close guard dialog when active jobs are still running */}
      {closeGuardActiveCount !== null && (
        <div
          role="dialog"
          aria-modal="true"
          aria-labelledby="close-guard-title"
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/45 p-4"
        >
          <div className="solid-panel w-full max-w-md rounded-[20px] p-6 shadow-2xl">
            <h3
              id="close-guard-title"
              className="text-[18px] font-bold text-[var(--text-primary)]"
            >
              Active tasks are still running
            </h3>
            <p className="mt-2 text-[14px] leading-relaxed text-[var(--text-secondary)]">
              {closeGuardActiveCount === 1
                ? "1 task is currently processing. Exiting now will cancel the active task and clean up temporary files."
                : `${closeGuardActiveCount} tasks are currently processing. Exiting now will cancel all active tasks and clean up temporary files.`}
            </p>
            <div className="mt-6 flex items-center justify-end gap-2.5">
              <button
                type="button"
                autoFocus
                onClick={() => setCloseGuardActiveCount(null)}
                className="inline-flex h-10 cursor-pointer items-center rounded-[10px] border border-[var(--border-strong)] bg-[var(--bg-surface)] px-4 text-[14px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-elevated)]"
              >
                Return to app
              </button>
              <button
                type="button"
                onClick={() => {
                  setCloseGuardActiveCount(null);
                  void service.confirmForceCloseApp?.();
                }}
                className="inline-flex h-10 cursor-pointer items-center rounded-[10px] bg-rose-600 px-4 text-[14px] font-semibold text-white transition-colors hover:bg-rose-700"
              >
                Cancel tasks & exit
              </button>
            </div>
          </div>
        </div>
      )}

      <SuccessFeedback
        notification={successNotice}
        reducedMotion={effectiveReducedMotion}
        onOpenFolder={(dir) => handleOpenFolder(dir)}
        onDismiss={() => setSuccessNotice(null)}
      />

      {/* Accessible toast notification */}
      {toast && (
        <div
          role="status"
          aria-live="polite"
          className="solid-panel fixed bottom-5 left-1/2 z-50 max-w-sm -translate-x-1/2 rounded-[14px] px-4 py-3 text-xs font-medium text-[var(--text-primary)] shadow-xl"
        >
          {toast}
        </div>
      )}
    </>
  );
}
