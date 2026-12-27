import type { ReleaseMetadata } from '../data/release';
import type {
  Sha256WorkerRequest,
  Sha256WorkerResponse,
} from '../workers/sha256.worker';

export const MAX_INSTALLER_SIZE_BYTES = 250 * 1024 * 1024; // 250 MiB
const SHA256_HEX_PATTERN = /^[0-9a-f]{64}$/i;

export type FileValidationErrorCode =
  | 'missing'
  | 'multiple'
  | 'invalid_type'
  | 'empty'
  | 'too_large';

export type FileValidationResult =
  | { readonly ok: true }
  | {
      readonly ok: false;
      readonly code: FileValidationErrorCode;
      readonly message: string;
    };

export type ChecksumComparisonResult =
  | 'match'
  | 'mismatch'
  | 'invalid_reference';

export function isValidSha256Hex(value: string | null | undefined): boolean {
  if (typeof value !== 'string') return false;
  return SHA256_HEX_PATTERN.test(value.trim());
}

export function normalizeSha256(value: string): string {
  return value.trim().toLowerCase();
}

export function bytesToHex(buffer: ArrayBuffer): string {
  const bytes = new Uint8Array(buffer);
  let hex = '';
  for (let i = 0; i < bytes.length; i += 1) {
    hex += bytes[i].toString(16).padStart(2, '0');
  }
  return hex;
}

export function formatFileSize(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return '0 B';
  if (bytes < 1024) return `${bytes} B`;
  const kib = bytes / 1024;
  if (kib < 1024) return `${kib.toFixed(1)} KiB`;
  const mib = kib / 1024;
  if (mib < 1024) return `${mib.toFixed(2)} MiB`;
  const gib = mib / 1024;
  return `${gib.toFixed(2)} GiB`;
}

export function validateInstallerFileList(
  files: FileList | readonly File[] | null | undefined,
  maxBytes: number = MAX_INSTALLER_SIZE_BYTES
): FileValidationResult & { readonly file?: File } {
  if (!files || files.length === 0) {
    return {
      ok: false,
      code: 'missing',
      message: 'No file selected. Choose one JettKit .exe installer.',
    };
  }

  if (files.length > 1) {
    return {
      ok: false,
      code: 'multiple',
      message: 'Please select only one .exe installer file at a time.',
    };
  }

  const file = files[0];
  const singleResult = validateInstallerFile(file, maxBytes);
  if (!singleResult.ok) {
    return singleResult;
  }

  return { ok: true, file };
}

export function validateInstallerFile(
  file: File | null | undefined,
  maxBytes: number = MAX_INSTALLER_SIZE_BYTES
): FileValidationResult {
  if (!file) {
    return {
      ok: false,
      code: 'missing',
      message: 'No file selected. Choose one JettKit .exe installer.',
    };
  }

  if (!/\.exe$/i.test(file.name.trim())) {
    return {
      ok: false,
      code: 'invalid_type',
      message: 'Only Windows .exe installer files can be verified here.',
    };
  }

  if (file.size <= 0) {
    return {
      ok: false,
      code: 'empty',
      message:
        'This file is empty (0 B) and cannot be a valid JettKit installer.',
    };
  }

  if (file.size > maxBytes) {
    return {
      ok: false,
      code: 'too_large',
      message: `This file is too large (${formatFileSize(file.size)}). Maximum supported size is ${formatFileSize(maxBytes)}.`,
    };
  }

  return { ok: true };
}

export function compareChecksums(
  actualSha256: string,
  referenceSha256: string | null | undefined
): ChecksumComparisonResult {
  if (!isValidSha256Hex(referenceSha256) || !isValidSha256Hex(actualSha256)) {
    return 'invalid_reference';
  }
  return normalizeSha256(actualSha256) === normalizeSha256(referenceSha256!)
    ? 'match'
    : 'mismatch';
}

export function isBrowserVerificationSupported(): boolean {
  return (
    typeof Worker !== 'undefined' &&
    typeof globalThis.crypto !== 'undefined' &&
    typeof globalThis.crypto.subtle !== 'undefined' &&
    typeof globalThis.crypto.subtle.digest === 'function'
  );
}

export function buildPowerShellHashCommand(installerFileName: string): string {
  const safeName = installerFileName.replace(/[^A-Za-z0-9._-]/g, '');
  return `Get-FileHash .\\${safeName} -Algorithm SHA256`;
}

export function getSigningStatusLabel(metadata: ReleaseMetadata): string {
  const channelLower = metadata.channel.trim().toLowerCase();
  const isUnsigned = /unsigned/i.test(metadata.smartScreenNote);
  return isUnsigned
    ? `Unsigned ${channelLower}`
    : `Signed ${channelLower}`;
}

export interface WorkerLike {
  onmessage: ((event: MessageEvent<Sha256WorkerResponse>) => void) | null;
  onerror: ((event: ErrorEvent) => void) | null;
  onmessageerror: ((event: MessageEvent) => void) | null;
  postMessage(message: Sha256WorkerRequest): void;
  terminate(): void;
}

export type WorkerFactory = () => WorkerLike;

export type HashFileOutcome =
  | { readonly status: 'done'; readonly sha256: string }
  | { readonly status: 'cancelled' }
  | {
      readonly status: 'error';
      readonly code: 'unsupported' | 'read_error' | 'empty' | 'too_large';
      readonly message: string;
    };

export interface Sha256WorkerSession {
  hashFile(file: File, maxBytes?: number): Promise<HashFileOutcome>;
  cancel(): void;
}

function defaultWorkerFactory(): WorkerLike {
  return new Worker(new URL('../workers/sha256.worker.ts', import.meta.url), {
    type: 'module',
  });
}

export function createSha256WorkerSession(
  createWorker: WorkerFactory = defaultWorkerFactory
): Sha256WorkerSession {
  let activeWorker: WorkerLike | null = null;
  let activeRejectOrResolve: ((outcome: HashFileOutcome) => void) | null = null;
  let runCounter = 0;

  const terminateCurrent = () => {
    if (activeWorker) {
      activeWorker.onmessage = null;
      activeWorker.onerror = null;
      activeWorker.onmessageerror = null;
      activeWorker.terminate();
      activeWorker = null;
    }
    if (activeRejectOrResolve) {
      const resolvePrev = activeRejectOrResolve;
      activeRejectOrResolve = null;
      resolvePrev({ status: 'cancelled' });
    }
  };

  return {
    hashFile(
      file: File,
      maxBytes: number = MAX_INSTALLER_SIZE_BYTES
    ): Promise<HashFileOutcome> {
      terminateCurrent();
      runCounter += 1;
      const runId = runCounter;

      return new Promise<HashFileOutcome>((resolve) => {
        let worker: WorkerLike;
        try {
          worker = createWorker();
        } catch {
          resolve({
            status: 'error',
            code: 'unsupported',
            message:
              'This browser cannot run local background verification. Use Manual verification below instead.',
          });
          return;
        }

        activeWorker = worker;
        activeRejectOrResolve = resolve;

        const finish = (outcome: HashFileOutcome) => {
          if (runId !== runCounter) return;
          if (activeWorker === worker) {
            worker.onmessage = null;
            worker.onerror = null;
            worker.onmessageerror = null;
            worker.terminate();
            activeWorker = null;
          }
          if (activeRejectOrResolve === resolve) {
            activeRejectOrResolve = null;
          }
          resolve(outcome);
        };

        worker.onmessage = (event: MessageEvent<Sha256WorkerResponse>) => {
          const data = event.data;
          if (!data || data.id !== runId) return;
          if (data.ok) {
            finish({ status: 'done', sha256: data.sha256 });
          } else {
            finish({
              status: 'error',
              code: data.code,
              message: data.message,
            });
          }
        };

        worker.onerror = () => {
          finish({
            status: 'error',
            code: 'read_error',
            message:
              'Could not read the selected file. Check that it is accessible and try again.',
          });
        };

        worker.onmessageerror = () => {
          finish({
            status: 'error',
            code: 'read_error',
            message:
              'Could not read the selected file. Check that it is accessible and try again.',
          });
        };

        try {
          worker.postMessage({ id: runId, file, maxBytes });
        } catch {
          finish({
            status: 'error',
            code: 'read_error',
            message:
              'Could not read the selected file. Check that it is accessible and try again.',
          });
        }
      });
    },

    cancel() {
      runCounter += 1;
      terminateCurrent();
    },
  };
}
