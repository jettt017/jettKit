import { useEffect, useRef } from "react";
import { JettKitRevealLogo } from "./JettKitRevealLogo";

export interface OnboardingCompleteOverlayProps {
  reducedMotion: boolean;
  reducedTransparency: boolean;
  onComplete: () => void;
}

/**
 * Onboarding completion overlay (0–1600 ms):
 * Displays JettKit logo + "You're all set." then performs a shared-element
 * handoff to the Home sidebar brand lockup.
 */
export function OnboardingCompleteOverlay({
  reducedMotion,
  reducedTransparency,
  onComplete,
}: OnboardingCompleteOverlayProps) {
  const overlayRef = useRef<HTMLDivElement | null>(null);
  const lockRef = useRef<HTMLDivElement | null>(null);
  const tagRef = useRef<HTMLParagraphElement | null>(null);
  const auraRef = useRef<HTMLDivElement | null>(null);
  const finishedRef = useRef(false);
  const onCompleteRef = useRef(onComplete);
  const initialReducedMotionRef = useRef(reducedMotion);

  useEffect(() => {
    onCompleteRef.current = onComplete;
  }, [onComplete]);

  useEffect(() => {
    const motionReduced = initialReducedMotionRef.current;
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

    if (motionReduced) {
      schedule(180, () => {
        if (!active) return;
        if (overlayRef.current) {
          runAnim(overlayRef.current, [{ opacity: 1 }, { opacity: 0 }], {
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

    const onResize = () => {
      if (!active || finishedRef.current) return;
      restoreTarget();
      if (overlayRef.current) {
        runAnim(overlayRef.current, [{ opacity: 1 }, { opacity: 0 }], {
          duration: 150,
          easing: "ease-out",
        });
      }
      schedule(160, finish);
    };
    window.addEventListener("resize", onResize);

    const lock = lockRef.current;
    const tag = tagRef.current;
    const aura = auraRef.current;

    if (lock) {
      runAnim(
        lock,
        [
          { opacity: 0, transform: "translate3d(0, 12px, 0)" },
          { opacity: 1, transform: "translate3d(0, 0, 0)" },
        ],
        { duration: 310, easing: "cubic-bezier(.2,.8,.2,1)" }
      );
    }

    if (tag) {
      runAnim(
        tag,
        [
          { opacity: 0, transform: "translate3d(0, 12px, 0)" },
          { opacity: 1, transform: "translate3d(0, 0, 0)" },
        ],
        { duration: 380, delay: 210, easing: "cubic-bezier(.2,.8,.2,1)" }
      );
    }

    schedule(920, () => {
      if (!active || finishedRef.current) return;
      const overlay = overlayRef.current;
      const lockEl = lockRef.current;
      const dest = document.querySelector<HTMLElement>(
        '[data-brand-target="sidebar"]'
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

      if (destRect.width < 24 || destRect.height < 16 || srcRect.width < 24) {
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
        { duration: 520, easing: "cubic-bezier(.6,0,.2,1)" }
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

      runAnim(
        overlay,
        [{ backgroundColor: "var(--bg-canvas)" }, { backgroundColor: "transparent" }],
        { duration: 300, delay: 120, easing: "cubic-bezier(.2,.8,.2,1)" }
      );

      schedule(530, finish);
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
      aria-label="Onboarding complete"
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
          <span className="inline-flex h-[1.08em] w-[0.98em] shrink-0 items-center justify-center">
            <JettKitRevealLogo className="h-full w-full" />
          </span>
          <span className="font-bold">JettKit</span>
        </div>

        <p
          ref={tagRef}
          className="font-onboarding-serif mt-3 text-[clamp(20px,2.4vw,30px)] tracking-[-0.02em] text-[var(--text-secondary)]"
          style={{ opacity: reducedMotion ? 1 : 0 }}
        >
          You&apos;re all set.
        </p>
      </div>
    </div>
  );
}
