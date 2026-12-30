# 引継ぎ（全般）

作業別の引継ぎは `docs/handoff-*.md` にある。この文書は、作業別の文書を持たない作業の引継ぎを新しい順に追記する。

## 2026-12-31 #88 PR #91: 第 8 版の承認の後の PR 本文の更新と develop との競合の解決（指示 `bb-acfc9h`）

状態（最新。#88 についてはこの節が最新で、下の第 8 版の節の「第 8 版そのものの承認は受けていない」は旧い記述）: bantou-board の指示 `bb-acfc9h` を受けた。指示は、第 8 版 `e4ca93e` を「実doc確認・Sam技術レビュー承認」と書く。本人の承認では無い。PR #91 は未 merge、Issue #88 は OPEN である。

対象: branch `docs/88-oauth-spec`、worktree `repo/spec-88`、PR #91（base は `develop`）。

### 実施した事

- PR #91 の題を「docs(#88): 共通 OAuth 認可フローの詳細仕様書（第 8 版）」にし、本文を第 8 版の内容へ書き直した。本文の 1 行目は `Closes #88` である。
- `origin/develop`（`fcd3e4b`）を merge した（merge commit `4ae342d`、親は `e4ca93e` と `fcd3e4b`）。競合は `docs/handoff.md` の 1 か所だけで、#88 の節と develop の #84 の節を両方残し、#81 の見出しは develop 側の文言を採った。
- 通常の push をした（force では無い）。その後に、この節を足す文書だけの commit を 1 つ足した。

### 確認できた事実

- `4ae342d` の `docs/specs/oauth-authorization-flow.md` の blob は `3d7c03c` で、`e4ca93e` と同じである。
- 競合の解決の結果は、#88 の節を除くと develop 版の `docs/handoff.md` と一致した（script で照合）。
- `4ae342d` の時点で PR #91 は `MERGEABLE` / `CLEAN`、develop との差は 3 file（`docs/handoff-88-s01-readings.md`・`docs/handoff.md`・`docs/specs/oauth-authorization-flow.md`）、追加 1618 行、削除 0 行だった。check は 0 件だった。
- PR #91 の `closingIssuesReferences` は空、#88 の `closedByPullRequestsReferences` も空だった（本文に `Closes #88` がある状態で）。develop 向けの PR では、open の #92・#94 も空、merge 済みの #93・#90・#87・#86 には付いていた。

### 未確定・未検証

- Development の紐付けが空である原因は確かめていない。merge の時に #88 が自動で閉じるかも確かめていない。
- build と test は実行していない（文書だけ）。develop から入った code と test（#83・#85 の分）は、この枝の上で実行していない。
- 第 8 版の節に書いた未確認の事項（#89 の仕様書との照合、現行の code の `reason` の既存の値、mermaid の描画、8 章の試験の実行）は、そのまま残っている。

### 変更した file

- `docs/handoff.md`（競合の解決と、この節）。仕様書と製品の code は、この作業では変更していない（develop から merge で入った file を除く）。

### 残作業・再開の手順

1. `gh pr view 91 --repo agent-hand/superbash --json headRefOid,mergeable,mergeStateStatus,closingIssuesReferences` で今の状態を読む。
2. Development の紐付けが要る時は、GitHub の画面の PR #91 の Development から #88 を選ぶ（この担当は行っていない）。または merge の後に #88 を手で閉じる。どちらにするかは Sam と Board の判断を待つ。
3. PR #91 の merge は、この担当は行わない（指示の範囲の外）。

## 2026-12-31 #88 仕様書（第 8 版）: Sam の技術レビューの承認と、#89 との I/F を合わせる文面の修正（指示 `bb-w6rjub`）

状態（最新）: bantou-board の指示 `bb-w6rjub`（送り主は `sam-http`）を受けた。指示は、第 7 版 `0cca90b` の正本 6.10・7.5 を「Sam技術レビューとして承認」と書き、#89 との I/F の矛盾をなくす最終 1 回の文面の修正だけを求める。その修正を仕様書 `docs/specs/oauth-authorization-flow.md` に入れ、第 8 版にした。本人の承認では無い。第 8 版そのものの承認は受けていない。試験は条件を書いただけで、実行していない。

対象 branch は `docs/88-oauth-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-88`、PR は [#91](https://github.com/agent-hand/superbash/pull/91)。第 7 版の commit は `0cca90b6772f426a6ac7f82e2e195c4facbecfd0`。第 8 版の固定 SHA は、この節を含む commit である（`git log -1 --format=%H -- docs/specs/oauth-authorization-flow.md` で確かめる）。

実施内容:

- 指示 `bb-w6rjub` の受領を Board へ返信した。
- 根拠 2.12（S22）を足した。
- `input_required` の結果を top level の `{registrationId, status, stepId, uri}` にし、入れ物 `step` をやめた。`action` を `{type: 'open', url}` にした。
- 登録 ID・step・画面・取消を、登録を始めた HTTP の MCP の session にだけ許した。別の session と知らない登録 ID は同じ `not_found`、無効な step と値は `invalid_input` にした。
- `register_cancel` の結果の形と終った登録での扱い、再送で要る一時の値（個別の側の `context`）、HTTP の登録だけ（session の無い要求は `scope_unbound`）、`callbackUrl`（既存の HTTP の設定の明示の値）、新しい `action` での WebView の切替えを書いた。
- 試験の期待を合わせ（T-31・T-36・T-38・T-40〜T-42・T-47〜T-50）、T-52 を足した。

読んでいない物・確かめていない事（指示は追加調査なしと書く）:

- #89 の仕様書。#89 と矛盾が無くなったかは確かめていない。
- 現行の code の `reason` の既存の値（`not_found`・`invalid_input` と衝突するか）、既存の HTTP の設定、session の扱い。
- 6.10.1〜6.10.13 と 7.5 に残る旧い名前は、6.10.14 の前書きの読替えの注で扱った。全ての箇所を書き直してはいない。

作成者の読みで足した所: 開始の `values` の検査の不一致も `invalid_input` とする事（P-HK-39）、画面の resource を別の session が読む時の断り方（P-HK-23）、「put禁止を条件」を取消の後に引渡し点を呼ばない事と読んだ事（P-HK-40）。

変更 file: `docs/specs/oauth-authorization-flow.md`、`docs/handoff.md`。製品の code・test・個別の provider・Host は変更していない。

検証（commit の前に行った物）: 置換は全て「一致が 1 か所」を確かめてから書いた。表の列数の不一致、試験 ID の重複、`git diff --check` を見た。未実施: mermaid の描画の確認。8 章の試験の実行（実装は #95、本体は #50）。6.10.7 の未実証の事項は、どれも実証していない。

残作業と再開の手順:

1. この節の commit の後で、通常の push、PR #91 へのコメント、Board への固定 SHA の報告を行う。済んだかは、PR #91 の head（`gh pr view 91 --repo agent-hand/superbash --json headRefOid`）と末尾のコメントで確かめる。
2. 次の指示は agent-messenger の `check_messages` で読み、受領を返信してから扱う。指示は文書の反復なしと書くので、指示の無い直しはしない。
3. 編集は `.tmp-88/` の script（今回は `edit_j.py`・`check_j.py`）と同じやり方で行う。`edit_c.py`・`edit_h.py` は前提が古く、実行しない。

## 2026-12-31 #88 仕様書（草案・第 7 版）: S06 の最終レビュー（指示 `bb-458x1i`）の反映

状態（第 7 版の時点。今は古い。最新は上の第 8 版の節）: bantou-board の指示 `bb-458x1i`（送り主は `sam-http`。S06 の最終レビュー。対象は第 6 版 `8fc2809`）を、仕様書 `docs/specs/oauth-authorization-flow.md` に反映し、第 7 版にした。承認はされていない（S06・E06 は未完了）。試験は条件を書いただけで、実行していない。

対象 branch は `docs/88-oauth-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-88`、PR は [#91](https://github.com/agent-hand/superbash/pull/91)。第 6 版の commit は `8fc2809a01620861a342ffffa686fc5ebbf1dc1c`。第 7 版の固定 SHA は、この節を含む commit である（`git log -1 --format=%H -- docs/specs/oauth-authorization-flow.md` で確かめる）。

実施内容:

- 指示 `bb-458x1i` の受領を Board へ返信した。
- 正本を 6.10 系（6.10.1〜6.10.14）と 7.5 だけにし、6.1〜6.9、7.1〜7.4、9 章の Q2・Q6 を履歴と明記した。
- 根拠 2.11（S21・G16）と、6.10.14（P-HK-38〜P-HK-46）を足した。内容は、公開の道具の名前（現行の `register_tool` のまま、`register_submit`・`register_status`・`register_cancel`）、`status` の名前（`input` を `input_required` に替えた）、`stepId` と `state`、callback の path `/credential/callback`、通常の MCP の経路、個別の側の分担、時間と大きさの限り、Issue の分担（#50・#47・#96・#48・#95）である。
- P-HK-37 の独自の配備の切替え（作成者の案）を取り下げ、非露出の実証を受入の必須の条件にした。P-HK-36 の、password の値を持つ期間を S21 の記載に替えた。
- 試験 T-48 を直し、T-49〜T-51 を足した。

確認できた事実:

- Issue #47・#48・#50・#95・#96 は OPEN である（題と状態だけを見た）。
- #89 の branch `docs/89-credential-interface-spec` の、`docs/specs/` の最新の commit は `da5bf33`（題は第 10 版）である。

読んでいない物・確かめていない事:

- #89 の仕様書の第 10 版の本文。S21 が「#89と共有する」と書く判断が、#89 にどう書かれているか。
- #88 の本文の 00:40 の記載（初めの 3 節までを見て、そこには無かった）。本人の会話の原文。
- Bantou の code、npm の CLI の source と文書、現行の Runner の上限の値（この版では読み直していない）。

変更 file: `docs/specs/oauth-authorization-flow.md`、`docs/handoff.md`。製品の code・test・個別の provider・Host は変更していない。

検証（commit の前に行った物）: 置換は全て「一致が 1 か所」を確かめてから書いた。表の列数の不一致、提案 ID と試験 ID の重複、新しい提案 ID の 8 章での対応、`git diff --check` を見た。未実施: mermaid の描画の確認。8 章の試験の実行（実装は #95、本体は #50）。6.10.7 の未実証の事項は、どれも実証していない。

作成者の案として残した所（Sam のレビューの対象）: `register_cancel` の入力・結果の形と終った登録での扱い（P-HK-40）、結果の入れ物 `step`（P-HK-39）。決めていない事: 2FA の後の再送で password の値を葉へ渡す形（6.10.8 の 17）、callback の URL の設定の置き場所、限りの具体の値。

残作業と再開の手順:

1. この節の commit の後で、通常の push、PR #91 へのコメント、Board への固定 SHA の報告を行う。済んだかは、PR #91 の head（`gh pr view 91 --repo agent-hand/superbash --json headRefOid`）と末尾のコメントで確かめる。
2. Sam の承認を待つ。次の指示は agent-messenger の `check_messages` で読み、受領を返信してから反映する。
3. 編集は `.tmp-88/` の script（今回は `edit_i.py`・`check_i.py`）と同じやり方で、一致が 1 か所で無い置換があれば書かない。`edit_c.py`・`edit_h.py` は前提が古く、実行しない。

## 2026-12-31 #88 仕様書（草案・第 6 版）: password の型の再認証の入力と #89 の図 `213b38d`・`b4774e9` の反映（S06 の途中）

状態（第 6 版の時点。今は古い。最新は上の第 7 版の節）: bantou-board の指示 `bb-ih0su2`（本人 2026-12-31 00:36 の指示）と `bb-4u124j`（00:38 の Sam の技術決定）を、仕様書 `docs/specs/oauth-authorization-flow.md` に反映し、第 6 版にした。送り主はどちらも `sam-http`。承認はされていない（S06・E06 は未完了）。#50 の実装は始めていない。文書だけの変更である。製品・個別の provider・Host の実装は足していない。

対象 branch は `docs/88-oauth-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-88`、PR は [#91](https://github.com/agent-hand/superbash/pull/91)。第 5 版の commit は `56aa03ad136d27a0432760b78e55de5078fb4f8a`。第 6 版の commit は、この節を含む commit である（SHA は PR #91 の head と、PR のコメントで確かめる）。

### 実施した事

1. 根拠 2.10 を足した（G15、S16〜S20）。00:36 は #88 の本文の「本人指示」の節の記載（G15）、00:38 は Sam の技術決定（S18〜S20）として書き、本人の合意としては書いていない。
2. 6.10.13 を足した（P-HK-33〜P-HK-37）。password の型の再認証の入力は、既存の `register_submit({registrationId, stepId, values})` で受け、既存の Runner 経由で登録の葉の stdin へ渡す。別の秘密入力のサービスは作らない。値は道具の結果・画面の resource・log に出さず、memory の登録の記録の中だけに持ち、完了・失敗・取消・期限で破棄し、永続の保存に書かない。Token の手入力は無い。
3. P-HK-37: password の欄の受付は既定で行わず、非露出の実証が済むまで配備で有効にしない。既定で断る事と切替えを持つ事は作成者の案である。
4. P-HK-21・P-HK-22・P-HK-27 を直した（`input` の欄の `type` に `password` を足した）。
5. 試験 T-47・T-48 を足した。合成の葉での条件で、本体の側だけである。
6. 6.10.7 の 12（非露出が未実証である事。Host と Center の側を含む）、6.10.8 の 16（未決の事）、7.5、9 章の Q8・Q9、10 章を合わせた。

### 確認できた事実

- #89 の図 `b4774e9dd9570b8abba5487bb8fb1e037231706b` は branch `origin/docs/89-credential-interface-spec` にあり、`docs/specs/credential-sequence.md` の blob は `d4680ec27dbff285e4362326c2c71caf7f748f25` である。
- 図 `b4774e9` は、型 `InputField` の `type` に `password` を足し、現行経路での履歴・ログ・非露出の成立を未実証と書く。
- #88 の本文の先頭の節は「2026-12-31 00:38 Sam技術決定」で、Sam の技術判断であると書く（読んだ時の更新時刻は 2026-12-30T15:40:04Z）。

### 変更した file

- `docs/specs/oauth-authorization-flow.md`（第 6 版。921 行）
- `docs/handoff.md`（この節）

### 検証

行った事: 編集 20 件は、置換前の一致が全て 1 である事を確かめてから書いた。表の列の数の不一致は 0、定義の表の中の提案 ID の重複は 0（P-HK は 37 件）、試験 ID は 48 件で重複は 0、`git diff --check` の出力は無い。

行っていない事:

- T-47・T-48 を含む試験は、条件を書いただけで、実行していない（実装が無い）。
- password の非露出（Host・Center・本体・既存の Runner・通常の model の呼出しの経路）は、どれも実証していない。Bantou の code は読んでいない。
- 図は `835a434`→`213b38d`→`b4774e9` の `credential-sequence.md` の差分を読んだ。全文は読み直していない。`213b38d`→`b4774e9` で変わった他の 2 つの file（1 つは `docs/specs/credential-interface.md`）は読んでいない。
- 図が引く npm の CLI の source と npm の文書は読んでいない。実物の npm での認可・Token の発行は試していない。
- 本人の会話の原文は見ていない。mermaid の描画は確かめていない。
- 5.4・5.5 と 6.1〜6.9・7.1〜7.4（旧案）の記載は残したままである。

### 残作業・阻害要因

- Sam のレビューと承認（S06・E06）。指示が続いて届いているので、次の指示で版が変わり得る。
- 未決: 6.10.8 の 1〜16。第 6 版で足したのは 16（password の欄の受付の切替えの形、再認証の要求の有無を本体が確かめる方法、値を持つ「再送に必要な期間」の範囲、classic の OTP だけの時の経路、Host と Center の側の仕組み）。
- `credential-interface.md` の変更と、この仕様書の `put` の記載の整合は確かめていない。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-88 && git status -sb && git log --oneline -3` で、手元と PR #91 の head が同じである事を確かめる。
2. agent-messenger の `check_messages` で、bantou-board の新しい指示を読む。指示には受領を返信する。
3. 指示が図の新しい commit を指す時は、`git fetch origin` の後、`git diff b4774e9dd9570b8abba5487bb8fb1e037231706b <新しい commit> -- docs/specs/` で差分を読む。#88 の本文の先頭の節も読む。
4. 仕様書を直す時は、2 章に根拠の節を足し、6.10・7.5・8 章・9 章・10 章を合わせる。置換は一致が 1 である事を確かめてから書く。
5. この文書に新しい節を足し、commit・push の後、固定 SHA を PR #91 のコメントと Board へ出す。

## 2026-12-31 #88 仕様書（草案・第 5 版）: 認可用の WebView の前提と #89 の図 `835a434` の反映（S06 の途中）（旧い状態。最新は上の節）

状態（当時。今は第 6 版）: bantou-board の指示 `bb-iezway`（送り主は `sam-http`。本人 2026-12-31 00:31 の訂正）を、仕様書 `docs/specs/oauth-authorization-flow.md` に反映し、第 5 版にした。承認はされていない（S06・E06 は未完了）。#50 の実装は始めていない。文書だけの変更である。Bantou・個別の provider・製品の実装は足していない。

対象 branch は `docs/88-oauth-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-88`、PR は [#91](https://github.com/agent-hand/superbash/pull/91)。第 3 版の commit は `f99de419219c34b738148540dc12efa98c00b9d8`、第 4 版の commit は `828b22c88b839a68d898612324e8b61fddaee2bf`（PR のコメントは [issuecomment-8225852359](https://github.com/agent-hand/superbash/pull/91#issuecomment-8225852359)）。第 5 版の commit は `56aa03ad136d27a0432760b78e55de5078fb4f8a` である。

### 実施内容

- 根拠の節 2.9 を足した。G14（#88 の本文の 00:31 の本人の訂正の記載）、S14（#89 の図 `835a434269b55741f3513cdfaa2cfb51a7ff5f33`、blob `bd49537e817c76ec3088c77999a6f6835db18581`）、S15（指示 `bb-iezway`）。S14 は Sam の設計案で、本人の合意として書いていない。
- 6.10.12（認可用の WebView。P-HK-30〜P-HK-32）を足した。認可の公式の画面は Bantou の Host の認可用の WebView で開く前提とし、外部の既定の browser を代りに使わない。完了の検知は本体、WebView を閉じる事と共通 App へ戻す事は Host である。待ちの後の追加の入力へは利用者の操作無しに進む。
- P-HK-12 の「SDK の `openLink` で Host に開かせる」を直した。画面が Host に求める I/F は未決とした（6.10.8 の 15）。
- 5.6 の N5、6.10.1 の callback 型の行、7.5 の表（Bantou の Host の行を足した）を合わせた。
- 6.10.7 の 2・3 を直し、11（Host の WebView の開閉と復帰、Bantou の PR #212 の現行との食い違い）を足した。試験 T-46、9 章の Q5・Q9、10 章を合わせた。
- 5.4・5.5 と 6.1〜6.9・7.1〜7.4（旧案）の「利用者の browser」と `ui/open-link`・`openLink` の記載は、そのまま残した。一致しない所は 6.10.12 を採ると 2.9 に書いた。

### 確認できた事実

- 仕様書の差分は、commit の前で 47 行の追加と 15 行の削除（`git diff --stat`）。`git diff --check` の出力は無い。
- 検査 script の結果: 表の列の数が合わない行は 0。「ID・提案」の定義の表の中の P-HK は 32 件で、定義の無い P-HK の参照は 0。定義の表の中の ID の重複は 0。6.10.x・7.5 への参照で見出しの無い物は 0。試験の行は T-01〜T-46 の 46 行で重複は 0。提案の ID で 8 章に対応の無い物は 0。
- 図の commit `835a434` は `origin/docs/89-credential-interface-spec` に含まれ、file の blob は指示の値と同じだった（`git rev-parse`）。

### 未確定・未検証

- Bantou の PR #212 とその file（`docs/design/mcp-apps-host.md`、`mcp-app-host.ts`）は読んでいない。食い違いの記載は、#88 の本文と図 `835a434` の記載を引いた物である。
- Host の認可用の WebView の開閉・復帰、WebView からの callback の到達、3 つの provider の公式の画面の WebView での動きは、どれも実証していない（6.10.7 の 11）。
- 図 `835a434` は、`d1a1a17` からの差分を読んだ。全文は読み直していない。
- 指示の「#89図のff-only/参照」は、図を参照する事と読み、図をこの branch へ取り込んでいない。この読みは確かめていない。
- 本人の会話の原文は見ていない。G14 は #88 の本文の記載による。
- 6.10.7 の 11 項目は実証していない。6.10.8 の 15 項目は決めていない。T-26〜T-46 は条件を書いただけで、code も test も無い。
- mermaid の図の描画は確かめていない。5.5・7.4 の図は旧い記載のままである。
- PR #91 の題は「草案・第 1 版」のままである。

### 変更 file

- `docs/specs/oauth-authorization-flow.md`（第 5 版）
- `docs/handoff.md`（この節）

### 残作業・阻害要因

- Sam の再レビュー待ち。指摘があれば直す。承認の後、承認済みの SHA を固定する（S07）。
- 作業中も bantou-board の指示が続けて届いた。再開の時は、先に未読を読む。
- #50 は、Sam の指示があるまで実装しない。

### 再開の手順

1. agent-messenger の `check_messages` で未読を読み、受領を返す。
2. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-88 && git status -sb && git log --oneline -3` で head を確かめる。
3. `gh pr view 91 --repo agent-hand/superbash --json comments,reviews` と `gh issue view 88 --repo agent-hand/superbash` で、Sam の返事と #88 の本文の今の版を読む。#89 の図の新しい commit が指示にあれば、`git diff 835a434 <SHA> -- docs/specs/credential-sequence.md` で差分を読む。
4. 直す時は 6.10 だけを直す（6.1〜6.9 と 7.1〜7.4 は旧案）。6.10.6〜6.10.12・7.5・8 章・9 章・10 章の対応を合わせ、上の検査（列の数、ID の定義と参照、試験の ID）をし直してから commit・push し、固定の SHA を PR と bantou-board へ返す。

## 2026-12-31 #88 仕様書（草案・第 4 版）: 追加の入力と #89 の図 `8d3ef6c`・`d1a1a17` の反映（S06 の途中）（旧い状態。最新は上の節）

状態（当時。今は第 5 版）: bantou-board の指示 `bb-otbcvv` と `bb-lqe6po`（どちらも送り主は `sam-http`）を、仕様書 `docs/specs/oauth-authorization-flow.md` に反映し、第 4 版にした。承認はされていない（S06・E06 は未完了）。#50 の実装は始めていない。文書だけの変更である。Gitea・GitHub・npm の個別の定義と実装は足していない。

対象 branch は `docs/88-oauth-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-88`、PR は [#91](https://github.com/agent-hand/superbash/pull/91)。第 3 版の commit は `f99de419219c34b738148540dc12efa98c00b9d8`。第 4 版の commit は `828b22c88b839a68d898612324e8b61fddaee2bf` である。

### 実施内容

- 根拠の節 2.7 を足した。G12（#88 の本文の 00:22 の本人の指摘の記載）、S10（#89 の図 `8d3ef6cc3125dfc516814b2b32efd65d9a2f29c1`）、S11（指示 `bb-otbcvv`）。
- 根拠の節 2.8 を足した。G13（#88 の本文の 00:25 の本人の指示の記載）、S12（#89 の図 `d1a1a173b02cbbefcb3edc724b289b53e175cad1`）、S13（指示 `bb-lqe6po`）。S10・S12 は Sam の設計案で、本人の合意として書いていない。
- 6.10.9（追加の入力。P-HK-22〜P-HK-27）を足した。個別の側が `input` で入力の定義を返し、本体は表示、入力の受領、形の検査、step の相関だけを行う。権限の候補、選択値の検証、権限を明示した認可の URL の組立ては個別の側である。P-HK-5・6・11・16・17・19・21 を直した。
- `resume` の入力で、本体が発行した値（`start`）と個別の側の `context` を分けた（P-HK-5）。項目の名前は図 `d1a1a17` の型に合わせた。全ての `resume` で `start` を渡す事は作成者の案である。
- 6.10.11（個別の取得方式と公式の画面の差。P-HK-28・P-HK-29）を足した。本体は取得方式で分岐しない。安全な取得の経路が成立しない方式を、登録の成功として扱わない。
- 6.1〜6.9 と 7.1〜7.4 の見出しに【旧案】と書いた（14 件）。6.10 が旧案から引き継ぐ項目を 6.10.10 に並べた。T-01〜T-25 は旧案の試験で、条件では無いと注を直した。
- 6.10.7 に 8〜10 を、6.10.8 に 11〜14 を足した。7.5、8 章の T-40〜T-45、9 章の Q8・Q10・Q11、10 章を合わせた。

### 確認できた事実

- 仕様書の差分は、commit の前で 131 行の追加と 37 行の削除（`git diff --stat`）。`git diff --check` の出力は無い。
- 検査 script の結果: 表の列の数が合わない行は 0。「ID・提案」の定義の表の中の P-HK は 29 件で、定義の無い P-HK の参照は 0。定義の表の中の ID の重複は 0。6.10.x・7.5 への参照で見出しの無い物は 0。試験の行は T-01〜T-45 の 45 行で重複は 0。提案の ID で 8 章に対応の無い物は 0。
- 図の差分（`git diff 8d3ef6c d1a1a17`）は、冒頭の文、3 章の型の `resume` の 1 行と `context` の項、5 章の GitHub の例、6 章の npm の例である。

### 未確定・未検証

- 本人の会話の原文は見ていない。G12・G13 は #88 の本文の記載による。
- 図が引く Gitea・GitHub・npm の公式の頁と実装は読んでいない。6.10.7 の 9・10 は、図 `d1a1a17` の記載を引いただけである。
- 図 `d1a1a17` は、差分の全てと 2.1・3 章・8 章を読んだ。他の章の全文は読んでいない。
- 指示 `bb-otbcvv` の「#89 P-18」が指す物は確かめていない。
- 6.10.7 の 10 項目は実証していない。6.10.8 の 14 項目は決めていない。
- T-26〜T-45 は条件を書いただけで、code も test も無い。
- mermaid の図の描画は確かめていない。
- PR #91 の題は「草案・第 1 版」のままである。

### 変更 file

- `docs/specs/oauth-authorization-flow.md`（第 4 版）
- `docs/handoff.md`（この節）

### 残作業・阻害要因

- Sam の再レビュー待ち。指摘があれば直す。承認の後、承認済みの SHA を固定する（S07）。
- 作業中も bantou-board の指示が続けて届いた。再開の時は、先に未読を読む。
- #50 は、Sam の指示があるまで実装しない。

### 再開の手順

1. agent-messenger の `check_messages` で未読を読み、受領を返す。
2. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-88 && git status -sb && git log --oneline -3` で head を確かめる。
3. `gh pr view 91 --repo agent-hand/superbash --json comments,reviews` と `gh issue view 88 --repo agent-hand/superbash` で、Sam の返事と #88 の本文の今の版を読む。#89 の図の新しい commit が指示にあれば、`git diff d1a1a17 <SHA> -- docs/specs/credential-sequence.md` で差分を読む。
4. 直す時は 6.10 だけを直す（6.1〜6.9 と 7.1〜7.4 は旧案）。6.10.6〜6.10.11・7.5・8 章・9 章・10 章の対応を合わせ、上の検査（列の数、ID の定義と参照、試験の ID）をし直してから commit・push し、固定の SHA を PR と bantou-board へ返す。

## 2026-12-31 #88 仕様書（草案・第 3 版）: 本人の指示・訂正と #89 の図 `c57601e` の反映（S06 の途中）（旧い状態。最新は上の節）

状態（当時。今は第 5 版）: bantou-board の指示 `bb-1qrx0a`・`bb-fzi71c`・`bb-sjngp8`・`bb-8g6fi5`・`bb-qrxgq0` を、仕様書 `docs/specs/oauth-authorization-flow.md` に反映し、第 3 版にした。承認はされていない（S06・E06 は未完了）。#50 の実装は始めていない。文書だけの変更である。Gitea・GitHub・npm の個別の定義と実装は足していない。

対象 branch は `docs/88-oauth-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-88`、PR は [#91](https://github.com/agent-hand/superbash/pull/91)。第 3 版の commit は、この節を含む commit である（SHA は PR #91 の head と、PR のコメントで確かめる）。

### 実施内容

- 根拠の節 2.6 を足した。G7〜G11（#88 の本文と指示の記載による本人の指示・訂正）、H1（本人の発言）、S4〜S9（Sam の指示・設計案）。S9 は #89 の図 `c57601eda14d82d72f98081b094df5249e3f3d63` で、Sam の設計案であり本人の合意では無い。
- 5.6 を足した。不変部分 N1〜N8 と、未決としていた事項 V1〜V6 の今の扱いの表。
- 6.10 を書いた（6.10.1〜6.10.8、P-HK-1〜P-HK-21）。共通側は command 側の code を load・import・require しない。宣言の `register.submit.command` が指す登録の葉を既存の Runner で起動し、stdin の 1 行の JSON（`begin`・`resume`）と stdout の 1 行の JSON でやり取りする。画面は `register_submit` で始め、`register_status` で状態を取る。callback 型と照会型、`state`、再開、期限を書いた。
- 既存案との差分を 6.10.6 に、未実証の事項を 6.10.7 に、決めていない事を 6.10.8 に分けた。6.1〜6.9 と 7.1〜7.4 は第 2 版の案として残し、6.10 と一致しない所は 6.10 を採ると注を付けた。
- 7.5（6.10 を採る時の責務と依存）、8 章の T-26〜T-39、9 章の Q8〜Q11、10 章の 6.10 の行を足した。

### 確認できた事実

- 仕様書の差分は、commit の前で 250 行の追加と 9 行の削除（`git diff --stat`）。`git diff --check` の出力は無い。
- 検査 script の結果: 表の列の数が合わない行は 0。P-HK の定義は 21 件で、定義の無い P-HK の参照は 0。6.10.x・7.5 への参照で見出しの無い物は 0。試験の行は T-01〜T-39 の 39 行で重複は 0。提案の ID で 8 章に対応の無い物は 0。「ID・提案」の定義の表の中の ID の重複は 0。
- 現行の code で、`run_scoped_stdin` は `packages/superbash/src/mcp/exec.rs` にあり、`server.rs` の 151 行目から呼ばれる（grep の結果）。

### 未確定・未検証

- 本人の会話の原文は見ていない。G7〜G11 は #88 の本文と指示の記載による。G11（2026-12-31 00:10）の節は、作成者が読んだ時の #88 の本文には無かった。
- 6.10 は S9 に依る提案で、6.10.7 の 7 項目（登録の葉の stdout の分離と非露出、実 Host、実の browser からの callback の到達、sandbox での通信、model からの葉の起動、合成のサービスでの通し、各 provider の実物）は実証していない。
- 6.10.8 の 10 項目は決めていない。
- T-26〜T-39 は条件を書いただけで、code も test も無い。T-01〜T-25 は第 2 版の案の試験で、今は条件にしない。
- mermaid の図の描画は確かめていない。7.4 の図は第 2 版の案のままである。
- PR #91 の題は「草案・第 1 版」のままである。

### 変更 file

- `docs/specs/oauth-authorization-flow.md`（第 3 版）
- `docs/handoff.md`（この節）

### 残作業・阻害要因

- Sam の再レビュー待ち。指摘があれば直す。承認の後、承認済みの SHA を固定する（S07）。
- 作業中も bantou-board の指示が続けて届いた。再開の時は、先に未読を読む。
- #50 は、Sam の指示があるまで実装しない。

### 再開の手順

1. agent-messenger の `check_messages` で未読を読み、受領を返す。
2. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-88 && git status -sb && git log --oneline -3` で head を確かめる。
3. `gh pr view 91 --repo agent-hand/superbash --json comments,reviews` と `gh issue view 88 --repo agent-hand/superbash` で、Sam の返事と #88 の本文の今の版を読む。#89 の図の新しい commit が指示にあれば、`git show <SHA>:docs/specs/credential-sequence.md` で全文を読む。
4. 直す時は、6.10 と、5.6 の表・6.10.6〜6.10.8・7.5・8 章・9 章・10 章の対応を合わせ、上の検査（列の数、ID の定義と参照、試験の ID）をし直してから commit・push し、固定の SHA を PR と bantou-board へ返す。

## 2026-12-30 #88 仕様書（草案・第 2 版）: PR #91 の Sam のレビューの反映（S06 の途中）（旧い状態。最新は上の節）

状態（当時。今は第 3 版）: Sam のレビュー（PR #91 の [issuecomment-8224497350](https://github.com/agent-hand/superbash/pull/91#issuecomment-8224497350)、bantou-board の指示 `bb-a5y9ne`）の 5 点を、仕様書 `docs/specs/oauth-authorization-flow.md` に反映し、第 2 版にした。承認はされていない（S06・E06 は未完了）。#50 の実装は始めていない。文書だけの変更である。

対象 branch は `docs/88-oauth-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-88`、PR は [#91](https://github.com/agent-hand/superbash/pull/91)。第 2 版の commit は、この節を含む commit である（SHA は PR #91 の head と、PR のコメントで確かめる）。

### 実施内容

- 根拠の節 2.5 を足した（G5: 起点は `register_command`、G6: `visibility: ["app"]` を要件にしない、S1〜S3: Sam の設計・指示）。
- 起点と順序（`register_command` → 共通 App → `authorize_start`・`authorize_result`）を 5.5・7.2・7.4 と図に書いた。引渡しの先を #89 の図の `CredentialManager.put(scopeId, credentialRef, targetKey, values)` にした（6.7）。
- header の無い接続を一律に `scope_unbound` で断る案を撤回し、session の単位にした。型に合わない header は `scope_invalid` で断る。
- `visibility: ["app"]` を契約・要件から外した（5.4、6.2、6.3、T-18）。
- `redirect_uri` を client の設定の明示の値にし、待ち受けの host・port からの推測を止めた。開始の前の検査 P-CL-5 と `reason` の `redirect_invalid` を足した。
- 600 秒・64 件・30 秒・64 KiB を要件から外した。記録の数の上限と `busy` を削った。試験は短い値を注入する。
- 試験を直した: T-01・T-03・T-04・T-07・T-08・T-15・T-18・T-22・T-23。T-15 は `busy` の試験から `redirect_invalid` の試験に替えた。T-03 に `provider_error` を足した。

### 確認できた事実

- 差分は `docs/specs/oauth-authorization-flow.md` とこの文書だけ（`git status --short`）。
- 試験の行は T-01〜T-25 の 25 行で、重複は無い。6.9 の `reason` は全て 8 章に出る。表の列の数が合わない行は無い（awk の検査）。
- 提案の項目で 8 章に直接の出現が無いと出た P-CB-2・P-CB-7・P-DEC-4 は、「P-CB-1・2」「P-CB-5・7」「P-DEC-2・4」の並記で対応がある。
- #89 の図 `docs/specs/credential-sequence.md` は commit `397b612344d9ab92693f4317960cc4ca6b25065a`（branch `origin/docs/89-credential-interface-spec`）で読んだ。

### 未確定・未検証

- レビューが挙げた図の commit `1cce9999094967d9d61832920d62aa514c2bc46f` は読んでいない（読んだのは `397b612` だけ）。
- 本人の会話の原文は見ていない。G5・G6 は Sam のレビューの記載による。
- #89 の図は Sam の設計で、#89 のレビューの対象である。`scopeId`・`credentialRef`・`targetKey`・`values` の具体形は #89 で確定する。
- mermaid の図の描画は確かめていない。
- 試験は条件を書いただけで、code も test も無い。

### 変更 file

- `docs/specs/oauth-authorization-flow.md`（第 2 版）
- `docs/handoff.md`（この節）

### 残作業・阻害要因

- Sam の再レビュー待ち。指摘があれば直す。承認の後、承認済みの SHA を固定する（S07）。
- #50 は、Sam の指示があるまで実装しない。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-88 && git status -sb && git log --oneline -3` で head を確かめる。
2. `gh pr view 91 --repo agent-hand/superbash --json comments,reviews` と agent-messenger の `check_messages` で、Sam の返事を読む。
3. 指摘があれば、仕様書の該当の節だけを直し、8 章の対応と 6.9 の `reason` を検査し直してから commit・push し、固定の SHA を PR と bantou-board へ返す。

## 2026-12-30 #88 仕様書（草案・第 1 版）の作成と PR #91 の提出（S01〜S05）

状態（当時。最新は上の「第 2 版」の節）: 仕様書の草案・第 1 版を書き、PR #91 を出した。Sam のレビュー待ちで、承認はされていない（S06・E06 は未完了）。#50 の実装は始めていない。文書だけの変更で、製品の完了では無い。

対象 branch は `docs/88-oauth-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-88`、PR は [#91](https://github.com/agent-hand/superbash/pull/91)（宛先 `develop`、本文に `Closes #88`）。指示の元は bantou-board の `bb-wffg1x`（Sam の指示の中継。#88 の S01 からの残作業）。担当は tmux `sb-88` の新しいセッション（旧担当とは別）。

### 実施内容

- S01: #88・#50・#80 の本文、#81 の仕様書、`docs/handoff-88-s01-readings.md`（旧担当の子 3 件の結果）を読み、該当のコードを読み直して、仕様書の 0〜4 章に書いた。
- S02〜S04: 仕様書の 5〜10 章を書いた（処理の単位と配置の比較、共通 I/F の具体形、責務と依存、試験 T-01〜T-25、未確定事項 Q1〜Q7、現行との差）。5 章以降は全て作成者の【提案】。
- S05: `docs/specs/oauth-authorization-flow.md` の 1 file を commit・push し、PR #91 を作った。#88 に証拠のコメントを出した。

### 確認できた事実

- 仕様書の commit は `9fe2ae65ba4fea61186f6788274a1ddba21d9935`、仕様書の blob は `2f33742262ba9ad2143599966938273245994546`、479 行。
- PR #91 の作成の直後の読み戻し: OPEN、宛先 `develop`、head `9fe2ae6`、`mergeable` は `UNKNOWN`（GitHub の算出の前）。差分の file は `docs/handoff-88-s01-readings.md`・`docs/handoff.md`・`docs/specs/oauth-authorization-flow.md` の 3 つ。前の 2 つは引継ぎの文書。
- この追記の commit で PR の head は 1 つ進む。変わる file は `docs/handoff.md` だけで、仕様書の blob は変わらない。
- push の前、Actions は `enabled: false`。PR の作成の後、branch の run は 0 件。
- 仕様書の中の検査: 試験の行は 25 で ID の重複は無い。提案の項目（P-…）は全て、8 章の試験の表か「表に出ない項目と理由」の表に出る。code fence の数は偶数。

### 未確定・未検証

- Sam のレビューと承認（S06）。承認済みの SHA は固定していない。
- #88 の本文のチェックは入れていない。
- 作成者は本人の会話の原文を見ていない（仕様書の 2.1 は #88 の本文の引用）。
- build と test は実行していない（文書だけ）。
- 実 Host が `ui/open-link` と URL の elicitation に対応するかは確かめていない。
- 仕様書の mermaid の図は、GitHub の上での表示を確かめていない。
- PR #91 の `mergeable` の確定値は読んでいない。
- 仕様書の未確定事項 Q1〜Q7（引渡し点の先、client の設定の置き場所、`redirect_uri` の外向きの base、refresh・取消、名前と値 など）。
- `docs/handoff-88-s01-readings.md` は旧担当が置いた原文のままで、直していない。仕様書の 3 章は、この担当がコードを読み直した結果である。

### 変更 file

- `docs/specs/oauth-authorization-flow.md`（新規）
- `docs/handoff.md`（この節と、下の節の見出しの注記）

### 残作業・阻害要因

- S06: Sam のレビューの指摘を直し、承認済みの仕様書の SHA を固定して #88 に記録する。Sam の応答待ち。
- #50 の実装は、承認の前に始めない。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-88`、`git fetch origin`、`git status -sb` で `origin/docs/88-oauth-spec` との差が無い事を確かめる。
2. `gh pr view 91 --repo agent-hand/superbash --comments` でレビューの指摘を読む。
3. 指摘は `docs/specs/oauth-authorization-flow.md` だけで直し、状態の行の版を上げる。push の前に `gh api repos/agent-hand/superbash/actions/permissions` で `enabled:false` を確かめる。
4. 承認の後、承認のコメントの URL・固定 commit SHA・blob SHA を #88 に記録し、この文書へ追記する。merge は Sam の指示を受けてから行う。

## 2026-12-30 #88 担当の切替（旧担当の中断と、新しいクリアセッションへの引継ぎ）（旧い状態。最新は上の節）

状態（最新）: #88 は着手の直後で、完了した S/E は無い。旧担当（#81 を担当したセッション）は #88 の作業をここで中断・終了した。新しい履歴なしのセッションを 1 本用意したが、作業は開始させていない。残作業の割当は Sam が Board 経由で行う。

対象 branch は `docs/88-oauth-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-88`、PR は未作成。指示の元は bantou-board の `bb-do1uv9`（#88 の着手）、`bb-k01036`（Development の紐付け）、`bb-yjixtc`（担当の切替）、`bb-iwv9rc`（クリアセッションの起動手順）。切替の理由は、本人の決まり「一つのセッションに複数のタスクを出さない。クリアセッションで切り出す」。

### 実施内容（旧担当）

- `develop` の `e4c2e3f` から branch `docs/88-oauth-spec` と worktree `repo/spec-88` を作った。
- `gh issue develop 88 --name docs/88-oauth-spec --base develop` で #88 の Development を紐付けた（2026-12-30T14:21Z）。
- #50 の本文（旧案）、#80 の本文、承認済みの #81 仕様書 `docs/specs/credential-register-tool.md` の 0〜3.1 章と 7〜11 章を読んだ。書いた文書は無い。
- S01 の読取照合を、読み取り専用の子 3 件へ委任した（manifest の宣言と生成 / MCP・HTTP・MCP App / command 実行境界と credential）。この追記の時点で結果は届いていない。
- tmux の session `sb-88` を新しく作り、cwd `/Users/koube/work/mcp-tools/superbash` で `jai-tui --mode auto --model claude-fable-5-2` を 1 本起動した（`--resume` なし。2026-12-30 23:24:27 JST）。

### 確認できた事実

- この追記の前の branch: local・remote とも `e4c2e3fa65dfc550c4ef555c32d44c9dbd687e13`、未 commit の差分なし、stash なし（2026-12-30T14:25Z の読み取り）。この追記の commit で head は 1 つ進む。変わる file は `docs/handoff.md` だけ。
- #88 の `linkedBranches` は `docs/88-oauth-spec`、#88 は OPEN（14:21Z の読み戻し）。
- Actions は `enabled:false`、`develop` の `.github/workflows` の file は 0、branch の run は 0 件（14:21Z）。
- 新しいセッション: tmux `sb-88`、tty `ttys004`、jai-tui の PID 9922（版 0.10.2）、agent-messenger の peer ID `a61xya2q`（client の PID 9971。親をたどると 9922 に届く）、cwd `/Users/koube/work/mcp-tools/superbash`。起動直後の画面は入力待ちの初期表示で、旧担当は何も入力していない（14:25Z）。
- 起動の前、tmux の server は動いておらず、`sb-88` と #88 用の名前の peer は無かった。
- #50 の本文は、責務・方式を「旧案」とし、処理の配置・I/F・token 交換などの責務の範囲は #88 で確定する、承認されていない記述を実装条件にしない、個別 provider #46 を完了条件にしない、と書いている。

### 未確定・未検証

- S01 は未完了。子 3 件の結果は、最初の追記（commit `1c3bed0`）の後に届いた。旧担当は内容を変えずに `docs/handoff-88-s01-readings.md` へ置いた（この節へ直接は入れていない。変更 file はこの文書と合わせて 2 つになった）。結果は未検証で、コードとの突き合わせも統合もしていない。新しい担当は、使う前に該当の行を読み直す事。
- 子の 1 件は、`docs/specs/credential-register-tool.md` の冒頭が「草案・第3版。承認済みでは無い」と書いている、と指摘した。旧担当はこの指摘を確かめていない。
- #50 の本文と #80 の内容を、コードと突き合わせていない。
- 新しいセッションの名前（`set_name`）は付けていない。peer の照合は Sam が行う。
- build・test は実施していない（文書だけ）。

### 変更 file

- `docs/handoff.md`（この追記だけ）

### 残作業・次の 1 タスク

- 次の 1 タスクは S01（#88 の本文の定義に従う。現行実装の読取照合）。新しい担当は #88 の本文と、この節を読んでから始める。
- 書式は、承認済みの #81 仕様書（区分【合意】【Issue 記録】【現行】【提案】、根拠の表、提案と試験の対応）に揃えると、Sam のレビューと合う。
- 旧担当は、#88 の仕様書の執筆・commit（この追記を除く）・PR の作成をしていない。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-88`、`git fetch origin`、`git status -sb` で `origin/docs/88-oauth-spec` との差が無い事を確かめる。
2. `gh issue view 88 --repo agent-hand/superbash` で本文（S/E の定義）を読む。`gh issue develop --list 88 --repo agent-hand/superbash` で紐付けを確かめる。
3. push の前に `gh api repos/agent-hand/superbash/actions/permissions` で `enabled:false` を確かめる。
4. Board 経由の Sam の割当を受けてから、S01 を始める。

## 2026-12-31 #84 統合時の記録

承認済み仕様書のblobを変更せず、develop上の #81・#82 の記録と #84 の履歴を両方保持して統合する。以下の #84 引継ぎの未merge表記は提出時点の記録。

## 2026-12-30 #84 tools_list 詳細仕様書（第 2 版を Sam が承認。PR #87 は未 merge、Issue は OPEN）

状態: 担当分（S01〜S05・E01〜E05）は完了。PR #87 の merge、Issue #84 の close、worktree・branch の後片付けは親の作業で未実施。対象 branch は `docs/84-tools-list-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-84`、PR は #87（`develop` 宛、OPEN）。

### 最新の状態（承認済み・親への統合引継ぎ。この項が最新で、下の項は承認前の記録）

- Sam が PR #87 の comment（https://github.com/agent-hand/superbash/pull/87#issuecomment-8223622477 、2026-12-30T14:14:13Z）で第 2 版を承認した。
- 承認済み仕様書: `docs/specs/tools-list.md`（第 2 版）。固定 commit は `46f4fbe67485e087fd8dc168f4809caee29391fe`、仕様書の blob は `daa5b708075e526cca9678f8a7548ca0e5ebe1d7`。
- `46f4fbe` より後の commit は `docs/handoff.md` だけを変えている。仕様書の blob が承認時と同じことは `git rev-parse <commit>:docs/specs/tools-list.md` で確かめられる。
- Issue #84 の本文で S05・E05 をチェックし、「S05/E05 承認記録」の節に上の commit・blob・承認 comment の URL を記録した（bantou-board の指示 bb-46g4tm。読み戻しで確認済み）。Issue は OPEN のまま。
- PR #87 の本文に `Closes #84` があるが、`develop` 宛のため `closingIssuesReferences` は空で、merge 時の自動 close は成立しない。
- コード・テスト・配備・GitHub Actions の変更は無い。build と試験は実行していない（文書だけの変更のため）。

### 親が行う残作業（未実施）

1. PR #87 を `develop` へ merge する。merge の前に、PR の先端の `docs/specs/tools-list.md` の blob が `daa5b708` のままであることを確かめる。
2. Issue #84 を明示的に close する（自動 close はされない）。
3. merge の後、worktree `repo/spec-84` とリモート branch `docs/84-tools-list-spec` を片付ける。
4. 仕様書の実質的な変更は Sam の再レビューの対象。承認済みの blob を変える時は、Issue #84 の承認記録も更新する。
5. #85（独立テストコード。#83 とは別の実装者）と #83（実装）は、この承認済み仕様書を基にする別作業で、未着手。

### 承認前の状態（第 2 版の提出時点の記録。下の「実施内容」以降は第 1 版の時点の記録）

- Sam が PR #87 の comment（2026-12-30T14:11:16Z、対象 `0d2a7b3`）で第 1 版をレビューし、Q0〜Q5 の全てに回答した。
- その回答を `docs/specs/tools-list.md` に反映し、第 2 版（205 行）を commit `46f4fbe` として push した。local と remote の一致を確認済み。
- 回答は仕様書 2.3 に「Sam の技術判断（J0〜J5）」として記録した。本人による新規の合意とは書いていない（Sam の指示どおり）。内容の正本は仕様書 2.3 と PR #87 の comment。
- 第 2 版に【未確定】の記述は残っていない（`grep 未確定` で、区分の説明と 8 章の第 1 版の記録の 2 行だけであることを確認）。8 章は第 1 版の問いの記録で、要件では無い。
- 変更ファイルは `docs/specs/tools-list.md` と `docs/handoff.md` だけ。コード・テスト・配備・GitHub Actions の変更は無い。
- 検証: 仕様書が引く行番号と `toolconfig.schema.json`・fixture の項目を worktree の実ファイルと突き合わせた。build と試験の実行はしていない（文書だけの変更のため）。
- 未実施: 第 2 版に対する Sam の承認。承認済み SHA は未固定。

### 承認前の残作業と再開の手順（第 2 版の提出時点の記録。4 までは実施済み）

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-84 && git fetch origin && git status -sb` で branch の状態を確かめる。
2. PR #87・Issue #84 のコメントと、agent-messenger の sam-http・bantou-board からの返信を読み、第 2 版への指摘または承認を確かめる。
3. 指摘があれば、指摘された項目だけを仕様書に反映して commit・push し、head SHA を Sam へ報告する。判断の無い事は決めない。
4. 承認が出たら、承認された SHA を Issue #84（S05・E05 のチェック）とこの文書に記録する。Issue の close は親の明示操作（`develop` 宛の PR は `Closes #84` で自動 close されない）。
5. #85（独立テストコード。#83 とは別の実装者）と #83（実装）は承認後に着手する別作業で、未着手。

### 実施内容

- `docs/specs/tools-list.md`（186 行）を追加した（commit `4bcf9a9`）。基点は `develop` の `c8b4ac5`。
- 記述を【合意】【Issue 記録】【現行】【未確定】に区分した。根拠は #54 の実装契約、#83 の対応関係、#83・#84・#54 の Issue の本文。
- 現行の実装（`packages/superbash/src/mcp/apps.rs`・`config.rs`・`server.rs`）と `toolconfig.schema.json` を読んで照合した。照合の一部は読み取りだけのサブエージェントに委任し、結果を自分で読み直した。
- 仕様 S-01〜S-09、#85 向けの確認項目 T-01〜T-10 を書いた。T-11〜T-14 は未確定事項の判断を待つ項目で、合否の条件にしていない。
- この引継ぎを同じ branch に追記した（#81 の仕様書 PR #86 と同じ置き方）。

### 確認できた事実

- 現行の `tools_list` は `register` を宣言した要素だけを返す（`apps.rs` の `entries()`・`collect()`）。#83 はこれを manifest の全コマンド一覧にする作業で、未着手。
- branch `docs/84-tools-list-spec` は Issue #84 の Development に紐付いている（`gh issue develop --list 84`）。
- PR #87 の本文に `Closes #84` を書いたが、`closingIssuesReferences` は空だった（`develop` 宛のため。#54 の時と同じ）。merge 時の自動 close は期待できず、Issue の close は親の明示操作になる。

### 変更ファイル

- `docs/specs/tools-list.md`（新規）
- `docs/handoff.md`（この節の追記）
- コード・テスト・配備・GitHub Actions の変更は無い。

### テスト・検証

- 実施: 仕様書が引く行番号と `toolconfig.schema.json` の項目を、worktree の実ファイルと突き合わせた。
- 未実施: build、試験の実行（文書だけの変更のため実行していない）。Sam のレビュー。

### 残作業・阻害要因

- Sam の判断待ち（仕様書 8 章。この文書では決めていない）:
  - Q0: 合意として引いた 2 件は Issue の本文の記録から引いた。本人の会話の原文との一致の確認
  - Q1: `register` を宣言しない command の `available`・`unavailable_reason` の返し方
  - Q2: `subcommands[]` の葉と群の扱い、`name` の形
  - Q3: 一覧の順序
  - Q4: 道具の説明文
  - Q5: command が 1 つも無い時の返却
- S05（指摘の解消、承認済み仕様書の SHA の固定）は未実施。
- #85（独立テストコード）と #83（実装）は、この仕様書の承認後に着手する別作業で、未着手。#85 は #83 とは別の実装者が担当する。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-84 && git fetch origin && git status -sb` で branch の状態を確かめる。
2. PR #87 と Issue #84 のコメント、agent-messenger の sam-http・bantou-board からの返信を読み、Q0〜Q5 の判断と指摘を集める。
3. 判断が出た項目だけを `docs/specs/tools-list.md` に反映する（【未確定】を【合意】へ移し、T-11〜T-14 の扱いを直す）。判断の無い項目は決めない。
4. commit・push し、PR #87 の head SHA を Sam へ報告する。承認が出たらその SHA を承認済み SHA として Issue #84 と この文書に記録する。

## 2026-12-30 #82 独立テスト T-01〜T-15 の追加と PR #92 の提出（#82 の最新の状態）

状態（最新）: テスト専用の PR #92 を `develop` 宛てに作成し、Sam のレビュー待ち。merge はしていない。T-08（MCP 経由・既定待ち）と T-12・T-13・T-15 は不合格のまま提出している。製品コードは変えていない。#47（実装）は未着手（この担当は着手しない）。

対象 branch は `test/82-credential-register`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/test-82`。基点は `c8b4ac5`、commit は `51a4920ec6144dc93246fa5de341a66c076d210a`（push 済み）。指示の元は sam-http（T-08 の進捗の照会と、「追加の長時間試験はせず、`51a4920` のテスト専用 PR をすぐ作成する」という指示）。

### 実施内容

- 仕様書 `docs/specs/credential-register-tool.md`（`5ba723d`）を基に、テストを 3 file 足した（下の「変更 file」）。既存のテストと製品コードは変えていない。
- `test/82-credential-register` を push した（基点 `c8b4ac5` に commit を 1 個足す fast-forward。force は使っていない）。
- PR #92 を作成した: https://github.com/agent-hand/superbash/pull/92 （base `develop`、head `51a4920`、3 file、+809/-0）。本文に、実行手順、項目ごとの結果、T-08 の不合格と根拠、commands 側の不合格の理由を書いた。
- sam-http へ、T-08 の実測結果、指示の受領、PR の URL を報告した（3 通）。
- T-08 の原因の確認用に作った使い捨ての `tests/zz_probe_keepalive.rs`（330 秒待ち）は、Sam の指示で実走を途中で取り消し、file を削除した。commit していない。結果は得ていない。

### 確認できた事実（基点 `c8b4ac5` の製品コードに対する実測）

- Rust 側 `cargo test --test register_submit`（既定）: 3 件合格・1 件 ignore。合格は `register_submit_contract_t01_to_t11`（T-01〜T-07・T-09〜T-11）、`submit_route_timeout_short_t08`（T-08 の補助）、`generated_package_keeps_register_fields_t14`（T-14）。
- T-08（MCP 経由・既定待ち、`register_submit_timeout_t08`、`#[ignore]`）: **不合格**。テスト側の上限 18 分を待っても結果が返らず、1081.20 秒で終了した。葉 `recv-slow` の起動は記録に 1 回残っている。
- T-08 の補助（`Runner::run_scoped_stdin` を直接呼ぶ、待ち 8 秒）: 合格。時間切れの結果を返す。
- commands 側 `node --test`（`npm ci` の後、全体）: 142 件中 137 件合格・4 件不合格・1 件 skip。不合格は新規の T-12・T-13・T-15（2 件）だけ。導出関数が未実装のため。
- commands 側 `node --test tests/credential-manifest.test.js`: 5 件中 1 件合格・4 件不合格。
- `register_submit` の入口は待ち時間を `resolve_timeout(None)`（既定 10 分）に固定している（`packages/superbash/src/mcp/server.rs:154`）。MCP から縮める手段は無い。
- 本体の session は `LocalSessionManager::default()`（`packages/superbash/src/mcp/http.rs:242`）。rmcp 3.11.0 の既定 `keep_alive` は 300 秒。
- 読み戻し（PR 作成の後）: PR #92 は `OPEN`、head は `51a4920`、レビューの判定は空、コメントは 0 件。`repo/test-82` は clean。確認用テストの残プロセスは無い。

### 未確定・未検証

- T-08 が MCP 経由でだけ結果を返さない原因は未確定。rmcp の session の無通信切断（既定 300 秒）は候補で、実行では確かめていない。テスト側の不備の可能性も排除していない。
- T-12・T-13・T-15 は、導出関数の実装の後の再実行をしていない。
- `test/82-credential-register` は `c8b4ac5` を基点にしていて、`develop` の先端（`f98faa2` より後）を取り込んでいない。PR #92 が競合なく merge できるかは確かめていない。
- Linux での実行、clippy、fmt は実施していない。

### 変更 file

- `packages/superbash/tests/register_submit.rs`（T-01〜T-11・T-14。branch `test/82-credential-register`）
- `packages/commands/tests/credential-manifest.test.js`（T-12・T-13・T-15。同上）
- `packages/commands/tests/helpers/credential-manifest.js`（導出関数を読む接点。同上）
- `docs/handoff.md`（この節と、下の節の見出しの注記。`develop` へ直接 commit した）
- git の管理外: `/Users/koube/work/mcp-tools/superbash/.scratch/t82-pr-body.md`（PR 本文の元）

### 残作業・阻害要因

- PR #92 の Sam のレビュー待ち。指摘が来たら同じ branch へ commit を足す。
- T-08 の MCP 経由の不合格の原因調査と修正は、Sam の指示で #47 の担当へ渡す。追加の長時間試験はしない。
- 導出関数（#47）が `packages/commands/src/lib/credential-manifest.ts` の `deriveCredentialManifest` 以外の名前・file で実装された時は、`tests/helpers/credential-manifest.js` の `MODULE` と `EXPORT` の 2 行だけを合わせる。

### 再開の手順

1. `check_messages` で sam-http の返信を確かめる。
2. `gh pr view 92 --repo agent-hand/superbash --json state,reviewDecision,headRefOid,mergeable,comments` で PR の状態を読む。
3. 修正が要る時は `cd /Users/koube/work/mcp-tools/superbash/repo/test-82`、`git status -sb` で clean と `origin` との差を確かめてから始める。
4. Rust 側は `cd packages/superbash && cargo test --test register_submit`。T-08 の既定待ちは `-- --ignored` で、1 回に約 10〜18 分かかる。Sam の指示が無い限り走らせない。
5. commands 側は `cd packages/commands && npm ci && node --test`。

## 2026-12-30 #81 PR #86 の `develop` への統合、#81 の close、専用 worktree と branch の撤収（#81 については最新。#82 の状態は上の節が最新で、この節の「#82 は未着手」は旧い記述）

状態（最新）: PR #86 を `develop` へ merge し、#81 を閉じ、専用の worktree と branch を撤収した。#81 の作業はこれで終わり。#82・#47 は未着手（この担当は着手しない）。文書だけの統合で、製品の完了では無い。

対象 branch は `develop`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/develop`。指示の元は bantou-board の `bb-ki8t99`（統合の指示）と `bb-oraiwk`（統合対象の補足。`5ba723d` からの差分が handoff だけなら `11a5e20` を統合対象にしてよい）。

### 実施内容

- merge の前の確認（読み取りだけ、2026-12-30T14:16:04Z）: Actions は `enabled: false`、`.github/workflows` の file は head と `develop` のどちらも 0、run は `5ba723d` と `11a5e20` のどちらも 0 件、PR #86 は `MERGEABLE` / `CLEAN`、差分は `docs/handoff.md` と `docs/specs/credential-register-tool.md` の 2 file、`5ba723d..11a5e20` の差分は `docs/handoff.md` だけ、仕様書の blob は `c59a88c80b71ccbf37b1b78b0a364d7cccbdd9c6`、#81 の紐付けは PR #86。
- PR #86 を merge commit 方式で merge した（`gh pr merge 86 --merge --match-head-commit 11a5e2016db35bcded0a062477cf0fd6bf9e236b`）。merge commit は `f98faa2493cd63c48382f7e290224c3408074a19`、時刻は 2026-12-30T14:16:46Z。`CONTRIBUTING.md` は merge 方式を定めていないので、承認済みの commit `5ba723d` を履歴に残す方式を選んだ。
- #81 は merge では自動で閉じなかった（宛先が `develop` で既定 branch が `main`）。手で閉じた（理由は completed、2026-12-30T14:17:17Z）。
- 撤収: worktree `repo/spec-81` を `git worktree remove` で外し、local の branch `docs/81-credential-register-spec` を `git branch -d` で消し、remote の同じ branch を `git push origin --delete` で消した。先端の `11a5e20` は `develop` に含まれるので、SHA から復元できる。
- local の `develop` を `f98faa2` へ fast-forward した。

### 確認できた事実（読み戻し、2026-12-30T14:17:23Z）

- PR #86 は `MERGED`、merge commit は `f98faa2`。
- `origin/develop` の先端は `f98faa2`。`5ba723d` と `11a5e20` はどちらも `develop` の祖先。
- `c8b4ac5..f98faa2` の差分は `docs/handoff.md` と `docs/specs/credential-register-tool.md` の 2 file だけ。
- `develop` の上の `docs/specs/credential-register-tool.md` の blob は `c59a88c80b71ccbf37b1b78b0a364d7cccbdd9c6`（承認済みと同じ）。
- #81 は `CLOSED`（`COMPLETED`）。
- `f98faa2` の Actions の run は 0 件。Actions は `enabled: false`。
- `git worktree list` は `repo/develop`・`repo/spec-84`・`repo/test-82` の 3 個。`repo/spec-81` は無い。`*81-credential*` の branch は local にも remote にも無い。

### 未確定・未検証

- 本体が生成した package に `register` が残る事は、コードを読んだだけで、実行では確かめていない（仕様書の T-14 で確かめる事項）。
- 仕様書の mermaid の図は、GitHub の上での表示を確かめていない。
- build・test は実施していない（文書だけの変更）。
- `git merge-tree --write-tree` による競合の試算は終了コード 128 で失敗した。原因は調べていない。競合が無い事は、`develop` の先端が merge-base と同じ `c8b4ac5` だった事と、GitHub の `MERGEABLE` / `CLEAN` で判断した。
- `repo/spec-84` と `repo/test-82` は別の作業の worktree で、この担当は触れていない。`repo/test-82` は `c8b4ac5` のままで、`f98faa2` を取り込んでいない。

### 変更 file

- `docs/handoff.md`（この節と、下の節の見出しの注記。`develop` へ直接 commit した）

### 残作業・阻害要因

- #81 の残作業は無い。
- #82（独立試験）は、承認済みの仕様書（commit `5ba723d`、blob `c59a88c`）を基に別の担当が行う。#47（実装）は #82 の後。
- 最終の PR で仕様書が承認内容から変わる場合は、Sam の再レビューが必須。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/develop`、`git fetch origin`、`git status -sb` で `origin/develop` との差が無い事を確かめる。
2. `git rev-parse origin/develop:docs/specs/credential-register-tool.md` が `c59a88c80b71ccbf37b1b78b0a364d7cccbdd9c6` を返す事を確かめる。
3. #82 に着手する担当は、`repo/test-82` で `develop` の先端を取り込んでから始める。

## 2026-12-30 #81 仕様書の承認と S06 の記録、親（`develop`）への統合の引継ぎ（旧い状態。最新は上の節。この節の「merge はしていない」は merge の前の記述）

状態（最新）: 仕様書の第 3 版を Sam が承認した。#81 の S01〜S06・E01〜E06 にチェックを入れ、承認済みの固定 SHA と blob を #81 に記録した。PR #86 は OPEN のままで、merge はしていない。#82・#47 は未着手（この担当は着手しない。#82 は別の担当が行う）。文書だけの承認で、製品の完了では無い。

対象 branch は `docs/81-credential-register-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-81`、PR は #86（宛先 `develop`）。指示の元は bantou-board の `bb-wtfnbk`（Sam の承認の中継）。承認は [PR #86 のコメント](https://github.com/agent-hand/superbash/pull/86#issuecomment-8223565094)（2026-12-30T14:12:07Z）。

### 承認済みの仕様書

- 固定 commit SHA: `5ba723d5da5bdbfef322f203e10170afabe7993d`
- 仕様書の blob SHA: `c59a88c80b71ccbf37b1b78b0a364d7cccbdd9c6`（`docs/specs/credential-register-tool.md`）
- 承認の範囲（承認コメントの記載）: J1（P-DEC-1〜7）と J2（現行の入口・結果・委譲の流用）を、#81・#82・#47 の範囲内の Sam の技術判断として承認。本人が新しく合意した事項という意味では無い。受入の対象は、共通宣言の一元化、既存 I/F の維持、独立試験 T-01〜T-15。個別の Gitea の移行、OAuth・file の実装、project 共有の実装、Host、公開は含まない。
- 最終の PR で仕様書が承認内容から変わる場合は、再レビューが必須。

### 実施内容

- #81 の本文: S01〜S06・E01〜E06 の 12 個にチェックを入れ、末尾に「承認済み仕様書（S06 / E06）」の節（固定 SHA・blob・承認コメントの URL）を足した。
- #81 へのコメント: 各 S/E の証拠の表、承認の範囲、制約の確認、未検証の項目を書いた（[issuecomment-8223604612](https://github.com/agent-hand/superbash/issues/81#issuecomment-8223604612)）。
- この追記を同じ branch へ commit した。そのため PR #86 の head は `5ba723d` の次の commit になる。この commit は `docs/handoff.md` だけを変え、仕様書は変えていない。

### 確認できた事実

- #81 の読み戻し（2026-12-30T14:13Z）: チェック済み 12、未チェック 0、本文に固定 SHA と blob がある、state は OPEN。
- 承認の時点の PR #86: head は `5ba723d`、OPEN、宛先 `develop`、差分は `docs/specs/credential-register-tool.md` と `docs/handoff.md` の 2 ファイル、`closingIssuesReferences` に #81。
- SHA `5ba723d` の Actions の run は 0 件。

### 未確定・未検証

- 本体が生成した package に `register` が残る事は、コードを読んだだけで、実行では確かめていない（仕様書の T-14 で確かめる事項）。
- 仕様書の mermaid の図は、GitHub の上での表示を確かめていない。
- build・test は実施していない（文書だけの変更）。
- PR #86 の merge の可否（`mergeable`）は、承認の直後の読み取りでは `UNKNOWN` だった。

### 変更 file

- `docs/handoff.md`（この追記と、下の節の見出しの注記）

### 残作業・阻害要因（親への統合）

- PR #86 を `develop` へ統合する作業は、この担当は行っていない。統合する人への注意は次のとおり。
  - 統合の前後で、`docs/specs/credential-register-tool.md` の blob が `c59a88c80b71ccbf37b1b78b0a364d7cccbdd9c6` のままである事を確かめる。変わる場合は Sam の再レビューが要る。
  - `docs/handoff.md` は `develop` の側の追記と衝突し得る。衝突した時は、両方の節を残す。
  - 宛先は `develop` で、repo の既定 branch は `main`。PR の merge だけでは #81 が自動で閉じない場合がある。その時は #81 を手で閉じる。
  - GitHub Actions は使わない。
- #82（独立試験）は、固定 SHA `5ba723d` から別の担当が着手する。#47（実装）は #82 の後。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-81`、`git fetch origin`、`git status -sb` で `origin/docs/81-credential-register-spec` との差が無い事を確かめる。
2. `git rev-parse origin/docs/81-credential-register-spec:docs/specs/credential-register-tool.md` が `c59a88c80b71ccbf37b1b78b0a364d7cccbdd9c6` を返す事を確かめる。
3. `gh pr view 86 --repo agent-hand/superbash --json state,headRefOid,mergeable,closingIssuesReferences` で PR の状態を読み、Sam の指示に従って統合する。
4. 統合の後、`develop` の上で 2 の blob を確かめ、#81 の state を読む。

## 2026-12-30 #81 仕様書の第 3 版（PR #86 の再レビューの残り 1 点への修正）（旧い状態。最新は上の節）

状態（再提出の時点。今は上の節のとおり承認された）: 再レビューの残り 1 点（6.1 の宣言の一元化）を直し、同じ branch へ commit を足して再提出した。Sam のレビュー待ち。仕様は承認されていない。S06（承認済み SHA の固定）は未実施。#82・#47 は未着手（禁止されている）。

対象 branch は `docs/81-credential-register-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-81`、PR は #86（宛先 `develop`）。指示の元は bantou-board 経由の Sam の再レビューで、内容は [PR #86 のコメント](https://github.com/agent-hand/superbash/pull/86#issuecomment-8223395038)。修正の前の head は `d6aca39`。

### 実施内容

- `docs/specs/credential-register-tool.md` を第 3 版にした（377 行 → 407 行）。直したのは 6.1、6.5 の表の 1 行、7 章の T-12〜T-15、8 章の前書きの 1 文、9 章、11 章の 2 行、冒頭の状態の行、2 章の 1 文、5 章の注意の 1 行。他の章は変えていない。仕様書とこの追記は同じ commit（`d6aca39` の次）に入れた。force push はしていない。
- 6.1: 第 2 版の案（`CredentialManifest` を別に書き、test で toolconfig と照合する）を取り下げた。手書きの定義が 2 つ残るためである。替わりの案は、欄を手で書く場所を toolconfig の `register.screen.fields`（A）だけにし、`CredentialManifest` の欄（B）を commands の共通の関数が実行時に A から導出する物（P-DEC-1〜7）。A（宣言）と B（`CredentialProvider`。実行時の契約）の責務の区別を表で書いた。
- 7 章: T-12 を導出の試験に替え、T-13（A だけの変更で検査が変わる）・T-14（本体が生成した package に `register` が残り、`dist` から届く）・T-15（`register` の無い command と、toolconfig の無い場所は誤り）を足した。
- 9 章: Sam に求める判断を J1（6.1）と J2（6.2〜6.4）の 2 件にした。第 2 版の J3・J4 と、#47 の旧い条件とのズレは、再レビューの記載に従い、判断を求めない事項へ移した。

### 確認できた事実（基点 `c8b4ac5` のコードを読んだ結果）

- commands の `src/lib/manifest.ts` の `loadManifest`・`toolCommands` は、source からも build 済みの `dist` からも上へたどって `.manifest/toolconfig.json` を読む。今の利用元は `help.ts`。file の path を引数で受け取れる。
- commands の `package.json` の `files` は `.manifest/` と `tools/`。
- 本体は、新記法では `prepare.rs` が `ToolConfig` を serialize した値を `generate.rs` が生成物の `.manifest/toolconfig.json` へ書く。旧の経路は file を写す。`Command.register` は `Serialize` を持ち、`skip_serializing_if = "Option::is_none"` である。
- B の欄は source の literal（Gitea は `src/gitea/lib/credential.ts` の `giteaProvider` の中。欄は `token` だけ）。
- commands の test は `node --test`。`tests/*.test.js` は `src/lib/*.ts` を直接 `require` している。
- 読み戻し（script）: 407 行、表の列数の不揃いは 0、code fence は閉じている、P-DEC-1〜7 と T-01〜T-15 の参照がある。

### 未確定・未検証

- 6 章の提案（P-DEC・P-IF・P-RES・P-DLG）は未承認。6.1 の導出案は Sam のレビュー上の技術案を受けた物で、本人の合意では無い。
- 生成した package に `register` が残る事は、コードを読んだだけで、実行では確かめていない。仕様書では T-14 で確かめる事項にしてある。
- 導出の関数は書いていない（実装は #47）。関数の名前と置く file は仕様書で固定していない。
- Gitea の provider を導出へ移すと、B の宣言は `url` と `token` になる。この移行は個別 command の対応で、行っていない。
- 2.1 の R 番号は、PR コメントにある Sam の再照合の結果の引用で、作成者は会話の原文を見ていない。
- 3.2 の mermaid の図は、GitHub の上での表示を確かめていない。
- build・test は実施していない（文書だけの変更）。

### 変更 file

- `docs/specs/credential-register-tool.md`（上の箇所）
- `docs/handoff.md`（この追記と、下の節の見出しの注記）

### 残作業・阻害要因

- Sam のレビューと、J1・J2 の判断。これが無いと S06 へ進めない。
- S06 は承認の後だけ行う。PR #86 の merge は行っていない。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-81`、`git fetch origin`、`git status -sb` で `origin/docs/81-credential-register-spec` との差が無い事を確かめる。
2. `gh pr view 86 --repo agent-hand/superbash --json state,headRefOid,closingIssuesReferences,reviews,comments` で、レビューの状態を読む。
3. 指摘を受けたら、指摘の範囲だけを直して同じ branch へ commit を足す（force はしない）。
4. 承認を受けたら、その時の head SHA を S06 として #81 と Sam へ報告する。#47 のタスクと 7 章の T 番号の対応は、承認の後に Sam が Issue の側で整える。

## 2026-12-30 #81 仕様書の第 2 版（PR #86 のレビュー差戻しへの修正）（旧い状態。最新は上の節）

状態（再提出の時点。今は上の節のとおり第 3 版を再提出した）: 差戻しの必須 4 点を受けて仕様書を書き直し、同じ branch へ commit を足して再提出した。Sam の再レビュー待ち。仕様は承認されていない。S06（承認済み SHA の固定）は未実施。#82・#47 は未着手（禁止されている）。

対象 branch は `docs/81-credential-register-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-81`、PR は #86（宛先 `develop`）。指示の元は bantou-board の `bb-g0y7j8`（Sam の差戻しの中継）。差戻しの内容は [PR #86 のコメント](https://github.com/agent-hand/superbash/pull/86#issuecomment-8223141170)。

### 実施内容

- `docs/specs/credential-register-tool.md` を第 2 版として全体を書き直した（444 行 → 377 行、0〜11 章）。仕様書とこの追記は同じ commit（`8851ea2` の次）に入れた。force push はしていない。
- 必須 1: 【合意】を、Sam が会話の原文を再照合した物（R1・R6・R7a・R7b・R8・R9）だけにした。Issue の本文や引継ぎだけにある記載（旧版の R2〜R5・R10、R7 の header の名前と型）は【Issue 記録】（I 番号。未確定）へ移した。
- 必須 2: `tools_list` と画面の提供を 10 章の参照事項にし、#81・#82 の終了条件から外した。
- 必須 3: 宣言の二重管理を 3.1・3.2 に図と型で書いた。一元化の候補を 1 つだけ【提案】（未承認）として 6.1 に出した（正本を toolconfig の `register` にし、`CredentialManifest` を test で照合する）。入口・結果・委譲は現行を流用する案（6.2〜6.4）で、道具・認可方式・引数の制約は足していない。
- 必須 4: 【合意】だけの仕様項目（S-01〜S-06。5 章）と、提案を承認した場合のテスト条件（T-01〜T-12。7 章）を別の表に分け、入口・入力・期待結果・異常条件を付けた。
- 旧版の未確定 13 件（U1〜U13）は、Sam に求める判断 4 件（J1〜J4。9 章）と、仕様にしない物（8 章）に整理した。旧版の番号との対応は 11 章。

### 確認できた事実（基点 `c8b4ac5` のコードを読んだ結果）

- `packages/commands/.manifest/toolconfig.json` は git で管理された手書きの file で、README は manifest を正本としている。`CredentialManifest`（TS の source）はここから作られておらず、両者を照合する仕組みは無い。
- Gitea の例: toolconfig の欄は `url` と `token`、`CredentialManifest` の欄は `token` だけ。
- 本体は葉の stdout・stderr を取り込むが、`register_submit` の結果には `ok`・`exit_code`・`timed_out` しか使わない。
- `CredentialProvider` を持つ command は Gitea だけ。
- 読み戻し（script）: 377 行、表の列数の不揃いは無い、【未確定】の残りは 0。

### 未確定・未検証

- 6 章の提案（P-DEC・P-IF・P-RES・P-DLG）は未承認。7 章の条件は、承認された提案に対応する行だけが有効になる。
- 2.1 の R 番号は、PR コメントにある Sam の再照合の結果の引用で、作成者は会話の原文を見ていない。
- 5 章の S-02 の異常条件と、S-05・S-06 を合わせた読みは、作成者の読み取り（J4 で確認を求めている）。
- 3.2 の mermaid の図は、GitHub の上での表示を確かめていない。
- build・test は実施していない（文書だけの変更）。

### 変更 file

- `docs/specs/credential-register-tool.md`（全体を書き直した）
- `docs/handoff.md`（この追記と、下の旧い節の見出しの注記）

### 残作業・阻害要因

- Sam の再レビューと、J1〜J4 の判断。これが無いと S06 へ進めない。
- S06 は承認の後だけ行う。PR #86 の merge は行っていない。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-81`、`git fetch origin`、`git status -sb` で `origin/docs/81-credential-register-spec` との差が無い事を確かめる。
2. `gh pr view 86 --repo agent-hand/superbash --json state,headRefOid,closingIssuesReferences,reviews,comments` で、再レビューの状態を読む。
3. 指摘を受けたら、指摘の範囲だけを直して同じ branch へ commit を足す（force はしない）。J1・J2 が承認されたら、7 章の T 番号と #47 のタスクの対応を付け直す（旧版の 8.5 は削ってある）。
4. 承認を受けたら、その時の head SHA を S06 として #81 と Sam へ報告する。

## 2026-12-30 #81 credential 登録 MCP ツールの詳細仕様書（草案）の作成と PR #86 の提出（旧い状態。最新は上の節）

状態（提出の時点。今は上の節のとおり差戻しを受けて第 2 版を再提出した）: S01〜S05 は提出済みで、Sam のレビュー待ち。S06（承認済み SHA の固定）は未実施。仕様は承認されていない。

対象 branch は `docs/81-credential-register-spec`（基点は `develop` の `c8b4ac5`）、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-81`。PR は #86（宛先 `develop`、OPEN）。指示の元は bantou-board の `bb-w0ww2k` と sam-http の補足。

### 実施内容

- #81・#47・#80・#82・#43・#54・#50・#48 の本文と、基点のコード（`packages/commands/src/lib/credentials.ts`、`packages/superbash/src/mcp/apps.rs`・`server.rs`・`exec.rs`、`toolconfig.schema.json`、gitea の登録 command）を読んだ。
- `docs/specs/credential-register-tool.md` を新規に書いた（444 行、0〜9 章）。記述を【合意】【現行】【未確定】に区分した。
- commit `79915b8`（仕様書 1 ファイルだけ）を push し、PR #86 を作った。
- PR #86 と #81 の Development の紐付けを、GraphQL の `addCloseIssueReferences`（入力は `issueId` と `pullRequestIds`）で作った。
- この追記を同じ branch へ commit した。そのため PR #86 の head は `79915b8` の次の commit になる。仕様書の内容は `79915b8` から変えていない。

### 確認できた事実

- PR 本文の `Closes #81` だけでは紐付かなかった（作成直後の `closingIssuesReferences` は空）。repo の既定 branch は `main`、PR の宛先は `develop`。
- mutation の後の読み戻し（2026-12-30T13:52Z 頃）: #81 の `closedByPullRequestsReferences` に #86、PR #86 の `closingIssuesReferences` に #81、#81 の timeline に `ConnectedEvent`（13:52:35Z）がある。#81 は OPEN。
- GitHub Actions: repo 設定は `enabled: false`、`.github/workflows` は無い。SHA `79915b8` の run は 0 件（`actions/runs?head_sha=` の `total_count`）。
- ADR の文書は repo に無い。
- 仕様書の中の参照番号（R1〜R10・D1〜D8・U1〜U13・F1〜F7・N1〜N6・A1〜A6）は、どれも定義の範囲内（script で数えた）。

### 未確定・未検証

- 未確定事項 U1〜U13 は、仕様書では決めていない。Sam の判断が要る。影響の大きい順は仕様書の 9.3。
- 仕様書の R1・R8・R9 は Sam の照合結果の引用で、作成者は会話の原文を見ていない。
- R7（project header の採用）は `docs/handoff-credentials.md` の記録だけを確認した。
- 仕様書の内容のレビューは受けていない（#81 は、作成者だけでレビューを完結させないと定めている）。
- build・test は実施していない（文書だけの変更）。

### 変更 file

- `docs/specs/credential-register-tool.md`（新規。`79915b8`）
- `docs/handoff.md`（この追記）

### 残作業・阻害要因

- Sam の仕様レビューと、U1〜U13 の判断。これが無いと S06 へ進めない。
- S06: 承認された後に、承認済みの SHA を固定して #81 へ記録する。承認の前には行わない。
- PR #86 の merge は行っていない。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-81`、`git fetch origin`、`git status -sb` で `origin/docs/81-credential-register-spec` との差が無い事を確かめる。
2. `gh pr view 86 --repo agent-hand/superbash --json state,headRefOid,closingIssuesReferences,reviews,comments` で、レビューと紐付けの状態を読む。
3. Sam の指摘・判断を受けたら、仕様書の該当する章と 5 章の U の表を直し、同じ branch へ commit を足す（force はしない）。
4. 承認を受けたら、その時の head SHA を S06 として #81 と Sam へ報告する。

## 2026-12-30 作業フォルダとリモート branch の整理、branch 運用の規約化

状態: 完了。対象 branch は `develop`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/develop`（通常の clone。追加の worktree は無い）。

### 実施内容

- 作業フォルダ `/Users/koube/work/mcp-tools/superbash` の配下を `repo/develop/`（`agent-hand/superbash` の `develop` の clone）だけにした。Claude Code が管理する `.claude/` は残した。
- `agent-hand/superbash` のリモート branch を 26 本削除した。
  - `develop` の祖先に入っていた 13 本: `feat/71-version-release`・`feat/host-cidr`・`feat/toolset-config-next`・`feat/toolset-fetch-next`・`feat/toolset-manifest-next`・`feature/74-no-actions`・`feature/sb-exec-cli`・`feature/sb-exec-connection`・`feature/sb-exec-design-docs`・`feature/sb-exec-prepare`・`feature/sb-exec-prepare-accept`・`feature/sb-exec-runner`・`feature/sb-exec-spec-docs`
  - PR がマージ済みで、PR の head SHA とリモートの先端が一致していた 13 本: `docs/76-verification-publish`（#77）・`docs/superbash-concept`（#37）・`feature/sb-credentials`（#78）・`r0-read-background`（#19）・`s4-move`・`s5-http`・`s6-doc`・`s7-convention`・`s8-nest`・`s9-box`・`s10-sandbox`・`s11-relpath`・`s11-sbfix`（#1〜#9）
- `CONTRIBUTING.md` を追加した（`1f905ed`）。`develop` を開発中の変更を含む最新の branch、`main` を安定版の最新の branch とし、リリース時は version tag と同じ version の `release/v<version>` を切る運用を定めた。
- `main` を `develop` へ merge した（`a14b014`）。merge 前は `main` が `develop` より 47 commit 先行していた（PR #78 の 0.7.0 版上げを含む）。
- `main` を `develop` と同じ `a14b014` まで fast-forward した。PR は経由せず直接 push した。`main` の内容の差分は `CONTRIBUTING.md` の追加だけ。

### 削除したローカルの物（復元できない）

- 旧 clone: `superbash-core`・`ts-b-fetch`（`agent-hand/superbash`）、`superbash-bantou`（別 repo `agent-hand/superbash-bantou` の clone）
- `.scratch`（worktree 25 個とメモ類）・`.jai-command-runs`・`r20-deploy`・`r4-deploy`・`r5-bantou`・`r6-jaitui`・`r7-binone`・`HANDOFF-2026-12-06.md`
- リモートに無かった commit: branch `ts-a/wire-trial`（`ade443c`）・`r20-ci-probe-intel`（`5223b6c`）・`r2-sweep-test`（`bb2b1dc`）、worktree `sb53/mergecheck`・`mergecheck-b`・`mergecheck-c`・`ts-a/wt-cidr-merge`・`r21/review-int` の HEAD
- 未 commit の変更: `sb53/mergecheck`（4 file）・`sb53/mergecheck-b`（5 file）・`r21/review-int`（1 file）・`r20/wt-r10` の未追跡の `STATE.md`

### 確認できた事実

- リモートの branch は `develop`・`main`・`docs/070-release-handoff`（`ec819dc`）・`docs/handoff-070-pack`（`a0763df`）の 4 本（`git ls-remote --heads origin`）。
- `docs/070-release-handoff` と `docs/handoff-070-pack` は `main` にも `develop` にも未マージで、マージ済みの PR も無い。そのため削除していない。
- この文書の commit の前は、`main` と `develop` が同じ commit `a14b014` だった。
- `agent-hand/superbash-bantou` のリモート branch は触っていない。

### 変更 file

- `CONTRIBUTING.md`（新規）
- `docs/handoff.md`（新規。この文書）

### 検証

- 実施: `git ls-remote` でのリモート branch の確認、`git diff --stat origin/main develop` での差分確認、`ls -A` での配下の確認。
- 未実施: build・test（`cargo test` 等）。`main` を `develop` へ merge した後の検証は走らせていない。merge で入った内容の差分は `CONTRIBUTING.md` だけで、code は `main` と同一。

### 残作業

- `docs/070-release-handoff` と `docs/handoff-070-pack` の扱い（マージするか、削除するか）は未決定。
- `CONTRIBUTING.md` の規約のうち、branch 名 `release/v<version>`、切る元を `develop` とする点、リリース後に `develop` へ merge で戻す点は、作成時に補った内容。運用に合わなければ直す。
- この文書の commit は `develop` だけに入る。`main` へは次のリリースで入る。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/develop`
2. `git fetch --prune origin` の後、`git status -sb` で `develop...origin/develop` を確認する。
3. 残作業の 2 本は `git log origin/develop..origin/docs/handoff-070-pack` 等で内容を読んでから扱いを決める。
