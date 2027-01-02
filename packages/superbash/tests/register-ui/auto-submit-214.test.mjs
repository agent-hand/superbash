// 一覧の「登録」1 回で、入力の要らない登録は認証フォームを開く所まで進む事の試験（Issue #214 T5/E5）。
// 設定メニュー（settings.js）と共通 App（register.js）を、合成 Host（helpers/synthetic-host.mjs）の sandbox iframe に載せる。
// 実 Host・実 provider・superbash 本体は使わない。URL・値は全て合成である。
// 実行: cd packages/superbash && node --test tests/register-ui/auto-submit-214.test.mjs（Chrome は SUPERBASH_TEST_CHROME）
import assert from 'node:assert/strict';
import test from 'node:test';

import { JUNCTION, openHost, screenHtml, sleep } from './helpers/synthetic-host.mjs';

const REG = 'reg-syn-214';
const AUTH_URL = 'https://idp.invalid/authorize?client=syn&state=SYN-STATE-214';
const URI_NOFIELD = 'ui://superbash/register?command=nofield';
const URI_FORM = 'ui://superbash/register?command=form';
const STEP_URI = 'ui://superbash/register?step=syn-214';
const TEXT = '（合成の結果の文）';
const BUTTON = (name) => `tr[data-command="${name}"] button`;

const res = (structuredContent, extra = {}) => ({ content: [{ type: 'text', text: TEXT }], structuredContent, ...extra });
const waiting = () => res({ registrationId: REG, status: 'waiting', action: { type: 'open', url: AUTH_URL } });
const inputRequired = () => res({ registrationId: REG, status: 'input_required', stepId: 'step-syn-214', uri: STEP_URI });
const failedCall = () => res({ reason: 'failed' }, { isError: true });

const settingsResult = {
  content: [{ type: 'text', text: '{}' }],
  structuredContent: { tools: [{ name: 'nofield', credentialStatus: 'unregistered' }, { name: 'form', credentialStatus: 'unregistered' }] },
};
const noFieldScreen = screenHtml({ title: 'nofield の登録', description: '入力なし', fields: [], submit: true });
const formScreen = screenHtml({ title: 'form の登録', fields: [{ name: 'account', label: 'アカウント', required: true }], submit: true });
const noFieldStep = screenHtml({ title: '追加の入力（欄なし）', fields: [], submit: true });

// C3（key 無し・openLinks 有）。標準の ui/open-link を使う経路
const scenario = (extra = {}) => (base) => ({
  capability: null,
  openLinks: true,
  toolResult: settingsResult,
  resources: { [URI_NOFIELD]: noFieldScreen, [URI_FORM]: formScreen, [STEP_URI]: noFieldStep },
  submit: [waiting()],
  status: [waiting()],
  ...(typeof extra === 'function' ? extra(base) : extra),
});
const open = (extra, opts) => openHost(scenario(extra), { settings: true, ...opts });
const listReady = (h) => h.waitFor(async () => (await h.evalInApp(`document.querySelectorAll('${BUTTON('nofield')}').length`)) === 1, '一覧の行');
const submits = (h) => h.calls('register_submit');
const settle = () => sleep(2500);

test('AS-01 入力の無い画面: 一覧の 1 click で register_submit がちょうど 1 回、5 秒以内。tool の前に他の tool は無い', { timeout: 60000 }, async (t) => {
  const h = await open();
  t.after(() => h.close());
  await listReady(h);
  const t0 = Date.now();
  assert.equal(await h.clickOn(BUTTON('nofield')), 'clicked');
  await h.waitFor(async () => (await submits(h)).length === 1, 'register_submit', 5000);
  assert.ok(Date.now() - t0 < 5000);
  await settle();
  assert.deepEqual(await submits(h), [{ uri: URI_NOFIELD, values: {} }]);
  const methods = (await h.state()).log.map((m) => (m?.method === 'tools/call' ? `tools/call ${m.params.name}` : m?.method)).filter((m) => m === 'resources/read' || m === 'ui/open-link' || m?.startsWith('tools/call'));
  // open-link までの並び。以後の register_status は従来どおりの poll（open-link の後）
  assert.deepEqual(methods.slice(0, 3), ['resources/read', 'tools/call register_submit', 'ui/open-link']);
  assert.ok(methods.slice(3).every((m) => m === 'tools/call register_status'));
});

test('AS-02 成功結果の action.url は、そのまま ui/open-link に渡り、間に他の tool・resource の読みは無い（C3）', { timeout: 60000 }, async (t) => {
  const h = await open();
  t.after(() => h.close());
  await listReady(h);
  await h.clickOn(BUTTON('nofield'));
  await h.waitFor(async () => (await h.state()).external.length === 1, 'ui/open-link');
  const st = await h.state();
  assert.deepEqual(st.external, [{ url: AUTH_URL }]);
  assert.deepEqual(st.displays, []);
  const seq = st.log.map((m) => m?.method).filter((m) => m === 'tools/call' || m === 'resources/read' || m === 'ui/open-link');
  assert.deepEqual(seq, ['resources/read', 'tools/call', 'ui/open-link']);
  await settle();
  assert.equal((await h.state()).external.length, 1, 'open-link は action につき 1 回');
});

test('AS-03 直接開いただけ（Host の tool result が画面の URI）では、送信 0 回。button は出て手で押せる', { timeout: 60000 }, async (t) => {
  const h = await openHost(scenario({ toolResult: { content: [{ type: 'text', text: URI_NOFIELD }], structuredContent: { uri: URI_NOFIELD } } }));
  t.after(() => h.close());
  await h.waitFor(async () => (await h.view()).buttons.some((b) => b.id === 'submit' && b.visible), '送信の button');
  await settle();
  assert.deepEqual(await submits(h), []);
  assert.equal(await h.click(), 'clicked');
  await h.waitFor(async () => (await submits(h)).length === 1, '手で押した送信');
});

test('AS-04 入力の項目が在る画面: 一覧の click でも送信 0 回。入力して手で押すと 1 回', { timeout: 60000 }, async (t) => {
  const h = await open();
  t.after(() => h.close());
  await listReady(h);
  await h.clickOn(BUTTON('form'));
  await h.waitFor(async () => (await h.view()).fields.some((f) => f.name === 'account' && f.visible), '入力欄');
  await settle();
  assert.deepEqual(await submits(h), []);
  await h.fill({ account: 'a1' });
  await h.click();
  await h.waitFor(async () => (await submits(h)).length === 1, '手で押した送信');
  assert.deepEqual(await submits(h), [{ uri: URI_FORM, values: { account: 'a1' } }]);
});

test('AS-05 追加入力の段階（欄なし・送信可の画面でも）は自動で送らない', { timeout: 60000 }, async (t) => {
  const h = await open({ submit: [inputRequired()] });
  t.after(() => h.close());
  await listReady(h);
  await h.clickOn(BUTTON('nofield'));
  await h.waitFor(async () => (await h.view()).text.includes('追加の入力（欄なし）'), '追加入力の画面');
  await settle();
  assert.equal((await submits(h)).length, 1);
  assert.equal((await h.view()).buttons.find((b) => b.id === 'submit').visible, true);
});

test('AS-06 連打・再描画・再読込で二重に送らない', { timeout: 60000 }, async (t) => {
  const h = await open();
  t.after(() => h.close());
  await listReady(h);
  await h.evalInApp(`(() => { const b = document.querySelector('${BUTTON('nofield')}'); b.click(); b.click(); b.click(); })()`);
  await h.waitFor(async () => (await submits(h)).length >= 1, 'register_submit');
  await h.contextChanged({ theme: 'dark' });
  await settle();
  assert.equal((await submits(h)).length, 1);
});

test('AS-07 失敗（isError）: 自動の再送は無く、error 表示と手で再試行する手段が残り、手で押せる', { timeout: 60000 }, async (t) => {
  const h = await open({ submit: [failedCall(), waiting()] });
  t.after(() => h.close());
  await listReady(h);
  await h.clickOn(BUTTON('nofield'));
  await h.waitFor(async () => (await h.view()).text.includes(TEXT) || (await h.view()).text.includes('登録できなかった'), 'error 表示');
  await settle();
  assert.equal((await submits(h)).length, 1);
  assert.equal((await h.state()).external.length, 0);
  assert.equal(await h.click(), 'clicked');
  await h.waitFor(async () => (await submits(h)).length === 2, '手で再試行');
  await h.waitFor(async () => (await h.state()).external.length === 1, 'ui/open-link');
});

test('AS-08 失敗（tool の呼出しの失敗）でも自動の再送は無く、手で再試行できる', { timeout: 60000 }, async (t) => {
  const h = await open({ submit: [null, waiting()] });
  t.after(() => h.close());
  await listReady(h);
  await h.clickOn(BUTTON('nofield'));
  await h.waitFor(async () => (await h.view()).text.includes('登録できなかった'), 'error 表示');
  await settle();
  assert.equal((await submits(h)).length, 1);
  assert.equal(await h.click(), 'clicked');
  await h.waitFor(async () => (await submits(h)).length === 2, '手で再試行');
});

test('AS-09 専用 WebView の Host（C1）でも同じ結果の URL を 1 回だけ渡す', { timeout: 60000 }, async (t) => {
  const h = await open({ capability: { available: true } });
  t.after(() => h.close());
  await listReady(h);
  await h.clickOn(BUTTON('nofield'));
  await h.waitFor(async () => (await h.state()).displays.length === 1, 'auth-webview/open');
  const st = await h.state();
  assert.equal(st.displays[0].url, AUTH_URL);
  assert.deepEqual(st.external, []);
  assert.equal(JUNCTION.displayMethod, 'auth-webview/open');
});

// ---- 修正 A: 標準の ui/open-link の応答が settle するまで register_status を始めない ----
const statusCalls = (h) => h.calls('register_status');
const opened = (h) => h.waitFor(async () => (await h.state()).external.length === 1, 'ui/open-link');
const cancelledRes = () => res({ registrationId: REG, status: 'cancelled' });
const DIRECT = { toolResult: { content: [{ type: 'text', text: URI_NOFIELD }], structuredContent: { uri: URI_NOFIELD } } };
const startDirect = async (t, extra) => {
  const h = await openHost(scenario({ ...DIRECT, ...extra }));
  t.after(() => h.close());
  await h.waitFor(async () => (await h.view()).buttons.some((b) => b.id === 'submit' && b.visible), '送信の button');
  assert.equal(await h.click(), 'clicked');
  await opened(h);
  return h;
};

test('AD-01 open-link の応答が 1.5 秒遅れる間、register_status は 0 回。応答の後に poll が始まる', { timeout: 60000 }, async (t) => {
  const h = await open({ externalDelayMs: 1500 });
  t.after(() => h.close());
  await listReady(h);
  await h.clickOn(BUTTON('nofield'));
  await opened(h);
  await sleep(1200);
  assert.equal((await statusCalls(h)).length, 0, '応答の前は poll しない');
  await h.waitFor(async () => (await statusCalls(h)).length >= 1, '応答の後の register_status', 5000);
  assert.equal((await submits(h)).length, 1);
  assert.equal((await h.state()).external.length, 1);
});

for (const [name, reply] of [['isError', 'isError'], ['reject', 'throw']]) {
  test(`AD-02 open-link が ${name}: 既存の失敗の表示が出て、応答の後に poll が始まり、register_submit は 1 回のまま、取消が出る`, { timeout: 60000 }, async (t) => {
    const h = await open({ externalReply: reply, externalDelayMs: 1600 });
    t.after(() => h.close());
    await listReady(h);
    await h.clickOn(BUTTON('nofield'));
    await opened(h);
    await sleep(1300);
    assert.equal((await statusCalls(h)).length, 0);
    await h.waitFor(async () => (await h.view()).text.includes('認可画面を開けない'), '失敗の表示');
    await h.waitFor(async () => (await statusCalls(h)).length >= 1, '応答の後の register_status', 5000);
    const view = await h.view();
    assert.equal(view.buttons.find((b) => b.id === 'cancel').visible, true);
    await settle();
    assert.equal((await submits(h)).length, 1);
    assert.equal((await h.state()).external.length, 1, '求め直しはしない');
  });
}

test('AD-03 応答の前の取消: 遅れて settle しても poll 0 回・表示の更新なし', { timeout: 60000 }, async (t) => {
  const h = await startDirect(t, { externalDelayMs: 1500, externalReply: 'isError', cancel: cancelledRes() });
  assert.equal(await h.clickOn('#cancel'), 'clicked');
  await h.waitFor(async () => (await h.view()).text.includes('登録を取り消した'), '取消の表示');
  await sleep(3000);
  assert.equal((await statusCalls(h)).length, 0);
  const text = (await h.view()).text;
  assert.ok(text.includes('登録を取り消した'));
  assert.ok(!text.includes('認可画面を開けない'), '古い結果の失敗表示は出さない');
});

test('AD-04 応答の前の teardown: 遅れて settle しても poll 0 回', { timeout: 60000 }, async (t) => {
  const h = await startDirect(t, { externalDelayMs: 1500 });
  await h.teardown();
  await sleep(3500);
  assert.equal((await statusCalls(h)).length, 0);
});

test('AD-05 応答の前に別の command へ切替: 遅れて settle しても古い登録の poll 0 回・表示の更新なし', { timeout: 60000 }, async (t) => {
  const h = await startDirect(t, { externalDelayMs: 1500, externalReply: 'isError' });
  await h.sendToolResult({ content: [{ type: 'text', text: URI_FORM }], structuredContent: { uri: URI_FORM } });
  await h.waitFor(async () => (await h.view()).fields.some((f) => f.name === 'account' && f.visible), '別の command の画面');
  await sleep(3500);
  assert.equal((await statusCalls(h)).length, 0);
  assert.ok(!(await h.view()).text.includes('認可画面を開けない'));
});

test('AD-06 応答が来ないままでも、取消が効く。取消が失敗しても再度押せる', { timeout: 60000 }, async (t) => {
  const h = await startDirect(t, { externalReply: 'never', cancel: null });
  assert.equal(await h.clickOn('#cancel'), 'clicked');
  await h.waitFor(async () => (await h.view()).text.includes('取り消せなかった'), '取消の失敗表示');
  assert.equal(await h.clickOn('#cancel'), 'clicked', 'やり直せる');
  await h.waitFor(async () => (await h.state()).counts.cancel === 2, '2 回目の取消');
  assert.equal((await statusCalls(h)).length, 0);
});

test('AD-07 応答が来ないまま取消が成功すれば終りの表示になり、poll は 0 回', { timeout: 60000 }, async (t) => {
  const h = await startDirect(t, { externalReply: 'never', cancel: cancelledRes() });
  await h.clickOn('#cancel');
  await h.waitFor(async () => (await h.view()).text.includes('登録を取り消した'), '取消の表示');
  await sleep(2500);
  assert.equal((await statusCalls(h)).length, 0);
});

test('AD-08 専用 WebView（C1）の流れでは poll の時期は変わらない（open の応答を待たず約 1 秒後）', { timeout: 60000 }, async (t) => {
  const h = await open({ capability: { available: true }, displayDelayMs: 2500 });
  t.after(() => h.close());
  await listReady(h);
  await h.clickOn(BUTTON('nofield'));
  await h.waitFor(async () => (await h.state()).log.some((m) => m?.method === JUNCTION.displayMethod), 'auth-webview/open の要求');
  await h.waitFor(async () => (await statusCalls(h)).length >= 1, 'register_status', 2000);
  assert.equal((await h.state()).webview.open, false, 'open の応答の前に poll が始まる');
});

test('AD-09 waiting を続けて受けても（URL は 1 度だけ渡す）poll が止まらない', { timeout: 60000 }, async (t) => {
  const h = await open({ externalDelayMs: 300 });
  t.after(() => h.close());
  await listReady(h);
  await h.clickOn(BUTTON('nofield'));
  await h.waitFor(async () => (await statusCalls(h)).length >= 3, '繰り返しの register_status', 8000);
  assert.equal((await h.state()).external.length, 1);
});

// ---- 修正 B: 自動送信の条件を 1 つずつ外すと落ちる試験 ----
const looseScreen = (fields) => screenHtml({ title: 'loose の登録', fields, submit: true });
const bareScreen = screenHtml({ title: 'bare の登録', fields: [], submit: false });
const URI_LOOSE = 'ui://superbash/register?command=loose';
const URI_SELECT = 'ui://superbash/register?command=sel';
const URI_BARE = 'ui://superbash/register?command=bare';
const condScenario = {
  toolResult: { content: [{ type: 'text', text: '{}' }], structuredContent: { tools: [{ name: 'loose', credentialStatus: 'unregistered' }, { name: 'sel', credentialStatus: 'unregistered' }, { name: 'bare', credentialStatus: 'unregistered' }] } },
  resources: {
    [URI_LOOSE]: looseScreen([{ name: 'memo', label: 'メモ' }]),
    [URI_SELECT]: looseScreen([{ name: 'pick', label: '選択', type: 'select', options: [{ value: 'a', label: 'A' }, { value: 'b', label: 'B' }] }]),
    [URI_BARE]: bareScreen,
  },
};

for (const name of ['loose', 'sel']) {
  test(`AS-10 required の無い欄だけの画面（${name}）: 一覧の click でも送信 0 回`, { timeout: 60000 }, async (t) => {
    const h = await open(condScenario);
    t.after(() => h.close());
    await h.waitFor(async () => (await h.evalInApp(`document.querySelectorAll('${BUTTON(name)}').length`)) === 1, '一覧の行');
    assert.equal(await h.clickOn(BUTTON(name)), 'clicked');
    await h.waitFor(async () => (await h.view()).buttons.some((b) => b.id === 'submit' && b.visible), '送信の button');
    await settle();
    assert.deepEqual(await submits(h), []);
  });
}

test('AS-11 欄が 0 個でも data-submit の無い画面: 一覧の click でも送信 0 回', { timeout: 60000 }, async (t) => {
  const h = await open(condScenario);
  t.after(() => h.close());
  await h.waitFor(async () => (await h.evalInApp(`document.querySelectorAll('${BUTTON('bare')}').length`)) === 1, '一覧の行');
  assert.equal(await h.clickOn(BUTTON('bare')), 'clicked');
  await h.waitFor(async () => (await h.view()).text.includes('bare の登録'), '画面');
  await settle();
  assert.deepEqual(await submits(h), []);
});

test('AS-12 自動送信の応答待ちの間の再押下・再描画で 2 回目を送らない', { timeout: 60000 }, async (t) => {
  // register_submit の応答を遅らせる手段が無いので、応答待ちの間に submitCurrent を直接呼ぶ（button の無効化では守られない経路）
  const h = await open({ submitDelayMs: 1500 });
  t.after(() => h.close());
  await listReady(h);
  await h.clickOn(BUTTON('nofield'));
  await h.waitFor(async () => (await h.state()).counts.submit === 1, '最初の送信');
  await h.evalInApp(`(() => { const b = document.getElementById('submit'); b.disabled = false; b.click(); b.click(); })()`);
  await h.contextChanged({ theme: 'dark' });
  await settle();
  assert.equal((await submits(h)).length, 1);
});

test('AD-10 自動送信の後に open-link が拒否されても、error と取消が出て register_submit は 1 回のまま', { timeout: 60000 }, async (t) => {
  const h = await open({ externalReply: 'isError' });
  t.after(() => h.close());
  await listReady(h);
  await h.clickOn(BUTTON('nofield'));
  await h.waitFor(async () => (await h.view()).text.includes('認可画面を開けない'), 'error 表示');
  assert.equal((await h.view()).buttons.find((b) => b.id === 'cancel').visible, true);
  await settle();
  assert.equal((await submits(h)).length, 1);
});
