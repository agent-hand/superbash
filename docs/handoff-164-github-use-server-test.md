# 引継ぎ: #164 GitHub 登録済み資格情報利用の Server・実コマンド結合独立試験

## 第 1 版（2026-12-31、指示 bb-xhwjyf）

### 実施内容

- #96 `de827c5` へ #52 `8aae589` を merge した隔離の合成木を local に作った（`.scratch/t164-synth`、`6d97d46`、detached。push していない）。
- `packages/superbash/tests/github_use_server.rs` を新規に書いた（706 行、11 件）。経路は MCP client → Server → 実物の wrapper → 実物の github の葉。記録は `CredentialManager::put` で置く。葉の `fetch` は shim で合成の物へ差し替える。実物の GitHub への request は 0 回。
- 統合枝 `integration/80-12-1-github-use`（`b19606d`）から専用枝 `test/164-github-use-server-test` を作り（worktree `.scratch/t164-pr`）、試験 file だけを commit した。
- PR: https://github.com/agent-hand/superbash/pull/166 （base は `integration/80-12-1-github-use`、本文に `Closes #164`）。

### 確認できた事実

- 固定の試験 SHA: `7add7054fd639dd31ce08c0ed436ce9d112fbfaa`（変更は試験 file の追加 1 件だけ）。
- 合成木での `cargo test --test github_use_server`: 10 件成功・1 件失敗（整形後に再実行して同じ結果）。
- 失敗の 1 件: `gu39b_github_record_only_then_gitea_leaf_shape_is_not_registered`。合成木の gitea の 3 葉に `targetBinding` が無く、Server は `not_registered` を返さずに葉を起こす。葉は終了 code 4 で断る。Red を保持している（期待は弱めていない）。
- 統合枝 `b19606d` には `de827c5`・`8aae589` が入っていない。この枝単体では `superbash::credential` が無く、試験 file は build できない。
- この枝に `.github/workflows` は無い。

### 変更ファイル

- `packages/superbash/tests/github_use_server.rs`（新規）
- `docs/handoff-164-github-use-server-test.md`（この文書。試験 SHA の後の docs だけの commit）

### 未実施

- 統合枝の上での build・実行（#96 と #52 が未合流のため不可）。
- `packages/superbash` の `cargo test` の全件、`packages/commands` の `node --test`。
- T4/E4 の Sam のレビュー、#52 製品実装者による全件の完走。

### 残作業・阻害要因

- GU-39 逆方向の結果の形（Red）の扱いは Sam の判断待ち。gitea の葉の `targetBinding` は #164 の範囲外（製品側）。
- #96 と #52 が統合枝へ入った後に、統合枝の上で `cargo test --test github_use_server` を実行し直す。

### 再開の手順

1. `cd .scratch/t164-synth/packages/superbash && cargo test --test github_use_server`（合成木での再現）。
2. 統合枝へ #96・#52 が入ったら、`test/164-github-use-server-test` の上で同じ command を実行する。
3. 試験を直す時は合成木で確認してから PR の枝へ写す。固定の試験 SHA が変わるので Board へ報告する。
