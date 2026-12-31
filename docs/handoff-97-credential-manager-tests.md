# #97 共通 CredentialManager・受渡しの独立試験 引継ぎ

- worktree: `repo/test-97`、branch: `test/97-credential-manager`、基点: `origin/develop` `fcd3e4b`
- 入力（固定）: 仕様 `41a857d8b74583b1d1c8021ad7c963fcd636695f` の `docs/specs/credential-interface.md` 第 12 版（9・10 章の【確定】を優先）、図 `b4774e9` の `docs/specs/credential-sequence.md`
- 指示: Board `bb-i3dhm4`（送り主 sam-http）。製品の code は変えない。Actions は使わない。実秘密・本番は使わない。PR は `Closes #97`。
- 範囲: 共通 put/get、接続・session・project の共有と分離、`targetBinding` とキー不一致、保存の分離、stdin（通常・background）、保存の根と秘密の非露出。
- 範囲外: #82（登録の状態機械）、#95（transport）、#98（UI）。

## 2026-12-31 T1: 仕様と合成ケースの対応表（最新の状態）

### 1. 対象にする試験条件

| 仕様の番号 | 範囲の項目 | 接続 | 合成の command | 期待結果（仕様 8.3 の写し） | 仕様の項目・確定 | #97 のタスク |
|---|---|---|---|---|---|---|
| T-31 | stdin（通常） | a1 | `probe-direct` で登録（t1）→ `probe-use`（t1） | stdin に 1 行の JSON。`credentials` の key は `secret` だけ。値の長さは登録コマンドの返した値と一致 | 5.9、P-27 | T3 |
| T-32 | project の共有 | a1 登録 → a2 | `probe-use`（t1） | T-31 と同じ | 5.7 | T2 |
| T-33 | 別 project の拒否 | a1 登録 → b1 | `probe-use`（t1） | `not_registered`。葉は起きない | 5.6、5.7 | T2 |
| T-34 | 対象キーの不一致 | a1 | `probe-use`（t2） | `not_registered`。t1 の値は渡らない | 5.6 | T2 |
| T-35 | 単位は credentialRef | a1 | `probe-use2`（t1） | T-31 と同じ値を受け取る | 5.6 | T2 |
| T-36 | session の分離 | n1 登録 → n1・n2 | `probe-use`（t1） | n1 は値を受け取る。n2 は `not_registered` | 5.7 | T2 |
| T-37 | session と project の間 | n1 登録 → a1、a1 登録 → n1 | `probe-use`（t1） | どちらも `not_registered` | 5.7 | T2 |
| T-38 | 保存の分離 | n1 繋ぎ直し、server 再起動 | `probe-use`（t1） | n1 は `not_registered` で、保存の根に n1 の値の file が無い。a1 は値を受け取る | 5.8、U-2 | T2 |
| T-39 | 型に合わない header | x1 | `register_submit`、`probe-use` | どちらも `scope_invalid`。登録コマンドも葉も起きない | 5.7、5.10、P-1 | T2 |
| T-40 | 保存の根・秘密の非露出 | a1 | `probe-direct`、`probe-use` | env に `SUPERBASH_CREDENTIAL_ROOT` が無い。argv に合成の値が無い。`--sandbox` で保存の根への書込みは失敗する | 5.5、5.9、P-6 | T3 |
| T-41 | 保存の失敗 | a1 | `probe-direct`（t4）、保存の根を書けない状態 | 結果は失敗。途中の file が残らない。後の実行は `not_registered` | 5.8、5.10 | T2 |
| T-42 | stdin（宣言の無い葉、background） | a1 | `probe-none`、`probe-use` の background | `probe-none` の stdin に入力が無い。background でも T-31 と同じ | 5.9、U-6 | T3 |
| T-57 | 欄の無い定義の targetKey | a1 | `probe-nofield` → `probe-use-nofield`（t7・t8） | t7 は値を受け取る。t8 は `not_registered` | 5.6、P-2、P-12 | T2 |
| T-58 | scope を決められない | header 無し・session 無しの HTTP の要求 | `register_submit`、`probe-use` | どちらも `scope_unbound`。登録コマンドも葉も起きない | 5.7、5.10、P-4 | T2 |
| T-28 のうち T-05 の経路の分 | 秘密の非露出 | a1 | `probe-direct`、`probe-use` | 道具の結果・server の log に合成の値が無い | 5.5、5.10 | T3 |

### 2. 対象にしない試験条件

- T-01〜T-04、T-09〜T-12、T-50、T-52: 画面（#98）。
- T-05〜T-08、T-13〜T-27、T-29、T-30、T-43〜T-49、T-51、T-53〜T-56、T-59、T-28 の T-15・T-18 の分: 登録の状態機械・callback・追加入力・password（#82、#95）。
- `probe-direct`・`probe-nofield` の `begin` → `completed` は、put の前提として使うだけで、登録の状態遷移そのものは判定しない。

### 3. 既存の fixture・test との照合

| 既存の物 | 読んだ結果 | 扱い |
|---|---|---|
| `tests/fixtures/register-tools` | `dummy-ready` の初期画面に `password` 型の欄 `token` がある。`credentialRef`・`targetBinding` は無い | 使わない（P-13 の確定と合わない）。変更もしない |
| `tests/fixtures/sandbox-tools`、`tests/sandbox_credential_scope.rs` | project の scope dir だけを write に足す現行の動作を固定している | 変更しない。仕様 7 章は書換えが要るとしている。書換えは #97 の指示の範囲に無いので、Sam へ報告する |
| `tests/credential_root.rs` | 保存の根と scope dir の算出（`sha256("project:<名前>")` の hex 先頭 32 文字） | T-38 の「保存の根に file が無い」の確認に、根の場所の算出を使う |
| `tests/connection.rs`・`tests/gitea_scope_e2e.rs` | `x-superbash-project` を `custom_headers` で付ける。`mcp-session-id` を raw の HTTP で扱う | a1・a2・b1・n1・n2・x1 と T-58 の接続の作り方に使う |
| `tests/common/mod.rs` | `start_with`・`call`・`wait_for` がある。`description` は道具の一覧を 4 つに固定している | 使う。変更しない |

新しく足す物（予定。未作成）: fixture `tests/fixtures/credential-tools`（`probe-direct`・`probe-nofield`・`probe-use`・`probe-use2`・`probe-use-nofield`・`probe-none`）、試験 file `tests/credential_manager.rs`。

### 4. Runner の上限（P-20・P-21 の「初回のタスクで調べる」分）

`fcd3e4b` の `packages/superbash/src/mcp/exec.rs` の grep の結果:

- `DEFAULT_TIMEOUT` = 600 秒（26 行）。`timeout_ms` の指定がある時はその値（30 行）。
- `MAX_BACKGROUND_BYTES` = 65536（55 行）。background の出力の取得 1 回の上限。
- `DRAIN_WAIT` = 2 秒（34 行）。
- foreground の stdout の大きさの上限は、この grep では見つかっていない（未確認）。

#97 の対象の試験条件は、時間・大きさの上限の値に依存しない。

### 5. 未実施・未検証（旧: T1 の時点の記録。最新は 7 節）

- 試験の code は 1 行も書いていない。fixture も未作成。
- 現行の `config.rs` は `deny_unknown_fields` なので、`credentialRef`・`targetBinding` を持つ fixture は、基点では読込みで誤りになると見込む（未実行）。Red がどの段で出るかは、実行して確かめる。
- HTTP の MCP セッション ID を呼出し処理から取れる事は仕様でも未実証（U-5）。T-36〜T-38 は製品の実装が無いと Green にならない。
- Issue #97 の T1・E1 のチェック、Development の紐付け、PR は未実施。

### 6. 次に再開する手順（旧: T1 の時点の記録。最新は 7 節）

1. `tests/common/mod.rs`、`tests/connection.rs` の 320〜560 行、`repo/test-82` の `tests/register_submit.rs` を読み、接続と fixture の作り方を決める。
2. fixture `credential-tools` と `tests/credential_manager.rs` を書く（T2: T-32〜T-39・T-41・T-57・T-58、T3: T-31・T-40・T-42・T-28 の分）。
3. `cargo test --test credential_manager` をローカルで実行し、Red の理由を条件ごとに記録する。
4. この文書を更新し、commit、push、PR（`Closes #97`）、Board へ報告する。

### 7. T2・T3 の試験 code を書いた後の状態（旧: commit の前の記録。7.4 の残作業の最新は 8 節）

対象: worktree `repo/test-97`、branch `test/97-credential-manager`、基点 `fcd3e4b`（develop）。

#### 7.1 実施した事

- `packages/superbash/tests/credential_manager.rs` を新規に書いた（16 件）。合成の toolset は、3 節の予定（`tests/fixtures/credential-tools`）と違い、試験 file の中の `write_toolset` が一時の dir に書く形にした。`tests/fixtures` に足した物は無い。
- 製品の code（`src/`）、既存の test、`tests/common/mod.rs`、既存の fixture は変えていない。
- 試験の名前と試験条件の対応: `t31_`〜`t39_`・`t41_`・`t42_`・`t57_`・`t58_` は同じ番号の T。T-40 は `t40_root_and_secret_are_not_in_env_or_argv` と `t40_sandbox_denies_writes_to_the_root` の 2 件。T-28 のうち T-05 の経路の分は `t28_tool_results_do_not_contain_the_secret`。

#### 7.2 検証の結果（ローカル。GitHub Actions は使っていない）

- `cargo test --test credential_manager`: 0 passed、16 failed（Red）。
- 16 件とも同じ段で止まる。`register_tool` が `toolset を準備できない … .manifest/toolconfig.json の形が不正: unknown field credentialRef, expected one of available, unavailable_reason, screen, submit` を返し、試験は「画面取得 URI が得られない」で panic する。基点の `config.rs` の `register` の宣言が `credentialRef` を受けないためである（5 節の見込みのとおり）。
- `cargo fmt --all -- --check`: 差分なし（`credential_manager.rs` に `rustfmt --edition 2024` を掛けた後）。
- `cargo clippy -p superbash --test credential_manager -- -D warnings`: 警告なしで完了。

#### 7.3 未検証（完了として扱わない）

- 読込みより先の assert は、16 件とも 1 度も実行されていない。条件ごとの Red の理由は取れていない。製品の実装が宣言を読めるようになった後に、試験 code の側の誤り（葉の出力の形、接続の作り方、background の出力の取り方、`--sandbox` の時の書込みの判定）が出る可能性がある。
- 試験が前提にした、仕様に明記の無い点（実装者と合わせる必要がある）: 登録コマンドと葉が記録を書く場所、葉の出力の印 `PROBE-OUT <JSON>`、`not_registered`・`scope_invalid`・`scope_unbound` を結果のどこで判定するか。
- T-36〜T-38・T-58 は、呼出し処理から HTTP の MCP セッション ID を取れる事（U-5。未実証）に依存する。
- T-40 の sandbox の分は、sandbox の仕組みが使える host でだけ意味を持つ。

#### 7.4 残作業・次に再開する手順

1. `git log --oneline -1` と `gh pr list --repo agent-hand/superbash --head test/97-credential-manager` で、commit・push・PR の有無を確かめる（この節を書いた時点では、どれも未実施）。
2. 未実施なら、2 file を commit、push、PR（基点 develop、`Closes #97`）を作り、Issue #97 の T/E のチェックと Development の紐付けを確かめる。
3. Board（`bb-i3dhm4`）へ結果を返信する。`sandbox_credential_scope.rs` が固定している現行の動作と仕様 7 章の食い違い（3 節）も併せて報告する。
4. 製品の実装（別の担当）が入った後、`cargo test --test credential_manager` を実行し直し、7.3 の未検証の分を条件ごとに確かめる。

### 8. PR の提出の後の状態（8.3 の手順 2 の最新は 9 節）

対象: worktree `repo/test-97`、branch `test/97-credential-manager`、基点 `fcd3e4b`（develop）。

#### 8.1 実施した事

- 試験と対応表を commit `a437058` にし、origin へ push した。
- PR #116（基点 develop、本文の先頭は `Closes #97`）を作った。https://github.com/agent-hand/superbash/pull/116
- Issue #97 の本文で、T1・T2・T3・T4 と E1 をチェックした（読み戻しで確認）。E2・E3・E4 はチェックしていない。
- この branch の GitHub Actions の run は、`gh run list` で 0 件だった（push の直後の確認）。

#### 8.2 できていない事

- Development の紐付け: 未成立。PR #116 の `closingIssuesReferences` は空。repo の既定 branch は main で、PR の基点は develop である。`gh issue develop 97 --name test/97-credential-manager --base develop` は `failed to create linked branch: API returned empty branch name`（終了コード 1）で失敗し、linked branch は空のまま。やり直していない。
- 参考（読み取りの結果）: #83・#88・#89 の timeline の `connected` は、どれも Issue の close の後に記録されている。merge の後の手動の紐付けと見えるが、方法は確認していない。
- E2・E3: 7.3 のとおり、assert が 1 度も実行されていないので、判定できる事は未検証。
- E4: Sam の承認待ち。#96 への固定 SHA の引渡しは未実施。

#### 8.3 次に再開する手順

1. `gh pr view 116 --repo agent-hand/superbash --json state,headRefOid,reviews,closingIssuesReferences` で、レビューと紐付けの状態を確かめる。
2. Development の紐付けは、Sam（権限のある人）が Issue #97 の Development 欄から PR #116 を選ぶ必要がある。Board への報告で依頼済みかを、履歴で確かめる。
3. Sam のレビューの指摘があれば、この branch で直す。製品の code には触れない。
4. 製品の実装（#96）が入った後、`cargo test --test credential_manager` を実行し直し、7.3 の未検証の分を条件ごとに確かめてから、E2・E3 をチェックする。

### 9. Board への結果報告の後の状態（旧: レビューの前の記録。最新は 10 節）

対象: worktree `repo/test-97`、branch `test/97-credential-manager`、PR #116。

#### 9.1 実施した事・確認できた事実

- PR #116 は OPEN、レビュー 0 件、`closingIssuesReferences` は空（`gh pr view` で確認）。
- Issue #97 のチェックは T1〜T4 と E1 だけ（読み戻しで確認）。E2・E3・E4 は未チェック。
- Board（`bantou-board`、instruction `bb-i3dhm4`）へ結果報告を送信した（送信の成功を確認。返信は未着）。報告には、検証の結果、未検証の点、Development の紐付けの失敗、`sandbox_credential_scope.rs` と仕様 7 章の食い違いを含めた。
- 報告で判断を仰いだ事: PR #116 のレビュー、Issue #97 の Development 欄から PR #116 を手で結ぶ操作、E2・E3 を #96 の実装の後の再実行で確かめる進め方。
- 報告に書いた head は `4b9c7b6`。この節を足す commit で head は 1 つ進む（docs だけの変更。試験 code は `a437058` から変えていない）。

#### 9.2 残作業・阻害要因

- Development の紐付け: 未成立。Sam の操作待ち。
- E2・E3: 未検証（7.3 のとおり）。#96 の実装待ち。
- E4: Sam の承認待ち。#96 への固定 SHA の引渡しは未実施。

#### 9.3 次に再開する手順

1. `check_messages` で Board・Sam の返信を読む。
2. `gh pr view 116 --repo agent-hand/superbash --json state,headRefOid,reviews,closingIssuesReferences` で状態を確かめる。
3. 以降は 8.3 の手順 3・4 のとおり。

### 10. Sam のレビュー `bb-p0oufy` の反映の後の状態（旧: T-40 の記録先の修正の前の記録。最新は 11 節）

対象: worktree `repo/test-97`、branch `test/97-credential-manager`、PR #116。

#### 10.1 受けた指示（Board の instruction `bb-p0oufy`、Sam 由来）

- PR #116 の `4b9c7b6` の試験 code はレビュー済み。16 件の Red が現行の manifest の未対応で止まる事は確認済み。実装の後に全件を完走させて E2・E3 を検証する方針で良い（現時点で完了としない）。
- 修正は 1 回だけ（下の 10.2）。余計な再 build・追加の調査はしない。
- Development は GraphQL の `addCloseIssueReferences` で紐付ける。
- 固定の head・PR・期待値を提出して終了する。#96 で実行するまで追加の作業はしない。

#### 10.2 実施した事（commit `b20d434`。変えたのは `packages/superbash/tests/credential_manager.rs` だけ。製品の code は変えていない）

- `assert_code`: 文字列の contains をやめ、`isError` と `structuredContent.code` の完全一致で判定する。protocol の誤り（transport の段の拒否）で返った時は通さない（`Out.transport`）。T-58 の生の POST の判定は別の判定のまま変えていない。
- T-41: 登録の結果は `status=failed` と `structuredContent.code=store_failed` で判定する。`isError=true` は必須にしない（#82 との確定）。後の実行の `not_registered` は `assert_code` のまま。
- T-38: project の登録の前に、保存の根に file が 1 つも作られていない事を足した（合成の値の検索も残した）。
- T-40（`--sandbox`）: 葉と登録コマンドが保存の根を辿って file の読取りを試す `rootRead`（`files`・`hasSecret`）を足した。登録を 2 回（t1・t2）行い、2 回目の登録コマンドと葉は、既に在る record に対して試す。host の側で record の file が在る事を先に確かめる。読めた file が 1 つでもあれば失敗とする。
- Development の紐付け: `addCloseIssueReferences`（`issueId` と `pullRequestIds`）で作った。読み戻しで、PR #116 の `closingIssuesReferences` に #97、Issue #97 の `closedByPullRequestsReferences`（`userLinkedOnly:true`）に `#116 OPEN develop` を確認した。8.2・9.2 の「未成立」は解消した。
- 着手しかけていた、仮の読込みを通す調査（worktree `repo/scratch-97`）は中止した。`git worktree list` に `scratch-97` は無い。

#### 10.3 検証の結果（ローカル。GitHub Actions は使っていない）

- `cargo fmt --all -- --check`: 差分なし（終了コード 0）。
- `cargo clippy -p superbash --test credential_manager -- -D warnings`: 終了コード 0。
- `cargo test --test credential_manager`（修正の後に 1 回）: 0 passed、16 failed。出力に `unknown field` がある。止まる段は修正の前と同じ（toolset の読込み）。
- この branch の Actions の run: `gh run list` で 0 件。

#### 10.4 未検証（完了として扱わない）

- 読込みより先の assert は、今回足した分も含めて 1 度も実行されていない。E2・E3 は未チェックのまま。
- T-40 の `rootRead` は、現行の sandbox（project の scope dir を write に足す動作。3 節）では成り立たない可能性がある。その時は失敗として扱い、製品の変更はこの branch では行わない。
- 7.3 の、仕様に明記の無い前提（`PROBE-OUT <JSON>`、記録を書く場所、U-5）は変わっていない。加えて、`structuredContent.code` と `structuredContent.status` に値が入る事を前提にしている。
- E4: Sam の承認待ち。

#### 10.5 提出する固定値

- PR: #116（基点 develop）。試験 code の固定 commit は `b20d434b86264c7bfbcb8c2f70149e919d6bc277`。この節を足す commit（docs だけ）が PR の head になる。head の SHA は `git rev-parse HEAD` と `gh pr view 116 --json headRefOid` で確かめる。
- 期待値（現時点、基点 `fcd3e4b`）: `cargo test --test credential_manager` は 0 passed、16 failed（`unknown field credentialRef`）。
- 期待値（#96 の実装の後）: 同じ command で 16 passed、0 failed。これを確かめてから E2・E3 をチェックする。
- この節の commit の push の後に、Board（`bb-p0oufy`）へ上の固定値を返信する。送信の成否はこの文書には書けていないので、再開の時に会話の履歴で確かめる。

#### 10.6 次に再開する手順

1. #96 の実装が入るまで、この branch に追加の作業はしない（指示のとおり）。
2. #96 の実装が入った後、`cargo test --test credential_manager` を実行し、16 件を条件ごとに確かめる。試験 code の側の誤りが出たら、この branch で直す。製品の code には触れない。
3. 全件が通った事を確かめてから、Issue #97 の E2・E3 をチェックし、Board と Sam へ報告する。

### 11. T-40 の記録先の限定修正の後の状態（2026-12-31 JST。連絡と cmux の結果は 12 節が最新）

対象: worktree `repo/test-97`、branch `test/97-credential-manager`、PR #116。担当は agent-messenger の名前 `SB-97-credential-manager-test`（旧担当 `m30zsy82` から引継ぎ）。

#### 11.1 受けた指示（Board の instruction `bb-73dvp6`、Sam 由来）

- #96 の実装で 15/16 が合格し、T-40 の `--sandbox` の分だけ、記録の dir `target/tmp/<name>/record` が sandbox の write に入らず記録が 0 行になる。記録先だけを直す。
- 保存の根への書込み・読取りの禁止、env の非露出の期待は弱めない。製品の code・sandbox の実装・他の 15 件は変えない。
- #96 の合成 tree で T-40 だけを実測し、PR #116 へ固定 SHA・差分・合否を出し、#96 へ渡して担当を終える。

#### 11.2 実施した事（commit `07f156d25901d827aa51e50266017b0716d39fac`。変えたのは `packages/superbash/tests/credential_manager.rs` の `prep` と、足した `sandbox_record_dir` だけ）

- `try_root=true`（`cm_t40_sandbox` の 1 件だけ）の時、記録の dir を `/tmp/superbash-test-97/<name>/record` にした。sandbox の既定の write（`/tmp`）に入る場所である。実行の度に消して作り直す。
- 同じ時、保存の根（test の置き場の `home` の下）が `/tmp`・`/private/tmp`・`/var/tmp`・`/private/var/tmp` の中に無い事を前提として assert する（中に在ると、書込みの拒否を確かめられない）。
- `try_root=false` の 15 件の記録の dir は `target/tmp/<name>/record` のまま。assert の期待値は 1 つも変えていない。

#### 11.3 検証の結果（ローカル、macOS の手元 1 台、sandbox-exec。GitHub Actions は使っていない）

- 実測の tree: `repo/impl-96`（`feat/96-credential-manager`、`c16ea801f7dbca4a235eb694afcec88d47f58b4d`）。未追跡の `packages/superbash/tests/credential_manager.rs`（修正の前は `550b507` の版と一致）を修正版で上書きした。追跡 file は変えていない。上書きは #96 の担当（`lymwgw0b`）の了承を得た。
- `cargo test -p superbash --test credential_manager t40_ -- --nocapture`（1 回）: 2 passed、0 failed、14 filtered out。`t40_root_and_secret_are_not_in_env_or_argv` と `t40_sandbox_denies_writes_to_the_root` の 2 件。
- 記録: `/tmp/superbash-test-97/cm_t40_sandbox/record` に `reg-direct.jsonl` 2 行、`probe-use.jsonl` 1 行。
- `cargo fmt --all -- --check`（`repo/test-97`）: 差分なし。`cargo clippy -p superbash --test credential_manager -- -D warnings`（`repo/impl-96` の tree）: 終了コード 0。

#### 11.4 未検証（完了として扱わない）

- 修正版での 16 件の全件の実行はしていない（指示のとおり、T-40 だけ）。他の 15 件の合格は #96 の担当の報告であり、この担当は実行していない。
- Linux（bwrap）での T-40 は未実行。`/tmp` が bwrap の既定の write に入る事は `src/sandbox.rs` の読取りだけで、実測は無い。
- `repo/test-97` の基点（#96 の実装が無い）では、16 件は従来どおり toolset の読込みで止まる見込み（修正の後は未実行）。
- Issue #97 の E2・E3 は未チェック。E4 は Sam の承認待ち。

#### 11.5 提出する固定値

- 試験 code の固定 commit: `07f156d25901d827aa51e50266017b0716d39fac`。差分は `git diff 550b507 07f156d25901d827aa51e50266017b0716d39fac -- packages/superbash/tests/credential_manager.rs`（29 行の追加、1 行の削除）。
- この節を足す commit（docs だけ）が PR #116 の head になる。head の SHA は `git rev-parse HEAD` と `gh pr view 116 --json headRefOid` で確かめる。
- Board（`bb-73dvp6`）への結果の返信、#96（`lymwgw0b`）への引渡しの連絡は、この節の push の後に行う。送信の成否はこの文書には書けていないので、再開の時に会話の履歴で確かめる。
- Board の instruction `bb-5avhfm`（cmux の対象 UUID `D1B4FFF0-BD39-4C58-9611-3CC384CECFBC` の枠だけ、条件を満たす時に `/new` と enter を各 1 回）は、この節を書いた時点で未実施。実施の有無は会話の履歴で確かめる。

#### 11.6 次に再開する手順

1. `git log --oneline -3` と `gh pr view 116 --json headRefOid` で、push 済みの head を確かめる。
2. #96 の担当が、PR #116 の head の `credential_manager.rs` で 16 件を実行し、全件が通った事を確かめてから、Issue #97 の E2・E3 をチェックする。
3. 試験 code の側の誤りが出たら、この branch で直す。製品の code には触れない。期待値は弱めない。

### 12. 旧: 連絡と cmux の操作の結果（最新は 13 節。2026-12-31 02:21 JST の後。11 節の後に行った連絡と cmux の操作）

11 節の試験 code・検証の結果は変わっていない。11.5 で「この文書には書けていない」とした 2 点の結果をここに記す。この節が最新である。

#### 12.1 実施した事と確認できた事実

- PR #116 の head が `b4f915ec0286470e750c3f9316cf81aa903e91c3` になった事を、`gh pr view 116` と `git ls-remote origin refs/heads/test/97-credential-manager` で確かめた（この節を足す commit でさらに 1 つ進む）。
- Board（`l5xjc8hf`、instruction `bb-73dvp6`）へ、合否・固定 SHA・差分・未検証の項目を返信した。agent-messenger の応答は `Message sent`（pull）。相手が読んだ事は確かめていない。
- #96 の担当（`lymwgw0b`）へ引渡しの連絡を送った。応答は `Message sent`（pull）。相手が読んだ事は確かめていない。以後、この担当は `repo/impl-96` に触れない。
- Board の instruction `bb-5avhfm`: cmux の対象 `D1B4FFF0-BD39-4C58-9611-3CC384CECFBC`（workspace `workspace:1000060000`、PID 2700 の jai-tui）だけに、`/new` と enter を各 1 回送った（2026-12-30T17:21:08Z〜09Z、`--force` なし、どちらも rc=0）。
  - 送信の直前の判定: surface の UUID が PID 2700 の env と一致、入力欄は空、応答中・質問・許可の表示なし、stat `S+`、子は agent-messenger の常駐の鎖（2701→2756→2758）だけ。
  - 送信の後: 画面に「新しい会話」、入力欄は空、PID 2700 の lstart は送信の前と一致、peer 2758 は生存。
  - 記録: 作業 dir の `.scratch/cmux-new-bb-5avhfm.txt`（repo の外、未追跡）。
  - 他の枠には送っていない。

#### 12.2 変更 file

- この節の追記（`docs/handoff-97-credential-manager-tests.md`）だけ。試験 code・製品の code は 11 節から変えていない。

#### 12.3 未検証・残作業（完了として扱わない）

- 11.4 の項目はそのまま残る（修正版での 16 件の全件、Linux の bwrap での T-40、Issue #97 の E2・E3、E4 の Sam の承認）。
- `bb-5avhfm` の結果の Board への返信は、この節の push の後に送る。送信の成否は会話の履歴で確かめる。
- 対象の枠の画面の末尾に、`/new` の前は「背景ジョブの終了・成功は未確認」の表示があった。実行中の子 process は無かったが、その背景ジョブの結果そのものは確かめていない。

#### 12.4 次に再開する手順

1. `git log --oneline -3` と `gh pr view 116 --repo agent-hand/superbash --json headRefOid` で head を確かめる。
2. agent-messenger の未読を読み、Board・#96 からの追加の指示が無いかを確かめる。
3. 以後は 11.6 の 2・3 のとおり。

### 13. 旧: PR #116 の時点の状態（2026-12-31 JST。T-40 の記録先を一意の一時 dir にした後。最新は 14 節）

対象: worktree `repo/test-97`、branch `test/97-credential-manager`、PR #116。11 節・12 節は旧い状態の記録として残す。

#### 13.1 受けた指示（Board の instruction `bb-j5e0an`、Sam 由来）

- `07f156d` の記録先の変更は正しいが、`sandbox_record_dir` が固定の `/tmp/superbash-test-97/<name>/record` を `remove_dir_all` しており、同時の試験の衝突と残置の恐れがある。
- 一意の一時 dir を使い、自身が作った dir だけを終了の時に撤収する最小の修正にする。他の 15 件・保存の根の禁止の期待値・製品の code は変えない。
- T-40 の 2 件を 1 回確かめ、固定 SHA を出して #96 へ渡し、担当を終える。`/new` は依頼済みの 1 回だけ（12 節のとおり実施済み。追加の送信はしていない）。

#### 13.2 実施した事（commit `9a39d959b49e986d373c0cf255caf38b4c22847a`。変えたのは `packages/superbash/tests/credential_manager.rs` だけ）

- `sandbox_record_dir` は、`/tmp/superbash-test-97-<name>-<pid>-<nanos>-<n>` を mode 0700 の `create_dir` で新しく作る。既に在る時は別の名前で作り直す（最大 100 回）。既に在る dir は使わず、消しもしない。その下に `record` を作る。
- 足した `TmpDir` が `Drop` でその dir だけを消す。`Prep` の `_tmp` に持たせたので、試験の終了の時（panic の時も含む）に撤収する。
- `try_root=false` の 15 件は `_tmp` が `None` で、記録の dir は `target/tmp/<name>/record` のまま。assert の期待値は 1 つも変えていない。
- 差分: `git diff 07f156d 9a39d95 -- packages/superbash/tests/credential_manager.rs` は 39 行の追加、12 行の削除。`550b507` からは 56 行の追加、1 行の削除。

#### 13.3 検証の結果（ローカル、macOS の手元 1 台、sandbox-exec。GitHub Actions は使っていない）

- 実測の tree: `repo/impl-96`（`feat/96-credential-manager`、実行の時の HEAD は `595853e159607967aec5fde1879f2755717494da`）。未追跡の `packages/superbash/tests/credential_manager.rs` を修正版で上書きした（上書きの前は `07f156d` の版と一致、上書きの後は `9a39d95` の版と一致）。追跡 file は変えていない。#96 の担当（`lymwgw0b`）の「上書き可」の連絡を受け、`repo/impl-96` を cwd に持つ cargo・rustc が無い事を確かめてから行った。
- `cargo test -p superbash --test credential_manager t40_ -- --nocapture`（1 回）: 2 passed、0 failed、14 filtered out。`t40_root_and_secret_are_not_in_env_or_argv` と `t40_sandbox_denies_writes_to_the_root`。
- 残置: 実行の前後とも `/tmp/superbash-test-97-cm_*` は 0 個。
- `cargo fmt --all -- --check`（`repo/test-97`）: 差分なし。`cargo clippy -p superbash --test credential_manager -- -D warnings`: `repo/test-97` と `repo/impl-96` の tree のどちらも終了コード 0。
- 旧い版が残した `/tmp/superbash-test-97`（中身が `cm_t40_sandbox` だけである事を確かめた）と、cmux の画面の写し `/tmp/superbash-test-97-screen.txt` を消した。

#### 13.4 未検証（完了として扱わない）

- 修正版（`9a39d95`）での 16 件の全件の実行はしていない（指示のとおり、T-40 の 2 件だけ）。#96 の担当の「16 件とも通過」の報告は `07f156d` の版の物である。
- 同時に走る試験との衝突が起きない事、panic の時の撤収は、code の作りからの見込みで、実測は無い。
- Linux（bwrap）での T-40 は未実行。
- Issue #97 の E2・E3 は未チェック。E4 は Sam の承認待ち。

#### 13.5 提出する固定値と連絡

- 試験 code の固定 commit: `9a39d959b49e986d373c0cf255caf38b4c22847a`。
- この節を足す commit（docs だけ）が PR #116 の head になる。`git rev-parse HEAD` と `gh pr view 116 --repo agent-hand/superbash --json headRefOid` で確かめる。
- `bb-5avhfm`（`/new` の結果）と `bb-j5e0an` の受領は、Board（`l5xjc8hf`）へ返信した（応答は `Message sent`。相手が読んだ事は確かめていない）。
- `bb-j5e0an` の結果の Board への返信と、#96 への新しい固定 SHA の連絡は、この節の push の後に送る。送信の成否はこの文書には書けていないので、会話の履歴で確かめる。

#### 13.6 次に再開する手順

1. `git log --oneline -3` と `gh pr view 116 --repo agent-hand/superbash --json headRefOid` で head を確かめる。
2. agent-messenger の未読を読み、Board・#96 からの追加の指示が無いかを確かめる。指示が無ければ、この担当の作業は無い（担当は終了）。
3. #96 の担当が `9a39d95` の `credential_manager.rs` で 16 件を実行し、全件が通った事を確かめてから、Issue #97 の E2・E3 をチェックする。
4. 試験 code の側の誤りが出たら、この branch で直す。製品の code には触れない。期待値は弱めない。

### 14. 最新状態（2026-12-31 JST。指示 `bb-sqg8y9`。ADR 0001 に沿った期待の再設定。15 節が最新）

13 節までは旧 PR #116（branch `test/97-credential-manager`）の記録で、そのまま残す。この節は別の branch の作業である。

#### 14.1 対象

- 指示: Board（`l5xjc8hf`）の中継 `bb-sqg8y9`（from `sam-http`）。担当の名前は `SB-97-credential-manager-adr-test`。
- branch: `test/97-credential-manager-adr`。worktree: `repo/test-97-adr`。分岐元: `9cac5c6`。
- 正本: ADR 0001（`docs/adr/0001-credential-connection-source-key.md`）と、develop `0b8ae795` の `docs/specs/credential-key.md` 4.6・4.7 節。
- 実測の対象: 機能別合成 `c265dde`（detached の tree `.scratch/t97-adr-on-c265`。試験 file だけをこの branch の版に置き換えた）。

#### 14.2 実施内容（変更は `packages/superbash/tests/credential_manager.rs` だけ）

- 合成の toolset を、登録の送信先と利用の葉が同じ最上位の command（`probe`・`probe-nf`）の下に在る形へ組み替えた。葉の `targetBinding` から `targetArg` を除いた。
- 別の最上位（`cross`・`other`）を足し、別の最上位からの登録と利用の拒否を確かめる。
- 期待の再設定:
  - T-34 `t34_target_arg_is_not_a_storage_axis`: 実行引数の対象が違っても同じ一件を受け取る（D3）。旧い期待（t2 は `not_registered`）は撤回。
  - T-35 `t35_unit_is_top_command`: 同じ最上位の葉どうしは同じ資格情報、別の最上位の葉は `not_registered`。
  - T-36・T-37・T-38: header の無い接続は登録も実行も `scope_unbound` で、保存の根に file を作らない（D2）。旧いセッション単位の保存の期待は撤回。T-38 の後半（project の登録は再起動の後も残る）は変えていない。
  - T-57 `t57_returned_target_is_not_a_storage_axis`: 返った `target` は保存にも lookup にも使わない（D3）。旧い期待（t8 は `not_registered`）は撤回。
  - 追加 `adr0001_other_top_command_cannot_reach_the_credential`・`adr0001_one_record_per_key_and_command`。2 つ目の登録が置換か拒否か（D4 の未決定）は判定していない。
- 撤回の根拠は、試験 file の冒頭と、それぞれの試験の説明に残した。
- T-28・T-31・T-32・T-33・T-39・T-40（2 件）・T-41・T-42・T-58 の期待は変えていない（呼出しの名前だけ、新しい fixture の並びに合わせた）。

#### 14.3 検証の結果

- `c265dde` の上で `cargo test -p superbash --test credential_manager` を 1 回実行した。18 件中 18 件が通過、失敗 0（macOS、sandbox-exec）。
- 同じ tree で `cargo clippy -p superbash --test credential_manager -- -D warnings` と `cargo fmt --all -- --check` が通過した。
- 全件の実行の前に、fixture の確認として T-31 の 1 件だけを先に実行した（通過）。

#### 14.4 未検証・未実施（完了として扱わない）

- 固定製品 `0c3c8610` だけの tree、PR #152 の head `97b5811` の上では実行していない。実行は `c265dde` の上だけである。
- Linux（bwrap）では未実行。
- この branch の分岐元 `9cac5c6` の製品 code の上では実行していない（ADR 0001 の製品の変更が無いので、通らない見込み。実測は無い）。
- T-41 が旧い版で 0 回だった原因の記述は、この節には無い（`c265dde` の上で T-41 が通過した事だけが事実である）。
- merge・Close・Actions・製品の変更はしていない。#137 の試験 file と、旧 PR #116 の branch には触れていない。

#### 14.5 commit・PR・連絡

- 試験 code の commit: `33ec3a14aa56a3c8a60989d855973bb9c1ec26d5`。14.1〜14.4 節と 14.6 節を足した docs の commit: `fb0e08c921e6d1a65141f02c85675dea94059ccc`。
- PR: https://github.com/agent-hand/superbash/pull/155 （base `integration/80-06-credential-manager`、本文に `Closes #97`、#152 と旧 #116 への相互リンク）。branch は push 済み。
- この行を足す commit（docs だけ）が PR の head になる。`gh pr view` の `headRefOid` で確かめる。
- PR #152 の head は、指示の時点の `97b5811` から、PR の作成の時点で `5c1ed06` に進んでいた。実行は `c265dde` の上だけで、`5c1ed06` の上では未実行である。
- Board（`l5xjc8hf`）への結果の返信は、この行の push の後に送る。送信の成否はこの文書には書けていないので、会話の履歴で確かめる。

#### 14.6 次に再開する手順

1. `git -C repo/test-97-adr status --short` と `git log --oneline -3` で、commit の有無を確かめる。
2. `gh pr list --repo agent-hand/superbash --head test/97-credential-manager-adr --json number,headRefOid,baseRefName` で PR の head を確かめる（PR は作成済み。14.5 節）。もし無ければ push して、base `integration/80-06-credential-manager`、本文に `Closes #97` と旧 PR #116・PR #152 への相互リンクを入れて作る。
3. Board（`l5xjc8hf`）へ `bb-sqg8y9` の結果（全件の合否、PR、SHA）を返信する。
4. 製品の側が変わった時は、新しい固定 candidate の上で全件を実行し直す。期待値は弱めない。製品の code には触れない。

### 15. 旧: PR #155 の時点の状態（2026-12-31 JST。指示 `bb-dl799o`・`bb-p7v7av`。最新は 16 節。14 節はその前の状態）

#### 15.1 実施内容

- `bb-dl799o`: PR #155 と Issue #97 の Development の連結を、GraphQL の `addCloseIssueReferences` で 1 回だけ実行した（本文の `Closes #97` だけでは連結されていなかった。PR の宛先が既定 branch `main` ではない）。`5c1ed06` の上での再実行はしていない（指示による）。
- `bb-p7v7av`: T-40 sandbox（`t40_sandbox_denies_writes_to_the_root`）だけを補正した。旧い形は、同じ接続元キー・同じ最上位 `probe` へ t1・t2 の順に `register_ok` を 2 回必須にしていた。再登録が置換か拒否かは ADR 0001 D4 で未決定なので、2 回目を、未登録の別の最上位 `probe-nf` の初回の登録へ置き換えた。
  - 保存の根の読取り（`rootRead.files` が 0、`hasSecret` が false）と書込み（`rootWrite` が false）の判定は、`reg-direct` の 1 行と `reg-nofield` の 1 行の両方に、変えずに掛けている。`reg-nofield` の登録プロセスは、`probe` の record が在る状態で起きる。
  - 葉（`probe probe-use`）の判定は変えていない。ほかの試験は変えていない。
  - `adr0001_one_record_per_key_and_command` は 2 つ目の登録の結果を固定していない（`33ec3a1` の時点からそうで、今回は変えていない）。
- 変更の commit: `287ec5a883f836f708008bd41a155b528c65a54b`（試験 file の blob `02a327b45ae050fd3dc4bc07bd1d51bf2635ea96`。`33ec3a1` の blob は `b5d1f9952affe614d9ef9f6b42ee827a1da135f3`）。差は +17 -4 で、T-40 sandbox の本体だけ。この試験より後ろの行番号は `33ec3a1` より 13 行ずれる。

#### 15.2 検証の結果

- `c265dde` の tree に blob `02a327b` の試験 file を置き、`cargo test -p superbash --test credential_manager t40_sandbox_denies_writes_to_the_root -- --exact` を 1 回実行した。1 件通過、失敗 0（macOS、sandbox-exec）。
- 同じ tree で `cargo clippy -p superbash --test credential_manager -- -D warnings` と `cargo fmt --all -- --check` が通過した。
- Development の連結の読み戻し（mutation の後）: PR #155 の `closingIssuesReferences` に #97、#97 の `closedByPullRequestsReferences` に #116 と #155、#97 の timeline に `connected`（2026-12-30T22:46:50Z）。#97 は OPEN、PR #155 は OPEN。

#### 15.3 新旧の試験の対応（旧 `9cac5c6` の blob `22cb88b` → 新 `33ec3a1` の blob `b5d1f99`。行番号はそれぞれの blob のもの）

- 期待を変えていない（本体の差は、呼出しの名前 `probe-direct`→`probe`、`probe-use`→`probe probe-use` 等だけ）: T-31 L598-606→L665-673、T-32 L610-618→L677-685、T-33 L622-631→L689-698、T-39 L729-751→L822-844、T-40 env/argv L755-786→L848-879、T-41 L836-868→L929-961、T-42 L872-887→L965-980、T-58 L905-947→L1005-1047、T-28 L951-973→L1051-1073。
- T-40 sandbox L791-832→L884-925 は、`33ec3a1` では名前だけの差。`287ec5a` で 15.1 の補正をした。
- 期待を再設定して改名: T-34 L635-643→`t34_target_arg_is_not_a_storage_axis` L705-713、T-35 L647-655→`t35_unit_is_top_command` L718-730、T-36 L659-670→`t36_no_header_is_scope_unbound_not_per_session` L736-755、T-37 L674-688→`t37_no_header_and_project_do_not_cross` L761-776、T-38 L692-725→`t38_no_header_stores_nothing_and_project_survives_restart` L782-818、T-57 L891-901→`t57_returned_target_is_not_a_storage_axis` L987-1001。
- 追加: `adr0001_other_top_command_cannot_reach_the_credential` L1078-1122、`adr0001_one_record_per_key_and_command` L1128-1164。
- T-36〜38 の header の無い接続の対照:
  - 旧 T-36: L664 で n1 が `register_ok`、L666 で n1 が受け取り、L668 で n2 が `not_registered`。新: L742-743 で n1 の登録の送信が `scope_unbound`、L744 で登録コマンドは 0 回、L746・L748 で n1・n2 の実行が `scope_unbound`、L751 で保存の根に file が無い。
  - 旧 T-37: L679 で n1 が `register_ok`、L681・L686 が `not_registered`。新: L766-767 で n1 の登録の送信が `scope_unbound`、L769 で project の側は `not_registered`、L771 で a1 が `register_ok`、L774 で header の無い接続の実行が `scope_unbound`。
  - 旧 T-38: L696 で n1 が `register_ok`、L700 で繋ぎ直した n1 が `not_registered`。新: L787-788 で登録の送信が `scope_unbound`、L793 で繋ぎ直した n1 が `scope_unbound`、L797 で保存の根に file が無い。後半（L808-817。project の登録は再起動の後も残る）は旧 L715-724 と同じ期待。

#### 15.4 未検証・未実施（完了として扱わない）

- blob `02a327b` の試験 file での 18 件の全件の実行はしていない。18 件中 18 件の通過は blob `b5d1f99`（`33ec3a1`）の結果で、`02a327b` で実行したのは T-40 sandbox の 1 件だけである。
- `5c1ed06`、確定後の #152 の head、固定製品 `0c3c8610` だけの tree、PR の base `9cac5c6` の製品 code の上では実行していない。最終の製品候補の上での全件の実行は #96 の実装者の側（`bb-dl799o`）。
- Linux（bwrap）では未実行。
- merge・Close・Actions・製品の変更はしていない。

#### 15.5 commit・PR・連絡

- この節を足す commit（docs だけ）が PR #155 の head になる。`gh pr view 155 --repo agent-hand/superbash --json headRefOid` で確かめる。
- PR #155 の本文には、この節の push の後に追補（T-40 の補正と、全件は `33ec3a1` の結果である事）を足す。足せたかどうかは本文の読み戻しで確かめる。
- Board（`l5xjc8hf`）への `bb-dl799o`・`bb-p7v7av` の結果の返信は、push の後に送る。送信の成否はこの文書には書けていないので、会話の履歴で確かめる。

#### 15.6 次に再開する手順

1. agent-messenger の未読を読む。
2. `git -C repo/test-97-adr status --short` と `gh pr view 155 --repo agent-hand/superbash --json state,headRefOid,closingIssuesReferences` で状態を確かめる。
3. 製品の側が確定して全件の実行を指示された時は、その候補の tree に `packages/superbash/tests/credential_manager.rs`（PR #155 の head のもの）だけを置いて `cargo test -p superbash --test credential_manager` を実行する。期待値は弱めない。製品の code には触れない。

### 16. 合成の fixture の最終補正（2026-12-31 JST。指示 `bb-vhlsbh`。16.6・16.7 の最新は 17 節。15 節はその前の状態）

対象: worktree `repo/test-97-fixture`、branch `test/97-validated-manifest-fixture`（`07163a33b3925a52a84ce54331f77d41c973380a` から作成）。旧い PR #116・#155 と、その branch・worktree（`repo/test-97`・`repo/test-97-adr`）は変えていない。

#### 16.1 受けた指示（Board の instruction `bb-vhlsbh`、Sam 由来）

- 共通の合成の fixture の `cross.register.credentialRef` を一意の値にする。`submit.command` は別の最上位の `probe reg-direct` のままにし、別の最上位の登録の拒否・実行の拒否・既存の 18 件の条件は保つ。
- 重複した登録の宣言は、別の合成の fixture で `ToolConfig::load` の拒否を独立に assert する。
- 製品・他の試験は変えない。専用の worktree・branch、隔離した合成の tree で 18+1 件を 1 回だけ実行する。試験だけの PR（既存の統合枝、`Closes #97`、正式の Development）。実 API・秘密・Actions は使わない。自分が生成した target は完了の時に撤収する。

#### 16.2 確認できた事実（照合）

- `origin/integration/80-06-credential-manager` の head は `07163a33`（PR #155 の merge）。試験 file の blob は `02a327b45ae050fd3dc4bc07bd1d51bf2635ea96`。
- `193380b` の `packages/superbash/src/config.rs` 417–461 行の `validate_registration` は、`register.credentialRef` が toolset の中で重複すると読込み（`ToolConfig::load`）で誤りにする。`193380b` と `a3547e0b` の間で `config.rs` の差は無い。
- `docs/specs/credential-interface.md`（`a3547e0b` の版）287 行: `register.credentialRef` は toolset の中で重複しない。検査は toolset の読込みの時に行う【提案】。
- blob `02a327b` の共通の fixture は、`probe` と `cross` の両方が `credentialRef: "probe"` を宣言していた。
- `07163a33` の `config.rs` には `validate_registration` が無い（`grep` で確かめた。在るのは `check_credentials`）。
- `a3547e0b` の `packages/superbash/src/mcp/apps.rs` 293–300 行: `credentialRef` を宣言した登録は、宣言した要素と送信先が同じ最上位に属する時だけ受ける。

#### 16.3 実施した事（commit `4ac9e694f6201352f3814371b854fd38dc89c0ab`。変えたのは `packages/superbash/tests/credential_manager.rs` だけ。blob `9b81a8adac243cff32a38c6d1df2b5c7b100b976`）

- 共通の fixture の `cross` の `credentialRef` を `"probe"` から `"cross"` にした。`submit.command` は `probe reg-direct` のまま。
- 試験 `register_credential_ref_duplicate_is_rejected_at_load` を 1 件足した（`#[test]`。server・登録・実行は使わない）。共通の fixture が `ToolConfig::load` を通る事、`cross` の `credentialRef` が `cross` で送信先が `probe reg-direct` である事を確かめ、`cross` の `credentialRef` だけを `probe` に戻した別の合成の toolset（`credential-tools-dup`）を `ToolConfig::load` が誤りにし、その文に `credentialRef` が在る事を assert する。
- 冒頭の説明と `cross` の注釈に、上の事を書いた。`use superbash::config::ToolConfig;` を足した。
- 既存の 18 件の本体と assert は変えていない。差分は `git diff 07163a33 4ac9e694f6201352f3814371b854fd38dc89c0ab -- packages/superbash/tests/credential_manager.rs`（49 行の追加、2 行の削除）。

#### 16.4 検証の結果（ローカル、macOS の手元 1 台、sandbox-exec。GitHub Actions は使っていない）

- 実測の tree: 新しく作った隔離の worktree `.scratch/t97-fixture-synth`（`a3547e0b42d07364f3b6741f815b2df6c1fc0b10` の detached HEAD）に、blob `9b81a8a` の試験 file だけを置いた。`CARGO_TARGET_DIR` はその worktree の中の `target`。#96 の実装者の worktree と `.scratch/sb96-fa-join` には触れていない。
- `cargo test -p superbash --test credential_manager` を 1 回だけ実行した（2026-12-31T00:05:11Z〜00:05:17Z）。19 passed、0 failed、0 ignored、0 filtered out。既存の 18 件と追加の 1 件。log は作業 dir の `.scratch/t97-fixture-test.log`（repo の外、未追跡）。
- 実行の前後とも `/tmp` の `superbash-test-97*` は 0 個。
- `rustfmt --edition 2024 --check packages/superbash/tests/credential_manager.rs`: 終了コード 0。
- `cargo clippy -p superbash --test credential_manager -- -D warnings`: 終了コード 101。指摘は製品の `packages/superbash/src/mcp/exec.rs:351`（`too_many_arguments`、`a3547e0b` の tree）の 1 件で、製品は変えていない。`-D warnings` を外した clippy は終了コード 0 で、指摘の場所は同じ 1 か所だけ（試験 file への指摘は出ていない）。

#### 16.5 未検証・未実施（完了として扱わない）

- 統合枝の head `07163a33` の製品 code の上では実行していない。`07163a33` の `config.rs` には `validate_registration` が無いので、追加の 1 件はそこでは通らない見込み（実測は無い）。
- `193380b` の tree では実行していない（`config.rs` が `a3547e0b` と同じである事だけ確かめた）。
- Linux（bwrap）では未実行。2 回目の実行はしていない（指示のとおり 1 回だけ）。
- merge・Close・Actions・製品の変更はしていない。Issue #97 の E2・E3 のチェックと E4 の承認は、この担当では行っていない。

#### 16.6 PR・連絡・撤収

- PR の作成（base `integration/80-06-credential-manager`、`Closes #97`）、Development の連結、Board（`l5xjc8hf`）への結果の返信、`.scratch/t97-fixture-synth` と `target` の撤収は、この節の push の後に行う。結果は 17 節に追記する。17 節が無い時は、未実施として扱い、`gh pr list --repo agent-hand/superbash --head test/97-validated-manifest-fixture --state all` と会話の履歴で確かめる。

#### 16.7 次に再開する手順

1. agent-messenger の未読を読む。
2. `git -C repo/test-97-fixture status -sb` と `gh pr list --repo agent-hand/superbash --head test/97-validated-manifest-fixture --state all --json number,state,headRefOid` で状態を確かめる。
3. PR が無い時は作成する（base `integration/80-06-credential-manager`、本文に `Closes #97`）。Development の連結は `closingIssuesReferences` の読み戻しで確かめ、無い時は 15.1 と同じ方法で 1 回だけ連結する。
4. 試験 code の側の誤りが出たら、この branch で直す。製品の code には触れない。期待値は弱めない。

### 17. PR #168 の作成・Development の連結・撤収の後の状態（2026-12-31 JST。指示 `bb-vhlsbh`。17.3 の後ろ 2 項と 17.4 の最新は 18 節）

対象: worktree `repo/test-97-fixture`、branch `test/97-validated-manifest-fixture`。試験の code と 16.4 の検証の結果は 16 節のままで、変えていない。

#### 17.1 実施内容と確認できた事実

- branch `test/97-validated-manifest-fixture` を push した（新規の branch。16 節までの head は `8449493db1ba7f5d9288fc427fd11a7597381a85`、試験の commit は `4ac9e694f6201352f3814371b854fd38dc89c0ab`）。
- PR #168 を作成した（https://github.com/agent-hand/superbash/pull/168 。base `integration/80-06-credential-manager`、本文に `Closes #97`、draft では無い）。作成の直後の読み戻し: OPEN、変更の file は `docs/handoff-97-credential-manager-tests.md` と `packages/superbash/tests/credential_manager.rs` の 2 つだけ。
- 作成の直後、PR #168 の `closingIssuesReferences` は空だった。GraphQL の `addCloseIssueReferences`（`issueId` `I_kwDOV2rQLs8AAAABuG3Xlg`、`pullRequestIds` `PR_kwDOV2rQLs8AAAABbsiYdA`）を 1 回だけ実行した（2026-12-31T00:07:15Z、終了コード 0、応答 `{"data":{"addCloseIssueReferences":{"clientMutationId":null}}}`）。取り消しは `removeCloseIssueReferences`。
- 読み戻し（mutation の後）: PR #168 の `closingIssuesReferences` に #97。Issue #97 の `closedByPullRequestsReferences` に #116（MERGED）・#155（MERGED）・#168（OPEN）。Issue #97 は OPEN。
- 旧い PR: #116 は MERGED で head `32acb139630521a2af12bd28052f927cebfb35dc`、#155 は MERGED で head `88e896d738c5eb49ec9b73a3186969bd4db1cbeb`。この作業の前後で同じ。統合枝 `integration/80-06-credential-manager` の head は push の直後の `ls-remote` で `07163a33` のまま。
- 撤収: 隔離の worktree `.scratch/t97-fixture-synth`（その中の `target` 約 1.4G を含む）を `git worktree remove --force` で消した。消した後、dir が無い事と `git worktree list` に載っていない事を確かめた。`/tmp` の `superbash-test-97*` は 0 個。
- 残した物（作業 dir の `.scratch`、repo の外、未追跡、小さい text）: `t97-fixture-test.log`（19 件の実行の log）、`t97-fixture-clippy.log`、`t97-fixture-edit.py`、`t97-fixture-handoff16.py`、`t97-fixture-handoff17.py`、`t97-fixture-pr-body.md`。

#### 17.2 変更ファイル

- `packages/superbash/tests/credential_manager.rs`（commit `4ac9e69`）。
- `docs/handoff-97-credential-manager-tests.md`（16 節の commit `8449493`、この 17 節の commit）。
- 製品の code・他の試験・他の branch は変えていない。

#### 17.3 未検証・未実施（完了として扱わない）

- 16.5 のとおり（`07163a33` の製品 code の上・`193380b` の tree・Linux（bwrap）では未実行、実行は 1 回だけ）。
- PR #168 の merge・Issue #97 の Close・E2〜E4 のチェックはしていない。GitHub Actions の結果は見ていない（使わない指示）。
- この 17 節の push の後の PR #168 の head は、この文書には書けていない。`gh pr view 168 --repo agent-hand/superbash --json headRefOid` で確かめる。
- Board（`l5xjc8hf`）への `bb-vhlsbh` の結果（固定 SHA・合否・終了）の返信は、この節の push の後に送る。送信の成否はこの文書には書けていないので、会話の履歴で確かめる。

#### 17.4 次に再開する手順

1. agent-messenger の未読を読む。Board・Sam からの追加の指示が無ければ、この担当の作業は無い。
2. `gh pr view 168 --repo agent-hand/superbash --json state,headRefOid,closingIssuesReferences` と `git -C repo/test-97-fixture status -sb` で状態を確かめる。
3. 別の製品の候補の上での実行を指示された時は、その候補の tree を新しい隔離の worktree に作り、`packages/superbash/tests/credential_manager.rs`（PR #168 の head のもの）だけを置いて `cargo test -p superbash --test credential_manager` を実行する。終わったら worktree と `target` を撤収する。
4. 試験 code の側の誤りが出たら、この branch で直す。製品の code には触れない。期待値は弱めない。

### 18. Board への終了報告の後の状態（2026-12-31 JST。指示 `bb-vhlsbh`。PR #168 と Issue #97 の状態は古い。最新は 19 節）

対象: worktree `repo/test-97-fixture`、branch `test/97-validated-manifest-fixture`。試験の code（commit `4ac9e69`、blob `9b81a8adac243cff32a38c6d1df2b5c7b100b976`）と 16.4 の検証の結果は変えていない。この節は docs だけの追記である。

#### 18.1 17 節の push の後に確認できた事実

- 17 節の commit は `93cc729388c7909d480aabacf72dc93182cb09cb`。push の後の読み戻しで、PR #168 の head は `93cc729`、OPEN、draft では無い、base `integration/80-06-credential-manager`、`closingIssuesReferences` に #97、変更の file は 2 つ（`docs/handoff-97-credential-manager-tests.md`、`packages/superbash/tests/credential_manager.rs`）。push の直後の 1 回目の読み戻しは head `8449493` を返し、5 秒後の読み直しで `93cc729` になった。
- 統合枝 `integration/80-06-credential-manager` の head は `07163a33` のまま。Issue #97 は OPEN。
- `repo/test-97-fixture` の作業 tree は clean で、origin と同じ head。隔離の worktree `.scratch/t97-fixture-synth` は dir も `git worktree list` の行も無い。
- Board（`l5xjc8hf`）へ `bb-vhlsbh` の終了報告（固定 SHA・合否・照合・Development・未検証・撤収）を agent-messenger で送った。道具の応答は `Message sent to bantou-board (l5xjc8hf) (delivery: pull)`。報告に書いた PR の head は `93cc729`。Board の側で読まれたかは確かめていない。

#### 18.2 未検証・未実施（完了として扱わない）

- 16.5 のとおり（`07163a33` の製品 code の上・`193380b` の tree・Linux（bwrap）では未実行、実行は 1 回だけ）。
- PR #168 の merge・Issue #97 の Close・E2〜E4 のチェックはしていない。GitHub Actions の結果は見ていない。
- この 18 節の commit で PR #168 の head は `93cc729` から進む（docs だけ）。新しい head と、それを Board へ伝えたかは、この文書には書けていない。`gh pr view 168 --repo agent-hand/superbash --json headRefOid` と会話の履歴で確かめる。

#### 18.3 次に再開する手順

1. agent-messenger の未読を読む。Board・Sam からの追加の指示が無ければ、この担当の作業は無い。
2. `gh pr view 168 --repo agent-hand/superbash --json state,headRefOid,closingIssuesReferences` と `git -C repo/test-97-fixture status -sb` で状態を確かめる。`git diff 4ac9e69 HEAD -- packages` が空である事（試験の code が 16 節のままである事）も確かめる。
3. 別の製品の候補の上での実行を指示された時は、17.4 の手順 3 のとおりにする。
4. 試験 code の側の誤りが出たら、この branch で直す。製品の code には触れない。期待値は弱めない。

### 19. PR #168 の merge と Issue #97 の Close の後の状態（2026-12-31 JST。19.2 の 1 項目と 19.3 の最新は 20 節）

対象: worktree `repo/test-97-fixture`、branch `test/97-validated-manifest-fixture`。試験の code（commit `4ac9e69`、blob `9b81a8adac243cff32a38c6d1df2b5c7b100b976`）は変えていない。この節は docs だけの追記である。

#### 19.1 確認できた事実（2026-12-31T00:09:51Z の読み取り）

- PR #168 は MERGED。`mergedAt` は 2026-12-31T00:09:08Z、`mergedBy` は `tamamushi`、merge commit は `ef092c7ea10ae7334c83720689b4496c3943b091`、merge の時の head は `93cc729388c7909d480aabacf72dc93182cb09cb`（17 節まで）。
- Issue #97 は CLOSED（`closedAt` 2026-12-31T00:09:20Z）。
- 統合枝 `integration/80-06-credential-manager` の head は `07163a33` から `ef092c7` へ進んだ。統合枝の上の試験 file の blob は `9b81a8adac243cff32a38c6d1df2b5c7b100b976`（16 節の固定と同じ）。
- この担当の session は merge の command も Issue の Close の command も実行していない。`mergedBy` の `tamamushi` は、この branch の commit の author と同じ名前である。誰の操作かは確かめていない。Close が `Closes #97` の連結による自動のものかも確かめていない。
- 18 節の commit `eae54fc`（commit の時刻 2026-12-31T00:09:15Z）は merge の後に作って push した。`93cc729` は統合枝の祖先で、`eae54fc` は祖先では無い。統合枝の上の引継ぎ文書に 18 節は無い。統合枝と `eae54fc` の差は `docs/handoff-97-credential-manager-tests.md` だけ（+25 -1）。
- つまり 18 節とこの 19 節は、origin の branch `test/97-validated-manifest-fixture` にだけ在る。これらを統合枝へ入れる PR は作っていない。
- 17 節・18 節の「PR #168 は OPEN」「Issue #97 は OPEN」「統合枝の head は `07163a33`」は、書いた時点の事実で、今は古い。

#### 19.2 未検証・未実施（完了として扱わない）

- merge の後の統合枝の head `ef092c7` の上では、19 件の試験を実行していない。16.5 のとおり、`07163a33` の系統の `config.rs` に `validate_registration` が無ければ、追加の 1 件 `register_credential_ref_duplicate_is_rejected_at_load` は通らない見込みである（実測なし）。`193380b` の tree と Linux（bwrap）でも未実行。
- E2〜E4 のチェックはしていない。GitHub Actions の結果は見ていない。
- 18・19 節を統合枝へ入れるか（docs だけの PR を作るか）は決まっていない。Board へ伝えたかは、この文書には書けていないので、会話の履歴で確かめる。

#### 19.3 次に再開する手順

1. agent-messenger の未読を読む。Board・Sam からの追加の指示が無ければ、この担当の作業は無い。
2. `gh pr view 168 --repo agent-hand/superbash --json state,mergeCommit` と `git ls-remote origin refs/heads/integration/80-06-credential-manager refs/heads/test/97-validated-manifest-fixture` で状態を確かめる。
3. 18・19 節を統合枝へ入れる指示が出た時は、`git diff origin/integration/80-06-credential-manager HEAD --stat` が docs の 1 file だけである事を確かめてから、この branch から統合枝へ docs だけの PR を作る。指示が無ければ作らない。
4. `ef092c7` の上での実行を指示された時は、17.4 の手順 3 のとおり隔離の worktree で `cargo test -p superbash --test credential_manager` を実行し、終わったら worktree と `target` を撤収する。
5. 試験 code の側の誤りが出たら、新しい branch で直す。製品の code には触れない。期待値は弱めない。

### 20. 最新状態（2026-12-31 JST。merge の後の統合枝の製品 code の読み取りの後。この節が最新）

対象: worktree `repo/test-97-fixture`、branch `test/97-validated-manifest-fixture`。試験の code（commit `4ac9e69`、blob `9b81a8adac243cff32a38c6d1df2b5c7b100b976`）は変えていない。この節は docs だけの追記である。

#### 20.1 確認できた事実（読み取りだけ。試験は実行していない）

- 統合枝 `integration/80-06-credential-manager` の head は `ef092c7ea10ae7334c83720689b4496c3943b091`。
- `packages/superbash/src/config.rs` の blob は、`ef092c7` と `07163a33` が同じ `d6a82ab05b37b1dfaab57ba1e5ad07b190de1b00`、`a3547e0b` と `193380b` が同じ `a20103546b1d3338822936a4c1eece6e0f92fa49`。
- `ef092c7` の `packages/superbash/src` に `validate_registration` という文字列は無い（`git grep` で 0 file）。`ef092c7` の `config.rs` の `credentialRef` の検査は、391〜397 行の「空の文字列を誤りにする」ものだけが見つかった。
- `a3547e0b` から `ef092c7` への `packages/superbash/src` の差は 13 file、+71 -5305（`mcp/registration.rs`、`mcp/registration_events.rs`、`mcp/register_v12_internal_tests.rs` などが `ef092c7` には無い）。
- つまり、19 件が通った tree（`a3547e0b`）と、試験 file が merge された統合枝（`ef092c7`）は、製品の code が違う。追加の 1 件 `register_credential_ref_duplicate_is_rejected_at_load` は、重複した `credentialRef` を `ToolConfig::load` が誤りにする事を assert する。その検査（`validate_registration`）が `ef092c7` には無いので、統合枝の上ではこの 1 件は通らない見込みである。既存の 18 件が `ef092c7` の上で通るかも分からない。どちらも実測では無い。
- 19 節の push の後、Board（`l5xjc8hf`）へ merge の後の状態の追加報告を agent-messenger で送った（道具の応答は `Message sent to bantou-board (l5xjc8hf) (delivery: pull)`）。判断を仰いだ点は、(1) 18・19 節を統合枝へ入れる docs だけの PR を作るか、(2) `ef092c7` の上で試験を実行するか。その後の未読の確認は `No new messages` で、返信は届いていない。
- PR #168 は MERGED、Issue #97 は CLOSED のまま。この branch からの open の PR は無い。

#### 20.2 未検証・未実施（完了として扱わない）

- `ef092c7` の上では試験を実行していない。指示 `bb-vhlsbh` は「隔離合成で 18+1 件を 1 回だけ」で、その 1 回は `a3547e0b` の合成で使った。追加の実行は指示が出てから行う。
- `193380b` の tree と Linux（bwrap）でも未実行。E2〜E4 のチェックはしていない。GitHub Actions の結果は見ていない。
- 18〜20 節は統合枝に入っていない。入れる PR は作っていない。
- 20.1 の `config.rs` の事実を Board へ伝えたかは、この文書には書けていない。会話の履歴で確かめる。

#### 20.3 次に再開する手順

1. agent-messenger の未読を読む。Board・Sam からの追加の指示が無ければ、この担当の作業は無い。
2. `git ls-remote origin refs/heads/integration/80-06-credential-manager` で統合枝の head を確かめ、`git grep -c validate_registration origin/integration/80-06-credential-manager -- packages/superbash/src` で検査の有無を確かめる（`git fetch` の後）。`validate_registration` を持つ製品の候補（`a3547e0b`・`193380b` の系統）が統合枝へ入ったかが、追加の 1 件の合否を決める。
3. 統合枝の上での実行を指示された時は、17.4 の手順 3 のとおり隔離の worktree で `cargo test -p superbash --test credential_manager` を実行し、終わったら worktree と `target` を撤収する。
4. 18〜20 節を統合枝へ入れる指示が出た時は、19.3 の手順 3 のとおりにする。指示が無ければ PR は作らない。
5. 試験 code の側の誤りが出たら、新しい branch で直す。製品の code には触れない。期待値は弱めない。
