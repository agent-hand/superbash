// registry への直接の HTTP（#111。仕様 14.4.2・14.4.3・14.5・14.12 の S1）。
// node:https・node:http だけで出す。要求ごとに専用の Agent を作り、終わりに必ず片付ける。
// host の設定（process.env・.npmrc・env の proxy）、子 process、外部の HTTP library は使わない。redirect は追わない。
// 応答の本文・header・token・宛先の文字列を、error・log・例外に出さない。例外は投げず、結果の object で返す。
// 宛先は「登録先の origin と path の prefix」の内側に限る。外へ出る名前は HTTP を 1 件も出さずに断る（F5）。

import crypto from 'node:crypto';
import http from 'node:http';
import https from 'node:https';

/** ping の上限（現行の fetch-timeout 10000 と同じ。retry は 0）。 */
export const PING_TIMEOUT_MS = 10 * 1000;
/** publish の PUT の上限（現行の子 process の上限と同じ 9 分。retry は 0）。 */
export const PUT_TIMEOUT_MS = 9 * 60 * 1000;

/** 固定の文。関数はこの値と、整数の HTTP status・Node の error code（英大文字と数字と _ だけ）だけを error に入れる。 */
export const HTTP_ERRORS = Object.freeze({
  // ping。先頭は「registry に届かない」。「ローカルネットワーク制限」は現行の文と同じ案内。
  pingHead: 'registry に届かない',
  pingTail: 'publish は走らせていない。launchd 常駐の process では macOS のローカルネットワーク制限で届かない可能性がある。',
  pingTimeout: '時間切れ',
  pingConnect: '接続できない',
  pingNotOk: '2xx 以外の応答（redirect は追わない）',
  pingBadRegistry: 'registry の指定が https か loopback の http の絶対指定で無い',
  // publish。先頭は「npm publish が失敗: 」。
  publishHead: 'npm publish が失敗: ',
  publishBadRegistry: 'registry の指定が https か loopback の http の絶対指定で無い。HTTP は出していない',
  publishBadManifest: '入力が型に合わない（manifest）。HTTP は出していない',
  publishBadTarball: '入力が型に合わない（tarball）。HTTP は出していない',
  publishBadTag: '入力が型に合わない（tag）。HTTP は出していない',
  publishBadAccess: '入力が型に合わない（access）。HTTP は出していない',
  publishBadToken: '入力が型に合わない（token）。HTTP は出していない',
  publishBadName: 'package の名前が registry の宛先の範囲に収まらない。HTTP は出していない',
  publishTimeout: '時間切れ（上限 9 分）。registry の側で処理が済んだかは分からない',
  publishConnect: '接続の失敗',
  publishOtp: '2FA の確認（OTP）が要求された（HTTP 401）。OTP の入力と再試行は行わない',
  publishUnauthorized: '認証が拒否された（HTTP 401）。登録済みの資格情報が registry に受け付けられなかった',
  publishForbidden: '権限が無い（HTTP 403）',
  publishNotFound: '宛先が見つからない（HTTP 404）',
  publishConflict: '同じ version が既に在るか、競合した（HTTP 409）',
  publishRedirect: 'redirect の応答。redirect は追わない',
  publishClientError: '要求が拒否された',
  publishServerError: 'registry の側の障害',
  publishUnexpected: '想定外の応答',
});

const PACKAGE_NAME_RE = /^(?:@[A-Za-z0-9._~-]+[/])?[A-Za-z0-9._~-]+$/;
const ERROR_CODE_RE = /^[A-Z0-9_]{1,40}$/;
const OTP_RE = /(^|[^A-Za-z0-9_])otp($|[^A-Za-z0-9_])/i;
const DIGITS_RE = /^[0-9]{1,3}$/;
const USER_AGENT = 'superbash-commands';

// HTTP header・JSON の key に載せられない制御文字（改行を含む）の有無。
function hasControl(text) {
  for (let i = 0; i < text.length; i += 1) {
    const c = text.charCodeAt(i);
    if (c < 32 || c === 127 || c === 0x2028 || c === 0x2029) return true;
  }
  return false;
}

function isLoopbackHost(hostname) {
  const host = hostname.startsWith('[') && hostname.endsWith(']') ? hostname.slice(1, -1) : hostname;
  if (host === 'localhost' || host === '::1') return true;
  const parts = host.split('.');
  return parts.length === 4 && parts[0] === '127' && parts.every((p) => DIGITS_RE.test(p) && Number(p) <= 255);
}

// registry（末尾 '/' の絶対指定）に相対の path を繋ぎ、origin と path の prefix の内側に収まる時だけ URL を返す。
// 収まらない時（dot segment・'?'・'#'・バックスラッシュ・'//' で外へ出る、scheme が https でも loopback の http でも無い、など）は null。
function resolveDestination(registry, rel) {
  if (typeof registry !== 'string' || typeof rel !== 'string') return null;
  let base;
  try {
    base = new URL(registry);
  } catch {
    return null;
  }
  const okScheme = base.protocol === 'https:' || (base.protocol === 'http:' && isLoopbackHost(base.hostname));
  if (!okScheme) return null;
  if (base.username || base.password || base.search || base.hash || !base.pathname.endsWith('/')) return null;
  let url;
  try {
    url = new URL(rel, base);
  } catch {
    return null;
  }
  if (url.origin !== base.origin) return null;
  if (url.search || url.hash) return null;
  if (url.pathname !== base.pathname + rel) return null;
  return url;
}

function safeCode(err) {
  const code = err && typeof err.code === 'string' ? err.code : '';
  return ERROR_CODE_RE.test(code) ? code : '';
}

// 1 件の要求。応答の本文は捨てる（読まない・溜めない）。status と、401 の分類に使う otp の有無だけを返す。
// 結果: {kind:'response', status, otp} | {kind:'timeout'} | {kind:'error', code}
function send({ url, method, headers, body, timeoutMs }) {
  return new Promise((resolve) => {
    const lib = url.protocol === 'https:' ? https : http;
    const agent = new lib.Agent({ keepAlive: false });
    let settled = false;
    let timer = null;
    let req = null;
    let res = null;
    let seen = null;
    const done = (value) => {
      if (settled) return;
      settled = true;
      if (timer) clearTimeout(timer);
      try {
        if (res) res.destroy();
      } catch {
        // 片付けの失敗は無視する
      }
      try {
        if (req) req.destroy();
      } catch {
        // 同上
      }
      try {
        agent.destroy();
      } catch {
        // 同上
      }
      resolve(value);
    };
    const limit = Number.isFinite(timeoutMs) && timeoutMs > 0 ? timeoutMs : PUT_TIMEOUT_MS;
    // 応答の status を受け取った後の時間切れは、その status を結果にする。
    timer = setTimeout(() => done(seen || { kind: 'timeout' }), limit);
    try {
      req = lib.request(url, { method, headers, agent }, (r) => {
        res = r;
        const auth = r.headers['www-authenticate'];
        const authText = Array.isArray(auth) ? auth.join(',') : typeof auth === 'string' ? auth : '';
        seen = { kind: 'response', status: Number.isInteger(r.statusCode) ? r.statusCode : 0, otp: OTP_RE.test(authText) };
        r.on('end', () => done(seen));
        r.on('close', () => done(seen));
        r.on('error', () => done(seen));
        r.resume();
      });
      req.on('error', (err) => done(seen || { kind: 'error', code: safeCode(err) }));
      req.end(body);
    } catch (err) {
      done({ kind: 'error', code: safeCode(err) });
    }
  });
}

function isOk(status) {
  return status >= 200 && status <= 299;
}

/**
 * publish の宛先の検査（仕様 14.3 の 8）。HTTP を出す前に、name から組む URL が登録先の origin と path の prefix の内側に収まる事を確かめる。
 * putPackage の中の検査と同じ条件。ping より先に呼ぶ（K-50）。HTTP は出さない。
 * @param {{ registry: string, name: unknown }} opts registry は末尾 '/' の絶対指定。
 * @returns {{ ok: true } | { ok: false, error: string }}
 */
export function checkPublishTarget({ registry, name } = {}) {
  if (typeof name !== 'string') return publishFailure(HTTP_ERRORS.publishBadManifest);
  if (!PACKAGE_NAME_RE.test(name)) return publishFailure(HTTP_ERRORS.publishBadName);
  if (!resolveDestination(registry, '-/ping')) return publishFailure(HTTP_ERRORS.publishBadRegistry);
  if (!resolveDestination(registry, name.replace('/', '%2f'))) return publishFailure(HTTP_ERRORS.publishBadName);
  return { ok: true };
}

/**
 * registry の疎通を確かめる。GET <registry>-/ping。Authorization は付けない（token は受けても送らない）。
 * 成功は 2xx だけ。接続の失敗・時間切れ・2xx の他の応答（401・403・redirect を含む）は失敗。
 * @param {{ registry: string, token?: string, timeoutMs?: number }} opts registry は末尾 '/' の絶対指定。
 * @returns {Promise<{ ok: true } | { ok: false, error: string }>}
 */
export async function pingRegistry({ registry, token, timeoutMs = PING_TIMEOUT_MS } = {}) {
  void token;
  const fail = (why) => ({ ok: false, error: `${HTTP_ERRORS.pingHead}（${why}）。${HTTP_ERRORS.pingTail}` });
  const url = resolveDestination(registry, '-/ping');
  if (!url) return fail(HTTP_ERRORS.pingBadRegistry);
  const r = await send({
    url,
    method: 'GET',
    headers: { 'user-agent': USER_AGENT, accept: 'application/json' },
    body: undefined,
    timeoutMs,
  });
  if (r.kind === 'timeout') return fail(HTTP_ERRORS.pingTimeout);
  if (r.kind === 'error') return fail(r.code ? `${HTTP_ERRORS.pingConnect}: ${r.code}` : HTTP_ERRORS.pingConnect);
  if (!isOk(r.status)) return fail(`${HTTP_ERRORS.pingNotOk}: HTTP ${r.status}`);
  return { ok: true };
}

function publishFailure(sentence) {
  return { ok: false, error: HTTP_ERRORS.publishHead + sentence };
}

// status と otp の有無だけで分類した固定の文。
function classify(status, otp) {
  if (status === 401) return otp ? HTTP_ERRORS.publishOtp : HTTP_ERRORS.publishUnauthorized;
  if (status === 403) return HTTP_ERRORS.publishForbidden;
  if (status === 404) return HTTP_ERRORS.publishNotFound;
  if (status === 409) return HTTP_ERRORS.publishConflict;
  if (status >= 300 && status <= 399) return `${HTTP_ERRORS.publishRedirect}（HTTP ${status}）`;
  if (status >= 400 && status <= 499) return `${HTTP_ERRORS.publishClientError}（HTTP ${status}）`;
  if (status >= 500 && status <= 599) return `${HTTP_ERRORS.publishServerError}（HTTP ${status}）`;
  return `${HTTP_ERRORS.publishUnexpected}（HTTP ${status}）`;
}

// libnpmpublish 9.0.9 の buildMetadata と同じ形の body（_npmVersion は足さない。葉は npm では無い）。
function buildBody({ manifest, tarball, tag, access, registry }) {
  const version = manifest.version;
  const name = manifest.name;
  const entry = JSON.parse(JSON.stringify(manifest));
  const tarballName = `${name}-${version}.tgz`;
  const sha512 = crypto.createHash('sha512').update(tarball).digest('base64');
  const sha1 = crypto.createHash('sha1').update(tarball).digest('hex');
  // dist.tarball は 9.0.9 と同じく、登録先に <name>/-/<tarballName> を繋ぎ、scheme の https は http にする。
  let tarballHref = new URL(`${name}/-/${tarballName}`, registry).href;
  if (tarballHref.startsWith('https:')) tarballHref = `http:${tarballHref.slice('https:'.length)}`;
  entry._id = `${name}@${version}`;
  entry.dist = { ...(entry.dist && typeof entry.dist === 'object' ? entry.dist : {}), integrity: `sha512-${sha512}`, shasum: sha1, tarball: tarballHref };
  entry._nodeVersion = process.versions.node;
  return {
    _id: name,
    name,
    description: manifest.description,
    'dist-tags': { [tag]: version },
    versions: { [version]: entry },
    access,
    _attachments: {
      [tarballName]: { content_type: 'application/octet-stream', data: tarball.toString('base64'), length: tarball.length },
    },
  };
}

/**
 * package を registry へ公開する。PUT <registry><escape した name>。token を付ける要求はこの 1 件だけ。
 * 成功は 2xx だけで、応答の本文の値は使わない。
 * @param {{ registry: string, token: string, manifest: object, tarball: Buffer, tag: string, access?: 'public'|'restricted'|null, timeoutMs?: number }} opts
 * @returns {Promise<{ ok: true } | { ok: false, error: string }>}
 */
export async function putPackage({ registry, token, manifest, tarball, tag, access = null, timeoutMs = PUT_TIMEOUT_MS } = {}) {
  if (typeof token !== 'string' || token === '' || hasControl(token)) return publishFailure(HTTP_ERRORS.publishBadToken);
  if (!manifest || typeof manifest !== 'object' || Array.isArray(manifest)) return publishFailure(HTTP_ERRORS.publishBadManifest);
  if (typeof manifest.name !== 'string' || typeof manifest.version !== 'string' || manifest.version === '') {
    return publishFailure(HTTP_ERRORS.publishBadManifest);
  }
  if (!Buffer.isBuffer(tarball) || tarball.length === 0) return publishFailure(HTTP_ERRORS.publishBadTarball);
  if (typeof tag !== 'string' || tag === '' || hasControl(tag)) return publishFailure(HTTP_ERRORS.publishBadTag);
  if (access !== null && access !== 'public' && access !== 'restricted') return publishFailure(HTTP_ERRORS.publishBadAccess);
  if (!PACKAGE_NAME_RE.test(manifest.name)) return publishFailure(HTTP_ERRORS.publishBadName);
  if (!resolveDestination(registry, '-/ping')) return publishFailure(HTTP_ERRORS.publishBadRegistry);
  const url = resolveDestination(registry, manifest.name.replace('/', '%2f'));
  if (!url) return publishFailure(HTTP_ERRORS.publishBadName);
  let payload;
  try {
    payload = Buffer.from(JSON.stringify(buildBody({ manifest, tarball, tag, access, registry })), 'utf8');
  } catch {
    return publishFailure(HTTP_ERRORS.publishBadManifest);
  }
  const r = await send({
    url,
    method: 'PUT',
    headers: {
      authorization: `Bearer ${token}`,
      'content-type': 'application/json',
      'content-length': String(payload.length),
      'user-agent': USER_AGENT,
    },
    body: payload,
    timeoutMs,
  });
  if (r.kind === 'timeout') return publishFailure(HTTP_ERRORS.publishTimeout);
  if (r.kind === 'error') return publishFailure(r.code ? `${HTTP_ERRORS.publishConnect}: ${r.code}` : HTTP_ERRORS.publishConnect);
  if (isOk(r.status)) return { ok: true };
  return publishFailure(classify(r.status, r.otp));
}
