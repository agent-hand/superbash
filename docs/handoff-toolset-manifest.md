# 引継ぎ: `.superbash.json` の CLI・mode・生成の接合と統合（#25 TS-A）

- 担当: TS-A。Issue: agent-hand/superbash #25。契約: `docs/toolset-manifest.md`。
- 統合 branch: `feat/toolset-manifest-next`（worktree `.scratch/ts-a/wt`。操作は TS-A だけ）。基点 main `3a6c58d`。
- 子の引継ぎ: `docs/handoff-toolset-fetch.md`（TS-B #27）、`docs/handoff-toolset-config.md`（TS-C #26）。
- main へは未合流（main 向けの PR は無い）。release・publish・稼働 host の変更はしていない。

## 2026-12-23 23:20 頃の状態（最新）

### 1. 実施内容（統合 branch に push 済み）

| commit | 内容 |
|---|---|
| `37287ae` | 項番 1: 共有契約 `docs/toolset-manifest.md` |
| `a752638` | 2.1: `src/cli.rs` の `--toolset-file`・`--toolset-version`・`ToolsetInput`、fixture `tests/fixtures/manifest-tools/`、`tests/cli_args.rs`（子担当 claude-sonnet-5-5 が実装、親が差分と試験を確認） |
| `701ab2c` | 2.2 生成側: `GenerateInput` の `tool_dirs`・`toolconfig`・`selected`、`tests/generate_manifest.rs` |
| `50aa257` | PR #28（TS-B 取得層。head `c83ae89`）を merge |
| `31042d1` | 2.2 接合: `modes::prepare`（両 mode 共通）で version 選択・SHA 指定 tool の取得・`dependencies` の照合・生成 package の version。`tests/wire.rs` |
| `eb3aa2a` | PR #29（TS-C 型・schema・正規化。head `74d46f0`）を merge |
| `090d489` | 定義 file の名前を `manifest::MANIFEST_PATH` へ寄せた |
| `9ea0849` | MCP の説明文の終了 code の並びを `serde_json` の `preserve_order` に依らず辞書順に保つ |
| この文書を含む commit | README の追記、契約の状態の更新（未実装 → 実装済み、8 章）、この文書（`git log -1 -- docs/handoff-toolset-manifest.md` で確認） |

### 2. 検証の結果（実測。`src`・`tests` は `9ea0849` と同じ作業 tree、macOS arm64）

- `cargo fmt --check` 通過。`cargo clippy --all-targets -- -D warnings` 警告無し。
- `cargo test`: 21 suite、146 件合格、失敗 0、ignored 1（`tests/fetch_sha.rs` の `github_real_snapshot_and_sha`）。
- ignored の 1 件を別に実行: 合格（実 GitHub の `agent-hand@superbash-bantou`。name=superbash-bantou、version=0.9.0、manifest=false、HEAD `f1445ef` を指した tool `macbuild` が snapshot と一致、届かない SHA は誤り）。
- `scripts/npx-smoke.mjs`（mac）: initialize / tools/list / tools/call が OK。
- fresh な npm 環境（cache・prefix・userconfig を使い捨ての dir に向けた npx、`npm pack` した tarball から）。tarball の中の binary は `target/release/superbash` と SHA-256 が一致。

| 起動 | 終了 code | 入った bin | 置き場 |
|---|---|---|---|
| `--toolset-file <fixture> --only-install` | 0 | alpha, beta | `manifest-tools-0.1.1-install-…` |
| 同 `--toolset-version v0.1.0` | 0 | alpha | `manifest-tools-0.1.0-install-…` |
| 同 `--toolset-version nightly` | 0 | alpha, beta | `manifest-tools-1.0.0-install-…` |
| 同 `--toolset-version 9.9.9` | 1 | 無し | 無し（`version-not-found`、ある版の一覧を出す） |
| 同 `--allow-cmd beta-show` | 0 | beta | — |
| 同 `--sandbox --only-install` | 2 | — | —（clap の誤り） |
| `agent-hand@superbash-bantou --only-install`（実 GitHub） | 0 | macbuild, publish, release | `superbash-bantou-0.9.0-install-…`（旧として。下の未決） |
| `agent-hand@superbash-bantou@9.9.9 --only-install` | 1 | 無し | 無し |
| `github:agent-hand/superbash-bantou --only-install`（旧記法） | 0 | macbuild, publish, release | 上と同じ |

- MCP の mode（`.scratch/ts-a/accept-mcp.mjs`、fresh npx、`--toolset-file`）: 省略時（0.1.1）と `v0.1.0` で initialize・tools/list・tools/call が成功。`--allow-cmd alpha-run` では説明に beta-show が出ない。`--sandbox` は `sandbox-exec` で tools/call が成功。終了後に process は残っていない。
- CI（run 51351590915、`9ea0849`）: cargo・linux-x64・linux-arm64・sandbox-linux-x64 は success。darwin-x64・darwin-arm64・sandbox-darwin-arm64 は 23:15 の時点で queued（**結果は未確認**）。

### 3. 未決・未検証・未実施

- **未決（Sam へ確認中）**: 新記法で取った repo の直下に `.superbash.json` が無く version の明示も無い時、契約 5 章と今の実装は旧として動かす。#25 の本文は「新記法は `.superbash.json` 必須」。#25 の issuecomment-7995737092 で質問した。回答は未着。誤りで止める方に決まれば、`src/modes.rs` の `fetched.manifest` が無い時の分岐 1 か所と、試験・契約 5 章・README を直す。
- 実 GitHub にある `.superbash.json` からの version 選択は未検証（`agent-hand/superbash-bantou` の直下に定義 file は無い。GitHub API で 404）。新定義の経路は local の fixture と local の Git repo（`tests/wire.rs`・`tests/fetch_sha.rs`）で確かめただけ。
- CI の darwin の 3 job の結果、Linux・Windows の手元での受入（Linux は CI の job だけ）、node の無い環境。
- main への合流、release、npm publish は未実施（指示が無い限りしない）。
- 後始末の未実施: local branch `ts-a/wire-trial`（`ade443c`・`412e158`。統合 branch に未合流の試行。中身は `31042d1` 以降に入っている）、合流済みの remote branch `feat/toolset-fetch-next`・`feat/toolset-config-next`、B/C の worktree（`ts-b-fetch`、`.scratch/ts-c/wt`）、`.scratch/ts-a/` の log と `target/tmp/accept-*`。

### 4. 次に再開する手順

1. #25 のコメントで Sam の回答を確かめる。`gh run view 51351590915 -R agent-hand/superbash` で darwin の job の結果を確かめる（新しい push の run があればそちら）。
2. 回答が「誤りで止める」なら、上の分岐を直し、`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` と fresh npx の表を取り直す。
3. main への合流は Sam の指示を受けてから PR を作る（直接 push・force push はしない）。
4. 後始末（上の一覧）は、branch の削除を含むので Sam の了承を #25 で得てから行う。

### 5. 守る事

- main への直接変更・force push・無断 release・稼働 host の変更はしない。質問は #25 で Sam 宛だけ。署名側（SB-A）の作業とは分ける。

## 2026-12-23 23:29 追記（最新。上の節の CI の行と「回答は未着」はこの節の状態で読む）

- PR #30（TS-B の `docs/handoff-toolset-fetch.md` への追記。文書 1 file・+11 行、code の変更は無い）を差分で確認し、統合 branch へ merge commit で合流した（1ad0fff が合流後の先頭。この追記の commit はその次）。合流後に `cargo test` は流し直していない（変わったのは文書だけである事を `git diff --stat 705f326 HEAD` で確認）。
- 705f326 と同じ `src`・`tests` での最後の全回帰（`.scratch/ts-a/test-final.log`、macOS の手元）: 146 件合格・失敗 0・ignored 1。
- CI（この追記の時点の最新 run）: run 705f326: cargo=success, darwin-arm64=未完了, sandbox-linux-x64=success, linux-x64=success, linux-arm64=success, sandbox-darwin-arm64=未完了, darwin-x64=未完了。darwin の 3 job は全 branch で待機中のまま進んでおらず、**結果は未確認**。
- Sam への確認（#25 issuecomment-7995737092、新記法で `.superbash.json` が無く version の明示も無い時の扱い）は**回答未着**。実装は契約 5 章のとおり（旧として動かす）のまま。
- 開いている PR は無い（#28・#29・#30 は MERGED）。main 向けの PR は作っていない。
- 残作業と再開の手順は上の 3・4 節のとおりで変わらない。

## 経緯（古い状態）

- 2026-12-23 22:30 頃: 2.1 と 2.2 の生成側まで。`--toolset-file` は仮の枝で終了 code 1、B/C の PR は未着。この時点の記録は `.scratch/ts-a/notes/handoff.md`（上の節が最新）。
