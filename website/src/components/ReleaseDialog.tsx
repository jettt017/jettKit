import { useEffect, useRef, useState } from 'react';
import { RELEASE_METADATA } from '../data/release';

interface ReleaseDialogProps {
  open: boolean;
  onClose: () => void;
}

export function ReleaseDialog({ open, onClose }: ReleaseDialogProps) {
  const dialogRef = useRef<HTMLDialogElement>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;

    if (open && !dialog.open) {
      dialog.showModal();
    } else if (!open && dialog.open) {
      dialog.close();
    }
  }, [open]);

  useEffect(() => {
    if (!copied) return;
    const timer = window.setTimeout(() => setCopied(false), 2200);
    return () => window.clearTimeout(timer);
  }, [copied]);

  const handleCopySha = async () => {
    try {
      await navigator.clipboard.writeText(RELEASE_METADATA.sha256);
      setCopied(true);
    } catch {
      const textarea = document.createElement('textarea');
      textarea.value = RELEASE_METADATA.sha256;
      textarea.style.position = 'fixed';
      textarea.style.opacity = '0';
      document.body.appendChild(textarea);
      textarea.select();
      document.execCommand('copy');
      document.body.removeChild(textarea);
      setCopied(true);
    }
  };

  return (
    <dialog
      ref={dialogRef}
      onClose={onClose}
      onClick={(event) => {
        if (event.target === dialogRef.current) {
          onClose();
        }
      }}
    >
      <img src="assets/brand/icon.png" alt="" />
      <h3>JettKit for Windows</h3>
      <p>{RELEASE_METADATA.statusMessage}</p>
      <p>{RELEASE_METADATA.systemRequirements}</p>
      <p>
        Installer: <code>{RELEASE_METADATA.installerFileName}</code> &middot;{' '}
        {RELEASE_METADATA.installerSizeMiB}
        <br />
        SHA-256: <code>{RELEASE_METADATA.sha256}</code>
        <br />
        <button
          type="button"
          className={`copy-sha-btn${copied ? ' is-copied' : ''}`}
          onClick={handleCopySha}
          aria-live="polite"
        >
          {copied ? (
            <svg
              className="copy-check-icon"
              viewBox="0 0 16 16"
              width="14"
              height="14"
              aria-hidden="true"
            >
              <path
                d="M3.2 8.4L6.5 11.6L12.8 4.8"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
              />
            </svg>
          ) : (
            <svg
              viewBox="0 0 16 16"
              width="14"
              height="14"
              aria-hidden="true"
            >
              <rect
                x="5.5"
                y="5.5"
                width="7.5"
                height="8.5"
                rx="1.5"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.4"
              />
              <path
                d="M3.5 10.5H3a1.5 1.5 0 0 1-1.5-1.5V3A1.5 1.5 0 0 1 3 1.5h5.5A1.5 1.5 0 0 1 10 3v.5"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.4"
                strokeLinecap="round"
              />
            </svg>
          )}
          <span>{copied ? 'SHA-256 copied' : 'Copy SHA-256'}</span>
        </button>
      </p>
      <p className="smartscreen-note">{RELEASE_METADATA.smartScreenNote}</p>
      <div className="dialog-actions">
        <a
          href={RELEASE_METADATA.downloadUrl}
          download={RELEASE_METADATA.installerFileName}
          className="pill"
        >
          <img width={16} src="assets/icons/windows.svg" alt="" />
          Download {RELEASE_METADATA.versionTag}
        </a>
        <div className="dialog-secondary-actions">
          <a
            href={RELEASE_METADATA.releasePageUrl}
            target="_blank"
            rel="noopener noreferrer"
          >
            GitHub Release Notes
          </a>
          <form method="dialog">
            <button type="submit">Close</button>
          </form>
        </div>
      </div>
    </dialog>
  );
}
