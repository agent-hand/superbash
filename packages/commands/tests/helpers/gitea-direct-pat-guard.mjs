// #102 Gitea 直接 PAT 登録の独立試験で使う preload。製品の code ではない。`node --import <この file>` で入れる
// （試験は子 process の環境変数 NODE_OPTIONS で渡す）。#104 の guard（npm-private-register-guard.mjs）と同じ境界を差し替える。
// 接続先を製品へ注入しない。製品の内部の関数も呼ばない。
// - globalThis.fetch: 全ての呼出しを記録する。GET <任意の base>/api/v1/version にだけ合成の版（200 {version}）を返し、
//   他は断る（throw）。socket は開かない。
// - net.Socket#connect: 全ての接続を記録して断る（fetch の他の経路・http・https・tls で外へ出ない事の検査）。
// - http・https の request・get: 記録して断る。
// 設定は FIXTURE_GITEA_PAT_GUARD_CFG の file（JSON: version・events）で受ける。
// 記録は events の file に 1 行 1 つの JSON で足す。header・body は記録しない（秘密を file に残さない）。

import fs from 'node:fs';
import net from 'node:net';
import http from 'node:http';
import https from 'node:https';
import { syncBuiltinESMExports } from 'node:module';

const CFG = process.env.FIXTURE_GITEA_PAT_GUARD_CFG;
if (!CFG) throw new Error('fixture: FIXTURE_GITEA_PAT_GUARD_CFG が要る');
const { readFileSync, appendFileSync } = fs;
const cfg = JSON.parse(readFileSync(CFG, 'utf8'));

const log = (o) => {
  try {
    appendFileSync(cfg.events, JSON.stringify(o) + '\n');
  } catch {
    // 記録できない時も、登録コマンドの動作は変えない（試験の側は loaded の記録の有無で気付く）
  }
};

const VERSION_PATH = /\/api\/v1\/version$/;

globalThis.fetch = async function guardFetch(input, init) {
  let href = '';
  let method = 'GET';
  if (typeof input === 'string') href = input;
  else if (input instanceof URL) href = input.href;
  else if (input && typeof input === 'object') {
    href = String(input.url);
    if (typeof input.method === 'string') method = input.method;
  }
  if (init && typeof init.method === 'string') method = init.method;
  method = method.toUpperCase();
  let u = null;
  try {
    u = new URL(href);
  } catch {
    // URL として読めない宛先は、記録して断る
  }
  const answered = u !== null && method === 'GET' && u.search === '' && VERSION_PATH.test(u.pathname);
  // userinfo・query・fragment は記録しない
  log({ kind: 'fetch', method, url: u === null ? '<URL で無い>' : `${u.origin}${u.pathname}`, host: u === null ? null : u.host, answered });
  if (!answered) throw new TypeError('fixture: 外向きの通信は禁止');
  return new Response(JSON.stringify({ version: cfg.version }), { status: 200, headers: { 'content-type': 'application/json' } });
};

net.Socket.prototype.connect = function guardConnect(...args) {
  let a = args[0];
  if (Array.isArray(a)) a = a[0];
  const host = a && typeof a === 'object' ? a.path || a.host || 'localhost' : String(a);
  log({ kind: 'blocked-connect', host: String(host) });
  process.nextTick(() => this.destroy(new Error('fixture: 接続は禁止')));
  return this;
};

for (const [name, mod] of [
  ['http', http],
  ['https', https],
]) {
  for (const fn of ['request', 'get']) {
    mod[fn] = function guardRequest() {
      log({ kind: 'blocked-request', module: name, fn });
      throw new Error('fixture: 外向きの通信は禁止');
    };
  }
}
syncBuiltinESMExports();

log({ kind: 'loaded' });
