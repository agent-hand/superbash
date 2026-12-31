// gitea の資格情報の登録（#45）。docs/specs/gitea-credential-registration.md（第 4 版。直接 PAT）の 5 章・6 章の手順。
// - 入力は共通 I/F の RegistrationRequest、出力は RegistrationStep（docs/specs/credential-interface.md 5.4）。
// - begin は URL の検査と版の確認だけ。resume（input）で ID・password を受け、Token 発行 API を 1 回だけ呼ぶ。
// - process をまたぐ状態は持たない。引き継ぐのは前の結果の context（v・base）だけ。秘密を context に入れない。
// - 保存・配置をしない。file を書かない。保存先を知らない。
// - OAuth（認可 URL・callback・code の交換・client の設定）は使わない。interaction を返さない。
// - 外部 CLI・host の git credential・環境変数の token へ fallback しない。
// - failed の reason は固定の語だけ（5.6）。URL・入力の値・Gitea の応答の文を入れない。
// - 下限の版・loopback だけの http・OTP 非対応・期限無し・Token の名前の形は、仕様の【提案】【未決】のままの実装候補である。

import crypto from 'node:crypto';

export const REASONS = [
  'invalid_input',
  'invalid_url',
  'insecure_transport',
  'unsupported_version',
  'invalid_scope_selection',
  'authentication_failed',
  'issue_failed',
  'scope_mismatch',
  'verification_failed',
] as const;
export type Reason = (typeof REASONS)[number];

export type Step =
  | { kind: 'input'; screen: { title: string; fields: any[] }; context: { v: 1; base: string } }
  | { kind: 'completed'; target: string; credentials: Record<string, unknown> }
  | { kind: 'failed'; reason: Reason };

export interface Deps {
  fetch?: typeof fetch;
  now?: () => number;
  /** Token の名前の末尾（16 進 8 字）。 */
  randomHex?: () => string;
  /** 得た秘密（password・Basic の値・Token）を伏せる対象へ入れる。 */
  addSecret?: (v: unknown) => void;
}

const REQUEST_TIMEOUT_MS = 30_000;
const MIN_VERSION = [1, 23, 0];
const USERNAME_MAX = 255;
/** Token の値の字種（空白・制御文字・ASCII の外の字を含まない。利用の側の TOKEN_RE と同じ式）。 */
const TOKEN_RE = /^[\x21-\x7e]+$/;
const CONTROL_RE = /[\u0000-\u001f\u007f-\u009f]/;

/** 選択値と要求する scope（仕様 5.2）。 */
export const FEATURES: Record<string, { label: string; scopes: string[] }> = {
  repo_user: {
    label: '自分の配下に repository を作る（利用者の設定の変更も許す権限 write:user を含む）',
    scopes: ['write:user', 'write:repository'],
  },
  repo_org: {
    label: 'organization の配下に repository を作る',
    scopes: ['read:user', 'write:organization', 'write:repository'],
  },
  release: {
    label: 'release を作り asset を上げる',
    scopes: ['write:repository'],
  },
};

const failed = (reason: Reason): Step => ({ kind: 'failed', reason });
const isObject = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const isText = (v: unknown): v is string => typeof v === 'string' && v !== '';

/** obj の key が names とちょうど同じか。 */
function hasExactKeys(obj: Record<string, unknown>, names: string[]): boolean {
  const keys = Object.keys(obj);
  return keys.length === names.length && names.every((n) => Object.hasOwn(obj, n));
}

/**
 * URL の検査と正規化（仕様 6.1）。合わなければ undefined。
 * 結果は `<scheme>://<host>[:<port>]<path>`（既定の port 無し、path の末尾の / 無し）。
 */
export function normalizeInstanceUrl(value: unknown): string | undefined {
  if (!isText(value)) return undefined;
  let u: URL;
  try {
    u = new URL(value);
  } catch {
    return undefined;
  }
  if (u.protocol !== 'http:' && u.protocol !== 'https:') return undefined;
  if (u.username !== '' || u.password !== '') return undefined;
  // 空の query・fragment（`?`・`#` だけ）も断る。
  if (u.search !== '' || u.hash !== '' || value.includes('?') || value.includes('#')) return undefined;
  if (u.host === '') return undefined;
  return `${u.protocol}//${u.host}${u.pathname.replace(/\/+$/, '')}`;
}

/** 正規化した URL が、http で loopback（127.0.0.1・[::1]）で無いか（仕様 5.1 の 2）。 */
export function isInsecureTransport(base: string): boolean {
  const u = new URL(base);
  if (u.protocol !== 'http:') return false;
  return u.hostname !== '127.0.0.1' && u.hostname !== '[::1]';
}

/** 選んだ値から要求する scope を決める（和集合 + read:user。write:user がある時は read:user を付けない。名前の昇順）。 */
export function scopesFor(features: string[]): string[] {
  const set = new Set<string>(['read:user']);
  for (const f of features) for (const s of FEATURES[f].scopes) set.add(s);
  if (set.has('write:user')) set.delete('read:user');
  return [...set].sort();
}

/** have が need を満たすか（write:<c> は read:<c> を満たす）。 */
function satisfies(have: string, need: string): boolean {
  if (have === need) return true;
  return need.startsWith('read:') && have === `write:${need.slice('read:'.length)}`;
}

/** 応答の scope（granted）と要求した scope（requested）を、集合と包含で照合する（仕様 5.3 の 7）。 */
export function scopesMatch(requested: string[], granted: string[]): boolean {
  const enough = requested.every((r) => granted.some((g) => satisfies(g, r)));
  const noExtra = granted.every((g) => requested.some((r) => satisfies(r, g)));
  return enough && noExtra;
}

/** 版の文字列が 1.23.0 以上か（数値の major・minor・patch で比べる）。読めなければ false。 */
export function versionSupported(version: unknown): boolean {
  if (typeof version !== 'string') return false;
  const m = version.trim().match(/^v?(\d+)\.(\d+)\.(\d+)(?![\d.])/);
  if (!m) return false;
  const got = [Number(m[1]), Number(m[2]), Number(m[3])];
  for (let i = 0; i < 3; i++) {
    if (got[i] !== MIN_VERSION[i]) return got[i] > MIN_VERSION[i];
  }
  return true;
}

/** Token の名前（仕様 5.3。`superbash-<UTC の時刻>-<16 進 8 字>`）。秘密でない。 */
export function tokenName(deps: Pick<Deps, 'now' | 'randomHex'> = {}): string {
  const at = new Date((deps.now ?? Date.now)()).toISOString().replace(/[-:]/g, '').replace(/\.\d{3}Z$/, 'Z');
  const rand = deps.randomHex ? deps.randomHex() : crypto.randomBytes(4).toString('hex');
  return `superbash-${at}-${rand}`;
}

const asciiLower = (s: string): string => s.replace(/[A-Z]/g, (c) => c.toLowerCase());

/** redirect を追わずに 1 回だけ呼ぶ。応答が得られない時は undefined。応答の本文は JSON として読めた時だけ返す。 */
async function call(deps: Deps, url: string, init: RequestInit): Promise<{ status: number; data: unknown } | undefined> {
  const f = deps.fetch ?? fetch;
  try {
    const res = await f(url, { ...init, redirect: 'manual', signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS) });
    const text = await res.text();
    let data: unknown;
    try {
      data = JSON.parse(text);
    } catch {
      data = undefined;
    }
    return { status: res.status, data };
  } catch {
    return undefined;
  }
}

async function begin(req: Record<string, unknown>, deps: Deps): Promise<Step> {
  const { input } = req;
  // context（registrationId・state・callbackUrl）は使わない。
  if (!isObject(input) || !hasExactKeys(input, ['url']) || typeof input.url !== 'string') return failed('invalid_input');
  const base = normalizeInstanceUrl(input.url);
  if (base === undefined) return failed('invalid_url');
  if (isInsecureTransport(base)) return failed('insecure_transport');
  const res = await call(deps, `${base}/api/v1/version`, { method: 'GET', headers: { Accept: 'application/json' } });
  if (!res || res.status !== 200 || !isObject(res.data) || !versionSupported(res.data.version)) return failed('unsupported_version');
  return {
    kind: 'input',
    screen: {
      title: 'Gitea へのログインと、許可する操作',
      fields: [
        { name: 'username', label: 'ユーザー名', type: 'text', required: true },
        { name: 'password', label: 'パスワード', type: 'password', required: true },
        {
          name: 'features',
          label: '利用する操作',
          type: 'multiselect',
          required: true,
          options: Object.entries(FEATURES).map(([value, f]) => ({ value, label: f.label })),
        },
      ],
    },
    context: { v: 1, base },
  };
}

/** context の base を読む。自分が返した形（key は v・base だけ、base は正規化済み）でなければ undefined。 */
function baseOf(context: unknown): string | undefined {
  if (!isObject(context) || !hasExactKeys(context, ['v', 'base'])) return undefined;
  if (context.v !== 1 || !isText(context.base)) return undefined;
  return normalizeInstanceUrl(context.base) === context.base ? context.base : undefined;
}

async function resumeInput(req: Record<string, unknown>, event: Record<string, unknown>, deps: Deps): Promise<Step> {
  // 1. context
  const base = baseOf(req.context);
  if (base === undefined) return failed('invalid_input');
  if (isInsecureTransport(base)) return failed('insecure_transport');

  // 2. username・password
  const values = event.values;
  if (!isObject(values) || !hasExactKeys(values, ['username', 'password', 'features'])) return failed('invalid_input');
  const { username, password, features } = values;
  if (!isText(username) || username.length > USERNAME_MAX || /[:/]/.test(username) || CONTROL_RE.test(username)) return failed('invalid_input');
  if (!isText(password)) return failed('invalid_input');

  // 3. features と scope
  if (!Array.isArray(features) || features.length === 0) return failed('invalid_scope_selection');
  if (!features.every((f) => typeof f === 'string' && Object.hasOwn(FEATURES, f))) return failed('invalid_scope_selection');
  const scopes = scopesFor(features as string[]);
  if (scopes.length === 0) return failed('invalid_scope_selection');

  // 4. Token の発行（1 回だけ。送り直さない。redirect を追わない。OTP・期限を付けない）
  const basic = Buffer.from(`${username}:${password}`, 'utf8').toString('base64');
  deps.addSecret?.(password);
  deps.addSecret?.(basic);
  const issue = await call(deps, `${base}/api/v1/users/${encodeURIComponent(username)}/tokens`, {
    method: 'POST',
    headers: { Authorization: `Basic ${basic}`, 'Content-Type': 'application/json', Accept: 'application/json' },
    body: JSON.stringify({ name: tokenName(deps), scopes }),
  });

  // 5. status
  if (issue && issue.status === 401) return failed('authentication_failed');
  if (!issue || issue.status !== 201) return failed('issue_failed');

  // 6. sha1
  if (!isObject(issue.data)) return failed('issue_failed');
  const sha1 = issue.data.sha1;
  if (!isText(sha1) || !TOKEN_RE.test(sha1)) return failed('issue_failed');
  deps.addSecret?.(sha1);

  // 7. scope の照合（照合できない Token で完了しない）
  const granted = issue.data.scopes;
  if (!Array.isArray(granted) || !granted.every((g) => typeof g === 'string')) return failed('scope_mismatch');
  if (!scopesMatch(scopes, granted as string[])) return failed('scope_mismatch');

  // 8. 検証
  const me = await call(deps, `${base}/api/v1/user`, {
    method: 'GET',
    headers: { Authorization: `token ${sha1}`, Accept: 'application/json' },
  });
  if (!me || me.status !== 200 || !isObject(me.data) || typeof me.data.login !== 'string') return failed('verification_failed');
  if (asciiLower(me.data.login) !== asciiLower(username)) return failed('verification_failed');

  // 9. completed（password・Basic の値・Token の id・name を入れない）
  return {
    kind: 'completed',
    target: base,
    credentials: { version: 1, url: base, access_token: sha1, scopes, scopes_verified: true, login: me.data.login },
  };
}

/** 要求が RegistrationRequest の外形（object で、op が begin か resume）を持つか。持たない時、葉は何も出さず 0 で無い終了 code で終わる。 */
export function isRegistrationRequest(req: unknown): req is Record<string, unknown> {
  return isObject(req) && (req.op === 'begin' || req.op === 'resume');
}

/** 1 回の要求を処理して、次の step を返す。 */
export async function handleRegistration(req: Record<string, unknown>, deps: Deps = {}): Promise<Step> {
  if (req.op === 'begin') return begin(req, deps);
  const event = req.event;
  if (!isObject(event)) return failed('invalid_input');
  if (event.type === 'input') return resumeInput(req, event, deps);
  // callback・poll は Gitea では使わない。
  return failed('invalid_input');
}
