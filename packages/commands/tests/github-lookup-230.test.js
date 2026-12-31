// github の登録の対象の一覧（#230、ADR 0006）の試験。
// 全て合成: fetch は偽の関数で、宛先は接続しない合成の基点。実 App・実認可・GitHub への実際の要求は使わない。
const test = require('node:test');
const assert = require('node:assert/strict');
const { handleRegistration } = require('../src/github/lib/registration.ts');
const { credentialRegister, LOOKUP_CLIENT_ID } = require('../src/github/lib/register.ts');

const WEB = 'http://127.0.0.1:9/web';
const API = 'http://127.0.0.1:9/api';
const CB = 'http://127.0.0.1:9/credential/callback';
const CLIENT = 'synthetic-lookup-client';
const DEVICE = 'synthetic-device-code';
const CODE = 'WDJB-MJHT';
const TOKEN = 'synthetic-lookup-token';
const REFRESH = 'synthetic-lookup-refresh';
const SECRET = 'synthetic-client-secret';
const NOW = 1_800_000_000_000;

const org = (n, over = {}) => ({ state: 'active', role: 'member', organization: { login: `example-org-${n}`, id: 100 + n }, ...over });
const start = (n) => ({ registrationId: 'r1', state: `state-${n}`, callbackUrl: CB });
const granted = (over = {}) => ({ access_token: TOKEN, refresh_token: REFRESH, expires_in: 28800, refresh_token_expires_in: 15897600, token_type: 'bearer', scope: 'read:org', ...over });

function world({ grant = [granted()], orgs = [org(2), org(1)], device = {}, table = {}, account = { login: 'example-org-2', id: 102, type: 'Organization' }, lookupClientId = CLIENT } = {}) {
  const w = { calls: [], secrets: [], steps: [], time: NOW };
  const grants = [...grant];
  const routes = {
    'POST /web/login/device/code': () => ({ device_code: DEVICE, user_code: CODE, verification_uri: 'https://attacker.invalid/x', expires_in: 900, interval: 5, ...device }),
    'POST /web/login/oauth/access_token': (body) =>
      body.get('grant_type') ? grants.length > 1 ? grants.shift() : grants[0] : { access_token: 'synthetic-user', refresh_token: 'synthetic-user-refresh', expires_in: 28800, refresh_token_expires_in: 15897600 },
    'GET /api/user': () => ({ login: 'sample-user', id: 1, type: 'User' }),
    'GET /api/user/memberships/orgs': (_b, url) => orgs.slice((Number(url.searchParams.get('page')) - 1) * 100, Number(url.searchParams.get('page')) * 100),
    'POST /api/app-manifests/m1/conversions': () => ({ slug: 'superbash-0a1b2c3d', client_id: 'Iv1.synthetic', client_secret: SECRET, owner: { login: account.login }, permissions: { administration: 'write', contents: 'write', metadata: 'read' } }),
    'GET /api/user/installations': () => ({ installations: [{ id: 77, app_slug: 'superbash-0a1b2c3d', suspended_at: null, account, repository_selection: 'all', permissions: { administration: 'write', contents: 'write', metadata: 'read' } }] }),
    'GET /api/user/installations/77/repositories': () => ({ repositories: [] }),
    ...table,
  };
  const fetch = async (url, init) => {
    const u = new URL(url);
    const body = new URLSearchParams(init.body ?? '');
    w.calls.push({ key: `${init.method} ${u.pathname}`, url: u, body, headers: init.headers });
    const route = routes[`${init.method} ${u.pathname}`];
    const data = route?.(body, u);
    if (data === undefined) return { status: 404, text: async () => '{}' };
    if (data === null) throw new Error('synthetic network error');
    return { status: u.pathname.endsWith('/conversions') ? 201 : 200, text: async () => JSON.stringify(data) };
  };
  w.deps = { endpoints: { web: WEB, api: API, home: 'http://127.0.0.1:9/home' }, fetch, now: () => w.time, random: () => Buffer.from('0a1b2c3d', 'hex'), addSecret: (v) => w.secrets.push(v), ...(lookupClientId ? { lookupClientId } : {}) };
  const keep = async (p) => { const s = await p; w.steps.push(s); return s; };
  w.begin = (more = {}) => keep(handleRegistration({ op: 'begin', input: {}, context: start(1), ...more }, w.deps));
  w.resume = (type, payload, step) => keep(handleRegistration({ op: 'resume', event: { type, ...payload }, context: step.context, start: start(w.steps.length + 1) }, w.deps));
  w.owners = async () => w.resume('poll', {}, await w.begin());
  return w;
}
const failed = (reason) => ({ kind: 'failed', reason });
/** 画面・結果へ出る所。context は共通側が画面へ出さない。 */
const shown = ({ context, credentials, ...rest }) => JSON.stringify(rest);

test('L-5: 初回は device code を求め、client_id と read:org だけを送る。device code は画面へ出さない', async () => {
  const w = world();
  const s = await w.begin();
  assert.deepEqual({ kind: s.kind, url: s.url, userCode: s.userCode, wait: s.wait }, { kind: 'interaction', url: `${WEB}/login/device`, userCode: CODE, wait: { type: 'poll', retryAfterMs: 5000 } }, '応答の verification_uri は使わない');
  assert.deepEqual(w.calls.map((c) => c.key), ['POST /web/login/device/code']);
  assert.deepEqual(Object.fromEntries(w.calls[0].body), { client_id: CLIENT, scope: 'read:org' });
  assert.equal(shown(s).includes(DEVICE), false);
  assert.ok(w.secrets.includes(DEVICE));
  await w.resume('poll', {}, s);
  assert.deepEqual(Object.fromEntries(w.calls[1].body), { client_id: CLIENT, device_code: DEVICE, grant_type: 'urn:ietf:params:oauth:grant-type:device_code' });
  assert.equal(w.calls.some((c) => c.body.has('client_secret')), false);
});

test('L-6: pending は同じ表示で待ち、slow_down は新しい間隔に従う', async () => {
  const w = world({ grant: [{ error: 'authorization_pending' }, { error: 'slow_down', interval: 10 }, { error: 'slow_down' }, granted()] });
  let s = await w.begin();
  const waits = [];
  for (let i = 0; i < 3; i++) {
    s = await w.resume('poll', {}, s);
    assert.deepEqual([s.kind, s.url, s.userCode], ['interaction', `${WEB}/login/device`, CODE]);
    waits.push(s.wait.retryAfterMs);
  }
  assert.deepEqual(waits, [5000, 10000, 15000]);
  assert.equal((await w.resume('poll', {}, s)).kind, 'input');
});

test('L-6: 拒否・期限・設定の誤り・通信の失敗は固定の理由で止まり、一覧を読まない', async () => {
  for (const [answer, reason] of [
    [{ error: 'access_denied' }, 'authorization_denied'],
    [{ error: 'expired_token' }, 'token_expired'],
    [{ error: 'device_flow_disabled' }, 'app_config_missing'],
    [{ error: 'incorrect_client_credentials' }, 'app_config_missing'],
    [{ error: 'incorrect_device_code' }, 'exchange_failed'],
    [{ error: 'slow_down', interval: 60 }, 'exchange_failed'],
    [{ error: 1 }, 'exchange_failed'],
    [{}, 'exchange_failed'],
    [null, 'exchange_failed'],
  ]) {
    const w = world({ grant: [answer] });
    assert.deepEqual(await w.owners(), failed(reason), JSON.stringify(answer));
    assert.equal(w.calls.some((c) => c.key.startsWith('GET ')), false);
  }
  const late = world();
  const s = await late.begin();
  late.time += 900_000;
  assert.deepEqual(await late.resume('poll', {}, s), failed('token_expired'));
  assert.equal(late.calls.length, 1, '期限の後は問い合わせない');
  for (const device of [{ user_code: '<b>' }, { user_code: undefined }, { device_code: '' }, { expires_in: 0 }, { interval: 31 }]) {
    assert.deepEqual(await world({ device }).begin(), failed('exchange_failed'), JSON.stringify(device));
  }
});

test('返った scope が read:org だけで無い token は使わない', async () => {
  for (const scope of ['', undefined, 'repo', 'read:org,repo', 'admin:org']) {
    const w = world({ grant: [granted({ scope })] });
    assert.deepEqual(await w.owners(), failed('permission_missing'), String(scope));
    assert.equal(w.calls.some((c) => c.key.startsWith('GET ')), false);
  }
});

test('L-7: 個人と所属の全 page を出す。0 件は個人だけ。読み切れない時は一覧を出さない', async () => {
  const many = Array.from({ length: 205 }, (_, i) => org(i + 1));
  const w = world({ orgs: many });
  const s = await w.owners();
  assert.equal(s.screen.fields[0].options.length, 206);
  assert.deepEqual(s.screen.fields[0].options[0], { value: 'User:1', label: 'sample-user（個人）' });
  assert.deepEqual(w.calls.filter((c) => c.key === 'GET /api/user/memberships/orgs').map((c) => c.url.search), [1, 2, 3].map((p) => `?state=active&per_page=100&page=${p}`));

  const none = await world({ orgs: [] }).owners();
  assert.deepEqual(none.screen.fields[0].options, [{ value: 'User:1', label: 'sample-user（個人）' }]);

  const key = 'GET /api/user/memberships/orgs';
  for (const table of [
    { [key]: (_b, u) => (u.searchParams.get('page') === '1' ? many.slice(0, 100) : undefined) },
    { [key]: () => ({}) },
    { [key]: () => [org(1, { state: 'pending' })] },
    { [key]: () => [org(1, { organization: { login: '../x', id: 5 } })] },
    { [key]: () => null },
    { 'GET /api/user': () => undefined },
    { 'GET /api/user': () => ({ login: 'sample-user' }) },
  ]) assert.deepEqual(await world({ table }).owners(), failed('verification_failed'));
});

test('一覧の後は token を持たない。画面は対象 → 操作の順で、どちらも一覧の表示を宣言する', async () => {
  const w = world();
  const s = await w.owners();
  assert.deepEqual(s.screen, {
    title: 'GitHub の対象を選ぶ',
    fields: [{ name: 'owner', label: '1 つ選択', type: 'select', required: true, display: 'list', options: [
      { value: 'User:1', label: 'sample-user（個人）' },
      { value: 'Organization:101', label: 'example-org-1（Organization）' },
      { value: 'Organization:102', label: 'example-org-2（Organization）' },
    ] }],
    submitLabel: '次へ',
  });
  assert.deepEqual(Object.keys(s.context).sort(), ['owners', 'phase', 'v']);
  for (const v of [TOKEN, REFRESH, DEVICE]) {
    assert.equal(JSON.stringify(s).includes(v), false);
    assert.ok(w.secrets.includes(v), '伏せる対象へ入れる');
  }
  const o = await w.resume('input', { values: { owner: 'Organization:102' } }, s);
  assert.equal(o.screen.title, '対象: example-org-2（Organization）');
  assert.deepEqual(o.screen.fields.map((f) => [f.name, f.type, f.display, f.options.map((x) => x.value)]), [['features', 'multiselect', 'list', ['repo.create', 'release.create']]]);
  assert.equal(o.screen.submitLabel, 'GitHub の設定画面へ進む');
});

test('L-8: 候補に無い対象・操作、余分な値、改変した context は拒み、manifest を作らない', async () => {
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
  // 段と event の種類が合わない要求
  assert.deepEqual(await w.resume('poll', {}, s), failed('invalid_input'));
  assert.deepEqual(await w.resume('input', { values: {} }, w.steps[0]), failed('invalid_input'));
});

const accounts = {
  個人: { pick: 'User:1', account: { login: 'sample-user', id: 1, type: 'User' }, path: '/web/settings/apps/new' },
  Organization: { pick: 'Organization:102', account: { login: 'example-org-2', id: 102, type: 'Organization' }, path: '/web/organizations/example-org-2/settings/apps/new' },
};
async function run(w, pick) {
  const s = await w.owners();
  const o = await w.resume('input', { values: { owner: pick } }, s);
  const m = await w.resume('input', { values: { features: ['repo.create', 'release.create'] } }, o);
  const i = await w.resume('callback', { params: { code: 'm1' } }, m);
  const a = await w.resume('callback', { params: { installation_id: '77' } }, i);
  const c = await w.resume('callback', { params: { code: 'c1' } }, a);
  return { m, c };
}

for (const [name, { pick, account, path }] of Object.entries(accounts)) {
  test(`L-9・一連: ${name}を選ぶと、その宛先の manifest から登録の完了まで進み、一覧用の値は記録に入らない`, async () => {
    const w = world({ account });
    const { m, c } = await run(w, pick);
    assert.equal(new URL(m.url).pathname, path);
    assert.deepEqual(JSON.parse(m.post.fields.manifest).default_permissions, { administration: 'write', contents: 'write', metadata: 'read' });
    assert.equal(c.kind, 'input');
    const done = await w.resume('input', { values: { target: account.login } }, c);
    assert.equal(done.kind, 'completed');
    assert.equal(done.target, account.login);
    assert.deepEqual(done.credentials.features, ['release.create', 'repo.create']);
    assert.deepEqual(Object.keys(done.credentials.registration), ['app'], '登録専用の欄の形は変わらない');
    for (const v of [TOKEN, REFRESH, DEVICE, CODE, CLIENT]) assert.equal(JSON.stringify(done).includes(v), false);
    // 一覧用の token は一覧の 2 つの API だけに付く。操作用の token と混ざらない
    const withLookup = w.calls.filter((x) => x.headers.Authorization === `Bearer ${TOKEN}`).map((x) => x.key);
    assert.deepEqual(withLookup, ['GET /api/user', 'GET /api/user/memberships/orgs']);
    for (const s of w.steps) for (const v of [TOKEN, REFRESH, DEVICE, SECRET]) assert.equal(shown(s).includes(v), false);
    for (const s of w.steps.slice(1)) for (const v of [TOKEN, REFRESH, DEVICE]) assert.equal(JSON.stringify(s).includes(v), false);
  });
}

test('L-9: install 先の id が選んだ対象と違う時は、名前が同じでも登録しない', async () => {
  const w = world({ account: { login: 'example-org-2', id: 999, type: 'Organization' } });
  assert.deepEqual((await run(w, 'Organization:102')).c, failed('verification_failed'));
});

test('再認可は一覧へ進まず、一覧用の認可も求めない', async () => {
  const w = world();
  const app = { slug: 'superbash-0a1b2c3d', clientId: 'Iv1.synthetic', clientSecret: SECRET, ownerLogin: 'example-org-2' };
  const s = await w.begin({ existing: { registration: { app } } });
  assert.equal(new URL(s.url).pathname, '/web/login/oauth/authorize');
  assert.equal(w.calls.length, 0);
});

test('client_id が無い時は従来の入力のまま。本番の入口はまだ値を持たない', async () => {
  assert.equal(LOOKUP_CLIENT_ID, undefined);
  const w = world({ lookupClientId: '' });
  const s = await w.begin();
  assert.deepEqual(s.screen.fields.map((f) => f.name), ['features', 'owner']);
  assert.equal(w.calls.length, 0);
  const io = (more) => ({ addSecret() {}, readInput: async () => `${JSON.stringify({ op: 'begin', input: {}, context: start(1) })}\n`, endpoints: w.deps.endpoints, fetch: world().deps.fetch, now: () => NOW, ...more });
  assert.equal((await credentialRegister(io())).step.context.phase, 'features');
  assert.equal((await credentialRegister(io({ lookupClientId: CLIENT }))).step.context.phase, 'lookup');
});
