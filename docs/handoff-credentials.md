# 引継ぎ: 資格情報の核（#43）

- 親 Issue: https://github.com/agent-hand/superbash/issues/43
- branch: `feature/sb-credentials`（worktree `.scratch/sb-release/wt43`。push はしていない）
- 契約の草案: `.scratch/sb-release/c43/contract-review-draft.md`（repo の外。15 節が scope の決め方）

## 2026-12-28T10:40Z の状態

### 実施内容

- `packages/commands/src/lib/credentials.ts` を足した。`CredentialCore`（status・register・resolve・redact）、`ProjectScopeResolver`、`UnboundScopeResolver`、`FixtureScopeResolver`、`CredentialError`。
- scope は、利用側が HTTP 接続設定の追加 header `X-Superbash-Project` で指定する project 名から決める（サムの 2026-12-28T10:33Z の指示）。header が無ければ `scope_unbound`、値が型に合わない・空・複数なら `scope_invalid` で拒否し、他の scope へ fallback しない。
- 保存先は `<root>/<sha256("project:<名前>") の hex の先頭 32 文字>/<command>`。project 名を path に使わない。
- `packages/commands/src/lib/credentials.test.ts` を足した（合成の provider と合成の token だけを使う fixture の test）。

### 確認できた事実

- `packages/commands` で `npm ci --ignore-scripts` の後、`node --test` は tests 132・pass 131・fail 0・skipped 1。`node scripts/build.mjs` は終了 0 で、build の後の差分は足した 2 file だけ。
- `npm ci` の前は `citty` が無く、`argv`・`citty`・`publish` の 3 test と build が失敗した（worktree に依存が入っていなかった）。
- 現行の `packages/superbash/src/mcp/http.rs` に、利用側の追加 header を読む code は grep した範囲に無い。

### 未実装・未検証（完了ではない）

- Rust 側の配線（header を読み、値を command の process へ渡す）は未実装。このため実 HTTP 接続からは資格情報の核を使えない。
- `CredentialCore` の既定の resolver は `UnboundScopeResolver`（全て拒否）のまま。どの command からも核を呼んでいない。
- header 名 `X-Superbash-Project` と値の型（`^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$`）は実装者の案で、サムの確認を得ていない。以前の合意の原文は見つかっていない。
- 秘密の入力経路、実登録、実鍵、実 OAuth 登録、実公開は扱っていない（別の gate）。
- `npm test`・`npm pack --dry-run`・Rust の test はこの変更では実行していない。

### 次に再開する手順

1. サムに header 名と値の型の確認を取る（草案 15.6 の 1）。
2. Rust 側の配線の形を決める（草案 15.6 の 2）。`mcp/http.rs` で header を読み、`mcp/exec.rs` の command 起動へ渡す経路を設計する。
3. `cd packages/commands && npm ci --ignore-scripts && node --test && node scripts/build.mjs` で現状を再確認してから続ける。
4. push と PR は、サムの指示を受けてから行う。

## 2026-12-28T10:41Z の追記（報告の送付と返答待ち）

- 上の内容を local commit `6965775`（`feature/sb-credentials`、origin より先、push なし）にした。
- agent-messenger の `sam-http` 宛の報告は届かなかった（peer の一覧に `sam-http` が無い）。同じ報告を `sam`（ID wlkcok91）宛に pull で送り、送信は成功した。開封と返答は未確認。
- 返答待ちの確認: (1) header 名 `X-Superbash-Project` と値の型、(2) push と PR の可否、(3) Rust 側の配線の設計に進んでよいか。
- 再開の時は、まず `check_messages` で `sam`・`sam-http` の返答を読む。返答が無ければ push・PR はしない。
