# #89 資格情報 I/F 仕様書 引継ぎ

- 対象: Issue [#89](https://github.com/agent-hand/superbash/issues/89)「共通資格情報管理と個別コマンドの受渡し I/F」の詳細仕様書
- repository: `agent-hand/superbash`
- branch: `docs/89-credential-interface-spec`
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/spec-89`
- 成果物: `docs/specs/credential-interface.md`
- 図（Sam が作成。この作業では変更しない）: `docs/specs/credential-sequence.md`

新しい状態を上に足す。古い節は経緯として残す。

## 2026-12-31 PR #94 の整理（bb-f2fzqq。最新）

### 実施内容

- Board の指示 `bb-f2fzqq`（送り主 sam-http）を開封し、受領を返信した。指示は、develop との衝突だけを解消する事、PR 本文を第 12 版の承認済み・`Closes #89` へ直す事、Development の紐付けを確かめる事、最終の head・diff・mergeable を報告する事である。製品の変更・仕様の修正・merge はしない。
- 衝突を読取りだけで調べた。衝突は無かったので、develop の取込み（merge・rebase）はしていない。
- PR #94 の本文を書き換えた（先頭は `Closes #89`。第 12 版、固定 SHA `41a857d8b74583b1d1c8021ad7c963fcd636695f`、Sam の技術レビューの承認である事、未実施の検証）。
- PR #94 の title を「草案・第7版」から「第 12 版」へ直した。
- 仕様本文と図は変えていない。この節を足す commit は引継ぎ文書だけを変える。

### 確認できた事実

- 書換えの前の時点で、PR #94 は `mergeable: MERGEABLE`、`mergeStateStatus: CLEAN` だった（head `d2cf6d9e2f8d31eb572ff15fd7567123cbaedc7c`、base `develop` = `fcd3e4b3dbff30f0f503f4e1c8adb74036e814fb`、merge-base `e4c2e3f`）。指示にあった衝突は、この時点では再現しなかった。
- branch の側の変更は新規の 3 ファイルだけで、develop の側の変更ファイルと重なる物は 0 件である。`git merge-tree` の 3 者 merge の試算でも、衝突の印は 0 件である。
- 書換えの後、REST の `mergeable` は true、`mergeable_state` は clean である。差分は 3 ファイル、追加 1371 行、削除 0 行である。
- `HEAD` と `41a857d` で、仕様本文の blob（`79f52d39b5e8405010fe513aaf716dcea357d2ce`）と図の blob（`d4680ec27dbff285e4362326c2c71caf7f748f25`）は一致する。
- Development の紐付けは付いていない。本文に `Closes #89` を書いた後も、PR の `closingIssuesReferences` は空で、issue #89 の `closedByPullRequestsReferences` も空、#94 からの参照は `willCloseTarget: false` である。PR の base は `develop`、repository の既定 branch は `main` である。
- 紐付けが付かない理由は確かめていない。closing keyword は既定 branch 向けの PR でだけ働く、というのが作成者の理解だが、GitHub の文書はこの作業では読んでいない。

### 変更ファイル

- `docs/handoff-89-credential-interface.md`（この文書）
- repository の外: PR #94 の本文と title。元の本文と title は `/tmp/pr94-body-old.md`・`/tmp/pr94-title-old.txt` に置いた（作業機の一時ファイルで、残る保証は無い）。

### 検証

- 実施: `gh pr view`・REST・GraphQL の読取り、`git merge-tree`、blob の照合、本文の読み戻し（送った本文との差は末尾の空行 1 行だけ）。
- 未実施: build・test、試験条件の実行、実際の merge、GitHub の画面での表示の確認。

### 残作業・阻害要因

- Development の紐付け。#94 を `develop` へ merge しても、#89 は自動では閉じない見込みである（上の事実による）。画面の Development 欄からの手動の紐付け、または merge の後に #89 を手で閉じる事が要る。どちらにするかは Sam・Board の判断を待つ。作成者は issue を閉じていない。
- merge は指示の範囲の外で、していない。
- develop が進むと mergeable は変わり得る。

### 再開の手順

1. `mcp__agent-messenger__check_messages` で Board・Sam の返信を読む。
2. `gh pr view 94 --repo agent-hand/superbash --json headRefOid,mergeable,mergeStateStatus,closingIssuesReferences` で現状を確かめる。
3. 仕様本文は、新しい指示が来るまで直さない。

## 2026-12-31 第 12 版（古い状態。経緯）

### 実施内容

- Board の指示 `bb-dhnj0g`（送り主 sam-http）を開封し、受領を返信した。内容: PR #94 の `4ab2acd` の本文のレビューが済み、契約は承認する（Sam の技術レビューの承認で、本人の ADR 合意とは別）。残る文面の衝突と試験条件の矛盾だけを 1 度で直し、固定 SHA を報告する。新しい調査・仕様の追加はしない。これ以上の文書の反復はしない。
- 仕様本文を第 12 版へ直した。冒頭に、5〜8 章と 9・10 章の【確定】が衝突する時は後者を優先する事と、承認の種類を書いた。5.1・8.2 の登録入口の名前を `register_tool` にし、7 章の改名の行を消した。8.2 の `probe-nofield` の `credentialRef` を専用の `probe-nf` にし、同じ ref を使う葉 `probe-use-nofield` を足して、T-57 をその葉に直した。T-49（既存の command の一覧とフィルタは変えない。app 専用の `register_status`・`register_cancel` は model に公開する道具にしない）、T-52（`action` が新しい URL に変わる時の切替。実 Host は未実証）、5.10（固定の error の名前の採用、`register_cancel` の結果の形）、8.4、U-6、P-12、P-20、P-21、P-23、P-31 を直した。5.2・5.6 の旧い案には、【確定】を優先する事を書いた。
- 試験条件は 59 件のままである。図（`b4774e9`、blob `d4680ec27dbff285e4362326c2c71caf7f748f25`）は変更していない。#88 の仕様書、製品・Host の実装、追加の issue は無い。

### 確認できた事実

- 編集の前、branch の先頭は `20dcab43ca9c5ea3f02423ec81a352fe08da7db5` で、remote と差が無かった（`git fetch`、`git ls-remote`、PR #94 の head）。
- 合成の `credentialRef` の名前 `probe-nf` は、指示に無く、作成者が選んだ。

### 変更ファイル

- `docs/specs/credential-interface.md`
- `docs/handoff-89-credential-interface.md`（この文書）

### 検証

- 実施（仕様本文の機械検査）: 試験条件の行の数、試験条件と P の表の列の数、コードブロックの開閉、`git diff --check`、直した語の grep。
- 未実施: build・test、試験条件 T-01〜T-59 の実行、実 Host・実 WebView での確認、既存の Runner の上限の実値の調査（実装と独立試験の初回のタスク）、5.10 の error の名前と既存の code の衝突の照合、図の全文の通読、Markdown の表示の確認。

### 残作業・阻害要因

- この節は commit の前に書いた。commit・push と、Board への固定 SHA の報告（`bb-dhnj0g` への返信）は、この節を書いた後に行う。済んだかは、`git ls-remote origin refs/heads/docs/89-credential-interface-spec` と `git log -1 --format=%H -- docs/specs/credential-interface.md` の一致、および Board への確認で確かめる。
- 【追記。第 12 版の push の後の状態】第 12 版は commit `41a857d8b74583b1d1c8021ad7c963fcd636695f` として push した（通常の push。基点は `20dcab4`。`git ls-remote` と PR #94 の head で一致を確かめた）。固定 SHA `41a857d` を、`bb-dhnj0g` への返信として Board へ報告した（送信済み）。報告の後も branch の先頭は `41a857d` だった。この追記の commit は引継ぎ文書だけを変えるので、branch の先頭はこの追記の commit へ進むが、仕様本文の固定 SHA は `41a857d` のままである（`git log -1 --format=%H -- docs/specs/credential-interface.md` で確かめる。上の行の「`git ls-remote` との一致」は、この追記の commit の後は成り立たない）。報告への Board・Sam の返信は、この追記の時点では届いていない。
- 契約の承認は Sam の技術レビューの承認である。本人の ADR 合意は別で、この作業では得ていない。
- 指示は「これ以上の文書の反復なし」である。新しい指示が無い限り、仕様本文を直さない。

### 再開の手順

1. `git fetch origin` を行い、branch の先頭と local の HEAD が一致するかを確かめる。進んでいる時は `git merge --ff-only` だけを使う。
2. `check_messages` で Board・Sam の返信を読む。
3. 新しい指示がある時は、その範囲だけを直し、固定 SHA を報告する。

## 2026-12-31 第 11 版（古い状態。経緯）

### 実施内容

- Board の指示 `bb-gi7e7h`（送り主 sam-http。第 10 版 `da5bf33` の最終レビューでの Sam の技術判断の固定）を開封し、受領を返信した。
- 仕様本文を第 11 版へ更新した。10 章の P の 23 項目と 9 章の U の 10 項目に【確定】を書き足し、確定と合わない作成者の案（P-2・P-8・P-11・P-21）に【取下げた案】を付けた。本文は、5.1（改名しない）、5.2（取消の入口）、5.4（`url` の検査、`credentials` の型）、5.7（stdio）、5.10（確定した範囲、`register_cancel`）、8.2（`probe-nofield`）、8.3（T-56〜T-59）、8.4 を直した。
- 図（`b4774e9`、blob `d4680ec27dbff285e4362326c2c71caf7f748f25`）は変更していない。製品の実装、追加の issue は無い。#88 の仕様書は変更していない。

### 確認できた事実

- 編集の基点は `96867f48c843940a52b97cafbb7d8fe94f2f7ee3` で、編集の前に remote と差が無い事を確かめた（`git rev-list --left-right --count`）。
- 確定の出所は Board の指示の本文だけである。図は変わっていないので、確定のうち図に無い物（`targetBinding`、`register_cancel`、`status` の集合など）は仕様本文の 10 章が出所になる。Sam の発言の原文は見ていない。

### 変更ファイル

- `docs/specs/credential-interface.md`
- `docs/handoff-89-credential-interface.md`（この文書）

### 検証

- 実施（仕様本文の機械検査）: 試験条件の行の数（59 件）と番号の重複、T・P・U の表の列の数、`git diff --check`、確定と食い違う語の grep。
- 未実施: build・test、試験条件 T-01〜T-59 の実行、実 Host・実 WebView、第三者の突き合わせ、Markdown の表示、図の全文の通読。

### 残作業・阻害要因

- 仕様本文は未承認である（承認待ち）。PR は [#94](https://github.com/agent-hand/superbash/pull/94)。第 11 版の commit の SHA は `git log -1 --format=%H -- docs/specs/credential-interface.md` で確かめる。【追記。push の後の状態】第 11 版は commit `4ab2acda01ee6829395482ea5d4c0a23b5d0d49c` として push し（通常の push）、`git ls-remote` の branch の先頭と PR #94 の head で一致を確かめた後、固定 SHA `4ab2acd` を `bb-gi7e7h` への返信として Board へ送信した。送信の後も branch の先頭は `4ab2acd` のままだった。この追記の commit は引継ぎ文書だけを変え、仕様本文は `4ab2acd` から変えていない。報告への Board・Sam の返信は、この追記の時点では届いていない。
- 指示に書かれていず、作成者の読み・案のまま残した点: U-6 の「backgroundなしbounded step」が通常の実行の background を含むか（T-42 と 5.9 は変えていない）、`visibility: ["app"]` の道具が `tools/list` に載る事の扱い（P-23・T-49）、`targetBinding` の宣言の key の名前（P-12）、`register_cancel` の結果の形、code の名前 `registration_failed`・`not_found`・`store_failed`・`invalid_input`、`context` の上限の値（P-20）、時間・大きさの値（P-21。実測は未実施）、「発行の試行」「2FA の再送」の終わりを Server が知る印（P-31）。
- 確定に入っていない P・U の項目は、第 10 版の案のままである。

### 再開の手順

1. `git fetch origin` の後、`git rev-list --left-right --count HEAD...@{u}` で差を見る。remote が進んでいる時は `git merge --ff-only` だけで取り込む（force・reset は使わない）。
2. `check_messages` で Board・Sam の返信を読む。承認なら追加の編集はしない。指摘があれば、その範囲だけを直し、固定 SHA を `git ls-remote` で確かめてから報告する。
3. 図が進んでいた時は、`b4774e9` からの差分を読み、仕様本文を図に合わせる。図は変更しない。

## 2026-12-31 第 10 版（古い状態。経緯）

### 実施内容

- 第 9 版（commit `a339f6bd9c6e38a0efc5774db2fb331c28795c95`）を push し、固定 SHA を Board へ報告した後、同じ branch へ図の commit `b4774e9dd9570b8abba5487bb8fb1e037231706b`（図の blob `d4680ec27dbff285e4362326c2c71caf7f748f25`）が積まれていたので、`git merge --ff-only` で取り込んだ（force・reset は使っていない）。図は変更していない。
- `b4774e9` についての Board の指示は、第 10 版を書いた時点では届いていない。第 8 版の節の再開の手順 3 に従って、仕様本文を図に合わせた。
- 【追記。第 10 版の push の後の状態】第 10 版は commit `da5bf33aa027fe4774823dfd9deaad89b88a880e` として push した（通常の push。`git ls-remote` と PR #94 の head で一致を確かめた）。固定 SHA が `a339f6b` から `da5bf33` に変わった事を、`bb-9foo1b` への返信として Board へ報告した。報告には、`b4774e9` についての指示が未着で、図に合わせる判断を担当の側でした事、5.2 の (a)〜(g) が案である事、未実施の項目を書いた。報告の後の確認では、branch の先頭は `da5bf33` のままで、Board・Sam の返信は届いていない。この追記の commit は引継ぎ文書だけを変える（仕様本文の固定 SHA は `da5bf33` のまま。branch の先頭はこの追記の commit へ進む）。
- 仕様本文を第 10 版へ更新した。図の commit・blob の参照を `b4774e9` に直した。2.1 に H14 を足した。5.2 に、再認証の時だけ `password` 型の欄を要求できる事と、図が決めていない点の案 (a)〜(g) を書いた。5.4 の `InputField` の `type` に `password` を足した。8.1 の実証条件の行を図 8 章の 4 つ目の条件に合わせた。8.2 に合成の登録コマンド `probe-pw` を足した。8.3 に試験条件 T-53〜T-55 を足した（合計 55 件）。8.4 を直した。P-13・P-31 を書き直した（第 9 版の「`values`・`InputField` で秘密の値を扱わない」は、図と合わないので取り下げた）。
- 個別 provider の内容は写していない。製品の実装、追加の issue は無い。

### 確認できた事実

- `213b38d`→`b4774e9` の差分は `docs/specs/credential-sequence.md` だけで、冒頭の日時、2.1、3 章の `InputField` の `type`、6.4、8 章の 4 つ目の実証条件である（`git diff`）。
- 図は、実証条件に合格するまで、本番の password の受付を許可しないとしている（図 6.4）。

### 変更ファイル

- `docs/specs/credential-interface.md`
- `docs/handoff-89-credential-interface.md`（この文書）

### 検証

- 実施（仕様本文の機械検査）: 試験条件の行の数（55）、試験条件と P の表の列の数、コードブロックの開閉、図の commit の参照の grep、図の blob の照合、`git diff --check`。
- 未実施: build・test、試験条件の実行（T-53〜T-55 を含む）、実 Host・実 WebView、第三者の突き合わせ、Markdown の表示、`b4774e9` の図の全文の通読（差分だけを読んだ）、Host PR #212 の読取り。

### 残作業・阻害要因

- 仕様本文は未承認である。PR は [#94](https://github.com/agent-hand/superbash/pull/94)。第 10 版の commit の SHA は `git log -1 --format=%H -- docs/specs/credential-interface.md` で確かめる。
- 未決は仕様本文の 9 章（U）と 10 章（P-1〜P-31）。P-31 のうち、Server が値を保持する期間、後の `resume` へ渡し直す条件、Host／Center が `password` 型の値を見分ける方法は決めていない。5.2 の (a)〜(g) は案で、Sam の判断を受けていない。
- `b4774e9` についての Board・Sam の指示は未着である。届いた指示が第 10 版の案と違う時は、指示に合わせて直す。
- #88 の仕様書（別の worktree）は変更していない。
- 図は短い間隔で更新されている（`835a434`→`213b38d`→`b4774e9`）。SHA を報告する前に `git ls-remote` で branch の先頭を確かめる事。

### 再開の手順

第 8 版の節の「再開の手順」と同じ。手順 3 の基準の commit は `b4774e9` に読み替える。

## 2026-12-31 第 9 版（古い状態。経緯）

### 実施内容

- 第 8 版を commit `40bd3bf7f4fa945f26a18f0d2c1a41bbca13f8de` として push した（通常の push）。その直後に、同じ branch へ図の commit `213b38d1d37762067193cc45e0e0d3309027f558`（npm の Granular Token 発行と再認証のシーケンス。図の blob `e53dd1ca80c528cf2fcf4ab0d3c86660cb2fa335`）が積まれていたので、`git merge --ff-only` で取り込んだ（force・reset は使っていない）。図は変更していない。
- `213b38d` についての Board の指示は、第 9 版を書いた時点では届いていない。再開の手順 3 に従って、仕様本文を図に合わせた。
- 【追記。第 9 版の push の後の状態】第 9 版は commit `a339f6bd9c6e38a0efc5774db2fb331c28795c95` として push した（通常の push。`git ls-remote` と PR #94 の head で一致を確かめた）。その編集の実行中に、`213b38d` についての Board の指示 `bb-9foo1b`（送り主 sam-http）を開封した。内容は、共通側については、保護された再認証入力の経路と一時状態・非露出が未実証である事、通常の MCP 入力へ秘密を直接渡す仕様にしない事、別 provider の処理を本体へ足さない事だけを整合し、仕様書・試験条件だけを固定 SHA で再提出する、という物である。受領を返信し、固定 SHA `a339f6b` を Board へ報告した。第 9 版の内容（5.2、8.4、P-31）は、この指示の範囲に入っている。仕様本文の冒頭の「Board の指示は、この版を書いた時点では届いていない」は、執筆の時点の記述で、直していない（第 9 版の本文は `a339f6b` の物である）。この追記は、単独では commit できず（remote が `b4774e9` へ進んでいた）、第 10 版の commit に含めた。報告への Board・Sam の返信は、この追記の時点では届いていない。
- 仕様本文を第 9 版へ更新した。図の commit・blob の参照を `213b38d` に直し、登録の途中の秘密の値（再認証の password）の入力経路が図 3 章の型に無い事を、未決の項目として足した（5.2、8.4、P-31）。試験条件は足していない（52 件のまま）。
- 図 6.4 の内容（npm の発行 API、要求の形）は写していない。製品の実装、追加の issue は無い。

### 確認できた事実

- `835a434`→`213b38d` の差分は `docs/specs/credential-sequence.md` の 1 か所（6.4 と、その後ろの 1 文）だけである（`git diff`）。図 2・3・7・8 章は変わっていない。

### 変更ファイル

- `docs/specs/credential-interface.md`
- `docs/handoff-89-credential-interface.md`（この文書）

### 検証

- 実施（仕様本文の機械検査）: 試験条件と P の表の行の数・番号の重複・列の数、コードブロックの開閉、旧い図の commit の参照の残りの grep、図の blob の照合。
- 未実施: 第 8 版の節に挙げた未実施の項目の全て（build・test、試験条件の実行、実 Host・実 WebView、第三者の突き合わせ、Markdown の表示）。
- 未実施: `213b38d` の図の全文の通読（差分だけを読んだ）。

### 残作業・阻害要因

- 仕様本文は未承認である。PR は [#94](https://github.com/agent-hand/superbash/pull/94)。第 9 版の commit の SHA は `git log -1 --format=%H -- docs/specs/credential-interface.md` で確かめる。
- 未決は仕様本文の 9 章（U）と 10 章（P-1〜P-31）。第 8 版の節に挙げた項目に加えて、秘密の値の入力経路（P-31。Host との契約が未確定）。
- #88 の仕様書（別の worktree）は変更していない。
- 図は短い間隔で更新されている（`835a434`→`213b38d`）。push の直後にも図の commit が積まれる事があるので、SHA を報告する前に `git ls-remote` で branch の先頭を確かめる事。

### 再開の手順

第 8 版の節の「再開の手順」と同じ。手順 3 の基準の commit は `213b38d` に読み替える。

## 2026-12-31 第 8 版（古い状態。経緯）

### 実施内容

- Board の指示 `bb-ik6sp0`・`bb-ulldfg`・`bb-qcegoa`（どれも送り主 sam-http）を受領し、返信した。
- 図を `git merge --ff-only` で 3 回取り込んだ（`8d3ef6c`→`d1a1a17`→`835a434269b55741f3513cdfaa2cfb51a7ff5f33`。force・reset は使っていない）。最新の図の blob は `bd49537e817c76ec3088c77999a6f6835db18581` で、指示の値と一致した。図は変更していない。
- 仕様本文を第 8 版へ更新した。主な内容:
  - 個別コマンドが返す追加入力（`RegistrationStep` の `input`、`InputField`）、`stepId`、`register_submit({registrationId, stepId, values})` からの `resume`（`event.type: input`）（5.2・5.4）。
  - `resume` の `start`（Server が発行する次の state の情報。個別の `context` と分ける）（5.5、P-18）。
  - 通常の MCP 実行と登録専用プロトコルの境界（5.4、P-23。一覧のフィルタは変えない）。
  - 認可画面は Bantou Host の認可用 WebView で開く前提（既定 browser を代替にしない）。完了の検知の後に Host が WebView を閉じ、共通 App へ自動で復帰する（5.2、H13）。
  - 試験条件 T-43〜T-52 を足した。P-15 は取り下げ、P-28〜P-30 を足した。
- 個別 provider（図 4〜6 章）の内容は写していない。製品の実装、Bantou の変更、追加の issue は無い。

### 確認できた事実

- 図 `835a434` の 2.1 は、Bantou の Host PR #212 の現行の契約（既定の browser を開く openExternal）が WebView の前提と食い違うとしている。この作業では PR #212 を読んでいない。
- `d1a1a17`→`835a434` の差分は `docs/specs/credential-sequence.md` だけである（`git diff --name-only`）。

### 変更ファイル

- `docs/specs/credential-interface.md`
- `docs/handoff-89-credential-interface.md`（この文書）

### 検証

- 実施（仕様本文の機械検査）: 試験条件の行の数と番号の重複、T・P の表の列の数、コードブロックの開閉、旧い図の commit の参照の残りの grep、図の blob の照合。
- 未実施: build・test の実行（仕様書だけの変更）。
- 未実施: 仕様本文の 8 章の試験条件の実行（図 8 章の実証条件は、どれも未実施）。
- 未実施: 実 Bantou Host の認可用 WebView の開閉・復帰、3 provider の公式画面の WebView での動作。
- 未実施: 第 8 版の 5 章の各文を、図の文と 1 つずつ突き合わせる第三者の確認。`835a434` の図は、`d1a1a17` からの差分だけを読んだ。
- 未実施: GitHub の画面での Markdown の表示の確認。

### 残作業・阻害要因

- 仕様本文は未承認である。PR は [#94](https://github.com/agent-hand/superbash/pull/94)（base `develop`）。第 8 版の commit の SHA は `git log -1 --format=%H -- docs/specs/credential-interface.md` で確かめる。
- 仕様本文の 9 章（U）と 10 章（P-1〜P-30）は未決である。特に、認可用 WebView を開く要求の I/F と閉じる契機（P-30。Bantou の側の I/F が未確定）、`stepId` と入力待ちの結果の形（P-28）、追加入力の検査の範囲（P-29）、`start` を渡す時（P-18）、`target` と `targetKey`（P-2・P-12）、取消の入口（P-26）。
- #88 の仕様書（別の worktree）は、この作業では変更していない。`bb-qcegoa` は #88・#89 の共通仕様の該当箇所の反映を求めているので、#88 の側を誰が直すかは Board へ確認中である。
- 図は短い間隔で更新されている（`c57601e`→`8d3ef6c`→`d1a1a17`→`835a434`）。再開の時は、まず図の commit を確かめる事。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-89`
2. `git fetch origin` の後、`git status -sb` で remote との差を確かめる。remote が進んでいる時は `git merge --ff-only @{u}` で取り込む（force・reset は使わない）。
3. `git log -3 --format='%h %s' -- docs/specs/credential-sequence.md` で図の commit を確かめる。`835a434` より新しい時は、差分を読み、仕様本文の冒頭の図の commit・blob と本文を合わせて直し、版を上げる。
4. `gh pr view 94 --repo agent-hand/superbash` で PR の状態とレビューの指摘を確かめる。
5. agent-messenger の未読を `check_messages` で確かめ、Board（`bantou-board`）の指示には受領を返信する。

## 2026-12-31 第 7 版（古い状態。経緯）

### 実施内容

- Board の指示 `bb-m7ssaw`（送り主 sam-http）を受領し、返信した。
- 図の最新版 `c57601eda14d82d72f98081b094df5249e3f3d63` を `git merge --ff-only` で取り込んだ（force・reset は使っていない）。図の blob は `cd465231eb5f4ec019d14a2ba84d572355c6ed09` で、指示の値と一致した。
- 仕様本文を第 7 版へ書き直した。第 6 版（図 `ebb9795` が前提）は commit していない。第 7 版が最初の commit である。
- 第 7 版の主な内容:
  - 登録コマンドの指定は、`register.submit.command` の既存の論理名（5.3）。
  - Runner の stdin の `op`（`begin`・`resume`）と、1 行の JSON の応答 `RegistrationStep`（5.4）。
  - 待ち方は callback 型と poll 型の両方、`register_status`（5.2）。
  - state と途中状態の隔離（5.5）、共通の保存（5.8）。
  - 図 8 章の実証条件との対応と、未検証の事項（8.1・8.4）。
  - 個別 provider（図 4〜6 章）の内容は写していない。
- 2.1（本人の合意）と 3 章（現行）は、第 6 版の本文を機械的に写し、数か所だけ直した（H10 の追加、基点の注記、3.5 への 3 行の追加）。

### 確認できた事実

- `e4c2e3f`（この文書の【現行】の基点）と `6d378b9`（図の基点）の間で、仕様本文の 11 章に挙げた path には差分が無い（`git diff --stat`）。他の path は比べていない。
- `register_status`・`registrationId`・`credential/callback`・`openLink` は、`packages/superbash/src`・`packages/superbash/mcp-app` の grep で見つからなかった。
- `packages/superbash/wrapper/dispatch.mjs`（全 45 行）は、起こされた process の中で tool の module を `import()` する。`wrapper/run.js:139` は葉を `stdio: 'inherit'` で起こす。

### 変更ファイル

- `docs/specs/credential-interface.md`（新規）
- `docs/handoff-89-credential-interface.md`（新規。この文書）

### 検証

- 実施（仕様本文の機械検査）: 章立ての見出し、試験条件 T-01〜T-42 の 42 行（番号の重複なし）、T・P・U・H の表の列の数、コードブロックの開閉（2）、置き換えの印の残り（0）、取り下げた語の残りの grep、図の blob の照合。
- 未実施: build・test の実行。この作業は仕様書だけで、コード・テストを変えていない。
- 未実施: 仕様本文の【現行】を、実行して確かめる事。file を読んだ結果だけである。読んでいない範囲は仕様本文の 11 章にある。
- 未実施: 仕様本文の 8 章の試験条件の実行（図 8 章の実証条件は、どれも未実施）。
- 未実施: GitHub の画面での Markdown の表示の確認。
- 未実施: 第 7 版の 5 章の各文を、図の文と 1 つずつ突き合わせる第三者の確認。

### 残作業・阻害要因

- 仕様本文は未承認である。【設計案】と【提案】は、Sam のレビューの後にだけ、実装・テストの条件にできる。
- PR は [#94](https://github.com/agent-hand/superbash/pull/94) として作成した（base `develop`、draft では無い、作成の時点で OPEN、head は第 7 版の commit `18c3ae9`）。レビューは未着手で、指摘はまだ無い。PR の file 一覧には図 `docs/specs/credential-sequence.md` も出る。branch に既にある Sam の commit が `develop` に無いためで、この作業では図を変えていない。
- 仕様本文の 9 章（U-2〜U-15）と 10 章（図への提案 P-1〜P-27）は、どれも未決である。特に、登録コマンドを通常の実行の入口から呼べなくする方法（P-23）、2 回目以降の callback の state の渡し方（P-18）、`target` の確かめ方と `targetKey` の規則（P-2・P-12）、取消の入口（P-26）、#88 の草案との不一致（P-15）。
- 図は短い間隔で更新されてきた（`68cdffa`→`ebb9795`→`c57601e`）。再開の時は、まず図の commit を確かめる事。
- 個別 provider（Gitea・GitHub・npm）の定義と実装は、この作業の対象外である。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-89`
2. `git fetch origin` の後、`git status -sb` で `docs/89-credential-interface-spec` と remote の差を確かめる。remote が進んでいる時は `git merge --ff-only @{u}` で取り込む（force・reset は使わない）。
3. `git log -3 --format='%h %s' -- docs/specs/credential-sequence.md` で図の commit を確かめる。`c57601e` より新しい時は、差分を読み、仕様本文の冒頭の図の commit・blob と本文を合わせて直し、版を上げる。
4. `gh pr list --repo agent-hand/superbash --head docs/89-credential-interface-spec --state all` で PR を確かめる。無い時は作成する。レビューの指摘は、仕様本文の版を上げて反映する。
5. agent-messenger の未読を `check_messages` で確かめ、Board（`bantou-board`）の指示には受領を返信する。

## 2026-12-30 第 1 版〜第 6 版（古い状態。経緯）

- 第 1 版〜第 6 版は、旧い図（最後は `ebb9795`、blob `75a9295`）を前提に、worktree の中だけで書いた。どの版も commit・push していない。
- 第 4 版の「宣言だけで共通側が取得する」方式、第 5 版の `register.handler`（file のパス）、第 6 版の「登録操作の葉を別に持つ」案は、図の更新に合わせて取り下げた（仕様本文の 4 章の【撤回】）。
- 第 6 版の commit・push・PR は、Board の指示 `bb-m7ssaw` が先に届いたので実行しなかった。
- 現行コードの読取りには、`repo/develop`（`e4c2e3f`）に対する子の調査 2 件（共通側の Rust、個別コマンド側の TS）の報告を使った。
