# 引継ぎ: #100 GitHub App 個別登録の詳細仕様

## 2026-12-31 追記3（最新の状態。成果を報告済み、Sam のレビュー待ち）

- worktree・branch・PR は追記2 と同じ。この追記の commit で PR #115 の head は `ac4ad56` から 1 つ進む。変更はこの文書だけで、仕様書 `docs/specs/github-credential-registration.md` の内容は `ac4ad56` の時点と同じ。
- 実施内容:
  - 成果の報告を送った。Board へは `bb-7u4nw5` への reply、Sam へは通常の message（どちらも agent-messenger、delivery は pull）。送信の結果は「Message sent」で、相手の開封は確かめていない。報告した固定 SHA は `ac4ad56efafec3b711cff51935bdabee5c074c81`。
  - 仕様書の 3 章の参照を、基点 `fcd3e4b` と同じ内容の worktree の file で 1 つずつ確かめ直した。`file:行` の形の参照 15 件、`,` で続けた行（`lib/github.ts` の `50`・`61`・`41-43`・`64-66`）、manifest の記述（`github` の key は `category`・`description`・`name`・`subcommands`・`tool`・`version` で `register` は無い。`gitea` の `register` は `submit.command` が `gitea credential register`、欄は `url` と `password` 型の `token`）の全てが、仕様書の記述と合っていた。仕様書の修正は無い。
  - PR #115 の本文の「3 章の行番号はサブエージェントの報告による」の行を、確かめ直した旨に直した。
- 確かめた事実（追記2 の後）: PR #115 は draft・OPEN で、review と comment は 0 件。agent-messenger の未読は 0 件。
- 未実施（追記2 から変わらない物）: GitHub の実際の挙動の実証、試験、公式資料と #89 v12 の全文の通読、第三者による仕様書のレビュー。PR の `closingIssuesReferences` が空である原因の確認。
- 残作業・阻害要因: 追記2 と同じ（Sam のレビューと承認、GQ-1〜GQ-19、E4）。
- 再開の手順: 追記2 の手順 1〜4 と同じ。手順 2 の報告は送信済みなので、返信の有無だけを確かめる。

## 2026-12-31 追記2（古い状態。追記3 で一部が置き換わった。「未実施」の 3 章の行番号と、報告の送信は実施済み）

- worktree: `repo/spec-100`、branch: `docs/100-github-credential-spec`（`origin` へ push 済み）。基点は `develop` の `fcd3e4b`。
- PR: [#115](https://github.com/agent-hand/superbash/pull/115)（draft、base `develop`）。merge していない。
- 指示の経路: bantou-board の instruction。`bb-7u4nw5`（最初の指示）、`bb-hk65ps`（範囲の縮小。from `sam-http`）。
- 実施内容:
  - 仕様書を 0〜11 章まで書いた（406 行）。範囲は、登録の流れ、credential の型と対象キー、期限・refresh、登録時に必要な権限まで。通常コマンドの利用側は #105 で、9 章に根拠を引き継いだ。
  - commit `d0ae0ef` で `docs/specs/github-credential.md` として足し、次の commit（この文書の commit の親）で `docs/specs/github-credential-registration.md` へ改名した。理由: 指示 `bb-7u4nw5` がこの名前を指定しており、#113・#114 の仕様書も `*-credential-registration.md` である。改名の commit の本文の変更は、自己参照の名前だけ。
  - draft PR #115 を作成した（本文に `Closes #100`）。
  - Issue #100 の T1〜T4 と E1〜E3 をチェックした（2026-12-30T16:09:07Z）。E4（Sam 承認の固定 SHA の引渡し）は付けていない。
- 確かめた事実:
  - #89 v12 `41a857d8b74583b1d1c8021ad7c963fcd636695f` の `credential-sequence.md` の blob は、基準図 `b4774e9` の物と同じ（`d4680ec27dbff285e4362326c2c71caf7f748f25`）。
  - Issue #100 の `linkedBranches` に branch `docs/100-github-credential-spec` が載っている（Development の紐付け）。
  - PR #115 の `closingIssuesReferences` は空である。repository の既定 branch は `main` で、PR の base は `develop`。#113・#114 も同じく空。原因は確かめていない（base が既定 branch で無い事による、と推定している）。`develop` への merge で Issue #100 が自動で閉じるかは未確認。
  - 仕様書の機械的な点検: 残りの目印（comment・「未記載」・「作成中」）無し、表の列数の不一致無し、GQ-1〜GQ-19 が 10 章に定義されている。
- 変更ファイル: `docs/specs/github-credential-registration.md`（新規）、この文書（新規）。コード・テスト・配備の変更は無い。
- 検証:
  - 実施: 上の機械的な点検、blob の一致、push 後の `git ls-remote`、PR の状態の読み取り。
  - 未実施: GitHub の実際の挙動の実証（1 件も無い。Issue の範囲外）。試験（8 章は条件の表だけ）。公式資料の全文の通読。#89 v12 の全文の通読。3 章の行番号の 1 つずつの確かめ直し（サブエージェントの報告による）。第三者による仕様書のレビュー。
- 残作業・阻害要因:
  - Sam のレビューと承認。文書の【提案】は承認の前は確定で無い。
  - 未確定は仕様書の 10 章の GQ-1〜GQ-19。流れの成立に関わる物は、GQ-7（インストール URL の `state` が setup URL への redirect に付いて戻るか）、GQ-14（refresh を誰が実行し誰が保存し直すか。読んだ範囲の #89 v12 に I/F が無い）、GQ-2（release の asset のアップロードに要る権限）。
  - E4: 承認された固定 SHA を、登録の試験・実装と #105 へ引き渡す。
  - Sam と Board への成果の報告は、この文書の commit の後に送る。送信の成否はこの文書に反映していない。
- 再開の手順:
  1. `gh pr view 115 --repo agent-hand/superbash --json headRefOid,isDraft,state,reviews,comments` で PR の状態とレビューを読む。
  2. agent-messenger の未読を `check_messages` で読み、成果の報告（`bb-7u4nw5` への reply）が届いているかを確かめる。届いていなければ送る。
  3. レビューの指摘があれば、仕様書を直して同じ branch へ commit を足す（force push はしない）。
  4. 承認されたら、Issue #100 の E4 をチェックし、固定 SHA を #105 と登録の試験・実装の Issue へ伝える。merge と後片付けは Sam が行う。

## 2026-12-31 追記1（古い状態。追記2 で置き換わった）

- この時点では、仕様書は `docs/specs/github-credential.md` の名前で 0〜4.4 章までで、commit・push・PR は無かった。
- 範囲の縮小（`bb-hk65ps`、2026-12-30T15:59:47Z）を受け、1 章を直し、4.5 章以降を書く事を残作業としていた。これらは追記2 で実施済み。
- この時点の未確定のうち、release asset upload の必要権限（GQ-2）、G-1 で 2 つの見出しに載る endpoint の権限（GQ-1）、個人アカウントでの installation access token による repo 作成（GQ-3）は、追記2 の時点でも未確定である。
