import {
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type CSSProperties,
} from 'react';
import { TOOLS_DEMO, type ToolDemoItem } from '../data/content';
import { useReveal } from '../hooks/useMotion';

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

export function ToolsDemo() {
  const { ref: sectionRef, visible } = useReveal<HTMLElement>();
  const [activeIndex, setActiveIndex] = useState(0);
  const [direction, setDirection] = useState<1 | -1>(1);
  const [isCompact, setIsCompact] = useState(() =>
    typeof window !== 'undefined'
      ? window.matchMedia('(max-width: 700px)').matches
      : false
  );
  const [sliderValues, setSliderValues] = useState<number[]>(() =>
    TOOLS_DEMO.map(getInitialSliderValue)
  );
  const [valBump, setValBump] = useState(0);
  const choicesRef = useRef<HTMLDivElement>(null);
  const buttonRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const [indicator, setIndicator] = useState<IndicatorRect>({
    x: 0,
    y: 0,
    width: 0,
    height: 0,
    ready: false,
  });

  useEffect(() => {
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

  const activeTool = TOOLS_DEMO[activeIndex];
  const rawValue = sliderValues[activeIndex];
  const displayNumber = activeTool.discreteValues
    ? activeTool.discreteValues[rawValue] ?? activeTool.defaultValue
    : rawValue;
  const formattedValue = `${displayNumber}${activeTool.unit}`;

  const handleSelectTool = (nextIndex: number) => {
    if (nextIndex === activeIndex) return;
    setDirection(nextIndex > activeIndex ? 1 : -1);
    setActiveIndex(nextIndex);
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

  return (
    <section
      id="tools"
      ref={sectionRef}
      className={visible ? 'is-visible' : ''}
    >
      <div
        className="between reveal"
        style={{ '--reveal-delay': '0ms' } as CSSProperties}
      >
        <h2>
          Inside <em>JettKit.</em>
        </h2>
        <span>Interactive preview &middot; Sample settings</span>
      </div>
      <div
        className="demo reveal"
        style={{ '--reveal-delay': '95ms' } as CSSProperties}
      >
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
            <small>Demo only &middot; {activeTool.name}</small>
          </div>
          <img
            key={`${activeTool.id}-art`}
            alt=""
            id="art"
            className="panel-art-enter"
            src={activeTool.illustration}
          />
        </div>
      </div>
    </section>
  );
}
