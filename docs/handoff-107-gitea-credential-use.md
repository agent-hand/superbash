# 引継ぎ: #107 Gitea 既存コマンドの登録済み資格情報の利用 詳細仕様

- Issue: [#107](https://github.com/agent-hand/superbash/issues/107)
- worktree: `repo/spec-107`、branch: `docs/107-gitea-use-spec`（起点 `develop` の `585d29a`。Issue の Development に紐付け済み）
- 成果物: `docs/specs/gitea-credential-use.md`（第 1 版）
- PR: draft [#121](https://github.com/agent-hand/superbash/pull/121)（base は `develop`）

## 2026-12-31 01:34 JST 時点（最新。第 1 版の提出まで）

### 受けた指示

- Board `bb-4g0mph`（送り主 sam-http）: #107 の仕様書の作成だけ。worktree `repo/spec-107`、branch `docs/107-gitea-use-spec`、起点 `develop` `585d29a`、Development の正式な紐付け、`Closes #107`。成果は `docs/specs/gitea-credential-use.md`。#89 第 12 版 `41a857d8` の共通の受渡しと、#99 の登録型・調査根拠を参照する（最終承認前の部分は未確定と分ける）。現行コマンドの棚卸しを先に行う。既存処理の再利用、登録フローの再設計なし、#112 以外の機能拡張なし。実装・試験コードは別担当。重い build・Actions・実物の秘密・実物の認可・実物の公開はしない。PR を固定 SHA で提出して終了する。

### 実施した事

- 現行コード（`585d29a`）の `gitea repo create`・`gitea release create` の棚卸し（親の読取り）。
- #89 第 12 版、#99、既存の試験と文書の読取り（読取りだけのサブエージェント 3 件。親が統合し、行番号は親が取り直した）。
- #99 は、サブエージェントが読んだ第 2 版 `658bc42` ではなく、merge 済みの第 3 版（`origin/develop` の `ca0eb0b`）を根拠にした。第 2 版との差分と、接点の章（6〜8 章、10 章、付録 A）は親が読んだ。
- 仕様書 第 1 版の作成、commit、Development の紐付け、push、draft PR の作成。

### 確認できた事実と、確認していない事

- 確認した（コード・文書の読取り）: 仕様書 3 章の現行の契約（引数、出力、終了 code、token の出所、fallback の有無、試験が固定している事）。#89 第 12 版 `41a857d8` と `585d29a` の `docs/specs/credential-interface.md`・`credential-sequence.md` に差が無い事（`git diff`）。PR #113（#99）が merge 済みである事。
- 確認した（コマンドの結果）: 仕様書の commit は `bd911f899c440935ba7cb03d78f2d1167553b413`。push 直後の remote の branch の head は同じ SHA。`gh issue develop --list 107` に `docs/107-gitea-use-spec` が出る。PR #121 は draft・OPEN・base `develop`。
- 確認した（コマンドの結果、01:35 JST）: PR #121 の本文の 1 行目は `Closes #107` だが、GitHub は closing の紐付けとして認識していない（`closingIssuesReferences` は空、Issue #107 の `closedByPullRequestsReferences` は空、timeline の `CrossReferencedEvent` の `willCloseTarget` は false）。本文を同じ内容で保存し直しても変わらなかった。default branch は `main`、PR の base は `develop` である。同じ base の PR #113 も #99 の timeline では `willCloseTarget` が false で、紐付きは後の `ConnectedEvent`（actor は tamamushi、2026-12-30T16:18:33Z）による。原因が base が default branch でない事だとは確かめていない（推測）。
- 確認していない: 実行による全ての動作（build・試験は実行していない）。`giteaTarget` の `baseUrl` と #99 6.1 の正規化が同じ値になる事。実物の Gitea での header・scope。Gitea の公式の資料（この作業では読んでいない。scope と header の根拠は #99 の記述による）。

### 変更した file

- `docs/specs/gitea-credential-use.md`（新規。commit `bd911f8`）
- `docs/handoff-107-gitea-credential-use.md`（新規、この文書）
- 製品コード・試験コード・他の Issue の file は変えていない。

### 検証

- 実施: 仕様書の全文の読み戻し、`要照合` の残りが 0 件である事の grep、`git diff --check`、見出しと U-1〜U-6 の番号の確認。
- 未実施: build・test（文書だけの変更）、Actions の起動、実物の Gitea への接続、仕様書の独立した点検（別のサブエージェントによる点検は行っていない）、試験条件 GU の番号・節参照の機械的な確認。

### 残作業・阻害要因

- Sam の仕様レビュー（E3）。この版に確定は無く、仕様書が決める事は全て提案である。
- Sam の判断が要る事（仕様書 6 章）: U-1（Server が `--url` から `targetKey` を得る時の正規化の主体。案なし。GU-25 の期待は未決）、U-2（`SUPERBASH_PROJECT_STATE` が #96 の後も全ての起動で定義されるか）、U-3（直接起動の `git credential fill` の経路を残すか）、U-4（refresh を行わない案）、U-5（`scope_insufficient` の名前）、U-6（実機の確認は受入試験へ）。
- PR #121 と Issue #107 の closing の紐付けが未成立である（上の事実）。branch の Development への紐付けは出来ている。PR を Issue に紐付ける操作（#113 で行われた connect に当たる物）は、この作業では行っていない。このままでは merge しても #107 は自動で閉じない見込みである（推測）。Sam・Board の対応が要る。
- branch の起点は指示どおり `585d29a` で、`origin/develop` より遅れている。#99 の file はこの branch に無く、仕様書は commit を固定して参照している。merge の前に develop との関係の確認が要る。

### 再開の手順

1. `cd repo/spec-107 && git status --short --branch && git log --oneline -3` で状態を確かめる。
2. `gh pr view 121 --json state,isDraft,headRefOid,reviewDecision` と Board の新しい指示を確かめる。
3. Sam の決定が届いたら、仕様書 6 章の U-1〜U-6 と該当の節（4.2・4.3・4.6・4.7、5.4 の GU-25）へ反映し、版を上げ、新しい固定 SHA を PR と下の「提出の記録」に書く。
4. 承認された固定 SHA を、実装（#112）と独立試験（#110）の担当へ渡す。

## 提出の記録

- 第 1 版: 仕様書の固定 SHA `bd911f899c440935ba7cb03d78f2d1167553b413`。draft PR #121。PR の head は、この引継ぎ文書の commit で先へ進む（仕様書の file は `bd911f8` から変えていない）。
