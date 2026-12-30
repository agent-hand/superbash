# 引継ぎ: #137 新 T3/E3 独立試験（ADR 0001 準拠）

- 指示: bb-5dk3f2（bantou-board の中継、送り主 sam-http）
- branch: `test/137-credential-scope`（worktree `repo/test-137-scope`、基点 `origin/develop` 0ab2d5d）
- 正本: ADR 0001（commit 056cbda）。#145 の最小仕様 `docs/specs/credential-key.md`（branch `docs/145-credential-key-spec` 8e0326c）は初稿で、レビュー前。
- 保全対象（変更しない）: PR #140 head `0e9754d`（worktree `repo/test-137`）、`.scratch/t137-join`（`6504835`、未 commit の 4 file）。

## 1. 状態（2026-12-31 試験の実行後。最新）

- Board のレビュー bb-039zl1 を受領し、反映した: S-5 は個別種別の認可対象の検証を維持する確認（共通の保存キーの追加ではない）。新しい試験は、旧 `register_submit` の token 手入力の経路を使う develop 基点（0ab2d5d）の合成対照・Red 実証であり、新 T3 の最終の合格条件ではない。
- 作成した file: `packages/superbash/tests/credential_scope_137.rs`（新規、未 commit）。既存の試験 file・製品の code は変更していない。
- 実行: `cd repo/test-137-scope/packages/superbash && cargo test --no-fail-fast --test credential_scope_137 -- --test-threads=1`。結果は 3 passed / 1 failed。

| 試験 | ケース | 結果 |
|---|---|---|
| `s2_each_initialize_with_the_same_key_gets_its_own_mcp_session` | S-2 | 合格。同じキーの生の `initialize` 2 回で、応答 header `Mcp-Session-Id` が異なる。S-1 の MCP client 自身のセッション ID を読んだ物ではない |
| `same_key_and_command_share_one_credential_across_sessions_and_other_keys_get_none` | S-1・S-3・S-4・S-7 | 合格 |
| `s5_credential_registered_for_one_target_is_not_sent_to_another_target` | S-5・S-7 | 合格 |
| `s6_one_key_and_command_do_not_hold_two_credentials_selected_by_target` | S-6 | 不合格（Red）。同じキー・同じ command で、A の実行が T_A を、B の実行が T_B を送った（439 行の assert）。期待は弱めていない |

- 再実行（2 回目。ログは `repo/test-137-scope/target/t137-credential-scope-run.log`、git の管理外）も 3 passed / 1 failed で、不合格は同じ S-6（終了 code 101）。
- 実行後の保全の確認: `repo/test-137` は HEAD `0e9754d`・作業 tree の変更 0 件。`.scratch/t137-join` は HEAD `6504835`・未 commit は 4 file（`exec_project_env.rs`・`gitea_target_137.rs`・`sandbox_credential_scope.rs` の変更と `gitea_stdin_137.rs` の新規）で、file の一覧は作業の前と同じ（内容の差分は比べていない）。この worktree は HEAD `0ab2d5d` のまま、未追跡はこの文書と試験 file の 2 件だけ。
- Board へ結果を報告済み（bb-039zl1 への返信）。判断を仰いだ点: S-6 の Red の引渡し先、commit・push・PR の可否と base。返信は未着（この追記の時点）。
- S-6 の Red は、基点の gitea provider が接続先（protocol と host）ごとに token を置く事（2 章の注意）と合う。原因を code の実行で切り分けてはいない。
- 未実施: commit、push、PR、#96 実装者による完走、Sam による実行ログのレビュー、#145 確定後の作り直し（共通管理の合成 seed か正式な登録 I/F と接続時の header）、T1/T2 のこの branch への収録。
- 新 T3/E3 は未完了である。この結果を「全件合格」「完了」と扱わない。

### Board の判断 bb-j591se（2026-12-31 受領。最新）

- S-6 の Red は Board が確認し、ユーザーへ事実として報告済み。原因の責務は 2 面: 共通管理 #96 を一件管理に直す事と、個別 Gitea の旧い登録・参照の保存を共通の経路へ切り替える事（#47/#45/#112 の統合）。
- 旧 Gitea baseline の対照試験とログは、履歴として専用 branch `test/137-credential-scope` へ通常 commit・push して保全してよい。最終の受入としては扱わない。旧 PR #140 の変更・merge は不可。PR #140 の拒否を回避するための merge 等もしない。
- #145 の Sam レビュー済みの技術範囲: 実解決済みの top-level command 名による `put(scope, command_name, credentials)` / `get(scope, command_name)`、接続時の header、targetKey なし、stdin は既存。#96/#47 は実装中。
- 新しい合成 seed / 正式 I/F での S-1〜S-7 は、この確定範囲で準備し、#96 candidate の提供後に固定 SHA で実行する。T1/T2 の拒否・非露出の試験も既存の意味を維持する。
- 新 PR の base は `integration/80-06-credential-manager`。元の基点 Red と変更後の試験の区分を必ず保持する。試験の担当は実装の担当とは別。

### 試験の区分（保持する）

| 区分 | file | 基点 | 状態 |
|---|---|---|---|
| 基点 Red（旧 Gitea baseline の合成対照。履歴） | `packages/superbash/tests/credential_scope_137.rs` | `origin/develop` `0ab2d5d` | 実行済み。3 passed / 1 failed（S-6）。最終の受入ではない |
| 変更後の試験（合成 seed / 正式 I/F 版の S-1〜S-7、T1/T2） | 未作成 | #96 candidate の固定 SHA（未提供） | 未作成・未実行 |

- 基点 Red の実行ログの写し: `docs/logs/137-credential-scope-baseline-red-0ab2d5d.log`（2 回目の実行。worktree の絶対パスだけ `<worktree>` に置き換えた。他は原文のまま）。
- この文書・試験 file・ログの写しは commit `7f91783`（`7f917830d6a8298647d6917fe7ec3a64d900f1be`）として `origin/test/137-credential-scope` へ通常 push 済み（force 無し）。push 後に `git ls-remote` で remote の head が同じ SHA である事を確認した。その時点で `origin/develop` は `0ab2d5d` のまま、`repo/test-137` は HEAD `0e9754d`・変更 0 件。PR は未作成。この行の修正は、後続の文書だけの commit に入る。

### 次に再開する手順（最新）

1. `integration/80-06-credential-manager`（remote の head は 2026-12-31 時点で `9cac5c6`）の共通管理の I/F（`put`/`get`、接続時の header）を読み、合成 seed / 正式 I/F 版の S-1〜S-7 を別 file として準備する。基点 Red の file は書き換えない。#96 candidate の固定 SHA が提供されるまでは実行せず、未実行と記録する。新 PR の base は `integration/80-06-credential-manager`。
2. #145 の最小仕様が確定したら、登録の経路を共通管理の合成 seed か正式な登録 I/F に替えて `credential_scope_137.rs` を作り直す。期待（S-1〜S-7）は変えない。
3. 再実行は上の command。ログは `repo/test-137-scope/target/t137-credential-scope-run.log`（git の管理外）。

### 旧い状態（ケース表の送付時点。履歴）

- 完了: 専用 worktree の作成、保全対象の SHA の確認、基点の既存試験の実行（`gitea_scope_e2e` 2 件・`project_scope` 4 件が変更なしで合格）、ケース表の作成（2 章）。
- 未実施: 新しい試験コードの作成・実行、commit、push、PR。
- #145 はレビュー前である。この作業の結果を「全件合格」「完了」とは扱わない。

## 2. ケース表

使う I/F は `origin/develop` に在る物だけ: HTTP header `X-Superbash-Project`、道具 `register_submit`（gitea の登録画面）、道具 `superbash-command` の `gitea repo create`。API は合成の listener、token は合成の値。

| 番号 | 条件 | 期待 | 根拠 | コード化 |
|---|---|---|---|---|
| S-1 | キー K の接続 1 で gitea の token T を対象 A に登録。別に initialize した接続 2（同じ K）で A を対象に `gitea repo create` | A の listener に T を載せた request が届く | D2（キーが同じならセッションが変わっても同じ接続元）、D3 | する |
| S-2 | S-1 の接続 1 と接続 2 の MCP セッション ID | 異なる | 指示「異なる MCP session」の前提の確認 | 観測の手段を確認してから（未確認。確認できない時は「別々に initialize した接続」とだけ書く） |
| S-3 | 別のキー K2 の新しい接続で A を対象に実行（K2 は未登録） | `not_registered`。A へ request は届かない。応答に T が出ない | D1・D2（キーが違えば別の接続元）。現行の拒否 code | する |
| S-4 | K2 に別の token T2 を A へ登録した後、K と K2 のそれぞれで A を対象に実行 | K は T だけ、K2 は T2 だけを送る | D2・D3 | する |
| S-5 | K に A の T だけを登録した状態で、K の接続から別の対象 B を対象に実行 | B の listener に T を載せた request が届かない | D3（選択する仕様はない）、最小仕様 1.2（使用時検証）。失敗の code は個別仕様の範囲なので期待に入れない | する |
| S-6 | K で A へ T_A を登録した後、同じ K で B へ T_B の登録を送る | 「A の実行が T_A を送り、かつ B の実行が T_B を送る」状態にならない（一件）。2 回目の登録の成否は期待に入れない | D3（同じキーと同じコマンドの資格情報は一件）。登録の成否は Q-1（未決定） | する（下の注意） |
| S-7 | S-1〜S-6 の全体 | T・T2 が MCP の応答と実行の記録の dir に出ない | 秘密の非露出（既存の `gitea_scope_e2e` と同じ確かめ方） | する |

S-6 の注意: `origin/develop` の gitea provider は、token を scope × command の directory に、接続先（protocol と host）ごとの file で置く（`packages/commands/src/gitea/lib/credential.ts` 2 行・43 行）。読んだ限りでは S-6 は現行の実装で不合格になる見込みだが、実行していない。期待の解釈（D3 から導いた）は Sam のレビューが要る。

### 期待を作らない条件（未決定）

- Q-1 再登録の扱い（置換か拒否か）、Q-2 異なるコマンド間の共有、Q-3 header が無い時の挙動、Q-4 値の形式、Q-5「コマンド」の単位（最小仕様 1.3）。
- header が無い・型に合わない時の現行の拒否（`scope_unbound`・`scope_invalid`）は既存の `gitea_scope_e2e`・`project_scope` が確かめている。この作業では変更も追加もしない。

### 旧 target 軸の試験の扱い（設計の撤回）

- PR #140 の `gitea_target_137.rs` の t3 の 3 件（同じ target の token だけ使う・末尾 slash・sub path）と、`target_key_137.rs` の `targetBinding` を前提にした構成は、ADR 0001 D3 で撤回された設計（targetKey を保存キーにする）の試験である。履歴として PR #140 に残し、この branch へ移さない。書き換え・削除もしない。過去の Red（末尾 slash で `not_registered`）は記録のまま残す。
- T1/T2（background の拒否、stdin、sandbox、env の非露出）の試験は PR #140 のまま変更しない。これらは候補の API（`targetBinding` の葉）に依存しており `origin/develop` では compile できないため、この branch には入れていない（残件）。

## 3. 確認した事実

- `ProjectScopeResolver` は scope を `project:<header の値>` とし、保存先は `sha256(scope)` の先頭 32 文字 / command（`packages/commands/src/lib/credentials.ts`）。セッション ID は入らない。
- 本体は header を request ごとに読み、session には覚えない（`packages/superbash/src/mcp/server.rs` 258〜274 行）。
- HTTP は `LocalSessionManager` を使う（`http.rs` 242 行）。
- 新 worktree には `packages/commands/tools/gitea/dist/main.mjs` が在る（git の管理下）。`target/` は新 worktree 専用に build した。

## 4. 再開の手順（旧。ケース表の送付時点。1・2 は実施済み。最新は 1 章）

1. `packages/superbash/tests/gitea_scope_e2e.rs` の helper（`start_server`・`connect`・`call_json`・`find_in_files`）と同じ組み方で、新しい file `packages/superbash/tests/credential_scope_137.rs` に S-1〜S-7 を書く。既存の試験 file は変更しない。
2. `cd repo/test-137-scope/packages/superbash && cargo test --test credential_scope_137 -- --test-threads=1` を実行し、合格・不合格をそのまま記録する。
3. commit・push・PR は、結果を Board へ報告してから行う。PR #140 は merge・draft 変更をしない。
