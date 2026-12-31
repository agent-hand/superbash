// 設定一覧から個別の登録画面へ resources/read で進む事の結合試験（Issue #231 の T3、ADR 0007）。
//
// 実際の superbash（HTTP）を起動し、その resources/read が返した設定メニューの HTML（製品の View そのもの）を
// headless Chrome の sandbox iframe に載せる。親ページは合成 Host で、View の tools/call・resources/read を
// superbash へ中継し、全ての message を記録する。登録コマンド・値・認可の URL は合成で、外へは繋がない。
//
// 実行: cd packages/superbash && cargo build && node --test tests/register-ui/settings-nav-231.test.mjs
// - SUPERBASH_TEST_BIN: superbash の実行 file（既定は repo の target/debug/superbash）
// - SUPERBASH_TEST_CHROME: Chrome の実行 file
// - SUPERBASH_TEST_CAPTURE_DIR: 指定した時だけ、画面の画像と記録（evidence.json）、superbash の応答そのまま
//   （rpc-<project>.jsonl。1 行が要求 1 つ。値は合成）をその dir に書く
import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { appendFileSync, chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const BIN = process.env.SUPERBASH_TEST_BIN ?? path.resolve(HERE, '../../../../target/debug/superbash');
const CAPTURE = process.env.SUPERBASH_TEST_CAPTURE_DIR;
const REGISTER_URI = 'ui://superbash/register';
const SETTINGS_URI = 'ui://superbash/settings';
const AUTH_URL = 'http://127.0.0.1:9/synth/authorize';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const waitFor = async (fn, what, ms = 20000) => {
  const end = Date.now() + ms;
  for (;;) {
    const v = await fn();
    if (v) return v;
    if (Date.now() > end) throw new Error(`時間内（${ms}ms）に成立しない: ${what}`);
    await sleep(100);
  }
};

// 合成の登録コマンド。begin → 追加入力 → 認可待ち（poll）→ gate の file が出来たら完了。
const LEAF = (dir) => `#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
let buf = '';
process.stdin.on('data', (d) => { buf += d; });
process.stdin.on('end', () => {
  const name = process.argv[2].replace(/-reg$/, '');
  const req = JSON.parse(buf);
  const context = { mark: 'synth-231' };
  const wait = { type: 'poll', retryAfterMs: 1000 };
  let out;
  if (req.op === 'begin') {
    out = { kind: 'input', context, screen: { title: name + ' の追加入力', fields: [{ name: 'perm', label: '権限', type: 'select', required: true, options: [{ value: 'p1', label: '読取り' }] }] } };
  } else if (req.event.type === 'input') {
    out = { kind: 'interaction', url: ${JSON.stringify(AUTH_URL)} + '?for=' + name, wait, context };
  } else if (fs.existsSync(${JSON.stringify(dir)} + '/gate-' + name)) {
    out = { kind: 'completed', target: 't1', credentials: { secret: 'synthetic-secret-231' } };
  } else {
    out = { kind: 'pending', retryAfterMs: 1000, context };
  }
  process.stdout.write(JSON.stringify(out) + '\\n');
});
`;

const command = (name, registers) => ({
  name,
  description: `合成の command（${name}）。`,
  tool: 'reg-cli',
  ...(registers
    ? {
        register: {
          available: true,
          credentialRef: name,
          screen: { title: `${name} の登録`, fields: [{ name: 'target', label: '対象', required: true }] },
          submit: { command: `${name} ${name}-reg` },
        },
      }
    : {}),
  subcommands: [{ name: `${name}-reg`, description: '合成の葉。', spec: { usage: `reg-cli ${name}-reg`, in: { options: {} } } }],
});

let work;
let child;
let endpoint;

// 使い捨ての bare repo（供給側・利用側）を作り、隔離した HOME で superbash を起動する。
before(async () => {
  if (CAPTURE) mkdirSync(CAPTURE, { recursive: true });
  assert.ok(existsSync(BIN), `superbash の実行 file が無い（先に cargo build）: ${BIN}`);
  work = mkdtempSync(path.join(os.tmpdir(), 'superbash-231-'));
  const git = (cwd, ...args) => {
    const env = { PATH: process.env.PATH, GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null' };
    const r = spawnSync('git', ['-c', 'user.name=test', '-c', 'user.email=test@example.invalid', '-c', 'init.defaultBranch=main', ...args], { cwd, env, encoding: 'utf8' });
    assert.equal(r.status, 0, `git ${args.join(' ')}: ${r.stderr}`);
  };
  const publish = (name, files) => {
    const src = path.join(work, `src-${name}`);
    for (const [file, text] of Object.entries(files)) {
      mkdirSync(path.dirname(path.join(src, file)), { recursive: true });
      writeFileSync(path.join(src, file), text);
      if (file.endsWith('main.js')) chmodSync(path.join(src, file), 0o755);
    }
    mkdirSync(path.join(work, 'gh/acme'), { recursive: true });
    git(src, 'init', '-q');
    git(src, 'add', '-A');
    git(src, 'commit', '-q', '-m', 'fixture');
    git(src, 'clone', '-q', '--bare', '.', path.join(work, `gh/acme/${name}.git`));
  };
  publish('tools', {
    '.manifest/toolconfig.json': JSON.stringify({
      name: 'nav-231-tools',
      description: '設定一覧からの遷移の試験用の合成の toolset',
      owner: { name: 'example' },
      tools: { 'reg-cli': { entry: 'main.js' } },
      commands: [command('alpha', true), command('beta', true), command('gamma', false)],
    }),
    'package.json': JSON.stringify({ name: 'nav-231-tools', version: '0.1.0', files: ['.manifest/', 'tools/'] }),
    'tools/reg-cli/main.js': LEAF(work),
  });
  publish('consumer', { '.superbash.json': JSON.stringify([{ version: '1.0.0', toolset: [{ name: 'reg-cli', source: 'acme@tools' }] }]) });
  mkdirSync(path.join(work, 'home'));
  child = spawn(BIN, ['--host', '127.0.0.1', '--port', '0'], {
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
  endpoint = `${base}?repo=${encodeURIComponent('acme@consumer')}`;
});

after(() => {
  child?.kill('SIGTERM');
  if (work) rmSync(work, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
});

/** superbash への MCP の接続 1 つ。rpc は JSON-RPC の応答（result か error）をそのまま返す。 */
async function connect(project) {
  let session;
  let nextId = 0;
  const post = async (message) => {
    const headers = { 'content-type': 'application/json', accept: 'application/json, text/event-stream', 'x-superbash-project': project };
    if (session) headers['mcp-session-id'] = session;
    const r = await fetch(endpoint, { method: 'POST', headers, body: JSON.stringify(message), signal: AbortSignal.timeout(120000) });
    session = r.headers.get('mcp-session-id') ?? session;
    return r.text();
  };
  const rpc = async (method, params) => {
    const id = ++nextId;
    const text = await post({ jsonrpc: '2.0', id, method, params });
    const lines = text.split(/\r?\n/).filter((l) => l.startsWith('data:')).map((l) => l.slice(5).trim()).filter(Boolean);
    const found = (lines.length ? lines : [text]).map((l) => JSON.parse(l)).find((m) => m.id === id);
    assert.ok(found, `${method} の応答が無い: ${text.slice(0, 300)}`);
    if (CAPTURE) appendFileSync(path.join(CAPTURE, `rpc-${project}.jsonl`), `${JSON.stringify({ method, params, response: found })}\n`);
    return found;
  };
  const init = await rpc('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'nav-231', version: '0' } });
  assert.equal(init.result?.serverInfo?.name, 'superbash');
  await post({ jsonrpc: '2.0', method: 'notifications/initialized' });
  return rpc;
}

const HOST_HTML = `<!doctype html><meta charset="utf-8"><style>html,body{margin:0}iframe{display:block;border:0;width:100vw;height:100vh}</style><body><script>
(async () => {
  const H = window.__host = { log: [], opened: [], closed: [] };
  const init = await (await fetch('/init.json')).json();
  const f = document.createElement('iframe');
  f.setAttribute('sandbox', 'allow-scripts');
  f.srcdoc = init.html;
  const post = (m) => f.contentWindow.postMessage({ jsonrpc: '2.0', ...m }, '*');
  addEventListener('message', async (e) => {
    if (e.source !== f.contentWindow) return;
    const m = e.data;
    if (typeof m?.method !== 'string') return;
    H.log.push({ method: m.method, params: m.params });
    if (m.method === 'ui/initialize') return post({ id: m.id, result: { protocolVersion: m.params.protocolVersion, hostInfo: { name: 'synthetic-host', version: '0' }, hostCapabilities: { serverTools: {}, serverResources: {}, experimental: { 'auth-webview': { available: true } } }, hostContext: { theme: 'light' } } });
    if (m.method === 'ui/notifications/initialized') return post({ method: 'ui/notifications/tool-result', params: init.opened });
    if (m.method === 'auth-webview/open') { H.opened.push(m.params); return post({ id: m.id, result: {} }); }
    if (m.method === 'auth-webview/close') { H.closed.push(m.params); return post({ id: m.id, result: {} }); }
    if (m.method === 'tools/call' || m.method === 'resources/read') {
      const r = await (await fetch('/rpc', { method: 'POST', body: JSON.stringify({ method: m.method, params: m.params }) })).json();
      return post({ id: m.id, ...(r.error ? { error: r.error } : { result: r.result }) });
    }
    if (m.id !== undefined) post({ id: m.id, error: { code: -32601, message: 'Method not found' } });
  });
  document.body.append(f);
  document.title = 'host-ready';
})();
</script>`;

const CHROME = [
  process.env.SUPERBASH_TEST_CHROME,
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/Applications/Chromium.app/Contents/MacOS/Chromium',
  '/usr/bin/google-chrome',
  '/usr/bin/chromium',
].find((c) => c && existsSync(c));

const evidence = {};

/**
 * 合成 Host で設定メニューを開く。Host が open_settings を呼び、その結果をそのまま View へ渡す。
 * edit は、結果を渡す前に変える関数（server に無い名前の行を混ぜる試験だけで使う）。
 */
async function openSettings(t, project, edit = (r) => r) {
  assert.ok(CHROME, 'Chrome が無い（SUPERBASH_TEST_CHROME で指定する）');
  const rpc = await connect(project);
  const html = (await rpc('resources/read', { uri: SETTINGS_URI })).result.contents[0].text;
  const opened = edit((await rpc('tools/call', { name: 'open_settings', arguments: {} })).result);
  const http = createServer(async (req, res) => {
    const json = (v) => res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(v));
    if (req.url === '/') return res.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }).end(HOST_HTML);
    if (req.url === '/init.json') return json({ html, opened });
    if (req.url !== '/rpc') return res.writeHead(404).end();
    let body = '';
    for await (const chunk of req) body += chunk;
    const { method, params } = JSON.parse(body);
    return json(await rpc(method, params).catch((e) => ({ error: { code: -32000, message: String(e.message) } })));
  });
  await new Promise((r) => http.listen(0, '127.0.0.1', r));
  const profile = mkdtempSync(path.join(os.tmpdir(), 'superbash-231-chrome-'));
  const chrome = spawn(CHROME, ['--headless=new', '--disable-gpu', '--no-first-run', '--no-default-browser-check', '--window-size=720,420', `--user-data-dir=${profile}`, '--remote-debugging-port=0', 'about:blank'], { stdio: 'ignore' });
  let ws;
  t.after(async () => {
    ws?.close();
    chrome.kill('SIGKILL');
    http.closeAllConnections();
    http.close();
    await sleep(100);
    rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
  });
  const portFile = path.join(profile, 'DevToolsActivePort');
  const port = await waitFor(() => existsSync(portFile) && readFileSync(portFile, 'utf8').split('\n')[0], 'Chrome の DevTools の port');
  const page = await waitFor(async () => (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find((p) => p.type === 'page'), 'Chrome の page');
  ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((r, j) => { ws.onopen = r; ws.onerror = () => j(new Error('CDP へ繋げない')); });
  let seq = 0;
  const pending = new Map();
  let frame = null;
  const thrown = [];
  ws.onmessage = (e) => {
    const m = JSON.parse(e.data);
    pending.get(m.id)?.(m);
    pending.delete(m.id);
    if (m.method === 'Target.attachedToTarget' && m.params.targetInfo.type === 'iframe') frame = { sessionId: m.params.sessionId };
    if (m.method === 'Runtime.exceptionThrown') thrown.push(m.params);
  };
  const send = (method, params = {}, sessionId) => new Promise((resolve, reject) => {
    const id = ++seq;
    pending.set(id, (m) => (m.error ? reject(new Error(`${method}: ${m.error.message}`)) : resolve(m.result)));
    ws.send(JSON.stringify({ id, method, params, sessionId }));
  });
  const evaluate = async (expression, ctx = {}) => {
    const r = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true, contextId: ctx.contextId }, ctx.sessionId);
    if (r.exceptionDetails) throw new Error(`評価の誤り: ${JSON.stringify(r.exceptionDetails).slice(0, 400)}`);
    return r.result.value;
  };
  await send('Runtime.enable');
  await send('Page.enable');
  await send('Target.setAutoAttach', { autoAttach: true, waitForDebuggerOnStart: false, flatten: true });
  await send('Page.navigate', { url: `http://127.0.0.1:${http.address().port}/` });
  await waitFor(async () => (await evaluate('document.title')) === 'host-ready', '合成 Host の用意');
  await sleep(500);
  if (frame) await send('Runtime.enable', {}, frame.sessionId);
  else {
    const child = (await send('Page.getFrameTree')).frameTree.childFrames[0].frame;
    frame = { contextId: (await send('Page.createIsolatedWorld', { frameId: child.id })).executionContextId };
  }
  const inView = (body) => evaluate(`(() => { ${body} })()`, frame);
  const host = async () => JSON.parse(await evaluate('JSON.stringify(window.__host)'));
  const view = {
    rpc,
    thrown,
    host,
    text: () => inView('return document.body.innerText;'),
    rows: async () => JSON.parse(await inView(`return JSON.stringify([...document.querySelectorAll('#settings-items tr')].map((r) => [...r.children].map((c) => c.textContent)));`)),
    /** 見えていて押せる button を文字で探して押す。row を渡すと、その command の行の中だけを見る */
    click: async (label, row) => {
      const ok = await inView(`const root = ${row ? `document.querySelector('tr[data-command="${row}"]')` : 'document'}; const b = [...root.querySelectorAll('button')].find((n) => n.textContent === ${JSON.stringify(label)} && n.getClientRects().length && !n.disabled); b?.click(); return Boolean(b);`);
      assert.ok(ok, `button「${label}」（${row ?? '全体'}）を押せない`);
    },
    fill: (name, value) => inView(`document.querySelector('[name="${name}"]').value = ${JSON.stringify(value)};`),
    see: (want) => waitFor(async () => (await view.text()).includes(want), `画面の「${want}」`),
    calls: async (name) => (await host()).log.filter((m) => m.method === 'tools/call' && m.params.name === name).map((m) => m.params.arguments),
    reads: async () => (await host()).log.filter((m) => m.method === 'resources/read').map((m) => m.params.uri),
    shot: async (name) => {
      if (!CAPTURE) return;
      const { data } = await send('Page.captureScreenshot', { format: 'png' });
      writeFileSync(path.join(CAPTURE, `${name}.png`), Buffer.from(data, 'base64'));
      const h = await host();
      evidence[name] = { text: await view.text(), requests: h.log.filter((m) => m.method === 'tools/call' || m.method === 'resources/read').map((m) => (m.method === 'tools/call' ? `tools/call ${m.params.name}` : `resources/read ${m.params.uri}`)) };
      writeFileSync(path.join(CAPTURE, 'evidence.json'), `${JSON.stringify(evidence, null, 2)}\n`);
    },
  };
  await waitFor(async () => (await view.rows()).length > 0, '設定一覧の行');
  return view;
}

/** 登録画面を開いた後、追加入力を経て認可待ちまで進める。 */
async function submitUntilWaiting(v, name) {
  await v.see(`${name} の登録`);
  await v.fill('target', 't1');
  await v.click('登録');
  await v.see(`${name} の追加入力`);
  await v.fill('perm', 'p1');
}

test('NAV-01 登録の button は register_tool を呼ばず resources/read で進み、begin・continue・status・完了・戻るが動く', { timeout: 120000 }, async (t) => {
  const v = await openSettings(t, 'nav-01');
  assert.deepEqual(await v.rows(), [['alpha', '未登録', '登録'], ['beta', '未登録', '登録'], ['gamma', '資格不要', '']]);
  await v.shot('231-01-settings-list');

  await v.click('登録', 'alpha');
  await v.see('alpha の登録');
  assert.deepEqual(await v.reads(), [`${REGISTER_URI}?command=alpha`]);
  await v.shot('231-02-register-alpha');

  await submitUntilWaiting(v, 'alpha');
  await v.shot('231-03-register-continue');
  const submits = await v.calls('register_submit');
  assert.deepEqual(submits, [{ uri: `${REGISTER_URI}?command=alpha`, values: { target: 't1' } }]);
  const stepReads = await v.reads();
  assert.equal(stepReads.length, 2);
  assert.match(stepReads[1], /^ui:\/\/superbash\/register\?step=/);

  await v.click('登録');
  await waitFor(async () => (await v.calls('register_status')).length > 0, 'register_status');
  assert.deepEqual((await v.host()).opened.map((o) => o.url), [`${AUTH_URL}?for=alpha`]);
  await v.shot('231-04-register-waiting');
  writeFileSync(path.join(work, 'gate-alpha'), '');
  await waitFor(async () => (await v.host()).closed.length === 1, '完了後の close');
  await v.shot('231-05-register-completed');

  // 戻る: 一覧を取り直し、alpha だけが登録済みになる。続けて別の command の画面へ進める
  await v.click('一覧へ戻る');
  await waitFor(async () => (await v.rows()).length === 3, '取り直した一覧');
  assert.deepEqual(await v.rows(), [['alpha', '登録済み', '再登録'], ['beta', '未登録', '登録'], ['gamma', '資格不要', '']]);
  await v.shot('231-06-settings-after-back');
  await v.click('登録', 'beta');
  await v.see('beta の登録');
  assert.equal((await v.reads()).at(-1), `${REGISTER_URI}?command=beta`);
  await v.shot('231-07-register-beta');
  await v.click('一覧へ戻る');
  await waitFor(async () => (await v.rows()).length === 3, '取り直した一覧');
  await v.click('再登録', 'alpha');
  await v.see('alpha の登録');

  assert.deepEqual(await v.calls('register_tool'), [], 'View が register_tool を呼んだ');
  assert.deepEqual(await v.calls('open_settings'), [{}, {}]);
  assert.deepEqual(v.thrown, []);
});

test('NAV-02 認可待ちの取消と、待ちの間の「一覧へ戻る」は、どちらも register_cancel を 1 度送る', { timeout: 120000 }, async (t) => {
  const v = await openSettings(t, 'nav-02');
  await v.click('登録', 'beta');
  await submitUntilWaiting(v, 'beta');
  await v.click('登録');
  await waitFor(async () => (await v.host()).opened.length === 1, '認可の画面の要求');
  await v.click('取消');
  await waitFor(async () => (await v.calls('register_cancel')).length === 1, 'register_cancel');
  await v.shot('231-08-register-cancelled');
  await v.click('一覧へ戻る');
  await waitFor(async () => (await v.rows()).length === 3, '取り直した一覧');

  await v.click('登録', 'beta');
  await submitUntilWaiting(v, 'beta');
  await v.click('登録');
  await waitFor(async () => (await v.host()).opened.length === 2, '2 度目の認可の画面の要求');
  await v.click('一覧へ戻る');
  await waitFor(async () => (await v.calls('register_cancel')).length === 2, '戻る時の register_cancel');
  await waitFor(async () => (await v.rows()).length === 3, '取り直した一覧');
  assert.equal((await v.rows())[1][1], '未登録');
  assert.deepEqual(await v.calls('register_tool'), []);
});

test('NAV-03 server に無い command の行は、resources/read の失敗を表示し、他の道具で代りにしない', { timeout: 60000 }, async (t) => {
  const v = await openSettings(t, 'nav-03', (r) => {
    r.structuredContent.tools.push({ name: 'ghost', credentialStatus: 'unregistered' });
    return r;
  });
  await v.click('登録', 'ghost');
  await v.see('resource が無い');
  await v.shot('231-09-register-rejected');
  assert.deepEqual(await v.reads(), [`${REGISTER_URI}?command=ghost`]);
  assert.equal((await v.host()).log.filter((m) => m.method === 'tools/call').length, 0);
  await v.click('一覧へ戻る');
  await waitFor(async () => (await v.rows()).length === 3, '取り直した一覧');
});

test('NAV-04 resources/read は正規の URI だけを受け、register_tool の直接の呼出しは変わらない', { timeout: 60000 }, async () => {
  const rpc = await connect('nav-04');
  const tool = async (name, args) => (await rpc('tools/call', { name, arguments: args })).result;
  // 登録画面の道具は app だけに見せ、register_tool は model にも見せたまま
  const { tools } = (await rpc('tools/list', {})).result;
  const visibility = (name) => tools.find((x) => x.name === name)._meta.ui.visibility;
  assert.equal(visibility('register_tool'), undefined);
  for (const name of ['register_submit', 'register_status', 'register_cancel']) assert.deepEqual(visibility(name), ['app']);
  const direct = await tool('register_tool', { command: 'alpha' });
  assert.deepEqual(direct.structuredContent, { uri: `${REGISTER_URI}?command=alpha` });
  assert.ok((await rpc('resources/read', { uri: direct.structuredContent.uri })).result);
  assert.equal((await tool('register_tool', { command: 'gamma' })).isError, true);
  for (const uri of [
    `${REGISTER_URI}?command=`, // 名前が空
    `${REGISTER_URI}?command=none`, // 無い command
    `${REGISTER_URI}?command=gamma`, // register を宣言しない command
    `${REGISTER_URI}?command=%61lpha`, // 正規で無い符号化
    `${REGISTER_URI}?command=alpha&x=1`, // 余分な query
    `${REGISTER_URI}?command=alpha#x`,
    `${REGISTER_URI}?Command=alpha`,
    `${REGISTER_URI}/alpha`, // 前方が一致するだけの URI
    `${REGISTER_URI}x?command=alpha`,
    `ui://other/register?command=alpha`,
    `${SETTINGS_URI}?command=alpha`,
    `${REGISTER_URI}?step=unknown`,
  ]) {
    const r = await rpc('resources/read', { uri });
    assert.ok(r.error && !r.result, `${uri} を受けた`);
  }

  // 追加入力の画面は、登録を始めた接続元（project）だけが読める
  const step = await tool('register_submit', { uri: direct.structuredContent.uri, values: { target: 't1' } });
  assert.equal(step.structuredContent.status, 'input_required');
  assert.ok((await rpc('resources/read', { uri: step.structuredContent.uri })).result);
  const other = await connect('nav-04-other');
  assert.ok((await other('resources/read', { uri: step.structuredContent.uri })).error, '別の接続元が追加入力の画面を読めた');
  await tool('register_cancel', { registrationId: step.structuredContent.registrationId });
});

test('NAV-05 open_settings の成功の content に登録画面の resource_link が 1 つあり、URI は resources/list の宣言と同じ', { timeout: 60000 }, async () => {
  const rpc = await connect('nav-05');
  const { result } = await rpc('tools/call', { name: 'open_settings', arguments: {} });
  const links = result.content.filter((c) => c.type === 'resource_link');
  assert.equal(links.length, 1);
  const { type, ...link } = links[0];
  assert.equal(link.uri, REGISTER_URI);
  const listed = (await rpc('resources/list', {})).result.resources;
  assert.deepEqual(link, listed.find((r) => r.uri === REGISTER_URI));
  assert.deepEqual(JSON.parse(result.content[0].text), result.structuredContent);
  const failed = (await rpc('tools/call', { name: 'open_settings', arguments: { x: 1 } })).result;
  assert.equal(failed.isError, true);
  assert.ok(!failed.content.some((c) => c.type === 'resource_link'));
});
