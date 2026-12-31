// gitea の資格情報 provider と、project scope からの token の参照（#43）。
// - token は scope × command の directory に、接続先（protocol と host）ごとの file で置く。
// - Superbash の server が渡す SUPERBASH_PROJECT_STATE がある時だけ使う（葉の token の出所は stdin の資格情報だけで、gitea.ts の prepare はこの印で分けない）。
// - 未登録・scope が未確定・型に合わない時は拒否する。git credential fill など host の既存認証へ fallback しない。

import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';

import {
  CredentialCore,
  CredentialError,
  ProjectScopeResolver,
  connectionFromEnv,
  writeAtomic,
  type CredentialContext,
  type CredentialProvider,
  type CredentialStatus,
} from '../../lib/credentials.ts';
import { EnvError } from '../../lib/errors.ts';

/** 保存の根を渡す env（絶対 path）。Superbash の server だけが決める。無い時は拒否し、XDG_STATE_HOME・HOME から自分で決めない。 */
export const CREDENTIAL_ROOT_ENV = 'SUPERBASH_CREDENTIAL_ROOT';
const COMMAND = 'gitea';
const TOKEN_ENV = 'GITEA_TOKEN';

type Env = Record<string, string | undefined>;
interface Target {
  protocol: string;
  host: string;
}

export function credentialRoot(env: Env): string {
  const explicit = env[CREDENTIAL_ROOT_ENV];
  if (explicit === undefined || explicit === '') throw new EnvError(`${CREDENTIAL_ROOT_ENV} が無い（保存先は server が決める。他の場所へ fallback しない）`);
  if (!path.isAbsolute(explicit)) throw new EnvError(`${CREDENTIAL_ROOT_ENV} は絶対 path で渡す`);
  return explicit;
}

/** 接続先（protocol と host）ごとの provider。入力は token だけ。 */
export function giteaProvider(target: Target): CredentialProvider {
  const name = crypto.createHash('sha256').update(`${target.protocol}://${target.host}`).digest('hex').slice(0, 32) + '.json';
  const file = (ctx: CredentialContext) => path.join(ctx.scopeDir, name);
  // 無い時は undefined、壊れている時は null。
  const read = (ctx: CredentialContext): { token: string } | null | undefined => {
    let text: string;
    try {
      text = fs.readFileSync(file(ctx), 'utf8');
    } catch (e: any) {
      if (e?.code === 'ENOENT') return undefined;
      return null;
    }
    try {
      const v = JSON.parse(text);
      return v && typeof v.token === 'string' && v.token !== '' ? { token: v.token } : null;
    } catch {
      return null;
    }
  };
  const status = async (ctx: CredentialContext): Promise<CredentialStatus> => {
    const v = read(ctx);
    if (v === undefined) return { state: 'unset', source: 'none' };
    if (v === null) return { state: 'invalid', source: 'registered', detail: '保存した内容を読めない' };
    return { state: 'ready', source: 'registered', fields: { token: 'set' } };
  };
  return {
    manifest: { command: COMMAND, version: 1, form: { fields: [{ name: 'token', type: 'password' }] } },
    status,
    async register(ctx, input) {
      writeAtomic(file(ctx), JSON.stringify({ token: input.token }));
      return status(ctx);
    },
    async resolve(ctx) {
      const v = read(ctx);
      if (!v) throw new CredentialError('handler_failed', `${COMMAND}: 保存した内容を読めない`);
      return { env: { [TOKEN_ENV]: v.token } };
    },
  };
}

function core(target: Target, env: Env): CredentialCore {
  return new CredentialCore({ root: credentialRoot(env), providers: { [COMMAND]: giteaProvider(target) }, resolver: new ProjectScopeResolver() });
}

/** env が示す project scope に、接続先の token を登録する。 */
export async function registerProjectToken(target: Target, env: Env, token: string): Promise<CredentialStatus> {
  return core(target, env).register(connectionFromEnv(env), COMMAND, { token });
}

/** env が示す project scope に登録した token を返す。使えない時は EnvError（他の認証へ fallback しない）。 */
export async function projectToken(target: Target, ctx: { env: Env; addSecret(v: unknown): void }): Promise<string> {
  try {
    const use = await core(target, ctx.env).resolve(connectionFromEnv(ctx.env), COMMAND, COMMAND);
    const token = use.env?.[TOKEN_ENV];
    if (typeof token !== 'string' || token === '') throw new CredentialError('handler_failed', `${COMMAND}: token が空`);
    ctx.addSecret(token);
    return token;
  } catch (e) {
    if (e instanceof CredentialError) throw new EnvError(`project の資格情報で ${target.host} の token が取れない（${e.code}）: ${e.message}`);
    throw e;
  }
}
