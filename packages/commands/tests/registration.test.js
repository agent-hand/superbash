'use strict';
// gitea credential register（#45）: docs/specs/gitea-credential-registration.md 9 章の条件（G-01〜G-59）。
// 合成の認可先（127.0.0.1 の HTTP server）と、合成の client の設定の file だけを使う。実際の Gitea・実際の token は使わない。
// 要求ごとに CLI（tools/gitea/dist/cli.mjs）を別の process で起こす（process の間で引き継ぐのは前の結果の context だけ。G-43）。

const assert = require('node:assert/strict');
const { spawn } = require('node:child_process');
const crypto = require('node:crypto');
const fs = require('node:fs');
const http = require('node:http');
const path = require('node:path');
const test = require('node:test');

const { rmTmp } = require('./helpers/env');
const H = require('./helpers/publish');

const CB = 'http://127.0.0.1:9/callback/fixture';
const TOKEN = 'fixture-access-token-IIIIIIIIIIII';
const REFRESH = 'fixture-refresh-token-JJJJJJJJJJJJ';
const CLIENT_SECRET = 'fixture-client-secret-HHHHHHHHHHHH';
const CODE = 'fixture-auth-code-LLLLLLLL';
const LOGIN = 'fixture-user';
const REASONS = [
  'invalid_input',
  'invalid_url',
  'client_config_missing',
  'callback_mismatch',
  'unsupported_version',
  'invalid_scope_selection',
  'authorization_denied',
  'callback_invalid',
  'exchange_failed',
  'scope_mismatch',
  'verification_failed',
];

// 全ての起動の stdout・stderr（G-23 で見る）。
const seen = [];

/** 合成の認可先。cfg を書き換えて応答を変える。 */
async function startAuth() {
  const requests = [];
  const cfg = {
    version: { status: 200, body: { version: '1.23.0' } },
    exchange: { status: 200, body: { access_token: TOKEN, token_type: 'bearer' } },
    user: { status: 200, body: { login: LOGIN } },
  };
  const server = http.createServer((req, res) => {
    const chunks = [];
    req.on('data', (c) => chunks.push(c));
    req.on('end', () => {
      const u = new URL(req.url, 'http://x');
      requests.push({ method: req.method, path: u.pathname, url: req.url, headers: req.headers, body: Buffer.concat(chunks).toString('utf8') });
      const send = (r) => {
        res.writeHead(r.status, { 'Content-Type': 'application/json', ...(r.headers || {}) });
        res.end(r.raw !== undefined ? r.raw : JSON.stringify(r.body));
      };
      if (req.method === 'GET' && u.pathname === '/api/v1/version') return send(cfg.version);
      if (req.method === 'POST' && u.pathname === '/login/oauth/access_token') return send(cfg.exchange);
      if (req.method === 'GET' && u.pathname === '/api/v1/user') return send(cfg.user);
      return send({ status: 404, body: { message: 'not found' } });
    });
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const { port } = server.address();
  return {
    cfg,
    requests,
    port,
    url: `http://127.0.0.1:${port}`,
    close: () =>
      new Promise((r) => {
        server.close(r);
        if (server.closeAllConnections) server.closeAllConnections();
      }),
  };
}

/** 誰も待っていない port の URL。 */
async function closedUrl() {
  const s = http.createServer();
  await new Promise((r) => s.listen(0, '127.0.0.1', r));
  const { port } = s.address();
  await new Promise((r) => s.close(r));
  return `http://127.0.0.1:${port}`;
}

function exec(args, input, env, cwd) {
  return new Promise((resolve) => {
    const child = spawn(process.execPath, [H.mainOf('gitea'), 'credential', 'register', ...args], { env, cwd, stdio: [input === undefined ? 'ignore' : 'pipe', 'pipe', 'pipe'] });
    if (input !== undefined) child.stdin.end(input);
    let stdout = '';
    let stderr = '';
    child.stdout.on('data', (c) => (stdout += c));
    child.stderr.on('data', (c) => (stderr += c));
    child.on('close', (status) => {
      let step = null;
      try {
        step = JSON.parse(stdout);
      } catch {
        // JSON でない出力
      }
      const r = { status, stdout, stderr, step };
      seen.push(r);
      resolve(r);
    });
  });
}

/** dir の下の全ての file の名前・大きさ・更新の時刻。 */
function snapshot(dir) {
  const out = [];
  const walk = (d) => {
    for (const e of fs.readdirSync(d, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
      const p = path.join(d, e.name);
      if (e.isDirectory()) {
        out.push(`${p}/`);
        walk(p);
      } else {
        const st = fs.statSync(p);
        out.push(`${p} ${st.size} ${st.mtimeMs}`);
      }
    }
  };
  walk(dir);
  return out;
}

const START = { registrationId: 'reg-1', state: 'st-resume', callbackUrl: CB };
const beginReq = (url, ctx = {}) => ({ op: 'begin', input: { url }, context: { registrationId: 'reg-1', state: 'st-begin', callbackUrl: CB, ...ctx } });
const inputReq = (context, features, start = START) => ({ op: 'resume', context, start, event: { type: 'input', values: { features } } });
const callbackReq = (context, params, start = START) => ({ op: 'resume', context, start, event: { type: 'callback', params } });
const OK_PARAMS = { code: CODE, state: 'st-resume' };

/** 作業 dir・合成の認可先・client の設定の file（既定は 9 章の前提の 1 件）を作る。 */
async function setup(t) {
  const work = H.makeTmp('registration-test-');
  t.after(() => rmTmp(work));
  const auth = await startAuth();
  t.after(() => auth.close());
  const bin = path.join(work, 'bin');
  const home = path.join(work, 'home');
  fs.mkdirSync(bin);
  fs.mkdirSync(home);
  const gitRecord = path.join(work, 'git-called');
  // 偽の git。呼ばれたら記録して、値を返す（呼ばれない事を見るため）。
  fs.writeFileSync(path.join(bin, 'git'), '#!/bin/sh\necho called >> "$FAKE_GIT_RECORD"\nprintf "password=fixture-host-git-token\\n"\n');
  fs.chmodSync(path.join(bin, 'git'), 0o755);
  const file = path.join(work, 'clients.json');
  const client = (more = {}) => ({ instance: auth.url, client_id: 'c1', redirect_uri: CB, ...more });
  const setClients = (list) => fs.writeFileSync(file, JSON.stringify(list));
  setClients([client()]);
  const env = { HOME: home, PATH: bin, TMPDIR: work, SUPERBASH_GITEA_OAUTH_CLIENTS_FILE: file, FAKE_GIT_RECORD: gitRecord };
  const run = (req, more = {}) => exec(['--stdin-json'], JSON.stringify(req) + '\n', { ...env, ...more }, work);
  const raw = (args, input, more = {}) => exec(args, input, { ...env, ...more }, work);
  /** begin → resume（input）。interaction の step を返す。 */
  const interaction = async (features = ['release']) => {
    const b = await run(beginReq(auth.url));
    assert.equal(b.step && b.step.kind, 'input', b.stdout + b.stderr);
    const i = await run(inputReq(b.step.context, features));
    assert.equal(i.step && i.step.kind, 'interaction', i.stdout + i.stderr);
    return i.step;
  };
  const paths = () => auth.requests.map((r) => `${r.method} ${r.path}`);
  return { work, auth, env, run, raw, client, setClients, interaction, paths, gitRecord };
}

function isFailed(r, reason) {
  assert.equal(r.status, 0, r.stderr);
  assert.deepEqual(r.step, { kind: 'failed', reason }, r.stdout);
}

const scopeOf = (step) => new URL(step.url).searchParams.get('scope');

test('使い方の誤り: 要求の形でない stdin では stdout に何も出さず、終了 code 2', async (t) => {
  const s = await setup(t);
  const PASTED = 'fixture-pasted-token-KKKKKKKK';
  const good = JSON.stringify(beginReq(s.auth.url));
  for (const [args, input] of [
    [[], good + '\n'],
    [['--stdin-json'], undefined],
    [['--stdin-json'], ''],
    [['--stdin-json'], 'not json\n'],
    [['--stdin-json'], JSON.stringify({ url: s.auth.url, token: PASTED }) + '\n'],
    [['--stdin-json'], JSON.stringify([beginReq(s.auth.url)]) + '\n'],
    [['--stdin-json'], JSON.stringify({ op: 'other' }) + '\n'],
    [['--stdin-json'], good + '\n' + good + '\n'],
    [['--stdin-json', '--url', s.auth.url], good + '\n'],
  ]) {
    const r = await s.raw(args, input);
    assert.equal(r.status, 2, `${JSON.stringify(args)} ${String(input).slice(0, 40)}: ${r.stdout}${r.stderr}`);
    assert.equal(r.stdout, '');
    assert.ok(!r.stderr.includes(PASTED));
  }
  assert.deepEqual(s.auth.requests, [], '認可先へ何も送らない');
});

test('G-01・G-44・G-47: begin は input（features の multiselect）を返し、認可先への要求は版の確認だけ', async (t) => {
  const s = await setup(t);
  const r = await s.run(beginReq(s.auth.url));
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.step.kind, 'input');
  assert.equal(r.stdout, JSON.stringify(r.step) + '\n', 'stdout は 1 行の JSON');
  const { fields } = r.step.screen;
  assert.equal(fields.length, 1);
  assert.equal(fields[0].name, 'features');
  assert.equal(fields[0].type, 'multiselect');
  assert.equal(fields[0].required, true);
  assert.deepEqual(fields[0].options.map((o) => o.value), ['repo_user', 'repo_org', 'release']);
  assert.deepEqual(s.paths(), ['GET /api/v1/version']);
  // G-44
  assert.deepEqual(Object.keys(r.step.context).sort(), ['base', 'v']);
  for (const f of fields) {
    assert.notEqual(f.type, 'password');
    assert.ok(!/token|password/i.test(f.name));
  }
  // G-47
  assert.ok(fields[0].options.find((o) => o.value === 'repo_user').label.includes('write:user'));
});

test('G-02・G-03・G-36・G-54: input・url の誤りは failed で、認可先へ何も送らない', async (t) => {
  const s = await setup(t);
  const withInput = (input) => ({ ...beginReq(s.auth.url), input });
  // G-02
  isFailed(await s.run(withInput({ url: s.auth.url, token: 'fixture-pasted-token-MMMMMMMM' })), 'invalid_input');
  // G-03
  for (const url of ['ftp://127.0.0.1/x', `http://u:p@127.0.0.1:${s.auth.port}`, `${s.auth.url}?a=1`, `${s.auth.url}#f`, 'not a url']) {
    isFailed(await s.run(beginReq(url)), 'invalid_url');
  }
  // G-36
  isFailed(await s.run(withInput({ url: 'ftp://127.0.0.1/x', token: 'fixture-pasted-token-MMMMMMMM' })), 'invalid_input');
  s.setClients([]);
  isFailed(await s.run(beginReq('ftp://127.0.0.1/x')), 'invalid_url');
  s.setClients([s.client()]);
  // G-54
  isFailed(await s.run(withInput({})), 'invalid_input');
  isFailed(await s.run(withInput({ url: s.auth.url, extra: 'x' })), 'invalid_input');
  assert.deepEqual(s.auth.requests, []);
});

test('G-04・G-06・G-30・G-55: callbackUrl・client の設定の誤りは、版の確認の前に断る', async (t) => {
  const s = await setup(t);
  // G-04
  const noCb = beginReq(s.auth.url);
  delete noCb.context.callbackUrl;
  isFailed(await s.run(noCb), 'client_config_missing');
  // G-06
  s.setClients([s.client({ redirect_uri: CB + 'x' })]);
  isFailed(await s.run(beginReq(s.auth.url)), 'callback_mismatch');
  // G-30
  s.setClients([s.client({ client_id: undefined })]);
  isFailed(await s.run(beginReq(s.auth.url)), 'client_config_missing');
  // G-55
  assert.deepEqual(s.auth.requests, []);
});

test('G-05・G-42・G-45: client の設定が無い時は failed で、認可先へ何も送らず、他の取得方法へ fallback しない', async (t) => {
  const s = await setup(t);
  s.setClients([]);
  isFailed(await s.run(beginReq(s.auth.url)), 'client_config_missing');
  // 設定の file を指す env が無い時も同じ
  isFailed(await s.run(beginReq(s.auth.url), { SUPERBASH_GITEA_OAUTH_CLIENTS_FILE: undefined }), 'client_config_missing');
  // G-45: 環境変数に token があり、host の git credential が値を返せる
  const r = await s.run(beginReq(s.auth.url), { GITEA_TOKEN: 'fixture-env-token-NNNNNNNN', GH_TOKEN: 'fixture-env-token-NNNNNNNN' });
  isFailed(r, 'client_config_missing');
  assert.ok(!fs.existsSync(s.gitRecord), 'git を呼ばない');
  assert.deepEqual(s.auth.requests, []);
});

test('G-07・G-08・G-09・G-35: 版の判定', async (t) => {
  const s = await setup(t);
  s.auth.cfg.version = { status: 200, body: { version: '1.22.6' } };
  isFailed(await s.run(beginReq(s.auth.url)), 'unsupported_version');
  s.auth.cfg.version = { status: 200, body: { version: '28.0.0' } };
  assert.equal((await s.run(beginReq(s.auth.url))).step.kind, 'input');
  s.auth.cfg.version = { status: 404, raw: 'not found' };
  isFailed(await s.run(beginReq(s.auth.url)), 'unsupported_version');
  s.auth.cfg.version = { status: 200, body: { version: 'unknown' } };
  isFailed(await s.run(beginReq(s.auth.url)), 'unsupported_version');
  // G-35: 接続できない
  const dead = await closedUrl();
  s.setClients([s.client({ instance: dead })]);
  isFailed(await s.run(beginReq(dead)), 'unsupported_version');
});

test('G-10・G-15・G-16・G-37: resume（input）は interaction を返し、認可 URL の項目は仕様の通り', async (t) => {
  const s = await setup(t);
  const step = await s.interaction(['release']);
  assert.deepEqual(step.wait, { type: 'callback' });
  const u = new URL(step.url);
  assert.equal(`${u.origin}${u.pathname}`, `${s.auth.url}/login/oauth/authorize`);
  assert.ok(step.url.startsWith(`${s.auth.url}/login/oauth/authorize?`));
  const q = u.searchParams;
  assert.equal(q.get('scope'), 'read:user write:repository');
  assert.equal(q.get('state'), 'st-resume', 'begin の state（st-begin）でなく resume の start.state');
  assert.equal(q.get('code_challenge_method'), 'S256');
  assert.equal(q.get('redirect_uri'), CB);
  assert.equal(q.get('client_id'), 'c1');
  assert.equal(q.get('response_type'), 'code');
  assert.equal(q.get('code_challenge'), crypto.createHash('sha256').update(step.context.code_verifier).digest('base64url'));
  assert.deepEqual(s.paths(), ['GET /api/v1/version'], 'resume（input）は認可先へ何も送らない');
});

test('G-11・G-12・G-13・G-15・G-59: 選択値と scope', async (t) => {
  const s = await setup(t);
  const b = await s.run(beginReq(s.auth.url));
  for (const [features, scope] of [
    [['release'], 'read:user write:repository'],
    [['repo_user'], 'write:repository write:user'],
    [['repo_org'], 'read:user write:organization write:repository'],
    [['repo_user', 'repo_org', 'release'], 'write:organization write:repository write:user'],
    [['repo_user', 'release'], 'write:repository write:user'],
    [['repo_org', 'release'], 'read:user write:organization write:repository'],
    [['repo_user', 'repo_org'], 'write:organization write:repository write:user'],
  ]) {
    const r = await s.run(inputReq(b.step.context, features));
    assert.equal(r.step.kind, 'interaction', r.stdout);
    assert.equal(scopeOf(r.step), scope, JSON.stringify(features));
    // G-15
    const words = scopeOf(r.step).split(' ');
    assert.ok(words.length > 0 && words.every((w) => w !== ''));
    for (const w of ['all', 'public-only', 'openid']) assert.ok(!words.includes(w));
    assert.ok(r.step.url.startsWith(`${s.auth.url}/login/oauth/authorize`));
  }
});

test('G-14・G-57: 選択値の誤りは invalid_scope_selection', async (t) => {
  const s = await setup(t);
  const b = await s.run(beginReq(s.auth.url));
  for (const features of [[], ['admin'], 'release', ['release', 1], ['release', 'admin']]) {
    isFailed(await s.run(inputReq(b.step.context, features)), 'invalid_scope_selection');
  }
});

test('G-27・G-31: resume（input）でも client の設定を引き直す', async (t) => {
  const s = await setup(t);
  const b = await s.run(beginReq(s.auth.url));
  s.setClients([]);
  isFailed(await s.run(inputReq(b.step.context, ['release'])), 'client_config_missing');
  s.setClients([s.client({ redirect_uri: CB + 'x' })]);
  isFailed(await s.run(inputReq(b.step.context, ['release'])), 'callback_mismatch');
});

test('G-17・G-24・G-38・G-41・G-43・G-48・G-52・G-56・G-29: callback から completed まで', async (t) => {
  const s = await setup(t);
  const inter = await s.interaction(['release']);
  const before = snapshot(s.work);
  const r = await s.run(callbackReq(inter.context, OK_PARAMS));
  assert.deepEqual(snapshot(s.work), before, 'file を書かない（G-24・G-43）');
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.step.kind, 'completed', r.stdout);
  assert.equal(r.step.target, s.auth.url);
  // G-48・G-29: scope・expires_in・refresh_token の無い応答
  assert.deepEqual(r.step.credentials, {
    version: 1,
    url: s.auth.url,
    access_token: TOKEN,
    scopes: ['read:user', 'write:repository'],
    scopes_verified: false,
    login: LOGIN,
  });
  assert.deepEqual(s.paths(), ['GET /api/v1/version', 'POST /login/oauth/access_token', 'GET /api/v1/user']);
  // G-38・G-52
  const body = JSON.parse(s.auth.requests[1].body);
  const q = new URL(inter.url).searchParams;
  assert.equal(body.grant_type, 'authorization_code');
  assert.equal(body.code, CODE);
  assert.equal(body.client_id, 'c1');
  assert.equal(body.redirect_uri, q.get('redirect_uri'));
  assert.equal(crypto.createHash('sha256').update(body.code_verifier).digest('base64url'), q.get('code_challenge'));
  assert.ok(!('client_secret' in body));
  // G-56
  assert.ok(s.auth.requests[2].headers.authorization.includes(TOKEN));
  // G-41
  const text = JSON.stringify(r.step.credentials);
  for (const v of [inter.context.code_verifier, CODE, 'st-resume']) assert.ok(!text.includes(v));
});

test('G-28・G-40: confidential client と、期限・refresh_token のある応答', async (t) => {
  const s = await setup(t);
  s.setClients([s.client({ client_secret: CLIENT_SECRET })]);
  s.auth.cfg.exchange = { status: 200, body: { access_token: TOKEN, token_type: 'bearer', expires_in: 3600, refresh_token: REFRESH } };
  const inter = await s.interaction(['release']);
  const r = await s.run(callbackReq(inter.context, OK_PARAMS));
  assert.equal(r.step.kind, 'completed', r.stdout);
  assert.equal(JSON.parse(s.auth.requests[1].body).client_secret, CLIENT_SECRET);
  assert.ok(!JSON.stringify(r.step).includes(CLIENT_SECRET));
  assert.match(r.step.credentials.expires_at, /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/);
  assert.equal(r.step.credentials.refresh_token, REFRESH);
});

test('G-18・G-19・G-32・G-22・G-58: callback の誤りは交換の要求を送らない', async (t) => {
  const s = await setup(t);
  const inter = await s.interaction(['release']);
  const before = snapshot(s.work);
  isFailed(await s.run(callbackReq(inter.context, { error: 'access_denied', state: 'st-resume' })), 'authorization_denied');
  isFailed(await s.run(callbackReq(inter.context, { error: 'access_denied', code: CODE, state: 'st-resume' })), 'authorization_denied');
  isFailed(await s.run(callbackReq(inter.context, { state: 'st-resume' })), 'callback_invalid');
  // G-22
  isFailed(await s.run({ op: 'resume', context: inter.context, start: START, event: { type: 'poll' } }), 'invalid_input');
  assert.deepEqual(s.paths(), ['GET /api/v1/version']);
  assert.deepEqual(snapshot(s.work), before);
});

test('G-20・G-39・G-21・G-33・G-58: 交換・検証の失敗', async (t) => {
  const s = await setup(t);
  const inter = await s.interaction(['release']);
  const before = snapshot(s.work);
  const cb = () => s.run(callbackReq(inter.context, OK_PARAMS));
  // G-20
  s.auth.cfg.exchange = { status: 400, body: { error: 'invalid_grant' } };
  isFailed(await cb(), 'exchange_failed');
  s.auth.cfg.exchange = { status: 200, body: { token_type: 'bearer' } };
  isFailed(await cb(), 'exchange_failed');
  // G-39
  s.auth.cfg.exchange = { status: 302, body: {}, headers: { Location: `${s.auth.url}/elsewhere` } };
  isFailed(await cb(), 'exchange_failed');
  assert.ok(!s.auth.requests.some((r) => r.path === '/elsewhere'));
  assert.ok(!s.paths().includes('GET /api/v1/user'), '交換に失敗した時は検証を呼ばない');
  // G-21
  s.auth.cfg.exchange = { status: 200, body: { access_token: TOKEN, token_type: 'bearer' } };
  s.auth.cfg.user = { status: 401, body: { message: 'unauthorized' } };
  isFailed(await cb(), 'verification_failed');
  // G-33
  s.auth.cfg.user = { status: 200, body: { login: 1 } };
  isFailed(await cb(), 'verification_failed');
  assert.deepEqual(snapshot(s.work), before);
});

test('G-49・G-50・G-51・G-58: 交換の応答の scope の照合', async (t) => {
  const s = await setup(t);
  const withScope = (scope) => (s.auth.cfg.exchange = { status: 200, body: { access_token: TOKEN, token_type: 'bearer', scope } });
  const release = await s.interaction(['release']);
  const before = snapshot(s.work);
  // G-50
  for (const scope of ['read:user', 'read:user write:organization write:repository', 'all', 'write:repository write:user']) {
    withScope(scope);
    isFailed(await s.run(callbackReq(release.context, OK_PARAMS)), 'scope_mismatch');
  }
  assert.ok(!s.paths().includes('GET /api/v1/user'));
  assert.deepEqual(snapshot(s.work), before);
  // G-49
  withScope('write:repository read:user');
  const ok = await s.run(callbackReq(release.context, OK_PARAMS));
  assert.equal(ok.step.kind, 'completed', ok.stdout);
  assert.equal(ok.step.credentials.scopes_verified, true);
  assert.deepEqual(ok.step.credentials.scopes, ['read:user', 'write:repository']);
  // G-51
  const user = await s.interaction(['repo_user']);
  for (const scope of ['write:repository write:user', 'read:user write:repository write:user']) {
    withScope(scope);
    const r = await s.run(callbackReq(user.context, OK_PARAMS));
    assert.equal(r.step.kind, 'completed', r.stdout);
    assert.equal(r.step.credentials.scopes_verified, true);
  }
});

test('G-53: interaction の後に client の設定が消えたら、交換の要求を送らない', async (t) => {
  const s = await setup(t);
  const inter = await s.interaction(['release']);
  s.setClients([]);
  isFailed(await s.run(callbackReq(inter.context, OK_PARAMS)), 'client_config_missing');
  assert.deepEqual(s.paths(), ['GET /api/v1/version']);
});

test('G-25・G-26・G-34・G-46: URL の正規化（target の同一と別）', async (t) => {
  const { normalizeInstanceUrl: n } = await import('../src/gitea/lib/registration.ts');
  // G-25
  assert.equal(n('https://h.example.invalid/'), 'https://h.example.invalid');
  assert.equal(n('https://h.example.invalid:443'), 'https://h.example.invalid');
  assert.equal(n('HTTPS://H.EXAMPLE.INVALID'), 'https://h.example.invalid');
  // G-34
  assert.equal(n('http://h.example.invalid:80'), n('http://h.example.invalid'));
  assert.equal(n('https://h.example.invalid/gitea//'), n('https://h.example.invalid/gitea'));
  // G-26・G-46
  assert.notEqual(n('http://h.example.invalid'), n('https://h.example.invalid'));
  assert.notEqual(n('https://h.example.invalid'), n('https://h.example.invalid/gitea'));
  assert.notEqual(n('https://h.example.invalid:8443'), n('https://h.example.invalid'));
  // 登録の結果でも同じ（書き方の違う同じ URL は、同じ base になる）
  const s = await setup(t);
  const a = await s.run(beginReq(`${s.auth.url}/`));
  const b = await s.run(beginReq(`HTTP://127.0.0.1:${s.auth.port}`));
  assert.equal(a.step.context.base, s.auth.url);
  assert.equal(b.step.context.base, s.auth.url);
});

// この file の最後に置く（上の全ての起動の出力を見る）。
test('G-23: 全ての stdout・stderr で、秘密の値は決まった所だけにあり、failed の reason は固定の語だけ', () => {
  assert.ok(seen.length > 50, `起動の数: ${seen.length}`);
  const verifiers = seen.filter((r) => r.step && r.step.kind === 'interaction').map((r) => r.step.context.code_verifier);
  assert.ok(verifiers.length > 0);
  let completed = 0;
  for (const r of seen) {
    const all = r.stdout + r.stderr;
    assert.ok(!all.includes(CLIENT_SECRET), 'client secret はどこにも無い');
    assert.ok(!r.stderr.includes(TOKEN) && !r.stderr.includes(REFRESH));
    if (r.stdout.includes(TOKEN) || r.stdout.includes(REFRESH)) {
      assert.equal(r.step.kind, 'completed');
      completed++;
      const { credentials, ...rest } = r.step;
      assert.ok(!JSON.stringify(rest).includes(TOKEN) && !JSON.stringify(rest).includes(REFRESH));
      assert.equal(credentials.access_token, TOKEN);
    }
    for (const v of verifiers) {
      if (!all.includes(v)) continue;
      assert.ok(!r.stderr.includes(v));
      assert.equal(r.step.kind, 'interaction');
      assert.equal(r.step.context.code_verifier, v);
      assert.ok(!JSON.stringify({ ...r.step, context: { ...r.step.context, code_verifier: '' } }).includes(v));
    }
    if (r.step && r.step.kind === 'failed') {
      assert.deepEqual(Object.keys(r.step), ['kind', 'reason']);
      assert.ok(REASONS.includes(r.step.reason), r.step.reason);
    }
  }
  assert.ok(completed > 0);
});
