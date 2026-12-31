'use strict';
// #108 npm publish の葉の独立試験の為の preload（試験の子 process だけで使う。製品は変えない）。
// 使い方: 葉を起こす env に NODE_OPTIONS=--require=<この file の絶対 path> を足す（tests/npm-credential-use-npmjs.test.js）。
// する事:
//   1. node:https の request・get を包む。宛先が https://registry.npmjs.org（port 443）の要求だけを、
//      SB108_NPMJS_TO の loopback の合成 registry（http）へ同じ method・path・header・body で出し直す。
//      製品の中の npmjs の固定 URL は変えない。葉が出そうとした元の URL は SB108_NET_RECORD に 1 行ずつ残す。
//   2. loopback（127.0.0.1・localhost・::1）で無い他の宛先は、記録（kind: blocked）して 127.0.0.1 の閉じた port へ向ける。
//      名前の解決（dns.lookup）も loopback の他は記録（kind: dns）して ENOTFOUND を返す。実の network へは出ない。
//   3. SB108_FAKE_TIMEOUT_MS が正で、SB108_FAKE_TIMEOUT_TARGETS_MS（ms の値を , で並べた物）が在る時だけ、
//      長さがその値とちょうど同じ timer（setTimeout・AbortSignal.timeout・request と socket の setTimeout）を
//      SB108_FAKE_TIMEOUT_MS へ縮め、元の長さを記録する（kind: timer）。時間切れの試験が実長を待たない為。
//      対象の値は時間切れの件ごとに試験が渡す（ping の件は既決の 10 秒、PUT の件は実製品が持つ有限の上限の値。bb-w14fhn）。他の長さの timer は変えない（bb-tt6dea）。
// 前提（製品の実装 I/F への依存。合わない時は試験が Red になる）:
//   - 葉は node:https・node:http の request か get で送る（default import でも名前付き import でも届くよう syncBuiltinESMExports を呼ぶ）。
//   - 葉は NODE_OPTIONS を消さずに同じ process で送る。
//   - IP の直書きで loopback の外へ繋ぐ形（名前の解決を通らない）は、この preload では止めない。

const fs = require('node:fs');
const http = require('node:http');
const https = require('node:https');
const dns = require('node:dns');
const net = require('node:net');
const timers = require('node:timers');
const timersPromises = require('node:timers/promises');
const Module = require('node:module');

const RECORD = process.env.SB108_NET_RECORD;
const NPMJS_TO = process.env.SB108_NPMJS_TO ? new URL(process.env.SB108_NPMJS_TO) : null;
const FAKE_MS = Number(process.env.SB108_FAKE_TIMEOUT_MS || 0);
const TARGETS = new Set(
  String(process.env.SB108_FAKE_TIMEOUT_TARGETS_MS || '')
    .split(',')
    .map(Number)
    .filter((n) => n > 0),
);
const NPMJS_HOST = 'registry.npmjs.org';

function note(rec) {
  if (!RECORD) return;
  try {
    fs.appendFileSync(RECORD, JSON.stringify(rec) + '\n');
  } catch {
    // 記録できなくても葉の動きは変えない
  }
}

const isLoopback = (h) => ['127.0.0.1', 'localhost', '::1', '[::1]'].includes(String(h).toLowerCase());

/** request(url[, options][, cb])・request(options[, cb]) の引数を 1 つの形へ直す。 */
function parse(args) {
  const a = [...args];
  let url = null;
  let opts = {};
  let cb;
  if (typeof a[0] === 'string' || a[0] instanceof URL) url = new URL(String(a.shift()));
  if (a[0] && typeof a[0] === 'object') opts = a.shift();
  if (typeof a[0] === 'function') cb = a.shift();
  const hostname = String(opts.hostname || (opts.host ? String(opts.host).replace(/:\d+$/, '') : '') || (url ? url.hostname : 'localhost'));
  const port = opts.port || (url ? url.port : '') || '';
  const pathOf = opts.path || (url ? url.pathname + url.search : '/');
  const method = String(opts.method || 'GET').toUpperCase();
  const headers = opts.headers && typeof opts.headers === 'object' && !Array.isArray(opts.headers) ? opts.headers : {};
  const auth = Object.keys(headers).some((k) => k.toLowerCase() === 'authorization');
  return { opts, cb, hostname, port, path: pathOf, method, headers, auth };
}

const origHttpRequest = http.request;
const origHttpsRequest = https.request;

function keep(opts) {
  const out = { ...opts };
  for (const k of ['agent', 'host', 'hostname', 'port', 'protocol', 'path', 'method', 'headers', 'defaultPort', 'servername']) delete out[k];
  return out;
}

function wrap(orig, secure) {
  return function patchedRequest(...args) {
    const p = parse(args);
    if (isLoopback(p.hostname)) return orig.apply(this, args);
    const scheme = secure ? 'https' : 'http';
    if (secure && NPMJS_TO && p.hostname.toLowerCase() === NPMJS_HOST && (!p.port || Number(p.port) === 443)) {
      note({ kind: 'npmjs', method: p.method, url: `https://${NPMJS_HOST}${p.path}`, auth: p.auth });
      return origHttpRequest({ ...keep(p.opts), protocol: 'http:', hostname: NPMJS_TO.hostname, port: NPMJS_TO.port, path: p.path, method: p.method, headers: p.headers }, p.cb);
    }
    note({ kind: 'blocked', method: p.method, url: `${scheme}://${p.hostname}${p.port ? ':' + p.port : ''}${p.path}`, auth: p.auth });
    return origHttpRequest({ protocol: 'http:', hostname: '127.0.0.1', port: 1, path: '/', method: p.method, headers: {} }, p.cb);
  };
}

http.request = wrap(origHttpRequest, false);
https.request = wrap(origHttpsRequest, true);
for (const lib of [http, https]) {
  lib.get = function patchedGet(...args) {
    const req = lib.request(...args);
    req.end();
    return req;
  };
}

const origLookup = dns.lookup;
dns.lookup = function patchedLookup(hostname, options, cb) {
  if (typeof options === 'function') {
    cb = options;
    options = {};
  }
  if (isLoopback(hostname)) return origLookup.call(this, hostname, options, cb);
  note({ kind: 'dns', hostname: String(hostname) });
  const e = Object.assign(new Error(`getaddrinfo ENOTFOUND ${hostname}`), { code: 'ENOTFOUND', errno: -3008, syscall: 'getaddrinfo', hostname });
  process.nextTick(cb, e);
  return {};
};

if (FAKE_MS > 0 && TARGETS.size > 0) {
  const short = (ms) => {
    if (typeof ms !== 'number' || !TARGETS.has(ms)) return ms;
    note({ kind: 'timer', ms });
    return FAKE_MS;
  };
  const origSet = globalThis.setTimeout;
  const patchedSet = function patchedSetTimeout(fn, ms, ...rest) {
    return origSet.call(this, fn, short(ms), ...rest);
  };
  globalThis.setTimeout = patchedSet;
  timers.setTimeout = patchedSet;
  const origPromised = timersPromises.setTimeout;
  timersPromises.setTimeout = (ms, ...rest) => origPromised(short(ms), ...rest);
  const origAbort = AbortSignal.timeout;
  AbortSignal.timeout = (ms) => origAbort.call(AbortSignal, short(ms));
  for (const proto of [http.ClientRequest.prototype, net.Socket.prototype]) {
    const orig = proto.setTimeout;
    proto.setTimeout = function patchedProtoSetTimeout(ms, ...rest) {
      return orig.call(this, short(ms), ...rest);
    };
  }
}

Module.syncBuiltinESMExports();
