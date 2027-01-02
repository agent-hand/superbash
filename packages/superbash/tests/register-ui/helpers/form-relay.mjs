// 中継 form の試験（Issue #214 T5b、ADR 0008）の土台。実際の superbash（HTTP）を隔離して起動し、合成の https の宛先で POST を数える。
// 実 provider へは届かない: 合成の宛先は 127.0.0.1 だけで、github の葉の宛先（github.com）は Chrome の中で合成の宛先へ差し替え、他の名前は解決しない。
import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { chmodSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer, request } from 'node:http';
import { createServer as createTlsServer } from 'node:https';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '../../../../..');
const BIN = process.env.SUPERBASH_TEST_BIN ?? path.join(ROOT, 'target/debug/superbash');
export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
export const waitFor = async (fn, what, ms = 15000) => {
  const end = Date.now() + ms;
  for (;;) {
    const v = await fn();
    if (v) return v;
    if (Date.now() > end) throw new Error(`時間内（${ms}ms）に成立しない: ${what}`);
    await sleep(50);
  }
};
const listen = async (server) => {
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  return server.address().port;
};

// 合成の登録コマンド。command の名前で、返す form を変える。
const LEAF = (sink, other) => `#!/usr/bin/env node
'use strict';
let buf = '';
process.stdin.on('data', (d) => { buf += d; });
process.stdin.on('end', () => {
  const name = process.argv[2].replace(/-reg$/, '');
  const req = JSON.parse(buf);
  const state = (req.start ?? req.context).state;
  const form = (auto, fields = { manifest: 'SYNTH-' + name }) => ({ kind: 'interaction', url: ${JSON.stringify(sink)} + '/apps/new?state=' + state, post: { fields }, ...(auto ? { autoSubmit: true } : {}), wait: { type: 'callback' }, context: { name } });
  let out;
  if (name === 'elsewhere') out = { ...form(true), url: ${JSON.stringify(other)} + '/apps/new?state=' + state };
  else if (name === 'manual') out = form(false);
  else if (name === 'clobber') out = form(true, { submit: 'v1', querySelector: 'v2', forms: 'v3' });
  else if (name === 'asks' && req.op === 'begin') out = { kind: 'input', context: {}, screen: { title: '追加の入力', fields: [{ name: 'owner', label: '対象', type: 'text', required: true }] } };
  else out = form(true);
  process.stdout.write(JSON.stringify(out) + '\\n');
});
`;
const command = (name, origin) => ({
  name,
  ...(origin ? { autoSubmitOrigin: origin } : {}),
  description: `合成の command（${name}）。`,
  tool: 'reg-cli',
  register: { available: true, credentialRef: name, screen: { title: `${name} の登録`, fields: [] }, submit: { command: `${name} ${name}-reg` } },
  subcommands: [{ name: `${name}-reg`, description: '合成の葉。', spec: { usage: `reg-cli ${name}-reg`, in: { options: {} } } }],
});

/** https の合成の宛先。受けた要求を hits に残す。 */
async function startSink(work) {
  const [key, cert] = ['sink.key', 'sink.crt'].map((f) => path.join(work, f));
  const r = spawnSync('openssl', ['req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '2', '-subj', '/CN=127.0.0.1', '-keyout', key, '-out', cert], { encoding: 'utf8' });
  assert.equal(r.status, 0, `openssl: ${r.stderr}`);
  const hits = [];
  const server = createTlsServer({ key: readFileSync(key), cert: readFileSync(cert) }, (req, res) => {
    let body = '';
    req.on('data', (d) => { body += d; }).on('end', () => {
      if (!req.url.startsWith('/favicon')) hits.push({ method: req.method, host: req.headers.host, path: req.url.split('?')[0], referer: req.headers.referer, fields: Object.fromEntries(new URLSearchParams(body)) });
      res.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }).end('<title>sink</title><p>合成の宛先</p>');
    });
  });
  const port = await listen(server);
  return { hits, port, url: `https://127.0.0.1:${port}`, other: `https://127.0.0.2:${port}`, stop: () => { server.closeAllConnections(); server.close(); } };
}

/** superbash と合成の宛先を起動する。 */
export async function startRelay() {
  assert.ok(existsSync(BIN), `superbash の実行 file が無い（先に cargo build）: ${BIN}`);
  const work = mkdtempSync(path.join(os.tmpdir(), 'superbash-214-'));
  const sink = await startSink(work);
  const git = (cwd, ...args) => {
    const env = { PATH: process.env.PATH, GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null' };
    const r = spawnSync('git', ['-c', 'user.name=test', '-c', 'user.email=test@example.invalid', '-c', 'init.defaultBranch=main', ...args], { cwd, env, encoding: 'utf8' });
    assert.equal(r.status, 0, `git ${args[0]}: ${r.stderr}`);
  };
  const publish = (name, write) => {
    const src = path.join(work, `src-${name}`);
    mkdirSync(src, { recursive: true });
    write(src);
    mkdirSync(path.join(work, 'gh/acme'), { recursive: true });
    git(src, 'init', '-q');
    git(src, 'add', '-A');
    git(src, 'commit', '-q', '-m', 'fixture');
    git(src, 'clone', '-q', '--bare', '.', path.join(work, `gh/acme/${name}.git`));
  };
  const put = (dir, file, text) => {
    mkdirSync(path.dirname(path.join(dir, file)), { recursive: true });
    writeFileSync(path.join(dir, file), text);
  };
  // 合成の宛先は、ここで明示に許す。noallow は許しが無く、elsewhere は許した origin と違う宛先（host の名前だけ違う同じ sink）を返す。
  const commands = [...['auto', 'manual', 'clobber', 'asks', 'elsewhere'].map((n) => command(n, sink.url)), command('noallow')];
  publish('tools', (d) => {
    put(d, '.manifest/toolconfig.json', JSON.stringify({ name: 'relay-214-tools', description: '中継 form の試験用の合成の toolset', owner: { name: 'example' }, tools: { 'reg-cli': { entry: 'main.js' } }, commands: commands }));
    put(d, 'package.json', JSON.stringify({ name: 'relay-214-tools', version: '0.1.0', files: ['.manifest/', 'tools/'] }));
    put(d, 'tools/reg-cli/main.js', LEAF(sink.url, sink.other));
    chmodSync(path.join(d, 'tools/reg-cli/main.js'), 0o755);
  });
  // 実際の github の葉（commit 済みの dist）
  publish('commands', (d) => {
    for (const f of ['.manifest', 'tools', 'package.json']) cpSync(path.join(ROOT, 'packages/commands', f), path.join(d, f), { recursive: true });
  });
  publish('consumer', (d) => put(d, '.superbash.json', JSON.stringify([{ version: '1.0.0', toolset: [{ name: 'reg-cli', source: 'acme@tools' }, { name: 'github', source: 'acme@commands' }] }])));
  mkdirSync(path.join(work, 'home'));
  const child = spawn(BIN, ['--host', '127.0.0.1', '--port', '0'], {
    cwd: work,
    env: {
      PATH: process.env.PATH,
      HOME: path.join(work, 'home'),
      npm_config_cache: path.join(work, 'npm-cache'),
      npm_config_prefix: path.join(work, 'npm-prefix'),
      npm_config_update_notifier: 'false',
      GIT_CONFIG_COUNT: '1',
      GIT_CONFIG_KEY_0: `url.file://${path.join(work, 'gh')}/.insteadOf`,
      GIT_CONFIG_VALUE_0: 'https://github.com/',
    },
    stdio: ['ignore', 'pipe', 'ignore'],
  });
  let out = '';
  child.stdout.on('data', (d) => { out += d; });
  const base = await waitFor(() => /listening on (http:\S+)/.exec(out)?.[1], 'superbash の起動', 60000);
  const endpoint = `${base}?repo=${encodeURIComponent('acme@consumer')}`;
  let session;
  let seq = 0;
  const post = async (message) => {
    const headers = { 'content-type': 'application/json', accept: 'application/json, text/event-stream', 'x-superbash-project': 'relay-214', ...(session ? { 'mcp-session-id': session } : {}) };
    const r = await fetch(endpoint, { method: 'POST', headers, body: JSON.stringify(message), signal: AbortSignal.timeout(60000) });
    session = r.headers.get('mcp-session-id') ?? session;
    return r.text();
  };
  const rpc = async (method, params) => {
    const id = ++seq;
    const text = await post({ jsonrpc: '2.0', id, method, params });
    const lines = text.split(/\r?\n/).filter((l) => l.startsWith('data:')).map((l) => l.slice(5).trim()).filter(Boolean);
    const m = (lines.length ? lines : [text]).map((l) => JSON.parse(l)).find((v) => v.id === id);
    assert.ok(m?.result, `${method} の結果が無い`);
    return m.result;
  };
  await rpc('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'relay-214', version: '0' } });
  await post({ jsonrpc: '2.0', method: 'notifications/initialized' });
  const tool = async (name, args) => (await rpc('tools/call', { name, arguments: args })).structuredContent;
  return {
    sink,
    tool,
    /** 一覧の登録と同じ register_submit を送り、結果を返す */
    submit: (name) => tool('register_submit', { uri: `ui://superbash/register?command=${name}`, values: {} }),
    stop: async () => {
      child.kill('SIGTERM');
      sink.stop();
      rmSync(work, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
    },
  };
}

/** browser を使わない要求。header は渡した物だけ（Node の fetch は Sec-Fetch-Mode を足すので使わない）。 */
export const raw = (url, { method = 'GET', headers = {} } = {}) =>
  new Promise((resolve, reject) => {
    request(url, { method, headers }, (res) => {
      let body = '';
      res.on('data', (d) => { body += d; }).on('end', () => resolve({ status: res.statusCode, headers: res.headers, body }));
    }).on('error', reject).end();
  });
export const NAVIGATION = { 'sec-fetch-mode': 'navigate', 'sec-fetch-dest': 'document' };

/** 中継 form を開く側の page（Host の代り）。/go は画面遷移、/embed は iframe、/fetch は fetch、/prefetch・/prerender は先読み。 */
export async function startOpener() {
  const pages = {
    '/go': (u) => `<script>location.href=${u}</script>`,
    '/embed': (u) => `<iframe></iframe><script>document.querySelector('iframe').src=${u}</script>`,
    '/fetch': (u) => `<script>fetch(${u},{mode:'no-cors'}).finally(()=>{document.title='done'})</script>`,
    '/prefetch': (u) => `<script>const s=document.createElement('script');s.type='speculationrules';s.textContent=JSON.stringify({prefetch:[{source:'list',urls:[${u}],eagerness:'immediate'}]});document.head.append(s)</script>`,
    '/prerender': (u) => `<script>const s=document.createElement('script');s.type='speculationrules';s.textContent=JSON.stringify({prerender:[{source:'list',urls:[${u}],eagerness:'immediate'}]});document.head.append(s)</script>`,
  };
  const server = createServer((req, res) => {
    const u = new URL(req.url, 'http://x');
    const page = pages[u.pathname];
    res.writeHead(page ? 200 : 404, { 'content-type': 'text/html; charset=utf-8' }).end(page ? `<!doctype html><title>opener</title><body>${page(JSON.stringify(u.searchParams.get('u')))}` : '');
  });
  const port = await listen(server);
  return { url: (kind, target) => `http://127.0.0.1:${port}/${kind}?u=${encodeURIComponent(target)}`, stop: () => { server.closeAllConnections(); server.close(); } };
}

const CHROME = [
  process.env.SUPERBASH_TEST_CHROME,
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/Applications/Chromium.app/Contents/MacOS/Chromium',
  '/usr/bin/google-chrome',
  '/usr/bin/chromium',
].find((c) => c && existsSync(c));

/** headless Chrome。127.0.0.1 以外は、github.com だけを合成の宛先へ差し替え、残りは名前を解決しない。 */
export async function startChrome(sinkPort) {
  assert.ok(CHROME, 'Chrome が無い（SUPERBASH_TEST_CHROME で指定する）');
  const profile = mkdtempSync(path.join(os.tmpdir(), 'superbash-214-chrome-'));
  const rules = `MAP github.com:443 127.0.0.1:${sinkPort}, MAP * ~NOTFOUND, EXCLUDE 127.0.0.1`;
  const chrome = spawn(CHROME, ['--headless=new', '--disable-gpu', '--no-first-run', '--no-default-browser-check', '--no-proxy-server', '--disable-background-networking', '--ignore-certificate-errors', `--host-resolver-rules=${rules}`, `--user-data-dir=${profile}`, '--remote-debugging-port=0', 'about:blank'], { stdio: 'ignore' });
  const portFile = path.join(profile, 'DevToolsActivePort');
  const port = await waitFor(() => existsSync(portFile) && readFileSync(portFile, 'utf8').split('\n')[0], 'Chrome の DevTools の port');
  return {
    /** 新しい tab で url を開く */
    open: async (url) => {
      const info = await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: 'PUT' })).json();
      const ws = new WebSocket(info.webSocketDebuggerUrl);
      await new Promise((r, j) => { ws.onopen = r; ws.onerror = () => j(new Error('CDP へ繋げない')); });
      let id = 0;
      const pending = new Map();
      ws.onmessage = (e) => { const m = JSON.parse(e.data); pending.get(m.id)?.(m); pending.delete(m.id); };
      const send = (method, params = {}) => new Promise((resolve, reject) => {
        const n = ++id;
        pending.set(n, (m) => (m.error ? reject(new Error(`${method}: ${m.error.message}`)) : resolve(m.result)));
        ws.send(JSON.stringify({ id: n, method, params }));
      });
      const evaluate = async (expression) => (await send('Runtime.evaluate', { expression, returnByValue: true })).result.value;
      await send('Page.enable');
      const go = async (to) => (await send('Page.navigate', { url: to })).errorText;
      const errorText = await go(url);
      return { go, evaluate, errorText, title: () => evaluate('document.title').catch(() => ''), close: async () => { ws.close(); await fetch(`http://127.0.0.1:${port}/json/close/${info.id}`); } };
    },
    stop: async () => {
      chrome.kill('SIGKILL');
      await sleep(100);
      rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
    },
  };
}
