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

## 2. 状態（2026-12-26 06:50 頃。#53 旧 CLI 廃止の途中。上の 1 章より新しい）

対象: branch `feature/sb-exec-cli`、worktree `.scratch/sb53/wt`。**未 commit・未 push・PR 無し**。

### 実施内容

- `packages/superbash/src/cli.rs`・`src/main.rs`: 起動の引数を `--host`・`--port`・`--sandbox` だけにした。toolset の位置引数・`--toolset-file`・`--toolset-version`・`--allow-cmd`・`--only-install` は名前を挙げて終了 code 2 で拒む。引数無しで待ち受ける（toolset 無し）。
- 案内文は「toolset は起動の引数で指定しない。接続元が接続の設定で指定する」。`/mcp?repo=` の形式は書いていない（受け口が未確定のため）。
- 試験: `tests/cli_args.rs` を書き直し。local の fixture を toolset 付きで起こす試験は、試験専用の binary `superbash-fixture-server`（`tests/bin/fixture_server.rs`、`Cargo.toml` に `[[bin]]`）で起こす（`tests/common/mod.rs`・`tests/mcp.rs`・`tests/sandbox.rs`）。
- `scripts/mcp-http-client.mjs`（`commands: false` で initialize・tools/list まで）、`scripts/npx-smoke.mjs`・`scripts/registry-e2e.mjs`（toolset 無しの起動へ。toolset を名前で渡す確かめは外した）。

### 確認できた事実

- Sam（sam-http）の 06:45〜06:46 の連絡で、toolset の指定方式は再検討中。最新は「`.superbash.json` を読むのは Superbash の責務。読む場所（接続元の起動 CWD の実 file か、接続元 repo の GitHub 直下か）は本人へ確認中」。確定まで #36 の取得・#38 の HTTP 選択に独自方式を実装しない。#35・#53 は継続。
- 統合 branch `feature/sb-exec-direct`（82d0642）の `docs/exec-contract.md` 1〜3 章と `src/prepared.rs`（`REPO_QUERY`・`ToolsetRef`）は旧 `/mcp?repo=owner@repo[@version]` 前提のまま。未修正。

### 検証

- 通過（今の tree）: `cargo test --locked --lib cli`（6 件）、`cargo test --locked --test cli_args`（7 件）、`cargo fmt --check`、script 3 本の `node --check`。
- 通過したが古い tree での結果: cargo の全試験・clippy（案内文の修正と script の修正より前）。今の tree では**未実行**。
- **未実行**: `scripts/npx-smoke.mjs`・`scripts/registry-e2e.mjs` の実走、CI（dist.yml）。

### 残作業・阻害要因

- #53: 全試験・clippy の再実行、npx smoke の実走、README（「使い方（現行 v0.5.0）」ほか）と launchd 雛形の呼び出し例の更新、commit・push・PR。
- 親 #34: 契約 1〜3 章と `prepared.rs` の書き直し。**阻害**: 定義 file を読む場所の確定待ち（Sam 経由で本人へ確認中）。
- #36・#38: 未着手。同じ確定待ち。
- `registry-e2e` の「publish した toolset を接続から使う」確かめは外したまま。受け口が決まってから戻す。

### 再開の手順

1. agent-messenger の `check_messages` で Sam の確定を読む。
2. `cd .scratch/sb53/wt/packages/superbash && cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked`。
3. `node scripts/npx-smoke.mjs <target>/debug/superbash <作業 dir>` を実走。
4. README・launchd 雛形を直し、commit・push・PR（base は統合 branch `feature/sb-exec-direct`）。
5. 確定した方式で契約と `prepared.rs` を追加 commit で直し、#36・#38 へ進む。

## 3. 状態（2026-12-26 07:00 頃。#53 旧 CLI 廃止を commit・PR 提出。上の 2 章より新しい）

対象: branch `feature/sb-exec-cli`、worktree `.scratch/sb53/wt`。PR の base は統合 branch `feature/sb-exec-direct`。PR の番号は `gh pr list --head feature/sb-exec-cli` で確かめる。

### 2 章からの変更

- Sam（sam-http）の 06:49 の連絡: #53 は toolset の形式に依存しない旧 CLI 廃止だけなので、返答待ちでも関連試験・commit・PR 提出まで進めてよい（新契約を仮定した doc は書かない）。#36・#38 は契約が未確定のため保全を続け、利用者の判断前に別方式を実装しない。#35（PR59）の `modes.rs` は暫定の compile 接合で、親 #34 への合流時に #36・#38 の prepared 経路で置き換える。
- `README.md`: 「使い方」を今の起動（`--host`・`--port`・`--sandbox` だけ）に合わせ、旧の引数の説明を外した。接続時の toolset 指定は「未実装」と書き、形式は書いていない。
- `contrib/launchd/io.example.superbash.plist`: 起動の引数から toolset を外した（`plutil -lint` OK）。

### 検証（今の tree）

- 通過: `cargo fmt --check`、`cargo clippy --all-targets --locked -- -D warnings`、`cargo test --locked`（165 件通過・2 件 ignored・失敗 0）、`node scripts/npx-smoke.mjs`（initialize・tools/list まで。toolset 無しの起動）。
- **未実行**: `scripts/registry-e2e.mjs` の実走（`node --check` だけ）、CI（dist.yml）、Linux での試験。

### 残作業・阻害要因

- #53: PR の review と CI の結果の確認。`README.md` の「busybox 化」の節に `--only-install` の名前が 1 か所残る（link の名前で tool を選ぶ説明。この PR では触っていない。要否は未判断）。
- `registry-e2e` の「publish した toolset を接続から使う」確かめは外したまま。受け口が決まってから戻す。
- 親 #34 の契約 1〜3 章と `prepared.rs`、#36・#38: 未着手。**阻害**: 定義 file を読む場所の確定待ち（2 章のとおり）。

### 再開の手順

1. agent-messenger の `check_messages` で Sam の確定を読む。
2. `gh pr list --head feature/sb-exec-cli` で #53 の PR と CI を確かめ、指摘があれば直す。
3. 確定した方式で契約と `prepared.rs` を直し、#36・#38 へ進む。

## 4. 状態（2026-12-26 07:05 頃。#53 は PR #60 を提出済み。toolset の指定方式が確定。上の 3 章より新しい）

対象: branch `feature/sb-exec-cli`、worktree `.scratch/sb53/wt`。PR #60（https://github.com/agent-hand/superbash/pull/60 、base は統合 branch `feature/sb-exec-direct`、OPEN）。最初の commit は e481e96。

### 2 章・3 章から変わった点（2 章・3 章の「確定待ち」「阻害」は古い）

- Sam（sam-http）の 06:52 の連絡で方式が確定した（本人 06:51「ここは repo」）。親 82d0642 の契約に戻す: HTTP の接続設定で利用 repo を `/mcp?repo=owner@repo[@version]` で指定し、Superbash 自身が指定 repo のルートの `.superbash.json` を取得する。version は一致、省略は最新。version 別の toolset は name/source/path の参照形式。取得先のコマンド定義を使う。npx の起動に toolset は渡さない。
- 採用しない: クライアント補助 module、追加の web サーバー、物理 CWD からの遠隔読み。
- したがって統合 branch の `docs/exec-contract.md` と `src/prepared.rs`（`REPO_QUERY`・`ToolsetRef`）は 82d0642 のままでよい。書き直しは不要になった。親の契約・型は不用意に変えない。
- Sam の連絡では、#38 は再開指示を出す、#36 は #35 完了の後に並行着手させる、PR59 の暫定 `modes.rs` は最終的に置き換える、とのこと。この session では #35・#36・#38 を扱っていない。

### 確認できた事実

- e481e96 を `origin/feature/sb-exec-cli` へ push 済み（local と remote の HEAD が一致）。PR #60 は `gh pr list` で OPEN を確認。
- #53 の案内文（`cli.rs`）と `README.md` は「接続元が接続の設定で指定する」「接続時の toolset 指定は未実装」としていて、`/mcp?repo=` の形式は書いていない。確定した形式を #53 に書き足すかは Sam の指示待ち。

### 検証

- 通過（e481e96 の tree。3 章と同じ）: `cargo fmt --check`、`cargo clippy --all-targets --locked -- -D warnings`、`cargo test --locked`（165 件通過・2 件 ignored・失敗 0）、`node scripts/npx-smoke.mjs`。
- **未実行**: `scripts/registry-e2e.mjs` の実走、Linux での試験。PR #60 の CI の結果は `gh pr checks 60` で確かめる。

### 残作業

- #53: PR #60 の review・CI の確認と指摘への対応。`README.md` の「busybox 化」の節に残る `--only-install` の扱い（未判断）。
- `registry-e2e` の「publish した toolset を接続から使う」確かめは外したまま。#36・#38 で接続時の受け口が入ってから戻す。
- #36・#38: この session では未着手。

### 再開の手順

1. agent-messenger の `check_messages` で Sam の指示を読む。
2. `gh pr checks 60` と `gh pr view 60 --comments` で CI と review を確かめ、指摘があれば `feature/sb-exec-cli` に追加 commit で直す。
3. #36・#38 を担当する場合は、82d0642 の `docs/exec-contract.md` と `prepared.rs` を読み、契約・型を変えずに実装する。

## 5. 状態（2026-12-26 07:15 頃。PR #60 の受入に向けた確認。上の 4 章より新しい）

対象: branch `feature/sb-exec-cli`、worktree `.scratch/sb53/wt`、PR #60。

### 実施内容

- Sam（sam-http）の 06:55 の連絡を受けた確認（読み取りと、使い捨て worktree での試し merge。試し merge は commit・push せず片付けた）。
- `README.md` の「目指す起動・接続モデル」の節: 「どのフィールドで表現するかは未確定」を、確定した方式（接続 URL の query `/mcp?repo=owner@repo[@version]`、Superbash が利用側 repo の root の `.superbash.json` を取る、正本は `docs/exec-contract.md`）に直した。クレデンシャルは未確定のまま。接続時の toolset 指定が未実装である旨は残した。

### 確認できた事実

- 試験専用の binary `superbash-fixture-server` は配布の pack に入らない: `dist.yml`・`publish.yml` が upload・stage するのは `target/release/superbash` だけ。`stage-npm.mjs` は渡された実行 file を `bin/superbash` へ写すだけ。手元の pack 2 本の中身は `bin/superbash.js`・`package.json` と `bin/superbash`・`package.json`・`README.md`。
- PR59（`feature/sb-exec-runner`、a54649c）と PR #60 は同じ file を変えていない（textual な競合 0 件、`git merge` は自動で通る）。
- ただし合流後は compile できない: `packages/superbash/src/main.rs:41` の `Runner::new(npm, PathBuf::new(), runs_dir)` が、PR59 の `Runner::new(prepared: Arc<PreparedToolset>, runs_dir: PathBuf)` と合わない（E0061）。合流後の試験は未実行（compile が通らないため）。
- 親の合流で消す対象として残っているもの: `main::serve` の空の Runner（toolset 無しの待ち受け）、`modes::install`（`modes.rs:295`）、`cli.rs` の `AllowCmd`・`ToolsetInput`（起動の引数ではなく `modes` が使う共有型）、`README.md` の「busybox 化」の節の `--only-install` の記述。

### 残作業・阻害要因

- 親の合流の接合: `main::serve` の Runner の作り方。**仮実装しない**（Sam の指示: #36・#38 と合流する前に最終経路を仮実装しない）。#36・#38 の prepared 経路が入ってから、PR59 の暫定 `prepared_from_generated` と合わせて置き換える。
- 上の「消す対象」の削除は親の合流で行う。PR #60 では触っていない。
- `registry-e2e`・`npx-smoke` は、最終の統合で「HTTP の repo 選択 → 実 call」へ戻す（toolset の npm publish 前提には戻さない）。
- PR #60 の CI の結果は `gh pr checks 60` で確かめる。

### 再開の手順

1. agent-messenger の `check_messages` で Sam の指示を読む。
2. `gh pr checks 60` で CI を確かめる。
3. 親の合流では PR59 → PR #60 の順に入れ、`main.rs:41` の compile の誤りを #36・#38 の prepared 経路で解く。
