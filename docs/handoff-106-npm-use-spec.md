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
