import { useEffect, useState, type CSSProperties } from 'react';
import { TOOLS_DEMO, type ToolDemoItem } from '../data/content';

function getInitialSliderValue(tool: ToolDemoItem): number {
  if (tool.discreteValues) {
    const idx = tool.discreteValues.indexOf(tool.defaultValue);
    return idx >= 0 ? idx : 0;
  }
  return tool.defaultValue;
}

export function ToolsDemo() {
  const [activeIndex, setActiveIndex] = useState(0);
  const [isCompact, setIsCompact] = useState(() =>
    typeof window !== 'undefined'
      ? window.matchMedia('(max-width: 700px)').matches
      : false
  );
  const [sliderValues, setSliderValues] = useState<number[]>(() =>
    TOOLS_DEMO.map(getInitialSliderValue)
  );

  useEffect(() => {
    const mq = window.matchMedia('(max-width: 700px)');
    const handleChange = (event: MediaQueryListEvent) => {
      setIsCompact(event.matches);
    };
    setIsCompact(mq.matches);
    mq.addEventListener('change', handleChange);
    return () => mq.removeEventListener('change', handleChange);
  }, []);

  const activeTool = TOOLS_DEMO[activeIndex];
  const rawValue = sliderValues[activeIndex];
  const displayNumber = activeTool.discreteValues
    ? activeTool.discreteValues[rawValue] ?? activeTool.defaultValue
    : rawValue;
  const formattedValue = `${displayNumber}${activeTool.unit}`;

  const handleSliderChange = (nextValue: number) => {
    setSliderValues((prev) => {
      const updated = [...prev];
      updated[activeIndex] = nextValue;
      return updated;
    });
  };

  return (
    <section id="tools">
      <div className="between">
        <h2>
          Inside <em>JettKit.</em>
        </h2>
        <span>Interactive preview &middot; Sample settings</span>
      </div>
      <div className="demo">
        <div className="choices" aria-label="Choose a tool">
          {TOOLS_DEMO.map((tool, index) => (
            <button
              key={tool.id}
              type="button"
              aria-pressed={index === activeIndex}
              onClick={() => setActiveIndex(index)}
            >
              <img alt="" src={tool.icon} />
              {isCompact ? tool.shortName : tool.name}
            </button>
          ))}
        </div>
        <div
          className="panel"
          style={{ '--t': activeTool.tint } as CSSProperties}
        >
          <div id="info" aria-live="polite">
            <h3>{activeTool.title}</h3>
            <p>{activeTool.description}</p>
            <label htmlFor="tool-range">
              {activeTool.controlLabel}
              <strong id="val">{formattedValue}</strong>
            </label>
            <input
              id="tool-range"
              type="range"
              min={activeTool.min}
              max={activeTool.max}
              step={activeTool.step ?? 1}
              value={rawValue}
              aria-valuetext={formattedValue}
              onChange={(event) =>
                handleSliderChange(Number(event.target.value))
              }
            />
            <small>Demo only &middot; {activeTool.name}</small>
          </div>
          <img alt="" id="art" src={activeTool.illustration} />
        </div>
      </div>
    </section>
  );
}
