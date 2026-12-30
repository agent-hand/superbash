import { defineCommand } from 'citty';
import { valuesOf } from '../../../lib/argv.ts';
import { EXIT, UsageError } from '../../../lib/errors.ts';
import { addSecret } from '../../../lib/runtime.ts';
import { readStdinText } from '../../../lib/stdin.ts';
import { clientConfigResolver } from '../../lib/client-config.ts';
import { handleRegistration, isRegistrationRequest } from '../../lib/registration.ts';

const args = {
  stdinJson: { type: "boolean", description: "stdin を 1 行の JSON（登録の要求。op は begin か resume）として読む（必須）" },
} as const;

// 登録の葉（#45）。stdin の 1 行の JSON（RegistrationRequest）を受け、stdout に 1 行の JSON（RegistrationStep）を返す。
// - 出力は runLeaf を通さない（伏せ・整形をしない。completed の credentials は Server だけが受ける）。
// - 要求の形でない stdin では、stdout に何も出さず使い方の誤り（終了 code 2）で終わる。
// - 保存・配置はしない。
export const register = defineCommand({
  meta: { name: "register", description: "Gitea の資格情報の登録の 1 step を進める（Superbash の server の登録の経路だけが使う）。stdin の 1 行の JSON（登録の要求）を受け、stdout に 1 行の JSON（次の step）を返す。token の手入力は受けない。保存・配置はしない。" },
  args,
  async run({ args: parsed }) {
    const values = valuesOf(args, parsed);
    if (values.stdinJson !== true) throw new UsageError('--stdin-json が要る（登録の要求は stdin の 1 行の JSON で受ける）');
    const raw = (await readStdinText()).replace(/\r?\n$/, '');
    if (raw === '' || /[\r\n]/.test(raw)) throw new UsageError('stdin が 1 行の JSON でない');
    let req: unknown;
    try {
      req = JSON.parse(raw);
    } catch {
      throw new UsageError('stdin が 1 行の JSON でない');
    }
    if (!isRegistrationRequest(req)) throw new UsageError('stdin が登録の要求の形でない');
    const resolve = clientConfigResolver(process.env);
    const step = await handleRegistration(req, {
      resolveClientConfig: async (instance) => {
        const config = await resolve(instance);
        if (config?.client_secret) addSecret(config.client_secret);
        return config;
      },
      addSecret,
    });
    process.stdout.write(JSON.stringify(step) + '\n');
    process.exitCode = EXIT.OK;
  },
});
