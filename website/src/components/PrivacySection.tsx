import type { CSSProperties } from 'react';
import { useReveal } from '../hooks/useMotion';

export function PrivacySection() {
  const { ref, visible } = useReveal<HTMLElement>();

  return (
    <section
      ref={ref}
      className={`privacy${visible ? ' is-visible' : ''}`}
      id="privacy"
    >
      <img
        className="reveal"
        style={{ '--reveal-delay': '0ms' } as CSSProperties}
        loading="lazy"
        src="assets/illustrations/05-personalization.webp"
        alt=""
      />
      <div>
        <h2
          className="reveal"
          style={{ '--reveal-delay': '90ms' } as CSSProperties}
        >
          Your files
          <br />
          <em>stay yours.</em>
        </h2>
        <p
          className="reveal"
          style={{ '--reveal-delay': '160ms' } as CSSProperties}
        >
          Convert, compress, and edit on your computer without uploading files.
          Your originals stay intact, and you choose where the results go.
        </p>
        <p
          className="reveal"
          style={{ '--reveal-delay': '225ms' } as CSSProperties}
        >
          The Downloader connects to the media source when you analyze a link or
          download a file.
        </p>
      </div>
    </section>
  );
}
