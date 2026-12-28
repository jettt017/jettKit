import {
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type CSSProperties,
  type PointerEvent as ReactPointerEvent,
} from 'react';
import { TOOLS_DEMO, type ToolDemoItem } from '../data/content';
import { usePointerTilt } from '../hooks/useMotion';
import { useSectionReveal } from '../motion';
import { TitleInk } from './TitleInk';

const FINE_MOTION_QUERY =
  '(hover: hover) and (pointer: fine) and (prefers-reduced-motion: no-preference)';

function getInitialSliderValue(tool: ToolDemoItem): number {
  if (tool.discreteValues) {
    const idx = tool.discreteValues.indexOf(tool.defaultValue);
    return idx >= 0 ? idx : 0;
  }
  return tool.defaultValue;
}

interface IndicatorRect {
  x: number;
  y: number;
  width: number;
  height: number;
  ready: boolean;
}

interface ToolsDemoProps {
  activeIndex: number;
  onSelectIndex: (index: number) => void;
}

export function ToolsDemo({ activeIndex, onSelectIndex }: ToolsDemoProps) {
  const sectionRef = useRef<HTMLElement>(null);
  const [direction, setDirection] = useState<1 | -1>(1);
  const [isCompact, setIsCompact] = useState(() =>
    typeof window !== 'undefined' && typeof window.matchMedia === 'function'
      ? window.matchMedia('(max-width: 700px)').matches
      : false
  );
  const [sliderValues, setSliderValues] = useState<number[]>(() =>
    TOOLS_DEMO.map(getInitialSliderValue)
  );
  const [valBump, setValBump] = useState(0);
  const choicesRef = useRef<HTMLDivElement>(null);
  const buttonRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const spotFramesRef = useRef<Map<HTMLElement, number>>(new Map());
  const artTiltHandlers = usePointerTilt<HTMLImageElement>();
  const [indicator, setIndicator] = useState<IndicatorRect>({
    x: 0,
    y: 0,
    width: 0,
    height: 0,
    ready: false,
  });

  useSectionReveal(sectionRef);

  useEffect(() => {
    if (typeof window.matchMedia !== 'function') return;
    const mq = window.matchMedia('(max-width: 700px)');
    const handleChange = (event: MediaQueryListEvent) => {
      setIsCompact(event.matches);
    };
    setIsCompact(mq.matches);
    mq.addEventListener('change', handleChange);
    return () => mq.removeEventListener('change', handleChange);
  }, []);

  const updateIndicator = useCallback(() => {
    const activeBtn = buttonRefs.current[activeIndex];
    if (!activeBtn) return;
    setIndicator({
      x: activeBtn.offsetLeft,
      y: activeBtn.offsetTop,
      width: activeBtn.offsetWidth,
      height: activeBtn.offsetHeight,
      ready: true,
    });
  }, [activeIndex]);

  useLayoutEffect(() => {
    updateIndicator();
  }, [updateIndicator, isCompact]);

  useEffect(() => {
    const container = choicesRef.current;
    if (!container || typeof ResizeObserver === 'undefined') return;
    const ro = new ResizeObserver(() => updateIndicator());
    ro.observe(container);
    return () => ro.disconnect();
  }, [updateIndicator]);

  useEffect(() => {
    const frames = spotFramesRef.current;
    return () => {
      frames.forEach((id) => window.cancelAnimationFrame(id));
      frames.clear();
    };
  }, []);

  const handleChoicePointerMove = useCallback(
    (event: ReactPointerEvent<HTMLButtonElement>) => {
      if (event.pointerType === 'touch') return;
      if (
        typeof window.matchMedia !== 'function' ||
        !window.matchMedia(FINE_MOTION_QUERY).matches
      ) {
        return;
      }
      const el = event.currentTarget;
      const clientX = event.clientX;
      const prev = spotFramesRef.current.get(el);
      if (prev !== undefined) {
        window.cancelAnimationFrame(prev);
      }
      const next = window.requestAnimationFrame(() => {
        const box = el.getBoundingClientRect();
        if (!box.width) return;
        const pct = ((clientX - box.left) / box.width) * 100;
        el.style.setProperty('--spot', `${pct.toFixed(2)}%`);
        spotFramesRef.current.delete(el);
      });
      spotFramesRef.current.set(el, next);
    },
    []
  );

  const handleChoicePointerClear = useCallback(
    (event: ReactPointerEvent<HTMLButtonElement>) => {
      const el = event.currentTarget;
      const prev = spotFramesRef.current.get(el);
      if (prev !== undefined) {
        window.cancelAnimationFrame(prev);
        spotFramesRef.current.delete(el);
      }
      el.style.removeProperty('--spot');
    },
    []
  );

  const activeTool = TOOLS_DEMO[activeIndex];
  const rawValue = sliderValues[activeIndex];
  const displayNumber = activeTool.discreteValues
    ? activeTool.discreteValues[rawValue] ?? activeTool.defaultValue
    : rawValue;
  const formattedValue = `${displayNumber}${activeTool.unit}`;

  const handleSelectTool = (nextIndex: number) => {
    if (nextIndex === activeIndex) return;
    setDirection(nextIndex > activeIndex ? 1 : -1);
    onSelectIndex(nextIndex);
  };

  const handleSliderChange = (nextValue: number) => {
    setSliderValues((prev) => {
      const updated = [...prev];
      updated[activeIndex] = nextValue;
      return updated;
    });
    setValBump((count) => count + 1);
  };

  const rangePercent =
    activeTool.max > activeTool.min
      ? ((rawValue - activeTool.min) / (activeTool.max - activeTool.min)) * 100
      : 0;

  const demoNote =
    activeIndex === 0
      ? `Sample WebP · Quality ${displayNumber}% · 1024 × 1024`
      : activeIndex === 1
        ? `60 s sample · ≈ ${((rawValue * 8) / 60).toFixed(2)} Mbps total`
        : activeIndex === 2
          ? `3 min sample · ≈ ${((rawValue * 180) / 8000).toFixed(2)} MB`
          : activeIndex === 3
            ? `A4 page · ${[595, 1240, 2480][rawValue] ?? 1240} × ${[842, 1754, 3508][rawValue] ?? 1754} px`
            : `Sample video · ${[640, 854, 1280, 1920][rawValue] ?? 1280} × ${[360, 480, 720, 1080][rawValue] ?? 720} px`;

  return (
    <section id="tools" ref={sectionRef}>
      <div className="between">
        <h2>
          <span className="reveal-mask">
            <span className="reveal-line" data-reveal-mask="">
              <TitleInk kind="space">Inside</TitleInk>{' '}
              <em>
                <TitleInk kind="ink">JettKit.</TitleInk>
              </em>
            </span>
          </span>
        </h2>
        <span data-reveal-item="">
          Interactive preview &middot; Sample settings
        </span>
      </div>

      <div className="demo" data-reveal-item="">
        <div
          ref={choicesRef}
          className="choices"
          aria-label="Choose a tool"
        >
          <span
            aria-hidden="true"
            className={`choice-indicator${indicator.ready ? ' is-ready' : ''}`}
            style={{
              width: `${indicator.width}px`,
              height: `${indicator.height}px`,
              transform: `translate3d(${indicator.x}px, ${indicator.y}px, 0)`,
            }}
          />
          {TOOLS_DEMO.map((tool, index) => (
            <button
              key={tool.id}
              ref={(el) => {
                buttonRefs.current[index] = el;
              }}
              type="button"
              aria-pressed={index === activeIndex}
              onClick={() => handleSelectTool(index)}
              onPointerMove={handleChoicePointerMove}
              onPointerLeave={handleChoicePointerClear}
              onPointerCancel={handleChoicePointerClear}
            >
              <img alt="" src={tool.icon} />
              {isCompact ? tool.shortName : tool.name}
            </button>
          ))}
        </div>

        <div
          className="panel"
          style={
            {
              '--t': activeTool.tint,
              '--slide-dir': direction,
            } as CSSProperties
          }
        >
          <div
            key={activeTool.id}
            id="info"
            className="panel-info-enter"
            aria-live="polite"
          >
            <h3>{activeTool.title}</h3>
            <p>{activeTool.description}</p>
            <label htmlFor="tool-range">
              {activeTool.controlLabel}
              <strong key={valBump} id="val" className="val-readout">
                {formattedValue}
              </strong>
            </label>
            <input
              id="tool-range"
              type="range"
              min={activeTool.min}
              max={activeTool.max}
              step={activeTool.step ?? 1}
              value={rawValue}
              aria-valuetext={formattedValue}
              style={{ '--range-pct': `${rangePercent}%` } as CSSProperties}
              onChange={(event) =>
                handleSliderChange(Number(event.target.value))
              }
            />
            <small>{demoNote}</small>
          </div>

          <img
            key={`${activeTool.id}-art`}
            alt=""
            id="art"
            className="panel-art-enter studio-opal-art"
            src={activeTool.illustration}
            loading="lazy"
            decoding="async"
            {...artTiltHandlers}
          />
        </div>
      </div>
    </section>
  );
}
