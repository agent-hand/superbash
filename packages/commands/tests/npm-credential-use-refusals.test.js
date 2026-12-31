'use strict';
// #108 npm publish の葉の独立試験（断る側・非露出）。成功の側は tests/npm-credential-use-http.test.js に在る。
// 葉が npm CLI を起こさず、登録済みの registry へ直接 HTTP を出す形（ADR 0002）を、loopback の合成 registry が受けた要求で確かめる。
// 出所: #106 docs/specs/npm-credential-use.md の 13.10・13.14・14.12、ADR 0002（npm は host の情報を使わない）。
// 期待にしていない事（決まっていない）:
//   - wire の body の細部、error の文言の全文（決まった接頭辞・語だけを見る）。
//   - lifecycle hook が文字列で無い値、publishConfig.tag の空の文字列。
// 製品が旧実装（npm CLI を起こす）の間は、多くの件が Red になる。期待を製品に合わせて弱めない。
// 実の registry・実の秘密・外部の network は使わない（127.0.0.1 だけ）。

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');
const { spawn } = require('node:child_process');

const { rmTmp } = require('./helpers/env');
const H = require('./helpers/publish');
const R = require('./helpers/npm-registry');
const { EXIT } = require('../src/lib/errors.ts');

const HOST_FILE_TOKEN = 'synthetic-host-npmrc-value-0002';
const HOST_ENV_TOKEN = 'synthetic-host-env-value-0003';
const HOST_NODE_AUTH = 'synthetic-host-node-auth-value-0004';
const STDIN_MARKER = 'stdin-marker-9c1d';
const RESPONSE_MARKER = 'response-marker-5b7e';
const ALLOWED_KEYS = ['ok', 'registry', 'target', 'targetKind', 'name', 'version', 'tag', 'access', 'dryRun', 'pingSkipped', 'error'];
const PKG = { name: 'example-pkg', version: '1.0.0' };
const DRY = [[], ['--dry-run']];
const NO_STDIN = Symbol('no-stdin');

async function setup(t, { handler } = {}) {
  const base = fs.realpathSync(H.makeTmp());
  const work = path.join(base, 'work');
  const record = path.join(base, 'record');
  const binDir = path.join(base, 'bin');
  for (const d of [work, record, binDir]) fs.mkdirSync(d, { recursive: true });
  R.makeCliRecorders(binDir, record);
  const { home } = H.makeFakeHome(base);
  const ctx = { base, work, record, home };
  ctx.A = await R.startRegistry({ handler: handler ? (rec) => handler(rec, ctx) : undefined });
  ctx.B = await R.startRegistry();
  t.after(async () => {
    await ctx.A.close();
    await ctx.B.close();
    rmTmp(base);
  });
  // host の雑音。どの件でも置く。宛先・認証・結果を変えてはならない。
  for (const f of [path.join(home, '.npmrc'), path.join(work, 'npmrc')]) {
    fs.writeFileSync(f, `registry=${ctx.B.url}\n//127.0.0.1:${ctx.B.port}/:_authToken=${HOST_FILE_TOKEN}\n//127.0.0.1:${ctx.A.port}/:_authToken=${HOST_FILE_TOKEN}\n`);
  }
  const env = H.baseEnv({
    home,
    bin: [binDir, path.dirname(process.execPath), '/usr/bin', '/bin'].join(':'),
    work,
    extra: { NPM_TOKEN: HOST_ENV_TOKEN, NODE_AUTH_TOKEN: HOST_NODE_AUTH },
  });
  ctx.env = env;
  /** input を渡さなければ登録先 A の資格情報。NO_STDIN なら stdin 無し。 */
  ctx.run = (args, { input } = {}) =>
    H.runPublish(['npm', 'publish', ...args], {
      env,
      cwd: work,
      input: input === NO_STDIN ? undefined : input === undefined ? R.stdinOf(R.privateCred(ctx.A.url)) : input,
    });
  return ctx;
}

function makeDir(ctx, pkg = PKG, dirName = 'pkg') {
  const dir = path.join(ctx.work, dirName);
  fs.mkdirSync(dir, { recursive: true });
  fs.writeFileSync(path.join(dir, 'package.json'), JSON.stringify(pkg));
  fs.writeFileSync(path.join(dir, 'index.js'), 'module.exports = 1;\n');
  return dir;
}

function makeTgz(ctx, pkg = PKG, name = 'pkg.tgz') {
  return R.makeTarball(path.join(ctx.work, name), { 'package/package.json': JSON.stringify(pkg), 'package/index.js': 'module.exports = 1;\n' });
}

const list = (reg) => reg.requests.map((x) => `${x.method} ${x.url}`).join(', ');

/** 非露出: stdout・stderr に登録済みの値・host の合成の値・追加の目印が無い。結果の JSON の key が既存の集合の外に無い。 */
function noLeak(r, label, extra = []) {
  const out = `${r.stdout}\n${r.stderr}`;
  for (const v of [R.TOKEN, HOST_FILE_TOKEN, HOST_ENV_TOKEN, HOST_NODE_AUTH, ...extra]) {
    assert.ok(!out.includes(v), `${label}: 出力に ${v.length <= 8 ? '短い合成の値' : v} が在る`);
  }
  if (r.json && typeof r.json === 'object' && !Array.isArray(r.json)) {
    for (const k of Object.keys(r.json)) assert.ok(ALLOWED_KEYS.includes(k), `${label}: 結果に新しい key ${k}`);
  }
}

/** 断り: 終了 code、ok が true で無い、A・B とも HTTP 0 件、外部 CLI の起動 0 件（K-42）、非露出。 */
function refusedHttp0(ctx, r, label, { exit = EXIT.FAIL, extra = [] } = {}) {
  assert.equal(r.status, exit, `${label}: 終了 code。stdout=${r.stdout.slice(0, 200)} stderr=${r.stderr.slice(0, 200)}`);
  if (r.json) assert.notEqual(r.json.ok, true, `${label}: ok`);
  assert.equal(ctx.A.requests.length, 0, `${label}: 登録先へ HTTP が出た: ${list(ctx.A)}`);
  assert.equal(ctx.B.requests.length, 0, `${label}: 別の registry へ HTTP が出た: ${list(ctx.B)}`);
  assert.deepEqual(R.readCliRecords(ctx.record), [], `${label}: 外部 CLI を起こした`);
  noLeak(r, label, extra);
}

/** HTTP を出した後の失敗の共通: 終了 code 1、ok:false、B は 0 件、外部 CLI の起動 0 件、非露出。 */
function failedHttp(ctx, r, label, extra = []) {
  assert.equal(r.status, EXIT.FAIL, `${label}: 終了 code。stdout=${r.stdout.slice(0, 200)} stderr=${r.stderr.slice(0, 200)}`);
  assert.equal(r.json && r.json.ok, false, `${label}: ok:false`);
  assert.equal(ctx.B.requests.length, 0, `${label}: 別の registry へ HTTP が出た: ${list(ctx.B)}`);
  assert.deepEqual(R.readCliRecords(ctx.record), [], `${label}: 外部 CLI を起こした`);
  noLeak(r, label, extra);
}

const isPing = (rec) => rec.method === 'GET' && rec.url.endsWith('-/ping');

// ---- 1. 資格情報の不足・不正 ----

const GRANULAR = { kind: 'granular', registry: 'https://registry.npmjs.org/', token: R.TOKEN, targetType: 'package', targetName: 'example-pkg', permission: 'read-write', expiresInDays: 30, expiresAt: null };
const BAD_CREDENTIALS = [
  ['stdin 無し（直接の使用）', () => NO_STDIN],
  ['stdin が空', () => ''],
  ['JSON で無い', () => `not json ${STDIN_MARKER}\n`],
  ['JSON の配列', (c) => JSON.stringify([{ credentialRef: 'npm', credentials: R.privateCred(c.A.url), note: STDIN_MARKER }]) + '\n'],
  ['credentialRef が gitea', (c) => R.stdinOf(R.privateCred(c.A.url), 'gitea')],
  ['credentials 無し', () => JSON.stringify({ credentialRef: 'npm', note: STDIN_MARKER }) + '\n'],
  ['kind が legacy', (c) => R.stdinOf(R.privateCred(c.A.url, { kind: 'legacy' }))],
  ['token が空', (c) => R.stdinOf(R.privateCred(c.A.url, { token: '' }))],
  ['token が数', (c) => R.stdinOf(R.privateCred(c.A.url, { token: 12345 }))],
  ['registry が URL で無い', () => R.stdinOf(R.privateCred('not a url'))],
  ['registry に userinfo', (c) => R.stdinOf(R.privateCred(`http://user:pw@127.0.0.1:${c.A.port}/`)), ['user:pw']],
  ['expiresAt の key が無い', (c) => {
    const cred = R.privateCred(c.A.url);
    delete cred.expiresAt;
    return R.stdinOf(cred);
  }],
  ['expiresAt が not-a-date', (c) => R.stdinOf(R.privateCred(c.A.url, { expiresAt: 'not-a-date' }))],
  ['expiresAt が 1 秒前', (c) => R.stdinOf(R.privateCred(c.A.url, { expiresAt: new Date(Date.now() - 1000).toISOString() }))],
  ['granular の expiresAt が null', () => R.stdinOf(GRANULAR)],
];

for (const [name, inputOf, extra = []] of BAD_CREDENTIALS) {
  test(`npm 拒否: 資格情報の不足・不正（${name}）は終了 code 1、HTTP 0 件、外部 CLI 0 件（K-07・K-33〜K-35・K-37・K-38・K-42）`, async (t) => {
    for (const dry of DRY) {
      const ctx = await setup(t);
      const r = await ctx.run([...dry, makeDir(ctx)], { input: inputOf(ctx) });
      refusedHttp0(ctx, r, `${name}${dry.length ? '・dry-run' : ''}`, { extra: [STDIN_MARKER, ...extra] });
    }
  });
}

// ---- 1b. granular の期限・権限・対象（K-03・K-04・K-06・3.10。13.10 の表で granular に残る期待） ----
// 断られる前提の件だけを置く。granular の registry は npmjs の固定の値だが、期待は HTTP 0 件で、合成の受け口 A・B と外部 CLI の記録で確かめる。

const granular = (over = {}) => ({ ...GRANULAR, expiresAt: new Date(Date.now() + 86_400_000).toISOString(), ...over });
const GRANULAR_CASES = [
  ['期限が 1 秒前（K-06）', () => ({ expiresAt: new Date(Date.now() - 1000).toISOString() }), PKG],
  ['permission が read-only（3.10）', () => ({ permission: 'read-only' }), PKG],
  ['permission が read（3.10）', () => ({ permission: 'read' }), PKG],
  ['permission が空（3.10）', () => ({ permission: '' }), PKG],
  ['permission が無い（3.10）', () => ({ permission: undefined }), PKG],
  ['package a の credential で b（K-04）', () => ({ targetType: 'package', targetName: 'a' }), { name: 'b', version: '1.0.0' }],
  ['package a の credential で @s/a（K-04）', () => ({ targetType: 'package', targetName: 'a' }), { name: '@s/a', version: '1.0.0' }],
  ['scope @s の credential で @s2/a（K-03）', () => ({ targetType: 'scope', targetName: '@s' }), { name: '@s2/a', version: '1.0.0' }],
  ['scope @s の credential で a（K-03）', () => ({ targetType: 'scope', targetName: '@s' }), { name: 'a', version: '1.0.0' }],
  ['scope @s の credential で @sx/a（前方一致の誤り。K-03）', () => ({ targetType: 'scope', targetName: '@s' }), { name: '@sx/a', version: '1.0.0' }],
  ['package の名前が無い（K-04）', () => ({ targetType: 'package', targetName: 'a' }), { version: '1.0.0' }],
];

for (const [name, overOf, pkg] of GRANULAR_CASES) {
  test(`npm 拒否: granular の ${name} は終了 code 1、HTTP 0 件、外部 CLI 0 件（K-42）`, async (t) => {
    for (const dry of DRY) {
      const ctx = await setup(t);
      const r = await ctx.run([...dry, makeDir(ctx, pkg)], { input: R.stdinOf(granular(overOf())) });
      refusedHttp0(ctx, r, `${name}${dry.length ? '・dry-run' : ''}`);
    }
  });
}

test('npm 拒否: granular で manifest を読めない tarball は終了 code 1、HTTP 0 件（K-04・K-42）', async (t) => {
  for (const dry of DRY) {
    const ctx = await setup(t);
    const tgz = path.join(ctx.work, 'broken.tgz');
    fs.writeFileSync(tgz, 'not a tarball');
    const r = await ctx.run([...dry, tgz], { input: R.stdinOf(granular({ targetName: 'a' })) });
    refusedHttp0(ctx, r, `読めない tarball${dry.length ? '・dry-run' : ''}`);
  }
});

// ---- 1c. stdin の上限（K-08）と、MCP の起動の印の在る stdin 無し（K-38。旧 K-10 の fail closed） ----

// 葉が上限で読取りを止めて終わると、試験の側の stdin の書込みが EPIPE になり得る。それは葉の正しい動きなので、
// この件だけ stdin の error を受ける起動を使う（H.runPublish は error を受けない。helper は変えない）。
function runBigStdin(ctx, args, input) {
  return new Promise((resolve) => {
    const child = spawn(process.execPath, [H.mainOf('npm'), 'publish', ...args], { env: ctx.env, cwd: ctx.work, stdio: ['pipe', 'pipe', 'pipe'] });
    child.stdin.on('error', () => {});
    child.stdin.end(input);
    let stdout = '';
    let stderr = '';
    child.stdout.on('data', (c) => (stdout += c));
    child.stderr.on('data', (c) => (stderr += c));
    child.on('close', (status) => {
      let json = null;
      try {
        json = JSON.parse(stdout);
      } catch {
        // JSON でない出力
      }
      resolve({ status, stdout, stderr, json });
    });
  });
}

test('npm 拒否: 上限（64 KiB）を超える stdin は使い方の誤り（終了 code 2）、HTTP 0 件、外部 CLI 0 件（K-08・K-42）', async (t) => {
  for (const dry of DRY) {
    const ctx = await setup(t);
    const input = JSON.stringify({ credentialRef: 'npm', credentials: R.privateCred(ctx.A.url), pad: 'x'.repeat(70_000) }) + '\n';
    const r = await runBigStdin(ctx, [...dry, makeDir(ctx)], input);
    refusedHttp0(ctx, r, `stdin が上限を超える${dry.length ? '・dry-run' : ''}`, { exit: EXIT.USAGE });
  }
});

// stdin の無い実行は、起動の印（env SUPERBASH_PROJECT_STATE）の有無・値に依らず断る（K-38）。印の無い件は 1 の「stdin 無し」に在る。
for (const [state, extraEnv] of [
  ['valid', { SUPERBASH_PROJECT_STATE: 'valid', SUPERBASH_PROJECT: 'synthetic-project-a' }],
  ['missing', { SUPERBASH_PROJECT_STATE: 'missing' }],
  ['invalid', { SUPERBASH_PROJECT_STATE: 'invalid' }],
]) {
  test(`npm 拒否: MCP の起動の印（${state}）が在っても、stdin 無し・不正な stdin は終了 code 1、HTTP 0 件。host の認証を使わない（K-38・K-07・K-42）`, async (t) => {
    for (const dry of DRY) {
      for (const [name, input] of [['stdin 無し', NO_STDIN], ['stdin が空', ''], ['JSON で無い', `not json ${STDIN_MARKER}\n`]]) {
        const ctx = await setup(t);
        Object.assign(ctx.env, extraEnv);
        const r = await ctx.run([...dry, makeDir(ctx)], { input });
        refusedHttp0(ctx, r, `${state}・${name}${dry.length ? '・dry-run' : ''}`, { extra: [STDIN_MARKER] });
      }
    }
  });
}

// ---- 2. 宛先の不一致 ----

test('npm 拒否: --registry が登録先と違えば終了 code 1、どちらの registry にも HTTP 0 件（K-36・K-51）', async (t) => {
  for (const dry of DRY) {
    const ctx = await setup(t);
    const r = await ctx.run([...dry, '--registry', ctx.B.url, makeDir(ctx)]);
    const label = `--registry${dry.length ? '・dry-run' : ''}`;
    refusedHttp0(ctx, r, label);
    assert.equal(r.json && r.json.ok, false, `${label}: ok:false`);
    assert.ok(typeof r.json.error === 'string' && r.json.error.length > 0, `${label}: error が空`);
  }
});

test('npm 拒否: publishConfig.registry が登録先と違えば終了 code 1、どちらの registry にも HTTP 0 件（K-36・K-51）', async (t) => {
  for (const dry of DRY) {
    const ctx = await setup(t);
    const r = await ctx.run([...dry, makeDir(ctx, { ...PKG, publishConfig: { registry: ctx.B.url } })]);
    refusedHttp0(ctx, r, `publishConfig.registry${dry.length ? '・dry-run' : ''}`);
  }
});

test('npm 拒否: publishConfig.registry に userinfo が在れば終了 code 1、HTTP 0 件、出力に userinfo が無い（K-36・K-51）', async (t) => {
  for (const dry of DRY) {
    const ctx = await setup(t);
    const r = await ctx.run([...dry, makeDir(ctx, { ...PKG, publishConfig: { registry: `http://user:pw@127.0.0.1:${ctx.A.port}/` } })]);
    refusedHttp0(ctx, r, `publishConfig.registry の userinfo${dry.length ? '・dry-run' : ''}`, { extra: ['user:pw'] });
  }
});

// ---- 3. 使い方の誤り ----

const USAGE = [
  ['--access secret', (dir) => ['--access', 'secret', dir]],
  ['--tag -x', (dir) => ['--tag', '-x', dir]],
  ['無い target', (dir) => [path.join(path.dirname(dir), 'no-such-target')]],
  ['--registry ftp://x/', (dir) => ['--registry', 'ftp://x/', dir]],
  ['--registry に userinfo', (dir) => ['--registry', 'http://u:p@127.0.0.1:1/', dir]],
];

for (const [name, argsOf] of USAGE) {
  test(`npm 拒否: 使い方の誤り（${name}）は終了 code 2 のまま、HTTP 0 件、外部 CLI 0 件（K-42）`, async (t) => {
    for (const dry of DRY) {
      const ctx = await setup(t);
      const r = await ctx.run([...dry, ...argsOf(makeDir(ctx))]);
      refusedHttp0(ctx, r, `${name}${dry.length ? '・dry-run' : ''}`, { exit: EXIT.USAGE });
    }
  });
}

// ---- 4. dir の lifecycle hook ----

for (const hook of ['prepublishOnly', 'prepack', 'prepare', 'postpack', 'publish', 'postpublish']) {
  test(`npm 拒否: scripts.${hook} が空で無い dir は断る。error に hook の名前と tarball の案内。HTTP 0 件（A-4・K-47・S3）`, async (t) => {
    for (const dry of DRY) {
      const ctx = await setup(t);
      const r = await ctx.run([...dry, makeDir(ctx, { ...PKG, scripts: { [hook]: 'node -e 0' } })]);
      const label = `${hook}${dry.length ? '・dry-run' : ''}`;
      refusedHttp0(ctx, r, label);
      assert.ok(r.json && typeof r.json.error === 'string', `${label}: error が無い: ${r.stdout}`);
      assert.ok(r.json.error.includes(hook), `${label}: error に hook の名前が無い: ${r.json.error}`);
      assert.match(r.json.error, /tarball|\.tgz/i, `${label}: error に tarball の案内が無い`);
    }
  });
}

// ---- 5. bundleDependencies ----

for (const [name, field] of [
  ["bundleDependencies: ['dep-a']", { bundleDependencies: ['dep-a'] }],
  ['bundleDependencies: true', { bundleDependencies: true }],
  ["bundledDependencies: ['dep-a']", { bundledDependencies: ['dep-a'] }],
]) {
  test(`npm 拒否: ${name} の dir は断る。error に field の名前と tarball の案内。HTTP 0 件（A-4・K-47・S4）`, async (t) => {
    for (const dry of DRY) {
      const ctx = await setup(t);
      const r = await ctx.run([...dry, makeDir(ctx, { ...PKG, ...field })]);
      const label = `${name}${dry.length ? '・dry-run' : ''}`;
      refusedHttp0(ctx, r, label);
      assert.ok(r.json && typeof r.json.error === 'string', `${label}: error が無い: ${r.stdout}`);
      assert.match(r.json.error, /bundled?Dependencies/, label);
      assert.match(r.json.error, /tarball|\.tgz/i, label);
    }
  });
}

// ---- 6. publishConfig の不正な値 ----

for (const [name, publishConfig] of [
  ['tag: 123', { tag: 123 }],
  ["access: 'secret'", { access: 'secret' }],
  ['access: 123', { access: 123 }],
]) {
  test(`npm 拒否: publishConfig の不正な値（${name}）は終了 code 1、HTTP 0 件（S2・A-14）`, async (t) => {
    for (const dry of DRY) {
      const ctx = await setup(t);
      const r = await ctx.run([...dry, makeDir(ctx, { ...PKG, publishConfig })]);
      refusedHttp0(ctx, r, `${name}${dry.length ? '・dry-run' : ''}`);
    }
  });
}

// ---- 7. ping の拒否 ----

for (const status of [401, 403]) {
  test(`npm 拒否: ping が ${status} なら終了 code 1。ping は 1 件だけ、Authorization 付きの要求と PUT は 0 件（K-53・K-42）`, async (t) => {
    for (const dry of DRY) {
      const ctx = await setup(t, { handler: (rec) => (isPing(rec) ? { status, body: {} } : undefined) });
      const r = await ctx.run([...dry, makeDir(ctx)]);
      const label = `ping ${status}${dry.length ? '・dry-run' : ''}`;
      failedHttp(ctx, r, label);
      assert.equal(ctx.A.pings().length, 1, `${label}: ping の件数: ${list(ctx.A)}`);
      assert.equal(ctx.A.withAuth().length, 0, `${label}: Authorization 付きの要求が出た`);
      assert.equal(ctx.A.puts().length, 0, `${label}: PUT が出た`);
    }
  });
}

// ---- 8. publish の拒否と非露出（dry-run 無し） ----

const echo = (rec) => ({
  status: 401,
  headers: { 'x-echo': `${rec.headers.authorization || ''} ${RESPONSE_MARKER}` },
  body: { error: `${rec.headers.authorization || ''} ${RESPONSE_MARKER}` },
});
const PUT_REFUSALS = [
  ['401', () => ({ status: 401, body: {} })],
  ['403', () => ({ status: 403, body: {} })],
  ['409', () => ({ status: 409, body: {} })],
  ['401 と www-authenticate: OTP', () => ({ status: 401, headers: { 'www-authenticate': 'OTP' }, body: {} })],
  ['401 と www-authenticate: otp', () => ({ status: 401, headers: { 'www-authenticate': 'otp' }, body: {} })],
  ['401 で Authorization と目印を応答へ写す', echo],
  ['401 で Authorization と目印を応答へ写す（長さ 3 の token）', echo, 'q~Z'],
];

for (const [name, respond, token] of PUT_REFUSALS) {
  test(`npm 拒否: PUT が ${name} なら終了 code 1。PUT は 1 件だけ（再試行なし）。応答の値を出力へ写さない（K-39・K-45・K-42）`, async (t) => {
    for (const kind of ['tarball', 'dir']) {
      const ctx = await setup(t, { handler: (rec) => (rec.method === 'PUT' ? respond(rec) : undefined) });
      const target = kind === 'dir' ? makeDir(ctx) : makeTgz(ctx);
      const input = token ? R.stdinOf(R.privateCred(ctx.A.url, { token })) : undefined;
      const r = await ctx.run([target], { input });
      const label = `PUT ${name}・${kind}`;
      failedHttp(ctx, r, label, [RESPONSE_MARKER, ...(token ? [token] : [])]);
      assert.ok(typeof r.json.error === 'string' && r.json.error.startsWith('npm publish が失敗: '), `${label}: error の接頭辞: ${r.json.error}`);
      assert.equal(ctx.A.puts().length, 1, `${label}: PUT の件数: ${list(ctx.A)}`);
      assert.equal(ctx.A.pings().length, 1, `${label}: ping の件数: ${list(ctx.A)}`);
    }
  });
}

// ---- 9. redirect を追わない（dry-run 無し） ----

test('npm 拒否: PUT の 307 が別の registry を指しても追わない。別の registry は 0 件、PUT は 1 件（K-46）', async (t) => {
  const ctx = await setup(t, { handler: (rec, c) => (rec.method === 'PUT' ? { status: 307, headers: { location: `${c.B.url}example-pkg` }, body: {} } : undefined) });
  const r = await ctx.run([makeTgz(ctx)]);
  failedHttp(ctx, r, 'PUT 307・別の registry');
  assert.equal(ctx.A.puts().length, 1, `PUT の件数: ${list(ctx.A)}`);
});

test('npm 拒否: PUT の 307 が同じ origin の別の path を指しても追わない。要求は ping 1 件と PUT 1 件だけ（K-46）', async (t) => {
  const ctx = await setup(t, { handler: (rec) => (rec.method === 'PUT' ? { status: 307, headers: { location: '/elsewhere/example-pkg' }, body: {} } : undefined) });
  const r = await ctx.run([makeTgz(ctx)]);
  failedHttp(ctx, r, 'PUT 307・同じ origin');
  assert.equal(ctx.A.requests.length, 2, `要求の件数: ${list(ctx.A)}`);
  assert.equal(ctx.A.pings().length, 1, list(ctx.A));
  assert.equal(ctx.A.puts().length, 1, list(ctx.A));
});

test('npm 拒否: ping の 302 が別の registry を指しても追わない。別の registry は 0 件、PUT は 0 件（K-46）', async (t) => {
  const ctx = await setup(t, { handler: (rec, c) => (isPing(rec) ? { status: 302, headers: { location: `${c.B.url}-/ping` }, body: {} } : undefined) });
  const r = await ctx.run([makeTgz(ctx)]);
  failedHttp(ctx, r, 'ping 302');
  assert.equal(ctx.A.puts().length, 0, `PUT が出た: ${list(ctx.A)}`);
});
