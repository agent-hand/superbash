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
