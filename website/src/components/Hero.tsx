import { useRef, useState } from 'react';
import { TitleInk } from './TitleInk';
import { RELEASE_METADATA } from '../data/release';
import { GlassObject3D } from './three/GlassObject3D';
import { useMagnetic, useSectionReveal } from '../motion';

interface HeroProps {
  onOpenRelease: () => void;
}

export function Hero({ onOpenRelease }: HeroProps) {
  const sectionRef = useRef<HTMLElement>(null);
  const downloadBtnRef = useRef<HTMLAnchorElement>(null);
  const [folderOpen, setFolderOpen] = useState(true);

  useSectionReveal(sectionRef, { immediate: true });
  useMagnetic(downloadBtnRef, 0.18);

  const toggleFolder = () => {
    setFolderOpen((prev) => !prev);
  };

  return (
    <section ref={sectionRef} className="hero">
      <div className="hero-copy">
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
            ref={downloadBtnRef}
            className="pill"
            href={RELEASE_METADATA.downloadUrl}
            download={RELEASE_METADATA.installerFileName}
          >
            <img width={16} height={16} src="assets/icons/windows.svg" alt="" />
            Download for Windows
          </a>
          <button type="button" className="release" onClick={onOpenRelease}>
            SHA-256 &amp; SmartScreen info
          </button>
        </div>
        <div className="meta" data-reveal-item="">
          {RELEASE_METADATA.versionTag} &nbsp;&middot;&nbsp;{' '}
          {RELEASE_METADATA.channel} &nbsp;&middot;&nbsp;{' '}
          {RELEASE_METADATA.installerSizeMiB}
        </div>
      </div>

      <div className="hero-art" data-reveal-item="">
        <GlassObject3D
          model="folder"
          interactive
          isOpen={folderOpen}
          ariaExpanded={folderOpen}
          ariaLabel={folderOpen ? 'Close 3D glass folder' : 'Open 3D glass folder'}
          onToggle={toggleFolder}
        >
          <img
            className="glass-fallback-img glass-folder-back"
            src="assets/webp/folder-back.webp"
            alt=""
            decoding="async"
          />
          <img
            className="glass-fallback-img glass-folder-item"
            src="assets/webp/video.webp"
            alt=""
            decoding="async"
          />
          <img
            className="glass-fallback-img glass-folder-front"
            src="assets/webp/folder-front.webp"
            alt=""
            decoding="async"
          />
        </GlassObject3D>
        <span className="hero-art-hint" aria-live="polite">
          {folderOpen
            ? 'Click the folder to close it'
            : 'Click the folder to open it'}
        </span>
      </div>
    </section>
  );
}
