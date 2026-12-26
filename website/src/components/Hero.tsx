import { RELEASE_METADATA } from '../data/release';

interface HeroProps {
  onOpenRelease: () => void;
}

export function Hero({ onOpenRelease }: HeroProps) {
  return (
    <section className="hero">
      <div>
        <h1>
          One app.
          <br />
          <em>Every tool.</em>
        </h1>
        <p>
          Download videos, compress images, edit audio, and organize PDFs right
          on your Windows PC.
        </p>
        <div className="cta">
          <a
            className="pill"
            href={RELEASE_METADATA.downloadUrl}
            download={RELEASE_METADATA.installerFileName}
          >
            <img width={16} src="assets/icons/windows.svg" alt="" />
            Download for Windows
          </a>
          <button type="button" className="release" onClick={onOpenRelease}>
            SHA-256 &amp; SmartScreen info
          </button>
        </div>
        <div className="meta">
          {RELEASE_METADATA.versionTag} &nbsp;&middot;&nbsp;{' '}
          {RELEASE_METADATA.channel} &nbsp;&middot;&nbsp;{' '}
          {RELEASE_METADATA.installerSizeMiB}
        </div>
      </div>
      <img
        src="assets/illustrations/01-welcome.webp"
        alt="Seven translucent glass panels in coral, lavender and cyan"
      />
    </section>
  );
}
