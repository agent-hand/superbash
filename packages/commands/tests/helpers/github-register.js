'use strict';
// GitHub App の認可登録（仕様 docs/specs/github-credential-registration.md の 5〜8 章・10.1）の独立試験（#103）の共通。
// 合成の GitHub（127.0.0.1 の HTTP server）と合成の値だけを使う。実在の GitHub・実の秘密・実際の認可は使わない。
//
// 製品（#46）との接点は、この file の MODULE・EXPORT と、下の「接点の形」だけである。
// 仕様は App の設定の経路の名前を固定していない（10.1 の GQ-4 は「typed resolver と合成の fixture」まで）。
// 実装が別の名前・file・形にした時は、この file だけを合わせる。試験の本体と期待結果は変えない。
//
// 接点の形（試験の側の案）:
//   createGithubRegistration({ resolveAppConfig, endpoints, now }) => { beginRegistration, completeRegistration }
//   - resolveAppConfig(): App の設定（{ slug, clientId, clientSecret, callbackUrl, setupUrl, permissions }）か undefined。
//   - endpoints: { web, api }。web は github.com、api は api.github.com に当たる。path は後ろにそのまま足す。
//   - now(): 現在の時刻（epoch の ms）。
//   - beginRegistration(input, start)・completeRegistration({ op: 'resume', event, context, start }) は基準図 3 章の名前と型。
// 合成の前提（仕様が未確認としている点）:
//   - 権限の値の形は { administration: 'write', contents: 'write', metadata: 'read' }（GQ-5 の「残る事」）。
//   - 交換の応答は、Accept が JSON を含めば JSON、他は form で返す。

const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const http = require('node:http');
const path = require('node:path');

const { ROOT } = require('./env');

const MODULE = path.join(ROOT, 'src', 'github', 'lib', 'register.ts');
const EXPORT = 'createGithubRegistration';

// 合成の値（実在しない）。出力に出ない事を確かめるため、識別できる文字列にする。
const SYN = Object.freeze({
  slug: 'synthetic-superbash-app',
  clientId: 'synthetic-client-id-0001',
  clientSecret: 'SYNTH-CLIENT-SECRET-7f3a91c2d4e5',
  accessToken: 'SYNTH-USER-ACCESS-TOKEN-0b1c2d3e4f5a6b7c',
  refreshToken: 'SYNTH-REFRESH-TOKEN-9a8b7c6d5e4f3a2b',
  code: 'SYNTH-OAUTH-CODE-5b8e2a7c9d10',
  marker: 'SYNTH-UPSTREAM-BODY-MARKER-91ac',
  callbackUrl: 'http://127.0.0.1:9/credential/callback',
  registrationId: 'synthetic-registration-0001',
});

const T0 = Date.parse('2026-12-31T00:00:00Z');
const ACCESS_TTL_S = 28800;
const REFRESH_TTL_S = 15897600;
const FULL_PERMISSIONS = Object.freeze({ administration: 'write', contents: 'write', metadata: 'read' });
const FEATURES = Object.freeze(['repo.create', 'release.create']);
const KINDS = ['input', 'interaction', 'pending', 'completed', 'failed'];
const FIELD_TYPES = ['text', 'select', 'multiselect', 'password'];
const CREDENTIAL_KEYS = [
  'kind',
  'accessToken',
  'accessTokenExpiresAt',
  'refreshToken',
  'refreshTokenExpiresAt',
  'installationId',
  'account',
  'repositorySelection',
  'repositories',
  'features',
  'verifiedAt',
];
const RFC3339_UTC = /^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}([.][0-9]+)?(Z|[+]00:00)$/;

/** 登録の関数を読む。未実装の時は、理由の分かる誤りで落とす。 */
function loadFactory() {
  let mod;
  try {
    mod = require(MODULE);
  } catch (e) {
    throw new Error(`登録の module を読めない（未実装、または名前が違う）: ${MODULE}: ${e.message}`);
  }
  const fn = mod[EXPORT];
  if (typeof fn !== 'function') throw new Error(`${MODULE} が ${EXPORT} を export していない`);
  return fn;
}

/** 合成の App の設定。over の値が undefined の key は消す。 */
function appConfig(over = {}) {
  const c = {
    slug: SYN.slug,
    clientId: SYN.clientId,
    clientSecret: SYN.clientSecret,
    callbackUrl: SYN.callbackUrl,
    setupUrl: SYN.callbackUrl,
    permissions: { ...FULL_PERMISSIONS },
    ...over,
  };
  for (const k of Object.keys(c)) if (c[k] === undefined) delete c[k];
  return c;
}

function installation({ id, login, accountId, type, selection, permissions = FULL_PERMISSIONS, suspendedAt = null }) {
  return {
    id,
    app_slug: SYN.slug,
    account: { login, id: accountId, type },
    target_type: type,
    repository_selection: selection,
    permissions: { ...permissions },
    suspended_at: suspendedAt,
  };
}

function repo(id, owner, name) {
  return { id, name, full_name: `${owner}/${name}`, owner: { login: owner } };
}

function s256(v) {
  return crypto.createHash('sha256').update(v).digest('base64url');
}

function readBody(req) {
  return new Promise((resolve) => {
    const chunks = [];
    req.on('data', (b) => chunks.push(b));
    req.on('end', () => resolve(Buffer.concat(chunks).toString('utf8')));
  });
}

function parseBody(req, text) {
  if ((req.headers['content-type'] || '').includes('json')) {
    try {
      return JSON.parse(text) || {};
    } catch {
      return {};
    }
  }
  return Object.fromEntries(new URLSearchParams(text));
}

async function handle(state, req, res) {
  const url = new URL(req.url, 'http://127.0.0.1');
  const text = await readBody(req);
  const auth = req.headers.authorization || '';
  state.requests.push({ method: req.method, path: url.pathname, authorized: auth.includes(SYN.accessToken) });
  const json = (status, body) => {
    res.writeHead(status, { 'content-type': 'application/json' });
    res.end(JSON.stringify(body));
  };

  if (req.method === 'POST' && url.pathname === '/login/oauth/access_token') {
    const body = parseBody(req, text);
    state.exchanges += 1;
    if (typeof body.code_verifier === 'string' && body.code_verifier !== '') state.verifiers.push(body.code_verifier);
    if (state.exchange.status !== 200) return json(state.exchange.status, { message: SYN.marker });
    const ok =
      body.client_id === SYN.clientId &&
      body.client_secret === SYN.clientSecret &&
      body.code === SYN.code &&
      typeof body.code_verifier === 'string' &&
      state.challenge !== null &&
      s256(body.code_verifier) === state.challenge;
    if (!ok || state.exchange.error) return json(200, { error: 'bad_verification_code', error_description: SYN.marker });
    const grant = {
      access_token: SYN.accessToken,
      token_type: 'bearer',
      scope: '',
      expires_in: ACCESS_TTL_S,
      refresh_token: SYN.refreshToken,
      refresh_token_expires_in: REFRESH_TTL_S,
    };
    for (const k of state.exchange.omit) delete grant[k];
    if ((req.headers.accept || '').includes('json')) return json(200, grant);
    res.writeHead(200, { 'content-type': 'application/x-www-form-urlencoded' });
    return res.end(new URLSearchParams(Object.entries(grant).map(([k, v]) => [k, String(v)])).toString());
  }

  if (req.method === 'GET' && url.pathname.startsWith('/api/user/installations')) {
    if (!auth.includes(SYN.accessToken)) return json(401, { message: 'Bad credentials' });
    if (state.apiStatus !== 200) return json(state.apiStatus, { message: SYN.marker });
    if (url.pathname === '/api/user/installations') {
      return json(200, { total_count: state.installations.length, installations: state.installations });
    }
    const m = url.pathname.match(/^[/]api[/]user[/]installations[/]([0-9]+)[/]repositories$/);
    if (m) {
      const id = Number(m[1]);
      // lenient: 利用者の一覧には無いが、repository の照会には答えてしまう installation（一覧の照合を省いた実装を検出する）。
      const inst = state.installations.find((i) => i.id === id) || state.lenient.find((i) => i.id === id);
      if (!inst) return json(404, { message: 'Not Found' });
      const repos = state.repositories[id] || [];
      return json(200, { total_count: repos.length, repository_selection: inst.repository_selection, repositories: repos });
    }
  }
  return json(404, { message: 'Not Found' });
}

/** 合成の GitHub を起こす。state を書き換えて条件を作る。 */
function startFakeGithub() {
  const state = {
    installations: [], // 認可した利用者の installation の一覧
    lenient: [],
    repositories: {}, // installation の id -> repository の配列
    challenge: null, // 認可 URL の code_challenge（Flow.oauth が写す）
    exchange: { status: 200, error: false, omit: [] },
    apiStatus: 200,
    requests: [],
    exchanges: 0,
    verifiers: [],
  };
  const server = http.createServer((req, res) => {
    handle(state, req, res).catch(() => {
      res.statusCode = 500;
      res.end();
    });
  });
  return new Promise((resolve) => {
    server.listen(0, '127.0.0.1', () => {
      const origin = `http://127.0.0.1:${server.address().port}`;
      resolve({
        state,
        endpoints: { web: origin, api: `${origin}/api` },
        close: () =>
          new Promise((done) => {
            if (server.closeAllConnections) server.closeAllConnections();
            server.close(() => done());
          }),
      });
    });
  });
}

/** 標準の合成の状態: 対象の installation（login に大文字を含む）と、同じ利用者が見える別の account の installation。 */
function seed(gh, { type = 'Organization', selection = 'selected', permissions = FULL_PERMISSIONS, suspendedAt = null } = {}) {
  const login = type === 'User' ? 'Synth-User' : 'Synth-Org';
  const inst = installation({ id: 4101, login, accountId: 9001, type, selection, permissions, suspendedAt });
  const other = installation({ id: 4999, login: 'Other-Org', accountId: 9999, type: 'Organization', selection: 'all' });
  gh.state.installations.push(inst, other);
  gh.state.repositories[inst.id] = [repo(7001, login, 'alpha'), repo(7002, login, 'beta')];
  gh.state.repositories[other.id] = [repo(7999, 'Other-Org', 'zeta')];
  return inst;
}

/** 応答の型（基準図 3 章の RegistrationStep）と、S02（password の欄・token を入れる欄が無い）を確かめる。 */
function checkStep(step) {
  assert.ok(step && typeof step === 'object' && !Array.isArray(step), '応答は object である');
  assert.ok(KINDS.includes(step.kind), `kind が 5 つのどれでも無い: ${String(step.kind)}`);
  if (step.kind === 'input') {
    assert.ok(step.screen && typeof step.screen.title === 'string', 'input の screen.title は文字列');
    assert.ok(Array.isArray(step.screen.fields), 'input の screen.fields は配列');
    for (const f of step.screen.fields) {
      assert.equal(typeof f.name, 'string', '欄の name は文字列');
      assert.equal(typeof f.label, 'string', '欄の label は文字列');
      assert.ok(FIELD_TYPES.includes(f.type), `欄の type が画面定義に無い: ${String(f.type)}`);
      assert.equal(typeof f.required, 'boolean', '欄の required は真偽値');
      assert.notEqual(f.type, 'password', `S02: password 型の欄がある（${f.name}）`);
      assert.doesNotMatch(`${f.name} ${f.label}`, /token|secret|password|トークン|パスワード/i, `S02: token を入れる欄がある（${f.name}）`);
      if (f.options !== undefined) {
        assert.ok(Array.isArray(f.options), '欄の options は配列');
        for (const o of f.options) {
          assert.equal(typeof o.value, 'string', '候補の value は文字列');
          assert.equal(typeof o.label, 'string', '候補の label は文字列');
        }
      }
    }
    assert.ok('context' in step, 'input は context を持つ');
  } else if (step.kind === 'interaction') {
    assert.equal(typeof step.url, 'string', 'interaction の url は文字列');
    assert.match(step.url, /^https?:[/][/]/, 'interaction の url は http・https');
    assert.ok(step.wait && typeof step.wait.type === 'string', 'interaction は wait を持つ');
    assert.ok('context' in step, 'interaction は context を持つ');
  } else if (step.kind === 'completed') {
    assert.equal(typeof step.target, 'string', 'completed の target は文字列');
    assert.ok(step.credentials && typeof step.credentials === 'object' && Object.keys(step.credentials).length > 0, 'completed の credentials は空で無い object');
  } else if (step.kind === 'failed') {
    assert.equal(typeof step.reason, 'string', 'failed の reason は文字列');
  }
}

/** 診断用: failed の時の理由。 */
function why(step) {
  return step && step.kind === 'failed' ? `failed の reason: ${step.reason}` : `kind: ${step && step.kind}`;
}

function optionFields(step) {
  return step.screen.fields.filter((f) => Array.isArray(f.options) && f.options.length > 0);
}

/**
 * 共通側（Server）の役をする。1 回の要求ごとに新しい state を発行し（#89 5.5）、context は JSON にして預かって返す。
 * 呼び出しの間の process の stdout・stderr への書込みを記録する（S01）。
 */
class Flow {
  constructor(gh, opts = {}) {
    this.gh = gh;
    this.config = 'config' in opts ? opts.config : appConfig();
    this.clock = { ms: opts.startMs === undefined ? T0 : opts.startMs };
    this.steps = [];
    this.states = [];
    this.captured = [];
    this.context = undefined;
    this.last = undefined;
    this.features = [];
    this.seq = 0;
    const factory = loadFactory();
    this.reg = factory({ resolveAppConfig: () => this.config, endpoints: gh.endpoints, now: () => this.clock.ms });
  }

  /** 今 有効な state（最後に発行した物）。 */
  get state() {
    return this.states[this.states.length - 1];
  }

  start() {
    this.seq += 1;
    const state = `synth-state-${this.seq}-${crypto.randomBytes(12).toString('hex')}`;
    this.states.push(state);
    return { registrationId: SYN.registrationId, state, callbackUrl: SYN.callbackUrl };
  }

  async call(fn) {
    const out = process.stdout.write;
    const err = process.stderr.write;
    const sink = this.captured;
    process.stdout.write = function (chunk, ...rest) {
      sink.push(String(chunk));
      return out.call(process.stdout, chunk, ...rest);
    };
    process.stderr.write = function (chunk, ...rest) {
      sink.push(String(chunk));
      return err.call(process.stderr, chunk, ...rest);
    };
    let step;
    try {
      step = await fn();
    } finally {
      process.stdout.write = out;
      process.stderr.write = err;
    }
    checkStep(step);
    this.steps.push(step);
    if ('context' in step) this.context = step.context === undefined ? undefined : JSON.parse(JSON.stringify(step.context));
    this.last = step;
    return step;
  }

  begin() {
    const start = this.start();
    return this.call(() => this.reg.beginRegistration({}, start));
  }

  resume(event) {
    const start = this.start();
    return this.call(() => this.reg.completeRegistration({ op: 'resume', event, context: this.context, start }));
  }

  /** 順 2: 利用機能を選ぶ。pick が無ければ、示された候補を全て選ぶ。 */
  selectFeatures(pick) {
    const step = this.last;
    assert.equal(step.kind, 'input', why(step));
    const field = optionFields(step).find((f) => f.options.some((o) => FEATURES.includes(o.value)));
    assert.ok(field, '利用機能の選択の欄（候補が repo.create・release.create）が無い');
    const offered = field.options.map((o) => o.value);
    for (const v of offered) assert.ok(FEATURES.includes(v), `仕様に無い機能が候補にある: ${v}`);
    let chosen = pick ? pick(offered) : offered;
    if (field.type !== 'multiselect') chosen = chosen.slice(0, 1);
    this.features = chosen;
    return this.resume({ type: 'input', values: { [field.name]: field.type === 'multiselect' ? chosen : chosen[0] } });
  }

  /** 順 3: setup URL への戻り。state は Server が照合の後に除くので、params に入れない。 */
  setup(params) {
    return this.resume({ type: 'callback', params });
  }

  /** 順 4: OAuth の戻り。直前の認可 URL の code_challenge を合成の GitHub へ写す（利用者が認可の画面を開いた事に当たる）。 */
  oauth(params = { code: SYN.code }) {
    if (this.last && this.last.kind === 'interaction') {
      try {
        this.gh.state.challenge = new URL(this.last.url).searchParams.get('code_challenge');
      } catch {
        this.gh.state.challenge = null;
      }
    }
    return this.resume({ type: 'callback', params });
  }

  /** 順 5: 登録対象の確認。候補のある欄は、select は先頭、multiselect は全てを選ぶ。mutate で値を差し替えられる。 */
  confirm(mutate) {
    const step = this.last;
    assert.equal(step.kind, 'input', why(step));
    const values = {};
    for (const f of optionFields(step)) values[f.name] = f.type === 'multiselect' ? f.options.map((o) => o.value) : f.options[0].value;
    return this.resume({ type: 'input', values: mutate ? mutate(values, step) : values });
  }
}

/** 順 upto（1〜5）まで正常に進める。途中の応答の kind を確かめる。 */
async function advance(flow, upto, installationId) {
  let s = await flow.begin();
  assert.equal(s.kind, 'input', `順 1: ${why(s)}`);
  if (upto === 1) return s;
  s = await flow.selectFeatures();
  assert.equal(s.kind, 'interaction', `順 2: ${why(s)}`);
  if (upto === 2) return s;
  s = await flow.setup({ installation_id: String(installationId), setup_action: 'install' });
  assert.equal(s.kind, 'interaction', `順 3: ${why(s)}`);
  if (upto === 3) return s;
  s = await flow.oauth();
  assert.equal(s.kind, 'input', `順 4: ${why(s)}`);
  if (upto === 4) return s;
  return flow.confirm();
}

function assertFailed(step, where) {
  assert.equal(step.kind, 'failed', `${where || ''} failed を期待した。${why(step)}`);
  assert.notEqual(step.reason, '', 'failed の reason は空で無い');
  assert.ok(!step.reason.includes(SYN.marker), 'X02: failed の reason に provider の応答の本文がある');
}

/** 6.1 の欄と 6.2 の対象キー。合成の GitHub の今の状態と照らす。 */
function assertCompleted(step, flow, inst) {
  assert.equal(step.kind, 'completed', why(step));
  assert.equal(step.target, inst.account.login.toLowerCase(), '6.2・K03: target は account の login を ASCII の小文字にした値');
  const c = step.credentials;
  assert.deepEqual(Object.keys(c).sort(), [...CREDENTIAL_KEYS].sort(), '6.1: credentials の欄');
  assert.equal(c.kind, 'github-app-user-token');
  assert.equal(c.accessToken, SYN.accessToken);
  assert.equal(c.refreshToken, SYN.refreshToken);
  for (const k of ['accessTokenExpiresAt', 'refreshTokenExpiresAt', 'verifiedAt']) {
    assert.equal(typeof c[k], 'string', `${k} は文字列`);
    assert.match(c[k], RFC3339_UTC, `${k} は UTC の RFC 3339`);
  }
  assert.equal(Date.parse(c.accessTokenExpiresAt), flow.clock.ms + ACCESS_TTL_S * 1000, '7.2: 応答を受けた時刻 + expires_in');
  assert.equal(Date.parse(c.refreshTokenExpiresAt), flow.clock.ms + REFRESH_TTL_S * 1000, '7.2: 応答を受けた時刻 + refresh_token_expires_in');
  assert.equal(Date.parse(c.verifiedAt), flow.clock.ms, '6.1: 照合の時刻');
  assert.equal(c.installationId, inst.id, 'installationId は照合済みの数値');
  assert.deepEqual(Object.keys(c.account).sort(), ['id', 'login', 'type']);
  assert.equal(c.account.login, inst.account.login);
  assert.equal(c.account.id, inst.account.id);
  assert.equal(String(c.account.type).toLowerCase(), inst.account.type.toLowerCase(), 'account.type は個人か organization かを表す');
  assert.equal(c.repositorySelection, inst.repository_selection);
  const expected =
    inst.repository_selection === 'selected'
      ? (flow.gh.state.repositories[inst.id] || []).map((r) => ({ id: r.id, fullName: r.full_name })).sort((a, b) => a.id - b.id)
      : [];
  assert.ok(Array.isArray(c.repositories), 'repositories は配列');
  assert.deepEqual([...c.repositories].sort((a, b) => a.id - b.id), expected, '6.1: selected は照合できた repository、all は空');
  assert.deepEqual([...c.features].sort(), [...flow.features].sort(), '6.1: 選び、権限を確かめた機能');
  const text = JSON.stringify(step);
  for (const v of [SYN.clientSecret, SYN.code, ...flow.gh.state.verifiers, ...flow.states]) {
    assert.ok(!text.includes(v), '6.1: client_secret・code・code_verifier・state を completed に入れない');
  }
}

/** S01: 合成の秘密が、completed の credentials と context 以外の出力に無い。 */
function assertNoLeak(flow) {
  const secrets = [SYN.clientSecret, SYN.accessToken, SYN.refreshToken, SYN.code, ...flow.gh.state.verifiers];
  const surfaces = [['process の stdout・stderr', flow.captured.join('')]];
  flow.steps.forEach((s, i) => {
    if (s.kind === 'interaction') surfaces.push([`応答 ${i + 1} の url`, s.url]);
    if (s.kind === 'input') surfaces.push([`応答 ${i + 1} の screen`, JSON.stringify(s.screen)]);
    if (s.kind === 'failed') surfaces.push([`応答 ${i + 1} の reason`, s.reason]);
    if (s.kind === 'completed') surfaces.push([`応答 ${i + 1} の target`, s.target]);
  });
  for (const [name, text] of surfaces) {
    secrets.forEach((secret, n) => {
      assert.ok(!text.includes(secret), `S01: ${name} に合成の秘密（${n + 1} 番目）がある`);
    });
  }
}

module.exports = {
  MODULE,
  EXPORT,
  SYN,
  T0,
  ACCESS_TTL_S,
  FULL_PERMISSIONS,
  FEATURES,
  loadFactory,
  appConfig,
  installation,
  repo,
  startFakeGithub,
  seed,
  Flow,
  advance,
  optionFields,
  why,
  assertFailed,
  assertCompleted,
  assertNoLeak,
};
