# 引継ぎ: #50 共通外部認可イベント（callback / poll）の製品実装

- Issue: #50。PR は `develop` 宛て、本文に `Closes #50`、Development に正式リンクする（PR は未作成）。
- worktree: `repo/impl-50`、branch: `feat/50-registration-events`、基点: `0ab2d5d`。
- 指示: Board `bb-37em84`・`bb-7t859y`（送り主 sam-http）。どちらも受領を Board へ送信済み。
- 正本の仕様: `docs/specs/credential-interface.md`（#89 第 12 版。5.2・5.4・5.5・5.10・8.3、9・10 章の【確定】が優先）、`docs/specs/oauth-authorization-flow.md`（#88 第 8 版。6.10.4 だけが正本）。
- 独立試験: #95（`repo/test-95`、branch `test/95-registration-events`、`packages/superbash/tests/registration_events.rs`）。

## 状態（最新: 2026-12-31 未明。下の「旧い状態」より後）

- #50 の独立部分（相関の module と callback の route）は実装済みで、単体試験まで確認した。#47 との接合は未実施。#95 の独立試験は未実行。push と PR は実施済み（PR #126。下の「push・PR」の行）。
- 変更した file:
  - `packages/superbash/src/mcp/registration_events.rs`（新規。`Events` と単体試験 19 件）
  - `packages/superbash/src/mcp/mod.rs`（`pub mod registration_events;` の 1 行）
  - `packages/superbash/src/mcp/http.rs`（`Bound` に `events` の field と `with_events(Events)`。`GET /credential/callback` の route。middleware の `repo` の検査を path が `/mcp` の時だけにした。単体試験 `callback_tests` 3 件）
  - `docs/handoff-50-registration-events.md`（この文書）
- 検証の結果（`repo/impl-50/packages/superbash` で、`cargo fmt` の後に実行）:
  - 成功: `cargo test --lib -- --test-threads=1` は 83 件成功・失敗 0。
  - 成功: `cargo test --test connection -- --test-threads=1` は 8 件成功・失敗 0（`/mcp` の middleware の変更の退行の確かめ）。
  - 成功: `cargo clippy --all-targets -- -D warnings` は警告なし。`cargo fmt --check` は終了コード 0。
  - 未実施: #95 の `tests/registration_events.rs`、`tests/gitea_scope_e2e.rs`、他の統合試験。（実際の HTTP 経由の callback の確かめは、下の「追加」の行のとおり実施済み）
- 追加（2026-12-31 01:45 JST ごろ）: `tests/registration_callback_http.rs`（新規。実際の HTTP で `GET /credential/callback` を叩く合成試験 6 件: 正しい callback は 1 回だけ受理、合わない・欠けた・重複した・不正な encoding の state は 400 で記録不変、期限の後は 400 で照会は Expired、取消の後は 400 で照会は Cancelled、callback URL 無しの起動は全て 400 で state も出ない、`repo` の検査は `/mcp` だけ）。`cargo test --test registration_callback_http -- --test-threads=1` は 6 件成功、`cargo test --test connection` は 8 件成功、`cargo clippy --all-targets -- -D warnings` は警告なし、`cargo fmt --check` は終了コード 0（この file の追加の後に実行）。この試験は `Events` を直接操作しており、#47 の登録の tool（`register_submit`・`register_status`・`register_cancel`）を通した経路は未検証。
- Board `bb-owpuxb`（受領を返信済み）: callback URL は #89 StartContext の明示値。未設定なら callback 型は failed（T-26）で、既存 route の 400 を成功扱いしない。新規の公開 CLI / env は足さず、Host header・0.0.0.0 から推測しない。内部 RegistrationTestConfig 注入と HTTP callback の合成試験を先に進め、#47 担当（`ppciv1nu`）と接点を直接調整する。配備での callback URL の供給口は未決。
- callback URL の供給口の照合（2026-12-31 01:55 JST ごろ。#88 P-HK-14 の「既存の設定のどこを使うかは #50 で照合する」）: 現行の起動設定は `cli.rs` の `--sandbox`・`--host`（address または CIDR）・`--port`（0 なら空き port）だけで、`main.rs` が読む env は `XDG_STATE_HOME`・`HOME`（資格情報の根）だけ。明示の callback URL に当たる既存の設定は見つからなかった。`--host`・`--port` から URL を組む事は、P-HK-14 の「推測しない」に当たるので行っていない。Board へ 1 案を提示した（`bb-owpuxb` への返信。回答は未着）: 当面は製品の起動では callback URL 無しのまま（callback 型は `registration_failed`、poll 型は進む。#47 との接合が未実施なので、この経路は未検証）、callback 型の実証は内部注入の合成試験だけ。配備の供給口の候補は、接続元が接続の設定で指定する値（`/mcp` の接続 URL の query。`repo` と同じ置き場所）。新しい公開の入力になり、`Events`（server で 1 つの callback URL）の形も変わるので、Sam の判断が出るまで実装しない。
- Board `bb-mv8dx1`（送り主 sam-http、2026-12-31 01:46 JST ごろ。受領を返信済み）: 上の「接続元の query に callback URL を足す案」は採用しない（callback の公開到達先は Server 配備側の設定で、接続元が任意に指定する仕様は足さない）。既存の設定が無い事は明記する。配備側の明示設定口は Sam の側で検討し、正式合意まで追加しない。内部注入と実 HTTP の合成試験（6 件 + connection 8 件の成功）を固定 commit / PR で提出し、#47 との接合の残りは合流の時に検証する。試験の追加の反復は不要。接点以外を止めない。
- push・PR（2026-12-31 01:50 JST ごろ）: `feat/50-registration-events` を `origin`（`agent-hand/superbash`）へ push し、`develop` 宛ての PR #126（https://github.com/agent-hand/superbash/pull/126 、OPEN）を作成した。作成の時の head は `c0667f1`。code の commit は `3e729ef`・`efa3d02`・`40ca7f8` で、その後は docs だけの commit（この追記の commit で head がもう 1 件進む）。本文に `Closes #50` を書いたが、`gh pr list --json closingIssuesReferences` は空で、Development の紐付けは付いていない（repo の default branch は `main` で、PR は `develop` 宛て）。紐付けは未解決で、Board へ報告して判断を仰ぐ。PR の本文の元は作業ディレクトリ直下の `.scratch/pr-50-body.md`。この記録より前の行に残る「push・PR は未実施」は、その時点の状態である。
- `cau56lhj`（#82 の独立試験の担当。Board `bb-kzt8dm` による照会との申告）から、期限と callback の接点の照会を受け、事実を返した（2026-12-31 01:50 JST ごろ）: `Events::new`・`with_deadline` の署名と module、`tests/*.rs` から届く事（pub。cfg(test) では無い）、時計を進める専用の口（advance）と `RegistrationTestConfig` は impl-50 に無い事（`Events` の各 method は `now: Instant` を引数で受けるが、HTTP の route は `Instant::now()` を渡す）、登録 tool とは未接合なので T-26 を tool 経由では通せない事。#95 の fixture 契約への合わせ方は未定（#47 の型と受け口が決まってから）。
- `ppciv1nu`（#47 担当）へ接点の現状と依頼を送り、返答を受けた（2026-12-31 01:44 JST ごろ）: (1) 登録 ID・owner の型は未確定。`registration.rs` は #47 の子が作成中で、#47 の親も成果を未確認。確定したら path と署名が送られてくる（#47 の側が定義する）。(2) `Events` の受け口は未決定。Runner に `with_events(Events)` を足す案は候補として預かられただけで、合意は無い。(3) `mod.rs` は「#47 が先、#50 が後で rebase」で双方に支障は無いが、merge の順と時期は Sam のレビューと Board の判断で決まるので、確定では無く希望の扱い。(4) #47 は commit 無し、build・試験は未実施（`ppciv1nu` の申告）。
- #47 の側の観測（2026-12-31 01:45 JST ごろ、`repo/impl-47`）: HEAD は `585d29a` のまま commit 無し。未 commit の変更は `exec.rs`（`BoundedOutcome`・`run_registration_bounded` など +164 行）と `mod.rs`（`pub mod registration;` の 1 行）。`registration.rs` の file は作業ツリーに見えていない。統合の時に `mod.rs` は衝突し得る。
- commit: local に `3e729ef`（module・route・この文書）と、その次の code の名前の修正の commit（`git log --oneline -3` で確かめる）。push・PR は未実施。code の修正の後も、`cargo test --lib` 83 件成功・clippy 警告なし・fmt check 終了コード 0 を確認した（`--test connection` は修正の後には再実行していない）。
- 依存の追加は無い（state の乱数は `/dev/urandom` の 32 bytes を hex にする）。

## 公開の口（実装した形。初めの案と違う所を含む）

- `Events::new(callback_url: Option<String>)`、`with_deadline(Duration)`（内部注入）、`callback_url()`。
- `prepare_state() -> Result<Option<String>, EventError>`: step の起動に渡す state を先に作る（P-HK-17）。callback URL が無ければ `None`。この時点では有効でない。
- `open(id, owner, Wait, now) -> Result<(), EventError>`、`finish_resume(id, Next, now) -> Result<(), EventError>`: `Wait::Callback { state }` で渡した時だけ、その state が有効になる（初めの案は `open` が state を返す形だった。step の起動より前に state が要るので変えた）。
- `take_due(id, owner, now) -> Due`（`NotFound`・`Waiting`・`Resume(Event)`・`Expired`・`Cancelled`・`Finished`）。`Resume` は 1 つの呼出しだけが得る。
- `deliver_callback(state, params, now) -> Delivered`、`cancel(id, owner, now) -> Cancel`、`parse_callback_query(query)`。
- `EventError`: `NoCallbackUrl`・`InvalidRetryAfter`・`NotFound`・`Cancelled`・`Expired`・`OutOfOrder`・`Internal`。`code()` の文字列は `not_found`・`cancelled`・`expired`・`registration_failed`。仕様 5.10 の表の固定の名前と照合済み（初回の commit `3e729ef` では `NotFound` が仮の `registration_not_found` だったので、次の commit で `not_found` に直した）。
- 定数: `DEFAULT_DEADLINE`（600 秒）、`POLL_MIN_MS`（1000）、`POLL_MAX_MS`（30000）、`CALLBACK_PATH`、`CALLBACK_HTML_OK`、`CALLBACK_HTML_REJECTED`、`MAX_CALLBACK_QUERY`（8192）。
- HTTP: state が有効なら 200、他は全て同じ 400。応答は固定の HTML だけ（`Cache-Control: no-store`、`Referrer-Policy: no-referrer`）。callback の処理では登録コマンドを起こさない。`Bound` の既定は `Events::new(None)` で、どの callback も受けない。

## 固定値（Board `bb-37em84`・`bb-7t859y`。Sam の技術判断）

| 項目 | 値 |
|---|---|
| 登録 step の既定の期限 | 10 分（待ちの期限の相関は #50。同期 step の timeout は #47） |
| 時間切れの試験 | 内部注入で 100ms。公開設定は足さない（#95 と同じ） |
| stdout / context / stderr の上限 | 65536 B / 32768 B / 65536 B |
| provider の poll | 1〜30 秒。範囲外は既存仕様の失敗の固定 code |
| 未知・invalid | error + 固定 code |
| 終端の失敗 | `failed` + code |
| 取消の後 | put 禁止 |
| 通常実行 | 変更なし |
| 登録 ID・owner の型 | #47（`ppciv1nu`）が定義し、#50 が利用する（今は `&str`） |

## 阻害要因・未決

- #47 の `registration.rs` が未着（`repo/impl-47` の HEAD は `585d29a`、`src/mcp/` は `apps.rs exec.rs http.rs mod.rs server.rs` のまま）。`register_status`・`register_cancel` が製品に無いので、#95 の試験は完走できない。
- `Events` を #47 のどこで受けるか（Runner か、server.rs の接合か、registration.rs か）は `ppciv1nu` と未合意。型と署名が出てから決める。`ppciv1nu` は http.rs を触る予定が今は無いと返答している。
- 明示の callback URL を起動のどこから渡すか（現行の option は `--host`・`--port`・`--sandbox`）。この記録の時点で未決。`main.rs` は `with_events` を呼んでいないので、製品の起動では callback は全て 400 になる。
- （解消）`EventError::code()` の文字列と仕様 5.10 の固定 code の照合は済んだ。既存の製品 code の名前との衝突は、`src` の文字列の検索では見つからなかった（#47 の側の code との照合は未実施）。

## 再開の手順

1. `git -C repo/impl-50 status --short` と `git -C repo/impl-50 log --oneline -3` で、commit の有無と未 commit の変更を確かめる。
2. agent-messenger の `check_messages` で、Board と `ppciv1nu` の返答を読む。#47 の登録 ID・owner の型と `Events` の受け口が出ていれば、`registration_events.rs` の引数の型を合わせる。
3. callback URL の渡し方が決まったら、`main.rs`（または #47 の接合）で `Events::new(Some(url))` を作り、`Bound::with_events` と登録の側へ同じ物を渡す。
4. （済み）`EventError::code()` は仕様 5.10 の固定 code に合わせた。#47 が返す code の名前と食い違わない事だけ、接合の時に確かめる。
5. #47 の接合の後、`repo/test-95` の試験を取り込み、`cargo test --test registration_events -- --test-threads=1` を全件実行する（並列に build しない）。
6. push と `develop` 宛ての PR（本文に `Closes #50`、Development の紐付け）は、Board の指示を確かめてから行う。
7. 中断・終了の都度、この文書を更新する。

## 旧い状態（2026-12-31 01:30 JST ごろ。上の記録で置き換わった）

- 製品コードは作成中で、build・試験は未実施、commit は無かった。`registration_events.rs` は子の推論セッションが作成中で、親は成果を未確認だった。
- 設計の初めの案は、`open` が新しい state を返す形だった。
- Board へ照会していた 2 点（`retryAfterMs` の範囲外の扱い、内部注入の口）は、`bb-7t859y` で判断が出た（上の固定値の表）。
