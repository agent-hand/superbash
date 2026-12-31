// github の登録の対象（個人・所属 Organization）の一覧の取得（#230。docs/adr/0006-github-account-lookup-credential.md）。
// - 公式 OAuth App の device flow で認可を受け、一覧を 1 度だけ読む。client secret は使わない・受けない。
// - 要求する scope は read:org だけ。返った scope が違えば使わない。
// - 得た token は一覧を読み終えたら捨てる。結果に入れない（呼び手も context・credentials へ入れない）。
// - 宛先は外から受けた基点 web・api の後ろへ path を足すだけ。この file に URL の定数を置かない。
// - 誤りは固定の語だけ。応答の文・値を入れない。出力しない。throw しない。

export const LOOKUP_SCOPE = 'read:org';
const DEVICE_GRANT = 'urn:ietf:params:oauth:grant-type:device_code';
/** 共通側の poll の間隔の範囲（docs/specs/credential-interface.md。1〜30 秒）。 */
const INTERVAL_MIN_MS = 1_000;
const INTERVAL_MAX_MS = 30_000;
const DEFAULT_INTERVAL_S = 5;
const SLOW_DOWN_S = 5;
const PER_PAGE = 100;
const MAX_PAGES = 50;
const USER_CODE = /^[A-Za-z0-9]{1,16}(?:-[A-Za-z0-9]{1,16})?$/;
const LOGIN = /^[A-Za-z0-9](?:[A-Za-z0-9_-]{0,38})$/;

export type LookupReason =
  | 'invalid_input'
  | 'app_config_missing'
  | 'authorization_denied'
  | 'exchange_failed'
  | 'permission_missing'
  | 'verification_failed'
  | 'token_expired';

/** 登録の対象の候補。 */
export interface Owner {
  type: 'User' | 'Organization';
  id: number;
  login: string;
}

/** 認可待ちの間だけ context で運ぶ値。deviceCode は画面へ出さない。 */
export interface Device {
  deviceCode: string;
  userCode: string;
  intervalMs: number;
  expiresAt: number;
}

export interface LookupIo {
  /** redirect を追わずに呼ぶ。接続できない時は undefined。 */
  call: (url: string, init: RequestInit) => Promise<{ status: number; data: unknown } | undefined>;
  /** token を付けて API を読む。 */
  get: (token: string, pathAndQuery: string) => Promise<{ status: number; data: unknown } | undefined>;
  web: string;
  clientId: string;
  now: () => number;
  addSecret?: (v: unknown) => void;
}

const isObject = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const isText = (v: unknown): v is string => typeof v === 'string' && v !== '';
const isId = (v: unknown): v is number => typeof v === 'number' && Number.isSafeInteger(v) && v > 0;
const isSeconds = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v) && v > 0;

/** 認可を入れる公式の画面。応答の verification_uri は使わない。 */
export const deviceUrl = (web: string): string => `${web}/login/device`;

function form(io: LookupIo, path: string, fields: Record<string, string>) {
  return io.call(`${io.web}${path}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/x-www-form-urlencoded', Accept: 'application/json' },
    body: new URLSearchParams(fields).toString(),
  });
}

/** device code を求める。 */
export async function startDevice(io: LookupIo): Promise<Device | { reason: LookupReason }> {
  const res = await form(io, '/login/device/code', { client_id: io.clientId, scope: LOOKUP_SCOPE });
  if (!res || !isObject(res.data)) return { reason: 'exchange_failed' };
  const d = res.data;
  if (isText(d.device_code)) io.addSecret?.(d.device_code);
  if (isText(d.error)) return { reason: errorOf(d.error) };
  if (res.status !== 200 || !isText(d.device_code) || !isText(d.user_code) || !USER_CODE.test(d.user_code) || !isSeconds(d.expires_in)) {
    return { reason: 'exchange_failed' };
  }
  const intervalMs = Math.max(INTERVAL_MIN_MS, Math.ceil((isSeconds(d.interval) ? d.interval : DEFAULT_INTERVAL_S) * 1000));
  if (intervalMs > INTERVAL_MAX_MS) return { reason: 'exchange_failed' };
  return { deviceCode: d.device_code, userCode: d.user_code, intervalMs, expiresAt: io.now() + d.expires_in * 1000 };
}

/** context から読む。形が違えば undefined。 */
export function deviceOf(v: unknown): Device | undefined {
  if (!isObject(v)) return undefined;
  const { deviceCode, userCode, intervalMs, expiresAt } = v;
  if (!isText(deviceCode) || !isText(userCode) || !USER_CODE.test(userCode)) return undefined;
  if (!isId(intervalMs) || intervalMs < INTERVAL_MIN_MS || intervalMs > INTERVAL_MAX_MS || !isSeconds(expiresAt)) return undefined;
  return { deviceCode, userCode, intervalMs, expiresAt };
}

function errorOf(error: string): LookupReason {
  if (error === 'access_denied') return 'authorization_denied';
  if (error === 'expired_token') return 'token_expired';
  if (error === 'device_flow_disabled' || error === 'incorrect_client_credentials') return 'app_config_missing';
  return 'exchange_failed';
}

export type Polled = { kind: 'wait'; device: Device } | { kind: 'owners'; owners: Owner[] } | { kind: 'failed'; reason: LookupReason };

/** 認可の結果を 1 度だけ確かめる。認可済みなら一覧まで読み、token は捨てる。 */
export async function pollDevice(io: LookupIo, device: Device): Promise<Polled> {
  if (io.now() >= device.expiresAt) return { kind: 'failed', reason: 'token_expired' };
  const res = await form(io, '/login/oauth/access_token', { client_id: io.clientId, device_code: device.deviceCode, grant_type: DEVICE_GRANT });
  if (!res || !isObject(res.data)) return { kind: 'failed', reason: 'exchange_failed' };
  const t = res.data;
  for (const v of [t.access_token, t.refresh_token]) if (isText(v)) io.addSecret?.(v);
  if (t.error === 'authorization_pending') return { kind: 'wait', device };
  if (t.error === 'slow_down') {
    // 応答の新しい間隔に従う。無い時は 5 秒足す。前より短くはしない。
    const added = device.intervalMs + SLOW_DOWN_S * 1000;
    const intervalMs = isSeconds(t.interval) ? Math.max(device.intervalMs, Math.ceil(t.interval * 1000)) : added;
    if (intervalMs > INTERVAL_MAX_MS) return { kind: 'failed', reason: 'exchange_failed' };
    return { kind: 'wait', device: { ...device, intervalMs } };
  }
  if (t.error !== undefined) return { kind: 'failed', reason: isText(t.error) ? errorOf(t.error) : 'exchange_failed' };
  if (res.status !== 200 || !isText(t.access_token)) return { kind: 'failed', reason: 'exchange_failed' };
  const scopes = typeof t.scope === 'string' ? t.scope.split(/[\s,]+/).filter((s) => s !== '') : [];
  if (scopes.length !== 1 || scopes[0] !== LOOKUP_SCOPE) return { kind: 'failed', reason: 'permission_missing' };
  const owners = await readOwners(io, t.access_token);
  return owners ? { kind: 'owners', owners } : { kind: 'failed', reason: 'verification_failed' };
}

/** 個人と、有効な所属 Organization を全部読む。読み切れない・形が違う時は undefined（途中までの一覧を返さない）。 */
async function readOwners(io: LookupIo, token: string): Promise<Owner[] | undefined> {
  const me = await io.get(token, '/user');
  if (!me || me.status !== 200) return undefined;
  const user = ownerOfAccount('User', me.data);
  if (!user) return undefined;
  const orgs = new Map<number, Owner>();
  for (let page = 1; page <= MAX_PAGES; page++) {
    const res = await io.get(token, `/user/memberships/orgs?state=active&per_page=${PER_PAGE}&page=${page}`);
    if (!res || res.status !== 200 || !Array.isArray(res.data)) return undefined;
    for (const m of res.data) {
      if (!isObject(m) || m.state !== 'active') return undefined;
      const org = ownerOfAccount('Organization', m.organization);
      if (!org) return undefined;
      orgs.set(org.id, org);
    }
    if (res.data.length < PER_PAGE) {
      return [user, ...[...orgs.values()].sort((a, b) => (a.login.toLowerCase() < b.login.toLowerCase() ? -1 : 1))];
    }
  }
  return undefined;
}

function ownerOfAccount(type: Owner['type'], v: unknown): Owner | undefined {
  if (!isObject(v) || !isId(v.id) || typeof v.login !== 'string' || !LOGIN.test(v.login)) return undefined;
  return { type, id: v.id, login: v.login };
}

/** context から候補を 1 つ読む。形が違えば undefined。 */
export function ownerIn(v: unknown): Owner | undefined {
  if (!isObject(v) || (v.type !== 'User' && v.type !== 'Organization')) return undefined;
  return ownerOfAccount(v.type, v);
}

/** 画面の選択肢の値。login ではなく id で見分ける。 */
export const ownerValue = (o: Owner): string => `${o.type}:${o.id}`;
export const ownerLabel = (o: Owner): string => `${o.login}（${o.type === 'User' ? '個人' : 'Organization'}）`;
