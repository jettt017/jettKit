import { describe, expect, it, vi } from 'vitest';
import {
  MAX_INSTALLER_SIZE_BYTES,
  buildPowerShellHashCommand,
  compareChecksums,
  createSha256WorkerSession,
  formatFileSize,
  getSigningStatusLabel,
  isValidSha256Hex,
  validateInstallerFile,
  validateInstallerFileList,
  type WorkerLike,
} from './checksumVerifier';
import { RELEASE_METADATA } from '../data/release';
import type {
  Sha256WorkerRequest,
  Sha256WorkerResponse,
} from '../workers/sha256.worker';

describe('checksumVerifier utilities', () => {
  it('validates 64-char hex SHA-256 strings strictly', () => {
    expect(isValidSha256Hex(RELEASE_METADATA.sha256)).toBe(true);
    expect(isValidSha256Hex('A'.repeat(64))).toBe(true);
    expect(isValidSha256Hex('a'.repeat(63))).toBe(false);
    expect(isValidSha256Hex('a'.repeat(65))).toBe(false);
    expect(isValidSha256Hex('g'.repeat(64))).toBe(false);
    expect(isValidSha256Hex('')).toBe(false);
    expect(isValidSha256Hex(null)).toBe(false);
  });

  it('compares checksums case-insensitively and rejects invalid references', () => {
    const valid = 'a'.repeat(64);
    const different = `${'a'.repeat(63)}b`;
    expect(compareChecksums(valid, valid.toUpperCase())).toBe('match');
    expect(compareChecksums(valid, different)).toBe('mismatch');
    expect(compareChecksums(valid, 'not-a-hash')).toBe('invalid_reference');
    expect(compareChecksums('invalid', valid)).toBe('invalid_reference');
  });

  it('validates single .exe installer files and rejects empty, oversized, non-exe, or multiple files', () => {
    const validFile = new File([new Uint8Array([1, 2, 3])], 'JettKit-Setup.exe');
    expect(validateInstallerFile(validFile)).toEqual({ ok: true });

    const emptyFile = new File([], 'JettKit-Setup.exe');
    const emptyRes = validateInstallerFile(emptyFile);
    expect(emptyRes.ok).toBe(false);
    if (!emptyRes.ok) expect(emptyRes.code).toBe('empty');

    const nonExe = new File([new Uint8Array([1, 2])], 'JettKit-Setup.zip');
    const typeRes = validateInstallerFile(nonExe);
    expect(typeRes.ok).toBe(false);
    if (!typeRes.ok) expect(typeRes.code).toBe('invalid_type');

    const bigFile = new File([new Uint8Array([1, 2, 3, 4, 5])], 'big.exe');
    const sizeRes = validateInstallerFile(bigFile, 4);
    expect(sizeRes.ok).toBe(false);
    if (!sizeRes.ok) expect(sizeRes.code).toBe('too_large');

    const multiRes = validateInstallerFileList([validFile, validFile]);
    expect(multiRes.ok).toBe(false);
    if (!multiRes.ok) expect(multiRes.code).toBe('multiple');

    expect(MAX_INSTALLER_SIZE_BYTES).toBe(250 * 1024 * 1024);
  });

  it('formats sizes and builds safe PowerShell command from release metadata only', () => {
    expect(formatFileSize(0)).toBe('0 B');
    expect(formatFileSize(512)).toBe('512 B');
    expect(formatFileSize(2048)).toBe('2.0 KiB');
    expect(formatFileSize(1024 * 1024 * 2)).toBe('2.00 MiB');

    expect(buildPowerShellHashCommand(RELEASE_METADATA.installerFileName)).toBe(
      `Get-FileHash .\\${RELEASE_METADATA.installerFileName} -Algorithm SHA256`
    );
    expect(buildPowerShellHashCommand('foo; whoami.exe')).toBe(
      'Get-FileHash .\\foowhoami.exe -Algorithm SHA256'
    );
    expect(getSigningStatusLabel(RELEASE_METADATA)).toBe('Unsigned pre-release');
  });

  it('terminates previous worker on rapid file switch and ignores stale responses', async () => {
    const workers: Array<{
      worker: WorkerLike;
      lastRequest: Sha256WorkerRequest | null;
      terminated: boolean;
      emit: (res: Sha256WorkerResponse) => void;
    }> = [];

    const session = createSha256WorkerSession(() => {
      const record: {
        worker: WorkerLike;
        lastRequest: Sha256WorkerRequest | null;
        terminated: boolean;
        emit: (res: Sha256WorkerResponse) => void;
      } = {
        lastRequest: null,
        terminated: false,
        worker: {
          onmessage: null,
          onerror: null,
          onmessageerror: null,
          postMessage(msg) {
            record.lastRequest = msg;
          },
          terminate() {
            record.terminated = true;
          },
        },
        emit(res) {
          record.worker.onmessage?.({ data: res } as MessageEvent<Sha256WorkerResponse>);
        },
      };
      workers.push(record);
      return record.worker;
    });

    const f1 = new File([new Uint8Array([1])], 'first.exe');
    const f2 = new File([new Uint8Array([2])], 'second.exe');

    const p1 = session.hashFile(f1);
    const p2 = session.hashFile(f2);

    expect(workers).toHaveLength(2);
    expect(workers[0].terminated).toBe(true);
    expect(workers[1].terminated).toBe(false);

    // Emit stale response from worker 0 (should be ignored because onmessage was detached)
    workers[0].emit({ id: 1, ok: true, sha256: '1'.repeat(64) });
    // Emit fresh response from worker 1
    workers[1].emit({ id: 2, ok: true, sha256: '2'.repeat(64) });

    expect(await p1).toEqual({ status: 'cancelled' });
    expect(await p2).toEqual({ status: 'done', sha256: '2'.repeat(64) });
    expect(workers[1].terminated).toBe(true);
  });

  it('handles worker error and worker factory failure cleanly', async () => {
    const failingSession = createSha256WorkerSession(() => {
      throw new Error('Worker unavailable');
    });
    const file = new File([new Uint8Array([1, 2])], 'test.exe');
    const unsupportedOutcome = await failingSession.hashFile(file);
    expect(unsupportedOutcome.status).toBe('error');
    if (unsupportedOutcome.status === 'error') {
      expect(unsupportedOutcome.code).toBe('unsupported');
    }

    const terminateSpy = vi.fn();
    const errorSession = createSha256WorkerSession(() => {
      const worker: WorkerLike = {
        onmessage: null,
        onerror: null,
        onmessageerror: null,
        postMessage() {
          queueMicrotask(() => {
            worker.onerror?.(new Event('error') as ErrorEvent);
          });
        },
        terminate: terminateSpy,
      };
      return worker;
    });

    const readErrOutcome = await errorSession.hashFile(file);
    expect(readErrOutcome.status).toBe('error');
    if (readErrOutcome.status === 'error') {
      expect(readErrOutcome.code).toBe('read_error');
    }
    expect(terminateSpy).toHaveBeenCalledTimes(1);
  });
});
