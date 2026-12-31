# 引継ぎ: #195 登録の共通 I/F の独立試験（中継 page・registration 欄）

- 対象: GitHub `agent-hand/superbash` Issue #195 の独立試験（共通側。GitHub 固有の T-11〜T-15 は対象外）
- worktree: `repo/test-195`、branch `test/195-registration-common-test`、基点 `9c3ed66`
- crate: `packages/superbash`（cargo はこの dir で実行する）
- 固定仕様: 作業機の `.scratch/spec-195-github-app-manifest-registration.md`（3.2・3.3・6.2〜6.4）
- 指示: Board `bb-wxpisl`（受領は返信済み）

## 2026-12-31 追記 1: 試験 4 file の作成と基点の製品での実測（旧い状態。最新は追記 3）

### 実施した事

- 親 fixture `tests/reg195_support/mod.rs` を作った（正式 binary を loopback で起動、合成の登録コマンド、record の seed・読取り、生の HTTP）。
  - record の置き場: `<sandbox>/home/.local/state/superbash/credentials` の下、`superbash::mcp::exec::credential_scope_dir(root, project)` の中の `<sha256(最上位 command 名) の hex>.json`。
  - 通常の実行: `superbash-command` の `action: execute`、`name: "probe195 probe195-run"`。
- `tests/reg195_fixture_smoke.rs`: fixture の自己確認（仕様の assert は持たない）。
- `tests/registration_form_relay_195.rs`（仕様 3.2・3.3、6.4 T-9 の中継 page の分。9 test）。subagent A（run 1147）は file を書かずに終わったので、親が引き取って書いた。
- `tests/registration_existing_record_195.rs`（仕様 6.4 T-1〜T-10 の共通側と単一キー。11 test）。subagent B（run 1149）が書き、親が試験側の誤りを直した:
  - T-6 input: 合成の応答の形を製品の入力 step に合わせた。
  - T-6 poll: `retryAfterMs: 0` は製品の範囲（1000〜30000 ms）の外だった。1000 にし、`register_status` を繰り返して再開を待つ形にした。
  - T-8 保存の失敗: 試験から外した。製品は書く前に scope dir を 0o700 に直す（`src/credential.rs` の `walk_below_root` → `set_private_mode`）ので、dir を 0o555 にしても保存は失敗しない。既存 record を残したまま外から保存を失敗させる合成が無い。record 無しの保存の失敗は既存の `tests/credential_manager.rs` の T-41 が見ている。
- 既決境界（Board `bb-wxpisl`）の反映: 実装内の型（PostForm 等）に依存しない。観測は正式 binary への合成 HTTP と MCP の結果だけ。id の在ってよい所は `structuredContent.action.url` だけ。実 Host が `action.url` を model へ展開しない事は試験の対象外（別受入）と doc comment に書いた。

### 確認できた事実（基点 `9c3ed66` の製品での実測。最後の実行）

| file | 結果 |
|---|---|
| `reg195_fixture_smoke` | 1 passed / 0 failed |
| `registration_existing_record_195` | 7 passed / 4 failed |
| `registration_form_relay_195` | 1 passed / 8 failed |

- B の Red 4 件と観測値:
  - `t1_run_strips_registration_from_stdin`: 通常の実行の stdin の `credentials` に `registration` が残っている。
  - `t3_begin_passes_only_existing_registration`: `begin` の要求に `existing` が無い（欄は `op`・`input`・`context` だけ）。
  - `t9_registration_marker_is_not_exposed`: 前提の `existing.registration` が `begin` の要求に無く、そこで落ちる（その後の非露出の assert には到達していない）。
  - `t10_corrupt_record_blocks_begin`: 壊れた record でも開始が `completed` に成る。
- B の Green 7 件: T-2・T-4・T-5・T-6・T-7・T-8（failed・取消・target 不一致）・別の接続元キー。
- A の Red 8 件: 7 件は `post` 付きでも `action.url` が葉の url のままで、中継 URL の形の assert で落ちる（その後の HTML・header・one-shot・400 の assert には到達していない）。`rejected_post_does_not_create_a_relay_page` は、`post` 付きの `http://` と文字列で無い `fields` の値が `waiting` で通る。
- A の Green 1 件: `absent_post_keeps_leaf_url_and_callback_get`（`post` 無しは現行どおり）。
- 判断: 残る Red 12 件は、観測値から製品の未実装（`existing` の受渡し、`registration` の除去、壊れた record での開始の拒否、`post` の中継）による物と見ている。ただし実装済みの製品で Green に成る事は測っていないので、到達していない assert の正しさは未検証。
- `cargo fmt --check` は差分なし。`cargo clippy`（上の 3 test 指定）の指摘は既存の `src/mcp/exec.rs` の `too_many_arguments` 1 件だけで、新しい file の指摘は無い。
- `git status --short` は未追跡の 4 項目だけ（既存 file の変更は無い）。

### 変更 file（全て新規・未追跡。commit・push はしていない）

- `packages/superbash/tests/reg195_support/mod.rs`
- `packages/superbash/tests/reg195_fixture_smoke.rs`
- `packages/superbash/tests/registration_form_relay_195.rs`
- `packages/superbash/tests/registration_existing_record_195.rs`
- `docs/handoff-195-registration-common-test.md`（この文書）

### 未検証・未実施

- 実装済みの製品（#193・#194）での Green。製品の固定 SHA が要る。
- 試験にしなかった条件: 期限切れ（登録の期限までの待ちが要る）、`holds_secret`、既存 record の在る状態での保存の失敗（上の理由）、`fields` の合計の大きさの上限（仕様で値が未定）、`/credential/form/<id>` への GET 以外の method（仕様に無い）。
- 全試験（`cargo test` 全体）と Actions は実行していない。実行したのは上の 3 test だけ。
- commit・push・PR の作成はしていない。
- 別 subagent による読むだけのレビューはしていない。

### 再開の手順

1. `repo/test-195` で `git status --short`・`git log -1 --oneline`・`git branch --show-current` を見る（未追跡 5 項目、HEAD `9c3ed66`）。
2. `packages/superbash` で `cargo test --test reg195_fixture_smoke`（Green で無ければ fixture の誤り）。続けて `cargo test --test registration_existing_record_195`・`cargo test --test registration_form_relay_195` を実行し、上の表と比べる。
3. commit・push・PR は Board の指示に従う。
4. #193・#194 の製品の固定 SHA が届いたら、その上で 2 を測り直す。Red が残れば、試験の誤りか製品の差かを分けて Board へ報告する。試験を製品に合わせて弱めない。

## 2026-12-31 追記 2: Board `bb-4rjkc8` の対応（T-8 の補完・commit・push・draft PR）（push・PR の結果は追記 3。他の内容は有効）

追記 1 のうち「T-8 の保存の失敗は試験から外した」「`holds_secret` は合成できない」「commit・push はしていない」は旧い状態。下が最新。

### Board の指示（`bb-4rjkc8`、sam-http 由来）の要点

- #195 の 5 file だけを通常の commit・push、Issue #195 の Development へ正式に紐付け、`Closes #195` の draft PR を作ってよい。
- 基点の 12 Red は製品未実装の対照であり、合格ではない。
- T-8 の既存 record 在りの保存の失敗は終了条件から削らず、既存の公開 I/F で再現できる fixture を調べる。不可なら具体的な理由と未達を記す。
- 期限切れ等の既決の条件は対応表に維持する。未定の上限・method の契約は足さない。
- 固定の #193・#194 は完成報告の後に渡される。既存 file・製品の変更と Actions の実行はしない。

### 実施した事

- T-8 保存の失敗を試験に戻した（`tests/registration_existing_record_195.rs` の `store_failure_keeps_bytes`）。製品が保存に使う一時 file と同じ名前の directory を先に置く合成で、既存 record を壊さずに保存だけが失敗する。観測値は `status=failed`・`code=store_failed`、既存 record の bytes は不変。scope dir の権限を落とす方法は使えない（製品が書く前に 0o700 に直す）。
- T-8 に `holds_secret` を足した（`holds_secret_keeps_bytes`）。password 型の入力 step で受けた値を `resume` の `completed.credentials` にそのまま入れる合成。観測値は `status=failed`、既存 record の bytes は不変、結果に合成の password が無い。
- 5 file を commit した（この追記を含む commit）。push・Issue への紐付け・draft PR の結果は追記 3 に書く。

### 確認できた事実（基点 `9c3ed66` の製品での実測。commit の直前の実行）

| file | 結果 |
|---|---|
| `reg195_fixture_smoke` | 1 passed / 0 failed |
| `registration_existing_record_195` | 7 passed / 4 failed |
| `registration_form_relay_195` | 1 passed / 8 failed |

- Red 12 件は製品未実装の対照であり、合格ではない。内訳と観測値は追記 1 の表のまま（B: T-1・T-3・T-9・T-10。A: `post` 無しの互換の 1 件以外の 8 件）。
- T-8 は 1 test の中で failed・取消・target 不一致・保存の失敗・`holds_secret` を順に見ており、2 回続けて Green。
- `cargo fmt --check` は差分なし。`cargo clippy --test registration_existing_record_195` の指摘は既存の `src/mcp/exec.rs` の `too_many_arguments` 1 件だけ。

### 仕様 6.4 の条件と試験の対応

| 条件 | 試験 | 基点での結果 |
|---|---|---|
| T-1 | `t1_run_strips_registration_from_stdin` | Red（製品未実装） |
| T-2 | `t2_old_record_stdin_is_unchanged` | Green |
| T-3 | `t3_begin_passes_only_existing_registration` | Red（製品未実装） |
| T-4 | `t4_begin_without_record_has_only_current_fields` | Green |
| T-5 | `t5_old_record_begin_has_no_existing` | Green |
| T-6（callback・input・poll） | `t6_resume_has_no_existing` | Green |
| T-7 | `t7_completed_replaces_whole_record` | Green |
| T-8 failed・取消・target 不一致・保存の失敗・`holds_secret` | `t8_failure_paths_keep_record_bytes` | Green |
| T-8 期限切れ | 試験なし（未達） | 未測定 |
| T-9（MCP の結果・argv・env・stdin・log・callback page） | `t9_registration_marker_is_not_exposed` | Red（前提で落ち、非露出の assert は未到達） |
| T-9（中継 page の HTML）・仕様 3.2・3.3 | `registration_form_relay_195.rs` の 9 test | 1 Green / 8 Red |
| T-10 | `t10_corrupt_record_blocks_begin` | Red（製品未実装） |
| 単一キー（規則の表） | `other_scope_registration_is_not_passed` | Green |

- T-8 期限切れの未達の理由: 登録の期限は 10 分の固定値（`src/mcp/registration.rs` の `DEFAULT_TTL`）。変える入口 `with_registration_ttl` は `pub(crate)` で、正式 binary を外から使う試験からは呼べない。binary の引数・環境変数にも期限を変える入口は見つからなかった（`src` の検索）。10 分待つ試験は作っていない。既存の `tests/register_v12_secret.rs` も同じ理由で期限を crate 内試験に任せている。既存 record の在る状態での期限切れを確かめるには、crate 内試験（製品 file の変更）か、期限を外から変える入口が要る。どちらも #195 の許可の外なので Board の判断を仰ぐ。
- 未定の為に assert にしていない物（足していない）: `fields` の合計の大きさの上限、`/credential/form/<id>` への GET 以外の method。

### 残る assert の到達の条件

| 試験 | 今落ちている所 | 未到達の assert | 到達に要る製品の動き |
|---|---|---|---|
| B T-1 | stdin の `credentials` に `registration` が残る | 無し（最初の仕様の assert） | 通常の実行で `registration` を除く |
| B T-3 | `begin` の要求に `existing` が無い | `existing` の欄が `registration` だけである事、他の欄が要求に無い事 | `begin` に `existing.registration` を渡す |
| B T-9 | 前提の `existing.registration` が無い | 目印が MCP の結果・argv・env・通常の stdin・log・callback page に無い事 | T-3 と T-1 の両方 |
| B T-10 | 壊れた record で開始が `completed` | 起動 0 回、bytes 不変 | 開始の前に record を読み、壊れていれば拒否 |
| A の 7 件 | `post` 付きでも `action.url` が葉の url | 中継 page の HTML・escape・header・CSP・one-shot・同じ 400・id の非露出 | `post` 付きの `interaction` で `action.url` を `/credential/form/<id>` に差し替え、その GET を返す |
| A `rejected_post_does_not_create_a_relay_page` | `post` 付きの `http://` と文字列で無い `fields` が `waiting` | 残りの拒否の例 | `post` 付きの url・`fields` の検査 |

- 未到達の assert は、実装済みの製品で一度も実行されていない。正しさは未検証。

### 変更 file（全て新規。既存 file・製品の変更は無い）

- `packages/superbash/tests/reg195_support/mod.rs`
- `packages/superbash/tests/reg195_fixture_smoke.rs`
- `packages/superbash/tests/registration_form_relay_195.rs`
- `packages/superbash/tests/registration_existing_record_195.rs`
- `docs/handoff-195-registration-common-test.md`

### 未検証・未実施

- 実装済みの製品（#193・#194 の固定 SHA）での Green。
- T-8 期限切れ（上の理由）。
- 全試験（`cargo test` 全体）と Actions の手動実行。
- 別 subagent による読むだけのレビュー。

### 再開の手順

1. `repo/test-195` で `git status --short`・`git log -3 --oneline`・`git branch -vv` を見る。
2. `packages/superbash` で 3 本（`reg195_fixture_smoke`・`registration_existing_record_195`・`registration_form_relay_195`）を実行し、上の表と比べる。
3. #193・#194 の固定 SHA が届いたら、その上で 2 を測り直す。Red が残れば、試験の誤りか製品の差かを分けて Board へ報告する。試験を製品に合わせて弱めない。
4. 期限切れの扱いは Board の回答に従う。

## 2026-12-31 追記 3: push・Issue への紐付け・draft PR の結果。この節が最新

試験の内容・対応表・残る assert の到達の条件は追記 2 のまま有効。この節は外部への操作の結果だけを書く。

### 実施した事と確認できた事実

- commit `7f16dd5`（5 file、2254 行の追加。既存 file・製品の変更は無い）。
- `gh issue develop 195 --name test/195-registration-common-test --base integration/80-02-registration` で、Issue #195 の Development に紐付いた remote branch を `9c3ed66` から作った。`gh issue develop --list 195` に branch が出る事を確認した。
- その branch へ通常の push（`9c3ed66..7f16dd5`。force push はしていない）。
- draft PR #201（https://github.com/agent-hand/superbash/pull/201）。base は `integration/80-02-registration`、本文の先頭は `Closes #195`。
- PR の `closingIssuesReferences` は空だった（作成の直後の観測）。repository の default branch は `main` で、PR の base はそれと違う。Issue との紐付けは Development の linked branch で確認できているが、merge で Issue が自動で閉じるかは未確認。
- この追記は、上の commit の後の文書だけの commit として同じ branch へ push する。

### 未検証・未実施（追記 2 に加えて）

- PR #201 の CI の結果は確認していない。Actions の手動実行はしていない。
- 別 subagent による読むだけのレビュー。レビューの対象は PR #201 の diff（`9c3ed66..HEAD`）。

### 再開の手順

1. `repo/test-195` で `git status --short`・`git log -3 --oneline`・`git branch -vv` を見る（作業ツリーは clean、upstream と同じ位置の筈）。
2. `gh pr view 201 --repo agent-hand/superbash --json isDraft,state,headRefOid` で PR の状態を見る。
3. 以降は追記 2 の再開の手順 2〜4。

## 2026-12-31 追記: 実時間の期限切れ試験（Board 指示 bb-3kjae8 / bb-nb7uly / bb-sc2a22）

この節が最新。上の節は PR201 `bdefb6a` 時点の記録で、期限切れは「未試験」としていた。

### 実施内容
- 試験 file を 1 つ追加: `packages/superbash/tests/registration_expiry_real_ttl_195.rs`（`#[ignore]` の専用 target。通常の `cargo test` では待たない）。
  - 既存 record 付きの登録、未消費の POST 中継 id、実 10 分の経過後に旧 record の bytes がそのまま、葉の追加起動なし、失効 id が未知 id と同じ 400、非露出。
  - 未知 id の比較は 2 種: 実際に発行された id と同じ形・同じ長さの合成未登録値（`same_shape_unknown`）と、固定の値。
- worktree `repo/test-195-expiry`（branch はこの worktree の物、PR201 `bdefb6a` の上）に local commit 2 つ: `636f3f6`（試験の追加）、`9578569`（未知 id を同形・同長にする）。push していない。
- 正式の合成: detached worktree `repo/join-195-expiry`、HEAD `01c7e7f5b7472742e6255c949c76491bd1b700b1`、tree `6c2faa7c28b391c079183cd3e199ccd175dea376`。Sam 固定の候補 `24f395b6910ddc8a1d9bfe1d04cd29a5773d4d1d`（tree `37c21524`、`.scratch/sb-join-193-194-195`）へ上の 2 commit を cherry-pick した物。候補との差分は試験 file 1 つ（478 行の追加）だけ。製品の変更なし。

### 検証の結果
- 合格（実測 1 回）: `cargo test --test registration_expiry_real_ttl_195 -- --ignored --nocapture` を `repo/join-195-expiry/packages/superbash` で実行。`1 passed; 0 failed`、`finished in 604.77s`、終了 status 0。開始 2026-12-31T06:40:42Z、終了 06:50:47Z。
- 測定の後: join worktree は clean で HEAD `01c7e7f`、固定候補の worktree は HEAD `24f395b` のまま clean、試験由来の process の残りなし。
- 注意: 測定の途中（06:47〜06:48 頃、期限の到達より前）に、ハーネスが優先入力の処理のため process group を SIGSTOP で一時停止し、同じ process を再開した。停止の正確な長さは未計測（数十秒）。試験の所要は 604.77s で延びておらず、合格した。停止の無い測定は行っていない。
- build は `CARGO_TARGET_DIR=repo/compose-195-expiry/target` を再利用した（binary の path が compose 側に見えるのはこのため。source は join worktree）。
- 証拠 log: `.scratch/evidence-195-expiry/`（job の stdout・status・started、build log の複製）。元は `.jai-command-runs/1798699234879-3807-219/`。

### 未実施・測定値の無い物
- 既存 21 件の再実行はしていない（指示どおり）。
- 旧い予備実測（独自合成 `repo/compose-195-expiry` detached `4f3b12d`、tree `328e1b7f`）は 10 分の経過前に中止し、測定値は無い。`4f3b12d` と `01c7e7f` の tree の差は試験 file 1 つ（+18/-1、未知 id の変更）で、製品 src の差は 0 行。
- PR201 への push、PR の更新はしていない。
- assert にしていない物（試験 file の頭に記載）: 実 Host が `action.url` を model へ展開しない事、期限の後に同じ接続元で登録をやり直す経路。

### 残作業・再開の手順
1. Sam / Board の判断を待つ: 試験 commit `636f3f6`・`9578569` を PR201 へ push するか。push は未承認なので行っていない。
2. 撤収（判断の後。どれも未実施）: `repo/compose-195-expiry`（旧い予備合成の worktree と、今回の build を置いた `target`）、`repo/join-195-expiry`。証拠 log は `.scratch/evidence-195-expiry/` に複製済みなので、`target` を消しても log は残る。消す時は `git worktree remove --force <path>`。
3. 再測定が要る時: `repo/join-195-expiry/packages/superbash` で上の command を 1 回（10 分強）。
