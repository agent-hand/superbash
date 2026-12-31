'use strict';
// tests/helpers/npm-registry.js（合成の registry・proxy・CLI の stub・tarball）の自己試験。葉は起こさない。

const assert = require('node:assert/strict');
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const http = require('node:http');
const net = require('node:net');
const path = require('node:path');
const test = require('node:test');
const zlib = require('node:zlib');

const { makeTmp, rmTmp } = require('./helpers/env');
const R = require('./helpers/npm-registry');

function request(url, { method = 'GET', headers = {}, body } = {}) {
  return new Promise((resolve, reject) => {
    const req = http.request(url, { method, headers, agent: false }, (res) => {
      const chunks = [];
      res.on('data', (c) => chunks.push(c));
      res.on('end', () => resolve({ status: res.statusCode, headers: res.headers, body: Buffer.concat(chunks).toString('utf8') }));
    });
    req.on('error', reject);
    req.end(body);
  });
}

test('fixture: registry の既定の応答（ping 200・PUT 201・他は 404）と記録。prefix を保つ', async (t) => {
  for (const prefix of ['/', '/a/b/']) {
    const reg = await R.startRegistry({ prefix });
    t.after(() => reg.close());
    assert.equal(reg.url, `http://127.0.0.1:${reg.port}${prefix}`);
    assert.equal((await request(reg.url + '-/ping')).status, 200);
    assert.equal((await request(reg.url + 'x', { method: 'PUT', headers: { Authorization: 'Bearer v', 'Content-Type': 'application/json' }, body: '{"a":1}' })).status, 201);
    assert.equal((await request(reg.origin + '/outside-of-prefix-zz')).status, prefix === '/' ? 404 : 404);
    assert.equal(reg.requests.length, 3);
    assert.equal(reg.pings().length, 1);
    assert.equal(reg.puts().length, 1);
    assert.equal(reg.withAuth().length, 1);
    assert.equal(reg.puts()[0].url, prefix + 'x');
    assert.equal(reg.puts()[0].headers.authorization, 'Bearer v');
    assert.equal(reg.puts()[0].body.toString('utf8'), '{"a":1}');
  }
});

test('fixture: handler が応答を上書きする。返さなければ既定の応答', async (t) => {
  const reg = await R.startRegistry({ handler: (rec) => (rec.method === 'PUT' ? { status: 401, headers: { 'www-authenticate': 'OTP' }, body: 'raw' } : undefined) });
  t.after(() => reg.close());
  const put = await request(reg.url + 'x', { method: 'PUT', body: '{}' });
  assert.equal(put.status, 401);
  assert.equal(put.headers['www-authenticate'], 'OTP');
  assert.equal(put.body, 'raw');
  assert.equal((await request(reg.url + '-/ping')).status, 200);
});

test('fixture: proxy は接続を数えるだけで、中継しない', async (t) => {
  const proxy = await R.startProxyRecorder();
  t.after(() => proxy.close());
  assert.equal(proxy.connections.length, 0);
  await new Promise((resolve) => {
    const s = net.connect(proxy.port, '127.0.0.1', () => s.write('CONNECT x:1 HTTP/1.1\r\n\r\n'));
    s.on('close', resolve);
    s.on('error', resolve);
  });
  assert.equal(proxy.connections.length, 1);
  assert.match(proxy.connections[0].firstBytes, /^CONNECT x:1/);
});

test('fixture: CLI の stub は起動を記録して 0 で終わる', (t) => {
  const base = makeTmp('npm-fixture-test-');
  t.after(() => rmTmp(base));
  const bin = R.makeCliRecorders(path.join(base, 'bin'), path.join(base, 'record'));
  assert.deepEqual(R.readCliRecords(path.join(base, 'record')), []);
  const r = spawnSync(path.join(bin, 'npm'), ['publish', 'x'], { env: { PATH: bin }, cwd: base });
  assert.equal(r.status, 0);
  assert.deepEqual(R.readCliRecords(path.join(base, 'record')), [{ name: 'npm', args: ['publish', 'x'], cwd: base }]);
  for (const name of ['tar', 'git', 'sh']) assert.ok(fs.statSync(path.join(bin, name)).mode & 0o100, name);
});

test('fixture: makeTarball は ustar の .tgz を作る（checksum・size・中身）。資格情報と stdin の形', (t) => {
  const base = makeTmp('npm-fixture-test-');
  t.after(() => rmTmp(base));
  const file = R.makeTarball(path.join(base, 'sub', 'p.tgz'), { 'package/package.json': '{"name":"a"}', 'package/index.js': Buffer.from('1\n') });
  const buf = zlib.gunzipSync(fs.readFileSync(file));
  assert.equal(buf.length % 512, 0);
  const h = buf.subarray(0, 512);
  assert.equal(h.subarray(0, 20).toString('latin1'), 'package/package.json');
  assert.equal(parseInt(h.subarray(124, 135).toString('latin1'), 8), 12);
  assert.equal(h.subarray(257, 263).toString('latin1'), 'ustar\0');
  let sum = 0;
  for (let i = 0; i < 512; i++) sum += i >= 148 && i < 156 ? 32 : h[i];
  assert.equal(parseInt(h.subarray(148, 154).toString('latin1'), 8), sum);
  assert.equal(buf.subarray(512, 524).toString('utf8'), '{"name":"a"}');
  assert.ok(buf.subarray(buf.length - 1024).every((b) => b === 0));
  assert.throws(() => R.makeTarball(path.join(base, 'l.tgz'), { ['x'.repeat(101)]: '' }));

  assert.deepEqual(R.privateCred('http://127.0.0.1:1/', { expiresAt: 'x' }), { kind: 'private-registry', registry: 'http://127.0.0.1:1/', token: R.TOKEN, expiresAt: 'x' });
  assert.equal(R.stdinOf({ a: 1 }), '{"credentialRef":"npm","credentials":{"a":1}}\n');
});
