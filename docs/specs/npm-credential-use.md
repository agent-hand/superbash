# npm 既存 publish コマンドの登録済み資格情報の利用（#106）

- 対象: Issue [#106](https://github.com/agent-hand/superbash/issues/106)。実装は #111、独立試験は #108（#111 の本文の記載）
- 基点: develop `585d29a`、branch `docs/106-npm-use-spec`（第 3 版まで）。第 4 版の基点は統合枝 `integration/80-12-3-npm-use` の `d4aadb6`、branch は `docs/106-npm-use-t4-credential-key` である。2 章の【現行】の `file:行` は `585d29a` の物のままで、第 4 版では読み直していない
- 状態: 第 4 版（Board の指示 `bb-jl9bgm`、送り主 sam-http）。ADR 0001 と `docs/specs/credential-key.md` 第 3 版（どちらも commit `0b8ae795` の物）を優先して、保存のキー・対象の解決・接続を通す試験の記述を改めた（10 章）。第 3 版と #111 の実装・#108 の独立試験との対応は 11 章に書いた。Sam のレビュー（Board の指示 `bb-87btgt`、送り主 sam-http）を受けて、葉の宣言と K-08b の記述を直した（10.3）。再レビュー（指示 `bb-nao5l7`）で `SUPERBASH_PROJECT_STATE` の説明を直した。レビューの状態: 承認済み。Sam が commit `fa829c0` の本文を再レビューして承認した（Board の指示 `bb-ruwa4f`、送り主 sam-http）。その後に変えたのは、この行と 8 章の E4 の行のレビューの状態だけで、仕様の内容は変えていない。10.2 の末尾と 10.3 の「Sam のレビューを受けていない」は、承認の前に書いた記述である。既存の他の registry の routing（3.7、10.2）は、全体の残件として未決のままである
- 第 3 版までの状態: Sam のレビューの判断（Board の指示 `bb-ih28tb` と `bb-hqwhzq` の中継。`bb-hqwhzq` の対象は PR #120 の head `1ea2e36` の本文）を【決定】として反映した。反映した後の本文は Sam のレビューを受けていない。個別の仕様として決めた所と、共通の検討・実 Host の受入へ分けた所は、7 章と 9 章で分ける
- 範囲: 既存の `npm publish` の葉が、共通管理の登録済み資格情報を実行の時に受け取って使う接合だけ。登録と Token の発行（#101・#49）、共通側の保管と受渡しの実装（#89）、新しい CI の機構は含めない
- この作業では製品 code・試験 code を変えていない。実の registry・実の秘密・実の認可は使っていない。6 章の試験はどれも未実施である

## 0. 記述の区分

| 印 | 意味 |
|---|---|
| 【現行】 | 基点 `585d29a` の code・試験を読んで確かめた事（`file:行`） |
| 【確定】 | #89 の文書が【確定】と書いている事。出所は #89 の 10 章の記載である |
| 【#101】 | #101 の文書に書かれている事。その文書の中の印（【提案】・【決定】など）を併記する |
| 【公式】 | #101 の 2.2 の照合（O-1〜O-7）の引用。この作業では原文を取り直していない。実動は確かめていない |
| 【決定】 | Sam のレビューの判断（Board の指示 `bb-ih28tb`・`bb-hqwhzq`）。指示の文に無い細部は足していない |
| 【共通】 | 個別の仕様（この文書）では決めず、共通の検討（#96 など）へ分けた事 |
| 【受入】 | 実の registry・実 Host でしか確かめられず、受入へ分けた事。この文書と #111・#108 の合成の試験では確かめない |
| 【提案】 | この文書が出す案（未承認） |
| 【未確定】 | 根拠が足りず、この文書が決めない事（第 3 版では【共通】・【受入】へ分けた。9 章） |
| 【ADR】 | ADR 0001（D1〜D4）と `docs/specs/credential-key.md` 第 3 版に書かれている事（commit `0b8ae795` の物）。この文書の他の印の記述と食い違う時は、こちらを優先する（第 4 版） |
| 【撤回】 | 第 3 版までの記述のうち、ADR 0001 と矛盾するので第 4 版で取り下げた事 |

印の無い文は説明である。

## 1. 参照した物

- #89: `docs/specs/credential-interface.md`（基点 `585d29a` の物）。5.9（実行時の受渡し）、5.10（失敗時の結果）、6 章（責務の境界）、P-2・P-11・P-12・P-13・P-23・P-27、U-6・U-10、T-31〜T-42・T-57
- #101: `docs/specs/npm-credential-registration.md`（`origin/develop` `7e0cb4f` の物。PR #114 の head `60a0a08` の同じ file と差分が無い。この branch の基点 `585d29a` には無い）。5.3、6 章、7 章、9 章（N-11〜N-13・N-15）、2.2（O-1〜O-7）
- #101 の承認の状態: 9 章の【決定】は Board の指示 `bb-4v8ejq` による（#101 の記載）。#101 の冒頭は、Sam が `7ff2877` の本文をレビューし、登録の流れと typed credential の、合成での実装の範囲を承認した事と、決定を反映した後の本文は Sam のレビューを受けていない事を書く。この文書は #101 の【提案】を未確定として扱い、変わった時はそれに従う（U-9）
- Issue #106・#111 の本文（2026-12-31 に `gh issue view` で読んだ）
- Issue #105・#107・#96・#108 の本文（2026-12-31 に `gh issue view` で読んだ。各の先頭の 1600 字まで。#105・#107 の仕様書は読んでいない）
- npm docs の `requiring-2fa-for-package-publishing-and-settings-modification`（表示の最終編集 2026-08-03）と `about-access-tokens`（同 2026-09-10）。2026-12-31 に取得した（3.9 の照合）
- code: `packages/commands/src/npm/lib/npm.ts`、`packages/commands/src/lib/{runtime,secrets,stdin,proc,errors}.ts`、`packages/commands/tests/publish.test.js`、`packages/commands/tests/helpers/publish.js`、`packages/superbash/src/mcp/{exec,server}.rs`、`packages/superbash/src/sandbox.rs`

### 1.1 第 4 版で読んだ物（2026-12-31）

- ADR 0001 `docs/adr/0001-credential-connection-source-key.md`（commit `0b8ae795` の物。全 111 行）と `docs/specs/credential-key.md` 第 3 版（同じ commit の物。全 291 行。各行は 420 文字で切って読んだ）。どちらも、この branch の基点（統合枝 `d4aadb6`）の tree には無い。
- #111 の実装: PR #133（`feat/111-npm-use`、head `c6797c4`。読んだ時点で OPEN）。`packages/commands/src/npm/lib/credential.ts`（全 162 行）、`npm.ts` の 89〜194 行（各行は 240 文字まで）、統合枝 `d4aadb6` との差分の file の一覧、語の検索の結果。
- #108 の独立試験: PR #127（`test/108-npm-use`、head `6043a41`。読んだ時点で OPEN）。`packages/commands/tests/npm-credential-use.test.js` の題の一覧、1〜60 行、374〜392 行、語の検索の結果。試験の本体の全文は読んでいない。試験は実行しておらず、合否は確かめていない。
- PR #120（第 3 版。head `242ce85`）は統合枝へ merge 済みである（2026-12-30T20:52:18Z）。
- #105 の第 4 版（`cfcae94` の `docs/specs/github-credential-use.md` の 10.2・12 章）と #107 の第 4 版（`f85629e` の `docs/specs/gitea-credential-use.md` の 9 章）。対応表の形を合わせる為に読んだ。

## 2. 現行のコマンドの棚卸し（E1）

### 2.1 対象のコマンドと契約【現行】

npm の既存の操作は `npm publish` の 1 つである（#101 3 章・7.2 の記載。実装は `npm.ts` の `publishPackage`）。

| 項目 | 内容 | 根拠 |
|---|---|---|
| 対象 `<target>` | dir、または tarball（`.tgz`・`.tar.gz`）の path。cwd から絶対 path にする。他は使い方の誤り | `npm.ts:24-35` |
| package の名前・版 | 引数に無い。dir は `package.json`、tarball は `tar -xzOf … package/package.json` で読む。読めない時は null | `npm.ts:37-47` |
| `--registry` | 任意。無ければ npm 自身の設定のまま | `npm.ts:2`、`npm.ts:112` |
| `--tag` | 任意。`^[A-Za-z0-9][A-Za-z0-9._-]*$` | `npm.ts:13`、`npm.ts:19` |
| `--access` | 任意。`public` か `restricted` | `npm.ts:12`、`npm.ts:20` |
| `--dry-run` | 任意 | `npm.ts:117` |
| 起動する外部 process | `npm ping`（到達の確かめ。registry がある時は `--registry`、`--fetch-retries=0`、`--fetch-timeout=10000`、process の上限は 15 秒。`npm.ts:15-16`）と `npm publish <abs> [--registry R] --json [--@scope:registry=R] [--tag] [--access] [--dry-run]`。どちらも引数の配列で起動する | `npm.ts:72-77`、`npm.ts:111-117`、`npm.ts:144` |
| ping の省略 | `--registry` が無く、`name` が `@` で始まるか `publishConfig.registry` が文字列の時は ping を省く（`pingSkipped`） | `npm.ts:137-143` |
| `publishConfig.registry` | `--registry` と食い違う時は終了 code 1 で、npm を起動しない | `npm.ts:105-109`、`publish.test.js:360-367` |
| npm の stdin | 渡さない（`input` が無い時は `ignore`）。既定の上限は 9 分 | `proc.ts:33-37` |
| 成功の結果 | 終了 code 0、stdout に JSON `{ok:true, registry, target, targetKind, name, version, tag, access, dryRun, pingSkipped}` | `npm.ts:123-137`、`npm.ts:150-153` |
| 失敗の結果 | publish の失敗は終了 code 1、`{ok:false, …, error}`。`error` は「npm publish が失敗: 理由」と、npm の出力の先頭の数行を伏せた物。registry に届かない時も終了 code 1 で、`error` は「registry に届かない…publish は走らせていない」で始まる別の文である。`publishConfig.registry` の食い違いは `FailError` である | `npm.ts:145-149`、`npm.ts:81-85`、`npm.ts:142`、`npm.ts:108` |
| 終了 code | 使い方の誤りは `EXIT.USAGE`、npm が PATH に無い時は 4、publish の失敗は 1 | `errors.ts:3-29`、`publish.test.js:355-358`、`publish.test.js:385` |

### 2.2 資格情報の参照【現行】

- 葉は Token を読まない。認証は host の npm の設定（`npm login`）をそのまま使う（`npm.ts:3`）。
- 葉は stdin を読まない（`npm.ts` に `readStdinText` の呼出しは無い。`readStdinText` は `stdin.ts:7` にあり、端末からの入力を断り、上限は 64 KiB である）。
- manifest の npm の葉（`toolconfig.json:309-366`）に、`targetBinding`・`credentialRef` の宣言は無い（file 全体の grep で 0 件）。説明は「host の npm の設定（npm login）を使う」である（`toolconfig.json:311`）。終了 code の宣言は 0・1・2（使い方の誤り）・4（host の設定の誤り・npm が無い）である（`toolconfig.json:358-363`）。
- 葉は、受けた env をそのまま npm へ渡す（`npm.ts:76`、`npm.ts:144` の `env`）。葉は、host の `~/.npmrc` も env の `NPM_TOKEN` も読まない。npm がそれらをどう読むかは npm の動作で、この作業では確かめていない。

### 2.3 出力と秘密【現行】

- 葉の出力は redactor を通る。stderr は `redact`、結果の JSON は値の文字列の葉ごとに `redactDeep` を通す（`runtime.ts:7-15`）。
- 伏せる値は、名前が `TOKEN|PASSWORD|PASSWD|SECRET|CREDENTIAL|AUTH` に当たる env の値（`secrets.ts:10`、`secrets.ts:22-28`）と、`addSecret` で実行の時に足した値（`secrets.ts:33-35`、`runtime.ts:8`）である。env の値は、長さが 8 以上で、`true`・`false`・`null`・`undefined`・数字だけの物で無い時だけ伏せる（`secrets.ts:8`、`secrets.ts:25`）。足した値は、長さが 4 以上の時だけ伏せる（`secrets.ts:33-34`）。
- 形による伏せ: `_authToken=…`・`_auth=…`・`_password=…`、`npm_` で始まる 20 字以上の英数字、`gh` の Token の形（`secrets.ts:15-16`）、`authorization` の `:` か `=` の後の `bearer`・`token`・`basic` に続く値（`secrets.ts:17`）、URL の中の認証情報（`secrets.ts:12-19`）。
- 既存の試験: npm の stderr に `_authToken=<合成の値>` と env の秘密が混ざる失敗で、出力に値が出ない事（`publish.test.js:339-353`）。

### 2.4 共通側（Runner）の現状【現行】

- stdin を渡して葉を起こす経路は `run_scoped_stdin` で、呼んでいるのは登録画面の送信だけである（`exec.rs:319-339`、`server.rs:143-158`）。通常の実行は stdin に `None` を渡す（`exec.rs:313`）。
- background の起動（`start_background_scoped`）には stdin の引数が無い（`exec.rs:379`、`server.rs:223`）。#89 の U-6 と同じ観察である。
- `packages/superbash/src` の Rust の code に、`targetBinding`・`not_registered` の語は無い（2026-12-31 の grep）。実行の時に登録済みの値を `get` して stdin で渡す処理は、基点には無い。#89 の実装（#106 の本文は #96 と書く）に依存する。
- sandbox（`sandbox-exec` に渡す profile）は、file の書込みを拒み、4 つの `/dev` の path（`/dev/null`・`/dev/zero`・`/dev/dtracehelper`・`/dev/tty`）と方針の `write` の path の下だけ許す（`sandbox.rs:256-266`）。項の無い tool の `write` は、生成した package の dir、background の出力の dir、env の一時の dir、`/tmp`、`/var/tmp` である（`sandbox.rs:297-320`）。npm の葉が `$TMPDIR` の下に書けるかは、確かめていない（U-3）。

### 2.5 公式の利用条件（#101 の 2.2 の引用）

| 番号 | 【公式】書かれている事 | この文書への関係 |
|---|---|---|
| O-4 | package・scope の権限は `No access`・`Read-only`・`Read and write (publish and stage)`・`Read and write (stage only)`。organization の権限は package の publish の権限を与えない。Bypass 2FA は既定で false。期限は少なくとも 1 日先 | 3.9、3.10 |
| O-5 | package の publish の既定は「2FA、または bypass 2FA 付きの granular token」。`Require two-factor authentication and disallow tokens` の設定では、token で publish できない | 3.9、U-4 |
| O-6 | “write tokens limited to 90 days maximum” | 3.8 |
| O-7 | bypass-2FA の GAT による直接 publish は 2027-02-28 を目標に終わる予定。“Direct publishing with 2FA remains available”（時期の表記は出所で違う。#101 2.2） | 3.9、U-5 |

## 3. 接合の仕様（E2）

### 3.1 方針

- 【確定】実行の時、Server が管理キーを確定して `get` し、stdin の 1 行の JSON `{credentialRef, credentials}` で葉へ渡す（#89 5.9、P-27）。
- 【ADR】（第 4 版）上の「管理キー」は、接続元キー（HTTP ヘッダー `X-Superbash-Project` の値）と、トップレベルの command 名 `npm` の 2 つである（ADR 0001 D1〜D3）。#89 の `(scopeId, credentialRef, targetKey)` の 3 軸は、ADR 0001 の 4 章により本人合意として扱わない。stdin の形 `{credentialRef, credentials}` は変えない（credential-key.md 4.6）。10 章にまとめた。
- 【#89 の 5.9 の【提案】】未登録・scope の誤りの時は、対象の command を起こさない。別の接続・別の対象・host の既存認証へ fallback しない。秘密を argv・env に載せない。
- 【決定】登録済みの資格情報の利用は npmjs（`https://registry.npmjs.org/`）に限る。その資格情報を他の registry へ送らない。host の認証へ fallback しない（U-1）。
- 【提案】既存の `publishPackage` の処理（対象の解決、manifest の読取り、registry の食い違いの確かめ、ping、npm の起動、結果の形、redaction）は変えずに使う。足すのは、(1) stdin の読取りと検査、(2) npm へ Token を渡す一時の設定、(3) host の認証を npm に読ませない隔離、だけとする。この文書は新しい公開の引数も `targetArg` も足さない（U-2）。【ADR】（第 4 版）Server の対象の解決は要らない（3.3）。葉の宣言は 3.2 に書く。
- 【提案】葉は資格情報を保存しない。受け取った値は、その 1 回の実行の中だけで使う（#111 E1「個別保管なし」）。

### 3.2 manifest の宣言

- 【決定】（U-2）この文書は、新しい公開の引数も、manifest の `targetArg` も足さない。
- 【#101】`credentialRef` の値は、#101 の登録の宣言と同じ `npm` である（#101 の宣言の例。`origin/develop` `7e0cb4f` の 103 行。U-10）。
- 【ADR】（第 4 版）葉の宣言に `targetArg` は無い（ADR 0001 D3。U-2 の【決定】と同じ向きである）。credential-key.md 4.6 は、新しい manifest の I/F を作らず、既存の `register.credentialRef` と葉の `targetBinding.credentialRef` を「接続と資格情報の要否の宣言として、現時点では維持する」と書き、除く物を「`targetArg` による保存先の選択だけ」とする。`credentialRef` の値は、トップレベルの command 名と同じ `npm` である。この文書は宣言の形を新しく定めない。
- 【ADR】（Sam のレビュー、指示 `bb-87btgt`）既存の `npm publish` の葉に、宣言 `"targetBinding": {"credentialRef": "npm"}` を付ける。`targetArg` は書かない。これは、credential-key.md 4.6 が維持すると書く既存の宣言（接続と資格情報の要否の宣言）で、新しい manifest の I/F ではない。#105（GitHub）と #107（Gitea）の利用仕様の第 4 版も、`targetArg` の無い同じ形の宣言を書いている（統合枝の `docs/specs/github-credential-use.md`・`docs/specs/gitea-credential-use.md`）。
- 【ADR】宣言が在っても、Server の対象の解決は要らない（3.3）。Server は、接続元キーと `npm` で `get` し、stdin で葉へ渡すだけである（3.4）。
- 宣言の帰結: 未登録の実行は、葉を起こさずに `not_registered` で止まる（4.1）。既存の他の registry への publish への影響は 3.7 に書く。
- Server（MCP）から起こされた事は、既存の env `SUPERBASH_PROJECT_STATE` が在る事で識別する。値では判定しない。値が `missing`・`invalid` でも、env が在れば MCP の経路である（指示 `bb-nao5l7`。#107 の利用仕様の第 4 版の U-2 と同じである。env の名前は `packages/commands/src/lib/credentials.ts` の `PROJECT_STATE_ENV`）。
  - MCP の経路で、stdin の資格情報が足りない・不正の時は、必ず失敗にする（fail closed）。host の認証へ fallback しない。
  - env 自体が無い起動（直接の CLI）は、既存の処理（host の npm の設定を使う現行の動き。2 章）を維持する。
  - Server の側は、header が無い・型に合わない時に、葉を起こさない（4.1、K-22d）。
  - これは既存の共通の契約で、この文書は新しい契約として定めない。新しい env も足さない。
- 【現行】#111 の code（`c6797c4`）は、統合枝 `d4aadb6` との差分に `toolconfig.json` が無く、宣言を足していない（11 章）。宣言を足す変更は未実施である。`bb-87btgt` による修正は、この仕様書と引継ぎ文書だけで、実装と試験は変えていない。

### 3.3 対象の解決

【#101 7.3】Server は実行引数だけからは package の名前を得られない。

【決定】（U-2）`--credential-target` などの新しい公開の引数と `targetArg` は足さない。葉は、`package.json`・tarball から対象を読む既存の解析を持つ（2.1）。

【ADR】（第 4 版。ADR 0001 D1〜D3、credential-key.md 1.1・1.2・4.6）

- 保存と取得のキーは、接続元キー（HTTP ヘッダー `X-Superbash-Project` の値）と、トップレベルの command 名 `npm` の 2 つだけである。package の名前・scope・registry・権限は、キーに入れない。
- Server は対象のキーを作らない。Server が実行引数や `package.json` から対象を解決する処理は要らない。同じ接続元キーと `npm` に対する資格情報は一件で、複数から選ぶ仕様は無い（D3）。
- 対象（`targetType`・`targetName`）、権限（`permission`）、期限（`expiresAt`）は、資格情報の内容である。実行の対象と合うかは、葉が使う時に確かめる（3.5 の 3・5・6。使用時検証）。対象の一致を確かめる所は、葉のこの検査だけである。

【撤回】（第 3 版がここで #96 へ分けていた事）

- Server が `targetKey` を作る（#89 P-2・P-12）ための対象の解決。
- package 用の登録と scope 用の登録のどちらを使うかの決め方。

第 4 版でも変わらない条件:

- 【#101 7.1・5.3】対象の文字列は、登録の時に選んだ物と同じ、package の名前（`name`・`@scope/name`）か `@scope` で、#101 5.3 の登録の検査と同じ形だけを受ける。正規化はしない。【決定】（U-9）#101 の固定の target を根拠とし、#101 が決めていない所を、この文書の新しい定義で埋めない。
- 【#89 6 章】葉は保存のキーを作らず、保存先も知らない（キーの形は上の【ADR】による）。
- 【ADR】同じ接続元キーと `npm` の資格情報は一件なので、Server の側に、別の対象の登録を探す処理は無い。葉は、受けた資格情報の対象が package と合わない時は断り（3.5 の 6）、host の認証へ fallback しない（U-1）。

### 3.4 実行時の受渡し（Server から葉）

- 【確定】stdin は 1 行の JSON `{"credentialRef":"…","credentials":{…}}`（#89 P-27）。#89 5.9 の【提案】は、その後に改行 1 つを置く。
- 【#101 6 章】`credentials` の型（【決定】U-9: #101 の固定の credential の型を根拠とする。#101 が決めていない所を、この文書の新しい定義で埋めない。#101 が変わった時はそれに従う）:

```ts
type NpmCredentials = {
  kind: "granular";
  registry: "https://registry.npmjs.org/";
  token: string;
  targetType: "package" | "scope";
  targetName: string;
  permission: "read-write";
  expiresInDays: number;
  expiresAt: string;
};
```

- 【#89 5.9 の【提案】】葉の起動の argv の形は変えない。`SUPERBASH_CREDENTIAL_ROOT` を葉へ渡さない。scope dir を sandbox の `write` に足さない。background の実行でも同じ JSON を渡す（現行に経路が無い。U-6）。

### 3.5 葉の検査【提案】

葉は、既存の `readStdinText`（`stdin.ts:7`）で stdin を読み、次の順で確かめる。どれかに通らない時は、`npm ping` も `npm publish` も起動しない。

1. `token` を読めた時点で、他の出力より先に `addSecret(token)` を呼ぶ（`runtime.ts:8`）。
2. stdin が 1 行の JSON の object で、`credentialRef` が manifest の宣言と同じ。`credentials` が object。
3. `kind` が `granular`、`registry` が `https://registry.npmjs.org/`、`token` が空で無い文字列、`targetType` が `package` か `scope`、`targetName` が文字列、`permission` が `read-write`、`expiresAt` が日時として読める文字列。
4. 【撤回】（第 4 版）第 3 版は「`targetName` が、Server が対象キーの確定に使った対象の文字列と同じ」事の確かめを #96 へ分けていた。Server は対象のキーを作らない（3.3）ので、この確かめは無い。番号は、他の節からの参照を保つ為に残す。
5. 期限（3.8）。
6. 対象と package の一致: manifest の `name` が、`targetType: package` なら `targetName` と同じ、`scope` なら `targetName + "/"` で始まる（#101 7.3 (3)）。manifest を読めず `name` が null の時（`npm.ts:37-47`）は、一致を確かめられないので断る。
7. registry（3.7）。

上限を超える stdin と端末からの入力は、現行の `readStdinText` のとおり使い方の誤りになる（`stdin.ts:8`、`stdin.ts:14`）。

### 3.6 葉から npm CLI への受渡し（安全の条件。合成の実証は #111。U-3）

【決定】（U-3）この文書は安全の条件を書く。既存の npm の設定の優先・隔離・一時 file の消去は、#111 が合成の fixture で実証する（`bb-ih28tb` の判断は、npm の公式の source との照合も挙げる）。どれも未実施である。実証できない条件が残る時は、下の手段を採らない。

安全の条件:

- S-1 Token を、npm の argv、葉が Server から受けた env の写し、host の `~/.npmrc`、package の dir に載せない・書かない。
- S-2 Token を npm へ渡す設定は、実行ごとの一時の置き場（所有者だけが読める）に限る。内容は、固定の registry に対する `_authToken` の 1 項目だけである。
- S-3 一時の置き場は、成功・失敗・時間切れ・起動の誤りのどの終わり方でも消す。
- S-4 隔離: npm が、host の既存の設定から認証を読まない。対象は、利用者・global の設定 file、`NPM_TOKEN`・`NODE_AUTH_TOKEN`、`npm_config_` で始まる（大小を区別しない）名前の env のうち認証・設定 file・registry を指す物である。
- S-5 既存の npm の設定の優先: package の dir の `.npmrc` などの既存の設定が同じ registry の `_authToken` を持つ時に、渡した Token と別の認証で publish が走らない。
- S-6 `npm ping` には Token を渡さない（S-4 の隔離だけを行い、`_authToken` の無い設定で起動する）。

【提案】手段の案（#111 の合成の実証で固定する）: 一時の dir に npm の利用者設定の file を作り、`npm publish` に `--userconfig <その file の path>` を渡す（path は秘密で無い）。global の設定 file は、同じ一時の dir の空の file を指す。

#111 が合成で実証する点（未実施）: (a) sandbox の中で一時の置き場に書ける事（2.4）。(b) S-5 の npm の設定の優先の順（#101 N-12）。(c) S-4 で除く env の名前の一覧。(d) S-3 の消去。

### 3.7 registry（U-1）

- 【決定】登録済みの資格情報の利用は npmjs（`https://registry.npmjs.org/`）に限る。その資格情報を他の registry へ送らない。host の認証へ fallback しない（U-1）。
- 【決定】既存の他の registry への publish の機能は廃止しない。この文書と #111 は、その経路を削除しない・止めない。
- 【提案】登録済みの資格情報を使う実行では、葉は `--registry https://registry.npmjs.org/` を npm へ渡す（`credentials.registry` は 1 つに固定である。#101 6 章の【提案】）。scope 付きの package では、既存の `--@scope:registry=` も付ける（`npm.ts:114`）。Token を載せた設定（3.6）で、他の registry を指す npm を起動しない。
- 登録済みの資格情報を使う実行で、呼ぶ側の `--registry` が固定の registry と違う（既存の `sameRegistry` の比べ方。`npm.ts:49-52`）時、または `publishConfig.registry` が違う時は、その資格情報を使わない（上の【決定】）。葉は npm を起動せずに断る（終了 code 1、既存の失敗の形。4.2、K-08b・K-09）。host の認証へ切り替えない。
- `--registry` と `publishConfig.registry` の食い違いは、既存の確かめ（2.1）のまま断る。
- 登録済みの資格情報を使う実行では、葉が `--registry` を渡すので、`pingSkipped` は false になる（`npm.ts:137`）。
- 既存の経路への影響: 現行の葉は、`--registry` か `publishConfig.registry` で他の registry を指し、host の `npm login` に依って publish できる（2.1、2.2）。葉に `targetBinding` を付けると、Server は実行引数の意味を見ずに、未登録の実行を葉を起こす前に `not_registered` で止める（4.1）。そのままでは、他の registry への既存の publish も止まり、承認されていない廃止と同じ結果になる。
- 【共通】（routing。この文書は決めない）葉へ宣言を付ける事は決まっている（3.2）。残るのは、宣言を付けた後に、既存の他の registry への publish（host の `npm login` に依る経路）を残す手段だけである。初版の案 B（対象の指定が無い時は host の設定を使う）は、npmjs への publish で host の認証を使う道を残すので、上の【決定】の「fallback しない」と衝突し得る。案 C（他の registry を別の葉・別の `credentialRef` にする）も、この文書では決めない。【ADR】（第 4 版）credential-key.md 4.6 は、`credentialRef` の値をトップレベルの command 名と同じ値とし、任意の `credentialRef` で別の command の資格情報を参照しないと書く。案 C を検討する時は、この記述が前提になる。共通の検討で決まるまで、#111 は既存の経路を消す・止める変更を入れない。

### 3.8 期限

- 【#101 6 章】更新（refresh）はしない。期限の後は登録し直す。期限の失効を成功として扱わない（N-2 の【決定】）。#89 は、取得した資格情報の期限切れの扱いを図に無いとしている（U-10）。
- 【提案】葉は、`expiresAt` が実行の時刻以前の時、npm を起動せずに断る（結果の形は 4.2）。Server は `credentials` の中身の型を知らないので（#89 P-11、6 章）、この確かめは葉が行う。
- 【提案】期限の前でも、registry が Token を断る事はある（利用者による失効など）。その時は npm publish の失敗（4.2）で、再登録への切替えや host の認証への fallback はしない。
- 【決定】（U-11）時計のずれに対する新しい猶予は決めない。期限の確かめは、既存の期限の検査（`expiresAt` と実行の時刻の比べ）だけとし、余裕の時間を足さない。

### 3.9 2FA

- 【#101 7.2】登録は `bypass_2fa` を送らない（既定は false。O-4）。
- 【#101 7.3・公式】package の publish の既定は「2FA、または bypass 2FA 付きの granular token」である（O-5）。2FA を要る設定の package では、登録した GAT での publish に 2FA の要求が返り得る。登録の成功と publish の成功は別で、接合は未実証である（N-13）。
- 【公式】`Require two-factor authentication and disallow tokens` の package は、token で publish できない（O-5）。
- 【現行】葉は npm に stdin を渡さないので（2.1）、npm は OTP の入力を受け取れない。
- 【決定】（U-4）2FA の要求を成功にしない。2FA の要求で止まった実行は失敗として返す（4 章）。失敗を返せる事を、実の publish が成功した事として扱わない。OTP の中継と権限の拡大は足さない。Token の入力へ切り替えない（#89 5.10）。
- 公式の文書との照合（2026-12-31 に npm docs の 2 頁を取得し、#101 の既決と比べた。実動は確かめていない）:
  - `requiring-2fa-for-package-publishing-and-settings-modification`: “When **bypass 2FA is disabled**: The system will check account-level and package-level settings to determine if 2FA is required”。“When **Require two-factor authentication and disallow tokens** is selected at the package level, granular access tokens cannot be used regardless of their bypass 2FA setting”。既定の設定の説明は “maintainers may also create a granular access token with bypass 2FA enabled and use that for a non-interactive publish”。O-5 の引用と食い違わない。頁の冒頭の文は “All packages now require two-factor authentication (2FA) or a granular access tokens with bypass 2FA enabled for creating and publishing packages” である。
  - `about-access-tokens`: “The Bypass 2FA capability applies to tokens with write access and is set to false by default at token creation”（O-4 と食い違わない）。“Bypass-2FA tokens with direct-publish access are being deprecated. The ability to publish new package versions directly with a granular access token will be removed in **January 2027**”。O-7 の出所は 2027-02-28 を目標と書くので、時期の表記が違う（#101 2.2・N-15 が既に書いている違い）。
  - #101 の既決: 登録は `bypass_2fa` を送らない（7.2）。登録の成功と publish の成功は別で、接合は未実証である（N-13）。予定は根拠と共に書き、利用への影響は #106 で扱う（N-15）。
- 【受入】実の registry でしか確かめられない点（未検証。この文書と #111・#108 の合成の試験では確かめず、受入で扱う。9.3）: (a) bypass の無い GAT で、既定の設定の package へ非対話の publish が通る条件。上の文は account と package の設定で 2FA の要否を決めると書くだけである。(b) 2FA の要求が返った時の npm の `--json` の出力の形。(c) 直接 publish の終了の予定（O-7、上の January 2027 の文）の後に、この接合が使えるか。
- `disallow tokens` の package は、登録した GAT では publish できない（上の【公式】）。その実行は失敗として返る。

### 3.10 必要な権限

| 項目 | 葉が要る値 | 根拠 |
|---|---|---|
| 対象 | publish する 1 つの package、またはそれを含む 1 つの `@scope` | #101 7.2 |
| package・scope の権限 | `read-write`（`Read and write (publish and stage)` に当たる） | #101 7.2、O-4 |
| organization の権限・`packages_all`・`bypass_2fa`・`cidr_whitelist` | 要らない。登録も送らない | #101 7.2 |

- 葉は `permission` が `read-write` で無い credential を断る（3.5）。
- 登録した利用者がその package・scope へ publish できる事は登録の前提で、登録は発行の前にこれを確かめない（#101 N-7 の【決定】）。権限が足りない時は、registry が publish を断り、npm publish の失敗（4.2）になる。

## 4. 失敗の結果

### 4.1 共通側の失敗（葉を起こさない）

code の名前は #89 5.10 の表の物である（第 12 版で固定の名前を採用すると確定、と #89 が書く）。

| 条件 | code |
|---|---|
| header が型に合わない | `scope_invalid` |
| header が無い（接続元キーが無い）。【ADR】第 4 版: セッション単位の scope へ fallback しない（credential-key.md 1.3 の Q-3。既存の拒否を維持する） | `scope_unbound` |
| 【撤回】（第 4 版）対象の引数が宣言に合わない。宣言に `targetArg` が無く、Server は対象を解決しない（3.3）ので、この条件は無い。#89 5.10 の `invalid_input` の他の条件は、第 4 版では読み直していない | `invalid_input` |
| そのキー（接続元キーと `npm`）に登録が無い（別の接続元キーの登録しか無い時を含む）。【ADR】第 4 版: 第 3 版の「別の対象」「別の接続」は外した。別の対象の資格情報が在る時は、葉が起きて 3.5 の 6 で断る（4.2）。同じ接続元キーなら、別のセッションでも同じ資格情報を受け取る（D2） | `not_registered` |
| 読取ができない | `store_failed` |

host に `npm login` の状態があっても、結果は変わらない。

### 4.2 葉の失敗

【決定】（U-8）既存の結果の JSON の形（2.1）と終了 code（0・1・2・4。2.2）を保つ。新しい key `code` も、新しい error の識別子も、公開の結果へ足さない。既存の `error` の非露出（2.3 の redaction）を保ち、`error` の文に stdin の内容・Token を入れない。

第 2 版の識別子の案（`credential_invalid`・`credential_expired`・`target_mismatch`・`publish_failed`）は取り下げた。下の表は、条件を既存の終了 code と既存の形へ当てるだけである。npm を起動する前に断る条件を既存のどの形（`FailError`）で返すかは【提案】である。

| 条件 | 終了 code | 結果の形 | npm の起動 |
|---|---|---|---|
| stdin が上限を超える・端末からの入力 | `EXIT.USAGE` | 現行の使い方の誤りの形 | しない |
| 登録済みの資格情報を使う実行で、`--registry` が固定の registry と違う（3.7、K-08b） | 1 | 既存の失敗の形（`ok:false` と `error`。新しい key は無い） | しない |
| stdin が無い・JSON で無い・型に合わない・`credentialRef` が違う（3.5 の 2・3） | 1 | 既存の失敗の形（`FailError`） | しない |
| `expiresAt` が過ぎている | 1 | 既存の失敗の形（`FailError`） | しない |
| package の名前との不一致、名前を読めない（3.5 の 6）。第 4 版: 対象の一致を確かめる所はここだけである（3.5 の 4 は【撤回】） | 1 | 既存の失敗の形（`FailError`） | しない |
| `publishConfig.registry` の食い違い | 1 | 現行のまま | しない |
| registry に届かない（ping） | 1 | 現行のまま | publish はしない |
| npm publish が失敗（認証の拒否、権限の不足、2FA の要求、版の重複など）・時間切れ | 1 | 現行の `{ok:false, …, error}` のまま | した |
| npm が PATH に無い | 4 | 現行のまま | できない |

- 2FA の要求で止まった publish は `ok:false`・終了 code 1 で返し、成功にしない（3.9 の【決定】）。他の失敗と分ける識別子は足さない（U-8）。
- どの失敗でも、host の認証での再試行、別の対象の登録での再試行、Token の入力の要求は行わない。

## 5. 非露出

- 【提案】Token と stdin の内容を、次のどこにも出さない・残さない: 葉の argv、npm の argv、Server が葉へ渡す env、葉の stdout・stderr、結果の JSON、log、host の `~/.npmrc`、package の dir、実行の後の一時の dir。
- 【提案】葉は、`token` を読めた時点で redactor に足す（3.5 の 1）。npm の出力に Token が混ざっても、既存の `redact`（`npm.ts:147-148`）と形による伏せ（`secrets.ts:13-14`）で伏せる。
- 【決定】（U-8）既存の `error` の非露出を保つ。失敗の `error` は既存の redactor（2.3）を通り、Token・stdin の内容を含まない。この文書は、結果へ新しい key・識別子を足さない（4.2）。
- 【#89 5.10】結果・画面・log に、取得した値、個別コマンドの `reason` の文・stderr を入れない。
- 【#89 P-23 の【確定】】通常の MCP 実行には、登録専用の stdin・ID・`put` が無い。この葉は登録を行わない。

## 6. 試験の期待（E3。どれも未実施。試験 code は別担当）

実在の registry・実の秘密は使わない。既存の偽の npm（argv・cwd・`NPM_*` の env を記録する。`helpers/publish.js:25-51`）と、合成の値だけを使う。葉の単体の試験は、stdin を直接渡す（`helpers/publish.js:117-122` の `input`）。`--userconfig` の file の中身の確かめ（値そのものは記録せず、合成の値と一致したかだけ）は、偽の npm の拡張が要る。

### 6.1 葉の単体

| 番号 | 条件 | 期待 |
|---|---|---|
| K-01 | 正しい package の credential、dir の `name` が一致 | 終了 code 0、`ok:true`。偽の npm の argv に `publish`・絶対 path・`--registry https://registry.npmjs.org/`・`--userconfig` がある。argv と記録した env に合成の Token が無い。起動の時、`--userconfig` の file の Token が合成の値と一致。終了の後、その file と一時の dir が無い |
| K-02 | scope `@s` の credential、package `@s/a` | 成功。argv に `--@s:registry=` がある |
| K-03 | scope `@s` の credential、package `@s2/a`・`a` | 終了 code 1（既存の失敗の形）。ping も publish も起動しない |
| K-04 | package `a` の credential、manifest の `name` が `b`。manifest を読めない tarball | 終了 code 1（既存の失敗の形）。起動しない |
| K-05 | 【撤回】（第 4 版）Server の対象の文字列と `targetName` の照合（3.5 の 4）は無い | 条件が無い。対象の一致は K-03・K-04 で確かめる |
| K-06 | `expiresAt` が過去・実行の時刻と同じ | 終了 code 1（既存の失敗の形）。起動しない。猶予の時間は無い（U-11） |
| K-07 | stdin が空・JSON で無い・2 行・`credentialRef` が違う・`kind` が違う・`registry` が違う・`token` が空・`permission` が違う・`expiresAt` が読めない／無い | 終了 code 1（既存の失敗の形）。起動しない。出力に stdin の内容が無い |
| K-08 | stdin が 64 KiB を超える | 終了 code は `EXIT.USAGE`。起動しない |
| K-08b | 登録済みの資格情報を使う実行で、`--registry` が他の registry | 合成の Token を載せた npm が起動しない。記録した argv・env・設定 file に合成の Token が無い。終了 code 1、既存の失敗の形（3.7、4.2）。host の認証へ切り替えない |
| K-09 | `publishConfig.registry` が他の registry | 終了 code 1。起動しない（既存の試験と同じ） |
| K-10 | 偽の HOME の `~/.npmrc` に別の合成の Token、env に `NPM_TOKEN`・`NODE_AUTH_TOKEN`・`npm_config_userconfig` | 正しい stdin: 偽の npm の `--userconfig` は葉の一時の file で、記録した env にそれらの名前が無い。誤った stdin・無い stdin: 起動しない（host の認証へ fallback しない） |
| K-11 | npm が失敗し、stderr に合成の Token と `_authToken=` の行 | 終了 code 1、現行の `{ok:false, …, error}`。stdout・stderr に合成の Token が無い。一時の dir が無い |
| K-12 | npm が時間切れ・起動できない | 終了 code 1（起動できない時は現行のまま）。一時の dir が無い |
| K-13 | npm が 2FA の要求に当たる失敗を返す（合成の出力） | 終了 code 1、`ok:false`（成功にしない）。入力を求めない。Token が出ない。分ける識別子は無い（U-8）。合成の出力なので、実の registry の 2FA の動作は確かめられない（【受入】） |
| K-14 | `--dry-run`（登録済みの資格情報を使う経路。U-7 の【決定】） | K-01 と同じ検査を通り、argv に `--dry-run` がある。K-03〜K-07 の条件は、`--dry-run` を付けても同じ結果になる |
| K-15 | ping の起動 | ping の argv・env・設定 file に合成の Token が無い |
| K-16 | K-01・K-11 の後、package の dir・cwd・偽の HOME・一時の置き場を合成の Token の値で探す | 見つからない（保存しない） |
| K-17 | `--tag`・`--access` | 現行と同じ argv（既存の契約を保つ） |
| K-18 | K-03・K-04・K-06・K-07・K-11・K-13 の失敗の結果（U-8） | 終了 code が既存の 0・1・2・4 のどれか。結果の JSON に `code` などの新しい key・識別子が無い。`error` に合成の Token・stdin の内容が無い |

### 6.2 接続を通す試験（#89 の実装が在る時。合成の保管）

| 番号 | 条件 | 期待 | #89 の対応 |
|---|---|---|---|
| K-20 | 未登録で実行。host に `npm login` の状態（偽の HOME） | `not_registered`。葉も npm も起きない | 5.9 |
| K-21 | 【ADR】第 4 版で期待を変えた。package `a` の資格情報を登録し、package `b` を publish する | 葉が起きて stdin を受け、3.5 の 6 で断る（終了 code 1、既存の失敗の形）。npm は起動しない。Server の `not_registered` ではない | T-34 は対象ごとの別レコードが前提で、D3 と矛盾する（credential-key.md 4.7） |
| K-22 | 【ADR】第 4 版で条件を変えた。別の接続元キーの登録だけがある | `not_registered`。他のキーの資格情報は渡らない | T-33 |
| K-22b | 【ADR】第 4 版で足した。同じ接続元キーの、別の MCP セッションで実行 | 同じ資格情報を受け取る（D2） | T-36 はセッション単位の scope が前提で、D2 と矛盾する（credential-key.md 4.7） |
| K-22c | 【ADR】第 4 版で足した。同じ接続元キーに、別のトップレベルの command（`gitea`・`github`）の登録だけがある | その値は npm の葉へ渡らない（credential-key.md 1.3 の Q-2・4.6。共有は足さない）。結果の識別子は #96 による | — |
| K-22d | 【ADR】第 4 版で足した。header が無い・型に合わない | `scope_unbound`・`scope_invalid`。葉は起きない。セッション単位の scope へ fallback しない（credential-key.md 1.3 の Q-3） | — |
| K-23 | 【撤回】（第 4 版）対象を解決できない | Server の対象の解決が無いので、条件が成り立たない | — |
| K-24 | 登録の後に実行 | 葉の stdin に 1 行の JSON。`credentials` の key が 3.4 の型と同じ | T-31 |
| K-25 | background の実行 | K-24 と同じ（U-6 に依存） | T-42 |
| K-26 | `--sandbox` で実行 | 葉の env に `SUPERBASH_CREDENTIAL_ROOT` が無い。葉は保存の根へ書けない。一時の設定 file は作れる（U-3） | T-40 |

- 既存の npm の試験（`publish.test.js:207-338`）は、`--registry` で偽の registry を指し、stdin を渡さない。既存の他の registry の機能は廃止しない（U-1）ので、これらの試験を消す・期待を変える事は行わない。
- 【決定】#111・#108 は、決定に依存しない所（既存の npm の処理、stdin の型と非露出、fixture）を先に進めてよい。
- 葉の宣言（3.2）と K-08b の期待は、固定した（指示 `bb-87btgt`）。K-20〜K-26 は、葉に宣言 `targetBinding: {credentialRef: "npm"}` が在る事を前提にする。【共通】の routing（3.7）に残るのは、既存の他の registry への publish を残す手段だけである。6.2 は、#96 の修正（credential-key.md 4.9）の実装が在る時に行う。対象の解決に依っていた条件（K-05・K-23）は、第 4 版で【撤回】した。U-3 に依る所（K-01・K-10 の `--userconfig` の部分、K-26 の一時の設定 file）は、#111 の合成の実証で固定する。実の registry の動作（3.9 の【受入】）は、6 章の試験の範囲の外である。

## 7. 判断の表（Sam のレビューの判断。Board の指示 `bb-hqwhzq`）

| 番号 | 【決定】 | この文書で反映した所 | 分けた先 |
|---|---|---|---|
| U-1 | 登録済みの資格情報の利用は npmjs に限る。他の registry へ送らない。host の認証へ fallback しない。既存の他の registry の機能は廃止しない | 3.1、3.7 | 【共通】routing（既存の経路との振り分け） |
| U-2 | 新しい公開の引数・`targetArg` を足さない | 3.2、3.3 | 第 4 版: 第 3 版の分けた先「#96 の対象の解決」は【撤回】した（ADR 0001 D3。保存のキーに対象の軸が無い）。【決定】の文は変えていない |
| U-3 | 仕様は安全の条件を書く。既存の npm の設定の優先・隔離・一時 file の消去は合成で実証する | 3.6（S-1〜S-6） | #111（合成の実証。未実施） |
| U-4 | 2FA の要求は失敗である。実の publish の成功としない。OTP の中継・権限の拡大を足さない | 3.9、4.2、K-13 | 【受入】実の registry の未検証の点（3.9 の (a)〜(c)） |
| U-5 | bypass を使わない | 3.9、3.10。廃止の予定（O-7、#101 N-15）は明示するだけである | — |
| U-6 | background の実行で stdin を渡す経路は #96 である | 3.4 | 【共通】#96（K-25） |
| U-7 | `--dry-run` も同じ検査を行う | K-14 | — |
| U-8 | 既存の JSON・終了 code を保つ。新しい key `code`・識別子を公開の結果へ足さない。既存の error の非露出を明記する | 4.2、5 章、K-18 | — |
| U-9 | #101 の固定の credential の型・target を根拠とする。未確定を新しい定義で埋めない | 3.3、3.4 | #101（変わった時は従う） |
| U-10 | `credentialRef` の値は `npm`（第 2 版で解決） | 3.2 | — |
| U-11 | 時計のずれの新しい猶予を決めない。既存の期限の検査だけとする | 3.8、K-06 | — |

- 第 3 版で、新しい仕様の拡張は足していない。第 2 版の識別子の案と、対象を指す引数の案は取り下げた。

## 8. Issue の終了条件との対応

| 終了条件 | この文書 | 状態 |
|---|---|---|
| E1 対象コマンドと公式利用条件を明記 | 2 章 | 記載した。公式の条件は #101 の照合の引用で、この作業では取り直していない |
| E2 既存 publish 再利用、host ログイン fallback なし。登録・新 CI 機構を含めない | 3 章、4 章 | 個別の仕様として記載した。routing は【共通】、実の registry の動作は【受入】へ分けた（9 章）。対象の解決は第 4 版で【撤回】した（10 章） |
| E3 Sam 仕様レビュー承認、固定 SHA を実装・独立テスト担当へ引渡す | 6 章 | Sam のレビューの判断（`bb-ih28tb`・`bb-hqwhzq`）を反映した。反映した後の本文の承認は受けていない。試験の期待は未実施 |
| E4 接続元キーと最上位の command だけで保存・取得し、対象・権限は資格情報の内容で検証する仕様と、既存試験の差分対応表を Sam がレビューし、機能別枝へ統合 | 3.3、4.1、10 章、11 章 | 第 4 版で記載した。Sam が commit `fa829c0` の本文を再レビューして承認した（指示 `bb-ruwa4f`）。機能別枝への統合は未了である |

## 9. 個別の仕様の完了と、共通・実 Host の受入の分離

### 9.1 個別の仕様（この文書）の範囲

- 2 章の棚卸し、3.1・3.2・3.4〜3.10 の接合（3.5 の 4 を除く）、4.2 の失敗の結果、5 章の非露出、6.1 の試験の期待（K-05 は第 4 版で【撤回】した）。
- 実装は #111、独立試験は #108 が行う。3.6 の合成の実証（U-3）は #111 が行う。どれも未実施である。
- 下の 9.2・9.3 は、この文書の完了の条件にしない。

### 9.2 共通の検討へ分けた事（未確定）

| 事 | 先 |
|---|---|
| 【撤回】（第 4 版）対象の解決（Server が対象キーを確定する手段、package 用と scope 用の登録の選び方）。3.3、3.5 の 4、K-05。ADR 0001 D3 により、決める事が無くなった | — |
| 【決定済み】（指示 `bb-87btgt`）葉の宣言。既存の `npm publish` の葉に `targetBinding: {credentialRef: "npm"}`（`targetArg` 無し）を付ける。3.2 | —（未確定ではない） |
| routing（宣言を付けた後に、既存の他の registry への publish を残す手段）。3.7 | 共通の検討 |
| background の実行で stdin を渡す経路。K-25 | #96 |
| 接続を通す試験（6.2） | #96 の実装が在る時 |

### 9.3 実の registry・実 Host の受入へ分けた事（未実施）

- 3.9 の【受入】(a)〜(c)。
- 実の registry への publish が成功する事（登録の成功とは別である。#101 N-13）。
- 合成の試験の成功と、失敗を返せる事を、実の publish の成功として扱わない（U-4）。

## 10. 第 4 版（ADR 0001）による変更と、残る未決定

Board の指示 `bb-jl9bgm`（送り主 sam-http）による。ADR 0001 と `docs/specs/credential-key.md` 第 3 版（commit `0b8ae795` の物）を優先した。第 3 版までの【決定】（U-1〜U-11）の文は変えていない。変えたのは、保存のキーと対象の解決に依っていた記述だけである。

### 10.1 変えた事

| 対象 | 状態 | 要点 | 場所 |
|---|---|---|---|
| 保存と取得のキー | 【ADR】 | 接続元キー（HTTP ヘッダー `X-Superbash-Project` の値）と、トップレベルの command 名 `npm` の 2 つだけである。package の名前・scope・registry・権限はキーに入れない | 3.3、3.4 |
| Server の対象の解決、`targetKey` | 【撤回】 | Server は対象のキーを作らない。第 3 版が #96 へ分けていた「対象の解決」は、決める事が無くなった | 3.3、9.2 |
| 対象・権限・期限 | 【ADR】 | 資格情報の内容である。葉が使う時に確かめる（使用時検証）。対象の一致を確かめる所は、葉の 3.5 の 6 だけである | 3.3、3.5、4.2 |
| `targetName` と Server の対象の文字列の照合 | 【撤回】 | 照合する相手が無い | 3.5 の 4、K-05 |
| 同じ接続元キーの別のセッション | 【ADR】 | 同じ資格情報を受け取る（D2）。セッション単位の scope は無い | 4.1、K-22b |
| 別の接続元キー、別のトップレベルの command | 【ADR】 | 別の接続元キーの資格情報は渡らない。別の command（`gitea`・`github`）の資格情報は npm の葉へ渡らない（共有は足さない） | 4.1、K-22・K-22c |
| header が無い・型に合わない | 【ADR】 | 既存の拒否（`scope_unbound`・`scope_invalid`）を維持する。セッション単位の scope へ fallback しない | 4.1、K-22d |
| 別の対象の資格情報が在る時の結果 | 【ADR】 | Server の `not_registered` ではなく、葉が起きて断る（終了 code 1、既存の失敗の形）。npm は起動しない | 4.1、4.2、K-21 |
| 葉の宣言 | 【ADR】 | 既存の `npm publish` の葉に `targetBinding: {credentialRef: "npm"}` を付ける。`targetArg` は書かない。新しい manifest の I/F ではない（credential-key.md 4.6。#105・#107 と同じ形） | 3.2 |
| `--registry` が他の registry の時の結果（K-08b） | 固定した | 終了 code 1、既存の失敗の形。npm は起動しない。host の認証へ切り替えない | 3.7、4.2、K-08b |
| 葉の stdin と `credentialRef` | 変えていない | stdin は `{credentialRef, credentials}` の 1 行の JSON、`credentialRef` の値は `npm` である（U-10、credential-key.md 4.6） | 3.2、3.4 |
| 既存の publish の処理、registry（U-1）、公式の条件と 2FA（U-4・U-5）、非露出（U-8）、期限（U-11） | 変えていない | 第 3 版のままである | 2 章、3.6〜3.10、4.2、5 章 |

### 10.2 残る未決定（この文書は決めない）

| 事 | 出所 | この文書での扱い |
|---|---|---|
| 同じ接続元キーと `npm` への 2 回目の登録の扱い（置換か拒否か） | ADR 0001 D4、credential-key.md 1.3 の Q-1 | 決めない。同じ接続元キーと `npm` の資格情報は一件（D3）なので、package 用と scope 用、または対象の違う 2 つの資格情報を同時には持てない。2 つ目を登録した時にどうなるかは、この未決定による |
| 異なる command 間の資格情報の共有 | ADR 0001 D4、credential-key.md 1.3 の Q-2 | 決定が出るまで共有は足さない（K-22c） |
| header が無い時の挙動、値の形式の制約 | ADR 0001 D1 が決めていない点（credential-key.md 1.3 の Q-3・Q-4） | 既存の拒否を維持する（K-22d） |
| 宣言を付けた後に、既存の他の registry への publish（host の `npm login` に依る経路）を残す手段（routing） | 3.7、U-1 | 【共通】。葉へ宣言を付ける事は決まっていて、未決定ではない（3.2） |
| background の実行で stdin を渡す経路 | U-6 | 【共通】#96。第 3 版から変えていない |
| 実の registry の動作 | 3.9、9.3 | 【受入】。第 3 版から変えていない |

- #101 の登録の仕様（`docs/specs/npm-credential-registration.md`）の 7.1 節などの `targetKey`・`targetBinding`・`targetArg` の記述は、credential-key.md 4.1 が修正対象に挙げている。この文書が 1 章・3 章で #101 を引く所のうち、保存のキーに関わる部分は、ADR 0001 を優先する。credential の型（3.4）と権限（3.10）の引用は変えていない。
- 第 4 版の本文は、Sam のレビューを 1 回受けた（指示 `bb-87btgt`）。その修正（10.3）の後の本文は、Sam のレビューを受けていない。

### 10.3 Sam のレビューによる修正（指示 `bb-87btgt`、送り主 sam-http）

レビューの結果は、「保存の軸・K-21・K-22・既存の拒否は適合」と、下の修正の指示である。修正はこの仕様書と引継ぎ文書だけで、実装・試験の変更と再走、新しい PR、実の API の利用は行っていない。

| 修正の前 | 修正の後 | 場所 |
|---|---|---|
| 葉へ宣言を付けるか、どの Issue で付けるかを「決めない」「routing と共に決める」と書いていた | 既存の `npm publish` の葉に `targetBinding: {credentialRef: "npm"}`（`targetArg` 無し）を付ける、と書いた。credential-key.md 4.6 で確定している既存の宣言で、#105・#107 と同じ形である | 3.1、3.2、6.2、9.2、10.1、10.2、11.1 |
| Server の対象の解決 | 宣言が在っても要らない、と 3.2 に明記した（3.3 は変えていない） | 3.2 |
| K-08b の終了 code と結果を「routing による」と書いていた | 終了 code 1、既存の失敗の形、npm は起動しない、host の認証へ切り替えない | 3.7、4.2、6.1、11.1 |
| stdin の無い起動の扱いを routing の未決定に含めていた | 未決定から外した。env `SUPERBASH_PROJECT_STATE` が在る事で MCP の起動を識別し（値が `missing`・`invalid` でも MCP の経路）、その時は stdin の不足・不正で fail closed にして、host の認証へ fallback しない。env 自体が無い直接の CLI は既存の処理を維持する。Server の側は header が無い・型に合わない時に葉を起こさない。既存の共通の契約で、この文書は新しい契約にしない（この行の説明は、指示 `bb-nao5l7` で直した） | 3.2、10.2、11.1 |

- routing に残るのは、宣言を付けた後に、既存の他の registry への publish を残す手段だけである（3.7、10.2）。この修正の指示は、その手段を定めていない。
- 再レビュー（指示 `bb-nao5l7`、送り主 sam-http）で、`SUPERBASH_PROJECT_STATE` の説明だけを直した（3.2、上の表の 4 行目、11.1 の「stdin の無い起動」の行）。直す前は「印が無い・不正の時の拒否」と書いていて、現行の共通の契約と合わなかった。正しくは、env が在る事で MCP の起動を識別し、値では判定しない。既存の他の registry の routing は未決のままで、廃止も実装もしていない。この修正の後の本文は、Sam のレビューを受けていない。

## 11. 第 3 版・#111 の実装・#108 の独立試験と、第 4 版の対応（差分対応表）

読んだ範囲は 1.1 に書いた。#111 は PR #133 の head `c6797c4`、#108 は PR #127 の head `6043a41` である。行番号はその commit の物である。#108 は試験の題と一部の行だけを読んだ。試験は実行していない。この章は読取りの照合で、製品の code と試験の code は変えていない。

### 11.1 対応表

| 項目 | 第 3 版 | #111 の実装（`c6797c4`） | #108 の独立試験（`6043a41`） | 第 4 版 | #111・#108 に要る変更 |
|---|---|---|---|---|---|
| 保存と取得のキー | #89 の 3 軸の管理キーを引き、対象の解決を #96 へ分けた（3.3） | 葉はキーを持たない。`packages/commands/src/npm` と `toolconfig.json` に、`targetKey`・`targetBinding`・`targetArg`・`scopeId`・`X-Superbash` の語は 0 件 | 試験 file に、`targetKey`・`scopeId`・`X-Superbash`・`session` の語は 0 件 | 接続元キーと `npm` の 2 つだけ（3.3） | 読んだ範囲では無い。保存と取得の修正は #96 である（credential-key.md 4.9） |
| 葉の宣言 | 宣言の形は #96 で未確定とし、付ける変更を固定しない（3.2） | 統合枝 `d4aadb6` との差分に `toolconfig.json` が無い。宣言を足していない | 378 行の注記は「葉に targetBinding が付いておらず」と書く（注記が指す code は `22ee95c` で、今の head ではない） | 既存の葉に `targetBinding: {credentialRef: "npm"}` を付ける。`targetArg` は無い（3.2） | manifest へ宣言を足す変更が要る（未実施）。`bb-87btgt` による修正では、実装・試験を変えていない |
| 対象を指す実行引数 | 足さない（U-2） | `credential.ts` 2 行の注記は「公開の引数・manifest は足さない」と書く | 37 行の `targetArgs` は空の配列を返す。36 行の注記は「対象を指す実行引数は未確定（U-2）」と書く | 足さない。Server は対象を解決しない（3.3） | 36 行の注記は第 4 版と合わない。空の配列なので argv は変わらない。直すかは、この文書は決めない |
| 葉の stdin と `credentialRef` | 1 行の JSON、値は `npm`（3.4、U-10） | `credential.ts` 16 行の定数 `npm`、46〜49 行の検査 | 34 行の定数 `npm`、336 行の題（K-07・K-10） | 変えていない | 無い |
| 対象の使用時検証 | package の名前との一致（3.5 の 6） | `credential.ts` 55〜57 行・63〜65 行 | 418 行の題（K-03・K-04） | 変えていない。対象の一致を確かめる所はここだけである | 無い |
| `targetName` と Server の対象の文字列の照合 | #96 へ分け、固定しない（3.5 の 4、K-05） | `checkCredential` が受けるのは package の名前と時刻だけで（45 行）、この照合は無い | 題に K-05 は無い | 【撤回】 | 無い |
| 権限 | `read-write` で無い credential を断る（3.10） | `credential.ts` 58 行 | 409 行の題 | 変えていない | 無い |
| 期限 | 実行の時刻以前は断る。猶予は無い（3.8、U-11） | `credential.ts` 59〜62 行 | 392 行の題（K-06・K-14） | 変えていない | 無い |
| registry | npmjs に限る。他の registry へ送らない（3.7、U-1）。K-08b の終了 code と結果は【共通】routing による、と書いていた | `credential.ts` 53 行、`npm.ts` 103 行・146〜148 行（指定の registry が違う時は、npm を起動せずに、終了 code 1 と既存の結果の形で断る） | 443 行の題（K-08b・K-09）。445〜454 行は Token が渡らない事を確かめ、終了 code の検査は無い | K-08b を固定した。終了 code 1、既存の失敗の形（3.7、4.2）。#111 の code のこの行の動きと同じである | 無い |
| stdin の無い起動 | K-10 は「無い stdin: 起動しない」。経路の振り分けは【共通】routing（3.7） | `credential.ts` 147〜149 行: stdin が無い・端末の時は `undefined` を返し、葉は現行の動き（host の npm の設定）のままにする。注記は「仕様の U-1 の残りによる（ここでは決めない）」と書く | 382 行の題は【Red・未検証】で、「U-1・U-2 が未決」と書く | K-10 の期待は変えていない。env `SUPERBASH_PROJECT_STATE` が在る事で MCP の起動を識別し（値では判定しない）、その時は stdin の不足・不正で fail closed にして、host の認証へ fallback しない。env 自体が無い直接の CLI は既存の処理を維持する。既存の共通の契約で、この文書は新しい契約にしない（3.2）。#111 の `packages/commands/src/npm` に、この env の語は 0 件である（grep。読取りだけ）。U-2 の側（対象の解決）の未決は無くなった | `bb-87btgt` による修正では無い（実装・試験を変えない）。今の head で Red のままかは確かめていない |
| npm への受渡しと隔離 | 安全の条件 S-1〜S-6（3.6、U-3） | `credential.ts` 69〜143 行 | 259・299・470・500 行の題 | 変えていない | 無い |
| 2FA | 失敗として返す。分ける識別子は足さない（3.9、U-4、U-8） | `credential.ts` 41 行の注記は「識別子は持たない」と書く | 480 行の題（K-13） | 変えていない | 無い |
| 非露出 | 5 章 | `credential.ts` 31〜38 行、`npm.ts` 98 行 | 259・470 行の題（K-11・K-16） | 変えていない | 無い |
| 接続を通す試験（6.2） | K-20〜K-26 | 範囲の外である（葉だけを変えている） | 題に K-20〜K-26 は無い | K-21・K-22 の期待を変え、K-22b〜K-22d を足し、K-23 を【撤回】した | 題の範囲では、期待を変える既存の試験は無い。新しい条件の試験をどの Issue で書くかは、この文書は決めない（credential-key.md 4.9 は、共通の独立試験を #137 と書く） |
| code の中の、この文書への参照 | — | `credential.ts` 2 行（3.4〜3.8・5 章）、149 行（U-1 の残り） | 34・36・378〜382 行 | 節の番号と U の番号は変えていない | 無い |

### 11.2 照合の結果と限界

- 読んだ範囲では、#111 と #108 の code に、ADR 0001 と矛盾する箇所は見つからなかった。葉は stdin で資格情報を受けるだけで、保存のキー・scope・セッションを扱わない。
- 第 4 版で期待が変わる試験の条件は、6.2 の K-21・K-22・K-23 と、【撤回】した K-05 である。どれも #108 の題には無い。
- 6.1 の期待（K-05 を除く）は、第 3 版から変えていない。
- 確かめていない事: #108 の試験の本体の全文、`npm.ts` の 89〜194 行より外、`tools/npm/dist` の中身、試験の実行と合否、#96・#47・#137 の修正の状態。
- #111 と #108 は、どちらも PR が OPEN で、統合枝へ merge されていない（読んだ時点）。head が進んだ時は、この表の行番号は合わなくなる。
