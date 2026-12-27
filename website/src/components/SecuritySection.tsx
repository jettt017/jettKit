import { useEffect, useState, type CSSProperties } from 'react';
import { RELEASE_METADATA } from '../data/release';
import { TitleInk } from './TitleInk';
import { useReveal } from '../hooks/useMotion';

async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    const textarea = document.createElement('textarea');
    textarea.value = text;
    textarea.style.position = 'fixed';
    textarea.style.opacity = '0';
    document.body.appendChild(textarea);
    textarea.select();
    const ok = document.execCommand('copy');
    document.body.removeChild(textarea);
    return ok;
  }
}

export function SecuritySection() {
  const { ref, visible } = useReveal<HTMLElement>();
  const [copiedTarget, setCopiedTarget] = useState<'sha' | 'ps' | null>(null);

  const psCommand = `Get-FileHash .\\${RELEASE_METADATA.installerFileName} -Algorithm SHA256`;

  useEffect(() => {
    if (!copiedTarget) return;
    const timer = window.setTimeout(() => setCopiedTarget(null), 2200);
    return () => window.clearTimeout(timer);
  }, [copiedTarget]);

  const handleCopy = async (kind: 'sha' | 'ps', text: string) => {
    const ok = await copyText(text);
    if (ok) {
      setCopiedTarget(kind);
    }
  };

  return (
    <section
      ref={ref}
      className={`security${visible ? ' is-visible' : ''}`}
      id="security"
    >
      <div className="between security-head">
        <h2
          className="reveal"
          style={{ '--reveal-delay': '0ms' } as CSSProperties}
        >
          <TitleInk kind="weight">Security &amp; </TitleInk>
          <em>
            <TitleInk kind="ink">trust.</TitleInk>
          </em>
        </h2>
        <span
          className="reveal security-badge"
          style={{ '--reveal-delay': '80ms' } as CSSProperties}
        >
          {RELEASE_METADATA.versionTag} · Unsigned Pre-release
        </span>
      </div>

      <div className="security-grid">
        <article
          className="security-card security-card-wide reveal"
          style={{ '--reveal-delay': '100ms' } as CSSProperties}
        >
          <div className="security-card-top">
            <div>
              <h3>Verify installer SHA-256</h3>
              <p>
                Every published release includes its SHA-256 digest. Compare the
                hash of the published GitHub Pre-release{' '}
                <code>{RELEASE_METADATA.installerFileName}</code> (
                {RELEASE_METADATA.installerSizeMiB}) on your PC before running
                setup (intermediate GitHub Actions CI build artifacts are
                tracked separately in our security audit).
              </p>
            </div>
            <span className="security-chip">Official checksum</span>
          </div>

          <div className="security-code-block">
            <span className="security-code-label">
              Expected SHA-256 ({RELEASE_METADATA.versionTag})
            </span>
            <code>{RELEASE_METADATA.sha256}</code>
            <button
              type="button"
              className={`copy-sha-btn${copiedTarget === 'sha' ? ' is-copied' : ''}`}
              onClick={() => handleCopy('sha', RELEASE_METADATA.sha256)}
              aria-live="polite"
            >
              <span>
                {copiedTarget === 'sha' ? 'SHA-256 copied' : 'Copy SHA-256'}
              </span>
            </button>
          </div>

          <div className="security-code-block">
            <span className="security-code-label">
              PowerShell verification command
            </span>
            <code>{psCommand}</code>
            <button
              type="button"
              className={`copy-sha-btn${copiedTarget === 'ps' ? ' is-copied' : ''}`}
              onClick={() => handleCopy('ps', psCommand)}
              aria-live="polite"
            >
              <span>
                {copiedTarget === 'ps' ? 'Command copied' : 'Copy command'}
              </span>
            </button>
          </div>
        </article>

        <article
          className="security-card reveal"
          style={{ '--reveal-delay': '150ms' } as CSSProperties}
        >
          <span className="security-chip security-chip-warn">
            Unsigned pre-release
          </span>
          <h3>Digital signature &amp; Windows SmartScreen</h3>
          <p>
            JettKit {RELEASE_METADATA.versionTag} is currently{' '}
            <strong>unsigned</strong> (no Authenticode code signing certificate
            is applied yet). Because it is a new unsigned pre-release binary,
            Windows Defender SmartScreen may display{' '}
            <em>&ldquo;Windows protected your PC&rdquo;</em>.
          </p>
          <p>
            Never bypass SmartScreen blindly: verify the SHA-256 hash above
            matches the official release first, then choose{' '}
            <strong>More info &rarr; Run anyway</strong> if it matches.
          </p>
        </article>

        <article
          className="security-card reveal"
          style={{ '--reveal-delay': '200ms' } as CSSProperties}
        >
          <span className="security-chip">Local-first architecture</span>
          <h3>Local privacy &amp; runtime safety</h3>
          <p>
            Image, Video, Audio, and PDF studios run 100% locally on your
            Windows machine with no account, no cloud uploads, and no telemetry
            or analytics.
          </p>
          <p>
            The Downloader only connects to public media URLs when you start an
            analysis or download, strips sensitive query parameters before
            saving history, and the installer verifies its embedded payload
            SHA-256 before extraction.
          </p>
        </article>
      </div>
    </section>
  );
}
