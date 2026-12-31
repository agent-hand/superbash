// github の登録の App 設定（registration.app）の部品の試験（#46。個別仕様 4.2・6.4 の T-11〜T-13 の部品）。
// 全て合成の値。GitHub への要求は無い。
'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const a = require('../src/github/lib/app.ts');

const SECRET = 'synthetic-secret-do-not-use';
const OLD_TOKEN = 'synthetic-old-token-do-not-use';
const app = () => ({ slug: 'superbash-0a1b2c3d', clientId: 'Iv1.synthetic', clientSecret: SECRET, ownerLogin: 'Synth-Org' });

test('appOf: 正しい形は 4 欄だけの新しい object を返す', () => {
  const src = { ...app(), pem: 'synthetic-pem', extra: 1 };
  const got = a.appOf(src);
  assert.deepEqual(got, app());
  assert.notEqual(got, src);
  assert.deepEqual(Object.keys(got).sort(), ['clientId', 'clientSecret', 'ownerLogin', 'slug']);
});

test('appOf: 欄の欠け・型違い・空文字・空白入りは undefined', () => {
  for (const k of ['slug', 'clientId', 'clientSecret', 'ownerLogin']) {
    const missing = app();
    delete missing[k];
    assert.equal(a.appOf(missing), undefined, `${k} の欠け`);
    assert.equal(a.appOf({ ...app(), [k]: 1 }), undefined, `${k} の型違い`);
    assert.equal(a.appOf({ ...app(), [k]: '' }), undefined, `${k} の空文字`);
    assert.equal(a.appOf({ ...app(), [k]: 'a b' }), undefined, `${k} の空白入り`);
    assert.equal(a.appOf({ ...app(), [k]: 'a\nb' }), undefined, `${k} の改行入り`);
  }
  assert.equal(a.appOf({ ...app(), slug: '-x' }), undefined);
  assert.equal(a.appOf({ ...app(), slug: 'a/b' }), undefined);
  assert.equal(a.appOf({ ...app(), ownerLogin: 'a'.repeat(40) }), undefined);
  assert.equal(a.appOf({ ...app(), ownerLogin: 'a_b' }), undefined);
  for (const v of [undefined, null, 'x', 1, [], [app()]]) assert.equal(a.appOf(v), undefined);
});

test('existingOf: existing が無い時は none（初回の経路）', () => {
  assert.deepEqual(a.existingOf({ op: 'begin', input: {}, context: {} }), { kind: 'none' });
  // prototype 上の existing は自分の欄ではない。
  const inherited = Object.create({ existing: { registration: { app: app() } } });
  assert.deepEqual(a.existingOf(inherited), { kind: 'none' });
});

test('existingOf: 正しい existing.registration.app は app を返し、他の欄は現れない', () => {
  const req = { op: 'begin', existing: { accessToken: OLD_TOKEN, registration: { app: { ...app(), extra: OLD_TOKEN }, other: OLD_TOKEN } } };
  const got = a.existingOf(req);
  assert.deepEqual(got, { kind: 'app', app: app() });
  assert.equal(a.holds(got, OLD_TOKEN), false);
  assert.equal(JSON.stringify(got).includes(OLD_TOKEN), false);
});

test('existingOf: existing が在って形が違う時は invalid（値を持たない）', () => {
  const broken = { ...app() };
  delete broken.clientSecret;
  const cases = [
    null,
    undefined,
    [],
    'x',
    {},
    { registration: null },
    { registration: [] },
    { registration: {} },
    { registration: { app: null } },
    { registration: { app: broken } },
    { registration: { app: { ...app(), slug: 'a b' } } },
    { app: app() },
  ];
  for (const existing of cases) {
    const got = a.existingOf({ existing });
    assert.deepEqual(got, { kind: 'invalid' }, JSON.stringify(existing));
  }
  assert.equal(a.holds(a.existingOf({ existing: { registration: { app: { ...app(), slug: '' } } } }), SECRET), false);
});

test('registrationOf: 入力と別の object で、app の 4 欄だけ', () => {
  const src = { ...app(), extra: 'x' };
  const got = a.registrationOf(src);
  assert.deepEqual(got, { app: app() });
  assert.notEqual(got.app, src);
  assert.deepEqual(Object.keys(got), ['app']);
});

test('installationFor: 0 件・1 件・複数・不正な要素', () => {
  const slug = 'superbash-0a1b2c3d';
  const other = { id: 4999, app_slug: 'other-app' };
  assert.deepEqual(a.installationFor([], slug), { kind: 'none' });
  assert.deepEqual(a.installationFor([other], slug), { kind: 'none' });
  assert.deepEqual(a.installationFor([other, { id: 4101, app_slug: slug }], slug), { kind: 'one', id: 4101 });
  assert.deepEqual(a.installationFor([{ id: 4101, app_slug: slug }, { id: 4102, app_slug: slug }], slug), { kind: 'many' });
  const bad = [null, 'x', 1, [], { app_slug: slug }, { id: '4101', app_slug: slug }, { id: 0, app_slug: slug }, { id: -1, app_slug: slug }, { id: 1.5, app_slug: slug }];
  assert.deepEqual(a.installationFor(bad, slug), { kind: 'none' });
  assert.deepEqual(a.installationFor([...bad, { id: 4101, app_slug: slug }], slug), { kind: 'one', id: 4101 });
  assert.deepEqual(a.installationFor(undefined, slug), { kind: 'none' });
});

test('ownerMatches: ASCII の大文字小文字を区別しない。型違いは false', () => {
  assert.equal(a.ownerMatches(app(), 'Synth-Org'), true);
  assert.equal(a.ownerMatches(app(), 'synth-org'), true);
  assert.equal(a.ownerMatches(app(), 'SYNTH-ORG'), true);
  assert.equal(a.ownerMatches(app(), 'Other-Org'), false);
  for (const v of [undefined, null, 1, '', {}, ['Synth-Org']]) assert.equal(a.ownerMatches(app(), v), false);
});

test('holds: 入れ子・配列・key を見つけ、無い時は false', () => {
  assert.equal(a.holds(SECRET, SECRET), true);
  assert.equal(a.holds(`x=${SECRET}&y`, SECRET), true);
  assert.equal(a.holds({ a: { b: [1, { c: SECRET }] } }, SECRET), true);
  assert.equal(a.holds({ [SECRET]: 1 }, SECRET), true);
  assert.equal(a.holds({ a: { b: [1, null, { c: 'x' }] } }, SECRET), false);
  assert.equal(a.holds(undefined, SECRET), false);
  assert.equal(a.holds({ a: SECRET }, ''), false);
});
