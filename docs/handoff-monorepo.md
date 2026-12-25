# 引継ぎ: monorepo 化（Issue #39 SB-MONO-A、子 #41・#42）

- 正本: `docs/monorepo-plan.md`（構成・対応表・build と参照の契約・所有境界・未決）
- 親 branch: `feature/sb-monorepo`（基点 `develop` 8ba57790618a793fdf8b5627eed15c97eb404cc5。Issue #39 の Development に紐付け済み）
- worktree: `.scratch/sb39/wt`。Issue の控え: `.scratch/sb39/notes/`（repo の外）
- 旧 repo の固定 SHA: `agent-hand/superbash-bantou` `main` f1445ef4554c12bd92ccad36e230d37d7274fb9e（手元の clone は `superbash-bantou/`。読むだけ）

## 1. 状態（2026-12-26）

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
