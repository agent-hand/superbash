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

// npm の主体は CJS の依存（npm-packlist・tar）を中に入れる。ESM の束ねでは組込み module の require が解けないので、
// 先頭で createRequire から require を作る（#111）。他の主体の dist は変えない。
const CJS_TOOLS = new Set(['npm']);
const REQUIRE_SHIM =
  "import { createRequire as __sbCreateRequire } from 'node:module';\nconst require = __sbCreateRequire(import.meta.url);";

function bannerOf(tool, shebang) {
  const lines = [];
  if (shebang) lines.push('#!/usr/bin/env node');
  if (CJS_TOOLS.has(tool)) lines.push(REQUIRE_SHIM);
  return lines.length > 0 ? { banner: { js: lines.join('\n') } } : {};
}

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
      ...bannerOf(tool, shebang),
      logLevel: 'warning',
    });
    if (shebang) chmodSync(outfile, 0o755);
    console.log(`built tools/${tool}/dist/${out}`);
  }
}
