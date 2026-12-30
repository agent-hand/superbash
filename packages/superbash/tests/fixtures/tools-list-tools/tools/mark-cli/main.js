#!/usr/bin/env node
'use strict';
// tools_list の test 用の command。起動された事だけを痕跡（$HOME/tools-list-started/ の file）に残す。
// どの引数（help を含む）で起動されても残す。出力は無く、終了 code は 0。
const fs = require('fs');
const path = require('path');
const dir = path.join(process.env.HOME, 'tools-list-started');
fs.mkdirSync(dir, { recursive: true });
fs.writeFileSync(
  path.join(dir, `${process.pid}-${Date.now()}`),
  JSON.stringify(process.argv.slice(2)),
);
