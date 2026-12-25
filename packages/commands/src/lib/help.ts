// help: toolconfig.json の定義をそのまま出す。`<主体> help [<並び>]`（例 `macbuild help tauri`・`github help release create`）。群も引ける。
// 出力の先（伏せを通すか）は主体が決めて渡す。

import { EXIT } from './errors.ts';
import { toolCommands, findElement } from './manifest.ts';

export interface HelpIo {
  tool: string;
  usage: string;
  writeJson(value: unknown): void;
  stderr: { write(s: string): unknown };
}

/** 終了 code を返す。words が空なら全体。 */
export function runHelp(io: HelpIo, words: string[]): number {
  const commands = toolCommands(io.tool);
  if (words.length === 0) {
    io.writeJson({ tool: io.tool, usage: io.usage, commands });
    return EXIT.OK;
  }
  const c = findElement(commands, words);
  if (!c) {
    io.stderr.write(`${io.tool}: 未知の command: ${words.join(' ')}\n`);
    return EXIT.USAGE;
  }
  io.writeJson(c);
  return EXIT.OK;
}
