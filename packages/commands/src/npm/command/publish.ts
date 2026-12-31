import { defineCommand } from 'citty';
import { valuesOf } from '../../lib/argv.ts';
import { publishPackage } from '../lib/npm.ts';
import { runLeaf } from '../../lib/runtime.ts';

const args = {
  registry: { type: "string", description: "publish する registry の URL（http か https。認証情報を入れない）。省略時の宛先は登録した registry。結果の registry は、付けた値か null" },
  tag: { type: "string", description: "dist-tag。省略時は package.json の publishConfig.tag、それも無ければ送る値は latest。結果の tag は、付けた値か null" },
  access: { type: "string", description: "public か restricted。省略時は package.json の publishConfig.access、それも無ければ送らない。結果の access は、付けた値か null" },
  dryRun: { type: "boolean", description: "実際には出さず、登録先へ届くかだけ確かめる（送信しない）" },
  target: { type: 'positional', required: true, description: "publish する tarball（.tgz・.tar.gz）か package の dir。相対 path は起動した cwd から" },
} as const;

export const publish = defineCommand({
  meta: { name: "publish", description: "指定の tarball か dir を registry に publish する。認証は Superbash に登録済みの資格情報だけを使い、host の設定（.npmrc・npm の設定・env の認証と proxy）は読まない。npm の CLI は起こさない。宛先は登録した registry で、--registry と package の publishConfig.registry は登録先と一致する時だけ通し、違えば publish しない。dir は、lifecycle の hook（prepublishOnly・prepack・prepare・postpack・publish・postpublish）のどれかが空で無いか bundleDependencies が空で無い時は断るので、完成した tarball を渡す。publish（dry-run 含む）の前に、登録先に短い上限（10 秒・retry 無し）で届くか確かめ、届かなければ publish せずすぐ ok:false（終了 code 1）を返す（launchd 常駐の process は macOS のローカルネットワーク制限で届かない事がある）。出力の pingSkipped は常に false。dry-run は届く事だけを確かめ、認証を保証しない。実際に公開されるので、dry-run で確かめてから使う。長くなりうるので run_in_background で呼ぶ。Claude Code の 1 回の呼び出しの上限（既定 60 秒、mcp 設定の timeout で延ばす）で打ち切られても command は走り続けるので、本番 publish を呼び直す前に registry に出たかを確かめる。" },
  args,
  async run({ args: parsed }) {
    const values = valuesOf(args, parsed);
    await runLeaf('npm', (ctx) => publishPackage(values, { ...ctx, label: "npm publish" }));
  },
});
