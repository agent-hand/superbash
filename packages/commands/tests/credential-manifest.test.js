'use strict';
// 共通の宣言の一元化（仕様 docs/specs/credential-register-tool.md 5ba723d、6.1 の P-DEC-1〜7）の test。
// 7 章の T-12・T-13・T-15 に 1 対 1 で対応する。合成の toolconfig（一時の dir）だけを使い、実 Host と個別 command は使わない。
// A = toolconfig の register.screen.fields、B = CredentialManifest。
// 導出の関数は helpers/credential-manifest.js の 1 か所で読む（名前と file は仕様が固定していない）。

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');

const { validateInput, CredentialError } = require('../src/lib/credentials.ts');
const { makeTmp, rmTmp } = require('./helpers/env');
const { loadDerive, derive } = require('./helpers/credential-manifest');

const COMMAND = 'synthetic-cred';

// T-12 の欄: type を省いた欄・password の欄・required を省いた欄・required が真の欄。
const FIELDS = [
  { name: 'account', label: 'アカウント', required: true }, // type を省く。required は真
  { name: 'token', label: 'トークン', type: 'password', required: true, description: '合成の値' },
  { name: 'memo', label: 'メモ', type: 'text' }, // required を省く
];

function toolconfig(fields) {
  return {
    name: 'synthetic-tools',
    description: '導出の test 用の合成の toolset',
    owner: { name: 'example' },
    tools: { 'synthetic-cli': { entry: 'main.js' } },
    commands: [
      {
        name: COMMAND,
        description: '合成の command（登録画面を宣言する）。',
        tool: 'synthetic-cli',
        spec: { subcommand: 'cred', usage: 'synthetic-cli cred' },
        register: {
          available: true,
          screen: { title: '合成の登録', fields },
          submit: { command: 'receive' },
        },
      },
      {
        name: 'plain',
        description: '登録画面を宣言しない合成の command。',
        tool: 'synthetic-cli',
        spec: { subcommand: 'plain', usage: 'synthetic-cli plain' },
      },
      {
        name: 'receive',
        description: '送信を受ける合成の command。',
        tool: 'synthetic-cli',
        spec: { subcommand: 'receive', usage: 'synthetic-cli receive' },
      },
    ],
  };
}

/** 一時の dir に .manifest/toolconfig.json を書き、その file の path を返す。 */
function writeToolconfig(root, fields) {
  const file = path.join(root, '.manifest', 'toolconfig.json');
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, JSON.stringify(toolconfig(fields), null, 2));
  return file;
}

function withTmp(fn) {
  return async () => {
    const root = makeTmp('credential-manifest-test-');
    try {
      await fn(root);
    } finally {
      rmTmp(root);
    }
  };
}

function isInvalidInput(e) {
  return e instanceof CredentialError && e.code === 'invalid_input';
}

// 前提（現行）: validateInput は B の宣言で入力を検査し、invalid_input を CredentialError の code で表す。
// 導出が未実装でも通る。T-13 の判定の物差しが現行と合っている事を確かめる。
test('前提: validateInput は宣言に無い項目と必須の欠落を invalid_input で拒否する（現行）', () => {
  const manifest = {
    command: COMMAND,
    version: 1,
    form: { fields: [{ name: 'account', type: 'text', required: true }, { name: 'memo', type: 'text', required: false }] },
  };
  assert.doesNotThrow(() => validateInput(manifest, { account: 'synthetic-account' }));
  assert.throws(() => validateInput(manifest, { account: 'synthetic-account', region: 'synthetic-region' }), isInvalidInput);
  assert.throws(() => validateInput(manifest, { memo: 'synthetic-memo' }), isInvalidInput);
});

// T-12（P-DEC-2・3・4・6）
test(
  'T-12: A の欄から B の宣言を導出する（command・version・順・名前・type と required の既定・maxLength 無し）',
  withTmp(async (root) => {
    const file = writeToolconfig(root, FIELDS);
    const manifest = await derive(file, COMMAND);

    assert.equal(manifest.command, COMMAND, 'command は A の要素の name');
    assert.equal(manifest.version, 1, 'version は 1');
    const fields = manifest.form?.fields;
    assert.ok(Array.isArray(fields), 'form.fields が配列で無い');
    assert.deepEqual(
      fields.map((f) => f.name),
      FIELDS.map((f) => f.name),
      'form.fields は A と同じ順・同じ名前',
    );
    assert.equal(fields[0].type, 'text', 'type を省いた欄は text');
    assert.equal(fields[1].type, 'password', 'password の欄は password');
    assert.equal(fields[2].type, 'text');
    assert.equal(fields[0].required, true, 'required が真の欄は真');
    assert.equal(fields[1].required, true);
    assert.equal(fields[2].required, false, 'required を省いた欄は偽（真偽を必ず書く）');
    for (const f of fields) {
      assert.ok(!('maxLength' in f) || f.maxLength === undefined, `${f.name}: maxLength は書かない`);
    }
  }),
);

// T-13（P-DEC-1・2・5）
test(
  'T-13: A だけを書き換えると、source を変えずに validateInput の検査が変わる',
  withTmp(async (root) => {
    const withAdded = { account: 'synthetic-account', token: 'synthetic-token-0001', region: 'synthetic-region' };
    const missingRequired = { token: 'synthetic-token-0001' };

    // 書き換えの前: 足す欄（region）は A に無い
    const file = writeToolconfig(root, FIELDS);
    const before = await derive(file, COMMAND);
    assert.throws(() => validateInput(before, { ...withAdded }), isInvalidInput, '前: 足す欄を含む入力は invalid_input');
    assert.throws(() => validateInput(before, { ...missingRequired }), isInvalidInput, '前: 必須の欄を欠く入力は invalid_input');

    // A だけを書き換える（欄を 1 つ足す）。commands の source は変えない
    writeToolconfig(root, [...FIELDS, { name: 'region', label: '地域' }]);
    const after = await derive(file, COMMAND);
    assert.deepEqual(
      after.form.fields.map((f) => f.name),
      [...FIELDS.map((f) => f.name), 'region'],
    );
    assert.doesNotThrow(() => validateInput(after, { ...withAdded }), '後: 同じ入力が通る');
    assert.throws(() => validateInput(after, { ...missingRequired }), isInvalidInput, '後: 必須の欄を欠く入力は invalid_input');
  }),
);

// T-15（P-DEC-7）
test(
  'T-15: register の無い command の名前では、導出の関数は誤りで終わり、宣言を返さない',
  withTmp(async (root) => {
    loadDerive(); // 未実装による誤りを「誤りで終わる」と取り違えない
    const file = writeToolconfig(root, FIELDS);
    await assert.rejects(derive(file, 'plain'));
  }),
);

test(
  'T-15: toolconfig の無い場所では、導出の関数は誤りで終わり、宣言を返さない',
  withTmp(async (root) => {
    loadDerive();
    const file = path.join(root, '.manifest', 'toolconfig.json'); // 作らない
    assert.ok(!fs.existsSync(file));
    await assert.rejects(derive(file, COMMAND));
  }),
);
