import { getJettKitService } from "./index";
import { resolveMediaUrl } from "./mediaUrl";
import type {
  ThumbnailCacheStats,
  ThumbnailKind,
  ThumbnailResult,
} from "./types";

export interface ResolvedMediaThumbnail {
  status: "ready" | "fallback";
  src: string | null;
  thumbnailPath: string | null;
  width?: number;
  height?: number;
  cacheHit: boolean;
  fallbackReason?: string;
}

const frontendMemo = new Map<string, ResolvedMediaThumbnail>();
const inFlightRequests = new Map<string, Promise<ResolvedMediaThumbnail>>();
const MAX_FRONTEND_MEMO_ENTRIES = 160;

function makeMemoKey(
  sourcePath: string,
  kind: ThumbnailKind,
  maxWidth: number,
  maxHeight: number
): string {
  return `${sourcePath}|${kind}|${maxWidth}x${maxHeight}`;
}

function rememberThumbnail(key: string, value: ResolvedMediaThumbnail) {
  if (frontendMemo.has(key)) {
    frontendMemo.delete(key);
  }
  frontendMemo.set(key, value);
  if (frontendMemo.size > MAX_FRONTEND_MEMO_ENTRIES) {
    const oldestKey = frontendMemo.keys().next().value;
    if (oldestKey) frontendMemo.delete(oldestKey);
  }
}

/**
 * Shared frontend thumbnail service backed by Rust's `ThumbnailService`.
 * Provides request deduplication, bounded memory memoization, cancellation,
 * and automatic `convertFileSrc` resolution for native per-file `assetProtocol`.
 */
export const thumbnailService = {
  async getLocalThumbnail(
    sourcePath: string,
    options?: {
      kind?: ThumbnailKind;
      maxWidth?: number;
      maxHeight?: number;
      requestId?: string;
    }
  ): Promise<ResolvedMediaThumbnail> {
    const trimmed = sourcePath.trim();
    if (!trimmed) {
      return {
        status: "fallback",
        src: null,
        thumbnailPath: null,
        cacheHit: false,
        fallbackReason: "empty_path",
      };
    }

    const service = getJettKitService();
    if (service.mode !== "native" || !service.getMediaThumbnail) {
      return {
        status: "fallback",
        src: null,
        thumbnailPath: null,
        cacheHit: false,
        fallbackReason: "demo_mode",
      };
    }

    const kind = options?.kind ?? "auto";
    const maxWidth = options?.maxWidth ?? 320;
    const maxHeight = options?.maxHeight ?? 180;
    const memoKey = makeMemoKey(trimmed, kind, maxWidth, maxHeight);

    const cached = frontendMemo.get(memoKey);
    if (cached) {
      return { ...cached, cacheHit: true };
    }

    const existing = inFlightRequests.get(memoKey);
    if (existing) {
      return existing;
    }

    const promise = service
      .getMediaThumbnail({
        sourcePath: trimmed,
        kind,
        maxWidth,
        maxHeight,
        requestId: options?.requestId,
      })
      .then((res: ThumbnailResult): ResolvedMediaThumbnail => {
        const src =
          res.status === "ready" && res.thumbnailPath
            ? resolveMediaUrl(res.thumbnailPath)
            : null;
        const resolved: ResolvedMediaThumbnail = {
          status: src ? "ready" : "fallback",
          src,
          thumbnailPath: res.thumbnailPath ?? null,
          width: res.width,
          height: res.height,
          cacheHit: res.cacheHit,
          fallbackReason: res.fallbackReason,
        };
        rememberThumbnail(memoKey, resolved);
        return resolved;
      })
      .catch(
        (err): ResolvedMediaThumbnail => ({
          status: "fallback",
          src: null,
          thumbnailPath: null,
          cacheHit: false,
          fallbackReason: err instanceof Error ? err.message : String(err),
        })
      )
      .finally(() => {
        inFlightRequests.delete(memoKey);
      });

    inFlightRequests.set(memoKey, promise);
    return promise;
  },

  async cancelRequest(requestId: string): Promise<void> {
    const service = getJettKitService();
    if (service.mode === "native" && service.cancelThumbnailRequest) {
      await service.cancelThumbnailRequest(requestId).catch(() => {});
    }
  },

  async getCacheStats(): Promise<ThumbnailCacheStats | null> {
    const service = getJettKitService();
    if (service.mode !== "native" || !service.getThumbnailCacheStats) {
      return null;
    }
    return service.getThumbnailCacheStats();
  },

  async clearCache(): Promise<ThumbnailCacheStats | null> {
    frontendMemo.clear();
    const service = getJettKitService();
    if (service.mode !== "native" || !service.clearThumbnailCache) {
      return null;
    }
    return service.clearThumbnailCache();
  },

  invalidateFrontendMemo(sourcePath?: string) {
    if (!sourcePath) {
      frontendMemo.clear();
      return;
    }
    const prefix = `${sourcePath.trim()}|`;
    for (const key of frontendMemo.keys()) {
      if (key.startsWith(prefix)) {
        frontendMemo.delete(key);
      }
    }
  },
};
