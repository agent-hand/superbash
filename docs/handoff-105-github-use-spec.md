# #105 GitHub 既存コマンドの登録済み資格情報利用 仕様書 引継ぎ

- 対象: Issue [#105](https://github.com/agent-hand/superbash/issues/105)「GitHub既存コマンドの登録済み資格情報利用仕様書を作成する」
- repository: `agent-hand/superbash`
- branch: `docs/105-github-use-spec`（基点 `develop` の `585d29ab656b2cba0b5ce66f2c9ccf2c69560bd4`）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/spec-105`
- 成果物: `docs/specs/github-credential-use.md`
- PR: [#117](https://github.com/agent-hand/superbash/pull/117)（base `integration/80-12-1-github-use`。2026-12-31 に `develop` から変更した。指示 `bb-fwjv36`）

新しい状態を上に足す。古い節は経緯として残す。

## 2026-12-31 PR #154 の merge と #105 の Close の後の状態（読取りだけの記録。最新）

- branch: `docs/105-handoff-after-merge`（基点 `integration/80-12-1-github-use` の `b19606db9feb3764b26617937af8d625d71cf120`）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/spec-105-t4`（`docs/105-github-use-t4-credential-key` から切り替えた）
- PR: この節だけを足す PR を、base `integration/80-12-1-github-use` で出す。番号は `gh pr list --repo agent-hand/superbash --head docs/105-handoff-after-merge --state all` で引く。

### 実施内容

- `bb-qqhmbl` の最終報告の後に、PR #154 と Issue #105 の状態を読み直した。読取りだけで、PR・Issue の状態は変えていない。
- merge と Close の後の状態を Board へ追加で報告し、この文書へ入れるかの判断を仰いだ。この節を書いた時点で返信は受け取っていない（`check_messages` は未読 0 件）。
- 下の節の「PR #154 の merge と #105 の Close は Sam が行う」が古くなったので、この節を足した。変えたのはこの文書だけである。

### 確認できた事実

- PR #154: `state: MERGED`、`mergedAt: 2026-12-30T22:43:29Z`、`mergedBy.login: tamamushi`、merge commit `b19606db9feb3764b26617937af8d625d71cf120`、head `cfcae943c6ee61cf36219577e8486e95652182a6`。
- Issue #105: `state: CLOSED`、`closedAt: 2026-12-30T22:43:36Z`。
- merge と Close は、この session の操作では無い。
- `origin/integration/80-12-1-github-use` の先頭は、読んだ時点で `b19606d` だった。`cfcae94` はその祖先である。`e6a7746` から `b19606d` までの変更ファイルは `docs/specs/github-credential-use.md` と、この文書の 2 件だけで、どちらも `cfcae94` の物と差分が無かった。
- 仕様本文の固定 SHA は変わっていない。Sam が承認した本文は `80a9f38214485b897c0c6f7800b851c60e8a436b`、承認の反映の後は `a29227d7aaabcb148ae3f4b01be3fa478d0810f8`。
- 下の節（`bb-qqhmbl`）は、push の後に読み戻して remote と一致する事を確かめた。

### 変更ファイル

- `docs/handoff-105-github-use-spec.md`（この節の追記と、下の節の見出し）
- 仕様本文、製品コード、試験コードは変えていない。

### 検証

- 実施: PR #154 と Issue #105 の読取り、祖先関係、統合枝の 2 件の文書と `cfcae94` の差分の確認、`git diff --check`。
- 未実施: build・test の実行、#137 の試験の実行、実物の `github` の葉と Server の結合試験、GitHub の画面での Markdown の表示の確認。
- 行っていない事: PR #154 の merge、Issue #105 の Close、統合枝への直接の push、製品・試験コードの変更、試験の再走、Actions。

### 残作業・阻害要因

- この節を足す PR の merge は Sam の判断である。merge されるまで、統合枝のこの文書は下の節が先頭のままである。
- 葉の宣言（`targetArg` を書かない `targetBinding`）の実装をどの Issue で行うかは決まっていない。
- 実物の `github` の葉と Server の結合試験（GU-15・GU-16・GU-36〜GU-39）は行っていない。
- 未確定: UQ-6、ADR 0001 D4 の 2 点、D1 が決めていない 2 点（仕様 10.2）。
- PR #154 の本文は提出の時点のままで、「Sam のレビュー未実施」の表記と固定 SHA `80a9f38` が残っている。
- 作業ディレクトリ直下（repository の外）に `.pr-105-t4-body.md` と `.handoff-105-t4-completion-note.md` が在る。

### 次に再開する手順

1. `gh pr list --repo agent-hand/superbash --head docs/105-handoff-after-merge --state all --json number,state,mergedAt` で、この節の PR の状態を読む。
2. Board の未読があれば `check_messages` で読み、受領を返す。
3. この PR が不要と判断された時は、PR を close して枝 `docs/105-handoff-after-merge` を消す。
4. #105 は CLOSED なので、残作業（葉の宣言、結合試験、未確定の項目）は、指示された Issue の側で進める。

## 2026-12-31 第 4 版の承認の反映と、PR #154 と #105 の close 参照の追加（bb-qqhmbl。古い状態。上の節が最新）

- branch: `docs/105-github-use-t4-credential-key`
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/spec-105-t4`
- PR: [#154](https://github.com/agent-hand/superbash/pull/154)（base `integration/80-12-1-github-use`）

### 実施内容

- Board の指示 `bb-qqhmbl`（送り主 sam-http の中継）を開封し、受領を返信した。
- 指示の記載: `80a9f382` の ADR による補正を Sam が確認した。PR #134 の `github.ts` 73〜88 行の `credentialRef`・owner・`account.type`・`features` の葉の側の検証と一致する。GU-15・GU-36〜GU-39 の管理の軸と既存の拒否の区分は妥当である。仕様を承認する。第 4 版の冒頭の「Sam のレビュー未実施」の表記と E4 の表を承認済みに更新する（本文の仕様は変えない）。GU-39 は、独立の合成（#137）で他の top の拒否が `not_registered` と観測されている事と、実際の GitHub の結合が未である事を区別する。既存の #109 の葉の試験と結合試験を区別する。PR #154 から #105 への公式の `addCloseIssueReferences` を 1 回行い、双方を読み戻す。権限の拒否を迂回しない。merge・Close は Sam が行う。製品の変更と試験の再走はしない。
- 仕様本文の 5 行を更新した（commit `a29227d`。5 行の追加、5 行の削除）。変えたのは状態と試験の区別の記述だけで、仕様は変えていない。
  - 4 行（冒頭の第 4 版の行）: Sam の承認済みに直した。
  - 342 行（GU-39 の結果の欄）: #137 の合成の葉の試験での観測と、実物の `github` の葉と Server の結合が未である事を分けた。
  - 359 行（8.4 の末尾の注記）: #109 の葉の試験、#137 の共通の独立試験、実物の葉と Server の結合試験の 3 つを区別した。
  - 386 行（9 章の T4/E4 の行）: Sam の承認済みに直した。
  - 503 行（12.3 の GU-36〜GU-39 の行）: GU-39 の観測と結合の区別を足した。
- GraphQL の `addCloseIssueReferences`（issueId `I_kwDOV2rQLs8AAAABuHKd6g`、pullRequestIds `PR_kwDOV2rQLs8AAAABbrYJrA`）を 1 回実行した。応答は `issue{number:105,state:OPEN}` で、終了 code は 0 だった。

### 確認できた事実

- Sam が承認した仕様本文は `80a9f38214485b897c0c6f7800b851c60e8a436b` である。承認の後の状態の更新を含む仕様本文の固定 SHA は `a29227d7aaabcb148ae3f4b01be3fa478d0810f8`（`git log -1 --format=%H -- docs/specs/github-credential-use.md`）。この後の commit は引継ぎ文書だけを変える。
- mutation の直後の読み戻し（1 回の GraphQL の読取り）:
  - Issue #105: `state: OPEN`。`closedByPullRequestsReferences` は PR #117（MERGED）と PR #154（OPEN）。`linkedBranches` は `docs/105-github-use-spec` と `docs/105-github-use-t4-credential-key`。
  - PR #154: `state: OPEN`、`isDraft: false`、`mergeable: MERGEABLE`、base `integration/80-12-1-github-use`、`closingIssuesReferences` は Issue #105（OPEN）。その時点の head は `08eb12d90a7c0aa74216326000d179f5dea71fdc`。
- mutation の前の読取りでは、PR #154 の `closingIssuesReferences` は空だった。
- #137 の独立試験は読んだだけで、実行していない。PR #153 は読んだ時点で OPEN の draft、head は `1d8befcee18a0e20b712d795bbcb97d5ecc4f6a9`、base は `integration/80-06-credential-manager` だった。
  - `target_key_137.rs` 608〜610 行: 同じ接続元で別の最上位 command の葉の background に、`not_registered` を期待として持つ。
  - `credential_scope_137_seed.rs` 485〜495 行: 別の最上位 command 名（`credprobe2`）への供給が無い事を見て、`not_registered` は観測として出す（code は期待に入れていない）。
  - どちらも合成の葉で、実物の `github` の葉は通らない。

### 変更ファイル

- `docs/specs/github-credential-use.md`（commit `a29227d`）
- `docs/handoff-105-github-use-spec.md`（この文書。この節の追記と、下の節の見出し）
- 製品コード・試験コードは変えていない。

### 検証

- 実施: 置換が各 1 か所に当たる事の確認（外れた時は何も書かない一時スクリプト）。`git diff --check` の終了 code 0。変更の hunk が 4・342・359・386・503 行の 5 つである事。古い表記（「第 4 版の本文への Sam のレビューは、提出の時点で受けていない」「と見込むが」）の検索が 0 件である事。変えた表の行の区切りの数（342 行 6、386 行 4、503 行 5）。close 参照の双方の読み戻し。
- 未実施: build・test の実行。#137 の試験の実行（読んだだけ）。実物の `github` の葉と Server の結合試験。実際の GitHub への通信。GitHub の画面での Markdown の表示の確認。
- 行っていない事: 製品・試験コードの変更、試験の再走、Actions、実 API（GitHub の Issue・PR の読取りと上の mutation 1 回を除く）、PR の merge、Issue の Close。

### 残作業・阻害要因

- PR #154 の merge と #105 の Close は Sam が行う。
- PR #154 の本文は提出の時点のままで、「第 4 版の本文への Sam のレビューは、提出の時点で受けていない」と、固定 SHA `80a9f38` が書いてある。指示の範囲が docs 2 件なので、本文は変えていない。
- 下の節の「残作業・阻害要因」のうち、close 参照が空である点と Sam のレビューが未である点は、この節で解消した。ほか（葉の宣言の差をどの Issue で行うか、Server 経由の GU の結合、UQ-6 と ADR 0001 D4・D1 の未確定、`.pr-105-t4-body.md`）は残っている。

### 次に再開する手順

1. `gh pr view 154 --repo agent-hand/superbash --json state,baseRefName,mergeable,headRefOid,closingIssuesReferences` で PR の状態を読む。
2. Board の未読があれば `check_messages` で読み、受領を返す。
3. 紐付けを戻す時は、`removeCloseIssueReferences` に上の 2 つの ID を渡す。
4. 追加の修正の指示が来た時だけ、worktree `repo/spec-105-t4` で直し、固定 SHA を更新して、この文書に節を足す。

## 2026-12-31 第 4 版: ADR 0001・credential-key.md による補正と PR #154 の提出（bb-ietvkj。T4/E4。古い状態。上の節が最新）

- branch: `docs/105-github-use-t4-credential-key`（基点 `integration/80-12-1-github-use` の `e6a7746a86183c9f727033015aeee1e775a6d519`。`gh issue develop 105` で #105 に紐付けて作った）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/spec-105-t4`
- PR: [#154](https://github.com/agent-hand/superbash/pull/154)（base `integration/80-12-1-github-use`。本文の先頭は `Closes #105`）
- 冒頭の branch・worktree・PR の行（`docs/105-github-use-spec`、`repo/spec-105`、#117）は第 3 版までの物である。PR #117 は統合枝へ merge 済みである。

### 実施内容

- Board の指示 `bb-ietvkj`（送り主 sam-http の中継）を開封し、受領と実着手を返信した。session の名前は `SB-105-github-use-spec`。
- 指示の内容: #105 T4/E4 だけを行う。専用の worktree・branch を `integration/80-12-1-github-use` から作り、#105 に紐付ける。既存の #117 と、PR #134・#109 の実コード・試験を読んで照合する。ADR 0001（`develop` の `0b8ae795`、`docs/specs/credential-key.md`）を優先する。保存・取得のキーは `X-Superbash-Project` と最上位の command だけで、target・権限は資格情報の内容の検証であり保存の軸ではない。同じキーの別 session、別のキー・別の最上位 command の分離、既存の葉の stdin・`credentialRef`、GitHub の既存の API・権限と失敗の条件を仕様へ反映する。旧仕様と実装の差分・独立試験の対応表を書く。#107 の PR #151 の整理を参考にする。仕様書だけ。`Closes #105` の仕様 PR を機能別枝へ提出し、Sam のレビュー用の SHA を報告して終わる。
- 仕様本文を第 4 版にした（359 行 → 506 行）。変えた箇所:
  - 冒頭: 第 4 版の行を足した。
  - 0 章: 【未確定】の行を直し、【正本】・【撤回】の区分を足した。0.1（第 4 版の補正の一覧）を新設した。
  - 1.2、2 章（R-7〜R-10 を足した）、4 章（管理キーと葉の宣言を正本の記述へ直した）。
  - 5.2: 節を書き換えた。管理キーは接続元キーと `github` の 2 つ。葉の宣言は `targetBinding: {"credentialRef": "github"}` だけで、`targetArg` は書かない。owner の照合は葉の使用時検証だけである。対象キーが owner の単位である事、変換の場所の未確定（UQ-1）、案 A・案 B は撤回した。
  - 5.3 の 6（説明だけ）、5.7 の Server の側の表（S-1・S-2 と注記）、7 章。
  - 8.3: GU-15（登録と違う owner は、葉が起きて E-3）と GU-16（根拠）を直し、GU-36〜GU-39 を足した。8.4 の末尾の注記。
  - 9 章（T4/E4 の行）、10 章（UQ-1 を【撤回】に。10.2 を新設）、11 章。
  - 12 章（新設）: 第 3 版・第 4 版・実装（`ae85fd7`）・独立試験（`a478143`）の対応表と、GU と試験の対応表。
  - 変えていない節: 3 章、5.1、5.4〜5.6、5.8、6 章、8.1、8.2、8.5、8.6、10.1。
- 専用枝へ push し、PR #154 を作った。

### 確認できた事実

- 仕様本文の固定 SHA は `80a9f38214485b897c0c6f7800b851c60e8a436b`（第 4 版。`git log -1 --format=%H -- docs/specs/github-credential-use.md`）。この後の commit は引継ぎ文書だけを変える。第 3 版の固定 SHA は `898621eaa4337097de7b8092b24f38be959ef421`。
- 着手の時点で、統合枝の先頭 `e6a7746` の仕様書は `898621e` と差分が無かった。
- PR #134（`feat/52-github-api`）は読んだ時点で OPEN、head は `ae85fd79e3f6474ac10cb8a3220ec3f3e9b5798d` で、`e6a7746` の祖先ではない。
- `a478143` は `e6a7746` の祖先である。`tests/github-use.test.js`・`tests/helpers/github.js`・`tests/helpers/github-fixture.mjs` は `a478143` と `e6a7746` で差分が無い。
- `ae85fd7` の `github.ts` を `targetBinding`・`X-Superbash`・`scope` で、`a478143` の `github-use.test.js` を `targetKey`・`targetArg`・`targetBinding`・`scopeId`・`X-Superbash`・`session` で検索した結果は、どちらも 0 件だった。
- `e6a7746` と `ae85fd7` の manifest の差分は、`github` の説明の文と `exitCodes` の `4` の説明だけで、`targetBinding` の行は無い。
- ADR 0001 と `credential-key.md` は `origin/develop`（`0b8ae795`）に在り、統合枝の `e6a7746` には無い。
- PR #154 は、作成の直後の読取りで `state: OPEN`、`baseRefName: integration/80-12-1-github-use`、`mergeable: MERGEABLE`、files は `docs/specs/github-credential-use.md` の 1 件（170 行の追加、23 行の削除）、head は `80a9f38` だった。
- PR #154 の `closingIssuesReferences` は、作成の直後の読取りで空だった。理由は確かめていない（PR #117 でも同じで、base は既定 branch で無い）。

### 変更ファイル

- `docs/specs/github-credential-use.md`（commit `80a9f38`）
- `docs/handoff-105-github-use-spec.md`（この文書。この節の追記と、下の節の見出し）
- 製品コード・試験コードは変えていない。worktree `repo/impl-52`・`repo/test-109`・`repo/spec-105` には触れていない。

### 検証

- 実施: 置換が各 1 か所に当たる事の確認（外れた時は何も書かない一時スクリプト）。新設の表の列数が節ごとに揃う事。`git diff --check` の終了 code 0。12 章に書いた `github.ts` の行番号、試験の題の行番号、manifest の差分、祖先関係、検索 0 件を、実物（`ae85fd7`・`a478143`・`e6a7746`）と突き合わせた。PR #154 の作成の後の読取り。
- 未実施: build・test の実行（試験の合否は確かめていない）。`github.ts` と試験の全文の通読（読んだ範囲は仕様 12.1）。GU-36〜GU-39 を含む Server 経由の期待の、#96 の実装での確認。GitHub の公式資料の読み直し。GitHub の画面での Markdown の表示の確認。第 4 版の本文への Sam のレビュー。
- 行っていない事: 製品・試験コードの変更、登録フロー・App の秘密、Actions の実行、実際の API の呼出し、実秘密の読み出し、PR の merge、Issue の Close。

### 残作業・阻害要因

- PR #154 のレビューと merge は Sam の判断である。この作業ではしていない。
- 仕様 12 章の照合で見つかった、実装（#52）に要る差は、葉の宣言（`targetArg` を書かない `targetBinding`）だけである。それをどの Issue で行うかは、この作業では決めていない。
- Server 経由の GU-15・GU-16・GU-36〜GU-39 は、共通の側（#96）の修正が統合枝に入った後に行う。GU-39 の結果の形（`not_registered`）は見込みで、確かめていない。
- 未確定: UQ-6（更新した token を保存し直す I/F）、ADR 0001 D4 の 2 点、D1 が決めていない 2 点（仕様 10.2）。
- 作業ディレクトリ直下（repository の外）に、PR #154 の本文の写し `.pr-105-t4-body.md` が在る。

### 次に再開する手順

1. `gh pr view 154 --repo agent-hand/superbash --json state,baseRefName,mergeable,headRefOid,reviews,comments` で PR の状態を読む。
2. Board の未読があれば `check_messages` で読み、受領を返す。
3. レビューで修正の指示が来た時は、worktree `repo/spec-105-t4` で仕様本文を直し、版と固定 SHA を更新して、この文書に節を足す。
4. 提出を取り消す時は、PR #154 を close する。枝は `e6a7746` が基点である。

## 2026-12-31 第 3 版: 最終レビュー判断の本文への反映と PR の base の変更（bb-fwjv36。古い状態。上の節が最新）

### 実施内容

- Board の指示 `bb-fwjv36`（送り主 sam-http の中継）を開封し、受領を返信した。session の名前は `SB-105-github-use-spec`。
- 指示の内容: Sam の既レビュー `bb-r487d5` の確定判断（E-4 は終了 code 4、F-5 は既存のエラー形式と固定の識別情報だけ、raw の応答・秘密なし）を、PR の本文だけで無く仕様本文の 5.7、GU-18・GU-25、状態・判断の表へ反映する。asset の basename は入力の値だが秘密の断片が混ざり得るので、F-5 で raw・伏せていない文字列を出さない記載に整理し、エラーの欄・未合意の公開 I/F を足さない。UQ-1 の対象キーと UQ-6 の更新保存の共通 I/F は未確定として残し、個別の葉で実施できる仕様を区別する。#52・#109 の product・test のコードは変えない。PR #117 の base を `integration/80-12-1-github-use` へ変える。
- 仕様本文を第 3 版にした（348 行 → 359 行）。変えた箇所:
  - 冒頭の「状態」: 第 3 版である事、`bb-r487d5` の判断、変えた節の一覧。
  - 0 章の【決定】の行: `bb-r487d5` を足した。
  - 5.7: E-4 の終了 code 4 を【提案】から【決定】へ。`error` の固定の文の対象を E-1〜E-4・F-1 にした。F-5 の `error` は、既存のエラー形式と固定の識別情報（失敗した段と、今回の draft を後始末できたかどうか）だけとし、raw の応答・秘密・asset の basename と path の raw の文字列を入れない。第 2 版の「失敗した asset の basename を書く」という【提案】は取り下げた。欄・公開の I/F は足していない。
  - GU-18: `bb-r487d5` の【決定】である事と、欄が増えない事。
  - GU-25: 「`error` に失敗した asset の basename がある」を、固定の文だけである事と、応答の message・body と basename・path の文字列が `error` に無い事へ変えた。
  - 9 章の E3 の行、10 章の前文と UQ-1・UQ-4・UQ-6・UQ-7 の行（UQ-1・UQ-6 は、葉の単体で実施できる物と確定待ちの物を分けた）。
  - 10.1（新設）: 第 2 版への最終レビュー判断の表。
  - 11 章: `bb-r487d5` の判断の出所の記載。
- PR #117 の base を `develop` から `integration/80-12-1-github-use` へ変えた（`gh pr edit 117 --base`）。
- PR #117 の本文と題を第 3 版に合わせて更新した（この commit の push の後に行う。結果は Board への報告に書く）。

### 確認できた事実

- 仕様本文の固定 SHA は `898621eaa4337097de7b8092b24f38be959ef421`（第 3 版。`git log -1 --format=%H -- docs/specs/github-credential-use.md`）。この後の commit は引継ぎ文書だけを変える。第 2 版の固定 SHA は `5dc01fbd798776537470ab999f6b2da8483f8c23`。
- 着手の時点で、PR #117 の head は `72dd3b650dcceb1d6346690978a5569e918bef25`、base は `develop` だった。指示の記載と一致した。
- `origin/integration/80-12-1-github-use` の先頭は `0ab2d5d92ca344707c5a59c65c941515d960fe63` で、読んだ時点の `origin/develop` の先頭と同じである。この branch との merge-base は `585d29a`。この branch に `docs/specs/github-credential-use.md` と `docs/handoff-105-github-use-spec.md` は無い。
- `git diff --name-only origin/integration/80-12-1-github-use...HEAD` は、上の 2 つの文書だけである（docs だけの差分）。取込み（merge・rebase）はしていない。
- base の変更の直後の読取りで、PR #117 は `state: OPEN`、`baseRefName: integration/80-12-1-github-use`、`mergeable: UNKNOWN` だった。
- `closingIssuesReferences`（PR の側）と `closedByPullRequestsReferences`（Issue #105 の側）は、base の変更の前も後も空だった。Issue #105 の `linkedBranches` には `docs/105-github-use-spec` が残っている。PR の本文の先頭の `Closes #105` は保っている。空である理由は確かめていない（repository の既定 branch は `main` で、base は既定 branch で無い）。
- F-5 の「固定の識別情報」を、失敗した段と後始末の結果の 2 つとしたのは、`bb-fwjv36` と `bb-r487d5` の記載の範囲でのこの文書の整理である。指示がこの 2 つを名指しした訳では無い。

### 変更ファイル

- `docs/specs/github-credential-use.md`（commit `898621e`。24 行の追加、13 行の削除）
- `docs/handoff-105-github-use-spec.md`（この文書。この節の追記と、冒頭の PR の行）
- #52・#109 の product・test のコードは変えていない。worktree `repo/impl-52`・`repo/test-109` には触れていない。

### 検証

- 実施: 仕様本文の機械検査（表の列の数の崩れ無し、末尾の空白 0 件、`git diff --check` の終了 code 0、【未確定】が UQ-1・UQ-6 の扱いだけである事、GU の番号の重複無し、古い記述「この文書の【提案】である」「basename がある」「第 2 版の本文への」の grep が 0 件）。base の変更の後の PR と Issue の読取り。
- 未実施: build・test の実行（仕様書だけの変更）。GU の試験の実行。GitHub の実際の挙動の実証。`bb-941nxf` が挙げた 3 つの URL の読取り。GitHub の画面での Markdown の表示の確認。第 3 版の本文への Sam のレビュー。
- 行っていない事: 実際の API の呼出し、実秘密の読み出し、Actions の実行、反復の試験、PR の merge。

### 残作業・阻害要因

- PR #117 の merge は Sam の判断である。この作業ではしていない。
- UQ-1（owner の取出しを行う場所、`targetBinding` の書き方、Server 経由の GU-15・GU-16）と UQ-6（更新した値を保存し直す I/F）は、共通 I/F の確定待ちである。
- #52・#109 は、仕様本文の固定 SHA `898621e` を参照する。第 2 版 `5dc01fb` を参照して作った物に、GU-25 の「`error` に basename がある」という期待があれば、第 3 版の期待と合わない。その確認と修正は #52・#109 の側の作業で、この作業では見ていない。
- #52 の初回の照合（`account.type` の値、各操作と asset の添付の権限、gh の `create.go` の手順と後始末の細部）は未実施のままである。
- 作業ディレクトリ直下（repository の外）に、PR の本文の変更の前後の写し `.pr-117-body.before.md`・`.pr-117-body.after.md` がある。前の節が書いた一時ファイルも残っている。

### 次に再開する手順

1. `gh pr view 117 --repo agent-hand/superbash --json state,baseRefName,mergeable,headRefOid,reviews,comments` で PR の状態を読む。
2. Board の未読があれば `check_messages` で読み、受領を返す。
3. base を戻す必要が出た時は `gh pr edit 117 --repo agent-hand/superbash --base develop`。本文を戻す時は `.pr-117-body.before.md` を `--body-file` に渡す。
4. 共通 I/F の側で UQ-1・UQ-6 が決まり、改訂の指示が来た時だけ、10 章の 2 行を【決定】に書き換え、5.2・5.6・8.3・8.4 を合わせ、版を上げる。

## 2026-12-31 最終レビュー判断の受領と作業の終了（bb-r487d5。古い状態。上の節が最新。この節の時点では仕様本文は変えていなかった）

### 実施内容

- Board の指示 `bb-r487d5`（送り主 sam-http。「#105 最終レビュー判断」）を開封し、受領を返信した。
- 指示の内容: 第 2 版 `5dc01fbd` の UQ-4／E-4 の終了 code 4 を採用する。F-5 の `error` は既存のエラー形式と固定の識別情報だけにし、raw の応答と秘密を入れない。UQ-1・UQ-6 の共通 I/F は未確定の扱いを維持する。#52・#109 へ同じ判断の本文を送付する（指示の記載。この作業の側では送っていない）。追加の反復は不要で、残りの共通 I/F は別途 Sam が整理する。現時点は作業終了の報告と保全を行う。
- この指示に従い、仕様本文は変えず、この節の追記と PR #117 の本文の更新だけを行った。

### 確認できた事実

- 仕様本文の固定 SHA は `5dc01fbd798776537470ab999f6b2da8483f8c23`（第 2 版）のままである。
- 下の 2 つの節が「Board へ判断を仰いだまま」「Sam のレビューは受けていない」と書いた 2 つの【提案】（E-4 を終了 code 4 にする事、F-5 の `error` に書く内容）は、`bb-r487d5` で判断が出た。下の節のその記述は古い状態である。
- F-5 について、第 2 版の本文は `error` に「失敗した asset の basename と、draft の後始末の可否」を書くとしている。指示の「固定識別情報のみ」に asset の basename が含まれるかは、指示の本文からは読み取れない。仕様本文には反映していない（追加の反復は不要との指示による）。

### 変更ファイル

- `docs/handoff-105-github-use-spec.md`（この文書だけ。下の「#89 第 12 版の照合」の節も同じ commit に入る）

### 検証

- 実施: `git diff --check`。push の後の remote の先頭と PR #117 の状態の読取り（結果は Board への終了の報告に書く。この文書には書けない）。
- 未実施: 下の節の未実施の項目は、どれも未実施のままである（build・test、GU の試験の実行、GitHub の実証、指示が挙げた 3 つの URL の読取り）。

### 残作業・阻害要因

- この作業（#105 の仕様書）は、指示により終了とする。PR #117 の merge はしていない。merge の判断はこの作業の範囲に無い。
- UQ-1（owner の取出し）・UQ-6（更新した token を保存し直す I/F）は、Sam が別途整理する共通 I/F の確定待ちである。
- 実装（#52）が F-5 の `error` を作る時は、`bb-r487d5` の「既存エラー形式と固定識別情報のみ、raw 応答・秘密なし」に従う。asset の basename を入れてよいかは、#52 の側で Sam に確かめる。
- #52 の初回の照合（`account.type` の値、各操作と asset の添付の権限、gh の `create.go` の手順と後始末の細部）は、未実施のまま #52 へ送ってある。
- 作業ディレクトリ直下（repository の外）に、一時ファイル `.uq-105-section10.md`・`.pr-105-body-v1.md`・`.pr-105-body-v2.md` が残っている。

### 次に再開する手順

1. `gh pr view 117 --repo agent-hand/superbash --json state,mergeable,headRefOid,reviews,comments` で PR の状態を読む。
2. Board の未読があれば `check_messages` で読み、受領を返す。
3. 共通 I/F の側で UQ-1・UQ-6 が決まり、この文書の改訂の指示が来た時だけ、10 章の 2 行を【決定】に書き換え、5.2・5.6・8.3・8.4 を合わせ、版を上げる。指示が無い限り、版を重ねない。

## 2026-12-31 #89 第 12 版の照合の結果の受取り（古い状態。上の節が最新。仕様本文は変えていない）

### 実施内容

- #89 第 12 版（`41a857d8b74583b1d1c8021ad7c963fcd636695f`）の共通受渡しの照合を割り当てた子の実行の報告が、第 2 版の提出の後に届いた。子は、指定の worktree `repo/spec-89` が無かったので、`repo/spec-107` から同じ commit を読んだと報告した。
- 親が、その報告と、仕様書 `docs/specs/github-credential-use.md`（固定 SHA `5dc01fbd798776537470ab999f6b2da8483f8c23`）の 4 章の全行、および 4 章の外で #89 の語を引く行（grep で拾った範囲）を突き合わせた。
- Board へ、指示 `bb-941nxf` の最終の報告を送った（仕様本文の固定 SHA `5dc01fb`、その時点の PR の head `d08a20d19eac514e8025fb032db496a2102efd68`）。送信の応答は「Message sent」だった。Board からの返信は、この追記の時点で読んでいない。
- PR #117 の題名と本文を第 2 版に直した。旧本文は作業ディレクトリ直下の `.pr-105-body-v1.md` に退避してある（repository の外）。

### 確認できた事実

- 突き合わせた範囲で、食い違いは見つからなかった。一致を確かめた点: 管理キー `(scopeId, credentialRef, targetKey)`、Server が `get` して既存の Runner で起こし stdin の 1 行の JSON `{credentialRef, credentials}` で渡す事、argv の形を変えず秘密を argv・env に載せない事、`SUPERBASH_CREDENTIAL_ROOT` を葉へ渡さない事、fallback しない事、`targetBinding: {credentialRef, targetArg?}`、background（U-6・T-42）、期限・refresh を個別の定義で扱う事（U-10）、error 名 `not_registered`・`scope_invalid`・`scope_unbound`・`invalid_input`・`store_failed`。
- 子の報告は、`credential-interface.md` と `credential-sequence.md` が `585d29a` と `41a857d8` の間で差分が無い（`git diff --exit-code` の終了 code 0）とした。
- 子の報告によれば、#89 は、実行の時の権限不足・token の期限切れの共通の error 名、汎用のマスクの方式、プロセスの数値の終了 code を規定していない。この文書の F-1〜F-5・E-1〜E-4・6 章は、その部分を個別の側で定めている。
- この追記の前の読取りで、PR #117 は `OPEN`・`MERGEABLE`・`CLEAN`、`reviews`・`comments` は空だった。

### 変更ファイル

- `docs/handoff-105-github-use-spec.md`（この文書だけ）

### 検証

- 実施: 上の突合せ（読取りだけ）。
- 未実施: 突合せは子の報告に対する物で、親が #89 の原文を全文で読み直した物では無い。4 章の外の行は grep で拾った範囲だけである。下の節の未実施の項目は、どれも未実施のままである。

### 残作業・阻害要因

- 下の節の残作業と同じである。指示に無い 2 つの【提案】（E-4 を終了 code 4 にする事、F-5 の `error` に書く内容）は、Board へ判断を仰いだまま、返信を読んでいない。
- この追記の commit で PR #117 の head が `d08a20d` から進む。仕様本文の固定 SHA `5dc01fb` は変わらない。

### 次に再開する手順

- 下の節の手順と同じである。

## 2026-12-31 第 2 版: UQ-1〜UQ-11 の決定の反映（bb-941nxf。仕様本文はこの版が最新。状態は上の節が最新）

### 実施内容

- Board の指示 `bb-941nxf`（送り主 sam-http）を開封し、受領と着手を返信した。指示は、第 1 版 `1b5369e` を実レビュー済みとし、UQ-1〜UQ-11 を最終の 1 回で整理する物である。個別 API・入出力・非露出の承認済みの範囲は #52・#109 を並行して開始できる、とする。
- 仕様書 `docs/specs/github-credential-use.md` を第 2 版（348 行）にし、commit `5dc01fbd798776537470ab999f6b2da8483f8c23` にした。変えた点:
  - 冒頭の「状態」を第 2 版にし、0 章の区分に【決定】を足した。
  - 10 章を「UQ の決定と、残る未確定」に書き換えた。行は消さず、UQ-1・UQ-6 だけを【未確定】（共通 I/F の確定待ち）、ほかの 9 件を【決定】にした。
  - UQ-1: owner の取出しは未確定のまま。5.2 の案 A・案 B は検討の材料として残し、この文書はどちらも採らない。Server 経由の GU-15・GU-16 は確定の後に行う。
  - UQ-2: 小文字への正規化で別の account が同じキーにならない物として扱う。
  - UQ-3: `account.type` は #52 の初回に公式の応答の値を照合して固定する。固定した値で無い時は失敗（5.3 の 7、E-2）。
  - UQ-4: `features` に葉の機能（`repo.create`・`release.create`）が無い時は API を呼ばずに失敗（5.3 の 8、E-4、GU-18 を追加）。
  - UQ-5: 権限は #52 の初回に公式の endpoint の資料で照合する。
  - UQ-6・UQ-11: `accessTokenExpiresAt` が無い・`null`・読めない時も API を呼ばずに失敗（F-1、GU-21 を変更）。失効・停止の失敗を成功扱いにしない（GU-28 を追加）。
  - UQ-7: asset がある時は draft で作成 → 添付 → 全件の成功で公開。部分失敗の後始末は今回作った draft だけを対象にする（F-5、GU-03・GU-25 を変更）。
  - UQ-8: 終了 code 4 の意味は保ち、manifest の説明だけを変える。
  - UQ-9: 宛先の差替えは内部の fixture の注入だけ。`upload_url` の host を厳格に確かめる（5.4、GU-27 を追加）。
  - UQ-10: `macbuild` は範囲外。

### 確認できた事実

- 仕様本文の固定 SHA は `5dc01fbd798776537470ab999f6b2da8483f8c23`（第 2 版）。この引継ぎを足す commit は、引継ぎ文書だけを変える。その commit が PR #117 の head になる。head の SHA はこの文書に書けないので、PR と Board への報告で確かめる。
- 第 2 版の commit の前の読取りで、PR #117 は `state: OPEN`、`mergeable: MERGEABLE`、`mergeStateStatus: CLEAN`、`reviews`・`comments` は空だった。Sam のレビューの記録は、Board の指示 `bb-941nxf` の本文にあるだけで、PR の上には無い。
- 試験の期待は GU-01〜GU-35 の番号の範囲で 29 件である（第 1 版から GU-18・GU-27・GU-28 を足した）。

### 変更ファイル

- `docs/specs/github-credential-use.md`
- `docs/handoff-105-github-use-spec.md`（この文書）

### 検証

- 実施: 仕様本文の機械検査（表の列の数の崩れ無し、末尾の空白 0 件、`git diff --check` の終了 code 0、古い記述の grep が 0 件、【未確定】の行が 0 章の定義・5.2 の UQ-1・10 章の UQ-1 と UQ-6 だけである事、GU の番号の重複無し）。
- 未実施: build・test の実行（仕様書だけの変更）。GU の試験の実行。GitHub の実際の挙動の実証。`bb-941nxf` が根拠に挙げた 3 つの URL（REST の release assets の資料、gh の manual、gh の `create.go`）の内容の読取り。仕様書は指示の記載をそのまま引いており、11 章にそう書いた。GitHub の画面での Markdown の表示の確認。
- 5.7 で E-4 を終了 code 4 にした事と、F-5 の `error` に書く内容は、指示に無いこの文書の【提案】である。Sam のレビューは受けていない。
- #89 第 12 版の照合を割り当てた子の実行の結果は、この版にも反映していない。

### 残作業・阻害要因

- 第 2 版の本文への Sam のレビューは受けていない。指示は「追加文書反復なし」とするので、指摘が無い限り版を重ねない。
- UQ-1（owner の取出し）と UQ-6（更新した token を保存し直す I/F）は、共通 I/F の確定待ちである。この文書の側では進めない。
- #52 の初回に送った照合: `account.type` の値、各操作と asset の添付の権限、gh の `create.go` の手順と後始末の細部（`--draft` を付けた時の最後の更新の有無、同じ basename の asset を含む）。
- Board への最終の SHA の報告は、この commit の push の後に送る。送信の結果はこの文書に書いていない。
- PR #117 の merge はしていない。

### 次に再開する手順

1. `gh pr view 117 --repo agent-hand/superbash --json state,mergeable,headRefOid,reviews,comments` で、PR の状態とレビューを読む。
2. Board の未読があれば `check_messages` で読み、受領を返す。
3. 共通 I/F の側で UQ-1・UQ-6 が決まった時は、10 章の 2 行を【決定】に書き換え、5.2・5.6・8.3・8.4 を合わせ、版を上げる。
4. #52・#109 は、仕様本文の固定 SHA `5dc01fb` を参照して始める。

## 2026-12-31 草案・第 1 版の PR 提出（bb-xoykle。古い状態。上の節が最新）

### 実施内容

- Board の指示 `bb-xoykle`（送り主 sam-http）を開封し、受領と着手を返信した。指示は、#105 の仕様書の作成だけを行い、PR を固定 SHA で提出して作業を終える事である。
- 現行の GitHub コマンドを棚卸しした（基点 `585d29a` のコード・manifest・試験）。読取りの一部は子の実行に割り当て、親が統合した。
- 仕様書 `docs/specs/github-credential-use.md`（334 行。草案・第 1 版）を書いた。
- 作業の途中で #100 の登録仕様が第 2 版（`4d8b6de08f2ea7e97be5543cfacde2858e579e10`。Sam の決定 `bb-4zosue` を反映）へ進んだので、第 1 版の未確定として引いていた箇所を第 2 版の 10.1 の【決定】に合わせて直した。
- 仕様書を commit `1b5369e7879e4164e01c9dfe02a7a27fce364314` にした。
- Issue #105 に紐付いた branch を GraphQL の `createLinkedBranch` で基点 `585d29a` に作り、そこへ fast-forward で push した（force 無し）。
- PR #117 を作った（base `develop`、本文の先頭は `Closes #105`）。

### 確認できた事実

- 仕様本文の固定 SHA は `1b5369e7879e4164e01c9dfe02a7a27fce364314`。この引継ぎを足す commit は、引継ぎ文書だけを変える。
- PR #117 の作成の直後の読取りで、`state: OPEN`、`headRefOid` は `1b5369e`、`mergeable` は `UNKNOWN` だった。
- Issue #105 の `linkedBranches` に `docs/105-github-use-spec` がある。同じ読取りで `closedByPullRequestsReferences` は空だった。repository の既定 branch は `main` で、PR の base は `develop` である。空である理由は確かめていない。
- #100 の仕様書 `docs/specs/github-credential-registration.md` は、`4d8b6de`・`72afc2a6cd190fbe5284690d2a897a68c79e4e19`・`develop` の `0ab2d5d92ca344707c5a59c65c941515d960fe63`（PR #115 の merge）の間で差分が無い。remote の branch `docs/100-github-credential-spec` は、読んだ時点で無かった。
- `develop` は `585d29a` から `0ab2d5d` へ 3 commit 進んでいる（#101・#99・#100 の仕様書）。この PR のファイルと重なる変更は無い。取込み（merge・rebase）はしていない。

### 変更ファイル

- `docs/specs/github-credential-use.md`（新規）
- `docs/handoff-105-github-use-spec.md`（新規。この文書）

### 検証

- 実施: 仕様本文の機械検査（表の列の数、末尾の空白、`git diff --cached --check`、UQ・F の記号の参照、古い版への参照の grep）。#100 の仕様書の 3 つの commit の間の差分の照合。
- 未実施: build・test の実行（仕様書だけの変更）。試験の期待 GU-01〜GU-35 の実行。GitHub の実際の挙動の実証（1 件も行っていない）。GitHub の公式資料の読み直し（公式資料に基づく記述は #100 第 2 版の引用である）。#100 第 2 版の全文の通読（読んだのは 4.1・5.1・6 章・7.3・9 章・10 章）。現行の gh の部分失敗の時の挙動の確認。GitHub の画面での Markdown の表示の確認。
- #89 第 12 版の共通受渡しの照合を割り当てた子の実行は、完了の報告を返す前に親の推論セッションが切り替わった。4 章の【#89】の記述は、親が `41a857d8b74583b1d1c8021ad7c963fcd636695f` の該当の節を読んで書いた物で、子による独立の照合の結果は反映していない。
- 行っていない事: Actions の実行、実秘密の読み出し、実際の認可、GitHub への release・repository の作成。

### 残作業・阻害要因

- Sam の仕様レビューと承認（Issue #105 の E3）は未達である。
- Sam の判断が要る点は、仕様書 10 章の UQ-1〜UQ-11。主な物は UQ-1（owner から `targetKey` を作る変換の場所。`targetBinding` への欄の追加は #89 の I/F の変更になる）、UQ-6（更新した token を保存し直す I/F）、UQ-7（部分失敗の時の release の後始末）、UQ-8（終了 code 4 の意味の書き換え）。
- Board への提出の報告は、この commit の push の後に送る。送信の結果はこの文書に書いていない。
- PR #117 の merge 可否（`mergeable`）は、作成の直後は `UNKNOWN` だった。

### 次に再開する手順

1. `gh pr view 117 --repo agent-hand/superbash --json state,mergeable,headRefOid,reviews,comments` で、PR の状態とレビューを読む。
2. Sam のレビューの指摘があれば、worktree `repo/spec-105` で `docs/specs/github-credential-use.md` を直し、冒頭の「状態」の版を上げ、新しい固定 SHA を PR の本文とこの文書に書く。
3. UQ が決まった時は、10 章の行を消さずに【決定】として書き換え、5 章・8 章の該当の節を合わせる。
4. `develop` との衝突が出た時だけ取り込む。今の時点では重なるファイルは無い。
