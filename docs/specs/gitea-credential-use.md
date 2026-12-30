# Gitea 既存コマンドの登録済み資格情報の利用 詳細仕様書

- Issue: #107（[SB-GT-USE-SPEC]）。一覧 #80 の項目 12。
- 版: 第 3 版（2026-12-31）。Sam の第 1 版のレビュー（Board の指示 `bb-3i9vsd` で届いた要約）と、第 2 版（`832f555`）のレビュー（Board の指示 `bb-qp91h8` で届いた要約）を反映した改訂である。第 3 版（`cef9506`）は Sam が最終レビューで承認した（Board の指示 `bb-7hhrou` で届いた要約）。その後に足したのは、下の「`cef9506` からの差」の行だけである。承認済みの範囲は 0.1 に書く。それ以外でこの文書が決める事は【提案】である。
- 第 1 版（仕様書の固定 SHA `bd911f8`）からの主な差: U-3・U-4 を確定にした。U-1・U-2 に #96 の実コードの読取りを足した（境界は未確定のまま）。`scope_insufficient` を取り下げた（U-5）。GU-09 と 5.6（既存の試験との 1:1 の対応）を足した。
- 第 2 版（`832f555`）からの差: U-1・U-2・U-5 を Sam の判断（`bb-qp91h8`）で確定にした（0.2）。GU-25 の期待を固定した。#96 の `0a170c1` が U-1 の期待を満たさない事を、契約との差として書いた（4.2）。他の節は変えていない。
- `cef9506` からの差（Sam の最終レビュー。Board の指示 `bb-7hhrou`）: 5.6 の表に `publish.test.js:102` の 1 行を足し、表に行が無い既存の試験は回帰として維持する事を書いた。7 章の E3 の行を承認済みに直した。追加の仕様と詳細な棚卸しは足していない。
- 対象: 既存の `gitea repo create`・`gitea release create` が、共通管理から渡された登録済み資格情報を使う接合だけを定める。登録の処理（#99・#45）は対象外である。
- この文書は仕様だけである。製品コード・試験コードは変更していない。実装は #112、独立試験は #110、共通の保存と stdin の受渡しは #96 が担当する。

## 0. 記述の区分

| 印 | 意味 |
|---|---|
| 【事実】 | 下の 2 章の版のコード・文書を読んで確かめた事。実行して確かめた事ではない |
| 【上位の確定】 | #89・#99 で既に確定している事。この文書は変えない |
| 【確定】 | Sam の第 1 版のレビューで承認された事（0.1）と、第 2 版のレビューで決まった事（0.2）。根拠は Board の指示 `bb-3i9vsd`・`bb-qp91h8` の本文である |
| 【提案】 | この文書が決める案。Sam のレビューで承認されるまで確定でない |
| 【未確定】 | この文書では決められない事、確かめていない事 |

### 0.1 第 1 版のレビューで承認済みの範囲

Board の指示 `bb-3i9vsd` が「既承認範囲」として挙げた項目と、この文書の節の対応である。レビューの原文は PR #121 と Issue #107 に無く、この文書は指示の本文だけを根拠にした。

| 承認済みの項目（指示の語） | 節 |
|---|---|
| 既存の repo・release の I/F を変えない | 3 章、4.9 |
| `targetBinding` は `credentialRef` が `gitea`、`targetArg` が `url` | 4.1 |
| 登録（#99）と同じ URL の正規化 | 4.2 |
| 葉の側の対象の照合 | 4.2、4.4 |
| stdin の 1 行での受渡し | 4.3、4.4 |
| 秘密の非露出 | 4.8 |
| MCP の側での host の認証への fallback の禁止。既存の直接起動の CLI の経路だけを残す | 4.3（U-3） |
| refresh を新しく作らない。期限切れは既存の契約に沿って失敗を明示する | 4.6（U-4） |

各節の本文に【提案】の印が残る所は、上の項目を超える細部（手順の順序、error の文の形、試験条件の番号など）を含む。細部は再レビューで確かめる。

### 0.2 第 2 版のレビューで決まった事

Board の指示 `bb-qp91h8` が伝えた、第 2 版（`832f555`）への Sam の判断である。レビューの原文は PR #121 と Issue #107 に無く、この文書は指示の本文だけを根拠にした。根拠として挙がった #89 の項目（P-2・P-12・U-4）の番号は、指示の本文のとおりに書いた。

| 項目 | 決まった事 | 節 |
|---|---|---|
| U-1 | #99 6.1 で正規化して同じ値になる URL は、同じ資格情報を受け取り成功する。scheme・host・port・path が違う URL は拒否する。#96 の今の実装（引数の文字列をそのままキーにする）は契約との差として書く。共通の側の実現の方法と新しい公開 I/F は、この文書で決めない | 4.2、GU-25 |
| U-2 | Server から起こされた事は、既存の `SUPERBASH_PROJECT_STATE` が env にある事で識別する。`missing` を含め、値では判定しない。Server 起動で stdin が足りない時は必ず失敗にする。既存の経路を使うのは直接起動の CLI だけである。新しい env は足さない | 4.3 |
| U-5 | scope が足りない時は、既存の終了 code 4 と、scope の名前を入れた秘密を含まない文で示す。新しい code は足さない | 4.7 |
| U-3・U-4・実機 | 第 2 版の表記のまま（U-3・U-4 は確定、実機は未検証） | 4.3、4.6、5.5 |

## 1. 対象範囲

### 1.1 対象

- `gitea repo create`・`gitea release create` の現行の契約の棚卸し（T1）。
- 上の 2 つの葉が、stdin で渡された資格情報を使う手順、対象の照合、必要な権限、失敗の扱い、秘密の非露出（T2）。
- その試験条件（T3）。

### 1.2 対象外

- 登録の処理、登録の画面、OAuth の認可・交換、client の設定（#99・#45）。
- 共通側の保存、`scopeId`・`targetKey` の決定、`get`、stdin へ書く処理（#89・#96）。
- 呼ぶ API・引数・出力の形の変更。新しい葉・新しい引数の追加。
- GitHub・npm の葉。

## 2. 根拠（版の固定）

| 物 | 版 | 使い方 |
|---|---|---|
| 現行のコードと試験 | `develop` の `585d29a` | 3 章の事実 |
| #89 共通 I/F 仕様 第 12 版 | `41a857d8` の `docs/specs/credential-interface.md`（`585d29a` の同じ file と差が無い事を `git diff` で確かめた） | 受渡し、対象キー、失敗の code。以下「#89」 |
| #99 Gitea 登録仕様 第 3 版 | `origin/develop` の `ca0eb0b` にある `docs/specs/gitea-credential-registration.md`（PR #113 は merge 済み）。この worktree の起点 `585d29a` には無い | `credentials` の型、URL の正規化、操作別の scope。以下「#99」 |
| #96 の実装（作業中） | worktree `feat/96-credential-manager` の `0a170c1`。`develop` には入っていない | U-1・U-2 の読取り（4.2、4.3）、Server の error code（4.7）。確定した契約としては使わない |

#99 のうち、この文書が確定として使う部分と、そうでない部分:

| #99 の所 | 状態 | この文書での扱い |
|---|---|---|
| 6.1 URL の正規化（Q3 の決定: path を含める。登録と利用で同じ規則） | 決定済み | そのまま使う |
| 6.2 `credentials` の型（`version` は 1）、`scopes_verified`（Q5 の決定） | 決定済み | そのまま使う |
| 7 章 接点（`credentialRef` は `gitea`、stdin の形） | 決定済み | そのまま使う |
| 3.2 操作別の最小 scope | 公開のソース（`v29.0.0`・`v1.23.0`）の読取り。実機は未確認、中間の版は未読（Q9） | 読取りの結果として使い、実機で未確認と明記する |
| 8 章「#107 へ渡す案」（refresh）、付録 A（葉の手順・試験条件の候補） | #99 自身が「この文書の仕様ではない」「確定でない」とする | 根拠として読み、採否をこの文書で提案する（4.6、5 章） |
| client の設定の resolver が読む実際の置き場（Q1 の残り） | 未確定 | 使わない（4.6 の理由の 1 つ） |

## 3. 現行の契約（T1・E1）

【事実】`585d29a` による。path は `packages/commands/` からの相対である。

### 3.1 対象の葉

| 葉 | 実装 | 呼ぶ API |
|---|---|---|
| `gitea repo create` | `src/gitea/command/repo/create.ts`、`src/gitea/lib/gitea.ts:93`（`repoCreate`） | `GET /api/v1/user`（`gitea.ts:104`）。`login` が owner と同じなら `POST /api/v1/user/repos`、違えば `POST /api/v1/orgs/{owner}/repos`（`gitea.ts:107`） |
| `gitea release create` | `src/gitea/command/release/create.ts`、`gitea.ts:117`（`releaseCreate`） | `POST /api/v1/repos/{owner}/{repo}/releases`（`gitea.ts:138`）、asset ごとに `POST …/releases/{id}/assets?name=…`（`gitea.ts:149`） |

### 3.2 入出力

引数（`src/gitea/command/repo/create.ts:6-11`、`src/gitea/command/release/create.ts:6-16` の `args` の key）:

| 葉 | 引数 |
|---|---|
| `gitea repo create` | `url`（必須）、`visibility`（`public`・`private`。省略時は `private`）、`description`、位置引数 `repo`（`owner/name`、必須） |
| `gitea release create` | `url`（必須）、`title`（省略時は tag）、`notesFile`、`target`、`draft`、`prerelease`、`assets`（`,` 区切りの path）、位置引数 `repo`・`tag`（必須） |

結果の JSON の項目（`gitea.ts:109`・`:112`・`:125`・`:141`・`:154`・`:157`）:

| 葉 | 成功 | 失敗 |
|---|---|---|
| `gitea repo create` | `ok`・`repo`・`visibility`・`url` | `ok`・`repo`・`visibility`・`error` |
| `gitea release create` | `ok`・`repo`・`tag`・`draft`・`prerelease`・`assets`・`url`・`uploaded` | release の作成の失敗: `ok`・`repo`・`tag`・`draft`・`prerelease`・`assets`・`error`。asset の添付の失敗: 加えて `url`・`uploaded`・`failedAsset` |

- `--url`（Gitea の URL）は両方の葉で必須である。無い・空の時は使い方の誤り（`gitea.ts:20`）。
- `--url` の検査は `src/lib/common.ts:13-24`（`normalizeUrl`）: WHATWG の URL として読める事、scheme が `http` か `https`、userinfo・query・fragment が無い事。
- 接続先は `giteaTarget`（`gitea.ts:19-23`）が作る: `baseUrl` は `origin + pathname` から末尾の `/` を全て除いた値、`host` は port 付き、`protocol` は scheme。API の基点は `<baseUrl>/api/v1`（`gitea.ts:49`）。
- 結果は stdout の JSON で、失敗の時は `ok` が偽で `error` を持ち、同じ文を `gitea: <error>` として stderr にも書く（`src/lib/runtime.ts:27-33`）。
- API が `url` を返さない時、葉は URL を自分で組まず `null` を返す（`tests/publish.test.js:503`、`:584`）。asset の添付が失敗した時は、作成済みの release の url と添付できた物を返す（`:584`）。

### 3.3 終了 code

`.manifest/toolconfig.json` の `exitCodes` による。

| code | `gitea repo create` | `gitea release create` |
|---|---|---|
| 0 | repo を作れた | release を作れた |
| 1 | repo の作成が失敗（認証・権限・重複など。message は伏せてある） | release の作成が失敗（同左） |
| 2 | 使い方の誤り（repo・visibility・description の形が不正、`--url` が無い・不正） | 使い方の誤り（repo・tag・path の形が不正、file が無い） |
| 4 | host の設定の誤り・git が無い・git の credential から token が取れない | 同左 |

自前の error は `exitCode` を持ち、`src/lib/module.ts:29-31` が終了 code にする。

### 3.4 現在の資格情報の参照

`gitea.ts:31-44`（`fetchToken`）。

| 起こされ方 | token の出所 | fallback |
|---|---|---|
| env に `SUPERBASH_PROJECT_STATE` がある（`gitea.ts:32`） | `src/gitea/lib/credential.ts` の `projectToken`。project scope に登録した token だけを使う。葉が自分で、env の `SUPERBASH_CREDENTIAL_ROOT`（`credential.ts:33-38`）の下の、接続先（`protocol://host` の SHA-256 の先頭 32 文字）ごとの file（`credential.ts:42`）から `{token}` を読む。取れない時は `EnvError`（終了 code 4）で、文は `project の資格情報で <host> の token が取れない（<code>）: …`（`credential.ts:99`）。`<code>` は `src/lib/credentials.ts:31` の `CredentialErrorCode` である | 無い。未登録・scope が未確定・型に合わない時は断り、`git credential fill` へ進まない（`gitea.ts:27-29` の注記、`tests/publish.test.js:606`） |
| 上の env が無い（Superbash の外で直接起こした） | `git credential fill` の `password`（`protocol` と `host` を渡す。`GIT_TERMINAL_PROMPT=0`、`GCM_INTERACTIVE=never`。`gitea.ts:33-43`） | — |

- 認証 header は `Authorization: token <値>`（`gitea.ts:51`）。
- redirect は追わない（`redirect: 'manual'`、`gitea.ts:65`）。status が 300 以上は失敗（`gitea.ts:78`）。要求の timeout は 120 秒（`gitea.ts:16`）。
- 取った token は `ctx.addSecret` に登録し（`gitea.ts:42`）、error の文は `ctx.redact` を通す。
- 期限の判定・refresh・401 の時の取り直しは無い（#99 2 章の棚卸しと同じ）。
- Server は、葉の stdin を閉じて起こす（`packages/superbash/src/mcp/exec.rs:295` の `Stdio::null()`）。manifest の gitea の葉に `targetBinding` は無い。
- 現行の保存の単位は `protocol` と `host` で、URL の path を含まない（`credential.ts:42`）。#99 6.1 の対象は path を含むので、同じ host の別の path は、現行では同じ token、新しい契約では別の対象になる。

### 3.5 現行の試験が固定している事

| 試験 | 固定している事 |
|---|---|
| `tests/publish.test.js:477` | 本人の repo と organization の repo の作成。token は `git credential fill` から |
| `:503` | API が `url` を返さなければ `null` |
| `:512` | API の message に token が混ざっても伏せる。`--url` が無いのは終了 code 2。token の不足は終了 code 4 で、API を呼ばない |
| `:537` | redirect を追わない |
| `:549`、`:584` | release の作成と asset の添付（multipart）、添付の失敗の時の結果 |
| `:606` | `SUPERBASH_PROJECT_STATE` がある時は登録した token だけを使い、`git credential fill` へ fallback しない |
| `packages/superbash/tests/gitea_scope_e2e.rs:131` | `X-Superbash-Project` の header が Gitea の資格情報の scope を決める（端から端まで） |

`:606` と `gitea_scope_e2e.rs` は、葉が保存の根を読む現行の形を固定している。#89 7 章は、これらの期待結果が変わるので書き換えが要るとしている。

## 4. 接合の仕様（T2・E2）

### 4.1 宣言

【上位の確定】#89 P-12: 資格情報を使う葉は、command の要素に `targetBinding: {credentialRef: string, targetArg?: string}` を書く。#99 7 章: `credentialRef` は `gitea`。

【提案】`gitea repo create` と `gitea release create` の両方に、次を書く。

```json
"targetBinding": {"credentialRef": "gitea", "targetArg": "url"}
```

- 対象を指す実行引数は `--url` である。Gitea の資格情報は対象を持つので、`targetArg` を省かない。
- 2 つの葉は同じ `credentialRef` を使うので、同じ対象なら同じレコードを受け取る（#89 5.6）。

### 4.2 対象キーと対象の照合

【上位の確定】管理キーは `(scopeId, credentialRef, targetKey)` で、実行の時は Server が接続 context と実行引数から決める（#89 5.6）。登録の `target` は #99 6.1 で正規化した URL で、実行の側も同じ規則で正規化する（#89 P-2、#99 7 章）。

【提案】

- 葉は、`--url` を #99 6.1 の規則で正規化した値 N を作る。現行の `giteaTarget` の `baseUrl`（3.2）は、6.1 に書かれた項目（scheme と host は小文字、既定の port は付かない、末尾の `/` を全て除く、path が `/` だけなら空）では 6.1 と同じ値になる。根拠は下の【事実】である。実装は `giteaTarget` を再利用し、別の正規化を足さない。
- 葉は、N と `credentials.url` を文字列として比べる。同じ時だけ先へ進む。違う時は失敗とし、どこへも要求を送らない（別の対象への流用の禁止。#89 5.6、#99 8 章の否定条件）。
- API の基点は N から作る（`<N>/api/v1`）。`credentials.url` から作らない。
- この照合は、Server のキーの決定の代わりではない。Server が別の対象のレコードを渡した時に、葉の側で止める為の二重の確認である。

【事実】葉の側の正規化（`585d29a` の読取り。`common.ts:13-24` の `normalizeUrl`、`gitea.ts:19-23` の `giteaTarget`）。

- `normalizeUrl` は `new URL` で読めない値、http・https 以外、userinfo、query、fragment を断る。`giteaTarget` は `(u.origin + u.pathname)` から末尾の `/` を全て除く。
- 同じ式を node `v24.16.0` の 1 行で評価した（製品コードも試験も起こしていない。URL の parser の挙動だけを見た）。host の大文字は小文字になる。`:443`（https）・`:80`（http）は消える。既定でない port は残る。末尾の `/` は全て消える。path の大文字は残る。
- #99 6.1 に記述が無い点: `/a/../b` は `/b` になる。`%2F`・`%7E` はそのまま残る。IDN の host は punycode になる。IPv6 は `[::1]:3000` の形になる。中身の無い `?`・`#` だけが付いた URL は断られずに通る。これらを登録の側（#99）が同じに扱うかは、この文書では確かめていない。
- この 2 点（コードの読取りと 1 行の評価）は親の読取りだけが根拠で、独立の照合は取れていない。

【事実】Server の側の `targetKey`（#96 の実装の worktree `feat/96-credential-manager` の `0a170c1` の読取り。実行はしていない。親の読取りと、読取りだけのサブエージェントの独立照合が一致した）。

- 実行の時、Server は `targetArg` が指す引数（`--url`）の値が空でない文字列なら、その文字列をそのまま `targetKey` にする（`mcp/server.rs:327-333`）。引数が無い・`null`・空文字の時は `"default"`、文字列でない時は `invalid_input` で葉を起こさない（`server.rs:334-336`）。
- 登録の側は、登録コマンドの応答の `target` をそのまま使う。`put`・`get` はキーを変換しない。Rust の側に URL の正規化は無い。
- `TargetBinding` は `credentialRef` と任意の `targetArg` だけを持ち、知らない key を断る（`config.rs:83-90`）。個別の正規化の規則を Server へ伝える宣言は無い。
- `targetBinding` を使う試験は、`0a170c1` の `packages/superbash/tests`・`packages/commands/tests` に見つからなかった。
- 帰結（読取りからの導出。実行していない）: `0a170c1` のままなら、登録の `target`（#99 6.1 で正規化した値）と文字列として同じ `--url` だけがレコードに当たる。`https://Git.Example.com/` のような表記違いは `not_registered` になり、葉は起きない。
- `0a170c1` は `develop` に入っていない作業中の版である。この挙動は、下の【確定】U-1 の期待（表記違いでも同じ資格情報を受け取る）を満たさない。契約との差として残す（#96 の未達）。

【確定】U-1（Sam の第 2 版のレビュー。Board の指示 `bb-qp91h8`。指示が挙げた根拠は、#89 P-2・P-12 の「登録と実行の両方で一致する規則を個別仕様で固定」と #99 6.1 である）。

- `--url` を #99 6.1 で正規化した値が、登録の `target` と同じなら、表記が違っても同じ資格情報を受け取り、成功する。
- 正規化した値の scheme・host・port・path のどれかが違う `--url` は拒否する。別の対象のレコードは渡らない。
- 上は Gitea の個別の契約としての期待である。#96 の `0a170c1` は引数の文字列をそのままキーにするので、1 つ目の期待を満たさない（上の【事実】の帰結）。これは契約との差で、#96 の未達として残す。

【未確定】U-1 の残り（実現の方法）: 上の期待を共通の側がどう満たすか。Server が実行引数 `--url` から `targetKey` を得る時に、#99 6.1 の正規化を誰が行うか。#89 の `targetBinding` は引数の名前だけを持ち、個別の正規化の規則を Server へ伝える宣言が無い。上の【事実】のとおり、`0a170c1` は引数の文字列をそのままキーにしている。実現の方法と、その為の新しい公開 I/F は、#96・共通の側の境界である。この文書は決めず、共通 I/F も足さない。葉の側の規定（N と `credentials.url` の照合）は、実現の方法に依らず変わらない（6 章）。

### 4.3 実行時の受渡し

【上位の確定】#89 5.9・P-27、#99 7 章。

- Server は、登録済みの時だけ葉を起こし、stdin に 1 行の JSON と改行 1 つを渡す: `{"credentialRef":"gitea","credentials":{…}}`。`credentials` は #99 6.2 の型である。
- 未登録・scope の誤りの時、Server は葉を起こさない（`not_registered`・`scope_invalid`・`scope_unbound`）。
- argv の形は変えない。秘密を argv・env に載せない。`SUPERBASH_CREDENTIAL_ROOT` を葉へ渡さない。background の実行でも同じ JSON を渡す（#89 U-6）。

【提案】葉の側。

- Server から起こされた時、葉は stdin の資格情報だけを使う。現行の `projectToken`（保存の根を読む経路）を、この 2 つの葉から呼ばない。葉は保存先を知らず、読まず、書かない。
- Server から起こされたかの判定は、現行と同じ印（`SUPERBASH_PROJECT_STATE` が env にある事。`gitea.ts:32`）を使う。
- stdin の読取りは、既存の `src/lib/stdin.ts` の `readStdinText`（UTF-8、上限 64 KiB）を再利用する。
- Server から起こされた時は、stdin が空・不正でも、`git credential fill`・環境変数・host の既存の認証へ進まない。
- Superbash の外で直接起こした時の `git credential fill` の経路（3.4 の 2 行目）は、現行のまま変えない。この経路は共通管理の資格情報を使わず、stdin を読まない。

- 葉は `SUPERBASH_PROJECT_STATE` が env にあるか無いかだけを見る。値（`valid`・`missing`・`invalid`）で scope を判定しない。scope の判定は Server が済ませている（下の【事実】のとおり、セッション単位の scope の時も値は `missing` である）。

【事実】U-2 の照合（`0a170c1` の読取り。実行はしていない。親の読取りと独立照合が一致した）。

- 葉の process を作るのは `Runner::command`（`mcp/exec.rs:268-321`）だけで、同期の実行・background の実行・登録コマンドの起動の全てがここを通る。`SUPERBASH_PROJECT_STATE` は条件なしで常に置かれる（`exec.rs:310`）。値は `missing`・`invalid`・`valid` の 3 つだけである。
- `X-Superbash-Project` が無くセッション単位の scope で動く時も、値は `missing` である。session の ID は葉の env に入らない。
- `SUPERBASH_PROJECT` は header が正しい時だけ置かれる（`exec.rs:306-309`）。
- `SUPERBASH_CREDENTIAL_ROOT` は、`with_credential_root` で絶対 path を与えた時だけ置かれる（`exec.rs:312-317`）。`main.rs:61-64` は呼ばない。呼ぶのは試験だけである（`exec_project_env.rs:81`・`:87`、`gitea_scope_e2e.rs:79`、`sandbox_credential_scope.rs:58`）。
- stdin は既定で閉じている（`exec.rs:320`）。`targetBinding` のある葉は、`get` が成功した時だけ `{"credentialRef":…,"credentials":…}` の JSON と改行 1 byte を受ける（`server.rs:344-351`）。`scope_invalid`・`scope_unbound`・`not_registered`・`store_failed` の時、葉は起きない。
- `targetBinding` の無い葉は、scope を見ずに stdin を閉じたまま起こされる。
- wrapper（`585d29a` の `wrapper/run.js:137`、`wrapper/dispatch.mjs:33`）は、この env が無い時に `missing` を入れる。#89 U-4 は、秘密で無い project の env を渡し続ける事を確定している。

【確定】U-2（Sam の第 2 版のレビュー。Board の指示 `bb-qp91h8`。指示が挙げた根拠は、#89 U-4 の既存の秘密で無い env の維持と、`0a170c1` の `Runner::command` が常に置く事である）。

- Server から起こされた事は、既存の `SUPERBASH_PROJECT_STATE` が env にある事で識別する。`missing` を含め、値では判定しない。
- Server から起こされた時に stdin の資格情報が足りない・不正なら、必ず失敗にする（fail closed）。他の認証へ進まない。
- 既存の経路（`git credential fill`）を使うのは、既存の直接起動の CLI だけである。
- 新しい env は足さない。

【未確定】U-2 の残り（未検証）: 上の【事実】は `0a170c1` と `585d29a` の読取りの範囲である。Server・wrapper を通らずに葉を起こす経路が他に無い事、`0a170c1` の後の変更でこの env が残る事は、確かめていない。

【確定】U-3（Sam の第 1 版のレビュー。Board の指示 `bb-3i9vsd`）: Server（MCP）から起こされた時の host の認証への fallback は禁止する。残すのは、既存の直接起動の CLI の経路（`git credential fill`）だけである。この経路は変えず、新しい経路を足さない。

### 4.4 葉の手順

【提案】Server から起こされた時。引数の検査（3.2。使い方の誤りは終了 code 2）は現行のまま先に行う。#99 付録 A.1 の案を基にした。

1. stdin を読み、形式を確かめる。次の全てを満たさなければ失敗（`invalid_input`）。
   - 改行までの 1 行が JSON の object である。
   - `credentialRef` が `gitea` である。
   - `credentials` が object で、`version` が 1、`url` と `login` が空でない文字列、`scopes` が文字列の配列、`scopes_verified` が真偽値である。
   - `access_token` が空でない文字列で、空白・制御文字を含まない（header に入れる値である為）。
   - `refresh_token`・`expires_at` は、ある時は文字列で、`expires_at` は時刻として読める。
   - 知らない key は無視する（型の違いは `version` で区別する）。
2. `access_token`（と、ある時は `refresh_token`）を `ctx.addSecret` に登録する。以後の全ての error の文は `ctx.redact` を通る（現行の仕組み）。
3. 対象を照合する（4.2）。違えば失敗（`target_not_allowed`）。
4. scope を確かめる（4.5）。足りなければ失敗（code の名前は付けない。4.7）。
5. 期限を確かめる（4.6）。切れていれば失敗（`expired`）。
6. API を呼ぶ。呼ぶ API、分岐、header（`Authorization: token <access_token>`）、redirect を追わない事、status の判定、出力の形は現行のまま（3 章）。

1〜5 の失敗では、Gitea へ何も送らない。ただし 4 のうち `gitea repo create` の owner による確認だけは、`GET /api/v1/user` の後になる（4.5）。

【未確定】header: `Authorization: token <値>` の形で OAuth の access token が通る事は、#99 付録 A.1 のソースの読取り（`v1.23.0`・`v29.0.0`）によるもので、実機では確かめていない（#99 Q7）。

### 4.5 必要な権限

【事実】#99 3.2（`v29.0.0` のソースの読取り）。`write:<c>` は同じカテゴリの `read:<c>` を満たす。

| 葉 | 時点 | `credentials.scopes` に要る物 |
|---|---|---|
| `gitea release create` | API の前 | `write:repository` |
| `gitea repo create` | API の前 | `read:user`（`write:user` でも良い）と `write:repository`、加えて `write:user` か `write:organization` の少なくとも一方 |
| `gitea repo create`（owner が本人） | `GET /user` の後、POST の前 | `write:user` |
| `gitea repo create`（owner が organization） | `GET /user` の後、POST の前 | `write:organization` |

【提案】

- 葉は上の表で確かめ、足りない時は作成の POST を呼ばずに失敗とする。結果は、再登録（操作の選び直し）が要る事を示す。
- `scopes_verified` が `false` の時、`scopes` は登録で要求した値で、付いた事を確かめた値ではない（#99 6.2）。葉は `scopes` で上の確認を行うが、確認を通った事を、権限がある事の保証として扱わない。Gitea が 401・403 を返せば、現行どおり API の失敗（終了 code 1）である。
- scope は入口の条件で、利用者がその repo・organization に持つ権限は Gitea が判定する（#99 3.2）。葉は org・repo 単位に限定された token として扱わない（#99 3.3）。
- 版で要る scope を変えない（#99 5.2 と同じ側）。

### 4.6 期限と refresh

【上位の確定】期限の失効を成功として扱わない（#89 U-10）。実行の時に更新した資格情報を保存する I/F は #89 に無く、足さない（#99 Q8）。実行の時の手順は #107 で決める（#99 7・8 章）。

【確定】U-4（Sam の第 1 版のレビュー。Board の指示 `bb-3i9vsd`）: refresh を新しく作らない。期限切れは、既存の契約に沿って失敗を明示する。

【提案】確定の範囲での葉の動作。

- `expires_at` がある時、現在の時刻に 60 秒を足した時刻より前なら、API を呼ばずに失敗（`expired`）とする。結果は再登録が要る事を示す。
- `expires_at` が無い時は、期限を判定しない。
- API が 401 を返した時は、現行どおり API の失敗（終了 code 1）とし、取り直さない。
- `refresh_token` は使わない。出力・log・file に出さない。

理由:

- refresh には OAuth client の設定が要るが、resolver が読む実際の置き場は未確定である（#99 Q1 の残り）。
- 葉は新しい token を保存できない。`INVALIDATE_REFRESH_TOKENS=true` の instance では、2 回目から失敗する（#99 8 章）。
- 現行の葉に refresh の処理は無く（3.4）、#112 の範囲にも無い。

結果として起きる事: Gitea の既定では access token は 3600 秒で切れる（#99 3.4 の読取り）。この案では、切れた後の実行は毎回 `expired` になり、再登録が要る。

#99 8 章の案（葉が実行の中だけで refresh する）は、この文書では採らない。

### 4.7 失敗の扱い

【上位の確定】error の名前は現行の小文字を使い、既存の code と衝突する時は既存の名前を優先する（#89 P-3、5.10）。

| 条件 | 判定する側 | 葉 | code | 終了 code |
|---|---|---|---|---|
| header が型に合わない | Server | 起きない | `scope_invalid` | —（#89 5.10） |
| scope を決められない | Server | 起きない | `scope_unbound` | — |
| そのキーに登録が無い（別の project・別の対象を含む） | Server | 起きない | `not_registered` | — |
| 保存を読めない | Server | 起きない | `store_failed` | — |
| `--url` が無い・不正、他の引数の誤り | 葉 | 現行のまま | — | 2 |
| stdin が空・形式に合わない（4.4 の 1） | 葉 | 要求を送らない | `invalid_input` | 4 |
| `--url` と `credentials.url` が違う | 葉 | 要求を送らない | `target_not_allowed` | 4 |
| scope が足りない | 葉 | 作成の POST を送らない | 付けない（既存の名前に該当が無い。U-5） | 4 |
| 期限が切れている | 葉 | 要求を送らない | `expired` | 4 |
| Gitea が 300 以上を返した（401・403 を含む）、接続できない | 葉 | 現行のまま | — | 1 |

【提案】

- 葉の失敗の結果は、現行と同じ形（`ok` が偽、`error` の文）で、文の中に上の code の名前を全角の括弧で入れる（現行の `credential.ts:99` の `（<code>）` と同じ形）。
- 【事実】既存の `CredentialErrorCode`（`src/lib/credentials.ts:31`）は `scope_unbound`・`scope_invalid`・`target_not_allowed`・`invalid_input`・`expired`・`not_registered`・`handler_failed` である。#96 の実装の `0a170c1` でも同じ 7 つである。Server（Rust、`0a170c1`）が返す code は `store_failed`・`invalid_step`・`scope_unbound`・`invalid_input`・`not_registered`・`scope_invalid` である。上の表の code は全て既存の名前である。「token の scope が足りない」を表す既存の名前は、この 2 つの一覧にも #89 5.10 の表にも無い。終了 code 4 は `errors.ts` の `EXIT.ENV` である。
- 終了 code 4 は「実行に要る認証が揃っていない」の既存の分類を再利用する（現行の「token の不足は 4」と同じ）。manifest の 4 の説明文は、stdin の資格情報の不足・不一致を含む文に直す。新しい終了 code は足さない。
- 新しい error code は作らない。scope が足りない時の失敗は、code の名前を付けず、終了 code 4 と、足りない scope の名前を入れた文で示す。第 1 版の `scope_insufficient` は、既存の体系に無い名前なので取り下げた（U-5）。
- 【確定】U-5（Sam の第 2 版のレビュー。Board の指示 `bb-qp91h8`）: scope が足りない時は、既存の終了 code 4 と、scope の名前を入れた秘密を含まない文で示す。新しい code は足さない。
- error の文に入れてよいのは、code の名前、葉の名前、`--url` の正規化した値、足りない scope の名前である。入れない物は 4.8。
- どの失敗でも、Token を入力させる経路・他の認証へ切り替えない。

### 4.8 秘密の非露出と否定条件

【提案】葉は次をしない。

- `access_token`・`refresh_token` を、stdout、stderr、error の文、argv、env、子 process の引数、file に出さない。Gitea の応答の文に同じ値が混ざった時は伏せる（現行の `redact`）。
- stdin の JSON の全体、`credentials` の object を出力しない。
- 資格情報を保存しない。保存の根を読まない。
- Server から起こされた時に、`git credential fill`、環境変数、host の設定の token を使わない。
- `credentials.url` と違う対象へ token を送らない。redirect を追わない。
- 期限切れ・scope の不足・形式の不正を成功にしない。
- 登録の処理（認可、交換、`put`）を行わない。

### 4.9 再利用する物と変更の範囲

【提案】実装は #112。この文書は変更していない。

| 所 | 扱い |
|---|---|
| 引数の検査、`giteaTarget`、`client`（header・redirect・status・timeout）、`repoCreate`・`releaseCreate` の API と分岐、出力の形、`runLeaf`、`redact`・`addSecret`、`readStdinText` | そのまま再利用する |
| `fetchToken` の Server 起動の枝（`gitea.ts:32`） | `projectToken` の呼出しを、stdin の読取りと 4.4 の 1〜5 に置き換える |
| `fetchToken` の直接起動の枝 | 変えない（U-3） |
| `.manifest/toolconfig.json` の 2 つの葉 | `targetBinding`（4.1）を足す。終了 code 4 の説明文を直す |
| `tests/publish.test.js:606`、`gitea_scope_e2e.rs` | 期待結果が変わる（#89 7 章）。新しい期待は 5 章 |
| Server が stdin を渡す処理、`get`、キーの決定 | #96 |
| 登録コマンドの保存をやめる事、`credential.ts` の登録の側 | #99 の実装の側。この文書の対象外 |

## 5. 試験条件（T3）

試験コードは #110 が書く。実物の Gitea・実物の token・実際の認可は使わない。

### 5.1 合成の構成

- 合成の Gitea: 既存の `tests/helpers/publish.js` の、要求を記録する合成の server を使う。
- 合成の資格情報 C0: `{"version":1,"url":"<合成の server の URL>","access_token":"<合成の値 A>","refresh_token":"<合成の値 R>","expires_at":"<1 時間後>","scopes":["write:organization","write:repository","write:user"],"scopes_verified":true,"login":"alice"}`。各条件は C0 の一部を変える。
- 葉の単体（5.2・5.3）: 葉を `SUPERBASH_PROJECT_STATE` のある env で起こし、stdin に `{"credentialRef":"gitea","credentials":C}` と改行を渡す。登録の処理は起こさない。
- host の認証の罠: env に `GITEA_TOKEN` などの合成の値 H を置き、合成の `git` が `credential fill` に H を返すようにする。H が合成の Gitea に届けば、fallback が起きている。
- 非露出の判定: 各条件で、stdout・stderr・結果の JSON・作業 dir と `HOME` の下の file に、A・R・H が無い事（既存の `noLeak` と同じ方法）。

### 5.2 成功と既存の動作の維持

| ID | 条件 | 期待する結果 | 節 |
|---|---|---|---|
| GU-01 | C0 で、owner が `alice` の `gitea repo create` | `GET /api/v1/user`、`POST /api/v1/user/repos` の 2 回。両方の header が `Authorization: token A`。終了 code 0。結果の形は現行の `:477` と同じ | 4.4 |
| GU-02 | C0 で、owner が `alice` でない `gitea repo create` | `GET /api/v1/user`、`POST /api/v1/orgs/{owner}/repos`。終了 code 0 | 4.4 |
| GU-03 | `scopes` が `["write:repository"]` の資格情報で、asset 付きの `gitea release create` | `POST …/releases` と asset の POST。終了 code 0。結果の形は現行の `:549` と同じ | 4.4、4.5 |
| GU-04 | `--url` が合成の server の URL の表記違い（host を大文字、末尾に `/`）で GU-03 | 成功（葉の照合は正規化の後で行う） | 4.2 |
| GU-05 | `expires_at` が無い資格情報で GU-03。`scopes_verified` が `false` の資格情報で GU-03 | どちらも成功 | 4.5、4.6 |
| GU-06 | GU-01〜03 の全て | 合成の `git` は 1 回も起きない。H は合成の Gitea に届かない。A・R がどの出力・file にも無い | 4.3、4.8 |
| GU-07 | `SUPERBASH_PROJECT_STATE` の無い env で、現行の `:477`〜`:584` | 現行の期待のまま通る（直接起動の経路は変えない。4.3 の U-3） | 4.3 |
| GU-08 | C0 で、現行の `:503`・`:537`・`:584` と同じ応答（`url` 無し、redirect、asset の失敗） | 現行と同じ結果。redirect の先へ要求が行かない | 4.4 |
| GU-09 | `SUPERBASH_PROJECT_STATE` が `missing` で `SUPERBASH_PROJECT` が無い env（セッション単位の scope で Server が起こした時の形）で、C0 を stdin に渡して GU-03 | 成功。葉は env の値で scope を判定しない。合成の `git` は起きない | 4.3 |

### 5.3 拒否・失敗・非露出

| ID | 条件 | 期待する結果 | 節 |
|---|---|---|---|
| GU-10 | stdin が空／JSON でない／`credentialRef` が `gitea` でない／`version` が 2／`access_token` が無い・空・改行を含む／`url` が無い／`scopes` が配列でない（各 1 件） | 終了 code 4、`invalid_input`。合成の Gitea への要求は 0。合成の `git` は起きない | 4.4、4.7 |
| GU-11 | `credentials.url` が `--url` と、scheme だけ／host だけ／port だけ／path だけ違う（各 1 件）で `gitea release create` | 終了 code 4、`target_not_allowed`。どの server への要求も 0 | 4.2 |
| GU-12 | `scopes` が `["read:user"]` で `gitea release create`。`scopes` が `["read:user","write:repository"]` で `gitea repo create` | 終了 code 4。error の文に code の名前が無く、足りない scope の名前がある。要求は 0 | 4.5 |
| GU-13 | `scopes` が `["read:user","write:organization","write:repository"]` で owner が `alice` の `gitea repo create`。`scopes` が `["write:repository","write:user"]` で owner が organization の `gitea repo create` | 終了 code 4。error の文に code の名前が無く、足りない scope の名前がある。要求は `GET /api/v1/user` の 1 回だけで、POST は無い | 4.5 |
| GU-14 | `expires_at` が過去（`refresh_token` がある／無い、各 1 件）。`expires_at` が 30 秒後 | 終了 code 4、`expired`。要求は 0。`/login/oauth/access_token` への要求も 0 | 4.6 |
| GU-15 | C0 で、合成の Gitea が 401／403 を返す（各 1 件） | 終了 code 1。同じ API を呼び直さない。`/login/oauth/access_token` への要求は 0。合成の `git` は起きない | 4.6、4.7 |
| GU-16 | C0 で、合成の Gitea が失敗の応答の message に A を入れて返す | 終了 code 1。結果・stderr に A が無い（現行の `:512` と同じ判定） | 4.8 |
| GU-17 | GU-10〜GU-16 の全て | 終了 code が 0 でない。結果の `ok` が偽。A・R・H がどの出力・file にも無い。作業 dir と `HOME` の下に新しい file が無い | 4.7、4.8 |

### 5.4 Server を通す条件（#96 の受渡しが要る）

合成の登録済みのレコードを、登録の処理を起こさずに置く方法は、#96 の試験用の口による（この文書は決めない）。対象 t1 は合成の Gitea の正規化した URL、t2 は別の合成の URL である。

| ID | 条件 | 期待する結果 | 節 |
|---|---|---|---|
| GU-20 | project a に (`gitea`, t1) のレコード C0 がある。project a の接続で `--url t1` の `gitea release create` | 葉が起き、合成の Gitea に `Authorization: token A` の要求が届く。成功。葉の env に `SUPERBASH_CREDENTIAL_ROOT` が無く、argv に A が無い | 4.3 |
| GU-21 | レコードが無い project a で `gitea repo create`・`gitea release create` | `not_registered`。葉は起きない。合成の Gitea への要求は 0。H は届かない | 4.7 |
| GU-22 | GU-20 のレコードがある時、project a で `--url t2` | `not_registered`。t1 のレコードは渡らない。t2 への要求は 0 | 4.2、4.7 |
| GU-23 | GU-20 のレコードがある時、project b の接続で `--url t1` | `not_registered`。葉は起きない | 4.7 |
| GU-24 | GU-20 を background の実行で行う | GU-20 と同じ | 4.3 |
| GU-25 | GU-20 のレコードがある時、(a) project a で `--url` を t1 の表記違い（#99 6.1 で正規化すると t1 と同じ値になる物。host の大文字、既定の port、末尾の `/`。各 1 件）にする。(b) 正規化した値の scheme・host・port・path のどれかが t1 と違う `--url` にする（各 1 件） | 【確定】U-1。(a) GU-20 と同じレコードを受け取り、成功する。(b) 拒否する。t1 のレコードは渡らず、どの server への要求も 0（Server の側は GU-22、葉の側は GU-11 と同じ）。`0a170c1` の読取りでは (a) は `not_registered` で葉が起きず、この期待を満たさない（#96 の未達。4.2）。(a) を通す実現の方法は #96・共通の側が決める | 4.2 |

refresh の条件（#99 付録 A.2 の A-04・A-05・A-06・A-08・A-09）は、U-4 の確定により、この文書の試験条件に入れない。

### 5.5 この試験条件で確かめられない事

- 実物の Gitea で、OAuth の access token が `Authorization: token` で通る事、表の scope で各操作が通る事（#99 Q7・Q9）。
- 中間の版（`v1.23.1`〜`v28.x`）の scope の要件。
- sandbox が無効の時に、葉が保存の根を読めない事（#89 8.4）。

### 5.6 既存の試験との対応（1:1）

`585d29a` の読取りによる。実行はしていない。#96 の `0a170c1` は、`585d29a` から `packages/superbash/tests`・`packages/commands/tests`・gitea の葉・manifest を変えていない（`git diff --stat` が空）。この一覧は親の読取りだけが根拠で、独立の照合は取れていない。

| 既存の試験 | 今の期待 | 直接起動（`SUPERBASH_PROJECT_STATE` 無し） | Server 起動での新しい条件 | 差 |
|---|---|---|---|---|
| `publish.test.js:477` | 本人と organization の repo の作成。token は `git credential fill` | 変えない（GU-07） | GU-01、GU-02 | token の出所だけが stdin になる。API と結果の形は同じ |
| `:503` | API が `url` を返さなければ `null` | 変えない（GU-07） | GU-08 | 同上 |
| `:512` | 応答の message に混ざった token を伏せる。`--url` 無しは終了 code 2。token の不足は終了 code 4 で API を呼ばない | 変えない（GU-07） | GU-16（伏せる）、GU-10（不足・不正は `invalid_input`） | Server 起動では、不足の原因が stdin の不足・不正になる。終了 code 2 の検査は変わらない |
| `:537` | redirect を追わない | 変えない（GU-07） | GU-08 | token の出所だけ |
| `:549` | release の作成と asset の添付 | 変えない（GU-07） | GU-03 | token の出所だけ |
| `:584` | 添付の失敗の時の結果 | 変えない（GU-07） | GU-08 | token の出所だけ |
| `:606` | `SUPERBASH_PROJECT_STATE` がある時は、保存の根の token だけを使う。葉が終了 code 4 で `not_registered`・`scope_unbound`・`scope_invalid` を返す。fallback しない | 当たらない | GU-06・GU-10（fallback しない）、GU-21〜GU-23（未登録・別の project・別の対象） | 書き換えが要る。葉は保存の根を読まなくなる。3 つの code は Server が返し、葉は起きない |
| `gitea_scope_e2e.rs:131` | `with_credential_root` で根を渡し、header ごとに葉の結果に `scope_unbound`・`scope_invalid`・`not_registered` が出る。拒否の時は API へ接続しない | 当たらない | GU-21、GU-23、#96 の側の試験 | 書き換えが要る。根を葉へ渡さない。code は Server の結果に出る |
| `publish.test.js:654`・`:704`、`gitea_scope_e2e.rs:173` | 登録の側（`gitea credential register`、`register_submit`） | — | — | 対象外（#99 の実装の側） |
| `exec_project_env.rs:54` | `SUPERBASH_PROJECT_STATE` と `SUPERBASH_CREDENTIAL_ROOT` が葉の env に届く | — | — | 対象外（#96 の側）。GU-20 は根が env に無い事を見る |
| `exitcodes.test.js:43`（表は `:20-21`） | 終了 code の説明に挙がる道具が、葉が使う道具（`git`）と合う | — | — | manifest の終了 code 4 の説明文を直す時に当たる。直した文で通るかは #112 で確かめる |
| `publish.test.js:102` | gitea の 2 つの葉（`gitea repo create`・`gitea release create`）の終了 code 4 の説明が、`gh` を含まず `git` を含む | — | — | manifest の終了 code 4 の説明文を直す時に当たる（説明が変わる）。直した文で通るかは #112 で確かめる |
| `spec.test.js:50` | manifest の木と葉の名前の一覧 | — | — | 読んだ `:50-76` は名前・tool・subcommand だけを比べ、`targetBinding` の追加で変わる所は無い。`:77` より後は確かめていない |

上の表に行が無い既存の試験は、回帰として維持する（期待を変えない）。

新しい条件のうち、既存の試験に対応が無い物: GU-04、GU-05、GU-09、GU-11〜GU-15、GU-17、GU-20、GU-24、GU-25。

## 6. 未確定・Sam へ確認する事

| ID | 事 | この文書の案 | 決める所 |
|---|---|---|---|
| U-1 | Server が `--url` から `targetKey` を得る時の正規化の主体（4.2） | 【確定】期待: 正規化して同じ URL は同じ資格情報で成功、scheme・host・port・path が違えば拒否（GU-25）。`0a170c1` は引数の文字列をそのままキーにし、Rust の側に正規化は無い（読取り）ので、契約との差がある（#96 の未達）。【未確定】実現の方法と新しい公開 I/F は、この文書で決めない | 期待は確定済み（`bb-qp91h8`）。実現は #96・共通 |
| U-2 | Server から起こされた事を葉が知る印（4.3） | 現行の `SUPERBASH_PROJECT_STATE` の有無を使う。`0a170c1` では Server の全ての起動で常に置かれる（読取り）。【確定】この env がある事で識別し、値では判定しない。Server 起動で stdin が足りなければ必ず失敗。新しい env は足さない。読んだ範囲の外の経路は未検証 | 確定済み（`bb-qp91h8`） |
| U-3 | 直接起動の `git credential fill` の経路（4.3） | 【確定】既存の直接起動の CLI の経路だけを残す。Server 起動での host の fallback は禁止 | 確定済み（`bb-3i9vsd`） |
| U-4 | refresh を行わない事と、その結果（既定で 3600 秒ごとに再登録）（4.6） | 【確定】refresh を新しく作らない。期限切れは `expired` で失敗を明示する | 確定済み（`bb-3i9vsd`） |
| U-5 | scope が足りない時の error の名前（4.7） | 既存の体系（`CredentialErrorCode`、Rust の code、#89 5.10）に該当の名前が無い事を照合した。新しい code は作らず、名前を付けない失敗（終了 code 4）とする。第 1 版の `scope_insufficient` は取り下げた。【確定】既存の終了 code 4 と、scope の名前を入れた秘密を含まない文で示す。新しい code は足さない | 確定済み（`bb-qp91h8`） |
| U-6 | 実機での header・scope の確認（4.4、4.5） | 受入試験で確かめる（#99 Q9 と同じ） | 受入試験 |

## 7. 終了条件との対応

| 終了条件 | 節 | 状態 |
|---|---|---|
| E1（T1）対象コマンドと現在の契約を明記 | 3 章 | 書いた。コードの読取りによる。実行はしていない |
| E2（T2）既存処理再利用、個別保存・host fallback なし、登録処理を含めない | 4 章 | 書いた。U-1〜U-5 は確定（0.1、0.2）。U-1 の実現の方法は #96・共通の側で未確定。`0a170c1` は U-1 の期待を満たさない（契約との差） |
| E3（T3）Sam 仕様レビュー承認、固定 SHA を実装・独立テスト担当へ引渡す | 5 章 | 試験条件は書いた。第 2 版（`832f555`）は Sam がレビューした（`bb-qp91h8`）。第 3 版（`cef9506`）は Sam が最終レビューで承認した（`bb-7hhrou`）。固定 SHA は PR と引継ぎ文書に書く |

## 8. 確認の範囲

- 読んだ物: 2 章の版の、`packages/commands/src/gitea/`、`src/lib/`（`common.ts`・`runtime.ts`・`stdin.ts`・`module.ts`・`errors.ts`・`credentials.ts`）、`.manifest/toolconfig.json` の gitea の部分、`tests/publish.test.js` の gitea の試験、`packages/superbash/tests/gitea_scope_e2e.rs`、`packages/superbash/src/mcp/exec.rs` の該当の所、#89 第 12 版、#99 第 3 版。#89・#99 と試験の読取りの一部は、読取りだけのサブエージェントが行い、親が統合した。
- していない事: build、試験の実行、Actions の起動、実物の Gitea への接続、実物の秘密・認可・公開の操作。`giteaTarget` と #99 6.1 の比較は、コードの読取りと、同じ式の node の 1 行の評価による（4.2）。製品コードと登録の側の実装を起こして比べてはいない。
- 第 2 版で足した読取り: #96 の worktree（`feat/96-credential-manager`、`0a170c1`）の `packages/superbash/src/` の `config.rs`・`mcp/server.rs`・`mcp/exec.rs`・`main.rs`、`585d29a` の `wrapper/run.js`・`wrapper/dispatch.mjs`。U-1・U-2 は、読取りだけのサブエージェントの独立照合 1 件が親の読取りと一致した。URL の正規化と既存の試験の一覧は、独立照合が取れず、親の読取りだけによる。
- 第 3 版で足した事: Sam の判断（`bb-qp91h8`）の反映だけである（0.2）。新しいコードの読取りは足していない。実行は 1 件だけ足した: node v24.16.0 の `new URL` に、4.2 の `giteaTarget` と同じ式（`normalizeUrl` の検査と `(origin + pathname)` の末尾の `/` の除去）を当て、21 件の入力の結果を見た（葉のコード自体は実行していない）。host の大文字は小文字になり、`:443`（https）・`:80`（http）は消え、`:8443` は残り、末尾の `/` は全て消え、path の大文字は残った。`/a/../b` は `/b`、`%2F`・`%7E` はそのまま、IDN の host は punycode、IPv6 は `[::1]:3000` の形、中身の無い `?`・`#` だけの URL は断られずに通り値に `?`・`#` は入らなかった。あわせて見た結果: path の途中の `//` は残る（`/a//b`）。`/a/./b/` は `/a/b` になる。host の末尾の dot は残る（`git.example.com.`）。`https:///` は URL として読めず断られる。#89 の P-2・P-12・U-4 の本文は、第 3 版では読み直していない（番号は指示の本文による）。
- Gitea の公式の資料は、この作業では読んでいない。scope と header の根拠は #99 の記述による。
