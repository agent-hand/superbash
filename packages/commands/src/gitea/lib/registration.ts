// gitea の資格情報の登録（#45）。docs/specs/gitea-credential-registration.md の 5 章・6 章の手順。
// - 入力は共通 I/F の RegistrationRequest、出力は RegistrationStep（docs/specs/credential-interface.md 5.4）。
// - process をまたぐ状態は持たない。引き継ぐのは前の結果の context だけ。
// - 保存・配置をしない。file を書かない。保存先を知らない。
// - client の設定は resolver だけを通して得る（5.5）。無い時に他の取得方法へ fallback しない。
// - failed の reason は固定の語だけ（5.6）。URL・入力の値・Gitea の応答の文を入れない。

import crypto from 'node:crypto';

export const REASONS = [
  'invalid_input',
  'invalid_url',
  'client_config_missing',
  'callback_mismatch',
  'unsupported_version',
  'invalid_scope_selection',
  'authorization_denied',
  'callback_invalid',
  'exchange_failed',
  'scope_mismatch',
  'verification_failed',
] as const;
export type Reason = (typeof REASONS)[number];

export interface ClientConfig {
  instance: string;
  client_id?: string;
  redirect_uri?: string;
  client_secret?: string;
}
/** 正規化した URL から client の設定を引く。無ければ undefined。 */
export type ClientConfigResolver = (instance: string) => ClientConfig | undefined | Promise<ClientConfig | undefined>;

export type Step =
  | { kind: 'input'; screen: { title: string; fields: any[] }; context: { v: 1; base: string } }
  | { kind: 'interaction'; url: string; wait: { type: 'callback' }; context: InteractionContext }
  | { kind: 'completed'; target: string; credentials: Record<string, unknown> }
  | { kind: 'failed'; reason: Reason };

interface InteractionContext {
  v: 1;
  base: string;
  scopes: string[];
  code_verifier: string;
  redirect_uri: string;
}

export interface Deps {
  resolveClientConfig: ClientConfigResolver;
  fetch?: typeof fetch;
  now?: () => number;
  /** 得た秘密（token など）を伏せる対象へ入れる。 */
  addSecret?: (v: unknown) => void;
}

const REQUEST_TIMEOUT_MS = 30_000;
const MIN_VERSION = [1, 23, 0];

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

/** 応答の scope（granted）と要求した scope（requested）を、集合と包含で照合する（仕様 5.4 の 3）。 */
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

function base64url(buf: Buffer): string {
  return buf.toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

export function challengeOf(verifier: string): string {
  return base64url(crypto.createHash('sha256').update(verifier).digest());
}

/** redirect を追わずに呼ぶ。接続できない時は undefined。応答の本文は JSON として読めた時だけ返す。 */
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

/** client の設定を引き、callbackUrl と照合する（仕様 5.1 の 3〜5）。 */
async function clientFor(deps: Deps, base: string, callbackUrl: unknown): Promise<{ config: ClientConfig & { client_id: string; redirect_uri: string } } | { reason: Reason }> {
  if (!isText(callbackUrl)) return { reason: 'client_config_missing' };
  const config = await deps.resolveClientConfig(base);
  if (!config || !isText(config.client_id)) return { reason: 'client_config_missing' };
  if (config.redirect_uri !== callbackUrl) return { reason: 'callback_mismatch' };
  return { config: config as ClientConfig & { client_id: string; redirect_uri: string } };
}

async function begin(req: Record<string, unknown>, deps: Deps): Promise<Step> {
  const { input, context } = req;
  if (!isObject(input) || !isObject(context)) return failed('invalid_input');
  const keys = Object.keys(input);
  if (keys.length !== 1 || keys[0] !== 'url' || typeof input.url !== 'string') return failed('invalid_input');
  const base = normalizeInstanceUrl(input.url);
  if (base === undefined) return failed('invalid_url');
  const client = await clientFor(deps, base, context.callbackUrl);
  if ('reason' in client) return failed(client.reason);
  const res = await call(deps, `${base}/api/v1/version`, { method: 'GET', headers: { Accept: 'application/json' } });
  if (!res || res.status !== 200 || !isObject(res.data) || !versionSupported(res.data.version)) return failed('unsupported_version');
  return {
    kind: 'input',
    screen: {
      title: 'Gitea で許可する操作',
      fields: [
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

/** context の base を読む。自分が返した形（正規化済み）でなければ undefined。 */
function baseOf(context: unknown): string | undefined {
  if (!isObject(context) || context.v !== 1 || !isText(context.base)) return undefined;
  return normalizeInstanceUrl(context.base) === context.base ? context.base : undefined;
}

async function resumeInput(req: Record<string, unknown>, event: Record<string, unknown>, deps: Deps): Promise<Step> {
  const base = baseOf(req.context);
  if (base === undefined) return failed('invalid_input');
  const start = req.start;
  if (!isObject(start)) return failed('invalid_input');
  const features = isObject(event.values) ? event.values.features : undefined;
  if (!Array.isArray(features) || features.length === 0) return failed('invalid_scope_selection');
  if (!features.every((f) => typeof f === 'string' && Object.hasOwn(FEATURES, f))) return failed('invalid_scope_selection');
  const scopes = scopesFor(features as string[]);
  if (scopes.length === 0) return failed('invalid_scope_selection');
  const code_verifier = base64url(crypto.randomBytes(48));
  const client = await clientFor(deps, base, start.callbackUrl);
  if ('reason' in client) return failed(client.reason);
  if (!isText(start.state)) return failed('invalid_input');
  const { client_id, redirect_uri } = client.config;
  const query = new URLSearchParams({
    client_id,
    redirect_uri,
    response_type: 'code',
    scope: scopes.join(' '),
    state: start.state,
    code_challenge: challengeOf(code_verifier),
    code_challenge_method: 'S256',
  });
  return {
    kind: 'interaction',
    url: `${base}/login/oauth/authorize?${query.toString()}`,
    wait: { type: 'callback' },
    context: { v: 1, base, scopes, code_verifier, redirect_uri },
  };
}

async function resumeCallback(req: Record<string, unknown>, event: Record<string, unknown>, deps: Deps): Promise<Step> {
  const context = req.context;
  const base = baseOf(context);
  if (base === undefined || !isObject(context)) return failed('invalid_input');
  const { scopes, code_verifier, redirect_uri } = context;
  if (!Array.isArray(scopes) || scopes.length === 0 || !scopes.every(isText)) return failed('invalid_input');
  if (!isText(code_verifier) || !isText(redirect_uri)) return failed('invalid_input');
  const params = event.params;
  if (!isObject(params)) return failed('callback_invalid');
  if (params.error !== undefined) return failed('authorization_denied');
  if (!isText(params.code)) return failed('callback_invalid');

  const config = await deps.resolveClientConfig(base);
  if (!config || !isText(config.client_id)) return failed('client_config_missing');

  // 交換の body は JSON（Gitea の AccessTokenForm は json tag を持ち、Content-Type が JSON の要求を JSON として読む。v1.23.0・v29.0.0 のソースの読取りによる）。
  const body: Record<string, string> = {
    grant_type: 'authorization_code',
    code: params.code,
    redirect_uri,
    client_id: config.client_id,
    code_verifier,
  };
  if (isText(config.client_secret)) body.client_secret = config.client_secret;
  const ex = await call(deps, `${base}/login/oauth/access_token`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
    body: JSON.stringify(body),
  });
  if (!ex || ex.status !== 200 || !isObject(ex.data) || !isText(ex.data.access_token)) return failed('exchange_failed');
  const token = ex.data;
  const access_token = token.access_token as string;
  deps.addSecret?.(access_token);
  if (isText(token.refresh_token)) deps.addSecret?.(token.refresh_token);

  // 応答に scope がある時だけ照合する。無い時（空を含む）は、要求した scope を確かめた grant として扱わない。
  let scopes_verified = false;
  if (token.scope !== undefined && token.scope !== null && token.scope !== '') {
    if (typeof token.scope !== 'string') return failed('scope_mismatch');
    const granted = token.scope.split(/\s+/).filter((s) => s !== '');
    if (granted.length > 0) {
      if (!scopesMatch(scopes as string[], granted)) return failed('scope_mismatch');
      scopes_verified = true;
    }
  }

  const me = await call(deps, `${base}/api/v1/user`, {
    method: 'GET',
    headers: { Authorization: `Bearer ${access_token}`, Accept: 'application/json' },
  });
  if (!me || me.status !== 200 || !isObject(me.data) || !isText(me.data.login)) return failed('verification_failed');

  const credentials: Record<string, unknown> = { version: 1, url: base, access_token };
  if (isText(token.refresh_token)) credentials.refresh_token = token.refresh_token;
  if (typeof token.expires_in === 'number' && Number.isFinite(token.expires_in) && token.expires_in > 0) {
    const at = (deps.now ?? Date.now)() + token.expires_in * 1000;
    credentials.expires_at = new Date(at).toISOString().replace(/\.\d{3}Z$/, 'Z');
  }
  credentials.scopes = scopes;
  credentials.scopes_verified = scopes_verified;
  credentials.login = me.data.login;
  return { kind: 'completed', target: base, credentials };
}

/** 要求が RegistrationRequest の外形（object で、op が begin か resume）を持つか。持たない時、葉は何も出さず 0 で無い終了 code で終わる。 */
export function isRegistrationRequest(req: unknown): req is Record<string, unknown> {
  return isObject(req) && (req.op === 'begin' || req.op === 'resume');
}

/** 1 回の要求を処理して、次の step を返す。 */
export async function handleRegistration(req: Record<string, unknown>, deps: Deps): Promise<Step> {
  if (req.op === 'begin') return begin(req, deps);
  const event = req.event;
  if (!isObject(event)) return failed('invalid_input');
  if (event.type === 'input') return resumeInput(req, event, deps);
  if (event.type === 'callback') return resumeCallback(req, event, deps);
  // poll は Gitea では使わない。
  return failed('invalid_input');
}
