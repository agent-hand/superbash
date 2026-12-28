#!/usr/bin/env node
'use strict';
// 登録画面（Issue #54）の test 用の、何もしない command。宣言値だけを確かめるので、実行しても何も出さない。
// receive だけは画面の送信（register_submit）の受け口で、stdin の JSON を見て終了 code で答える（出力はしない）。
//   0: 合成の値が stdin で届いた / 3: 値が違う / 4: stdin が JSON で無い・token が無い / 5: 値が argv か env にある
if (process.argv.includes('receive')) {
  let buf = '';
  process.stdin.setEncoding('utf8');
  process.stdin.on('data', (d) => {
    buf += d;
  });
  process.stdin.on('end', () => {
    let v;
    try {
      v = JSON.parse(buf);
    } catch {
      process.exit(4);
    }
    const token = v && v.token;
    if (typeof token !== 'string' || token === '') process.exit(4);
    const leaked =
      process.argv.some((a) => a.includes(token)) ||
      Object.values(process.env).some((e) => String(e).includes(token));
    if (leaked) process.exit(5);
    process.exit(token === 'synthetic-token-0001' && v.account === 'synthetic-account' ? 0 : 3);
  });
}
