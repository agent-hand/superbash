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
  // 名指しの例外（#111）: 登録済みの npm の資格情報は npmjs だけに使うので、その固定値の 2 行だけを許す。
  // 許すのは下の file の、完全に一致する行だけ（各行ちょうど 1 回）。他の file・他の行・他の書き方は今まで通り落ちる。
  const distLines = ['var NPMJS_REGISTRY = "https://registry.npmjs.org/";', 'var AUTH_KEY = "//registry.npmjs.org/:_authToken";'];
  const allowedLines = {
    'src/npm/lib/credential.ts': ["const NPMJS_REGISTRY = 'https://registry.npmjs.org/';", "const AUTH_KEY = '//registry.npmjs.org/:_authToken';"],
    'tools/npm/dist/cli.mjs': distLines,
    'tools/npm/dist/main.mjs': distLines,
  };
  for (const f of files) {
    const rel = path.relative(ROOT, f).split(path.sep).join('/');
    let text = fs.readFileSync(f, 'utf8').replace(/"\$schema":\s*"[^"]*"/, '');
    for (const line of allowedLines[rel] || []) {
      const lines = text.split('\n');
      assert.equal(lines.filter((l) => l === line).length, 1, `${rel} に、名指しで許す行がちょうど 1 回ある: ${line}`);
      text = lines.filter((l) => l !== line).join('\n');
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
