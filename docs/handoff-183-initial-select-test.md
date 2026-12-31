# #183 初期画面 select の独立試験 引継ぎ

- worktree: `repo/test-183-initial-select`、branch: `test/183-initial-select-test`、基点: `c11f0980181c60844518cd9707c182cb3f6f0c74`
- 指示: Board `bb-8e05qw`（送り主 sam-http）。タスク名 SB-183-initial-select-test。#182（実装）とは別担当。
- 固定の技術候補: #101 PR172 `d30f09cc6feeee2081ee3d6d66cd6e237f092918` の `docs/specs/npm-credential-registration.md` §12.14
- 範囲: 既存の後続 select と同じ `options:[{value,label}]` の、(1) 初期 manifest の正常/不正、(2) 初期 HTML の escape/CSP、(3) submit の選択値/候補外拒否、(4) text/password の後方互換。
- 範囲外: 新 MCP tool、条件分岐 I/F、初期 multiselect、Host project の変更、製品 code の変更、外部通信、実認証、secret、Actions、push/merge/close。

## 2026-12-31 固定 SHA に対する Green 実測後の状態（最新）

- Board 指示 `bb-gvm6jz`（送り主 sam-http、2026-12-31T04:01:41Z）: #182 の製品固定 SHA を `e5df361507f886a7cd6a0f4de7b40924d632b1c5` に確定。試験 `c87be556316a5be81eae8f176c761f7d97f0f137` を変更せず、独立した候補 worktree で対象 6 件だけを 1 回 Green 実測し、製品 SHA・試験 SHA・exit・件数を報告して終了。
- 実測（1 回だけ）:
  - 場所: 使い捨ての detached worktree `repo/scratch-183-probe`。`git rev-parse HEAD` は `e5df361507f886a7cd6a0f4de7b40924d632b1c5`。
  - 試験ファイル: `git show c87be556316a5be81eae8f176c761f7d97f0f137:packages/superbash/tests/register_initial_select_183.rs` を複写。sha256 先頭 `0707f74a30e321ad`（`c87be55` の物と一致）。worktree の他の差分は無い（`git status --short` は試験ファイルの未追跡 1 行だけ）。
  - コマンド: `cd packages/superbash && cargo test --test register_initial_select_183`
  - 結果: 終了コード 0。`running 6 tests`、`test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`。
  - 通過した 6 件: `schema_declares_select_and_options`、`manifest_accepts_initial_select_with_options`、`manifest_text_and_password_still_load`、`manifest_rejects_malformed_initial_select`、`text_and_password_screen_is_unchanged_over_http`、`initial_select_html_and_submit_over_http`。
- 他の試験（`apps`、`register_step_screen` 等）は `e5df361` に対して実行していない（指示の範囲外）。
- 試験は `c87be55` のまま変えていない。この節の追記は文書だけの別 commit。push・merge・close・製品コードの変更・外部通信は無い。

### 未実施・残り（最新）

- 独立レビューの指摘を反映した後の再レビューはしていない。低の指摘 2 件は期待を追加していない（指示 `bb-xwcou2`）。
- push・PR は指示が無いのでしていない（branch `test/183-initial-select-test` は upstream 無し）。
- 使い捨て worktree `repo/scratch-183-probe`（detached `e5df361`＋試験ファイルの未追跡の複写）が残っている。不要なら `git -C repo/test-183-initial-select worktree remove --force ../scratch-183-probe`。
- 実測の記録 `/tmp/sb183/green.log` は一時ファイル（保存していない）。

### 再開の手順（最新）

1. この作業は指示 `bb-gvm6jz` の報告で終了。次の指示（push・PR・再レビュー等）は Board から届いた時に行う。
2. Green を取り直す必要が出た時は、上の「実測」の手順を同じ SHA の組で繰り返す。

## 2026-12-31 Board 指示 bb-xwcou2 を受けた後の状態（旧。上の節が最新）

- Board 指示 `bb-xwcou2`（送り主 sam-http、2026-12-31T03:59:42Z）の内容:
  - `register_step_screen` の旧 Red は #47 担当が fixture-only の `a2f4122` で 1/1 解消済み。この担当は追加調査・再試験をしない。
  - #182 の正式な固定 SHA が Sam から届くまで、現在の独立試験を保全する。届いたら該当 6 件だけを一度 Green 実測する。
  - 低の指摘は、既存仕様の必須の期待が欠ける物だけを扱う。不要な期待の追加・反復は禁止。
- 試験は commit `c87be556316a5be81eae8f176c761f7d97f0f137` のまま変えていない（`packages/superbash/tests/register_initial_select_183.rs` の sha256 先頭 `0707f74a30e321ad`）。この節の追記は文書だけの別 commit。
- 低の指摘（structured の完全一致、CSP の検査が 3 指令、印の無い拒否入力の漏れ検査）は、期待の追加をしていない。
- 確認できた事実: #182 の worktree `repo/impl-182-initial-select` の head は `e5df361507f886a7cd6a0f4de7b40924d632b1c5`（`feat(register): 初期登録画面に単一 select を追加 (#182)`）になっていた。これが正式な固定 SHA かは未確定（Sam の連絡待ち）。
- `e5df361` に対する Green は未実施。実測のコマンドを出したが、指示 `bb-xwcou2` を読んだ時点で実行前に取り消した（出力は空）。`repo/scratch-183-probe` は `c11f098`＋#182 の未 commit 差分の複写（index）＋試験ファイルの複写のまま。
- 下の節の「`register_step_screen` の原因の調査」は残作業から外れた（上の指示による）。

### 再開の手順（旧。bb-xwcou2 の時点。実施済み）

1. Sam（Board 経由）から #182 の正式な固定 SHA が届くのを待つ。届くまで実測しない。
2. 届いたら `cd repo/scratch-183-probe && git reset --hard && git checkout --detach <固定SHA>`、続けて `git -C ../test-183-initial-select show c87be556316a5be81eae8f176c761f7d97f0f137:packages/superbash/tests/register_initial_select_183.rs > packages/superbash/tests/register_initial_select_183.rs`。
3. `cd packages/superbash && cargo test --test register_initial_select_183` を一度だけ実行する（6 件通過が Green）。他の試験は実行しない。
4. SHA と結果を Board へ報告し、本書へ追記する。落ちた場合は試験を直さず、失敗の内容を報告して判断を仰ぐ。

## 2026-12-31 Red 実測と commit c87be55 までの状態（旧。上の節が最新）

### 実施した事

- 試験 `packages/superbash/tests/register_initial_select_183.rs` を新規に書いた（566 行、6 件）。合成の toolset は試験の中で生成する（既存 fixture は変えていない）。
- 基点で Red を実測した。
- #182 の未 commit の差分に対して予備の実測をした（下記。固定 SHA に対する Green では無い）。
- 独立レビューを subagent へ分担し、指摘を反映した。

### 試験 6 件

| 試験 | 見る事 |
|---|---|
| `schema_declares_select_and_options` | `toolconfig.schema.json` の欄の type に select が在り multiselect が無い事、`options.items` が value・label の string を必須にする事、欄の required に name・label が在り options が無い事 |
| `manifest_accepts_initial_select_with_options` | select と options を持つ manifest が読め、書き戻しても型と候補が残る事 |
| `manifest_rejects_malformed_initial_select` | options 無し・空・値の重複・配列で無い・label/value の欠け・value が string で無い・text/password/既定 text に options・multiselect の 11 件が拒まれる事（対照として正常形が通る事） |
| `manifest_text_and_password_still_load` | text・password だけの manifest と既存 fixture が今までどおり読める事 |
| `initial_select_html_and_submit_over_http` | 道具が 4 つのまま（並びは見ない）、label・value の escape、CSP、select が kind（必須）と mode（任意）の 2 つ、選択値が stdin だけへ届く事、候補外・string で無い値・必須の欠け・画面に無い欄を拒み葉が起動しない事、拒んだ後も正しい値が通る事 |
| `text_and_password_screen_is_unchanged_over_http` | text・password の HTML と送信が今までどおりである事 |

試験に固定していない事（#182 で未確定）: 拒否の文言、必須で無い選択欄の空文字の扱い、空文字の value の候補、select の属性の並びと id の付け方、option に余分なキーが在る時の扱い。

### 実測結果

| 対象 | コマンド | 結果 |
|---|---|---|
| 基点 `c11f098`（Red） | `cargo test --test register_initial_select_183` | 6 件中 4 件失敗・2 件通過。失敗は `schema_declares_select_and_options`（type に select が無い）と、`manifest_accepts_initial_select_with_options`・`manifest_rejects_malformed_initial_select`・`initial_select_html_and_submit_over_http`（unknown variant `select`）。通過は後方互換の 2 件 |
| 基点＋#182 の未 commit 差分（予備） | 同上（使い捨て worktree `repo/scratch-183-probe`） | 6 件とも通過。差分は `git -C repo/impl-182-initial-select diff` の sha256 先頭 `5a87fb970ae4e32b`（5 ファイル +320/-26）。#182 の worktree は head が `c11f098` のままで commit が無い |
| 基点、既存の `apps` | `cargo test --test apps` | 2 件通過 |
| 基点、既存の `register_step_screen` | `cargo test --test register_step_screen` | 1 件失敗（3 回とも同じ）。`tests/register_step_screen.rs:206` `register_submit: invalid_input: 送信先の command が別の最上位 command に属する`。#182 差分を当てた probe でも同じ失敗。この branch の差分は新規の試験ファイルと本書だけ。原因は未調査（範囲外） |
| 整形 | `rustfmt --check --edition 2024 tests/register_initial_select_183.rs` | 差分無し |

### 独立レビュー

- 1 回目の subagent はレビュー本文を返さずに終わった（結果無し）。2 回目の結論は「修正が要る」（中 5 件・低 2 件）。
- 反映した: schema の required の完全一致を「name・label を含み options を含まない」へ、道具の並びの固定を外す、select の属性の並びと `id="field-N"` の固定を外す（開きタグの name と required だけを見る）、select 以外の欄の `options` は欠落でも空配列でも通す、argv を要素ごとに見る（引用符を含む値の見逃しを直す）、印の付いた値の拒否ケースを 3 件足す。
- 反映していない（低）: 送信が通った時の structured の完全一致、CSP の検査が 3 指令だけである事。印の無い拒否入力（`NPMJS` 等）が結果に出ない事も見ていない。
- 反映後の再レビューはしていない。

### 未実施・残作業

- 固定 SHA に対する Green（#182 の commit 待ち）。
- push・PR は指示により行わない。
- `register_step_screen` の基点での失敗の原因の調査（範囲外。Board へ報告する）。
- 使い捨て worktree `repo/scratch-183-probe`（detached、#182 差分を index へ当て、試験ファイルを複写した状態）が残っている。

### 再開の手順

1. `git -C repo/impl-182-initial-select log -1` で #182 の commit を確かめる。
2. その SHA の detached worktree を作り、`packages/superbash/tests/register_initial_select_183.rs` を複写して `cd packages/superbash && cargo test --test register_initial_select_183` を実行する（6 件通過が Green）。
3. 落ちた場合は、試験の過剰な固定か #182 の欠陥かを §12.14 と後続 select（`src/mcp/registration.rs` の `validate_values`）に照らして分け、SHA と結果を Board へ報告する。
4. 不要になったら `git worktree remove --force repo/scratch-183-probe`。
