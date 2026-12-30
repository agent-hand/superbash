// 資格情報の共通契約（#43）の fixture の test。実鍵・実接続・host の既存認証は使わない。
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import {
  CredentialCore,
  CredentialError,
  FixtureScopeResolver,
  ProjectScopeResolver,
  PROJECT_ENV,
  PROJECT_HEADER,
  PROJECT_STATE_ENV,
  UnboundScopeResolver,
  connectionFromEnv,
  writeAtomic,
  type CredentialContext,
  type CredentialProvider,
  type CredentialStatus,
} from './credentials.ts';

const TOKEN_A = 'fixture-token-AAAAAAAAAAAAAAAA';
const TOKEN_B = 'fixture-token-BBBBBBBBBBBBBBBB';

function tmpRoot(): string {
  return fs.mkdtempSync(path.join(os.tmpdir(), 'sb-cred-test-'));
}

/** 合成 command。token を scopeDir の file に置き、env で返す。 */
function synth(command = 'synth'): CredentialProvider {
  const file = (ctx: CredentialContext) => path.join(ctx.scopeDir, 'cred.json');
  const read = (ctx: CredentialContext) => (fs.existsSync(file(ctx)) ? JSON.parse(fs.readFileSync(file(ctx), 'utf8')) : null);
  const status = async (ctx: CredentialContext): Promise<CredentialStatus> => {
    const v = read(ctx);
    if (!v) return { state: 'unset', source: 'none' };
    if (typeof v.expiresAt === 'number' && ctx.now() >= v.expiresAt) return { state: 'expired', source: 'registered' };
    return { state: 'ready', source: 'registered', fields: { token: 'set' } };
  };
  return {
    manifest: {
      command,
      version: 1,
      form: {
        fields: [
          { name: 'token', type: 'password' },
          { name: 'ttl', type: 'text', required: false, maxLength: 8 },
        ],
      },
    },
    status,
    async register(ctx, input) {
      const expiresAt = input.ttl ? ctx.now() + Number(input.ttl) : undefined;
      writeAtomic(file(ctx), JSON.stringify({ token: input.token, expiresAt }));
      return status(ctx);
    },
    async resolve(ctx) {
      return { env: { SYNTH_TOKEN: read(ctx).token } };
    },
  };
}

async function code(p: Promise<unknown>): Promise<string> {
  try {
    await p;
  } catch (e) {
    assert.ok(e instanceof CredentialError, `CredentialError で無い: ${e}`);
    return e.code;
  }
  assert.fail('拒否されなかった');
}

const conn = (project?: string | string[]) => ({ id: 'c', projectHeader: project === undefined ? undefined : Array.isArray(project) ? project : [project] });

function projectCore(root = tmpRoot(), now?: () => number) {
  return new CredentialCore({ root, providers: { synth: synth(), other: synth('other') }, resolver: new ProjectScopeResolver(), now });
}

test('ProjectScopeResolver: header が無ければ scope_unbound', async () => {
  const r = new ProjectScopeResolver();
  assert.equal(await code(r.resolve({ id: 'c' })), 'scope_unbound');
  assert.equal(await code(r.resolve({ id: 'c', projectHeader: [] })), 'scope_unbound');
});

test('ProjectScopeResolver: 複数・空・型に合わない値は scope_invalid。文面に値を入れない', async () => {
  const r = new ProjectScopeResolver();
  const bad: unknown[] = [['a', 'b'], ['a', 'a'], [''], [' a'], ['a '], ['a b'], ['../x'], ['a/b'], ['.a'], ['-a'], ['_a'], ['a'.repeat(65)], ['あ'], ['a\nb'], [1], 'a'];
  for (const v of bad) {
    assert.equal(await code(r.resolve({ id: 'c', projectHeader: v as string[] })), 'scope_invalid', JSON.stringify(v));
  }
  const marker = 'leak-marker-value/..';
  try {
    await r.resolve({ id: 'c', projectHeader: [marker] });
    assert.fail('拒否されなかった');
  } catch (e: any) {
    assert.equal(e.code, 'scope_invalid');
    assert.ok(!e.message.includes(marker));
    assert.ok(e.message.includes(PROJECT_HEADER));
  }
});

test('ProjectScopeResolver: 正しい値は project:<名前>。大文字小文字を区別する', async () => {
  const r = new ProjectScopeResolver();
  assert.equal(await r.resolve(conn('proj-a')), 'project:proj-a');
  assert.equal(await r.resolve(conn('A.b_c-1')), 'project:A.b_c-1');
  assert.equal(await r.resolve(conn('a'.repeat(64))), `project:${'a'.repeat(64)}`);
  assert.notEqual(await r.resolve(conn('Proj')), await r.resolve(conn('proj')));
});

test('既定の resolver は全ての接続を scope_unbound で拒否する', async () => {
  const core = new CredentialCore({ root: tmpRoot(), providers: { synth: synth() } });
  assert.equal(await code(core.status(conn('proj-a'), 'synth')), 'scope_unbound');
  assert.equal(await code(core.register(conn('proj-a'), 'synth', { token: TOKEN_A })), 'scope_unbound');
  assert.equal(await code(core.resolve(conn('proj-a'), 'synth', 'synth')), 'scope_unbound');
  assert.equal(await code(new UnboundScopeResolver().resolve()), 'scope_unbound');
});

test('header が無い・不正な接続は status・register・resolve とも拒否し、何も保存しない', async () => {
  const root = tmpRoot();
  const core = projectCore(root);
  for (const [c, want] of [[conn(), 'scope_unbound'], [conn(['a', 'b']), 'scope_invalid'], [conn('../x'), 'scope_invalid']] as const) {
    assert.equal(await code(core.status(c, 'synth')), want);
    assert.equal(await code(core.register(c, 'synth', { token: TOKEN_A })), want);
    assert.equal(await code(core.resolve(c, 'synth', 'synth')), want);
  }
  assert.deepEqual(fs.readdirSync(root), []);
});

test('未登録は not_registered（host の環境変数へ fallback しない）', async () => {
  const core = projectCore();
  process.env.SYNTH_TOKEN = 'host-env-value-should-not-be-used';
  try {
    assert.deepEqual(await core.status(conn('proj-a'), 'synth'), { state: 'unset', source: 'none' });
    assert.equal(await code(core.resolve(conn('proj-a'), 'synth', 'synth')), 'not_registered');
  } finally {
    delete process.env.SYNTH_TOKEN;
  }
});

test('同じ project 名は共有、異なる project 名は分離', async () => {
  const core = projectCore();
  const st = await core.register(conn('proj-a'), 'synth', { token: TOKEN_A });
  assert.equal(st.state, 'ready');
  assert.equal(st.source, 'registered');
  // 別の接続 id でも、同じ project 名なら同じ資格情報
  assert.deepEqual((await core.resolve({ id: 'another', projectHeader: ['proj-a'] }, 'synth', 'synth')).env, { SYNTH_TOKEN: TOKEN_A });
  // 異なる project 名・大文字小文字違いからは見えない
  assert.equal(await code(core.resolve(conn('proj-b'), 'synth', 'synth')), 'not_registered');
  assert.equal(await code(core.resolve(conn('Proj-a'), 'synth', 'synth')), 'not_registered');
  await core.register(conn('proj-b'), 'synth', { token: TOKEN_B });
  assert.deepEqual((await core.resolve(conn('proj-a'), 'synth', 'synth')).env, { SYNTH_TOKEN: TOKEN_A });
  assert.deepEqual((await core.resolve(conn('proj-b'), 'synth', 'synth')).env, { SYNTH_TOKEN: TOKEN_B });
});

test('許可外の command・他の command からの参照は target_not_allowed', async () => {
  const core = projectCore();
  await core.register(conn('proj-a'), 'synth', { token: TOKEN_A });
  assert.equal(await code(core.status(conn('proj-a'), 'unknown')), 'target_not_allowed');
  assert.equal(await code(core.register(conn('proj-a'), '../synth', { token: TOKEN_A })), 'target_not_allowed');
  assert.equal(await code(core.resolve(conn('proj-a'), 'synth', 'other')), 'target_not_allowed');
  // 同じ project でも command が違えば保存先は別
  assert.equal(await code(core.resolve(conn('proj-a'), 'other', 'other')), 'not_registered');
});

test('検証に通らない入力は invalid_input。文面に値を入れない', async () => {
  const core = projectCore();
  const c = conn('proj-a');
  const bad: unknown[] = [null, 'x', [], {}, { token: '' }, { token: 1 }, { token: TOKEN_A, extra: 'x' }, { token: `${TOKEN_A}\nx` }, { token: 'x'.repeat(4097) }, { token: TOKEN_A, ttl: '123456789' }];
  for (const v of bad) assert.equal(await code(core.register(c, 'synth', v)), 'invalid_input', JSON.stringify(v).slice(0, 40));
  try {
    await core.register(c, 'synth', { token: `${TOKEN_A}\nx` });
    assert.fail('拒否されなかった');
  } catch (e: any) {
    assert.ok(!e.message.includes(TOKEN_A));
  }
  assert.equal(await code(core.resolve(c, 'synth', 'synth')), 'not_registered');
});

test('型 file の入力は受けない', async () => {
  const p = synth('filey');
  p.manifest.form = { fields: [{ name: 'cert', type: 'file' }] };
  const core = new CredentialCore({ root: tmpRoot(), providers: { filey: p }, resolver: new ProjectScopeResolver() });
  assert.equal(await code(core.register(conn('proj-a'), 'filey', { cert: 'AAAA' })), 'invalid_input');
});

test('期限切れは expired', async () => {
  let t = 1000;
  const core = projectCore(tmpRoot(), () => t);
  await core.register(conn('proj-a'), 'synth', { token: TOKEN_A, ttl: '500' });
  assert.deepEqual((await core.resolve(conn('proj-a'), 'synth', 'synth')).env, { SYNTH_TOKEN: TOKEN_A });
  t = 1500;
  assert.equal((await core.status(conn('proj-a'), 'synth')).state, 'expired');
  assert.equal(await code(core.resolve(conn('proj-a'), 'synth', 'synth')), 'expired');
});

test('秘密は status・error に出ない', async () => {
  const leaky = synth('leaky');
  const base = leaky.register;
  leaky.register = async (ctx, input) => {
    if (input.ttl === 'throw') throw new Error(`upstream said: ${input.token}`);
    const st = await base(ctx, input);
    return { ...st, detail: `saved ${input.token}` };
  };
  const core = new CredentialCore({ root: tmpRoot(), providers: { leaky }, resolver: new ProjectScopeResolver() });
  const st = await core.register(conn('proj-a'), 'leaky', { token: TOKEN_A });
  assert.ok(!JSON.stringify(st).includes(TOKEN_A), JSON.stringify(st));
  try {
    await core.register(conn('proj-a'), 'leaky', { token: TOKEN_B, ttl: 'throw' });
    assert.fail('拒否されなかった');
  } catch (e: any) {
    assert.equal(e.code, 'handler_failed');
    assert.ok(!e.message.includes(TOKEN_B), e.message);
    assert.equal(e.cause, undefined);
  }
  await core.resolve(conn('proj-a'), 'leaky', 'leaky');
  assert.ok(!core.redact(`x ${TOKEN_A} y`).includes(TOKEN_A));
});

test('保存先: project 名を path に使わず、directory は 0700・file は 0600', async () => {
  const root = tmpRoot();
  const core = projectCore(root);
  await core.register(conn('Proj-Name.1'), 'synth', { token: TOKEN_A });
  const keys = fs.readdirSync(root);
  assert.equal(keys.length, 1);
  assert.match(keys[0], /^[0-9a-f]{32}$/);
  const dir = path.join(root, keys[0], 'synth');
  assert.equal(fs.statSync(path.join(root, keys[0])).mode & 0o777, 0o700);
  assert.equal(fs.statSync(dir).mode & 0o777, 0o700);
  assert.deepEqual(fs.readdirSync(dir), ['cred.json']);
  assert.equal(fs.statSync(path.join(dir, 'cred.json')).mode & 0o777, 0o600);
});

test('FixtureScopeResolver: 対応に無い接続は scope_unbound', async () => {
  const r = new FixtureScopeResolver({ c1: 's1' });
  assert.equal(await r.resolve({ id: 'c1' }), 's1');
  assert.equal(await code(r.resolve({ id: 'c2' })), 'scope_unbound');
});

test('provider の名前が manifest と合わなければ作れない', () => {
  assert.throws(() => new CredentialCore({ root: tmpRoot(), providers: { wrong: synth() } }), TypeError);
  assert.throws(() => new CredentialCore({ root: tmpRoot(), providers: { 'Bad/Name': synth('Bad/Name') } }), TypeError);
});

test('connectionFromEnv: server が渡した env の状態から接続を組む', async () => {
  const core = projectCore();
  assert.equal(PROJECT_ENV, 'SUPERBASH_PROJECT');
  assert.equal(PROJECT_STATE_ENV, 'SUPERBASH_PROJECT_STATE');

  const ok = connectionFromEnv({ SUPERBASH_PROJECT_STATE: 'valid', SUPERBASH_PROJECT: 'proj-a' });
  assert.deepEqual(ok.projectHeader, ['proj-a']);
  assert.equal((await core.status(ok, 'synth')).state, 'unset');

  // header 無し・Superbash の外で起動: scope_unbound
  assert.equal(await code(core.status(connectionFromEnv({}), 'synth')), 'scope_unbound');
  assert.equal(await code(core.status(connectionFromEnv({ SUPERBASH_PROJECT_STATE: 'missing' }), 'synth')), 'scope_unbound');
  // 状態が valid で無い時は、継いだ値を読まない
  assert.equal(await code(core.status(connectionFromEnv({ SUPERBASH_PROJECT: 'proj-a' }), 'synth')), 'scope_unbound');
  assert.equal(await code(core.status(connectionFromEnv({ SUPERBASH_PROJECT_STATE: 'missing', SUPERBASH_PROJECT: 'proj-a' }), 'synth')), 'scope_unbound');
  assert.equal(await code(core.status(connectionFromEnv({ SUPERBASH_PROJECT_STATE: 'invalid', SUPERBASH_PROJECT: 'proj-a' }), 'synth')), 'scope_invalid');

  // 不正・不明な状態・値の欠け・型に合わない値: scope_invalid
  assert.equal(await code(core.status(connectionFromEnv({ SUPERBASH_PROJECT_STATE: 'invalid' }), 'synth')), 'scope_invalid');
  assert.equal(await code(core.status(connectionFromEnv({ SUPERBASH_PROJECT_STATE: 'other', SUPERBASH_PROJECT: 'proj-a' }), 'synth')), 'scope_invalid');
  assert.equal(await code(core.status(connectionFromEnv({ SUPERBASH_PROJECT_STATE: 'valid' }), 'synth')), 'scope_invalid');
  assert.equal(await code(core.status(connectionFromEnv({ SUPERBASH_PROJECT_STATE: 'valid', SUPERBASH_PROJECT: '../x' }), 'synth')), 'scope_invalid');
});

test('connectionFromEnv: 同じ project 名は共有、異なる project 名は分離', async () => {
  const core = projectCore();
  const a = connectionFromEnv({ SUPERBASH_PROJECT_STATE: 'valid', SUPERBASH_PROJECT: 'proj-a' });
  const a2 = connectionFromEnv({ SUPERBASH_PROJECT_STATE: 'valid', SUPERBASH_PROJECT: 'proj-a' }, 'other-id');
  const b = connectionFromEnv({ SUPERBASH_PROJECT_STATE: 'valid', SUPERBASH_PROJECT: 'proj-b' });
  assert.equal((await core.register(a, 'synth', { token: TOKEN_A })).state, 'ready');
  assert.equal((await core.status(a2, 'synth')).state, 'ready');
  assert.equal((await core.status(b, 'synth')).state, 'unset');
  assert.equal(await code(core.resolve(b, 'synth', 'synth')), 'not_registered');
});
