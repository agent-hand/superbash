// github の利用の葉（repo create・release create）は登録専用の値を要求しない（#46。個別仕様 6.4 の T-15）。
// 合成: source を読むだけ。gh・GitHub への実際の要求は使わない。
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const root = path.join(__dirname, '..');
const USAGE = [
  'src/github/lib/github.ts',
  'src/github/command/repo/create.ts',
  'src/github/command/repo/index.ts',
  'src/github/command/release/create.ts',
  'src/github/command/release/index.ts',
];
const read = (f) => fs.readFileSync(path.join(root, f), 'utf8');

test('T-15: 利用の葉は registration・existing・App の設定を読まない', () => {
  for (const f of USAGE) {
    const text = read(f);
    assert.equal(/registration|existing|clientSecret|client_secret|AppFromManifest/.test(text), false, f);
    assert.equal(/from\s+['"][^'"]*\/(app|manifest|register|registration)\.ts['"]/.test(text), false, f);
  }
});

test('T-15: 登録の部品は利用の葉の実装から import されず、利用の葉の実装を import しない', () => {
  for (const f of ['src/github/lib/app.ts', 'src/github/lib/manifest.ts', 'src/github/lib/registration.ts', 'src/github/lib/register.ts']) {
    assert.equal(/from\s+['"][^'"]*\/github\.ts['"]/.test(read(f)), false, f);
  }
});
