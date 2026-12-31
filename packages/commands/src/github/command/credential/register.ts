import { defineCommand } from 'citty';
import { credentialRegister } from '../../lib/register.ts';
import { addSecret } from '../../../lib/runtime.ts';

export const register = defineCommand({
  meta: { name: "register", description: "GitHub App の接続を登録する処理の 1 段を進める（登録専用。保存はしない）。要求は stdin の 1 行の JSON で受け、次の段を stdout の 1 行の JSON で返す。token・PAT の入力は受けない。host の認証は使わない。" },
  args: {},
  async run() {
    const { exitCode, step } = await credentialRegister({ addSecret });
    // completed の credentials は Server へ渡す値。伏せずに 1 行で出す（runLeaf・writeJson は使わない）。
    process.stdout.write(JSON.stringify(step) + '\n');
    process.exitCode = exitCode;
  },
});
