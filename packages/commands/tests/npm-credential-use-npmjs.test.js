'use strict';
// #108 npm publish の葉の独立試験（補完）。旧 tests/npm-credential-use.test.js（原本は 2c0c962）の
// 旧 1・2（granular の credential での成功）と旧 17（送信の手段が返らない時の失敗）を、旧い CLI の期待を戻さずに補う。
// 出所: #106 docs/specs/npm-credential-use.md の 3.5（granular の検査）・14.4.2（ping。上限 10 秒・retry 0）・
//       14.4.3（PUT。上限・retry 0）・14.12、ADR 0002。Board の指示 bb-sufx5q。
// 手段: granular の登録先は https://registry.npmjs.org/ に固定で、loopback で受けられない。製品の固定 URL は変えず、
//       試験の子 process に tests/helpers/npm-preload.js を --require し、node:https の request を process の中で包む。
//       npmjs 宛ての要求だけを loopback の合成 registry へ出し直し、葉が出そうとした元の URL を記録する。実の network は 0。
//       時間切れは、応答を返さない合成 registry と、件ごとに指定した長さ（ping は既決の 10 秒、PUT は実製品が持つ有限の上限）の timer だけを短くする preload で起こす（実長を待たない。他の timer は変えない）。
// 製品の実装 I/F への前提（合わなければ Red。製品は変えない）: 葉は node:https・node:http の request か get で送り、
//       上限は setTimeout・AbortSignal.timeout・request か socket の setTimeout のどれかで持ち、NODE_OPTIONS を消さない。
// 期待にしていない事: PUT の上限の値そのもの（仕様 14.4.3 で【提案】。実製品の値を読み、短縮の対象の指定だけに使う。bb-w14fhn）、error の文言の全文、PUT の body の細部
//       （npm-credential-use-http.test.js が見る）、時間切れの後に registry の側で処理が済んだか。
// 根拠の注記: scope 付き name の path の %2f は npm-package-arg の lib/npa.js（setName の name.replace('/', '%2f')）による。

const assert = require('node:assert/strict');
const { spawn } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');

const { rmTmp } = require('./helpers/env');
const H = require('./helpers/publish');
const R = require('./helpers/npm-registry');

const PRELOAD = path.join(__dirname, 'helpers', 'npm-preload.js');
const NPMJS = 'https://registry.npmjs.org/';
const HOST_FILE_TOKEN = 'synthetic-host-npmrc-value-0002';
const HOST_ENV_TOKEN = 'synthetic-host-env-value-0003';
const HOST_NODE_AUTH = 'synthetic-host-node-auth-value-0004';
const RESULT_KEYS = ['ok', 'registry', 'target', 'targetKind', 'name', 'version', 'tag', 'access', 'dryRun', 'pingSkipped', 'error'];
const FAKE_MS = 300;
const HANG = () => new Promise(() => {});

const granular = (over = {}) => ({
  kind: 'granular',
  registry: NPMJS,
  token: R.TOKEN,
  targetType: 'package',
  targetName: 'example-pkg',
  permission: 'read-write',
  expiresInDays: 30,
  expiresAt: new Date(Date.now() + 30 * 86_400_000).toISOString(),
  ...over,
});

/** node を非同期で起こす（spawnSync は試験の process を止め、同じ process の合成 registry が応答できなくなる）。 */
function runNode(args, { env, timeout = 30_000 }) {
  return new Promise((resolve) => {
    const child = spawn(process.execPath, args, { env, stdio: ['ignore', 'pipe', 'pipe'] });
    let stdout = '';
    let stderr = '';
    child.stdout.on('data', (c) => (stdout += c));
    child.stderr.on('data', (c) => (stderr += c));
    const timer = setTimeout(() => child.kill('SIGKILL'), timeout);
    child.on('close', (status) => {
      clearTimeout(timer);
      resolve({ status, stdout, stderr });
    });
  });
}

const readNet = (file) =>
  fs.existsSync(file)
    ? fs
        .readFileSync(file, 'utf8')
        .split('\n')
        .filter(Boolean)
        .map((l) => JSON.parse(l))
    : [];

/** N は npmjs の身代わり（preload が npmjs 宛てをここへ出し直す）。B はどこからも指されない別の registry。 */
async function setup(t, { handler, fakeTimeout = false } = {}) {
  const base = fs.realpathSync(H.makeTmp());
  const work = path.join(base, 'work');
  const record = path.join(base, 'record');
  const binDir = path.join(base, 'bin');
  for (const d of [work, record, binDir]) fs.mkdirSync(d, { recursive: true });
  R.makeCliRecorders(binDir, record);
  const { home } = H.makeFakeHome(base);
  fs.writeFileSync(path.join(home, '.npmrc'), `//registry.npmjs.org/:_authToken=${HOST_FILE_TOKEN}\n`);
  fs.writeFileSync(path.join(work, 'npmrc'), `//registry.npmjs.org/:_authToken=${HOST_FILE_TOKEN}\n`);
  const N = await R.startRegistry({ handler });
  const B = await R.startRegistry();
  const net = path.join(base, 'net.jsonl');
  t.after(async () => {
    await N.close();
    await B.close();
    rmTmp(base);
  });
  const env = H.baseEnv({
    home,
    bin: [binDir, path.dirname(process.execPath), '/usr/bin', '/bin'].join(':'),
    work,
    extra: {
      NPM_TOKEN: HOST_ENV_TOKEN,
      NODE_AUTH_TOKEN: HOST_NODE_AUTH,
      NODE_OPTIONS: `--require=${PRELOAD}`,
      SB108_NPMJS_TO: N.origin,
      SB108_NET_RECORD: net,
      ...(fakeTimeout ? { SB108_FAKE_TIMEOUT_MS: String(FAKE_MS), SB108_FAKE_TIMEOUT_TARGETS_MS: fakeTimeout.join(',') } : {}),
    },
  });
  const run = (args, { input } = {}) => H.runPublish(['npm', 'publish', ...args], { env, cwd: work, input });
  return { base, work, record, N, B, net, run };
}

function makeDir(ctx, pkg, dirName = 'pkg') {
  const dir = path.join(ctx.work, dirName);
  fs.mkdirSync(dir, { recursive: true });
  fs.writeFileSync(path.join(dir, 'package.json'), JSON.stringify(pkg));
  fs.writeFileSync(path.join(dir, 'index.js'), 'module.exports = 1;\n');
  return dir;
}

function makeTgz(ctx, pkg, name = 'pkg.tgz') {
  return R.makeTarball(path.join(ctx.work, name), { 'package/package.json': JSON.stringify(pkg), 'package/index.js': 'module.exports = 1;\n' });
}

/** 外部 CLI の起動 0 件（K-42）、npmjs と loopback の他への要求・名前の解決 0 件、別の registry 0 件、非露出、結果の key。 */
function quiet(ctx, r, label) {
  assert.deepEqual(R.readCliRecords(ctx.record), [], `${label}: 外部の CLI（npm・tar・git・sh）が起動された`);
  const stray = readNet(ctx.net).filter((x) => x.kind === 'blocked' || x.kind === 'dns');
  assert.deepEqual(stray, [], `${label}: npmjs と loopback の他の宛先へ出ようとした`);
  assert.equal(ctx.B.requests.length, 0, `${label}: 別の registry へ要求が出た`);
  const out = r.stdout + r.stderr;
  for (const s of [R.TOKEN, HOST_FILE_TOKEN, HOST_ENV_TOKEN, HOST_NODE_AUTH]) assert.ok(!out.includes(s), `${label}: 出力に合成の秘密がある`);
  if (r.json) for (const k of Object.keys(r.json)) assert.ok(RESULT_KEYS.includes(k), `${label}: 結果に既存の集合の外の key ${k}`);
}

/** 葉が出そうとした元の URL（npmjs の固定の登録先）と、身代わりが受けた要求の両方で、ping と PUT の 2 件を確かめる。 */
function publishedToNpmjs(ctx, r, label, { name, version, pathOf }) {
  assert.equal(r.status, 0, `${label}: ${r.stderr}`);
  assert.ok(r.json, `${label}: stdout が JSON で無い: ${r.stdout}`);
  assert.equal(r.json.ok, true, label);
  assert.equal(r.json.registry, null, `${label}: 明示の --registry が無い時、結果の registry は null`);
  assert.equal(r.json.name, name, label);
  assert.equal(r.json.version, version, label);
  assert.equal(r.json.tag, null, label);
  assert.equal(r.json.access, null, label);
  assert.equal(r.json.dryRun, false, label);
  const sent = readNet(ctx.net).filter((x) => x.kind === 'npmjs');
  assert.equal(sent.length, 2, `${label}: npmjs 宛ては ping と PUT の 2 件だけ: ${JSON.stringify(sent)}`);
  assert.deepEqual(sent[0], { kind: 'npmjs', method: 'GET', url: `${NPMJS}-/ping`, auth: false }, `${label}: ping は固定の登録先へ、Authorization 無し`);
  assert.equal(sent[1].method, 'PUT', label);
  assert.equal(sent[1].auth, true, `${label}: PUT に Authorization が無い`);
  assert.equal(sent[1].url.toLowerCase(), `${NPMJS}${pathOf.slice(1)}`.toLowerCase(), `${label}: PUT の宛先は固定の登録先の下`);
  const { N } = ctx;
  assert.equal(N.requests.length, 2, `${label}: 受け口の要求: ${N.requests.map((x) => x.method + ' ' + x.url)}`);
  const [ping] = N.pings();
  const [put] = N.puts();
  assert.ok(ping && put, `${label}: ping の GET と PUT が 1 件ずつ`);
  assert.equal(N.requests[0], ping, `${label}: ping が先`);
  assert.ok(!('authorization' in ping.headers), `${label}: ping に Authorization が付いた`);
  assert.equal(put.headers.authorization, `Bearer ${R.TOKEN}`, `${label}: PUT の Authorization`);
  assert.equal(put.url.toLowerCase(), pathOf.toLowerCase(), `${label}: PUT の path`);
  const body = JSON.parse(put.body.toString('utf8'));
  assert.equal(body.name, name, `${label}: body の name`);
  assert.deepEqual(Object.keys(body.versions), [version], `${label}: body の versions`);
  quiet(ctx, r, label);
}

// ---- preload の自己試験（製品を起こさない。下の件の Red が製品の側か試験の側かを分ける為） ----

test('npm npmjs: preload の自己試験。npmjs 宛ては loopback へ出し直し、他の宛先は止め、指定した長さの timer だけが短くなる（製品は起こさない）', async (t) => {
  const ctx = await setup(t);
  const script = `
    const https = require('node:https');
    const out = {};
    const at = Date.now();
    const one = (url, opt) => new Promise((res) => {
      const req = https.request(url, opt, (r) => { r.resume(); r.on('end', () => res(r.statusCode)); });
      req.on('error', (e) => res('error:' + e.code));
      req.end(opt.body || undefined);
    });
    (async () => {
      out.ping = await one('https://registry.npmjs.org/-/ping', { method: 'GET' });
      out.put = await one('https://registry.npmjs.org/x', { method: 'PUT', headers: { authorization: 'Bearer zz' }, body: '{}' });
      out.other = await one('https://example.invalid/y', { method: 'GET' });
      const kept = setTimeout(() => {}, 123456);
      out.kept = kept._idleTimeout;
      clearTimeout(kept);
      await new Promise((res) => setTimeout(res, 600000));
      out.ms = Date.now() - at;
      process.stdout.write(JSON.stringify(out));
    })();`;
  const r = await runNode(['--require', PRELOAD, '-e', script], {
    env: { PATH: '/usr/bin:/bin', SB108_NPMJS_TO: ctx.N.origin, SB108_NET_RECORD: ctx.net, SB108_FAKE_TIMEOUT_MS: String(FAKE_MS), SB108_FAKE_TIMEOUT_TARGETS_MS: '600000' },
  });
  assert.equal(r.status, 0, r.stderr);
  const out = JSON.parse(r.stdout);
  assert.equal(out.ping, 200);
  assert.equal(out.put, 201);
  assert.match(String(out.other), /^error:/, 'loopback と npmjs の他の宛先へ届いた');
  assert.ok(out.ms < 10_000, `600 秒の timer が短くならない: ${out.ms}`);
  assert.deepEqual(ctx.N.requests.map((x) => `${x.method} ${x.url}`), ['GET /-/ping', 'PUT /x']);
  assert.equal(ctx.N.requests[1].headers.authorization, 'Bearer zz');
  const net = readNet(ctx.net);
  assert.deepEqual(net.filter((x) => x.kind === 'npmjs').map((x) => x.url), [`${NPMJS}-/ping`, `${NPMJS}x`]);
  assert.deepEqual(net.filter((x) => x.kind === 'blocked').map((x) => x.url), ['https://example.invalid/y']);
  // 短くなるのは指定した 600 秒の timer だけ。指定に無い長さ（123.456 秒・Node の内部の timer）は変わらない。
  assert.equal(out.kept, 123456, '指定に無い長さの timer が短くなった');
  assert.deepEqual(net.filter((x) => x.kind === 'timer').map((x) => x.ms), [600000]);
});

// ---- 旧 1・2 の補完: granular の credential での成功（3.5・K-01・K-02・14.4） ----

test('npm npmjs: package の granular の credential で dir と tarball を publish する。固定の登録先へ token の無い ping と Authorization 付きの PUT の 2 件だけ（K-01・K-42。旧 1）', async (t) => {
  for (const kind of ['dir', 'tarball']) {
    const ctx = await setup(t);
    const pkg = { name: 'example-pkg', version: '1.2.3' };
    const target = kind === 'dir' ? makeDir(ctx, pkg) : makeTgz(ctx, pkg);
    const r = await ctx.run([target], { input: R.stdinOf(granular()) });
    publishedToNpmjs(ctx, r, kind, { name: 'example-pkg', version: '1.2.3', pathOf: '/example-pkg' });
    assert.equal(r.json.target, target, kind);
    assert.equal(r.json.targetKind, kind, kind);
  }
});

test('npm npmjs: scope の granular の credential で、その scope の package を publish する。path は escape した name（K-02・14.4.3。旧 2）', async (t) => {
  const ctx = await setup(t);
  const dir = makeDir(ctx, { name: '@s/a', version: '0.0.1' });
  const r = await ctx.run([dir], { input: R.stdinOf(granular({ targetType: 'scope', targetName: '@s' })) });
  publishedToNpmjs(ctx, r, 'scope', { name: '@s/a', version: '0.0.1', pathOf: '/@s%2fa' });
});

test('npm npmjs: granular の dry-run は固定の登録先への ping の 1 件だけで、PUT も Authorization 付きの要求も出さない（A-5・K-14）', async (t) => {
  const ctx = await setup(t);
  const dir = makeDir(ctx, { name: 'example-pkg', version: '1.2.3' });
  const r = await ctx.run(['--dry-run', dir], { input: R.stdinOf(granular()) });
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.json && r.json.ok, true);
  assert.equal(r.json.dryRun, true);
  assert.deepEqual(readNet(ctx.net).filter((x) => x.kind === 'npmjs'), [{ kind: 'npmjs', method: 'GET', url: `${NPMJS}-/ping`, auth: false }]);
  assert.equal(ctx.N.requests.length, 1);
  assert.equal(ctx.N.pings().length, 1);
  assert.equal(ctx.N.withAuth().length, 0);
  quiet(ctx, r, 'dry-run');
});

// ---- 旧 17 の補完: 送信が返らない時（14.4.2・14.4.3 の時間切れ。retry 0） ----

// 短くする timer の長さ（この値とちょうど同じ長さの timer だけ。他の timer は変えない。bb-tt6dea）。
const PING_LIMIT_MS = 10_000; // 固定仕様 14.4.2「上限は 10 秒」
// PUT の上限の値は期待にしない（仕様 14.4.3 で【提案】。bb-w14fhn）。実製品が持つ有限の上限（src/npm/lib/http.ts の export PUT_TIMEOUT_MS）を読み、
// 短くする timer の指定だけに使う。値が幾つであるかは assert しない（有限の正の整数である事だけ）。製品は変えない。
function productPutLimitMs() {
  let mod;
  try {
    mod = require('../src/npm/lib/http.ts');
  } catch (e) {
    assert.fail(`実製品の PUT の上限を読めない（src/npm/lib/http.ts）: ${(e && (e.code || e.name)) || 'error'}`);
  }
  const ms = mod.PUT_TIMEOUT_MS;
  assert.ok(Number.isSafeInteger(ms) && ms > 0, `実製品の PUT の上限が有限の正の整数でない: ${String(ms)}`);
  return ms;
}

const CREDS = [
  ['private-registry', (ctx) => R.privateCred(ctx.N.url)],
  ['granular', () => granular()],
];

for (const [name, credOf] of CREDS) {
  test(`npm npmjs: PUT の応答が返らない時は、実長を待たずに失敗として返す。PUT は 1 件だけで再試行しない（${name}。14.4.3。旧 17）`, async (t) => {
    const putLimit = productPutLimitMs();
    const ctx = await setup(t, { fakeTimeout: [putLimit], handler: (rec) => (rec.method === 'PUT' ? HANG() : undefined) });
    const tgz = makeTgz(ctx, { name: 'example-pkg', version: '1.2.3' });
    const at = Date.now();
    const r = await ctx.run([tgz], { input: R.stdinOf(credOf(ctx)) });
    const timersSeen = JSON.stringify(readNet(ctx.net).filter((x) => x.kind === 'timer'));
    assert.equal(r.status, 1, `${r.stderr} / 短くした timer: ${timersSeen}`);
    assert.ok(Date.now() - at < 15_000, `返りが遅い（短くした timer: ${timersSeen}）`);
    assert.equal(r.json && r.json.ok, false);
    assert.ok(typeof r.json.error === 'string' && r.json.error.startsWith('npm publish が失敗: '), `error の接頭辞: ${r.json.error}`);
    assert.equal(ctx.N.pings().length, 1, 'ping は 1 件');
    assert.equal(ctx.N.puts().length, 1, 'PUT は 1 件だけ（再試行なし）');
    assert.ok(readNet(ctx.net).some((x) => x.kind === 'timer' && x.ms === putLimit), `実製品の PUT の上限の timer が掛かっていない（短くした timer: ${timersSeen}）`);
    quiet(ctx, r, `PUT の時間切れ・${name}`);
  });

  test(`npm npmjs: ping の応答が返らない時は、実長を待たずに失敗として返し、PUT も Authorization 付きの要求も出さない（${name}。14.4.2）`, async (t) => {
    for (const dry of [[], ['--dry-run']]) {
      const ctx = await setup(t, { fakeTimeout: [PING_LIMIT_MS], handler: (rec) => (rec.method === 'GET' ? HANG() : undefined) });
      const tgz = makeTgz(ctx, { name: 'example-pkg', version: '1.2.3' });
      const at = Date.now();
      const r = await ctx.run([...dry, tgz], { input: R.stdinOf(credOf(ctx)) });
      const timersSeen = JSON.stringify(readNet(ctx.net).filter((x) => x.kind === 'timer'));
      assert.equal(r.status, 1, `${r.stderr} / 短くした timer: ${timersSeen}`);
      assert.ok(Date.now() - at < 15_000, `返りが遅い（短くした timer: ${timersSeen}）`);
      assert.equal(r.json && r.json.ok, false);
      assert.match(r.json.error, /registry に届かない/);
      assert.equal(ctx.N.pings().length, 1, 'ping は 1 件だけ（再試行なし）');
      assert.equal(ctx.N.puts().length, 0);
      assert.equal(ctx.N.withAuth().length, 0);
      quiet(ctx, r, `ping の時間切れ・${name}${dry.length ? '・dry-run' : ''}`);
    }
  });
}
