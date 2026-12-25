# 引継ぎ: 接続単位の toolset 実行（#34 SB-EXEC-A）

- 対象: agent-hand/superbash、Issue #34（親）・#36・#35・#38・#53（子）
- 統合 branch: `feature/sb-exec-direct`（基点 `develop` 3cb3cd473ca290f67d475a571b2db7449663515c、PR 先 `develop`）
- worktree: `.scratch/sb34/wt`（作業 dir `/Users/koube/work/mcp-tools/superbash` の下）
- 契約の正本: `docs/exec-contract.md`、型: `packages/superbash/src/prepared.rs`

## 1. 状態（2026-12-26。タスク 1「共通契約を固定」の案を提出した時点）

### 実施内容

- #34・#35・#36・#38・#53 の本文、現行の `modes.rs`・`generate.rs`・`mcp/exec.rs`・`mcp/http.rs`・`mcp/server.rs`・wrapper、rmcp 3.11.0 の source、`docs/toolset-manifest.md`・`docs/monorepo-plan.md`・`superbash.schema.json`、Bantou #186 の本文を読んだ。
- 契約文書 `docs/exec-contract.md` を書いた（接続 URL、request ごとの解決、定義から本体を解く規則、準備・実行・接続・CLI の責務、書き込みの範囲、順序）。
- 共通の型 `packages/superbash/src/prepared.rs` を足した（`REPO_QUERY`・`ToolsetRef`・`PreparedToolset`・`Prepare`）。`lib.rs` に `pub mod prepared;` を 1 行足した。
- Sam の訂正（接続 URL が指すのは `.superbash.json` を持つ利用側 repo で、toolset 本体はその定義から解く）を契約 1 章・3 章に入れた。

### 確認できた事実

- 現行の `.superbash.json` の schema は tool の要素が `name,entry,module,sandbox,sha,commands` で `additionalProperties: false`。別 repo・repo の中の subdir の本体を指す項目は無い（`sha` は同じ repo の commit）。Bantou #186 の本文は「参照先」を定義に置くとするが、項目名は書いていない。
- rmcp 3.11.0 の `tower.rs` は request の `http::request::Parts` を extensions に入れる。handler からの読み取りは実装で未確認（#38 で確かめる）。
- 現行の `Runner` は `npx --yes --package=<tarball>` で起動し、`Runner::new(npm, tarball, runs_dir)` の形。`Sandbox::new` は `config.tools` を使う（そのため `PreparedToolset` は `config: ToolConfig` を持つ）。

### 変更ファイル

- `docs/exec-contract.md`（新規）
- `docs/handoff-exec.md`（新規。この file）
- `packages/superbash/src/prepared.rs`（新規）
- `packages/superbash/src/lib.rs`（1 行）

### 検証

- 実施（macOS、`packages/superbash` で）: `cargo fmt --check` 終了 0、`cargo check --all-targets` 終了 0、`cargo clippy --lib -- -D warnings` 終了 0、`cargo test` は全 target で失敗 0（lib 72 件。うち `prepared` の 2 件が新規。ignored は `fetch_sha` 1 件・`wire` 1 件で元から）。
- 未実施: `cargo clippy --all-targets`、Linux での試験、protocol 版ごとの実測（どの版も対応済みと書いていない）、契約の中身の実装（準備・直接実行・接続の振り分け・CLI の廃止はどれも未実装）。

### 残作業・阻害要因

- **U1（Sam の判断待ち）**: 別 repo・subdir（`packages/commands`）にある toolset 本体を定義からどう指すか。現行 schema に項目が無い。決まるまで #36 は「利用側 repo の snapshot の `tools/<name>/`」と「同じ repo の `sha`」の 2 つだけを対象にする（契約 3 章）。
- 契約は親の案。Sam の承認は未取得。
- 子 #36・#35・#38・#53 は未着手（開始は Sam の別指示。他 session への依頼はしていない）。
- #34 の終了条件 1〜4 はどれも未達（1 は案の提出まで）。

### 再開の手順

1. `mcp__agent-messenger__check_messages` で Sam の返事（契約の承認、U1 の決定、子の開始指示）を読む。
2. `git -C .scratch/sb34/wt fetch origin && git -C .scratch/sb34/wt status -sb` で branch の状態を取り直す。
3. U1 が決まったら `docs/exec-contract.md` 3 章と、必要なら `superbash.schema.json`・`docs/toolset-manifest.md` を直す（schema を変えるのは親だけ）。
4. 子の開始指示が出たら、統合 branch の SHA と契約を各子 Issue に渡す。子の PR 先は `feature/sb-exec-direct`。
5. 子の PR が揃ったら合流（`modes.rs` の接合は親）→ 実接合・回帰・cold/warm の計測（#34 のタスク 3）。

## 2. 状態（2026-12-26 07:30 JST 頃。#35・#38 を親へ合流した時点。1 章は古い状態）

1 章の「U1（Sam の判断待ち）」「子は未着手」「契約は未承認」は古い。最新はこの章。

- 対象 branch: `feature/sb-exec-direct`（親。worktree は `.scratch/sb34/wt`）。子の作業 worktree は `.scratch/sb53/wt`。

### 実施内容

- PR #59（#35、`feature/sb-exec-runner`）: 子 branch に整形だけの commit d5cc591 を足し、親へ merge した（merge commit 4d42d17）。
- PR #61（#38、`feature/sb-exec-connection`）: 子 branch に親 4d42d17 を merge（16d7403）し、修正 commit 7088a8f を足して、親へ merge した（merge commit 080b526）。7088a8f の中身は cargo fmt の整形、`src/mcp/http.rs` の clippy `collapsible_if`（挙動は変えない）、`tests/connection.rs` の `RunnerFactory` を `Runner::new(p.clone(), runs.clone())` へ合わせる修正の 3 種だけ。
- #35 と PR #59 の Development link を GraphQL の `addCloseIssueReferences` で作った（base が default branch でないので本文の `Closes #35` は link にならなかった）。#38 と PR #61 は先に link 済みだった。
- #35・#38 を comment 付きで手で閉じた（Sam 許可済み。base が default branch でないので自動では閉じない）。
- `docs/exec-contract.md` 3 章の旧 U1 を、Sam の 2026-12-26 の決定（利用側 root の `.superbash.json` は参照の一覧だけ。`toolset[]` の要素は `name`・`source`・`path`）に書き換えた。

### 確認できた事実

- readback: #35 は CLOSED（COMPLETED）で `closedByPullRequestsReferences` に PR #59（MERGED）、#38 は CLOSED（COMPLETED）で PR #61（MERGED）。#34・#36・#53 は OPEN。
- PR #60（#53、`feature/sb-exec-cli`、head e242498）は OPEN のまま。PR #59 と合わせると `src/main.rs:41` が compile の誤りになる（`main::serve` が旧引数の `Runner::new` で空の Runner を作るため）。実物の `Prepare`（#36）が無いと最終形にできない。
- `origin/feature/sb-exec-prepare` は 82d0642 のままで、#36 の commit は見えていない（この時点）。#36 の担当は Sam によると「203 A mctzc8j0（jai-203-sam）」。
- 現行 `superbash.schema.json` の tool の要素は `name,entry,module,sandbox,sha,commands`（`additionalProperties: false`）で、`source`・`path` は無い。
- 供給側 `packages/commands/.manifest/toolconfig.json` は `tools` が name を key にした object（4 件）、`commands[]` が `tool` を持つ形。dist は `packages/commands/tools/<name>/dist/` に commit 済み。

### 変更ファイル

- 親へ入った物（PR #59・#61 経由）: 各 PR の変更に加えて、整形（`src/mcp/server.rs`・`tests/connection.rs`・`tests/exec_runner.rs`・`tests/exec_runner_path.rs`）、`src/mcp/http.rs`（collapsible_if）、`tests/connection.rs`（RunnerFactory）。
- この commit: `docs/exec-contract.md`（3 章）、`docs/handoff-exec.md`（この章）。

### 検証

- 実施（macOS、`packages/superbash`、親 080b526 と同じ tree の試し merge で）: `cargo fmt --check` 終了 0、`cargo clippy --all-targets --locked -- -D warnings` 終了 0、`cargo test --locked` 通過 181・失敗 0・ignored 2。
- CI: PR #59（d5cc591）・PR #61（7088a8f）とも cargo・linux・linux-arm64・linux-x64・sandbox-linux-x64 は pass、macos・darwin-arm64・darwin-x64・sandbox-darwin-arm64 は merge の時点で pending（結果は未確認）。親 branch の push の CI（dist・commands）は 4d42d17・080b526 とも queued で、結果は未確認。
- 未実施: 親 080b526 そのものでの試験のやり直し（tree が同じなので省いた）、手元での Linux の試験、protocol 版ごとの実測、cold/warm の計測、doc の commit に対する試験（doc だけ）。

### 残作業・阻害要因

- #36（実物の `Prepare`）が未着。#53（PR #60）は #36 の実配線と同時に親へ入れる（Sam 指示。仮の Prepare・空の Runner は入れない）。
- `superbash.schema.json` と `docs/toolset-manifest.md` は参照の形（`name`・`source`・`path`）にまだ直していない。#36 の実 schema に合わせて親が直す（#36 側へ重ねて頼まない）。
- `docs/exec-contract.md` の 3.1〜3.3（snapshot の時点、`FetchedToolset`、key の「SHA を含む」）は参照の形に照らした見直しをしていない。`docs/monorepo-plan.md` 9 章 1 も「未決」の記述のまま。
- 親の合流（`modes.rs` の接合）、実接合・回帰・cold/warm の計測、親の PR（→ `develop`）は未着手。#34 の終了条件は未達。
- 使い捨ての worktree が残っている: `.scratch/sb53/mergecheck`・`.scratch/sb53/mergecheck-b`・`.scratch/sb53/pr61`（どれも detached、push 済みの物以外に残す物は無い）。

### 再開の手順

1. `mcp__agent-messenger__check_messages` で Sam の指示を読む。
2. `git -C .scratch/sb34/wt fetch origin '+refs/heads/feature/sb-exec-*:refs/remotes/origin/feature/sb-exec-*'` の後、`origin/feature/sb-exec-prepare` と `gh pr list --base feature/sb-exec-direct` で #36 の PR の有無を見る。
3. #36 の PR が来たら、親・#36・PR #60 を使い捨ての worktree で試し merge し、`main::serve` を `ConnectionServer` + `RunnerFactory`（`Runner::new(p.clone(), runs_dir)`）+ 実物の `Prepare` で配線する。fmt・clippy（`--all-targets`）・全試験を通してから親へ入れる。
4. #36 の実 schema に合わせて `superbash.schema.json`・`docs/toolset-manifest.md`・契約 3.1〜3.3 を直す。
5. 親 branch の CI（080b526 以降）の結果と、PR #59・#61 の macos 系の結果を読む。
