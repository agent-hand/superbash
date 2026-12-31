'use strict';
// #102 Gitea 直接 PAT 登録（docs/specs/gitea-credential-registration.md 第 4 版 9.1）の独立試験の共通 fixture。
// 黒箱。製品の内部 module は require しない。既存の helper（gitea-registration.js）の process 起動・snapshot を再利用する。
// 合成の Gitea は 127.0.0.1 だけで待ち、模す経路は GET /api/v1/version・POST /api/v1/users/{username}/tokens・GET /api/v1/user の 3 つ。
// /login/oauth/ の経路は持たない（来た要求は記録し、0 件である事を試験の側で確かめる）。
// 値は全て合成。実際の Gitea・実 ID・password・Token は使わない。

const assert = require('node:assert/strict');
const http = require('node:http');

const B = require('./gitea-registration');

// 合成値。token は #112 の TOKEN_RE（/^[\x21-\x7e]+$/）に合う 40 字の 16 進。互いに部分文字列にならない。
const PAT = Object.freeze({
  username: 'alice',
  password: 'syn-pw-4c8e1f07a9d35b62e0c7',
  token: '5f3a9c1d7e8b2046aa91c3d5e7f9012b4d6a8c0e',
  hostToken: B.SYN.hostToken,
});

/** Authorization: Basic の値（base64 の部分）。 */
const basicOf = (username, password) => Buffer.from(`${username}:${password}`, 'utf8').toString('base64');

// 仕様 5.6 の語。assertNoSecretLeak は opts.reasons を渡した時だけ照合する。
const REASONS_DRAFT = Object.freeze([
  'invalid_input',
  'invalid_url',
  'insecure_transport',
  'unsupported_version',
  'invalid_scope_selection',
  'authentication_failed',
  'issue_failed',
  'scope_mismatch',
  'verification_failed',
]);

const SECRETS = [
  ['password', PAT.password],
  ['token', PAT.token],
  ['basic', basicOf(PAT.username, PAT.password)],
  ['hostToken', PAT.hostToken],
];
function redact(text) {
  let s = String(text);
  for (const [name, value] of SECRETS) s = s.split(value).join(`<syn:${name}>`);
  return s;
}
/** 条件が偽なら、actual・expected を持たない AssertionError を投げる（値を表示しない）。 */
function check(cond, message) {
  if (!cond) throw new assert.AssertionError({ message: redact(message) });
}

function normalizePrefix(prefix) {
  if (prefix === undefined || prefix === null || prefix === '') return '';
  let p = String(prefix);
  if (!p.startsWith('/')) p = `/${p}`;
  return p.replace(/\/+$/, '');
}

const ISSUE_ROUTE = /^\/api\/v1\/users\/([^/]+)\/tokens$/;
const CONFIG_KEYS = ['version', 'versionResponse', 'issue', 'user', 'login'];

// 発行の応答から、後の GET /user で受理する値を取り出す（201 で sha1 が空でない文字列の時だけ）。
function issuedOf(resp) {
  if (!resp || resp.status !== 201) return null;
  let body = resp.body;
  if (typeof body === 'string') {
    try {
      body = JSON.parse(body);
    } catch {
      return null;
    }
  }
  return body && typeof body.sha1 === 'string' && body.sha1 !== '' ? body.sha1 : null;
}

/**
 * 127.0.0.1 の空き port の合成の Gitea。
 * opts: { prefix?, version?, versionResponse?: {status, body, headers?},
 *         issue?: {status, body, headers?} | 'hangup' | (record) => {status, body, headers?} | 'hangup',
 *         user?: {status, body, headers?}, login? }
 * 既定: 版 1.23.0。POST …/tokens は 201 と {id, name: 要求の name, sha1: PAT.token, token_last_eight, scopes: 要求の scopes}。
 *       GET /api/v1/user は Authorization が `token <発行した値>` の時だけ 200 {login}、他は 401。
 * 記録: method・path（percent-encoding のまま）・route（prefix を除いた path）・authorization・contentType・otp・bodyText・json。
 */
async function startGitea(opts = {}) {
  const prefix = normalizePrefix(opts.prefix);
  const cfg = {};
  for (const k of CONFIG_KEYS) if (k in opts) cfg[k] = opts[k];
  const requests = [];
  let issued = null;

  const server = http.createServer((req, res) => {
    const chunks = [];
    req.on('data', (c) => chunks.push(c));
    req.on('end', () => {
      const bodyText = Buffer.concat(chunks).toString('utf8');
      const rawUrl = String(req.url);
      const q = rawUrl.indexOf('?');
      const rawPath = q < 0 ? rawUrl : rawUrl.slice(0, q);
      const inPrefix = prefix === '' || rawPath === prefix || rawPath.startsWith(`${prefix}/`);
      const route = inPrefix ? rawPath.slice(prefix.length) || '/' : rawPath;
      let json = null;
      try {
        json = JSON.parse(bodyText);
      } catch {
        // JSON でない body は null
      }
      const record = {
        method: req.method,
        path: rawPath,
        route,
        rawUrl,
        authorization: req.headers.authorization ?? null,
        contentType: req.headers['content-type'] ?? null,
        otp: req.headers['x-gitea-otp'] ?? null,
        headers: req.headers,
        bodyText,
        json,
      };
      requests.push(record);

      const send = (status, body, headers = {}) => {
        const isText = typeof body === 'string';
        const type = isText ? 'text/plain' : 'application/json';
        const payload = body === undefined || body === null ? '' : isText ? body : JSON.stringify(body);
        res.writeHead(status, { 'Content-Type': type, ...headers });
        res.end(payload);
      };

      if (!inPrefix) return send(404, { message: 'not found' });
      if (req.method === 'GET' && route === '/api/v1/version') {
        const vr = cfg.versionResponse;
        if (vr) return send(vr.status, vr.body, vr.headers);
        return send(200, { version: cfg.version ?? '1.23.0' });
      }
      if (req.method === 'POST' && ISSUE_ROUTE.test(route)) {
        let issue = cfg.issue;
        if (typeof issue === 'function') issue = issue(record);
        if (issue === 'hangup') {
          req.socket.destroy(); // 応答せずに接続を切る
          return undefined;
        }
        if (issue) {
          issued = issuedOf(issue);
          return send(issue.status, issue.body, issue.headers);
        }
        const body = json !== null && typeof json === 'object' && !Array.isArray(json) ? json : {};
        issued = PAT.token;
        return send(201, {
          id: 1,
          name: body.name,
          sha1: PAT.token,
          token_last_eight: PAT.token.slice(-8),
          scopes: body.scopes,
        });
      }
      if (req.method === 'GET' && route === '/api/v1/user') {
        if (cfg.user) return send(cfg.user.status, cfg.user.body, cfg.user.headers);
        if (issued !== null && record.authorization === `token ${issued}`) {
          return send(200, { login: cfg.login ?? PAT.username });
        }
        return send(401, { message: 'unauthorized' });
      }
      return send(404, { message: 'not found' });
    });
  });
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const { port } = server.address();
  const origin = `http://127.0.0.1:${port}`;
  return {
    url: `${origin}${prefix}`,
    origin,
    port,
    requests,
    set(next) {
      if ('prefix' in next) throw new Error('startGitea: prefix は起動後に変えられない');
      for (const k of CONFIG_KEYS) if (k in next) cfg[k] = next[k];
    },
    requestsOf(method, route) {
      const m = String(method).toUpperCase();
      return requests.filter((r) => r.method === m && r.route === route);
    },
    /** POST …/users/{username}/tokens の要求。 */
    issueRequests() {
      return requests.filter((r) => r.method === 'POST' && ISSUE_ROUTE.test(r.route));
    },
    /** /login/oauth/ への要求（0 件のはず）。 */
    oauthRequests() {
      return requests.filter((r) => r.route.startsWith('/login/oauth'));
    },
    close() {
      const closed = new Promise((resolve) => server.close(resolve));
      if (typeof server.closeAllConnections === 'function') server.closeAllConnections();
      return closed;
    },
  };
}

/** 使い捨ての env・dir。OAuth client の設定の環境変数は渡さない（第 4 版は client の設定を使わない）。 */
function makeCtx(t, { extraEnv, gitDecoy } = {}) {
  const ctx = B.makeCtx(t, { clients: null, extraEnv, gitDecoy });
  delete ctx.env[B.JUNCTION.clientConfigEnv];
  return ctx;
}

const defaultContext = () => ({ registrationId: B.SYN.registrationId, state: B.SYN.stateBegin });

/** begin。context の既定は registrationId・state だけ（callbackUrl 無し）。 */
function beginReq(url, { input, context } = {}) {
  return { op: 'begin', input: input ?? { url }, context: context ?? defaultContext() };
}
/** resume（event.type: input）。values はそのまま渡す。 */
function resumeInputReq(values, context, more = {}) {
  return { op: 'resume', event: { type: 'input', values }, context, ...more };
}
/** 基本の条件の values（username=alice、password=PW、features=[release]）。値が undefined の key は削る。 */
function basicValues(over = {}) {
  const v = { username: PAT.username, password: PAT.password, features: ['release'], ...over };
  for (const k of Object.keys(v)) if (v[k] === undefined) delete v[k];
  return v;
}

/** begin → input。 */
async function toInput(ctx, server, { url, context } = {}) {
  const run = await B.runRegister(ctx, beginReq(url ?? server.url, { context }));
  const step = B.expectStep(run, 'input');
  return { run, step };
}
/** begin → resume(input)。結果の run を返す（kind は呼ぶ側で確かめる）。 */
async function runBasic(ctx, server, { url, values } = {}) {
  const { step: input } = await toInput(ctx, server, { url });
  const run = await B.runRegister(ctx, resumeInputReq(values ?? basicValues(), input.context));
  return { input, run };
}

/** Authorization: Basic の値を {username, password} に復号する。Basic で無ければ null。 */
function decodeBasic(authorization) {
  const m = /^Basic ([A-Za-z0-9+/=]+)$/.exec(String(authorization ?? ''));
  if (!m) return null;
  const text = Buffer.from(m[1], 'base64').toString('utf8');
  const i = text.indexOf(':');
  return i < 0 ? null : { username: text.slice(0, i), password: text.slice(i + 1) };
}

/**
 * ctx.transcript の全 run（G-23 の非露出の部分）:
 * - password と `username:password` の base64 は、どの stdout・stderr にも無い
 * - hostToken はどの stdout・stderr にも無い
 * - token は stderr に無く、stdout では completed の credentials.access_token にだけある
 * - opts.reasons（語の配列）を渡した時だけ、failed の reason がその語である事を確かめる
 * opts.secrets: 追加で「どこにも無い」事を確かめる [name, value] の配列。
 */
function assertNoSecretLeak(ctx, { reasons, secrets = [] } = {}) {
  const never = [
    ['password', PAT.password],
    ['basic', basicOf(PAT.username, PAT.password)],
    ['hostToken', PAT.hostToken],
    ...secrets,
  ];
  ctx.transcript.forEach((run, i) => {
    const who = `run#${i}`;
    for (const [name, value] of never) {
      check(!run.stdout.includes(value), `${who}: stdout に ${name} が出ている`);
      check(!run.stderr.includes(value), `${who}: stderr に ${name} が出ている`);
    }
    check(!run.stderr.includes(PAT.token), `${who}: stderr に token が出ている`);
    const step = run.step;
    if (step !== null && step.kind === 'completed' && step.credentials && typeof step.credentials === 'object') {
      const { access_token: _t, ...restCreds } = step.credentials;
      const rest = { ...step, credentials: restCreds };
      check(!JSON.stringify(rest).includes(PAT.token), `${who}: completed の credentials.access_token の外に token が出ている`);
    } else {
      check(!run.stdout.includes(PAT.token), `${who}: completed 以外の stdout に token が出ている`);
    }
    if (reasons && step !== null && step.kind === 'failed') {
      check(reasons.includes(step.reason), `${who}: failed の reason が指定の語で無い`);
    }
  });
}

module.exports = {
  PAT,
  REASONS_DRAFT,
  basicOf,
  check,
  startGitea,
  makeCtx,
  beginReq,
  resumeInputReq,
  basicValues,
  toInput,
  runBasic,
  decodeBasic,
  assertNoSecretLeak,
  // 既存の helper の再利用（黒箱の起動・期待・snapshot）
  runRegister: B.runRegister,
  expectStep: B.expectStep,
  expectFailed: B.expectFailed,
  assertNoWrites: B.assertNoWrites,
  resumePollReq: B.resumePollReq,
  resumeCallbackReq: B.resumeCallbackReq,
};
