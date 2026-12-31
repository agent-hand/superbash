// github の登録で作った App の設定（registration.app）の型・検査・結果の組立て（#46。個別仕様 4.2・6.3・6.4）。
// - 値は共通側が begin の要求に載せた existing.registration.app だけから受ける。file・env・引数から読まない。
// - 形が違う（破損）時は invalid を返す。呼び手は明示の誤りで止まり、初回の経路へ移らない（App を作り直さない）。
// - throw しない。出力しない。none・invalid の結果に入力の値を入れない。

/** conversion で得て、context と credential record の registration.app で運ぶ App の設定。 */
export interface AppFromManifest {
  slug: string;
  clientId: string;
  clientSecret: string;
  ownerLogin: string;
}

const SLUG = /^[A-Za-z0-9][A-Za-z0-9-]*$/;
const LOGIN = /^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})$/;

const isObject = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
/** 空でなく、制御文字・空白を含まない文字列。 */
const isToken = (v: unknown): v is string => typeof v === 'string' && v !== '' && !/[\s\u0000-\u001f\u007f]/.test(v);
const lower = (s: string): string => s.replace(/[A-Z]/g, (c) => c.toLowerCase());

/** 形の検査。正しい時だけ、4 欄だけの新しい object を返す。余分な欄は写さない。 */
export function appOf(v: unknown): AppFromManifest | undefined {
  if (!isObject(v)) return undefined;
  const { slug, clientId, clientSecret, ownerLogin } = v;
  if (typeof slug !== 'string' || !SLUG.test(slug)) return undefined;
  if (!isToken(clientId) || !isToken(clientSecret)) return undefined;
  if (typeof ownerLogin !== 'string' || !LOGIN.test(ownerLogin)) return undefined;
  return { slug, clientId, clientSecret, ownerLogin };
}

/**
 * 一覧用の App の設定（#230、ADR 0006）。利用者個人の所有・非公開・権限なし。
 * 作った直後に registration.discovery へ保存し、同じ接続元の登録のやり直しで使い続ける（App を増やさないため）。
 */
export interface Discovery {
  slug: string;
  clientId: string;
  clientSecret: string;
}

export function discoveryOf(v: unknown): Discovery | undefined {
  if (!isObject(v)) return undefined;
  const { slug, clientId, clientSecret } = v;
  if (typeof slug !== 'string' || !SLUG.test(slug) || !isToken(clientId) || !isToken(clientSecret)) return undefined;
  return { slug, clientId, clientSecret };
}

export type Existing =
  | { kind: 'none' }
  | { kind: 'app'; app: AppFromManifest; discovery?: Discovery }
  | { kind: 'discovery'; discovery: Discovery }
  | { kind: 'invalid' };

/**
 * begin の要求から既存の App を読む。
 * - 要求に自分の欄 existing が無い → none（初回の経路）。
 * - existing.registration.app が正しい形 → app（再認可）。discovery が在れば一緒に返す（completed へ入れ直すため）。
 * - app が無く discovery が正しい形 → discovery（一覧用の App を使い、初回をやり直す）。
 * - existing が在るがそれ以外 → invalid（破損。初回へ移らない）。
 * existing の他の欄（古い token 等）は読まない・返さない。
 */
export function existingOf(req: Record<string, unknown>): Existing {
  if (!isObject(req) || !Object.hasOwn(req, 'existing')) return { kind: 'none' };
  const existing = req.existing;
  if (!isObject(existing) || !Object.hasOwn(existing, 'registration')) return { kind: 'invalid' };
  const registration = existing.registration;
  if (!isObject(registration)) return { kind: 'invalid' };
  const saved = Object.hasOwn(registration, 'discovery');
  const discovery = saved ? discoveryOf(registration.discovery) : undefined;
  if (saved && !discovery) return { kind: 'invalid' };
  if (!Object.hasOwn(registration, 'app')) return discovery ? { kind: 'discovery', discovery } : { kind: 'invalid' };
  const app = appOf(registration.app);
  return app ? { kind: 'app', app, ...(discovery ? { discovery } : {}) } : { kind: 'invalid' };
}

/** completed.credentials.registration に入れる値。入力の object を共有しない。 */
export function registrationOf(app: AppFromManifest, discovery?: Discovery): { app: AppFromManifest; discovery?: Discovery } {
  return {
    app: { slug: app.slug, clientId: app.clientId, clientSecret: app.clientSecret, ownerLogin: app.ownerLogin },
    ...(discovery ? { discovery: { ...discovery } } : {}),
  };
}

export type InstallationMatch = { kind: 'none' } | { kind: 'one'; id: number } | { kind: 'many' };

/** installations の配列から、app_slug が slug と一致する物を探す。object でない要素・id が不正な要素は数えない。 */
export function installationFor(installations: unknown[], slug: string): InstallationMatch {
  if (!Array.isArray(installations)) return { kind: 'none' };
  const ids: number[] = [];
  for (const i of installations) {
    if (!isObject(i) || i.app_slug !== slug) continue;
    const id = i.id;
    if (typeof id !== 'number' || !Number.isSafeInteger(id) || id <= 0) continue;
    if (!ids.includes(id)) ids.push(id);
  }
  if (ids.length === 0) return { kind: 'none' };
  if (ids.length === 1) return { kind: 'one', id: ids[0] as number };
  return { kind: 'many' };
}

/** installation の account の login が App の所有者と同じか（ASCII の大文字小文字を区別しない）。 */
export function ownerMatches(app: AppFromManifest, accountLogin: unknown): boolean {
  return typeof accountLogin === 'string' && accountLogin !== '' && lower(accountLogin) === lower(app.ownerLogin);
}

/** 値のどこか（入れ子の object・配列の文字列、および key）に secret が部分文字列として現れるか。循環は無い前提。 */
export function holds(value: unknown, secret: string): boolean {
  if (typeof secret !== 'string' || secret === '') return false;
  if (typeof value === 'string') return value.includes(secret);
  if (Array.isArray(value)) return value.some((v) => holds(v, secret));
  if (isObject(value)) return Object.entries(value).some(([k, v]) => k.includes(secret) || holds(v, secret));
  return false;
}
