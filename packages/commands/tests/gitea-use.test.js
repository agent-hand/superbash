'use strict';
// Issue #110: gitea repo create・gitea release create が、Server から stdin で渡された登録済み資格情報を使う事の独立試験。
// 仕様: docs/specs/gitea-credential-use.md（#107 第 3 版）5.1〜5.3 の GU-01〜GU-17。
// #107 第 5 版（固定 24ec2b6 の 10.4・10.5・10.10）: 直接起動も stdin の資格情報だけを使う。GU-07 を書き換え、GU-28・GU-29・GU-30 を足した。
// 登録の処理は起こさない。合成の Gitea（127.0.0.1）・合成の git・合成の値だけを使う。
// GU-20〜GU-25（Server を通す条件）は #96 の受渡しが要るので、この file には無い。

const assert = require('node:assert/strict');
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');

const { EXIT } = require('../src/lib/errors.ts');
const { rmTmp } = require('./helpers/env');
const H = require('./helpers/publish');

// 合成の値（実在しない）。A: 登録済みの access token、R: refresh token、HOST: host の認証の罠。
const A = 'synthetic-access-AAAAAAAAAAAAAAAA0110';
const R = 'synthetic-refresh-RRRRRRRRRRRRRRRR0110';
const HOST = 'synthetic-hosttrap-HHHHHHHHHHHHHHHH0110';
const SECRETS = [A, R, HOST];
const USER = H.FAKE.giteaUser;
const ALL_SCOPES = ['write:organization', 'write:repository', 'write:user'];
// 既存の code の名前（src/lib/credentials.ts と Server の code）と、取り下げた名前。scope の不足の文に出てはいけない。
const CODE_NAMES = ['scope_unbound', 'scope_invalid', 'target_not_allowed', 'invalid_input', 'expired', 'not_registered', 'handler_failed', 'store_failed', 'invalid_step', 'scope_insufficient'];

const REPO = ['gitea', 'repo', 'create'];
const REL = ['gitea', 'release', 'create'];
// Server が葉を起こす時の env（project の scope）。
const SERVER_ENV = { SUPERBASH_PROJECT_STATE: 'valid', SUPERBASH_PROJECT: 'proj-a' };
// 合成の道具（PATH の先頭の stub。起きれば record に残る）。第 5 版の GU-28: どれも 1 回も起きない。
const TRAP_TOOLS = ['git', 'gh', 'tea', 'curl'];

const after = (sec) => new Date(Date.now() + sec * 1000).toISOString();
const line = (credentials, credentialRef = 'gitea') => JSON.stringify({ credentialRef, credentials }) + '\n';
const without = (o, key) => Object.fromEntries(Object.entries(o).filter(([k]) => k !== key));

/** dir の下の全ての file の相対 path（並べ替え済み）。 */
function listFiles(dir, base = dir, out = []) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) listFiles(p, base, out);
    else out.push(path.relative(base, p));
  }
  return out.sort();
}

/**
 * 作業 dir（HOME はその下）、合成の git（起動を record に書き、credential fill に HOST を返す）、合成の Gitea。
 * env には host の認証の罠（GITEA_TOKEN など）を置く。
 */
async function useSetup(t, serverOpts = {}) {
  const work = H.makeTmp('gitea-use-test-');
  t.after(() => rmTmp(work));
  const bin = H.makeFakeBin(path.join(work, 'bin'), TRAP_TOOLS);
  const { home } = H.makeFakeHome(work);
  const record = path.join(work, 'record');
  fs.mkdirSync(record);
  const server = await H.startFakeGitea({ token: A, ...serverOpts });
  t.after(() => server.close());
  const env = H.baseEnv({
    home,
    bin,
    work,
    extra: {
      FAKE_RECORD: record,
      FAKE_STDOUT: `username=trap\npassword=${HOST}`,
      FAKE_CRED_VALUE: HOST,
      // credential helper が起きたら cred.log に残る（assertClean が無い事を見る）
      FAKE_CRED_RECORD: path.join(work, 'cred.log'),
      GITEA_TOKEN: HOST,
      GITEA_ACCESS_TOKEN: HOST,
      GIT_PASSWORD: HOST,
    },
  });
  /** 合成の資格情報 C0（仕様 5.1）。over で一部を変える。 */
  const c0 = (over = {}) => ({
    version: 1,
    url: server.url,
    access_token: A,
    refresh_token: R,
    expires_at: after(3600),
    scopes: ALL_SCOPES,
    scopes_verified: true,
    login: USER,
    ...over,
  });
  /** 葉を Server 起動の env で起こす。input は stdin（undefined なら閉じた stdin）。 */
  const run = (cmd, args, { input, url = server.url, state = SERVER_ENV, more = {} } = {}) =>
    H.runPublish([...cmd, '--url', url, ...args], { env: { ...env, ...state, ...more }, cwd: work, input });
  const gitCalls = () => H.readRecords(record).filter((x) => x.name === 'git');
  return { work, home, record, env, server, c0, run, gitCalls };
}

/** 非露出と fallback 無し: 出力・結果・作業 dir と HOME の下の file に A・R・HOST が無い。合成の git は起きない。HOST は Gitea に届かない。 */
function assertClean(ctx, r, label, servers = [ctx.server]) {
  for (const s of SECRETS) {
    assert.ok(!r.stdout.includes(s), `${label}: stdout に ${s}`);
    assert.ok(!r.stderr.includes(s), `${label}: stderr に ${s}`);
    assert.ok(!JSON.stringify(r.json).includes(s), `${label}: 結果に ${s}`);
  }
  for (const f of listFiles(ctx.work)) {
    const text = fs.readFileSync(path.join(ctx.work, f), 'latin1');
    for (const s of SECRETS) assert.ok(!text.includes(s), `${label}: file ${f} に ${s}`);
  }
  assert.equal(ctx.gitCalls().length, 0, `${label}: 合成の git が起きた`);
  assert.deepEqual(H.readRecords(ctx.record).map((x) => x.name), [], `${label}: 合成の道具（git・gh・tea・curl）が起きた`);
  assert.ok(!fs.existsSync(path.join(ctx.work, 'cred.log')), `${label}: credential helper が起きた`);
  for (const srv of servers) {
    for (const q of srv.requests) {
      // H は Authorization だけでなく、URL・他の header・body のどこにも無い
      const whole = [q.method, q.url, JSON.stringify(q.headers), q.body.toString('latin1')].join('\n');
      assert.ok(!whole.includes(HOST), `${label}: host の token が Gitea に届いた（${q.method} ${q.url}）`);
      assert.ok(!q.url.startsWith('/login/oauth/'), `${label}: OAuth の endpoint への要求: ${q.url}`);
    }
  }
}

/** 失敗の結果: 終了 code、ok が偽、error の文（code の名前を含む）、stderr にも同じ code。 */
function assertRejected(r, label, { exit = EXIT.ENV, code } = {}) {
  assert.notEqual(r.status, 0, `${label}: 成功にしない`);
  assert.equal(r.status, exit, `${label}: 終了 code: ${r.stderr}`);
  assert.ok(r.json, `${label}: 結果が JSON でない: ${r.stdout}`);
  assert.equal(r.json.ok, false, `${label}: ok が偽`);
  assert.equal(typeof r.json.error, 'string', `${label}: error の文`);
  if (code) {
    // code の名前は全角の括弧で入る（仕様 4.7。現行の `（<code>）` と同じ形）
    assert.ok(r.json.error.includes(`（${code}）`), `${label}: error に （${code}）: ${r.json.error}`);
    assert.ok(r.stderr.includes(`（${code}）`), `${label}: stderr に （${code}）: ${r.stderr}`);
  }
  // 終了 code 4 は数値でも固定する（EXIT.ENV が製品の側で変わっても気付けるように）
  if (exit === EXIT.ENV) assert.equal(r.status, 4, `${label}: 終了 code は 4`);
}

/** GU-03 と同じ条件（asset 付きの release create）の引数と asset の file。 */
const ASSET_ARGS = ['--assets', 'a.bin', '--', 'example-org/repo', 'v1'];
const putAsset = (ctx) => fs.writeFileSync(path.join(ctx.work, 'a.bin'), 'AAA-asset-content');

/** GU-03 と同じ成功: n 件目からの要求が release の POST と asset の POST の 2 回で、両方の header が token A。 */
function assertReleaseWithAsset(ctx, r, n, label) {
  assert.equal(r.status, 0, `${label}: ${r.stderr}`);
  assert.equal(r.json.ok, true, label);
  assert.deepEqual(r.json.uploaded, [path.join(ctx.work, 'a.bin')], label);
  const got = ctx.server.requests.slice(n);
  assert.equal(got.length, 2, `${label}: 要求の数`);
  assert.deepEqual([got[0].method, got[0].url], ['POST', '/api/v1/repos/example-org/repo/releases'], label);
  assert.equal(got[1].method, 'POST', label);
  assert.match(got[1].url, /^\/api\/v1\/repos\/example-org\/repo\/releases\/\d+\/assets\?name=a\.bin$/, label);
  assert.ok(got[1].body.toString().includes('AAA-asset-content'), `${label}: asset の中身`);
  for (const q of got) assert.equal(q.headers.authorization, `token ${A}`, label);
}

// ---- 5.2 成功と既存の動作の維持 ----

test('GU-01・GU-06: stdin の資格情報で本人の repo を作る（GET /user と POST /user/repos。header は token A。git は起きない）', async (t) => {
  const ctx = await useSetup(t);
  const r = await ctx.run(REPO, ['--visibility', 'public', '--description', 'desc', `${USER}/mine`], { input: line(ctx.c0()) });
  assert.equal(r.status, 0, r.stderr);
  assert.deepEqual(r.json, { ok: true, repo: `${USER}/mine`, visibility: 'public', url: `${ctx.server.url}/${USER}/mine` });
  assert.equal(ctx.server.requests.length, 2);
  const [who, req] = ctx.server.requests;
  assert.deepEqual([who.method, who.url], ['GET', '/api/v1/user']);
  assert.deepEqual([req.method, req.url], ['POST', '/api/v1/user/repos']);
  for (const q of ctx.server.requests) assert.equal(q.headers.authorization, `token ${A}`);
  assert.deepEqual(JSON.parse(req.body.toString()), { name: 'mine', private: false, description: 'desc' });
  assertClean(ctx, r, 'GU-01');
});

test('GU-02・GU-06: owner が本人でなければ organization の repo を作る', async (t) => {
  const ctx = await useSetup(t);
  const r = await ctx.run(REPO, ['example-org/theirs'], { input: line(ctx.c0()) });
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.json.ok, true);
  assert.deepEqual(ctx.server.requests.map((q) => [q.method, q.url]), [['GET', '/api/v1/user'], ['POST', '/api/v1/orgs/example-org/repos']]);
  for (const q of ctx.server.requests) assert.equal(q.headers.authorization, `token ${A}`);
  assert.equal(JSON.parse(ctx.server.requests[1].body.toString()).private, true, '既定は private');
  assertClean(ctx, r, 'GU-02');
});

test('GU-03・GU-06: scopes が write:repository だけの資格情報で release を作り asset を添付する', async (t) => {
  const ctx = await useSetup(t);
  fs.writeFileSync(path.join(ctx.work, 'a.bin'), 'AAA-asset-content');
  const r = await ctx.run(REL, ['--title', 'Rel', '--assets', 'a.bin', '--', 'example-org/repo', 'v1.0.0'], { input: line(ctx.c0({ scopes: ['write:repository'] })) });
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.json.ok, true);
  assert.equal(r.json.url, `${ctx.server.url}/example-org/repo/releases/tag/v1.0.0`);
  assert.deepEqual(r.json.uploaded, [path.join(ctx.work, 'a.bin')]);
  assert.deepEqual(Object.keys(r.json).sort(), ['assets', 'draft', 'ok', 'prerelease', 'repo', 'tag', 'uploaded', 'url']);
  // 結果の形と値は現行（publish.test.js の release create の成功）と同じ
  assert.equal(r.json.repo, 'example-org/repo');
  assert.equal(r.json.tag, 'v1.0.0');
  assert.equal(r.json.draft, false);
  assert.equal(r.json.prerelease, false);
  assert.deepEqual(r.json.assets, [path.join(ctx.work, 'a.bin')]);
  const [rel, a] = ctx.server.requests;
  assert.equal(ctx.server.requests.length, 2);
  assert.deepEqual([rel.method, rel.url], ['POST', '/api/v1/repos/example-org/repo/releases']);
  assert.equal(a.url, '/api/v1/repos/example-org/repo/releases/100/assets?name=a.bin');
  assert.match(a.headers['content-type'], /^multipart\/form-data; boundary=/);
  assert.ok(a.body.toString().includes('AAA-asset-content'));
  for (const q of ctx.server.requests) assert.equal(q.headers.authorization, `token ${A}`);
  assertClean(ctx, r, 'GU-03');
});

test('GU-04: --url の表記違い（末尾の /、scheme の大文字、host の大文字）でも、正規化の後の照合で成功する', async (t) => {
  const ctx = await useSetup(t);
  const { port } = ctx.server;
  const cases = [
    ['末尾の /', `${ctx.server.url}/`, ctx.server.url],
    ['末尾の ///', `${ctx.server.url}///`, ctx.server.url],
    ['scheme の大文字', `HTTP://127.0.0.1:${port}`, ctx.server.url],
  ];
  // host の大文字は、名前の host（localhost）でだけ作れる。この環境で localhost が 127.0.0.1 の合成の server に届く時だけ足す。
  const reach = await fetch(`http://localhost:${port}/api/v1/user`, { signal: AbortSignal.timeout(5000) }).then(() => true, () => false);
  ctx.server.requests.length = 0;
  if (reach) cases.push(['host の大文字と末尾の /', `http://LOCALHOST:${port}/`, `http://localhost:${port}`]);
  else t.diagnostic('localhost が合成の server に届かないので、host の大文字の条件は走らせていない');
  for (const [label, url, registered] of cases) {
    const n = ctx.server.requests.length;
    putAsset(ctx);
    const r = await ctx.run(REL, ASSET_ARGS, { url, input: line(ctx.c0({ url: registered, scopes: ['write:repository'] })) });
    assertReleaseWithAsset(ctx, r, n, label);
    assertClean(ctx, r, `GU-04 ${label}`);
  }
  assert.ok(reach, 'host の大文字の条件を走らせられなかった（localhost が届かない）');
});

test('GU-05: expires_at が無い・scopes_verified が false・refresh_token が無い・知らない key がある資格情報でも成功する', async (t) => {
  const ctx = await useSetup(t);
  const base = ctx.c0({ scopes: ['write:repository'] });
  const cases = [
    ['expires_at 無し', without(base, 'expires_at')],
    ['scopes_verified が false', { ...base, scopes_verified: false }],
    ['refresh_token と expires_at 無し', without(without(base, 'refresh_token'), 'expires_at')],
    ['知らない key', { ...base, future_field: 'x' }],
  ];
  for (const [label, cred] of cases) {
    const n = ctx.server.requests.length;
    putAsset(ctx);
    const r = await ctx.run(REL, ASSET_ARGS, { input: line(cred) });
    assertReleaseWithAsset(ctx, r, n, label);
    assertClean(ctx, r, `GU-05 ${label}`);
  }
});

test('GU-07: SUPERBASH_PROJECT_STATE の無い env（直接起動）も stdin の資格情報だけを使う。stdin が無ければ invalid_input（終了 code 4）で要求は 0。git・helper は起きない', async (t) => {
  // #107 第 5 版 10.4・10.5。第 4 版までの期待（git credential fill の token を使い、stdin を読まない）は逆になった。
  const ctx = await useSetup(t);
  const DIRECT = {}; // Server の印（SUPERBASH_PROJECT_STATE・SUPERBASH_PROJECT）を置かない
  assert.ok(!('SUPERBASH_PROJECT_STATE' in ctx.env) && !('SUPERBASH_PROJECT' in ctx.env), '直接起動の env');

  // GU-01 と同じ条件: 結果の形は Server 起動と同じ。
  const r = await ctx.run(REPO, [`${USER}/mine`], { state: DIRECT, input: line(ctx.c0()) });
  assert.equal(r.status, 0, r.stderr);
  assert.deepEqual(r.json, { ok: true, repo: `${USER}/mine`, visibility: 'private', url: `${ctx.server.url}/${USER}/mine` });
  assert.deepEqual(ctx.server.requests.map((q) => [q.method, q.url]), [['GET', '/api/v1/user'], ['POST', '/api/v1/user/repos']]);
  for (const q of ctx.server.requests) assert.equal(q.headers.authorization, `token ${A}`);
  assertClean(ctx, r, 'GU-07 repo create');

  // GU-03 と同じ条件。
  const n3 = ctx.server.requests.length;
  putAsset(ctx);
  const rel = await ctx.run(REL, ASSET_ARGS, { state: DIRECT, input: line(ctx.c0({ scopes: ['write:repository'] })) });
  assertReleaseWithAsset(ctx, rel, n3, 'GU-07 release create');
  assertClean(ctx, rel, 'GU-07 release create');

  // stdin を渡さない（閉じた stdin・空）: helper が H を返せる状態でも、そこへ進まない。
  const n = ctx.server.requests.length;
  const before = listFiles(ctx.work);
  for (const [label, input] of [['stdin が閉じている', undefined], ['stdin が空', '']]) {
    for (const [cmd, args] of [[REPO, [`${USER}/x`]], [REL, ['example-org/repo', 'v1']]]) {
      const name = `GU-07 ${label}（${cmd.slice(1).join(' ')}）`;
      const x = await ctx.run(cmd, args, { state: DIRECT, input });
      assertRejected(x, name, { code: 'invalid_input' });
      assert.equal(ctx.server.requests.length, n, `${name}: Gitea への要求は 0`);
      assertClean(ctx, x, name);
      assert.deepEqual(listFiles(ctx.work), before, `${name}: 新しい file が無い`);
    }
  }

  // 対象の不一致: 直接起動でも stdin を読み、credentials.url が --url と違えば target_not_allowed。要求は増えない。
  for (const [cmd, args] of [[REPO, [`${USER}/x`]], [REL, ['example-org/repo', 'v1']]]) {
    const name = `GU-07 対象の不一致（${cmd.slice(1).join(' ')}）`;
    const x = await ctx.run(cmd, args, { state: DIRECT, input: line(ctx.c0({ url: `${ctx.server.url}/other` })) });
    assertRejected(x, name, { code: 'target_not_allowed' });
    assert.equal(ctx.server.requests.length, n, `${name}: Gitea への要求は 0`);
    assertClean(ctx, x, name);
  }
});

test('GU-08: stdin の資格情報でも、url 無しの応答は null・redirect は追わない・asset の失敗は作成済みの release を返す', async (t) => {
  const noUrl = await useSetup(t, { handler: (req) => (req.method === 'POST' ? { status: 201, body: { name: 'x' } } : null) });
  const n = await noUrl.run(REPO, [`${USER}/x`], { input: line(noUrl.c0()) });
  assert.equal(n.status, 0, n.stderr);
  assert.equal(n.json.ok, true);
  assert.equal(n.json.url, null);
  assertClean(noUrl, n, 'GU-08 url 無し');

  const other = await H.startFakeGitea({ token: A });
  t.after(() => other.close());
  const redir = await useSetup(t, { handler: () => ({ status: 307, body: {}, headers: { Location: `${other.url}/api/v1/user` } }) });
  const d = await redir.run(REPO, [`${USER}/x`], { input: line(redir.c0()) });
  assertRejected(d, 'GU-08 redirect', { exit: 1 });
  assert.match(d.json.error, /HTTP 307/);
  assert.equal(other.requests.length, 0, 'redirect の先へ要求が行かない');
  assert.equal(redir.server.requests.length, 1);
  assertClean(redir, d, 'GU-08 redirect', [redir.server, other]);

  const fail = await useSetup(t, { handler: (req) => (req.url.includes('name=bad.bin') ? { status: 500, body: { message: `boom ${A}` } } : null) });
  fs.writeFileSync(path.join(fail.work, 'ok.bin'), '1');
  fs.writeFileSync(path.join(fail.work, 'bad.bin'), '2');
  const f = await fail.run(REL, ['--assets', 'ok.bin,bad.bin', 'example-org/repo', 'v1'], { input: line(fail.c0()) });
  assertRejected(f, 'GU-08 asset', { exit: 1 });
  assert.ok(f.json.url.endsWith('/releases/tag/v1'));
  assert.deepEqual(f.json.uploaded, [path.join(fail.work, 'ok.bin')]);
  assert.equal(f.json.failedAsset, path.join(fail.work, 'bad.bin'));
  assertClean(fail, f, 'GU-08 asset');
});

test('GU-09: SUPERBASH_PROJECT_STATE の値（missing・invalid）で scope を判定しない。SUPERBASH_PROJECT が無くても stdin の資格情報で成功する', async (t) => {
  const ctx = await useSetup(t);
  for (const value of ['missing', 'invalid']) {
    const n = ctx.server.requests.length;
    putAsset(ctx);
    const r = await ctx.run(REL, ASSET_ARGS, { state: { SUPERBASH_PROJECT_STATE: value }, input: line(ctx.c0({ scopes: ['write:repository'] })) });
    assertReleaseWithAsset(ctx, r, n, value);
    assertClean(ctx, r, `GU-09 ${value}`);
  }
});

// ---- 5.3 拒否・失敗・非露出 ----

test('GU-10・GU-17: stdin が空・形式に合わない時は invalid_input（終了 code 4）。Gitea へ何も送らず、git へ fallback しない', async (t) => {
  const ctx = await useSetup(t);
  const c = ctx.c0();
  const raw = (o) => JSON.stringify(o) + '\n';
  const cases = [
    // 仕様 5.3 の GU-10 に挙がる条件
    ['stdin が閉じている', undefined],
    ['stdin が空', ''],
    ['JSON でない', 'not json\n'],
    ['credentialRef が gitea でない', line(c, 'github')],
    ['version が 2', line({ ...c, version: 2 })],
    ['access_token が無い', line(without(c, 'access_token'))],
    ['access_token が空', line({ ...c, access_token: '' })],
    ['access_token が改行を含む', line({ ...c, access_token: `${A}\nX-Injected: 1` })],
    ['url が無い', line(without(c, 'url'))],
    ['scopes が配列でない', line({ ...c, scopes: 'write:repository' })],
    // 仕様 4.4 の 1 の他の条件
    ['改行だけ', '\n'],
    ['JSON の配列', raw([{ credentialRef: 'gitea', credentials: c }])],
    ['credentialRef が無い', raw({ credentials: c })],
    ['credentials が無い', raw({ credentialRef: 'gitea' })],
    ['credentials が object でない', raw({ credentialRef: 'gitea', credentials: A })],
    ['version が無い', line(without(c, 'version'))],
    ['url が空', line({ ...c, url: '' })],
    ['login が無い', line(without(c, 'login'))],
    ['login が空', line({ ...c, login: '' })],
    ['scopes が無い', line(without(c, 'scopes'))],
    ['scopes の要素が文字列でない', line({ ...c, scopes: ['write:repository', 1] })],
    ['scopes_verified が真偽値でない', line({ ...c, scopes_verified: 'true' })],
    ['access_token が空白を含む', line({ ...c, access_token: `${A} x` })],
    ['access_token が文字列でない', line({ ...c, access_token: 12345 })],
    ['refresh_token が文字列でない', line({ ...c, refresh_token: 1 })],
    ['expires_at が時刻として読めない', line({ ...c, expires_at: 'not-a-time' })],
    ['expires_at が文字列でない', line({ ...c, expires_at: 4102444800 })],
  ];
  const before = listFiles(ctx.work);
  for (const [label, input] of cases) {
    for (const [cmd, args] of [[REPO, [`${USER}/x`]], [REL, ['example-org/repo', 'v1']]]) {
      const name = `${label}（${cmd.slice(1).join(' ')}）`;
      const r = await ctx.run(cmd, args, { input });
      assertRejected(r, name, { code: 'invalid_input' });
      assert.equal(ctx.server.requests.length, 0, `${name}: Gitea への要求は 0`);
      assertClean(ctx, r, name);
      assert.deepEqual(listFiles(ctx.work), before, `${name}: 新しい file が無い`);
    }
  }
});

test('GU-10: 引数の誤り（終了 code 2）は、stdin の検査より先で現行のまま', async (t) => {
  const ctx = await useSetup(t);
  const noUrl = await H.runPublish([...REPO, 'a/b'], { env: { ...ctx.env, ...SERVER_ENV }, cwd: ctx.work, input: line(ctx.c0()) });
  assert.equal(noUrl.status, EXIT.USAGE, noUrl.stderr);
  assert.match(noUrl.stderr, /--url/);
  const bad = await ctx.run(REPO, ['a/b'], { url: 'ftp://x.example.invalid/', input: '' });
  assert.equal(bad.status, EXIT.USAGE, bad.stderr);
  assert.equal(ctx.server.requests.length, 0);
  assert.equal(ctx.gitCalls().length, 0);
});

test('GU-10・GU-17: 保存済みの record が在っても、Server の印があり stdin が無い葉は保存を直接読まず invalid_input（終了 code 4）。Gitea への要求は 0、git へ fallback しない', async (t) => {
  // #96 の差分で旧 publish.test.js から消えた条件の復元。保存は合成（試験が file を直接置く）。登録の処理・製品の保存の読取りは呼ばない。
  const crypto = require('node:crypto');
  const ctx = await useSetup(t);
  // 保存にだけ在る合成の値。葉がこれを使えば、出力か Gitea への要求に出る。
  const STORED = 'synthetic-stored-SSSSSSSSSSSSSSSS0110';
  const sha = (s) => crypto.createHash('sha256').update(s).digest('hex');
  const root = path.join(ctx.home, 'state', 'superbash', 'credentials');
  const scopeDir = path.join(root, sha('project:proj-a').slice(0, 32));
  // (a) #96 の CredentialManager の置き場所（<root>/<scope>/<sha256("gitea")>.json）に、使える形のレコード。
  const managerRecord = path.join(scopeDir, `${sha('gitea')}.json`);
  // (b) 旧来の葉の置き場所（<root>/<scope>/gitea/<sha256(protocol://host) の先頭 32 文字>.json）に、旧形式の token。
  const oldRecord = path.join(scopeDir, 'gitea', `${sha(`http://${ctx.server.host}`).slice(0, 32)}.json`);
  fs.mkdirSync(path.dirname(oldRecord), { recursive: true, mode: 0o700 });
  fs.writeFileSync(managerRecord, JSON.stringify(without(ctx.c0({ access_token: STORED }), 'refresh_token')) + '\n', { mode: 0o600 });
  fs.writeFileSync(oldRecord, JSON.stringify({ token: STORED }), { mode: 0o600 });
  const saved = [managerRecord, oldRecord].map((p) => [p, fs.readFileSync(p, 'utf8')]);
  const before = listFiles(ctx.work);
  // 保存の根を env で渡しても（旧来の受渡し）、渡さなくても同じ。
  for (const [rootLabel, more] of [['保存の根の env あり', { SUPERBASH_CREDENTIAL_ROOT: root }], ['保存の根の env 無し', {}]]) {
    for (const [stdinLabel, input] of [['stdin が閉じている', undefined], ['stdin が空', '']]) {
      for (const [cmd, args] of [[REPO, [`${USER}/x`]], [REL, ['example-org/repo', 'v1']]]) {
        const name = `保存済み・${rootLabel}・${stdinLabel}（${cmd.slice(1).join(' ')}）`;
        const r = await ctx.run(cmd, args, { input, more });
        assertRejected(r, name, { code: 'invalid_input' });
        assert.equal(ctx.server.requests.length, 0, `${name}: Gitea への要求は 0`);
        assertClean(ctx, r, name);
        for (const text of [r.stdout, r.stderr, JSON.stringify(r.json)]) assert.ok(!text.includes(STORED), `${name}: 保存の値が出力に出ている`);
        assert.deepEqual(listFiles(ctx.work), before, `${name}: 新しい file が無い`);
        for (const [p, text] of saved) assert.equal(fs.readFileSync(p, 'utf8'), text, `${name}: 保存の内容が変わった`);
      }
    }
  }
});

test('GU-11・GU-17: credentials.url が --url と scheme・host・port・path のどれかで違えば target_not_allowed。どこへも送らない', async (t) => {
  const ctx = await useSetup(t);
  const other = await H.startFakeGitea({ token: A });
  t.after(() => other.close());
  const { port } = ctx.server;
  const cases = [
    // [条件, --url, credentials.url]
    ['scheme だけ違う', ctx.server.url, `https://127.0.0.1:${port}`],
    ['host だけ違う', ctx.server.url, `http://localhost:${port}`],
    ['port だけ違う', ctx.server.url, other.url],
    ['path だけ違う（登録の側に path）', ctx.server.url, `${ctx.server.url}/gitea`],
    ['path だけ違う（--url の側に path）', `${ctx.server.url}/gitea`, ctx.server.url],
    ['path の大文字と小文字', `${ctx.server.url}/Gitea`, `${ctx.server.url}/gitea`],
  ];
  const before = listFiles(ctx.work);
  for (const [label, url, registered] of cases) {
    for (const [cmd, args] of [[REL, ['example-org/repo', 'v1']], [REPO, [`${USER}/x`]]]) {
      const name = `${label}（${cmd.slice(1).join(' ')}）`;
      const r = await ctx.run(cmd, args, { url, input: line(ctx.c0({ url: registered })) });
      assertRejected(r, name, { code: 'target_not_allowed' });
      assert.equal(ctx.server.requests.length, 0, `${name}: --url の server への要求は 0`);
      assert.equal(other.requests.length, 0, `${name}: 別の server への要求は 0`);
      assertClean(ctx, r, name, [ctx.server, other]);
      assert.deepEqual(listFiles(ctx.work), before, `${name}: 新しい file が無い`);
    }
  }
});

/** scope の不足の失敗: 終了 code 4、code の名前が無く、足りない scope の名前がある。 */
function assertScopeShort(r, label, missing) {
  assertRejected(r, label);
  assert.match(r.json.error, missing, `${label}: 足りない scope の名前: ${r.json.error}`);
  // code の名前は全角の括弧で入る形なので、一覧に無い名前でも括弧つきの code があれば落とす
  assert.ok(!/（[A-Za-z0-9_]+）/.test(r.json.error), `${label}: error に括弧つきの code: ${r.json.error}`);
  // stderr は error の文を写した `gitea:` の行だけを見る（進行表示の行の `（private）` などは code ではない）
  const errLines = r.stderr.split('\n').filter((l) => l.startsWith('gitea:')).join('\n');
  assert.ok(errLines.length > 0, `${label}: stderr に gitea: の行が無い: ${r.stderr}`);
  assert.ok(!/（[A-Za-z0-9_]+）/.test(errLines), `${label}: stderr に括弧つきの code: ${errLines}`);
  for (const code of CODE_NAMES) {
    assert.ok(!r.json.error.includes(code), `${label}: error に code の名前 ${code}: ${r.json.error}`);
    assert.ok(!r.stderr.includes(code), `${label}: stderr に code の名前 ${code}: ${r.stderr}`);
  }
}

test('GU-12・GU-17: API の前に分かる scope の不足は終了 code 4。code の名前を付けず、足りない scope の名前を出す。要求は 0', async (t) => {
  const ctx = await useSetup(t);
  const before = listFiles(ctx.work);
  const rel = await ctx.run(REL, ['example-org/repo', 'v1'], { input: line(ctx.c0({ scopes: ['read:user'] })) });
  assertScopeShort(rel, 'release・read:user だけ', /write:repository/);
  assert.equal(ctx.server.requests.length, 0);
  assertClean(ctx, rel, 'GU-12 release');
  assert.deepEqual(listFiles(ctx.work), before, 'GU-12 release: 新しい file が無い');

  const repo = await ctx.run(REPO, [`${USER}/x`], { input: line(ctx.c0({ scopes: ['read:user', 'write:repository'] })) });
  assertScopeShort(repo, 'repo・write:user も write:organization も無い', /write:(user|organization)/);
  assert.equal(ctx.server.requests.length, 0);
  assertClean(ctx, repo, 'GU-12 repo');
  assert.deepEqual(listFiles(ctx.work), before, 'GU-12 repo: 新しい file が無い');

  const empty = await ctx.run(REL, ['example-org/repo', 'v1'], { input: line(ctx.c0({ scopes: [] })) });
  assertScopeShort(empty, 'release・scopes が空', /write:repository/);
  assert.equal(ctx.server.requests.length, 0);
  assertClean(ctx, empty, 'GU-12 空');
  assert.deepEqual(listFiles(ctx.work), before, '新しい file が無い');
});

test('GU-13・GU-17: owner で決まる scope の不足は、GET /user の 1 回だけの後に終了 code 4。POST は送らない', async (t) => {
  const ctx = await useSetup(t);
  const before = listFiles(ctx.work);
  const mine = await ctx.run(REPO, [`${USER}/mine`], { input: line(ctx.c0({ scopes: ['read:user', 'write:organization', 'write:repository'] })) });
  assertScopeShort(mine, '本人の repo・write:user が無い', /write:user/);
  assert.deepEqual(ctx.server.requests.map((q) => [q.method, q.url]), [['GET', '/api/v1/user']]);
  assertClean(ctx, mine, 'GU-13 本人');
  assert.deepEqual(listFiles(ctx.work), before, 'GU-13 本人: 新しい file が無い');

  ctx.server.requests.length = 0;
  const org = await ctx.run(REPO, ['example-org/theirs'], { input: line(ctx.c0({ scopes: ['write:repository', 'write:user'] })) });
  assertScopeShort(org, 'organization の repo・write:organization が無い', /write:organization/);
  assert.deepEqual(ctx.server.requests.map((q) => [q.method, q.url]), [['GET', '/api/v1/user']]);
  assertClean(ctx, org, 'GU-13 organization');
  assert.deepEqual(listFiles(ctx.work), before, '新しい file が無い');
});

test('GU-14・GU-17: 期限切れ（過去・60 秒の余裕の内側）は expired（終了 code 4）。要求は 0 で、refresh もしない', async (t) => {
  const ctx = await useSetup(t);
  const cases = [
    ['過去・refresh_token あり', ctx.c0({ expires_at: after(-3600) })],
    ['過去・refresh_token 無し', without(ctx.c0({ expires_at: after(-3600) }), 'refresh_token')],
    ['30 秒後', ctx.c0({ expires_at: after(30) })],
  ];
  const before = listFiles(ctx.work);
  for (const [label, cred] of cases) {
    for (const [cmd, args] of [[REL, ['example-org/repo', 'v1']], [REPO, [`${USER}/x`]]]) {
      const name = `${label}（${cmd.slice(1).join(' ')}）`;
      const r = await ctx.run(cmd, args, { input: line(cred) });
      assertRejected(r, name, { code: 'expired' });
      assert.equal(ctx.server.requests.length, 0, `${name}: 要求は 0`);
      assertClean(ctx, r, name);
      assert.deepEqual(listFiles(ctx.work), before, `${name}: 新しい file が無い`);
    }
  }
});

test('GU-15・GU-17: Gitea の 401・403 は終了 code 1。呼び直さず、refresh せず、git へ fallback しない', async (t) => {
  for (const status of [401, 403]) {
    const ctx = await useSetup(t, { handler: () => ({ status, body: { message: 'denied' } }) });
    const before = listFiles(ctx.work);
    const repo = await ctx.run(REPO, [`${USER}/x`], { input: line(ctx.c0()) });
    assertRejected(repo, `${status} repo`, { exit: 1 });
    assert.match(repo.json.error, new RegExp(`HTTP ${status}`));
    assert.deepEqual(ctx.server.requests.map((q) => [q.method, q.url]), [['GET', '/api/v1/user']], `${status}: 同じ API を呼び直さない`);
    assertClean(ctx, repo, `GU-15 ${status} repo`);
    assert.deepEqual(listFiles(ctx.work), before, `GU-15 ${status} repo: 新しい file が無い`);

    ctx.server.requests.length = 0;
    const rel = await ctx.run(REL, ['example-org/repo', 'v1'], { input: line(ctx.c0()) });
    assertRejected(rel, `${status} release`, { exit: 1 });
    assert.deepEqual(ctx.server.requests.map((q) => [q.method, q.url]), [['POST', '/api/v1/repos/example-org/repo/releases']], `${status}: 同じ API を呼び直さない`);
    assertClean(ctx, rel, `GU-15 ${status} release`);
    assert.deepEqual(listFiles(ctx.work), before, '新しい file が無い');
  }
});

test('GU-16・GU-17: 失敗の応答の message に A・R が混ざっても、結果と stderr に出さない', async (t) => {
  const ctx = await useSetup(t, {
    handler: (req) => (req.method === 'POST' ? { status: 409, body: { message: `repo exists (${A}) refresh=${R}` } } : null),
  });
  const before = listFiles(ctx.work);
  const r = await ctx.run(REPO, [`${USER}/dup`], { input: line(ctx.c0()) });
  assertRejected(r, 'GU-16', { exit: 1 });
  assert.match(r.json.error, /HTTP 409/);
  assert.equal(ctx.server.requests.length, 2);
  assertClean(ctx, r, 'GU-16');
  assert.deepEqual(listFiles(ctx.work), before, '新しい file が無い');
});

// ---- 5.4 GU-25 (a) 既定の port の対照（Board の指示 bb-db4i4f）----
// port 80・443 は試験で待ち受けない。network へ出る前の所（stdin の資格情報の検査）までを、実関数で確かめる。
// Server の側（--url を書き換えずに葉を起こし、同じレコードを stdin で渡す事）は、
// packages/superbash/tests/gitea_use_server.rs の gu25a_default_port_gets_the_record_server_side_only が見る。

test('GU-25 (a) 既定の port: http の :80・https の :443 の省略と明示は、同じ認証の対象として検査を通る（network へ出ない）', async (t) => {
  const ctx = await useSetup(t);
  // 上の 16 件の file の読込みを変えないよう、実関数はこの試験の中で読む。
  const common = require('../src/lib/common.ts');
  const { stdinCredential } = require('../src/gitea/lib/use.ts');
  // [条件, --url, credentials.url]
  const same = [
    ['http: 明示の :80', 'http://localhost:80', 'http://localhost'],
    ['http: port の省略', 'http://localhost', 'http://localhost'],
    ['http: 明示の :80 と末尾の /', 'http://localhost:80/', 'http://localhost'],
    ['https: 明示の :443', 'https://localhost:443', 'https://localhost'],
    ['https: port の省略', 'https://localhost', 'https://localhost'],
  ];
  const differ = [
    ['http の :443（既定でない port）', 'http://localhost:443', 'http://localhost'],
    ['https の :80（既定でない port）', 'https://localhost:80', 'https://localhost'],
    ['http の :8080', 'http://localhost:8080', 'http://localhost'],
    ['https の :443 と http の登録（scheme が違う）', 'https://localhost:443', 'http://localhost'],
  ];
  const before = listFiles(ctx.work);

  // (1) 実物の normalizeUrl と stdinCredential を直接呼ぶ。
  //     giteaTarget は export が無いので、baseUrl は giteaTarget と同じ式で作る（実物の giteaTarget は (2) が通る）。
  const baseUrlOf = (url) => {
    const u = common.normalizeUrl(url, '--url');
    return (u.origin + u.pathname).replace(/\/+$/, '');
  };
  const check = async (url, registered, leaf) => {
    const secrets = [];
    const got = await stdinCredential({ baseUrl: baseUrlOf(url) }, { addSecret: (v) => secrets.push(v) }, leaf, { readInput: async () => line(ctx.c0({ url: registered })) });
    return { got, secrets };
  };
  for (const leaf of ['gitea release create', 'gitea repo create']) {
    for (const [label, url, registered] of same) {
      const name = `${label}（${leaf}・直接）`;
      assert.equal(baseUrlOf(url), registered, `${name}: 正規化した値`);
      const { got, secrets } = await check(url, registered, leaf);
      assert.deepEqual(got, { token: A, scopes: ALL_SCOPES }, name);
      assert.deepEqual(secrets, [A, R], `${name}: 伏せる対象`);
    }
    for (const [label, url, registered] of differ) {
      const name = `${label}（${leaf}・直接）`;
      await assert.rejects(
        check(url, registered, leaf),
        (e) => {
          assert.ok(e.message.includes('（target_not_allowed）'), `${name}: ${e.message}`);
          for (const s of SECRETS) assert.ok(!e.message.includes(s), `${name}: error の文に ${s}`);
          return true;
        },
        name,
      );
    }
  }

  // (2) 葉を起こす（実物の giteaTarget と stdinCredential を通る）。期限切れの資格情報にして、対象の照合の後・network へ出る前で止める。
  //     検査の順は 形式 → 対象 → scope → 期限なので、対象が同じなら expired、違えば target_not_allowed になる。
  const cases = [...same.map((c) => [...c, 'expired']), ...differ.map((c) => [...c, 'target_not_allowed'])];
  for (const [cmd, args] of [[REL, ['example-org/repo', 'v1']], [REPO, [`${USER}/x`]]]) {
    for (const [label, url, registered, code] of cases) {
      const name = `${label}（${cmd.slice(1).join(' ')}・葉）`;
      const r = await ctx.run(cmd, args, { url, input: line(ctx.c0({ url: registered, expires_at: after(-3600) })) });
      assertRejected(r, name, { code });
      assert.equal(ctx.server.requests.length, 0, `${name}: 合成の Gitea への要求は 0`);
      assertClean(ctx, r, name);
      assert.deepEqual(listFiles(ctx.work), before, `${name}: 新しい file が無い`);
    }
  }
});

// ---- #107 第 5 版（10.4・10.5・10.10）: 外部の道具・host の情報を使わない事、端末の stdin ----

test('GU-28: 直接起動・Server 起動のどの条件でも、合成の git・gh・tea・curl の起動の記録が 0 で、helper の記録（cred.log）が無い', async (t) => {
  // 照合の目: 合成の道具と helper は、起きれば記録を残す。
  const eye = await useSetup(t);
  for (const name of TRAP_TOOLS) {
    const p = spawnSync(path.join(eye.work, 'bin', name), ['probe'], { env: eye.env, cwd: eye.work, encoding: 'utf8' });
    assert.equal(p.status, 0, `${name}: ${p.stderr}`);
  }
  assert.deepEqual(H.readRecords(eye.record).map((x) => x.name).sort(), [...TRAP_TOOLS].sort(), '照合の目: 合成の道具の記録');
  spawnSync(process.execPath, [path.join(eye.work, 'cred-helper.js'), 'get'], { env: eye.env, cwd: eye.work, input: 'protocol=http\n', encoding: 'utf8' });
  assert.ok(fs.existsSync(path.join(eye.work, 'cred.log')), '照合の目: helper の記録');

  const WRONG = 'synthetic-wrong-WWWWWWWWWWWWWWWW0110';
  for (const [mode, state] of [['直接起動', {}], ['Server 起動', SERVER_ENV]]) {
    const ctx = await useSetup(t);
    const c = ctx.c0();
    // [条件, 葉, 引数, stdin, 終了 code]
    const cases = [
      ['成功（repo create）', REPO, [`${USER}/mine`], line(c), 0],
      ['成功（release create と asset）', REL, ASSET_ARGS, line(c), 0],
      ['stdin が閉じている', REPO, [`${USER}/x`], undefined, EXIT.ENV],
      ['stdin が空', REL, ['example-org/repo', 'v1'], '', EXIT.ENV],
      ['JSON でない', REPO, [`${USER}/x`], 'not json\n', EXIT.ENV],
      ['access_token が無い', REL, ['example-org/repo', 'v1'], line(without(c, 'access_token')), EXIT.ENV],
      ['対象の不一致', REPO, [`${USER}/x`], line({ ...c, url: `${ctx.server.url}/other` }), EXIT.ENV],
      ['scope の不足', REL, ['example-org/repo', 'v1'], line({ ...c, scopes: [] }), EXIT.ENV],
      ['期限切れ', REPO, [`${USER}/x`], line({ ...c, expires_at: after(-3600) }), EXIT.ENV],
      ['Gitea の 401', REPO, [`${USER}/x`], line({ ...c, access_token: WRONG }), EXIT.FAIL],
    ];
    putAsset(ctx);
    for (const [label, cmd, args, input, exit] of cases) {
      const name = `GU-28 ${mode}・${label}`;
      const r = await ctx.run(cmd, args, { state, input });
      assert.equal(r.status, exit, `${name}: ${r.stderr}`);
      assert.ok(!r.stdout.includes(WRONG) && !r.stderr.includes(WRONG), `${name}: 出力に token`);
      assert.deepEqual(H.readRecords(ctx.record).map((x) => x.name), [], `${name}: 合成の道具が起きた`);
      assert.ok(!fs.existsSync(path.join(ctx.work, 'cred.log')), `${name}: credential helper が起きた`);
      assertClean(ctx, r, name);
    }
  }
});

test('GU-29: PATH に git が無い env でも、GU-01・GU-03（Server 起動）と直接起動の成功の条件が通る', async (t) => {
  const ctx = await useSetup(t);
  const empty = path.join(ctx.work, 'no-tools');
  fs.mkdirSync(empty);
  const more = { PATH: empty };
  // 照合の目: この PATH では git（と gh・tea・curl）が見つからない。
  for (const name of TRAP_TOOLS) {
    const p = spawnSync(name, ['--version'], { env: { ...ctx.env, ...more }, cwd: ctx.work });
    assert.equal(p.error && p.error.code, 'ENOENT', `照合の目: PATH に ${name} が在る`);
  }
  for (const [mode, state] of [['Server 起動', SERVER_ENV], ['直接起動', {}]]) {
    const n = ctx.server.requests.length;
    const r = await ctx.run(REPO, [`${USER}/mine`], { state, more, input: line(ctx.c0()) });
    assert.equal(r.status, 0, `GU-29 ${mode} repo create: ${r.stderr}`);
    assert.deepEqual(r.json, { ok: true, repo: `${USER}/mine`, visibility: 'private', url: `${ctx.server.url}/${USER}/mine` });
    assert.deepEqual(ctx.server.requests.slice(n).map((q) => [q.method, q.url]), [['GET', '/api/v1/user'], ['POST', '/api/v1/user/repos']]);
    for (const q of ctx.server.requests.slice(n)) assert.equal(q.headers.authorization, `token ${A}`);
    assertClean(ctx, r, `GU-29 ${mode} repo create`);

    const n3 = ctx.server.requests.length;
    putAsset(ctx);
    const rel = await ctx.run(REL, ASSET_ARGS, { state, more, input: line(ctx.c0({ scopes: ['write:repository'] })) });
    assertReleaseWithAsset(ctx, rel, n3, `GU-29 ${mode} release create`);
    assertClean(ctx, rel, `GU-29 ${mode} release create`);
  }
});

test('GU-30: 端末（isTTY が真）の stdin は読まずに error。stdinCredential は invalid_input（終了 code 4）になり、Gitea への要求は 0、入力を待たない', { timeout: 30_000 }, async (t) => {
  const ctx = await useSetup(t);
  const { readStdinText } = require('../src/lib/stdin.ts');
  const { stdinCredential } = require('../src/gitea/lib/use.ts');
  // 合成の端末: 読もうとすれば reads が増え、終わらない（待ち続ける）。
  let reads = 0;
  const tty = { isTTY: true, [Symbol.asyncIterator]: () => ({ next: () => (reads++, new Promise(() => {})) }) };
  // 照合の目: 端末でない stream は読む。
  const piped = { isTTY: false, async *[Symbol.asyncIterator]() { yield Buffer.from('abc'); } };
  assert.equal(await readStdinText(piped), 'abc', '照合の目');

  await assert.rejects(readStdinText(tty), (e) => {
    assert.equal(e.exitCode, EXIT.USAGE, e.message);
    return true;
  });
  assert.equal(reads, 0, 'readStdinText は端末を読まない');

  const before = listFiles(ctx.work);
  for (const leaf of ['gitea repo create', 'gitea release create']) {
    const secrets = [];
    await assert.rejects(
      stdinCredential({ baseUrl: ctx.server.url }, { addSecret: (v) => secrets.push(v) }, leaf, { readInput: () => readStdinText(tty) }),
      (e) => {
        assert.equal(e.exitCode, 4, `${leaf}: 終了 code: ${e.message}`);
        assert.ok(e.message.includes('（invalid_input）'), `${leaf}: ${e.message}`);
        for (const s of SECRETS) assert.ok(!e.message.includes(s), `${leaf}: error の文に ${s}`);
        return true;
      },
      leaf,
    );
    assert.deepEqual(secrets, [], `${leaf}: 伏せる対象は無い`);
  }
  assert.equal(reads, 0, 'stdinCredential の経路でも端末を読まない');
  assert.equal(ctx.server.requests.length, 0, '合成の Gitea への要求は 0');
  assert.deepEqual(H.readRecords(ctx.record).map((x) => x.name), [], '合成の道具が起きた');
  assert.ok(!fs.existsSync(path.join(ctx.work, 'cred.log')), 'credential helper が起きた');
  assert.deepEqual(listFiles(ctx.work), before, '新しい file が無い');
});
