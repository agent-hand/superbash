// npm の登録の試験（#104）の N-T18 だけで使う preload。製品の code ではない。`node --import <この file>` で入れる。
// 接続先の注入はしない（仕様 8.1 の N-14）。外への要求を全て断って記録するだけである。
// - globalThis.fetch: 全ての要求を記録して断る。
// - net.Socket#connect: 全ての接続を記録して断る。
// - child_process: 起こした子 process の名前と引数を記録する（実行は止めない）。
// 記録は FIXTURE_NPM_LOG の file に、1 行 1 つの JSON で足す。

import fs from 'node:fs';
import net from 'node:net';
import cp from 'node:child_process';
import { syncBuiltinESMExports } from 'node:module';

const LOG = process.env.FIXTURE_NPM_LOG;
if (!LOG) throw new Error('fixture: FIXTURE_NPM_LOG が要る');
const appendFileSync = fs.appendFileSync;
const log = (o) => {
  try {
    appendFileSync(LOG, JSON.stringify(o) + '\n');
  } catch {
    // 記録できない時も、登録コマンドの動作は変えない
  }
};

globalThis.fetch = async function guardFetch(input) {
  const href = typeof input === 'string' ? input : input && typeof input.url === 'string' ? input.url : String(input);
  log({ kind: 'blocked-fetch', url: href });
  throw new TypeError('fetch failed');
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
  const real = cp[name];
  cp[name] = function guardSpawn(...a) {
    log({ kind: 'spawn', fn: name, args: a.map(jsonable).filter((x) => x !== null) });
    return real.apply(this, a);
  };
}
syncBuiltinESMExports();
