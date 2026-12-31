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
  for (const f of files) {
    let text = fs.readFileSync(f, 'utf8').replace(/"\$schema":\s*"[^"]*"/, '');
    if (npmFixedFiles.has(path.resolve(f))) {
      for (const v of npmFixed) for (const q of ["'", '"']) text = text.split(q + v + q).join(q + q);
    }
    if (privateFixedFiles.has(path.resolve(f))) {
      for (const v of privateFixed) for (const q of ["'", '"']) text = text.split(q + v + q).join(q + q);
    }
    for (const re of forbidden) assert.equal(re.test(text), false, `${path.relative(ROOT, f)} に ${re}`);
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
