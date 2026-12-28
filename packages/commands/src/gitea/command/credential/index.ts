import { defineCommand } from 'citty';
import { register } from './register.ts';

// 群は run を持たない（citty は子の後に親の run も走らせる）。
export const credential = defineCommand({
  meta: { name: "credential", description: "project scope の資格情報の操作" },
  subCommands: { register },
});
