// npm: npm の package の公開の窓口の定義。読み込んでも走らない（実行は cli.ts）。
import { defineCommand } from 'citty';
import { credential } from './command/credential/index.ts';
import { help } from './command/help.ts';
import { publish } from './command/publish.ts';

// 1 段目の key は argv の頭の語（上の要素に spec.subcommand が無いので、その子の publish）と、必須の help。
export const main = defineCommand({
  meta: {
    name: 'npm',
    version: '0.9.0',
    description: "npm の package を publish する（実際に公開される）。登録済みの資格情報だけを使う。npm の CLI は起こさない。",
  },
  subCommands: { help, publish, credential },
});
