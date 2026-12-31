'use strict';
// #108 npm publish の葉の独立試験（成功の側）。葉が npm CLI を起こさず、登録済みの registry へ直接 HTTP を出す形（ADR 0002）を、
// loopback の合成 registry が受けた要求で確かめる。断る側・非露出は tests/npm-credential-use-refusals.test.js に在る。
// 出所: #106 docs/specs/npm-credential-use.md（PR #175 head afa8637）の 14.1・14.3・14.4・14.6・14.10.2・14.12（正本）。
// 期待にしていない事（仕様が決めていない、か、この試験では確かめられない）:
//   - PUT の body の、C-1 に無い field（dist.tarball など）、_attachments の key の名前、error の文言の全文。
//   - dir の archive の bytes の一致（file の集合だけを見る。14.7 の 1）。
//   - granular（npmjs）の成功と対象の検査: 登録先が https://registry.npmjs.org/ に固定で、loopback で受けられない。
//     実の registry へ要求が出得る件は、ここに書かない。
//   - Node 18 での動作（A-12）、Server との結合（#165）。
// 実の registry・実の秘密・外部の network は使わない（127.0.0.1 だけ）。

const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');
const zlib = require('node:zlib');

const { rmTmp } = require('./helpers/env');
const H = require('./helpers/publish');
const R = require('./helpers/npm-registry');

const HOST_FILE_TOKEN = 'synthetic-host-npmrc-value-0002';
const HOST_ENV_TOKEN = 'synthetic-host-env-value-0003';
const HOST_NODE_AUTH = 'synthetic-host-node-auth-value-0004';
const PKG_FILE_TOKEN = 'synthetic-package-npmrc-value-0005';
const RESULT_KEYS = ['ok', 'registry', 'target', 'targetKind', 'name', 'version', 'tag', 'access', 'dryRun', 'pingSkipped'];

async function setup(t, { prefix = '/', handler, env: extra = {}, emptyPath = false } = {}) {
  const base = fs.realpathSync(H.makeTmp());
  const work = path.join(base, 'work');
  const record = path.join(base, 'record');
  const binDir = path.join(base, 'bin');
  for (const d of [work, record, binDir]) fs.mkdirSync(d, { recursive: true });
  R.makeCliRecorders(binDir, record);
  const { home } = H.makeFakeHome(base);
  const A = await R.startRegistry({ prefix, handler });
  const B = await R.startRegistry();
  const proxy = await R.startProxyRecorder();
  t.after(async () => {
    await A.close();
    await B.close();
    await proxy.close();
    rmTmp(base);
  });
  // host の雑音（A-7）。どの件でも置く。宛先・認証・結果を変えてはならない。
  for (const f of [path.join(home, '.npmrc'), path.join(work, 'npmrc')]) {
    fs.writeFileSync(f, `registry=${B.url}\n//127.0.0.1:${B.port}/:_authToken=${HOST_FILE_TOKEN}\n//127.0.0.1:${A.port}/:_authToken=${HOST_FILE_TOKEN}\n`);
  }
  const PATH = emptyPath ? path.join(base, 'empty-path') : [binDir, path.dirname(process.execPath), '/usr/bin', '/bin'].join(':');
  if (emptyPath) fs.mkdirSync(PATH);
  const env = H.baseEnv({
    home,
    bin: PATH,
    work,
    extra: {
      NPM_TOKEN: HOST_ENV_TOKEN,
      NODE_AUTH_TOKEN: HOST_NODE_AUTH,
      npm_config_registry: B.url,
      NPM_CONFIG_REGISTRY: B.url,
      npm_config_proxy: proxy.url,
      npm_config_https_proxy: proxy.url,
      HTTP_PROXY: proxy.url,
      HTTPS_PROXY: proxy.url,
      ALL_PROXY: proxy.url,
      http_proxy: proxy.url,
      https_proxy: proxy.url,
      all_proxy: proxy.url,
      ...extra,
    },
  });
  const run = (args, { input = R.stdinOf(R.privateCred(A.url)), env: more = {} } = {}) =>
    H.runPublish(['npm', 'publish', ...args], { env: { ...env, ...more }, cwd: work, input });
  return { base, work, record, home, A, B, proxy, env, run };
}

function makeDir(ctx, pkg, files = {}, dirName = 'pkg') {
  const dir = path.join(ctx.work, dirName);
  fs.mkdirSync(dir, { recursive: true });
  fs.writeFileSync(path.join(dir, 'package.json'), JSON.stringify(pkg));
  for (const [rel, text] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(path.join(dir, rel)), { recursive: true });
    fs.writeFileSync(path.join(dir, rel), text);
  }
  return dir;
}

function makeTgz(ctx, pkg, name = 'pkg.tgz') {
  return R.makeTarball(path.join(ctx.work, name), { 'package/package.json': JSON.stringify(pkg), 'package/index.js': 'module.exports = 1;\n' });
}

/** tar（gzip 済み）の中の通常の file の名前の一覧。pax の header（x・g）と dir は数えない。 */
function tarNames(gz) {
  const buf = zlib.gunzipSync(gz);
  const names = [];
  const str = (b) => {
    const i = b.indexOf(0);
    return b.subarray(0, i < 0 ? b.length : i).toString('utf8');
  };
  for (let off = 0; off + 512 <= buf.length; ) {
    const h = buf.subarray(off, off + 512);
    if (h.every((x) => x === 0)) break;
    const size = parseInt(str(h.subarray(124, 136)).trim() || '0', 8);
    const type = String.fromCharCode(h[156]);
    const prefix = str(h.subarray(345, 500));
    const name = (prefix ? prefix + '/' : '') + str(h.subarray(0, 100));
    if (type === '0' || type === '\0') names.push(name);
    off += 512 + Math.ceil(size / 512) * 512;
  }
  return names.sort();
}

function attachment(body, label) {
  assert.ok(body._attachments && typeof body._attachments === 'object', `${label}: _attachments が無い`);
  const list = Object.values(body._attachments);
  assert.equal(list.length, 1, `${label}: _attachments は 1 件`);
  const bytes = Buffer.from(list[0].data, 'base64');
  assert.equal(list[0].length, bytes.length, `${label}: _attachments の length が bytes の長さと違う`);
  return bytes;
}

/** 成功の publish の共通の確かめ（A-2・A-6・A-7）。PUT の body（JSON）と添付の bytes を返す。 */
function published(ctx, r, label, { name, version, pathOf, token = R.TOKEN }) {
  assert.equal(r.status, 0, `${label}: ${r.stderr}`);
  assert.ok(r.json, `${label}: stdout が JSON で無い: ${r.stdout}`);
  assert.deepEqual(Object.keys(r.json).sort(), [...RESULT_KEYS].sort(), `${label}: 結果の key の集合`);
  assert.equal(r.json.ok, true, label);
  assert.equal(r.json.name, name, label);
  assert.equal(r.json.version, version, label);
  assert.equal(r.json.dryRun, false, label);
  assert.equal(r.json.pingSkipped, false, `${label}: pingSkipped は常に false（V5）`);
  const { A, B } = ctx;
  assert.equal(A.requests.length, 2, `${label}: 受け口の要求は ping と PUT の 2 件だけ: ${A.requests.map((x) => x.method + ' ' + x.url)}`);
  const [ping] = A.pings();
  const [put] = A.puts();
  assert.ok(ping && put, `${label}: ping の GET と PUT が 1 件ずつ`);
  assert.equal(A.requests[0], ping, `${label}: ping が先`);
  assert.equal(ping.url, `${A.prefix}-/ping`, `${label}: ping の path`);
  assert.ok(!('authorization' in ping.headers), `${label}: ping に Authorization が付いた`);
  assert.equal(put.headers.authorization, `Bearer ${token}`, `${label}: PUT の Authorization`);
  assert.match(String(put.headers['content-type']), /application\/json/, `${label}: PUT の content-type`);
  assert.equal(put.url.toLowerCase(), pathOf.toLowerCase(), `${label}: PUT の path`);
  const body = JSON.parse(put.body.toString('utf8'));
  assert.equal(body.name, name, `${label}: body の name`);
  assert.equal(body._id, name, `${label}: body の _id`);
  assert.deepEqual(Object.keys(body.versions), [version], `${label}: body の versions`);
  assert.equal(body.versions[version].name, name, label);
  assert.equal(body.versions[version].version, version, label);
  const bytes = attachment(body, label);
  const dist = body.versions[version].dist || {};
  assert.equal(dist.integrity, 'sha512-' + crypto.createHash('sha512').update(bytes).digest('base64'), `${label}: dist.integrity（sha512）`);
  assert.equal(dist.shasum, crypto.createHash('sha1').update(bytes).digest('hex'), `${label}: dist.shasum（sha1）`);
  quiet(ctx, r, label);
  assert.equal(B.requests.length, 0, `${label}: 別の registry へ要求が出た`);
  return { body, bytes, put };
}

/** 子 process 0 件（K-42）、proxy への接続 0 件（K-41）、非露出。 */
function quiet(ctx, r, label) {
  assert.deepEqual(R.readCliRecords(ctx.record), [], `${label}: 外部の CLI（npm・tar・git・sh）が起動された`);
  assert.equal(ctx.proxy.connections.length, 0, `${label}: env の proxy へ接続した`);
  const out = r.stdout + r.stderr;
  for (const s of [R.TOKEN, HOST_FILE_TOKEN, HOST_ENV_TOKEN, HOST_NODE_AUTH, PKG_FILE_TOKEN]) {
    assert.ok(!out.includes(s), `${label}: 出力に合成の秘密がある`);
  }
}

const DIR_FILES = {
  'index.js': 'module.exports = 1;\n',
  'lib/a.js': 'module.exports = 2;\n',
  'README.md': '# example\n',
  'notes/private.txt': 'not in files\n',
  '.npmrc': `//registry.npmjs.org/:_authToken=${PKG_FILE_TOKEN}\n`,
};
const DIR_EXPECT = ['package/README.md', 'package/index.js', 'package/lib/a.js', 'package/package.json'];
const dirPkg = (over = {}) => ({ name: 'example-pkg', version: '1.2.3', files: ['index.js', 'lib'], ...over });

// ---- 組 A: tarball ----

test('npm http: tarball を publish する。受け口が受けるのは token の無い ping と Authorization 付きの PUT の 2 件だけ（A-2・K-42・K-41）', async (t) => {
  const ctx = await setup(t);
  const tgz = makeTgz(ctx, { name: 'example-pkg', version: '1.2.3', description: 'd' });
  const r = await ctx.run([tgz]);
  const { body, bytes } = published(ctx, r, 'tarball', { name: 'example-pkg', version: '1.2.3', pathOf: '/example-pkg' });
  assert.deepEqual(r.json, { ok: true, registry: null, target: tgz, targetKind: 'tarball', name: 'example-pkg', version: '1.2.3', tag: null, access: null, dryRun: false, pingSkipped: false });
  assert.deepEqual(body['dist-tags'], { latest: '1.2.3' }, 'tag の既定は latest');
  assert.ok(body.access == null, 'access の既定は null');
  assert.ok(bytes.equals(fs.readFileSync(tgz)), '添付は target の tarball の bytes');
});

test('npm http: --tag・--access は PUT の body と結果に載る。scope 付きの name は escape した path へ送る（A-2・14.4.3）', async (t) => {
  const ctx = await setup(t);
  const tgz = makeTgz(ctx, { name: '@s/a', version: '0.0.1' });
  const r = await ctx.run(['--tag', 'next', '--access', 'restricted', tgz]);
  const { body } = published(ctx, r, 'scope', { name: '@s/a', version: '0.0.1', pathOf: '/@s%2fa' });
  assert.deepEqual(body['dist-tags'], { next: '0.0.1' });
  assert.equal(body.access, 'restricted');
  assert.equal(r.json.tag, 'next');
  assert.equal(r.json.access, 'restricted');
});

test('npm http: --registry・publishConfig.registry が登録先と同じなら publish し、結果の registry は明示の引数の値（A-1・F11）', async (t) => {
  const ctx = await setup(t);
  const tgz = makeTgz(ctx, { name: 'example-pkg', version: '1.2.3', publishConfig: { registry: ctx.A.url } });
  const r = await ctx.run(['--registry', ctx.A.url, tgz]);
  published(ctx, r, '--registry', { name: 'example-pkg', version: '1.2.3', pathOf: '/example-pkg' });
  assert.equal(r.json.registry, ctx.A.url);
});

test('npm http: 完成済みの tarball は、package.json に lifecycle hook・bundleDependencies が在っても publish する（A-4・S3・S4）', async (t) => {
  const ctx = await setup(t);
  const tgz = makeTgz(ctx, { name: 'example-pkg', version: '1.2.3', scripts: { prepack: 'node -e 0', prepublishOnly: 'node -e 0' }, bundleDependencies: ['dep-a'] });
  published(ctx, await ctx.run([tgz]), 'hook 付きの tarball', { name: 'example-pkg', version: '1.2.3', pathOf: '/example-pkg' });
});

// 旧い試験（2c0c962 の 430 行）の「起動の印が valid で、正しい stdin なら publish する」を保つ。印の有無は結果を変えない（断る側は refusals の K-38）。
test('npm http: 起動の印（SUPERBASH_PROJECT_STATE が valid）が在っても、正しい stdin なら同じ 2 件で publish する（A-2・K-42）', async (t) => {
  const ctx = await setup(t);
  const tgz = makeTgz(ctx, { name: 'example-pkg', version: '1.2.3' });
  const r = await ctx.run([tgz], { env: { SUPERBASH_PROJECT_STATE: 'valid', SUPERBASH_PROJECT: 'synthetic-project-a' } });
  published(ctx, r, '印 valid', { name: 'example-pkg', version: '1.2.3', pathOf: '/example-pkg' });
});

// ---- 組 B: dir ----

test('npm http: lifecycle hook の無い dir を publish する。添付の archive の file の集合が固定の一覧と合う。他の script は妨げない（A-3）', async (t) => {
  const ctx = await setup(t);
  const dir = makeDir(ctx, dirPkg({ scripts: { test: 'node --test', build: 'node build.js', dev: 'node dev.js' } }), DIR_FILES);
  const r = await ctx.run([dir]);
  const { bytes } = published(ctx, r, 'dir', { name: 'example-pkg', version: '1.2.3', pathOf: '/example-pkg' });
  assert.equal(r.json.targetKind, 'dir');
  assert.equal(r.json.target, dir);
  assert.deepEqual(tarNames(bytes), DIR_EXPECT, 'archive の file の集合');
  assert.ok(!zlib.gunzipSync(bytes).includes(PKG_FILE_TOKEN), 'archive に dir の .npmrc の値がある');
  // 旧い試験（2c0c962 の 304 行）の「package の .npmrc は変わらない」を保つ。
  assert.equal(fs.readFileSync(path.join(dir, '.npmrc'), 'utf8'), DIR_FILES['.npmrc'], 'dir の .npmrc が変わった');
});

test('npm http: hook の値が空の文字列の dir、bundleDependencies が空の dir は断らない（A-4・S3・S4）', async (t) => {
  for (const [name, over] of [
    ['hook が空の文字列', { scripts: { prepare: '', prepack: '', postpublish: '' } }],
    ['bundleDependencies が空の配列', { bundleDependencies: [] }],
  ]) {
    const ctx = await setup(t);
    const dir = makeDir(ctx, dirPkg(over), DIR_FILES);
    const { bytes } = published(ctx, await ctx.run([dir]), name, { name: 'example-pkg', version: '1.2.3', pathOf: '/example-pkg' });
    assert.deepEqual(tarNames(bytes), DIR_EXPECT, `${name}: archive の file の集合`);
  }
});

test('npm http: env の USER・LOGNAME を変えても、dir の添付の bytes は変わらない（A-7・C-7）', async (t) => {
  const out = [];
  for (const who of ['synthetic-user-a', 'synthetic-user-b']) {
    const ctx = await setup(t, { env: { USER: who, LOGNAME: who } });
    const dir = makeDir(ctx, dirPkg(), DIR_FILES);
    // file の時刻を揃える（時刻の差を USER の差と取り違えない為）。
    const at = new Date('2020-01-01T00:00:00Z');
    for (const rel of ['package.json', ...Object.keys(DIR_FILES)]) fs.utimesSync(path.join(dir, rel), at, at);
    const { bytes } = published(ctx, await ctx.run([dir]), `USER=${who}`, { name: 'example-pkg', version: '1.2.3', pathOf: '/example-pkg' });
    assert.ok(!zlib.gunzipSync(bytes).includes(who), `USER=${who}: archive に USER の値がある`);
    out.push(bytes);
  }
  assert.ok(out[0].equals(out[1]), 'USER・LOGNAME の値で添付の bytes が変わった');
});

// ---- dry-run（A-5） ----

test('npm http: dry-run は ping の 1 件だけを出し、PUT も Authorization 付きの要求も出さない。tarball と dir（A-5・C-5）', async (t) => {
  for (const kind of ['tarball', 'dir']) {
    const ctx = await setup(t);
    const target = kind === 'dir' ? makeDir(ctx, dirPkg(), DIR_FILES) : makeTgz(ctx, { name: 'example-pkg', version: '1.2.3' });
    const r = await ctx.run(['--dry-run', '--tag', 'next', '--access', 'public', target]);
    assert.equal(r.status, 0, `${kind}: ${r.stderr}`);
    assert.deepEqual(r.json, { ok: true, registry: null, target, targetKind: kind, name: 'example-pkg', version: '1.2.3', tag: 'next', access: 'public', dryRun: true, pingSkipped: false }, kind);
    assert.equal(ctx.A.requests.length, 1, `${kind}: 要求は 1 件`);
    assert.equal(ctx.A.pings().length, 1, `${kind}: ping は 1 件`);
    assert.equal(ctx.A.puts().length, 0, `${kind}: PUT が出た`);
    assert.equal(ctx.A.withAuth().length, 0, `${kind}: Authorization 付きの要求が出た`);
    assert.equal(ctx.B.requests.length, 0, kind);
    quiet(ctx, r, kind);
  }
});

// ---- 子 process 0 件（A-6） ----

test('npm http: PATH が空の dir だけでも、tarball と dir の publish が通る（A-6）', async (t) => {
  for (const kind of ['tarball', 'dir']) {
    const ctx = await setup(t, { emptyPath: true });
    const target = kind === 'dir' ? makeDir(ctx, dirPkg(), DIR_FILES) : makeTgz(ctx, { name: 'example-pkg', version: '1.2.3' });
    published(ctx, await ctx.run([target]), `PATH が空・${kind}`, { name: 'example-pkg', version: '1.2.3', pathOf: '/example-pkg' });
  }
});

test('npm http: 静的。npm の束ねた成果物に child_process の読込みが無い（A-6）', () => {
  const dist = path.join(__dirname, '..', 'tools', 'npm', 'dist');
  const files = fs.readdirSync(dist).filter((f) => f.endsWith('.mjs'));
  assert.ok(files.length > 0, '成果物が無い');
  for (const f of files) {
    assert.ok(!fs.readFileSync(path.join(dist, f), 'utf8').includes('child_process'), `${f}: child_process の語がある`);
  }
});

// ---- 宛先（A-8） ----

test('npm http: 登録先の path の prefix を保つ。ping も PUT も prefix の下へ送る（K-48・F5）', async (t) => {
  for (const [name, pathOf] of [['example-pkg', '/a/b/example-pkg'], ['@s/a', '/a/b/@s%2fa']]) {
    const ctx = await setup(t, { prefix: '/a/b/' });
    const tgz = makeTgz(ctx, { name, version: '1.0.0' });
    published(ctx, await ctx.run([tgz]), `prefix・${name}`, { name, version: '1.0.0', pathOf });
    for (const x of ctx.A.requests) assert.ok(x.url.startsWith('/a/b/'), `prefix の外へ要求が出た: ${x.url}`);
  }
});

test('npm http: prefix の外へ出る name は断り、HTTP を 1 件も出さない（K-50）', async (t) => {
  for (const name of ['../escape', '..', 'a/../../escape']) {
    const ctx = await setup(t, { prefix: '/a/b/' });
    const tgz = makeTgz(ctx, { name, version: '1.0.0' });
    const r = await ctx.run([tgz]);
    assert.equal(r.status, 1, `${name}: 終了 code`);
    assert.equal(r.json && r.json.ok, false, `${name}: ok`);
    assert.equal(ctx.A.requests.length, 0, `${name}: HTTP は 0 件（K-50。URL の検査は ping より先。14.3 の 8）: ${ctx.A.requests.map((x) => x.method + ' ' + x.url)}`);
    assert.equal(ctx.B.requests.length, 0, name);
    quiet(ctx, r, name);
  }
});

test('npm http: ping と PUT の応答の値で宛先を決めない（K-52）', async (t) => {
  let other = '';
  const ctx = await setup(t, {
    // ping と PUT の両方の応答の本文・header に、2 つ目の合成の registry の URL を入れる。
    handler: (rec) => ({ status: rec.method === 'PUT' ? 201 : 200, headers: { 'x-registry': other, 'content-location': other }, body: { ok: true, registry: other, base: other, url: other } }),
  });
  other = ctx.B.url;
  const tgz = makeTgz(ctx, { name: 'example-pkg', version: '1.2.3' });
  published(ctx, await ctx.run([tgz]), '応答に別の registry', { name: 'example-pkg', version: '1.2.3', pathOf: '/example-pkg' });
});

// ---- publishConfig の tag・access（A-14・S2） ----

test('npm http: 引数が無い時は publishConfig.tag・access を送る値に採り、結果の tag・access は null のまま。引数が在れば引数が優先（A-14）', async (t) => {
  const pkg = { name: '@s/a', version: '0.0.1', publishConfig: { tag: 'beta', access: 'public' } };
  for (const kind of ['tarball', 'dir']) {
    const mk = (ctx) => (kind === 'dir' ? makeDir(ctx, { ...pkg, files: ['index.js'] }, { 'index.js': '1\n' }) : makeTgz(ctx, pkg));
    const c1 = await setup(t);
    const r1 = await c1.run([mk(c1)]);
    const p1 = published(c1, r1, `publishConfig・${kind}`, { name: '@s/a', version: '0.0.1', pathOf: '/@s%2fa' });
    assert.deepEqual(p1.body['dist-tags'], { beta: '0.0.1' }, kind);
    assert.equal(p1.body.access, 'public', kind);
    assert.equal(r1.json.tag, null, kind);
    assert.equal(r1.json.access, null, kind);

    const c2 = await setup(t);
    const r2 = await c2.run(['--tag', 'next', '--access', 'restricted', mk(c2)]);
    const p2 = published(c2, r2, `引数が優先・${kind}`, { name: '@s/a', version: '0.0.1', pathOf: '/@s%2fa' });
    assert.deepEqual(p2.body['dist-tags'], { next: '0.0.1' }, kind);
    assert.equal(p2.body.access, 'restricted', kind);
    assert.equal(r2.json.tag, 'next', kind);
    assert.equal(r2.json.access, 'restricted', kind);
  }
});

// ---- 届かない registry（A-1） ----

test('npm http: 届かない登録先（閉じた port）では、数秒以内に ok:false を返す。dry-run でも同じ（A-1・14.4.2）', async (t) => {
  for (const extra of [[], ['--dry-run']]) {
    const ctx = await setup(t);
    const closed = await R.startRegistry();
    const url = closed.url;
    await closed.close();
    const tgz = makeTgz(ctx, { name: 'example-pkg', version: '1.2.3' });
    const at = Date.now();
    const r = await ctx.run([...extra, tgz], { input: R.stdinOf(R.privateCred(url)) });
    assert.equal(r.status, 1, r.stderr);
    assert.ok(Date.now() - at < 15_000, '返りが遅い');
    assert.equal(r.json && r.json.ok, false);
    assert.match(r.json.error, /registry に届かない/);
    assert.match(r.json.error, /ローカルネットワーク制限/);
    assert.equal(ctx.A.requests.length + ctx.B.requests.length, 0);
    quiet(ctx, r, '届かない');
  }
});
