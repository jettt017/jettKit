import {
  AlertTriangle,
  CheckCircle2,
  Clock,
  Loader2,
  PauseCircle,
  ShieldCheck,
  XCircle,
} from "lucide-react";
import type { JobStatus } from "../services/types";

interface StatusBadgeProps {
  status: JobStatus;
}

const STATUS_META: Record<
  JobStatus,
  { label: string; className: string; icon: typeof Clock; spin?: boolean }
> = {
  queued: {
    label: "Queued",
    className:
      "bg-slate-500/15 text-slate-700 dark:text-slate-300 border-slate-500/25",
    icon: Clock,
  },
  running: {
    label: "Running",
    className:
      "bg-sky-500/15 text-sky-800 dark:text-sky-300 border-sky-500/30",
    icon: Loader2,
    spin: true,
  },
  paused: {
    label: "Paused",
    className:
      "bg-amber-500/15 text-amber-800 dark:text-amber-300 border-amber-500/30",
    icon: PauseCircle,
  },
  validating: {
    label: "Validating",
    className:
      "bg-violet-500/15 text-violet-800 dark:text-violet-300 border-violet-500/30",
    icon: ShieldCheck,
  },
  cancelling: {
    label: "Cancelling",
    className:
      "bg-amber-500/15 text-amber-800 dark:text-amber-300 border-amber-500/30",
    icon: Loader2,
    spin: true,
  },
  completed: {
    label: "Completed",
    className:
      "bg-emerald-500/15 text-emerald-800 dark:text-emerald-300 border-emerald-500/30",
    icon: CheckCircle2,
  },
  cancelled: {
    label: "Cancelled",
    className:
      "bg-amber-500/15 text-amber-800 dark:text-amber-300 border-amber-500/30",
    icon: XCircle,
  },
  failed: {
    label: "Failed",
    className:
      "bg-rose-500/15 text-rose-800 dark:text-rose-300 border-rose-500/30",
    icon: AlertTriangle,
  },
  interrupted: {
    label: "Interrupted",
    className:
      "bg-orange-500/15 text-orange-800 dark:text-orange-300 border-orange-500/30",
    icon: AlertTriangle,
  },
};

export function StatusBadge({ status }: StatusBadgeProps) {
  const meta = STATUS_META[status];
  const Icon = meta.icon;
  return (
    <span
      className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-xs font-medium ${meta.className}`}
    >
      <Icon
        className={`h-3.5 w-3.5 ${meta.spin ? "animate-spin" : ""}`}
        aria-hidden="true"
      />
      <span>{meta.label}</span>
    </span>
  );
}
