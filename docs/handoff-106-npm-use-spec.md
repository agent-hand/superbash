# #106 npm 既存 publish の登録済み資格情報の利用仕様書 引継ぎ

- 対象: Issue [#106](https://github.com/agent-hand/superbash/issues/106)（一覧 #80 の項目 12.3）
- repository: `agent-hand/superbash`
- branch: `docs/106-npm-use-spec`（基点 develop `585d29a`）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/spec-106`
- 成果物: `docs/specs/npm-credential-use.md`
- 指示: Board の指示 `bb-jtlu4w`（送り主 sam-http）。仕様書の作成だけ。実装（#111）・試験 code（#108）は別担当

新しい状態を下の「追記」に足す。古い節は経緯として残す。

## 2026-12-31 初版の作成

### 実施内容

- Board の指示 `bb-jtlu4w` を開封し、受領と着手を返信した。
- 現行の `npm publish` の葉と共通側（Runner）を読み、棚卸しを書いた（仕様 2 章）。
- #89 第 12 版（基点 `585d29a` の `docs/specs/credential-interface.md`）の実行時の受渡し・失敗の結果と、#101 の登録仕様（credential の型・対象・7.3 の引継ぎ）を照合し、接合の仕様（3 章）、失敗の結果（4 章）、非露出（5 章）、試験の期待（6 章）、未確定（7 章）を書いた。
- 読取りの調査を子へ 3 件割り当てた。現行コマンドの棚卸し（完了）、#89・#101 と利用側の根拠照合（完了）、仕様 2 章の独立照合（1 回目は照合の結果を返さずに終わった。出し直しの結果は「追記」に書く）。

### 確認できた事実

- 基点の `npm publish` の葉は Token も stdin も読まず、host の npm の設定を使う。manifest の npm の葉に `targetBinding`・`credentialRef` の宣言は無い。
- 基点の Rust の code（`packages/superbash/src`）に、実行の時に登録済みの値を stdin で渡す処理は無い。
- #101 の文書は `origin/develop` に統合されている。`7e0cb4f` と、2026-12-31 に読んだ `origin/develop` `0ab2d5d` の間で、`docs/specs/npm-credential-registration.md` に差分は無い。PR #114 の head `60a0a08` の同じ file とも差分は無い。
- #101 の冒頭は、Sam が `7ff2877` の本文をレビューし、登録の流れと typed credential の、合成での実装の範囲を承認した事と、決定を反映した後の本文は Sam のレビューを受けていない事を書く。
- #89 5.10 は、code の名前を第 12 版で固定の名前を採用すると確定した、と書く。
- `credentialRef` の値は、#101 の宣言の例の `npm` である。

### 変更ファイル

- `docs/specs/npm-credential-use.md`（新規）
- `docs/handoff-106-npm-use-spec.md`（この文書。新規）
- 製品 code・試験 code・他の仕様書・図は変えていない。

### 検証

- 実施: 親による、仕様が引く `file:行` と code の突き合わせ（`npm.ts`、`lib/{runtime,secrets,stdin,proc,errors}.ts`、`publish.test.js`、`helpers/publish.js`、`exec.rs`、`server.rs`、`sandbox.rs`、`toolconfig.json`）。#89 5.9・5.10・P-12・P-27 と #101 6 章・7.1・7.3・9 章の原文との突き合わせ。機械検査（表の列の数、`git diff --check`）の結果は「追記」に書く。
- 未実施: build・test、6 章の試験の期待の実行、実の npm への要求、公式の原文（O-1〜O-7）の取り直し（#101 の照合を引用した）、sandbox の中で一時の file を作れるかの確かめ、npm の設定の優先の順の照合、Markdown の表示の確認、Sam のレビュー。

### 残作業・阻害要因

- 仕様は未承認である（Sam のレビュー待ち）。#106 の E3（承認した固定 SHA を #111・#108 へ渡す）は未了。
- Sam の判断が要る点: U-1（他の registry への publish の扱い）、U-2（対象を指す引数）、U-4（2FA を要る package）、U-7（`--dry-run`）、U-8（結果の `code`）。
- #111 の最初に確かめる点: U-3（npm へ Token を渡す方法の成立）、U-11。
- 他の作業に依存する点: U-6（background の stdin。#89 の実装）、U-9（#101 の【提案】の最終承認）。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-106 && git status -sb && git log -3 --oneline` で branch の状態を確かめる。
2. `check_messages` で Board・Sam の返信を読み、PR のレビューとコメントを読む。
3. 修正の指示があれば、仕様の該当の節と 7 章の表を直し、機械検査（表の列の数、`git diff --check`）の後に commit・通常の push をする（Actions は使わない）。
4. Sam が固定 SHA を承認したら、その SHA を #111 と #108 へ書き、#106 の E3 をチェックする。承認の無い SHA は渡さない。

## 追記

### 2026-12-30T16:28Z（UTC） PR の提出まで

#### 実施内容

- 仕様 2 章の独立照合を出し直した（読取りの子 1 件）。終了 code の値と行番号は一致し、言い方のずれ 6 件（ping の引数と上限、ping を省く条件、失敗の結果の文の種類、伏せる値の最短の長さ、`authorization` の伏せの範囲、sandbox の書込みの許可）が返った。6 件を 2 章へ反映した。
- 子が「未確認」とした点のうち、親が読取りで確かめた物: `run_scoped_stdin` の呼出しは `packages/superbash/src` の中で `exec.rs:313` と `server.rs:151` だけ。`firstLines` の既定は 5 行（`proc.ts:69`）。項の無い tool の `write` は package の dir・background の出力の dir・env の一時の dir・`/tmp`・`/var/tmp`（`sandbox.rs:311-320`）。`redactDeep` は文字列・配列・object を再帰で伏せる（`secrets.ts:44-49`）。
- 確かめていない物: npm 自身が `~/.npmrc`・`NPM_TOKEN` をどう読むか（本文にその旨を書いた）。
- commit `419beaf904767c8b1e47c55dccdd8956f08e9841`（仕様書と、この文書の初版）を作り、通常の push をした。
- #106 に linked branch `docs/106-npm-use-spec` を作った（GraphQL `createLinkedBranch`、基点 `585d29a`）。
- PR [#120](https://github.com/agent-hand/superbash/pull/120) を作った（base `develop`、本文の先頭に `Closes #106`）。

#### 確認できた事実（読み戻し）

- 機械検査: 表の列の数の不一致 0、行末の空白 0、`git diff --cached --check` 終了 0。
- push の後、local と remote の head は同じ `419beaf` だった。
- PR #120 は OPEN、base `develop`。
- #106 の `linkedBranches` に `docs/106-npm-use-spec` があり、その branch の `associatedPullRequests` に #120 がある。
- PR #120 の `closingIssuesReferences` は、作成の約 75 秒後の時点で空である。#106 の timeline の #120 からの参照は `willCloseTarget: false` である。
- 比較: #101 は `ConnectedEvent`（actor `tamamushi`、PR #114 の作成の約 12 分後）で PR #114 に紐付いていた。repository の default branch は `main` である。
- Actions の起動は 0 件（`gh run list --branch docs/106-npm-use-spec`）、PR の check は無い。

#### 残作業・阻害要因

- PR #120 と #106 の closing の紐付けは未了である。linked branch による Development の紐付けだけが在る。base が default branch で無いので、本文の `Closes #106` では紐付かないと見ている（推測）。#101 と同じ手動の紐付け（PR の画面の Development）を、権限の在る人が行う必要が在る。この作業では、それを API で行う手段を確かめていない。
- 仕様は未承認である。E3 は未了。merge はしていない。
- この追記の commit で、PR の head は `419beaf` より 1 つ進む。固定 SHA は、PR #120 の head を `gh pr view 120 --json headRefOid` で読む（Board への報告にも書く）。

#### 再開の手順

- 上の「再開の手順」1〜4 と同じ。加えて、最初に `gh api graphql` で PR #120 の `closingIssuesReferences` を読み、#106 が入っているかを確かめる。

### 2026-12-30T16:30Z（UTC） Board への報告と、紐付けの手段の確認

#### 実施内容

- Board（`bantou-board`）へ、指示 `bb-jtlu4w` への reply を送った（protocol `bantou-board`、delivery pull）。内容は、PR #120、head `e6d1a8615a8fb04e72287cf5146ecb0374b8d8d2`（その時点）、実施した検証と未実施の項目、closing の紐付けが未了である事、Sam の判断が要る点（U-1・U-2・U-4・U-7・U-8）、E3 が未了である事。
- 送信の後に `check_messages` を 1 回読んだ。
- PR #120 と #106 の状態を GraphQL で読み直した。
- GraphQL の schema の mutation の名前を、`link|connect|closing|development`（大小を区別しない）で絞って読んだ。

#### 確認できた事実（読み戻し。2026-12-30T16:29:35Z）

- `check_messages` の結果は `No new messages.` で、Board・Sam の返信は届いていない。
- PR #120 は OPEN、base `develop`、head `e6d1a86`、`reviewDecision` は null、comment・review は 0 件。`closingIssuesReferences` は空のままである。
- #106 は OPEN。`closedByPullRequestsReferences` は空で、`ConnectedEvent`・`DisconnectedEvent` は 0 件である。
- 上の絞り込みに当たった mutation の名前は、`createLinkedBranch`・`deleteLinkedBranch`・`linkProjectV2ToRepository`・`linkProjectV2ToTeam`・`unlinkProjectV2FromRepository`・`unlinkProjectV2FromTeam` の 6 つだけだった。PR と Issue を直接つなぐ名前は、この絞り込みでは見つからなかった（他の名前の mutation や REST は調べていない）。
- Actions の起動は 0 件。local と remote の head は一致していた。

#### 残作業・阻害要因

- closing の紐付けは未了のままである。この作業で使えた手段（本文の `Closes #106`、linked branch）では `closingIssuesReferences` に入らなかった。PR #120 の画面の Development から #106 を手動で紐付ける対応を、Board へ依頼済みである（返信は未着）。
- 仕様は未承認、E3 は未了、merge はしていない（変わらない）。
- この追記の commit で、PR の head は `e6d1a86` より 1 つ進む。仕様書の本文は `419beaf` から変わらない。最新の head は `gh pr view 120 --json headRefOid` で読む。

#### 再開の手順

1. `check_messages` で Board・Sam の返信を読む。
2. PR #120 の `closingIssuesReferences` を読む。
3. 返信に仕様の修正の指示が在れば、`repo/spec-106` で直し、2 章の `file:行` を変えた時は code と突き合わせ直す。

### 2026-12-30T16:32Z（UTC） Issue #106 のチェックの更新

#### 実施内容

- #106 の本文の制約「タスクと対応終了条件をチェックしてから次へ」に対し、T1・T2・T3・E1・E2 にチェックを付けた（`gh issue edit 106 --body-file`。置き換えは 5 行だけで、他の行は変えていない）。E3 には付けていない。
- 書換えの前の本文を、作業ディレクトリの `.scratch/106-issue-body-before.md` に保存した（repository の外。戻す時は `gh issue edit 106 --body-file` にこの file を渡す）。
- `check_messages` を読み直した。

#### 確認できた事実（読み戻し。2026-12-30T16:31:13Z）

- #106 は OPEN。本文の T1・T2・T3・E1・E2 は `[x]`、E3 は `[ ]` である。
- チェックの根拠にした記述: 仕様書の 2 章（現行の棚卸しと、2.5 の公式の利用条件の引用。E1）、3 章・4 章（接合と、host の認証へ fallback しない事。E2）、6 章（試験の期待。T3）。6 章の試験はどれも未実施で、公式の原文はこの作業で取り直していない（変わらない）。
- PR #120 は OPEN、`closingIssuesReferences` は空のままである。
- `check_messages` の結果は `No new messages.`（16:30Z の読取り）。

#### 残作業・阻害要因

- E3（Sam の仕様レビューの承認、固定 SHA の #111・#108 への引渡し）は未了である。
- closing の紐付けは未了のままである（16:30Z の節と変わらない）。
- この追記の commit で PR の head は `1726694` より 1 つ進む。仕様書の本文は `419beaf` から変わらない。

#### 再開の手順

- 16:30Z の節の「再開の手順」1〜3 と同じ。E3 のチェックは、Sam の承認と固定 SHA の引渡しを確かめた後にだけ付ける。

### 2026-12-30T16:33Z（UTC） Board への追報と、紐付かない原因の候補

#### 実施内容

- Board（`bantou-board`）へ、指示 `bb-jtlu4w` への reply の追報を送った（protocol `bantou-board`、delivery pull）。内容は、head `838491fbe8c03d68eb00456b1bbcca2c477d02e6`（その時点）、仕様書の本文が `419beaf` から変わらない事、#106 のチェックの状態、closing の紐付けが未了で手動の紐付けを依頼する事、仕様が未承認で E3 が未了である事。
- 送信の後に `check_messages` を 1 回読んだ。
- repository の既定 branch、PR #120 の base と本文の closing の語、統合済みの PR #114 の base と紐付け、#101 の接続の event を読んだ（読取りだけ）。

#### 確認できた事実（読み戻し。2026-12-30T16:32:22Z）

- `check_messages` の結果は `No new messages.` で、Board・Sam の返信は届いていない。
- repository の既定 branch は `main` である。PR #120 の base は `develop` で、本文に `Closes #106` の行が在る。
- PR #114 は MERGED、base `develop` で、`closingIssuesReferences` に #101 が入っている。
- 原因の候補（確定していない）: closing の語による紐付けは、既定 branch へ向く PR でだけ働く、という GitHub の仕様の記憶に基づく。この作業で GitHub の文書の原文は読んでいない。#114 が #101 と紐付いた手段は、下の event の読取りの他は確かめていない。
- #101 の `ConnectedEvent`・`DisconnectedEvent` の読取りの結果（原文）: `{"data":{"repository":{"issue":{"state":"CLOSED","timelineItems":{"nodes":[{"__typename":"ConnectedEvent","createdAt":"2026-12-30T16:15:47Z","actor":{"login":"tamamushi"},"subject":{"number":114}}]}}}}}`

#### 残作業・阻害要因

- closing の紐付けは未了のままである。PR の画面の Development からの手動の紐付けを Board へ依頼済みで、返信は未着である。
- 仕様は未承認、E3 は未了、merge はしていない（変わらない）。
- この追記の commit で PR の head は `838491f` より 1 つ進む。仕様書の本文は `419beaf` から変わらない。この commit の push の後に、最新の head を Board へ追報する予定である（この節を書いた時点では未送信。送ったかは会話の記録か Board の側で確かめる）。最新の head は `gh pr view 120 --json headRefOid` で読む。

#### 再開の手順

- 16:30Z の節の「再開の手順」1〜3 と同じ。

### 2026-12-30T16:40Z（UTC） Sam のレビュー（`bb-ih28tb`）の反映（第 2 版）

#### 実施内容

- Board（`bantou-board`）から、Sam のレビューの中継の指示 `bb-ih28tb`（対象は固定 `e6d1a86` の本文。U1〜U8 の判断、U9 以降の未確定の明示、新しい仕様の拡張の禁止、PR の Development の正式な紐付けの確認、1 回の修正の後の固定 SHA の報告）を受け取り、受領を reply した。
- `docs/specs/npm-credential-use.md` を第 2 版にした。判断を【決定】として書き、初版の `--credential-target` の案（3.3）と registry の案 A（3.7）を取り下げ、残る点を【未確定】として 3.3・3.7・3.9・4.2・6 章・7 章・8 章に書いた。2 章（現行の棚卸し）は変えていない。
- npm docs の 2 頁（`requiring-2fa-for-package-publishing-and-settings-modification`、`about-access-tokens`）を取得し、3.9 に引用した文を原文と比べた（2 回取得し、2 回目に引用の文を 1 つずつ見比べた）。
- #89 の 5.10・P-2・P-12・U-6、#101 の 7 章・N-2〜N-15・O-4〜O-7、Issue #105・#107・#96・#111・#108 の本文（各の先頭の 1600 字まで）を読んだ。
- 16:33Z の節の commit `1e6c406` は、当時 push が一時停止になっていた。この節の commit の push の前に remote の head を読み直している（結果は会話の記録に在る）。

#### 確認できた事実

- 置換は 43 か所で、anchor が 1 行だけに一致した時だけ書く script で行った（43 の規則のうち 43 を適用）。その後に 3.9 へ引用を 1 文足した。
- 修正の後の読み戻し（commit の前）: `git diff --check` は終了 0、行末の空白 0、`--credential-target` の語は U-2 の【決定】を書く 2 行にだけ残る、「案 A」の語は 0 件。
- `credential_invalid`・`credential_expired`・`target_mismatch`・`publish_failed` の語は、`packages` の下の `.rs`・`.ts` の file に 0 件だった（grep）。`CredentialErrorCode` の定義そのものとは比べていない。
- npm docs の `about-access-tokens` は、GAT による直接 publish の終了を January 2027 と書く。#101 の O-7 の出所は 2027-02-28 を目標と書く。表記の違いは 3.9 に書いた。

#### 未実施・未検証

- build・test、6 章の試験の期待の実行、実の npm への要求。
- #105・#107 の仕様書との照合（Issue の本文だけ読んだ）。
- 第 2 版の独立の照合（サブエージェントによる読み直し）と、Markdown の表示。
- 第 2 版の本文の Sam の承認。E3 は未了で、#106 の E3 のチェックは付けていない。

#### 残作業・阻害要因

- 未確定: U-1 の残り（既存の他の registry の経路を保つ方法）、U-2 の残り（Server が対象キーを確定する手段。#105・#107 との照合）、U-3（#111 が確かめる）、U-4 の残り（3.9 の (a)〜(e)）、U-8 の残り（識別子を key `code` として足してよいか）、U-9、U-11。
- PR の Development の紐付け: この節を書く前の読取り（16:33Z）では `closingIssuesReferences` は空だった。この commit の push の後に読み直す（結果は会話の記録と Board への報告に在る。この節には書いていない）。
- この commit の push の後に、固定 SHA を Board へ報告する予定である（この節を書いた時点では未送信）。最新の head は `gh pr view 120 --json headRefOid` で読む。

#### 再開の手順

1. `check_messages` で Board・Sam の返信を読む。
2. `gh pr view 120 --json headRefOid,closingIssuesReferences` で head と紐付けを読む。
3. 追加の修正の指示があれば `repo/spec-106` で直す。2 章の `file:行` を変えた時は code と突き合わせ直す。
4. E3 のチェックは、Sam の承認と固定 SHA の #111・#108 への引渡しを確かめた後にだけ付ける。

### 2026-12-30T16:42Z（UTC） Development の正式な紐付けと、作業の終了

#### 実施内容

- 16:40Z の節の commit `ce48f5e` を push した後、Board へ、指示 `bb-ih28tb` への reply として固定 SHA `ce48f5e41ee55f0d71b44beb4e4c532c2b9e173d` を報告した。
- Board から指示 `bb-zie4hk`（Sam 由来の中継）を受け取り、受領を reply した。指示の内容: 未確定の共通の target の解決と、他の registry の既存の経路は、Sam が共通の 3 仕様で照合する。結果の JSON の新しい key は今は足さない（既存の error の形を保つ）。#111・#108 へは部分の判断を渡して先行を始めた。文書の反復は止める。PR #120 の正式な紐付けだけを GraphQL の `addCloseIssueReferences` で行い、両側を読み戻して最終の報告をして終わる。
- GraphQL の `addCloseIssueReferences` を 1 回実行し、PR #120 と Issue #106 を紐付けた。入力は `issueId`（#106 の node ID）と `pullRequestIds`（#120 の node ID の配列）である。
- 第 2 版の独立の照合（読取専用のサブエージェント。run 869）を、指示 `bb-zie4hk` を受け取る前に始めた。

#### 確認できた事実（読み戻し。2026-12-30T16:40:52Z）

- 1 回目の試みは、mutation を実行していない。入力の型を先に読むと、項目は `issueId`・`pullRequestIds` で、実行の条件にした `pullRequestId`・`issueIds` と違ったためである。2 回目に実際の型に合わせて実行し、終了 code 0、応答は `{"data":{"addCloseIssueReferences":{"clientMutationId":null}}}` だった。
- PR #120 の `closingIssuesReferences` に #106（OPEN）が入った。Issue #106 の `closedByPullRequestsReferences` に #120（OPEN）が入った。#106 の `ConnectedEvent` は 2026-12-30T16:40:44Z、actor `tamamushi`、subject は PR #120 である。
- PR #120 は OPEN、base `develop`、MERGEABLE、merged は false、変更 file は 2 つ、Actions の起動は 0 件だった。その時点の head は `ce48f5e` で、local と remote が一致していた。
- 仕様書 `docs/specs/npm-credential-use.md` は `ce48f5e` から変えていない。

#### 未実施・未検証

- build・test、6 章の試験の期待の実行、実の npm への要求。
- 第 2 版の独立の照合（run 869）の結果は、この節を書いた時点で受け取っていない。指摘が出ても、指示 `bb-zie4hk`（文書の反復の停止）により仕様書は直さない。結果は会話の記録に残る。
- #105・#107 の仕様書との照合（Sam が共通の 3 仕様で照合する）。
- 第 2 版の本文の全体の承認。#106 の E3 のチェックは付けていない。
- Markdown の表示。

#### 残作業・阻害要因

- 仕様書の 4.2 は、識別子を結果の JSON の key `code` として足す案を【提案】のまま書いている。指示 `bb-zie4hk` の判断（新しい key は今は足さない）は、仕様書の本文に反映していない（文書の反復の停止のため）。実装・試験の担当は、この判断を優先する。
- 未確定のまま: U-1 の残り、U-2 の残り（どちらも Sam の照合）、U-3（#111）、U-4 の残り、U-9、U-11。
- この追記の commit で PR の head は `ce48f5e` より 1 つ進む。Sam・#111・#108 へ渡っている固定 SHA は `ce48f5e` で、仕様書の本文はそこから変わらない。最新の head は `gh pr view 120 --json headRefOid` で読む。
- この commit の push の後に、Board へ最終の報告を送る予定である（この節を書いた時点では未送信）。
- merge・Close・後片付けは Sam が行う。この作業では行っていない。

#### 再開の手順

1. `check_messages` で Board・Sam の返信を読む。
2. `gh pr view 120 --json headRefOid,closingIssuesReferences,state` で状態を読む。
3. 仕様書を直す指示が新しく来た時だけ `repo/spec-106` で直す（4.2 の key `code` の案の取下げを含む）。2 章の `file:行` を変えた時は code と突き合わせ直す。
4. E3 のチェックは、Sam の承認と固定 SHA の #111・#108 への引渡しを確かめた後にだけ付ける。

### 2026-12-30T16:45Z（UTC） 最終の報告の送信と、独立の照合（run 869）の結果

#### 実施内容

- 16:42Z の節の commit `fdd0b9a` を push した後、Board へ、指示 `bb-zie4hk` への reply として最終の報告を送った（紐付けの完了、両側の読み戻し、head `fdd0b9a`、仕様書が `ce48f5e` から変わらない事、4.2 の key `code` の案が本文に残る事）。送信の後の `check_messages` は `No new messages.` だった（16:41:53Z）。
- 第 2 版の独立の照合（読取専用のサブエージェント。run 869）の結果を受け取った。指示 `bb-zie4hk`（文書の反復の停止）により、仕様書は直していない。

#### 独立の照合の結果（サブエージェントの報告。仕様書には反映していない）

- 一致と報告された物: U-1〜U-5・U-7・U-8 の【決定】の中核、U-9・U-11 の未確定の明示、#111・#108 の先行の可否（6 章）。取り下げた案（`--credential-target` を必須にする案、registry の案 A）を前提にした記述は残っていない。K-08b は旧 K-08 の分割で、拡張では無い。2 章は diff に変更が無い。表の列数の崩れは見当たらない。
- 【決定】が指示の文より強いと指摘された所（2 つ）:
  - 3.1・3.7 の【決定】が、registry の URL（`https://registry.npmjs.org/`）まで書いている。指示の文は「npmjs固定」だけである。
  - 7 章の U-6 の【決定】の行が、「#89 U-6 の確定は、通常の実行の background は既存の動作を保ち、資格情報を stdin で渡す」と書いている。指示の文は「#96共通実装のfinish gate（着手依存でない）」だけである。
- 内部の食い違いと指摘された所（2 つ）:
  - 0 章の【決定】の定義「指示の文に無い細部は足していない」が、上の 2 つと食い違う。
  - 3.7 の `pingSkipped` が false になる文に印が無く、【提案】（葉が `--registry` を渡す）を前提にした断定になっている。
- サブエージェントが未確認とした物: U-8 の「小文字の固定の名前、衝突の時は既存の名前を優先」と U-6 の行の中身が #89 の原文どおりか。
- 親は、上の 4 つの文が仕様書に在る事を grep で確かめただけで、指摘の当否は判断していない。

#### 残作業・阻害要因

- 上の 4 つの指摘と、4.2 の key `code` の案の取下げは、仕様書に未反映である。直す指示が新しく来た時だけ直す。実装・試験の担当は、【決定】の範囲を指示 `bb-ih28tb`・`bb-zie4hk` の文で読む。
- この追記の commit で PR の head は `fdd0b9a` より 1 つ進む。固定 SHA は `ce48f5e` のままで、仕様書の本文はそこから変わらない。
- この commit の push の後に、照合の結果を Board へ追報する予定である（この節を書いた時点では未送信）。
- その他の未実施・未確定・再開の手順は、16:42Z の節と変わらない。

### 2026-12-30T20:50Z（UTC） Sam のレビューの判断（`bb-hqwhzq`）の反映（第 3 版）と、PR #120 の retarget

この節が最新の状態である。上の節（16:45Z まで）の「未確定のまま」「4.2 の key `code` の案が本文に残る」「固定 SHA は `ce48f5e`」は古い状態である。

- branch: `docs/106-npm-use-spec`、worktree: `repo/spec-106`、session 名: `SB-106-npm-use-spec`

#### 実施内容

- Board の指示 `bb-hqwhzq`（from `sam-http`）を受領し、session 名・summary を設定して、受領・着手・ETA を Board へ返信した。
- `docs/specs/npm-credential-use.md` を第 3 版にした（commit `5a86354a80d934f28d7200958c39bdf07c5aa486`。121 行の追加、82 行の削除。変更はこの 1 file だけ）。
  - 0 章: 印【共通】・【受入】を足した。
  - U-1: 3.1・3.7。npmjs に限る、他の registry へ送らない、host fallback なし、既存の他の registry の機能は廃止しない。routing の未確定は【共通】へ分けた。
  - U-2: 3.2・3.3。新しい公開の引数・`targetArg` を足さない。対象の解決は共通の #96 で未確定と書いた。
  - U-3: 3.6 を安全の条件（S-1〜S-6）に書き直した。合成の実証は #111。
  - U-4: 3.9。2FA の要求は失敗、実の publish の成功としない、OTP の中継・権限の拡大を足さない。実の registry の未検証の点は【受入】へ分けた。
  - U-8: 4.2 の識別子の案（`credential_invalid` など 4 つ）と key `code` の案を取り下げた。既存の JSON・終了 code を保つ。5 章に既存の error の非露出を明記し、K-18 を足した。
  - U-9: 3.3・3.4。#101 の固定の credential の型・target を根拠とした。
  - U-11: 3.8・K-06。新しい猶予を決めず、既存の期限の検査だけとした。
  - 6 章の期待（K-03〜K-08b・K-11・K-13・K-21・K-23）を上に合わせた。7 章を判断の表に置き換え、9 章（個別の仕様の完了と、共通・実 Host の受入の分離）を足した。
- PR #120 の base を `develop` から `integration/80-12-3-npm-use` へ変えた（`gh api -X PATCH …/pulls/120 -f base=…`）。PR の本文を第 3 版の内容に書き換えた（`Closes #106` と、仕様書の固定 SHA を含む）。

#### 確認できた事実

- 編集の後: 表の列の数の不一致 0、`git diff --check` 終了 0。取り下げた識別子の名前は、4.2 の「取り下げた」の文の 1 行だけに残る。「U-n の残り」の記述は 0 件。
- retarget の後の読み戻し（`gh pr view 120`）: base `integration/80-12-3-npm-use`、head `5a86354…`、draft で無い、state `OPEN`、`mergeable: MERGEABLE`、`mergeStateStatus: CLEAN`、files は `docs/handoff-106-npm-use-spec.md` と `docs/specs/npm-credential-use.md` の 2 つ、`closingIssuesReferences` は #106。
- Issue #106 の側（`gh issue view 106`）: state `OPEN`、`closedByPullRequestsReferences` は PR #120。
- base の head は fetch の時点で `0ab2d5d`、merge-base は `585d29a`。base に上の 2 file は無い。3 点の diff は 2 file の追加だけである。
- この節の commit の後の head と状態は、下の「再開の手順」の 2 で読む（この節を書いた時点では未確認）。

#### 未実施・未検証

- build・test、6 章の試験の期待の実行、実の npm への要求、Actions、再試験、merge。指示により行っていない。
- 3.6 の合成の実証（#111）、3.9 の【受入】の点、Markdown の表示の確認。
- 手元の `git merge-tree --write-tree` は git の版が古く実行できなかった。衝突の無い事は GitHub の `MERGEABLE`/`CLEAN` の表示だけに依る。
- 第 3 版の本文は Sam のレビューを受けていない。独立の照合も行っていない。
- 16:45Z の節の独立の照合の指摘のうち、7 章の U-6 の行は書き直した。他の 3 つ（3.1・3.7 の【決定】が registry の URL まで書く事、0 章の【決定】の定義との食い違い、3.7 の `pingSkipped` の文に印が無い事）は、今回の指示に無いので直していない。
- #108・#111 の code は変えていない。

#### 残作業・阻害要因

- 仕様書の固定 SHA は `5a86354a80d934f28d7200958c39bdf07c5aa486`。この節の commit は引継ぎ文書だけを変え、PR の head は 1 つ進む。
- 【共通】（#96 の対象の解決、routing、background）と【受入】（実の registry）は、この文書の完了の条件から外した（仕様書の 9 章）。それぞれの先で決める。
- E3（Sam の承認、固定 SHA の #111・#108 への引渡し）は未了である。merge・Close は Sam が行う。
- この commit の push の後に、Board へ完了の報告を送る予定である（この節を書いた時点では未送信）。

#### 再開の手順

1. `check_messages` で Board・Sam の返信を読む。
2. `cd repo/spec-106 && gh pr view 120 --json baseRefName,headRefOid,mergeable,mergeStateStatus,files,closingIssuesReferences` で状態を読む。
3. 仕様書を直す指示が新しく来た時だけ直す。retarget を戻す時は `gh api -X PATCH repos/agent-hand/superbash/pulls/120 -f base=develop`。
4. E3 のチェックは、Sam の承認と固定 SHA の引渡しを確かめた後にだけ付ける。

### 2026-12-30T20:51Z（UTC） 完了報告の送信と、最終の読み戻し（`bb-hqwhzq`）

この節が最新の状態である。20:50Z の節の「この節の commit の後の head と状態は未確認」「Board への完了の報告は未送信」は古い状態である。

- branch: `docs/106-npm-use-spec`、worktree: `repo/spec-106`、session 名: `SB-106-npm-use-spec`

#### 実施内容

- 20:50Z の節の commit `c76b06384995761f901fd12aacffce6cc382ebd5` を push した（引継ぎ文書だけの変更）。
- Board へ、指示 `bb-hqwhzq` への reply として完了の報告を送った（送信の結果は `Message sent to bantou-board`）。
- この節を追記した（引継ぎ文書だけの変更。仕様書は変えていない）。

#### 確認できた事実（読み戻し。2026-12-30T20:50:55Z。head `c76b063` の時点）

- PR #120: base `integration/80-12-3-npm-use`、state `OPEN`、draft で無い、`mergeable: MERGEABLE`、`mergeStateStatus: CLEAN`、files は `docs/handoff-106-npm-use-spec.md` と `docs/specs/npm-credential-use.md` の 2 つ、`closingIssuesReferences` は #106。
- Issue #106: state `OPEN`、`closedByPullRequestsReferences` は PR #120。
- PR の本文: 1 行目が `Closes #106`、仕様書の固定 SHA `5a86354a80d934f28d7200958c39bdf07c5aa486` の記載がある。
- `git diff --stat 5a86354 c76b063` は引継ぎ文書の 1 file だけである（仕様書は固定 SHA から変わらない）。
- 手元と origin の head は一致していた（`c76b063`）。

#### 未実施・未検証

- 20:50Z の節の「未実施・未検証」と変わらない（build・test、6 章の期待の実行、実の npm、Actions、再試験、merge、#111 の合成の実証、【受入】の点、Sam のレビュー、独立の照合）。
- この節の commit の後の PR の状態は、この節には書けない。下の手順の 2 で読む。

#### 残作業・阻害要因

- 仕様書の固定 SHA は `5a86354a80d934f28d7200958c39bdf07c5aa486` のままである。この節の commit で PR の head は `c76b063` より 1 つ進む。
- E3（Sam の承認、固定 SHA の #111・#108 への引渡し）は未了である。merge・Close は Sam が行う。
- 16:45Z の節の独立の照合の指摘のうち 3 つは未修正である（20:50Z の節のとおり）。
- この節の push の後、新しい head と読み戻しの結果だけを Board へ追報する。

#### 再開の手順

1. `check_messages` で Board・Sam の返信を読む。
2. `cd repo/spec-106 && gh pr view 120 --json baseRefName,headRefOid,mergeable,mergeStateStatus,files,closingIssuesReferences` で状態を読む。
3. 仕様書を直す指示が新しく来た時だけ直す。retarget を戻す時は `gh api -X PATCH repos/agent-hand/superbash/pulls/120 -f base=develop`。
4. E3 のチェックは、Sam の承認と固定 SHA の引渡しを確かめた後にだけ付ける。

### 2026-12-30T22:55Z（UTC） 第 4 版（ADR 0001 の反映。#106 T4/E4）の提出（`bb-jl9bgm`）

この節が最新の状態である。20:51Z の節までの branch・worktree・PR #120 の記述は、第 3 版の時の古い状態である（PR #120 は 2026-12-30T20:52:18Z に merge 済み）。

- branch: `docs/106-npm-use-t4-credential-key`（基点 `integration/80-12-3-npm-use` の `d4aadb6`）、worktree: `repo/spec-106-t4`、session 名: `SB-106-npm-use-spec`
- 指示: Board の指示 `bb-jl9bgm`（送り主 sam-http）。#106 の T4/E4 だけ。仕様書だけを変える

#### 実施内容

- 指示を開封し、Board へ受領を reply した。その後、Board へもう 1 回 reply を送った（送信の結果はどちらも `Message sent to bantou-board`）。
- ADR 0001 と `docs/specs/credential-key.md` 第 3 版（develop `0b8ae795` の物）、#111 の実装（PR #133 head `c6797c4`）、#108 の独立試験（PR #127 head `6043a41`）を読取りで照合した。
- `docs/specs/npm-credential-use.md` を第 4 版にした。保存と取得のキーを、接続元キー（`X-Superbash-Project` の値）とトップレベルの command 名 `npm` の 2 つだけにした。Server の対象の解決・`targetKey` と、K-05・K-23 を【撤回】にした。K-21・K-22 の期待を変え、K-22b〜K-22d を足した。10 章（変更と残る未決定）と 11 章（第 3 版・#111・#108 との差分対応表）を足した。
- commit `19211f057adf1a2fb1a4827bd5736a5962e72cb0`（仕様書 1 file、114 行の追加・24 行の削除）を push し、PR #158（base `integration/80-12-3-npm-use`、本文の 1 行目は `Closes #106`）を作った。
- GraphQL の `addCloseIssueReferences` を 1 回実行し、PR #158 と Issue #106 を紐付けた（入力は `issueId` と `pullRequestIds`）。
- この節を追記した（引継ぎ文書だけの変更。仕様書は変えていない）。

#### 確認できた事実（コマンドの結果。この節の commit の前。head `19211f0` の時点）

- commit の前の検査: 仕様書の表の列数の不一致は 0 件、`git diff --check` は 0 だった。
- PR #158 の作成の直後は、`closingIssuesReferences` が空だった（base は既定 branch の `main` で無い）。
- mutation の応答は `issue{number:106,state:OPEN}`、終了 code は 0 だった。
- mutation の後の読み戻し: PR #158 は `OPEN`、draft で無い、merged は false、`mergeable: MERGEABLE`、base `integration/80-12-3-npm-use`、head `19211f0…`、`closingIssuesReferences` は #106（OPEN）。Issue #106 は `OPEN`、`closedByPullRequestsReferences` は #120（MERGED）と #158（OPEN）。
- Issue #106 の `linkedBranches` は `docs/106-npm-use-spec` だけである。`docs/106-npm-use-t4-credential-key` は入っていない。
- head `19211f0` に対する Actions の run は 0 件だった。
- 作成の時の PR #158 の file は、仕様書の 1 件だけだった。

#### 未実施・未検証

- 第 4 版の本文は Sam のレビューを受けていない。
- build・test、6 章の期待の実行、実の npm への要求、Actions、merge、Close。
- #108 の試験の本体の全文、`npm.ts` の 89〜194 行より外、`tools/npm/dist` の中身は読んでいない。#108 の【Red・未検証】の題が今の head で Red のままかは確かめていない。
- #96・#47・#137 の修正の状態。
- 第 4 版の独立の照合（別の読み手による照合）。
- Issue #106 の本文の T4/E4 のチェックは付けていない。
- この節の commit の後の PR の状態は、この節には書けない。下の手順の 2 で読む。

#### 残作業・阻害要因

- 仕様書の固定 SHA（Sam のレビュー用）は `19211f057adf1a2fb1a4827bd5736a5962e72cb0` である。この節の commit で PR #158 の head は 1 つ進むが、仕様書はそこから変わらない。
- 新しい branch は `linkedBranches` に入っていない。Development の紐付けは、PR #158 の closing の参照による。branch の側の紐付けが別に要るかは、Board・Sam の判断による。
- 残る未決定は仕様書の 10.2 に書いた（再登録の扱い、異なる command 間の共有、header が無い時の挙動、葉への宣言の付与、routing、background の stdin、実の registry）。
- #108 の試験 file の 36 行の注記（「対象を指す実行引数は未確定（U-2）」）は第 4 版と合わない。直すかは決めていない（仕様書の 11.1）。
- merge・Close は Sam が行う。
- この節の push の後に、Board へ固定 SHA と読み戻しの結果を報告する（この節を書いた時点では未送信）。

#### 再開の手順

1. `check_messages` で Board・Sam の返信を読む。
2. `cd repo/spec-106-t4 && gh pr view 158 --json state,baseRefName,headRefOid,mergeable,files,closingIssuesReferences` で状態を読む。
3. 仕様書を直す指示が新しく来た時だけ直す。紐付けを戻す時は GraphQL の `removeCloseIssueReferences`（入力は `issueId` と `pullRequestIds`）。
4. T4/E4 のチェックは、Sam の承認を確かめた後にだけ付ける。

### 2026-12-30T22:57Z（UTC） 提出の報告の送信と、最終の読み戻し（`bb-jl9bgm`）

この節が最新の状態である。22:55Z の節の「Board へ固定 SHA と読み戻しの結果を報告する（未送信）」「この節の commit の後の PR の状態は書けない」は古い状態である。branch・worktree・指示は 22:55Z の節と同じである。

#### 実施内容

- 22:55Z の節の commit `a76b032029cd0035402a89fbd100ef44ceccd664` を push した後、Board へ、指示 `bb-jl9bgm` への reply として提出の報告を送った（送信の結果は `Message sent to bantou-board`）。報告には、仕様書の固定 SHA `19211f057adf1a2fb1a4827bd5736a5962e72cb0`、PR #158 の head `a76b032`、closing の紐付けの読み戻し、`linkedBranches` に新しい branch が入っていない事と、未実施・未検証を書いた。
- この節を追記した（引継ぎ文書だけの変更。仕様書は変えていない）。

#### 確認できた事実（コマンドの結果。この節の commit の前。head `a76b032` の時点）

- PR #158 は `OPEN`、draft で無い、`mergeable: MERGEABLE`、`mergeStateStatus: CLEAN`、base `integration/80-12-3-npm-use`、head `a76b032…`、files は `docs/handoff-106-npm-use-spec.md` と `docs/specs/npm-credential-use.md` の 2 つ、`closingIssuesReferences` は #106。
- Issue #106 は `OPEN`、`closedByPullRequestsReferences` は #120 と #158。
- 手元と origin の head は一致していた（`a76b032`）。worktree に未 commit の変更は無かった。
- `git diff --stat 19211f0 a76b032` は引継ぎ文書の 1 file だけである（仕様書は固定 SHA から変わらない）。
- head `a76b032` に対する Actions の run は 0 件だった。
- 報告の送信の後の `check_messages` は `No new messages` だった。Board・Sam の返信は受け取っていない。

#### 未実施・未検証

- 22:55Z の節の「未実施・未検証」と変わらない（Sam のレビュー、build・test、6 章の期待の実行、実の npm、Actions、merge・Close、#108 の試験の本体の全文と `npm.ts` の 89〜194 行より外の読取り、#96・#47・#137 の修正の状態、第 4 版の独立の照合、Issue #106 の T4/E4 のチェック）。
- 報告を Board が読んだかは確かめていない（送信の成功だけを確かめた）。

#### 残作業・阻害要因

- 仕様書の固定 SHA は `19211f057adf1a2fb1a4827bd5736a5962e72cb0` のままである。この節の commit で PR #158 の head は `a76b032` より 1 つ進む。最新の head は下の手順の 2 で読む。新しい head は Board へ追報する（送信の結果は会話の記録に在る）。
- 新しい branch を Issue #106 の `linkedBranches` に入れるかは、Board へ判断を仰いでいる。返信は未着である。
- #108 の試験 file の 36 行の注記の扱いと、仕様書の 10.2 の未決定は、22:55Z の節のとおりである。
- merge・Close は Sam が行う。

#### 再開の手順

1. `check_messages` で Board・Sam の返信を読む。
2. `cd repo/spec-106-t4 && gh pr view 158 --json state,baseRefName,headRefOid,mergeable,files,closingIssuesReferences` で状態を読む。
3. 仕様書を直す指示が新しく来た時だけ直す。紐付けを戻す時は GraphQL の `removeCloseIssueReferences`（入力は `issueId` と `pullRequestIds`）。
4. T4/E4 のチェックは、Sam の承認を確かめた後にだけ付ける。

### 2026-12-30T23:01Z（UTC） Sam のレビューによる修正（`bb-87btgt`。葉の宣言と K-08b）

この節が最新である。上の `bb-jl9bgm` の 2 つの節は、修正の前の状態である。

- 指示: Board の `bb-87btgt`（送り主 sam-http）。Sam のレビューの結果は「保存の軸・K-21・K-22・既存の拒否は適合」と、葉の宣言・K-08b の修正である。受領は返信した。
- 対象: branch `docs/106-npm-use-t4-credential-key`、worktree `repo/spec-106-t4`、PR #158（base `integration/80-12-3-npm-use`）。

実施した事:

- `docs/specs/npm-credential-use.md` を直した（commit `60b3d6e0b57e753e85c8c0738ce618fcc58594bf`。この 1 file だけ、35 行の追加と 17 行の削除）。
  - 3.2: 既存の `npm publish` の葉に `targetBinding: {credentialRef: "npm"}`（`targetArg` 無し）を付ける、と書いた。宣言が在っても Server の対象の解決は要らない、と明記した。
  - 3.7・4.2・6.1 の K-08b: `--registry` が他の registry の時は、終了 code 1、既存の失敗の形、npm は起動しない、host の認証へ切り替えない。
  - stdin の無い起動の扱いを、routing の未決定から外した。`SUPERBASH_PROJECT_STATE` が無い・不正の時の拒否は既存の共通の仕様で、この文書は新しい契約にしない、と書いた。
  - 9.2・10.1・10.2・11.1 を合わせ、10.3（修正の前と後の表）を足した。

確認できた事実:

- 表の列数の不一致は 0、`git diff --check` は 0 である。
- 読んだ時点の head: #111 は `c6797c4`、#108 は `6043a41`、統合枝は `d4aadb6`（前回と同じ）。
- #111 の `npm.ts` 146〜148 行は、指定の registry が違う時に、npm を起動せずに終了 code 1 と既存の結果の形で断る。K-08b の固定した期待と同じ動きである（読取りだけ。実行はしていない）。
- #111 の `packages/commands/src/npm` に、`SUPERBASH_PROJECT_STATE`・`PROJECT_STATE_ENV`・`connectionFromEnv` の語は 0 件である。
- #108 の試験の 445〜454 行（K-08b・K-09）は、Token が渡らない事を確かめる。読んだ範囲に終了 code の検査は無い。
- Issue #106 への branch の正式 link は、`gh issue develop 106 --name docs/106-npm-use-t4-credential-key --base integration/80-12-3-npm-use` を 1 回試し、`failed to create linked branch: API returned empty branch name` で失敗した。`linkedBranches` は `docs/106-npm-use-spec` だけのままである。やり直しと迂回はしていない。

未実施・未検証:

- manifest（`toolconfig.json`）へ宣言を足す変更、実装・試験の変更と再走、build、Actions、merge、実の npm への要求は行っていない（指示の範囲の外）。
- 修正の後の本文は、Sam のレビューを受けていない。
- #108 の「stdin の無い実行」の試験（382 行）が今の head で Red のままかは確かめていない。
- Board への完了の報告は、push の読み戻しの後に送る（この節を書いた時点では未送信）。

残作業・阻害要因:

- Sam の再レビューと、統合枝への統合（担当の外）。
- branch の正式 link（上の失敗。Board の判断待ち）。
- routing に残る事: 宣言を付けた後に、既存の他の registry への publish を残す手段（仕様書の 3.7、10.2）。

再開の手順:

1. `mcp__agent-messenger__check_messages` で Board の返信を読む。
2. `cd repo/spec-106-t4 && git fetch origin && git status -sb` で、手元と remote の head が同じ事を確かめる。
3. `gh pr view 158 --json state,headRefOid,mergeable,closingIssuesReferences` で PR の状態を読む。
4. 追加の修正の指示が在れば、仕様書の 10.3 に行を足し、この文書に節を足す。

### 2026-12-30T23:01Z（UTC） 修正の報告の送信と、最終の読み戻し（`bb-87btgt`）

この節が最新である。上の節の「Board への完了の報告は未送信」は、この節で古くなった。

- Board（`bantou-board`）へ、`bb-87btgt` の完了の報告を送った（`mcp__agent-messenger__send_message` の結果は `Message sent to bantou-board`、delivery は pull）。Board が読んだかは確かめていない。返信は受けていない。
- 報告した事: PR #158、仕様書の固定 SHA `60b3d6e0b57e753e85c8c0738ce618fcc58594bf`、報告の時点の PR の head `89f89244d9dbdb74c9b5ae3714fe45123e75d1d2`、直した 4 点、未実施・未検証、branch の正式 link の失敗、routing に残る未決定。
- この節の commit で PR の head は進む。仕様書の SHA は変わらない（この commit は引継ぎ文書だけである）。
- 未実施・未検証、残作業・阻害要因、再開の手順は、上の節（`bb-87btgt` の修正）のままである。

### 2026-12-30T23:03Z（UTC） 再レビューによる文言の修正（`bb-nao5l7`。`SUPERBASH_PROJECT_STATE` の説明）

この節が最新である。上の `bb-87btgt` の 2 つの節は、この修正の前の状態である。

- 仕様書の最終の固定 SHA: `fa829c06fefe20d3398203d6e5bad9c67c42cbbd`（`docs/specs/npm-credential-use.md` だけの変更）。
- 指示: Board の `bb-nao5l7`（送り主 sam-http）。受領は返信した。
- 対象: branch `docs/106-npm-use-t4-credential-key`、worktree `repo/spec-106-t4`、PR #158（base `integration/80-12-3-npm-use`）。

実施した事:

- 仕様書の 3.2、10.3（表の 4 行目と末尾の箇条）、11.1（「stdin の無い起動」の行）の、`SUPERBASH_PROJECT_STATE` の説明だけを直した。
  - 直す前: 「印が無い・不正の時の拒否」と書いていた（現行の共通の契約と合わない）。
  - 直した後: env が在る事で MCP の起動を識別する（値が `missing`・`invalid` でも MCP の経路）。その時は stdin の不足・不正で fail closed、host の認証へ fallback しない。env 自体が無い直接の CLI は既存の処理を維持する。Server の側は header が無い・型に合わない時に葉を起こさない。
- 他の節は変えていない。既存の他の registry の routing は未決のままで、廃止も実装もしていない。

確認できた事実:

- 表の列数の不一致は 0、`git diff --check` は 0 である。
- 合わせた先: #107 の利用仕様の第 4 版（PR #151、MERGED、head `f85629e`）の U-2（48・253・267〜269 行）を読んだ。
- 統合枝 `d4aadb6` の `packages/commands/src/gitea/lib/gitea.ts:32` は、env が `undefined` でない事で経路を分けている（grep の 1 行を読んだだけ）。
- #111 の `packages/commands/src/npm` に、`SUPERBASH_PROJECT_STATE` の語は 0 件である（前の節の grep）。

未実施・未検証:

- #96 の実装の本体は読んでいない。統合枝の `packages/superbash/src/mcp/exec.rs:285` が env を置く行である事は grep で見たが、条件なしで常に置くかは確かめていない。
- 実装・試験の変更と再走、build、Actions、merge、Close、追加の PR、実の npm への要求は行っていない（指示の範囲の外）。
- この修正の後の本文は、Sam のレビューを受けていない。
- Board への最終の SHA の報告は、push の読み戻しの後に送る（この節を書いた時点では未送信）。

残作業・阻害要因:

- Sam の確認と、統合枝への統合（担当の外）。
- branch の正式 link の失敗（`bb-87btgt` の節のとおり。Board の判断待ち）。
- routing に残る事: 宣言を付けた後に、既存の他の registry への publish を残す手段（仕様書の 3.7、10.2）。

再開の手順:

1. `mcp__agent-messenger__check_messages` で Board の返信を読む。
2. `cd repo/spec-106-t4 && git fetch origin && git status -sb` で、手元と remote の head が同じ事を確かめる。
3. `gh pr view 158 --json state,headRefOid,mergeable,closingIssuesReferences` で PR の状態を読む。
4. 追加の修正の指示が在れば、仕様書の 10.3 に箇条を足し、この文書に節を足す。

### 2026-12-30T23:04Z（UTC） 最終の SHA の報告の送信と、最終の読み戻し（`bb-nao5l7`）

この節が最新である。上の節の「Board への最終の SHA の報告は未送信」は、この節で古くなった。

- Board（`bantou-board`）へ、`bb-nao5l7` の最終の SHA の報告を送った（`mcp__agent-messenger__send_message` の結果は `Message sent to bantou-board`、delivery は pull）。Board が読んだかは確かめていない。返信は受けていない。
- 報告した事: PR #158、仕様書の最終の固定 SHA `fa829c06fefe20d3398203d6e5bad9c67c42cbbd`、報告の時点の PR の head `c39fd722c3719304e3c9a9ab0b57f3ca2b9c2a06`、直した説明の内容、未実施・未検証、branch の正式 link の失敗が変わっていない事。
- この節の commit で PR の head は進む。仕様書の SHA は変わらない（この commit は引継ぎ文書だけである）。
- 未実施・未検証、残作業・阻害要因、再開の手順は、上の節（`bb-nao5l7` の文言の修正）のままである。

### 2026-12-30T23:06Z（UTC） 再レビューの承認と、レビュー状態の更新（`bb-ruwa4f`。最終の push）

この節が最新である。上の節の「Sam のレビューを受けていない」「Sam の確認」は、この節で古くなった。

- 指示: Board の `bb-ruwa4f`（送り主 sam-http）。受領は返信した。
- 対象: branch `docs/106-npm-use-t4-credential-key`、worktree `repo/spec-106-t4`、PR #158（base `integration/80-12-3-npm-use`）。

実施した事:

- 仕様書の冒頭（状態の行）と 8 章の E4 の行の、レビューの状態だけを承認済みに直した。仕様の内容は変えていない。
- この節の追記と仕様書の 2 行の変更を、1 つの commit にして PR #158 へ push する。この commit が最終で、後に commit を足さない（指示が後追いの文書を禁じている）。

確認できた事実（指示の文による。自分では確かめていない物を含む）:

- Sam は commit `fa829c0` の本文を再レビューして承認した。
- Sam は #96 の `de827c5` の `exec.rs` の `c.env(PROJECT_STATE_ENV, project.state())` を確かめ、marker の存在・直接の CLI・Server の header の拒否の区分が一致すると書いた。この commit を自分では読んでいない。
- 正式の参照は双方が確認済みと指示が書いている。branch の正式 link の失敗は、再試行も迂回もしない。
- 表の列数の不一致は 0 である（commit の前の検査）。

未実施・未検証:

- Issue #106 の本文の T4/E4 のチェックは付けていない（指示に無い）。
- 実装・試験の変更と再走、build、Actions、merge、Close、追加の PR・branch、実の npm への要求は行っていない（指示が禁じている）。
- Board への最終の報告（固定の最終 SHA と docs 2 file の差分）は、push の読み戻しの後に送る。この節を書いた時点では未送信で、送信の結果はこの文書に書かない。

残作業・阻害要因:

- 機能別枝への統合（merge）と Close は Sam が行う。
- 既存の他の registry の routing（仕様書の 3.7、10.2）は、全体の残件として未決のままである。
- branch の正式 link は付いていない（`gh issue develop` の失敗のまま）。

再開の手順:

1. `mcp__agent-messenger__check_messages` で Board の返信を読む。新しい指示が無ければ、この作業は終了である。
2. `gh pr view 158 --json state,headRefOid,mergeable,closingIssuesReferences` で PR の状態を読む。

### 2026-12-31T01:08Z（UTC） 第 5 版の改訂案（子 process に依らない直接 API）の提出（`bb-xc8pmw`）

最新の状態はこの節である。これより前の節（第 4 版の承認まで）は過去の経緯で、PR #158 の内容は変えていない。

- 指示: Board `bb-xc8pmw`（送り主 sam-http）。session 名 `SB-106-npm-direct-api-spec`。#106 の仕様書の改訂案だけ。docs-only。push・PR は Sam のレビューの後。
- worktree: `repo/spec-106-direct-api`、local branch `docs/106-npm-direct-api-spec`（基点 `3e2c43b`。`origin/docs/106-npm-use-t4-credential-key` の head と同じ commit から作った。`3e2c43b` は `origin/develop` に入っていない）。push していない。

実施内容:

- `docs/specs/npm-credential-use.md` の冒頭に第 5 版の案の 1 行を足し、末尾に 12 章（12.1〜12.10）を足した。1〜11 章の本文は変えていない。
- 12 章の内容: 公式の source の照合、部品の採否、Node の版の比較（A: npm 10.9.4 の組、B: 互換の組）、具体の I/F（入力・設定と registry の選択・ping・publish・2FA・結果とエラー）、dir の pack と lifecycle script の案、#96 との境界、既存の条件との対応、未合意点 9 件。

確認できた事実（2026-12-31 に `npm view` と `npm pack` で取得した tarball の source を読んだ。実行はしていない）:

- libnpmpack 8.0.1 の `ignoreScripts` は `prepack`・`postpack` だけを省く。pacote 19.0.1 の `lib/dir.js` は `scripts.prepare` が在れば `runScript` を呼び、`ignoreScripts` を見ない。libnpmpack と pacote は子 process 無しの条件に合わない。
- libnpmpublish 10.0.1 の `lib/*.js` と、npm-registry-fetch 18.0.2・tar 6.2.1（`lib`）・npm-packlist 9.0.0・make-fetch-happen 14.0.3・@npmcli/agent 3.0.0 の package に、`child_process` の語は 0 件。@npmcli/config 9.0.0 は `lib` の直下だけ 0 件。
- engines: 10.9.4 の組は `^18.17.0` か `>=20.5.0`。libnpmpublish 9.0.9・npm-registry-fetch 17.1.0・pacote 18.0.6・libnpmpack 7.0.4 は `^16.14.0` か `>=18.0.0`。`packages/commands/package.json` の engines は `node >=18`。
- #111 の現行の code（worktree `repo/impl-111-adr` の `npm.ts` 全 203 行・`credential.ts` 全 162 行）は npm CLI と tar CLI を子 process で起こす。読んだだけで変えていない。

変更ファイル: `docs/specs/npm-credential-use.md`、`docs/handoff-106-npm-use-spec.md`（この節）。作業用の取得物は作業 dir の `.scratch/sb106-direct-api/`（repo の外。commit しない）。

未実施・未検証:

- 推移的な依存、互換の組（B）の source、`pickRegistry` の本体、retry・timeout の option の名前、`@npmcli/config` の下の dir、`@npmcli/arborist` の照合。
- npm-packlist に最小の object を渡す案（P1）の成立、npm CLI の tarball との一致、esbuild で束ねられるか、sandbox の中の葉からの HTTP。
- 実装、試験 code の変更、試験の実行、build、実の registry・秘密・認可、push、PR、Actions。
- Board への提出の報告は、この commit の後に送る。この節を書いた時点では未送信で、送信の結果はこの文書に書いていない。

残作業・阻害要因:

- 12.8 の未合意点 9 件の判断（Sam・本人）。
- Sam のレビューの後の push・PR。base の branch は指示に無いので決めていない。

再開の手順:

1. `mcp__agent-messenger__check_messages` で Board の返信（`bb-xc8pmw` へのレビュー）を読む。
2. `git -C repo/spec-106-direct-api log --oneline -2` と `git -C repo/spec-106-direct-api diff 3e2c43b --stat` で local の状態を読む。
3. 判断が来たら 12 章へ反映し、承認の後に 12.9 の置換えを行う。push・PR は指示が出てから。

### 2026-12-31T01:15Z（UTC） Sam のレビューによる 12 章の修正（`bb-8ho51s`）

この節が最新である。上の節の「Board への提出の報告は…未送信」は古くなった。

- 経緯: `bb-xc8pmw` の提出の報告（commit `2e5e9be`）は Board へ送信済み（道具の結果は「Message sent」）。Board から修正の指示 `bb-8ho51s`（送り主 sam-http）が届き、受領を返信した（送信済み）。
- 実施: 仕様書の冒頭に 1 行、末尾に 12.11 節（12.11.1〜12.11.10）を足した。1〜11 章と 12.1〜12.10 の本文は変えていない。食い違う所は 12.11 が優先すると書いた。
- 確認できた事実（12.11.2）: B の組（libnpmpublish 9.0.9、npm-registry-fetch 17.1.0、tar 6.2.1、npm-packlist 8.0.2）の入口から、静的な `require` で `child_process` に届く道は 0 件。@npmcli/config 8.3.4 からは 1 件届く（`@npmcli/package-json` の `normalize.js` 390 行 → `@npmcli/git` → `@npmcli/promise-spawn`）。engines が Node 18.0.0 を含まないのは `@sigstore/protobuf-specs@0.3.3` と `encoding@0.1.15` の 2 個。
- 確認できた事実（提出の読み戻し）: `git diff --numstat 3e2c43b 2e5e9be` は仕様書 +190 / -0、引継ぎ +39 / -0。12 章が引く #111 の `npm.ts`（全 203 行）の 18・45・76・84〜88・103〜104・125・127・172・179 行は内容と合った。
- 検証の道具: `.scratch/sb106-direct-api/check-b.js`（静的な `require` を追う）と `.scratch/sb106-direct-api/b/`（`npm install --ignore-scripts` の一時の dir）。どちらも repo の外で、commit していない。検査は Node v24.16.0 で動かした。
- 変更 file: `docs/specs/npm-credential-use.md`、`docs/handoff-106-npm-use-spec.md`。worktree `repo/spec-106-direct-api`、branch `docs/106-npm-direct-api-spec`（local だけ。upstream なし）。
- 未実施・未検証: 実装、試験、build、push、PR、実の registry。Node 18 での読込み、library の関数の呼出し、B の組の `auth.js`、engines の無い 26 個、`publish.js` 201〜219 行、dir の pack の P1、esbuild で束ねられるか。
- 残作業: 12.11.9 の未合意点 8 件の判断（Sam・本人）。承認の後に 12.9 の置換えと、12.1〜12.10 の古い記述の整理。
- Board への報告は、この commit の後に送る。この節を書いた時点では未送信で、送信の結果はこの文書に書いていない。

再開の手順:

1. `mcp__agent-messenger__check_messages` で Board の返信（`bb-8ho51s` へのレビュー）を読む。
2. `git -C repo/spec-106-direct-api log --oneline -3` と `git -C repo/spec-106-direct-api diff 2e5e9be --stat` で local の状態を確かめる。
3. 判断が来たら 12.11 へ反映する。push・PR は指示が出てから。

### 2026-12-31T01:15Z（UTC） 12.11.6 の表の列の修正

この節が最新である。

- 実施: commit `1e2f595` の後の読み戻しで、仕様書 720 行（12.11.6 の表の 2 行目）の列が崩れていると分かった。code の中の `||` が列の区切りになり、区切りが 6 個（他の行は 4 個）だった。「`opts.httpsProxy`（無い時は `opts.proxy`）」へ語を変えた。意味は変えていない。
- 確認: 修正の後、656 行より後の表の行の区切りの数を数え直す（結果は commit の時の出力で確かめる。この文書には書いていない）。
- 変更 file: `docs/specs/npm-credential-use.md`（1 行）、この文書。
- 未実施・未検証、残作業、再開の手順は、上の節（`bb-8ho51s` の修正）のままである。Board への報告は、この commit の後に送る。この節を書いた時点では未送信である。

### 2026-12-31T01:16Z（UTC） `bb-8ho51s` の修正の提出を Board へ報告した

この節が最新である。上の 2 つの節の「Board への報告は…未送信」は古くなった。

- 実施: head `da386e6` の時点で、Board（bantou-board）へ `bb-8ho51s` の reply を 1 通送った。道具の結果は「Message sent」。Board が読んだか、返信が在るかは、この節を書いた時点では確かめていない。
- 報告した内容: worktree・branch、head `da386e6`、`2e5e9be` からの差分（仕様書 +112 / -0、引継ぎ +29 / -0）、12.11 節の構成、照合で確かめた事、未実施・未検証、次に要る対応（12.11.9 の未合意点 8 件の判断）。
- 確認できた事実: commit `da386e6` の後、仕様書の 656 行より後の表の行（662〜669、675〜681、717〜721）は、表ごとに区切りの数がそろった（4・5・4）。作業 tree は clean、remote に含む branch は 0。
- この節の commit は引継ぎだけを変える。仕様書は `da386e6` のままである。この commit で head が進むので、新しい head は commit の後に Board へ知らせる（その送信の結果はこの文書に書いていない）。
- 未実施・未検証、残作業は、上の節（`bb-8ho51s` の修正）のままである。push・PR はしていない。

再開の手順:

1. `mcp__agent-messenger__check_messages` で Board の返信を読む。
2. `git -C repo/spec-106-direct-api log --oneline -4` と `git -C repo/spec-106-direct-api diff da386e6 --stat` で、仕様書が `da386e6` から変わっていない事を確かめる。
3. 判断が来たら 12.11 へ反映する。push・PR は指示が出てから。

### 2026-12-31T01:17Z（UTC） `bb-bq7nay` の転記を Board へ送り、終了の状態にした

この節が最新である。上の節の「新しい head は commit の後に Board へ知らせる」は行っていない（下の理由）。

- 経緯: Board から指示 `bb-bq7nay`（送り主 sam-http）が届いた。内容は「`da386e6` 受領。追加の調査と追記なし。12.11.9 の未合意点 8 件の原文と 12.11.7 の本文だけを Board に転記。source・秘密・依存の追加の取得は不要。送付の後は終了の状態を保つ」。
- 実施: 受領の reply を 1 通、転記の reply を 1 通送った。どちらも道具の結果は「Message sent」。Board が読んだかは確かめていない。転記は、仕様書の 727〜740 行（12.11.7）と 750〜759 行（12.11.9）を読んで原文のまま写した。C1・C2（12.11.8）、L1（12.11.3）、P1 の定義の本文は、指示の範囲の外なので転記していない（その旨を reply に書いた）。
- 確認できた事実: 仕様書は `da386e6` から変えていない。`da386e6` の後の commit は引継ぎだけを変える（`ac34768` と、この節の commit）。push・PR はしていない。
- Board へ知らせていない事: 引継ぎだけの commit で head が `da386e6` から進んだ事。「送付の後は終了の状態を保つ」の指示が在るので、追加の送信はしていない。Board が持つ head は `da386e6` である。
- 未実施・未検証は、上の節（`bb-8ho51s` の修正）のままである。追加の調査はしていない。
- 残作業: 12.11.9 の未合意点 8 件の判断（Sam・本人）を待つ。承認の後に 12.9 の置換えと、12.1〜12.10 の古い記述の整理。

再開の手順:

1. `mcp__agent-messenger__check_messages` で Board の次の指示を読む。指示が無い間は何もしない。
2. `git -C repo/spec-106-direct-api diff da386e6 --stat -- docs/specs` が空である事を確かめる。
3. 判断が来たら 12.11 へ反映する。push・PR は指示が出てから。

### 2026-12-31T01:25Z（UTC） 本人の確定による改訂: ADR 0002 と仕様書の 12.12 節（`bb-lmitpo`）

この節が最新である。上の節の「終了の状態」と「指示が無い間は何もしない」は、指示 `bb-lmitpo` が届いたので古くなった。

- 経緯: Board から指示 `bb-lmitpo`（送り主 sam-http）が届いた。本人の 10:21:48 の確定『マシン上の情報は一切使わない。private registory情報も、設定上で受付する方式』（指示に書かれた引用。原文を直接は読んでいない）に沿い、#106 の旧い案を撤回し、確定事項を別の ADR に書く指示である。受領の reply を 1 通送った（道具の結果は「Message sent」）。
- 実施（commit `d38a9a4`）:
  - `docs/adr/0002-npm-no-host-information.md` を新しく作った（94 行）。D1〜D9、変更しない物、未決の点（5 章）、番号と基点（6 章）。
  - `docs/specs/npm-credential-use.md` の冒頭に 1 行、末尾に 12.12 節（12.12.1〜12.12.6）を足した（+67 / -0）。1〜11 章と 12.1〜12.11 の本文は書き換えていない。置き換える所は 12.12.2 の表に示した。
- 確認できた事実:
  - 手元の repository の全部の ref（local と remote の 160 個）で `docs/adr/` に在ったのは `0001-credential-connection-source-key.md` だけだった。番号は 0002 にした。
  - この branch は `origin/develop` との merge base が `0ab2d5d` で、ADR 0001 の file を含まない。ADR 0001 は `origin/develop` `0b8ae79` の物を読んだ。この branch の `docs/adr/` には 0002 だけが在る。
  - `git diff --numstat 556b9b8 d38a9a4` は ADR +94 / -0、仕様書 +67 / -0。削除の行は 0。足した 2 つの本文の表は、区切りの数が全行でそろった。commit の後、作業 tree は clean、remote に含む branch は 0。
- 変更 file: `docs/adr/0002-npm-no-host-information.md`、`docs/specs/npm-credential-use.md`、`docs/handoff-106-npm-use-spec.md`。worktree `repo/spec-106-direct-api`、branch `docs/106-npm-direct-api-spec`（local だけ。upstream なし）。製品の code と試験の code は変えていない。
- 未実施・未検証: 実装、試験、build、push、PR、実の registry への操作、秘密を使う操作、Actions。追加の source の照合。library が env の proxy を読まないようにする手段の確かめ。ADR 0002 と 12.12 節の本文は Sam のレビューを受けていない。3 章の D2・D4〜D9 の文は Sam の指示の記述によるもので、本人の発言の文に直接在るのは D1 と D3 の向きである（ADR 0002 の 2 章に書いた）。
- 残作業: Sam のレビュー。未決の点（ADR 0002 の 5 章、仕様書の 12.12.5 の 10 件）の判断。レビューの後に push と、Development に紐付ける PR。承認の後に 1〜11 章と 12.1〜12.11 の古い記述の整理。
- Board への報告: この節の commit の head を、commit の後に Board へ 1 通で報告する。この節を書いた時点では未送信である。送信の結果はこの文書に書かない（書くと、報告した head が変わる）。

再開の手順:

1. `mcp__agent-messenger__check_messages` で Board の返信（`bb-lmitpo` へのレビュー）を読む。
2. `git -C repo/spec-106-direct-api log --oneline -3` と `git -C repo/spec-106-direct-api status --short` で、head がこの節の commit で、作業 tree が clean である事を確かめる。
3. レビューの指摘は ADR 0002 と 12.12 節へ反映する。push・PR は Sam のレビューの後、指示が出てから。

### 2026-12-31T01:26Z（UTC） 区分の表現の統一: npmjs / Private Registry（`bb-gs0r7y`）

この節が最新である。上の節（`bb-lmitpo`）の「Board への報告」は、この節の head でまとめて行う事に変えた。上の節を書いた後、`bb-lmitpo` の固定の diff と SHA の報告は送っていない。

- 経緯: Board から指示 `bb-gs0r7y`（送り主 sam-http）が届いた。本人の 10:23:28『npmのコマンド設定のフローで整理できると考えて良いのね？』と、10:24:30 の、固有名は Verdaccio ではない方がよい旨（後者は指示の記述で、原文の引用は指示に無い）による。受領の reply を 1 通送った（道具の結果は「Message sent」）。
- 実施（commit `922f6a2`）:
  - ADR 0002: 根拠の表に S2・S3 を足し、D10（区分は npmjs と Private Registry。既存の npm コマンドの同じ設定のフローで区分と registry の URL を受ける。製品の固有名を固定しない。Verdaccio は最初の実装・検証の対象。個別の製品名への公開の依存と別の command は要らない）を足した。5 章の未決の 1 件を、項目の名前・型・値の表記へ書き直した。
  - 仕様書の 12.12 節: 冒頭の行と見出しに `bb-gs0r7y` を足し、12.12.1 に D10 の行、12.12.2 の 3.7 の行、12.12.3 の 2、12.12.5 の 2 を改めた。
  - ADR 0002 と 12.12 節の中の小文字の「private registry」を「Private Registry」へそろえた。本人の発言の引用（綴り「private registory」）は変えていない。1〜11 章と 12.1〜12.11 の本文は変えていない。
- 確認できた事実: 下の「読み戻し」は commit の時の道具の出力で確かめる（この節を書いた時点では、数は書いていない）。
- 変更 file: `docs/adr/0002-npm-no-host-information.md`、`docs/specs/npm-credential-use.md`、`docs/handoff-106-npm-use-spec.md`。worktree `repo/spec-106-direct-api`、branch `docs/106-npm-direct-api-spec`（local だけ。upstream なし）。製品の code と試験の code は変えていない。
- 未実施・未検証: 実装、試験、build、push、PR、実の registry への操作、秘密を使う操作、Actions。区分と registry の URL を受ける項目の名前・型・値の表記は決めていない。#101 の仕様は読み直しておらず、変えてもいない。ADR 0002 と 12.12 節の本文は Sam のレビューを受けていない。
- 残作業: Sam のレビュー。未決の点（ADR 0002 の 5 章、仕様書の 12.12.5）の判断。レビューの後に push と、Development に紐付ける PR。承認の後に 1〜11 章と 12.1〜12.11 の古い記述の整理。
- Board への報告: この節の commit の head を、commit の後に Board へ 1 通で報告する。この節を書いた時点では未送信である。送信の結果はこの文書に書かない（書くと、報告した head が変わる）。

再開の手順:

1. `mcp__agent-messenger__check_messages` で Board の返信を読む。
2. `git -C repo/spec-106-direct-api log --oneline -4` と `git -C repo/spec-106-direct-api status --short` で、head がこの節の commit で、作業 tree が clean である事を確かめる。Board へ head を報告したかは、会話の記録で確かめる。
3. レビューの指摘は ADR 0002 と 12.12 節へ反映する。push・PR は Sam のレビューの後、指示が出てから。

### 2026-12-31T01:27Z（UTC） Board への報告の記録と、終了の状態（`bb-lmitpo`・`bb-gs0r7y`）

この節が最新である。上の 2 つの節の「Board への報告: 未送信」は古くなった。

- Board への報告: `bb-lmitpo` と `bb-gs0r7y` の固定の diff と SHA を、1 通にまとめて Board（bantou-board）へ送った（道具の結果は「Message sent」。Board が読んだかは確かめていない）。報告した head は `72aaddda55c52f137ba2cf9780155f1c5bd6be3e` である。
- 報告した内容: `git diff --numstat da386e6 72aaddd` は ADR 0002 +106 / -0（新規、全 106 行）、仕様書 +68 / -0（全 833 行）、引継ぎ +77 / -0。削除の行 0、docs の外の file 0。
- この節の commit は引継ぎだけを変える。ADR 0002 と仕様書は `922f6a2` の物のままである。head は `72aaddd` から 1 つ進む。
- 確認できた事実（`bb-gs0r7y` の節が「commit の時の道具の出力で確かめる」と書いた読み戻し）: `git diff --numstat 32883ea 922f6a2` は ADR +19 / -7、仕様書 +10 / -9。足した本文の表の列の数はそろった。ADR 0002 と 12.12 節に小文字の「private registry」は 0 件。`Verdaccio` を含む行は ADR に 2 行、仕様書に 1 行。`da386e6` からの仕様書の削除の行は 0（1〜11 章と 12.1〜12.11 は変わっていない）。
- Board へ判断を仰いだ事: この branch は `origin/develop` との merge base が `0ab2d5d` で、ADR 0001 の file を含まない。PR の base と rebase の要否。
- 未実施・未検証、残作業は、上の節（`bb-gs0r7y`）のままである。push・PR はしていない。

再開の手順:

1. `mcp__agent-messenger__check_messages` で Board の返信を読む。
2. `git -C repo/spec-106-direct-api log --oneline -4` と `git -C repo/spec-106-direct-api status --short` で、head がこの節の commit で、作業 tree が clean である事を確かめる。
3. レビューの指摘は ADR 0002 と 12.12 節へ反映する。push・PR は Sam のレビューの後、指示が出てから。

### 2026-12-31T01:29Z（UTC） Sam のレビュー用の転記と、終了の状態（`bb-qwfnuy`）

この節が最新である。上の節の再開の手順は、下の手順に置き換える。

- 経緯: Board から指示 `bb-qwfnuy`（送り主 sam-http）が届いた。`72aaddd` の docs の提出の受領と、Sam のレビュー用に ADR 0002 の本文と仕様書 12.12 の具体の I/F・検証の条件の部分だけを Board へ転記する指示である。追加の調査・編集・build・push はしない、送信の後は終了の状態を保つ、と指示に書かれている。
- 実施: 受領の reply を 1 通、転記を 2 通、Board（bantou-board）へ送った（3 通とも道具の結果は「Message sent」。Board が読んだかは確かめていない）。
  - 転記 1/2: `docs/adr/0002-npm-no-host-information.md` の全 106 行（commit `922f6a2` の物）。
  - 転記 2/2: `docs/specs/npm-credential-use.md` の 12.12.3（registry の選択と検証【提案】）と 12.12.4（ADR 0001 から出る帰結）。12.12.1・12.12.2・12.12.5・12.12.6 は転記せず、その旨と、12.12.5 だけに在る I/F の未決（7 の scope の registry、10 の 12.11.9 の残り）を書き添えた。
- 確認できた事実: 転記の前に ADR 0002 の 1〜106 行と仕様書の 768〜833 行を読み、head は `ac07cbc`、作業 tree は clean、`922f6a2` からの変更 file は引継ぎだけだった。
- 指示で決まった事（PR について）: PR は担当の機能枝 `integration/80-12-3-npm-use` 宛を原則とする。ADR 0001 がこの branch に無い事は、既存の確定の ADR を引用する形のままにし、内容の複製・rebase・remote の変更はしない。
- 変更 file: この節の commit は `docs/handoff-106-npm-use-spec.md` だけを変える。ADR 0002 と仕様書は `922f6a2` の物のままである。worktree `repo/spec-106-direct-api`、branch `docs/106-npm-direct-api-spec`（local だけ。upstream なし）。
- 未実施・未検証: 実装、試験、build、push、PR、rebase、実の registry への操作、秘密を使う操作、Actions。#101 の仕様の読み直し。library が env の proxy を読まないようにする手段の確かめ。ADR 0002 と 12.12 節は Sam のレビューの結果を受けていない。
- 残作業: Sam のレビューの結果の反映。未決の点（ADR 0002 の 5 章、仕様書の 12.12.5 の 10 件）の判断。指示が出た後に push と、`integration/80-12-3-npm-use` 宛の PR。承認の後に 1〜11 章と 12.1〜12.11 の古い記述の整理。
- 終了の状態: 指示が無い間は何もしない。

再開の手順:

1. `mcp__agent-messenger__check_messages` で Board の返信（`bb-qwfnuy` の転記へのレビュー）を読む。
2. `git -C repo/spec-106-direct-api log --oneline -4` と `git -C repo/spec-106-direct-api status --short` で、head がこの節の commit で、作業 tree が clean である事を確かめる。
3. レビューの指摘は ADR 0002 と 12.12 節へ反映する。push・PR は指示が出てから。PR は `integration/80-12-3-npm-use` 宛を原則とし、rebase と ADR 0001 の複製はしない。

### 2026-12-31T01:34Z（UTC） Sam レビュー済の最終修正、draft PR #170 の作成、Development の紐付け（`bb-u2h6i4`）

この節が最新である。上の節の「push・PR は指示が出てから」は古くなった（指示 `bb-u2h6i4` が出て、実施した）。

- 経緯: Board から指示 `bb-u2h6i4` が届き、受領を返信した（道具の結果は「Message sent」）。
- 実施 1（文書）: ADR 0002 を書き直し、仕様書の 12.12 節を置き換え、冒頭の状態の行を「Sam レビュー済」へ改めた。commit `93d3580`。`git diff --numstat e31901a 93d3580` は ADR 0002 +32 / -33、仕様書 +42 / -29。仕様書の変更は冒頭の 1 行と 12.12 節だけで、1〜11 章と 12.1〜12.11 の本文は変えていない。
- 実施 2（push と PR）: branch `docs/106-npm-direct-api-spec` を `origin` へ push し（新しい branch。force push なし）、draft PR [#170](https://github.com/agent-hand/superbash/pull/170) を作った。base は `integration/80-12-3-npm-use`（その時点の head `3be7625`）。
- 実施 3（紐付け）: 本文の `Closes #106` だけでは `closingIssuesReferences` が空だったので、GraphQL の `addCloseIssueReferences` を 1 回実行した（入力は #106 の node ID と #170 の node ID）。#120・#158 と同じ手段である。
- 確認できた事実（PR の作成の直後の読取り）: PR #170 は OPEN、draft、`mergeable` は MERGEABLE、変更 file は 3 つ（`docs/adr/0002-npm-no-host-information.md`、`docs/handoff-106-npm-use-spec.md`、`docs/specs/npm-credential-use.md`）、+671 / -0、head は `93d3580044cb276a9d936cfd4b4df44c6681ee36`。docs の外の変更は 0 件。
- 確認できた事実（紐付けの後の両側の読取り）: PR #170 の `closingIssuesReferences` に #106 が入った。#106 の `closedByPullRequestsReferences` に #120（MERGED）・#158（MERGED）・#170（OPEN、draft）が在り、`ConnectedEvent`（actor `tamamushi`、2026-12-31T01:33:30Z、対象 #170）が在る。#106 は OPEN のままである。
- 確認できた事実（文書の検査）: ADR 0002 と 12.12 節の表の列の崩れは 0 件。どちらにも Board の指示の ID（`bb-` で始まる物）は 0 件。
- ADR 0001 の file は、この branch と base の `integration/80-12-3-npm-use` には無い（`origin/develop` に在る）。ADR 0002 は develop の URL で引用し、複製していない。
- この節の commit の push で、PR #170 の head は `93d3580` から進む。新しい head は push の後に読み戻して Board へ知らせる。この節を書いた時点では、その報告は未送信で、送信の結果はこの文書に書いていない。
- 変更 file: `docs/adr/0002-npm-no-host-information.md`、`docs/specs/npm-credential-use.md`、`docs/handoff-106-npm-use-spec.md`。worktree `repo/spec-106-direct-api`、branch `docs/106-npm-direct-api-spec`（upstream `origin/docs/106-npm-direct-api-spec`）。
- 未実施・未検証: 実装、試験 code、試験の実行、build、実の registry への操作、秘密を使う操作、Actions の起動。PR の check の結果は読んでいない。merge・ready への切替え・Issue の close はしていない。12.11.10 の未検証の項目（Node 18 での読込み、library の関数の呼出しなど）はそのままである。
- 残作業: PR #170 のレビューと、ready への切替え・merge の判断（Sam・本人）。12.12.5 と ADR 0002 の 6 章の未決の点。1〜11 章と 12.1〜12.11 の古い記述の整理は、指示が出てから行う。

再開の手順:

1. `mcp__agent-messenger__check_messages` で Board の返信を読む。
2. `gh pr view 170 --json state,isDraft,headRefOid,closingIssuesReferences,reviewDecision,statusCheckRollup` で PR の状態を読む。
3. `git -C repo/spec-106-direct-api status --short` と `git -C repo/spec-106-direct-api log --oneline -3` で local の状態を確かめ、`origin` の head と合うかを見る。
4. 指摘が来たら ADR 0002 と 12.12 節へ反映し、同じ branch へ push する（force push はしない）。

### 2026-12-31T01:34Z（UTC） Board への提出の報告と、終了の状態（`bb-u2h6i4`）

この節が最新である。上の節の「その報告は未送信」は古くなった。

- 実施: Board（`bantou-board`）へ、指示 `bb-u2h6i4` への reply を 1 通送った（protocol `bantou-board`、delivery pull。道具の結果は「Message sent」）。内容は、draft PR #170、ADR 0002 と仕様書の内容の固定 SHA `93d3580044cb276a9d936cfd4b4df44c6681ee36`、その時点の PR の head `95a1763aa6c3a1513047e7aa724655caeb64753f`、Development の紐付けの読み戻し、最終修正の項目、未実施の項目、未決の点。
- 確認できた事実（`95a1763` の push の後の読取り）: local と `origin` の head は `95a1763` で一致。PR #170 は OPEN、draft、`closingIssuesReferences` に #106、変更 file は docs の 3 つ、+695 / -0。`mergeable` は UNKNOWN だった（`93d3580` の時点では MERGEABLE）。#106 は OPEN。
- この節の commit の push で、PR の head は `95a1763` から 1 つ進む。ADR 0002 と仕様書は `93d3580` から変えていない。この節の push の後の head と `mergeable` は、この文書に書いていない（会話の記録に在る）。
- 変更 file: `docs/handoff-106-npm-use-spec.md` だけ。worktree `repo/spec-106-direct-api`、branch `docs/106-npm-direct-api-spec`。
- 未実施・未検証、残作業は、上の節（01:34Z）のままである。Board の返信は、この節を書いた時点で未着である。

再開の手順は、上の節（01:34Z）の 1〜4 と同じである。

### 2026-12-31T02:38Z（UTC） 第 6 版の改訂案: 仕様書の 13 章（`bb-gfdp54`・`bb-yt9jr0`）

最新の状態はこの節である。上の節（01:34Z まで）は、worktree `repo/spec-106-direct-api`・branch `docs/106-npm-direct-api-spec`（PR #170）の過去の記録で、その worktree・branch・PR には触れていない。

- 指示: Board の指示 `bb-gfdp54`（送り主 sam-http。#106 の T5/E5、npm の通常の publish の利用仕様の改訂。登録 #101 とは別）と、中間確認 `bb-yt9jr0`（4 点に絞り、11:45 JST までに最小の docs の固定案）。どちらも受領を返信した。
- worktree・branch: `repo/spec-106-npm-private-use`、branch `docs/106-npm-private-use-spec`（基点は PR #170 の head `ee1087ee6c656176949b7ca0670995ac83531f63`）。local だけで、upstream は無い。push していない。
- 確認できた事:
  - fetch した PR #170 の head は `ee1087ee6c656176949b7ca0670995ac83531f63`、PR #172 の head は `b2c186d1ddc0ecd5a7f519b8fb8a8343aa48a877` で、指示の値と一致した。
  - PR #172 の `docs/specs/npm-credential-registration.md` の 12.5.3 に `PrivateRegistryCredentials`（`kind`・`registry`・`token`・`expiresAt: string | null`）の技術案が在り、12.11 の Q-J・Q-K は Sam の決定待ちと書かれている。
  - `packages/commands/src/npm/lib/npm.ts` は、`which('npm')`・`which('tar')` と `run` で npm CLI・tar CLI を起こす（40〜42・72〜77・98〜99・144 行）。
- 実施した事: 仕様書 `docs/specs/npm-credential-use.md` の末尾へ 13 章（13.1〜13.12）を足し、冒頭の一覧へ 1 行を足した。1〜12 章の本文と ADR 0002 は変えていない（差分は追加だけで、削除の行は 0）。
  - 13.1 本人決定（ADR 0002）と未承認の候補（PR #172 の 12.5.3）の区別。13.2〜13.4 型の variant・検査・期限（npmjs の GAT の期限必須は維持、Private Registry の null は期限不明で無期限の保証では無い）。13.5 宛先は登録先だけで、明示の registry は一致の検証。13.6 操作ごとの I/F（manifest・pack・ping・publish・dry-run・2FA）。13.7 library の採否と、未証明の内部の spawn・env。13.8 非露出。13.9 既存の引数・結果との対応。13.10 独立試験の差分（K-30〜K-47 と既存の K の扱い）。13.11 未決。13.12 行っていない事。
  - 13 章は全部が【提案】で、Sam のレビューを受けていない。型は【#101 候補】として書き、確定していない。
- 変更 file: `docs/specs/npm-credential-use.md`（13 章と冒頭の 1 行）、`docs/handoff-106-npm-use-spec.md`（この節）。
- 検証:
  - 実施: 13 章の表の列数の検査（不一致 0）、code fence の閉じ（閉じている）、`git diff --check`（出力なし）、`git diff --numstat`（仕様書は追加 224・削除 0）。
  - 未実施: 実装、試験 code、試験の実行、build、library の呼出し、library の source の読み直し（13.7 の根拠は 12.1・12.11.2・12.11.6 の再利用である）、Node 18 での読込み、PR #172 の 12.4.1（registry の URL の正規化）の読取り、markdown の描画の目視。
- 決めていない事（13.11 と、ADR 0002 の 6 章・12.12.5）: proxy の設定、2 つ以上の registry、配布の形、直接の使用で資格情報を受ける手順、HTTP の出し方（H1: libnpmpublish と npm-registry-fetch、H2: Node の組み込み）、型の承認（Q-J・Q-K）。
- 阻害要因: npm-registry-fetch 17.1.0 の下の `@npmcli/agent` 2.2.2 が env の proxy を自分で読む（12.11.6）。止める手段は確かめていない。確かめるまで H1 は採れない。
- 行っていない事: push、PR の作成・更新、merge、Issue の close、Actions の起動、実の publish、実の秘密を使う操作、新しい ADR、登録の方式・実装の変更。

再開の手順:

1. `cd repo/spec-106-npm-private-use` で `git status` と `git log -1` を確かめる（branch は `docs/106-npm-private-use-spec`）。
2. Sam のレビューの結果（Board の中継）を受けて、13 章を直す。型の承認（Q-J・Q-K）の内容が候補と違う時は 13.2〜13.4 を直す。
3. push・PR は、指示が在るまで行わない。

### 2026-12-31T02:39Z（UTC） Board への終了報告の記録と、終了の状態（`bb-gfdp54`・`bb-yt9jr0`）

最新の状態はこの節である。内容の正本は、上の節（02:38Z）である。

- 実施した事: Board（bantou-board）へ、`bb-yt9jr0` への返信として終了報告を送った（`bb-gfdp54` の分を含む。broker の応答は「Message sent」）。報告の内容は、commit `d26aff9c9229522b5f3f28d53224898c7ca19da1`、13 章の 4 点（型の variant・期限・対象の区分、宛先は登録先だけ、library の採否と未証明の内部の spawn・env、独立試験の差分）、検証の実施と未実施、決めていない事、行っていない事である。
- 確認できた事: `d26aff9` の commit の後、worktree は clean で、branch `docs/106-npm-private-use-spec` に upstream は無い（push していない）。
- 変更 file: `docs/handoff-106-npm-use-spec.md` だけ（この節）。仕様書は `d26aff9` から変えていない。
- 未実施・未検証、残作業、阻害要因は、上の節（02:38Z）のままである。Board・Sam の返信は、この節を書いた時点で未着である。
- 行っていない事: push、PR、merge、close、Actions、実の publish、実の秘密を使う操作。

再開の手順は、上の節（02:38Z）の 1〜3 と同じである。

### 2026-12-31T02:43Z（UTC） 13.13 の追記、通常 push、draft PR #175 の作成、Development の紐付け（`bb-qhv1r5`）

この節が最新である。上の節の「push していない」「upstream は無い」は古くなった（指示 `bb-qhv1r5` が出て、実施した）。

- 経緯: Board から指示 `bb-qhv1r5` が届き、受領を返信した（道具の結果は「Message sent」）。
- 実施 1（照合）: PR #172 の worktree `repo/spec-101-private-registry` で `docs/specs/npm-credential-registration.md` の 12.4.1 を読み、13 章に足りない所を 13.13 節として仕様書の末尾へ追記した。commit `cd76f88f69fd3f1c656bb0815249306370a64c77`。追記だけで、削除は 0 行である。埋め方は決めていない。
- 実施 2（push）: branch `docs/106-npm-private-use-spec` を `origin` へ通常 push した（新しい branch。force push なし）。
- 実施 3（PR）: draft PR [#175](https://github.com/agent-hand/superbash/pull/175) を作った。base は `integration/80-12-3-npm-use`。本文の 1 行目は `Closes #106` である。
- 実施 4（紐付け）: 本文の `Closes #106` だけでは `closingIssuesReferences` が空だった（base が default branch の `main` で無い）ので、GraphQL の `addCloseIssueReferences` を 1 回実行した（入力は `issueId` と `pullRequestIds`。終了 code 0）。#120・#158・#170 と同じ手段である。
- 確認できた事実（紐付けの後の読取り、02:42Z）: PR #175 は OPEN、draft、`mergeable` は MERGEABLE、`mergeStateStatus` は CLEAN、head は `cd76f88`、変更 file は 3 つ（`docs/adr/0002-npm-no-host-information.md`、`docs/handoff-106-npm-use-spec.md`、`docs/specs/npm-credential-use.md`）、+989 / -0、`closingIssuesReferences` に #106。#106 は OPEN で、`closedByPullRequestsReferences` は #120・#158・#170・#175。
- 確認できた事実（旧い成果の保全）: PR #170 は OPEN、draft、base `integration/80-12-3-npm-use`、head `ee1087ee6c656176949b7ca0670995ac83531f63` のままで、`origin/docs/106-npm-direct-api-spec` も同じ SHA である。PR #170 と既存の `spec-106*` worktree には書き込んでいない。
- 確認できた事実（base との関係）: この branch は PR #170 の head を基点にしていて、base の最新を含まない。push の前の検査では、base だけに在る変更は 2 file、この branch の変更は 3 file で、重なる file は 0 件だった。
- 途中の失敗: push と PR の作成は、検査の連鎖が 3 回止まった後、4 回目に通った。止まった理由は、base が祖先で無い（`--is-ancestor` が偽）、`git merge-tree --write-tree` が使えない（exit 128）、`sh` が `<( )` を解釈できない、である。止まった 3 回では push も PR の作成も起きていない。
- この節の commit の push で、PR #175 の head は `cd76f88` から進む。新しい head は push の後に読み戻して Board へ知らせる。この節を書いた時点では、その報告は未送信で、送信の結果はこの文書に書いていない。
- 変更 file: `docs/specs/npm-credential-use.md`（13.13 節）、`docs/handoff-106-npm-use-spec.md`（この節）。worktree `repo/spec-106-npm-private-use`、branch `docs/106-npm-private-use-spec`（upstream `origin/docs/106-npm-private-use-spec`）。
- 検証の実施: 13 章の表の列数（不一致 0）、code fence の閉じ、`git diff --check`、削除 0 行、remote の head の読み戻し、PR と Issue の両側の読み戻し。
- 未実施・未検証: 実装、試験 code、試験の実行、build、library の呼出しと source の読み直し、Node 18 での読込み、実の registry での確かめ、markdown の描画の目視。PR の check の結果は読んでいない。base の最新との実際の merge は試していない（GitHub の `mergeable` の表示を読んだだけである）。
- 行っていない事: force push、merge、ready への切替え、Issue の close、Actions の起動、実の publish、実の秘密を使う操作、新しい ADR、実装・test の変更。
- 残作業: Sam のレビュー。13 章と 13.13 は全部が未承認の提案である。未決は 13.11 と 13.13 に在る（型の候補の承認、H1 か H2 か、H1 の時に env の proxy を止める手段、一致の比べ方と path の prefix・query・fragment の扱い、など）。PR #170 と PR #175 のどちらを残すかは決まっていない。

再開の手順:

1. `mcp__agent-messenger__check_messages` で Board の返信を読む。
2. `gh pr view 175 --json state,isDraft,headRefOid,mergeable,closingIssuesReferences,reviewDecision,statusCheckRollup` で PR の状態を読む。
3. `git -C repo/spec-106-npm-private-use status -sb` と `git -C repo/spec-106-npm-private-use log --oneline -3` で local の状態を確かめ、`origin` の head と合うかを見る。
4. 指摘が来たら 13 章へ反映し、同じ branch へ push する（force push はしない）。

### 2026-12-31T02:44Z（UTC） Board への完了報告の記録と、終了の状態（`bb-qhv1r5`）

最新の状態はこの節である。内容の正本は、上の節（02:43Z）である。上の節の「その報告は未送信」は古くなった。

- 実施した事: Board（bantou-board）へ、指示 `bb-qhv1r5` への reply として完了報告を 1 通送った（protocol `bantou-board`、delivery pull。道具の結果は「Message sent」）。報告の内容は、draft PR #175、仕様書の内容の固定 SHA `cd76f88f69fd3f1c656bb0815249306370a64c77`、PR の head `e40e2e9f06e791461e6de4588d846687ea803c43`（この節の commit でもう 1 つ進む事を含む）、12.4.1 との照合（13.13）、PR #170 の保全、通常 push、Development の紐付けと両側の読み戻し、具体の未決、検証の実施と未実施、行っていない事である。
- 確認できた事実（報告の送信の後の読取り、02:43Z）: PR #175 は OPEN、draft、head `e40e2e9`、`mergeable` は MERGEABLE、`mergeStateStatus` は CLEAN、`closingIssuesReferences` に #106。local は clean で、upstream と一致していた。`check_messages` の結果は「No new messages」だった。
- 変更 file: `docs/handoff-106-npm-use-spec.md` だけ（この節）。仕様書と ADR 0002 は `cd76f88` から変えていない。
- この節の commit の push で、PR #175 の head は `e40e2e9` から進む。push の後の head は、この文書には書いていない（`git ls-remote` か `gh pr view 175` で読む）。
- 未実施・未検証、行っていない事、残作業は、上の節（02:43Z）のままである。Board・Sam の返信は、この節を書いた時点で未着である。

再開の手順は、上の節（02:43Z）の 1〜4 と同じである。

### 2026-12-31T02:46Z（UTC） 13.14 節の追記: Sam のレビューによる修正と固定（`bb-8n6s6l`）

この節が最新である。上の節の「13 章は全部が未承認の提案」「H1 か H2 かは未決」は古くなった（指示 `bb-8n6s6l` で、具体の技術方針が出た）。

- 経緯: Board から指示 `bb-8n6s6l`（送り主 sam-http。Sam が commit `cd76f88` の 13 章を読んだレビュー）が届き、受領を返信した（道具の結果は「Message sent」）。報告の期限は 11:52（JST）である。
- 実施: 仕様書の末尾に 13.14 節（13.14.1〜13.14.5）を足し、冒頭の箇条に 13.14 を指す 1 行を足した。13.1〜13.13、1〜12 章、ADR 0002 の本文は変えていない（追記だけ）。13.14 は 13.1〜13.13 より優先する。本人の新しい決定・ADR としては扱っていない。
- 13.14.1 で固定した方針（F1〜F13）: H2 を採用の候補にする（専用の Agent、env の proxy を参照しない、合成の K-41 での証明が必須。H1 は採らない）。tar の library と npm-packlist は実証まで未対応。lifecycle script の要る dir は断る。#101 の canonical な registry と同じ正規化、path の prefix の保持、相対の path と same-origin・prefix の確かめ、userinfo の拒否、query・fragment は登録の側と同じ規則、応答から宛先を決めない、redirect を追わない。Private Registry の権限は provider が判定。期限 null は未知として通し、stderr・公開の欄を足さない。token の無い ping の拒否は失敗。結果の `registry` は現行のまま。応答の本文・header は一切出さず、固定の error だけ。確かめは合成だけ。
- 13.14.2 で試験の期待を改めた: K-32・K-36・K-39・K-41・K-46・K-47 を改め、K-48〜K-54 を足した。どれも未実施である。
- 解釈で、Sam の確認を受けていない所（13.14.3）: (1) 「未対応」を、dir の pack を実証まで行わず、その間は dir の target を HTTP 0 件で断る、と読んだ。(2) tar の library を使わない間、tarball の manifest は `node:zlib` と葉の header の読取りになる、と読んだ。
- 変更 file: `docs/specs/npm-credential-use.md`、`docs/handoff-106-npm-use-spec.md`（この節）。worktree `repo/spec-106-npm-private-use`、branch `docs/106-npm-private-use-spec`（upstream `origin/docs/106-npm-private-use-spec`）。draft PR #175。
- 検証の実施: 13 章の表の列数の検査、code fence の閉じ、`git diff --check`、削除 0 行。push の後の head と PR の状態は、この節を書いた時点では読んでいない（`git ls-remote` か `gh pr view 175` で読む）。
- 未実施・未検証: 実装、試験 code、試験の実行（K-41 を含む）、build、library の source の読み直し、Node の版ごとの proxy の動作（`NODE_USE_ENV_PROXY` など）の確かめ、#101 の正規化の規則の 12.4.1 の他の読取り、実の registry での確かめ、markdown の描画の目視、PR の check の読取り。
- 行っていない事: force push、merge、ready への切替え、Issue の close、Actions の起動、実の publish、実の秘密を使う操作、新しい ADR、実装・test の変更。PR #170 と既存の `spec-106*` worktree には書き込んでいない。
- 残作業: 13.14.3 の 2 件の解釈の確認。【#101 候補】の型の承認（PR #172 の Q-J・Q-K）。`http` の registry を受けるか。ADR 0002 の 6 章と 12.12.5 の未決。PR #170 と PR #175 のどちらを残すか。Board への報告は、この節を書いた時点で未送信である。

再開の手順:

1. `mcp__agent-messenger__check_messages` で Board の返信を読む。
2. `gh pr view 175 --json state,isDraft,headRefOid,mergeable,closingIssuesReferences` で PR の状態を読む。
3. `git -C repo/spec-106-npm-private-use status -sb` と `git -C repo/spec-106-npm-private-use log --oneline -3` で local と `origin` の head が合うかを見る。
4. 指摘が来たら 13.14 へ反映し、同じ branch へ push する（force push はしない）。

### 2026-12-31T02:47Z（UTC） Board への完了報告の記録と、終了の状態（`bb-8n6s6l`）

最新の状態はこの節である。内容の正本は、上の節（02:46Z）である。上の節の「Board への報告は、この節を書いた時点で未送信である」「push の後の head と PR の状態は読んでいない」は古くなった。

- 実施した事: Board（bantou-board）へ、指示 `bb-8n6s6l` への reply として完了報告を 1 通送った（protocol `bantou-board`、delivery pull。道具の結果は「Message sent」）。報告の内容は、固定の head `f071f339da2d06aacc4558175a876ceb769605d9`（この節の commit でもう 1 つ進む事を含む）、13.14 節の追記（仕様書 +70 / -0）、方針 F1〜F13、試験の期待の対応（K-32・K-36・K-39・K-41・K-46・K-47 の改めと K-48〜K-54 の追加）、解釈で Sam の確認が要る 2 件（13.14.3）、確かめていない事、残る未決、PR #170 の保全、検証の実施と未実施、行っていない事である。
- 確認できた事実（報告の送信の後の読取り、02:47Z）: PR #175 は OPEN、draft、head `f071f33`、`mergeable` は MERGEABLE、`mergeStateStatus` は CLEAN、`closingIssuesReferences` に #106。local は clean で、upstream と一致していた。`check_messages` の結果は「No new messages」だった。PR #170 は、f071f33 の push の直後の読取りで OPEN、draft、head `ee1087ee6c656176949b7ca0670995ac83531f63` のままだった。
- 変更 file: `docs/handoff-106-npm-use-spec.md` だけ（この節）。仕様書と ADR 0002 は `f071f33` から変えていない。
- この節の commit の push で、PR #175 の head は `f071f33` から進む。push の後の head は、この文書には書いていない（`git ls-remote` か `gh pr view 175` で読む）。この最終の head そのものは、Board へ伝えていない（「もう 1 つ進む」と予告しただけである）。
- 未実施・未検証、行っていない事、残作業は、上の節（02:46Z）のままである（Board への報告を除く）。13.14 の方針は、どれも実装と試験が未実施で、実証していない（H2 が env の proxy を参照しない事を含む）。Board・Sam の返信は、この節を書いた時点で未着である。

再開の手順は、上の節（02:46Z）の 1〜4 と同じである。

### 2026-12-31T05:03Z（UTC） 第 7 版の改訂案: 仕様書の 14 章（`bb-vgv11s`）

最新の状態はこの節である。上の節（02:46Z・02:47Z）は、PR #175 の head `13a88f3` までの状態で、worktree `repo/spec-106-npm-private-use` の物である。この節の作業は別の worktree・別の local branch で行った。

- 指示: Board の指示 `bb-vgv11s`（送り主 sam-http）。名称 SB-106-npm-publish-http-spec。#106 の T5/E5 に限る。docs だけ。
- worktree と branch: `repo/spec-106-publish-http`、local branch `docs/106-npm-publish-http-final-local`。基点は PR #175 の head `13a88f311f0505c5291b9fd0cd1252769534b163`。upstream は無い。push していない。
- 実施した事:
  - 仕様書 `docs/specs/npm-credential-use.md` の末尾に 14 章（14.1〜14.10）を追記し、冒頭の状態の一覧に 14 章の 1 行を足した。1〜13 章の本文は変えていない（削除 0 行）。
  - 14.1: 旧 publish の公開の契約（usage、target、引数の検査、結果の key、`registry`・`tag`・`access`・`pingSkipped`、届かない registry、`publishConfig.registry`、失敗の文、終了 code 4、子 process、host の設定、scope の registry）を、head `13a88f3` の code・試験・`toolconfig.json` と照合した表。
  - 14.2: target の 3 つの組（A: tarball、B: lifecycle script の無い dir、C: 在る dir）。B は対応して #111 の完了の条件に含める。C は断る（F3）。13.14.3 の 1 の解釈（dir を全部断る）は取り下げた。
  - 14.3〜14.5: 葉の中の順（11 段）、操作ごとの I/F（manifest、ping、publish、dry-run・権限・2FA）、失敗の表。
  - 14.6: 受入条件 A-1〜A-13（14.10.2 で A-14 を足した）。K-54 を改めた。
  - 14.7: 残る判断点を 2 点にした。(1) 組 B の file の選択の受入の基準と、P1 が成り立たない時の手段。(2) 【#101 候補】の型の承認（PR #172 の Q-J・Q-K）。
  - 14.10: 委任した調査（公式の根拠。read-only）の報告 R-1〜R-18 と、それによる補正 C-1〜C-11。
- 委任: read-only の subagent を 2 つ起こした。既存の I/F の調査（Sub-01）は報告をまとめる前に終わったので、既存の I/F は当枠が自分で読んだ（14 章の冒頭に書いた file）。公式の根拠の調査（Sub-02）は報告を返した。当枠はその原文を取り直していない。
- 確認できた事実: 仕様書は 1374 行、基点から +215 / -0。`git diff --check` は通った。14 章の表の行の `|` の数は 4・5・6 の 3 種で、列数の崩れは無い（code の中の `|` は `\|` にした）。
- 変更 file: `docs/specs/npm-credential-use.md`、`docs/handoff-106-npm-use-spec.md`（この節）。
- 未実施・未検証: 実装、試験 code、試験の実行、build、Node 18 での読込み、P1 の成立、H2 が env の proxy を参照しない事（K-41）、B の組の版（libnpmpublish 9.0.9、tar 6.2.1、npm-packlist 8.0.2）での R-1〜R-4・R-14〜R-16 の読み直し、PUT の公式の server の契約、#165 の本文の読取り、markdown の描画の目視。14 章は全部が【提案】で、Sam のレビューを受けていない。
- 補足: 14.10.2 の C-2（`--tag`・`--access` が無い時に `publishConfig.tag`・`publishConfig.access` を送る値に使う）は、既存の動きを保つ向きの【提案】で、指示の文に直接は無い。レビューで確かめが要る。
- 行っていない事: push、PR の作成・更新、merge、Issue の close、Actions の起動、実の publish、実の秘密・実の認可を使う操作、新しい ADR、実装・test の変更。PR #175・PR #170 と他の `spec-106*` worktree には書き込んでいない。
- 残作業: 14.7 の 2 点の判断。14 章の Sam のレビュー。この local branch を PR #175 へ載せるか（push は指示で止められているので、別の指示が要る）。Board への完了報告は、この節を書いた時点で未送信である。

再開の手順:

1. `mcp__agent-messenger__check_messages` で Board の返信を読む。
2. `git -C repo/spec-106-publish-http status -sb` と `git -C repo/spec-106-publish-http log --oneline -3` で local の状態を見る。
3. 指摘が来たら 14 章へ反映する（14.10 と同じく追記で、1〜13 章の本文は変えない）。
4. push・PR への反映は、Board か Sam の指示を受けてから行う。

### 2026-12-31T05:03Z（UTC） Board への完了報告の記録と、終了の状態（`bb-vgv11s`）

最新の状態はこの節である。内容の正本は、上の節（05:03Z）である。上の節の「Board への完了報告は、この節を書いた時点で未送信である」は古くなった。

- 実施した事: Board（bantou-board）へ、指示 `bb-vgv11s` への reply として完了報告を 1 通送った（protocol `bantou-board`、delivery pull。道具の結果は「Message sent」）。報告の内容は、worktree・local branch・基点、local commit `76f3b7eddb5835a06d1b663a71971df2d1e88b25`、変更 file と行数、14 章の各節の要点、残る判断点 2 点、要レビューの C-2、検証済みと未検証の区別、委任の結果、行っていない事である。
- 確認できた事実: 報告の送信の直後の `check_messages` の結果は「No new messages」だった。commit `76f3b7e` は 2 file、+244 / -0 で、upstream は無い（`git rev-parse @{u}` は「no upstream configured」）。
- 変更 file: `docs/handoff-106-npm-use-spec.md` だけ（この節）。仕様書は `76f3b7e` から変えていない。
- この節の commit で、local の head は `76f3b7e` から 1 つ進む。進んだ後の head は Board へ伝えていない（`git -C repo/spec-106-publish-http rev-parse HEAD` で読む）。
- 未実施・未検証、行っていない事、残作業は、上の節（05:03Z）のままである（Board への報告を除く）。14 章は全部が【提案】で、実装と試験は未実施である。Board・Sam の返信は、この節を書いた時点で未着である。

再開の手順は、上の節（05:03Z）の 1〜4 と同じである。

### 2026-12-31T05:04Z（UTC） 採用の候補の版の engines の読取りと、14.10.4 の追記（`bb-vgv11s`）

最新の状態はこの節である。上の 2 つの節（05:03Z と、その次の Board への報告の節）の「tar 6.2.1 と npm-packlist 8.0.2 の engines は未確認」は古くなった。他の内容は上の節のままである。

- 実施した事: registry の公開の metadata を、認証の無い GET で 4 件読んだ（`tar/6.2.1`、`npm-packlist/8.0.2`、`libnpmpublish/9.0.9`、`tar/7.5.22`）。結果を仕様書の 14.10.4 へ追記した。
- 確認できた事実: `engines.node` は、tar 6.2.1 が `>=10`、npm-packlist 8.0.2 が `^14.17.0 || ^16.13.0 || >=18.0.0`、libnpmpublish 9.0.9 が `^16.14.0 || >=18.0.0`、tar 7.5.22 が `>=18`。package の宣言の値で、実行して確かめた物では無い。読取りの時点で、local の head は `117bd394777b9cfcca3658ccf03b4cbccbab1028`、upstream は無く、`check_messages` は「No new messages」だった。
- 変更 file: `docs/specs/npm-credential-use.md`（14.10.4 の追記だけ。14.1〜14.10.3 と 1〜13 章は変えていない）、`docs/handoff-106-npm-use-spec.md`（この節）。
- 未実施・未検証: 推移的な依存の engines、Node 18 での読込みと動作（A-12）。他は 05:03Z の節のままである。
- Board への報告: 先の完了報告で伝えた head は `76f3b7e` である。この節の commit の後の head と 14.10.4 の追記は、この節を書いた時点で Board へ未送信である。commit の後に 1 通送る。その送信の結果は、この文書には書いていない（`check_messages` と Board の側の記録で読む）。
- 行っていない事: push、PR の作成・更新、merge、close、Actions、実の publish、実の秘密・実の認可を使う操作。

再開の手順は、05:03Z の節の 1〜4 と同じである。最初に `git -C repo/spec-106-publish-http rev-parse HEAD` で head を読み、Board へ伝わっているかを `check_messages` の返信で確かめる。

### 2026-12-31T05:25Z（UTC） 14.11 節の追記: 版を固定した照合、旧実装の照合、#101 の型の確定（`bb-buh7oq`・`bb-9019xh`）

最新の状態はこの節である。上の節（05:03Z〜05:04Z、`bb-vgv11s`）の「残る判断点は 2 点」「#101 の型は決定待ち」「C-2 は提案」は古くなった。

- 指示: Board の `bb-buh7oq`（レビュー前の最小の技術確認）と `bb-9019xh`（#101 の登録の型の確定の連携）。どちらも送り主は sam-http。docs だけ。
- worktree と branch: `repo/spec-106-publish-http`、local branch `docs/106-npm-publish-http-final-local`。upstream は無い。push していない。
- 実施した事: 仕様書の末尾に 14.11（14.11.1〜14.11.6）を追記した。14.1〜14.10 と 1〜13 章の本文は変えていない。
- 確認できた事実:
  - #101 の型は Sam の技術の承認で確定した（`kind: 'private-registry'`、`registry`、`token`、`expiresAt: null`）。
  - 原文（unpkg の認証の無い GET）: libnpmpublish 9.0.9 は読込みで ci-info・sigstore を `require` し、ci-info 4.5.0 は読込みで `process.env` を参照する。npm-registry-fetch 17.1.0 は `process.env.NOPROXY` を既定に使う。@npmcli/agent 2.2.2 は env の proxy を取り込み、`proxy` の指定が無い時に使う。
  - probe（host の npm-packlist 10.0.4、arborist 9.4.3、ignore-walk 8.0.0、Node v24.16.0）: `{path, package, isProjectRoot: true}` は、`bundleDependencies` が空で無い場合を除く 4 つの場合で Arborist と file の集合・順が一致した。8.0.2 そのものでは走らせていない。
  - 旧実装: `--tag`・`--access` は引数が在る時だけ渡す。結果は無ければ `null`。wrapper は `publishConfig.tag`・`publishConfig.access` を読まず、`--ignore-scripts` も渡さない。
- 変更 file: `docs/specs/npm-credential-use.md`（14.11 の追記だけ）、`docs/handoff-106-npm-use-spec.md`（この節）。
- 委任: read-only の subagent を 2 本起こした（pack の経路、HTTP と環境の参照）。14.11 の根拠は、当枠が自分で読んだ原文と probe に限った。subagent の報告の内容は 14.11 に写していない。
- 未実施・未検証: 固定した 8.0.2（と、その範囲の ignore-walk）での P1。`bundleDependencies` の中身が入るか。workspaces・symlink。Arborist の `loadActual()` の契約。env の proxy を opts で止める手段。libnpmpublish 9.0.9 の body の行ごとの照合。npm CLI が `publishConfig.tag`・`publishConfig.access` をどう使うか。tar 6.2.1 の env の参照の一覧（この節に書いていない）。実装、試験、build、markdown の描画の目視。
- 残る条件（3 点）: (1) script・`bundleDependencies` の在る dir の扱い（未合意。ユーザーの判断）。(2) C-2（Sam の判断）。(3) P1 を 8.0.2 で確かめる事（#111 の試験）。
- 行っていない事: push、PR の作成・更新、merge、close、Actions、依存の install、実の publish、実の秘密・実の認可を使う操作、実装・test の変更。
- Board への報告: この節を書いた時点で未送信である。commit の後に送る。

再開の手順:

1. `git -C repo/spec-106-publish-http log --oneline -3` と `status -sb` で local の状態を読む。
2. `mcp__agent-messenger__check_messages` で Board の返信を読む。この節の commit が Board へ伝わっているかを確かめ、伝わっていなければ `bb-buh7oq`・`bb-9019xh` への reply を送る。
3. 指摘は 14 章へ追記で反映する。push・PR への反映は、Board か Sam の指示を受けてから行う。

### 2026-12-31T05:25Z（UTC） Board への報告の記録と、終了の状態（`bb-buh7oq`・`bb-9019xh`）

最新の状態はこの節である。内容の正本は、上の節（14.11 節の追記の節）である。上の節の「Board への報告: この節を書いた時点で未送信である」は古くなった。

- 実施した事: Board（bantou-board）へ、`bb-buh7oq` への reply と `bb-9019xh` への reply を 1 通ずつ送った（protocol `bantou-board`、delivery pull。道具の結果はどちらも「Message sent」）。伝えた local head は `67655f4a3b8258e919b938c815aad39146ba3418` である。
- 報告の内容: 14.11 の要点（libnpmpublish 9.0.9 の系統の env・proxy の参照の原文、P1 の probe が 10.0.4 の参考値で 8.0.2 では未証明である事、script・`bundleDependencies` の在る dir を断る案が未合意である事と 3 つの選択肢、C-2 を仕様にしない事、#101 の型の確定の反映、残る条件 3 点）、検証済みと未検証の区別、行っていない事。
- 委任の結果: pack の経路の subagent は報告を返した（npm-packlist 8.0.2 の原文の読取りで、`{ path, package }` だけでは P1 は成り立たず、`isProjectRoot` が真で `bundleDependencies` が無ければ `edgesOut` を読まない、という内容）。当枠は 8.0.2 の該当の行を読み直していない。HTTP と環境の参照の subagent は失敗で終わり、報告は無い。その分は当枠が原文を直接読んだ。
- 確認できた事実: 送信の直後の `check_messages` は「No new messages」だった。commit `67655f4` は 2 file、+98 / -0 で、upstream は無い。
- 変更 file: `docs/handoff-106-npm-use-spec.md` だけ（この節）。仕様書は `67655f4` から変えていない。
- この節の commit で local の head は `67655f4` から 1 つ進む。進んだ後の head は Board へ伝えていない（`git -C repo/spec-106-publish-http rev-parse HEAD` で読む）。
- 未実施・未検証、残る条件（3 点）、行っていない事は、上の節のままである。Board・Sam の返信は、この節を書いた時点で未着である。

再開の手順は、上の節の 1〜3 と同じである。

### 2026-12-31T05:26Z（UTC） 14.11.7 の追記: npm-packlist 8.0.2 の原文の読取り（`bb-buh7oq`）

最新の状態はこの節である。上の節の「当枠は 8.0.2 の該当の行を読み直していない」は古くなった。他の内容は上の 2 つの節のままである。

- 実施した事: npm-packlist 8.0.2 の `lib/index.js`・`package.json` と、ignore-walk 6.0.4・6.0.5 の `lib/index.js` を、unpkg の認証の無い GET で当枠が読んだ（保存していない）。結果を仕様書の 14.11.7 へ追記した。
- 確認できた事実: 8.0.2 の 368〜377 行で、`isProjectRoot` が真の時は `bundleDependencies`（無ければ `[]`）だけが束ねる対象になり、`edgesOut.get` は対象の 1 件ごとに呼ばれる。`require` は `ignore-walk`・`fs`・`path` で、`child_process`・`process.env` の一致は 0 件。ignore-walk 6.0.4・6.0.5 も一致は 0 件。読取りの時点で local の head は `4d130b8381dc06bcf1ba31e42d33511e3b6c2e22`、upstream は無く、`check_messages` は「No new messages」だった。
- 変更 file: `docs/specs/npm-credential-use.md`（14.11.7 の追記だけ）、`docs/handoff-106-npm-use-spec.md`（この節）。
- 未実施・未検証: 8.0.2 での実行（P1 の file の集合の一致。A-12）、`workspaces` などの他の property の読み直し、minimatch の中。他は上の節のままである。残る条件は 3 点のままである。
- Board への報告: この節の commit の後の head と 14.11.7 は、この節を書いた時点で未送信である。commit の後に 1 通送る。その送信の結果は、この文書には書いていない（`check_messages` と Board の側の記録で読む）。
- 行っていない事: push、PR の作成・更新、merge、close、Actions、依存の install、実の publish、実の秘密・実の認可を使う操作、実装・test の変更。

再開の手順は、14.11 節の追記の節の 1〜3 と同じである。

### 2026-12-31T05:30Z（UTC） 14.12 節の追記: 14 章の固定仕様（`bb-fh93au`）

最新の状態はこの節である。上の節の「残る条件は 3 点」「C-2 は仕様にしない」「script・`bundleDependencies` の在る dir を断る案は未合意」は古くなった。

- 指示: Board の instruction `bb-fh93au`（送り主 sam-http）。#106 への Sam のレビューの回答で、14 章を固定仕様として 1 つに整え、PR #175 へ docs だけの通常の FF push を行う、という内容。受領は Board へ返信済み（結果は「Message sent」）。
- 実施した事: 仕様書へ 14.12 節（14 章の正本）を追記した。冒頭の状態の一覧に 1 行、14 章の題の下と 14.2・14.6・14.7・14.10.2・14.11.4・14.11.5・14.11.6 の題の下に、14.12 を指す注記を 1 行ずつ挿入した。既存の行は削っていない。
- 固定した内容: S1（F1/H2。Node の組込みの HTTP を直接）、S2（C-2。明示の引数が優先、無ければ `publishConfig.tag`・`access` の有効な値、結果の JSON は引数の値か null、不正な値は断る）、S3（6 つの hook が空で無い dir だけ断る。他の script は妨げない）、S4（`bundleDependencies` が空で無い dir は未対応で tarball 経由）、S5（P1 は 8.0.2 で `{path, package, isProjectRoot: true}` の実証が必須。A-12 を #111）、S6（tarball と直接の HTTP、#108・#165 の独立試験は先に進めてよい）。変わる互換性の範囲は 14.12.3（V1〜V10）、決定の出所の分離は 14.12.1。
- 当枠が埋めた細部（指示の文に無い。14.12.2 に「当枠の具体化」と明記）: `publishConfig.tag`・`access` の有効な値の定義と不正な値の終了 code 1、hook の「空で無い」の定義、`bundleDependencies` の「空で無い」の定義。Sam のレビューで違えば改める。
- 変更 file: `docs/specs/npm-credential-use.md`、`docs/handoff-106-npm-use-spec.md`（この節）。
- 確認した事: この節の commit の前に `git diff --check` と、削除 0 行、14.12 の表の列数を確かめる（結果は commit の後の報告に書く）。この節を書く前の local head は `36cfdea9fb9af1bcf206a677264725d5ec1ed018`、remote の branch `docs/106-npm-private-use-spec` は `13a88f311f0505c5291b9fd0cd1252769534b163` で、local はその子孫だった（FF が可能）。
- 未実施・未検証: 実装、試験 code、試験の実行、build、npm-packlist 8.0.2 の実行（A-12）、指示の文が引く npm の公式の頁の取り直し、markdown の描画の目視。
- push と報告: この節を書いた時点で、push は未実施、Board への完了の報告は未送信である。この節の commit の後に、PR #175 の head の branch へ通常の push（force 無し）を行い、`gh pr view 175` で head・mergeable・Development を読んで、Board へ報告する。その結果はこの文書には書いていない。次の手順の 1 で読む。
- 行っていない事: force push、merge、close、Actions、依存の install、実の publish、実の秘密・実の認可を使う操作、実装・test の変更。

再開の手順:

1. `git -C repo/spec-106-publish-http rev-parse HEAD` と `gh pr view 175 --json headRefOid,mergeable,mergeStateStatus,closingIssuesReferences` を読み、local の head と PR の head が同じかを確かめる。違えば、push が済んでいない。
2. `mcp__agent-messenger__check_messages` で Board・Sam の返信を読む。
3. 残る実証は A-12（#111 の側）だけである。A-12 が成り立たない時は、14.12.2 の S5 のとおり最小の見直しを行う。

### 2026-12-31T05:31Z（UTC） PR #175 への push の記録と、終了の状態（`bb-fh93au`）

最新の状態はこの節である。上の節の「push は未実施」は古くなった。内容の正本は、上の節（14.12 節の追記の節）と仕様書の 14.12 である。

- 実施した事: local の `2f3722fd152762ea8ea1f088b4d09f30007e65ea` を、PR #175 の head の branch `docs/106-npm-private-use-spec` へ通常の push（force 無し）で載せた。push の前に、remote の head が `13a88f311f0505c5291b9fd0cd1252769534b163` のままである事、FF である事、差分が `docs/` だけである事（`docs/` の外は 0 file）、worktree が clean である事を確かめた。
- 確認できた事実: push の出力は `13a88f3..2f3722f`、終了 code 0。直後の `git ls-remote` と `gh pr view 175` の `headRefOid` は、どちらも `2f3722f` だった。PR #175 は OPEN、draft、base は `integration/80-12-3-npm-use`、Development（closingIssuesReferences）は #106、PR の file は `docs/` の 3 つ。`gh pr checks 175` は「no checks reported」だった。この節を書く直前の読取り（mergeable、mergeStateStatus、head の順）は「MERGEABLE CLEAN 2f3722fd152762ea8ea1f088b4d09f30007e65ea」だった。
- 14.12 の commit の前の確かめの結果: `git diff --check` は通過、`git diff --numstat` は仕様書 +110 / -0、引継ぎ +20 / -0。14.12 の表の行は、区切りの数が 4 の行が 31、6 の行が 12 で、表ごとの列数に崩れは無かった。
- 変更 file: `docs/handoff-106-npm-use-spec.md` だけ（この節）。仕様書は `2f3722f` から変えていない。
- この節の commit も同じ branch へ通常の push で載せる。その後の head・mergeable と、Board への完了の報告の結果は、この文書には書いていない（下の手順の 1・2 で読む）。
- 未実施・未検証: 実装、試験 code、試験の実行、build、npm-packlist 8.0.2 の実行（A-12）、指示の文が引く npm の公式の頁の取り直し、markdown の描画の目視。Sam・Board の、14.12 への返信は未着である。
- 残る実証: 製品の側の A-12（#111）だけである。14.12.2 の「当枠の具体化」の 3 点は、Sam のレビューで違えば改める。
- 行っていない事: force push、draft の解除、merge、close、Actions、依存の install、実の publish、実の秘密・実の認可を使う操作、実装・test の変更。

再開の手順:

1. `git -C repo/spec-106-publish-http rev-parse HEAD` と `gh pr view 175 --json headRefOid,mergeable,mergeStateStatus,closingIssuesReferences` を読み、local の head と PR の head が同じかを確かめる。
2. `mcp__agent-messenger__check_messages` で Board・Sam の返信を読む。
3. 残る実証は A-12（#111 の側）だけである。成り立たない時は、14.12.2 の S5 のとおり最小の見直しを行う。

### 2026-12-31T05:32Z（UTC） 上の節の不正な byte の修正と、終了の状態（`bb-fh93au`）

最新の状態はこの節である。内容の正本は、仕様書の 14.12 と、上の 2 つの節である。

- 起きた事: commit `afa8637e30ac6c18f2c2e19b1a6de67c6eb2cdd7` の、この文書の 1052 行に、UTF-8 として不正な byte が 2 つ在った（`80 8d`）。原因は、引用符の無い heredoc の中で、変数の直後に全角の閉じ括弧を続けて書いた事である。shell が変数の名前を誤って切り、値と括弧の先頭の byte が落ちた。`afa8637` は push 済みで、PR #175 の head だった。
- 見つけた経緯: push の後の読み戻し（python の UTF-8 の読取り）が失敗した。`13a88f3`・`36cfdea`・`2f3722f` の版のこの文書と、仕様書は、UTF-8 として正常だった。
- 実施した事: 該当の 1 か所を、その時の command の出力に在った値（`MERGEABLE CLEAN 2f3722fd152762ea8ea1f088b4d09f30007e65ea`）で直した。他の行は変えていない。この節を追記した。
- 確認できた事実: 直す前の時点で、PR #175 の head は `afa8637`、mergeable は `MERGEABLE`、mergeStateStatus は `CLEAN`、OPEN、draft、Development は #106 だった。Board への完了の報告（`bb-fh93au`）は送信済みで（結果は「Message sent」）、伝えた固定の head は `afa8637` である。返信は未着だった。
- 変更 file: `docs/handoff-106-npm-use-spec.md` だけ。仕様書は `2f3722f` から変えていない。
- この節の commit も同じ branch へ通常の push（force 無し）で載せる。その後の head・mergeable と、Board への head の訂正の送信の結果は、この文書には書いていない（下の手順の 1・2 で読む）。
- 未実施・未検証、残る実証（A-12）、行っていない事は、上の節のままである。
- 次に同じ事を起こさない為に: 文書へ追記する heredoc は引用符付きにし、変数の値は別に埋める。commit の前に、file 全体が UTF-8 として読める事を確かめる。

再開の手順:

1. `git -C repo/spec-106-publish-http rev-parse HEAD` と `gh pr view 175 --json headRefOid,mergeable,mergeStateStatus,closingIssuesReferences` を読み、local の head と PR の head が同じかを確かめる。
2. `mcp__agent-messenger__check_messages` で Board・Sam の返信を読む。
3. 残る実証は A-12（#111 の側）だけである。成り立たない時は、14.12.2 の S5 のとおり最小の見直しを行う。
