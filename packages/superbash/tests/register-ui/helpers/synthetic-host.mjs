// 共通登録画面（共通 App、ui://superbash/register）の独立試験の土台（Issue #98）。
// 共通 App の実物（mcp-app/register.html + register.js + 同梱の公式 SDK）を headless Chrome の sandbox iframe に載せ、
// 親ページを合成 Host にする。superbash 本体・実 Host・実 WebView・provider は使わない。値は全て合成である。
//
// 仕様が決めていない点は、下の JUNCTION と screenHtml の 1 か所ずつに集めた。
// 実装（#48・#50）が別の形に決めた時は、ここだけを合わせる。試験の本体は変えない。
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
// 既定は製品の mcp-app。SUPERBASH_TEST_APP_DIR は、試験そのものの自己検査（別の App を載せて、試験が合否を分ける事を見る）のためだけに使う。
export const APP_DIR = process.env.SUPERBASH_TEST_APP_DIR
  ? path.resolve(process.env.SUPERBASH_TEST_APP_DIR)
  : path.resolve(HERE, '..', '..', '..', 'mcp-app');

export const JUNCTION = {
  // 共通 App が Host に「認可の公式の画面を表示せよ」と求める要求の method。
  // Issue #207 で、固定 ADR 0005（#206、8ff8a1e8。docs/adr/0005-auth-webview-host-contract.md）の契約に合わせた。params は { id, url }、成功の結果は {}。
  // Host は hostCapabilities.experimental['auth-webview'] = { available: boolean } で能力を示す（C1: true、C2: false・不正、C3: key 無し）。
  // MCP Apps 標準の ui/open-link（SDK の openLink。「Host の browser で URL を開く」一般の要求）は、専用の認可 WebView では無い。
  // 合成 Host はこの要求を記録するだけで、何も開かない。実 Host がこの名前に対応しているかは確かめていない。
  displayMethod: 'auth-webview/open',
  // 専用の認可 WebView を閉じる request。params は { id }、成功の結果は {}（ADR 0005 5 章）。
  closeMethod: 'auth-webview/close',
  // Host が ui/initialize の結果の hostCapabilities.experimental[displayCapability] で示す、専用の認可 WebView の能力。
  displayCapability: 'auth-webview',
  // 外の browser を開く標準の要求（意味は変えない）。C1・C2 では送ってはならない。C3 で Host が openLinks を示す時だけ使ってよい（ADR 0005 A8・A11）。
  // 合成 Host は openLinks の能力を示し、届けば受けて記録する（代りの試みを隠さないため）。
  externalOpenMethod: 'ui/open-link',
  // 入力を送る button。現行の共通 App の #submit。
  submitSelector: '#submit',
  // 利用者の取消の button。現行の共通 App の #cancel。
  cancelSelector: '#cancel',
  // 専用の open の拒否・失敗の時の表示に含まれる文（ADR 0005 5 章・F4 の「認可画面を開けない」）。
  openFailedText: '認可画面を開けない',
  // 合成 Host の iframe の sandbox。allow-popups は、共通 App が window.open などで代りに開こうとした時に
  // 新しい target として観測できるようにするために付ける（付けないと Chrome が黙って止め、試みを観測できない）。
  // 同じ理由で、Chrome は --disable-popup-blocking で起動する（利用者の操作の無い window.open を popup blocker が止めると、試みが page として現れない）。
  sandbox: 'allow-scripts allow-popups',
};

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** src/mcp/apps.rs の build_app_html と同じ組立て（SDK の末尾の export を外し、App class を SuperbashSdkApp の名前で渡す）。 */
export function buildAppHtml() {
  const sdkRaw = readFileSync(path.join(APP_DIR, 'vendor', 'ext-apps-app-with-deps.js'), 'utf8');
  const start = sdkRaw.lastIndexOf('export{');
  if (start < 0) throw new Error('同梱 SDK に export{...} が無い');
  const end = start + sdkRaw.slice(start).indexOf('}') + 1;
  const names = sdkRaw.slice(start + 7, end - 1).split(',').map((s) => s.trim());
  const appClass = names.map((i) => (i === 'App' ? i : i.endsWith(' as App') ? i.slice(0, -7) : null)).find(Boolean);
  if (!appClass) throw new Error('同梱 SDK の export に App が無い');
  const sdk = sdkRaw.slice(0, start) + sdkRaw.slice(end);
  const js = readFileSync(path.join(APP_DIR, 'register.js'), 'utf8').replace('__SUPERBASH_VERSION__', '0.0.0-test');
  const html = readFileSync(path.join(APP_DIR, 'register.html'), 'utf8');
  if (!html.includes('__SUPERBASH_APP_MODULE__')) throw new Error('register.html に module の印が無い');
  // Host のテーマを当てる標準の helper（Issue #226）。apps.rs の sdk_bindings と同じく、export の名前だけを使う。
  const exported = (pub) => {
    const found = names.map((i) => (i === pub ? i : i.endsWith(` as ${pub}`) ? i.slice(0, -(pub.length + 4)) : null)).find(Boolean);
    if (!found) throw new Error(`同梱 SDK の export に ${pub} が無い`);
    return found;
  };
  const theme = `const SuperbashSdkTheme = { applyDocumentTheme: ${exported('applyDocumentTheme')}, applyHostStyleVariables: ${exported('applyHostStyleVariables')} };`;
  return html.replace('__SUPERBASH_APP_MODULE__', () => `${sdk}\n{\nconst SuperbashSdkApp = ${appClass};\n${theme}\n${js}}\n`);
}

/** src/mcp/apps.rs の build_settings_html と同じ組立て（設定メニュー。Issue #214 の試験が使う）。 */
export function buildSettingsHtml() {
  const sdkRaw = readFileSync(path.join(APP_DIR, 'vendor', 'ext-apps-app-with-deps.js'), 'utf8');
  const start = sdkRaw.lastIndexOf('export{');
  const end = start + sdkRaw.slice(start).indexOf('}') + 1;
  const names = sdkRaw.slice(start + 7, end - 1).split(',').map((s) => s.trim());
  const exported = (pub) => names.map((i) => (i === pub ? i : i.endsWith(` as ${pub}`) ? i.slice(0, -(pub.length + 4)) : null)).find(Boolean);
  const sdk = sdkRaw.slice(0, start) + sdkRaw.slice(end);
  const js = readFileSync(path.join(APP_DIR, 'register.js'), 'utf8').replace('__SUPERBASH_VERSION__', '0.0.0-test');
  const settingsJs = readFileSync(path.join(APP_DIR, 'settings.js'), 'utf8');
  const html = readFileSync(path.join(APP_DIR, 'settings.html'), 'utf8');
  const bindings = `const SuperbashBaseApp = ${exported('App')};\nconst SuperbashSdkTheme = { applyDocumentTheme: ${exported('applyDocumentTheme')}, applyHostStyleVariables: ${exported('applyHostStyleVariables')} };\n`;
  return html.replace('__SUPERBASH_APP_MODULE__', () => `${sdk}\n{\n${bindings}${settingsJs}\n{\n${js}}\n}\n`);
}

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/**
 * 本体が画面定義から作る HTML の合成。初期画面の形は現行の apps.rs の screen_html_with に合わせた
 * （title・説明・form#fields・欄ごとの .field / label / input / .hint、送信できる時 data-submit）。
 * select・multiselect の欄の HTML の形は仕様に無い（#89 第 12 版 5.2 は「確認していない」と書く）。
 * 仮に <select name>・<select name multiple> と <option value> を置く。
 * 欄の display と画面の submitLabel（Issue #230）は、在る時だけ step_html と同じ属性（data-display・data-submit-label）にする。
 * inject は form の中へそのまま入れる文字列（script などを混ぜて、共通 App が実行・埋込みをしない事を見るため）。
 */
export function screenHtml({ title, description = '', fields, submit = true, submitLabel, inject = '' }) {
  const rows = fields.map((f, i) => {
    const id = `field-${i}`;
    const req = f.required ? ' required' : '';
    let control;
    if (f.type === 'select' || f.type === 'multiselect') {
      const options = f.options.map((o) => `<option value="${esc(o.value)}">${esc(o.label)}</option>`).join('\n');
      control = `<select id="${id}" name="${esc(f.name)}"${f.type === 'multiselect' ? ' multiple' : ''}${req}${f.display ? ` data-display="${esc(f.display)}"` : ''}>\n${options}\n</select>`;
    } else {
      control = `<input id="${id}" name="${esc(f.name)}" type="${f.type === 'password' ? 'password' : 'text'}"${req}>`;
    }
    const hint = f.hint ? `<p class="hint">${esc(f.hint)}</p>\n` : '';
    return `<div class="field">\n<label for="${id}">${esc(f.label)}</label>\n${control}\n${hint}</div>`;
  }).join('\n');
  return `<!doctype html>\n<html lang="ja">\n<head>\n<meta charset="utf-8">\n<title>${esc(title)}</title>\n</head>\n<body>\n<h1 id="title">${esc(title)}</h1>\n<p id="description">${esc(description)}</p>\n<form id="fields" autocomplete="off"${submit ? ' data-submit="1"' : ''}${submitLabel ? ` data-submit-label="${esc(submitLabel)}"` : ''}>\n${rows}\n${inject}</form>\n</body>\n</html>\n`;
}

// 合成 Host のページ。scenario（/scenario.json）に従って、共通 App からの要求に答え、全ての message を記録する。
// 認可用 WebView は模型（開いている URL と開閉の記録）だけで、実際には何も開かない。
// 模型の決まり（ADR 0005 5〜7 章）: open { id, url } で開く（開いている時は前の窓を閉じてから開く）。close { id } は今の id と一致する時だけ閉じ、
// 古い id・知らない id は no-op で {} を返す。開く途中に届いた close はその open の取消として扱い、窓を残さない。道具の結果の status からは閉じない。
const HOST_HTML = `<!doctype html><meta charset="utf-8"><title>synthetic host</title><body><script>
(async () => {
  const scenario = await (await fetch('/scenario.json')).json();
  const appHtml = await (await fetch('/app.html')).text();
  const H = { log: [], displays: [], closes: [], external: [], webview: { open: false, id: null, url: null, opening: [], cancelled: [], events: [] }, counts: { submit: 0, status: 0, cancel: 0 }, stage: 0 };
  window.__host = H;
  const f = document.createElement('iframe');
  f.setAttribute('sandbox', scenario.sandbox);
  f.srcdoc = appHtml;
  const post = (m) => f.contentWindow.postMessage(m, '*');
  const reply = (id, result) => post({ jsonrpc: '2.0', id, result });
  const fail = (id, code, message) => post({ jsonrpc: '2.0', id, error: { code, message } });
  // View の teardown（Host から App への request）と、利用者が認可の窓を手で閉じる事の模型（試験から呼ぶ）。
  H.teardown = () => { post({ jsonrpc: '2.0', id: 'host-teardown-1', method: 'ui/resource-teardown', params: {} }); return true; };
  // Host のテーマの変更の通知（Issue #226。標準の ui/notifications/host-context-changed。変わった項目だけを渡す）。
  H.contextChanged = (params) => { post({ jsonrpc: '2.0', method: 'ui/notifications/host-context-changed', params }); return true; };
  // 別の tool result（別の command の登録画面）を共通 App へ送る（Issue #214 A の試験。世代の変更の模型）。
  H.toolResult = (params) => { post({ jsonrpc: '2.0', method: 'ui/notifications/tool-result', params }); return true; };
  H.userClose = () => {
    const W = H.webview;
    if (!W.open) return false;
    W.events.push({ type: 'close', id: W.id, by: 'user' });
    W.open = false;
    W.id = null;
    W.url = null;
    return true;
  };
  window.addEventListener('message', (e) => {
    if (e.source !== f.contentWindow) return;
    const m = e.data;
    H.log.push(m);
    if (!m || m.jsonrpc !== '2.0' || typeof m.method !== 'string') return;
    const hasId = m.id !== undefined;
    const p = m.params || {};
    if (m.method === 'ui/initialize') return reply(m.id, { protocolVersion: p.protocolVersion, hostInfo: { name: 'synthetic-host', version: '0' }, hostCapabilities: { ...(scenario.openLinks ? { openLinks: {} } : {}), serverTools: {}, serverResources: {}, ...(scenario.capability !== null ? { experimental: { [scenario.displayCapability]: scenario.capability } } : {}) }, hostContext: scenario.hostContext || {} });
    if (m.method === 'ui/notifications/initialized') return post({ jsonrpc: '2.0', method: 'ui/notifications/tool-result', params: scenario.toolResult });
    if (m.method === 'ping') return reply(m.id, {});
    if (m.method === 'resources/read') {
      const text = scenario.resources[p.uri];
      if (typeof text !== 'string') return fail(m.id, -32002, 'Resource not found');
      return reply(m.id, { contents: [{ uri: p.uri, mimeType: 'text/html;profile=mcp-app', text }] });
    }
    if (m.method === 'tools/call') {
      let r = null;
      if (p.name === 'register_submit') r = scenario.submit[H.counts.submit++] || null;
      else if (p.name === 'register_status') { H.counts.status++; r = scenario.status[Math.min(H.stage, scenario.status.length - 1)] || null; }
      else if (p.name === 'register_cancel') { H.counts.cancel++; r = scenario.cancel || null; }
      if (!r) return fail(m.id, -32602, 'unknown tool or no result');
      // submitDelayMs: register_submit の応答を遅らせる（Issue #214。応答待ちの間の再押下の試験）
      if (p.name === 'register_submit' && scenario.submitDelayMs > 0) return void setTimeout(() => reply(m.id, r), scenario.submitDelayMs);
      return reply(m.id, r);
    }
    if (m.method === scenario.externalOpenMethod) {
      // 外の browser を開く一般の要求。受けて記録するだけ（何も開かない）。試験は、これが 1 件も無い事を見る。
      // params はそのまま記録する（url だけである事を試験が見る）。C1・C2 では 1 件も無い事、C3 で openLinks がある時は action につき 1 件である事を試験が見る。
      H.external.push({ ...p });
      if (!scenario.openLinks) return fail(m.id, -32601, 'Method not found');
      // externalReply: 'never' は応答しない（Host の画面遷移が終らない時の模型）。externalDelayMs は応答を遅らせる（Issue #214 A）
      if (scenario.externalReply === 'never') return;
      const answer = () => {
        if (scenario.externalReply === 'isError') return reply(m.id, { isError: true });
        if (scenario.externalReply === 'throw') return fail(m.id, -32000, 'refused');
        return reply(m.id, {});
      };
      if (scenario.externalDelayMs > 0) return void setTimeout(answer, scenario.externalDelayMs);
      return answer();
    }
    if (m.method === scenario.displayMethod) {
      // params はそのまま記録する（{ id, url } だけである事を試験が見る）。
      H.displays.push({ ...p });
      const cap = scenario.capability;
      if (cap === null) return fail(m.id, -32601, 'Method not found');
      if (!cap || cap.available !== true) return fail(m.id, -32000, 'unavailable');
      if (scenario.displayReply !== 'ok') return fail(m.id, -32000, scenario.displayReply === 'busy' ? 'busy' : 'refused');
      const W = H.webview;
      const doOpen = () => {
        if (W.cancelled.includes(p.id)) {
          // 開く途中に close が届いた open。取消として扱い、窓を残さない（F11）。
          W.events.push({ type: 'cancel', id: p.id });
          return reply(m.id, {});
        }
        W.opening = W.opening.filter((x) => x !== p.id);
        if (W.open) W.events.push({ type: 'close', id: W.id, by: 'replace' });
        W.open = true;
        W.id = p.id;
        W.url = p.url;
        W.events.push({ type: 'open', id: p.id, url: p.url });
        return reply(m.id, {});
      };
      if (scenario.displayDelayMs > 0) {
        W.opening.push(p.id);
        setTimeout(doOpen, scenario.displayDelayMs);
        return;
      }
      return doOpen();
    }
    if (m.method === scenario.closeMethod) {
      H.closes.push({ ...p });
      if (scenario.capability === null) return fail(m.id, -32601, 'Method not found');
      const W = H.webview;
      if (W.opening.includes(p.id)) {
        W.opening = W.opening.filter((x) => x !== p.id);
        W.cancelled.push(p.id);
      } else if (W.open && W.id === p.id) {
        W.open = false;
        W.id = null;
        W.url = null;
        W.events.push({ type: 'close', id: p.id, by: 'request' });
      } else {
        // 古い id・知らない id・既に閉じた id。何もせず成功を返す（F3）。
        W.events.push({ type: 'noop', id: p.id });
      }
      return reply(m.id, {});
    }
    if (hasId) return fail(m.id, -32601, 'Method not found');
  });
  document.body.append(f);
  document.title = 'host-ready';
})().catch((e) => { document.title = 'host-error:' + e; });
</script>`;

function findChrome() {
  const candidates = [
    process.env.SUPERBASH_TEST_CHROME,
    '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
    '/Applications/Chromium.app/Contents/MacOS/Chromium',
    '/usr/bin/google-chrome',
    '/usr/bin/chromium',
    '/usr/bin/chromium-browser',
  ].filter(Boolean);
  const found = candidates.find((c) => existsSync(c));
  if (!found) throw new Error(`Chrome が無い（SUPERBASH_TEST_CHROME で指定する）。探した場所: ${candidates.join(', ')}`);
  return found;
}

// 共通 App の文書のテーマの状態（Issue #226）。html の属性・style と、実際に効いた色（computed style）を読む。
const THEME = `JSON.stringify((() => {
  const root = document.documentElement;
  const cs = (n) => getComputedStyle(n);
  const submit = document.getElementById('submit');
  return {
    dataTheme: root.getAttribute('data-theme'),
    colorScheme: root.style.colorScheme,
    backgroundVar: root.style.getPropertyValue('--color-background-primary'),
    background: cs(document.body).backgroundColor,
    color: cs(document.body).color,
    fontFamily: cs(document.body).fontFamily,
    buttonBackground: cs(submit).backgroundColor,
    buttonColor: cs(submit).color,
    buttonBorder: cs(submit).borderTopColor,
  };
})())`;

const VIEW = `JSON.stringify((() => {
  const vis = (n) => !!(n.offsetWidth || n.offsetHeight || n.getClientRects().length);
  const fields = Array.from(document.querySelectorAll('input, select, textarea')).map((n) => ({
    tag: n.tagName.toLowerCase(), name: n.name, type: n.type, required: n.required, visible: vis(n), disabled: n.disabled,
    value: n.tagName === 'SELECT' && n.multiple ? Array.from(n.selectedOptions).map((o) => o.value) : (n.type === 'checkbox' || n.type === 'radio') ? (n.checked ? n.value : null) : n.value,
  }));
  const buttons = Array.from(document.querySelectorAll('button, input[type=submit], input[type=button]')).map((n) => ({ id: n.id, text: n.textContent, visible: vis(n), disabled: n.disabled }));
  return {
    text: document.body.innerText, fields, buttons,
    scripts: document.scripts.length,
    embeds: document.querySelectorAll('iframe, frame, object, embed, webview').length,
    links: Array.from(document.querySelectorAll('a[href], area[href], form[action]')).map((n) => n.getAttribute('href') || n.getAttribute('action')),
  };
})())`;

/**
 * 合成 Host を開く。makeScenario(base) は次を返す:
 *   toolResult: register_tool の結果（共通 App へ tool-result として渡す）
 *   resources: { uri: 画面の HTML }
 *   submit: register_submit の結果（呼ばれた順）
 *   status: register_status の結果（段 stage ごと。setStage で進める。同じ段の間は同じ結果を返す）
 *   cancel?: register_cancel の結果 / displayReply?: 'ok'（既定）か 'error'（Host が表示の要求を断る）
 *   displayReply は 'busy'（他の View が窓を持っている）も取る。displayDelayMs?: 専用の open への応答を遅らせる ms（既定 0）
 *   capability?: hostCapabilities.experimental['auth-webview'] の値。既定 { available: true }（C1）。{ available: false }・不正な値（C2）。null は key 無し（C3）
 *   openLinks?: true（既定。Host が標準の openLinks の能力を示す）か false / externalReply?: 'ok'（既定）・'isError'（結果 isError: true）・'throw'（JSON-RPC の error）
 */
export async function openHost(makeScenario, { settings = false } = {}) {
  const appHtml = settings ? buildSettingsHtml() : buildAppHtml();
  const unexpected = [];
  let scenario = {};
  const http = createServer((req, res) => {
    const send = (type, body) => res.writeHead(200, { 'content-type': type, 'cache-control': 'no-store' }).end(body);
    if (req.url === '/host.html') return send('text/html; charset=utf-8', HOST_HTML);
    if (req.url === '/app.html') return send('text/html; charset=utf-8', appHtml);
    if (req.url === '/scenario.json') return send('application/json', JSON.stringify(scenario));
    if (req.url !== '/favicon.ico') unexpected.push(req.url);
    res.writeHead(404).end();
  });
  await new Promise((r) => http.listen(0, '127.0.0.1', r));
  const base = `http://127.0.0.1:${http.address().port}`;
  scenario = { sandbox: JUNCTION.sandbox, displayMethod: JUNCTION.displayMethod, displayCapability: JUNCTION.displayCapability, externalOpenMethod: JUNCTION.externalOpenMethod, closeMethod: JUNCTION.closeMethod, capability: { available: true }, openLinks: true, displayReply: 'ok', displayDelayMs: 0, externalReply: 'ok', externalDelayMs: 0, submitDelayMs: 0, resources: {}, submit: [], status: [], ...makeScenario(base) };

  const prof = mkdtempSync(path.join(os.tmpdir(), 'superbash-register-ui-'));
  let ch = null;
  let ws = null;
  let closed = false;
  const close = async () => {
    if (closed) return;
    closed = true;
    try { ws?.close(); } catch {}
    try { ch?.kill('SIGKILL'); } catch {}
    http.closeAllConnections?.();
    await new Promise((r) => http.close(() => r()));
    await sleep(100);
    try { rmSync(prof, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 }); } catch {}
  };
  try {
    ch = spawn(findChrome(), ['--headless=new', '--disable-gpu', '--no-first-run', '--no-default-browser-check', '--disable-popup-blocking', `--user-data-dir=${prof}`, '--remote-debugging-port=0', 'about:blank'], { stdio: 'ignore' });
    const portFile = path.join(prof, 'DevToolsActivePort');
    for (let i = 0; !existsSync(portFile); i++) { if (i > 200) throw new Error('Chrome の DevTools の port が出ない'); await sleep(50); }
    const port = readFileSync(portFile, 'utf8').split('\n')[0];
    const listPages = async () => (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).filter((t) => t.type === 'page');
    let pages = [];
    for (let i = 0; pages.length === 0; i++) { if (i > 200) throw new Error('Chrome の page が出ない'); try { pages = await listPages(); } catch {} if (pages.length === 0) await sleep(50); }
    ws = new WebSocket(pages[0].webSocketDebuggerUrl);
    await new Promise((r, j) => { ws.onopen = r; ws.onerror = () => j(new Error('CDP へ繋げない')); });
    let id = 0;
    const pending = new Map();
    const attached = [];
    const consoleLog = [];
    ws.onmessage = (e) => {
      const m = JSON.parse(e.data);
      if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); return; }
      if (m.method === 'Target.attachedToTarget') attached.push(m.params);
      if (m.method === 'Runtime.consoleAPICalled' || m.method === 'Runtime.exceptionThrown') consoleLog.push(JSON.stringify(m.params));
    };
    // 大きい payload を CDP に載せない（約 289KB の Runtime.evaluate で WebSocket が切れた。試作での実測）。
    const send = (method, params = {}, sessionId) => new Promise((resolve, reject) => {
      const i = ++id;
      const timer = setTimeout(() => { pending.delete(i); reject(new Error(`CDP ${method} が 5 秒で返らない`)); }, 5000);
      pending.set(i, (m) => { clearTimeout(timer); if (m.error) reject(new Error(`CDP ${method}: ${JSON.stringify(m.error)}`)); else resolve(m.result); });
      ws.send(JSON.stringify({ id: i, method, params, ...(sessionId ? { sessionId } : {}) }));
    });
    const evalIn = async (expression, ctx) => {
      const r = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true, ...(ctx.contextId ? { contextId: ctx.contextId } : {}) }, ctx.sessionId);
      if (r.exceptionDetails) throw new Error(`評価の誤り: ${JSON.stringify(r.exceptionDetails).slice(0, 400)}`);
      return r.result.value;
    };
    const waitFor = async (fn, what, ms = 8000) => {
      const end = Date.now() + ms;
      for (;;) {
        const v = await fn();
        if (v) return v;
        if (Date.now() > end) throw new Error(`時間内（${ms}ms）に成立しない: ${what}`);
        await sleep(100);
      }
    };
    await send('Page.enable');
    await send('Runtime.enable');
    await send('Target.setAutoAttach', { autoAttach: true, waitForDebuggerOnStart: false, flatten: true });
    await send('Page.navigate', { url: `${base}/host.html` });
    const title = await waitFor(async () => { const t = await evalIn('document.title', {}); return t.startsWith('host-') ? t : null; }, '合成 Host の用意', 5000);
    if (title !== 'host-ready') throw new Error(`合成 Host が用意できない: ${title}`);
    // iframe の文脈。別 process（OOPIF）なら attach した session、同じ process なら isolated world。
    let ctx = null;
    for (let i = 0; i < 20 && !ctx; i++) {
      const sub = attached.find((a) => a.targetInfo.type === 'iframe');
      if (sub) ctx = { sessionId: sub.sessionId };
      else await sleep(100);
    }
    if (ctx) {
      await send('Runtime.enable', {}, ctx.sessionId);
    } else {
      const child = (await send('Page.getFrameTree')).frameTree.childFrames?.[0]?.frame;
      if (!child) throw new Error('共通 App の iframe が無い');
      ctx = { contextId: (await send('Page.createIsolatedWorld', { frameId: child.id })).executionContextId };
    }
    const state = async () => JSON.parse(await evalIn('JSON.stringify({ log: window.__host.log, displays: window.__host.displays, closes: window.__host.closes, external: window.__host.external, webview: window.__host.webview, counts: window.__host.counts, stage: window.__host.stage, href: location.href })', {}));
    return {
      base,
      unexpected,
      consoleLog,
      close,
      waitFor,
      state,
      /** 道具 name の呼出しの arguments（呼ばれた順） */
      calls: async (name) => (await state()).log.filter((m) => m?.method === 'tools/call' && m.params?.name === name).map((m) => m.params.arguments),
      /** resources/read の uri（呼ばれた順） */
      reads: async () => (await state()).log.filter((m) => m?.method === 'resources/read').map((m) => m.params),
      /** JSON-RPC で無い message（画面の HTML の中の script が動いた時などに出る） */
      stray: async () => (await state()).log.filter((m) => !m || m.jsonrpc !== '2.0'),
      setStage: (n) => evalIn(`window.__host.stage = ${Number(n)}`, {}),
      /** Host から共通 App へ ui/resource-teardown の request を送る（F7） */
      teardown: () => evalIn('window.__host.teardown()', {}),
      /** Host から共通 App へ別の tool result を送る（Issue #214 A。別の command への切替の模型） */
      sendToolResult: (params) => evalIn(`window.__host.toolResult(${JSON.stringify(params)})`, {}),
      /** 利用者が認可の窓を手で閉じた事にする（F12。共通 App へは何も知らせない）。開いていた時 true */
      userClose: () => evalIn('window.__host.userClose()', {}),
      /** Host のテーマの変更を共通 App へ知らせる（Issue #226。変わった項目だけを渡す） */
      contextChanged: (params) => evalIn(`window.__host.contextChanged(${JSON.stringify(params)})`, {}),
      /** prefers-color-scheme を 'light'・'dark' に固定する（Issue #226。OS の設定に依らない様にする。iframe が別 process の時はその session にも当てる） */
      emulateColorScheme: async (value) => {
        const params = { features: [{ name: 'prefers-color-scheme', value }] };
        await send('Emulation.setEmulatedMedia', params);
        if (ctx.sessionId) await send('Emulation.setEmulatedMedia', params, ctx.sessionId);
        return true;
      },
      /** 共通 App の文書のテーマの状態（html の data-theme・style と、効いた色） */
      theme: async () => JSON.parse(await evalIn(THEME, ctx)),
      /** 共通 App の文書で式を評価する（Issue #214 の試験。連打など、1 回の評価で複数の操作をする時に使う） */
      evalInApp: (expression) => evalIn(expression, ctx),
      /** selector の button を押す。'clicked'・'none'・'hidden'・'disabled' を返す */
      clickOn: (selector) => evalIn(`(() => { const b = document.querySelector(${JSON.stringify(selector)}); if (!b) return 'none'; if (!(b.offsetWidth || b.offsetHeight || b.getClientRects().length)) return 'hidden'; if (b.disabled) return 'disabled'; b.click(); return 'clicked'; })()`, ctx),
      view: async () => JSON.parse(await evalIn(VIEW, ctx)),
      /** 共通 App の文書（表示の文字・欄の値・body の HTML）に文字列があるか */
      appContains: (s) => evalIn(`(() => { const s = ${JSON.stringify(s)}; return document.body.innerText.includes(s) || document.body.outerHTML.includes(s) || Array.from(document.querySelectorAll('input, select, textarea')).some((n) => String(n.value).includes(s)); })()`, ctx),
      /** 名前で欄に値を入れる（利用者の入力の代り）。入れられなかった名前を返す */
      fill: async (values) => JSON.parse(await evalIn(`((values) => { const out = []; for (const [name, v] of Object.entries(values)) { const nodes = Array.from(document.querySelectorAll('input, select, textarea')).filter((n) => n.name === name); if (!nodes.length) { out.push(name); continue; } const want = Array.isArray(v) ? v : [v]; for (const n of nodes) { if (n.tagName === 'SELECT') { for (const o of n.options) o.selected = want.includes(o.value); } else if (n.type === 'checkbox' || n.type === 'radio') n.checked = want.includes(n.value); else n.value = v; n.dispatchEvent(new Event('input', { bubbles: true })); n.dispatchEvent(new Event('change', { bubbles: true })); } } return JSON.stringify(out); })(${JSON.stringify(values)})`, ctx)),
      /** 送信の button を押す。'clicked'・'none'・'hidden'・'disabled' を返す */
      click: () => evalIn(`(() => { const b = document.querySelector(${JSON.stringify(JUNCTION.submitSelector)}); if (!b) return 'none'; if (!(b.offsetWidth || b.offsetHeight || b.getClientRects().length)) return 'hidden'; if (b.disabled) return 'disabled'; b.click(); return 'clicked'; })()`, ctx),
      /** Chrome の page の数（合成 Host の 1 つだけのはず。共通 App が別の窓を開くと増える） */
      pageTargets: async () => (await listPages()).map((t) => t.url),
    };
  } catch (e) {
    await close();
    throw e;
  }
}

export { sleep };
