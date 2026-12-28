import type { CSSProperties, PointerEvent } from 'react';
import '../typography.css';

const FINE_MOTION_QUERY =
  '(hover: hover) and (pointer: fine) and (prefers-reduced-motion: no-preference)';

function track(event: PointerEvent<HTMLSpanElement>) {
  if (event.pointerType === 'touch') return;
  if (
    typeof window === 'undefined' ||
    typeof window.matchMedia !== 'function' ||
    !window.matchMedia(FINE_MOTION_QUERY).matches
  ) {
    return;
  }
  const el = event.currentTarget;
  const box = el.getBoundingClientRect();
  if (!box.width) return;
  el.style.setProperty('--x', `${(100 * (event.clientX - box.left)) / box.width}%`);
}

export function TitleInk({
  kind,
  children,
}: {
  kind: 'wave' | 'space' | 'weight' | 'ink' | 'line';
  children: string;
}) {
  return (
    <span
      className={`jk-${kind}`}
      onPointerMove={kind === 'ink' || kind === 'line' ? track : undefined}
    >
      {kind === 'wave'
        ? Array.from(children, (letter, i) => (
            <span key={i} style={{ '--i': i } as CSSProperties}>
              {letter === ' ' ? '\u00a0' : letter}
            </span>
          ))
        : children}
    </span>
  );
}
