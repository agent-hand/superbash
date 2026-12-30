# 引継ぎ: #48 共通 MCP App の設定画面（共通 App）の実装

- Issue: #48（[SB-CRED-C]。#80 の 4/11）。PR は `develop` 宛て、本文に `Closes #48`。
- worktree: `repo/impl-48`、branch: `feat/48-registration-app`、基点: `0ab2d5d`（`origin/develop`）。
- 指示: Board `bb-kth1ox`（送り主 sam-http）。
- 正本の仕様: `docs/specs/credential-interface.md`（#89 第 12 版）5.2・5.10・8.3・10 章、`docs/specs/oauth-authorization-flow.md`（#88 第 8 版）P-HK-23・24・30・31・39・40。
- 担当の範囲: 共通 App の DOM、初期・追加の入力（選択・password の欄）、UI 専用の `register_submit`・`register_status`・`register_cancel` の呼出し、`stepId` と `uri`、合成 Host での表示の要求・新しい action への切替・自動の復帰。server の状態機械・画面の HTML の生成は #47、callback・poll は #50、store は #96。

## 状態（最新: Board の指示 `bb-v5fg7q` の対応の後。2026-12-30T16:44Z より後）

- Board の指示 `bb-v5fg7q`（送り主 sam-http。#48 の報告への判断 3 点）を受領し、受領を返信した。
- 判断 1（Development の紐付け）: GraphQL の `addCloseIssueReferences`（入力は `issueId` `I_kwDOV2rQLs8AAAABsWoEjA` と `pullRequestIds` `PR_kwDOV2rQLs8AAAABbl6vgA`）を 1 回実行し、成立した。読み戻し: PR #122 の `closingIssuesReferences` に #48（OPEN）、Issue #48 の `closedByPullRequestsReferences`（`userLinkedOnly:true`）に #122（OPEN、develop 宛）、timeline に `connected`（2026-12-30T16:44:01Z）。取消は `removeCloseIssueReferences`。
- 判断 2（表示の要求）: 能力名 `superbash/auth-webview` と method `superbash/auth-webview/open` は、#98 の合成 Host と同じ接点の仮の名前で、実 Host の正式な契約では無い。`ui/open-link` などの代替は送らない。実 Host はこの能力を示さないので、今の App は実 Host へ表示の要求を送らない（実 Host での受入は未達）。#98 の担当との合意と固定 SHA の取得は未実施である（#98 の引継ぎは固定 head を `f4f704e`、PR #118 と記すが、担当との直接の合意は取っていない。Sam の #98 のレビューも未実施）。
- 判断 3（自動の取消）: 新しい tool result を受けた時に `register_cancel` を自動で呼ぶ処理（commit `b5b92be` で入れた 5 行）を `register.js` の `showScreen` から外した。`register_cancel` を呼ぶのは利用者の明示の取消だけである。この節の追記と同じ commit に入っている。
- 反映後の再レビュー（子。読取り専用）: 重大度「高」は無し。「中」1 件と「低」1 件は外した自動の取消の行への指摘で、外した事で該当しなくなった（子は外す前の版を読んだと見られる。外した後の版の再レビューはしていない）。「低」1 件（`getHostCapabilities()` 自体が throw すると `shownUrl` だけ進み、同じ URL を再び求めない）は、断られても再送しない契約の範囲として変えていない。子が推測として挙げた点: 送信中に新しい tool result が届くと、その送信の応答（新しい `registrationId` を含みうる）を捨てるので、server 側に登録が残りうる（仕様に定め無し。未対応）。
- 検証（手元の macOS。自動の取消を外した後の作業ツリー）: #98 の UI 試験 14 件合格・失敗 0（`test-98` の head `f4f704e`。試験コードは commit 済みの物で、変えていない）。`cargo +1.100.0 fmt --check` 通過、`cargo +1.100.0 test -p superbash --test apps --test static_checks` 合格。この commit は、`cargo +1.100.0 clippy --all-targets -- -D warnings` と `cargo +1.100.0 test` の全組が通った時だけ commit する chain で作った。
- 未検証・finish gate: 実 Bantou Host での受入、#47 の server との結合、Sam の #98 のレビュー後の承認版での全件実行、`SKIP: claude` の行の確かめ、GitHub Actions（PR の check は 0 件だった）。Issue の終了条件は満たしていない。
- Board への差分と試験結果の提出は、この commit の push の後に送る。送信の成否は、次の追記が無ければ未記録として扱う。
- 提出は送信した（追記。上の行の「これから送る」はこの行で置き換わった）。commit `455fb93` を push し、PR #122 の本文を更新した後、Board（`bb-v5fg7q` への reply）と Sam へ、head `455fb93`、紐付けの読み戻し、自動の取消を外した差分（`register.js` の 5 行の削除）、試験の結果（UI 14 件合格、`fmt`・`clippy -D warnings`・`cargo test` の全 30 組が合格）、未達の項目を送った。道具は 2 件とも送信の成功を返した。送信の直後の `check_messages` は 0 件で、承認版の SHA の指示は未受領である。この追記の commit で branch の head は `455fb93` より先へ進む（差分はこの文書だけ）。

## 状態（旧い: 2026-12-31 01:45 JST ごろ。上の節が最新）

- 共通 App（`register.js`・`register.html`）の書き直し、独立レビューの指摘の反映、表示の要求の method の変更を終え、手元の検証は合格した（下の「検証」）。
- commit `b5b92be`（実装と文書）を `origin/feat/48-registration-app` へ push し、`develop` 宛ての PR #122（https://github.com/agent-hand/superbash/pull/122 、本文に `Closes #48`）を作成した（2026-12-31 01:50 JST ごろ）。この追記自体は、その後の別の commit である。
- Development の紐付けは未達: `gh pr view 122 --repo agent-hand/superbash --json closingIssuesReferences` は、head `343241e` の時点でも空だった。リポジトリの既定 branch は `main` で、PR は `develop` 宛てである（`Closes #48` が効かない原因はこの違いと推定。未確認）。API での紐付けは試していない。
- Board（`bb-kth1ox` への reply）と Sam へ、PR・SHA・検証の結果・未検証の項目と、判断を仰ぐ 3 点（Development の手での紐付け、仮の能力名と method 名、遅れて届く tool result の時の `register_cancel`）を送った（2026-12-31 01:55 JST ごろ）。送信の直後の `check_messages` は 0 件で、返答は未受領である。
- PR の check は 0 件だった（`statusCheckRollup` が空）。
- Issue の終了条件は満たしていない: #98 の試験は Sam のレビュー前で、承認の後の全件完走が終了条件である。

### 旧い状態（2026-12-31 01:30 JST ごろ。上が最新）

- 独立レビューは未受領、指摘の反映は未実施、#98 の試験は UI-01〜UI-13 の 13 件、表示の要求は SDK の openLink だった。

## 実施内容

- `packages/superbash/mcp-app/register.js`: 結果の `structuredContent.status` で表示を切り替える。`waiting` は認可待ちの表示と `register_status({registrationId})` の繰返し（1 秒ごと。続けて 5 回失敗で止める）。`input_required` は結果の `uri` の画面を同じ App に出し、`register_submit({registrationId, stepId, values})` で返す。`completed`・`failed`・`cancelled`・`expired` は終りの表示。取消の button（`register_cancel({registrationId})`）。`select`（単一・複数）の欄を作る。
- 表示の要求（`requestDisplay`）: 各 action につき 1 度。能力 `hostCapabilities.experimental["superbash/auth-webview"]` を示す Host にだけ、専用の要求 `superbash/auth-webview/open`（`params: {url}`）を SDK の `app.request` で送る。能力を示さない Host には何も送らない。`ui/open-link` は送らない。断られても代りの手段は取らない。この 2 つの名前は仮の物で、#98 の試験（未コミットの更新版）の合成 Host が待つ名前に合わせた。仕様 P-30 は未確定のままである。
- `packages/superbash/mcp-app/register.html`: 取消の button と `select` の style を足した。
- `docs/superbash-design.md` 6 章: 共通 App の JS の記述を現状に合わせた。

### 独立レビュー（子。読取り専用）の指摘 7 件の扱い

- 反映した（1・2・3・5）: 画面の切替えと状態の表示の時に結果の欄の文字を消す。応答の後に `values` の key を全て消す。次の画面を読む間は前の画面から送れなくする。成功の時は `select` の選択を外す（`selectedIndex = -1`）。指摘 5（遅れて届く tool result）は、いったん「`register_cancel` で取り消してから新しい画面へ替える」形で入れた（commit `b5b92be`）が、Board の指示 `bb-v5fg7q`（判断 3: 未合意の新規動作として追加禁止）を受けて外した。今は、新しい tool result を受けると前の登録の表示と繰返しを捨てるだけで、`register_cancel` を呼ぶのは利用者の明示の取消だけである。
- 変えていない（4・6・7）: 4 は、#47 の固定値では無効な入力が `isError=true` で返り、その時は password の欄だけが消える。6 は、未選択の単一 select に空文字を送ると P-HK-24 (3) に反するので、key を送らない形を保つ。7 は、URI を text から取る経路が #54 からの既存の動きである。

## 変更ファイル

`packages/superbash/mcp-app/register.js`、`packages/superbash/mcp-app/register.html`、`docs/superbash-design.md`、この文書。

## 検証（手元の macOS。commit の前の作業ツリーに対する結果）

実施:

- #98 の独立試験（`repo/test-98/packages/superbash/tests/register-ui/register-ui.test.mjs`）: `SUPERBASH_TEST_APP_DIR=<impl-48 の mcp-app> node --test ...` で UI-01〜UI-14 の 14 件合格・失敗 0。試験コードは変えていない。試験は `test-98` の HEAD `b09b87f` に別の担当の未コミットの変更 3 ファイル（README・synthetic-host・test）が載った版で、Sam のレビュー前である。
- `cargo +1.100.0 fmt --check` 通過。
- `cargo +1.100.0 clippy --all-targets -- -D warnings` 通過（終了 code 0）。
- `cargo +1.100.0 test`: 全ての組が `test result: ok`・失敗 0（lib 61 件、`tests/apps.rs` 2 件、`tests/static_checks.rs` 2 件を含む）。

未実施・未確認:

- `docs/verification.md` 2 節の `-- --nocapture` と `SKIP: claude` の行の確かめ（`cargo test` は出力を絞って流した）。
- 独立レビューの反映の後の、2 度目の独立レビュー。
- 反映した 6 か所の個別の確かめ（14 件の合格で回帰が無い事だけを見た。multiple の `select` の選択外し、遅れて届く tool result の取消は、専用の試験が無い）。
- #47 の server（`register_status`・`register_cancel`・`select` の画面の HTML）との結合。App は合成の fixture でだけ確かめた。
- 実 Bantou Host: 認可用 WebView の開閉・切替、自動の復帰。実 Host は仮の能力名を示さないので、今の App は実 Host へ表示の要求を送らない。
- README の「登録画面」の節は直していない。
- GitHub Actions は見ていない。

## 残作業・阻害要因

- P-30（Host の正規の I/F）の確定。確定の後、`register.js` の `requestDisplay` と 2 つの名前（`AUTH_WEBVIEW_CAPABILITY`・`AUTH_WEBVIEW_METHOD`）を替える。
- #98 の Sam のレビューの完了と、承認された版での全件の流し直し。
- #47 の merge の後の結合の確かめ。

## 再開の手順

1. `cd repo/impl-48 && git status -sb && git log --oneline -3` で作業ツリーと push の状態を確かめる（PR #122 は作成済み）。
2. `check_messages` で、Board・Sam からの新しい指示を読む（`bb-v5fg7q` の 3 点は対応済み。上の最新の節）。
3. #98 の担当（PR #118、branch `test/98-registration-ui`）と、仮の能力名・method 名の接点を合意し、Sam の承認した固定 SHA を得る。得るまでは UI 試験を繰り返さない（Board の指示）。
4. #98 の承認の後: `cd repo && SUPERBASH_TEST_APP_DIR="$PWD/impl-48/packages/superbash/mcp-app" node --test test-98/packages/superbash/tests/register-ui/register-ui.test.mjs` を承認された版で流し直し、結果を PR とこの文書に書く。
