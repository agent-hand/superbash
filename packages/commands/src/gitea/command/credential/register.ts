import { defineCommand } from 'citty';
import { valuesOf } from '../../../lib/argv.ts';
import { credentialRegister } from '../../lib/register.ts';
import { runLeaf } from '../../../lib/runtime.ts';

const args = {
  url: { type: "string", description: "Gitea の URL（必須。http か https。認証情報を入れない）。protocol と host が登録の接続先になる" },
  stdinJson: { type: "boolean", description: "stdin を 1 行の JSON（{ url, token }）として読む（登録画面の送信の形）。この時は --url を付けない" },
} as const;

export const register = defineCommand({
  meta: { name: "register", description: "Gitea の token を project scope の資格情報に登録する（保存だけ。Gitea の API は呼ばない）。token は stdin で受け、argv・env・出力に載せない。保存先と project は Superbash の server が渡す env で決まり、無い時・型に合わない時は拒否する。" },
  args,
  async run({ args: parsed }) {
    const values = valuesOf(args, parsed);
    await runLeaf('gitea', (ctx) => credentialRegister(values, ctx));
  },
});
