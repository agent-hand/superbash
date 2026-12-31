'use strict';
// GitHub App Manifest flow の初回の経路。合成の call だけを使い、接続しない。

const assert = require('node:assert/strict');
const test = require('node:test');

const m = require('../src/github/lib/manifest.ts');

const WEB = 'http://127.0.0.1:9';
const API = 'http://127.0.0.1:9';
const VER = '2022-11-28';
const PEM = 'PEM-MARKER-XYZ';

function recorder(next) {
  const calls = [];
  const call = async (url, init) => {
    calls.push({ url, init });
    return typeof next === 'function' ? next() : next;
  };
  return { calls, call };
}

function okData(over = {}) {
  return {
    status: 201,
    data: {
      slug: 'superbash-abcd',
      client_id: 'cid-1',
      client_secret: 'csecret-1',
      pem: PEM,
      webhook_secret: 'whsec-1',
      owner: { login: 'octo' },
      permissions: { contents: 'write', metadata: 'read', administration: 'admin' },
      html_url: 'not-returned',
      ...over,
    },
  };
}

test('名前は superbash- と 8 桁 hex で、34 文字以内', () => {
  const name = m.manifestName();
  assert.match(name, /^superbash-[0-9a-f]{8}$/);
  assert.ok(name.length <= 34);
  const fixed = m.manifestName(() => Buffer.from('a1b2c3d4', 'hex'));
  assert.equal(fixed, 'superbash-a1b2c3d4');
  assert.ok(fixed.length <= 34);
});

test('ownerOf の境界', () => {
  assert.deepEqual(m.ownerOf(undefined), { org: null });
  assert.deepEqual(m.ownerOf(''), { org: null });
  assert.deepEqual(m.ownerOf('a'), { org: 'a' });
  assert.deepEqual(m.ownerOf('A'), { org: 'A' });
  assert.deepEqual(m.ownerOf('1abc'), { org: '1abc' });
  assert.deepEqual(m.ownerOf('ab-c'), { org: 'ab-c' });
  assert.deepEqual(m.ownerOf('a-'), { org: 'a-' });
  const max = 'a' + 'b'.repeat(38);
  assert.equal(max.length, 39);
  assert.deepEqual(m.ownerOf(max), { org: max });
  assert.equal(m.ownerOf('a' + 'b'.repeat(39)), undefined);
  assert.equal(m.ownerOf('-ab'), undefined);
  assert.equal(m.ownerOf('a/b'), undefined);
  assert.equal(m.ownerOf('a b'), undefined);
  assert.equal(m.ownerOf('a_b'), undefined);
  assert.equal(m.ownerOf('a.b'), undefined);
  assert.equal(m.ownerOf('  '), undefined);
  assert.equal(m.ownerOf(null), undefined);
  assert.equal(m.ownerOf(1), undefined);
  assert.equal(m.ownerOf({}), undefined);
  assert.equal(m.ownerOf(['octo']), undefined);
});

test('manifest の欄はちょうど 8 つで、callback は 3 か所同じ', () => {
  const cb = `${WEB}/cb`;
  const permissions = { contents: 'write', metadata: 'read' };
  const built = m.buildManifest({ name: 'superbash-a1b2c3d4', url: WEB, callbackUrl: cb, permissions });
  assert.deepEqual(Object.keys(built).sort(), [
    'callback_urls',
    'default_permissions',
    'name',
    'public',
    'redirect_url',
    'request_oauth_on_install',
    'setup_url',
    'url',
  ]);
  assert.equal(Object.keys(built).length, 8);
  assert.equal(built.redirect_url, cb);
  assert.deepEqual(built.callback_urls, [cb]);
  assert.equal(built.setup_url, cb);
  assert.equal(built.request_oauth_on_install, false);
  assert.equal(built.public, false);
  assert.deepEqual(built.default_permissions, permissions);
  assert.notEqual(built.default_permissions, permissions);
  permissions.contents = 'admin';
  assert.equal(built.default_permissions.contents, 'write');
  assert.equal('hook_attributes' in built, false);
  assert.equal('default_events' in built, false);
});

test('action は個人と organization の 2 形で、state を符号化する', () => {
  assert.equal(m.manifestAction(WEB, null, 'a b&='), `${WEB}/settings/apps/new?state=a+b%26%3D`);
  assert.equal(m.manifestAction(WEB, 'My-Org', 's'), `${WEB}/organizations/My-Org/settings/apps/new?state=s`);
  assert.equal(m.installUrl(WEB, 'my-app', 'x y'), `${WEB}/apps/my-app/installations/new?state=x+y`);
});

test('conversion は POST だけで、Authorization を付けない', async () => {
  const seen = [];
  const { calls, call } = recorder(okData());
  const r = await m.convertManifest({
    call,
    api: API,
    apiVersion: VER,
    code: 'Ab_1-c',
    required: { contents: 'write', metadata: 'read' },
    addSecret: (v) => seen.push(v),
  });
  assert.equal(calls.length, 1);
  assert.equal(calls[0].url, `${API}/app-manifests/Ab_1-c/conversions`);
  assert.equal(calls[0].init.method, 'POST');
  assert.equal(calls[0].init.body, undefined);
  assert.deepEqual(calls[0].init.headers, {
    Accept: 'application/vnd.github+json',
    'X-GitHub-Api-Version': VER,
  });
  assert.equal(Object.hasOwn(calls[0].init.headers, 'Authorization'), false);
  assert.deepEqual(Object.keys(r.app).sort(), ['clientId', 'clientSecret', 'ownerLogin', 'slug']);
  assert.deepEqual(r.app, { slug: 'superbash-abcd', clientId: 'cid-1', clientSecret: 'csecret-1', ownerLogin: 'octo' });
  assert.equal('pem' in r.app, false);
  assert.equal('webhook_secret' in r.app, false);
  assert.equal(JSON.stringify(r).includes(PEM), false);
  assert.deepEqual(seen, ['csecret-1', PEM, 'whsec-1']);
});

test('権限は read < write < admin で、足りなければ permission_missing', async () => {
  const low = recorder(okData({ permissions: { contents: 'read', metadata: 'read' } }));
  const missing = await m.convertManifest({
    call: low.call,
    api: API,
    apiVersion: VER,
    code: 'okcode',
    required: { contents: 'write' },
  });
  assert.deepEqual(missing, { reason: 'permission_missing' });
  assert.equal(low.calls.length, 1);

  const high = recorder(okData({ permissions: { contents: 'admin' } }));
  const ok = await m.convertManifest({
    call: high.call,
    api: API,
    apiVersion: VER,
    code: 'okcode',
    required: { contents: 'write' },
  });
  assert.equal(ok.app.slug, 'superbash-abcd');
});

test('交換の失敗は exchange_failed で、理由に secret も code も入れない', async () => {
  const cases = [
    { status: 404, data: { client_secret: 'nope', pem: PEM } },
    { status: 422, data: { message: 'bad', pem: PEM } },
    { status: 201, data: 'not-json' },
    { status: 201, data: null },
    { status: 201, data: [] },
    { status: 201, data: { client_id: 'cid-1', client_secret: 'csecret-1', owner: { login: 'octo' }, permissions: {} } },
    { status: 201, data: { slug: '-bad', client_id: 'cid-1', client_secret: 'csecret-1', owner: { login: 'octo' } } },
    { status: 201, data: { slug: 'ok', client_id: '', client_secret: 'csecret-1', owner: { login: 'octo' } } },
    { status: 201, data: { slug: 'ok', client_id: 'cid-1', client_secret: 'csecret-1', owner: { login: '' } } },
    { status: 201, data: { slug: 'ok', client_id: 'cid-1', client_secret: 'csecret-1' } },
  ];
  for (const next of cases) {
    const { calls, call } = recorder(next);
    const r = await m.convertManifest({ call, api: API, apiVersion: VER, code: 'okcode', required: {} });
    assert.deepEqual(r, { reason: 'exchange_failed' });
    assert.equal(JSON.stringify(r).includes(PEM), false);
    assert.equal(JSON.stringify(r).includes('okcode'), false);
    assert.equal(calls.length, 1);
  }
  const none = recorder(undefined);
  assert.deepEqual(await m.convertManifest({ call: none.call, api: API, apiVersion: VER, code: 'okcode', required: {} }), {
    reason: 'exchange_failed',
  });
  const boom = recorder(() => {
    throw new Error(`boom ${PEM}`);
  });
  const thrown = await m.convertManifest({ call: boom.call, api: API, apiVersion: VER, code: 'okcode', required: {} });
  assert.deepEqual(thrown, { reason: 'exchange_failed' });
  assert.equal(JSON.stringify(thrown).includes(PEM), false);
});

test('不正な code は要求を出さず callback_invalid', async () => {
  const { calls, call } = recorder(okData());
  for (const code of ['', 'a b', 'a/b', 'a.b', null, undefined, 'あ', 'x'.repeat(201), 1]) {
    const r = await m.convertManifest({ call, api: API, apiVersion: VER, code, required: { contents: 'write' } });
    assert.deepEqual(r, { reason: 'callback_invalid' });
    assert.equal(JSON.stringify(r).includes('a/b'), false);
  }
  assert.equal(calls.length, 0);
});
