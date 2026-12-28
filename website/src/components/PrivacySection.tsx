import { useRef, useState } from 'react';
import { TitleInk } from './TitleInk';
import { GlassObject3D } from './three/GlassObject3D';
import { useSectionReveal } from '../motion';

const PRIVACY_POLICY_URL =
  'https://github.com/jettt017/jettKit/blob/main/PRIVACY.md';

const PRIVACY_TABS = [
  {
    label: 'Local files',
    description:
      'Convert, compress, and edit on your computer without uploading files. Your originals stay intact, and you choose where the results go.',
    note: 'Works offline · Image, Video, Audio & PDF',
  },
  {
    label: 'Downloads',
    description:
      'The Downloader connects to the media source when you analyze a link or download a file.',
    note: 'Internet required · Public links only',
  },
] as const;

export function PrivacySection() {
  const sectionRef = useRef<HTMLElement>(null);
  const [activeTab, setActiveTab] = useState(0);
  const current = PRIVACY_TABS[activeTab];

  useSectionReveal(sectionRef);

  return (
    <section ref={sectionRef} className="privacy" id="privacy">
      <div className="privacy-visual" data-reveal-item="">
        <GlassObject3D model="lock" isUnlocked={activeTab === 1}>
          <img
            className={`glass-fallback-img privacy-lock-fallback${activeTab === 1 ? ' is-unlocked' : ''}`}
            loading="lazy"
            decoding="async"
            src="assets/webp/lock.webp"
            alt=""
          />
        </GlassObject3D>
      </div>

      <div className="privacy-copy">
        <h2>
          <span className="reveal-mask">
            <span className="reveal-line" data-reveal-mask="">
              <TitleInk kind="weight">Your files</TitleInk>
            </span>
          </span>
          <span className="reveal-mask">
            <span className="reveal-line" data-reveal-mask="">
              <em>
                <TitleInk kind="ink">stay yours.</TitleInk>
              </em>
            </span>
          </span>
        </h2>

        <div
          className="switcher"
          data-reveal-item=""
          style={{ marginTop: '26px' }}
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

        <p key={current.label} className="privacy-tab-copy" data-reveal-item="">
          {current.description}
        </p>

        <div className="privacy-footer-row" data-reveal-item="">
          <span className="routeNote" aria-live="polite">
            {current.note}
          </span>
          <a
            href={PRIVACY_POLICY_URL}
            target="_blank"
            rel="noopener noreferrer"
            className="inline-arrow-link"
          >
            Privacy policy <span className="arrow-glyph" aria-hidden="true">↗</span>
          </a>
        </div>
      </div>
    </section>
  );
}
