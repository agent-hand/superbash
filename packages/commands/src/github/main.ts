// github: GitHub の repo・release の作成の窓口の定義。読み込んでも走らない（実行は cli.ts）。
import { defineCommand } from 'citty';
import { help } from './command/help.ts';
import { repo } from './command/repo/index.ts';
import { release } from './command/release/index.ts';
import { credential } from './command/credential/index.ts';

// 1 段目の key は argv の頭の語（上の要素に spec.subcommand が無いので、その子の repo・release）と、必須の help。
export const main = defineCommand({
  meta: {
    name: 'github',
    version: '0.9.0',
    description: "GitHub の repo と release を作る（実際に作られる）。登録済みの GitHub の資格情報（stdin の JSON）を使う。",
  },
  subCommands: { help, repo, release, credential },
});
