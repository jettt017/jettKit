import { demoAdapter } from "./demoAdapter";
import { tauriAdapter } from "./tauriAdapter";
import type { JettKitService } from "./types";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function getJettKitService(): JettKitService {
  return isTauriRuntime() ? tauriAdapter : demoAdapter;
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  const kb = bytes / 1024;
  if (kb < 1024) return `${kb.toFixed(1)} KB`;
  const mb = kb / 1024;
  return `${mb.toFixed(2)} MB`;
}
