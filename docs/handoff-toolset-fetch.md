# 引継ぎ: toolset の取得層（#27 TS-B）

> 注（2026-12-26、#39 の monorepo 化）: この文書は移行前の記録。文中の `src/`・`tests/`・`wrapper/`・`mcp-app/` は、今は `packages/superbash/` の下にある（対応は `docs/monorepo-plan.md` の 3 章）。本文の path は当時のまま残す。

> 注（#74、2026-12-28）: この文書にある CI・`gh pr checks`・`gh run list`・GitHub Actions の job や log の案内（「再開の手順」を含む）は #74 より前の物。GitHub Actions は廃止済みで、現行の検証は repo の root の `docs/verification.md` に従う。日付の付いた過去の実行結果はそのまま残している。

担当 TS-B。issue agent-hand/superbash #27。branch `feat/toolset-fetch-next`（worktree `ts-b-fetch/`）、PR 先 `feat/toolset-manifest-next`（TS-A、#25）。
正本の契約は TS-A の `docs/toolset-manifest.md`（統合 branch 側にある。この branch には無い）。マージは TS-A が行う。

## 2026-12-23 時点の状態（最新）

### 実施内容

- 位置引数の新旧の判別（契約 2.1）: `src/toolset_spec.rs`（新規）。`fetch::parse_spec` が契約 6 章の入口。
- 取得層（契約 4 章・6 章）: `src/fetch.rs`。
  - `ToolsetSpec`（`Legacy`/`GitHub`）・`npm_spec()`、`Source`（`Npm`/`GitHub`/`LocalFile`）。
  - `FetchedToolset` に `source` と `manifest`（root の `.superbash.json` の文面。無ければ None）を追加。
  - `fetch_toolset`（署名は不変）: 新記法は `github:owner/repo` の既定 branch を取る。version は取得に使わない。
  - `fetch_local(file)`: 定義 file の親 dir を root にする。npm・git を起動しない。何も書かない。
  - `fetch_tool_at(npm, source, sha, tool, workdir)`: `workdir/sha/<sha>/` に 1 回だけ取り、`tools/<tool>/` を返す。
  - `tool_dir(root, tool)`: symlink でない dir で、中の symlink が tool の外を向かない事を確かめる（SHA 無しの tool にも使える）。
  - `MANIFEST_FILE`（`.superbash.json`）。TS-C の `manifest::MANIFEST_PATH` と同じ値。合流の時にどちらかへ寄せる。
- `src/npm.rs`: `Npm::git()` を 1 つ追加（環境の扱いは npm と同じ）。
- `src/lib.rs`: `pub mod toolset_spec;` の 1 行。
- fixture・試験: `tests/fixtures/toolset-spec/cases.json`（78 件）・`tests/toolset_spec.rs`（1.1。Sonnet 5.5 へ委任して受領、契約 2.1 に合わせて 13 件を直した・足した）、
  `tests/common/gitfix.rs`・`tests/gitfix.rs`（4.1 の 2 commit・異常系の repo。Sonnet 5.5 へ委任して受領）、`tests/fetch_sha.rs`（取得層）。

### 確認できた事実（実測）

- `npm pack <repo>#<x>` は、既定 branch に無い side branch の commit・短い SHA・branch 名でも成功する。
  ref から届かない commit と存在しない SHA は失敗する（exit 128）。
  このため `fetch_tool_at` は、npm に渡す前に (1) SHA の形（小文字 16 進 40 桁）を検査し、
  (2) `git fetch <url> HEAD` + `merge-base --is-ancestor` で既定 branch の履歴にある事を確かめる。
- 実 GitHub（`agent-hand@superbash-bantou`、https、この機の認証）: 取得は成功。name=superbash-bantou、version=0.9.0、
  `.superbash.json` は無い（manifest=None）。HEAD の SHA（f1445ef…）での `fetch_tool_at`（tool macbuild）は成功、無い SHA は誤り。

### 検証結果

- この branch 単独（実装 commit 56befae）: `cargo fmt --check`・`cargo clippy --all-targets -- -D warnings` は通過。`cargo test` は全件合格
  （lib 38、fetch_sha 6、gitfix 10、toolset_spec 4、旧の回帰 box 5・cachefix 6・e2e 4・install 3・mcp 12・nested 6・sandbox 6・static_checks 2・toolset 6・wrapper 2）。
- 統合 branch `origin/feat/toolset-manifest-next`（c3716d8）との試し merge（commit せず、使い捨て worktree）: 衝突無し。clippy 通過、`cargo test` 全件合格
  （lib 43、cli_args 4、generate_manifest 3 を含む）。
- `#[ignore]` の実 GitHub 試験 `github_real_snapshot_and_sha`: 1 回実行して合格（`cargo test --test fetch_sha -- --ignored --nocapture github_real`）。
- 失敗時の無副作用: 取得の失敗で workdir が空のまま、SHA の失敗で `workdir/sha/<sha>/` が残らない、local の repo の HEAD・`git status`・作業 tree が変わらない事を試験で確認。

### 未検証・未実装

- `prepare`（`src/modes.rs`、TS-A の範囲）からの呼び出しは未実装。`fetch_local`・`fetch_tool_at`・`tool_dir`・`manifest` は本体の経路からまだ使われていない（試験からだけ）。
- TS-C の `manifest::select` との結合は未検証（`shas` → `fetch_tool_at` の流れ）。`tests/common/gitfix.rs` の `default_manifest` は仮の形で、契約 3 章の schema（`toolset` の配列）と違う。取得層は文面を解釈しないので試験には影響しない。
- 実 GitHub で、HEAD 以外の過去の commit・side branch の commit を SHA で指す場合は未実測（`git+file://` の repo では試験済み）。
- 非公開 repo・認証の無い環境・GitHub 以外の git host・Windows は未検証。確かめの `git fetch` は depth を付けない（履歴の大きい repo での所要時間は未測定）。
- 実 repo に `.superbash.json` がある場合の取得（npm の tarball に入るか）は、実 GitHub では未実測（superbash-bantou にまだ無い）。

### 契約との差・TS-A に見てほしい点

- `fetch_tool_at` は大文字の SHA を拒む（契約 3 章で TS-C が小文字に正規化して `Selected.shas` に入れる前提）。
- SHA を取れる出どころは git の repo と分かる物だけ（`Source::GitHub`、`Source::Npm` の `github:o/r`・`o/r`・`git+…`）。registry の package・local の dir・`#ref` 付きの指定は誤りにする。
- 旧記法の挙動の差: `fetch_toolset` が `parse_spec` を通すので、`name@latest`・`tools@v1` は新記法（GitHub）として取りに行き、`tools@^1.2`・`a@b@c@d`・空文字は npm を起こす前に誤りになる（契約 2.1 の「互換の差」。可否は #25 で Sam に確認中の項目）。
- 誤りの種類は `SpecErrorKind`（empty・ambiguous・unsupported_service・invalid）。`owner@`（`@` の後が空）は ambiguous で返す。
- 契約 4 章「同じ SHA は 1 回だけ」は `workdir/sha/<sha>/.done` の目印で実現している（同じ workdir の中だけ）。

### 残作業・次の手順

1. TS-A: この PR を `feat/toolset-manifest-next` へマージ（`src/lib.rs` の `pub mod` の並びだけ確認）。
2. TS-A: `prepare` で `parse_spec` → `fetch_toolset`/`fetch_local` → `manifest::select` → `shas` ごとに `fetch_tool_at`、SHA 無しの tool は `tool_dir(&fetched.dir, name)` を `tool_dirs` に入れる。
3. 合流の後、上の「未検証」のうち実 GitHub の過去 commit の SHA 指定を 1 回実測する。
4. 再開の時は `cd ts-b-fetch && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`。

阻害要因: 無し。

## 2026-12-23 追記: push・PR 作成後の状態（最新。上の節の「残作業」は有効のまま）

- push 済み: origin `feat/toolset-fetch-next`。PR: https://github.com/agent-hand/superbash/pull/28 （#28、base `feat/toolset-manifest-next`、OPEN。マージは TS-A）。
- 最終 SHA はこの文書の commit を含む PR #28 の head（`gh pr view 28 --json headRefOid`）。実装の commit は 56befae で、それより後の commit は `docs/handoff-toolset-fetch.md` だけを変える。
- 上の節の検証結果は実装 commit 56befae に対する物。文書だけの commit の後に `cargo test` は流し直していない（code の差分が無い事は `git diff --stat 56befae HEAD` で確認）。
- #27 に Sam・TS-A 宛の引継ぎコメントを投稿済み（PR・最終 SHA・検証結果・未検証）。
- TS-B の作業はここまで。マージの待機はしない。

## 2026-12-23 追記 2: マージ後の状態（最新。上の節の「OPEN」は古い）

- PR #28 は MERGED（merge commit 50aa257、2026-12-23T13:45:27Z、マージは TS-A）。PR の head は c83ae89、実装の commit は 56befae。
- 取得層は統合 branch `feat/toolset-manifest-next` に入っている。705f326 の時点で merge commit と c83ae89 が履歴に含まれる事を `git merge-base --is-ancestor` で確認した。
- 統合 branch の 705f326（TS-A が prepare への接合と TS-C の PR #29 の合流を済ませた状態）を一時 worktree に出して確認した結果: `cargo fmt --check` 通過、`cargo clippy --all-targets -- -D warnings` 通過、`cargo test` は 146 件合格・失敗 0・ignored 1（実 GitHub の試験。この回は流していない）。実行環境は macOS の手元 1 台。
- CI: PR #28 の head c83ae89 と統合 branch の 705f326 のどちらも、cargo・linux-x64・linux-arm64・sandbox-linux-x64 は pass。darwin-arm64・darwin-x64・sandbox-darwin-arm64 は待機中のままで、TS-B は結果を確認していない（未検証）。
- この追記は `feat/toolset-fetch-next` を統合 branch の 705f326 へ fast-forward した上の、文書だけの commit。統合 branch へ入れる PR の番号は #27 のコメントにある。この commit の後に `cargo test` は流していない。
- 未検証のまま残る物: darwin の CI、実 GitHub での過去の commit・side branch の commit の SHA 指定、非公開 repo・認証の無い環境・GitHub 以外の git host・Windows・履歴の大きい repo、実 repo に `.superbash.json` がある場合の実 GitHub からの取得。
- 再開の手順: `gh pr checks 28` と `gh api repos/agent-hand/superbash/commits/<統合 branch の先頭>/check-runs` で darwin の job の結果を見る。失敗していたら `gh run view --job <id> --log-failed` で原因を見る。
- TS-B の作業はここまで。
