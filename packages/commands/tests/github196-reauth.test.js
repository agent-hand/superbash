'use strict';
// #196 B。仕様 docs/specs/github-app-manifest-registration.md 6.4 の T-11〜T-15。
// 課題要約と仕様の番号・内容は一致（T-11 再認可のみ / T-12 初回・破損・失効 / T-13 metadata と pem 破棄 / T-14 非露出 / T-15 利用葉）。
// 全て合成。7 章の V-3〜V-7・V-16 と実 provider の受理は未実証で、ここでは確認しない。
// 初回の manifest 欄の全体（A）と、共通側の I-1〜I-3（#195）は見ない。

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { handleRegistration } = require('../src/github/lib/registration.ts');
const { repoCreate, releaseCreate } = require('../src/github/lib/github.ts');
const { holds } = require('../src/github/lib/app.ts');
const fx = require('./helpers/github196-reauth.js');

const { WEB, API, SECRET, PEM, HOOK, APP, start, installation, routes, world, creates } = fx;

const begin = (w, existing) => handleRegistration({
  op: 'begin', input: {}, context: start(1), ...(existing === undefined ? {} : { existing }),
}, w.deps);
const resume = (w, type, payload, context, n) => handleRegistration({
  op: 'resume', event: { type, ...payload }, context, start: start(n),
}, w.deps);

function shownOf(step) {
  if (step.kind === 'input') return step.screen;
  if (step.kind === 'interaction') return { url: step.url, post: step.post ?? null };
  if (step.kind === 'failed') return step.reason;
  return null;
}

const ACCESS = 'synthetic-access';
const REFRESH = 'synthetic-refresh';
const OAUTH_CODE = 'oauth-code';
const MANIFEST_CODE = 'manifest-code_1';
const asText = (value) => (typeof value === 'string' ? value : JSON.stringify(value));

/** 4 章「秘密」・6.4 T-14。screen の全体・url・post・failed の reason に token と code が無い。context は code と pem だけ（token は仕様どおり context に在る）。client_secret は shown と failed。completed の credentials は対象外。 */
function assertHidden(step) {
  const tokenAndCode = [ACCESS, REFRESH, OAUTH_CODE, MANIFEST_CODE];
  const faces = [];
  if (step.screen !== undefined) faces.push(['screen', step.screen, [SECRET, PEM, HOOK, ...tokenAndCode]]);
  if (step.url !== undefined) faces.push(['url', step.url, [SECRET, PEM, HOOK, ...tokenAndCode]]);
  if (step.post !== undefined) faces.push(['post', step.post, [SECRET, PEM, HOOK, ...tokenAndCode]]);
  if (step.kind === 'failed') faces.push(['reason', step.reason, [SECRET, PEM, HOOK, ...tokenAndCode]]);
  if (step.context !== undefined) faces.push(['context', step.context, [PEM, HOOK, OAUTH_CODE, MANIFEST_CODE]]);
  for (const [name, value, marks] of faces) {
    const text = asText(value);
    for (const mark of marks) assert.equal(text.includes(mark), false, `${step.kind} ${name}`);
  }
  if (step.credentials) {
    const text = JSON.stringify(step.credentials);
    for (const mark of [PEM, HOOK]) assert.equal(text.includes(mark), false, step.kind);
  }
  if (step.kind === 'failed') {
    const text = asText(step);
    for (const mark of [SECRET, PEM, HOOK, ...tokenAndCode]) assert.equal(text.includes(mark), false, step.kind);
  }
}

async function toReauthConfirm(w) {
  const r1 = await begin(w, { registration: { app: APP } });
  assert.equal(r1.kind, 'interaction');
  const r2 = await resume(w, 'callback', { params: { code: 'oauth-code', state: 'state-1' } }, r1.context, 2);
  assert.equal(r2.kind, 'input');
  return { r1, r2 };
}

const NL = String.fromCharCode(10);
// 例外は指示元の回答 bb-bti8ub の 6 行だけ（ref-46 の register.ts:16・21、dist の cli.mjs・main.mjs の各 2 行）。完全一致・file ごと各 1 回。パターンでは広げない。
const MANIFEST_HOME_LINE = "export const MANIFEST_HOME = 'https://github.com/agent-hand/superbash';";
const MANIFEST_HOME_REL = 'src/github/lib/register.ts';
const ENDPOINTS_LINE = "export const GITHUB_ENDPOINTS: Endpoints = { web: 'https://github.com', api: 'https://api.github.com' };";
const ENDPOINTS_DIST_LINE = 'var GITHUB_ENDPOINTS = { web: "https://github.com", api: "https://api.github.com" };';
const MANIFEST_HOME_DIST_LINE = 'var MANIFEST_HOME = "https://github.com/agent-hand/superbash";';
const DIST_RELS = ['tools/github/dist/cli.mjs', 'tools/github/dist/main.mjs'];
// #52 の REST 方式（docs/specs/github-credential-use.md）の葉 src/github/lib/github.ts の 2 行と、dist に写った各 2 行（指示 bb-g0hjed の案 A）。
// host は同じ file の定数 API_HOST・UPLOAD_HOST（公式 GitHub）で、行の中に host の文字列は無い。完全一致・file ごと各 1 回。パターンでは広げない。
const REST_REL = 'src/github/lib/github.ts';
const REST_SRC_LINES = [
  "const API_ORIGIN = `https://${API_HOST}`;",
  "  if (!upload) return fail(EXIT.FAIL, `asset の添付先（upload_url）が https://${UPLOAD_HOST} で無い（送らない）。${await cleanup()}`);",
];
const REST_DIST_LINES = [
  "var API_ORIGIN = `https://${API_HOST}`;",
  "  if (!upload) return fail(EXIT.FAIL, `asset \\u306E\\u6DFB\\u4ED8\\u5148\\uFF08upload_url\\uFF09\\u304C https://${UPLOAD_HOST} \\u3067\\u7121\\u3044\\uFF08\\u9001\\u3089\\u306A\\u3044\\uFF09\\u3002${await cleanup()}`);",
];
const ALLOWED = {
  [MANIFEST_HOME_REL]: [ENDPOINTS_LINE, MANIFEST_HOME_LINE],
  [REST_REL]: [...REST_SRC_LINES],
  [DIST_RELS[0]]: [ENDPOINTS_DIST_LINE, MANIFEST_HOME_DIST_LINE, ...REST_DIST_LINES],
  [DIST_RELS[1]]: [ENDPOINTS_DIST_LINE, MANIFEST_HOME_DIST_LINE, ...REST_DIST_LINES],
};
const urlsOf = (line) => line.match(/https?:\/\/[^'"`\s]+/g) ?? [];
/** text の中で re に合う行がちょうど 1 行であることを確かめ、その行を返す。 */
function declLine(text, re, label) {
  const found = text.split(NL).filter((l) => re.test(l));
  assert.equal(found.length, 1, label);
  return found[0];
}
const HTTP_IN_LINE = /https?:\/\//;
const GITHUB_PATH = /https:\/\/github\.com\//;

function walk(dir, out = []) {
  if (!fs.existsSync(dir)) return out;
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    if (e.name === 'node_modules' || e.name === '.git') continue;
    const p = path.join(dir, e.name);
    if (e.isDirectory()) walk(p, out);
    else out.push(p);
  }
  return out;
}

/** GitHub 葉と、そこから import される共通依存、tools/github/dist が対象（根拠 bb-0kk2im）。src/github の .ts を起点に、相対 import（import/export ... from './x.ts'、副作用の import './x.ts'）を再帰的に辿る。相対でない指定子は辿らない。無い file は missing。 */
function githubStaticFiles(root) {
  const missing = [];
  const seen = new Set();
  const files = [];
  const queue = walk(path.join(root, 'src', 'github')).filter((f) => f.endsWith('.ts'));
  const re = /(?:import|export)\s+(?:type\s+)?(?:[^'"]*?\bfrom\s+)?['"](\.[^'"]+)['"]/g;
  while (queue.length > 0) {
    const f = path.resolve(queue.pop());
    if (seen.has(f)) continue;
    seen.add(f);
    const rel = path.relative(root, f).split(path.sep).join('/');
    if (!fs.existsSync(f)) {
      missing.push(rel);
      continue;
    }
    files.push(f);
    re.lastIndex = 0;
    for (const m of fs.readFileSync(f, 'utf8').matchAll(re)) queue.push(path.resolve(path.dirname(f), m[1]));
  }
  const dist = walk(path.join(root, 'tools', 'github', 'dist')).filter((f) => f.endsWith('.mjs'));
  return { files: [...files, ...dist], missing };
}

/** 許すのは ALLOWED[rel] の行が、その file にちょうど 1 回あるとき、その行だけ。 */
function urlHits(rel, text) {
  const lines = text.split(NL);
  const hits = [];
  const skip = new Set();
  for (const allowed of ALLOWED[rel] ?? []) {
    const count = lines.filter((l) => l === allowed).length;
    if (count === 1) skip.add(allowed);
    else hits.push(`例外の行が ${count} 回: ${allowed}`);
  }
  const rest = [];
  lines.forEach((line, i) => {
    if (skip.has(line)) return;
    rest.push({ i, line });
    if (HTTP_IN_LINE.test(line)) hits.push(`${i + 1}:${line}`);
  });
  const body = rest.map((x) => x.line).join(NL);
  if (GITHUB_PATH.test(body)) {
    for (const { i, line } of rest) {
      if (GITHUB_PATH.test(line) && !hits.some((h) => h.startsWith(`${i + 1}:`))) hits.push(`${i + 1}:${line}`);
    }
  }
  return hits;
}

test('T-11: 正しい existing.registration.app は同じ App の authorize だけ（合成。App を作らない）', async () => {
  const w = world();
  const existing = { registration: { app: { ...APP }, ignored: 'old-token-do-not-use' }, accessToken: 'old-token-do-not-use' };
  const step = await begin(w, existing);
  assert.equal(step.kind, 'interaction');
  assert.equal(step.post, undefined);
  const auth = new URL(step.url);
  assert.equal(`${auth.origin}${auth.pathname}`, `${WEB}/login/oauth/authorize`);
  assert.equal(auth.searchParams.get('client_id'), APP.clientId);
  assert.equal(auth.searchParams.get('state'), 'state-1');
  assert.equal(auth.searchParams.get('redirect_uri'), fx.CB);
  assert.equal(auth.searchParams.get('code_challenge_method'), 'S256');
  assert.ok(auth.searchParams.get('code_challenge'));
  assert.equal(step.context.phase, 'oauth');
  assert.equal(step.context.reauth, true);
  assert.deepEqual(step.context.app, APP);
  assert.equal(JSON.stringify(step).includes('old-token-do-not-use'), false);
  assert.equal(creates(w.calls).length, 0);
  assert.equal(w.calls.length, 0);
  assertHidden(step);
});

/** 一覧で対象を選び終えた所の context（#230）。 */
const OPERATIONS = { v: 2, phase: 'operations', owner: { type: 'Organization', id: 5, login: 'Synth-Org' } };

test('T-12a: existing 無しは初回の経路（一覧用の App の form から。conversion は出さない）', async () => {
  const w = world();
  const s1 = await begin(w);
  assert.equal(s1.kind, 'interaction');
  assert.equal(s1.context.phase, 'discovery-manifest');
  assert.equal(s1.context.reauth, undefined);
  const s2 = await resume(w, 'input', { values: { features: ['repo.create'] } }, OPERATIONS, 2);
  assert.equal(s2.kind, 'interaction');
  assert.equal(s2.context.phase, 'manifest');
  assert.equal(new URL(s2.url).pathname, '/web/organizations/Synth-Org/settings/apps/new');
  assert.equal(new URL(s2.url).searchParams.get('state'), 'state-2');
  assert.equal(typeof s2.post.fields.manifest, 'string');
  assert.equal(creates(w.calls).length, 0);
  assert.equal(w.calls.length, 0);
  assertHidden(s1);
  assertHidden(s2);
});

test('T-12b: existing の形が違うと invalid_input で止まり、App を作らない（合成）', async () => {
  const w = world();
  const broken = [
    null, 'x', [], {},
    { registration: null },
    { registration: {} },
    { registration: { app: null } },
    { registration: { app: { ...APP, clientSecret: '' } } },
    { registration: { app: { ...APP, slug: 'a/b' } } },
    { app: APP },
  ];
  for (const existing of broken) {
    const got = await begin(w, existing);
    assert.deepEqual(got, { kind: 'failed', reason: 'invalid_input' }, JSON.stringify(existing));
    assertHidden(got);
  }
  assert.equal(w.calls.length, 0);
});

test('T-12c: 再認可の code 交換の失敗（失効の合成）は exchange_failed。初回へ移らない', async () => {
  for (const reply of [{ status: 200, data: { error: 'incorrect_client_credentials', error_description: SECRET } }, { status: 404, data: { message: SECRET } }, undefined]) {
    const w = world(routes({ 'POST /web/login/oauth/access_token': reply }));
    const r1 = await begin(w, { registration: { app: APP } });
    const r2 = await resume(w, 'callback', { params: { code: 'oauth-code', state: 'state-1' } }, r1.context, 2);
    assert.deepEqual(r2, { kind: 'failed', reason: 'exchange_failed' });
    assertHidden(r2);
    assert.equal(creates(w.calls).length, 0);
    assert.equal(w.calls.some((c) => c.url.includes('/app-manifests/')), false);
  }
});

test('T-13: 再認可の completed は受けた registration.app を入れ、pem と webhook_secret を持たない（合成）', async () => {
  const w = world(routes({
    'POST /web/login/oauth/access_token': { status: 200, data: fx.token({ pem: PEM, webhook_secret: HOOK }) },
  }));
  const { r2 } = await toReauthConfirm(w);
  const done = await resume(w, 'input', { values: { target: 'synth-org', features: ['repo.create'] } }, r2.context, 3);
  assert.equal(done.kind, 'completed');
  assert.deepEqual(done.credentials.registration, { app: APP });
  assert.equal(JSON.stringify(done.credentials).includes(PEM), false);
  assert.equal(JSON.stringify(done.credentials).includes(HOOK), false);
  assert.equal(JSON.stringify(done.context ?? {}).includes(PEM), false);
  assert.equal(creates(w.calls).length, 0);
  assertHidden(done);
});

test('T-13: 初回の completed は registration.app を持ち、pem と webhook_secret を context と credentials に残さない（合成。流れの欄全体は見ない）', async () => {
  const w = world();
  const s2 = await resume(w, 'input', { values: { features: ['repo.create'] } }, OPERATIONS, 2);
  const s3 = await resume(w, 'callback', { params: { code: 'manifest-code_1', state: 'state-2' } }, s2.context, 3);
  assert.equal(s3.kind, 'interaction');
  assert.equal(JSON.stringify(s3.context).includes(PEM), false);
  assert.equal(JSON.stringify(s3.context).includes(HOOK), false);
  const s4 = await resume(w, 'callback', { params: { installation_id: '77', setup_action: 'install', state: 'state-3' } }, s3.context, 4);
  const s5 = await resume(w, 'callback', { params: { code: 'oauth-code', state: 'state-4' } }, s4.context, 5);
  const s6 = await resume(w, 'input', { values: { target: 'synth-org' } }, s5.context, 6);
  assert.equal(s6.kind, 'completed');
  assert.deepEqual(s6.credentials.registration, { app: APP });
  assert.equal(JSON.stringify(s6.credentials).includes(PEM), false);
  assert.equal(JSON.stringify(s6.credentials).includes(HOOK), false);
  for (const s of [s3, s4, s5, s6]) assertHidden(s);
});

test('4.2・6.4 T-14: 再認可でも state・PKCE・権限・owner・installation・対象・期限・秘密の非露出を維持する（合成）', async () => {
  const w = world();
  const { r1, r2 } = await toReauthConfirm(w);
  const auth = new URL(r1.url);
  assert.equal(auth.searchParams.get('state'), 'state-1');
  assert.equal(auth.searchParams.get('code_challenge_method'), 'S256');
  assert.equal(auth.searchParams.get('code_challenge') === r1.context.code_verifier, false);
  const exchange = w.calls.find((c) => c.url === `${WEB}/login/oauth/access_token`);
  const body = new URLSearchParams(exchange.init.body);
  assert.equal(body.get('code_verifier'), r1.context.code_verifier);
  assert.equal(body.get('client_secret'), SECRET);
  assert.equal(r1.url.includes(SECRET), false);
  assert.deepEqual(r2.context.candidates, ['release.create', 'repo.create']);
  assert.deepEqual(r2.screen.fields.map((f) => f.name), ['target', 'features']);

  assert.deepEqual(await resume(w, 'input', { values: { target: 'other', features: ['repo.create'] } }, r2.context, 3), { kind: 'failed', reason: 'invalid_target_selection' });
  assert.deepEqual(await resume(w, 'input', { values: { target: 'synth-org', features: ['nope'] } }, r2.context, 3), { kind: 'failed', reason: 'invalid_feature_selection' });
  const before = w.calls.length;
  assert.deepEqual(
    await resume(w, 'input', { values: { target: 'synth-org', features: ['repo.create'] } }, { ...r2.context, candidates: ['release.create'] }, 3),
    { kind: 'failed', reason: 'feature_not_permitted' },
  );
  assert.equal(w.calls.length, before);

  w.deps.now = () => r2.context.access_token_expires_at;
  assert.deepEqual(await resume(w, 'input', { values: { target: 'synth-org', features: ['repo.create'] } }, r2.context, 3), { kind: 'failed', reason: 'token_expired' });
  w.deps.now = () => fx.NOW;

  const other = world(routes({
    'GET /api/user/installations': { status: 200, data: { installations: [installation({ account: { login: 'someone-else', id: 9, type: 'User' } })] } },
  }));
  const o1 = await begin(other, { registration: { app: APP } });
  assert.deepEqual(await resume(other, 'callback', { params: { code: 'oauth-code' } }, o1.context, 2), { kind: 'failed', reason: 'verification_failed' });

  const none = world(routes({
    'GET /api/user/installations': { status: 200, data: { installations: [installation({ app_slug: 'another-app' })] } },
  }));
  const n1 = await begin(none, { registration: { app: APP } });
  const n2 = await resume(none, 'callback', { params: { code: 'oauth-code' } }, n1.context, 2);
  assert.equal(n2.kind, 'interaction');
  assert.equal(n2.url, `${WEB}/apps/${APP.slug}/installations/new?state=state-2`);
  assert.equal(creates(none.calls).length, 0);

  for (const s of [r1, r2, n2]) assertHidden(s);
});

test('T-15: registration の無い env で repoCreate と releaseCreate を合成の REST（stdin の資格情報と fetch の差し替え）で呼ぶ', async () => {
  const root = path.join(__dirname, '..');
  const usage = [
    'src/github/lib/github.ts',
    'src/github/command/repo/create.ts',
    'src/github/command/repo/index.ts',
    'src/github/command/release/create.ts',
    'src/github/command/release/index.ts',
  ];
  for (const rel of usage) {
    const text = fs.readFileSync(path.join(root, rel), 'utf8');
    assert.equal(/registration|existing|clientSecret|client_secret|AppFromManifest/.test(text), false, rel);
    assert.equal(/from\s+['"][^'"]*\/(app|manifest|register|registration)\.ts['"]/.test(text), false, rel);
  }
  // #52 の REST 方式（docs/specs/github-credential-use.md 5 章）: 葉は gh を起動せず、stdin の 1 行の JSON {credentialRef, credentials} と fetch を使う。
  // 試験の差し替えは第 3 引数 deps（fetch・readStdin・now）だけ。stdin の credentials と env に registration・client_secret を入れない事が、registration の無い credentials の条件。
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'sb196-t15-'));
  try {
    const now = Date.parse('2026-01-01T00:00:00Z');
    const credentials = {
      kind: 'github-app-user-token',
      accessToken: ACCESS,
      refreshToken: REFRESH,
      accessTokenExpiresAt: new Date(now + 3600 * 1000).toISOString(),
      installationId: 1,
      account: { id: 1, login: 'Synth-Org', type: 'Organization' },
      repositorySelection: 'all',
      repositories: [],
      features: ['repo.create', 'release.create'],
    };
    const stdin = JSON.stringify({ credentialRef: 'github', credentials }) + '\n';
    const env = { PATH: path.dirname(process.execPath) };
    const replies = [
      { visibility: 'private', html_url: 'https://release.example.invalid/repo-from-api' },
      { id: 1, html_url: 'https://release.example.invalid/from-api' },
    ];
    const lines = [];
    const deps = {
      now: () => now,
      readStdin: async () => stdin,
      fetch: async (url, init) => {
        lines.push({ method: init.method, url: String(url), headers: init.headers, body: init.body === undefined ? null : JSON.parse(init.body), env });
        return { status: 201, text: async () => JSON.stringify(replies[lines.length - 1]) };
      },
    };
    const ctx = {
      env,
      cwd: dir,
      stderr: { write() {} },
      redact: (s) => String(s),
      addSecret() {},
    };
    const repo = await repoCreate({ repo: 'Synth-Org/demo', visibility: 'private' }, ctx, deps);
    assert.equal(repo.exitCode, 0);
    assert.equal(repo.result.ok, true);
    assert.equal(repo.result.repo, 'Synth-Org/demo');
    assert.equal(repo.result.visibility, 'private');
    const rel = await releaseCreate({ repo: 'Synth-Org/demo', tag: 'v1.0.0' }, ctx, deps);
    assert.equal(rel.exitCode, 0);
    assert.equal(rel.result.ok, true);
    assert.equal(rel.result.repo, 'Synth-Org/demo');
    assert.equal(rel.result.tag, 'v1.0.0');
    // 旧の gh の argv（repo create <repo> --private / release create <tag> --repo --title --notes=）に当たる REST の request。
    assert.equal(lines.length, 2);
    assert.deepEqual([lines[0].method, lines[0].url, lines[0].body], ['POST', 'https://api.github.com/orgs/Synth-Org/repos', { name: 'demo', visibility: 'private' }]);
    assert.deepEqual(
      [lines[1].method, lines[1].url, lines[1].body],
      ['POST', 'https://api.github.com/repos/Synth-Org/demo/releases', { tag_name: 'v1.0.0', name: 'v1.0.0', body: '', draft: false, prerelease: false }],
    );
    for (const row of lines) assert.equal(row.headers.Authorization, `Bearer ${ACCESS}`);
    const banned = ['registration', 'client_secret', 'clientSecret'];
    for (const row of lines) {
      const blob = JSON.stringify({ request: row, stdin });
      for (const mark of banned) assert.equal(blob.includes(mark), false, mark);
    }
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('静的: GitHub 葉と、そこから import される共通依存、tools/github/dist が対象（根拠 bb-0kk2im）。GITHUB_ENDPOINTS と MANIFEST_HOME の完全一致 6 行と、#52 の REST の葉 github.ts の完全一致 2 行・dist の各 2 行（bb-g0hjed。file ごと各 1 回）だけを URL の例外にし、dist の値は source と行単位で一致、それ以外の URL リテラルは禁止', () => {
  const srcOk = ['// a', ENDPOINTS_LINE, MANIFEST_HOME_LINE, '// b'];
  const distOk = ['// a', ENDPOINTS_DIST_LINE, MANIFEST_HOME_DIST_LINE, ...REST_DIST_LINES, '// b'];
  const restOk = ['// a', ...REST_SRC_LINES, '// b'];
  assert.deepEqual(urlHits(REST_REL, restOk.join(NL)), []);
  const flagged = (rel, lines, line) => urlHits(rel, lines.join(NL)).some((h) => h.endsWith(`:${line}`));
  assert.deepEqual(urlHits(MANIFEST_HOME_REL, srcOk.join(NL)), []);
  for (const rel of DIST_RELS) assert.deepEqual(urlHits(rel, distOk.join(NL)), []);
  // 許された行でも別 file では検出される。
  for (const line of [ENDPOINTS_LINE, MANIFEST_HOME_LINE, ENDPOINTS_DIST_LINE, MANIFEST_HOME_DIST_LINE, ...REST_SRC_LINES, ...REST_DIST_LINES]) {
    assert.ok(flagged('src/github/lib/registration.ts', [line], line), line);
    assert.ok(flagged('tools/gitea/dist/cli.mjs', [line], line), line);
  }
  // source の行は dist で、dist の行は source で検出される。
  for (const rel of DIST_RELS) {
    for (const line of [ENDPOINTS_LINE, MANIFEST_HOME_LINE]) assert.ok(flagged(rel, [...distOk, line], line), `${rel} ${line}`);
  }
  for (const line of [ENDPOINTS_DIST_LINE, MANIFEST_HOME_DIST_LINE]) assert.ok(flagged(MANIFEST_HOME_REL, [...srcOk, line], line), line);
  // REST の行は register.ts では、register.ts の行は github.ts では検出される。REST の source の行は dist で、dist の行は source で検出される。
  for (const line of REST_SRC_LINES) assert.ok(flagged(MANIFEST_HOME_REL, [...srcOk, line], line), line);
  for (const line of [ENDPOINTS_LINE, MANIFEST_HOME_LINE, ...REST_DIST_LINES]) assert.ok(flagged(REST_REL, [...restOk, line], line), line);
  for (const rel of DIST_RELS) {
    for (const line of REST_SRC_LINES.filter((l) => !REST_DIST_LINES.includes(l))) assert.ok(flagged(rel, [...distOk, line], line), `${rel} ${line}`);
  }
  // 形の違う行（別 host、path の追加、字下げ、行末への追記）は検出される。
  for (const [rel, ok] of [[MANIFEST_HOME_REL, srcOk], [REST_REL, restOk], [DIST_RELS[0], distOk], [DIST_RELS[1], distOk]]) {
    for (const base of ALLOWED[rel]) {
      const variants = [
        // REST の行は host を定数で持つので、scheme の違いと、直書きの host への置き換えで形を変える。
        base.includes('https://github.com') ? base.replace('https://github.com', 'https://github.example.invalid') : base.replace('https://', 'http://'),
        base.includes('https://github.com') ? base.replace('https://github.com', 'https://github.com/extra') : base.replace(/https:\/\/\$\{[A-Z_]+\}/, 'https://github.example.invalid'),
        `  ${base}`,
        `${base} // x`,
      ];
      for (const v of variants) {
        assert.notEqual(v, base);
        assert.ok(flagged(rel, [...ok, v], v), `${rel} ${v}`);
      }
      // 同じ行が 2 回あれば、回数と行の両方で検出される。
      const twice = urlHits(rel, [...ok, base].join(NL));
      assert.ok(twice.includes(`例外の行が 2 回: ${base}`), `${rel} ${base}`);
      assert.ok(twice.some((h) => h.endsWith(`:${base}`)), `${rel} ${base}`);
      // 例外の行が無い file も検出される。
      assert.ok(urlHits(rel, ok.filter((l) => l !== base).join(NL)).includes(`例外の行が 0 回: ${base}`), `${rel} ${base}`);
    }
  }
  // 引用符の直前でなくても、コメント中と文字列の途中の URL は検出される。github.com の path も残りの本文で検出される。
  for (const line of [
    '// see https://github.com/agent-hand/superbash',
    'const note = "prefix https://example.invalid/path suffix";',
    "const note = 'prefix http://example.invalid/path suffix';",
  ]) {
    assert.ok(flagged(MANIFEST_HOME_REL, [...srcOk, line], line), line);
    assert.ok(GITHUB_PATH.test(line) === line.includes('https://github.com/'), line);
  }

  // 生成物（dist）の値が source と同じであることを、実 file の定義行どうしで照合する。
  const pkg = path.join(__dirname, '..');
  const srcText = fs.readFileSync(path.join(pkg, MANIFEST_HOME_REL), 'utf8');
  for (const name of ['GITHUB_ENDPOINTS', 'MANIFEST_HOME']) {
    const src = urlsOf(declLine(srcText, new RegExp(`^export const ${name}\\b`), `${MANIFEST_HOME_REL} ${name}`));
    assert.ok(src.length > 0, name);
    for (const rel of DIST_RELS) {
      const dist = urlsOf(declLine(fs.readFileSync(path.join(pkg, rel), 'utf8'), new RegExp(`^var ${name}\\b`), `${rel} ${name}`));
      assert.deepEqual(dist, src, `${rel} ${name}`);
    }
  }

  const root = path.join(__dirname, '..');
  const { files, missing } = githubStaticFiles(root);
  assert.ok(files.some((f) => f.endsWith(MANIFEST_HOME_REL.split('/').join(path.sep))));
  const rels = files.map((f) => path.relative(root, f).split(path.sep).join('/'));
  assert.ok(rels.includes('src/github/lib/register.ts'));
  assert.ok(rels.includes('src/github/lib/registration.ts'));
  assert.ok(rels.some((r) => r.startsWith('src/lib/')));
  assert.ok(rels.includes('tools/github/dist/cli.mjs'));
  assert.ok(rels.includes('tools/github/dist/main.mjs'));
  assert.deepEqual(rels.filter((r) => r.startsWith('tools/') && !r.startsWith('tools/github/dist/')), []);
  const bad = missing.map((rel) => `import 先が無い: ${rel}`);
  for (const f of files) {
    const rel = path.relative(root, f).split(path.sep).join('/');
    for (const hit of urlHits(rel, fs.readFileSync(f, 'utf8'))) bad.push(`${rel} ${hit}`);
  }
  assert.deepEqual(bad, []);
});

/** 旧 helper github-register.js の Flow.call（310〜327 行）と同じ捕捉。元の write へ渡しつつ記録し、finally で必ず戻す。streams は自己確認用の差し替え（既定は process）。 */
async function captureStd(fn, streams = process) {
  const captured = [];
  const out = streams.stdout.write;
  const err = streams.stderr.write;
  streams.stdout.write = function (chunk, ...rest) {
    captured.push(String(chunk));
    return out.call(streams.stdout, chunk, ...rest);
  };
  streams.stderr.write = function (chunk, ...rest) {
    captured.push(String(chunk));
    return err.call(streams.stderr, chunk, ...rest);
  };
  let value;
  try {
    value = await fn();
  } finally {
    streams.stdout.write = out;
    streams.stderr.write = err;
  }
  return { value, captured };
}

// 根拠: 旧 helper github-register.js の Flow.call（310〜327 行）・assertNoLeak（445〜459 行）の再認可の失敗版。指示 bb-j2s9q5 の追加（失敗時の stdout・stderr 非露出）。
test('4章 秘密［旧 S01］: 再認可の失敗（T-12b・T-12c と同じ入力）の間に process の stdout・stderr へ秘密・code・code_verifier を書かない（合成）', async () => {
  // 捕捉の自己確認: 差し替えた stream への書き込みを記録し、元の write へ渡し、例外でも戻す（process は使わない）。
  const fakeOut = [];
  const fakeErr = [];
  const fake = {
    stdout: { write(c) { fakeOut.push(String(c)); return true; } },
    stderr: { write(c) { fakeErr.push(String(c)); return true; } },
  };
  const fakeOutWrite = fake.stdout.write;
  const fakeErrWrite = fake.stderr.write;
  const probe = await captureStd(async () => {
    fake.stdout.write('probe-out');
    fake.stderr.write('probe-err');
    return 'probe-value';
  }, fake);
  assert.equal(probe.value, 'probe-value');
  assert.equal(probe.captured.join(''), 'probe-outprobe-err');
  assert.deepEqual(fakeOut, ['probe-out']);
  assert.deepEqual(fakeErr, ['probe-err']);
  assert.equal(fake.stdout.write, fakeOutWrite);
  assert.equal(fake.stderr.write, fakeErrWrite);
  await assert.rejects(captureStd(async () => { throw new Error('probe-throw'); }, fake), /probe-throw/);
  assert.equal(fake.stdout.write, fakeOutWrite);
  assert.equal(fake.stderr.write, fakeErrWrite);

  const realOut = process.stdout.write;
  const realErr = process.stderr.write;
  const named = [['client_secret', SECRET], ['access_token', ACCESS], ['refresh_token', REFRESH], ['oauth_code', OAUTH_CODE], ['manifest_code', MANIFEST_CODE], ['pem', PEM], ['webhook_secret', HOOK]];
  const inCapture = () => {
    // 実行の間、process の write が捕捉の関数に差し替わっている。
    assert.notEqual(process.stdout.write, realOut);
    assert.notEqual(process.stderr.write, realErr);
  };
  const check = (captured, label, verifier) => {
    const text = captured.join('');
    const marks = verifier === undefined ? named : [...named, ['code_verifier', verifier]];
    for (const [name, mark] of marks) assert.equal(text.includes(mark), false, `${label}: stdout・stderr に ${name}`);
  };

  // T-12b と同じ入力（existing の形が違う。193 行の broken の全ての形）。
  const broken = [
    null, 'x', [], {},
    { registration: null },
    { registration: {} },
    { registration: { app: null } },
    { registration: { app: { ...APP, clientSecret: '' } } },
    { registration: { app: { ...APP, slug: 'a/b' } } },
    { app: APP },
  ];
  for (const existing of broken) {
    const w = world();
    const { value, captured } = await captureStd(async () => {
      inCapture();
      return begin(w, existing);
    });
    assert.deepEqual(value, { kind: 'failed', reason: 'invalid_input' }, JSON.stringify(existing));
    assert.equal(w.calls.length, 0);
    check(captured, `T-12b ${JSON.stringify(existing)}`);
  }
  assert.equal(process.stdout.write, realOut);
  assert.equal(process.stderr.write, realErr);

  // T-12c と同じ入力（再認可の code 交換の失敗の 3 つの応答）。token の交換の呼び出しが在るので code_verifier も見る。
  const replies = [{ status: 200, data: { error: 'incorrect_client_credentials', error_description: SECRET } }, { status: 404, data: { message: SECRET } }, undefined];
  for (const [n, reply] of replies.entries()) {
    const w = world(routes({ 'POST /web/login/oauth/access_token': reply }));
    const { value, captured } = await captureStd(async () => {
      inCapture();
      const r1 = await begin(w, { registration: { app: APP } });
      assert.equal(r1.kind, 'interaction');
      const r2 = await resume(w, 'callback', { params: { code: 'oauth-code', state: 'state-1' } }, r1.context, 2);
      return { r1, r2 };
    });
    assert.deepEqual(value.r2, { kind: 'failed', reason: 'exchange_failed' }, `T-12c ${n + 1}`);
    const exchange = w.calls.find((c) => c.url === `${WEB}/login/oauth/access_token`);
    assert.ok(exchange, `T-12c ${n + 1}: token の交換の呼び出し`);
    const verifier = new URLSearchParams(exchange.init.body).get('code_verifier');
    assert.ok(verifier, `T-12c ${n + 1}: code_verifier`);
    assert.equal(verifier, value.r1.context.code_verifier);
    check(captured, `T-12c ${n + 1}`, verifier);
  }
  assert.equal(process.stdout.write, realOut);
  assert.equal(process.stderr.write, realErr);
});
