'use strict';
// github repo create・github release create の、登録済み資格情報の利用の試験（Issue #109）。
// 基準: docs/specs/github-credential-use.md 第 3 版（898621eaa4337097de7b8092b24f38be959ef421。PR #117 で統合済み）の 8 章 GU-01〜GU-35 と、Board の判断 bb-3kc0h5。
// 葉の単体: stdin に {credentialRef, credentials} の 1 行の JSON を与え、合成の API server が受けた request を調べる。
// 実在の token・account・repository、実際の GitHub、実際の gh は使わない。PATH に gh は無い。
//
// この file で確かめていない物:
//  - GU-15・GU-16（Server 経由）。owner の取出し（UQ-1）が共通 I/F の確定待ち（仕様 8.4）。
//  - GU-24 の「応答が来ない」（時間切れ）。葉の時間切れの長さが未定のため、接続の拒否と切断だけを確かめる。
//  - GU-25 の後始末の、実際の GitHub での実証（合成の server では「今回作った draft だけを DELETE 1 回」を確かめる）。
//  - account.type の値（helpers/github.js の ACCOUNT_TYPE）は、#52 の初回の照合までの仮の値。

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');

const G = require('./helpers/github');

const EXIT = { OK: 0, FAIL: 1, USAGE: 2, ENV: 4 };
const ALL_TOKENS = Object.values(G.TOKENS).flatMap((t) => [t.access, t.refresh]);
const ENV_VALUES = Object.values(G.ENV_TOKENS);
const REREGISTER = /再登録|登録し直|登録をやり直/;
const FAIL_FORM = /が失敗: /;
const VERSION_RE = /^[0-9]{4}-[0-9]{2}-[0-9]{2}$/;
const ORG = 'example-org';
const REPO_FAIL_KEYS = ['error', 'ok', 'repo', 'visibility'];
const REL_KEYS = ['assets', 'draft', 'error', 'ok', 'prerelease', 'repo', 'tag', 'url'];

const requestText = (q) => [q.url, JSON.stringify(q.headers), q.body.toString('latin1')].join(' ');
const fetches = (r) => r.attempts.filter((a) => a.kind === 'fetch');
const mutating = (server) => server.requests.filter((q) => q.method !== 'GET');
const kinds = (server) => mutating(server).map(G.kindOf);

/** 作業 dir と偽の GitHub server を作る。run は毎回、GU-30（非露出）・GU-26・GU-33（gh・git・子プロセスを起こさない、環境変数の token を送らない）を確かめる。 */
async function ghSetup(t, { tokens = G.TOKENS.shaped, ...serverOpts } = {}) {
  const ctx = G.setup(t);
  const server = await G.startFakeGithub({ token: tokens.access, ...serverOpts });
  t.after(() => server.close());
  const hosts = { [G.API_HOST]: server.url, [G.UPLOAD_HOST]: server.url };
  const run = async (args, opts = {}) => {
    const r = await ctx.run(args, { hosts, ...opts });
    for (const s of ALL_TOKENS) {
      assert.ok(!r.stdout.includes(s), 'stdout に資格情報の値');
      assert.ok(!r.stderr.includes(s), 'stderr に資格情報の値');
    }
    assert.deepEqual(r.attempts.filter((a) => a.kind === 'spawn'), [], '子プロセスを起こした');
    assert.deepEqual(r.attempts.filter((a) => a.kind === 'dns'), [], 'fetch を通らない通信を試みた');
    for (const q of server.requests) {
      const text = requestText(q);
      for (const v of ENV_VALUES) assert.ok(!text.includes(v), '環境変数の token を request に載せた');
    }
    return r;
  };
  return { ...ctx, server, run, tokens, hosts };
}

function assertAuth(q, token) {
  const a = q.headers.authorization;
  assert.ok(a === 'Bearer ' + token || a === 'token ' + token, 'Authorization が stdin の accessToken で無い');
  assert.ok(!q.url.includes(token), 'token を URL に載せた');
  assert.match(String(q.headers['x-github-api-version']), VERSION_RE, '版の header');
}

const isPrivate = (j) => j.private === true || j.visibility === 'private';
const isPublic = (j) => j.private === false || j.visibility === 'public';

function writeAssets(work) {
  fs.writeFileSync(path.join(work, 'notes.md'), 'body text');
  fs.writeFileSync(path.join(work, 'a.zip'), 'asset-a-bytes');
  fs.writeFileSync(path.join(work, 'b.zip'), 'asset-b-bytes!');
  return [path.join(work, 'a.zip'), path.join(work, 'b.zip')];
}

/** 失敗の形: API を 1 回も呼ばず、stdout は失敗の JSON。 */
function assertNoCall(r, server, code, label) {
  assert.equal(r.status, code, label + ': ' + r.stderr);
  assert.equal(server.requests.length, 0, label + ': request を送った');
  assert.deepEqual(fetches(r), [], label + ': fetch を試みた');
  assert.ok(r.json && r.json.ok === false, label + ': 失敗の JSON で無い');
  assert.match(r.json.error, FAIL_FORM, label);
}

// 固定した値の根拠（bb-ma9jiz）: account.type の 2 つの値（Organization・User）、request の JSON のキー、公開への更新（PATCH で draft: false）、
// 後始末（今回作った draft だけを DELETE）は、GitHub の公式資料の応答例・既存の gh の source・合成の server で確かめた物を採っている。
// 実際の GitHub（外部）での実証は未確定。UQ-1・UQ-6、GU-15・GU-16、GU-24 の実際の時間切れは試験していない。

// F-5 の失敗で合成の server が返す応答の body。error・stderr に入ってはならない（第 3 版: error は既存の形と固定の文だけ）。
const F5_MARKS = ['body-marker-f5', 'marker_code_f5'];
const F5_BODY = { message: 'Validation Failed body-marker-f5', errors: [{ code: 'marker_code_f5', message: 'detail body-marker-f5' }] };
const assertNoF5Body = (r) => {
  for (const s of F5_MARKS) assert.ok(!(r.stdout + r.stderr).includes(s), 'F-5 の error・stderr に応答の body がある: ' + s);
};

// ---- 8.2 現行の契約の維持 ----

for (const [kind, tokens] of Object.entries(G.TOKENS)) {
  test('GU-01・10・11・35 repo create（organization、option 無し、token は ' + kind + '）', async (t) => {
    const { run, server } = await ghSetup(t, { tokens });
    const cred = G.credentials({ tokens });
    const r = await run(['repo', 'create', ORG + '/new-repo'], { input: G.stdinOf(cred) });
    assert.equal(r.status, EXIT.OK, r.stderr);
    assert.deepEqual(r.json, { ok: true, repo: ORG + '/new-repo', visibility: 'private', url: 'https://github.com/' + ORG + '/new-repo' });
    assert.equal(server.requests.length, 1, 'request は 1 回');
    const [q] = server.requests;
    assert.equal(q.method, 'POST');
    assert.equal(q.host, G.API_HOST);
    assert.equal(q.path.toLowerCase(), '/orgs/' + ORG + '/repos');
    assert.equal(q.json.name, 'new-repo');
    assert.ok(isPrivate(q.json), '公開範囲は private');
    assertAuth(q, tokens.access);
    assert.ok(!requestText(q).includes(tokens.refresh), 'refreshToken を送った');
    assert.ok(!r.stdout.includes(String(cred.installationId)), 'credentials の欄を stdout に出した');
    assert.ok(r.stderr.includes('github repo create: ' + ORG + '/new-repo'), '開始の 1 行');
  });
}

test('GU-02 repo create（個人、--visibility public --description）', async (t) => {
  const { run, server } = await ghSetup(t, { login: 'example-user' });
  const cred = G.credentials({ login: 'example-user', type: G.ACCOUNT_TYPE.user });
  const r = await run(['repo', 'create', '--visibility', 'public', '--description', '--説明 "q"', 'example-user/site'], { input: G.stdinOf(cred) });
  assert.equal(r.status, EXIT.OK, r.stderr);
  assert.deepEqual(r.json, { ok: true, repo: 'example-user/site', visibility: 'public', url: 'https://github.com/example-user/site' });
  assert.equal(server.requests.length, 1);
  const [q] = server.requests;
  assert.equal(q.method + ' ' + q.host + q.path, 'POST ' + G.API_HOST + '/user/repos');
  assert.equal(q.json.name, 'site');
  assert.ok(isPublic(q.json), '公開範囲は public');
  assert.equal(q.json.description, '--説明 "q"');
  assertAuth(q, G.TOKENS.shaped.access);
});

test('GU-03 release create（option すべて、asset 2 つ、--draft は draft のまま）', async (t) => {
  const { run, server, work } = await ghSetup(t);
  const assets = writeAssets(work);
  const r = await run(
    ['release', 'create', '--title', 'Title X', '--notes-file', 'notes.md', '--target', 'main', '--draft', '--prerelease', '--assets', 'a.zip,b.zip', '--', ORG + '/repo', 'v1.0.0'],
    { input: G.stdinOf(G.credentials()) },
  );
  assert.equal(r.status, EXIT.OK, r.stderr);
  const id = server.state.created[0];
  assert.deepEqual(r.json, {
    ok: true, repo: ORG + '/repo', tag: 'v1.0.0', draft: true, prerelease: true, assets,
    url: 'https://github.com/' + ORG + '/repo/releases/tag/untagged-fake' + id,
  });
  const k = kinds(server);
  assert.deepEqual(k.slice(0, 3), ['create', 'upload:a.zip', 'upload:b.zip']);
  assert.ok(!k.includes('publish') && !k.includes('delete'), '明示の --draft は draft のまま: ' + k.join(','));
  const [create, upA, upB] = mutating(server);
  assert.equal(create.path.toLowerCase(), '/repos/' + ORG + '/repo/releases');
  assert.equal(create.json.tag_name, 'v1.0.0');
  assert.equal(create.json.name, 'Title X');
  assert.equal(create.json.body, 'body text');
  assert.equal(create.json.target_commitish, 'main');
  assert.equal(create.json.draft, true);
  assert.equal(create.json.prerelease, true);
  for (const [q, name, bytes] of [[upA, 'a.zip', 'asset-a-bytes'], [upB, 'b.zip', 'asset-b-bytes!']]) {
    assert.equal(q.path.toLowerCase(), '/repos/' + ORG + '/repo/releases/' + id + '/assets');
    assert.equal(q.query.name, name, 'asset の名前は basename');
    assert.equal(q.body.toString('utf8'), bytes);
  }
  for (const q of server.requests) assertAuth(q, G.TOKENS.shaped.access);
  assert.equal(server.state.releases.get(id).draft, true);
  assert.ok(r.stderr.includes('github release create: ' + ORG + '/repo v1.0.0'), '開始の 1 行');
});

test('GU-03 release create（--draft 無し、asset 2 つ）: draft で作成 → 添付 → 公開の順', async (t) => {
  const { run, server, work } = await ghSetup(t);
  const assets = writeAssets(work);
  const r = await run(['release', 'create', '--assets', 'a.zip,b.zip', ORG + '/repo', 'v1.0.0'], { input: G.stdinOf(G.credentials()) });
  assert.equal(r.status, EXIT.OK, r.stderr);
  assert.deepEqual(kinds(server), ['create', 'upload:a.zip', 'upload:b.zip', 'publish']);
  assert.equal(mutating(server)[0].json.draft, true, '作成は draft');
  const rel = server.state.releases.get(server.state.created[0]);
  assert.equal(rel.draft, false, '最後に公開の状態');
  assert.deepEqual(rel.assets.map((a) => a.name), ['a.zip', 'b.zip']);
  assert.ok(Object.keys(r.json).every((key) => REL_KEYS.includes(key)), '欄が増えた: ' + Object.keys(r.json).join(','));
  assert.equal(r.json.ok, true);
  assert.equal(r.json.repo, ORG + '/repo');
  assert.equal(r.json.tag, 'v1.0.0');
  assert.ok(!r.json.draft, 'draft は偽');
  assert.deepEqual(r.json.assets, assets);
  assert.equal(r.json.url, 'https://github.com/' + ORG + '/repo/releases/tag/v1.0.0');
});

test('GU-03 release create（option 無し）: title は tag、notes は空、公開の状態で終わる', async (t) => {
  const { run, server } = await ghSetup(t);
  const r = await run(['release', 'create', ORG + '/repo', 'v2'], { input: G.stdinOf(G.credentials()) });
  assert.equal(r.status, EXIT.OK, r.stderr);
  const k = kinds(server);
  assert.equal(k.filter((x) => x === 'create').length, 1);
  assert.ok(!k.some((x) => x.startsWith('upload:') || x === 'delete'), k.join(','));
  const create = mutating(server)[0];
  assert.equal(create.json.tag_name, 'v2');
  assert.equal(create.json.name, 'v2');
  assert.ok(create.json.body === undefined || create.json.body === null || create.json.body === '', 'notes は空');
  assert.equal(server.state.releases.get(server.state.created[0]).draft, false);
  assert.equal(r.json.url, 'https://github.com/' + ORG + '/repo/releases/tag/v2');
  assert.deepEqual(r.json.assets, []);
});

test('GU-04 応答に web の URL の欄が無ければ url は null（自分で組まない）', async (t) => {
  const handler = (q) => (q.method === 'POST' ? { status: q.path.endsWith('/repos') || q.path.endsWith('/releases') ? 201 : 200, body: { id: 9001, name: 'x', draft: false } } : undefined);
  const { run } = await ghSetup(t, { handler });
  const r = await run(['repo', 'create', ORG + '/nourl'], { input: G.stdinOf(G.credentials()) });
  assert.equal(r.status, EXIT.OK, r.stderr);
  assert.deepEqual(r.json, { ok: true, repo: ORG + '/nourl', visibility: 'private', url: null });
  const rel = await run(['release', 'create', '--draft', ORG + '/repo', 'v3'], { input: G.stdinOf(G.credentials()) });
  assert.equal(rel.status, EXIT.OK, rel.stderr);
  assert.equal(rel.json.url, null);
});

test('GU-05 引数の形の誤りは終了 code 2 で、request は 0 回。stdin の内容に依らない', async (t) => {
  const { run, server, work } = await ghSetup(t);
  fs.writeFileSync(path.join(work, 'a#b.zip'), 'x');
  const cases = [
    ['repo', 'create', '--visibility', 'secret', 'a/b'],
    ['repo', 'create', 'no-slash'],
    ['repo', 'create', 'a/b/c'],
    ['repo', 'create', '-a/b'],
    ['release', 'create', ORG + '/repo', '--bad'],
    ['release', 'create', ORG + '/repo', 'v1', '--x'],
    ['release', 'create', 'no-slash', 'v1'],
    ['release', 'create', '--assets', 'missing.zip', ORG + '/repo', 'v1'],
    ['release', 'create', '--notes-file', 'missing.md', ORG + '/repo', 'v1'],
    ['release', 'create', '--assets', 'a#b.zip', ORG + '/repo', 'v1'],
  ];
  for (const args of cases) {
    for (const input of [G.stdinOf(G.credentials()), 'not json', undefined]) {
      const r = await run(args, { input });
      assert.equal(r.status, EXIT.USAGE, args.join(' ') + ' / ' + r.stderr);
      assert.deepEqual(fetches(r), [], args.join(' '));
    }
  }
  assert.equal(server.requests.length, 0);
});

// ---- 8.3 資格情報の出所と対象 ----

test('GU-12 stdin が 5.3 に合わなければ終了 code 4 で、request は 0 回（環境変数の token を使わない）', async (t) => {
  const { run, server } = await ghSetup(t);
  const edit = (f) => {
    const c = G.credentials();
    f(c);
    return c;
  };
  const cases = {
    'stdin が無い': undefined,
    '空': '',
    '改行だけ': '\n',
    'JSON で無い': 'not json {',
    '配列': '[]',
    '文字列': '"text"',
    'null': 'null',
    'credentialRef が違う': G.stdinOf(G.credentials(), 'gitea'),
    'credentialRef が無い': JSON.stringify({ credentials: G.credentials() }),
    'credentials が無い': JSON.stringify({ credentialRef: 'github' }),
    'kind が違う': G.stdinOf(edit((c) => (c.kind = 'github-pat'))),
    'accessToken が無い': G.stdinOf(edit((c) => delete c.accessToken)),
    'accessToken が空': G.stdinOf(edit((c) => (c.accessToken = ''))),
    'accessToken が文字列で無い': G.stdinOf(edit((c) => (c.accessToken = 12345))),
    'account.type が固定の値で無い': G.stdinOf(edit((c) => (c.account.type = 'Bot'))),
    'account.type が無い': G.stdinOf(edit((c) => delete c.account.type)),
    '複数行の JSON（整形した 1 つの object）': JSON.stringify({ credentialRef: 'github', credentials: G.credentials() }, null, 2),
    '複数行（正しい 1 行の後に別の行）': G.stdinOf(G.credentials()).replace(/\r?\n$/, '') + '\n{}\n',
  };
  for (const [label, input] of Object.entries(cases)) {
    const repo = await run(['repo', 'create', ORG + '/x'], { input });
    assertNoCall(repo, server, EXIT.ENV, 'repo create / ' + label);
    assert.deepEqual(Object.keys(repo.json).sort(), REPO_FAIL_KEYS, label);
    const rel = await run(['release', 'create', ORG + '/repo', 'v1'], { input });
    assertNoCall(rel, server, EXIT.ENV, 'release create / ' + label);
    assert.ok(Object.keys(rel.json).every((key) => REL_KEYS.includes(key) && key !== 'url'), label);
  }
});

test('GU-13 account.login と違う owner は終了 code 4 で、request は 0 回', async (t) => {
  const { run, server } = await ghSetup(t);
  const input = G.stdinOf(G.credentials({ login: ORG }));
  assertNoCall(await run(['repo', 'create', 'other-org/x'], { input }), server, EXIT.ENV, 'repo create');
  assertNoCall(await run(['release', 'create', 'other-org/repo', 'v1'], { input }), server, EXIT.ENV, 'release create');
  assertNoCall(await run(['repo', 'create', ORG + '-2/x'], { input }), server, EXIT.ENV, '前方一致は一致で無い');
});

test('GU-14 account.login と owner が大文字・小文字だけ違う時は一致として扱う', async (t) => {
  const { run, server } = await ghSetup(t);
  const a = await run(['repo', 'create', 'example-org/new-a'], { input: G.stdinOf(G.credentials({ login: 'Example-Org' })) });
  assert.equal(a.status, EXIT.OK, a.stderr);
  const b = await run(['repo', 'create', 'EXAMPLE-ORG/new-b'], { input: G.stdinOf(G.credentials({ login: 'example-org' })) });
  assert.equal(b.status, EXIT.OK, b.stderr);
  assert.equal(b.json.repo, 'EXAMPLE-ORG/new-b', 'stdout の repo は引数のまま');
  const c = await run(['release', 'create', 'Example-ORG/repo', 'v1'], { input: G.stdinOf(G.credentials({ login: 'example-org' })) });
  assert.equal(c.status, EXIT.OK, c.stderr);
  assert.equal(server.requests.filter((q) => q.method === 'POST' && q.path.toLowerCase() === '/orgs/example-org/repos').length, 2);
});

test('GU-17 repositorySelection が selected で repositories に無い repository でも、葉は拒否せず request を送る', async (t) => {
  const { run, server } = await ghSetup(t);
  const cred = G.credentials();
  cred.repositorySelection = 'selected';
  cred.repositories = [ORG + '/other'];
  const r = await run(['release', 'create', ORG + '/target', 'v1'], { input: G.stdinOf(cred) });
  assert.equal(r.status, EXIT.OK, r.stderr);
  assert.ok(kinds(server).includes('create'));
});

test('GU-18 features に無い機能の葉は終了 code 4 で、request は 0 回', async (t) => {
  const { run, server } = await ghSetup(t);
  const noFeatures = G.credentials();
  delete noFeatures.features;
  const notArray = G.credentials();
  notArray.features = 'repo.create release.create';
  const repoArgs = ['repo', 'create', ORG + '/x'];
  const relArgs = ['release', 'create', ORG + '/repo', 'v1'];
  const cases = [
    ['release.create だけで repo create', repoArgs, G.credentials({ features: ['release.create'] })],
    ['repo.create だけで release create', relArgs, G.credentials({ features: ['repo.create'] })],
    ['features が無くて repo create', repoArgs, noFeatures],
    ['features が無くて release create', relArgs, noFeatures],
    ['features が空で repo create', repoArgs, G.credentials({ features: [] })],
    ['features が配列で無くて release create', relArgs, notArray],
  ];
  for (const [label, args, cred] of cases) assertNoCall(await run(args, { input: G.stdinOf(cred) }), server, EXIT.ENV, label);
  // 対応する機能だけがあれば動く。
  const ok1 = await run(repoArgs, { input: G.stdinOf(G.credentials({ features: ['repo.create'] })) });
  assert.equal(ok1.status, EXIT.OK, ok1.stderr);
  const ok2 = await run(relArgs, { input: G.stdinOf(G.credentials({ features: ['release.create'] })) });
  assert.equal(ok2.status, EXIT.OK, ok2.stderr);
});

// ---- 8.4 失敗・期限・権限 ----

test('GU-20・21 期限が過去・無い・null・時刻として読めない時は終了 code 1 で、request は 0 回（refresh もしない）', async (t) => {
  const { run, server } = await ghSetup(t);
  const missing = G.credentials();
  delete missing.accessTokenExpiresAt;
  const cases = {
    '過去': G.credentials({ expiresAt: new Date(Date.now() - 60 * 1000).toISOString() }),
    '無い': missing,
    'null': G.credentials({ expiresAt: null }),
    '読めない文字列': G.credentials({ expiresAt: 'not-a-time' }),
  };
  for (const [label, cred] of Object.entries(cases)) {
    for (const args of [['repo', 'create', ORG + '/x'], ['release', 'create', ORG + '/repo', 'v1']]) {
      const r = await run(args, { input: G.stdinOf(cred) });
      assertNoCall(r, server, EXIT.FAIL, label + ' / ' + args[0]);
      assert.match(r.json.error, REREGISTER, label);
    }
  }
});

test('GU-22・28 認証の誤り・installation の停止は終了 code 1 で、成功にしない', async (t) => {
  let reply = { status: 401, body: { message: 'Bad credentials' } };
  const { run, server } = await ghSetup(t, { handler: () => reply });
  const input = G.stdinOf(G.credentials());
  for (const args of [['repo', 'create', ORG + '/x'], ['release', 'create', ORG + '/repo', 'v1']]) {
    const r = await run(args, { input });
    assert.equal(r.status, EXIT.FAIL, r.stderr);
    assert.equal(r.json.ok, false);
    assert.match(r.json.error, FAIL_FORM);
    assert.match(r.json.error, REREGISTER);
  }
  assert.ok(server.requests.length >= 2);
  reply = { status: 403, body: { message: 'This installation has been suspended' } };
  const beforeSuspended = server.requests.length;
  const s = await run(['repo', 'create', ORG + '/x'], { input });
  assert.ok(server.requests.length > beforeSuspended, '停止の応答を受ける request が届いていない');
  assert.equal(s.status, EXIT.FAIL, s.stderr);
  assert.equal(s.json.ok, false);
  assert.deepEqual(Object.keys(s.json).sort(), REPO_FAIL_KEYS);
});

test('GU-23 権限の不足・対象が無い・重複は終了 code 1 で、error に状態 code がある', async (t) => {
  let reply;
  const { run, server } = await ghSetup(t, { handler: () => reply });
  const input = G.stdinOf(G.credentials());
  const replies = [
    { status: 403, body: { message: 'Resource not accessible by integration' } },
    { status: 404, body: { message: 'Not Found' } },
    { status: 422, body: { message: 'Repository creation failed.', errors: [{ message: 'name already exists on this account' }] } },
  ];
  for (const next of replies) {
    reply = next;
    const before = server.requests.length;
    const r = await run(['repo', 'create', ORG + '/x'], { input });
    assert.ok(server.requests.length > before, next.status + ': repo create の request が届いていない（F-3 は API を呼ぶ）');
    assert.equal(r.status, EXIT.FAIL, r.stderr);
    assert.deepEqual(Object.keys(r.json).sort(), REPO_FAIL_KEYS);
    assert.match(r.json.error, FAIL_FORM);
    assert.ok(r.json.error.includes(String(next.status)), 'error に ' + next.status);
    assert.ok(r.stderr.includes('github: '), 'stderr に失敗の 1 行');
    const beforeRel = server.requests.length;
    const rel = await run(['release', 'create', ORG + '/repo', 'v1'], { input });
    assert.ok(server.requests.length > beforeRel, next.status + ': release create の request が届いていない（F-3 は API を呼ぶ）');
    assert.equal(rel.status, EXIT.FAIL, rel.stderr);
    assert.equal(rel.json.ok, false);
    assert.ok(rel.json.error.includes(String(next.status)), 'error に ' + next.status);
  }
});

test('GU-24 接続できない宛先・切断は終了 code 1', async (t) => {
  const { run } = await ghSetup(t, { handler: () => 'destroy' });
  const input = G.stdinOf(G.credentials());
  const closed = await G.closedOrigin();
  for (const args of [['repo', 'create', ORG + '/x'], ['release', 'create', ORG + '/repo', 'v1']]) {
    const refused = await run(args, { input, hosts: { [G.API_HOST]: closed, [G.UPLOAD_HOST]: closed } });
    assert.equal(refused.status, EXIT.FAIL, refused.stderr);
    assert.equal(refused.json.ok, false);
    assert.match(refused.json.error, FAIL_FORM);
    assert.ok(fetches(refused).some((a) => a.route === 'fixture'), args[0] + ': 接続を試みていない（F-4 は API を呼ぶ）');
    const cut = await run(args, { input });
    assert.equal(cut.status, EXIT.FAIL, cut.stderr);
    assert.equal(cut.json.ok, false);
    assert.ok(fetches(cut).some((a) => a.route === 'fixture'), args[0] + ': 接続を試みていない（F-4 は API を呼ぶ）');
  }
});

// GU-25（第 3 版 898621e の 5.7 F-5、bb-8rpgnc）: error は既存の形（「<何>が失敗: <理由>」）で、理由は固定の文（失敗した段と、今回の draft を後始末できたかどうか）だけ。
// 応答の message・body、asset の basename・path は error に入らない。合成の token の文字列を含めた名前の asset でも同じ。失敗した asset を示す欄は足さない。
const F5_SECOND = { '通常': 'b.zip', 'token を含む': 'leakmark-' + G.TOKENS.shaped.access + '.zip' };
const f5Existing = () => [{ id: 77, owner: ORG, repo: 'repo', tag_name: 'v0.9.0', name: 'old', body: '', target_commitish: 'main' }];

function writeF5Assets(work, second) {
  writeAssets(work);
  if (second !== 'b.zip') fs.writeFileSync(path.join(work, second), 'asset-b-bytes!');
}

/** F-5 の失敗の形。error に、応答の body・asset の basename・path・token の断片が無い。欄は増えない。 */
function assertF5Error(r, work, second) {
  assert.equal(r.status, EXIT.FAIL, r.stderr);
  assert.equal(r.json.ok, false);
  assert.ok(Object.keys(r.json).every((key) => REL_KEYS.includes(key) && key !== 'url'), '欄が増えた: ' + Object.keys(r.json).join(','));
  assert.match(r.json.error, FAIL_FORM);
  assertNoF5Body(r);
  const banned = ['a.zip', second, 'leakmark', G.TOKENS.shaped.access.slice(4, 10), work, path.basename(work)];
  banned.forEach((s, i) => assert.ok(!r.json.error.includes(s), 'F-5 の error に asset の basename・path・token の断片がある（' + i + ' 番目）'));
}

const f5Args = (second, extra = []) => ['release', 'create', ...extra, '--assets', 'a.zip,' + second, ORG + '/repo', 'v1.0.0'];
const f5FailKind = (stage, second) => (stage === 'upload' ? 'upload:' + second : 'publish');

for (const [label, stage] of [['2 つ目の asset の添付', 'upload'], ['公開への更新', 'publish']]) {
  for (const [nameKind, second] of Object.entries(F5_SECOND)) {
    test('GU-25 部分失敗（' + label + 'が失敗、asset の名前は' + nameKind + '）: 終了 code 1、欄は増えず、error に basename・path・応答が無く、後始末は今回の draft だけ', async (t) => {
      const handler = (q) => (G.kindOf(q) === f5FailKind(stage, second) ? { status: 422, body: F5_BODY } : undefined);
      const { run, server, work } = await ghSetup(t, { handler, existing: f5Existing() });
      writeF5Assets(work, second);
      const r = await run(f5Args(second), { input: G.stdinOf(G.credentials()) });
      assertF5Error(r, work, second);
      const draftId = server.state.created[0];
      const k = kinds(server);
      assert.deepEqual(k.slice(0, 2), ['create', 'upload:a.zip']);
      assert.equal(server.state.created.length, 1, 'release の作成は 1 回');
      if (stage === 'upload') assert.ok(!k.includes('publish'), '公開への更新は 0 回');
      // 後始末（UQ-7）: 今回作った draft だけを、ちょうど 1 回 DELETE する。既存の release・tag は消さない。
      const deletes = mutating(server).filter((x) => x.method === 'DELETE');
      assert.equal(deletes.length, 1, '後始末の DELETE は 1 回');
      assert.equal(deletes[0].host, G.API_HOST);
      assert.equal(deletes[0].path.toLowerCase(), '/repos/' + ORG + '/repo/releases/' + draftId, '今回の draft 以外を消そうとした');
      assertAuth(deletes[0], G.TOKENS.shaped.access);
      assert.deepEqual(server.state.otherDeletes, [], 'tag・ほかの物を消そうとした');
      assert.ok(server.state.releases.has(77), '既存の release を消した');
      assert.equal(server.state.releases.get(77).tag_name, 'v0.9.0');
      assert.ok(!server.state.releases.has(draftId), '今回作った draft が残っている');
    });
  }
}

test('GU-25 F-5 の error は固定の文: HTTP status・asset の名前が違っても同じで、失敗した段と後始末の結果で変わる', async (t) => {
  const once = async ({ stage, second = 'b.zip', status = 422, cleanup = true }) => {
    const handler = (q) => {
      const kind = G.kindOf(q);
      if (kind === f5FailKind(stage, second)) return { status, body: F5_BODY };
      if (kind === 'delete' && !cleanup) return { status: 500, body: F5_BODY };
      return undefined;
    };
    const { run, server, work } = await ghSetup(t, { handler, existing: f5Existing() });
    writeF5Assets(work, second);
    const r = await run(f5Args(second), { input: G.stdinOf(G.credentials()) });
    assertF5Error(r, work, second);
    assert.ok(server.state.releases.has(77), '既存の release を消した');
    assert.deepEqual(server.state.otherDeletes, [], 'tag・ほかの物を消そうとした');
    return r.json.error;
  };
  const upload = await once({ stage: 'upload' });
  assert.equal(await once({ stage: 'upload', second: F5_SECOND['token を含む'], status: 500 }), upload, '添付の失敗の error が、HTTP status・asset の名前で変わった');
  const publish = await once({ stage: 'publish' });
  assert.equal(await once({ stage: 'publish', status: 503 }), publish, '公開への更新の失敗の error が、HTTP status で変わった');
  assert.notEqual(publish, upload, '失敗した段（添付／公開への更新）が error で区別できない');
  assert.notEqual(await once({ stage: 'upload', cleanup: false }), upload, '今回の draft を後始末できたかどうかが error で区別できない');
});

test('GU-25 部分失敗（明示の --draft、2 つ目の asset の添付が失敗）: 終了 code 1、その release を消さない', async (t) => {
  const handler = (q) => (G.kindOf(q) === 'upload:b.zip' ? { status: 422, body: F5_BODY } : undefined);
  const { run, server, work } = await ghSetup(t, { handler, existing: f5Existing() });
  writeAssets(work);
  const r = await run(f5Args('b.zip', ['--draft']), { input: G.stdinOf(G.credentials()) });
  assertF5Error(r, work, 'b.zip');
  const k = kinds(server);
  assert.deepEqual(k.slice(0, 2), ['create', 'upload:a.zip']);
  assert.equal(server.state.created.length, 1, 'release の作成は 1 回');
  assert.ok(!k.includes('publish'), '公開への更新は 0 回');
  assert.deepEqual(mutating(server).filter((x) => x.method === 'DELETE'), [], '明示の --draft の release を消そうとした');
  assert.deepEqual(server.state.otherDeletes, []);
  const left = server.state.releases.get(server.state.created[0]);
  assert.ok(left && left.draft === true, '明示の --draft の release は draft のまま残る');
  assert.ok(server.state.releases.has(77), '既存の release を消した');
});

test('GU-26 どの失敗でも gh・git を起動せず、環境変数の token で再試行しない', async (t) => {
  let reply = { status: 401, body: { message: 'Bad credentials' } };
  const { run, server, work } = await ghSetup(t, { handler: () => reply });
  const stub = G.makeStubBin(work);
  const env = { PATH: stub.PATH };
  const args = ['repo', 'create', ORG + '/x'];
  const relArgs = ['release', 'create', ORG + '/repo', 'v1'];
  assert.equal((await run(args, { env, input: G.stdinOf(G.credentials()) })).status, EXIT.FAIL);
  assert.equal((await run(relArgs, { env, input: G.stdinOf(G.credentials()) })).status, EXIT.FAIL);
  assert.equal(server.requests.length, 2, '失敗の後に再試行した');
  reply = { status: 404, body: { message: 'Not Found' } };
  assert.equal((await run(args, { env, input: G.stdinOf(G.credentials()) })).status, EXIT.FAIL);
  assert.equal((await run(args, { env, input: '' })).status, EXIT.ENV);
  assert.equal((await run(relArgs, { env, input: G.stdinOf(G.credentials({ expiresAt: null })) })).status, EXIT.FAIL);
  assert.equal((await run(args, { env, input: G.stdinOf(G.credentials({ features: [] })) })).status, EXIT.ENV);
  assert.equal(server.requests.length, 3);
  assert.ok(!fs.existsSync(stub.record), 'gh か git を起動した');
});

test('GU-27 upload_url が https://uploads.github.com で無ければ、その宛先へ送らずに終了 code 1', async (t) => {
  const tail = (rel) => '/repos/' + rel.owner + '/' + rel.repo + '/releases/' + rel.id + '/assets{?name,label}';
  const bases = ['https://uploads.example.invalid', 'http://uploads.github.com', 'https://api.github.com', 'https://uploads.github.com.example.invalid', 'https://uploads.github.com:8443'];
  for (const base of bases) {
    const { run, server, work } = await ghSetup(t, { uploadUrl: (rel) => base + tail(rel) });
    writeAssets(work);
    const r = await run(['release', 'create', '--assets', 'a.zip', ORG + '/repo', 'v1.0.0'], { input: G.stdinOf(G.credentials()) });
    assert.equal(r.status, EXIT.FAIL, base + ': ' + r.stderr);
    assert.equal(r.json.ok, false, base);
    assert.ok(kinds(server).includes('create'), base + ': release の作成の request が届いていない（upload_url を受け取っていない）');
    assert.deepEqual(fetches(r).filter((a) => a.url.startsWith(base + '/')).filter((a) => a.url.includes('/assets')), [], base + ' へ送ろうとした');
    assert.ok(!server.requests.some((q) => q.path.endsWith('/assets')), base + ': 添付の request が届いた');
    assert.ok(!kinds(server).includes('publish'), base + ': 公開した');
  }
});

// ---- 8.5 非露出 ----

for (const [kind, tokens] of Object.entries(G.TOKENS)) {
  test('GU-31 応答の message に token が入っていても伏せる（token は ' + kind + '）', async (t) => {
    const handler = () => ({ status: 403, body: { message: 'denied for ' + tokens.access + ' and ' + tokens.refresh } });
    const { run } = await ghSetup(t, { tokens, handler });
    for (const args of [['repo', 'create', ORG + '/x'], ['release', 'create', ORG + '/repo', 'v1']]) {
      const r = await run(args, { input: G.stdinOf(G.credentials({ tokens })) });
      assert.equal(r.status, EXIT.FAIL, r.stderr);
      assert.ok(r.json.error.includes('403'));
      assert.ok(r.json.error.includes('denied for'), '応答の message を伏せた上で error に残していない（5.7 の F-2・F-3）: ' + r.json.error);
      assert.ok(!r.json.error.includes(tokens.access) && !r.json.error.includes(tokens.refresh));
    }
  });

  test('GU-31 応答の message の切り詰めの境界に token が跨っても、断片を残さない（token は ' + kind + '）', async (t) => {
    // 切り詰めの位置を試験は知らないので、token の前の詰め物の長さを 5 文字刻みで動かし、どの位置の境界にも token を跨がせる。
    let message = '';
    const { run } = await ghSetup(t, { tokens, handler: () => ({ status: 403, body: { message } }) });
    const windows = (s, n = 6) => Array.from({ length: Math.max(0, s.length - n + 1) }, (_, i) => s.slice(i, i + n));
    const needles = [...windows(tokens.access), ...windows(tokens.refresh)];
    const input = G.stdinOf(G.credentials({ tokens }));
    for (const args of [['repo', 'create', ORG + '/x'], ['release', 'create', ORG + '/repo', 'v1']]) {
      for (let pad = 0; pad <= 520; pad += 5) {
        message = 'denied for ' + 'p'.repeat(pad) + ' ' + tokens.access + ' ' + tokens.refresh + ' tail';
        const r = await run(args, { input });
        assert.equal(r.status, EXIT.FAIL, r.stderr);
        assert.ok(r.json.error.includes('403'));
        const out = r.stdout + r.stderr;
        for (const w of needles) assert.ok(!out.includes(w), args[0] + ' / 詰め物 ' + pad + ' 文字: token の断片が出力にある');
      }
    }
  });

  test('GU-32 JSON で無い stdin の中身を、断片も出さない（token は ' + kind + '）', async (t) => {
    const { run, server } = await ghSetup(t, { tokens });
    const windows = (s, n = 6) => Array.from({ length: Math.max(0, s.length - n + 1) }, (_, i) => s.slice(i, i + n));
    const garbage = '<<' + tokens.access + '|zq9XkT-frag-marker-77|' + tokens.refresh + '>>';
    const truncated = '{"credentialRef":"github","credentials":{"accessToken":"' + tokens.access;
    for (const [input, needles] of [[garbage, windows(garbage)], [truncated, windows(tokens.access)]]) {
      const r = await run(['repo', 'create', ORG + '/x'], { input });
      assertNoCall(r, server, EXIT.ENV, 'JSON で無い stdin');
      const out = r.stdout + r.stderr;
      for (const w of needles) assert.ok(!out.includes(w), 'stdin の断片が出力にある');
    }
  });
}

test('GU-33 作業 dir・一時 dir の file に token が無い（成功と部分失敗の後）', async (t) => {
  const tokens = G.TOKENS.plain;
  let failUpload = false;
  const handler = (q) => (failUpload && G.kindOf(q) === 'upload:b.zip' ? { status: 422, body: { message: 'x' } } : undefined);
  const { run, work } = await ghSetup(t, { tokens, handler });
  writeAssets(work);
  const input = G.stdinOf(G.credentials({ tokens }));
  assert.equal((await run(['repo', 'create', ORG + '/x'], { input })).status, EXIT.OK);
  assert.equal((await run(['release', 'create', '--assets', 'a.zip,b.zip', ORG + '/repo', 'v1'], { input })).status, EXIT.OK);
  failUpload = true; // 部分失敗（2 つ目の asset の添付が失敗）を実際に起こす
  assert.equal((await run(['release', 'create', '--assets', 'a.zip,b.zip', ORG + '/repo', 'v2'], { input })).status, EXIT.FAIL);
  failUpload = false;
  assert.equal((await run(['repo', 'create', ORG + '/x'], { input: G.stdinOf(G.credentials({ tokens, expiresAt: null })) })).status, EXIT.FAIL);
  assert.deepEqual(G.scanFiles(work, [tokens.access, tokens.refresh]), []);
});

test('GU-34 別の host への redirect に Authorization を送らない', async (t) => {
  const other = await G.startOtherHost();
  t.after(() => other.close());
  const tokens = G.TOKENS.plain;
  let target = 'repo';
  const handler = (q) => (G.kindOf(q).split(':')[0] === target ? { status: 307, headers: { Location: other.url + q.path } } : undefined);
  const { run, server, work } = await ghSetup(t, { tokens, handler });
  writeAssets(work);
  const input = G.stdinOf(G.credentials({ tokens }));
  await run(['repo', 'create', ORG + '/x'], { input });
  for (target of ['create', 'upload']) await run(['release', 'create', '--draft', '--assets', 'a.zip', ORG + '/repo', 'v1'], { input });
  // 空振りの防止: redirect を返す元の request が、stdin の token で実際に届いている事（redirect を追うか否かは問わない）。
  const redirected = mutating(server).filter((q) => ['repo', 'create', 'upload'].includes(G.kindOf(q).split(':')[0]));
  const k = redirected.map(G.kindOf);
  assert.ok(k.includes('repo'), 'repo create の request が届いていない: ' + k.join(','));
  assert.ok(k.filter((x) => x === 'create').length >= 2, 'release の作成の request が届いていない: ' + k.join(','));
  assert.ok(k.includes('upload:a.zip'), 'asset の添付の request が届いていない: ' + k.join(','));
  for (const q of redirected) assertAuth(q, tokens.access);
  for (const kind of ['repo', 'create', 'upload']) {
    assert.ok(redirected.some((q) => G.kindOf(q).split(':')[0] === kind && q.status === 307), kind + ': 合成の server が redirect（307）を返していない');
  }
  for (const q of other.requests) {
    assert.equal(q.headers.authorization, undefined, '別の host へ Authorization を送った');
    const text = [q.url, JSON.stringify(q.headers), q.body.toString('latin1')].join(' ');
    assert.ok(!text.includes(tokens.access) && !text.includes(tokens.refresh), '別の host へ token を送った');
  }
});
