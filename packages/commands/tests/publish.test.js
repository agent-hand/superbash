'use strict';
// publish の 5 つの葉（npm publish・github repo create・github release create・gitea repo create・gitea release create）:
// manifest（入れ子）と CLI の整合、組み立てた argv・API の要求・出力・秘密の伏せ。
// 偽の npm・gh（PATH の先の stub）、127.0.0.1 の偽の Gitea API server、偽の HOME だけを使う。

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');

const { EXIT } = require('../src/lib/errors.ts');
const { makeRedactor } = require('../src/lib/secrets.ts');
const { buildArgv: headArgv, leaves } = require('./helpers/spec-in');
const { MANIFEST, rmTmp } = require('./helpers/env');
const H = require('./helpers/publish');
const R = require('./helpers/npm-registry');
const { loadDef } = require('./helpers/cli-def');

const manifest = JSON.parse(fs.readFileSync(MANIFEST, 'utf8'));
// 主体は npm・github・gitea（それぞれが bin）。並びの名前の頭の語が主体で、葉の argv の頭（head）には入らない。
const pubTops = manifest.commands.filter((c) => H.TOOLS.includes(c.tool));
const pubLeaves = pubTops.flatMap((c) => leaves(manifest, c.tool));
const leaf = (name) => {
  const hit = pubLeaves.find((l) => l.name === name);
  if (!hit) throw new Error(`葉が無い: ${name}`);
  return hit;
};
/** 主体の名前を頭に付けた argv（H.runPublish と parse が受ける形）。 */
const buildArgv = (l, args) => [l.top.tool, ...headArgv(l, args)];
const defs = Object.fromEntries(H.TOOLS.map((tool) => [tool, loadDef(tool).parse])); // citty の定義を、入口（cli.ts）と同じ検査・読み方で使う
/** [主体, ...argv] を読む。subcommand は主体を含む並びの名前。 */
function parse([tool, ...rest]) {
  const got = defs[tool](rest);
  return { subcommand: `${tool} ${got.subcommand}`, values: got.values };
}
const NAMES = ['npm publish', 'github repo create', 'github release create', 'gitea repo create', 'gitea release create', 'gitea credential register'];

const REGISTRY = 'http://registry.example.invalid:4873/';
const OTHER_REGISTRY = 'http://other.example.invalid:4873/';

/** 作業 dir・偽の bin・偽の HOME・record dir を作る。 */
function setup(t, { extra = {} } = {}) {
  const work = H.makeTmp('publish-test-');
  t.after(() => rmTmp(work));
  const bin = H.makeFakeBin(path.join(work, 'bin'));
  const { home } = H.makeFakeHome(work);
  const record = path.join(work, 'record');
  fs.mkdirSync(record);
  const env = H.baseEnv({ home, bin, work, extra: { FAKE_RECORD: record, ...extra } });
  // opts.input を渡すと、その文字列を CLI の stdin に流す（秘密を argv・env に載せない入口のため）。
  const run = (args, more = {}, opts = {}) => H.runPublish(args, { env: { ...env, ...more }, cwd: work, ...opts });
  return { work, home, record, env, run };
}

function makePackage(work, pkg) {
  const dir = path.join(work, 'pkg');
  fs.mkdirSync(dir, { recursive: true });
  fs.writeFileSync(path.join(dir, 'package.json'), JSON.stringify(pkg));
  return dir;
}

const noLeak = (r, ...secrets) => {
  for (const s of secrets) {
    assert.ok(!r.stdout.includes(s), `stdout に ${s}`);
    assert.ok(!r.stderr.includes(s), `stderr に ${s}`);
  }
};

// ---- spec と CLI の整合 ----

test('manifest の木: 上の要素は npm・github・gitea（各 spec.subcommand に同じ語）、葉は 6 つ、版は 0.9.0、PR と CI の command は無い', () => {
  assert.deepEqual(pubTops.map((c) => [c.name, c.tool, c.version]), [
    ['npm', 'npm', '0.9.0'],
    ['github', 'github', '0.9.0'],
    ['gitea', 'gitea', '0.9.0'],
  ]);
  assert.deepEqual(pubLeaves.map((l) => l.name), NAMES);
  assert.deepEqual(pubLeaves.map((l) => [l.top.tool, ...l.head].join(' ')), NAMES, '主体の名前 + 葉の argv の頭は並びの名前と同じ');
  const github = pubTops.find((c) => c.name === 'github');
  assert.deepEqual(github.subcommands.map((c) => [c.name, c.subcommands.map((x) => x.name)]), [
    ['repo', ['create']],
    ['release', ['create']],
  ]);
  assert.ok(!pubLeaves.some((l) => /(^|\s)(pr|pull|merge|ci|run|status)(\s|$)/.test(l.name)));
});

test('usage と終了 code は葉の spec と同じ（引数の定義の照合は citty.test.js）', () => {
  for (const l of pubLeaves) {
    const s = l.node.spec;
    // usage は MCP で呼ぶ name（並びの名前）と同じ形で始まる（tool 名の publish を頭に付けない）
    assert.ok(s.usage === l.name || s.usage.startsWith(`${l.name} `), s.usage);
    assert.ok(!/^publish\s/.test(s.usage), `${l.name}: usage の頭に tool 名を付けない: ${s.usage}`);
    for (const o of Object.values(s.in.options)) assert.ok(s.usage.includes(o.flag), `${l.name} の usage に ${o.flag}`);
    for (const p of s.in.positionals) assert.ok(s.usage.includes(`<${p.name}>`), `${l.name} の usage に <${p.name}>`);
    for (const code of Object.keys(s.out.exitCodes)) {
      assert.ok(Object.values(EXIT).includes(Number(code)), `${l.name} の終了 code ${code}`);
    }
  }
});

test('終了 code 4 の説明は、その葉が実際に要る物だけを挙げる（gitea は gh を使わない・git の credential で動く）', () => {
  for (const name of ['gitea repo create', 'gitea release create']) {
    const four = leaf(name).node.spec.out.exitCodes['4'];
    assert.ok(!/\bgh\b/.test(four), `${name}: gh を挙げない: ${four}`);
    assert.ok(/git/.test(four), `${name}: git を挙げる: ${four}`);
  }
  for (const name of ['github repo create', 'github release create']) {
    assert.ok(/gh/.test(leaf(name).node.spec.out.exitCodes['4']), `${name}: gh を挙げる`);
  }
  assert.ok(/npm/.test(leaf('npm publish').node.spec.out.exitCodes['4']));
});

test('組んだ argv（`--` を含む）を CLI が同じ値に読み戻す（shell の記号・`-` で始まる値も）', () => {
  const cases = [
    ['npm publish', { registry: REGISTRY, target: 'a b;$(id)`id`*', tag: 'next', access: 'public', dryRun: true }],
    ['npm publish', { target: '-pkg.tgz' }],
    ['github repo create', { repo: 'example/name', visibility: 'public', description: '--説明 "x" & y' }],
    ['github release create', { repo: 'example/name', tag: 'v1.0.0', title: 'T', notesFile: 'n.md', target: 'main', draft: true, prerelease: true, assets: 'a.zip,b.zip' }],
    ['gitea repo create', { url: 'http://127.0.0.1:1', repo: 'example/name' }],
    ['gitea release create', { url: 'http://127.0.0.1:1', repo: 'example/name', tag: 'v1' }],
  ];
  for (const [name, args] of cases) {
    const l = leaf(name);
    const got = parse(buildArgv(l, args));
    const expected = { ...args };
    for (const [key, o] of Object.entries(l.node.spec.in.options)) if (o.type === 'boolean' && expected[key] === undefined) expected[key] = false;
    assert.equal(got.subcommand, l.name);
    assert.deepEqual(got.values, expected, name);
  }
  assert.deepEqual(buildArgv(leaf('npm publish'), { target: 'p', tag: 't', access: 'public', dryRun: true }), [
    'npm', 'publish', '--tag', 't', '--access', 'public', '--dry-run', '--', 'p',
  ]);
  assert.deepEqual(buildArgv(leaf('github release create'), { repo: 'a/b', tag: 'v1', draft: true }), [
    'github', 'release', 'create', '--draft', '--', 'a/b', 'v1',
  ]);
  // `--` が無ければ、`-` で始まる値は option と読まれて誤りになる。
  assert.throws(() => parse(['npm', 'publish', '-pkg.tgz']), (e) => e.exitCode === EXIT.USAGE);
});

test('help は `<bin> help [<並び>]`: 全体・葉・群を出す。未知・古い名前・任意の command 文字列は受けない', async (t) => {
  const { run } = setup(t);
  for (const top of pubTops) {
    for (const argv of [[top.tool, 'help'], [top.tool]]) {
      const all = await run(argv);
      assert.equal(all.status, 0, all.stderr);
      assert.equal(all.json.tool, top.tool);
      assert.deepEqual(all.json.commands, [top], argv.join(' '));
    }
  }
  for (const l of pubLeaves) {
    assert.deepEqual((await run([l.top.tool, 'help', ...l.name.split(' ')])).json, l.node, l.name);
    assert.deepEqual((await run([l.top.tool, 'help', ...l.head])).json, l.node, `${l.name}（主体の名前を省く）`);
    assert.deepEqual((await run([l.top.tool, 'help', l.name])).json, l.node, `${l.name}（1 つの引数）`);
  }
  assert.deepEqual((await run(['github', 'help', 'github', 'release', 'create'])).json, leaf('github release create').node);
  assert.deepEqual((await run(['github', 'help', 'github'])).json, pubTops[1], '群も引ける');
  assert.deepEqual((await run(['github', 'help', 'github', 'release'])).json, pubTops[1].subcommands[1]);
  const bad = [['nope'], ['github', 'nope'], ['npm-publish'], ['verdaccio-publish'], ['github-repo-create'], ['create'], ['npm'], ['gitea', 'repo']];
  for (const words of bad) assert.equal((await run(['github', 'help', ...words])).status, EXIT.USAGE, words.join(' '));
  for (const argv of [
    ['github', 'pr-create', 'x'], ['npm', 'npm-publish', 'x'], ['npm', 'verdaccio-publish', 'x'], ['github', 'github-repo-create', 'a/b'], ['github', 'npm', 'publish', 'x'],
    ['npm', 'publish', '--exec', 'id', 'x'], ['npm', 'publish'], ['github', 'repo'], ['github', 'release'], ['gitea', 'repo'],
  ]) {
    assert.equal((await run(argv)).status, EXIT.USAGE, argv.join(' '));
  }
});

test('静的: github・gitea・npm の code（src/）は curl も shell も使わない', () => {
  const files = [];
  function walk(d) {
    for (const e of fs.readdirSync(d, { withFileTypes: true })) {
      if (e.isDirectory()) walk(path.join(d, e.name));
      else if (e.name.endsWith('.ts')) files.push(path.join(d, e.name));
    }
  }
  for (const d of ['lib', 'github', 'gitea', 'npm']) walk(path.join(__dirname, '..', 'src', d));
  assert.ok(files.length > 0);
  for (const f of files) {
    const text = fs.readFileSync(f, 'utf8');
    assert.equal(/['"`]curl['"`]/.test(text), false, f);
    assert.equal(/child_process['"]\)\.(exec|execSync)\b/.test(text), false, f);
  }
});

// ---- 秘密の伏せ ----

test('redactor: 形による伏せと値による伏せ', () => {
  const { redact, add } = makeRedactor(['env-secret-value-xyz']);
  add('runtime-token-abcdef');
  const text = [
    '//registry.example.invalid/:_authToken=abc123',
    `token ${H.FAKE.npmToken} ${H.FAKE.ghToken}`,
    'Authorization: token runtime-token-abcdef',
    'https://user:pw@git.example.invalid/x',
    'env-secret-value-xyz',
  ].join('\n');
  const out = redact(text);
  for (const s of ['abc123', H.FAKE.npmToken, H.FAKE.ghToken, 'runtime-token-abcdef', 'user:pw', 'env-secret-value-xyz']) {
    assert.ok(!out.includes(s), `${s} が残る: ${out}`);
  }
  assert.ok(out.includes('git.example.invalid/x'));
});

// ---- npm publish ----

// 葉は npm CLI を起こさず、登録済みの registry へ直接 HTTP を出す（ADR 0002、#106 仕様 docs/specs/npm-credential-use.md の 14.1・14.12）。
// ここは旧 publish の公開の契約（14.1 の表）の「変えない」「改まる」の行を、loopback の合成 registry が受けた要求で確かめる。
// 細かい成功・拒否・非露出は tests/npm-credential-use-{http,refusals,npmjs}.test.js に在る。
// 撤回した旧期待（Board の指示 bb-sufx5q。旧い試験は git の履歴に残る）:
//   - 偽の npm の argv（publish・ping の argv、--@scope:registry=、NPM_CONFIG_USERCONFIG の受渡し）: 葉が npm CLI を起こさなくなる（14.1、13.5）。
//   - 「npm が PATH に無ければ終了 code 4」: 葉が PATH の npm に依らなくなり、この失敗には届かなくなる（14.1 の表、12.11.5）。
//     EXIT.ENV の定義と manifest の終了 code の宣言は残るので、それらの試験は変えていない。
//   - pingSkipped が true になる件と「ping を省く」の行: 値は常に false になる（13.6）。
//   - --registry が無い時に publishConfig.registry を npm 自身に任せる件: 登録先と比べ、不一致は断る（ADR 0002 の D4）。

/** setup に、登録先の合成 registry（A）と、登録済みの資格情報を stdin で渡す実行（pub）を足す。 */
async function npmSetup(t, { handler } = {}) {
  const ctx = setup(t);
  const A = await R.startRegistry({ handler });
  t.after(() => A.close());
  const pub = (args, more = {}, cred = R.privateCred(A.url)) => ctx.run(['npm', 'publish', ...args], more, { input: R.stdinOf(cred) });
  return { ...ctx, A, pub };
}

/** npm CLI（偽の npm の publish・ping）を 1 度も起こさず、登録済みの token を出力に出さない。 */
function noNpmCli(ctx, r, label) {
  assert.equal(H.readRecords(ctx.record).length, 0, `${label}: npm CLI（publish）を起こした`);
  assert.equal(H.readPings(ctx.record).length, 0, `${label}: npm CLI（ping）を起こした`);
  noLeak(r, R.TOKEN);
}

test('npm publish: --registry が無ければ結果の registry は null。--tag・--access は結果に載り、dry-run は token の無い ping の 1 件だけ（14.1・A-5）', async (t) => {
  const ctx = await npmSetup(t);
  const dir = makePackage(ctx.work, { name: 'example-pkg', version: '1.2.3' });
  const r = await ctx.pub(['--tag', 'next', '--access', 'public', '--dry-run', dir]);
  assert.equal(r.status, 0, r.stderr);
  assert.deepEqual(r.json, {
    ok: true, registry: null, target: dir, targetKind: 'dir', name: 'example-pkg', version: '1.2.3',
    tag: 'next', access: 'public', dryRun: true, pingSkipped: false,
  });
  assert.deepEqual(ctx.A.requests.map((x) => [x.method, x.url]), [['GET', '/-/ping']]);
  assert.equal(ctx.A.withAuth().length, 0, 'ping に Authorization を付けない');
  noNpmCli(ctx, r, 'dry-run');
});

test('npm publish: --registry は option で受け、相対 path は cwd から絶対 path に。scope 付きの name は登録先へ escape した path で送る（14.1・14.4.3）', async (t) => {
  const ctx = await npmSetup(t);
  makePackage(ctx.work, { name: '@example/scoped', version: '0.0.1' });
  const r = await ctx.pub(['--registry', ctx.A.url, '--', 'pkg']);
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.json.registry, ctx.A.url);
  assert.equal(r.json.target, path.join(ctx.work, 'pkg'));
  assert.equal(r.json.tag, null);
  assert.equal(r.json.access, null);
  const puts = ctx.A.puts();
  assert.equal(puts.length, 1);
  assert.equal(puts[0].url.toLowerCase(), '/@example%2fscoped');
  assert.equal(puts[0].headers.authorization, `Bearer ${R.TOKEN}`);
  noNpmCli(ctx, r, 'scope 付き');
});

test('npm publish: tarball も受ける（名前と版は tarball の package.json から）', async (t) => {
  const ctx = await npmSetup(t);
  const tgz = R.makeTarball(path.join(ctx.work, 'tar-pkg-2.0.0.tgz'), { 'package/package.json': JSON.stringify({ name: 'tar-pkg', version: '2.0.0' }) });
  const r = await ctx.pub(['--registry', ctx.A.url, tgz]);
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.json.targetKind, 'tarball');
  assert.equal(r.json.name, 'tar-pkg');
  assert.equal(r.json.version, '2.0.0');
  assert.equal(r.json.registry, ctx.A.url);
  assert.deepEqual(ctx.A.puts().map((x) => x.url), ['/tar-pkg']);
  noNpmCli(ctx, r, 'tarball');
});

test('publish の前に、登録先の registry へ届くかを token の無い GET で確かめる（dry-run でも。--registry の有無に依らない）', async (t) => {
  const ctx = await npmSetup(t);
  const dir = makePackage(ctx.work, { name: 'example-pkg', version: '1.0.0' });
  const withReg = await ctx.pub(['--registry', ctx.A.url, '--dry-run', dir]);
  assert.equal(withReg.status, 0, withReg.stderr);
  const withoutReg = await ctx.pub(['--dry-run', dir]);
  assert.equal(withoutReg.status, 0, withoutReg.stderr);
  assert.equal(ctx.A.pings().length, 2, 'ping は 2 回');
  assert.equal(ctx.A.requests.length, 2, 'ping の他の要求は無い');
  assert.equal(ctx.A.withAuth().length, 0);
  noNpmCli(ctx, withoutReg, 'ping');
});

test('npm publish: scope 付き・publishConfig.registry 付きの package でも ping を省かない（pingSkipped は常に false。13.6）', async (t) => {
  const ctx = await npmSetup(t);
  const scoped = makePackage(ctx.work, { name: '@example/scoped', version: '1.0.0' });
  const a = await ctx.pub(['--dry-run', scoped]);
  assert.equal(a.status, 0, a.stderr);
  assert.equal(a.json.pingSkipped, false);
  assert.doesNotMatch(a.stderr, /ping を省く/);

  const pc = path.join(ctx.work, 'withpc');
  fs.mkdirSync(pc);
  fs.writeFileSync(path.join(pc, 'package.json'), JSON.stringify({ name: 'plain', version: '1.0.0', publishConfig: { registry: ctx.A.url } }));
  const b = await ctx.pub(['--dry-run', pc]);
  assert.equal(b.status, 0, b.stderr);
  assert.equal(b.json.pingSkipped, false);
  assert.equal(b.json.registry, null, '結果の registry は明示の引数の値だけ（F11）');

  assert.equal(ctx.A.pings().length, 2, 'どちらも ping する');
  assert.equal(ctx.A.puts().length, 0);
  noNpmCli(ctx, b, 'pingSkipped');
});

test('npm publish: 届かない registry（閉じた port）では、すぐ ok:false を返し publish を送らない', async (t) => {
  const ctx = await npmSetup(t);
  const dir = makePackage(ctx.work, { name: 'example-pkg', version: '1.0.0' });
  const closed = await R.startRegistry();
  await closed.close(); // 閉じた port
  for (const extra of [[], ['--dry-run']]) {
    const started = Date.now();
    const r = await ctx.pub(['--registry', closed.url, ...extra, dir], {}, R.privateCred(closed.url));
    assert.ok(Date.now() - started < 5000, '数秒以内に返る');
    assert.equal(r.status, EXIT.FAIL, r.stderr);
    assert.equal(r.json.ok, false);
    assert.equal(r.json.registry, closed.url);
    assert.match(r.json.error, /registry に届かない/);
    assert.match(r.json.error, /ローカルネットワーク制限/);
    noNpmCli(ctx, r, '届かない registry');
  }
  assert.equal(closed.requests.length, 0);
  assert.equal(ctx.A.requests.length, 0, '別の registry へ要求を出さない');
});

test('npm publish: 届く registry では ping の後に PUT を 1 件だけ送る', async (t) => {
  const ctx = await npmSetup(t);
  const dir = makePackage(ctx.work, { name: 'example-pkg', version: '1.0.0' });
  const r = await ctx.pub(['--registry', ctx.A.url, dir]);
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.json.ok, true);
  assert.deepEqual(ctx.A.requests.map((x) => [x.method, x.url]), [['GET', '/-/ping'], ['PUT', '/example-pkg']]);
  assert.ok(!('authorization' in ctx.A.requests[0].headers), 'ping に Authorization を付けない');
  assert.equal(ctx.A.requests[1].headers.authorization, `Bearer ${R.TOKEN}`);
  noNpmCli(ctx, r, '届く registry');
});

test('npm publish: 失敗の message と環境の秘密は伏せる・使い方の誤り・publishConfig の食い違い', async (t) => {
  const ctx = await npmSetup(t, {
    handler: (rec) => (rec.method === 'PUT' ? { status: 403, body: { error: `forbidden ${H.FAKE.npmToken} ${H.FAKE.envSecret} ${rec.headers.authorization}` } } : undefined),
  });
  const dir = makePackage(ctx.work, { name: 'example-pkg', version: '1.0.0' });
  const r = await ctx.pub([dir], {
    NPM_TOKEN: H.FAKE.envSecret,
    NPM_CONFIG_ALWAYS_AUTH: 'true', // 名前が AUTH の変数の値 true で、出力の JSON を壊さない
  });
  assert.equal(r.status, 1);
  assert.ok(r.json, `stdout が JSON でない: ${r.stdout}`);
  assert.equal(r.json.ok, false);
  assert.equal(r.json.dryRun, false);
  assert.match(r.json.error, /npm publish が失敗/);
  assert.equal(ctx.A.puts().length, 1, 'PUT は 1 件だけ（再試行なし）');
  noLeak(r, H.FAKE.npmToken, H.FAKE.envSecret);
  noNpmCli(ctx, r, 'publish の失敗');

  const before = ctx.A.requests.length;
  for (const args of [['--access', 'secret', dir], ['--tag', '-x', dir], [path.join(ctx.work, 'nope')], [path.join(ctx.work, 'pkg', 'package.json')]]) {
    const bad = await ctx.pub(args);
    assert.equal(bad.status, EXIT.USAGE, args.join(' '));
  }

  const other = path.join(ctx.work, 'other');
  fs.mkdirSync(other);
  fs.writeFileSync(path.join(other, 'package.json'), JSON.stringify({ name: 'x', version: '1.0.0', publishConfig: { registry: OTHER_REGISTRY } }));
  const mismatch = await ctx.pub(['--registry', ctx.A.url, other]);
  assert.equal(mismatch.status, 1);
  assert.match(mismatch.json.error, /publishConfig\.registry/);
  // --registry が無くても、publishConfig.registry が登録先と違えば断る（ADR 0002 の D4）。
  const dflt = await ctx.pub([other]);
  assert.equal(dflt.status, 1, dflt.stderr);
  assert.equal(dflt.json.ok, false);
  assert.equal(ctx.A.requests.length, before, '使い方の誤り・宛先の不一致では HTTP を出さない');
  noNpmCli(ctx, dflt, '宛先の不一致');
});

test('npm publish: --registry の不正（URL でない・http か https 以外・認証情報つき）は使い方の誤り（終了 code 2）', async (t) => {
  const ctx = await npmSetup(t);
  const dir = makePackage(ctx.work, { name: 'p', version: '1.0.0' });
  for (const bad of ['not a url', 'ftp://x.example.invalid/', 'http://user:pw@x.example.invalid/', 'http://x.example.invalid/?a=b']) {
    const r = await ctx.pub(['--registry', bad, dir]);
    assert.equal(r.status, EXIT.USAGE, bad);
    noLeak(r, 'user:pw');
    noNpmCli(ctx, r, bad);
  }
  assert.equal(ctx.A.requests.length, 0);
});

test('npm が PATH に無くても publish できる（葉は PATH の npm に依らない。旧い「終了 code 4」の期待は撤回。A-6）', async (t) => {
  const ctx = await npmSetup(t);
  const dir = makePackage(ctx.work, { name: 'p', version: '1.0.0' });
  const r = await H.runPublish(['npm', 'publish', dir], { env: { ...ctx.env, PATH: '/nonexistent' }, cwd: ctx.work, input: R.stdinOf(R.privateCred(ctx.A.url)) });
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.json.ok, true);
  assert.equal(ctx.A.puts().length, 1);
  noLeak(r, R.TOKEN);
});

// ---- GitHub（偽の gh） ----

test('github repo create: gh repo create の argv と出力（URL は gh が返した物だけ）', async (t) => {
  const { record, run } = setup(t);
  const r = await run(['github', 'repo', 'create', '--visibility', 'public', '--description', '--説明 "q"', 'example/new-repo']);
  assert.equal(r.status, 0, r.stderr);
  assert.deepEqual(r.json, { ok: true, repo: 'example/new-repo', visibility: 'public', url: 'https://gh.example.invalid/example/new-repo' });
  const [rec] = H.readRecords(record);
  assert.deepEqual(rec.args, ['repo', 'create', 'example/new-repo', '--public', '--description=--説明 "q"']);

  const dflt = await run(['github', 'repo', 'create', 'example/other']);
  assert.equal(dflt.json.visibility, 'private');
  assert.ok(H.readRecords(record).some((x) => x.args.includes('--private')));
  for (const bad of [['--visibility', 'secret', 'a/b'], ['no-slash'], ['a/b/c'], ['-a/b']]) {
    assert.equal((await run(['github', 'repo', 'create', ...bad])).status, EXIT.USAGE, bad.join(' '));
  }

  // gh が URL を返さなければ、自分で組まず null。
  const none = await run(['github', 'repo', 'create', 'example/nourl'], { FAKE_NO_URL: '1' });
  assert.equal(none.status, 0, none.stderr);
  assert.deepEqual(none.json, { ok: true, repo: 'example/nourl', visibility: 'private', url: null });
});

test('github repo create: 失敗は終了 code 1 で、gh の message の秘密を伏せる。gh が無ければ 4', async (t) => {
  const { env, work, run } = setup(t);
  const r = await run(['github', 'repo', 'create', 'example/x'], {
    GH_TOKEN: H.FAKE.ghToken,
    FAKE_EXIT: '1',
    FAKE_STDERR: `HTTP 401 bad credentials ${H.FAKE.ghToken}`,
  });
  assert.equal(r.status, 1);
  assert.match(r.json.error, /repo の作成が失敗/);
  noLeak(r, H.FAKE.ghToken);
  const none = await H.runPublish(['github', 'repo', 'create', 'example/x'], { env: { ...env, PATH: '/nonexistent' }, cwd: work });
  assert.equal(none.status, EXIT.ENV);
});

test('github release create: gh release create の argv（asset・notes・target・draft・prerelease）', async (t) => {
  const { work, record, run } = setup(t);
  fs.writeFileSync(path.join(work, 'notes.md'), 'body');
  fs.writeFileSync(path.join(work, 'a.zip'), 'a');
  fs.writeFileSync(path.join(work, 'b.zip'), 'b');
  const r = await run([
    'github', 'release', 'create', '--title', 'Title X', '--notes-file', 'notes.md', '--target', 'main', '--draft', '--prerelease',
    '--assets', 'a.zip,b.zip', '--', 'example/repo', 'v1.0.0',
  ]);
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.json.url, 'https://gh.example.invalid/example/repo/releases/tag/v1.0.0');
  assert.deepEqual(r.json.assets, [path.join(work, 'a.zip'), path.join(work, 'b.zip')]);
  const [rec] = H.readRecords(record);
  assert.deepEqual(rec.args, [
    'release', 'create', 'v1.0.0', path.join(work, 'a.zip'), path.join(work, 'b.zip'), '--repo=example/repo', '--title=Title X',
    `--notes-file=${path.join(work, 'notes.md')}`, '--target=main', '--draft', '--prerelease',
  ]);

  const min = await run(['github', 'release', 'create', 'example/repo', 'v2']);
  assert.equal(min.status, 0, min.stderr);
  const rec2 = H.readRecords(record).find((x) => x.args[2] === 'v2');
  assert.deepEqual(rec2.args, ['release', 'create', 'v2', '--repo=example/repo', '--title=v2', '--notes=']);

  const nourl = await run(['github', 'release', 'create', 'example/repo', 'v3'], { FAKE_NO_URL: '1' });
  assert.equal(nourl.status, 0, nourl.stderr);
  assert.equal(nourl.json.url, null, 'gh が URL を返さなければ自分で組まない');

  for (const bad of [['example/repo', '--bad'], ['example/repo', 'v1', '--x'], ['--assets', 'missing.zip', 'example/repo', 'v1'], ['--notes-file', 'missing.md', 'example/repo', 'v1']]) {
    assert.equal((await run(['github', 'release', 'create', ...bad])).status, EXIT.USAGE, bad.join(' '));
  }
});

// ---- Gitea（127.0.0.1 の偽の API server と、偽の HOME の git credential） ----

async function giteaSetup(t, serverOpts = {}) {
  const ctx = setup(t);
  const server = await H.startFakeGitea({ token: H.FAKE.giteaToken, ...serverOpts });
  t.after(() => server.close());
  const credRecord = path.join(ctx.work, 'cred.log');
  const extra = { FAKE_CRED_VALUE: H.FAKE.giteaToken, FAKE_CRED_RECORD: credRecord };
  // cmd（['gitea', 'repo', 'create']）の直後に --url（呼ぶ時の引数）を足して呼ぶ。
  const grun = (cmd, args, more = {}) => ctx.run([...cmd, '--url', server.url, ...args], { ...extra, ...more });
  return { ...ctx, server, credRecord, grun };
}
const REPO = ['gitea', 'repo', 'create'];
const REL = ['gitea', 'release', 'create'];

test('gitea repo create: user の repo（owner が token の持ち主）と organization の repo。token は git credential fill から', async (t) => {
  const { server, credRecord, grun } = await giteaSetup(t);
  const r = await grun(REPO, ['--visibility', 'public', '--description', 'desc', `${H.FAKE.giteaUser}/mine`]);
  assert.equal(r.status, 0, r.stderr);
  assert.deepEqual(r.json, { ok: true, repo: `${H.FAKE.giteaUser}/mine`, visibility: 'public', url: `${server.url}/${H.FAKE.giteaUser}/mine` });
  const [who, req] = server.requests;
  assert.equal(who.method, 'GET');
  assert.equal(who.url, '/api/v1/user', 'token の持ち主を引く');
  assert.equal(req.method, 'POST');
  assert.equal(req.url, '/api/v1/user/repos');
  assert.equal(req.headers.authorization, `token ${H.FAKE.giteaToken}`);
  assert.deepEqual(JSON.parse(req.body.toString()), { name: 'mine', private: false, description: 'desc' });
  noLeak(r, H.FAKE.giteaToken);

  const org = await grun(REPO, ['example-org/theirs']);
  assert.equal(org.status, 0, org.stderr);
  assert.equal(server.requests[3].url, '/api/v1/orgs/example-org/repos');
  assert.equal(JSON.parse(server.requests[3].body.toString()).private, true, '既定は private');

  // git credential fill には protocol・host（port 付き）が渡る（username は渡さない）。
  const input = JSON.parse(fs.readFileSync(credRecord, 'utf8').split('\n')[0]);
  assert.match(input, /protocol=http\n/);
  assert.ok(input.includes(`host=${server.host}\n`), input);
  assert.ok(!/username=/.test(input), input);
});

test('gitea repo create: API が url を返さなければ自分で組まず null', async (t) => {
  const { grun } = await giteaSetup(t, {
    handler: (req) => (req.method === 'POST' ? { status: 201, body: { name: 'x' } } : null),
  });
  const r = await grun(REPO, [`${H.FAKE.giteaUser}/x`]);
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.json.url, null);
});

test('gitea repo create: 失敗（API の message に token が混ざっても伏せる）・--url が無いのは使い方の誤り・token の不足は終了 code 4', async (t) => {
  const { server, grun, env, work } = await giteaSetup(t, {
    handler: (req) => (req.url.endsWith('/user/repos') ? { status: 409, body: { message: `repo exists (${H.FAKE.giteaToken})` } } : null),
  });
  const r = await grun(REPO, [`${H.FAKE.giteaUser}/dup`]);
  assert.equal(r.status, 1);
  assert.match(r.json.error, /HTTP 409/);
  noLeak(r, H.FAKE.giteaToken);

  const noUrl = await H.runPublish(['gitea', 'repo', 'create', 'a/b'], { env, cwd: work });
  assert.equal(noUrl.status, EXIT.USAGE);
  assert.match(noUrl.stderr, /--url/);
  for (const bad of ['not a url', 'ftp://x.example.invalid/', 'http://user:pw@x.example.invalid/', 'http://x.example.invalid/?a=b']) {
    const b = await H.runPublish(['gitea', 'repo', 'create', '--url', bad, 'a/b'], { env, cwd: work });
    assert.equal(b.status, EXIT.USAGE, bad);
    noLeak(b, 'user:pw');
  }
  assert.equal(server.requests.length, 2, 'ここまでの API の要求は、最初の呼び出しの 2 回（user と repos）だけ');

  const noToken = await grun(REPO, ['a/b'], { FAKE_CRED_NONE: '1' });
  assert.equal(noToken.status, EXIT.ENV);
  assert.match(noToken.json.error, /token が取れない/);
  assert.equal(server.requests.length, 2, 'token が無ければ API を呼ばない');
});

test('gitea repo create: redirect は追わない（別の host に token を持ち出さない）', async (t) => {
  const other = await H.startFakeGitea({ token: H.FAKE.giteaToken });
  t.after(() => other.close());
  const { grun } = await giteaSetup(t, {
    handler: () => ({ status: 307, body: {}, headers: { Location: `${other.url}/api/v1/user` } }),
  });
  const r = await grun(REPO, [`${H.FAKE.giteaUser}/x`]);
  assert.equal(r.status, 1);
  assert.match(r.json.error, /HTTP 307/);
  assert.equal(other.requests.length, 0);
});

test('gitea release create: release を作り asset を添付する（multipart）', async (t) => {
  const { work, server, grun, env } = await giteaSetup(t);
  fs.writeFileSync(path.join(work, 'notes.md'), '# notes\nbody');
  fs.writeFileSync(path.join(work, 'a.bin'), 'AAA-asset-content');
  fs.writeFileSync(path.join(work, 'b.txt'), 'BBB-asset-content');
  const r = await grun(REL, [
    '--title', 'Rel', '--notes-file', 'notes.md', '--target', 'main', '--draft', '--prerelease',
    '--assets', 'a.bin,b.txt', '--', 'example-org/repo', 'v1.0.0',
  ]);
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.json.url, `${server.url}/example-org/repo/releases/tag/v1.0.0`);
  assert.deepEqual(r.json.uploaded, [path.join(work, 'a.bin'), path.join(work, 'b.txt')]);
  const [rel, a, b] = server.requests;
  assert.equal(rel.url, '/api/v1/repos/example-org/repo/releases');
  assert.deepEqual(JSON.parse(rel.body.toString()), {
    tag_name: 'v1.0.0', name: 'Rel', body: '# notes\nbody', draft: true, prerelease: true, target_commitish: 'main',
  });
  assert.equal(a.url, '/api/v1/repos/example-org/repo/releases/100/assets?name=a.bin');
  assert.match(a.headers['content-type'], /^multipart\/form-data; boundary=/);
  assert.ok(a.body.toString().includes('name="attachment"; filename="a.bin"'));
  assert.ok(a.body.toString().includes('AAA-asset-content'));
  assert.equal(b.url, '/api/v1/repos/example-org/repo/releases/100/assets?name=b.txt');
  assert.ok(b.body.toString().includes('BBB-asset-content'));
  for (const q of server.requests) assert.equal(q.headers.authorization, `token ${H.FAKE.giteaToken}`);
  noLeak(r, H.FAKE.giteaToken);

  const min = await grun(REL, ['example-org/repo', 'v2']);
  assert.equal(min.status, 0, min.stderr);
  const body = JSON.parse(server.requests[3].body.toString());
  assert.deepEqual(body, { tag_name: 'v2', name: 'v2', body: '', draft: false, prerelease: false });

  const noUrl = await H.runPublish(['gitea', 'release', 'create', 'a/b', 'v1'], { env, cwd: work });
  assert.equal(noUrl.status, EXIT.USAGE, '--url が無い');
});

test('gitea release create: API が url を返さなければ null。asset の添付が失敗したら、作成済みの release の url と添付できた物を返す', async (t) => {
  const noUrl = await giteaSetup(t, {
    handler: (req) => (/\/releases$/.test(req.url) ? { status: 201, body: { id: 5 } } : null),
  });
  const n = await noUrl.grun(REL, ['example-org/repo', 'v9']);
  assert.equal(n.status, 0, n.stderr);
  assert.equal(n.json.url, null);

  const { work, grun } = await giteaSetup(t, {
    handler: (req) => (req.url.includes('name=bad.bin') ? { status: 500, body: { message: `boom ${H.FAKE.giteaToken}` } } : null),
  });
  fs.writeFileSync(path.join(work, 'ok.bin'), '1');
  fs.writeFileSync(path.join(work, 'bad.bin'), '2');
  const r = await grun(REL, ['--assets', 'ok.bin,bad.bin', 'example-org/repo', 'v1']);
  assert.equal(r.status, 1);
  assert.equal(r.json.ok, false);
  assert.ok(r.json.url.endsWith('/releases/tag/v1'));
  assert.deepEqual(r.json.uploaded, [path.join(work, 'ok.bin')]);
  assert.equal(r.json.failedAsset, path.join(work, 'bad.bin'));
  noLeak(r, H.FAKE.giteaToken);
});

test('gitea: project scope（SUPERBASH_PROJECT_STATE がある時）は登録した token だけを使い、git credential fill へ fallback しない', async (t) => {
  const { server, credRecord, grun, env } = await giteaSetup(t);
  const { registerProjectToken } = await import('../src/gitea/lib/credential.ts');
  const HOST_TOKEN = 'fixture-host-fallback-DDDDDDDDDDDD';
  const target = { protocol: 'http', host: server.host };
  // 保存の根は server が決めて渡す（test では HOME の下の専用 dir）。
  const ROOT = path.join(env.HOME, 'state', 'superbash', 'credentials');
  const NO_ROOT = { SUPERBASH_PROJECT_STATE: 'valid', SUPERBASH_PROJECT: 'proj-a', FAKE_CRED_VALUE: HOST_TOKEN };
  const A = { ...NO_ROOT, SUPERBASH_CREDENTIAL_ROOT: ROOT };
  const B = { ...A, SUPERBASH_PROJECT: 'proj-b' };

  // 保存の根が渡されない時は拒否（XDG や HOME へ fallback しない）。
  const noRoot = await grun(REPO, [`${H.FAKE.giteaUser}/x`], NO_ROOT);
  assert.equal(noRoot.status, EXIT.ENV, noRoot.stderr);
  assert.ok(noRoot.json.error.includes('SUPERBASH_CREDENTIAL_ROOT'), noRoot.json.error);
  noLeak(noRoot, HOST_TOKEN);
  assert.ok(!fs.existsSync(path.join(env.HOME, '.local', 'state', 'superbash')), '既定の場所を作らない');

  // 未登録・header 無し・型に合わない値は拒否。host の git credential は呼ばない。
  for (const [more, code] of [
    [A, 'not_registered'],
    [{ ...A, SUPERBASH_PROJECT_STATE: 'missing' }, 'scope_unbound'],
    [{ ...A, SUPERBASH_PROJECT_STATE: 'invalid' }, 'scope_invalid'],
    [{ ...A, SUPERBASH_PROJECT: 'bad name' }, 'scope_invalid'],
  ]) {
    const r = await grun(REPO, [`${H.FAKE.giteaUser}/x`], more);
    assert.equal(r.status, EXIT.ENV, `${code}: ${r.stderr}`);
    assert.ok(r.json.error.includes(code), r.json.error);
    noLeak(r, HOST_TOKEN);
  }
  assert.equal(server.requests.length, 0, '拒否した時は API を呼ばない');
  assert.ok(!fs.existsSync(credRecord), 'git credential fill を呼ばない');

  // proj-a に登録すると proj-a だけが使える。
  const st = await registerProjectToken(target, { ...env, ...A }, H.FAKE.giteaToken);
  assert.equal(st.state, 'ready');
  const ok = await grun(REPO, [`${H.FAKE.giteaUser}/mine`], A);
  assert.equal(ok.status, 0, ok.stderr);
  assert.equal(server.requests[1].headers.authorization, `token ${H.FAKE.giteaToken}`);
  noLeak(ok, H.FAKE.giteaToken);
  const n = server.requests.length;
  const other = await grun(REPO, [`${H.FAKE.giteaUser}/x`], B);
  assert.equal(other.status, EXIT.ENV, other.stderr);
  assert.ok(other.json.error.includes('not_registered'), other.json.error);
  assert.equal(server.requests.length, n, '別の project では API を呼ばない');
  assert.ok(!fs.existsSync(credRecord), 'git credential fill を呼ばない');
});

test('gitea credential register: token は stdin で受け、project scope に保存し、出力に出さない', async (t) => {
  const { server, credRecord, grun, env, work } = await giteaSetup(t);
  const HOST_TOKEN = 'fixture-host-fallback-EEEEEEEEEEEE';
  const ROOT = path.join(env.HOME, 'state', 'superbash', 'credentials');
  const NO_ROOT = { SUPERBASH_PROJECT_STATE: 'valid', SUPERBASH_PROJECT: 'proj-a', FAKE_CRED_VALUE: HOST_TOKEN };
  const A = { ...NO_ROOT, SUPERBASH_CREDENTIAL_ROOT: ROOT };
  const B = { ...A, SUPERBASH_PROJECT: 'proj-b' };
  const reg = (more, input, args = ['--url', server.url]) =>
    H.runPublish(['gitea', 'credential', 'register', ...args], { env: { ...env, ...more }, cwd: work, input });

  // 使い方の誤り: stdin 無し・空・空白を含む値・--url 無し・認証情報入りの --url。保存しない。
  const BAD = 'fixture-bad token-FFFFFFFF';
  for (const [input, args] of [[undefined], [''], ['\n'], [`${BAD}\n`], [`${H.FAKE.giteaToken}\n`, []], [`${H.FAKE.giteaToken}\n`, ['--url', 'http://u:p@127.0.0.1:1']]]) {
    const r = await reg(A, input, args);
    assert.equal(r.status, EXIT.USAGE, `${JSON.stringify(input)} ${JSON.stringify(args)}: ${r.stderr}`);
    noLeak(r, BAD);
    noLeak(r, H.FAKE.giteaToken);
  }
  assert.ok(!fs.existsSync(ROOT), '使い方の誤りでは保存先を作らない');

  // 保存の根・scope が無い時は拒否（既定の場所へ fallback しない）。
  for (const more of [NO_ROOT, { ...A, SUPERBASH_PROJECT_STATE: 'missing' }, { ...A, SUPERBASH_PROJECT: 'bad name' }]) {
    const r = await reg(more, `${H.FAKE.giteaToken}\n`);
    assert.equal(r.status, EXIT.ENV, r.stderr);
    assert.equal(r.json.ok, false);
    noLeak(r, H.FAKE.giteaToken);
  }
  assert.ok(!fs.existsSync(path.join(env.HOME, '.local', 'state', 'superbash')), '既定の場所を作らない');

  // 登録（末尾の改行 1 つは落とす）。API も git credential も呼ばない。出力に token を出さない。
  const ok = await reg(A, `${H.FAKE.giteaToken}\n`);
  assert.equal(ok.status, 0, ok.stderr);
  assert.deepEqual(ok.json, { ok: true, protocol: 'http', host: server.host, state: 'ready' });
  noLeak(ok, H.FAKE.giteaToken);
  assert.equal(server.requests.length, 0, '登録は API を呼ばない');
  assert.ok(!fs.existsSync(credRecord), 'git credential fill を呼ばない');

  // 登録した project だけが、その token で API を呼べる。
  const use = await grun(REPO, [`${H.FAKE.giteaUser}/mine`], A);
  assert.equal(use.status, 0, use.stderr);
  assert.equal(server.requests.at(-1).headers.authorization, `token ${H.FAKE.giteaToken}`);
  noLeak(use, H.FAKE.giteaToken);
  const n = server.requests.length;
  const other = await grun(REPO, [`${H.FAKE.giteaUser}/x`], B);
  assert.equal(other.status, EXIT.ENV, other.stderr);
  assert.ok(other.json.error.includes('not_registered'), other.json.error);
  assert.equal(server.requests.length, n, '別の project では API を呼ばない');
  assert.ok(!fs.existsSync(credRecord), 'git credential fill を呼ばない');
});

test('gitea credential register --stdin-json: url と token を stdin の 1 行の JSON で受け、出力に出さない', async (t) => {
  const { server, credRecord, grun, env, work } = await giteaSetup(t);
  const ROOT = path.join(env.HOME, 'state', 'superbash', 'credentials');
  const A = {
    SUPERBASH_PROJECT_STATE: 'valid',
    SUPERBASH_PROJECT: 'proj-a',
    SUPERBASH_CREDENTIAL_ROOT: ROOT,
    FAKE_CRED_VALUE: 'fixture-host-fallback-EEEEEEEEEEEE',
  };
  const T = H.FAKE.giteaToken;
  const BAD = 'fixture-bad token-GGGGGGGG';
  const line = (o) => JSON.stringify(o) + '\n';
  const reg = (input, args = ['--stdin-json']) =>
    H.runPublish(['gitea', 'credential', 'register', ...args], { env: { ...env, ...A }, cwd: work, input });

  // 使い方の誤り: JSON でない・object でない・key の不足や余分・token の形・url の形・--url との併用。保存しない。
  const bad = [
    [undefined],
    [`${T}\n`],
    [line([server.url, T])],
    [line({ token: T })],
    [line({ url: server.url })],
    [line({ url: server.url, token: T, extra: 'x' })],
    [line({ url: server.url, token: BAD })],
    [line({ url: server.url, token: '' })],
    [line({ url: 'http://u:p@127.0.0.1:1', token: T })],
    [line({ url: server.url, token: T }), ['--stdin-json', '--url', server.url]],
  ];
  for (const [input, args] of bad) {
    const r = await reg(input, args);
    assert.equal(r.status, EXIT.USAGE, `${JSON.stringify(args)}: ${r.stderr}`);
    noLeak(r, T, BAD);
  }
  assert.ok(!fs.existsSync(ROOT), '使い方の誤りでは保存先を作らない');

  // 登録。API も git credential も呼ばない。出力に token を出さない。
  const ok = await reg(line({ url: server.url, token: T }));
  assert.equal(ok.status, 0, ok.stderr);
  assert.deepEqual(ok.json, { ok: true, protocol: 'http', host: server.host, state: 'ready' });
  noLeak(ok, T);
  assert.equal(server.requests.length, 0, '登録は API を呼ばない');
  assert.ok(!fs.existsSync(credRecord), 'git credential fill を呼ばない');

  // 登録した project が、その token で API を呼べる。
  const use = await grun(REPO, [`${H.FAKE.giteaUser}/mine`], A);
  assert.equal(use.status, 0, use.stderr);
  assert.equal(server.requests.at(-1).headers.authorization, `token ${T}`);
  noLeak(use, T);
});
