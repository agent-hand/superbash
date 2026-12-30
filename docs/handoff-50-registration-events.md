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

## 最新の状態（2026-12-31 03:21 JST。#47 との接合の試作。Board `bb-hd0b2u`）

上の「阻害要因・未決」「再開の手順」は #47 の `registration.rs` が未着だった時点の記録で、この節が最新である。

### 実施内容

- scratch の合成 `.scratch/merge-50-47`（#50 `00ec4dd` + #47 `e61c04c` の試し merge `cd5f10f`。detached HEAD）の中だけで、#47 の `Registry` を #50 の `Events` へ接合した。#47・#95・#50 の worktree と branch の製品コードは変えていない。
- state・callback / poll の相関・待ちの期限を `Events` の単一の正本に寄せた。`Registry` は `Events` を持ち、`create`・`resume` は `Events::prepare_state()` と `Events::callback_url()` から取る。待ちは `open`／`finish_resume`、再開は `take_due`、取消は `Events::cancel`。#47 の登録の記録と put の責務は `Registry` に残した。
- Host header から callback URL を作る経路を `server.rs` から外した。
- `ConnectionServer::with_events`・`ConnectionServer::events`・`SuperbashServer::with_events`・`Registry::with_events` を足した。`ConnectionServer` の `Events` を各 toolset の `SuperbashServer` へ渡す。既定は `Events::new(None)`。
- `main.rs` は変えていない（public config・query を足さない判断）。製品の起動では callback URL が無い。
- local commit `319c03752333b47c35eb36960aeac598bd217c22`（push していない）。先に stage 済みだった #95 の `tests/registration_events.rs`・`tests/registration_expiry.rs`・`docs/handoff-95-registration-events.md` も同じ commit に入った。

### 変更ファイル（scratch の中だけ）

- `packages/superbash/src/mcp/registration.rs`
- `packages/superbash/src/mcp/registration_events.rs`
- `packages/superbash/src/mcp/server.rs`
- 差分: `.scratch/merge-50-47-join-src.diff`（`src` だけ）、`.scratch/merge-50-47-join.diff`（#95 の試験の取り込みを含む）

### 検証の結果

- 成功: `cargo check --all-targets` は Finished。
- 実行 1 回: `cargo test --test registration_events` は 2 passed・4 failed。
  - 合格: `poll_flow_t17_t18`、`cancel_stops_polling`。
  - 失敗: `callback_flow_t13_t14_t27_t19_t15_t20`（428 行）、`second_callback_uses_new_state_t16`（574 行）、`concurrent_status_resumes_once_t21`（548 行）、`cancel_only_by_owner_then_callback_ignored_t59_t23`（640 行）。4 件とも `status` が `failed`（`registration_failed`）で、期待は `waiting`。
  - 原因はコード読みによる推定で、実測で切り分けていない: #95 の `boot()` は実 binary を `--host`・`--port` だけで起動するので callback URL が無く、callback を待つ登録が失敗に成る。
- 未実施: 接合後の lib の試験・`registration_callback_http`・他の統合試験・全件。以前の 6+8+93 合格は接合の前の物で、接合後の合格としては扱わない。
- 未実施: `registration_expiry`（T-22・T-25・T-26。`fixture()` が panic のまま）、実 Host、実認可、Actions。
- 未確認: action の `{type:'open',url}` と `retryAfterMs` 1〜30 秒の統一は、commit の差分で読み戻していない。

### 残作業・阻害要因

- callback 型の 4 件は、実 binary に callback URL を渡す口が無い限り通らない見込み。public config を足さない判断の下では、#95 の側を crate 内の fixture（`ConnectionServer::with_events` と `Bound::with_events` に同じ `Events` を渡す）へ替えるか、起動の口を足すかの判断が要る。Sam と Board へ照会中。
- #50 の branch `feat/50-registration-events` へは接合を入れていない。どの branch へ入れるかは未決。

### 再開の手順

1. `check_messages` で Board の判断を読む。
2. `git -C .scratch/merge-50-47 log --oneline -3` で `319c037` を確かめ、`git diff cd5f10f 319c037 -- packages/superbash/src` で action の形と `retryAfterMs` の範囲を読み戻す。
3. 判断が「#95 を内部 fixture へ」なら、試験の変更は #95 の担当へ渡す。#50 の側は `with_events` の口を示す。
4. 許可が出たら、接合後の lib の試験と `registration_callback_http` を実行する（並列に build しない）。
5. 中断・終了の都度、この文書を更新する。

### 追記（2026-12-31 03:22 JST。差分の読み戻し）

上の「未確認: action の形と `retryAfterMs`」は、`git diff cd5f10f 319c037 -- packages/superbash/src` の読み戻しで確認済みに変わった。再開の手順 2 は済み。

- action: `registration.rs` 578 行が `json!({ "type": "open", "url": url })`（以前は `{ "url": url }`）。
- `retryAfterMs`: `RETRY_AFTER_MIN_MS = 1000`・`RETRY_AFTER_MAX_MS = 30 * 1000`（以前は 1 ms〜10 分）。`registration_events.rs` の `POLL_MIN_MS = 1000`・`POLL_MAX_MS = 30000` と同じ値。
- Host 由来の callback URL: `server.rs` に `fn callback_url` と呼び出しは残っていない。残るのは `Events::callback_url()` の 2 か所（`registration.rs` 531 行・710 行）。
- これは差分とソースの読み取りによる確認で、試験の実行による確認ではない。接合後の試験の状況（`registration_events` 2 passed・4 failed、他は未実行）は変わっていない。
- Board `bb-hd0b2u` への報告は送信済み。判断 (a)(b)(c) の返答は、この追記の時点で未着。

## 最新の状態（2026-12-31 03:34 JST。接合候補 branch の push。Board `bb-888gm0`）

上の「最新の状態（03:21 JST）」とその追記より後の記録で、この節が最新である。古い scratch `.scratch/merge-50-47`（`319c037`。#95 の試験入り）は push していない。以後は使わない。

### 実施内容

- 新しい scratch `.scratch/join-50-47-v2`（detached HEAD）で、#50 `00ec4dd` と #47 `dd1ee9a` を合成し直した。commit の列は次の通り。
  - `ccb73bf`: 試し merge（親 `00ec4dd`・`dd1ee9a`）。
  - `8ab438b`: 接合（製品 3 file だけ）。
  - `94772ca`: scratch 専用。#47 の crate 内試験 `register_v12_internal_tests.rs` を `submit` の 3 引数へ合わせる適合。接合候補には入れていない。
  - `72e8b85`: scratch 専用。`http.rs` の退行の修正（下の「http.rs の退行」）。
- 接合候補の branch `join/50-47-registration-events` を origin へ push した（新しい branch。force なし）。
  - head `fa6ce89adee5711cbb7b250a3bcecabaed1cf8fb`（接合。tree は `8ab438b` と同一）。
  - 親 `dc9b164da4cd4523918593e70197d92525229b35`（merge。親は `00ec4dd`・`dd1ee9a`。tree は `ccb73bf` と同一）。
  - commit message から「scratch」「not for push」を外すために `git commit-tree` で作り直した物で、中身は変えていない。
  - link: https://github.com/agent-hand/superbash/tree/join/50-47-registration-events
  - PR は作っていない。#95 の試験・`handoff-95`・in-process fixture は branch の tree に無い事を確かめた。
  - 取り消し: `git push origin --delete join/50-47-registration-events`。
- 既存の branch は変えていない。push の後の読み戻しで、`feat/47-registration-with-96` は `80fd7f9`、`feat/50-registration-events` は `00ec4dd`、`integration/80-02-registration`・`integration/80-05-oauth` は `0ab2d5d`、`test/95-registration-events` は `c52f399`。
- callback 型の確認用に、scratch 内の in-process fixture `packages/superbash/tests/registration_events_inproc.rs` を作った（未追跡。複製は `.scratch/join-50-47-v2-logs/registration_events_inproc.rs`）。#95 の試験の本体はそのままで、`boot()` だけを、同じ `Events` を `ConnectionServer::with_events` と `Bound::with_events` へ渡す形に替えた物。#95 の期待と branch は変えていない。public config・query・Host header からの URL 生成は足していない。

### 固定差分・成果物（`.scratch/` の下）

- `join-50-47-v2-src.diff`: 製品 3 file の固定差分（`dc9b164..fa6ce89` と同一。708 行。218 insertions・116 deletions。sha256 `b688573499827065def1ff8e54ddb7f3361a067029250003312f8035acda558d`）。対象は `packages/superbash/src/mcp/registration.rs`・`registration_events.rs`・`server.rs`。
- `join-50-47-v2-internal-tests-adapt.diff`: `94772ca` の差分（39 行。sha256 `f10fc308c29e1e657b5ab00ae16cd6edd5b0be810b9960007831451622fa07ff`）。
- `join-50-47-v2-http-fix.diff`: `72e8b85` の差分（sha256 `0effb8f23846af2c1c870eec4352664f9d43e3c9beb91a4f6593a17f368e2442`）。
- `join-50-47-v2-logs/`: 試験の log（`lib.log`・`callback_http.log`・`mcp_origin_host.log`・`mcp_after_http_fix.log`・`callback_http_after_http_fix.log`・`events_inproc.log`・`check_8ab438b.log`・`check_all_8ab438b.log`・`mergetree_8ab438b_80fd7f9.txt`）。

### 検証の結果（どれも 1 回の実行）

- 接合候補の単体（`8ab438b` = `fa6ce89` の tree）:
  - 成功: `cargo check` は Finished。
  - 失敗: `cargo check --all-targets` は exit 101。`register_v12_internal_tests.rs` の 227・238 行が `submit` へ 4 引数を渡している（E0061 が 2 件）。候補の単体では lib の試験は build できない。
- scratch 専用の適合 `94772ca` を足した状態:
  - 成功: lib の試験 102 passed。`registration_callback_http` 6 passed。
- さらに `72e8b85`（`http.rs` の修正）を足した状態:
  - 成功: `cargo check --all-targets` は Finished。`cargo test --test mcp` 13 passed。`registration_callback_http` 6 passed。
  - in-process fixture `registration_events_inproc` 6 passed（callback 型の 4 件を含む）。
- 未達（合格として扱わない）: 実 binary への本番の callback URL の供給。上の 6 passed は fixture が `Events` へ callback URL を注入した結果で、`main.rs` からの起動では callback URL が無いままである。
- 未実施: 他の統合試験、全件、`registration_expiry`（T-22・T-25・T-26）、実 Host、実認可、Actions。
- readback（ソースの読み取り。`8ab438b` の `registration.rs`）: action は 578 行の `json!({ "type": "open", "url": url })`。`RETRY_AFTER_MIN_MS = 1_000`・`RETRY_AFTER_MAX_MS = 30_000`。どちらも #47 の `e190954` の修正がそのまま残っている物で、接合の差分はこの行を変えていない（接合の差分が触るのは `action_url` の代入の位置と、待ちの開始を `enter_wait` へ寄せる所）。重複は無い。

### http.rs の退行（#50 の自担当。SB-47 からの連絡で判明）

- `tests/mcp.rs` の `http_endpoint_origin_and_host_checks` が、接合の scratch で失敗した（513 行。left 404・right 400）。
- 原因の行は `src/mcp/http.rs` の `if by_repo && req.uri().path() == ENDPOINT && let Err(e) = repo_from_uri(..)`。`/mcp` 以外の path が `repo` の検査から外れる。
- scratch の中で条件を `req.uri().path() != CALLBACK_PATH` に替えると解消した（上の 13 passed）。
- この修正は scratch の local commit `72e8b85` だけに在る。`feat/50-registration-events`（PR #126）にも、接合候補の branch にも入れていない。PR #126 へ入れるかは Board の判断待ち。
- SB-47（正式な経路ではない。情報として扱った）へは、再現と確認の結果を返信済み。

### 残作業・阻害要因

- origin の #47 は `80fd7f9` へ進んでいる（`SuperbashServer::with_callback_url(Option<String>)` の追加と、Host からの推測の削除）。接合候補は Board の指示の通り `dd1ee9a` が土台で、`80fd7f9` とは `server.rs` の 2 か所で衝突する（旧形式の `git merge-tree` で確認。`register_submit` で `submit` が callback URL を引数に取るか `Events` から取るかの違い）。未解消。どちらの口に寄せるかは Board の判断待ち。
- 接合候補の単体では crate 内試験が build できない。適合の差分（`94772ca`）を誰の branch へ入れるかは未決。
- 実 binary への callback URL の供給の口は未決（public config を足さない判断のまま）。
- この文書の追記は `repo/impl-50` の作業 tree に在るだけで、commit・push していない。

### 再開の手順

1. `check_messages` で Board・Sam の判断を読む。
2. `git ls-remote --heads origin 'join/*' feat/47-registration-with-96 feat/50-registration-events` で head を確かめる（`fa6ce89`・#47 の現行・`00ec4dd`）。
3. #47 の口に寄せる判断なら、`.scratch/join-50-47-v2` で `80fd7f9` を取り込み、`server.rs` の 2 か所を解消してから、`cargo check --all-targets`・lib・`registration_callback_http`・`mcp` を 1 回ずつ実行する（並列に build しない）。
4. `http.rs` の修正を PR #126 へ入れる許可が出たら、`repo/impl-50` で `.scratch/join-50-47-v2-http-fix.diff` を当て、`cargo test --test mcp` と `registration_callback_http` を実行してから commit する。
5. 中断・終了の都度、この文書を更新する。

## 2026-12-31 追記: Board 指示 `bb-s7t86j` の対応（この節が最新。上の `fa6ce89` の節は古い状態）

対象: branch `feat/50-registration-events`（worktree `repo/impl-50`、PR #126）と、接合候補 branch `join/50-47-registration-events`（作業場所は `.scratch/join-50-47-v2`、detached HEAD）。

### 実施した事

- `http.rs` の退行の最小修正を PR #126 の branch へ commit・通常 push した（`00ec4dd` → `a3a4f7d`。変更は 1 行: `req.uri().path() == ENDPOINT` を `req.uri().path() != CALLBACK_PATH` へ）。push の後、remote の head が `a3a4f7d` である事を `git ls-remote` で確認した。
- 接合候補を更新し、通常 push した（`fa6ce89` → `f57c6aa`、fast-forward、force なし）。内容は `fa6ce89` へ #50 `a3a4f7d` を merge（`e6f950d`）し、さらに #47 `f047c71` を merge（`f57c6aa`）した物。
- `server.rs` の衝突 2 か所は、`Events` を callback URL の単一の正本として解消した。#47 `80fd7f9` が足した `Inner.callback_url` と `with_callback_url` は候補に入れていない。`80fd7f9` の Host からの推測の削除は保持した。`server.rs` は `fa6ce89` と差分が無い。
- 候補の tree に #95 の試験・in-process fixture・`handoff-95` は無い（`git ls-tree` で確認）。
- 適合 `94772ca` の差分と `submit` の署名の変更（4 引数 → 3 引数）を、#82 の担当（peer `SB-82-registration-test`）へ送った。製品 branch から独立試験は削除・修正していない。

### 検証の結果（どれも 1 回の実行）

| 状態 | 結果 |
|---|---|
| PR #126 の作業 tree（`00ec4dd` + 修正の 1 行。commit `a3a4f7d` と同じ内容） | `cargo check --all-targets` 成功、`mcp` 13 passed、`registration_callback_http` 6 passed |
| 候補 `f57c6aa` の単体 | `cargo check` 成功。`cargo check --all-targets` は失敗（exit 101。`register_v12_internal_tests.rs` の 227・238 行が `submit` へ 4 引数を渡す） |
| 候補 `f57c6aa` + 適合 `94772ca` + in-process fixture（一時的に足し、実行後に戻した） | lib 102 passed、`registration_callback_http` 6 passed、`mcp` 13 passed、in-process fixture 6 passed |

log は `.scratch/join-50-47-v2-logs/` の `pr126_*.log` と `v3_*.log`。固定差分は `.scratch/join-50-47-v3-update.diff`（`fa6ce89..f57c6aa`、103 行）、`join-50-47-v3-vs-47.diff`、`join-50-47-v3-vs-50.diff`。

### 未達・未実施（完了として扱わない）

- 実 binary への本番の callback URL の供給は無い。新しい公開の設定口は未承認で、足していない。in-process fixture の合格は、fixture が `Events` へ callback URL を注入した結果である。
- 候補の単体では crate 内試験が build できない（対処は #82 の担当）。
- 全試験、他の統合試験、`registration_expiry`、実 Host、実認可、Actions は実行していない（全試験は #47 の親が最新版で実行する、という指示）。
- この引継ぎ文書の変更は `repo/impl-50` の作業 tree だけで、commit も push もしていない。

### 取り消しの手順

- PR #126 の修正: `git revert a3a4f7d` の commit を `feat/50-registration-events` へ push する。
- 接合候補の更新: `e6f950d`・`f57c6aa` を revert する commit を push する（merge の revert は `-m 1`）。

### 再開の手順

1. `check_messages` で Board・Sam・`SB-82-registration-test` の返答を読む。
2. Board の指示は「提出し終えたら停止」。新しい指示が無ければ作業を足さない。
3. #82 の側で crate 内試験が適合されたら、その head を候補へ merge し、`cargo check --all-targets` を実行する。
4. callback URL の公開の設定口が承認されたら、`main.rs` で `Events::new(Some(url))` を作り、`ConnectionServer::with_events` と `Bound::with_events` へ同じ物を渡す。

## 2026-12-31 追記: Board 指示 `bb-eblevq` の対応（この節が最新）

- Board は #50 の提出（`a3a4f7d`・`f57c6aa`）を受領し、SB-50 の実装範囲を提出終了扱いとした。
- 指示に従い、この引継ぎ文書だけを docs-only の commit として `feat/50-registration-events`（PR #126）へ通常 push する。上の節の「commit も push もしていない」は、この commit より前の状態である。
- 製品コードの SHA は `a3a4f7d` のまま（この docs commit は `packages/` を変えない）。接合候補 `join/50-47-registration-events` は `f57c6aa` のままで、変えていない。
- 追加の試験は実行していない。未達・未実施の項目は上の節のまま変わらない。
- これで SB-50 は最終終了で、待機だけを行う。再開は新しい正式な指示（`sam-http` または `bantou-board`）が届いた時だけ。
