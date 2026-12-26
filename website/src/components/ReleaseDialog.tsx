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
    const timer = window.setTimeout(() => setCopied(false), 2000);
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
          className="copy-sha-btn"
          onClick={handleCopySha}
          aria-live="polite"
        >
          {copied ? 'SHA-256 copied' : 'Copy SHA-256'}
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
