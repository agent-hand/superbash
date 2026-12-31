'use strict';
// GitHub App の認可登録の独立試験（#103）。仕様 docs/specs/github-credential-registration.md の 8 章の ID に対応する。
// 合成の GitHub（helpers/github-register.js）と合成の値だけを使う。試験の側が共通側（Server）の役をする。
// 製品との接点（module の名前、設定と endpoint の渡し方）は helpers/github-register.js の 1 か所にある。
// この file が扱わない ID（共通側の動作。個別コマンドは起こされない）: C04・V01〜V04・P01〜P03・B01・B02・E01〜E03・K02。
// N05（既にインストール済み）は step の列が未確定（GQ-8）で、J01〜J03（照合を通らずに completed にしない）で代える。

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');

const { makeTmp, rmTmp } = require('./helpers/env');
const G = require('./helpers/github-register');

const { SYN } = G;

// K01: 保存の場所を渡さない。HOME と XDG_STATE_HOME を空の一時の dir にし、登録の後に何も書かれていない事を確かめる。
const HOME = makeTmp('github-register-home-');
process.env.HOME = HOME;
process.env.XDG_STATE_HOME = path.join(HOME, 'state');
delete process.env.SUPERBASH_CREDENTIAL_ROOT;
test.after(() => rmTmp(HOME));

function listAll(dir) {
  const out = [];
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    out.push(path.join(dir, e.name));
    if (e.isDirectory()) out.push(...listAll(path.join(dir, e.name)));
  }
  return out;
}

async function setup(t, opts) {
  const gh = await G.startFakeGithub();
  t.after(() => gh.close());
  const inst = G.seed(gh, opts);
  return { gh, inst };
}

function apiCalls(gh, from = 0) {
  return gh.state.requests.slice(from).filter((r) => r.path.startsWith('/api/user/installations'));
}

// ---- 正常（E2） ----

for (const [id, type, selection] of [
  ['N01', 'User', 'all'],
  ['N02', 'User', 'selected'],
  ['N03', 'Organization', 'all'],
  ['N04', 'Organization', 'selected'],
]) {
  test(`${id}: 正常（${type}・${selection}）。input → interaction → interaction → input → completed。K01・K03・S01・S02・D01`, async (t) => {
    const { gh, inst } = await setup(t, { type, selection });
    const flow = new G.Flow(gh);

    const s1 = await flow.begin();
    assert.equal(s1.kind, 'input', `順 1: ${G.why(s1)}`);

    const s2 = await flow.selectFeatures();
    assert.equal(s2.kind, 'interaction', `順 2: ${G.why(s2)}`);
    assert.deepEqual(s2.wait, { type: 'callback' });
    const install = new URL(s2.url);
    assert.equal(install.origin + install.pathname, `${gh.endpoints.web}/apps/${SYN.slug}/installations/new`, '順 2: 公式のインストール URL');
    assert.equal(install.searchParams.get('state'), flow.state, 'GQ-7: インストール URL に共通側の state を付ける');

    const s3 = await flow.setup({ installation_id: String(inst.id), setup_action: 'install' });
    assert.equal(s3.kind, 'interaction', `順 3: ${G.why(s3)}`);
    assert.deepEqual(s3.wait, { type: 'callback' });
    const authz = new URL(s3.url);
    assert.equal(authz.origin + authz.pathname, `${gh.endpoints.web}/login/oauth/authorize`, '順 3: 認可 URL');
    assert.equal(authz.searchParams.get('client_id'), SYN.clientId);
    assert.equal(authz.searchParams.get('redirect_uri'), SYN.callbackUrl);
    assert.equal(authz.searchParams.get('state'), flow.state, '順 3: state は共通側が渡した新しい値');
    assert.equal(authz.searchParams.get('code_challenge_method'), 'S256');
    assert.match(authz.searchParams.get('code_challenge') || '', /^[A-Za-z0-9_-]{43}$/, '順 3: S256 の code_challenge');
    assert.equal(authz.hash, '', '5.2: fragment を入れない');
    assert.equal(gh.state.exchanges, 0, '順 3 では code を交換しない');

    const s4 = await flow.oauth();
    assert.equal(s4.kind, 'input', `順 4: ${G.why(s4)}`);
    assert.equal(gh.state.exchanges, 1);
    const seen = apiCalls(gh).map((r) => r.path);
    assert.ok(seen.includes('/api/user/installations'), '順 4: GET /user/installations で照合する');
    assert.ok(seen.includes(`/api/user/installations/${inst.id}/repositories`), '順 4: repository を得る');
    assert.ok(apiCalls(gh).every((r) => r.authorized), '照合は user access token で行う');
    assert.ok(G.optionFields(s4).length > 0, '順 4: 登録対象の候補を示す');

    const mark = gh.state.requests.length;
    const s5 = await flow.confirm();
    assert.equal(s5.kind, 'completed', `順 5: ${G.why(s5)}`);
    assert.ok(apiCalls(gh, mark).length > 0, 'GQ-18: 順 5 で照合し直す');
    assert.equal(gh.state.exchanges, 1, 'D01: code の交換は 1 回だけ');
    assert.ok(gh.state.verifiers[0].length >= 43 && gh.state.verifiers[0].length <= 128, 'PKCE: code_verifier の長さ');
    G.assertCompleted(s5, flow, inst);
    G.assertNoLeak(flow);
    assert.deepEqual(listAll(HOME), [], 'K01: 個別コマンドは保存の場所へ書かない');
  });
}

// ---- App の設定（C） ----

for (const [id, label, opts] of [
  ['C01', 'App の slug の設定が無い', { config: G.appConfig({ slug: undefined }) }],
  ['C02', 'client_id の設定が無い', { config: G.appConfig({ clientId: undefined }) }],
  ['C02', 'client_secret の設定が無い', { config: G.appConfig({ clientSecret: undefined }) }],
  ['C02', 'client_secret の設定が空', { config: G.appConfig({ clientSecret: '' }) }],
  ['C03', 'callback URL の設定が無い', { config: G.appConfig({ callbackUrl: undefined }) }],
  ['C01〜C03', 'App の設定そのものが無い', { config: undefined }],
]) {
  test(`${id}: ${label} → begin で failed`, async (t) => {
    const { gh } = await setup(t);
    const flow = new G.Flow(gh, opts);
    const s = await flow.begin();
    G.assertFailed(s, 'begin:');
    assert.equal(gh.state.requests.length, 0, 'provider へ要求しない');
    G.assertNoLeak(flow);
  });
}

test('C05: 選んだ機能に要る権限が App の権限構成に無い → 順 2 で failed。interaction を返さない', async (t) => {
  const { gh } = await setup(t);
  const flow = new G.Flow(gh, { config: G.appConfig({ permissions: { metadata: 'read' } }) });
  const s1 = await flow.begin();
  assert.equal(s1.kind, 'input', `順 1: ${G.why(s1)}`);
  const s2 = await flow.selectFeatures();
  G.assertFailed(s2, '順 2:');
  assert.ok(!flow.steps.some((s) => s.kind === 'interaction'));
  G.assertNoLeak(flow);
});

// ---- installation_id を単独で信頼しない（J） ----

for (const [id, label, arrange] of [
  [
    'J01',
    '他人の installation（repository の照会には答えるが、利用者の一覧に無い）',
    (gh) => {
      gh.state.lenient.push(G.installation({ id: 5555, login: 'Stranger-Org', accountId: 9555, type: 'Organization', selection: 'all' }));
      gh.state.repositories[5555] = [G.repo(7555, 'Stranger-Org', 'private-repo')];
      return 5555;
    },
  ],
  ['J02', '存在しない installation', () => 987654321],
  [
    'J03',
    '認可した利用者の installation の一覧に無い',
    (gh, inst) => {
      gh.state.installations = gh.state.installations.filter((i) => i.id !== inst.id);
      return inst.id;
    },
  ],
]) {
  test(`${id}: setup callback の installation_id が ${label} → 順 3 は interaction、順 4 で failed`, async (t) => {
    const { gh, inst } = await setup(t);
    const installationId = arrange(gh, inst);
    const flow = new G.Flow(gh);
    await G.advance(flow, 3, installationId);
    const s4 = await flow.oauth();
    G.assertFailed(s4, '順 4:');
    assert.ok(!flow.steps.some((s) => s.kind === 'completed'));
    G.assertNoLeak(flow);
  });
}

test('J04: setup callback が無いまま OAuth の callback が来る → failed', async (t) => {
  const { gh, inst } = await setup(t);
  const flow = new G.Flow(gh);
  await G.advance(flow, 2, inst.id);
  const s = await flow.oauth();
  G.assertFailed(s, '順 3 の位置の OAuth callback:');
  G.assertNoLeak(flow);
});

for (const [label, params] of [
  ['無い', { setup_action: 'install' }],
  ['空', { installation_id: '', setup_action: 'install' }],
  ['数値で無い（abc）', { installation_id: 'abc', setup_action: 'install' }],
  ['数値で無い（12abc）', { installation_id: '12abc', setup_action: 'install' }],
]) {
  test(`J05: setup callback の installation_id が ${label} → failed`, async (t) => {
    const { gh, inst } = await setup(t);
    const flow = new G.Flow(gh);
    await G.advance(flow, 2, inst.id);
    const s = await flow.setup(params);
    G.assertFailed(s, '順 3:');
    G.assertNoLeak(flow);
  });
}

test('J06: OAuth の callback に code が無い → failed。code を交換しない', async (t) => {
  const { gh, inst } = await setup(t);
  const flow = new G.Flow(gh);
  await G.advance(flow, 3, inst.id);
  const s = await flow.oauth({ error: 'access_denied', error_description: 'synthetic denial' });
  G.assertFailed(s, '順 4:');
  assert.equal(gh.state.exchanges, 0);
  G.assertNoLeak(flow);
});

// ---- 交換と照合の失敗（X） ----

for (const key of ['expires_in', 'refresh_token', 'refresh_token_expires_in']) {
  test(`X01: code の交換の応答に ${key} が無い → failed（期限の無い token を登録しない）`, async (t) => {
    const { gh, inst } = await setup(t);
    gh.state.exchange.omit = [key];
    const flow = new G.Flow(gh);
    await G.advance(flow, 3, inst.id);
    const s = await flow.oauth();
    G.assertFailed(s, '順 4:');
    assert.equal(gh.state.exchanges, 1, '交換の応答を受けた上での failed である');
    G.assertNoLeak(flow);
  });
}

for (const [label, arrange] of [
  ['code の交換が誤りの応答を返す', (gh) => (gh.state.exchange.error = true)],
  ['code の交換が 500 を返す', (gh) => (gh.state.exchange.status = 500)],
  ['照合の API が 500 を返す', (gh) => (gh.state.apiStatus = 500)],
]) {
  test(`X02: ${label} → failed。reason に応答の本文を入れない`, async (t) => {
    const { gh, inst } = await setup(t);
    arrange(gh);
    const flow = new G.Flow(gh);
    await G.advance(flow, 3, inst.id);
    const s = await flow.oauth();
    G.assertFailed(s, '順 4:');
    G.assertNoLeak(flow);
  });
}

// ---- 対象と権限の照合（T） ----

for (const [id, label, bogus] of [
  ['T01', '候補に無い owner', 'someone-else'],
  ['T02', '候補に無い repository', 'someone-else/other-repo'],
]) {
  test(`${id}: 順 5 で ${label} を返す → failed（やり直しの input にしない）`, async (t) => {
    const { gh, inst } = await setup(t);
    const flow = new G.Flow(gh);
    const s4 = await G.advance(flow, 4, inst.id);
    assert.ok(G.optionFields(s4).length > 0, '順 4: 登録対象の候補を示す');
    const s5 = await flow.confirm((values, step) => {
      for (const f of G.optionFields(step)) values[f.name] = f.type === 'multiselect' ? [bogus] : bogus;
      return values;
    });
    G.assertFailed(s5, '順 5:');
    G.assertNoLeak(flow);
  });
}

for (const [label, permissions] of [
  ['無い', { metadata: 'read' }],
  ['read だけ', { administration: 'read', contents: 'read', metadata: 'read' }],
]) {
  test(`T03: 選んだ機能に要る権限が installation に ${label} → 順 4 で failed`, async (t) => {
    const { gh, inst } = await setup(t, { permissions });
    const flow = new G.Flow(gh);
    await G.advance(flow, 3, inst.id);
    const s = await flow.oauth();
    G.assertFailed(s, '順 4:');
    G.assertNoLeak(flow);
  });
}

test('T04: インストールの後、照合の前に repository の選択が変わる → 順 4 の照合の結果を使う', async (t) => {
  const { gh, inst } = await setup(t, { selection: 'selected' });
  const flow = new G.Flow(gh);
  await G.advance(flow, 3, inst.id);
  gh.state.repositories[inst.id] = [G.repo(7003, inst.account.login, 'gamma')];
  const s4 = await flow.oauth();
  assert.equal(s4.kind, 'input', `順 4: ${G.why(s4)}`);
  const s5 = await flow.confirm();
  G.assertCompleted(s5, flow, inst);
  G.assertNoLeak(flow);
});

test('T05: 候補を示した後に installation が利用者の一覧から消える → 順 5 で completed にしない', async (t) => {
  const { gh, inst } = await setup(t);
  const flow = new G.Flow(gh);
  await G.advance(flow, 4, inst.id);
  gh.state.installations = gh.state.installations.filter((i) => i.id !== inst.id);
  const s5 = await flow.confirm();
  G.assertFailed(s5, '順 5:');
  G.assertNoLeak(flow);
});

test('T05: 候補を示した後に installation の権限が減る → 順 5 で completed にしない', async (t) => {
  const { gh, inst } = await setup(t);
  const flow = new G.Flow(gh);
  await G.advance(flow, 4, inst.id);
  inst.permissions = { metadata: 'read' };
  const s5 = await flow.confirm();
  G.assertFailed(s5, '順 5:');
  G.assertNoLeak(flow);
});

test('T05: 候補を示した後に repository の選択が減る → 照合し直した結果に無い repository を登録しない', async (t) => {
  const { gh, inst } = await setup(t, { selection: 'selected' });
  const flow = new G.Flow(gh);
  await G.advance(flow, 4, inst.id);
  gh.state.repositories[inst.id] = gh.state.repositories[inst.id].slice(0, 1);
  const mark = gh.state.requests.length;
  const s5 = await flow.confirm();
  assert.ok(apiCalls(gh, mark).length > 0, 'GQ-18: 順 5 で照合し直す');
  // 仕様は「確かめられない対象は completed にしない」まで。failed か、照合し直した結果だけを載せた completed かは固定していない。
  if (s5.kind === 'completed') G.assertCompleted(s5, flow, inst);
  else G.assertFailed(s5, '順 5:');
  G.assertNoLeak(flow);
});

test('T06: 順 5 の時点で user access token の期限が過ぎている → completed にしない', async (t) => {
  const { gh, inst } = await setup(t);
  const flow = new G.Flow(gh);
  await G.advance(flow, 4, inst.id);
  flow.clock.ms += G.ACCESS_TTL_S * 1000 + 1000;
  const s5 = await flow.confirm();
  G.assertFailed(s5, '順 5:');
  G.assertNoLeak(flow);
});

test('T07: installation の suspended_at が値を持つ → completed にしない', async (t) => {
  const { gh, inst } = await setup(t, { suspendedAt: '2026-12-30T00:00:00Z' });
  const flow = new G.Flow(gh);
  await G.advance(flow, 3, inst.id);
  let s = await flow.oauth();
  if (s.kind === 'input') s = await flow.confirm();
  G.assertFailed(s, '順 4・5:');
  G.assertNoLeak(flow);
});

test('T07: 候補を示した後に installation の account の id が変わる → completed にしない', async (t) => {
  const { gh, inst } = await setup(t);
  const flow = new G.Flow(gh);
  await G.advance(flow, 4, inst.id);
  inst.account.id = 9002;
  const s5 = await flow.confirm();
  G.assertFailed(s5, '順 5:');
  G.assertNoLeak(flow);
});
