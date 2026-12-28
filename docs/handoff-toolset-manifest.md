# 引継ぎ: `.superbash.json` の CLI・mode・生成の接合と統合（#25 TS-A）

> 注（#74、2026-12-28）: この文書にある CI・`gh pr checks`・GitHub Actions の log・artifact の案内（「再開の手順」を含む）は #74 より前の物。GitHub Actions は廃止済みで、現行の検証は repo の root の `docs/verification.md` に従う。日付の付いた過去の実行結果はそのまま残している。

> 注（2026-12-26、#39 の monorepo 化）: この文書は移行前の記録。文中の `src/`・`tests/`・`wrapper/`・`mcp-app/` は、今は `packages/superbash/` の下にある（対応は `docs/monorepo-plan.md` の 3 章）。本文の path は当時のまま残す。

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

## 2026-12-23 23:40 追記: Sam 回答 (b) の反映（この節が最新。上の「未決」と表の該当行は古い）

- **決定**: #25 の「Sam回答： (b)」（2026-12-23T14:30:03Z）。新記法 `owner@repo[@version]` は repo 直下の `.superbash.json` が必須。version を省いても欠落は明示の誤りで、旧へ黙って落とさない。旧の明示の形（`github:owner/repo` など）の互換は別の規則として保つ。
- **古くなった記述**: 上の 2 節の表の `agent-hand@superbash-bantou --only-install` の行（終了 code 0・旧として入る）と、3 節の「未決（Sam へ確認中）」、23:29 追記の「回答未着」。今は下の表のとおり。
- **変更 file**: `src/modes.rs`（`missing_manifest` を足し、`build` の `.superbash.json` が無い時の分岐から呼ぶ。出どころが `Source::GitHub` なら誤り。unit test `missing_manifest_only_legacy_falls_back`）、`tests/wire.rs`（実 GitHub の対照 `github_real_new_notation_requires_manifest`。ignored）、`docs/toolset-manifest.md`（5 章の表と箇条、8 章）、`README.md`、この文書。
- **試験（macOS の手元 1 台、この変更を入れた作業 tree）**: `cargo fmt --check`・`cargo clippy --all-targets -- -D warnings` は成功。`cargo test` は 147 件合格・失敗 0・ignored 2。ignored の 2 件（実 GitHub: `wire` の `github_real_new_notation_requires_manifest`、`fetch_sha` の `github_real_snapshot_and_sha`）は別に流して各 1 件合格。
- **fresh npx（macOS arm64。release を build し直し、`scripts/npx-smoke.mjs` で tarball を作り直した。tarball の中の binary は `target/release/superbash` と SHA-256 が一致。どれも `--only-install`、使い捨ての prefix）**:

| 起動 | 終了 code | 入った bin | 置き場 |
|---|---|---|---|
| `agent-hand@superbash-bantou`（実 GitHub、直下に `.superbash.json` は無い） | 1 | 無し | 無し（誤りの文に `github:agent-hand/superbash-bantou` と書く事を出す） |
| `github:agent-hand@superbash-bantou` | 1 | 無し | 無し（同じ文） |
| `agent-hand@superbash-bantou@9.9.9` | 1 | 無し | 無し |
| `github:agent-hand/superbash-bantou`（旧の明示の形） | 0 | macbuild, publish, release | `superbash-bantou-0.9.0-install-…` |
| `--toolset-file <fixture>` | 0 | alpha, beta | `manifest-tools-0.1.1-install-…` |
| 同 `--toolset-version v0.1.0` | 0 | alpha | `manifest-tools-0.1.0-install-…` |
| 同 `--toolset-version 9.9.9` | 1 | 無し | 無し（`version-not-found`） |
| `tests/fixtures/example-tools`（旧の local の path） | 0 | count-cli, lint-cli | `example-tools-1.2.0-install-…` |

- `scripts/npx-smoke.mjs`（fresh npx からの MCP の initialize・tools/list・tools/call、旧 fixture）はこの binary で成功。
- **この変更の後に流し直していない物**: `.scratch/ts-a/accept-mcp.mjs` による MCP の mode の `--toolset-file`・`--allow-cmd`・`--sandbox` の各通り、`--toolset-version nightly` の fresh npx（この経路の code は変えていない。上の 2 節の結果は変更前の binary の物）。
- **未検証（変わらず）**: 実 GitHub にある `.superbash.json` からの version 選択（置いてある repo が無い）、darwin の CI の 3 job（queued のまま）、Linux の手元での fresh npx、Windows、node の無い環境。
- **未実施（変わらず）**: 既存 superbash-bantou の新定義への変換例（#21 の正規候補の確定後に別 branch・PR）、main への合流、版上げ、release、後始末（3 節の一覧。#25 で Sam の了承を待っている）。
- **注意**: `agent-hand/superbash-bantou` を新記法で起こしている利用者がいれば、この変更で誤りになる。`github:agent-hand/superbash-bantou` に書き換えるか、repo の直下に `.superbash.json` を置く。
- **次に再開する手順**: 1) この commit の CI の run の結果を確かめる。2) #25 で後始末の了承と main への合流の指示を確かめる。3) 指示が来たら、後始末は 3 節の一覧のとおり、main へは PR で（直接 push・force push はしない）。

## 2026-12-23 23:50 追記: (b) の後の MCP の mode の流し直し（この節が最新。23:40 の節の「流し直していない物」は古い）

- b0a9694 の release から作った tarball（`target/tmp/accept-smoke-b`）で、fresh npx の `--toolset-file` を流し直した（macOS arm64 の手元 1 台）。
  - `--toolset-version nightly --only-install`: 終了 code 0、bin は alpha・beta、置き場は `manifest-tools-1.0.0-install-…`。
  - MCP の mode（`.scratch/ts-a/accept-mcp.mjs`）の省略（0.1.1）・`v0.1.0`・`--sandbox`: script の終了 code 0。initialize・tools/list・tools/call が通った。`--sandbox` は `sandbox-exec`。
  - MCP の mode の `--allow-cmd alpha-run`: initialize・tools/list・tools/call が通り、説明に alpha-run は出て beta-show は出ない。script の終了 code は、判定を直した後の流し直しで 0。
  - 終了後に `pgrep -fl accept-b-mcp` の出力は空。
- **受入 script の判定の誤り（直した）**: `accept-mcp.mjs` は定義の全 command が説明に出る事を求めていたので、`--allow-cmd` で外した command が出ないと終了 code 1 になった。環境変数 `ACCEPT_ABSENT`（出ない事を期待する command の JSON の配列）を足した。23:08 の変更前の log（`accept-mcp-allow.log`）は今回の log と同じ内容で、その時の script の終了 code は記録に無い。上の 2 節の「`--allow-cmd alpha-run` では説明に beta-show が出ない」は log の内容のとおり。script は `.scratch/ts-a/` にあり repo には入っていない。
- 未検証・未実施・次に再開する手順は 23:40 の節のとおり（darwin の CI の 3 job は queued のまま、後始末の了承は未着）。

## 2026-12-24 00:05 頃 追記: #31 の合流と main 向けの Draft PR（この節が最新。上の節の「後始末の了承は未着」「main への合流は指示待ち」は古い）

- **Sam の回答（#25、2026-12-23T15:00:58Z）**: TS-B/C は合流済みと確認。後始末（remote branch・worktree・log の削除）は、main への合流の前で実機の証跡を含むので**保留**。統合 branch から main への Draft PR を作ってレビューを先行してよい（merge・tag・publish はまだしない）。実 GitHub 上の manifest の版の解決は、#21 の候補の確定後に新定義の別 PR で検証する。darwin の CI が queued の事は未確認のまま明記する。長時間の無関係な再試験は不要。
- **#31（TS-C、`docs/handoff-toolset-config.md` への追記。文書 1 file・+37 -2）**: 差分を読み、文書だけなので merge commit で統合 branch に合流した（merge commit `507131e`、マージは TS-A）。統合 branch 向けの開いている PR は、この時点で他に見ていない。
- **main 向けの Draft PR**: #32（`feat/toolset-manifest-next` → `main`、Draft）。作った時点の main は `3a6c58d`（統合 branch は main から 25 commit 先、behind 0、150 file・+11101 -70）。merge はしていない。
- **試験**: `src`・`tests` は `b0a9694` から変えていない（その後の commit は文書だけ）。試験は 23:40・23:50 の節の結果のままで、流し直していない。
- **未検証（変わらず）**: darwin の CI の 3 job（`bd02c06` の run 51360186827 で queued のまま。`507131e` 以降の run と PR #32 の checks は未確認）、実 GitHub にある `.superbash.json` からの version 選択、Linux の手元での fresh npx、Windows、node の無い環境。
- **未実施**: PR #32 の merge、版上げ、release、npm publish、既存 superbash-bantou の新定義への変換例（#21 の確定後に別 branch・PR）、後始末（保留。3 節の一覧のまま残してある）。
- **次に再開する手順**: 1) `gh pr checks 32 -R agent-hand/superbash` で CI（特に darwin の 3 job）を確かめる。2) #25 と PR #32 のレビューの指摘を確かめ、直す時は統合 branch に commit して通常の push（force push はしない）。3) merge は Sam の指示を受けてから。4) #21 の候補が確定したら、変換例と実 GitHub での版の解決の検証を別 branch・PR で行う。5) 後始末は main への合流の後、Sam の指示を受けてから。

## 2026-12-24 00:06 追記: Linux の手元での fresh npx（docker）（この節が最新。上の節の「未検証: Linux の手元での fresh npx」と「PR #32 の checks は未確認」は古い）

- **実施**: `d6745f3`（未 commit の変更 0 件）の作業 tree を docker の `node:22-bookworm`（linux/aarch64、Debian 12、glibc 2.36、node v22.24.0、npm 10.9.9、uid 0、rustc 1.100.1）に読み取り専用で mount し、container の中の写しで `cargo build --release --locked` して受入を流した。script は `.scratch/ts-a/linux-accept.sh`、log は `.scratch/ts-a/accept-linux-arm64.log`（どちらも repo の外）。repo の file は変えていない。
- **結果（実測、linux/aarch64 の container 1 つ）**:
  - build: 成功。binary の SHA-256 は `7f3063c25d822bca87685c8bf6d177f74d925251f05434a879266f85a322d4f0`。`npm pack` した `superbash-linux-arm64-0.4.2.tgz` の中の binary と一致。
  - `scripts/npx-smoke.mjs`（旧 fixture、fresh npx）: initialize / tools/list / tools/call が OK（終了 code 0）。
  - `--toolset-file <manifest-tools の fixture> --only-install`（fresh npx、使い捨ての cache・prefix・userconfig）:

| 追加の引数 | 終了 code | prefix/bin に入った物 |
|---|---|---|
| 無し | 0 | alpha, beta |
| `--toolset-version v0.1.0` | 0 | alpha |
| `--toolset-version nightly` | 0 | alpha, beta |
| `--toolset-version 9.9.9` | 1 | 無し（`version-not-found`、ある版の一覧を出す） |
| `--allow-cmd beta-show` | 0 | beta |
| `--sandbox` | 2 | 無し（clap の誤り） |

  - 終了 code と入った bin は mac の表と同じ。置き場の dir 名（`manifest-tools-<版>-install-…`）は Linux では見ていない（`prefix/lib/node_modules` に `manifest-tools` がある事だけ見た）。
  - MCP の mode（`.scratch/ts-a/accept-mcp.mjs`）: 省略（0.1.1）・`v0.1.0`・`--allow-cmd alpha-run`（説明に alpha-run は出て beta-show は出ない）は script の終了 code 0。initialize・tools/list・tools/call が通った。
  - MCP の mode の `--sandbox`: **未検証**。container に `bwrap` が無く、superbash は「--sandbox: bwrap（bubblewrap）が PATH に無い」の誤りで終了した（script の終了 code 1）。sandbox の中での tools/call は Linux の手元では通していない。
  - 終了後、container の中の `pgrep -fl superbash` の出力は空。
- **PR #32 の checks（`d6745f3`、この追記の push の前）**: linux-x64・linux-arm64・sandbox-linux-x64 は pass。cargo・darwin-arm64・darwin-x64・sandbox-darwin-arm64 は pending（**結果は未確認**）。この追記の push で CI は走り直す。
- **未検証（今の状態）**: darwin の CI の 3 job、Linux の手元での `--sandbox` の MCP の mode、linux/x64 の手元での fresh npx（CI の job だけ）、実 GitHub にある `.superbash.json` からの version 選択、Windows、node の無い環境。
- **未実施（変わらず）**: PR #32 の merge、版上げ、release、npm publish、superbash-bantou の新定義への変換例（#21 の確定後に別 branch・PR）、後始末（保留。消す物の一覧に `.scratch/ts-a/linux-cache/`（container 用の cargo・rustup・target）と `linux-accept.sh`・`accept-linux-arm64.log` が増えた）。
- **次に再開する手順**: 00:05 の節の 1〜5 のとおり。

## 2026-12-24 00:10 追記: 変換例の準備（superbash-bantou の旧定義 → `.superbash.json`。手元だけ）（この節が最新。上の 00:05・00:06 の節の「この節が最新」と「PR #32 の checks は全 job pending」は古い）

- **対象**: branch `feat/toolset-manifest-next`（worktree `.scratch/ts-a/wt`、この追記の前の先頭 d4c245a）。PR #32（main 向け、Draft）。
- **実施内容**（Sam の 2026-12-23T15:00:58Z の回答の「待ち時間は変換例の準備へ」）: 実 repo `agent-hand/superbash-bantou`（HEAD f1445ef、package の version 0.9.0）を `.scratch/ts-a/convert/bantou-old` に shallow clone し、旧 `.manifest/toolconfig.json`（45294 bytes）を `tests/fixtures/superbash-json/README.md` の対応表のとおりに `.superbash.json`（1 version、49595 bytes）へ変えた。script は `.scratch/ts-a/convert/convert.py`。**repo の外（`.scratch`）だけ**で、superbash・superbash-bantou の repo と remote は変えていない。契約 8 章のとおり、変換例を repo に入れるのは #21 の確定後の別 branch・PR。
- **確認できた事実**（macOS arm64 の手元、release binary 0.4.2 = b0a9694 と同じ `src`。npm の prefix・cache は使い捨て）:
  - 変換: tool 3 つ（macbuild・publish・release）、上の要素の command 5 つ（macbuild / npm・github・gitea / release）。連結順は旧と同じ。対応表に無い key は無かった。
  - `--only-install`: 旧（local path）と新（`--toolset-file`）で同じ 3 つの bin が入った（どちらも終了 code 0）。`--toolset-version v0.9.0` も同じ。`--toolset-version 9.9.9` は終了 code 1 で `[version-not-found]`（ある版: 0.9.0）、何も入らない。`--allow-cmd npm` は `publish` だけ。
  - MCP の mode の `tools/list`（`initialize` と `tools/list` だけ。**`tools/call` は呼んでいない**。実 tool は publish などの外部操作を持つため）: 旧と新で全体が byte 単位で一致（説明の長さ 17533）。`--allow-cmd npm` でも一致（3255）。終了後に process の残りは無い。
  - **気付き（作法の落とし穴）**: `.superbash.json` を repo に置いても、`package.json` の `files` に足さないと、local path（旧記法）で渡した時に `npm pack` の tarball に入らず、**旧定義が黙って使われる**（stderr に「.superbash.json を使う」の行が出ない。実 repo の今の `files` は `.manifest/`・`tools/`・`service/dist/`・`service/keychain/`）。`files` に足した写し（`bantou-new2`）では新が使われ、`tools/list` は旧と一致した。契約 5 章の末尾の「`files` に足す事（作法）」のとおりの動きで、誤りではない。`npm pack --dry-run` でも、足す前は 84 file で `.superbash.json` 無し、足した後は 85 file で有り。
  - `files` に足した時、npm が置いた先（`prefix/lib/node_modules/superbash-bantou` → cache の `package/`）には `.superbash.json` が無い（`.manifest`・`dispatch`・`package.json`・`tools` だけ）。cache に残った tarball（79 entry）には `package/.superbash.json` が入っていない（`tarfile` で実測）。理由（2026-12-24 00:15 頃に source と tarball の比較で確認）: `.superbash.json` は、`fetch_toolset` が `npm pack` で取って作業 dir の `extract/package` に展開した物から読む（`src/fetch.rs`）。その作業 dir は処理の後に消す（`src/modes.rs`）。cache に残るのは `generate` が組み直した package（`package.json`・`tools/`・`.manifest/toolconfig.json`・`dispatch/run.mjs`）で、`.superbash.json` は入らない。`npm pack --dry-run` の 85 file との差は、tarball だけにある物が `dispatch/run.mjs`、dry-run だけにある物が `.superbash.json`・`LICENSE`・`README.md`・`service/` の 4 file。
  - PR #32 の checks（head d4c245a）: `cargo`・`linux-x64`・`linux-arm64`・`sandbox-linux-x64` は pass。`darwin-arm64`・`darwin-x64`・`sandbox-darwin-arm64` は pending のまま。reviews 0・comments 0。
- **変更 file**: repo では本文書だけ。`.scratch/ts-a/convert/`（repo の外）に `convert.py`・`desc.mjs`・`compare.sh`・`bothdir.sh`・`bantou.superbash.json`・log を残してある。
- **未検証**: darwin の CI の 3 job（一度も結果を見ていない）、実 GitHub にある `.superbash.json` からの version 選択（新記法 `agent-hand@superbash-bantou[@version]` での取得。実 repo に定義がまだ無い）、変換後の定義での `tools/call`（呼んでいない）、Windows、node の無い環境。この節の確認は macOS arm64 の 1 台だけ。
- **未実施**: PR #32 の merge、版上げ、release、npm publish、superbash-bantou の repo への `.superbash.json` と `files` の追加（#21 の確定後に別 branch・PR）、後始末（保留）。
- **次に再開する手順**: 1) `gh pr checks 32 -R agent-hand/superbash` で darwin の 3 job を確かめる。2) #25 と PR #32 のレビューの指摘を確かめ、直す時は統合 branch に commit して通常の push。3) merge は Sam の指示を受けてから。4) #21 の確定後、superbash-bantou の別 branch で `python3 convert.py .manifest/toolconfig.json package.json .superbash.json` を流し、`package.json` の `files` に `.superbash.json` を足して PR を作り、新記法での取得と version 選択を実 GitHub で確かめる。5) 後始末は main への合流の後、Sam の指示を受けてから。

## 2026-12-24 00:16 追記: README の確認と `files` の作法の追記（この節が最新。上の 00:10 の節の「この節が最新」は古い）

- **対象**: branch `feat/toolset-manifest-next`（worktree `.scratch/ts-a/wt`）。PR #32（main 向け、Draft）。
- **実施内容**（Sam の 2026-12-23T15:00:58Z の回答の「待ち時間は既存手順/README の確認へ」）: README と `docs/` に新記法の記載があるかを grep で確かめ、README に 1 行足した。
- **確認できた事実**: README の「使い方」に `owner@repo[@version]`・`--toolset-file`・`--toolset-version`・`npm:name@latest` の書き方がある。`--help` に出る option のうち README に無いのは `--help`・`--version` だけ。`package.json` の `files` に `.superbash.json` を足す作法は `docs/toolset-manifest.md` の 5 章にしか無かったので、README の「使い方」に 1 行足した（足さない時の動きは上の 00:10 の節の実測のとおり）。README に `[version-not-found]` などの誤りの種類の説明は無い（足していない）。
- **変更 file**: `README.md`（+1 行）、本文書。`src`・`tests` の変更は無い。
- **検証**: `cargo test --test static_checks` は 成功。他の試験は流し直していない（b0a9694 より後は文書だけ）。PR #32 の checks は、この追記の前の先頭 4d4a217 で `cargo`・`linux-x64`・`linux-arm64`・`sandbox-linux-x64` が pass、darwin の 3 job は pending。この追記の commit での checks は未確認。
- **未検証・未実施・次に再開する手順**: 上の 00:10 の節のまま（darwin の CI の 3 job、実 GitHub での version 選択、変換後の定義での `tools/call`、Windows、node の無い環境／PR #32 の merge、版上げ、release、npm publish、superbash-bantou への `.superbash.json` と `files` の追加、後始末）。

## 2026-12-24 00:23 追記: 変換後の定義での `tools/call`（`macbuild info`）（この節が最新。上の 00:10・00:16 の節の「未検証: 変換後の定義での `tools/call`」と 00:16 の節の「この節が最新」は古い）

- **対象**: branch `feat/toolset-manifest-next`（worktree `.scratch/ts-a/wt`）。PR #32（main 向け、Draft）。検証は repo の外の `.scratch/ts-a/convert/`（`call.mjs`・`call.sh`・`call.log`）。
- **実施内容**: superbash-bantou の旧定義と、変換後の `.superbash.json` で、MCP の mode の `tools/call` を `macbuild info` の 1 command だけ呼んで比べた。binary は `target/release/superbash`（`src` は b0a9694 と同じ）、macOS arm64、隔離した npm の cache・prefix。
- **呼ぶ前の確認**: `macbuild info` の実装（`src/command/info.ts`・`src/lib/info.ts`・`lock.ts` の `inspect`）を読み、file の書き込みと通信の呼び出しが無い事を確かめた（行うのは設定の読み取り、道具の版の照会、lock の file の読み取り）。`call.sh` でも dist の `collect`・`inspect`・`probe`・`readOwner`・`loadConfig` に書き込みの呼び出しが無い事を検査してから呼んだ。旧と新の `dist/cli.mjs` は同じ。
- **確認できた事実**:
  - 旧定義の dir、`--toolset-file <変換後の .superbash.json>`、両方の定義を持つ dir の 3 通りとも、initialize・tools/list・`tools/call`（`macbuild info`）が `isError=false`（結果の長さ 1940、tool の終了 code 0）。
  - `tools/call` の結果は 3 通りで全体が一致（`cmp`）。
  - 呼ぶ前と後で `~/Library/Caches/superbash-bantou`・`~/Library/Logs/superbash-bantou` はどちらも「無い」のまま。終了後に superbash の process の残りは無い。
- **この確認の範囲**: 呼んだのは `macbuild info` だけ。`publish`（npm・github・gitea）・`release`・`macbuild` の他の子は、公開・build の外部操作を持つので呼んでいない。`--sandbox` 付きでは呼んでいない。Linux では呼んでいない。
- **変更 file**: 本文書だけ。`src`・`tests`・README の変更は無い。
- **検証**: 試験は流し直していない（b0a9694 より後は文書だけ）。PR #32 の checks は、この追記の前の先頭 7593346 で `cargo`・`linux-x64`・`linux-arm64`・`sandbox-linux-x64` が pass、darwin の 3 job は pending（#25 の issuecomment-7997988208）。この追記の commit での checks は未確認。
- **未検証**: darwin の CI の 3 job（一度も結果を見ていない）、実 GitHub にある `.superbash.json` からの version 選択（#21 の候補確定後に別 PR）、変換後の定義での `macbuild info` 以外の command の `tools/call`、変換後の定義での `--sandbox`、Windows、node の無い環境。
- **未実施**: PR #32 の merge、版上げ、release、npm publish、superbash-bantou への `.superbash.json` と `files` の追加、後始末（remote branch `feat/toolset-fetch-next`・`feat/toolset-config-next`、B/C の worktree、log）。
- **次に再開する手順**: (1) `gh pr checks 32 -R agent-hand/superbash` で darwin の 3 job を確かめる。(2) #25 と PR #32 のレビュー指摘を確かめ、直す時は統合 branch に commit して通常の push。(3) merge は Sam の指示を受けてから。(4) #21 の確定後に、変換例と実 GitHub での版解決を別 PR で検証する。(5) 後始末は main への合流の後、Sam の指示を受けてから。

## 2026-12-24 00:58 追記: PR #32 の独立レビューと major 指摘の修正（この節が最新。上の 00:23 の節の「この節が最新」「darwin の CI の 3 job（一度も結果を見ていない）」「merge は Sam の指示を受けてから」は古い）

- **対象**: branch `feat/toolset-manifest-next`（worktree `.scratch/ts-a/wt`、この追記の前の先頭 6a05ffc）。PR #32（main 向け、Draft）。
- **Sam の回答（#25、2026-12-23T15:44:12Z）**: 署名側 #21 で正規候補 `v0.10.0-rc.1`（a134bb0778486b7be80f750cfcc11d814724d18f）が確定。PR #32 の独立レビュー・必要な修正・最新 SHA の限定回帰を先行し、候補から新定義の変換例を別 branch・PR で作って GitHub 取得と manifest の version 選択を検証する。受入条件と独立レビューが揃えば通常の PR で main へ統合してよい（未検証・未合格は明記し、無理に統合しない）。公開・版上げ・本番変更は別判断。
- **Sam の仕様追記（#25、2026-12-23T15:47:02Z）**: 既存 `--host` に CIDR 指定を足す（`src/mcp/http.rs` 中心）。**この節の時点では未着手**。
- **独立レビュー（別のサブエージェント、読み取り専用、6a05ffc）**: 判定は「指摘の修正後に可」。
  - major: `src/modes.rs` の `prepare` で、作業 dir の削除の失敗が `?` で返り、生成の成功も元の誤り（原因の文）も潰していた。→ **直した**（下）。
  - minor: `src/fetch.rs` の `fetch_tool_at` は同じ SHA の取り掛けに lock が無い（cache は `workdir/sha/<sha>/.done` の有無だけ）。作業 dir は `.fetch-{pid}` で process ごとに分かれ、今の CLI は `prepare` を逐次に呼ぶので通常は踏まない。**直していない**（follow-up）。
  - nit: `src/fetch.rs` の `check_tool_name` は `src/manifest.rs` の `is_tool_name` より緩い。今の経路は正規化後の名前だけを渡す。**直していない**（follow-up）。
  - レビューが問題を見つけなかった観点: 記法の見分け、version の選択、新旧の見分け、SHA の照合、path の検査、互換、panic、fmt・clippy。
  - レビューで未読だった `tests/install.rs` の削除 1 行は、TS-A が差分を読んで、引数の型を `ToolsetInput::Spec` に合わせただけと確かめた。
- **修正**: `prepare` の末尾を `finish(result, fs::remove_dir_all(&work), &work)` に変えた。削除の失敗は stderr に警告を 1 行出すだけにし、`result` をそのまま返す。unit test を 2 件足した（`finish_tests::removal_failure_keeps_success`・`removal_failure_keeps_original_error`）。
- **変更 file**: `src/modes.rs`（+37 -1）、本文書。
- **検証（macOS arm64 の手元、修正後の作業 tree）**: `cargo fmt --check` は終了 0。`cargo clippy --all-targets -- -D warnings` は終了 0。`cargo test`（全部）は終了 0 で、合格 149・失敗 0・ignored 2（network を使う 2 件）。log は `.scratch/ts-a/test-review-fix.log`（repo の外）。fresh npx の受入は、この修正の後では流し直していない。
- **PR #32 の checks（head 6a05ffc、この commit の前）**: `cargo`・`linux-x64`・`linux-arm64`・`sandbox-linux-x64`・`darwin-x64` は pass。`darwin-arm64`・`sandbox-darwin-arm64` は pending（結果は未確認）。この commit の push で CI は走り直す。
- **未検証**: 修正後の commit での CI、`darwin-arm64`・`sandbox-darwin-arm64` の CI、両方の定義がある時の stderr の 1 行を確かめる自動 test（`tests/` に無い。両方の定義を持つ fixture も無い。手元の実測は 00:10・00:23 の節）、`pack_and_extract` と `git archive` の展開が `../` を拒むか（未読）、`npm pack github:owner/repo#<40桁>` が事前の `merge-base` と同じ commit を取るか（未実測）、実 GitHub にある `.superbash.json` からの version 選択、Linux の手元での `--sandbox` の MCP の mode、Windows、node の無い環境。
- **未実施**: レビューの minor・nit の修正、`--host` の CIDR、候補 `v0.10.0-rc.1` からの変換例の branch・PR（superbash-bantou）、PR #32 の merge、版上げ、release、npm publish、後始末。
- **次に再開する手順**: (1) `gh pr checks 32 -R agent-hand/superbash` で、この commit の CI を確かめる。(2) superbash-bantou で、候補 a134bb0 から別 branch を切り、`python3 .scratch/ts-a/convert/convert.py .manifest/toolconfig.json package.json .superbash.json` を流し、`package.json` の `files` に `.superbash.json` を足して Draft PR を作る（候補の tag と既存 branch は変えない）。その branch で、新記法 `agent-hand@superbash-bantou[@version]` の取得と version 選択を確かめる。(3) `--host` の CIDR を `src/mcp/http.rs` 中心に実装し、限定 test を流す（同 PR か独立の小 PR）。(4) 未検証を PR #32 に明記し、受入条件が揃えば Draft を外して通常の PR で main へ統合する。(5) 後始末は main への合流の後。

## 2026-12-24 01:40 追記: `--host` の CIDR（PR #33）と変換例（superbash-bantou PR #31）（この節が最新。上の 00:58 の節の「この節が最新」「`--host` の CIDR は未着手」「変換例の branch・PR は未実施」「実 GitHub にある `.superbash.json` からの version 選択は未検証」は古い）

- **対象**: 統合 branch `feat/toolset-manifest-next`（worktree `.scratch/ts-a/wt`、この追記の前の先頭 7d4ee3c、PR #32 = main 向け Draft）。CIDR は branch `feat/host-cidr`（worktree `.scratch/ts-a/wt-cidr`、先頭 6360aa3、remote も同じ、PR #33 = 統合 branch 向け Draft）。変換例は superbash-bantou の branch `feat/superbash-json-example`（clone `.scratch/ts-a/convert/bantou-cand`、先頭 90df5ee、PR #31 = `feat/r10-on-demand-clean` 向け Draft）。
- **CIDR の実施内容**（Sam の仕様追記 issuecomment-7998897684）:
  - ef203aa: `--host <address>/<prefix>` を足した。範囲に入る自 host の address 1 つで待ち受け、TCP の peer がその範囲に入る要求だけを通す（外は 403）。転送 header は読まない。読めない CIDR・合う interface 無し・複数候補は起動しない。CIDR で無い `--host` は今のとおり。file は `src/mcp/http.rs`・`src/cli.rs`（help）・`README.md`・`tests/mcp.rs`・`tests/common/mod.rs`。
  - 独立レビュー（別のサブエージェント、読み取り専用、ef203aa）: 判定「可」。blocker 無し、minor 2・nit 3。レビュー側は cargo の試験を実行していない。
  - 6360aa3（レビュー指摘の反映）: 範囲に入る address が link-local だけの時は誤りで終了。`sa_family` を `read_unaligned` で読む。統合 test の誤りの理由を 3 つに分けて確かめる。範囲外の実 TCP peer（接続元 127.0.0.2）が POST・GET・DELETE で 403 になる test `host_cidr_rejects_peer_outside_range` を足した（接続元を持てない環境は SKIP、Linux では 3 件必須）。6360aa3 は独立レビューを受けていない。
- **CIDR の検証**（6360aa3 と同じ内容の作業 tree。commit の前に実行）:
  - macOS arm64 の手元: `cargo test`（全部）終了 0、合格 159・失敗 0・ignored 2。範囲外 peer の test は 3 件とも SKIP（`peer_outside_checked=0`）。log は `.scratch/ts-a/test-cidr-review-fix.log`。
  - Linux aarch64 の container（`node:22-bookworm`、rustc 1.100.1、`.scratch/ts-a/linux-cidr-test.sh`）: `--lib` 64 合格、`--test mcp` 14 合格で `peer_outside_checked=3`（範囲外 peer の 403 を実接続で確認）、`--test cli_args` 5 合格。失敗 0。終了後の process の残り無し。log は `.scratch/ts-a/test-cidr-linux.log`。container では fmt・clippy・他の test は流していない。
  - PR #33 の checks（01:38 頃）: linux-x64・linux-arm64・sandbox-linux-x64 は pass。cargo・darwin-x64・darwin-arm64・sandbox-darwin-arm64 は pending。
- **CIDR の未決**: prefix 0（`0.0.0.0/0`・`::/0`）の扱いを #25 で Sam に質問中（issuecomment-8000196935。(a) 誤りにする＝TS-A の案、(b) 今のまま許して文書に書く）。この追記の時点で回答は未着。今の実装は prefix 0 を受け取る。
- **CIDR の未検証**: 6360aa3 の CI の pending の job、loopback 以外の実 interface（LAN）での待ち受けと疎通、IPv6 の実接続、Windows（対象外）。PR #33 の本文の「未検証」は ef203aa の時点のままで古い。
- **変換例の実施内容**: 候補 `v0.10.0-rc.1`（a134bb0）から branch を切り、`.superbash.json`（version `0.10.0-rc.1` の 1 つ、tool は macbuild・publish・release）を足し、`package.json` の `files` に足し、`tests/spec.test.js` の期待値を合わせた（3 file、commit 1 件）。旧定義 `.manifest/`・候補の tag・既存の branch は変えていない。
- **変換例の検証**:
  - `node --test`（macOS arm64 の手元）: tests 230・pass 229・fail 0・skipped 1。PR #31 の checks（01:38 頃）: linux は pass、macos は 1 pass・1 pending。
  - 実 GitHub からの取得（macOS arm64、`.scratch/ts-a/wt/target/debug/superbash`、npm の prefix・cache は使い捨ての `.scratch/ts-a/gh-example.ZZ28e9`）: `--only-install github:agent-hand/superbash-bantou#feat/superbash-json-example` は終了 0、stderr に「.superbash.json を使う」、生成された `package.json` に `superbash.manifestVersion = 0.10.0-rc.1`・`shas = {}`、bin 3 つ。対照の `#feat/r10-on-demand-clean`（旧定義だけ）は終了 0 で、その行も `superbash` の項も無い。
  - network を使う ignored の 2 件（`wire` と `fetch_sha` の `github_real`）: 各 1 合格。既定の branch（main、0.9.0）は `.superbash.json` が無く、新記法は誤りになる（期待どおり）。
- **変換例の未検証**: 新記法 `agent-hand@superbash-bantou[@version]` での取得（既定の branch に `.superbash.json` が入るまで確かめられない）、複数 version を持つ実 repo での version 選択、明示の `sha` を持つ実定義、`publish`・`release`・`macbuild` の `info` 以外。実 GitHub からの取得の結果は、この追記の時点で #25 に未記録。
- **変更 file**: 統合 branch では本文書だけ。
- **未実施**: PR #33 の統合 branch への merge（Sam の回答と CI の後）、PR #32 の Draft 解除と main への統合、PR #32 のレビューの minor・nit、版上げ、release、npm publish、後始末（remote branch `feat/toolset-fetch-next`・`feat/toolset-config-next`・`feat/host-cidr`（merge 後）、B/C の worktree、`.scratch/ts-a` の log・`linux-cache`・`gh-example.ZZ28e9`・`convert/`）。
- **次に再開する手順**: (1) `gh pr checks 33 -R agent-hand/superbash` と #25 の Sam の回答を確かめる。(a) なら `Cidr::parse` で prefix 0 を誤りにして test と README・help を直す。(b) なら README・help に書く。(2) PR #33 の本文の検証・未検証を今の状態に直し、checks が通れば統合 branch へ通常の merge。(3) 統合後の先頭で fmt・clippy・全 test・fresh npx の受入を流し直し、PR #32 の本文に未検証を明記する。(4) 受入条件が揃えば PR #32 の Draft を外して通常の PR で main へ統合する（公開・版上げは別判断）。(5) 後始末は main への合流の後。

## 2026-12-24 03:00 頃 追記: Sam の指示による安全中断（この節が最新。上の 01:40 の節の「この節が最新」「先頭 6360aa3」「prefix 0 は質問中」「PR #33 の本文は古い」は古い）

- **中断の理由**: Sam（agent-messenger、2026-12-23T17:54:26Z）から、光部さんの指示による安全中断・引継ぎの指示。以降は superbash-cap 経由のリモート worker へ移管。TS-A は追加の実装・試験・レビューを始めずに止めた。
- **対象**: 統合 branch `feat/toolset-manifest-next`（worktree `.scratch/ts-a/wt`、この追記の前の先頭 1b1f59f、PR #32 = main 向け、Draft、OPEN）。CIDR は branch `feat/host-cidr`（worktree `.scratch/ts-a/wt-cidr`、先頭 ef1210b、remote も同じ、PR #33 = 統合 branch 向け、Draft、OPEN、**未 merge**）。中断の時点で 3 つの worktree とも未 commit の差分は 0。
- **01:40 の節の後の実施内容**:
  - Sam の回答（#25 issuecomment-8000332615）: 案 (a)。prefix 0 は IPv4・IPv6 とも拒否して起動しない。独立レビューの指摘の反映後に親へ統合。
  - 57f2353: `Cidr::parse` で prefix 0 を誤りにした。unit test・統合 test（`0.0.0.0/0`・`::/0`）、README、`--help` を直した。
  - 追加の独立レビュー（別のサブエージェント、読み取り専用、ef203aa..57f2353）: 判定「可」。blocker 無し、minor 1・nit 3。レビュー側は試験を実行していない。
  - ef1210b: その指摘の反映。link-local だけの時に起動しない事を README と `http.rs` の説明に追記、`mask()` の prefix 0 の分岐に注記、test の `status_from` で connect の失敗は SKIP・応答待ちは 15 秒で打ち切り。製品の判定の code は変えていない。**ef1210b は独立レビューを受けていない**。
  - PR #33 の本文を ef1210b の状態に書き換えた（読み戻しで `ef1210b` を含む事を確認）。
- **通過した試験（実測）**:
  - ef1210b と同じ内容の作業 tree、macOS arm64 の手元: `cargo fmt --check` 終了 0、`cargo clippy --all-targets -- -D warnings` 終了 0、`cargo test`（全部）終了 0 で合格 160・失敗 0・ignored 2。log は `.scratch/ts-a/test-cidr-review2.log`。
  - 同じ作業 tree、Linux の container（`node:22-bookworm`）: `--lib` と `--test mcp` が終了 0、`peer_outside_checked=3`。log は `.scratch/ts-a/test-cidr-review2-linux.log`。
  - ef1210b、macOS arm64 の手元で CI の sandbox job と同じ試験: `cargo test --test sandbox` 合格 6、`cargo test --lib sandbox` 合格 12、SKIP 0。
  - merge 後の tree（`refs/pull/33/merge` = 7afa172、親は 1b1f59f と ef1210b）、macOS arm64 の手元: fmt・clippy 終了 0、`cargo test` 終了 0 で合格 160・失敗 0・ignored 2。log は `.scratch/ts-a/test-cidr-merge-local.log`。双方が触った file は無い。**この追記の commit で統合 branch の先頭が進むので、7afa172 は古い merge ref になる**（差は本文書だけ）。
  - PR #33 の CI（ef1210b）: push 側の run 51384721049 は全 job success。pull_request 側の run 51384735108 は darwin-arm64 の 1 件だけ cancelled で、他の job は pass。
- **未合格・未検証**:
  - PR #33 の pull_request 側の darwin-arm64（npx-smoke）。cancelled の annotation は「The job was not acquired by Runner of type hosted even after multiple attempts」で、failure の job は 0。一度 `--failed` で再実行したが、同じ job が再び cancelled になった。
  - その job と同じ step（release build、npx-smoke、stage・pack-check、127.0.0.1 の verdaccio での registry-e2e）を merge 後の tree で手元に流す command は、release build の途中で中止した。**結果は無い**。残った process は 0。
  - PR #32 の checks（1b1f59f）: pull_request 側の run 51382563628 の darwin-arm64 が cancelled（失敗した step は無い。annotation は未確認）。push 側の run 51382549983 は全 job success。
  - ef1210b の独立レビュー、loopback 以外の実 interface での待ち受けと疎通、IPv6 の実接続、PR #33 を統合した後の先頭での全回帰と fresh npx の受入。
  - 00:58・01:40 の節の「未検証」の残り（その節のまま）。
- **変更 file**: 統合 branch ではこの追記の本文書だけ。`feat/host-cidr` はこの中断で変えていない。
- **未実施**: PR #33 の Draft 解除と統合 branch への merge、PR #32 の Draft 解除と main への統合、PR #32 のレビューの minor・nit、版上げ、release、npm publish、後始末。
- **残してある物（消していない）**: worktree `.scratch/ts-a/wt`・`wt-cidr`・`wt-cidr-merge`（detached、7afa172）、B/C の worktree、remote branch、`.scratch/ts-a` の log・`notes`・`linux-cache`・`gh-example.ZZ28e9`・`tmp-smoke-merge.z3F2ho`（中止した command の一時 dir）・`tmp-files-*.txt`。
- **次に再開する最小手順**:
  1. `gh pr checks 33 -R agent-hand/superbash` を読む。この追記の push で PR #33 の merge ref は作り直される。pull_request 側の darwin-arm64 が cancelled のままなら `gh run rerun <run id> -R agent-hand/superbash --failed` を出すか、`dist.yml` の npx-smoke job の step を merge 後の tree で macOS arm64 の手元に流す（registry への publish はしない）。
  2. darwin-arm64 の証拠が取れ、remote の `feat/host-cidr` が ef1210b のままなら、`gh pr ready 33` の後に `gh pr merge 33 --merge --match-head-commit <ef1210b の完全な SHA>` で統合 branch へ merge する（Sam の回答に基づく）。
  3. `.scratch/ts-a/wt` を fast-forward し、統合後の先頭で fmt・clippy・全 test・fresh npx の受入を流し直し、PR #32 の本文に検証と未検証を書く。
  4. PR #32 の main への統合は、受入条件と独立レビューが揃った時だけ通常の PR で行う（#25 の 2026-12-23T15:44:12Z の回答）。公開・版上げ・本番変更は別判断。

## 経緯（古い状態）

- 2026-12-23 22:30 頃: 2.1 と 2.2 の生成側まで。`--toolset-file` は仮の枝で終了 code 1、B/C の PR は未着。この時点の記録は `.scratch/ts-a/notes/handoff.md`（上の節が最新）。

## 2026-12-24 03:55 頃 追記: PR #33 の合流と 0.5.0 の配布候補（この節が最新。これより上の節の「この節が最新」「PR #33 は未 merge」「版上げは未実施」は古い）

- **対象**: 統合 branch `feat/toolset-manifest-next`（worktree `.scratch/ts-a/wt`、PR #32 = main 向け、Draft、OPEN）。配布候補の code の先頭は `e9fb9f71258a599610619e17e650960357c02c68`（この追記の commit はその上の文書だけの 1 件）。
- **実施内容**:
  - PR #33（`feat/host-cidr`、先頭 ef1210bc43a3129e9fa6be63fcaf06c16435245d）の独立レビュー: 判定「可」。blocker・major 無し、minor 1（macOS では範囲外 peer の 3 method が全部 SKIP でも test が成功する。Linux で `peer_outside_checked=3` を見る事）、nit 2（`--help` に link-local だけの時の記述が無い、IPv6 peer・転送 header の HTTP レベルの test が無い）。minor・nit は未反映。
  - PR #33 を Draft 解除して統合 branch へ通常の merge（`--match-head-commit` 付き）。merge commit `64de62e98576018baa4dd3fe366fcb38019e7ded`（2026-12-23T18:38:36Z）。branch `feat/host-cidr` は残してある。
  - Sam の指示（#25 issuecomment-8004301643）: 次の版は 0.5.0。npm 公開は既存の認可済みの経路を使い、新しい token の発行・secret の設定・資格の移動はしない。TS-A は pack・SHA・CI・手順の準備まで。
  - 版上げ e9fb9f7: `Cargo.toml`・`Cargo.lock`・`npm/` の package.json 5 つ・`tests/cli_args.rs` の 0.4.2 を 0.5.0 にした（8 file、通常の commit 1 件、force 無し）。
- **検証（実測）**:
  - 64de62e（macOS arm64 の手元）: `cargo fmt --check`・`cargo clippy --all-targets -- -D warnings`・`cargo test` は終了 0、合格 160・失敗 0・ignored 2。事前に検証した merge 後 tree 7afa172 との差は本文書 1 file だけ。
  - e9fb9f7（macOS arm64 の手元、push の前）: fmt・clippy・`cargo build --release --locked`・`cargo test`（合格 160・失敗 0・ignored 2）・`scripts/npx-smoke.mjs`・`scripts/stage-npm.mjs`・`scripts/pack-check.mjs`（5 package とも 0.5.0）は終了 0。`superbash 0.5.0`、binary の SHA-256 は `005e83c96514a37d65b59a534dd50c40c43104dc754437485ccd4cee894540de`。macOS では範囲外 peer の 403 は SKIP になり得るので、ここでは確かめた扱いにしない。log は `.scratch/ts-a/test-0.5.0-mac.log`・`test-0.5.0-mac-cargo-test.log`。
  - e9fb9f7（Linux aarch64 の container `node:22-bookworm`、`--privileged`、bubblewrap 0.12.0、`.scratch/ts-a/linux-accept-050.sh`）: build rc=0、binary の SHA-256 は `c6385942e6fb03e8fb7b0b1f99b0548ccd9f28691817a11a58599c788eea4ad8`（`superbash-linux-arm64-0.5.0.tgz` の中の binary と一致）、npx-smoke rc=0、`--toolset-file` の install（default・v0.1.0・nightly・allow）rc=0、存在しない版は rc=1 で拒否、MCP（default・v0.1.0・allow・`--sandbox`）rc=0。`install-sandbox` の rc=2 は `--sandbox` と `--only-install` の排他による拒否で、受入 script 側の組合せの問題。log は `.scratch/ts-a/test-0.5.0-linux-accept-bwrap2.log`。その前の 1 回（`test-0.5.0-linux-accept-bwrap.log`）は、受入 script が tarball 名 `superbash-0.4.2.tgz` を固定で持っていたための ENOENT で install・MCP が全部失敗した（script の写しを 0.5.0 に合わせて流し直した）。
  - e9fb9f7（Linux aarch64 の container、`.scratch/ts-a/linux-cidr-test.sh`）: `--lib` 65 合格、`--test mcp` 14 合格で `peer_outside_checked=3`、`--test cli_args` 5 合格、失敗 0。log は `.scratch/ts-a/test-0.5.0-linux-cidr.log`。
  - CIDR の手動確認（7afa172、macOS）: `0.0.0.0/0`・`::/0`・`127.0.0.0/33`・該当 interface 無し・候補複数は理由を出して終了 1。`127.0.0.0/8` は 127.0.0.1 で待ち受け、initialize 200、不正な Host・Origin は 403。
- **未検証**: e9fb9f7 とこの追記の commit の CI（追記の時点で push・pull_request の run とも queued）。0.5.0 の darwin-x64・linux-x64 の build と npx-smoke、4 platform の実 binary を入れた 5 つの tarball（CI の `npm-packages` job の artifact で作られる。手元には darwin-arm64 と linux-arm64 の binary しか無い）、`scripts/registry-e2e.mjs`（手元では流していない）、公開 npm からの `npx -y superbash@0.5.0`（未公開なので不可）、loopback 以外の実 interface（LAN）での CIDR の待ち受け、IPv6 の実接続、mac200 での起動。
- **npm 公開の状況**: 未公開（npm の最新は本体・platform 4 package とも 0.4.2）。`publish.yml` は `workflow_dispatch` だけで `secrets.NPM_TOKEN` と `--provenance` を使うが、repo の secret は API で 0 件、repo から見える organization secret も 0 件、`publish.yml` の実行は 0 件。0.4.2 は npm user `tamamushi` の公開で attestations 無し。手元の npm は未 login。既存の公開経路がどれかは TS-A では特定できていない（Sam へ報告済み）。
- **mac200**: 隔離の証跡では入口は `npx -y superbash@0.4.2 …` の版固定。`rc1-switch.sh` が書き換えるのは末尾の toolset の指定だけ。0.5.0 への切替は公開後の別作業で、TS-A は本番構成・署名サービスを触っていない。
- **変更 file（この節の範囲）**: 64de62e の merge（README.md・src/cli.rs・src/mcp/http.rs・tests/common/mod.rs・tests/mcp.rs）、e9fb9f7 の版上げ 8 file、本文書。
- **未実施**: PR #32 の Draft 解除と main への統合、tag・Release、npm publish、mac200 の入口の版の切替、PR #33 のレビューの minor・nit、PR #32 のレビューの minor・nit、後始末（remote branch `feat/host-cidr`・`feat/toolset-fetch-next`・`feat/toolset-config-next`、`.scratch/ts-a` の worktree・log・`linux-cache`・`tmp-050.*`）。
- **次に再開する手順**: (1) `gh pr checks 32 -R agent-hand/superbash` で先頭の CI を確かめる（darwin 系は hosted runner が job を取らずに cancelled になった事がある。その時は失敗 step が 0 かを見て再実行する）。(2) CI が通れば `npm-packages` の artifact（5 つの `.tgz`）を取り、各 tarball と中の binary の SHA-256 を #25 に記録する。(3) Sam の判断で PR #32 の Draft を外して通常の PR で main へ統合する。(4) 公開は権限を持つ既存の経路で行う（5 package を platform 4 つ→本体の順）。公開後に `npx -y superbash@0.5.0` の fresh 取得と起動を確かめる。(5) mac200 の入口の版の切替は別指示の後。
