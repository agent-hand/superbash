'use strict';
// GitHub App の認可登録の独立試験（#103）のうち、入口の定義（仕様 5.1）と、登録コマンドの process の境界（#89 5.4 の P-23）。
// build 済みの入口（tools/github/dist/cli.mjs）を子 process で起こす。App の設定は与えない（合成の値も実の値も無い）。

const assert = require('node:assert/strict');
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');

const { ROOT, MANIFEST, makeTmp, rmTmp, cleanEnv } = require('./helpers/env');

const ENTRY = path.join(ROOT, 'tools', 'github', 'dist', 'cli.mjs');
const NL = String.fromCharCode(10);

function listAll(dir) {
  const out = [];
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    out.push(path.join(dir, e.name));
    if (e.isDirectory()) out.push(...listAll(path.join(dir, e.name)));
  }
  return out;
}

/** 登録コマンドを起こす。保存の根（SUPERBASH_CREDENTIAL_ROOT）は渡さない（#89 5.5）。 */
function register(home, input) {
  const env = cleanEnv(home, { PATH: process.env.PATH });
  delete env.SUPERBASH_CREDENTIAL_ROOT;
  return spawnSync(process.execPath, [ENTRY, 'credential', 'register'], { encoding: 'utf8', env, cwd: home, input, timeout: 20000 });
}

test('5.1: manifest の github に register（credentialRef は github、初期入力は無い、submit は github credential register）がある', () => {
  const manifest = JSON.parse(fs.readFileSync(MANIFEST, 'utf8'));
  const github = manifest.commands.find((c) => c.name === 'github');
  assert.ok(github, 'manifest に github がある');
  const r = github.register;
  assert.ok(r && typeof r === 'object', 'github に register がある');
  assert.equal(r.available, true);
  assert.equal(r.credentialRef, 'github');
  assert.equal(r.screen.title, 'GitHub App 接続');
  assert.deepEqual(r.screen.fields, [], '初期入力は無い（token を手で入れる欄を作らない）');
  assert.equal(r.submit.command, 'github credential register');
});

for (const [label, input] of [
  ['空', ''],
  ['JSON で無い', 'not json' + NL],
  ['空の object', '{}' + NL],
  ['知らない op', JSON.stringify({ op: 'unknown' }) + NL],
  ['event・context の無い resume', JSON.stringify({ op: 'resume' }) + NL],
  ['context の無い begin', JSON.stringify({ op: 'begin', input: {} }) + NL],
]) {
  test(`P-23: stdin が検査に通る RegistrationRequest で無い（${label}） → 0 で無い終了 code。context・credentials を出力しない`, () => {
    const home = makeTmp('github-register-cli-');
    try {
      const r = register(home, input);
      assert.equal(r.error, undefined, String(r.error));
      assert.notEqual(r.status, 0, `stdout: ${r.stdout}`);
      assert.doesNotMatch(r.stdout, /context|credentials/, 'stdout に context・credentials を出さない');
      assert.doesNotMatch(r.stdout, /未知の副 command/, '登録コマンドの葉がある（未知の副 command で終わっていない）');
      assert.doesNotMatch(r.stderr, /未知の副 command/, '登録コマンドの葉がある（未知の副 command で終わっていない）');
    } finally {
      rmTmp(home);
    }
  });
}

test('C01〜C03・K01: App の設定が無い環境の begin → 1 行の JSON の failed。保存の場所へ書かない', () => {
  const home = makeTmp('github-register-cli-');
  try {
    const before = listAll(home);
    const request = {
      op: 'begin',
      input: {},
      context: { registrationId: 'synthetic-registration-0002', state: 'synth-state-cli-0001', callbackUrl: 'http://127.0.0.1:9/credential/callback' },
    };
    const r = register(home, JSON.stringify(request) + NL);
    assert.equal(r.error, undefined, String(r.error));
    const lines = r.stdout.split(NL).filter((l) => l !== '');
    assert.equal(lines.length, 1, `stdout は 1 行の JSON である。stdout: ${r.stdout} stderr: ${r.stderr}`);
    const step = JSON.parse(lines[0]);
    assert.equal(step.kind, 'failed', 'App の設定が無いので failed');
    assert.equal(typeof step.reason, 'string');
    assert.ok(!r.stdout.includes(request.context.state) && !r.stderr.includes(request.context.state), 'state を出力しない');
    assert.deepEqual(listAll(home), before, 'K01: 個別コマンドは保存の場所へ書かない');
  } finally {
    rmTmp(home);
  }
});
