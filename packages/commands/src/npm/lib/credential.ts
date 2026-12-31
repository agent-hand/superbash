// 登録済みの資格情報（共通側が stdin の 1 行の JSON で渡す typed credential）を npm publish に使うための内部の部品。
// 仕様: docs/specs/npm-credential-use.md（#106）の 3.4〜3.8・5 章。公開の引数・manifest は足さない。
// - 検査: 型・credentialRef・npmjs 固定の registry・権限・期限・対象と package の名前の一致。
// - npm の CLI へ Token を渡す部品（一時の設定 file・env の隔離）と、stdin が無い時に host の設定へ寄せる読取りは持たない。
// error の文に stdin の内容・Token を入れない（項目の名前だけ）。

const NPMJS_REGISTRY = 'https://registry.npmjs.org/';
const CREDENTIAL_REF = 'npm';
// 空白・改行・引用符・${ } の展開に当たる字を受けない。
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

const invalid = (what) => ({ ok: false, error: `資格情報の入力が型に合わない（${what}）。npm は起動していない` });

/**
 * stdin の文字列を検査する。通れば { ok: true, token }、通らなければ { ok: false, error }（識別子は持たない。仕様の U-8）。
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
  if (expires <= now) return { ok: false, error: '資格情報の期限が過ぎている。npm は起動していない' };
  const mismatch = (why) => ({ ok: false, error: `資格情報の対象と package が一致しない（${why}）。npm は起動していない` });
  if (name === null) return mismatch('package の名前を読めない');
  if (c.targetType === 'package' ? name !== c.targetName : !name.startsWith(c.targetName + '/')) return mismatch('名前');
  return { ok: true, token: c.token };
}

export { NPMJS_REGISTRY, CREDENTIAL_REF, registerTokenSecret, checkCredential };
