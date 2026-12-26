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
          <a className="pill" href="#tools">
            <img width={16} src="assets/icons/tools.svg" alt="" />
            Explore tools
          </a>
          <button type="button" className="release" onClick={onOpenRelease}>
            Release info
          </button>
        </div>
        <div className="meta">
          {RELEASE_METADATA.versionTag} &nbsp;&middot;&nbsp;{' '}
          {RELEASE_METADATA.channel}
        </div>
      </div>
      <img
        src="assets/illustrations/01-welcome.webp"
        alt="Seven translucent glass panels in coral, lavender and cyan"
      />
    </section>
  );
}
