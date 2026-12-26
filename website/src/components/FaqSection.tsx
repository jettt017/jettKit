import { useState, type CSSProperties } from 'react';
import { TitleInk } from './TitleInk';
import { FAQ_ITEMS } from '../data/content';
import { useReveal } from '../hooks/useMotion';

export function FaqSection() {
  const { ref, visible } = useReveal<HTMLElement>();
  const [openIndices, setOpenIndices] = useState<Set<number>>(() => new Set());

  const toggleItem = (index: number) => {
    setOpenIndices((prev) => {
      const next = new Set(prev);
      if (next.has(index)) {
        next.delete(index);
      } else {
        next.add(index);
      }
      return next;
    });
  };

  return (
    <section id="faq" ref={ref} className={visible ? 'is-visible' : ''}>
      <h2
        className="reveal"
        style={{ '--reveal-delay': '0ms' } as CSSProperties}
      >
        <TitleInk kind="wave">Common</TitleInk>
        <br />
        <em><TitleInk kind="line">questions.</TitleInk></em>
      </h2>
      <div>
        {FAQ_ITEMS.map((item, index) => {
          const isOpen = openIndices.has(index);
          const panelId = `faq-panel-${index}`;
          return (
            <div
              key={item.question}
              className={`faq-item reveal${isOpen ? ' is-open' : ''}`}
              style={
                {
                  '--reveal-delay': `${Math.min(index * 55, 280)}ms`,
                } as CSSProperties
              }
            >
              <button
                type="button"
                className="faq-trigger"
                aria-expanded={isOpen}
                aria-controls={panelId}
                onClick={() => toggleItem(index)}
              >
                <span>{item.question}</span>
                <svg
                  className="faq-chevron"
                  viewBox="0 0 20 20"
                  width="20"
                  height="20"
                  aria-hidden="true"
                >
                  <path
                    d="M5.5 7.75L10 12.25L14.5 7.75"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.75"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  />
                </svg>
              </button>
              <div id={panelId} className="faq-content" role="region">
                <div className="faq-content-inner">
                  <p>{item.answer}</p>
                </div>
              </div>
            </div>
          );
        })}
      </div>
    </section>
  );
}
