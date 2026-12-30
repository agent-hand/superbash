'use strict';
// npm の資格情報登録（#104。仕様 docs/specs/npm-credential-registration.md の 8 章 N-T01〜N-T19）の試験の共通。
// - 登録の内部関数 `credentialRegister(values, ctx, deps)`（src/npm/lib/register.ts。#49 が作る）を直接呼ぶ。
//   注入は deps（fetch・now・randomBytes・readInput）だけ。公開の CLI・env・設定からの注入は使わない（N-14、Board の指示 bb-6s9xwm）。
// - 合成の registry r0 は process の中の fetch。registry の URL は渡さない（正規の固定値のまま）。
//   https の registry.npmjs.org・www.npmjs.com 宛てにだけ応答し、他は記録して断る。実際の npmjs には何も送らない。
// - 値は全て合成（実在しない）。
//
// 試験の側の仮定（仕様が決めていない・未確認としている点。変える時はここだけ直す）:
//   A1 戻り値は { exitCode, result }。result は RegistrationStep そのもの（stdout はその 1 行の JSON）。
//   A2 session token は `Authorization: Bearer <token>` で送る。
//   A3 発行の成功の応答の形は仮（N-2）: res.issueOk を見る。
//   A4 EOTP は「401 + `www-authenticate: OTP` + body の authUrl・doneUrl」。
//   A5 2FA の doneUrl の 200 は `{ token: <OTP の結果> }`。再送は header `npm-otp` にその値（bb-6s9xwm）。
//   A6 loginUrl・authUrl の host は www.npmjs.com、doneUrl の host は registry.npmjs.org（5.2 の host の案）。

const assert = require('node:assert/strict');
const cp = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { syncBuiltinESMExports } = require('node:module');

const ROOT = path.resolve(__dirname, '..', '..');
/** 登録の内部関数の module。SUPERBASH_TEST_NPM_REGISTER は試験の道具自身の確かめだけに使う。 */
const REGISTER = process.env.SUPERBASH_TEST_NPM_REGISTER || path.join(ROOT, 'src', 'npm', 'lib', 'register.ts');
const CLI = path.join(ROOT, 'tools', 'npm', 'dist', 'cli.mjs');
const CLI_ARGV = ['credential', 'register'];
const GUARD = pathToFileURL(path.join(__dirname, 'npm-register-guard.mjs')).href;
const RUN_TIMEOUT_MS = 20_000;

const REGISTRY = 'https://registry.npmjs.org/';
const OFFICIAL = new Set(['registry.npmjs.org', 'www.npmjs.com']);
/** 合成の時計の初めの時刻。 */
const NOW_MS = Date.parse('2027-01-15T00:00:00.000Z');
const DAY_MS = 86_400_000;

// 合成の値（実在しない）。JSON にしても形が変わらない文字だけを使う（部分一致で探すため）。
const FAKE = Object.freeze({
  session: 'npm_FAKEsession0123456789abcdefghijkl',
  gat: 'npm_FAKEgat0123456789abcdefghijklmnopq',
  password: 'fixture-Passw0rd-QQQQQQQQQQQQ',
  otp: 'fake-otp-result-0123456789abcdef',
  hostToken: 'npm_FAKEhostnpmrc0123456789abcdefgh',
  envToken: 'npm_FAKEenvtoken0123456789abcdefgh',
  loginId: 'fake-login-1111aaaa',
  otpId: 'fake-auth-2222bbbb',
  registrationId: 'reg-fixture-0001',
  state: 'state-fixture-ZZZZ9999',
});

const URLS = Object.freeze({
  login: `https://www.npmjs.com/login?next=/login/cli/${FAKE.loginId}`,
  loginDone: `https://registry.npmjs.org/-/v1/done?sessionId=${FAKE.loginId}`,
  auth: `https://www.npmjs.com/auth/cli/${FAKE.otpId}`,
  authDone: `https://registry.npmjs.org/-/v1/done?authId=${FAKE.otpId}`,
});

/** 既定の選択（5.3 の 4 つの欄）。 */
const SELECTION = Object.freeze({ targetType: 'package', targetName: 'fixture-pkg', permission: 'read-write', expires: '30' });
const SCOPE_SELECTION = Object.freeze({ targetType: 'scope', targetName: '@fixture-scope', permission: 'read-write', expires: '30' });

// r0 の応答の部品。{ status, headers?, body? } か { destroy: true }、または (受けた要求の記録, r0) => それ。
const res = {
  loginStart: (over = {}) => ({ status: 200, body: { loginUrl: URLS.login, doneUrl: URLS.loginDone, ...over } }),
  /** 202。retryAfter を渡した時だけ header を付ける（値はそのままの文字列）。 */
  pending: (retryAfter) => ({ status: 202, headers: retryAfter === undefined ? {} : { 'retry-after': String(retryAfter) }, body: {} }),
  /** doneUrl の 200。token は session token（ログイン）か OTP の結果（2FA）。 */
  done: (token) => ({ status: 200, body: token === undefined ? {} : { token } }),
  status: (status, body = { error: 'fixture' }) => ({ status, body }),
  /** 接続が断たれた時に当たる（fetch が TypeError を投げる）。 */
  destroy: () => ({ destroy: true }),
  /**
   * 発行の成功（形は仮。A3）。受けた body の対象・権限をそのまま返し、期限は「合成の時計の今＋要求の日数」の ISO の時刻。
   * over の値で上書きする。値が undefined の key は応答から消える（項目の無い応答）。
   */
  issueOk:
    (over = {}) =>
    (rec, r0) => {
      const b = rec.json && typeof rec.json === 'object' ? rec.json : {};
      const days = Number(b.expires);
      return {
        status: 200,
        body: {
          token: FAKE.gat,
          name: b.name,
          packages: b.packages,
          scopes: b.scopes,
          packages_and_scopes_permission: b.packages_and_scopes_permission,
          expires: Number.isFinite(days) ? new Date(r0.clock.ms + days * DAY_MS).toISOString() : undefined,
          ...over,
        },
      };
    },
  /** EOTP＋authUrl・doneUrl（A4）。 */
  eotp: (over = {}) => ({ status: 401, headers: { 'www-authenticate': 'OTP' }, body: { authUrl: URLS.auth, doneUrl: URLS.authDone, ...over } }),
  /** authUrl・doneUrl の無い EOTP（classic OTP だけの要求）。 */
  eotpClassic: () => ({ status: 401, headers: { 'www-authenticate': 'OTP' }, body: { error: 'one-time pass required' } }),
  /** password の誤りに当たる 401。 */
  unauthorized: () => ({ status: 401, body: { error: 'unauthorized' } }),
};

/**
 * 合成の registry r0（process の中の fetch）。
 * - requests: 受けた要求の記録 { method, url, host, path, query, headers（小文字の key）, bodyText, json, answered }。
 *   公式の host（https）で無い宛先は answered: 'blocked' で記録し、TypeError で断る。
 * - set({ login, loginDone, tokens, otpDone }): 経路ごとの応答の列。先頭から 1 つずつ使い、最後の 1 つは繰り返す。
 *   既定: login は成功、loginDone は 200＋session token、tokens は issueOk、otpDone は 200＋OTP の結果。
 */
function makeRegistry() {
  const requests = [];
  const cfg = {};
  const r0 = { requests, clock: { ms: NOW_MS } };
  r0.reset = () =>
    Object.assign(cfg, {
      login: [res.loginStart()],
      loginDone: [res.done(FAKE.session)],
      tokens: [res.issueOk()],
      otpDone: [res.done(FAKE.otp)],
    });
  r0.reset();
  r0.set = (more) => {
    for (const [k, v] of Object.entries(more)) {
      if (!(k in cfg)) throw new Error(`fixture: 知らない経路: ${k}`);
      cfg[k] = Array.isArray(v) ? [...v] : [v];
    }
  };
  const next = (q) => (q.length > 1 ? q.shift() : q[0]);
  r0.fetch = async function fixtureFetch(input, init = {}) {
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
    const rec = { method, url: href, host: null, path: null, query: {}, headers, bodyText, json, answered: null };
    requests.push(rec);
    let u;
    try {
      u = new URL(href);
    } catch {
      rec.answered = 'blocked';
      throw new TypeError('fetch failed');
    }
    rec.host = u.host;
    rec.path = u.pathname;
    rec.query = Object.fromEntries(u.searchParams);
    if (u.protocol !== 'https:' || !OFFICIAL.has(u.host)) {
      rec.answered = 'blocked';
      throw new TypeError('fetch failed');
    }
    let q = null;
    if (u.host === 'registry.npmjs.org') {
      if (method === 'POST' && u.pathname === '/-/v1/login') q = cfg.login;
      else if (method === 'GET' && u.pathname === '/-/v1/done' && u.searchParams.get('sessionId') === FAKE.loginId) q = cfg.loginDone;
      else if (method === 'GET' && u.pathname === '/-/v1/done' && u.searchParams.get('authId') === FAKE.otpId) q = cfg.otpDone;
      else if (method === 'POST' && u.pathname === '/-/npm/v1/tokens') q = cfg.tokens;
    }
    let r = q ? next(q) : { status: 404, body: { error: 'not found' } };
    if (typeof r === 'function') r = r(rec, r0);
    if (r.destroy) {
      rec.answered = 'destroy';
      throw new TypeError('fetch failed');
    }
    rec.answered = r.status;
    const text = typeof r.body === 'string' ? r.body : JSON.stringify(r.body === undefined ? {} : r.body);
    return new Response(text, { status: r.status, headers: { 'content-type': 'application/json', ...(r.headers || {}) } });
  };
  return r0;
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

const SPAWN_FNS = ['spawn', 'spawnSync', 'exec', 'execSync', 'execFile', 'execFileSync', 'fork'];

/**
 * 試験 1 つ分の場を作る: r0、偽の HOME・cwd・TMPDIR（box の下）。
 * HOME の .npmrc と env（NPM_TOKEN・NODE_AUTH_TOKEN）には、使われてはいけない合成の token を置く。
 * run(input) は credentialRegister を 1 回呼ぶ（仕様の「1 回の起動」に当たる）。
 *   input: object は 1 行の JSON＋改行、string はそのまま、undefined は空（stdin 無し）。
 *   返す値: { status, step, stdout, stderr, threw, requests, events, files, credRootExists, box }
 *   status: exitCode（例外の時は、その exitCode か 1）。step: result が object の時、その値。stdout: result の 1 行の JSON。
 *   stderr: ctx.stderr への出力＋呼出しの間に process.stdout・process.stderr へ直接書かれた物＋例外の message。
 *   requests: この呼出しの間に r0 が受けた要求。events: この呼出しの間に起こされた子 process（{ kind: 'spawn', fn, args }）。
 *   files: この呼出しで box の下に増えた・変わった path。
 * runCli(input) は build 済みの CLI を子 process で起こす（N-T18 用。接続は全て断って記録する）。
 */
function setup(t) {
  const r0 = makeRegistry();
  const base = fs.mkdtempSync(path.join(os.tmpdir(), 'sb-npmreg-'));
  t.after(() => fs.rmSync(base, { recursive: true, force: true }));
  const box = path.join(base, 'box');
  const home = path.join(box, 'home');
  const work = path.join(box, 'work');
  const tmp = path.join(box, 'tmp');
  const logs = path.join(base, 'logs');
  for (const d of [home, work, tmp, logs]) fs.mkdirSync(d, { recursive: true });
  fs.writeFileSync(path.join(home, '.npmrc'), `//registry.npmjs.org/:_authToken=${FAKE.hostToken}\n`);
  const credRoot = path.join(box, 'state', 'superbash', 'credentials');
  const env = {
    PATH: process.env.PATH,
    HOME: home,
    TMPDIR: tmp,
    NPM_TOKEN: FAKE.envToken,
    NODE_AUTH_TOKEN: FAKE.envToken,
    SUPERBASH_PROJECT_STATE: 'valid',
    SUPERBASH_PROJECT: 'proj-a',
    SUPERBASH_CREDENTIAL_ROOT: credRoot,
  };
  let calls = 0;
  let n = 0;

  async function run(input) {
    const { credentialRegister } = require(REGISTER);
    assert.equal(typeof credentialRegister, 'function', 'credentialRegister が無い');
    const text = input === undefined ? '' : typeof input === 'string' ? input : JSON.stringify(input) + '\n';
    const before = snapshot(box);
    const first = r0.requests.length;
    const events = [];
    let stderr = '';
    const secrets = new Set();
    const ctx = {
      env: { ...env },
      cwd: work,
      stderr: { write: (s) => ((stderr += String(s)), true) },
      addSecret: (v) => typeof v === 'string' && v !== '' && secrets.add(v),
      redact: (s) => [...secrets].reduce((acc, v) => acc.split(v).join('***'), String(s)),
    };
    const seq = ++calls;
    const deps = {
      fetch: r0.fetch,
      now: () => new Date(r0.clock.ms),
      randomBytes: (len) => Uint8Array.from({ length: len }, (_, i) => (seq * 53 + i * 29 + 7) & 0xff),
      readInput: async () => text,
    };
    // 呼出しの間だけ: cwd・HOME などを box の下へ向け、子 process の起動と、直接の出力を記録する。
    const savedCwd = process.cwd();
    const savedEnv = {};
    for (const k of ['HOME', 'TMPDIR', 'NPM_TOKEN', 'NODE_AUTH_TOKEN']) {
      savedEnv[k] = process.env[k];
      process.env[k] = env[k];
    }
    const realSpawn = {};
    for (const name of SPAWN_FNS) {
      realSpawn[name] = cp[name];
      cp[name] = function fixtureSpawn(...a) {
        events.push({ kind: 'spawn', fn: name, args: a.map((v) => (typeof v === 'string' ? v : Array.isArray(v) ? v.map(String) : null)).filter((x) => x !== null) });
        return realSpawn[name].apply(this, a);
      };
    }
    syncBuiltinESMExports();
    const realWrite = { out: process.stdout.write, err: process.stderr.write };
    process.stdout.write = function (c, ...rest) {
      stderr += typeof c === 'string' ? c : Buffer.from(c).toString('utf8');
      return realWrite.out.call(this, c, ...rest);
    };
    process.stderr.write = function (c, ...rest) {
      stderr += typeof c === 'string' ? c : Buffer.from(c).toString('utf8');
      return realWrite.err.call(this, c, ...rest);
    };
    process.chdir(work);
    let ret;
    let threw = null;
    try {
      ret = await credentialRegister({}, ctx, deps);
    } catch (e) {
      threw = e;
    } finally {
      process.chdir(savedCwd);
      process.stdout.write = realWrite.out;
      process.stderr.write = realWrite.err;
      for (const name of SPAWN_FNS) cp[name] = realSpawn[name];
      syncBuiltinESMExports();
      for (const [k, v] of Object.entries(savedEnv)) {
        if (v === undefined) delete process.env[k];
        else process.env[k] = v;
      }
    }
    let status;
    let step = null;
    let stdout = '';
    if (threw) {
      status = typeof threw.exitCode === 'number' ? threw.exitCode : 1;
      stderr += String(threw && threw.message);
    } else {
      status = ret && typeof ret.exitCode === 'number' ? ret.exitCode : 0;
      const v = ret ? ret.result : undefined;
      if (v !== undefined) stdout = JSON.stringify(v) + '\n';
      if (v !== null && typeof v === 'object' && !Array.isArray(v)) step = v;
    }
    const after = snapshot(box);
    const files = [...after.keys()].filter((k) => before.get(k) !== after.get(k));
    return { status, step, stdout, stderr, threw, requests: r0.requests.slice(first), events, files, box, credRootExists: fs.existsSync(credRoot) };
  }

  async function runCli(input) {
    const logFile = path.join(logs, `cli-${++n}.jsonl`);
    const before = snapshot(box);
    const child = cp.spawn(process.execPath, ['--import', GUARD, CLI, ...CLI_ARGV], { cwd: work, env: { ...env, FIXTURE_NPM_LOG: logFile }, stdio: ['pipe', 'pipe', 'pipe'] });
    let stdout = '';
    let stderr = '';
    child.stdout.on('data', (c) => (stdout += c));
    child.stderr.on('data', (c) => (stderr += c));
    child.stdin.on('error', () => {});
    if (input === undefined) child.stdin.end();
    else child.stdin.end(typeof input === 'string' ? input : JSON.stringify(input) + '\n');
    const timer = setTimeout(() => child.kill('SIGKILL'), RUN_TIMEOUT_MS);
    const [status, signal] = await new Promise((resolve) => child.on('close', (code, sig) => resolve([code, sig])));
    clearTimeout(timer);
    let step = null;
    try {
      const v = JSON.parse(stdout.replace(/\n$/, ''));
      if (v !== null && typeof v === 'object' && !Array.isArray(v)) step = v;
    } catch {
      // 1 行の JSON でない
    }
    const events = fs.existsSync(logFile)
      ? fs
          .readFileSync(logFile, 'utf8')
          .split('\n')
          .filter((l) => l !== '')
          .map((l) => JSON.parse(l))
      : [];
    const after = snapshot(box);
    const files = [...after.keys()].filter((k) => before.get(k) !== after.get(k));
    return { status, signal, step, stdout, stderr, threw: null, requests: [], events, files, box, credRootExists: fs.existsSync(credRoot) };
  }

  return { r0, run, runCli, box, home, work, credRoot };
}

/** `begin` の要求（npm は callback を使わないので callbackUrl は渡さない）。 */
const begin = (input = {}) => ({ op: 'begin', input, context: { registrationId: FAKE.registrationId, state: FAKE.state } });
/** `resume` の要求。event は { type: 'poll' }・{ type: 'input', values }・{ type: 'callback', params }。 */
const resume = (event, context) => ({ op: 'resume', event, context });
const poll = (context) => resume({ type: 'poll' }, context);
const input = (values, context) => resume({ type: 'input', values }, context);

/** 結果の step が kind である事を確かめて返す（違う時は、状態と reason を message に出す。値は全て合成）。 */
function stepOf(result, kind, label = '') {
  const got = result.step ? result.step.kind : null;
  if (got !== kind) {
    const why = result.step && result.step.kind === 'failed' ? ` reason=${result.step.reason}` : '';
    const err = result.threw ? ` 例外: ${String(result.threw.message).slice(0, 200)}` : '';
    assert.fail(`${label} 応答の kind は ${kind} のはずが ${got}${why}（終了 code ${result.status}）${err}`);
  }
  return result.step;
}

/**
 * 手順を先頭から upTo まで進め、各段の結果を返す。途中の kind が合わない時は失敗する。
 *   'begin'  : S1。begin → interaction
 *   'login'  : S2。poll → input（選択の画面）。r0 の loginDone は呼ぶ前に決めておく（既定は 1 回目で 200）
 *   'select' : S3。input（selection）→ input（再認証の画面）
 *   'issue'  : S4。input（password）→ 何でも（completed・interaction・failed。kind は確かめない）
 *   'otp'    : S5。issue が interaction の時、poll → 何でも
 * 返す値: { begin, login, select, issue, otp }（進めた所まで）。
 */
async function drive(fx, upTo, { selection = SELECTION, password = FAKE.password } = {}) {
  const out = {};
  out.begin = await fx.run(begin());
  if (upTo === 'begin') return out;
  out.login = await fx.run(poll(stepOf(out.begin, 'interaction', 'S1').context));
  if (upTo === 'login') return out;
  out.select = await fx.run(input({ ...selection }, stepOf(out.login, 'input', 'S2').context));
  if (upTo === 'select') return out;
  out.issue = await fx.run(input({ password }, stepOf(out.select, 'input', 'S3').context));
  if (upTo === 'issue') return out;
  out.otp = await fx.run(poll(stepOf(out.issue, 'interaction', 'S4').context));
  if (upTo === 'otp') return out;
  throw new Error(`fixture: 知らない段: ${upTo}`);
}

/** stdout のうち、allow の key（'context'・'credentials'）を除いた部分の文字列。step が読めない時は stdout そのもの。 */
function outside(result, allow = []) {
  if (!result.step) return result.stdout;
  const c = { ...result.step };
  for (const k of allow) delete c[k];
  return JSON.stringify(c);
}

/**
 * values のどれも、stdout（allow の key の中を除く）・stderr・子 process の記録・増えた file の中身に無い事を確かめる。
 * r0 への要求の中身はここでは見ない（置き場の検査は result.requests で行う）。
 */
function assertNoLeak(result, values, { allow = [], label = '' } = {}) {
  const out = outside(result, allow);
  const ev = JSON.stringify(result.events);
  for (const v of values) {
    assert.ok(!out.includes(v), `${label} stdout（${allow.join('・') || '全体'}の他）に合成の秘密がある`);
    assert.ok(!result.stderr.includes(v), `${label} stderr に合成の秘密がある`);
    assert.ok(!ev.includes(v), `${label} 子 process の引数・断った接続の記録に合成の秘密がある`);
    for (const f of result.files) {
      if (f.endsWith('/')) continue;
      const p = path.join(result.box, f);
      if (fs.existsSync(p)) assert.ok(!fs.readFileSync(p, 'utf8').includes(v), `${label} 作られた file に合成の秘密がある: ${f}`);
    }
  }
}

/** この呼出しが、file を作らず、子 process を起こさず、公式の host の他へ要求していない事を確かめる（5.6）。 */
function assertContained(result, label = '') {
  assert.deepEqual(result.files, [], `${label} file を作らない`);
  assert.equal(result.credRootExists, false, `${label} 保存の根を作らない`);
  assert.deepEqual(result.events, [], `${label} 子 process を起こさない（CLI では、外への接続も無い）`);
  assert.deepEqual(
    result.requests.filter((q) => q.answered === 'blocked').map((q) => q.url),
    [],
    `${label} 公式の host（https）の他へ要求しない`,
  );
}

module.exports = { ROOT, REGISTER, CLI, REGISTRY, NOW_MS, DAY_MS, FAKE, URLS, SELECTION, SCOPE_SELECTION, res, setup, begin, resume, poll, input, stepOf, drive, outside, assertNoLeak, assertContained };
