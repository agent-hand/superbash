// github の登録の葉の統合の試験（#46。個別仕様 6.4 の T-11〜T-14）。
// 全て合成: fetch は偽の関数で、宛先は接続しない合成の基点。実 App・実認可・GitHub への実際の要求は使わない。
const test = require('node:test');
const assert = require('node:assert/strict');
const { handleRegistration } = require('../src/github/lib/registration.ts');
const { credentialRegister } = require('../src/github/lib/register.ts');
const { holds } = require('../src/github/lib/app.ts');

const WEB = 'http://127.0.0.1:9/web';
const API = 'http://127.0.0.1:9/api';
const CB = 'http://127.0.0.1:9/credential/callback';
const HOME = 'http://127.0.0.1:9/home';
const SECRET = 'synthetic-client-secret-do-not-use';
const PEM = '-----BEGIN SYNTHETIC PEM-----';
const HOOK = 'synthetic-webhook-secret';
const APP = { slug: 'superbash-0a1b2c3d', clientId: 'Iv1.synthetic', clientSecret: SECRET, ownerLogin: 'Synth-Org' };
const NOW = 1_800_000_000_000;

const start = (n) => ({ registrationId: 'r1', state: `state-${n}`, callbackUrl: CB });
const installation = (over = {}) => ({
  id: 77,
  app_slug: APP.slug,
  suspended_at: null,
  account: { login: 'Synth-Org', id: 5, type: 'Organization' },
  repository_selection: 'all',
  permissions: { administration: 'write', metadata: 'read', contents: 'write' },
  ...over,
});
const token = () => ({ access_token: 'synthetic-access', refresh_token: 'synthetic-refresh', expires_in: 28800, refresh_token_expires_in: 15897600 });
const conversion = (over = {}) => ({
  slug: APP.slug,
  client_id: APP.clientId,
  client_secret: SECRET,
  pem: PEM,
  webhook_secret: HOOK,
  owner: { login: 'Synth-Org' },
  permissions: { administration: 'write', metadata: 'read' },
  ...over,
});

function routes(over = {}) {
  return {
    'POST /api/app-manifests/manifest-code_1/conversions': { status: 201, data: conversion() },
    'POST /web/login/oauth/access_token': { status: 200, data: token() },
    'GET /api/user/installations': { status: 200, data: { installations: [installation()] } },
    'GET /api/user/installations/77/repositories': { status: 200, data: { repositories: [] } },
    ...over,
  };
}

function world(table = routes()) {
  const calls = [];
  const secrets = [];
  const fetch = async (url, init) => {
    calls.push({ url, init });
    const r = table[`${init.method} ${new URL(url).pathname}`];
    const out = typeof r === 'function' ? r() : r;
    if (!out) return { status: 404, text: async () => '{"message":"Not Found"}' };
    return { status: out.status, text: async () => JSON.stringify(out.data) };
  };
  const deps = {
    endpoints: { web: WEB, api: API, home: HOME },
    fetch,
    now: () => NOW,
    random: () => Buffer.from('0a1b2c3d', 'hex'),
    addSecret: (v) => secrets.push(v),
  };
  return { calls, secrets, deps, table };
}

const resume = (w, type, payload, context, n) =>
  handleRegistration({ op: 'resume', event: { type, ...payload }, context, start: start(n) }, w.deps);
const creates = (calls) => calls.filter((c) => /app-manifests|settings\/apps/.test(c.url));

/** 画面へ出る所（screen・url・post）と failed に secret が無い事（T-14）。 */
function assertHidden(step) {
  const { context, credentials, ...shown } = step;
  assert.equal(holds(shown, SECRET), false, step.kind);
  for (const mark of [PEM, HOOK]) assert.equal(JSON.stringify(step).includes(mark), false, step.kind);
}

/** 一覧で対象を選び終えた所の context（#230。一覧の取得は github-lookup-230.test.js）。 */
const OPERATIONS = { v: 2, phase: 'operations', owner: { type: 'Organization', id: 5, login: 'Synth-Org' } };
const PERSONAL = { v: 2, phase: 'operations', owner: { type: 'User', id: 6, login: 'synth-user' } };

test('初回: manifest → conversion → install → authorize → 確認 → completed（T-12a・T-13・T-14）', async () => {
  const w = world();
  const s2 = await resume(w, 'input', { values: { features: ['repo.create'] } }, OPERATIONS, 2);
  assert.equal(s2.kind, 'interaction');
  assert.equal(s2.url, `${WEB}/organizations/Synth-Org/settings/apps/new?state=state-2`);
  assert.deepEqual(Object.keys(s2.post), ['fields']);
  assert.deepEqual(Object.keys(s2.post.fields), ['manifest']);
  const manifest = JSON.parse(s2.post.fields.manifest);
  assert.equal(manifest.name, 'superbash-0a1b2c3d');
  assert.equal(manifest.url, HOME);
  assert.equal(manifest.redirect_url, CB);
  assert.deepEqual(manifest.callback_urls, [CB]);
  assert.equal(manifest.setup_url, CB);
  assert.equal(manifest.public, false);
  assert.equal(manifest.request_oauth_on_install, false);
  assert.deepEqual(manifest.default_permissions, { administration: 'write', metadata: 'read' });
  assert.equal('hook_attributes' in manifest || 'default_events' in manifest, false);
  assert.deepEqual(s2.context, { v: 2, phase: 'manifest', features: ['repo.create'], owner_id: 5 });
  assert.equal(w.calls.length, 0);

  const s3 = await resume(w, 'callback', { params: { code: 'manifest-code_1', state: 'state-2' } }, s2.context, 3);
  assert.equal(s3.kind, 'interaction');
  assert.equal(s3.url, `${WEB}/apps/superbash-0a1b2c3d/installations/new?state=state-3`);
  assert.equal(s3.post, undefined);
  assert.deepEqual(s3.context, { v: 2, phase: 'setup', features: ['repo.create'], app: APP, owner_id: 5 });
  assert.equal(w.calls.length, 1);
  assert.equal(w.calls[0].url, `${API}/app-manifests/manifest-code_1/conversions`);
  assert.equal(w.calls[0].init.method, 'POST');
  assert.equal('Authorization' in w.calls[0].init.headers, false);
  for (const v of [SECRET, PEM, HOOK]) assert.ok(w.secrets.includes(v));

  const s4 = await resume(w, 'callback', { params: { installation_id: '77', setup_action: 'install' } }, s3.context, 4);
  assert.equal(s4.kind, 'interaction');
  const auth = new URL(s4.url);
  assert.equal(`${auth.origin}${auth.pathname}`, `${WEB}/login/oauth/authorize`);
  assert.equal(auth.searchParams.get('client_id'), APP.clientId);
  assert.equal(auth.searchParams.get('redirect_uri'), CB);
  assert.equal(auth.searchParams.get('state'), 'state-4');
  assert.equal(auth.searchParams.get('code_challenge_method'), 'S256');
  assert.equal(s4.context.phase, 'oauth');
  assert.equal(s4.context.installation_id, 77);
  assert.deepEqual(s4.context.app, APP);

  const s5 = await resume(w, 'callback', { params: { code: 'oauth-code', state: 'state-4' } }, s4.context, 5);
  assert.equal(s5.kind, 'input');
  assert.equal(s5.context.phase, 'confirm');
  assert.deepEqual(s5.context.app, APP);
  assert.deepEqual(s5.screen.fields[0].options, [{ value: 'synth-org', label: 'Synth-Org（Organization）' }]);
  assert.deepEqual(s5.screen.fields.map((f) => f.name), ['target']);
  assert.deepEqual(s5.context.features, ['repo.create']);
  assert.equal('candidates' in s5.context || 'reauth' in s5.context, false);
  const exchange = w.calls.find((c) => c.url === `${WEB}/login/oauth/access_token`);
  const body = new URLSearchParams(exchange.init.body);
  assert.equal(body.get('client_id'), APP.clientId);
  assert.equal(body.get('client_secret'), SECRET);
  assert.equal(body.get('code_verifier'), s4.context.code_verifier);

  const s6 = await resume(w, 'input', { values: { target: 'synth-org' } }, s5.context, 6);
  assert.equal(s6.kind, 'completed');
  assert.equal(s6.target, 'synth-org');
  assert.deepEqual(s6.credentials.registration, { app: APP });
  assert.deepEqual(s6.credentials.features, ['repo.create']);
  assert.equal(s6.credentials.installationId, 77);
  assert.equal(s6.credentials.accessToken, 'synthetic-access');

  for (const s of [s2, s3, s4, s5, s6]) assertHidden(s);
  assert.equal(creates(w.calls).length, 1);
});

test('初回: 個人の所有者・入力の誤り・宛先の不足', async () => {
  const w = world();
  const ctx = OPERATIONS;
  const personal = await resume(w, 'input', { values: { features: 'release.create' } }, PERSONAL, 2);
  assert.equal(personal.url, `${WEB}/settings/apps/new?state=state-2`);
  assert.deepEqual(JSON.parse(personal.post.fields.manifest).default_permissions, { contents: 'write', metadata: 'read' });
  const both = await resume(w, 'input', { values: { features: ['release.create', 'repo.create'] } }, ctx, 2);
  assert.deepEqual(JSON.parse(both.post.fields.manifest).default_permissions, { administration: 'write', contents: 'write', metadata: 'read' });
  assert.deepEqual(await resume(w, 'input', { values: { features: ['repo.create'], owner: 'a/b' } }, ctx, 2), { kind: 'failed', reason: 'invalid_input' });
  assert.deepEqual(await resume(w, 'input', { values: { features: ['x'] } }, ctx, 2), { kind: 'failed', reason: 'invalid_feature_selection' });
  assert.deepEqual(await resume(w, 'input', { values: { features: ['repo.create'] } }, { ...OPERATIONS, v: 1 }, 2), { kind: 'failed', reason: 'invalid_input' });
  assert.deepEqual(await handleRegistration({ op: 'begin', input: { a: 1 }, context: start(1) }, w.deps), { kind: 'failed', reason: 'invalid_input' });
  assert.deepEqual(await handleRegistration({ op: 'begin', input: {}, context: { state: 's' } }, w.deps), { kind: 'failed', reason: 'app_config_missing' });
  assert.deepEqual(await handleRegistration({ op: 'begin', input: {}, context: start(1) }, { ...w.deps, endpoints: { web: WEB } }), { kind: 'failed', reason: 'app_config_missing' });
  assert.equal(w.calls.length, 0);
});

test('conversion の失敗は明示の誤りで止まる', async () => {
  const ctx = { v: 2, phase: 'manifest', features: ['repo.create'] };
  const key = 'POST /api/app-manifests/manifest-code_1/conversions';
  const params = { code: 'manifest-code_1' };
  const gone = world(routes({ [key]: { status: 404, data: { message: SECRET } } }));
  assert.deepEqual(await resume(gone, 'callback', { params }, ctx, 3), { kind: 'failed', reason: 'exchange_failed' });
  const weak = world(routes({ [key]: { status: 201, data: conversion({ permissions: { metadata: 'read' } }) } }));
  assert.deepEqual(await resume(weak, 'callback', { params }, ctx, 3), { kind: 'failed', reason: 'permission_missing' });
  const spaced = world(routes({ [key]: { status: 201, data: conversion({ client_secret: 'a b' }) } }));
  assert.deepEqual(await resume(spaced, 'callback', { params }, ctx, 3), { kind: 'failed', reason: 'exchange_failed' });
  const bad = world();
  assert.deepEqual(await resume(bad, 'callback', { params: { code: 'a/b' } }, ctx, 3), { kind: 'failed', reason: 'callback_invalid' });
  assert.deepEqual(await resume(bad, 'callback', { params: {} }, ctx, 3), { kind: 'failed', reason: 'callback_invalid' });
  assert.equal(bad.calls.length, 0);
});

test('再認可: 正しい existing.registration.app は同じ App の認可から始まる（T-11・T-13）', async () => {
  const w = world();
  const existing = { registration: { app: { ...APP, extra: 'dropped' }, other: 'ignored' }, accessToken: 'old-token-do-not-use' };
  const r1 = await handleRegistration({ op: 'begin', input: {}, context: start(1), existing }, w.deps);
  assert.equal(r1.kind, 'interaction');
  const auth = new URL(r1.url);
  assert.equal(`${auth.origin}${auth.pathname}`, `${WEB}/login/oauth/authorize`);
  assert.equal(auth.searchParams.get('client_id'), APP.clientId);
  assert.equal(auth.searchParams.get('state'), 'state-1');
  assert.equal(r1.post, undefined);
  assert.equal(r1.context.phase, 'oauth');
  assert.equal(r1.context.reauth, true);
  assert.deepEqual(r1.context.app, APP);
  assert.equal(JSON.stringify(r1).includes('old-token-do-not-use'), false);
  assert.equal(JSON.stringify(r1).includes('dropped'), false);
  assert.equal(w.calls.length, 0);

  const r2 = await resume(w, 'callback', { params: { code: 'oauth-code' } }, r1.context, 2);
  assert.equal(r2.kind, 'input');
  assert.equal(r2.context.phase, 'confirm');
  assert.equal(r2.context.installation_id, 77);
  assert.equal(r2.context.features, undefined);
  assert.equal(r2.context.reauth, true);
  assert.deepEqual(r2.context.candidates, ['release.create', 'repo.create']);
  assert.deepEqual(r2.screen.fields.map((f) => f.name), ['target', 'features']);
  assert.deepEqual(r2.screen.fields[1].options, [{ value: 'release.create', label: 'release を作る' }, { value: 'repo.create', label: 'repository を作る' }]);

  const r3 = await resume(w, 'input', { values: { target: 'synth-org', features: ['release.create'] } }, r2.context, 3);
  assert.equal(r3.kind, 'completed');
  assert.deepEqual(r3.credentials.features, ['release.create']);
  assert.deepEqual(r3.credentials.registration, { app: APP });
  assert.notEqual(r3.credentials.registration.app, existing.registration.app);
  for (const s of [r1, r2, r3]) assertHidden(s);
  assert.equal(creates(w.calls).length, 0);
});

test('再認可: 形の違う existing は invalid_input で止まり、App を作らない（T-12b）', async () => {
  const w = world();
  const broken = [null, 'x', [], {}, { registration: null }, { registration: {} }, { registration: { app: null } }, { registration: { app: { ...APP, clientSecret: '' } } }, { registration: { app: { ...APP, slug: 'a/b' } } }, { app: APP }];
  for (const existing of broken) {
    const got = await handleRegistration({ op: 'begin', input: {}, context: start(1), existing }, w.deps);
    assert.deepEqual(got, { kind: 'failed', reason: 'invalid_input' }, JSON.stringify(existing));
  }
  assert.equal(w.calls.length, 0);
});

test('再認可: code 交換の失敗（失効の合成）は exchange_failed で止まり、初回へ移らない（T-12c）', async () => {
  for (const reply of [{ status: 200, data: { error: 'incorrect_client_credentials' } }, { status: 404, data: {} }, undefined]) {
    const w = world(routes({ 'POST /web/login/oauth/access_token': reply }));
    const r1 = await handleRegistration({ op: 'begin', input: {}, context: start(1), existing: { registration: { app: APP } } }, w.deps);
    const r2 = await resume(w, 'callback', { params: { code: 'oauth-code' } }, r1.context, 2);
    assert.deepEqual(r2, { kind: 'failed', reason: 'exchange_failed' });
    assert.equal(w.calls.length, 1);
    assert.equal(creates(w.calls).length, 0);
  }
  const w = world();
  const r1 = await handleRegistration({ op: 'begin', input: {}, context: start(1), existing: { registration: { app: APP } } }, w.deps);
  assert.deepEqual(await resume(w, 'callback', { params: { error: 'access_denied' } }, r1.context, 2), { kind: 'failed', reason: 'authorization_denied' });
  assert.equal(w.calls.length, 0);
});

test('再認可: installation が無い時は同じ App の install へ進み、順 4 から続く', async () => {
  let list = [installation({ id: 5, app_slug: 'another-app' })];
  const w = world(routes({ 'GET /api/user/installations': () => ({ status: 200, data: { installations: list } }) }));
  const r1 = await handleRegistration({ op: 'begin', input: {}, context: start(1), existing: { registration: { app: APP } } }, w.deps);
  const r2 = await resume(w, 'callback', { params: { code: 'oauth-code' } }, r1.context, 2);
  assert.equal(r2.kind, 'interaction');
  assert.equal(r2.url, `${WEB}/apps/${APP.slug}/installations/new?state=state-2`);
  assert.deepEqual(r2.context, { v: 2, phase: 'setup', reauth: true, app: APP });
  assert.equal(JSON.stringify(r2).includes('synthetic-access'), false);

  list = [installation({ permissions: { contents: 'write', metadata: 'read' } })];
  const r3 = await resume(w, 'callback', { params: { installation_id: '77' } }, r2.context, 3);
  assert.equal(r3.kind, 'interaction');
  assert.equal(r3.context.reauth, true);
  assert.equal(r3.context.installation_id, 77);
  const r4 = await resume(w, 'callback', { params: { code: 'oauth-code-2' } }, r3.context, 4);
  assert.equal(r4.kind, 'input');
  assert.deepEqual(r4.context.candidates, ['release.create']);
  assert.deepEqual(r4.screen.fields[1].options, [{ value: 'release.create', label: 'release を作る' }]);
  assert.deepEqual(await resume(w, 'input', { values: { target: 'synth-org', features: ['repo.create'] } }, r4.context, 5), { kind: 'failed', reason: 'feature_not_permitted' });
  const r5 = await resume(w, 'input', { values: { target: 'synth-org', features: ['release.create'] } }, r4.context, 5);
  assert.deepEqual(r5.credentials.features, ['release.create']);
  assert.equal(r5.kind, 'completed');
  assert.deepEqual(r5.credentials.registration, { app: APP });
  assert.equal(creates(w.calls).length, 0);

  list = [installation(), installation({ id: 78 })];
  const many = await resume(w, 'callback', { params: { code: 'oauth-code' } }, r1.context, 2);
  assert.deepEqual(many, { kind: 'failed', reason: 'verification_failed' });
  list = [installation({ permissions: { metadata: 'read' } })];
  const none = await resume(w, 'callback', { params: { code: 'oauth-code' } }, r1.context, 2);
  assert.deepEqual(none, { kind: 'failed', reason: 'permission_missing' });
});

test('照合: 別の App の installation・所有者と違う account・context の app の欠けは通さない', async () => {
  const ctx = { v: 2, phase: 'oauth', features: ['repo.create'], app: APP, installation_id: 77, code_verifier: 'v', redirect_uri: CB };
  const params = { code: 'oauth-code' };
  const key = 'GET /api/user/installations';
  const other = world(routes({ [key]: { status: 200, data: { installations: [installation({ app_slug: 'another-app' })] } } }));
  assert.deepEqual(await resume(other, 'callback', { params }, ctx, 5), { kind: 'failed', reason: 'installation_not_found' });
  const owner = world(routes({ [key]: { status: 200, data: { installations: [installation({ account: { login: 'someone-else', id: 6, type: 'User' } })] } } }));
  assert.deepEqual(await resume(owner, 'callback', { params }, ctx, 5), { kind: 'failed', reason: 'verification_failed' });
  const weak = world(routes({ [key]: { status: 200, data: { installations: [installation({ permissions: { metadata: 'read' } })] } } }));
  assert.deepEqual(await resume(weak, 'callback', { params }, ctx, 5), { kind: 'failed', reason: 'permission_missing' });

  const w = world();
  const { app, ...noApp } = ctx;
  assert.deepEqual(await resume(w, 'callback', { params }, noApp, 5), { kind: 'failed', reason: 'invalid_input' });
  assert.deepEqual(await resume(w, 'callback', { params }, { ...ctx, app: { ...APP, clientId: '' } }, 5), { kind: 'failed', reason: 'invalid_input' });
  const { installation_id, ...noId } = ctx;
  assert.deepEqual(await resume(w, 'callback', { params }, noId, 5), { kind: 'failed', reason: 'invalid_input' });
  assert.deepEqual(await resume(w, 'callback', { params: { installation_id: '77' } }, { v: 2, phase: 'setup', features: ['repo.create'] }, 4), { kind: 'failed', reason: 'invalid_input' });
  assert.deepEqual(await resume(w, 'input', { values: { target: 'synth-org' } }, { v: 2, phase: 'confirm', features: ['repo.create'], installation_id: 77, account_id: 5, target: 'synth-org', access_token: 'a', access_token_expires_at: NOW + 1, refresh_token: 'r', refresh_token_expires_at: NOW + 1 }, 6), { kind: 'failed', reason: 'invalid_input' });
  assert.equal(w.calls.length, 0);
});

test('再認可: 機能は候補から選ばせ、未選択・候補外・R3 の権限不足を拒否する（#100 5.3・6.1）', async () => {
  const full = { administration: 'write', metadata: 'read', contents: 'write' };
  let perms = full;
  const w = world(routes({ 'GET /api/user/installations': () => ({ status: 200, data: { installations: [installation({ permissions: perms })] } }) }));
  const r1 = await handleRegistration({ op: 'begin', input: {}, context: start(1), existing: { registration: { app: APP } } }, w.deps);
  const r2 = await resume(w, 'callback', { params: { code: 'oauth-code' } }, r1.context, 2);
  assert.deepEqual(r2.context.candidates, ['release.create', 'repo.create']);
  const pick = (features, ctx = r2.context) => resume(w, 'input', { values: { target: 'synth-org', ...(features === undefined ? {} : { features }) } }, ctx, 3);
  // 選ばない・知らない機能は、権限が在っても登録しない。
  for (const bad of [undefined, [], ['x'], ['repo.create', 'x'], 7]) {
    assert.deepEqual(await pick(bad), { kind: 'failed', reason: 'invalid_feature_selection' }, JSON.stringify(bad));
  }
  // 候補外の機能は、照合の要求を出す前に拒否する。
  const before = w.calls.length;
  assert.deepEqual(await pick(['repo.create'], { ...r2.context, candidates: ['release.create'] }), { kind: 'failed', reason: 'feature_not_permitted' });
  assert.equal(w.calls.length, before);
  // 候補と機能の両方を持つ context・reauth の形違いは通さない。
  assert.deepEqual(await pick(['repo.create'], { ...r2.context, features: ['repo.create'] }), { kind: 'failed', reason: 'invalid_input' });
  assert.deepEqual(await pick(['repo.create'], { ...r2.context, reauth: 'yes' }), { kind: 'failed', reason: 'invalid_input' });
  // 候補を示した後に権限が減っていたら、R3 の再照合で拒否する。
  perms = { metadata: 'read', contents: 'write' };
  assert.deepEqual(await pick(['repo.create']), { kind: 'failed', reason: 'permission_missing' });
  const one = await pick(['release.create']);
  assert.equal(one.kind, 'completed');
  assert.deepEqual(one.credentials.features, ['release.create']);
  perms = full;
  const single = await pick('repo.create');
  assert.deepEqual(single.credentials.features, ['repo.create']);
  const both = await pick(['repo.create', 'release.create']);
  assert.deepEqual(both.credentials.features, ['release.create', 'repo.create']);
  assert.deepEqual(both.credentials.registration, { app: APP });
  assert.equal(creates(w.calls).length, 0);
});

test('manifest の url: endpoints.home が無い時は manifest を組まず、web の基点で代えない', async () => {
  const w = world();
  w.deps.endpoints = { web: WEB, api: API };
  const ctx = OPERATIONS;
  assert.deepEqual(await resume(w, 'input', { values: { features: ['repo.create'] } }, ctx, 2), { kind: 'failed', reason: 'app_config_missing' });
  assert.deepEqual(await handleRegistration({ op: 'begin', input: {}, context: start(1) }, w.deps), { kind: 'failed', reason: 'app_config_missing' });
  // home を使わない経路（再認可の開始）は、home が無くても進む。
  const r1 = await handleRegistration({ op: 'begin', input: {}, context: start(1), existing: { registration: { app: APP } } }, w.deps);
  assert.equal(r1.kind, 'interaction');
  w.deps.endpoints = { web: WEB, api: API, home: 'not a url' };
  assert.deepEqual(await resume(w, 'input', { values: { features: ['repo.create'] } }, ctx, 2), { kind: 'failed', reason: 'app_config_missing' });
  assert.equal(w.calls.length, 0);
});

test('葉の入口: stdin の要求の existing を渡す。設定の resolver は無い', async () => {
  const w = world();
  const io = (req) => ({ addSecret: w.deps.addSecret, readInput: async () => JSON.stringify(req), endpoints: w.deps.endpoints, fetch: w.deps.fetch, now: w.deps.now });
  const first = await credentialRegister(io({ op: 'begin', input: {}, context: start(1) }));
  assert.equal(first.exitCode, 0);
  assert.equal(first.step.kind, 'interaction');
  assert.equal(JSON.parse(first.step.post.fields.manifest).url, HOME);
  const again = await credentialRegister(io({ op: 'begin', input: {}, context: start(1), existing: { registration: { app: APP } } }));
  assert.equal(again.step.kind, 'interaction');
  assert.equal(new URL(again.step.url).searchParams.get('client_id'), APP.clientId);
  const broken = await credentialRegister(io({ op: 'begin', input: {}, context: start(1), existing: null }));
  assert.deepEqual(broken.step, { kind: 'failed', reason: 'invalid_input' });
  const next = await credentialRegister(io({ op: 'resume', event: { type: 'input', values: { features: ['repo.create'] } }, context: OPERATIONS, start: start(2) }));
  assert.equal(next.step.kind, 'interaction');
  assert.equal(JSON.parse(next.step.post.fields.manifest).url, HOME);
  // home を渡さない注入では、manifest の url は固定の既定値（web の基点ではない）。
  const bare = await credentialRegister({ ...io({ op: 'resume', event: { type: 'input', values: { features: ['repo.create'] } }, context: OPERATIONS, start: start(2) }), endpoints: { web: WEB, api: API } });
  assert.equal(JSON.parse(bare.step.post.fields.manifest).url, 'https://github.com/agent-hand/superbash');
  assert.equal(new URL(bare.step.url).origin, new URL(WEB).origin);
  assert.equal(w.calls.length, 0);
});
