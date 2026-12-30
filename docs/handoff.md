# 引継ぎ（全般）

作業別の引継ぎは `docs/handoff-*.md` にある。この文書は、作業別の文書を持たない作業の引継ぎを新しい順に追記する。

## 2026-12-30 #84 tools_list 詳細仕様書の草案（Sam のレビュー待ち。未承認）

状態: 未完了。S01〜S04 の成果を提出した段階で、S05（Sam のレビューと承認、承認済み SHA の固定）は未実施。対象 branch は `docs/84-tools-list-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-84`、PR は #87（`develop` 宛、OPEN）。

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
