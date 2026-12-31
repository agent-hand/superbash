# #101 npm 資格情報登録仕様 引継ぎ

- 対象: Issue [#101](https://github.com/agent-hand/superbash/issues/101)「npm資格情報登録・Granular Token発行の詳細仕様」
- repository: `agent-hand/superbash`
- branch: `docs/101-npm-credential-spec`（base `develop`、起点 `fcd3e4b3dbff30f0f503f4e1c8adb74036e814fb`。`gh issue develop` で #101 の Development に紐付け済み）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/spec-101`
- 成果物: `docs/specs/npm-credential-registration.md`
- 基準の図（Sam が作成。変更しない）: `docs/specs/credential-sequence.md` @ `b4774e9dd9570b8abba5487bb8fb1e037231706b`
- 共通 I/F: #89 第 12 版 `41a857d8b74583b1d1c8021ad7c963fcd636695f`
- 指示: Board の instruction `bb-ixg2xc`（着手）、`bb-ij1zsf`（範囲の縮小）

新しい状態を上に足す。古い節は経緯として残す。

## 2026-12-31 第 1 版・範囲の縮小の後（最新）

### 実施内容

- Board の指示 `bb-ij1zsf`（送り主 sam-http。2026-12-30T15:59:50Z）を開封し、受領と作業状態を返信した。内容: 登録と利用を分ける。#101 は登録の仕様・credential の型・対象キー・期限／refresh・登録の時に要る権限まで。通常のコマンドでの利用は #106。追加の調査・実装はしない。
- 更新後の #101 の本文（updatedAt 2026-12-30T15:58:49Z）と #106 の本文を読んだ。
- 仕様を直した（commit の前。版は第 1 版のまま）: 参照を #89 第 12 版へ更新、5.4〜5.6 を P-31 の確定（再送の間は個別の `context` に一時の値を保持）に合わせて N-1 を解決済みにした、7 章を「対象キー・登録の時に要る権限・#106 への引継ぎ」へ書き直した、publish の接合の試験条件 N-T20〜N-T25 を外した（試験条件は N-T01〜N-T19 の 19 件）、10 章を更新後の終了条件に合わせた。
- publish の接合について調べた事（現行の `npm publish` の読取り、公式の 2FA・終了予定の照合、接合で決める点の一覧）は、仕様の 3 章・2.2・7.3 に残した。#106 はここを出発点にできる。

### 確認できた事実

- 現行の `npm publish` は host の npm の設定を使い、token も stdin も読まない。npm の登録の宣言・登録コマンドは現行に無い。
- 公式の根拠の版: npm CLI `12.2.3`（`7aa36da5`）、npm-profile `13.0.2`（`8588838d`）。公式の出所の間で合わない点（終了の時期の表記、`npm login` の token の種類の記述、期限の上限）は仕様の 2.2・9 章にある。
- #89 第 12 版は、`targetBinding: {credentialRef, targetArg?}` の形と、P-31 の再送の間の保持を確定している（`20dcab4` との差分の該当の行を読んだ。全文は読み直していない）。
- T1 の時刻: 公式 source の照合の結果を受けたのは 2026-12-30T15:51:31Z（会話の記録の時刻）。現行 code の照合を仕様 3 章へ書いた時刻は記録していない。引継ぎ文書の最初の書込みが 15:59:20Z（file の更新時刻）で、仕様の最初の書込みはその前である。

### 変更ファイル

- `docs/specs/npm-credential-registration.md`（新規）
- `docs/handoff-101-npm-credential-spec.md`（この文書。新規）

### 検証

- 実施: 仕様本文の機械検査（表の列の数、試験条件・未確定の番号の重複、未定義の参照、外した番号 N-T20〜N-T25 の残り、`git diff --check`）。結果は、この節の下の「追記」に書く。
- 未実施: build・test、試験条件 N-T01〜N-T19 の実行、実の npm へのログイン・Token の発行・publish、公式の原文の親による取り直し（サブエージェントの照合による）、#89 第 12 版の全文の通読、第三者の突き合わせ、Markdown の表示の確認。

### 残作業・阻害要因

- commit・push・PR は、この節を書いた時点で未実施である。結果は「追記」に書く。
- 仕様は未承認である（Sam のレビュー待ち）。E4（承認した固定 SHA を登録の試験・実装と #106 へ渡す）は未了。
- Sam の判断が要る点: N-9（古い Token・session の失効）、N-10（session token だけの登録を定義するか）。
- 実測・追加の照合が要る点: N-2〜N-8、N-14、N-15。実の npm への要求は、この作業の範囲に無い。
- #106 へ渡した点: N-11〜N-13（仕様 7.3）。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-101 && git status -sb && git log -3 --oneline` で branch の状態を確かめる。
2. PR のレビューの指摘と Board の指示を読み、仕様の該当の節と 9 章の表を直す。版を上げる時は、冒頭の「状態」と、この文書の先頭へ新しい節を足す。
3. 直した後、表の列の数と番号の重複を検査し、`git diff --check` の後に commit・push する（Actions は使わない）。
4. 承認の後、固定 SHA を #49 と #106 へ伝え、#101 の E4 をチェックする。

### 追記

2026-12-30T16:03:53Z の時点（上の「残作業」の「commit・push・PR は未実施」は、この追記で古くなった）。

- 機械検査の結果: 表の列の数の不一致 0、外した番号（N-T20〜N-T25）と旧い案の語の残り 0、未定義の参照 0、試験条件 N-T 19 件・未確定 N 15 件で番号の重複 0、`git diff --cached --check` は終了 0。仕様本文は 358 行。
- 1 回目の検査は `bad=1` で中止した。原因は検査の command の誤り（`grep … | cut && bad=1` が `cut` の終了 code を見ていた）で、仕様の不備ではなかった。判定を件数で取り直して通した。
- commit: `7ff28770352c6841c7e76b1058add1007701ff2d`（仕様とこの文書の 2 file、415 行の追加）。`origin/docs/101-npm-credential-spec` へ通常の push をし、remote と local の SHA の一致を確かめた。
- PR: [#114](https://github.com/agent-hand/superbash/pull/114)（base `develop`、`Closes #101`、状態 OPEN）。2026-12-30T16:04:29Z の読取りでは、PR の `closingIssuesReferences` は空だった（既定の branch は `main` で、base が `develop` のため）。merge しても #101 は自動では閉じない見込みで、E4 の完了後に手で閉じるか、Board の判断を仰ぐ。CI の check は、この branch では報告されていない。この追記の commit は `7ff2877` の後に同じ branch へ足す（SHA は `git log` で確かめる）。
- #101 のチェック欄: T1〜T4 と E1〜E3 をチェックした（読み戻しで確認）。E4 は未チェックのままである。
- 未実施のままの物: build・test、試験条件の実行、実の npm への要求、公式の原文の親による取り直し、#89 第 12 版の全文の通読、第三者の突き合わせ、Markdown の表示の確認、Sam のレビュー。

### 完了報告の送信と待ちの状態（2026-12-30T16:05:41Z の時点）

- 完了報告の送信: Board（`bantou-board`、指示 `bb-ij1zsf` への reply）と Sam（`sam`）へ、agent-messenger の pull で送った。送信の成功は道具の結果で確かめた。相手が読んだかは確かめていない。
- 返信: 2026-12-30T16:05:41Z の読取りで、未読の message は無い。PR #114 のコメント・レビュー、#101 のコメントは 0 件。#101 と #106 は OPEN。
- 未了: E4（Sam の承認した固定 SHA を、登録の試験・実装と #106 へ渡す）。Sam の承認が要るので、担当の側では進められない。
- Sam の判断待ち: E4 の固定 SHA の承認、N-9、N-10、merge 後に #101 を手で閉じるか。
- 再開の手順:
  1. `check_messages` で Board・Sam の返信を読む。PR #114 のレビューとコメントも読む。
  2. 修正の指示があれば、worktree `repo/spec-101`（branch `docs/101-npm-credential-spec`）で仕様を直し、機械検査（表の列の数、番号の重複、未定義の参照、`git diff --check`）を通してから commit・通常の push をする。
  3. Sam が固定 SHA を承認したら、その SHA を #106 と登録の試験・実装の Issue へ書き、#101 の E4 をチェックする。承認の無い SHA は渡さない。
  4. PR の merge 後、#101 が自動で閉じていなければ、Board の判断に従って閉じる。

### #89 第 12 版との読取りの照合（2026-12-30T16:06:48Z の時点）

- 方法: `41a857d8b74583b1d1c8021ad7c963fcd636695f` の `docs/specs/credential-interface.md`（693 行）を取り出し、仕様が引用する番号の定義行の有無を機械で数え、5.4・5.6・5.8・5.9 の本文と、仕様の該当の行を読んで比べた。file の変更は無い。
- 結果（番号）: 仕様が引用する P-2・P-6・P-11・P-12・P-13・P-20・P-21・P-22・P-23・P-27・P-29・P-31 と U-10 は、どれも第 12 版に定義の行が 1 つある。
- 結果（名前）: 第 12 版に出てこない `targetType`・`targetName`・`expiresAt`・`context.phase`・`context.session`・`context.issue`・`context.reauth` は、第 12 版が個別仕様に任せている欄の中身である（`credentials` の型は P-11、`context` は `unknown`、画面の欄は `InputField`）。`screen.title`、`interaction` の `url`、`completed` の `target`（文字列）は 5.4 の型と合う。期限（refresh をしない、失効を成功として扱わない）は U-10 の確定と合う。この範囲で、食い違いは見つからなかった。
- 確かめていない事: 第 12 版の全文の通読（読んだのは 5.4・5.6・5.8・5.9 と、期限の語のある行の先頭 220 文字まで）。10 章の各【確定】の全文と仕様の各行の 1 対 1 の突き合わせ。T-27〜T-42・T-53〜T-59 の引用の確認。
- 返信: 2026-12-30T16:06:37Z の読取りで、未読の message は無い。PR #114 のコメント・レビュー、#101 のコメントは 0 件。E4 は Sam の承認待ちのままである。

### Sam の決定の反映（2026-12-30T16:12:31Z の時点。これより上の「E4 は Sam の承認待ち」「N-9・N-10 は Sam の判断待ち」は、この節で古くなった）

- 受けた指示: Board の指示 `bb-4v8ejq`（送り主 sam-http、2026-12-30T16:09:50Z）。Sam は `7ff2877` の本文をレビューし、登録の begin・poll・login → 対象と権限の選択 → 再認証 → GAT の発行・2FA の再送と、typed credential の、合成での実装の範囲を承認した。N-2〜N-10・N-14・N-15 の決定を「最終で 1 回だけ」反映し、文書の反復はこれ以上しない、という指示である。受領は返信した。
- 実施: `docs/specs/npm-credential-registration.md` の 31 か所（冒頭の状態と共通 I/F の行、5.2〜5.6、6 章の `expiresAt` と期限、7.1、8.1、N-T04、N-T12、9 章の N-2〜N-10・N-14・N-15、10 章の E4、11 章）を書き換えた。追加の調査・実測・実装はしていない。
- 仕様の固定 SHA（決定を反映した版）: `3d8500afdd086d714388ef0cb7e5529fa266427b`。Sam が本文をレビューした版は `7ff2877` で、`3d8500a` の本文は Sam のレビューを受けていない。
- 機械検査（実施）: 表の列の数の不一致 0、未定義の参照 0、N-T 19 件・N 15 件で番号の重複 0、9 章の【決定】の行 11 件、`string | null` の残り 0、`git diff --cached --check` は終了 0。仕様本文は 361 行。
- 読取りで確かめた事: `origin/develop` は `585d29ab656b2cba0b5ce66f2c9ccf2c69560bd4`。その `docs/specs/credential-interface.md` は第 12 版 `41a857d` の同じ file と差分が無い。merge-base の後に develop で変わった file のうち、この branch が触る 2 file は 0 件。PR #114 は、head `3d8500a` の時点で `MERGEABLE`・`CLEAN`（この節の commit の後の値は `gh pr view 114` で読み直す）。
- 未実施のまま: build・test、試験条件 N-T01〜N-T19 の実行、実の npm への要求、公式の原文の親による取り直し、#89 第 12 版の全文の通読、第三者の突き合わせ、Markdown の表示の確認、`3d8500a` の本文の Sam のレビュー、#88 第 8 版の本文の確認。
- 決定の後も残る確認（実装・試験の時。仕様 9 章）: 発行の応答の key と読取りの確認の経路（N-2）、OTP の header・payload（N-4。#49 の最初）、実際の host の実測（N-5）、`name` の制約の実証（N-8）。
- #101 のチェック欄の E4 は未チェックのままである（固定 SHA の報告は Board へ送る。チェックするかは Sam・Board の判断）。PR 本文の `Closes #101` は連結されていない（base が `develop`）ので、merge の後に #101 は自動では閉じない見込みである。
- 再開の手順: (1) `check_messages` で Board・Sam の返信を読む。(2) 文書の修正の指示が無い限り、仕様は書き換えない。(3) #49・#104 は承認済みの部分で先行する、という指示である（この worktree の対象の外）。(4) merge は Sam・Board の判断を待つ。

## 2026-12-31 追記: Private Registry の登録の経路の比較（12 章の改訂案。未承認）

対象: branch `docs/101-npm-private-registry-spec`、worktree `repo/spec-101-private-registry`（元の HEAD `0b8ae79`）。Board の指示 `bb-d7lctt`・`bb-rossry`・`bb-3sfbb5`（送り主 sam-http）。

### 実施した事

- Verdaccio の公式の source（6.x `54f38c67`、7.x `39853102`、master `77c62a40`）と公式の文書を読み、`webLogin` が off の時の 2 経路を比べた。
- `docs/specs/npm-credential-registration.md` の末尾に 12 章（改訂案）を足し、冒頭に改訂案の注記を 1 つ入れた。1〜11 章の本文は変えていない。

### 確認できた事（source の読取り）

- `PUT /-/user/org.couchdb.user:<name>` は、6.x・master とも、認証済みの名前が body と一致した時だけ token を返し、それ以外は `add_user` へ進む。既存ユーザー専用の経路としては不採用にした。
- `POST /-/verdaccio/sec/login` は、6.x・master とも `authenticate` だけを呼び、route の中で作成しない。7.x は、Web UI の token を API の Bearer として受ける、と移行の記事に在る。

### 変更ファイル

- `docs/specs/npm-credential-registration.md`（12 章の追加と冒頭の注記）
- `docs/handoff-101-npm-credential-spec.md`（この追記）

### 検証

- 実施: 追記後の見出しと差分の読み戻し。
- 未実施: 実の registry での動作の確認（1 件も要求を送っていない）。試験は無い（docs だけの変更）。

### 残作業・阻害要因

- 12.6 の未確認 U-1〜U-7（7.x の公開版と master の一致、`-rev` の route、6.x での Web UI の token の受入れ、token の期限、2FA、whoami、plugin の差替え）。
- 12.6 の Q-1〜Q-3 は Sam の決定待ち。承認までは 1〜11 章が優先する。
- push と PR は行っていない。

### 再開の手順

1. Sam の返事（Q-1〜Q-3）を Board 経由で受ける。
2. 取得済みの source は `.scratch/sb101-private/src/` に在る（6.x の `@verdaccio/auth` は `a8/package/build/`）。U-3 は `a8/package/build/utils.js` の `getMiddlewareCredentials` と `auth.js` 314〜355 行から読む。U-2 は master の `packages/api/src/user.ts` の route の path の定義から読む。
3. 決定に沿って 12 章を改め、承認の後に 5〜7 章へ反映する。

## 2026-12-31 追記 2: bb-lts9m0（Web UI login 案の絞り込み。最新）

この節が最新。上の「追記」の U-3（6.x での Web UI token の受入れ）、U-4（期限）、U-5（2FA）、U-6（whoami）は、この節の読取り結果で置き換える。仕様の 12 章の本文はまだ改めていない。

### 実施内容

- Board 指示 `bb-lts9m0`（Sam 由来）を受け、公開 npm tarball と GitHub source を読んだ。実の registry への要求は 0 件。
- 対象: v7.0.0 の `@verdaccio/*` build（`.scratch/sb101-private/src/p7/`）、6.x branch 54f38c6 の source と `@verdaccio/auth` 8.1.11（`a8/`）、`@verdaccio/config` 8.4.3（`c8/`）。
- 結果の表と仕様案の候補を Board へ返信した。

### 確認できた事実（source の読取りだけ。実動作は未確認）

| 項目 | 6.x | v7.0.0 |
| --- | --- | --- |
| Web login route | `POST /sec/login` を web endpoints 配下に mount。`authenticate` だけを呼ぶ（`src/api/web/api/user.ts` 18〜52 行） | `/-/verdaccio/` + `/sec/` + `/login`。`authenticate` だけを呼ぶ（`web/api/user.js` 13〜32 行）。`add_user` は `flags.createUser === true` の時の別 route |
| 有効条件 | `web.enable` 既定 true、`web.login` 未設定か true | `web.enabled` / `web.enable` 既定 true、`web.login` 未設定か true |
| `flags.webLogin` | Web login route は参照しない | 参照は `api/index.js` 80 行（npm の v1 login）と config 既定値だけ |
| Bearer 受理（既定 `api.legacy: true`） | 不可。AES 復号に失敗した Bearer は 403（`auth.js` 355〜405 行） | 可。AES 復号失敗時に JWT を検証する（`auth.js` 427〜451 行） |
| Bearer 受理（`security.api.jwt` 設定時） | 可（`auth.js` 314〜354 行、`utils.js` 58〜60 行）。API 全体で Basic も受ける | 可（`auth.js` 371〜382 行）。Basic は login route だけ素通し |
| 期限 | `security.web.sign.expiresIn` 既定 1h。期限切れは匿名扱い | 同じ |
| 2FA | 読んだ範囲に記述無し | `flags.tfa` 既定 false。Web login route に OTP の記述無し。write は `auth-only` 以外で `npm-otp` が要る |
| whoami | `remote_user.name` が無ければ 401 | `remote_user.name` を見る。無い時の応答本文は未読 |

### 未確認（未対応として扱う）

- 6.x の `@verdaccio/middleware` の endpoints の値（file を読めていない）。
- auth plugin が `apiJWTmiddleware` を差し替える構成。
- 6.x の JWT 設定で `security.api.jwt.verify` の条件が Web token を弾く場合。
- v7.0.0 の read 系 route への OTP の適用範囲。
- 6.x branch の未取得 file に `webLogin` や 2FA の参照が在る可能性。

### 仕様案の候補（確定ではない）

1. Private Registry だけ username / password を受ける。token の手入力なし。
2. `POST {registry}/-/verdaccio/sec/login` を 1 回送る。`PUT /-/user` と signup route は使わない。
3. 返った token で `GET {registry}/-/whoami` を呼び、username が一致した時だけ登録する。
4. login の 404、whoami の 401 / 403、username の不一致は未対応として止め、他の経路へ fallback しない。
5. password は保存しない。

### 変更ファイル

- `docs/handoff-101-npm-credential-spec.md`（この追記だけ）

### 検証

- 実施: 追記の読み戻し。
- 未実施: 実の registry での動作確認。試験は無い（docs だけ）。

### 残作業・阻害要因

- Sam の決定待ち: Q-A（Web token の既定期限 1h の扱い）、Q-B（2FA 有効時の publish の OTP）、Q-C（6.x 既定設定を未対応とするか）。前の追記の Q-1〜Q-3 も未回答。
- 仕様 12 章への反映は未着手。push と PR は行っていない。

### 再開の手順

1. Board 経由で Sam の返事を受ける。
2. 決定に沿って `docs/specs/npm-credential-registration.md` の 12 章を改める。根拠の file は `.scratch/sb101-private/src/` の `p7/`、`a8/`、`c8/`、`6x__*`、`v6-*`。
3. 承認の後に 5〜7 章へ反映する。

## 2026-12-31 追記 3: bb-9d26m7（npm token 発行 API の確認。最新）

この節が最新。「追記 2」の仕様案の候補（Web token をそのまま登録する案）は、Sam の指摘（既定 1h の token は恒久登録に合わない）で不採用の方向。事実の表は追記 2 のまま有効。仕様の 12 章の本文はまだ改めていない。

### 実施内容

- Board 指示 `bb-9d26m7`（Sam 由来）を受け、token 発行 API を読んだ。実接続、実 token 発行、npm CLI の使用は 0 件。
- 対象: v7.0.0 の `p7/api/package/build/v1/token.js`、`p7/api/package/build/index.js`、`p7/auth/package/build/{auth,utils}.js`、`p7/middleware/package/build/middlewares/{api-urls,token-auth}.js`、6.x branch 54f38c6 の `src/api/endpoint/api/v1/token.ts`（新たに取得。`6x__src_api_endpoint_api_v1_token.ts`）、`a8/package/build/{auth,utils}.js`。
- 6.x は branch の先頭を読んだ。公開済みの 6.x tarball そのものは読んでいない。
- 結果の表と案を Board へ返信した。

### 確認できた事実（source の読取りだけ。実動作は未確認）

| 項目 | 6.x | v7.0.0 |
| --- | --- | --- |
| path | `POST /-/npm/v1/tokens`（`token.ts` 74〜77 行） | `POST /-/npm/v1/tokens`（`api-urls.js` 75 行、`v1/token.js` 42 行）。失効は `DELETE /-/npm/v1/tokens/token/:tokenKey` |
| 認証前提 | `req.remote_user.name` と body の `password`（79、99 行） | 同じ（43〜44、53 行） |
| password 検証 | `auth.authenticate(name, password)`。失敗は 401 | 同じ |
| 副作用 | route 内に `add_user` 無し。`storage.saveToken` の記録 1 件。未実装の storage は 501 | 同じ |
| Basic（ID / PW）で `remote_user` が立つか | 立つ。legacy は `utils.js` 29〜31 行と `auth.js` 359〜398 行、JWT 設定は `auth.js` 317〜341 行 | 立たない。`parseAESCredentials` は Bearer だけ（`utils.js` 22〜28 行）。Basic の素通しは PUT / GET の login path だけ（87〜93 行） |
| Web UI token で発行できるか | 既定 legacy では不可（403）。`security.api.jwt` 設定時は可 | 可（既定でも JWT 設定でも Bearer で受ける） |
| 2FA | route に OTP の引数無し | POST に scope `auth` の `requireOtp`（`api/index.js` 48〜52、76 行）。`flags.tfa` 既定 false |
| token 型・期限 | legacy は name・password・tokenKey を AES で暗号化した token（`utils.js` 66〜84 行）。読んだ範囲に期限の項目無し。`security.api.jwt.sign` が在れば JWT | 同じ（`utils.js` 54〜72 行） |
| publish | `readonly` 既定 false。`enforceGeneratedTokenMetadata` を配線（本体は 6.x では未読） | readonly の token の write、storage に無い tokenKey、CIDR 外を 403（`token-auth.js` 60〜96 行） |
| body の `expires` 等 | 無視して警告だけ | 同じ |

### 未確認（未対応として扱う）

- `remote_user` が匿名のまま POST した時の `authenticate(undefined, password)` の結果。
- `isAuthHeaderValid` の本体と、v7.0.0 で Basic を送った時の応答。
- `flags.tfa` 有効時に `requireOtp` が求める物。
- `security.api.jwt.sign` の期限の既定値。
- legacy token が password 変更後に使えるか。
- auth plugin が `apiJWTmiddleware` を差し替える構成。
- 公開済み 6.x tarball と branch の差。

### 案（候補。確定ではない）

- A（v7.0.0）: `POST /-/verdaccio/sec/login` → 返った Web token を Bearer にして `POST /-/npm/v1/tokens` に `{password, readonly:false, cidr_whitelist:[]}` → `GET /-/whoami` で確認して登録。Web token は捨てる。
- B（6.x 既定設定）: Basic で `POST /-/npm/v1/tokens` を直接呼ぶ。
- 共通: `PUT /-/user` と signup は使わない。失敗時に他経路へ fallback しない。

### 変更ファイル

- `docs/handoff-101-npm-credential-spec.md`（この追記だけ）

### 検証

- 実施: 追記の読み戻し。
- 未実施: 実の registry での動作確認。試験は無い（docs だけ）。

### 残作業・阻害要因

- Sam の決定待ち: Q-D（6.x と v7 で入口が違う点の扱い）、Q-E（legacy token が password を暗号化して含む点）、Q-F（登録解除時に DELETE で失効させるか）。追記 2 の Q-B、Q-C と、追記の Q-1〜Q-3 も未回答。Q-A は Sam の指摘で「Web token をそのまま登録しない」方向。
- 仕様 12 章への反映は未着手。push と PR は行っていない。

### 再開の手順

1. Board 経由で Sam の返事を受ける。
2. 決定に沿って `docs/specs/npm-credential-registration.md` の 12 章を改める。根拠の file は `.scratch/sb101-private/src/` の `p7/`、`a8/`、`c8/`、`6x__*`、`v6-*`。
3. 承認の後に 5〜7 章へ反映する。

## 2026-12-31 追記 4: bb-x4ls8e（公開 6.x tarball での確認、事前判別、2FA。最新）

この節が最新。追記 3 の事実の表は有効。追記 3 の未確認のうち「v7.0.0 で Basic を送った時の応答」と「公開済み 6.x tarball と branch の差（token route と依存の版）」は、下の読取りで source 上は解消した。仕様 12 章の本文はこの追記の時点では未更新。

### Sam の方針（bb-x4ls8e）

- Web の 1h token は保存しない。`POST /-/npm/v1/tokens` で発行した token を登録する案を優先する。
- 認証試行の fallback は禁止。認証方式は事前に判別するか、設定項目で指定する。
- 2FA は回避せず、公式の要求に従う。
- 保存するのは server 発行の token だけ。raw password と Web token は保持しない。
- 自動失効の操作は勝手に追加しない。

### 実施内容

- 公開 npm から `verdaccio` 6.11.6（dist-tag `latest-6`、2026-12-27 公開）の tarball を取得して読んだ（`.scratch/sb101-private/src/v6pub/`）。対象 registry への接続、token 発行は 0 件。
- v7.0.0 の `require-otp.js`、`ping.js`、`auth.js`、`utils.js`、`user-agent.js` を読んだ。
- 第 1 報を Board へ返信した。

### 確認できた事実（source の読取りだけ。実動作は未確認）

- 公開 npm の dist-tag `latest` は 7.2.1。読んだ 7.x は 7.0.0 だけで、7.2.1 は未読。
- 6.11.6 の依存は `@verdaccio/auth` 8.1.11。追記 2、3 で読んだ `a8/` と同じ版。
- 6.11.6 の token 発行は `POST /-/npm/v1/tokens`（`build/api/endpoint/api/v1/token.js` 53 行）。`req.remote_user.name` と body の `password` で `auth.authenticate`（55、62 行）、`storage.saveToken`（86 行）。route に OTP の処理は見当たらない。`apiJWTmiddleware` と `enforceGeneratedTokenMetadata` を配線（`build/api/endpoint/index.js` 33〜38 行）。
- v7.0.0 で token route へ Basic を送ると、既定 legacy でも JWT 設定でも 401 になる（`auth.js` 371〜381、427〜435 行）。`isAuthHeaderValid` は空白区切り 2 要素の検査だけ（`utils.js` 82〜84 行）。
- `X-Powered-By` は 6.11.6（`build/api/index.js` 43 行）も v7.0.0（`middleware` の `user-agent.js` 6 行）も `getUserAgent(config.user_agent)` の値。6.11.6 には無効化の分岐が在る（46 行）。
- v7.0.0 の `GET /-/ping` は空 object を返すだけ（`ping.js` 4〜6 行）。
- v7.0.0 の `requireOtp`（`require-otp.js` 37〜66 行）: `flags.tfa` が off、利用者が未設定、登録が pending の時は何も求めない。求める時は `npm-otp` header。無い・誤りの時は 401、`WWW-Authenticate: otp`、`npm-notice`。scope `write` は mode が `auth-only` の時だけ免除。

### 案（候補。確定ではない）

- 版・認証方式を確実に事前判別できる公開 endpoint は、読んだ範囲では見つかっていない。registry の登録情報に「token 発行の認証方式」を 1 項目持つ。値は `basic`（6.x）と `web-login`（7.x）。指定した方式だけを 1 回試し、失敗しても他方式を試さない。
- 401 と `WWW-Authenticate: otp` を受けたら、利用者に OTP を入力させ、`npm-otp` を付けて同じ要求を 1 回送り直す。
- 6.x の 2FA は未対応扱い。

### 未確認

- `getUserAgent` の本体と、6.11.6 の `X-Powered-By` 無効化の条件。
- Web UI の公開設定が version や認証方式を載せるか。
- auth-and-writes の利用者の publish 時の OTP と、既存仕様（#106 の利用側）の適合。
- Web login 自体の 2FA 時の要求（今回は読み直していない）。
- 7.2.1 の挙動。
- 追記 3 の未確認の残り（匿名のままの POST、`security.api.jwt.sign` の期限の既定値、legacy token と password 変更、auth plugin の差替え）。

### 変更ファイル

- `docs/handoff-101-npm-credential-spec.md`（この追記だけ）

### 検証

- 実施: 追記の読み戻し。
- 未実施: 実の registry での動作確認。試験は無い（docs だけ）。

### 残作業・再開の手順

1. 上の「未確認」の先頭 3 点を `.scratch/sb101-private/src/` の `v6pub/`、`p7/`、`c8/` と `../spec-106-direct-api/docs/specs/npm-credential-use.md` で読む。
2. `docs/specs/npm-credential-registration.md` の 12 章の候補を、token 発行 API を優先する案へ改める（未承認の候補として）。
3. Board へ続報を返す。push と PR は行わない。

## 2026-12-31 追記 5: bb-x4ls8e の続報（公開設定の読取り、仕様 12.9 の追加。最新）

この節が最新。追記 4 の「案」のうち「OTP を利用者に入力させて再送する」は、仕様 5.5（OTP の手入力の欄は作らない。`authUrl`・`doneUrl` の無い要求は `failed`）と衝突するので取り下げた。追記 2〜4 の事実の表は有効。

### 実施内容

- 公開 npm から `@verdaccio/middleware` 8.2.5 の tarball を取得して読んだ（`.scratch/sb101-private/src/m8/`）。対象 registry への接続、token 発行は 0 件。
- `X-Powered-By`、`getUserAgent`、Web UI の公開設定（`ui-options.js`）、`webUIJWTmiddleware`、v7.0.0 の Web login route を読んだ。
- 仕様 `docs/specs/npm-credential-registration.md` に 12.9（未承認の候補）を足した。1〜11 章と 12.1〜12.8 は変えていない。

### 確認できた事実（source の読取りだけ。実動作は未確認）

- 仕様 12.9.3 の表に書いた。要点: `X-Powered-By` は設定で任意の文字列・`hidden` になり、6.11.6 は `config.user_agent` が無い時 header を出さない。Web UI の公開設定は `version` を載せ、`Authorization` の無い要求でも止められない。API の認証の設定は、読んだ範囲の公開設定に載らない。v7.0.0 の Web login route の file に OTP の処理は見当たらない。

### 未確認

- 仕様 12.9.6 の「未確認」の通り（7.2.1、v7.0.0 の `flags` の行、static の path、匿名の POST、legacy token と password 変更、auth plugin、publish 時の OTP、実動作）。

### 変更ファイル

- `docs/specs/npm-credential-registration.md`（12.9 の追加だけ）
- `docs/handoff-101-npm-credential-spec.md`（この追記）

### 検証

- 実施: 追加した節の読み戻し。
- 未実施: 実の registry での動作確認。試験は無い（docs だけ）。

### 残作業・阻害要因

- Sam の決定待ち: 仕様 12.9.6 の Q-D〜Q-G。12.6 の Q-1〜Q-3、追記 2 の Q-B・Q-C も未回答。
- 12.5 の表は古い案のまま残してある（12.9 の冒頭で置き換えを明記）。承認の後に整理する。
- push と PR は行っていない。

### 再開の手順

1. Board 経由で Sam の返事を受ける。
2. 決定に沿って 12 章を整理し、承認の後に 5〜7 章へ反映する。根拠の file は `.scratch/sb101-private/src/` の `v6pub/`、`m8/`、`a8/`、`c8/`、`p7/`。

## 追記 6（2026-12-31、Board 指示 bb-04thso: 認証前の公開情報での自動選択の範囲）

状態: 調査のみ。仕様本文は未変更。Sam の決定待ち。

### 実施内容

- 公開 npm から verdaccio 7.2.1 と `@verdaccio/{auth,middleware,config,server,core,api,web}` 9.0.0-next-9.53 の tarball を取得し、取得済みの 6.11.6（`v6pub`、`m8`、`a8`）と 7.0.0（`p7`）と読み比べた。置き場は `.scratch/sb101-private/src/p72/`（git 管理外）。
- 実 registry への接続、実装、test の変更、push、PR は行っていない。

### source で確認できた事実

- 公開 Web UI 設定は `GET <base>/-/static/ui-options.js`。本文は `window.__VERDACCIO_BASENAME_UI_OPTIONS={...}` で、`version` を含む。6.x（middleware 8.x の render-web.js 70 行）、7.0.0、7.2.1（同 71 行）で同じ path。
- 有効条件は Web UI が有効な時だけ。6.11.6 は `web.enable`（既定 true）、7.0.0 と 7.2.1 は `web.enabled`、無ければ `web.enable`（既定 true）。
- `version` は `res.locals.app_version`、無ければ空文字。7.2.1 は `options.version`、package の version、空文字の順。
- 認証方式を示す capability は公開されない。7.2.1 の `capabilities` は `provenance: true` だけ。
- `X-Powered-By` は 6.11.6 では `user_agent` 設定時だけ付き、7.x は常に付く。値は `getUserAgent(config.user_agent)`。
- token route `POST /-/npm/v1/tokens` は 7.0.0 と 7.2.1 で挙動差なし（差分は lodash 除去の 12 行）。
- Basic の受付は 7.0.0 と 7.2.1 で同じ。`GET`/`PUT /-/user/org.couchdb.user:<name>` だけで、`security.api.basicLogin=false` で無効。
- 7.2.1 の auth は、旧形式（sealed でない）legacy token の認証失敗を 401 に固定し、成功時に warn を出す。

### 結論（Board へ返信済み）

- 認証前の公開情報で確実に分かるのは、Web UI 有効時の版（6 系か 7 系か）まで。
- legacy/JWT、basicLogin、2FA、auth plugin による middleware の差替えは公開されず、版だけでは方式を確定できない。
- Web UI 無効の 6 は、認証前の公開情報では判定不可。

### 未確認

- 7.2.1 の Web login（`web/build/api/user.js`）の差分 81 行のうち、先頭 20 行より後。
- `X-Powered-By` の値が版を含むか。
- `url_prefix` や reverse proxy 配下での path。
- 実機での挙動（全て source の読取りだけ）。

### 残作業と再開手順

1. Sam の決定を Board 経由で待つ: (a) 版で 6 系/7 系だけ自動判別し設定依存の項目は設定で明示、(b) 常に設定で明示。以前の Q-1〜Q-3、Q-B、Q-C、Q-F、Q-G も未回答。
2. 決定の後、12 章の候補を整理し、5〜7 章へ反映する。
3. 未確認の 4 点は、必要になった時に `.scratch/sb101-private/src/p72/` と `p7/` の読取りで埋める。

## 追記 7（2026-12-31、Board 指示 bb-i7x5qo: 12 章を Sam 技術案の候補へ整理）

状態: docs だけの local commit。未 push。Sam のレビュー待ち。この追記が最新で、追記 1〜6 の「12.x」の節番号は、整理の前の版（commit `7635708`）の番号である。

### 実施内容

- `docs/specs/npm-credential-registration.md` の 12 章を、Sam 技術案（Registry URL と同じ origin の `GET /-/static/ui-options.js` の `version` をデータとして読み、標準の 6 系・7 系の処理を内部で選ぶ）の候補へ書き換えた。
- 以前の 12.1〜12.9（経路 A・B の比較、Web token を保存する案、認証方式を常に設定で指定する案）の重複と古い提案を畳んだ。根拠の表は 12.9、使わない経路は 12.10 へまとめた。
- 明示の設定の I/F は、未合意の候補として 12.6 に書いた。
- 冒頭 3 行目の改訂案の注記を、新しい 12 章の内容と節番号（12.1）に合わせた。
- 1〜11 章の本文と ADR は変えていない。

### 確認できた事実

- 新しい調査は無い。根拠は追記 1〜6 の読取りの結果である。

### 変更ファイル

- `docs/specs/npm-credential-registration.md`（12 章と、冒頭 3 行目の改訂案の注記）
- `docs/handoff-101-npm-credential-spec.md`（この追記）

### 検証

- 実施: 書込みの後の章立ての読み戻し、`git diff --stat`。
- 未実施: build・test（docs だけの変更）、実の registry での動作の確認、第三者の突き合わせ。

### 残作業と阻害要因

- Sam のレビューと、12.11 の Q-E・Q-F・Q-H・Q-I の決定。Q-B・Q-C も未回答。
- remote への push と draft PR の作成は、指示で止められている。PR の本文の案は `.scratch/sb101-private/pr-draft-101.md`（git 管理外）に在る。
- 承認の後に、5〜7 章と 8 章の試験条件へ反映する。

### 再開の手順

1. worktree `repo/spec-101-private-registry`、branch `docs/101-npm-private-registry-spec` で `git log --oneline -3` を見て、この追記の commit が HEAD である事を確かめる。
2. Board 経由の Sam の返事を読む。
3. push の指示が在れば、branch を push して draft PR を作る。承認が在れば、5〜7 章へ反映する。

## 2026-12-31 追記: 指示 bb-81wwkt（PR #172 の 12 章のレビュー指摘 4 点）

- 対象: worktree `repo/spec-101-private-registry`、PR #172 の branch。以前の状態は、この節より上の記述である。
- 実施: `docs/specs/npm-credential-registration.md` の 12 章を、指摘の 4 点だけ直した。12.4.1（registry の base path からの URL の解決。同一 origin、別 origin への redirect に従わない）、12.5.1（token 発行の成功応答の key と型）、12.5.2（成功した token の whoami の検査を戻す）、12.5.3（Private Registry の credential の型の案）。12.3 の P5、12.11 の未確認と Q-J・Q-K、12.12 も合わせた。
- 確認できた事（tarball の読取りだけ）: 応答の key は `token`・`user`・`key`・`cidr`・`readonly`・`created`（7.0.0・7.2.1 は `cidr_whitelist` も）。期限の key は無い。whoami は `/-/whoami` で `{username}`、利用者名が無い時は 401。`getPublicUrl` は `url_prefix` を host の URL に繋ぐ。
- 未確認: 実の registry での動作のすべて。成功応答の status の実の値。6.11.6 の POST の route の検査の部分（今回は読めていない）。server が route を `url_prefix` の下で受けるか。JWT の設定の時の token の期限。
- 変更ファイル: 上の仕様と、この引継ぎ文書の 2 件だけ。PR #172 の他の 8 docs は #145 の確定済みの内容に依存する物で、変えていない。製品・試験の code、ADR は変えていない。
- 検証: docs だけの変更で、試験は無い。差分の読み戻しだけを行う。
- 残作業: local commit の SHA と差分を Board へ報告する。push は Sam の確認の後。Q-E・Q-F・Q-H・Q-I・Q-J・Q-K は Sam の決定待ち。merge・close はしない。
- 再開の手順: `git log -1` と `git status` で commit の有無を確かめる。未 commit なら docs 2 件だけを commit する。Sam の確認が在れば push する。

### 2026-12-31 追記（bb-81wwkt の続き。上の節の「残作業」より新しい状態）

- 12 章の修正は local commit `f1ae2f650aca841073e078705c50007a5e8af45a`（親 `5a8785b`）に在る。docs 2 件だけ。`git diff --check` は通過。
- Board（`bantou-board`）へ、指示 `bb-81wwkt` の返信として、commit の SHA・4 点の内容・未確認・Q-J・Q-K を報告済み。push の可否の返事は、まだ受けていない。
- 未 push。branch `docs/101-npm-private-registry-spec` は upstream より先（この追記の commit を含む）。merge・close はしていない。
- 未検証: 実の registry での動作のすべて（上の節の「未確認」と同じ）。
- 再開の手順: `check_messages` で Board・Sam の返事を読む。push の確認が在れば、この branch を push する。Q-J・Q-K の決定が在れば、12.5.3 と 6 章へ反映する。

### 2026-12-31 追記（指示 bb-5z9lcy。上の bb-81wwkt の 2 つの節より新しい状態）

- 指示: Board 経由（送り主 sam-http）の `bb-5z9lcy`。Q-J・Q-K の技術案と #106 への型の引渡しを 12 章に明記し、通常の ff push で PR #172 を更新する。push は、この指示で確認済み。
- 実施: `docs/specs/npm-credential-registration.md` の 12.5.3 と 12.11 の Q-J・Q-K だけを直した。`kind` は `"private-registry"`（製品名なし）。`completed` の `target` は正規化済みの registry の URL で、対象の内容としてだけ使う（保存のキーと lookup に使わない。ADR 0001）。provider が期限を返さない時は `expiresAt: null` で、意味は期限不明（無期限の保証では無い）。npmjs の GAT の期限必須は変えていない。#106（PR #170）へ渡す型は 12.5.3 の `PrivateRegistryCredentials` と明記した。
- 変えていない物: 6 章、PR #170 の本文、ADR、製品・試験の code、PR #172 の他の文書。
- 未決のまま: Q-E・Q-F・Q-H・Q-I（版が不明の時・Web が無効の時の設定の選択など）、6 章と PR #170 の 3.4 の本文へ反映する時期。
- 未検証のまま: 実の registry での動作のすべて（12.11 の未確認）。
- 検証: `git diff --check` の通過と差分の読み戻しだけ。試験は無い。
- push: この追記を含む commit を、通常の ff push で `docs/101-npm-private-registry-spec` へ送る。この文書は push の前に書いているので、push の結果はここに無い。結果は Board への最終報告に在る。
- 再開の手順: `git fetch origin` の後、`git rev-list --left-right --count @{u}...HEAD` が `0 0` なら push 済み。`gh pr view 172 --json headRefOid,isDraft,state` で PR の head と draft を確かめる。merge・close はしない。未決の決定が在れば 12 章へ反映する。

## 2026-12-31 追記: 指示 bb-qkrhdk（PR #172 の正式レビュー対応。上のどの節よりも新しい状態）

担当は SB-101-npm-registration-spec。worktree は `repo/sb-101-npm-registration-spec`、local の枝は `docs/101-npm-registration-spec-review-local`（基点は PR #172 の head `d30f09cc6feeee2081ee3d6d66cd6e237f092918`）。

### 実施内容

- 確定事項（npmjs と Private Registry の区分、設定で指定、マシン上の情報・`.npmrc`・env・CLI の不使用、Token の手入力の禁止、既存の登録の入口と共通 I/F、Private Registry の URL の入力）と、仕様、PR #184 の head `89c60b0`、固定候補 `45e28026`、#104 の試験 `2726b50` を照合した。
- サブエージェントは 2 本。①（仕様と ADR・Issue）は照合の結果を返さずに終わったので、親が ADR 0002（PR #170 の head `ee1087ee`）、Issue #101・#49 の本文、仕様を直接読んで行った。②（試験・実装）は結果を返し、未確認とされた点（begin の分岐、初期欄の型の既定、試験 file の同一）は親が原文で確かめた。
- 仕様 `docs/specs/npm-credential-registration.md` に、注記を 7 か所足した。既存の本文は消していない。未合意の値は決めていない。
  1. 1.2: 「npmjs.com 以外の registry」は初版（区分 npmjs）の範囲である事。
  2. 4 章: 宣言・欄なし・接続先の固定は区分 npmjs の形で、PR #184 の manifest とは違う事。
  3. 12.1: 「1〜11 章が優先」は候補についての物で、ADR 0002 の決定は承認を待たない事。
  4. 12.7: 実装の `reason` の候補の値と、表の `otp_unsupported` との差（選択肢 3 つ。未合意）。
  5. 12.11 Q-H: 実装と試験は 3 つの版の完全一致だけで作っている事（未合意）。
  6. 12.13: 非 loopback の http の拒否と、URL の長さの上限 2048（選択肢 3 つ。未合意）。
  7. 12.14: 区分 npmjs で URL が空で無い時、実装は `bad_request` で断る事（Sam の技術判断。本人の決定では無い）。

### 確認できた事実

- PR #172: OPEN、draft、head `d30f09cc`、base `integration/80-09-npm-registration`、Development の紐付けは #101 の 1 件、reviewDecision は空。
- `89c60b0` と `45e28026` の間で、`packages/commands/src` と `.manifest` の差は無い。#104 の試験 5 file は `45e28026` と `2726b50` で同じ blob である。
- `toolconfig.schema.json` の初期欄の型は、`89c60b0` が text・password、`45e28026` が text・password・select で、既定はどちらも text である。
- `packages/commands/src/npm` と manifest に、`process.env`・`child_process`・hostname の使用は無い（②の grep。該当はコメントの 1 行だけ）。初期の画面と追加入力に token の欄は無い。

### 変更ファイル

- `docs/specs/npm-credential-registration.md`（注記 7 か所）
- `docs/handoff-101-npm-credential-spec.md`（この節）

### 検証と未実施

- 実施: `git diff --stat` と差分の読み戻し。
- 未実施: commit、push、PR・Issue への書込み、build・test、実の registry への要求。Issue #80・#104・#106 のコメントの本文は読んでいない。保存の層が `target` を保存のキーに使わない事は確かめていない。

### 残作業と阻害要因

- 変更は未 commit である。commit と push は指示を待つ。
- 未合意のまま: `reason` の値（12.7）、Q-E、Q-F、Q-H、Q-I、Q-J、Q-K、Q-B、Q-C、非 loopback の http、URL の長さの上限、区分 npmjs で URL が在る時の扱いの書き方。
- ADR 0002 は PR #170 に在り、未 merge である。仕様の注記はこの ADR を参照している。

### 再開の手順

1. `cd repo/sb-101-npm-registration-spec && git status --short && git diff` で注記の 7 か所を確かめる。
2. Board の判断を受けて、commit（docs だけ）と PR #172 の枝 `docs/101-npm-private-registry-spec` への push を行う。取り消す時は `git checkout -- docs/`。
3. 未合意の点が決まったら、該当の注記を本文へ反映する。

## 2026-12-31 追記: 指示 bb-8z6xq0（12 章を 1 つの候補へ整理。上のどの節よりも新しい状態）

担当は SB-101-npm-registration-spec。worktree は `repo/sb-101-npm-registration-spec`、local の枝は `docs/101-npm-registration-spec-review-local`（基点は PR #172 の head `d30f09cc6feeee2081ee3d6d66cd6e237f092918`）。上の `bb-qkrhdk` の節の「未 commit」「commit と push は指示を待つ」は古い状態である。

### 実施内容

- 仕様 `docs/specs/npm-credential-registration.md` に 12.0（現行の読み方）を足した。12.0.1 既決、12.0.2 既存実装との対応、12.0.3 未合意、12.0.4 履歴として読む記述、の 4 つである。
- `bb-qkrhdk` の注記 7 か所は、12.0 と本文へ統合した。12.1 の注記は消し、12.7・12.13・12.14 の注記は「現在の技術的挙動」へ書き改め、Q-H は本文にした。1.2 と 4 章の注記は残し、履歴である事を足した。
- 12.3 の P2・P3、12.4、12.5、12.8 を、3 つの版（6.11.6・7.0.0・7.2.1）の完全一致だけの記述にした。6 系・7 系の全体への対応は謳っていない。
- 12.7 に 2FA の `reason` の照合を書いた。製品を変えない条件の候補は `issue_failed` である。決定では無い。
- 12.11 の Q-E に、opaque のまま扱い復号・平文の取出しをしない技術方針を書いた。Q-F は、この作業に要らないので保留にした。
- 明示の設定、方式の選択、解除・失効、個別の製品名の設定は足していない。

### 確認できた事実

- 既存の公開の `reason`（`register.ts` @ `89c60b0`）: 222 行が `otp_unsupported`、220・422 行が `otp_failed`。
- `packages/commands/tests/npm-register.test.js` @ `45e28026`: 12 行の `REASONS` は 9 語、89 行が 9 語に限り、394 行が `otp_failed`、412 行が `otp_unsupported`。区分 Private Registry の試験は `reason` の値を期待値にしていない。
- 保存: `credential-key.md`（`origin/develop`）は `put(scope, command_name, credentials)`・`get(scope, command_name)`。`origin/integration/80-09-npm-registration` の `credential.rs` は `put` が 97 行、`get` が 118 行（`scope`・`command_name`）。
- 禁止の経路の grep（親が再実行。`89c60b0` と `45e28026` の `packages/commands/src/npm` と manifest）: `process.env`・`child_process`・hostname・`.npmrc` の使用は無い。該当は `npm.ts` の `node:fs` の import と `package.json` の読取り（5・39 行）と、`register.ts` のコメント 1 行だけである。
- ADR 0001 と docs に「F6」の語は無い。指示の「F6」は機能 6（credential manager）と読んだ。

### 変更ファイル

- `docs/specs/npm-credential-registration.md`
- `docs/handoff-101-npm-credential-spec.md`（この節と、上の `bb-qkrhdk` の節）

### 検証と未実施

- 実施: `git diff --check`、差分の読み戻し。
- 未実施: build・test、実の registry への要求、製品・試験・ADR の変更、merge。Issue #80・#104・#106 のコメントの本文は読んでいない。同じ接続元で 2 つの区分を登録した時の挙動は、試験で確かめていない。

### 残作業と阻害要因

- この節を含む docs の commit を、PR #172 の枝 `docs/101-npm-private-registry-spec` へ通常の FF push で出す。push の成否は、`git rev-parse HEAD` と `git rev-parse origin/docs/101-npm-private-registry-spec` の一致で確かめる。一致しない時は、push は済んでいない。
- 未合意は、仕様の 12.0.3 に在る。

### 再開の手順

1. `cd repo/sb-101-npm-registration-spec && git fetch origin && git status --short --branch && git log --oneline -3`。
2. `git rev-parse HEAD origin/docs/101-npm-private-registry-spec` が違う時は、remote の head が `d30f09cc` のままである事を確かめてから `git push origin HEAD:docs/101-npm-private-registry-spec`（force は使わない）。remote が進んでいる時は止めて、Board へ報告する。
3. 未合意の点が決まったら、12.0.3 から 12.0.1 か 12.0.2 へ移し、該当の節の本文を直す。

## 2026-12-31 追記: 指示 bb-8z6xq0 の push と報告（上のどの節よりも新しい状態）

- 上の節の「残作業: push を出す」は古い状態である。commit `917824a1ba8f95a52e25a5781f295e7b75100e30`（親は `d30f09cc6feeee2081ee3d6d66cd6e237f092918`）を、PR #172 の枝 `docs/101-npm-private-registry-spec` へ force 無しで push した（`d30f09c..917824a`）。push の後、local の HEAD と remote の枝が同じ SHA である事を確かめた。
- push の後の PR #172: OPEN、draft、base `integration/80-09-npm-registration`、Development は #101 の 1 件、reviewDecision は空、mergeable は UNKNOWN（push の直後の値。再確認していない）、files 10。
- Board へ `bb-8z6xq0` の結果を返信した（固定 SHA、diff、Development、残る判断 2 点）。
- この追記は `917824a` の後の commit で、docs のこの file だけを変える。この commit の push の成否は、`git rev-parse HEAD origin/docs/101-npm-private-registry-spec` の一致で確かめる。
- 未実施: build・test、実の registry への要求、製品・試験・ADR の変更、merge。Issue #80・#104・#106 のコメントの本文は読んでいない。
- 残る判断（Board へ報告済み。回答はまだ無い）: (1) 同じ接続元で区分 npmjs と区分 Private Registry の両方を登録すると、保存のキーが同じ `(scope, npm)` になる事の扱い（文書の読みで、試験では確かめていない）。(2) 6.x の legacy の token を opaque として保存して良いかの本人の確認。
- 再開の手順: `git fetch origin && git status --short --branch && git log --oneline -3` で状態を確かめ、Board の回答を受けて、仕様の 12.0.3 の該当の項目を 12.0.1 か 12.0.2 へ移す。

## 2026-12-31 追記: 指示 bb-kwumba（併存の既決・再登録の現行挙動・legacy token の技術方針。上のどの節よりも新しい状態）

担当は SB-101-npm-registration-spec。worktree は `repo/sb-101-npm-registration-spec`、local の枝は `docs/101-npm-registration-spec-review-local`、PR #172 の枝は `docs/101-npm-private-registry-spec`。この節を書く前の PR の head は `087ec6d` である。

### 実施内容

- 仕様 `docs/specs/npm-credential-registration.md` の 12.0 と 12.11 の Q-E を直した。
  1. 12.0.1 の K7 に「同じ接続元と同じ `npm` で、2 つの資格情報は併存しない」を足した（既決。ADR 0001。指示 `bb-kwumba`、送り主 sam-http）。
  2. 12.0.2 の「保存の帰結」を、「併存（既決）」と「再登録（共通側の現行の挙動）」に置き換えた。再登録の機能は足していない。
  3. 12.0.3 の未合意から、併存と、legacy の token の本人の確認の 2 点を外した。解除と失効（revoke）は 1 行にまとめ、別の未決のまま残した。
  4. Q-E を、opaque のまま共通の保管へ渡す技術方針（`bb-kwumba` で「技術方針で良い」。本人の決定・ADR では無い）に直し、発行元・リスク・範囲（3 つの版だけ、実の provider は未確認）を書いた。
- PR #172 の本文を、12.0 の区分に合わせて書き直した（この節と同じ作業で `gh pr edit` を行う。成否は下の再開の手順 1 で確かめる）。

### 確認できた事実（base の枝 `origin/integration/80-09-npm-registration` の原文の読取り。SHA は仕様の 12.0.2 に在る）

- `packages/superbash/src/mcp/registration.rs` の `apply`: 保存の材料 `StoreJob` を返すのは `Step::Completed` の分岐だけである（862〜885 行）。走行中の取消・期限切れと、`password` 型の値を `credentials` に入れた応答では返さない。`Step::Failed` と error は保存へ進まない（806 行〜）。`cancel` は 946〜955 行。
- `packages/superbash/src/credential.rs` の `store_project`: 一時 file を書いてから `rename` で置き換え、失敗の時は一時 file を消す（143〜182 行）。
- `register_v12_internal_tests.rs` に、取消の後に `put` が呼ばれない事を見る試験が在る（449 行〜）。

### 変更ファイル

- `docs/specs/npm-credential-registration.md`
- `docs/handoff-101-npm-credential-spec.md`（この節）

### 検証と未実施

- 実施: `git diff --check`、差分の読み戻し、旧い表現（「本人の確認は、まだ無い」「保存の帰結」）が残っていない事の grep。
- 未実施: build・test（共通側の上の試験も実行していない）、実の registry への要求、製品・試験の変更、draft の解除、merge。区分 Private Registry を通した再登録の試験は、読んだ範囲に無い。リスクの項の「password が復元され得るか」は推測で、確かめていない。

### 残作業と阻害要因

- 未合意のまま: Q-H、Q-I（12.6）、解除と失効（Q-F）、製品名、2FA の `reason` の 5.8 への反映、非 loopback の http と 2048 文字の上限、Q-J の反映の時期、Q-K、Q-B、Q-C。
- ADR 0002 は PR #170 に在り、未 merge である。

### 再開の手順

1. `cd repo/sb-101-npm-registration-spec && git fetch origin && git rev-parse HEAD origin/docs/101-npm-private-registry-spec` で、2 つが同じである事（この節を含む commit が push 済みである事）を確かめる。違う時は、push は済んでいない。`gh pr view 172 -R agent-hand/superbash --json headRefOid,body` で head と本文を確かめる。
2. 未合意の点が決まったら、12.0.3 から外し、該当の節の本文へ反映する。
3. 取り消す時は、revert の commit を足して通常の push を行う（force push はしない）。

## 2026-12-31 追記: 指示 bb-2y2f71（Sam の最終レビュー。12.0.2 の範囲の承認への最小整合。上のどの節よりも新しい状態）

担当は SB-101-npm-registration-spec。worktree は `repo/sb-101-npm-registration-spec`、local の枝は `docs/101-npm-registration-spec-review-local`、push 先は PR #172 の枝 `docs/101-npm-private-registry-spec`。この節を含む commit の親は `41bab521e197ff6a9fe5625662390988b73f39dd` である。

### 実施内容

- 指示 `bb-2y2f71`（送り主 sam-http）の内容: `41bab52` の技術候補を Sam が承認した。固定した物は、既存の登録の入口、`registryType`・`registry`、3 つの版の完全一致だけ、server の発行した opaque な token、型（`kind: "private-registry"`・`registry`・`token`・`expiresAt: null`。期限不明で、無期限の保証では無い）。区分 Private Registry の 2FA の `issue_failed`、非 loopback の http の拒否（https と loopback の fixture だけが例外）、2048 文字の上限は、現行の技術条件として維持する。旧 Q-J・Q-K は上の型で確定した。Q-H・Q-I・Q-F・他の追加の設定は今回の対象外で未決、製品名は公開しない。#106 への固定の型の連携は Sam が行う。
- 仕様 `docs/specs/npm-credential-registration.md` を、28 か所の置換えで「12.0.2 の範囲は Sam の承認済み、実の provider は未検証」へ合わせた。対象は、冒頭の改訂の注記、12 章の見出しと状態、12.0・12.0.2・12.0.3・12.0.4、12.1、12.5.3、12.7、12.8、12.11（Q-H・Q-J・Q-K）、12.13 である。
- 本人の決定・ADR（12.0.1）と、Sam の技術決定（12.0.2）は分けたままである。仕様の項目は足していない。
- 12.1 より後の節に残る「候補」「技術案」「未合意」の語は書き換えず、12.0.4 に「指示 `bb-2y2f71` より前の記録」と書いた。
- PR #172 の本文を、この状態に合わせて書き直す（`gh pr edit`。成否は下の再開の手順 1 で確かめる）。

### 確認できた事実

- 編集の前: local の HEAD と `origin/docs/101-npm-private-registry-spec` はどちらも `41bab52`。PR #172 は OPEN、draft、base `integration/80-09-npm-registration`、mergeable は MERGEABLE。
- 編集の後: `git diff --check` は 0、変更は仕様の 1 file（29 insertions、25 deletions）。12 章の旧い見出しへの参照は `docs/` に無い。

### 変更ファイル

- `docs/specs/npm-credential-registration.md`
- `docs/handoff-101-npm-credential-spec.md`（この節）

### 検証と未実施

- 実施: `git diff --check`、差分の読み戻し、「未承認」「レビューを受けていない」が 12 章に残っていない事の grep。
- 未実施: build・test、実の registry への要求、製品・試験・ADR の変更、draft の解除、merge。実の provider での動作は 1 件も確かめていない。

### 残作業と阻害要因

- #101 の作業は、この push と報告で終了である（指示 `bb-2y2f71`）。
- 未決のまま（今回の対象外）: Q-H、Q-I（12.6）、解除と失効（Q-F）、他の追加の設定、5.8 に無い 4 語を 5.8 へ足すか、型を 6 章と PR #170 の本文へ反映する時期、Q-B、Q-C。
- ADR 0002 は PR #170 に在り、未 merge である。PR #172 の merge と draft の解除は、この担当は行わない。

### 再開の手順

1. `cd repo/sb-101-npm-registration-spec && git fetch origin && git rev-parse HEAD origin/docs/101-npm-private-registry-spec` で、2 つが同じである事（この節を含む commit が push 済みである事）を確かめる。違う時は、push は済んでいない。`gh pr view 172 -R agent-hand/superbash --json headRefOid,body` で head と本文を確かめる。
2. 未決の点が決まったら、12.0.3 から外し、該当の節の本文へ反映する。
3. 取り消す時は、revert の commit を足して通常の push を行う（force push はしない）。
