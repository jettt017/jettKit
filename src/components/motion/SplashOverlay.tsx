import { useEffect, useRef } from "react";
import { JettKitRevealLogo } from "./JettKitRevealLogo";

export interface SplashOverlayProps {
  /** First launch goes to Onboarding Welcome; return visits go to Home faster. */
  isFirstLaunch: boolean;
  /** True once preferences and adapter are ready. */
  isAppReady: boolean;
  /** Target brand element selector to hand off to ("onboarding" | "sidebar"). */
  targetBrand: "onboarding" | "sidebar";
  reducedMotion: boolean;
  reducedTransparency: boolean;
  onComplete: () => void;
}

/**
 * Single-layer in-window splash screen with:
 * 1) Geometric 3-plane logo reveal (0–680 ms)
 * 2) Logo shift + masked "JettKit" wordmark reveal (510–1200 ms)
 * 3) Serif italic tagline "One app. Every tool." (1120–1500 ms)
 * 4) Shared-element FLIP handoff to the actual target brand in Welcome or Sidebar
 *
 * Return visits shorten idle time (~0.9s total) once app is ready so startup is never artificially blocked.
 */
export function SplashOverlay({
  isFirstLaunch,
  isAppReady,
  targetBrand,
  reducedMotion,
  reducedTransparency,
  onComplete,
}: SplashOverlayProps) {
  const overlayRef = useRef<HTMLDivElement | null>(null);
  const lockRef = useRef<HTMLDivElement | null>(null);
  const markRef = useRef<HTMLSpanElement | null>(null);
  const wordRef = useRef<HTMLSpanElement | null>(null);
  const tagRef = useRef<HTMLParagraphElement | null>(null);
  const auraRef = useRef<HTMLDivElement | null>(null);
  const finishedRef = useRef(false);
  const readyRef = useRef(isAppReady);
  const onCompleteRef = useRef(onComplete);
  const initialConfigRef = useRef({
    isFirstLaunch,
    targetBrand,
    reducedMotion,
  });

  useEffect(() => {
    readyRef.current = isAppReady;
  }, [isAppReady]);

  useEffect(() => {
    onCompleteRef.current = onComplete;
  }, [onComplete]);

  useEffect(() => {
    const {
      isFirstLaunch: launchFirst,
      targetBrand: brandTarget,
      reducedMotion: motionReduced,
    } = initialConfigRef.current;
    let active = true;
    const timers: number[] = [];
    const animations: Animation[] = [];
    let hiddenTargetEl: HTMLElement | null = null;

    const restoreTarget = () => {
      if (hiddenTargetEl) {
        hiddenTargetEl.style.visibility = "";
        hiddenTargetEl = null;
      }
    };

    const finish = () => {
      if (finishedRef.current) return;
      finishedRef.current = true;
      restoreTarget();
      if (active) onCompleteRef.current();
    };

    const schedule = (ms: number, fn: () => void) => {
      const id = window.setTimeout(fn, ms);
      timers.push(id);
      return id;
    };

    const runAnim = (
      el: HTMLElement | null,
      keyframes: Keyframe[],
      options: KeyframeAnimationOptions
    ) => {
      if (!el || typeof el.animate !== "function") return null;
      const anim = el.animate(keyframes, { fill: "both", ...options });
      animations.push(anim);
      return anim;
    };

    // Reduced motion: brief non-spatial fade without blocking
    if (motionReduced) {
      schedule(140, () => {
        if (!active) return;
        const overlay = overlayRef.current;
        if (overlay) {
          runAnim(overlay, [{ opacity: 1 }, { opacity: 0 }], {
            duration: 140,
            easing: "ease-out",
          });
        }
        schedule(150, finish);
      });

      return () => {
        active = false;
        timers.forEach((t) => window.clearTimeout(t));
        animations.forEach((a) => a.cancel());
        restoreTarget();
      };
    }

    // Cancel handoff safely on window resize so no stale overlay remains
    const onResize = () => {
      if (!active || finishedRef.current) return;
      const overlay = overlayRef.current;
      restoreTarget();
      if (overlay) {
        runAnim(overlay, [{ opacity: 1 }, { opacity: 0 }], {
          duration: 160,
          easing: "ease-out",
        });
      }
      schedule(170, finish);
    };
    window.addEventListener("resize", onResize);

    // Return visits use a brisker speed scale (target ~0.95s–1.15s)
    const scale = launchFirst ? 1 : 0.62;
    const lock = lockRef.current;
    const mark = markRef.current;
    const word = wordRef.current;
    const tag = tagRef.current;
    const aura = auraRef.current;

    if (lock && mark && word) {
      const lockRect = lock.getBoundingClientRect();
      const markRect = mark.getBoundingClientRect();
      const dx = Math.max(0, (lockRect.width - markRect.width) / 2);

      // Phase 2: Shift symbol left & reveal wordmark from overflow mask
      runAnim(
        mark,
        [
          { transform: `translate3d(${dx}px, 0, 0)` },
          { transform: "translate3d(0, 0, 0)" },
        ],
        {
          duration: Math.round(500 * scale),
          delay: Math.round(510 * scale),
          easing: "cubic-bezier(.2,.8,.2,1)",
        }
      );

      runAnim(
        word,
        [
          { transform: "translate3d(-105%, 0, 0)" },
          { transform: "translate3d(0, 0, 0)" },
        ],
        {
          duration: Math.round(510 * scale),
          delay: Math.round(690 * scale),
          easing: "cubic-bezier(.2,.8,.2,1)",
        }
      );
    }

    // Phase 3: Tagline reveal
    if (tag) {
      runAnim(
        tag,
        [
          { opacity: 0, transform: "translate3d(0, 12px, 0)" },
          { opacity: 1, transform: "translate3d(0, 0, 0)" },
        ],
        {
          duration: Math.round(380 * scale),
          delay: Math.round(1120 * scale),
          easing: "cubic-bezier(.2,.8,.2,1)",
        }
      );
    }

    // Phase 4: Shared-element handoff to target brand
    const handoffAt = launchFirst ? 1650 : 920;

    const performHandoff = () => {
      if (!active || finishedRef.current) return;
      const overlay = overlayRef.current;
      const lockEl = lockRef.current;
      const dest = document.querySelector<HTMLElement>(
        `[data-brand-target="${brandTarget}"]`
      );

      const fadeFallback = () => {
        if (overlay) {
          runAnim(overlay, [{ opacity: 1 }, { opacity: 0 }], {
            duration: 200,
            easing: "cubic-bezier(.2,.8,.2,1)",
          });
        }
        schedule(210, finish);
      };

      if (!lockEl || !dest || !overlay) {
        fadeFallback();
        return;
      }

      const destRect = dest.getBoundingClientRect();
      const srcRect = lockEl.getBoundingClientRect();

      // If target is hidden, collapsed, or zero-sized, use safe fade
      if (
        destRect.width < 24 ||
        destRect.height < 16 ||
        srcRect.width < 24
      ) {
        fadeFallback();
        return;
      }

      hiddenTargetEl = dest;
      dest.style.visibility = "hidden";

      const dx = destRect.left - srcRect.left;
      const dy = destRect.top - srcRect.top;
      const scaleRatio = destRect.width / srcRect.width;

      lockEl.style.transformOrigin = "0 0";
      runAnim(
        lockEl,
        [
          { transform: "translate3d(0, 0, 0) scale(1)" },
          { transform: `translate3d(${dx}px, ${dy}px, 0) scale(${scaleRatio})` },
        ],
        {
          duration: 500,
          easing: "cubic-bezier(.6,0,.2,1)",
        }
      );

      if (aura) {
        runAnim(aura, [{ opacity: 1 }, { opacity: 0 }], {
          duration: 180,
          easing: "ease-out",
        });
      }
      if (tag) {
        runAnim(tag, [{ opacity: 1 }, { opacity: 0 }], {
          duration: 180,
          easing: "ease-out",
        });
      }

      // Fade the splash backdrop slightly behind the moving logo so destination shines through
      runAnim(
        overlay,
        [{ backgroundColor: "var(--bg-canvas)" }, { backgroundColor: "transparent" }],
        {
          duration: 320,
          delay: 120,
          easing: "cubic-bezier(.2,.8,.2,1)",
        }
      );

      schedule(510, finish);
    };

    schedule(handoffAt, () => {
      if (readyRef.current) {
        performHandoff();
      } else {
        // Poll briefly while native backend initializes, with a safe 4s fallback cap
        const waitStart = Date.now();
        const MAX_READY_WAIT_MS = 4000;
        const waitCheck = () => {
          if (!active || finishedRef.current) return;
          if (readyRef.current || Date.now() - waitStart >= MAX_READY_WAIT_MS) {
            performHandoff();
          } else {
            schedule(60, waitCheck);
          }
        };
        waitCheck();
      }
    });

    return () => {
      active = false;
      window.removeEventListener("resize", onResize);
      timers.forEach((t) => window.clearTimeout(t));
      animations.forEach((a) => a.cancel());
      restoreTarget();
    };
  }, []);

  return (
    <div
      ref={overlayRef}
      role="status"
      aria-live="polite"
      aria-label="Launching JettKit"
      className="fixed inset-0 z-50 flex flex-col items-center justify-center overflow-hidden bg-[var(--bg-canvas)] text-[var(--text-primary)] select-none"
    >
      {!reducedTransparency && !reducedMotion && (
        <div ref={auraRef} className="jk-motion-aura" aria-hidden="true" />
      )}

      <div className="relative z-10 flex flex-col items-center">
        <div
          ref={lockRef}
          className="flex items-center gap-[0.28em] text-[clamp(44px,6.2vw,76px)] leading-[1.15] font-bold tracking-[-0.06em]"
        >
          <span
            ref={markRef}
            className="inline-flex h-[1.08em] w-[0.98em] shrink-0 items-center justify-center"
          >
            <JettKitRevealLogo
              animated={!reducedMotion}
              durationMs={isFirstLaunch ? 550 : 340}
              className="h-full w-full"
            />
          </span>
          <span className="inline-block overflow-hidden pr-[0.08em]">
            <span ref={wordRef} className="inline-block font-bold">
              JettKit
            </span>
          </span>
        </div>

        <p
          ref={tagRef}
          className="font-onboarding-serif mt-3 text-[clamp(20px,2.4vw,30px)] tracking-[-0.02em] text-[var(--text-secondary)]"
          style={{ opacity: reducedMotion ? 1 : 0 }}
        >
          One app. Every tool.
        </p>
      </div>
    </div>
  );
}
