// github の資格情報の登録（#46）。docs/specs/github-credential-registration.md の 5 章・6 章・7.2 と 10.1 の決定。
// - 入力は共通 I/F の RegistrationRequest、出力は RegistrationStep（docs/specs/credential-interface.md 5.4）。
// - process をまたぐ状態は持たない。引き継ぐのは前の結果の context だけ。段階（phase）は context で区別する（GQ-6・10）。
// - 保存・配置をしない。file を書かない。保存先を知らない。refresh をしない（7.2）。
// - App の設定（slug・client・callback・宛先・権限構成）は resolver だけを通して得る（GQ-4）。無い時に他の取得方法へ fallback しない。
//   GitHub の宛先（web と API の基点）は endpoints で外から受ける。この file に URL の定数を置かない。
// - failed の reason は固定の語だけ。URL・入力の値・GitHub の応答の文を入れない。
// - host の gh・git の認証を使わない。PAT・token の入力欄を作らない。

import crypto from 'node:crypto';

export const REASONS = [
  'invalid_input',
  'app_config_missing',
  'callback_mismatch',
  'invalid_feature_selection',
  'feature_not_permitted',
  'callback_invalid',
  'authorization_denied',
  'exchange_failed',
  'token_not_expiring',
  'installation_not_found',
  'installation_suspended',
  'permission_missing',
  'verification_failed',
  'invalid_target_selection',
  'token_expired',
] as const;
export type Reason = (typeof REASONS)[number];

/** App の設定（仕様 5.2）。client_secret は credential に入れない。 */
export interface AppConfig {
  slug?: string;
  clientId?: string;
  clientSecret?: string;
  callbackUrl?: string;
  /** App の setup URL。登録の処理では使わない（戻りは共通側が受ける）。 */
  setupUrl?: string;
  /** X-GitHub-Api-Version の値。無い時は DEFAULT_API_VERSION。 */
  apiVersion?: string;
  /** App の権限構成の宣言（名前 → read・write・admin）。installation の実際の権限の代わりにはしない（GQ-5）。 */
  permissions?: Record<string, unknown>;
}
export type AppConfigResolver = () => AppConfig | undefined | Promise<AppConfig | undefined>;

/** GitHub の宛先の基点。web はインストール・認可・code 交換、api は REST API。path は後ろにそのまま足す。 */
export interface Endpoints {
  web?: string;
  api?: string;
}

interface ReadyConfig {
  slug: string;
  client_id: string;
  client_secret: string;
  callback_url: string;
  web: string;
  api: string;
  api_version: string;
  permissions: Record<string, unknown>;
}

type Phase = 'features' | 'setup' | 'oauth' | 'confirm';

export type Step =
  | { kind: 'input'; screen: { title: string; fields: any[] }; context: Record<string, unknown> }
  | { kind: 'interaction'; url: string; wait: { type: 'callback' }; context: Record<string, unknown> }
  | { kind: 'completed'; target: string; credentials: Record<string, unknown> }
  | { kind: 'failed'; reason: Reason };

export interface Deps {
  resolveAppConfig: AppConfigResolver;
  /** 無い時は App の設定が揃っていない扱い（app_config_missing）にする。 */
  endpoints?: Endpoints;
  fetch?: typeof fetch;
  now?: () => number;
  /** 得た秘密（token など）を伏せる対象へ入れる。 */
  addSecret?: (v: unknown) => void;
}

const REQUEST_TIMEOUT_MS = 30_000;
const PER_PAGE = 100;
const MAX_PAGES = 50;
export const DEFAULT_API_VERSION = '2022-11-28';
export const CREDENTIAL_KIND = 'github-app-user-token';

const LEVEL: Record<string, number> = { read: 1, write: 2, admin: 3 };

/** 選べる機能と、要る権限（仕様 5.3 の順 1・2、4.1）。 */
export const FEATURES: Record<string, { label: string; permissions: Record<string, string> }> = {
  'repo.create': {
    label: 'repository を作る',
    permissions: { administration: 'write', metadata: 'read' },
  },
  'release.create': {
    label: 'release を作る',
    permissions: { contents: 'write', metadata: 'read' },
  },
};

const failed = (reason: Reason): Step => ({ kind: 'failed', reason });
const isObject = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const isText = (v: unknown): v is string => typeof v === 'string' && v !== '';
const isId = (v: unknown): v is number => typeof v === 'number' && Number.isSafeInteger(v) && v > 0;

/** 宛先の基点（scheme・host・port と path。末尾の / は除く）として読めた時だけ返す。 */
function baseOf(value: unknown): string | undefined {
  if (!isText(value)) return undefined;
  let u: URL;
  try {
    u = new URL(value);
  } catch {
    return undefined;
  }
  if (u.protocol !== 'http:' && u.protocol !== 'https:') return undefined;
  if (u.username !== '' || u.password !== '' || u.search !== '' || u.hash !== '') return undefined;
  return `${u.origin}${u.pathname.replace(/\/+$/, '')}`;
}

/** login の正規化（仕様 6.2、GQ-12）: ASCII の小文字。 */
export function normalizeLogin(login: string): string {
  return login.replace(/[A-Z]/g, (c) => c.toLowerCase());
}

/** have（名前 → 水準）が、機能の要る権限を全て満たすか。 */
export function permitsAll(have: unknown, features: string[]): boolean {
  if (!isObject(have)) return false;
  for (const f of features) {
    for (const [name, need] of Object.entries(FEATURES[f].permissions)) {
      const got = have[name];
      if (typeof got !== 'string' || !(LEVEL[got] >= LEVEL[need])) return false;
    }
  }
  return true;
}

function base64url(buf: Buffer): string {
  return buf.toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

export function challengeOf(verifier: string): string {
  return base64url(crypto.createHash('sha256').update(verifier).digest());
}

function rfc3339(ms: number): string {
  return new Date(ms).toISOString().replace(/\.\d{3}Z$/, 'Z');
}

/** App の設定を引く。1 つでも足りなければ undefined（仕様 5.3 の順 1）。 */
async function appConfig(deps: Deps): Promise<ReadyConfig | undefined> {
  const c = await deps.resolveAppConfig();
  if (!isObject(c)) return undefined;
  const web = baseOf(deps.endpoints?.web);
  const api = baseOf(deps.endpoints?.api);
  if (web === undefined || api === undefined) return undefined;
  if (!isText(c.slug) || !/^[A-Za-z0-9][A-Za-z0-9-]*$/.test(c.slug)) return undefined;
  if (!isText(c.clientId) || !isText(c.clientSecret) || !isText(c.callbackUrl)) return undefined;
  if (c.callbackUrl.includes('#')) return undefined;
  if (!isObject(c.permissions)) return undefined;
  if (c.apiVersion !== undefined && !isText(c.apiVersion)) return undefined;
  return {
    slug: c.slug,
    client_id: c.clientId,
    client_secret: c.clientSecret,
    callback_url: c.callbackUrl,
    web,
    api,
    api_version: c.apiVersion ?? DEFAULT_API_VERSION,
    permissions: c.permissions,
  };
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

function apiGet(deps: Deps, cfg: ReadyConfig, token: string, pathAndQuery: string) {
  return call(deps, `${cfg.api}${pathAndQuery}`, {
    method: 'GET',
    headers: {
      Authorization: `Bearer ${token}`,
      Accept: 'application/vnd.github+json',
      'X-GitHub-Api-Version': cfg.api_version,
    },
  });
}

/** 選んだ機能の値を検査する。合わなければ undefined。重複を除き、名前の昇順で返す。 */
function featuresOf(value: unknown): string[] | undefined {
  const list = typeof value === 'string' ? [value] : value;
  if (!Array.isArray(list) || list.length === 0) return undefined;
  if (!list.every((f) => typeof f === 'string' && Object.hasOwn(FEATURES, f))) return undefined;
  return [...new Set(list as string[])].sort();
}

function contextOf(context: unknown, phase: Phase): Record<string, unknown> | undefined {
  return isObject(context) && context.v === 1 && context.phase === phase ? context : undefined;
}

/** 順 1: App の設定を読み、利用機能の選択を求める。 */
async function begin(req: Record<string, unknown>, deps: Deps): Promise<Step> {
  const { input, context } = req;
  if (!isObject(input) || !isObject(context)) return failed('invalid_input');
  if (Object.keys(input).length !== 0) return failed('invalid_input');
  const cfg = await appConfig(deps);
  if (!cfg) return failed('app_config_missing');
  if (!isText(context.callbackUrl)) return failed('app_config_missing');
  if (cfg.callback_url !== context.callbackUrl) return failed('callback_mismatch');
  return {
    kind: 'input',
    screen: {
      title: 'GitHub で利用する機能',
      fields: [
        {
          name: 'features',
          label: '利用する機能',
          type: 'multiselect',
          required: true,
          options: Object.entries(FEATURES).map(([value, f]) => ({ value, label: f.label })),
        },
      ],
    },
    context: { v: 1, phase: 'features' },
  };
}

/** 順 2: 選んだ機能を App の権限構成と照合し、公式のインストール URL を返す。 */
async function resumeFeatures(req: Record<string, unknown>, event: Record<string, unknown>, deps: Deps): Promise<Step> {
  const start = req.start;
  if (!isObject(start) || !isText(start.state)) return failed('invalid_input');
  const features = featuresOf(isObject(event.values) ? event.values.features : undefined);
  if (!features) return failed('invalid_feature_selection');
  const cfg = await appConfig(deps);
  if (!cfg) return failed('app_config_missing');
  if (cfg.callback_url !== start.callbackUrl) return failed('callback_mismatch');
  if (!permitsAll(cfg.permissions, features)) return failed('feature_not_permitted');
  const query = new URLSearchParams({ state: start.state });
  return {
    kind: 'interaction',
    url: `${cfg.web}/apps/${cfg.slug}/installations/new?${query.toString()}`,
    wait: { type: 'callback' },
    context: { v: 1, phase: 'setup', features },
  };
}

/** 順 3: setup の戻り。installation_id は信頼せずに持ち、ユーザー認可の URL を返す。 */
async function resumeSetup(req: Record<string, unknown>, ctx: Record<string, unknown>, event: Record<string, unknown>, deps: Deps): Promise<Step> {
  const features = featuresOf(ctx.features);
  const start = req.start;
  if (!features || !isObject(start) || !isText(start.state)) return failed('invalid_input');
  const params = event.params;
  if (!isObject(params)) return failed('callback_invalid');
  if (typeof params.installation_id !== 'string' || !/^[1-9]\d{0,15}$/.test(params.installation_id)) return failed('callback_invalid');
  const installation_id = Number(params.installation_id);
  const cfg = await appConfig(deps);
  if (!cfg) return failed('app_config_missing');
  if (cfg.callback_url !== start.callbackUrl) return failed('callback_mismatch');
  const code_verifier = base64url(crypto.randomBytes(48));
  const query = new URLSearchParams({
    client_id: cfg.client_id,
    redirect_uri: cfg.callback_url,
    state: start.state,
    code_challenge: challengeOf(code_verifier),
    code_challenge_method: 'S256',
  });
  return {
    kind: 'interaction',
    url: `${cfg.web}/login/oauth/authorize?${query.toString()}`,
    wait: { type: 'callback' },
    context: { v: 1, phase: 'oauth', features, installation_id, code_verifier, redirect_uri: cfg.callback_url },
  };
}

interface Verified {
  account: { login: string; id: number; type: string };
  repositorySelection: 'all' | 'selected';
  repositories: { id: number; fullName: string }[];
}

/**
 * user access token で installation と repository を照合する（順 4・順 5、GQ-5・GQ-8・GQ-18）。
 * token で見える installation の一覧に id が無ければ、その id を確認済みとして扱わない。
 */
async function verify(deps: Deps, cfg: ReadyConfig, token: string, installationId: number, features: string[]): Promise<Verified | { reason: Reason }> {
  let inst: Record<string, unknown> | undefined;
  for (let page = 1; page <= MAX_PAGES && !inst; page++) {
    const res = await apiGet(deps, cfg, token, `/user/installations?per_page=${PER_PAGE}&page=${page}`);
    if (!res || res.status !== 200 || !isObject(res.data) || !Array.isArray(res.data.installations)) return { reason: 'verification_failed' };
    const list = res.data.installations;
    inst = list.find((i) => isObject(i) && i.id === installationId) as Record<string, unknown> | undefined;
    if (list.length < PER_PAGE) break;
  }
  if (!inst) return { reason: 'installation_not_found' };
  if (inst.suspended_at !== null && inst.suspended_at !== undefined) return { reason: 'installation_suspended' };
  const account = inst.account;
  if (!isObject(account) || !isText(account.login) || !isId(account.id) || !isText(account.type)) return { reason: 'verification_failed' };
  const selection = inst.repository_selection;
  if (selection !== 'all' && selection !== 'selected') return { reason: 'verification_failed' };
  if (!permitsAll(inst.permissions, features)) return { reason: 'permission_missing' };

  const repositories: { id: number; fullName: string }[] = [];
  if (selection === 'all') {
    // all でも、token でこの installation の repository を照会できる事を確かめる（一覧は持たない）。
    const res = await apiGet(deps, cfg, token, `/user/installations/${installationId}/repositories?per_page=1&page=1`);
    if (!res || res.status !== 200 || !isObject(res.data) || !Array.isArray(res.data.repositories)) return { reason: 'verification_failed' };
  }
  if (selection === 'selected') {
    let done = false;
    for (let page = 1; page <= MAX_PAGES && !done; page++) {
      const res = await apiGet(deps, cfg, token, `/user/installations/${installationId}/repositories?per_page=${PER_PAGE}&page=${page}`);
      if (!res || res.status !== 200 || !isObject(res.data) || !Array.isArray(res.data.repositories)) return { reason: 'verification_failed' };
      for (const r of res.data.repositories) {
        if (!isObject(r) || !isId(r.id) || !isText(r.full_name)) return { reason: 'verification_failed' };
        repositories.push({ id: r.id, fullName: r.full_name });
      }
      done = res.data.repositories.length < PER_PAGE;
    }
    // 上限まで読んでも終わらない時は、全部を照合できていない。
    if (!done) return { reason: 'verification_failed' };
  }
  return { account: { login: account.login, id: account.id, type: account.type }, repositorySelection: selection, repositories };
}

const isSeconds = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v) && v > 0;

/** 順 4: code を交換し、installation と repository を照合して、登録対象の確認を求める。 */
async function resumeOauth(ctx: Record<string, unknown>, event: Record<string, unknown>, deps: Deps): Promise<Step> {
  const features = featuresOf(ctx.features);
  const { installation_id, code_verifier, redirect_uri } = ctx;
  if (!features || !isId(installation_id) || !isText(code_verifier) || !isText(redirect_uri)) return failed('invalid_input');
  const params = event.params;
  if (!isObject(params)) return failed('callback_invalid');
  if (params.error !== undefined) return failed('authorization_denied');
  if (!isText(params.code)) return failed('callback_invalid');
  const cfg = await appConfig(deps);
  if (!cfg) return failed('app_config_missing');
  if (cfg.callback_url !== redirect_uri) return failed('callback_mismatch');

  const now = deps.now ?? Date.now;
  const body = new URLSearchParams({
    client_id: cfg.client_id,
    client_secret: cfg.client_secret,
    code: params.code,
    redirect_uri,
    code_verifier,
  });
  const ex = await call(deps, `${cfg.web}/login/oauth/access_token`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/x-www-form-urlencoded', Accept: 'application/json' },
    body: body.toString(),
  });
  const received = now();
  if (!ex || ex.status !== 200 || !isObject(ex.data) || !isText(ex.data.access_token)) return failed('exchange_failed');
  const t = ex.data;
  const access_token = t.access_token as string;
  deps.addSecret?.(access_token);
  if (isText(t.refresh_token)) deps.addSecret?.(t.refresh_token);
  // 期限の無い token を登録しない（仕様 7.2）。
  if (!isSeconds(t.expires_in) || !isText(t.refresh_token) || !isSeconds(t.refresh_token_expires_in)) return failed('token_not_expiring');

  const v = await verify(deps, cfg, access_token, installation_id, features);
  if ('reason' in v) return failed(v.reason);
  const target = normalizeLogin(v.account.login);
  return {
    kind: 'input',
    screen: {
      title: 'GitHub の登録対象の確認',
      fields: [
        {
          name: 'target',
          label: '登録する対象',
          type: 'select',
          required: true,
          options: [{ value: target, label: `${v.account.login}（${v.account.type}）` }],
        },
      ],
    },
    context: {
      v: 1,
      phase: 'confirm',
      features,
      installation_id,
      account_id: v.account.id,
      target,
      access_token,
      access_token_expires_at: received + t.expires_in * 1000,
      refresh_token: t.refresh_token,
      refresh_token_expires_at: received + t.refresh_token_expires_in * 1000,
    },
  };
}

/** 順 5: 選んだ対象を候補と照合し、installation・対象・権限を照合し直して、期限を検査する。 */
async function resumeConfirm(ctx: Record<string, unknown>, event: Record<string, unknown>, deps: Deps): Promise<Step> {
  const features = featuresOf(ctx.features);
  const { installation_id, account_id, target, access_token, access_token_expires_at, refresh_token, refresh_token_expires_at } = ctx;
  if (!features || !isId(installation_id) || !isId(account_id) || !isText(target)) return failed('invalid_input');
  if (!isText(access_token) || !isText(refresh_token)) return failed('invalid_input');
  if (typeof access_token_expires_at !== 'number' || typeof refresh_token_expires_at !== 'number') return failed('invalid_input');
  deps.addSecret?.(access_token);
  deps.addSecret?.(refresh_token);
  // 候補外の値は、やり直しの input にせず failed にする（仕様 5.3）。
  const chosen = isObject(event.values) ? event.values.target : undefined;
  if (chosen !== target) return failed('invalid_target_selection');
  const cfg = await appConfig(deps);
  if (!cfg) return failed('app_config_missing');

  const v = await verify(deps, cfg, access_token, installation_id, features);
  if ('reason' in v) return failed(v.reason);
  // 候補を示した後に account が変わっていたら、確認済みの対象として扱わない（GQ-12・GQ-18）。
  if (v.account.id !== account_id || normalizeLogin(v.account.login) !== target) return failed('verification_failed');
  const verifiedAt = (deps.now ?? Date.now)();
  // 失効を成功として扱わない（GQ-19）。
  if (verifiedAt >= access_token_expires_at || verifiedAt >= refresh_token_expires_at) return failed('token_expired');
  return {
    kind: 'completed',
    target,
    credentials: {
      kind: CREDENTIAL_KIND,
      accessToken: access_token,
      accessTokenExpiresAt: rfc3339(access_token_expires_at),
      refreshToken: refresh_token,
      refreshTokenExpiresAt: rfc3339(refresh_token_expires_at),
      installationId: installation_id,
      account: v.account,
      repositorySelection: v.repositorySelection,
      repositories: v.repositories,
      features,
      verifiedAt: rfc3339(verifiedAt),
    },
  };
}

/**
 * 要求が RegistrationRequest の外形を持つか。持たない時、葉は何も出さず 0 で無い終了 code で終わる。
 * - begin: input と context（共通側が渡す開始の情報）が object。
 * - resume: event が type を持つ object で、context の key がある。
 */
export function isRegistrationRequest(req: unknown): req is Record<string, unknown> {
  if (!isObject(req)) return false;
  if (req.op === 'begin') return isObject(req.input) && isObject(req.context);
  if (req.op === 'resume') return isObject(req.event) && typeof req.event.type === 'string' && Object.hasOwn(req, 'context');
  return false;
}

/** 1 回の要求を処理して、次の step を返す。event の種類と context の段階が合わない要求は断る。 */
export async function handleRegistration(req: Record<string, unknown>, deps: Deps): Promise<Step> {
  if (req.op === 'begin') return begin(req, deps);
  const event = req.event;
  if (!isObject(event)) return failed('invalid_input');
  if (event.type === 'input') {
    if (contextOf(req.context, 'features')) return resumeFeatures(req, event, deps);
    const confirm = contextOf(req.context, 'confirm');
    if (confirm) return resumeConfirm(confirm, event, deps);
    return failed('invalid_input');
  }
  if (event.type === 'callback') {
    const setup = contextOf(req.context, 'setup');
    if (setup) return resumeSetup(req, setup, event, deps);
    const oauth = contextOf(req.context, 'oauth');
    if (oauth) return resumeOauth(oauth, event, deps);
    return failed('invalid_input');
  }
  // poll は GitHub では使わない。
  return failed('invalid_input');
}
