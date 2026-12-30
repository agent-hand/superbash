# 共通 OAuth 認可フロー 詳細仕様書

- 状態: 草案・第 2 版（承認済みでは無い。PR #91 の Sam のレビュー [issuecomment-8224497350](https://github.com/agent-hand/superbash/pull/91#issuecomment-8224497350) を反映した。直した所は 2.5。5 章以降は全て作成者の提案）
- Issue: [#88](https://github.com/agent-hand/superbash/issues/88)（一覧 #80 の項目 5。実装は #50）
- 基点: `develop` の `e4c2e3f`（この文書の「現行」は、branch `docs/88-oauth-spec` の worktree でコードを読んだ結果）
- この文書は仕様書だけで、コード・テスト・配備の変更を含まない。
- #50 の実装は、この文書を Sam が承認した後だけ行う。

## 0. 記述の区分

#81 の仕様書 `docs/specs/credential-register-tool.md` と同じ区分を使う。区分の無い文は説明で、要件では無い。

| 区分 | 意味 | 実装・テストの条件にできるか |
|---|---|---|
| 【合意】 | #88 の本文が「本人指示」「本人訂正」「確認済み」と書いている内容（2.1 の G 番号）、および PR #91 の Sam のレビューが本人の指示・否定として書いている内容（2.5 の G5・G6）。 | できる |
| 【Issue 記録】 | 既存の Issue の本文にはあるが、本人の直接の合意を確認できていない内容（2.2 の I 番号）。未確定。 | できない |
| 【現行】 | 基点のコードがそうなっている、という事実。確定を意味しない。 | できない |
| 【提案】 | 作成者の案。未承認。 | Sam の承認の後だけ |

## 1. 対象範囲

### 1.1 対象

共通 OAuth 認可フローについて、どこに・何を・どの順に入れるかを決める（#88 の S01〜S04）。

### 1.2 対象外（#88 の本文による）

- 個別 provider の実装、実認可、鍵、本番の配備
- 個別の GitHub App 認証（#46）。共通機能の構成要件にも終了条件にもしない。
- コードとテストコードの実装（#50）
- 接続の認証。共通 OAuth に混ぜない（2.1 の G3）。

## 2. 根拠

作成者は、本人の会話の原文を見ていない。2.1 は #88 の本文（Sam が書いた物）の引用である。

### 2.1 本人の合意（#88 の本文の記載）

| 番号 | 日時（JST） | 内容（#88 の本文の記載） |
|---|---|---|
| G1 | 2026-12-25 22:52〜22:54 | 標準 OAuth の開始を Superbash 共通側で扱う方向は確認済み。 |
| G2 | 2026-12-25 22:52〜22:54 | 公式認可画面を利用する方向は確認済み。 |
| G3 | 2026-12-30 23:30（本人訂正。旧記載に優先） | 資格情報の配置をコマンド責務としない。接続元毎（明示された project 共有を含む）の資格情報管理・配置・取得は共通側の責務。コマンド側は必要な資格情報を宣言し、共通側から渡された資格情報を利用する。具体的な保管先・識別・共有・受渡し I/F は対応する仕様で確定し、共通 OAuth に接続認証を混ぜない。 |
| G4 | 2026-12-30 23:17（本人指示） | #88 は、どこにどう何を入れるかを決める仕様作成の Issue で、Sam がレビューする。 |

#88 の本文が、合意で無いと書いている物: token 交換を含む具体 I/F、callback の経路、処理単位。これらは #88 で仕様化する対象で、新規仕様を本人合意として扱わない。

G1・G2 は「方向」の確認である。具体形は含まない。

### 2.2 既存の Issue 記録（未確定。本人の合意として扱わない）

| 番号 | 所在 | 記載の内容 |
|---|---|---|
| I1 | #50 の本文「責務」 | 認可方式を manifest で宣言する。Superbash 側で標準認可コードフローの開始、callback、state/PKCE 検証、token 交換、期限/取消/結果の扱いを完結させる。 |
| I2 | #50 の本文「責務」 | コマンドに `beginRegistration` 等の独自開始メソッドを要求しない。 |
| I3 | #50 の本文「責務」 | client 設定・秘密はサーバー側の管理済み参照で、manifest に実値を入れない。 |
| I4 | #50 の本文「責務」 | GitHub App の公式インストール／repo 選択ページへの遷移も宣言的に扱う。provider 固有の認可情報検証/配置は、対象 module の register へ委譲する。 |
| I5 | #50 の本文「タスク」 | 親の共通 manifest の authorization 型を入力に、接続と対象を固定した短命認可要求・URL を生成する。許可済み HTTPS 先・redirect URI を検証する。 |
| I6 | #50 の本文「タスク」 | callback、state/PKCE、code 交換、credential 値の安全な受渡しを一箇所に集約し、#47 の固定登録入口に引き渡す。モデル/チャット/log へ返さない。 |
| I7 | #50 の本文「タスク」 | 合成 OAuth server で成功、取消、期限、state 不一致、別接続、redirect 不正を検証する。App 側は #48、URL Mode は別子。 |
| I8 | #81 の仕様書 2.2 の I4（#43・#47 の本文） | 宣言の方式は `form` と `authorization` の 2 つ。具体型は GO で固定する。 |

#50 の本文は、自分の責務・方式を「旧案」とし、具体的な処理の配置・I/F、token 交換等の責務範囲は #88 で確定する、承認されていない記述を実装条件にしない、と書いている。

### 2.3 #81 の仕様書との関係

- `docs/specs/credential-register-tool.md` の冒頭の状態の行は「草案・第 3 版…承認済みでは無い」のままである（1 章より前の 3 行目）。承認は PR #86 のコメントで行われた、と `docs/handoff.md` の #81 の節が記録している。文書の中の表記は直っていない。
- #81 の仕様書の【合意】R1 は「コマンド側が manifest と、登録・配置・実行の専用メソッドを持つ」（2026-12-25 21:18）。この文書の G3（2026-12-30 23:30）は「資格情報の配置をコマンド責務としない」で、「旧記載に優先」と書かれている。配置の責務について 2 つは一致しない。この文書は G3 を採る。#81 の仕様書の側をどう直すかは、この文書の対象では無い（4 章の D6）。

### 2.4 ADR

repo の中に ADR という名前の文書は無い（git の管理下の file の名前を `adr` で探して 0 件）。

### 2.5 PR #91 の Sam のレビューの記載（第 2 版で足した根拠）

出所は、PR #91 の Sam のレビュー（issuecomment-8224497350）と、Sam が作った #89 の図 `docs/specs/credential-sequence.md` である。図の commit は、レビューが `1cce9999094967d9d61832920d62aa514c2bc46f` を、指示 `bb-a5y9ne` が最新として `397b612344d9ab92693f4317960cc4ca6b25065a`（branch `docs/89-credential-interface-spec`）を挙げる。作成者が読んだのは後者だけである。作成者は本人の会話の原文を見ていない。

| 番号 | 扱い | 内容（レビューと図の記載） |
|---|---|---|
| G5 | 【合意】（レビューの記載） | 本人 2026-12-30 23:42「register_commond がトリガー」。登録の起点は `register_command`（現行のコードでは `register_tool` の名前）。 |
| G6 | 【合意】（レビューの記載） | app-only の visibility の metadata の指定は、本人が 2026-12-30 に否定済み。`visibility: ["app"]` を契約・要件にしない。UI から呼ばれる処理と、MCP の公開・可視性の制御を混同しない。 |
| S1 | Sam の設計（#89 のレビューの対象。本人の合意では無い） | 共通側の資格情報の管理の入口は `CredentialManager.put(scopeId, credentialRef, targetKey, values)`。手入力の登録と OAuth の取得の結果は同じ入口へ渡る。`scopeId` は、header `X-Superbash-Project` があれば project の単位、無ければ Superbash が発行した MCP の session ID の単位。 |
| S2 | Sam のレビューの指示 | callback の URI は、client の設定に登録した `redirect_uri` として持ち、開始と交換で同じ値を使う。待ち受けの host から外向きの URL を推測しない。client の設定は本体の既存の state の根の側の明示の参照で、実値を manifest に置かない。開始の前の検査は、構文・必須の設定・一致まで（到達の実測は配備ごと。指示 `bb-a5y9ne`）。 |
| S3 | Sam のレビューの指示 | 600 秒・64 件・30 秒などは内部の技術上の候補で、本人の合意として扱わない。固定値・新しい上限を利用者の I/F の要件として増やさない。合成の試験は、短くできる・注入できる時間で行う。 |

第 2 版で直した所:

1. 起点と順序: `register_command` → 共通 App → `authorize_start`・`authorize_result` の順を書いた（5.5、7.2、7.4、T-01）。引渡しの先を #89 の `put` にした（6.7）。header の無い接続を一律に `scope_unbound` で断る案を撤回し、session の単位にした。型に合わない header は断る（6.2、6.3、6.9、T-07・T-08）。
2. `visibility: ["app"]` を要件から外した（5.4、5.5、6.2、6.3、T-18）。
3. `redirect_uri` を client の設定の明示の値にした。待ち受けからの推測を止めた（6.5 の P-CB-6、6.8、6.9、T-15・T-23、9 章の Q3）。
4. 600 秒・64 件・30 秒・64 KiB を要件から外した。記録の数の上限と `busy` を削った（6.4、6.6、6.9、T-04・T-15・T-22、9 章の Q6）。
5. 手入力と OAuth の結果が同じ管理の入口へ入る事を書いた（6.7、7.3）。

## 3. 現行の実装

この章は全て【現行】で、仕様の確定では無い。path は repo の root から。

### 3.1 OAuth に当たる物は無い

`oauth`・`pkce`・`code_verifier`・`redirect_uri`・`authorization_code`・`client_id`・`ui/open-link`・`elicitation` を、大文字小文字を区別せずに git の管理下の全 file で探した（`packages/superbash/mcp-app/vendor` と `docs/handoff*.md` を除く）。`oauth` が `docs/specs/credential-register-tool.md` に出るだけで、他の語は 0 件である。認可の開始、callback、token 交換のコードは無い。

### 3.2 manifest の宣言

- 供給側の宣言は `<toolset>/.manifest/toolconfig.json`。型は `toolconfig.schema.json` と `packages/superbash/src/config.rs`。
- credential に関わる宣言は、command の要素の `register`（`RegisterDef`）だけである。項目は `available`、`unavailable_reason`、`screen { title, description, fields[] }`、`submit { command, args }`。欄の型は `text` と `password`。
- `RegisterDef`・`SubmitDef`・`ScreenDef`・`FieldDef` は `deny_unknown_fields` を持つ。宣言に知らない key を足すと、読込みが誤りになる。
- 認可方式・認可先・client・scope・redirect を表す項目は、schema にも型にも無い。
- 実例は `packages/commands/.manifest/toolconfig.json` の Gitea の 1 件（欄は `url` と `token`、`submit.command` は `gitea credential register`）。個別 command の内容で、共通の仕様では無い。
- commands の側の型 `CredentialManifest`（`packages/commands/src/lib/credentials.ts`）は `{ command, version: 1, form?: { fields } }` で、外部認可の項目は無い。`CredentialStatus.state` に `expired`、error code に `expired` はある。

### 3.3 MCP の道具と capability

- 公開する道具は固定の 4 つ: `superbash-command`、`tools_list`、`register_tool`、`register_submit`（`packages/superbash/src/mcp/server.rs` の `list_tools`）。
- server の capability は `enable_tools()` と `enable_resources()` だけである（`server.rs` の 2 か所）。
- server から client への要求（elicitation など）を出すコードは無い（3.1 の `elicitation` が 0 件）。
- 依存の `rmcp` 3.11.0 は、URL の elicitation の型を持つ（`UrlElicitationCapability`、`ElicitationMode::Url`、`ElicitRequestParams::UrlElicitationParams`）。superbash が有効にしている `rmcp` の feature は `server` と `transport-streamable-http-server`。
- `register_submit` は、引数 `uri` と `values` を `apps::plan_submit` で検査し、宣言の `submit.command` の葉を起動して、`values` を 1 行の JSON で stdin だけへ渡す。結果は `ok`・`exit_code`・`timed_out`。葉の出力は返さない（詳細は #81 の仕様書 3.3）。

### 3.4 HTTP の接続

- 待ち受けは Streamable HTTP で、endpoint は `/mcp` の 1 つ（`packages/superbash/src/mcp/http.rs`）。router は `axum::Router::new().route_service(ENDPOINT, service)` で、他の route は無い。callback を受ける path は無い。
- 既定の待ち受けは `127.0.0.1:7391`（`cli.rs`）。`--host` に CIDR を渡すと、その範囲の自 host の address で待ち受け、TCP の peer の address が範囲に入る要求だけを通す。転送 header は見ない。
- Host と Origin の確かめは `rmcp` の設定で行う。許す Origin は `http://localhost:*`・`http://127.0.0.1:*`・`http://[::1]:*` と、待ち受けの host。
- 認証は無い（`http.rs` の冒頭の注記「認証は仕様に無いので足さない」）。TLS の処理は読んだ範囲に無い。
- 接続単位の時、接続 URL の `repo` を session に固定し、別の指定の要求を拒否する（`server.rs`）。
- project 名は header `x-superbash-project` で要求ごとに読み、session には覚えない（#81 の仕様書 3.4）。

### 3.5 MCP App（画面）

- 共通 App の URI は `ui://superbash/register`。HTML は本体が宣言から作る（`apps.rs` の `screen_html`）。
- 画面の CSP は `default-src 'none'`、`form-action 'none'`、`base-uri 'none'`（`script-src` と `style-src` は `'unsafe-inline'`）。`connect-src` の指定は無いので、画面の中から外部へ通信できない。
- `packages/superbash/mcp-app/register.js` が App の SDK で呼ぶ物は、`readServerResource`、`callServerTool`、`addEventListener("toolresult")`、`connect` の 4 つである。外部の URL を開く呼出しは無い。
- 同梱の SDK（`@modelcontextprotocol/ext-apps` 2.2.0。`mcp-app/vendor/`）の中には、`openLink` が 4 か所、`ui/open-link` が 3 か所ある。superbash は使っていない。

### 3.6 command の実行と資格情報

- 本体は葉の process へ env で渡す: `SUPERBASH_PROJECT_STATE`、`SUPERBASH_PROJECT`（正しい値の時だけ）、`SUPERBASH_CREDENTIAL_ROOT`（`packages/superbash/src/mcp/exec.rs`）。継いだ同名の env は消してから設定する。
- 保存の根は server の環境から決める: `$XDG_STATE_HOME`（絶対 path の時だけ）、無ければ `$HOME/.local/state`、その下の `superbash/credentials`。
- scope の directory は `<根>/<sha256("project:<名前>") の hex の先頭 32 文字>`。command ごとの directory はその下。本体と commands の `credentials.ts` が同じ算出を持つ。
- 資格情報の保存（配置）と、実行時の取り出し（`resolve`）は、葉の process の中の `CredentialCore` と `CredentialProvider` が行う。本体は directory を作り、env を渡すだけである。
- `--sandbox` の時、tool の宣言 `sandbox.network` が偽なら、葉の process は外部へ通信できない（macOS は `(deny network*)`、Linux は `--unshare-net`。unix socket は許す）。scope の directory は書込みの許可に足される。

### 3.7 依存

- `packages/superbash/Cargo.toml` の直接の依存は `sha2`・`anyhow`・`clap`・`libc`・`rmcp`・`axum`（`http1`・`tokio`）・`serde`・`serde_json`・`tar`・`tokio`。HTTP の client、乱数、base64 の crate は直接の依存に無い。
- `Cargo.lock` には `reqwest` 0.13.5、`rand` 0.10.4、`base64` 0.23.1、`url` 2.5.9 の記載がある。`reqwest` を依存に書いている package は `rmcp` だけである。
- commands の側で HTTP を使う所は、`src/macbuild/lib/upload.ts`（`http.createServer`）と `src/gitea/lib/gitea.ts`（`fetch`）である。どちらも個別 command の処理で、共通の lib（`src/lib`）には無い。

## 4. 現行・合意と #50 の旧案の照合

| 番号 | #50 の旧案（2.2） | 現行（3 章） | 合意との関係 |
|---|---|---|---|
| D1 | 認可方式を manifest で宣言する（I1・I8）。 | 宣言は `register` の手入力の欄だけ。認可の項目は無く、未知の key は拒否される（3.2）。 | 宣言の具体形は合意に無い。G3 は「コマンド側は必要な資格情報を宣言する」まで。 |
| D2 | Superbash 側で開始する（I1・I2）。 | 開始の道具も処理も無い（3.1・3.3）。 | G1（方向）と合う。入口の具体形は合意に無い。 |
| D3 | 公式の認可ページへ遷移する（I4）。 | 画面は外部の URL を開かない。CSP は外部への通信を許さない。server は elicitation を使わない（3.3・3.5）。 | G2（方向）と合う。利用者の browser を開く手段は合意に無い。 |
| D4 | callback を Superbash 側で受ける（I1・I6）。 | HTTP の route は `/mcp` だけ。待ち受けは既定で loopback、TLS の処理は無い（3.4）。 | callback の経路は合意に無い（#88 の本文）。 |
| D5 | state/PKCE の検証、token 交換を Superbash 側で行う（I1・I6）。 | 無い。本体の直接の依存に HTTP の client は無い（3.7）。葉の process は sandbox で通信を絞られる事がある（3.6）。 | token 交換の配置は合意に無い（#88 の本文）。 |
| D6 | provider 固有の認可情報の検証/配置は、対象 module の register へ委譲する（I4）。結果を #47 の固定登録入口に引き渡す（I6）。 | 配置は葉の process の中の `CredentialProvider.register` が行う（3.6）。 | G3 は「資格情報の配置をコマンド責務としない」「管理・配置・取得は共通側の責務」。I4 の「配置を register へ委譲」と現行は、G3 と一致しない。#81 の仕様書の R1・S-04 とも一致しない（2.3）。 |
| D7 | client 設定・秘密はサーバー側の管理済み参照（I3）。 | client の設定を持つ場所は無い。 | 合意に無い。 |
| D8 | 接続と対象を固定した短命の認可要求（I5）。別接続を拒否する（I7）。 | 接続の識別は、URL の `repo`（session に固定）と、要求ごとの project header。認証は無く、project 名の詐称は防がない（3.4、#81 の仕様書 3.4）。 | G3 は「接続元毎（明示された project 共有を含む）」。識別の具体形は「対応する仕様で確定」で、この文書の合意に無い。G3 は、共通 OAuth に接続認証を混ぜない、とも書く。 |
| D9 | 期限/取消/結果の扱い（I1）。 | `register_submit` の結果は成否と終了 code だけ。状態 `expired` は commands の型にあるが、期限の条件の値は無い（3.2・3.3）。 | 合意に無い。 |
| D10 | 合成 OAuth server で検証する（I7）。 | 合成の OAuth server の fixture は無い（3.1）。 | #88 の E04 が、独立した合成 OAuth を使う試験を求めている。 |
| D11 | GitHub App の install／repo 選択ページへの遷移も宣言的に扱う（I4）。 | 無い。 | #88 の本文は、個別 provider の処理を共通へ混入しない、#46 を構成要件にしない、と書く。 |

### 4.1 S01 の時点で確かめていない事

- 本人の会話の原文（2.1 は #88 の本文の引用）。
- 実 Host が、URL の elicitation と `ui/open-link` に対応するか。
- build と test は実行していない（文書だけ）。

## 5. 処理の境界と配置の比較（S02）

この章から 10 章までは全て【提案】である。Sam の承認までは、実装とテストの条件にしない。

### 5.1 処理の単位

認可コードフローを、次の 7 つの単位に分ける。

| 単位 | 内容 |
|---|---|
| U-a 宣言 | command が、認可で得る資格情報が要る事と、認可先を宣言する。 |
| U-b 開始 | 認可要求（state、PKCE の値、認可 URL）を作り、接続と対象に結び付けて覚える。 |
| U-c 遷移 | 利用者の browser で、認可先の公式の画面を開く。 |
| U-d 受取り | 認可先からの redirect（callback）を受け、state を確かめる。 |
| U-e 交換 | 認可 code を token と交換する（PKCE の verifier と client の情報を使う）。 |
| U-f 引渡し | 得た資格情報を、資格情報の管理（保管・配置）へ渡す。 |
| U-g 結果 | 成否を、開始した側へ返す。 |

### 5.2 置ける場所

| 記号 | 場所 | 現行の性質（3 章） |
|---|---|---|
| 本体 | Superbash 本体（Rust。`packages/superbash`） | 常駐する。HTTP を待ち受ける。sandbox の外で動く。 |
| 共通 lib | commands の共通 lib（TS。`packages/commands/src/lib`）。葉の process の中で動く | 起動のたびに終わる。`--sandbox` で通信を絞られる事がある。 |
| 個別 | 個別 command の葉 | 同上。command ごとの実装。 |
| 画面 | MCP App（Host の中の iframe） | CSP で外部へ通信できない。 |

### 5.3 token 交換（U-e）の配置の比較

| 案 | 配置 | 合意との関係 | 現行で足りない物 | 問題 |
|---|---|---|---|---|
| X | 本体 | G1（開始を共通側で扱う）、G3（管理・配置・取得は共通側）と合う。 | HTTP の client の直接の依存、乱数、base64url。 | 本体に外向きの通信が増える。 |
| Y | 共通 lib（葉の process） | 共通 lib を「共通側」と読めば G3 と合う。読み方は合意に無い。 | 本体が覚えた verifier と client の情報を、葉へ渡す経路。 | `sandbox.network` が偽の tool では交換できない。callback は常駐する本体でしか受けられないので、U-d と U-e が 2 つの process に分かれ、verifier と client の秘密が process の境界を越える。 |
| Z | 個別 | G1・G3 と合わない。 | — | command ごとに OAuth の処理を持つ。#88 の「個別 provider の処理を共通へ混入しない」の逆（共通の処理が個別へ出る）。 |

提案は X である。理由: callback（U-d）を受けられるのは常駐する本体だけで、state・verifier を覚えた所で交換まで終えると、秘密が process の境界を越えない。sandbox の設定に左右されない。

### 5.4 開始（U-b）と受取り（U-d）の配置の比較

| 単位 | 候補 | 評価 |
|---|---|---|
| U-b の入口 | (1) 画面から呼ぶ道具を足す | 画面（共通 App）が、`register_submit` と同じ経路（SDK の `callServerTool`）で呼ぶ。MCP の公開・可視性の制御（`visibility` の metadata）は、この文書の要件にしない（2.5 の G6）。提案はこれ。 |
| | (2) `register_submit` に相乗りする | 引数（`uri`・`values` だけ）と結果（`ok`・`exit_code`・`timed_out`）の契約が #81 の仕様書で決まっていて、変える事になる。採らない。 |
| | (3) `register_command` の結果に認可 URL を入れる | 起点の道具の結果に、認可 URL と state が出る。画面を経る順序（2.5 の G5）にならない。採らない。 |
| U-c の手段 | (1) 画面が Host へ `ui/open-link` を頼む | 同梱の SDK に `openLink` がある（3.5）。画面の CSP を変えない。提案はこれ。 |
| | (2) server が URL の elicitation を出す | `rmcp` 3.11.0 に型はある（3.3）。URL Mode の導線は #51 の責務（#81 の仕様書 1.2）。この文書では採らず、妨げない形にする（6.3 の結果は画面に依らない）。 |
| U-d の経路 | (1) 本体の同じ待ち受けに route を 1 つ足す | 待ち受けと、接続元の範囲の検査（peer の address）をそのまま使える。提案はこれ。 |
| | (2) 別の port で待ち受ける | 設定と範囲の検査が 2 つになる。採らない。 |
| | (3) 外部の中継を置く | 配備が要る。#88 の対象外。採らない。 |

### 5.5 提案する最小構成

登録の起点は `register_command`（現行の `register_tool`）である（2.5 の G5）。順序は、(1) エージェントが `register_command` を呼ぶ、(2) その結果の `uri` で共通 App が画面を出す（画面の HTML は本体が `register.screen` から作る。#89 の図）、(3) 利用者が画面で認可の開始を選び、画面が `authorize_start` を呼ぶ、(4) 画面が `authorize_result` で結果を問い合わせる。`authorize_start`・`authorize_result` は、画面の後に呼ぶ内部の I/F で、登録の起点では無い。

| 単位 | 配置 | 入れる物 |
|---|---|---|
| U-a | command の package の `.manifest/toolconfig.json`（`register` の中） | 宣言 `authorization`（6.1） |
| U-b | 本体 | 画面から呼ぶ道具 `authorize_start`（6.2）、認可要求の一時の記録（6.4） |
| U-c | 画面 → Host | `ui/open-link`（7.2） |
| U-d | 本体 | HTTP の route `GET /oauth/callback`（6.5） |
| U-e | 本体 | token endpoint への POST（6.6） |
| U-f | 本体（共通側の資格情報の管理へ渡す所まで） | 引渡し点（6.7）。先は共通側の資格情報の管理の `put`（#89）。保管の形は、この文書で決めない（9 章の Q1） |
| U-g | 本体 | 画面から呼ぶ道具 `authorize_result`（6.3） |

共通 lib、個別 command、葉の process には、OAuth の処理を入れない。

```mermaid
sequenceDiagram
  participant AG as エージェント
  participant APP as 画面（MCP App）
  participant HOST as Host
  participant SB as Superbash 本体
  participant BR as 利用者の browser
  participant AS as 認可先（authorization server）
  participant CM as 資格情報の管理（#89）
  AG->>SB: register_command(command)
  SB-->>HOST: 結果（画面の uri）
  HOST->>APP: 共通 App を表示（画面の HTML は本体が作る）
  APP->>SB: authorize_start(uri)
  SB->>SB: 宣言と client を解決、state・PKCE を作り記録
  SB-->>APP: handle、authorization_url、expires_in
  APP->>HOST: ui/open-link(authorization_url)
  HOST->>BR: URL を開く
  BR->>AS: 認可の画面（公式）
  AS-->>BR: redirect（code、state）
  BR->>SB: GET /oauth/callback?code=..&state=..
  SB->>SB: state を確かめ、記録を消費
  SB->>AS: POST token endpoint（code、code_verifier、client）
  AS-->>SB: token の応答
  SB->>CM: put(scopeId, credentialRef, targetKey, values)
  CM-->>SB: 登録の結果
  SB-->>BR: 固定の HTML（秘密を含まない）
  APP->>SB: authorize_result(handle)
  SB-->>APP: state（pending・done・failed）
```

## 6. 共通 I/F の具体形（S03）

### 6.1 宣言（U-a）

| ID | 提案 |
|---|---|
| P-DEC-1 | 宣言の場所は、toolconfig の command の要素の `register` の中の、新しい任意の項目 `authorization` とする。型は `toolconfig.schema.json` と `config.rs` の `RegisterDef` に足す（`deny_unknown_fields` を付ける）。 |
| P-DEC-2 | 項目は次の 4 つだけ。`authorization_endpoint`（string、必須）、`token_endpoint`（string、必須）、`scopes`（string の配列。省いた時は空）、`client`（string、必須。client の設定の参照名。型は `^[a-z][a-z0-9-]{0,63}$`）。 |
| P-DEC-3 | 宣言に、client id・client secret・token の実値を書かない。`client` は名前だけで、実値は本体の側が持つ（6.8）。 |
| P-DEC-4 | `authorization_endpoint` と `token_endpoint` は `https` の URL とする。host が `127.0.0.1`・`[::1]`・`localhost` の時だけ `http` を許す（合成の認可先での試験のため）。fragment のある URL、userinfo のある URL は誤りとする。検査は toolconfig の読込みの時に行い、誤りの時は読込みが失敗する。 |
| P-DEC-5 | `authorization` と `submit` は、同じ `register` に両方あってよい。`authorization` がある時、`screen.fields` は空でよい。 |
| P-DEC-6 | provider の名前、provider ごとの分岐、install の画面などの項目は作らない（4 章の D11）。 |

例（合成の command。実在の provider では無い）:

```json
"register": {
  "available": true,
  "screen": { "title": "fixture の認可" },
  "authorization": {
    "authorization_endpoint": "https://auth.example.test/authorize",
    "token_endpoint": "https://auth.example.test/token",
    "scopes": ["read"],
    "client": "fixture"
  }
}
```

### 6.2 開始の道具 `authorize_start`（U-b）

| ID | 提案 |
|---|---|
| P-ST-1 | 道具を 1 つ足す。名前は `authorize_start`。`register_command`（現行の `register_tool`）の結果の `uri` で出た画面（共通 App）が呼ぶ。`_meta.ui.visibility` の指定は、この文書の契約・要件にしない（2.5 の G6）。 |
| P-ST-2 | 入力は `uri`（string、必須）だけ。形は `register_submit` の `uri` と同じ（画面の URI）。他の key は誤り。 |
| P-ST-3 | 検査の順: (1) 引数の key、(2) `uri` の型、(3) 画面の URI である事、(4) 宣言を引ける事、(5) その宣言に `authorization` がある事、(6) 要求の scope を決められる事（表の下の注）、(7) `client` の参照を解決できる事（P-CL-3）、(8) `redirect_uri` の設定が検査に通る事（P-CL-5）。最初に合わなかった所で誤りを返す。 |
| P-ST-4 | 成功の結果は `isError` が偽で、`structuredContent` は `{ handle, authorization_url, expires_in }`。`handle` は結果の問合せに使う乱数（32 byte の base64url）、`expires_in` は秒。 |
| P-ST-5 | `authorization_url` は、`authorization_endpoint` に query を足した物: `response_type=code`、`client_id`、`redirect_uri`、`scope`（`scopes` を空白でつないだ物。空の時は付けない）、`state`、`code_challenge`、`code_challenge_method=S256`。 |
| P-ST-6 | `state` は 32 byte の乱数の base64url。`code_verifier` は 32 byte の乱数の base64url（43 文字）。`code_challenge` は verifier の SHA-256 の base64url（padding 無し）。`handle` と `state` は別の値にする。 |
| P-ST-7 | 誤りの結果は `isError` が真で、`structuredContent` は `{ reason }`。`reason` は 6.9 の表の値。 |
| P-ST-8 | 結果の text に、`authorization_url`・`handle`・`state` を入れない（text は model に渡り得る。`structuredContent` だけに置く）。 |

P-ST-3 の (6) について: 資格情報は接続元（project の共有を含む）ごとの物である（G3）。scope は、#89 の図の `scopeId`（2.5 の S1）と同じ決め方にする。project の header がある時は project の単位、無い時は、その接続の MCP の session の単位である。header が型に合わない時だけ `scope_invalid` で断る。第 1 版の、header の無い接続を一律に `scope_unbound` で断る案は撤回した。header の名前と値の型は【現行】（3.4）をそのまま使う。`scopeId` の具体形は #89 で確定し、この文書は新しく決めない。

### 6.3 結果の道具 `authorize_result`（U-g）

| ID | 提案 |
|---|---|
| P-RS-1 | 道具を 1 つ足す。名前は `authorize_result`。画面が呼ぶ。`visibility` の扱いは P-ST-1 と同じ（要件にしない）。 |
| P-RS-2 | 入力は `handle`（string、必須）だけ。 |
| P-RS-3 | 結果の `structuredContent` は `{ state, reason? }`。`state` は `pending`・`done`・`failed`。`failed` の時だけ `reason`（6.9）を持つ。`isError` は `failed` の時だけ真。 |
| P-RS-4 | 要求の scope（P-ST-3 の (6)。project、または session）が、開始の時と同じである時だけ答える。違う時と、`handle` を知らない時は、どちらも `failed` と `reason: unknown_handle` を返す（区別を返さない）。 |
| P-RS-5 | `done`・`failed` の記録は、期限（6.4）まで残し、同じ `handle` へ同じ答えを返す。 |
| P-RS-6 | 結果に、code・token・verifier・client の情報・認可先が返した文（`error_description` など）を入れない。 |

道具を 2 つに分ける理由: 画面は、URL を受け取ってから browser を開く。1 回の呼出しでは、URL を返す事と、完了を待つ事を両立できない。

### 6.4 認可要求の一時の記録

| ID | 提案 |
|---|---|
| P-PD-1 | 記録は本体の memory の中だけに置く。file に書かない。本体が再起動すると消える（その後の callback は `state` を知らない扱い、問合せは `unknown_handle`）。 |
| P-PD-2 | 1 件の内容: `handle`、`state`、`code_verifier`、command の名前、scope（project 名、または session の ID）、接続単位の時の `repo`、`client` の参照名、`redirect_uri`、作った時刻、状態（`pending`・`done`・`failed` と `reason`）。 |
| P-PD-3 | 記録は期限を持つ。期限を過ぎた `pending` は `failed`（`expired`）にする。期限の長さは実装の内部の値で、この文書は値を要件にしない（候補は 600 秒。内部の技術上の候補で、本人の合意では無い）。試験が短い値を注入できる作りにする。 |
| P-PD-4 | 期限切れの記録は、開始と問合せの時に掃除する。記録の数の上限は、この文書の要件にしない（第 1 版の 64 件と `busy` は削った）。 |
| P-PD-5 | `state` は 1 回だけ使える。callback で `state` が一致した時、成否に関わらず、その `state` を消費する。2 回目は知らない `state` として扱う。 |

### 6.5 callback（U-d）

| ID | 提案 |
|---|---|
| P-CB-1 | 本体の router に route を 1 つ足す: `GET /oauth/callback`。他の method は 405。 |
| P-CB-2 | 接続元の範囲の検査（TCP の peer の address）は、`/mcp` と同じく当てる。接続単位の URL の検査（`repo` の必須）は、この path には当てない（browser の redirect は `repo` を持たない。対象は `state` の記録で決まる）。 |
| P-CB-3 | project の header は読まない（browser は付けない）。対象の接続・scope・command は、`state` の記録からだけ決める。 |
| P-CB-4 | 処理の順: (1) query の `state` を読む。無い・知らない・期限切れ・消費済みの時は 400 と固定の HTML を返し、何も変えない。(2) 記録を消費する（P-PD-5）。(3) query に `error` がある時は、`access_denied` なら `denied`、他は `provider_error` で `failed` にする。(4) `code` が無い時は `provider_error`。(5) token を交換する（6.6）。(6) 引渡し点へ渡す（6.7）。(7) 記録を `done` にする。 |
| P-CB-5 | 応答は固定の HTML で、成功・失敗の 2 種類の文だけを持つ。query の値、code、token、認可先の文を入れない。CSP は `default-src 'none'`。`Cache-Control: no-store` と `Referrer-Policy: no-referrer` を付ける。 |
| P-CB-6 | `redirect_uri` は、client の設定に登録した値（P-CL-1）をそのまま使う。開始（P-ST-5）と交換（P-TX-1）で、同じ値を 1 字も変えずに使う。待ち受けの host・port から外向きの URL を推測しない（remote の接続がある）。開始の前の検査は、設定がある事と、構文（P-CL-5）までである。その URI が利用者の browser から本体の `/oauth/callback` へ実際に届くかは配備ごとの事で、本体は実測しない（9 章の Q3）。 |
| P-CB-7 | 本体の log に、query の全体・code・state・token を出さない。 |

### 6.6 token の交換（U-e）

| ID | 提案 |
|---|---|
| P-TX-1 | 本体が `token_endpoint` へ POST する。body は `application/x-www-form-urlencoded` で、`grant_type=authorization_code`、`code`、`redirect_uri`（開始の時と同じ値）、`client_id`、`code_verifier`。 |
| P-TX-2 | client の設定に secret がある時は、HTTP の Basic 認証で送る。無い時は付けない（public client）。 |
| P-TX-3 | redirect には従わない。待ち時間と、読む応答の body の大きさに限りを持つ。限りの値は実装の内部の値で、この文書は値を要件にしない（候補は 30 秒・64 KiB。内部の技術上の候補で、本人の合意では無い）。試験が短い・小さい値を注入できる作りにする。 |
| P-TX-4 | 成功は、status が 200 で、body が JSON の object で、`access_token`（空で無い string）を持つ時。他は全て `exchange_failed`。 |
| P-TX-5 | 応答の項目のうち、`access_token`・`token_type`・`refresh_token`・`expires_in`・`scope` を取り出し、引渡し点へ渡す。他の項目は捨てる。 |
| P-TX-6 | refresh（token の更新）、取消（revocation）は、この文書の範囲に入れない（9 章の Q4）。 |

### 6.7 引渡し点（U-f）

| ID | 提案 |
|---|---|
| P-HD-1 | 引渡しの先は、共通側の資格情報の管理の登録の入口とする。#89 の図では `CredentialManager.put(scopeId, credentialRef, targetKey, values)` である（2.5 の S1）。手入力の登録（`register_submit`）と同じ入口へ渡す。OAuth の処理が渡す物は、開始の時に決めた scope、command の名前、P-TX-5 の値、受け取った時刻。受け取る物は成否だけ。 |
| P-HD-2 | 失敗の時、記録は `failed`（`store_failed`）にする。 |
| P-HD-3 | `credentialRef` と `targetKey` の決め方、`values` の中の名前、保管の形、共有、command への受渡し I/F は、#89 で確定する（G3 の「対応する仕様」）。この文書は決めない。OAuth の処理は、`put` の向こうを知らない。#89 の図は Sam の設計で、#89 のレビューの対象である。 |
| P-HD-4 | 引渡しの先として、現行の `register_submit` の経路（葉の stdin へ渡し、葉の process の中の `CredentialProvider.register` が配置する）を使う事は、提案しない。G3（配置をコマンド責務としない）と一致しないためである。 |

### 6.8 client の設定の参照

| ID | 提案 |
|---|---|
| P-CL-1 | client の設定は本体の側が持つ。1 件は `{ client_id（必須）, redirect_uri（必須）, client_secret（任意） }` で、宣言の `client` の名前で引く。`redirect_uri` は、認可先に登録した値と同じ物を、設定する人が書く。 |
| P-CL-2 | 設定の置き場所は、本体の既存の state の根の側とし、宣言の `client` の名前で明示に参照する（2.5 の S2）。file の案は `<$XDG_STATE_HOME または $HOME/.local/state>/superbash/oauth-clients.json`（mode 0600。名前を key にした object）。資格情報の保存の根（3.6）と同じ決め方で、request・args からは決めない。file の名前と形は作成者の案である（9 章の Q2）。 |
| P-CL-3 | file が無い、file の形が違う、名前が無い、`client_id` が無い時、`authorize_start` は `client_unresolved` を返す。 |
| P-CL-4 | 設定の値は、道具の結果・log・葉の process の env に出さない。`redirect_uri` は `authorization_url` の query にだけ出る。 |
| P-CL-5 | `redirect_uri` が無い時、または構文が合わない時、`authorize_start` は `redirect_invalid` を返し、記録を作らず、認可先へ何も送らない。構文は、scheme が `http` か `https` の絶対 URI で、host があり、fragment と userinfo が無い事。TLS の要否と到達の可否は検査しない（配備ごとの事）。 |

### 6.9 失敗の時の `reason`

| `reason` | 出る所 | 条件 |
|---|---|---|
| `invalid_request` | start・result | 引数の key・型・URI の形が合わない |
| `not_declared` | start | 宣言が無い、または `authorization` が無い |
| `redirect_invalid` | start | P-CL-5 |
| `scope_invalid` | start | project の header が型に合わない（状態が `invalid`） |
| `client_unresolved` | start | P-CL-3 |
| `unknown_handle` | result | P-RS-4 |
| `expired` | result | P-PD-3 |
| `denied` | result | callback の `error` が `access_denied` |
| `provider_error` | result | callback の `error` が他の値、または `code` が無い |
| `exchange_failed` | result | P-TX-4 |
| `store_failed` | result | P-HD-2 |

知らない `state` の callback は、どの記録にも結び付かないので、道具の結果には出ない（browser に 400 を返すだけ）。

## 7. 責務と依存（S04）

### 7.1 責務の表

| 物 | 行う事 | 行わない事 |
|---|---|---|
| 本体の OAuth の処理（新しい module。例 `packages/superbash/src/mcp/oauth.rs`） | U-b・U-d・U-e・U-g、引渡し点の呼出し | 保管の形を決める事、provider ごとの分岐、token の更新 |
| 本体の `http.rs` | route `GET /oauth/callback` を足す | 認証、TLS |
| 本体の `config.rs`・`toolconfig.schema.json` | 宣言 `authorization` の型と検査 | 実値を持つ事 |
| 本体の `apps.rs`・`server.rs` | 道具 2 つの定義と振分け | — |
| 画面（`mcp-app/register.js`。#48 の責務） | `authorization` のある宣言で開始の button を出す。`authorize_start` を呼び、`ui/open-link` を頼み、`authorize_result` を問い合わせて結果を出す | 外部への通信、token を扱う事 |
| 共通 lib（`packages/commands/src/lib`） | 何も足さない | OAuth の処理 |
| 個別 command | `authorization` を宣言する。渡された資格情報を使う（G3） | 開始・callback・交換・配置 |
| 資格情報の管理（共通側。#89） | `put` の向こう: 保管・識別・共有・command への受渡し | — |

### 7.2 画面との依存

- 登録の起点は `register_command`（現行の `register_tool`）である（2.5 の G5）。その結果の `uri` で共通 App が画面を出し、`authorization` のある宣言では、画面の認可の開始の button が `authorize_start` を呼ぶ。画面を経ずに OAuth を始める入口は作らない。
- 画面は、`authorize_start` の `structuredContent.authorization_url` を、App の SDK の `openLink` で Host へ渡す。画面の CSP は変えない。
- Host が `ui/open-link` に対応しない・断る時、画面は URL を画面の中に字で出し、利用者が自分で開く。この時も URL は model に渡らない。
- 画面の問合せの間隔と回数は、#48 の側で決める。本体は間隔に依らない（P-RS-5）。
- 本体の 2 つの道具は、画面が無くても呼べる（試験は画面を使わない）。URL Mode（#51）が後から同じ本体の処理を使う事を妨げない。

### 7.3 `register_submit`（#81 の仕様書）との関係

- `register_submit` の引数・検査・結果は変えない。
- `authorize_start`・`authorize_result` は `register_submit` を呼ばない。葉の process を起動しない。
- 手入力の登録（`register_submit`）と OAuth の取得の結果は、同じ共通側の管理の入口（#89 の図の `put`）へ入る。`register_submit` の側を `put` へつなぐ変更は #89 の対象で、この文書では決めない。
- #81 の仕様書の S-04（配置は command の側の専用メソッド）と G3 の不一致（2.3）は、この文書では解かない（9 章の Q1）。

### 7.4 依存の向き

```mermaid
flowchart LR
  DECL[宣言 authorization（command の package）] --> OAUTH[本体の OAuth の処理]
  CL[client の設定（本体の側）] --> OAUTH
  APP[画面 #48] -->|道具 2 つ| OAUTH
  RC[register_command（現行の register_tool）] -->|結果の uri| APP
  OAUTH -->|put| STORE[資格情報の管理 #89]
  STORE -.->|受渡し I/F は #89 で確定| CMD[個別 command]
```

本体の OAuth の処理は、個別 command の code と、特定の provider に依らない。

## 8. 提案を承認した場合のテスト条件（S04）

この章は 5〜7 章の【提案】が承認された時だけ有効になる。全て、合成の command（fixture の toolconfig）と、合成の認可先で確かめる。実 Host、実在の provider、実の秘密、#46 は要らない。

合成の認可先: 試験の process が loopback で起こす HTTP の server。`/authorize` は、受けた query を記録し、指定された応答（code と state を付けた redirect、または `error` を付けた redirect）を返す。`/token` は、受けた body と header を記録し、`code_verifier` の SHA-256 が `/authorize` で受けた `code_challenge` と一致する時だけ、指定された token の応答を返す。試験は browser を使わず、HTTP の client で `authorization_url` と callback を順にたどる。

引渡し点は、試験では、受けた値を記録する代わりの物に差し替える（`put` の代わり。#89 の実装を要しない）。期限（P-PD-3）と、交換の待ち時間・大きさの限り（P-TX-3）は、試験が短い・小さい値を注入する。実時間で長く待つ試験は作らない。

| ID | 対応 | 入力 | 期待結果 |
|---|---|---|---|
| T-01 | P-ST-4〜6、P-CB-4、P-TX-1・4・5、P-HD-1、P-RS-3 | project の header が正しい接続で、`register_tool`（`register_command`）を呼び、その結果の `uri` で `authorize_start`。URL をたどり、合成の認可先が code を返し、callback へ届く。`authorize_result` を呼ぶ | start は `handle`・`authorization_url`・`expires_in` を返す。URL の query は P-ST-5 の通りで、`code_challenge_method` は `S256`。`/token` は P-TX-1 の body を受ける。引渡し点は 1 回呼ばれ、scope（その project）・command の名前・token の値が合う。callback の応答は成功の HTML。result は `done` |
| T-02 | P-RS-3、P-PD-3 | T-01 の start の直後（callback の前）に `authorize_result` | `pending`。`isError` は偽 |
| T-03 | P-CB-4 の (3)・(4)、6.9 | (a) 合成の認可先が `error=access_denied` と state を返す。(b) `error=server_error` と state を返す。(c) state だけを返し、`code` も `error` も無い | どれも `/token` は呼ばれない。引渡し点は呼ばれない。result は (a) `failed`・`denied`、(b)・(c) `failed`・`provider_error` |
| T-04 | P-PD-3 | 期限を短い値に注入する。start の後、時刻を期限より先へ進めてから callback | callback は 400。`/token` は呼ばれない。result は `failed`・`expired` |
| T-05 | P-CB-4 の (1) | 記録に無い `state` で callback | 400。`/token` は呼ばれない。既存の `pending` の記録は `pending` のまま |
| T-06 | P-PD-5 | T-01 の callback を、同じ `state` でもう 1 回送る | 2 回目は 400。`/token` と引渡し点の呼出しは 1 回のまま。result は `done` のまま |
| T-07 | P-RS-4 | (a) project `a` で start。project `b` の接続、header の無い接続から、同じ `handle` で result。(b) header の無い session S1 で start。header の無い別の session S2 から、同じ `handle` で result | どれも `failed`・`unknown_handle`。開始した側（project `a`、session S1）からの result は影響を受けない |
| T-08 | P-ST-3 の (6) | (a) header の無い接続で start し、T-01 と同じにたどる。(b) 型に合わない header の接続で start | (a) 開始でき、result は `done`。引渡し点が受ける scope は、その接続の session の単位で、project の単位では無い。(b) `scope_invalid`。記録は増えない |
| T-09 | P-DEC-2・4 | `authorization` に知らない key がある toolconfig、`http` で loopback で無い endpoint、fragment・userinfo のある endpoint、型に合わない `client` | 読込みが誤りで終わる |
| T-10 | P-ST-3 の (5)、P-CL-3 | `authorization` の無い宣言の URI で start。`client` の名前が設定に無い状態で start | `not_declared`、`client_unresolved` |
| T-11 | P-TX-4 | `/token` が 400 を返す、JSON で無い body を返す、`access_token` の無い JSON を返す | どれも result は `failed`・`exchange_failed`。引渡し点は呼ばれない |
| T-12 | PKCE（P-ST-6、P-TX-1） | T-01 と同じ。合成の認可先は verifier を確かめる | 一致する（`/token` が成功を返す）。verifier は 43 文字以上で、start の結果と URL に出ない |
| T-13 | P-ST-8、P-RS-6、P-CB-5・7、P-CL-4 | T-01・T-03・T-11 の全ての道具の結果（text と `structuredContent`）、callback の応答、本体の stdout・stderr | 合成の code・`access_token`・`refresh_token`・verifier・`client_secret` の文字列を含まない。start の結果の text は `authorization_url`・`handle`・`state` を含まない |
| T-14 | P-HD-2 | 引渡し点が失敗を返す | result は `failed`・`store_failed`。callback の応答は失敗の HTML |
| T-15 | P-ST-3 の (8)、P-CB-6、P-CL-5 | client の設定の `redirect_uri` が、無い・相対の URI・scheme が `http` と `https` の他・fragment がある・userinfo がある、の各状態で start | どれも `redirect_invalid`。記録は増えない。合成の認可先は要求を受けない |
| T-16 | P-TX-2 | secret のある client、無い client で T-01 | secret のある時だけ、`/token` が Basic 認証の header を受ける |
| T-17 | P-CB-1・2 | `POST /oauth/callback`。接続元の範囲の外からの `GET /oauth/callback`。接続単位の本体で `repo` の無い callback | 405。403。`repo` の検査では断られない |
| T-18 | P-ST-1、P-RS-1、7.3 | `tools/list` | `authorize_start`・`authorize_result` がある。`register_tool`・`register_submit` の定義は変わらない（`visibility` の値は、この試験の合否にしない） |
| T-19 | 7.1、P-DEC-6 | 本体の OAuth の module と宣言の型を、provider の名前（例: `github`）で探す | 0 件 |
| T-20 | P-ST-2、P-ST-7、P-RS-2 | start に `uri` 以外の key、string で無い `uri`、画面の URI で無い `uri`。result に `handle` 以外の key、string で無い `handle` | どれも `isError` は真で、`structuredContent` は `{ reason: invalid_request }` だけ。記録は増えない |
| T-21 | P-RS-5 | T-01 の後と T-03 の後に、同じ `handle` で result を 2 回呼ぶ | 2 回とも同じ答え（`done`、`failed`・`denied`） |
| T-22 | P-TX-3 | `/token` が 302 を返す。`/token` が待ち時間を越えて応答しない（待ち時間は短い値を注入する）。`/token` が大きさの限りを越える body を返す（限りは小さい値を注入する） | どれも result は `failed`・`exchange_failed`。302 の先は要求を受けない。引渡し点は呼ばれない |
| T-23 | P-CB-3、P-CB-6、P-PD-2 | client の設定の `redirect_uri` を、待ち受けの host・port と違う host 名・port の値にして T-01 を行う（callback は、試験が本体の `/oauth/callback` へ直接送る）。callback の要求に、start の時と違う値の project の header を付ける | `/authorize` と `/token` が受ける `redirect_uri` は、設定の値と 1 字も違わない。待ち受けの host・port は入らない。引渡し点が受ける scope は start の時の値 |
| T-24 | P-DEC-3、P-DEC-5、P-TX-5 | (a) `authorization` に `client_id`・`client_secret` の key を書いた toolconfig。(b) `authorization` と `submit` の両方を持つ toolconfig、`authorization` があり `screen.fields` が空の toolconfig。(c) `/token` が P-TX-5 の 5 項目の他の項目も返す | (a) 読込みが誤りで終わる。(b) 読める。(c) 引渡し点が受けるのは 5 項目だけ |
| T-25 | P-PD-1 | start の後、本体を起動し直してから、callback と result | callback は 400、result は `failed`・`unknown_handle`。本体の state の directory に、認可要求の記録の file は無い |

#88 の本文と #50 の旧案（I7）が挙げる場合との対応: 成功 T-01、取消 T-03、期限 T-04、state 不一致 T-05・T-06、別接続 T-07、redirect・endpoint の不正 T-09・T-15。

表に出ない提案の項目と、その理由:

| 項目 | 理由 |
|---|---|
| P-DEC-1 | 宣言の場所の定めで、T-09・T-24 の読込みの試験が前提にしている。 |
| P-CL-1 | T-10・T-16 が前提にしている（client の設定の形）。 |
| P-CL-2 | 置き場所は未確定の候補である（9 章の Q2）。決まった後に試験を足す。 |
| P-HD-3、P-HD-4、P-TX-6 | 範囲の外を定める項目で、動きを持たない。 |
| P-PD-4 | 掃除は T-04 の期限の動きに含まれる。上限は要件にしない定めで、動きを持たない。 |

画面（#48）と実 Host での確認は、この表に含めない。

## 9. 未確定事項

| 番号 | 事項 | この文書の扱い | 決める所 |
|---|---|---|---|
| Q1 | 引渡し点の先（`put` の `credentialRef`・`targetKey`・`values` の具体形、保管先、共有、command への受渡し I/F）。#81 の仕様書の R1・S-04 と G3 の不一致の解消。 | `put` へ渡す所までを決めた（P-HD-1・3）。先は決めない。試験は代わりの物で行う。この先が決まるまで、#50 を実装しても、得た token を command から使えない。 | #89（Sam のレビューが示した） |
| Q2 | client の設定の file の名前と形、登録の手順。 | 置き場所は、本体の既存の state の根の側の明示の参照とした（2.5 の S2、P-CL-2）。file の名前と形は作成者の案。登録の手順は決めていない。 | Sam のレビュー |
| Q3 | `redirect_uri` が本体の `/oauth/callback` へ届くための配備（外向きの host、TLS、中継）と、到達の実測。 | `redirect_uri` は client の設定の明示の値とした（P-CB-6、P-CL-5）。配備と実測は対象外。 | 配備ごと |
| Q4 | token の更新（refresh）、取消。 | 範囲に入れない（P-TX-6）。#50 の旧案の「期限/取消」のうち、この文書が扱うのは認可要求の期限（P-PD-3）と、利用者の拒否（`denied`）だけ。 | 未定 |
| Q5 | 実 Host が `ui/open-link` に対応するか。 | 確かめていない。対応しない時の画面の動き（7.2）を置いた。 | #48 |
| Q6 | 道具の名前（`authorize_start`・`authorize_result`）、path（`/oauth/callback`）、`reason` の名前、期限・待ち時間・大きさの限りの値。 | 内部の技術上の案で、本人の合意では無い（2.5 の S3）。期限・待ち時間・大きさの値は要件にしない（P-PD-3、P-TX-3）。 | Sam のレビュー、実装（#50） |
| Q7 | GitHub App の install／repo 選択の画面への遷移（I4）。 | 入れない（P-DEC-6）。 | #46 |

## 10. 現行との差と、必要な変更

変更は #50 で行う。この PR では行わない。

| 提案 | 本体（Rust）の変更 | commands（TS）の変更 | その他 |
|---|---|---|---|
| 6.1 | `config.rs` に型を足す。読込みの時の検査 | 無い | `toolconfig.schema.json` に定義を足す |
| 6.2・6.3 | `apps.rs` に道具の定義 2 つ、`server.rs` に振分け | 無い | — |
| 6.4〜6.6 | 新しい module。`http.rs` に route。直接の依存を足す: HTTP の client（`reqwest` は `rmcp` の依存として lock に既にある）、乱数、base64url。SHA-256 は既存の `sha2` | 無い | — |
| 6.7 | 共通側の管理の `put` を呼ぶ所だけ | 無い | 先は #89（Q1） |
| 6.8 | 設定の file を読む処理 | 無い | Q2 |
| 7.2 | 無い | 無い | `mcp-app/register.js`（#48） |
| 8 章 | 合成の認可先の fixture と test（`packages/superbash/tests`） | 無い | — |
