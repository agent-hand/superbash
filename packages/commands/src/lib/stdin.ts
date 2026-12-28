// 秘密の値を argv・env に載せずに受けるための stdin の読み取り。
// 端末からの入力は受けない（pipe か file だけ）。上限を超えたら使い方の誤りにする。

import { UsageError } from './errors.ts';

/** stdin を最後まで読んで文字列で返す（UTF-8）。 */
export async function readStdinText(stream: NodeJS.ReadableStream & { isTTY?: boolean } = process.stdin, maxBytes = 64 * 1024): Promise<string> {
  if (stream.isTTY) throw new UsageError('値は stdin で渡す（端末からの入力は受けない）');
  const chunks: Buffer[] = [];
  let size = 0;
  for await (const chunk of stream) {
    const b = Buffer.isBuffer(chunk) ? chunk : Buffer.from(String(chunk), 'utf8');
    size += b.length;
    if (size > maxBytes) throw new UsageError(`stdin の入力が大きすぎる（上限 ${maxBytes} byte）`);
    chunks.push(b);
  }
  return Buffer.concat(chunks).toString('utf8');
}
