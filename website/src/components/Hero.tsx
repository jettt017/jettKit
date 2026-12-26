import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type CSSProperties,
  type PointerEvent as ReactPointerEvent,
} from 'react';
import { TitleInk } from './TitleInk';
import { TOOLS_DEMO } from '../data/content';
import { RELEASE_METADATA } from '../data/release';
import { usePrefersReducedMotion } from '../hooks/useMotion';

interface HeroProps {
  onOpenRelease: () => void;
  onSelectStudio: (index: number) => void;
}

const DEFAULT_HINT = 'Choose a glass panel to explore';

const TILE_PALETTES: readonly [string, string][] = [
  ['#ff9572d9', '#ffc7a899'],
  ['#fa7ebacb', '#ffbbceab'],
  ['#be8affed', '#ecbaf9ad'],
  ['#6889ffda', '#99cbffaf'],
  ['#40ead5db', '#58b3ffdb'],
];

export function Hero({ onOpenRelease, onSelectStudio }: HeroProps) {
  const stageRef = useRef<HTMLDivElement>(null);
  const fanRef = useRef<HTMLDivElement>(null);
  const rafRef = useRef<number | null>(null);
  const reducedMotion = usePrefersReducedMotion();
  const [activeHint, setActiveHint] = useState(DEFAULT_HINT);

  useEffect(() => {
    return () => {
      if (rafRef.current !== null) {
        window.cancelAnimationFrame(rafRef.current);
      }
    };
  }, []);

  const handleFanPointerMove = useCallback(
    (event: ReactPointerEvent<HTMLDivElement>) => {
      if (reducedMotion || event.pointerType === 'touch') return;
      const stage = stageRef.current;
      const fan = fanRef.current;
      if (!stage || !fan) return;

      const clientX = event.clientX;
      const clientY = event.clientY;

      if (rafRef.current !== null) {
        window.cancelAnimationFrame(rafRef.current);
      }

      rafRef.current = window.requestAnimationFrame(() => {
        const rect = stage.getBoundingClientRect();
        if (!rect.width || !rect.height) return;
        const x = (clientX - rect.left) / rect.width;
        const y = (clientY - rect.top) / rect.height;
        fan.style.setProperty('--rx', `${((0.5 - y) * 11).toFixed(2)}deg`);
        fan.style.setProperty('--ry', `${((x - 0.5) * 18).toFixed(2)}deg`);
        fan.style.setProperty('--x', `${(x * 100).toFixed(2)}%`);
        fan.style.setProperty('--y', `${(y * 100).toFixed(2)}%`);
        rafRef.current = null;
      });
    },
    [reducedMotion]
  );

  const handleFanPointerLeave = useCallback(() => {
    const fan = fanRef.current;
    if (rafRef.current !== null) {
      window.cancelAnimationFrame(rafRef.current);
      rafRef.current = null;
    }
    if (fan) {
      fan.style.removeProperty('--rx');
      fan.style.removeProperty('--ry');
      fan.style.removeProperty('--x');
      fan.style.removeProperty('--y');
    }
    setActiveHint(DEFAULT_HINT);
  }, []);

  return (
    <section className="hero">
      <div>
        <h1 className="hero-enter" style={{ '--enter-delay': '0ms' } as CSSProperties}>
          <TitleInk kind="wave">One app.</TitleInk>
          <br />
          <em><TitleInk kind="ink">Every tool.</TitleInk></em>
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

      <div ref={stageRef} className="stage">
        <div
          ref={fanRef}
          className="fan"
          onPointerMove={handleFanPointerMove}
          onPointerLeave={handleFanPointerLeave}
          onPointerCancel={handleFanPointerLeave}
        >
          {TOOLS_DEMO.map((tool, index) => {
            const [edge, glow] = TILE_PALETTES[index] ?? TILE_PALETTES[0];
            return (
              <button
                key={tool.id}
                type="button"
                className="tile"
                aria-label={`Explore ${tool.name}`}
                style={
                  {
                    '--k': index - 2,
                    '--edge': edge,
                    '--glow': glow,
                  } as CSSProperties
                }
                onPointerEnter={() => setActiveHint(tool.name)}
                onFocus={() => setActiveHint(tool.name)}
                onPointerLeave={() => setActiveHint(DEFAULT_HINT)}
                onBlur={() => setActiveHint(DEFAULT_HINT)}
                onClick={() => onSelectStudio(index)}
              >
                <img src={tool.icon} alt="" />
              </button>
            );
          })}
        </div>
        <span id="hint" aria-live="polite">
          {activeHint}
        </span>
      </div>
    </section>
  );
}
