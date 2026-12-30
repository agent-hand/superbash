'use strict';
// 導出の関数（仕様 6.1 の P-DEC-2）を test が読む、ただ 1 つの接点。
// 仕様（docs/specs/credential-register-tool.md、5ba723d）は関数の名前と置く file を固定していない（実装 #47 で決める）。
// 実装が別の名前・file にした時は、下の MODULE と EXPORT の 2 行だけを合わせる。test の本体は変えない。
// test が関数に求める形は、T-12 の「この file と command の名前を渡す」だけ:
//   fn(toolconfig の file の path: string, command の名前: string) => CredentialManifest（Promise でもよい）
//   誤りは throw（Promise なら reject）。

const path = require('node:path');

const MODULE = path.join(__dirname, '..', '..', 'src', 'lib', 'credential-manifest.ts');
const EXPORT = 'deriveCredentialManifest';

/** 導出の関数を読む。未実装の時は、理由の分かる誤りで落とす（T-15 の「誤りで終わる」と取り違えないため、呼ぶ前に読む）。 */
function loadDerive() {
  let mod;
  try {
    mod = require(MODULE);
  } catch (e) {
    throw new Error(`導出の関数の module を読めない（未実装、または名前が違う）: ${MODULE}: ${e.message}`);
  }
  const fn = mod[EXPORT];
  if (typeof fn !== 'function') throw new Error(`${MODULE} が ${EXPORT} を export していない`);
  return fn;
}

/** 同期でも非同期でも同じに扱う。 */
async function derive(file, command) {
  const fn = loadDerive();
  return await fn(file, command);
}

module.exports = { MODULE, EXPORT, loadDerive, derive };
