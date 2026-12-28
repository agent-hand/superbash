# 引継ぎ: monorepo 化（Issue #39 SB-MONO-A、子 #41・#42）

> 注（#74、2026-12-28）: この文書にある CI・`gh pr checks`・GitHub Actions の log・artifact の案内（「再開の手順」を含む）は #74 より前の物。GitHub Actions は廃止済みで、現行の検証は repo の root の `docs/verification.md` に従う。日付の付いた過去の実行結果はそのまま残している。

- 正本: `docs/monorepo-plan.md`（構成・対応表・build と参照の契約・所有境界・未決）
- 親 branch: `feature/sb-monorepo`（基点 `develop` 8ba57790618a793fdf8b5627eed15c97eb404cc5。Issue #39 の Development に紐付け済み）
- worktree: `.scratch/sb39/wt`。Issue の控え: `.scratch/sb39/notes/`（repo の外）
- 旧 repo の固定 SHA: `agent-hand/superbash-bantou` `main` f1445ef4554c12bd92ccad36e230d37d7274fb9e（手元の clone は `superbash-bantou/`。読むだけ）

## 1. 状態（2026-12-26 の正本作成の時点。古い。最新は 7 章）

正本を書いて親 branch に載せた段階。code・構成の変更はまだ無い。

## 2. 実施内容

- `develop` 8ba5779 から `feature/sb-monorepo` を作り、Issue #39 に紐付けた
- 新旧 2 つの repo の file・command・build・CI・配布の参照を読み取りで棚卸しした（変更なし）
- `docs/monorepo-plan.md` と、この文書を追加した

## 3. 変更ファイル

`docs/monorepo-plan.md`（新）、`docs/handoff-monorepo.md`（新）。ほかは変えていない。

## 4. 検証

- 実施: 棚卸しの読み取りだけ（`git ls-tree`・`git show`・`grep`・`gh issue view`）。正本の数字（file 数・blob の一致・command 13 個）はその出力による
- 未実施: 正本の構成での build・test・pack（まだ何も動かしていない）。`cargo`・`npm` は今回走らせていない

## 5. 残作業・阻害要因

- #41・#42 の実装（担当は Sam が指定する。正本の報告の後）
- 正本 9 章の未決 4 点（remote からの subdir の参照、bin の名前 `publish` の分割、`service/keychain/` の要否、toolset の名前と版）への回答
- 親の統合・一体の build と pack・無害な fixture での確認・README と AGENTS の更新・版上げは、子の合流の後
- 旧 repo・稼働中の service・署名・正式配布は変えない。#34・credential はこの段階に混ぜない

## 6. 再開の手順

```sh
cd .scratch/sb39/wt            # branch feature/sb-monorepo
git fetch origin && git status -sb
git log -1 --format=%H origin/feature/sb-monorepo -- docs/monorepo-plan.md   # 子の基点
```

Sam（agent-messenger の `sam-http`）からの担当の指定と未決への回答を確かめ、子の PR（`feature/sb-monorepo` 宛）が来たら正本 3〜5 章の受入の観点で見る。

## 7. 親の受入（2026-12-26。最新の状態）

1〜6 章は正本を作った時点の記録で、古い。ここが最新。

### 状態

- #41（PR #56）・#42（PR #57）は親 branch `feature/sb-monorepo` に merge 済みで、Issue はどちらも Close 済み。親 worktree `.scratch/sb39/wt` は e622835 から e609b9df41fd46ddb12b3c19f16c567175e7b867 へ fast-forward で同期した
- 親は正本 6・7 章の受入（統合の確認と docs の旧 path の補正）だけを行った。code・workflow・`npm/`・schema・版は変えていない
- 親 PR は #58（https://github.com/agent-hand/superbash/pull/58 、`feature/sb-monorepo` → `develop`、本文の先頭に `Closes #39`）。docs の補正の commit は 7d863b3、その後にこの行を直した commit が 1 つ載る（`git log -2 --format=%h origin/feature/sb-monorepo`）
- `Closes #39` は閉じる紐付けになっていない: PR #58 の `closingIssuesReferences` と Issue #39 の `closedByPullRequestsReferences` はどちらも空だった（2026-12-26 に GraphQL で確認）。repo の default branch は `main` で、PR の宛先は `develop`。Issue #39 の Development には branch `feature/sb-monorepo` が紐付いている。推測: この PR を merge しても #39 は自動では閉じない。閉じ方は Sam が決める
- CI: 7d863b3 では push の `dist` が success、PR の check は取得した時点で失敗 0・macos と sandbox-darwin-arm64 が pending だった。この行を直した commit で走り直すので、最新は `gh pr checks 58 --repo agent-hand/superbash` で確かめる。merge は Sam の指示を待つ

### 実施した検証（e609b9d の上、mac arm64、node v24.16.0）

- root で `cargo fmt --check`・`cargo clippy --all-targets -- -D warnings`: 通った
- `cargo test`: 167 合格・失敗 0・ignored 2（移行前の記録と同じ件数）
- `cargo build --release` → `target/release/superbash`
- `node scripts/stage-npm.mjs` → `node scripts/pack-check.mjs`: 5 package とも ok（4 つの platform に同じ arm64 の binary を入れた。pack の中身の確認だけ）
- `packages/commands`: `npm ci`・`npm run build`（build の後に `git diff` の差分無し）・`npm test` 終了 0（tests 117・pass 116・fail 0・skipped 1）・`npm pack --dry-run` は 12 file。service・release-service への参照は grep で 0 件
- 隔離 MCP: `target/release/superbash --host 127.0.0.1 --port 0 <絶対 path>/packages/commands` を、一時の HOME・token 類の環境変数無しで起動し、実 HTTP で `initialize`・`tools/list`・`tools/call` を通した。`superbash-command` の説明に macbuild・github・gitea・npm の 4 主体と 10 葉が出た。10 葉を 1 回ずつ呼んだ: `macbuild info` は終了 0、他の 9 葉は外部へ届く前の引数の検査で終了 2（無い dir・無い path・advertise 不足・repo の形の誤り）。公開・署名・実 credential は使っていない。終了後に残った process は無い
- 証跡（repo の外）: `.scratch/sb39/notes/accept/`（`mcp-accept.mjs`・`calls.json`・`mcp-accept.txt`・各 log）

### docs の補正（変更ファイル）

- `docs/superbash-design.md`（2 行）・`docs/toolset-convention.md`（6 行）・`docs/toolset-manifest.md`（9 行）: superbash 本体の file を指す `src/`・`tests/`・`wrapper/`・`mcp-app/` を `packages/superbash/` 付きに直した。toolset の中の `src/`、citty の `src/`、0.1.2 の時点で読んだ物の表は当時のまま
- `docs/handoff-mcp-apps-base.md`・`handoff-toolset-config.md`・`handoff-toolset-fetch.md`・`handoff-toolset-manifest.md`: 履歴なので本文は変えず、冒頭に「path は今は `packages/superbash/` の下」の注を足した
- `docs/monorepo-plan.md`: 状態の行だけ更新。`docs/handoff-monorepo.md`: この章
- `README.md`・`AGENTS.md`: 旧 path の記述は 0 件で、変えていない

### 未実施・未確認

- 他の platform の binary の実行、Linux での統合の確認（手元は mac arm64 だけ。Linux は子の CI による）
- 9 葉の成功の経路（実際の build・署名・upload・公開）。受入は無害な呼び出しだけ
- remote からの `packages/commands` の取得、接続時の toolset 選択、認証（#34 以降）
- `README.md`・`AGENTS.md` への monorepo 構成の説明の追加（旧 path の補正の範囲外として行っていない）
- 版上げ・npm 公開・正式配布・旧 repo の切替、正本 9 章の未決 4 点

### 再開の手順

```sh
cd .scratch/sb39/wt && git fetch origin && git status -sb
gh pr list --repo agent-hand/superbash --head feature/sb-monorepo --base develop --json number,state,url
gh pr checks <番号> --repo agent-hand/superbash
cargo build --release && node ../notes/accept/mcp-accept.mjs ../notes/accept/calls.json   # 隔離 MCP の確認をやり直す時
```

Sam（`sam-http`）の merge の判断を待つ。無断で merge しない。
