# 引継ぎ（全般）

作業別の引継ぎは `docs/handoff-*.md` にある。この文書は、作業別の文書を持たない作業の引継ぎを新しい順に追記する。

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
