import { useCallback, useEffect, useRef, type CSSProperties } from 'react';
import { RELEASE_METADATA } from '../data/release';
import { usePrefersReducedMotion } from '../hooks/useMotion';

interface HeroProps {
  onOpenRelease: () => void;
}

export function Hero({ onOpenRelease }: HeroProps) {
  const heroRef = useRef<HTMLElement>(null);
  const artRef = useRef<HTMLImageElement>(null);
  const rafRef = useRef<number | null>(null);
  const reducedMotion = usePrefersReducedMotion();

  useEffect(() => {
    return () => {
      if (rafRef.current !== null) {
        window.cancelAnimationFrame(rafRef.current);
      }
    };
  }, []);

  const handleMouseMove = useCallback(
    (event: React.MouseEvent<HTMLElement>) => {
      if (reducedMotion) return;
      if (
        typeof window !== 'undefined' &&
        !window.matchMedia('(pointer: fine)').matches
      ) {
        return;
      }

      const section = heroRef.current;
      const art = artRef.current;
      if (!section || !art) return;

      const rect = section.getBoundingClientRect();
      const normX = ((event.clientX - rect.left) / rect.width - 0.5) * 2;
      const normY = ((event.clientY - rect.top) / rect.height - 0.5) * 2;

      const tx = Math.max(-1, Math.min(1, normX)) * 12;
      const ty = Math.max(-1, Math.min(1, normY)) * 8;

      if (rafRef.current !== null) {
        window.cancelAnimationFrame(rafRef.current);
      }

      rafRef.current = window.requestAnimationFrame(() => {
        art.style.setProperty('--px', `${tx.toFixed(2)}px`);
        art.style.setProperty('--py', `${ty.toFixed(2)}px`);
      });
    },
    [reducedMotion]
  );

  const handleMouseLeave = useCallback(() => {
    const art = artRef.current;
    if (!art) return;
    if (rafRef.current !== null) {
      window.cancelAnimationFrame(rafRef.current);
    }
    art.style.setProperty('--px', '0px');
    art.style.setProperty('--py', '0px');
  }, []);

  return (
    <section
      ref={heroRef}
      className="hero"
      onMouseMove={handleMouseMove}
      onMouseLeave={handleMouseLeave}
    >
      <div>
        <h1 className="hero-enter" style={{ '--enter-delay': '0ms' } as CSSProperties}>
          One app.
          <br />
          <em>Every tool.</em>
        </h1>
        <p className="hero-enter" style={{ '--enter-delay': '85ms' } as CSSProperties}>
          Download videos, compress images, edit audio, and organize PDFs right
          on your Windows PC.
        </p>
        <div
          className="cta hero-enter"
          style={{ '--enter-delay': '160ms' } as CSSProperties}
        >
          <a
            className="pill"
            href={RELEASE_METADATA.downloadUrl}
            download={RELEASE_METADATA.installerFileName}
          >
            <img width={16} src="assets/icons/windows.svg" alt="" />
            Download for Windows
          </a>
          <button type="button" className="release" onClick={onOpenRelease}>
            SHA-256 &amp; SmartScreen info
          </button>
        </div>
        <div
          className="meta hero-enter"
          style={{ '--enter-delay': '230ms' } as CSSProperties}
        >
          {RELEASE_METADATA.versionTag} &nbsp;&middot;&nbsp;{' '}
          {RELEASE_METADATA.channel} &nbsp;&middot;&nbsp;{' '}
          {RELEASE_METADATA.installerSizeMiB}
        </div>
      </div>
      <div
        className="hero-art-wrap hero-enter"
        style={{ '--enter-delay': '120ms' } as CSSProperties}
      >
        <img
          ref={artRef}
          className="hero-art"
          src="assets/illustrations/01-welcome.webp"
          alt="Seven translucent glass panels in coral, lavender and cyan"
        />
      </div>
    </section>
  );
}
