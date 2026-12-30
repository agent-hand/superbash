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

## 第 2 版（2026-12-31、指示 bb-xhwjyf）: PR #166 の Development の紐付け

第 1 版の内容はそのまま有効。ここは第 1 版の後に行った事だけを書く。

### 実施内容

- PR #166 を作った直後は `closingIssuesReferences` が空だった（base が既定枝 `main` でないため、本文の `Closes #164` だけでは紐付かなかった。Issue #164 側の `CrossReferencedEvent` は `willCloseTarget:false`）。
- PR #159 の前例（`docs/handoff-52-github-use.md` の追記 5）と同じ方法で、GraphQL の `addCloseIssueReferences`（`issueId` `I_kwDOV2rQLs8AAAABuPZYJw`、`pullRequestIds` `PR_kwDOV2rQLs8AAAABbsSqFw`）を 1 回実行した。応答は `{"data":{"addCloseIssueReferences":{"clientMutationId":null}}}`。
- Board へ T1〜T3 の途中報告を送った（protocol bantou-board、instructionId bb-xhwjyf）。

### 確認できた事実（実行後の読み戻し）

- PR #166: OPEN、draft でない、base `integration/80-12-1-github-use`、head `test/164-github-use-server-test`、`closingIssuesReferences` に #164、check は 0 件。
- Issue #164: OPEN。`closedByPullRequestsReferences` に #166（OPEN）。`ConnectedEvent` は 2026-12-30T23:47:59Z、actor `tamamushi`、subject は PR #166。`linkedBranches` は空（branch の link は作っていない）。
- PR #159: OPEN、head `dd19356e971c903e2269c2288731e1b8ef1cb46d` のまま（変更していない）。
- 固定の試験 SHA は `7add7054fd639dd31ce08c0ed436ce9d112fbfaa` のまま。その後の commit は docs だけ。
- 実際の GitHub の製品 API への request は 0 回（GraphQL の操作は上の close 参照の 1 回と読み取りだけ）。

### 未実施・残作業（第 1 版から変わらない物を含む）

- T4/E4: Sam のレビューと、#52 製品実装者による全件の完走は未実施（こちらでは行えない）。
- Red 1 件（`gu39b_github_record_only_then_gitea_leaf_shape_is_not_registered`）は保持したまま。扱いは Sam の判断待ち。
- 統合枝の上での build・実行、`cargo test` の全件、`node --test` は未実施。
- 紐付けを取り消す時は、同じ ID で `removeCloseIssueReferences` を実行する。

### 再開の手順

第 1 版の「再開の手順」と同じ。local の木は `.scratch/t164-synth`（合成木 `6d97d46`、detached、push していない）と `.scratch/t164-pr`（PR の枝）。

## 第 3 版 最新（2026-12-31、指示 bb-y2gbdl・bb-r27v0d）: shim の log の修正と、#112 を含めた合成での実行

第 1 版・第 2 版の内容のうち、固定の試験 SHA と Red 1 件の状態はこの版で置き換わる。それ以外はそのまま有効。

### 実施内容

- Sam のレビュー（bb-y2gbdl）を受領し、返信した。bb-r27v0d（close 参照の再実行は不要、作業を増やさない）も受領し、返信した。
- 試験 fixture だけを最小修正した。shim が `env: process.env` を丸ごと `leaf-log.jsonl` に保存していたのをやめ、`envKeys`（キーの一覧）・`rootEnvPresent`（`SUPERBASH_CREDENTIAL_ROOT` の有無）・`envHasA`・`envHasG`（合成 A・G の含有の boolean）だけを記録する。env の値は保存しない。
- 既存の assert は同じ条件のまま、新しい項目で見る形に書き換えた（保存の根が葉へ渡っていない事、葉の env に A が無い事）。試験の件数は 11 件のまま。製品コードは変更していない。
- #96 `de827c5`・#52 `8aae589`・#112 `2d7f2d7` を含む隔離の合成木を local に作った（`.scratch/t164-synth3`、`df070011db84262bf2d7a4cecc623705afb612ae`、衝突なし、push していない）。
- その合成木で `cargo test --test github_use_server` を 1 回だけ実行した。
- `addCloseIssueReferences` は再実行していない（第 2 版の 1 回だけ）。

### 確認できた事実

- 固定の試験 SHA（新）: `8b55b1a934924e86592ab9039ba4d3c35ab28426`（`packages/superbash/tests/github_use_server.rs` の変更 1 件）。旧の固定 SHA は `7add7054fd639dd31ce08c0ed436ce9d112fbfaa`。
- 実行結果: 11 件中 11 成功・0 失敗。第 1 版で Red だった `gu39b_github_record_only_then_gitea_leaf_shape_is_not_registered` は、#112 の manifest（`gitea` の repo create・release create の `targetBinding {credentialRef: gitea}`）が入った合成木では成功した。期待値は変えていない。
- 実行した file と commit した file は sha256 が同じ。
- 実際の GitHub の製品 API への request は 0 回。log の実値は読んでいない・表示していない。

### 変更ファイル

- `packages/superbash/tests/github_use_server.rs`（fixture の修正）
- `docs/handoff-164-github-use-server-test.md`（この追記）

### 未実施・残作業

- 統合枝 `integration/80-12-1-github-use` 単体での build・実行は未実施（#96・#52・#112 が未合流）。合流後に 11 件を実行し直す必要がある。
- `cargo test` の全件、`node --test` は未実施。
- T4/E4 のうち、#52 製品実装者による全件の完走は未実施（こちらでは行えない）。
- 第 1 版の実行で local の `.scratch/t164-synth/target/tmp` の下に出来た古い `leaf-log.jsonl` の扱い（env の値を含む形式の物が残っている場合）は、再開時に件数だけを確認する。中身は読まない。

### 再開の手順

1. 統合枝へ #96・#52・#112 が合流したら、PR #166 の枝を統合枝の上で build し、`cd packages/superbash && cargo test --test github_use_server` を実行する（事前に `packages/commands` の dist が在る事）。
2. local の木: `.scratch/t164-synth3`（合成木 `df07001`、detached、push していない）、`.scratch/t164-pr`（PR の枝）。どちらも消してよい。
