import {
  useCallback,
  useEffect,
  useId,
  useRef,
  useState,
  type ChangeEvent,
  type DragEvent,
  type KeyboardEvent,
  type RefObject,
} from 'react';
import { RELEASE_METADATA, type ReleaseMetadata } from '../data/release';
import {
  MAX_INSTALLER_SIZE_BYTES,
  buildPowerShellHashCommand,
  compareChecksums,
  createSha256WorkerSession,
  formatFileSize,
  isBrowserVerificationSupported,
  isValidSha256Hex,
  normalizeSha256,
  validateInstallerFileList,
  type Sha256WorkerSession,
  type WorkerFactory,
} from '../utils/checksumVerifier';

export interface VerifyDownloadDialogProps {
  open: boolean;
  onClose: () => void;
  returnFocusRef?: RefObject<HTMLElement | null>;
  metadata?: ReleaseMetadata;
  workerFactory?: WorkerFactory;
  browserSupported?: boolean;
  maxFileSizeBytes?: number;
}

type VerifyState =
  | { readonly kind: 'idle' }
  | {
      readonly kind: 'checking';
      readonly fileName: string;
      readonly fileSize: number;
    }
  | {
      readonly kind: 'match';
      readonly fileName: string;
      readonly fileSize: number;
      readonly actualSha256: string;
    }
  | {
      readonly kind: 'mismatch';
      readonly fileName: string;
      readonly fileSize: number;
      readonly actualSha256: string;
    }
  | {
      readonly kind: 'validation_error';
      readonly message: string;
      readonly fileName?: string;
      readonly fileSize?: number;
    }
  | {
      readonly kind: 'read_error';
      readonly message: string;
      readonly fileName?: string;
      readonly fileSize?: number;
    }
  | {
      readonly kind: 'invalid_reference';
      readonly fileName?: string;
      readonly fileSize?: number;
    }
  | {
      readonly kind: 'unsupported';
    };

async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    try {
      const textarea = document.createElement('textarea');
      textarea.value = text;
      textarea.style.position = 'fixed';
      textarea.style.opacity = '0';
      document.body.appendChild(textarea);
      textarea.select();
      const ok = document.execCommand('copy');
      document.body.removeChild(textarea);
      return ok;
    } catch {
      return false;
    }
  }
}

export function VerifyDownloadDialog({
  open,
  onClose,
  returnFocusRef,
  metadata = RELEASE_METADATA,
  workerFactory,
  browserSupported,
  maxFileSizeBytes = MAX_INSTALLER_SIZE_BYTES,
}: VerifyDownloadDialogProps) {
  const titleId = useId();
  const descId = useId();
  const manualPanelId = useId();

  const dialogRef = useRef<HTMLDialogElement>(null);
  const closeButtonRef = useRef<HTMLButtonElement>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);
  const sessionRef = useRef<Sha256WorkerSession | null>(null);
  const wasOpenRef = useRef(false);

  const isReferenceValid = isValidSha256Hex(metadata.sha256);
  const normalizedReference = isReferenceValid
    ? normalizeSha256(metadata.sha256)
    : '';
  const supported =
    browserSupported !== undefined
      ? browserSupported
      : isBrowserVerificationSupported();
  const psCommand = buildPowerShellHashCommand(metadata.installerFileName);

  const getInitialState = useCallback((): VerifyState => {
    if (!isReferenceValid) return { kind: 'invalid_reference' };
    if (!supported) return { kind: 'unsupported' };
    return { kind: 'idle' };
  }, [isReferenceValid, supported]);

  const [state, setState] = useState<VerifyState>(getInitialState);
  const [isDragging, setIsDragging] = useState(false);
  const [manualOpen, setManualOpen] = useState(false);
  const [copiedTarget, setCopiedTarget] = useState<'sha' | 'ps' | null>(null);

  if (!sessionRef.current) {
    sessionRef.current = createSha256WorkerSession(workerFactory);
  }

  useEffect(() => {
    sessionRef.current = createSha256WorkerSession(workerFactory);
    return () => {
      sessionRef.current?.cancel();
    };
  }, [workerFactory]);

  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;

    if (open) {
      setState(getInitialState());
      setIsDragging(false);
      setCopiedTarget(null);
      if (!dialog.open) {
        if (typeof dialog.showModal === 'function') {
          dialog.showModal();
        } else {
          dialog.setAttribute('open', '');
        }
      }
      window.requestAnimationFrame(() => {
        closeButtonRef.current?.focus();
      });
    } else {
      sessionRef.current?.cancel();
      setIsDragging(false);
      if (dialog.open || dialog.hasAttribute('open')) {
        if (typeof dialog.close === 'function') {
          dialog.close();
        } else {
          dialog.removeAttribute('open');
        }
      }
      if (wasOpenRef.current) {
        returnFocusRef?.current?.focus();
      }
    }

    wasOpenRef.current = open;
  }, [open, getInitialState, returnFocusRef]);

  useEffect(() => {
    if (!copiedTarget) return;
    const timer = window.setTimeout(() => setCopiedTarget(null), 2200);
    return () => window.clearTimeout(timer);
  }, [copiedTarget]);

  const handleClose = useCallback(() => {
    sessionRef.current?.cancel();
    setIsDragging(false);
    onClose();
  }, [onClose]);

  const handleFiles = useCallback(
    async (files: FileList | readonly File[] | null | undefined) => {
      setIsDragging(false);
      sessionRef.current?.cancel();

      if (!isReferenceValid) {
        setState({ kind: 'invalid_reference' });
        return;
      }

      if (!supported) {
        setState({ kind: 'unsupported' });
        return;
      }

      const validation = validateInstallerFileList(files, maxFileSizeBytes);
      if (!validation.ok || !validation.file) {
        const firstFile = files && files.length === 1 ? files[0] : undefined;
        setState({
          kind: 'validation_error',
          message: validation.ok ? 'Invalid file.' : validation.message,
          fileName: firstFile?.name,
          fileSize: firstFile?.size,
        });
        return;
      }

      const file = validation.file;
      setState({
        kind: 'checking',
        fileName: file.name,
        fileSize: file.size,
      });

      const outcome = await sessionRef.current!.hashFile(
        file,
        maxFileSizeBytes
      );

      if (outcome.status === 'cancelled') {
        return;
      }

      if (outcome.status === 'error') {
        if (outcome.code === 'unsupported') {
          setState({ kind: 'unsupported' });
        } else if (outcome.code === 'empty' || outcome.code === 'too_large') {
          setState({
            kind: 'validation_error',
            message: outcome.message,
            fileName: file.name,
            fileSize: file.size,
          });
        } else {
          setState({
            kind: 'read_error',
            message: outcome.message,
            fileName: file.name,
            fileSize: file.size,
          });
        }
        return;
      }

      const comparison = compareChecksums(outcome.sha256, metadata.sha256);
      if (comparison === 'invalid_reference') {
        setState({
          kind: 'invalid_reference',
          fileName: file.name,
          fileSize: file.size,
        });
      } else if (comparison === 'match') {
        setState({
          kind: 'match',
          fileName: file.name,
          fileSize: file.size,
          actualSha256: outcome.sha256,
        });
      } else {
        setState({
          kind: 'mismatch',
          fileName: file.name,
          fileSize: file.size,
          actualSha256: outcome.sha256,
        });
      }
    },
    [isReferenceValid, supported, maxFileSizeBytes, metadata.sha256]
  );

  const handleInputChange = (event: ChangeEvent<HTMLInputElement>) => {
    const files = event.target.files;
    void handleFiles(files);
    event.target.value = '';
  };

  const handleDragEnter = (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    event.stopPropagation();
    if (isReferenceValid && supported) {
      setIsDragging(true);
    }
  };

  const handleDragOver = (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    event.stopPropagation();
    if (isReferenceValid && supported && !isDragging) {
      setIsDragging(true);
    }
  };

  const handleDragLeave = (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    event.stopPropagation();
    if (event.currentTarget.contains(event.relatedTarget as Node | null)) {
      return;
    }
    setIsDragging(false);
  };

  const handleDrop = (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    event.stopPropagation();
    setIsDragging(false);
    void handleFiles(event.dataTransfer?.files);
  };

  const handleReset = () => {
    sessionRef.current?.cancel();
    setState(getInitialState());
    if (fileInputRef.current) {
      fileInputRef.current.value = '';
    }
  };

  const handleKeyDown = (event: KeyboardEvent<HTMLDialogElement>) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      handleClose();
      return;
    }

    if (event.key === 'Tab') {
      const dialog = dialogRef.current;
      if (!dialog) return;
      const focusable = Array.from(
        dialog.querySelectorAll<HTMLElement>(
          'button:not([disabled]), a[href], input:not([disabled]), [tabindex]:not([tabindex="-1"])'
        )
      ).filter(
        (el) =>
          el.offsetParent !== null ||
          el.getAttribute('type') !== 'file'
      );
      if (focusable.length === 0) return;

      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first.focus();
      }
    }
  };

  const handleCopy = async (kind: 'sha' | 'ps', text: string) => {
    const ok = await copyText(text);
    if (ok) {
      setCopiedTarget(kind);
    }
  };

  return (
    <dialog
      ref={dialogRef}
      className="verify-dialog"
      aria-labelledby={titleId}
      aria-describedby={descId}
      onCancel={(event) => {
        event.preventDefault();
        handleClose();
      }}
      onKeyDown={handleKeyDown}
      onClick={(event) => {
        if (event.target === dialogRef.current) {
          handleClose();
        }
      }}
    >
      <div className="verify-dialog-header">
        <div>
          <h3 id={titleId}>Verify your download</h3>
          <p id={descId} className="verify-dialog-subtitle">
            Computes SHA-256 locally in your browser against JettKit{' '}
            {metadata.versionTag}. Your file is never uploaded or executed.
          </p>
        </div>
        <button
          ref={closeButtonRef}
          type="button"
          className="verify-close-btn"
          aria-label="Close verify dialog"
          onClick={handleClose}
        >
          <svg
            viewBox="0 0 20 20"
            width="18"
            height="18"
            aria-hidden="true"
          >
            <path
              d="M5 5l10 10M15 5L5 15"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.8"
              strokeLinecap="round"
            />
          </svg>
        </button>
      </div>

      <input
        ref={fileInputRef}
        type="file"
        accept=".exe"
        className="verify-file-input"
        aria-label="Select JettKit installer (.exe)"
        onChange={handleInputChange}
        tabIndex={-1}
      />

      <div aria-live="polite" aria-atomic="true">

      {state.kind === 'idle' && (
        <div
          className={`verify-dropzone${isDragging ? ' is-dragging' : ''}`}
          onDragEnter={handleDragEnter}
          onDragOver={handleDragOver}
          onDragLeave={handleDragLeave}
          onDrop={handleDrop}
        >
          <svg
            className="verify-dropzone-icon"
            viewBox="0 0 24 24"
            width="28"
            height="28"
            aria-hidden="true"
          >
            <path
              d="M14 2H7a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V7l-5-5Z"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.6"
              strokeLinecap="round"
              strokeLinejoin="round"
            />
            <path
              d="M14 2v5h5M9.5 14.5l1.8 1.8 3.4-3.6"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.6"
              strokeLinecap="round"
              strokeLinejoin="round"
            />
          </svg>
          <p className="verify-dropzone-title">
            Drop your <code>.exe</code> installer here
          </p>
          <p className="verify-dropzone-hint">
            Expected file: {metadata.installerFileName} ({metadata.installerSizeMiB})
          </p>
          <button
            type="button"
            className="pill verify-browse-btn"
            onClick={() => fileInputRef.current?.click()}
          >
            Browse files
          </button>
        </div>
      )}

      {state.kind === 'checking' && (
        <div className="verify-result verify-result-checking">
          <div className="verify-checking-row">
            <span className="verify-spinner" aria-hidden="true" />
            <div>
              <p className="verify-result-title">Checking file locally…</p>
              <p className="verify-file-meta">
                {state.fileName} · {formatFileSize(state.fileSize)}
              </p>
            </div>
          </div>
          <div className="verify-result-actions">
            <button
              type="button"
              className="verify-secondary-btn"
              onClick={() => fileInputRef.current?.click()}
            >
              Choose another file
            </button>
          </div>
        </div>
      )}

      {state.kind === 'match' && (
        <div className="verify-result verify-result-match">
          <p className="verify-result-title">
            Your file matches the published JettKit release.
          </p>
          <p className="verify-file-meta">
            {state.fileName} · {formatFileSize(state.fileSize)}
          </p>
          <div className="verify-hash-box">
            <span className="verify-hash-label">Verified SHA-256</span>
            <code>{state.actualSha256}</code>
          </div>
          <p className="verify-disclaimer">
            A matching checksum does not verify the publisher or guarantee the
            file is safe.
          </p>
          <div className="verify-result-actions">
            <button
              type="button"
              className="verify-secondary-btn"
              onClick={handleReset}
            >
              Try another file
            </button>
          </div>
        </div>
      )}

      {state.kind === 'mismatch' && (
        <div className="verify-result verify-result-mismatch">
          <p className="verify-result-title">
            This file does not match the published release. Do not run it.
            Download a fresh copy from the official release page.
          </p>
          <p className="verify-file-meta">
            {state.fileName} · {formatFileSize(state.fileSize)}
          </p>
          <div className="verify-hash-box">
            <span className="verify-hash-label">Your file SHA-256</span>
            <code>{state.actualSha256}</code>
          </div>
          <div className="verify-hash-box">
            <span className="verify-hash-label">
              Expected SHA-256 ({metadata.versionTag})
            </span>
            <code>{normalizedReference}</code>
          </div>
          <div className="verify-result-actions">
            <a
              href={metadata.releasePageUrl}
              target="_blank"
              rel="noopener noreferrer"
              className="pill verify-release-link"
            >
              Official release page ↗
            </a>
            <button
              type="button"
              className="verify-secondary-btn"
              onClick={handleReset}
            >
              Try another file
            </button>
          </div>
        </div>
      )}

      {(state.kind === 'validation_error' || state.kind === 'read_error') && (
        <div className="verify-result verify-result-error">
          <p className="verify-result-title">{state.message}</p>
          {state.fileName && (
            <p className="verify-file-meta">
              {state.fileName}
              {typeof state.fileSize === 'number'
                ? ` · ${formatFileSize(state.fileSize)}`
                : ''}
            </p>
          )}
          <div className="verify-result-actions">
            <button
              type="button"
              className="verify-secondary-btn"
              onClick={handleReset}
            >
              Try another file
            </button>
          </div>
        </div>
      )}

      {state.kind === 'invalid_reference' && (
        <div className="verify-result verify-result-error">
          <p className="verify-result-title">
            Official reference checksum is unavailable or invalid. Unable to
            verify this download right now.
          </p>
          <p className="verify-file-meta">
            Check the published checksum directly on the official GitHub release
            page before running any installer.
          </p>
          <div className="verify-result-actions">
            <a
              href={metadata.releasePageUrl}
              target="_blank"
              rel="noopener noreferrer"
              className="verify-secondary-link"
            >
              Open official release page ↗
            </a>
          </div>
        </div>
      )}

      {state.kind === 'unsupported' && (
        <div className="verify-result verify-result-error">
          <p className="verify-result-title">
            Your browser does not support local SHA-256 verification.
          </p>
          <p className="verify-file-meta">
            Use the Manual verification command in PowerShell below to compare
            your download against the official SHA-256 checksum.
          </p>
        </div>
      )}
      </div>

      <div className="verify-manual">
        <button
          type="button"
          className="verify-manual-trigger"
          aria-expanded={manualOpen}
          aria-controls={manualPanelId}
          onClick={() => setManualOpen((prev) => !prev)}
        >
          <span>Manual verification</span>
          <svg
            className={`verify-manual-chevron${manualOpen ? ' is-open' : ''}`}
            viewBox="0 0 20 20"
            width="18"
            height="18"
            aria-hidden="true"
          >
            <path
              d="M5.5 7.75L10 12.25L14.5 7.75"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.75"
              strokeLinecap="round"
              strokeLinejoin="round"
            />
          </svg>
        </button>

        {manualOpen && (
          <div
            id={manualPanelId}
            className="verify-manual-panel"
            role="region"
            aria-label="Manual verification"
          >
            <div className="verify-code-block">
              <span className="verify-hash-label">
                Expected SHA-256 ({metadata.versionTag})
              </span>
              <code>
                {isReferenceValid
                  ? normalizedReference
                  : 'Reference checksum unavailable'}
              </code>
              {isReferenceValid && (
                <button
                  type="button"
                  className={`copy-sha-btn${copiedTarget === 'sha' ? ' is-copied' : ''}`}
                  onClick={() => handleCopy('sha', normalizedReference)}
                  aria-live="polite"
                >
                  <span>
                    {copiedTarget === 'sha' ? 'SHA-256 copied' : 'Copy SHA-256'}
                  </span>
                </button>
              )}
            </div>

            <div className="verify-code-block">
              <span className="verify-hash-label">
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
          </div>
        )}
      </div>
    </dialog>
  );
}
