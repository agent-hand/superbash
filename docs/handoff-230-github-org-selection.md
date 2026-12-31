# #230 GitHub 登録の対象を一覧から選ぶ 引継ぎ

- 基点: `750b7d1c`。main `4b8c5a6`（#231）を通常の merge で取り込み済み。
- 決定と流れ: [ADR 0006](adr/0006-github-account-lookup-credential.md)。宣言の形: [credential-interface.md](specs/credential-interface.md) 5.4。

## 変更した所

- 共通側: `src/mcp/registration.rs`（`display`・`submitLabel`・`userCode` の読取りと検査）、`src/mcp/apps.rs` の `step_html`、`mcp-app/register.js`・`register.html`・`settings.html`。
- GitHub の葉: `src/github/lib/lookup.ts`（device flow と一覧）、`registration.ts`（対象 → 操作の 2 画面、`owner_id` の照合）、`register.ts`（`LOOKUP_CLIENT_ID`）。
- 試験: `tests/github-lookup-230.test.js`、`register-ui` の UI-25〜UI-27、`registration.rs`・`apps.rs` の単体試験。

## 状態

- **本番では一覧はまだ出ない。** 製品の GitHub App が無く `LOOKUP_CLIENT_ID` が空なので、従来の入力（機能と所有者の名前）で始まる。
- 試験の GitHub の応答は全て合成。実際の認可・API・Bantou の中での表示は確かめていない。

## 次にする事

1. ADR 0006 の 6 章の設定を承認し、製品の GitHub App を Organization `agent-hand` に作る。
2. `client_id` を `LOOKUP_CLIENT_ID` に入れて `npm run build` し、試験の「本番の入口はまだ値を持たない」の期待を改める。
3. 個人と Organization のそれぞれで、実際の認可から登録の完了までを確かめる。
