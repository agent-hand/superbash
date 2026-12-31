# npm 既存 publish コマンドの登録済み資格情報の利用（#106）

- 対象: Issue [#106](https://github.com/agent-hand/superbash/issues/106)。実装は #111、独立試験は #108（#111 の本文の記載）
- 基点: develop `585d29a`、branch `docs/106-npm-use-spec`（第 3 版まで）。第 4 版の基点は統合枝 `integration/80-12-3-npm-use` の `d4aadb6`、branch は `docs/106-npm-use-t4-credential-key` である。2 章の【現行】の `file:行` は `585d29a` の物のままで、第 4 版では読み直していない
- 状態: 第 4 版（Board の指示 `bb-jl9bgm`、送り主 sam-http）。ADR 0001 と `docs/specs/credential-key.md` 第 3 版（どちらも commit `0b8ae795` の物）を優先して、保存のキー・対象の解決・接続を通す試験の記述を改めた（10 章）。第 3 版と #111 の実装・#108 の独立試験との対応は 11 章に書いた。Sam のレビュー（Board の指示 `bb-87btgt`、送り主 sam-http）を受けて、葉の宣言と K-08b の記述を直した（10.3）。再レビュー（指示 `bb-nao5l7`）で `SUPERBASH_PROJECT_STATE` の説明を直した。レビューの状態: 承認済み。Sam が commit `fa829c0` の本文を再レビューして承認した（Board の指示 `bb-ruwa4f`、送り主 sam-http）。その後に変えたのは、この行と 8 章の E4 の行のレビューの状態だけで、仕様の内容は変えていない。10.2 の末尾と 10.3 の「Sam のレビューを受けていない」は、承認の前に書いた記述である。既存の他の registry の routing（3.7、10.2）は、全体の残件として未決のままである
- 第 5 版の改訂案（未承認）: 12 章。Board の指示 `bb-xc8pmw`（送り主 sam-http）による、子 process（npm CLI・tar CLI・shell・lifecycle script）に依らない直接 API の案である。Sam のレビューを受けていない。1〜11 章の本文は変えていない
- 第 5 版の改訂案への Sam のレビューによる修正（未承認）: 12.11 節。Board の指示 `bb-8ho51s`（送り主 sam-http）による。12.1〜12.10 と食い違う所は 12.11 が優先する
- 本人の確定による改訂（Sam レビュー済）: 12.12 節と ADR 0002（`docs/adr/0002-npm-no-host-information.md`）。マシン上の情報を使わず、登録済みの 1 件の資格情報とその registry だけを使い、宛先は登録先に固定する。host の設定・認証を使う旧い案（12.11 の C1・C2 など）は撤回済みである。12.12 が正本で、1〜11 章と 12.1〜12.11 の食い違う記述より優先する
- 第 6 版の改訂案（未承認）: 13 章。Board の指示 `bb-gfdp54`・`bb-yt9jr0`（送り主 sam-http）による。区分 Private Registry の credential の型の候補（PR #172 の 12.5.3。未承認）を受ける形、期限、宛先の一致、操作ごとの I/F、library の利用可否、独立試験の差分をまとめた。Sam のレビューを受けていない。12.12 と ADR 0002 が優先する。1〜12 章の本文は変えていない
- 第 6 版の改訂案への Sam のレビューによる修正と固定: 13.14 節。Board の指示 `bb-8n6s6l`（送り主 sam-http）による、具体の技術方針である（本人の新しい決定・ADR では無い）。13.1〜13.13 と食い違う所は 13.14 が優先する。実装と試験は未実施である
- 第 7 版の改訂案（未承認）: 14 章。Board の指示 `bb-vgv11s`（送り主 sam-http）による。旧 publish の公開の契約の照合、target ごとの分離（tarball・lifecycle script の無い dir・在る dir）、操作ごとの HTTP の I/F、#111・#108・#165 へ渡す受入条件、残る判断点 2 点をまとめた。dir のサポートを保つので、13.14.3 の 1 の解釈は取り下げた。Sam のレビューを受けていない。実装と試験は未実施である
- 第 7 版の固定（Sam のレビューの回答）: 14.12 節。Board の指示 `bb-fh93au`（送り主 sam-http）による技術の判断である（本人の新しい決定・ADR では無い）。14 章の正本は 14.12 で、14.1〜14.11 と 13.14 の食い違う記述より優先する。残る実証は、製品の側の A-12 だけである。実装と試験は未実施である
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

## 12. 第 5 版の改訂案: 子 process に依らない直接 API（未承認）

- 出所: Board の指示 `bb-xc8pmw`（送り主 sam-http）。本人確定「全部内部でコマンド実行前提は禁止」: npm CLI・tar CLI・shell・lifecycle script などの子 process に依らない。
- この章は全部が【提案】で、Sam のレビューを受けていない。1〜11 章の本文は変えていない。承認された時に置き換える所は 12.9 に書く。
- #111・#165 の旧候補（npm CLI を起こす実装と試験）は保持する。この章は、それらを消す・直す指示では無い。
- 公開の `npm publish` の引数（`<target>`・`--registry`・`--tag`・`--access`・`--dry-run`）と結果の key（`ok`・`registry`・`target`・`targetKind`・`name`・`version`・`tag`・`access`・`dryRun`・`pingSkipped`・`error`）は変えない。
- この章で【照合】と書く物は、2026-12-31 に npm の registry から `npm pack` で取得した tarball の source を読んだ事（`file:行`）である。実行はしていない。

### 12.1 照合した公式の source【照合】

npm 10.9.4 の `dependencies`（`npm view`）: `libnpmpack ^8.0.1`、`libnpmpublish ^10.0.1`、`@npmcli/config ^9.0.0`、`pacote ^19.0.1`、`npm-registry-fetch ^18.0.2`、`tar ^6.2.1`、`@npmcli/arborist ^8.0.1`、`@npmcli/run-script ^9.1.0`。

| package | 読んだ所 | 子 process に関する事 |
|---|---|---|
| libnpmpublish 10.0.1 | `lib/publish.js` の全 225 行。`lib/*.js` の語の検索 | `child_process`・`spawn` の語は 0 件。require は `normalize-package-data`・`npm-registry-fetch`・`npm-package-arg`・`proc-log`・`semver`・`ssri`・`ci-info`・`./provenance`（1〜10 行） |
| npm-registry-fetch 18.0.2 | `lib/auth.js` の全 181 行。package 全体の語の検索。`lib/index.js`・`check-response.js`・`errors.js`・`default-opts.js` は検索に当たった行だけ | `child_process` の語を含む file は 0 件 |
| tar 6.2.1（`lib`）、npm-packlist 9.0.0、make-fetch-happen 14.0.3、@npmcli/agent 3.0.0 | 語の検索だけ | `child_process` の語を含む file は 0 件 |
| @npmcli/config 9.0.0 | `lib/*.js`（直下だけ）の語の検索 | `child_process`・`spawn(`・`execSync` の語は 0 件。`lib/definitions` などの下の dir は読んでいない |
| libnpmpack 8.0.1 | `lib/index.js` の全 62 行 | `@npmcli/run-script` と `@npmcli/arborist` を require する（5・7 行）。`ignoreScripts` が省くのは、dir の `prepack`（19〜28 行）と `postpack`（45〜58 行）だけである。pack は `pacote.tarball` を呼ぶ（31 行） |
| pacote 19.0.1 | `lib/dir.js` の全 102 行、`lib/file.js` の 1〜70 行、`lib` の語の検索 | dir の pack は、manifest に `scripts.prepare` が在れば `runScript` を呼ぶ（`dir.js` 30〜55 行・70 行）。`dir.js` に `ignoreScripts` の語は無い。`lib/util/npm.js` は `@npmcli/promise-spawn` を使う（2・13 行）。`lib/git.js` は `@npmcli/git` を require する（2 行） |
| npm 10.9.4 | `lib/commands/publish.js` の全 227 行、`lib/utils/ping.js` の全 7 行、`lib/utils/auth.js` の 1〜60 行 | dir の publish は `prepublishOnly`（92〜99 行）、`publish`・`postpublish`（171〜185 行）を `runScript` で走らせる |

engines（`npm view`）: libnpmpublish 10.0.1・libnpmpack 8.0.1・@npmcli/config 9.0.0・pacote 19.0.1・npm-registry-fetch 18.0.2・@npmcli/arborist 8.0.1 は、どれも `^18.17.0` か `>=20.5.0`。libnpmpublish 9.0.9・libnpmpack 7.0.4・pacote 18.0.6・npm-registry-fetch 17.1.0 は、どれも `^16.14.0` か `>=18.0.0`。

照合の限界:

- 推移的な依存（`sigstore`・`ci-info`・`normalize-package-data`・`minipass-fetch`・`cacache`・`@npmcli/arborist` など）の source は読んでいない。「子 process が無い」と確かめたのは、上の表の範囲だけである。
- 互換版（libnpmpublish 9.0.9、npm-registry-fetch 17.1.0）の source は読んでいない。確かめたのは engines だけである。
- `npm-registry-fetch` の `pickRegistry` の本体、retry・timeout の option の名前、`pacote` の `util/tar-create-options.js` は読んでいない。
- esbuild（`packages/commands` の build）でこれらを束ねられるかは確かめていない。

### 12.2 部品の採否

| 部品 | 採否 | 理由 |
|---|---|---|
| npm CLI、tar CLI | 不採用 | 子 process である（現行の `npm.ts` 45・76・179 行） |
| libnpmpack | 不採用 | `ignoreScripts` を渡しても、pacote の dir の pack が `prepare` を `runScript` で走らせる（12.1）。`@npmcli/run-script`・`@npmcli/arborist` を require する |
| pacote（dir・file の fetcher） | 不採用 | 同じ理由。`promise-spawn`・`@npmcli/git` を含む |
| libnpmpublish（`publish`） | 採用候補 | 読んだ範囲に子 process が無い。provenance は使わない（`provenance`・`provenanceFile` を渡さない。`publish.js` 131 行の分岐に入らない） |
| npm-registry-fetch | 採用候補 | ping と、libnpmpublish の HTTP に使う |
| tar（library） | 採用候補 | tarball の中の `package/package.json` の読取りと、dir の pack に使う |
| npm-packlist | 条件つき | dir の pack の file の選択。Arborist の tree を引数に取る（`lib/index.js` 78 行、pacote の `dir.js` 72〜76 行）。12.5 |
| @npmcli/config | 条件つき | 直接の CLI の経路で host の設定を読む時だけ使う（12.4.3 の (b)）。下の dir は未照合 |

### 12.3 Node の版: 公式の組と互換の組の比較

| 案 | 版 | engines | 現契約（`packages/commands/package.json` の `node >=18`）との関係 |
|---|---|---|---|
| A: npm 10.9.4 と同じ組 | libnpmpublish 10.0.1、npm-registry-fetch 18.0.2、@npmcli/config 9.0.0 | `^18.17.0` か `>=20.5.0` | 18.0〜18.16、19 系、20.0〜20.4 が engines の外になる。契約を狭める判断が要る |
| B: 互換の組 | libnpmpublish 9.0.9、npm-registry-fetch 17.1.0 | `^16.14.0` か `>=18.0.0` | 現契約のまま入る。source は未照合（12.1）。合う @npmcli/config の版は調べていない |

【提案】現契約を変えない B を第一の候補とし、実装の前に B の source を A と同じ範囲で照合する。A を採る時は engines の変更を本人が決める（12.8 の 1）。

### 12.4 具体の I/F【提案】

#### 12.4.1 入力

- 公開の引数は 2.1 のまま。内部の入力は、stdin の資格情報（3.4）と env `SUPERBASH_PROJECT_STATE` の有無（3.2）で、今と同じである。
- 経路の選択は今と同じ（`npm.ts` 103〜104 行）: env が在るか stdin の資格情報が在れば「登録済みの経路」、どちらも無ければ「直接の CLI の経路」。

#### 12.4.2 manifest と tarball

| target | manifest | tarball の bytes |
|---|---|---|
| tarball | tar の library で archive を memory の中で読み、`package/package.json` を取る（tar CLI を起こさない） | file をそのまま読む |
| dir | `package.json` を fs で読む | 12.5 の pack |

読めない時の `name`・`version` が null になる動きは変えない。ただし直接 API の publish は manifest が要るので、読めない時は HTTP を出さずに終了 code 1 にする（現行は npm に任せて失敗する）。

#### 12.4.3 設定と registry の選択

(a) 登録済みの経路

- library へ渡す設定は、葉が作る 2 項目だけである: `registry: "https://registry.npmjs.org/"` と `"//registry.npmjs.org/:_authToken": <token>`。host の `.npmrc`（project・user・global）、env の `npm_config_*`・`NPM_TOKEN`・`NODE_AUTH_TOKEN` を読まない。設定の loader を呼ばない。
- `@scope:registry` を設定へ入れない。npm-registry-fetch は、scope の registry が無ければ `opts.registry` を使う（`auth.js` 58〜65 行）。認証は、宛先の URI に合う `//host/path:_authToken` の key から選ばれる（`auth.js` 8〜28 行・116〜123 行）ので、npmjs 以外の host の URI には Token が付かない。
- 加えて、HTTP を出す前に、葉が宛先（`pickRegistry` の結果）と npmjs の一致を確かめ、違えば出さない（U-1）。
- `--registry` が npmjs で無い時（K-08b）、`publishConfig.registry` が食い違う時（2.1）、stdin の資格情報が無い・不正の時（K-10、3.5）は、今と同じ結果で断る。HTTP は 0 件である。
- Token を file に書かない。一時の dir・`--userconfig`・`--prefix` による隔離（3.6 の S-1〜S-6、`credential.ts` 99〜143 行）は要らなくなる。Token は memory の中の設定 object だけに在る。argv・env に載せない条件は変わらない。

(b) 直接の CLI の経路（env も stdin も無い。登録済みの資格情報は関わらない）

- 現行は host の npm の設定を npm CLI に読ませている。直接 API では、@npmcli/config で project・user・global の `.npmrc` と env の `npm_config_*` を読み、npm-registry-fetch へ渡す設定にする。
- `--registry` が在る時は、`registry` と、scope 付きの package ではその scope の `@scope:registry` を、指定の値で上書きする（現行の `npm.ts` 125・127 行と同じ意味）。
- `--registry` が無い時は、npm と同じ順で選ぶ: `publishConfig` を設定へ重ねる（npm の `publish.js` 215〜222 行。明示の指定が優先）、次に scope の registry、次に `registry`（`auth.js` 58〜65 行）。private registry の認証は `.npmrc` の `//host/path:_authToken` などから選ばれる。
- 宛先の認証が設定に無い時: dry-run で無ければ、HTTP を出さずに失敗にする（npm の `publish.js` 131〜151 行の `ENEEDAUTH` と同じ）。dry-run は続ける。

#### 12.4.4 ping（HTTP）

- `GET <registry>/-/ping`（npm の `lib/utils/ping.js` 5 行。`cache: false`）。retry は 0、上限は現行の 10 秒（`npm.ts` 18 行）。
- 登録済みの経路では、Token の無い設定で出す（現行の ping 用の空の設定と同じ）。
- `pingSkipped` の条件は現行のまま（`npm.ts` 172 行）。失敗の時の結果と `error` の先頭の文も現行のまま（`npm.ts` 84〜88 行）。

#### 12.4.5 publish（HTTP）

- `libnpmpublish.publish(manifest, tarballData, opts)`。HTTP は `PUT <registry>/<escapedName>` の 1 件で、body は `dist-tags`・`versions`・`_attachments`（tarball の base64）を持つ JSON である（`publish.js` 53〜58 行・89〜127 行）。
- tag: `--tag` の値を `defaultTag` に渡す。無ければ `latest`（28・99 行）。npm は SemVer の範囲として読める tag を断る（npm の `publish.js` 80〜82 行）ので、葉も同じ検査をして、HTTP を出さずに終了 code 1 にする。
- version: `semver.clean` に通らない時は `EBADSEMVER`（76〜82 行）。`private: true` は `EPRIVATE`（15〜21 行）。どちらも終了 code 1、既存の失敗の形。
- access: `--access` の値を渡す。無い時に何を渡すかは未合意である（12.8 の 5。libnpmpublish の既定は `public`（26 行）、npm CLI の設定の既定は null（npm の `publish.js` 153 行））。scope の無い package の `restricted` は `EUNSCOPED`（38〜43 行）。
- dry-run: 検査・pack・ping までを行い、`publish` を呼ばない（npm の `publish.js` 161〜163 行と同じ）。PUT は 0 件。結果は `ok: true`、`dryRun: true`。
- proxy: npm-registry-fetch は `opts.httpsProxy`・`opts.proxy`・`opts.noProxy` を使う（`index.js` 123〜124 行。`noProxy` の既定は env `NOPROXY`、`default-opts.js` 8 行）。直接の CLI の経路は、@npmcli/config が読んだ値を渡す。登録済みの経路は host の `.npmrc` を読まないので、proxy をどこから取るかが要る（12.8 の 4）。

#### 12.4.6 2FA（EOTP）

- registry が 401 と、`otp` を含む `www-authenticate` を返すと、npm-registry-fetch は `code: 'EOTP'` の error を投げる（`check-response.js` 75〜83 行、`errors.js` 55 行）。
- 葉は `otpPrompt` を渡さない（`index.js` 143 行の分岐に入らない）。再試行も、端末への問合せも、browser の起動もしない。npm CLI も、端末で無い時は error をそのまま投げ直す（npm の `lib/utils/auth.js` 10〜12 行）。
- 結果: 終了 code 1、`{ok:false, …, error}`。`--otp` などの引数も、分ける識別子も足さない（3.9、U-4、U-8 のまま）。

#### 12.4.7 結果とエラー

| 事 | HTTP | 終了 code | 結果 |
|---|---|---|---|
| 成功 | ping（省かない時）と PUT | 0 | `ok: true`。key は現行のまま |
| dry-run の成功 | ping（省かない時）だけ | 0 | 同じ |
| 使い方の誤り | 0 件 | `EXIT.USAGE` | 現行のまま |
| 登録済みの経路の拒否（3.5、K-08b、K-10） | 0 件 | 1 | 現行の文のまま（文の中の「npm は起動していない」は 12.8 の 7） |
| lifecycle script の在る dir（12.5） | 0 件 | 1 | `ok: false`、`error` に script の名前 |
| ping の失敗 | ping だけ | 1 | 現行の文で始まる |
| publish の失敗（EOTP・E401・E403・E409 など、時間切れ） | PUT まで | 1 | `error` は「npm publish が失敗: 」に、error の `code` と message の先頭の数行を伏せた物を続ける |

現行との相違点:

- `error` の細部は、npm CLI の stderr の先頭の数行から、library の error の `code` と message へ変わる。key と、先頭の「npm publish が失敗: 」は変えない。
- 「npm が PATH に無い」（終了 code 4）は起きなくなる。manifest の終了 code 4 の宣言（2.2）の扱いは 12.8 の 6。
- `addSecret` と redaction（5 章）は変えない。library の error の message・header に Token が入らない事は、実装の時に合成の値で確かめる（未検証）。

### 12.5 dir の pack と lifecycle script【提案】

現行（npm CLI）が dir の publish で走らせる script【照合】: `prepublishOnly`（npm の `publish.js` 92〜99 行）、`prepack`（libnpmpack 19〜28 行）、`prepare`（pacote の `dir.js` 30〜55 行）、`postpack`（libnpmpack 45〜58 行）、`publish`・`postpublish`（npm の `publish.js` 171〜185 行）。tarball の publish では走らない（どれも dir の時だけ）。

直接 API は script を走らせない（shell の子 process になる）。黙って無視しない:

| 案 | 動き | 採否 |
|---|---|---|
| L1 | dir の manifest の `scripts` に上の 6 つのどれかが在る時は、pack の前に断る。終了 code 1、`error` に script の名前と「build 済みの tarball を target に渡す」の案内を書く。HTTP は 0 件 | 【提案】 |
| L2 | 明示の指定で、走らせずに続ける | 不採用。新しい公開の引数になる |
| L3 | script を走らせる | 不採用。本人確定に反する |

L1 の相違点: 今まで dir の publish で script に依って build していた package は、そのままでは publish できなくなる。利用者は先に自分の手元で tarball を作って渡す（tarball の publish は script が無いので、動きは変わらない）。

file の選択と archive:

- 案 P1【提案・未検証】: npm-packlist に、Arborist の tree の代わりの最小の object（`path`・`package`・`isProjectRoot`、workspace 無し、`edgesOut` は空）を渡して file の一覧を得て、tar の library で gzip の archive を memory に作る（pacote の `dir.js` 76〜78 行と同じ組）。npm-packlist が tree を読む所は `lib/index.js` の 204・276・357〜396 行に在る。`bundleDependencies` を持つ package は、依存の辺が要るので L1 と同じ形で断る。
- 案 P2: @npmcli/arborist の `loadActual` を使う。arborist の子 process の有無を照合していないので、照合が済むまで採用しない。
- 案 P3: dir を受けない。公開の `<target>` の契約を変えるので不採用。
- npm CLI が作る tarball と bytes が同じになるかは確かめていない。P1 が成り立たない時の扱いは 12.8 の 3。

### 12.6 共通（#96 の静的 binding）との境界（案として分ける）

- この章が変えるのは葉の中だけである。Server から葉への受渡し（stdin の 1 行の JSON、env `SUPERBASH_PROJECT_STATE`、葉の宣言 `targetBinding.credentialRef: "npm"`）は 3.2・3.4 のまま。
- 新しい公開の MCP の tool、保存のキー、credential の型は、この章では足さない・決めない。
- sandbox: 一時の dir への書込みが要らなくなるので、U-3（`$TMPDIR` の下に書けるか）は登録済みの経路では問いで無くなる。葉の process 自身が registry へ HTTP を出す事を sandbox が許すかは確かめていない（現行は同じ sandbox の中の npm の子 process が出している）。共通の側の確かめとして分ける。

### 12.7 既存の条件との対応

| 条件 | 第 4 版 | 直接 API の案 |
|---|---|---|
| npmjs 固定・他の registry へ送らない（U-1、K-08b・K-09） | npm の引数と一時の設定で固定 | 設定 object を 2 項目に限る + 送る前の宛先の検査（12.4.3 の (a)）。期待は変えない |
| host の認証へ fallback しない（K-10） | env の除外と `--userconfig`・`--globalconfig`・`--prefix` | host の設定を読まない。期待は変えない |
| 使用時検証（3.5） | `checkCredential` | 変えない |
| S-1〜S-6（3.6） | 一時の file の条件 | file を作らないので、file に関する条件は対象が無くなる。argv・env に載せない条件は残る |
| 2FA（3.9） | 失敗として返す | 同じ（12.4.6） |
| 非露出（5 章） | redactor | 同じ。library の error の確かめは未検証 |
| 直接の CLI（3.2） | host の npm の設定を npm CLI が読む | 同じ設定を library で読む（12.4.3 の (b)） |

#108・#165 の試験は npm CLI の stub を PATH に置く形と読める（11 章）ので、直接 API では試験の手段（HTTP の受け口）が変わる。試験の改訂は別の担当で、この章は試験 code を変えない。

### 12.8 未合意点

1. Node の版: B（互換の組）で現契約を保つか、A（npm 10.9.4 の組）で engines を狭めるか（12.3）。
2. lifecycle script の在る dir を断る L1 でよいか（12.5）。
3. dir の pack の P1 が成り立たない時、arborist を照合して P2 にするか。
4. 登録済みの経路の proxy を、env（`HTTPS_PROXY`・`NO_PROXY` など）だけから取るか、host の `.npmrc` の proxy の項目だけを読むか。後者は「host の設定を読まない」の例外になる。
5. `--access` が無い時に library へ渡す値（12.4.5）。
6. 終了 code 4 の宣言を残すか（12.4.7）。
7. 拒否の `error` の文の「npm は起動していない」を変えるか。文言の変更は公開の結果の値に当たるので、この章は変えていない。
8. 直接の CLI の経路（12.4.3 の (b)）も同じ時に直接 API にするか、登録済みの経路を先にするか。本人確定は「全部」なので、この章は両方を対象にした。
9. 依存を `packages/commands` の `dependencies` にするか、esbuild で束ねるか。

### 12.9 承認された時に置き換える所

- 2.1 の「起動する外部 process」「npm の stdin」の行、2.2 の「受けた env をそのまま npm へ渡す」。
- 3.1 の【提案】の (2)(3)、3.6（S-1〜S-6）、3.7 の K-08b の「npm を起動せずに」の言い方、4 章・6 章の「npm を起動しない」を条件にした期待（「HTTP を出さない」へ）。
- 11 章の対応表（#111 の `credential.ts` 69〜143 行の行）。

### 12.10 この章で行っていない事

- 実装、試験 code の変更、試験の実行、build、library の実行、実の registry への要求、実の秘密・実の認可の使用、push、PR。
- 12.1 の「照合の限界」に書いた source の読取り。

### 12.11 Sam のレビューによる修正（指示 `bb-8ho51s`、送り主 sam-http）

この節は 12.1〜12.10 の後に書いた。食い違う所は、この節が優先する。12 章の全体は、まだ承認されていない。下の「指示で決まった事」は、`bb-8ho51s` が向きを指示した事で、仕様の本文（1〜11 章）への反映は 12.9 のまま未実施である。

#### 12.11.1 指示で決まった事と、置き換える所

| 事 | 指示で決まった向き | 置き換える所 |
|---|---|---|
| Node の版 | `node >=18` の契約を保つ。B（互換の組）を使う | 12.3 の比較、12.8 の 1 |
| 子 process | npm CLI・tar CLI・その他の子 process を、登録済みの経路でも直接の CLI の経路でも起こさない。両方の経路を残す | 12.8 の 8 |
| dir の lifecycle script | 黙って省かない | 12.8 の 2 の「黙って無視する」側の選択肢 |
| `--access` が無い時 | 既存の `null` を保つ。`public` にしない | 12.4.5、12.8 の 5 |
| 公開の key と終了 code | 変えない。届かなくなるのは「npm が PATH に無い」の code だけ | 12.4.7、12.8 の 6 |
| 新しい I/F | 未合意の新しい I/F を確定しない | 12.6 |

#### 12.11.2 B の組の照合【照合】

行った事: 一時の dir で `npm install --ignore-scripts` を行い（libnpmpublish 9.0.9、npm-registry-fetch 17.1.0、tar 6.2.1、npm-packlist 8.0.2、@npmcli/config 8.3.4、semver）、入った 135 個の package を、検査の script（`.scratch/sb106-direct-api/check-b.js`）で読んだ。library の関数は呼んでいない（検査の script が呼ぶのは `semver.satisfies` だけ）。検査を動かした Node は v24.16.0 で、Node 18 では動かしていない。

| 入口 | 静的な `require` で届く file | package | `child_process` の `require` |
|---|---|---|---|
| libnpmpublish 9.0.9 | 356 | 69 | 0 |
| npm-registry-fetch 17.1.0 | 215 | 51 | 0 |
| tar 6.2.1 | 42 | 5 | 0 |
| npm-packlist 8.0.2 | 10 | 5 | 0 |
| @npmcli/config 8.3.4 | 137 | 39 | 1 |

- @npmcli/config の 1 件の道筋: `@npmcli/config/lib/index.js` → `@npmcli/package-json/lib/index.js` → `lib/normalize.js` → `@npmcli/git/lib/index.js` → `lib/spawn.js` → `@npmcli/promise-spawn/lib/index.js`。
  - `normalize.js` の `require('@npmcli/git')` は 390 行で、`gitHead` の step の中に在る。@npmcli/config が呼ぶのは `pkgJson.normalize(p)`（`index.js` 676 行）で、既定の `normalizeSteps`（`@npmcli/package-json/lib/index.js` 27〜36 行）に `gitHead` は無い。
  - つまり、読んだ範囲では、既定の呼び方でこの `require` は実行されない。ただし静的には届くので、束ねた成果物には子 process を起こす code が入る。
- `child_process` の語を含む package は 3 個（@npmcli/promise-spawn 7.0.2、cross-spawn 7.1.2、foreground-child 3.3.1）。libnpmpublish・npm-registry-fetch・tar・npm-packlist の入口からは、静的な `require` で届かない。
- network の組み込み module（`http`・`https`・`net`・`tls`・`dns`）に届くのは libnpmpublish と npm-registry-fetch だけである。
- engines が Node 18.0.0 を含まない package は 2 個。
  - `@sigstore/protobuf-specs@0.3.3`（`^18.17.0 || >=20.5.0`）。`@sigstore/bundle@2.3.2` の指定は `^0.3.2` で、0.3.2 の engines は `^16.14.0 || >=18.0.0`（`npm view`）。0.3.2 に固定すれば外れる。libnpmpublish の `publish.js` は 10 行で `./provenance` を読み込み、`provenance.js` は 1 行で `sigstore` を読み込むので、provenance を使わなくても読込みは起きる。
  - `encoding@0.1.15`（`>=20.0.0`）。`minipass-fetch` の `optionalDependencies` で、`lib/body.js` 10〜15 行は `try` の中で読み込み、失敗を後へ送る。入れなくても読込みは通る形である。
- engines の宣言が無い package は 26 個で、Node 18 で動くかは確かめていない。
- 検査の限界: 文字列の `require('…')` だけを追った。変数を使う `require`、`import()`、`process.binding` は拾わない。解決できなかった名前は `supports-color` と `bluebird`。

#### 12.11.3 dir の lifecycle script【提案】

- dir の `package.json` の `scripts` に `prepublishOnly`・`prepack`・`prepare`・`postpack`・`publish`・`postpublish` のどれかが在れば、pack の前に断る（L1）。HTTP は 0 件。
- 断り方は、既存の「`publishConfig.registry` が指定の registry と違う」（`npm.ts` 120〜122 行の `FailError`）と同じ形にする。終了 code は `EXIT.FAIL`（1）で、新しい code も key も足さない。文の例: `package に lifecycle script（prepack）が在るので、dir からは publish しない。先に tarball を作り、その tarball を target に渡す`。
- 準備済みの tarball の経路: 利用者が自分の環境で `npm pack` を行い、出来た `.tgz` を target に渡す。この時の `npm pack` は superbash の外の操作で、葉は何も起こさない。tarball の publish は、引数・結果の key・終了 code が現行と同じである。
- 現行との違い: 現行は `npm publish <dir>` が lifecycle script を走らせる。L1 では、該当の script を持つ dir の publish が、成功から終了 code 1 の失敗に変わる。script の無い dir は変わらない。この変化を受け入れるかは未合意（12.11.9 の 2）。

#### 12.11.4 `--access`【提案】

- 既存: `--access` が在る時だけ argv に足し（`npm.ts` 129 行）、結果は `access: values.access ?? null`（146 行）。
- libnpmpublish 9.0.9 の `publish.js` は、既定の `access: 'public'`（26 行）の後に呼ぶ側の `opts` を展開する。葉は `access: values.access ?? null` を必ず渡し、既定の `public` を使わせない。この時、送る本体の `access` は `null` になる（88〜95 行）。
- npm 10.9.4 の `lib/commands/publish.js` 154 行は `opts.access === null` を `default` と表示する。npm CLI も、未指定の時は `null` を渡す形である。
- 読んでいない所: `publish.js` 201〜219 行（`opts.access !== 'public'` の分岐）の全体。

#### 12.11.5 公開の key と終了 code

- 終了 code の定義は `errors.ts` の `EXIT`（OK 0、FAIL 1、USAGE 2、BUSY 3、ENV 4）で、変えない。`toolconfig.json` の宣言も変えない。
- 届かなくなるのは `npm.ts` 112 行の `EnvError('npm が PATH に無い')`（code 4）だけである。code 4 の定義と宣言は残す。
- tar が PATH に無い時（`npm.ts` 43 行の後）の現行の扱いは、この節では読んでいない。
- 結果の key（`ok`・`access`・`pingSkipped`・`name`・`version`・`error` など）は変えない。失敗は `{ ok: false, ...base, error }` と終了 code 1 のままで、`error` の中身だけが npm の stderr の先頭から library の `code` と `message` に変わる。

#### 12.11.6 proxy: 既存と直接 API の比較

| 出所 | 既存（登録済みの経路） | 直接 API（B の組） |
|---|---|---|
| env の `HTTPS_PROXY`・`HTTP_PROXY`・`NO_PROXY` | 除かない（`credential.ts` 69〜87 行の `isolatedEnv` が除くのは `npm_token`・`node_auth_token` と、認証・設定 file・registry を指す `npm_config_*`） | `@npmcli/agent` 2.2.2 の `lib/proxy.js` 13〜15・69〜74 行が env の `https_proxy`・`http_proxy`・`proxy`・`no_proxy` を自分で読む |
| env の `npm_config_proxy`・`npm_config_https_proxy`・`npm_config_noproxy` | 除かない（`isAuthConfigKey` の語に当たらない）。npm が読む | library は読まない。npm-registry-fetch 17.1.0 の `index.js` 123〜124 行は `opts.noProxy` と `opts.httpsProxy`（無い時は `opts.proxy`）を使う |
| host の `.npmrc` の proxy の項目 | 読まない（`--userconfig`・`--globalconfig`・`--prefix` を一時の dir へ向ける。`credential.ts` 135〜136 行） | 読まない |

- 合う所: env の `HTTPS_PROXY` などは、何も足さずに既存と同じに効く。host の `.npmrc` の proxy は、既存も読んでいないので、読まない。12.8 の 4 の「host の `.npmrc` の proxy の項目だけ読む」案は取り下げる。
- 秘密の経路: Token は `Authorization` の header で、npmjs への TLS の中を通る。proxy の指定は Token の宛先を変えない。proxy の URL に認証が入っている時の `error` の伏せ方は、確かめていない。
- 未合意として残るのは、`npm_config_proxy` など 3 つの env を葉が読んで `opts` に渡すか（既存の動きを保つ）だけである（12.11.9 の 5）。直接の CLI の経路の proxy は、設定の読み方（12.11.8）に従う。

#### 12.11.7 private registry の MCP の利用と、#96 との接合

- 明示する事: 葉に `targetBinding: {credentialRef: "npm"}` を付けると、Server は実行引数の意味を見ずに、登録の無い実行を葉を起こす前に `not_registered` で止める（4.1）。MCP から `npm publish` で private registry へ出す既存の使い方（host の `npm login` に依る）は、ここで止まる。**葉の中だけを変えるこの章の案では、3.7 の【決定】「既存の他の registry への publish の機能は廃止しない」を満たせない。** 12.6 の「葉の中だけを変える」は、この点で足りない。
- 実装の現状: `origin/integration/80-12-3-npm-use` の `packages/superbash/src` に、`targetBinding`・`not_registered`・`credentialRef` の語は 0 件だった（2026-12-31 の `git grep`）。止まるのは仕様（4.1）の上の事で、実装で観察した事ではない。
- 接合の最小の案【提案・未合意】（新しい I/F は確定しない）:
  1. Server は、既存の共通の I/F（stdin の JSON、`SUPERBASH_PROJECT_STATE`）の中で、登録済みの資格情報を「在れば渡す」。無い時も葉を起こす。
  2. 葉は、宛先の registry を確定する（明示の `--registry`、`publishConfig`、scope の registry、既定の順）。
  3. 確定した registry が npmjs の時だけ、登録済みの資格情報を必須にする。無ければ HTTP 0 件で断り、host の認証へ fallback しない。
  4. 確定した registry が npmjs でない時は、受けた登録済みの Token を library の `opts` に入れない。`opts` に無い値は送れないので、他の registry への送信は 0 件になる。認証は host の設定のその registry の項目だけを使う。
- この案が既存の決定と当たる所:
  - 3.2 の「MCP の経路で、stdin の資格情報が足りない時は必ず失敗にする。host の認証へ fallback しない」（指示 `bb-nao5l7`）。案では、npmjs については保ち、他の registry については host の認証を使う。これは既存の決定の変更で、承認が要る。
  - 4.1 の `not_registered`。案では、葉を起こす前には止めず、npmjs の時に葉が断る。code の名前と出す所が変わる。
  - 「在れば渡す」を既存の宣言だけで表せるかは未確認である。`targetBinding` の意味を全部の葉で変えるか、宣言に項目を足すかのどちらかになり、後者は新しい I/F である。`SUPERBASH_PROJECT_STATE` の既存の値で表せるかも確かめていない。
- 既存の道具の利用可否の表示との差: `tools_list` の `available`・`unavailable_reason` は、toolset の宣言の値で、Server は判定しない（`config.rs` 73〜81 行、`apps.rs` 45 行の説明「実行も認証の判定もしない」。`develop` `6d378b9`）。登録の有無も宛先の registry も映さない。上の案では、publish が通るかは実行の時の registry で決まるので、表示からは分からない。この章は表示を変えない。

#### 12.11.8 直接の CLI の経路と、設定の読み方

- 直接の CLI の経路（env `SUPERBASH_PROJECT_STATE` が無い起動）も、npm CLI・tar CLI を起こさない。host の設定を使う現行の動き（3.2）は残す。
- 12.4.3 の (b) は @npmcli/config を使う案だった。12.11.2 のとおり、@npmcli/config 8.3.4 からは `child_process` に静的に届く。
  - C1: @npmcli/config を使う。読んだ範囲では既定の呼び方で届かないが、成果物に子 process を起こす code が入る。
  - C2: @npmcli/config を使わず、葉が `.npmrc`（project・user）と `npm_config_*` から、要る項目（`registry`、`@scope:registry`、`//host/path:_authToken` など、proxy の 3 項目）だけを読む。npm の設定の解決（`${VAR}` の展開、global の設定、層の順）と細部が違い得る。
- 「子 process 禁止」を成果物にも当てるなら C2 になる。項目の範囲と、npm との違いの許容は未合意である（12.11.9 の 1）。

#### 12.11.9 未合意点（12.8 を置き換える）

1. 直接の CLI の経路の設定の読み方: C1 か C2 か。C2 の時に読む項目の範囲。
2. lifecycle script を持つ dir の publish が失敗に変わる事（L1）を受け入れるか。
3. dir の pack: npm-packlist 8.0.2 に最小の object を渡す案（P1）が成り立つか。成り立たない時の手段。@npmcli/arborist は照合していない。
4. #96 との接合: 「在れば渡す」の表し方と、`bb-nao5l7` の fail closed を npmjs に限る変更（12.11.7）。
5. `npm_config_proxy`・`npm_config_https_proxy`・`npm_config_noproxy` を葉が読むか。
6. 拒否の `error` の文の「npm は起動していない」を変えるか。この章は変えていない。
7. 配布の形。現行の `packages/commands` は `private: true`、`files` は `.manifest/` と `tools/`、実行時の `dependencies` は無く、`scripts/build.mjs` が esbuild で `bundle: true`・`platform: 'node'`・`format: 'esm'`・`target: 'node18'` の 1 file にする。現行の形に合うのは束ねる方だが、決めていない。CommonJS の依存を ESM に束ねられるか、遅延の `require`、ライセンスの表示、成果物の大きさは確かめていない（build は行っていない）。`dependencies` にする時は、配布物と install の手順が変わる。
8. `@sigstore/protobuf-specs` を 0.3.2 に固定する手段と、`encoding` を入れない手段（lockfile か `overrides` か）。

#### 12.11.10 この節で行っていない事

- 実装、試験 code、試験の実行、build、push、PR、実の registry への操作、秘密を使う操作。
- Node 18 での読込み。library の関数の呼出し。B の組の `auth.js`（registry ごとの認証の選び方）の読取り。engines の無い 26 個の確認。
- 1〜11 章の本文と 12.1〜12.10 の本文の書換え。

### 12.12 本人の確定による改訂（ADR 0002。Sam レビュー済）

この節が、npm の利用の正本である。1〜11 章と 12.1〜12.11 のうち、この節と食い違う記述（host の設定・認証を使う旧い案を含む）より、この節が優先する。決定の正本は `docs/adr/0002-npm-no-host-information.md`（ADR 0002）である。1〜11 章と 12.1〜12.11 の本文は書き換えていない（撤回済みの所と改める所は 12.12.2 に示す）。

#### 12.12.1 確定した事【ADR 0002】

本人の発言（2026-12-31、時刻は JST。Sam の中継による引用）:

- 09:50:19『全部内部でコマンド実行前提は禁止にしたはずだけど』
- 10:21:48『マシン上の情報は一切使わない。private registory情報も、設定上で受付する方式』
- 10:23:28『npmのコマンド設定のフローで整理できると考えて良いのね？』
- 10:24:30『verdaccio箱有名じゃないほうが良いんじゃないの？』（製品の固有名を使わない趣旨）

確定した事:

- host の上の設定・環境変数・credential helper を参照しない。host の認証へ fallback しない。package の内容の読取りは別である（D1）。
- MCP 経由でも直接の使用でも、外部の CLI を起こさない（D2）。
- 使うのは、登録済み（共通の stdin）の 1 件の資格情報と、その設定の registry だけである。registry の URL・接続の設定・資格情報は、設定・登録の共通の I/F から受ける（D3）。
- 明示の registry の引数が在る時は、登録先との一致を検証する。不一致と未登録は、HTTP 0 件で拒否する（D4）。
- ADR 0001 の、接続元キーと同じ command に 1 件、を維持する（D5）。
- Private Registry の認証の取得の仕組みと入力のフィールドは #101 の仕様で決める。Token の手入力の禁止を無断で変えない（D6）。
- proxy に env と host の設定を使わない。必要が在れば設定の提案だけを行う（D7）。
- 「npmjs に限る」は「登録先との一致」へ改める（D8）。
- host の設定を読む案・資格情報を任意にする案・host の認証へ fallback する案は、撤回済みである（D9）。
- 既存の npm コマンドの同じ設定のフローで、区分と registry の URL を受け付ける。公開の設定・型・表示の区分は npmjs と Private Registry の 2 つで、製品の固有名を固定しない。Verdaccio は最初の実装・検証の対象で、公開の設定・型・表示にはその名前を入れない。個別の製品名への公開の依存と、別の command は要らない（D10）。
- 既存の公開の引数と結果は維持する。

#### 12.12.2 撤回済みの所と、改める所

| 所 | 旧い記述 | 扱い |
|---|---|---|
| 12.11.8、12.4.3 の (b) | C1（@npmcli/config を使う）・C2（葉が `.npmrc` と `npm_config_*` を読む）。直接の CLI の経路で host の設定を使う現行の動きを残す | 【撤回済み】。host の設定を読まない |
| 12.11.7 の接合の案 1〜4 | 資格情報を「在れば渡す」。npmjs でない時は host の設定のその registry の項目で認証する | 【撤回済み】。資格情報は必須で、host の認証は使わない |
| 12.11.6 | env の `HTTPS_PROXY`・`HTTP_PROXY`・`NO_PROXY` は既存と同じに効く | 【撤回済み】。proxy に env を使わない |
| 12.11.9 の 1・4・5 | C1 か C2 か。「在れば渡す」と fail closed を npmjs に限る変更。`npm_config_proxy` などを葉が読むか | 問いで無くなった。2・3・6・7・8 は、技術の検証として別に扱う（12.12.5） |
| 3.2 | env `SUPERBASH_PROJECT_STATE` が無い起動（直接の CLI）は、host の npm の設定を使う現行の動きを維持する | 改める。直接の使用でも host の設定を使わず、登録済みの 1 件だけを使う。受ける手順は未決（12.12.5） |
| 3.1、3.7、U-1 | 登録済みの資格情報の利用は npmjs（`https://registry.npmjs.org/`）に限る | 改める。登録先の registry との一致にする |
| 3.4、3.5 の 3 | credential の `registry` は `https://registry.npmjs.org/` の固定 | 型と項目は #101 と共通の I/F で決める。この節は型を確定しない |
| 3.7 | 既存の他の registry への publish（host の `npm login` に依る経路）を残す手段は【共通】routing | host の `npm login` に依る経路は使わない。他の registry は、同じ npm の設定のフローで、区分 Private Registry と URL を登録して受ける。3.7 の【決定】の文の改め方は未決（12.12.5） |

#### 12.12.3 登録先の固定（registry の選択と検証）

ADR 0002 の 4 章による。宛先は登録済みの registry の URL（登録先）に固定し、他の情報で上書きしない。

1. 葉は、共通の stdin から登録済みの資格情報を 1 件受ける。受けられない時（未登録を含む）は、HTTP 0 件で拒否する。
2. 宛先は、受けた登録の registry（登録先）だけである。区分が npmjs の時も Private Registry の時も、同じ手順で扱う。葉は製品の固有名で分岐しない。
3. `package.json` の `publishConfig.registry`、明示の `--registry`、`--@scope:registry` は、値が在る時に登録済みの URL と比べる（既存の `sameRegistry` の比べ方）。不一致の時は、HTTP 0 件で拒否する。一致した時も、宛先は登録先のままである。これらは、宛先を上書きする情報にしない。`--registry` と `publishConfig.registry` の食い違いの既存の確かめは保つ。
4. scope の registry の設定は、新しく足さない。
5. ping と publish の HTTP は、登録先だけへ出す。資格情報は登録先だけへ送る。
6. 読まない物: host の `.npmrc`（user・global）、project（package の dir）の中の `.npmrc`、`npm_config_*`、`NPM_TOKEN`、`NODE_AUTH_TOKEN`、proxy の env、credential helper。
7. 読む物: 引数、共通の stdin、package の内容（`package.json`、tarball、dir の file）。dir の中の `.npmrc` は、設定情報としては読まない。
8. 結果の key（name・version・registry・target・tag・access・dryRun・pingSkipped・ok・error）と、拒否の形（終了 code 1、既存の失敗の形）は変えない。

#### 12.12.4 ADR 0001 から出る帰結

- 同じ接続元キーと `npm` の資格情報は 1 件（ADR 0001 D3）なので、1 つの接続元キーから出せる registry は 1 つである。2 つ以上の registry への拡張は未決である（12.12.5）。
- 葉の宣言 `targetBinding: {credentialRef: "npm"}` による、未登録の時の `not_registered`（4.1）は、D4 の「未登録は拒否」と同じ向きである。12.11.7 が書いた「Private Registry への既存の使い方が止まる」は、登録で受ける事で解く。

#### 12.12.5 未決の点と、別に扱う物

未決の点:

1. #101 の登録の型と、Private Registry の認証の取得の仕組み・入力のフィールド（#101 の仕様で決める）。
2. 区分（npmjs・Private Registry）と registry の URL を受ける項目の名前・型・値の表記。credential の型の `registry` の固定の値を改める事を含む。接続の設定の項目。
3. proxy の設定を持つか、持つ時の項目。
4. 直接の使用の時に、登録済みの資格情報を共通の stdin で受ける具体の手順。
5. 1 つの接続元キーから 2 つ以上の registry へ出す拡張。
6. 3.7 の【決定】「既存の他の registry への publish の機能は廃止しない」の文の改め方。

別に扱う技術の検証（この節は決めない）:

- 配布の形、dir の pack、lifecycle script、拒否の文、依存の固定（12.11.9 の 2・3・6・7・8）。
- Node の互換。
- library が env の proxy を読まないようにする手段（確かめていない）。

#### 12.12.6 この節で行っていない事

- 実装、試験 code、試験の実行、build、実の registry への操作、秘密を使う操作。
- 1〜11 章と 12.1〜12.11 の本文の書換え。#101 の仕様の変更。

## 13. 第 6 版の改訂案: 区分 Private Registry の利用と、host の情報・子 process を使わない具体の I/F（T5/E5。未承認）

- 出所: Board の指示 `bb-gfdp54`（送り主 sam-http）。基点は PR #170 の head `ee1087e`、branch は `docs/106-npm-private-use-spec`（local だけ）である。
- この章は、12.12（ADR 0002）を前提に、利用の側の具体の I/F と独立試験の差分を 1 つにまとめる。全部が【提案】で、Sam のレビューを受けていない。1〜12 章の本文は変えていない。
- 12.12 と ADR 0002 が正本である。この章がそれらと食い違う時は、12.12 と ADR 0002 が優先する。この章は ADR を足さない・変えない。
- 範囲の外: 登録の方式と実装（#101）、追加の外部の権限、実の publish、実の秘密、新しい ADR、製品 code、試験 code。
- この章で使う印: 【本人決定】は ADR 0002 の D1〜D10 と 4 章に書かれている事。【#101 候補】は PR #172 の head `b2c186d1ddc0ecd5a7f519b8fb8a8343aa48a877` の `docs/specs/npm-credential-registration.md` に書かれている、未承認の技術案。【提案】はこの章の案。【未確認】は、この作業で確かめていない事。

### 13.1 本人決定と、未承認の候補の区別

| 事 | 【本人決定】（ADR 0002） | 【#101 候補】（PR #172 の 12.5.3。Q-J・Q-K は Sam の決定待ち） | この章の扱い |
|---|---|---|---|
| 区分 | npmjs と Private Registry の 2 つ。製品の固有名を固定しない（D10） | `kind: "private-registry"` | 候補の値を仮に使う。値の確定は #101 |
| 型と項目 | 決めていない（6 章の未決。D6 は #101 で決めると書く） | `PrivateRegistryCredentials`（`kind`・`registry`・`token`・`expiresAt`）と、`kind` で分ける union | 候補として受ける形を書く（13.2）。確定しない |
| Private Registry の期限 | 書いていない | `expiresAt` は string か null。null は期限不明で、無期限の保証では無い | 候補に合わせた検査の案を書く（13.4） |
| npmjs の GAT の期限 | 書いていない | 必須のまま（#101 の 6 章の N-2 を変えない） | 維持する（3.8 のまま） |
| 宛先 | 登録先に固定。明示の値は一致を検証し、不一致と未登録は HTTP 0 件で拒否（D4、4 章） | 利用の側は `registry` との一致の検証に使う | 12.12.3 のまま。比べ方の細部だけ足す（13.5） |
| host の情報 | 使わない。fallback しない（D1・D7・D9） | fallback は無い | 読まない物を操作ごとに書く（13.6、13.7） |
| 外部の CLI | 起こさない（D2） | 対象の外 | 子 process は 0 件（13.6、13.7） |
| 既存の引数と結果 | 維持する（5 章） | 対象の外 | 維持する（13.9） |

差が在る所: ADR 0002 は型・項目の名前・期限の表記を決めていない。`kind` の値、`expiresAt: null` の意味、union の形は、どれも【#101 候補】で、本人決定では無い。#101 が変えた時は、この章の 13.2〜13.4 はそれに従う（U-9 と同じ扱い）。

### 13.2 葉が受ける credential の形（候補）

stdin の 1 行の JSON（3.4）は変えない。`credentials` は、`kind` で分ける。

```ts
// 【#101 6 章】現行の型のまま（PR #172 の 12.5.3 は NpmjsGranularCredentials と呼ぶ）
type NpmjsGranularCredentials = {
  kind: "granular";
  registry: "https://registry.npmjs.org/";
  token: string;
  targetType: "package" | "scope";
  targetName: string;
  permission: "read-write";
  expiresInDays: number;
  expiresAt: string;            // 必須。null は受けない
};

// 【#101 候補】PR #172 の 12.5.3（未承認）
type PrivateRegistryCredentials = {
  kind: "private-registry";
  registry: string;             // 登録した registry の base の URL
  token: string;                // opaque。秘密
  expiresAt: string | null;     // null は期限不明。無期限の保証では無い
};
```

- 葉は `kind` の値だけで分ける。製品の固有名、registry の host の名前、token の形では分けない（D10）。
- 葉は `token` の中身を解析しない（opaque）。
- 上の 2 つに無い `kind` は断る（13.3）。

### 13.3 葉の検査（3.5 を置き換える案）【提案】

順は次のとおり。どれかに通らない時は、HTTP を 1 件も出さない。子 process は、通る時も通らない時も起こさない。

| 順 | 検査 | granular | private-registry |
|---|---|---|---|
| 1 | `token` を読めた時点で、他の出力より先に `addSecret(token)` | 行う | 行う |
| 2 | stdin が 1 行の JSON の object、`credentialRef` が `npm`、`credentials` が object | 行う | 行う |
| 3 | `kind` が 2 つのどちらか。`token` が空で無い文字列 | 行う | 行う |
| 4 | `registry` | `https://registry.npmjs.org/` と同じ | 絶対の URL として読める文字列。URL の中に認証情報（userinfo）が無い |
| 5 | `targetType`・`targetName`・`permission` の型（3.5 の 3） | 行う | 行わない（候補の型に項目が無い） |
| 6 | 期限（13.4） | 行う | 行う |
| 7 | 対象と package の名前の一致（3.5 の 6） | 行う | 行わない（候補の型に対象の項目が無い。登録した利用者の権限は registry が判定する） |
| 8 | 宛先の一致（13.5） | 行う | 行う |

- 7 を private-registry で行わない事の帰結: 登録先の registry の上で、その token が publish できる package の全部が対象になる。npmjs の GAT のような、対象を 1 つの package・scope に限る確かめは、葉の側には無い。これは候補の型から出る事で、この章は項目を足さない。
- 4 の scheme（`http` を受けるか）は、登録の側（#101）の決める事で、この章は決めない（13.11）。

### 13.4 期限【提案】

| `kind` | `expiresAt` | 葉の扱い |
|---|---|---|
| granular | 日時として読める文字列で、実行の時刻より後 | 通す |
| granular | 実行の時刻以前 | 断る（3.8 のまま。猶予は無い。U-11） |
| granular | null・無い・読めない | 断る。npmjs の GAT の期限は必須のままである |
| private-registry | 日時として読める文字列で、実行の時刻より後 | 通す |
| private-registry | 実行の時刻以前 | 断る（granular と同じ比べ方） |
| private-registry | null | 通す。意味は「期限不明」である。葉は、無期限として扱った記録・表示を作らない。registry が token を断った時は、publish の失敗（4.2）になる |
| private-registry | key が無い・文字列だが日時として読めない | 断る（型に合わない） |

- null を通した実行の結果に、新しい key は足さない（U-8）。期限不明である事を stderr の 1 行で知らせるかは未決である（13.11）。
- どの場合も、更新（refresh）、再登録への切替え、host の認証への fallback はしない。

### 13.5 宛先の固定と一致の検証【提案】

12.12.3 の 1〜8 のままである。足すのは次だけである。

- 登録先は `credentials.registry` である。ping と publish の URL は、この値だけから作る。
- 比べる値: 明示の `--registry`、`package.json` の `publishConfig.registry`。値が在る時に、既存の `sameRegistry`（末尾の `/` を除いた文字列の比較。`npm.ts` 49〜52 行）で登録先と比べる。不一致は HTTP 0 件で断る。
- 現行の公開の引数に `--@scope:registry` は無い（葉が npm へ足していた内部の引数である。`npm.ts` 114 行）。直接 API では作らない。比べる対象が生じない。
- `sameRegistry` は、host の大文字・小文字、既定の port、path の正規化を揃えない。登録の側の正規化（PR #172 の 12.4.1。この作業では読んでいない）と、実行の引数の表記が違うだけの時に、不一致として断り得る。断る向きの誤りなので、資格情報が別の宛先へ出る事は無い。比べ方を広げるかは未決である（13.11）。
- redirect: 登録先と違う origin への redirect には従わない。`Authorization` を別の origin へ送らない。
- `Authorization: Bearer <token>` を付けるのは、登録先への publish の要求だけである。

### 13.6 操作ごとの I/F【提案】

| 操作 | 現行（`npm.ts`） | この章の案 | 読む host の情報 | 子 process |
|---|---|---|---|---|
| tarball の manifest の読取り | `tar -xzOf`（42 行） | file を読み、`node:zlib` で展開し、memory の中で `package/package.json` を取る。tar の library を使うか、葉が tar の header を読むかは 13.7 | 無い | 0 件 |
| dir の manifest の読取り | `fs.readFileSync`（39 行） | 同じ | 無い | 0 件 |
| dir の pack | `npm publish <dir>` の中 | 12.11.3 の L1（lifecycle script の在る dir は断る）と 12.5 の P1。どちらも未合意・未検証のままである。dir の中の `.npmrc` は設定として読まない | 無い | 0 件 |
| ping | `npm ping`（72〜77 行） | `GET <登録先>/-/ping`。retry は 0、上限は 10 秒。token を付けない | 無い | 0 件 |
| publish | `npm publish`（144 行） | `PUT <登録先>/<escape した name>`。body は 12.4.5 の形。`Authorization: Bearer <token>` | 無い | 0 件 |
| dry-run | `npm publish --dry-run` | 13.3 の検査、manifest、pack、ping まで行い、PUT を出さない。`ok: true`、`dryRun: true`。token は検査するが、どこへも送らない | 無い | 0 件 |
| 2FA | npm が失敗を返す | registry が 401 と、`otp` を含む `www-authenticate` を返した時は失敗として返す（終了 code 1、`ok: false`）。再試行・入力の要求・browser の起動はしない（3.9、12.4.6、U-4） | 無い | 0 件 |

- `npm.ts` 98〜99 行の `which('npm')` と、40〜41 行の `which('tar')` は要らなくなる。PATH を調べない。
- `pingSkipped`: 宛先が常に登録先に決まるので、ping は常に登録先へ出し、値は false になる。key は残す。
- Private Registry が ping に認証を要る時は、ping が失敗し、publish へ進まない。その時に token を付けて ping するかは未決である（13.11）。
- 2FA の private-registry の側: 登録の側は、OTP の要る利用者の publish を未確認としている（PR #172 の 12.11）。この章も確かめていない。失敗として返す向きだけを決める。
- 未登録: MCP 経由では、Server が葉を起こす前に `not_registered` で止める（4.1、12.12.4）。直接の使用で stdin の資格情報が無い時は、葉が HTTP 0 件で断る。直接の使用で資格情報を受ける手順は未決のままである（ADR 0002 の 6 章）。

### 13.7 library の利用可否と、library の中の host の情報・子 process の懸念

根拠は 12.1・12.11.2・12.11.6 の照合である。この作業では、library の source を読み直していない。library の呼出し、build、Node 18 での読込みもしていない。

| 部品 | 版 | 可否 | 根拠と懸念 |
|---|---|---|---|
| npm CLI、tar CLI | — | 不可 | 子 process である（D2） |
| libnpmpack、pacote | 8.0.1、19.0.1 | 不可 | dir の pack が `prepare` を `runScript` で走らせる。`promise-spawn`・`@npmcli/git` を含む（12.1、12.2） |
| @npmcli/config | 8.3.4 | 不可 | host の設定を読む為の部品で、使う所が無い（D1）。`child_process` へ静的に届く道が 1 件在る（12.11.2） |
| @npmcli/arborist | 8.0.1 | 不可（未照合） | 子 process の有無を照合していない（12.5 の P2） |
| tar（library） | 6.2.1 | 可（候補） | `child_process` へ静的に届かない。network の組み込み module へ届かない（12.11.2） |
| npm-packlist | 8.0.2 | 条件つき | `child_process` へ静的に届かない。Arborist の tree の代わりの object を渡す P1 は未検証（12.5） |
| libnpmpublish | 9.0.9 | 条件つき | `child_process` へ静的に届かない。HTTP は npm-registry-fetch を通るので、下の行の懸念を継ぐ。provenance を使わなくても `sigstore` を読み込む。`@sigstore/protobuf-specs` の版の固定が要る（12.11.2） |
| npm-registry-fetch | 17.1.0 | 条件つき（今のままでは採れない） | `child_process` へ静的に届かない。`@npmcli/agent` 2.2.2 の `lib/proxy.js` が、env の `https_proxy`・`http_proxy`・`proxy`・`no_proxy` を自分で読む（12.11.6）。これは D1・D7 に反する。止める手段は確かめていない（12.12.5）。B の組の `auth.js` は読んでいない（12.11.10） |

HTTP の出し方の候補:

- H1: libnpmpublish と npm-registry-fetch を使う。library が env の proxy を読まないようにする手段を、source と合成の試験（13.10 の K-41）で確かめた後に限る。確かめられない時は採らない。
- H2: 葉が Node の組み込みの `node:https`・`node:http` で、ping の GET と publish の PUT を直接出す。body（`dist-tags`・`versions`・`_attachments`。12.4.5）は葉が組む。`@npmcli/agent` を通らない。懸念: body の形の互換を葉が持つ事、integrity の計算、Node の組み込みが env の proxy を読まない事【未確認】（Node の版ごとの差を含む）。
- どちらを採るかは未決である（13.11）。どちらでも、設定の loader は呼ばず、host の `.npmrc` と `npm_config_*` は読まない。

静的な照合の限界は 12.11.2 のままである（変数を使う `require`、`import()` は拾っていない）。成果物に子 process を起こす code が入らない事は、束ねた成果物の検査で確かめる事で、未実施である。

### 13.8 非露出

5 章のまま。足すのは次である。

- token は、memory の中と、登録先への publish の要求の `Authorization` の header だけに在る。file、argv、env、結果、stdout、stderr、log に載せない。一時の file は作らない。
- private-registry の token も、読めた時点で `addSecret` に足す（13.3 の 1）。既存の形による伏せ（`npm_` で始まる形など。2.3）は opaque な token には当たらないので、伏せるのは `addSecret` の値の一致に依る。`addSecret` は長さ 4 以上の値だけを伏せる（2.3）。それより短い token の扱いは未決である（13.11）。
- 失敗の `error` に、HTTP の応答の本文・header をそのまま入れない。入れる時は redactor を通す。registry が要求の header を応答に写す時の確かめは、合成の試験（K-39）で行う。
- `credentials.registry` の URL は秘密では無い。URL に認証情報を含む値は 13.3 の 4 で断るので、出力に出ない。

### 13.9 既存の公開の引数・結果との対応

| 項目 | 現行 | この章の案 |
|---|---|---|
| 引数 `<target>`・`--registry`・`--tag`・`--access`・`--dry-run` | 2.1 | 変えない。`--registry` は宛先を決める値から、登録先と比べる値になる（12.12.3） |
| 結果の key | `ok`・`registry`・`target`・`targetKind`・`name`・`version`・`tag`・`access`・`dryRun`・`pingSkipped`・`error` | 変えない。足さない |
| 結果の `registry` の値 | 明示の `--registry` の値、無ければ null（`npm.ts` 96・124 行） | 現行のままにするか、登録先の URL にするかは未決（13.11） |
| `access` が無い時 | null | null（12.11.4） |
| 終了 code | 0・1・2・4 | 定義と宣言は変えない。「npm が PATH に無い」（4）には届かなくなる（12.11.5） |
| `error` の文 | npm の stderr の先頭 | 先頭の「npm publish が失敗: 」は保つ。細部は HTTP の status と、library を使う時はその `code` になる（12.4.7） |
| stderr の進行の行の「npm の設定の registry」（`npm.ts` 120 行） | 在る | 当たらなくなる。文の改め方は実装で決める（公開の結果の key では無い） |

### 13.10 独立試験の差分（どれも未実施。試験 code は別担当）

手段の差: 6 章と #108・#165 は、偽の npm を PATH に置いて argv を見る。この章の案では npm を起こさないので、合成の registry（loopback の HTTP の受け口。受けた要求の method・path・header を記録する）へ置き換える。実の registry・実の秘密は使わない。stdin は合成の値を直接渡す。

既存の期待の扱い:

| 番号 | 扱い |
|---|---|
| K-01・K-02・K-14・K-17 | 「偽の npm の argv」を「合成の registry が受けた要求」へ読み替える。`--userconfig`・一時の file の期待は無くなる |
| K-03・K-04 | granular だけに当てる。private-registry には当てない（13.3 の 7） |
| K-06・K-07 | granular は期待のまま。「起動しない」を「HTTP 0 件」へ読み替える。private-registry は下の K-32〜K-34 |
| K-08b・K-09 | 「npmjs と違う」を「登録先と違う」へ読み替える（D8） |
| K-10 | 「記録した env に名前が無い」を、下の K-40・K-41 へ置き換える |
| K-11・K-12・K-13・K-15・K-16・K-18 | npm の出力を、合成の registry の応答へ読み替える。一時の dir の期待は無くなる |
| K-20〜K-26 | 変えない。K-26 の「一時の設定 file は作れる」は無くなる |
| `publish.test.js` の、`--registry` で偽の registry を指し stdin を渡さない既存の試験 | 12.12 では、資格情報の無い実行は拒否になる。試験の改め方は、3.7 の【決定】の文の改め方（12.12.5 の 6）と共に未決である |

足す期待:

| 番号 | 条件 | 期待 |
|---|---|---|
| K-30 | private-registry の credential、`registry` は合成の registry、`--registry` 無し | 終了 code 0、`ok: true`。合成の registry が ping の GET と PUT を 1 件ずつ受ける。PUT の `Authorization` が合成の token と一致。ping に `Authorization` が無い |
| K-31 | K-30 に、登録先と同じ `--registry`・同じ `publishConfig.registry` | K-30 と同じ。宛先は登録先 |
| K-32 | private-registry、`expiresAt: null` | K-30 と同じに通る。結果に新しい key が無い |
| K-33 | private-registry、`expiresAt` が過去・実行の時刻と同じ | 終了 code 1。HTTP 0 件 |
| K-34 | private-registry、`expiresAt` の key が無い・日時として読めない文字列 | 終了 code 1。HTTP 0 件 |
| K-35 | granular、`expiresAt: null` | 終了 code 1。HTTP 0 件（期限必須の維持） |
| K-36 | `--registry`、または `publishConfig.registry` が、登録先と違う 2 つ目の合成の registry | 終了 code 1。どちらの受け口にも要求が 0 件 |
| K-37 | `kind` が 2 つのどれでも無い。private-registry の `registry` が URL で無い・認証情報を含む | 終了 code 1。HTTP 0 件。出力に stdin の内容が無い |
| K-38 | stdin 無し（直接の使用）。偽の HOME に `npm login` の状態 | 終了 code 1。HTTP 0 件。host の認証を使わない |
| K-39 | 合成の registry が、401、403、要求の `Authorization` を本文に写した応答、を返す | 終了 code 1、`ok: false`。stdout・stderr に合成の token が無い |
| K-40 | 偽の HOME の `.npmrc`、package の dir の `.npmrc`（別の registry と別の合成の token）、env の `NPM_TOKEN`・`NODE_AUTH_TOKEN`・`npm_config_registry`・`npm_config_userconfig` | 要求は登録先だけに届く。`Authorization` は stdin の token だけ。別の合成の token は、どの要求にも出力にも無い |
| K-41 | env の `HTTPS_PROXY`・`HTTP_PROXY`・`https_proxy`・`http_proxy`・`npm_config_proxy`・`npm_config_https_proxy` を、記録する合成の proxy へ向ける | 合成の proxy が受ける接続が 0 件。要求は登録先へ直接届く |
| K-42 | PATH に、起動を記録する偽の `npm`・`tar`・`sh`・`git` を置く。tarball と dir の両方、成功と失敗の両方 | 記録が 0 件 |
| K-43 | K-42 を、PATH を空にして行う | 結果が K-30 と同じ（終了 code 4 にならない） |
| K-44 | `--dry-run`（granular と private-registry） | PUT が 0 件。ping は 1 件。`Authorization` がどの要求にも無い。`ok: true`、`dryRun: true` |
| K-45 | 合成の registry が、401 と `otp` を含む `www-authenticate` を返す | 終了 code 1、`ok: false`。PUT は 1 件だけ（再試行が無い）。入力を求めない |
| K-46 | 合成の registry が、2 つ目の合成の registry への redirect を返す | 2 つ目の受け口に `Authorization` の付いた要求が 0 件 |
| K-47 | lifecycle script の在る dir（12.11.3 の L1 が合意された時） | 終了 code 1。HTTP 0 件。K-42 の記録が 0 件 |

- この試験で確かめられない事: 実の registry の認証・2FA・権限の動作、Private Registry の実の製品の動作、束ねた成果物の中の code の検査、sandbox が葉の HTTP を許すか（12.6）。
- 合成の registry は loopback の `http` になる。stdin を直接渡す試験なので、登録の側が `http` を受けるか（13.3 の 4）とは別である。

### 13.11 未決の点（この章は決めない）

ADR 0002 の 6 章と 12.12.5 の未決は、そのまま残る。この章で足す物は次である。

1. 【#101 候補】の型（`kind` の値、`expiresAt: null`、union）の承認（PR #172 の Q-J・Q-K）。承認の内容が違う時は 13.2〜13.4 を直す。
2. private-registry で、対象と package の名前の一致の検査が無い事（13.3 の 7）を受け入れるか。
3. 期限不明（null）の実行を、stderr で知らせるか（13.4）。
4. 一致の比べ方を `sameRegistry` のままにするか、登録の側の正規化に合わせるか（13.5）。
5. Private Registry が ping に認証を要る時の扱い（13.6）。
6. HTTP の出し方: H1 か H2 か（13.7）。H1 の時の、env の proxy を止める手段。
7. tarball の読取りと dir の pack に tar の library を使うか（13.6、13.7）。
8. 結果の `registry` の値（13.9）。
9. 長さ 4 未満の token の伏せ方（13.8）。登録の側で長さの下限を持つかを含む。
10. `http` の registry を受けるか（13.3 の 4。#101 の側）。

### 13.12 この章で行っていない事

- 実装、試験 code、試験の実行、build、library の呼出し、library の source の読み直し、Node 18 での読込み。
- push、PR、merge、Issue の close、Actions の起動、実の registry への操作、秘密を使う操作。
- 1〜12 章の本文と ADR 0002 の書換え。#101 の仕様（PR #172）の変更。PR #172 の 12.4.1 の読取り。

### 13.13 #101 の 12.4.1（registry の URL の解決の候補）との照合（指示 `bb-qhv1r5`、送り主 sam-http）

- この節は 13.1〜13.12 の後に書いた。13.5 と 13.12 の「PR #172 の 12.4.1 は読んでいない」は、この節で置き換える。
- 読んだ物: PR #172 の head `b2c186d1ddc0ecd5a7f519b8fb8a8343aa48a877` の `docs/specs/npm-credential-registration.md` の 12.4.1（411〜421 行）だけである。12.4.1 は【#101 候補】で、承認されていない。
- この節は、13 章に足りない所を書くだけである。新しい仕様は決めない。13.1〜13.12 の本文は変えていない。

| 事 | 12.4.1 の記述 | 13 章の記述 | 13 章に足りない所 |
|---|---|---|---|
| path の保持 | `<base>` は registry の URL の path を保ち、末尾が `/` で無い時は `/` を足す。宛先は `<base>` に相対の path（先頭に `/` を付けない）を繋いで作る | 13.6 は `GET <登録先>/-/ping`、`PUT <登録先>/<escape した name>` と書くだけである | 登録先の path の prefix を保つ事、`<base>` に相対の path を繋いで作る事を書いていない。H1 の時に library が path の prefix を保つかは確かめていない（12.1 の限界: `pickRegistry` の本体は未読）。H2 の時は葉が URL を組むので、組み方の記述が要る |
| query・fragment | `<base>` から除く | 13.3 の 4 は、絶対の URL である事と userinfo が無い事だけを確かめる | `credentials.registry` に query・fragment が在る時の扱い（断るか、除くか）を書いていない。`sameRegistry` は query・fragment を除かない |
| userinfo | 12.4.1 の本文に、userinfo の記述は無い（読んだ 411〜421 行の範囲）。指示 `bb-qhv1r5` は「userinfo 不使用」と書く | 13.3 の 4 で断る | 13 章の側の不足は無い。登録の側が userinfo をどこで扱うかは、12.4.1 の他を読んでいないので未確認 |
| same-origin | 作った URL の origin は registry の URL の origin と同じである。応答の本文の値を宛先の決定に使わない | 13.5 は「ping と publish の URL は `credentials.registry` だけから作る」と書く | 作った URL の origin が登録先の origin と同じである事を、送る前に確かめるとは書いていない。応答の本文の値を宛先に使わない事も書いていない |
| redirect | 別の origin への redirect には従わない。その時は `failed` とし、秘密を別の origin へ送らない | 13.5 と K-46 が同じ向きである | 食い違いは無い。同じ origin の中の redirect に従うかは、12.4.1 も 13 章も書いていない |
| 末尾の `/` | `<base>` は末尾が `/` である | `sameRegistry` は末尾の `/` を除いて比べる | 食い違いは無い。保管される `registry` の値が `<base>`（末尾の `/` 付き）か、入力のままかは、12.4.1 だけでは分からない（未確認） |
| 独立試験 | — | 13.10 の K-30〜K-47 | path の prefix を持つ登録先、query・fragment を持つ `registry` の期待が無い |

- 上の「足りない所」をどう埋めるかは、13.11 の 4（一致の比べ方）と 6（H1 か H2 か）と同じく未決で、この節は決めない。
- 行っていない事: 12.4.1 の他の節（12.4.2 以降、12.5）の読み直し、library の source の読取り、実の registry での確かめ。

### 13.14 Sam のレビューによる修正と固定（指示 `bb-8n6s6l`、送り主 sam-http）

- 出所: Sam が commit `cd76f88` の 13 章を読んで出した、具体の技術方針である。本人の新しい決定では無い。ADR にしない。ADR 0002 と 12.12 は変えない。それらと食い違う時は、それらが優先する。
- 13.1〜13.13 と食い違う所は、この節が優先する。13.1〜13.13 の本文は変えていない（この節は追記だけである）。
- 印【方針】は、この指示で固定した事である。どれも実装と試験は未実施で、実証していない。
- 【#101 候補】の型（PR #172 の Q-J・Q-K）の承認は、この節の対象の外で、未決のままである。既存の登録の型（13.2 に書いた物）の他は足さない。

#### 13.14.1 固定した事【方針】

| 番号 | 事 | 固定した内容 | 置き換える所 |
|---|---|---|---|
| F1 | HTTP の出し方 | H2 を採用の候補にする。葉が `node:https`・`node:http` で直接出す。専用の Agent を使い、env の proxy を参照しない。参照しない事は、合成の試験 K-41 での証明が必須である。証明の前は、採用を確定にしない。H1（libnpmpublish と npm-registry-fetch）は、env への依存が解けていないので採らない | 13.7 の H1・H2 の未決、13.11 の 6。13.7 の表の libnpmpublish・npm-registry-fetch の「条件つき」は「採らない」になる |
| F2 | tar の library と npm-packlist | 候補のままで、実証できるまで未対応である | 13.6 の「dir の pack」の行、13.7 の表の tar・npm-packlist の行、13.11 の 7 |
| F3 | lifecycle script の要る dir | 断る。script を黙って省いて pack する事はしない。子 process は起こさない | 12.11.3 の L1 の「未合意」、13.6 の「dir の pack」の行、K-47 の条件 |
| F4 | 登録先の正規化 | #101 の canonical な registry と同じ正規化を使う。登録された `credentials.registry` は、正規化済みの値である。明示の `--registry` と `publishConfig.registry` は、同じ規則で正規化してから登録先と比べる | 13.5 の `sameRegistry` の比較、13.11 の 4 |
| F5 | URL の組み方 | 登録先の path の prefix を保つ。宛先は、登録先を base にして、相対の path（先頭に `/` を付けない）を繋いで作る。送る前に、作った URL の origin が登録先と同じである事と、path が登録先の prefix で始まる事を確かめる。通らない時は HTTP 0 件で断る | 13.6 の `GET <登録先>/-/ping`・`PUT <登録先>/<escape した name>` の書き方、13.13 の「path の保持」「same-origin」の行 |
| F6 | userinfo・query・fragment | userinfo の在る値は断る。query と fragment は、登録の側と同じ規則で扱う | 13.3 の 4、13.13 の「query・fragment」の行 |
| F7 | 応答と redirect | 応答の値から宛先を決めない。redirect は追わない（同じ origin の中の物も追わない）。redirect の応答は失敗として返す | 13.5 の redirect の行、13.13 の「redirect」の行、K-46 |
| F8 | Private Registry の権限 | registry の上の権限は、provider（registry）が判定する。葉は、対象と package の名前の一致を検査しない | 13.11 の 2 |
| F9 | 期限が null | 未知として通す。新しい stderr の行も、新しい公開の欄も足さない | 13.4 の「stderr で知らせるかは未決」、13.11 の 3 |
| F10 | ping | token を付けない ping が拒否された時は、失敗として返す。葉の判断で token を付けて送り直す事、再試行はしない。PUT へ進まない | 13.6 の「token を付けて ping するかは未決」、13.11 の 5 |
| F11 | 結果の `registry` | 現行のままである（明示の `--registry` の値、無ければ null） | 13.9 の「未決」、13.11 の 8 |
| F12 | 非露出 | HTTP の応答の本文と header を、そのままでも redactor を通した形でも、一切出さない。失敗の `error` は固定の文だけである。短い token（`addSecret` が伏せない長さ）の時も同じで、長さを理由に非露出を弱めない | 13.8 の「入れる時は redactor を通す」、13.9 の `error` の文の行、13.11 の 9 |
| F13 | 確かめの範囲 | 実の HTTP（loopback で無い宛先）での認証は、未合意のままである。確かめは合成だけで行う | 13.11 の 10 は未決のまま残る |

- F1 の「専用の Agent」の作り方と、Node の版ごとに env の proxy を読む設定（例: `NODE_USE_ENV_PROXY`【未確認】）が在るかは、この作業で確かめていない。K-41 の env の組に含めて確かめる。
- F4・F6 の正規化の規則そのものは #101 の側の物で、この節は写さない。この作業で読んだのは PR #172 の 12.4.1 だけである（13.13）。
- F12 の固定の文の文言は、この節は決めない。「npm publish が失敗: 」の先頭は保つ（13.9）。

#### 13.14.2 独立試験の期待の対応（どれも未実施。試験 code は別担当）

13.10 の期待を、次のとおりに改める。書いていない番号は 13.10 のままである。

| 番号 | 対応する方針 | 改めた・足した期待 |
|---|---|---|
| K-32 | F9 | K-30 と同じに通る。結果に新しい key が無い。stderr に、期限に触れる新しい行が無い |
| K-36 | F4 | 13.10 のまま。「違う」は、同じ規則で正規化した後の値が違う事である |
| K-39 | F12 | 合成の registry が、401、403、要求の `Authorization` を本文と header に写した応答、目印の文字列を本文と header に入れた応答、を返す。終了 code 1、`ok: false`。stdout・stderr に、合成の token と目印の文字列が無い。`error` は固定の文である。長さ 4 未満の合成の token でも同じである |
| K-41 | F1 | 13.10 のまま。H2 の採用の前提である。env の組に `NO_PROXY`・`no_proxy`・`ALL_PROXY`・`all_proxy`・`NODE_USE_ENV_PROXY` を足す。tarball の成功、失敗、`--dry-run` のどれでも、合成の proxy が受ける接続が 0 件 |
| K-46 | F7 | 合成の registry が、2 つ目の合成の registry への redirect と、同じ origin の中の別の path への redirect を返す。どちらも終了 code 1。redirect の先への要求が 0 件 |
| K-47 | F3 | 条件の「合意された時」を除く。lifecycle script の在る dir は、終了 code 1、HTTP 0 件、K-42 の記録が 0 件 |
| K-48 | F5 | 登録先が path の prefix を持つ（例: `<合成の origin>/a/b/`）。ping は `<prefix>-/ping`、PUT は `<prefix><escape した name>` に届く。prefix の外の path への要求が 0 件 |
| K-49 | F4 | 明示の `--registry`・`publishConfig.registry` が、#101 の正規化で登録先と同じ値になる表記である（具体の組は #101 の規則に従う）。K-30 と同じに通る |
| K-50 | F5 | manifest の `name` が、繋いだ後に登録先の prefix の外か別の origin を指す形である（`..` を含む、`//` で始まる、絶対の URL）。終了 code 1。HTTP 0 件 |
| K-51 | F6 | 明示の `--registry`・`publishConfig.registry` に userinfo が在る。終了 code 1、HTTP 0 件、出力にその userinfo が無い。query・fragment の在る値の期待は、#101 の規則に合わせる |
| K-52 | F7 | 合成の registry の ping と PUT の応答の本文・header に、2 つ目の合成の registry の URL を入れる。2 つ目の受け口への要求が 0 件 |
| K-53 | F10 | 合成の registry が、token の無い ping に 401・403 を返す。終了 code 1、`ok: false`。ping は 1 件だけ。`Authorization` の付いた要求が 0 件。PUT が 0 件 |
| K-54 | F2 | lifecycle script の無い dir。dir の pack が実証されるまでの期待は、終了 code 1、HTTP 0 件、K-42 の記録が 0 件である（13.14.3 の 1 の解釈に依る） |

- K-42・K-43 の「tarball と dir の両方」は、dir が未対応の間は、dir の側が「断る。記録が 0 件」になる。
- `publish.test.js` などの既存の試験のうち、dir を成功させる物の改め方は、13.14.3 の 1 と共に確かめる。

#### 13.14.3 この節の解釈で、確かめが要る所

1. F2 の「未対応」を、この節は次のように読んだ: dir の pack（tar の library と npm-packlist の組）は、実証できるまで行わない。その間、dir の target は HTTP 0 件で断る。この読み方は、指示の文から導いた解釈で、Sam の確認を受けていない。
2. tarball の manifest の読取り: tar の library を使わない間は、13.6 のもう 1 つの案（`node:zlib` で展開し、葉が tar の header を読む）になる。これも 1 と同じく解釈で、確認を受けていない。

#### 13.14.4 残る未決

- 13.11 の 1（【#101 候補】の型の承認）と 10（`http` の registry を受けるか。#101 の側）。
- ADR 0002 の 6 章と 12.12.5 の未決（proxy の設定、2 つ以上の registry、配布の形、直接の使用で資格情報を受ける手順）。
- 13.14.3 の 2 件の解釈の確認。
- 13.11 の 2〜9 は、13.14.1 の方針で閉じた（実証は未実施）。

#### 13.14.5 この節で行っていない事

- 実装、試験 code、試験の実行、build、library の呼出しと source の読み直し、Node の版ごとの proxy の動作の確かめ、実の registry への操作、秘密を使う操作。
- merge、Issue の close、Actions の起動、新しい ADR、ADR 0002 と 1〜12 章と 13.1〜13.13 の本文の書換え、#101 の仕様（PR #172）の変更。

## 14. 第 7 版の改訂案: 既存の publish の機能を保つ、HTTP の直接の I/F の具体仕様（T5/E5。未承認）

- 【14.12 で固定】この章の正本は 14.12 節である（指示 `bb-fh93au`）。題の「未承認」と、下の各節の【提案】・「未合意」・「判断待ち」のうち 14.12 が決めた物は、古くなった。14.12 が触れない所は、下の本文のまま有効である。

- 出所: Board の指示 `bb-vgv11s`（送り主 sam-http）。基点は PR #175 の head `13a88f311f0505c5291b9fd0cd1252769534b163`、branch は `docs/106-npm-publish-http-final-local`（local だけ。push していない）である。
- この章は、12.12（ADR 0002）と 13.14（F1〜F13）を前提に、第 6 版（13 章）を再利用して、#111（実装）と #108・#165（独立試験）へ渡す受入条件を 1 つにまとめる。全部が【提案】で、Sam のレビューを受けていない。1〜13 章の本文は変えていない。
- 優先の順: ADR 0002 と 12.12、次に 13.14、次にこの章。ただし dir の扱い（14.2）だけは、指示 `bb-vgv11s` の「既存の package の dir のサポートを勝手に外さない」に依り、13.14.3 の 1 の解釈（Sam の確認を受けていなかった物）を取り下げる。
- 範囲の外: 実装、試験 code、新しい機能、新しい公開の引数・key・終了 code、登録の方式（#101・#49）、共通の stdin の実装（#96）、新しい ADR。
- この章の【現行】は、head `13a88f3` の tree の `packages/commands/src/npm/lib/npm.ts`、`src/npm/command/publish.ts`、`src/lib/{errors,proc,runtime}.ts`、`tests/publish.test.js`（200〜394 行）、`tests/helpers/publish.js`（1〜60 行）、`.manifest/toolconfig.json`（308〜368 行）を 2026-12-31 に読んだ事である。試験は実行していない。

### 14.1 旧 publish の公開の契約の照合【現行】と、この章の扱い

| 項目 | 現行 | 根拠 | この章の扱い |
|---|---|---|---|
| usage | `npm publish [--registry <url>] [--tag <tag>] [--access <public\|restricted>] [--dry-run] <target>` | `toolconfig.json` 320 行 | 変えない |
| `<target>` | dir か tarball（`.tgz`・`.tar.gz`）。相対の path は cwd から絶対にする。無い path と、他の file は終了 code 2 | `publish.test.js` の 222 行と 339 行の試験 | 変えない |
| `--registry` の形 | URL で無い値、`http`・`https` の他の scheme、userinfo の在る値、query の在る値は終了 code 2。npm も ping も起こさない | `publish.test.js` の 373 行の試験 | 変えない。この検査は登録先との比較より先に行う。HTTP は 0 件 |
| `--tag`・`--access` の形 | `--tag -x`、`--access secret` は終了 code 2 | `publish.test.js` の 339 行の試験 | 変えない |
| 成功の結果の key | `ok`・`registry`・`target`・`targetKind`・`name`・`version`・`tag`・`access`・`dryRun`・`pingSkipped`（`deepEqual` で固定） | `publish.test.js` の 207 行の試験 | 変えない。足さない |
| 結果の `registry` | 明示の `--registry` の値。無ければ null | 同じ試験、`toolconfig.json` の stdout の説明 | 変えない（F11） |
| `tag`・`access` が無い時 | null | `publish.test.js` の 222 行の試験、`npm.ts` の `values.access ?? null` | 変えない（12.11.4） |
| `pingSkipped` | `--registry` が無く、scope 付きか `publishConfig.registry` 付きの時に true。stderr に「ping を省く」の行 | `publish.test.js` の 269 行の試験 | key は残す。値は常に false になる（13.6）。「ping を省く」の行は出なくなる |
| 届かない registry | 終了 code 1、`ok: false`、`error` は「registry に届かない」と「ローカルネットワーク制限」を含む。数秒以内に返る。publish は走らない。dry-run でも同じ | `publish.test.js` の 302 行の試験 | 変えない。確かめの手段だけが HTTP の GET になる |
| `publishConfig.registry` の食い違い | `--registry` が在る時、食い違えば終了 code 1、`error` に `publishConfig.registry`。npm を起こさない | `publish.test.js` の 339 行の試験 | 保つ。加えて、どちらの値も登録先と比べ、不一致は終了 code 1、HTTP 0 件（12.12.3 の 3） |
| `--registry` が無い時の `publishConfig.registry` | npm 自身に任せる（確かめは無い） | 同じ試験の末尾 | 改まる。登録先と比べ、不一致は断る（ADR 0002 の D4） |
| publish の失敗 | 終了 code 1、`ok: false`、`error` は「npm publish が失敗」を含む。合成の token と env の秘密が出力に無い | `publish.test.js` の 339 行の試験 | 先頭の文を保つ。続きは固定の文になる（F12、14.5） |
| npm が PATH に無い | 終了 code 4、`error` は「npm が PATH に無い」 | `publish.test.js` の 385 行の試験 | 届かなくなる。`EXIT.ENV` の定義と `toolconfig.json` の宣言は残す（12.11.5） |
| 子 process | `npm ping`、`npm publish`、tarball の manifest の `tar -xzOf` | `npm.ts`、`proc.ts` の `run` | 0 件（ADR 0002 の D2） |
| host の設定 | 受けた env をそのまま npm へ渡す（`NPM_CONFIG_USERCONFIG` が渡る事を試験が固定） | `publish.test.js` の 207 行の試験の末尾 | 読まない。渡す先が無い（ADR 0002 の D1） |
| scope の registry | 明示の `--registry` と scope 付きの name の時、npm へ `--@scope:registry=` を足す | `publish.test.js` の 222 行の試験 | 作らない（13.5）。公開の引数では無い |

- 手段が変わる既存の試験: 207・222・239・255・269・324・385 行の試験は、偽の npm の stub（`helpers/publish.js`）が受けた argv・env を確かめている。直接の HTTP では、同じ公開の期待を合成の HTTP の受け口で確かめる形へ移す（13.10）。試験 code の改訂は #108・#165 の側で、この章は変えない。
- 239 行の試験は、試験の準備に本物の `tar` を使う。これは試験の側の準備で、葉の動きでは無い。

### 14.2 target ごとの分離（dir のサポートを保つ）

- 【14.12 で固定】組 C の判定は「6 つの hook の key が在る時」から「6 つの hook のどれかが空で無い時」へ改まった（14.12.2 の S3）。他の script は妨げない。`bundleDependencies` の扱いは S4 である。

| 組 | target | 要る物 | 子 process | 扱い |
|---|---|---|---|---|
| A | tarball | `node:fs`、`node:zlib`、tar の header の読取り（葉が読むか、tar の library。14.4.1） | 0 件 | 対応する。registry への HTTP の他に、外への依存が無い |
| B | lifecycle script の無い dir | A に加えて、file の選択（候補は npm-packlist 8.0.2）と、gzip の archive の作成（候補は tar 6.2.1） | 0 件 | 対応する。既存の機能として保つ。#111 の完了の条件に含める（14.6） |
| C | lifecycle script の在る dir | 現行は npm CLI が script を子 process で走らせる（12.5 の【照合】） | script の実行に必須 | 断る（F3）。終了 code 1、HTTP 0 件。子 process を起こさずに同じ結果を作る手段が無い |

- 13.14.3 の 1（dir の pack を実証まで行わず、その間は dir の target を全部断る）は取り下げる。dir を全部断る状態を、#111 の完了として扱わない。13.14.2 の K-54 は 14.6 で改める。
- C の判定: dir の `package.json` の `scripts` に、`prepublishOnly`・`prepack`・`prepare`・`postpack`・`publish`・`postpublish` のどれかの key が在る時（12.11.3）。断り方は、既存の `publishConfig.registry` の食い違いと同じ `FailError`（終了 code 1）である。新しい key・code は足さない。`error` には script の名前と、先に tarball を作って target に渡す案内を書く。
- C の現行との違い: 該当の script を持つ dir の publish が、成功から終了 code 1 へ変わる。tarball の経路（A）は、引数・結果の key・終了 code が現行と同じなので、利用者は build 済みの tarball を渡せば publish できる。
- B の追加の断り: `bundleDependencies`（`bundledDependencies`）が空で無い dir は、依存の辺が要るので C と同じ形で断る（12.5 の P1）。
- B が読む物: dir の中の package の内容（`package.json`、tarball に入れる file、file の選択の規則の file）。dir の中の `.npmrc` は設定として読まない（12.12.3 の 7）。
- Node の互換: 契約は `packages/commands/package.json` の `node >=18` のままである。12.11.2 の検査で engines が Node 18.0.0 を含まなかった 2 個（`@sigstore/protobuf-specs`・`encoding`）は、libnpmpublish と npm-registry-fetch の側の依存で、F1 でそれらを採らないので対象から外れる。tar 6.2.1 と npm-packlist 8.0.2 の engines の値そのものは、この作業で読んでいない【未確認】。
- 部品の根拠: tar 6.2.1 と npm-packlist 8.0.2 の入口からは、静的な `require` で `child_process` と network の組み込み module に届かない（12.11.2）。npm-packlist に Arborist の tree の代わりの最小の object を渡す形（P1）は未検証である（14.7 の 1）。

### 14.3 葉の中の順

どの段で止まっても、それより後の HTTP は出さない。子 process は、どの段でも起こさない。

| 順 | 段 | 失敗の時 |
|---|---|---|
| 1 | 引数の検査（14.1 のとおり。現行のまま） | 終了 code 2。HTTP 0 件 |
| 2 | 共通の stdin から登録済みの資格情報を 1 件受ける。`token` を読めた時点で `addSecret`。13.3 の 1〜6 と 13.4 の検査 | 終了 code 1。HTTP 0 件 |
| 3 | target の解決と manifest の読取り（14.4.1） | 読めない時は終了 code 1。HTTP 0 件（12.4.2） |
| 4 | dir の時: C の判定と `bundleDependencies` の判定（14.2） | 終了 code 1。HTTP 0 件 |
| 5 | 宛先の検査: `--registry` と `publishConfig.registry` の食い違い（現行）、各の値と登録先の一致（F4）、granular の時の対象と name の一致（13.3 の 7） | 終了 code 1。HTTP 0 件 |
| 6 | manifest の検査: `private: true`、version、SemVer の範囲として読める tag、scope の無い package の `restricted`（12.4.5） | 終了 code 1。HTTP 0 件 |
| 7 | dir の時: pack（B）。tarball の時: file の bytes を読む | 終了 code 1。HTTP 0 件 |
| 8 | URL を組み、origin と prefix を確かめる（F5） | 終了 code 1。HTTP 0 件 |
| 9 | ping（14.4.2） | 終了 code 1。PUT は 0 件 |
| 10 | `--dry-run` の時はここで終わる。`ok: true`、`dryRun: true` | — |
| 11 | publish の PUT（14.4.3） | 終了 code 1 |

- 2 を 1 の後に置くので、使い方の誤りは現行と同じく、資格情報の有無に依らず終了 code 2 になる。
- MCP 経由の未登録は、Server が葉を起こす前に `not_registered` で止める（4.1、12.12.4）。直接の使用で資格情報を受ける手順は #96 の側の未決で、この章は決めない（14.7 の末尾）。

### 14.4 操作ごとの I/F

#### 14.4.1 manifest と tarball の bytes

- tarball: file を読み、`node:zlib` で展開し、memory の中で `package/package.json` の entry を取る。tar の header を葉が読むか tar 6.2.1 を使うかは実装が選ぶ。どちらも子 process は 0 件である。B で tar の library を使う時は、同じ library で揃えてよい。
- dir: `package.json` を `node:fs` で読む（現行のまま）。
- 読めない時、結果の `name`・`version` は null のままで、HTTP を出さずに終了 code 1 にする（12.4.2）。
- 一時の file は作らない。archive と body は memory の中で持つ。

#### 14.4.2 ping

- `GET <base>-/ping`（`<base>` は登録先。末尾は `/`。相対の path を繋ぐ。F5）。`Authorization` を付けない。上限は 10 秒、retry は 0（現行の `--fetch-timeout=10000`・`--fetch-retries=0` と同じ値。`publish.test.js` の 255 行の試験）。
- 出し方は F1（`node:https`・`node:http`、専用の Agent、env の proxy を参照しない、redirect を追わない）。
- 成功は 2xx の応答である【提案】。接続の失敗、時間切れ、2xx の他の応答（401・403 と redirect を含む。F7・F10）は失敗で、現行の「registry に届かない…」で始まる文を返す。
- `--dry-run` でも出す（現行と同じ）。

#### 14.4.3 publish

- `PUT <base><escape した name>`（12.4.5 の `<escapedName>`）。header は `Authorization: Bearer <token>` と JSON の content-type。token を付ける要求は、これ 1 件だけである。
- body は 12.4.5 の形（`dist-tags`・`versions`・`_attachments`）で、葉が組む。tag は `--tag` の値、無ければ `latest`。`access` は `--access` の値、無ければ null（12.11.4）。integrity は `node:crypto` で計算する。field の細部は、実装の時に libnpmpublish 9.0.9 の `publish.js` と照合する（この作業では読み直していない）。
- provenance は扱わない（現行の公開の引数に無い）。
- 上限の時間は、現行の子 process の上限（9 分。`proc.ts` の `run` の既定）と同じにする【提案】。retry は 0。
- 成功は 2xx の応答である。応答の本文の値を、結果にも宛先にも使わない（F7・F12）。結果の `name`・`version` は manifest の値である（現行は npm の `--json` の出力で上書きしていた）。

#### 14.4.4 dry-run・権限・2FA

- dry-run: 14.3 の 1〜9 を行い、PUT を出さない。token は検査するが、どこへも送らない。現行の宣言のとおり、dry-run の成功は認証を保証しない（`toolconfig.json` の説明）。
- 権限: granular（npmjs）は、葉が対象と name の一致を検査する（13.3 の 7）。private-registry は、registry が判定する（F8）。どちらも、registry の拒否は publish の失敗（終了 code 1）である。
- 2FA: registry が 401 と、`otp` を含む `www-authenticate` を返した時は、失敗として返す。再試行、入力の要求、browser の起動、`--otp` の引数は無い（3.9、12.4.6、13.6）。葉は header を分類の為に読むだけで、出力へ出さない（F12）。

### 14.5 失敗の表

`error` は固定の文だけで、応答の本文・header を入れない（F12）。文言はこの章では決めない。先頭の文と分け方だけを決める。

| 事 | HTTP | 終了 code | `error` |
|---|---|---|---|
| 使い方の誤り | 0 件 | 2 | 現行のまま（stdout に結果を出さない。`toolconfig.json` の説明） |
| 資格情報が無い・型に合わない・期限切れ | 0 件 | 1 | 4 章・13.3 の文 |
| 宛先の不一致（`--registry`・`publishConfig.registry`・登録先） | 0 件 | 1 | `publishConfig.registry` の食い違いは現行の文。登録先との不一致は固定の文 |
| lifecycle script の在る dir、`bundleDependencies` の在る dir | 0 件 | 1 | script の名前と tarball の案内（14.2） |
| manifest が読めない・`private`・version・tag・access の不整合 | 0 件 | 1 | 固定の文 |
| ping の失敗 | GET 1 件 | 1 | 「registry に届かない」で始まる現行の文 |
| publish の拒否（401、2FA、403、409 など）・時間切れ・接続の失敗・redirect | GET 1 件と PUT 1 件 | 1 | 「npm publish が失敗: 」に、分類ごとの固定の文を続ける |

- 分類に使うのは、HTTP の status と、2FA の時の `www-authenticate` に `otp` が在るか、だけである【提案】。status の数字を文に入れるかは、実装が固定の文を決める時に決める。本文・header の値は入れない。

### 14.6 受入条件（#111・#108・#165 へ渡す物）

- 【14.12 で固定】A-3・A-4・A-12 は 14.12.4 で改め、A-14 は確定した。下の表の他の行は、そのまま有効である。

番号 K-xx は 13.10 と 13.14.2 の物である。どれも未実施である。確かめは合成の受け口（loopback）だけで行う（F13）。実の registry・実の秘密・実の認可は使わない。

| 番号 | 渡す先 | 条件 |
|---|---|---|
| A-1 | #111・試験 | 14.1 の表の「変えない」の行が、合成の受け口で現行と同じ結果になる（引数の誤りの終了 code 2、結果の key の集合、`registry`・`tag`・`access` の null、届かない registry の文と数秒以内の返り、`publishConfig.registry` の食い違い） |
| A-2 | #111・試験 | 組 A: tarball の publish が成功する。受け口が受けるのは、token の無い GET の ping が 1 件と、`Authorization` の付いた PUT が 1 件だけである。PUT の body の `name`・`version`・tag・`access` が引数と manifest に合う |
| A-3 | #111・試験 | 組 B: lifecycle script の無い dir の publish が成功する。A-2 と同じ要求の数である。PUT の `_attachments` の archive を展開した file の集合が、期待の集合と合う（期待の作り方は 14.7 の 1） |
| A-4 | #111・試験 | 組 C: lifecycle script の在る dir（6 つの名前の各）と、`bundleDependencies` の在る dir は、終了 code 1、HTTP 0 件。`error` に script の名前が在る。K-47 |
| A-5 | #111・試験 | dry-run: tarball と dir の両方で、GET が 1 件、PUT が 0 件、`Authorization` の付いた要求が 0 件、`ok: true`、`dryRun: true` |
| A-6 | #111・試験 | 子 process が 0 件: 成功・失敗・dry-run、tarball・dir の全部で、PATH に置いた合成の `npm`・`tar`・`git`・`sh` の記録が 0 件（K-42）。PATH が空でも A-2・A-3 が通る。束ねた成果物に `child_process` の読込みが無い（静的な検査。既存の 169 行の試験と同じ手段） |
| A-7 | #111・試験 | host の情報を読まない: 合成の `.npmrc`（user・global・dir の中）、`npm_config_*`、`NPM_TOKEN`、`NODE_AUTH_TOKEN`、proxy の env を置いても、宛先・認証・結果が変わらない。合成の proxy が受ける接続が 0 件（K-41。F1 の採用の前提） |
| A-8 | #111・試験 | 宛先: 未登録と不一致は HTTP 0 件（K-36・K-49・K-51）。prefix の保持（K-48）、prefix の外へ出る name の拒否（K-50）、redirect を追わない（K-46）、応答の値で宛先を決めない（K-52） |
| A-9 | #111・試験 | ping の拒否は失敗で、token を付けた送り直しが無い（K-53） |
| A-10 | #111・試験 | 非露出: 401・403・2FA・`Authorization` を写した応答・目印を入れた応答で、stdout・stderr に合成の token と目印が無い。`error` は固定の文（K-39）。長さ 4 未満の合成の token でも同じ |
| A-11 | #111・試験 | 期限: granular の null は断る。private-registry の null は通し、新しい key・stderr の行が無い（K-32） |
| A-12 | #111 | Node 18 で、束ねた成果物の読込みと A-2・A-3 が通る（`engines` の `node >=18` を変えない） |
| A-13 | #111 | `toolconfig.json` と `publish.ts` の説明の文（「host の npm login を使う」「npm ping で確かめる」など）を、動きに合わせて改める。usage、option、終了 code の宣言は変えない |

- K-54 を改める: lifecycle script の無い dir は成功する（A-3）。13.14.2 の「dir の pack が実証されるまで断る」の期待は取り下げる。
- K-42・K-43 の「tarball と dir の両方」は、dir の側も成功で確かめる（C の dir は断る側で確かめる）。
- 完了の扱い: A-2 だけが通り A-3 が通らない状態は、未完了である。A-3 が通らない時は、14.7 の 1 の判断へ戻す。dir を黙って外さない。
- #165 の Issue の本文は、この作業で読んでいない。12 章と 13.10 が「#108・#165 の試験」と書く事に依って、渡す先に並べた。

### 14.7 残る判断点（2 点）

- 【14.12 で固定】この節の判断点は 2 点とも閉じた。1 は S5（P1 を 8.0.2 で実証する。A-12）、2 は 14.11.1 である。残るのは実証（A-12）だけである（14.12.5）。

1. 組 B の file の選択の受入の基準。【提案】npm-packlist 8.0.2 に最小の object を渡す形（P1）を使い、受入は「同じ dir から npm CLI が作る tarball と、file の集合が同じ」事にする（bytes の一致は求めない。期待の集合は、試験の fixture に固定の一覧で書き、試験の実行の時に npm CLI を起こさない）。判断が要る事: この基準でよいか。P1 が実証で成り立たない時に、(a) @npmcli/arborist を照合して使う（P2）か、(b) 葉が `files`・`.npmignore` の規則を自分で持つか。どちらの時も、dir のサポートは外さない。
2. 【#101 候補】の型の承認（PR #172 の Q-J・Q-K: `kind: private-registry`、`expiresAt` の null、`http` の registry を受けるか）。#101 の側の決定待ちで、決まった値にこの章と 13.2〜13.4 が従う。

判断点から外した物（この章の受入を止めない）:

- 13.11 の 2〜9 は、13.14.1 の方針で閉じている。
- 13.14.3 の 1 は取り下げた（14.2）。2（tarball の manifest の読取り）は、実装の選択にした（14.4.1）。
- 直接の使用で資格情報を受ける手順（#96）、proxy の設定、2 つ以上の registry（ADR 0002 の 6 章、12.12.5）は、この章の範囲の外である。決まるまで、直接の使用は資格情報が無いので HTTP 0 件で断る。

### 14.8 根拠の出所と、確かめていない事

- 既存の I/F: 14 章の冒頭に書いた file の読取り。npm と library の source の照合は、12.1 と 12.11.2 の物を引いた。この作業では読み直していない。
- 確かめていない事: 実装、試験の実行、build、Node 18 での読込み、P1 の成立、H2 が env の proxy を参照しない事（K-41）、libnpmpublish 9.0.9 の body の field の細部、tar 6.2.1 と npm-packlist 8.0.2 の engines の値、#165 の本文、#101 の正規化の規則の全体。

### 14.9 この章で行っていない事

- 実装、試験 code、試験の実行、build、library の呼出し、実の registry への操作、実の publish、実の秘密・実の認可を使う操作。
- push、merge、Issue の close、Actions の起動、新しい ADR、ADR 0002 と 1〜13 章の本文の書換え、#101 の仕様の変更。

### 14.10 公式の根拠の照合と、それによる補正（2026-12-31）

- 出所: 当枠が委任した調査（read-only）の報告である。公開の文書・source と registry の公開の metadata の静的な読取りで、実行・実の通信・実の publish は無い。当枠は原文を取り直していない。
- 読んだ版は現行の major である（npm CLI 12.2.3 の `latest`、libnpmpublish 12.0.1、npm-registry-fetch 20.0.2、pacote 22.0.2、npm-packlist 11.3.2、tar 7.5.22・8.2.3、ssri 14.0.0、@npmcli/package-json 8.0.1）。12.11.2 の B の組（libnpmpublish 9.0.9、tar 6.2.1、npm-packlist 8.0.2 など）の source では無い。下の事を B の組へ当てる時は、実装の時にその版で読み直す【未確認】。
- `main`・`latest` の branch の source と、公開済みの package の一致は、libnpmpublish 12.0.1 の `publish.js`（commit `e60c978d6768c508f678fb0f258bf84b0693bc8c`）の他は確かめていない。
- 14.1〜14.9 と食い違う所は、この節が優先する。

#### 14.10.1 報告された事

| 番号 | 対象 | 報告された事 | 出所 |
|---|---|---|---|
| R-1 | publish の要求 | `PUT`、path は `spec.escapedName`。body は `_id`（manifest の name）・`name`・`description`・`dist-tags`・`versions`・`access`・`_attachments`。attachment は `content_type: application/octet-stream`、`data`（tarball の base64）、`length` | libnpmpublish 12.0.1 `lib/publish.js`（上の commit） |
| R-2 | tag | `manifest.tag` が在ればそれ、無ければ `opts.defaultTag`（既定 `latest`）。`opts.tag` は使わない | 同じ |
| R-3 | integrity | 送る tarball の bytes から、`dist.integrity` は sha512、`dist.shasum` は sha1 の hex | 同じ（ssri 14.0.0 を使う） |
| R-4 | manifest | 浅い copy に `_nodeVersion` と、渡した時の `_npmVersion` を足す。正規化は `fixName` の step だけと `semver.clean` である。full の prepare と同じ正規化では無い | 同じ、@npmcli/package-json 8.0.1 |
| R-5 | access の既定 | libnpmpublish 12.0.1 の既定は `access: null` である（9.0.9 は `public`。12.11.4） | 同じ |
| R-6 | header | object の body は JSON にして `Content-Type: application/json`。token が在れば `Authorization: Bearer`。`npm-otp`・`npm-auth-type`・`npm-command` は、対応する opts が在る時だけ付く。server が必須とする header の一覧は確認できていない | npm-registry-fetch `lib/index.js`（`main`） |
| R-7 | 応答 | `status >= 400` を error にする。公式の試験の正常系は `201` の mock である。実の registry の成功の code の契約は確認できていない。publish の失敗の理由と status の対応表も確認できていない | npm-registry-fetch `lib/check-response.js`、libnpmpublish `test/publish.js` |
| R-8 | 2FA | 401 の `www-authenticate` に `OTP` が在れば EOTP。header が無くても、本文が `one-time pass` に合えば EOTP | npm-registry-fetch `lib/check-response.js`・`lib/errors.js` |
| R-9 | retry | libnpmpublish は 8.0.0 から、409 への 1 回の自動の再試行を行わない | libnpmpublish `CHANGELOG.md` |
| R-10 | registry の文書 | `npm/registry` の `REGISTRY-API.md` の読んだ本文に、PUT の publish の説明は無い。Errors の節は空である | `npm/registry` `docs/REGISTRY-API.md` |
| R-11 | publishConfig | manifest の `publishConfig` を平らにして opts へ当てるのは npm CLI である（CLI で明示した key が優先）。libnpmpublish の本体が自動で当てる処理は確認できない | npm CLI `lib/commands/publish.js`（`latest`） |
| R-12 | lifecycle | publish の順は `prepublishOnly`・`prepack`・`prepare`・`postpack`・`publish`・`postpublish`。dir の時だけ走る。pacote が走らせるのは `prepare` だけで、`prepack`・`postpack` は libnpmpack、残りは npm CLI である | npm docs v12 の scripts、各の source |
| R-13 | dry-run | npm CLI は dry-run の時に libnpmpublish を呼ばない（PUT は出ない）。packument の照会、OIDC の helper の呼出し、pack、script は、その条件の外に在る | npm CLI `lib/commands/publish.js`（`latest`） |
| R-14 | file の選択 | `packlist(tree)` の形で、tree は Arborist の `loadActual()` の結果を渡すと README が書く。`files`、`.npmignore`・`.gitignore`、`bundleDependencies` を扱う。入れ子の ignore と file の選択の関係は 11 系で変わった。読んだ実行時の実装に子 process は無い | npm-packlist `README.md`・`CHANGELOG.md`・`lib/index.js`（`main`） |
| R-15 | tar の作成の option | pacote は `prefix: "package/"`、`portable: true`、`gzip: {level: 9}`、`mtime: 1985-10-26T08:15:00.000Z`、bin の実行の permission の補正を渡す | pacote `lib/util/tar-create-options.js`（`main`） |
| R-16 | tar と env | tar 7.5.22 の `WriteEntry` は `process.env.USER` を読む。`portable` でも読出しは止まらない | node-tar v7.5.22 `src/write-entry.ts` |
| R-17 | library と env | npm-registry-fetch は module の読込みの時に env `NOPROXY` を読む。@npmcli/agent 5.0.2 は読込みの時に proxy の env を集める。libnpmpublish が読み込む ci-info 4.5.0 は読込みの時に CI の env を読む | 各の source（`main`・`master`） |
| R-18 | engines | libnpmpublish 12.0.1・npm-registry-fetch 20.0.2・pacote 22.0.2・npm-packlist 11.3.2・ssri 14.0.0・@npmcli/package-json 8.0.1 は `^22.22.2`、`^24.15.0`、`>=26.0.0` のどれか。tar 8.2.3 は `>=22`、tar 7.5.22 は `>=18` | registry の `latest` の metadata、node-tar v7.5.22 `package.json` |

#### 14.10.2 この章への補正

- 【14.12 で固定】C-2 は【提案】から確定へ改まった（14.12.2 の S2）。

| 番号 | 補正する所 | 補正 |
|---|---|---|
| C-1 | 14.4.3 の body | 葉が組む body の field を R-1・R-3・R-4 の形にする: `_id`・`name`・`description`・`dist-tags`・`versions`・`access`・`_attachments`、`dist.integrity`（sha512）・`dist.shasum`（sha1）、`_nodeVersion`。`_npmVersion` は足さない（葉は npm では無い）【提案】。R-1 に無い field（`dist.tarball` など）が要るかは報告に無いので、実装の時に 9.0.9 の `publish.js` で読む【未確認】 |
| C-2 | 14.4.3 の tag・access と `publishConfig` | 現行は npm CLI が `publishConfig` の `tag`・`access` を当てている（R-11。12.4.3 の (b) が引く npm 10.9.4 の `publish.js` 215〜222 行も同じ向き）。既存の機能を保つ為に、葉は、`--tag` が無い時に `publishConfig.tag`、`--access` が無い時に `publishConfig.access` を送る値に使う【提案】。明示の引数が優先する。結果の `tag`・`access` は引数の値のまま（無ければ null）で、key は足さない。`publishConfig` の他の key は読まない。`publishConfig.registry` は 14.3 の 5 の比較だけに使う |
| C-3 | 14.4.3 の成功の判定 | 「2xx が成功」は【提案】のままである。公式の契約は確認できていない（R-7・R-10）。合成の受け口は `201` を返す形にする |
| C-4 | 14.4.4 の 2FA の分類 | 葉が分類に使うのは、401 の `www-authenticate` だけである（14.5）。npm は本文でも EOTP と判定する（R-8）ので、header の無い 2FA の拒否は、葉では 401 の一般の失敗の文になる。どちらも終了 code 1 で、key は同じである。本文を分類に使うかは実装が決めてよいが、出力へは出さない（F12） |
| C-5 | 14.4.4 の dry-run | 葉の dry-run が出す HTTP は ping の 1 件だけである。現行の npm CLI が dry-run で出し得る他の照会（R-13）は出さない。現行の宣言のとおり、dry-run の成功は認証を保証しない |
| C-6 | 14.2 の組 B の archive | tar の library へ渡す option は R-15 の値に合わせる【提案】。bytes の一致は求めない（14.7 の 1） |
| C-7 | 14.2 の組 B と host の情報 | tar の library は env `USER` を読み得る（R-16。6.2.1 では未確認）。`portable: true` を渡し、A-7 の env の組に `USER`・`LOGNAME` を足す: 値を変えても、PUT の `_attachments` の bytes が変わらない事。通らない時は、library の採否を 14.7 の 1 の判断へ戻す |
| C-8 | 14.7 の 1 の期待の集合 | file の選択の規則は major で変わる（R-14）。期待の集合は、採用する npm-packlist の版を固定して作る。P1（最小の object）は README の書く使い方（`loadActual()` の tree）と違うので、未検証のままである |
| C-9 | F1（H1 を採らない）の裏付け | 現行の major でも、npm-registry-fetch とその依存は読込みの時に env を読む（R-17）。「子 process が無い」と「host の env を読まない」は別の条件で、A-6 と A-7 を別々に確かめる |
| C-10 | Node の版 | 現行の major は Node 18 を含まない（R-18）。`node >=18` を保つには、12.11.1 のとおり B の組か、葉の自前の code になる。tar 7.5.22 の engines は `>=18` で、tar を 6.2.1 と 7 系のどちらにするかは実装が選ぶ（どちらも A-6・A-7・A-12 を通す事） |
| C-11 | retry | PUT の retry は 0 のままである（14.4.3）。npm も 409 を再試行しない（R-9） |

- 受入条件への反映: A-2 に C-1 の field と `201` の受け口（C-3）、A-7 に C-7 の env を含める。C-2 は A-14 として足す: `publishConfig.tag`・`publishConfig.access` を持つ package で、引数が無い時は PUT の body にその値が載り、引数が在る時は引数の値が載る。結果の `tag`・`access` は引数の値のままである。
- 14.7 の判断点は 2 点のままである。C-2 は既存の動きを保つ向きの【提案】で、Sam のレビューで向きが違えば改める。

#### 14.10.3 残る未確認

- PUT の公式の server の契約と、失敗の status の対応（R-7・R-10）。B の組の版での R-1〜R-4・R-14〜R-16 の読み直し。全部の推移的な依存の監査。固定した版での、送らない事の試験（K-41・A-6・A-7）。

#### 14.10.4 採用の候補の版の engines の読取り（2026-12-31）

- 出所: 当枠が `https://registry.npmjs.org/<name>/<version>` を、認証の無い GET で読んだ値である（公開の metadata。秘密・`.npmrc` は使っていない）。package の宣言の値で、実行して確かめた物では無い。
- 14.2 の「tar 6.2.1 と npm-packlist 8.0.2 の engines の値そのものは、この作業で読んでいない【未確認】」と、14.8 の同じ項目は、この節で古くなった。

| package | 版 | `engines.node` | 直接の依存 |
|---|---|---|---|
| tar | 6.2.1 | `>=10` | chownr・mkdirp・yallist・minipass・minizlib・fs-minipass |
| npm-packlist | 8.0.2 | `^14.17.0`、`^16.13.0`、`>=18.0.0` のどれか | ignore-walk |
| libnpmpublish | 9.0.9 | `^16.14.0`、`>=18.0.0` のどれか | ssri・semver・ci-info・proc-log・sigstore・npm-package-arg・npm-registry-fetch・normalize-package-data |
| tar | 7.5.22 | `>=18` | chownr・yallist・minipass・minizlib・@isaacs/fs-minipass |

- 読める事: 組 B の候補の tar 6.2.1 と npm-packlist 8.0.2 の宣言は、どちらも Node 18 を含む。tar 7.5.22 も含む（R-18 と同じ値）。`node >=18` の契約（14.2、C-10）と、宣言の上では食い違わない。
- 読めない事: 推移的な依存（ignore-walk、minipass など）の engines は読んでいない。Node 18 での実際の読込みと動作は、A-12 で確かめる（未実施）。
- libnpmpublish 9.0.9 は F1 で採らない。値は 12.11.2 との照合の為に並べた。

### 14.11 版を固定した照合、旧実装の照合、#101 の型の確定（2026-12-31。`bb-buh7oq`・`bb-9019xh`）

- この節は、14.1〜14.10 より新しい。食い違う所は、この節が優先する。14.1〜14.10 の本文は変えていない。
- 出所: 当枠が読んだ原文（`https://unpkg.com/<name>@<version>/<path>` の認証の無い GET。保存していない）、worktree の中の旧実装、host の npm に同梱の package を使った合成 dir の probe。subagent 2 本（pack の経路、HTTP と環境の参照）を read-only で起こしたが、この節の根拠は当枠が自分で読んだ物に限った。

#### 14.11.1 #101 の登録の型（確定。14.7 の 2 を閉じる）

- Board の指示 `bb-9019xh`（送り主 sam-http）で、#101 の PR #172（`41bab52`）の登録の型が Sam の技術の承認を受けた。14.7 の 2 は判断点から外す。
- 型: `kind: 'private-registry'`、`registry`（登録先の URL）、`token`（server が発行する opaque な値）、`expiresAt: null`（期限は不明で、無期限の保証は無い）。
- 条件（指示の文のまま）: 接続元と npm の組で 1 件。成功した put だけが置き換える。通常の利用は宛先が一致する事。loopback で無い HTTP は断る。loopback の合成の fixture は可。2048 の上限は登録の技術の条件。
- この章と 13.2〜13.4 の【#101 候補】は、上の値に従う。#101 の形式が未決である事を、#106 を待たせる理由にしない。

#### 14.11.2 HTTP と環境の参照（libnpmpublish 9.0.9 の系統。原文）

| 版 | 場所 | 読めた事 |
|---|---|---|
| libnpmpublish 9.0.9 | `lib/publish.js` 8 行、`lib/provenance.js` 1・3 行 | 読込みの時点で `ci-info` と `sigstore` を `require` する。provenance を指定しない時も読み込まれる |
| ci-info 4.5.0 | `index.js` 5 行 | `const env = process.env`。読込みの時点で env を参照する |
| npm-registry-fetch 17.1.0 | `lib/default-opts.js` 5・8 行 | 既定の registry は `https://registry.npmjs.org/`。`noProxy` の既定は `process.env.NOPROXY` |
| npm-registry-fetch 17.1.0 | `lib/index.js` 123〜124 行 | proxy は `opts.httpsProxy` か `opts.proxy`、`noProxy` は `opts.noProxy` を下へ渡す |
| npm-registry-fetch 17.1.0 | `lib/index.js` 213〜247 行 | header は `user-agent`、`npm-auth-type`、`npm-scope`、`npm-session`、`npm-command`、`authorization`（Bearer か Basic）、`npm-otp` |
| npm-registry-fetch 17.1.0 | `lib/auth.js` 35・79〜97 行、`lib/errors.js` 28〜29・55・63 行 | 認証は registry の key に `:_authToken` を付けた opts か `forceAuth`。失敗の code は `E` と status、`EOTP`、`EAUTHIP` |
| make-fetch-happen 13.0.1 | `lib/remote.js` 8・38 行 | `@npmcli/agent` の `getAgent` を使う |
| @npmcli/agent 2.2.2 | `lib/proxy.js` 13〜17・64〜75 行 | 読込みの時点で env の `https_proxy`・`http_proxy`・`proxy`・`no_proxy` を取り込む。`proxy` の指定が無い時は、その値を使う |

- 読める事: libnpmpublish 9.0.9 を使うと、provenance を使わなくても env を参照する module が読み込まれ、proxy を渡さない時は env の proxy が使われ得る。F1（libnpmpublish と npm-registry-fetch を採らず、葉が HTTP を直接送る。H2）を保つ根拠になる。
- `.npmrc` を自分で読む行は、上の grep（`npmrc`）では npm-registry-fetch 17.1.0 の `lib/` の 5 file に無かった。他の file と推移的な依存は見ていない。
- 確かめていない事: env の proxy を opts で止める手段。`lib/publish.js` の body の組み立ての行ごとの照合（この節には書かない）。`child_process` の有無（この系統の全部の依存では見ていない）。engines は、上の全部の package の宣言が Node 18 を含む（14.10.4 と同じく宣言の値）。

#### 14.11.3 P1（npm-packlist に最小の object を渡す形）の probe

- 条件: host の npm に同梱の npm-packlist 10.0.4、@npmcli/arborist 9.4.3、ignore-walk 8.0.0、Node v24.16.0。合成 dir は `mktemp -d` で作り、終わりに消した。依存の install、実の registry、秘密、npm CLI の起動は無い。
- 採用の候補の 8.0.2 そのものでは走らせていない（両 worktree の `node_modules` にその版が無く、install は指示の範囲の外）。8.0.2 の `lib/index.js` と host の 10.0.4 の `lib/index.js` の `diff` の変更の塊は 4 か所 である（この節を書く時に取り直した値）。8.0.2 の `ignore-walk` の範囲は `^6.0.4` で、probe の 8.0.0 とは版が違う。従って、下は参考の値で、8.0.2 の証明では無い。

| 場合 | `{path, package, isProjectRoot: true}` | `isProjectRoot` 無し | `edgesOut` に空の Map | Arborist の `loadActual()` |
|---|---|---|---|---|
| `.gitignore` だけ | 一致 | 一致 | 一致 | 基準 |
| dependencies 在り・bundle 無し | 一致 | 落ちる | 一致 | 基準 |
| `bundleDependencies` 在り | 落ちる | 落ちる | 落ちない | 基準 |
| `bundleDependencies` が空 | 一致 | 一致 | 一致 | 基準 |
| `files` と `.npmignore` | 一致 | 一致 | 一致 | 基準 |

- 「一致」は、file の集合と順が Arborist の tree の結果と同じ事。「落ちる」は `Cannot read properties of undefined (reading 'get')`（`edgesOut` が未定義）で、promise の外で起きて `try`/`catch` では受けられなかった。
- 読める事: `bundleDependencies` が空で無い dir を除けば、`isProjectRoot: true` を付けた最小の object で、probe の範囲では Arborist と同じ結果になった。`isProjectRoot` を付けない形は採らない。
- 読めない事: `bundleDependencies` 在りの場合に空の Map で落ちなかったが、合成 dir に依存の実体を置いていないので、bundle の中身が正しく入るかは分からない。workspaces、symlink、nested の `package.json` は試していない。
- P1 の扱い: 【提案】のままで、受入は A-12 と 14.7 の 1 の基準（固定した 8.0.2 で、fixture の固定の一覧と file の集合が同じ）で #111 の側で確かめる。成り立たない時の最小の代替は、(a) `@npmcli/arborist` の `loadActual()` で tree を作る（その契約と env・子 process の有無は、この作業で読んでいない【未確認】）、(b) 葉が `files`・`.npmignore` の規則を自分で持つ、のどちらかである。

#### 14.11.4 script・`bundleDependencies` の在る dir を断る案は、未合意である

- 【14.12 で固定】この節の「未合意」と 3 つの選択肢は古くなった。Sam の技術の判断で、S3・S4 の形（範囲を絞った拒否）に決まった。

- 14.2 の組 C と「B の追加の断り」は、既存の publish の機能を変える【未合意の案】である。確定として扱わない。
- 旧実装の事実: wrapper（`packages/commands/src/npm/lib/npm.ts`）は `--ignore-scripts` を渡していない。lifecycle と bundle を扱う code は wrapper に無い（grep 0 件）。dir の pack と script の実行は、起こした npm CLI に任せている（npm CLI の側の動きは 12.5 の【照合】で、この節では取り直していない）。
- 変わる事: 該当の dir の publish が、成功から終了 code 1（HTTP 0 件）へ変わる。tarball の経路は変わらない。
- 外部 CLI を起こさない事と両立する、最小の選択肢（ユーザーの判断が要る）:
  1. 断る（14.2 の案）。利用者は先に build して tarball を渡す。
  2. script を走らせずに pack して publish する。子 process は 0 件だが、build の成果物が無いまま公開され得る。黙って変えない為の表示が要る。
  3. `bundleDependencies` だけ、Arborist の tree で対応する（14.11.3 の (a)。未確認）。
- 外部 CLI を起こして script を走らせる形は、外部 CLI の禁止と両立しないので、選択肢に入れない。

#### 14.11.5 C-2 の照合（仕様にしない）

- 【14.12 で固定】この節の「仕様にしない」「Sam の判断待ち」は古くなった。S2 で確定した。旧実装の事実の記述は、そのまま有効である。

- 旧実装の事実: `--tag`・`--access` は、引数が在る時だけ npm CLI へ渡す（`npm.ts` 115〜116 行）。結果の `tag`・`access` は、引数が無ければ `null` である（129〜130 行）。wrapper は `publishConfig.tag`・`publishConfig.access` を読んでいない。
- 従って、引数が無い時に `publishConfig` の値が registry へ届いていたかは、npm CLI の中の動きで決まる。それはこの作業で確かめていない。
- 14.10.2 の C-2（引数が無い時に `publishConfig.tag`・`publishConfig.access` を送る値に使う）は、確定の仕様として扱わない。Sam の判断待ちにする。確定しているのは、結果の `tag`・`access` が引数の値（無ければ `null`）である事だけである。

#### 14.11.6 確定した範囲と、残る条件

- 【14.12 で固定】この節の「残る条件（3 点）」は古くなった。1 と 2 は S3・S4・S2 で閉じ、残るのは 3（A-12 の実証）だけである。

- 確定: #101 の登録の型（14.11.1）。F1・H2（libnpmpublish と npm-registry-fetch を採らない。14.11.2 がその根拠）。tarball の経路（組 A）。結果の `tag`・`access` の形。
- 残る条件（3 点）:
  1. script・`bundleDependencies` の在る dir の扱い（14.11.4 の選択肢）。ユーザーの判断。
  2. C-2（14.11.5）。Sam の判断。
  3. P1 を固定した 8.0.2 で確かめる事（A-12）。実装の側（#111）の試験で行う。成り立たない時の手段は 14.11.3。
- #165 へ渡す共通の確定条件（14.6）は、上の 3 点で止めない。組 A に掛かる受入条件は、3 点に依らない。

#### 14.11.7 npm-packlist 8.0.2 の原文の読取り（当枠。2026-12-31）

- 出所: 当枠が `https://unpkg.com/npm-packlist@8.0.2/lib/index.js`（456 行）と同じ版の `package.json`、`https://unpkg.com/ignore-walk@6.0.4/lib/index.js`・`@6.0.5`（どちらも 310 行）を、認証の無い GET で読んだ（保存していない）。静的な読取りで、実行はしていない。
- 14.11.3 の「8.0.2 そのものでは走らせていない」は変わらない。この節は、8.0.2 の code の上で P1 の条件が読める事を足すだけである。

| 場所（8.0.2 の `lib/index.js`） | 読めた事 |
|---|---|
| 84 行 | walker の path は `opts?.path` か `tree.path` |
| 97 行 | `this.tree = tree` |
| 368〜370 行 | `tree.isProjectRoot` が真の時、束ねる対象は `tree.package.bundleDependencies`、無ければ `[]` |
| 371〜373 行 | 偽の時、束ねる対象は `dependencies` と `optionalDependencies` の key |
| 376〜377 行 | 束ねる対象の 1 件ごとに `this.tree.edgesOut.get(dep)` を呼ぶ |
| 443〜456 行 | 公開の関数は `walk(tree, options, callback)`。`new PackWalker(tree, { ...options, isPackage: true })` を作り、promise を返す |
| 3〜5 行 | `require` は `ignore-walk`・`fs`・`path` の 3 つ。`child_process` と `process.env` の一致は 0 件 |

- `package.json`: 版は 8.0.2、`engines.node` は `^14.17.0 || ^16.13.0 || >=18.0.0`、依存は `ignore-walk: ^6.0.4` だけ。
- ignore-walk 6.0.4 と 6.0.5 の `lib/index.js`: `child_process` と `process.env` の一致は 0 件。`require` は `fs`・`path`・`events`・`minimatch`。
- 読める事: 8.0.2 の code の上では、`isProjectRoot` が真で `bundleDependencies` が無い（か空の）object なら、376 行の繰返しは 0 回で、`edgesOut` は読まれない。14.11.3 の probe（10.0.4）の結果と同じ向きである。`isProjectRoot` が偽で `dependencies` に key が在ると、377 行で `edgesOut` が要る。
- 読めない事: 上の行の他で tree から読む property（`workspaces` など）は、この節で読み直していない。minimatch の中は見ていない。実際の file の集合が Arborist の結果と同じかは、A-12 で確かめる（未実施）。

### 14.12 固定仕様（14 章の正本。2026-12-31。指示 `bb-fh93au`、送り主 sam-http）

- この節は、#106 への Sam のレビューの回答を受けて、14 章を 1 つの固定仕様に整えた物である。14.1〜14.11 と 13.14 の食い違う記述より、この節が優先する。この節が触れない所（14.1 の契約の表、14.3 の順、14.4 の I/F、14.5 の失敗の表、14.6 の A-1・A-2・A-5〜A-11・A-13、14.10.2 の C-1・C-3〜C-11、14.11.1〜14.11.3、14.11.7）は、そのまま有効である。
- この節は文書だけである。実装、試験 code、試験の実行は無い。

#### 14.12.1 決定の出所の分離

| 出所 | 決めた事 | 場所 |
|---|---|---|
| 本人の決定（ADR） | host の設定を読まない（D1）。子 process は 0 件（D2）。宛先は登録先と比べ、不一致は断る（D4） | ADR 0002、12.12 |
| Sam の技術の判断 | F1〜F13 | 13.14（指示 `bb-8n6s6l`） |
| Sam の技術の判断 | #101 の登録の型 | 14.11.1（指示 `bb-9019xh`） |
| Sam の技術の判断 | 下の S1〜S6 | この節（指示 `bb-fh93au`） |

- この節は、本人の新しい決定でも、新しい ADR でも無い。ADR 0002 と 12.12 の本文は変えていない。S1〜S6 は、ADR 0002 の D1・D2 の下での技術の選び方である。
- 下の表の「当枠の具体化」は、指示の文に無い細部を当枠が埋めた所である。Sam のレビューで違えば改める。

#### 14.12.2 固定した事

| 番号 | 対象 | 固定した事 |
|---|---|---|
| S1 | HTTP の出し方 | F1 の H2 を採用する。葉が Node の組込みの `node:https`・`node:http` で直接出す。外部 CLI は起こさない。env を参照する library（libnpmpublish、npm-registry-fetch とその依存）は使わない。13.14 の F1 の「証明の前は、採用を確定にしない」は古くなった。K-41 と A-7 は、実装の受入の試験として残る |
| S2 | `publishConfig` の `tag`・`access`（C-2） | 明示の引数が優先する。`--tag` が無い時は `package.json` の `publishConfig.tag`、`--access` が無い時は `publishConfig.access` の有効な値を、送る値に採る。どちらも無い時は、14.4.3 のまま（tag は `latest`、`access` は null）である。結果の JSON の `tag`・`access` は、明示の引数の値か null のままで、key は足さない。`publishConfig.registry` は登録先との一致の比較だけに使い、宛先にしない。不正な値は、黙って捨てずに明示して断る（終了 code 1、HTTP 0 件）。`publishConfig` の他の key は読まない |
| S3 | lifecycle hook の在る dir | 「`scripts` が在る dir の全部」は断らない。断るのは、target が dir で、`scripts` の `prepublishOnly`・`prepack`・`prepare`・`postpack`・`publish`・`postpublish` のどれかが空で無い時だけである。終了 code 1、HTTP 0 件。`error` に hook の名前と、完成済みの tarball を渡す案内を書く。黙って省いて publish する事はしない。`test`・`dev`・`build` などの他の script は妨げない。target が完成済みの tarball の時は、hook の有無を判定せずに処理する |
| S4 | `bundleDependencies` が空で無い dir | 未対応である。S3 と同じ形で断る（終了 code 1、HTTP 0 件、tarball の案内）。完成済みの tarball の経路は保証する。Arborist を使う追加の対応は、この仕様では広げない（別の未決。14.12.5） |
| S5 | P1（file の選択） | 固定した npm-packlist 8.0.2 に `{path, package, isProjectRoot: true}` を渡す形を使う。8.0.2 での実証が必須で、A-12 として #111 が行う。実証が成り立たない時だけ、最小の見直しを行う（手段の候補は 14.11.3 の (a)・(b)。先に選ばない） |
| S6 | 進め方 | tarball の経路（組 A）と、確定した直接の HTTP は、A-12 を待たずに実装へ進める。#108・#165 の独立試験も先に進めてよい |

- S2 の有効な値【当枠の具体化】: `publishConfig.tag` は、`--tag` の引数の検査（14.1）と 14.3 の 6 の検査を通る文字列。`publishConfig.access` は `public` か `restricted`。key が在って、これに合わない値（文字列で無い値、空の文字列を含む）は不正な値として断る。断り方は、14.5 の「manifest の不整合」の行と同じ（終了 code 1、固定の文）である。
- S3 の「空で無い」【当枠の具体化】: 値が長さ 1 以上の文字列である事。key が無い時と、値が空の文字列の時は断らない。文字列で無い値の扱いは指示に無いので、断る側に寄せる。判定は 14.3 の 4 の段で行う。
- S4 の「空で無い」【当枠の具体化】: `bundleDependencies`（`bundledDependencies`）が、要素を 1 つ以上持つ配列か、`true` である事。
- S2 の根拠は、指示の文が引く npm の公式の文書（`https://docs.npmjs.com/cli/v9/configuring-npm/package-json/` の `publishConfig`）である。S3 の 6 つの名前の根拠は、指示の文が引く `https://docs.npmjs.com/cli/v11/using-npm/scripts/` と、14.10.1 の R-12 である。当枠は、この節を書く時にこの 2 つの頁を取り直していない。

#### 14.12.3 変わる互換性の範囲

現行（14.1 の【現行】）から変わる事を、ここに集める。ここに無い公開の契約（usage、引数の検査と終了 code 2、成功の結果の key の集合、結果の `registry`・`tag`・`access`、届かない registry の文、tarball の target の使い方）は変えない。

| 番号 | 変わる事 | 現行 | 固定の後 | 出所 |
|---|---|---|---|---|
| V1 | 6 つの hook のどれかが空で無い dir の publish | npm CLI が hook を走らせて publish する | 終了 code 1、HTTP 0 件。tarball を渡せば publish できる | S3（Sam の技術の判断。前提は ADR 0002 の D2） |
| V2 | `bundleDependencies` が空で無い dir の publish | npm CLI が pack して publish する | 終了 code 1、HTTP 0 件。tarball を渡せば publish できる | S4 |
| V3 | host の設定・認証（`.npmrc`、`npm_config_*`、`NPM_TOKEN` など、env の proxy） | 受けた env を npm へ渡す | 読まない。登録済みの 1 件の資格情報だけを使う | ADR 0002 の D1 |
| V4 | `--registry` が無い時の `publishConfig.registry` | npm 自身に任せる | 登録先と比べ、不一致は終了 code 1、HTTP 0 件 | ADR 0002 の D4 |
| V5 | `pingSkipped` と「ping を省く」の行 | 条件に依って true、stderr に行 | key は残り、値は常に false。行は出ない | 13.6、14.1 |
| V6 | scope の registry の指定（`--@scope:registry=`） | 葉が npm へ足す | 作らない | 13.5、14.1 |
| V7 | npm が PATH に無い時の終了 code 4 | 返る | 届かなくなる。定義と宣言は残す | 12.11.5、14.1 |
| V8 | 失敗の `error` の続き | npm の出力の先頭を伏せた物 | 固定の文だけ。応答の本文・header は出さない | F12、14.5 |
| V9 | 成功の結果の `name`・`version` の出所 | npm の `--json` の出力で上書き | manifest の値 | 14.4.3 |
| V10 | dry-run が出す HTTP | npm CLI に依る（14.10.1 の R-13） | ping の 1 件だけ | C-5 |

- 保つ事（S2）: 引数が無い時の `publishConfig.tag`・`publishConfig.access` は、送る値に採る。旧 wrapper はこの 2 つを読んでおらず（14.11.5）、現行の動きは npm CLI の中に在る。当枠は npm CLI の実動を確かめていない。
- V1・V2 は、既存の publish の機能を狭める変更である。範囲は上の条件に限る。他の dir（hook が無いか空で、`bundleDependencies` が無いか空の物。他の script が在ってもよい）は、既存の機能として保つ（組 B）。

#### 14.12.4 受入条件の改め

14.6 の表のうち、下の行をこの形へ改める。他の行は 14.6 と 14.10.2 の反映のままである。どれも未実施である。

| 番号 | 渡す先 | 条件 |
|---|---|---|
| A-3 | #111・試験 | 組 B: 6 つの hook が無いか空で、`bundleDependencies` が無いか空の dir の publish が成功する。`test`・`build` などの他の script を持つ dir も同じに成功する。要求の数は A-2 と同じ。PUT の `_attachments` の archive を展開した file の集合が、fixture の固定の一覧と合う |
| A-4 | #111・試験 | 6 つの hook の各が空で無い dir と、`bundleDependencies` が空で無い dir は、終了 code 1、HTTP 0 件。`error` に hook の名前（か `bundleDependencies`）と tarball の案内が在る。hook の値が空の文字列の dir は断らない。同じ `package.json` を持つ完成済みの tarball は、A-2 と同じに成功する。K-47 |
| A-12 | #111 | 固定した npm-packlist 8.0.2 に `{path, package, isProjectRoot: true}` を渡す形で、fixture の固定の一覧と file の集合が同じになる事を実証する（P1）。あわせて、Node 18 で、束ねた成果物の読込みと A-2・A-3 が通る（`engines` の `node >=18` を変えない） |
| A-14 | #111・試験 | `publishConfig.tag`・`publishConfig.access` を持つ package で、引数が無い時は PUT の body にその値が載り、引数が在る時は引数の値が載る。結果の `tag`・`access` は引数の値か null である。不正な値（S2）は終了 code 1、HTTP 0 件 |

- 依存: A-3 は A-12 に依る。A-1・A-2・A-4〜A-11・A-13・A-14 は A-12 に依らない（S6）。
- 完了の扱いは 14.6 のままである: A-2 だけが通り A-3 が通らない状態は、未完了である。A-12 が成り立たない時は S5 の見直しへ戻す。dir を黙って外さない。

#### 14.12.5 残る実証と、範囲の外の未決

- 残る実証は 1 つである: 製品の側の A-12（P1 を固定した 8.0.2 で確かめる）。14.11.7 は 8.0.2 の code の静的な読取りで、実証では無い。
- 14.7 の判断点（2 点）と 14.11.6 の残る条件の 1・2 は閉じた。
- この仕様を止めない、別の未決: `bundleDependencies` の dir を Arborist で対応するか（S4）。直接の使用で資格情報を受ける手順（#96）、proxy の設定、2 つ以上の registry（14.7 の末尾のまま）。
- 14.6 と 14.12.4 の受入条件は、仕様の未決では無く、実装と試験の側で行う確かめである（全部が未実施）。

#### 14.12.6 この節で古くなった記述

| 場所 | 古くなった記述 | 今の扱い |
|---|---|---|
| 14 章の題、冒頭 | 「未承認」「全部が【提案】」 | 14.12 が固定した範囲は確定 |
| 13.14.1 の F1 | 「証明の前は、採用を確定にしない」 | S1 |
| 13.14.1 の F2 | 「候補のままで、実証できるまで未対応」 | S5、A-12。dir のサポートは保つ |
| 13.14.1 の F3、14.2 の C の判定 | hook の key が在る dir を断る | S3（空で無い hook だけ） |
| 14.7 | 判断点 2 点 | 閉じた（14.12.5） |
| 14.10.2 の C-2 と末尾 | 【提案】、「向きが違えば改める」 | S2 |
| 14.11.4 | 「未合意」、3 つの選択肢 | S3・S4 |
| 14.11.5 | 「仕様にしない」「Sam の判断待ち」 | S2 |
| 14.11.6 | 残る条件 3 点 | 残る実証 1 つ（14.12.5） |

#### 14.12.7 この節で行っていない事

- 実装、試験 code、試験の実行、build、依存の install、library の呼出し、npm-packlist 8.0.2 の実行、指示の文が引く公式の頁の取り直し。
- 実の registry への操作、実の publish、実の秘密・実の認可を使う操作。merge、Issue の close、Actions の起動、新しい ADR、ADR 0002 と 1〜13 章の本文の書換え、#101 の仕様の変更。
