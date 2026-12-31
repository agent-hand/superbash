'use strict';
// npm の資格情報登録の独立試験（#104）。仕様 docs/specs/npm-credential-registration.md（固定 SHA 3d8500a）8 章の N-T01〜N-T19。
// 登録の内部関数 credentialRegister(values, ctx, deps) を直接呼ぶ。合成の registry は process の中の fetch で、実際の npmjs には何も送らない。
// 全ての呼出し（mk の run）は audit を通る: 秘密の置き場（5.6）、file・子 process・公式の host の他への要求が無い事（N-T19）。

const test = require('node:test');
const assert = require('node:assert/strict');
const H = require('./helpers/npm-register.js');
const { FAKE, URLS, res } = H;

/** 5.8 の固定の語。 */
const REASONS = ['bad_request', 'login_start_failed', 'url_invalid', 'login_poll_failed', 'selection_invalid', 'issue_failed', 'otp_unsupported', 'otp_failed', 'issue_mismatch'];
const HOST_SECRETS = [FAKE.hostToken, FAKE.envToken];
const TOKENS = '/-/npm/v1/tokens';
const iso = (ms) => new Date(ms).toISOString();
let audited = 0;

/** 1 回の呼出しの結果を調べる（N-T19。5.6 の置き場）。 */
function audit(r, label = '') {
  audited++;
  H.assertContained(r, label);
  const s = r.step;
  let noCred = r.stdout;
  let noCtx = r.stdout;
  let noReauth = r.stdout;
  if (s) {
    if (s.kind === 'completed' || s.kind === 'failed') assert.ok(!('context' in s), `${label} completed・failed に context を入れない`);
    if (s.kind !== 'completed') assert.ok(!('credentials' in s), `${label} completed の他に credentials を入れない`);
    const a = { ...s };
    delete a.credentials;
    noCred = JSON.stringify(a);
    const b = { ...s };
    delete b.context;
    noCtx = JSON.stringify(b);
    const c = structuredClone(s);
    if (c.context && typeof c.context === 'object' && c.context.phase === 'otp') delete c.context.reauth;
    noReauth = JSON.stringify(c);
  }
  assert.ok(!noCred.includes(FAKE.gat), `${label} GAT は credentials の他に無い`);
  assert.ok(!noCtx.includes(FAKE.session), `${label} session token は context の他に無い`);
  assert.ok(!noReauth.includes(FAKE.password), `${label} password は（phase: otp の）context.reauth の他に無い`);
  assert.ok(!r.stdout.includes(FAKE.otp), `${label} OTP の結果は stdout に無い`);
  for (const v of HOST_SECRETS) assert.ok(!r.stdout.includes(v), `${label} host の token は stdout に無い`);
  for (const v of [FAKE.gat, FAKE.session, FAKE.password, FAKE.otp, ...HOST_SECRETS]) assert.ok(!r.stderr.includes(v), `${label} stderr に合成の秘密が無い`);
  for (const q of r.requests) {
    const h = { ...q.headers };
    const whole = q.url + JSON.stringify(h) + q.bodyText;
    for (const v of [FAKE.gat, ...HOST_SECRETS]) assert.ok(!whole.includes(v), `${label} GAT・host の token を要求に入れない`);
    const official = q.answered !== 'blocked' && q.host === 'registry.npmjs.org';
    const isIssue = official && q.method === 'POST' && q.path === TOKENS;
    if (whole.includes(FAKE.session)) {
      assert.ok(official, `${label} session token は公式の registry にだけ送る`);
      delete h.authorization;
      assert.ok(!(q.url + JSON.stringify(h) + q.bodyText).includes(FAKE.session), `${label} session token は Authorization の header だけ`);
    }
    if (whole.includes(FAKE.password)) {
      assert.ok(isIssue, `${label} password は発行の要求にだけ送る`);
      assert.ok(!(q.url + JSON.stringify(q.headers)).includes(FAKE.password), `${label} password は body だけ`);
    }
    if (whole.includes(FAKE.otp)) {
      assert.ok(isIssue, `${label} OTP の結果は発行の再送にだけ送る`);
      const h2 = { ...q.headers };
      delete h2['npm-otp'];
      assert.ok(!(q.url + JSON.stringify(h2) + q.bodyText).includes(FAKE.otp), `${label} OTP の結果は npm-otp の header だけ`);
    }
  }
  return r;
}

/** 場を作る。run は毎回 audit を通る。 */
function mk(t) {
  const fx = H.setup(t);
  const raw = fx.run;
  fx.run = async (i) => audit(await raw(i));
  return fx;
}

/** 検査に通る要求への応答: kind が合い、終了 code は 0。 */
function ok(r, kind, label = '') {
  const s = H.stepOf(r, kind, label);
  assert.equal(r.status, 0, `${label} 終了 code`);
  return s;
}

/** failed: key は kind・reason だけ（画面定義・context・credentials が無い）。reason は 5.8 の固定の語。 */
function failed(r, reason, label = '') {
  const s = H.stepOf(r, 'failed', label);
  assert.deepEqual(Object.keys(s).sort(), ['kind', 'reason'], `${label} failed の key`);
  assert.ok(REASONS.includes(s.reason), `${label} reason は固定の語: ${s.reason}`);
  if (reason) assert.equal(s.reason, reason, `${label} reason`);
  return s;
}

const paths = (r) => r.requests.map((q) => `${q.method} ${q.host}${q.path}`);

test('N-T01 begin: POST /-/v1/login の 1 つ、interaction（loginUrl・poll）、doneUrl は context の他に無い', async (t) => {
  const fx = mk(t);
  const r = await fx.run(H.begin());
  const s = ok(r, 'interaction');
  assert.deepEqual(paths(r), ['POST registry.npmjs.org/-/v1/login']);
  assert.equal(r.requests[0].url.startsWith('https://registry.npmjs.org/'), true);
  assert.equal(s.url, URLS.login);
  assert.equal(s.wait.type, 'poll');
  assert.equal(s.context.phase, 'login');
  assert.ok(!H.outside(r, ['context']).includes(URLS.loginDone), 'doneUrl は context の他に無い');
  assert.ok(JSON.stringify(s.context).includes(URLS.loginDone), 'doneUrl は context に在る');
});

test('N-T02 https で無い・公式の host で無い loginUrl・doneUrl は failed（url_invalid）', async (t) => {
  const cases = {
    'loginUrl が http': { loginUrl: URLS.login.replace('https:', 'http:') },
    'loginUrl の host が違う': { loginUrl: `https://evil.example/login?next=/login/cli/${FAKE.loginId}` },
    'loginUrl の host が紛らわしい': { loginUrl: `https://www.npmjs.com.evil.example/login/cli/${FAKE.loginId}` },
    'doneUrl が http': { doneUrl: URLS.loginDone.replace('https:', 'http:') },
    'doneUrl の host が違う': { doneUrl: `https://evil.example/-/v1/done?sessionId=${FAKE.loginId}` },
    'loginUrl が URL で無い': { loginUrl: 'not a url' },
    'doneUrl が無い': { doneUrl: undefined },
  };
  for (const [label, over] of Object.entries(cases)) {
    const fx = mk(t);
    fx.r0.set({ login: res.loginStart(over) });
    const r = await fx.run(H.begin());
    failed(r, 'url_invalid', label);
    assert.equal(r.status, 0, label);
    assert.deepEqual(paths(r), ['POST registry.npmjs.org/-/v1/login'], label);
  }
});

test('N-T03 202（retry-after: 3）の間の poll は pending、retryAfterMs 3000、phase は login', async (t) => {
  const fx = mk(t);
  const b = await fx.run(H.begin());
  fx.r0.set({ loginDone: res.pending(3) });
  const r = await fx.run(H.poll(ok(b, 'interaction').context));
  const s = ok(r, 'pending');
  assert.equal(s.retryAfterMs, 3000);
  assert.equal(s.context.phase, 'login');
  assert.deepEqual(paths(r), ['GET registry.npmjs.org/-/v1/done']);
  assert.equal(r.requests[0].query.sessionId, FAKE.loginId);
});

test('N-T04 retry-after の丸め: 無し・0・負・数で無い・1 より小さい → 1000、30 より大きい → 30000', async (t) => {
  const fx = mk(t);
  const ctx = ok(await fx.run(H.begin()), 'interaction').context;
  const cases = [[undefined, 1000], ['0', 1000], ['-5', 1000], ['abc', 1000], ['0.5', 1000], ['31', 30000], ['86400', 30000], ['1', 1000], ['30', 30000]];
  for (const [header, want] of cases) {
    fx.r0.set({ loginDone: res.pending(header) });
    const r = await fx.run(H.poll(ctx));
    assert.equal(ok(r, 'pending', `retry-after ${header}`).retryAfterMs, want, `retry-after ${header}`);
  }
});

test('N-T05 200＋session token の後の poll は選択の画面（4 つの欄、password 型が無い）。session token は context の他に無い', async (t) => {
  const fx = mk(t);
  const d = await H.drive(fx, 'login');
  const s = ok(d.login, 'input');
  assert.equal(s.screen.title, 'npm Token の対象と期限');
  const f = s.screen.fields;
  assert.deepEqual(f.map((x) => [x.name, x.type, x.required]), [['targetType', 'select', true], ['targetName', 'text', true], ['permission', 'select', true], ['expires', 'select', true]]);
  const opts = (name) => f.find((x) => x.name === name).options.map((o) => o.value);
  assert.deepEqual(opts('targetType'), ['package', 'scope']);
  assert.deepEqual(opts('permission'), ['read-write']);
  assert.deepEqual(opts('expires'), ['7', '30', '90']);
  assert.ok(!f.some((x) => x.type === 'password'));
  assert.equal(s.context.phase, 'select');
  assert.equal(s.context.session, FAKE.session);
  assert.ok(!H.outside(d.login, ['context']).includes(FAKE.session));
  assert.ok(!d.login.stderr.includes(FAKE.session));
});

test('N-T06 doneUrl が 200 で token 無し・500・接続断は failed。credentials・session token を出さない', async (t) => {
  for (const [label, r0res] of [['token 無し', res.done()], ['500', res.status(500)], ['404', res.status(404)], ['接続断', res.destroy()], ['JSON で無い', { status: 200, body: 'not json' }]]) {
    const fx = mk(t);
    const ctx = ok(await fx.run(H.begin()), 'interaction').context;
    fx.r0.set({ loginDone: r0res });
    const r = await fx.run(H.poll(ctx));
    failed(r, 'login_poll_failed', label);
    assert.equal(r.status, 0, label);
  }
  // 開始の失敗（5.1）
  for (const [label, r0res] of [['login 500', res.status(500)], ['login 接続断', res.destroy()]]) {
    const fx = mk(t);
    fx.r0.set({ login: r0res });
    failed(await fx.run(H.begin()), 'login_start_failed', label);
  }
});

test('N-T07 選択（package・read-write・30）: 要求は無い。password 型・必須の 1 欄。context.issue に選択、password の key は無い', async (t) => {
  const fx = mk(t);
  const d = await H.drive(fx, 'select');
  const s = ok(d.select, 'input');
  assert.deepEqual(d.select.requests, []);
  assert.equal(s.screen.title, 'npm パスワードの再入力');
  assert.deepEqual(s.screen.fields.map((x) => [x.name, x.type, x.required]), [['password', 'password', true]]);
  assert.equal(s.context.phase, 'reauth');
  assert.equal(s.context.session, FAKE.session);
  const i = s.context.issue;
  assert.deepEqual(Object.keys(i).sort(), ['expires', 'name', 'packages', 'packages_and_scopes_permission']);
  assert.deepEqual(i.packages, ['fixture-pkg']);
  assert.equal(i.packages_and_scopes_permission, 'read-write');
  assert.equal(i.expires, 30);
  assert.match(i.name, /^superbash-.+/);
  assert.ok(!('reauth' in s.context));
  assert.ok(!/"password"\s*:/.test(JSON.stringify(s.context)), 'context に password の key が無い');
});

test('N-T08 形の合わない選択は failed（selection_invalid）。要求は無い', async (t) => {
  const fx = mk(t);
  const ctx = ok((await H.drive(fx, 'login')).login, 'input').context;
  const bad = {
    '大文字': { targetName: 'Fixture-Pkg' },
    '空': { targetName: '' },
    'scope で / を含む': { targetType: 'scope', targetName: '@fixture-scope/pkg' },
    'scope で @ が無い': { targetType: 'scope', targetName: 'fixture-scope' },
    'package で @scope だけ': { targetType: 'package', targetName: '@fixture-scope' },
    '候補に無い targetType': { targetType: 'org' },
    '候補に無い permission': { permission: 'read-only' },
    '候補に無い expires（45）': { expires: '45' },
    '候補に無い expires（365）': { expires: '365' },
    'targetName が無い': { targetName: undefined },
  };
  for (const [label, over] of Object.entries(bad)) {
    const r = await fx.run(H.input({ ...H.SELECTION, ...over }, ctx));
    failed(r, 'selection_invalid', label);
    assert.equal(r.status, 0, label);
    assert.deepEqual(r.requests, [], label);
  }
});

test('N-T09 発行: body の key、session token の認証、completed・target・credentials（6 章の型）', async (t) => {
  const fx = mk(t);
  const d = await H.drive(fx, 'issue');
  const s = ok(d.issue, 'completed');
  assert.deepEqual(paths(d.issue), [`POST registry.npmjs.org${TOKENS}`]);
  const q = d.issue.requests[0];
  assert.deepEqual(Object.keys(q.json).sort(), ['expires', 'name', 'packages', 'packages_and_scopes_permission', 'password']);
  assert.equal(q.json.password, FAKE.password);
  assert.deepEqual(q.json.packages, ['fixture-pkg']);
  assert.equal(q.json.packages_and_scopes_permission, 'read-write');
  assert.equal(q.json.expires, 30);
  assert.equal(q.headers.authorization, `Bearer ${FAKE.session}`);
  assert.ok(!('npm-otp' in q.headers));
  assert.deepEqual(Object.keys(s).sort(), ['credentials', 'kind', 'target']);
  assert.equal(s.target, 'fixture-pkg');
  const c = s.credentials;
  assert.deepEqual(Object.keys(c).sort(), ['expiresAt', 'expiresInDays', 'kind', 'permission', 'registry', 'targetName', 'targetType', 'token']);
  assert.deepEqual({ ...c, expiresAt: null }, { kind: 'granular', registry: H.REGISTRY, token: FAKE.gat, targetType: 'package', targetName: 'fixture-pkg', permission: 'read-write', expiresInDays: 30, expiresAt: null });
  assert.equal(typeof c.expiresAt, 'string');
  assert.equal(Date.parse(c.expiresAt), H.NOW_MS + 30 * H.DAY_MS);
  assert.ok(!JSON.stringify(c).includes(FAKE.password) && !JSON.stringify(c).includes(FAKE.session));

  // 期限は応答の値を使う（6 章）。scope 付きの package の名前・他の候補の日数も通る。
  const fx2 = mk(t);
  const at = iso(H.NOW_MS + 6 * H.DAY_MS + 3_600_000);
  fx2.r0.set({ tokens: res.issueOk({ expires: at }) });
  const d2 = await H.drive(fx2, 'issue', { selection: { ...H.SELECTION, targetName: '@fixture-scope/fixture-pkg', expires: '7' } });
  const s2 = ok(d2.issue, 'completed');
  assert.equal(d2.issue.requests[0].json.expires, 7);
  assert.equal(s2.target, '@fixture-scope/fixture-pkg');
  assert.equal(s2.credentials.expiresInDays, 7);
  assert.equal(Date.parse(s2.credentials.expiresAt), Date.parse(at));
});

test('N-T10 targetType: scope は packages の代わりに scopes。target は @scope', async (t) => {
  const fx = mk(t);
  const d = await H.drive(fx, 'issue', { selection: H.SCOPE_SELECTION });
  assert.deepEqual(ok(d.select, 'input').context.issue.scopes, ['@fixture-scope']);
  assert.ok(!('packages' in d.select.step.context.issue));
  const q = d.issue.requests[0];
  assert.deepEqual(Object.keys(q.json).sort(), ['expires', 'name', 'packages_and_scopes_permission', 'password', 'scopes']);
  assert.deepEqual(q.json.scopes, ['@fixture-scope']);
  const s = ok(d.issue, 'completed');
  assert.equal(s.target, '@fixture-scope');
  assert.equal(s.credentials.targetType, 'scope');
  assert.equal(s.credentials.targetName, '@fixture-scope');
});

test('N-T11 name は superbash-＋乱数。2 回の登録で違い、登録 ID・state・入力の値を含まない', async (t) => {
  const fx = mk(t);
  const names = [];
  for (let i = 0; i < 2; i++) {
    const d = await H.drive(fx, 'issue');
    ok(d.issue, 'completed');
    names.push(d.issue.requests[0].json.name);
  }
  assert.notEqual(names[0], names[1]);
  for (const n of names) {
    assert.match(n, /^superbash-.{4,}$/);
    for (const v of [FAKE.registrationId, FAKE.state, 'fixture-pkg', 'read-write', FAKE.password, FAKE.session, FAKE.loginId]) assert.ok(!n.includes(v), `name に ${v} を含まない`);
  }
});

test('N-T12 選択と違う対象・権限、項目の無い応答は failed。期限の無い応答は、要求の前の時刻＋日数', async (t) => {
  const bad = {
    '違う package': [res.issueOk({ packages: ['other-pkg'] }), 'issue_mismatch'],
    '余分な package': [res.issueOk({ packages: ['fixture-pkg', 'other-pkg'] }), 'issue_mismatch'],
    'package の代わりに scope': [res.issueOk({ packages: undefined, scopes: ['@fixture-scope'] }), 'issue_mismatch'],
    '違う権限': [res.issueOk({ packages_and_scopes_permission: 'read-only' }), 'issue_mismatch'],
    '対象・権限の項目が無い': [res.issueOk({ packages: undefined, packages_and_scopes_permission: undefined }), null],
    '権限の項目が無い': [res.issueOk({ packages_and_scopes_permission: undefined }), null],
    'token が無い': [res.issueOk({ token: undefined }), null],
  };
  for (const [label, [r0res, reason]] of Object.entries(bad)) {
    const fx = mk(t);
    fx.r0.set({ tokens: r0res });
    const d = await H.drive(fx, 'issue');
    failed(d.issue, reason, label);
    assert.equal(d.issue.status, 0, label);
    assert.equal(d.issue.requests.length, 1, `${label}: 発行は 1 回だけ（作っていない API を呼ばない）`);
  }
  // 期限を返さない: 発行の要求を送る前の時刻＋要求の日数（応答までに時計が 5 秒進む）。
  const fx = mk(t);
  fx.r0.set({
    tokens: (rec, r0) => {
      const r = res.issueOk({ expires: undefined })(rec, r0);
      r0.clock.ms += 5000;
      return r;
    },
  });
  const d = await H.drive(fx, 'issue');
  const c = ok(d.issue, 'completed').credentials;
  assert.equal(typeof c.expiresAt, 'string');
  assert.equal(Date.parse(c.expiresAt), H.NOW_MS + 30 * H.DAY_MS);
  // 期限として読めない値: 決められない時は failed（null・無期限を作らない）。
  for (const v of [null, 'never', '']) {
    const fx3 = mk(t);
    fx3.r0.set({ tokens: res.issueOk({ expires: v }) });
    const d3 = await H.drive(fx3, 'issue');
    const k = d3.issue.step && d3.issue.step.kind;
    if (k === 'completed') assert.equal(Date.parse(d3.issue.step.credentials.expiresAt), H.NOW_MS + 30 * H.DAY_MS, `expires ${JSON.stringify(v)}: 要求の前の時刻＋日数より長くしない`);
    else failed(d3.issue, null, `expires ${JSON.stringify(v)}`);
  }
});

test('N-T13 EOTP＋authUrl・doneUrl: interaction（authUrl・poll）。password は context.reauth の他に無い', async (t) => {
  const fx = mk(t);
  fx.r0.set({ tokens: res.eotp() });
  const d = await H.drive(fx, 'issue');
  const s = ok(d.issue, 'interaction');
  assert.equal(s.url, URLS.auth);
  assert.equal(s.wait.type, 'poll');
  assert.equal(s.context.phase, 'otp');
  assert.ok(JSON.stringify(s.context.reauth).includes(FAKE.password), 'password は context.reauth に在る');
  const c = structuredClone(s);
  delete c.context.reauth;
  assert.ok(!JSON.stringify(c).includes(FAKE.password));
  assert.ok(!H.outside(d.issue, ['context']).includes(URLS.authDone), '2FA の doneUrl は context の他に無い');
  assert.equal(d.issue.requests.length, 1);
});

test('5.5 2FA の authUrl・doneUrl の検査は 5.2 と同じ（公式の host の https の他は failed）', async (t) => {
  const cases = {
    'authUrl の host が違う': { authUrl: `https://evil.example/auth/cli/${FAKE.otpId}` },
    'authUrl が http': { authUrl: URLS.auth.replace('https:', 'http:') },
    'doneUrl の host が違う': { doneUrl: `https://evil.example/-/v1/done?authId=${FAKE.otpId}` },
    'doneUrl が http': { doneUrl: URLS.authDone.replace('https:', 'http:') },
  };
  for (const [label, over] of Object.entries(cases)) {
    const fx = mk(t);
    fx.r0.set({ tokens: res.eotp(over) });
    const d = await H.drive(fx, 'issue');
    failed(d.issue, 'url_invalid', label);
    assert.equal(d.issue.requests.length, 1, label);
  }
});

test('N-T14 2FA: 202 の間は pending。200 の後、同じ body＋npm-otp の再送が 1 回で completed。再び EOTP なら failed', async (t) => {
  const fx = mk(t);
  fx.r0.set({ tokens: [res.eotp(), res.issueOk()], otpDone: [res.pending(2), res.done(FAKE.otp)] });
  const d = await H.drive(fx, 'issue');
  const s4 = d.issue.requests[0];
  const w = await fx.run(H.poll(ok(d.issue, 'interaction').context));
  const p = ok(w, 'pending');
  assert.equal(p.retryAfterMs, 2000);
  assert.equal(p.context.phase, 'otp');
  assert.deepEqual(paths(w), ['GET registry.npmjs.org/-/v1/done']);
  assert.equal(w.requests[0].query.authId, FAKE.otpId);
  const fin = await fx.run(H.poll(p.context));
  const s = ok(fin, 'completed');
  assert.deepEqual(paths(fin), ['GET registry.npmjs.org/-/v1/done', `POST registry.npmjs.org${TOKENS}`]);
  const re = fin.requests[1];
  assert.deepEqual(re.json, s4.json, '再送の body は S4 と同じ');
  assert.equal(re.headers['npm-otp'], FAKE.otp);
  assert.equal(re.headers.authorization, `Bearer ${FAKE.session}`);
  assert.ok(!re.bodyText.includes(FAKE.otp), 'OTP を payload に入れない');
  assert.ok(!('context' in s));
  assert.equal(s.target, 'fixture-pkg');
  assert.equal(s.credentials.token, FAKE.gat);
  assert.ok(!JSON.stringify(s.credentials).includes(FAKE.password));

  // 再送が再び EOTP: failed。2FA をやり直さない。
  const fx2 = mk(t);
  fx2.r0.set({ tokens: res.eotp() });
  const d2 = await H.drive(fx2, 'otp');
  failed(d2.otp, 'otp_failed');
  assert.equal(d2.otp.status, 0);
  assert.deepEqual(paths(d2.otp), ['GET registry.npmjs.org/-/v1/done', `POST registry.npmjs.org${TOKENS}`]);

  // 2FA の doneUrl の失敗・token 無し: failed。再送しない。
  for (const [label, r0res] of [['500', res.status(500)], ['token 無し', res.done()], ['接続断', res.destroy()]]) {
    const fx3 = mk(t);
    fx3.r0.set({ tokens: [res.eotp(), res.issueOk()], otpDone: r0res });
    const d3 = await H.drive(fx3, 'otp');
    failed(d3.otp, null, label);
    assert.deepEqual(paths(d3.otp), ['GET registry.npmjs.org/-/v1/done'], label);
  }
});

test('N-T15 authUrl の無い EOTP は failed。OTP を入力する画面は返らない', async (t) => {
  const fx = mk(t);
  fx.r0.set({ tokens: res.eotpClassic() });
  const d = await H.drive(fx, 'issue');
  failed(d.issue, 'otp_unsupported');
  assert.equal(d.issue.status, 0);
  assert.equal(d.issue.requests.length, 1);
});

test('N-T16 401（password の誤り）は failed。password が応答・stderr に無く、Token の入力の画面は返らない', async (t) => {
  for (const [label, r0res] of [['401', res.unauthorized()], ['403', res.status(403)], ['500', res.status(500)], ['接続断', res.destroy()]]) {
    const fx = mk(t);
    fx.r0.set({ tokens: r0res });
    const d = await H.drive(fx, 'issue');
    failed(d.issue, 'issue_failed', label);
    assert.equal(d.issue.status, 0, label);
    assert.ok(!d.issue.stdout.includes(FAKE.password) && !d.issue.stderr.includes(FAKE.password), label);
    assert.equal(d.issue.requests.length, 1, `${label}: 別の取得方法へ切り替えない`);
  }
});

test('N-T17 表に無い event・知らない phase・欠けた context は failed。要求は無い', async (t) => {
  const fx = mk(t);
  fx.r0.set({ tokens: res.eotp() });
  const d = await H.drive(fx, 'issue');
  const login = d.begin.step.context;
  const select = d.login.step.context;
  const reauth = d.select.step.context;
  const otp = ok(d.issue, 'interaction').context;
  const cb = { type: 'callback', params: { code: 'fixture-code' } };
  const inSel = { type: 'input', values: { ...H.SELECTION } };
  const inPw = { type: 'input', values: { password: FAKE.password } };
  const strict = {
    'login に input': H.resume(inSel, login),
    'login に callback': H.resume(cb, login),
    'select に poll': H.poll(select),
    'select に callback': H.resume(cb, select),
    'reauth に poll': H.poll(reauth),
    'reauth に callback': H.resume(cb, reauth),
    'otp に input': H.resume(inPw, otp),
    'otp に callback': H.resume(cb, otp),
    '知らない phase': H.poll({ ...login, phase: 'bogus' }),
    'phase が無い': H.poll({ ...login, phase: undefined }),
    'login で doneUrl 等が欠けた context': H.poll({ phase: 'login' }),
    'select で session が欠けた context': H.resume(inSel, { phase: 'select' }),
    'reauth で issue が欠けた context': H.resume(inPw, { ...reauth, issue: undefined }),
    'reauth で session が欠けた context': H.resume(inPw, { ...reauth, session: undefined }),
    'otp で reauth が欠けた context': H.poll({ ...otp, reauth: undefined }),
    '空の context': H.poll({}),
  };
  for (const [label, reqIn] of Object.entries(strict)) {
    const r = await fx.run(reqIn);
    failed(r, null, label);
    assert.equal(r.status, 0, label);
    assert.deepEqual(r.requests, [], label);
  }
  // context そのものが無い・object で無い: failed（終了 code は問わない）。
  for (const [label, ctx] of [['null', null], ['文字列', 'login'], ['配列', []]]) {
    const r = await fx.run({ op: 'resume', event: { type: 'poll' }, context: ctx });
    failed(r, null, `context が ${label}`);
    assert.deepEqual(r.requests, [], label);
  }
  // 改ざんした context の doneUrl（公式の host で無い）へは要求しない。
  for (const [label, ctx] of [['login', login], ['otp', otp]]) {
    const evil = JSON.parse(JSON.stringify(ctx).split('https://registry.npmjs.org/-/v1/done').join('https://evil.example/-/v1/done'));
    assert.notDeepEqual(evil, ctx, `${label}: context に doneUrl が在る`);
    const r = await fx.run(H.poll(evil));
    failed(r, null, `${label} の doneUrl が公式で無い`);
    assert.deepEqual(r.requests, [], label);
  }
});

test('N-T18 検査に通る RegistrationRequest が無い: 要求は無い、context・credentials を出さない、終了 code は 0 で無い', async (t) => {
  const fx = mk(t);
  const bad = {
    'stdin 無し': undefined,
    '空': '',
    '改行だけ': '\n',
    'JSON で無い': 'not json\n',
    '別の object': '{"hello":1}\n',
    '配列': '[]\n',
    'null': 'null\n',
    '知らない op': JSON.stringify({ op: 'other', input: {}, context: { registrationId: FAKE.registrationId, state: FAKE.state } }) + '\n',
    'begin で context が無い': '{"op":"begin","input":{}}\n',
    'resume で event が無い': '{"op":"resume","context":{"phase":"login"}}\n',
    '通常の実行の引数の形（credentialRef）': '{"credentialRef":"npm","credentials":{}}\n',
  };
  for (const [label, text] of Object.entries(bad)) {
    const r = await fx.run(text);
    assert.notEqual(r.status, 0, `${label}: 終了 code`);
    assert.deepEqual(r.requests, [], label);
    assert.ok(!r.stdout.includes('"context"') && !r.stdout.includes('"credentials"'), `${label}: context・credentials を出さない`);
  }
});

test('N-T18 CLI の葉 npm credential register（子 process。接続は全て断って記録）', async (t) => {
  const fx = H.setup(t);
  // 前提: 葉が在り、begin で正規の registry だけへ要求しようとする（接続先の口が無い事の観測）。
  const b = await fx.runCli(H.begin());
  assert.equal(b.status, 0, b.stderr.slice(0, 300));
  failed(b, 'login_start_failed', 'CLI begin（接続を断った時）');
  assert.deepEqual(b.events, [{ kind: 'blocked-fetch', url: 'https://registry.npmjs.org/-/v1/login' }]);
  assert.deepEqual(b.files, []);
  for (const [label, text] of [['stdin 無し', undefined], ['空', ''], ['別の object', '{"hello":1}\n'], ['JSON で無い', 'x\n']]) {
    const r = audit(await fx.runCli(text), `CLI ${label}`);
    assert.equal(r.signal, null, label);
    assert.notEqual(r.status, 0, `${label}: 終了 code`);
    assert.ok(!r.stdout.includes('"context"') && !r.stdout.includes('"credentials"'), `${label}: context・credentials を出さない`);
  }
});

test('N-T19 全ての呼出しで、秘密は決めた置き場（5.6）の他に無く、file は作られない', async (t) => {
  // 上の各試験の呼出しは全て audit を通っている。ここでは、全ての置き場が実際に使われる経路を通して数える。
  const before = audited;
  const fx = mk(t);
  fx.r0.set({ loginDone: [res.pending(3), res.done(FAKE.session)], tokens: [res.eotp(), res.issueOk()], otpDone: [res.pending(1), res.done(FAKE.otp)] });
  const ctx1 = ok(await fx.run(H.begin()), 'interaction').context;
  const ctx2 = ok(await fx.run(H.poll(ctx1)), 'pending').context;
  const ctx3 = ok(await fx.run(H.poll(ctx2)), 'input').context;
  const ctx4 = ok(await fx.run(H.input({ ...H.SELECTION }, ctx3)), 'input').context;
  const ctx5 = ok(await fx.run(H.input({ password: FAKE.password }, ctx4)), 'interaction').context;
  const ctx6 = ok(await fx.run(H.poll(ctx5)), 'pending').context;
  const done = await fx.run(H.poll(ctx6));
  assert.equal(ok(done, 'completed').credentials.token, FAKE.gat);
  assert.equal(audited - before, 7);
  // 置き場が実際に使われた事（検査が空振りで無い事）。
  const all = fx.r0.requests;
  assert.ok(all.some((q) => q.bodyText.includes(FAKE.password)));
  assert.ok(all.some((q) => q.headers.authorization === `Bearer ${FAKE.session}`));
  assert.ok(all.some((q) => q.headers['npm-otp'] === FAKE.otp));
  assert.ok(all.every((q) => q.answered !== 'blocked' && q.host === 'registry.npmjs.org'));
  assert.ok(audited > 7, '他の試験の呼出しも audit を通っている');
});
