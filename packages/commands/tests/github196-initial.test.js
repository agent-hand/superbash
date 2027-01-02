'use strict';
// #196 A（初回登録）。仕様 docs/specs/github-app-manifest-registration.md（0622e5bc）の 3〜7 章を、葉の入出力だけで独立に確かめる。
// - 全て合成（fetch の差し替え）。実 GitHub・実 App・実認可・秘密は使わない。
//   7 章の V-3〜V-7・V-9・V-12・V-16（LAN の http callback の受理、install の戻りの state など）は未実証のままで、ここで通っても実 provider の確認にはならない。
// - state の照合・消費、form の中継 page（I-1）、existing の受け渡し（I-2・I-3）は共通側（#195）。再認可と 6.4 の T-11〜T-15 は github196-reauth（B）。
// - 各 test の名前の先頭が根拠の節、［］が旧 #103 の case 記号（無ければ 新規）。
// - reason の語のうち、この仕様が名指しするのは app_config_missing・invalid_input・exchange_failed・permission_missing・token_not_expiring。
//   それ以外（callback_invalid など）は #100 由来の固定の語として、葉の REASONS に在る語を期待に置いた。

const test = require('node:test');
const assert = require('node:assert/strict');
const { handleRegistration, REASONS } = require('../src/github/lib/registration.ts');
const fx = require('./helpers/github196-initial.js');

const BOTH = ['release.create', 'repo.create'];
const fail = (reason) => ({ kind: 'failed', reason });
const sorted = (a) => [...a].sort();
const count = (w, key) => w.calls.filter((c) => c.key === key).length;

const begin = (w, context = fx.start(1), input = {}) => handleRegistration({ op: 'begin', input, context }, w.deps);
const resume = (w, type, payload, context, n) => handleRegistration({
  op: 'resume', event: { type, ...payload }, context, start: fx.start(n),
}, w.deps);

/** 一覧で対象を選び終えた所（操作を選ぶ画面）。一覧の取得は github-lookup-230.test.js で見る（#230）。 */
const chosen = (w) => {
  const { type, id, login } = w.account;
  return handleRegistration({
    op: 'resume', event: { type: 'input', values: { owner: `${type}:${id}` } }, context: { v: 2, phase: 'owner', owners: [{ type, id, login }] }, start: fx.start(1),
  }, w.deps);
};

/**
 * 順 1（操作の画面）〜upto を通す。s[n] が順 n の応答。failed・completed の後は進めない。
 * o.before[n] は順 n の要求の直前に呼ぶ（合成の応答を途中で変える）。
 */
async function walk(w, upto, o = {}) {
  const s = [undefined];
  const next = async (make) => {
    const prev = s[s.length - 1];
    if (s.length > upto) return;
    if (prev && (prev.kind === 'failed' || prev.kind === 'completed')) return;
    const n = s.length;
    if (o.before && o.before[n]) await o.before[n]();
    s.push(await make(prev, n));
  };
  await next(() => chosen(w));
  await next((p, n) => resume(w, 'input', { values: o.values ?? w.values }, p.context, n));
  await next((p, n) => resume(w, 'callback', { params: o.manifest ?? { code: fx.MCODE, state: 'state-2' } }, p.context, n));
  await next((p, n) => resume(w, 'callback', { params: o.setup ?? { installation_id: '77', setup_action: 'install', state: 'state-3' } }, p.context, n));
  await next((p, n) => resume(w, 'callback', { params: o.oauth ?? { code: fx.OCODE, state: 'state-4' } }, p.context, n));
  await next((p, n) => resume(w, 'input', { values: o.confirm ?? { target: w.target } }, p.context, n));
  return s;
}

/** 4 章「秘密」: 画面へ出る所（screen・url・post）と failed に秘密が無い。code・pem・webhook_secret・応答の文は step のどこにも無い。 */
function assertHidden(step) {
  const whole = JSON.stringify(step);
  for (const m of [fx.PEM, fx.HOOK, fx.MCODE, fx.OCODE, fx.MARK]) assert.equal(whole.includes(m), false, `${step.kind}: ${m}`);
  let shown = null;
  if (step.kind === 'input') shown = step.screen;
  if (step.kind === 'interaction') shown = { url: step.url, post: step.post ?? null };
  if (step.kind === 'failed') shown = step;
  if (shown !== null) {
    const text = JSON.stringify(shown);
    for (const m of [fx.SECRET, fx.ACCESS, fx.REFRESH]) assert.equal(text.includes(m), false, `${step.kind}: ${m}`);
  }
  if (step.kind === 'failed') {
    assert.deepEqual(Object.keys(step).sort(), ['kind', 'reason']);
    assert.ok(REASONS.includes(step.reason));
  }
}

// bb-a3qrv4 の追加。旧 #103 の helpers/github-register.js の KINDS・FIELD_TYPES・RFC3339_UTC・checkStep と同じ内容。
const KINDS = ['input', 'interaction', 'pending', 'completed', 'failed'];
const FIELD_TYPES = ['text', 'select', 'multiselect', 'password'];
const RFC3339_UTC = /^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}([.][0-9]+)?(Z|[+]00:00)$/;

function checkStep(step) {
  assert.ok(step && typeof step === 'object' && !Array.isArray(step), '応答は object である');
  assert.ok(KINDS.includes(step.kind), `kind が 5 つのどれでも無い: ${String(step.kind)}`);
  if (step.kind === 'input') {
    assert.ok(step.screen && typeof step.screen.title === 'string', 'input の screen.title は文字列');
    assert.ok(Array.isArray(step.screen.fields), 'input の screen.fields は配列');
    for (const f of step.screen.fields) {
      assert.equal(typeof f.name, 'string', '欄の name は文字列');
      assert.equal(typeof f.label, 'string', '欄の label は文字列');
      assert.ok(FIELD_TYPES.includes(f.type), `欄の type が画面定義に無い: ${String(f.type)}`);
      assert.equal(typeof f.required, 'boolean', '欄の required は真偽値');
      assert.notEqual(f.type, 'password', `password 型の欄がある（${f.name}）`);
      assert.doesNotMatch(`${f.name} ${f.label}`, /token|secret|password|トークン|パスワード/i, `token を入れる欄がある（${f.name}）`);
      if (f.options !== undefined) {
        assert.ok(Array.isArray(f.options), '欄の options は配列');
        for (const o of f.options) {
          assert.equal(typeof o.value, 'string', '候補の value は文字列');
          assert.equal(typeof o.label, 'string', '候補の label は文字列');
        }
      }
    }
    assert.ok('context' in step, 'input は context を持つ');
  } else if (step.kind === 'interaction') {
    assert.equal(typeof step.url, 'string', 'interaction の url は文字列');
    assert.match(step.url, /^https?:[/][/]/, 'interaction の url は http・https');
    assert.ok(step.wait && typeof step.wait.type === 'string', 'interaction は wait を持つ');
    assert.ok('context' in step, 'interaction は context を持つ');
  } else if (step.kind === 'completed') {
    assert.equal(typeof step.target, 'string', 'completed の target は文字列');
    assert.ok(step.credentials && typeof step.credentials === 'object' && Object.keys(step.credentials).length > 0, 'completed の credentials は空で無い object');
  } else if (step.kind === 'failed') {
    assert.equal(typeof step.reason, 'string', 'failed の reason は文字列');
  }
}

/** 旧 assertNoLeak（画面へ出る所）: 実際に使われた code_verifier が、input の screen・interaction の url と post・failed の全体・completed の target に無い。 */
function assertVerifierHidden(steps, verifier) {
  assert.equal(typeof verifier, 'string');
  assert.ok(verifier.length >= 43);
  steps.forEach((step, i) => {
    let shown = '';
    if (step.kind === 'input') shown = JSON.stringify(step.screen);
    if (step.kind === 'interaction') shown = JSON.stringify({ url: step.url, post: step.post ?? null });
    if (step.kind === 'failed') shown = JSON.stringify(step);
    if (step.kind === 'completed') shown = step.target;
    assert.equal(shown.includes(verifier), false, `step ${i + 1} (${step.kind}): code_verifier`);
  });
}

// 4 章 順 1・6 章 begin。旧 C01〜C03（App 設定が無いと begin で failed）は廃止: 初回は App 設定を読まない。
// 残るのは callbackUrl が無い時と宛先が無い時の app_config_missing だけ（6 章）。
test('4章 順1・6章 begin［旧 C01〜C03 の置換］: App 設定が無くても begin は一覧用の App の form（#230）。app_config_missing は callbackUrl か宛先が無い時だけ', async () => {
  const w = fx.world();
  const s1 = await begin(w);
  assert.equal(s1.kind, 'interaction');
  assert.deepEqual(s1.context, { v: 2, phase: 'discovery-manifest' });
  assert.equal(s1.url, `${fx.WEB}/settings/apps/new?state=state-1`);
  assert.equal(w.calls.length, 0);
  assertHidden(s1);
  const s2 = await chosen(w);
  assert.deepEqual(s2.screen.fields.map((f) => f.name), ['features']);
  assert.deepEqual(sorted(s2.screen.fields[0].options.map((x) => x.value)), BOTH);
  assert.equal(w.calls.length, 0);
  assertHidden(s2);

  assert.deepEqual(await begin(w, { registrationId: 'r196a', state: 'state-1' }), fail('app_config_missing'));
  const bare = fx.world();
  delete bare.deps.endpoints;
  assert.deepEqual(await begin(bare), fail('app_config_missing'));
  // C-22: begin の input は空の object だけ。
  assert.deepEqual(await begin(w, fx.start(1), { target: 'x' }), fail('invalid_input'));
  // 旧 C01〜C03（bb-a3qrv4 の追加）: provider へ要求しない。failed の 3 種は秘密を出さない。
  assert.equal(bare.calls.length, 0);
  for (const got of [
    await begin(w, { registrationId: 'r196a', state: 'state-1' }),
    await begin(bare),
    await begin(w, fx.start(1), { target: 'x' }),
  ]) {
    assert.equal(got.kind, 'failed');
    assertHidden(got);
  }
  assert.equal(w.calls.length, 0);
});

// 3.2（post.fields）・4 章 順 2（宛先と state）・5 章（manifest の欄）・5.1（所有者で宛先が決まる）。
for (const c of [
  { type: 'User', path: '/settings/apps/new' },
  { type: 'Organization', path: '/organizations/Synth-Org/settings/apps/new' },
]) {
  test(`3.2・4章 順2・5章・5.1［新規］: ${c.type} の manifest の form（宛先・state・欄。合成。V-4 は未実証）`, async () => {
    const w = fx.world({ type: c.type, features: BOTH });
    const s = await walk(w, 2);
    const step = s[2];
    assert.equal(step.kind, 'interaction');
    const u = new URL(step.url);
    assert.equal(`${u.origin}${u.pathname}`, `${fx.WEB}${c.path}`);
    assert.deepEqual([...u.searchParams.keys()], ['state']);
    assert.equal(u.searchParams.get('state'), 'state-2');
    assert.deepEqual(step.wait, { type: 'callback' });
    assert.deepEqual(Object.keys(step.post), ['fields']);
    assert.deepEqual(Object.keys(step.post.fields), ['manifest']);
    // #214（ADR 0008）: 宣言は最上位に置く。post の中に足すと、0.7.5 までの server は登録を失敗にする。
    assert.equal(step.autoSubmit, true);
    // 自動で送ってよい宛先は、manifest が静的に許す公式の origin 1 つ。
    assert.equal(require('../.manifest/toolconfig.json').commands.find((c) => c.name === 'github').autoSubmitOrigin, 'https://github.com');
    const m = JSON.parse(step.post.fields.manifest);
    // default_events・hook_attributes は付けない（5 章）。
    assert.deepEqual(Object.keys(m).sort(), ['callback_urls', 'default_permissions', 'name', 'public', 'redirect_url', 'request_oauth_on_install', 'setup_url', 'url']);
    assert.match(m.name, /^superbash-[0-9a-f]{8}$/);
    assert.ok(m.name.length <= 34);
    assert.equal(m.url, fx.HOME);
    assert.equal(m.redirect_url, fx.CB);
    assert.deepEqual(m.callback_urls, [fx.CB]);
    assert.equal(m.setup_url, fx.CB);
    assert.equal(m.request_oauth_on_install, false);
    assert.equal(m.public, false);
    assert.deepEqual(m.default_permissions, { administration: 'write', contents: 'write', metadata: 'read' });
    assert.equal(step.context.v, 2);
    assert.equal(step.context.phase, 'manifest');
    assert.deepEqual(sorted(step.context.features), BOTH);
    assert.equal(step.context.app, undefined);
    // App はまだ無い。葉はこの段で GitHub へ要求しない。
    assert.equal(w.calls.length, 0);
    assertHidden(step);
  });
}

// 4 章「権限」（最小権限）・5.1（組織名は英数字とハイフンだけ）。
test('4章 権限・5.1［新規］: default_permissions は選んだ機能の最小。機能・所有者の不正は failed で、form を返さない', async () => {
  const w = fx.world();
  const s1 = await chosen(w);
  const perms = async (features) => {
    const got = await resume(w, 'input', { values: { features } }, s1.context, 2);
    assert.equal(got.kind, 'interaction');
    return JSON.parse(got.post.fields.manifest).default_permissions;
  };
  assert.deepEqual(await perms(['repo.create']), { administration: 'write', metadata: 'read' });
  assert.deepEqual(await perms(['release.create']), { contents: 'write', metadata: 'read' });
  for (const features of [[], ['nope'], ['repo.create', 'nope'], undefined]) {
    assert.deepEqual(await resume(w, 'input', { values: { features } }, s1.context, 2), fail('invalid_feature_selection'));
  }
  // 所有者は一覧で選んだ物だけ。画面の値では受けず、形の違う context も断る（#230）。
  assert.equal((await resume(w, 'input', { values: { features: ['repo.create'], owner: 'Synth-Org' } }, s1.context, 2)).kind, 'failed');
  for (const owner of ['a/b', 'a b', '../x', 'a?b', 'a#b', 7]) {
    const got = await resume(w, 'input', { values: { features: ['repo.create'] } }, { ...s1.context, owner: { ...s1.context.owner, login: owner } }, 2);
    assert.equal(got.kind, 'failed', String(owner));
    assertHidden(got);
  }
  // state は共通側が step ごとに渡す（C-11）。無い要求では form を作らない。
  const noStart = await handleRegistration({ op: 'resume', event: { type: 'input', values: { features: ['repo.create'] } }, context: s1.context }, w.deps);
  assert.equal(noStart.kind, 'failed');
  assert.equal(w.calls.length, 0);
});

// 4 章 順 3・6 章の表（pem・webhook_secret は保持しない。app は context.app）。V-3（認証なし）は合成での確認。
test('4章 順3・6章［新規］: conversion の要求と、install の URL・context.app（合成。V-3・V-9 は未実証）', async () => {
  const w = fx.world({ type: 'Organization' });
  const s = await walk(w, 3);
  assert.equal(w.calls.length, 1);
  const c = w.calls[0];
  assert.equal(c.method, 'POST');
  assert.equal(c.url, `${fx.API}/app-manifests/${fx.MCODE}/conversions`);
  assert.equal(c.body, undefined);
  assert.equal(Object.keys(c.headers).some((h) => h.toLowerCase() === 'authorization'), false);
  const step = s[3];
  assert.equal(step.kind, 'interaction');
  assert.equal(step.post, undefined);
  assert.equal(step.url, `${fx.WEB}/apps/${fx.SLUG}/installations/new?state=state-3`);
  assert.deepEqual(step.wait, { type: 'callback' });
  assert.equal(step.context.phase, 'setup');
  assert.deepEqual(sorted(step.context.features), ['repo.create']);
  assert.deepEqual(step.context.app, w.app);
  // 前の step の state を持ち越さない。
  assert.equal(JSON.stringify(step).includes('state-2'), false);
  assertHidden(step);
});

// 4 章「失敗」（404・422 は exchange_failed）・6 章（REASONS を増やさない）・V-2（例の欄が常に返る保証は無い）。
test('4章 失敗・6章・V-2［新規］: conversion の失敗・欄の欠落は exchange_failed。応答の文・秘密を reason に入れない（合成）', async () => {
  const replies = [
    { status: 404, data: { message: fx.MARK } },
    { status: 422, data: { message: fx.MARK, client_secret: fx.SECRET } },
    { status: 500, raw: fx.MARK },
    { status: 201, raw: fx.MARK },
    { status: 201, data: fx.conversion({ slug: undefined }) },
    { status: 201, data: fx.conversion({ client_id: undefined }) },
    { status: 201, data: fx.conversion({ client_secret: undefined }) },
    { status: 201, data: fx.conversion({ owner: undefined }) },
    'network',
  ];
  for (const reply of replies) {
    const w = fx.world({ routes: { [fx.KEY.conv]: reply } });
    const s = await walk(w, 6);
    assert.deepEqual(s[3], fail('exchange_failed'), JSON.stringify(reply));
    assert.equal(s.length, 4);
    assert.equal(count(w, fx.KEY.conv), 1);
  }
});

// 4 章 順 3（callback の code）。code が無い・path を壊す値では conversion を呼ばない。
test('4章 順3［新規］: manifest の callback に code が無い・不正 → failed。conversion を呼ばない', async () => {
  const w = fx.world();
  const s = await walk(w, 2);
  for (const params of [{}, { state: 'state-2' }, { code: '' }, { code: 'a/b' }, { code: '../x' }, { code: 5 }]) {
    const got = await resume(w, 'callback', { params }, s[2].context, 3);
    assert.deepEqual(got, fail('callback_invalid'), JSON.stringify(params));
  }
  assert.equal(w.calls.length, 0);
});

// 旧 C05（機能に要る権限が App の権限構成に無い → failed）。6 章: permitsAll は conversion の応答の permissions との照合（順 3）へ移る。
test('4章 順3・6章［旧 C05］: conversion の permissions が要求に足りない → permission_missing。install の URL を返さない（合成）', async () => {
  for (const permissions of [{ metadata: 'read' }, { administration: 'read', metadata: 'read' }, undefined]) {
    const w = fx.world({ features: ['repo.create'], routes: { [fx.KEY.conv]: { status: 201, data: fx.conversion({ permissions }) } } });
    const s = await walk(w, 6);
    assert.deepEqual(s[3], fail('permission_missing'), JSON.stringify(permissions ?? null));
    assert.equal(s.length, 4);
  }
});

// 4 章「state」（step ごとに別の state）と二重処理。state の消費そのものは共通側（C-5・C-11）で、ここは葉の側の明示の失敗だけを見る。
test('4章 state・失敗［新規］: 二重処理。使用済みの code の再送（合成の誤り応答）と、段に合わない event は failed。state は step ごと', async () => {
  const w = fx.world({
    routes: {
      [fx.KEY.conv]: (n) => (n === 1 ? { status: 201, data: fx.conversion() } : { status: 404, data: { message: 'Not Found' } }),
      [fx.KEY.token]: (n) => (n === 1 ? { status: 200, data: fx.token() } : { status: 200, data: { error: 'bad_verification_code' } }),
    },
  });
  const s = await walk(w, 6);
  assert.equal(s[6].kind, 'completed');
  assert.deepEqual([2, 3, 4].map((n) => new URL(s[n].url).searchParams.get('state')), ['state-2', 'state-3', 'state-4']);

  assert.deepEqual(await resume(w, 'callback', { params: { code: fx.MCODE } }, s[2].context, 7), fail('exchange_failed'));
  assert.deepEqual(await resume(w, 'callback', { params: { code: fx.OCODE } }, s[4].context, 7), fail('exchange_failed'));

  assert.deepEqual(await resume(w, 'callback', { params: { code: fx.MCODE } }, s[1].context, 7), fail('invalid_input'));
  assert.deepEqual(await resume(w, 'input', { values: { target: w.target } }, s[3].context, 7), fail('invalid_input'));
  assert.deepEqual(await resume(w, 'callback', { params: { installation_id: '77' } }, s[5].context, 7), fail('invalid_input'));
  assert.deepEqual(await resume(w, 'poll', {}, s[3].context, 7), fail('invalid_input'));
});

// 旧 N01〜N04。4 章の順 1〜6 の全体（初回は interaction が 3 つ）。V-10（installation を user access token で照合）・V-11（PKCE S256）。
for (const [mark, type, selection] of [
  ['N01', 'User', 'all'],
  ['N02', 'User', 'selected'],
  ['N03', 'Organization', 'all'],
  ['N04', 'Organization', 'selected'],
]) {
  test(`4章 順1〜6・5.1・6章［旧 ${mark}］: 正常（${type}・${selection}）。input → interaction ×3 → input → completed（合成。V-4・V-5 は未実証）`, async () => {
    const w = fx.world({ type, selection, features: BOTH });
    const s = await walk(w, 6);
    assert.deepEqual(s.slice(1).map((x) => x.kind), ['input', 'interaction', 'interaction', 'interaction', 'input', 'completed']);
    assert.ok(s[2].post);
    assert.equal(s[3].post, undefined);
    assert.equal(s[4].post, undefined);
    assert.deepEqual(s[3].context.app, w.app);

    // 順 4: authorize。state・PKCE・redirect_uri。client_secret は URL に無い。
    const a = new URL(s[4].url);
    assert.equal(`${a.origin}${a.pathname}`, `${fx.WEB}/login/oauth/authorize`);
    assert.equal(a.searchParams.get('client_id'), fx.CLIENT_ID);
    assert.equal(a.searchParams.get('redirect_uri'), fx.CB);
    assert.equal(a.searchParams.get('state'), 'state-4');
    assert.equal(a.searchParams.get('code_challenge_method'), 'S256');
    assert.equal(a.searchParams.has('client_secret'), false);
    assert.equal(s[4].context.phase, 'oauth');

    // 順 5: code 交換。verifier は authorize の challenge と対になる。
    assert.equal(count(w, fx.KEY.token), 1);
    const ex = w.calls.find((k) => k.key === fx.KEY.token);
    assert.equal(ex.url, `${fx.WEB}/login/oauth/access_token`);
    const body = new URLSearchParams(ex.body);
    assert.equal(body.get('client_id'), fx.CLIENT_ID);
    assert.equal(body.get('client_secret'), fx.SECRET);
    assert.equal(body.get('code'), fx.OCODE);
    assert.equal(body.get('redirect_uri'), fx.CB);
    assert.equal(a.searchParams.get('code_challenge'), fx.challenge(body.get('code_verifier')));
    assert.notEqual(a.searchParams.get('code_challenge'), body.get('code_verifier'));

    // 順 5・6: installation は user access token で照合する（V-10）。確認の後にも照合し直す。
    const lists = w.calls.filter((k) => k.key === fx.KEY.inst);
    assert.ok(lists.length >= 2);
    for (const k of lists) assert.equal(k.headers.Authorization, `Bearer ${fx.ACCESS}`);
    assert.equal(s[5].context.phase, 'confirm');
    const targetField = s[5].screen.fields.find((f) => f.name === 'target');
    assert.deepEqual(targetField.options.map((x) => x.value), [w.target]);

    // 順 6: completed。
    const d = s[6];
    assert.equal(d.target, w.target);
    assert.equal(d.context, undefined);
    assert.deepEqual(d.credentials.registration, { app: w.app });
    assert.deepEqual(d.credentials.account, w.account);
    assert.equal(d.credentials.installationId, 77);
    assert.equal(d.credentials.repositorySelection, selection);
    if (selection === 'selected') {
      assert.deepEqual(d.credentials.repositories, [
        { id: 1001, fullName: `${w.account.login}/alpha` },
        { id: 1002, fullName: `${w.account.login}/beta` },
      ]);
    }
    assert.deepEqual(sorted(d.credentials.features), BOTH);
    // V-11・V-14: 8 時間と 6 か月（合成の expires_in から）。
    assert.equal(Date.parse(d.credentials.accessTokenExpiresAt), fx.NOW + fx.ACCESS_TTL * 1000);
    assert.equal(Date.parse(d.credentials.refreshTokenExpiresAt), fx.NOW + fx.REFRESH_TTL * 1000);
    // 6.4 record の形: client_secret は registration の下だけ。pem・webhook_secret・code は record に無い（assertHidden）。
    const { registration, ...usage } = d.credentials;
    assert.ok(registration);
    assert.equal(JSON.stringify(usage).includes(fx.SECRET), false);
    for (const step of s.slice(1)) assertHidden(step);

    // 以下は bb-a3qrv4 の追加（旧 #103 に在って現行 A に欠けた不変条件）。
    // 旧 helper checkStep: 応答の型。
    for (const step of s.slice(1)) checkStep(step);
    // 旧 63・69 行: interaction の wait は callback。
    for (const n of [2, 3, 4]) assert.deepEqual(s[n].wait, { type: 'callback' }, `順 ${n}`);
    // 旧 76・77 行: code_challenge の形と fragment。
    assert.match(a.searchParams.get('code_challenge') ?? '', /^[A-Za-z0-9_-]{43}$/);
    assert.equal(a.hash, '');
    // 旧 94 行: code_verifier の長さ。
    const verifier = body.get('code_verifier');
    assert.equal(typeof verifier, 'string');
    assert.ok(verifier.length >= 43 && verifier.length <= 128, `code_verifier の長さ: ${verifier.length}`);
    // 旧 84〜86 行: repository の照会は user access token で行う。
    const repoCalls = w.calls.filter((k) => k.key === fx.KEY.repos);
    assert.ok(repoCalls.length > 0, 'repository の照会が無い');
    for (const k of repoCalls) assert.equal(k.headers.Authorization, `Bearer ${fx.ACCESS}`);
    // 旧 helper assertCompleted: 完成 record。
    // bb-mihdhj の追加。旧 helper 415〜416 行の kind。根拠: 製品 registration.ts の CREDENTIAL_KIND（固定値）と docs/specs/github-credential-registration.md 6.1。欄の集合「11 欄ちょうど」は旧固有なので見ない。
    assert.equal(d.credentials.kind, 'github-app-user-token');
    assert.equal(typeof d.target, 'string');
    assert.equal(d.target, w.account.login.toLowerCase());
    const cred = d.credentials;
    assert.equal(cred.accessToken, fx.ACCESS);
    assert.equal(cred.refreshToken, fx.REFRESH);
    for (const k of ['accessTokenExpiresAt', 'refreshTokenExpiresAt', 'verifiedAt']) {
      assert.equal(typeof cred[k], 'string', k);
      assert.match(cred[k], RFC3339_UTC, k);
    }
    assert.equal(Date.parse(cred.verifiedAt), fx.NOW);
    assert.deepEqual(Object.keys(cred.account).sort(), ['id', 'login', 'type']);
    assert.ok(Array.isArray(cred.repositories));
    if (selection === 'all') assert.deepEqual(cred.repositories, []);
    // 旧 helper assertCompleted: OAuth の code・manifest の code・code_verifier・state を completed に入れない。
    const wholeDone = JSON.stringify(d);
    for (const m of [fx.OCODE, fx.MCODE, verifier, 'state-1', 'state-2', 'state-3', 'state-4', 'state-5', 'state-6']) {
      assert.equal(wholeDone.includes(m), false, `completed に ${m === verifier ? 'code_verifier' : m}`);
    }
    // 旧 helper assertNoLeak（画面へ出る所）: code_verifier。
    assertVerifierHidden(s.slice(1), verifier);
  });
}

// 5.1（private な App は所有者の account にだけ install できる。V-13）・V-10（戻りの installation_id を信用しない）。
test('5.1・V-10・V-13［新規］: install 先が App の所有者と違う・別の App の installation は completed にしない（合成）', async () => {
  const other = fx.world({ installation: { account: { login: 'Someone-Else', id: 9, type: 'User' } } });
  const a = await walk(other, 6);
  assert.equal(a[5].kind, 'failed');
  assert.equal(a.length, 6);
  assertHidden(a[5]);

  const foreign = fx.world({ installation: { app_slug: 'another-app' } });
  const b = await walk(foreign, 6);
  assert.equal(b[5].kind, 'failed');
  assert.equal(b.length, 6);
  assertHidden(b[5]);

  // 所有者の照合は login の大文字小文字を区別しない（target は小文字。C-22）。
  const lower = fx.world({ installation: { account: { login: 'synth-org', id: 5, type: 'Organization' } } });
  const c = await walk(lower, 6);
  assert.equal(c[6].kind, 'completed');
  assert.equal(c[6].target, 'synth-org');
});

// 旧 J04・J05。4 章 順 4・V-10。V-5（install の戻りに state が付くか）は未実証で、葉は戻りの state を読まない（照合は共通側）。
test('4章 順4・V-10［旧 J04・J05］: setup の戻りの installation_id が無い・空・数値で無い、code だけが来る → failed。認可へ進まない（合成。V-5 は未実証）', async () => {
  const w = fx.world();
  const s = await walk(w, 3);
  const before = w.calls.length;
  const bad = [
    { setup_action: 'install' },
    { installation_id: '' },
    { installation_id: 'abc' },
    { installation_id: '12abc' },
    { installation_id: '0' },
    { installation_id: '-1' },
    { installation_id: 77 },
    { code: fx.OCODE },
  ];
  for (const params of bad) {
    const got = await resume(w, 'callback', { params }, s[3].context, 4);
    assert.deepEqual(got, fail('callback_invalid'), JSON.stringify(params));
  }
  assert.equal(w.calls.length, before);
  const ok = await resume(w, 'callback', { params: { installation_id: '77' } }, s[3].context, 4);
  assert.equal(ok.kind, 'interaction');
  assert.equal(new URL(ok.url).searchParams.get('state'), 'state-4');
  assert.equal(w.calls.length, before);
});

// 旧 J01〜J03。V-10: 戻りの installation_id は偽装され得るので、利用者の一覧に無ければ確認済みにしない。
for (const [mark, label, arrange] of [
  ['J01', '他人の installation（repository の照会には答えるが、利用者の一覧に無い）', (w) => w.installations([{ ...w.inst, id: 88 }])],
  ['J02', '存在しない installation', (w) => { w.installations([]); w.table[fx.KEY.repos] = undefined; }],
  ['J03', '認可した利用者の installation の一覧に無い', (w) => w.installations([{ ...w.inst, id: 99, account: { login: 'Someone-Else', id: 9, type: 'User' } }])],
]) {
  test(`4章 順4〜5・V-10［旧 ${mark}］: setup の installation_id が ${label} → 順4 は interaction、順5 で failed（合成）`, async () => {
    const w = fx.world();
    arrange(w);
    const s = await walk(w, 6);
    assert.equal(s[4].kind, 'interaction');
    assert.deepEqual(s[5], fail('installation_not_found'));
    assert.equal(s.length, 6);
  });
}

// 旧 J06。4 章 順 5。
test('4章 順5［旧 J06］: OAuth の callback に code が無い・拒否 → failed。code を交換しない', async () => {
  const w = fx.world();
  const s = await walk(w, 4);
  for (const params of [{}, { state: 'state-4' }, { code: '' }]) {
    assert.deepEqual(await resume(w, 'callback', { params }, s[4].context, 5), fail('callback_invalid'), JSON.stringify(params));
  }
  assert.deepEqual(await resume(w, 'callback', { params: { error: 'access_denied', error_description: fx.MARK } }, s[4].context, 5), fail('authorization_denied'));
  assert.equal(count(w, fx.KEY.token), 0);
});

// 旧 X01。5 章（期限なしは token_not_expiring）・V-11。
test('5章・V-11［旧 X01］: code の交換の応答に expires_in・refresh_token・refresh_token_expires_in が無い → token_not_expiring（合成。V-6 は未実証）', async () => {
  for (const key of ['expires_in', 'refresh_token', 'refresh_token_expires_in']) {
    const w = fx.world({ routes: { [fx.KEY.token]: { status: 200, data: fx.token({ [key]: undefined }) } } });
    const s = await walk(w, 6);
    assert.deepEqual(s[5], fail('token_not_expiring'), key);
    assert.equal(s.length, 6);
    assert.equal(count(w, fx.KEY.inst), 0);
    // 旧 X01（bb-a3qrv4 の追加）: 交換の応答を受けた上での failed。
    assert.equal(count(w, fx.KEY.token), 1, key);
  }
});

// 旧 X02。4 章「秘密」・6.4（failed の理由に出さない）。
test('4章 秘密・6.4［旧 X02］: code の交換・照合の API の誤り応答 → failed。reason に応答の本文を入れない（合成）', async () => {
  for (const reply of [
    { status: 200, data: { error: 'bad_verification_code', error_description: fx.MARK } },
    { status: 500, data: { message: fx.MARK } },
    { status: 500, raw: fx.MARK },
    'network',
  ]) {
    const w = fx.world({ routes: { [fx.KEY.token]: reply } });
    const s = await walk(w, 6);
    assert.deepEqual(s[5], fail('exchange_failed'), JSON.stringify(reply));
    assert.equal(s.length, 6);
  }
  for (const key of [fx.KEY.inst, fx.KEY.repos]) {
    const w = fx.world({ routes: { [key]: { status: 500, data: { message: fx.MARK } } } });
    const s = await walk(w, 6);
    assert.deepEqual(s[5], fail('verification_failed'), key);
    assert.equal(s.length, 6);
  }
});

// 旧 T01・T02。4 章 順 6（#100 5.3 の順 5: 候補外は、やり直しの input にせず failed）。
test('4章 順6［旧 T01・T02］: 候補に無い owner は failed（やり直しの input にしない）。候補に無い repository も failed（合成）', async () => {
  const w = fx.world({ selection: 'selected' });
  const s = await walk(w, 5);
  assert.equal(s[5].kind, 'input');
  // 旧 T01・T02（bb-a3qrv4 の追加）: 順 5 の input は登録対象の候補を示す。
  const targetOptions = s[5].screen.fields.find((f) => f.name === 'target')?.options;
  assert.ok(Array.isArray(targetOptions) && targetOptions.length >= 1, '登録対象の候補を示す');
  const before = w.calls.length;
  for (const target of ['other-owner', 'Synth-Org', '', undefined]) {
    assert.deepEqual(await resume(w, 'input', { values: { target } }, s[5].context, 6), fail('invalid_target_selection'), String(target));
  }
  assert.equal(w.calls.length, before);
  // T02: 確認の入力に候補外の repository を足したら failed。completed にしない（record を返さない）。
  const extra = { target: w.target, repository: 'Synth-Org/not-granted', repositories: ['Synth-Org/not-granted'] };
  const got = await resume(w, 'input', { values: extra }, s[5].context, 6);
  assert.equal(got.kind, 'failed');
  assert.equal(got.credentials, undefined);
  // bb-mihdhj の追加。旧 helper assertFailed（404〜408 行）: failed の欄は kind・reason だけ、reason は REASONS の語（空で無い）、応答の本文・秘密を含まない。
  assertHidden(got);
  assert.ok(typeof got.reason === 'string' && got.reason.length > 0);
});

// 旧 T03。4.2 に在る既存の permission_missing。
test('4章 順5［旧 T03］: 選んだ機能に要る権限が installation に無い・read だけ → permission_missing（合成）', async () => {
  for (const permissions of [{ metadata: 'read' }, { administration: 'read', metadata: 'read' }]) {
    const w = fx.world({ features: ['repo.create'], installation: { permissions } });
    const s = await walk(w, 6);
    assert.equal(s[4].kind, 'interaction');
    assert.deepEqual(s[5], fail('permission_missing'), JSON.stringify(permissions));
    assert.equal(s.length, 6);
  }
});

// 旧 T04。5.1（対象の repository は GitHub の install の画面で選ぶ。葉は照合の結果を使う）。
test('5.1・4章 順5〜6［旧 T04］: install の後、照合の前に repository の選択が変わる → 照合の結果を使う（合成）', async () => {
  const w = fx.world({ selection: 'all' });
  const s = await walk(w, 6, { before: { 5: () => w.installations([{ ...w.inst, repository_selection: 'selected' }]) } });
  assert.equal(s[6].kind, 'completed');
  assert.equal(s[6].credentials.repositorySelection, 'selected');
  assert.deepEqual(s[6].credentials.repositories.map((r) => r.id), [1001, 1002]);

  // 旧 T04（bb-a3qrv4 の追加）: selected の世界で、順 5 の前に repository の一覧が別の 1 件へ変わる → 差し替え後の一覧。
  const sel = fx.world({ selection: 'selected' });
  const gamma = { id: 1003, full_name: `${sel.account.login}/gamma` };
  const g = await walk(sel, 6, { before: { 5: () => sel.repositories([gamma]) } });
  assert.equal(g[6].kind, 'completed');
  assert.deepEqual(g[6].credentials.repositories, [{ id: 1003, fullName: `${sel.account.login}/gamma` }]);
});

// 旧 T05。確認の後に照合し直す（4 章 順 6）。
test('4章 順6［旧 T05］: 候補を示した後に installation が消える・権限が減る → completed にしない。repository が減る → 無い物を登録しない（合成）', async () => {
  const gone = fx.world();
  const a = await walk(gone, 6, { before: { 6: () => gone.installations([]) } });
  assert.deepEqual(a[6], fail('installation_not_found'));

  const less = fx.world({ features: ['repo.create'] });
  const b = await walk(less, 6, { before: { 6: () => less.installations([{ ...less.inst, permissions: { metadata: 'read' } }]) } });
  assert.deepEqual(b[6], fail('permission_missing'));

  const fewer = fx.world({ selection: 'selected' });
  const c = await walk(fewer, 6, { before: { 6: () => fewer.repositories([fewer.repos[0]]) } });
  assert.equal(c[6].kind, 'completed');
  assert.deepEqual(c[6].credentials.repositories, [{ id: 1001, fullName: 'Synth-Org/alpha' }]);

  // 旧 T05（bb-a3qrv4 の追加）: failed の応答に秘密が無い。順 6 の確認の時に照合の API を呼び直している（順 5 までの回数より増える）。
  assertHidden(a[6]);
  assertHidden(b[6]);
  const reaudit = async (make, arrange) => {
    const base = make();
    await walk(base, 5);
    const full = make();
    await walk(full, 6, { before: { 6: () => arrange(full) } });
    assert.ok(count(full, fx.KEY.inst) > count(base, fx.KEY.inst), `照合 ${count(full, fx.KEY.inst)} 回 / 順 5 まで ${count(base, fx.KEY.inst)} 回`);
  };
  await reaudit(() => fx.world(), (x) => x.installations([]));
  await reaudit(() => fx.world({ features: ['repo.create'] }), (x) => x.installations([{ ...x.inst, permissions: { metadata: 'read' } }]));
  await reaudit(() => fx.world({ selection: 'selected' }), (x) => x.repositories([x.repos[0]]));
});

// 旧 T06。期限（V-11・V-14 の 8 時間。合成の時計）。
test('4章 順6・V-14［旧 T06］: 確認の時点で user access token の期限が過ぎている → completed にしない（合成の時計）', async () => {
  const w = fx.world();
  const s = await walk(w, 6, { before: { 6: () => { w.deps.now = () => fx.NOW + fx.ACCESS_TTL * 1000; } } });
  assert.deepEqual(s[6], fail('token_expired'));

  const edge = fx.world();
  const t = await walk(edge, 6, { before: { 6: () => { edge.deps.now = () => fx.NOW + fx.ACCESS_TTL * 1000 - 1; } } });
  assert.equal(t[6].kind, 'completed');
});

// 旧 T07。
test('4章 順5〜6［旧 T07］: installation の suspended_at が値を持つ・候補の後に account の id が変わる → completed にしない（合成）', async () => {
  const suspended = fx.world({ installation: { suspended_at: '2026-01-01T00:00:00Z' } });
  const a = await walk(suspended, 6);
  assert.deepEqual(a[5], fail('installation_suspended'));
  assert.equal(a.length, 6);

  const moved = fx.world();
  const b = await walk(moved, 6, { before: { 6: () => moved.installations([{ ...moved.inst, account: { ...moved.account, id: 55 } }]) } });
  assert.deepEqual(b[6], fail('verification_failed'));
});

// 葉 github credential register を実 dist cli.mjs の子 process で起こす。
// 根拠: 指示 bb-a3qrv4。共通 MCP HTTP callback・POST 中継の試験は追加しない。
const { spawnSync: cliSpawnSync } = require('node:child_process');
const cliFs = require('node:fs');
const cliPath = require('node:path');
const { ROOT: CLI_ROOT, MANIFEST: CLI_MANIFEST, makeTmp: cliMakeTmp, rmTmp: cliRmTmp, cleanEnv: cliCleanEnv } = require('./helpers/env');
const CLI_ENTRY = cliPath.join(CLI_ROOT, 'tools', 'github', 'dist', 'cli.mjs');
const CLI_NL = String.fromCharCode(10);

function cliListAll(dir) {
  const out = [];
  for (const e of cliFs.readdirSync(dir, { withFileTypes: true })) {
    out.push(cliPath.join(dir, e.name));
    if (e.isDirectory()) out.push(...cliListAll(cliPath.join(dir, e.name)));
  }
  return out;
}

function cliRegister(home, input) {
  const env = cliCleanEnv(home, { PATH: process.env.PATH });
  delete env.SUPERBASH_CREDENTIAL_ROOT;
  return cliSpawnSync(process.execPath, [CLI_ENTRY, 'credential', 'register'], { encoding: 'utf8', env, cwd: home, input, timeout: 20000 });
}

test('5.1［旧 5.1］: manifest の github に register（credentialRef は github、初期入力は無い、submit は github credential register）がある', () => {
  const manifest = JSON.parse(cliFs.readFileSync(CLI_MANIFEST, 'utf8'));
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
  ['JSON で無い', 'not json' + CLI_NL],
  ['空の object', '{}' + CLI_NL],
  ['知らない op', JSON.stringify({ op: 'unknown' }) + CLI_NL],
  ['event・context の無い resume', JSON.stringify({ op: 'resume' }) + CLI_NL],
  ['context の無い begin', JSON.stringify({ op: 'begin', input: {} }) + CLI_NL],
]) {
  test(`5.4［旧 P-23］: stdin が検査に通る RegistrationRequest で無い（${label}） → 0 で無い終了 code。context・credentials を出力しない`, () => {
    const home = cliMakeTmp('github-register-cli-');
    try {
      const r = cliRegister(home, input);
      assert.equal(r.error, undefined, String(r.error));
      assert.notEqual(r.status, 0, `stdout: ${r.stdout}`);
      assert.doesNotMatch(r.stdout, /context|credentials/, 'stdout に context・credentials を出さない');
      assert.doesNotMatch(r.stdout, /未知の副 command/, '登録コマンドの葉がある（未知の副 command で終わっていない）');
      assert.doesNotMatch(r.stderr, /未知の副 command/, '登録コマンドの葉がある（未知の副 command で終わっていない）');
    } finally {
      cliRmTmp(home);
    }
  });
}

test('5.5［旧 C01〜C03 の置換・K01］: 合成 HOME の begin → 1 行の JSON の interaction（#230）。credentials を出力せず保存の場所へ書かない', (t) => {
  const home = cliMakeTmp('github-register-cli-');
  try {
    const before = cliListAll(home);
    const request = {
      op: 'begin',
      input: {},
      context: { registrationId: 'synthetic-registration-0002', state: 'synth-state-cli-0001', callbackUrl: 'http://127.0.0.1:9/credential/callback' },
    };
    const r = cliRegister(home, JSON.stringify(request) + CLI_NL);
    assert.equal(r.error, undefined, String(r.error));
    assert.equal(r.status, 0, `stdout: ${r.stdout} stderr: ${r.stderr}`);
    const lines = r.stdout.split(CLI_NL).filter((l) => l !== '');
    assert.equal(lines.length, 1, `stdout は 1 行の JSON である。stdout: ${r.stdout} stderr: ${r.stderr}`);
    const step = JSON.parse(lines[0]);
    const after = cliListAll(home);
    t.diagnostic('K01 observed: ' + JSON.stringify({ kind: step.kind, status: r.status, stdoutContainsState: r.stdout.includes(request.context.state), stderrContainsState: r.stderr.includes(request.context.state), before, after }));
    assert.equal(step.kind, 'interaction', 'begin は一覧用の App の form を返す');
    assert.equal(new URL(step.url).searchParams.get('state'), request.context.state);
    assert.doesNotMatch(r.stdout, /credentials/, 'stdout に credentials を出さない');
    assert.doesNotMatch(r.stderr, /credentials/, 'stderr に credentials を出さない');
    // 旧 CLI 試験 83 行（bb-a3qrv4 の追加）: state は GitHub へ渡す url の 1 か所だけに在る。
    assert.equal(r.stdout.split(request.context.state).length, 2, 'state は url だけ');
    assert.ok(!r.stderr.includes(request.context.state), 'state を stderr へ出力しない');
    assert.deepEqual(after, before, 'K01: 個別コマンドは保存の場所へ書かない');
  } finally {
    cliRmTmp(home);
  }
});

// bb-a3qrv4 の追加。旧 N01〜N04 の「順 4（authorize の interaction）までは token の交換 0 回、OAuth の callback の直後に 1 回」（旧 78・82 行）。
test('4章 順4〜5［旧 N01〜N04 の交換の時点］: authorize の interaction までは token の交換 0 回、OAuth の callback の直後に 1 回（合成）', async () => {
  const w = fx.world();
  const s = await walk(w, 4);
  assert.equal(s[4].kind, 'interaction');
  assert.equal(count(w, fx.KEY.token), 0);
  const got = await resume(w, 'callback', { params: { code: fx.OCODE, state: 'state-4' } }, s[4].context, 5);
  assert.equal(got.kind, 'input');
  assert.equal(count(w, fx.KEY.token), 1);
});

// bb-a3qrv4 の追加。旧 helper assertNoLeak の process の stdout・stderr（旧 Flow.call の captured と同じく、元の write へ渡しつつ記録し、finally で必ず戻す）。
test('4章 秘密［旧 S01］: 正常の全 step の間に process の stdout・stderr へ秘密・code・code_verifier を書かない（合成）', async () => {
  const w = fx.world({ selection: 'selected', features: BOTH });
  const captured = [];
  const out = process.stdout.write;
  const err = process.stderr.write;
  process.stdout.write = function (chunk, ...rest) {
    captured.push(String(chunk));
    return out.call(process.stdout, chunk, ...rest);
  };
  process.stderr.write = function (chunk, ...rest) {
    captured.push(String(chunk));
    return err.call(process.stderr, chunk, ...rest);
  };
  let s;
  try {
    s = await walk(w, 6);
  } finally {
    process.stdout.write = out;
    process.stderr.write = err;
  }
  assert.equal(s[6].kind, 'completed');
  const verifier = new URLSearchParams(w.calls.find((k) => k.key === fx.KEY.token).body).get('code_verifier');
  const text = captured.join('');
  [fx.SECRET, fx.ACCESS, fx.REFRESH, fx.OCODE, fx.MCODE, fx.PEM, fx.HOOK, verifier].forEach((m, i) => {
    assert.equal(text.includes(m), false, `stdout・stderr に秘密（${i + 1} 番目）`);
  });
});

// bb-j2s9q5 の追加。根拠: 旧 #103 github-register.test.js の 18〜30 行（HOME と XDG_STATE_HOME を空の一時 dir にする）と 97 行（K01: 正常の完走の後に listAll(HOME) が空）。
test('5.5［旧 K01］: 正常の完走の後に保存の場所（HOME・XDG_STATE_HOME）が空（合成）', async () => {
  const home = cliMakeTmp('github196-k01-');
  const prevHome = process.env.HOME;
  const prevXdg = process.env.XDG_STATE_HOME;
  process.env.HOME = home;
  process.env.XDG_STATE_HOME = cliPath.join(home, 'state');
  try {
    const w = fx.world();
    const s = await walk(w, 6);
    assert.equal(s[6].kind, 'completed');
    assert.deepEqual(cliListAll(home), []);
  } finally {
    if (prevHome === undefined) delete process.env.HOME;
    else process.env.HOME = prevHome;
    if (prevXdg === undefined) delete process.env.XDG_STATE_HOME;
    else process.env.XDG_STATE_HOME = prevXdg;
    cliRmTmp(home);
  }
});

// bb-j2s9q5 の追加。根拠: 旧 #103 github-register.test.js の 298〜310 行（T05: 対象の repository が減る）と旧 helpers/github-register.js の assertCompleted（410〜441 行）、既存の正常系（旧 N01〜N04）の完成 record の検査。
test('4章 順6［旧 T05・旧 N01〜N04］: repository が減った後の completed の record を正常系と同じ検査で見る（合成）', async () => {
  const fewer = fx.world({ selection: 'selected' });
  const s = await walk(fewer, 6, { before: { 6: () => fewer.repositories([fewer.repos[0]]) } });
  const d = s[6];
  assert.equal(d.target, fewer.target);
  assert.equal(d.context, undefined);
  const cred = d.credentials;
  assert.equal(cred.accessToken, fx.ACCESS);
  assert.equal(cred.refreshToken, fx.REFRESH);
  for (const k of ['accessTokenExpiresAt', 'refreshTokenExpiresAt', 'verifiedAt']) {
    assert.equal(typeof cred[k], 'string', k);
    assert.match(cred[k], RFC3339_UTC, k);
  }
  assert.equal(Date.parse(cred.accessTokenExpiresAt), fx.NOW + fx.ACCESS_TTL * 1000);
  assert.equal(Date.parse(cred.refreshTokenExpiresAt), fx.NOW + fx.REFRESH_TTL * 1000);
  assert.equal(Date.parse(cred.verifiedAt), fx.NOW);
  assert.deepEqual(Object.keys(cred.account).sort(), ['id', 'login', 'type']);
  assert.deepEqual(cred.account, fewer.account);
  assert.equal(cred.installationId, 77);
  assert.equal(cred.repositorySelection, 'selected');
  // 旧 assertCompleted: selected は照合できた repository（id と full_name）を載せる。
  assert.deepEqual(cred.repositories, [{ id: fewer.repos[0].id, fullName: fewer.repos[0].full_name }]);
  assert.deepEqual(sorted(cred.features), sorted(fewer.values.features));
  // 旧 assertCompleted: OAuth の code・manifest の code・code_verifier・state を completed に入れない。
  const verifier = new URLSearchParams(fewer.calls.find((k) => k.key === fx.KEY.token).body).get('code_verifier');
  assert.equal(typeof verifier, 'string');
  assert.ok(verifier.length >= 43);
  const whole = JSON.stringify(d);
  for (const m of [fx.OCODE, fx.MCODE, verifier, 'state-1', 'state-2', 'state-3', 'state-4', 'state-5', 'state-6']) {
    assert.equal(whole.includes(m), false, `completed に ${m === verifier ? 'code_verifier' : m}`);
  }
});

// bb-j2s9q5 の追加。根拠: 旧 helpers/github-register.js の Flow.call（310〜327 行）・assertNoLeak（445〜459 行）と、旧 github-register.test.js の 117〜339 行で失敗系の各 test に assertNoLeak を掛けていた事。
// 旧 Flow.call と同じ捕捉（元の write へ渡しつつ記録し、finally で必ず戻す）を小さな関数にした物。A37 は変えない。
async function captureStd(fn) {
  const captured = [];
  const out = process.stdout.write;
  const err = process.stderr.write;
  process.stdout.write = function (chunk, ...rest) {
    captured.push(String(chunk));
    return out.call(process.stdout, chunk, ...rest);
  };
  process.stderr.write = function (chunk, ...rest) {
    captured.push(String(chunk));
    return err.call(process.stderr, chunk, ...rest);
  };
  try {
    const value = await fn();
    return { value, text: captured.join(''), chunks: captured.length };
  } finally {
    process.stdout.write = out;
    process.stderr.write = err;
  }
}

test('4章 秘密［旧 S01 の失敗系］: 失敗系の各流れの間に process の stdout・stderr へ秘密・code・code_verifier を書かない（合成）', async () => {
  // 捕捉が実際に書き込みを記録する事の確認（空の chunk なので reporter の出力は汚さない）。
  const probe = await captureStd(async () => { process.stdout.write(''); });
  assert.equal(probe.chunks, 1, '捕捉が書き込みを記録する');

  const flows = [];
  const add = (label, run) => flows.push([label, run]);

  // conversion の失敗（既存「4章 失敗・6章・V-2」と同じ 9 種の応答）。
  for (const reply of [
    { status: 404, data: { message: fx.MARK } },
    { status: 422, data: { message: fx.MARK, client_secret: fx.SECRET } },
    { status: 500, raw: fx.MARK },
    { status: 201, raw: fx.MARK },
    { status: 201, data: fx.conversion({ slug: undefined }) },
    { status: 201, data: fx.conversion({ client_id: undefined }) },
    { status: 201, data: fx.conversion({ client_secret: undefined }) },
    { status: 201, data: fx.conversion({ owner: undefined }) },
    'network',
  ]) {
    add(`conversion ${JSON.stringify(reply)}`, async () => {
      const w = fx.world({ routes: { [fx.KEY.conv]: reply } });
      const s = await walk(w, 6);
      return { w, last: s[s.length - 1] };
    });
  }

  // 旧 J04・J05: setup の戻りの installation_id の不正（既存「4章 順4・V-10［旧 J04・J05］」と同じ 8 種）。
  for (const params of [
    { setup_action: 'install' },
    { installation_id: '' },
    { installation_id: 'abc' },
    { installation_id: '12abc' },
    { installation_id: '0' },
    { installation_id: '-1' },
    { installation_id: 77 },
    { code: fx.OCODE },
  ]) {
    add(`J04/J05 ${JSON.stringify(params)}`, async () => {
      const w = fx.world();
      const s = await walk(w, 3);
      const last = await resume(w, 'callback', { params }, s[3].context, 4);
      return { w, last };
    });
  }

  // 旧 J06: OAuth の callback の code の不正・拒否（既存「4章 順5［旧 J06］」と同じ 4 種）。
  for (const params of [{}, { state: 'state-4' }, { code: '' }, { error: 'access_denied', error_description: fx.MARK }]) {
    add(`J06 ${JSON.stringify(params)}`, async () => {
      const w = fx.world();
      const s = await walk(w, 4);
      const last = await resume(w, 'callback', { params }, s[4].context, 5);
      return { w, last };
    });
  }

  // 旧 X01: 交換の応答に期限が無い（既存「5章・V-11［旧 X01］」と同じ 3 種）。
  for (const key of ['expires_in', 'refresh_token', 'refresh_token_expires_in']) {
    add(`X01 ${key}`, async () => {
      const w = fx.world({ routes: { [fx.KEY.token]: { status: 200, data: fx.token({ [key]: undefined }) } } });
      const s = await walk(w, 6);
      return { w, last: s[s.length - 1] };
    });
  }

  // 旧 X02: 交換・照合の API の誤り応答（既存「4章 秘密・6.4［旧 X02］」と同じ 6 種）。
  for (const reply of [
    { status: 200, data: { error: 'bad_verification_code', error_description: fx.MARK } },
    { status: 500, data: { message: fx.MARK } },
    { status: 500, raw: fx.MARK },
    'network',
  ]) {
    add(`X02 token ${JSON.stringify(reply)}`, async () => {
      const w = fx.world({ routes: { [fx.KEY.token]: reply } });
      const s = await walk(w, 6);
      return { w, last: s[s.length - 1] };
    });
  }
  for (const key of [fx.KEY.inst, fx.KEY.repos]) {
    add(`X02 ${key}`, async () => {
      const w = fx.world({ routes: { [key]: { status: 500, data: { message: fx.MARK } } } });
      const s = await walk(w, 6);
      return { w, last: s[s.length - 1] };
    });
  }

  // 旧 T01: 候補に無い owner（既存「4章 順6［旧 T01・T02］」と同じ 4 種）。
  for (const target of ['other-owner', 'Synth-Org', '', undefined]) {
    add(`T01 ${String(target)}`, async () => {
      const w = fx.world({ selection: 'selected' });
      const s = await walk(w, 5);
      const last = await resume(w, 'input', { values: { target } }, s[5].context, 6);
      return { w, last };
    });
  }

  // 旧 T02: 候補に無い repository（既存と同じ入力）。
  add('T02', async () => {
    const w = fx.world({ selection: 'selected' });
    const s = await walk(w, 5);
    const extra = { target: w.target, repository: 'Synth-Org/not-granted', repositories: ['Synth-Org/not-granted'] };
    const last = await resume(w, 'input', { values: extra }, s[5].context, 6);
    return { w, last };
  });

  // 旧 T03: 選んだ機能に要る権限が installation に無い（既存「4章 順5［旧 T03］」と同じ 2 種）。
  for (const permissions of [{ metadata: 'read' }, { administration: 'read', metadata: 'read' }]) {
    add(`T03 ${JSON.stringify(permissions)}`, async () => {
      const w = fx.world({ features: ['repo.create'], installation: { permissions } });
      const s = await walk(w, 6);
      return { w, last: s[s.length - 1] };
    });
  }

  // 旧 T05: 確認の後に installation が消える・権限が減る（既存と同じ入力。repository が減る流れは completed なので含めない）。
  add('T05 gone', async () => {
    const w = fx.world();
    const s = await walk(w, 6, { before: { 6: () => w.installations([]) } });
    return { w, last: s[6] };
  });
  add('T05 less', async () => {
    const w = fx.world({ features: ['repo.create'] });
    const s = await walk(w, 6, { before: { 6: () => w.installations([{ ...w.inst, permissions: { metadata: 'read' } }]) } });
    return { w, last: s[6] };
  });

  // 旧 T06: 確認の時点で user access token の期限が過ぎている（既存と同じ入力）。
  add('T06', async () => {
    const w = fx.world();
    const s = await walk(w, 6, { before: { 6: () => { w.deps.now = () => fx.NOW + fx.ACCESS_TTL * 1000; } } });
    return { w, last: s[6] };
  });

  // 旧 T07: suspended_at が値を持つ・候補の後に account の id が変わる（既存と同じ 2 種）。
  add('T07 suspended', async () => {
    const w = fx.world({ installation: { suspended_at: '2026-01-01T00:00:00Z' } });
    const s = await walk(w, 6);
    return { w, last: s[s.length - 1] };
  });
  add('T07 moved', async () => {
    const w = fx.world();
    const s = await walk(w, 6, { before: { 6: () => w.installations([{ ...w.inst, account: { ...w.account, id: 55 } }]) } });
    return { w, last: s[6] };
  });

  // bb-mihdhj の追加。旧 C05（既存「4章 順3・6章［旧 C05］」と同じ 3 種）と旧 J01〜J03（既存「4章 順4〜5・V-10」と同じ 3 種）の出力捕捉。
  for (const permissions of [{ metadata: 'read' }, { administration: 'read', metadata: 'read' }, undefined]) {
    add(`C05 ${JSON.stringify(permissions ?? null)}`, async () => {
      const w = fx.world({ features: ['repo.create'], routes: { [fx.KEY.conv]: { status: 201, data: fx.conversion({ permissions }) } } });
      const s = await walk(w, 6);
      return { w, last: s[s.length - 1] };
    });
  }
  for (const [mark, arrange] of [
    ['J01', (w) => w.installations([{ ...w.inst, id: 88 }])],
    ['J02', (w) => { w.installations([]); w.table[fx.KEY.repos] = undefined; }],
    ['J03', (w) => w.installations([{ ...w.inst, id: 99, account: { login: 'Someone-Else', id: 9, type: 'User' } }])],
  ]) {
    add(mark, async () => {
      const w = fx.world();
      arrange(w);
      const s = await walk(w, 6);
      return { w, last: s[s.length - 1] };
    });
  }

  assert.equal(flows.length, 48, `流れの件数: ${flows.length}`);
  for (const [label, run] of flows) {
    const got = await captureStd(run);
    const { w, last } = got.value;
    assert.equal(last.kind, 'failed', `${label}: 最後の step が failed でない`);
    const leaks = [fx.SECRET, fx.ACCESS, fx.REFRESH, fx.OCODE, fx.MCODE, fx.PEM, fx.HOOK];
    const tok = w.calls.find((k) => k.key === fx.KEY.token);
    if (tok) {
      const v = new URLSearchParams(tok.body).get('code_verifier');
      assert.equal(typeof v, 'string', `${label}: code_verifier が取れる`);
      leaks.push(v);
    }
    leaks.forEach((m, i) => {
      assert.equal(got.text.includes(m), false, `${label}: stdout・stderr に秘密（${i + 1} 番目）`);
    });
  }
});
