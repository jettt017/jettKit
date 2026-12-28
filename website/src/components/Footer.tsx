import { useState } from 'react';
import { RELEASE_METADATA } from '../data/release';
import { REPO_URL } from '../data/repository';
import { FooterWaves } from './FooterWaves';
import { usePrefersReducedMotion } from '../hooks/useMotion';
import './footer.css';

const files = REPO_URL + '/blob/main/';

export function Footer({ onVerify }: { onVerify: () => void }) {
  const reduced = usePrefersReducedMotion();
  const [paused, setPaused] = useState(false);

  return (
    <footer className="site-footer">
      <FooterWaves paused={paused || reduced} />
      <div className="footer-inner">
        <div className="footer-cols">
          <div>
            <a href="#top" className="brand">
              <img
                width={30}
                height={34}
                src="assets/brand/jettkit.svg"
                alt=""
              />
              JettKit
            </a>
            <p>
              Free, open-source tools for media and PDFs. Built for Windows,
              with your files kept local.
            </p>
          </div>
          <div>
            <h3>Product</h3>
            <a
              href={RELEASE_METADATA.downloadUrl}
              download={RELEASE_METADATA.installerFileName}
            >
              Download
            </a>
            <a href="#tools">Tools</a>
            <a href={files + 'CHANGELOG.md'}>Changelog</a>
            <a href="#faq">FAQ</a>
          </div>
          <div>
            <h3>Community</h3>
            <a href={REPO_URL} target="_blank" rel="noopener noreferrer">
              GitHub ↗
            </a>
            <a
              href={REPO_URL + '/issues/new/choose'}
              target="_blank"
              rel="noopener noreferrer"
            >
              Report a bug
            </a>
            <a href={files + 'CONTRIBUTING.md'}>Contributing</a>
            <a href={REPO_URL + '/releases'}>Releases</a>
          </div>
          <div>
            <h3>Resources</h3>
            <a href="#privacy">Privacy</a>
            <a href="#security">Security</a>
            <button onClick={onVerify}>Verify download</button>
            <a href={files + 'LICENSE'}>License</a>
          </div>
        </div>
        <div className="footer-bar">
          <span>© {new Date().getFullYear()} Gani Abi Saputra Van Sigu</span>
          <span>Made in Indonesia ♡</span>
          {!reduced && (
            <button
              aria-label={paused ? 'Play animation' : 'Pause animation'}
              onClick={() => setPaused(!paused)}
            >
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path
                  d={paused ? 'M8 5L19 12L8 19Z' : 'M7 5h3v14H7zM14 5h3v14h-3z'}
                />
              </svg>
            </button>
          )}
          <a href="#top" aria-label="Back to top">
            <svg
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.8"
              aria-hidden="true"
            >
              <path d="M12 20V4m-7 7 7-7 7 7" />
            </svg>
          </a>
        </div>
      </div>
    </footer>
  );
}
