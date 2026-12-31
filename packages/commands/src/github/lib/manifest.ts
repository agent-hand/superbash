// GitHub App Manifest flow の初回の経路（作成・conversion）。registration とは別 file（循環を避ける）。
// - 宛先は外から受けた基点 web・api の後ろへ path を足すだけ。この file に URL の定数を置かない。
// - failed の reason は固定の語だけ。code・secret・応答の文を入れない。console へ出さない。throw しない。

import crypto from 'node:crypto';

export interface AppFromManifest {
  slug: string;
  clientId: string;
  clientSecret: string;
  ownerLogin: string;
}

export type Call = (url: string, init: RequestInit) => Promise<{ status: number; data: unknown } | undefined>;

const LEVEL: Record<string, number> = { read: 1, write: 2, admin: 3 };
const CODE = /^[A-Za-z0-9_-]{1,200}$/;
const SLUG = /^[A-Za-z0-9][A-Za-z0-9-]*$/;
const OWNER = /^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})$/;

const isObject = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const isText = (v: unknown): v is string => typeof v === 'string' && v !== '';

/** App の名前: `superbash-` + 乱数 8 桁の hex（node:crypto の randomBytes(4)）。random を引数で差し替えられる。 */
export function manifestName(random?: () => Buffer): string {
  const bytes = (random ? random() : crypto.randomBytes(4)).subarray(0, 4);
  return `superbash-${bytes.toString('hex')}`;
}

/** 所有者の入力。undefined・空文字は個人。合う文字列だけ org。それ以外は受け付けない。 */
export function ownerOf(value: unknown): { org: string | null } | undefined {
  if (value === undefined || value === '') return { org: null };
  if (typeof value === 'string' && OWNER.test(value)) return { org: value };
  return undefined;
}

/** manifest の object。欄は 8 つだけ。callback は 3 か所とも同じ値。default_events と hook_attributes は付けない。 */
export function buildManifest(a: { name: string; url: string; callbackUrl: string; permissions: Record<string, string> }): Record<string, unknown> {
  return {
    name: a.name,
    url: a.url,
    redirect_url: a.callbackUrl,
    callback_urls: [a.callbackUrl],
    setup_url: a.callbackUrl,
    request_oauth_on_install: false,
    public: false,
    default_permissions: { ...a.permissions },
  };
}

function withState(path: string, state: string): string {
  const query = new URLSearchParams({ state });
  return `${path}?${query.toString()}`;
}

/** form の宛先。org が null の時は個人の App 作成、在る時は organization。 */
export function manifestAction(web: string, org: string | null, state: string): string {
  const path = org === null ? `${web}/settings/apps/new` : `${web}/organizations/${org}/settings/apps/new`;
  return withState(path, state);
}

/** install の開始 URL。 */
export function installUrl(web: string, slug: string, state: string): string {
  return withState(`${web}/apps/${slug}/installations/new`, state);
}

/** have が required（名前 → read|write|admin。read < write < admin）を全て満たすか。 */
function covers(have: unknown, required: Record<string, string>): boolean {
  if (!isObject(have) && Object.keys(required).length > 0) return false;
  for (const [name, need] of Object.entries(required)) {
    const got = isObject(have) ? have[name] : undefined;
    if (typeof got !== 'string' || !(LEVEL[got] >= LEVEL[need])) return false;
  }
  return true;
}

function redact(add: ((v: unknown) => void) | undefined, data: Record<string, unknown>): void {
  if (!add) return;
  for (const key of ['client_secret', 'pem', 'webhook_secret']) {
    const v = data[key];
    if (typeof v === 'string') add(v);
  }
}

/**
 * conversion。code が合わなければ要求を出さない。
 * 成功は slug・clientId・clientSecret・ownerLogin だけ。pem と webhook_secret は戻り値に入れず、保持しない。
 */
export async function convertManifest(a: {
  call: Call;
  api: string;
  apiVersion: string;
  code: unknown;
  required: Record<string, string>;
  addSecret?: (v: unknown) => void;
}): Promise<{ app: AppFromManifest } | { reason: 'callback_invalid' | 'exchange_failed' | 'permission_missing' }> {
  if (typeof a.code !== 'string' || !CODE.test(a.code)) return { reason: 'callback_invalid' };
  let res: { status: number; data: unknown } | undefined;
  try {
    res = await a.call(`${a.api}/app-manifests/${a.code}/conversions`, {
      method: 'POST',
      headers: {
        Accept: 'application/vnd.github+json',
        'X-GitHub-Api-Version': a.apiVersion,
      },
    });
  } catch {
    return { reason: 'exchange_failed' };
  }
  try {
    if (res && isObject(res.data)) redact(a.addSecret, res.data);
  } catch {
    return { reason: 'exchange_failed' };
  }
  if (!res || res.status !== 201 || !isObject(res.data)) return { reason: 'exchange_failed' };
  const data = res.data;
  const owner = data.owner;
  if (!isText(data.slug) || !SLUG.test(data.slug)) return { reason: 'exchange_failed' };
  if (!isText(data.client_id) || !isText(data.client_secret)) return { reason: 'exchange_failed' };
  if (!isObject(owner) || !isText(owner.login)) return { reason: 'exchange_failed' };
  if (!covers(data.permissions, a.required)) return { reason: 'permission_missing' };
  return {
    app: {
      slug: data.slug,
      clientId: data.client_id,
      clientSecret: data.client_secret,
      ownerLogin: owner.login,
    },
  };
}
