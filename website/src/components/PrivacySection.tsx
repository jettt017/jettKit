import { useState, type CSSProperties } from 'react';
import { TitleInk } from './TitleInk';
import { usePointerTilt, useReveal } from '../hooks/useMotion';

const PRIVACY_TABS = [
  {
    label: 'Local files',
    illustration: 'assets/illustrations/05-personalization.webp',
    description:
      'Convert, compress, and edit on your computer without uploading files. Your originals stay intact, and you choose where the results go.',
    note: 'Works offline · Image, Video, Audio & PDF',
  },
  {
    label: 'Downloads',
    illustration: 'assets/illustrations/02-downloader.webp',
    description:
      'The Downloader connects to the media source when you analyze a link or download a file.',
    note: 'Internet required · Public links only',
  },
] as const;

export function PrivacySection() {
  const { ref, visible } = useReveal<HTMLElement>();
  const tiltHandlers = usePointerTilt<HTMLImageElement>();
  const [activeTab, setActiveTab] = useState(0);
  const current = PRIVACY_TABS[activeTab];

  return (
    <section
      ref={ref}
      className={`privacy${visible ? ' is-visible' : ''}`}
      id="privacy"
    >
      <img
        key={current.illustration}
        className="reveal"
        style={{ '--reveal-delay': '0ms' } as CSSProperties}
        loading="lazy"
        src={current.illustration}
        alt=""
        {...tiltHandlers}
      />
      <div>
        <h2
          className="reveal"
          style={{ '--reveal-delay': '90ms' } as CSSProperties}
        >
          <TitleInk kind="weight">Your files</TitleInk>
          <br />
          <em><TitleInk kind="ink">stay yours.</TitleInk></em>
        </h2>
        <div
          className="switcher reveal"
          style={{ '--reveal-delay': '130ms', marginTop: '26px' } as CSSProperties}
        >
          {PRIVACY_TABS.map((tab, index) => (
            <button
              key={tab.label}
              type="button"
              aria-pressed={activeTab === index}
              onClick={() => setActiveTab(index)}
            >
              {tab.label}
            </button>
          ))}
        </div>
        <p
          key={current.label}
          className="reveal"
          style={{ '--reveal-delay': '160ms' } as CSSProperties}
        >
          {current.description}
        </p>
        <span className="routeNote" aria-live="polite">
          {current.note}
        </span>
      </div>
    </section>
  );
}
