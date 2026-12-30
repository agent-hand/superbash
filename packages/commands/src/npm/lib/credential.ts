// 登録済みの資格情報（共通側が stdin の 1 行の JSON で渡す typed credential）を npm publish に使うための内部の部品。
// 仕様: docs/specs/npm-credential-use.md（#106）の 3.4〜3.8・5 章。公開の引数・manifest は足さない。
// - 検査: 型・credentialRef・npmjs 固定の registry・権限・期限・対象と package の名前の一致。
// - 受渡し: Token は一時の dir の利用者設定 file だけに書き、npm には --userconfig の path を渡す（argv・env に載せない）。
// - 隔離: host の認証（env の Token・npm_config_ の認証と設定 file と registry）を npm に渡さない。
// error の文に stdin の内容・Token を入れない（項目の名前だけ）。

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { EnvError } from '../../lib/errors.ts';
import { readStdinText } from '../../lib/stdin.ts';

const NPMJS_REGISTRY = 'https://registry.npmjs.org/';
const CREDENTIAL_REF = 'npm';
const AUTH_KEY = '//registry.npmjs.org/:_authToken';
// 設定 file の 1 行に書く値。空白・改行・引用符・${ } の展開に当たる字を受けない（設定の行を足されないため）。
const TOKEN_RE = /^[A-Za-z0-9._~+\/=-]+$/;

function parseLoose(text) {
  try {
    return JSON.parse(String(text));
  } catch {
    return undefined;
  }
}

const isObject = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);

/** token を読めた時点で、他の出力より先に redactor へ足す（検査の結果に依らない）。 */
function registerTokenSecret(text, addSecret) {
  const v = parseLoose(text);
  const token = isObject(v) && isObject(v.credentials) ? v.credentials.token : undefined;
  if (typeof token === 'string') addSecret(token);
}

const invalid = (what) => ({ ok: false, code: 'credential_invalid', error: `資格情報の入力が型に合わない（${what}）。npm は起動していない` });

/**
 * stdin の文字列を検査する。通れば { ok: true, token }、通らなければ { ok: false, code, error }。
 * @param {string} text stdin の全体
 * @param {{ name: string | null, now: number }} opt name は package の manifest の名前、now は実行の時刻（ms）
 */
function checkCredential(text, { name, now }) {
  if (typeof text !== 'string' || !/^[^\r\n]+\n?$/.test(text)) return invalid('1 行の JSON で無い');
  const v = parseLoose(text);
  if (!isObject(v)) return invalid('JSON の object で無い');
  if (v.credentialRef !== CREDENTIAL_REF) return invalid('credentialRef');
  const c = v.credentials;
  if (!isObject(c)) return invalid('credentials');
  if (c.kind !== 'granular') return invalid('kind');
  if (c.registry !== NPMJS_REGISTRY) return invalid('registry');
  if (typeof c.token !== 'string' || c.token === '' || !TOKEN_RE.test(c.token)) return invalid('token');
  if (c.targetType !== 'package' && c.targetType !== 'scope') return invalid('targetType');
  if (typeof c.targetName !== 'string' || c.targetName === '') return invalid('targetName');
  if (c.targetType === 'scope' && (!c.targetName.startsWith('@') || c.targetName.includes('/'))) return invalid('targetName');
  if (c.permission !== 'read-write') return invalid('permission');
  if (typeof c.expiresAt !== 'string') return invalid('expiresAt');
  const expires = Date.parse(c.expiresAt);
  if (!Number.isFinite(expires)) return invalid('expiresAt');
  if (expires <= now) return { ok: false, code: 'credential_expired', error: '資格情報の期限が過ぎている。npm は起動していない' };
  const mismatch = (why) => ({ ok: false, code: 'target_mismatch', error: `資格情報の対象と package が一致しない（${why}）。npm は起動していない` });
  if (name === null) return mismatch('package の名前を読めない');
  if (c.targetType === 'package' ? name !== c.targetName : !name.startsWith(c.targetName + '/')) return mismatch('名前');
  return { ok: true, token: c.token };
}

// npm_config_ の後ろ（小文字・- は _）で、認証・設定 file・registry を指す物。
function isAuthConfigKey(key) {
  if (key === 'userconfig' || key === 'globalconfig' || key === 'cert' || key === 'key') return true;
  if (key.startsWith('/') || key.includes(':')) return true;
  return /registry|_auth|token|_password|username|email|otp|certfile|keyfile/.test(key);
}

/** npm へ渡す env。host の認証を npm に読ませる名前を除く（値は見ない）。 */
function isolatedEnv(env) {
  const out = {};
  for (const [k, v] of Object.entries(env)) {
    const low = k.toLowerCase();
    if (low === 'npm_token' || low === 'node_auth_token') continue;
    if (low.startsWith('npm_config_') && isAuthConfigKey(low.slice('npm_config_'.length).replace(/-/g, '_'))) continue;
    out[k] = v;
  }
  return out;
}

const SIGNALS = ['SIGINT', 'SIGTERM', 'SIGHUP'];

/**
 * 一時の dir（所有者だけ）に npm の設定を作る。cleanup() はどの終わり方でも呼ぶ（何度呼んでもよい）。
 * - npmrc: 固定の registry の _authToken の 1 項目だけ（publish 用）
 * - npmrc-empty: 空（ping 用。Token を渡さない）
 * - globalrc: 空（host の global の設定を読ませない）
 * - cwd/: npm の --prefix に渡す dir。npm は現行と同じ package の dir で起動するが、--prefix があると npm は
 *   project の設定（package の dir の .npmrc）をこの dir から探すので、package の .npmrc は読まれない。
 *   npm 11.13.0（@npmcli/config 10.8.1 の loadLocalPrefix）と合成の値で確かめた。他の版の npm では確かめていない
 */
function makeIsolation({ token, env }) {
  let dir;
  try {
    dir = fs.mkdtempSync(path.join(env.TMPDIR || os.tmpdir(), 'superbash-npm-'));
  } catch (e) {
    throw new EnvError(`一時の設定の dir を作れない（${e && e.code ? e.code : 'error'}）`);
  }
  let done = false;
  const onSignal = (sig) => {
    cleanup();
    process.kill(process.pid, sig);
  };
  function cleanup() {
    if (done) return;
    done = true;
    for (const s of SIGNALS) process.removeListener(s, onSignal);
    process.removeListener('exit', cleanup);
    fs.rmSync(dir, { recursive: true, force: true });
  }
  for (const s of SIGNALS) process.once(s, onSignal);
  process.once('exit', cleanup);
  try {
    fs.chmodSync(dir, 0o700);
    const userrc = path.join(dir, 'npmrc');
    const emptyrc = path.join(dir, 'npmrc-empty');
    const globalrc = path.join(dir, 'globalrc');
    const cwd = path.join(dir, 'cwd');
    fs.writeFileSync(userrc, `${AUTH_KEY}=${token}\n`, { mode: 0o600, flag: 'wx' });
    fs.writeFileSync(emptyrc, '', { mode: 0o600, flag: 'wx' });
    fs.writeFileSync(globalrc, '', { mode: 0o600, flag: 'wx' });
    fs.mkdirSync(cwd, { mode: 0o700 });
    fs.writeFileSync(path.join(cwd, 'package.json'), '{}\n', { mode: 0o600, flag: 'wx' });
    return {
      dir,
      cwd,
      env: isolatedEnv(env),
      publishArgs: ['--userconfig', userrc, '--globalconfig', globalrc, '--prefix', cwd],
      pingArgs: ['--userconfig', emptyrc, '--globalconfig', globalrc, '--prefix', cwd],
      cleanup,
    };
  } catch (e) {
    cleanup();
    throw new EnvError(`一時の設定を作れない（${e && e.code ? e.code : 'error'}）`);
  }
}

/**
 * 共通側が stdin に渡した資格情報の文字列を読む（内部の口。公開の引数では無い）。
 * stdin が pipe・socket・file の時だけ読む（空でも「渡された」として返し、検査で断る）。
 * stdin が無い（/dev/null）・端末の時は undefined を返し、葉は現行の動き（host の npm の設定）のままにする。
 * 既存の経路を止めない為の区別で、どちらへ寄せるかは仕様の U-1 の残りによる（ここでは決めない）。
 */
async function readCredentialInput(stream = process.stdin, fd = 0) {
  let st;
  try {
    st = fs.fstatSync(fd);
  } catch {
    return undefined;
  }
  if (!(st.isFIFO() || st.isSocket() || st.isFile())) return undefined;
  return readStdinText(stream);
}

export { NPMJS_REGISTRY, CREDENTIAL_REF, registerTokenSecret, checkCredential, isolatedEnv, makeIsolation, readCredentialInput };
