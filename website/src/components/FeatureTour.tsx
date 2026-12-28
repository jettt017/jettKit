import { useEffect, useRef, useState } from 'react';
import { TOOLS_DEMO } from '../data/content';
import { usePrefersReducedMotion } from '../hooks/useMotion';
import './tour.css';

const slides = ['downloader', 'video', 'audio', 'image', 'pdf'].map((id) =>
  TOOLS_DEMO.find((tool) => tool.id === id)!
);
const duration = 4000;

export default function FeatureTour({ onClose }: { onClose: () => void }) {
  const ref = useRef<HTMLDialogElement>(null);
  const progress = useRef<HTMLProgressElement>(null);
  const elapsed = useRef(0);
  const reduced = usePrefersReducedMotion();
  const [playing, setPlaying] = useState(!reduced);
  const [index, setIndex] = useState(0);
  const [closing, setClosing] = useState(false);
  const slide = slides[index];

  useEffect(() => {
    const dialog = ref.current!;
    dialog.showModal();
    return () => dialog.close();
  }, []);

  useEffect(() => {
    if (!closing) return;
    const timer = window.setTimeout(
      () => {
        ref.current?.close();
        onClose();
      },
      reduced ? 0 : 180
    );
    return () => clearTimeout(timer);
  }, [closing, onClose, reduced]);

  function move(step: number) {
    elapsed.current = 0;
    setIndex((i) => (i + step + slides.length) % slides.length);
  }

  function toggle() {
    if (elapsed.current >= duration) move(1);
    setPlaying((value) => !value);
  }

  useEffect(() => {
    if (reduced) setPlaying(false);
  }, [reduced]);

  useEffect(() => {
    let frame = 0;
    let last = performance.now();
    const tick = (now: number) => {
      if (playing && !closing && !document.hidden) {
        elapsed.current += Math.max(0, now - last);
        last = now;
        if (elapsed.current >= duration) {
          if (index < slides.length - 1) return move(1);
          setPlaying(false);
        } else frame = requestAnimationFrame(tick);
      }
      progress.current!.value = index + Math.min(1, elapsed.current / duration);
    };
    const sync = () => {
      cancelAnimationFrame(frame);
      last = performance.now();
      tick(last);
    };
    document.addEventListener('visibilitychange', sync);
    sync();
    return () => {
      cancelAnimationFrame(frame);
      document.removeEventListener('visibilitychange', sync);
    };
  }, [playing, index, closing]);

  return (
    <dialog
      ref={ref}
      className={closing ? 'tour closing' : 'tour'}
      aria-labelledby="tour-title"
      onCancel={(event) => {
        event.preventDefault();
        setClosing(true);
      }}
      onKeyDown={(event) => {
        if (event.key === 'ArrowLeft') move(-1);
        if (event.key === 'ArrowRight') move(1);
        if (event.key === 'Tab') {
          const buttons = event.currentTarget.querySelectorAll('button');
          const first = buttons[0],
            last = buttons[buttons.length - 1];
          if (event.target === (event.shiftKey ? first : last)) {
            event.preventDefault();
            (event.shiftKey ? last : first).focus();
          }
        }
      }}
    >
      <div className="tour-row">
        <span id="tour-title">Animated feature tour</span>
        <button aria-label="Close tour" onClick={() => setClosing(true)}>
          ×
        </button>
      </div>
      <div className="tour-slide" key={slide.id} aria-live="polite">
        <div>
          <h2>{slide.name}</h2>
          <p>{slide.description}</p>
        </div>
        <img
          src={slide.illustration}
          alt=""
          style={{
            background:
              'radial-gradient(closest-side,' + slide.tint + ',transparent)',
          }}
        />
      </div>
      <progress ref={progress} aria-label="Tour progress" max={slides.length} />
      <div className="tour-row">
        <span>
          {index + 1} / {slides.length}
        </span>
        <button aria-label="Previous" onClick={() => move(-1)}>
          ←
        </button>
        <button aria-label={playing ? 'Pause' : 'Play'} onClick={toggle}>
          <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
            <path
              d={playing ? 'M3 2h4v12H3zM9 2h4v12H9z' : 'M3 1 15 8 3 15Z'}
            />
          </svg>
        </button>
        <button aria-label="Next" onClick={() => move(1)}>
          →
        </button>
      </div>
    </dialog>
  );
}
