'use strict';
// 静的な検査: 子 process を shell を通して起動しない。repo に手元の home の path を入れない。

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');

const { ROOT } = require('./helpers/env');

function walk(dir, out = []) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    if (e.name === '.git' || e.name === 'node_modules' || e.name === 'target' || e.name === 'gen') continue;
    const p = path.join(dir, e.name);
    if (e.isDirectory()) walk(p, out);
    else if (e.isFile()) out.push(p);
  }
  return out;
}

// 検査する code: source（src/**/*.ts）と、配る物（tools/<主体>/dist/*.mjs。citty を含む）。
function codeFiles() {
  const src = walk(path.join(ROOT, 'src')).filter((f) => f.endsWith('.ts'));
  const dist = walk(path.join(ROOT, 'tools')).filter((f) => f.includes(`${path.sep}dist${path.sep}`) && f.endsWith('.mjs'));
  assert.ok(src.length > 0 && dist.length > 0);
  return [...src, ...dist];
}

test('src/ と tools/ の code は shell を通さない（shell の option・exec・sh -c を使わない）', () => {
  const files = codeFiles();
  assert.ok(files.length > 0);
  const forbidden = [
    /\bshell\s*:/, // spawn の shell の option
    /\bexecSync\s*\(/,
    /\bexec\s*\(/,
    /['"`]\/bin\/(ba|z)?sh['"`]/,
    /['"`](ba|z)?sh['"`]\s*,\s*\[\s*['"`]-c['"`]/,
  ];
  for (const f of files) {
    const text = fs.readFileSync(f, 'utf8');
    for (const re of forbidden) assert.equal(re.test(text), false, `${path.relative(ROOT, f)} に ${re}`);
  }
});

test('宛先を持たない: src/ と tools/ の code と manifest に、設定 key・環境変数・URL の定数・URL を組む code が無い', () => {
  const files = [...codeFiles(), path.join(ROOT, '.manifest', 'toolconfig.json')];
  const forbidden = [
    /verdaccio/i,
    /PUBLISH_/,
    /giteaUrl|giteaUsername|verdaccioRegistry/,
    /registry\.npmjs\.org/,
    /https:\/\/github\.com\//, // gh の出力に無い時に URL を組む code
    /['"`]https?:\/\/[A-Za-z0-9]/, // URL の文字列（定数・組み立て）。gh の出力から拾う正規表現は除く
    /\$\{[^}]*(baseUrl|BASE_URL)[^}]*\}\/\$\{/, // Gitea の url を組み立てる
  ];
  // npm の登録（#49）だけは、正規の registry の 1 つに固定する（docs/specs/npm-credential-registration.md 4 章）。
  // 定数を置く 1 file と、それを中に含む npm の dist の 2 file に限り、定数の文字列そのもの（引用符付きの完全一致）だけを除いてから、同じ禁止を全て当てる。
  const npmFixed = ['https://registry.npmjs.org/', 'registry.npmjs.org'];
  // npm の Private Registry の登録（#49。同じ仕様の 12 章）は、接続先の origin を持たない（登録の入力で受ける）。
  // 内部の HTTP の手順に要る、製品に固有の 2 つの文字列（公開設定の接頭辞、Web login の相対の path）だけを、
  // 定数を置く 1 file と npm の dist の 2 file に限り、引用符付きの完全一致で除く。他の禁止は全て当てる。
  const privateFixed = ['window.__VERDACCIO_BASENAME_UI_OPTIONS=', '-/verdaccio/sec/login'];
  const privateFixedFiles = new Set([
    path.join(ROOT, 'src', 'npm', 'lib', 'private-registry.ts'),
    path.join(ROOT, 'tools', 'npm', 'dist', 'cli.mjs'),
    path.join(ROOT, 'tools', 'npm', 'dist', 'main.mjs'),
  ]);
  const npmFixedFiles = new Set([
    path.join(ROOT, 'src', 'npm', 'lib', 'registry.ts'),
    path.join(ROOT, 'tools', 'npm', 'dist', 'cli.mjs'),
    path.join(ROOT, 'tools', 'npm', 'dist', 'main.mjs'),
  ]);
  // 名指しの例外（bb-w14fhn。PR204 の 22ee95c の許容変更との照合）: granular の登録先は npmjs に固定なので、その固定値の 1 行だけを許す。
  // 許すのは下の file の、完全に一致する行だけ（各 file 1 回まで）。22ee95c が許した旧い .npmrc の書込みの key（AUTH_KEY の行）の例外は入れない（S1）。
  // 他の file・他の行・他の書き方は今まで通り落ちる。
  const distLine = 'var NPMJS_REGISTRY = "https://registry.npmjs.org/";';
  const allowedLines = {
    'src/npm/lib/credential.ts': ["const NPMJS_REGISTRY = 'https://registry.npmjs.org/';"],
    'tools/npm/dist/cli.mjs': [distLine],
    'tools/npm/dist/main.mjs': [distLine],
  };
  for (const f of files) {
    const rel = path.relative(ROOT, f).split(path.sep).join('/');
    let text = fs.readFileSync(f, 'utf8').replace(/"\$schema":\s*"[^"]*"/, '');
    for (const line of allowedLines[rel] || []) {
      const lines = text.split('\n');
      assert.ok(lines.filter((l) => l === line).length <= 1, `${rel} に、名指しで許す行が 2 回以上ある: ${line}`);
      text = lines.filter((l) => l !== line).join('\n');
    }
    if (npmFixedFiles.has(path.resolve(f))) {
      for (const v of npmFixed) for (const q of ["'", '"']) text = text.split(q + v + q).join(q + q);
    }
    if (privateFixedFiles.has(path.resolve(f))) {
      for (const v of privateFixed) for (const q of ["'", '"']) text = text.split(q + v + q).join(q + q);
    }
    for (const re of forbidden) assert.equal(re.test(text), false, `${rel} に ${re}`);
  }
  // host の設定の読み込み（github・gitea・npm の config）は無い。
  for (const d of ['lib', 'github', 'gitea', 'npm']) assert.equal(fs.existsSync(path.join(ROOT, 'src', d, 'config.ts')), false, d);
  for (const d of ['github', 'gitea', 'npm']) assert.equal(fs.existsSync(path.join(ROOT, 'src', d, 'lib', 'config.ts')), false, d);
});

test('repo の file に手元の home の path を入れない', () => {
  const homePrefix = new RegExp('/' + 'Users/[A-Za-z0-9._-]+');
  for (const f of walk(ROOT)) {
    if (f.endsWith('.png')) continue;
    const text = fs.readFileSync(f, 'utf8');
    assert.equal(homePrefix.test(text), false, path.relative(ROOT, f));
  }
});

// ---- npm publish の資格情報の利用（#108。#106 仕様 docs/specs/npm-credential-use.md の 14.12 の S1・V3、14.6 の A-6・A-7、ADR 0002 の D1） ----
// 範囲は npm の葉だけ（src/npm/**/*.ts と tools/npm/dist/*.mjs）。github・gitea の code と、上の 3 つの検査は変えない。
// 旧い実装の手段（一時の .npmrc へ Token を書いて npm CLI へ渡す）と、host の設定・認証、外部 CLI への依存が残っていない事を見る。
// 注記（comment）の中の語は妨げない形に絞る: 文字列の定数と import を見る。
// 成果物の child_process は「読込みの形」（import・require・getBuiltinModule）だけを見る。束ねた間接の library の中の
// 語（文字列・注記）だけでは落とさない（Board の指示 bb-sufx5q）。語だけでは起動の有無を言えないので、起動 0 件は
// 動きの試験（下の NPM_RUN0_TESTS。PATH に置いた合成の npm・tar・git・sh の記録が 0 件。K-42）と結び付けて確かめる。
// 動きの側（HTTP 0 件・外部 CLI の起動 0 件・host の値を使わない）は npm-credential-use-http・-refusals・-npmjs の試験が見る。
const CHILD_PROCESS_LOAD = /(?:\bfrom\s*|\bimport\s*|\brequire\s*\(\s*|\bimport\s*\(\s*|\bgetBuiltinModule\s*\(\s*)['"`](?:node:)?child_process['"`]/;
const NPM_RUN0_TESTS = ['npm-credential-use-http.test.js', 'npm-credential-use-refusals.test.js', 'npm-credential-use-npmjs.test.js'];
const NPM_USE_FORBIDDEN = [
  [/['"`][^'"`\n]*npmrc[^'"`\n]*['"`]/i, '.npmrc を指す文字列（読み書き・一時の設定 file）'],
  [/:_authToken/, 'registry の認証の設定 key（.npmrc へ書く形）'],
  [/['"`][^'"`\n]*(userconfig|globalconfig)[^'"`\n]*['"`]/i, 'npm の設定 file の指定'],
  [/['"`]npm_config_/i, 'host の npm_config_ の参照'],
  [/['"`](NPM_TOKEN|NODE_AUTH_TOKEN)['"`]|\benv\.(NPM_TOKEN|NODE_AUTH_TOKEN)\b/, 'host の認証の env の参照'],
  [/\bhomedir\s*\(/, 'host の home の参照'],
];

// 名指しの除外（bb-w14fhn。実製品 46e445b との合成で出た過検出の修正）: 「.npmrc を指す文字列」の検査から、次の 2 種だけを外す。
// (1) 束ねた npm-packlist の module の中の、除外 pattern だけの行（"**/.npmrc"・".npmrc"）。pack に入れない file の名前で、読み書きではない。
// (2) 葉 publish の meta の説明文（「.npmrc は読まない」と書く文）。
// 他の module・他の行・他の書き方（path を組む・読む・書く）は今まで通り落ちる。
function stripNpmrcMentions(text) {
  let inPacklist = false;
  const out = [];
  for (const line of text.split('\n')) {
    if (/^\/\/ \S+\.[cm]?[jt]s$/.test(line)) inPacklist = line.startsWith('// node_modules/npm-packlist/');
    if (inPacklist && /^"(\*\*\/)?\.npmrc",?$/.test(line.trim())) continue;
    out.push(line);
  }
  return out.join('\n').replace(/(meta:\s*\{\s*name:\s*"publish",\s*description:\s*)"(?:[^"\\\n]|\\.)*"/, '$1""');
}

test('npm publish の資格情報の利用: npm の葉は、旧い .npmrc の書込み・host の設定と認証・外部 CLI に依らない（S1・V3・A-6・A-7）', () => {
  const src = walk(path.join(ROOT, 'src', 'npm')).filter((f) => f.endsWith('.ts'));
  const dist = walk(path.join(ROOT, 'tools', 'npm')).filter((f) => f.includes(`${path.sep}dist${path.sep}`) && f.endsWith('.mjs'));
  assert.ok(src.length > 0 && dist.length > 0, 'npm の葉の source か成果物が無い');
  const found = [];
  const rel = (f) => path.relative(ROOT, f).split(path.sep).join('/');
  for (const f of [...src, ...dist]) {
    const text = stripNpmrcMentions(fs.readFileSync(f, 'utf8'));
    for (const [re, what] of NPM_USE_FORBIDDEN) if (re.test(text)) found.push(`${rel(f)}: ${what}`);
  }
  // 外部 CLI: source は子 process の module も、子 process を起こす共通の部品（src/lib/proc.ts）も読み込まない。
  for (const f of src) {
    const text = fs.readFileSync(f, 'utf8');
    if (/['"](node:)?child_process['"]/.test(text)) found.push(`${rel(f)}: child_process の読込み`);
    if (/from\s+['"][^'"\n]*\/lib\/proc(\.ts)?['"]/.test(text)) found.push(`${rel(f)}: 子 process を起こす部品（lib/proc）の読込み`);
  }
  // 外部 CLI: 束ねた成果物に child_process の読込みが無い（A-6）。語だけ（間接の library の文字列・注記）は数えない。
  for (const f of dist) {
    if (CHILD_PROCESS_LOAD.test(fs.readFileSync(f, 'utf8'))) found.push(`${rel(f)}: child_process の読込み`);
  }
  assert.deepEqual(found, [], 'npm の葉に、旧い .npmrc・host・外部 CLI への依存が残っている');
});

test('npm publish の資格情報の利用: .npmrc の名指しの除外は、packlist の除外 pattern と葉の説明文だけを外す（自己試験）', () => {
  const NPMRC = NPM_USE_FORBIDDEN.find(([, what]) => what.startsWith('.npmrc'))[0];
  const hit = (s) => NPMRC.test(stripNpmrcMentions(s));
  assert.equal(hit('// node_modules/npm-packlist/lib/index.js\n      "**/.npmrc",\n          ".npmrc",\n// src/npm/lib/x.ts\nvar a = 1;'), false, 'packlist の除外 pattern');
  assert.equal(hit('meta: { name: "publish", description: "host の .npmrc は読まない" },'), false, '葉の説明文');
  assert.equal(hit('// src/npm/lib/x.ts\nvar p = join(home, ".npmrc");'), true, '製品の module の path');
  assert.equal(hit('// node_modules/npm-packlist/lib/index.js\nfs.readFileSync(".npmrc");'), true, 'packlist の中でも読込みは落ちる');
  assert.equal(hit('// node_modules/other/index.js\n".npmrc",'), true, '他の module の同じ形の行');
  assert.equal(hit('meta: { name: "publish", description: "x" }, args: { a: { description: "~/.npmrc" } }'), true, '説明文の外');
});

test('npm publish の資格情報の利用: 静的な検査の読込みの形は、語だけの現れを数えず、読込みは数える（自己試験）', () => {
  for (const s of ["import{spawn}from\"node:child_process\"", "import { spawn } from 'child_process';", 'require("child_process")', "await import('node:child_process')", "process.getBuiltinModule('node:child_process')", 'import"child_process"']) {
    assert.equal(CHILD_PROCESS_LOAD.test(s), true, s);
  }
  for (const s of ["// uses child_process internally", "const msg = 'child_process is not available';", "const names = ['fs', 'child_process'];", 'x.child_process = 1']) {
    assert.equal(CHILD_PROCESS_LOAD.test(s), false, s);
  }
});

test('npm publish の資格情報の利用: 外部 CLI の起動 0 件は動きの試験が確かめる（静的な検査との結び付け。K-42・A-6）', () => {
  // 静的な検査は読込みの形だけを見る。起動 0 件の確かめが試験から抜けると、語だけを許した分が素通りになるので、ここで在る事を固定する。
  for (const name of NPM_RUN0_TESTS) {
    const f = path.join(__dirname, name);
    assert.ok(fs.existsSync(f), `${name} が無い`);
    const text = fs.readFileSync(f, 'utf8');
    assert.ok(/\bmakeCliRecorders\s*\(/.test(text), `${name}: PATH に合成の CLI を置いていない`);
    assert.ok(/assert\.deepEqual\(\s*R\.readCliRecords\([^)]*\)\s*,\s*\[\]/.test(text), `${name}: 外部 CLI の記録が 0 件である事を確かめていない`);
  }
});
