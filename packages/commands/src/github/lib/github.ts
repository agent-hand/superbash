// github repo create・github release create: GitHub の REST API を node の fetch から呼ぶ（gh・git・curl を起動しない）。
// 資格情報の出所は stdin の 1 行の JSON `{credentialRef, credentials}` だけ（docs/specs/github-credential-use.md 5 章）。
// 環境変数の token・gh の設定・git の credential helper は読まない。stdin に無い時もそれらへ切り替えない。
// 宛先の host は固定（api.github.com・uploads.github.com）。公開の引数・env で変えられない。
// 試験の差し替えは、関数の第 3 引数 deps（fetch・readStdin・now）だけ。入口（command/*.ts）は deps を渡さない。

import fs from 'node:fs';
import path from 'node:path';

import * as common from '../../lib/common.ts';
import { EXIT } from '../../lib/errors.ts';
import { readStdinText } from '../../lib/stdin.ts';

const API_HOST = 'api.github.com';
const UPLOAD_HOST = 'uploads.github.com';
const API_ORIGIN = `https://${API_HOST}`;
const API_VERSION = '2022-11-28';
const REQUEST_TIMEOUT_MS = 120_000;
const UPLOAD_TIMEOUT_MS = 9 * 60_000;

const CREDENTIAL_REF = 'github';
const CREDENTIAL_KIND = 'github-app-user-token';
// installation の account の type（GitHub の応答の値）。この 2 つ以外では endpoint を推測しない。
const TYPE_ORG = 'Organization';
const TYPE_USER = 'User';
const REREGISTER = '登録をやり直す';

/** brief は固定の識別情報だけ（HTTP status・時間切れ・接続の失敗）。GitHub の応答の本文・request の中身を含まない。 */
class GithubError extends Error {
  brief;
  constructor(message, brief) {
    super(message);
    this.brief = brief;
  }
}

const asciiLower = (s) => s.replace(/[A-Z]/g, (c) => c.toLowerCase());
const enc = encodeURIComponent;

/**
 * stdin の資格情報を読んで検査する（仕様 5.3・5.6）。API は呼ばない。
 * 通れば { token, accountType }、通らなければ { exitCode, why }（why は固定の文で、受け取った値を入れない）。
 */
async function readCredentials(feature, owner, ctx, deps) {
  const env4 = (why) => ({ exitCode: EXIT.ENV, why });
  let text;
  try {
    text = await (deps.readStdin ? deps.readStdin() : readStdinText());
  } catch {
    return env4('stdin から資格情報を読めない');
  }
  if (typeof text !== 'string') return env4('stdin から資格情報を読めない');
  // 契約は 1 行の JSON。行末の改行 1 つだけを許し、それ以外の改行を含む入力（複数行）は成功にしない。
  const line = text.replace(/\r?\n$/, '');
  const multiLine = /[\r\n]/.test(line);
  let doc = null;
  let parsed = true;
  try {
    doc = JSON.parse(line);
  } catch {
    parsed = false;
  }
  const isObject = Boolean(doc) && typeof doc === 'object' && !Array.isArray(doc);
  const c = isObject && doc.credentials && typeof doc.credentials === 'object' && !Array.isArray(doc.credentials) ? doc.credentials : null;
  // 秘密は、検査の結果に依らず、他の何を出すより前に値の一致で伏せられるようにする（N-3）。
  if (c) {
    ctx.addSecret(c.accessToken);
    ctx.addSecret(c.refreshToken);
  }
  if (multiLine) return env4('stdin の資格情報が 1 行の JSON で無い（複数行）');
  if (!parsed) return env4('stdin の資格情報が JSON で無い');
  if (!isObject) return env4('stdin の資格情報が JSON の object で無い');
  if (doc.credentialRef !== CREDENTIAL_REF) return env4('資格情報の credentialRef が github で無い');
  if (!c) return env4('資格情報の credentials が object で無い');
  if (c.kind !== CREDENTIAL_KIND) return env4(`資格情報の kind が ${CREDENTIAL_KIND} で無い`);
  if (typeof c.accessToken !== 'string' || c.accessToken === '') return env4('資格情報に accessToken が無い');
  const account = c.account && typeof c.account === 'object' ? c.account : null;
  if (!account || typeof account.login !== 'string' || asciiLower(account.login) !== asciiLower(owner)) {
    return env4('資格情報の account が引数の owner と一致しない');
  }
  if (account.type !== TYPE_ORG && account.type !== TYPE_USER) return env4('資格情報の account.type が個人でも organization でも無い');
  if (!Array.isArray(c.features) || !c.features.includes(feature)) return env4(`資格情報の features に ${feature} が無い`);
  // 期限（5.6）。欠落・null・時刻として読めない物・過ぎた物は、API を呼ばずに失敗（終了 code 1）。
  const exp = typeof c.accessTokenExpiresAt === 'string' && c.accessTokenExpiresAt !== '' ? Date.parse(c.accessTokenExpiresAt) : NaN;
  if (!Number.isFinite(exp)) return { exitCode: EXIT.FAIL, why: `資格情報の期限（accessTokenExpiresAt）が無いか読めない。${REREGISTER}` };
  const now = deps.now ? deps.now() : Date.now();
  if (now >= exp) return { exitCode: EXIT.FAIL, why: `資格情報の期限が切れている。${REREGISTER}` };
  return { token: c.accessToken, accountType: account.type };
}

/** GitHub の応答の message（と errors の code）の先頭だけ。header・request の中身は入れない。 */
function responseDetail(data, text, ctx) {
  let msg = '';
  if (data && typeof data === 'object') {
    if (typeof data.message === 'string') msg = data.message;
    if (Array.isArray(data.errors)) {
      const codes = data.errors.map((e) => (e && typeof e === 'object' ? e.code || e.message : e)).filter((v) => typeof v === 'string');
      if (codes.length) msg += `（${codes.join(', ')}）`;
    }
  } else if (typeof text === 'string') {
    msg = text;
  }
  // 伏せるのは切り詰めの前。切り詰めた後では、秘密の断片が値の一致で伏せられずに残る。
  return ctx.redact(msg).split('\n').slice(0, 3).join('\n').slice(0, 300).trim();
}

function client(token, ctx, deps) {
  const doFetch = deps.fetch || fetch;
  return async function call(method, url, { json, binary, timeout = REQUEST_TIMEOUT_MS } = {}) {
    const u = new URL(url);
    // 固定の host 以外へは request を送らない（token を持ち出さない）。
    if (u.protocol !== 'https:' || (u.host !== API_HOST && u.host !== UPLOAD_HOST) || u.username || u.password) {
      throw new GithubError('宛先が GitHub の固定の host で無い（request を送らない）', '宛先が GitHub の固定の host で無い');
    }
    const label = `${method} ${u.pathname}`;
    const headers = { Authorization: `Bearer ${token}`, Accept: 'application/vnd.github+json', 'X-GitHub-Api-Version': API_VERSION, 'User-Agent': 'superbash-github' };
    let body;
    if (json !== undefined) {
      headers['Content-Type'] = 'application/json';
      body = JSON.stringify(json);
    } else if (binary !== undefined) {
      headers['Content-Type'] = 'application/octet-stream';
      headers['Content-Length'] = String(binary.length);
      body = binary;
    }
    let res;
    let text;
    try {
      res = await doFetch(u.href, { method, headers, body, redirect: 'manual', signal: AbortSignal.timeout(timeout) });
      text = await res.text();
    } catch (e) {
      const timedOut = Boolean(e) && (e.name === 'TimeoutError' || e.name === 'AbortError');
      const why = timedOut ? '時間切れ' : `接続できない: ${(e && e.cause && e.cause.code) || (e && e.name) || 'error'}`;
      throw new GithubError(ctx.redact(`${label}: ${why}`), timedOut ? '時間切れ' : '接続できない');
    }
    let data = null;
    try {
      data = JSON.parse(text);
    } catch {
      // JSON でない応答（204 など）
    }
    if (res.status >= 300) {
      const loc = res.status < 400 ? '（redirect は追わない）' : '';
      const hint = res.status === 401 ? `（認証の誤り。${REREGISTER}）` : '';
      const brief = `HTTP ${res.status}${loc}${hint}`;
      throw new GithubError(ctx.redact(`${label}: ${brief} ${responseDetail(data, text, ctx)}`.trim()), brief);
    }
    return data;
  };
}

const webUrl = (data, ctx) => (data && typeof data.html_url === 'string' && data.html_url !== '' ? ctx.redact(data.html_url) : null);

/** github repo create <owner/name> [--visibility public|private|internal] [--description d] */
async function repoCreate(values, ctx, deps = {}) {
  const repo = common.parseRepo(values.repo);
  const visibility = common.checkVisibility(values.visibility, ['public', 'private', 'internal']);
  common.checkDescription(values.description);
  const base = { repo: repo.full, visibility };
  const fail = (exitCode, why) => ({ exitCode, result: { ok: false, ...base, error: ctx.redact(`repo の作成が失敗: ${why}`) } });

  const cred = await readCredentials('repo.create', repo.owner, ctx, deps);
  ctx.stderr.write(`publish: github repo create: ${repo.full}（${visibility}）\n`);
  if (!cred.token) return fail(cred.exitCode, cred.why);

  const api = client(cred.token, ctx, deps);
  const org = cred.accountType === TYPE_ORG;
  const payload = org ? { name: repo.name, visibility } : { name: repo.name, private: visibility !== 'public' };
  // 個人の account の internal は葉で拒否せず、GitHub の応答に従う（5.5）。
  if (!org && visibility === 'internal') payload.visibility = 'internal';
  if (values.description !== undefined) payload.description = values.description;
  try {
    const data = await api('POST', org ? `${API_ORIGIN}/orgs/${enc(repo.owner)}/repos` : `${API_ORIGIN}/user/repos`, { json: payload });
    if (data && typeof data.visibility === 'string' && data.visibility !== visibility) {
      return fail(EXIT.FAIL, `GitHub が ${visibility} で作らなかった（作られた repo の公開範囲: ${data.visibility}）`);
    }
    return { exitCode: EXIT.OK, result: { ok: true, ...base, url: webUrl(data, ctx) } };
  } catch (e) {
    if (!(e instanceof GithubError)) throw e;
    return fail(EXIT.FAIL, e.message);
  }
}

/** release の応答の upload_url を、template を除いて確かめる。https の uploads.github.com で無ければ null。 */
function uploadBase(release) {
  if (!release || typeof release.upload_url !== 'string') return null;
  const i = release.upload_url.indexOf('{');
  let u;
  try {
    u = new URL(i > 0 ? release.upload_url.slice(0, i) : release.upload_url);
  } catch {
    return null;
  }
  if (u.protocol !== 'https:' || u.host !== UPLOAD_HOST || u.username || u.password) return null;
  u.search = '';
  u.hash = '';
  return u;
}

/** github release create [options] <owner/name> <tag> */
async function releaseCreate(values, ctx, deps = {}) {
  const repo = common.parseRepo(values.repo);
  const tag = common.checkTag(values.tag);
  common.checkTarget(values.target);
  const notes = common.readNotes(values.notesFile, ctx.cwd);
  const assets = common.resolveAssets(values.assets, ctx.cwd);
  const base = { repo: repo.full, tag, draft: values.draft, prerelease: values.prerelease, assets };
  const fail = (exitCode, why) => ({ exitCode, result: { ok: false, ...base, error: ctx.redact(`release の作成が失敗: ${why}`) } });

  const cred = await readCredentials('release.create', repo.owner, ctx, deps);
  ctx.stderr.write(`publish: github release create: ${repo.full} ${tag}（asset ${assets.length} 件）\n`);
  if (!cred.token) return fail(cred.exitCode, cred.why);

  const api = client(cred.token, ctx, deps);
  const releases = `${API_ORIGIN}/repos/${enc(repo.owner)}/${enc(repo.name)}/releases`;
  // asset があり --draft が無い時は、draft で作り、全件の添付の後に公開へ更新する（gh release create と同じ順）。
  const draftWhileUploading = assets.length > 0 && !values.draft;
  const payload = {
    tag_name: tag,
    name: values.title !== undefined ? values.title : tag,
    body: notes ? notes.text : '',
    draft: draftWhileUploading ? true : Boolean(values.draft),
    prerelease: Boolean(values.prerelease),
  };
  if (values.target !== undefined) payload.target_commitish = values.target;

  let release;
  try {
    release = await api('POST', releases, { json: payload });
  } catch (e) {
    if (!(e instanceof GithubError)) throw e;
    return fail(EXIT.FAIL, e.message);
  }
  if (assets.length === 0) return { exitCode: EXIT.OK, result: { ok: true, ...base, url: webUrl(release, ctx) } };

  const id = release && Number.isSafeInteger(release.id) && release.id > 0 ? release.id : null;
  // 後始末: 今回の実行で作った draft だけを消す。明示の --draft の release・既存の release・tag は消さない。
  // 添付・公開・後始末の失敗（F-5）の error は、固定の文と固定の識別情報（HTTP status・asset の basename）だけ。GitHub の応答の本文は入れない。
  const cleanup = async () => {
    if (!draftWhileUploading) return '--draft で作った release は残っている';
    if (id === null) return '今回作った draft は削除できなかった（release の id が応答に無い）';
    try {
      await api('DELETE', `${releases}/${id}`);
      return '今回作った draft は削除した';
    } catch (e) {
      if (!(e instanceof GithubError)) throw e;
      return `今回作った draft は削除できなかった（${e.brief}）`;
    }
  };

  const upload = uploadBase(release);
  if (!upload) return fail(EXIT.FAIL, `asset の添付先（upload_url）が https://${UPLOAD_HOST} で無い（送らない）。${await cleanup()}`);
  for (const abs of assets) {
    const name = path.basename(abs);
    try {
      const u = new URL(upload.href);
      u.searchParams.set('name', name);
      await api('POST', u.href, { binary: fs.readFileSync(abs), timeout: UPLOAD_TIMEOUT_MS });
    } catch (e) {
      const why = e instanceof GithubError ? e.brief : `file を読めない: ${(e && e.code) || 'error'}`;
      return fail(EXIT.FAIL, `asset の添付が失敗（${name}）: ${why}。${await cleanup()}`);
    }
  }
  if (!draftWhileUploading) return { exitCode: EXIT.OK, result: { ok: true, ...base, url: webUrl(release, ctx) } };
  if (id === null) return fail(EXIT.FAIL, `公開への更新が失敗: release の id が応答に無い。${await cleanup()}`);
  try {
    const published = await api('PATCH', `${releases}/${id}`, { json: { draft: false } });
    return { exitCode: EXIT.OK, result: { ok: true, ...base, url: webUrl(published, ctx) } };
  } catch (e) {
    if (!(e instanceof GithubError)) throw e;
    return fail(EXIT.FAIL, `公開への更新が失敗: ${e.brief}。${await cleanup()}`);
  }
}

export { repoCreate, releaseCreate };
