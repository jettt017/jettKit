import { useRef, useState } from 'react';
import { TitleInk } from './TitleInk';
import { FAQ_ITEMS } from '../data/content';
import { useSectionReveal } from '../motion';

export function FaqSection() {
  const sectionRef = useRef<HTMLElement>(null);
  const [openIndices, setOpenIndices] = useState<Set<number>>(() => new Set());

  useSectionReveal(sectionRef);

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
    <section id="faq" ref={sectionRef}>
      <h2>
        <span className="reveal-mask">
          <span className="reveal-line" data-reveal-mask="">
            <TitleInk kind="wave">Common</TitleInk>
          </span>
        </span>
        <span className="reveal-mask">
          <span className="reveal-line" data-reveal-mask="">
            <em>
              <TitleInk kind="line">questions.</TitleInk>
            </em>
          </span>
        </span>
      </h2>
      <div>
        {FAQ_ITEMS.map((item, index) => {
          const isOpen = openIndices.has(index);
          const panelId = `faq-panel-${index}`;
          return (
            <div
              key={item.question}
              className={`faq-item${isOpen ? ' is-open' : ''}`}
              data-reveal-item=""
            >
              <button
                type="button"
                className="faq-trigger"
                aria-expanded={isOpen}
                aria-controls={panelId}
                onClick={() => toggleItem(index)}
              >
                <span>{item.question}</span>
                <span className="faq-plusminus" aria-hidden="true">
                  <span className="faq-bar faq-bar-h" />
                  <span className="faq-bar faq-bar-v" />
                </span>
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
