import { useRef } from 'react';
import { RELEASE_METADATA } from '../data/release';
import { useSectionReveal } from '../motion';
import { isReducedMotion } from '../motion/config';

const REPO_URL = 'https://github.com/jettt017/jettKit';

interface FooterProps {
  onOpenRelease: () => void;
}

export function Footer({ onOpenRelease }: FooterProps) {
  const footerRef = useRef<HTMLElement>(null);

  useSectionReveal(footerRef, { start: 'top 95%' });

  const handleBackToTop = () => {
    window.scrollTo({
      top: 0,
      behavior: isReducedMotion() ? 'auto' : 'smooth',
    });
  };

  return (
    <footer ref={footerRef} className="site-footer">
      <div className="footer-brand-group" data-reveal-item="">
        <img
          src="assets/webp/prism.webp"
          alt=""
          width={48}
          height={48}
          loading="lazy"
          decoding="async"
          className="footer-prism"
        />
        <div>
          <a className="brand" href="#top">
            JettKit
          </a>
          <small className="footer-credit">
            Designed by Gani Abi Saputra Van Sigu &middot; MIT License
          </small>
        </div>
      </div>

      <div className="footer-links" data-reveal-item="">
        <a
          href={REPO_URL}
          target="_blank"
          rel="noopener noreferrer"
          className="inline-arrow-link"
        >
          GitHub <span className="arrow-glyph" aria-hidden="true">↗</span>
        </a>
        <a
          href={RELEASE_METADATA.releasePageUrl}
          target="_blank"
          rel="noopener noreferrer"
          className="inline-arrow-link"
        >
          Releases <span className="arrow-glyph" aria-hidden="true">↗</span>
        </a>
        <button type="button" className="release" onClick={onOpenRelease}>
          Release info
        </button>
        <button
          type="button"
          className="back-to-top-btn"
          onClick={handleBackToTop}
        >
          Back to top <span className="arrow-up" aria-hidden="true">↑</span>
        </button>
      </div>
    </footer>
  );
}
