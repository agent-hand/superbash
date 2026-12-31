// 共通登録画面（共通 App）の独立試験（Issue #98。#80 の項目 4/11。製品の実装 #48 とは別の担当）。
// 固定した仕様:
//   #89 docs/specs/credential-interface.md 第 12 版（41a857d）5.2・8.3（T-09〜T-12、T-43〜T-46、T-50、T-52〜T-54）・10 章（P-13、P-28〜P-31）
//   #88 docs/specs/oauth-authorization-flow.md 第 8 版（e4ca93e）P-HK-9〜11、P-HK-23・24、P-HK-30・31、P-HK-33〜36、P-HK-39
// Issue #207 で、認可の画面の表示の I/F（P-30）の期待を、固定 ADR 0005（#206、8ff8a1e8。docs/adr/0005-auth-webview-host-contract.md）の
// C1〜C3・F1〜F13 に合わせた（UI-04〜06・08・09・11・12・14 の該当の assert）。UI-15〜UI-22 はその契約の追加の検査である。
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
async function assertNoFallback(h, what, external = []) {
  const view = await h.view();
  const st = await h.state();
  assert.deepEqual(await h.pageTargets(), [`${h.base}/host.html`], `${what}: page は合成 Host の 1 つだけ（別の窓を開いていない）`);
  assert.equal(st.href, `${h.base}/host.html`, `${what}: 合成 Host のページが別の URL へ移っていない`);
  assert.equal(view.embeds, 0, `${what}: 共通 App の文書に iframe などの埋込みが無い`);
  assert.deepEqual(view.links, [], `${what}: 共通 App の文書に link・form の送り先が無い`);
  assert.deepEqual(h.unexpected, [], `${what}: 合成 Host の HTTP に余分な要求が無い`);
  assert.deepEqual(st.external, external, `${what}: 標準の ${JUNCTION.externalOpenMethod} は期待した分だけ（C1・C2 では 0 件。C3 で openLinks がある時だけ action につき 1 件、params は url だけ）`);
}

// 状態ごとの表示の文字（UI-07 で互いに違う事を見る）
const shown = {};

// --- ADR 0005 の契約の検査の補助（Issue #207） ---
const STATE_A = 'SYN-STATE-A-71c4';
const STATE_B = 'SYN-STATE-B-0d9a';
const scen = (more = {}) => ({ toolResult, resources: { [URI0]: initialScreen() }, submit: [waiting(URL1)], status: [waiting(URL1)], ...more });
const holdingMark = (st, mark) => st.log.filter((m) => JSON.stringify(m).includes(mark));
const needShown = (k, from) => assert.equal(typeof shown[k], 'string', `${k} の表示を ${from} で得ていない`);

/** 専用の open の params が { id, url } だけで、url が期待の順である事を見て、id の列を返す（ADR 0005 5 章）。 */
function openIds(st, urls, what = '専用の open') {
  assert.deepEqual(st.displays.map((d) => d.url), urls, `${what}: 要求は action につき 1 つで、url は action.url のまま`);
  for (const d of st.displays) {
    assert.deepEqual(Object.keys(d).sort(), ['id', 'url'], `${what}: params は id と url だけ`);
    assert.equal(typeof d.id, 'string', `${what}: id は文字列`);
    assert.ok(d.id.length >= 1 && d.id.length <= 64, `${what}: id は短い文字列（1〜64 文字と仮に置いた）`);
    for (const s of [REG, ACCOUNT, STATE_A, STATE_B, 'idp.invalid']) assert.equal(d.id.includes(s), false, `${what}: id に登録 ID・入力の値・URL の一部を入れない（${s}）`);
  }
  const ids = st.displays.map((d) => d.id);
  assert.equal(new Set(ids).size, ids.length, `${what}: id は open ごとに新しい`);
  return ids;
}

/** register_status が、今からさらに k 回呼ばれるのを待つ（poll が続いている事）。 */
async function pollMore(h, k, what) {
  const n = (await h.calls('register_status')).length;
  await h.waitFor(async () => (await h.calls('register_status')).length >= n + k, what, 15000);
}

/** 表示と console に、認可の URL・state が出ていない事。 */
async function assertNoLeak(h, what) {
  const view = await h.view();
  for (const s of [URL1, URL2, STATE_A, STATE_B]) {
    assert.equal(view.text.includes(s), false, `${what}: 表示に認可の URL・state が出ない（${s}）`);
    assert.equal(h.consoleLog.filter((l) => l.includes(s)).length, 0, `${what}: console に認可の URL・state が出ない（${s}）`);
  }
}

/** 未対応の表示（C2、C3 で openLinks 無し）: Host への表示の要求は 0 件で、通常の認可待ちと違う表示になる。 */
async function assertUnsupported(h, before, what) {
  await h.waitFor(async () => (await h.view()).text !== before, `${what}: 開始の後の表示の切替`);
  // 未対応の表示の後も poll は続く（ADR 0005 A9）。下の送信 0・非露出は、poll が 2 回進んだ後の状態で見る。
  await pollMore(h, 2, `${what}: 未対応の表示の後の register_status の繰返し`);
  const st = await h.state();
  const view = await h.view();
  assert.deepEqual(st.displays, [], `${what}: 専用の open を送らない`);
  assert.deepEqual(st.closes, [], `${what}: 専用の close を送らない`);
  assert.deepEqual(st.webview.events, [], `${what}: 合成 Host は開いていない`);
  assert.equal(holdingMark(st, STATE_A).length, 0, `${what}: Host へ渡る message に認可の URL が無い（送信 0）`);
  assert.notEqual(view.text, shown.waiting, `${what}: 未対応の表示は、通常の認可待ち（C1）の表示と違う`);
  assert.equal(visible(view).filter((f) => f.type === 'password').length, 0, `${what}: Token・password を入れる欄を出さない`);
  await assertNoLeak(h, what);
  await assertNoFallback(h, what);
}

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
  const [id] = openIds(st, [URL1], '表示の要求は 1 つで、URL は action.url のまま（同じ action を繰り返し受けても足さない）');
  assert.deepEqual(st.webview.events, [{ type: 'open', id, url: URL1 }]);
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
  await h.waitFor(async () => (await h.state()).closes.length >= 1, '完了の時の専用の close の要求');
  await sleep(300);
  const st = await h.state();
  const [id] = openIds(st, [URL1]);
  assert.deepEqual(st.closes, [{ id }], 'completed で、直前の専用の id の close を 1 回送る（params は id だけ。ADR 0005 F1）');
  assert.deepEqual(st.webview.events, [{ type: 'open', id, url: URL1 }, { type: 'close', id, by: 'request' }], '認可の画面は、一致する id の明示の close で閉じる');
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
  await h.waitFor(async () => (await h.state()).closes.length >= 1, '失敗の時の専用の close の要求');
  await sleep(300);
  const st = await h.state();
  const [id] = openIds(st, [URL1]);
  assert.deepEqual(st.closes, [{ id }], 'failed で、直前の専用の id の close を 1 回送る（ADR 0005 F8）');
  assert.deepEqual(st.webview.events, [{ type: 'open', id, url: URL1 }, { type: 'close', id, by: 'request' }]);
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
    await h.waitFor(async () => (await h.state()).closes.length >= 1, `${status}: 専用の close の要求`);
    await sleep(300);
    const st = await h.state();
    const [id] = openIds(st, [URL1], status);
    assert.deepEqual(st.closes, [{ id }], `${status}: 直前の専用の id の close を 1 回送る（ADR 0005 F8）`);
    assert.deepEqual(st.webview.events, [{ type: 'open', id, url: URL1 }, { type: 'close', id, by: 'request' }]);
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
  openIds(await h.state(), [URL1]);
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
  const st1 = await h.state();
  const [id1] = openIds(st1, [URL1]);
  assert.deepEqual(st1.closes, [{ id: id1 }], '追加の入力の画面が出た時には、直前の専用の id の close を送ってある（ADR 0005 F10）');
  assert.deepEqual(st1.webview.events, [{ type: 'open', id: id1, url: URL1 }, { type: 'close', id: id1, by: 'request' }]);
  assert.deepEqual((await h.reads()).map((r) => r.uri), [URI0, STEP1_URI]);
  await h.setStage(2);
  assert.deepEqual(await h.fill({ perm: 'p2', scopes: [] }), []);
  assert.equal(await h.click(), 'clicked');
  await h.waitFor(async () => (await h.calls('register_submit')).length >= 2, '追加の入力の register_submit');
  assert.deepEqual((await h.calls('register_submit'))[1], { registrationId: REG, stepId: STEP1, values: { perm: 'p2', scopes: [] } });
  await h.waitFor(async () => (await h.state()).displays.length >= 2, '新しい action の表示の要求');
  await sleep(1200);
  const st = await h.state();
  const ids = openIds(st, [URL1, URL2]);
  assert.equal(ids[0], id1);
  assert.deepEqual(st.webview.events.slice(2), [{ type: 'open', id: ids[1], url: URL2 }], '新しい action は新しい id で開く');
  assert.deepEqual(st.closes, [{ id: id1 }], '新しい認可待ちの間に close を足さない');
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
  const ids = openIds(st, [URL1, URL2]);
  assert.deepEqual(st.closes, [{ id: ids[0] }], '新しい action で、直前の専用の id の close を 1 回送る（ADR 0005 F2。新しい open との前後は問わない）');
  assert.deepEqual(st.webview.events.filter((e) => e.type === 'open'), [{ type: 'open', id: ids[0], url: URL1 }, { type: 'open', id: ids[1], url: URL2 }]);
  assert.deepEqual([st.webview.open, st.webview.id, st.webview.url], [true, ids[1], URL2], '古い id の close が後から届いても、新しい窓は開いたまま（no-op）');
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

test('UI-14 能力の無い Host（C3、openLinks 有）: 標準の ui/open-link を action につき 1 回だけ送り、専用の open・close は送らず、poll と結果の表示は同じ（ADR 0005 C3・F9・A8〜A10）', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({ toolResult, resources: { [URI0]: initialScreen() }, submit: [waiting(URL1)], status: [waiting(URL1), ended('completed')], capability: null }));
  needShown('completed', 'UI-05');
  await begin(h);
  await h.waitFor(async () => (await h.state()).external.length >= 1, '標準の ui/open-link の要求');
  await pollMore(h, 2, '標準のリンクの後の register_status の繰返し（poll は同じ。A9）');
  await sleep(500);
  const st = await h.state();
  assert.deepEqual(st.webview.events, [], '合成 Host は開いていない');
  const view = await h.view();
  assert.equal(visible(view).filter((f) => f.type === 'password').length, 0, 'Token・password を入れる欄を出さない');
  assert.equal(view.text.includes(URL1), false, '認可の URL を利用者に写させる表示をしない');
  assert.deepEqual(st.displays, [], 'C3: 専用の open を送らない');
  assert.deepEqual(st.closes, [], 'C3: 専用の close を送らない（F9）');
  assert.equal(holdingMark(st, STATE_A).length, 1, 'Host へ渡る message で認可の URL を持つのは ui/open-link の 1 つだけ');
  await assertNoFallback(h, '能力の無い Host（openLinks 有）で認可待ちになった後', [{ url: URL1 }]);
  shown.c3waiting = view.text;
  await h.setStage(1);
  await h.waitFor(async () => (await h.view()).text !== shown.c3waiting, 'C3: 完了の表示への切替（操作無し）', 15000);
  await sleep(500);
  const end = await h.state();
  assert.deepEqual(end.external, [{ url: URL1 }], 'C3: 完了まで ui/open-link は 1 回のまま');
  assert.deepEqual(end.displays, []);
  assert.deepEqual(end.closes, [], 'C3: 完了でも close を送らない（外部の窓は閉じない。A10）');
  const endView = await h.view();
  assert.deepEqual(names(endView), [], 'C3: 完了の表示に入力の欄が無い');
  assert.equal(endView.text, shown.completed, 'C3: 完了の表示は C1 と同じ（A9）');
});

test('UI-15 C2: available が false・不正の Host では、表示の要求を何も送らず、未対応を表示する（ADR 0005 C2・F5・A11）', { timeout: 180000 }, async (t) => {
  needShown('waiting', 'UI-04');
  const cases = [
    ['available: false（openLinks 有）', { available: false }, true],
    ['available: false（openLinks 無）', { available: false }, false],
    ['available が文字列', { available: 'true' }, true],
    ['available が数', { available: 1 }, true],
    ['available が無い', {}, true],
  ];
  for (const [label, capability, openLinks] of cases) {
    const h = await open(t, () => scen({ capability, openLinks }));
    const before = await begin(h);
    await assertUnsupported(h, before, `C2 ${label}`);
    await h.close();
  }
});

test('UI-16 C3 で openLinks も無い Host: 未対応を表示し、何も送らない（ADR 0005 C3・F9）', { timeout: 60000 }, async (t) => {
  needShown('waiting', 'UI-04');
  const h = await open(t, () => scen({ capability: null, openLinks: false }));
  const before = await begin(h);
  await assertUnsupported(h, before, 'C3 openLinks 無し');
});

test('UI-17 C3 の標準リンクの失敗: isError: true・throw のどちらでも失敗を表示し、再試行も代替もせず、poll は続ける（ADR 0005 F13）', { timeout: 120000 }, async (t) => {
  needShown('c3waiting', 'UI-14');
  for (const externalReply of ['isError', 'throw']) {
    const what = `F13 ${externalReply}`;
    const h = await open(t, () => scen({ capability: null, externalReply, status: [waiting(URL1), ended('completed')] }));
    await begin(h);
    await h.waitFor(async () => (await h.state()).external.length >= 1, `${what}: 標準の ui/open-link の要求`);
    await pollMore(h, 2, `${what}: 失敗の後の register_status の繰返し`);
    await sleep(300);
    const st = await h.state();
    const view = await h.view();
    assert.deepEqual(st.displays, [], `${what}: 専用の open を送らない`);
    assert.deepEqual(st.closes, [], `${what}: 専用の close を送らない`);
    assert.notEqual(view.text, shown.c3waiting, `${what}: 失敗の表示は、標準リンクが成功した時の待ちの表示と違う`);
    assert.equal(visible(view).filter((f) => f.type === 'password').length, 0, `${what}: Token・password を入れる欄を出さない`);
    await assertNoLeak(h, what);
    await assertNoFallback(h, what, [{ url: URL1 }]);
    const failedText = view.text;
    await h.setStage(1);
    await h.waitFor(async () => (await h.view()).text !== failedText, `${what}: 完了の表示への切替（操作無し）`, 15000);
    await sleep(300);
    assert.deepEqual((await h.state()).external, [{ url: URL1 }], `${what}: 完了まで ui/open-link は 1 回のまま（無断の再試行が無い）`);
    assert.deepEqual(names(await h.view()), [], `${what}: 完了の表示に入力の欄が無い`);
    await h.close();
  }
});

test('UI-18 複数の action と古い id: 新しい action ごとに新しい id で開き、各 id の close を 1 回ずつ送り、最後の close は今の id（ADR 0005 F1〜F3）', { timeout: 90000 }, async (t) => {
  const h = await open(t, () => scen({ status: [waiting(URL1), waiting(URL2), ended('completed')] }));
  await begin(h);
  await h.waitFor(async () => (await h.state()).displays.length >= 1, 'Host への表示の要求');
  await h.waitFor(async () => (await h.calls('register_status')).length >= 1, 'register_status の呼出し');
  await h.setStage(1);
  await h.waitFor(async () => (await h.state()).displays.length >= 2, '新しい action の表示の要求', 15000);
  await pollMore(h, 2, '切替の後の register_status の繰返し');
  await h.setStage(2);
  await h.waitFor(async () => (await h.state()).closes.length >= 2, '完了の時の専用の close の要求', 15000);
  await h.waitFor(async () => names(await h.view()).length === 0 && !(await h.state()).webview.open, '完了の表示');
  await sleep(500);
  const st = await h.state();
  const ids = openIds(st, [URL1, URL2]);
  assert.deepEqual(st.closes.map((c) => Object.keys(c)), [['id'], ['id']], 'close の params は id だけで、各 id に 1 回');
  assert.deepEqual(st.closes.map((c) => c.id).sort(), [...ids].sort(), 'close の id は、open で付けた id と 1 対 1');
  assert.equal(st.closes[1].id, ids[1], '完了の時の close は今の id（古い id を使い回さない）');
  assert.equal(st.webview.open, false, '認可の窓が残らない');
  assert.equal(holdingMark(st, STATE_A).length, 1, 'URL を持つ message は、その action の open の 1 つだけ');
  assert.equal(holdingMark(st, STATE_B).length, 1);
  await assertNoFallback(h, '複数の action の後の完了');
});

test('UI-19 専用の open の拒否・busy: 「認可画面を開けない」と表示し、再試行も代替もせず、poll と結果の表示は続ける（ADR 0005 F4・F6・A11）', { timeout: 120000 }, async (t) => {
  needShown('completed', 'UI-05');
  for (const displayReply of ['error', 'busy']) {
    const what = `open の ${displayReply}`;
    const h = await open(t, () => scen({ displayReply, status: [waiting(URL1), ended('completed')] }));
    await begin(h);
    await h.waitFor(async () => (await h.state()).displays.length >= 1, `${what}: Host への表示の要求`);
    await pollMore(h, 2, `${what}: 拒否の後の register_status の繰返し`);
    await sleep(300);
    const st = await h.state();
    const view = await h.view();
    openIds(st, [URL1], `${what}: 無断の再試行が無い`);
    assert.deepEqual(st.webview.events, [], `${what}: 合成 Host は開いていない`);
    assert.ok(view.text.includes(JUNCTION.openFailedText), `${what}: 「${JUNCTION.openFailedText}」と表示する`);
    assert.equal(holdingMark(st, STATE_A).length, 1, `${what}: URL を持つ message は専用の open の 1 つだけ`);
    assert.equal(visible(view).filter((f) => f.type === 'password').length, 0, `${what}: Token・password を入れる欄を出さない`);
    await assertNoLeak(h, what);
    await assertNoFallback(h, what);
    const failedText = view.text;
    await h.setStage(1);
    await h.waitFor(async () => (await h.view()).text !== failedText, `${what}: 完了の表示への切替（操作無し）`, 15000);
    await sleep(300);
    const end = await h.state();
    assert.equal(end.displays.length, 1, `${what}: 完了まで open は 1 回のまま`);
    const endView = await h.view();
    assert.deepEqual(names(endView), [], `${what}: 完了の表示に入力の欄が無い`);
    assert.equal(endView.text, shown.completed, `${what}: 完了の表示は通常と同じ（A9）`);
    await assertNoFallback(h, `${what} の後の完了`);
    await h.close();
  }
});

test('UI-20 利用者の取消と手で閉じた窓: 窓を手で閉じられても開き直さず poll を続け、取消で直前の id の close を送り、取消の後に poll も open も足さない（ADR 0005 F8・F12）', { timeout: 90000 }, async (t) => {
  const h = await open(t, () => scen({ cancel: ended('cancelled') }));
  await begin(h);
  await h.waitFor(async () => (await h.state()).displays.length >= 1, 'Host への表示の要求');
  await h.waitFor(async () => (await h.calls('register_status')).length >= 1, 'register_status の呼出し');
  assert.equal(await h.userClose(), true, '合成 Host の窓は開いていた');
  await pollMore(h, 2, '窓を手で閉じた後の register_status の繰返し');
  let st = await h.state();
  const [id] = openIds(st, [URL1], '手で閉じた後に開き直さない');
  const waitingText = (await h.view()).text;
  assert.equal(await h.clickOn(JUNCTION.cancelSelector), 'clicked', '認可待ちの間、取消の button を押せる');
  await h.waitFor(async () => (await h.calls('register_cancel')).length >= 1, 'register_cancel の呼出し');
  await h.waitFor(async () => (await h.state()).closes.length >= 1, '取消の時の専用の close の要求');
  await h.waitFor(async () => (await h.view()).text !== waitingText, '取消の後の終りの表示');
  await sleep(500);
  const polls = (await h.calls('register_status')).length;
  await sleep(2500);
  st = await h.state();
  assert.deepEqual(await h.calls('register_cancel'), [{ registrationId: REG }]);
  assert.deepEqual(st.closes, [{ id }], '取消で、直前の専用の id の close を 1 回送る（register_cancel との前後は問わない）');
  assert.deepEqual(st.webview.events, [{ type: 'open', id, url: URL1 }, { type: 'close', id, by: 'user' }, { type: 'noop', id }], '既に閉じた id の close は no-op');
  assert.equal(st.displays.length, 1, '取消の後に、古い poll の結果で開き直さない');
  assert.equal((await h.calls('register_status')).length, polls, '取消の後に poll を続けない');
  assert.deepEqual(names(await h.view()), [], '終りの表示に入力の欄が無い');
  await assertNoFallback(h, '取消の後');
});

test('UI-21 teardown: ui/resource-teardown を受けたら、今の id の close を送り、その後は poll も open も足さない（ADR 0005 F7）', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => scen());
  await begin(h);
  await h.waitFor(async () => (await h.state()).displays.length >= 1, 'Host への表示の要求');
  await h.waitFor(async () => (await h.calls('register_status')).length >= 1, 'register_status の呼出し');
  await h.teardown();
  await h.waitFor(async () => (await h.state()).closes.length >= 1, 'teardown の後の専用の close の要求');
  await sleep(1500);
  const polls = (await h.calls('register_status')).length;
  await sleep(2500);
  const st = await h.state();
  const [id] = openIds(st, [URL1], 'teardown の後に開き直さない');
  assert.deepEqual(st.closes, [{ id }], 'teardown で、今の id の close を 1 回送る');
  assert.deepEqual(st.webview.events, [{ type: 'open', id, url: URL1 }, { type: 'close', id, by: 'request' }]);
  assert.equal((await h.calls('register_status')).length, polls, 'teardown の後に poll を続けない');
  await assertNoFallback(h, 'teardown の後');
});

test('UI-22 open の応答の遅延: 応答が遅い間に完了しても、open は 1 回、close はその id に 1 回で、窓を残さず、遅れた応答で表示が戻らない（ADR 0005 F11・5 章）', { timeout: 90000 }, async (t) => {
  needShown('completed', 'UI-05');
  // open への応答を 8 秒遅らせ、その間に完了させる。close は、open の応答を待つ間に届かなければならない（F11）。
  const DELAY = 8000;
  const h = await open(t, () => scen({ displayDelayMs: DELAY, status: [waiting(URL1), ended('completed')] }));
  await begin(h);
  await h.waitFor(async () => (await h.state()).displays.length >= 1, 'Host への表示の要求');
  await h.setStage(1);
  await h.waitFor(async () => (await h.state()).closes.length >= 1, '完了の時の専用の close の要求', 20000);
  // close が届いた時点の合成 Host。open の後に届いた close では cancelled は空のままで、open の event が残る。
  const mid = await h.state();
  const [midId] = openIds(mid, [URL1], '遅延の間に open を足さない');
  assert.deepEqual(mid.closes, [{ id: midId }], '遅延の間の close は、その open の id に 1 回');
  assert.deepEqual(mid.webview.cancelled, [midId], 'close は open の応答を待つ間（遅延中）に届き、その open の取消として記録される');
  assert.deepEqual(mid.webview.events.filter((e) => e.type === 'open'), [], 'close が届いた時点で、窓は 1 度も開いていない');
  await h.waitFor(async () => names(await h.view()).length === 0, '完了の表示');
  await sleep(DELAY + 1000);
  const st = await h.state();
  const [id] = openIds(st, [URL1], '遅延の間・後に open を足さない');
  assert.equal(id, midId, '遅延の後も open は同じ 1 件');
  assert.deepEqual(st.closes, [{ id }], 'close は、その open の id に 1 回');
  assert.deepEqual(st.webview.events, [{ type: 'cancel', id }], '遅れた open は取消として終り、窓は開かない（open の event が無い）');
  assert.equal(st.webview.open, false, '認可の窓が残らない（開く途中の close は取消。開いた後の close は閉じる）');
  assert.equal((await h.view()).text, shown.completed, '遅れた open の応答で、完了の表示が変わらない');
  await assertNoLeak(h, '遅延の後の完了');
  await assertNoFallback(h, '遅延の後の完了');
});

// Issue #226: Host のテーマ（色）への追従。公式 SDK の標準の機構（ui/initialize の hostContext と ui/notifications/host-context-changed）だけを使う。
const DARK_CONTEXT = {
  theme: 'dark',
  styles: { variables: { '--color-background-primary': '#101820', '--color-background-secondary': '#223344', '--color-text-primary': '#e6edf3', '--color-border-primary': '#445566' } },
};

test('UI-23 Host のテーマ: 初期の hostContext の theme と標準の色変数を当て、変更の通知で当て直す。書体は変えない（Issue #226）', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({ toolResult, resources: { [URI0]: initialScreen() }, hostContext: DARK_CONTEXT }));
  await h.waitFor(async () => names(await h.view()).includes('account'), '初期画面の欄の表示');
  await h.waitFor(async () => (await h.theme()).dataTheme === 'dark', '初期の theme（dark）の適用');
  const dark = await h.theme();
  assert.equal(dark.colorScheme, 'dark');
  assert.equal(dark.backgroundVar, '#101820', 'Host の標準の変数が html の style に入る');
  assert.equal(dark.background, 'rgb(16, 24, 32)', '背景は Host の --color-background-primary');
  assert.equal(dark.color, 'rgb(230, 237, 243)', '文字は Host の --color-text-primary');
  assert.equal(dark.buttonBackground, 'rgb(34, 51, 68)', 'button の背景は Host の --color-background-secondary');
  assert.equal(dark.buttonColor, 'rgb(230, 237, 243)');
  assert.equal(dark.buttonBorder, 'rgb(68, 85, 102)', 'button の枠は Host の --color-border-primary');
  assert.match(dark.fontFamily, /system-ui/, '書体は既存の指定のまま');
  // 変更の通知: 変わった項目だけが届く
  assert.equal(await h.contextChanged({ theme: 'light', styles: { variables: { '--color-background-primary': '#fafafa', '--color-text-primary': '#202020' } } }), true);
  await h.waitFor(async () => (await h.theme()).dataTheme === 'light', '変更の通知の theme（light）の適用');
  const light = await h.theme();
  assert.equal(light.colorScheme, 'light');
  assert.equal(light.background, 'rgb(250, 250, 250)');
  assert.equal(light.color, 'rgb(32, 32, 32)');
  assert.match(light.fontFamily, /system-ui/);
  // テーマの適用で、登録の画面と通信は変わらない
  assert.deepEqual(names(await h.view()), ['account']);
  assert.deepEqual(await h.reads(), [{ uri: URI0 }]);
  assert.deepEqual(await h.stray(), []);
  assert.deepEqual(h.unexpected, [], 'テーマの適用で外の resource を読まない');
});

test('UI-24 Host がテーマを出さない時: data-theme を付けず、既定色で読める表示にする（Issue #226）', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({ toolResult, resources: { [URI0]: initialScreen() } }));
  await h.waitFor(async () => names(await h.view()).includes('account'), '初期画面の欄の表示');
  // OS の設定に依らない様に prefers-color-scheme を固定する（まず light）
  await h.emulateColorScheme('light');
  await h.waitFor(async () => (await h.theme()).background === 'rgb(255, 255, 255)', 'prefers-color-scheme: light の既定色');
  const th = await h.theme();
  assert.equal(th.dataTheme, null, 'Host が theme を出さない時は data-theme を付けない');
  assert.equal(th.backgroundVar, '', 'Host が変数を出さない時は html の style に入れない');
  // prefers-color-scheme: light での既定色
  assert.equal(th.background, 'rgb(255, 255, 255)');
  assert.equal(th.color, 'rgb(17, 17, 17)');
  assert.equal(th.buttonBackground, 'rgb(246, 246, 246)');
  assert.equal(th.buttonBorder, 'rgb(153, 153, 153)');
  assert.match(th.fontFamily, /system-ui/);
  // prefers-color-scheme: dark での既定色（Host が何も出さなくても暗い画面で読める）
  await h.emulateColorScheme('dark');
  await h.waitFor(async () => (await h.theme()).background === 'rgb(30, 30, 30)', 'prefers-color-scheme: dark の既定色');
  const dk = await h.theme();
  assert.equal(dk.dataTheme, null);
  assert.equal(dk.color, 'rgb(240, 240, 240)');
  assert.equal(dk.buttonBackground, 'rgb(39, 39, 39)');
  assert.equal(dk.buttonColor, 'rgb(240, 240, 240)');
  assert.equal(dk.buttonBorder, 'rgb(106, 106, 106)');
  assert.match(dk.fontFamily, /system-ui/);
});

// Issue #230: 画面定義の表示の宣言（欄の display: "list"、画面の submitLabel）。宣言の無い画面は前と同じ形のまま。
const STEP2 = 'step-syn-2-c81b';
const STEP2_URI = 'ui://superbash/register?step=syn-2-c81b';
const listScreen = (type, name, more = {}) => screenHtml({
  title: '一覧の画面',
  fields: [{ name, label: '一覧の欄 <b>x</b>', type, required: true, display: 'list', options: [{ value: 'v1', label: '候補 <i>1</i>' }, { value: 'v2', label: '候補 2' }, { value: 'v3', label: '候補 3' }] }],
  ...more,
});
const submitText = (view) => view.buttons.find((b) => `#${b.id}` === JUNCTION.submitSelector).text;

test('UI-25 表示の宣言: display が list の欄は、候補を radio・checkbox で常に並べ、値の形は選択欄と同じ（Issue #230）', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({
    toolResult,
    resources: { [URI0]: initialScreen(), [STEP1_URI]: listScreen('select', 'owner', { submitLabel: '次へ' }), [STEP2_URI]: listScreen('multiselect', 'ops') },
    submit: [inputRequired(STEP1, STEP1_URI), inputRequired(STEP2, STEP2_URI), waiting(URL1)],
    status: [waiting(URL1)],
  }));
  await begin(h);
  // 1 つだけ選ぶ欄
  await h.waitFor(async () => names(await h.view()).includes('owner'), '一覧の欄 owner の表示');
  let view = await h.view();
  assert.deepEqual(visible(view).map((f) => [f.type, f.name, f.value]), [['radio', 'owner', null], ['radio', 'owner', null], ['radio', 'owner', null]], '候補が全て見え、初めは何も選ばれていない');
  for (const s of ['一覧の欄 <b>x</b>', '候補 <i>1</i>', '候補 2', '候補 3']) assert.ok(view.text.includes(s), `定義の文字は文字として出る: ${s}`);
  assert.equal(submitText(view), '次へ', 'submitLabel が button の文字になる');
  // 未選択では送らない
  assert.equal(await h.click(), 'clicked');
  await sleep(300);
  assert.equal((await h.calls('register_submit')).length, 1, '必須の一覧が未選択なら送らない');
  assert.ok((await h.view()).text.includes('必須の欄が空'));
  // 利用者の click で選び直すと、前の選択は外れる
  assert.equal(await h.clickOn('#screen input[value="v1"]'), 'clicked');
  assert.equal(await h.clickOn('#screen input[value="v2"]'), 'clicked');
  assert.deepEqual(visible(await h.view()).map((f) => f.value), [null, 'v2', null], '1 つだけが選ばれる');
  assert.equal(await h.click(), 'clicked');
  // 複数を選ぶ欄
  await h.waitFor(async () => names(await h.view()).includes('ops'), '一覧の欄 ops の表示');
  assert.deepEqual((await h.calls('register_submit'))[1], { registrationId: REG, stepId: STEP1, values: { owner: 'v2' } }, '1 つ選ぶ欄の値は文字列');
  view = await h.view();
  assert.deepEqual(visible(view).map((f) => [f.type, f.name, f.value]), [['checkbox', 'ops', null], ['checkbox', 'ops', null], ['checkbox', 'ops', null]]);
  assert.equal(submitText(view), '登録', 'submitLabel の無い画面では既定の文字へ戻る');
  assert.equal(await h.click(), 'clicked');
  await sleep(300);
  assert.equal((await h.calls('register_submit')).length, 2, '必須の一覧が未選択なら送らない');
  assert.equal(await h.clickOn('#screen input[value="v1"]'), 'clicked');
  assert.equal(await h.clickOn('#screen input[value="v3"]'), 'clicked');
  assert.equal(await h.click(), 'clicked');
  await h.waitFor(async () => (await h.calls('register_submit')).length >= 3, '複数の値の送信');
  assert.deepEqual((await h.calls('register_submit'))[2], { registrationId: REG, stepId: STEP2, values: { ops: ['v1', 'v3'] } }, '複数選ぶ欄の値は配列');
  await h.waitFor(async () => names(await h.view()).length === 0, '認可待ちでは一覧を残さない');
  assert.deepEqual(await h.stray(), []);
  assert.deepEqual(h.unexpected, []);
});

test('UI-26 表示の宣言が無い画面: 選択欄・button の文字は前と同じ。知らない display も選択欄のまま（Issue #230）', { timeout: 60000 }, async (t) => {
  const h = await open(t, () => ({
    toolResult,
    resources: { [URI0]: initialScreen(), [STEP1_URI]: permScreen(), [STEP2_URI]: listScreen('select', 'owner').replace('data-display="list"', 'data-display="grid"') },
    submit: [inputRequired(STEP1, STEP1_URI), inputRequired(STEP2, STEP2_URI)],
    status: [waiting(URL1)],
  }));
  await begin(h);
  await h.waitFor(async () => names(await h.view()).includes('perm'), '選択欄 perm の表示');
  let view = await h.view();
  assert.deepEqual(visible(view).map((f) => [f.tag, f.type, f.name]), [['select', 'select-one', 'perm'], ['select', 'select-multiple', 'scopes']]);
  assert.equal(submitText(view), '登録');
  assert.deepEqual(await h.fill({ perm: 'p2', scopes: ['s2'] }), []);
  assert.equal(await h.click(), 'clicked');
  await h.waitFor(async () => names(await h.view()).includes('owner'), '選択欄 owner の表示');
  assert.deepEqual((await h.calls('register_submit'))[1].values, { perm: 'p2', scopes: ['s2'] });
  view = await h.view();
  assert.deepEqual(visible(view).map((f) => [f.tag, f.type, f.name]), [['select', 'select-one', 'owner']]);
});

test('UI-27 認可待ちの確認の文字: action の userCode を待つ間だけ出し、同じ action では開き直さず、次の画面・終りで消す（Issue #230）', { timeout: 60000 }, async (t) => {
  const CODE = 'WDJB-MJHT';
  const withCode = () => res({ registrationId: REG, status: 'waiting', action: { type: 'open', url: URL1, userCode: CODE } });
  const h = await open(t, () => ({
    toolResult,
    resources: { [URI0]: initialScreen(), [STEP1_URI]: listScreen('select', 'owner') },
    submit: [withCode(), waiting(URL2)],
    status: [withCode(), inputRequired(STEP1, STEP1_URI), waiting(URL2), ended('completed')],
  }));
  await begin(h);
  await h.waitFor(async () => (await h.view()).text.includes(CODE), '確認の文字の表示');
  await pollMore(h, 2, '同じ action の繰返し');
  let view = await h.view();
  assert.ok(view.text.includes(CODE), '待つ間は出し続ける');
  assert.deepEqual(names(view), [], '確認の文字の表示に入力の欄は無い');
  assert.equal(submitVisible(view), false);
  openIds(await h.state(), [URL1]);
  assert.equal(JSON.stringify((await h.state()).displays).includes(CODE), false, 'Host への表示の要求に確認の文字を入れない');
  await h.setStage(1);
  await h.waitFor(async () => names(await h.view()).includes('owner'), '一覧の画面への切替');
  assert.equal(await h.appContains(CODE), false, '次の画面に確認の文字が残らない');
  assert.equal(await h.clickOn('#screen input[value="v1"]'), 'clicked');
  await h.setStage(2);
  assert.equal(await h.click(), 'clicked');
  await h.waitFor(async () => (await h.state()).displays.length >= 2, '次の認可の表示の要求');
  assert.equal(await h.appContains(CODE), false, 'userCode の無い待ちでは出さない');
  await h.setStage(3);
  await h.waitFor(async () => (await h.view()).text.includes('登録が完了した'), '完了の表示');
  assert.equal(await h.appContains(CODE), false);
  assert.equal(h.consoleLog.filter((l) => l.includes(CODE)).length, 0);
});
