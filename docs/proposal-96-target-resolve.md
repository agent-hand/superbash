# 【提案・未承認】実行時の targetKey を葉に解決させる op（案B）— #89 に対する差分

- 位置づけ: Sam のレビュー用の提案である。確定仕様ではない。`docs/specs/credential-interface.md`（#89）と個別仕様は、この文書では変更していない。
- 実装: していない。code・schema・manifest の変更は 0 件である（Board 指示 `bb-6mcpy8`）。
- 基準: worktree `repo/impl-96-tb`、branch `feat/96-target-binding`、HEAD `0a170c1`。行番号はこの HEAD のもの。
- 区分: 【事実】は自分で原文を読んだ事。【子の照合】は読取り専用の子が別 worktree（`repo/spec-105`・`spec-106`・`spec-107`）で読んだ事で、自分では原文を開いていない。【提案】は未承認の案。【未確認】は読んでいない・測っていない事。

## 1. 解く問題

【事実】

- #89 5.6 は「`target` から `targetKey` を作る規則と、実行の時に実行引数から同じ `targetKey` を得る方法」を未決としている（`credential-interface.md` 390 行）。P-2 は、正規化の規則を個別仕様で固定するとする。
- `0a170c1` の Server は、`targetArg` が指す実行引数の文字列をそのまま `targetKey` にする（`server.rs` 327〜338 行）。無い・null の時は default のキーである（328〜332 行）。
- `targetBinding` の宣言は `credentialRef` と `targetArg` だけである（`config.rs` 85〜89 行、`toolconfig.schema.json` 130 行〜）。
- 現行の manifest に `targetBinding` の宣言は 0 件である（`packages/commands/.manifest/toolconfig.json` を数えた結果）。

登録の `target` と実行引数の差:

| provider | 登録の `target` | 実行引数 | 差 |
|---|---|---|---|
| Gitea | 正規化した URL（`gitea-credential-registration.md` 273〜285 行）。`https://Git.Example.com/` は `https://git.example.com` | option `url`（生の文字列） | 表記が違うと別のキーになる |
| GitHub | installation の account の login を ASCII の小文字にした値（`github-credential-registration.md` 272〜273 行） | 位置引数 `repo`（`owner/name`。`common.ts` 26〜30 行の `parseRepo`） | `/` より前の取出しと小文字化が要る（同 398 行 GQ-11） |
| npm | package の名前か `@scope`（`npm-credential-registration.md` 248 行） | 位置引数 `target`（tarball か dir の path。`npm/command/publish.ts` 11 行） | 名前は引数に無く、葉が `package.json` から読む（`npm.ts` 37〜47、101〜102 行） |

【子の照合】利用仕様の側も、3 つともこの穴を未確定としている（Gitea GU-25、GitHub UQ-1、npm U-2）。Gitea の GU-25 (a) は、表記の違う `--url` でも成功する事を期待している（`gitea-credential-use.md` 414 行）。

## 2. 案の比較

| 案 | 内容 | 判定 |
|---|---|---|
| A | `targetBinding` に規則の欄を足し、Server が汎用の規則（URL・前置の取出し・小文字化）を適用する | npm を覆えない（名前が実行引数に無い）。宣言の field の追加が要る。Rust の URL の処理と個別仕様 6.1 の一致の照合が別に要る【未確認】 |
| B | Server が `get` の前に、対象の葉を既存の Runner で「解決」として起こし、葉が返した文字列をキーにする | 3 provider を覆う。宣言の field は増えない。代償は 3.7 |
| C | 呼ぶ側に正規形だけを求め、他は拒否する | GU-25 (a) の期待に反する【子の照合】。GitHub・npm の差は表記の差でないので、解決しない |

## 3. 案B の中身（【提案】）

### 3.1 流れ

`targetBinding` に `targetArg` がある葉を、通常の実行の入口から呼んだ時だけ行う。

1. scope を決める。決められない時は、現行どおり拒否する（`server.rs` 323〜326 行）。解決の process は起こさない。
2. CredentialManager が無い時は、現行どおり `not_registered`（339〜341 行）。この判定を解決の前へ移し、解決の process を起こさない。
3. 解決の起動（3.2）。応答から `targets` を得る。
4. `targets` の順に `get(scopeId, credentialRef, targetKey)` を呼び、最初に登録済みだった物を使う。どれも未登録なら `not_registered` で、葉の本実行はしない。
5. 本実行。現行と同じ（stdin に `{credentialRef, credentials}` の 1 行。344〜350 行）。

`targetArg` の無い葉（対象を持たない credential。#89 391 行）は解決を行わず、現行どおり default のキーを使う。

現行との差: `targetArg` の引数が無い・null の時、現行は default のキーへ落とす（329〜332 行）。この案では解決へ進み、葉が判定する。`targetArg` は「対象を持つ」事の印になり、Server は値を解釈しない。

### 3.2 通常の実行と区別する呼出し

【事実】

- Runner は `node <wrapper> <command 名> <args の JSON>` で起こす（`exec.rs` 319 行）。wrapper は argv を組み、`stdio: 'inherit'` で tool を起こす（`run.js` 126、139 行）。env は継がれる。
- module のある tool は `dispatch.mjs` を通り、`mod.run(args)` が呼ばれる（`run.js` 129〜131 行、`dispatch.mjs` 37〜40 行）。
- `packages/commands/src` で stdin を読むのは `gitea/lib/register.ts`（72 行）だけである（`process.stdin`・`readStdinText` を grep した結果）。他の葉は stdin を読まない。

この事実から、stdin の `op` だけで区別すると、op を実装していない葉は stdin を読まずに本実行へ進む。そこで区別を 2 重にする。

- env の印: Runner は解決の起動の時だけ `SUPERBASH_LEAF_OP=target` を置く（名前は案。秘密でない固定の値）。本実行と登録の起動では、server の env から継いだ値を消す（`PROJECT_ENV` の扱いと同じ形。`exec.rs` 306 行）。
- `dispatch.mjs` の分岐: 印がある時は `mod.run` を呼ばず、module の解決用の export（名前は案: `resolveTarget(rawArgs)`）だけを呼ぶ。export が無い時は 0 で無い終了 code で終わる。これで、op を実装していない tool の本実行の入口は、解決の起動では呼ばれない。
- stdin: `{"op":"target"}` の 1 行と改行 1 つを渡して閉じる（登録・実行の受渡しと同じ形。#89 342、434 行）。印と stdin の `op` が合わない時、葉は失敗で終わる。
- argv は本実行と同じ物を渡す（command 名と args の JSON）。wrapper の引数の検査（`run.js` 53〜56、76 行）も本実行と同じに働く。

条件: module の無い tool（`run.js` 131 行の互換の経路）は `dispatch.mjs` を通らない。`targetArg` のある葉は module のある tool に限り、そうでない宣言は manifest の検査で断る。【事実】Server の config は `tools.<名前>.module` を読んでいる（`config.rs` 28〜31 行）。`targetArg` のある葉を module のある tool に限る検査は、現行に無い（`check_credentials`。`config.rs` 410〜431 行）。

### 3.3 型

```ts
type TargetRequest = { op: "target" };

type TargetResponse =
  | { kind: "target"; targets: string[] }   // 1〜4 個。先の物を優先する
  | { kind: "failed"; reason: string };
```

中間報告（`bb-kxnw94` への返信）からの変更と理由:

- `args` を stdin に入れない。解決の起動は本実行と同じ argv を受けるので、葉は本実行と同じ解析（citty）で引数を得る。stdin にも入れると、同じ引数の表現が 2 つになり、解析が食い違う余地ができる。
- `target: string` を `targets: string[]` にした。npm の登録は、package の名前と `@scope` のどちらでも `target` にできる（`npm-credential-registration.md` 146〜147、248 行）。`@acme/tool` を publish する時、登録が `@acme/tool` か `@acme` かを葉は知らない。葉が候補を優先の順に返し、Server が順に `get` する。Gitea・GitHub は 1 個を返す。
- 個別コマンドは、保存もキーの決定もしない。返すのは対象の候補だけで、どのレコードを使うかは Server が決める（登録の `completed.target` と同じ分担。#89 336、383 行）。

登録との対称: 葉は、登録の `completed.target` を作る関数と同じ関数で `targets` を作る。P-2 の「登録と実行で一致する規則」が、個別の側の 1 か所に集まる。

### 3.4 資格情報を渡さない・読取りだけ

- 解決の stdin に `credentials` を入れない。`get` は解決の後である（3.1 の 4）。
- 解決の起動では `SUPERBASH_CREDENTIAL_ROOT` を渡さず、scope dir を sandbox の write に足さない。
  - 【事実】`0a170c1` の `Runner::command` は、どの起動でも保存の根を env で渡し、scope dir を write に足す（`exec.rs` 280〜294、312〜318 行）。#89 438 行は本実行でも渡さないとしている。この差そのものは本提案の対象外である。
- 葉の解決の処理は、書込み・外部への通信・他の process の起動のうち、対象を読むのに要る物（npm の tarball の `tar`）以外を行わない（個別コマンドの側の条件）。
- `--sandbox` の無い起動（`exec.rs` 272 行の `sandbox` が無い時）では、OS による強制は無い。読取りだけである事は、葉の条件と 3.2 の分岐に依る。
- sandbox の profile が通信を止めるかは【未確認】（`prefix_for_deny` の中身を読んでいない）。

### 3.5 時間切れ

- 解決は常に同期で起こす（`run_scoped_stdin`。`exec.rs` 344 行〜）。`run_in_background` の時も、background の起動（`server.rs` 363〜366 行）の前に行う。解決の出力は job の file へ入らない。
- 上限は固定の値とし、呼出しの `timeout`（`server.rs` 386〜392 行）は本実行だけに使う。値の案は 30 秒（npm の葉が tarball を読む `tar` の上限が 30 秒である。`npm.ts` 42 行）。値は未承認。
- 時間切れの時は process group ごと止める（現行の仕組み。`exec.rs` 320、358、375 行）。本実行はしない。

### 3.6 エラー

| 事象 | 結果 | 本実行 |
|---|---|---|
| 葉が `failed` を返す（引数が不正、対象を読めない） | `invalid_input` | しない |
| 終了 code が 0 で無い、時間切れ、stdout が上限を超える、1 行の JSON で無い、`kind` が 2 つのどれでも無い、`targets` が空・5 個以上・string で無い・空文字・上限の長さを超える・制御文字を含む | 案: `command_failed`（登録の経路にある語。`server.rs` 244 行。通常の実行の結果に使えるかは【未確認】） | しない |
| `targets` のどれも未登録 | `not_registered` | しない |

- `reason`、解決の stdout・stderr は、道具の結果・background の出力・log へ出さない（#89 347、356 行と同じ扱い）。
- 別の対象・default のキー・host の既存認証へ fallback しない（#89 437 行）。
- stdout の上限の値と、Runner の取込みに上限があるかは【未確認】（`pump` を読んでいない）。

### 3.7 process が 2 つになる事の副作用が 0 である条件

1. 解決の起動では、本実行の入口（`mod.run`）が呼ばれない（3.2 の `dispatch.mjs` の分岐）。
2. 解決の処理は 3.4 の条件を守る。
3. 資格情報を渡さない。Superbash からの起動では、葉は host の既存認証へ fallback しない。
   - 【事実】Gitea の葉は fallback しない（`gitea.ts` 27〜32 行。`packages/commands` の試験「gitea: project scope…fallback しない」が合格）。
   - 【事実】GitHub・npm の現行の葉は host の認証を使う（`github.ts` の `runGh`、`npm/command/publish.ts` 15 行の説明）。この 2 つは `targetBinding` を付ける時に葉の側の変更が要る。fallback しない事は【未確認】（未実装）。
4. 解決と本実行の間に対象が変わっても、別の対象へ資格情報を使わない。案: 本実行の葉は自分で対象を作り直し、受け取った資格情報の対象と合わない時は拒否する。Gitea の利用仕様には、葉が URL と `credentials.url` を比べる記述がある【子の照合】（`gitea-credential-use.md` 184 行）。npm・GitHub では比べる値が `credentials` にあるかは個別仕様に依る。足りない時は、本実行の stdin に Server が使った `target` を足す（#89 434 行の形の変更。判断事項 T-4）。

代償: `targetArg` のある葉の実行ごとに、node の process が 1 回増える。増える時間は【未確認】（測っていない）。

### 3.8 既存の stdin の受渡しと衝突しない事

| 既存の経路 | stdin | 衝突しない理由 |
|---|---|---|
| 登録専用（#89 301〜305 行） | `{op: "begin" \| "resume", …}` | Server が起こすのは `register_submit`・`register_status`・callback からだけ（353 行）。`op` の値が違う。条件: 1 つの葉に `register` と `targetBinding` の両方を書かない（manifest の検査で断る。【事実】現行の `check_credentials`（`config.rs` 410〜431 行）に、この検査は無い） |
| 実行時の受渡し（`server.rs` 344〜350 行） | `{credentialRef, credentials}` | `op` の key が無い。解決は env の印でも分かれる |
| `gitea credential register`（`register.ts` 72 行） | 生の token、または `{url, token}` | `targetBinding` が無いので、解決では起こさない |
| `targetBinding` の無い葉 | 無し（`exec.rs` 320 行の `Stdio::null()`） | 変えない |

## 4. 実例

どれも、解決の起動と本実行の argv は同じである。違うのは env の印と stdin だけ。

### 4.1 GitHub（owner）

- 呼出し: `github release create`、args `{"repo":"Alice/My-Repo","tag":"v1.0.0"}`
- 解決: stdin `{"op":"target"}` → stdout `{"kind":"target","targets":["alice"]}`
  - 葉は `parseRepo` の `owner`（`common.ts` 26〜30 行）を ASCII の小文字にする（登録の 273 行と同じ規則）。
- Server: `get(scopeId, "github", "alice")`
- 本実行: 同じ args。stdin `{"credentialRef":"github","credentials":{…}}`。葉が `gh` へ渡すのは元の `Alice/My-Repo` である（`github.ts` 56 行）。
- 【未確認】`REPO_RE` が受ける文字、GitHub が login の大小文字を区別しない事（登録仕様 279 行も未確認としている）。

### 4.2 Gitea（正規化した URL）

- 呼出し: `gitea repo create`、args `{"url":"https://Git.Example.com/", …}`（他の引数は省略）
- 解決: stdout `{"kind":"target","targets":["https://git.example.com"]}`
- Server: `get(scopeId, "gitea", "https://git.example.com")`。GU-25 (a) の期待に合う。
- 本実行: 同じ args（`url` は元の表記のまま）。
- 【事実】現行の葉は `normalizeUrl` と `giteaTarget` で `(origin + pathname)` の末尾の `/` を除いた値を作る（`common.ts` 13〜24 行、`gitea.ts` 19〜23 行）。
- 【未確認】この値が登録仕様 6.1 の規則と全ての入力で一致する事（試験していない）。

### 4.3 npm（package の path）

- 呼出し: `npm publish`、args `{"target":"./pkg","access":"public"}`。`./pkg/package.json` の `name` は `@acme/tool`
- 解決: stdout `{"kind":"target","targets":["@acme/tool","@acme"]}`
- Server: `get(scopeId, "npm", "@acme/tool")`。未登録なら `get(scopeId, "npm", "@acme")`
- 本実行: 同じ args。葉は `./pkg` を絶対 path にして `npm publish` へ渡す（`npm.ts` 97、111 行）。
- `package.json` を読めない時（`readManifest` が null。`npm.ts` 44〜46 行）は `failed`。

`package.json` の取得が、既存の command の実行環境と一致する根拠【事実】:

- 解決も本実行も、同じ `Runner::command`（`exec.rs` 268〜321 行）で起こす。node・wrapper・sandbox の prefix の作り方が同じである。
- cwd: `exec.rs` の読んだ範囲（268〜321、344〜395、415〜465 行）に `current_dir` の設定は無い。`run.js` の `spawn` も cwd を指定しない（139 行）。葉の cwd は `process.cwd()`（`runtime.ts` 28 行）で、相対 path はそこから解く（`npm.ts` 24〜25、97 行）。2 つの起動は Server の同じ cwd を継ぐ。
- 読む処理は葉の既存の `resolveTarget`・`readManifest`（`npm.ts` 24〜47 行）をそのまま使う。Server は file を読まない。
- 3.4 で解決の起動だけ write の範囲を狭めても、読取りの範囲は変えない。sandbox の読取りの範囲そのものは【未確認】。

【未確認】`--registry` が npmjs で無い時の扱い（利用仕様 U-1 が未確定【子の照合】）。この文書では決めない。

## 5. #89 に対する差分（承認された時に書き換える所。今は変更していない）

| 節 | 差分 |
|---|---|
| 5.6（390 行） | 実行の時の `targetKey` は、葉の解決の応答の `targets` から Server が決める、と書く |
| 5.9（429、434〜439 行） | 解決の起動（env の印、stdin、時間切れ、出力を出さない事）を足す。本実行の stdin に `target` を足すかは T-4 |
| 5.4（351〜356 行、P-23） | 通常の実行の入口から Server が葉を起こす経路が 1 つ増える事を書く |
| 5.10 | 3.6 の結果を足す |
| 5.3・7 章 | `targetArg` の意味（3.1）、`register` との同居の禁止、module のある tool に限る事 |
| 8.3 | 6 章の試験条件 |

code の変更の見込み（未着手）: `server.rs` 320〜356 行、`exec.rs`（解決用の起動）、`wrapper/dispatch.mjs`、`packages/commands` の共通の lib と各葉、`toolconfig.schema.json` 131 行の説明文。`targetBinding` の field は増えない。

## 6. 試験条件の案

| 番号 | 条件 | 期待 |
|---|---|---|
| TR-01 | 表記の違う引数（4.1〜4.3）で実行 | 登録済みのレコードが渡り、本実行の argv は元の引数のまま |
| TR-02 | 解決用の export が無い tool の葉に `targetArg` | 本実行の入口が呼ばれない。葉の副作用の記録が 0 件 |
| TR-03 | 解決が `failed`／不正な出力／時間切れ | 3.6 の結果。本実行の process が起きない。`reason`・出力が結果に出ない |
| TR-04 | 解決の起動の env・stdin | `credentials`・保存の根が無い。印がある |
| TR-05 | 本実行・登録の起動の env | 印が無い（server の env にあっても消える） |
| TR-06 | `run_in_background` | 解決は同期で済み、job の出力に解決の出力が無い |
| TR-07 | scope が不定・CredentialManager が無い | 解決の process が起きない |
| TR-08 | npm で `@scope` だけ登録／両方登録 | 先の候補を優先して使う |
| TR-09 | 解決と本実行の間に `package.json` の `name` を変える | 別の対象へ publish しない（3.7 の 4） |

## 7. 判断を求める事

| 番号 | 事 |
|---|---|
| T-1 | 案B を採るか |
| T-2 | 区別に env の印と `dispatch.mjs` の分岐を足す事（3.2）。stdin の `op` だけにする案は、3.2 の理由で勧めない |
| T-3 | 応答を `targets: string[]` にする事と、個数の上限（3.3） |
| T-4 | 本実行の stdin に `target` を足すか（3.7 の 4） |
| T-5 | 時間切れの値、失敗の時の code の名前（3.5・3.6） |
| T-6 | `targetArg` の引数が無い時に default へ落とさない事（3.1） |
