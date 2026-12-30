// 共通登録画面（共通 App）の独立試験（Issue #98。#80 の項目 4/11。製品の実装 #48 とは別の担当）。
// 固定した仕様:
//   #89 docs/specs/credential-interface.md 第 12 版（41a857d）5.2・8.3（T-09〜T-12、T-43〜T-46、T-50、T-52〜T-54）・10 章（P-13、P-28〜P-31）
//   #88 docs/specs/oauth-authorization-flow.md 第 8 版（e4ca93e）P-HK-9〜11、P-HK-23・24、P-HK-30・31、P-HK-33〜36、P-HK-39
// 対応表と実行の手順は同じ dir の README.md。
// 共通 App の実物を headless Chrome の sandbox iframe に載せ、親ページを合成 Host にする（helpers/synthetic-host.mjs）。
// 実 Host・実 WebView・superbash 本体・provider は使わない。値は全て合成である。
import assert from 'node:assert/strict';
import test from 'node:test';

import { JUNCTION, openHost, screenHtml, sleep } from './helpers/synthetic-host.mjs';

const URI0 = 'ui://superbash/register?command=probe-cb';
const REG = 'reg-syn-5b1e0c';
const URL1 = 'https://idp.invalid/authorize?client=syn&state=SYN-STATE-A-71c4';
const URL2 = 'https://idp.invalid/authorize?client=syn&state=SYN-STATE-B-0d9a';
const STEP1 = 'step-syn-1-a3f0';
const STEP1_URI = 'ui://superbash/register?step=syn-1-a3f0';
const STEP_PW = 'step-syn-pw-77d2';
const STEP_PW_URI = 'ui://superbash/register?step=syn-pw-77d2';
const ACCOUNT = 'synthetic-account-7f3a';
// 合成の password。他に現れない目印の文字にする（#88 T-47、#89 T-53）。
const PW1 = 'SYN-PW-MARK-4e81c6';
const PW2 = 'SYN-PW-MARK-b20f95';
// 道具の結果の text は、全ての状態で同じにする。表示の切替が text で無く status に拠る事を見るため
// （#88 P-HK-31: 画面は register_status の結果の status で完了を知る）。
const TEXT = '（合成の結果の文）';

const res = (structuredContent, extra = {}) => ({ content: [{ type: 'text', text: TEXT }], structuredContent, ...extra });
const waiting = (url) => res({ registrationId: REG, status: 'waiting', action: { type: 'open', url } });
const inputRequired = (stepId, uri) => res({ registrationId: REG, status: 'input_required', stepId, uri });
const ended = (status, more = {}) => res({ registrationId: REG, status, ...more });
const invalidInput = () => res({ reason: 'invalid_input' }, { isError: true });

const toolResult = { content: [{ type: 'text', text: URI0 }], structuredContent: { uri: URI0 } };
const initialScreen = (more = {}) => screenHtml({
  title: 'probe-cb の登録',
  description: '合成の説明',
  fields: [{ name: 'account', label: 'アカウント', required: true }],
  ...more,
});
const permScreen = () => screenHtml({
  title: '権限の選択',
  description: '合成の追加の入力',
  fields: [
    { name: 'perm', label: '権限 <script>parent.postMessage({evil:3},"*")</script>', type: 'select', required: true, options: [{ value: 'p1', label: '読取 <b>P1</b>' }, { value: 'p2', label: '書込' }] },
    { name: 'scopes', label: '範囲', type: 'multiselect', options: [{ value: 's1', label: 'S1' }, { value: 's2', label: 'S2' }, { value: 's3', label: 'S3' }] },
  ],
});
const pwScreen = () => screenHtml({
  title: '再認証',
  description: '合成の再認証',
  fields: [{ name: 'pw', label: 'パスワード', type: 'password', required: true, hint: '合成の値を入れる' }],
});

const visible = (view) => view.fields.filter((f) => f.visible);
const names = (view) => visible(view).map((f) => f.name);
const submitVisible = (view) => view.buttons.some((b) => b.visible && `#${b.id}` === JUNCTION.submitSelector);

async function open(t, makeScenario) {
  const h = await openHost(makeScenario);
  t.after(() => h.close());
  return h;
}

/** 初期画面が出るのを待ち、初期の入力を送る。送る前の表示の文字を返す。 */
async function begin(h) {
  await h.waitFor(async () => names(await h.view()).includes('account'), '初期画面の欄 account の表示');
  const before = (await h.view()).text;
  assert.deepEqual(await h.fill({ account: ACCOUNT }), []);
  assert.equal(await h.click(), 'clicked');
  await h.waitFor(async () => (await h.calls('register_submit')).length >= 1, '開始の register_submit');
  return before;
}

/** 別の窓・既定の browser・埋込み・link での代りが無い事（#88 P-HK-30、#89 5.2 の 5、#98 E3）。 */
async function assertNoFallback(h, what) {
  const view = await h.view();
  const st = await h.state();
  assert.deepEqual(await h.pageTargets(), [`${h.base}/host.html`], `${what}: page は合成 Host の 1 つだけ（別の窓を開いていない）`);
  assert.equal(st.href, `${h.base}/host.html`, `${what}: 合成 Host のページが別の URL へ移っていない`);
  assert.equal(view.embeds, 0, `${what}: 共通 App の文書に iframe などの埋込みが無い`);
  assert.deepEqual(view.links, [], `${what}: 共通 App の文書に link・form の送り先が無い`);
  assert.deepEqual(h.unexpected, [], `${what}: 合成 Host の HTTP に余分な要求が無い`);
  assert.deepEqual(st.external, [], `${what}: 外の browser を開く一般の要求（${JUNCTION.externalOpenMethod}）を Host へ送っていない`);
}

// 状態ごとの表示の文字（UI-07 で互いに違う事を見る）
const shown = {};

test('UI-01 初期画面: 本体の HTML から title・説明・欄だけを共通 App の文書へ作り直す', { timeout: 60000 }, async (t) => {
  const h = await open(t, (base) => ({
    toolResult,
    resources: {
      [URI0]: screenHtml({
        title: 'probe-cb の登録',
        description: '説明 <b>太字</b> の文字',
        fields: [
          { name: 'account', label: 'アカウント <i>x</i>', required: true, hint: 'ヒント <u>y</u>' },
          { name: 'memo', label: 'メモ' },
        ],
        inject: `<script>parent.postMessage({evil:1},"*")</script><img src="${base}/leak.png" onerror="parent.postMessage({evil:2},'*')"><iframe src="${base}/frame.html"></iframe><a href="${base}/link">link</a>\n`,
      }),
    },
  }));
  await h.waitFor(async () => names(await h.view()).includes('account'), '初期画面の欄の表示');
  await sleep(300);
  const view = await h.view();
  assert.deepEqual(await h.reads(), [{ uri: URI0 }], 'resources/read は 1 回で、URI は register_tool の結果のまま');
  assert.deepEqual(visible(view).map((f) => [f.name, f.type, f.required]), [['account', 'text', true], ['memo', 'text', false]]);
  for (const s of ['probe-cb の登録', '説明 <b>太字</b> の文字', 'アカウント <i>x</i>', 'ヒント <u>y</u>', 'メモ']) {
    assert.ok(view.text.includes(s), `定義の文字は文字として出る: ${s}`);
  }
  assert.equal(view.scripts, 1, '共通 App の文書の script は自分の module の 1 つだけ');
  assert.equal(view.embeds, 0, '埋込みは作り直されない');
  assert.deepEqual(view.links, [], 'link は作り直されない');
  assert.deepEqual(await h.stray(), [], '画面の HTML の中の script・onerror は動かない');
  assert.deepEqual(h.unexpected, [], '画面の HTML の中の外の resource は読まれない');
  assert.ok(submitVisible(view), '送信できる画面（data-submit）では送信の button が出る');
  assert.equal((await h.calls('register_submit')).length, 0);
});

test('UI-02 初期画面: 送信を宣言しない画面では送信の button を出さない', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({ toolResult, resources: { [URI0]: initialScreen({ submit: false }) } }));
  await h.waitFor(async () => names(await h.view()).includes('account'), '初期画面の欄の表示');
  const view = await h.view();
  assert.equal(submitVisible(view), false);
  assert.equal(await h.click(), 'hidden');
  await sleep(300);
  assert.equal((await h.calls('register_submit')).length, 0);
});

test('UI-03 開始: register_submit({uri, values}) だけを送り、必須の欄が空なら送らない', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({ toolResult, resources: { [URI0]: initialScreen() }, submit: [waiting(URL1)], status: [waiting(URL1)] }));
  await h.waitFor(async () => names(await h.view()).includes('account'), '初期画面の欄の表示');
  assert.equal(await h.click(), 'clicked');
  await sleep(400);
  assert.equal((await h.calls('register_submit')).length, 0, '必須の欄が空の時は送らない');
  await begin(h);
  assert.deepEqual(await h.calls('register_submit'), [{ uri: URI0, values: { account: ACCOUNT } }]);
});

test('UI-04 認可待ち: 表示の要求は action につき 1 つで、register_status({registrationId}) で状態を取る（#89 T-09）', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({ toolResult, resources: { [URI0]: initialScreen() }, submit: [waiting(URL1)], status: [waiting(URL1)] }));
  const before = await begin(h);
  await h.waitFor(async () => (await h.state()).displays.length >= 1, 'Host への表示の要求');
  await h.waitFor(async () => (await h.calls('register_status')).length >= 1, 'register_status の呼出し');
  await sleep(1500);
  const st = await h.state();
  assert.deepEqual(st.displays, [{ url: URL1 }], '表示の要求は 1 つで、URL は action.url のまま（同じ action を繰り返し受けても足さない）');
  assert.deepEqual(st.webview.events, [{ type: 'open', url: URL1 }]);
  for (const args of await h.calls('register_status')) assert.deepEqual(args, { registrationId: REG });
  assert.equal((await h.calls('register_submit')).length, 1, '開始の register_submit は 1 回');
  const view = await h.view();
  assert.notEqual(view.text, before, '認可待ちの表示に替わる');
  assert.equal(visible(view).filter((f) => f.type === 'password').length, 0, 'Token・password を入れる欄が無い');
  await assertNoFallback(h, '認可待ち');
  shown.waiting = view.text;
});

test('UI-05 完了: status が completed になると、利用者の操作無しで完了の表示へ進む（#89 T-10・T-12・T-52）', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({ toolResult, resources: { [URI0]: initialScreen() }, submit: [waiting(URL1)], status: [waiting(URL1), ended('completed')] }));
  await begin(h);
  await h.waitFor(async () => (await h.state()).displays.length >= 1, 'Host への表示の要求');
  const n = (await h.calls('register_status')).length;
  await h.waitFor(async () => (await h.calls('register_status')).length >= n + 2, '待ちの間の register_status の繰返し', 15000);
  const waitingText = (await h.view()).text;
  await h.setStage(1);
  await h.waitFor(async () => (await h.view()).text !== waitingText, '完了の表示への切替（操作無し）', 15000);
  const st = await h.state();
  assert.deepEqual(st.displays, [{ url: URL1 }]);
  assert.deepEqual(st.webview.events, [{ type: 'open', url: URL1 }, { type: 'close', status: 'completed' }], '結果の status だけで、認可の画面を閉じてよい時が決まる');
  const view = await h.view();
  assert.deepEqual(names(view), [], '完了の表示に入力の欄が無い');
  assert.equal(submitVisible(view), false, '完了の表示に送信の button が無い');
  await assertNoFallback(h, '完了');
  shown.completed = view.text;
});

test('UI-06 失敗: status が failed になると、失敗の表示へ進み、入力の欄を出さない（#89 T-11）', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({ toolResult, resources: { [URI0]: initialScreen() }, submit: [waiting(URL1)], status: [waiting(URL1), ended('failed', { reason: 'denied' })] }));
  await begin(h);
  await h.waitFor(async () => (await h.state()).displays.length >= 1, 'Host への表示の要求');
  await h.waitFor(async () => (await h.calls('register_status')).length >= 1, 'register_status の呼出し');
  const waitingText = (await h.view()).text;
  await h.setStage(1);
  await h.waitFor(async () => (await h.view()).text !== waitingText, '失敗の表示への切替（操作無し）', 15000);
  const st = await h.state();
  assert.deepEqual(st.webview.events, [{ type: 'open', url: URL1 }, { type: 'close', status: 'failed' }]);
  const view = await h.view();
  assert.deepEqual(names(view), [], '失敗の表示に入力の欄（Token を入れる欄を含む）が無い');
  assert.equal(submitVisible(view), false);
  await assertNoFallback(h, '失敗');
  shown.failed = view.text;
});

test('UI-07 判別: 認可待ち・完了・失敗の表示は互いに違う（結果の text は同じ。#98 E3）', { timeout: 60000 }, () => {
  for (const k of ['waiting', 'completed', 'failed']) assert.equal(typeof shown[k], 'string', `${k} の表示を UI-04〜UI-06 で得ていない`);
  assert.notEqual(shown.completed, shown.failed, '完了と失敗');
  assert.notEqual(shown.completed, shown.waiting, '完了と認可待ち');
  assert.notEqual(shown.failed, shown.waiting, '失敗と認可待ち');
});

test('UI-08 取消・期限: status が cancelled・expired になると、終りの表示へ進む（#88 P-HK-39）', { timeout: 90000 }, async (t) => {
  for (const status of ['cancelled', 'expired']) {
    const h = await open(t, () => ({ toolResult, resources: { [URI0]: initialScreen() }, submit: [waiting(URL1)], status: [waiting(URL1), ended(status)] }));
    await begin(h);
    await h.waitFor(async () => (await h.state()).displays.length >= 1, `${status}: Host への表示の要求`);
    await h.waitFor(async () => (await h.calls('register_status')).length >= 1, `${status}: register_status の呼出し`);
    const waitingText = (await h.view()).text;
    await h.setStage(1);
    await h.waitFor(async () => (await h.view()).text !== waitingText, `${status}: 終りの表示への切替（操作無し）`, 15000);
    assert.deepEqual((await h.state()).webview.events, [{ type: 'open', url: URL1 }, { type: 'close', status }]);
    assert.deepEqual(names(await h.view()), [], `${status}: 入力の欄が無い`);
    await h.close();
  }
});

test('UI-09 追加の入力: input_required の uri の画面を同じ共通 App に出し、register_submit({registrationId, stepId, values}) で返す（#89 T-43・T-44・T-50、#88 P-HK-23・24）', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({
    toolResult,
    resources: { [URI0]: initialScreen(), [STEP1_URI]: permScreen() },
    submit: [inputRequired(STEP1, STEP1_URI), waiting(URL1)],
    status: [waiting(URL1)],
  }));
  await begin(h);
  await h.waitFor(async () => names(await h.view()).includes('perm'), '追加の入力の画面の欄 perm の表示');
  let view = await h.view();
  assert.deepEqual((await h.reads()).map((r) => r.uri), [URI0, STEP1_URI], '画面は結果の uri をそのまま 1 回読む');
  assert.deepEqual(names(view).sort(), ['perm', 'scopes'], '初期の欄は残らず、画面定義の欄だけが出る');
  for (const s of ['権限の選択', '権限 <script>parent.postMessage({evil:3},"*")</script>', '読取 <b>P1</b>']) {
    assert.ok(view.text.includes(s), `定義の文字は文字として出る: ${s}`);
  }
  assert.equal(view.scripts, 1);
  assert.deepEqual(await h.stray(), [], '定義の中の script の文字は動かない');
  assert.equal((await h.state()).displays.length, 0, 'action の無い結果では表示を求めない');
  assert.deepEqual(await h.fill({ perm: 'p1', scopes: ['s1', 's3'] }), []);
  assert.equal(await h.click(), 'clicked');
  await h.waitFor(async () => (await h.calls('register_submit')).length >= 2, '追加の入力の register_submit');
  assert.deepEqual((await h.calls('register_submit'))[1], { registrationId: REG, stepId: STEP1, values: { perm: 'p1', scopes: ['s1', 's3'] } }, 'uri を付けず、登録 ID・stepId・値だけを送る');
  await h.waitFor(async () => (await h.state()).displays.length >= 1, '入力の後の表示の要求');
  await sleep(800);
  assert.deepEqual((await h.state()).displays, [{ url: URL1 }]);
  assert.equal((await h.calls('register_submit')).length, 2);
  view = await h.view();
  assert.deepEqual(names(view), [], '認可待ちでは追加の入力の欄を残さない');
  await assertNoFallback(h, '追加の入力の後');
});

test('UI-10 password: 再認証の欄の値は register_submit の values にだけ入り、送った後は画面に残らない（#89 T-53・T-54、#88 P-HK-33〜36・T-47）', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({
    toolResult,
    resources: { [URI0]: initialScreen(), [STEP_PW_URI]: pwScreen() },
    submit: [inputRequired(STEP_PW, STEP_PW_URI), invalidInput(), ended('completed')],
    status: [ended('completed')],
  }));
  await begin(h);
  await h.waitFor(async () => names(await h.view()).includes('pw'), '再認証の画面の欄 pw の表示');
  let view = await h.view();
  assert.deepEqual(visible(view).map((f) => [f.name, f.type, f.required]), [['pw', 'password', true]], 'password の型の欄として出る');
  assert.deepEqual(await h.fill({ pw: PW1 }), []);
  assert.equal(await h.click(), 'clicked');
  await h.waitFor(async () => (await h.calls('register_submit')).length >= 2, '再認証の register_submit');
  assert.deepEqual((await h.calls('register_submit'))[1], { registrationId: REG, stepId: STEP_PW, values: { pw: PW1 } });
  // 1 回目は invalid_input。同じ step で入れ直せ、password の欄の値は消える。
  await h.waitFor(async () => { const f = visible(await h.view()).find((x) => x.name === 'pw'); return f && f.value === '' && !f.disabled; }, 'invalid_input の後、同じ step の欄が空で残る');
  await sleep(300);
  const holding = (st, mark) => st.log.filter((m) => JSON.stringify(m).includes(mark));
  let st = await h.state();
  assert.equal(holding(st, PW1).length, 1, 'Host へ渡る message で password を持つのは register_submit の 1 つだけ');
  assert.equal(await h.appContains(PW1), false, '共通 App の表示・欄・文書に password が残らない');
  assert.equal(h.consoleLog.filter((l) => l.includes(PW1)).length, 0, 'console に password が出ない');
  assert.deepEqual(await h.fill({ pw: PW2 }), []);
  assert.equal(await h.click(), 'clicked');
  await h.waitFor(async () => (await h.calls('register_submit')).length >= 3, '入れ直しの register_submit');
  assert.deepEqual((await h.calls('register_submit'))[2], { registrationId: REG, stepId: STEP_PW, values: { pw: PW2 } }, '同じ stepId で送り直す');
  await h.waitFor(async () => names(await h.view()).length === 0, '完了の後、入力の欄が無い');
  await sleep(300);
  st = await h.state();
  for (const mark of [PW1, PW2]) {
    assert.equal(holding(st, mark).length, 1, `Host へ渡る message で ${mark} を持つのは register_submit の 1 つだけ`);
    assert.equal(await h.appContains(mark), false, `共通 App に ${mark} が残らない`);
    assert.equal(h.consoleLog.filter((l) => l.includes(mark)).length, 0);
  }
  assert.equal(st.displays.length, 0);
  await assertNoFallback(h, '再認証');
});

test('UI-11 待ちの後の追加の入力: register_status が input_required を返すと、操作無しで追加の入力の画面へ進む（#89 T-52、#88 T-46）', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({
    toolResult,
    resources: { [URI0]: initialScreen(), [STEP1_URI]: permScreen() },
    submit: [waiting(URL1), waiting(URL2)],
    status: [waiting(URL1), inputRequired(STEP1, STEP1_URI), waiting(URL2)],
  }));
  await begin(h);
  await h.waitFor(async () => (await h.state()).displays.length >= 1, 'Host への表示の要求');
  await h.waitFor(async () => (await h.calls('register_status')).length >= 1, 'register_status の呼出し');
  await h.setStage(1);
  await h.waitFor(async () => names(await h.view()).includes('perm'), '追加の入力の画面への切替（操作無し）', 15000);
  assert.deepEqual((await h.state()).webview.events, [{ type: 'open', url: URL1 }, { type: 'close', status: 'input_required' }]);
  assert.deepEqual((await h.reads()).map((r) => r.uri), [URI0, STEP1_URI]);
  await h.setStage(2);
  assert.deepEqual(await h.fill({ perm: 'p2', scopes: [] }), []);
  assert.equal(await h.click(), 'clicked');
  await h.waitFor(async () => (await h.calls('register_submit')).length >= 2, '追加の入力の register_submit');
  assert.deepEqual((await h.calls('register_submit'))[1], { registrationId: REG, stepId: STEP1, values: { perm: 'p2', scopes: [] } });
  await h.waitFor(async () => (await h.state()).displays.length >= 2, '新しい action の表示の要求');
  await sleep(1200);
  const st = await h.state();
  assert.deepEqual(st.displays, [{ url: URL1 }, { url: URL2 }]);
  assert.deepEqual(st.webview.events.slice(2), [{ type: 'open', url: URL2 }]);
  await assertNoFallback(h, '待ちの後の追加の入力');
});

test('UI-12 action の切替: 待ちの間に action の URL が替わると、新しい URL の表示を 1 回だけ求める（#89 T-52、#88 P-HK-31）', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({ toolResult, resources: { [URI0]: initialScreen() }, submit: [waiting(URL1)], status: [waiting(URL1), waiting(URL2)] }));
  await begin(h);
  await h.waitFor(async () => (await h.state()).displays.length >= 1, 'Host への表示の要求');
  await h.waitFor(async () => (await h.calls('register_status')).length >= 1, 'register_status の呼出し');
  await h.setStage(1);
  await h.waitFor(async () => (await h.state()).displays.length >= 2, '新しい action の表示の要求', 15000);
  const n = (await h.calls('register_status')).length;
  await h.waitFor(async () => (await h.calls('register_status')).length >= n + 2, '切替の後の register_status の繰返し', 15000);
  const st = await h.state();
  assert.deepEqual(st.displays, [{ url: URL1 }, { url: URL2 }]);
  assert.deepEqual(st.webview.events, [{ type: 'open', url: URL1 }, { type: 'switch', url: URL2 }]);
  await assertNoFallback(h, 'action の切替');
});

test('UI-13 代替の禁止: Host が表示の要求を断っても、別の窓・link・埋込み・Token の欄で代りにしない（#88 P-HK-30、#98 E3）', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({ toolResult, resources: { [URI0]: initialScreen() }, submit: [waiting(URL1)], status: [waiting(URL1)], displayReply: 'error' }));
  await begin(h);
  await h.waitFor(async () => (await h.state()).displays.length >= 1, 'Host への表示の要求');
  await sleep(2000);
  const st = await h.state();
  assert.deepEqual(st.webview.events, [], '合成 Host は開いていない');
  const view = await h.view();
  assert.equal(visible(view).filter((f) => f.type === 'password').length, 0, 'Token・password を入れる欄を出さない');
  assert.equal(view.text.includes(URL1), false, '認可の URL を利用者に写させる表示をしない');
  await assertNoFallback(h, '表示の要求を断られた後');
});

test('UI-14 能力の無い Host: 専用の認可 WebView の能力を示さない Host でも、外の browser を開く一般の要求（ui/open-link）・別の窓・link・埋込み・Token の欄で代りにしない（#88 P-HK-30、#98 E3）', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({ toolResult, resources: { [URI0]: initialScreen() }, submit: [waiting(URL1)], status: [waiting(URL1)], authWebview: false }));
  await begin(h);
  await sleep(2500);
  const st = await h.state();
  assert.deepEqual(st.webview.events, [], '合成 Host は開いていない');
  const view = await h.view();
  assert.equal(visible(view).filter((f) => f.type === 'password').length, 0, 'Token・password を入れる欄を出さない');
  assert.equal(view.text.includes(URL1), false, '認可の URL を利用者に写させる表示をしない');
  await assertNoFallback(h, '能力の無い Host で認可待ちになった後');
});
