# 引継ぎ: #52 既存の GitHub command を登録済み資格情報と REST API で実行する

- Issue: #52（OPEN）
- worktree: `repo/impl-52`、branch: `feat/52-github-api`（起点 `origin/develop` `0ab2d5d`。指示の名前は `feat/52-github-use` だが、既存の成果を保全してこの名前のまま使った）
- PR: [#134](https://github.com/agent-hand/superbash/pull/134)（draft、base `integration/80-12-1-github-use`、`Closes #52`）
- 仕様: #105（PR #117 の `5dc01fbd` の `docs/specs/github-credential-use.md`）、#89、#100。仕様書はこの branch の base には無い。
- 指示の元: bantou-board（着手確認 `bb-zxf5bo` に受領と途中経過を返信済み）

## 2026-12-31（JST）追記 5 最新: 指示 `bb-l75ygr` の対応（PR #159 の close 参照、#96 最終候補との照合、Schema の照合）

- 対象: 枝 `feat/52-github-use-adr-0001`、worktree `repo/impl-52-adr`、draft PR #159（base `integration/80-12-1-github-use`）。
- 製品候補は `8aae589529a69a68afcad0589788f6995de4fa3f` のまま。この追記は docs だけの commit で、製品の file は変えていない。

### 実施した内容

- 指示 `bb-l75ygr`（送り主 bantou-board、protocol bantou-board）を受領し、返信した。
- 前の報告の訂正を Board へ送った: PR #159 の head は `8aae589` ではなく `9016305816050412a7b0f9fe9d6969ce9a811979`（追記 4 の docs だけの commit）だった。
- GraphQL の `addCloseIssueReferences`（`issueId` `I_kwDOV2rQLs8AAAABsXJH5Q`、`pullRequestIds` `PR_kwDOV2rQLs8AAAABbrnpMw`）を 1 回実行した。応答は `{"data":{"addCloseIssueReferences":{"clientMutationId":null}}}`。
  - その前の 1 回は、入力欄の名前を `pullRequestId`・`issueIds` と想定した事前条件で止まり、mutation は送っていない。正しい欄は `issueId`・`pullRequestIds`。
- #96 の候補 `a51a877` と最終 `de827c5` を `git diff --name-status` と blob の SHA で照合した（読み取りだけ。再 build・再試験はしていない）。
- JSON Schema の照合を python の `jsonschema`（`/tmp/sv52` の使い捨て環境）で実行した。

### 確認できた事実（読み戻し）

- PR #159: OPEN、draft、`closingIssuesReferences` に #52 が在る。
- Issue #52: OPEN。`closedByPullRequestsReferences`（全件と `userLinkedOnly:true` の両方）に #134 と #159 が在る（どちらも OPEN、base `integration/80-12-1-github-use`）。`ConnectedEvent` は 2026-12-30T22:58:11Z、actor `tamamushi`、subject は PR #159。
- Issue #52 の `linkedBranches` は空（branch の link は無い。作っていない）。
- PR #134: OPEN、head `ae85fd79e3f6474ac10cb8a3220ec3f3e9b5798d`、`closingIssuesReferences` に #52。変更していない。
- `a51a877` と `de827c5` の tree の差分は `docs/handoff-96-credential-manager.md` の 1 file だけ。`packages/superbash/src/config.rs`・`toolconfig.schema.json`・`Cargo.toml`・`Cargo.lock` の blob は同じ。
- JSON Schema: この枝の `toolconfig.schema.json` と `a51a877` の schema のどちらでも、`packages/commands/.manifest/toolconfig.json` の誤りは 0 件。`a51a877` の schema に対し、`targetBinding` へ未知の key を足した対照は誤り 1 件として検出された。

### 未検証・未確定

- `de827c5` の loader での manifest load は実行していない。loader に関わる file が `a51a877` と同じ blob である事からの推定で、追記 4 の `a51a877` での結果（2 葉とも `{"credentialRef":"github"}`）と同じになる見込み。
- #96 と合流した後の Server 経由の動作（GU-15・GU-16・GU-36〜GU-39）。
- `packages/superbash` の `cargo test` の全件。
- 実際の GitHub の製品 API への request は 0 回（GraphQL の操作は上の close 参照の 1 回と読み取りだけ）。

### 残作業と再開の手順

- Issue #52 を閉じる参照が PR #134 と #159 の両方に付いている。どちらを採るか、採らない方の参照を外すか（`removeCloseIssueReferences`）は Sam・Board の判断。この担当は merge・close・参照の削除をしていない。
- Development の branch link が要る場合の方法は Sam・Board の判断を待つ。
- 再開する時は、`repo/impl-52-adr` で `git fetch origin` の後、`git status` と `git log -3` で head を確かめる。#96 が統合枝へ入った後は、統合枝を merge し、`packages/commands` で `npm ci`・`node --test`、Server 経由の GU-15・GU-16・GU-36〜GU-39 を確かめる。
- 残した物: `.scratch/t52-adr-target`（約 1.3G。消してよい）、`/tmp/sv52`・`/tmp/schema-96.json`（使い捨て。消してよい）。

## 2026-12-31（JST）追記 4（古い状態。最新は追記 5）: 指示 `bb-25gi9e` の ADR 0001 対応（2 葉の `targetBinding` の宣言）

指示の元は bantou-board の `bb-25gi9e`（送り主 sam-http の中継、2026-12-30T22:48:22Z）。この節が最新で、下の節はすべて古い状態である。冒頭の worktree・branch・PR の行は PR #134 の物で、この節の作業は別の worktree・branch・PR である。

- worktree: `repo/impl-52-adr`、branch: `feat/52-github-use-adr-0001`（起点 `ae85fd79`）
- PR: [#159](https://github.com/agent-hand/superbash/pull/159)（draft、base `integration/80-12-1-github-use`、本文に `Closes #52`）
- PR #134（`feat/52-github-api`、`ae85fd79`）は変更していない。push の後の `git ls-remote` と `gh pr view 134` で、head が `ae85fd79`、state が OPEN である事を読み戻した。

### 実施した内容

- `1a283b2`: `ae85fd79` へ `origin/integration/80-12-1-github-use` の `b19606d`（#105 第 4 版を含む）を merge した。衝突は無く、取り込まれたのは `docs/handoff-105-github-use-spec.md` と `docs/specs/github-credential-use.md` の 2 file。
- `8aae589529a69a68afcad0589788f6995de4fa3f`: `packages/commands/.manifest/toolconfig.json` の `github repo create`・`github release create` の 2 葉へ `"targetBinding": {"credentialRef": "github"}` を足した（6 行）。`targetArg` は書いていない（#105 第 4 版 5.2、ADR 0001 D3、`docs/specs/credential-key.md` 4.6）。
- `git diff ae85fd79 -- packages` は上の 6 行だけである。葉の処理（owner・features の使用時検証）、dist、試験、登録フロー、App config は変えていない。
- この追記は `8aae589` の後の commit（docs だけ。SHA は `git log` で確かめる）。

### 試験・検証の結果（すべて合成の fixture。実際の GitHub への request は 0 回）

- `packages/commands` の `node --test`（`npm ci` の後、commit の前の作業ツリー）: 167 件中、成功 166・失敗 0・skip 1。基点 `ae85fd79`（`repo/impl-52`）も同じ件数だった。
  - `npm ci` の前の 1 回目は失敗 3 件（`argv`・`citty`・`publish`）だった。原因は新しい worktree に `node_modules` が無い事（`Cannot find module 'citty'`）である。
- `tests/github-use.test.js` 単体: 33 件すべて成功。
- `git diff a478143 -- packages/commands/tests` は空（#109 の試験は無改変）。
- `node scripts/build.mjs` の後の `git status` は manifest の変更だけだった（dist に差分なし）。
- manifest load（一時的な試験 file で `superbash::config::ToolConfig::load` を `packages/commands` に対して呼んだ。file は実行の後に消し、commit していない）:
  - この branch の loader（`1a283b2` と manifest の変更）: load は成功。直列化した結果に `targetBinding` は 0 件だった（この branch の `config.rs` の `Command` に欄が無い）。
  - #96 の候補 `a51a877` の loader: load は成功。2 葉とも `{"credentialRef":"github"}` と読まれた。

### 実施していない事（未検証）

- JSON Schema の検証器による `toolconfig.schema.json` との照合（python の `jsonschema` が無く、venv も作れなかった）。この branch の schema には `targetBinding` の定義が無い。
- #96 と合流した後の Server 経由の動作（GU-15・GU-16・GU-36〜GU-39）。#96 の最終候補は未確定で、合流を待たずに提出した。
- `packages/superbash` の `cargo test` の全件。
- `gh pr list` の `closingIssuesReferences` は空で返った。理由は確かめていない。

### 残作業と再開の手順

- 次の判断は Sam・Board に在る（#96 の最終候補との合流の順、PR #134 と #159 のどちらを採るか）。この担当は merge・close をしていない。
- 再開する時は、`repo/impl-52-adr` で `git fetch origin` の後、`git status` と `git log -3` で head を確かめる。#96 が統合枝へ入った後は、統合枝を merge し、`packages/commands` で `npm ci`・`node --test`、Server 経由の GU-15・GU-16・GU-36〜GU-39 を確かめる。
- 残した物: cargo の target `.scratch/t52-adr-target`（約 1.3G。消してよい）。一時 worktree `.scratch/t52-on-96` は外した。

## 2026-12-31（JST）追記 3（古い状態。最新は追記 4）: 指示 `bb-s2auxb` の最終修正（F-5 の error を固定の文だけに、#109 固定試験の取り込み）

指示の元は bantou-board の `bb-s2auxb`（Sam 由来の中継、2026-12-30T21:14:58Z）。受領を返信した。この節が最新で、下の節はすべて古い状態である（F-5 の error に HTTP status・asset の basename を入れる記述、試験の件数、「#109 に固定 SHA は無い」「仕様書は base に無い」の記述は、この節の内容で置き換わる）。

### 実施した内容

- 既存の worktree `repo/impl-52`・branch `feat/52-github-api`・PR #134 をそのまま使った。作り直していない。開始時の HEAD は `71e8a0c`（remote と同じ）。
- `281b65e` `src/github/lib/github.ts` の最小修正（3 か所と注釈 1 行）。F-5 の error は固定の文（失敗した段と、今回の draft の後始末の結果）だけ。
  - 添付の失敗: `asset の添付が失敗。<後始末の結果>`（asset の basename・HTTP status・file の読み取りの code を外した）。
  - 公開への更新の失敗: `公開への更新が失敗。<後始末の結果>`（HTTP status を外した）。
  - 後始末の失敗: `今回作った draft は削除できなかった`（HTTP status を外した）。
  - 既存の JSON の形・終了 code、後始末の対象（今回の実行で作った draft だけ。明示の `--draft`・既存の release・tag は消さない）は変えていない。
  - この 3 か所は、#109 の担当の隔離写し `.scratch/109-bb8rpgnc/combo-v3` の差分と同じ内容。
- `47bb13a` `origin/integration/80-12-1-github-use`（`e6a7746`。#105 第 3 版と #109 の試験 `a478143af92d5bfc4578e7e5adfde13af88b7d4a` を含む）を merge した。衝突は `tests/exitcodes.test.js` の 1 件で、#109 の側をそのまま採った。`git diff a478143 HEAD -- packages/commands/tests` は空（試験は無改変）。
- `f5a3bef` `tools/github/dist/cli.mjs`・`main.mjs` を `npm run build` で作り直した。作り直しをもう 1 回行って差分が無い事を確かめた。dist に `e.brief` は残っていない（`grep -c` が 0）。
- この追記は `f5a3bef` の後の commit（docs だけ。SHA は `git log` で確かめる）。

### 試験の結果（すべて合成の fixture。実際の GitHub への request は 0 回）

- GU-25 の 6 件（merge と build の後、commit の前の作業ツリー）: 6 件すべて成功。
- 固定の全件（`packages/commands` の `node --test`）: commit `f5a3bef3cfa86ad692e5400511cd85fa59605a60` の clean な作業ツリーで、167 件中、成功 166・失敗 0・skip 1。commit の前にも 1 回実行し、同じ件数だった。
- `tests/github-use.test.js` 単体: 33 件すべて成功。
- skip の 1 件は `upload/release: darwin 以外では終了 4` で、#52 の範囲外。
- この追記の commit（docs だけ）の後には、試験を実行し直していない。

### 未達・未検証

- UQ-1（owner の取出しの共通 I/F）・UQ-6（refresh の永続化）は未確定で、実装していない。GU-15・GU-16（Server 経由）、Server との実際の接合は実施していない。葉の単体だけを確かめた。
- GU-24 の時間切れ、GU-25 の後始末の実際の GitHub での実証は、#109 の試験が確かめていない物として挙げている。
- 実の API・実の秘密・本番・Actions は使っていない。
- push と PR #134 の本文の更新（`a8f50c3` の時点で確かめた結果）: 通常の push で remote は `71e8a0c..a8f50c3`（fast-forward、force なし）。PR #134 は head `a8f50c35f6f1f24750d9727f2af8e5a07aa506c8`、OPEN、draft、`mergeable` は `MERGEABLE`、`mergeStateStatus` は `CLEAN`、base `integration/80-12-1-github-use`、`closingIssuesReferences` に #52、`changedFiles` 9、`statusCheckRollup` は空（checks の報告は無い）。本文は `scratch-52/pr-52-body-v3.md` で更新し、読み戻しとの差は末尾の空行 1 行だけ。
- その次の docs だけの commit `576cbcd9787710e93ad9bebd5e2e692300885437` の push（確かめた結果）: 通常の push で remote は `a8f50c3..576cbcd`（force なし）。local と remote は同じ SHA。PR #134 は head `576cbcd`、OPEN、draft、`MERGEABLE`・`CLEAN`、`changedFiles` 9、checks の報告は無い。Issue #52 は OPEN で、`closedByPullRequestsReferences` に PR #134 が在る。
- `576cbcd` での試験の有効性（全件は実行し直していない。tree の一致で確かめた）: `packages` の tree は `f5a3bef`・`576cbcd`・remote で同じ `7e1a7b9802e8c32be9ac7074a54483e00dff699c`。`packages/commands/tests` の tree は `a478143` と `576cbcd` で同じ `68f16650527ac323cc5320c4fbd5d2ae694bea44`。`f5a3bef..576cbcd` の変更ファイルは、この引継ぎ文書だけ。`576cbcd` で `npm run build` をし直して、差分は無かった。
- Board へ `bb-s2auxb` の最終報告（head `576cbcd`）を送信した。この行を書いた時点で返信は届いていない（`check_messages` は `No new messages`）。agent-messenger の summary は提出終了の内容に更新した。
- この 3 行を足した commit（docs だけ）は `576cbcd` の後の物で、PR の head は 1 つ進む。その SHA は `git log` と手順 1 の読み戻しで確かめる。`packages` の tree が上の値と同じなら、試験の結果はそのまま当てはまる。
- draft の解除・merge は Sam が行う。この担当はしていない。

### 次に再開する手順

1. `cd repo/impl-52 && git status --short --branch && git log --oneline -5` と `gh pr view 134 --repo agent-hand/superbash --json state,isDraft,headRefOid,mergeable,baseRefName,closingIssuesReferences` で、head が local と同じか、`mergeable` が何かを読む。
2. `cd packages/commands && npm run build && git status --short`（差分が無い事）と `node --test`（167 件中、成功 166・失敗 0・skip 1）が再現するか確かめる。
3. UQ-1・UQ-6 の確定後に GU-15・GU-16 を実施する。draft の解除・merge は Sam の判断を待つ。

### 作業ディレクトリの外に残した物（repo には入れていない）

- `scratch-52/pr-52-body.before-bb-s2auxb.md`: PR #134 の本文の、更新の前の写し。
- `scratch-52/pr-52-body-v3.md`: 更新に使う本文。

## 2026-12-31（JST）追記 2 古い状態: 判断 `bb-upmfu4` の反映（最小修正 3 点、`publish.test.js` の差し戻し）

指示の元は bantou-board の `bb-upmfu4`（Sam 由来の中継、2026-12-30T17:47:48Z）。受領を返信した。この節は追記 3 より古く、下の節はさらに古い状態である（下の節の試験の件数、`tests/publish.test.js` の変更、変更ファイル 10 件の記述は、この節の内容で置き換わる）。

### 実施した内容

- 修正の commit: `9753d9ac326e0cd5338d1ebec857cef35db32cf4`（通常の push、force なし）。この追記はその後の commit で足した（SHA は `git log` で確かめる）。
- `src/github/lib/github.ts`:
  - `responseDetail` は、切り詰めの前に秘密を伏せる。
  - 添付・公開・後始末の失敗（F-5）の error は、固定の文と固定の識別情報（HTTP status・時間切れ・接続できない・asset の basename）だけにした。GitHub の応答の本文は入れない（`bb-r487d5`）。`GithubError` に `brief` を足して使い分けている。
  - stdin は 1 行の JSON。行末の改行 1 つ（`\n` か `\r\n`）までは許し、それ以外の改行を含む入力は終了 code 4 で request を送らない。
- `tests/publish.test.js` を base `0ab2d5d` と同じ内容へ戻した（終了 code 4 の期待は #109 に一本化）。`tests/exitcodes.test.js` の変更は維持した。
- `tools/github/dist/cli.mjs`・`main.mjs` を `npm run build` で作り直した。
- branch は `feat/52-github-api` のまま。作り直していない。agent-messenger の summary の branch 名を実際の名前に合わせた。
- retry・新機能は足していない。merge はしていない。

### base `0ab2d5d` からの変更ファイル（`packages/commands` の下 9 件と、この引継ぎ文書）

- `.manifest/toolconfig.json`、`README.md`
- `src/github/main.ts`、`src/github/lib/github.ts`、`src/github/command/repo/create.ts`、`src/github/command/release/create.ts`
- `tests/exitcodes.test.js`
- `tools/github/dist/cli.mjs`、`tools/github/dist/main.mjs`

### 試験の結果（修正を commit する直前の作業ツリーで実行。commit の後には実行し直していない）

- 差分だけの合成の試験（repo の外の `scratch-52/diff-check.test.mjs`。fetch・stdin は差し替え）: 5 件すべて成功。
- #109 の試験と合わせた全体（`scratch-52/combo` で 1 回だけ実行）: `tests/github-use.test.js` は 27 件すべて成功。全体は 161 件中、成功 160・失敗 0・skip 1。
- #109 に固定 SHA は無かった。使ったのは `repo/test-109`（branch `test/109-github-use`、HEAD `0ab2d5d`、remote に branch 無し）の未 commit の作業中の物。sha256 の先頭: `github-use.test.js` `719c17573559eee1`、`publish.test.js` `82531d3f19eb4441`、`exitcodes.test.js` `d03ce9fc44c38ee0`、`helpers/github.js` `b21c523e96468d1c`、`helpers/github-fixture.mjs` `2b5eb3656bd09d45`。
- この branch 単体の `packages/commands` の全体: 137 件中、成功 132・失敗 4・skip 1。失敗 4 件はどれも `tests/publish.test.js` の物で、gh の argv を見る 3 件と、終了 code 4 の説明の 1 件。#109 が置き換える物で、こちらでは変えていない。

### 保留・未検証

- UQ-1（owner の取出しの共通 I/F）と UQ-6（refresh の永続化）は未確定で、実装していない。GU-15・GU-16 は実施していない。
- 実際の GitHub への request は 1 回も送っていない。
- #109 の固定 SHA と合わせた試験は実施していない（固定 SHA が無かったため、上の未 commit の物で代えた）。
- 公式資料で確かめられなかった事、gh との差は、下の節の記述から変わらない。
- #105（PR #117 の `5dc01fbd`）の integration への合流は親が行う。仕様書は、この PR の base にまだ無い。

### 次に再開する手順

1. `gh pr view 134 --repo agent-hand/superbash --json state,isDraft,headRefOid,mergeable,closingIssuesReferences` で状態を読む。
2. #109 が固定 SHA になったら、その SHA の試験とこの branch を合わせて全体を実行する。
3. UQ-1・UQ-6 の確定、draft の解除、merge は Sam・Board の判断を待つ。この担当は `bb-upmfu4` の報告で終了する。

## 2026-12-31（JST。UTC では 2026-12-30T17:46Z 頃） 古い状態: 実装の固定、draft PR、Development の紐付け

### 実施した内容

- `github repo create` と `github release create`（asset の添付を含む）を、host の gh の起動から、GitHub の REST API を node の fetch で呼ぶ形へ置き換えた。公開の引数は足していない。
- 実装の commit: `4c310c0cfb79cf959b59a1d96dba2802aafe8e25`。この引継ぎ文書はその後の commit で足した（SHA は `git log` で確かめる）。
- 通常の push（force なし）をし、draft の PR #134 を作った。
- 本文の `Closes #52` だけでは紐付かなかった（base が default branch `main` で無い）。GraphQL の `addCloseIssueReferences`（`issueId` `I_kwDOV2rQLs8AAAABsXJH5Q`、`pullRequestIds` `PR_kwDOV2rQLs8AAAABbm-E3A`）を 1 回実行した。応答は `{"data":{"addCloseIssueReferences":{"clientMutationId":null}}}`。
- 公式資料（docs.github.com・公開 OpenAPI、参照日 2026-12-31）との照合を、別の担当が読み取りだけで行った。
- gh の実装（`cli/cli` の trunk）を読み、手順（draft → 添付 → 公開）と後始末を合わせた。

### 変更ファイル（すべて `packages/commands` の下、10 件）

- `.manifest/toolconfig.json`、`README.md`
- `src/github/main.ts`、`src/github/lib/github.ts`、`src/github/command/repo/create.ts`、`src/github/command/release/create.ts`
- `tests/exitcodes.test.js`、`tests/publish.test.js`
- `tools/github/dist/cli.mjs`、`tools/github/dist/main.mjs`

### 実装の要点

- 資格情報は stdin の 1 行の JSON（`credentialRef`・`credentials`）だけを使う。環境変数の token・gh の設定・git の credential helper は読まず、host の gh への fallback は無い。
- API を呼ぶ前の検査: `credentialRef`・`kind`・`accessToken`・`account.login` と引数の owner の一致・`account.type`（`Organization`・`User` だけ）・`features`。通らなければ終了 code 4。
- `accessTokenExpiresAt` が無い・`null`・読めない・過ぎている時は、API を呼ばずに終了 code 1。refresh はしない。`refreshToken` は GitHub へ送らない。
- repo create: organization は `POST /orgs/{org}/repos`、個人は `POST /user/repos`。
- release create: asset があり `--draft` が無い時は、draft で作成 → 全件の添付 → `PATCH` の `draft: false`。添付か公開が失敗した時は、今回の実行で作った draft だけを `DELETE` で消す。明示の `--draft` の release・既存の release・tag は消さない。
- 宛先は `api.github.com` と `uploads.github.com` に固定。redirect は追わない。

### 確認できた事実

- 紐付け（読み戻し）: PR #134（OPEN、draft、`MERGEABLE`、head `4c310c0`）の `closingIssuesReferences` に #52（OPEN）が在る。Issue #52 の `closedByPullRequestsReferences`（`userLinkedOnly:true`）に #134（OPEN、base `integration/80-12-1-github-use`）が在る。#52 の `ConnectedEvent` は 2026-12-30T17:45:46Z、actor `tamamushi`、subject は PR #134。
- PR #134 の checks: `no checks reported on the 'feat/52-github-api' branch`。
- この branch 単体の `packages/commands` の `node --test`（未 commit の時点の作業ツリーで実行。commit した内容と同じ）: 137 件中、成功 133・失敗 3・skip 1。失敗 3 件は `tests/publish.test.js` の gh の argv を見る試験で、仕様 8 章が #109 による置換と定めている物。こちらでは変えていない。
- #109 の試験（`repo/test-109` の未 commit の作業中の物。固定 SHA は無い）を使い捨ての場所 `scratch-52/combo` に重ねて実行: `tests/github-use.test.js` は 27 件すべて成功。全体は 161 件中、成功 159・失敗 1・skip 1。
- その失敗 1 件は #109 側の `tests/publish.test.js` 109 行目の期待（github の終了 code 4 に `gh` を挙げる）。その 1 か所を #52 の側の期待に替えると、161 件中、成功 160・失敗 0・skip 1。
- skip の 1 件は `upload/release: darwin 以外では終了 4` で、#52 の範囲外。
- `tools/github/dist` は、src から build し直した物と一致した。
- 公式資料の照合で、使う endpoint・成功の status・必要権限（repo の作成は Administration か Repository creation の write、release の create・update・delete は Contents の write）に、実装を変える食い違いは見つからなかった。

### 未検証・未確定

- 実際の GitHub への request は 1 回も送っていない。試験はすべて合成の fixture。
- commit の後に、試験を実行し直していない（commit は `git add -u` で作業ツリーの同じ内容を固定しただけ）。
- GU-15・GU-16（Server 経由）は UQ-1 の確定待ちで、実施していない。UQ-1（owner の取出しの共通 I/F）・UQ-6（refresh の永続化）は実装していない。
- 公式資料で確かめられなかった事: `internal` の公開範囲を body に置けるか（実装は仕様 5.5 のとおり葉で拒否せず、GitHub の応答に従う）、asset の添付に要る権限の名前（`Contents` の write は推測）、draft への添付が immutable releases 以外でも書かれているか、draft の削除で tag が残るか、`account.type` の取り得る値。
- gh との差（実装に足していない）: gh は draft の作成の前に同じ tag の公開済み release を照会する。gh は添付を通信の失敗と 5xx で 3 回まで再試行する。仕様が求めているのは後始末の再現なので、足していない。
- `addCloseIssueReferences` の取り消し（他の引継ぎ文書では `removeCloseIssueReferences`）は試していない。
- review・Actions は見ていない。merge はしていない。

### Sam・Board の判断が要る事

1. `tests/publish.test.js` の終了 code 4 の期待（102〜112 行のうち github の部分）を、この PR で直している。仕様 8 章が #52 の修正として挙げるのは `tests/exitcodes.test.js` だけで、#109 の作業中の物は同じ箇所に古い期待を残している。どちらの PR で直すか。
2. branch の名前を `feat/52-github-api` のままにしてよいか。
3. 仕様書 `docs/specs/github-credential-use.md` が base に無い（PR #117）。src の注釈はその文書を指している。

### 残作業

- 上の判断 1〜3 の回答を受けて反映する。
- #109 の試験が固定 SHA になったら、その SHA に重ねて全件を実行し直す。
- UQ-1 の確定後に GU-15・GU-16 を実施する。
- 実際の GitHub での確かめ（指示があるまで行わない）。

### 再開の手順

1. `cd repo/impl-52 && git status --short --branch && git log --oneline -3` で状態を読む。
2. `gh pr view 134 --repo agent-hand/superbash --json state,isDraft,headRefOid,mergeable,closingIssuesReferences` で PR を読む。
3. `cd packages/commands && node --test` で単体の件数（137 件中、成功 133・失敗 3・skip 1）が再現するか確かめる。
4. Board の未読を `check_messages` で読み、判断 1〜3 の回答に従う。

### 作業ディレクトリの外に残した物（repo には入れていない）

- `scratch-52/impl-52-uncommitted-20261231-023832.patch`: commit 前の差分の退避（commit `4c310c0` と同じ内容）。
- `scratch-52/pr-52-body.md`: PR #134 の本文。
- `scratch-52/combo`: #109 の試験を重ねた使い捨ての場所。
