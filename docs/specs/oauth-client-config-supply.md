# OAuth client 設定（Gitea OAuth Application・GitHub App）の供給契約 詳細仕様（草案）

対象: [#149](https://github.com/agent-hand/superbash/issues/149)。第 1 版（草案）、2026-12-31。

- 範囲: Gitea と GitHub の公式の認可に要る application の設定（client の設定）を、誰が持ち、どの経路で登録コマンドへ届け、秘密をどこに出さないか、の契約だけ。
- この文書は仕様案である。製品コード・試験コード・既存の設定は変えていない。試験は実行していない。実際の認可・実 Host・実秘密は使っていない（読取り・移送・配置をしていない）。
- 指示: Board `bb-5iv60u`（送り主 sam-http）。
- 基点: `origin/develop` `0b8ae79`。
- 関連: #88 `oauth-authorization-flow.md`、#89 `credential-interface.md`、図 `credential-sequence.md`、#99 `gitea-credential-registration.md`、#100 `github-credential-registration.md`、#144 `callback-url-supply.md`（PR #146、OPEN。この branch には無い）、ADR 0001。
- ADR は無い。4 章以降は全て【提案】で、Sam のレビューと本人の決定の前に固定しない。

## 0. 記述の区分

- 【事実】読んだコード・仕様・引継ぎに在る事。ref と行を添える。
- 【旧決定】既存の仕様・指示が既に決めている事（この文書より前の決定）。言い換えで強めない。
- 【提案】この文書が足した案。未合意。
- 【未決】本人または Sam の決定が要る事。この文書は決めない。
- 【未確定】根拠が足りず、確かめていない事。

## 1. 範囲

- 含む: provider 別の必要項目、保持する者、共通側（Superbash の本体）と個別コマンド（登録の葉）の受渡し、秘密の露出の禁止、#144 との責務の境界、供給方式の候補の比較。
- 含まない: 接続元キー別の利用者の資格情報（ADR 0001）、登録の UI、OAuth の処理そのもの、callback URL の供給（#144）、実際の配備、製品実装、試験コード。
- 決めない: 設定の path・env の名前・file の形（8 章）。

## 2. 現行の事実（T1/E1）

### 2.1 既存の決定

| 出典 | 内容 | 区分 |
|---|---|---|
| #88 P-HK-13（`oauth-authorization-flow.md` 672 行） | 分担。個別の側: provider への HTTP、認可の URL の組立て、**client の情報の解決**、PKCE、code の交換。本体は認可先と交換の通信をしない | 【旧決定】 |
| #88 474・475 行の V3・V4 | client の情報は個別の側が解決する。引き方は個別の command の事で、#88 は決めない（根拠は P-HK-13） | 【旧決定】 |
| #88 P-CL-1〜5（601 行からの 6.8 節。見出しは「【旧案】client の設定の参照」） | P-CL-1: client の設定は本体の側が持つ。1 件は `{client_id, redirect_uri, client_secret?}`。P-CL-2: 置き場は本体の state の根の側。file の案 `<state>/superbash/oauth-clients.json` は「作成者の案」（Q2 は【履歴】）。P-CL-4: 設定の値を、道具の結果・log・葉の process の env に出さない | 旧案（節の見出しが【旧案】） |
| #99 5.5 の【確定】（Q1・Q2。`gitea-credential-registration.md` 257〜263 行、447・448 行） | 設定は instance の単位で個別コマンドの側が持つ。秘密は `client_secret` だけ。標準は public client（PKCE、`S256`）。置き場は決めず、型付きの resolver と合成の fixture を固定する | 【旧決定】 |
| #99 5.5 の【未確定】 | resolver が読む実際の置き場と、設定する人の手順 | 未確定のまま |
| #100 10.1 GQ-4（`github-credential-registration.md` 395 行） | App の slug・`client_id`・callback・権限構成は、provider 個別の既存の設定の経路に置く。`client_secret` の実値は manifest にも資格情報にも保存しない。残る事: 実際の設定の経路は未実証 | 【旧決定】 |
| #100 5.2 の【未確定】 | 設定の置き場と形、`client_secret` を個別コマンドの process へ渡す経路 | 未確定のまま |
| 図 `credential-sequence.md` 196 行 | client の設定の取得経路が無い対象は未登録。個別コマンドが保持する設定知識は、資格情報の保存先とは別 | 【旧決定】 |
| #144 U-5（`callback-url-supply.md` 258 行） | 個別コマンドの client の設定の置き場は個別仕様の事で、#144 は決めない | #144 は未合意 |
| ADR 0001 | 利用者の資格情報の管理キーの決定。client の設定は書いていない（1 章「ここに書いていない設計は、この ADR では決めていない」） | 本人の決定の範囲外 |

【事実】P-CL-1（本体の側が持つ）と、P-HK-13・V4・#99 Q1・GQ-4（個別の側が解決する・持つ）は、持ち主の書き方が違う。P-CL-1 の節は見出しが【旧案】である。どちらを採るかを明示に決めた文は、読んだ範囲に無い（`handoff-46` 54 行も同じ指摘をしている）。

### 2.2 実装（個別コマンドの側）

| 項目 | Gitea | GitHub |
|---|---|---|
| 読んだ ref | `origin/integration/80-08-gitea-registration` `5af6c63`、`origin/feat/45-gitea-registration` `0a0a151`（PR #129 は MERGED） | `origin/feat/46-github-registration` `ee6d8ca`（draft PR #128、OPEN）。worktree `repo/impl-46-appconfig`（`ea1339b`。`ee6d8ca` との差は引継ぎ文書だけ） |
| 型 | `ClientConfig { instance; client_id?; redirect_uri?; client_secret? }`（`src/gitea/lib/registration.ts` 25〜30 行） | `AppConfig { slug?; clientId?; clientSecret?; callbackUrl?; setupUrl?; apiVersion?; permissions? }`（`src/github/lib/registration.ts` 32〜43 行） |
| resolver の型 | `resolveClientConfig(instance)`（instance の URL で引く） | `AppConfigResolver = () => AppConfig \| undefined`（引数は無い。App は 1 つ） |
| 本番の resolver | `src/gitea/lib/client-config.ts` の `clientConfigResolver(env)`。env `SUPERBASH_GITEA_OAUTH_CLIENTS_FILE` が指す絶対 path の JSON file（`[{instance, client_id, redirect_uri, client_secret?}]`、上限 1 MiB）を、引く度に読む。file の冒頭の注釈は「合成の fixture のための仮の口であり、本番の公開 I/F として承認されていない（Board の指示 bb-9v3txg）」と書く | 無い。`src/github/lib/register.ts` の `unsetAppConfig` が常に undefined を返し、葉 `command/credential/register.ts` は `credentialRegister({ addSecret })` だけを渡す。`app-config` の名前の file は無い（`handoff-46` 39 行） |
| 葉での接続 | `command/credential/register.ts` 32 行: `clientConfigResolver(process.env)`。36 行: `client_secret` を `addSecret` へ登録 | 設定を得られず、`begin` は `{"kind":"failed","reason":"app_config_missing"}`（`handoff-46` 124 行の記録。この文書の作成では実行していない） |
| 必須の検査 | `client_id` が無ければ `client_config_missing`。`redirect_uri` が `context.callbackUrl` と違えば `callback_mismatch`（仕様 5.1） | `slug`（`^[A-Za-z0-9][A-Za-z0-9-]*$`）・`clientId`・`clientSecret`・`callbackUrl`（`#` を含まない）が揃わなければ設定なしの扱い（156〜158 行）。`callbackUrl` が `context.callbackUrl` と違えば `callback_mismatch`（222 行） |
| 宛先の URL | 利用者が入れた instance の URL | 設定に入れない。`register.ts` の定数 `GITHUB_ENDPOINTS`（`https://github.com`・`https://api.github.com`） |

【事実】個別コマンドの共通の秘密の伏せ方（`src/lib/secrets.ts`）: 名前が `TOKEN|PASSWORD|PASSWD|SECRET|CREDENTIAL|AUTH` に当たる env の値（8 字以上）を、起動の時に redactor へ登録する。`SUPERBASH_GITEA_OAUTH_CLIENTS_FILE` は名前に `AUTH` を含むので、この規則では path の文字列が伏せる対象になる（正規表現からの読み。実行して確かめていない）。

### 2.3 実装（本体の側）

| 項目 | 現行 | 根拠 |
|---|---|---|
| 起動の引数・本体が読む env | 引数は `--sandbox`・`--host`・`--port`。env は `XDG_STATE_HOME`・`HOME`・`PATH`・`TMPDIR`。client の設定に当たる物は無い | #144 の仕様 2.1 の読取り。`origin/feat/96-credential-manager`（`0a170c1`）の `main.rs` 48・49 行（`XDG_STATE_HOME`・`HOME`）はこの文書でも読んだ。`PATH`・`TMPDIR` は #144 の読取りの引用で、この文書では確かめていない |
| 登録の葉の起動（#47） | `origin/feat/47-registration-with-96`（`17c8370`）の `exec.rs` 337〜369 行 `command_registration`: sandbox の env（`SANDBOX_ENV`）を足し、project の env を付け直し、`CREDENTIAL_ROOT_ENV` を外す。`env_clear` は呼ばない（`env_clear` は `npm.rs` 35 行だけ）。そのため、外した物の他は、本体の process の env を葉が継ぐ（`std::process::Command` の既定） | 同 ref の grep |
| 登録専用 I/F の入力 | `RegistrationRequest`。本体が足す文脈は `StartContext = { registrationId; state; callbackUrl? }` だけで、client の設定を運ぶ欄は無い | `credential-interface.md` 303〜318 行 |
| 80-08 の統合 branch | `5af6c63` の `exec.rs` に `command_registration`・`run_registration_bounded` は無い。`server.rs` の `submit` は `run_scoped_stdin` で画面の値の JSON を渡す | 同 ref の grep（`server.rs` 143・151 行、`exec.rs` 319 行） |
| manifest の型 | `config.rs` の struct は `deny_unknown_fields`（`0a170c1` の 39・84・94・116・127・138 行）。`register` の宣言に key を足すには型の変更が要る | 同 ref |
| sandbox の読取り | `--sandbox` の profile は `(allow default)`・`(deny file-write*)` で、読取りは既定で許す。読取りを拒むのは資格情報の保存の根だけ（`(deny file-read* file-write* (subpath <根>))`。bwrap は権限 000 の tmpfs） | `17c8370` の `sandbox.rs` 196〜226 行、274〜292 行 |
| 常駐の雛形 | `contrib/launchd/io.example.superbash.plist` の env は `PATH` だけ | `origin/develop` |

### 2.4 不足している経路

| # | 不足 | 場所 |
|---|---|---|
| M-1 | GitHub の App の設定を読む本番の resolver | `src/github/lib/register.ts` の `unsetAppConfig`、葉 `src/github/command/credential/register.ts` |
| M-2 | Gitea の resolver の口（env と file の形）の承認 | `src/gitea/lib/client-config.ts`（仮の口） |
| M-3 | 設定する人の手順（どこへ何を書くか） | 文書が無い |
| M-4 | `client_secret` を置く場所の保護の条件（他の tool の process からの読取り） | 決めた文が無い（2.3 の sandbox の行） |
| M-5 | 持ち主の書き方の不一致（P-CL-1 と P-HK-13・Q1・GQ-4） | 2.1 |

本体の共通の設定 I/F で client の設定に使える既存の物は、読んだ範囲に無い。

## 3. provider 別の必要項目

| 項目 | Gitea | GitHub | 秘密か | 根拠 |
|---|---|---|---|---|
| 引く単位 | instance（正規化した URL）ごとに 1 件。複数の instance が在り得る | App 1 つ | — | #99 5.5、`AppConfigResolver` |
| `client_id` | 必須 | 必須 | いいえ | #99 5.5、#100 5.2 |
| redirect URI（callback URL） | 必須（`redirect_uri`）。provider に登録した値 | 必須（`callbackUrl`）。App の登録済みの callback URL のどれかと一致 | いいえ | 同上 |
| `client_secret` | 任意（confidential client の時だけ。標準は public client） | 必須（code の交換・refresh。実装 157 行） | **はい** | #99 Q2、#100 5.2 |
| App の slug | 無い | 必須（インストール URL） | いいえ | #100 5.2 |
| setup URL | 無い | #100 5.2 の表に在る。実装の注釈は「登録の処理では使わない」 | いいえ | #100 5.2、`registration.ts` 37 行 |
| 権限構成 | 無い（scope は登録の途中で選ぶ） | #100 5.2 の表に在る。持ち方は未確定（GQ-5 は宣言だけを信頼しないと決める） | いいえ | #100 5.2・10.1 |
| API の版 | 無い | 実装の型にだけ在る任意の項目（`apiVersion`）。#100 5.2 の表には無い | いいえ | `registration.ts` 39・40 行 |
| 宛先の URL | 設定に無い（利用者の入力） | 設定に無い（固定の定数） | — | 2.2 |

- 共通: `client_id`、redirect URI、`client_secret`。秘密は `client_secret` だけ。redirect URI は、本体が `StartContext.callbackUrl` で渡す値と文字列で一致しなければならない（両方の実装が `callback_mismatch` を返す）。
- 差分: 引く単位（instance ごと・App 1 つ）、`client_secret` の要否、GitHub だけの slug・setup URL・権限構成。

## 4. 供給方式の候補（T2/E2）

| 案 | 内容 | 既存の経路 | 要る変更 | 弱い所 |
|---|---|---|---|---|
| A | 個別コマンドの resolver が、env の指す file から自分で読む。本体は中身を知らない | 在る。Gitea の `client-config.ts`（仮の口）と、葉が本体の env を継ぐ事（2.3） | 本体は無し。GitHub に resolver 1 つと葉の 1 か所。配備の env の追加 | env の名前と file の形が未承認。`--sandbox` でも他の tool の process が file を読める（2.3）。`client_secret` を置くと M-4 が残る |
| B | 本体が state の根の側の file を読み、登録専用 I/F の stdin で登録の葉へ渡す（#88 の旧案 P-CL-1・2 に近い） | 無い。本体に読む code が無く、`StartContext` に欄が無い | #89 の型、本体の実装、両方の葉の resolver、試験 | P-HK-13・Q1・GQ-4 の「個別の側が解決する」と持ち主が変わる。本体が provider ごとの項目（slug など）を運ぶ事になる |
| C | 秘密でない項目を manifest（`toolconfig.json`）に書く | manifest を読む経路は在る | `config.rs` の型（`deny_unknown_fields`） | `client_secret` は manifest に置けない（GQ-4）。GitHub は `client_secret` が必須なので、これだけでは成り立たない。instance ごとの値を toolset の側に書く事になる |
| D | 利用者の資格情報の保存（CredentialManager）に置く | — | — | GQ-4・図 196 行・#99 5.5 が禁じる。採らない |

【提案】第一候補は A の構造（個別の側が typed resolver で読み、本体は運ばない）である。理由は、【旧決定】の P-HK-13・#99 Q1・GQ-4 と合い、実在する経路だけで足り、本体と #89 の型を変えない事である。

ただし A は、`client_secret` の file を sandbox の中の他の tool からも読める点（M-4）を解いていない。これを受け入れられない時は、B（本体が読み、資格情報の根と同じく読取りを拒む場所に置ける）が代わりになる。どちらを採るかは【未決】（8 章 D-1）。

## 5. 【提案】契約

置き場の名前・env の名前・file の形は決めない（8 章）。下は、どの名前になっても変わらない条件である。A を前提に書き、B で変わる所は CC-3 に注記する。

| ID | 契約 |
|---|---|
| CC-1（保持する者） | client の設定を作り、保つのは配備者（Superbash を起動する人）である。provider の側の OAuth Application・GitHub App の登録も配備者が行う。登録コマンドは application を作らない（#99 5.5）。利用者（接続元）は client の設定を持たず、入力もしない |
| CC-2（解決する者） | 登録の葉は、provider ごとの typed resolver（Gitea: `resolveClientConfig(instance)`、GitHub: `resolveAppConfig()`）だけを通して設定を得る。無い時に、token の入力・host の `git credential`・`gh` の認証・env の token へ fallback しない |
| CC-3（本体の関わり） | 本体は client の設定を読まず、運ばず、保存しない。本体が登録の葉へ渡すのは `RegistrationRequest`（`StartContext.callbackUrl` を含む）だけである。（B を採る時は、この行が「本体が起動の時に読み、登録専用 I/F の stdin だけで渡す。通常の実行の入口からは渡さない」に変わる） |
| CC-4（秘密を出さない所） | `client_secret` を次に入れない: manifest（`toolconfig.json`）、利用者の資格情報（`completed` の `credentials`、CredentialManager の保存）、`context`、`RegistrationStep` の全ての欄、stdout・stderr、log、道具の結果、env の値、コマンドの引数。resolver は読んだ `client_secret` を、使う前に redactor（`addSecret`）へ登録する |
| CC-5（env に載せる物） | env で渡すのは置き場の参照（path）だけで、設定の値を env に載せない（P-CL-4 の趣旨を保つ） |
| CC-6（読み方） | 参照が無い・絶対 path でない・読めない・大きすぎる・形が違う・同じ key が 2 件以上、の時は「無し」とする。推測・既定値・他の置き場への fallback をしない。誤りの文に、設定の値と path を入れない |
| CC-7（未設定の時） | 本体の起動は止めない。登録は `failed`（Gitea: `client_config_missing`、GitHub: `app_config_missing`）で終わる。画面の入力へ進まない |
| CC-8（callback との一致） | 設定の redirect URI は、`StartContext.callbackUrl` と文字列で一致しなければならない。違えば `callback_mismatch`。2 つの値（本体の設定と client の設定）を同じにするのは配備者の責務で、どちらも他方から自動で作らない |
| CC-9（資格情報の領域との分離） | client の設定を、資格情報の保存の根（`<state>/superbash/credentials`）の下に置かない。利用者の資格情報の管理キー（ADR 0001）で引かない |
| CC-10（provider の分離） | Gitea の設定と GitHub の設定は、別の resolver が別の型で読む。片方の欠落・誤りが他方の登録を止めない |
| CC-11（読む時点） | resolver は要求の度に読む（Gitea の現行と同じ）。値の差し替えに本体の再起動を要しない。途中の登録（`begin` の後）で設定が変わった時は、`resume` の再照合で `client_config_missing`・`callback_mismatch` になる（#99 G-27・G-31・G-53） |

## 6. #144（callback URL の供給）との責務の境界

| 事 | #144 | この文書 |
|---|---|---|
| 値 | 本体の外向きの callback URL（1 つ） | provider ごとの client の設定（redirect URI を含む） |
| 読む者 | 本体（起動の時） | 個別コマンドの resolver（要求の度） |
| 渡し方 | `Events::new(Some(url))` から `StartContext.callbackUrl` | resolver の戻り値（葉の process の中だけ） |
| 未設定の時 | `callbackUrl` を渡さない。callback 型は失敗 | `client_config_missing`・`app_config_missing` |
| 秘密 | 無い | `client_secret` |
| 接点 | 同じ文字列が 2 か所に在る。葉が文字列の一致を検査する（CC-8）。#144 の U-5 は、2 つ目の置き場をこの文書の側に残している | |

#144 は未合意（PR #146、OPEN）である。この文書は #144 の案（`server.json`）を前提にしない。CC-8 は、`callbackUrl` がどの供給元から来ても成り立つ。

## 7. 受入条件の候補（試験は作っていない）

合意の後に、実装 Issue・独立試験 Issue で使う候補である。既存の G-04〜G-06・G-27・G-30・G-31・G-45・G-53（#99）と重なる物は足さない。

| ID | 条件 | 期待 |
|---|---|---|
| CS-1 | GitHub: 設定の参照が無い状態で `begin` | `failed`（`app_config_missing`）。現行と同じ |
| CS-2 | GitHub: 合成の設定（slug・client_id・client_secret・callback）を置いて `begin` | `app_config_missing` にならない |
| CS-3 | 合成の `client_secret` を置いて登録を最後まで進める | 全ての `RegistrationStep`・stderr・本体の log・保存された資格情報に、その文字列が無い |
| CS-4 | 設定の file が、形の誤り・重複・上限超過 | 「無し」の扱い。誤りの文に値と path が無い |
| CS-5 | Gitea の設定だけを壊す | GitHub の登録は影響を受けない（逆も同じ） |
| CS-6 | 通常の実行の入口から同じ葉を呼ぶ | `client_secret` が結果に出ない |

## 8. 決定が要る事と、未確定

### 8.1 【未決】本人の決定が要る事

| ID | 事項 | 選択肢 | 作成者の推し |
|---|---|---|---|
| D-1 | 供給の構造 | A（個別の側が file を読む。本体は変えない）／B（本体が読み、登録専用 I/F で渡す） | A。ただし M-4 の受入れが条件 |
| D-2 | `client_secret` の file を、sandbox の中の他の tool が読める事を受け入れるか | 受け入れる（配備者が file の mode で守る）／受け入れない（B、または読取りを拒む path を sandbox に足す別の変更） | 決めていない |
| D-3 | 置き場の参照の方法と名前 | Gitea の仮の口 `SUPERBASH_GITEA_OAUTH_CLIENTS_FILE` を正式にする／別の名前／env を使わず固定の path | 決めていない。新しい名前を作成者は提案しない |
| D-4 | file の形 | Gitea は現行の配列 `[{instance, client_id, redirect_uri, client_secret?}]` を正式にする／変える。GitHub は `AppConfig` の項目の object | 決めていない |
| D-5 | provider ごとに別の file か、1 つの file か | 別／1 つ | 決めていない（CC-10 はどちらでも満たせる） |
| D-6 | GitHub の `client_secret` を、秘密でない項目と同じ file に置くか | 同じ／分ける | 決めていない |
| D-7 | #88 の P-CL-1（旧案。本体の側が持つ）を取り下げ、P-HK-13・Q1・GQ-4 に揃える文面の修正をするか | する（A の時）／P-CL-1 を生かす（B の時） | D-1 に従う |

### 8.2 【未確定】

| ID | 事項 |
|---|---|
| U-1 | 配備の手順（launchd の plist へ env を足す、file の所有者・mode）。雛形の env は `PATH` だけである |
| U-2 | file の所有者・mode を resolver が検査するか |
| U-3 | `client_secret` のローテーションの手順。CC-11 の「再起動を要しない」は Gitea の現行の読み方からの読みで、実証していない |
| U-4 | GitHub の権限構成の持ち方（#100 GQ-5 の残り）と setup URL の扱い（GQ-6）。この文書は項目の一覧（3 章）に載せるだけで、決めない |
| U-5 | `--sandbox` で他の tool の process が実際に file を読めるか。profile の文面からの読みで、実行して確かめていない |
| U-6 | 80-08・80-07 の統合 branch で、登録の葉がどの起動の経路（`run_scoped_stdin` か #47 の `command_registration`）で起こされるかは統合の進みで変わる。A はどちらでも env の継承に依るが、統合後の木では確かめていない |

## 9. 承認された時の実装タスクへの対応（実装はしていない）

| 決定 | #46（GitHub） | #45（Gitea） | 本体 |
|---|---|---|---|
| A | D-3・D-4 の決定どおりの resolver 1 つと、葉 `command/credential/register.ts` が `resolveAppConfig` を渡す 1 か所、dist の build。`registration.ts` は変えない見込み（`handoff-46` 72 行。未確認） | `client-config.ts` の注釈（仮の口）を、決定に合わせて直す。名前・形が変われば resolver と #102 の helper | 変更なし |
| B | resolver を stdin の値から読む形へ | 同左 | #89 の型の改訂、読込み、登録専用 I/F への受渡し、試験 |

実秘密の配置と、実際の認可の実証は、どちらの時も別の作業である。

## 10. 終了条件との対応

| 条件 | この文書 |
|---|---|
| T1/E1 | 2 章（根拠・型・file・関数・不足）、3 章（共通と差分）、6 章（#144 との境界） |
| T2/E2 | 4 章（候補。既存の経路を第一候補）、5 章（保持する者・受渡し・露出の禁止）、8 章（未決の分離） |
| T3/E3 | この PR。本人の決定が要る箇所は 8.1。実装への対応は 9 章 |

## 11. 確認の範囲

- 読んだ物: 2 章の表に書いた ref と行。`git show`・`git grep`・worktree の file の読取りだけである。
- していない事: build、試験の実行、実際の認可、実秘密・実際の設定 file の読取り、製品コード・試験コード・既存の仕様書の変更。
- #144 の仕様は、worktree `repo/spec-144`（`origin/docs/144-callback-supply-spec`）の文面を読んだ。合意前の草案である。
- #88・#99・#100 の全文は読み直していない。引用した行の前後だけを読んだ。
