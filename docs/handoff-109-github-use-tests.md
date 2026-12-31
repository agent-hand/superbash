# 引継ぎ: #109 GitHub 既存コマンドの登録済み資格情報の利用の独立試験コード

## 2026-12-31 追記1（最新の状態。PR #136 を提出し、Sam のレビュー待ち）

- 対象: Issue #109、PR #136（https://github.com/agent-hand/superbash/pull/136）、worktree `repo/test-109`、branch `test/109-github-use`、base `integration/80-12-1-github-use`（#80 項目 12.1）。
- 受けた指示: Board の instruction `bb-nu0upb`（from `sam-http`、2026-12-30T17:39:33Z）。受領と着手報告は返信済み。
- 基準の仕様: `docs/specs/github-credential-use.md` 第 2 版、固定 SHA `5dc01fbd798776537470ab999f6b2da8483f8c23`（PR #117。PR #117 の head は `72dd3b6` で、固定 SHA とは別）。写しは `.scratch/109-spec/github-credential-use.5dc01fbd.md`（worktree の外）。
- 試験の固定 SHA: `134b3e1f9a085d8952b735a9d234819619f8847d`。これ以降の commit はこの引継ぎ文書だけ。

### 実施した事

- 旧担当の未 commit の成果（`publish.test.js` の変更、未追跡の `github-use.test.js`・`helpers/github.js`・`helpers/github-fixture.mjs`）を `.scratch/109-preserve-20261231-024027/`（patch と tar）へ退避してから引き継いだ。
- 読取だけの子 2 件で独立照合を行った。
  - 仕様と試験の照合: 仕様 8 章の期待に対する欠落は報告されなかった。葉が何もしなくても通る assert が挙がった。
  - #52 側の根拠の照合（公式 REST 資料、2026-12-31 取得）: `account.type` は利用者の例が `User`、organization の例が `Organization`。repo 作成は Administration (write) または Repository creation (write)。release の作成・更新は Contents (write)（workflow file を変える commit を指す時は Workflows (write) も）。
- 照合を受けて、GU-22・28、GU-24、GU-27、GU-31、GU-33、GU-34 に assert を足した（request が届いた事、接続を試みた事、合成の server が 307 を返した事、部分失敗を実際に起こす事、応答の message を error に残す事）。helper の偽 server は返した status を request の記録に残す。
- `exitcodes.test.js`・`publish.test.js` の、github の終了 code 4 の説明の期待を「資格情報の不足（道具の名前を挙げない）」へ変えた（仕様 5.7・UQ-8）。
- `gh issue develop` で Issue #109 に branch を正式リンクし、通常の push で `134b3e1` を送り、PR #136 を作った（draft で無い）。PR 本文の先頭は `Closes #109`。
- Issue #109 の本文のチェックは、この追記の commit の後に行う（T1〜T4・E1〜E3。E4 は Sam の承認待ちで未チェック）。結果は下の「追記の後の操作」を見る。

### 変更 file

- `packages/commands/tests/github-use.test.js`（新規、27 件）
- `packages/commands/tests/helpers/github.js`（新規）
- `packages/commands/tests/helpers/github-fixture.mjs`（新規）
- `packages/commands/tests/publish.test.js`（gh の argv を見る 3 件を削除、終了 code 4 の期待を変更）
- `packages/commands/tests/exitcodes.test.js`（github の葉の道具を空に、終了 code 4 の期待を変更）
- `docs/handoff-109-github-use-tests.md`（この文書）
- 製品コード（`packages/commands/tests/` の外）の変更は 0 件。

### 検証（local、`packages/commands` で `node --test`。実施済み）

| 対象 | tests | pass | fail | skipped |
|---|---|---|---|---|
| worktree（葉は gh を起動する旧実装） | 161 | 131 | 29 | 1 |
| #52 の未 commit の差分の退避（`scratch-52/impl-52-uncommitted-20261231-023832.patch`、tests を除く）を当てた写し `.scratch/109-verify-20261231-024758` | 161 | 160 | 0 | 1 |

- Red の 29 件: `github-use.test.js` 26 件（通るのは GU-05 だけ）、`exitcodes.test.js` 2 件、`publish.test.js` 1 件。ほかの試験の失敗は無い。
- この結果は commit の直前の作業 tree で取った。commit `134b3e1` はその tree をそのまま入れた物で、commit の後の再実行はしていない。
- `git diff --check` は通った。Actions の run は 0 件（`gh run list --branch test/109-github-use`）。

### 未実施・未確認

- PR #134（#52 の実装）の head に対する試験の実行。写しの結果は退避 patch に対する物。
- GU-15・GU-16（Server 経由）、UQ-1・UQ-6（未決）。指示により試験していない。
- GU-24 の時間切れ、GU-25 の後始末の request の有無（「行うなら今回の draft だけ」だけを確かめる）。
- organization への installation で `account.type` が `Organization` になる公式の例。helper の `ACCOUNT_TYPE` の「仮の値」の注記は残した。
- asset の添付（Upload a release asset）の細粒度の権限。公式の Upload の節に記載が無かった。
- PR #136 の `closingIssuesReferences` は空（base が default branch で無い）。branch の正式リンクは `gh issue develop --list 109` に出る。
- fixture は `globalThis.fetch` と `dns.lookup` だけを包む。葉が `node:https`・`node:net`・`undici` の別の入口・`dns.resolve` を直接使う実装は検出しない（未対応）。
- 試験が仕様 5.5 の「#52 の初回の照合で固定」より先に固定している点（PR 本文に列挙）への Sam の判断。
- Sam による `134b3e1` のレビュー・承認は未受領。E4（承認済み固定 SHA の引渡し）は未完了。

### 追記の後の操作（この commit には結果を書けない物）

- Issue #109 の本文のチェック、Board への `bb-nu0upb` の reply、`sam-http` への報告は、この追記の commit と push の後に行う。成否は次の追記か、Issue・PR の現状で確かめる。

### 追記の後の操作の結果（2026-12-31 に追記。この節が最新）

- 引継ぎ文書の commit `aebb1fef1dedb36c381eb6f02ddce3331551eb11` を通常の push で送り、remote と一致を確かめた。`134b3e1` との差はこの文書だけ。この節の追記で head はもう 1 つ進む（これも文書だけ）。
- Issue #109 の本文: T1〜T4・E1〜E3 をチェックし、読み戻しで確かめた。E4 は未チェック（Sam の承認待ち）。変更前の本文は `.scratch/109-issue-body-before.md`（worktree の外）。
- レビュー提出の報告: Board へ `bb-nu0upb` の reply、`sam-http` へ同じ内容の要約を送った（delivery は pull）。送信の結果は 2 件とも「Message sent」。相手の開封は確かめていない。
- PR #136 は OPEN、draft で無い、`statusCheckRollup` は空。Actions の run は 0 件。
- 作業はここで止めている。次は「再開の手順」の 2 から。

### 追記2（2026-12-31。この節が最新。commit 後の再実行と PR #134 の head での実行）

上の「検証」の「commit の後の再実行はしていない」と、「未実施・未確認」の「PR #134 の head に対する試験の実行」は古い状態。次のとおり実施した（local、各写しの `packages/commands` で `node --test`。写しは `.scratch/109-final-20261231-025705/`、worktree の外）。

| 対象 | tests | pass | fail | skipped |
|---|---|---|---|---|
| `git archive 134b3e1` の clean な写し（葉は gh を起動する旧実装） | 161 | 131 | 29 | 1 |
| PR #134 の head `71e8a0cfd64607fc68293e2d0af34d912d00a22c` の `packages/commands` に、`134b3e1` の試験 5 file を重ねた写し | 161 | 160 | 0 | 1 |

- clean な写しの失敗 29 件の題名は、commit 直前の作業 tree の結果と同じ（`github-use.test.js` 26 件、`exitcodes.test.js` 2 件、`publish.test.js` 1 件）。
- PR #134 は `tests/exitcodes.test.js` を自分でも変えている。上の写しでは、その file を `134b3e1` の版で上書きした。PR #134 の版の試験 file との差の中身は読んでいない。
- PR #134 は実行の時点で OPEN・draft。head が進めば、この結果は当てはまらない。
- 実行の時点で `check_messages` は新着無し、PR #136 の reviews・comments は 0 件。Sam の承認は未受領で、E4 は未完了のまま。
- PR #136 の本文の「PR #134 の head に対しては実行していない」の行は、この追記の commit の後に置き換える。成否は PR の本文で確かめる。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/test-109`、`git status -sb`、`git log --oneline -3` を確かめる（試験は `134b3e1`、その上は文書だけ）。
2. `check_messages` と `gh pr view 136 --repo agent-hand/superbash --json headRefOid,reviews,comments,isDraft` で現状を読む。
3. 指摘があれば同じ branch へ commit を足す（force push はしない。承認済みの期待は Sam の承認無しに変えない）。
4. Sam の承認を受けたら、承認済みの固定 SHA を #52 の担当へ引き渡し（Issue #52 か PR #134 へコメント）、Issue #109 の E4 をチェックする。merge・close は親の Sam。

### 追記3（2026-12-31。この節が最新。Board の指示 `bb-ma9jiz` による試験の補強）

指示（Sam 由来、Board の中継）: #52 の製品に触れず、独立の test code だけを 1 回修正し、#52 の固定 head との合成の全件を 1 回実行し、PR #136 の Development を `addCloseIssueReferences` で link して両側を読み戻し、固定 SHA と結果を提出して終了する。

変更は `packages/commands/tests/github-use.test.js` だけ。試験の commit は `aa8ca2c110835a9bd4920b2292232bd0dc509ef8`（Sam の承認はまだ無い。前の固定 SHA `134b3e1` はこの commit で置き換わる）。

- GU-25（2 本）: 今回作った draft の DELETE をちょうど 1 回必須にした（宛先の host・path・Authorization も見る）。既存の release（id 77）・tag を消さない事、今回の draft が残っていない事、`error` に HTTP status（422）がある事、応答の body（合成の目印の文字列）が stdout・stderr に無い事を確かめる。
- GU-25（追加 1 本）: 明示の `--draft` で 2 つ目の asset の添付が失敗した時、DELETE は 0 回で、その release は draft のまま残る。
- GU-12: 複数行の JSON の事例を 2 つ足した（整形した 1 つの object、正しい 1 行の後に別の行）。終了 code 4、request は 0 回。
- GU-31（追加、token の形ごとに 1 本）: 応答の message の中で token の前の詰め物を 0〜520 文字、5 文字刻みで動かし、token の 6 文字の断片が出力に無い事を確かめる。切り詰めの位置は試験では固定していない。
- 注記: `account.type` の 2 つの値、request の JSON のキー、公開への更新（PATCH で `draft: false`）、後始末の形は、公式資料の応答例・既存の gh の source・合成の server で確かめた物を採っており、実際の GitHub での実証は未確定、と試験 file に書いた。

検証（local、1 回）:

| 対象 | tests | pass | fail | skipped |
|---|---|---|---|---|
| PR #134 の head `71e8a0cfd64607fc68293e2d0af34d912d00a22c` の `git archive` の写しに、この worktree の `tests/` を重ねた物（`packages/commands` で `node --test`、node v24.16.0） | 164 | 163 | 0 | 1 |

- 写しは `.scratch/109-bbma9jiz-run-20261231-030021/`（worktree の外）、記録は同じ dir の `all.log`。
- 実行は commit の前の作業 tree の試験で行った。commit した file は同じ内容。commit の後の再実行はしていない。
- この実行の前に 1 回、shell の変数の書き誤りで止まった（構文確認だけ通り、`node --test` は実行されていない）。
- GU-12、GU-25 の 3 本、GU-31 の 4 本は合格。

古くなった記載: 上の「未実施・未確認」の「GU-25 の後始末の request の有無（行うなら今回の draft だけ）」は古い。今は DELETE 1 回を必須にしている。

未実施・未確認（追記3 の時点）:

- 補強後の試験を、葉が旧実装（gh を起動）の clean な写しで実行していない。
- GU-24 の実際の時間切れ、UQ-1・UQ-6、GU-15・GU-16（指示により試験しない）。
- 実際の GitHub での実証（実 API は使っていない）。
- PR #134 の版の `exitcodes.test.js`・`publish.test.js` と、こちらの版の差の中身は読んでいない（写しではこちらの版で上書きした）。
- PR #134 の head が `71e8a0c` から進めば、上の結果は当てはまらない。
- Sam の承認は未受領。E4 は未完了。

この commit の後に行う操作（結果はここに書けない）: PR #136 と Issue #109 の `addCloseIssueReferences` による link と両側の読み戻し、Board への `bb-ma9jiz` の reply、`sam-http` への報告。成否は PR・Issue の現状と次の追記で確かめる。

再開は上の「再開の手順」のとおり。固定 SHA は `aa8ca2c110835a9bd4920b2292232bd0dc509ef8` と読み替える。

### 追記4（2026-12-31。この節が最新。追記3 の後の操作の結果）

- push: 試験の commit `aa8ca2c110835a9bd4920b2292232bd0dc509ef8` と追記3 の文書の commit `b9d600542ed0ddd2c0ec9417912605d438b7dac7` を通常の push で送り、local と remote の一致を確かめた。この追記で head はもう 1 つ進む（文書だけ）。
- Development の link: GraphQL の `addCloseIssueReferences`（Issue #109、PR #136）を 1 回実行し、エラー無しの応答を受けた。読み戻しで、PR #136 の `closingIssuesReferences` に #109、Issue #109 の `closedByPullRequestsReferences` に PR #136 が出る事を確かめた。上の「未実施・未確認」の「`closingIssuesReferences` は空」は古い。取り消すなら `removeCloseIssueReferences`。
- PR #136 の本文（固定 SHA の行と、PR #134 の head での実行の行）: 更新を試みたが、読み戻しが送った本文と一致しない（未確認）。変更前の本文は `.scratch/109-pr136-body-before-bbma9jiz.md`（worktree の外）。本文のほかの行（前の固定 SHA `134b3e1` の時点の件数など）は直していない。
- 読み戻しの時点で PR #136 は OPEN、draft で無い、reviews・comments は 0 件。Issue #109 は OPEN。
- Board への `bb-ma9jiz` の reply と `sam-http` への報告は、この追記の commit と push の後に送る。成否はここに書けない。
- 作業はここで止める（指示は「提出して終了」）。Sam の承認は未受領、E4 は未完了。再開は「再開の手順」の 2 から。固定 SHA は `aa8ca2c110835a9bd4920b2292232bd0dc509ef8`。

### 追記5（2026-12-31。この節が最新。PR #136 の本文の読み戻しの取り直し）

- 追記4 の「読み戻しが送った本文と一致しない（未確認）」は古い。取り直した本文と送った本文の差は、末尾の空行 1 行だけだった（空行を無視した diff で一致）。8 行目（固定 SHA）と 27 行目（PR #134 の head での結果）は置き換わっている。
- 本文のほかの行（前の固定 SHA `134b3e1` の時点の件数の表）は直していない。
- Board への `bb-ma9jiz` の reply と `sam-http` への報告は、この追記の push の後に送る。成否はここに書けない。
- 固定 SHA（試験）は `aa8ca2c110835a9bd4920b2292232bd0dc509ef8`。その上の commit は文書だけ。Sam の承認は未受領、E4 は未完了。

### 追記6（2026-12-31。この節が最新。提出の送信の結果）

- Board への `bb-ma9jiz` の reply（protocol `bantou-board` 0.9.0、pull 配信）: 送信済みの応答を受けた（宛先 `bantou-board`）。Board は reply に応答を返さない決まりなので、Board 側の記録は確かめていない。
- `sam-http` への報告（pull 配信）: 送信済みの応答を受けた。Sam が読んだかどうか、返信は未確認。固定 SHA `aa8ca2c110835a9bd4920b2292232bd0dc509ef8` の承認を依頼した。
- 両方の報告には branch の head を `f4cee8af4b07578119618897d775f5ee8cccf904` と書いた。この追記の commit で head は 1 つ進む（文書だけ）。試験の固定 SHA は変わらない。
- 追記4・追記5 の「reply と報告は後で送る。成否はここに書けない」は古い。
- 作業はここで止めた（指示は「提出して終了」）。Sam の承認は未受領、E4 は未完了。未実施・未確認の項目は追記3 のとおり。
- 再開の手順: 1) `check_messages` で Sam・Board の返信を読む。2) 承認なら E4 へ進む。差し戻しなら指示の範囲で試験だけを直す。3) PR #134 の head が `71e8a0c` から進んでいたら、合成の全件を取り直す。

### 追記7（2026-12-31。この節が最新。Board の指示 `bb-8rpgnc` による GU-25 の修正）

指示（Sam 由来、Board の中継。送り主 sam-http）: 既存の PR・branch・worktree・試験を確認して再作成しない。固定仕様の第 3 版 `898621eaa4337097de7b8092b24f38be959ef421` と GU-18・GU-25 を照合し、ズレだけを直す。変更した事例だけを合成で試験する。draft の解除・merge・Actions・実 API は行わない。

確認できた事実:

- 既存の PR #136（branch `test/109-github-use`、worktree `repo/test-109`、base `integration/80-12-1-github-use` の `339b5aa46aa76305f9c19783edb7ec8ed38d1543`）を使った。再作成していない。修正の前の head は `7266951c345999d6184bc69df309b26ff548e772`。
- 修正の前の読み取りで、PR #136 は OPEN、draft で無い、`mergeable` は MERGEABLE、`mergeStateStatus` は CLEAN、`reviewDecision` は空。`closingIssuesReferences` に #109、Issue #109 の `closedByPullRequestsReferences` に PR #136。
- 固定仕様 `898621e` は統合先の祖先。branch の merge-base は `0ab2d5d92ca344707c5a59c65c941515d960fe63` で、統合先の取込みはしていない。
- GU-18 は第 3 版と一致（終了 code 4、request は 0 回）。変更していない。
- GU-25 は第 3 版とズレていた: 修正の前の 3 本は、`error` に asset の basename（`b.zip`）と HTTP status（422）がある事を必須にしていた。第 3 版の 5.7 F-5 は、`error` を既存の形と固定の文（失敗した段、今回の draft を後始末できたかどうか）だけにし、応答の message・body、asset の basename・path を入れない。

変更は `packages/commands/tests/github-use.test.js` だけ（製品コードは無し）。試験の commit は `a478143af92d5bfc4578e7e5adfde13af88b7d4a`。前の固定 SHA `aa8ca2c110835a9bd4920b2292232bd0dc509ef8` はこの commit で置き換わる。Sam の承認はまだ無い。

- 外した期待: `error` に `b.zip` がある事、`error` に 422 がある事（3 本）。
- 足した期待: `error` に、応答の body の目印・asset の basename（`a.zip`、2 つ目の asset）・作業 dir の path と名前・token の断片が無い事。
- 足した事例: 2 つ目の asset の名前に合成の token の文字列を含めた物（添付の失敗、公開への更新の失敗）。
- 足した試験 1 本: `error` が固定の文である事。HTTP status と asset の名前を変えても同じ文で、失敗した段（添付／公開への更新）と後始末の成否（DELETE に 500 を返す）で文が変わる。
- 後始末の期待（今回の draft だけを DELETE 1 回、既存の release 77 と tag を消さない、明示の `--draft` は消さない）は変えていない。
- file の先頭の注記の基準を第 3 版に直し、古い注記（GU-25 の後始末の有無は未固定）を直した。
- GU-25 は 3 本から 6 本になった。file 全体の件数は数え直していない。

検証（local、1 回。commit の前の作業 tree の試験で実行。commit した file は同じ内容）:

| 対象 | tests | pass | fail |
|---|---|---|---|
| PR #134 の head `71e8a0cfd64607fc68293e2d0af34d912d00a22c` の `git archive` の写しに、この worktree の `tests/` を重ねた物で、`node --test --test-name-pattern='GU-25' tests/github-use.test.js`（node v24.16.0） | 6 | 2 | 4 |

- 合格 2 本: 公開への更新が失敗する事例（asset の名前が通常の物、token を含む物）。
- 失敗 4 本: 2 つ目の asset の添付が失敗する事例 2 本、固定の文の試験、明示の `--draft` の事例。失敗の文は 4 本とも「F-5 の error に asset の basename・path・token の断片がある」で、`error` に 2 つ目の asset の basename が入っている事による。PR #134 の head `71e8a0c` は、この点で第 3 版の F-5 を満たしていない（#52 の側の未達。こちらでは製品コードを直さない）。
- 写しは `.scratch/109-bb8rpgnc/combo/`、記録は `.scratch/109-bb8rpgnc/gu25.log`、修正の前の試験 file は `.scratch/109-bb8rpgnc/github-use.test.before.js`（どれも worktree の外）。

未実施・未確認（追記7 の時点）:

- 固定の文の試験は、最初の添付の失敗の事例で止まったので、その先（HTTP status が違っても同じ文か、段の区別、後始末の失敗の時の文）は 1 回も実行されていない。合成の server が DELETE への 500 の応答を期待どおりに返すかも未確認。
- 添付の失敗の 3 本・固定の文の試験が、第 3 版に合わせた実装で通る事は未確認（そういう実装がまだ無い）。
- GU-25 以外の試験は再実行していない。前の全件の結果（164 件、合格 163、失敗 0、skip 1）は `aa8ca2c` の時点の物で、GU-25 が 3 本だった時の件数である。
- 葉が旧実装（gh を起動）の clean な写しでの実行、GU-24 の実際の時間切れ、UQ-1・UQ-6、GU-15・GU-16、実際の GitHub での実証は、追記3 のとおり未実施。
- Sam の承認は未受領。E4 は未完了。

古くなった記載: 追記3 の「`error` に HTTP status（422）がある事」と、追記4〜6 の固定 SHA `aa8ca2c` は古い。

この commit の後に行う操作（結果は次の追記に書く）: 通常の push、PR #136 の本文の固定 SHA と結果の更新、Board への `bb-8rpgnc` の reply、`sam-http` への報告。

再開の手順: 1) `check_messages` で Sam・Board の返信を読む。2) 承認なら E4 へ進む。差し戻しなら指示の範囲で試験だけを直す。3) PR #134 の head が `71e8a0c` から進んでいたら、GU-25 の 6 本を合成で取り直す（上の command）。4) 固定の文の試験が通らない時は、合成の server の DELETE への 500 の応答から確かめる。

### 追記8（2026-12-31。この節が最新。追記7 の後の操作の結果）

- push: 試験の commit `a478143af92d5bfc4578e7e5adfde13af88b7d4a` と追記7 の文書の commit `a9eaab58971b159767965d6c3a5fdeebc5061374` を通常の push で送り、local と remote の一致を確かめた。この追記で head はもう 1 つ進む（文書だけ）。試験の固定 SHA は変わらない。
- PR #134 の実装の確認: `src/github/lib/github.ts:261` は、添付の失敗の `error` に asset の basename を入れている（`asset の添付が失敗（${name}）: ...`）。238 行目の注記も「固定の識別情報（HTTP status・asset の basename）」と書いている。追記7 の失敗 4 本の理由と一致する。読んだのは grep に出た行だけで、ほかの行は読んでいない。
- PR #136 の本文: 7 行目（基準の仕様を第 3 版 `898621e` へ）、8 行目（試験の固定 SHA を `a478143` へ）を置き換え、GU-25 の 6 本の結果の行を 1 行足した。読み戻しは送った本文と一致した（空行の差を無視した diff）。本文のほかの行（変更 file の「27 件」、現行の結果の表、全件 164 件の行）は `aa8ca2c` 以前の時点の物のままで、直していない。変更前の本文は `.scratch/109-bb8rpgnc/pr136-body-before.md`（worktree の外）。
- 本文の更新の後の読み取りで、PR #136 は OPEN、draft で無い（元から。解除の操作はしていない）、`mergeable` は MERGEABLE、`mergeStateStatus` は CLEAN、`reviewDecision` は空、head は `a9eaab5`、`closingIssuesReferences` に #109。Issue #109 は OPEN で、`closedByPullRequestsReferences` に PR #136。merge はしていない。
- Board への `bb-8rpgnc` の reply（protocol `bantou-board` 0.9.0、pull 配信）: 受領、途中の確認結果、結果の提出の 3 回、どれも送信済みの応答を受けた。Board 側の記録は確かめていない。
- `sam-http` への報告（pull 配信）: 送信済みの応答を受けた。Sam が読んだかどうか、返信は未確認。固定 SHA `a478143` のレビューと承認、PR #134 の basename の件の扱いの判断を依頼した。
- 両方の報告には branch の head を `a9eaab5` と書き、「この後、引継ぎ文書だけの commit が 1 つ増える」と書いた。
- 追記7 の「この commit の後に行う操作（結果は次の追記に書く）」は古い。結果は上のとおり。
- 作業はここで止めた。Sam の承認は未受領、E4 は未完了。未実施・未確認の項目は追記7 のとおり。
- 阻害要因: PR #134 の head `71e8a0c` が第 3 版の F-5（`error` に basename を入れない）を満たしていないので、GU-25 の 4 本は #52 の側の修正まで通らない。#52 の担当へ伝える経路は Board・Sam の判断待ち。
- 再開の手順: 追記7 の「再開の手順」のとおり。固定 SHA は `a478143af92d5bfc4578e7e5adfde13af88b7d4a`。
