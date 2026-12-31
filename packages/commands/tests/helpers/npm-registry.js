'use strict';
// #108 npm publish の独立試験の共通: loopback の合成 registry、接続を数えるだけの合成 proxy、
// 外部 CLI の起動を記録する stub、tar CLI を使わない tarball の作成、合成の資格情報。
// 実の registry・実の秘密は使わない（127.0.0.1 だけ）。

const fs = require('node:fs');
const http = require('node:http');
const net = require('node:net');
const path = require('node:path');
const zlib = require('node:zlib');

// 合成の値。redactor の「形による伏せ」に当たらない形にする。
const TOKEN = 'synthetic-registered-credential-value-0001';

/**
 * 合成の registry（127.0.0.1 の空き port）。受けた要求を requests に溜める（{ method, url, headers, body }）。
 * 既定の応答: GET <prefix>-/ping は 200、prefix の下の PUT は 201、他は 404。
 * handler(record) が { status, headers?, body? } を返せば、それを応答にする（Promise でもよい）。
 */
async function startRegistry({ prefix = '/', handler } = {}) {
  if (!prefix.startsWith('/')) prefix = '/' + prefix;
  if (!prefix.endsWith('/')) prefix += '/';
  const requests = [];
  const server = http.createServer((req, res) => {
    const chunks = [];
    req.on('data', (c) => chunks.push(c));
    req.on('end', async () => {
      const record = { method: req.method, url: req.url, headers: req.headers, body: Buffer.concat(chunks) };
      requests.push(record);
      const send = ({ status, headers = {}, body = {} }) => {
        const raw = Buffer.isBuffer(body) || typeof body === 'string';
        res.writeHead(status, raw ? headers : { 'Content-Type': 'application/json', ...headers });
        res.end(raw ? body : JSON.stringify(body));
      };
      let custom;
      try {
        custom = handler && (await handler(record));
      } catch (e) {
        return send({ status: 500, body: { error: 'handler: ' + e.message } });
      }
      if (custom) return send(custom);
      if (req.method === 'GET' && req.url === prefix + '-/ping') return send({ status: 200, body: {} });
      if (req.method === 'PUT' && req.url.startsWith(prefix)) return send({ status: 201, body: { ok: true } });
      return send({ status: 404, body: { error: 'not found' } });
    });
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const { port } = server.address();
  const origin = `http://127.0.0.1:${port}`;
  return {
    url: origin + prefix,
    origin,
    port,
    prefix,
    requests,
    pings: () => requests.filter((x) => x.method === 'GET' && x.url.split('?')[0].endsWith('-/ping')),
    puts: () => requests.filter((x) => x.method === 'PUT'),
    withAuth: () => requests.filter((x) => 'authorization' in x.headers),
    close: () =>
      new Promise((r) => {
        server.close(() => r());
        if (server.closeAllConnections) server.closeAllConnections();
      }),
  };
}

/** 合成の proxy。接続を数えるだけで、何も中継しない。connections の要素は { firstBytes }。 */
async function startProxyRecorder() {
  const connections = [];
  const sockets = new Set();
  const server = net.createServer((sock) => {
    const rec = { firstBytes: '' };
    connections.push(rec);
    sockets.add(sock);
    const timer = setTimeout(() => sock.destroy(), 200);
    sock.once('data', (c) => {
      rec.firstBytes = c.toString('latin1').slice(0, 200);
      sock.destroy();
    });
    sock.on('error', () => {});
    sock.on('close', () => {
      clearTimeout(timer);
      sockets.delete(sock);
    });
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const { port } = server.address();
  return {
    url: `http://127.0.0.1:${port}`,
    port,
    connections,
    close: () =>
      new Promise((r) => {
        for (const s of sockets) s.destroy();
        server.close(() => r());
      }),
  };
}

/** 外部 CLI の stub を binDir に置く。起動されると recordDir に <name>-<pid>.cli.json（{ name, args, cwd }）を書いて 0 で終わる。 */
function makeCliRecorders(binDir, recordDir, names = ['npm', 'tar', 'git', 'sh']) {
  fs.mkdirSync(binDir, { recursive: true });
  fs.mkdirSync(recordDir, { recursive: true });
  for (const name of names) {
    const file = path.join(binDir, name);
    fs.writeFileSync(
      file,
      `#!${process.execPath}\n'use strict';\nconst fs = require('node:fs');\nconst path = require('node:path');\n` +
        `fs.writeFileSync(path.join(${JSON.stringify(path.resolve(recordDir))}, ${JSON.stringify(name)} + '-' + process.pid + '.cli.json'), ` +
        `JSON.stringify({ name: ${JSON.stringify(name)}, args: process.argv.slice(2), cwd: process.cwd() }));\n`,
    );
    fs.chmodSync(file, 0o755);
  }
  return binDir;
}

function readCliRecords(recordDir) {
  if (!fs.existsSync(recordDir)) return [];
  return fs
    .readdirSync(recordDir)
    .filter((f) => f.endsWith('.cli.json'))
    .sort()
    .map((f) => JSON.parse(fs.readFileSync(path.join(recordDir, f), 'utf8')));
}

/** tar CLI を使わずに .tgz を作る（ustar。entries は { '<name>': string | Buffer }）。 */
function makeTarball(file, entries) {
  const blocks = [];
  for (const [name, content] of Object.entries(entries)) {
    const data = Buffer.isBuffer(content) ? content : Buffer.from(String(content), 'utf8');
    if (Buffer.byteLength(name) > 100) throw new Error(`name が 100 byte を超える: ${name}`);
    const h = Buffer.alloc(512);
    h.write(name, 0, 'utf8');
    h.write('0000644\0', 100, 'latin1');
    h.write('0000000\0', 108, 'latin1');
    h.write('0000000\0', 116, 'latin1');
    h.write(data.length.toString(8).padStart(11, '0') + '\0', 124, 'latin1');
    h.write('00000000000\0', 136, 'latin1');
    h.write('        ', 148, 'latin1');
    h.write('0', 156, 'latin1');
    h.write('ustar\0', 257, 'latin1');
    h.write('00', 263, 'latin1');
    let sum = 0;
    for (const b of h) sum += b;
    h.write(sum.toString(8).padStart(6, '0') + '\0 ', 148, 'latin1');
    blocks.push(h, data, Buffer.alloc((512 - (data.length % 512)) % 512));
  }
  blocks.push(Buffer.alloc(1024));
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, zlib.gzipSync(Buffer.concat(blocks)));
  return file;
}

/** #101 の登録の型（14.11.1）の private-registry の合成の資格情報。 */
function privateCred(registryUrl, over = {}) {
  return { kind: 'private-registry', registry: registryUrl, token: TOKEN, expiresAt: null, ...over };
}

/** Server が葉へ渡す stdin の 1 行の JSON。 */
function stdinOf(credentials, credentialRef = 'npm') {
  return JSON.stringify({ credentialRef, credentials }) + '\n';
}

module.exports = { TOKEN, startRegistry, startProxyRecorder, makeCliRecorders, readCliRecords, makeTarball, privateCred, stdinOf };
