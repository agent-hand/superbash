# OAuth client 設定（Gitea OAuth Application・GitHub App）の供給契約 詳細仕様（草案）

対象: [#149](https://github.com/agent-hand/superbash/issues/149)。第 2 版（草案）、2026-12-31。

- 範囲: Gitea と GitHub の公式の認可に要る application の設定（client の設定）を、誰が持ち、どの経路で登録コマンドへ届け、秘密をどこに出さないか、の契約だけ。
- この文書は仕様案である。製品コード・試験コード・既存の設定は変えていない。試験は実行していない。実際の認可・実 Host・実秘密は使っていない（読取り・移送・配置をしていない）。
- 指示: Board `bb-5iv60u`（送り主 sam-http）。
- 基点: `origin/develop` `0b8ae79`。
- 関連: #88 `oauth-authorization-flow.md`、#89 `credential-interface.md`、図 `credential-sequence.md`、#99 `gitea-credential-registration.md`、#100 `github-credential-registration.md`、#144 `callback-url-supply.md`（PR #146、OPEN。この branch には無い）、ADR 0001。
- ADR は無い。4 章以降は全て【提案】で、Sam のレビューと本人の決定の前に固定しない。
- 第 2 版（Board `bb-5yznrc`、送り主 sam-http の内容レビュー）: 案 A の「他の tool が `client_secret` を読める」は受け入れられないリスクとされ、第一の推しから外した。4 章以降を B（本体が保護して持ち、登録の葉だけへ渡す）の具体化に書き直した。B は未承認である。2.5 を足した。2.1〜2.4・3 章は変えていない。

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

### 2.5 登録専用の経路の実装（B の具体化の根拠。第 2 版で足した）

読んだ ref は `origin/feat/47-registration-with-96`（`17c8370`）である。`develop` へは未統合である。

| 項目 | 現行 | 根拠 |
|---|---|---|
| `begin` の要求を組む所 | `Registry::create` が `{ op: "begin", input, context: start }` を作る。`start` は `registrationId`・`state` と、`Events` に callback URL が在る時だけ `callbackUrl`。注釈は「state と callback URL は `Events` だけから取る」 | `mcp/registration.rs` 701 行からの `create` |
| `resume` の要求を組む所 | `{ op: "resume", event, context }`。`context` は記録が持つ個別の側の値。`start` は、state と callback URL の両方が在る時だけ付く | `mcp/registration.rs` 525 行からの `resume` |
| 登録の経路へ入る条件 | `register_submit` の計画に `credential_ref` が在る時だけ `registry.create` へ進む。無い画面は `run_scoped_stdin` で、成否だけを返す | `mcp/server.rs` 201 行からの `submit`（236 行） |
| 葉の起動と出力 | `run_step` が `run_registration_bounded`（stdin は `job.stdin()`、stdout・stderr の上限つき）で 1 回起こし、`parse_step` で `Step` に直して記録へ反映する。注釈は「出力は返さない」 | `mcp/server.rs` 277 行、`mcp/registration.rs` 343 行 |
| 記録 | `Mutex<HashMap<String, Record>>`。`Record` は `owner`・`scope_id`・`command`・`credential_ref`・`input` などを持つ。同 file に `fs::write`・`File::create`・`OpenOptions` の行は grep で見つからなかった（他の file からの書出しは読んでいない） | `mcp/registration.rs` 455 行（`Record`）、642 行（`records`） |
| tool の process から読めない場所 | `Runner::with_credentials(manager, root)` が `credential_deny` に保存の根を入れ、起動の時に `prefix_for_deny(tool, &extra, &deny)` へ `Vec<PathBuf>` で渡す。注釈は「共通の保存の根は、tool の process からは読めず・書けない」 | `mcp/exec.rs` 247〜254 行（`with_credentials`）、307〜310 行（通常の起動）、351〜354 行（登録の起動。注釈は「登録コマンドからも読めず・書けない」） |
| `--sandbox` が無い時 | `main.rs` は sandbox が無ければ `Runner` をそのまま返す。読取りを拒む仕組みは付かない | `main.rs` 34〜43 行、66〜68 行 |
| 保存の file の mode | 資格情報の file は 0600、dir は 0700 | `credential.rs` 248・342 行 |
| 本体の出力 | grep（`eprintln!`・`println!`・`tracing::`・`log::`・`dbg!`）で見えた本体の出力は、`main.rs` の `eprintln` 5 行、`prepare.rs` の `eprintln` 1 行、`http.rs` の `println` 2 行（待ち受けの address）である。`main.rs` 18・25・77 行は誤りの文を出す行で、その文の出所は読んでいない。登録の stdin を出す行は見ていない。網羅していない | 同 ref の grep |
| 通常の実行で登録の葉を断る code | grep（`is_registration`・`registration_only` など）では見つからなかった。#89 の P-23 は【確定】で、葉の呼出しを断る案は取り下げられている: 通常の入口からは `RegistrationRequest` を stdin に渡さず、登録コマンドは検査に通る要求が stdin に無い時、`context`・`credentials` を出さずに終わる | 同 ref の grep、`credential-interface.md` 678 行（P-23）、353〜358 行（5.4）、608 行（T-48） |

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
| A | 個別コマンドの resolver が、env の指す file から自分で読む。本体は中身を知らない | 在る。Gitea の `client-config.ts`（仮の口）と、葉が本体の env を継ぐ事（2.3） | 本体は無し。GitHub に resolver 1 つと葉の 1 か所。配備の env の追加 | `--sandbox` でも他の tool の process が `client_secret` の file を読める（2.3）。env の名前と file の形が未承認 |
| B | 本体が、tool の process から読めない場所の設定を読み、登録専用の stdin で、対象の登録の葉だけへ渡す。解釈は葉の resolver が行う | 一部が在る。登録専用の stdin を組む所、葉の出力を返さない経路、読取りを拒む path の仕組み（2.5）。設定を読む code と、要求の欄は無い | #89 の型、本体の読込みと受渡し、両方の葉の resolver、試験 | 本体に code が増える。`--sandbox` が無い時は読取りを拒めない（5 章 CB-10） |
| C | 秘密でない項目を manifest（`toolconfig.json`）に書く | manifest を読む経路は在る | `config.rs` の型（`deny_unknown_fields`） | `client_secret` は manifest に置けない（GQ-4）。GitHub は `client_secret` が必須なので、これだけでは成り立たない |
| D | 利用者の資格情報の保存（CredentialManager）に置く | — | — | GQ-4・図 196 行・#99 5.5 が禁じる。採らない |

- 【レビューの判断】Sam の内容レビュー（Board `bb-5yznrc`）: A の「他の tool が `client_secret` を読める」は受け入れられないリスクである。A を第一の推しから外す。
- 【提案】第一の推しは B である。5 章に具体化する。B は未承認である（本人への方針の確認は送られていると指示に在る。返事は受けていない）。
- A は、秘密を置かない合成の fixture の口としてだけ残すか、無くすかの選択になる（8 章 D-10）。

## 5. 【提案】契約（B。未承認）

設定を置く場所・参照の方法・新しい env は決めない（8 章）。下は、それらがどう決まっても変わらない条件である。

### 5.1 保持と解決の区別

| 役 | 誰 | する事 | しない事 |
|---|---|---|---|
| 作る | 配備者（Superbash を起動する人） | provider の側で OAuth Application・GitHub App を登録し、設定を本体の保護する場所へ置く | — |
| 保持・供給 | 本体 | 設定を、tool の process から読めない場所から読み、対象の登録の葉へ、登録専用の stdin だけで渡す | 項目の意味の解釈、必須の検査、認可の URL の組立て、provider への通信、code の交換 |
| 解決 | 個別コマンドの typed resolver（Gitea: `resolveClientConfig(instance)`、GitHub: `resolveAppConfig()`） | 渡された値を自分の型で検査し、instance で引き、`callback_mismatch` などを判定する | file・env から設定を自分で読む事（fixture の口の扱いは D-10） |

- この分け方で、#88 P-CL-1（本体の側が持つ）は「保持」、P-HK-13・V4・#99 Q1・#100 GQ-4（個別の側が解決する）は「解決」に当たる。2.1 の書き方の不一致（M-5）は、この読みで両立する。この読みは作成者の案で、既存の文に書かれてはいない（D-7）。
- 本体は provider に固有の知識と認可の流れを持たない。本体から見た設定は、対象の command ごとの中身を見ない JSON の値である。

### 5.2 契約

| ID | 契約 |
|---|---|
| CB-1（対象 command との結び付け） | 設定の 1 件は、登録の宣言（`register`）が指す登録の葉に結び付く。本体は、登録の記録が持つ `command`（`Record.command`。`register.submit.command` から解決した葉）で引き、その葉を起こす時にだけ、その葉の 1 件を渡す。他の command の件は渡さない。引く key の決め方（`credentialRef` か葉の path か、toolset をどう区別するか）は D-8 |
| CB-2（渡す経路） | 渡すのは、`Registry::create`・`resume` が組む登録専用の要求（`RegistrationRequest`）の中だけである。`run_step` の `run_registration_bounded` の stdin で届く。env・引数・file・manifest では渡さない |
| CB-3（要求の中の位置） | `RegistrationRequest` の最上位に、本体だけが書く欄を 1 つ足す（仮の名前 `clientConfig`。名前は D-9）。`begin` と `resume` の両方に、毎回付ける。`context`（個別の側の値。記録に残り、往復する）と、`start`（`resume` では callback URL が在る時だけ付く）には入れない |
| CB-4（通常の実行からは渡さない） | 通常の実行の入口（`run_scoped_stdin` など）は、この欄を付けない。登録の葉が通常の入口から起こされても、設定は届かず、resolver は「無し」を返す（`client_config_missing`・`app_config_missing`）。利用者・model が stdin に同じ名前の欄を書いても、本体の値にはならない: 登録の要求は本体が組み、画面の値は `input` の下にだけ入る（2.5）。#89 P-23 の【確定】（通常の入口からは `RegistrationRequest` を stdin に渡さない）の上に足す条件である |
| CB-5（中身を見ない） | 本体は、渡す値が JSON の object である事と大きさの上限だけを検査する。項目の名前・必須・URL の形は検査しない。Gitea の instance ごとの件は、まとめて 1 件として葉へ渡し、葉の resolver が instance で引く |
| CB-6（記録に残さない） | 本体は、設定の値を登録の記録（`Record`）・`context`・event に写さない。要求を組む時に付け、起動が終われば持たない。読む時点は D-11 |
| CB-7（葉の出力に出さない） | 葉は、渡された値のうち秘密を、使う前に redactor（`addSecret`）へ登録する。`RegistrationStep` の全ての欄（`context`・`credentials`・`url`・`screen`・`reason`）と stderr に、`client_secret` を入れない。本体は葉の stdout・stderr を道具の結果へ返さない（現行の `run_step` のまま） |
| CB-8（本体の側の検査） | 本体が、provider の知識なしに秘密の文字列を見分けられる形にする: 1 件を「秘密でない部分」と「秘密の部分」に分けて置き、本体は秘密の部分の文字列が葉の `Step` に含まれる時、その `Step` を捨てて `registration_failed` にする。分ける事と形は D-12（しない時は、漏洩の防止は CB-7 の葉の側だけになる） |
| CB-9（他に出さない所） | `client_secret` を次に入れない: manifest（`toolconfig.json`）、利用者の資格情報（`completed` の `credentials`、CredentialManager の保存）、本体の log・誤りの文、道具の結果、`register_status` の応答、env の値、コマンドの引数。誤りの文に、設定の値と path を入れない |
| CB-10（他の tool からの読取り） | 設定の置き場は、`--sandbox` の時、全ての tool の process（登録の葉を含む）から読めない場所にする。仕組みは、資格情報の保存の根と同じ `credential_deny`・`prefix_for_deny` の読取りの拒否を使う。file は 0600、dir は 0700（資格情報の保存と同じ）。`--sandbox` が無い時は、読取りを拒む仕組みが無い（2.5）。これは資格情報の保存の根も同じである。この時に供給を止めるかは D-13 |
| CB-11（資格情報の領域との分離） | 設定を、利用者の資格情報の管理キー（ADR 0001）で引かない。CredentialManager の保存・読出しの I/F を通さない。置き場を資格情報の保存の根の中にするか、隣にして拒否の path を 1 つ足すかは D-3 |
| CB-12（未設定・誤りの時） | 置き場が無い・読めない・JSON でない・大きすぎる・対象の command の件が無い、の時、本体は起動を止めず、欄を付けずに葉を起こす。登録は葉の `failed`（`client_config_missing`・`app_config_missing`）で終わる。推測・既定値・他の置き場への fallback をしない。新しい `reason` は足さない |
| CB-13（provider の分離） | Gitea の件と GitHub の件は、別の command の件である。片方の欠落・誤りが他方の登録を止めない |
| CB-14（callback との一致） | 設定の redirect URI は、`StartContext.callbackUrl` と文字列で一致しなければならない。照合は葉がする（現行の `callback_mismatch`）。本体は、どちらの値も他方から作らず、2 つを比べない（比べるには項目の意味を知る事になる） |

### 5.3 流れ

```mermaid
sequenceDiagram
  participant D as 配備者
  participant S as 本体
  participant L as 登録の葉（resolver）
  participant T as 他の tool の process
  D->>S: 設定を保護する場所へ置く（場所は未決）
  Note over S: register_submit（credentialRef の在る画面）
  S->>S: 記録の command で 1 件を引く（CB-1）
  S->>L: stdin: RegistrationRequest + 本体だけが書く欄（CB-2・3）
  L->>L: resolver が型で検査。秘密を addSecret（CB-7）
  L-->>S: stdout: RegistrationStep（秘密を含まない）
  S->>S: Step を検査し、記録へ反映（CB-8）。出力は返さない
  T--xS: 設定の置き場は読めない（CB-10。--sandbox の時）
  Note over T: 通常の実行の入口からは、欄が付かない（CB-4）
```

## 6. #144（callback URL の供給）との責務の境界

| 事 | #144 | この文書 |
|---|---|---|
| 値 | 本体の外向きの callback URL（1 つ） | provider ごとの client の設定（redirect URI を含む） |
| 本体の関わり | 値の意味を知って使う（state の発行、callback の受取り） | 中身を見ずに保持し、渡す（CB-5） |
| 渡し方 | `Events` から `StartContext.callbackUrl` | 要求の最上位の、本体だけが書く欄（CB-3） |
| 未設定の時 | `callbackUrl` を渡さない。callback 型は失敗 | 欄を付けない。葉が `client_config_missing`・`app_config_missing` |
| 秘密 | 無い | `client_secret` |
| 接点 | 同じ文字列が 2 か所に在る。葉が文字列の一致を検査する（CB-14）。同じにするのは配備者の責務である | |

- #144 は未合意（PR #146、OPEN）である。この文書は #144 の案（`server.json`）を前提にしない。`callbackUrl` を client の設定の欄に混ぜず、client の設定を `StartContext` に混ぜない。
- 2 つの置き場を同じ file にするかは、この文書は決めない（D-3）。

## 7. 受入条件の候補（試験は作っていない）

合意の後に、実装 Issue・独立試験 Issue で使う候補である。既存の G-04〜G-06・G-27・G-30・G-31・G-45・G-53（#99）と重なる物は足さない。

| ID | 条件 | 期待 |
|---|---|---|
| CS-1 | 設定が無い状態で、GitHub・Gitea の `begin` | `failed`（`app_config_missing`・`client_config_missing`）。本体は起動している |
| CS-2 | 合成の設定を置き、登録の経路から `begin` | 葉の stdin に欄が在り、`app_config_missing` にならない |
| CS-3 | 同じ葉を通常の実行の入口から起こす。stdin に同じ名前の欄を書いた場合も含む | 葉へ本体の設定は届かない。結果に `client_secret` が無い |
| CS-4 | Gitea の登録を起こす | 葉の stdin に GitHub の件が無い（逆も同じ） |
| CS-5 | 合成の `client_secret` を置いて登録を最後まで進める | 全ての `RegistrationStep`・stderr・本体の出力・`register_status` の応答・保存された資格情報・葉の env・引数に、その文字列が無い |
| CS-6 | 葉が `Step` に秘密の文字列を入れて返す（合成の悪い葉） | 本体はその `Step` を捨て、`registration_failed`（CB-8 を採る時） |
| CS-7 | `--sandbox` で、他の tool の process と登録の葉が設定の置き場を読もうとする | 読めない |
| CS-8 | 設定の file が、形の誤り・上限超過 | 「無し」の扱い。誤りの文に値と path が無い |
| CS-9 | 片方の provider の件だけを壊す | 他方の登録は影響を受けない |

## 8. 決定が要る事と、未確定

### 8.1 【未決】本人の決定が要る事

| ID | 事項 | 選択肢 | 作成者の推し |
|---|---|---|---|
| D-1 | 供給の構造 | B（本体が保護して持ち、登録の葉だけへ渡す）／A（個別の側が file を読む） | B。Sam のレビューは A のリスクを受け入れられないとした。B は本人の承認の前である |
| D-2 | （第 1 版の「A のリスクを受け入れるか」） | — | Sam のレビューで「受け入れられない」とされた。本人の決定としては D-1 に含める |
| D-3 | 設定を置く場所と、その参照の方法 | 資格情報の保存の根の中（既に読取りを拒む。図 196 行の「資格情報の保存先とは別」との関係の整理が要る）／state の根の側の隣の場所（#88 の旧案 P-CL-2 に近い。拒否の path を 1 つ足す）／他 | 決めていない。新しい path・env を作成者は提案しない |
| D-4 | 1 件の中身の形 | Gitea は現行の配列の項目（`instance`・`client_id`・`redirect_uri`・`client_secret?`）、GitHub は `AppConfig` の項目を、そのまま使う／変える | 決めていない |
| D-5 | provider ごとに別の file か、1 つの file か | 別／1 つ | 決めていない（CB-13 はどちらでも満たせる） |
| D-6 | #144 の値と同じ file に置くか | 同じ／別 | 決めていない |
| D-7 | #88 の P-CL-1 と P-HK-13 を「保持」と「解決」に読み分ける文面の修正（5.1）をするか | する／しない | する（B の時） |
| D-8 | 対象 command と結び付ける key | `register.credentialRef`（#89 の案では toolset の中で重複しない）／葉の path（`register.submit.command`）。どちらも toolset の区別が要る | 決めていない。toolset を配備者がどう指すかは読んでいない |
| D-9 | 要求の欄の名前と、#89 の型の改訂 | `clientConfig`（仮）／他 | 名前に推しは無い。位置は最上位（CB-3） |
| D-10 | Gitea の仮の口（`SUPERBASH_GITEA_OAUTH_CLIENTS_FILE`）の扱い | 無くす／秘密を置かない合成の fixture だけの口として残す | 決めていない |
| D-11 | 本体が設定を読む時点 | 登録の葉を起こす度（差し替えに再起動を要しない）／起動の時（#144 の案と同じ） | 決めていない |
| D-12 | 1 件を「秘密でない部分」と「秘密の部分」に分けて置き、本体が `Step` を検査するか（CB-8） | 分けて検査する／分けず、葉の redactor だけに任せる | 分けて検査する |
| D-13 | `--sandbox` が無い起動で、設定を供給するか | 供給する（資格情報の保存と同じ扱い）／供給しない | 決めていない |

### 8.2 【未確定】

| ID | 事項 |
|---|---|
| U-1 | 配備の手順（file の所有者・mode、launchd の雛形）。雛形の env は `PATH` だけである |
| U-2 | 本体が file の所有者・mode を検査するか |
| U-3 | `client_secret` のローテーションの手順（D-11 に依る） |
| U-4 | GitHub の権限構成の持ち方（#100 GQ-5 の残り）と setup URL の扱い（GQ-6）。この文書は項目の一覧（3 章）に載せるだけで、決めない |
| U-5 | `--sandbox` の読取りの拒否が、macOS と bwrap の両方で、足した path に効くか。profile の文面からの読みで、実行して確かめていない |
| U-6 | 80-08・80-07 の統合 branch には `run_registration_bounded` が無い（2.3）。B は #47 の経路（`17c8370`）が入った後の木を前提にする。統合後の木では確かめていない |
| U-7 | 登録の記録（`Record`）が disk へ書かれるか、本体の出力に stdin が出る所が無いか。2.5 の読みは網羅していない |
| U-8 | 通常の実行の入口から登録の葉を起こす事は断られない（#89 P-23 の【確定】）。CB-4 は、その時に設定が届かない事を足す。`17c8370` の code が P-23・T-48 のとおりに動くかは、実行して確かめていない |

## 9. 承認された時の実装タスクへの対応（実装はしていない）

| 決定 | #46（GitHub） | #45（Gitea） | 本体 |
|---|---|---|---|
| B | 要求の欄から読む `resolveAppConfig` 1 つと、葉 `command/credential/register.ts` がそれを渡す 1 か所、dist の build。`registration.ts` は変えない見込み（`handoff-46` 72 行。未確認） | `client-config.ts` の resolver を、要求の欄から読む形へ。仮の口は D-10 に従う。#102 の helper | #89 の型の改訂（D-9）、設定の読込み、`Registry::create`・`resume` での受渡し、読取りの拒否の path（D-3）、`Step` の検査（D-12）、試験。別の実装 Issue が要る |
| A（採らない時は不要） | file を読む resolver 1 つと葉の 1 か所 | 注釈の修正 | 変更なし |

実秘密の配置と、実際の認可の実証は、どちらの時も別の作業である。

## 10. 終了条件との対応

| 条件 | この文書 |
|---|---|
| T1/E1 | 2 章（根拠・型・file・関数・不足）、3 章（共通と差分）、6 章（#144 との境界） |
| T2/E2 | 4 章（候補）、5 章（保持する者・受渡し・露出の禁止）、8 章（未決の分離）。第 1 版は既存の経路だけで足りる A を第一にしたが、レビューで外れた。B は、既存の登録専用の経路と読取りの拒否の仕組みを使い、無い物（読込みと欄）を 9 章に分けて書いた |
| T3/E3 | PR #150。本人の決定が要る箇所は 8.1。実装への対応は 9 章 |

## 11. 確認の範囲

- 読んだ物: 2 章の表に書いた ref と行。`git show`・`git grep`・worktree の file の読取りだけである。
- していない事: build、試験の実行、実際の認可、実秘密・実際の設定 file の読取り、製品コード・試験コード・既存の仕様書の変更。
- 5 章は提案で、実装して確かめた物は無い。2.5 の行番号は `17c8370` の物で、`develop` には無い。
- #144 の仕様は、worktree `repo/spec-144`（`origin/docs/144-callback-supply-spec`）の文面を読んだ。合意前の草案である。
- #88・#99・#100 の全文は読み直していない。引用した行の前後だけを読んだ。
