// 試験専用の起動 wrapper（#109。固定仕様 5.4・UQ-9 の「内部の fixture の注入」）。
// 使い方: node github-fixture.mjs <設定の JSON の path> <葉の argv...>
// 葉（tools/github/dist/cli.mjs）へ公開の引数・環境変数を足さずに、同じ process の中で次を差し替えてから葉を読み込む。
//  - globalThis.fetch: https://api.github.com・https://uploads.github.com 宛だけを、設定の合成の server へ送る。
//    元の host は x-fixture-host の header で合成の server へ伝える。loopback 宛はそのまま通す（redirect の確認用）。
//    それ以外の宛先は送らずに失敗にする（実際の GitHub へ出さない）。呼出しはすべて log に 1 行ずつ書く。
//  - dns.lookup: loopback で無い名前の解決を失敗にして log に書く（fetch を通らない通信の検出）。
//  - child_process: 起動を失敗にして log に書く（葉は子プロセスを起こさない。N-2）。
// 葉の実装は Node の global の fetch を使う事が前提になる。

import cp from 'node:child_process';
import dns from 'node:dns';
import fs from 'node:fs';
import { syncBuiltinESMExports } from 'node:module';
import { pathToFileURL } from 'node:url';

const cfg = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
process.argv.splice(2, 1); // 葉が見る argv から設定の path を除く
const NL = String.fromCharCode(10);
const log = (o) => fs.appendFileSync(cfg.log, JSON.stringify(o) + NL);
const LOOPBACK = new Set(['127.0.0.1', 'localhost', '::1', '[::1]']);

const realFetch = globalThis.fetch;
globalThis.fetch = async function fixtureFetch(input, init) {
  const isReq = typeof input === 'object' && input !== null && !(input instanceof URL) && typeof input.url === 'string';
  const original = isReq ? input.url : String(input);
  const u = new URL(original);
  const method = String((init && init.method) || (isReq && input.method) || 'GET').toUpperCase();
  const headers = new Headers((init && init.headers) || (isReq ? input.headers : undefined));
  const entry = { kind: 'fetch', method, url: original, auth: headers.has('authorization') };
  const base = u.protocol === 'https:' && !u.port ? cfg.hosts[u.hostname] : undefined;
  if (base) {
    log({ ...entry, route: 'fixture' });
    headers.set('x-fixture-host', u.hostname);
    const merged = isReq
      ? { method: input.method, body: input.body, redirect: input.redirect, signal: input.signal, duplex: 'half', ...(init || {}), headers }
      : { ...(init || {}), headers };
    return realFetch(base + u.pathname + u.search, merged);
  }
  if (LOOPBACK.has(u.hostname)) {
    log({ ...entry, route: 'loopback' });
    return realFetch(input, init);
  }
  log({ ...entry, route: 'blocked' });
  const cause = Object.assign(new Error('getaddrinfo ENOTFOUND ' + u.hostname), { code: 'ENOTFOUND', hostname: u.hostname });
  throw Object.assign(new TypeError('fetch failed'), { cause });
};

const realLookup = dns.lookup;
dns.lookup = function fixtureLookup(hostname, ...rest) {
  if (LOOPBACK.has(hostname)) return realLookup.call(dns, hostname, ...rest);
  log({ kind: 'dns', hostname: String(hostname) });
  const cb = rest[rest.length - 1];
  const err = Object.assign(new Error('getaddrinfo ENOTFOUND ' + hostname), { code: 'ENOTFOUND', hostname });
  if (typeof cb === 'function') process.nextTick(cb, err);
  return {};
};
if (dns.promises) {
  const realPromiseLookup = dns.promises.lookup;
  dns.promises.lookup = async function fixturePromiseLookup(hostname, ...rest) {
    if (LOOPBACK.has(hostname)) return realPromiseLookup.call(dns.promises, hostname, ...rest);
    log({ kind: 'dns', hostname: String(hostname) });
    throw Object.assign(new Error('getaddrinfo ENOTFOUND ' + hostname), { code: 'ENOTFOUND', hostname });
  };
}

for (const name of ['spawn', 'spawnSync', 'exec', 'execSync', 'execFile', 'execFileSync', 'fork']) {
  cp[name] = function blocked(file) {
    log({ kind: 'spawn', fn: name, file: String(file) });
    throw Object.assign(new Error('spawn ' + String(file) + ' ENOENT（試験の fixture が止めた）'), { code: 'ENOENT' });
  };
}
syncBuiltinESMExports();

await import(pathToFileURL(cfg.cli).href);
