export const MOTION_TIMING = {
  entranceFast: 0.62,
  entranceBase: 0.78,
  entranceSlow: 0.88,
  staggerBase: 0.08,
  hoverFast: 0.2,
  hoverBase: 0.28,
  hoverSlow: 0.34,
  easeOut: 'power3.out',
  easeInOut: 'power3.inOut',
  easeSoft: 'power2.out',
} as const;

export const FINE_POINTER_QUERY =
  '(hover: hover) and (pointer: fine) and (prefers-reduced-motion: no-preference)';

export function isReducedMotion(): boolean {
  if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') {
    return false;
  }
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

export function isFinePointerAllowed(): boolean {
  if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') {
    return false;
  }
  return window.matchMedia(FINE_POINTER_QUERY).matches;
}

export function isSaveDataEnabled(): boolean {
  if (typeof navigator === 'undefined') return false;
  const conn = (navigator as Navigator & { connection?: { saveData?: boolean } })
    .connection;
  return Boolean(conn?.saveData);
}

export function isFlatModeForced(): boolean {
  if (typeof window === 'undefined') return false;
  return new URLSearchParams(window.location.search).has('flat');
}

let cachedWebGLSupport: boolean | null = null;

export function supportsWebGL(): boolean {
  if (cachedWebGLSupport !== null) return cachedWebGLSupport;
  if (
    typeof document === 'undefined' ||
    (typeof navigator !== 'undefined' && /jsdom/i.test(navigator.userAgent))
  ) {
    cachedWebGLSupport = false;
    return false;
  }
  try {
    const canvas = document.createElement('canvas');
    const gl =
      canvas.getContext('webgl2', { powerPreference: 'low-power' }) ??
      canvas.getContext('webgl', { powerPreference: 'low-power' });
    cachedWebGLSupport = Boolean(gl);
    if (gl && 'getExtension' in gl) {
      const loseCtx = gl.getExtension('WEBGL_lose_context');
      loseCtx?.loseContext();
    }
  } catch {
    cachedWebGLSupport = false;
  }
  return cachedWebGLSupport;
}

export function shouldEnable3D(): boolean {
  if (typeof window === 'undefined') return false;
  if (isFlatModeForced() || isReducedMotion() || isSaveDataEnabled()) {
    return false;
  }
  return supportsWebGL();
}
