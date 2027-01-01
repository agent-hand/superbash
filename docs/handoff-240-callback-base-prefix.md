# #240 外部ベース URL の path の前置きを保つ 引継ぎ

- 契約: [ADR 0004](adr/0004-http-callback-url-source.md) の 7〜10、[ADR 0005](adr/0005-auth-webview-host-contract.md) の追記。
- 変更: `src/mcp/registration.rs` の `form_url`。中継 form の URL を、登録に固定した callback URL と同じ入口から作る。以前は host だけを使い、前置きが落ちていた。
- route・state・1 回限り・期限・接続元の分離・`mcp-app/register.js` は変えていない。
- 試験: `tests/callback_base_prefix_240.rs`（前置きを外す合成の入口を通し、form から完了まで）と、`registration.rs` の単体試験。修正前の code では、前置き付きの 2 件が失敗する事を確かめた。

## 確かめていない事

- 実際の外側の入口・端末・GitHub での認可。親の #214 で行う。

## 使う側への注意

外側の入口は、前置きを外して `GET /credential/form/<id>` と `GET /credential/callback` だけを渡す。`/mcp` を通さない。query を log に残さない。応答の header を落とさない（ADR 0004 の 8・9）。
