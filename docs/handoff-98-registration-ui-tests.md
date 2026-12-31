# 引継ぎ: #98 共通登録画面（共通 App）の独立試験

- Issue: #98（#80 の項目 4/11）。製品の実装は #48（別の担当）。
- branch: `test/98-registration-ui`／worktree: `repo/test-98`／基点: `fcd3e4b`
- 指示の経路: bantou-board の instruction（Sam 由来）。

## 2026-12-31 の状態（最新。指示 bb-f3yf62 の修正の後）

下の「古い状態」の節の数字（13 件・変異 8 件・`ui/open-link` の仮置き）は、この節で置き換わった。

### 実施した事

- 指示 bb-f3yf62（Board 経由の Sam の指示。PR #118 のレビュー）を受領し、修正を 1 回入れた。
- `ui/open-link` を、専用の認可 WebView の要求として扱うのをやめた。合成 Host の `JUNCTION` に、仮の内部 adapter の名前を固定した: method `superbash/auth-webview/open`（`params.url`）、capability `hostCapabilities.experimental["superbash/auth-webview"]`。
- `ui/open-link` は、外の browser を開く一般の要求として合成 Host が別に記録する（`external`）。認可待ちを通る試験（UI-04・UI-12〜14）で、1 件も無い事を見る。
- 否定ケース UI-14（専用の認可 WebView の能力を示さない Host）を足した。拒否の UI-13 にも同じ検査が効く。
- `select`・`multiselect` の HTML の形と、`multiselect` の値（文字列の配列）は変えていない。既存の試験の期待は弱めていない。

### 確認できた事実（実測。node v24.16.0、macOS の Google Chrome）

- #48 には、実 Host の側の method・capability の名前が無かった（Issue の本文と remote の branch を照合）。固定した名前は仮であり、実 Host がこの名前に対応しているかは確かめていない。
- 同梱 SDK の `ui/open-link` の説明は「URL to open in the host's browser」である。
- 製品の現行の共通 App（基点 `fcd3e4b`）: 14 件中 4 件合格（UI-01〜03、UI-14）、10 件不合格（UI-04〜13）。UI-14 の合格は、現行の App が認可待ちで Host に何も求めないためである。
- 参照用 App（`.scratch/t98-ref/mcp-app`。専用の要求だけを送る形に直した）: 14 件合格。
- 変異版 10 件（全試験で実行）: 全て、狙った試験が不合格になった。足した 2 件は、断られた時に `ui/open-link` で代りに開く → UI-13、能力が無い時に `ui/open-link` で開く → UI-14。
- 実行の後の残りの確認で、試験用の Chrome の process と一時 profile が見えた。親は `node --test test-98/packages/...`（`repo/` からの起動）で、この session の実行（`packages/superbash` からの起動）とは形が違い、5 秒後には別の pid・別の profile に替わっていた。同じ時に動いていた読み取りだけの子（run 433・435）の実行と見ているが、誰の物かは確かめていない。この session の実行が残さない事は、今回は切り分けて確かめられていない。

### 変更 file（この修正）

- `packages/superbash/tests/register-ui/helpers/synthetic-host.mjs`
- `packages/superbash/tests/register-ui/register-ui.test.mjs`
- `packages/superbash/tests/register-ui/README.md`
- `docs/handoff-98-registration-ui-tests.md`（この文書）

### 未実施・未検証

- 実 Bantou Host・実 WebView での確認（開閉・切替・callback の到達、固定した adapter の名前への対応）。
- 実装（#48）の後の再実行。Linux・CI での実行。既存の試験（`cargo test` など）の再実行。
- 子（run 433・435）の結果は、指示（追加の分担は不要）に従い、この修正の範囲に入れていない。

### 残作業

- 修正の commit `cac234a` は `origin/test/98-registration-ui` へ push した（実施済み。push の後に local と remote の head が一致する事を見た）。
- PR #118 と Issue #98 の Development の紐付けは実施した（GraphQL `addCloseIssueReferences`、引数は `issueId`・`pullRequestIds`）。実施の後、PR #118 の `closingIssuesReferences` に #98 が出る事を見た。1 回目は引数の名前を誤って失敗し、2 回目で成功した。
- PR #118 の本文は、修正の後の内容（14 件・専用の認可 WebView の adapter・UI-14）に更新した（実施済み。本文の読み戻しで確認）。
- Board への報告（指示 bb-f3yf62 への reply。固定した head と試験の変更）は、この追記の commit を push した直後に送る。この追記を書いた時点では未送信で、送信の成否はこの文書に記録していない。報告する head は、この追記の commit である（`cac234a` との差分はこの文書だけ）。
- Sam の独立レビューの結果と merge は未実施（待ち）。

### 再開の手順

1. `cd repo/test-98/packages/superbash && node --test tests/register-ui/register-ui.test.mjs` で現状（14 件中 4 件合格・10 件不合格）を再現する。
2. 実 Host の側の名前が決まった時は、`helpers/synthetic-host.mjs` の `JUNCTION.displayMethod`・`JUNCTION.displayCapability` だけを合わせる。
3. 自己検査: `SUPERBASH_TEST_APP_DIR=<参照用 App の dir> node --test ...`、変異は `cd .scratch/t98-ref && node mutants.mjs`（10 件で約 7 分）。

## 2026-12-31 の状態（古い状態。指示 bb-f3yf62 の修正の前）

### 実施した事

- `packages/superbash/tests/register-ui/` に独立試験 UI-01〜UI-13 を追加した。共通 App の実物を headless Chrome の sandbox iframe に載せ、親ページを合成 Host にする。製品の file は変更していない。
- 試験そのものの自己検査を、repo の外の作業用の場所（`.scratch/t98-ref/`。提出しない）で行った。

### 確認できた事実（実測）

- 製品の現行の共通 App（基点 `fcd3e4b`）: 13 件中 3 件合格（UI-01〜03）、10 件不合格（UI-04〜13）。不合格は、表示の要求・追加の入力の画面を待つ所の時間切れ（UI-07 は前の試験の表示が無いため）。
- 参照用 App（担当の仕様の読みで作った最小の物）: 13 件合格。
- 変異版 8 件: 全て、狙った試験が不合格になった。
- headless Chrome は、利用者の操作の無い `window.open` を popup blocker で止め、試みが page として現れなかった（`--disable-popup-blocking` を付ける前は、`window.open` での代替の変異を検出できなかった。付けた後は検出した）。
- 約 289KB の `Runtime.evaluate` を CDP に載せると WebSocket が切れた。App の HTML は HTTP で渡している。

### 変更 file

- `packages/superbash/tests/register-ui/register-ui.test.mjs`（新規）
- `packages/superbash/tests/register-ui/helpers/synthetic-host.mjs`（新規）
- `packages/superbash/tests/register-ui/README.md`（新規。対応表・実行の手順・仮に置いた点）
- `docs/handoff-98-registration-ui-tests.md`（この文書）

### 検証

- 実施: `cd packages/superbash && node --test tests/register-ui/register-ui.test.mjs`（node v24.16.0、macOS の Google Chrome）。結果は上のとおり。実行の後に Chrome の process と一時の profile が残らない事も見た。
- 未実施: Linux・CI での実行。`cargo test` などの既存の試験の再実行（製品の file は変更していない）。実装（#48）の後の再実行。実 Host・実 WebView での確認。

### 残作業・阻害要因

- push と PR の作成は実施した（2026-12-31 追記）。commit `98e128e` を `origin/test/98-registration-ui` へ push し、`develop` 向けの PR #118（https://github.com/agent-hand/superbash/pull/118 、Closes #98）を作った。Sam の独立レビューは未実施（待ち）。merge はしていない。
- 仕様が決めていない点を仮に置いている（README の「仕様が決めていない点」）。特に、Host への表示の要求の method（仮に `ui/open-link`）は #89 P-30 が未決で、決まった時に `JUNCTION.displayMethod` を合わせる。
- 参照用 App と変異の script は `.scratch/t98-ref/` にあり、repo に入れていない。
- 指示（bb-d6hazt）からの逸脱（2026-12-31 追記）: 指示は「軽量 clear 子に fixture・否定ケースを分担し、親が統合」としていたが、子への委任は行っていない（会話の履歴に委任の記録が無い）。fixture・否定ケースを含め、試験は親の session だけで書いた。追加で子に否定ケースの洗い出しをさせるかは、Sam の判断を待つ。
- Board への完了報告は送信した（2026-12-31 追記）。指示 bb-d6hazt への reply として、PR #118、実測の結果、上の逸脱、未検証の項目、仮に置いた点を送り、道具は送信の成功を返した。報告に書いた branch の head は `14fd809` で、この追記の commit で head はそれより先に進む（差分はこの文書だけ）。報告で Sam に判断を仰いだ事: (1) 子への分担を今から行うか、(2) 表示の要求の method の仮置き（`ui/open-link`）で良いか。この追記の時点で返答の内容は記録していない。

### 再開の手順

1. `cd repo/test-98/packages/superbash && node --test tests/register-ui/register-ui.test.mjs` で現状（3 件合格・10 件不合格）を再現する。
2. #48 の実装が入った後、同じ command を再実行する。不合格が残る時は、README の「仕様が決めていない点」と実装の形を比べ、`helpers/synthetic-host.mjs` の `JUNCTION`・`screenHtml` だけを合わせる。
3. 自己検査をやり直す時: `SUPERBASH_TEST_APP_DIR=<参照用 App の dir> node --test ...`、変異は `.scratch/t98-ref/mutants.mjs`。
