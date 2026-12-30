# #105 GitHub 既存コマンドの登録済み資格情報利用 仕様書 引継ぎ

- 対象: Issue [#105](https://github.com/agent-hand/superbash/issues/105)「GitHub既存コマンドの登録済み資格情報利用仕様書を作成する」
- repository: `agent-hand/superbash`
- branch: `docs/105-github-use-spec`（基点 `develop` の `585d29ab656b2cba0b5ce66f2c9ccf2c69560bd4`）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/spec-105`
- 成果物: `docs/specs/github-credential-use.md`
- PR: [#117](https://github.com/agent-hand/superbash/pull/117)（base `develop`）

新しい状態を上に足す。古い節は経緯として残す。

## 2026-12-31 草案・第 1 版の PR 提出（bb-xoykle。最新）

### 実施内容

- Board の指示 `bb-xoykle`（送り主 sam-http）を開封し、受領と着手を返信した。指示は、#105 の仕様書の作成だけを行い、PR を固定 SHA で提出して作業を終える事である。
- 現行の GitHub コマンドを棚卸しした（基点 `585d29a` のコード・manifest・試験）。読取りの一部は子の実行に割り当て、親が統合した。
- 仕様書 `docs/specs/github-credential-use.md`（334 行。草案・第 1 版）を書いた。
- 作業の途中で #100 の登録仕様が第 2 版（`4d8b6de08f2ea7e97be5543cfacde2858e579e10`。Sam の決定 `bb-4zosue` を反映）へ進んだので、第 1 版の未確定として引いていた箇所を第 2 版の 10.1 の【決定】に合わせて直した。
- 仕様書を commit `1b5369e7879e4164e01c9dfe02a7a27fce364314` にした。
- Issue #105 に紐付いた branch を GraphQL の `createLinkedBranch` で基点 `585d29a` に作り、そこへ fast-forward で push した（force 無し）。
- PR #117 を作った（base `develop`、本文の先頭は `Closes #105`）。

### 確認できた事実

- 仕様本文の固定 SHA は `1b5369e7879e4164e01c9dfe02a7a27fce364314`。この引継ぎを足す commit は、引継ぎ文書だけを変える。
- PR #117 の作成の直後の読取りで、`state: OPEN`、`headRefOid` は `1b5369e`、`mergeable` は `UNKNOWN` だった。
- Issue #105 の `linkedBranches` に `docs/105-github-use-spec` がある。同じ読取りで `closedByPullRequestsReferences` は空だった。repository の既定 branch は `main` で、PR の base は `develop` である。空である理由は確かめていない。
- #100 の仕様書 `docs/specs/github-credential-registration.md` は、`4d8b6de`・`72afc2a6cd190fbe5284690d2a897a68c79e4e19`・`develop` の `0ab2d5d92ca344707c5a59c65c941515d960fe63`（PR #115 の merge）の間で差分が無い。remote の branch `docs/100-github-credential-spec` は、読んだ時点で無かった。
- `develop` は `585d29a` から `0ab2d5d` へ 3 commit 進んでいる（#101・#99・#100 の仕様書）。この PR のファイルと重なる変更は無い。取込み（merge・rebase）はしていない。

### 変更ファイル

- `docs/specs/github-credential-use.md`（新規）
- `docs/handoff-105-github-use-spec.md`（新規。この文書）

### 検証

- 実施: 仕様本文の機械検査（表の列の数、末尾の空白、`git diff --cached --check`、UQ・F の記号の参照、古い版への参照の grep）。#100 の仕様書の 3 つの commit の間の差分の照合。
- 未実施: build・test の実行（仕様書だけの変更）。試験の期待 GU-01〜GU-35 の実行。GitHub の実際の挙動の実証（1 件も行っていない）。GitHub の公式資料の読み直し（公式資料に基づく記述は #100 第 2 版の引用である）。#100 第 2 版の全文の通読（読んだのは 4.1・5.1・6 章・7.3・9 章・10 章）。現行の gh の部分失敗の時の挙動の確認。GitHub の画面での Markdown の表示の確認。
- #89 第 12 版の共通受渡しの照合を割り当てた子の実行は、完了の報告を返す前に親の推論セッションが切り替わった。4 章の【#89】の記述は、親が `41a857d8b74583b1d1c8021ad7c963fcd636695f` の該当の節を読んで書いた物で、子による独立の照合の結果は反映していない。
- 行っていない事: Actions の実行、実秘密の読み出し、実際の認可、GitHub への release・repository の作成。

### 残作業・阻害要因

- Sam の仕様レビューと承認（Issue #105 の E3）は未達である。
- Sam の判断が要る点は、仕様書 10 章の UQ-1〜UQ-11。主な物は UQ-1（owner から `targetKey` を作る変換の場所。`targetBinding` への欄の追加は #89 の I/F の変更になる）、UQ-6（更新した token を保存し直す I/F）、UQ-7（部分失敗の時の release の後始末）、UQ-8（終了 code 4 の意味の書き換え）。
- Board への提出の報告は、この commit の push の後に送る。送信の結果はこの文書に書いていない。
- PR #117 の merge 可否（`mergeable`）は、作成の直後は `UNKNOWN` だった。

### 次に再開する手順

1. `gh pr view 117 --repo agent-hand/superbash --json state,mergeable,headRefOid,reviews,comments` で、PR の状態とレビューを読む。
2. Sam のレビューの指摘があれば、worktree `repo/spec-105` で `docs/specs/github-credential-use.md` を直し、冒頭の「状態」の版を上げ、新しい固定 SHA を PR の本文とこの文書に書く。
3. UQ が決まった時は、10 章の行を消さずに【決定】として書き換え、5 章・8 章の該当の節を合わせる。
4. `develop` との衝突が出た時だけ取り込む。今の時点では重なるファイルは無い。
