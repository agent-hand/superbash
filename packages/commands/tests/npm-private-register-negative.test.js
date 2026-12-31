'use strict';
// npm の Private Registry の登録（#104）の独立試験: 異常系・非露出。
// 入口は helper が起こす実入口（build 済みの CLI の葉 npm credential register）だけ。製品の内部の名前は固定しない。
// failed の reason の値・失敗の時の終了 code は未承認なので、期待値にしない。

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const h = require('./helpers/npm-private-register.js');

const { ORIGIN, OTHER_ORIGIN, FAKE, SECRETS, res, setup, begin, stepOf, routesOf, requestsTo, assertNoLeak, assertContained, assertNoHostInfo } = h;

const V6 = '6.11.6';
const V7 = ['7.0.0', '7.2.1'];
const BOTH = [V6, '7.2.1'];
const PREFIX = 'window.__VERDACCIO_BASENAME_UI_OPTIONS=';
const UI = 'GET uiOptions';
const LOGIN = 'POST login';
const TOKENS = 'POST tokens';
const WHOAMI = 'GET whoami';

const seriesOf = (version) => Number(String(version).split('.')[0]);
/** token の発行までの要求の並び。 */
const upToTokens = (version) => (seriesOf(version) === 6 ? [UI, TOKENS] : [UI, LOGIN, TOKENS]);
const fullRoutes = (version) => [...upToTokens(version), WHOAMI];

/** 成功・失敗に共通の後検査: legacy の経路・PUT・DELETE・npm-otp が無い。host の token を使わない。版の読取りと whoami に password 類が無い。 */
function assertCommon(r, label) {
  for (const q of r.requests) {
    assert.notEqual(q.method, 'PUT', label + ' PUT を送らない');
    assert.notEqual(q.method, 'DELETE', label + ' DELETE を送らない');
    assert.notEqual(q.route, 'legacyUser', label + ' legacy の経路を呼ばない');
    assert.equal(Object.hasOwn(q.headers, 'npm-otp'), false, label + ' npm-otp を付けない');
    const all = q.url + JSON.stringify(q.headers) + q.bodyText;
    assert.equal(all.includes(FAKE.otp), false, label + ' 入力の OTP を送らない');
    if (q.route === 'uiOptions' || q.route === 'whoami') {
      assert.equal(all.includes(FAKE.password), false, label + ' ' + q.route + ' に password が無い');
      assert.equal(all.includes(FAKE.basicB64), false, label + ' ' + q.route + ' に Basic の材料が無い');
      assert.equal(all.includes(FAKE.webToken), false, label + ' ' + q.route + ' に Web token が無い');
    }
  }
  assertNoHostInfo(r, label);
}

/** failed の時の後検査。 */
function assertFailed(r, label, routes) {
  const step = stepOf(r, 'failed', label);
  assert.equal(step.credentials, undefined, label + ' credentials を出さない');
  assert.equal(step.context, undefined, label + ' context を出さない');
  assert.equal(step.screen, undefined, label + ' 画面を出さない');
  if (routes) assert.deepEqual(routesOf(r), routes, label + ' 要求の並び');
  assertNoLeak(r, [...SECRETS.never, SECRETS.token], { label });
  assertContained(r, label);
  assertCommon(r, label);
  return step;
}

async function go(t, version, sets, { base = 'root', values } = {}) {
  const fx = setup(t, { base, version });
  if (sets) fx.p0.set(sets);
  const r = await fx.run(values ? { ...fx.input, ...values } : undefined);
  return { fx, r };
}

test('P-N01 版を読めない時は failed で、認証の要求を 1 件も送らない', async (t) => {
  const cases = [
    ['404', res.status(404)],
    ['500', res.status(500)],
    ['接続断', res.destroy()],
    ['接頭辞無し', res.raw(200, JSON.stringify({ version: '7.2.1' }) + ';')],
    ['末尾の ; 無し', res.raw(200, PREFIX + JSON.stringify({ version: '7.2.1' }))],
    ['JSON で無い', res.raw(200, PREFIX + 'not json;')],
    ['version 無し', res.uiOptions({ version: undefined })],
    ['version が数値', res.uiOptions({ version: 7 })],
    ['version が空文字', res.uiOptions({ version: '' })],
  ];
  for (const version of BOTH) {
    for (const [name, ui] of cases) {
      const label = 'P-N01 ' + version + ' ' + name;
      const { r } = await go(t, version, { uiOptions: ui });
      assertFailed(r, label, [UI]);
    }
  }
});

test('P-N02 公開設定の本文を script として評価しない', async (t) => {
  const body = PREFIX + '(0,{version:' + JSON.stringify('7.2.1') + '});';
  for (const version of BOTH) {
    const label = 'P-N02 ' + version;
    const { r } = await go(t, version, { uiOptions: res.raw(200, body) });
    assertFailed(r, label, [UI]);
  }
});

test('P-N03 6 系で token の発行が失敗しても、他の方式を試さず再送もしない', async (t) => {
  const cases = [
    ['401', res.unauthorized()],
    ['403', res.forbidden()],
    ['500', res.status(500)],
    ['接続断', res.destroy()],
  ];
  for (const base of ['root', 'prefixed']) {
    for (const [name, tokens] of cases) {
      const label = 'P-N03 ' + base + ' ' + name;
      const { r } = await go(t, V6, { tokens }, { base });
      assertFailed(r, label, [UI, TOKENS]);
      assert.equal(requestsTo(r, 'tokens')[0].headers.authorization, FAKE.basic, label + ' Basic');
    }
  }
});

test('P-N04 7 系で Web login か token の発行が失敗しても、Basic へ切り替えず再送もしない', async (t) => {
  const loginCases = [
    ['401', res.unauthorized()],
    ['500', res.status(500)],
    ['token の無い 200', { status: 200, body: { username: FAKE.username } }],
    ['接続断', res.destroy()],
  ];
  const tokenCases = [
    ['401', res.unauthorized()],
    ['403', res.forbidden()],
  ];
  for (const version of V7) {
    for (const [name, login] of loginCases) {
      const label = 'P-N04 ' + version + ' login ' + name;
      const { r } = await go(t, version, { login });
      assertFailed(r, label, [UI, LOGIN]);
      assert.equal(Object.hasOwn(requestsTo(r, 'login')[0].headers, 'authorization'), false, label + ' login に Authorization 無し');
    }
    for (const [name, tokens] of tokenCases) {
      const label = 'P-N04 ' + version + ' tokens ' + name;
      const { r } = await go(t, version, { tokens });
      assertFailed(r, label, [UI, LOGIN, TOKENS]);
      const auth = requestsTo(r, 'tokens')[0].headers.authorization;
      assert.equal(auth, 'Bearer ' + FAKE.webToken, label + ' Bearer');
      for (const q of r.requests) assert.equal(String(q.headers.authorization || '').startsWith('Basic '), false, label + ' Basic を送らない');
    }
  }
});

test('P-N05 2FA を求められた時は failed で、OTP の欄を出さず再送もしない', async (t) => {
  for (const version of [V6, ...V7]) {
    const label = 'P-N05 ' + version;
    const { r } = await go(t, version, { tokens: res.otpRequired() });
    const step = assertFailed(r, label, upToTokens(version));
    assert.equal(step.kind, 'failed', label);
    assert.equal(requestsTo(r, 'tokens').length, 1, label + ' tokens は 1 回');
    assert.equal(/otp/i.test(JSON.stringify(step.screen === undefined ? null : step.screen)), false, label + ' OTP の欄が無い');
  }
});

test('P-N06 token の発行の応答の形が合わない時は failed で、whoami を送らない', async (t) => {
  const cases = [
    ['token 無し', res.tokenOk({ token: undefined })],
    ['token が空文字', res.tokenOk({ token: '' })],
    ['token が数値', res.tokenOk({ token: 123 })],
    ['JSON で無い', res.raw(200, 'not json')],
    ['配列', res.raw(200, '[]')],
  ];
  for (const version of BOTH) {
    for (const [name, tokens] of cases) {
      const label = 'P-N06 ' + version + ' ' + name;
      const { r } = await go(t, version, { tokens });
      assertFailed(r, label, upToTokens(version));
    }
  }
});

test('P-N07 whoami が通らない時は failed で、credentials を出さず、失効の DELETE も送らない', async (t) => {
  const cases = [
    ['401', res.unauthorized()],
    ['400', res.status(400)],
    ['500', res.status(500)],
    ['JSON で無い', res.raw(200, 'x')],
    ['username 無し', { status: 200, body: {} }],
    ['username が数値', res.whoamiOk(123)],
    ['別名', res.whoamiOk('fixture-other-bb22')],
    ['大文字違い', res.whoamiOk(FAKE.username.toUpperCase())],
    ['前後に空白', res.whoamiOk(' ' + FAKE.username + ' ')],
  ];
  for (const version of BOTH) {
    for (const [name, whoami] of cases) {
      const label = 'P-N07 ' + version + ' ' + name;
      const { r } = await go(t, version, { whoami });
      assertFailed(r, label, fullRoutes(version));
      const w = requestsTo(r, 'whoami');
      assert.equal(w.length, 1, label + ' whoami は 1 回');
      assert.equal(w[0].headers.authorization, 'Bearer ' + FAKE.token, label + ' whoami の Bearer');
    }
  }
});

test('P-N08 whoami の username は入力の ID と完全一致の時だけ通る（入力の側の大文字違い・空白）', async (t) => {
  const ids = [
    ['大文字違い', FAKE.username.toUpperCase()],
    ['前に空白', ' ' + FAKE.username],
    ['後に空白', FAKE.username + ' '],
  ];
  for (const version of BOTH) {
    for (const [name, username] of ids) {
      const label = 'P-N08 ' + version + ' ' + name;
      // 認証は常に成功にして、whoami の照合だけを見る。
      const { r } = await go(t, version, { login: res.loginOk(), tokens: res.tokenOk(), whoami: res.whoamiOk() }, { values: { username } });
      assertFailed(r, label, fullRoutes(version));
      assert.equal(requestsTo(r, 'whoami').length, 1, label + ' whoami は 1 回');
    }
  }
});

test('P-N09 別の origin への redirect には、どの要求でも従わない', async (t) => {
  const to = OTHER_ORIGIN + '/x';
  const cases = [
    [V6, 'uiOptions', 302, [UI]],
    [V6, 'tokens', 302, [UI, TOKENS]],
    [V6, 'tokens', 307, [UI, TOKENS]],
    [V6, 'whoami', 302, [UI, TOKENS, WHOAMI]],
    ['7.2.1', 'uiOptions', 307, [UI]],
    ['7.2.1', 'login', 302, [UI, LOGIN]],
    ['7.2.1', 'login', 307, [UI, LOGIN]],
    ['7.2.1', 'tokens', 302, [UI, LOGIN, TOKENS]],
    ['7.2.1', 'whoami', 307, [UI, LOGIN, TOKENS, WHOAMI]],
    ['7.0.0', 'login', 302, [UI, LOGIN]],
  ];
  for (const [version, route, status, routes] of cases) {
    const label = 'P-N09 ' + version + ' ' + route + ' ' + status;
    const { r } = await go(t, version, { [route]: res.redirect(to, status) });
    assertFailed(r, label, routes);
    assert.deepEqual(r.requests.filter((q) => q.answered === 'blocked' || q.via === 'redirect'), [], label + ' 辿らない');
    for (const q of r.requests) assert.equal(q.origin, ORIGIN, label + ' origin');
  }
});

test('P-N10 応答の本文の値（base）を宛先に使わない', async (t) => {
  const cases = [
    [V6, 'root', OTHER_ORIGIN + '/'],
    [V6, 'root', ORIGIN + '/other/'],
    ['7.2.1', 'root', OTHER_ORIGIN + '/'],
    ['7.2.1', 'prefixed', ORIGIN + '/other/'],
    ['7.0.0', 'prefixed', OTHER_ORIGIN + '/'],
  ];
  for (const [version, base, bodyBase] of cases) {
    const label = 'P-N10 ' + version + ' ' + base + ' ' + bodyBase;
    const { fx, r } = await go(t, version, { uiOptions: res.uiOptions({ base: bodyBase }) }, { base });
    const step = stepOf(r, 'completed', label);
    assert.deepEqual(routesOf(r), fullRoutes(version), label + ' 要求の並び');
    for (const q of r.requests) assert.equal(q.url, fx.p0.urlOf(q.route), label + ' url ' + q.route);
    assert.equal(step.target, fx.p0.base, label + ' target');
    assert.equal(step.credentials.registry, fx.p0.base, label + ' registry');
    assertContained(r, label);
    assertCommon(r, label);
  }
});

test('P-N11 host の .npmrc・env・外部の CLI を使わない（.npmrc の有無で要求が変わらない）', async (t) => {
  const cases = [
    ['6 系の成功', V6, null, 'completed'],
    ['7 系の成功', '7.2.1', null, 'completed'],
    ['token の発行が 401', V6, { tokens: res.unauthorized() }, 'failed'],
    ['版が不明', '7.2.1', { uiOptions: res.status(404) }, 'failed'],
  ];
  const shape = (r) => r.requests.map((q) => ({ method: q.method, url: q.url, headers: q.headers, bodyText: q.bodyText }));
  for (const [name, version, sets, kind] of cases) {
    const label = 'P-N11 ' + name;
    const withRc = await go(t, version, sets);
    const fx = setup(t, { version });
    if (sets) fx.p0.set(sets);
    fs.rmSync(path.join(fx.home, '.npmrc'));
    fs.rmSync(path.join(fx.work, '.npmrc'));
    const noRc = await fx.run();
    for (const [which, r] of [
      ['有り', withRc.r],
      ['無し', noRc],
    ]) {
      const l = label + ' .npmrc ' + which;
      stepOf(r, kind, l);
      assert.equal(r.requests.length > 0, true, l + ' 要求が在る');
      assert.deepEqual(r.events, [], l + ' 子 process・接続が無い');
      assert.deepEqual(r.requests.filter((q) => q.origin !== ORIGIN), [], l + ' 別の origin へ要求しない');
      assertContained(r, l);
      assertCommon(r, l);
      assertNoLeak(r, SECRETS.never, { label: l });
    }
    assert.deepEqual(shape(noRc), shape(withRc.r), label + ' 要求が同じ');
  }
});

test('P-N12 既存の token・OTP を入力に足しても、その値を使わない', async (t) => {
  for (const version of BOTH) {
    const label = 'P-N12 ' + version;
    // 基準: 通常の入力では登録が完了する入口である事（入口が無い時に、偶然に通さない）。
    const base = await go(t, version, null);
    stepOf(base.r, 'completed', label + ' 基準');
    const fx = setup(t, { version });
    const r = await fx.call(begin({ registryType: h.REGISTRY_TYPE, registry: fx.registryInput, token: FAKE.hostToken, _authToken: FAKE.hostToken, otp: FAKE.otp }));
    assert.notEqual(r.step, null, label + ' 応答が 1 行の JSON');
    if (r.step.credentials !== undefined) assert.notEqual(r.step.credentials.token, FAKE.hostToken, label + ' 入力の token を credentials にしない');
    assert.equal(r.stdout.includes(FAKE.hostToken), false, label + ' stdout に入力の token が無い');
    assert.equal(r.stdout.includes(FAKE.otp), false, label + ' stdout に入力の OTP が無い');
    assertNoLeak(r, [FAKE.hostToken, FAKE.otp, ...SECRETS.never], { label });
    assertContained(r, label);
    assertCommon(r, label);
  }
});

test('P-N13 失敗の時も password・Web token・発行済みの token を出力と file に残さない', async (t) => {
  const cases = [
    ['whoami が 401（token は発行済み）', '7.2.1', { whoami: res.unauthorized() }, [UI, LOGIN, TOKENS, WHOAMI]],
    ['whoami が別名（token は発行済み）', V6, { whoami: res.whoamiOk('fixture-other-bb22') }, [UI, TOKENS, WHOAMI]],
    ['token の発行が 403（Web token は取得済み）', '7.0.0', { tokens: res.forbidden() }, [UI, LOGIN, TOKENS]],
    ['2FA', V6, { tokens: res.otpRequired() }, [UI, TOKENS]],
  ];
  for (const base of ['root', 'prefixed']) {
    for (const [name, version, sets, routes] of cases) {
      const label = 'P-N13 ' + base + ' ' + name;
      const { r } = await go(t, version, sets, { base });
      assertFailed(r, label, routes);
      for (const v of [...SECRETS.never, SECRETS.token]) {
        assert.equal(r.stdout.includes(v), false, label + ' stdout');
        assert.equal(r.stderr.includes(v), false, label + ' stderr');
      }
      assert.deepEqual(r.files, [], label + ' file を作らない');
      assert.equal(r.credRootExists, false, label + ' 保存しない');
    }
  }
});
