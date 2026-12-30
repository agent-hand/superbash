# npm 既存 publish コマンドの登録済み資格情報の利用（#106）

- 対象: Issue [#106](https://github.com/agent-hand/superbash/issues/106)。実装は #111、独立試験は #108（#111 の本文の記載）
- 基点: develop `585d29a`、branch `docs/106-npm-use-spec`
- 状態: 第 3 版。Sam のレビューの判断（Board の指示 `bb-ih28tb` と `bb-hqwhzq` の中継。`bb-hqwhzq` の対象は PR #120 の head `1ea2e36` の本文）を【決定】として反映した。反映した後の本文は Sam のレビューを受けていない。個別の仕様として決めた所と、共通の検討・実 Host の受入へ分けた所は、7 章と 9 章で分ける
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

印の無い文は説明である。

## 1. 参照した物

- #89: `docs/specs/credential-interface.md`（基点 `585d29a` の物）。5.9（実行時の受渡し）、5.10（失敗時の結果）、6 章（責務の境界）、P-2・P-11・P-12・P-13・P-23・P-27、U-6・U-10、T-31〜T-42・T-57
- #101: `docs/specs/npm-credential-registration.md`（`origin/develop` `7e0cb4f` の物。PR #114 の head `60a0a08` の同じ file と差分が無い。この branch の基点 `585d29a` には無い）。5.3、6 章、7 章、9 章（N-11〜N-13・N-15）、2.2（O-1〜O-7）
- #101 の承認の状態: 9 章の【決定】は Board の指示 `bb-4v8ejq` による（#101 の記載）。#101 の冒頭は、Sam が `7ff2877` の本文をレビューし、登録の流れと typed credential の、合成での実装の範囲を承認した事と、決定を反映した後の本文は Sam のレビューを受けていない事を書く。この文書は #101 の【提案】を未確定として扱い、変わった時はそれに従う（U-9）
- Issue #106・#111 の本文（2026-12-31 に `gh issue view` で読んだ）
- Issue #105・#107・#96・#108 の本文（2026-12-31 に `gh issue view` で読んだ。各の先頭の 1600 字まで。#105・#107 の仕様書は読んでいない）
- npm docs の `requiring-2fa-for-package-publishing-and-settings-modification`（表示の最終編集 2026-08-03）と `about-access-tokens`（同 2026-09-10）。2026-12-31 に取得した（3.9 の照合）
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
- 【決定】登録済みの資格情報の利用は npmjs（`https://registry.npmjs.org/`）に限る。その資格情報を他の registry へ送らない。host の認証へ fallback しない（U-1）。
- 【提案】既存の `publishPackage` の処理（対象の解決、manifest の読取り、registry の食い違いの確かめ、ping、npm の起動、結果の形、redaction）は変えずに使う。足すのは、(1) stdin の読取りと検査、(2) npm へ Token を渡す一時の設定、(3) host の認証を npm に読ませない隔離、だけとする。葉を登録済みの資格情報へ結び付ける宣言と、Server の対象の解決は、共通の #96 で未確定で、この文書は新しい公開の引数も `targetArg` も足さない（U-2）。
- 【提案】葉は資格情報を保存しない。受け取った値は、その 1 回の実行の中だけで使う（#111 E1「個別保管なし」）。

### 3.2 manifest の宣言

- 【決定】（U-2）この文書は、新しい公開の引数も、manifest の `targetArg` も足さない。
- 【#101】`credentialRef` の値は、#101 の登録の宣言と同じ `npm` である（#101 の宣言の例。`origin/develop` `7e0cb4f` の 103 行。U-10）。
- 【共通】`npm publish` の葉を登録済みの資格情報へ結び付ける宣言の形（#89 第 12 版 P-12 の `targetBinding`）と対象の解決は、共通の #96 で未確定である。この文書は宣言の形を新しく定めない。葉へ宣言を付けると、未登録の実行は葉を起こさずに止まる（4.1）ので、既存の他の registry の経路への影響（3.7）と共に、共通の検討で決まるまで、宣言を付ける変更は固定しない。

### 3.3 対象の解決

【#101 7.3】Server は実行引数だけからは package の名前を得られない。

【決定】（U-2）`--credential-target` などの新しい公開の引数と `targetArg` は足さない。葉は、`package.json`・tarball から対象を読む既存の解析を持つ（2.1）。

【共通】（#96。この文書は決めない）

- Server が `targetKey` を作る（#89 P-2・P-12）ための対象の解決。葉の既存の解析は葉の中で動くので、Server は葉を起こす前にその結果を使えない（#101 7.3 (1)）。
- package 用の登録と scope 用の登録のどちらを使うかの決め方。

解決の手段がどれでも変わらない条件:

- 【#101 7.1・5.3】対象の文字列は、登録の時に選んだ物と同じ、package の名前（`name`・`@scope/name`）か `@scope` で、#101 5.3 の登録の検査と同じ形だけを受ける。正規化はしない。【決定】（U-9）#101 の固定の target を根拠とし、#101 が決めていない所を、この文書の新しい定義で埋めない。
- 【#89 6 章】葉は `targetKey` を作らず、保存先も知らない。
- 【#89 5.9】葉も Server も、一方の登録が無い時に他方を探さない（別の対象へ fallback しない）。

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
4. 【共通】`targetName` が、Server が対象キーの確定に使った対象の文字列と同じ（葉がその文字列を受け取る手段は、#96 の対象の解決による。決まるまで、この確かめは固定しない。U-2）。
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
- 登録済みの資格情報を使う実行で、呼ぶ側の `--registry` が固定の registry と違う（既存の `sameRegistry` の比べ方。`npm.ts:49-52`）時、または `publishConfig.registry` が違う時は、その資格情報を使わない（上の【決定】）。その実行をどの経路で扱うかは、下の【共通】による。
- `--registry` と `publishConfig.registry` の食い違いは、既存の確かめ（2.1）のまま断る。
- 登録済みの資格情報を使う実行では、葉が `--registry` を渡すので、`pingSkipped` は false になる（`npm.ts:137`）。
- 既存の経路への影響: 現行の葉は、`--registry` か `publishConfig.registry` で他の registry を指し、host の `npm login` に依って publish できる（2.1、2.2）。葉に `targetBinding` を付けると、Server は実行引数の意味を見ずに、未登録の実行を葉を起こす前に `not_registered` で止める（4.1）。そのままでは、他の registry への既存の publish も止まり、承認されていない廃止と同じ結果になる。
- 【共通】（routing。この文書は決めない）登録済みの資格情報を使う実行と、既存の他の registry の経路の振り分け。初版の案 B（対象の指定が無い時は host の設定を使う）は、npmjs への publish で host の認証を使う道を残すので、上の【決定】の「fallback しない」と衝突し得る。案 C（他の registry を別の葉・別の `credentialRef` にする）も、この文書では決めない。共通の検討で決まるまで、#111 は既存の経路を消す・止める変更を入れない。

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
| scopeId を決められない | `scope_unbound` |
| 実行引数が宣言に合わない（対象の解決は #96。U-2） | `invalid_input` |
| そのキーに登録が無い（別の対象・別の project・別の接続の登録しか無い時を含む） | `not_registered` |
| 読取ができない | `store_failed` |

host に `npm login` の状態があっても、結果は変わらない。

### 4.2 葉の失敗

【決定】（U-8）既存の結果の JSON の形（2.1）と終了 code（0・1・2・4。2.2）を保つ。新しい key `code` も、新しい error の識別子も、公開の結果へ足さない。既存の `error` の非露出（2.3 の redaction）を保ち、`error` の文に stdin の内容・Token を入れない。

第 2 版の識別子の案（`credential_invalid`・`credential_expired`・`target_mismatch`・`publish_failed`）は取り下げた。下の表は、条件を既存の終了 code と既存の形へ当てるだけである。npm を起動する前に断る条件を既存のどの形（`FailError`）で返すかは【提案】である。

| 条件 | 終了 code | 結果の形 | npm の起動 |
|---|---|---|---|
| stdin が上限を超える・端末からの入力 | `EXIT.USAGE` | 現行の使い方の誤りの形 | しない |
| 登録済みの資格情報を使う実行で、`--registry` が固定の registry と違う | 【共通】routing（3.7）による | 同左 | Token を載せた設定では、しない |
| stdin が無い・JSON で無い・型に合わない・`credentialRef` が違う（3.5 の 2・3） | 1 | 既存の失敗の形（`FailError`） | しない |
| `expiresAt` が過ぎている | 1 | 既存の失敗の形（`FailError`） | しない |
| package の名前との不一致、名前を読めない（3.5 の 6）。`targetName` と対象の文字列の不一致（3.5 の 4。#96 による） | 1 | 既存の失敗の形（`FailError`） | しない |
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
| K-05 | 【共通】対象の文字列（#96 の対象の解決による）と `targetName` が違う | 終了 code 1。起動しない。#96 が決まるまで固定しない |
| K-06 | `expiresAt` が過去・実行の時刻と同じ | 終了 code 1（既存の失敗の形）。起動しない。猶予の時間は無い（U-11） |
| K-07 | stdin が空・JSON で無い・2 行・`credentialRef` が違う・`kind` が違う・`registry` が違う・`token` が空・`permission` が違う・`expiresAt` が読めない／無い | 終了 code 1（既存の失敗の形）。起動しない。出力に stdin の内容が無い |
| K-08 | stdin が 64 KiB を超える | 終了 code は `EXIT.USAGE`。起動しない |
| K-08b | 登録済みの資格情報を使う実行で、`--registry` が他の registry | 合成の Token を載せた npm が起動しない。記録した argv・env・設定 file に合成の Token が無い。終了 code と結果は【共通】routing（3.7）による |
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
| K-21 | 対象 `a` を登録し、対象 `b` で実行（対象の解決は #96） | `not_registered`。`a` の値は渡らない | T-34 |
| K-22 | 別の project・別のセッションの登録だけがある | `not_registered` | T-33、T-36 |
| K-23 | 対象を解決できない（#96 の対象の解決による。手段によっては成り立たない条件） | `invalid_input`。葉は起きない | 5.10 |
| K-24 | 登録の後に実行 | 葉の stdin に 1 行の JSON。`credentials` の key が 3.4 の型と同じ | T-31 |
| K-25 | background の実行 | K-24 と同じ（U-6 に依存） | T-42 |
| K-26 | `--sandbox` で実行 | 葉の env に `SUPERBASH_CREDENTIAL_ROOT` が無い。葉は保存の根へ書けない。一時の設定 file は作れる（U-3） | T-40 |

- 既存の npm の試験（`publish.test.js:207-338`）は、`--registry` で偽の registry を指し、stdin を渡さない。既存の他の registry の機能は廃止しない（U-1）ので、これらの試験を消す・期待を変える事は行わない。
- 【決定】#111・#108 は、決定に依存しない所（既存の npm の処理、stdin の型と非露出、fixture）を先に進めてよい。
- 【共通】の routing（3.7）と対象の解決（#96）に依る所（宣言の付与、K-05・K-08b、6.2 の全部）は、共通の検討が決まってから固定する。U-3 に依る所（K-01・K-10 の `--userconfig` の部分、K-26 の一時の設定 file）は、#111 の合成の実証で固定する。実の registry の動作（3.9 の【受入】）は、6 章の試験の範囲の外である。

## 7. 判断の表（Sam のレビューの判断。Board の指示 `bb-hqwhzq`）

| 番号 | 【決定】 | この文書で反映した所 | 分けた先 |
|---|---|---|---|
| U-1 | 登録済みの資格情報の利用は npmjs に限る。他の registry へ送らない。host の認証へ fallback しない。既存の他の registry の機能は廃止しない | 3.1、3.7 | 【共通】routing（既存の経路との振り分け） |
| U-2 | 新しい公開の引数・`targetArg` を足さない | 3.2、3.3 | 【共通】#96 の対象の解決（未確定） |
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
| E2 既存 publish 再利用、host ログイン fallback なし。登録・新 CI 機構を含めない | 3 章、4 章 | 個別の仕様として記載した。routing と対象の解決は【共通】、実の registry の動作は【受入】へ分けた（9 章） |
| E3 Sam 仕様レビュー承認、固定 SHA を実装・独立テスト担当へ引渡す | 6 章 | Sam のレビューの判断（`bb-ih28tb`・`bb-hqwhzq`）を反映した。反映した後の本文の承認は受けていない。試験の期待は未実施 |

## 9. 個別の仕様の完了と、共通・実 Host の受入の分離

### 9.1 個別の仕様（この文書）の範囲

- 2 章の棚卸し、3.1・3.4〜3.10 の接合（3.5 の 4 を除く）、4.2 の失敗の結果、5 章の非露出、6.1 の試験の期待（K-05・K-08b を除く）。
- 実装は #111、独立試験は #108 が行う。3.6 の合成の実証（U-3）は #111 が行う。どれも未実施である。
- 下の 9.2・9.3 は、この文書の完了の条件にしない。

### 9.2 共通の検討へ分けた事（未確定）

| 事 | 先 |
|---|---|
| 対象の解決（Server が対象キーを確定する手段、package 用と scope 用の登録の選び方、葉への宣言の形）。3.2、3.3、3.5 の 4、K-05 | #96 |
| routing（登録済みの資格情報を使う実行と、既存の他の registry の経路の振り分け）。3.7、K-08b | 共通の検討 |
| background の実行で stdin を渡す経路。K-25 | #96 |
| 接続を通す試験（6.2） | #96 の実装が在る時 |

### 9.3 実の registry・実 Host の受入へ分けた事（未実施）

- 3.9 の【受入】(a)〜(c)。
- 実の registry への publish が成功する事（登録の成功とは別である。#101 N-13）。
- 合成の試験の成功と、失敗を返せる事を、実の publish の成功として扱わない（U-4）。
