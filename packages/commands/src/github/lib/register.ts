// github の資格情報の登録の葉の入口（#46）。登録専用プロトコル（docs/specs/credential-interface.md 5.4）だけを受ける。
// - stdin の 1 行の JSON（RegistrationRequest）を読み、stdout へ 1 行の JSON（RegistrationStep）を返す。
// - stdin に検査に通る RegistrationRequest が無い時は、context・credentials を出さずに使い方の誤りで終わる（通常の実行との境界）。
// - 保存・配置をしない。引数・env から値を受けない。token・PAT の入力を受けない。
// - completed の credentials は Server へ渡す値なので、stdout では伏せない。stderr と誤りの message には値を出さない。

import { EXIT, UsageError } from '../../lib/errors.ts';
import { readStdinText } from '../../lib/stdin.ts';
import { handleRegistration, isRegistrationRequest, type AppConfigResolver, type Step } from './registration.ts';

/**
 * App の設定の既定の resolver。本番の値の置き場は未確定（個別仕様 10.1 GQ-4）なので、設定なしを返す。
 * この時 begin は failed（app_config_missing）になる。他の取得方法（env・host の認証）へ fallback しない。
 */
export const unsetAppConfig: AppConfigResolver = () => undefined;

export interface RegisterIo {
  addSecret(v: unknown): void;
  readInput?: () => Promise<string>;
  resolveAppConfig?: AppConfigResolver;
  fetch?: typeof fetch;
  now?: () => number;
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
  const step = await handleRegistration(req, {
    resolveAppConfig: io.resolveAppConfig ?? unsetAppConfig,
    addSecret: io.addSecret,
    ...(io.fetch ? { fetch: io.fetch } : {}),
    ...(io.now ? { now: io.now } : {}),
  });
  return { exitCode: EXIT.OK, step };
}
