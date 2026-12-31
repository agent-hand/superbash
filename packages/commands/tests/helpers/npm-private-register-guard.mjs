// npm の Private Registry の登録の試験（#104）で使う preload。製品の code ではない。`node --import <この file>` で入れる。
// 旧 guard（npm-register-guard.mjs）と同じ境界だけを差し替える。接続先を製品へ注入しない。
// - globalThis.fetch: 合成の registry p0（helpers/npm-private-register.js の makeRegistry）が応える。
//   合成の loopback の origin の他は、記録して断る。socket は開かない。
// - net.Socket#connect: 全ての接続を記録して断る（fetch の他の経路で外へ出ない事の検査）。
// - child_process: 起こそうとした子 process の名前と引数を記録して、実行の前に断る（host の command を実際には動かさない）。
//   この preload は登録コマンドの process の中だけに入る。試験の process から CLI を起こす経路（helper の cp.spawn）には掛からない。
// 設定は FIXTURE_NPM_PRIVATE_CFG の file（JSON: base・version・spec・consumed・out・events）で受ける。
// 要求の記録は out の file に（要求の度に全体を書き直す）、子 process・接続の記録は events の file に 1 行 1 つの JSON で足す。

import fs from 'node:fs';
import net from 'node:net';
import cp from 'node:child_process';
import { createRequire, syncBuiltinESMExports } from 'node:module';

const CFG = process.env.FIXTURE_NPM_PRIVATE_CFG;
if (!CFG) throw new Error('fixture: FIXTURE_NPM_PRIVATE_CFG が要る');
const { readFileSync, writeFileSync, appendFileSync } = fs;
const cfg = JSON.parse(readFileSync(CFG, 'utf8'));
const H = createRequire(import.meta.url)('./npm-private-register.js');

const p0 = H.makeRegistry({ base: cfg.base, version: cfg.version, npmjsLogin: cfg.npmjsLogin || null });
p0.set(Object.fromEntries(Object.entries(cfg.spec).map(([k, list]) => [k, list.map(H.realize)])));
p0.skip(cfg.consumed);

const flush = () => {
  try {
    writeFileSync(cfg.out, JSON.stringify({ requests: p0.requests, consumed: p0.consumed }));
  } catch {
    // 記録できない時も、登録コマンドの動作は変えない
  }
};
const log = (o) => {
  try {
    appendFileSync(cfg.events, JSON.stringify(o) + '\n');
  } catch {
    // 同上
  }
};

globalThis.fetch = async function guardFetch(input, init) {
  try {
    return await p0.fetch(input, init);
  } finally {
    flush();
  }
};

net.Socket.prototype.connect = function guardConnect(...args) {
  let a = args[0];
  if (Array.isArray(a)) a = a[0];
  const host = a && typeof a === 'object' ? a.path || a.host || 'localhost' : String(a);
  log({ kind: 'blocked-connect', host: String(host) });
  process.nextTick(() => this.destroy(new Error('fixture: 接続は禁止')));
  return this;
};

const jsonable = (v) => (typeof v === 'string' ? v : Array.isArray(v) ? v.map((x) => String(x)) : null);
for (const name of ['spawn', 'spawnSync', 'exec', 'execSync', 'execFile', 'execFileSync', 'fork']) {
  cp[name] = function guardSpawn(...a) {
    log({ kind: 'spawn', fn: name, args: a.map(jsonable).filter((x) => x !== null) });
    throw new Error('fixture: 子 process の起動は禁止');
  };
}
syncBuiltinESMExports();
