import { useEffect, useRef, useState } from "react";
import { AppShell } from "./AppShell";
import { HomeView } from "../features/home/HomeView";
import { ImageStudioView } from "../features/image/ImageStudioView";
import { VideoStudioView } from "../features/video/VideoStudioView";
import { DownloaderView } from "../features/downloader/DownloaderView";
import { QueueView } from "../features/queue/QueueView";
import { HistoryView } from "../features/history/HistoryView";
import { SettingsView } from "../features/settings/SettingsView";
import { StudioPlaceholderView } from "../features/placeholders/StudioPlaceholderView";
import { getJettKitService } from "../services";
import {
  INITIAL_DEMO_HISTORY,
  INITIAL_DEMO_JOBS,
} from "../services/demoAdapter";
import type {
  AppSettings,
  DownloaderMetadata,
  HistoryItem,
  ImageJobOptions,
  InspectedInput,
  JobItem,
  NavRoute,
  VideoJobOptions,
} from "../services/types";

export function App() {
  const service = getJettKitService();
  const [activeRoute, setActiveRoute] = useState<NavRoute>("home");
  const [settings, setSettings] = useState<AppSettings>(() => {
    const paramTheme =
      typeof window !== "undefined"
        ? new URLSearchParams(window.location.search).get("theme")
        : null;
    const initialTheme =
      paramTheme === "dark" || paramTheme === "light" ? paramTheme : "light";
    return {
      theme: initialTheme,
      defaultOutputDir: "C:\\Users\\Demo\\Downloads\\JettKit",
      maxConcurrency: 1,
      reducedMotion: false,
      reducedTransparency: false,
      hardwareAcceleration: "auto",
    };
  });

  const [systemDark, setSystemDark] = useState<boolean>(() =>
    typeof window !== "undefined"
      ? window.matchMedia("(prefers-color-scheme: dark)").matches
      : true
  );

  const [activeImageInput, setActiveImageInput] =
    useState<InspectedInput | null>(null);
  const [jobs, setJobs] = useState<JobItem[]>(INITIAL_DEMO_JOBS);
  const [history, setHistory] = useState<HistoryItem[]>(INITIAL_DEMO_HISTORY);
  const [toast, setToast] = useState<string | null>(null);
  const timersRef = useRef<Map<string, number[]>>(new Map());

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
    return () => mq.removeEventListener("change", listener);
  }, []);

  useEffect(() => {
    const root = document.documentElement;
    root.classList.toggle("dark", resolvedTheme === "dark");
    root.classList.toggle("reduced-motion", settings.reducedMotion);
    root.classList.toggle("reduced-transparency", settings.reducedTransparency);
  }, [resolvedTheme, settings.reducedMotion, settings.reducedTransparency]);

  const showToast = (msg: string) => {
    setToast(msg);
    window.setTimeout(() => {
      setToast((current) => (current === msg ? null : current));
    }, 3200);
  };

  const clearJobTimers = (jobId: string) => {
    const list = timersRef.current.get(jobId);
    if (list) {
      list.forEach((t) => window.clearTimeout(t));
      timersRef.current.delete(jobId);
    }
  };

  const runSimulatedJob = (job: JobItem, outputBytes: number, opLabel: string) => {
    setJobs((prev) => [job, ...prev]);
    const t1 = window.setTimeout(() => {
      setJobs((prev) =>
        prev.map((j) =>
          j.id === job.id
            ? { ...j, status: "running", progress: 42, stageLabel: "Processing (Demo simulation)" }
            : j
        )
      );
    }, 550);

    const t2 = window.setTimeout(() => {
      setJobs((prev) =>
        prev.map((j) =>
          j.id === job.id
            ? { ...j, status: "validating", progress: 88, stageLabel: "Validating output (Demo)" }
            : j
        )
      );
    }, 1250);

    const t3 = window.setTimeout(() => {
      setJobs((prev) =>
        prev.map((j) =>
          j.id === job.id
            ? {
                ...j,
                status: "completed",
                progress: 100,
                outputBytes,
                stageLabel: "Completed (Demo simulation — no file written)",
              }
            : j
        )
      );
      setHistory((prev) => [
        {
          id: `hist-${Date.now()}`,
          sourceName: job.sourceName,
          outputName: job.outputName,
          outputDir: job.outputDir,
          operationLabel: opLabel,
          completedAt: "Just now",
          inputBytes: job.inputBytes,
          outputBytes,
          status: "completed",
          fileExists: true,
          isDemo: true,
        },
        ...prev,
      ]);
      timersRef.current.delete(job.id);
    }, 1900);

    timersRef.current.set(job.id, [t1, t2, t3]);
  };

  const handleFilesSelected = async (files: FileList) => {
    const first = files[0];
    if (!first) return;
    const inspected = await service.inspectFile(first);
    if (inspected.kind === "image") {
      setActiveImageInput(inspected);
      setActiveRoute("image");
      showToast(`Loaded "${inspected.name}" into Image Studio (Demo).`);
    } else if (inspected.kind === "video") {
      setActiveRoute("video");
      showToast(`Detected video "${inspected.name}". Opened Video Studio preview.`);
    } else if (inspected.kind === "audio") {
      setActiveRoute("audio");
    } else if (inspected.kind === "pdf") {
      setActiveRoute("pdf");
    } else {
      showToast(`Unsupported file type "${inspected.name}".`);
    }
  };

  const handleEnqueueImageJob = (
    input: InspectedInput,
    options: ImageJobOptions
  ) => {
    const baseName = input.name.replace(/\.[^.]+$/, "");
    const outputName = `${baseName}.${options.targetFormat}`;
    const estBytes = service.estimateImageOutputBytes(input, options);
    const job: JobItem = {
      id: `job-${Date.now()}`,
      title: `${input.name} → ${outputName}`,
      sourceName: input.name,
      outputName,
      outputDir: options.outputDir,
      operation: "image_convert",
      status: "queued",
      stageLabel: "Queued (Demo simulation)",
      progress: 10,
      inputBytes: input.sizeBytes,
      createdAt: "Just now",
      isDemo: true,
    };
    runSimulatedJob(
      job,
      estBytes,
      `Image Convert (→ ${options.targetFormat.toUpperCase()})`
    );
    setActiveRoute("queue");
    showToast("Demo task queued. No local files are modified in browser preview.");
  };

  const handleEnqueueVideoDemo = (
    input: InspectedInput,
    options: VideoJobOptions
  ) => {
    const outputName = input.name.replace(/\.[^.]+$/, ` (${options.targetMb}MB).mp4`);
    const job: JobItem = {
      id: `job-${Date.now()}`,
      title: `${input.name} → ${outputName}`,
      sourceName: input.name,
      outputName,
      outputDir: options.outputDir,
      operation: "video_compress",
      status: "queued",
      stageLabel: "Queued (Demo simulation)",
      progress: 8,
      inputBytes: input.sizeBytes,
      createdAt: "Just now",
      isDemo: true,
    };
    runSimulatedJob(
      job,
      Math.round(options.targetMb * 960_000),
      `Video Compress (Target ${options.targetMb} MB)`
    );
    setActiveRoute("queue");
    showToast("Video demo task added to Queue.");
  };

  const handleEnqueueDownloadDemo = (
    meta: DownloaderMetadata,
    formatLabel: string,
    outputDir: string
  ) => {
    const outputName = `${meta.platform.toLowerCase()}-clip.mp4`;
    const job: JobItem = {
      id: `job-${Date.now()}`,
      title: `${meta.title} (${formatLabel})`,
      sourceName: meta.url,
      outputName,
      outputDir,
      operation: "media_download",
      status: "queued",
      stageLabel: "Queued download (Demo simulation)",
      progress: 5,
      inputBytes: 64_200_000,
      createdAt: "Just now",
      isDemo: true,
    };
    runSimulatedJob(job, 64_200_000, `Download (${meta.platform})`);
    setActiveRoute("queue");
    showToast("Demo download queued.");
  };

  const handleCancelJob = (id: string) => {
    clearJobTimers(id);
    setJobs((prev) =>
      prev.map((j) =>
        j.id === id
          ? { ...j, status: "cancelled", stageLabel: "Cancelled by user (Demo)" }
          : j
      )
    );
    showToast("Task cancelled. Temporary files cleaned (Demo).");
  };

  const handleRetryJob = (id: string) => {
    const target = jobs.find((j) => j.id === id);
    if (!target) return;
    setJobs((prev) => prev.filter((j) => j.id !== id));
    runSimulatedJob(
      {
        ...target,
        id: `job-${Date.now()}`,
        status: "queued",
        progress: 10,
        errorMessage: undefined,
        stageLabel: "Retrying (Demo simulation)",
      },
      target.outputBytes ?? Math.round(target.inputBytes * 0.3),
      "Retry task (Demo)"
    );
  };

  const handleSimulateFailedJob = () => {
    const failedJob: JobItem = {
      id: `job-fail-${Date.now()}`,
      title: "corrupted-input.png → corrupted-input.webp",
      sourceName: "corrupted-input.png",
      outputName: "corrupted-input.webp",
      outputDir: settings.defaultOutputDir,
      operation: "image_convert",
      status: "failed",
      stageLabel: "Failed during decode (Demo)",
      progress: null,
      inputBytes: 1_240_000,
      createdAt: "Just now",
      errorMessage:
        "Simulated error: input header invalid. Original file untouched; you can retry or remove.",
      isDemo: true,
    };
    setJobs((prev) => [failedJob, ...prev]);
  };

  const activeQueueCount = jobs.filter(
    (j) =>
      j.status === "queued" ||
      j.status === "running" ||
      j.status === "validating"
  ).length;

  return (
    <>
      <AppShell
        activeRoute={activeRoute}
        onNavigate={setActiveRoute}
        resolvedTheme={resolvedTheme}
        themeMode={settings.theme}
        onToggleTheme={() =>
          setSettings((prev) => ({
            ...prev,
            theme: resolvedTheme === "dark" ? "light" : "dark",
          }))
        }
        activeQueueCount={activeQueueCount}
        isDemoMode={service.mode === "demo"}
      >
        {activeRoute === "home" && (
          <HomeView
            recentHistory={history}
            onNavigate={setActiveRoute}
            onFilesSelected={(files) => void handleFilesSelected(files)}
            onOpenFolderDemo={(dir) =>
              showToast(`Demo preview: would open folder "${dir}" on Windows.`)
            }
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
            defaultOutputDir={settings.defaultOutputDir}
            onEnqueueVideoDemo={handleEnqueueVideoDemo}
          />
        )}

        {activeRoute === "downloader" && (
          <DownloaderView
            defaultOutputDir={settings.defaultOutputDir}
            onEnqueueDownloadDemo={handleEnqueueDownloadDemo}
          />
        )}

        {activeRoute === "audio" && <StudioPlaceholderView kind="audio" />}
        {activeRoute === "pdf" && <StudioPlaceholderView kind="pdf" />}

        {activeRoute === "queue" && (
          <QueueView
            jobs={jobs}
            onCancelJob={handleCancelJob}
            onRetryJob={handleRetryJob}
            onSimulateFailedJob={handleSimulateFailedJob}
          />
        )}

        {activeRoute === "history" && (
          <HistoryView
            items={history}
            onOpenFolderDemo={(dir) =>
              showToast(`Demo preview: would open folder "${dir}" on Windows.`)
            }
            onRemoveHistoryItem={(id) => {
              setHistory((prev) => prev.filter((item) => item.id !== id));
              showToast("History record removed (files untouched).");
            }}
          />
        )}

        {activeRoute === "settings" && (
          <SettingsView
            settings={settings}
            onUpdateSettings={(patch) =>
              setSettings((prev) => ({ ...prev, ...patch }))
            }
          />
        )}
      </AppShell>

      {/* Accessible toast notification */}
      {toast && (
        <div
          role="status"
          aria-live="polite"
          className="solid-panel fixed bottom-5 right-5 z-50 max-w-sm rounded-[14px] px-4 py-3 text-xs font-medium text-[var(--text-primary)] shadow-xl"
        >
          {toast}
        </div>
      )}
    </>
  );
}
