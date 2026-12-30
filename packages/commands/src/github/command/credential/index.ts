import { defineCommand } from 'citty';
import { register } from './register.ts';

// 群は run を持たない（citty は子の後に親の run も走らせる）。
export const credential = defineCommand({
  meta: { name: "credential", description: "資格情報の登録の操作" },
  subCommands: { register },
});
