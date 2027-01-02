// github の資格情報の登録（#46）。docs/specs/github-app-manifest-registration.md の 3〜6 章（App Manifest flow）と、
// docs/specs/github-credential-registration.md の 5 章・6 章・7.2。
// - 入力は共通 I/F の RegistrationRequest、出力は RegistrationStep（docs/specs/credential-interface.md 5.4）。
// - process をまたぐ状態は持たない。引き継ぐのは前の結果の context だけ。段階（phase）は context で区別する。
// - 保存・配置をしない。file を書かない。保存先を知らない。refresh をしない（7.2）。
// - App の設定（slug・client）は、初回は conversion の応答、再認可は begin の要求の existing.registration.app だけから得る。
//   file・env・resolver から読まない。形が違う（破損）・失効は明示の誤りで止まり、App を作り直さない。
// - GitHub の宛先（web と API の基点）は endpoints で外から受ける。この file に URL の定数を置かない。
// - failed の reason は固定の語だけ。URL・入力の値・GitHub の応答の文を入れない。
// - pem・webhook_secret は保持しない。client_secret は context と completed.credentials.registration.app にだけ入れる。
// - host の gh・git の認証を使わない。PAT・token の入力欄を作らない。
// - 初回は、一覧用の App（接続元ごとに 1 つ）で所属を読み、「対象 → 操作」を選ばせてから操作用の App を作る（#230、ADR 0006）。
//   一覧用の App の設定は作った直後の step の registration で共通側へ渡し、やり直しで使い続ける。その token は使った直後に失効させる。

import crypto from 'node:crypto';
import { appOf, discoveryOf, existingOf, holds, installationFor, ownerMatches, registrationOf, type AppFromManifest, type Discovery, type InstallationMatch } from './app.ts';
import { lookupOwners, ownerIn, ownerLabel, ownerValue, type Owner } from './lookup.ts';
import { buildManifest, convertManifest, installUrl, manifestAction, manifestName } from './manifest.ts';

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

/** GitHub の宛先の基点。web は App 作成・インストール・認可・code 交換、api は REST API。path は後ろにそのまま足す。 */
export interface Endpoints {
  web?: string;
  api?: string;
  /** manifest の url 欄（App の homepage）。本番の値は葉の入口の既定（register.ts の MANIFEST_HOME）。無い時に web の基点で代えない。 */
  home?: string;
}

interface Cfg {
  web: string;
  api: string;
  home: string | undefined;
  api_version: string;
}

type Phase = 'discovery-choice' | 'discovery-manifest' | 'discovery-oauth' | 'owner' | 'operations' | 'manifest' | 'setup' | 'oauth' | 'confirm';

export type Step =
  | { kind: 'input'; screen: { title: string; fields: any[]; submitLabel?: string }; context: Record<string, unknown> }
  | {
      kind: 'interaction';
      url: string;
      post?: { fields: Record<string, string> };
      /** 中継 page を自動で送ってよい（docs/adr/0008-relay-form-auto-submit.md）。送信から直接起きた段かは共通側が見る。 */
      autoSubmit?: true;
      wait: { type: 'callback' };
      context: Record<string, unknown>;
      /** 次へ進む前に共通側が保存する登録専用の値（一覧用の App の設定だけ）。 */
      registration?: { discovery: Discovery };
    }
  | { kind: 'completed'; target: string; credentials: Record<string, unknown> }
  | { kind: 'failed'; reason: Reason };

export interface Deps {
  /** 無い時は宛先が揃っていない扱い（app_config_missing）にする。 */
  endpoints?: Endpoints;
  fetch?: typeof fetch;
  now?: () => number;
  /** App の名前の乱数（4 byte）。試験で差し替える。 */
  random?: () => Buffer;
  /** 得た秘密（token・client_secret など）を伏せる対象へ入れる。 */
  addSecret?: (v: unknown) => void;
}

const REQUEST_TIMEOUT_MS = 30_000;
const PER_PAGE = 100;
const MAX_PAGES = 50;
const CONTEXT_VERSION = 2;
export const DEFAULT_API_VERSION = '2022-11-28';
export const CREDENTIAL_KIND = 'github-app-user-token';

const LEVEL: Record<string, number> = { read: 1, write: 2, admin: 3 };

/** 選べる機能と、要る権限（#100 5.3、4.1）。 */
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

/** login の正規化（#100 6.2、GQ-12）: ASCII の小文字。 */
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

/** 選んだ機能に要る最小の権限（manifest の default_permissions。名前の昇順）。 */
export function permissionsFor(features: string[]): Record<string, string> {
  const need: Record<string, string> = {};
  for (const f of features) {
    for (const [name, level] of Object.entries(FEATURES[f].permissions)) {
      if (need[name] === undefined || LEVEL[level] > LEVEL[need[name]]) need[name] = level;
    }
  }
  return Object.fromEntries(Object.entries(need).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)));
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

/** 宛先を読む。足りなければ undefined。App の設定はここでは読まない。 */
function configOf(deps: Deps): Cfg | undefined {
  const web = baseOf(deps.endpoints?.web);
  const api = baseOf(deps.endpoints?.api);
  if (web === undefined || api === undefined) return undefined;
  // home は manifest を組む時（順 2）だけ要る。無い時に web の基点で代えない。在って読めない時は宛先が揃っていない扱い。
  const given = deps.endpoints?.home;
  const home = given === undefined ? undefined : baseOf(given);
  if (given !== undefined && home === undefined) return undefined;
  return { web, api, home, api_version: DEFAULT_API_VERSION };
}

function callbackOf(value: unknown): string | undefined {
  return isText(value) && !value.includes('#') ? value : undefined;
}

/** 共通側が step ごとに渡す開始の情報（state と callbackUrl）。 */
function startOf(v: unknown): { state: string; callbackUrl: string } | { reason: Reason } {
  if (!isObject(v) || !isText(v.state)) return { reason: 'invalid_input' };
  const callbackUrl = callbackOf(v.callbackUrl);
  if (callbackUrl === undefined) return { reason: 'app_config_missing' };
  return { state: v.state, callbackUrl };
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

function apiGet(deps: Deps, cfg: Cfg, token: string, pathAndQuery: string) {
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
  return isObject(context) && context.v === CONTEXT_VERSION && context.phase === phase ? context : undefined;
}

/**
 * context の機能の持ち方。初回は選んだ機能（features）。再認可（reauth:true）は機能を持たず、installation の実際の権限から候補を出して R2 の確認で選ばせる。
 * どちらでもない形は undefined。
 */
function planOf(ctx: Record<string, unknown>): { features: string[] | null } | undefined {
  if (ctx.reauth === true) return ctx.features === undefined ? { features: null } : undefined;
  if (ctx.reauth !== undefined) return undefined;
  const features = featuresOf(ctx.features);
  return features ? { features } : undefined;
}

const carry = (plan: { features: string[] | null }): Record<string, unknown> => (plan.features ? { features: plan.features } : { reauth: true });

/** context.app を読む。形が合わなければ undefined。secret は伏せる対象へ入れる。 */
function appIn(ctx: Record<string, unknown>, deps: Deps): AppFromManifest | undefined {
  const app = appOf(ctx.app);
  if (app) deps.addSecret?.(app.clientSecret);
  return app;
}

/** ユーザー認可の URL（PKCE）。 */
function authorizeUrl(cfg: Cfg, clientId: string, start: { state: string; callbackUrl: string }) {
  const code_verifier = base64url(crypto.randomBytes(48));
  const query = new URLSearchParams({
    client_id: clientId,
    redirect_uri: start.callbackUrl,
    state: start.state,
    code_challenge: challengeOf(code_verifier),
    code_challenge_method: 'S256',
  });
  return { url: `${cfg.web}/login/oauth/authorize?${query.toString()}`, code_verifier };
}

/** 操作用の App の認可。client は App の設定から取る。 */
function authorize(cfg: Cfg, app: AppFromManifest, start: { state: string; callbackUrl: string }, rest: Record<string, unknown>): Step {
  const { url, code_verifier } = authorizeUrl(cfg, app.clientId, start);
  return {
    kind: 'interaction',
    url,
    wait: { type: 'callback' },
    context: { v: CONTEXT_VERSION, phase: 'oauth', ...rest, app: registrationOf(app).app, code_verifier, redirect_uri: start.callbackUrl },
  };
}

/** 認可の code を token に替える。 */
function exchange(deps: Deps, cfg: Cfg, app: { clientId: string; clientSecret: string }, code: string, redirect_uri: string, code_verifier: string) {
  return call(deps, `${cfg.web}/login/oauth/access_token`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/x-www-form-urlencoded', Accept: 'application/json' },
    body: new URLSearchParams({ client_id: app.clientId, client_secret: app.clientSecret, code, redirect_uri, code_verifier }).toString(),
  });
}

/**
 * 順 1（初回）と R1（再認可）。
 * existing が無い → 一覧用の App を作る form を返す。discovery だけが在る → それを使うか作り直すかを選ばせる（勝手に作り直さない）。
 * existing.registration.app が正しい → 同じ App の認可へ（一覧へは進まない）。
 * existing が在って形が違う → invalid_input で止まる（App を作らない）。
 */
async function begin(req: Record<string, unknown>, deps: Deps): Promise<Step> {
  const { input, context } = req;
  if (!isObject(input) || !isObject(context)) return failed('invalid_input');
  if (Object.keys(input).length !== 0) return failed('invalid_input');
  const existing = existingOf(req);
  if (existing.kind === 'invalid') return failed('invalid_input');
  const cfg = configOf(deps);
  if (!cfg) return failed('app_config_missing');
  const callbackUrl = callbackOf(context.callbackUrl);
  if (callbackUrl === undefined) return failed('app_config_missing');
  if (!isText(context.state)) return failed('invalid_input');
  const start = { state: context.state, callbackUrl };
  if (existing.kind === 'app') {
    deps.addSecret?.(existing.app.clientSecret);
    if (existing.discovery) deps.addSecret?.(existing.discovery.clientSecret);
    return authorize(cfg, existing.app, start, { reauth: true, ...(existing.discovery ? { discovery: existing.discovery } : {}) });
  }
  if (existing.kind === 'discovery') {
    deps.addSecret?.(existing.discovery.clientSecret);
    return chooseDiscovery('GitHub の登録を続ける', existing.discovery);
  }
  return createDiscovery(deps, cfg, start);
}

/**
 * 保存済みの一覧用の App を使うか、作り直すかを利用者に選ばせる。
 * GitHub で消された事を葉は確実に知れないので、作り直すのは利用者が明示で選んだ時だけ（ADR 0006 D4）。
 */
function chooseDiscovery(title: string, discovery: Discovery): Step {
  return {
    kind: 'input',
    screen: {
      title,
      fields: [
        {
          name: 'app',
          label: `一覧用 App（${discovery.slug}）`,
          type: 'select',
          required: true,
          display: 'list',
          options: [
            { value: 'reuse', label: '作成済みの App を使う' },
            { value: 'recreate', label: 'App を作り直す（GitHub で削除した時だけ）' },
          ],
        },
      ],
      submitLabel: 'GitHub へ進む',
    },
    context: { v: CONTEXT_VERSION, phase: 'discovery-choice', discovery },
  };
}

function resumeDiscoveryChoice(req: Record<string, unknown>, ctx: Record<string, unknown>, event: Record<string, unknown>, deps: Deps): Step {
  const start = startOf(req.start);
  if ('reason' in start) return failed(start.reason);
  const discovery = discoveryOf(ctx.discovery);
  if (!discovery) return failed('invalid_input');
  const cfg = configOf(deps);
  if (!cfg) return failed('app_config_missing');
  const values = isObject(event.values) ? event.values : {};
  if (!Object.keys(values).every((k) => k === 'app')) return failed('invalid_input');
  if (values.app === 'reuse') return authorizeDiscovery(deps, cfg, discovery, start);
  return values.app === 'recreate' ? createDiscovery(deps, cfg, start) : failed('invalid_input');
}

/** 一覧用の App を作る form。保存済みの設定は、新しい App が出来て途中保存されるまで変わらない。 */
function createDiscovery(deps: Deps, cfg: Cfg, start: { state: string; callbackUrl: string }): Step {
  if (cfg.home === undefined) return failed('app_config_missing');
  const { callbackUrl } = start;
  const manifest = buildManifest({ name: manifestName(deps.random, 'superbash-list-'), url: cfg.home, callbackUrl, permissions: {} });
  return {
    kind: 'interaction',
    url: manifestAction(cfg.web, null, start.state),
    post: { fields: { manifest: JSON.stringify(manifest) } },
    autoSubmit: true,
    wait: { type: 'callback' },
    context: { v: CONTEXT_VERSION, phase: 'discovery-manifest' },
  };
}

/** 一覧用の App の認可。install はしない。 */
function authorizeDiscovery(deps: Deps, cfg: Cfg, discovery: Discovery, start: { state: string; callbackUrl: string }): Extract<Step, { kind: 'interaction' }> {
  deps.addSecret?.(discovery.clientSecret);
  const { url, code_verifier } = authorizeUrl(cfg, discovery.clientId, start);
  return {
    kind: 'interaction',
    url,
    wait: { type: 'callback' },
    context: { v: CONTEXT_VERSION, phase: 'discovery-oauth', discovery, code_verifier, redirect_uri: start.callbackUrl },
  };
}

/** 一覧用の App の設定を受け、共通側に保存させてから認可へ進む。 */
async function resumeDiscoveryManifest(req: Record<string, unknown>, event: Record<string, unknown>, deps: Deps): Promise<Step> {
  const start = startOf(req.start);
  if ('reason' in start) return failed(start.reason);
  const params = event.params;
  if (!isObject(params)) return failed('callback_invalid');
  const cfg = configOf(deps);
  if (!cfg) return failed('app_config_missing');
  const got = await convertManifest({
    call: (url, init) => call(deps, url, init),
    api: cfg.api,
    apiVersion: cfg.api_version,
    code: params.code,
    required: {},
    ...(deps.addSecret ? { addSecret: deps.addSecret } : {}),
  });
  if ('reason' in got) return failed(got.reason);
  const discovery = discoveryOf(got.app);
  if (!discovery) return failed('exchange_failed');
  return { ...authorizeDiscovery(deps, cfg, discovery, start), registration: { discovery } };
}

/** 一覧用の認可の code を替え、一覧を読み、認可を取り消してから対象を選ばせる。 */
async function resumeDiscoveryOauth(ctx: Record<string, unknown>, event: Record<string, unknown>, deps: Deps): Promise<Step> {
  const discovery = discoveryOf(ctx.discovery);
  const { code_verifier, redirect_uri } = ctx;
  if (!discovery || !isText(code_verifier) || !isText(redirect_uri)) return failed('invalid_input');
  deps.addSecret?.(discovery.clientSecret);
  const params = event.params;
  if (!isObject(params)) return failed('callback_invalid');
  if (params.error !== undefined) return failed('authorization_denied');
  if (!isText(params.code)) return failed('callback_invalid');
  const cfg = configOf(deps);
  if (!cfg) return failed('app_config_missing');
  const ex = await exchange(deps, cfg, discovery, params.code, redirect_uri, code_verifier);
  // App の値が通らない（消された・secret が無効）。理由を示して選び直させる。自動では試さない・作り直さない。
  if (ex && (ex.status === 404 || (isObject(ex.data) && ex.data.error === 'incorrect_client_credentials'))) {
    return chooseDiscovery('一覧用 App を使えない（GitHub で削除された可能性がある）', discovery);
  }
  if (!ex || ex.status !== 200 || !isObject(ex.data) || !isText(ex.data.access_token)) return failed('exchange_failed');
  deps.addSecret?.(ex.data.access_token);
  if (isText(ex.data.refresh_token)) deps.addSecret?.(ex.data.refresh_token);
  const basic = Buffer.from(`${discovery.clientId}:${discovery.clientSecret}`).toString('base64');
  deps.addSecret?.(basic);
  const owners = await lookupOwners(
    {
      get: (token, pathAndQuery) => apiGet(deps, cfg, token, pathAndQuery),
      revoke: (access_token) =>
        call(deps, `${cfg.api}/applications/${encodeURIComponent(discovery.clientId)}/grant`, {
          method: 'DELETE',
          headers: {
            Authorization: `Basic ${basic}`,
            Accept: 'application/vnd.github+json',
            'Content-Type': 'application/json',
            'X-GitHub-Api-Version': cfg.api_version,
          },
          body: JSON.stringify({ access_token }),
        }),
    },
    ex.data.access_token,
  );
  if (!owners) return failed('verification_failed');
  return {
    kind: 'input',
    screen: {
      title: 'GitHub の対象を選ぶ',
      fields: [
        {
          name: 'owner',
          label: '1 つ選択',
          type: 'select',
          required: true,
          display: 'list',
          options: owners.map((o) => ({ value: ownerValue(o), label: ownerLabel(o) })),
        },
      ],
      submitLabel: '次へ',
    },
    context: { v: CONTEXT_VERSION, phase: 'owner', owners, discovery },
  };
}

/** 選んだ対象を候補と照合し、操作の一覧を出す（複数選ぶ）。 */
function resumeOwner(ctx: Record<string, unknown>, event: Record<string, unknown>): Step {
  const owners = Array.isArray(ctx.owners) ? ctx.owners.map(ownerIn) : [];
  if (owners.length === 0 || owners.includes(undefined)) return failed('invalid_input');
  const values = isObject(event.values) ? event.values : {};
  if (!Object.keys(values).every((k) => k === 'owner')) return failed('invalid_input');
  const owner = (owners as Owner[]).find((o) => ownerValue(o) === values.owner);
  if (!owner) return failed('invalid_target_selection');
  return {
    kind: 'input',
    screen: {
      title: `対象: ${ownerLabel(owner)}`,
      fields: [
        {
          name: 'features',
          label: '利用する操作（複数選択可）',
          type: 'multiselect',
          required: true,
          display: 'list',
          options: Object.entries(FEATURES).map(([value, f]) => ({ value, label: f.label })),
        },
      ],
      submitLabel: 'GitHub の設定画面へ進む',
    },
    context: { v: CONTEXT_VERSION, phase: 'operations', owner, ...carried(ctx) },
  };
}

/** 選んだ操作と対象から manifest を組む。対象は画面の値ではなく、照合済みの context から取る。 */
function resumeOperations(req: Record<string, unknown>, ctx: Record<string, unknown>, event: Record<string, unknown>, deps: Deps): Step {
  const start = startOf(req.start);
  if ('reason' in start) return failed(start.reason);
  const owner = ownerIn(ctx.owner);
  if (!owner) return failed('invalid_input');
  const values = isObject(event.values) ? event.values : {};
  if (!Object.keys(values).every((k) => k === 'features')) return failed('invalid_input');
  const features = featuresOf(values.features);
  if (!features) return failed('invalid_feature_selection');
  return manifestStep(deps, start, features, owner.type === 'User' ? null : owner.login, { owner_id: owner.id, ...carried(ctx) });
}

/** 選んだ対象の id と一覧用の App の設定を、次の段へ運ぶ。無い物は足さない。 */
const carried = (ctx: Record<string, unknown>): Record<string, unknown> => ({
  ...(ctx.owner_id === undefined ? {} : { owner_id: ctx.owner_id }),
  ...(ctx.discovery === undefined ? {} : { discovery: ctx.discovery }),
});

/** 順 2: 選んだ操作の最小の権限で manifest の form を返す。org が null の時は個人。App はまだ無い。 */
function manifestStep(deps: Deps, start: { state: string; callbackUrl: string }, features: string[], org: string | null, rest: Record<string, unknown>): Step {
  const cfg = configOf(deps);
  if (!cfg || cfg.home === undefined) return failed('app_config_missing');
  const manifest = buildManifest({
    name: manifestName(deps.random),
    url: cfg.home,
    callbackUrl: start.callbackUrl,
    permissions: permissionsFor(features),
  });
  return {
    kind: 'interaction',
    url: manifestAction(cfg.web, org, start.state),
    post: { fields: { manifest: JSON.stringify(manifest) } },
    autoSubmit: true,
    wait: { type: 'callback' },
    context: { v: CONTEXT_VERSION, phase: 'manifest', features, ...rest },
  };
}

/** 順 3: manifest の code を conversion に替え、インストールの URL を返す。pem・webhook_secret は受けた所で捨てる。 */
async function resumeManifest(req: Record<string, unknown>, ctx: Record<string, unknown>, event: Record<string, unknown>, deps: Deps): Promise<Step> {
  const features = featuresOf(ctx.features);
  if (!features) return failed('invalid_input');
  const start = startOf(req.start);
  if ('reason' in start) return failed(start.reason);
  const params = event.params;
  if (!isObject(params)) return failed('callback_invalid');
  const cfg = configOf(deps);
  if (!cfg) return failed('app_config_missing');
  const got = await convertManifest({
    call: (url, init) => call(deps, url, init),
    api: cfg.api,
    apiVersion: cfg.api_version,
    code: params.code,
    required: permissionsFor(features),
    ...(deps.addSecret ? { addSecret: deps.addSecret } : {}),
  });
  if ('reason' in got) return failed(got.reason);
  // 段間と record に入れる形（4.2 の再認可で読める形）でなければ、作れた事にしない。
  const app = appOf(got.app);
  if (!app) return failed('exchange_failed');
  return {
    kind: 'interaction',
    url: installUrl(cfg.web, app.slug, start.state),
    wait: { type: 'callback' },
    context: { v: CONTEXT_VERSION, phase: 'setup', features, app, ...carried(ctx) },
  };
}

/** 順 4: setup の戻り。installation_id は信頼せずに持ち、ユーザー認可の URL を返す。 */
async function resumeSetup(req: Record<string, unknown>, ctx: Record<string, unknown>, event: Record<string, unknown>, deps: Deps): Promise<Step> {
  const plan = planOf(ctx);
  const app = appIn(ctx, deps);
  if (!plan || !app) return failed('invalid_input');
  const start = startOf(req.start);
  if ('reason' in start) return failed(start.reason);
  const params = event.params;
  if (!isObject(params)) return failed('callback_invalid');
  if (typeof params.installation_id !== 'string' || !/^[1-9]\d{0,15}$/.test(params.installation_id)) return failed('callback_invalid');
  const installation_id = Number(params.installation_id);
  const cfg = configOf(deps);
  if (!cfg) return failed('app_config_missing');
  return authorize(cfg, app, start, { ...carry(plan), installation_id, ...carried(ctx) });
}

interface Verified {
  account: { login: string; id: number; type: string };
  repositorySelection: 'all' | 'selected';
  repositories: { id: number; fullName: string }[];
  features: string[];
}

/** token で見える installation を全部読み、この App の物を探す（R2）。読み切れない時は undefined。 */
async function findInstallation(deps: Deps, cfg: Cfg, token: string, app: AppFromManifest): Promise<InstallationMatch | undefined> {
  const all: unknown[] = [];
  let done = false;
  for (let page = 1; page <= MAX_PAGES && !done; page++) {
    const res = await apiGet(deps, cfg, token, `/user/installations?per_page=${PER_PAGE}&page=${page}`);
    if (!res || res.status !== 200 || !isObject(res.data) || !Array.isArray(res.data.installations)) return undefined;
    all.push(...res.data.installations);
    done = res.data.installations.length < PER_PAGE;
  }
  if (!done) return undefined;
  return installationFor(all, app.slug);
}

/**
 * user access token で installation と repository を照合する（#100 順 4・順 5、GQ-5・GQ-8・GQ-18）。
 * - token で見える installation の一覧に id が無ければ、その id を確認済みとして扱わない。
 * - installation がこの App の物で、install 先が App の所有者である事を確かめる（仕様 5.1。public:false）。
 * - features が null（再認可）の時は、installation の実際の権限が満たす機能を候補として返す（登録する機能は R2 の確認で選ばせる）。1 つも無ければ permission_missing。
 */
async function verify(
  deps: Deps,
  cfg: Cfg,
  token: string,
  installationId: number,
  features: string[] | null,
  app: AppFromManifest,
): Promise<Verified | { reason: Reason }> {
  let inst: Record<string, unknown> | undefined;
  for (let page = 1; page <= MAX_PAGES && !inst; page++) {
    const res = await apiGet(deps, cfg, token, `/user/installations?per_page=${PER_PAGE}&page=${page}`);
    if (!res || res.status !== 200 || !isObject(res.data) || !Array.isArray(res.data.installations)) return { reason: 'verification_failed' };
    const list = res.data.installations;
    inst = list.find((i) => isObject(i) && i.id === installationId) as Record<string, unknown> | undefined;
    if (list.length < PER_PAGE) break;
  }
  if (!inst) return { reason: 'installation_not_found' };
  if (inst.app_slug !== app.slug) return { reason: 'installation_not_found' };
  if (inst.suspended_at !== null && inst.suspended_at !== undefined) return { reason: 'installation_suspended' };
  const account = inst.account;
  if (!isObject(account) || !isText(account.login) || !isId(account.id) || !isText(account.type)) return { reason: 'verification_failed' };
  if (!ownerMatches(app, account.login)) return { reason: 'verification_failed' };
  const selection = inst.repository_selection;
  if (selection !== 'all' && selection !== 'selected') return { reason: 'verification_failed' };
  const granted = features ?? Object.keys(FEATURES).filter((f) => permitsAll(inst.permissions, [f])).sort();
  if (granted.length === 0 || !permitsAll(inst.permissions, granted)) return { reason: 'permission_missing' };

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
  return { account: { login: account.login, id: account.id, type: account.type }, repositorySelection: selection, repositories, features: granted };
}

const isSeconds = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v) && v > 0;

/**
 * 順 5（初回）と R2（再認可）: code を交換し、installation と repository を照合して、登録対象の確認を求める。
 * 再認可で installation がまだ無い時は、同じ App のインストールの URL を返す（以後は順 4 から）。
 * 交換の失敗（App が消された・secret が無効を含む）は exchange_failed で止まり、初回の経路へ移らない。
 */
async function resumeOauth(req: Record<string, unknown>, ctx: Record<string, unknown>, event: Record<string, unknown>, deps: Deps): Promise<Step> {
  const plan = planOf(ctx);
  const app = appIn(ctx, deps);
  const { code_verifier, redirect_uri } = ctx;
  if (!plan || !app || !isText(code_verifier) || !isText(redirect_uri)) return failed('invalid_input');
  const known = ctx.installation_id;
  // installation の id を持たないのは、再認可の最初の認可だけ。
  if (known === undefined ? plan.features !== null : !isId(known)) return failed('invalid_input');
  const params = event.params;
  if (!isObject(params)) return failed('callback_invalid');
  if (params.error !== undefined) return failed('authorization_denied');
  if (!isText(params.code)) return failed('callback_invalid');
  const cfg = configOf(deps);
  if (!cfg) return failed('app_config_missing');

  const now = deps.now ?? Date.now;
  const ex = await exchange(deps, cfg, app, params.code, redirect_uri, code_verifier);
  const received = now();
  if (!ex || ex.status !== 200 || !isObject(ex.data) || !isText(ex.data.access_token)) return failed('exchange_failed');
  const t = ex.data;
  const access_token = t.access_token as string;
  deps.addSecret?.(access_token);
  if (isText(t.refresh_token)) deps.addSecret?.(t.refresh_token);
  // 期限の無い token を登録しない（#100 7.2）。
  if (!isSeconds(t.expires_in) || !isText(t.refresh_token) || !isSeconds(t.refresh_token_expires_in)) return failed('token_not_expiring');

  let installation_id: number;
  if (isId(known)) {
    installation_id = known;
  } else {
    const found = await findInstallation(deps, cfg, access_token, app);
    if (!found || found.kind === 'many') return failed('verification_failed');
    if (found.kind === 'none') {
      // token はここで捨てる。インストールの後の認可で取り直す。
      const start = startOf(req.start);
      if ('reason' in start) return failed(start.reason);
      return {
        kind: 'interaction',
        url: installUrl(cfg.web, app.slug, start.state),
        wait: { type: 'callback' },
        context: { v: CONTEXT_VERSION, phase: 'setup', reauth: true, app, ...carried(ctx) },
      };
    }
    installation_id = found.id;
  }

  const v = await verify(deps, cfg, access_token, installation_id, plan.features, app);
  if ('reason' in v) return failed(v.reason);
  // 一覧で選んだ対象と、install 先の account が同じ事を id で確かめる（#230）。
  if (ctx.owner_id !== undefined && v.account.id !== ctx.owner_id) return failed('verification_failed');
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
        // 再認可は機能の入力画面を通らないので、installation の権限が満たす候補をここで示して選ばせる（#100 5.3・6.1）。
        ...(plan.features === null
          ? [
              {
                name: 'features',
                label: '利用する機能',
                type: 'multiselect',
                required: true,
                options: v.features.map((value) => ({ value, label: FEATURES[value].label })),
              },
            ]
          : []),
      ],
    },
    context: {
      v: CONTEXT_VERSION,
      phase: 'confirm',
      // 再認可は候補だけを持つ（登録する機能は確認の入力で決まる）。初回は順 1 で選んだ機能。
      ...(plan.features === null ? { reauth: true, candidates: v.features } : { features: v.features }),
      app,
      ...(ctx.discovery === undefined ? {} : { discovery: ctx.discovery }),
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

/** 順 6・R3: 選んだ対象を候補と照合し、installation・対象・権限を照合し直して、期限を検査する。 */
async function resumeConfirm(ctx: Record<string, unknown>, event: Record<string, unknown>, deps: Deps): Promise<Step> {
  const reauth = ctx.reauth === true;
  if (ctx.reauth !== undefined && !reauth) return failed('invalid_input');
  // 初回は順 1 で選んだ機能。再認可は R2 で示した候補（機能そのものは持たない）。
  const offered = featuresOf(reauth ? ctx.candidates : ctx.features);
  if (!offered || (reauth ? ctx.features !== undefined : ctx.candidates !== undefined)) return failed('invalid_input');
  const app = appIn(ctx, deps);
  const { installation_id, account_id, target, access_token, access_token_expires_at, refresh_token, refresh_token_expires_at } = ctx;
  if (!app || !isId(installation_id) || !isId(account_id) || !isText(target)) return failed('invalid_input');
  const discovery = ctx.discovery === undefined ? undefined : discoveryOf(ctx.discovery);
  if (ctx.discovery !== undefined && !discovery) return failed('invalid_input');
  if (!isText(access_token) || !isText(refresh_token)) return failed('invalid_input');
  if (typeof access_token_expires_at !== 'number' || typeof refresh_token_expires_at !== 'number') return failed('invalid_input');
  deps.addSecret?.(access_token);
  deps.addSecret?.(refresh_token);
  // 確認画面で宣言した欄（初回は target、再認可は target と features）以外の key は受け付けない。
  // repository・owner の選択は GitHub の公式の画面だけで行う（#100 5.3・T01・T02、#149）。
  const declared = reauth ? ['target', 'features'] : ['target'];
  if (isObject(event.values) && !Object.keys(event.values).every((k) => declared.includes(k))) return failed('invalid_input');
  // 候補外の値は、やり直しの input にせず failed にする（#100 5.3）。
  const chosen = isObject(event.values) ? event.values.target : undefined;
  if (chosen !== target) return failed('invalid_target_selection');
  // 再認可の機能は、候補の中から利用者が選んだ物だけ。候補外は拒否し、権限が在る機能を黙って全部は登録しない。
  let features = offered;
  if (reauth) {
    const picked = featuresOf(isObject(event.values) ? event.values.features : undefined);
    if (!picked) return failed('invalid_feature_selection');
    if (!picked.every((f) => offered.includes(f))) return failed('feature_not_permitted');
    features = picked;
  }
  const cfg = configOf(deps);
  if (!cfg) return failed('app_config_missing');

  const v = await verify(deps, cfg, access_token, installation_id, features, app);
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
      // 登録の時だけ使う値（仕様 6.3・6.4）。共通側は利用の時にこの欄を除く。
      registration: registrationOf(app, discovery),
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

/** 画面へ出る所（screen・url・post）に client_secret が現れる step は返さない（仕様 6.4 の非露出の自己検査）。 */
function guarded(step: Step): Step {
  if (step.kind !== 'input' && step.kind !== 'interaction') return step;
  const shown = step.kind === 'input' ? step.screen : [step.url, step.post ?? null];
  const secrets = [appOf(step.context.app)?.clientSecret, discoveryOf(step.context.discovery)?.clientSecret];
  return secrets.some((s) => s !== undefined && holds(shown, s)) ? failed('invalid_input') : step;
}

async function route(req: Record<string, unknown>, deps: Deps): Promise<Step> {
  if (req.op === 'begin') return begin(req, deps);
  const event = req.event;
  if (!isObject(event)) return failed('invalid_input');
  if (event.type === 'input') {
    const choice = contextOf(req.context, 'discovery-choice');
    if (choice) return resumeDiscoveryChoice(req, choice, event, deps);
    const owner = contextOf(req.context, 'owner');
    if (owner) return resumeOwner(owner, event);
    const operations = contextOf(req.context, 'operations');
    if (operations) return resumeOperations(req, operations, event, deps);
    const confirm = contextOf(req.context, 'confirm');
    if (confirm) return resumeConfirm(confirm, event, deps);
    return failed('invalid_input');
  }
  if (event.type === 'callback') {
    if (contextOf(req.context, 'discovery-manifest')) return resumeDiscoveryManifest(req, event, deps);
    const discovery = contextOf(req.context, 'discovery-oauth');
    if (discovery) return resumeDiscoveryOauth(discovery, event, deps);
    const manifest = contextOf(req.context, 'manifest');
    if (manifest) return resumeManifest(req, manifest, event, deps);
    const setup = contextOf(req.context, 'setup');
    if (setup) return resumeSetup(req, setup, event, deps);
    const oauth = contextOf(req.context, 'oauth');
    if (oauth) return resumeOauth(req, oauth, event, deps);
    return failed('invalid_input');
  }
  // poll は GitHub では使わない。
  return failed('invalid_input');
}

/** 1 回の要求を処理して、次の step を返す。event の種類と context の段階が合わない要求は断る。 */
export async function handleRegistration(req: Record<string, unknown>, deps: Deps): Promise<Step> {
  return guarded(await route(req, deps));
}
