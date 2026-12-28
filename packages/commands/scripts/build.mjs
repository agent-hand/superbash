// 各主体の src/<主体>/cli.ts（入口）を tools/<主体>/dist/cli.mjs に、src/<主体>/module.ts（main と run。読み込んでも走らない）を
// tools/<主体>/dist/main.mjs に、それぞれ citty も中に入れた 1 file にまとめる（node 18 で動く形）。
// 実行の権限と shebang を付ける。dist/ は repo に commit し、手元の検証（docs/verification.md）で「build し直して差分が無い」を確かめる。

import { chmodSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'esbuild';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const tools = ['macbuild', 'github', 'gitea', 'npm'];

const outputs = [
  { src: 'cli.ts', out: 'cli.mjs', shebang: true },
  { src: 'module.ts', out: 'main.mjs', shebang: false },
];

for (const tool of tools) {
  for (const { src, out, shebang } of outputs) {
    const outfile = path.join(root, 'tools', tool, 'dist', out);
    await build({
      entryPoints: [path.join(root, 'src', tool, src)],
      outfile,
      bundle: true,
      platform: 'node',
      format: 'esm',
      target: 'node18',
      ...(shebang ? { banner: { js: '#!/usr/bin/env node' } } : {}),
      logLevel: 'warning',
    });
    if (shebang) chmodSync(outfile, 0o755);
    console.log(`built tools/${tool}/dist/${out}`);
  }
}
