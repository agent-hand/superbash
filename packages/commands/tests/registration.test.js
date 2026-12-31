'use strict';
// gitea credential register（#45、直接 PAT）: docs/specs/gitea-credential-registration.md（第 4 版）9.2 の条件（G-xx・GP-xx）。
// 合成の Gitea（127.0.0.1 の HTTP server）だけを使う。実際の Gitea、実際の ID・password・Token は使わない。
// 要求ごとに CLI を別の process で起こす（process の間で引き継ぐのは前の結果の context だけ。G-43）。
// https の URL の正規化（G-25・G-26・G-34・G-46）は、合成の Gitea が http の為、正規化の関数を直接呼んで確かめる。

const assert = require('node:assert/strict');
const { spawn } = require('node:child_process');
const fs = require('node:fs');
const http = require('node:http');
const path = require('node:path');
const test = require('node:test');

const { rmTmp } = require('./helpers/env');
const H = require('./helpers/publish');

const T = 'fixture-pat-IIIIIIIIIIIIIIIIIIII';
const PW = 'fixture-password-PPPPPPPPPPPP';
const USER = 'alice';
const BASIC = Buffer.from(`${USER}:${PW}`).toString('base64');
const REASONS = [
  'invalid_input',
  'invalid_url',
  'insecure_transport',
  'unsupported_version',
  'invalid_scope_selection',
  'authentication_failed',
  'issue_failed',
  'scope_mismatch',
  'verification_failed',
];
const TOKENS_PATH = '/api/v1/users/alice/tokens';

// 全ての起動の stdout・stderr（G-23 で見る）。
const seen = [];

/** 発行の応答（201）。over で key を上書きする（undefined は key を消す）。 */
const issued = (body, over = {}) => ({
  status: 201,
  body: { id: 1, name: body.name, sha1: T, token_last_eight: T.slice(-8), scopes: body.scopes, ...over },
});

/** 合成の Gitea。cfg を書き換えて応答を変える。 */
async function startGitea() {
  const requests = [];
  const cfg = {
    version: { status: 200, body: { version: '1.23.0' } },
    issue: (body) => issued(body),
    user: { status: 200, body: { login: USER } },
  };
  const server = http.createServer((req, res) => {
    const chunks = [];
    req.on('data', (c) => chunks.push(c));
    req.on('end', () => {
      const p = req.url.split('?')[0];
      const text = Buffer.concat(chunks).toString('utf8');
      requests.push({ method: req.method, path: p, headers: req.headers, body: text });
      const send = (r) => {
        res.writeHead(r.status, { 'Content-Type': 'application/json', ...(r.headers || {}) });
        res.end(r.raw !== undefined ? r.raw : JSON.stringify(r.body));
      };
      if (req.method === 'GET' && p === '/api/v1/version') return send(cfg.version);
      if (req.method === 'POST' && /^\/api\/v1\/users\/[^/]+\/tokens$/.test(p)) {
        let body = {};
        try {
          body = JSON.parse(text);
        } catch {
          // JSON でない body
        }
        const r = cfg.issue(body);
        if (r.drop) return req.socket.destroy();
        return send(r);
      }
      if (req.method === 'GET' && p === '/api/v1/user') return send(cfg.user);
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

const START = { registrationId: 'reg-1', state: 'st-resume' };
const VALUES = { username: USER, password: PW, features: ['release'] };
const beginReq = (url, ctx = {}) => ({ op: 'begin', input: { url }, context: { registrationId: 'reg-1', state: 'st-begin', ...ctx } });
const resumeReq = (context, values) => ({ op: 'resume', context, start: START, event: { type: 'input', values } });

/** 作業 dir と合成の Gitea を作る。 */
async function setup(t) {
  const work = H.makeTmp('registration-test-');
  t.after(() => rmTmp(work));
  const gitea = await startGitea();
  t.after(() => gitea.close());
  const bin = path.join(work, 'bin');
  const home = path.join(work, 'home');
  fs.mkdirSync(bin);
  fs.mkdirSync(home);
  const gitRecord = path.join(work, 'git-called');
  // 偽の git。呼ばれたら記録して、値を返す（呼ばれない事を見るため）。
  fs.writeFileSync(path.join(bin, 'git'), '#!/bin/sh\necho called >> "$FAKE_GIT_RECORD"\nprintf "password=fixture-host-git-token\\n"\n');
  fs.chmodSync(path.join(bin, 'git'), 0o755);
  const env = { HOME: home, PATH: bin, TMPDIR: work, FAKE_GIT_RECORD: gitRecord };
  const run = (req, more = {}) => exec(['--stdin-json'], JSON.stringify(req) + '\n', { ...env, ...more }, work);
  const raw = (args, input, more = {}) => exec(args, input, { ...env, ...more }, work);
  /** begin を通して context を得る。合成の Gitea の記録は空に戻す。 */
  const ctx = async () => {
    const b = await run(beginReq(gitea.url));
    assert.equal(b.step && b.step.kind, 'input', b.stdout + b.stderr);
    gitea.requests.length = 0;
    return b.step.context;
  };
  /** 基本の条件（values で上書き）。 */
  const submit = async (values = {}, more) => run(resumeReq(await ctx(), { ...VALUES, ...values }), more);
  /** values をそのまま渡す。 */
  const submitRaw = async (values) => run(resumeReq(await ctx(), values));
  const paths = () => gitea.requests.map((r) => `${r.method} ${r.path}`);
  const posts = () => gitea.requests.filter((r) => r.method === 'POST');
  const scopesSent = () => JSON.parse(posts()[0].body).scopes;
  return { work, gitea, env, run, raw, ctx, submit, submitRaw, paths, posts, scopesSent, gitRecord };
}

function isFailed(r, reason) {
  assert.equal(r.status, 0, r.stderr);
  assert.deepEqual(r.step, { kind: 'failed', reason }, r.stdout);
}

function isCompleted(r) {
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.step && r.step.kind, 'completed', r.stdout + r.stderr);
}

test('使い方の誤り: 要求の形でない stdin では stdout に何も出さず、終了 code 2', async (t) => {
  const s = await setup(t);
  const PASTED = 'fixture-pasted-token-KKKKKKKK';
  const good = JSON.stringify(beginReq(s.gitea.url));
  for (const [args, input] of [
    [[], good + '\n'],
    [['--stdin-json'], undefined],
    [['--stdin-json'], ''],
    [['--stdin-json'], 'not json\n'],
    [['--stdin-json'], JSON.stringify({ url: s.gitea.url, token: PASTED }) + '\n'],
    [['--stdin-json'], JSON.stringify([beginReq(s.gitea.url)]) + '\n'],
    [['--stdin-json'], JSON.stringify({ op: 'other' }) + '\n'],
    [['--stdin-json'], good + '\n' + good + '\n'],
    [['--stdin-json', '--url', s.gitea.url], good + '\n'],
  ]) {
    const r = await s.raw(args, input);
    assert.equal(r.status, 2, `${JSON.stringify(args)} ${String(input).slice(0, 40)}: ${r.stdout}${r.stderr}`);
    assert.equal(r.stdout, '');
    assert.ok(!r.stderr.includes(PASTED));
  }
  assert.deepEqual(s.gitea.requests, [], 'Gitea へ何も送らない');
});

test('G-01・G-44・G-47・GP-01: begin は input（username・password・features）を返し、要求は版の確認だけ', async (t) => {
  const s = await setup(t);
  const r = await s.run(beginReq(s.gitea.url));
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.step.kind, 'input');
  assert.equal(r.stdout, JSON.stringify(r.step) + '\n', 'stdout は 1 行の JSON');
  const { fields } = r.step.screen;
  assert.deepEqual(fields.map((f) => [f.name, f.type, f.required]), [
    ['username', 'text', true],
    ['password', 'password', true],
    ['features', 'multiselect', true],
  ]);
  assert.deepEqual(fields[2].options.map((o) => o.value), ['repo_user', 'repo_org', 'release']);
  assert.deepEqual(Object.keys(r.step.context).sort(), ['base', 'v']);
  assert.deepEqual(r.step.context, { v: 1, base: s.gitea.url });
  assert.deepEqual(s.paths(), ['GET /api/v1/version']);
  // G-44
  assert.equal(fields.filter((f) => f.type === 'password').length, 1);
  for (const f of fields) assert.ok(!/token|otp/i.test(f.name));
  // G-47
  assert.ok(fields[2].options.find((o) => o.value === 'repo_user').label.includes('write:user'));
  // GP-01: callbackUrl が在っても同じ
  const withCb = await s.run(beginReq(s.gitea.url, { callbackUrl: 'http://127.0.0.1:9/callback/fixture' }));
  assert.deepEqual(withCb.step, r.step);
});

test('G-02・G-03・G-36・G-54: input・url の誤りは failed で、Gitea へ何も送らない', async (t) => {
  const s = await setup(t);
  const withInput = (input) => ({ ...beginReq(s.gitea.url), input });
  // G-02
  isFailed(await s.run(withInput({ url: s.gitea.url, token: 'fixture-pasted-token-MMMMMMMM' })), 'invalid_input');
  // G-03
  for (const url of ['ftp://127.0.0.1/x', `http://u:p@127.0.0.1:${s.gitea.port}`, `${s.gitea.url}?a=1`, `${s.gitea.url}#f`, 'not a url']) {
    isFailed(await s.run(beginReq(url)), 'invalid_url');
  }
  // G-36
  isFailed(await s.run(withInput({ url: 'ftp://127.0.0.1/x', token: 'fixture-pasted-token-MMMMMMMM' })), 'invalid_input');
  // G-54
  isFailed(await s.run(withInput({})), 'invalid_input');
  isFailed(await s.run(withInput({ url: s.gitea.url, extra: 'x' })), 'invalid_input');
  assert.deepEqual(s.gitea.requests, []);
});

test('G-07・G-08・G-09・G-35: 版の判定', async (t) => {
  const s = await setup(t);
  s.gitea.cfg.version = { status: 200, body: { version: '1.22.6' } };
  isFailed(await s.run(beginReq(s.gitea.url)), 'unsupported_version');
  s.gitea.cfg.version = { status: 200, body: { version: '28.0.0' } };
  assert.equal((await s.run(beginReq(s.gitea.url))).step.kind, 'input');
  s.gitea.cfg.version = { status: 404, raw: 'not found' };
  isFailed(await s.run(beginReq(s.gitea.url)), 'unsupported_version');
  s.gitea.cfg.version = { status: 200, body: { version: 'unknown' } };
  isFailed(await s.run(beginReq(s.gitea.url)), 'unsupported_version');
  // G-35: 接続できない
  isFailed(await s.run(beginReq(await closedUrl())), 'unsupported_version');
});

test('G-25・G-26・G-34・G-46: URL の正規化', async (t) => {
  const { normalizeInstanceUrl: n } = await import('../src/gitea/lib/registration.ts');
  // G-25
  assert.equal(n('https://git.example.test/'), 'https://git.example.test');
  assert.equal(n('https://git.example.test:443'), 'https://git.example.test');
  assert.equal(n('HTTPS://GIT.example.test'), 'https://git.example.test');
  // G-26
  assert.notEqual(n('http://git.example.test'), n('https://git.example.test'));
  assert.notEqual(n('https://git.example.test'), n('https://git.example.test/gitea'));
  // G-34
  assert.equal(n('http://git.example.test:80'), n('http://git.example.test'));
  assert.equal(n('https://git.example.test/gitea//'), n('https://git.example.test/gitea'));
  // G-46
  assert.notEqual(n('https://git.example.test:8443'), n('https://git.example.test'));
  // begin の context.base（合成の Gitea は http の loopback）
  const s = await setup(t);
  for (const url of [`${s.gitea.url}/`, `HTTP://127.0.0.1:${s.gitea.port}`]) {
    const r = await s.run(beginReq(url));
    assert.equal(r.step.kind, 'input', r.stdout);
    assert.equal(r.step.context.base, s.gitea.url);
  }
});

test('GP-14: loopback で無い http は insecure_transport で、要求を送らない', async (t) => {
  const s = await setup(t);
  isFailed(await s.run(beginReq('http://git.example.test')), 'insecure_transport');
  isFailed(await s.run(resumeReq({ v: 1, base: 'http://git.example.test' }, VALUES)), 'insecure_transport');
  assert.deepEqual(s.gitea.requests, []);
});

test('GP-02・GP-03・G-56・G-41・G-24・G-43: 基本の条件は completed', async (t) => {
  const s = await setup(t);
  const context = await s.ctx();
  const before = snapshot(s.work);
  const r = await s.run(resumeReq(context, VALUES));
  assert.deepEqual(snapshot(s.work), before, 'file を書かない（G-24）');
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.stdout, JSON.stringify(r.step) + '\n');
  // GP-02
  assert.deepEqual(r.step, {
    kind: 'completed',
    target: s.gitea.url,
    credentials: { version: 1, url: s.gitea.url, access_token: T, scopes: ['read:user', 'write:repository'], scopes_verified: true, login: USER },
  });
  // G-41
  for (const k of ['password', 'refresh_token', 'expires_at']) assert.ok(!(k in r.step.credentials));
  assert.ok(!Object.values(r.step.credentials).includes(PW));
  // GP-03
  assert.deepEqual(s.paths(), [`POST ${TOKENS_PATH}`, 'GET /api/v1/user']);
  const [post, get] = s.gitea.requests;
  assert.equal(post.headers.authorization, `Basic ${BASIC}`);
  assert.equal(Buffer.from(post.headers.authorization.slice('Basic '.length), 'base64').toString('utf8'), `${USER}:${PW}`);
  assert.equal(post.headers['content-type'], 'application/json');
  assert.equal(post.headers['x-gitea-otp'], undefined);
  const body = JSON.parse(post.body);
  assert.deepEqual(Object.keys(body).sort(), ['name', 'scopes']);
  assert.match(body.name, /^superbash-\d{8}T\d{6}Z-[0-9a-f]{8}$/);
  assert.ok(!s.gitea.requests.some((q) => q.path.startsWith('/login/oauth/')));
  // G-56
  assert.equal(get.headers.authorization, `token ${T}`);
  assert.ok(!fs.existsSync(s.gitRecord), 'git を呼ばない');
});

test('G-10・G-11・G-12・G-13・G-59・G-15: 選択値と scope', async (t) => {
  const s = await setup(t);
  for (const [features, scopes] of [
    [['release'], ['read:user', 'write:repository']],
    [['repo_user'], ['write:repository', 'write:user']],
    [['repo_org'], ['read:user', 'write:organization', 'write:repository']],
    [['repo_user', 'repo_org', 'release'], ['write:organization', 'write:repository', 'write:user']],
    [['repo_user', 'release'], ['write:repository', 'write:user']],
    [['repo_org', 'release'], ['read:user', 'write:organization', 'write:repository']],
    [['repo_user', 'repo_org'], ['write:organization', 'write:repository', 'write:user']],
  ]) {
    const r = await s.submit({ features });
    isCompleted(r);
    assert.deepEqual(s.scopesSent(), scopes, JSON.stringify(features));
    assert.deepEqual(r.step.credentials.scopes, scopes);
    // G-15
    const body = JSON.parse(s.posts()[0].body);
    assert.ok(body.scopes.length > 0);
    for (const w of ['all', 'public-only']) assert.ok(!body.scopes.includes(w));
    assert.ok(!('expires_at' in body));
  }
});

test('G-14・G-57: 選択値の誤りは invalid_scope_selection で、要求は 0', async (t) => {
  const s = await setup(t);
  for (const features of [[], ['admin'], 'release', ['release', 1], ['release', 'admin']]) {
    isFailed(await s.submit({ features }), 'invalid_scope_selection');
    assert.deepEqual(s.gitea.requests, [], JSON.stringify(features));
  }
});

test('GP-04: username・password・values の誤りは invalid_input で、要求は 0', async (t) => {
  const s = await setup(t);
  const f = ['release'];
  for (const values of [
    { password: PW, features: f },
    { username: '', password: PW, features: f },
    { username: 'a:b', password: PW, features: f },
    { username: 'a/b', password: PW, features: f },
    { username: 1, password: PW, features: f },
    { username: USER, features: f },
    { username: USER, password: '', features: f },
    { username: USER, password: PW, features: f, extra: 'x' },
  ]) {
    isFailed(await s.submitRaw(values), 'invalid_input');
    assert.deepEqual(s.gitea.requests, []);
  }
});

test('G-22・GP-11・GP-12: poll・callback の resume、context の誤りは invalid_input で、要求は 0', async (t) => {
  const s = await setup(t);
  const context = await s.ctx();
  // G-22
  isFailed(await s.run({ op: 'resume', context, start: START, event: { type: 'poll' } }), 'invalid_input');
  // GP-11
  isFailed(await s.run({ op: 'resume', context, start: START, event: { type: 'callback', params: { code: 'fixture-code', state: 'st-resume' } } }), 'invalid_input');
  // GP-12
  for (const c of [{ v: 1 }, { v: 2, base: s.gitea.url }, { v: 1, base: `${s.gitea.url}/` }]) {
    isFailed(await s.run(resumeReq(c, VALUES)), 'invalid_input');
  }
  assert.deepEqual(s.gitea.requests, []);
});

test('GP-05: username は path の 1 要素として percent-encoding する', async (t) => {
  const s = await setup(t);
  s.gitea.cfg.user = { status: 200, body: { login: 'a?b' } };
  const r = await s.submit({ username: 'a?b' });
  isCompleted(r);
  assert.deepEqual(s.paths(), ['POST /api/v1/users/a%3Fb/tokens', 'GET /api/v1/user']);
});

test('GP-06: 401 は authentication_failed で、他の取得方法へ fallback しない', async (t) => {
  const s = await setup(t);
  s.gitea.cfg.issue = () => ({ status: 401, body: { message: 'auth required' } });
  const context = await s.ctx();
  const before = snapshot(s.work);
  const r = await s.run(resumeReq(context, VALUES), { GITEA_TOKEN: 'fixture-env-token-NNNNNNNN', GH_TOKEN: 'fixture-env-token-NNNNNNNN' });
  isFailed(r, 'authentication_failed');
  assert.deepEqual(s.paths(), [`POST ${TOKENS_PATH}`]);
  assert.ok(!fs.existsSync(s.gitRecord), 'git を呼ばない');
  assert.deepEqual(snapshot(s.work), before, 'file を書かない（G-58）');
});

test('GP-07・G-39: 201・401 の他の status は issue_failed。redirect を追わない', async (t) => {
  const s = await setup(t);
  for (const status of [400, 403, 404, 500]) {
    s.gitea.cfg.issue = () => ({ status, body: { message: 'x' } });
    const context = await s.ctx();
    const before = snapshot(s.work);
    isFailed(await s.run(resumeReq(context, VALUES)), 'issue_failed');
    assert.deepEqual(s.paths(), [`POST ${TOKENS_PATH}`], String(status));
    assert.deepEqual(snapshot(s.work), before);
  }
  // G-39
  const other = await startGitea();
  t.after(() => other.close());
  s.gitea.cfg.issue = () => ({ status: 302, headers: { Location: `${other.url}${TOKENS_PATH}` }, body: {} });
  isFailed(await s.submit(), 'issue_failed');
  assert.deepEqual(s.paths(), [`POST ${TOKENS_PATH}`]);
  assert.deepEqual(other.requests, [], 'redirect の先へ送らない');
});

test('GP-08: 201 でも sha1 が使えない時は issue_failed で、GET /user を呼ばない', async (t) => {
  const s = await setup(t);
  const cases = [
    () => ({ status: 201, raw: 'not json' }),
    (b) => issued(b, { sha1: undefined }),
    (b) => issued(b, { sha1: '' }),
    (b) => issued(b, { sha1: 1 }),
    (b) => issued(b, { sha1: 'a b' }),
    (b) => issued(b, { sha1: 'a\tb' }),
    (b) => issued(b, { sha1: 'tok\u00e9n' }),
  ];
  for (const [i, issue] of cases.entries()) {
    s.gitea.cfg.issue = issue;
    const context = await s.ctx();
    const before = snapshot(s.work);
    isFailed(await s.run(resumeReq(context, VALUES)), 'issue_failed');
    assert.deepEqual(s.paths(), [`POST ${TOKENS_PATH}`], `case ${i}`);
    assert.deepEqual(snapshot(s.work), before);
  }
});

test('GP-09: 応答せずに接続を切られた時は issue_failed で、送り直さない', async (t) => {
  const s = await setup(t);
  s.gitea.cfg.issue = () => ({ drop: true });
  const context = await s.ctx();
  const before = snapshot(s.work);
  isFailed(await s.run(resumeReq(context, VALUES)), 'issue_failed');
  assert.deepEqual(s.paths(), [`POST ${TOKENS_PATH}`]);
  assert.deepEqual(snapshot(s.work), before);
});

test('G-48・G-49・G-50・G-51: 応答の scopes の照合', async (t) => {
  const s = await setup(t);
  const mismatch = async (scopes, values) => {
    s.gitea.cfg.issue = (b) => issued(b, { scopes });
    const context = await s.ctx();
    const before = snapshot(s.work);
    isFailed(await s.run(resumeReq(context, { ...VALUES, ...values })), 'scope_mismatch');
    assert.deepEqual(s.paths(), [`POST ${TOKENS_PATH}`], JSON.stringify(scopes));
    assert.deepEqual(snapshot(s.work), before);
  };
  // G-48
  for (const scopes of [undefined, null, 'read:user write:repository', ['read:user', 1]]) await mismatch(scopes);
  // G-50
  for (const scopes of [['read:user'], ['read:user', 'write:organization', 'write:repository'], ['all'], ['write:repository', 'write:user']]) await mismatch(scopes);
  // G-49
  s.gitea.cfg.issue = (b) => issued(b, { scopes: ['write:repository', 'read:user'] });
  let r = await s.submit();
  isCompleted(r);
  assert.equal(r.step.credentials.scopes_verified, true);
  assert.deepEqual(r.step.credentials.scopes, ['read:user', 'write:repository']);
  // G-51
  for (const scopes of [['write:repository', 'write:user'], ['read:user', 'write:repository', 'write:user']]) {
    s.gitea.cfg.issue = (b) => issued(b, { scopes });
    r = await s.submit({ features: ['repo_user'] });
    isCompleted(r);
    assert.equal(r.step.credentials.scopes_verified, true);
  }
});

test('G-21・G-33・GP-10: GET /user の検証', async (t) => {
  const s = await setup(t);
  for (const user of [
    { status: 401, body: { message: 'x' } },
    { status: 200, body: { login: 1 } },
    { status: 200, body: { login: 'bob' } },
  ]) {
    s.gitea.cfg.user = user;
    const context = await s.ctx();
    const before = snapshot(s.work);
    isFailed(await s.run(resumeReq(context, VALUES)), 'verification_failed');
    assert.deepEqual(s.paths(), [`POST ${TOKENS_PATH}`, 'GET /api/v1/user']);
    assert.deepEqual(snapshot(s.work), before);
  }
  s.gitea.cfg.user = { status: 200, body: { login: 'Alice' } };
  isCompleted(await s.submit());
});

test('GP-13: 登録のたびに Token の名前が違う', async (t) => {
  const s = await setup(t);
  const names = [];
  for (let i = 0; i < 2; i++) {
    isCompleted(await s.submit());
    names.push(JSON.parse(s.posts()[0].body).name);
  }
  assert.notEqual(names[0], names[1]);
});

test('否定条件: 配る物と source に OAuth の経路・client の設定の口が無い', async () => {
  const { REASONS: got } = await import('../src/gitea/lib/registration.ts');
  assert.deepEqual([...got], REASONS);
  const dir = path.dirname(H.mainOf('gitea'));
  const files = fs.readdirSync(dir).filter((f) => f.endsWith('.mjs'));
  assert.ok(files.length > 0);
  for (const f of files) {
    const text = fs.readFileSync(path.join(dir, f), 'utf8');
    for (const w of ['/login/oauth/', 'SUPERBASH_GITEA_OAUTH_CLIENTS_FILE', 'code_verifier']) assert.ok(!text.includes(w), `${f}: ${w}`);
  }
  assert.ok(!fs.existsSync(path.join(__dirname, '..', 'src', 'gitea', 'lib', 'client-config.ts')));
});

// 最後に置く（この file の全ての起動を見る）。
test('G-23: T は completed の access_token にだけ在り、PW と Basic の値はどこにも無い。reason は固定の語だけ', () => {
  assert.ok(seen.length > 50, String(seen.length));
  for (const r of seen) {
    const all = r.stdout + r.stderr;
    assert.ok(!all.includes(PW));
    assert.ok(!all.includes(BASIC));
    assert.ok(!r.stderr.includes(T));
    if (r.step && r.step.kind === 'completed') {
      assert.equal(r.step.credentials.access_token, T);
      assert.equal(r.stdout.split(T).length - 1, 1);
    } else {
      assert.ok(!r.stdout.includes(T));
    }
    if (r.step && r.step.kind === 'failed') {
      assert.deepEqual(Object.keys(r.step), ['kind', 'reason']);
      assert.ok(REASONS.includes(r.step.reason), r.stdout);
    }
  }
});
