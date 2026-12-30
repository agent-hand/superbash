'use strict';
// gitea credential register（Gitea 個別の登録フロー）の独立試験: 正常系。
// 仕様: docs/specs/gitea-credential-registration.md の 4〜6 章・8 章・9 章（試験条件 G-xx）。
// 黒箱: 登録コマンドを process として起こし、stdout の 1 行の JSON の step と、127.0.0.1 の合成の認可先が受けた要求だけを見る。
// 値は全て合成。実際の Gitea・実 token は使わない。assert の message に token・verifier・secret の値は出さない
// （秘密らしい値の比較は assert.ok(a === b, '…') で行い、既定の差分の表示に値が出ないようにする）。

const assert = require('node:assert/strict');
const test = require('node:test');

const H = require('./helpers/gitea-registration');

const { SYN } = H;

// 仕様 5.2 の scope（選択値の和集合 + read:user。write:user があれば read:user は付けない。並びは名前の昇順）。
const SCOPE_RELEASE = 'read:user write:repository';
const SCOPE_USER = 'write:repository write:user';
const SCOPE_ORG = 'read:user write:organization write:repository';
const SCOPE_ALL3 = 'write:organization write:repository write:user';

/** 仕様 6.2 の表にある key だけ。 */
const CREDENTIAL_KEYS = ['version', 'url', 'access_token', 'refresh_token', 'expires_at', 'scopes', 'scopes_verified', 'login'];
const REQUIRED_CREDENTIAL_KEYS = ['version', 'url', 'access_token', 'scopes', 'scopes_verified', 'login'];

/** 値の一致を、失敗時に値を表示せずに確かめる。 */
const same = (actual, expected, message) => assert.ok(actual === expected, message);
const hasNo = (text, needle, message) => assert.ok(typeof needle === 'string' && needle.length > 0 && !text.includes(needle), message);

/** 合成の認可先 + ctx（client の設定 1 件を入れる）。server は test の終りに閉じる。 */
async function setup(t, { serverOpts, clientOver } = {}) {
  const server = await H.startAuthServer(serverOpts);
  t.after(() => server.close());
  const ctx = H.makeCtx(t, {});
  ctx.setClients([H.clientFor(server, clientOver)]);
  return { server, ctx };
}

/** callback まで通す（code は合成の SYN.code）。 */
const complete = (ctx, server, features, more = {}) =>
  H.toCompleted(ctx, server, features, { params: { code: SYN.code }, ...more });

/** 交換の要求（POST /login/oauth/access_token）。 */
function exchangeOf(server) {
  const reqs = server.requestsOf('POST', '/login/oauth/access_token');
  assert.ok(reqs.length >= 1, '交換の要求が認可先に届いていない');
  return reqs[0];
}

/** 検証の要求（GET /api/v1/user）。 */
function verifyOf(server) {
  const reqs = server.requestsOf('GET', '/api/v1/user');
  assert.ok(reqs.length >= 1, '検証の要求が認可先に届いていない');
  return reqs[0];
}

/** G-17 の completed の共通の検査。expectedScope は認可 URL に要求した scope（空白区切り）。 */
function assertCompletedG17(server, interaction, completed, expectedScope) {
  const auth = H.authUrlOf(interaction);
  same(auth.scope, expectedScope, '認可 URL の scope が仕様の値と違う');
  assert.equal(completed.kind, 'completed');
  assert.equal(completed.target, server.url);
  const c = completed.credentials;
  assert.ok(c && typeof c === 'object' && !Array.isArray(c), 'credentials が object で無い');
  assert.equal(c.version, 1);
  assert.equal(c.url, completed.target, 'credentials.url が target と違う');
  same(c.access_token, SYN.accessToken, 'credentials.access_token が交換で得た値と違う');
  assert.deepEqual(c.scopes, expectedScope.split(' '));
  assert.deepEqual(c.scopes, auth.scope.split(' '), 'scopes が認可 URL の要求と違う');
  assert.equal(typeof c.scopes_verified, 'boolean');
  assert.equal(c.login, SYN.login);
  for (const key of REQUIRED_CREDENTIAL_KEYS) assert.ok(key in c, `credentials に ${key} が無い`);
  assert.deepEqual(Object.keys(c).filter((k) => !CREDENTIAL_KEYS.includes(k)), [], 'credentials に 6.2 の表に無い key がある');

  // 交換の要求: code_verifier は認可 URL の code_challenge に対応し、redirect_uri は認可 URL と同じ文字列。
  const ex = exchangeOf(server);
  assert.equal(typeof ex.form.code_verifier, 'string');
  assert.ok(ex.form.code_verifier.length > 0, 'code_verifier が空');
  same(H.challengeOf(ex.form.code_verifier), auth.params.get('code_challenge'), 'code_verifier が認可 URL の code_challenge に対応しない');
  same(ex.form.redirect_uri, auth.params.get('redirect_uri'), '交換の redirect_uri が認可 URL と違う');
  return { auth, credentials: c, exchange: ex };
}

// ---- begin → input（G-01・G-08・G-44・G-47） ----

test('G-01: begin は input を返す。欄は features（multiselect・必須・候補 repo_user/repo_org/release の 3 つ）で、認可先への要求は GET /api/v1/version の 1 件だけ', async (t) => {
  const { server, ctx } = await setup(t);
  const { step } = await H.toInput(ctx, server);
  assert.equal(step.kind, 'input');
  assert.equal(server.requests.length, 1, '認可先への要求が 1 件で無い');
  assert.equal(server.requests[0].method, 'GET');
  assert.equal(server.requests[0].route, '/api/v1/version');
  const fields = step.screen.fields;
  assert.equal(fields.length, 1);
  assert.equal(fields[0].name, 'features');
  assert.equal(fields[0].type, 'multiselect');
  assert.equal(fields[0].required, true);
  // 条件は「候補 3 つ」で、並びは仕様が決めていないので集合で比べる。
  assert.deepEqual(fields[0].options.map((o) => o.value).sort(), ['release', 'repo_org', 'repo_user']);
  H.assertTranscriptClean(ctx);
});

test('G-08: 認可先の版が 28.0.0 の時は input を返す（1.27.3 より新しいと判定する）', async (t) => {
  const { server, ctx } = await setup(t, { serverOpts: { version: '28.0.0' } });
  const { step } = await H.toInput(ctx, server);
  assert.equal(step.kind, 'input');
  H.assertTranscriptClean(ctx);
});

test('G-44: input の context の key は v と base だけ（base は正規化した URL）。画面に Token・password の入力欄が無い', async (t) => {
  const { server, ctx } = await setup(t);
  const { step } = await H.toInput(ctx, server);
  assert.deepEqual(Object.keys(step.context).sort(), ['base', 'v']);
  assert.equal(step.context.base, server.url);
  const fields = step.screen.fields;
  assert.ok(fields.length > 0);
  assert.deepEqual(fields.filter((f) => f.type === 'password'), [], 'password 型の欄がある');
  assert.deepEqual(fields.filter((f) => f.name === 'token' || f.name === 'password'), [], 'token・password の名前の欄がある');
  H.assertTranscriptClean(ctx);
});

test('G-47: input の repo_user の label に write:user の語がある', async (t) => {
  const { server, ctx } = await setup(t);
  const { step } = await H.toInput(ctx, server);
  const option = step.screen.fields.find((f) => f.name === 'features').options.find((o) => o.value === 'repo_user');
  assert.ok(option, 'repo_user の候補が無い');
  assert.ok(String(option.label).includes('write:user'), 'repo_user の label に write:user の語が無い');
  H.assertTranscriptClean(ctx);
});

// ---- resume(input) → interaction（G-10〜G-13・G-15・G-16・G-37・G-59） ----

test('G-10: features=[release] は interaction（wait は callback）。scope は 「read:user write:repository」、state は start.state、code_challenge_method は S256、redirect_uri は設定の値', async (t) => {
  const { server, ctx } = await setup(t);
  const { interaction } = await H.toInteraction(ctx, server, ['release']);
  assert.equal(interaction.kind, 'interaction');
  assert.equal(interaction.wait.type, 'callback');
  const auth = H.authUrlOf(interaction);
  assert.equal(auth.scope, SCOPE_RELEASE);
  assert.equal(auth.params.get('state'), SYN.stateResume);
  assert.equal(auth.params.get('code_challenge_method'), 'S256');
  assert.ok((auth.params.get('code_challenge') || '').length > 0, 'code_challenge が無い');
  assert.equal(auth.params.get('redirect_uri'), H.clientFor(server).redirect_uri);
  H.assertTranscriptClean(ctx);
});

test('G-11: features=[repo_user] の scope は 「write:repository write:user」（read:user を付けない）', async (t) => {
  const { server, ctx } = await setup(t);
  const { interaction } = await H.toInteraction(ctx, server, ['repo_user']);
  assert.equal(H.authUrlOf(interaction).scope, SCOPE_USER);
  H.assertTranscriptClean(ctx);
});

test('G-12: features=[repo_org] の scope は 「read:user write:organization write:repository」', async (t) => {
  const { server, ctx } = await setup(t);
  const { interaction } = await H.toInteraction(ctx, server, ['repo_org']);
  assert.equal(H.authUrlOf(interaction).scope, SCOPE_ORG);
  H.assertTranscriptClean(ctx);
});

test('G-13: features=[repo_user, repo_org, release] の scope は 「write:organization write:repository write:user」', async (t) => {
  const { server, ctx } = await setup(t);
  const { interaction } = await H.toInteraction(ctx, server, ['repo_user', 'repo_org', 'release']);
  assert.equal(H.authUrlOf(interaction).scope, SCOPE_ALL3);
  H.assertTranscriptClean(ctx);
});

test('G-59: features の組（[repo_user,release]・[repo_org,release]・[repo_user,repo_org]）の scope は順に仕様の値', async (t) => {
  const { server, ctx } = await setup(t);
  const cases = [
    [['repo_user', 'release'], SCOPE_USER],
    [['repo_org', 'release'], SCOPE_ORG],
    [['repo_user', 'repo_org'], SCOPE_ALL3],
  ];
  for (const [features, scope] of cases) {
    const { interaction } = await H.toInteraction(ctx, server, features);
    assert.equal(H.authUrlOf(interaction).scope, scope, `features=${features.join(',')} の scope が違う`);
  }
  H.assertTranscriptClean(ctx);
});

test('G-15: G-10〜G-13 の全ての url で scope は空で無く、all・public-only・openid を含まず、url は <base>/login/oauth/authorize で始まる', async (t) => {
  const { server, ctx } = await setup(t);
  const sets = [['release'], ['repo_user'], ['repo_org'], ['repo_user', 'repo_org', 'release']];
  for (const features of sets) {
    const { interaction } = await H.toInteraction(ctx, server, features);
    const auth = H.authUrlOf(interaction);
    const label = `features=${features.join(',')}`;
    assert.ok(auth.scope.length > 0, `${label}: scope が空`);
    const words = auth.scope.split(' ').filter((w) => w.length > 0);
    assert.ok(words.length > 0, `${label}: scope の要素が無い`);
    for (const banned of ['all', 'public-only', 'openid']) {
      assert.ok(!words.includes(banned), `${label}: scope に ${banned} がある`);
    }
    assert.ok(interaction.url.startsWith(`${server.url}/login/oauth/authorize`), `${label}: url が <base>/login/oauth/authorize で始まらない`);
  }
  H.assertTranscriptClean(ctx);
});

test('G-16: 認可 URL の state は resume の start.state で、begin の state では無い', async (t) => {
  const { server, ctx } = await setup(t);
  assert.notEqual(SYN.stateBegin, SYN.stateResume, '合成の state が 2 つとも同じ（試験の前提の誤り）');
  const { interaction } = await H.toInteraction(ctx, server, ['release']);
  const state = H.authUrlOf(interaction).params.get('state');
  assert.equal(state, SYN.stateResume);
  assert.notEqual(state, SYN.stateBegin, '認可 URL の state が begin の state');
  H.assertTranscriptClean(ctx);
});

test('G-37: 認可 URL の query を除いた部分は <base>/login/oauth/authorize、client_id は c1、response_type は code', async (t) => {
  const { server, ctx } = await setup(t);
  const { interaction } = await H.toInteraction(ctx, server, ['release']);
  const auth = H.authUrlOf(interaction);
  assert.equal(auth.base, `${server.url}/login/oauth/authorize`);
  assert.equal(auth.params.get('client_id'), 'c1');
  assert.equal(auth.params.get('response_type'), 'code');
  H.assertTranscriptClean(ctx);
});

// ---- resume(callback) → completed（G-17・G-28・G-29・G-38・G-40・G-41・G-48・G-49・G-51・G-52・G-56） ----

test('G-17: callback（code あり）で completed。target は正規化した URL、credentials は 6.2 の型で scopes は G-10 の要求と同じ。交換の code_verifier は認可 URL の code_challenge に対応し、redirect_uri は認可 URL と同じ', async (t) => {
  const { server, ctx } = await setup(t);
  const { interaction, completed } = await complete(ctx, server, ['release']);
  assertCompletedG17(server, interaction, completed, SCOPE_RELEASE);
  H.assertTranscriptClean(ctx);
});

test('G-38: 交換の要求は POST /login/oauth/access_token で、grant_type は authorization_code、code は callback の値、client_id は c1', async (t) => {
  const { server, ctx } = await setup(t);
  await complete(ctx, server, ['release']);
  const ex = exchangeOf(server);
  assert.equal(ex.method, 'POST');
  assert.equal(ex.route, '/login/oauth/access_token');
  assert.equal(ex.form.grant_type, 'authorization_code');
  same(ex.form.code, SYN.code, '交換の code が callback の値と違う');
  assert.equal(ex.form.client_id, 'c1');
  H.assertTranscriptClean(ctx);
});

test('G-56: 検証の要求は GET /api/v1/user で、交換の応答の access_token を伴う', async (t) => {
  const { server, ctx } = await setup(t);
  await complete(ctx, server, ['release']);
  const v = verifyOf(server);
  assert.equal(v.method, 'GET');
  assert.equal(v.route, '/api/v1/user');
  same(v.bearer, SYN.accessToken, '検証の要求の token が交換の応答の access_token と違う');
  H.assertTranscriptClean(ctx);
});

test('G-28: 設定に client_secret がある（confidential）時、交換の要求に client secret があり、completed の credentials に client secret の値が無い', async (t) => {
  const { server, ctx } = await setup(t, { clientOver: { client_secret: SYN.clientSecret } });
  const { interaction, completed } = await complete(ctx, server, ['release']);
  same(H.exchangeSecretOf(exchangeOf(server)), SYN.clientSecret, '交換の要求の client secret が設定の値と違う');
  hasNo(JSON.stringify(completed.credentials), SYN.clientSecret, 'credentials に client secret の値がある');
  assertCompletedG17(server, interaction, completed, SCOPE_RELEASE);
  H.assertTranscriptClean(ctx, { clientSecret: SYN.clientSecret });
});

test('G-52: 設定に client_secret が無い時、交換の要求に client secret の項目が無く、code_verifier がある', async (t) => {
  const { server, ctx } = await setup(t);
  await complete(ctx, server, ['release']);
  const ex = exchangeOf(server);
  assert.ok(H.exchangeSecretOf(ex) === null, '交換の要求に client secret がある'); // 値を差分に出さないため assert.ok で比べる
  assert.equal(typeof ex.form.code_verifier, 'string');
  assert.ok(ex.form.code_verifier.length > 0, 'code_verifier が空');
  H.assertTranscriptClean(ctx);
});

test('G-29: 交換の応答に expires_in・refresh_token が無い時、credentials に expires_at・refresh_token の key が無い', async (t) => {
  const { server, ctx } = await setup(t);
  const { completed } = await complete(ctx, server, ['release']);
  assert.equal(completed.kind, 'completed');
  assert.ok(!('expires_at' in completed.credentials), 'credentials に expires_at がある');
  assert.ok(!('refresh_token' in completed.credentials), 'credentials に refresh_token がある');
  H.assertTranscriptClean(ctx);
});

test('G-40: 交換の応答に expires_in:3600 と refresh_token がある時、credentials.refresh_token は応答の値で、expires_at は UTC（Z で終わる）で Date で読める時刻の文字列', async (t) => {
  const { server, ctx } = await setup(t);
  server.set({
    token: {
      status: 200,
      body: { access_token: SYN.accessToken, token_type: 'bearer', expires_in: 3600, refresh_token: SYN.refreshToken },
    },
  });
  const { completed } = await complete(ctx, server, ['release']);
  assert.equal(completed.kind, 'completed');
  const c = completed.credentials;
  same(c.refresh_token, SYN.refreshToken, 'credentials.refresh_token が応答の値と違う');
  assert.equal(typeof c.expires_at, 'string');
  assert.ok(c.expires_at.endsWith('Z'), 'expires_at が UTC（Z で終わる）で無い');
  assert.ok(!Number.isNaN(Date.parse(c.expires_at)), 'expires_at を Date で読めない');
  H.assertTranscriptClean(ctx);
});

test('G-41: completed の credentials に code_verifier・認可 code・state（begin と resume）の値が無い', async (t) => {
  const { server, ctx } = await setup(t);
  const { interaction, completed } = await complete(ctx, server, ['release']);
  const serialized = JSON.stringify(completed.credentials);
  const verifier = interaction.context.code_verifier;
  assert.equal(typeof verifier, 'string', 'interaction の context に code_verifier が無い');
  hasNo(serialized, verifier, 'credentials に code_verifier の値がある');
  hasNo(serialized, SYN.code, 'credentials に認可 code の値がある');
  hasNo(serialized, SYN.stateBegin, 'credentials に begin の state の値がある');
  hasNo(serialized, SYN.stateResume, 'credentials に resume の state の値がある');
  H.assertTranscriptClean(ctx);
});

test('G-48: 交換の応答に scope が無い時、completed で scopes_verified は false、scopes は G-10 の要求と同じ', async (t) => {
  const { server, ctx } = await setup(t);
  const { interaction, completed } = await complete(ctx, server, ['release']);
  const { credentials } = assertCompletedG17(server, interaction, completed, SCOPE_RELEASE);
  assert.equal(credentials.scopes_verified, false);
  assert.deepEqual(credentials.scopes, SCOPE_RELEASE.split(' '));
  H.assertTranscriptClean(ctx);
});

test('G-49: 交換の応答の scope が 「write:repository read:user」（並びだけ違う）の時、completed で scopes_verified は true', async (t) => {
  const { server, ctx } = await setup(t);
  server.set({
    token: { status: 200, body: { access_token: SYN.accessToken, token_type: 'bearer', scope: 'write:repository read:user' } },
  });
  const { interaction, completed } = await complete(ctx, server, ['release']);
  const { credentials } = assertCompletedG17(server, interaction, completed, SCOPE_RELEASE);
  assert.equal(credentials.scopes_verified, true);
  H.assertTranscriptClean(ctx);
});

test('G-51: 要求が G-11（write:repository write:user）の時、交換の応答の scope が 「write:repository write:user」・「read:user write:repository write:user」のどちらでも completed で scopes_verified は true', async (t) => {
  for (const responseScope of ['write:repository write:user', 'read:user write:repository write:user']) {
    const { server, ctx } = await setup(t);
    server.set({
      token: { status: 200, body: { access_token: SYN.accessToken, token_type: 'bearer', scope: responseScope } },
    });
    const { interaction, completed } = await complete(ctx, server, ['repo_user']);
    const { credentials } = assertCompletedG17(server, interaction, completed, SCOPE_USER);
    assert.equal(credentials.scopes_verified, true, `応答の scope=${responseScope} で scopes_verified が true で無い`);
    H.assertTranscriptClean(ctx);
  }
});

// ---- process をまたぐ流れ（G-43） ----

test('G-43: begin・resume(input)・resume(callback) を別々の process で起こし、次の要求へ渡すのは前の step の context だけでも G-17 と同じ completed になり、file の書込みが無い', async (t) => {
  const { server, ctx } = await setup(t);
  const before = await ctx.snapshot();

  const r1 = await H.runRegister(ctx, H.beginReq(server.url));
  const input = H.expectStep(r1, 'input');
  const r2 = await H.runRegister(ctx, H.resumeInputReq(['release'], input.context));
  const interaction = H.expectStep(r2, 'interaction');
  const r3 = await H.runRegister(ctx, H.resumeCallbackReq({ code: SYN.code }, interaction.context));
  const completed = H.expectStep(r3, 'completed');

  assertCompletedG17(server, interaction, completed, SCOPE_RELEASE);
  await H.assertNoWrites(before, await ctx.snapshot(), 'G-43');
  H.assertTranscriptClean(ctx);
});

// ---- target の正規化（G-25・G-26・G-34・G-46） ----
// 観測は 2 つ。
// (a) loopback で実際に流せる形（末尾の /、scheme の大文字、sub path、`//` の連続）は、completed の target で見る。
// (b) https・既定の port は loopback で流せないので、通信の要らない段で観測する。
//     仕様 5.1 は 4（設定を正規化した URL で引く。無ければ client_config_missing）と 5（redirect_uri の不一致は callback_mismatch）を、
//     6（版の確認の通信）より前に行う。そこで clients に { instance: X, client_id: 'c1', redirect_uri: callbackUrl + 'x' }（わざと 1 字違い）を 1 件だけ置き、
//     url に Y を渡して begin する。結果が failed(callback_mismatch) なら Y は X と同じ target、failed(client_config_missing) なら別の target と判定する。
//     host は git.example.invalid（通信しない。server は立てない）。

const HOST = 'git.example.invalid';

/** (b) の観測: 設定の instance=X、url=Y で begin した結果の run。 */
async function beginAgainstOneClient(t, instance, url) {
  const ctx = H.makeCtx(t, {});
  ctx.setClients([{ instance, client_id: 'c1', redirect_uri: `${SYN.callbackUrl}x` }]);
  const run = await H.runRegister(ctx, H.beginReq(url));
  return { ctx, run };
}

async function assertSameTarget(t, x, y, ctxs) {
  const { ctx, run } = await beginAgainstOneClient(t, x, y);
  ctxs.push(ctx);
  const step = H.expectFailed(run, 'callback_mismatch');
  assert.equal(step.kind, 'failed', `X=${x} に対し Y=${y} が同じ target と判定されない`);
}

async function assertDifferentTarget(t, x, y, ctxs) {
  const { ctx, run } = await beginAgainstOneClient(t, x, y);
  ctxs.push(ctx);
  const step = H.expectFailed(run, 'client_config_missing');
  assert.equal(step.kind, 'failed', `X=${x} に対し Y=${y} が別の target と判定されない`);
}

test('G-25: url の末尾の /・既定の port の明示・scheme と host の大文字は同じ target（(a) loopback の completed の target、(b) 通信の要らない段）', async (t) => {
  // (a)
  const { server, ctx } = await setup(t);
  const variants = [`${server.url}/`, server.url.replace(/^http:/, 'HTTP:')];
  for (const url of variants) {
    const { completed } = await complete(ctx, server, ['release'], { url });
    assert.equal(completed.target, server.url, `url=${url} の target が正規化した値と違う`);
  }
  H.assertTranscriptClean(ctx);
  // (b)
  const x = `https://${HOST}`;
  const ctxs = [];
  for (const y of [`https://${HOST}/`, `https://${HOST}:443`, `HTTPS://${HOST.toUpperCase()}`]) {
    await assertSameTarget(t, x, y, ctxs);
  }
  for (const c of ctxs) H.assertTranscriptClean(c);
});

test('G-26: http と https、sub path の有無は別の target（(a) loopback の sub path の server、(b) 通信の要らない段）', async (t) => {
  // (a) prefix 無しの server と prefix '/gitea' の server。sub path の server の target は sub path を含み、origin だけの url は別の target（設定が引けない）。
  const plain = await setup(t);
  const sub = await setup(t, { serverOpts: { prefix: '/gitea' } });
  const plainDone = await complete(plain.ctx, plain.server, ['release']);
  const subDone = await complete(sub.ctx, sub.server, ['release']);
  assert.equal(plainDone.completed.target, plain.server.url);
  assert.equal(subDone.completed.target, sub.server.url);
  assert.ok(subDone.completed.target.endsWith('/gitea'), 'sub path が target に残っていない');
  assert.notEqual(subDone.completed.target, plainDone.completed.target);
  const originRun = await H.runRegister(sub.ctx, H.beginReq(sub.server.origin));
  H.expectFailed(originRun, 'client_config_missing'); // origin だけの url は、sub path 付きの設定とは別の target
  H.assertTranscriptClean(plain.ctx);
  H.assertTranscriptClean(sub.ctx);
  // (b)
  const ctxs = [];
  await assertDifferentTarget(t, `http://${HOST}`, `https://${HOST}`, ctxs);
  await assertDifferentTarget(t, `https://${HOST}`, `http://${HOST}`, ctxs);
  await assertDifferentTarget(t, `https://${HOST}`, `https://${HOST}/gitea`, ctxs);
  await assertDifferentTarget(t, `https://${HOST}/gitea`, `https://${HOST}`, ctxs);
  for (const c of ctxs) H.assertTranscriptClean(c);
});

test('G-34: http の :80 の明示と省略、sub path の末尾の // は同じ target（(a) loopback の sub path の server、(b) 通信の要らない段）', async (t) => {
  // (a) prefix '/gitea' の server に <origin>/gitea// を渡す。
  const { server, ctx } = await setup(t, { serverOpts: { prefix: '/gitea' } });
  const { completed } = await complete(ctx, server, ['release'], { url: `${server.origin}/gitea//` });
  assert.equal(completed.target, `${server.origin}/gitea`);
  assert.equal(completed.target, server.url);
  H.assertTranscriptClean(ctx);
  // (b)
  const ctxs = [];
  await assertSameTarget(t, `http://${HOST}`, `http://${HOST}:80`, ctxs);
  await assertSameTarget(t, `https://${HOST}/gitea`, `https://${HOST}/gitea//`, ctxs);
  for (const c of ctxs) H.assertTranscriptClean(c);
});

test('G-46: 既定で無い port（:8443）の有無は別の target（通信の要らない段で観測する）', async (t) => {
  const ctxs = [];
  await assertDifferentTarget(t, `https://${HOST}`, `https://${HOST}:8443`, ctxs);
  await assertDifferentTarget(t, `https://${HOST}:8443`, `https://${HOST}`, ctxs);
  for (const c of ctxs) H.assertTranscriptClean(c);
});
