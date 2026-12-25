// github の module（dist/main.mjs の元）。読み込んでも走らない。`main`（citty の command）と
// `run(rawArgs)`（終了 code を返す）を出す。入口（cli.ts）も振り分けの側も、これを使う。
import { makeRun } from '../lib/module.ts';
import { main } from './main.ts';

export { main };

export const run = makeRun(main, 'github');
