# 引継ぎ: #52 既存の GitHub command を登録済み資格情報と REST API で実行する

- Issue: #52（OPEN）
- worktree: `repo/impl-52`、branch: `feat/52-github-api`（起点 `origin/develop` `0ab2d5d`。指示の名前は `feat/52-github-use` だが、既存の成果を保全してこの名前のまま使った）
- PR: [#134](https://github.com/agent-hand/superbash/pull/134)（draft、base `integration/80-12-1-github-use`、`Closes #52`）
- 仕様: #105（PR #117 の `5dc01fbd` の `docs/specs/github-credential-use.md`）、#89、#100。仕様書はこの branch の base には無い。
- 指示の元: bantou-board（着手確認 `bb-zxf5bo` に受領と途中経過を返信済み）

## 2026-12-31（JST。UTC では 2026-12-30T17:46Z 頃） 最新: 実装の固定、draft PR、Development の紐付け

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
