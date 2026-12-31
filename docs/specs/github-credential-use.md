# GitHub 既存コマンドの登録済み資格情報利用 詳細仕様書

- 状態: 第 3 版。第 1 版（`1b5369e7879e4164e01c9dfe02a7a27fce364314`）は Sam が実レビュー済みで、Board の指示 `bb-941nxf`（送り主 sam-http）が UQ-1〜UQ-11 を整理し、第 2 版（`5dc01fbd798776537470ab999f6b2da8483f8c23`）がその決定を反映した。第 3 版は、第 2 版への Sam の最終レビュー判断（Board の指示 `bb-r487d5`、送り主 sam-http。本文への反映の指示は `bb-fwjv36`）を本文へ反映した物である: E-4 は終了 code 4、F-5 の `error` は既存のエラー形式と固定の識別情報だけで、raw の応答と秘密を入れない。第 3 版で変えたのは、5.7、GU-18・GU-25、0 章・9 章・10 章の状態と判断の表、11 章である。`bb-941nxf` は、個別 API・入出力・非露出の承認済みの範囲は #52・#109 を並行して開始できる、とする。UQ-1 と UQ-6 だけが共通 I/F の確定待ちで残る（10 章）。葉の単体で実施できる仕様と、共通 I/F の確定待ちの物の区別は 10 章に書く。この第 3 版の本文への Sam のレビューは、提出の時点で受けていない。
- 第 4 版（Board の指示 `bb-ietvkj`、送り主 sam-http）: ADR 0001（`docs/adr/0001-credential-connection-source-key.md`）と `docs/specs/credential-key.md`（どちらも `origin/develop` の `0b8ae795` で読んだ）を正本として補正した。撤回した物は 4 つである。保存キーの対象の軸（`targetKey`）、Server が引数の owner から保存キーを作る事（旧 UQ-1）、葉の宣言の `targetArg`、セッション単位の scope。補正の一覧は 0.1 に、第 3 版・実装（PR #134）・独立試験（#109）の対応は 12 章に書く。上の「状態」の行は第 3 版の時点の記述で、そこに書いた UQ-1 の確定待ちは第 4 版で撤回した。変えたのは、0 章、1.2、2 章、4 章、5.2、5.3 の 6、5.7 の Server の側の表、7 章、8.3・8.4、9 章、10 章、11 章で、12 章を足した。5.4〜5.6、5.8、6 章、8.2、8.5 は変えていない。この第 4 版の本文（`80a9f38214485b897c0c6f7800b851c60e8a436b`）は Sam がレビューし、仕様として承認した（Board の指示 `bb-qqhmbl`、送り主 sam-http）。同指示の記載: PR #134 の `github.ts` 73〜88 行の、`credentialRef`・owner・`account.type`・`features` の葉の側の検証と一致する。GU-15・GU-36〜GU-39 の管理の軸と既存の拒否の区分は妥当である。承認の後に変えたのは、この行、GU-39 の結果の欄、8.4 の末尾の注記、9 章の T4/E4 の行、12.3 の GU-36〜GU-39 の行の、状態と試験の区別の記述だけで、仕様は変えていない。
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
| 【未確定】 | 決まっていない事。第 4 版では、更新した token を保存し直す I/F（UQ-6）と、ADR 0001 D4・credential-key.md 1.3 の未決定（10.2）である。UQ-1 は第 4 版で撤回した |
| 【正本】 | ADR 0001（D1〜D4）と credential-key.md（`origin/develop` の `0b8ae795`）。【#89】・【#100 第 2 版】・この文書の他の記述と食い違う時は、正本を優先する（第 4 版） |
| 【撤回】 | 第 3 版までに書き、第 4 版で取り下げた記述 |

### 0.1 第 4 版の補正（ADR 0001 と credential-key.md）

Board の指示 `bb-ietvkj` による。正本は ADR 0001（D1〜D4）と credential-key.md（1.1〜1.4、4.6、4.7）である。この表と他の節が食い違う時は、正本とこの表を優先する。

| 項目 | 第 3 版まで | 第 4 版 | 正本 | 節 |
|---|---|---|---|---|
| 管理キー | `(scopeId, credentialRef, targetKey)` の 3 軸。`targetKey` は owner の単位 | 接続元キー（HTTP ヘッダー `X-Superbash-Project` の値）と、トップレベルの command 名 `github` の 2 つ。同じ接続元キーと `github` に対する資格情報は一件である | ADR 0001 D1〜D3、credential-key.md 1.1・1.4・4.6 | 4 章、5.2 |
| 葉の宣言 | `targetBinding: {credentialRef: "github", targetArg: "repo"}` | 既存の `credentialRef`（`github`）の宣言だけにする。`targetArg` は書かない | credential-key.md 4.6 | 5.2 |
| 引数の owner から保存キーを作る変換（旧 UQ-1） | 行う場所が共通 I/F の確定待ち | 撤回した。対象（account・owner）は、保存にも lookup にも使わない。変換は要らない | ADR 0001 D3、credential-key.md 1.1・1.2 | 5.2、10 章 |
| owner と権限の一致 | Server のキーと、葉の再確認の二重 | 葉の使用時検証だけで確かめる。合わない時は葉が拒否する（E-3・E-4） | credential-key.md 1.2・4.6 | 5.2、5.3 |
| 登録と違う owner での実行 | Server が `not_registered` を返し、葉は起きない | 葉が起きて E-3（終了 code 4）で拒否する。request は 0 回 | credential-key.md 1.2 | 5.2、5.7、GU-15 |
| 同じ接続元キーの別の session | 記述なし | 同じ資格情報を受け取る | ADR 0001 D2 | 5.2、GU-36 |
| 別の接続元キー、別のトップレベルの command | 記述なし | 分かれる。他のキー・他の command の資格情報を受け取らない | credential-key.md 1.1・1.3・4.6 | 5.2、GU-37・GU-39 |
| header が無い時 | `scope_unbound`（S-2。「scopeId を決められない」） | `scope_unbound` で、葉は起きない。型に合わない時は `scope_invalid`。セッション単位の scope へ fallback しない | ADR 0001 D2、credential-key.md 1.3・4.6 | 5.7、GU-38 |
| stdin の形 | `{credentialRef, credentials}` | 変えない | credential-key.md 4.6 | 4 章、5.3 |
| 葉の stdin の検査、API、権限、失敗、非露出 | 5.3〜5.8、6 章 | 変えない（5.3 の 6 の説明だけを直した） | — | 5.3〜5.8、6 章 |
| 更新した token の保存（UQ-6） | 共通 I/F の確定待ち | 未確定のままである | — | 5.6、10 章 |
| 再登録の扱い、異なる command 間の共有 | 記述なし | 未決定のままである。この文書は足さない | ADR 0001 D4、credential-key.md 1.3 | 10.2 |

## 1. 対象と対象外

### 1.1 対象

- 論理コマンド `github repo create`、`github release create`（asset の添付を含む）の 2 つ。
- 上の 2 つが、Server から stdin で受け取った資格情報を使って GitHub の REST API を呼ぶ時の、入力・出力・終了 code の契約、対象キー、必要権限、失敗、秘密の非露出。

### 1.2 対象外

- 登録（`github credential register`、認可、インストール、`completed` の作成）。#100・#46。
- 管理キー（接続元キーと、トップレベルの command 名）による保存と取得、stdin への配置、sandbox。#96（正本は ADR 0001 と credential-key.md。第 3 版は「`(scopeId, credentialRef, targetKey)` の確定」と書いていた。第 4 版で直した）。この文書は、葉が受け取る側の前提として引くだけである。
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
| R-7 | ADR 0001（D1〜D4、7 章）と credential-key.md（1 章、4.5〜4.9）。第 4 版の正本 | `origin/develop` の `0b8ae795` の `docs/adr/0001-credential-connection-source-key.md`、`docs/specs/credential-key.md` |
| R-8 | #52 の実装（PR #134。未 merge） | `origin/feat/52-github-api` の `ae85fd79e3f6474ac10cb8a3220ec3f3e9b5798d` |
| R-9 | #109 の独立試験（PR #136 で統合枝へ merge 済み） | `a478143` の `packages/commands/tests/github-use.test.js`、`tests/helpers/github.js` |
| R-10 | Gitea の利用仕様 第 4 版（PR #151。補正の整理の参考） | `origin/docs/107-gitea-use-t4-credential-key` の `docs/specs/gitea-credential-use.md` |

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

## 4. 共通側から受け取る物（【正本】と【#89】。この文書は写すだけで決めない）

- 【正本】管理キーは、接続元キー（クライアントが接続の時に HTTP ヘッダー `X-Superbash-Project` で指定する値）と、トップレベルの command 名の 2 つである。GitHub では `github` である。同じ接続元キーと同じ command に対する資格情報は一件である（ADR 0001 D1〜D3、credential-key.md 1.1・1.4）。
- 【正本】「同じ接続元」は接続元キーの同一性で、セッション ID の同一性ではない。キーが同じなら、セッションが変わっても同じ接続元である（ADR 0001 D2）。
- 【正本】認可対象と権限は資格情報の内容で、保存キーではない。実行の対象と内容が合うかを確かめるのは使用時検証で、個別の側が行う（credential-key.md 1.2）。
- 【正本】header が無い時は `scope_unbound`、型に合わない時は `scope_invalid` の既存の拒否を維持し、セッション単位の scope へ fallback しない（credential-key.md 1.3・4.5・4.6）。
- 【撤回】第 3 版の「管理キーは `(scopeId, credentialRef, targetKey)`。実行の時は、接続 context と実行引数から Server が確定する（#89 5.6、図 7 章）」。
- Server が `get` し、登録済みの時だけ、既存の Runner で通常のコマンドを起こして stdin で資格情報を渡す。未登録は `not_registered` で、葉を起こさない（5.9、5.10）。
- stdin の形は 1 行の JSON `{credentialRef, credentials}`（10 章 P-27 の【確定】）。8.3 の T-31 が「stdin に 1 行の JSON」を期待している。
- 起動の argv の形は変えない。秘密を argv・env に載せない。`SUPERBASH_CREDENTIAL_ROOT` を葉へ渡さない（5.9、T-40）。
- 未登録・scope の誤りの時、別の接続・別の対象・host の既存認証へ fallback しない（5.9）。
- 【正本】既存の `register.credentialRef` と、葉の `targetBinding.credentialRef` は、接続と資格情報の要否の宣言として維持する。除くのは、`targetArg` による保存先の選択だけである。`credentialRef` の値は、トップレベルの command 名と同じ値を使う。新しい manifest の I/F は作らない（credential-key.md 4.6）。
- 【撤回】第 3 版の「葉の宣言は `targetBinding: {credentialRef, targetArg?}`」と、保存キーの正規化を個別仕様で固定するという記述（#89 の P-12・P-2 による）。
- 通常の実行の background は既存の動作を維持し、資格情報を stdin で渡す（9 章 U-6 の【確定】。T-42）。U-6 は、その経路が「現行は読んだ範囲に無い」とも書いている。
- 期限切れ・更新・取消しの扱いは図に無い。provider の期限・refresh は個別の定義（#99・#100・#101）で扱い、「期限の失効を成功として扱わない」（9 章 U-10 の【確定】）。

## 5. 利用側の仕様（【提案】）

### 5.1 方針

1. 2 つの葉は gh を起動しない。PATH に gh が無い host、gh にログインしていない host で動く（R-1 の E2、R-2）。
2. 資格情報の出所は stdin の 1 つだけである。`GH_TOKEN`・`GITHUB_TOKEN`・`GH_ENTERPRISE_TOKEN`・`GITHUB_ENTERPRISE_TOKEN`、gh の設定、git の credential helper を読まない。stdin に無い時にそれらへ切り替えない。
3. 論理コマンドの名前、引数、stdout の JSON の欄、終了 code の番号を変えない（R-2 の「公開MCP型維持」）。変わるのは、manifest の説明の文（終了 code 4 の説明を含む。5.7）と、葉の宣言の追加である。終了 code 4 の意味は変えない。
4. 葉は資格情報を保存しない。保存先を探さない。受け取った値を書き換えて Server へ返す経路は、この版では持たない（5.6）。
5. 引数の検査（3.1）は現行の処理をそのまま使う。検査は stdin を読む前に行い、誤りは現行どおり終了 code 2 にする。

### 5.2 manifest の宣言、管理キー、対象の照合

【正本】ADR 0001 D1〜D3、credential-key.md 1.1・1.2・1.4・4.6。

- 管理キーは、接続元キー（`X-Superbash-Project` の値）と、トップレベルの command 名 `github` の 2 つである。同じ接続元キーと `github` に対する資格情報は一件である。
- 2 つの葉（`github repo create`・`github release create`）は、同じトップレベルの command `github` の下に在る。同じ接続元キーなら、同じ一件の資格情報を受け取る。MCP のセッションが変わっても、接続元キーが同じなら同じ一件である。
- 接続元キーが違えば、別の資格情報である。他の接続元キーの資格情報は受け取らない。
- 別のトップレベルの command（`gitea`・`npm`）の資格情報は受け取らない。異なる command 間の共有は未決定で、決定が出るまで足さない（credential-key.md 1.3 の Q-2）。
- 対象（installation の account。引数では owner）と権限（`features`・`repositorySelection`・`repositories`）は、資格情報の内容である。保存キーではない。引数 `repo` と登録の `completed.target` は、保存にも lookup にも使わない。

【提案】（第 4 版）2 つの葉の両方に、次を書く。

```json
"targetBinding": {"credentialRef": "github"}
```

- `targetArg` は書かない。第 3 版の `targetArg: "repo"` は撤回した。
- `credentialRef` の値 `github` は、トップレベルの command 名と同じである（【#100 第 2 版】5.1 の `register.credentialRef` も `github`）。
- 新しい manifest の I/F は作らない。

【撤回】第 3 版までの次の記述は、第 4 版で撤回した。原文は、PR #117 で merge した版（`898621e`）の同じ節に在る。

- 対象キーが owner の単位で、実行の時に引数 `repo` の `/` より前を ASCII の小文字にした文字列を `targetKey` にする事。
- その変換を行う場所の【未確定】（UQ-1）と、検討の材料として残した案 A（`targetBinding` に取り出す規則の欄を足す）・案 B（repository の単位の `target`）。保存キーに対象が無いので、変換そのものが要らない。
- 5.3 の 6 の「Server がキーで引いているので通常は起きない」。

【提案】葉の側の照合（使用時検証。第 3 版の 5.3 の 6 の規定を維持した）

- 葉は、`credentials.account.login` を ASCII の小文字にした値と、引数 `repo`（`owner/name`）の owner を ASCII の小文字にした値を比べる。同じ時だけ先へ進む。違う時は E-3（終了 code 4）で失敗とし、API を 1 回も呼ばない。
- この照合が、対象の一致を確かめる唯一の所である。Server は owner を見ず、同じ接続元キーと `github` の一件を葉へ渡す。共通の側に provider 固有の比較は足さない。
- 帰結: 登録した account と違う owner を引数に与えた実行は、葉が起きた上で E-3 になる。第 3 版の、Server が `not_registered` を返す形ではない。
- 資格情報は一件なので、同じ接続元キーで 2 つの account の資格情報を同時には持てない。2 つ目の登録の扱い（置換か拒否か）は未決定で、この文書は決めない（ADR 0001 D4）。
- login の大文字・小文字と改名の扱いは、#100 の 10.1 の GQ-12 の【決定】による: ASCII の小文字に正規化する。account の id を照合する。改名の時は自動で移行せず、登録し直す。実行の引数からは account の id を得られないので、葉が行う照合は login だけである（5.3 の 6）。UQ-2 の【決定】: GitHub の公式の REST は owner・repo の大文字と小文字を区別しない（指示が根拠に挙げた資料は `https://docs.github.com/en/rest/releases/assets`。この文書の作成ではその頁を読み直していない）。よって、小文字への正規化で別の account が同じ値として照合される事は無い物として扱う。
- `description`・manifest の説明の文から「host の gh の認証を使う」を除く。文の確定は実装の PR で行う。

### 5.3 stdin の読取りと検査

葉は、引数の検査の後、API を呼ぶ前に、次を順に行う。どれかに通らない時は、API を 1 回も呼ばずに終了 code 4 で終わる（5.7 の E-1〜E-4）。期限の検査（5.6）はこの後に行う。

1. stdin を終端まで読む。空である、JSON として読めない、object で無い時は誤り。
2. `credentialRef` が `github` で無い時は誤り。
3. `credentials.kind` が `github-app-user-token` で無い時は誤り（【#100 第 2 版】6.1）。
4. `credentials.accessToken` が空で無い文字列で無い時は誤り。
5. `accessToken`、および `refreshToken`（あれば）を、他の何を出力するより前に `addSecret` で redactor へ登録する（3.6）。
6. `credentials.account.login` を ASCII の小文字にした値と、引数の owner を ASCII の小文字にした値が一致しない時は誤り（E-3）。第 4 版: この照合は使用時検証で、対象の一致を確かめる唯一の所である（5.2）。Server は owner を見ないので、登録した account と違う owner を引数に与えた実行では、この誤りになる。葉は、受け取った値を別の owner に使わない。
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
| S-1 | 接続元キーと `github` に登録が無い（未登録、登録の無い別の接続元キー） | `not_registered` |
| S-2 | `X-Superbash-Project` の header が型に合わない／header が無い | `scope_invalid`／`scope_unbound`。セッション単位の scope へ fallback しない |
| S-3 | 実行引数が宣言に合わない | `invalid_input` |
| S-4 | 読取ができない | `store_failed` |

- 第 4 版: 登録した account と違う owner での実行は、S-1 に入らない。葉が起きて E-3 になる（5.2）。第 3 版の S-1 の「別の owner」は撤回した。
- 第 4 版: `targetArg` を撤回したので、対象の引数から保存先を決める処理は無い。S-3 に当たる条件が GitHub の葉に残るかは、この文書では確かめていない。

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
| 管理キー（接続元キーと `github`）による保存・取得、未登録と header の判定、stdin への配置、background の経路 | #96（正本は ADR 0001 と credential-key.md 4.6。#89 の設計案のうち正本と矛盾する箇所は #145 の修正対象） |
| stdin の検査、owner の照合（使用時検証。対象の一致を確かめる唯一の所）、`features` の確認、API の呼出し、出力・終了 code、非露出 | この文書（実装は #52） |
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
| GU-15 | Server 経由。(a) 接続元キーと `github` に登録が無い状態で実行。(b) 登録した account と違う owner で実行（第 4 版で期待を変えた） | (a) `not_registered`。葉は起きない。request は 0 回。(b) 葉が起きて E-3（終了 code 4）。request は 0 回。Server の `not_registered` ではない | 5.2、5.7 S-1・E-3 |
| GU-16 | Server 経由。同じ接続元キーで、登録した owner の別の repository 名で 2 つの葉を実行 | どちらも同じ一件の資格情報を受け取る（管理キーは接続元キーと `github`。第 3 版の「キーは owner の単位」は撤回した） | 5.2 |
| GU-17 | `repositorySelection` が `selected` で、`repositories` に無い repository へ `release create` | 葉は拒否せず request を送る。結果は合成の server の応答に従う | 5.3 |
| GU-18 | `features` が `release.create` だけの fixture で `repo create`、`repo.create` だけの fixture で `release create`、`features` が無い fixture で両方 | E-4（終了 code 4。`bb-r487d5` の【決定】）。失敗の形で、欄は増えない。request は 0 回。合成の server が成功を返す設定でも変わらない | 5.3、5.7 E-4 |
| GU-36 | Server 経由。同じ `X-Superbash-Project` の値の、別の MCP セッションで葉を実行（第 4 版で足した） | 登録した時のセッションと同じ資格情報を受け取る | 5.2、ADR 0001 D2 |
| GU-37 | Server 経由。登録の在る接続元キー A と、登録の無い接続元キー B。B で葉を実行（第 4 版で足した） | `not_registered`。葉は起きない。A の資格情報を受け取らない | 5.2、5.7 S-1 |
| GU-38 | Server 経由。header が無い／型に合わない（第 4 版で足した） | `scope_unbound`／`scope_invalid`。葉は起きない。セッション単位の scope へ fallback しない | 5.7 S-2 |
| GU-39 | Server 経由。同じ接続元キーに、別のトップレベルの command（例: `gitea`）の登録だけが在る状態で `github` の葉を実行。逆に、`github` の登録だけが在る状態で別の command の葉を実行（第 4 版で足した） | 別の command の資格情報を受け取らない。結果の形は S-1（`not_registered`）。区別: 共通の側の独立試験（#137。合成の葉）では、別のトップレベルの command の拒否が `not_registered` と観測されている（`bb-qqhmbl` の記載。PR #153 の `1d8befc` の `target_key_137.rs:608-610` が期待に持ち、`credential_scope_137_seed.rs:485-495` は観測として出す。この文書の作業では読んだだけで、実行していない）。実物の `github` の葉と Server の結合では確かめていない | 5.2、credential-key.md 1.3・4.6 |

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
- 第 4 版: Server 経由の GU-15・GU-16・GU-36〜GU-39 は、共通の側（#96）の修正（credential-key.md 4.6）が統合枝に入った後に行う。第 3 版の「owner の取出し（UQ-1）の確定待ち」という理由は撤回した。#109 の試験（`a478143`）は、葉の単体だけで、これらを含まない（12.3）。試験は 3 つに区別する。(1) #109 の葉の試験: stdin に直接与える合成の fixture で、葉の単体だけを確かめる。(2) 共通の側の独立試験（#137）: 合成の葉で、管理キーの軸（同じキーの別 session、別のキー、別のトップレベルの command）を確かめる。実物の `github` の葉は通らない。(3) 実物の `github` の葉と Server の結合試験: GU-15・GU-16・GU-36〜GU-39 がこれに当たり、行っていない。葉の単体（stdin に直接与える合成の fixture）の期待は変えていない。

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
| T4/E4（Board の指示 `bb-ietvkj`。ADR 0001 による補正と、旧仕様・実装・独立試験の対応表） | 0.1、4 章、5.2、5.3 の 6、5.7、GU-15・GU-16・GU-36〜GU-39、10.2、12 章。第 4 版の本文（`80a9f38`）は Sam がレビューし、仕様として承認した（Board の指示 `bb-qqhmbl`、送り主 sam-http）。merge と Close は Sam が行う。承認の後の固定 SHA は PR と引継ぎ文書に書く |

## 10. UQ の決定と、残る未確定

UQ-1〜UQ-11 は Board の指示 `bb-941nxf`（送り主 sam-http）による。第 2 版への最終レビュー判断（`bb-r487d5`、送り主 sam-http）は 10.1 に書く。第 4 版で UQ-1 は撤回した（10.2）。共通 I/F の確定待ちは UQ-6 だけで、ほかの実装（#52・#109）を止めない。

| 記号 | 内容 | 状態 | 決定の要点 | 場所 |
|---|---|---|---|---|
| UQ-1 | （旧）引数 `owner/name` の owner から `targetKey` を作る変換を行う場所と、`targetBinding` の書き方 | 【撤回】（第 4 版） | ADR 0001 D3 により、対象は保存キーではない。変換は要らない。`targetArg` は書かない。owner の一致は、葉の使用時検証（5.3 の 6、E-3、GU-13・GU-14）だけで確かめる。Server 経由の GU-15・GU-16 の期待は第 4 版で直した | 0.1、5.2、5.3、8.3 |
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

### 10.2 第 4 版（ADR 0001）による変更と、残る未決定

Board の指示 `bb-ietvkj`（送り主 sam-http）による。10.1 の表の「UQ-1・UQ-6 は未確定の扱いを維持する」は第 2 版への判断の記録で、UQ-1 については下の行が新しい。

| 対象 | 状態 | 要点 | 場所 |
|---|---|---|---|
| UQ-1 | 【撤回】 | 保存・取得のキーは、接続元キーと `github` だけである。owner は資格情報の内容の検証で、保存の軸ではない | 5.2 |
| UQ-6 | 【未確定】 | 更新した token を保存し直す I/F。第 3 版から変えていない | 5.6 |
| 同じ接続元キーと `github` への 2 回目の登録（置換か拒否か） | 【未確定】 | ADR 0001 D4、credential-key.md 1.3 の Q-1。この文書は決めない | 5.2 |
| 異なる command 間の資格情報の共有 | 【未確定】 | ADR 0001 D4、credential-key.md 1.3 の Q-2。決定が出るまで共有は足さない | 5.2、GU-39 |
| header が無い時の挙動、値の形式の制約 | 【未確定】 | ADR 0001 D1 が決めていない点（credential-key.md 1.3 の Q-3・Q-4）。既存の拒否（`scope_unbound`・`scope_invalid`）を維持する | 5.7 S-2、GU-38 |

## 11. 確認の範囲

- 読んだ物: 2 章の R-1〜R-6。コードは `packages/commands/src/github/`、`src/lib/` の `common.ts`・`runtime.ts`・`errors.ts`・`secrets.ts`・`proc.ts`、manifest の `github` の部分、`tests/` の該当箇所、`src/macbuild/lib/release.ts` の gh を使う箇所。
- 行っていない事: build、試験の実行、gh による作成、GitHub への書き込み、実際の認可、実秘密の読み出し、GitHub の公式資料の読み直し。
- #100 は、第 2 版（`4d8b6de`）の 4.1・5.1・6 章・7.3・9 章・10 章を読んだ。全文の通読はしていない。
- 第 2 版で反映した `bb-941nxf` の決定のうち、公式資料・gh の manual・gh の実装を根拠に挙げる物（UQ-2・UQ-7）は、指示の記載をそのまま引いた。この文書の作成では、その 3 つの URL の内容を読んでいない。`account.type` の値、必要権限、gh の後始末の細部は、#52 の初回の照合に送った。
- 第 3 版で反映した `bb-r487d5` の判断は、反映を指示した Board の指示 `bb-fwjv36`（送り主 sam-http）の記載と、引継ぎ文書の `bb-r487d5` の受領の記録から引いた。F-5 の「固定の識別情報」を、失敗した段と後始末の結果の 2 つとしたのは、この 2 つの指示の範囲でのこの文書の整理である。
- 第 3 版の時点では、この文書の 5 章〜8 章は、どれも実装・実証されていなかった。第 4 版の時点の実装（PR #134）と独立試験（#109）の状態は 12 章に書く。
- 第 4 版で読んだ物: ADR 0001 の全文、credential-key.md の 1 章と 4.5〜4.9（`0b8ae795`）。Gitea の利用仕様 第 4 版の冒頭・0.3・4.1・4.2 と、PR #151 の差分の一部。#52 の実装と #109 の試験は、12.1 に書いた範囲だけである。
- 第 4 版で行っていない事: build、試験の実行、製品コード・試験コードの変更、実際の GitHub への通信、実際の認可、実秘密の読み出し、GitHub の公式資料の読み直し。
- 第 4 版の Server の側の期待（GU-15・GU-16・GU-36〜GU-39、5.7 の S-1・S-2）は、正本の記述からの整理で、#96 の実装では確かめていない。統合枝の先頭（`e6a7746`）の `packages/superbash/src` を `targetArg`・`target_key`・`DEFAULT_TARGET_KEY`・`ScopeId::Session`・`scope_unbound` で検索した結果は 0 件だった。

## 12. 第 3 版・実装・独立試験の対応（第 4 版）

### 12.1 読んだ物と状態

- 第 3 版: `898621eaa4337097de7b8092b24f38be959ef421`。PR #117 は統合枝 `integration/80-12-1-github-use` へ merge 済みである。この branch の基点（統合枝の `e6a7746`）の仕様書は、`898621e` と差分が無い。
- 実装: PR #134（`feat/52-github-api`、head `ae85fd7`）。読んだ時点で OPEN で、`ae85fd7` は統合枝の `e6a7746` の祖先ではない（未 merge）。
- 独立試験: PR #136（`test/109-github-use`）は統合枝へ merge 済みである。`a478143` は `e6a7746` の祖先で、`tests/github-use.test.js`・`tests/helpers/github.js`・`tests/helpers/github-fixture.mjs` は `a478143` と `e6a7746` で差分が無い。同じ 3 つの file は `ae85fd7` の tree にも在る。
- 読み方: `ae85fd7` の `packages/commands/src/github/lib/github.ts` は、語の検索の結果と、14〜40 行・90〜158 行・214〜272 行である。manifest は、`e6a7746` との差分である。試験は、題の一覧、1〜96 行、helper の検索の結果である。どれも全文は通読していない。試験は実行しておらず、合否は確かめていない。
- 下の表の行番号は、`github.ts` は `ae85fd7`、試験は `a478143` の物である。

### 12.2 第 3 版・第 4 版・実装の対応

| 項目 | 第 3 版 | 第 4 版 | 実装（`ae85fd7`） | 独立試験（`a478143`） |
|---|---|---|---|---|
| 管理キー | 3 軸（owner の単位の `targetKey`） | 接続元キーと `github` | 葉は管理キーを扱わず、stdin だけを読む（`github.ts:2-3`）。`github.ts` を `targetBinding`・`X-Superbash`・`scope` で検索した結果は 0 件 | `targetKey`・`targetArg`・`targetBinding`・`scopeId`・`X-Superbash`・`session` で検索した結果は 0 件。試験していない（GU-36〜GU-39） |
| 葉の宣言 | `targetBinding` に `targetArg: "repo"` | `{"credentialRef": "github"}` だけ | manifest の `github` の部分に `targetBinding` の行は無い。`e6a7746` との差分は、説明の文と `exitCodes` の `4` の説明だけである。宣言を足す作業をどの Issue で行うかは、この文書は決めない | 無し |
| owner の照合 | Server のキーと、葉の再確認 | 葉の使用時検証だけ（E-3、終了 code 4） | `github.ts:78-79`。ASCII の小文字で比べ、違えば終了 code 4。第 4 版との差は無い | GU-13（277 行）、GU-14（285 行） |
| 登録と違う owner（Server 経由） | `not_registered`、葉は起きない | 葉が起きて E-3 | 葉の側の挙動は上の行と同じ。Server の側は #96 | GU-15 は試験していない（冒頭の注記 8 行） |
| 同じ owner の 2 つの葉（Server 経由） | 同じ登録の値（キーは owner の単位） | 同じ一件（キーは接続元キーと `github`） | 葉の外 | GU-16 は試験していない（同上） |
| header が無い・型に合わない | S-2 | `scope_unbound`・`scope_invalid`。セッション単位の scope へ fallback しない | 葉の外 | 無し（GU-38） |
| stdin の形と `credentialRef` | `{credentialRef, credentials}`、`github` | 変えない | `github.ts:21` の定数、73 行の比較。複数行の stdin は終了 code 4（70 行） | GU-12（240 行） |
| `kind`・`account.type`・`features` | 5.3 の 3・7・8 | 変えない | `github-app-user-token`（22・75 行）、`Organization`・`User`（24〜25・81 行）、`features`（82 行、終了 code 4） | GU-12、GU-18（307 行）。helper の `ACCOUNT_TYPE` は同じ 2 つの値で、冒頭の注記は「#52 の初回の照合までの仮の値」と書いている |
| 期限 | F-1（終了 code 1、API を呼ばない）。refresh をしない | 変えない | `github.ts:84-87`。`refreshToken` は `addSecret` に渡すだけである（68 行） | GU-20・GU-21（333 行） |
| 宛先の固定、redirect | 5.4 | 変えない | `api.github.com`・`uploads.github.com`（14〜15 行）。固定の host 以外へは送らない。`redirect: 'manual'`（90〜158 行の範囲） | GU-27（529 行）、GU-34（609 行） |
| 版の header | 値は実装の時に決める | 変えない | `X-GitHub-Api-Version: 2022-11-28`（17 行） | 値の形（`YYYY-MM-DD`）だけを確かめる |
| `Authorization` | header にだけ載せる | 変えない | `Bearer <token>` | `Bearer` と `token` のどちらも通す |
| asset の手順と後始末 | draft で作成 → 添付 → 公開。今回作った draft だけを後始末 | 変えない | `github.ts:217-268`。`--draft` を付けた時は公開への更新をしない。後始末は今回作った draft の `DELETE` だけである | GU-03（133・167・186 行）、GU-25（444・469・493 行） |
| F-5 の `error` | 固定の文（失敗した段と後始末の結果） | 変えない | `github.ts:237-270` の固定の文 | GU-25 |
| 時間切れの長さ | 定めていない | 変えない | 120 秒、asset の添付は 9 分（18〜19 行） | GU-24 の「応答が来ない」は試験していない（冒頭の注記 9 行） |
| 終了 code 4 の説明 | 「資格情報の不足」へ変える | 変えない | manifest の差分で変わっている | `a478143` の `tests/exitcodes.test.js` 61 行の試験は、終了 code 4 の説明に「資格情報」が在る事と、道具の名前が無い事を確かめる（56〜66 行だけを読んだ） |
| 試験の差し替え | 内部の fixture の注入だけ | 変えない | 関数の第 3 引数 `deps`（`fetch`・`readStdin`・`now`）だけで、入口は渡さない（`github.ts:5`） | helper の fixture（`github-fixture.mjs`）を通す。中身は読んでいない |
| 更新した token の保存（UQ-6） | 未確定 | 未確定のまま | 無し | 無し |

### 12.3 GU と独立試験の対応

試験の題と冒頭の注記による対応である。各試験の本体は読んでいない。

| GU | 試験（`github-use.test.js` の行） | 第 4 版での扱い |
|---|---|---|
| GU-01・10・11・35 | 98 | 変えていない |
| GU-02 | 118 | 変えていない |
| GU-03 | 133・167・186 | 変えていない |
| GU-04 | 202 | 変えていない |
| GU-05 | 213 | 変えていない |
| GU-12 | 240 | 変えていない |
| GU-13 | 277 | 期待は変えていない。対象の一致を確かめる唯一の所になった（5.2） |
| GU-14 | 285 | 変えていない |
| GU-15 | 無し | 期待を変えた。Server 経由で、#96 の修正の後に行う |
| GU-16 | 無し | 根拠を変えた。同上 |
| GU-17 | 297 | 変えていない |
| GU-18 | 307 | 変えていない |
| GU-20・21 | 333 | 変えていない |
| GU-22・28 | 352 | 変えていない |
| GU-23 | 373 | 変えていない |
| GU-24 | 401（接続の拒否と切断だけ） | 変えていない |
| GU-25 | 444・469・493 | 変えていない |
| GU-26 | 510 | 変えていない |
| GU-27 | 529 | 変えていない |
| GU-30 | 共通の `run`（35〜56 行）が毎回確かめる | 変えていない |
| GU-31 | 548・560 | 変えていない |
| GU-32 | 579 | 変えていない |
| GU-33 | 593 | 変えていない |
| GU-34 | 609 | 変えていない |
| GU-36〜GU-39 | 無し | 第 4 版で足した。Server 経由で、#96 の修正の後に行う。credential-key.md 4.7 の共通の独立試験（#137）の分類（同じキーで別の session、異なるキー）と重なる。GU-39 の別のトップレベルの command の拒否は、#137 の合成の葉の試験で `not_registered` と観測されている（8.3）。実物の `github` の葉での結合は行っていない |

- 第 4 版は、葉の単体の期待（GU-01〜GU-14、GU-17〜GU-35）を変えていない。#109 の試験の期待を変える必要は、この対応からは出ていない。
- 第 4 版で実装（#52）に要る差は、葉の宣言（`targetArg` を書かない `targetBinding`）だけである。葉の処理の差は見つかっていない。ただし、読んだ範囲は 12.1 のとおりで、全文の照合ではない。
