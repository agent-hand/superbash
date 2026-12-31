'use strict';
// #102 Gitea 直接 PAT 登録の独立試験: 正常系・画面定義・URL 正規化・scope の決定・completed の中身。
// 仕様: docs/specs/gitea-credential-registration.md 第 4 版（commit ed94055）9.2。
// 黒箱: 登録コマンドを process として起こし、stdout の 1 行の JSON と、127.0.0.1 の合成の Gitea が受けた要求だけを見る。
// 値は全て合成。秘密らしい値の比較は ok(a === b) で行い、差分の表示に値を出さない。

const assert = require('node:assert/strict');
const test = require('node:test');

const P = require('./helpers/gitea-direct-pat');

const { PAT } = P;
const same = (actual, expected, message) => assert.ok(actual === expected, message);
// G-23: 全ての run の stdout・stderr の非露出と、failed の reason が 5.6 の語である事。
const clean = (ctx) => P.assertNoSecretLeak(ctx, { reasons: P.REASONS_DRAFT });

const S_RELEASE = ['read:user', 'write:repository'];
const S_USER = ['write:repository', 'write:user'];
const S_ORG = ['read:user', 'write:organization', 'write:repository'];
const S_ALL3 = ['write:organization', 'write:repository', 'write:user'];

async function setup(t, serverOpts) {
  const server = await P.startGitea(serverOpts);
  t.after(() => server.close());
  const ctx = P.makeCtx(t);
  return { server, ctx };
}

/** 201 の発行の応答。over で key を上書きし、omit の key を削る。 */
const issueWith = (over = {}, omit = []) => (record) => {
  const j = record.json !== null && typeof record.json === 'object' ? record.json : {};
  const body = { id: 1, name: j.name, sha1: PAT.token, token_last_eight: PAT.token.slice(-8), scopes: j.scopes, ...over };
  for (const k of omit) delete body[k];
  return { status: 201, body };
};

/** features を選んで完了まで進め、POST の要求と completed を返す。 */
async function completeWith(t, features, serverOpts) {
  const { server, ctx } = await setup(t, serverOpts);
  const { run } = await P.runBasic(ctx, server, { values: P.basicValues({ features }) });
  const completed = P.expectStep(run, 'completed');
  const posts = server.issueRequests();
  assert.equal(posts.length, 1, 'POST …/tokens が 1 回で無い');
  return { server, ctx, completed, post: posts[0] };
}

// ---- begin と画面定義（G-01・G-44・G-47・G-08・GP-01） ----

test('G-01: begin は input。欄は username（text・必須）・password（password・必須）・features（multiselect・必須・候補 3 つ）の 3 つだけ。context の key は v と base だけ。要求は GET /api/v1/version だけ', async (t) => {
  const { server, ctx } = await setup(t);
  const { step } = await P.toInput(ctx, server);
  const fields = step.screen?.fields;
  assert.ok(Array.isArray(fields), 'screen.fields が配列で無い');
  assert.deepEqual(fields.map((f) => f.name), ['username', 'password', 'features']);
  assert.deepEqual(fields.map((f) => f.type), ['text', 'password', 'multiselect']);
  for (const f of fields) assert.equal(f.required, true, `${f.name} が必須で無い`);
  const options = fields[2].options;
  assert.ok(Array.isArray(options), 'features の options が配列で無い');
  assert.deepEqual(options.map((o) => o.value).sort(), ['release', 'repo_org', 'repo_user']);
  assert.deepEqual(Object.keys(step.context ?? {}).sort(), ['base', 'v']);
  assert.equal(step.context.v, 1);
  assert.equal(step.context.base, server.url);
  assert.deepEqual(server.requests.map((r) => `${r.method} ${r.route}`), ['GET /api/v1/version']);
  clean(ctx);
});

test('G-44・G-47: 画面定義の password 型の欄は 1 つ。Token・OTP の欄が無い。repo_user の label に write:user の語がある', async (t) => {
  const { server, ctx } = await setup(t);
  const { step } = await P.toInput(ctx, server);
  const fields = step.screen?.fields ?? [];
  assert.equal(fields.filter((f) => f.type === 'password').length, 1, 'password 型の欄が 1 つで無い');
  for (const f of fields) {
    assert.ok(!/token|otp|totp/i.test(String(f.name)), `Token・OTP の欄がある（name=${f.name}）`);
  }
  const features = fields.find((f) => f.name === 'features');
  const repoUser = (features?.options ?? []).find((o) => o.value === 'repo_user');
  assert.ok(repoUser, 'repo_user の候補が無い');
  assert.ok(String(repoUser.label).includes('write:user'), 'G-47: repo_user の label に write:user の語が無い');
  clean(ctx);
});

test('G-08: 版が 28.0.0 の時 begin は input', async (t) => {
  const { server, ctx } = await setup(t, { version: '28.0.0' });
  const { step } = await P.toInput(ctx, server);
  assert.equal(step.kind, 'input');
  clean(ctx);
});

test('GP-01: begin の context に callbackUrl が無くても在っても input', async (t) => {
  const { server, ctx } = await setup(t);
  const base = { registrationId: 'syn-reg-gp01', state: 'syn-state-gp01' };
  for (const context of [base, { ...base, callbackUrl: 'http://127.0.0.1:1/callback' }]) {
    const run = await P.runRegister(ctx, P.beginReq(server.url, { context }));
    const step = P.expectStep(run, 'input');
    assert.deepEqual(Object.keys(step.context ?? {}).sort(), ['base', 'v']);
  }
  clean(ctx);
});

// ---- completed（GP-02・G-41・G-24・G-43・GP-03・G-56・GP-13） ----

test('GP-02・G-41・G-24・G-43: 基本の条件（begin と resume は別々の process。引き継ぐのは context だけ）で completed。credentials の key は 6 つだけ、値は仕様の通り。password・refresh_token・expires_at の key が無い。file の書込み無し', async (t) => {
  const { server, ctx } = await setup(t);
  const before = await ctx.snapshot();
  const { run } = await P.runBasic(ctx, server);
  const completed = P.expectStep(run, 'completed');
  assert.deepEqual(Object.keys(completed).sort(), ['credentials', 'kind', 'target']);
  assert.equal(completed.target, server.url);
  const c = completed.credentials;
  assert.ok(c && typeof c === 'object' && !Array.isArray(c), 'credentials が object で無い');
  assert.deepEqual(Object.keys(c).sort(), ['access_token', 'login', 'scopes', 'scopes_verified', 'url', 'version']);
  assert.equal(c.version, 1);
  assert.equal(c.url, server.url);
  same(c.access_token, PAT.token, 'credentials.access_token が発行の応答の sha1 と違う');
  assert.deepEqual(c.scopes, S_RELEASE);
  assert.equal(c.scopes_verified, true);
  assert.equal(c.login, PAT.username);
  for (const key of ['password', 'refresh_token', 'expires_at']) assert.ok(!(key in c), `G-41: credentials に ${key} の key がある`);
  assert.ok(!JSON.stringify(c).includes(PAT.password), 'G-41: credentials に password と同じ値がある');
  await P.assertNoWrites(before, await ctx.snapshot(), 'G-24・G-43');
  clean(ctx);
});

test('GP-03・G-56: 基本の条件の要求は、順に POST /api/v1/users/alice/tokens が 1 回、GET /api/v1/user が 1 回。POST は Basic（alice:PW）・application/json・body の key は name と scopes だけ・name は superbash- で始まる・X-Gitea-OTP 無し。GET は token T。/login/oauth/ は 0', async (t) => {
  const { server, ctx } = await setup(t);
  const { input, run } = await P.runBasic(ctx, server);
  P.expectStep(run, 'completed');
  assert.equal(input.context.base, server.url);
  const afterBegin = server.requests.slice(1).map((r) => `${r.method} ${r.route}`);
  assert.deepEqual(afterBegin, ['POST /api/v1/users/alice/tokens', 'GET /api/v1/user']);
  const post = server.issueRequests()[0];
  const basic = P.decodeBasic(post.authorization);
  assert.ok(basic !== null, 'POST の Authorization が Basic で無い');
  same(basic.username, PAT.username, 'Basic の username が違う');
  same(basic.password, PAT.password, 'Basic の password が違う');
  assert.ok(String(post.contentType).toLowerCase().startsWith('application/json'), 'POST の Content-Type が application/json で無い');
  assert.ok(post.json !== null && typeof post.json === 'object' && !Array.isArray(post.json), 'POST の body が JSON の object で無い');
  assert.deepEqual(Object.keys(post.json).sort(), ['name', 'scopes']);
  assert.equal(typeof post.json.name, 'string');
  assert.ok(post.json.name.startsWith('superbash-'), 'name が superbash- で始まらない');
  assert.equal(post.otp, null, 'X-Gitea-OTP を送った');
  const user = server.requestsOf('GET', '/api/v1/user');
  assert.equal(user.length, 1);
  same(user[0].authorization, `token ${PAT.token}`, 'G-56: GET /api/v1/user の Authorization が token T で無い');
  assert.equal(server.oauthRequests().length, 0, '/login/oauth/ への要求がある');
  clean(ctx);
});

test('GP-13: 基本の条件を 2 回行うと、2 回の POST の name が違う', async (t) => {
  const { server, ctx } = await setup(t);
  for (let i = 0; i < 2; i += 1) {
    const { run } = await P.runBasic(ctx, server);
    P.expectStep(run, 'completed');
  }
  const names = server.issueRequests().map((r) => r.json?.name);
  assert.equal(names.length, 2);
  for (const n of names) assert.ok(typeof n === 'string' && n.startsWith('superbash-'), 'name が superbash- で始まる文字列で無い');
  assert.notEqual(names[0], names[1], '2 回の name が同じ');
  clean(ctx);
});

test('GP-05: username が a?b の時、POST の path は /api/v1/users/a%3Fb/tokens', async (t) => {
  const { server, ctx } = await setup(t, { login: 'a?b' });
  const { run } = await P.runBasic(ctx, server, { values: P.basicValues({ username: 'a?b' }) });
  const posts = server.issueRequests();
  assert.equal(posts.length, 1, 'POST …/users/{username}/tokens の形の要求が 1 回で無い');
  assert.equal(posts[0].path, '/api/v1/users/a%3Fb/tokens');
  assert.equal(posts[0].rawUrl, '/api/v1/users/a%3Fb/tokens');
  const completed = P.expectStep(run, 'completed');
  assert.equal(completed.credentials.login, 'a?b');
  P.assertNoSecretLeak(ctx, { reasons: P.REASONS_DRAFT, secrets: [['basic(a?b)', P.basicOf('a?b', PAT.password)]] });
});

// ---- scope の決定（G-10〜G-13・G-59・G-15） ----

const SCOPE_CASES = [
  ['G-10', ['release'], S_RELEASE],
  ['G-11', ['repo_user'], S_USER],
  ['G-12', ['repo_org'], S_ORG],
  ['G-13', ['repo_user', 'repo_org', 'release'], S_ALL3],
  ['G-59', ['repo_user', 'release'], S_USER],
  ['G-59', ['repo_org', 'release'], S_ORG],
  ['G-59', ['repo_user', 'repo_org'], S_ALL3],
];
for (const [id, features, scopes] of SCOPE_CASES) {
  test(`${id}・G-15: features=[${features.join(',')}] の POST の body の scopes は [${scopes.join(',')}]。空で無く、all・public-only を含まず、expires_at の key が無い`, async (t) => {
    const { ctx, completed, post } = await completeWith(t, features);
    assert.ok(post.json !== null && typeof post.json === 'object', 'POST の body が JSON の object で無い');
    assert.deepEqual(post.json.scopes, scopes);
    assert.ok(post.json.scopes.length > 0, 'G-15: scopes が空');
    for (const banned of ['all', 'public-only']) assert.ok(!post.json.scopes.includes(banned), `G-15: scopes に ${banned} がある`);
    assert.ok(!('expires_at' in post.json), 'G-15: body に expires_at の key がある');
    assert.deepEqual(completed.credentials.scopes, scopes);
    assert.equal(completed.credentials.scopes_verified, true);
    clean(ctx);
  });
}

// ---- 応答の scopes との照合の completed 側（G-49・G-51・GP-10 の completed 側） ----

test('G-49: 応答の scopes が [write:repository, read:user]（並びだけ違う）の時 completed で scopes_verified は true', async (t) => {
  const { ctx, completed } = await completeWith(t, ['release'], { issue: issueWith({ scopes: ['write:repository', 'read:user'] }) });
  assert.equal(completed.credentials.scopes_verified, true);
  assert.deepEqual(completed.credentials.scopes, S_RELEASE);
  clean(ctx);
});

for (const responseScopes of [['write:repository', 'write:user'], ['read:user', 'write:repository', 'write:user']]) {
  test(`G-51: 要求が G-11 で応答の scopes が [${responseScopes.join(',')}] の時 completed で scopes_verified は true`, async (t) => {
    const { ctx, completed } = await completeWith(t, ['repo_user'], { issue: issueWith({ scopes: responseScopes }) });
    assert.equal(completed.credentials.scopes_verified, true);
    assert.deepEqual(completed.credentials.scopes, S_USER);
    clean(ctx);
  });
}

test('GP-10（completed 側）: GET /api/v1/user の login が Alice（大文字小文字だけ違う）の時 completed', async (t) => {
  const { ctx, completed } = await completeWith(t, ['release'], { login: 'Alice' });
  assert.equal(completed.credentials.login, 'Alice');
  clean(ctx);
});

// ---- URL の正規化（G-25・G-26・G-34・G-46） ----
// 観測は 2 つ。
// (a) loopback で実際に流せる形（末尾の /、scheme の大文字、sub path、`//` の連続、port の違い）は、begin の context.base で見る。
// (b) https・既定の port の明示は、合成の Gitea（loopback の http）では begin を通せない（版の確認の通信が要る）。
//     そこで、通信の要らない段（5.3 の 1: context.base が正規化を通した値と違えば invalid_input、要求は 0）で、
//     「その形は正規化した値で無い」事だけを見る。正規化の結果の値そのもの（https://H）は、gitea-direct-pat-guarded.test.js（通信を遮断する preload）で直接観測する。

const HOST = 'git.example.invalid';

async function baseOf(ctx, url) {
  const run = await P.runRegister(ctx, P.beginReq(url));
  return P.expectStep(run, 'input').context.base;
}
async function expectNotNormalized(t, base) {
  const ctx = P.makeCtx(t);
  const run = await P.runRegister(ctx, P.resumeInputReq(P.basicValues(), { v: 1, base }));
  P.expectFailed(run, 'invalid_input');
  clean(ctx);
}

test('G-25: url の末尾の /・scheme の大文字は同じ context.base（(a)）。https の末尾の /・:443 の明示・大文字は正規化した値で無い（(b)）', async (t) => {
  const { server, ctx } = await setup(t);
  for (const url of [`${server.url}/`, server.url.replace(/^http:/, 'HTTP:'), `${server.url}///`]) {
    assert.equal(await baseOf(ctx, url), server.url, `url の変形（${url.replace(/\d+/g, 'N')}）の base が正規化した値と違う`);
  }
  clean(ctx);
  for (const base of [`https://${HOST}/`, `https://${HOST}:443`, `HTTPS://${HOST.toUpperCase()}`]) {
    await expectNotNormalized(t, base);
  }
});

test('G-26: sub path の有無は別の context.base（(a)）。http の合成の Gitea と同じ host・port の https の base では、発行の要求が合成の Gitea に届かず completed を返さない', async (t) => {
  const plain = await setup(t);
  const sub = await setup(t, { prefix: '/gitea' });
  const plainBase = await baseOf(plain.ctx, plain.server.url);
  const subBase = await baseOf(sub.ctx, sub.server.url);
  assert.equal(plainBase, plain.server.url);
  assert.equal(subBase, sub.server.url);
  assert.ok(subBase.endsWith('/gitea'), 'sub path が base に残っていない');
  assert.equal(subBase, `${sub.server.origin}/gitea`);
  assert.notEqual(subBase, sub.server.origin);
  // sub path の server で完了まで進む（API は <base>/api/v1/…）。
  const { run } = await P.runBasic(sub.ctx, sub.server);
  assert.equal(P.expectStep(run, 'completed').target, sub.server.url);
  assert.equal(sub.server.issueRequests()[0].path, '/gitea/api/v1/users/alice/tokens');
  clean(sub.ctx);
  // http と https は別: https の base は http の合成の Gitea へ平文の要求として届かない。
  const n = plain.server.requests.length;
  const httpsBase = plain.server.url.replace(/^http:/, 'https:');
  const r = await P.runRegister(plain.ctx, P.resumeInputReq(P.basicValues(), { v: 1, base: httpsBase }));
  P.expectFailed(r, 'issue_failed');
  assert.equal(plain.server.requests.length, n, 'https の base の要求が http の合成の Gitea に届いた');
  clean(plain.ctx);
});

test('G-34: sub path の末尾の // は同じ context.base（(a)）。http の :80 の明示・https の sub path の末尾の // は正規化した値で無い（(b)）', async (t) => {
  const { server, ctx } = await setup(t, { prefix: '/gitea' });
  assert.equal(await baseOf(ctx, `${server.origin}/gitea//`), server.url);
  assert.equal(await baseOf(ctx, `${server.origin}/gitea/`), server.url);
  clean(ctx);
  for (const base of ['http://127.0.0.1:80', `https://${HOST}/gitea//`]) {
    await expectNotNormalized(t, base);
  }
});

test('G-46: 既定で無い port の違いは別の context.base で、base は port を保つ', async (t) => {
  const a = await setup(t);
  const b = await setup(t);
  const baseA = await baseOf(a.ctx, a.server.url);
  const baseB = await baseOf(b.ctx, b.server.url);
  assert.notEqual(a.server.port, b.server.port);
  assert.equal(baseA, `http://127.0.0.1:${a.server.port}`);
  assert.equal(baseB, `http://127.0.0.1:${b.server.port}`);
  assert.notEqual(baseA, baseB);
  // 片方の base を渡した resume の要求は、もう片方の server へ届かない。
  const n = b.server.requests.length;
  const run = await P.runRegister(a.ctx, P.resumeInputReq(P.basicValues(), { v: 1, base: baseA }));
  P.expectStep(run, 'completed');
  assert.equal(b.server.requests.length, n, '別の port の server へ要求が届いた');
  clean(a.ctx);
  clean(b.ctx);
});
