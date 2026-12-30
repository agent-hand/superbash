# 引継ぎ（全般）

作業別の引継ぎは `docs/handoff-*.md` にある。この文書は、作業別の文書を持たない作業の引継ぎを新しい順に追記する。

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
