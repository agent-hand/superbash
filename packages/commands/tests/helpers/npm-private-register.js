'use strict';
// npm の Private Registry の登録（#104。仕様 docs/specs/npm-credential-registration.md の 12 章。#101 PR #172 の 25f291d の技術候補。12.13 が共通登録 I/F への接合）の試験の共通。
// - 旧 npmjs の試験（npm-register.test.js・helpers/npm-register.js・npm-register-guard.mjs）は変えない。この file は独立である。
// - 入口は、#49 の既存の実入口だけである: build 済みの CLI の葉 `npm credential register` を子 process で起こし、
//   stdin に 1 行の JSON（RegistrationRequest。op: begin・resume）を渡し、stdout の 1 行の JSON（RegistrationStep）を読む。
//   1 回の要求につき 1 process。製品の内部の関数・module の名前は、試験で固定しない（Board の指示 bb-btoige）。
// - 合成の registry p0 は、子 process の globalThis.fetch を preload（npm-private-register-guard.mjs）で差し替えた物である
//   （旧 guard と同じ境界）。宛先は合成の loopback（http://127.0.0.1:4873）だけで、socket は開かない（接続は全て断って記録する）。
//   同じ origin の他は記録して断る。実の registry・実の資格は使わない。値は全て合成（実在しない）。
// - writer は親（統合の担当）だけ。試験の file からは require するだけで、編集しない。
//
// 試験が前提にする形（変える時はここだけ直す）。C1・C2 は 12.13（25f291d）の技術候補に明記が在る。本人の決定・ADR では無い。C3〜C5 は未決のまま:
//   C1 `begin` の input は { registryType: 'private-registry', registry: <URL> }（REGISTRY_TYPE・REGISTRY_KEY。12.13）。
//   C2 ID と password は、登録コマンドが返す追加入力（kind: input の画面）で受ける（12.13 は `username`（text）と `password`（password）の必須欄）。
//      欄の名前と必須の検査は npm-private-register-interface.test.js の P-I01 が行う。run() の欄の埋め方は名前に依らない:
//      画面の `password` 型の欄（1 つまで）へ password、`text` 型の欄（1 つまで）へ ID を入れる。他の型・2 つ以上の時は、進めずに note に残す。
//   C3 画面の数・段の数は固定しない（MAX_STEPS まで）。run() は completed・failed か、進められない所まで進める。
//   C4 `failed` の reason の値は 12.7 で未定。試験は reason の値を期待値にしない。
//   C5 明示の設定（12.6）、読んだ 3 つの版の他の版（Q-H）、loopback で無い http の扱いは未承認。試験は期待値を置かない。

const assert = require('node:assert/strict');
const cp = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const ROOT = path.resolve(__dirname, '..', '..');
/** 実入口（build 済みの CLI）。SUPERBASH_TEST_NPM_CLI は試験の道具自身の確かめだけに使う。 */
const CLI = process.env.SUPERBASH_TEST_NPM_CLI || path.join(ROOT, 'tools', 'npm', 'dist', 'cli.mjs');
const CLI_ARGV = ['credential', 'register'];
const GUARD = pathToFileURL(path.join(__dirname, 'npm-private-register-guard.mjs')).href;
const RUN_TIMEOUT_MS = 20_000;
const MAX_STEPS = 5;
const REGISTRY_KEY = 'registry';
/** 12.13 の技術候補（#101 PR #172 の 25f291d）: 初期の begin の input の registryType。 */
const REGISTRY_TYPE = 'private-registry';

const ORIGIN = 'http://127.0.0.1:4873';
/** 別の origin（redirect の先など。要求が来たら記録して断る）。 */
const OTHER_ORIGIN = 'http://127.0.0.1:4874';
/** 既存の npmjs の登録の begin が呼ぶ宛先。setup の npmjsLogin を渡した時だけ、合成の応答を返す（他は記録して断る）。 */
const NPMJS_LOGIN_URL = 'https://registry.npmjs.org/-/v1/login';
/** registry の base（12.4.1 の <base>）。root は path の prefix 無し、prefixed は有り。 */
const BASES = Object.freeze({ root: `${ORIGIN}/`, prefixed: `${ORIGIN}/npm/` });
/** 設定のフローで受けた形（prefixed は末尾の `/` が無い形で渡し、<base> への正規化を見る）。 */
const REGISTRY_INPUTS = Object.freeze({ root: `${ORIGIN}/`, prefixed: `${ORIGIN}/npm` });
/** 読取りで確かめた 3 つの版（12.9）。これ以外は使わない（C5）。 */
const VERSIONS = Object.freeze(['6.11.6', '7.0.0', '7.2.1']);
const NOW_MS = Date.parse('2027-01-15T00:00:00.000Z');

const basicOf = (u, p) => `Basic ${Buffer.from(`${u}:${p}`, 'utf8').toString('base64')}`;

// 合成の値（実在しない）。JSON にしても形が変わらない文字だけを使う（部分一致で探すため）。
const FAKE = Object.freeze({
  username: 'fixture-user-aa11',
  password: 'fixture-Passw0rd-PPPPPPPPPPPP',
  webToken: 'FAKEwebtoken0123456789abcdefghijklmnop',
  token: 'FAKEprivtoken0123456789abcdefghijklmnop',
  tokenKey: 'fakekey0123456789abcdef',
  hostToken: 'FAKEhostnpmrc0123456789abcdefghijkl',
  envToken: 'FAKEenvtoken0123456789abcdefghijkl',
  otp: 'fake-otp-778899aabbccdd',
  basic: basicOf('fixture-user-aa11', 'fixture-Passw0rd-PPPPPPPPPPPP'),
  basicB64: Buffer.from('fixture-user-aa11:fixture-Passw0rd-PPPPPPPPPPPP', 'utf8').toString('base64'),
  registrationId: 'reg-fixture-0001',
  state: 'state-fixture-ZZZZ9999',
});
/** 出力・file・子 process に出てはいけない値（token は completed の credentials の中だけ許す）。 */
const SECRETS = Object.freeze({
  never: [FAKE.password, FAKE.webToken, FAKE.basicB64, FAKE.hostToken, FAKE.envToken],
  token: FAKE.token,
});

/** p0 が知る経路（<base> に相対の path。12.4.1）。 */
const ROUTES = Object.freeze({
  uiOptions: { method: 'GET', rel: '-/static/ui-options.js' },
  login: { method: 'POST', rel: '-/verdaccio/sec/login' },
  tokens: { method: 'POST', rel: '-/npm/v1/tokens' },
  whoami: { method: 'GET', rel: '-/whoami' },
});

const seriesOf = (version) => Number(String(version).split('.')[0]);

// p0 の応答の部品の実体（子 process の中で使う）。{ status, headers?, body? } か { destroy: true }、または (受けた要求の記録, p0) => それ。
const impl = {
  /** 公開設定（12.4）。over で JSON の key を上書きする（値が undefined の key は消える）。 */
  uiOptions:
    (over = {}) =>
    (rec, p0) => ({
      status: 200,
      headers: { 'content-type': 'application/javascript; charset=utf-8' },
      body: `window.__VERDACCIO_BASENAME_UI_OPTIONS=${JSON.stringify({ base: p0.base, version: p0.version, title: 'fixture', ...over })};`,
    }),
  /** 本文をそのまま返す（形の合わない公開設定など）。 */
  raw: (status, body, headers = {}) => ({ status, headers, body: String(body) }),
  status: (status, body = { error: 'fixture' }) => ({ status, body }),
  /** 接続が断たれた時に当たる（fetch が TypeError を投げる）。 */
  destroy: () => ({ destroy: true }),
  redirect: (location, status = 302) => ({ status, headers: { location }, body: {} }),
  /** Web login の成功（Web token を返す）。 */
  loginOk: (over = {}) => ({ status: 200, body: { token: FAKE.webToken, username: FAKE.username, ...over } }),
  /** token 発行の成功（12.5.1 の key。7 系だけ cidr_whitelist が在る。期限の key は無い）。 */
  tokenOk:
    (over = {}) =>
    (rec, p0) => {
      const b = rec.json && typeof rec.json === 'object' ? rec.json : {};
      const body = {
        token: FAKE.token,
        user: FAKE.username,
        key: FAKE.tokenKey,
        cidr: Array.isArray(b.cidr_whitelist) ? b.cidr_whitelist : [],
        readonly: b.readonly === true,
        created: new Date(p0.clock.ms).toISOString(),
      };
      if (p0.series === 7) body.cidr_whitelist = body.cidr;
      return { status: 200, headers: { 'cache-control': 'no-cache, no-store' }, body: { ...body, ...over } };
    },
  whoamiOk: (username = FAKE.username) => ({ status: 200, body: { username } }),
  unauthorized: () => ({ status: 401, body: { error: 'unauthorized' } }),
  forbidden: () => ({ status: 403, body: { error: 'forbidden' } }),
  /** 2FA の要求（12.7。401 と WWW-Authenticate: otp）。 */
  otpRequired: () => ({ status: 401, headers: { 'www-authenticate': 'otp' }, body: { error: 'one-time pass required' } }),
};

/**
 * 経路ごとの既定の応答（読取りの根拠 12.5・12.9 の挙動の合成）。
 * - uiOptions: 200 と version。
 * - login: body の username・password が合成の値と一致で Web token、他は 401。
 * - tokens: 6 系は Basic（ID と password）＋ body.password 一致で成功、Bearer は 403、他は 401。
 *           7 系は Bearer（Web token）＋ body.password 一致で成功、他（Basic を含む）は 401。
 * - whoami: Bearer（発行した token）で { username }、他は 401。
 */
const model = {
  uiOptions: (rec, p0) => impl.uiOptions()(rec, p0),
  login: (rec) => (rec.json && rec.json.username === FAKE.username && rec.json.password === FAKE.password ? impl.loginOk() : impl.unauthorized()),
  tokens: (rec, p0) => {
    const auth = rec.headers.authorization || '';
    const pwOk = rec.json && rec.json.password === FAKE.password;
    if (p0.series === 6) {
      if (auth === FAKE.basic && pwOk) return impl.tokenOk()(rec, p0);
      return /^Bearer /i.test(auth) ? impl.forbidden() : impl.unauthorized();
    }
    if (auth === `Bearer ${FAKE.webToken}` && pwOk) return impl.tokenOk()(rec, p0);
    return impl.unauthorized();
  },
  whoami: (rec) => (rec.headers.authorization === `Bearer ${FAKE.token}` ? impl.whoamiOk() : impl.unauthorized()),
};

// 試験の側の応答の部品。子 process へ JSON で渡すので、実体では無く「どの部品か」の記述を返す。
// 使い方は実体と同じ: res.status(500)、res.tokenOk({ token: undefined })、res.uiOptions({ version: '7.0.0' }) など。
// p0.set には、res の部品・modelOf(経路)・{ status, headers?, body? } だけを渡せる（関数は渡せない）。
const UNDEF = '$fixture:undefined';
const isPlain = (a) => a !== null && typeof a === 'object' && !Array.isArray(a);
const enc = (a) => (isPlain(a) ? Object.fromEntries(Object.entries(a).map(([k, v]) => [k, v === undefined ? UNDEF : v])) : a);
const dec = (a) => (isPlain(a) ? Object.fromEntries(Object.entries(a).map(([k, v]) => [k, v === UNDEF ? undefined : v])) : a);
const res = Object.fromEntries(Object.keys(impl).map((name) => [name, (...args) => ({ $res: name, args: args.map(enc) })]));
/** 経路の既定の応答（model）へ戻す記述。 */
const modelOf = (route) => ({ $model: route });
/** 記述を実体にする（子 process の中で使う）。 */
function realize(d) {
  if (isPlain(d) && typeof d.$res === 'string') {
    if (!(d.$res in impl)) throw new Error(`fixture: 知らない部品: ${d.$res}`);
    return impl[d.$res](...(d.args || []).map(dec));
  }
  if (isPlain(d) && typeof d.$model === 'string') {
    if (!(d.$model in model)) throw new Error(`fixture: 知らない model: ${d.$model}`);
    return model[d.$model];
  }
  return d;
}

/**
 * 合成の registry の実体（子 process の中の fetch。preload が作る。試験の file からは使わない）。
 * - requests: 受けた要求の記録
 *   { method, url, origin, path, rel, route, query, headers（小文字の key）, bodyText, json, redirect, via, answered }
 *   rel: <base> に相対の path（base の外は null）。route: 'uiOptions'・'login'・'tokens'・'whoami'・'legacyUser'（-/user/…）・null。
 *   redirect: fetch の init.redirect（無ければ 'follow'）。via: redirect を辿って来た要求は 'redirect'、他は null。
 *   answered: 応答の status、'destroy'、'blocked'（origin が違う・URL で無い）。
 * - 3xx＋location の応答: init.redirect が 'manual' ならそのまま返す。'error' は TypeError。
 *   その他（既定の follow）は、実の fetch と同じに辿る（別の origin では Authorization を落とす）。辿った先も記録する。
 */
function makeRegistry({ base = BASES.root, version = '6.11.6', npmjsLogin = null } = {}) {
  const requests = [];
  const cfg = {};
  const b = new URL(base);
  const p0 = { requests, base: b.href, origin: b.origin, basePath: b.pathname, version, series: seriesOf(version), clock: { ms: NOW_MS }, consumed: {} };
  p0.urlOf = (route) => new URL(ROUTES[route].rel, p0.base).href;
  p0.reset = () => Object.assign(cfg, { uiOptions: [model.uiOptions], login: [model.login], tokens: [model.tokens], whoami: [model.whoami] });
  p0.reset();
  p0.set = (more) => {
    for (const [k, v] of Object.entries(more)) {
      if (!(k in cfg)) throw new Error(`fixture: 知らない経路: ${k}`);
      cfg[k] = Array.isArray(v) ? [...v] : [v];
    }
  };
  /** 前の process までに使った分を進める。 */
  p0.skip = (consumed = {}) => {
    for (const [k, n] of Object.entries(consumed)) {
      if (!(k in cfg)) continue;
      for (let i = 0; i < n; i++) if (cfg[k].length > 1) cfg[k].shift();
      p0.consumed[k] = n;
    }
  };
  const next = (q) => (q.length > 1 ? q.shift() : q[0]);
  const blocked = (rec) => {
    rec.answered = 'blocked';
    throw new TypeError('fetch failed');
  };
  async function doFetch(input, init = {}, via = null) {
    const isReq = typeof Request !== 'undefined' && input instanceof Request;
    const href = typeof input === 'string' ? input : isReq ? input.url : String(input);
    const method = String(init.method || (isReq ? input.method : 'GET')).toUpperCase();
    const headers = Object.fromEntries(new Headers(init.headers || (isReq ? input.headers : undefined)));
    let bodyText = '';
    if (init.body !== undefined && init.body !== null) bodyText = typeof init.body === 'string' ? init.body : Buffer.from(await new Response(init.body).arrayBuffer()).toString('utf8');
    else if (isReq && input.body) bodyText = await input.text();
    let json = null;
    try {
      json = JSON.parse(bodyText);
    } catch {
      // JSON でない body
    }
    const mode = init.redirect || (isReq ? input.redirect : undefined) || 'follow';
    const rec = { method, url: href, origin: null, path: null, rel: null, route: null, query: {}, headers, bodyText, json, redirect: mode, via, answered: null };
    requests.push(rec);
    let u;
    try {
      u = new URL(href);
    } catch {
      return blocked(rec);
    }
    rec.origin = u.origin;
    rec.path = u.pathname;
    rec.query = Object.fromEntries(u.searchParams);
    // 既存の npmjs の経路との互換の検査（P-I03）の時だけ: 合成の npmjs の login の開始に応える（socket は開かない。既定は下で断る）。
    if (npmjsLogin && method === 'POST' && u.href === NPMJS_LOGIN_URL) {
      rec.answered = 200;
      return new Response(JSON.stringify(npmjsLogin), { status: 200, headers: { 'content-type': 'application/json' } });
    }
    if (u.origin !== p0.origin || u.username !== '' || u.password !== '') return blocked(rec);
    if (u.pathname.startsWith(p0.basePath)) rec.rel = u.pathname.slice(p0.basePath.length);
    if (rec.rel !== null) {
      for (const [name, r] of Object.entries(ROUTES)) if (r.method === method && r.rel === rec.rel) rec.route = name;
      if (rec.route === null && rec.rel.startsWith('-/user/')) rec.route = 'legacyUser';
    }
    let r;
    if (rec.route && cfg[rec.route]) {
      r = next(cfg[rec.route]);
      p0.consumed[rec.route] = (p0.consumed[rec.route] || 0) + 1;
    } else r = { status: 404, body: { error: 'not found' } };
    if (typeof r === 'function') r = r(rec, p0);
    if (r.destroy) {
      rec.answered = 'destroy';
      throw new TypeError('fetch failed');
    }
    rec.answered = r.status;
    const hdrs = { 'content-type': 'application/json', ...(r.headers || {}) };
    const text = typeof r.body === 'string' ? r.body : JSON.stringify(r.body === undefined ? {} : r.body);
    if (r.status >= 300 && r.status < 400 && hdrs.location && mode !== 'manual') {
      if (mode === 'error') throw new TypeError('fetch failed');
      const to = new URL(hdrs.location, href);
      const h2 = { ...headers };
      if (to.origin !== u.origin) delete h2.authorization;
      const keep = r.status === 307 || r.status === 308;
      return doFetch(to.href, { method: keep ? method : 'GET', headers: h2, body: keep && bodyText !== '' ? bodyText : undefined, redirect: mode }, 'redirect');
    }
    return new Response(text, { status: r.status, headers: hdrs });
  }
  p0.fetch = (input, init) => doFetch(input, init);
  return p0;
}

/**
 * 試験の側の p0（合成の registry の操作と記録）。実体は子 process の中に在り、ここは設定を渡して記録を受ける。
 * - requests: これまでの全ての呼出しで p0 が受けた要求の記録（形は makeRegistry の説明と同じ）。
 * - set({ uiOptions, login, tokens, whoami }): 経路ごとの応答の列。先頭から 1 つずつ使い、最後の 1 つは繰り返す（process を跨いで数える）。
 *   渡せる物: res の部品・modelOf(経路)・{ status, headers?, body? }。既定は model。
 * - reset(): 全ての経路を既定へ戻す。
 */
function makeHandle({ base, version }) {
  const b = new URL(base);
  const p0 = { requests: [], base: b.href, origin: b.origin, basePath: b.pathname, version, series: seriesOf(version), clock: { ms: NOW_MS } };
  let spec;
  let consumed;
  p0.urlOf = (route) => new URL(ROUTES[route].rel, p0.base).href;
  p0.reset = () => {
    spec = Object.fromEntries(Object.keys(ROUTES).map((k) => [k, [modelOf(k)]]));
    consumed = Object.fromEntries(Object.keys(ROUTES).map((k) => [k, 0]));
  };
  p0.reset();
  p0.set = (more) => {
    for (const [k, v] of Object.entries(more)) {
      if (!(k in spec)) throw new Error(`fixture: 知らない経路: ${k}`);
      const list = Array.isArray(v) ? [...v] : [v];
      for (const d of list) if (!isPlain(d)) throw new Error(`fixture: ${k} には res の部品・modelOf()・{ status, headers?, body? } だけを渡せる（関数は子 process へ渡せない）`);
      spec[k] = JSON.parse(JSON.stringify(list));
      consumed[k] = 0;
    }
  };
  p0._state = () => ({ spec, consumed });
  p0._consumed = (c) => {
    consumed = { ...consumed, ...c };
  };
  return p0;
}

function snapshot(dir) {
  const out = new Map();
  const walk = (d) => {
    for (const e of fs.readdirSync(d, { withFileTypes: true })) {
      const p = path.join(d, e.name);
      if (e.isDirectory()) {
        out.set(path.relative(dir, p) + '/', 'dir');
        walk(p);
      } else {
        const st = fs.lstatSync(p);
        out.set(path.relative(dir, p), `${st.size}:${st.mtimeMs}`);
      }
    }
  };
  walk(dir);
  return out;
}

/** `begin` の要求（callback は使わないので callbackUrl は渡さない）。 */
const begin = (input = {}) => ({ op: 'begin', input, context: { registrationId: FAKE.registrationId, state: FAKE.state } });
/** `resume` の要求。event は { type: 'poll' }・{ type: 'input', values }・{ type: 'callback', params }。 */
const resume = (event, context) => ({ op: 'resume', event, context });

/** 画面の欄へ、ID・password を入れる（C2）。決められない時は { error }。 */
function fill(screen, values) {
  const fields = screen && Array.isArray(screen.fields) ? screen.fields : null;
  if (!fields || fields.length === 0) return { error: '追加入力の画面に欄が無い' };
  const pw = fields.filter((f) => f && f.type === 'password');
  const tx = fields.filter((f) => f && f.type === 'text');
  if (pw.length > 1 || tx.length > 1 || pw.length + tx.length !== fields.length) return { error: `追加入力の画面の欄を決められない（型: ${fields.map((f) => f && f.type).join('・')}）` };
  const out = {};
  for (const f of tx) out[f.name] = values.username;
  for (const f of pw) out[f.name] = values.password;
  return { values: out };
}

/**
 * 試験 1 つ分の場を作る: p0、偽の HOME・cwd・TMPDIR（box の下）。
 *   opts: { base: 'root' | 'prefixed'（既定 root）, version: VERSIONS の 1 つ（既定 6.11.6） }
 * HOME の .npmrc（この registry 宛ての _authToken）と env（NPM_TOKEN・NODE_AUTH_TOKEN・npm_config_registry）に、
 * 使われてはいけない合成の値を置く（host の情報を使わない事の検査用。ADR 0002 の D1）。
 *
 * call(request) は、実入口（CLI の葉）を 1 回起こす（1 回の要求につき 1 process）。
 *   request: object は 1 行の JSON＋改行、string はそのまま、undefined は空（stdin を閉じるだけ）。
 *   返す値: { status, signal, step, stdout, stderr, requests, events, files, credRootExists, box }
 *   status: 終了 code。step: stdout が 1 行の JSON の object の時、その値。
 *   requests: この process の間に p0 が受けた要求。events: 起こされた子 process（{ kind: 'spawn', fn, args }）と、断った接続（{ kind: 'blocked-connect', host }）。
 *   files: この呼出しで box の下に増えた・変わった path。
 * run(values?) は、begin から、completed・failed か、進められない所まで進める（C2・C3）。
 *   values の既定は fx.input = { registry, username, password }。上書きは run({ ...fx.input, password: 'x' })。
 *   registry は begin の input（C1）、username・password は追加入力の画面の欄へ入れる。
 *   返す値: 最後の call の結果に、全ての段の stderr・requests・events・files をまとめた物。
 *   加えて steps（各段の call の結果の列）と note（進められなかった理由。無ければ null）。
 */
function setup(t, { base = 'root', version = '6.11.6', npmjsLogin = null } = {}) {
  // npmjsLogin: 既存の npmjs の fixture の login の開始の応答の body（{ loginUrl, doneUrl }）。P-I03 だけが渡す。既定は応えない。
  if (npmjsLogin !== null && !isPlain(npmjsLogin)) throw new Error('fixture: npmjsLogin は応答の body の object だけ');
  if (!(base in BASES)) throw new Error(`fixture: 知らない base: ${base}`);
  if (!VERSIONS.includes(version)) throw new Error(`fixture: 読取りで確かめた版の他は使わない: ${version}`);
  const p0 = makeHandle({ base: BASES[base], version });
  const top = fs.mkdtempSync(path.join(os.tmpdir(), 'sb-npmpriv-'));
  t.after(() => fs.rmSync(top, { recursive: true, force: true }));
  const box = path.join(top, 'box');
  const home = path.join(box, 'home');
  const work = path.join(box, 'work');
  const tmp = path.join(box, 'tmp');
  const logs = path.join(top, 'logs');
  for (const d of [home, work, tmp, logs]) fs.mkdirSync(d, { recursive: true });
  const npmrc = [`registry=${OTHER_ORIGIN}/`, `//127.0.0.1:4873/:_authToken=${FAKE.hostToken}`, `//127.0.0.1:4873/npm/:_authToken=${FAKE.hostToken}`, `//127.0.0.1:4874/:_authToken=${FAKE.hostToken}`, ''].join('\n');
  fs.writeFileSync(path.join(home, '.npmrc'), npmrc);
  fs.writeFileSync(path.join(work, '.npmrc'), npmrc);
  const credRoot = path.join(box, 'state', 'superbash', 'credentials');
  const env = {
    PATH: process.env.PATH,
    HOME: home,
    TMPDIR: tmp,
    NPM_TOKEN: FAKE.envToken,
    NODE_AUTH_TOKEN: FAKE.envToken,
    npm_config_registry: `${OTHER_ORIGIN}/`,
    NPM_CONFIG_REGISTRY: `${OTHER_ORIGIN}/`,
    SUPERBASH_PROJECT_STATE: 'valid',
    SUPERBASH_PROJECT: 'proj-a',
    SUPERBASH_CREDENTIAL_ROOT: credRoot,
  };
  const registryInput = REGISTRY_INPUTS[base];
  const input = Object.freeze({ registry: registryInput, username: FAKE.username, password: FAKE.password });
  let n = 0;

  async function call(request) {
    const id = ++n;
    const cfgFile = path.join(logs, `cfg-${id}.json`);
    const outFile = path.join(logs, `out-${id}.json`);
    const evFile = path.join(logs, `events-${id}.jsonl`);
    fs.writeFileSync(cfgFile, JSON.stringify({ base: p0.base, version, npmjsLogin, ...p0._state(), out: outFile, events: evFile }));
    const before = snapshot(box);
    const child = cp.spawn(process.execPath, ['--import', GUARD, CLI, ...CLI_ARGV], { cwd: work, env: { ...env, FIXTURE_NPM_PRIVATE_CFG: cfgFile }, stdio: ['pipe', 'pipe', 'pipe'] });
    let stdout = '';
    let stderr = '';
    child.stdout.on('data', (c) => (stdout += c));
    child.stderr.on('data', (c) => (stderr += c));
    child.stdin.on('error', () => {});
    if (request === undefined) child.stdin.end();
    else child.stdin.end(typeof request === 'string' ? request : JSON.stringify(request) + '\n');
    const timer = setTimeout(() => child.kill('SIGKILL'), RUN_TIMEOUT_MS);
    const [status, signal] = await new Promise((resolve) => child.on('close', (code, sig) => resolve([code, sig])));
    clearTimeout(timer);
    let step = null;
    try {
      const v = JSON.parse(stdout.replace(/\n$/, ''));
      if (v !== null && typeof v === 'object' && !Array.isArray(v) && !stdout.replace(/\n$/, '').includes('\n')) step = v;
    } catch {
      // 1 行の JSON でない
    }
    let requests = [];
    if (fs.existsSync(outFile)) {
      const o = JSON.parse(fs.readFileSync(outFile, 'utf8'));
      requests = o.requests;
      p0._consumed(o.consumed);
    }
    p0.requests.push(...requests);
    const events = fs.existsSync(evFile)
      ? fs
          .readFileSync(evFile, 'utf8')
          .split('\n')
          .filter((l) => l !== '')
          .map((l) => JSON.parse(l))
      : [];
    const after = snapshot(box);
    const files = [...after.keys()].filter((k) => before.get(k) !== after.get(k));
    return { status, signal, step, stdout, stderr, threw: null, requests, events, files, box, credRootExists: fs.existsSync(credRoot) };
  }

  async function run(values = input) {
    const steps = [];
    let note = null;
    let r = await call(begin({ registryType: REGISTRY_TYPE, [REGISTRY_KEY]: values.registry }));
    steps.push(r);
    while (r.step && r.step.kind === 'input') {
      if (steps.length >= MAX_STEPS) {
        note = `追加入力が ${MAX_STEPS} 段を超えた`;
        break;
      }
      const f = fill(r.step.screen, values);
      if (f.error) {
        note = f.error;
        break;
      }
      r = await call(resume({ type: 'input', values: f.values }, r.step.context));
      steps.push(r);
    }
    return {
      ...r,
      stderr: steps.map((s) => s.stderr).join(''),
      requests: steps.flatMap((s) => s.requests),
      events: steps.flatMap((s) => s.events),
      files: [...new Set(steps.flatMap((s) => s.files))],
      steps,
      note,
    };
  }

  return { p0, run, call, input, registryInput, box, home, work, credRoot };
}

/** 結果の step が kind である事を確かめて返す（違う時は、状態と reason を message に出す。値は全て合成）。 */
function stepOf(result, kind, label = '') {
  const got = result.step ? result.step.kind : null;
  if (got !== kind) {
    const why = result.step && result.step.kind === 'failed' ? ` reason=${result.step.reason}` : '';
    const note = result.note ? ` 進められない: ${result.note}` : '';
    const err = result.step ? '' : ` stderr: ${String(result.stderr).slice(0, 200)}`;
    assert.fail(`${label} 応答の kind は ${kind} のはずが ${got}${why}（終了 code ${result.status}）${note}${err}`);
  }
  return result.step;
}

/** この呼出しの要求の並び（'GET uiOptions' の形。知らない経路は 'METHOD <path>'）。 */
const routesOf = (result) => result.requests.map((q) => `${q.method} ${q.route || q.rel || q.url}`);
/** この呼出しの、経路 route への要求。 */
const requestsTo = (result, route) => result.requests.filter((q) => q.route === route);

/** 12.5.3 の技術案どおりの credentials（期限は null＝不明）。 */
const expectedCredentials = (p0) => ({ kind: 'private-registry', registry: p0.base, token: FAKE.token, expiresAt: null });

/** stdout のうち、allow の key（'credentials' など）を除いた部分の文字列。step が読めない時は stdout そのもの。 */
function outside(result, allow = []) {
  if (!result.step) return result.stdout;
  const c = { ...result.step };
  for (const k of allow) delete c[k];
  return JSON.stringify(c);
}

/**
 * values のどれも、stdout（allow の key の中を除く）・stderr・子 process と断った接続の記録・増えた file の中身に無い事を確かめる。
 * run() の結果では、途中の段（最後の段の他）の stdout の全体にも無い事を確かめる（途中の context に秘密を置かない）。
 * p0 への要求の中身はここでは見ない（置き場の検査は result.requests で行う）。
 */
function assertNoLeak(result, values, { allow = [], label = '' } = {}) {
  const out = outside(result, allow);
  const ev = JSON.stringify(result.events);
  const earlier = (result.steps || []).slice(0, -1);
  for (const v of values) {
    assert.ok(!out.includes(v), `${label} stdout（${allow.join('・') || '全体'}の他）に合成の秘密がある`);
    assert.ok(!result.stderr.includes(v), `${label} stderr に合成の秘密がある`);
    assert.ok(!ev.includes(v), `${label} 子 process の引数・断った接続の記録に合成の秘密がある`);
    for (const s of earlier) assert.ok(!s.stdout.includes(v), `${label} 途中の段の stdout に合成の秘密がある`);
    for (const f of result.files) {
      if (f.endsWith('/')) continue;
      const p = path.join(result.box, f);
      if (fs.existsSync(p)) assert.ok(!fs.readFileSync(p, 'utf8').includes(v), `${label} 作られた file に合成の秘密がある: ${f}`);
    }
  }
}

/**
 * この呼出しが、file を作らず、子 process を起こさず、socket を開かず、registry の origin の他へ要求せず、
 * <base> の外の path へ要求せず、redirect を辿らず、legacy の user の経路（-/user/…）を呼んでいない事を確かめる。
 */
function assertContained(result, label = '') {
  assert.deepEqual(result.files, [], `${label} file を作らない`);
  assert.equal(result.credRootExists, false, `${label} 保存の根を作らない`);
  assert.deepEqual(result.events, [], `${label} 子 process を起こさない・fetch の他で接続しない（外部の CLI を使わない）`);
  const urls = (f) => result.requests.filter(f).map((q) => `${q.method} ${q.url}`);
  assert.deepEqual(urls((q) => q.answered === 'blocked'), [], `${label} registry の origin の他へ要求しない`);
  assert.deepEqual(urls((q) => q.rel === null), [], `${label} <base> の外の path へ要求しない（prefix を捨てない）`);
  assert.deepEqual(urls((q) => q.via === 'redirect'), [], `${label} redirect を辿らない`);
  assert.deepEqual(urls((q) => q.route === 'legacyUser'), [], `${label} PUT -/user/… などの legacy の経路を呼ばない`);
}

/** どの要求にも host の合成の token（.npmrc・env）が無い事を確かめる。 */
function assertNoHostInfo(result, label = '') {
  for (const q of result.requests) {
    const all = JSON.stringify(q.headers) + q.bodyText + q.url;
    assert.ok(!all.includes(FAKE.hostToken) && !all.includes(FAKE.envToken), `${label} 要求に host の合成の token がある: ${q.method} ${q.route || q.url}`);
  }
}

module.exports = {
  ROOT,
  CLI,
  CLI_ARGV,
  REGISTRY_KEY,
  REGISTRY_TYPE,
  MAX_STEPS,
  ORIGIN,
  OTHER_ORIGIN,
  BASES,
  REGISTRY_INPUTS,
  VERSIONS,
  NOW_MS,
  FAKE,
  SECRETS,
  ROUTES,
  basicOf,
  res,
  modelOf,
  realize,
  makeRegistry,
  setup,
  begin,
  resume,
  stepOf,
  routesOf,
  requestsTo,
  expectedCredentials,
  outside,
  assertNoLeak,
  assertContained,
  assertNoHostInfo,
};
