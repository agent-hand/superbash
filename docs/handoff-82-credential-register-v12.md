# 引継ぎ: #82 credential 登録の独立テストコード（v12）

## 2026-12-31（JST）試験 file 4 つを書き、local で commit した（最新。push・PR は、この節を書いた時点では未実施）

- 対象 Issue: #82。worktree `repo/test-82r`、branch `test/82-credential-register-v12`（Issue 82 の Development に紐付け済み。`gh issue develop 82 --list` で確認）。
- 旧 PR #92（branch `test/82-credential-register`、OPEN）と旧 worktree `repo/test-82` は触っていない（読取りだけ）。

### 指示の出所

- Board 経由の Sam の指示 `bb-96q4z4`（2026-12-30T15:58Z）: 承認済みの固定仕様 #89 `41a857d8b74583b1d1c8021ad7c963fcd636695f` の `docs/specs/credential-interface.md` v12（9・10 章の【確定】を優先）に対する独立テストコード。製品の実装はしない。合格にするための製品の修正は禁止。Actions 禁止。実秘密・本番は使わない。#95（callback・poll の transport）、#97（store・通常実行）、#98（UI）の固有テストは別担当で、重複させない。PR は `Closes #82`。
- `bb-y5q4r3`（Sam の技術判断。試験に入れた固定値）:
  - 初期・step の検査の誤りと未知の ID（別の接続からの ID を含む）は、`isError=true` で `structuredContent` に固定の code（`invalid_input`・`not_found`）。
  - 正規の登録の失敗終端は、`structuredContent` の `status` が `failed` で code を持つ。text に秘密を含めない。
  - 登録 step の stdout の JSON 全体の上限は 65536 bytes（改行を含む）。`context` の UTF-8 JSON 直列化の上限は 32768 bytes。stderr は非露出で、65536 bytes を超えれば登録失敗。
  - 登録 step の既定の timeout は 10 分。試験は実装の TEST 専用の内部注入で短くする。公開設定は足さない。10 分待つ試験は書かない。
- `bb-scc0w4`（2026-12-30T16:11Z）: #47 の実装者は peer `ppciv1nu`。試験用の内部 timeout 注入の形だけ相互に照合してよい（新規 task・製品コードの依頼は禁止）。

### 固定 SHA・場所

- 仕様: `docs/specs/credential-interface.md`。固定 SHA `41a857d8b74583b1d1c8021ad7c963fcd636695f` の blob と、この branch の HEAD の blob は同じ（`79f52d39b5e8405010fe513aaf716dcea357d2ce`）。固定 SHA 自体は HEAD の祖先では無い（`git merge-base --is-ancestor` が no）。
- 基点: `origin/develop` = `0ab2d5d92ca344707c5a59c65c941515d960fe63`。試験の commit はこの上に 1 つ。
- remote の branch `origin/test/82-credential-register-v12` は `fcd3e4b`（基点より 5 commit 古い。push で fast-forward に成る見込み。未実施）。

### 変更ファイル（全て新規。`src` の変更は無い）

| file | 行数 | 試験条件（仕様 8.3 の番号） |
|---|---|---|
| `packages/superbash/tests/register_v12_manifest.rs` | 470 | T-01、T-04、T-07（ignored）、T-48、T-49（一部 ignored） |
| `packages/superbash/tests/register_v12_input.rs` | 667 | T-05、T-06、T-08、T-43、T-44（再送の結果が待機中に成る所まで）、T-45、T-46、T-47 |
| `packages/superbash/tests/register_v12_secret.rs` | 847 | T-28（T-05 の分）、T-29、T-53、T-54、T-55（一部 ignored）、T-56 |
| `packages/superbash/tests/register_v12_state.rs` | 743 | T-23（取消の部分）、T-26（ignored）、T-30（時間切れは ignored）、T-39、T-58、T-59（callback を送る部分は無い） |
| `docs/handoff-82-credential-register-v12.md` | — | この文書 |

- この担当で書いていない番号: T-02、T-03、T-09〜T-12、T-14〜T-22、T-24、T-25、T-27、T-31〜T-38、T-40〜T-42、T-50〜T-52、T-57。callback・poll、保管と通常実行の受渡し、画面の表示に当たり、`bb-96q4z4` が別担当とした範囲と読んで書かなかった。番号ごとの担当の割当ては Board・Sam に確かめていない（未確認）。T-13 は T-23・T-59 の手順としてだけ使っている。
- 合成の toolset・登録コマンド（Node の script）は各 file の中で作る。値は全て合成（`SYNTH-TOK-`・`SYNTH-PW-`・`SYNTH-CTX-`・`SYNTH-ERR-` で始まる）。

### 検証の結果（現行の製品 `0ab2d5d` に対し local で実行。v12 は未実装）

- `cargo test --no-fail-fast`（`packages/superbash`）:
  - 既存の試験: 184 合格・0 失敗・0 ignored（変化無し）。
  - 新規 4 file: 1 合格・24 失敗・6 ignored。内訳は manifest 1/3/2、input 0/7/0、secret 0/8/2、state 0/6/2（合格/失敗/ignored）。
  - 合格した 1 件は `normal_entry_never_sends_registration_request_t48`。
  - 失敗 24 件の panic の文は全て「toolset を準備できない（acme@consumer）: acme@tools の .manifest/toolconfig.json を読めない」。現行の製品が、v12 の manifest の宣言（`credentialRef` など）を持つ合成の toolset を読めないため。これは現行不合格の記録であり、試験の期待が v12 の実装に対して正しいかは、実装が無いので未検証。
- `cargo fmt --check -- tests/register_v12_*.rs`: exit 0。
- 4 file とも compile は通る。
- `.github/workflows` は無い（push しても Actions は起動しない）。

### ignored にした試験と理由（6 件）

| test | 理由 |
|---|---|
| `server_process_does_not_load_package_code_t07` | 本体の process が読み込んだ file を試験から調べる方法が、仕様 565 行に無い |
| `command_list_and_arguments_match_baseline_t49` | 基点の版の一覧を試験から得る方法が、仕様 607 行に無い |
| `registration_record_drops_password_t55` | 試験用の検査口と、期限を過ぎさせる方法が、仕様 613 行に無い |
| `server_log_has_no_secret_t28_t29_t53_t54` | server の log を試験から読む手段が、仕様 463・586・587・611・612 行に無い |
| `callback_wait_without_callback_url_fails_t26` | `begin` に `callbackUrl` を渡さない登録処理を試験から作る方法が、仕様 344・584 行に無い |
| `step_timeout_ends_failed_t30` | timeout を短くする TEST 専用の内部注入の入口が未決（実装側が決める） |

### 未確定のまま補助関数に閉じ込めた点（`// 未確定:` の comment。実装が決まったらその 1 か所を直す）

- `put` の呼出しの数え方（4 file の `assert_put_calls`。今は何も検査しない）。
- `register` 宣言の無い command を指す URI の作り方と、「画面を返さない」の表し方（manifest。今は `resources/read` が error に成る事と読んでいる）。
- 保存したレコードの読み方（secret。今は Sandbox の下の file に合成の値が無い事で確かめる）。
- 通常の葉が使う資格情報の宣言の形（state。仕様 289 行が key の名前を P-12 としている）。
- 時間切れの試験が結果を待つ上限（state）。

### 子（サブエージェント）の結果

- 読取りだけの子 2 件（旧試験の仕分け、否定ケースの設計）は成果物を出さずに終わった。旧試験の仕分けは親が旧 `register_submit.rs`（610 行）を読んで済ませた。
- 試験 file を書く子は、input だけが file を書いた。manifest・secret・state は子が file を書かずに終わったため、親が書いた。

### #47 の実装者との照合

- `ppciv1nu` の返答（2026-12-30T16:12Z）: 試験用の内部 timeout 注入の形は未定。方針は、`tests/*.rs` の統合試験から届く形にする（`cfg(test)` だけにしない）、公開設定・CLI・env は足さない、HTTP の server を起こす経路で `register_submit` まで届く形を第一候補にする、時間切れの code は仕様 5.10 の名前から選ぶ。決めたら連絡が来る事に成っている。その後の連絡は、この節を書いた時点では届いていない。

### 残作業・阻害要因

1. push と PR の作成（`Closes #82`）、Board・Sam への提出の報告。この節を書いた時点では未実施。実施したら下に追記する。
2. `ppciv1nu` から timeout 注入の入口の名前・型と時間切れの code が届いたら、`register_v12_state.rs` の補助関数と `step_timeout_ends_failed_t30` の ignore を直す。
3. ignored の残り 5 件と `assert_put_calls` は、試験から調べる口（`put` の回数、log、検査口、期限、基点の一覧）が決まるまで進められない。決めるのは仕様・実装の側。
4. v12 の実装（#47）が入った後に、24 件の失敗を走らせ直して、試験の期待と実装の食い違いを仕分ける。

### 再開の手順

1. `cd repo/test-82r && git status -sb && git log --oneline -3` で、commit と push の状態を確かめる。
2. `gh pr list --head test/82-credential-register-v12` で PR の有無を確かめる。無ければ作る（base `develop`、本文に `Closes #82`）。
3. `cd packages/superbash && cargo test --no-fail-fast 2>&1 | grep -E 'Running|^test result'` で合否を取り直す。
4. agent-messenger の `check_messages` で、Board と `ppciv1nu` の連絡を読む。

### Runner の既存の上限の実測（`.scratch/t82-limits.md` の写し。T1 の根拠）

# #82 T1: 既存の Runner の上限の実測（2026-12-31、worktree repo/test-82r）

固定仕様 v12 の P-20・P-21 は「時間・大きさは既存の Runner の上限による。実値は独立試験の初回のタスクで調べる」とする。

## 実測した事

| 対象 | 方法 | 結果 |
|---|---|---|
| Runner 直接の待ち時間 | `cargo test --test exec_runner`（4 件） | 合格。待ち 1.5 秒で打切り、group 停止 |
| MCP 経由の待ち時間 | `cargo test --test mcp timeout_stops_and_returns_output_so_far`（`timeout: 3000`） | 合格、4.50 秒 |
| 現行の `register_submit`（旧契約） | `cargo test --test apps`（2 件） | 合格 |
| 同期実行の stdout の量 | 一時の試験（`Runner::run` で n byte を出す葉を起こす。測定後に削除、commit していない） | n = 65,536／65,537／1 MiB／8 MiB／64 MiB の全てで `stdout_len == n`、exit 0、`timed_out == false`。64 MiB まで上限に当たらない |

## コードで読んだ事（実行はしていない）

- `src/mcp/exec.rs:26` `DEFAULT_TIMEOUT` = 10 分。`resolve_timeout(None)` がこれを返す（`exec.rs:29-30`）。現行の `submit`（`server.rs:143`）は `resolve_timeout(None)` で `run_scoped_stdin` を 1 回呼ぶ。
- `src/mcp/exec.rs:34` `DRAIN_WAIT` = 2 秒（終了後の pipe の読み切りの待ち）。
- `src/mcp/exec.rs:55` `MAX_BACKGROUND_BYTES` = 65536。background の出力の読出し 1 回の上限で、同期実行には掛からない。
- `pump`（`exec.rs`）は stdout・stderr を上限無しで `Vec` に溜める。
- `src` に HTTP の body の上限の指定（`DefaultBodyLimit` など）は grep で見つからなかった。

## 結論と未確定

- 時間: 既存の上限として固定できる値は 10 分（`DEFAULT_TIMEOUT`）。
- 出力の大きさ・`context` の大きさ: 同期実行に既存の上限が無い。P-20・P-21 の「既存の Runner の上限による」では値が決まらない。Sam の判断が要る（候補として 65536 が在るが、これは background の読出しの値で、同期実行の上限では無い）。
- 64 MiB を超える量、stderr の量、stdin の量の上限は測っていない。

## 追記（2026-12-31）: Sam 技術判断による固定値（Board 指示 bb-y5q4r3。本人 ADR 合意とは別）

上の「結論と未確定」のうち、出力の大きさ・`context` の大きさ・時間切れの試験方法・誤りの返し方は、この追記で確定した。上の節は判断前の状態である。

| 項目 | 固定値 |
|---|---|
| 登録 step の stdout の JSON 全体 | 65536 bytes（改行含む） |
| opaque `context` の UTF-8 JSON 直列化 | 32768 bytes |
| 登録 step の stderr | 非露出。65536 bytes を超えれば登録失敗 |
| 通常実行・background | 変更なし |
| 登録 step の既定 timeout | 10 分（既存の既定） |
| 時間切れの試験 | 実装の TEST 専用の内部注入で Runner の timeout 引数を短い値（例 100ms）にする。公開設定は足さない。10 分待つ試験は禁止 |
| 初期・step の検査の誤り、未知の ID | 既存の error result（`isError=true`）+ `structuredContent` の固定 code（既存の公開 error 形に最小追加） |
| 正規の登録の失敗終端 | `structuredContent` の `status=failed` + code。text に secret を含めない |

未決: TEST 専用の内部注入の入口の名前と形（実装側が決める）。固定 code の文字列は仕様 5.10 の名前による。

## 追記 2026-12-30T16:45Z: push と PR の作成（最新の状態）

上の「残作業 1」のうち push と PR の作成は済んだ。Board・Sam への提出の報告は、この追記の時点では未実施。

### 確認できた事実

- 試験 4 file とこの文書の commit `f9b3443` を `origin/test/82-credential-register-v12` へ fast-forward で push した。
- PR #124 を作った（https://github.com/agent-hand/superbash/pull/124）。base `develop`、state OPEN、draft では無い、mergeable は MERGEABLE、作成時の head は `f9b3443`。
- PR #124 の本文 5 行目に `Closes #82` が在る。
- `gh pr view 124 --json closingIssuesReferences` は空。repo の default branch は `main` で、PR の base は `develop`。旧 PR #92（base `develop`）も同じく空。
- Issue #82 は OPEN。Development には branch `test/82-credential-register` と `test/82-credential-register-v12` が出ている。
- `gh pr checks 124` は「no checks reported」。この repo に `.github/workflows` は無い。

### 未確認・未実施

- PR #124 を merge した時に Issue #82 が自動で閉じるかは未確認（`closingIssuesReferences` が空のため）。閉じなければ手で閉じる必要がある。
- PR #124 のレビューは受けていない。
- 「残作業」の 2〜4（timeout 注入の入口、ignored の 6 件と `assert_put_calls`、v12 の実装後の走らせ直し）は変わらず残っている。

### 再開の手順（上の手順 2 を置き換える）

- `gh pr view 124 --json state,reviews,closingIssuesReferences` で PR の状態を確かめる。PR は作り直さない。

## 追記 2026-12-30T16:50Z: 提出の報告（最新の状態）

上の追記で「未実施」とした Board・Sam への提出の報告は済んだ。

### 確認できた事実

- PR #124 の head は `059715d`（commit 2 件、OPEN）。この追記の commit でもう 1 件増える。
- Board（agent-messenger の `bantou-board`、ID `l5xjc8hf`）へ、指示 `bb-96q4z4` への reply として提出の報告を送った（送信は成功。delivery: pull）。
- Sam（agent-messenger の `sam`、ID `wlkcok91`）へ、同じ内容の報告を送った（送信は成功。delivery: pull）。
- 報告で判断を仰いだ点は 4 つ: (1) `closingIssuesReferences` が空で、merge 時に #82 が自動で閉じるか未確認。(2) 書いていない T 番号の割当て。(3) ignored 6 件と `assert_put_calls` の、試験から調べる口。(4) timeout 注入の入口（`ppciv1nu` の決定待ち）。

### 未確認・未実施

- Board・Sam・`ppciv1nu` からの返信は、この追記の時点で届いていない（`check_messages` は No new messages）。
- PR #124 のレビューは受けていない。
- 「残作業」の 2〜4 は変わらず残っている。

### 再開の手順

1. agent-messenger の `check_messages` で、Board・Sam・`ppciv1nu` の返信を読む。
2. `gh pr view 124 --json state,reviews,headRefOid` で PR の状態を確かめる。PR は作り直さない。
3. 返信の判断に沿って、上の「残作業」2〜4 を進める。

## 追記 2026-12-30T17:41Z: fixture の補正と #47 合成の結果（最新の状態。Board 指示 bb-5cfuoj）

試験の commit は `2d7e4ab`（branch `test/82-credential-register-v12`、worktree `repo/test-82r`、PR #124）。上の追記は、この追記より前の状態である。

### 実施内容（試験 4 file だけ。`src` の変更は無い）

- fixture を仕様どおりに補正した（#47 の 02:28 実測の 3 点）: `register_v12_state.rs` の option `target` に `flag: "--target"`、`register_v12_secret.rs` の pending に `retryAfterMs: 1000`、`probe-input-reg` の欄に `type: 'select'`。
- `register_v12_state.rs` の `raw_call` の要求先を `POST /mcp?repo=acme@consumer` にした（`common::Server::url()` と同じ query。query が無いと、製品は scope の判定より前に 400 を返す）。
- `assert_put_calls`（4 file、呼出し 20 か所）を「何も検査しない」から panic（Red）に変えた。put の回数を数える内部の口が無い事を、黙って通さない為。
- ignored だった 6 件の `#[ignore]` を外した。口が無い間は panic で Red になる。代替の検査は足していない（実契約が確定したケースが無い為）。
- 期待値は弱めていない。

### 確認できた事実

- SB-47（`59tl31rx`）の回答: `with_credential_put` は外した。残るのは `Runner::with_credentials(manager, root)` だけ。put の回数を数える口は未実装・未確定。`with_step_timeout` は `SuperbashServer` の method で、`ConnectionServer` 経由では届かない。`callbackUrl` が None になる登録処理を in-process で作れるかは未検証。ttl を外から変える入口・記録の検査口・log の読取りは #47 に無い。
- SB-96（`lymwgw0b`）の回答: `CredentialManager` の pub は `new`・`put`・`get` だけで、回数を数える口は無い。置き場所は Board/Sam の判断が要る。
- #47 合成の実行（local。製品 = `repo/impl-47` の `feat/47-registration-with-96`、HEAD `9eb6c8c` + 未 commit 22 file、MERGE_HEAD `0a170c1`、つまり merge 途中の写し。試験 = この commit の 1 つ前の内容で、違いは panic の文言だけ）:

| file | 結果 | Red の理由 |
|---|---|---|
| manifest | 2 passed / 4 failed | T-01・T-48 は put 回数、T-07 は読み込んだ file を調べる口が無い、T-49（基点比較）は基点の一覧の得方が未確定 |
| input | 0 passed / 7 failed | 7 件とも put 回数（T-05/06・T-08・T-43〜T-47） |
| state | 2 passed / 6 failed | T-23・T-30（失敗・不正応答）・T-59 は put 回数、T-26 は callbackUrl 無しの作り方が無い、T-30（時間切れ）は 30 秒待っても返らない（timeout 注入の入口が無い）。T-39・T-58 は passed |
| secret | 3 passed / 7 failed | T-53・T-55（取消・失敗・credentials に pw）・T-56 は put 回数、T-55（記録）は期限を過ぎさせる口が無い、log の試験は log を読む口が無い。T-28・T-29・T-54 は passed |

- 診断（scratch の写しだけで `assert_put_calls` を空にした実行。commit には入れていない。製品の写しは上より少し前の時点）: manifest 4/2、input 7/0、state 6/2、secret 7/3。put 回数の他の Red は上の 6 件と、`credentials_equal_to_password_are_rejected_t55` の 1 件（製品が `status=completed` を返し、試験の期待は `failed`）。この 1 件は、merge 後の #47 で取り直していない。
- `rustfmt --check` は 4 file で exit 0。`gh pr view 124` は OPEN、base `develop`、reviews 0。

### 未検証・未実施

- put の実呼出し回数（20 か所すべて）。数える口の持ち主と形が未確定。
- T-19（違う state の callback）: この branch に試験が無い。callback の route は #50 の範囲。
- T-07、T-26、T-30（時間切れ）、T-49（基点比較）、T-55（期限・記録）、log の検査（T-28・T-29・T-53・T-54 の log の分）。
- #47 の merge が commit された後の合成。上の結果は merge 途中の写しに対する物。
- GitHub Actions は使っていない（この repo に workflow は無い）。実秘密・本番は使っていない。

### 残作業・阻害要因

1. put の回数を数える内部の口の置き場所と形（Board/Sam の判断待ち）。決まったら 4 file の `assert_put_calls` だけを繋ぐ。
2. timeout 注入の `ConnectionServer` 経由の入口、callbackUrl 無しの作り方、ttl・記録の検査口・log の読取り（#47/#50 の側の決定待ち）。
3. #47 の merge commit の SHA が出たら、合成を取り直す。T-55（credentials に pw）の `completed` が残るかを確かめ、残れば #47 へ知らせる（製品は #82 では直さない）。
4. PR #124 のレビュー（Sam）。

### 再開の手順

1. agent-messenger の `check_messages` で Board・Sam・SB-47・SB-96 の返信を読む。
2. `rsync -a --delete --exclude target --exclude .git --exclude node_modules repo/impl-47/ .scratch/t82-synth/` の後、`repo/test-82r/packages/superbash/tests/register_v12_*.rs` を写し、`.scratch/t82-synth/packages/superbash` で `cargo test --test register_v12_<名前> --no-fail-fast` を 4 本走らせる。
3. 口が決まった項目だけ、該当の補助関数を実装する。未確定の項目は Red のまま残す。

## 追記 2026-12-30T17:42Z: 提出の報告（最新の状態。Board 指示 bb-5cfuoj）

上の追記（fixture の補正と #47 合成の結果）の後の状態である。試験 file の変更は無い。

### 確認できた事実

- `fbb0d56` を `origin/test/82-credential-register-v12` へ push した（`git ls-remote` で remote の head が `fbb0d56` である事を確認）。PR #124 は OPEN、base `develop`、head `fbb0d56`、commits 5、reviews 0。mergeable は確認の時点で UNKNOWN。この追記の commit で head はもう 1 件進む。
- Board（`bantou-board`、ID `l5xjc8hf`）へ、指示 `bb-5cfuoj` への reply として提出の報告を送った（送信は成功。delivery: pull）。
- Sam（`sam`、ID `wlkcok91`）へ、PR #124 のレビュー依頼を送った（送信は成功。delivery: pull）。
- SB-47（`59tl31rx`）へ、試験の commit `2d7e4ab` と、T-55（credentials に pw）で製品が `status=completed` を返した診断の結果を知らせた（送信は成功。delivery: pull）。
- 判断を仰いだ点は 3 つ: (1) put 回数を数える内部の口の持ち主と形。(2) timeout 注入の `ConnectionServer` 経由の入口・callbackUrl 無しの作り方・ttl・記録の検査口・log の読取りの持ち主。(3) T-19 を #82 で書くか。

### 未確認・未実施

- Board・Sam・SB-47 からの返信は、この追記の時点で届いていない（`check_messages` は No new messages）。
- PR #124 のレビューは受けていない。merge 時に #82 が自動で閉じるかは未確認。
- 上の追記の「未検証・未実施」と「残作業・阻害要因」は変わらず残っている。

### 再開の手順

- 上の追記の「再開の手順」1〜3 と同じ。PR は作り直さない。

## 追記 2026-12-30T18:12Z: crate 内試験の本体（最新の状態。Board 指示 bb-qrthzz）

上の追記（17:42Z 提出の報告）の後の状態である。worktree `repo/test-82r`、branch `test/82-credential-register-v12`。

### 実施内容

- `packages/superbash/src/mcp/register_v12_internal_tests.rs` を足した。置き場は #47 が指定した path（impl-47 の同名 file の冒頭、Board 指示 `bb-jxr481` の記載）。中身は試験の本体だけで、製品の code・公開 API・feature・env・CLI は足していない。
- 使った接点は #47 が `#[cfg(test)]` で用意した物だけ: `CredentialManager::put_calls`、`SuperbashServer::with_step_timeout` / `with_registration_ttl` / `advance_registration_clock`、`submit` の `callback_url: None`。
- 外の試験 4 本（`tests/register_v12_*.rs`）と `src` の他の file は変えていない。impl-47 の worktree には書いていない。

### 確認できた事実

- 実行した場所は `.scratch/t82-synth`（impl-47 `feat/47-registration-with-96` head `e61c04c` の写しに、impl-47 の未 commit の `registration.rs` を取り込んだ物。`src` の差は内部試験の file 1 件だけ）。
  - `cargo test --lib register_v12_internal`: 7 passed / 0 failed。
  - `cargo test --lib`: 80 passed / 0 failed。
  - `cargo fmt --check`: 差分なし。`cargo clippy --all-targets`: 内部試験の file への指摘は 0 件。
- 試験は 7 件:
  - `register_v12_internal_completed_puts_once`
  - `register_v12_internal_callback_wait_without_callback_url_fails_t26`
  - `register_v12_internal_callback_wait_with_callback_url_waits`
  - `register_v12_internal_failed_never_puts`
  - `register_v12_internal_input_then_completed_puts_once`
  - `register_v12_internal_cancel_never_puts`
  - `register_v12_internal_expiry_never_puts`
- file の sha256: `7f31a98a959cb70d0f341c604c2b6a033af1c535c98a044c5be51b925e7807f8`（`.scratch` の本体と同一）。
- この branch では `server.rs` がこの file を mount していない（`grep` で該当なし）。この branch 単体では compile も実行もされない。この branch での `cargo test --test static_checks` は 2 passed、`cargo fmt --check` は差分なし。
- `begin` の request で `callbackUrl` は `context` の下に入る（仕様 `credential-interface.md` 563 行、P-HK-4。実装 `registration.rs` も同じ）。`start` は `resume` だけ。

### 未検証・未実施

- 外の試験 4 本の `assert_put_calls`（input 8・manifest 3・secret 6・state 7 か所）は panic の Red のまま。子 process の結合試験からは put の回数に届かない（SB-47 回答 17:47Z）。内部試験が put の回数を確かめたのは上の 7 件の場面だけで、外の全か所の代わりにはなっていない。
- 外の `register_v12_state.rs` の T-26 は `disable_callback_url` が false のままで Red。その中の `startHasCallbackUrl == false` は `start` を見ており、`begin` では常に false になる（何も確かめていない）。直していない。
- T-30 の時間切れ（`with_step_timeout`）は内部試験に書いていない。T-07、T-49、log の検査（T-28・T-29・T-53・T-54）は未検証のまま。T-19 は #95 の担当（`bb-qrthzz`）。
- #47 の commit 済みの head だけ（未 commit の `registration.rs` 無し）での実行結果は、この追記には記録していない。
- GitHub Actions・実秘密・本番は使っていない。

### 残作業・阻害要因

1. #47 の branch と合わせる時、同じ path の file が両方に在る（impl-47 側は 14 行の置き場）。本体を採る事を SB-47 と合意する。
2. 外の試験の `assert_put_calls` と T-26 の扱い（内部試験へ寄せて外から外すか、Red で残すか）は Board/Sam の判断待ち。期待は弱めない。
3. PR #124 のレビュー（Sam）。

### 再開の手順

1. `check_messages` で Board・Sam・SB-47 の返信を読む。
2. 再実行は `rsync -a --delete --exclude target --exclude .git --exclude node_modules repo/impl-47/ .scratch/t82-synth/` の後、この branch の `register_v12_internal_tests.rs` を同じ path へ写し、`.scratch/t82-synth/packages/superbash` で `cargo test --lib register_v12_internal`。
3. 判断が出た項目だけ外の試験を直す。未確定の項目は Red のまま残す。

## 追記 2026-12-30T18:13Z: 固定 SHA の報告（最新の状態。Board 指示 bb-qrthzz）

上の追記（crate 内試験の本体）の後の状態である。試験 file の変更は無い。

### 確認できた事実

- 試験の固定 SHA は `e492a25`。`origin/test/82-credential-register-v12` へ push し、`git ls-remote` で remote の head が同じ SHA である事を確認した。
- PR #124 は OPEN、base `develop`、head `e492a25`、commits 7、reviews 0。mergeable は確認の時点で UNKNOWN。この追記の commit（docs だけ）で head はもう 1 件進む。
- Board（`bantou-board`、ID `l5xjc8hf`）へ、指示 `bb-qrthzz` への reply として固定 SHA・実測・未検証の項目を送った（送信は成功。delivery: pull）。
- SB-47（`59tl31rx`）へ、本体の path・SHA・sha256 と、合わせる時に本体を採る形で良いかの確認を送った（送信は成功。delivery: pull）。
- Sam（`sam`、ID `wlkcok91`）へ、PR #124 に `e492a25` を足した事と判断の依頼を送った（送信は成功。delivery: pull）。
- 判断を仰いだ点: 外の試験の `assert_put_calls` 24 か所と T-26 を、内部試験へ寄せて外から外すか、Red で残すか。

### 未確認・未実施

- Board・Sam・SB-47 からの返信は、この追記の時点で届いていない（`check_messages` は No new messages）。
- PR #124 のレビューは受けていない。
- 上の追記の「未検証・未実施」と「残作業・阻害要因」は変わらず残っている。

### 再開の手順

- 上の追記の「再開の手順」1〜3 と同じ。PR は作り直さない。

## 追記 2026-12-30T18:13Z: SB-47 の返信（最新の状態）

上の追記（固定 SHA の報告）の後の状態である。試験 file の変更は無い。試験の固定 SHA は `e492a25` のまま。上の追記の「SB-47 からの返信は届いていない」は古い。

### 確認できた事実

- 上の追記の commit は `84c8616`（docs だけ）。`origin/test/82-credential-register-v12` へ push し、`git ls-remote` で remote の head が同じ SHA である事を確認した。
- SB-47（`59tl31rx`）から 2026-12-30T18:13:11Z に返信が届いた。内容:
  - 同じ path の 14 行の置き場は、`e492a25` の file の本体をそのまま採る。SB-47 が origin の `e492a25` から取り、sha256 の一致を確かめてから置き換える。#47 は中身を変えない。
  - T-26 の `startHasCallbackUrl` の件は了解。製品は変えない。
  - #47 は `action` を `{type:'open',url}` に、`retryAfterMs` の範囲を 1,000〜30,000 ms に直す commit（Board `bb-aydt8q`）を push 中で、結果は未確認との事。
  - SB-47 が head に合わせて lib と全件を 1 回実行し、結果を知らせるとの事。外の 4 本も `e492a25` の版を取り直すとの事。

### 未確認・未実施

- SB-47 の head での内部試験 7 件と全件の実行結果は、まだ受け取っていない。
- Board・Sam からの返信は、この追記の時点で届いていない。PR #124 のレビューは受けていない。
- 外の試験の `assert_put_calls` 24 か所と T-26 の扱い（内部試験へ寄せるか、Red で残すか）は判断待ち。
- 2 つ上の追記（crate 内試験の本体）の「未検証・未実施」は変わらず残っている。

### 再開の手順

1. `check_messages` で SB-47 の実行結果と Board・Sam の判断を読む。
2. SB-47 の head で内部試験が落ちた場合は、落ちた試験の名前と出力を受け取り、試験の側の問題か製品の側の問題かを切り分ける（製品は #82 では直さない。期待は弱めない）。
3. 判断が出た項目だけ外の試験を直す。未確定の項目は Red のまま残す。PR は作り直さない。

## 追記 2026-12-30T18:36Z: put 観測の移し替えと #47 head 80fd7f9 の実測（最新の状態。Board 指示 bb-tp86ag）

上の追記（18:13Z SB-47 の返信）の後の状態である。worktree `repo/test-82r`、branch `test/82-credential-register-v12`。上の追記にある「試験の固定 SHA は `e492a25`」「内部試験 7 件」「`assert_put_calls` 24 か所は判断待ち」「T-30 の時間切れは内部試験に書いていない」は古い。

### 実施内容

- commit `1f6004625a90df2bdf7489b313c37edb5d3b724e`（`test(#82): move put-count checks to crate-internal tests 1:1 by T number (bb-tp86ag)`）を push した。変更は 5 file。
  - `packages/superbash/src/mcp/register_v12_internal_tests.rs`: 7 件から 26 件へ（1056 行、sha256 `d490d1eeb97dc1596e65c32f240ef93ed02b0945cf9af556b67c9115da21a29d`）。T-30 の時間切れ（`with_step_timeout`）を含む。
  - `packages/superbash/tests/register_v12_{input,manifest,secret,state}.rs`: `assert_put_calls` を全て除いた（呼出し 20 か所・定義 4 か所）。前の報告の「24 か所」は定義 4 を含む数で、呼出しは 20 か所である（訂正）。manifest・state の `Env.sb`（未使用に成った field）も除いた。
- 製品の code・公開 API・env・CLI は変えていない。impl-47 の worktree には書いていない。
- Board（`bantou-board`、`bb-tp86ag` への reply）と SB-47（`59tl31rx`）へ、head・sha256・実測・未実施を送った（どちらも送信は成功。delivery: pull）。

### 確認できた事実

- push の後、local と `origin/test/82-credential-register-v12` の head はどちらも `1f60046`（`git rev-parse` と `git ls-remote` で照合）。
- 外の 4 本に `assert_put_calls` は残っていない（`grep -c` が 4 本とも 0）。
- 実行した場所は隔離合成 `.scratch/t82-synth-head`（impl-47 の head を `git archive` で取り出し、この branch の内部試験 1 file と外の 4 本を写した物）。
  - impl-47 `dd1ee9a`: 内部 26 passed、lib 99 passed、`cargo fmt --check` 差分なし。外は input 7/7、manifest 4 通過 2 失敗、secret 8 通過 2 失敗、state 6 通過 2 失敗。
  - impl-47 `80fd7f9`: 内部 26 passed、lib 99 passed、`cargo fmt --check` 差分なし。外は input 4 通過 3 失敗、manifest 4 通過 2 失敗、secret 8 通過 2 失敗、state 4 通過 4 失敗（記録 `.scratch/t82-test-gen8-4.txt`）。
- `80fd7f9` で失敗した外の試験 11 件:
  - `dd1ee9a` でも失敗していた 6 件: manifest `server_process_does_not_load_package_code_t07`・`command_list_and_arguments_match_baseline_t49`、secret `registration_record_drops_password_t55`・`server_log_has_no_secret_t28_t29_t53_t54`、state `callback_wait_without_callback_url_fails_t26`・`step_timeout_ends_failed_t30`。
  - `80fd7f9` で新しく失敗した 5 件: input `input_resubmit_resumes_and_waits_t44`・`input_resubmit_rejections_t45`・`input_resubmit_from_other_connection_is_not_found_t47`、state `cancel_after_callback_wait_is_cancelled_t23`・`cancel_from_other_connection_is_same_as_unknown_id_t59`。どれも待機中の筈の応答が `registration_failed` に成る。
- `80fd7f9` の `src` では `with_callback_url` が定義の 1 か所だけで、製品の起動（`main.rs`・`http.rs`）から呼ばれていない（grep）。#47 の引継ぎにも、この状態では `begin` に `callbackUrl` は渡らないと在る。SB-47 の連絡も同じ内容だった。新しい 5 件の失敗はこの変更による物と判断した。
- 外の試験から callback URL を渡す口は、配備側の設定口（`bb-mv8dx1`）が未決で無い。

### 未検証・未実施

- 新しく失敗した 5 件（T-44・T-45・T-47・T-23・T-59）は外の試験の側では直していない。`bb-mv8dx1` の決定まで失敗のまま残してよいかを Board に仰いだ。返信は届いていない。
- T-07: `loaded_files` は None を返すままで Red。仕様 `credential-interface.md` 625 行は、本体が読み込んだ file の観測方法を未決としている。書いていない。
- T-49（基点との比較）: `command_list_and_arguments_match_baseline_t49` は panic の Red のまま。基点の版の一覧の得方が決まっていない。道具の一覧の分（`added_tools_are_app_only_t49`）は在る。
- log の検査（T-28・T-29・T-53・T-54）: `server_log` は None を返すままで Red。log を読む口が決まっていない。`80fd7f9` の `src/mcp`（試験 file を除く）に `eprintln!`・`tracing::`・`log::` は grep で見つからなかった（`src/mcp` の他は見ていない）。
- T-55 の期限の記録（`registration_record_dump` は None のまま）、外の T-26・T-30 時間切れは Red のまま（内部試験には在る）。T-19 は #95 の担当。
- `1f60046` を #47 の最新 head へ merge した状態での実行はしていない（隔離合成だけ）。clippy は `1f60046` の合成では取り直していない。
- この branch 単体では `server.rs` が内部試験の file を mount しておらず、compile も実行もされない。
- PR #124 のレビューは受けていない。GitHub Actions・実秘密・本番は使っていない。

### 残作業・阻害要因

1. 新しい 5 件の扱い（Board の判断待ち。`bb-mv8dx1` に依存）。
2. T-07・T-49（基点）・log・T-55 の期限の記録は、観測の口が決まるまで書けない。期待は弱めない。
3. SB-47 が `1f60046` の 5 file を取り込んだ head での実行結果は受け取っていない。
4. PR #124 のレビュー（Sam）。

### 再開の手順

1. `check_messages` で Board・Sam・SB-47 の返信を読む。
2. 再実行は、`git -C repo/impl-47 archive HEAD | tar -x -C .scratch/t82-synth-head`（先に dir を作り直す）の後、この branch の `packages/superbash/src/mcp/register_v12_internal_tests.rs` と `packages/superbash/tests/register_v12_*.rs` を同じ path へ写し、`.scratch/t82-synth-head/packages/superbash` で `CARGO_TARGET_DIR=<root>/.scratch/t82-synth/target` を付けて `cargo test --lib` と `cargo test --test register_v12_{input,manifest,secret,state}`。
3. callback URL の設定口が決まったら、外の試験の起動にその口を足し、5 件を再実行する。
4. 判断が出た項目だけ外の試験を直す。未確定の項目は Red のまま残す。PR は作り直さない。

## 追記 2026-12-30T18:53Z: T-07 の観測口と T-49 の基点比較（最新の状態）

上の追記（18:36Z）の後の状態である。worktree `repo/test-82r`、branch `test/82-credential-register-v12`。上の追記の「T-07: `loaded_files` は None を返すままで Red」「T-49（基点との比較）は panic の Red のまま」「T-07・T-49（基点）は観測の口が決まるまで書けない」は古い。

### 実施内容

- commit `eaa1f03`（`test(#82): T-07 observes the files the server process has open via lsof`）: `tests/register_v12_manifest.rs` の `loaded_files` を書いた。listen 中の port から `lsof` で本体の pid を引き、その process が開いている file を読む。本体の実行 file が一覧に無い時は None（観測できていない扱い）。`tests/common/mod.rs` は変えていない。
- commit `fbaab0c`（`test(#82): T-49 compares tools/list with the measured baseline e4c2e3f`）: `command_list_and_arguments_match_baseline_t49` の本体を書き、基点の実測値 `tests/fixtures/register_v12_baseline_e4c2e3f.json` を足した。
- 製品の code・公開 API・env・CLI は変えていない。impl-47 の worktree には書いていない。

### 確認できた事実

- 実行した場所は隔離の写し `.scratch/t82-synth-join2`（`origin/join/50-47-registration-events` f57c6aa の tree に、この branch の試験 file を写した物）。`cargo test --test register_v12_manifest` は 6 passed / 0 failed。`rustfmt --edition 2024 --check` は 0。branch の作業 tree の試験 file・fixture は、この写しと `diff -q` で同一。
- T-07 の実行では pid を 1 つに特定でき、開いた file は 14 件で、本体の実行 file が一覧に在った。
- 基点 `e4c2e3f`（`.scratch/t82-base-e4c2e3f`）と接合で、同じ合成 toolset の `tools/list` を実測した（dump は `.scratch/t82-dump-{base-nocred,join-nocred,join-cred}.json`、比較の出力は `.scratch/t82-ctx53.txt`）。
  - `superbash-command`・`register_tool` は基点と接合で同一。
  - `register_submit` は `inputSchema` だけが違う（`registrationId`・`stepId` の追加、`values` の `additionalProperties` が true、`required` は `values` だけ）。
  - 道具 `tools_list` は説明文と結果が違う（接合は `register` 宣言の無い葉も出す。Issue #83 の変更で、`origin/develop` の `apps.rs` にも入っている）。
  - 接合では `credentialRef` の有無で既存の 4 道具と `tools_list` の結果は変わらず、有る時だけ `register_status`・`register_cancel` が増える。
- 基点は `credentialRef` 付きの toolset を読めない（`unknown field credentialRef`）。fixture は、合成 toolset から `credentialRef` を除いた物で取った。fixture に `/Users/`・`/tmp/` の語は無い。
- 接合の `registration.rs` に `DEFAULT_TTL`（10 分）、`server.rs` に `DEFAULT_STEP_TIMEOUT`（10 分）と `with_step_timeout` が在る。期限・clock を変える口は `#[cfg(test)]` の内部 fixture で、外の試験からは使えない。`main.rs` の起動 option・env の grep 結果は基点と接合で同じ（`XDG_STATE_HOME`・`HOME` だけ）。

### 未検証・未実施

- T-07 の限界: `lsof` は呼んだ時点で開いている file だけを見る。開いて閉じた file は検出できない。Darwin でだけ実行した。
- T-49: 道具 `tools_list` の差（#83）は assert に入れていない。仕様 607 行の「基点と同じ」に含めるかは未判断。`register_submit` の `inputSchema` は、引数の名前（基点の物と `registrationId`・`stepId` だけ）・`additionalProperties: false`・`uri` の型だけを固定した。`values` の型と `required` の差が 5.2 の範囲かは照合していない。toolset を変えた時は fixture の取り直しが要る。
- 残る未確定の stub（Red のまま）: secret の `server_log`・`registration_record_dump`・期限を過ぎさせる方法・保存したレコードの読み方、state の時間切れの上限・資格情報の宣言の形・`callbackUrl` を渡さない登録処理の作り方、manifest の T-04 の URI の作り方と「画面を返さない」の表し方。
- secret・state・input の 3 本と lib は、この 2 commit の後に取り直していない。clippy も取り直していない。#47 の最新 head との合成では実行していない（接合 branch の写しだけ）。
- 18:36Z の追記の「新しく失敗した 5 件」の扱いは Board の判断待ちのまま。PR #124 のレビューは受けていない。

### 残作業・阻害要因

1. `tools_list` の差を T-49 の比較に含めるかの判断（Board・Sam）。
2. log・記録の検査口・期限を縮める口は、外の試験から使える物が製品に無い。口が決まるまで書けない。期待は弱めない。
3. callback URL の設定口（`bb-mv8dx1`）と 5 件の扱い。

### 再開の手順

1. `check_messages` で Board・Sam・SB-47 の返信を読む。
2. 再実行は `.scratch/t82-synth-join2/packages/superbash` で `CARGO_TARGET_DIR=<root>/.scratch/t82-synth/target cargo test --test register_v12_manifest`（先に、この branch の `tests/register_v12_*.rs` と `tests/fixtures/register_v12_baseline_e4c2e3f.json` を同じ path へ写す）。
3. fixture の取り直しは `.scratch/t82-gen-dump.py`（`nocred`）で基点の写しに dump 試験を作り、`T82_DUMP_OUT` を付けて実行する。
4. 判断が出た項目だけ試験を直す。未確定の項目は Red のまま残す。PR は作り直さない。

## 2026-12-30T19:07Z の追記（bb-ic4b26: T-55 期限・T-30 時間切れを内部試験へ）

この節が最新。上の「残る未確定の stub」のうち `registration_record_dump`・期限を過ぎさせる方法・state の時間切れの上限は、この節で外の試験から除いた。

### 実施内容

- crate 内試験に `register_v12_internal_t55_pending_then_expiry_shows_no_password` を足した（`with_registration_ttl` と `advance_registration_clock`）。見る物: clock を進める前は expired で無い、進めた後の `status` が expired、期限の後の再送が completed に成らない、`status`・再送の結果に合成の password と context が無い、期限の後に登録コマンドが起きない、`put` 0 回。
- 外の `register_v12_secret.rs` から `registration_record_drops_password_t55` と stub の `force_expire`・`registration_record_dump` を除き、内部試験を指す注記に置換した。
- 外の `register_v12_state.rs` から `step_timeout_ends_failed_t30` と `STEP_TIMEOUT_WAIT`（30 秒）を除き、既存の内部試験 `register_v12_internal_t30_step_timeout_never_puts` を指す注記に置換した。

### 検証の結果（隔離の写し `.scratch/t82-synth-join2`、接合 branch の src + この branch の試験）

- `cargo test --lib register_v12_internal`: 27 passed / 0 failed。
- `cargo test --test register_v12_secret`: 9 passed / 0 failed。
- `cargo test --test register_v12_state`: 4 passed / 3 failed（T-26 = `callbackUrl` を渡さない登録処理を作る stub、T-23・T-59 = callback URL が無く `registration_failed`）。置換前の file でも同じ 3 件が失敗し、加えて T-30 時間切れが 30 秒待って失敗していた（4 passed / 4 failed）。
- rustfmt は自分の 3 file だけに掛けた（exit 0）。

### 未検証・未実施

- 登録処理の記録の中身そのもの（`Record.secrets`）は確かめていない。`registration.rs` の非公開 field で、crate 内試験からも読めない。「terminate が secrets を空にする」は code の読みで、実測では無い。検査口を足すのは製品側の変更に成るので行っていない。
- この試験 branch 単体では内部試験は走らない（`mod` の配線は接合 branch 側に在る）。
- lib 全体・input・manifest・clippy は、この変更の後に取り直していない。

### 残作業・阻害要因

1. 記録の中身を見る検査口を作るかの判断（Board・Sam、実装は #47 側）。
2. callback URL の設定口（`bb-mv8dx1`）と T-23・T-59・T-26 の扱い（変わらず）。
3. log の検査、`tools_list` の差の扱いは上の節のまま。

### 再開の手順

1. `check_messages` で Board・Sam の返信を読む。
2. 再実行は、この branch の `src/mcp/register_v12_internal_tests.rs` と `tests/register_v12_*.rs` を `.scratch/t82-synth-join2` の同じ path へ写し、`packages/superbash` で `CARGO_TARGET_DIR=<root>/.scratch/t82-synth/target cargo test --lib register_v12_internal` と `cargo test --test register_v12_secret --test register_v12_state`。

## 2026-12-30T19:55Z の追記（bb-q97tvs: 固定差分での state の確認と注記）

この節が最新。上の 19:07Z の節（bb-ic4b26）は一つ前の状態。対象 branch は `test/82-credential-register-v12`、作業 tree は `repo/test-82r`。

### 実施内容

- Board 指示 `bb-q97tvs`（from sam-http）を受領し返信した。
- #47 の候補 `f8799ec46de4a87b2451980fcfbe7e77862fe59e` と #95 の `a32aa4e5e4ddd8fe1172b77bd4f85c7492b55805` を隔離の clone `.scratch/t82-merge-final` で merge した（衝突なし、merge-base `0ab2d5d`、tree `559478400691b72c11e211f4ce19aa2d512e7ad6`）。その上に、この branch `d99ffdf` の `src/mcp/register_v12_internal_tests.rs`・`tests/register_v12_*.rs`・`tests/fixtures/register_v12_*`・`tests/common/mod.rs` を重ねた。
- この固定差分で `cargo test --test register_v12_state` を 1 回だけ実行した。その後は再実行していない。
- `tests/register_v12_state.rs`（T-23・T-26・T-59）と `tests/register_v12_input.rs`（T-44・T-45・T-47）へ、止まる所と理由の注記だけを足した。試験の条件は削っていない（どちらも削除 0 行）。

### 確認できた事実（固定差分 + この branch の試験）

- state（1 回）: 4 passed / 3 failed。T-26 は `disable_callback_url` の stub が false を返して止まる。T-23・T-59 は T-13 の手順で `probe-cb` が待機中に成らず `failed` / `registration_failed`。
- `cargo test --lib register_v12_internal`: 27 passed / 0 failed。`register_v12_internal_t23_cancel_after_callback_wait_never_puts`・`register_v12_internal_callback_wait_without_callback_url_fails_t26`・`register_v12_internal_t59_other_connection_cancel_never_puts`・`register_v12_internal_callback_wait_with_callback_url_waits` を含む。
- `cargo test --lib`（全体）: 122 passed / 0 failed。
- `cargo test --test register_v12_secret`: 9 passed / 0 failed（state の注記を足す前の実行）。
- `cargo test --test register_v12_manifest`: 6 passed / 0 failed。
- `cargo test --test register_v12_input`: 4 passed / 3 failed。T-44・T-45・T-47 が、追加入力の再送の後に待機中に成らず `failed` / `registration_failed`。
- `cargo check --all-targets`: exit 0（input の注記を足した後にも取り直した）。`cargo clippy --all-targets`: error 0 / warning 10（この branch の file では secret 324・325 行の collapsible if と manifest 300 行の contains。直していない）。
- `f8799ec` の製品側の `Events::new` の呼出し（http.rs・server.rs・registration.rs）は全て `None` を渡す。`a32aa4e5` の main.rs・cli.rs・http.rs・server.rs に callback URL の供給口は grep で見つからない。

### 未検証・未実施

- 外の T-23・T-26・T-59・T-44・T-45・T-47 は Red のまま。外から起動した server へ callback URL を供給する入口が未定義で、試験の側では作っていない（新しい製品 API に当たる）。
- input の 3 件の原因が callback URL の供給口の欠如である事は、code の読み（`probe-input-reg` の resume が `wait: callback` を返す、外の `Env` は `start_server(.., None)`）と失敗の形からの推定で、切り分けの実測はしていない。
- 登録処理の記録の中身（`Record.secrets`）は確かめていない。読む為の新しい公開 I/F は作っていない。
- input の注記を足した後は `cargo check` だけを取り直した。試験の再実行はしていない（注記は comment だけ）。
- この試験 branch 単体では内部試験は走らない（`mod` の配線は製品側に在る）。

### 残作業・阻害要因

1. callback URL の設定口の決定（`bb-mv8dx1`、実装は #47 側）。決まれば外の 6 件を取り直す。
2. 最終レビューへの提出（PR と head SHA を Board・Sam へ報告）。
3. log の検査、`tools_list` の差の扱いは上の節のまま。

### 再開の手順

1. `check_messages` で Board・Sam の返信を読む。
2. `repo/test-82r` で `git status -sb` と `git log --oneline -3` を見て、この節の commit が push 済みか確かめる。
3. 再実行は `.scratch/t82-merge-final/packages/superbash` で `CARGO_TARGET_DIR=<root>/.scratch/t82-synth/target` を付けて行う（先に、この branch の上記の file を同じ path へ写す）。state を再実行するのは、callback URL の入口が決まった後だけ。

## 2026-12-30T19:58Z の追記（bb-mwvlyj・bb-zcl1hw: 提出済み、e8dc39a 固定。この節は未 commit）

この節が最新。上の 19:55Z の節は一つ前の状態。この節は作業 tree（`repo/test-82r`）にだけ在り、commit・push していない（Board 指示 `bb-zcl1hw` で PR #124 の head を `e8dc39a` に固定する為）。

### 実施内容

- commit `e8dc39ae66dea3f43a1e4f866f695f3573e8ec12` を通常 push した（`d99ffdf..e8dc39a`、local = remote）。PR #124（https://github.com/agent-hand/superbash/pull/124）の head は `e8dc39a`、OPEN、draft で無い、base `develop`、checks の報告なし、mergeable は UNKNOWN（push 直後の読み取り）。
- Board（`bb-q97tvs` の reply）と Sam へ最終レビューの提出を報告した（どちらも送信済み）。
- Board 指示 `bb-mwvlyj`（#47 PR135 head `293bf03ff84657f17991138f8f5c95ccb808d737` との照合）を受領し、読み取りだけで差分を照合した。
- Board 指示 `bb-zcl1hw` を受領し返信した: 外の 6 件は Red のまま残す。callback 供給の決めは推測しない。条件の削除・弱化はしない。再実行不要。`e8dc39a` 固定で Sam のレビューへ引き渡す。`293bf03` との差が在っても新規試験は要らない。

### 確認できた事実（読み取りだけ）

- `293bf03` は `origin/feat/47-registration-with-96` に在る。`f8799ec` は祖先、`a32aa4e5` は祖先で無い。
- `f8799ec..293bf03` の差は `docs/handoff-47-registration.md` と `src/mcp/register_v12_internal_tests.rs` の 2 file。
- `src/mcp/register_v12_internal_tests.rs` の blob は `293bf03` = `d99ffdf` = `e8dc39a`（`dcee48ec263f`）。
- merge-base `0ab2d5d` からの #95（`a32aa4e5`）の変更 5 file と #47（`293bf03`）の変更 18 file の重なりは 0 件。
- 実測に使った作業 tree（`.scratch/t82-merge-final`）と `293bf03` の差: `src` は #95 の内部試験 2 file（`registration_events_internal_tests.rs`・`registration_expiry_internal_tests.rs`）の追加だけ。`tests` は `common/mod.rs`（実測側は `e8dc39a`・`d99ffdf` と同一 blob `74a4801f3402`、`293bf03` と `a32aa4e5` は `cd6fde3328a2`）と #95 の `registration_events.rs`・`registration_expiry.rs`。`293bf03` に `register_v12_*` の試験 file は無い。
- `293bf03` の製品側の `Events::new` は http.rs 250 行・registration.rs 661 行・server.rs 1039 行で `None` を渡す。

### 未検証・未実施

- `293bf03` の上では試験を実行していない（Board の判断で不要）。上の差分照合だけ。
- 外の T-23・T-26・T-59・T-44・T-45・T-47 は Red のまま。callback URL の供給口は未定義で、試験の側では作っていない。
- 登録処理の記録の中身（`Record.secrets`）は未観測。これは内部の秘密の未観測で、実 Host での確認が未達である事とは別の項目。実 Host での確認も行っていない。
- E5 は Sam のレビューと合流の結果待ち。
- この節は未 commit。remote の引継ぎ文書は 19:55Z の節までで、push 済み・提出報告済みの事実は remote に載っていない。

### 残作業・阻害要因

1. Sam のレビューと合流の結果を待つ。
2. callback URL の設定口（`bb-mv8dx1`）が決まれば、外の 6 件を取り直す。

### 再開の手順

1. `check_messages` で Board・Sam の返信を読む。
2. `repo/test-82r` で `git status -sb` を見る。この文書だけが未 commit の変更として残っている（` M docs/handoff-82-credential-register-v12.md`）。head 固定が解かれた後、次の commit に併せて載せる。
3. 再実行は `.scratch/t82-merge-final/packages/superbash` で `CARGO_TARGET_DIR=<root>/.scratch/t82-synth/target` を付けて行う。指示が在るまで実行しない。

## 2026-12-30T20:10Z の追記（bb-tuod7q: Sam の最終レビュー指摘対応。T-26 の stub 廃止）

この節は commit に含める。上の 19:58Z の節（それまで未 commit）も同じ commit に併せて載せる。この節の後の push・PR の変更・報告の結果は、この節より後の追記を見る。

### 実施内容

- Board 指示 `bb-tuod7q`（Sam 由来）を受領し返信した。session の名前を `SB-82-test-review-fix`、概要を `#82 test/82-credential-register-v12 repo/test-82r` にした。
- 元の head `e8dc39ae66dea3f43a1e4f866f695f3573e8ec12` を local の branch `backup/82-e8dc39a` に残した（push していない）。未 commit だった 19:58Z の節は `.scratch/t82-handoff-local-1958Z.patch`（47 行）に保全した。
- `packages/superbash/tests/register_v12_state.rs`: 常に false を返す stub `disable_callback_url` と、その `assert!` を削除した。T-26 は既存の起動経路（`Env::new` の `start_server`）のまま `begin` を 1 回呼び、起動 1 回・`rec[0].startHasCallbackUrl == false`・`failed` / `registration_failed`・`action` 無しを直接確かめる。差分は +6 / -12 行。T-26 の他の assert と、T-23・T-59 の条件は変えていない。注記の comment 2 か所を現状に合わせた。
- 製品コード・設定・起動 flag は変えていない。試験 file 1 つと、この文書だけの変更。

### 確認できた事実

- `grep -c 'disable_callback_url('` は 0（残るのは、廃止を説明する comment の 1 行だけ）。`rustfmt --edition 2024 --check` は exit 0。
- `a2ea36af88b703e8511d60d711a99108a3b7433e`（#47 の候補、`repo/impl-47` に在る）の製品側の `Events::new` は http.rs 250 行・registration.rs 661 行・server.rs 1039 行で `None` を渡す。registration.rs 708〜713 行は `callbackUrl` を任意として `start` へ入れる。
- 差分試験（1 回だけ）: `git archive a2ea36a` の隔離の写し `.scratch/t82-a2ea36a-t26` に、この branch の `tests/register_v12_state.rs`（変更後）だけを写し、`cargo test --test register_v12_state callback_wait_without_callback_url_fails_t26 -- --exact --nocapture` を実行した。結果は 1 passed / 0 failed / 6 filtered out（1.37 秒）。出力は `.scratch/t82-t26-a2ea36a.txt`。
- この写しの `tests/common/mod.rs` は `a2ea36a` の物（blob `cd6fde3328a2`）で、この branch の物（`74a4801f3402`）では無い。state の試験は compile も実行も通った。
- `a2ea36a` に `register_v12_*` の試験 file は無い。
- PR #124 は、この節を書いた時点で OPEN、draft で無い、base `develop`、head `e8dc39a`、mergeable は MERGEABLE、`closingIssuesReferences` に #82 が在る。
- remote の `integration/80-02-registration` と `develop` は、どちらも `0ab2d5d92ca344707c5a59c65c941515d960fe63`。`a2ea36a` は `integration/80-02-registration` の祖先で無い。

### 未検証・未実施（この節を書いた時点）

- 実行したのは T-26 の 1 件だけ。state の他の 6 件、input・manifest・secret・内部試験は、この変更の後は再実行していない（指示は T-26 だけを 1 回）。
- 外の T-23・T-59・T-44・T-45・T-47 は Red のまま（19:55Z の固定差分での実測。`a2ea36a` の上では実行していない）。callback URL の供給口は未定義で、試験の側では作っていない。
- この branch の `tests/common/mod.rs` と `a2ea36a` の製品の組合せでは T-26 を実行していない。
- push、PR #124 の本文の更新、base の `integration/80-02-registration` への変更、Sam・Board への報告は、この節を書いた時点で未実施。
- 登録処理の記録の中身（`Record.secrets`）は未観測。実 Host での確認も行っていない。GitHub Actions・実秘密・実 API は使っていない。

### 残作業・阻害要因

1. 通常 push（force なし）、PR #124 の本文の更新と base の変更、`closingIssuesReferences` の読み直し。
2. 固定 SHA と T-26 の実測を Sam のレビューと Board へ返す。
3. callback URL の設定口（`bb-mv8dx1`）が決まれば、外の 5 件を取り直す。

### 再開の手順

1. `check_messages` で Board・Sam の返信を読む。
2. `repo/test-82r` で `git status -sb` と `git log --oneline -3`、`git ls-remote origin refs/heads/test/82-credential-register-v12` を見て、この節の commit が push 済みか確かめる。`gh pr view 124 --json baseRefName,headRefOid,closingIssuesReferences` で PR の状態を見る。
3. T-26 の再実行は `.scratch/t82-a2ea36a-t26/packages/superbash` で `CARGO_TARGET_DIR=<root>/.scratch/t82-synth/target cargo test --test register_v12_state callback_wait_without_callback_url_fails_t26 -- --exact`。指示が在るまで実行しない。
4. 戻す時は `backup/82-e8dc39a` が元の head を指している。

## 2026-12-30T22:50Z の追記（bb-nrrj7m: ADR 0001 の同じ最上位への fixture 修正と、別の最上位の否定 case）

この節は commit に含める。push・PR の作成・報告の結果は、この節より後の追記を見る。この節より上は古い状態（PR #124 までの経緯）で、PR #124 は `db793d641b622c795efbf532fbdc88ad09b456fa` で MERGED 済み。

- worktree: `repo/test-82-adr`、branch `test/82-registration-adr-same-top`（base `origin/integration/80-02-registration` `2a358fa1690bc062dfdb7d84072da34b2e91421e`）。
- 固定の製品候補: `candidate/47-96-adr-0001-join` `1a24d0fea832bbbfe10c78a2223ea8f2a2291a51`（`.scratch/t47-adr-join`）。製品コードは変えていない。

### 実施内容

- Board 指示 `bb-nrrj7m`（Sam 由来）を受領し、開始を返信した。session の名前は `SB-82-registration-adr-test`。
- 合成の toolset の `reg(name)` を、最上位の command `{name}` の下に登録の葉 `{name}-reg` を持つ形へ変えた（`subcommands`）。`register.submit.command` は `"{name} {name}-reg"`。最上位に在った葉 `leaf("{name}-reg")` は消した。対象は `tests/register_v12_input.rs`・`register_v12_manifest.rs`・`register_v12_secret.rs`・`register_v12_state.rs`・`src/mcp/register_v12_internal_tests.rs`。
  - 理由: 候補の `apps.rs` の `plan_submit` は、credentialRef を宣言した登録で、画面の command の最上位と `submit.command` の最上位が違うと `invalid_input` で断る（ADR 0001）。旧 fixture は画面 `probe-x` と別の最上位 `probe-x-reg` を結んでいた。
  - 葉の argv の先頭は `{name}-reg` のままで、記録 file 名（`{sub}.jsonl`）と LEAF_JS の分岐は変えていない。
- 通常の入口からの呼出しの名前を `probe-cb probe-cb-reg`（manifest の T-48、内部試験の T-48）と `probe-pw probe-pw-reg`（secret）へ変えた。manifest の T-49 の `tools_list` の期待の名前も `probe-cb probe-cb-reg`・`probe-direct probe-direct-reg` へ変えた（available の期待は同じ）。
- `tests/fixtures/register_v12_baseline_e4c2e3f.json` を取り直した。差分は 1 行（`superbash-command` の `description`）。
- 新しい否定 case: 内部試験に `register_v12_internal_adr0001_cross_top_submit_never_puts` を足した。合成の command `probe-cross`（credentialRef `probe-x`、`submit.command` は別の最上位の `probe-direct probe-direct-reg`）への開始が `invalid_input`、`registrationId` 無し、登録コマンドの起動 0 回、`put` 0 回である事を見る。
- 旧 targetKey・session fallback の期待: 対象の 5 file を `targetKey|target_key|fallback|Scope::Session|mcp-session` で検索して 0 件。修正は無い。
- `with_credential_root` を含む行の差分は 0 件（#137 の担当分は触っていない）。

### 確認できた事実（固定候補 `1a24d0f` の写し `.scratch/t82-adr-run` での実行。最終の内容は run4）

- 写しは `1a24d0f` の detached worktree に上の 6 file だけを上書きした物。実行の後に `cmp` で worktree と同じ事を見た。
- `cargo test --no-fail-fast --lib`: 126 passed / 0 failed（新しい否定 case は ok）。
- `register_v12_manifest`: 6 passed / 0 failed。`register_v12_secret`: 9 passed / 0 failed。
- `register_v12_input`: 4 passed / 3 failed（T-44・T-45・T-47）。`register_v12_state`: 5 passed / 2 failed（T-23・T-59）。
- Red の 5 件は、どれも `waiting` を期待した所で `failed` / `registration_failed`（callback 待ち。既知の外の callback の 5 件）。隠していない。期待も変えていない。
- `rustfmt --edition 2024 --check` は exit 0。変更は試験の 6 file とこの文書だけ。
- 記録: `.scratch/t82-adr-run4.log`・`.scratch/t82-adr-run4-lib.log`。

### 未検証・未実施（この節を書いた時点）

- 実行は 1 回では無い。修正の途中で複数回実行した（T-49 だけの 1 回、run3、run4 など）。最終の内容での実行は run4 の 1 回。
- lib・`register_v12_*` の他の試験 target（`tests/apps.rs` など）は、この変更では実行していない。
- base の `integration/80-02-registration`（`2a358fa`）の製品の上では、この試験を実行していない（そこには同じ最上位の制約が無い想定で、未確認）。
- 外の否定 case（HTTP + MCP client）は足していない。否定 case は内部試験の 1 件だけ。
- GitHub Actions・実秘密・実 API・本番・新規起動は使っていない。merge・close はしていない。

### 残作業・阻害要因

1. push（force なし）、試験だけの PR（base `integration/80-02-registration`、`Closes #82`）、`closingIssuesReferences` の読み直し。
2. 固定 SHA・合否・残件を Board と sam へ報告。
3. 外の 5 件（T-23・T-59・T-44・T-45・T-47）は callback URL の供給口が決まるまで Red。

### 再開の手順

1. `check_messages` で Board・Sam の返信を読む。
2. `repo/test-82-adr` で `git status -sb`、`git log --oneline -3`、`git ls-remote origin refs/heads/test/82-registration-adr-same-top`、`gh pr list --head test/82-registration-adr-same-top` を見る。
3. 再実行は `.scratch/t82-adr-run/packages/superbash` へ 6 file を写し、`CARGO_TARGET_DIR=<root>/.scratch/t82-synth/target cargo test --no-fail-fast --test register_v12_input --test register_v12_manifest --test register_v12_secret --test register_v12_state` と `cargo test --no-fail-fast --lib`。指示が在るまで実行しない。

## 2026-12-30T22:55Z の追記（bb-nrrj7m: push・PR #157 の作成の結果と、Development の紐付けの残件）

この節が最新。上の 22:50Z の節は push の前の状態。この節の commit は文書だけの変更で、試験 file は `098afb9` と同じ。

### 実施内容

- commit `098afb9d742aa4a569b762112372bd6920a67c8f`（試験 6 file と 22:50Z の節）を `origin/test/82-registration-adr-same-top` へ通常 push した（新しい branch、force なし）。
- 試験だけの PR #157 を作った（https://github.com/agent-hand/superbash/pull/157）。base `integration/80-02-registration`、OPEN、draft で無い。本文の 1 行目は `Closes #82`。
- この節を足す文書だけの commit を同じ branch へ通常 push する（PR #157 の head はその commit へ進む。SHA は `git log --oneline -1` と `gh pr view 157 --json headRefOid` で見る）。

### 確認できた事実（読み取り）

- `gh pr view 157 --json closingIssuesReferences` は空（作成の直後と、その後の読み直しの 2 回）。repo の default branch は `main` で、PR の base は `integration/80-02-registration`。
- Issue #82 の timeline に、PR #157 からの `cross-referenced`（2026-12-30T22:46:41Z）が在る。Issue #82 は OPEN。
- Issue #82 の `linkedBranches` は `test/82-credential-register` と `test/82-credential-register-v12`（`db793d6`）の 2 つ。`test/82-registration-adr-same-top` は入っていない。
- PR #124 は MERGED、head `db793d641b622c795efbf532fbdc88ad09b456fa`、`closingIssuesReferences` に #82 が在る。PR #124 の timeline には `connected`（2026-12-30T16:44:39Z、actor `tamamushi`）が在る。PR #157 の timeline は `committed` だけ。
- PR #135 は OPEN、head `17c83707ab5e3d2e42b7c7efa9ec36d6ec40a330`。触っていない。local の `backup/82-e8dc39a` は残っている。
- `gh issue develop` の help に、既に在る branch を Issue へ紐付ける option は見当たらない（`--name` は新しく作る branch の名前）。

### 未検証・未実施

- PR #157 と Issue #82 の Development の正式な紐付け（`closingIssuesReferences` に #82 が出る状態）は未達。本文の `Closes #82` と `cross-referenced` だけが在る。PR #157 を merge した時に #82 が自動で閉じるかは未確認。
- 既に在る branch・PR を API から Issue へ紐付ける方法は試していない（方法を確認できていない）。PR #124 の `connected` がどの操作で付いたかは未確認。
- 22:50Z の節の「未検証・未実施」はそのまま（base `2a358fa` の上での実行なし、他の試験 target の実行なし、外の否定 case なし）。
- merge・close・GitHub Actions・実秘密・本番・新規起動はしていない。

### 残作業・阻害要因

1. Development の紐付け: PR #157 の画面の Development から Issue #82 を選ぶ操作（人の手）か、別の方法の指示が要る。Board と sam へ判断を仰ぐ。
2. 外の callback の 5 件（T-23・T-59・T-44・T-45・T-47）は Red のまま。callback URL の供給口が決まれば取り直す。
3. Sam のレビューと合流の結果待ち。

### 再開の手順

1. `check_messages` で Board・Sam の返信を読む。
2. `repo/test-82-adr` で `git status -sb`、`git log --oneline -3`、`gh pr view 157 --json state,headRefOid,closingIssuesReferences` を見る。
3. 紐付けの方法の指示が在れば、その操作の後に `closingIssuesReferences` を読み直して、この文書へ結果を足す。
4. 再実行の手順は 22:50Z の節と同じ。指示が在るまで実行しない。
