import { useEffect, useState } from 'react';
import { RELEASE_METADATA } from '../data/release';
import { REPO_URL } from '../data/repository';

export function Navbar() {
  const [scrolled, setScrolled] = useState(false);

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
        <div className="nav-actions">
          <a
            className="github"
            href={REPO_URL}
            target="_blank"
            rel="noopener noreferrer"
            title="View on GitHub"
            aria-label="View on GitHub"
          >
            <img width={23} height={23} src="assets/icons/github.svg" alt="" />
          </a>
          <a
            href={RELEASE_METADATA.downloadUrl}
            download={RELEASE_METADATA.installerFileName}
            className="pill"
          >
            <img width={16} height={16} src="assets/icons/windows.svg" alt="" />
            Download for Windows
          </a>
        </div>
      </nav>
    </div>
  );
}
