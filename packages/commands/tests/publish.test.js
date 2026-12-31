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
const NAMES = ['npm publish', 'npm credential register', 'github repo create', 'github release create', 'github credential register', 'gitea repo create', 'gitea release create', 'gitea credential register'];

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

test('manifest の木: 上の要素は npm・github・gitea（各 spec.subcommand に同じ語）、葉は 7 つ、版は 0.9.0、PR と CI の command は無い', () => {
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
    ['credential', ['register']],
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

test('終了 code 4 の説明は、その葉が実際に要る物だけを挙げる（gitea は gh も git も道具として使わない）', () => {
  // 語の境界で見る（gitea・github の中の git は道具の名前でない）。
  const namesTool = (w, text) => new RegExp(`(?<![\\w-])${w}(?![\\w-])`).test(text);
  assert.ok(namesTool('git', 'git が無い') && !namesTool('git', 'gitea の資格情報'), '照合の目');
  for (const name of ['gitea repo create', 'gitea release create']) {
    const four = leaf(name).node.spec.out.exitCodes['4'];
    assert.ok(!namesTool('gh', four), `${name}: gh を挙げない: ${four}`);
    assert.ok(!namesTool('git', four), `${name}: git を挙げない: ${four}`);
  }
  // github は外の道具を起動しない。終了 code 4 の説明は資格情報の不足（#105 固定仕様 5.7・UQ-8。番号と意味は変えない）。
  for (const name of ['github repo create', 'github release create']) {
    const four = leaf(name).node.spec.out.exitCodes['4'];
    assert.ok(!/\bgh\b/.test(four) && !/\bgit\b/.test(four), `${name}: gh・git を挙げない: ${four}`);
    assert.ok(/資格情報/.test(four), `${name}: 資格情報の不足を挙げる: ${four}`);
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

// github repo create・github release create の試験は tests/github-use.test.js にある（#109。gh の argv を見る試験は、登録済み資格情報と REST API の試験に置き換えた）。

// ---- Gitea（127.0.0.1 の偽の API server。token の出所は stdin の資格情報。偽の HOME の git credential は罠） ----

// 葉の stdin に渡す資格情報（1 行の JSON。値は合成）。#107 第 5 版 10.4: 直接起動も Server 起動と同じ形を stdin で受ける。
const GITEA_DIRECT_SCOPES = ['read:user', 'write:user', 'write:organization', 'write:repository'];
const giteaDirectCred = (url, more = {}, ref = 'gitea') =>
  JSON.stringify({
    credentialRef: ref,
    credentials: { version: 1, url, login: H.FAKE.giteaUser, scopes: GITEA_DIRECT_SCOPES, scopes_verified: true, access_token: H.FAKE.giteaToken, ...more },
  }) + '\n';
// host の認証の罠（合成）。偽の credential helper が返す値。偽の Gitea はこの値を 401 にする。
const GITEA_HOST_TRAP = 'fixture-host-trap-CCCCCCCCCCCC';

async function giteaSetup(t, serverOpts = {}) {
  const ctx = setup(t);
  const server = await H.startFakeGitea({ token: H.FAKE.giteaToken, ...serverOpts });
  t.after(() => server.close());
  const credRecord = path.join(ctx.work, 'cred.log');
  // helper が起きれば cred.log に残り、返す値は罠（正しい token ではない）。
  const extra = { FAKE_CRED_VALUE: GITEA_HOST_TRAP, FAKE_CRED_RECORD: credRecord };
  // cmd（['gitea', 'repo', 'create']）の直後に --url（呼ぶ時の引数）を足して呼ぶ。
  // 直接起動（more に SUPERBASH_PROJECT_STATE が無い）の時は、既定で資格情報を stdin に流す。
  // opts.input で替えられる（undefined を明示すれば stdin 無し）。Server 起動の条件の既存の試験は今まで通り stdin 無し。
  const grun = (cmd, args, more = {}, opts = {}) => {
    const direct = !('SUPERBASH_PROJECT_STATE' in more);
    return ctx.run([...cmd, '--url', server.url, ...args], { ...extra, ...more }, { ...(direct ? { input: giteaDirectCred(server.url) } : {}), ...opts });
  };
  return { ...ctx, server, credRecord, grun };
}
const REPO = ['gitea', 'repo', 'create'];
const REL = ['gitea', 'release', 'create'];

test('gitea repo create: user の repo（owner が token の持ち主）と organization の repo。token は stdin の資格情報から（git credential fill を起こさない）', async (t) => {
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

  // 第 5 版 10.5: fill の入力の検査は除く。helper は 1 回も起きず、罠の値は Gitea に届かない。
  for (const q of server.requests) assert.equal(q.headers.authorization, `token ${H.FAKE.giteaToken}`);
  assert.ok(!fs.existsSync(credRecord), 'git credential fill を呼ばない');
  noLeak(org, H.FAKE.giteaToken, GITEA_HOST_TRAP);
});

test('gitea repo create: API が url を返さなければ自分で組まず null', async (t) => {
  const { grun } = await giteaSetup(t, {
    handler: (req) => (req.method === 'POST' ? { status: 201, body: { name: 'x' } } : null),
  });
  const r = await grun(REPO, [`${H.FAKE.giteaUser}/x`]);
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.json.url, null);
});

test('gitea repo create: 失敗（API の message に token が混ざっても伏せる）・--url が無いのは使い方の誤り・stdin の資格情報が無ければ終了 code 4', async (t) => {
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

  // 第 5 版 10.5: 条件は「stdin が無い」。helper が罠の値を返せる状態でも、そこへ進まない。
  const noToken = await grun(REPO, ['a/b'], {}, { input: undefined });
  assert.equal(noToken.status, EXIT.ENV, noToken.stderr);
  assert.equal(noToken.json.ok, false);
  assert.ok(noToken.json.error.includes('（invalid_input）'), noToken.json.error);
  assert.equal(server.requests.length, 2, 'stdin の資格情報が無ければ API を呼ばない');
  assert.ok(!fs.existsSync(path.join(work, 'cred.log')), 'git credential fill を呼ばない');
  noLeak(noToken, GITEA_HOST_TRAP);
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

// server が葉の stdin に渡す資格情報（1 行の JSON。値は合成）。
const GITEA_SCOPES = ['read:user', 'write:user', 'write:organization', 'write:repository'];
const giteaCred = (url, more = {}, ref = 'gitea') =>
  JSON.stringify({
    credentialRef: ref,
    credentials: { version: 1, url, login: H.FAKE.giteaUser, scopes: GITEA_SCOPES, scopes_verified: true, access_token: H.FAKE.giteaToken, ...more },
  }) + '\n';

test('gitea: server からの起動（SUPERBASH_PROJECT_STATE がある時）は stdin の資格情報だけを使い、git credential fill・保存の根へ fallback しない', async (t) => {
  const { server, credRecord, grun, env } = await giteaSetup(t);
  const HOST_TOKEN = 'fixture-host-fallback-DDDDDDDDDDDD';
  const REFRESH = 'fixture-refresh-HHHHHHHHHHHH';
  const BAD = 'fixture-bad token-JJJJJJJJ';
  const ROOT = path.join(env.HOME, 'state', 'superbash', 'credentials');
  const S = { SUPERBASH_PROJECT_STATE: 'valid', SUPERBASH_PROJECT: 'proj-a', SUPERBASH_CREDENTIAL_ROOT: ROOT, FAKE_CRED_VALUE: HOST_TOKEN };
  const use = (cmd, args, input, more = {}) => grun(cmd, args, { ...S, ...more }, { input });
  const past = new Date(Date.now() - 1000).toISOString();
  const future = new Date(Date.now() + 3600_000).toISOString();
  const soon = new Date(Date.now() + 30_000).toISOString(); // 余裕（60 秒）の内側は expired（仕様 4.6）
  const MINE = [H.FAKE.giteaUser + '/mine'];
  const RELARGS = [H.FAKE.giteaUser + '/mine', 'v1'];

  // 拒否: 形式 → 対象 → scope → 期限。どれも終了 code 4 で、Gitea へ何も送らない。
  const denied = [
    ['invalid_input', REPO, MINE, undefined],
    ['invalid_input', REPO, MINE, ''],
    ['invalid_input', REPO, MINE, 'not json\n'],
    ['invalid_input', REPO, MINE, giteaCred(server.url, {}, 'github')],
    ['invalid_input', REPO, MINE, giteaCred(server.url, { version: 2 })],
    ['invalid_input', REPO, MINE, giteaCred(server.url, { access_token: BAD })],
    ['invalid_input', REPO, MINE, giteaCred(server.url, { expires_at: 'someday' })],
    ['invalid_input', REL, RELARGS, giteaCred(server.url) + giteaCred(server.url)],
    ['target_not_allowed', REPO, MINE, giteaCred('http://127.0.0.1:1', { refresh_token: REFRESH })],
    ['target_not_allowed', REL, RELARGS, giteaCred(server.url + '/sub')],
    // scope の不足は code の名前を付けず、足りない scope の名前で示す（仕様 4.7 の U-5）。
    ['write:organization', REPO, MINE, giteaCred(server.url, { scopes: ['read:user', 'write:repository'] })],
    ['write:repository', REL, RELARGS, giteaCred(server.url, { scopes: ['read:repository'] })],
    ['expired', REPO, MINE, giteaCred(server.url, { expires_at: past, refresh_token: REFRESH })],
    ['expired', REL, RELARGS, giteaCred(server.url, { expires_at: soon })],
  ];
  const CODE_NAMES = /scope_insufficient|invalid_input|target_not_allowed|expired|not_registered|scope_unbound|scope_invalid|handler_failed/;
  for (const [code, cmd, args, input] of denied) {
    const r = await use(cmd, args, input);
    assert.equal(r.status, EXIT.ENV, code + ': ' + r.stderr);
    assert.equal(r.json.ok, false);
    assert.ok(r.json.error.includes(code), code + ': ' + r.json.error);
    if (code.includes(':')) assert.ok(!CODE_NAMES.test(r.json.error), 'scope の不足に code の名前を付けない: ' + r.json.error);
    noLeak(r, H.FAKE.giteaToken, HOST_TOKEN, REFRESH, BAD);
  }
  // scope の印が valid で無くても、stdin が無ければ拒否し、host の認証へ進まない。
  const unbound = await use(REPO, MINE, undefined, { SUPERBASH_PROJECT_STATE: 'missing' });
  assert.equal(unbound.status, EXIT.ENV, unbound.stderr);
  assert.equal(server.requests.length, 0, '拒否した時は API を呼ばない');
  assert.ok(!fs.existsSync(credRecord), 'git credential fill を呼ばない');
  assert.ok(!fs.existsSync(ROOT), '保存の根を作らない・読まない');

  // 成功: stdin の token で API を呼ぶ。出力は今までと同じ形。refresh_token は使わず、出さない。
  const ok = await use(REPO, MINE, giteaCred(server.url, { expires_at: future, refresh_token: REFRESH }));
  assert.equal(ok.status, 0, ok.stderr);
  assert.deepEqual(ok.json, { ok: true, repo: MINE[0], visibility: 'private', url: server.url + '/' + MINE[0] });
  assert.deepEqual(server.requests.map((q) => q.method + ' ' + q.url), ['GET /api/v1/user', 'POST /api/v1/user/repos']);
  assert.equal(server.requests[1].headers.authorization, 'token ' + H.FAKE.giteaToken);
  noLeak(ok, H.FAKE.giteaToken, HOST_TOKEN, REFRESH);

  // organization の repo は write:organization が要る。GET /user の後で断り、作成の POST は送らない。
  let n = server.requests.length;
  const org = await use(REPO, ['example-org/theirs'], giteaCred(server.url, { scopes: ['read:user', 'write:user', 'write:repository'] }));
  assert.equal(org.status, EXIT.ENV, org.stderr);
  assert.ok(!org.json.error.includes('scope_insufficient') && org.json.error.includes('write:organization'), org.json.error);
  assert.deepEqual(server.requests.slice(n).map((q) => q.method + ' ' + q.url), ['GET /api/v1/user']);
  noLeak(org, H.FAKE.giteaToken);

  // release create は write:repository だけで通る。
  const rel = await use(REL, RELARGS, giteaCred(server.url, { scopes: ['write:repository'] }));
  assert.equal(rel.status, 0, rel.stderr);
  assert.equal(rel.json.ok, true);
  assert.equal(server.requests.at(-1).headers.authorization, 'token ' + H.FAKE.giteaToken);
  noLeak(rel, H.FAKE.giteaToken);
  assert.ok(!fs.existsSync(credRecord), 'server からの起動では git credential fill を呼ばない');

  // 第 5 版 10.5（旧: 直接起動は stdin を読まず helper の token で成功）: 期待が逆になる。
  // 直接起動（印が無い）も stdin を読む。credentials.url が --url と違うので target_not_allowed（終了 code 4）。要求は増えず、helper は起きない。
  n = server.requests.length;
  const direct = await grun(REPO, [H.FAKE.giteaUser + '/direct'], {}, { input: giteaCred('http://127.0.0.1:1', { access_token: HOST_TOKEN }) });
  assert.equal(direct.status, EXIT.ENV, direct.stderr);
  assert.equal(direct.json.ok, false);
  assert.ok(direct.json.error.includes('（target_not_allowed）'), direct.json.error);
  assert.equal(server.requests.length, n, '対象の違う資格情報では Gitea へ何も送らない');
  assert.ok(!fs.existsSync(credRecord), '直接起動でも git credential fill を呼ばない');
  noLeak(direct, H.FAKE.giteaToken, HOST_TOKEN);
});

test('gitea: server からの起動の補足（--url の表記違い・scope の印が missing・形式の欠け・401/403・応答に混ざった token）', async (t) => {
  const { server, credRecord, grun, run } = await giteaSetup(t, {
    handler: (req) => {
      if (req.url.endsWith('/orgs/deny401/repos')) return { status: 401, body: { message: 'unauthorized' } };
      if (req.url.endsWith('/orgs/deny403/repos')) return { status: 403, body: { message: 'forbidden' } };
      if (req.url.endsWith('/orgs/leak/repos')) return { status: 409, body: { message: `exists (${H.FAKE.giteaToken})` } };
      return null;
    },
  });
  const HOST_TOKEN = 'fixture-host-fallback-FFFFFFFFFFFF';
  const S = { SUPERBASH_PROJECT_STATE: 'valid', SUPERBASH_PROJECT: 'proj-a', FAKE_CRED_VALUE: HOST_TOKEN };
  const use = (cmd, args, input, more = {}) => grun(cmd, args, { ...S, ...more }, { input });
  const past = new Date(Date.now() - 1000).toISOString();
  const MINE = [H.FAKE.giteaUser + '/mine'];
  const rel = (tag) => [H.FAKE.giteaUser + '/mine', tag];
  const paths = (from) => server.requests.slice(from).map((q) => q.method + ' ' + q.url);

  // 拒否（GU-10・11・12・14 の残り）。Gitea へ何も送らない。
  const denied = [
    ['invalid_input', REPO, MINE, giteaCred(server.url, { access_token: undefined })],
    ['invalid_input', REPO, MINE, giteaCred(server.url, { access_token: '' })],
    ['invalid_input', REPO, MINE, giteaCred(undefined)],
    ['invalid_input', REL, rel('v1'), giteaCred(server.url, { scopes: 'write:repository' })],
    ['target_not_allowed', REL, rel('v1'), giteaCred(server.url.replace('http://', 'https://'))],
    ['write:repository', REL, rel('v1'), giteaCred(server.url, { scopes: ['read:user'] })],
    ['expired', REL, rel('v1'), giteaCred(server.url, { expires_at: past })],
  ];
  for (const [code, cmd, args, input] of denied) {
    const r = await use(cmd, args, input);
    assert.equal(r.status, EXIT.ENV, code + ': ' + r.stderr);
    assert.equal(r.json.ok, false);
    assert.ok(r.json.error.includes(code), code + ': ' + r.json.error);
    noLeak(r, H.FAKE.giteaToken, HOST_TOKEN);
  }
  assert.equal(server.requests.length, 0, '拒否した時は API を呼ばない');

  // GU-13: 本人の repo は write:user が要る。GET /user の後で断り、POST は送らない。
  const mine = await use(REPO, MINE, giteaCred(server.url, { scopes: ['read:user', 'write:organization', 'write:repository'] }));
  assert.equal(mine.status, EXIT.ENV, mine.stderr);
  assert.ok(mine.json.error.includes('write:user') && !mine.json.error.includes('scope_insufficient'), mine.json.error);
  assert.deepEqual(paths(0), ['GET /api/v1/user']);

  // GU-04・05: --url の表記違い（scheme の大文字・末尾の /）は正規化の後で合う。scopes_verified が false・期限無しでも通る。
  let n = server.requests.length;
  const variant = 'HTTP://' + server.url.slice('http://'.length) + '/';
  const v = await run([...REL, '--url', variant, ...rel('v2')], { ...S, FAKE_CRED_RECORD: credRecord }, { input: giteaCred(server.url, { scopes: ['write:repository'], scopes_verified: false }) });
  assert.equal(v.status, 0, v.stderr);
  assert.equal(server.requests.at(-1).headers.authorization, 'token ' + H.FAKE.giteaToken);
  assert.ok(server.requests.length > n);

  // GU-09: scope の印が missing で SUPERBASH_PROJECT が無くても、stdin の資格情報で通る。
  const sess = await grun(REL, rel('v3'), { SUPERBASH_PROJECT_STATE: 'missing', FAKE_CRED_VALUE: HOST_TOKEN }, { input: giteaCred(server.url, { scopes: ['write:repository'] }) });
  assert.equal(sess.status, 0, sess.stderr);
  assert.equal(server.requests.at(-1).headers.authorization, 'token ' + H.FAKE.giteaToken);

  // GU-02: organization の repo。
  n = server.requests.length;
  const org = await use(REPO, ['example-org/theirs'], giteaCred(server.url));
  assert.equal(org.status, 0, org.stderr);
  assert.deepEqual(paths(n), ['GET /api/v1/user', 'POST /api/v1/orgs/example-org/repos']);
  for (const q of server.requests.slice(n)) assert.equal(q.headers.authorization, 'token ' + H.FAKE.giteaToken);

  // GU-15・16: 401／403 は終了 code 1 で、呼び直さない。応答に混ざった token は伏せる。
  for (const owner of ['deny401', 'deny403', 'leak']) {
    n = server.requests.length;
    const r = await use(REPO, [owner + '/x'], giteaCred(server.url));
    assert.equal(r.status, 1, owner + ': ' + r.stderr);
    assert.equal(r.json.ok, false);
    assert.deepEqual(paths(n), ['GET /api/v1/user', 'POST /api/v1/orgs/' + owner + '/repos'], owner);
    noLeak(r, H.FAKE.giteaToken, HOST_TOKEN);
  }
  assert.ok(!server.requests.some((q) => q.url.includes('/login/oauth/')), 'refresh をしない');
  assert.ok(!fs.existsSync(credRecord), 'server からの起動では git credential fill を呼ばない');
});

// gitea credential register（登録の手順）の試験は tests/registration.test.js にある。
