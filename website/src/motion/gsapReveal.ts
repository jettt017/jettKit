import { useEffect, type RefObject } from 'react';
import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import {
  isFinePointerAllowed,
  isReducedMotion,
  MOTION_TIMING,
} from './config';

let pluginRegistered = false;

export function ensureGsapPlugins(): void {
  if (pluginRegistered || typeof window === 'undefined') return;
  gsap.registerPlugin(ScrollTrigger);
  pluginRegistered = true;
}

export interface SectionRevealOptions {
  /** Selector for masked heading lines inside container */
  maskSelector?: string;
  /** Selector for general staggered elements inside container */
  itemSelector?: string;
  /** ScrollTrigger start position */
  start?: string;
  /** Animate immediately on mount (e.g. Hero above the fold) */
  immediate?: boolean;
}

/**
 * Progressive-enhancement GSAP ScrollTrigger reveal.
 * Elements remain visible by default in CSS so text is never hidden if JS fails.
 */
export function useSectionReveal(
  containerRef: RefObject<HTMLElement | null>,
  options: SectionRevealOptions = {}
): void {
  const {
    maskSelector = '[data-reveal-mask]',
    itemSelector = '[data-reveal-item]',
    start = 'top 84%',
    immediate = false,
  } = options;

  useEffect(() => {
    const container = containerRef.current;
    if (!container || isReducedMotion()) return;
    if (typeof window === 'undefined' || typeof document === 'undefined') return;

    ensureGsapPlugins();

    const ctx = gsap.context(() => {
      const masks = container.querySelectorAll<HTMLElement>(maskSelector);
      const items = container.querySelectorAll<HTMLElement>(itemSelector);

      if (immediate) {
        const tl = gsap.timeline({ defaults: { ease: MOTION_TIMING.easeOut } });
        if (masks.length > 0) {
          tl.from(masks, {
            yPercent: 105,
            opacity: 0,
            duration: MOTION_TIMING.entranceBase,
            stagger: 0.09,
            clearProps: 'transform,opacity',
          });
        }
        if (items.length > 0) {
          tl.from(
            items,
            {
              y: 20,
              opacity: 0,
              duration: MOTION_TIMING.entranceFast,
              stagger: MOTION_TIMING.staggerBase,
              clearProps: 'transform,opacity',
            },
            masks.length > 0 ? '-=0.42' : 0
          );
        }
        return;
      }

      if (masks.length > 0) {
        gsap.from(masks, {
          yPercent: 105,
          opacity: 0,
          duration: MOTION_TIMING.entranceBase,
          stagger: 0.09,
          ease: MOTION_TIMING.easeOut,
          clearProps: 'transform,opacity',
          scrollTrigger: {
            trigger: container,
            start,
            once: true,
          },
        });
      }

      if (items.length > 0) {
        gsap.from(items, {
          y: 22,
          opacity: 0,
          duration: MOTION_TIMING.entranceFast,
          stagger: MOTION_TIMING.staggerBase,
          ease: MOTION_TIMING.easeOut,
          clearProps: 'transform,opacity',
          scrollTrigger: {
            trigger: container,
            start,
            once: true,
          },
        });
      }
    }, container);

    return () => {
      ctx.revert();
    };
  }, [containerRef, maskSelector, itemSelector, start, immediate]);
}

/**
 * Subtle magnetic pointer attraction for primary CTA buttons.
 * Automatically disabled on touch devices and prefers-reduced-motion.
 */
export function useMagnetic(
  ref: RefObject<HTMLElement | null>,
  strength = 0.18
): void {
  useEffect(() => {
    const el = ref.current;
    if (!el || !isFinePointerAllowed()) return;

    const onPointerMove = (event: PointerEvent) => {
      if (event.pointerType === 'touch') return;
      const rect = el.getBoundingClientRect();
      if (!rect.width || !rect.height) return;
      const dx = (event.clientX - (rect.left + rect.width / 2)) * strength;
      const dy = (event.clientY - (rect.top + rect.height / 2)) * strength;
      const clampedX = Math.max(-7, Math.min(7, dx));
      const clampedY = Math.max(-5, Math.min(5, dy));
      gsap.to(el, {
        x: clampedX,
        y: clampedY,
        duration: MOTION_TIMING.hoverBase,
        ease: MOTION_TIMING.easeSoft,
        overwrite: 'auto',
      });
    };

    const onPointerLeave = () => {
      gsap.to(el, {
        x: 0,
        y: 0,
        duration: MOTION_TIMING.hoverSlow,
        ease: MOTION_TIMING.easeOut,
        overwrite: 'auto',
      });
    };

    el.addEventListener('pointermove', onPointerMove);
    el.addEventListener('pointerleave', onPointerLeave);
    el.addEventListener('pointercancel', onPointerLeave);

    return () => {
      el.removeEventListener('pointermove', onPointerMove);
      el.removeEventListener('pointerleave', onPointerLeave);
      el.removeEventListener('pointercancel', onPointerLeave);
      gsap.killTweensOf(el);
      gsap.set(el, { clearProps: 'x,y' });
    };
  }, [ref, strength]);
}
