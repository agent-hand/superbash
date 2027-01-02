// 中継 form の自動の送信の試験（Issue #214 T5b、ADR 0008）。実際の superbash が出す page を、実際の Chrome で開く。
// 宛先は全て合成（127.0.0.1 の https）。実 provider・実資格情報は使わない。
// 実行: cargo build && cd packages/superbash && node --test tests/register-ui/relay-auto-submit-214.test.mjs（openssl と Chrome が要る）
import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';

import { NAVIGATION, raw, sleep, startChrome, startOpener, startRelay, waitFor } from './helpers/form-relay.mjs';

const OPTS = { timeout: 60000 };
const MANUAL_CSP = (origin) => `default-src 'none'; form-action ${origin}`;
let relay;
let opener;
let chrome;

before(async () => {
  relay = await startRelay();
  opener = await startOpener();
  chrome = await startChrome(relay.sink.port);
});
after(async () => {
  await chrome?.stop();
  opener?.stop();
  await relay?.stop();
});

/** 登録を始め、中継 page の URL と登録 ID を返す。宛先の記録は空にする。 */
async function begin(name) {
  relay.sink.hits.length = 0;
  const r = await relay.submit(name);
  assert.equal(r.status, 'waiting');
  return { url: r.action.url, id: r.registrationId };
}
const posts = () => relay.sink.hits.filter((h) => h.method === 'POST');
const tab = async (t, url) => {
  const p = await chrome.open(url);
  t.after(() => p.close());
  return p;
};
const isManual = (r) => {
  assert.equal(r.status, 200);
  assert.ok(!r.body.includes('<script'));
  assert.ok(r.body.includes('<button type="submit">Continue</button>'));
  assert.equal(r.headers['content-security-policy'], MANUAL_CSP(relay.sink.url));
};
const isAuto = (r) => {
  assert.equal(r.status, 200);
  assert.equal(r.body.split('<script').length, 2);
  assert.match(r.headers['content-security-policy'], /; script-src 'sha256-[A-Za-z0-9+/]{43}='; frame-ancestors 'none'$/);
  assert.equal(r.headers['cache-control'], 'no-store');
  assert.equal(r.headers['referrer-policy'], 'no-referrer');
};

test('RA-01 宣言した form を画面遷移で開くと、押さずに POST がちょうど 1 回。戻る・開き直すで増えない', OPTS, async (t) => {
  const { url } = await begin('auto');
  const p = await tab(t, opener.url('go', url));
  await waitFor(async () => (await p.title()) === 'sink', '合成の宛先');
  await sleep(500);
  assert.equal(relay.sink.hits.length, 1);
  const [hit] = posts();
  assert.equal(hit.path, '/apps/new');
  assert.deepEqual(hit.fields, { manifest: 'SYNTH-auto' });
  assert.equal(hit.referer, undefined);
  await p.evaluate('setTimeout(() => history.back(), 50), 1'); // 評価の答えを受けてから戻る
  await sleep(1000);
  await p.go(url);
  await sleep(500);
  assert.match(await p.evaluate('document.body.innerText'), /not valid/);
  assert.equal(posts().length, 1);
});

test('RA-02 宣言の無い form は、画面遷移でも送らない。Continue を押すと 1 回（これまでどおり）', OPTS, async (t) => {
  const { url } = await begin('manual');
  const p = await tab(t, opener.url('go', url));
  await waitFor(async () => (await p.evaluate('document.body?.innerText ?? ""')).includes('Continue to finish'), '手動の page');
  await sleep(1000);
  assert.equal(posts().length, 0);
  await p.evaluate('document.querySelector("button").click()');
  await waitFor(() => posts().length === 1, '手で押した POST');
  isManual(await raw((await begin('manual')).url, { headers: NAVIGATION }));
});

for (const [name, what] of [['noallow', '静的な許しが無い'], ['elsewhere', '許した origin と違う宛先の']]) {
  test(`RA-12 葉が autoSubmit: true を返しても、${what}登録は手動の page で、POST 0 回`, OPTS, async (t) => {
    const { url } = await begin(name);
    const p = await tab(t, opener.url('go', url));
    await waitFor(async () => (await p.evaluate('document.body?.innerText ?? ""')).includes('Continue to finish'), '手動の page');
    await sleep(1000);
    assert.equal(relay.sink.hits.length, 0);
    assert.equal(await p.evaluate('document.querySelectorAll("script").length'), 0);
    assert.equal(await p.evaluate('document.forms[0].action.split("/apps/")[0]'), name === 'noallow' ? relay.sink.url : relay.sink.other);
  });
}

test('RA-03 欄の名前が form や document の名前と重なっても、1 回送る', OPTS, async (t) => {
  const { url } = await begin('clobber');
  await tab(t, opener.url('go', url));
  await waitFor(() => posts().length === 1, 'POST');
  assert.deepEqual(posts()[0].fields, { submit: 'v1', querySelector: 'v2', forms: 'v3' });
});

test('RA-04 画面遷移で無い要求は 400 で、id を消費しない', OPTS, async () => {
  const { url } = await begin('auto');
  for (const [what, o] of Object.entries({
    HEAD: { method: 'HEAD', headers: NAVIGATION },
    'header の無い HEAD': { method: 'HEAD' },
    prefetch: { headers: { ...NAVIGATION, 'sec-purpose': 'prefetch' } },
    prerender: { headers: { ...NAVIGATION, 'sec-purpose': 'prefetch;prerender' } },
    Purpose: { headers: { purpose: 'prefetch' } },
    iframe: { headers: { ...NAVIGATION, 'sec-fetch-dest': 'iframe' } },
    fetch: { headers: { 'sec-fetch-mode': 'cors', 'sec-fetch-dest': 'empty' } },
    'mode だけ違う（dest は document）': { headers: { ...NAVIGATION, 'sec-fetch-mode': 'cors' } },
    'mode が cors で Sec-Purpose が在る': { headers: { 'sec-fetch-mode': 'cors', 'sec-purpose': 'prefetch' } },
  })) {
    assert.equal((await raw(url, o)).status, 400, what);
  }
  isAuto(await raw(url, { headers: NAVIGATION }));
  assert.equal((await raw(url, { headers: NAVIGATION })).status, 400, '2 回目');
});

test('RA-05 画面遷移と確かめられない（header が無い・片方だけ）時は、手動の page', OPTS, async () => {
  for (const headers of [{}, { 'sec-fetch-mode': 'navigate' }, { 'sec-fetch-dest': 'document' }, { 'sec-fetch-mode': 'cors' }]) {
    isManual(await raw((await begin('auto')).url, { headers }));
  }
});

test('RA-13 Node の fetch（Sec-Fetch-Mode: cors だけを自分で付ける）で中継しても、github の手動の page が開く。id は 1 回で消費', OPTS, async () => {
  const { url } = await begin('github');
  const r = await fetch(url, { headers: { accept: 'text/html' } });
  const body = await r.text();
  assert.equal(r.status, 200);
  assert.ok(body.includes('<button type="submit">Continue</button>'));
  assert.ok(!body.includes('<script'));
  assert.equal(r.headers.get('content-security-policy'), MANUAL_CSP('https://github.com'));
  assert.equal((await raw(url, { headers: NAVIGATION })).status, 400, '2 回目');
  assert.equal(relay.sink.hits.length, 0);
});

for (const kind of ['embed', 'fetch', 'prefetch', 'prerender']) {
  test(`RA-06 Chrome の ${kind} では POST 0 回で、id は残り、その後の画面遷移で 1 回`, OPTS, async (t) => {
    const { url } = await begin('auto');
    const p = await tab(t, opener.url(kind, url));
    await sleep(1500);
    assert.equal(posts().length, 0);
    await p.go(opener.url('go', url));
    await waitFor(() => posts().length === 1, '画面遷移の後の POST');
  });
}

test('RA-07 取消済み・改変した id は 400 で、POST 0 回。改変の要求は元の id を消費しない', OPTS, async (t) => {
  const { url, id } = await begin('auto');
  const changed = url.replace(/.$/, (c) => (c === '0' ? '1' : '0'));
  const p = await tab(t, opener.url('go', changed));
  await waitFor(async () => (await p.evaluate('document.body?.innerText ?? ""')).includes('not valid'), '拒否の page');
  assert.equal((await relay.tool('register_cancel', { registrationId: id })).status, 'cancelled');
  await p.go(url);
  await sleep(500);
  assert.match(await p.evaluate('document.body.innerText'), /not valid/);
  assert.equal(posts().length, 0);
  const next = await begin('auto');
  await raw(next.url.replace(/.$/, (c) => (c === '0' ? '1' : '0')), { headers: NAVIGATION });
  isAuto(await raw(next.url, { headers: NAVIGATION }));
});

test('RA-08 必要な入力が在る登録は、入力を確定するまで中継 page を出さない。確定の後は 1 回', OPTS, async (t) => {
  relay.sink.hits.length = 0;
  const first = await relay.submit('asks');
  assert.equal(first.status, 'input_required');
  assert.equal(first.action, undefined);
  const r = await relay.tool('register_submit', { registrationId: first.registrationId, stepId: first.stepId, values: { owner: 'x' } });
  assert.equal(r.status, 'waiting');
  await tab(t, opener.url('go', r.action.url));
  await waitFor(() => posts().length === 1, 'POST');
});

test('RA-09 callback の再開から出た form は、宣言が在っても手動の page', OPTS, async () => {
  const { url, id } = await begin('auto');
  const page = await raw(url, { headers: NAVIGATION });
  const state = /state=([0-9a-f]+)/.exec(page.body)[1];
  const callback = new URL(url);
  callback.pathname = '/credential/callback';
  callback.search = `?state=${state}&code=SYNTH`;
  assert.equal((await raw(callback)).status, 200);
  const next = await waitFor(async () => {
    const s = await relay.tool('register_status', { registrationId: id });
    return s.status === 'waiting' && s.action && s.action.url !== url && s.action.url;
  }, '再開の後の form');
  isManual(await raw(next, { headers: NAVIGATION }));
});

test('RA-10 実際の github の葉: 押さずに App 作成の画面の宛先へ POST が 1 回（宛先は Chrome の中で合成に差し替え）', OPTS, async (t) => {
  const { url } = await begin('github');
  const p = await tab(t, opener.url('go', url));
  await waitFor(async () => (await p.title()) === 'sink', '合成の宛先');
  await sleep(500);
  assert.equal(relay.sink.hits.length, 1);
  const [hit] = posts();
  assert.equal(hit.host, 'github.com');
  assert.equal(hit.path, '/settings/apps/new');
  assert.deepEqual(Object.keys(hit.fields), ['manifest']);
  assert.match(JSON.parse(hit.fields.manifest).name, /^superbash-list-[0-9a-f]{8}$/);
});

test('RA-11 差し替えの外の名前は解決しない。合成の宛先が無ければ github.com へも届かない', OPTS, async (t) => {
  const p = await tab(t, 'https://api.github.com/');
  assert.match(p.errorText ?? '', /ERR_NAME_NOT_RESOLVED/);
  const closed = await startChrome(1);
  try {
    const q = await closed.open('https://github.com/');
    assert.match(q.errorText ?? '', /ERR_(CONNECTION_REFUSED|UNSAFE_PORT)/);
  } finally {
    await closed.stop();
  }
});
