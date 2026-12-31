'use strict';
// #102 Gitea 直接 PAT 登録の独立試験: 通信を遮断した上での直接の観測（G-25・G-26・G-34・G-46 の context.base の実値、GP-14 の全 host への要求 0）。
// 仕様: docs/specs/gitea-credential-registration.md 第 4 版（commit ed94055）9.2・6.1・5.1 の 2・5.3 の 1。
// 黒箱: 登録コマンドを process として起こし、stdout の 1 行の JSON を見る。製品・合成の内部の関数は呼ばない。
// 子 process には preload（helpers/gitea-direct-pat-guard.mjs）を NODE_OPTIONS で入れる。preload は fetch・socket・http・https の
// 外向きの通信を全て記録して断り、GET <base>/api/v1/version にだけ合成の版を返す。実際の通信は起きない。
// - https の正規化（G-25・G-26・G-34・G-46）は、begin の context.base の値を直接比べる。
// - loopback で無い http は 5.1 の 2・8 章で送らない決まりなので、http の等価・差異（G-26・G-34）は loopback（127.0.0.1）の URL で比べる。
// - GP-14 は、preload の記録が 0 件（fetch・接続・http・https のどれも無い）である事で「どの host へも要求を送らない」を見る。
// 既存の試験（gitea-direct-pat-flow・negative）の同じ ID の件は変えていない。値は全て合成。

const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const test = require('node:test');
const { pathToFileURL } = require('node:url');

const P = require('./helpers/gitea-direct-pat');

const GUARD = pathToFileURL(path.join(__dirname, 'helpers', 'gitea-direct-pat-guard.mjs')).href;
const HOST = 'git.example.invalid';
const LOOP = '127.0.0.1';
const clean = (ctx) => P.assertNoSecretLeak(ctx, { reasons: P.REASONS_DRAFT });

/** preload を入れた ctx。events(): preload の記録（loaded を除く）。loaded(): preload が入った process の数。 */
function guarded(t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'gitea-pat-guard-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  const eventsFile = path.join(dir, 'events.jsonl');
  const cfgFile = path.join(dir, 'cfg.json');
  fs.writeFileSync(cfgFile, JSON.stringify({ version: '1.23.0', events: eventsFile }));
  const ctx = P.makeCtx(t, { extraEnv: { NODE_OPTIONS: `--import ${GUARD}`, FIXTURE_GITEA_PAT_GUARD_CFG: cfgFile } });
  const all = () =>
    fs.existsSync(eventsFile)
      ? fs
          .readFileSync(eventsFile, 'utf8')
          .split('\n')
          .filter(Boolean)
          .map((l) => JSON.parse(l))
      : [];
  return {
    ctx,
    events: () => all().filter((e) => e.kind !== 'loaded'),
    loaded: () => all().filter((e) => e.kind === 'loaded').length,
  };
}

/** begin(url) → input の context.base。preload が入っていた事も確かめる。 */
async function baseOf(g, url) {
  const n = g.loaded();
  const run = await P.runRegister(g.ctx, P.beginReq(url));
  assert.ok(g.loaded() > n, 'preload が子 process に入っていない（通信を遮断できていない）');
  return P.expectStep(run, 'input').context.base;
}

test('G-25: url が https://H/・https://H:443・HTTPS://h の時、context.base はどれも https://H', async (t) => {
  const g = guarded(t);
  for (const url of [`https://${HOST}/`, `https://${HOST}:443`, `HTTPS://${HOST.toUpperCase()}`]) {
    assert.equal(await baseOf(g, url), `https://${HOST}`, `url（${url}）の context.base が違う`);
  }
  clean(g.ctx);
});

test('G-26: http と https（loopback）、https://H と https://H/gitea は、それぞれ別の context.base', async (t) => {
  const g = guarded(t);
  const httpBase = await baseOf(g, `http://${LOOP}:3000`);
  const httpsBase = await baseOf(g, `https://${LOOP}:3000`);
  assert.equal(httpBase, `http://${LOOP}:3000`);
  assert.equal(httpsBase, `https://${LOOP}:3000`);
  assert.notEqual(httpBase, httpsBase);
  const root = await baseOf(g, `https://${HOST}`);
  const sub = await baseOf(g, `https://${HOST}/gitea`);
  assert.equal(root, `https://${HOST}`);
  assert.equal(sub, `https://${HOST}/gitea`);
  assert.notEqual(root, sub);
  clean(g.ctx);
});

test('G-34: http の :80 の明示と省略（loopback）、https://H/gitea// と https://H/gitea は、それぞれ同じ context.base', async (t) => {
  const g = guarded(t);
  assert.equal(await baseOf(g, `http://${LOOP}:80`), `http://${LOOP}`);
  assert.equal(await baseOf(g, `http://${LOOP}`), `http://${LOOP}`);
  assert.equal(await baseOf(g, `https://${HOST}/gitea//`), `https://${HOST}/gitea`);
  assert.equal(await baseOf(g, `https://${HOST}/gitea`), `https://${HOST}/gitea`);
  clean(g.ctx);
});

test('G-46: https://H:8443 と https://H は別の context.base で、base は既定で無い port を保つ', async (t) => {
  const g = guarded(t);
  const withPort = await baseOf(g, `https://${HOST}:8443`);
  const noPort = await baseOf(g, `https://${HOST}`);
  assert.equal(withPort, `https://${HOST}:8443`);
  assert.equal(noPort, `https://${HOST}`);
  assert.notEqual(withPort, noPort);
  clean(g.ctx);
});

for (const [name, makeReq] of [
  ['begin の url が http://git.example.test', () => P.beginReq('http://git.example.test')],
  ['resume（input）の context.base が http://git.example.test', () => P.resumeInputReq(P.basicValues(), { v: 1, base: 'http://git.example.test' })],
]) {
  test(`GP-14: ${name} の時 failed（insecure_transport）。どの host へも要求を送らない`, async (t) => {
    const g = guarded(t);
    const run = await P.runRegister(g.ctx, makeReq());
    assert.equal(g.loaded(), 1, 'preload が子 process に入っていない（通信を観測できていない）');
    P.expectFailed(run, 'insecure_transport');
    assert.deepEqual(g.events(), [], '外向きの通信（fetch・接続・http・https）の試みがある');
    clean(g.ctx);
  });
}
