// gitea: Gitea の repo・release の作成の窓口の定義。読み込んでも走らない（実行は cli.ts）。
import { defineCommand } from 'citty';
import { help } from './command/help.ts';
import { repo } from './command/repo/index.ts';
import { release } from './command/release/index.ts';
import { credential } from './command/credential/index.ts';

// 1 段目の key は argv の頭の語（上の要素に spec.subcommand が無いので、その子の repo・release）と、必須の help。
export const main = defineCommand({
  meta: {
    name: 'gitea',
    version: '0.9.0',
    description: "Gitea の repo と release を作る（実際に作られる）。Gitea の URL は呼ぶ時の --url で受ける。token は、stdin で渡される登録済みの資格情報だけを使う（Superbash の server から呼ぶ時も直接起動の時も同じ）。",
  },
  subCommands: { help, repo, release, credential },
});
