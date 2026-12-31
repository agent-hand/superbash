// github の登録の対象（個人・所属 Organization）の一覧（#230。docs/adr/0006-github-account-lookup-credential.md）。
// - 一覧用の App（利用者個人の所有・非公開・権限なし。install しない）の user token で、一覧を 1 度だけ読む。
// - 読み終えたら、読めたかに依らず認可を取り消す。取り消せない時は一覧を返さない。
// - token は結果に入れない（呼び手も context・credentials へ入れない）。
// - 誤りは固定の語だけ。応答の文・値を入れない。出力しない。throw しない。

const PER_PAGE = 100;
const MAX_PAGES = 50;
const REVOKE_TRIES = 3;
const LOGIN = /^[A-Za-z0-9](?:[A-Za-z0-9_-]{0,38})$/;

/** 登録の対象の候補。 */
export interface Owner {
  type: 'User' | 'Organization';
  id: number;
  login: string;
}

type Response = { status: number; data: unknown } | undefined;

export interface LookupIo {
  /** token を付けて API を読む。接続できない時は undefined。 */
  get: (token: string, pathAndQuery: string) => Promise<Response>;
  /** 一覧用の App の認可を取り消す（DELETE /applications/{client_id}/grant）。 */
  revoke: (token: string) => Promise<Response>;
}

const isObject = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const isId = (v: unknown): v is number => typeof v === 'number' && Number.isSafeInteger(v) && v > 0;

/** 一覧を読み、認可を取り消す。読み切れない・取り消せない時は undefined。 */
export async function lookupOwners(io: LookupIo, token: string): Promise<Owner[] | undefined> {
  const owners = await readOwners(io, token);
  for (let i = 0; i < REVOKE_TRIES; i++) {
    if ((await io.revoke(token))?.status === 204) return owners;
  }
  return undefined;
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
