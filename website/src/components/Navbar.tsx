import { useEffect, useRef, useState } from 'react';
import { RELEASE_METADATA } from '../data/release';
import { useMagnetic } from '../motion';

export function Navbar() {
  const [scrolled, setScrolled] = useState(false);
  const ctaRef = useRef<HTMLAnchorElement>(null);

  useMagnetic(ctaRef, 0.14);

  useEffect(() => {
    const onScroll = () => {
      setScrolled(window.scrollY > 16);
    };
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => window.removeEventListener('scroll', onScroll);
  }, []);

  return (
    <div className={`nav-wrap${scrolled ? ' is-scrolled' : ''}`}>
      <nav aria-label="Primary">
        <a href="#top" className="brand">
          <img width={30} height={34} src="assets/brand/jettkit.svg" alt="" />
          JettKit
        </a>
        <div className="links">
          <a href="#tools">Tools</a>
          <a href="#privacy">Privacy</a>
          <a href="#security">Security</a>
          <a href="#faq">FAQ</a>
        </div>
        <a
          ref={ctaRef}
          href={RELEASE_METADATA.downloadUrl}
          download={RELEASE_METADATA.installerFileName}
          className="pill"
        >
          <img width={16} height={16} src="assets/icons/windows.svg" alt="" />
          Download for Windows
        </a>
      </nav>
    </div>
  );
}
