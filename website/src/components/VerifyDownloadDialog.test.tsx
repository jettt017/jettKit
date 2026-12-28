import { createRef } from 'react';
import { beforeAll, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { VerifyDownloadDialog } from './VerifyDownloadDialog';
import { RELEASE_METADATA, type ReleaseMetadata } from '../data/release';
import {
  bytesToHex,
  type WorkerFactory,
  type WorkerLike,
} from '../utils/checksumVerifier';
import type {
  Sha256WorkerRequest,
  Sha256WorkerResponse,
} from '../workers/sha256.worker';

const FIXTURE_BYTES = new Uint8Array([0x4d, 0x5a, 0x90, 0x00, 0x4a, 0x45, 0x54, 0x54]);
const ONE_BYTE_CHANGED = new Uint8Array(FIXTURE_BYTES);
ONE_BYTE_CHANGED[ONE_BYTE_CHANGED.length - 1] ^= 0x01;

let TEST_METADATA: ReleaseMetadata = RELEASE_METADATA;

async function sha256Hex(bytes: Uint8Array): Promise<string> {
  const copy = new Uint8Array(bytes.byteLength);
  copy.set(bytes);
  const digest = await globalThis.crypto.subtle.digest('SHA-256', copy.buffer);
  return bytesToHex(digest);
}

beforeAll(async () => {
  const fixtureSha = await sha256Hex(FIXTURE_BYTES);
  TEST_METADATA = {
    ...RELEASE_METADATA,
    sha256: fixtureSha,
  };
});

function createRealCryptoWorkerFactory(options?: {
  delayMs?: number;
  forceReadError?: boolean;
  onSpawn?: (info: { terminated: boolean }) => void;
}): WorkerFactory {
  return () => {
    const state = { terminated: false };
    options?.onSpawn?.(state);

    const worker: WorkerLike = {
      onmessage: null,
      onerror: null,
      onmessageerror: null,
      postMessage(req: Sha256WorkerRequest) {
        const run = async () => {
          if (state.terminated) return;
          if (options?.forceReadError) {
            const res: Sha256WorkerResponse = {
              id: req.id,
              ok: false,
              code: 'read_error',
              message: 'Could not read the selected file.',
            };
            worker.onmessage?.({ data: res } as MessageEvent<Sha256WorkerResponse>);
            return;
          }
          const ab = await req.file.arrayBuffer();
          if (state.terminated) return;
          const sha256 = await sha256Hex(new Uint8Array(ab));
          const res: Sha256WorkerResponse = { id: req.id, ok: true, sha256 };
          worker.onmessage?.({ data: res } as MessageEvent<Sha256WorkerResponse>);
        };

        if (options?.delayMs) {
          window.setTimeout(() => void run(), options.delayMs);
        } else {
          void run();
        }
      },
      terminate() {
        state.terminated = true;
      },
    };
    return worker;
  };
}

describe('VerifyDownloadDialog', () => {
  it('verifies a matching fixture file locally with exact copy, disclaimer, and zero network requests', async () => {
    const fetchSpy = vi.spyOn(globalThis, 'fetch');
    const onClose = vi.fn();

    render(
      <VerifyDownloadDialog
        open
        onClose={onClose}
        metadata={TEST_METADATA}
        workerFactory={createRealCryptoWorkerFactory()}
        browserSupported
      />
    );

    const input = screen.getByLabelText(/select jettkit installer/i) as HTMLInputElement;
    const file = new File([FIXTURE_BYTES], 'JettKit-Setup-1.0.0-rc.4-x64.exe');
    fireEvent.change(input, { target: { files: [file] } });

    expect(
      await screen.findByText('Your file matches the published JettKit release.')
    ).toBeInTheDocument();
    expect(
      screen.getByText(
        'A matching checksum does not verify the publisher or guarantee the file is safe.'
      )
    ).toBeInTheDocument();
    expect(screen.getByText(/JettKit-Setup-1\.0\.0-rc\.4-x64\.exe · 8 B/)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Try another file' })).toBeInTheDocument();
    expect(fetchSpy).not.toHaveBeenCalled();

    fetchSpy.mockRestore();
  });

  it('detects a 1-byte modified file and shows exact mismatch copy with official release link', async () => {
    render(
      <VerifyDownloadDialog
        open
        onClose={vi.fn()}
        metadata={TEST_METADATA}
        workerFactory={createRealCryptoWorkerFactory()}
        browserSupported
      />
    );

    const input = screen.getByLabelText(/select jettkit installer/i);
    const tampered = new File([ONE_BYTE_CHANGED], 'JettKit-Tampered.exe');
    fireEvent.change(input, { target: { files: [tampered] } });

    expect(
      await screen.findByText(
        'This file does not match the published release. Do not run it. Download a fresh copy from the official release page.'
      )
    ).toBeInTheDocument();

    const releaseLink = screen.getByRole('link', { name: /official release page/i });
    expect(releaseLink).toHaveAttribute('href', TEST_METADATA.releasePageUrl);
    expect(screen.getByRole('button', { name: 'Try another file' })).toBeInTheDocument();
  });

  it('refuses to verify and never declares match when reference checksum is invalid', () => {
    const invalidMeta: ReleaseMetadata = {
      ...RELEASE_METADATA,
      sha256: 'not-a-valid-64-hex-checksum',
    };

    render(
      <VerifyDownloadDialog
        open
        onClose={vi.fn()}
        metadata={invalidMeta}
        workerFactory={createRealCryptoWorkerFactory()}
        browserSupported
      />
    );

    expect(
      screen.getByText(/Official reference checksum is unavailable or invalid/i)
    ).toBeInTheDocument();
    expect(
      screen.queryByText('Your file matches the published JettKit release.')
    ).not.toBeInTheDocument();
  });

  it('rejects empty and oversized files before spawning a worker', async () => {
    const spawned: Array<{ terminated: boolean }> = [];
    render(
      <VerifyDownloadDialog
        open
        onClose={vi.fn()}
        metadata={TEST_METADATA}
        workerFactory={createRealCryptoWorkerFactory({
          onSpawn: (s) => spawned.push(s),
        })}
        browserSupported
        maxFileSizeBytes={4}
      />
    );

    const input = screen.getByLabelText(/select jettkit installer/i);

    const emptyFile = new File([], 'empty.exe');
    fireEvent.change(input, { target: { files: [emptyFile] } });
    expect(await screen.findByText(/file is empty/i)).toBeInTheDocument();
    expect(spawned).toHaveLength(0);

    fireEvent.click(screen.getByRole('button', { name: 'Try another file' }));

    const bigFile = new File([FIXTURE_BYTES], 'oversized.exe');
    fireEvent.change(input, { target: { files: [bigFile] } });
    expect(await screen.findByText(/file is too large/i)).toBeInTheDocument();
    expect(spawned).toHaveLength(0);
  });

  it('terminates previous worker on rapid file switch and shows only the latest file result', async () => {
    const spawned: Array<{ terminated: boolean }> = [];
    render(
      <VerifyDownloadDialog
        open
        onClose={vi.fn()}
        metadata={TEST_METADATA}
        workerFactory={createRealCryptoWorkerFactory({
          delayMs: 30,
          onSpawn: (s) => spawned.push(s),
        })}
        browserSupported
      />
    );

    const input = screen.getByLabelText(/select jettkit installer/i);
    const badFile = new File([ONE_BYTE_CHANGED], 'bad.exe');
    const goodFile = new File([FIXTURE_BYTES], 'good.exe');

    fireEvent.change(input, { target: { files: [badFile] } });
    expect(screen.getByText(/Checking file locally/i)).toBeInTheDocument();
    expect(spawned).toHaveLength(1);

    fireEvent.change(input, { target: { files: [goodFile] } });
    expect(spawned).toHaveLength(2);
    expect(spawned[0].terminated).toBe(true);

    expect(
      await screen.findByText('Your file matches the published JettKit release.')
    ).toBeInTheDocument();
    expect(screen.getByText(/good\.exe/)).toBeInTheDocument();
  });

  it('cancels active worker on close, returns focus, and resets cleanly on reopen', async () => {
    const spawned: Array<{ terminated: boolean }> = [];
    const triggerRef = createRef<HTMLButtonElement>();

    const { rerender } = render(
      <>
        <button ref={triggerRef} type="button">
          Verify download
        </button>
        <VerifyDownloadDialog
          open
          onClose={vi.fn()}
          returnFocusRef={triggerRef}
          metadata={TEST_METADATA}
          workerFactory={createRealCryptoWorkerFactory({
            delayMs: 200,
            onSpawn: (s) => spawned.push(s),
          })}
          browserSupported
        />
      </>
    );

    const input = screen.getByLabelText(/select jettkit installer/i);
    fireEvent.change(input, {
      target: { files: [new File([FIXTURE_BYTES], 'installer.exe')] },
    });
    expect(spawned).toHaveLength(1);
    expect(spawned[0].terminated).toBe(false);

    rerender(
      <>
        <button ref={triggerRef} type="button">
          Verify download
        </button>
        <VerifyDownloadDialog
          open={false}
          onClose={vi.fn()}
          returnFocusRef={triggerRef}
          metadata={TEST_METADATA}
          workerFactory={createRealCryptoWorkerFactory({
            delayMs: 200,
            onSpawn: (s) => spawned.push(s),
          })}
          browserSupported
        />
      </>
    );

    expect(spawned[0].terminated).toBe(true);
    expect(document.activeElement).toBe(triggerRef.current);

    rerender(
      <>
        <button ref={triggerRef} type="button">
          Verify download
        </button>
        <VerifyDownloadDialog
          open
          onClose={vi.fn()}
          returnFocusRef={triggerRef}
          metadata={TEST_METADATA}
          workerFactory={createRealCryptoWorkerFactory()}
          browserSupported
        />
      </>
    );

    await waitFor(() => {
      expect(screen.getByRole('button', { name: 'Browse files' })).toBeInTheDocument();
    });
  });

  it('handles read errors and unsupported browser states cleanly', async () => {
    const { rerender } = render(
      <VerifyDownloadDialog
        open
        onClose={vi.fn()}
        metadata={TEST_METADATA}
        workerFactory={createRealCryptoWorkerFactory({ forceReadError: true })}
        browserSupported
      />
    );

    const input = screen.getByLabelText(/select jettkit installer/i);
    fireEvent.change(input, {
      target: { files: [new File([FIXTURE_BYTES], 'unreadable.exe')] },
    });
    expect(
      await screen.findByText(/Could not read the selected file/i)
    ).toBeInTheDocument();

    rerender(
      <VerifyDownloadDialog
        open
        onClose={vi.fn()}
        metadata={TEST_METADATA}
        workerFactory={createRealCryptoWorkerFactory()}
        browserSupported={false}
      />
    );

    // Reopen to re-initialize state under unsupported browser
    rerender(
      <VerifyDownloadDialog
        open={false}
        onClose={vi.fn()}
        metadata={TEST_METADATA}
        workerFactory={createRealCryptoWorkerFactory()}
        browserSupported={false}
      />
    );
    rerender(
      <VerifyDownloadDialog
        open
        onClose={vi.fn()}
        metadata={TEST_METADATA}
        workerFactory={createRealCryptoWorkerFactory()}
        browserSupported={false}
      />
    );

    expect(
      screen.getByText(/Your browser does not support local SHA-256 verification/i)
    ).toBeInTheDocument();
  });

  it('opens Manual verification accordion with dynamic release command and never interpolates user filename', async () => {
    const user = userEvent.setup();
    render(
      <VerifyDownloadDialog
        open
        onClose={vi.fn()}
        metadata={TEST_METADATA}
        workerFactory={createRealCryptoWorkerFactory()}
        browserSupported
      />
    );

    const input = screen.getByLabelText(/select jettkit installer/i);
    fireEvent.change(input, {
      target: {
        files: [new File([FIXTURE_BYTES], 'evil;Remove-Item.exe')],
      },
    });
    await screen.findByText('Your file matches the published JettKit release.');

    const trigger = screen.getByRole('button', { name: /Manual verification/i });
    await user.click(trigger);

    expect(
      screen.getByText(
        `Get-FileHash .\\${TEST_METADATA.installerFileName} -Algorithm SHA256`
      )
    ).toBeInTheDocument();
    expect(
      screen.queryByText(/Get-FileHash.*Remove-Item/i)
    ).not.toBeInTheDocument();
  });
});
