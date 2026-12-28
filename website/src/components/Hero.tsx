import { lazy, Suspense, useEffect, useRef, useState } from 'react';
import { TitleInk } from './TitleInk';
import { RELEASE_METADATA } from '../data/release';
import { GlassObject3D } from './three/GlassObject3D';
import { REPO_URL } from '../data/repository';
import { useSectionReveal } from '../motion';

const FeatureTour = lazy(() => import('./FeatureTour'));

interface HeroProps {
  onSelectTool: (index: number) => void;
  onVerify: () => void;
}

export function Hero({ onVerify, onSelectTool }: HeroProps) {
  const sectionRef = useRef<HTMLElement>(null);
  const [tour, setTour] = useState(false);
  const [folderOpen, setFolderOpen] = useState(true);

  useSectionReveal(sectionRef, { immediate: true });

  useEffect(() => {
    const section = sectionRef.current!;
    if (typeof IntersectionObserver === 'undefined') return;
    let visible = false;
    const sync = () =>
      section.classList.toggle('paused', !visible || document.hidden);
    const observer = new IntersectionObserver(([entry]) => {
      visible = entry.isIntersecting;
      sync();
    });
    observer.observe(section);
    document.addEventListener('visibilitychange', sync);
    return () => {
      observer.disconnect();
      document.removeEventListener('visibilitychange', sync);
    };
  }, []);

  const toggleFolder = () => {
    setFolderOpen((prev) => !prev);
  };

  return (
    <section ref={sectionRef} className="hero">
      <div className="hero-copy">
        <a
          className="open-source"
          href={REPO_URL}
          target="_blank"
          rel="noopener noreferrer"
        >
          Free &amp; open source
        </a>
        <h1>
          <span className="reveal-mask">
            <span className="reveal-line" data-reveal-mask="">
              <TitleInk kind="wave">One app.</TitleInk>
            </span>
          </span>
          <span className="reveal-mask">
            <span className="reveal-line" data-reveal-mask="">
              <em>
                <TitleInk kind="ink">Every tool.</TitleInk>
              </em>
            </span>
          </span>
        </h1>
        <p data-reveal-item="">
          Download videos, compress images, edit audio, and organize PDFs right
          on your Windows PC.
        </p>
        <div className="cta" data-reveal-item="">
          <a
            className="pill"
            href={RELEASE_METADATA.downloadUrl}
            download={RELEASE_METADATA.installerFileName}
          >
            <img width={16} height={16} src="assets/icons/windows.svg" alt="" />
            Download for Windows
          </a>
          <button
            type="button"
            className="pill watch"
            onClick={() => setTour(true)}
            aria-haspopup="dialog"
          >
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <path d="M3 1 15 8 3 15Z" />
            </svg>
            Watch demo
          </button>
        </div>
        <div className="meta" data-reveal-item="">
          {RELEASE_METADATA.versionTag} &nbsp;&middot;&nbsp;{' '}
          {RELEASE_METADATA.channel} &nbsp;&middot;&nbsp;{' '}
          {RELEASE_METADATA.installerSizeMiB} ·
          <button type="button" onClick={onVerify} aria-haspopup="dialog">
            Verify download
          </button>
          ·
          <a
            href={REPO_URL + '/issues/new/choose'}
            target="_blank"
            rel="noopener noreferrer"
          >
            Report a bug
          </a>
        </div>
      </div>

      <div className="hero-art">
        <span className="hero-art-backdrop" aria-hidden="true" />
        <GlassObject3D
          model="folder"
          onSelectTool={(index) => {
            onSelectTool(index);
            const tools = document.getElementById('tools');
            tools
              ?.querySelectorAll<HTMLButtonElement>('.choices button')
              [index]?.focus({ preventScroll: true });
            tools?.scrollIntoView({ block: 'start' });
          }}
          interactive
          isOpen={folderOpen}
          ariaExpanded={folderOpen}
          ariaLabel={
            folderOpen ? 'Close 3D opal folder' : 'Open 3D opal folder'
          }
          onToggle={toggleFolder}
        >
          <img
            className="glass-fallback-img glass-folder-poster"
            src={
              folderOpen ? 'assets/webp/folder.webp' : 'assets/webp/closed.webp'
            }
            alt=""
            width={1024}
            height={1024}
            decoding="async"
            fetchPriority="high"
          />
        </GlassObject3D>
        <span className="hero-art-hint" aria-live="polite">
          <span key={String(folderOpen)} className="hint-copy">
            {folderOpen ? (
              <>
                <span className="mouse-hint">
                  Choose a tool or click the folder to close it
                </span>
                <span className="touch-hint">Tap a tool to explore</span>
              </>
            ) : (
              <>
                <span className="mouse-hint">Click the folder to open it</span>
                <span className="touch-hint">Tap the folder to open it</span>
              </>
            )}
          </span>
        </span>
      </div>
      {tour && (
        <Suspense fallback={null}>
          <FeatureTour onClose={() => setTour(false)} />
        </Suspense>
      )}
    </section>
  );
}
