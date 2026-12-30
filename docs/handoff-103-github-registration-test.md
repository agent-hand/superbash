# 引継ぎ: #103 GitHub App の認可登録の独立試験

- worktree: `repo/test-103`、branch: `test/103-github-registration`、基点: `0ab2d5d`
- 仕様: `docs/specs/github-credential-registration.md`（#100）。Issue #103 の comment にある仕様の固定 SHA は `4d8b6de`（PR #115）
- 状態: **未完了**（draft PR #130 を出した。Sam のレビューは受けていない。develop へは merge していない）

## 最新状態（2026-12-31、draft PR #130 を出し、Development を紐付けた後）

### 経緯

- Board の指示 `bb-368t8b`（2026-12-30T17:01Z、from は `sam-http`）で、前の担当（`ipagpl0c`）から引き継いだ。受領は返信済み。
- 引き継いだ時点の worktree は、HEAD `0ab2d5d`、未追跡の 3 file（`packages/commands/tests/github-register-cli.test.js`・`github-register.test.js`・`helpers/github-register.js`）だけで、追跡済みの file の差分は無かった。新しい worktree・branch は作らず、reset・stash・clean はしていない。
- agent-messenger の名前を `SB-103-github-registration-test`、summary を `#103 test/103-github-registration repo/test-103` にした。

### 実施内容

変更は `packages/commands/tests/` の 7 file だけ。製品の code は変えていない。

- 前の担当の 3 file（登録の試験 45 件）は、内容を変えずに commit した。
- 葉の一覧の期待値に `github credential register` を足した。
  - `tests/exitcodes.test.js`: `TOOLS_OF` に 1 行（使う道具は無し。#46 の manifest の終了 code は 0 と 2 だけで、道具の名前を挙げない）。
  - `tests/publish.test.js`: `NAMES`、試験の名前の「葉は 7 つ」、github の木に `['credential', ['register']]`。
  - `tests/spec.test.js`: 葉の並びの名前の一覧に 1 行。
- `tests/static.test.js`: 公式の GitHub の固定 URL の狭い例外を足した。
  - 許すのは、`src/github/lib/register.ts` の `GITHUB_ENDPOINTS` の定義の 1 行と、`tools/github/dist/cli.mjs`・`tools/github/dist/main.mjs` に写った各 1 行。文字列が完全に同じ行だけで、file ごとに 1 回まで。
  - 規則の正規表現 7 つは変えていない（試験の関数の外の `DESTINATION_FORBIDDEN` へ移しただけ）。
  - 足した試験は 2 件。「3 つの file にちょうど 1 回ずつある」（`src/github/lib/register.ts` が無い時は skip）と、「照合の目」（他の file、形の違う行、2 回目には例外が効かない事を合成の文字列で確かめる）。
  - #46 が `GITHUB_ENDPOINTS` の行の書き方を 1 文字でも変えると、この試験は失敗する。その時は #46 の担当と調整して、ここの期待値の 1 行を合わせる。
- commit `7ee3a093cc00cd7008abe6c245d7208d9918e694`（試験の 7 file）を push し、`develop` 向けの draft PR #130 を作った。本文に `Closes #103` を書いた。
- `Closes #103` だけでは `closingIssuesReferences` が空だったので、GraphQL の `addCloseIssueReferences`（issueId は #103、pullRequestIds は #130）を実行した。
- この引継ぎ文書を足す commit で、PR #130 の head は `7ee3a09` より進む。差は `docs/` のこの 1 file だけ。**試験の固定 SHA は `7ee3a09` のまま**。

### 検証の結果（手元。node v24.16.0、`packages/commands` で `node --test`）

| 対象 | 件数 | 成功 | 失敗 | skip |
| --- | --- | --- | --- | --- |
| 合成（#46 の `d968441` の tree + この branch の `tests/`） | 184 | 183 | 0 | 1 |
| 合成のうち登録の試験 2 file | 45 | 45 | 0 | 0 |
| 合成のうち変更した 4 file（static・exitcodes・publish・spec） | 45 | 45 | 0 | 0 |
| この branch 単体（基点 `0ab2d5d` の製品） | 184 | 134 | 48 | 2 |

- 合成は、`git archive d968441` を repo の外の `.scratch/t103/combined-d968441` へ展開し、この branch の `tests/` を重ねて実行した。`node_modules` は #46 の worktree の物を参照した。実行した `tests/` と commit した `tests/` は `diff -r` で差が無かった。
- #46 の引継ぎ文書にある 5 件の失敗（葉の一覧の 4 件と static の 1 件）は、合成では 0 件だった。
- この branch 単体の 48 件の失敗は、登録の試験 45 件（製品に登録の葉が無い）と葉の一覧の 3 件。skip 2 件のうち 1 件は「ちょうど 1 回ずつ」の試験。
- Development の読み戻し: PR #130 の `closingIssuesReferences` に #103、Issue #103 の `closedByPullRequestsReferences` に #130（OPEN・draft・head `7ee3a09`）。
- PR #128 の head `26be93a` と `d968441` の差は `docs/handoff-46-github-registration.md` だけである事を確かめた。
- 実行の log は repo の外の `.scratch/t103/combined-run.log` と `.scratch/t103/base-run.log`。

### 未実施・未検証

- Sam のレビュー（Issue #103 の E4）。
- CI の結果。`gh pr checks 130` は checks の報告なしだった。Actions は手で起動していない。
- repo の既定の branch は `main` で、PR #130 の base は `develop`。merge の時に Issue #103 が自動で閉じるかは確かめていない。
- 公式の GitHub への実通信・実認可。試験は合成の GitHub だけを使う。
- N05（既にインストール済み）は step の列が未確定（GQ-8）で、J01〜J03 で代えている。
- 登録の試験 45 件と仕様の 8 章の ID の対応は、試験の file の先頭の comment と試験の名前を読んで確かめた範囲。ID ごとの対応表は作っていない。
- Issue #103 の本文の checkbox（T1〜T4・E1〜E4）は更新していない。
- `d968441` より後に #46 の製品の code が変わった時の合成。
- Board の返信（Sam のレビューの結果）と、#46 の担当（`7pjvtqdl`）の返信は、この追記の時点で受け取っていない。

### 報告の送信（2026-12-31、上の節の commit `53b394f` の後）

- Board（`bantou-board`）へ、指示 `bb-368t8b` の reply として結果の報告と Sam のレビューの依頼を送った（送信の結果は「Message sent」。既読は確かめていない）。報告に書いた PR の head は `53b394f`。
- #46 の担当（`7pjvtqdl`、`SB-46-github-registration`）へ、試験の固定 SHA `7ee3a09` と 2 つの接点（`GITHUB_ENDPOINTS` の完全に同じ 1 行、葉の一覧）を送った（同じく「Message sent」まで）。#46 の worktree・branch には触れていない。
- この節を足す commit で、PR #130 の head は `53b394f` からさらに進む。差は `docs/` のこの file だけ。最新の head は `git log` と `gh pr view 130` で確かめる。この commit の後に、新しい head を Board へ 1 通だけ知らせる予定（この文書の時点では未送信）。

### 再開の手順

1. `cd repo/test-103 && git status --short --branch && git log --oneline -3` で、branch と、`7ee3a09` とこの文書の commit を確かめる。
2. `gh pr view 130 --repo agent-hand/superbash --json state,isDraft,headRefOid,closingIssuesReferences` で PR の状態を確かめる。
3. agent-messenger の `check_messages` で Board の続報（Sam のレビューの結果）と #46 の担当の連絡を読む。
4. 合成を再現する時: #46 の対象の commit を `git archive` で repo の外へ展開し、この branch の `packages/commands/tests/` を重ね、`node_modules` を用意して `node --test` を実行する。`d968441` では 184 件中 183 成功・1 skip になる。
5. #46 が `GITHUB_ENDPOINTS` の行や葉の一覧を変えた時は、この branch の期待値だけを合わせる。製品の code は変えない。期待値を緩めない。
6. Sam の承認の後、試験の固定 SHA `7ee3a09` を #46 へ渡した事を Issue #103 に残し、checkbox を更新する。
