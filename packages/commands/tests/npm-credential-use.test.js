'use strict';
// #108 npm publish が、登録済みの資格情報（Server が stdin の 1 行の JSON で渡す）を使う事の独立試験。
// 仕様: #106 docs/specs/npm-credential-use.md の固定の第 3 版（5a86354。419beaf・ce48f5e で書き、5a86354 との差分を照合した）のうち、【決定】と個別の仕様（9.1）の範囲だけ。
// 第 4 版（fa829c0。統合 7849731。Board の指示 bb-e8go7d）で確定した範囲だけを補正した:
//   K-10: MCP の起動は env SUPERBASH_PROJECT_STATE が在る事で識別する（値では判定しない。3.2）。その時は stdin の不足・不正で fail closed。
//         env の無い直接の CLI は既存の処理（host の npm の設定）を維持する（対照）。
//   K-08b・K-09: 他の registry を指す実行は、終了 code 1 で断り、npm を 1 度も起動しない（3.7、4.2）。
//   既存の他の registry への publish を MCP の経路でどう残すか（3.7 の【共通】routing）は未決なので、その期待は書かない。
//   既存の入出力・終了 code の維持、stdin の合成 credential、期限・権限・対象の検査、不正の拒否、
//   npmjs 固定の credential を他の registry へ送らない、host の認証へ fallback しない、
//   一時の設定の隔離と消去、秘密の非露出、dry-run も同じ検査、2FA の要求を成功にしない。
// 統合の受入へ分けた事（試験の条件にしない。仕様 9.2・9.3）: 対象の解決（U-2。#96）、
//   登録済みの経路と既存の他の registry の経路の振り分け（U-1 の routing）、実の registry の動作。
// U-8 の【決定】: 既存の結果の JSON の形と終了 code（0・1・2・4）を保つ。新しい key `code`・識別子は結果に無い（K-18）。
// 偽の npm（PATH の先の stub）と合成の値だけを使う。実在の registry・実の秘密は使わない。

const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');

const { EXIT } = require('../src/lib/errors.ts');
const { rmTmp } = require('./helpers/env');
const H = require('./helpers/publish');

// 葉は試験の process の umask を引き継ぐ。umask が 077 の環境では、設定の file の mode の誤り（0644 など）が
// 隠れるので、022 に固定する（node --test は file ごとに別の process なので、他の試験には及ばない）。
process.umask(0o022);

const NPMJS = 'https://registry.npmjs.org/';
const OTHER_REGISTRY = 'http://other.example.invalid:4873/';
// 合成の値。redactor の「形による伏せ」（npm_… など）に当たらない形にして、値の登録による伏せを確かめる。
const TOKEN = 'synthetic-registered-credential-value-0001';
const HOST_FILE_TOKEN = 'synthetic-host-npmrc-value-0002';
const HOST_ENV_TOKEN = 'synthetic-host-env-value-0003';
const HOST_NODE_AUTH = 'synthetic-host-node-auth-value-0004';
const PKG_FILE_TOKEN = 'synthetic-package-npmrc-value-0005';
const CREDENTIAL_REF = 'npm'; // #101 の登録の宣言と同じ値（仕様 3.2、U-10 の【解決】）

// 対象を指す実行引数は足さない（第 4 版 3.2・3.3。Server は対象を解決しない）。空の配列のままで、argv は変わらない。
const targetArgs = (_targetName) => [];

const sha = (s) => crypto.createHash('sha256').update(s).digest('hex');

// 偽の npm。argv・cwd・env（FAKE_ で始まる物を除く全部）と、利用者設定の file の様子を FAKE_RECORD に書く。
// 設定の file の Token の値そのものは記録しない。合成の値の hash（FAKE_EXPECT_SHA256）と一致したかだけを書く。
// 設定の file は、argv の --userconfig（= 付きも）、無ければ env の npm_config_userconfig（大小を区別しない）で探す。
const STUB = String.raw`#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const args = process.argv.slice(2);
const env = process.env;
const kind = args[0] === 'ping' ? 'ping' : 'publish';
const sha = (s) => crypto.createHash('sha256').update(s).digest('hex');
function opt(name) {
  for (let i = 0; i < args.length; i++) {
    if (args[i] === '--' + name) return args[i + 1];
    if (args[i].startsWith('--' + name + '=')) return args[i].slice(name.length + 3);
  }
  return undefined;
}
const envKey = Object.keys(env).find((k) => k.toLowerCase() === 'npm_config_userconfig');
const fromArg = opt('userconfig');
const userconfig = fromArg !== undefined ? fromArg : envKey ? env[envKey] : null;
const config = { path: userconfig, exists: false, hasAuth: false, authKeys: [], tokenMatch: false, fileMode: null };
let token = null;
if (userconfig) {
  try {
    const text = fs.readFileSync(userconfig, 'utf8');
    config.exists = true;
    config.fileMode = fs.statSync(userconfig).mode & 0o777;
    for (const line of text.split('\n')) {
      const m = /^\s*(\S*?):_authToken\s*=\s*(.*?)\s*$/.exec(line);
      if (!m) continue;
      config.hasAuth = true;
      config.authKeys.push(m[1]);
      const v = m[2].replace(/^"(.*)"$/, '$1');
      if (sha(v) === env.FAKE_EXPECT_SHA256) {
        config.tokenMatch = true;
        token = v;
      }
    }
  } catch {
    // 読めない file は exists:false のまま
  }
}
if (env.FAKE_RECORD) {
  const keep = Object.fromEntries(Object.entries(env).filter(([k]) => !k.startsWith('FAKE_')));
  fs.writeFileSync(
    path.join(env.FAKE_RECORD, 'npm-' + process.pid + '.' + kind + '.json'),
    JSON.stringify({ kind, args, cwd: process.cwd(), env: keep, config }),
  );
}
if (kind === 'ping') process.exit(Number(env.FAKE_PING_EXIT || 0));
// 失敗の出力に、受け取った Token が混ざる場合（形で伏せられる _authToken= の行と、裸の値の両方）。
if (env.FAKE_LEAK && token) process.stderr.write('npm error 401 //registry.npmjs.org/:_authToken=' + token + ' rejected ' + token + '\n');
if (env.FAKE_STDERR) process.stderr.write(env.FAKE_STDERR + '\n');
if (env.FAKE_STDOUT) process.stdout.write(env.FAKE_STDOUT + '\n');
process.exit(Number(env.FAKE_EXIT || 0));
`;

function setup(t, extra = {}) {
  const base = fs.realpathSync(H.makeTmp());
  t.after(() => rmTmp(base));
  const work = path.join(base, 'work');
  const record = path.join(base, 'record');
  const tmp = path.join(base, 'tmp');
  for (const d of [work, record, tmp]) fs.mkdirSync(d, { recursive: true });
  const binDir = path.join(base, 'bin');
  const PATH = H.makeFakeBin(binDir, ['npm']);
  fs.writeFileSync(path.join(binDir, 'npm'), STUB);
  fs.chmodSync(path.join(binDir, 'npm'), 0o755);
  const { home } = H.makeFakeHome(base);
  // host の認証（偽）。葉がこれらへ fallback しない事を確かめるため、どの試験でも置く。
  const hostFiles = [path.join(home, '.npmrc'), path.join(work, 'npmrc')];
  for (const f of hostFiles) fs.writeFileSync(f, `//registry.npmjs.org/:_authToken=${HOST_FILE_TOKEN}\n`);
  const env = H.baseEnv({
    home,
    bin: PATH,
    work,
    extra: {
      TMPDIR: tmp,
      NPM_TOKEN: HOST_ENV_TOKEN,
      NODE_AUTH_TOKEN: HOST_NODE_AUTH,
      FAKE_RECORD: record,
      FAKE_EXPECT_SHA256: sha(TOKEN),
      ...extra,
    },
  });
  const run = (args, { input, env: more = {} } = {}) => H.runPublish(args, { env: { ...env, ...more }, cwd: work, input });
  return { base, work, record, tmp, home, hostFiles, env, run };
}

function makePackage(ctx, pkg, dirName = 'pkg') {
  const dir = path.join(ctx.work, dirName);
  fs.mkdirSync(dir, { recursive: true });
  fs.writeFileSync(path.join(dir, 'package.json'), JSON.stringify(pkg));
  return dir;
}

const DAY = 86_400_000;
const cred = (over = {}) => ({
  kind: 'granular',
  registry: NPMJS,
  token: TOKEN,
  targetType: 'package',
  targetName: 'example-pkg',
  permission: 'read-write',
  expiresInDays: 30,
  expiresAt: new Date(Date.now() + 30 * DAY).toISOString(),
  ...over,
});
const stdinOf = (credentials, credentialRef = CREDENTIAL_REF) => JSON.stringify({ credentialRef, credentials }) + '\n';

const readKind = (dir, kind) =>
  fs
    .readdirSync(dir)
    .filter((f) => f.endsWith(`.${kind}.json`))
    .map((f) => JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8')));
const publishes = (ctx) => readKind(ctx.record, 'publish');
const pings = (ctx) => readKind(ctx.record, 'ping');
/** npm の argv の --registry の値（`--registry <値>` と `--registry=<値>` の両方の形）。 */
const registryArgs = (args) => args.flatMap((a, i) => (a === '--registry' ? [String(args[i + 1])] : a.startsWith('--registry=') ? [a.slice('--registry='.length)] : []));

/** dir の下の全部の file から needle を探し、見つかった path を返す。 */
function findInTree(dir, needle) {
  const hits = [];
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) hits.push(...findInTree(p, needle));
    else if (e.isFile() && fs.readFileSync(p).includes(needle)) hits.push(p);
  }
  return hits;
}

/** 葉の出力と、試験の置き場の全部（偽の npm の記録・偽の HOME・package の dir・一時の置き場）に Token が無い。 */
function noLeak(ctx, r, label) {
  assert.ok(!r.stdout.includes(TOKEN), `${label}: stdout に Token がある`);
  assert.ok(!r.stderr.includes(TOKEN), `${label}: stderr に Token がある`);
  assert.deepEqual(findInTree(ctx.base, TOKEN), [], `${label}: file に Token が残っている`);
}

/** host の認証の file が、実行の前のままである。 */
function hostUntouched(ctx, label) {
  for (const f of ctx.hostFiles) {
    assert.equal(fs.readFileSync(f, 'utf8'), `//registry.npmjs.org/:_authToken=${HOST_FILE_TOKEN}\n`, `${label}: host の設定を書き換えた: ${f}`);
  }
}

/** 偽の npm の 1 回の起動が、host の認証から隔離されている（argv・env に Token も host の認証も無い）。 */
function isolated(ctx, rec, label) {
  const seen = JSON.stringify({ args: rec.args, env: rec.env });
  assert.ok(!seen.includes(TOKEN), `${label}: npm の argv か env に Token がある`);
  for (const v of [HOST_FILE_TOKEN, HOST_ENV_TOKEN, HOST_NODE_AUTH]) assert.ok(!seen.includes(v), `${label}: npm の argv か env に host の認証の値がある`);
  assert.ok(!('NPM_TOKEN' in rec.env), `${label}: NPM_TOKEN が npm へ渡った`);
  assert.ok(!('NODE_AUTH_TOKEN' in rec.env), `${label}: NODE_AUTH_TOKEN が npm へ渡った`);
  for (const f of ctx.hostFiles) {
    assert.notEqual(rec.config.path, f, `${label}: npm が host の設定 file を使う`);
    assert.ok(!seen.includes(f), `${label}: npm の argv か env が host の設定 file を指す`);
  }
}

// 既存の結果の JSON の key（仕様 2.1 の成功・失敗の形）。U-8 の【決定】: これ以外の key（`code` など）を結果へ足さない（K-18）。
const RESULT_KEYS = new Set(['ok', 'registry', 'target', 'targetKind', 'name', 'version', 'tag', 'access', 'dryRun', 'pingSkipped', 'error']);
/** 終了 code が既存の 0・1・2・4 のどれかで、結果の JSON に新しい key・識別子が無い。 */
function noNewKeys(r, label) {
  assert.ok([0, EXIT.FAIL, EXIT.USAGE, EXIT.ENV].includes(r.status), `${label}: 終了 code が既存の物で無い: ${r.status}`);
  if (!r.json) return;
  assert.ok(!('code' in r.json), `${label}: 結果の JSON に新しい key code がある`);
  const added = Object.keys(r.json).filter((k) => !RESULT_KEYS.has(k));
  assert.deepEqual(added, [], `${label}: 結果の JSON に既存に無い key がある`);
}

/** 登録済みの資格情報が、隔離した一時の設定で npm publish へ渡り、終了の後に消えている。publish の記録を返す。 */
function delivered(ctx, r, label) {
  const recs = publishes(ctx);
  assert.equal(recs.length, 1, `${label}: npm publish の起動は 1 回`);
  const [rec] = recs;
  assert.equal(rec.config.exists, true, `${label}: npm が読む利用者設定の file がある`);
  assert.equal(rec.config.tokenMatch, true, `${label}: 利用者設定の Token が stdin の合成の値と一致する`);
  assert.deepEqual(rec.config.authKeys, ['//registry.npmjs.org/'], `${label}: Token は固定の registry にだけ結び付く`);
  assert.equal(rec.config.fileMode & 0o077, 0, `${label}: 設定の file は所有者だけが読める`);
  // 3.7 の【決定】: 登録済みの資格情報の利用は npmjs に固定する。npm publish へ registry を明示して渡す事を確かめる（引数が無い時も落とす）。
  const regs = registryArgs(rec.args);
  assert.ok(regs.length >= 1, `${label}: npm publish へ --registry を明示して渡していない`);
  for (const reg of regs) assert.equal(reg.replace(/\/+$/, ''), NPMJS.replace(/\/+$/, ''), `${label}: npm へ渡す registry は固定の registry`);
  isolated(ctx, rec, label);
  assert.equal(fs.existsSync(rec.config.path), false, `${label}: 一時の設定の file が終了の後に残っている`);
  assert.deepEqual(fs.readdirSync(ctx.tmp), [], `${label}: 一時の置き場に物が残っている`);
  for (const p of pings(ctx)) {
    isolated(ctx, p, `${label}（ping）`);
    // 3.6: npm ping には Token を渡さない（_authToken の無い設定で起動する）。
    assert.equal(p.config.hasAuth, false, `${label}（ping）: npm ping の設定に _authToken がある`);
    assert.equal(p.config.tokenMatch, false, `${label}（ping）: npm ping の設定に Token がある`);
  }
  hostUntouched(ctx, label);
  noLeak(ctx, r, label);
  noNewKeys(r, label);
  return rec;
}

/** 断られる: 成功を返さず、npm publish を 1 度も起動せず、Token をどこにも出さない。 */
function refused(ctx, r, label, { noPing = false, exit = noPing ? EXIT.FAIL : undefined } = {}) {
  assert.notEqual(r.status, 0, `${label}: 成功の終了 code を返した`);
  // 仕様 4.2: 3.5 の検査で断る時は、既存の失敗の終了 code 1。
  if (exit !== undefined) assert.equal(r.status, exit, `${label}: 終了 code が期待と違う`);
  if (r.json) assert.notEqual(r.json.ok, true, `${label}: ok:true を返した`);
  assert.equal(publishes(ctx).length, 0, `${label}: npm publish を起動した`);
  // noPing: 仕様 3.5 の検査（不正・期限・権限・対象）に通らない時は、npm ping も起動しない。
  if (noPing) assert.equal(pings(ctx).length, 0, `${label}: npm ping を起動した`);
  for (const p of pings(ctx)) isolated(ctx, p, `${label}（ping）`);
  assert.deepEqual(fs.readdirSync(ctx.tmp), [], `${label}: 一時の置き場に物が残っている`);
  hostUntouched(ctx, label);
  noLeak(ctx, r, label);
  // U-8（K-18）: 他の確かめの後に見る（新しい key だけが理由の失敗を、他の失敗と分けて読めるようにする）。
  noNewKeys(r, label);
}

// ---- 成功（E2） ----

test('npm credential use: package の credential で publish する。Token は隔離した一時の設定だけで渡り、終了の後に消える（K-01・K-10・K-15・K-16）', async (t) => {
  const ctx = setup(t);
  const dir = makePackage(ctx, { name: 'example-pkg', version: '1.2.3' });
  const r = await ctx.run(['npm', 'publish', ...targetArgs('example-pkg'), dir], { input: stdinOf(cred()) });
  assert.equal(r.status, 0, r.stderr);
  // 既存の出力の項目は保つ（項目が足される事は妨げない）。
  assert.equal(r.json.ok, true);
  assert.equal(r.json.target, dir);
  assert.equal(r.json.targetKind, 'dir');
  assert.equal(r.json.name, 'example-pkg');
  assert.equal(r.json.version, '1.2.3');
  assert.equal(r.json.tag, null);
  assert.equal(r.json.access, null);
  assert.equal(r.json.dryRun, false);
  const rec = delivered(ctx, r, 'package');
  assert.deepEqual(rec.args.slice(0, 2), ['publish', dir]);
  assert.ok(rec.args.includes('--json'));
  assert.equal(rec.cwd, dir);
});

test('npm credential use: scope の credential で、その scope の package を publish する（K-02）', async (t) => {
  const ctx = setup(t);
  const dir = makePackage(ctx, { name: '@s/a', version: '0.0.1' });
  const r = await ctx.run(['npm', 'publish', ...targetArgs('@s'), dir], { input: stdinOf(cred({ targetType: 'scope', targetName: '@s' })) });
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.json.ok, true);
  assert.equal(r.json.name, '@s/a');
  const rec = delivered(ctx, r, 'scope');
  // K-02: 既存の scope の registry の引数も付く（値は固定の registry）。
  const scoped = rec.args.filter((a) => a.startsWith('--@s:registry='));
  assert.equal(scoped.length, 1, 'scope: npm の argv に --@s:registry= が無い');
  assert.equal(scoped[0].slice('--@s:registry='.length).replace(/\/+$/, ''), NPMJS.replace(/\/+$/, ''), 'scope: --@s:registry= が固定の registry で無い');
});

// package の dir に .npmrc（同じ registry の別の合成の値）がある配置。偽の npm で確かめられる事だけを見る:
// 登録済みの Token は一時の利用者設定だけで渡る、package の .npmrc を書き換えない、その値を npm の argv・env に載せない。
// 実の npm が project の .npmrc と --userconfig のどちらを使うか（U-3 の (b)）は、偽の npm では確かめられず、この試験は優先の順を証明しない。
// 実の npm の証拠は #111 の引継ぎ（PR #133 head 1b0ce08 の docs/handoff-111-npm-use.md）の引用だけで、ここでは取り直していない:
//   npm 11.13.0・@npmcli/config 10.8.1 で、cwd が package の dir の時は project の .npmrc が --userconfig の値を上書きし、
//   --prefix を一時の dir に向けた時は --userconfig の値が使われた（合成の値、network なし）。
test('npm credential use: package の dir に .npmrc があっても、Token は一時の設定だけで渡り、package の .npmrc は変わらない（3.6。npm の優先の順は未検証）', async (t) => {
  for (const extra of [[], ['--dry-run']]) {
    const label = `package の .npmrc${extra.length ? '（dry-run）' : ''}`;
    const ctx = setup(t);
    const dir = makePackage(ctx, { name: 'example-pkg', version: '1.2.3' });
    const pkgRc = path.join(dir, '.npmrc');
    const pkgRcText = `//registry.npmjs.org/:_authToken=${PKG_FILE_TOKEN}\n`;
    fs.writeFileSync(pkgRc, pkgRcText);
    const r = await ctx.run(['npm', 'publish', ...extra, ...targetArgs('example-pkg'), dir], { input: stdinOf(cred()) });
    assert.equal(r.status, 0, r.stderr);
    assert.equal(r.json.ok, true);
    const rec = delivered(ctx, r, label);
    assert.notEqual(rec.config.path, pkgRc, `${label}: npm の利用者設定が package の .npmrc を指す`);
    assert.equal(fs.readFileSync(pkgRc, 'utf8'), pkgRcText, `${label}: package の .npmrc を書き換えた`);
    for (const x of [...publishes(ctx), ...pings(ctx)]) {
      assert.ok(!JSON.stringify({ args: x.args, env: x.env }).includes(PKG_FILE_TOKEN), `${label}: npm の argv か env に package の .npmrc の値がある`);
    }
    assert.ok(!(r.stdout + r.stderr).includes(PKG_FILE_TOKEN), `${label}: 出力に package の .npmrc の値がある`);
  }
});

test('npm credential use: --tag・--access・--dry-run は現行と同じ argv で渡り、dry-run も同じ検査を通る（K-14・K-17）', async (t) => {
  const ctx = setup(t);
  const dir = makePackage(ctx, { name: 'example-pkg', version: '1.2.3' });
  const r = await ctx.run(['npm', 'publish', '--tag', 'next', '--access', 'public', '--dry-run', ...targetArgs('example-pkg'), dir], { input: stdinOf(cred()) });
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.json.ok, true);
  assert.equal(r.json.tag, 'next');
  assert.equal(r.json.access, 'public');
  assert.equal(r.json.dryRun, true);
  const rec = delivered(ctx, r, 'dry-run');
  const i = rec.args.indexOf('--tag');
  assert.deepEqual(rec.args.slice(i, i + 5), ['--tag', 'next', '--access', 'public', '--dry-run']);
});

// ---- 拒否（E3） ----

test('npm credential use: stdin に渡された資格情報が空・不正な時は、host の認証へ fallback せず、npm publish を起動しない（K-07・K-10）', async (t) => {
  const MARK = 'stdin-content-marker-7c1d';
  const cases = [
    ['stdin が空', ''],
    ['JSON で無い', `${MARK} not json\n`],
    ['JSON の object で無い', `["${MARK}"]\n`],
    ['2 行', stdinOf(cred()) + stdinOf(cred())],
    ['credentialRef が違う', stdinOf(cred(), 'gitea')],
    ['credentialRef が無い', JSON.stringify({ credentials: cred() }) + '\n'],
    ['credentials が無い', JSON.stringify({ credentialRef: CREDENTIAL_REF }) + '\n'],
    ['kind が違う', stdinOf(cred({ kind: 'legacy' }))],
    ['registry が違う', stdinOf(cred({ registry: OTHER_REGISTRY }))],
    ['token が空', stdinOf(cred({ token: '' }))],
    ['token が文字列で無い', stdinOf(cred({ token: 12345678 }))],
    ['targetType が違う', stdinOf(cred({ targetType: 'org' }))],
    ['expiresAt が無い', stdinOf(cred({ expiresAt: undefined }))],
    ['expiresAt が読めない', stdinOf(cred({ expiresAt: 'not-a-date' }))],
  ];
  for (const extra of [[], ['--dry-run']]) {
    for (const [name, input] of cases) {
      const label = `${name}${extra.length ? '（dry-run）' : ''}`;
      const ctx = setup(t);
      const dir = makePackage(ctx, { name: 'example-pkg', version: '1.0.0' });
      const r = await ctx.run(['npm', 'publish', ...extra, ...targetArgs('example-pkg'), dir], { input });
      refused(ctx, r, label, { noPing: true });
      assert.ok(!(r.stdout + r.stderr).includes(MARK), `${label}: 出力に stdin の内容がある`);
    }
  }
});

test('npm credential use: 上限（64 KiB）を超える stdin は使い方の誤りで、npm を起動しない（K-08）', async (t) => {
  for (const extra of [[], ['--dry-run']]) {
    const label = `stdin が上限を超える${extra.length ? '（dry-run）' : ''}`;
    const ctx = setup(t);
    const dir = makePackage(ctx, { name: 'example-pkg', version: '1.0.0' });
    const input = JSON.stringify({ credentialRef: CREDENTIAL_REF, credentials: cred(), pad: 'x'.repeat(70_000) }) + '\n';
    const r = await ctx.run(['npm', 'publish', ...extra, ...targetArgs('example-pkg'), dir], { input });
    refused(ctx, r, label, { noPing: true, exit: EXIT.USAGE });
  }
});

// ---- MCP の起動の印（第 4 版 3.2。K-10） ----
// Server（MCP）から起こされた事は、env SUPERBASH_PROJECT_STATE が在る事で識別する。値では判定しない（valid・missing・invalid のどれでも MCP の経路）。
// 区別の手段が決まったので、第 3 版の時の「stdin の無い実行」の件（印の無い起動で拒否を期待していた）を、印の在る起動へ直した。期待（fail closed）は弱めていない。
const MCP_STATES = [
  ['valid', { SUPERBASH_PROJECT_STATE: 'valid', SUPERBASH_PROJECT: 'synthetic-project-a' }],
  ['missing', { SUPERBASH_PROJECT_STATE: 'missing' }],
  ['invalid', { SUPERBASH_PROJECT_STATE: 'invalid' }],
];

// 【Red の見込み】#111 の code c6797c4 の packages/commands/src/npm に、この env の語は無い（仕様 11.1 の記述）。
// stdin の無い起動を host の npm の設定の経路として扱うなら、この件は落ちる。
test('npm credential use: MCP の起動の印が在る時（値は valid・missing・invalid）、stdin の無い実行は fail closed で、npm を起動しない（K-10。3.2）', async (t) => {
  for (const [state, mcpEnv] of MCP_STATES) {
    for (const extra of [[], ['--dry-run']]) {
      const label = `印 ${state}・stdin が無い${extra.length ? '（dry-run）' : ''}`;
      const ctx = setup(t, mcpEnv);
      const dir = makePackage(ctx, { name: 'example-pkg', version: '1.0.0' });
      const r = await ctx.run(['npm', 'publish', ...extra, ...targetArgs('example-pkg'), dir], { input: undefined });
      // 4.2: stdin が無い時は終了 code 1。ping も publish も起動しない（host の認証へ fallback しない）。
      refused(ctx, r, label, { noPing: true });
    }
  }
});

test('npm credential use: MCP の起動の印が在る時（値は valid・missing・invalid）、stdin の資格情報が不正なら fail closed で、npm を起動しない（K-07・K-10。3.2）', async (t) => {
  const MARK = 'stdin-content-marker-9e2a';
  const cases = [
    ['stdin が空', ''],
    ['JSON で無い', `${MARK} not json\n`],
    ['credentialRef が違う', stdinOf(cred(), 'gitea')],
    ['credentials が無い', JSON.stringify({ credentialRef: CREDENTIAL_REF }) + '\n'],
    ['token が空', stdinOf(cred({ token: '' }))],
    ['期限が過ぎている', stdinOf(cred({ expiresAt: new Date(Date.now() - 1000).toISOString() }))],
  ];
  for (const [state, mcpEnv] of MCP_STATES) {
    for (const extra of [[], ['--dry-run']]) {
      for (const [name, input] of cases) {
        const label = `印 ${state}・${name}${extra.length ? '（dry-run）' : ''}`;
        const ctx = setup(t, mcpEnv);
        const dir = makePackage(ctx, { name: 'example-pkg', version: '1.0.0' });
        const r = await ctx.run(['npm', 'publish', ...extra, ...targetArgs('example-pkg'), dir], { input });
        refused(ctx, r, label, { noPing: true });
        assert.ok(!(r.stdout + r.stderr).includes(MARK), `${label}: 出力に stdin の内容がある`);
      }
    }
  }
});

test('npm credential use: MCP の起動の印（valid）が在り、stdin の資格情報が正しい時は、隔離した一時の設定で publish する（K-01・K-10。3.2）', async (t) => {
  const ctx = setup(t, MCP_STATES[0][1]);
  const dir = makePackage(ctx, { name: 'example-pkg', version: '1.2.3' });
  const r = await ctx.run(['npm', 'publish', ...targetArgs('example-pkg'), dir], { input: stdinOf(cred()) });
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.json.ok, true);
  delivered(ctx, r, '印 valid・正しい stdin');
});

// 対照: 印の無い直接の CLI は、既存の処理（host の npm の設定を使う現行の動き。仕様 2 章・3.2）のままである。
// 登録済みの経路の拒否を、印の無い起動へ広げていない事を確かめる（既存の publish.test.js の経路と同じ形）。
test('npm credential use: 対照。MCP の起動の印が無い直接の CLI は、stdin が無くても既存の動き（host の npm の設定）のまま publish する（3.2）', async (t) => {
  for (const extra of [[], ['--dry-run']]) {
    const label = `印が無い・stdin が無い${extra.length ? '（dry-run）' : ''}`;
    const ctx = setup(t);
    assert.ok(!('SUPERBASH_PROJECT_STATE' in ctx.env), `${label}: 試験の環境に印がある`);
    const dir = makePackage(ctx, { name: 'example-pkg', version: '1.0.0' });
    const r = await ctx.run(['npm', 'publish', ...extra, ...targetArgs('example-pkg'), dir], { input: undefined });
    assert.equal(r.status, 0, `${label}: ${r.stderr}`);
    assert.ok(r.json, `${label}: stdout が JSON でない: ${r.stdout}`);
    assert.equal(r.json.ok, true, `${label}: ok:true で無い`);
    assert.equal(r.json.dryRun, extra.length > 0, label);
    const recs = publishes(ctx);
    assert.equal(recs.length, 1, `${label}: npm publish の起動は 1 回`);
    const [rec] = recs;
    // 既存の動き: --registry を渡さず、npm 自身の設定のままにする。葉の一時の設定は作らない。
    assert.deepEqual(registryArgs(rec.args), [], `${label}: npm へ --registry を渡した`);
    assert.ok(!rec.args.some((a) => a === '--userconfig' || a.startsWith('--userconfig=')), `${label}: npm へ --userconfig を渡した`);
    assert.equal(rec.config.path, path.join(ctx.work, 'npmrc'), `${label}: npm の利用者設定が host の物で無い`);
    assert.equal(rec.config.tokenMatch, false, `${label}: 登録済みの Token が渡った`);
    assert.deepEqual(fs.readdirSync(ctx.tmp), [], `${label}: 一時の置き場に物が残っている`);
    hostUntouched(ctx, label);
    noLeak(ctx, r, label);
    noNewKeys(r, label);
  }
});

test('npm credential use: 期限の過ぎた credential は断る。dry-run でも同じ（K-06・K-14）', async (t) => {
  for (const extra of [[], ['--dry-run']]) {
    for (const [name, expiresAt] of [
      ['1 秒前', new Date(Date.now() - 1000).toISOString()],
      ['1 年前', new Date(Date.now() - 365 * DAY).toISOString()],
      // K-06・U-11: 猶予の時間は無い。起動の直前の時刻（葉が確かめる時には数 ms 過ぎている）でも断る。
      // `expiresAt` が実行の時刻とちょうど同じ場合は、CLI に時刻を渡す口が無いので、ここでは確かめていない（未確認）。
      ['起動の直前', new Date().toISOString()],
    ]) {
      const ctx = setup(t);
      const dir = makePackage(ctx, { name: 'example-pkg', version: '1.0.0' });
      const r = await ctx.run(['npm', 'publish', ...extra, ...targetArgs('example-pkg'), dir], { input: stdinOf(cred({ expiresAt })) });
      refused(ctx, r, `期限 ${name}${extra.length ? '（dry-run）' : ''}`, { noPing: true });
    }
  }
});

test('npm credential use: publish の権限（read-write）で無い credential は断る（3.10）', async (t) => {
  for (const permission of ['read-only', 'read', '', undefined]) {
    const ctx = setup(t);
    const dir = makePackage(ctx, { name: 'example-pkg', version: '1.0.0' });
    const r = await ctx.run(['npm', 'publish', ...targetArgs('example-pkg'), dir], { input: stdinOf(cred({ permission })) });
    refused(ctx, r, `permission ${String(permission)}`, { noPing: true });
  }
});

test('npm credential use: 対象の違う package へは使わない（K-03・K-04）', async (t) => {
  const cases = [
    ['package a の credential で b', { targetType: 'package', targetName: 'a' }, { name: 'b', version: '1.0.0' }],
    ['package a の credential で @s/a', { targetType: 'package', targetName: 'a' }, { name: '@s/a', version: '1.0.0' }],
    ['scope @s の credential で @s2/a', { targetType: 'scope', targetName: '@s' }, { name: '@s2/a', version: '1.0.0' }],
    ['scope @s の credential で a', { targetType: 'scope', targetName: '@s' }, { name: 'a', version: '1.0.0' }],
    ['scope @s の credential で @sx/a（前方一致の誤り）', { targetType: 'scope', targetName: '@s' }, { name: '@sx/a', version: '1.0.0' }],
    ['package の名前が無い', { targetType: 'package', targetName: 'a' }, { version: '1.0.0' }],
  ];
  for (const extra of [[], ['--dry-run']]) {
    for (const [name, over, pkg] of cases) {
      const ctx = setup(t);
      const dir = makePackage(ctx, pkg);
      const r = await ctx.run(['npm', 'publish', ...extra, ...targetArgs(over.targetName), dir], { input: stdinOf(cred(over)) });
      refused(ctx, r, `${name}${extra.length ? '（dry-run）' : ''}`, { noPing: true });
    }
  }
  // manifest を読めない tarball は、対象との一致を確かめられないので断る。
  const ctx = setup(t);
  const tgz = path.join(ctx.work, 'broken.tgz');
  fs.writeFileSync(tgz, 'not a tarball');
  const r = await ctx.run(['npm', 'publish', ...targetArgs('a'), tgz], { input: stdinOf(cred({ targetName: 'a' })) });
  refused(ctx, r, '読めない tarball', { noPing: true });
});

test('npm credential use: npmjs 固定の credential を、他の registry への publish に渡さない。終了 code 1 で断り、npm を起動しない（K-08b・K-09）', async (t) => {
  // 第 4 版 3.7・4.2 で固定: 登録済みの資格情報を使う実行で、--registry か publishConfig.registry が固定の registry と違う時は、
  // 終了 code 1、npm ping も npm publish も起動しない、host の認証へ切り替えない。
  // 既存の他の registry への publish を MCP の経路でどう残すか（【共通】routing）は未決で、ここでは期待にしない。
  // refused: 終了 code 1・publish 0 回・ping 0 回・一時の置き場が空・host の設定はそのまま・Token がどこにも無い・新しい key が無い。
  for (const extra of [[], ['--dry-run']]) {
    const a = setup(t);
    const dirA = makePackage(a, { name: 'example-pkg', version: '1.0.0' });
    const ra = await a.run(['npm', 'publish', '--registry', OTHER_REGISTRY, ...extra, ...targetArgs('example-pkg'), dirA], { input: stdinOf(cred()) });
    const labelA = `--registry が他の registry${extra.length ? '（dry-run）' : ''}`;
    refused(a, ra, labelA, { noPing: true });
    // K-08b: 既存の失敗の形（ok:false と error）。
    assert.ok(ra.json, `${labelA}: stdout が JSON でない: ${ra.stdout}`);
    assert.equal(ra.json.ok, false, `${labelA}: ok:false で無い`);
    assert.ok(typeof ra.json.error === 'string' && ra.json.error !== '', `${labelA}: error が無い`);

    const b = setup(t);
    const dirB = makePackage(b, { name: 'example-pkg', version: '1.0.0', publishConfig: { registry: OTHER_REGISTRY } });
    const rb = await b.run(['npm', 'publish', ...extra, ...targetArgs('example-pkg'), dirB], { input: stdinOf(cred()) });
    refused(b, rb, `publishConfig.registry が他の registry${extra.length ? '（dry-run）' : ''}`, { noPing: true });
  }
});

// ---- 失敗と非露出（E3） ----

test('npm credential use: npm publish の失敗は失敗として返し、出力に Token を出さず、一時の設定を消す（K-11・K-16）', async (t) => {
  const ctx = setup(t);
  const dir = makePackage(ctx, { name: 'example-pkg', version: '1.0.0' });
  const r = await ctx.run(['npm', 'publish', ...targetArgs('example-pkg'), dir], { input: stdinOf(cred()), env: { FAKE_EXIT: '1', FAKE_LEAK: '1' } });
  assert.equal(r.status, EXIT.FAIL, r.stderr);
  assert.ok(r.json, `stdout が JSON でない: ${r.stdout}`);
  assert.equal(r.json.ok, false);
  delivered(ctx, r, 'publish の失敗'); // Token は npm へ渡っていて（偽の npm がそれを stderr に出す）、葉の出力には無い
});

test('npm credential use: 2FA の要求に当たる失敗を成功として扱わない（K-13）', async (t) => {
  for (const extra of [[], ['--dry-run']]) {
    const ctx = setup(t);
    const dir = makePackage(ctx, { name: 'example-pkg', version: '1.0.0' });
    const r = await ctx.run(['npm', 'publish', ...extra, ...targetArgs('example-pkg'), dir], {
      input: stdinOf(cred()),
      env: {
        FAKE_EXIT: '1',
        FAKE_LEAK: '1',
        FAKE_STDOUT: JSON.stringify({ error: { code: 'EOTP', summary: 'This operation requires a one-time password.' } }),
        FAKE_STDERR: 'npm error code EOTP\nnpm error This operation requires a one-time password from your authenticator.',
      },
    });
    assert.equal(r.status, EXIT.FAIL, r.stderr);
    assert.ok(r.json, `stdout が JSON でない: ${r.stdout}`);
    assert.equal(r.json.ok, false);
    delivered(ctx, r, `2FA の要求${extra.length ? '（dry-run）' : ''}`);
  }
});

test('npm credential use: npm を起動できない時は失敗として返し、一時の設定を残さない（K-12・S-3）', async (t) => {
  // PATH に実行できる npm はあるが、interpreter が無く spawn が失敗する（起動の誤り）。偽の npm は 1 度も動かない。
  // 時間切れは、葉の時間切れ（ping 15 秒・publish 9 分）を短くする口が無いので、ここでは確かめていない（未確認）。
  for (const extra of [[], ['--dry-run']]) {
    const ctx = setup(t);
    const dir = makePackage(ctx, { name: 'example-pkg', version: '1.0.0' });
    fs.writeFileSync(path.join(ctx.base, 'bin', 'npm'), '#!/nonexistent-interpreter-for-test/node\n');
    const label = `npm を起動できない${extra.length ? '（dry-run）' : ''}`;
    const r = await ctx.run(['npm', 'publish', ...extra, ...targetArgs('example-pkg'), dir], { input: stdinOf(cred()) });
    assert.ok(r.json, `${label}: stdout が JSON でない: ${r.stdout}`);
    assert.equal(r.json.ok, false, `${label}: ok:false で無い`);
    // 終了 code 1、一時の置き場が空、Token がどこにも無い、host の設定はそのまま、新しい key が無い。
    refused(ctx, r, label, { exit: EXIT.FAIL });
  }
});

// ---- 既存の終了 code の維持 ----

test('npm credential use: 正しい credential があっても、使い方の誤りは終了 code 2、npm が無ければ終了 code 4 のまま', async (t) => {
  const bad = [
    ['--access の不正', (dir) => ['--access', 'secret', dir]],
    ['--tag の不正', (dir) => ['--tag', '-x', dir]],
    ['target が無い', (dir) => [path.join(dir, '..', 'nope')]],
  ];
  for (const [name, mk] of bad) {
    const ctx = setup(t);
    const dir = makePackage(ctx, { name: 'example-pkg', version: '1.0.0' });
    const r = await ctx.run(['npm', 'publish', ...targetArgs('example-pkg'), ...mk(dir)], { input: stdinOf(cred()) });
    assert.equal(r.status, EXIT.USAGE, name);
    refused(ctx, r, name);
  }
  const ctx = setup(t);
  const dir = makePackage(ctx, { name: 'example-pkg', version: '1.0.0' });
  const r = await ctx.run(['npm', 'publish', ...targetArgs('example-pkg'), dir], { input: stdinOf(cred()), env: { PATH: '/nonexistent' } });
  assert.equal(r.status, EXIT.ENV, r.stderr);
  refused(ctx, r, 'npm が PATH に無い');
});
