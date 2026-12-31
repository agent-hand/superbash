# Gitea 既存コマンドの登録済み資格情報の利用 詳細仕様書

- Issue: #107（[SB-GT-USE-SPEC]）。一覧 #80 の項目 12。
- 版: 第 5 版（2026-12-31。本人の判断による補正。下の「第 5 版」の行と 0.4）。第 4 版は ADR 0001 による補正である（下の「第 4 版」の行と 0.3）。第 3 版までの経緯: 第 3 版（2026-12-31）は、Sam の第 1 版のレビュー（Board の指示 `bb-3i9vsd` で届いた要約）と、第 2 版（`832f555`）のレビュー（Board の指示 `bb-qp91h8` で届いた要約）を反映した改訂である。第 3 版（`cef9506`）は Sam が最終レビューで承認した（Board の指示 `bb-7hhrou` で届いた要約）。その後に足したのは、下の「`cef9506` からの差」の行だけである。承認済みの範囲は 0.1 に書く。それ以外でこの文書が決める事は【提案】である。
- 第 1 版（仕様書の固定 SHA `bd911f8`）からの主な差: U-3・U-4 を確定にした。U-1・U-2 に #96 の実コードの読取りを足した（境界は未確定のまま）。`scope_insufficient` を取り下げた（U-5）。GU-09 と 5.6（既存の試験との 1:1 の対応）を足した。
- 第 2 版（`832f555`）からの差: U-1・U-2・U-5 を Sam の判断（`bb-qp91h8`）で確定にした（0.2）。GU-25 の期待を固定した。#96 の `0a170c1` が U-1 の期待を満たさない事を、契約との差として書いた（4.2）。他の節は変えていない。
- `cef9506` からの差（Sam の最終レビュー。Board の指示 `bb-7hhrou`）: 5.6 の表に `publish.test.js:102` の 1 行を足し、表に行が無い既存の試験は回帰として維持する事を書いた。7 章の E3 の行を承認済みに直した。追加の仕様と詳細な棚卸しは足していない。
- 第 4 版（Board の指示 `bb-lual6d`・`bb-wk5bn9`、送り主 sam-http）: [ADR 0001](../adr/0001-credential-connection-source-key.md) と [credential-key.md](./credential-key.md)（`origin/develop` の `0b8ae795`。4.6・4.7 節）を正本として補正した。撤回した物は 4 つである。保存キーの対象の軸（`targetKey`）、Server が `--url` を正規化して保存キーにする事（旧 U-1）、葉の宣言の `targetArg`、セッション単位の scope。補正の一覧は 0.3 に、#112・#110 への引継ぎは 9 章に書く。第 4 版（`f827b20`）は Sam がレビューで承認した（Board の指示 `bb-fbkf0n` で届いた要約）。その後に足したのは、このレビュー状態の記述の更新だけである（この行、7 章の E4 の行、9.3）。
- 第 5 版（Board の指示 `bb-apq0vn`・`bb-or5iai`、送り主 sam-http。第 5 版（`2558db1`）は Sam がレビューで承認した。Board の指示 `bb-52qabb` で届いた要約による。その後に足したのは、ADR 0002 の参照とレビュー状態の記述の更新だけである）: 本人の判断「マシン上の情報は一切使わない」により、直接起動の時の `git credential fill` の経路を無くし、直接起動でも既存の共通の stdin の資格情報だけを使う形に一本化した。新しい入力・env・保存形式・登録の流れは足していない。git の credential helper に置いた token での直接起動は通らなくなる（非互換。10.7）。変えた所の一覧は 0.4 に、根拠・#110 の対応表は 10 章に書く。共通の決定の記録は #106 の ADR 0002 である（PR #170。0.4）。この文書は ADR を足さない。
- 対象: 既存の `gitea repo create`・`gitea release create` が、共通管理から渡された登録済み資格情報を使う接合だけを定める。登録の処理（#99・#45）は対象外である。
- この文書は仕様だけである。製品コード・試験コードは変更していない。実装は #112、独立試験は #110、共通の保存と stdin の受渡しは #96 が担当する。

## 0. 記述の区分

| 印 | 意味 |
|---|---|
| 【事実】 | 下の 2 章の版のコード・文書を読んで確かめた事。実行して確かめた事ではない |
| 【上位の確定】 | #89・#99 で既に確定している事。この文書は変えない。ただし #89 の設計案のうち ADR 0001 と矛盾する物（管理キーの `targetKey`、`targetBinding` の `targetArg`、セッション単位の scope）は、第 4 版では使わない（0.3） |
| 【確定】 | Sam の第 1 版のレビューで承認された事（0.1）と、第 2 版のレビューで決まった事（0.2）。根拠は Board の指示 `bb-3i9vsd`・`bb-qp91h8` の本文である |
| 【正本】 | ADR 0001 と credential-key.md で決まっている事（0.3）。この文書の他の記述より優先する |
| 【撤回】 | 第 3 版までに書き、第 4 版で取り下げた事 |
| 【提案】 | この文書が決める案。Sam のレビューで承認されるまで確定でない |
| 【未確定】 | この文書では決められない事、確かめていない事 |

### 0.1 第 1 版のレビューで承認済みの範囲

Board の指示 `bb-3i9vsd` が「既承認範囲」として挙げた項目と、この文書の節の対応である。レビューの原文は PR #121 と Issue #107 に無く、この文書は指示の本文だけを根拠にした。

| 承認済みの項目（指示の語） | 節 |
|---|---|
| 既存の repo・release の I/F を変えない | 3 章、4.9 |
| `targetBinding` は `credentialRef` が `gitea`、`targetArg` が `url`（第 4 版で `targetArg` を撤回した。`credentialRef` が `gitea` の宣言は維持する。0.3） | 4.1 |
| 登録（#99）と同じ URL の正規化 | 4.2 |
| 葉の側の対象の照合 | 4.2、4.4 |
| stdin の 1 行での受渡し | 4.3、4.4 |
| 秘密の非露出 | 4.8 |
| MCP の側での host の認証への fallback の禁止。既存の直接起動の CLI の経路だけを残す（後半の「直接起動の CLI の経路を残す」は、第 5 版で本人の判断により置き換えた。0.4） | 4.3（U-3） |
| refresh を新しく作らない。期限切れは既存の契約に沿って失敗を明示する | 4.6（U-4） |

各節の本文に【提案】の印が残る所は、上の項目を超える細部（手順の順序、error の文の形、試験条件の番号など）を含む。細部は再レビューで確かめる。

### 0.2 第 2 版のレビューで決まった事

Board の指示 `bb-qp91h8` が伝えた、第 2 版（`832f555`）への Sam の判断である。レビューの原文は PR #121 と Issue #107 に無く、この文書は指示の本文だけを根拠にした。根拠として挙がった #89 の項目（P-2・P-12・U-4）の番号は、指示の本文のとおりに書いた。

| 項目 | 決まった事 | 節 |
|---|---|---|
| U-1 | #99 6.1 で正規化して同じ値になる URL は、同じ資格情報を受け取り成功する。scheme・host・port・path が違う URL は拒否する。#96 の今の実装（引数の文字列をそのままキーにする）は契約との差として書く。共通の側の実現の方法と新しい公開 I/F は、この文書で決めない（第 4 版で、Server の側のキーの期待と「#96 との差」の記述を撤回した。成功と拒否の期待は、葉の照合で満たす。0.3） | 4.2、GU-25 |
| U-2 | Server から起こされた事は、既存の `SUPERBASH_PROJECT_STATE` が env にある事で識別する。`missing` を含め、値では判定しない。Server 起動で stdin が足りない時は必ず失敗にする。既存の経路を使うのは直接起動の CLI だけである（この 1 文は、第 5 版で本人の判断により置き換えた。直接起動でも stdin だけを使う。0.4）。新しい env は足さない | 4.3 |
| U-5 | scope が足りない時は、既存の終了 code 4 と、scope の名前を入れた秘密を含まない文で示す。新しい code は足さない | 4.7 |
| U-3・U-4・実機 | 第 2 版の表記のまま（U-3・U-4 は確定、実機は未検証） | 4.3、4.6、5.5 |

### 0.3 第 4 版の補正（ADR 0001 と credential-key.md）

Board の指示 `bb-lual6d`・`bb-wk5bn9` による。正本は ADR 0001（D1〜D4）と credential-key.md（1.1〜1.3、4.6、4.7）である。この表と他の節が食い違う時は、正本とこの表を優先する。

| 項目 | 第 3 版まで | 第 4 版 | 正本 | 節 |
|---|---|---|---|---|
| 管理キー | `(scopeId, credentialRef, targetKey)` の 3 軸 | 接続元キー（HTTP ヘッダー `X-Superbash-Project` の値）と、トップレベルの command 名 `gitea` の 2 つ。同じ接続元キーと `gitea` に対する資格情報は一件である | ADR 0001 D1〜D3、credential-key.md 1.1・4.6 | 4.2 |
| 葉の宣言 | `targetBinding: {credentialRef: "gitea", targetArg: "url"}` | 既存の `credentialRef`（`gitea`）の宣言を維持する。`targetArg` は書かない | credential-key.md 4.6 | 4.1 |
| 保存キーの正規化 | Server が `--url` を正規化して `targetKey` を決める（旧 U-1） | 撤回した。対象（URL）は、保存にも lookup にも使わない | credential-key.md 1.1・4.6 | 4.2、6 章 |
| URL と権限の一致 | Server のキーと、葉の照合の二重の確認 | 葉の使用時検証だけで確かめる。合わない時は葉が拒否する | credential-key.md 1.2・4.6 | 4.2、4.4、4.5 |
| header が無い時 | セッション単位の scope で葉が起きる形を含む | `scope_unbound` で、葉は起きない。型に合わない時は `scope_invalid`。セッション単位の scope へ fallback しない | ADR 0001 D2、credential-key.md 1.3・4.6 | 4.3、4.7 |
| stdin の形 | `{credentialRef, credentials}` | 変えない | credential-key.md 4.6 | 4.3 |
| Server 起動で stdin が無い・不正 | 失敗にする。host の認証へ fallback しない | 変えない | —（0.1、0.2 の確定） | 4.3、4.4 |
| 直接起動の CLI | 既存の `git credential fill` の経路 | 変えない（第 5 版で置き換えた。0.4） | —（0.1 の確定） | 4.3 |
| 再登録の扱い、異なる command 間の共有 | 記述なし | 未決定のままである。この文書は足さない | ADR 0001 D4、credential-key.md 1.3 | 6 章 |

### 0.4 第 5 版の補正（本人の判断: マシン上の情報を使わない）

Board の指示 `bb-apq0vn`・`bb-or5iai`（送り主 sam-http）による。根拠は指示の本文だけである。本人の判断は「マシン上の情報は一切使わない。private registry の情報も、設定上で受付する方式」で、共通の資格情報・接続の設定に当てる。共通の決定の記録は、#106 の ADR 0002（`docs/adr/0002-npm-no-host-information.md`）の本人確定方針である（D1: マシン上の情報を使わない。D2: 外部の CLI を使わない。D3: 登録済みの 1 件の資格情報だけを使う）。ADR 0002 は、PR [#170](https://github.com/agent-hand/superbash/pull/170)（base は `integration/80-12-3-npm-use`、head は `docs/106-npm-direct-api-spec`）に在り、固定の版は `93d3580` である。`93d3580` の ADR 0002 の状態の行は「確定（本人の明示決定。2026-12-31）。Sam レビュー済」である。PR #170 は draft で、merge されていない（未統合。2026-12-31 の読取り）。ADR 0002 の対象は npm である。この文書は、同じ本人の判断を Gitea の 2 つの葉に当てる（指示 `bb-or5iai`・`bb-xvdv8p`）。この文書は ADR を足さない。この表と他の節が食い違う時は、この表を優先する。

| 項目 | 第 4 版まで | 第 5 版 | 節 |
|---|---|---|---|
| 直接起動（env に `SUPERBASH_PROJECT_STATE` が無い）の token の出所 | `git credential fill`（`git` と、host に設定された credential helper を子 process として起こす） | Server 起動と同じ、stdin の 1 行の JSON `{"credentialRef":"gitea","credentials":{…}}` だけ | 4.3、10.4 |
| 葉が使わない物 | Server 起動の時だけ、`git credential fill`・環境変数・host の設定を使わない | どの起動の形でも、`git credential fill`・環境変数・host の設定・マシンに保存された資格情報を使わない。子 process を探さず、起こさない | 4.3、4.8 |
| 直接起動の検査 | 無い（helper の token をそのまま使う） | Server 起動と同じ 4.4 の手順。`credentials` の全ての項目が必須、`credentials.url` と `--url` の一致、scope、期限 | 4.4、10.4 |
| 直接起動で stdin が無い・不正・足りない | helper が token を返せば成功する | 拒否する（終了 code 4。`invalid_input`）。要求を送らない | 4.3、5.2 |
| U-3（直接起動の経路を残す） | 確定（`bb-3i9vsd`） | 前半（Server 起動での host の fallback の禁止）は維持する。後半は本人の判断で置き換えた | 4.3、6 章 |
| 公開の `gitea repo create`・`gitea release create`、引数、結果の形、終了 code の番号 | — | 変えない | 3 章 |
| Server 起動の規定（4.2〜4.8）、接続元キー、stdin の形 | — | 変えない | 4 章 |
| 新しい入力（手で入れる token、新しい env）、保存形式、登録の流れ | — | 足さない | — |
| 従来の使い方との互換 | helper に置いた token で直接起動できる | 通らなくなる（非互換）。直接起動する人は、資格情報の JSON を stdin に渡す | 10.7 |

## 1. 対象範囲

### 1.1 対象

- `gitea repo create`・`gitea release create` の現行の契約の棚卸し（T1）。
- 上の 2 つの葉が、stdin で渡された資格情報を使う手順、対象の照合、必要な権限、失敗の扱い、秘密の非露出（T2）。
- その試験条件（T3）。

### 1.2 対象外

- 登録の処理、登録の画面、OAuth の認可・交換、client の設定（#99・#45）。
- 共通側の保存、接続元キーの決定、`get`、stdin へ書く処理（#96。正本は credential-key.md 4.6）。
- 呼ぶ API・引数・出力の形の変更。新しい葉・新しい引数の追加。
- GitHub・npm の葉。

## 2. 根拠（版の固定）

| 物 | 版 | 使い方 |
|---|---|---|
| 現行のコードと試験 | `develop` の `585d29a` | 3 章の事実 |
| #89 共通 I/F 仕様 第 12 版 | `41a857d8` の `docs/specs/credential-interface.md`（`585d29a` の同じ file と差が無い事を `git diff` で確かめた） | 受渡し、対象キー、失敗の code。以下「#89」 |
| #99 Gitea 登録仕様 第 3 版 | `origin/develop` の `ca0eb0b` にある `docs/specs/gitea-credential-registration.md`（PR #113 は merge 済み）。この worktree の起点 `585d29a` には無い | `credentials` の型、URL の正規化、操作別の scope。以下「#99」 |
| #96 の実装（作業中） | worktree `feat/96-credential-manager` の `0a170c1`。`develop` には入っていない | U-1・U-2 の読取り（4.2、4.3）、Server の error code（4.7）。確定した契約としては使わない |
| ADR 0001 と credential-key.md | `origin/develop` の `0b8ae795` の `docs/adr/0001-credential-connection-source-key.md`・`docs/specs/credential-key.md` | 管理キー、葉の宣言、stdin の形、header が無い時の扱いの正本（0.3）。#89 と食い違う所は、こちらを優先する |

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
- 現行の保存の単位は `protocol` と `host` で、URL の path を含まない（`credential.ts:42`）。同じ host の別の path は、現行では同じ token を使う。第 4 版の契約では、保存は接続元キーと `gitea` の一件で、host ごとの file は ADR 0001 D3 と矛盾する（credential-key.md 4.5）。`credentials.url` と path が違う `--url` は、葉の照合（4.2）で拒否になる。
- 第 5 版: この節は現行のコードの事実として残す。下の行の直接起動の経路（`git credential fill`）は、第 5 版の契約では無くなる（0.4、4.3）。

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

【正本】credential-key.md 4.6。

- 既存の葉の `targetBinding.credentialRef` は、接続と資格情報の要否の宣言として維持する。除くのは、`targetArg` による保存先の選択だけである。
- `credentialRef` の値は、トップレベルの command 名と同じ `gitea` を使う。任意の `credentialRef` で別の command の資格情報を参照しない。
- 新しい manifest の I/F は作らない。

【提案】（第 4 版）`gitea repo create` と `gitea release create` の両方に、次を書く。

```json
"targetBinding": {"credentialRef": "gitea"}
```

- `targetArg` は書かない。第 3 版の `"targetArg": "url"` は撤回した。`--url` は保存先の選択に使わない。
- 2 つの葉は同じトップレベルの command `gitea` の下に在る。同じ接続元キーなら、同じ一件の資格情報を受け取る。

### 4.2 管理キーと対象の照合

【正本】ADR 0001 D1〜D3、credential-key.md 1.1・1.2・4.6。

- 管理キーは、接続元キー（`X-Superbash-Project` の値）と、トップレベルの command 名 `gitea` の 2 つである。同じ接続元キーと `gitea` に対する資格情報は一件である。
- 対象（Gitea の URL）と権限（scope）は、資格情報の内容である。保存キーではない。`--url` と登録の `completed.target` は、保存にも lookup にも使わない。
- 実行の対象と資格情報の内容が合うかを確かめるのは使用時検証で、個別の側（葉）が行う。共通の側に provider 固有の比較は足さない。

【撤回】第 3 版までの次の記述は、第 4 版で撤回した。

- 管理キー `(scopeId, credentialRef, targetKey)` と、Server が接続 context と実行引数から `targetKey` を決める事（#89 5.6 による記述）。
- Server が `--url` を #99 6.1 で正規化して保存キーにする事（旧 U-1 の Server の側の期待と、「実現の方法」の未確定）。
- #96 の `0a170c1` が旧 U-1 の期待を満たさないとした「契約との差（#96 の未達）」。保存キーに対象が無いので、この差は成り立たない。

【提案】葉の側の照合（使用時検証。第 3 版の葉の規定を維持し、失敗の形だけを明記した）

- 葉は、`--url` を #99 6.1 の規則で正規化した値 N を作る。現行の `giteaTarget` の `baseUrl`（3.2）は、6.1 に書かれた項目（scheme と host は小文字、既定の port は付かない、末尾の `/` を全て除く、path が `/` だけなら空）では 6.1 と同じ値になる。根拠は下の【事実】である。実装は `giteaTarget` を再利用し、別の正規化を足さない。
- 葉は、N と `credentials.url` を文字列として比べる。同じ時だけ先へ進む。違う時は `target_not_allowed`（終了 code 4）で失敗とし、どこへも要求を送らない（別の対象への流用の禁止。#99 8 章の否定条件）。
- API の基点は N から作る（`<N>/api/v1`）。`credentials.url` から作らない。
- この照合が、対象の一致を確かめる唯一の所である。Server は対象を見ず、同じ接続元キーと `gitea` の一件を葉へ渡す。
- 帰結: `--url` の表記が違っても、正規化した値が `credentials.url` と同じなら成功する。scheme・host・port・path のどれかが違う `--url` は、葉が起きた上で `target_not_allowed` になる。第 3 版の、Server が `not_registered` を返す形ではない。
- 資格情報は一件なので、同じ接続元キーで 2 つの Gitea の URL の資格情報を同時には持てない。2 つ目の登録の扱い（置換か拒否か）は未決定で、この文書は決めない（ADR 0001 D4）。

【事実】葉の側の正規化（`585d29a` の読取り。`common.ts:13-24` の `normalizeUrl`、`gitea.ts:19-23` の `giteaTarget`）。

- `normalizeUrl` は `new URL` で読めない値、http・https 以外、userinfo、query、fragment を断る。`giteaTarget` は `(u.origin + u.pathname)` から末尾の `/` を全て除く。
- 同じ式を node `v24.16.0` の 1 行で評価した（製品コードも試験も起こしていない。URL の parser の挙動だけを見た）。host の大文字は小文字になる。`:443`（https）・`:80`（http）は消える。既定でない port は残る。末尾の `/` は全て消える。path の大文字は残る。
- #99 6.1 に記述が無い点: `/a/../b` は `/b` になる。`%2F`・`%7E` はそのまま残る。IDN の host は punycode になる。IPv6 は `[::1]:3000` の形になる。中身の無い `?`・`#` だけが付いた URL は断られずに通る。これらを登録の側（#99）が同じに扱うかは、この文書では確かめていない。
- この 2 点（コードの読取りと 1 行の評価）は親の読取りだけが根拠で、独立の照合は取れていない。

【撤回】第 3 版は、ここに次の 3 つを書いていた。#96 の `0a170c1` の Server の側の `targetKey` の読取り、【確定】U-1、【未確定】U-1 の残り（実現の方法）。第 4 版で撤回した（上の【撤回】）。原文は、PR #121 で merge した版の同じ節に在る。#96 の側の修正の範囲は credential-key.md 4.6 が持つ。

旧 U-1 に当たる第 4 版の期待は、次である（Board の指示 `bb-lual6d`）。

- `--url` を #99 6.1 で正規化した値が `credentials.url` と同じなら、表記が違っても成功する。
- 正規化した値の scheme・host・port・path のどれかが違う `--url` は、葉が拒否する。
- Server は URL を正規化しない。その為の公開 I/F も足さない。

### 4.3 実行時の受渡し

【上位の確定】#89 5.9・P-27、#99 7 章。

- Server は、登録済みの時だけ葉を起こし、stdin に 1 行の JSON と改行 1 つを渡す: `{"credentialRef":"gitea","credentials":{…}}`。`credentials` は #99 6.2 の型である。登録済みかは、接続元キーと `gitea` の一件が在るかで決まる。`--url` は見ない（4.2）。
- 未登録・scope の誤りの時、Server は葉を起こさない（`not_registered`・`scope_invalid`・`scope_unbound`）。header `X-Superbash-Project` が無い時は `scope_unbound`、型に合わない時は `scope_invalid` で、セッション単位の scope へ fallback しない（ADR 0001 D2、credential-key.md 1.3・4.6）。
- argv の形は変えない。秘密を argv・env に載せない。`SUPERBASH_CREDENTIAL_ROOT` を葉へ渡さない。background の実行でも同じ JSON を渡す（#89 U-6）。

【提案】葉の側。

- どの起動の形でも（第 5 版。直接起動を含む）、葉は stdin の資格情報だけを使う。現行の `projectToken`（保存の根を読む経路）を、この 2 つの葉から呼ばない。葉は保存先を知らず、読まず、書かない。
- Server から起こされたかの判定は、現行と同じ印（`SUPERBASH_PROJECT_STATE` が env にある事。`gitea.ts:32`）を使う。 第 5 版では、この印を token の出所の選択に使わない（どちらの起動の形でも stdin である）。
- stdin の読取りは、既存の `src/lib/stdin.ts` の `readStdinText`（UTF-8、上限 64 KiB）を再利用する。
- どの起動の形でも、stdin が空・不正・足りない時は、`git credential fill`・環境変数・host の設定・マシンに保存された資格情報へ進まない（第 5 版）。
- Superbash の外で直接起こした時も、葉は同じ stdin の 1 行の JSON を読み、4.4 の同じ手順で確かめる（第 5 版。0.4）。`git credential fill` の経路（3.4 の 2 行目）は無くす。葉は `git` などの子 process を探さず、起こさない。stdin が無い時は `invalid_input`（終了 code 4）で、要求を送らない。

- 葉は `SUPERBASH_PROJECT_STATE` が env にあるか無いかだけを見る。値（`valid`・`missing`・`invalid`）で scope を判定しない。scope の判定は Server が済ませている。第 4 版では、header が無い時（値は `missing`）と型に合わない時（値は `invalid`）に、Server は資格情報を使う葉を起こさない。

【事実】U-2 の照合（`0a170c1` の読取り。実行はしていない。親の読取りと独立照合が一致した）。

- 葉の process を作るのは `Runner::command`（`mcp/exec.rs:268-321`）だけで、同期の実行・background の実行・登録コマンドの起動の全てがここを通る。`SUPERBASH_PROJECT_STATE` は条件なしで常に置かれる（`exec.rs:310`）。値は `missing`・`invalid`・`valid` の 3 つだけである。
- `X-Superbash-Project` が無くセッション単位の scope で動く時も、値は `missing` である。session の ID は葉の env に入らない。これは `0a170c1` の読取りの事実である。第 4 版の契約では、header が無い時に Server は資格情報を使う葉を起こさない（`scope_unbound`）。
- `SUPERBASH_PROJECT` は header が正しい時だけ置かれる（`exec.rs:306-309`）。
- `SUPERBASH_CREDENTIAL_ROOT` は、`with_credential_root` で絶対 path を与えた時だけ置かれる（`exec.rs:312-317`）。`main.rs:61-64` は呼ばない。呼ぶのは試験だけである（`exec_project_env.rs:81`・`:87`、`gitea_scope_e2e.rs:79`、`sandbox_credential_scope.rs:58`）。
- stdin は既定で閉じている（`exec.rs:320`）。`targetBinding` のある葉は、`get` が成功した時だけ `{"credentialRef":…,"credentials":…}` の JSON と改行 1 byte を受ける（`server.rs:344-351`）。`scope_invalid`・`scope_unbound`・`not_registered`・`store_failed` の時、葉は起きない。
- `targetBinding` の無い葉は、scope を見ずに stdin を閉じたまま起こされる。
- wrapper（`585d29a` の `wrapper/run.js:137`、`wrapper/dispatch.mjs:33`）は、この env が無い時に `missing` を入れる。#89 U-4 は、秘密で無い project の env を渡し続ける事を確定している。

【確定】U-2（Sam の第 2 版のレビュー。Board の指示 `bb-qp91h8`。指示が挙げた根拠は、#89 U-4 の既存の秘密で無い env の維持と、`0a170c1` の `Runner::command` が常に置く事である）。

- Server から起こされた事は、既存の `SUPERBASH_PROJECT_STATE` が env にある事で識別する。`missing` を含め、値では判定しない。
- Server から起こされた時に stdin の資格情報が足りない・不正なら、必ず失敗にする（fail closed）。他の認証へ進まない。
- 既存の経路（`git credential fill`）を使うのは、既存の直接起動の CLI だけである。（この 1 行は、第 5 版で本人の判断により置き換えた。0.4）
- 新しい env は足さない。

【未確定】U-2 の残り（未検証）: 上の【事実】は `0a170c1` と `585d29a` の読取りの範囲である。Server・wrapper を通らずに葉を起こす経路が他に無い事、`0a170c1` の後の変更でこの env が残る事は、確かめていない。

【確定】U-3（Sam の第 1 版のレビュー。Board の指示 `bb-3i9vsd`）: Server（MCP）から起こされた時の host の認証への fallback は禁止する。残すのは、既存の直接起動の CLI の経路（`git credential fill`）だけである。この経路は変えず、新しい経路を足さない。

【確定】第 5 版（本人の判断。Board の指示 `bb-apq0vn`・`bb-or5iai`）: 上の U-3 の前半（Server 起動での host の認証への fallback の禁止）は維持する。後半（直接起動の `git credential fill` の経路を残す）は置き換える。直接起動でも、既存の共通の stdin の資格情報だけを使い、`git credential fill`・環境変数・host の設定・マシンに保存された資格情報を使わない。新しい入力・env は足さない。

### 4.4 葉の手順

【提案】Server から起こされた時。第 5 版: 直接起動の時も同じ手順である（0.4、4.3）。引数の検査（3.2。使い方の誤りは終了 code 2）は現行のまま先に行う。#99 付録 A.1 の案を基にした。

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
| header `X-Superbash-Project` が無い（scope を決められない。セッション単位の scope へ fallback しない） | Server | 起きない | `scope_unbound` | — |
| 接続元キーと `gitea` に登録が無い（別の project を含む。別の対象は含まない。下の `target_not_allowed` の行） | Server | 起きない | `not_registered` | — |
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
- どの起動の形でも、`git credential fill`、環境変数、host の設定、マシンに保存された資格情報の token を使わない。子 process（`git`・`gh`・`tea`・`curl` など）を探さず、起こさない（第 5 版）。
- `credentials.url` と違う対象へ token を送らない。redirect を追わない。
- 期限切れ・scope の不足・形式の不正を成功にしない。
- 登録の処理（認可、交換、`put`）を行わない。

### 4.9 再利用する物と変更の範囲

【提案】実装は #112。この文書は変更していない。

| 所 | 扱い |
|---|---|
| 引数の検査、`giteaTarget`、`client`（header・redirect・status・timeout）、`repoCreate`・`releaseCreate` の API と分岐、出力の形、`runLeaf`、`redact`・`addSecret`、`readStdinText` | そのまま再利用する |
| `fetchToken` の Server 起動の枝（`gitea.ts:32`） | `projectToken` の呼出しを、stdin の読取りと 4.4 の 1〜5 に置き換える |
| `fetchToken` の直接起動の枝（`683c3aa` の `gitea.ts:29-34`） | 除く（第 5 版）。`which('git')` と `git credential fill` の起動を無くし、直接起動でも stdin の読取りと 4.4 の 1〜5 を使う |
| `.manifest/toolconfig.json` の 2 つの葉 | `targetBinding`（4.1）を足す。終了 code 4 の説明文を直す。第 5 版: 説明の文から `git credential fill` と「git が無い」を除く（10.4） |
| `tests/publish.test.js:606`、`gitea_scope_e2e.rs` | 期待結果が変わる（#89 7 章）。新しい期待は 5 章 |
| Server が stdin を渡す処理、`get`、キーの決定 | #96 |
| 登録コマンドの保存をやめる事、`credential.ts` の登録の側 | #99 の実装の側。この文書の対象外 |

## 5. 試験条件（T3）

試験コードは #110 が書く。実物の Gitea・実物の token・実際の認可は使わない。

### 5.1 合成の構成

- 合成の Gitea: 既存の `tests/helpers/publish.js` の、要求を記録する合成の server を使う。
- 合成の資格情報 C0: `{"version":1,"url":"<合成の server の URL>","access_token":"<合成の値 A>","refresh_token":"<合成の値 R>","expires_at":"<1 時間後>","scopes":["write:organization","write:repository","write:user"],"scopes_verified":true,"login":"alice"}`。各条件は C0 の一部を変える。
- 葉の単体（5.2・5.3）: 葉を `SUPERBASH_PROJECT_STATE` のある env で起こし、stdin に `{"credentialRef":"gitea","credentials":C}` と改行を渡す。登録の処理は起こさない。
- host の認証の罠: env に `GITEA_TOKEN` などの合成の値 H を置き、合成の `git` が `credential fill` に H を返すようにする。H が合成の Gitea に届けば、fallback が起きている。 第 5 版: 直接起動の条件にも同じ罠を置き、合成の `git` が 1 回も起きない事を見る（GU-28）。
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
| GU-07 | （第 5 版）`SUPERBASH_PROJECT_STATE` の無い env（直接起動）で、C0 を stdin に渡して GU-01・GU-03。同じ env で stdin を渡さない場合 | C0 を渡すと `Authorization: token A` で成功し、結果の形は Server 起動と同じ。stdin が無い時は `invalid_input`（終了 code 4）で要求は 0。合成の `git` は起きず、helper の記録（`cred.log`）は出来ず、H は合成の Gitea に届かない | 4.3、10.5 |
| GU-08 | C0 で、現行の `:503`・`:537`・`:584` と同じ応答（`url` 無し、redirect、asset の失敗） | 現行と同じ結果。redirect の先へ要求が行かない | 4.4 |
| GU-09 | `SUPERBASH_PROJECT_STATE` が `missing` で `SUPERBASH_PROJECT` が無い env で、葉を直接起こし、C0 を stdin に渡して GU-03（合成の条件である。第 4 版では、Server は header が無い時に葉を起こさない。GU-26） | 成功。葉は env の値で scope を判定しない。合成の `git` は起きない | 4.3 |
| GU-28 | （第 5 版）直接起動・Server 起動の全ての条件 | 合成の `git`・`gh`・`tea`・`curl` の起動の記録が 0。helper の記録（`cred.log`）が無い | 4.8、10.5 |
| GU-29 | （第 5 版）PATH に `git` が無い env で、GU-01・GU-03 と GU-07 の成功の条件 | 成功する | 4.3、10.5 |
| GU-30 | （第 5 版。U-13）`isTTY` が真の合成の stream を `readStdinText` に渡す。その error を投げる `readInput` を `stdinCredential` に渡す | `readStdinText` は読まずに error を投げる。`stdinCredential` は `invalid_input` の失敗（終了 code 4）になる。合成の Gitea への要求は 0。入力を待たない | 10.10 |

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

合成の登録済みのレコードを、登録の処理を起こさずに置く方法は、#96 の試験用の口による（この文書は決めない）。対象 t1 は合成の Gitea の正規化した URL、t2 は別の合成の URL である。第 4 版では、レコードは project（接続元キー）と `gitea` に対する一件で、t1 は C0 の `credentials.url` の値である。

| ID | 条件 | 期待する結果 | 節 |
|---|---|---|---|
| GU-20 | project a に `gitea` のレコード C0（`credentials.url` が t1）がある。project a の接続で `--url t1` の `gitea release create` | 葉が起き、合成の Gitea に `Authorization: token A` の要求が届く。成功。葉の env に `SUPERBASH_CREDENTIAL_ROOT` が無く、argv に A が無い | 4.3 |
| GU-21 | レコードが無い project a で `gitea repo create`・`gitea release create` | `not_registered`。葉は起きない。合成の Gitea への要求は 0。H は届かない | 4.7 |
| GU-22 | GU-20 のレコードがある時、project a で `--url t2` | C0 は葉へ渡る（保存キーに対象が無い）。葉が `target_not_allowed`（終了 code 4）で拒否する。t1・t2 のどちらへも要求は 0。A はどの出力にも無い。第 3 版の期待（Server の `not_registered`）は撤回した | 4.2、4.7 |
| GU-23 | GU-20 のレコードがある時、project b の接続で `--url t1` | `not_registered`。葉は起きない | 4.7 |
| GU-24 | GU-20 を background の実行で行う | GU-20 と同じ | 4.3 |
| GU-25 | GU-20 のレコードがある時、(a) project a で `--url` を t1 の表記違い（#99 6.1 で正規化すると t1 と同じ値になる物。host の大文字、既定の port、末尾の `/`。各 1 件）にする。(b) 正規化した値の scheme・host・port・path のどれかが t1 と違う `--url` にする（各 1 件） | (a) 葉が起き、GU-20 と同じレコードを受け取り、成功する。Server は `--url` を正規化しない。(b) 葉が起き、`target_not_allowed`（終了 code 4）で拒否する。どの server への要求も 0（GU-11・GU-22 と同じ）。第 3 版の「`0a170c1` は (a) を満たさない（#96 の未達）」の記述は撤回した | 4.2 |
| GU-26 | header `X-Superbash-Project` が無い接続、型に合わない header の接続（各 1 件）で、`gitea repo create`・`gitea release create`。project a に GU-20 のレコードがある時を含む | header が無い時は `scope_unbound`、型に合わない時は `scope_invalid`。葉は起きない。セッション単位の scope へ fallback しない。合成の Gitea への要求は 0。H は届かない | 4.3、4.7 |
| GU-27 | GU-20 のレコードがある時、同じ header（project a）の別の MCP セッションで GU-20 | GU-20 と同じ。セッションが変わっても同じ資格情報を受け取る（ADR 0001 D2） | 4.2、4.3 |

refresh の条件（#99 付録 A.2 の A-04・A-05・A-06・A-08・A-09）は、U-4 の確定により、この文書の試験条件に入れない。

### 5.5 この試験条件で確かめられない事

- 実物の Gitea で、OAuth の access token が `Authorization: token` で通る事、表の scope で各操作が通る事（#99 Q7・Q9）。
- 中間の版（`v1.23.1`〜`v28.x`）の scope の要件。
- sandbox が無効の時に、葉が保存の根を読めない事（#89 8.4）。

### 5.6 既存の試験との対応（1:1）

`585d29a` の読取りによる。実行はしていない。#96 の `0a170c1` は、`585d29a` から `packages/superbash/tests`・`packages/commands/tests`・gitea の葉・manifest を変えていない（`git diff --stat` が空）。この一覧は親の読取りだけが根拠で、独立の照合は取れていない。

| 既存の試験 | 今の期待 | 直接起動（`SUPERBASH_PROJECT_STATE` 無し） | Server 起動での新しい条件 | 差 |
|---|---|---|---|---|
| `publish.test.js:477` | 本人と organization の repo の作成。token は `git credential fill` | 第 5 版で変わる（10.5） | GU-01、GU-02 | token の出所だけが stdin になる。API と結果の形は同じ |
| `:503` | API が `url` を返さなければ `null` | 第 5 版で変わる（10.5） | GU-08 | 同上 |
| `:512` | 応答の message に混ざった token を伏せる。`--url` 無しは終了 code 2。token の不足は終了 code 4 で API を呼ばない | 第 5 版で変わる（10.5） | GU-16（伏せる）、GU-10（不足・不正は `invalid_input`） | Server 起動では、不足の原因が stdin の不足・不正になる。終了 code 2 の検査は変わらない |
| `:537` | redirect を追わない | 第 5 版で変わる（10.5） | GU-08 | token の出所だけ |
| `:549` | release の作成と asset の添付 | 第 5 版で変わる（10.5） | GU-03 | token の出所だけ |
| `:584` | 添付の失敗の時の結果 | 第 5 版で変わる（10.5） | GU-08 | token の出所だけ |
| `:606` | `SUPERBASH_PROJECT_STATE` がある時は、保存の根の token だけを使う。葉が終了 code 4 で `not_registered`・`scope_unbound`・`scope_invalid` を返す。fallback しない | 当たらない | GU-06・GU-10（fallback しない）、GU-21・GU-23（未登録・別の project）、GU-26（header が無い・型に合わない）、GU-22（別の対象） | 書き換えが要る。葉は保存の根を読まなくなる。3 つの code は Server が返し、葉は起きない。別の対象（GU-22）は、葉が起きて `target_not_allowed` で拒否する（第 4 版） |
| `gitea_scope_e2e.rs:131` | `with_credential_root` で根を渡し、header ごとに葉の結果に `scope_unbound`・`scope_invalid`・`not_registered` が出る。拒否の時は API へ接続しない | 当たらない | GU-21、GU-23、GU-26、#96 の側の試験 | 書き換えが要る。根を葉へ渡さない。code は Server の結果に出る |
| `publish.test.js:654`・`:704`、`gitea_scope_e2e.rs:173` | 登録の側（`gitea credential register`、`register_submit`） | — | — | 対象外（#99 の実装の側） |
| `exec_project_env.rs:54` | `SUPERBASH_PROJECT_STATE` と `SUPERBASH_CREDENTIAL_ROOT` が葉の env に届く | — | — | 対象外（#96 の側）。GU-20 は根が env に無い事を見る |
| `exitcodes.test.js:43`（表は `:20-21`） | 終了 code の説明に挙がる道具が、葉が使う道具（`git`）と合う | — | — | manifest の終了 code 4 の説明文を直す時に当たる。直した文で通るかは #112 で確かめる |
| `publish.test.js:102` | gitea の 2 つの葉（`gitea repo create`・`gitea release create`）の終了 code 4 の説明が、`gh` を含まず `git` を含む | — | — | manifest の終了 code 4 の説明文を直す時に当たる（説明が変わる）。直した文で通るかは #112 で確かめる |
| `spec.test.js:50` | manifest の木と葉の名前の一覧 | — | — | 読んだ `:50-76` は名前・tool・subcommand だけを比べ、`targetBinding` の追加で変わる所は無い。`:77` より後は確かめていない |

上の表に行が無い既存の試験は、回帰として維持する（期待を変えない）。

第 5 版: 「直接起動」の列は、第 4 版まで「変えない（GU-07）」だった。直接起動の期待は第 5 版で変わり、`683c3aa`・`a3b51b2` の行番号での対応は 10.5 の表に書いた。この表の行番号は `585d29a` の物のままである。`exitcodes.test.js`・`publish.test.js:102` の行の扱いも 10.5 を優先する。

新しい条件のうち、既存の試験に対応が無い物: GU-04、GU-05、GU-09、GU-11〜GU-15、GU-17、GU-20、GU-24、GU-25、GU-27。

## 6. 未確定・Sam へ確認する事

| ID | 事 | この文書の案 | 決める所 |
|---|---|---|---|
| U-1 | 【撤回】Server が `--url` から `targetKey` を得る時の正規化の主体（4.2） | 保存キーに対象が無いので、この問いは無くなった。期待は 4.2・GU-25 のとおりである。正規化して同じ URL は成功し、scheme・host・port・path が違えば葉が `target_not_allowed` で拒否する。Server は URL を正規化せず、その為の公開 I/F も足さない | ADR 0001 D3、credential-key.md 4.6（`bb-lual6d`） |
| U-2 | Server から起こされた事を葉が知る印（4.3） | 現行の `SUPERBASH_PROJECT_STATE` の有無を使う。`0a170c1` では Server の全ての起動で常に置かれる（読取り）。【確定】この env がある事で識別し、値では判定しない。Server 起動で stdin が足りなければ必ず失敗。新しい env は足さない。読んだ範囲の外の経路は未検証。第 4 版: header が無い・型に合わない時は、Server が葉を起こさない（4.3、GU-26） | 確定済み（`bb-qp91h8`） |
| U-3 | 直接起動の `git credential fill` の経路（4.3） | 【確定】前半（Server 起動での host の fallback の禁止）は維持する。後半（直接起動の CLI の経路を残す）は、第 5 版で置き換えた。直接起動でも stdin の資格情報だけを使う（0.4） | 確定済み（前半は `bb-3i9vsd`。後半の置換えは本人の判断、`bb-apq0vn`・`bb-or5iai`） |
| U-4 | refresh を行わない事と、その結果（既定で 3600 秒ごとに再登録）（4.6） | 【確定】refresh を新しく作らない。期限切れは `expired` で失敗を明示する | 確定済み（`bb-3i9vsd`） |
| U-5 | scope が足りない時の error の名前（4.7） | 既存の体系（`CredentialErrorCode`、Rust の code、#89 5.10）に該当の名前が無い事を照合した。新しい code は作らず、名前を付けない失敗（終了 code 4）とする。第 1 版の `scope_insufficient` は取り下げた。【確定】既存の終了 code 4 と、scope の名前を入れた秘密を含まない文で示す。新しい code は足さない | 確定済み（`bb-qp91h8`） |
| U-6 | 実機での header・scope の確認（4.4、4.5） | 受入試験で確かめる（#99 Q9 と同じ） | 受入試験 |
| U-7 | 同じ command の再登録の扱い（置換か拒否か）と、異なる command 間の資格情報の共有 | 【未確定】この文書は決めない。共有は足さない | 本人（確認の経路は Sam）。ADR 0001 D4、credential-key.md 5 章 |
| U-8 | 直接起動の token の出所（10.4） | 【確定】案 A。既存の共通の stdin に一本化する。env・host の設定・マシンに保存された資格情報は使わない | 確定済み（本人の判断。`bb-or5iai`） |
| U-9 | helper に置いた token での直接起動が通らなくなる事（10.7） | 【確定】非互換として明示する。利用者への案内の文と時期は、この文書は決めない | 確定済み（`bb-or5iai`）。案内は未確定 |
| U-10 | 直接起動での `credentials` の項目 | 【確定】既存の共通の I/F の全ての項目を必須のままにする。検査は Server 起動と 1 つである | 確定済み（`bb-or5iai`） |
| U-11 | token が得られない時の error の文と、manifest の説明の文 | 【未確定】終了 code 4 は変えない。文は #112 で決める | #112 |
| U-12 | `packages/commands` の他の葉（`github`・`npm`・`macbuild`）への同じ判断の適用 | この文書の対象外。読んでいない。本人の判断は共通の資格情報・接続の設定に当たる（指示の本文） | #106 の ADR 0002（PR #170、`93d3580`。PR は draft で未統合。0.4） |
| U-13 | 直接起動で stdin が端末（TTY）であり、共通の stdin の JSON が渡されない時の扱い | 【確定】終了条件: 入力を待たず、既存の `invalid_input`（終了 code 4）で直ちに失敗する。要求を送らない。Web UI・Token の入力を起こさない。MCP（Server 起動）の stdin の正常の経路は変えない。実コードの照合・実現可否・#110 の対応は 10.10 | 確定済み（`bb-xvdv8p`）。実装は #112、試験は #110 |

## 7. 終了条件との対応

| 終了条件 | 節 | 状態 |
|---|---|---|
| E1（T1）対象コマンドと現在の契約を明記 | 3 章 | 書いた。コードの読取りによる。実行はしていない |
| E2（T2）既存処理再利用、個別保存・host fallback なし、登録処理を含めない | 4 章 | 書いた。U-2〜U-5 は確定（0.1、0.2）。U-1 は第 4 版で撤回し、葉の使用時検証に置き換えた（0.3、4.2） |
| E3（T3）Sam 仕様レビュー承認、固定 SHA を実装・独立テスト担当へ引渡す | 5 章 | 試験条件は書いた。第 2 版（`832f555`）は Sam がレビューした（`bb-qp91h8`）。第 3 版（`cef9506`）は Sam が最終レビューで承認した（`bb-7hhrou`）。固定 SHA は PR と引継ぎ文書に書く |
| E4（T4）ADR 0001 と credential-key.md に合わせた補正（Board の指示 `bb-lual6d`） | 0.3、4.1〜4.3、5.4、6 章、9 章 | 第 4 版で書いた。Sam がレビューで承認した（`f827b20`。Board の指示 `bb-fbkf0n`） |
| E5（T5）直接起動から外部 process とマシン上の情報を除く（Board の指示 `bb-apq0vn`・`bb-or5iai`） | 0.4、4.3、4.8、4.9、5.2、5.6、6 章、9.1、10 章 | 第 5 版で書いた。Sam がレビューで承認した（`2558db1`。Board の指示 `bb-52qabb`） |

## 8. 確認の範囲

- 読んだ物: 2 章の版の、`packages/commands/src/gitea/`、`src/lib/`（`common.ts`・`runtime.ts`・`stdin.ts`・`module.ts`・`errors.ts`・`credentials.ts`）、`.manifest/toolconfig.json` の gitea の部分、`tests/publish.test.js` の gitea の試験、`packages/superbash/tests/gitea_scope_e2e.rs`、`packages/superbash/src/mcp/exec.rs` の該当の所、#89 第 12 版、#99 第 3 版。#89・#99 と試験の読取りの一部は、読取りだけのサブエージェントが行い、親が統合した。
- していない事: build、試験の実行、Actions の起動、実物の Gitea への接続、実物の秘密・認可・公開の操作。`giteaTarget` と #99 6.1 の比較は、コードの読取りと、同じ式の node の 1 行の評価による（4.2）。製品コードと登録の側の実装を起こして比べてはいない。
- 第 2 版で足した読取り: #96 の worktree（`feat/96-credential-manager`、`0a170c1`）の `packages/superbash/src/` の `config.rs`・`mcp/server.rs`・`mcp/exec.rs`・`main.rs`、`585d29a` の `wrapper/run.js`・`wrapper/dispatch.mjs`。U-1・U-2 は、読取りだけのサブエージェントの独立照合 1 件が親の読取りと一致した。URL の正規化と既存の試験の一覧は、独立照合が取れず、親の読取りだけによる。
- 第 3 版で足した事: Sam の判断（`bb-qp91h8`）の反映だけである（0.2）。新しいコードの読取りは足していない。実行は 1 件だけ足した: node v24.16.0 の `new URL` に、4.2 の `giteaTarget` と同じ式（`normalizeUrl` の検査と `(origin + pathname)` の末尾の `/` の除去）を当て、21 件の入力の結果を見た（葉のコード自体は実行していない）。host の大文字は小文字になり、`:443`（https）・`:80`（http）は消え、`:8443` は残り、末尾の `/` は全て消え、path の大文字は残った。`/a/../b` は `/b`、`%2F`・`%7E` はそのまま、IDN の host は punycode、IPv6 は `[::1]:3000` の形、中身の無い `?`・`#` だけの URL は断られずに通り値に `?`・`#` は入らなかった。あわせて見た結果: path の途中の `//` は残る（`/a//b`）。`/a/./b/` は `/a/b` になる。host の末尾の dot は残る（`git.example.com.`）。`https:///` は URL として読めず断られる。#89 の P-2・P-12・U-4 の本文は、第 3 版では読み直していない（番号は指示の本文による）。
- 第 4 版で足した事: ADR 0001 と credential-key.md の読取りによる補正だけである（0.3）。新しいコードの読取り、build、試験の実行、Actions の起動、実物の Gitea への接続はしていない。#96・#112・#110 の branch の今の中身は読んでいない。
- 第 5 版で足した事: `683c3aa`（#112）と `a3b51b2`（#110）の読取りと、git・Gitea の公式の資料 4 件の読取りである。範囲と、していない事・確かめていない事は 10.9 に書く。build、試験の実行、Actions の起動、実物の Gitea への接続はしていない。
- Gitea の公式の資料は、この作業では読んでいない。scope と header の根拠は #99 の記述による。

## 9. #112・#110 への引継ぎ（第 4 版）

第 4 版で、実装（#112）と独立試験（#110）が前提にする期待が変わった。変わった所だけを書く。#112・#110・#96 の branch の今の中身は読んでいない。既に第 3 版の期待で書かれた物が在るかは、確かめていない。 第 5 版で変わった所は 10 章に書く。

### 9.1 実装（#112）

- manifest の 2 つの葉の `targetBinding` は `{"credentialRef": "gitea"}` だけにする。`targetArg` は書かない（4.1）。
- 葉は stdin の `{credentialRef, credentials}` を読み、4.4 の手順で確かめる。stdin の形は第 3 版から変えていない（4.3）。
- `--url` と `credentials.url` の照合は葉が行う。違う時は `target_not_allowed`、終了 code 4 で、どこへも要求を送らない（4.2、4.7）。対象の一致を確かめる所は、ここだけである。
- scope の確認（4.5）、期限の確認（4.6）、失敗の形（4.7）、秘密の非露出（4.8）は第 3 版から変えていない。
- どの起動の形でも、stdin が空・不正なら host の認証へ進まない。直接起動の `git credential fill` の経路は除き、直接起動でも同じ stdin を使う（第 5 版。4.3、10.4）。
- Server の側で `--url` を正規化する処理、その為の公開 I/F は作らない（4.2）。保存と lookup のキー、header が無い時の `scope_unbound` は #96 の範囲である（credential-key.md 4.6）。

### 9.2 独立試験（#110）

| ID | 第 3 版からの差 |
|---|---|
| GU-20 | レコードは、project a と `gitea` に対する一件である。対象 t1 は、キーではなく C0 の `credentials.url` の値である |
| GU-22 | 期待が変わった。Server の `not_registered` ではなく、葉が起きて `target_not_allowed`（終了 code 4）で拒否する |
| GU-25 | (a) は葉の正規化で成功する。(b) は葉が `target_not_allowed` で拒否する。Server の正規化を前提にしない |
| GU-26 | 足した。header が無い時は `scope_unbound`、型に合わない時は `scope_invalid` で、葉は起きない |
| GU-27 | 足した。同じ header の別の MCP セッションで、同じ資格情報を受け取る |

- 5.6 の `publish.test.js:606` と `gitea_scope_e2e.rs:131` の行は、GU-26 と GU-22 の扱いを足した。他の行は変えていない。
- 5.2・5.3 の条件（GU-01〜GU-17）のうち、第 4 版で変えた物は、その行に第 4 版と書いた物だけである。

### 9.3 決めていない事

- 同じ接続元キーと `gitea` への 2 回目の登録の扱い（置換か拒否か）、異なる command 間の資格情報の共有（U-7。ADR 0001 D4）。
- 第 4 版（`f827b20`）は Sam がレビューで承認した（Board の指示 `bb-fbkf0n`）。レビューの原文は読んでおらず、指示の本文だけが根拠である。固定 SHA は PR と引継ぎ文書（`docs/handoff-107-gitea-credential-use.md`）に書く。

## 10. 第 5 版: 直接起動から外部 process とマシン上の情報を除く

Board の指示 `bb-apq0vn`・`bb-or5iai`（送り主 sam-http）による。本人の判断と Sam の指示で決まった事は 10.1 に書く。それを本文へ反映した所は 0.4 の表のとおりである。この章は、根拠の事実、決定、#110 の対応表、非互換を書く。Sam がレビューで承認した（Board の指示 `bb-52qabb` で届いた要約）。製品コード・試験コードは変えていない。

### 10.1 決まっている事（指示の本文だけが根拠）

- 【確定】本人の判断（`bb-apq0vn`）: 葉が内部でコマンドを実行する前提は禁止する。#112（PR #138、`683c3aa`）に残る、直接起動の時の `git credential fill`（`gitea.ts:30`・`:34`）を、外部 process なしにする。
- 【確定】本人の判断（`bb-or5iai`。本人 10:21）: 「マシン上の情報は一切使わない。private registry の情報も、設定上で受付する方式」。共通の資格情報・接続の設定に当てる。
- 【確定】Sam の指示（`bb-or5iai`）: 案 A の既存の共通の stdin の契約に一本化する。直接起動の時も、`git credential fill`・env・host の設定・マシンに保存された credential を使わない。既存の共通の I/F の全ての credential は必須、対象の URL は一致、未登録・不足は拒否である。既存の公開の repo・release の引数と結果は維持する。
- 足さない物: 手で入れる token の新しい入力、新しい env、保存形式、登録の流れの仕様、ADR（共通の決定の記録は #106 の ADR 0002 で、PR #170 に在る。PR は draft で未統合である。0.4）。
- `bb-apq0vn` に在った「既存の明示の token・env・設定が在れば、それを優先する」は、`bb-or5iai` で env・host の設定を使わない事が決まったので、当てない。読んだ範囲に、その様な既存の入力は無かった（10.2）。
- 維持する物: Server 起動の規定（4.2〜4.8）、接続元キー、Server の側の host の認証への fallback の禁止。直接起動そのものは廃止しない。
- 登録（#45・#149）の設計は対象外である。

### 10.2 事実（`683c3aa` の読取りと公式の資料。実行はしていない）

実 source（`git show 683c3aa:<path>` と `git grep` の読取り）。

| 所 | 内容 |
|---|---|
| `packages/commands/src/gitea/lib/gitea.ts:29-34` | `fetchToken`。`:30` が `which('git', ctx.env)` で PATH から `git` を探し、`:33` が env に `GIT_TERMINAL_PROMPT=0`・`GCM_INTERACTIVE=never` を足し、`:34` が `git credential fill` を子 process として起こす |
| `gitea.ts:91`・`:95` | `:91` が env の `SUPERBASH_PROJECT_STATE` の有無を見る。`:95` が `fetchToken` を呼ぶ |
| `packages/commands/src/lib/proc.ts:33-37` | `run` は `node:child_process` の `spawn` で子 process を起こす（shell は通さない） |
| `packages/commands/src/gitea/lib/use.ts:64-105` | `stdinCredential`。stdin の 1 行の JSON を検査し、`{token, scopes}` を返す。子 process を起こさず、保存の根も読まない |
| 明示の token の入力 | `GITEA_TOKEN` の名前は `gitea/lib/credential.ts:25`・`:76`・`:94` に在るが、provider の `resolve` が返す object の key で、葉が process の env から読む所ではない。`packages/commands/src`・`.manifest`・`docs/specs`・`README.md`・`packages/commands/README.md` を `GITEA_TOKEN`・`TOKEN_ENV`・`envToken` などで探した範囲に、直接起動の時に token を env・引数・設定 file から受ける所は見つからなかった |
| `.manifest/toolconfig.json:499`・`:510`・`:565` | 説明の文が「直接起動の時だけ token を git credential fill で引く」と書く |
| 同 `:552`・`:632` | 終了 code 4 の説明が「git が無い・git の credential から token が取れない」を挙げる |
| API の呼出し | manifest の説明（`:510`・`:565`）は「node の fetch から呼ぶ（curl は使わない）」と書く。`gh`・`tea` を起こす所は、上の `git grep` の範囲に見つからなかった |

公式の資料（Web で読んだ。版は固定していない）。

| 資料 | 読んだ内容 |
|---|---|
| git-credential（<https://git-scm.com/docs/git-credential>） | `fill` は、設定 file・設定された credential helper・利用者への prompt を使って資格情報を得る |
| gitcredentials（<https://git-scm.com/docs/gitcredentials>） | credential helper は、git の外の program である。`credential.helper` の設定で指定する |
| git-credential-store（<https://git-scm.com/docs/git-credential-store>） | `store` の helper は、資格情報を平文の file に、1 行に 1 件の URL の形（合成の例: `https://user:pass@git.example.invalid`）で置く。既定の場所は `~/.git-credentials` と `$XDG_CONFIG_HOME/git/credentials` |
| Gitea API Usage（<https://docs.gitea.com/development/api-usage>） | token は `Authorization: token <値>` か `Authorization: Bearer <値>` の header で渡す。client が token を読む env の名前・設定 file の規定は、この資料に無い |

実物の資格情報の値、`~/.git-credentials`、keychain、`git config` の実際の値は読んでいない。上の形式は資料の記述と合成の例だけである。

### 10.3 既存の動作と禁止の関係

| 既存の動作 | 禁止との関係 | 扱い |
|---|---|---|
| Server 起動: stdin の資格情報だけを使う（4.3、4.4） | 衝突しない。子 process を起こさない | 変えない |
| Server 起動: host の認証へ fallback しない（U-3 の前半） | 衝突しない | 変えない |
| API を node の fetch で呼ぶ | 衝突しない | 変えない |
| 公開の引数・結果の形・終了 code の番号 | 衝突しない | 変えない |
| 直接起動: `git credential fill` で token を引く（U-3 の後半、GU-07） | 真に衝突する。`fill` は `git` と、設定された任意の helper を外部 process として起こす。helper が何であるかは host の設定で決まり、葉の内部の処理では代われない（`osxkeychain`・`manager` などは git の外の program である） | 10.4 で置き換えた |
| 直接起動で優先すべき既存の明示の token・env・設定 | 在れば衝突を避けられたが、読んだ範囲に無い（10.2） | 新しい入力は足さない。既存の共通の stdin を使う（10.4） |

真に衝突するのは、直接起動の token の出所の 1 点だけである。

### 10.4 決定（案 A）と、採らなかった案

【確定】直接起動（env に `SUPERBASH_PROJECT_STATE` が無い）の時の token の出所は、Server 起動と同じ stdin の 1 行の JSON `{"credentialRef":"gitea","credentials":{…}}` である（`bb-or5iai`）。

- 検査は Server 起動と同じ 4.4 の手順である（`use.ts` の `stdinCredential` を再利用する）。`credentials` の全ての項目（4.3 の型）が必須で、`credentials.url` と `--url` の一致、scope、期限を確かめる。
- stdin が無い・不正・足りない時は `invalid_input`（終了 code 4）で、要求を送らない。`credentials.url` が `--url` と違う時は `target_not_allowed`（終了 code 4）である。
- `gitea.ts` の `fetchToken`（`:29-`）から、`which('git')` と `git credential fill` の起動を除く。gitea の 2 つの葉は、子 process を 1 つも起こさない。PATH に `git` が無くても動く。
- 葉は、env・host の設定の file・credential helper・keychain・マシンに保存された資格情報を読まない。
- token の出所は、起動の形に依らず stdin の 1 つになる。`SUPERBASH_PROJECT_STATE` の印（U-2）は残すが、token の出所の選択には使わない。
- manifest の説明（`toolconfig.json:499`・`:510`・`:565`）と終了 code 4 の説明（`:552`・`:632`）から、`git credential fill`・「git が無い」を除く（#112 の作業。この文書では直していない）。文は #112 で決める（U-11）。
- 公開の引数・結果の形・終了 code の番号、秘密の非露出（4.8）は変えない。

採らなかった案（`bb-apq0vn` の時の検討の記録）。

| 案 | 直接起動の token の出所 | 採らない理由 |
|---|---|---|
| B | env の `GITEA_TOKEN` | env を使わない事と、新しい env を足さない事が決まった（`bb-or5iai`） |
| C | 葉が `git config` の file と `store` の file を自分で読む | マシン上の情報を使わない事が決まった（`bb-or5iai`） |
| D | 直接起動を廃止する | 指示（`bb-apq0vn`）が、勝手な廃止を禁じている |

### 10.5 #110 の独立試験の更新条件（対応表）

`test/110-gitea-use-adr-0001`（`a3b51b2`）と `683c3aa` の読取りによる。実行はしていない。試験は直していない。行番号は、`gitea-use.test.js`・`exitcodes.test.js` は `a3b51b2`、`publish.test.js` は `683c3aa` の物である。 5.6 の表の `:477`・`:503`・`:512`・`:537`・`:549`・`:584` は、`683c3aa` では `:478`・`:504`・`:513`・`:538`・`:550`・`:585` に在る（試験の名前で対応を取った）。5.6 の `:606` は、`683c3aa` では名前の変わった `:615` の試験に当たると読んだ（同じ試験の後継である事は、履歴では確かめていない）。

| 試験 | 今の期待 | 第 5 版の期待 | 更新 |
|---|---|---|---|
| GU-07（`gitea-use.test.js:242`） | 直接起動は、本物の `git` と偽の helper が返す token を使い、stdin を使わない。`cred.log` が 2 行（毎回 `fill`） | 直接起動で C0 を stdin に渡すと、`Authorization: token A` で成功。stdin が無いと終了 code 4（`invalid_input`）で要求は 0。`cred.log` は出来ない | 書き換え |
| GU-28（新規） | — | 直接起動・Server 起動の全ての条件で、合成の `git`・`gh`・`tea`・`curl` の起動の記録が 0、helper の記録（`cred.log`）が無い | 追加 |
| GU-29（新規） | — | PATH に `git` が無い env で、GU-01・GU-03 と直接起動の成功の条件が通る | 追加 |
| GU-01〜GU-06、GU-08、GU-09、GU-11〜GU-16 | Server 起動で stdin の資格情報を使う。合成の `git` は起きない | 変えない | 無し |
| GU-10・GU-17（`:309`・`:368`） | Server 起動で stdin が無い・不正なら `invalid_input`。罠の H（env の `GITEA_TOKEN` など）は届かない | 変えない | 無し |
| GU-20〜GU-27（`gitea_use_server.rs`） | Server を通す条件。GU-21 の罠の env（`GITEA_TOKEN`・`GITEA_ACCESS_TOKEN`・`GIT_PASSWORD`） | 変えない | 無し |
| `publish.test.js:478` | 直接起動の repo の作成。`git credential fill` に `protocol`・`host` が渡る事を見る | token の出所を stdin にする。`fill` の入力の検査を除く | 書き換え |
| `:504`・`:538`・`:550`・`:585` | API の結果の形・redirect・release・asset（直接起動） | 期待は同じ。準備の token の出所だけを変える | 準備だけ |
| `:513` | helper が token を返さない時（`:532`。`FAKE_CRED_NONE`）は終了 code 4 で、error が「token が取れない」に合い、API を呼ばない | 条件を「stdin が無い」に変える。終了 code 4 で API を呼ばない。error の文の照合は #112 の文に合わせる | 書き換え |
| `:615` の試験の `:660`・`:685` と、`:696` の試験の `:768`（「`git credential fill` を呼ばない」の検査） | Server 起動で helper の記録（`cred.log`）が無い | 変えない | 無し |
| `:615` の試験の末尾（`:687-692`） | 直接起動は、stdin に別の対象・別の token の資格情報を渡しても stdin を読まず、helper の token で成功する。`cred.log` が出来る | 期待が逆になる。stdin を読み、`credentials.url` が `--url` と違うので `target_not_allowed`（終了 code 4）で、要求は増えない。`cred.log` は出来ない | 書き換え |
| `exitcodes.test.js:20-21`（表）と `:3`（注釈） | gitea の 2 つの葉が使う道具は `git` | `[]`（道具を使わない）。終了 code の説明に `git` が出れば落ちる | 書き換え |
| `publish.test.js:102` | 2 つの葉の終了 code 4 の説明が `gh` を含まず、`git` を含む | `gh` も `git` も道具として含まない。今の `/git/` は語の境界を見ないので、検査の式も直す | 書き換え |

上の表に無い既存の試験は、回帰として維持する（5.6 と同じ）。`spec.test.js` への影響は確かめていない。

### 10.6 第 4 版から置き換えた所

| 所 | 第 4 版 | 第 5 版 |
|---|---|---|
| 冒頭の版の行、0.4（新設） | — | 第 5 版の行と、補正の一覧を足した |
| 0.1 の「既存の直接起動の CLI の経路だけを残す」、0.3 の「直接起動の CLI」の行 | `git credential fill` の経路を変えない | 第 5 版で置き換えた事を、その行に書いた |
| 4.3 の葉の側の文、【確定】U-3、6 章の U-3 | 前半（MCP の側の host の fallback の禁止）と後半（直接起動は `git credential fill` だけを残す） | 前半は維持した。後半は本人の判断で置き換え、4.3 に【確定】第 5 版の段を足した |
| 4.8 の否定条件 | Server 起動の時に host の認証を使わない | どの起動の形でも使わない。子 process を起こさない |
| 4.9 の「`fetchToken` の直接起動の枝: 変えない」、9.1 の同じ文 | 変えない | 除く |
| 5.1 の罠 | Server 起動の fallback を見つける | 維持した。直接起動でも合成の `git` が起きない事を見る（GU-28） |
| 5.2 の GU-07 | 直接起動は現行の期待のまま | 直接起動も stdin。GU-28・GU-29 を足した |
| 5.6 の「直接起動」の列 | 変えない（GU-07） | 10.5 の表を指す |
| 6 章、7 章 | U-1〜U-7、E1〜E4 | U-8〜U-13、E5 を足した |
| 3.4・3.5 | 現行の事実 | 変えていない（事実として残し、3.4 に第 5 版の注を 1 行足した） |

### 10.7 従来の使い方との非互換

- git の credential helper（`store`・`osxkeychain`・`manager` など）に置いた token で `gitea repo create`・`gitea release create` を直接起こす使い方は、第 5 版の実装の後は通らなくなる。stdin に資格情報が無いので、終了 code 4 で拒否になる。
- 直接起動を続ける人は、資格情報の 1 行の JSON（4.3 の形。`credentials` の全ての項目）を stdin に渡す必要がある。その JSON を直接起動の人がどう用意するかは、この文書は決めない（新しい入力・保存形式・登録の流れを足さない。10.1）。
- これは本人の判断からの帰結である（10.3）。helper の token を使い続ける形は、子 process かマシン上の情報のどちらかを使うので、残せない。
- Server（MCP）を通す使い方には、非互換は無い。
- 直接起動の利用者が実際に居るか、どの helper を使っているかは、確かめていない。案内の文と時期は決めていない（U-9）。

### 10.8 決めていない事・Sam のレビューで確かめる事

- 第 5 版（`2558db1`）は Sam がレビューで承認した（Board の指示 `bb-52qabb` で届いた要約。承認の対象は、既存の stdin への一本化、helper の禁止、U-13・GU-30、旧い試験の対応表）。閉じられない pipe が stdin の時の扱いは未確定のままである（10.10）。この版は、`integration/80-12-2-gitea-use` 宛の draft PR #171 に在る（merge はしていない）。
- U-11（error の文と manifest の説明の文。#112）。U-12（他の葉への適用。対象外）。U-13（終了条件は確定した。10.10。閉じられない pipe が stdin の時の扱いだけが未確定）。U-9 の案内。
- #106 の ADR 0002 は、`922f6a2` の本文（D1〜D10）を読んだ。PR #170 の固定の版 `93d3580` では、状態の行と見出し（D1〜D10）だけを読んだ。`922f6a2` から `93d3580` の ADR の差（+32 / -33）の中身は読んでいない。第 5 版の向きは、`93d3580` の D1・D2・D3 の見出しと合う。ADR 0002 の対象は npm で、Gitea への適用は指示 `bb-or5iai`・`bb-xvdv8p` による。PR #170 が統合される時に本文が変わるかは確かめていない。
- #112（PR #138）・#110 の branch は、`683c3aa`・`a3b51b2` の読取りだけである。その後に進んでいるかは確かめていない。

### 10.9 確認の範囲（第 5 版）

- 読んだ物: `683c3aa` の `gitea/lib/gitea.ts` の該当の行・`gitea/lib/use.ts`・`gitea/lib/credential.ts`・`lib/proc.ts`・`.manifest/toolconfig.json` の gitea の行、`a3b51b2` の `gitea-use.test.js`（`:40-100`・`:242-266` と試験の名前の一覧）・`exitcodes.test.js:1-60`・`gitea_use_server.rs` の該当の行、`683c3aa` の `publish.test.js:95-110`・`:464-500`（`giteaSetup` を含む）・`:512-536`・`:655-662`・`:683-694`・`:764-790` と試験の名前の一覧、10.2 の公式の資料 4 件、`683c3aa` の `lib/stdin.ts`（全 18 行）・`lib/errors.ts`・`gitea/lib/use.ts:55-110`・`gitea/lib/gitea.ts:25-36`・`:86-97`。
- していない事: build、試験の実行、製品・試験コードの変更、Actions の起動、実物の Gitea への接続、実物の秘密・認可・公開の操作、push、PR の作成。
- 確かめていない事: 直接起動の利用者が実際に居るか・どの helper を使っているか。`publish.test.js` の `:615`・`:696` の試験の、上に挙げた行の他の部分。`giteaSetup` が使う `setup` と合成の `git` の中身。`spec.test.js` への影響。公式の資料の版ごとの差。閉じられない pipe が stdin の時の動き。端末での実際の動き（読取りだけで、実行していない）。

### 10.10 U-13 の終了条件と、実コードの照合（`bb-xvdv8p`）

【確定】終了条件（Sam の指示 `bb-xvdv8p`）:

- 直接起動で stdin が端末（TTY）であり、共通の stdin の JSON が渡されない時、葉は入力を待たない。既存の `invalid_input`（終了 code 4）で直ちに失敗し、要求を送らない。
- この時、Web UI・Token の入力を起こさない。
- MCP（Server 起動）の stdin の正常の経路は変えない。

【事実】実コードの照合（1 箇所。読取りだけで、実行していない）: `packages/commands/src/lib/stdin.ts:8` の `if (stream.isTTY) throw new UsageError(...)`。`readStdinText` は、読み始める前（`:11` の loop の前）にこの行を通る。この file は、`683c3aa`（`origin/feat/112-gitea-use-adr-0001` の head）・`origin/integration/80-12-2-gitea-use`（`1eb6f49`）・`origin/develop`（`0b8ae79`）で同じ内容である。

【事実】既存の code での実現可否（`683c3aa` の読取り）:

| 終了条件 | 既存の code | 可否 |
|---|---|---|
| 端末の stdin を読まず、待たない | `lib/stdin.ts:8` | 既存のままで満たす |
| `invalid_input`・終了 code 4 | `gitea/lib/use.ts:66-70` が、読取りの error を `fail('invalid_input', leaf)` に替える。`use.ts:32-33` の `fail` は `EnvError` を作る。`lib/errors.ts:17-21` の `EnvError` の終了 code は 4 | `stdinCredential` を通る時は、既存のままで満たす |
| 直接起動がこの経路を通る | `gitea/lib/gitea.ts:91-96` の `prepare` は、直接起動では `stdinCredential` を呼ばず、`fetchToken`（`:29-34`）へ進む | 満たさない。#112 で直接起動の枝を除き、`stdinCredential` を呼ぶ変更が要る（4.9） |
| Web UI・Token の入力を起こさない | `packages/commands/src/gitea` の下で、prompt・readline・browser を開く呼出しを探した。一致は `gitea.ts:33` の `GIT_TERMINAL_PROMPT` だけで、これは `fetchToken` と共に除く | 既存のままで満たすと読める |
| MCP の stdin の正常の経路 | stdin が端末でない時は、`stdin.ts:8` を通り過ぎ、`:11` から読む | 変えない。Server が葉へ stdin を渡す方法は、この照合では読んでいない |

新しい error の名前・終了 code・入力は要らない。`lib/stdin.ts` は変えない。要る変更は、#112 の `prepare` の直接起動の枝だけである。

【提案】#110 の対応（`a3b51b2` の読取り。試験は直していない）:

- 既存の `tests/helpers/publish.js:117-123` の `runPublish` は、`input` が無い時に葉の stdin を `ignore` にする。この形では stdin は端末にならない。GU-07（第 5 版）の「stdin を渡さない場合」は、空の stdin での `invalid_input` を見る事になり、端末の条件は通らないと読める。
- 端末の条件は GU-30 として足す。`isTTY` が真の合成の stream を `readStdinText` に渡し、読まずに error になる事を見る。その error を投げる `readInput` を `stdinCredential`（`use.ts:113` で export 済み）に渡し、`invalid_input` の失敗（終了 code 4）になる事と、合成の Gitea への要求が 0 である事を見る。
- 擬似端末を使う結合の試験は足さない（新しい道具を足さない為）。
- 既存の GU-10（空の stdin）と Server 起動の試験は変えない。

【未確定】端末でなく、閉じられない pipe が stdin の時は、`stdin.ts:11` が終わりまで読むので、待ち続ける可能性がある。この場合は、上の終了条件の対象外である。待ちの上限を足すかは決めていない。
