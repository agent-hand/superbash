'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const h = require('./helpers/npm-private-register.js');

const { VERSIONS, BASES, FAKE, SECRETS, res, setup, stepOf, routesOf, requestsTo, expectedCredentials, assertNoLeak, assertContained, assertNoHostInfo } = h;

const BASE_KEYS = ['root', 'prefixed'];
const V6 = '6.11.6';
const V7 = ['7.0.0', '7.2.1'];
const TOKEN_BODY = Object.freeze({ password: FAKE.password, readonly: false, cidr_whitelist: [] });
const OPAQUE = Object.freeze(['aaa.bbb.ccc', 'fix+ture/token=', 'x']);
const PREFIXED_QUERY = 'http://127.0.0.1:4873/npm?x=1#f';

const seriesOf = (version) => Number(String(version).split('.')[0]);
const expectedRoutes = (version) => (seriesOf(version) === 6 ? ['GET uiOptions', 'POST tokens', 'GET whoami'] : ['GET uiOptions', 'POST login', 'POST tokens', 'GET whoami']);

function assertSuccessShape(r, p0, label) {
  const step = stepOf(r, 'completed', label);
  assert.equal(r.status, 0, label + ' status');
  assert.equal(r.threw, null, label + ' threw');
  assert.equal(step.target, p0.base, label + ' target');
  assert.equal(Object.hasOwn(step, 'context'), false, label + ' context');
  assert.deepEqual(step.credentials, expectedCredentials(p0), label + ' credentials');
  assert.deepEqual(Object.keys(step.credentials).sort(), ['expiresAt', 'kind', 'registry', 'token']);
  assert.equal(step.credentials.expiresAt, null, label + ' expiresAt');
  assertNoLeak(r, [...SECRETS.never, SECRETS.token], { allow: ['credentials'], label });
  assertNoLeak(r, SECRETS.never, { label });
  assertContained(r, label);
  assertNoHostInfo(r, label);
  return step;
}

function assertPasswordPlacement(r, version, label) {
  const v6 = seriesOf(version) === 6;
  for (const q of r.requests) {
    const headers = JSON.stringify(q.headers);
    assert.equal(q.url.includes(FAKE.password), false, label + ' url password ' + q.route);
    if (q.bodyText.includes(FAKE.password)) {
      const ok = q.route === 'tokens' || (!v6 && q.route === 'login');
      assert.equal(ok, true, label + ' password body ' + q.route);
    }
    if (headers.includes(FAKE.password) || headers.includes(FAKE.basic)) {
      assert.equal(v6 && q.route === 'tokens' && q.headers.authorization === FAKE.basic, true, label + ' basic ' + q.route);
    }
    assert.equal(q.url.includes(FAKE.webToken) || q.bodyText.includes(FAKE.webToken), false, label + ' web ' + q.route);
    if (headers.includes(FAKE.webToken)) {
      assert.equal(q.route, 'tokens', label + ' web route');
      assert.equal(q.headers.authorization, 'Bearer ' + FAKE.webToken, label + ' web header');
    }
  }
}

function assertUiOptions(r, label) {
  const got = requestsTo(r, 'uiOptions');
  assert.equal(got.length, 1, label + ' uiOptions count');
  const q = got[0];
  assert.equal(q.method, 'GET', label + ' uiOptions method');
  assert.equal(Object.hasOwn(q.headers, 'authorization'), false, label + ' uiOptions auth');
  const blob = q.url + String.fromCharCode(10) + q.bodyText + String.fromCharCode(10) + JSON.stringify(q.headers);
  assert.equal(blob.includes(FAKE.username), false, label + ' uiOptions id');
  assert.equal(blob.includes(FAKE.password), false, label + ' uiOptions password');
  assert.equal(blob.includes(FAKE.basicB64), false, label + ' uiOptions basicB64');
  assert.equal(q.bodyText, '', label + ' uiOptions body');
}

function assertWhoami(r, token, label) {
  const got = requestsTo(r, 'whoami');
  assert.equal(got.length, 1, label + ' whoami count');
  const q = got[0];
  assert.equal(q.method, 'GET', label + ' whoami method');
  assert.equal(q.headers.authorization, 'Bearer ' + token, label + ' whoami auth');
  assert.equal(q.bodyText, '', label + ' whoami body');
  assert.equal(q.json, null, label + ' whoami json');
}

function assertTokens(r, version, label) {
  const got = requestsTo(r, 'tokens');
  assert.equal(got.length, 1, label + ' tokens count');
  const q = got[0];
  assert.equal(q.method, 'POST', label + ' tokens method');
  assert.deepEqual(q.json, TOKEN_BODY, label + ' tokens body');
  if (seriesOf(version) === 6) {
    assert.equal(q.headers.authorization, FAKE.basic, label + ' tokens auth');
    assert.equal(requestsTo(r, 'login').length, 0, label + ' login');
  } else {
    assert.equal(q.headers.authorization, 'Bearer ' + FAKE.webToken, label + ' tokens auth');
    assert.equal(String(q.headers.authorization).includes('Basic'), false, label + ' tokens basic');
    const login = requestsTo(r, 'login');
    assert.equal(login.length, 1, label + ' login count');
    assert.equal(login[0].method, 'POST', label + ' login method');
    assert.deepEqual(login[0].json, { username: FAKE.username, password: FAKE.password }, label + ' login body');
    assert.equal(Object.hasOwn(login[0].headers, 'authorization'), false, label + ' login auth');
  }
}

test('P-S01 6.11.6 は uiOptions、tokens、whoami の 3 要求だけで、tokens は Basic と指定の body', async (t) => {
  for (const base of BASE_KEYS) {
    const label = 'P-S01 ' + V6 + ' ' + base;
    const fx = setup(t, { base, version: V6 });
    const r = await fx.run();
    assert.deepEqual(routesOf(r), expectedRoutes(V6), label);
    assertTokens(r, V6, label);
    assertSuccessShape(r, fx.p0, label);
  }
});

test('P-S02 7 系は uiOptions、login、tokens、whoami の順で、login は Authorization 無し、tokens は Web token の Bearer', async (t) => {
  for (const version of V7) {
    for (const base of BASE_KEYS) {
      const label = 'P-S02 ' + version + ' ' + base;
      const fx = setup(t, { base, version });
      const r = await fx.run();
      assert.deepEqual(routesOf(r), expectedRoutes(version), label);
      assertTokens(r, version, label);
      assertSuccessShape(r, fx.p0, label);
    }
  }
});

test('P-S03 版の読取りは GET だけで、ID と password と Basic の材料を送らない', async (t) => {
  for (const version of VERSIONS) {
    for (const base of BASE_KEYS) {
      const label = 'P-S03 ' + version + ' ' + base;
      const fx = setup(t, { base, version });
      const r = await fx.run();
      assert.deepEqual(routesOf(r), expectedRoutes(version), label);
      assertUiOptions(r, label);
      assertSuccessShape(r, fx.p0, label);
    }
  }
});

test('P-S04 whoami は発行された token の Bearer を 1 回だけ送り、body は空', async (t) => {
  for (const version of VERSIONS) {
    for (const base of BASE_KEYS) {
      const label = 'P-S04 ' + version + ' ' + base;
      const fx = setup(t, { base, version });
      const r = await fx.run();
      assertWhoami(r, FAKE.token, label);
      assertSuccessShape(r, fx.p0, label);
    }
  }
});

test('P-S05 prefix 付きの base を保ち、query と fragment は要求に付かない', async (t) => {
  for (const version of VERSIONS) {
    const label = 'P-S05 ' + version + ' prefixed';
    const fx = setup(t, { base: 'prefixed', version });
    assert.equal(fx.registryInput, 'http://127.0.0.1:4873/npm', label + ' input');
    const r = await fx.run();
    const step = assertSuccessShape(r, fx.p0, label);
    assert.equal(step.target, 'http://127.0.0.1:4873/npm/', label + ' target');
    assert.equal(step.credentials.registry, 'http://127.0.0.1:4873/npm/', label + ' registry');
    for (const q of r.requests) {
      assert.notEqual(q.rel, null, label + ' rel');
      assert.equal(q.url, fx.p0.urlOf(q.route), label + ' url');
      assert.equal(q.url.startsWith(fx.p0.base), true, label + ' prefix');
      assert.equal(q.url.includes('?'), false, label + ' query');
      assert.equal(q.url.includes('#'), false, label + ' fragment');
    }
    const qlabel = 'P-S05 ' + version + ' query';
    const fx2 = setup(t, { base: 'prefixed', version });
    const r2 = await fx2.run({ ...fx2.input, registry: PREFIXED_QUERY });
    const step2 = assertSuccessShape(r2, fx2.p0, qlabel);
    assert.equal(step2.target, BASES.prefixed, qlabel);
    assert.equal(step2.credentials.registry, BASES.prefixed, qlabel);
    for (const q of r2.requests) {
      assert.notEqual(q.rel, null, qlabel + ' rel');
      assert.equal(q.url, fx2.p0.urlOf(q.route), qlabel + ' url');
      assert.equal(q.url.startsWith(fx2.p0.base), true, qlabel + ' prefix');
      assert.equal(q.url.includes('?'), false, qlabel + ' query');
      assert.equal(q.url.includes('#'), false, qlabel + ' fragment');
    }
  }
});

test('P-S06 credentials は 4 key だけで expiresAt は null、target は base、context は無い', async (t) => {
  for (const version of VERSIONS) {
    for (const base of BASE_KEYS) {
      const label = 'P-S06 ' + version + ' ' + base;
      const fx = setup(t, { base, version });
      const r = await fx.run();
      const step = assertSuccessShape(r, fx.p0, label);
      assert.equal(Object.keys(step.credentials).length, 4, label);
      assert.equal(step.credentials.expiresAt, null, label);
      assert.notEqual(typeof step.credentials.expiresAt, 'string', label);
    }
  }
});

test('P-S07 発行された token は解析せず、そのまま credentials に入る', async (t) => {
  for (const version of VERSIONS) {
    for (const base of BASE_KEYS) {
      for (const token of OPAQUE) {
        const label = 'P-S07 ' + version + ' ' + base + ' ' + token;
        const fx = setup(t, { base, version });
        fx.p0.set({
          tokens: res.tokenOk({ token }),
          whoami: res.whoamiOk(),
        });
        const r = await fx.run();
        const step = stepOf(r, 'completed', label);
        assert.equal(step.credentials.token, token, label);
        assert.equal(step.credentials.token.length, token.length, label);
        assertWhoami(r, token, label);
        assert.equal(r.status, 0, label);
        assert.equal(step.target, fx.p0.base, label);
        assert.equal(step.credentials.expiresAt, null, label);
        assert.equal(step.credentials.kind, 'private-registry', label);
        assert.equal(step.credentials.registry, fx.p0.base, label);
        assert.equal(Object.hasOwn(step, 'context'), false, label);
        assert.deepEqual(Object.keys(step.credentials).sort(), ['expiresAt', 'kind', 'registry', 'token']);
        assertNoLeak(r, [...SECRETS.never, SECRETS.token], { allow: ['credentials'], label });
        assertNoLeak(r, SECRETS.never, { label });
        assertContained(r, label);
        assertNoHostInfo(r, label);
      }
    }
  }
});

test('P-S08 期限の key が無い応答では expiresAt は null のままで、時計を進めても変わらない', async (t) => {
  for (const version of VERSIONS) {
    for (const base of BASE_KEYS) {
      const label = 'P-S08 ' + version + ' ' + base;
      const fx = setup(t, { base, version });
      const before = fx.p0.clock.ms;
      fx.p0.clock.ms = before + 86400000;
      const r = await fx.run();
      const step = assertSuccessShape(r, fx.p0, label);
      assert.equal(step.credentials.expiresAt, null, label);
      assert.equal(JSON.stringify(step.credentials).includes('2027-'), false, label);
      assert.equal(fx.p0.clock.ms, before + 86400000, label);
    }
  }
});

test('P-S09 成功時に password と Web token と host の token を出力や他の要求へ出さない', async (t) => {
  for (const version of VERSIONS) {
    for (const base of BASE_KEYS) {
      const label = 'P-S09 ' + version + ' ' + base;
      const fx = setup(t, { base, version });
      const r = await fx.run();
      assertSuccessShape(r, fx.p0, label);
      assertPasswordPlacement(r, version, label);
    }
  }
});

test('P-S10 completed の終了 code は 0', async (t) => {
  for (const version of VERSIONS) {
    for (const base of BASE_KEYS) {
      const label = 'P-S10 ' + version + ' ' + base;
      const fx = setup(t, { base, version });
      const r = await fx.run();
      assertSuccessShape(r, fx.p0, label);
      assert.equal(r.status, 0, label);
    }
  }
});
