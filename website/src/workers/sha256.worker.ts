/// <reference lib="webworker" />

export interface Sha256WorkerRequest {
  readonly id: number;
  readonly file: File;
  readonly maxBytes: number;
}

export type Sha256WorkerResponse =
  | { readonly id: number; readonly ok: true; readonly sha256: string }
  | {
      readonly id: number;
      readonly ok: false;
      readonly code: 'unsupported' | 'empty' | 'too_large' | 'read_error';
      readonly message: string;
    };

function bufferToHex(buffer: ArrayBuffer): string {
  const bytes = new Uint8Array(buffer);
  let hex = '';
  for (let i = 0; i < bytes.length; i += 1) {
    hex += bytes[i].toString(16).padStart(2, '0');
  }
  return hex;
}

self.onmessage = async (event: MessageEvent<Sha256WorkerRequest>) => {
  const { id, file, maxBytes } = event.data;

  if (!self.crypto || !self.crypto.subtle) {
    const res: Sha256WorkerResponse = {
      id,
      ok: false,
      code: 'unsupported',
      message: 'Web Crypto API is not available in this browser.',
    };
    self.postMessage(res);
    return;
  }

  if (!file || file.size <= 0) {
    const res: Sha256WorkerResponse = {
      id,
      ok: false,
      code: 'empty',
      message: 'The selected file is empty.',
    };
    self.postMessage(res);
    return;
  }

  if (file.size > maxBytes) {
    const res: Sha256WorkerResponse = {
      id,
      ok: false,
      code: 'too_large',
      message: 'The selected file exceeds the maximum allowed size.',
    };
    self.postMessage(res);
    return;
  }

  try {
    const arrayBuffer = await file.arrayBuffer();
    const digest = await self.crypto.subtle.digest('SHA-256', arrayBuffer);
    const sha256 = bufferToHex(digest);
    const res: Sha256WorkerResponse = { id, ok: true, sha256 };
    self.postMessage(res);
  } catch {
    const res: Sha256WorkerResponse = {
      id,
      ok: false,
      code: 'read_error',
      message: 'Could not read the selected file.',
    };
    self.postMessage(res);
  }
};
