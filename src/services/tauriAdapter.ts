import { demoAdapter } from "./demoAdapter";
import type { JettKitService } from "./types";

/**
 * Phase 2 stub for Tauri v2 IPC adapter.
 * When running inside Tauri desktop after MSVC + Rust IPC commands are implemented,
 * each method will invoke Rust commands via `@tauri-apps/api/core`.
 */
export const tauriAdapter: JettKitService = {
  ...demoAdapter,
  mode: "native",
};
