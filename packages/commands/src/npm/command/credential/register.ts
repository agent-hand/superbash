import { defineCommand } from 'citty';
import { credentialRegister } from '../../lib/register.ts';
import { addSecret, stderr } from '../../../lib/runtime.ts';

const args = {
  stdinJson: { type: "boolean", description: "stdin を 1 行の JSON（RegistrationRequest）として読む（登録専用プロトコルの形。付けなくても同じ）" },
} as const;

export const register = defineCommand({
  meta: { name: "register", description: "npmjs.com の Granular Access Token を発行して登録の結果として返す、登録専用の command（Superbash の server が登録の時だけ起こす）。stdin の 1 行の JSON（RegistrationRequest）を受け、1 行の JSON（RegistrationStep）を stdout に返す。接続先は正規の registry に固定で、host の npm の設定・env の token は読まない。資格情報の保存はしない。stdin が RegistrationRequest で無い時は、registry へ要求せず終了 code 2 で終わる。" },
  args,
  async run() {
    // runLeaf は使わない: 応答は 1 行の JSON で、credentials・context の値を伏せずに server へ返す（登録専用プロトコル）。
    const { exitCode, result } = await credentialRegister({}, { stderr, addSecret });
    process.stdout.write(JSON.stringify(result) + '\n');
    process.exitCode = exitCode;
  },
});
