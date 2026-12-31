'use strict';
// #102 Gitea 直接 PAT 登録の独立試験: 共通基本条件（方式・既存の公開 I/F・共通責務・合成の基本条件）。
// 仕様: docs/specs/gitea-credential-registration.md 第 4 版 9.1 の「基本の条件」。
// 黒箱: 登録コマンドを process として起こし、stdout の 1 行の JSON と、127.0.0.1 の合成の Gitea が受けた要求だけを見る。
// scope の組の値・Token の名前の形・reason の語彙など 9.2 の個別の期待値は、この file では固定しない（別 file）。
// 値は全て合成。秘密らしい値の比較は ok(a === b) で行い、差分の表示に値を出さない。

const assert = require('node:assert/strict');
const fs = require('node:fs');
const test = require('node:test');

const P = require('./helpers/gitea-direct-pat');

const { PAT } = P;
const same = (actual, expected, message) => assert.ok(actual === expected, message);

async function setup(t, serverOpts) {
  const server = await P.startGitea(serverOpts);
  t.after(() => server.close());
  const ctx = P.makeCtx(t);
  return { server, ctx };
}

test('基本-1（G-01 の方式の部分）: begin は input を返し、context の key は v と base だけ。合成の Gitea への要求は GET /api/v1/version の 1 件だけ', async (t) => {
  const { server, ctx } = await setup(t);
  const { step } = await P.toInput(ctx, server);
  assert.equal(step.kind, 'input');
  assert.deepEqual(Object.keys(step.context ?? {}).sort(), ['base', 'v']);
  assert.equal(step.context.base, server.url);
  assert.equal(server.requests.length, 1, '合成の Gitea への要求が 1 件で無い');
  assert.equal(server.requests[0].method, 'GET');
  assert.equal(server.requests[0].route, '/api/v1/version');
  assert.equal(server.requests[0].authorization, null, 'begin が認証の header を送った');
  const names = (step.screen?.fields ?? []).map((f) => f.name);
  for (const n of ['username', 'password', 'features']) assert.ok(names.includes(n), `input の欄に ${n} が無い`);
  assert.equal(server.oauthRequests().length, 0, '/login/oauth/ への要求がある');
  P.assertNoSecretLeak(ctx);
});

test('基本-2（GP-02・G-43 の方式の部分）: begin と resume（input）を別々の process で起こし、completed を返す。access_token は発行の応答の sha1、login は alice、target と credentials.url は正規化した URL。file の書込み無し', async (t) => {
  const { server, ctx } = await setup(t);
  const before = await ctx.snapshot();
  const { run } = await P.runBasic(ctx, server);
  const completed = P.expectStep(run, 'completed');
  assert.equal(completed.target, server.url);
  const c = completed.credentials;
  assert.ok(c && typeof c === 'object' && !Array.isArray(c), 'credentials が object で無い');
  assert.equal(c.version, 1);
  assert.equal(c.url, server.url);
  same(c.access_token, PAT.token, 'credentials.access_token が発行の応答の sha1 と違う');
  assert.equal(c.login, PAT.username);
  assert.ok(Array.isArray(c.scopes), 'credentials.scopes が配列で無い');
  assert.equal(typeof c.scopes_verified, 'boolean');
  for (const key of ['password', 'refresh_token']) assert.ok(!(key in c), `credentials に ${key} の key がある`);
  assert.ok(!Object.values(c).some((v) => v === PAT.password), 'credentials に password と同じ値がある');
  await P.assertNoWrites(before, await ctx.snapshot(), '基本-2');
  P.assertNoSecretLeak(ctx);
});

test('基本-3（GP-03・G-56 の方式の部分）: 合成の Gitea が受ける要求は、順に POST /api/v1/users/alice/tokens が 1 回（Basic、JSON）、GET /api/v1/user が 1 回（token）。/login/oauth/ は 0 件', async (t) => {
  const { server, ctx } = await setup(t);
  const { run } = await P.runBasic(ctx, server);
  P.expectStep(run, 'completed');
  const seq = server.requests.map((r) => `${r.method} ${r.route}`);
  assert.deepEqual(seq, ['GET /api/v1/version', 'POST /api/v1/users/alice/tokens', 'GET /api/v1/user']);
  const post = server.issueRequests();
  assert.equal(post.length, 1, 'POST …/tokens が 1 回で無い');
  const basic = P.decodeBasic(post[0].authorization);
  assert.ok(basic !== null, 'POST の Authorization が Basic で無い');
  same(basic.username, PAT.username, 'Basic の username が違う');
  same(basic.password, PAT.password, 'Basic の password が違う');
  assert.ok(String(post[0].contentType).toLowerCase().startsWith('application/json'), 'POST の Content-Type が application/json で無い');
  assert.ok(post[0].json !== null && typeof post[0].json === 'object' && !Array.isArray(post[0].json), 'POST の body が JSON の object で無い');
  assert.ok(Array.isArray(post[0].json.scopes) && post[0].json.scopes.length > 0, 'POST の body の scopes が空で無い配列で無い');
  assert.ok(!post[0].bodyText.includes(PAT.password), 'POST の body に password がある');
  const user = server.requestsOf('GET', '/api/v1/user');
  assert.equal(user.length, 1, 'GET /api/v1/user が 1 回で無い');
  same(user[0].authorization, `token ${PAT.token}`, 'GET /api/v1/user の Authorization が token <sha1> で無い');
  assert.equal(server.oauthRequests().length, 0, '/login/oauth/ への要求がある');
  P.assertNoSecretLeak(ctx);
});

test('基本-4（GP-06 の fallback の部分）: 環境変数に token があり host の git credential が値を返せても、host の token を Gitea へ送らず、git credential を呼ばない', async (t) => {
  const server = await P.startGitea();
  t.after(() => server.close());
  const ctx = P.makeCtx(t, { gitDecoy: true, extraEnv: { GITEA_TOKEN: PAT.hostToken } });
  const { run } = await P.runBasic(ctx, server);
  P.expectStep(run, 'completed');
  for (const r of server.requests) {
    assert.ok(!String(r.authorization ?? '').includes(PAT.hostToken), 'host の token を Gitea へ送った');
  }
  assert.equal(fs.existsSync(ctx.gitRecord), false, 'git credential が呼ばれた');
  assert.equal(server.oauthRequests().length, 0, '/login/oauth/ への要求がある');
  P.assertNoSecretLeak(ctx);
});
