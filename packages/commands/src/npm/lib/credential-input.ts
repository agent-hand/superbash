// 共通側が stdin の 1 行の JSON で渡す資格情報の文字列を受ける口（内部）。
// 読んだ内容・ token は log・error・例外の message に出さない。
// absent の時に host の認証や旧い経路へ切り替える判断はここではしない。

import fs from 'node:fs';

const DEFAULT_TIMEOUT_MS = 10 * 1000;
const DEFAULT_MAX_BYTES = 64 * 1024;

/**
 * stdin から資格情報の文字列を受ける。
 * @param {{ stream?: NodeJS.ReadableStream & { isTTY?: boolean }, fd?: number, timeoutMs?: number, maxBytes?: number }} [opt]
 * @returns {Promise<{ state: 'absent' } | { state: 'present', text: string } | { state: 'unreadable', reason: 'timeout' | 'too_large' | 'read_error' | 'tty' }>}
 */
async function receiveCredentialInput({
  stream = process.stdin,
  fd = 0,
  timeoutMs = DEFAULT_TIMEOUT_MS,
  maxBytes = DEFAULT_MAX_BYTES,
} = {}) {
  let st;
  try {
    st = fs.fstatSync(fd);
  } catch {
    return { state: 'absent' };
  }
  if (stream.isTTY) return { state: 'unreadable', reason: 'tty' };
  if (!(st.isFIFO() || st.isSocket() || st.isFile())) return { state: 'absent' };
  return readBounded(stream, timeoutMs, maxBytes);
}

function readBounded(stream, timeoutMs, maxBytes) {
  return new Promise((resolve) => {
    const chunks = [];
    let size = 0;
    let settled = false;
    const timer = setTimeout(() => finish('timeout'), timeoutMs);
    timer.unref();

    function detach() {
      clearTimeout(timer);
      stream.removeListener('data', onData);
      stream.removeListener('end', onEnd);
      stream.removeListener('error', onError);
      stream.removeListener('close', onEnd);
    }

    function finish(kind) {
      if (settled) return;
      settled = true;
      detach();
      if (typeof stream.pause === 'function') stream.pause();
      if (kind !== 'present' && typeof stream.unref === 'function') stream.unref();
      if (kind === 'present') resolve({ state: 'present', text: Buffer.concat(chunks).toString('utf8') });
      else if (kind === 'timeout') resolve({ state: 'unreadable', reason: 'timeout' });
      else if (kind === 'too_large') resolve({ state: 'unreadable', reason: 'too_large' });
      else resolve({ state: 'unreadable', reason: 'read_error' });
    }

    function onData(chunk) {
      const b = Buffer.isBuffer(chunk) ? chunk : Buffer.from(String(chunk));
      size += b.length;
      if (size > maxBytes) {
        finish('too_large');
        return;
      }
      chunks.push(b);
    }

    function onEnd() {
      finish('present');
    }

    function onError() {
      finish('read_error');
    }

    stream.on('data', onData);
    stream.on('end', onEnd);
    stream.on('error', onError);
    stream.on('close', onEnd);
    if (typeof stream.resume === 'function') stream.resume();
  });
}

export { receiveCredentialInput };
