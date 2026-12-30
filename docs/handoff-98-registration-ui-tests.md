# 引継ぎ: #98 共通登録画面（共通 App）の独立試験

- Issue: #98（#80 の項目 4/11）。製品の実装は #48（別の担当）。
- branch: `test/98-registration-ui`／worktree: `repo/test-98`／基点: `fcd3e4b`
- 指示の経路: bantou-board の instruction（Sam 由来）。

## 2026-12-31 の状態（最新）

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
