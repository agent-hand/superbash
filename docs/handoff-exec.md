# 引継ぎ: 接続単位の toolset 実行（#34 SB-EXEC-A）

> 注（#74、2026-12-28）: この文書にある CI・`gh pr checks`・GitHub Actions の log・artifact の案内（「再開の手順」を含む）は #74 より前の物。GitHub Actions は廃止済みで、現行の検証は repo の root の `docs/verification.md` に従う。日付の付いた過去の実行結果はそのまま残している。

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

## 3. 状態（2026-12-26 08:10 JST 頃。#36・#53 を親へ合流した時点。1・2 章は古い状態）

- 対象: Issue #34（親）。branch `feature/sb-exec-direct`、worktree `.scratch/sb34/wt`。
- 親の先頭は bf58426（PR #60 の merge commit）。OPEN は #34 だけ。

### 実施内容

- PR #62（#36、`feature/sb-exec-prepare`、head 3288438）を親へ merge した（merge commit c4b51cf、2026-12-25T22:54:54Z）。#36 は base が既定の branch でないため自動では閉じず、comment を付けて手で Close した。
- `feature/sb-exec-cli`（#53）へ親を取り込み、競合を解消して `main::serve` を `ConnectionServer`・`NpmPrepare`・sandbox へ配線した（1872f7c・588367a・62e6b3b）。62e6b3b を push した。
- PR #60（head 62e6b3b）は 2026-12-25T23:02:40Z に親へ merge 済み（bf58426、mergedBy は tamamushi）。#53 は CLOSED（閉じた経路は確かめていない）。
- registry-e2e・npx-smoke の手元での実走と、cold/warm の計測（git の取得と実行 dir の再利用を分けた版 `.scratch/sb53/bench/coldwarm2.mjs`）を行った。

### 確認できた事実

- bf58426 と、検証した 62e6b3b の tree は 同一（`git diff --quiet 62e6b3b bf58426`）。
- 62e6b3b の `main.rs` は `modes` を呼ばない。ただし `modes.rs`・`manifest.rs` は lib に残り、`tests/bin/fixture_server.rs`（`modes::mcp`）・`tests/install.rs`・`tests/box.rs`（`modes::install`）・`tests/wire.rs`（`modes::prepare`）が使っている。`superbash.schema.json` を参照の形で置き換えると、この旧経路の試験と食い違う。
- 計測（macOS、62e6b3b の release binary、取得元は `insteadOf` で local の dir に向けた fixture。実 network は通らない。fixture の tool は依存を持たないので `node_modules` の再利用は測っていない）:
  - cold（process の初回）: 起動 160ms、`initialize` 20ms、`tools/list` 696ms。この間の子 process は git 10 回 497ms（2 repo それぞれ `init`・`fetch --depth=1`・`rev-parse`・`cat-file`・`archive`）と `npm config get` 1 回 97ms。`tools/call` 5 回は 53〜55ms。
  - 同じ process の warm: `initialize` 1ms、`tools/list` 1ms、子 process 0。`tools/call` は 51〜53ms。
  - 同じ process で取得元の dir を退避した後: `tools/list` 0ms、`tools/call` 52〜58ms、git・npm・npx の起動 0。準備済みの呼び出しは取得元に依らない（tool 自身の network 利用は別）。
  - 新しい process の warm: 起動 119ms、`tools/list` 737ms。git 10 回 538ms と `npm config get` 1 回 94ms が再び走る。`tools/call` は 57〜91ms。
  - どの区間も npx の起動は 0、`tools/call` の間の git・npm の起動も 0。
  - 原因: 新しい process の warm が cold とほぼ同じなのは、契約 3.1（process がその指定を初めて解いた時に snapshot を取る。再起動後は新しい snapshot）のとおり git の取得をやり直すため。`tools/list` の 7 割強が git の子 process の時間。Sam の 2026-12-25T22:53Z の判断で、process をまたぐ取得の省略はしない。
  - 実行 dir は 2 つの process の後も `npm-cache/_superbash/consumer-1.0.0-exec-ed5a5451b75b5283` の 1 つだけ（key が同じなら同じ dir）。新しい process がこの dir の生成を省いた時間は、単独では測っていない。

### 変更ファイル

- 親へ入った物: PR #62・PR #60 の変更（`src/main.rs` の配線、`tests/sandbox_repo.rs`、`scripts/npx-smoke.mjs`・`scripts/registry-e2e.mjs` ほか）。
- この commit: `docs/handoff-exec.md`（この章）だけ。
- repo の外・追跡外: `.scratch/sb53/bench/coldwarm2.mjs`、`/tmp/sb-c-bench2`・`/tmp/sb-c-e2e`・`/tmp/sb-60-smoke`・`/tmp/sb-verdaccio-tool`。

### 検証

- 実施（macOS、62e6b3b、`packages/superbash`）: `cargo fmt --check` 終了 0、`cargo clippy --all-targets --locked -- -D warnings` 終了 0、`cargo test --locked` 通過 196・失敗 0・ignored 2。
- 実施（62e6b3b の release binary）: `scripts/registry-e2e.mjs`（verdaccio 6.11.3、127.0.0.1:4873）は log の末尾が `OK: registry-e2e`、`scripts/npx-smoke.mjs` は `OK: npx-smoke`。どちらも `?repo=acme%40consumer` で initialize・tools/list・tools/call を通した。
- CI（bf58426、この章を書いた時点）: cargo・linux・linux-arm64・linux-x64・sandbox-linux-x64 は success。macos・darwin-arm64・darwin-x64・sandbox-darwin-arm64 は queued で結果は未確認。push の workflow（dist・commands）も 080b526 以降すべて queued で結果は未確認。
- 未実施: bf58426 そのものでの手元の試験のやり直し、手元での Linux の試験、protocol 版ごとの実測、依存を持つ tool での `node_modules` の再利用の計測、実 network 越しの取得時間の計測、この doc の commit に対する試験（doc だけ）。

### 残作業・阻害要因

- macOS 系 4 件の CI と push の workflow の結果待ち。#34 の受入はその後。
- `superbash.schema.json`・`docs/toolset-manifest.md` は参照の形（`name`・`source`・`path`）にまだ直していない。旧経路（`modes`・`manifest`）と試験を残すか消すかを先に決める必要がある（Sam に確認する）。
- `docs/exec-contract.md` 3.1〜3.3 と `docs/monorepo-plan.md` 9 章 1 の見直しは未着手。
- 親の PR（→ `develop`）と正式の配布は行わない（Sam の 2026-12-25T22:53Z の指示）。#34 は OPEN のまま。
- バックグラウンドの `gh pr checks 60 --watch`（実行 ID 1798235836194-28960-183、process group 24290）が残っている。別の実行主体のジョブとして終了を断られたので触っていない。
- 使い捨ての worktree が残っている: `.scratch/sb53/mergecheck`・`mergecheck-b`・`mergecheck-c`・`old-v050`・`pr59`・`pr61`（どれも detached）と `.scratch/sb53/wt`（`feature/sb-exec-cli`、62e6b3b、merge 済み）。

### 再開の手順

1. `mcp__agent-messenger__check_messages` で Sam の指示を読む。
2. `gh run list --branch feature/sb-exec-direct --limit 8` と、親の先頭の commit の run の job で macOS 系の結果を読む。fail があれば log を読んで直す。
3. 旧経路（`modes`・`manifest`）の扱いについて Sam の判断を受けてから、schema・`docs/toolset-manifest.md`・契約 3.1〜3.3 を直す。
4. #34 の Close と親の PR は Sam の指示を待つ。

## 旧経路の削除（#34 第 2 のまとまり）: 2026-12-25T23:42Z 時点

この節が最新。上の「再開の手順」の 3 は、下の内容で置き換わる（旧経路は Sam の判断を受けて削った）。

### 状態

- 作業 branch `feature/sb-exec-legacy-removal`（worktree `.scratch/sb34/wt`）。基点は親 `feature/sb-exec-direct` の `ae41022`（PR #63 の merge commit）。
- local commit だけで、**push していない**。PR も作っていない。
  - `7cdbe84` 旧利用側の詳細 schema の型と専用の試験・fixture を削る
  - `d2df171` 取得層から旧 CLI 入力専用の SHA 経路と local 定義 file の受付を削る
  - `a520ae2` 廃止済みの only-install の分岐と専用の試験を削る
  - この節と `docs/exec-contract.md`・`docs/monorepo-plan.md` の整合を入れた commit（この追記と同じ commit）
- `ae41022` との差（文書の commit の前）: 130 file、+188 / -7571。削除 115、変更 15。

### 削った物

- `packages/superbash/src/modes.rs`・`src/install.rs`。
- `tests/install.rs`・`tests/manifest_wrapper.rs`・`tests/superbash_json.rs`・`tests/wire.rs`・`tests/support/schema-check.mjs`、`tests/fixtures/superbash-json/` の下（valid・invalid・expected）。
- `src/fetch.rs` の `fetch_local`・`fetch_tool_at`・`commit_root` と、その専用の補助、`FetchedToolset` の `source`・`manifest`。
- `src/generate.rs` の only-install の分岐。

### 残した物（旧専用ではない、または試験が使っている）

- `fetch_repo_snapshot`・`snapshot_subdir`・`tool_dir`（`src/prepare.rs`・`src/generate.rs` が使う）。
- `fetch_toolset`・`resolve_toolset`・`generate`・`AllowCmd`: 本体の接続の経路（`src/main.rs` の `serve` → `NpmPrepare`）は `fetch_toolset`・`generate` を呼ばない。使っているのは `tests/bin/fixture_server.rs` と回帰試験（`toolset`・`cachefix`・`box`・`wrapper`・`nested`・`sandbox`・`gitfix`・`fetch_sha`・`generate_manifest`）。`AllowCmd` は `prepare.rs` が `AllowCmd::All` で使う。
- `tests/cli_args.rs`: 旧 option を拒む事の試験なので残す。

### 検証（この worktree、`packages/superbash/` で実行）

- `cargo fmt --check`: 通過。
- `cargo clippy --all-targets --locked -- -D warnings`: 通過。
- `cargo test --locked`: 23 target、165 件成功、失敗 0、ignored 1（`a520ae2` に `docs/exec-contract.md` の 1 行の変更だけを載せた状態で実行）。

### 未実施・未確認

- 親の CI（`commands`・`dist`）は `ae41022` で queued のままで、結果を読めていない。
- 作業 branch の push・PR・CI。
- 回帰 fixture（`fixture_server` と上の回帰試験）を接続 URL（`?repo=`）の経路へ移す事。移せば `fetch_toolset`・`generate`・`AllowCmd` の選択も削れる見込みだが、試していない。
- `superbash.schema.json`・`docs/toolset-manifest.md`・README は A の担当（Sam 2026-12-25T23:35Z の指示）で、触っていない。`docs/superbash-design.md` の only-install の記述も直していない。
- 実機での接続の実走は、この削除の後にはやり直していない。

### 再開の手順

1. `mcp__agent-messenger__check_messages` で Sam の指示を読む。
2. `cd .scratch/sb34/wt && git log --oneline ae41022..HEAD && git status -s` で local commit と未 commit を確かめる。
3. Sam の指示を受けて `git push -u origin feature/sb-exec-legacy-removal` し、親 `feature/sb-exec-direct` 向けの PR を作る。CI の結果を読む。
4. `gh run list --branch feature/sb-exec-direct --limit 8` で親の `ae41022` の結果を読む。fail があれば log を読む。
5. 回帰 fixture の移行をやるかは Sam に確かめる。

### 追記: 2026-12-25T23:42Z

- 上の内容を `sam-http` に agent-messenger で報告済み。push・PR の可否と、回帰 fixture の `?repo=` 経路への移行を #34 でやるかを質問して、返信待ち。返信を読むまで push しない。

## 回帰試験の移行と残りの旧 API の削除（#34 第 2 のまとまりの続き）: 2026-12-26T00:12Z 時点

下の「文書の注記と npm_spec の削除」の節が最新（この節の「未実施・未確認」「再開の手順」は古い状態）。上の「旧経路の削除」の節の「残した物」「未実施・未確認」「再開の手順」は、下の内容で置き換わる（古い状態）。

### 状態

- 作業 branch `feature/sb-exec-legacy-removal`（worktree `.scratch/sb34/wt`）。PR #64（→ `feature/sb-exec-direct`）は OPEN。
- PR #64 の head `18e49f3` の後に積んだ commit（この追記の commit の前の先頭は `5861f0d`）:
  - `77a671f` superbash: 試験の harness を本体 binary と ?repo= の経路に替える (#34)
  - `80b1488` test(superbash): wrapper・nested・sandbox・box の試験を prepare_sources の実行 dir と node 直起動へ移す (#34)
  - `240cb49` test(superbash): toolset・generate_manifest の生成 helper を generate_exec_dir へ移す (#34)
  - `201d6f9` test(superbash): cachefix の生成 helper と同時生成の試験を generate_exec_dir へ移す (#34)
  - `bcb4aff` test(superbash): toolset の依存の試験を generate_exec_dir へ移す (#34)
  - `e46fc72` test(superbash): 使われていない試験用 fixture-server を削る (#34)
  - `c11daa8` superbash: 旧取得 fetch_toolset と旧生成 generate、専用の試験と flate2 を削る (#34)
  - `2acc460` superbash: 振り分けの link 名の分岐と、使われていない Npm::pack を削る (#34)
  - `7af8cdc` docs: 振り分けの file の選び方を第 1 引数だけに合わせる (#34)
  - `5861f0d` superbash: 本体が使わない AllowCmd と、範囲を絞る専用の試験を削る (#34)
- `ae41022` との差（この追記の commit の前）: 144 files changed, 481 insertions(+), 8719 deletions(-)。

### 実施内容

- 回帰試験を旧生成 `generate`・旧取得 `fetch_toolset` から、本体の経路（本体 binary と `?repo=`、`prepare_sources` の実行 dir と node 直起動、`generate_exec_dir`）へ移した。
- 試験用の `fixture-server`、`fetch_toolset`・`resolve_toolset`・`generate`・`FetchedToolset`、専用の試験（`fetch_sha`・`gitfix` の該当分）と依存 `flate2` を削った。
- 振り分けの file（`wrapper/dispatch.mjs`）の link 名の分岐を削り、link 名では選ばない事を `tests/box.rs` に足した。`docs/toolset-convention.md` 5.4 を合わせた。
- 呼び手の無い `Npm::pack`（`PackResult`・`parse_pack_json` と unit test）を削った。
- `AllowCmd`（`cli.rs` の型、`GenerateInput.allow`、範囲を絞る専用の試験）を削った。本体は `All` 固定で渡すだけだった。`generate_exec_dir` は定義の全 command を使う。

### 確認できた事実

- `src`・`tests` に `AllowCmd`・`fetch_toolset`・`resolve_toolset`・`FetchedToolset`・`PackResult` の参照は残っていない（grep）。
- `--allow-cmd` などの旧 option を拒む試験（`tests/cli_args.rs`、`cli.rs` の unit test）は残している。

### 検証（`packages/superbash/` で実行、`5861f0d` の状態）

- `cargo fmt --check`: 通過。
- `cargo clippy --all-targets --locked -- -D warnings`: 通過。
- `cargo test --locked --no-fail-fast`: 23 target、151 件成功、失敗 0、ignored 0。

### 未実施・未確認

- この追記の commit の後の CI の結果。
- 削除後の実 HTTP・sandbox・registry での実走。
- `docs/superbash-design.md` の `--only-install`・`--allow-cmd` の記述の修正、`docs/toolset-convention.md` 50 行目付近の `--allow-cmd` の規則の記述の見直し。
- `superbash.schema.json`・`docs/toolset-manifest.md`・README は A の担当（Sam 2026-12-25T23:35Z の指示）で、触っていない。
- PR #64 の merge。#34 は OPEN のまま。

### 再開の手順

1. `mcp__agent-messenger__check_messages` で Sam の指示を読む。
2. `cd .scratch/sb34/wt && git status -s && git rev-list --left-right --count origin/feature/sb-exec-legacy-removal...HEAD` で未 commit と未 push を確かめる。
3. `gh pr checks 64` で CI の結果を読む。fail があれば log を読んで直す。
4. PR #64 の merge と、上の文書の修正をどこでやるかは Sam の指示を待つ。

## 文書の注記と npm_spec の削除（#34 第 2 のまとまりの続き）: 2026-12-26T00:18Z 時点

この節が最新。

### 状態

- 作業 branch `feature/sb-exec-legacy-removal`（worktree `.scratch/sb34/wt`）。PR #64（→ `feature/sb-exec-direct`）は OPEN。
- `5861f0d` の後に積んだ commit（この追記の commit の前の先頭は `9493d5f`）:
- `2e0ad0a` docs: 引継ぎに回帰試験の移行と残りの旧 API の削除を追記 (#34)
  - `a22d8c4` docs: 引継ぎの commit 一覧に抜けていた hash を入れる (#34)
  - `cad4d77` superbash: 呼び手の無い ToolsetSpec::npm_spec を削る (#34)
  - `9493d5f` docs: 設計書と作法に、#34 で廃止・置換した記述の注記を入れる (#34)
- `ae41022` との差（この追記の commit の前）: 145 files changed, 561 insertions(+), 8736 deletions(-)。

### 実施内容

- 呼び手の無い `ToolsetSpec::npm_spec` と、その assert を削った。`ToolsetSpec::Legacy` は `consumer.rs`・`prepared.rs` が旧指定を拒む判定に使うので残した。
- `docs/superbash-design.md`: 冒頭と 2 章の該当節（起動と mode・流れ・toolset の取得・package の生成・実行・only-install の mode）に「現行との差（#34）」の注記を入れ、起動の例 2 か所（7 章・8 章）を引数無しの形に直した。全文の書き直しはしていない（素案の記録として残した）。
- `docs/toolset-convention.md`: 冒頭と 6.6 に同じ注記を入れた。

### 確認できた事実

- PR #65（`feature/sb-exec-spec-docs`、head `fb1612d`）が変える file は `README.md`・`docs/toolset-manifest.md`・`superbash.schema.json`・`packages/superbash/tests/consumer-schema/check.mjs`・`packages/superbash/tests/consumer_schema.rs`。`9493d5f` との 3 方向の `git merge-tree`（基点 `ae41022`）で衝突の印は 0 件。
- PR #65 の本文によると、PR #65 だけを先に入れると `superbash_json` の schema 試験 2 件が親 branch で失敗する。PR #64 の後か同時に入れる。

### 検証（`packages/superbash/` で実行、`9493d5f` の状態）

- `cargo fmt --check`: 通過。
- `cargo clippy --all-targets --locked -- -D warnings`: 通過。
- `cargo test --locked --no-fail-fast`: 23 target、151 件成功、失敗 0、ignored 0。

### 未実施・未確認

- この追記の commit の後の CI の結果。
- PR #64 と PR #65 を合わせた状態での試験（衝突が無い事だけ確かめた）。
- 削除後の実 HTTP・sandbox・registry での実走。
- `docs/superbash-design.md` の 3.5・5 章・9〜11 章、`docs/toolset-convention.md` の 5.3・6.4・6.5・7 章の個々の行は直していない（冒頭の注記で「記録」と示しただけ）。
- `superbash.schema.json`・`docs/toolset-manifest.md`・README は PR #65 の担当で、触っていない。
- PR #64 の merge、develop への merge、配布。#34 は OPEN のまま。

### 再開の手順

1. `mcp__agent-messenger__check_messages` で Sam の指示を読む。
2. `cd .scratch/sb34/wt && git status -s && git ls-remote origin refs/heads/feature/sb-exec-legacy-removal && git rev-parse HEAD` で未 commit と未 push を確かめる（この worktree には remote 追跡 ref `origin/feature/sb-exec-legacy-removal` が無いので `ls-remote` で比べる）。
3. `gh pr checks 64` で CI の結果を読む。fail があれば log を読んで直す。
4. PR #64・PR #65 の merge の順と実走は Sam の指示を待つ。

## PR #64・#65 の親 merge と統合 tree の実走（#34）: 2026-12-26T00:34Z 時点

この節が最新。前の節（2026-12-26T00:18Z 時点）の「この節が最新」と「未実施・未確認」は古い状態を表す。

### 状態

- PR #64（`feature/sb-exec-legacy-removal`、head `dca5f5b`）と PR #65（`feature/sb-exec-spec-docs`、head `fb1612d`）を、この順に親 `feature/sb-exec-direct` へ merge した。merge commit は `0adfc3b`（#64、2026-12-26T00:32:35Z）と `2f53279`（#65、2026-12-26T00:32:46Z）。
- 親の先頭 `2f53279` の tree は、merge の前に検証した統合 tree `ed2fe87`（worktree `.scratch/sb34/int`、detached）と同一（`git diff --quiet ed2fe87 origin/feature/sb-exec-direct` が 0）。
- PR #64 は draft だったので、merge の前に `gh pr ready 64` で解除した。
- この追記は branch `docs/sb34-handoff-merge`（worktree `.scratch/sb34/wt`、親 `2f53279` から作成）にある。親へは PR で入れる。
- develop（`3cb3cd4`）と main（`c61708f`）には触っていない。issue #34 は OPEN のまま。

### 確認できた事実

- PR #65 単独の CI の cargo 失敗は、2 つの job（160354152697・160354160986）とも `superbash_json` の schema 試験 2 件（`schema_accepts_valid_and_rejects_structural_invalid`・`schema_reuses_toolconfig_definitions_and_has_no_named_toolset`）だけだった（job の log を API で取得して確認）。
- merge の時点で、PR #64・#65 の macOS 系 CI は pending だった。

### 検証（統合 tree `ed2fe87`、macOS の手元で実行）

- `cargo fmt --check`・`cargo clippy --all-targets --locked -- -D warnings`: 通過。
- `cargo test --locked --no-fail-fast`: 24 target、153 件成功、失敗 0。
- `cargo build --release --locked`: 成功（`superbash 0.5.0`）。
- `node scripts/npx-smoke.mjs <release binary> <作業 dir>`: `OK: npx-smoke`。
- `node scripts/registry-e2e.mjs <release binary> <作業 dir> <verdaccio>`: `OK: registry-e2e`（verdaccio は 127.0.0.1:4873、終了後に listen が残っていない事を確認）。
- `cargo test --locked --test sandbox` 6 件、`--lib sandbox` 12 件、`--test sandbox_repo` 2 件: 成功。Linux だけの試験は SKIP。

### 未実施・未確認

- 親 `2f53279`・`0adfc3b` の push の CI（`commands`・`dist`）は、追記の時点で queued。結果は未確認。
- Linux での sandbox 実走（手元は macOS だけ）。
- `docs/superbash-design.md` の 3.5・5 章・9〜11 章、`docs/toolset-convention.md` の 5.3・6.4・6.5・7 章の個々の行は直していない（冒頭の注記で「記録」と示しただけ）。
- 親 `feature/sb-exec-direct` から develop への merge、配布、issue #34 の close。
- この追記の PR の merge。

### 再開の手順

1. `mcp__agent-messenger__check_messages` で Sam の指示を読む。
2. `gh run list --branch feature/sb-exec-direct --limit 6` で親 `2f53279` の CI の結果を読む。fail があれば `gh api repos/agent-hand/superbash/actions/jobs/<job>/logs` で log を読んで直す（`gh run view --log-failed` は 1 行しか返さない事があった）。
3. `gh pr list --state open --base feature/sb-exec-direct` でこの追記の PR の状態を読む。
4. develop への merge と #34 の close は Sam の指示を待つ。

## develop 宛 PR #67、文書 PR #68・#69 の親 merge と親の CI（#34）: 2026-12-26T00:47Z 時点

この節が最新。前の節（2026-12-26T00:34Z 時点）の「この節が最新」と「未実施・未確認」は古い状態を表す。

### 状態

- 親 `feature/sb-exec-direct` から develop 宛の PR #67（draft、OPEN）がある。本文の先頭は `Closes #34`。
- issue #34 と PR #67 を GraphQL の `addCloseIssueReferences` で連携した。issue 側（`closedByPullRequestsReferences`、`userLinkedOnly:true`）に `#67 OPEN develop`、PR 側（`closingIssuesReferences`）に `#34 OPEN` を読み戻しで確認した。
- 別担当（jai-203-sam）の文書 PR #68（`feature/sb-exec-design-docs`、head `97cbb7a`）を親へ merge した。merge commit は `ba71edc`（2026-12-26T00:45:17Z）。
- `docs/exec-contract.md` 20 行目（非公開 repo の取得）を、`npm pack github:owner/repo` から現行の host の git での取得へ直した（PR #69、branch `docs/sb34-exec-contract-fetch`、head `15335ca`）。親への merge commit は `70aa0a9`（2026-12-26T00:46:17Z）。
- この追記は branch `docs/sb34-handoff-ready`（worktree `.scratch/sb34/wt`、親 `70aa0a9` から作成）にある。親へは PR で入れる。入れると親の先頭と PR #67 の head はさらに進む（文書だけ）。
- develop と main には触っていない。issue #34 は OPEN のまま。

### 確認できた事実

- `7ee15c5` から `70aa0a9` までの差分は `docs/exec-contract.md`（+1/-1）・`docs/superbash-design.md`・`docs/toolset-convention.md` の 3 file だけ。`docs/` の外の差分は 0（`git diff --name-only 7ee15c51 origin/feature/sb-exec-direct`）。
- PR #68 の変更は文書 2 file だけで、`git diff --check` は出力なし。
- `70aa0a9` の `docs/exec-contract.md` に `npm pack github` は残っていない（grep で 0 件）。

### 検証（CI、親 `7ee15c5` の時点。job の log を API で取得して読んだ）

- `sandbox-linux-x64`: push（job 160370419553）と pull_request（job 160370450541）の 2 job とも success。ubuntu-24.04、bubblewrap 0.9.0。`tests/sandbox.rs` は 6 件成功・失敗 0・ignored 0、log に `superbash: sandbox: bwrap` の出力がある。`--lib sandbox` は 12 件成功。step「sandbox の test」も success。
- `cargo`（Linux、job 160370450958・160370419721）: 24 target、154 件成功、失敗 0。
- `linux`・`linux-x64`・`linux-arm64`: pass。

### 未実施・未確認

- `7ee15c5` の `macos`・`darwin-arm64`・`darwin-x64`・`sandbox-darwin-arm64` は、最後に読んだ時点で pending。結果は未確認。
- `ba71edc`・`70aa0a9` の CI（`commands`・`dist`）は、追記の時点で全 check が queued。結果は未確認。この追記を入れた後の先頭の CI も未確認。
- PR #68・#69 は文書だけなので、試験は走らせていない。merge の時点で PR #68 の CI は `linux` 以外 pending だった。
- PR #67 の draft の解除、develop への merge、issue #34 の close、配布。

### 再開の手順

1. `mcp__agent-messenger__check_messages` で Sam の指示を読む。
2. `gh pr view 67 --json headRefOid,isDraft,mergeable` と `gh pr checks 67` で、PR #67 の head と CI を読む。macOS 系を含む全 check の結果を PR #67 の本文と Sam へ伝える。
3. fail があれば `gh api repos/agent-hand/superbash/actions/jobs/<job>/logs` で log を読む。`docs/` の外の差分が 0 のままかを `git diff --name-only 7ee15c51 origin/feature/sb-exec-direct` で確かめる。
4. PR #67 の draft の解除、develop への merge、#34 の close、配布は Sam の指示を待つ。
