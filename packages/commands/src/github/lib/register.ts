// github の資格情報の登録の葉の入口（#46）。登録専用プロトコル（docs/specs/credential-interface.md 5.4）だけを受ける。
// - stdin の 1 行の JSON（RegistrationRequest）を読み、stdout へ 1 行の JSON（RegistrationStep）を返す。
// - stdin に検査に通る RegistrationRequest が無い時は、context・credentials を出さずに使い方の誤りで終わる（通常の実行との境界）。
// - 保存・配置をしない。引数・env・file から値を受けない。token・PAT の入力を受けない。
// - App の設定は持たない。初回は GitHub App Manifest flow で作り、再認可は要求の existing.registration.app だけから受ける。
// - completed の credentials は Server へ渡す値なので、stdout では伏せない。stderr と誤りの message には値を出さない。

import { EXIT, UsageError } from '../../lib/errors.ts';
import { readStdinText } from '../../lib/stdin.ts';
import { handleRegistration, isRegistrationRequest, type Deps, type Endpoints, type Step } from './registration.ts';

/**
 * 公式の GitHub の宛先（provider 固有の固定 URL）。葉の本番の経路だけが既定として使う。
 * 設定・env・引数からは受けない。URL の定数はこの行と下の MANIFEST_HOME の 2 か所だけに置く（この行は tests/static.test.js の狭い例外の対象）。
 */
export const GITHUB_ENDPOINTS: Endpoints = { web: 'https://github.com', api: 'https://api.github.com' };
/**
 * manifest の url 欄の既定値（仕様 5 章。Superbash の公開 repo。Sam の判断 bb-3iv3ii で固定）。
 * endpoints で home を渡さない時も、web の基点ではなくこの値を使う。上の GITHUB_ENDPOINTS の行は #103 の static の例外と同じ字面のまま保つので、別の定数に分ける。
 */
export const MANIFEST_HOME = 'https://github.com/agent-hand/superbash';

/**
 * 対象の一覧の取得に使う製品の GitHub App の client_id（公開の値。App は Organization agent-hand の所有。ADR 0006）。
 * client secret・private key は作らず、ここにも他の所にも置かない。
 * App をまだ作っていないので値が無い。無い間は一覧を出さず、従来の入力（機能と所有者の名前）で始める。
 */
export const LOOKUP_CLIENT_ID: string | undefined = undefined;

export interface RegistrationOptions {
  /** GitHub の宛先の基点（web・api）。 */
  endpoints?: Endpoints;
  now?: () => number;
  fetch?: typeof fetch;
  random?: () => Buffer;
  addSecret?: (v: unknown) => void;
  lookupClientId?: string;
}

const isObject = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);

/**
 * 登録の関数の組を作る（共通 I/F の名前: beginRegistration・completeRegistration）。
 * 宛先は endpoints、時刻は now で外から受ける。
 */
export function createGithubRegistration(opts: RegistrationOptions) {
  const deps: Deps = {
    ...(opts.endpoints ? { endpoints: opts.endpoints } : {}),
    ...(opts.now ? { now: opts.now } : {}),
    ...(opts.fetch ? { fetch: opts.fetch } : {}),
    ...(opts.random ? { random: opts.random } : {}),
    ...(opts.addSecret ? { addSecret: opts.addSecret } : {}),
    ...(opts.lookupClientId ? { lookupClientId: opts.lookupClientId } : {}),
  };
  return {
    /**
     * 順 1。start は共通側が渡す開始の情報（registrationId・state・callbackUrl）。
     * 第 3 引数は要求の existing（在る時だけ渡す。渡した時は値が何であっても「existing が在る」扱い）。
     */
    beginRegistration(input: unknown, start: unknown, ...existing: [unknown?]): Promise<Step> {
      return handleRegistration({ op: 'begin', input, context: start, ...(existing.length > 0 ? { existing: existing[0] } : {}) }, deps);
    },
    /** 順 2 以降。req は { op: 'resume', event, context, start }。 */
    completeRegistration(req: unknown): Promise<Step> {
      return handleRegistration({ ...(isObject(req) ? req : {}), op: 'resume' }, deps);
    },
  };
}

export interface RegisterIo {
  addSecret(v: unknown): void;
  readInput?: () => Promise<string>;
  endpoints?: Endpoints;
  fetch?: typeof fetch;
  now?: () => number;
  random?: () => Buffer;
  /** 合成 fixture 用。本番の入口は渡さない。 */
  lookupClientId?: string;
}

/** stdin の内容から要求を取り出す。誤りの message に入力の内容は入れない。 */
export function requestOf(text: string): Record<string, unknown> {
  const raw = text.replace(/\r?\n$/, '');
  if (raw === '' || /[\r\n]/.test(raw)) throw new UsageError('stdin は 1 行の JSON（登録の要求）で渡す');
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    throw new UsageError('stdin が JSON の形でない');
  }
  if (!isRegistrationRequest(parsed)) throw new UsageError('stdin の JSON が登録の要求の形でない');
  return parsed;
}

export async function credentialRegister(io: RegisterIo): Promise<{ exitCode: number; step: Step }> {
  const text = await (io.readInput ?? (() => readStdinText()))();
  const req = requestOf(text);
  const lookupClientId = io.lookupClientId ?? LOOKUP_CLIENT_ID;
  const reg = createGithubRegistration({
    addSecret: io.addSecret,
    ...(lookupClientId ? { lookupClientId } : {}),
    // endpoints の注入は合成 fixture 用。home を渡さない注入でも、manifest の url は既定値にする。
    endpoints: { home: MANIFEST_HOME, ...(io.endpoints ?? GITHUB_ENDPOINTS) },
    ...(io.fetch ? { fetch: io.fetch } : {}),
    ...(io.now ? { now: io.now } : {}),
    ...(io.random ? { random: io.random } : {}),
  });
  let step: Step;
  if (req.op !== 'begin') step = await reg.completeRegistration(req);
  else if (Object.hasOwn(req, 'existing')) step = await reg.beginRegistration(req.input, req.context, req.existing);
  else step = await reg.beginRegistration(req.input, req.context);
  return { exitCode: EXIT.OK, step };
}
