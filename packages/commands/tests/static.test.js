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

const NL = String.fromCharCode(10);

// 公式の GitHub の宛先（provider 固有の固定 URL）の狭い例外（#46 の登録の葉。#103 の独立期待値）。
// 許すのは、下の 3 つの file の、下の文字列と完全に同じ 1 行だけ（file ごとに 1 回まで）。
// - source: src/github/lib/register.ts の GITHUB_ENDPOINTS の定義の 1 か所。
// - 直接生成の dist: tools/github/dist/{cli,main}.mjs に、その定義が写った 1 行。
// 他の file・他の行・形の違う行（別の host、path 付き、分割、2 回目）は、今までどおり下の規則に掛かる。
const OFFICIAL_GITHUB_SRC = 'src/github/lib/register.ts';
const OFFICIAL_GITHUB_DIST_LINE = 'var GITHUB_ENDPOINTS = { web: "https://github.com", api: "https://api.github.com" };';
const OFFICIAL_GITHUB = Object.freeze({
  [OFFICIAL_GITHUB_SRC]: "export const GITHUB_ENDPOINTS: Endpoints = { web: 'https://github.com', api: 'https://api.github.com' };",
  'tools/github/dist/cli.mjs': OFFICIAL_GITHUB_DIST_LINE,
  'tools/github/dist/main.mjs': OFFICIAL_GITHUB_DIST_LINE,
});

const relOf = (f) => path.relative(ROOT, f).split(path.sep).join('/');

/** rel の file で許された行が何回あるか（許しの無い file は 0）。 */
function officialGithubHits(rel, text) {
  const allowed = OFFICIAL_GITHUB[rel];
  if (allowed === undefined) return 0;
  return text.split(NL).filter((l) => l === allowed).length;
}

/** 許された 1 行だけを除いた本文を返す。許しの無い file はそのまま。2 回以上あれば誤り。 */
function withoutOfficialGithub(rel, text) {
  const allowed = OFFICIAL_GITHUB[rel];
  if (allowed === undefined) return text;
  const hits = officialGithubHits(rel, text);
  assert.ok(hits <= 1, `${rel}: 公式の GitHub の固定 URL の行は 1 回まで（${hits} 回ある）`);
  return text
    .split(NL)
    .filter((l) => l !== allowed)
    .join(NL);
}

// 宛先を持たない事の規則。
const DESTINATION_FORBIDDEN = [
  /verdaccio/i,
  /PUBLISH_/,
  /giteaUrl|giteaUsername|verdaccioRegistry/,
  /registry\.npmjs\.org/,
  /https:\/\/github\.com\//, // gh の出力に無い時に URL を組む code
  /['"`]https?:\/\/[A-Za-z0-9]/, // URL の文字列（定数・組み立て）。gh の出力から拾う正規表現は除く
  /\$\{[^}]*(baseUrl|BASE_URL)[^}]*\}\/\$\{/, // Gitea の url を組み立てる
];

/** rel の file の本文 text が掛かる規則（無ければ空の配列）。 */
function destinationHits(rel, text) {
  const scanned = withoutOfficialGithub(rel, text.replace(/"\$schema":\s*"[^"]*"/, ''));
  return DESTINATION_FORBIDDEN.filter((re) => re.test(scanned));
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
  for (const f of files) {
    const rel = relOf(f);
    for (const re of destinationHits(rel, fs.readFileSync(f, 'utf8'))) assert.fail(`${rel} に ${re}`);
  }
  // host の設定の読み込み（github・gitea・npm の config）は無い。
  for (const d of ['lib', 'github', 'gitea', 'npm']) assert.equal(fs.existsSync(path.join(ROOT, 'src', d, 'config.ts')), false, d);
  for (const d of ['github', 'gitea', 'npm']) assert.equal(fs.existsSync(path.join(ROOT, 'src', d, 'lib', 'config.ts')), false, d);
});

test('公式の GitHub の固定 URL: source の 1 か所と、直接生成の dist（cli・main）の各 1 行にちょうど 1 回ずつある', (t) => {
  if (!fs.existsSync(path.join(ROOT, ...OFFICIAL_GITHUB_SRC.split('/')))) {
    t.skip(`${OFFICIAL_GITHUB_SRC} が無い（登録の葉が未実装）`);
    return;
  }
  for (const rel of Object.keys(OFFICIAL_GITHUB)) {
    const f = path.join(ROOT, ...rel.split('/'));
    assert.ok(fs.existsSync(f), `${rel} が無い`);
    assert.equal(officialGithubHits(rel, fs.readFileSync(f, 'utf8')), 1, `${rel}: 許された行はちょうど 1 回`);
  }
});

test('照合の目: 公式の GitHub の固定 URL の例外は、3 つの file の完全に同じ 1 行だけに効く', () => {
  const srcLine = OFFICIAL_GITHUB[OFFICIAL_GITHUB_SRC];
  const urlRule = (rel, text) => destinationHits(rel, text).length > 0;
  const DIST = ['tools/github/dist/cli.mjs', 'tools/github/dist/main.mjs'];

  // 許された file の許された行は通る。
  assert.equal(urlRule(OFFICIAL_GITHUB_SRC, ['// a', srcLine, '// b'].join(NL)), false);
  for (const rel of DIST) assert.equal(urlRule(rel, ['// a', OFFICIAL_GITHUB_DIST_LINE, '// b'].join(NL)), false);

  // 同じ行でも、他の file では通らない（source・dist・manifest）。
  for (const rel of [
    'src/github/lib/registration.ts',
    'src/github/lib/github.ts',
    'src/gitea/lib/register.ts',
    'src/lib/register.ts',
    'tools/gitea/dist/cli.mjs',
    'tools/npm/dist/main.mjs',
    'tools/github/dist/other.mjs',
    '.manifest/toolconfig.json',
  ]) {
    assert.equal(urlRule(rel, srcLine), true, `${rel}: source の行`);
    assert.equal(urlRule(rel, OFFICIAL_GITHUB_DIST_LINE), true, `${rel}: dist の行`);
  }
  // source の行は dist で、dist の行は source で通らない。
  assert.equal(urlRule(OFFICIAL_GITHUB_SRC, OFFICIAL_GITHUB_DIST_LINE), true);
  for (const rel of DIST) assert.equal(urlRule(rel, srcLine), true);

  // 許された file でも、形の違う行は通らない。
  for (const line of [
    srcLine.replace('https://github.com', 'https://github.example.invalid'),
    srcLine.replace('https://api.github.com', 'https://api.github.com/'),
    srcLine.replace('https://github.com', 'http://github.com'),
    srcLine.replace(' };', ", uploads: 'https://uploads.github.com' };"),
    srcLine.replace('GITHUB_ENDPOINTS', 'OTHER_ENDPOINTS'),
    `  ${srcLine}`,
    `${srcLine} // more`,
    "const base = 'https://github.com';",
    "const u = 'https://github.com/' + owner;",
  ]) {
    assert.equal(urlRule(OFFICIAL_GITHUB_SRC, line), true, line);
    assert.equal(urlRule(OFFICIAL_GITHUB_SRC, [srcLine, line].join(NL)), true, `許された行の隣: ${line}`);
  }
  for (const rel of DIST) {
    assert.equal(urlRule(rel, OFFICIAL_GITHUB_DIST_LINE.replace('https://github.com', 'https://github.example.invalid')), true);
    assert.equal(urlRule(rel, `${OFFICIAL_GITHUB_DIST_LINE} var X = "https://x.example.invalid";`), true);
  }

  // 許された行が 2 回あれば誤り。
  assert.throws(() => destinationHits(OFFICIAL_GITHUB_SRC, [srcLine, srcLine].join(NL)), /1 回まで/);
  for (const rel of DIST) assert.throws(() => destinationHits(rel, [OFFICIAL_GITHUB_DIST_LINE, '', OFFICIAL_GITHUB_DIST_LINE].join(NL)), /1 回まで/);

  // 例外は URL の規則以外を緩めない。
  assert.equal(urlRule(OFFICIAL_GITHUB_SRC, [srcLine, 'const r = process.env.PUBLISH_TARGET;'].join(NL)), true);
  assert.equal(urlRule(OFFICIAL_GITHUB_SRC, 'const ok = 1;'), false);
});

test('repo の file に手元の home の path を入れない', () => {
  const homePrefix = new RegExp('/' + 'Users/[A-Za-z0-9._-]+');
  for (const f of walk(ROOT)) {
    if (f.endsWith('.png')) continue;
    const text = fs.readFileSync(f, 'utf8');
    assert.equal(homePrefix.test(text), false, path.relative(ROOT, f));
  }
});
