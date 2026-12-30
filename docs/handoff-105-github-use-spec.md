# #105 GitHub 既存コマンドの登録済み資格情報利用 仕様書 引継ぎ

- 対象: Issue [#105](https://github.com/agent-hand/superbash/issues/105)「GitHub既存コマンドの登録済み資格情報利用仕様書を作成する」
- repository: `agent-hand/superbash`
- branch: `docs/105-github-use-spec`（基点 `develop` の `585d29ab656b2cba0b5ce66f2c9ccf2c69560bd4`）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/spec-105`
- 成果物: `docs/specs/github-credential-use.md`
- PR: [#117](https://github.com/agent-hand/superbash/pull/117)（base `develop`）

新しい状態を上に足す。古い節は経緯として残す。

## 2026-12-31 第 2 版: UQ-1〜UQ-11 の決定の反映（bb-941nxf。最新）

### 実施内容

- Board の指示 `bb-941nxf`（送り主 sam-http）を開封し、受領と着手を返信した。指示は、第 1 版 `1b5369e` を実レビュー済みとし、UQ-1〜UQ-11 を最終の 1 回で整理する物である。個別 API・入出力・非露出の承認済みの範囲は #52・#109 を並行して開始できる、とする。
- 仕様書 `docs/specs/github-credential-use.md` を第 2 版（348 行）にし、commit `5dc01fbd798776537470ab999f6b2da8483f8c23` にした。変えた点:
  - 冒頭の「状態」を第 2 版にし、0 章の区分に【決定】を足した。
  - 10 章を「UQ の決定と、残る未確定」に書き換えた。行は消さず、UQ-1・UQ-6 だけを【未確定】（共通 I/F の確定待ち）、ほかの 9 件を【決定】にした。
  - UQ-1: owner の取出しは未確定のまま。5.2 の案 A・案 B は検討の材料として残し、この文書はどちらも採らない。Server 経由の GU-15・GU-16 は確定の後に行う。
  - UQ-2: 小文字への正規化で別の account が同じキーにならない物として扱う。
  - UQ-3: `account.type` は #52 の初回に公式の応答の値を照合して固定する。固定した値で無い時は失敗（5.3 の 7、E-2）。
  - UQ-4: `features` に葉の機能（`repo.create`・`release.create`）が無い時は API を呼ばずに失敗（5.3 の 8、E-4、GU-18 を追加）。
  - UQ-5: 権限は #52 の初回に公式の endpoint の資料で照合する。
  - UQ-6・UQ-11: `accessTokenExpiresAt` が無い・`null`・読めない時も API を呼ばずに失敗（F-1、GU-21 を変更）。失効・停止の失敗を成功扱いにしない（GU-28 を追加）。
  - UQ-7: asset がある時は draft で作成 → 添付 → 全件の成功で公開。部分失敗の後始末は今回作った draft だけを対象にする（F-5、GU-03・GU-25 を変更）。
  - UQ-8: 終了 code 4 の意味は保ち、manifest の説明だけを変える。
  - UQ-9: 宛先の差替えは内部の fixture の注入だけ。`upload_url` の host を厳格に確かめる（5.4、GU-27 を追加）。
  - UQ-10: `macbuild` は範囲外。

### 確認できた事実

- 仕様本文の固定 SHA は `5dc01fbd798776537470ab999f6b2da8483f8c23`（第 2 版）。この引継ぎを足す commit は、引継ぎ文書だけを変える。その commit が PR #117 の head になる。head の SHA はこの文書に書けないので、PR と Board への報告で確かめる。
- 第 2 版の commit の前の読取りで、PR #117 は `state: OPEN`、`mergeable: MERGEABLE`、`mergeStateStatus: CLEAN`、`reviews`・`comments` は空だった。Sam のレビューの記録は、Board の指示 `bb-941nxf` の本文にあるだけで、PR の上には無い。
- 試験の期待は GU-01〜GU-35 の番号の範囲で 29 件である（第 1 版から GU-18・GU-27・GU-28 を足した）。

### 変更ファイル

- `docs/specs/github-credential-use.md`
- `docs/handoff-105-github-use-spec.md`（この文書）

### 検証

- 実施: 仕様本文の機械検査（表の列の数の崩れ無し、末尾の空白 0 件、`git diff --check` の終了 code 0、古い記述の grep が 0 件、【未確定】の行が 0 章の定義・5.2 の UQ-1・10 章の UQ-1 と UQ-6 だけである事、GU の番号の重複無し）。
- 未実施: build・test の実行（仕様書だけの変更）。GU の試験の実行。GitHub の実際の挙動の実証。`bb-941nxf` が根拠に挙げた 3 つの URL（REST の release assets の資料、gh の manual、gh の `create.go`）の内容の読取り。仕様書は指示の記載をそのまま引いており、11 章にそう書いた。GitHub の画面での Markdown の表示の確認。
- 5.7 で E-4 を終了 code 4 にした事と、F-5 の `error` に書く内容は、指示に無いこの文書の【提案】である。Sam のレビューは受けていない。
- #89 第 12 版の照合を割り当てた子の実行の結果は、この版にも反映していない。

### 残作業・阻害要因

- 第 2 版の本文への Sam のレビューは受けていない。指示は「追加文書反復なし」とするので、指摘が無い限り版を重ねない。
- UQ-1（owner の取出し）と UQ-6（更新した token を保存し直す I/F）は、共通 I/F の確定待ちである。この文書の側では進めない。
- #52 の初回に送った照合: `account.type` の値、各操作と asset の添付の権限、gh の `create.go` の手順と後始末の細部（`--draft` を付けた時の最後の更新の有無、同じ basename の asset を含む）。
- Board への最終の SHA の報告は、この commit の push の後に送る。送信の結果はこの文書に書いていない。
- PR #117 の merge はしていない。

### 次に再開する手順

1. `gh pr view 117 --repo agent-hand/superbash --json state,mergeable,headRefOid,reviews,comments` で、PR の状態とレビューを読む。
2. Board の未読があれば `check_messages` で読み、受領を返す。
3. 共通 I/F の側で UQ-1・UQ-6 が決まった時は、10 章の 2 行を【決定】に書き換え、5.2・5.6・8.3・8.4 を合わせ、版を上げる。
4. #52・#109 は、仕様本文の固定 SHA `5dc01fb` を参照して始める。

## 2026-12-31 草案・第 1 版の PR 提出（bb-xoykle。古い状態。上の節が最新）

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
