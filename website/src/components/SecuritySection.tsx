import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type PointerEvent as ReactPointerEvent,
} from 'react';
import { RELEASE_METADATA } from '../data/release';
import { TitleInk } from './TitleInk';
import { VerifyDownloadDialog } from './VerifyDownloadDialog';
import { GlassObject3D } from './three/GlassObject3D';
import { usePrefersReducedMotion } from '../hooks/useMotion';
import { useMagnetic, useSectionReveal } from '../motion';
import { getSigningStatusLabel } from '../utils/checksumVerifier';

const FINE_MOTION_QUERY =
  '(hover: hover) and (pointer: fine) and (prefers-reduced-motion: no-preference)';
const MAX_TILT_DEG = 4;
const REPO_SOURCE_URL = 'https://github.com/jettt017/jettKit';

export function SecuritySection() {
  const sectionRef = useRef<HTMLElement>(null);
  const reducedMotion = usePrefersReducedMotion();
  const visualRef = useRef<HTMLDivElement>(null);
  const tiltRef = useRef<HTMLDivElement>(null);
  const frameRef = useRef<number | null>(null);
  const verifyButtonRef = useRef<HTMLButtonElement>(null);

  const [verifyOpen, setVerifyOpen] = useState(false);
  const [inViewport, setInViewport] = useState(false);
  const [shieldPulse, setShieldPulse] = useState(0);

  const signingStatus = getSigningStatusLabel(RELEASE_METADATA);

  useSectionReveal(sectionRef);
  useMagnetic(verifyButtonRef, 0.16);

  useEffect(() => {
    if (reducedMotion) {
      setInViewport(false);
      return;
    }

    const node = visualRef.current;
    if (!node || typeof IntersectionObserver === 'undefined') {
      setInViewport(false);
      return;
    }

    const observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          setInViewport(entry.isIntersecting);
        }
      },
      { threshold: 0.05 }
    );

    observer.observe(node);
    return () => observer.disconnect();
  }, [reducedMotion]);

  useEffect(() => {
    return () => {
      if (frameRef.current !== null) {
        window.cancelAnimationFrame(frameRef.current);
      }
    };
  }, []);

  const handlePointerMove = useCallback(
    (event: ReactPointerEvent<HTMLDivElement>) => {
      if (reducedMotion || event.pointerType === 'touch') return;
      if (
        typeof window === 'undefined' ||
        typeof window.matchMedia !== 'function' ||
        !window.matchMedia(FINE_MOTION_QUERY).matches
      ) {
        return;
      }

      const el = tiltRef.current;
      if (!el) return;

      const clientX = event.clientX;
      const clientY = event.clientY;

      if (frameRef.current !== null) {
        window.cancelAnimationFrame(frameRef.current);
      }

      frameRef.current = window.requestAnimationFrame(() => {
        const box = el.getBoundingClientRect();
        if (!box.width || !box.height) return;

        const nx = Math.max(
          -1,
          Math.min(1, ((clientX - box.left) / box.width) * 2 - 1)
        );
        const ny = Math.max(
          -1,
          Math.min(1, ((clientY - box.top) / box.height) * 2 - 1)
        );

        const rx = (-ny * MAX_TILT_DEG).toFixed(2);
        const ry = (nx * MAX_TILT_DEG).toFixed(2);
        const sheenX = (((nx + 1) / 2) * 100).toFixed(1);
        const sheenY = (((ny + 1) / 2) * 100).toFixed(1);

        el.style.setProperty('--shield-rx', `${rx}deg`);
        el.style.setProperty('--shield-ry', `${ry}deg`);
        el.style.setProperty('--sheen-x', `${sheenX}%`);
        el.style.setProperty('--sheen-y', `${sheenY}%`);
      });
    },
    [reducedMotion]
  );

  const handlePointerReset = useCallback(() => {
    if (frameRef.current !== null) {
      window.cancelAnimationFrame(frameRef.current);
      frameRef.current = null;
    }
    const el = tiltRef.current;
    if (!el) return;
    el.style.removeProperty('--shield-rx');
    el.style.removeProperty('--shield-ry');
    el.style.removeProperty('--sheen-x');
    el.style.removeProperty('--sheen-y');
  }, []);

  return (
    <section ref={sectionRef} className="security" id="security">
      <div className="security-copy">
        <h2 className="security-heading">
          <span className="reveal-mask">
            <span className="reveal-line" data-reveal-mask="">
              <TitleInk kind="weight">Security you can</TitleInk>
            </span>
          </span>
          <span className="reveal-mask">
            <span className="reveal-line" data-reveal-mask="">
              <em>
                <TitleInk kind="ink">verify.</TitleInk>
              </em>
            </span>
          </span>
        </h2>

        <p className="security-desc" data-reveal-item="">
          Check that your installer matches the official JettKit release. Your
          file stays on your device.
        </p>

        <div className="security-actions" data-reveal-item="">
          <button
            ref={verifyButtonRef}
            type="button"
            className="pill security-verify-btn"
            onPointerEnter={() => setShieldPulse((n) => n + 1)}
            onClick={() => {
              setShieldPulse((n) => n + 1);
              setVerifyOpen(true);
            }}
          >
            <svg
              className="security-btn-icon"
              viewBox="0 0 24 24"
              width="18"
              height="18"
              aria-hidden="true"
            >
              <path
                d="M14 2H7a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V7l-5-5Z"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.8"
                strokeLinecap="round"
                strokeLinejoin="round"
              />
              <path
                d="M14 2v5h5M9.5 14.5l1.8 1.8 3.4-3.6"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.8"
                strokeLinecap="round"
                strokeLinejoin="round"
              />
            </svg>
            Verify download
          </button>

          <a
            href={REPO_SOURCE_URL}
            target="_blank"
            rel="noopener noreferrer"
            className="security-source-link inline-arrow-link"
          >
            View source <span className="arrow-glyph" aria-hidden="true">↗</span>
          </a>
        </div>

        <p className="security-meta" data-reveal-item="">
          {RELEASE_METADATA.versionTag} · {signingStatus}
        </p>
      </div>

      <div ref={visualRef} className="security-visual" data-reveal-item="">
        <GlassObject3D model="shield" pulseSignal={shieldPulse}>
          <div
            className={`security-shield-float${inViewport && !reducedMotion ? ' is-floating' : ''}`}
          >
            <div
              ref={tiltRef}
              className="security-shield-tilt"
              onPointerMove={handlePointerMove}
              onPointerLeave={handlePointerReset}
              onPointerCancel={handlePointerReset}
            >
              <img
                className="security-shield-img"
                src="assets/illustrations/shield.webp"
                alt=""
                width={1254}
                height={1254}
                loading="lazy"
                decoding="async"
              />
              <span
                className="security-shield-sheen"
                aria-hidden="true"
                style={{
                  maskImage: 'url(assets/illustrations/shield.webp)',
                  WebkitMaskImage: 'url(assets/illustrations/shield.webp)',
                }}
              />
            </div>
          </div>
        </GlassObject3D>
      </div>

      <VerifyDownloadDialog
        open={verifyOpen}
        onClose={() => setVerifyOpen(false)}
        returnFocusRef={verifyButtonRef}
      />
    </section>
  );
}
