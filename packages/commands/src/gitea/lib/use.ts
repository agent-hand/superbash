// gitea repo create・gitea release create が、登録済みの資格情報を使うための内部の部品（#112）。
// 共通側（Server）が stdin の 1 行の JSON `{"credentialRef":"gitea","credentials":{…}}` で渡す typed credential を検査する。
// 仕様: docs/specs/gitea-credential-use.md（#107 第 3 版、3313574）の 4.2〜4.8。公開の引数・出力の形・保存は足さない。
// - 検査の順: 形式 → 秘密の登録 → 対象（--url を正規化した値と credentials.url）→ scope → 期限。
// - どの失敗でも EnvError（終了 code 4）。git credential fill・環境変数・host の認証へ進まない。保存の根を読まない。
// - error の文に入れるのは、code の名前・葉の名前・--url の正規化した値・足りない scope の名前だけ。
//   scope が足りない時は code の名前を付けない（既存の体系に該当の名前が無い。仕様 4.7 の U-5）。
//   stdin の内容・credentials の値は入れない。
// - refresh はしない。refresh_token は redactor に登録するだけで、使わない。
// - 期限: expires_at が「現在の時刻 + 60 秒」より前なら expired（仕様 4.6）。expires_at が無ければ判定しない。

import { EnvError } from '../../lib/errors.ts';
import { readStdinText } from '../../lib/stdin.ts';

const CREDENTIAL_REF = 'gitea';
// header（Authorization: token <値>）に入れる値。空白・制御文字・ASCII の外の字を受けない。
const TOKEN_RE = /^[\x21-\x7e]+$/;
// 期限の余裕（仕様 4.6）。
const EXPIRY_MARGIN_MS = 60_000;

const isObject = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);
const isText = (v) => typeof v === 'string' && v !== '';

function parseLoose(text) {
  try {
    return JSON.parse(String(text));
  } catch {
    return undefined;
  }
}

function fail(code, leaf, detail) {
  return new EnvError(`${leaf}: 登録済みの資格情報を使えない${code ? `（${code}）` : ''}${detail ? `: ${detail}` : ''}`);
}

/** scopes が need を満たすか（write:<c> は同じカテゴリの read:<c> を満たす）。 */
function hasScope(scopes, need) {
  if (scopes.includes(need)) return true;
  return need.startsWith('read:') && scopes.includes(`write:${need.slice('read:'.length)}`);
}

// API を呼ぶ前に要る scope（仕様 4.5）。all は全部、any は少なくとも 1 つ。
const NEED = {
  'gitea release create': { all: ['write:repository'], any: [] },
  'gitea repo create': { all: ['read:user', 'write:repository'], any: ['write:user', 'write:organization'] },
};

function missingScopes(scopes, leaf) {
  const need = NEED[leaf];
  const missing = need.all.filter((s) => !hasScope(scopes, s));
  if (need.any.length > 0 && !need.any.some((s) => hasScope(scopes, s))) missing.push(need.any.join(' か '));
  return missing;
}

// code の名前は付けない（U-5）。終了 code 4 と、足りない scope の名前で示す。
const insufficient = (leaf, missing) => fail(undefined, leaf, `scope が足りない（${missing.join('・')}）。操作を選び直して再登録が要る`);

/**
 * stdin の資格情報を読んで検査する。通れば { token, scopes }。通らなければ EnvError（Gitea へは何も送っていない）。
 * @param cfg giteaTarget の結果（baseUrl は --url を正規化した値）
 * @param ctx runLeaf の ctx（addSecret を使う）
 * @param leaf 葉の名前（'gitea repo create'・'gitea release create'）
 */
async function stdinCredential(cfg, ctx, leaf, { readInput = () => readStdinText(), now = Date.now() } = {}) {
  let text;
  try {
    text = await readInput();
  } catch {
    throw fail('invalid_input', leaf);
  }
  const v = parseLoose(text);
  const c = isObject(v) && isObject(v.credentials) ? v.credentials : undefined;
  // 読めた時点で、他の検査より先に伏せる対象へ入れる（検査の結果に依らない）。
  if (c) {
    if (isText(c.access_token)) ctx.addSecret(c.access_token);
    if (isText(c.refresh_token)) ctx.addSecret(c.refresh_token);
  }
  const formOk =
    typeof text === 'string' &&
    /^[^\r\n]+\n?$/.test(text) &&
    isObject(v) &&
    v.credentialRef === CREDENTIAL_REF &&
    c !== undefined &&
    c.version === 1 &&
    isText(c.url) &&
    isText(c.login) &&
    Array.isArray(c.scopes) &&
    c.scopes.every((s) => typeof s === 'string') &&
    typeof c.scopes_verified === 'boolean' &&
    isText(c.access_token) &&
    TOKEN_RE.test(c.access_token) &&
    (c.refresh_token === undefined || typeof c.refresh_token === 'string') &&
    (c.expires_at === undefined || (typeof c.expires_at === 'string' && !Number.isNaN(Date.parse(c.expires_at))));
  if (!formOk) throw fail('invalid_input', leaf);

  // 対象の照合: --url を正規化した値と、文字列として同じ時だけ進む（別の対象への流用の禁止）。
  if (c.url !== cfg.baseUrl) throw fail('target_not_allowed', leaf, `${cfg.baseUrl} の資格情報で無い`);

  const missing = missingScopes(c.scopes, leaf);
  if (missing.length > 0) throw insufficient(leaf, missing);

  if (c.expires_at !== undefined && Date.parse(c.expires_at) < now + EXPIRY_MARGIN_MS) throw fail('expired', leaf, '期限が切れている。再登録が要る');

  return { token: c.access_token, scopes: c.scopes };
}

/** gitea repo create: GET /user の後、作成の POST の前の確認（本人の配下は write:user、organization の配下は write:organization）。 */
function requireOwnerScope(scopes, own, leaf) {
  const need = own ? 'write:user' : 'write:organization';
  if (!hasScope(scopes, need)) throw insufficient(leaf, [need]);
}

export { stdinCredential, requireOwnerScope };
