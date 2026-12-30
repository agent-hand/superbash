// gitea の token を project scope に登録する入口（#43）。
// - token は stdin で受ける（argv・env に載せない）。出力に出さない。
// - --stdin-json の時は、stdin の 1 行の JSON（{ url, token }）で url も受ける（登録画面の送信の形）。
// - 保存先・scope は Superbash の server が渡す env で決まる（credential.ts）。無い時・型に合わない時は拒否する。
// - Gitea の API は呼ばない（token の検証はしない。保存だけ）。

import { CredentialError } from '../../lib/credentials.ts';
import { EXIT, EnvError, UsageError } from '../../lib/errors.ts';
import { readStdinText } from '../../lib/stdin.ts';
import { registerProjectToken } from './credential.ts';

type Env = Record<string, string | undefined>;
interface RegisterCtx {
  env: Env;
  addSecret(v: unknown): void;
}

/** url から接続先（protocol と host。host は port 付き）を取り出す。 */
export function targetOf(url: unknown): { protocol: string; host: string } {
  if (typeof url !== 'string' || url === '') throw new UsageError('--url が無い');
  let u: URL;
  try {
    u = new URL(url);
  } catch {
    throw new UsageError('--url が URL の形でない');
  }
  if (u.protocol !== 'http:' && u.protocol !== 'https:') throw new UsageError('--url は http か https');
  if (u.username !== '' || u.password !== '') throw new UsageError('--url に認証情報を入れない');
  if (u.host === '') throw new UsageError('--url に host が無い');
  return { protocol: u.protocol.slice(0, -1), host: u.host };
}

/** token の形を確かめる。誤りの message に値は入れない。 */
function checkToken(token: string): string {
  if (token === '') throw new UsageError('token が空（stdin で渡す）');
  // 空白・制御文字を含む値は token として受けない（複数行の貼り付けなどの取り違えを防ぐ）。
  if (/[\s\u0000-\u001f\u007f]/.test(token)) throw new UsageError('token に空白・改行・制御文字は使えない');
  return token;
}

/** stdin の内容から token を取り出す（末尾の改行 1 つだけ落とす）。形が不正なら使い方の誤り。 */
export function tokenOf(text: string): string {
  return checkToken(text.replace(/\r?\n$/, ''));
}

/**
 * stdin の 1 行の JSON（{ url, token }）を読む。誤りの message に入力の内容は入れない。
 * token が取れた時は、形の検査より先に addSecret へ渡す。
 */
export function jsonInputOf(text: string, addSecret: (v: unknown) => void = () => {}): { url: unknown; token: string } {
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    throw new UsageError('stdin が JSON の形でない');
  }
  if (parsed === null || typeof parsed !== 'object' || Array.isArray(parsed)) {
    throw new UsageError('stdin の JSON は object（url と token）');
  }
  const input = parsed as Record<string, unknown>;
  if (typeof input.token === 'string' && input.token !== '') addSecret(input.token);
  for (const key of Object.keys(input)) {
    if (key !== 'url' && key !== 'token') throw new UsageError('stdin の JSON に url と token 以外の key がある');
  }
  if (typeof input.token !== 'string') throw new UsageError('stdin の JSON に token（string）が無い');
  return { url: input.url, token: input.token };
}

export async function credentialRegister(
  values: { url?: unknown; stdinJson?: unknown },
  ctx: RegisterCtx,
  readInput: () => Promise<string> = () => readStdinText(),
): Promise<{ exitCode: number; result: any }> {
  const json = values.stdinJson === true;
  if (json && values.url !== undefined && values.url !== '') {
    throw new UsageError('--stdin-json の時は --url を付けない（url は stdin の JSON で渡す）');
  }
  let target = json ? undefined : targetOf(values.url);
  const text = await readInput();
  // 形の検査より先に伏せる対象へ入れる（誤りの message に値が混ざっても出ないように）。
  const raw = text.replace(/\r?\n$/, '');
  if (raw !== '') ctx.addSecret(raw);
  let token: string;
  if (json) {
    const input = jsonInputOf(raw, (v) => ctx.addSecret(v));
    token = checkToken(input.token);
    target = targetOf(input.url);
  } else {
    token = tokenOf(text);
  }
  if (!target) throw new UsageError('--url が無い');
  const { protocol, host } = target;
  try {
    const status = await registerProjectToken(target, ctx.env, token);
    if (status.state !== 'ready') throw new EnvError(`登録した内容を確かめられない（${status.state}）`);
    return { exitCode: EXIT.OK, result: { ok: true, protocol, host, state: status.state } };
  } catch (e) {
    if (e instanceof CredentialError) throw new EnvError(`project の資格情報に ${host} の token を登録できない（${e.code}）: ${e.message}`);
    throw e;
  }
}
