# npm 既存 publish コマンドの登録済み資格情報の利用（#106）

- 対象: Issue [#106](https://github.com/agent-hand/superbash/issues/106)。実装は #111、独立試験は #108（#111 の本文の記載）
- 基点: develop `585d29a`、branch `docs/106-npm-use-spec`
- 状態: 初版。Sam の仕様レビュー前。この文書の【提案】はどれも未承認である
- 範囲: 既存の `npm publish` の葉が、共通管理の登録済み資格情報を実行の時に受け取って使う接合だけ。登録と Token の発行（#101・#49）、共通側の保管と受渡しの実装（#89）、新しい CI の機構は含めない
- この作業では製品 code・試験 code を変えていない。実の registry・実の秘密・実の認可は使っていない。6 章の試験はどれも未実施である

## 0. 記述の区分

| 印 | 意味 |
|---|---|
| 【現行】 | 基点 `585d29a` の code・試験を読んで確かめた事（`file:行`） |
| 【確定】 | #89 の文書が【確定】と書いている事。出所は #89 の 10 章の記載である |
| 【#101】 | #101 の文書に書かれている事。その文書の中の印（【提案】・【決定】など）を併記する |
| 【公式】 | #101 の 2.2 の照合（O-1〜O-7）の引用。この作業では原文を取り直していない。実動は確かめていない |
| 【提案】 | この文書が出す案（未承認） |
| 【未確定】 | 根拠が足りず、この文書が決めない事（7 章に番号を付ける） |

印の無い文は説明である。

## 1. 参照した物

- #89: `docs/specs/credential-interface.md`（基点 `585d29a` の物）。5.9（実行時の受渡し）、5.10（失敗時の結果）、6 章（責務の境界）、P-2・P-11・P-12・P-13・P-23・P-27、U-6・U-10、T-31〜T-42・T-57
- #101: `docs/specs/npm-credential-registration.md`（`origin/develop` `7e0cb4f` の物。PR #114 の head `60a0a08` の同じ file と差分が無い。この branch の基点 `585d29a` には無い）。5.3、6 章、7 章、9 章（N-11〜N-13・N-15）、2.2（O-1〜O-7）
- #101 の承認の状態: 9 章の【決定】は Board の指示 `bb-4v8ejq` による（#101 の記載）。#101 の冒頭は、Sam が `7ff2877` の本文をレビューし、登録の流れと typed credential の、合成での実装の範囲を承認した事と、決定を反映した後の本文は Sam のレビューを受けていない事を書く。この文書は #101 の【提案】を未確定として扱い、変わった時はそれに従う（U-9）
- Issue #106・#111 の本文（2026-12-31 に `gh issue view` で読んだ）
- code: `packages/commands/src/npm/lib/npm.ts`、`packages/commands/src/lib/{runtime,secrets,stdin,proc,errors}.ts`、`packages/commands/tests/publish.test.js`、`packages/commands/tests/helpers/publish.js`、`packages/superbash/src/mcp/{exec,server}.rs`、`packages/superbash/src/sandbox.rs`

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
- 【#89 の 5.9 の【提案】】未登録・scope の誤りの時は、対象の command を起こさない。別の接続・別の対象・host の既存認証へ fallback しない。秘密を argv・env に載せない。
- 【提案】既存の `publishPackage` の処理（対象の解決、manifest の読取り、registry の食い違いの確かめ、ping、npm の起動、結果の形、redaction）は変えずに使う。足すのは、(1) manifest の宣言、(2) 対象を指す実行引数、(3) stdin の読取りと検査、(4) npm へ Token を渡す一時の設定、(5) host の認証を npm に読ませない隔離、だけとする。
- 【提案】葉は資格情報を保存しない。受け取った値は、その 1 回の実行の中だけで使う（#111 E1「個別保管なし」）。

### 3.2 manifest の宣言【提案】

- `npm publish` の葉に `targetBinding: {credentialRef, targetArg}` を付ける（形は #89 第 12 版 P-12 の【確定】。npm の credential は対象を持つので `targetArg` を持つ。#101 7.1）。
- `credentialRef` の値は、#101 の登録の宣言と同じ `npm` とする（#101 の宣言の例。`origin/develop` `7e0cb4f` の 103 行）。
- `targetArg` は 3.3 の引数を指す。

### 3.3 対象を指す実行引数と対象キー

【#101 7.3】Server は実行引数だけからは package の名前を得られないので、対象を指す実行引数が要る。

【提案】

- 引数 `--credential-target <名前>` を足す（必須。名前は U-2）。値は、登録の時に選んだ対象と同じ文字列で、package の名前（`name`・`@scope/name`）か `@scope` である（#101 7.1 の【提案】の `target`）。
- 形は #101 5.3 の登録の検査と同じ物だけを受ける（package は npm の名前の規則で小文字だけ。scope は `@` で始まり `/` を含まない）。正規化はしない（#101 7.1 の【提案】）。合わない時は使い方の誤り（終了 code は `EXIT.USAGE`）で、npm を起動しない。
- Server は、この引数の値から `targetKey` を作る（#89 P-2・P-12）。葉は `targetKey` を作らず、保存先も知らない（#89 6 章）。
- package 用の登録と scope 用の登録のどちらを使うかは、呼ぶ側がこの引数で指す。葉も Server も、一方が無い時に他方を探さない（別の対象へ fallback しない。#89 5.9）。

### 3.4 実行時の受渡し（Server から葉）

- 【確定】stdin は 1 行の JSON `{"credentialRef":"…","credentials":{…}}`（#89 P-27）。#89 5.9 の【提案】は、その後に改行 1 つを置く。
- 【#101 6 章の【提案】】`credentials` の型:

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
4. `targetName` が `--credential-target` の値と同じ文字列。
5. 期限（3.8）。
6. 対象と package の一致: manifest の `name` が、`targetType: package` なら `targetName` と同じ、`scope` なら `targetName + "/"` で始まる（#101 7.3 (3)）。manifest を読めず `name` が null の時（`npm.ts:37-47`）は、一致を確かめられないので断る。
7. registry（3.7）。

上限を超える stdin と端末からの入力は、現行の `readStdinText` のとおり使い方の誤りになる（`stdin.ts:8`、`stdin.ts:14`）。

### 3.6 葉から npm CLI への受渡し【提案】（成立は未確認。U-3）

- Token を、npm の argv、葉が Server から受けた env の写し、host の `~/.npmrc`、package の dir に載せない・書かない。
- 葉は、実行ごとに一時の dir（所有者だけが読める）を作り、その中に npm の利用者設定の file を作る。内容は、固定の registry に対する `_authToken` の 1 項目だけである。`npm publish` に `--userconfig <その file の path>` を渡す（path は秘密で無い）。
- 一時の dir は、成功・失敗・時間切れ・起動の誤りのどの終わり方でも消す。
- host の認証を npm に読ませない隔離: npm へ渡す env から、`NPM_TOKEN`・`NODE_AUTH_TOKEN` と、`npm_config_` で始まる（大小を区別しない）名前のうち認証・設定 file・registry を指す物を除く。global の設定 file は、同じ一時の dir の空の file を指す。
- `npm ping` には Token を渡さない（同じ隔離だけを行い、`_authToken` の無い設定で起動する）。
- 確かめていない点（U-3）: (a) sandbox の中で一時の dir に書けるか（2.4）。(b) package の dir の `.npmrc` に同じ registry の `_authToken` がある時、npm がどちらを使うか。葉がそれを見つけた時に断る案があるが、npm の設定の優先の順を公式の source で照合していない。(c) 除く env の名前の正確な一覧。これらは、#111 の最初に、合成の npm と公式の source の照合で確かめてから固定する。確かめられない時は、この節の方法を採らない。

### 3.7 registry【提案】（U-1 の案 A の場合）

- `credentials.registry` は 1 つに固定である（#101 6 章の【提案】）。葉は、常に `--registry https://registry.npmjs.org/` を npm へ渡す。scope 付きの package では、既存の `--@scope:registry=` も付ける（`npm.ts:114`）。
- 呼ぶ側の `--registry` は、無いか、固定の registry と同じ（既存の `sameRegistry` の比べ方。`npm.ts:49-52`）時だけ受ける。違う時は使い方の誤りで、npm を起動しない。
- `publishConfig.registry` が固定の registry と違う時は、既存の食い違いの確かめ（2.1）で断る。
- 葉が常に `--registry` を渡すので、`pingSkipped` は常に false になる（`npm.ts:137`）。
- 影響: 現行で `--registry` を使って行える他の registry への publish（host の `npm login` に依る物）は、この葉ではできなくなる。これを受け入れるかは U-1 である。

### 3.8 期限

- 【#101 6 章】更新（refresh）はしない。期限の後は登録し直す。期限の失効を成功として扱わない（N-2 の【決定】）。#89 は、取得した資格情報の期限切れの扱いを図に無いとしている（U-10）。
- 【提案】葉は、`expiresAt` が実行の時刻以前の時、npm を起動せずに断る（`credential_expired`）。Server は `credentials` の中身の型を知らないので（#89 P-11、6 章）、この確かめは葉が行う。
- 【提案】期限の前でも、registry が Token を断る事はある（利用者による失効など）。その時は `publish_failed` で、再登録への切替えや host の認証への fallback はしない。
- 余裕の時間を置くかは決めていない（U-11）。

### 3.9 2FA

- 【#101 7.2】登録は `bypass_2fa` を送らない（既定は false。O-4）。
- 【#101 7.3・公式】package の publish の既定は「2FA、または bypass 2FA 付きの granular token」である（O-5）。2FA を要る設定の package では、登録した GAT での publish に 2FA の要求が返り得る。登録の成功と publish の成功は別で、接合は未実証である（N-13）。
- 【公式】`Require two-factor authentication and disallow tokens` の package は、token で publish できない（O-5）。
- 【現行】葉は npm に stdin を渡さないので（2.1）、npm は OTP の入力を受け取れない。
- 【提案】この文書は、OTP を受ける引数・画面・中継を足さない（機能の追加になるため）。2FA の要求が返った publish は失敗として返す（4 章）。Token の入力へ切り替えない（#89 5.10）。
- 【未確定】上の組合せで、登録した GAT が実際にどの設定の package へ publish できるかは、確かめていない。Sam の判断が要る（U-4）。

### 3.10 必要な権限

| 項目 | 葉が要る値 | 根拠 |
|---|---|---|
| 対象 | publish する 1 つの package、またはそれを含む 1 つの `@scope` | #101 7.2 |
| package・scope の権限 | `read-write`（`Read and write (publish and stage)` に当たる） | #101 7.2、O-4 |
| organization の権限・`packages_all`・`bypass_2fa`・`cidr_whitelist` | 要らない。登録も送らない | #101 7.2 |

- 葉は `permission` が `read-write` で無い credential を断る（3.5）。
- 登録した利用者がその package・scope へ publish できる事は登録の前提で、登録は発行の前にこれを確かめない（#101 N-7 の【決定】）。権限が足りない時は、registry が publish を断り、`publish_failed` になる。

## 4. 失敗の結果

### 4.1 共通側の失敗（葉を起こさない）

code の名前は #89 5.10 の表の物である（第 12 版で固定の名前を採用すると確定、と #89 が書く）。

| 条件 | code |
|---|---|
| header が型に合わない | `scope_invalid` |
| scopeId を決められない | `scope_unbound` |
| 実行引数が宣言に合わない（`--credential-target` が無い時を含む） | `invalid_input` |
| そのキーに登録が無い（別の対象・別の project・別の接続の登録しか無い時を含む） | `not_registered` |
| 読取ができない | `store_failed` |

host に `npm login` の状態があっても、結果は変わらない。

### 4.2 葉の失敗【提案】

結果の JSON に、固定の `code` を足す（U-8）。`error` の文に、stdin の内容・Token を入れない。

| 条件 | 終了 code | `code` | npm の起動 |
|---|---|---|---|
| `--credential-target` の形の誤り、`--registry` が固定の registry と違う、stdin が上限を超える | `EXIT.USAGE` | —（現行の使い方の誤りの形） | しない |
| stdin が無い・JSON で無い・型に合わない・`credentialRef` が違う（3.5 の 2・3） | 1 | `credential_invalid` | しない |
| `expiresAt` が過ぎている | 1 | `credential_expired` | しない |
| `targetName` と引数の不一致、package の名前との不一致、名前を読めない（3.5 の 4・6） | 1 | `target_mismatch` | しない |
| `publishConfig.registry` の食い違い | 1 | 現行の error のまま | しない |
| registry に届かない（ping） | 1 | 現行の error のまま | publish はしない |
| npm publish が失敗（認証の拒否、権限の不足、2FA の要求、版の重複など）・時間切れ | 1 | `publish_failed` | した |
| npm が PATH に無い | 4 | 現行のまま | できない |

- 2FA の要求を他の失敗と分ける code を置くかは、npm の `--json` の失敗の出力の形を確かめていないので決めない（U-4）。
- どの失敗でも、host の認証での再試行、別の対象の登録での再試行、Token の入力の要求は行わない。

## 5. 非露出

- 【提案】Token と stdin の内容を、次のどこにも出さない・残さない: 葉の argv、npm の argv、Server が葉へ渡す env、葉の stdout・stderr、結果の JSON、log、host の `~/.npmrc`、package の dir、実行の後の一時の dir。
- 【提案】葉は、`token` を読めた時点で redactor に足す（3.5 の 1）。npm の出力に Token が混ざっても、既存の `redact`（`npm.ts:147-148`）と形による伏せ（`secrets.ts:13-14`）で伏せる。
- 【#89 5.10】結果・画面・log に、取得した値、個別コマンドの `reason` の文・stderr を入れない。
- 【#89 P-23 の【確定】】通常の MCP 実行には、登録専用の stdin・ID・`put` が無い。この葉は登録を行わない。

## 6. 試験の期待（E3。どれも未実施。試験 code は別担当）

実在の registry・実の秘密は使わない。既存の偽の npm（argv・cwd・`NPM_*` の env を記録する。`helpers/publish.js:25-51`）と、合成の値だけを使う。葉の単体の試験は、stdin を直接渡す（`helpers/publish.js:117-122` の `input`）。`--userconfig` の file の中身の確かめ（値そのものは記録せず、合成の値と一致したかだけ）は、偽の npm の拡張が要る。

### 6.1 葉の単体

| 番号 | 条件 | 期待 |
|---|---|---|
| K-01 | 正しい package の credential、dir の `name` が一致 | 終了 code 0、`ok:true`。偽の npm の argv に `publish`・絶対 path・`--registry https://registry.npmjs.org/`・`--userconfig` がある。argv と記録した env に合成の Token が無い。起動の時、`--userconfig` の file の Token が合成の値と一致。終了の後、その file と一時の dir が無い |
| K-02 | scope `@s` の credential、package `@s/a` | 成功。argv に `--@s:registry=` がある |
| K-03 | scope `@s` の credential、package `@s2/a`・`a` | `target_mismatch`。ping も publish も起動しない |
| K-04 | package `a` の credential、manifest の `name` が `b`。manifest を読めない tarball | `target_mismatch`。起動しない |
| K-05 | `--credential-target` の値と `targetName` が違う | `target_mismatch`。起動しない |
| K-06 | `expiresAt` が過去・実行の時刻と同じ | `credential_expired`。起動しない |
| K-07 | stdin が空・JSON で無い・2 行・`credentialRef` が違う・`kind` が違う・`registry` が違う・`token` が空・`permission` が違う・`expiresAt` が読めない／無い | `credential_invalid`。起動しない。出力に stdin の内容が無い |
| K-08 | stdin が 64 KiB を超える。`--credential-target` の形の誤り（大文字、scope に `/`）。`--registry` が他の registry | 終了 code は `EXIT.USAGE`。起動しない |
| K-09 | `publishConfig.registry` が他の registry | 終了 code 1。起動しない（既存の試験と同じ） |
| K-10 | 偽の HOME の `~/.npmrc` に別の合成の Token、env に `NPM_TOKEN`・`NODE_AUTH_TOKEN`・`npm_config_userconfig` | 正しい stdin: 偽の npm の `--userconfig` は葉の一時の file で、記録した env にそれらの名前が無い。誤った stdin・無い stdin: 起動しない（host の認証へ fallback しない） |
| K-11 | npm が失敗し、stderr に合成の Token と `_authToken=` の行 | 終了 code 1、`publish_failed`。stdout・stderr に合成の Token が無い。一時の dir が無い |
| K-12 | npm が時間切れ・起動できない | 終了 code 1（起動できない時は現行のまま）。一時の dir が無い |
| K-13 | npm が 2FA の要求に当たる失敗を返す（合成の出力） | 終了 code 1。入力を求めない。Token が出ない。code は U-4 の決定による |
| K-14 | `--dry-run` | K-01 と同じ検査を通り、argv に `--dry-run` がある |
| K-15 | ping の起動 | ping の argv・env・設定 file に合成の Token が無い |
| K-16 | K-01・K-11 の後、package の dir・cwd・偽の HOME・一時の置き場を合成の Token の値で探す | 見つからない（保存しない） |
| K-17 | `--tag`・`--access` | 現行と同じ argv（既存の契約を保つ） |

### 6.2 接続を通す試験（#89 の実装が在る時。合成の保管）

| 番号 | 条件 | 期待 | #89 の対応 |
|---|---|---|---|
| K-20 | 未登録で実行。host に `npm login` の状態（偽の HOME） | `not_registered`。葉も npm も起きない | 5.9 |
| K-21 | 対象 `a` を登録し、`--credential-target b` で実行 | `not_registered`。`a` の値は渡らない | T-34 |
| K-22 | 別の project・別のセッションの登録だけがある | `not_registered` | T-33、T-36 |
| K-23 | `--credential-target` 無し | `invalid_input`。葉は起きない | 5.10 |
| K-24 | 登録の後に実行 | 葉の stdin に 1 行の JSON。`credentials` の key が 3.4 の型と同じ | T-31 |
| K-25 | background の実行 | K-24 と同じ（U-6 に依存） | T-42 |
| K-26 | `--sandbox` で実行 | 葉の env に `SUPERBASH_CREDENTIAL_ROOT` が無い。葉は保存の根へ書けない。一時の設定 file は作れる（U-3） | T-40 |

- 既存の npm の試験（`publish.test.js:207-338`）は、`--registry` で偽の registry を指し、stdin を渡さない。U-1 の案 A では、これらの前提が変わる。直し方は試験の担当（#108）が決める。

## 7. 未確定・未確認

| 番号 | 内容 | 決める所 |
|---|---|---|
| U-1 | 固定の registry の他への publish の扱い。案 A（この文書の前提）: 葉は常に登録済みの資格情報を要り、他の registry への publish はできなくなる。案 B: 対象の引数が無い時は現行どおり host の設定を使う（#106 E2・#111 E2 の「host ログイン fallback なし」と衝突し得る）。案 C: 他の registry は別の葉・別の `credentialRef` として後の Issue で扱う | Sam |
| U-2 | 対象を指す引数を足す事と、その名前（`--credential-target`）。`targetArg` が必須の引数を指せるかは #89 P-12 の文で確かめる | Sam、#89 |
| U-3 | 葉から npm へ Token を渡す方法（3.6）の成立: sandbox の中の一時 file、npm の設定の優先の順、除く env の一覧（#101 N-12） | #111 の最初 |
| U-4 | 2FA を要る package への publish（3.9、#101 N-13）。受け入れて失敗として返すか、OTP の中継を別の Issue で足すか、登録の側を変えるか。失敗を分ける code を置くか | Sam |
| U-5 | bypass-2FA の GAT の終了の予定（O-7、#101 N-15）。この文書は bypass を使わないので、3 章の手順は変わらない。U-4 の判断の材料になる | Sam |
| U-6 | background の実行で stdin を渡す経路（#89 U-6）。経路が無い間の `npm publish` の background の実行の扱い | #89 の実装 |
| U-7 | `--dry-run` でも登録済みの資格情報を要る事（Server は引数の意味を見ないので、葉を分けない限り同じ扱いになる） | Sam |
| U-8 | 結果の JSON に `code` を足す事と、その名前（4.2） | Sam |
| U-9 | #101 の【提案】（`NpmCredentials` の型、`target` の形）の最終承認。変わった時は 3.3〜3.5 を合わせる | #101 |
| U-10 | 【解決】`credentialRef` の値は `npm`（#101 の宣言。3.2） | — |
| U-11 | 期限の確かめに余裕の時間を置くか。時計のずれの扱い | #111 |

## 8. Issue の終了条件との対応

| 終了条件 | この文書 | 状態 |
|---|---|---|
| E1 対象コマンドと公式利用条件を明記 | 2 章 | 記載した。公式の条件は #101 の照合の引用で、この作業では取り直していない |
| E2 既存 publish 再利用、host ログイン fallback なし。登録・新 CI 機構を含めない | 3 章、4 章 | 記載した。U-1・U-3・U-4 が未確定 |
| E3 Sam 仕様レビュー承認、固定 SHA を実装・独立テスト担当へ引渡す | 6 章 | 未承認。試験の期待は未実施 |
