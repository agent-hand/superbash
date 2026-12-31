# 引継ぎ: #95 callback・完了照会・WebView 復帰の独立試験

- Issue: #95 `[SB-CRED-OAUTH-TEST]`（一覧 #80 項目 5。#50 とは別担当）
- worktree: `repo/test-95`、branch: `test/95-registration-events`、HEAD: `fcd3e4b`（作成時点）
- 制約: 製品変更なし、Actions 禁止、実秘密・実認可・実 publish なし。値は全て合成。

## 状態（2026-12-31 時点。最新）

| タスク | 状態 |
|---|---|
| T1（E1） 固定仕様と試験ケースの対応 | 対応表を下に作成済み。Issue の checkbox は未更新。Sam の確認は未取得 |
| T2（E2） callback の状態照合と重複・期限・別接続拒否の試験 | 一部作成済み・commit 済み（T-13〜T-16・T-19〜T-21・T-23・T-27・T-59）。現行 code では全件失敗（製品が未実装）。T-22・T-26・T-47 は未作成 |
| T3（E3） poll の待機・再開・取消・完了通知の試験 | 一部作成済み・commit 済み（T-17・T-18・poll の待機中の取消）。現行 code では全件失敗。T-28・T-29 の log の部分は callback・poll の経路の分を作成済み。T-25・T-52 は未作成 |
| T4（E4） 独立試験 PR の提出 | local の commit は実施済み（e46af8f）。push・PR の結果は 10 章に書く（10 章が無ければ未実施） |

## 1. 仕様の出典

- `docs/specs/credential-interface.md`（#89 第 12 版。commit `41a857d8b74583b1d1c8021ad7c963fcd636695f`）。5〜8 章と 9・10 章の【確定】が食い違う時は【確定】を優先する。
- 図: 同 commit の `docs/specs/credential-sequence.md`。
- `docs/specs/credential-register-tool.md` は #81 の草案で未承認。#95 の条件にしない。
- この worktree（`fcd3e4b`）には上の仕様 file が無い。読む時は `git show 41a857d:docs/specs/credential-interface.md`。
- Sam の技術決定（Board 指示 `bb-f5c9gk`、送り主 sam-http、2026-12-30 受領）: 登録 step の既定 timeout 10 分、同期 stdout 65536B（改行含む）、context 32768B（JSON、UTF-8）、stderr は 65536B 超で失敗・非露出、fixture 内部の timeout は 100ms を注入（公開設定の追加なし）、通常実行は無変更、provider の poll は 1〜30 秒（npm の既定 1 秒）。#47 が状態機械、#50 が event transport。

## 2. T1: callback と poll の違い（E1。provider に依らない）

| 観点 | callback 型 | poll 型 | 出典 |
|---|---|---|---|
| 個別コマンドの応答 | `interaction`、`wait.type: callback` | `interaction`、`wait.type: poll`・`retryAfterMs`、または `pending`・`retryAfterMs` | 5.4 L307-314、L333-335 |
| 起こし直す契機 | callback の到着（その後の `register_status`） | `retryAfterMs` の後の `register_status` | 5.2 L230、5.4 L333-335 |
| `resume` の `event` | `{type: "callback", params}`（照合済みの state は除く） | `{type: "poll"}` | 5.4 L303-305、P-19 |
| 相関の手段 | state だけ（接続は確かめられない） | 登録 ID と、作った接続 | 5.5 L375、5.2 L262 |
| state | 使い捨て。有効な物は常に 1 つ以下。`resume.start` に新しい state | 使わない（`callbackUrl` を渡していない登録処理では `start` を渡さない） | 5.5 L363・L369、P-18 |
| 前提 | `begin` に `callbackUrl`。無いのに `wait: callback` を返すと登録失敗 | callback endpoint が無くても確かめられる | 5.4 L344、7 章 L503 |
| HTTP の受け口 | `/credential/callback`（U-15 の確定。method `GET` は「候補」のまま） | 無い | 7 章 L488、U-15 |
| 完了を知る側 | 共通 App が `register_status` で知る。callback の応答は共通の HTML だけ | 同じ（`register_status`） | 5.2 L245 |

共通（どちらの型でも）: `status` は `waiting`・`input_required`・`completed`・`failed`・`cancelled`・`expired` の 6 つ（P-14）。`register_submit` と `register_status` の結果は同じ形 `{registrationId, status, action?}`。`action` は `{type: "open", url}` で `structuredContent` だけ。別の接続には `not_found`（P-25）。

## 3. T1: 試験ケースの対応表

試験 file は `packages/superbash/tests/registration_events.rs`（2026-12-31 に作成、未 commit）。下の表の「予定の関数」は作成前の予定で、実際の関数は 6 つにまとめた（6 章）。

### T2（callback の状態照合・重複・期限・別接続）

| 仕様の ID | 行 | 操作 | 合否の判定 | 予定の関数 |
|---|---|---|---|---|
| T-13 | L571 | a1 が `probe-cb` を `register_submit` | `status` が `waiting`。`action.url` が i0。結果に `context` の印・state が無い。`put` 無し | `callback_begin_waits_without_leak` |
| T-14 | L572 | callback の前に `register_status` | `waiting`。登録コマンドの起動回数が増えない | `status_before_callback_does_not_resume` |
| T-15 | L573 | i0 の承認の後に `register_status` | `resume` が 1 回、`event.type` が `callback`、`params` に state が無い。`completed` | `callback_then_status_completes_once` |
| T-16・T-51 | L574・L609 | `probe-cb2` | 2 回目の state が 1 回目と違う。`start.state` が `begin` と違う。1 回目の state の 2 度目は起こさない。2 回の callback の後に `completed` | `second_callback_uses_new_state` |
| T-19 | L577 | 違う state の callback | 起動回数が増えない。その後の `register_status` が前と同じ。応答は共通の HTML だけ（印・state・code が無い） | `unknown_state_callback_changes_nothing` |
| T-20 | L578 | 完了の後に同じ state | 起動回数が増えない。`put` が増えない | `replayed_state_after_completion_is_ignored` |
| T-21 | L579 | callback の後に `register_status` を 2 つ同時 | 登録コマンドは 1 回だけ | `concurrent_status_resumes_once` |
| T-22 | L580 | 期限の後に callback と `register_status` | `expired`。起動回数が増えない。`put` 無し | `expired_registration_rejects_callback` |
| T-23 | L581 | 取消の後に callback | `cancelled`。起動回数が増えない。`put` 無し | `cancelled_registration_rejects_callback` |
| T-26 | L584 | `callbackUrl` 無しで `wait: callback` | `failed` | `callback_wait_without_callback_url_fails` |
| T-27 | L585 | b1 が a1 の登録 ID で `register_status` | 未知の ID と同じ結果（`not_found`）。a1 の状態は変わらない | `other_connection_status_is_not_found` |
| T-47 | L605 | b1 が a1 の登録 ID・`stepId` で継続の `register_submit` | 未知の ID と同じ結果。a1 は変わらない | `other_connection_continue_is_not_found` |
| T-59 | L617 | b1 が cancel、その後 a1 が cancel・status・callback | b1 は `not_found`。a1 の cancel と status は `cancelled`。起動回数が増えない | `cancel_only_by_owner_connection` |

### T3（poll の待機・再開・取消・完了通知、値の非露出）

| 仕様の ID | 行 | 操作 | 合否の判定 | 予定の関数 |
|---|---|---|---|---|
| T-17 | L575 | `retryAfterMs` より前に `register_status` | `waiting`。起動回数が増えない | `poll_before_retry_after_does_not_resume` |
| T-18 | L576 | 時刻の後に `register_status` を繰り返す | 1 回の呼出しにつき起動は多くて 1 回。`event.type` は `poll`。未完了は `waiting`、token の後は `completed` | `poll_resumes_at_most_once_per_status` |
| T-25 | L583 | callback 無しで期限まで `register_status` | `waiting` の後に `expired`。`completed` にならない | `waiting_ends_with_expired` |
| T-23 の poll 側 | L581・5.10 L465 | poll の待機中に `register_cancel`、その後 `register_status` | `{registrationId, status: "cancelled"}`。以後、起動回数が増えない | `cancel_stops_polling` |
| T-28 | L586 | T-15・T-18 の結果・App へ渡る値・log | 合成の token・code・state・`context` の印が無い | `results_and_logs_hide_secrets` |
| T-29 | L587 | stderr に印を書く | 結果・App へ渡る値・log に印が無い | `stderr_mark_is_not_exposed` |
| T-52 | L610 | 合成の Host で結果を読む | `status` だけで、認可の画面を閉じてよい時を判断できる（`completed`・`failed`・`cancelled`・`expired` は閉じる、`waiting` は閉じない）。実 Host の開閉は確かめない | `status_alone_tells_when_to_close` |

### 範囲から除いた ID

T-01〜T-12、T-24、T-30〜T-46、T-48〜T-50、T-53〜T-58。隣の担当: 登録入口は #82（`repo/test-82` の `register_submit.rs`）、CredentialManager は #97（`repo/test-97`。試験 file は未作成）。#95 の範囲を対象にする既存の試験関数は、`repo/test-82`・`test-82r`・`test-97`・`test-95` の `tests` 配下には見つからなかった（重なり無し）。

## 4. 現行 code との差（`fcd3e4b` を読んで確認）

- `register_status`・`register_cancel`・`/credential/callback` は `packages/superbash/src` に 0 件。HTTP の route は `/mcp` の 1 つ（`src/mcp/http.rs:24`）。`tools/list` の名前は `superbash-command`・`tools_list`・`register_tool`・`register_submit` の 4 つ。
- `Runner` の公開の口は `new`・`with_credential_root`・`with_sandbox`（`src/mcp/exec.rs:215-237`）。期限・照会の時刻・100ms を入れる口は無い。
- `DEFAULT_TIMEOUT` は 600 秒（`exec.rs:26`）で、決定値の 10 分と一致する。
- よって #95 の試験は、現行 code に対しては失敗する前提である（製品の実装は #47・#50）。

## 5. 未確定（試験を書く前に決める、または PR に未確定と書く）

1. 100ms の timeout・期限を試験から入れる口の名前と形。Board へ照会済み（`bb-f5c9gk` への返信、2026-12-31）。返答は未着。
2. 登録処理そのものの期限の値と、`retryAfterMs` の下限・上限の扱い（仕様 8.4 L626 は「#88 の実証で決める」。Sam の決定は provider の poll 1〜30 秒）。
3. callback の method が `GET` で確定か（U-15 の確定は path だけ）。試験は `GET` で書く予定。
4. 完了と取消が同時に届く時、完了の後の `register_cancel` は、仕様に記載が無い。試験にしない。
5. `put` が呼ばれた事を試験から観測する方法（CredentialManager は #97 の範囲で、現行に無い）。

## 6. 検証の実施結果

- 実施: `repo/test-95` で `cargo test -p superbash --test apps -- --test-threads=1` → 2 passed、0 failed（既存の試験。変更前の基準）。
- 実施（2026-12-31）: `cargo test -p superbash --test registration_events -- --test-threads=1` → compile は通り、0 passed、6 failed。6 件とも `register_tool` の呼出しで止まる。理由は、manifest の読込みが `register.credentialRef` を `unknown field` として断る事（仕様 5.3 では必須）。
- 実施（診断。file は元に戻し `cmp` で一致を確認）: `credentialRef` の行を一時的に外すと、6 件とも `register_submit` の結果で止まる。結果は `{ok: false, exit_code: 2, timed_out: false}` で `registrationId` が無い。合成の登録コマンドは、`op` が `begin`・`resume` で無い入力に終了 code 2 を返す作りである。
- 実施: `rustfmt --edition 2024 --check` が 0、`cargo fmt -p superbash -- --check` が 0。
- 未確認: 試験の `register_status`・`register_cancel`・callback より後の部分は、現行 code では 1 度も実行されていない。製品の実装（#47・#50）の上で通るかは確かめていない。
- 未実施: T-22・T-25・T-26・T-47・T-52 と、T-28・T-29 の log の部分の作成。`node --test`、他の Rust の試験。commit・push・PR。

実際の試験関数と仕様の ID:

| 関数 | ID |
|---|---|
| `callback_flow_t13_t14_t27_t19_t15_t20` | T-13・T-14・T-27・T-19・T-15・T-20 |
| `concurrent_status_resumes_once_t21` | T-21 |
| `second_callback_uses_new_state_t16` | T-16 |
| `cancel_only_by_owner_then_callback_ignored_t59_t23` | T-59・T-23 |
| `poll_flow_t17_t18` | T-17・T-18 |
| `cancel_stops_polling` | T-23 の poll 側（5.10） |

試験の作りの前提（仕様に無い、試験側の仮定）: state は、登録コマンドが受けた `StartContext`（`begin` の `context`、`resume` の `start`）の `state` から読む。callback は `GET /credential/callback?state=…&code=…`。`put` の回数は観測していない。

## 7. 変更ファイル

- `docs/handoff-95-registration-events.md`（この file。新規、未 commit）。
- `packages/superbash/tests/registration_events.rs`（新規、798 行）。
- 製品 code の変更は無い。

## 8. 次に再開する手順

1. `mcp__agent-messenger__check_messages` で、5 章 1 の返答を確かめる。
2. （2026-12-31 に実施済み。下の 3・4 も T-13〜T-21・T-23・T-27・T-59 の分は実施済み。残りは未作成の ID と T4）`packages/superbash/tests/registration_events.rs` を作る。起動は `tests/connection.rs` の形（`bind("127.0.0.1", 0)` と `ConnectionServer`）か `common::start`、callback は生の `TcpStream` の `GET`、接続 a1・a2・b1・n1 は `Mcp-Session-Id` と `X-Superbash-Project` で分ける。
3. 合成の toolset（`probe-cb`・`probe-cb2`・`probe-poll`。仕様 8.2）は試験の中で書き出す（`repo/test-82` の `register_submit.rs` の `write_toolset` と記録の jsonl の形に倣う）。合成の認可先 i0・i1 は試験の中の local の HTTP。
4. T2 の表の順に試験を書き、`cargo test -p superbash --test registration_events -- --test-threads=1` で、compile が通る事と、失敗の理由が「未実装」である事を確かめる。
5. T3、続いて T4（commit、PR、`Closes #95`、Sam へ提出）。push と PR は実施前に影響範囲を書く。

## 9. 追記（2026-12-31、T-28・T-29 の log の部分を足した後の最新の状態）

この章が最新で、上の章の「未作成」「未実施」の記述と食い違う所は、この章を優先する。

### 実施した事

- `registration_events.rs` に、server の stderr（log）を file で受ける仕組みを足した。共通の helper（`tests/common/mod.rs`）と製品 code は変えていない。起動の間だけ試験 process の fd 2 を file へ向け、子の superbash がそれを継ぐ。
- `callback_flow_t13_t14_t27_t19_t15_t20`（T-15 の完了の後）と `poll_flow_t17_t18`（T-18 の完了の後）で、log に合成の token・code・state・`context` の印・stderr の印・`reason` の文が無い事を確かめる行を足した（T-28・T-29 の callback・poll の経路の分）。

### 確認できた事実

- `cargo test -p superbash --test registration_events -- --test-threads=1` → compile は通り、0 passed、6 failed。6 件とも `register_tool` で止まる（manifest の読込みが `register.credentialRef` を `unknown field` として断る）。
- 診断（`credentialRef` の行を一時的に外し、実行後に `cmp` で元と一致を確認）→ 0 passed、6 failed。6 件とも `register_submit` の結果が `{ok: false, exit_code: 2, timed_out: false}` で、`registrationId` が無い。
- `rustfmt --edition 2024` が 0、`cargo fmt -p superbash -- --check` が 0。
- 現行の `src` と `toolconfig.schema.json`・`superbash.schema.json` に、callback URL と期限を起動時に渡す口は無い（`callback|expire|ttl|deadline` の検索で該当なし。起動の option は `--host`・`--port`・`--sandbox`）。
- `origin/develop`・`origin/main` に `.github/`・`.gitea/` の file は無い（`git ls-tree` の結果が空）。
- T-47 は `repo/test-82r` の側に在るので、#95 では作らない。

### 未確認・未実施

- 試験の `register_status`・`register_cancel`・callback・log の確認より後の部分は、現行 code では 1 度も実行されていない。製品の実装の上で通るかは未確認。
- log を file で受ける仕組みが、server の出す log を実際に受ける事は、失敗の経路でしか動いておらず、未確認。
- 未作成: T-22・T-25（期限を試験から入れる口が無い）、T-26（callback URL を渡さない設定の口が無い）、T-52（合成の Host が要る。#98 の UI との境界が未確定）。
- 未実施: `node --test`、他の Rust の試験、push、PR。

### 残作業・阻害要因

- 期限と callback 設定を試験から入れる口の名前と形（5 章 1。Board へ照会済み、返答は未着）。決まれば T-22・T-25・T-26 を足す。
- T-52 を #95 と #98 のどちらで作るかの判断。

### 再開の手順

1. `cd repo/test-95`（branch `test/95-registration-events`）で `git log --oneline -3` と `git status --short` を見る。
2. push と PR が未実施なら、`git push -u origin test/95-registration-events` の後、base `develop`、本文に `Closes #95` と上の未作成・未確認を書いた PR を出し、Sam と Board へ報告する。
3. Board の返答が届いたら、T-22・T-25・T-26 を足し、同じコマンドで実行する。

## 10. 追記（2026-12-31、push と PR の結果。最新は 11 章）

### 実施した事

- `git push -u origin test/95-registration-events` → `fcd3e4b..08127da`。push の直後に local と `origin/test/95-registration-events` が `08127da` で一致する事を確認した。
- PR #119 を作成した（base `develop`、題「test: #95 callback・完了照会・取消の独立試験（Red）」、本文に `Closes #95`）。https://github.com/agent-hand/superbash/pull/119
- PR の作成の直後の `gh run list --limit 3` は、2026-12-27 以前の run だけだった。

### 未実施・未確認

- Sam のレビューは未取得。Issue #95 の checkbox は未更新。
- 試験は Red（0 passed、6 failed）のままで、製品の実装の上で通るかは未確認（9 章と同じ）。
- T-22・T-25・T-26・T-52 は未作成（9 章と同じ）。

### 再開の手順

1. `gh pr view 119 --json state,reviews,comments` でレビューの状態を見る。
2. Board の返答（期限と callback 設定を試験から入れる口）が届いたら、T-22・T-25・T-26 を足し、`cargo test -p superbash --test registration_events -- --test-threads=1` で実行して、同じ branch へ push する。
3. T-52 を #95 と #98 のどちらで作るかは Sam の判断を待つ。

## 11. 追記（2026-12-31、Issue #95 との紐付けの確認と報告。最新は 12 章）

### 実施した事

- PR #119 の提出を Board（`bb-z8bi0h` への返信）と Sam へ報告し、レビューを依頼した。送信は 2 件とも成功した。
- #95 と PR #119 の紐付けを読み取りだけで確かめた。紐付けを変える操作はしていない。

### 確認できた事実

- `gh issue develop --list 95` に `test/95-registration-events` が出る（branch の紐付けは在る）。
- PR #119 の `closingIssuesReferences` は空。#95 の `closedByPullRequestsReferences` も空。本文の 1 行目は `Closes #95`。
- #95 の timeline には #119 からの `cross-referenced`（2026-12-30T16:25:41Z）だけが在り、`connected` は無い。
- #97 の timeline には `connected`（2026-12-30T16:19:24Z、tamamushi）が在り、PR #116 の `closingIssuesReferences` は #97 を指す。
- PR #118（base `develop`、本文 `Closes #98`）の `closingIssuesReferences` は空。
- default branch は `main`。PR #116・#118・#119 の base は `develop`。
- branch `test/95-registration-events` の Actions の run は 0 件。PR #119 の `statusCheckRollup` は空。

### 推定（未検証）

- base が default branch で無い PR では、本文の closing keyword が効かない。上の観測と合うが、GitHub の文書では確かめていない。
- #116 の紐付けは、本文の keyword では無く、`connected` を残した別の操作で付いた。その操作の方法は未確認。

### 未実施・阻害要因

- PR #119 と #95 の close の紐付けは未成立。手動で付けるかは Sam と Board へ照会済みで、返答は未着。
- Sam のレビューは未取得。Issue #95 の checkbox は未更新。
- 試験は Red（0 passed、6 failed）のまま。T-22・T-25・T-26・T-52 は未作成（9 章と同じ）。

### 再開の手順

1. `check_messages` で Board と Sam の返答を見る。
2. `gh pr view 119 --json state,reviews,comments,closingIssuesReferences` で PR の状態を見る。
3. 紐付けの指示が届いたら、指示の方法で付け、`gh issue view 95 --json closedByPullRequestsReferences` で確かめる。
4. 期限と callback 設定を試験から入れる口が決まったら、T-22・T-25・T-26 を足し、`cargo test -p superbash --test registration_events -- --test-threads=1` で実行して同じ branch へ push する。

## 12. 追記（2026-12-31、指示 bb-crfs2l の実施。この章が最新）

対象: branch `test/95-registration-events`、worktree `repo/test-95`、PR #119。

### 実施した事

- Board 経由の Sam の指示 `bb-crfs2l` を受領し、返信した。
- GraphQL `addCloseIssueReferences`（`issueId` と `pullRequestIds`）で PR #119 と #95 を紐付けた。
- T-22・T-25・T-26 を、新しい file `packages/superbash/tests/registration_expiry.rs` に、fixture 契約と期待条件として書いた（commit `0ce05d8`）。
- `registration_events.rs` の先頭の注記を 1 行直した（T-22・T-25・T-26 の場所、T-52 は #98 だけが扱う事、実 Host は未検証である事）。
- #47・#50 との連携として、#50 に comment を 1 件書いた: https://github.com/agent-hand/superbash/issues/50#issuecomment-8227450836

### 確認できた事実

- 紐付けの読み戻し: PR #119 の `closingIssuesReferences` に 95、#95 の `closedByPullRequestsReferences` に 119。
- `cargo test -p superbash --test registration_expiry -- --test-threads=1` は 0 passed / 3 failed（Red）。3 件とも接続点 `fixture()` の panic で止まる。理由: 試験専用の時計・期限・callback 設定を受ける内部 constructor が製品に無い。
- `cargo fmt -p superbash --check` は 0。
- `impl-47`（`feat/47-registration-state`）と `impl-50`（`feat/50-registration-events`）は develop から 0 commit で、src に `RegistrationTestConfig` などの型は無い（2026-12-31 の読み取り）。
- 追加の依存は無い（std と serde_json だけ）。

### 未検証・未実施

- T-22・T-25・T-26 の期待条件は、製品の上では 1 度も実行していない。fixture の形（`RegistrationTestConfig { ttl, callback_url }` と `begin`・`status`・`callback`・`advance`・`puts`）は試験の側の案で、#47・#50 の返答は未着。
- `registration_events.rs` の 6 件は、この回では再実行していない（前回の結果は 0 passed / 6 failed）。
- T-52 は #95 では作らない（#98 だけ）。実 Host が WebView を閉じる・切り替える事は未検証。
- Sam のレビューは未取得。Actions の run は未確認。`node --test` と他の Rust 試験は未実施。

### 再開の手順

1. `check_messages` と #50 の comment で、#47・#50 の型の名前と形を確かめる。
2. 製品の constructor が出来たら、`registration_expiry.rs` の `fixture()` の中だけを繋ぐ。
3. `cargo test -p superbash --test registration_expiry --test registration_events -- --test-threads=1` で完走させ、同じ branch へ push する。

## 2026-12-31 03:57 JST 追記: crate 内試験 2 本の追加（指示 bb-ebx6nw・bb-sofmla・bb-wel8xc）

この節が最新。これより前の節は当時の状態の記録である。

### 実施内容

- callback・poll・期限の独立試験を crate 内試験として 2 本追加した（この branch test/95-registration-events、worktree repo/test-95）。
  - packages/superbash/src/mcp/registration_events_internal_tests.rs（6 件: callback_flow_t13_t14_t27_t19_t15_t20、concurrent_status_resumes_once_t21、second_callback_uses_new_state_t16、cancel_only_by_owner_then_callback_ignored_t59_t23、poll_flow_t17_t18、cancel_stops_polling）
  - packages/superbash/src/mcp/registration_expiry_internal_tests.rs（3 件: callback_after_expiry_is_expired_t22、status_until_expiry_is_expired_t25、callback_wait_without_callback_url_fails_t26）
- 指示 bb-wel8xc により、server.rs の cfg(test) mod 宣言 2 件はこの branch に入れていない。下の mount 差分を適用した時だけ、2 本は build と実行の対象になる。#47・#50 の製品 commit はこの branch に混ぜていない。
- 既存の外側の試験 tests/registration_events.rs・tests/registration_expiry.rs（c52f399）は変更していない。
- 2 本の作成はサブエージェント（events は run 872、expiry は run 235）。run 233 はファイルを書かずに終わった。実行と照合は主担当が行った。

### mount 差分（72e8b85 の packages/superbash/src/mcp/server.rs へ適用する。この branch には入れていない）

    diff --git a/packages/superbash/src/mcp/server.rs b/packages/superbash/src/mcp/server.rs
    index 275bf2e..53fcb29 100644
    --- a/packages/superbash/src/mcp/server.rs
    +++ b/packages/superbash/src/mcp/server.rs
    @@ -1160,6 +1160,16 @@ impl ServerHandler for ConnectionServer {
     #[path = "register_v12_internal_tests.rs"]
     mod register_v12_internal_tests;
     
    +/// #95 の独立試験のうち、crate の内側でしか組めない物（同じ `Events` の共有と callback URL の明示注入）。
    +#[cfg(test)]
    +#[path = "registration_events_internal_tests.rs"]
    +mod registration_events_internal_tests;
    +
    +/// #95 の期限の独立試験（T-22・T-25・T-26。試験用の clock と期限の内部 fixture）。
    +#[cfg(test)]
    +#[path = "registration_expiry_internal_tests.rs"]
    +mod registration_expiry_internal_tests;
    +
     #[cfg(test)]
     mod connection_tests {
         use super::*;

### 2 本が使う内部の口（名前を含む行の数。doc comment の行も含む）

    with_events: events=2 expiry=2
    Events::new: events=2 expiry=2
    with_deadline: events=0 expiry=2
    deliver_callback: events=0 expiry=3
    put_calls: events=5 expiry=1
    advance_registration_clock: events=0 expiry=3
    with_registration_ttl: events=0 expiry=1
    parse_callback_query: events=0 expiry=0
    run_connections: events=1 expiry=0
    ConnectionServer::new: events=1 expiry=0
    SuperbashServer::new: events=0 expiry=1
    prepare_sources: events=2 expiry=2
    CredentialManager: events=4 expiry=3

- origin/develop と origin/integration/80-05-oauth（どちらも head は 0ab2d5d）には、src/mcp/registration.rs・registration_events.rs と、with_events・with_registration_ttl・advance_registration_clock・put_calls の定義が無い（03:48 に git grep で 0 件を確認）。#47 dd1ee9a・#50 00ec4dd・80fd7f9 は develop の祖先で無い。

### 追加した 2 本の sha256

    b8223a3544d39243d63483dbd168526d2afccb835ee8f20320a54ad985903f9d  registration_events_internal_tests.rs
    da984a5697f4d7c46d282018ef9bf653a88d1445b5a23a7326d479f1ab1b68d9  registration_expiry_internal_tests.rs

### 検証の結果（実行して確認した物）

- 実行した場所: .scratch/t95-join（detached、72e8b85 = #47 dd1ee9a と #50 00ec4dd の scratch 合成、push しない）に上の mount 差分を適用した状態。この branch に置いた 2 本は、そこで実行した物と cmp で一致する。
- cargo test -p superbash --lib registration_events_internal -- --test-threads=1: 6 passed / 0 failed / 105 filtered out、exit 0（03:55）。
- cargo test -p superbash --lib registration_expiry_internal -- --test-threads=1: 3 passed / 0 failed / 102 filtered out、exit 0（leaf の修正後、03:47）。
- 整形の後の再実行 cargo test -p superbash --lib internal_tests -- --test-threads=1: 16 passed / 0 failed / 95 filtered out、exit 0（既存の register_v12 の 7 件、events の 6 件、expiry の 3 件）。
- 整形: .scratch/t95-join の cargo fmt -p superbash --check で、この 2 本の差分は 0 件。同コマンド自体は exit 1 で、残る差分は合成側の製品ファイル src/mcp/mod.rs（1 か所）と registration.rs（2 か所）。製品ファイルは変更していない。
- branch 単体: c52f399 に 2 本を置いた状態で cargo test -p superbash --lib --no-run は exit 0、cargo fmt -p superbash --check は exit 0。ただし mod 宣言が無いので、2 本は branch 単体では build も整形の検査もされていない。

### 移植元（c52f399）との照合

- events: 合成 leaf の JS は移植元と一致（60 行、diff 0 件）。試験関数の領域（最初の tokio::test から末尾）の差は 23 行対 23 行で、内容は connect の引数（st.server から st.addr）、callback の宛先（st.server.addr から st.addr）、st.server.stop() の削除 6 件、put_calls の assert の追加 2 件（T-15: 1 回、T-20: 増えない）、T-20 の comment の書き換え。試験関数の領域で削った assert は 0 件。最初の試験より前の assert・panic の行数は 9 から 11。assert_log_clean は stderr の flush を 1 行足しただけ。定数は移植元と同じ値（REPO を 1 個追加）。
- events の未確認: 補助関数（boot・connect・Stage・callback）の本体は差分の一覧と件数で確かめただけで、全文の読み比べはしていない。
- expiry: 主担当が移植元と読み比べ、T-22・T-25・T-26 の assert は全て在る事を確認した。合成 leaf が begin 以外に failed を返していた点を、移植元と同じ completed（TOKEN 入り）へ直した。
- expiry の限定事項: T-22 は callback の HTTP route を通さず、Events の deliver_callback を直接呼ぶ（now は Instant::now() に進めた分を足した値）。定数 CODE・TOKEN・CALLBACK_URL は移植元と違う合成値。fixture は with_registration_ttl を使わず Events::new(..).with_deadline(600 秒) を with_events に渡す形で、Registry 側の期限は既定値 600 秒に依存する（既定値が変わると T-25 の前提が崩れる）。

### 未達・未検証

- 実 binary への callback URL の供給と、実 Host での動作は未検証。
- この branch 単体では crate 内試験 2 本は実行されない（内部の口が base に無い）。#47・#50 が base に入った後に mount 差分を適用して実行する必要がある。
- 72e8b85 は scratch の合成であり、#47・#50 の正式な merge 結果では無い。正式な合流後の再実行は未実施。
- 外側の試験 tests/registration_events.rs・registration_expiry.rs（c52f399）は今回は再実行していない。

### 再開の手順

1. この節の commit を push し、PR #119 の base を develop から integration/80-05-oauth へ変更して読み戻す（この追記の時点では未実施。結果は次の節に記す）。draft の解除と merge は行わない。
2. #47・#50 が base に入ったら、base を取り込み、上の mount 差分を server.rs に適用し、cargo test -p superbash --lib internal_tests -- --test-threads=1 を実行する。
3. 実 binary の callback URL の供給の口が決まったら、外側の試験 tests/registration_events.rs を再実行する。

## 2026-12-31 03:58 JST 追記: push と PR #119 の base 変更の結果

この節が最新。直前の節（03:57）の「再開の手順 1」は、この節で実施済みになった。

- push: test/95-registration-events へ 2c9194c を通常の push で足した（c52f399..2c9194c、exit 0）。git ls-remote で remote の head が 2c9194c である事を確認した。
- PR #119 の base: gh pr edit 119 --base integration/80-05-oauth を実行し（exit 0）、gh pr view の読み戻しで baseRefName=integration/80-05-oauth、headRefOid=2c9194c、state=OPEN、mergeable=MERGEABLE、changedFiles=5、additions=2580、deletions=0 を確認した。変更前の base は develop。戻す時は gh pr edit 119 --base develop。
- PR の 5 ファイル: docs/handoff-95-registration-events.md、packages/superbash/src/mcp/registration_events_internal_tests.rs、packages/superbash/src/mcp/registration_expiry_internal_tests.rs、packages/superbash/tests/registration_events.rs、packages/superbash/tests/registration_expiry.rs。
- draft: PR #119 は base 変更の前の読み取りで既に isDraft=false だった。当枠は draft の状態を変えていない。merge はしていない。
- checks: gh pr checks 119 は no checks reported。CI での確認は無い。
- この節自体の commit と push、PR へのコメントの結果は、この文書には記していない（git log と PR で確認する）。

### 残作業（03:57 の節の未達・未検証はそのまま残る）

1. #47・#50 が integration/80-05-oauth に入ったら、base を取り込み、03:57 の節の mount 差分を server.rs に適用し、cargo test -p superbash --lib internal_tests -- --test-threads=1 を実行する。
2. 実 binary の callback URL の供給の口が決まったら、外側の試験 tests/registration_events.rs を再実行する。
3. events の補助関数（boot・connect・Stage・callback）の全文の読み比べは未実施。

## 2026-12-31 04:00 JST 追記: events の補助関数の読み比べ（03:58 の節の残作業 3）

この節が最新。03:58 の節の残作業 3 は、この節で実施済みになった。残作業 1・2 と、03:57 の節の未達・未検証はそのまま残る。

- 対象: packages/superbash/src/mcp/registration_events_internal_tests.rs の先頭から最初の tokio::test の手前まで（537 行）と、移植元 tests/registration_events.rs の同じ領域（419 行）。diff -u の全文（削除 37 行、追加 151 行）を主担当が読んだ。
- assert を削った、または弱めた箇所は見つからなかった。write_toolset・合成 leaf の JS・StderrSwap・assert_no_leak・道具の呼出しの補助は diff に現れない。callback 関数の差は整形だけ。
- 差し替えた物: Sandbox と start_server を、一時 dir、prepare_sources、FixedPrepare（接続 URL の repo が acme@tools の時だけ準備済みを返す）、crate::mcp::http::bind("127.0.0.1", 0)、Events::new(Some(callback URL)) に替えた。同じ Events を ConnectionServer::with_events と Bound::with_events に渡している。
- 足した assert: server.events().callback_url() が注入した URL と一致する事（1 件）。
- 移植元に無い挙動（限定事項）: connect は initialize を最大 50 回やり直す（1 回につき 5 秒の timeout、間隔 100ms）。移植元は 1 回で expect だった。接続 URL は http://{addr}/mcp?repo=acme@tools を試験が組み立てる（移植元は server.url()）。
- stderr の差し替えの範囲: 移植元は起動の間だけ fd 2 を file へ向けた。新しい方は Stage の drop まで向けたままにする（in-process のため）。assert_log_clean は読む前に stderr を flush する。
- Stage の Drop: task の abort、fd 2 の復帰、一時 dir の削除。移植元の st.server.stop() は無い。
- doc comment: 移植元の「未確定（PR に明記する）: callback の method、server の callback 設定の渡し方、put の観測の方法」の行は新しい方に無い。
- この読み比べは読み取りだけで、試験ファイルは変更していない（sha256 は 03:57 の節のまま）。試験の再実行もしていない。

## 2026-12-31T01:00Z の追記（bb-571n5w・bb-umhq3x・bb-lozum0: fixture 補正の先行 PR #169 と mount の local 保全）

この節が最新の状態。これより前の節は当時の記録としてそのまま残す。

### 対象

- PR 用 worktree: `.scratch/t95-fix-pr`、branch `test/95-oauth-test-fixture-fix`（起点 52df5f6 = `integration/80-05-oauth` の先端）。
- 合成の検証用 worktree: `.scratch/t95-fix-join`（a3547e0b の detached。#47/#96 固定 + #95 の 4 ファイル + mount + fixture 補正。未 commit のまま保持）。
- mount の local branch: `test/95-internal-mount-local`（108f994。push していない）。

### 実施内容

1. 不一致の特定: 内部 events・内部 expiry・外側 events の fixture は、`credentialRef` を宣言した登録画面が別の最上位の葉（`reg-cb`・`reg-cb2`・`reg-poll`・`probe-cb-reg`）へ submit していた。a3547e0b の `apps::plan_submit` は同一の最上位で無い送信先を拒否する。
2. 最小補正: 登録葉を各最上位 command の `subcommands` へ移し、`submit.command` を「`<top> <葉>`」にした。葉の名前・記録ファイル名・JS・定数・assert・期待値は変えていない。
3. Board の選択 B（bb-umhq3x）に従い、commit を 2 本に分けた。
   - fixture 補正: d3f24e18777806d482bfe3828d217be091a2c5da（試験 3 ファイル、19 行追加・31 行削除）。push 済み。
   - mount（`server.rs` の `#[cfg(test)] mod` 宣言 2 件、10 行追加）: 108f994baf5a9ae01a600156d5d1c9960cd23018。local だけ。
4. draft PR #169 を `integration/80-05-oauth` 宛に作成した（https://github.com/agent-hand/superbash/pull/169）。本文は `Closes #95`（bb-lozum0 の訂正に従う）。
5. Development の紐付け: GraphQL の `addCloseIssueReferences` を 1 回実行した（2026-12-31T00:58:06Z、issueId `I_kwDOV2rQLs8AAAABuG2btg`、pullRequestIds `PR_kwDOV2rQLs8AAAABbtK-4Q`、終了コード 0）。

### 確認できた事実（実測・読み戻し）

- 合成木（a3547e0b + #95 の 4 ファイル + mount + 補正）: `cargo test -p superbash --no-run` は exit 0・error 0 件。内部 9 件（events 6 + expiry 3）は 1 回の実行で 9 passed・0 failed・0 ignored。
- 52df5f6 + 補正だけ（PR の試験の木）: `cargo test -p superbash --no-run` は exit 0・error 0 件（コンパイルだけ）。
- 52df5f6 + 補正 + mount: `cargo test -p superbash --lib --no-run` は exit 101・error 11 件（`crate::credential`・`Caller`・`with_events`・`with_credentials`・`SuperbashServer::status` が無い、`submit` の引数の数が違う）。mount を PR に入れない理由。
- 補正の前後で assert・panic の数は 4 ファイルとも同じ（85→85、16→16、81→81、18→18）。`#[ignore]` は 0 件。
- PR #169 の読み戻し: draft・OPEN、base `integration/80-05-oauth`、`closingIssuesReferences` に #95。Issue #95 は OPEN。Issue 側の `closedByPullRequestsReferences` に #119（MERGED）と #169（draft・OPEN）。
- remote に `test/95-internal-mount-local` は無い（`git ls-remote` が空）。
- 「feature5」= `integration/80-05-oauth` は Board の bb-umhq3x で確認済み。

### 証跡

作業機の `.scratch/logs-95-fix/`（repo には入れていない）。sha256 は PR #169 の本文の E 表に在る。

- `04-compile-fixed.log`、`05-internal9-run.log`（合成木のコンパイルと 9 件の実行）
- `06-join-full-vs-a3547e0b.patch`、`07-fixture-only-vs-52df5f6.patch`、`08-mount-vs-a3547e0b.patch`
- `09-8005-fixture-only-compile.log`、`10-mount-vs-52df5f6.patch`、`11-8005-with-mount-compile.log`、`12-pr-fixture-commit.patch`、`13-link-mutation.log`
- PR 本文の原稿: `.scratch/pr-95-fixture-body.md`（T-22・T-25・T-26 の対照表を含む）

### 未実施・未検証

- 外側の試験（`tests/registration_events.rs` の 6 件、`tests/registration_expiry.rs` の 3 件）は今回実行していない。既存の Red のまま保持。
- PR の木（52df5f6 + 補正）の上では、内部 9 件は mount が無いので実行されない。9 passed は合成木の上の結果で、正式の受入先の結果では無い。
- T-22・T-25・T-26 の panic stub は除去していない（指示どおり）。対照表は親が読取りで作った物で、実行での等価の確認では無い。
- 読取りレビューのサブエージェント（expiry の対照と mount 位置）は、推論セッションの切替で完了の結果を返していない。mount 位置の (a)〜(e) の独立の読取りレビューは未完了。合成木の `server.rs` の差分が mod 宣言 10 行だけである事は `08-mount-vs-a3547e0b.patch` で確認した。
- GitHub の画面での Development 欄の表示、GitHub Actions、実 binary・実 Host・実認可は確かめていない。

### 残作業・阻害要因

- #47/#96 が合流した正規の受入枝がまだ無い。それまで mount は remote に出さず、PR #169 は draft のまま merge しない。Issue #95 は OPEN のまま。
- PR #169 を merge すると `Closes #95` と Development の紐付けで #95 が自動で閉じる。mount 込みの 9 件を正式の受入先で確認する前に merge しない事。

### 再開の手順

1. 正規の受入枝が出来たら、その先端から branch を切り、`git cherry-pick 108f994`（または `.scratch/logs-95-fix/08-mount-vs-a3547e0b.patch` を適用）で mount を入れる。fixture 補正（d3f24e1）が受入枝に無ければ先に入れる。
2. `cargo test -p superbash --lib -- registration_events_internal_tests registration_expiry_internal_tests` を実行し、9 件の結果を記録する。
3. 9 件が通ったら、T-22・T-25・T-26 の panic stub の整理を Board・Sam に確認してから行う。
4. 結果を PR と Issue #95 に記録し、Board・Sam へ報告する。merge と close は指示を受けてから。
5. 不要になった worktree（`.scratch/t95-fix-join`・`.scratch/t95-fix-pr`・`.scratch/t95-join`・`.scratch/t95-join-f57`）の撤収は、証跡の保持の指示が解けてから行う。

## 2026-12-31T01:10Z の追記（読取りレビューの結果の回収。この節が最新）

01:00Z の節の「読取りレビューのサブエージェントは結果を返していない。独立の読取りレビューは未完了」は古い状態。レビューはその後に結果を返した。それ以外の 01:00Z の記述はそのまま有効。

### 実施内容

- 読取りだけのサブエージェント（expiry の対照と mount 位置。cargo・編集なし）の結果を受け取り、親が grep で照合した。

### 確認できた事実（親の grep で確認した物）

- 4 ファイル（外側・内部の events と expiry）は、合成木 `.scratch/t95-fix-join` と PR の木 `.scratch/t95-fix-pr` で同一（`cmp`）。
- PR #169 の本文の対照表の行番号（外側 115・122・123・124・127、137・142・147・149・150、163・164・168・170・174。内部 285・293・294・299・302、311・316・321・323・324、332・333・339・341・345）は grep の結果と一致する。
- サブエージェントの報告の assert の行番号（外側 117・125…、内部 302・309… など）は実ファイルと合わない。行番号は PR 本文の方を使う事。
- 定数: TTL は外側 27 行・内部 22 行とも 600 秒。CODE・TOKEN は外側（24・25 行）と内部（24・25 行）で文字列が違う（どちらも合成の値）。
- T-22 の漏れ検査の対象: 外側は 125 行の `r.to_string()`、内部は 300 行の `serde_json::to_string(&r)`（`CallToolResult` 全体）。
- 内部の `launches`（229-238 行）は `probe-cb-reg.jsonl` の行だけを数える。別の command が起動しても、この数は増えない。外側の `launches`（78-80 行）は `Seen` の件数。
- 内部の callback（218-222 行）は HTTP route を通さず `deliver_callback` を直接呼ぶ。
- 合成木の `server.rs` の mod 宣言は 1173-1174 行（既存の `register_v12_internal_tests`）、1178-1179 行（events）、1183-1184 行（expiry）。`impl ServerHandler for ConnectionServer`（1112 行から）の後、`mod connection_tests`（1187 行）の前の最上位に在る。

### サブエージェントの読取りの結論（親は上の点以外を再確認していない）

- 3 試験とも、試験本体の `assert!`・`assert_eq!` は期待値・進める時間・繰返し回数・文言が内部と対応する。
- 一対一で無い所: (1) 外側 `fixture()` の無条件 panic は内部に対応が無い、(2) `id_of`・`begin_state` は外側が `panic!`、内部が `expect`、(3) T-22 の漏れ検査の文字列と文字列化の対象が違う、(4) 起動回数の観測の範囲が違う、(5) callback の経路が違う。
- mount の (a)〜(e): 2 件とも `#[cfg(test)]` 付き、`#[path]` のファイルは `src/mcp/` に実在、最上位で既存の宣言と同じ形、参照する名前は `server.rs` で定義または use 済み、`server.rs` の差分は mod 宣言の 10 行だけ。

### 未実施・未検証（01:00Z の節に加える物）

- `deliver_callback` と HTTP の callback が同じ状態遷移に成るかは読んでいない。
- `CredentialManager::put_calls` の定義は、このレビューでは読んでいない。
- 対照は読取りによる物で、外側の 3 試験は stub の panic の為に本体の assert まで実行された事が無い。

### 残作業・再開の手順

01:00Z の節のとおり。stub を整理する時は、上の「一対一で無い所」の (3)〜(5) を Board・Sam の判断の材料として示す事。
