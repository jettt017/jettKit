import { convertFileSrc } from "@tauri-apps/api/core";
import { isTauriRuntime } from "./index";

/**
 * Resolves a local file path or browser object URL into a playable/displayable
 * URL for <img>, <audio>, and <video> elements.
 *
 * - In Tauri native runtime: converts an absolute filesystem path via
 *   `convertFileSrc` (assetProtocol), falling back to `objectUrl` if provided.
 * - In browser demo mode: returns `objectUrl` (never calls `convertFileSrc` on
 *   synthetic demo paths).
 */
export function resolveMediaUrl(
  nativePath?: string | null,
  objectUrl?: string | null
): string | null {
  if (objectUrl) return objectUrl;
  if (!nativePath || !isTauriRuntime()) return null;

  const trimmed = nativePath.trim();
  if (!trimmed) return null;

  try {
    return convertFileSrc(trimmed);
  } catch {
    return null;
  }
}
