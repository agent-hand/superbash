// npm の資格情報登録（#49。仕様 docs/specs/npm-credential-registration.md の 5〜6 章）。
// - 1 回の起動で、stdin の 1 行の JSON（RegistrationRequest）を受け、RegistrationStep を 1 つ返して終わる。段階は context.phase で持ち越す。
// - 接続先は registry.ts の正規の registry だけ。npm CLI は起こさず、host の npm の設定（.npmrc・env の token）は読まない。
// - file を作らない。秘密（session token・password・OTP の結果・GAT）は、仕様 5.6 の置き場（context・credentials・registry への要求）の他へ書かない。
// - 公式の実装で確かめた点（npm CLI 12.2.3・npm-profile 13.0.2・npm-registry-fetch 20.0.1。npm 12.2.3 の同梱の npm-profile は 13.0.1 で、lib/index.js は 13.0.2 と差分が無い）:
//   OTP は header `npm-otp`（body には入れない）。session token は `authorization: Bearer`。
//   EOTP は、401 で `www-authenticate` に otp がある時、または header が無く body が /one-time pass/ に合う時。
//   doneUrl は GET。200 は token が要る。202 は retry-after（秒）。他は失敗。

import { randomBytes as nodeRandomBytes } from 'node:crypto';
import { EXIT } from '../../lib/errors.ts';
import { readStdinText } from '../../lib/stdin.ts';
import { NPM_REGISTRY, officialUrl } from './registry.ts';

export interface RegisterCtx {
  stderr: { write(s: string): unknown };
  addSecret: (v: unknown) => void;
}

/** 試験での注入の口（関数の引数だけ。argv・env・設定からは変えられない）。 */
export interface RegisterDeps {
  fetch?: (input: string, init?: any) => Promise<any>;
  now?: () => Date;
  randomBytes?: (len: number) => Uint8Array;
  readInput?: () => Promise<string>;
}

type Reason =
  | 'bad_request'
  | 'login_start_failed'
  | 'url_invalid'
  | 'login_poll_failed'
  | 'selection_invalid'
  | 'issue_failed'
  | 'otp_unsupported'
  | 'otp_failed'
  | 'issue_mismatch';

type Out = { exitCode: number; result: Record<string, unknown> };

interface Issue {
  name: string;
  packages?: string[];
  scopes?: string[];
  packages_and_scopes_permission: string;
  expires: number;
}

interface Reply {
  status: number;
  headers: { get(name: string): string | null };
  text: string;
  json: any;
}

const PERMISSION = 'read-write';
const EXPIRES = ['7', '30', '90'];
const RETRY_MIN_MS = 1000;
const RETRY_MAX_MS = 30000;
const HTTP_TIMEOUT_MS = 15000;
const MAX_REPLY_CHARS = 256 * 1024;
const DAY_MS = 86_400_000;
const NAME_PREFIX = 'superbash-';
const NAME_RE = /^superbash-[0-9a-f]{16}$/;
// npm の名前の形（小文字だけ。先頭は . と _ で無い）。
const PART = '[a-z0-9~-][a-z0-9._~-]*';
const PACKAGE_RE = new RegExp(`^(?:@${PART}/)?${PART}$`);
const SCOPE_RE = new RegExp(`^@${PART}$`);
const MAX_NAME_LENGTH = 214;

const isObj = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const isText = (v: unknown): v is string => typeof v === 'string' && v !== '';
const onlyKeys = (o: Record<string, unknown>, keys: string[]) => Object.keys(o).every((k) => keys.includes(k));
const failed = (reason: Reason, exitCode: number = EXIT.OK): Out => ({ exitCode, result: { kind: 'failed', reason } });

function targetOk(type: unknown, name: unknown): name is string {
  if (typeof name !== 'string' || name.length > MAX_NAME_LENGTH) return false;
  if (type === 'package') return PACKAGE_RE.test(name);
  if (type === 'scope') return SCOPE_RE.test(name);
  return false;
}

/** context.issue を検査して、決めた key だけの object にする。合わない時は null。 */
function issueOf(v: unknown): Issue | null {
  if (!isObj(v)) return null;
  if (!onlyKeys(v, ['name', 'packages', 'scopes', 'packages_and_scopes_permission', 'expires'])) return null;
  if (typeof v.name !== 'string' || !NAME_RE.test(v.name)) return null;
  if (v.packages_and_scopes_permission !== PERMISSION) return null;
  if (typeof v.expires !== 'number' || !EXPIRES.includes(String(v.expires))) return null;
  const one = (list: unknown, type: string): string | null => (Array.isArray(list) && list.length === 1 && targetOk(type, list[0]) ? list[0] : null);
  const hasP = v.packages !== undefined;
  const hasS = v.scopes !== undefined;
  if (hasP === hasS) return null;
  const target = hasP ? one(v.packages, 'package') : one(v.scopes, 'scope');
  if (target === null) return null;
  return { name: v.name, ...(hasP ? { packages: [target] } : { scopes: [target] }), packages_and_scopes_permission: PERMISSION, expires: v.expires };
}

/** 202 の retry-after（秒）から待ち時間を決める（無い・0 以下・数で無い時は 1000。1000〜30000 へ丸める）。 */
function retryAfterMs(reply: Reply): number {
  const h = (reply.headers.get('retry-after') ?? '').trim();
  if (!/^\d+(\.\d+)?$/.test(h)) return RETRY_MIN_MS;
  const ms = Number(h) * 1000;
  if (!Number.isFinite(ms) || ms <= 0) return RETRY_MIN_MS;
  return Math.min(RETRY_MAX_MS, Math.max(RETRY_MIN_MS, Math.round(ms)));
}

/** npm-registry-fetch の check-response と同じ条件で、OTP の要求（EOTP）かを見る。 */
function isOtpChallenge(reply: Reply): boolean {
  if (reply.status !== 401) return false;
  const h = reply.headers.get('www-authenticate');
  if (h) return h.split(/,\s*/).map((s) => s.toLowerCase()).includes('otp');
  return /one-time pass/.test(reply.text);
}

const selectScreen = () => ({
  title: 'npm Token の対象と期限',
  fields: [
    { name: 'targetType', label: '対象の種類', type: 'select', required: true, options: [{ value: 'package', label: '1 つの package' }, { value: 'scope', label: '1 つの @scope' }] },
    { name: 'targetName', label: 'package の名前（name か @scope/name）、または @scope', type: 'text', required: true },
    { name: 'permission', label: '権限', type: 'select', required: true, options: [{ value: PERMISSION, label: 'Read and write (publish and stage)' }] },
    { name: 'expires', label: '期限（日数）', type: 'select', required: true, options: EXPIRES.map((d) => ({ value: d, label: `${d} 日` })) },
  ],
});

const reauthScreen = () => ({
  title: 'npm パスワードの再入力',
  fields: [{ name: 'password', label: 'npm のパスワード', type: 'password', required: true }],
});

export async function credentialRegister(_values: unknown, ctx: RegisterCtx, deps: RegisterDeps = {}): Promise<Out> {
  const doFetch = deps.fetch ?? ((input: string, init?: any) => globalThis.fetch(input, init));
  const now = deps.now ?? (() => new Date());
  const randomBytes = deps.randomBytes ?? ((len: number) => nodeRandomBytes(len));
  const readInput = deps.readInput ?? (() => readStdinText());
  const registryHost = new URL(NPM_REGISTRY).host;

  /** 公式の host（https）へだけ要求する。届かない・読めない時は null。redirect は追わない。 */
  async function call(method: 'GET' | 'POST', url: URL, opt: { bearer?: string; otp?: string; body?: unknown; authType?: string } = {}): Promise<Reply | null> {
    if (officialUrl(url.href) === null) return null;
    const headers: Record<string, string> = { accept: 'application/json' };
    if (opt.body !== undefined) headers['content-type'] = 'application/json';
    if (opt.authType) headers['npm-auth-type'] = opt.authType;
    // session token は registry の host へだけ付ける（npm-registry-fetch の getAuth が registry ごとに引くのと同じ）。
    if (opt.bearer && url.host === registryHost) headers.authorization = `Bearer ${opt.bearer}`;
    if (opt.otp) headers['npm-otp'] = opt.otp;
    try {
      const res = await doFetch(url.href, {
        method,
        headers,
        body: opt.body === undefined ? undefined : JSON.stringify(opt.body),
        redirect: 'manual',
        signal: AbortSignal.timeout(HTTP_TIMEOUT_MS),
      });
      const text = String(await res.text());
      if (text.length > MAX_REPLY_CHARS) return null;
      let json: any = null;
      try {
        json = JSON.parse(text);
      } catch {
        // JSON で無い応答
      }
      return { status: res.status, headers: res.headers, text, json };
    } catch {
      return null;
    }
  }

  /** S1: Web ログインを始める。 */
  async function begin(): Promise<Out> {
    const reply = await call('POST', new URL('-/v1/login', NPM_REGISTRY), { body: {}, authType: 'web' });
    if (!reply || reply.status !== 200 || !isObj(reply.json)) return failed('login_start_failed');
    const loginUrl = officialUrl(reply.json.loginUrl);
    const doneUrl = officialUrl(reply.json.doneUrl);
    if (!loginUrl || !doneUrl) return failed('url_invalid');
    return {
      exitCode: EXIT.OK,
      result: { kind: 'interaction', url: loginUrl.href, wait: { type: 'poll', retryAfterMs: RETRY_MIN_MS }, context: { phase: 'login', doneUrl: doneUrl.href } },
    };
  }

  /** doneUrl を 1 回読む。202 は待ち、200 で token があれば token、他は null。 */
  async function pollDone(doneUrl: URL, bearer?: string): Promise<{ pending: number } | { token: string } | null> {
    const reply = await call('GET', doneUrl, { bearer });
    if (!reply) return null;
    if (reply.status === 202) return { pending: retryAfterMs(reply) };
    if (reply.status === 200 && isObj(reply.json) && isText(reply.json.token)) {
      ctx.addSecret(reply.json.token);
      return { token: reply.json.token };
    }
    return null;
  }

  /** S4・S5: 発行の要求を 1 回送り、結果を照合する。otp がある時は再送（header npm-otp）。 */
  async function issueToken(session: string, issue: Issue, password: string, otp?: string): Promise<Out> {
    const before = now().getTime();
    const target = (issue.packages ?? issue.scopes ?? [])[0];
    const body: Record<string, unknown> = { name: issue.name, password };
    if (issue.packages) body.packages = issue.packages;
    else body.scopes = issue.scopes;
    body.packages_and_scopes_permission = issue.packages_and_scopes_permission;
    body.expires = issue.expires;
    const reply = await call('POST', new URL('-/npm/v1/tokens', NPM_REGISTRY), { bearer: session, otp, body });
    if (!reply) return failed('issue_failed');
    if (isOtpChallenge(reply)) {
      if (otp !== undefined) return failed('otp_failed');
      const b = isObj(reply.json) ? reply.json : {};
      if (!isText(b.authUrl) || !isText(b.doneUrl)) return failed('otp_unsupported');
      const authUrl = officialUrl(b.authUrl);
      const doneUrl = officialUrl(b.doneUrl);
      if (!authUrl || !doneUrl) return failed('url_invalid');
      return {
        exitCode: EXIT.OK,
        result: {
          kind: 'interaction',
          url: authUrl.href,
          wait: { type: 'poll', retryAfterMs: RETRY_MIN_MS },
          context: { phase: 'otp', session, issue, reauth: { password }, doneUrl: doneUrl.href },
        },
      };
    }
    if (reply.status < 200 || reply.status > 299 || !isObj(reply.json)) return failed('issue_failed');
    const b = reply.json;
    if (!isText(b.token)) return failed('issue_failed');
    ctx.addSecret(b.token);
    // 対象・権限の照合（N-2）。項目が無い時に使える公式の読取りの確認の経路は実証できていないので、無い時も未登録にする。
    const same = (v: unknown, want: string[]) => Array.isArray(v) && v.length === want.length && v.every((x, i) => x === want[i]);
    const none = (v: unknown) => v === undefined || v === null || (Array.isArray(v) && v.length === 0);
    const targetSame = issue.packages ? same(b.packages, issue.packages) && none(b.scopes) : same(b.scopes, issue.scopes ?? []) && none(b.packages);
    if (!targetSame || b.packages_and_scopes_permission !== PERMISSION) return failed('issue_mismatch');
    if (b.packages_all === true || b.bypass_2fa === true || !none(b.orgs)) return failed('issue_mismatch');
    // 期限: 応答の値を優先し、無い時は「発行の要求の前の時刻＋要求の日数」。null・無期限は作らない。
    let expiresMs: number;
    if (b.expires === undefined || b.expires === null) {
      expiresMs = before + issue.expires * DAY_MS;
    } else {
      const t = typeof b.expires === 'string' ? Date.parse(b.expires) : NaN;
      if (!Number.isFinite(t) || t <= before || t > before + (issue.expires + 1) * DAY_MS) return failed('issue_mismatch');
      expiresMs = t;
    }
    if (!Number.isFinite(expiresMs)) return failed('issue_failed');
    return {
      exitCode: EXIT.OK,
      result: {
        kind: 'completed',
        target,
        credentials: {
          kind: 'granular',
          registry: NPM_REGISTRY,
          token: b.token,
          targetType: issue.packages ? 'package' : 'scope',
          targetName: target,
          permission: PERMISSION,
          expiresInDays: issue.expires,
          expiresAt: new Date(expiresMs).toISOString(),
        },
      },
    };
  }

  // --- stdin の検査（RegistrationRequest で無い時は、要求を送らず 0 で無い終了 code。5.7） ---
  const raw = (await readInput()).replace(/\r?\n$/, '');
  if (raw === '' || /[\r\n]/.test(raw)) return failed('bad_request', EXIT.USAGE);
  let req: unknown;
  try {
    req = JSON.parse(raw);
  } catch {
    return failed('bad_request', EXIT.USAGE);
  }
  if (!isObj(req)) return failed('bad_request', EXIT.USAGE);

  if (req.op === 'begin') {
    const c = req.context;
    if (!isObj(req.input) || !isObj(c) || !isText(c.registrationId) || !isText(c.state)) return failed('bad_request', EXIT.USAGE);
    // 初期画面に欄は無い（4 章）。値が来た時は受けない。
    if (Object.keys(req.input).length !== 0) return failed('bad_request');
    return begin();
  }
  if (req.op !== 'resume') return failed('bad_request', EXIT.USAGE);
  const event = req.event;
  if (!isObj(event) || !('context' in req)) return failed('bad_request', EXIT.USAGE);
  if (event.type === 'input' ? !isObj(event.values) : event.type === 'callback' ? !isObj(event.params) : event.type !== 'poll') {
    return failed('bad_request', EXIT.USAGE);
  }

  // --- 段階（5.1 の表に無い組合せは failed。registry へ要求しない） ---
  const c = req.context;
  if (!isObj(c)) return failed('bad_request');
  if (isObj(c.reauth)) ctx.addSecret(c.reauth.password);
  ctx.addSecret(c.session);
  const values = event.type === 'input' ? (event.values as Record<string, unknown>) : null;
  if (values) ctx.addSecret(values.password);

  if (c.phase === 'login') {
    if (event.type !== 'poll' || !onlyKeys(c, ['phase', 'doneUrl'])) return failed('bad_request');
    const doneUrl = officialUrl(c.doneUrl);
    if (!doneUrl) return failed('bad_request');
    const got = await pollDone(doneUrl);
    if (!got) return failed('login_poll_failed');
    if ('pending' in got) return { exitCode: EXIT.OK, result: { kind: 'pending', retryAfterMs: got.pending, context: { phase: 'login', doneUrl: doneUrl.href } } };
    return { exitCode: EXIT.OK, result: { kind: 'input', screen: selectScreen(), context: { phase: 'select', session: got.token } } };
  }

  if (c.phase === 'select') {
    if (!values || !onlyKeys(c, ['phase', 'session']) || !isText(c.session)) return failed('bad_request');
    if (!onlyKeys(values, ['targetType', 'targetName', 'permission', 'expires'])) return failed('selection_invalid');
    const { targetType, targetName, permission, expires } = values;
    if (!targetOk(targetType, targetName)) return failed('selection_invalid');
    if (permission !== PERMISSION || typeof expires !== 'string' || !EXPIRES.includes(expires)) return failed('selection_invalid');
    const name = NAME_PREFIX + Buffer.from(randomBytes(8)).toString('hex');
    const issue = issueOf({
      name,
      ...(targetType === 'package' ? { packages: [targetName] } : { scopes: [targetName] }),
      packages_and_scopes_permission: PERMISSION,
      expires: Number(expires),
    });
    if (!issue) return failed('selection_invalid');
    return { exitCode: EXIT.OK, result: { kind: 'input', screen: reauthScreen(), context: { phase: 'reauth', session: c.session, issue } } };
  }

  if (c.phase === 'reauth') {
    if (!values || !onlyKeys(c, ['phase', 'session', 'issue']) || !isText(c.session)) return failed('bad_request');
    const issue = issueOf(c.issue);
    if (!issue || !onlyKeys(values, ['password']) || !isText(values.password)) return failed('bad_request');
    return issueToken(c.session, issue, values.password);
  }

  if (c.phase === 'otp') {
    if (event.type !== 'poll' || !onlyKeys(c, ['phase', 'session', 'issue', 'reauth', 'doneUrl']) || !isText(c.session)) return failed('bad_request');
    const issue = issueOf(c.issue);
    const doneUrl = officialUrl(c.doneUrl);
    if (!issue || !doneUrl || !isObj(c.reauth) || !onlyKeys(c.reauth, ['password']) || !isText(c.reauth.password)) return failed('bad_request');
    const got = await pollDone(doneUrl, c.session);
    if (!got) return failed('otp_failed');
    if ('pending' in got) {
      return {
        exitCode: EXIT.OK,
        result: { kind: 'pending', retryAfterMs: got.pending, context: { phase: 'otp', session: c.session, issue, reauth: { password: c.reauth.password }, doneUrl: doneUrl.href } },
      };
    }
    // 同じ発行の要求を、OTP の結果を付けて 1 回だけ再送する。この後の応答に context は入れない。
    return issueToken(c.session, issue, c.reauth.password, got.token);
  }

  return failed('bad_request');
}
