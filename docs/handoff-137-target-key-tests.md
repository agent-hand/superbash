# #137 #96 の対象キー解決・MCP 起動識別の追加独立試験 引継ぎ

- worktree: `repo/test-137`、branch: `test/137-target-key`、起点: `integration/80-06-credential-manager` の `828626871b8341ef26840525ecb8fc7207e8551b`（PR #116 の merge）
- 統合先: `integration/80-06-credential-manager`
- 指示: Board `bb-16906v`（送り主 sam-http）。製品の code は変えない。Actions・実秘密・実認可・本番は使わない。既存の #97 の試験は変えない。PR は `Closes #137`。
- 実測用の worktree: `repo/measure-137`（detached、`8286268` に #96 の実装 `0a170c1f2bb71b0354c7715d0dc18bd3e555a4b7` との差分 11 file を stage した物。commit・push はしない。試験 file は `test-137` から copy している）

## 1. 2026-12-31 JST 試験 code を書いた後の状態（旧: PR の作成の前の記録。1.6 の残作業の最新は 2 節）

### 1.1 実施内容

追加した file は 2 つ。既存の file は変えていない。

| file | 試験 | 見ている事 | Issue のタスク |
|---|---|---|---|
| `packages/superbash/tests/target_key_137.rs` | `t1_background_not_registered_does_not_start_the_leaf` | background の実行で `not_registered`。葉の記録の行が増えない | T1 |
| 同上 | `t1_background_scope_invalid_does_not_start_the_leaf` | background で `scope_invalid`。葉が起きない | T1 |
| 同上 | `t1_background_scope_unbound_does_not_start_the_leaf` | background で `scope_unbound`。葉が起きない | T1 |
| 同上 | `t2_project_state_is_present_in_sync_and_background` | 葉の env に `SUPERBASH_PROJECT_STATE` が在る（header ありは `valid`、header の無いセッション単位は `missing`）。同期・background・登録コマンド | T2 |
| 同上 | `t2_root_is_not_in_env_for_plain_and_background_leaves` | 通常の葉・`targetBinding` のある葉（同期・background）・登録コマンドの env に保存の根が無い | T2 |
| 同上 | `t2_sandbox_denies_writes_to_every_dir_under_the_root` | `--sandbox` で、保存の根とその下の全ての dir（scope の dir を含む）へ file・dir を作れない | T2 |
| `packages/superbash/tests/gitea_target_137.rs` | `t3_real_gitea_uses_only_the_token_registered_for_the_same_target` | 実物の gitea が、登録した対象へだけ登録した token で API を呼ぶ。別の対象は `not_registered` で API へ接続しない。token は道具の結果・実行の記録に出ない | T3 |
| 同上 | `t3_real_gitea_trailing_slash_is_the_same_target_in_register_and_use` | 末尾の `/` の違いは、登録と利用で同じ対象（#99 6.1） | T3 |
| 同上 | `t3_real_gitea_sub_path_is_a_separate_target` | sub path の違いは別の対象（#99 6.1 の確定 Q3）。**未達（Red）** | T3 |

- `target_key_137.rs` は合成の toolset（`probe137-cli`）を、実際の superbash（HTTP）と MCP client だけで観測する。`Runner` を直接は使わない。
- `gitea_target_137.rs` は #43 の `gitea_scope_e2e.rs` と同じ組み立て（MCP client → server → 実物の wrapper → `packages/commands` の gitea の dist）。API の代わりは、request の先頭を記録して 500 を返す listener。
- 値は全て合成。

### 1.2 実測（2026-12-31 JST、local の `cargo test --test <名前> -- --test-threads=2`）

| 対象 | `target_key_137` | `gitea_target_137` | `credential_manager`（#97） | `gitea_scope_e2e` | `exec_project_env` |
|---|---|---|---|---|---|
| `measure-137`（`8286268` + `0a170c1` の差分） | 6 passed | 2 passed、1 failed（sub path） | 16 passed | 2 passed | 1 passed |
| `test-137`（起点 `8286268` だけ） | 0 passed、6 failed | 2 passed、1 failed（sub path） | 0 passed、16 failed | 未実施 | 未実施 |

- 起点だけでの `target_key_137`・`credential_manager` の失敗は、起点に #96 の実装が無い事による（`.manifest/toolconfig.json` の形が不正: unknown field）。
- `rustfmt --edition 2024 --check` は 2 file とも差分なし。`cargo clippy --test target_key_137 --test gitea_target_137`（`measure-137`）は警告なし。

### 1.3 確認できた事実

- Red の内容: sub-a の URL で登録した token が、sub-b の URL への request に使われた。`packages/commands/src/gitea/lib/credential.ts` は record の名前を `protocol://host` から作っている。試験は弱めず、失敗のまま残している。
- 実物の gitea の葉は `targetBinding` を宣言していない（`.manifest/toolconfig.json`）。そのため T3 は stdin で資格情報を渡す経路を確かめていない。
- wrapper は env に `SUPERBASH_PROJECT_STATE` が無い時に `missing` を入れる。葉の側からは「Server が置いた」と「wrapper が補った」を区別できない。T2 は葉から見える結果だけを判定している。

### 1.4 未実施・未検証

- **Issue #137 T2 のうち「stdin 不足・不正時の fail closed・host fallback 不実行」は試験にしていない。** 追加した 2 file にこの条件の試験は無い。E2 はこの分が未達である。
- T3 の「stdin 資格情報の対象一致」は、合成の葉（`target_key_137.rs`）でだけ見ており、実物のコマンドでは見ていない（1.3）。
- #96 の target resolve 案 B・新しい env・公開 I/F は未承認なので、試験にしていない。
- T4/E4（Sam のレビュー、#96 の実装者による全件の完走）は未実施。
- 起点だけでの `gitea_scope_e2e`・`exec_project_env` は、この作業では走らせていない。
- GitHub Actions は使っていない。

### 1.5 変更ファイル

- 追加: `packages/superbash/tests/target_key_137.rs`、`packages/superbash/tests/gitea_target_137.rs`、`docs/handoff-137-target-key-tests.md`
- 製品の code・既存の試験の変更は無い。

### 1.6 残作業・次に再開する手順

1. PR の番号と head の SHA を、この文書の 2 節へ足す（PR の作成の後）。
2. Board（`bb-16906v`）と Sam へ、固定 SHA・実測・Red・未実施（1.4）を報告する。
3. 「stdin 不足・不正」の試験を足すかどうか、足す時の観測の方法（公開 I/F を発明しない範囲）を Sam に確認する。
4. 再実測の手順: `repo/measure-137/packages/superbash/tests/` へ 2 file を copy し、`cargo test --test target_key_137 -- --test-threads=2`、`cargo test --test gitea_target_137 -- --test-threads=2` を走らせる。`gitea_target_137` は `packages/commands/tools/gitea/dist/main.mjs` が要る。

## 2. 2026-12-31 JST PR の提出の後の状態（旧: 結果報告の前の記録。最新は 3 節）

### 2.1 実施内容・確認できた事実

- commit `b42a2cfe197a547856caa5cde2a54a504a91a6aa`（試験 2 file と、この文書の 1 節）を `origin/test/137-target-key` へ push した。試験 code の固定 SHA はこの commit である。この後の commit は、この文書だけを変える。
- PR #140（https://github.com/agent-hand/superbash/pull/140）を作った。統合先は `integration/80-06-credential-manager`、状態は OPEN（draft ではない）、本文に `Closes #137`。
- Development の紐付け: 作成の直後は PR #140 の `closingIssuesReferences` が空だった（repo の既定 branch は main で、統合先が既定 branch ではない）。GraphQL の `addCloseIssueReferences`（Issue #137 の id と PR #140 の id）で紐付けた。読み戻しで、PR #140 の `closingIssuesReferences` に #137、Issue #137 の `closedByPullRequestsReferences`（`userLinkedOnly:true`）に `#140 OPEN integration/80-06-credential-manager` を確認した。Issue #137 の `linkedBranches` は空のままである。
- `b42a2cf` の試験 2 file は、1.2 の実測に使った file と同じ内容である（clippy の指摘の修正の後に `measure-137` へ copy して実測した）。

### 2.2 未実施・未検証（1.4 から変わらない物を含む）

- Issue #137 T2 のうち「stdin 不足・不正時の fail closed・host fallback 不実行」の試験は無い（E2 のこの分は未達）。
- T3 は、実物のコマンドでは stdin の受渡しを見ていない。sub path の試験は Red のままである。
- T4/E4（Sam のレビュー、#96 の実装者による全件の完走）は未実施。Issue #137 の T/E のチェックは付けていない。
- PR #140 の merge の時に Issue #137 が自動で閉じるかは確かめていない。
- Board・Sam への結果報告は、この節を書いた時点では未送信である（送った後に 3 節へ足す）。

### 2.3 次に再開する手順

1. `gh pr view 140 --repo agent-hand/superbash --json state,headRefOid,closingIssuesReferences` で PR の状態を確かめる。
2. 3 節が無ければ、Board（`bantou-board`、instruction `bb-16906v`）へ、固定 SHA・実測（1.2）・Red（1.3）・未実施（2.2）を報告する。
3. Sam の判断を待つ事: 「stdin 不足・不正」の試験を足すか（公開 I/F を発明しない観測の方法）、sub path の Red の扱い（gitea の実装の側の Issue）。
4. 再実測の手順は 1.6 の 4。

## 3. 2026-12-31 JST Board・Sam への結果報告の後の状態（この節が最新）

### 3.1 実施内容・確認できた事実

- Board（`bantou-board`、instruction `bb-16906v`）へ、結果報告を返信した（送信の成功を確認。返信は未着）。
- Sam（peer `sam`）へ、同じ内容の要約を送った（送信の成功を確認。返信は未着）。
- 報告に含めた事: PR #140、試験 code の固定 SHA `b42a2cfe197a547856caa5cde2a54a504a91a6aa`、実測（1.2）、Red（1.3 の sub path）、未実施（2.2）、Development の紐付けの結果。
- 判断を仰いだ事: A.「stdin 不足・不正」の試験を足すか、足す時の観測の方法（公開 I/F を発明しない範囲）。B. sub path の Red の扱い（gitea の実装の側の Issue にするか）。
- 報告の時点の読み戻し: PR #140 は OPEN、head は `7c5480be1789f8850bf72a2d96c3397f6190b452`（2 節を足した docs だけの commit）、`closingIssuesReferences` は #137。この 3 節を足す commit で head はもう 1 つ進む（docs だけ）。

### 3.2 未実施・未検証

- 2.2 の「Board・Sam への結果報告は未送信」は解消した。2.2 の他の項目は変わらない（stdin 不足・不正の試験が無い、実物のコマンドでの stdin の受渡しを見ていない、sub path は Red、T4/E4、Issue の T/E のチェック、merge の時の自動 close）。
- 判断 A・B への返信は届いていない。

### 3.3 次に再開する手順

1. `check_messages` で Board・Sam の返信を読む。
2. `gh pr view 140 --repo agent-hand/superbash --json state,headRefOid,closingIssuesReferences,reviews` で PR の状態とレビューを確かめる。
3. 返信が A の試験の追加を求める時は、`packages/superbash/tests/target_key_137.rs` へ足し、1.6 の 4 の手順で `measure-137` で実測してから commit する。返信が無い間は、追加の作業をしない。
