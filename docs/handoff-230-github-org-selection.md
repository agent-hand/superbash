# #230 GitHub 登録の対象を一覧から選ぶ 引継ぎ

- 決定と流れ: [ADR 0006](adr/0006-github-account-lookup-credential.md)。共通の契約: [credential-interface.md](specs/credential-interface.md) 5.4。

## 変更した所

- 共通側: `src/mcp/registration.rs`（`display`・`submitLabel`、途中保存の値の検査）、`src/credential.rs`（`put_registration`・`is_registered`）、`src/mcp/server.rs`（途中保存、未登録の扱い）、`src/mcp/apps.rs`（画面の属性、登録状態）、`mcp-app/`（一覧の表示）。
- GitHub の葉: `src/github/lib/lookup.ts`（一覧と認可の取消）、`registration.ts`（一覧用 App → 対象 → 操作）、`app.ts`（`registration.discovery`）、`manifest.ts`。
- 試験: `tests/github-lookup-230.test.js`、`tests/registration_checkpoint_230.rs`、`register-ui` の UI-25・UI-26。既存の GitHub の試験は、始まりを「対象を選び終えた所」に替えた。

## 状態

- **merge すると、GitHub の初回の登録がこの流れに変わる。** 実際の GitHub で確かめていないので、PR は draft のままにする。
- 試験の GitHub の応答は全て合成。App は作っていない。

## 次にする事

1. 試験用の account で、ADR 0006 の 7 章の 5 点を確かめる（実際に App を作るので、承認が要る）。
2. Bantou の中で、登録の開始から完了までを通す。
