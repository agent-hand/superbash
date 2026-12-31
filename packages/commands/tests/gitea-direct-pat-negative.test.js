'use strict';
// #102 Gitea 直接 PAT 登録の独立試験: 失敗・否定条件・非露出・host fallback。
// 仕様: docs/specs/gitea-credential-registration.md 第 4 版（commit ed94055）9.2。reason の語は 5.1・5.3・5.6 の文から取る。
// 黒箱: 登録コマンドを process として起こし、stdout の 1 行の JSON と、127.0.0.1 の合成の Gitea が受けた要求だけを見る。
// 値は全て合成。秘密らしい値の比較は ok(a === b) で行い、差分の表示に値を出さない。
// 仕様が決めていない点は判定しない: failed の終了 code、failed の kind・reason 以外の key、GP-09 の時間の長さ。
// G-58 は表の件（GP-06〜GP-09・G-21・G-48・G-50）に加え、5.3 の「file を書かない」に依り resume の失敗の全件で見る。

const assert = require('node:assert/strict');
const fs = require('node:fs');
const http = require('node:http');
const test = require('node:test');

const P = require('./helpers/gitea-direct-pat');

const { PAT } = P;
// G-23: 全ての run の stdout・stderr の非露出と、failed の reason が 5.6 の語である事。
const clean = (ctx, secrets = []) => P.assertNoSecretLeak(ctx, { reasons: P.REASONS_DRAFT, secrets });

const NON_LOOPBACK_HTTP = 'http://git.example.test';

async function setup(t, serverOpts, ctxOpts) {
  const server = await P.startGitea(serverOpts);
  t.after(() => server.close());
  const ctx = P.makeCtx(t, ctxOpts);
  return { server, ctx };
}

/** 201 の発行の応答。over で key を上書きし、omit の key を削る。 */
const issueWith = (over = {}, omit = []) => (record) => {
  const j = record.json !== null && typeof record.json === 'object' ? record.json : {};
  const body = { id: 1, name: j.name, sha1: PAT.token, token_last_eight: PAT.token.slice(-8), scopes: j.scopes, ...over };
  for (const k of omit) delete body[k];
  return { status: 201, body };
};

/** begin が failed(reason) で、合成の Gitea への要求の列が expected と同じ事。 */
async function failBegin(t, label, makeReq, reason, { serverOpts, expected = [] } = {}) {
  const { server, ctx } = await setup(t, serverOpts);
  const before = await ctx.snapshot();
  const run = await P.runRegister(ctx, makeReq(server));
  P.expectFailed(run, reason);
  assert.deepEqual(server.requests.map((r) => `${r.method} ${r.route}`), expected, `${label}: 合成の Gitea への要求が期待と違う`);
  await P.assertNoWrites(before, await ctx.snapshot(), label);
  clean(ctx);
  return { server, ctx, run };
}

/**
 * begin（成功）→ resume が failed(reason)。resume の間の POST・GET /user の回数、/login/oauth/ が 0、
 * completed で無い事、file の書込みが無い事（G-58）、非露出（G-23）を見る。
 * opts.request: (input の context, server) => resume の要求。既定は基本の条件。
 */
async function failResume(t, label, reason, opts = {}) {
  const { serverOpts, ctxOpts, request, posts = 0, users = 0, secrets = [] } = opts;
  const { server, ctx } = await setup(t, serverOpts, ctxOpts);
  const { step: input } = await P.toInput(ctx, server);
  const afterBegin = server.requests.length;
  const before = await ctx.snapshot();
  const req = request ? request(input.context, server) : P.resumeInputReq(P.basicValues(), input.context);
  const run = await P.runRegister(ctx, req);
  assert.ok(run.step === null || run.step.kind !== 'completed', `${label}: completed を返した`);
  P.expectFailed(run, reason);
  assert.equal(server.issueRequests().length, posts, `${label}: POST …/tokens の回数が ${posts} で無い`);
  assert.equal(server.requestsOf('GET', '/api/v1/user').length, users, `${label}: GET /api/v1/user の回数が ${users} で無い`);
  assert.equal(server.requests.length - afterBegin, posts + users, `${label}: resume の間に期待の外の要求がある`);
  assert.equal(server.oauthRequests().length, 0, `${label}: /login/oauth/ への要求がある`);
  await P.assertNoWrites(before, await ctx.snapshot(), `G-58 ${label}`);
  clean(ctx, secrets);
  return { server, ctx, run, input };
}

const withValues = (over) => (context) => P.resumeInputReq(P.basicValues(over), context);

// ---- begin の入力・URL（G-02・G-36・G-54・G-03・GP-14 の begin 側） ----

test('G-02: begin の input に token の key がある時 failed（invalid_input）。要求は 0', async (t) => {
  await failBegin(t, 'G-02', (s) => P.beginReq(s.url, { input: { url: s.url, token: 'syn-typed-token-0001' } }), 'invalid_input');
});

test('G-36: input に token の key があり url も不正な時 failed（invalid_input）。要求は 0', async (t) => {
  await failBegin(t, 'G-36', (s) => P.beginReq(s.url, { input: { url: 'ftp://127.0.0.1/x', token: 'syn-typed-token-0002' } }), 'invalid_input');
});

for (const [name, makeInput] of [
  ['url が無い', () => ({})],
  ['url の他に extra がある', (s) => ({ url: s.url, extra: 'x' })],
]) {
  test(`G-54: begin の input に ${name} 時 failed（invalid_input）。要求は 0`, async (t) => {
    await failBegin(t, `G-54 ${name}`, (s) => P.beginReq(s.url, { input: makeInput(s) }), 'invalid_input');
  });
}

for (const [name, makeUrl] of [
  ['ftp://', (s) => `ftp://127.0.0.1:${s.port}`],
  ['userinfo 付き', (s) => `http://synuser:synpart@127.0.0.1:${s.port}`],
  ['query 付き', (s) => `${s.url}/?q=1`],
  ['fragment 付き', (s) => `${s.url}/#frag`],
  ['URL で無い', () => 'not a url'],
]) {
  test(`G-03: url が ${name} の時 failed（invalid_url）。要求は 0`, async (t) => {
    await failBegin(t, `G-03 ${name}`, (s) => P.beginReq(makeUrl(s)), 'invalid_url');
  });
}

test('GP-14（begin）: url が loopback で無い http の時 failed（insecure_transport）。合成の Gitea への要求は 0', async (t) => {
  // 「どの host へも」のうち、この試験が観測できるのは合成の Gitea への要求だけ（.test は名前解決されない）。
  await failBegin(t, 'GP-14 begin', () => P.beginReq(NON_LOOPBACK_HTTP), 'insecure_transport');
});

// ---- 版（G-07・G-09・G-35） ----

for (const [id, name, serverOpts] of [
  ['G-07', '版が 1.22.6', { version: '1.22.6' }],
  ['G-09', '/api/v1/version が 404', { versionResponse: { status: 404, body: { message: 'not found' } } }],
  ['G-09', '/api/v1/version が 200 で版を読めない', { versionResponse: { status: 200, body: { version: 'not-a-version' } } }],
]) {
  test(`${id}: ${name} の時 failed（unsupported_version）。POST と GET /api/v1/user は 0`, async (t) => {
    await failBegin(t, `${id} ${name}`, (s) => P.beginReq(s.url), 'unsupported_version', {
      serverOpts,
      expected: ['GET /api/v1/version'],
    });
  });
}

test('G-35: /api/v1/version に接続できない時 failed（unsupported_version）', async (t) => {
  const closed = await P.startGitea();
  const url = closed.url;
  await closed.close(); // 閉じた port
  const ctx = P.makeCtx(t);
  const run = await P.runRegister(ctx, P.beginReq(url));
  P.expectFailed(run, 'unsupported_version');
  assert.equal(closed.requests.length, 0);
  clean(ctx);
});

// ---- resume の入力（G-14・G-57・GP-04・G-22・GP-11・GP-12・GP-14 の resume 側）。要求は 0 ----

for (const [id, name, features] of [
  ['G-14', '[]', []],
  ['G-14', '[admin]', ['admin']],
  ['G-14', '文字列', 'release'],
  ['G-57', '[release, 1]', ['release', 1]],
  ['G-57', '[release, admin]', ['release', 'admin']],
]) {
  test(`${id}: features が ${name} の時 failed（invalid_scope_selection）。要求は 0`, async (t) => {
    await failResume(t, `${id} ${name}`, 'invalid_scope_selection', { request: withValues({ features }) });
  });
}

for (const [name, over, secrets] of [
  ['username が無い', { username: undefined }, []],
  ['username が空', { username: '' }, [['basic(空)', P.basicOf('', PAT.password)]]],
  ['username が a:b', { username: 'a:b' }, [['basic(a:b)', P.basicOf('a:b', PAT.password)]]],
  ['username が a/b', { username: 'a/b' }, [['basic(a/b)', P.basicOf('a/b', PAT.password)]]],
  ['username が文字列で無い', { username: 123 }, []],
  ['password が無い', { password: undefined }, []],
  ['password が空', { password: '' }, []],
  ['values に extra がある', { extra: 'x' }, []],
]) {
  test(`GP-04: ${name} 時 failed（invalid_input）。要求は 0`, async (t) => {
    await failResume(t, `GP-04 ${name}`, 'invalid_input', { request: withValues(over), secrets });
  });
}

test('G-22: resume（event.type: poll）は failed（invalid_input）。要求は 0', async (t) => {
  await failResume(t, 'G-22', 'invalid_input', { request: (context) => P.resumePollReq(context) });
});

test('GP-11: resume（event.type: callback、code あり）は failed（invalid_input）。要求は 0', async (t) => {
  await failResume(t, 'GP-11', 'invalid_input', {
    request: (context) => P.resumeCallbackReq({ code: 'syn-authcode-gp11', state: 'syn-state-gp11' }, context),
  });
});

for (const [name, makeContext] of [
  ['base が無い', () => ({ v: 1 })],
  ['v が 2', (c) => ({ v: 2, base: c.base })],
  ['base が正規化の前の形（末尾に /）', (c) => ({ v: 1, base: `${c.base}/` })],
]) {
  test(`GP-12: resume（input）の context の ${name} 時 failed（invalid_input）。要求は 0`, async (t) => {
    await failResume(t, `GP-12 ${name}`, 'invalid_input', {
      request: (context) => P.resumeInputReq(P.basicValues(), makeContext(context)),
    });
  });
}

test('GP-14（resume）: context.base が loopback で無い http の時 failed（insecure_transport）。合成の Gitea への要求は 0', async (t) => {
  await failResume(t, 'GP-14 resume', 'insecure_transport', {
    request: () => P.resumeInputReq(P.basicValues(), { v: 1, base: NON_LOOPBACK_HTTP }),
  });
});

// ---- 発行の失敗（GP-06・GP-07・G-39・GP-08・GP-09）。POST は 1 回、GET /api/v1/user は 0 ----

test('GP-06: POST が 401、環境変数に token があり host の git credential が値を返せる時 failed（authentication_failed）。POST は 1 回、GET /api/v1/user と git credential を呼ばず、host の token を送らない', async (t) => {
  const { server, ctx } = await failResume(t, 'GP-06', 'authentication_failed', {
    serverOpts: { issue: { status: 401, body: { message: 'unauthorized' } } },
    ctxOpts: { gitDecoy: true, extraEnv: { GITEA_TOKEN: PAT.hostToken } },
    posts: 1,
  });
  for (const r of server.requests) {
    assert.ok(!String(r.authorization ?? '').includes(PAT.hostToken), 'GP-06: host の token を Gitea へ送った');
  }
  const basic = P.decodeBasic(server.issueRequests()[0].authorization);
  assert.ok(basic !== null, 'GP-06: POST の Authorization が Basic で無い');
  assert.equal(fs.existsSync(ctx.gitRecord), false, 'GP-06: git credential が呼ばれた');
});

for (const status of [400, 403, 404, 500]) {
  test(`GP-07: POST が ${status} の時 failed（issue_failed）。POST は 1 回`, async (t) => {
    await failResume(t, `GP-07 ${status}`, 'issue_failed', {
      serverOpts: { issue: { status, body: { message: 'synthetic failure' } } },
      posts: 1,
    });
  });
}

test('G-39: POST が 302（別の URL への redirect）の時 failed（issue_failed）。redirect の先へ要求を送らない', async (t) => {
  const hits = [];
  const other = http.createServer((req, res) => {
    hits.push(`${req.method} ${req.url}`);
    req.resume();
    res.writeHead(201, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ id: 2, name: 'x', sha1: PAT.token, scopes: ['read:user', 'write:repository'] }));
  });
  await new Promise((resolve) => other.listen(0, '127.0.0.1', resolve));
  t.after(() => {
    if (typeof other.closeAllConnections === 'function') other.closeAllConnections();
    return new Promise((resolve) => other.close(resolve));
  });
  const location = `http://127.0.0.1:${other.address().port}/api/v1/users/${PAT.username}/tokens`;
  await failResume(t, 'G-39', 'issue_failed', {
    serverOpts: { issue: { status: 302, body: '', headers: { Location: location } } },
    posts: 1,
  });
  assert.equal(hits.length, 0, 'G-39: redirect の先へ要求を送った');
});

const BAD_SPACE = 'syn-bad-sha1-7c1e space-part-93ab';
const BAD_TAB = 'syn-bad-sha1-2d4f\ttab-part-61ce';
const BAD_NON_ASCII = 'syn-bad-sha1-é8a0-non-ascii-55d1';
for (const [name, issue, secrets] of [
  ['本文が JSON で無い', { status: 201, body: 'this is not json' }, []],
  ['sha1 が無い', issueWith({}, ['sha1']), []],
  ['sha1 が空', issueWith({ sha1: '' }), []],
  ['sha1 が文字列で無い', issueWith({ sha1: 12345 }), []],
  ['sha1 が空白を含む', issueWith({ sha1: BAD_SPACE }), [['bad-sha1', BAD_SPACE]]],
  ['sha1 が制御文字（tab）を含む', issueWith({ sha1: BAD_TAB }), [['bad-sha1', BAD_TAB], ['bad-sha1(escaped)', BAD_TAB.replace('\t', '\\t')]]],
  ['sha1 が ASCII の外の字を含む', issueWith({ sha1: BAD_NON_ASCII }), [['bad-sha1', BAD_NON_ASCII]]],
]) {
  test(`GP-08: POST が 201 で ${name} 時 failed（issue_failed）。GET /api/v1/user を呼ばず completed を返さない`, async (t) => {
    await failResume(t, `GP-08 ${name}`, 'issue_failed', { serverOpts: { issue }, posts: 1, secrets });
  });
}

test('GP-09: 合成の Gitea が POST を受けた後、応答せずに接続を切る時 failed（issue_failed）。POST は 1 回（送り直さない）', async (t) => {
  await failResume(t, 'GP-09', 'issue_failed', { serverOpts: { issue: 'hangup' }, posts: 1 });
});

// ---- 応答の scopes（G-48・G-50）。GET /api/v1/user を呼ばない ----

for (const [name, issue] of [
  ['key が無い', issueWith({}, ['scopes'])],
  ['null', issueWith({ scopes: null })],
  ['文字列', issueWith({ scopes: 'read:user,write:repository' })],
  ['文字列で無い要素を含む配列', issueWith({ scopes: ['read:user', 'write:repository', 1] })],
]) {
  test(`G-48: 応答の scopes が ${name} の時 failed（scope_mismatch）。GET /api/v1/user を呼ばず completed を返さない`, async (t) => {
    await failResume(t, `G-48 ${name}`, 'scope_mismatch', { serverOpts: { issue }, posts: 1 });
  });
}

for (const scopes of [
  ['read:user'],
  ['read:user', 'write:organization', 'write:repository'],
  ['all'],
  ['write:repository', 'write:user'],
]) {
  test(`G-50: 基本の条件で応答の scopes が [${scopes.join(',')}] の時 failed（scope_mismatch）。GET /api/v1/user を呼ばない`, async (t) => {
    await failResume(t, `G-50 [${scopes.join(',')}]`, 'scope_mismatch', { serverOpts: { issue: issueWith({ scopes }) }, posts: 1 });
  });
}

// ---- 検証の失敗（G-21・G-33・GP-10 の failed 側）。POST 1 回、GET /api/v1/user 1 回 ----

for (const [id, name, serverOpts] of [
  ['G-21', 'GET /api/v1/user が 401', { user: { status: 401, body: { message: 'unauthorized' } } }],
  ['G-33', 'login が文字列で無い', { user: { status: 200, body: { login: 123 } } }],
  ['G-33', 'login の key が無い（5.3 の 8 からの派生）', { user: { status: 200, body: { id: 1 } } }],
  ['GP-10', 'login が bob', { login: 'bob' }],
]) {
  test(`${id}: 基本の条件で ${name} の時 failed（verification_failed）`, async (t) => {
    const { server } = await failResume(t, `${id} ${name}`, 'verification_failed', { serverOpts, posts: 1, users: 1 });
    const user = server.requestsOf('GET', '/api/v1/user');
    assert.ok(user[0].authorization === `token ${PAT.token}`, `${id}: GET /api/v1/user の Authorization が token <sha1> で無い`);
  });
}
