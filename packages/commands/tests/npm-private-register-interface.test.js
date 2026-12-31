'use strict';
// npm の Private Registry の登録（#104）: 共通登録 I/F への接合（仕様 12.13。#101 PR #172 の 25f291d の技術候補）に明記の在る点だけの試験。
// 入口は既存の葉 `npm credential register` の begin・resume だけ。未決の点（userinfo を拒否する時の要求の数、URL が無い時の扱い、欄の並び）は期待値にしない。

const test = require('node:test');
const assert = require('node:assert/strict');
const h = require('./helpers/npm-private-register.js');

const { VERSIONS, ORIGIN, SECRETS, REGISTRY_TYPE, REGISTRY_KEY, setup, begin, routesOf, requestsTo, assertNoLeak, assertContained, assertNoHostInfo } = h;

const BASE_KEYS = ['root', 'prefixed'];
const UI_USER = 'fixture-ui-user-bb22';
const UI_PASS = 'fixture-ui-pass-QQQQQQQQ';
const kindOf = (r) => (r.step ? r.step.kind : null);
const beginPrivate = (fx, registry = fx.registryInput) => fx.call(begin({ registryType: REGISTRY_TYPE, [REGISTRY_KEY]: registry }));
const why = (r) => ' 終了 code ' + r.status + ' stderr: ' + String(r.stderr).slice(0, 160);

test('P-I01 begin は版の確認だけを先に行い、username（text）と password（password）の必須欄だけの追加入力を返す', async (t) => {
  for (const version of VERSIONS) {
    for (const base of BASE_KEYS) {
      const label = 'P-I01 ' + version + ' ' + base;
      const fx = setup(t, { base, version });
      const r = await beginPrivate(fx);
      assert.equal(kindOf(r), 'input', label + why(r));
      assert.equal(r.status, 0, label + ' status');
      assert.deepEqual(routesOf(r), ['GET uiOptions'], label + ' 認証の要求は入力の前に送らない');
      assert.equal(Object.hasOwn(requestsTo(r, 'uiOptions')[0].headers, 'authorization'), false, label + ' uiOptions auth');
      assert.equal(Object.hasOwn(r.step, 'credentials'), false, label + ' credentials');
      const fields = r.step.screen.fields.map((f) => ({ name: f.name, type: f.type, required: f.required })).sort((a, b) => (a.name < b.name ? -1 : 1));
      assert.deepEqual(
        fields,
        [
          { name: 'password', type: 'password', required: true },
          { name: 'username', type: 'text', required: true },
        ],
        label + ' fields',
      );
      assertNoLeak(r, [...SECRETS.never, SECRETS.token], { label });
      assertContained(r, label);
      assertNoHostInfo(r, label);
    }
  }
});

test('P-I02 userinfo の付いた registry の URL は failed で、追加入力を返さず、認証の要求を送らない', async (t) => {
  for (const version of VERSIONS) {
    for (const suffix of ['/', '/npm']) {
      const label = 'P-I02 ' + version + ' ' + suffix;
      const fx = setup(t, { base: suffix === '/' ? 'root' : 'prefixed', version });
      const r = await beginPrivate(fx, 'http://' + UI_USER + ':' + UI_PASS + '@127.0.0.1:4873' + suffix);
      assert.equal(kindOf(r), 'failed', label + why(r));
      assert.equal(Object.hasOwn(r.step, 'credentials'), false, label + ' credentials');
      assert.equal(Object.hasOwn(r.step, 'context'), false, label + ' context');
      assert.equal(Object.hasOwn(r.step, 'screen'), false, label + ' screen');
      for (const route of ['login', 'tokens', 'whoami']) assert.equal(requestsTo(r, route).length, 0, label + ' ' + route);
      for (const q of r.requests) {
        assert.equal(Object.hasOwn(q.headers, 'authorization'), false, label + ' authorization ' + q.url);
        const all = q.url + JSON.stringify(q.headers) + q.bodyText;
        assert.equal(all.includes(UI_PASS), false, label + ' userinfo の password を送らない');
      }
      assertNoLeak(r, [UI_PASS, ...SECRETS.never, SECRETS.token], { label });
      assertContained(r, label);
      assertNoHostInfo(r, label);
    }
  }
});

test('P-I03 begin の input が空の時と registryType が npmjs の時は同じ経路で、Private Registry へ要求しない', async (t) => {
  const label = 'P-I03';
  const fx = setup(t, { base: 'root', version: VERSIONS[0] });
  const a = await fx.call(begin({}));
  const b = await fx.call(begin({ registryType: 'npmjs' }));
  assert.notEqual(a.step, null, label + ' input 空' + why(a));
  assert.notEqual(b.step, null, label + ' npmjs' + why(b));
  assert.equal(kindOf(b), kindOf(a), label + ' kind');
  assert.equal(b.status, a.status, label + ' status');
  const sig = (r) => r.requests.map((q) => q.method + ' ' + q.url);
  assert.deepEqual(sig(b), sig(a), label + ' 要求の並び');
  for (const r of [a, b]) {
    assert.deepEqual(r.requests.filter((q) => q.origin === ORIGIN).map((q) => q.url), [], label + ' Private Registry へ要求しない');
    assert.notEqual(r.step.credentials && r.step.credentials.kind, 'private-registry', label + ' 型');
    assertNoHostInfo(r, label);
  }
});
