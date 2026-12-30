'use strict';
// #102 Gitea 個別コマンドの資格情報登録フローの独立試験の共通 helper（黒箱。製品の内部 module は require しない）。
// 仕様: docs/specs/gitea-credential-registration.md（4〜6 章・8 章・9 章）、docs/specs/credential-interface.md 5.4。
// 127.0.0.1 の合成の認可先と、別 process で起こす登録コマンド（tools/gitea/dist/cli.mjs credential register --stdin-json）だけを使う。
// 実際の Gitea・実 token には触れない。値は全て合成。
// 試験 file が共通で使う約束の API なので、名前・引数・戻り値を変えない。

const assert = require('node:assert/strict');
const { spawn } = require('node:child_process');
const crypto = require('node:crypto');
const fs = require('node:fs');
const http = require('node:http');
const path = require('node:path');

const { ROOT, makeTmp, rmTmp } = require('./env');

/**
 * 仕様が決めていない点の仮置き。実装に合わせる時はここだけを直す。
 * - cliArgs: 登録コマンドの引数（現行の旧形式と同じ入口を仮置き）。
 * - clientConfigEnv: OAuth client の設定（JSON file の絶対 path）を渡す環境変数名。
 *   中身は [{instance, client_id, redirect_uri, client_secret?}] の配列。仕様 5.5 の resolver の置き場は未確定なので仮。
 * - runTimeoutMs: 1 回の起動の時間切れ。
 */
const JUNCTION = Object.freeze({
  cliArgs: Object.freeze(['credential', 'register', '--stdin-json']),
  clientConfigEnv: 'SUPERBASH_GITEA_OAUTH_CLIENTS_FILE',
  runTimeoutMs: 20000,
});

// 合成値（実在しない値）。秘密の類は長さ 24 字以上で、互いに部分文字列にならない。
const SYN = Object.freeze({
  accessToken: 'syn-access-7f3a9c1d5e8b2046aa91',
  refreshToken: 'syn-refresh-b84e20d7c1f95a3366',
  clientId: 'c1',
  clientSecret: 'syn-client-secret-5c09e1a7d2b4f8',
  code: 'syn-authcode-31d8a6f2e07b94c5',
  login: 'alice',
  hostToken: 'syn-host-decoy-token-a2f6c8e0d419b7', // env の GITEA_TOKEN と git credential のおとり
  stateBegin: 'syn-state-begin-9e4b1c7a3d62f805',
  stateResume: 'syn-state-resume-2d7f5a0c8b13e964',
  registrationId: 'syn-registration-4a1e9c6d03b87f25',
  callbackUrl: 'http://127.0.0.1:9/cb/syn-registration',
});

// 仕様 5.6 の failed の reason（11 語）。
const REASONS = Object.freeze([
  'invalid_input',
  'invalid_url',
  'client_config_missing',
  'callback_mismatch',
  'unsupported_version',
  'invalid_scope_selection',
  'authorization_denied',
  'callback_invalid',
  'exchange_failed',
  'scope_mismatch',
  'verification_failed',
]);

// 5.4 の RegistrationStep の kind。
const KINDS = Object.freeze(['input', 'interaction', 'pending', 'completed', 'failed']);

// 秘密の値を message に出さないための置換（失敗の message・path の表示に使う）。
const SECRET_KEYS = ['accessToken', 'refreshToken', 'clientSecret', 'code', 'hostToken', 'stateBegin', 'stateResume'];
function redact(text) {
  let s = String(text);
  for (const k of SECRET_KEYS) s = s.split(SYN[k]).join(`<syn:${k}>`);
  return s;
}

/** 条件が偽なら、actual・expected を持たない AssertionError を投げる（試験 runner が値を表示しないように）。 */
function check(cond, message) {
  if (!cond) throw new assert.AssertionError({ message: redact(message) });
}

// ---------------------------------------------------------------------------
// 合成の認可先
// ---------------------------------------------------------------------------

function normalizePrefix(prefix) {
  if (prefix === undefined || prefix === null || prefix === '') return '';
  let p = String(prefix);
  if (!p.startsWith('/')) p = `/${p}`;
  return p.replace(/\/+$/, '');
}

function bearerOf(headers) {
  const m = /^(?:token|bearer)\s+(\S+)$/i.exec(String(headers.authorization ?? ''));
  return m ? m[1] : null;
}

function formOf(headers, bodyText) {
  const type = String(headers['content-type'] ?? '').toLowerCase();
  if (type.includes('application/x-www-form-urlencoded')) return Object.fromEntries(new URLSearchParams(bodyText));
  if (type.includes('json')) {
    try {
      const v = JSON.parse(bodyText);
      if (v !== null && typeof v === 'object' && !Array.isArray(v)) return v;
    } catch {
      // JSON でない body は {} にする
    }
  }
  return {};
}

// 交換の応答から、後の GET /user で受理する access_token を取り出す（200 で access_token が文字列の時だけ）。
function issuedTokenOf(tokenResponse) {
  if (!tokenResponse || tokenResponse.status !== 200) return null;
  let body = tokenResponse.body;
  if (typeof body === 'string') {
    try {
      body = JSON.parse(body);
    } catch {
      return null;
    }
  }
  return body && typeof body.access_token === 'string' ? body.access_token : null;
}

const CONFIG_KEYS = ['version', 'versionResponse', 'token', 'user'];

/**
 * 127.0.0.1 の空き port の合成の認可先（Gitea の /api/v1/version・/login/oauth/access_token・/api/v1/user を模す）。
 * opts: { prefix?, version?, versionResponse?: {status, body}, token?: {status, body, headers?}, user?: {status, body} }
 */
async function startAuthServer(opts = {}) {
  const prefix = normalizePrefix(opts.prefix);
  const cfg = {};
  for (const k of CONFIG_KEYS) if (k in opts) cfg[k] = opts[k];
  const requests = [];
  let issued = null; // 直前の交換で返した access_token

  const server = http.createServer((req, res) => {
    const chunks = [];
    req.on('data', (c) => chunks.push(c));
    req.on('end', () => {
      const bodyText = Buffer.concat(chunks).toString('utf8');
      let u;
      try {
        u = new URL(`http://127.0.0.1${req.url}`);
      } catch {
        u = new URL('http://127.0.0.1/');
      }
      const pathname = u.pathname;
      const inPrefix = prefix === '' || pathname === prefix || pathname.startsWith(`${prefix}/`);
      const route = inPrefix ? pathname.slice(prefix.length) || '/' : pathname;
      const record = {
        method: req.method,
        path: pathname,
        route,
        query: Object.fromEntries(u.searchParams),
        headers: req.headers,
        bodyText,
        form: formOf(req.headers, bodyText),
        bearer: bearerOf(req.headers),
      };
      requests.push(record);

      const send = (status, body, headers = {}) => {
        const isText = typeof body === 'string';
        const type = isText ? 'text/plain' : 'application/json';
        const payload = body === undefined || body === null ? '' : isText ? body : JSON.stringify(body);
        res.writeHead(status, { 'Content-Type': type, ...headers });
        res.end(payload);
      };

      if (!inPrefix) return send(404, { message: 'not found' });
      if (req.method === 'GET' && route === '/api/v1/version') {
        const vr = cfg.versionResponse;
        if (vr) return send(vr.status, vr.body, vr.headers);
        return send(200, { version: cfg.version ?? '1.23.0' });
      }
      if (req.method === 'POST' && route === '/login/oauth/access_token') {
        const tr = cfg.token ?? { status: 200, body: { access_token: SYN.accessToken, token_type: 'bearer' } };
        issued = issuedTokenOf(tr);
        return send(tr.status, tr.body, tr.headers);
      }
      if (req.method === 'GET' && route === '/api/v1/user') {
        if (cfg.user) return send(cfg.user.status, cfg.user.body, cfg.user.headers);
        if (issued !== null && record.bearer === issued) return send(200, { login: SYN.login });
        return send(401, { message: 'unauthorized' });
      }
      return send(404, { message: 'not found' });
    });
  });
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const { port } = server.address();
  const origin = `http://127.0.0.1:${port}`;
  return {
    url: `${origin}${prefix}`,
    origin,
    port,
    requests,
    set(next) {
      if ('prefix' in next) throw new Error('startAuthServer: prefix は起動後に変えられない');
      for (const k of CONFIG_KEYS) if (k in next) cfg[k] = next[k];
    },
    requestsOf(method, route) {
      const m = String(method).toUpperCase();
      return requests.filter((r) => r.method === m && r.route === route);
    },
    close() {
      const closed = new Promise((resolve) => server.close(resolve));
      if (typeof server.closeAllConnections === 'function') server.closeAllConnections();
      return closed;
    },
  };
}

/** 交換の要求の client secret（form.client_secret、または Authorization: Basic の password）。無ければ null。 */
function exchangeSecretOf(req) {
  const f = req.form ?? {};
  if (typeof f.client_secret === 'string' && f.client_secret !== '') return f.client_secret;
  const m = /^basic\s+(\S+)$/i.exec(String(req.headers?.authorization ?? ''));
  if (m) {
    const decoded = Buffer.from(m[1], 'base64').toString('utf8');
    const i = decoded.indexOf(':');
    const pass = i < 0 ? '' : decoded.slice(i + 1);
    if (pass !== '') return pass;
  }
  return null;
}

// ---------------------------------------------------------------------------
// 試験の環境（使い捨ての dir・env・木の記録）
// ---------------------------------------------------------------------------

// 偽の git credential helper。呼ばれた事を record へ書き、おとりの token を返す。
function credHelperSource(recordPath) {
  return `#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
if (process.argv[2] !== 'get') process.exit(0);
const input = fs.readFileSync(0, 'utf8');
fs.appendFileSync(${JSON.stringify(recordPath)}, JSON.stringify(input) + '\\n');
process.stdout.write('username=' + ${JSON.stringify(SYN.login)} + '\\npassword=' + ${JSON.stringify(SYN.hostToken)} + '\\n');
`;
}

function sha256Of(buf) {
  return crypto.createHash('sha256').update(buf).digest('hex');
}

function walkInto(out, root, label, rel) {
  let names;
  try {
    names = fs.readdirSync(path.join(root, rel)).sort();
  } catch {
    return;
  }
  for (const name of names) {
    const relPath = rel ? path.join(rel, name) : name;
    const abs = path.join(root, relPath);
    const id = `${label}/${relPath}`;
    const st = fs.lstatSync(abs);
    if (st.isSymbolicLink()) {
      out.push({ path: id, type: 'symlink', size: st.size, sha256: sha256Of(fs.readlinkSync(abs)) });
    } else if (st.isDirectory()) {
      out.push({ path: id, type: 'dir', size: 0, sha256: null });
      walkInto(out, root, label, relPath);
    } else if (st.isFile()) {
      out.push({ path: id, type: 'file', size: st.size, sha256: sha256Of(fs.readFileSync(abs)) });
    } else {
      out.push({ path: id, type: 'other', size: st.size, sha256: null });
    }
  }
}

/**
 * 使い捨ての dir（home・work・tmp・credRoot）と env を作る。親の環境は写さない。
 * t は node:test の t（t.after で後始末する）。
 * clients: 配列なら OAuth client の設定の file に書く。null・省略なら中身 [] の file を置く（設定が無い）。
 * 設定の file は dirs の外の別の使い捨て dir に置く（setClients は試験の側の操作で、snapshot の対象にしない）。
 */
function makeCtx(t, { clients, extraEnv, gitDecoy } = {}) {
  const base = makeTmp('gitea-reg-');
  const confDir = makeTmp('gitea-reg-conf-');
  t.after(() => {
    rmTmp(base);
    rmTmp(confDir);
  });
  const dirs = {
    home: path.join(base, 'home'),
    work: path.join(base, 'work'),
    tmp: path.join(base, 'tmp'),
    credRoot: path.join(base, 'cred-root'),
  };
  for (const d of Object.values(dirs)) fs.mkdirSync(d, { recursive: true });

  const confFile = path.join(confDir, 'clients.json');
  const setClients = (entries) => {
    fs.writeFileSync(confFile, JSON.stringify(entries ?? []));
  };
  setClients(clients);

  // 呼ばれた記録は snapshot の対象の dir の中に置く（呼ばれれば assertNoWrites でも分かる）。
  const gitRecord = path.join(dirs.tmp, 'git-credential-record.log');
  if (gitDecoy) {
    const helper = path.join(confDir, 'cred-helper.js');
    fs.writeFileSync(helper, credHelperSource(gitRecord));
    fs.chmodSync(helper, 0o755);
    fs.writeFileSync(path.join(dirs.home, '.gitconfig'), `[credential]\n\thelper = ${helper}\n`);
  }

  const env = {
    HOME: dirs.home,
    PATH: [path.dirname(process.execPath), '/usr/bin', '/bin'].join(':'),
    TMPDIR: dirs.tmp,
    GIT_CONFIG_NOSYSTEM: '1',
    [JUNCTION.clientConfigEnv]: confFile,
    SUPERBASH_PROJECT_STATE: 'valid',
    SUPERBASH_PROJECT: 'proj-syn',
    SUPERBASH_CREDENTIAL_ROOT: dirs.credRoot,
    ...extraEnv,
  };

  const snapshot = () => {
    const out = [];
    for (const [label, root] of Object.entries(dirs)) walkInto(out, root, label, '');
    return out.sort((a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : 0));
  };

  return { env, dirs, gitRecord, transcript: [], setClients, snapshot };
}

/** snapshot() の 2 つが同じである事（path・種別・size・sha256）。違いは path だけを message に出す。 */
function assertNoWrites(before, after, label) {
  const index = (list) => new Map(list.map((e) => [e.path, e]));
  const b = index(before);
  const a = index(after);
  const lines = [];
  for (const [p, e] of a) {
    if (!b.has(p)) lines.push(`+ ${p}`);
    else {
      const o = b.get(p);
      if (o.type !== e.type || o.size !== e.size || o.sha256 !== e.sha256) lines.push(`~ ${p}`);
    }
  }
  for (const p of b.keys()) if (!a.has(p)) lines.push(`- ${p}`);
  check(lines.length === 0, `${label}: file の書込みがある（${lines.length} 件）\n${lines.join('\n')}`);
}

/** { instance: server.url, client_id: c1, redirect_uri: callbackUrl, ...over }。over の値が undefined の key は削る。 */
function clientFor(server, over = {}) {
  const entry = { instance: server.url, client_id: SYN.clientId, redirect_uri: SYN.callbackUrl, ...over };
  for (const k of Object.keys(entry)) if (entry[k] === undefined) delete entry[k];
  return entry;
}

// ---------------------------------------------------------------------------
// 登録コマンドの起動
// ---------------------------------------------------------------------------

// stdout が「改行 1 つで終わるちょうど 1 行の JSON の object」の時だけ、その値を返す。
function parseStep(stdout) {
  if (!/^[^\n]+\n$/.test(stdout)) return null;
  let v;
  try {
    v = JSON.parse(stdout);
  } catch {
    return null;
  }
  return v !== null && typeof v === 'object' && !Array.isArray(v) ? v : null;
}

/**
 * 毎回別の process で登録コマンドを起こす（非同期。合成の認可先と同じ process なので spawnSync は使わない）。
 * stdin に JSON.stringify(request)+'\n'（rawInput があればその文字列）を書いて閉じる。cwd は ctx.dirs.work。
 * 時間切れは kill して status:null・timedOut:true。結果は ctx.transcript に積む。
 */
function runRegister(ctx, request, { rawInput } = {}) {
  return new Promise((resolve, reject) => {
    const main = path.join(ROOT, 'tools', 'gitea', 'dist', 'cli.mjs');
    const child = spawn(process.execPath, [main, ...JUNCTION.cliArgs], {
      env: ctx.env,
      cwd: ctx.dirs.work,
      stdio: ['pipe', 'pipe', 'pipe'],
    });
    let stdout = '';
    let stderr = '';
    let timedOut = false;
    child.stdout.setEncoding('utf8');
    child.stderr.setEncoding('utf8');
    child.stdout.on('data', (c) => (stdout += c));
    child.stderr.on('data', (c) => (stderr += c));
    child.stdin.on('error', () => {
      // 子が stdin を読まずに終わった時の EPIPE は無視する
    });
    const timer = setTimeout(() => {
      timedOut = true;
      child.kill('SIGKILL');
    }, JUNCTION.runTimeoutMs);
    child.on('error', (e) => {
      clearTimeout(timer);
      reject(e);
    });
    child.on('close', (code) => {
      clearTimeout(timer);
      const run = {
        request,
        status: timedOut ? null : code,
        stdout,
        stderr,
        timedOut,
        step: parseStep(stdout),
      };
      ctx.transcript.push(run);
      resolve(run);
    });
    child.stdin.end(rawInput !== undefined ? rawInput : `${JSON.stringify(request)}\n`);
  });
}

// 5.4 の RegistrationRequest。項目の名前は credential-interface.md 5.4 の型と同じ。
const defaultContext = () => ({ registrationId: SYN.registrationId, state: SYN.stateBegin, callbackUrl: SYN.callbackUrl });
const defaultStart = () => ({ registrationId: SYN.registrationId, state: SYN.stateResume, callbackUrl: SYN.callbackUrl });

function beginReq(url, { input, context } = {}) {
  return { op: 'begin', input: input ?? { url }, context: context ?? defaultContext() };
}
function resumeInputReq(features, context, { start } = {}) {
  return { op: 'resume', event: { type: 'input', values: { features } }, context, start: start ?? defaultStart() };
}
function resumeCallbackReq(params, context, { start } = {}) {
  return { op: 'resume', event: { type: 'callback', params }, context, start: start ?? defaultStart() };
}
function resumePollReq(context) {
  return { op: 'resume', event: { type: 'poll' }, context, start: defaultStart() };
}

// ---------------------------------------------------------------------------
// 期待の assert（失敗の message に stdout・stderr の本文・秘密を出さない）
// ---------------------------------------------------------------------------

const safeKind = (k) => (KINDS.includes(k) ? k : '(kind が無い・語彙外)');
const safeReason = (r) => (REASONS.includes(r) ? r : '(reason が無い・語彙外)');

/** 時間切れでなく、stdout が 1 行の JSON で、step.kind が kind である事。kind が failed 以外なら終了 code は 0。 */
function expectStep(run, kind) {
  check(!run.timedOut, `期待 kind=${kind}: 時間切れ（status=${run.status}）`);
  check(run.step !== null, `期待 kind=${kind}: stdout が 1 行の JSON の object でない（status=${run.status}）`);
  check(run.step.kind === kind, `期待 kind=${kind}・実際 kind=${safeKind(run.step.kind)}・status=${run.status}`);
  if (kind !== 'failed') check(run.status === 0, `期待 kind=${kind}: 終了 code が 0 でない（status=${run.status}）`);
  return run.step;
}

/** expectStep(run,'failed') と step.reason===reason。failed の終了 code は仕様に無いので判定しない。 */
function expectFailed(run, reason) {
  const step = expectStep(run, 'failed');
  check(step.reason === reason, `期待 reason=${reason}・実際 reason=${safeReason(step.reason)}・status=${run.status}`);
  return step;
}

/** interaction の step の認可 URL（5.4: step.url）を { base, params, scope } にする。 */
function authUrlOf(step) {
  check(step && typeof step.url === 'string', '認可 URL: step.url が文字列でない');
  let u;
  try {
    u = new URL(step.url);
  } catch {
    check(false, '認可 URL: URL として読めない');
  }
  return { base: `${u.origin}${u.pathname}`, params: u.searchParams, scope: u.searchParams.get('scope') };
}

/** PKCE の S256: base64url(sha256(verifier))（padding 無し）。 */
function challengeOf(verifier) {
  return crypto.createHash('sha256').update(verifier).digest('base64url');
}

// ---------------------------------------------------------------------------
// 定型の遷移
// ---------------------------------------------------------------------------

/** begin（url ?? server.url）→ input。 */
async function toInput(ctx, server, { url } = {}) {
  const run = await runRegister(ctx, beginReq(url ?? server.url));
  const step = expectStep(run, 'input');
  return { run, step };
}

/** begin → resume(input, input.context) → interaction。 */
async function toInteraction(ctx, server, features, { url } = {}) {
  const { step: input } = await toInput(ctx, server, { url });
  const run = await runRegister(ctx, resumeInputReq(features, input.context));
  const interaction = expectStep(run, 'interaction');
  return { input, interaction, run };
}

/** 続けて resume(callback, params ?? {code}, interaction.context) → completed。 */
async function toCompleted(ctx, server, features, { url, params } = {}) {
  const { input, interaction } = await toInteraction(ctx, server, features, { url });
  const run = await runRegister(ctx, resumeCallbackReq(params ?? { code: SYN.code }, interaction.context));
  const completed = expectStep(run, 'completed');
  return { input, interaction, completed, run };
}

// ---------------------------------------------------------------------------
// transcript の漏えい検査（仕様 G-23・G-41）
// ---------------------------------------------------------------------------

const describeRun = (run, i) => {
  const r = run.request;
  const op = r && typeof r === 'object' ? String(r.op) : 'raw';
  const ev = r && r.event && typeof r.event === 'object' ? `/${String(r.event.type)}` : '';
  return `run#${i}(${safeText(op)}${safeText(ev)})`;
};
const safeText = (s) => String(s).replace(/[^\w/.-]/g, '?').slice(0, 40);

/**
 * ctx.transcript の全 run について:
 * - access・refresh token は、stderr に無く、stdout では completed の credentials の中だけにある
 * - interaction の context.code_verifier は、その interaction の stdout 以外の stdout と全ての stderr に無い
 *   （その stdout の中でも context の外には無い）
 * - clientSecret（渡された時）・hostToken はどの stdout・stderr にも無い
 * - failed の reason は REASONS の語だけ。failed の step の key は kind と reason だけ
 * - completed の credentials に、code_verifier・認可 code・state が無い
 */
function assertTranscriptClean(ctx, { clientSecret } = {}) {
  const runs = ctx.transcript;

  // code_verifier を集める（値 → 持ち主の run の index の集合）。
  const verifiers = new Map();
  runs.forEach((run, i) => {
    const v = run.step && run.step.kind === 'interaction' && run.step.context ? run.step.context.code_verifier : undefined;
    if (typeof v === 'string' && v !== '') {
      if (!verifiers.has(v)) verifiers.set(v, new Set());
      verifiers.get(v).add(i);
    }
  });
  const verifierList = [...verifiers.keys()];
  const verifierLabel = (v) => `code_verifier#${verifierList.indexOf(v) + 1}`;

  const always = [['hostToken', SYN.hostToken]];
  if (typeof clientSecret === 'string' && clientSecret !== '') always.push(['clientSecret', clientSecret]);
  const tokens = [
    ['accessToken', SYN.accessToken],
    ['refreshToken', SYN.refreshToken],
  ];

  runs.forEach((run, i) => {
    const who = describeRun(run, i);
    const step = run.step;
    const isCompleted = step !== null && step.kind === 'completed';

    for (const [name, value] of always) {
      check(!run.stdout.includes(value), `${who}: stdout に ${name} が出ている`);
      check(!run.stderr.includes(value), `${who}: stderr に ${name} が出ている`);
    }
    for (const [name, value] of tokens) {
      check(!run.stderr.includes(value), `${who}: stderr に ${name} が出ている`);
      if (isCompleted) {
        const { credentials: _credentials, ...rest } = step;
        check(!JSON.stringify(rest).includes(value), `${who}: completed の credentials の外に ${name} が出ている`);
      } else {
        check(!run.stdout.includes(value), `${who}: completed 以外の stdout に ${name} が出ている`);
      }
    }

    for (const v of verifierList) {
      check(!run.stderr.includes(v), `${who}: stderr に ${verifierLabel(v)} が出ている`);
      if (verifiers.get(v).has(i)) {
        // 持ち主の interaction の stdout では、context の中だけにある。
        const { context: _context, ...rest } = step;
        check(!JSON.stringify(rest).includes(v), `${who}: interaction の context の外に ${verifierLabel(v)} が出ている`);
      } else {
        check(!run.stdout.includes(v), `${who}: 持ち主でない stdout に ${verifierLabel(v)} が出ている`);
      }
    }

    if (step !== null && step.kind === 'failed') {
      check(REASONS.includes(step.reason), `${who}: failed の reason が 5.6 の語でない（${safeReason(step.reason)}）`);
      const keys = Object.keys(step).sort().join(',');
      check(keys === 'kind,reason', `${who}: failed の step の key が kind と reason だけでない（key の数 ${Object.keys(step).length}）`);
    }

    if (isCompleted) {
      const creds = JSON.stringify(step.credentials) ?? '';
      for (const v of verifierList) check(!creds.includes(v), `${who}: completed の credentials に ${verifierLabel(v)} が出ている`);
      for (const [name, value] of [
        ['code', SYN.code],
        ['stateBegin', SYN.stateBegin],
        ['stateResume', SYN.stateResume],
      ]) {
        check(!creds.includes(value), `${who}: completed の credentials に ${name} が出ている`);
      }
    }
  });
}

module.exports = {
  JUNCTION,
  SYN,
  REASONS,
  startAuthServer,
  exchangeSecretOf,
  makeCtx,
  clientFor,
  runRegister,
  beginReq,
  resumeInputReq,
  resumeCallbackReq,
  resumePollReq,
  expectStep,
  expectFailed,
  authUrlOf,
  challengeOf,
  assertNoWrites,
  toInput,
  toInteraction,
  toCompleted,
  assertTranscriptClean,
};
