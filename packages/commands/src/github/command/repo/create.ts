import { defineCommand } from 'citty';
import { valuesOf } from '../../../lib/argv.ts';
import { repoCreate } from '../../lib/github.ts';
import { runLeaf } from '../../../lib/runtime.ts';

const args = {
  visibility: { type: "string", description: "公開範囲（public・private・internal）。省略時は private" },
  description: { type: "string", description: "repo の説明" },
  repo: { type: 'positional', required: true, description: "owner/name" },
} as const;

export const create = defineCommand({
  meta: { name: "create", description: "GitHub の REST API で GitHub の repo を作る。認証は登録済みの GitHub の資格情報（stdin の JSON）だけを使う。公開範囲の既定は private。" },
  args,
  async run({ args: parsed }) {
    const values = valuesOf(args, parsed);
    await runLeaf('github', (ctx) => repoCreate(values, ctx));
  },
});
