// github の登録の対象の一覧と、一覧用の App（#230、ADR 0006）の試験。
// 全て合成: fetch は偽の関数で、宛先は接続しない合成の基点。実 App・実認可・GitHub への実際の要求は使わない。
const test = require('node:test');
const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const { handleRegistration } = require('../src/github/lib/registration.ts');

const WEB = 'http://127.0.0.1:9/web';
const API = 'http://127.0.0.1:9/api';
const CB = 'http://127.0.0.1:9/credential/callback';
const LIST = { slug: 'superbash-list-0a1b2c3d', clientId: 'Iv1.synthetic-list', clientSecret: 'synthetic-list-secret' };
const OP = { slug: 'superbash-0a1b2c3d', clientId: 'Iv1.synthetic-op', clientSecret: 'synthetic-op-secret' };
const TOKEN = 'synthetic-list-token';
const REFRESH = 'synthetic-list-refresh';
const OP_TOKEN = 'synthetic-op-token';
const PEM = 'SYNTHETIC-PEM';
const HOOK = 'synthetic-webhook-secret';
const BASIC = Buffer.from(`${LIST.clientId}:${LIST.clientSecret}`).toString('base64');
const NOW = 1_800_000_000_000;
const GRANT = `DELETE /api/applications/${LIST.clientId}/grant`;
const ORGS = 'GET /api/user/memberships/orgs';

const org = (n, over = {}) => ({ state: 'active', role: 'member', organization: { login: `example-org-${n}`, id: 100 + n }, ...over });
const start = (n) => ({ registrationId: 'r1', state: `state-${n}`, callbackUrl: CB });
const expiring = { expires_in: 28800, refresh_token_expires_in: 15897600 };
const conversion = (app, login, permissions) => ({ slug: app.slug, client_id: app.clientId, client_secret: app.clientSecret, pem: PEM, webhook_secret: HOOK, owner: { login }, permissions });

function world({ orgs = [org(2), org(1)], account = { login: 'example-org-2', id: 102, type: 'Organization' }, table = {} } = {}) {
  const w = { calls: [], secrets: [], steps: [] };
  const permissions = { administration: 'write', contents: 'write', metadata: 'read' };
  const routes = {
    'POST /api/app-manifests/list-code/conversions': () => [201, conversion(LIST, 'sample-user', {})],
    'POST /api/app-manifests/op-code/conversions': () => [201, conversion(OP, account.login, permissions)],
    'POST /web/login/oauth/access_token': (c) =>
      c.form.get('client_id') === LIST.clientId ? [200, { access_token: TOKEN, refresh_token: REFRESH, scope: '', ...expiring }] : [200, { access_token: OP_TOKEN, refresh_token: 'synthetic-op-refresh', ...expiring }],
    'GET /api/user': () => [200, { login: 'sample-user', id: 1, type: 'User' }],
    [ORGS]: (c) => [200, orgs.slice((Number(c.url.searchParams.get('page')) - 1) * 100, Number(c.url.searchParams.get('page')) * 100)],
    [GRANT]: () => [204],
    'GET /api/user/installations': () => [200, { installations: [{ id: 77, app_slug: OP.slug, suspended_at: null, account, repository_selection: 'all', permissions }] }],
    'GET /api/user/installations/77/repositories': () => [200, { repositories: [] }],
    ...table,
  };
  const fetch = async (url, init) => {
    const u = new URL(url);
    const c = { key: `${init.method} ${u.pathname}`, url: u, headers: init.headers, body: init.body, form: new URLSearchParams(init.body ?? '') };
    w.calls.push(c);
    const [status, data] = routes[c.key]?.(c) ?? [404, {}];
    if (status === 0) throw new Error('synthetic network error');
    return { status, text: async () => (data === undefined ? '' : JSON.stringify(data)) };
  };
  const deps = { endpoints: { web: WEB, api: API, home: 'http://127.0.0.1:9/home' }, fetch, now: () => NOW, random: () => Buffer.from('0a1b2c3d', 'hex'), addSecret: (v) => w.secrets.push(v) };
  const keep = async (p) => { const s = await p; w.steps.push(s); return s; };
  w.keys = () => w.calls.map((c) => c.key);
  w.begin = (more = {}) => keep(handleRegistration({ op: 'begin', input: {}, context: start(1), ...more }, deps));
  w.resume = (type, payload, step) => keep(handleRegistration({ op: 'resume', event: { type, ...payload }, context: step.context, start: start(w.steps.length + 1) }, deps));
  w.saved = { existing: { registration: { discovery: LIST } } };
  /** 一覧用の App を保存済みとして、それを使うと選び、認可の画面まで。 */
  w.reuse = async () => w.resume('input', { values: { app: 'reuse' } }, await w.begin(w.saved));
  /** 続けて一覧の画面まで。 */
  w.owners = async () => w.resume('callback', { params: { code: 'c-list' } }, await w.reuse());
  /** 対象と操作を選び、登録の完了まで。 */
  w.finish = async (owners, pick, account) => {
    const o = await w.resume('input', { values: { owner: pick } }, owners);
    const m = await w.resume('input', { values: { features: ['repo.create', 'release.create'] } }, o);
    const i = await w.resume('callback', { params: { code: 'op-code' } }, m);
    const a = await w.resume('callback', { params: { installation_id: '77' } }, i);
    const c = await w.resume('callback', { params: { code: 'c-op' } }, a);
    return { m, c, done: c.kind === 'input' ? await w.resume('input', { values: { target: account.login } }, c) : c };
  };
  return w;
}
const failed = (reason) => ({ kind: 'failed', reason });
/** 画面・結果へ出る所。context・registration は共通側が画面へ出さない。 */
const shown = ({ context, credentials, registration, ...rest }) => JSON.stringify(rest);

test('初めての登録: 個人の所有・非公開・権限なしの一覧用の App を作り、その設定だけを直ぐ保存へ渡して認可へ進む', async () => {
  const w = world();
  const s1 = await w.begin();
  assert.equal(s1.url, `${WEB}/settings/apps/new?state=state-1`);
  const m = JSON.parse(s1.post.fields.manifest);
  assert.deepEqual([m.name, m.public, m.default_permissions, m.callback_urls], ['superbash-list-0a1b2c3d', false, {}, [CB]]);
  assert.equal(s1.registration, undefined, 'App が出来る前は保存しない');
  assert.equal(w.calls.length, 0);

  const s2 = await w.resume('callback', { params: { code: 'list-code' } }, s1);
  assert.deepEqual(s2.registration, { discovery: LIST }, 'pem・webhook secret・所有者は入れない');
  const u = new URL(s2.url);
  assert.equal(u.pathname, '/web/login/oauth/authorize');
  assert.equal(u.searchParams.get('client_id'), LIST.clientId);
  assert.equal(u.searchParams.get('state'), 'state-2');
  assert.equal(s2.url.includes('installations'), false, 'install はしない');
  for (const v of [LIST.clientSecret, PEM, HOOK]) {
    assert.equal(shown(s2).includes(v), false);
    assert.ok(w.secrets.includes(v));
  }
  assert.equal(JSON.stringify(s2).includes(PEM) || JSON.stringify(s2).includes(HOOK), false);

  const s3 = await w.resume('callback', { params: { code: 'c-list' } }, s2);
  assert.equal(s3.kind, 'input');
  const form = w.calls.find((c) => c.key === 'POST /web/login/oauth/access_token').form;
  assert.equal(u.searchParams.get('code_challenge'), crypto.createHash('sha256').update(form.get('code_verifier')).digest('base64url'));
});

test('やり直し: 保存済みの一覧用の App を使い、App を作らない。続く step は保存を求めない', async () => {
  const w = world();
  const s = await w.owners();
  assert.equal(s.kind, 'input');
  assert.deepEqual(w.steps[0].screen.fields[0].options.map((x) => x.value), ['reuse', 'recreate']);
  assert.equal(new URL(w.steps[1].url).searchParams.get('client_id'), LIST.clientId);
  for (const x of w.steps) assert.equal(shown(x).includes(LIST.clientSecret), false);
  assert.equal(w.keys().some((k) => k.includes('app-manifests')), false);
  assert.equal(w.steps.some((x) => x.post || x.registration), false);
});

test('一覧を読んだ直ぐ後に認可を取り消し、token を画面・context・保存へ入れない', async () => {
  const w = world();
  const s = await w.owners();
  assert.deepEqual(w.keys(), ['POST /web/login/oauth/access_token', 'GET /api/user', ORGS, GRANT]);
  const d = w.calls.at(-1);
  assert.equal(d.headers.Authorization, `Basic ${BASIC}`);
  assert.deepEqual(JSON.parse(d.body), { access_token: TOKEN });
  for (const v of [TOKEN, REFRESH]) assert.equal(JSON.stringify(s).includes(v), false);
  for (const v of [TOKEN, REFRESH, BASIC, LIST.clientSecret]) assert.ok(w.secrets.includes(v), '伏せる対象へ入れる');
  assert.deepEqual(s.screen, {
    title: 'GitHub の対象を選ぶ',
    fields: [{ name: 'owner', label: '1 つ選択', type: 'select', required: true, display: 'list', options: [
      { value: 'User:1', label: 'sample-user（個人）' },
      { value: 'Organization:101', label: 'example-org-1（Organization）' },
      { value: 'Organization:102', label: 'example-org-2（Organization）' },
    ] }],
    submitLabel: '次へ',
  });
  const o = await w.resume('input', { values: { owner: 'Organization:102' } }, s);
  assert.equal(o.screen.title, '対象: example-org-2（Organization）');
  assert.deepEqual(o.screen.fields.map((f) => [f.name, f.type, f.display, f.options.map((x) => x.value)]), [['features', 'multiselect', 'list', ['repo.create', 'release.create']]]);
  assert.equal(o.screen.submitLabel, 'GitHub の設定画面へ進む');
});

test('取消は 3 回まで試し、出来なければ一覧を出さずに止める', async () => {
  for (const [answers, ok] of [[[500, 204], true], [[0, 500, 204], true], [[500, 500, 500], false], [[401, 404, 0], false]]) {
    const left = [...answers];
    const w = world({ table: { [GRANT]: () => [left.shift()] } });
    const s = await w.owners();
    if (ok) assert.equal(s.kind, 'input');
    else assert.deepEqual(s, failed('verification_failed'));
    assert.equal(w.keys().filter((k) => k === GRANT).length, answers.length);
  }
});

test('一覧は全 page を出す。0 件は個人だけ。読み切れない時も認可を取り消してから止める', async () => {
  const many = Array.from({ length: 205 }, (_, i) => org(i + 1));
  const w = world({ orgs: many });
  assert.equal((await w.owners()).screen.fields[0].options.length, 206);
  assert.deepEqual(w.calls.filter((c) => c.key === ORGS).map((c) => c.url.search), [1, 2, 3].map((p) => `?state=active&per_page=100&page=${p}`));
  assert.deepEqual((await world({ orgs: [] }).owners()).screen.fields[0].options, [{ value: 'User:1', label: 'sample-user（個人）' }]);
  for (const table of [
    { [ORGS]: (c) => (c.url.searchParams.get('page') === '1' ? [200, many.slice(0, 100)] : [500, {}]) },
    { [ORGS]: () => [200, {}] },
    { [ORGS]: () => [403, []] },
    { [ORGS]: () => [200, [org(1, { state: 'pending' })]] },
    { [ORGS]: () => [200, [org(1, { organization: { login: '../x', id: 5 } })]] },
    { [ORGS]: () => [0] },
    { 'GET /api/user': () => [401, {}] },
    { 'GET /api/user': () => [200, { login: 'sample-user' }] },
  ]) {
    const x = world({ table });
    assert.deepEqual(await x.owners(), failed('verification_failed'));
    assert.equal(x.keys().at(-1), GRANT, '取り消してから止まる');
  }
});

test('一覧用の App の作成・認可の失敗は固定の理由で止まり、一覧を読まない', async () => {
  const w = world();
  const s1 = await w.begin();
  assert.deepEqual(await w.resume('callback', { params: {} }, s1), failed('callback_invalid'));
  assert.deepEqual(await w.resume('callback', { params: { code: 'unknown' } }, s1), failed('exchange_failed'));
  const s2 = await w.reuse();
  assert.deepEqual(await w.resume('callback', { params: { error: 'access_denied' } }, s2), failed('authorization_denied'));
  assert.deepEqual(await w.resume('callback', { params: {} }, s2), failed('callback_invalid'));
  assert.deepEqual(await w.resume('callback', { params: { code: 'x' } }, { context: { ...s2.context, discovery: { slug: 'a/b' } } }), failed('invalid_input'));
  const bad = world({ table: { 'POST /web/login/oauth/access_token': () => [200, { error: 'bad_verification_code' }] } });
  assert.deepEqual(await bad.owners(), failed('exchange_failed'));
  assert.equal([...w.keys(), ...bad.keys()].some((k) => k.startsWith('GET ') || k.startsWith('DELETE ')), false);
});

test('一覧用の App が GitHub で消された時: 理由を示して選ばせ、作り直すのは利用者が選んだ時だけ', async () => {
  for (const answer of [[200, { error: 'incorrect_client_credentials' }], [404, {}]]) {
    const w = world({ table: { 'POST /web/login/oauth/access_token': () => answer } });
    const s = await w.owners();
    assert.equal(s.kind, 'input');
    assert.match(s.screen.title, /使えない/);
    assert.equal(shown(s).includes(LIST.clientSecret), false);
    assert.deepEqual(w.keys(), ['POST /web/login/oauth/access_token'], '自動で試し直さない・App を作らない');
    assert.equal(w.steps.some((x) => x.post || x.registration), false);
    const form = await w.resume('input', { values: { app: 'recreate' } }, s);
    assert.equal(new URL(form.url).pathname, '/web/settings/apps/new');
    assert.equal(form.registration, undefined, '新しい App が出来るまで、保存済みの設定を替えない');
    assert.deepEqual((await w.resume('callback', { params: { code: 'list-code' } }, form)).registration, { discovery: LIST });
  }
  const w = world();
  const c = await w.begin(w.saved);
  for (const values of [{}, { app: '' }, { app: 'x' }, { app: 'reuse', y: 1 }]) assert.deepEqual(await w.resume('input', { values }, c), failed('invalid_input'));
  assert.equal(w.calls.length, 0);
});

test('保存済みの値の形が違う時は止まり、App を作らない', async () => {
  const app = { ...OP, ownerLogin: 'example-org-2' };
  for (const registration of [{ discovery: null }, { discovery: { ...LIST, clientSecret: '' } }, { discovery: { ...LIST, slug: '../x' } }, { app, discovery: {} }]) {
    const w = world();
    assert.deepEqual(await w.begin({ existing: { registration } }), failed('invalid_input'), JSON.stringify(registration));
    assert.equal(w.calls.length, 0);
  }
});

test('候補に無い対象・操作、余分な値、改変した context は拒み、操作用の App を作らない', async () => {
  const w = world();
  const s = await w.owners();
  for (const owner of [undefined, '', 'Organization:999', 'User:101', 'example-org-1', ['User:1']]) {
    assert.deepEqual(await w.resume('input', { values: { owner } }, s), failed('invalid_target_selection'), String(owner));
  }
  assert.deepEqual(await w.resume('input', { values: { owner: 'User:1', x: '1' } }, s), failed('invalid_input'));
  assert.deepEqual(await w.resume('input', { values: { owner: 'User:1' } }, { context: { ...s.context, owners: [{ type: 'User', id: 1, login: '../x' }] } }), failed('invalid_input'));
  const o = await w.resume('input', { values: { owner: 'User:1' } }, s);
  for (const features of [undefined, [], ['repo.delete']]) assert.deepEqual(await w.resume('input', { values: { features } }, o), failed('invalid_feature_selection'));
  assert.deepEqual(await w.resume('input', { values: { features: ['repo.create'], owner: 'example-org-1' } }, o), failed('invalid_input'));
  assert.equal(w.steps.some((x) => x.post), false);
  assert.deepEqual(await w.resume('callback', { params: { code: 'c-list' } }, s), failed('invalid_input'), '段と event の種類が合わない');
});

for (const [name, pick, account, path] of [
  ['個人', 'User:1', { login: 'sample-user', id: 1, type: 'User' }, '/web/settings/apps/new'],
  ['Organization', 'Organization:102', { login: 'example-org-2', id: 102, type: 'Organization' }, '/web/organizations/example-org-2/settings/apps/new'],
]) {
  test(`一連: 初めての登録から、${name}を選んで完了まで。操作用の App は対象の所有・最小の権限で、2 つの App の値は混ざらない`, async () => {
    const w = world({ account });
    const s2 = await w.resume('callback', { params: { code: 'list-code' } }, await w.begin());
    const owners = await w.resume('callback', { params: { code: 'c-list' } }, s2);
    const { m, done } = await w.finish(owners, pick, account);
    assert.equal(new URL(m.url).pathname, path);
    const manifest = JSON.parse(m.post.fields.manifest);
    assert.deepEqual([manifest.public, manifest.default_permissions], [false, { administration: 'write', contents: 'write', metadata: 'read' }]);
    assert.equal(done.kind, 'completed');
    assert.equal(done.target, account.login);
    assert.equal(done.credentials.accessToken, OP_TOKEN);
    assert.deepEqual(done.credentials.registration, { app: { ...OP, ownerLogin: account.login }, discovery: LIST });
    const { registration, ...usable } = done.credentials;
    for (const v of [TOKEN, REFRESH, LIST.clientId, LIST.clientSecret, OP.clientSecret]) assert.equal(JSON.stringify(usable).includes(v), false, '通常の実行へ渡る値に無い');
    assert.equal(JSON.stringify(done).includes(TOKEN), false);
    const withList = w.calls.filter((c) => c.headers.Authorization === `Bearer ${TOKEN}`).map((c) => c.key);
    assert.deepEqual(withList, ['GET /api/user', ORGS]);
    for (const s of w.steps) for (const v of [TOKEN, REFRESH, LIST.clientSecret, OP.clientSecret, OP_TOKEN]) assert.equal(shown(s).includes(v), false);
    assert.equal(w.steps.filter((s) => s.registration).length, 1, '途中保存は一覧用の App を作った時の 1 回だけ');
  });
}

test('install 先の id が選んだ対象と違う時は、名前が同じでも登録しない', async () => {
  const account = { login: 'example-org-2', id: 999, type: 'Organization' };
  const w = world({ account });
  assert.deepEqual((await w.finish(await w.owners(), 'Organization:102', account)).done, failed('verification_failed'));
});

test('再認可: 一覧へ進まず、App も作らない。一覧用の App の設定は同じ値で残す', async () => {
  const account = { login: 'example-org-2', id: 102, type: 'Organization' };
  const app = { ...OP, ownerLogin: 'example-org-2' };
  for (const registration of [{ app, discovery: LIST }, { app }]) {
    const w = world({ account });
    const s = await w.begin({ existing: { registration } });
    assert.equal(new URL(s.url).searchParams.get('client_id'), OP.clientId);
    const c = await w.resume('callback', { params: { code: 'c-op' } }, s);
    const done = await w.resume('input', { values: { target: 'example-org-2', features: ['repo.create'] } }, c);
    assert.deepEqual(done.credentials.registration, registration);
    assert.equal(w.keys().some((k) => k === ORGS || k === GRANT || k.includes('app-manifests')), false);
    assert.equal(w.steps.some((x) => x.registration), false);
  }
});
