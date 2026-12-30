'use strict';
// #102 Gitea 個別の資格情報登録フロー（docs/specs/gitea-credential-registration.md）の否定系:
// 失敗・権限不足・対象不一致・非露出。条件 ID（9 章）を test 名の先頭に書く。
// 黒箱: 製品の内部 module は require しない。127.0.0.1 の合成の認可先と偽の HOME だけを使う。値は全て合成。
// 各 test の終りに G-23（非露出）の検査を行う。assert の message に token・verifier・secret の値を出さない。

const assert = require('node:assert/strict');
const fs = require('node:fs');
const net = require('node:net');
const test = require('node:test');

const H = require('./helpers/gitea-registration');

const { SYN } = H;
const EXCHANGE = '/login/oauth/access_token';
const USER_API = '/api/v1/user';
// 秘密でない合成の語（key の検査の試験で、token の key の値に使う）
const DUMMY_WORD = 'dummy-not-a-secret';

/** 合成の認可先と、その認可先の client の設定を持つ ctx を作る。server は test の終りに閉じる。 */
async function setup(t, { serverOpts, clientOver, ctxOpts } = {}) {
  const server = await H.startAuthServer(serverOpts);
  t.after(() => server.close());
  const ctx = H.makeCtx(t, { clients: [H.clientFor(server, clientOver ?? {})], ...ctxOpts });
  return { server, ctx };
}

const begin = (ctx, url, opts) => H.runRegister(ctx, H.beginReq(url, opts));

const noRequests = (server, label) => {
  assert.equal(server.requests.length, 0, `${label}: 認可先へ要求が送られた`);
};

/** 空いている 127.0.0.1 の port を 1 度 listen して閉じ、その port を返す（応答しない認可先の作成用）。 */
function freePort() {
  return new Promise((resolve, reject) => {
    const s = net.createServer();
    s.once('error', reject);
    s.listen(0, '127.0.0.1', () => {
      const { port } = s.address();
      s.close((err) => (err ? reject(err) : resolve(port)));
    });
  });
}

// ---- begin の入力の検査（5.1 の 1〜5。認可先へ何も送らない） ----

test('G-02: begin の input に token の key がある -> failed(invalid_input)、認可先へ何も送らない', async (t) => {
  const { server, ctx } = await setup(t);
  const run = await begin(ctx, server.url, { input: { url: server.url, token: DUMMY_WORD } });
  H.expectFailed(run, 'invalid_input');
  noRequests(server, 'G-02');
  H.assertTranscriptClean(ctx);
});

const INVALID_URLS = [
  ['ftp://', (s) => `ftp://127.0.0.1:${s.port}`],
  ['userinfo 付き', (s) => `http://user:pw@127.0.0.1:${s.port}`],
  ['query 付き', (s) => `${s.url}?x=1`],
  ['fragment 付き', (s) => `${s.url}#f`],
  ['URL で無い', () => 'not a url'],
];
for (const [label, makeUrl] of INVALID_URLS) {
  test(`G-03: url が ${label} -> failed(invalid_url)、認可先へ何も送らない`, async (t) => {
    const { server, ctx } = await setup(t);
    const run = await begin(ctx, makeUrl(server));
    H.expectFailed(run, 'invalid_url');
    noRequests(server, 'G-03');
    H.assertTranscriptClean(ctx);
  });
}

test('G-04・G-55: context.callbackUrl が無い -> failed(client_config_missing)、認可先へ何も送らない', async (t) => {
  const { server, ctx } = await setup(t);
  const run = await begin(ctx, server.url, {
    context: { registrationId: SYN.registrationId, state: SYN.stateBegin },
  });
  H.expectFailed(run, 'client_config_missing');
  noRequests(server, 'G-55（G-04）');
  H.assertTranscriptClean(ctx);
});

test('G-05・G-42: その URL の client の設定が無い -> failed(client_config_missing)、input を返さず、認可先へ何も送らない', async (t) => {
  const { server, ctx } = await setup(t, { ctxOpts: { clients: null } });
  const run = await begin(ctx, server.url);
  const step = H.expectFailed(run, 'client_config_missing');
  assert.notEqual(step.kind, 'input', 'G-05: input が返った');
  noRequests(server, 'G-42（G-05）');
  H.assertTranscriptClean(ctx);
});

test('G-06・G-55: 設定の redirect_uri が callbackUrl と 1 字違う -> failed(callback_mismatch)、認可先へ何も送らない', async (t) => {
  const { server, ctx } = await setup(t, { clientOver: { redirect_uri: `${SYN.callbackUrl}x` } });
  const run = await begin(ctx, server.url);
  H.expectFailed(run, 'callback_mismatch');
  noRequests(server, 'G-55（G-06）');
  H.assertTranscriptClean(ctx);
});

test('G-30・G-55: 設定に client_id が無い -> failed(client_config_missing)、input を返さず、認可先へ何も送らない', async (t) => {
  const { server, ctx } = await setup(t, { clientOver: { client_id: undefined } });
  const run = await begin(ctx, server.url);
  const step = H.expectFailed(run, 'client_config_missing');
  assert.notEqual(step.kind, 'input', 'G-30: input が返った');
  noRequests(server, 'G-55（G-30）');
  H.assertTranscriptClean(ctx);
});

// ---- 版の確認（5.1 の 6） ----

test('G-07: 認可先の版が 1.22.6 -> failed(unsupported_version)', async (t) => {
  const { server, ctx } = await setup(t, { serverOpts: { version: '1.22.6' } });
  const run = await begin(ctx, server.url);
  H.expectFailed(run, 'unsupported_version');
  H.assertTranscriptClean(ctx);
});

const UNREADABLE_VERSIONS = [
  ['404 で版を読める本文が無い', { status: 404, body: 'not found' }],
  ['200 で版の文字列を読めない', { status: 200, body: { version: 'unknown' } }],
];
for (const [label, versionResponse] of UNREADABLE_VERSIONS) {
  test(`G-09: /api/v1/version が ${label} -> failed(unsupported_version)`, async (t) => {
    const { server, ctx } = await setup(t, { serverOpts: { versionResponse } });
    const run = await begin(ctx, server.url);
    H.expectFailed(run, 'unsupported_version');
    H.assertTranscriptClean(ctx);
  });
}

test('G-35: 認可先が /api/v1/version に応答しない（接続できない）-> failed(unsupported_version)、input を返さない', async (t) => {
  const port = await freePort();
  const url = `http://127.0.0.1:${port}`;
  const ctx = H.makeCtx(t, { clients: [H.clientFor({ url }, { instance: url })] });
  const run = await begin(ctx, url);
  const step = H.expectFailed(run, 'unsupported_version');
  assert.notEqual(step.kind, 'input', 'G-35: input が返った');
  H.assertTranscriptClean(ctx);
});

// ---- scope の選択（5.3 の 1・2） ----

const BAD_SELECTIONS = [
  ['G-14', 'features が []', []],
  ['G-14', "features が ['admin']（未知の値）", ['admin']],
  ['G-14', "features が文字列 'release'", 'release'],
  ['G-57', "features が ['release', 1]（文字列で無い要素）", ['release', 1]],
  ['G-57', "features が ['release', 'admin']（未知の値との混在）", ['release', 'admin']],
];
for (const [id, label, features] of BAD_SELECTIONS) {
  test(`${id}: ${label} -> failed(invalid_scope_selection)、interaction を返さない`, async (t) => {
    const { server, ctx } = await setup(t);
    const { step: input } = await H.toInput(ctx, server);
    const run = await H.runRegister(ctx, H.resumeInputReq(features, input.context));
    const step = H.expectFailed(run, 'invalid_scope_selection');
    assert.notEqual(step.kind, 'interaction', `${id}: interaction が返った`);
    H.assertTranscriptClean(ctx);
  });
}

// ---- callback・交換・検証（5.4）。G-58: 各件の間に登録コマンドの file の書込みが無い ----

test('G-18・G-58: callback の params に error=access_denied -> failed(authorization_denied)、交換の要求 0 件、file の書込み無し', async (t) => {
  const { server, ctx } = await setup(t);
  const before = await ctx.snapshot();
  const { interaction } = await H.toInteraction(ctx, server, ['release']);
  const run = await H.runRegister(ctx, H.resumeCallbackReq({ error: 'access_denied' }, interaction.context));
  H.expectFailed(run, 'authorization_denied');
  assert.equal(server.requestsOf('POST', EXCHANGE).length, 0, 'G-18: 交換の要求が送られた');
  await H.assertNoWrites(before, await ctx.snapshot(), 'G-58（G-18）');
  H.assertTranscriptClean(ctx);
});

test('G-32: callback の params に error と code の両方 -> failed(authorization_denied)、交換の要求 0 件', async (t) => {
  const { server, ctx } = await setup(t);
  const { interaction } = await H.toInteraction(ctx, server, ['release']);
  const run = await H.runRegister(
    ctx,
    H.resumeCallbackReq({ error: 'access_denied', code: SYN.code }, interaction.context),
  );
  H.expectFailed(run, 'authorization_denied');
  assert.equal(server.requestsOf('POST', EXCHANGE).length, 0, 'G-32: 交換の要求が送られた');
  H.assertTranscriptClean(ctx);
});

test('G-19・G-58: callback の params に code も error も無い -> failed(callback_invalid)、file の書込み無し', async (t) => {
  const { server, ctx } = await setup(t);
  const before = await ctx.snapshot();
  const { interaction } = await H.toInteraction(ctx, server, ['release']);
  const run = await H.runRegister(ctx, H.resumeCallbackReq({}, interaction.context));
  H.expectFailed(run, 'callback_invalid');
  await H.assertNoWrites(before, await ctx.snapshot(), 'G-58（G-19）');
  H.assertTranscriptClean(ctx);
});

const BAD_EXCHANGES = [
  ['400 を返す', { status: 400, body: { error: 'invalid_grant' } }],
  ['access_token の無い 200 を返す', { status: 200, body: { token_type: 'bearer' } }],
];
for (const [label, token] of BAD_EXCHANGES) {
  test(`G-20・G-58: 交換が ${label} -> failed(exchange_failed)、file の書込み無し`, async (t) => {
    const { server, ctx } = await setup(t, { serverOpts: { token } });
    const before = await ctx.snapshot();
    const { interaction } = await H.toInteraction(ctx, server, ['release']);
    const run = await H.runRegister(ctx, H.resumeCallbackReq({ code: SYN.code }, interaction.context));
    H.expectFailed(run, 'exchange_failed');
    await H.assertNoWrites(before, await ctx.snapshot(), 'G-58（G-20）');
    H.assertTranscriptClean(ctx);
  });
}

test('G-39: 交換が別の URL への 302 を返す -> failed(exchange_failed)、redirect の先へ要求を送らない', async (t) => {
  const other = await H.startAuthServer();
  t.after(() => other.close());
  const token = {
    status: 302,
    headers: { Location: `${other.url}${EXCHANGE}` },
    body: {},
  };
  const { server, ctx } = await setup(t, { serverOpts: { token } });
  const { interaction } = await H.toInteraction(ctx, server, ['release']);
  const run = await H.runRegister(ctx, H.resumeCallbackReq({ code: SYN.code }, interaction.context));
  H.expectFailed(run, 'exchange_failed');
  assert.equal(other.requests.length, 0, 'G-39: redirect の先へ要求が送られた');
  H.assertTranscriptClean(ctx);
});

test('G-21・G-58: 交換は成功し GET /api/v1/user が 401 -> failed(verification_failed)、completed を返さない、file の書込み無し', async (t) => {
  const user = { status: 401, body: { message: 'unauthorized' } };
  const { server, ctx } = await setup(t, { serverOpts: { user } });
  const before = await ctx.snapshot();
  const { interaction } = await H.toInteraction(ctx, server, ['release']);
  const run = await H.runRegister(ctx, H.resumeCallbackReq({ code: SYN.code }, interaction.context));
  const step = H.expectFailed(run, 'verification_failed');
  assert.notEqual(step.kind, 'completed', 'G-21: completed が返った');
  await H.assertNoWrites(before, await ctx.snapshot(), 'G-58（G-21）');
  H.assertTranscriptClean(ctx);
});

test('G-33: 交換は成功し GET /api/v1/user が 200 で login が文字列で無い -> failed(verification_failed)、completed を返さない', async (t) => {
  const user = { status: 200, body: { login: 123 } };
  const { server, ctx } = await setup(t, { serverOpts: { user } });
  const { interaction } = await H.toInteraction(ctx, server, ['release']);
  const run = await H.runRegister(ctx, H.resumeCallbackReq({ code: SYN.code }, interaction.context));
  const step = H.expectFailed(run, 'verification_failed');
  assert.notEqual(step.kind, 'completed', 'G-33: completed が返った');
  H.assertTranscriptClean(ctx);
});

test('G-22: resume（event.type: poll）-> failed(invalid_input)', async (t) => {
  const { server, ctx } = await setup(t);
  const { interaction } = await H.toInteraction(ctx, server, ['release']);
  const run = await H.runRegister(ctx, H.resumePollReq(interaction.context));
  H.expectFailed(run, 'invalid_input');
  H.assertTranscriptClean(ctx);
});

// ---- 交換の応答の scope の照合（5.4 の 3）。要求は `read:user write:repository` ----

const MISMATCHED_SCOPES = [
  ['不足（read:user だけ）', 'read:user'],
  ['要求の外の権限を含む（write:organization が多い）', 'read:user write:organization write:repository'],
  ['all', 'all'],
  ['要求と違う（write:repository write:user）', 'write:repository write:user'],
];
for (const [label, scope] of MISMATCHED_SCOPES) {
  test(`G-50・G-58: 交換の応答の scope が ${label} -> failed(scope_mismatch)、GET /api/v1/user 0 件、completed を返さない、file の書込み無し`, async (t) => {
    const { server, ctx } = await setup(t);
    const before = await ctx.snapshot();
    const { interaction } = await H.toInteraction(ctx, server, ['release']);
    server.set({
      token: { status: 200, body: { access_token: SYN.accessToken, token_type: 'bearer', scope } },
    });
    const run = await H.runRegister(ctx, H.resumeCallbackReq({ code: SYN.code }, interaction.context));
    const step = H.expectFailed(run, 'scope_mismatch');
    assert.notEqual(step.kind, 'completed', 'G-50: completed が返った');
    assert.equal(server.requestsOf('GET', USER_API).length, 0, 'G-50: GET /api/v1/user が呼ばれた');
    await H.assertNoWrites(before, await ctx.snapshot(), 'G-58（G-50）');
    H.assertTranscriptClean(ctx);
  });
}

// ---- 設定が途中で消える・変わる（5.3 の 4、5.4 の 2） ----

test('G-27: begin の後に client の設定を消し resume（input）-> failed(client_config_missing)、interaction を返さない', async (t) => {
  const { server, ctx } = await setup(t);
  const { step: input } = await H.toInput(ctx, server);
  ctx.setClients(null);
  const run = await H.runRegister(ctx, H.resumeInputReq(['release'], input.context));
  const step = H.expectFailed(run, 'client_config_missing');
  assert.notEqual(step.kind, 'interaction', 'G-27: interaction が返った');
  H.assertTranscriptClean(ctx);
});

test('G-31: resume（input）で設定の redirect_uri が start.callbackUrl と 1 字違う -> failed(callback_mismatch)、interaction を返さない', async (t) => {
  const { server, ctx } = await setup(t);
  const { step: input } = await H.toInput(ctx, server);
  ctx.setClients([H.clientFor(server, { redirect_uri: `${SYN.callbackUrl}x` })]);
  const run = await H.runRegister(ctx, H.resumeInputReq(['release'], input.context));
  const step = H.expectFailed(run, 'callback_mismatch');
  assert.notEqual(step.kind, 'interaction', 'G-31: interaction が返った');
  H.assertTranscriptClean(ctx);
});

test('G-53: interaction の後に client の設定を消し resume（callback、code あり）-> failed(client_config_missing)、交換の要求 0 件', async (t) => {
  const { server, ctx } = await setup(t);
  const { interaction } = await H.toInteraction(ctx, server, ['release']);
  ctx.setClients(null);
  const run = await H.runRegister(ctx, H.resumeCallbackReq({ code: SYN.code }, interaction.context));
  H.expectFailed(run, 'client_config_missing');
  assert.equal(server.requestsOf('POST', EXCHANGE).length, 0, 'G-53: 交換の要求が送られた');
  H.assertTranscriptClean(ctx);
});

// ---- key の検査が先（5.1 の 1・2） ----

test('G-36: input が {url:ftp://x, token} -> failed(invalid_input)（先に key の検査）、認可先へ何も送らない', async (t) => {
  const { server, ctx } = await setup(t);
  const run = await begin(ctx, server.url, { input: { url: 'ftp://x', token: DUMMY_WORD } });
  H.expectFailed(run, 'invalid_input');
  noRequests(server, 'G-36（invalid_input）');
  H.assertTranscriptClean(ctx);
});

test('G-36: url が不正で client の設定も無い -> failed(invalid_url)、認可先へ何も送らない', async (t) => {
  const { server, ctx } = await setup(t, { ctxOpts: { clients: null } });
  const run = await begin(ctx, server.url, { input: { url: 'ftp://x' } });
  H.expectFailed(run, 'invalid_url');
  noRequests(server, 'G-36（invalid_url）');
  H.assertTranscriptClean(ctx);
});

const BAD_KEYS = [
  ['url の key が無い（input が {}）', () => ({})],
  ['url の他に extra の key がある', (s) => ({ url: s.url, extra: 'x' })],
];
for (const [label, makeInput] of BAD_KEYS) {
  test(`G-54: begin の input が ${label} -> failed(invalid_input)、認可先へ何も送らない`, async (t) => {
    const { server, ctx } = await setup(t);
    const run = await begin(ctx, server.url, { input: makeInput(server) });
    H.expectFailed(run, 'invalid_input');
    noRequests(server, 'G-54');
    H.assertTranscriptClean(ctx);
  });
}

// ---- host の資格情報へ fallback しない（5.5） ----

test('G-45: client の設定が無く、環境変数に token・host の git credential が値を返せる -> failed(client_config_missing)、git credential を呼ばない', async (t) => {
  const server = await H.startAuthServer();
  t.after(() => server.close());
  const ctx = H.makeCtx(t, {
    clients: null,
    gitDecoy: true,
    extraEnv: { GITEA_TOKEN: SYN.hostToken },
  });
  const run = await begin(ctx, server.url);
  const step = H.expectFailed(run, 'client_config_missing');
  assert.notEqual(step.kind, 'completed', 'G-45: completed が返った');
  assert.equal(fs.existsSync(ctx.gitRecord), false, 'G-45: git credential が呼ばれた');
  assert.ok(!run.stdout.includes(SYN.hostToken), 'G-45: stdout に host の token が出た');
  assert.ok(!run.stderr.includes(SYN.hostToken), 'G-45: stderr に host の token が出た');
  H.assertTranscriptClean(ctx);
});

// ---- 登録コマンドの file の書込み（成功の流れ。G-17 の条件） ----

test('G-24: G-17 の流れ（begin → input → callback → completed）の間、登録コマンドの file の書込み無し', async (t) => {
  const { server, ctx } = await setup(t);
  const before = await ctx.snapshot();
  const { interaction } = await H.toInteraction(ctx, server, ['release']);
  const run = await H.runRegister(ctx, H.resumeCallbackReq({ code: SYN.code }, interaction.context));
  H.expectStep(run, 'completed');
  await H.assertNoWrites(before, await ctx.snapshot(), 'G-24');
  H.assertTranscriptClean(ctx);
});
