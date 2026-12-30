# GitHub 既存コマンドの登録済み資格情報利用 詳細仕様書

- 状態: 第 3 版。第 1 版（`1b5369e7879e4164e01c9dfe02a7a27fce364314`）は Sam が実レビュー済みで、Board の指示 `bb-941nxf`（送り主 sam-http）が UQ-1〜UQ-11 を整理し、第 2 版（`5dc01fbd798776537470ab999f6b2da8483f8c23`）がその決定を反映した。第 3 版は、第 2 版への Sam の最終レビュー判断（Board の指示 `bb-r487d5`、送り主 sam-http。本文への反映の指示は `bb-fwjv36`）を本文へ反映した物である: E-4 は終了 code 4、F-5 の `error` は既存のエラー形式と固定の識別情報だけで、raw の応答と秘密を入れない。第 3 版で変えたのは、5.7、GU-18・GU-25、0 章・9 章・10 章の状態と判断の表、11 章である。`bb-941nxf` は、個別 API・入出力・非露出の承認済みの範囲は #52・#109 を並行して開始できる、とする。UQ-1 と UQ-6 だけが共通 I/F の確定待ちで残る（10 章）。葉の単体で実施できる仕様と、共通 I/F の確定待ちの物の区別は 10 章に書く。この第 3 版の本文への Sam のレビューは、提出の時点で受けていない。
- Issue: [#105](https://github.com/agent-hand/superbash/issues/105)（一覧 #80 の項目 12）
- 基点: `develop` の `585d29ab656b2cba0b5ce66f2c9ccf2c69560bd4`（この文書の「現行」は、branch `docs/105-github-use-spec` の worktree でこの commit のコードを読んだ結果）
- 共通 I/F: #89 の `credential-interface.md` 第 12 版（commit `41a857d8b74583b1d1c8021ad7c963fcd636695f`）と、同じ commit の `credential-sequence.md`。この文書は図と共通 I/F を変更しない。
- 登録仕様: #100 の `docs/specs/github-credential-registration.md`（branch `docs/100-github-credential-spec`、仕様書の固定 SHA は第 2 版の `4d8b6de08f2ea7e97be5543cfacde2858e579e10`、読んだ時点の branch の先頭は `72afc2a6cd190fbe5284690d2a897a68c79e4e19`。その後 PR #115 で `develop` の `0ab2d5d92ca344707c5a59c65c941515d960fe63` に入り、そこでの仕様書の内容は `4d8b6de` と差分が無い）。Sam が先行して承認したのは、登録の step の列と credential の型である。GQ-1〜GQ-19 には Sam の決定（Board の指示 `bb-4zosue`。#100 の 10.1）がある。`4d8b6de` 自体への Sam の本文レビューは、#100 の引継ぎに記録が無い。この文書が #100 から引く物は、すべて【#100 第 2 版】と書く。先行して承認された 2 点と 10.1 の【決定】のほかは、確定として扱わない。
- 範囲: 登録済みの GitHub の資格情報を、既存の `github repo create`・`github release create`（asset の添付を含む）が実行の時に使う側の仕様と、その試験の期待（Board の指示 `bb-xoykle`）。API 実行への置換は #52 の範囲だけを扱う。
- 範囲の外: 登録の流れ（#100・#46）、共通側の保存・取得・stdin の配置の実装（#89・#96）、実装と試験コード（#52・#109）。
- この文書は仕様書だけで、コード・テスト・配備の変更を含まない。
- 作成にあたり、実秘密の読み出し、実際の認可、GitHub への書き込み、gh の実行による作成は行っていない。GitHub の実際の挙動は 1 件も実証していない。GitHub の公式資料をこの文書の作成で読み直してはおらず、公式資料に基づく記述は #100 第 2 版の 2 章・4 章の引用である。

## 0. 記述の区分

| 印 | 意味 |
|---|---|
| 【現行】 | 基点 `585d29a` のコード・manifest・試験を読んだ結果。`file:行` を付ける |
| 【#89】 | #89 第 12 版の記述。節・記号を付ける。10 章の【確定】と本文の案が食い違う時は【確定】を優先する（#89 5.6） |
| 【#100 第 2 版】 | #100 第 2 版（`4d8b6de`）の記述。credential の型は Sam の先行承認、GQ の【決定】は同 10.1 による。そのほかの【提案】は承認の有無を読み取れず、変わり得る |
| 【提案】 | この文書の案。Sam の承認の前は確定で無い |
| 【決定】 | Board の指示 `bb-941nxf`（UQ-1〜UQ-11）と `bb-r487d5`（第 2 版への最終レビュー判断）による Sam の決定。どちらも送り主は sam-http。10 章に一覧にする |
| 【未確定】 | 決まっていない事。この版では、共通 I/F の確定待ちの UQ-1・UQ-6 だけである（10 章） |

## 1. 対象と対象外

### 1.1 対象

- 論理コマンド `github repo create`、`github release create`（asset の添付を含む）の 2 つ。
- 上の 2 つが、Server から stdin で受け取った資格情報を使って GitHub の REST API を呼ぶ時の、入力・出力・終了 code の契約、対象キー、必要権限、失敗、秘密の非露出。

### 1.2 対象外

- 登録（`github credential register`、認可、インストール、`completed` の作成）。#100・#46。
- `(scopeId, credentialRef, targetKey)` の確定、`get`、stdin への配置、sandbox。#89・#96。この文書は、葉が受け取る側の前提として引くだけである。
- `macbuild release`。【現行】host の gh を PATH から探して使う（`packages/commands/src/macbuild/lib/release.ts:62-63`）。Issue #52 の責務は「既存GitHub repo create/release create+assets公開コマンド」で、`macbuild` を挙げていない。この文書は `macbuild release` を変えない。`macbuild` は範囲外である（UQ-10 の【決定】）。
- 新しい論理コマンド、新しい引数、出力の欄の追加。

## 2. 根拠

| 記号 | 物 | 場所 |
|---|---|---|
| R-1 | Issue #105 の本文（責務・T1〜T3・E1〜E3・制約） | GitHub の Issue |
| R-2 | Issue #52 の本文（「gh CLIなしでAPI実行」「公開MCP型維持」「成功・部分失敗の既存契約維持、秘密非露出」） | GitHub の Issue |
| R-3 | 現行のコード・manifest・試験 | `packages/commands/`（基点 `585d29a`） |
| R-4 | #89 第 12 版の 5.6・5.7・5.9・5.10、8.3 の T-31〜T-42、9 章の U-6・U-10、10 章の P-2・P-12・P-27 | `docs/specs/credential-interface.md` |
| R-5 | 図 7 章「共通管理と実行時受渡し」 | `docs/specs/credential-sequence.md` |
| R-6 | #100 第 2 版の 3 章（現行）、4 章（公式資料に基づく API・権限・token）、6 章（credential の型と対象キー）、7 章（期限・refresh）、9 章（#105 への引継ぎ）、10 章（10.1 の決定、GQ-1〜GQ-19） | `docs/specs/github-credential-registration.md`（#100 の branch） |

## 3. 現行の契約（【現行】。棚卸しの結果）

### 3.1 論理コマンドと引数

| 論理コマンド | 位置引数 | option | 根拠 |
|---|---|---|---|
| `github repo create` | `repo`（必須。`owner/name`） | `--visibility`（`public`・`private`・`internal`。省略時 `private`）、`--description` | `src/github/command/repo/create.ts:6-10`、`src/lib/common.ts:42-46` |
| `github release create` | `repo`（必須。`owner/name`）、`tag`（必須） | `--title`（省略時は tag）、`--notes-file`、`--target`、`--draft`、`--prerelease`、`--assets`（`,` 区切りの file の path） | `src/github/command/release/create.ts:6-15`、`src/github/lib/github.ts:55` |

- 引数の検査は形だけである。`repo` は `REPO_RE`、`.`・`..`・末尾 `.git` の拒否（`src/lib/common.ts:8,26-30`）。`tag`・`target` は正規表現（`common.ts:9-10,32-40`）。`description` は NUL の拒否（`common.ts:48-51`）。`--notes-file` と `--assets` は、cwd からの絶対 path にして、file で無ければ誤りにする（`common.ts:54-86`）。asset の path に `#` があれば誤りにする（`common.ts:82`。理由は gh の label の区切り）。
- 検査の誤りは `UsageError`（終了 code 2。`src/lib/errors.ts:11-15`）。

### 3.2 起動する外部プロセス

- PATH から `gh` を探し、無ければ `EnvError('gh が PATH に無い')`（終了 code 4。`github.ts:14-16`、`errors.ts:17-21`）。
- `repo create`: `gh repo create <owner/name> --<visibility> [--description=<d>]`（`github.ts:37-38`）。
- `release create`: `gh release create <tag> <asset の絶対 path>... --repo=<owner/name> --title=<title> (--notes-file=<絶対 path> | --notes=) [--target=<t>] [--draft] [--prerelease]`（`github.ts:56-60`）。
- stdin は渡していない（`github.ts:17` は `input` を指定せず、`src/lib/proc.ts:37` は `input` が無い時 stdin を `ignore` にする）。

### 3.3 認証の出所

- 「認証は host の gh の認証をそのまま使う（token は読まない・渡さない）」（`github.ts:2`）。
- gh へ渡す環境は、受け取った環境に `GH_PROMPT_DISABLED`・`NO_COLOR`・`GH_NO_UPDATE_NOTIFIER` を足した物（`github.ts:10-12`）。token の環境変数を設定も削除もしない。
- manifest の `github` の key は `name`・`description`・`category`・`tool`・`version`・`subcommands` で、`register` も資格情報の宣言も無い（`.manifest/toolconfig.json`）。葉の key は `name`・`description`・`spec`、`spec` の key は `usage`・`in`・`out` である。

### 3.4 対象の決め方

- owner と repo は位置引数 `owner/name` から決まる（`github.ts:34,50`）。実行できる owner・repo を制限する処理は無い。

### 3.5 出力・終了 code

| 論理コマンド | 成功の stdout（JSON） | 失敗の stdout（JSON） | 根拠 |
|---|---|---|---|
| `repo create` | `{ok:true, repo, visibility, url}` | `{ok:false, repo, visibility, error}` | `github.ts:41-45` |
| `release create` | `{ok:true, repo, tag, draft, prerelease, assets, url}` | `{ok:false, repo, tag, draft, prerelease, assets, error}` | `github.ts:63-68` |

- `url` は gh の出力から取り出した最初の URL だけで、無ければ `null`。URL を自分で組み立てない（`github.ts:26-30`）。
- `assets` は絶対 path の配列（`github.ts:54,63`）。
- 開始の時に stderr へ対象を 1 行書く（`github.ts:39,61`）。失敗の時は stderr へ `github: <error>` を書く（`src/lib/runtime.ts:30`）。
- 失敗の `error` は「`<何>`が失敗: `<理由>`」と、gh の stderr（無ければ stdout）を伏せた物の先頭の数行（`github.ts:20-24`）。
- 終了 code（manifest の `out.exitCodes`）: `0` 作れた、`1` 作成が失敗（「認証・権限・重複など」）、`2` 使い方の誤り、`4` 「gh が PATH に無い」。

### 3.6 秘密の非露出

- stdout の JSON と stderr は redactor を通る（`runtime.ts:7-16`）。redactor は、決まった形（`gh[pousr]_`…、`github_pat_`…、`Authorization` の値、URL の userinfo など）と、名前が token らしい環境変数の値を伏せる（`src/lib/secrets.ts:12-28`）。実行の時に得た値は `addSecret` で足せる（`runtime.ts:8`、`secrets.ts:31-35`）。

### 3.7 現行の試験

| 試験 | 確かめている事 | 場所 |
|---|---|---|
| `github repo create: gh repo create の argv と出力…` | gh の argv、`url` は gh が返した物だけ | `tests/publish.test.js:395` |
| `github repo create: 失敗は終了 code 1 で、gh の message の秘密を伏せる。gh が無ければ 4` | 終了 code 1・4、token が出力に無い事 | `tests/publish.test.js:416-425` |
| `github release create: gh release create の argv…` | gh の argv | `tests/publish.test.js:430` |
| `github の終了 code 4 は gh が PATH に無い時だけ…` | manifest の `exitCodes['4']` が `gh が PATH に無い` である事 | `tests/exitcodes.test.js:60-63` |

- これらは偽の gh（`tests/helpers/publish.js:25-56`）を PATH に置いて行う。API 実行へ置き換えると、gh の argv を見る試験と、終了 code 4 の説明を固定する試験は、そのままでは成り立たない（8.4）。

## 4. 共通側から受け取る物（【#89】。この文書は写すだけで決めない）

- 管理キーは `(scopeId, credentialRef, targetKey)`。実行の時は、接続 context と実行引数から Server が確定する（5.6、図 7 章）。
- Server が `get` し、登録済みの時だけ、既存の Runner で通常のコマンドを起こして stdin で資格情報を渡す。未登録は `not_registered` で、葉を起こさない（5.9、5.10）。
- stdin の形は 1 行の JSON `{credentialRef, credentials}`（10 章 P-27 の【確定】）。8.3 の T-31 が「stdin に 1 行の JSON」を期待している。
- 起動の argv の形は変えない。秘密を argv・env に載せない。`SUPERBASH_CREDENTIAL_ROOT` を葉へ渡さない（5.9、T-40）。
- 未登録・scope の誤りの時、別の接続・別の対象・host の既存認証へ fallback しない（5.9）。
- 葉の宣言は `targetBinding: {credentialRef, targetArg?}`。`targetArg` を書かないのは、対象を持たない credential だけ（P-12 の確定。5.6）。正規化は、登録と実行で一致する規則を個別仕様で固定する（P-2 の確定。#100 第 2 版 6.2 の引用による）。
- 通常の実行の background は既存の動作を維持し、資格情報を stdin で渡す（9 章 U-6 の【確定】。T-42）。U-6 は、その経路が「現行は読んだ範囲に無い」とも書いている。
- 期限切れ・更新・取消しの扱いは図に無い。provider の期限・refresh は個別の定義（#99・#100・#101）で扱い、「期限の失効を成功として扱わない」（9 章 U-10 の【確定】）。

## 5. 利用側の仕様（【提案】）

### 5.1 方針

1. 2 つの葉は gh を起動しない。PATH に gh が無い host、gh にログインしていない host で動く（R-1 の E2、R-2）。
2. 資格情報の出所は stdin の 1 つだけである。`GH_TOKEN`・`GITHUB_TOKEN`・`GH_ENTERPRISE_TOKEN`・`GITHUB_ENTERPRISE_TOKEN`、gh の設定、git の credential helper を読まない。stdin に無い時にそれらへ切り替えない。
3. 論理コマンドの名前、引数、stdout の JSON の欄、終了 code の番号を変えない（R-2 の「公開MCP型維持」）。変わるのは、manifest の説明の文（終了 code 4 の説明を含む。5.7）と、葉の宣言の追加である。終了 code 4 の意味は変えない。
4. 葉は資格情報を保存しない。保存先を探さない。受け取った値を書き換えて Server へ返す経路は、この版では持たない（5.6）。
5. 引数の検査（3.1）は現行の処理をそのまま使う。検査は stdin を読む前に行い、誤りは現行どおり終了 code 2 にする。

### 5.2 manifest の宣言と対象キー

- 2 つの葉の両方に `targetBinding: {credentialRef: "github", targetArg: "repo"}` を書く（【#100 第 2 版】5.1 の `register.credentialRef` は `github`、6.2 の葉の宣言）。
- 対象キーは owner の単位である（【#100 第 2 版】6.2: `target` は installation の account の login、1 登録 ＝ 1 account。正規化は ASCII の小文字）。実行の時は、引数 `repo`（`owner/name`）の `/` より前を ASCII の小文字にした文字列を `targetKey` にする。
- **この変換を行う場所は【未確定】である（UQ-1。#100 の GQ-11）**。#89 の `targetBinding` は引数の名前を書く形で、値の一部を取り出す規則を書く欄が、読んだ範囲に無い。#100 の 10.1 の GQ-11 の【決定】は「登録は owner を target として確定し、変更しない」で、変換は「共通の `targetBinding` の現在の I/F では足りない」として #105 へ論点として引き渡された。UQ-1 の【決定】: owner の取出しは、3 つの provider の利用仕様の共通の接点を統一して検討するまで未確定とする。登録の owner の `target` と公開の引数は変えない。共通 I/F を勝手に増やさない。個別の API の部分は、合成の fixture（stdin に `credentials` を直接与える葉の単体）で先に進める。下の 2 つの案は検討の材料として残すだけで、この文書はどちらも採っていない。
  - 案 A: `targetBinding` に、値から対象を取り出す規則の欄を足す（例: 区切り `/` の前）。Server が変換する。
  - 案 B: Server は引数の値の全体から `targetKey` を作り、登録の側が repository の単位で `target` を返す。これは #100 第 2 版 6.2 の「repository の単位にしない」と、GQ-11 の【決定】に合わない。
- login の大文字・小文字と改名の扱いは、#100 の 10.1 の GQ-12 の【決定】による: ASCII の小文字に正規化する。account の id を照合する。改名の時は自動で移行せず、登録し直す。実行の引数からは account の id を得られないので、葉が行う照合は login だけである（5.3 の 6）。UQ-2 の【決定】: GitHub の公式の REST は owner・repo の大文字と小文字を区別しない（指示が根拠に挙げた資料は `https://docs.github.com/en/rest/releases/assets`。この文書の作成ではその頁を読み直していない）。よって、小文字への正規化で別の account が同じキーになる事は無い物として扱う。
- `description`・manifest の説明の文から「host の gh の認証を使う」を除く。文の確定は実装の PR で行う。

### 5.3 stdin の読取りと検査

葉は、引数の検査の後、API を呼ぶ前に、次を順に行う。どれかに通らない時は、API を 1 回も呼ばずに終了 code 4 で終わる（5.7 の E-1〜E-4）。期限の検査（5.6）はこの後に行う。

1. stdin を終端まで読む。空である、JSON として読めない、object で無い時は誤り。
2. `credentialRef` が `github` で無い時は誤り。
3. `credentials.kind` が `github-app-user-token` で無い時は誤り（【#100 第 2 版】6.1）。
4. `credentials.accessToken` が空で無い文字列で無い時は誤り。
5. `accessToken`、および `refreshToken`（あれば）を、他の何を出力するより前に `addSecret` で redactor へ登録する（3.6）。
6. `credentials.account.login` を ASCII の小文字にした値と、引数の owner を ASCII の小文字にした値が一致しない時は誤り（E-3）。Server がキーで引いているので通常は起きない。葉は、受け取った値を別の owner に使わない事を自分でも確かめる（#89 5.6「別の接続・別の対象への資格情報の流用は禁止」、図 7 章「個別側は対象の検証・利用を担当」）。
7. `credentials.account.type` が、5.5 で固定する 2 つの値のどちらでも無い時は誤り（E-2）。endpoint の選択に使うのは `repo create` だけだが、型の検査として 2 つの葉の両方で行う。
8. `credentials.features` が配列で無い、または実行する葉に対応する機能の文字列を含まない時は誤り（E-4）。対応は、`github repo create` が `repo.create`、`github release create` が `release.create` である（【#100 第 2 版】5 章の利用機能の候補の語）。

- 欄の名前と型は【#100 第 2 版】6.1 に依る。credential の型は Sam が先行して承認している（#100 の 9 章）。UQ-3 の【決定】: `account.type` は、GitHub の公式の応答の値を照合して型を固定する（5.5）。
- `repositorySelection`・`repositories` は登録の時点の写しである（【#100 第 2 版】6.1）。葉は、これらを理由に実行を拒否しない。対象の repository に書けるかは GitHub の応答で決まる（5.7 の F-3）。理由: 写しは現在の状態を保証せず、`repo create` の対象は登録の時点で存在しない。
- UQ-4 の【決定】: 登録の時に選んだ `features` の外のコマンドの利用は拒否する。provider の側の許可と、ローカルの機能の選択は別の物である。GitHub の側に権限があっても、`features` に無い機能の葉は API を呼ばない（上の 8）。`repositorySelection`・`repositories` の扱い（拒否の理由にしない）は変えない。

### 5.4 API の呼出しの共通

- 宛先の host は固定する（UQ-9 の【決定】）: API は `https://api.github.com`、asset の添付は `https://uploads.github.com`（【#100 第 2 版】4.1）。release の応答の `upload_url` は、scheme が `https` で host が `uploads.github.com` である事を厳格に確かめ、合わない時は、その宛先へ request を送らずに失敗にする（5.7 の F-5）。GitHub Enterprise Server は対象外。
- token は `Authorization` の header にだけ載せる。URL・query・argv・env・file に載せない。
- すべての request に `X-GitHub-Api-Version` を付ける。値は実装の時に公式資料を確かめ直して決める（【#100 第 2 版】4.4）。
- redirect を追う時、別の host へ `Authorization` を送らない。
- 試験で宛先を合成の server に差し替える手段は、内部の fixture の注入だけとする（UQ-9 の【決定】）。公開の引数を足さず（5.1 の 3）、利用者が実行の時に宛先を変えられない。注入の具体の形は #52・#109 が決める。

### 5.5 操作と API の対応

対応づけは【#100 第 2 版】4.1 の表による。同表は「作成者による対応づけで、gh が内部で呼ぶ API を観測した結果では無い」と書いている。権限の欄は同表の記載どおりで、実証は無い。

| 操作 | 条件 | REST API | 権限（#100 第 2 版 4.1） |
|---|---|---|---|
| `repo create` | `account.type` が organization | `POST /orgs/{org}/repos` | Administration／Repository creation（write） |
| `repo create` | `account.type` が個人 | `POST /user/repos` | Administration／Repository creation（write） |
| `release create` | — | `POST /repos/{owner}/{repo}/releases` | Contents／Workflows（write） |
| asset の添付 | `--assets` がある | release の応答の `upload_url` へ、asset ごとに 1 回 | #52 の初回に公式の endpoint の資料で照合する（UQ-5 の【決定】。#100 の GQ-2 は未実証） |

- 引数と request の欄の対応（欄の名前は実装の時に公式資料で確かめる）: `repo create` は name・公開範囲・description。`release create` は tag・title（省略時は tag）・本文（`--notes-file` の中身。省略時は空）・target・draft・prerelease。
- `--visibility internal` を個人の account に指定した時、葉の側で拒否せず、GitHub の応答に従う（現行も形の検査だけで、可否は gh と GitHub に任せている。3.1）。
- `account.type` の 2 つの値の文字列は、【#100 第 2 版】6.1 が「個人か organization か」と書くだけで定めていない。UQ-3 の【決定】により、#52 の初回に GitHub の公式の応答の値を照合して固定する。固定した 2 つの値のどちらでも無い時は、推測で endpoint を選ばずに失敗にする（5.3 の 7）。
- 2 つの見出しの下に載る endpoint の権限がどちらか一方で足りるか（GQ-1）、asset の添付の権限（GQ-2）は、#100 の 10.1 でも未実証のまま残り、「asset のアップロードと API の利用の詳細」として #105 へ引き渡された。この文書の作成でも公式資料の読み直し・実証をしていない。UQ-5 の【決定】: 必要権限は、#52 の初回に公式の endpoint の資料で照合する。照合できていない権限を、足りている物として成功扱いにしない。この文書は、必要権限を「#100 第 2 版 4.1 の表の記載」より強く言わない。
- asset がある時の手順（UQ-7 の【決定】）: release を draft で作る → asset を 1 つずつ添付する → 全件が成功したら公開の状態へ更新する。指示は、gh の公式の manual（`https://cli.github.com/manual/gh_release_create`）がこの順を明記している、とする。この文書の作成ではその頁を読んでいない。`--draft` を指定した時の最後の更新の有無を含む細部は、#52 の初回に既存の gh の実装（`https://github.com/cli/cli/blob/trunk/pkg/cmd/release/create/create.go`）を確かめて合わせる。
- asset の名前は file の basename とする。同じ basename が 2 つある時の扱いも、#52 の初回に既存の gh の実装を確かめて合わせる。

### 5.6 期限と更新

- 【#100 第 2 版】4.2・7 章: user access token の期限は既定で 8 時間。更新には refresh token と `client_secret` が要る。#100 の 10.1 の GQ-14・15 の【決定】は「refresh による取得は個別の責務とする。I/F を勝手に足さない」で、更新の永続化の I/F は未定のまま、運用の条件の整理が #105 へ引き渡された。#89 の U-10 の【確定】は、期限・refresh を個別の定義で扱うとし、「期限の失効を成功として扱わない」とする。
- 【提案】この版では、葉は refresh を行わない。理由: 葉は `client_secret` を受け取らず、更新した値を保存し直す経路が無い。
- `accessTokenExpiresAt` が読めて、現在の時刻がそれ以後である時、葉は API を呼ばずに失敗にする（5.7 の F-1）。欄が無い・`null` である・時刻として読めない時も、API を呼ばずに失敗にする（F-1。UQ-6・UQ-11 の【決定】）。
- 結果として、登録から 8 時間を過ぎた後の実行は、再登録するまで失敗する。refresh は 2 つの token を両方とも入れ替える（#100 第 2 版 7.3）ので、保存し直せないまま葉が refresh すると、保存済みの組が働かなくなる。よって葉は `refreshToken` を GitHub へ送らない。運用の条件は「`accessTokenExpiresAt` までに使う。過ぎたら登録をやり直す」である。UQ-6 の【決定】: 共通の更新の I/F が未確定なので、期限切れ・不正な期限は失敗にして再登録を求める。永続化の I/F を勝手に足さず、別の共通の検討で決める。この点は共通 I/F の確定待ちとして残る（10 章）。

### 5.7 失敗

Server の側（葉は起きない。結果の形は #89 5.10 による。この文書は足さない）:

| 記号 | 条件 | 結果 |
|---|---|---|
| S-1 | そのキーに登録が無い（未登録、別の owner、別の scope） | `not_registered` |
| S-2 | header が型に合わない／scopeId を決められない | `scope_invalid`／`scope_unbound` |
| S-3 | 実行引数が宣言に合わない | `invalid_input` |
| S-4 | 読取ができない | `store_failed` |

葉の側:

| 記号 | 条件 | 終了 code | stdout | API の呼出し |
|---|---|---|---|---|
| E-0 | 引数の形の誤り（3.1） | 2 | 現行どおり | 無し。stdin も読まない |
| E-1 | stdin が空・JSON で無い | 4 | `{ok:false, …, error}` | 無し |
| E-2 | `credentialRef`・`kind`・`accessToken`・`account.type` が 5.3 に合わない | 4 | 同上 | 無し |
| E-3 | `account.login` と引数の owner が一致しない | 4 | 同上 | 無し |
| E-4 | `features` に、実行する葉の機能が無い（5.3 の 8） | 4 | 同上 | 無し |
| F-1 | `accessTokenExpiresAt` を過ぎている、または無い・`null`・時刻として読めない | 1 | 同上 | 無し |
| F-2 | GitHub が認証の誤りを返した（失効・取消を含む） | 1 | 同上 | 有り |
| F-3 | GitHub が権限の不足・対象が無い・重複などを返した | 1 | 同上 | 有り |
| F-4 | 通信の失敗・時間切れ | 1 | 同上 | 有り |
| F-5 | asset があり、draft の release は作れたが、添付の 1 つ以上、または公開への更新が失敗した | 1 | 同上（`release create` の失敗の形） | 有り |

- 終了 code の番号は変えない。`1` は現行の manifest が「認証・権限・重複など」としており、F-1〜F-4 はその範囲である。
- 終了 code `4` は、現行の定義が「host の設定の誤り・道具や認証の不足」（`errors.ts:8`）で、manifest の説明は「gh が PATH に無い」である。UQ-8 の【決定】: `4` は従来の「環境・認証の不足」の意味を保つ。manifest の説明だけを「gh が無い」から「資格情報の不足」へ変え、それに対応する既存の正当な試験の期待（`tests/exitcodes.test.js:60-63`）だけを直す。E-1〜E-4 はこの `4` に当たる。E-4 を `4` にする事は、最終レビュー判断 `bb-r487d5` の【決定】である（受け取った資格情報が、その葉の実行に足りない）。
- `error` の文: 「`<何>`が失敗: `<理由>`」の形を保つ（3.5）。E-1〜E-4・F-1 の理由は固定の文にし、受け取った値を入れない。F-5 の理由は下の F-5 の項による。F-1・F-2 の文には、再登録が要る事を書く。F-2・F-3 は、HTTP の状態 code と、GitHub の応答の message を redactor に通した物の先頭の数行（現行の `firstLines` と同じ扱い）。request の header・body は入れない。
- F-5（部分失敗）: R-2 は「成功・部分失敗の既存契約維持」を求める。現行の葉は gh の終了 code が 0 で無ければ一律に失敗の形を返し（`github.ts:64-66`）、部分失敗を表す欄は無い。UQ-7 の【決定】: 部分失敗の時は、既存の gh の実装の後始末を再現し、今回の実行で作った draft だけを対象にする。既存の release・tag は消さない。失敗は既存の JSON の形と終了 code 1 で返し、欄を足さない。後始末の細部は、#52 の初回に既存の gh の実装（5.5）を確かめて合わせる。この文書の作成ではその実装を読んでいない。F-5 の `error` は、最終レビュー判断 `bb-r487d5` の【決定】による: 既存のエラー形式（「`<何>`が失敗: `<理由>`」。3.5）と、固定の識別情報だけにする。固定の識別情報は、失敗した段（asset の添付／公開への更新）と、今回の draft を後始末できたかどうかの 2 つで、どちらも葉が持つ固定の文から選ぶ。GitHub の応答の message・body・header（raw の応答）と秘密を入れない。asset の basename・path は入力の値で、秘密の断片が混ざり得るので、F-5 の `error` に raw の文字列・伏せていない文字列として入れない（第 2 版の「失敗した asset の basename を書く」という【提案】は取り下げた）。失敗した asset を示す欄・公開の I/F は足さない。既存の `assets` の欄（3.5）は変えず、現行どおり redactor を通る（3.6）。
- 認可の取消、installation の削除・停止を、実行の前に知る方法は持たない。F-2・F-3 の応答で知るだけである。UQ-11 の【決定】: 失効・停止による API の失敗を成功として扱わない。実際の資格情報を使う受入れでも、秘密の非露出（6 章）を条件にする。
- どの失敗でも、host の gh・環境変数の token へ切り替えない。利用者に token を入力させる経路を持たない（#89 5.10）。

### 5.8 成功

- stdout の JSON の欄は 3.5 のまま。`url` は、API の応答が返した web の URL の欄の値だけを入れ、無ければ `null`。URL を自分で組み立てない（現行の「gh が返した物だけ」に対応させる）。
- stderr の開始の 1 行（3.5）は保つ。

## 6. 秘密の非露出（【提案】。#89 5.9・5.10 と現行 3.6 に足す物）

| 記号 | 規則 |
|---|---|
| N-1 | `accessToken`・`refreshToken` を、stdout・stderr・`error`・log・一時 file・argv・子プロセスの env に出さない |
| N-2 | 葉は子プロセスを起動しない（gh・git・curl を含む）。起動しないので、token を子へ渡す経路が無い |
| N-3 | stdin から得た 2 つの値は、形（`ghu_`・`ghr_` など）に頼らず、値の一致で伏せられるように `addSecret` へ登録する（5.3 の 5）。登録は最初の出力より前に行う |
| N-4 | stdin の JSON の全体・`credentials` の object を、そのまま出力・`error` に入れない。秘密で無い欄（`installationId`・`account`・`repositories`）も、stdout の JSON に足さない（欄を変えない。5.1 の 3） |
| N-5 | GitHub の応答を `error` に入れる時は redactor を通す。応答の header は入れない |
| N-6 | token を `Authorization` 以外に載せない。redirect で別の host へ送らない（5.4） |
| N-7 | E-1・E-2 の `error` に、stdin の中身の断片（JSON の解析の誤りが示す周辺の文字を含む）を入れない |

- N-1〜N-7 は、合成の fixture の試験だけで無く、実際の資格情報を使う受入れでも条件にする（UQ-11 の【決定】）。その受入れは、この文書の作成では行っていない。

## 7. 責務の境界

| 事 | 担当 |
|---|---|
| 登録、`completed` の欄、`target` | #100・#46 |
| キーの確定、`get`、未登録の判定、stdin への配置、background の経路 | #89・#96 |
| stdin の検査、owner の再確認、API の呼出し、出力・終了 code、非露出 | この文書（実装は #52） |
| 試験コード | #109（実装者は承認済みの試験を変えない。R-2） |
| token の更新 | refresh による取得は個別の責務（#100 10.1 の GQ-14・15）。永続化の I/F は未定（U-10）。この版の葉は行わない（5.6） |

## 8. 試験の期待

### 8.1 条件

- 合成の fixture だけを使う。実在の token・account・repository、実際の GitHub への通信、実際の gh を使わない。token は合成の文字列で、既知の接頭辞の形の物と、形に当たらない物の 2 種類を用意する（N-3 を確かめるため）。
- 葉の単体の試験は、stdin に 4 章の形の JSON を与え、合成の API の server が受けた request を記録して行う。Server からの受渡し（S-1〜S-4）は #89 の T-31〜T-42 の構成の上で、GitHub の葉を使って確かめる。
- PATH に gh を置かない。`GH_TOKEN` などには、stdin の値と違う合成の値を入れておく。

### 8.2 現行の契約の維持

| ID | 操作 | 期待 | 節 |
|---|---|---|---|
| GU-01 | `repo create`（organization の fixture、option 無し） | 終了 code 0。stdout は `{ok:true, repo, visibility:"private", url}` の 4 欄だけ。request は organization 用の endpoint へ 1 回 | 3.5、5.5、5.8 |
| GU-02 | `repo create`（個人の fixture、`--visibility public --description <d>`） | request は個人用の endpoint へ 1 回で、公開範囲と description が引数どおり | 5.5 |
| GU-03 | `release create`（option すべて、asset 2 つ） | 終了 code 0。stdout の欄は 3.5 の 7 つだけで、`assets` は絶対 path。`--draft` を付けない時、release の作成が draft で 1 回、添付が asset ごとに 1 回、全件の成功の後に公開への更新が 1 回で、順もこのとおり（`--draft` を付けた時の最後の更新の有無は、#52 の初回の gh の実装の確認に合わせる）。title 省略時は tag、notes 省略時は空 | 3.5、5.5 |
| GU-04 | 応答に web の URL の欄が無い | `url` は `null` | 5.8 |
| GU-05 | 引数の形の誤り（`repo`・`tag`・`visibility`、無い asset・notes の file、`#` を含む asset の path） | 終了 code 2。request は 0 回。stdin の内容に依らない | 3.1、5.7 E-0 |

### 8.3 資格情報の出所と対象

| ID | 操作 | 期待 | 節 |
|---|---|---|---|
| GU-10 | PATH に gh が無く、gh の設定も無い環境で GU-01・GU-03 | 成功する | 5.1 |
| GU-11 | GU-01 の request を調べる | `Authorization` の値は stdin の `accessToken`。環境変数の合成の値はどの request にも無い。版の header がある | 5.1、5.4 |
| GU-12 | stdin が空／JSON で無い／`credentialRef` が違う／`kind` が違う／`accessToken` が無い／`account.type` が固定した値で無い | E-1・E-2（終了 code 4）。request は 0 回。環境変数の token があっても使わない | 5.3、5.7 |
| GU-13 | `account.login` と違う owner を引数に与える（葉の単体） | E-3（終了 code 4）。request は 0 回 | 5.3 |
| GU-14 | `account.login` と引数の owner が大文字・小文字だけ違う | 一致として扱い、成功する | 5.2、5.3 |
| GU-15 | Server 経由。登録の無い scope／登録と違う owner で実行 | `not_registered`。葉は起きない。request は 0 回 | 4 章、5.7 S-1 |
| GU-16 | Server 経由。登録した owner の別の repository 名で 2 つの葉を実行 | どちらも同じ登録の値を受け取る（キーは owner の単位） | 5.2 |
| GU-17 | `repositorySelection` が `selected` で、`repositories` に無い repository へ `release create` | 葉は拒否せず request を送る。結果は合成の server の応答に従う | 5.3 |
| GU-18 | `features` が `release.create` だけの fixture で `repo create`、`repo.create` だけの fixture で `release create`、`features` が無い fixture で両方 | E-4（終了 code 4。`bb-r487d5` の【決定】）。失敗の形で、欄は増えない。request は 0 回。合成の server が成功を返す設定でも変わらない | 5.3、5.7 E-4 |

### 8.4 失敗・期限・権限

| ID | 操作 | 期待 | 節 |
|---|---|---|---|
| GU-20 | `accessTokenExpiresAt` が過去 | 終了 code 1。request は 0 回。`error` に再登録が要る事がある。refresh の request（`login/oauth/access_token` 宛）は 0 回 | 5.6、5.7 F-1 |
| GU-21 | `accessTokenExpiresAt` が無い／`null`／時刻として読めない文字列 | 終了 code 1。request は 0 回。`error` に再登録が要る事がある | 5.6、5.7 F-1 |
| GU-22 | 合成の server が認証の誤りを返す | 終了 code 1。失敗の形。`error` に再登録が要る事がある | 5.7 F-2 |
| GU-23 | 合成の server が権限の不足／対象が無い／重複を返す | 終了 code 1。失敗の形。`error` に状態 code がある | 5.7 F-3 |
| GU-24 | 接続できない宛先／応答が来ない | 終了 code 1。失敗の形 | 5.7 F-4 |
| GU-25 | draft の作成は成功、2 つ目の asset の添付が失敗 | 終了 code 1。`release create` の失敗の形で、欄は増えない。公開への更新は 0 回。`error` は既存の形（「`<何>`が失敗: `<理由>`」）で、理由は固定の文（添付の失敗である事と、今回の draft を後始末できたかどうか）だけである。合成の server の応答の message・body と、asset の basename・path の文字列（合成の token の文字列を含めた名前の asset でも）が `error` に無い。後始末の request は今回作った draft だけを対象にし、合成の server に予め置いた別の release・tag を消す request は 0 回 | 5.7 F-5 |
| GU-27 | release の応答の `upload_url` の host が、許された host（本番は `uploads.github.com`）で無い | 終了 code 1。その host への request は 0 回 | 5.4 |
| GU-28 | 合成の server が、失効・停止に当たる失敗を返す（認証の誤り、installation の停止） | 終了 code 1。`ok:true` を返さない | 5.7 F-2・F-3 |
| GU-26 | どの失敗でも | gh・git を起動しない。環境変数の token での再試行をしない | 5.7 |

- `tests/exitcodes.test.js:60-63` は、manifest の説明の変更に対応する期待だけを直す（UQ-8 の【決定】）。gh の argv を見る `tests/publish.test.js:395-430` の置換は #109 が行う。GU-25 の後始末の request の具体の形は、#52 の初回の gh の実装の確認の後に #109 が固定する。
- Server 経由の GU-15・GU-16 は、owner の取出し（UQ-1）が共通 I/F の確定待ちなので、その確定の後に行う。それまでは、葉の単体（stdin に直接与える合成の fixture）で先に進める。

### 8.5 非露出

| ID | 操作 | 期待 | 節 |
|---|---|---|---|
| GU-30 | GU-01〜GU-25 のすべて | stdout・stderr に `accessToken`・`refreshToken` の値が無い（形に当たらない合成の値でも） | N-1、N-3 |
| GU-31 | 合成の server が、応答の message に受け取った token をそのまま入れて失敗を返す | `error`・stderr で伏せられている | N-5 |
| GU-32 | GU-12 の JSON で無い stdin に合成の token の文字列を含める | `error`・stderr にその文字列も断片も無い | N-7 |
| GU-33 | 実行中の葉の argv・env、作業 dir・一時 dir の file | token の値が無い。葉は子プロセスを起こしていない | N-1、N-2 |
| GU-34 | 合成の server が別の host へ redirect を返す | 別の host への request に `Authorization` が無い | N-6 |
| GU-35 | 成功の stdout | `installationId`・`account`・`repositories` など、`credentials` の欄が無い | N-4 |

### 8.6 この試験の期待で確かめられない事

- GitHub の実際の権限の判定、実際の token の期限・失効、実際の API の応答の形。合成の fixture は #100 第 2 版 4 章の記述をなぞるだけである。
- background の実行での受渡し。#89 の T-42 が合成の葉で確かめる物で、この文書は GitHub の葉での期待を足していない。

## 9. 終了条件との対応

| Issue #105 | この文書 |
|---|---|
| E1 対象コマンドと現在の契約を明記 | 1 章、3 章 |
| E2 host gh ログイン依存なし | 5.1、5.7、GU-10〜GU-12、GU-26 |
| E2 登録処理と分離 | 1.2、7 章。登録の欄は #100 第 2 版の引用に留めた |
| E2 API 置換は既存 #52 の範囲のみ | 1.1、1.2、5.1 の 3 |
| E3 Sam 仕様レビュー承認、固定 SHA の引渡し | 第 1 版 `1b5369e` は Sam が実レビュー済み（`bb-941nxf`）。個別 API・入出力・非露出の承認済みの範囲は #52・#109 を開始できる。第 2 版 `5dc01fb` への最終レビュー判断は `bb-r487d5`（E-4 の終了 code 4、F-5 の `error`）で、第 3 版はそれを本文へ反映した。UQ-1・UQ-6 は共通 I/F の確定待ち。この版の固定 SHA は PR #117 と引継ぎ文書に書く |

## 10. UQ の決定と、残る未確定

UQ-1〜UQ-11 は Board の指示 `bb-941nxf`（送り主 sam-http）による。第 2 版への最終レビュー判断（`bb-r487d5`、送り主 sam-http）は 10.1 に書く。共通 I/F の確定待ちは UQ-1 と UQ-6 だけで、ほかの実装（#52・#109）を止めない。UQ-1・UQ-6 の行には、葉の単体で実施できる物と、確定待ちの物を分けて書く。

| 記号 | 内容 | 状態 | 決定の要点 | 場所 |
|---|---|---|---|---|
| UQ-1 | 引数 `owner/name` の owner から `targetKey` を作る変換を行う場所と、`targetBinding` の書き方 | 【未確定】共通 I/F の確定待ち | 3 つの provider の利用仕様の共通の接点を統一して検討するまで決めない。登録の owner の `target` と公開の引数は変えない。共通 I/F を勝手に増やさない。個別の API は合成の fixture で先に進める。葉の単体で実施できる物: stdin の検査と owner の照合（5.3 の 6、E-3、GU-13・GU-14）。確定待ちの物: 変換を行う場所、`targetBinding` の書き方、Server 経由の GU-15・GU-16 | 5.2、5.3、8.3、8.4 |
| UQ-2 | login の大文字と小文字 | 【決定】 | GitHub の公式の REST は owner・repo の大文字と小文字を区別しない | 5.2、5.3 |
| UQ-3 | `account.type` の値 | 【決定】 | GitHub の公式の応答の値を照合して型を固定する（照合は #52 の初回） | 5.3、5.5 |
| UQ-4 | `features` を実行の可否に使うか | 【決定】 | 登録の時に選んだ `features` の外のコマンドの利用は拒否する。provider の許可とローカルの機能の選択は別である。語は #100 の `repo.create`・`release.create`。葉の失敗は E-4 で、終了 code は 4（`bb-r487d5` の【決定】。10.1） | 5.3、5.7 E-4、GU-18 |
| UQ-5 | 各操作に要る権限、asset の添付の権限 | 【決定】 | #52 の初回に公式の endpoint の資料で照合する。未確定の権限を成功扱いにしない | 5.5 |
| UQ-6 | 更新した token を保存し直す I/F | 【未確定】共通 I/F の確定待ち | 期限切れ・不正な期限は失敗にして再登録を求める。永続化の I/F を勝手に足さず、別の共通の検討で決める。決まるまで、登録から 8 時間を過ぎた実行は再登録まで失敗する。葉の単体で実施できる物: 期限の検査と失敗（F-1、GU-20・GU-21）、refresh をしない事。確定待ちの物: 更新した値を保存し直す I/F | 5.6、5.7 F-1 |
| UQ-7 | 部分失敗の時の release の後始末、同じ basename の asset | 【決定】 | asset がある時は draft で作成 → upload → 全件の成功で公開。#52 の初回に既存の gh の実装を確かめ、今回作った draft だけを対象に既存の後始末を再現する。既存の release・tag は消さない。失敗は既存の JSON と終了 code 1。`error` は既存のエラー形式と固定の識別情報だけで、raw の応答・秘密・asset の basename の raw の文字列を入れない（`bb-r487d5` の【決定】。10.1） | 5.5、5.7 F-5、GU-25 |
| UQ-8 | 終了 code 4 | 【決定】 | 従来の「環境・認証の不足」の意味を保つ。manifest の説明だけを「gh が無い」から「資格情報の不足」へ変え、対応する既存の正当な試験の期待だけを直す | 5.7 |
| UQ-9 | 試験で API の宛先を差し替える方法 | 【決定】 | 内部の fixture の注入だけ。本番の host は `api.github.com` に固定し、asset は `uploads.github.com` を厳格に確かめる | 5.4 |
| UQ-10 | `macbuild release` | 【決定】 | 範囲外 | 1.2 |
| UQ-11 | 認可の取消、installation の削除・停止 | 【決定】 | 失効・停止による API の失敗を成功として扱わない。実際の資格情報での受入れでも非露出を条件にする。期限が `null`・不正な時は API を呼ばずに失敗にする | 5.6、5.7、6 章 |

### 10.1 第 2 版への最終レビュー判断

Board の指示 `bb-r487d5`（送り主 sam-http）による。第 2 版（`5dc01fb`）で【提案】のまま残っていた 2 点への判断である。

| 対象 | 状態 | 判断の要点 | 場所 |
|---|---|---|---|
| E-4 の終了 code | 【決定】 | 終了 code 4 を採用する | 5.7 E-4、GU-18 |
| F-5 の `error` に書く内容 | 【決定】 | 既存のエラー形式と固定の識別情報だけ。raw の応答と秘密を入れない。asset の basename は入力の値だが秘密の断片が混ざり得るので、raw の文字列・伏せていない文字列として出さない。エラーの欄・公開の I/F を足さない | 5.7 F-5、GU-25 |
| UQ-1・UQ-6 | 【未確定】 | 未確定の扱いを維持する（共通 I/F の確定待ち） | 5.2、5.6 |

## 11. 確認の範囲

- 読んだ物: 2 章の R-1〜R-6。コードは `packages/commands/src/github/`、`src/lib/` の `common.ts`・`runtime.ts`・`errors.ts`・`secrets.ts`・`proc.ts`、manifest の `github` の部分、`tests/` の該当箇所、`src/macbuild/lib/release.ts` の gh を使う箇所。
- 行っていない事: build、試験の実行、gh による作成、GitHub への書き込み、実際の認可、実秘密の読み出し、GitHub の公式資料の読み直し。
- #100 は、第 2 版（`4d8b6de`）の 4.1・5.1・6 章・7.3・9 章・10 章を読んだ。全文の通読はしていない。
- 第 2 版で反映した `bb-941nxf` の決定のうち、公式資料・gh の manual・gh の実装を根拠に挙げる物（UQ-2・UQ-7）は、指示の記載をそのまま引いた。この文書の作成では、その 3 つの URL の内容を読んでいない。`account.type` の値、必要権限、gh の後始末の細部は、#52 の初回の照合に送った。
- 第 3 版で反映した `bb-r487d5` の判断は、反映を指示した Board の指示 `bb-fwjv36`（送り主 sam-http）の記載と、引継ぎ文書の `bb-r487d5` の受領の記録から引いた。F-5 の「固定の識別情報」を、失敗した段と後始末の結果の 2 つとしたのは、この 2 つの指示の範囲でのこの文書の整理である。
- この文書の 5 章〜8 章は、どれも実装・実証されていない。
