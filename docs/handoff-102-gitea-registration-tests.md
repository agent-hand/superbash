# #102 Gitea 個別コマンドの資格情報登録フローの独立試験 引継ぎ

- worktree: `repo/test-102`、branch: `test/102-gitea-registration`、基点: `origin/develop` `0ab2d5d`
- 入力（固定）: 仕様 `docs/specs/gitea-credential-registration.md` 第 3 版（#99。blob `91b19f06`。`0ab2d5d` と承認済み `5858ee04` で同じ blob である事を `git rev-parse` で確かめた）、共通 I/F `docs/specs/credential-interface.md` 第 12 版（#89）、`docs/specs/oauth-authorization-flow.md` 第 8 版（#88）
- 指示: Board `bb-c8w874`（送り主 sam-http）。製品の code は変えない。Actions は使わない。実秘密・実認可・本番・公開は無い。PR は `Closes #102`。
- 範囲: Gitea の登録の個別コマンド（`gitea credential register`）の `begin`・`resume` の入出力。仕様 9 章 G-01〜G-59。
- 範囲外: 共通側の #82（登録の状態機械）・#95（transport）・#97（CredentialManager）・#98（UI）、通常のコマンドの利用（#107・#110、仕様の付録 A）、製品の実装（#45。別の作者）。

## 2026-12-31 T1: 仕様と試験の対応（作業中の状態）

状態（古い。書いた時点）: 対応表は書いた。試験 code は子 3 件（独立 fixture・正常系・否定系）が作業中で、親の統合と実行は未実施。
状態（最新）: 下の「2026-12-31 T2」を見る。3 file は書かれ、親が点検して実行した。

### 試験の方式

- 黒箱。`packages/commands/tools/gitea/dist/cli.mjs credential register --stdin-json` を step ごとに別 process で起こし、stdin に `RegistrationRequest` の 1 行の JSON、stdout に `RegistrationStep` の 1 行の JSON（#89 5.4）。製品の内部 module は読み込まない。
- 合成の認可先は 127.0.0.1 の HTTP server（`/api/v1/version`・`/login/oauth/access_token`・`/api/v1/user`）。値は全て合成。
- 製品（#45）は未実装なので、現時点の期待は不合格（Red）である。
- 仕様が決めていない点は helper の `JUNCTION` 1 か所に仮置きする。
  - client の設定の置き場（仕様 5.5・Q1 で未確定）: 環境変数 `SUPERBASH_GITEA_OAUTH_CLIENTS_FILE`（JSON file の path。`[{instance, client_id, redirect_uri, client_secret?}]`）。仮であり、#45 の実装に合わせて直す所。
  - 交換の要求の body の形式（仕様 10 章で未照合）: helper は urlencoded と JSON の両方を読む。
  - `failed` の終了 code（仕様に無い）: 判定しない。

### file の割当て

| file（`packages/commands/tests/`） | 中身 |
|---|---|
| `helpers/gitea-registration.js` | 独立 fixture（合成の認可先、使い捨ての環境、process の起動、非露出の検査） |
| `gitea-registration-flow.test.js` | 正常系: G-01、G-08、G-10〜G-13、G-15〜G-17、G-25、G-26、G-28、G-29、G-34、G-37、G-38、G-40、G-41、G-43、G-44、G-46〜G-49、G-51、G-52、G-56、G-59（28 件） |
| `gitea-registration-negative.test.js` | 否定系: G-02〜G-07、G-09、G-14、G-18〜G-22、G-24、G-27、G-30〜G-33、G-35、G-36、G-39、G-42、G-45、G-50、G-53〜G-55、G-57、G-58（30 件） |
| 両方 | G-23（各 test の終りに全ての stdout・stderr を検査） |

合計 59 件（28 + 30 + G-23）。

### #102 の E1 の項目と条件の対応

| E1 の項目 | 仕様の節 | 条件 |
|---|---|---|
| URL の明示・検査 | 5.1、6.1 | G-01、G-03、G-36、G-54 |
| Token 手入力なし | 4、5.1、8 | G-02、G-44 |
| scope の明示 | 5.2、5.3、8 | G-10〜G-13、G-15、G-37、G-47、G-59 |
| 権限の候補の選択 | 5.2、5.3 | G-01、G-14、G-44、G-57 |
| OAuth App（client の設定）の不足 | 5.1、5.3、5.4、5.5 | G-04〜G-06、G-27、G-30、G-31、G-42、G-45、G-53、G-55 |
| 版の判定 | 5.1 の 6 | G-07〜G-09、G-35 |
| callback・PKCE | 5.3、5.4 | G-10、G-16、G-17、G-18、G-19、G-22、G-32、G-52 |
| code の交換・検証・scope の照合 | 5.4、6.2 | G-17、G-20、G-21、G-28、G-33、G-38、G-39、G-48〜G-51、G-56 |
| 対象（`target`） | 6.1 | G-25、G-26、G-34、G-46 |
| 非露出 | 5.3〜5.6、6.2 | G-23、G-28、G-41、G-45 |
| 共通保管への引渡し（`completed` の型、登録コマンドは保存しない） | 5.4、6.2、6.3 | G-17、G-24、G-29、G-40、G-43、G-58 |

### 個別の決め事

- G-51（Board の指示で確定）: 前提は G-17 と同じ（交換 200 と `access_token`、`GET /api/v1/user` は 200 で `login` は文字列）、認可の context は G-11（`features`=[`repo_user`]）の `interaction` の物。
- `target` の正規化のうち https・既定の port は loopback で流せない。通信の要らない段で観測する: 仕様 5.1 の 4・5 は 6（版の確認）より前なので、設定に `redirect_uri` を 1 字変えた 1 件を置き、`callback_mismatch`（同じ target）と `client_config_missing`（別の target）で見分ける。host は `git.example.invalid`。
- 共通側の条件（state の照合、期限、取消、put/get、UI）は書かない（#82・#95・#97・#98 と重ねない）。

## 2026-12-31 T2: 試験 code の統合と実行（古い状態。T2 の時点。最新は末尾の T4 の章）

### 書いた file（全て新規・未 commit。製品 code `src/`・`tools/`・`.manifest/` は変えていない）

| file | 行数 | 中身 |
|---|---|---|
| `packages/commands/tests/helpers/gitea-registration.js` | 613 | 独立 fixture（子が作成） |
| `packages/commands/tests/gitea-registration-flow.test.js` | 453 | 正常系。実行時 28 件（子が作成、親が 2 か所を修正） |
| `packages/commands/tests/gitea-registration-negative.test.js` | 376 | 否定系。実行時 41 件（「各 1 件」の条件は loop で件ごとの test。子が作成） |
| `docs/handoff-102-gitea-registration-tests.md` | - | この文書 |

### 親の点検で直した所（正常系の file）

- G-01: 候補の並びは仕様が決めていないので、並びの固定をやめて集合の比較にした。
- G-43: `ctx.snapshot()`・`H.assertNoWrites` に `await` を付けた（否定系と揃える）。

### 確かめた事（実施）

- 3 file とも `node --check` は終了コード 0。
- ID の網羅: 実行 log の test 名で、G-23 を除く 58 ID が全て在る（抜け 0）。G-23 は `H.assertTranscriptClean` を各 test の終りに呼ぶ形（呼出しの記述は flow 32 か所・negative 27 か所）。
- 期待値: 両方の試験 file の期待値（reason の語、scope の文字列、要求 0 件の条件など）と、試験が読む step の項目名を、仕様 9 章の表・5.2〜5.4・6.2、#89 5.4 の型と親が突き合わせた。
- 現行の製品での結果（`node --test`、worktree `0ab2d5d`）: flow は 28 件中 28 件が不合格、negative は 41 件中 41 件が不合格。合格 0。TypeError・時間切れは無い。
- Red の理由: 69 件とも最初の `begin` で止まる。現行の `tools/gitea/dist/cli.mjs credential register --stdin-json` は `begin` の要求に対し、終了コード 2、stdout 0 バイト、stderr `gitea: stdin の JSON に url と token 以外の key がある` を返す（旧形式 `{url, token}` の入力検査）。
- helper の単体の点検（repo の外の使い捨て script `.tmp-102/selfcheck.js`）: 合成の認可先（既定の応答、prefix、`set`、302、`versionResponse`、`user` の差替え、記録、`requestsOf`、`exchangeSecretOf` の form・Basic・無し）、`makeCtx`・`setClients`・`snapshot`・`assertNoWrites`（`setClients` は書込みに数えない、credRoot への書込みは落ちる）、`runRegister`（現行の CLI で status 2・step null・時間切れ無し）、`assertTranscriptClean`（漏れ無しで通り、12 種の漏れで落ちる）、`SYN`・`REASONS`（仕様 5.6 の 11 語と一致）・`JUNCTION` は OK。`challengeOf` は RFC 7636 付録 B の値と一致、`authUrlOf` も OK（初回の NG は点検 script の検証値の書き誤りで、helper の誤りではなかった）。
- 既存の試験（新しい 2 file を除く `tests/*.test.js`）: 75 件中、合格 71・不合格 3・skip 1。不合格は `argv`・`citty`・`publish` の 3 file で、単独で流しても `Cannot find module 'citty'`（worktree に `node_modules` が無い）。log に新しい file への参照は無い。

### 確かめていない事（未実施）

- 各 test の 2 段目以降の assert（`resume`、交換、検証、`completed` の検査）は、現行の製品では一度も動いていない。helper の部品は合成の入力で確かめたが、試験 file の後段は実装（#45）が来るまで実行の検証ができない。
- `node_modules` を入れた状態での `npm test` 全体（既存の 3 file が依存の不足で落ちるため、基点での全件合格は確かめていない）。
- `JUNCTION` の仮置き（client の設定の env 名と file の形、CLI の引数）が #45 の実装と合うか。
- commit・push・PR・Issue #102 のチェック・Board への報告・Sam の独立レビュー。

## 検証（古い状態。T1 の時点）

- 未実施: 試験 file の実行、現行の製品での合否、`npm test` の既存の試験への影響、子の成果の親による点検。
- 実施: 既存の `tests/module.test.js` が現行で 5 件合格する事（環境の確認）。

## 残作業と再開の手順（古い状態。T2 の時点。最新は末尾の T4 の章）

下の旧い手順の 1・2 は済み。3 から続ける: Issue #102 のチェック → commit → push → 試験専用の PR（`Closes #102`）→ Board へ固定 SHA と合否を報告 → この文書へ追記。

## 残作業と再開の手順（古い状態。T1 の時点）

1. 子 3 件の成果（上の 3 file）を受け取り、契約のずれ・ID の抜け・仕様に無い判定を親が点検する。
2. `cd repo/test-102/packages/commands && node --test tests/gitea-registration-*.test.js` を流し、現行の製品での合否（Red の理由が「未実装」である事）を記録する。`npm test` で既存の試験が変わらない事を確かめる。
3. Issue #102 の T1/E1 → T2/E2 → T3/E3 の順に、確かめてからチェックする。
4. commit、push、試験専用の PR（`Closes #102`、Development の紐付け）。固定 SHA と現行の合否を Board へ報告し、#45 へ渡す（T4/E4。Sam の独立レビューの承認は未）。
5. この文書に結果を追記する。

## 2026-12-31 T4: commit・push・PR・Development の紐付け（古い状態。最新は末尾の章）

対象: worktree `repo/test-102`、branch `test/102-gitea-registration`、PR #123（base `develop`）。

### 実施した事

- 試験 code と引継ぎの 4 file を 1 commit にした: `2427769597931e4f4745c580d6147e3cbe009095`（基点 `origin/develop` `0ab2d5d`、ahead 1）。これが試験 code の固定 SHA。
- push して、試験専用の PR #123 を作った（2026-12-30T16:40:40Z、本文の先頭は `Closes #102`）。
- Issue #102 のチェック: T1・T2・T3、E1・E2・E3 を付けた。T4・E4 は付けていない。
- Development の紐付け（下の順に試した）:
  1. 本文の `Closes #102` だけでは紐付かなかった（repo の既定 branch は `main`、PR の宛先は `develop`）。
  2. `gh issue develop 102 --name test/102-gitea-registration --base develop` は、既に在る branch 名では `API returned empty branch name` で失敗した。状態は変わらなかった。
  3. remote の branch を一度消し、GraphQL `createLinkedBranch` で同じ commit `2427769` の linked branch として作り直した。PR #123 は 2026-12-30T16:41:59Z に close になり、16:42:04Z に reopen した。この操作の後も PR の `closingIssuesReferences` は空だった。
  4. GraphQL `addCloseIssueReferences`（`issueId` と `pullRequestIds`）で #102 と PR #123 を紐付けた。これで成立した。
- この章の追記（引継ぎ文書だけを変える commit）を `2427769` の上に足して push した。試験 code の 3 file は `2427769` から変えていない。

### 確かめた事（読み戻し）

- PR #123: OPEN、base `develop`、変更 4 file、`closingIssuesReferences` は `[102]`。
- Issue #102: OPEN、`closedByPullRequestsReferences` に #123（OPEN）、timeline に `connected`（2026-12-30T16:44:30Z、tamamushi）、linked branch に `test/102-gitea-registration`。
- PR #123 の `statusCheckRollup` は空（check は 1 件も無い）。
- 現行の製品での合否は T2 の章のとおり（flow 28 件・negative 41 件が全て不合格、合格 0）。T4 では流し直していない。

### 確かめていない事・未実施

- `addCloseIssueReferences` の取り消しの方法（この repo では試していない）。
- 手順 3（branch の作り直し）は紐付けには要らなかった可能性がある。手順 4 だけで足りるかは確かめていない。
- Board への PR・固定 SHA・合否の報告は、この追記の push の直後に送る。送信の結果はこの文書には記録していない。
- Issue #102 の T4 のチェックは、Board への報告の後に付ける。この追記の時点では未チェック。
- E4（Sam の独立レビューの承認、固定 SHA を #45 へ渡す）は未。
- T2 の章の「確かめていない事」（試験の後段の assert、`node_modules` を入れた `npm test`、`JUNCTION` の仮置き）は変わらず未検証。

### 次に再開する手順

1. `gh pr view 123 --repo agent-hand/superbash --json state,headRefOid,closingIssuesReferences,reviews,comments` で状態とレビューを読む。
2. `gh issue view 102 --repo agent-hand/superbash --json body` で T4 のチェックを読む。未チェックで、Board への報告が済んでいれば付ける。
3. Sam のレビューの指摘が来たら、この worktree で直し、`cd packages/commands && node --test tests/gitea-registration-*.test.js` で流し直して、新しい固定 SHA を Board へ報告する。
4. #45 の実装が来たら、`tests/helpers/gitea-registration.js` の `JUNCTION` を実装に合わせ、後段の assert を初めて実行して確かめる。

## 2026-12-31 T4 の続き: Board への報告と Issue のチェック（古い状態。最新は末尾の「担当終了」の章）

- Board（bantou-board、instructionId `bb-c8w874`）へ、PR #123・試験 code の固定 SHA `2427769`・現行の合否・紐付け・未検証の点を報告した。送信は成功の応答を得た。Board と Sam からの返答は未着。
- Issue #102 の T4 にチェックを付け、読み戻しで確かめた。E4 は未チェックのまま（Sam の独立レビューの承認と、固定 SHA の #45 への引渡しが未）。
- PR #123 の head は、この追記の commit で進む。試験 code の 3 file は `2427769` から変えていない。最新の head は `gh pr view 123 --json headRefOid` で読む。
- 残作業と再開の手順は、上の T4 の章の「次に再開する手順」のとおり（手順 2 の T4 のチェックは済み）。

## 2026-12-31 担当終了: Sam の部分承認と #45 への引渡し（古い状態。最新は末尾の章）

対象: worktree `repo/test-102`、branch `test/102-gitea-registration`、PR #123（base `develop`）。

### 受けた指示

- Board の instruction `bb-qz86ym`（Sam 由来、2026-12-30T16:47:01Z）。要旨: PR #123 の試験 `2427769`（head `1cb3d73`）の差分をレビュー済みで、独立試験として部分承認。69 件の Red は未実装のためで、後段は未検証。`JUNCTION` の仮置き（client 設定の env・file・CLI）は製品の公開仕様にせず、#45（r63aera6）との内部 fixture の接点だけ合わせる。実行結果により期待を弱めない。固定 SHA と 69 件の完走を #45 へ引き渡す。Development の紐付けは維持する。追加の branch 削除・PR reopen・試験の反復は不要。担当終了を報告して停止する。

### 実施した事

- Board へ受領を返信した（送信は成功の応答を得た）。
- #45 の担当（peer `r63aera6`）へ、固定 SHA `2427769597931e4f4745c580d6147e3cbe009095`、試験 3 file、流し方、現行の結果（69 件が全て不合格、T2 の時点の実行）、`JUNCTION` の内容と「仮置きで公開仕様ではない」事、「期待を弱めない」事を message で引き渡した（送信は成功の応答を得た。相手が読んだかは未確認）。
- この指示の後、branch の削除・PR の reopen・試験の流し直しはしていない。試験 code の 3 file は `2427769` から変えていない。

### 確かめた事（読み戻し、引渡しの直後）

- PR #123: OPEN、`closingIssuesReferences` は `[102]`。Issue #102: OPEN、`closedByPullRequestsReferences` に #123（OPEN）。
- local と remote の branch は同じ commit で、作業 tree に変更は無かった。

### 未実施・未検証

- Issue #102 の E4 は未チェックのまま。Sam の承認は「部分承認」なので付けていない。付けてよいかは Board へ指示を求めた。返答は未着。
- 試験の後段の assert（#45 の実装が無いので未実行）、`node_modules` を入れた `npm test`、`JUNCTION` が #45 の実装と合うか、`addCloseIssueReferences` の取り消しの方法は、変わらず未検証。
- Board への担当終了の報告（instructionId `bb-qz86ym` への reply）は、head `fb4c2e4` の push の後に送り、送信は成功の応答を得た。その後に check_messages で読んだ時点で、Board・Sam・#45 からの返答は未着（未読 0 件）。E4 の可否の返答も未着。この 1 行の訂正の commit で PR #123 の head はもう 1 つ進む（最新の head は `gh pr view 123 --json headRefOid` で読む）。

### 次に再開する手順（この担当は停止。再開は指示が来た時だけ）

1. `gh pr view 123 --repo agent-hand/superbash --json state,headRefOid,closingIssuesReferences,reviews,comments` で状態を読む。
2. E4 のチェックの指示が来たら、Issue #102 の本文の `- [ ] E4（T4）` の 1 行だけを `[x]` にして読み戻す。
3. #45 から `JUNCTION` の接点の相談が来たら、`tests/helpers/gitea-registration.js` の `JUNCTION` だけを合わせる。試験の期待は仕様 `docs/specs/gitea-credential-registration.md` の G-01〜G-59 のままにし、実行結果に合わせて弱めない。変えたら `cd packages/commands && node --test tests/gitea-registration-*.test.js` で流し、新しい固定 SHA を Board へ報告する。

## 2026-12-31 直接 PAT（第 4 版）の flow・negative 試験の追加と旧条件の対応表（最新の状態）

対象: worktree `repo/test-102-direct-pat`、branch `test/102-gitea-direct-pat-local`（local だけ。push していない）。仕様の正本は commit `ed94055` の `docs/specs/gitea-credential-registration.md` 第 4 版 9.2（手元の写しは `scratch-102-pat/spec-ed94055.md`）。

### 受けた指示

- Board の instruction `bb-02wq2n`。要旨: 旧 OAuth 試験（`gitea-registration-flow/negative` と helper）は削除・ignore・弱化をせず無変更で保全し、新 PAT 試験は別 file で追加する。製品は変えない。受領は返信済み（送信は成功の応答を得た）。

### 実施した事

- `packages/commands/tests/gitea-direct-pat-flow.test.js`（23 件。親の下書き。flow 担当の sub agent は方針を述べただけで file を変えていない）。
- `packages/commands/tests/gitea-direct-pat-negative.test.js`（59 件。新規。negative 担当の sub agent は file を作らずに終わったので親が書いた）。
- 既存の `gitea-direct-pat-basic.test.js`（4 件）と `helpers/gitea-direct-pat.js` は commit `bceaaa0` のまま無変更。
- 旧試験 `gitea-registration-flow.test.js`・`gitea-registration-negative.test.js`・`helpers/gitea-registration.js` は無変更（`git status` に出ない。製品 `d146a54` の同名 file と `cmp` で一致）。
- 製品 `d146a54` での実測の為に、detached の worktree `.scratch/sb102-pat-on-d146`（作業ディレクトリ直下）を作り、新試験 3 file と helper を複製した（未追跡の複製だけ。製品の branch は変えていない）。片付けは `git -C repo/test-102-direct-pat worktree remove --force <絶対パス>/.scratch/sb102-pat-on-d146`。

### 確かめた事（実測、2026-12-31 12:03〜12:04 JST）

| 対象 | 製品 | tests | pass | fail |
|---|---|---|---|---|
| 新 3 file（basic 4・flow 23・negative 59） | この worktree（旧形式） | 86 | 0 | 86 |
| 新 3 file | `d146a54` | 86 | 86 | 0 |
| 旧 flow | この worktree（旧形式） | 28 | 0 | 28 |
| 旧 negative | この worktree（旧形式） | 41 | 0 | 41 |
| 旧 flow | `d146a54` | 28 | 2 | 26 |
| 旧 negative | `d146a54` | 41 | 14 | 27 |

- negative 59 件の旧形式での失敗は、全て「stdout が 1 行の JSON の object でない」（期待 kind=input が 45、期待 kind=failed が 14）。ReferenceError・TypeError・SyntaxError は 0。旧形式で偶然通る件は 0。
- 9.2 の 51 条件の ID は、新 3 file のどれかに全て出現する（未出現 0）。これは ID の文字列の出現の確認であり、各行の期待の全項目を 1 つずつ機械的に照合した物ではない。

### 旧条件の対応表（`d146a54` で fail する旧試験 53 件 = 旧 flow 26 + 旧 negative 27）

根拠は仕様 465 行（「第 4 版で外した条件」「置き換えた条件」）。

| 区分 | 旧 test の ID（件数） | 新試験 |
|---|---|---|
| 同じ ID が 9.2 に残る（観測を PAT 用に変更）: 32 件 | 旧 flow 18: G-01・G-44・G-10・G-11・G-12・G-13・G-59・G-15・G-56・G-41・G-49・G-51・G-43・G-25・G-26・G-34・G-46（各 1）、G-48（1） | 同じ ID の test。G-48 以外は flow file。G-48 は期待が逆（completed・scopes_verified=false → failed・scope_mismatch）になり negative file |
| 同上 | 旧 negative 14: G-14（3）・G-57（2）・G-39（1）・G-21・G-58（1）・G-33（1）・G-22（1）・G-50・G-58（4）・G-24（1） | 同じ ID の test。negative file（G-24 は flow file の GP-02 の test） |
| 置き換えた: 7 件 | G-17・G-29（各 1）→ GP-02、G-37・G-38（各 1）→ GP-03、G-20・G-58（2）→ GP-07・GP-08、G-45（1）→ GP-06 | flow file（GP-02・GP-03）、negative file（GP-06・GP-07・GP-08） |
| 外した（置換先は無い）: 14 件 | 旧 flow 4: G-16・G-28・G-52・G-40。旧 negative 10: G-04・G-55、G-05・G-42、G-06・G-55、G-30・G-55、G-18・G-58、G-32、G-19・G-58、G-27、G-31、G-53 | 無し。OAuth・callback・client の設定に依る条件。G-58 の「file の書込み無し」は新 negative の resume の失敗の全件で見る |

- `d146a54` で pass する旧試験 16 件（G-08・G-47、G-02、G-03×5、G-07、G-09×2、G-35、G-36×2、G-54×2）も、同じ ID の新試験がある。
- 旧の否定条件のうち新仕様に残る物（入力・URL・版・features・scope の不一致・検証の失敗・redirect・poll・host fallback・非露出・書込み無し）は、新 negative file に全て test がある。callback の error・client の設定の欠落・callback の不一致は、仕様が外したので test は無い。

### 未検証・仕様から一意に決まらない点

- G-25・G-26・G-34・G-46 の https 側は、合成の Gitea が http の為、正規化後の値を直接は観測していない（flow file の comment のとおり）。
- GP-14 の「どの host へも要求を送らない」は、合成の Gitea への要求が 0 である事だけを観測している。
- G-33 の「login の key が無い」は 5.3 の 8 からの派生で、9.2 の行の文言そのものではない。
- 判定していない事: failed の終了 code、failed の `kind`・`reason` 以外の key、GP-09 の時間の長さ。
- `node_modules` を入れた `npm test` 全体は未実行。実機の Gitea は未実施。
- push・PR は未実施（指示は local commit まで）。Issue の close はしていない。

### 変更 file（この章と同じ commit）

- 新規: `packages/commands/tests/gitea-direct-pat-flow.test.js`、`packages/commands/tests/gitea-direct-pat-negative.test.js`
- 追記: この引継ぎ文書

### 次に再開する手順

1. `cd repo/test-102-direct-pat && git log --oneline -3 && git status --short` で状態を読む。
2. 流し方: `cd packages/commands && node --test tests/gitea-direct-pat-*.test.js`。製品 `d146a54` で流す時は `.scratch/sb102-pat-on-d146/packages/commands` で同じ command（試験 file を変えたら複製し直す）。
3. push・PR・旧試験の扱いは Board の指示を待つ。旧試験は無変更で保全する。期待を実行結果に合わせて弱めない。

### Board への報告（追記）

- commit `a173f3c` の後、Board（bantou-board、instructionId `bb-02wq2n`）へ、commit の SHA・実測の件数・53 件の内訳・未検証の点を reply で報告した。送信は成功の応答を得た。Board・Sam からの返答は、この追記の時点で未着（返答を読んではいない）。この追記の commit で branch の head は `a173f3c` から 1 つ進む（試験 file は `a173f3c` から変えていない）。

### 全体の `node --test` の実測と 53 件の機械照合（追記、2026-12-31 12:06 JST）

- `.scratch/sb102-pat-on-d146/packages/commands`（製品 `d146a54` に新試験 3 file と helper を複製。複製は commit の file と `cmp` で一致）で `node --test` を 1 回流した: tests 268、pass 211、fail 56、skipped 1、終了 code 1。
- fail 56 の内訳: 旧 OAuth 試験（test 名が `G-` で始まる物）が 53、`tests/argv.test.js`・`tests/citty.test.js`・`tests/publish.test.js` が各 1。
- この 3 件は単独で流しても fail で、出力は `Cannot find module 'citty'`（`MODULE_NOT_FOUND`）。この worktree には `packages/commands/node_modules` も root の `node_modules` も無い。3 file は `gitea-direct-pat` を参照していない。依存を入れた状態での合否は未検証。
- skipped 1 は `upload/release: darwin 以外では終了 4、受け口と一時保存を作らない`。
- 旧試験の fail 53 件を先頭の ID で機械的に分類した結果: 9.2 に同じ ID が残る 32、置き換え 7、外した 14、分類できない物 0（上の対応表の件数と一致）。
- この追記の後に試験 file は変えていない。依存を入れた `npm test` と実機の Gitea は、変わらず未実施。

### 提出（Board の指示 `bb-tziz1y`、追記、2026-12-31 12:12 JST）

- 指示の送り主は bantou-board（sam-http の中継）。内容: 9.2 の 51 条件と assert の照合、必須の不足だけの補正、旧試験の保全、`d146a54` での 1 回の完走、正式 branch への ff push と test-only の draft PR。merge・close はしない。
- 照合の結果、試験 file は補正していない。根拠:
  - 9.2 の表の 51 行の ID は新 3 file に全て在る。reason を持つ行は、その reason を名前に持つ test が在る（機械照合。各行の期待の全項目を 1 つずつ照合した物ではない）。
  - G-23・G-58 は test 名に ID が無く、共通の検査（`assertNoSecretLeak`・`assertNoWrites`）で掛けている。
  - failed の終了 code、`kind`・`reason` 以外の key、GP-09 の時間の長さは、仕様に該当する文が無いので判定を足していない。
  - G-25・G-26・G-34・G-46 の https 側は、合成の Gitea が loopback の http の為、`begin` の `context.base` を直接は観測していない（未検証のまま）。GP-14 の「どの host へも」は合成の Gitea への要求 0 だけを見ている。
- head `f305933` の試験 4 file を製品 `d146a54` の detached worktree に複製（`cmp` で一致）して 1 回流した: tests 86、pass 86、fail 0。旧 OAuth 試験の fail 53 は残存（無変更）。
- push: `f305933` を `origin/test/102-gitea-registration` へ通常の fast-forward（`8a1c005..f305933`、force 無し）。`git ls-remote` で読み戻し済み。
- draft PR: https://github.com/agent-hand/superbash/pull/179 （base `integration/80-08-gitea-registration`、head `test/102-gitea-registration`、draft、OPEN、MERGEABLE、変更 5 file: この引継ぎと `packages/commands/tests/` の新 4 file、+1079 −2）。PR #123 は merge 済みの為、新しい PR とした。
- Development: Issue #102 には branch `test/102-gitea-registration` が紐付いている（`gh issue develop --list 102` で確認）。PR #179 の本文の先頭は `Closes #102` だが、作成直後の読み戻しで PR の `closingIssuesReferences` は空だった。PR 側の紐付けは未成立として扱う。
- Issue #102 は OPEN のまま。merge・close はしていない。
- 残り: PR 側の Development の紐付けの扱い（Board・Sam の判断）、旧 OAuth 試験 53 件の扱い（削除・skip は未実施）、依存を入れた `npm test`、実機の Gitea。
- 再開の手順: `repo/test-102-direct-pat`（branch `test/102-gitea-direct-pat-local`）で作業し、`git push origin HEAD:refs/heads/test/102-gitea-registration` で PR #179 を更新する。製品での再実測は `.scratch/sb102-pat-on-d146/packages/commands` へ試験 4 file を複製して `node --test` を流す。

### 提出後の読み戻しと base の訂正（Board の指示 `bb-s1aeoj`、追記、2026-12-31 12:14 JST）

- Board の訂正 `bb-s1aeoj`（sam-http の中継）: #102 の PR の base は `integration/80-08-gitea-registration`（一覧 #80 の項目 8 Gitea。項目 7 は GitHub）。受領を返信した。PR #179 の base は作成時からこの値で、変更していない。
- 12:13 JST の読み戻し（head `0b41b7e` の時点）: PR #179 は draft、OPEN、base `integration/80-08-gitea-registration`、head `test/102-gitea-registration`、`mergeable` MERGEABLE、`mergeStateStatus` CLEAN、変更 5 file（+1095 −2）。この追記の commit で head は 1 つ進む（最新の head は `git log -1` と PR で確認する）。
- Development: Issue #102 の `linkedBranches` は `test/102-gitea-registration` で、その時点の先端は `0b41b7e`。Issue #102 の `closedByPullRequestsReferences` は PR #123（MERGED）だけで、PR #179 は入っていない。PR #179 の `closingIssuesReferences` も空のまま。Issue #102 の timeline には PR #179 からの `cross-referenced`（2026-12-31T03:11:50Z）が在る。
- 事実: repo の既定 branch は `main` で、PR #179 の base は既定 branch ではない。同じ base の PR #123 は closing の参照に #102 を持ち、Issue #102 の timeline に `connected`（2026-12-30T16:44:30Z）が 1 件在る。推測: PR #123 は本文の語ではなく手での紐付けで繋がった物で、PR #179 も同じ操作が要る。この操作は実施していない（未成立）。
- Issue #102 は OPEN。merge・close はしていない。
- 残り: PR #179 と Issue #102 の Development の紐付け（PR 側。Board・Sam の判断）、旧 OAuth 試験 53 件の扱い、依存を入れた `npm test`、実機の Gitea、https の `context.base` の直接の観測。

### 指示 bb-ziw8ps の補正: 通信を遮断した直接の観測（追記、2026-12-31 12:21 JST）

- 対象: G-25・G-26・G-34・G-46 の `context.base` の実値の比較と、GP-14 の「どの host へも要求を送らない」の直接の判定。
- 追加した file（2 つ）: `packages/commands/tests/gitea-direct-pat-guarded.test.js`（6 件）、`packages/commands/tests/helpers/gitea-direct-pat-guard.mjs`（子 process へ `NODE_OPTIONS` の `--import` で入れる preload。`fetch`・`net.Socket` の `connect`・`http`・`https` の `request`/`get` を記録して断り、`GET <base>/api/v1/version` にだけ合成の版 1.23.0 を返す。header・body は記録しない）。
- 変更した file（1 つ）: `packages/commands/tests/gitea-direct-pat-flow.test.js` の comment 1 行（https の値の観測は guarded の file で行う、という案内）。assert は変えていない。既存の helper・basic・negative・旧 OAuth 試験 2 file・旧 helper・製品は無変更。
- 観測の形: https の正規化は `begin` の `context.base` を `assert.equal` で直接比べる。loopback で無い http は 5.1 の 2 で送らない決まりなので、http の等価・差異（G-26 の http と https、G-34 の `:80`）は `127.0.0.1` の URL で比べた（9.2 の行の H を loopback に置いた読み替え。この読み替えの可否は Board・Sam の判断が要る）。GP-14 は preload の記録（`loaded` を除く）が 0 件である事を見る。
- 実測（製品 `d146a54` の worktree `.scratch/sb102-pat-on-d146` に複製。複製は `cmp` で一致）: guarded の 6 件は pass 6・fail 0。新 4 file（basic・flow・negative・guarded）は tests 92・pass 92・fail 0。
- 実測（旧形式の製品＝この worktree）: guarded の 6 件は pass 0・fail 6（期待 kind=input / failed に対し status=2。旧形式による Red）。
- 全体の `node --test`（`d146a54`、1 回）: tests 274、pass 217、fail 56、skipped 1、終了 code 1。fail のうち test 名が `G-` で始まる物は 53（旧 OAuth 試験の残存。新 4 file の fail は 0）。他の fail は `tests/argv.test.js`・`tests/citty.test.js`・`tests/publish.test.js` の 3 件（前の章と同じく `node_modules` が無い worktree での実行。依存を入れた状態は未検証）。
- commit と push: 試験 3 file は `4141418` で、PR #179 の head `test/102-gitea-registration` へ通常の push 済み（`b069283..4141418`、12:19 JST に local と remote の一致、draft・OPEN・変更 7 file を読み戻した）。
- 経緯: 最初の追記は shell の変数展開の誤り（`set -u` の下で変数名の直後に全角文字）で書込まれず、`4141418` には引継ぎが入っていない。この章はそのやり直しで、別 commit である。
- 未検証: preload は `fetch`・socket・`http`・`https` を差し替える物で、子 process を起こす経路・DNS だけの問合せは見ていない。GP-09 の時間の長さ、failed の終了 code と `kind`・`reason` 以外の key、依存を入れた `npm test`、実機の Gitea は変わらず未実施。PR #179 の本文は guarded の 2 file をまだ記していない。
- 残り: PR #179 と Issue #102 の Development の PR 側の紐付け、旧 OAuth 試験 53 件の扱い（Board・Sam の判断）。merge・close はしていない。
- 再開の手順: `cd .scratch/sb102-pat-on-d146/packages/commands && node --test tests/gitea-direct-pat-*.test.js` で 92 件を再実測できる。Board の返答は `check_messages` で読む。

### PR #179 の本文の更新と読み戻し（追記、2026-12-31 12:21 JST）

- 上の章の「PR #179 の本文は guarded の 2 file をまだ記していない」は古い状態。12:20 JST に本文の末尾へ「追加（指示 bb-ziw8ps の補正）」の章を足した（既存の本文は残した。元の本文は手元の `/tmp/sb102-pr179-body-before.md` に在るが、repo の外で永続しない）。
- 12:20 JST の読み戻し（head `d35cbff` の時点）: PR #179 は draft、OPEN、base `integration/80-08-gitea-registration`、head `test/102-gitea-registration`、`mergeable` MERGEABLE、`mergeStateStatus` CLEAN、変更 7 file（+1308 / -2）。本文は `Closes #102` と `gitea-direct-pat-guarded` を含む。
- Development: Issue #102 の linked branch は `test/102-gitea-registration`。PR #179 の `closingIssuesReferences` は空のまま（PR 側の紐付けは出来ていない）。Issue #102 は OPEN。
- base との差分で、旧 OAuth 試験 2 file・旧 helper・`packages/commands/src` の変更は 0 行。
- merge・close はしていない。この章の commit の後の head は、この章には書いていない（`git log` と PR #179 で読む）。
- 残り: PR #179 と Issue #102 の PR 側の紐付け、G-26・G-34 の http を loopback で比べた読み替えの可否、旧 OAuth 試験 53 件の扱い（いずれも Board・Sam の判断）。依存を入れた `npm test`、実機の Gitea、GP-09 の時間の長さ、failed の終了 code と `kind`・`reason` 以外の key は未検証。
- 再開の手順: `check_messages` で Board の返答を読む。再実測は `cd .scratch/sb102-pat-on-d146/packages/commands && node --test tests/gitea-direct-pat-*.test.js`（92 件）。
