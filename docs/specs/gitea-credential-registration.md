# Gitea 個別登録フロー詳細仕様

> **優先（2026-12-31、#145）**: 資格情報の管理キーは、[ADR 0001](../adr/0001-credential-connection-source-key.md) と [credential-key.md](./credential-key.md) を優先する。この文書に次の記述が在る場合、それは決定の前の履歴であり、現行の契約ではない。(1) 保存キーに対象の軸を足す記述（`targetKey`、`targetBinding` の `targetArg` による保存先の選択、`(scopeId, credentialRef, targetKey)` の 3 軸）。(2) header が無い時に MCP セッション単位の scope（`session:<MCP セッション ID>`）へ fallback する記述。該当する行は credential-key.md の 4.1 節の一覧に在る。この注記は #145 で第 3 版（`5858ee0`）へ足した物である。その時の「この注記の他に、この文書の本文は変えていない」は第 3 版に対する記述で、第 4 版には当たらない（第 4 版は本文を改訂した。下の「第 4 版の変更」）。第 4 版でこの注記が指すのは、第 3 版から残した記述のうち該当する物（例: 付録 A.1 の `(scopeId, "gitea", targetKey)`）である。

対象: [#99](https://github.com/agent-hand/superbash/issues/99)（#80 項目 8。Gitea 個別側だけ）。第 4 版、2026-12-31。

- 第 4 版の変更: 登録の方式を、WebView での OAuth の認可（認可 URL・callback・code の交換）から、共通の登録画面で受けた ID・password による Gitea 公式の Token 発行 API（`POST /api/v1/users/{username}/tokens`）へ置き換えた。旧の OAuth・callback・OAuth client の設定は、Gitea の登録から外した。受けた指示は Board の `bb-1ajvu3` と補足 `bb-p4d3cu`（どちらも送り主 sam-http）。
- 第 4 版の修正（`bb-uzc5ty`、`2285aa3` へのレビュー）: (1) 冒頭の #145 の注記の対象と履歴を書き分けた。(2) 発行の応答の `scopes` が無い・型が違う時は `scope_mismatch` で断り、検証していない Token で `completed` を返さない（5.3 の 7、6.2、8、G-48）。(3) 応答の `sha1` の字種を #112 の `TOKEN_RE` と同じ式で検査する（5.3 の 6、GP-08）。(4) loopback でない `http` の URL へは何も送らない。`http` の実際の登録を許すかは未決のままである（5.1、5.3、U-4、GP-14）。
- 優先: ADR 0003（`docs/adr/0003-gitea-direct-pat-registration.md`）の 3 章の決定 D1 を優先する。ADR 0003 は branch `docs/149-no-preapp-auth-spec` に在り、この branch と `origin/develop` には無い。指示が挙げた候補は commit `17f36dc`、この改訂の本文を書く時に読んだのは同じ branch の後続の `33ddadb`、仕上げで照合したのは PR #173 の head `9507cd5` である（`9507cd5` では、4.1 と 6 章の全文、他の章の password・target を含む行を読んだ）。この文書が ADR 0003 と食い違う時は、ADR 0003 の 3 章を正とする。
- 本人の決定と提案の区別: 本人が決めたのは ADR 0003 の D1（Gitea に限り、共通の登録画面の ID・password から公式の API で Token を得る。Token の手入力と事前の App 登録は要らない）だけである。この文書の【提案】は作成者の技術の案で、本人の合意は無い。Sam は commit `2285aa3` をレビューし、承認の前の修正を 4 点求めた（Board の指示 `bb-uzc5ty`、送り主 sam-http）。この版はその 4 点を反映した物で、承認はまだ無い。OTP、organization・repository への制限、期限などの未決は 10 章に在る。
- 旧版: 第 3 版は commit `5858ee0`（PR #113）で、OAuth の方式の全文を持つ。この branch の起点 `0b8ae79`（`origin/develop`）の同じ file は、第 3 版に #145 の注記を足した物である。第 3 版の Q1〜Q9 の決定のうち、今も当たる物は 10 章に書く。
- 範囲: 登録のフロー、登録の結果の `credentials` の型と `target`、登録の時に要る権限まで。通常のコマンドが登録済みの資格情報を使う側は [#107](https://github.com/agent-hand/superbash/issues/107) の仕様の範囲で、この文書は変えない。接点と一致の可否は 7 章に書く。
- 共通 I/F: #89 `docs/specs/credential-interface.md`（この branch に在る物。`RegistrationRequest`・`RegistrationStep`・`InputField` の型と、P-11・P-13・P-22・P-28・P-29・P-31 の行を読んだ）。この文書は共通 I/F を変えない。#89 の P-13・P-31 との差は 5.7 に差として書く。
- 読んだ公式 source: go-gitea/gitea の tag `v1.22.6`（commit `8eefa1f`）、`v1.23.0`（`a330f42`）、`v1.26.0`（`9b9d1e3`）、`v29.0.0`（`e6ebf1e`）。commit は `git ls-remote` で確かめた。
- この文書は仕様案である。製品コード・試験コードは変えていない。実際の Gitea への認証・Token の発行・API の実行はしていない。秘密は使っていない。

印の意味: 【事実】は読んだコード・公式ソースにある事。【設計案】は図にある事。【提案】は作成者の案で、本人の合意も Sam のレビューも無い事。【未確定】は根拠が足りず決めていない事。【未決】は決める人の判断が要り、この文書が決めていない事。

## 1. 範囲

- 含む: Gitea の登録（URL の入力 → ID・password と操作の選択 → 公式の Token 発行 API → 検証 → `completed`）の個別コマンドの側の I/F、`target` と `credentials` の型、登録の時に要る権限、秘密の扱い、登録の試験条件、#45 の実装との差分。
- 含まない: 共通側（Server・共通 App・CredentialManager）の仕様と実装（#47・#48）、GitHub・npm、通常のコマンドが資格情報を使う側（#107・#112）、保存キー（ADR 0001。変えない）、製品実装、試験コード、実機での実証。

## 2. 現行の実装（T1。`fcd3e4b`）

【事実】

| 項目 | 現行 | 根拠 |
|---|---|---|
| 登録の入力 | stdin の 1 行の JSON `{url, token}`。key はこの 2 つだけ。token は利用者の手入力 | `packages/commands/src/gitea/lib/register.ts:3`、`:50-67` |
| 登録の時の通信 | Gitea の API を呼ばない。token の検証をせず、保存だけする | `register.ts:5` |
| 保存 | 登録コマンドの process が、project scope の file に `{token}` を書く | `packages/commands/src/gitea/lib/credential.ts` の `register`・`registerProjectToken` |
| 登録の結果 | `{ok, protocol, host, state}` | `register.ts:96` |
| 接続先の識別 | URL の protocol と host（port 付き）。path は使わない | `register.ts:19-31` |
| URL の検査 | `http`・`https` だけ。userinfo を断る。実行の側の共通の検査は query・fragment も断る | `register.ts:27-29`、`packages/commands/src/lib/common.ts:13-24` |
| 実行の時の token | server から起こされた時は project scope に登録した token だけを使う。未登録の時は断り、`git credential fill` へ fallback しない | `packages/commands/src/gitea/lib/gitea.ts:27-29` |
| 認証 header | `Authorization: token <token>` | `gitea.ts:51` |
| repo の作成 | `GET /api/v1/user` の `login` が owner と同じなら `POST /api/v1/user/repos`、違えば `POST /api/v1/orgs/{owner}/repos` | `gitea.ts:103-106` |
| release の作成 | `POST /api/v1/repos/{owner}/{repo}/releases`、asset ごとに `POST …/releases/{id}/assets?name=…` | `gitea.ts:126`、`:149` |
| HTTP の結果 | status が 300 以上は失敗。redirect は追わない | `gitea.ts:78-81` |
| 期限・refresh・401 の時の再取得 | 無い（読んだ範囲に処理が無い） | `gitea.ts`、`credential.ts` |
| OAuth・PKCE・callback・client の設定 | 無い | #88（第 8 版）の検索結果（`oauth` などの語が製品コードに 0 件） |
| sandbox | gitea の tool は `network: true` | `packages/commands/.manifest/toolconfig.json` の `tools.gitea.sandbox` |

図との差: 入力に Token の欄がある（図は廃止する）。保存の主体が登録コマンドである（図は Server）。認可の取得が無い。

## 3. Gitea 公式の OAuth2 の事実（T1）

確認日 2026-12-31。読んだ tag: `v29.0.0`（commit `e6ebf1e`。公式照合では最新の安定版）、`v1.23.0`（commit `a330f42`）、`v1.22.6`（commit `8eefa1f`）。3 つの tag が go-gitea/gitea にある事は `git ls-remote` で確かめた。版番号は `v1.27.x` の次が `v28.0.0` である（tag の一覧による）。

下の内容は、公開の文書とソースの読取りによる。**実機では何も確かめていない**。中間の版（`v1.23.1`〜`v28.x`）は読んでいない。

### 3.1 scope

【事実】

- scope は、カテゴリごとの `read:` と `write:` である。`write:` は同じカテゴリの `read:` を含む。`read:` は GET、`write:` は加えて POST・PUT・PATCH・DELETE を許す。カテゴリ: `activitypub`・`admin`・`issue`・`misc`・`notification`・`organization`・`package`・`repository`・`user`・`commitstatus`（`v29.0.0`）。他に `all`、制限の修飾子 `public-only` がある。根拠: [access_token_scope.go](https://github.com/go-gitea/gitea/blob/v29.0.0/models/auth/access_token_scope.go#L14-L208)、[api.go](https://github.com/go-gitea/gitea/blob/v29.0.0/routers/api/v1/api.go#L281-L313)、[公式文書 Scopes](https://docs.gitea.com/development/oauth2-provider/#scopes)。
- OAuth2 の access token に scope が効くのは `v1.23.0` からである（[CHANGELOG](https://github.com/go-gitea/gitea/blob/v1.23.0/CHANGELOG.md#L7-L43)、PR #32573）。`v1.22.6` は、OAuth の token の API の scope を `all` に固定する（[oauth2.go](https://github.com/go-gitea/gitea/blob/v1.22.6/services/auth/oauth2.go#L105-L126)）。
- 認可要求で `scope` を省くと、新しい grant は全ての API へのアクセスになる。公式文書の原文: “When you request an authorization code without `scope`, new grants get full API access. Existing grants keep their scopes.”（[Examples](https://docs.gitea.com/development/oauth2-provider/#examples)）。OIDC の scope（`openid` など）だけの要求も同じである。
- 未知の scope の扱いは版で違う。`v1.23.0` は、変換に失敗すると `all` にする（[access_token.go](https://github.com/go-gitea/gitea/blob/v1.23.0/services/oauth2_provider/access_token.go#L74-L104)）。`v29.0.0` は未知の scope を捨てる。
- 既存の grant と違う scope の要求は、`v1.23.0` では誤りになり（[oauth2_provider.go](https://github.com/go-gitea/gitea/blob/v1.23.0/routers/web/auth/oauth2_provider.go#L388-L404)）、`v29.0.0` では承認の後に grant の scope を更新する。
- 認可の画面は要求 scope を表示し、承認とキャンセルだけを持つ。scope ごとの選択は無い（[grant.tmpl `v29.0.0`](https://github.com/go-gitea/gitea/blob/v29.0.0/templates/user/auth/grant.tmpl#L8-L30)、`v1.23.0` も同じ）。

### 3.2 操作別の最小 scope（E1）

【事実】`v29.0.0` の [api.go](https://github.com/go-gitea/gitea/blob/v29.0.0/routers/api/v1/api.go) による。

| 操作 | 現行の葉 | 最小 scope（`v29.0.0`） | `v1.23.0` との差 |
|---|---|---|---|
| `GET /api/v1/version` | 無し（この文書が 5.1 で足す） | 不要 | 読んでいない |
| `GET /api/v1/user` | `gitea repo create` | `read:user` | 読んでいない |
| `POST /api/v1/user/repos` | `gitea repo create` | `write:user` と `write:repository` の両方 | 読んでいない |
| `POST /api/v1/orgs/{org}/repos` | `gitea repo create` | `write:organization` と `write:repository` の両方 | `write:organization` だけ |
| `POST /api/v1/repos/{owner}/{repo}/releases` | `gitea release create` | `write:repository` | 読んでいない |
| `POST …/releases/{id}/assets` | `gitea release create` | `write:repository` | 読んでいない |

- scope は入口の条件である。操作が通るには、認可した利用者がその対象に持つ権限（repo の書込み、organization での作成）も要る。
- `public-only` の付いた token は、repo の作成（上の 2 つの POST）で断られる。

【未確定】`v1.23.0` より後で `v29.0.0` より前の版の scope の要件、organization の repo の作成の要件が変わった版。各操作が実機で通る事。読んだ版（`v1.22.6`・`v1.23.0`・`v29.0.0`）の他は根拠が足りない。実際の権限は受入試験で確かめる（Q9 の決定）。

### 3.3 organization・repository への限定（E1）

【事実】読んだ `v1.23.0`・`v29.0.0` の OAuth の scope には、特定の organization・repository を名前や ID で指定して限定する仕組みが無い。scope は決まったカテゴリの集合で、grant は利用者・Application・scope を持ち、対象の repo の一覧を持たない（[scope parser](https://github.com/go-gitea/gitea/blob/v29.0.0/models/auth/access_token_scope.go#L247-L272)、[grant](https://github.com/go-gitea/gitea/blob/v29.0.0/models/auth/oauth2.go#L516-L528)）。Application を organization の所有で登録しても、その organization だけへの限定にはならない。

結論: 取得した token は、認可した利用者が届く全ての organization・repository に、選んだカテゴリの範囲で効く。この文書は、org 単位の限定を約束しない。

### 3.4 OAuth の endpoint・client・期限（第 4 版で外した）

第 3 版のこの節は、OAuth の認可・token の endpoint、PKCE、redirect URI、access token と refresh token の期限、OAuth Application の登録を書いていた。第 4 版の登録は OAuth を使わないので、内容を外した。原文は第 3 版（`5858ee0`）に在る。

3.1〜3.3 は、OAuth の方式の為に読んだ事実である。scope の名前とカテゴリ（3.1 の 1 つ目）と操作別の最小 scope（3.2）は、3.5 の発行 API が使う scope の型（`auth_model.AccessTokenScope`）と同じ file（`models/auth/access_token_scope.go`）に依るので、第 4 版でも使う。3.1 の 2 つ目から後（OAuth の認可要求・grant・認可の画面）は、第 4 版の登録には当たらない。

### 3.5 Token 発行 API の事実（第 4 版）

確認日 2026-12-31。読んだ file は、4 つの tag（`v1.22.6`・`v1.23.0`・`v1.26.0`・`v29.0.0`）の `routers/api/v1/api.go`・`routers/api/v1/user/app.go`・`modules/structs/user_app.go`・`services/auth/basic.go` である。**実機では何も確かめていない**。この 4 つの他の版は読んでいない。公式の文書（docs.gitea.com）で読んだ事は、`docs/specs/no-preapp-auth.md`（#149、branch `docs/149-no-preapp-auth-spec`）の 3 章に在り、ここには写さない。

【事実】

- 経路: `POST /api/v1/users/{username}/tokens`。同じ group に一覧の `GET` と、削除の `DELETE /api/v1/users/{username}/tokens/{id}` が在る。group には `reqSelfOrAdmin()` と `reqBasicOrRevProxyAuth()` が付く（4 つの tag で同じ。[api.go `v29.0.0`](https://github.com/go-gitea/gitea/blob/v29.0.0/routers/api/v1/api.go#L1111-L1115)、[`v1.26.0`](https://github.com/go-gitea/gitea/blob/v1.26.0/routers/api/v1/api.go#L983-L987)、[`v1.23.0`](https://github.com/go-gitea/gitea/blob/v1.23.0/routers/api/v1/api.go#L976-L980)、[`v1.22.6`](https://github.com/go-gitea/gitea/blob/v1.22.6/routers/api/v1/api.go#L976-L980)）。
- 認証: `reqBasicOrRevProxyAuth()` は、reverse proxy の認証の時を除き、`ctx.IsBasicAuth` で無ければ 401（`auth required`）を返す（[`v29.0.0`](https://github.com/go-gitea/gitea/blob/v29.0.0/routers/api/v1/api.go#L358-L368)）。
- 本人確認: `reqSelfOrAdmin()` は、認証した利用者が site admin で無く、path の `{username}` の利用者と違う時、403 を返す（[`v29.0.0`](https://github.com/go-gitea/gitea/blob/v29.0.0/routers/api/v1/api.go#L390-L397)）。
- request の型 `CreateAccessTokenOption`: `name`（文字列、必須）、`scopes`（文字列の配列）。`v29.0.0` だけ `expires_at`（時刻、任意）が在り、comment は “When the token expires, defaults to never or to the expiry of the authenticating access token, which it cannot exceed” である（[user_app.go `v29.0.0`](https://github.com/go-gitea/gitea/blob/v29.0.0/modules/structs/user_app.go)）。organization・repository を指定する欄は、4 つの tag のどれにも無い。
- response の型 `AccessToken`: `id`・`name`・`sha1`（Token の値）・`token_last_eight`・`scopes`。`v1.26.0` と `v29.0.0` は `created_at`・`last_used_at` を持つ。`v29.0.0` だけ `expires_at`（comment: “null if it never expires”）を持つ。`v1.22.6`・`v1.23.0`・`v1.26.0` の型に期限の欄は無い。
- 成功は 201 である。同じ名前の Token が在る時、scope の変換に失敗した時、変換の後の scope が空の時（`access token must have a scope`）は 400 である（4 つの tag の `CreateAccessToken`。[app.go `v29.0.0`](https://github.com/go-gitea/gitea/blob/v29.0.0/routers/api/v1/user/app.go)）。
- Basic 認証（`services/auth/basic.go`、4 つの tag）: `setting.Service.EnableBasicAuth` が偽の時は password での認証をしない。利用者が WebAuthn を登録している時は誤り（`basic authorization is not allowed while WebAuthn enrolled`）にする。利用者が 2FA（TOTP）を登録している時は、header `X-Gitea-OTP` の値を検査する。`v29.0.0` は、認証の source に依って 2FA の検査を省く分岐（`SkipTwoFactorForPasswordSignIn`）を持ち、OTP を 1 回で使い切り、失敗が多い時の誤り（`too many failed OTP attempts`）を持つ（[basic.go `v29.0.0`](https://github.com/go-gitea/gitea/blob/v29.0.0/services/auth/basic.go#L133-L177)）。

【未確定】

- Basic 認証が通らない時（password の誤り、Basic の無効、WebAuthn、OTP の不足）に client が受ける HTTP の status と本文。読んだ範囲では確かめていない。
- Token の値を Basic 認証の password の位置に入れた要求が、この経路を通るか。`basic.go` に `IsApiToken` を立てる分岐が在る事だけを見た。
- `username` の位置に email を入れた時の扱い、username の大文字小文字の規則。
- scope の正規化（`Normalize`）の規則、`v29.0.0` の `expires_at` の検査（`utils.ParseExpiresAt`）の中身、Token の値の字種。
- `v1.22.6` より前の版、4 つの tag の間の版、Forgejo。`v1.19.0`・`v1.20.0` は `app.go` に scope の変換が在る事だけを見た。

## 4. 宣言（manifest）

【設計案】図 4.1。第 3 版から変えない。

```json
{
  "name": "gitea",
  "register": {
    "available": true,
    "credentialRef": "gitea",
    "screen": {
      "title": "Gitea接続",
      "fields": [{"name":"url","label":"Gitea URL","type":"text","required":true}]
    },
    "submit": {"command":"gitea credential register","args":{"stdinJson":true}}
  }
}
```

- 初期画面（`register.screen.fields`）の欄は `url` だけである。初期画面に Token・password の欄は無い（#89 P-13 の (a) と合う）。
- Token の入力欄は、どの step にも無い。
- `password` 型の欄は、`begin` が返す `input` の画面定義（5.2）に 1 つだけ在る。第 3 版の「どの step でも `password` 型の欄を返さない」は、ADR 0003 の D1 に依り取り下げた。
- 論理コマンド名 `gitea credential register`、`stdinJson`、`credentialRef` の `gitea` は変えない。stdin は #89 5.4 の `RegistrationRequest` である。現行の `{url, token}` の形は受けない。
- OAuth client の設定（第 3 版の 5.5 の `resolveClientConfig`）は要らない。宣言・設定に client の情報を置かない。

## 5. 登録の個別 I/F

型は #89 の `RegistrationRequest`・`RegistrationStep`・`InputField` をそのまま使う。型を足さない。`interaction`・`pending` と、`event.type` の `callback`・`poll` は Gitea では使わない。

```mermaid
sequenceDiagram
    participant U as 共通の登録画面
    participant S as Superbash Server
    participant G as gitea credential register
    participant P as Gitea
    U->>S: url
    S->>G: begin(input={url}, context)
    G->>G: url を検査・正規化（6.1）
    G->>P: GET /api/v1/version
    G-->>S: input(username, password, features の画面定義, context={v,base})
    U->>S: register_submit(username, password, features)
    S->>G: resume(event=input{values}, context)
    G->>P: POST /api/v1/users/{username}/tokens（Basic）
    P-->>G: 201 {sha1, scopes}
    G->>P: GET /api/v1/user（Authorization: token sha1）
    G-->>S: completed(target, credentials)
    S->>S: put（保存キーは ADR 0001）
```

### 5.1 `begin`

入力: `input.url`、`context`（`registrationId`・`state`。`callbackUrl` は在っても無くても良く、使わない）。

順に行う。最初に合わなかった所で `failed` を返す。

1. `input` の key が `url` だけである事。違えば `failed`（`invalid_input`）。
2. `url` を 6.1 の規則で検査し、正規化する。合わなければ `failed`（`invalid_url`）。【提案】正規化した値の scheme が `http` で、host が `127.0.0.1` でも `[::1]` でも無い時は `failed`（`insecure_transport`）。この時 Gitea へ何も送らない。
3. 【提案】`GET <base>/api/v1/version` を呼び、版が `1.23.0` 以上である事を確かめる。応答が得られない、版を読めない、`1.23.0` より前の時は `failed`（`unsupported_version`）。比較は数値の major・minor・patch で行う（`28.0.0` は `1.27.3` より新しい）。
4. `input` を返す（5.2）。

- `begin` は、ID・password を受けない。Gitea へ認証の要求を送らない。
- 2 の `http` の扱い: `http` では password が平文で流れる。loopback でない `http` の instance の実際の登録を許すかは【未決】で、合意が無い（10 章 U-4）。この版は許可として扱わず、決まるまで送らない。loopback の `http` を通すのは、合成の Gitea での試験（9.1）の為の技術の案である。6.1 の正規化の規則と `target` の値、利用の側（#107・#112）は変えない（`http://…` も正規化はでき、検査はその後で行う）。
- 3 の下限 `1.23.0` は、第 3 版では OAuth の token の scope が根拠だった。その根拠は第 4 版には当たらない。残した理由は、操作別の最小 scope（3.2）を読んだ版が `v1.23.0` と `v29.0.0` である事だけである。発行 API そのものは `v1.22.6` でも同じ形である（3.5）。下限をどこに置くかは【未決】（10 章 U-5）。

### 5.2 ID・password と操作の選択（`input`）

【提案】返す画面定義:

```json
{
  "kind": "input",
  "screen": {
    "title": "Gitea へのログインと、許可する操作",
    "fields": [
      {"name":"username","label":"ユーザー名","type":"text","required":true},
      {"name":"password","label":"パスワード","type":"password","required":true},
      {"name":"features","label":"利用する操作","type":"multiselect","required":true,
       "options":[
        {"value":"repo_user","label":"自分の配下に repository を作る（利用者の設定の変更も許す権限 write:user を含む）"},
        {"value":"repo_org","label":"organization の配下に repository を作る"},
        {"value":"release","label":"release を作り asset を上げる"}
       ]}
    ]
  },
  "context": {"v":1, "base":"<正規化した URL>"}
}
```

- `context` の key は `v` と `base` だけである。秘密を入れない。
- OTP の欄は無い（10 章 U-1 が決まるまで足さない）。
- 選択値と要求する scope の対応は第 3 版と同じである。

| 選択値 | 使う葉と API | 要求する scope |
|---|---|---|
| `repo_user` | `gitea repo create`: `GET /user`、`POST /user/repos` | `write:user`、`write:repository` |
| `repo_org` | `gitea repo create`: `GET /user`、`POST /orgs/{org}/repos` | `read:user`、`write:organization`、`write:repository` |
| `release` | `gitea release create`: `POST …/releases`、`POST …/assets` | `write:repository` |
| （常に足す） | 5.3 の検証: `GET /user` | `read:user` |

- 要求する scope は、選んだ値の scope の和集合に `read:user` を足した物である。`write:user` がある時は `read:user` を付けない。並びは scope の名前の昇順で固定する。
- `all` と `public-only` は要求しない。
- `repo_user` の label に `write:user` の語と、それが利用者の設定の変更も許す事を書く（第 3 版の Q6 の決定）。
- この scope の組は第 3 版の Q の決定を引き継いだ物で、ADR 0003 の D2 は「必要な scope の組」を本人の合意に含めていない。

### 5.3 `resume`（`event.type: input`）

入力: `event.values`（`username`・`password`・`features`）、`context`（5.2 の値）。`start` は在っても使わない。

順に行う。最初に合わなかった所で `failed` を返す。1〜3 で断る時は、Gitea へ何も送らない。

1. `context` が `{v:1, base}` で、`base` が 6.1 の正規化を通した値と同じ文字列である事。違えば `failed`（`invalid_input`）。`base` の scheme が `http` で、host が loopback（5.1 の 2）で無い時は `failed`（`insecure_transport`）。
2. `values` の key が `username`・`password`・`features` だけである事。`username` は空でない文字列で、`:`・`/`・制御文字を含まず、255 字以下である事。`password` は空でない文字列である事。違えば `failed`（`invalid_input`）。
3. `features` が文字列の配列で、1 つ以上あり、全て 5.2 の選択値である事。違えば `failed`（`invalid_scope_selection`）。scope を 5.2 の規則で決める。scope が空の要求を送らない。
4. `POST <base>/api/v1/users/<username>/tokens` を **1 回だけ**送る。`<username>` は path の 1 要素として percent-encoding する。header は `Authorization: Basic <base64(username:password)>`（UTF-8）と `Content-Type: application/json`。body は `{"name": <5.3 の名前>, "scopes": [<決めた scope>]}` で、他の key を入れない（`expires_at` を付けない。10 章 U-3）。`X-Gitea-OTP` を付けない（10 章 U-1）。redirect は追わない。応答が無い時・時間切れの時も送り直さない（Token が作られている場合が在る為）。
5. status が 401 の時は `failed`（`authentication_failed`）。201 でも 401 でもない時、応答が得られない時は `failed`（`issue_failed`）。
6. 応答の本文が JSON の object で、`sha1` が空でない文字列で、`^[\x21-\x7e]+$` に合う事（空白・制御文字・ASCII の外の字を含まない。#112 の commit `2c4bb34` の `use.ts` の `TOKEN_RE` と同じ式）。違えば `failed`（`issue_failed`）。この時 `GET /user` を呼ばない。
7. 【提案】応答の `scopes` が、文字列だけの配列である事。key が無い時、配列で無い時、文字列で無い要素が在る時は `failed`（`scope_mismatch`）。次に、要求した scope と集合で照合する（照合の規則は第 3 版の Q5 と同じ）。応答の集合を G、要求の集合を R とする。`write:<c>` は `read:<c>` を満たす。R の要素のどれかが G で満たされない時、または G の要素のどれかが R で満たされない時（`all`、`public-only`、要求していないカテゴリ、`read:` だけを要求したカテゴリの `write:` を含む）は `failed`（`scope_mismatch`）。7 で断る時は `GET /user` を呼ばず、`completed` を返さない（scope を検証していない Token を保存へ渡さない）。第 3 版との差（10.2 の Q5）は作成者の技術の案で、本人の決定ではない。
8. `GET <base>/api/v1/user` を `Authorization: token <sha1>` で呼ぶ。200 で、`login` が文字列で、ASCII の小文字にした値が、同じく小文字にした `username` と一致する事。違えば `failed`（`verification_failed`）。
9. `completed` を返す（6.2）。

- Token の名前【提案】: `superbash-<UTC の時刻 YYYYMMDDTHHMMSSZ>-<乱数の 16 進 8 字>`。Gitea は同じ名前の Token を 400 で断る（3.5）ので、登録のたびに違う名前にする。名前は秘密でない。名前の形は【未決】（10 章 U-6）。
- 送るのは Gitea の公式の API だけである。外部 CLI、session cookie、DOM の操作、WebView は使わない。
- 個別コマンドは保存しない。file を書かない。process をまたいで持つ状態は `context` だけである。
- `event.type` が `callback`・`poll` の `resume` は Gitea では使わない。来た時は `failed`（`invalid_input`）。Gitea へ何も送らない。
- 6〜8 で断る時、Gitea の側には発行済みの Token が残る。この版は、その Token を削除しない。値は捨てるので、個別コマンドの外へは出ない。削除を試みるかは【未決】（10 章 U-7）。

### 5.4 ID・password・Token の扱い

- password は、`resume`（`event.type: input`）の stdin でだけ受ける。4 の要求の header を作る事にだけ使う。`context`・stdout・stderr・log・`failed` の `reason`・`completed` の `credentials`・file・argv・env・子 process へ出さない。4 の要求の後は参照しない。process の終了で消える。`Authorization: Basic` の値（base64 の文字列）も同じ扱いとする。
- password は保存しない。`credentials` に password と同じ値が在る時、Server は登録を断る（#89 P-13 の既存の検査）。この為、password が `username`（`credentials.login`）と同じ文字列の利用者の登録は Server の側で断られる。この文書はこれを変えない。
- `https` の instance では、証明書の検証を無効にしない。検証を外す option・環境変数を設けない。検証に失敗した時は応答が得られない時と同じ扱いで（`begin` は `unsupported_version`、発行は `issue_failed`）、`http` へ切り替えない。
- 共通側での password の保持は、#89 P-31 の既存の規則（登録の記録の memory だけ、`resume` の stdin でだけ渡す、完了・失敗・取消・期限で破棄、永続のデータに含めない）に依る。この文書は、共通側に秘密の I/F を足さない。
- `username` は秘密として扱わないが、`failed` の `reason` と log には入れない。
- Token（応答の `sha1`）は、stdout の `completed` の `credentials.access_token` にだけ出す。stderr・`failed` の `reason`・log・file へ出さない。
- 通常の履歴・model・道具の結果・確認表示・log に ID・password・Token が出ない事は、Host／Center／Server の側の性質で、#89 P-31 が「Host／Center の側で実証する」とする。この文書の試験条件（9 章）が確かめるのは、個別コマンドの stdout・stderr・file だけである。

### 5.5 回避しない場合（未対応）

次の時は回避しない。`failed` を返し、別の経路（Token の手入力、WebView、cookie、host の `git credential`、環境変数の token）へ切り替えない。

| 場合 | 根拠（3.5） | この版の扱い |
|---|---|---|
| instance が Basic の password 認証を無効にしている | `EnableBasicAuth` | 未対応。Gitea の応答に依り `authentication_failed` か `issue_failed` |
| 利用者が WebAuthn を登録している | `basic.go` | 未対応。同上 |
| 利用者が 2FA（TOTP）を登録している | `validateTOTP`、`X-Gitea-OTP` | 未対応。OTP の欄を足すかは【未決】（10 章 U-1）。この版は `X-Gitea-OTP` を送らない |
| ID・password の誤り | `basic.go` | `authentication_failed` か `issue_failed` |
| scope の誤り、名前の衝突（400） | `CreateAccessToken` | `issue_failed` |

- 上の場合に Gitea が返す実際の status は確かめていない（3.5 の【未確定】）。その為、`reason` は原因でなく status で分ける（401 は `authentication_failed`、他は `issue_failed`）。画面で原因ごとの案内を出せるかは、実際の応答を確かめた後の事である。

### 5.6 `failed` の `reason`

【提案】個別コマンドは、次の固定の語だけを `reason` に入れる。URL・入力の値・Gitea の応答の文を入れない。Server はこれを画面・model へそのまま出さない（#89 P-22）。

`invalid_input`・`invalid_url`・`insecure_transport`・`unsupported_version`・`invalid_scope_selection`・`authentication_failed`・`issue_failed`・`scope_mismatch`・`verification_failed`。

第 3 版から外した語: `client_config_missing`・`callback_mismatch`・`authorization_denied`・`callback_invalid`・`exchange_failed`。足した語: `authentication_failed`・`issue_failed`・`insecure_transport`。

### 5.7 #89 の P-13・P-31 との差（差として記す。共通 I/F と #47 は変えない）

【事実】この branch の #89 の P-13・P-31 の【確定】は、「`password` 型は再認証の `input` だけで受ける」「`password` は再認証の step だけで受ける」「初期の password・Token の入力は無い」「共通側に新しい秘密の I/F を足さない」と書く。

| 点 | #89 の【確定】 | 第 4 版 | 差 |
|---|---|---|---|
| 初期画面の password・Token の欄 | 無い | 無い（4 章） | 無し |
| `password` 型を置く場所 | `input` の応答の画面定義だけ | `begin` が返す `input` の画面定義（5.2） | 無し |
| `password` 型を返して良い時 | 再認証の step だけ | 初回の登録の `input` で返す | **在る** |
| 値の渡し方 | `resume`（`event.type: input`）の stdin だけ | 同じ（5.3） | 無し |
| `credentials` に同じ値 | 断る | Token は password と別の値。password を入れない（5.4） | 無し |
| 秘密の I/F の追加 | 足さない | 足さない。既存の型だけを使う | 無し |
| `context` に一時の値 | 再送の間は保持して良い | password を `context` に入れない | 無し（より狭い） |

- 差は 1 点である。ADR 0003 の 4.1 は、これを Gitea の直接 PAT に必要な最小の例外とする（Board の指示 `bb-klo5jt`、送り主 sam-http。Sam の技術判断で、本人の合意ではない、と同書に在る）。ADR 0003（commit `9507cd5`）の 4.1 と 6 章は、#89 の正本の冒頭に ADR 0003 を優先する限定の注記だけを足し、P-13・P-31 の本文は変えていないと書く。その注記は、この branch の #89 には無い。
- 【未確定】共通の実装（#47・#48）が、初回の登録の `input` で `password` 型を断る guard を持つかは、この改訂で確かめていない（10 章 U-9）。この文書は、#47 の共通実装の変更を作らない。

## 6. target と credentials（T3）

### 6.1 URL の検査と正規化、`target`

【提案】登録（`input.url`）と実行（`--url`）で同じ規則を使う（#89 P-2 の確定: 規則は個別仕様で固定する）。

1. WHATWG の URL として読める事。scheme は `http` か `https`。
2. userinfo・query・fragment があれば断る。host が空なら断る。
3. 正規化した値は `<scheme>://<host>[:<port>]<path>` である。scheme と host は小文字（URL の parser による）。既定の port（`http` の 80、`https` の 443）は付けない。path は末尾の `/` を全て除く。path が `/` だけの時は空にする。

- `target` は、この正規化した値である。`https://Git.Example.com/`・`https://git.example.com:443` は、どちらも `https://git.example.com` になる。
- `http://…` と `https://…`、正規化の後に残る port の違い（既定の port の明示と省略は同じ値になる）、path の違い（末尾の `/` だけの違いを除く）は、別の `target` である。
- `base` は `target` と同じ値で、API は `<base>/api/v1/…` である。

現行との差【事実】: 現行の登録は protocol と host だけを接続先とし、path を使わない（2 章）。【確定】（Q3）正規化した URL は sub path を含む。登録と利用の両方で同じ規則を使う。

### 6.2 `completed`

【提案】

```json
{
  "kind": "completed",
  "target": "https://git.example.com",
  "credentials": {
    "version": 1,
    "url": "https://git.example.com",
    "access_token": "…",
    "scopes": ["read:user","write:repository"],
    "scopes_verified": true,
    "login": "alice"
  }
}
```

| key | 必須 | 内容 | 第 3 版との差 |
|---|---|---|---|
| `version` | 必須 | 型の版。1 | 無し |
| `url` | 必須 | `target` と同じ値 | 無し |
| `access_token` | 必須 | 発行 API の応答の `sha1` の値 | 値の出所だけ（交換の応答 → `sha1`） |
| `refresh_token` | — | 付けない | 付けなくなった（Token 発行 API の応答の型に無い） |
| `expires_at` | — | 付けない | 付けなくなった（要求に期限を付けない。10 章 U-3） |
| `scopes` | 必須 | 5.3 の 4 で要求した scope | 無し |
| `scopes_verified` | 必須 | 常に `true`。5.3 の 7 の照合を通った時だけ `completed` を返す為である。`false` の `completed` は無い。key は、利用の側（#107・#112）が真偽値を求めるので残す | 照合の相手。`false` で完了する経路を外した |
| `login` | 必須 | 5.3 の 8 の `GET /user` の `login` | 無し |

- `credentials` は JSON の object で、型は個別仕様が決める（#89 P-11 の確定）。
- password、`Authorization: Basic` の値、Token の `id`・`name`・`token_last_eight` を入れない。
- OAuth の token と PAT を区別する印（`version` を上げる、種別の key を足す）は付けない【提案】。第 3 版の型の部分集合なので、利用の側（7 章）を変えずに済む。印が要るかは【未決】（10 章 U-8）。

### 6.3 共通保存と個別利用の境界

| 事 | 共通側（Server） | Gitea 個別コマンド |
|---|---|---|
| 登録 ID・`stepId` の発行、追加入力の受領と画面定義との照合、期限、取消 | する | しない |
| password の一時の保持と破棄（#89 P-31） | する | 持ち越さない（5.4） |
| URL の検査、版の確認、scope の候補と決定、Token の発行、検証 | しない | する |
| 保存キーの決定、`put`・`get`、保存先（ADR 0001、credential-key.md） | する | しない（保存先を知らない） |
| `target`・`credentials` の中身 | 中を読まない | 決める |
| 実行の時の Gitea の API | しない | する（#107・#112） |

保存キーは ADR 0001 のままで、この文書は変えない。`completed` の `target` は、個別の認可の対象の内容だけを表し、資格情報の保存と lookup には使わない（ADR 0003 の 5.1 の注記、commit `9507cd5`）。

## 7. 登録と利用の接点（#107・#112 との一致）

照合した相手: #107 の仕様 `docs/specs/gitea-credential-use.md`（branch `docs/107-gitea-use-spec-adr-0001`、`ce04dd3`）と、#112 の実装 `packages/commands/src/gitea/lib/use.ts`（branch `feat/112-gitea-use-adr-0001`、`4c9d5e7`）。どちらも `grep` で該当の行を読んだだけで、全文は読んでいない。実行はしていない。

| 欄 | 利用の側（#107・#112）が求める事 | 第 4 版が返す値 | 一致 |
|---|---|---|---|
| `version` | 1 | 1 | 一致 |
| `url` | 空でない文字列。`--url` を正規化した値と文字列で同じ | 6.1 で正規化した値 | 一致 |
| `access_token` | 空でない文字列。空白・制御文字・ASCII の外の字を含まない（#112 の `2c4bb34` の `use.ts` の `TOKEN_RE` は `/^[\x21-\x7e]+$/`） | 応答の `sha1` のうち、5.3 の 6 で同じ式を通った値だけ | 一致。実際の Gitea の `sha1` がこの式に合う事は読んでいない（3.5 の【未確定】）。合わない時は登録が `issue_failed` になる |
| `scopes` | 文字列の配列。葉ごとに要る scope を含む | 5.2 の scope（名前は同じ） | 一致 |
| `scopes_verified` | 真偽値 | 真偽値 | 一致 |
| `login` | 空でない文字列 | `GET /user` の `login` | 一致 |
| `expires_at` | 任意。在る時だけ期限を判定し、無い時は判定しない | 付けない | 一致（期限を判定しない経路） |
| `refresh_token` | 任意。使わない | 付けない | 一致 |
| 認証 header | `Authorization: token <access_token>` | 5.3 の 8 も同じ形 | 一致 |
| `credentialRef`、stdin の形 | `gitea`、`{"credentialRef":"gitea","credentials":{…}}` | 変えない | 一致 |

結論: #107 の仕様と #112 の実装に、第 4 版に伴う変更は要らない（上の読んだ範囲で）。利用の側の既存の API 利用（`gitea repo create`・`gitea release create`）は変えない。

## 8. 期限・refresh・否定条件

- 第 4 版の `credentials` に `expires_at`・`refresh_token` は無い。refresh は無い。第 3 版の 8 章の「#107 へ渡す案」（refresh の手順）は、PAT には当たらないので外した。
- 【事実】`v29.0.0` の要求の `expires_at` の comment は、省いた時 “defaults to never” とする。`v1.22.6`・`v1.23.0`・`v1.26.0` の型に期限の欄は無い（3.5）。この版は期限を付けないので、読んだ範囲では、発行した Token は利用者か管理者が削除するまで有効である。期限を付けるか、長さをどうするかは【未決】（10 章 U-3）。
- 取消: 発行した Token の削除は、Gitea の画面か `DELETE /api/v1/users/{username}/tokens/{id}`（Basic 認証）で行う。登録コマンドは削除の機能を持たない。

否定条件（してはならない事）:

- Token の入力欄を作らない。入力された値を token として `credentials` に入れない（`access_token` は 5.3 の応答の `sha1` だけである）。
- 初期画面（`register.screen.fields`）に password の欄を置かない。
- password・`Authorization: Basic` の値を、5.3 の 4 の要求の他へ出さない。保存しない。`context` に入れない。
- OAuth の認可 URL・callback・code の交換・OAuth client の設定を、Gitea の登録で使わない。`interaction` を返さない。
- Basic の無効・2FA・WebAuthn を回避しない。別の取得方法へ fallback しない（5.5）。
- scope が空の要求、`all`・`public-only` を含む要求を送らない。
- 発行の要求を送り直さない。
- 応答の `scopes` が無い、型が違う、要求と合わない Token で `completed` を返さない。`scopes_verified` が `false` の `completed` を返さない。
- loopback でない `http` の URL へ、要求を送らない（password・Token を含む全て）。`https` の証明書の検証を無効にしない（5.4）。
- 版を確かめられない instance、下限より前の instance を登録しない（5.1 の 3）。
- 登録コマンドが保存・配置をしない。葉が保存先を読まない。
- 別の `target` の資格情報で API を呼ばない。
- org・repo 単位に限定された Token であると表示・記録しない（発行 API に対象を限定する欄は無い。3.5）。

## 9. 試験条件（#102）と実装の差分（#45）

### 9.1 #102 の独立した試験に要る最小の条件

- 合成の Gitea（loopback の HTTP server）だけを使う。模す経路は `GET /api/v1/version`、`POST /api/v1/users/{username}/tokens`、`GET /api/v1/user` の 3 つである。`/login/oauth/` の経路は持たない（来た要求は記録し、0 件である事を確かめる）。
- 合成の Gitea の URL は `http://127.0.0.1:<port>` である。`http` を通すのは loopback だけなので（5.1 の 2）、9.2 で `http` の URL が `begin` を通る条件の H は loopback の host である。`https` の証明書の検証（5.4）は、この試験の範囲の外である。
- 合成の Gitea は、受けた要求の method・path・`Authorization`・`Content-Type`・`X-Gitea-OTP`・body を記録する。
- 実際の Gitea、実際の ID・password・Token は使わない。値は合成の物だけである。
- 登録コマンドを、stdin の 1 行の JSON で起こし、stdout・stderr・終了・file の書込みを観測する。実装の内部の関数を直接は呼ばない。
- 共通側（Server・#47）を通さない。password の保持と破棄、履歴・model への非露出は、この試験の範囲の外である（#89 の T-53〜T-56 と Host／Center の実証）。
- 前提: 合成の Gitea の版は `1.23.0`。`username` は `alice`、password は合成の値 PW。`POST …/tokens` は 201 と `{id, name: <要求の name>, sha1: <合成の値 T>, token_last_eight, scopes: <要求の scopes>}` を返す。`GET /api/v1/user` は 200 と `{login: "alice"}` を返す。「基本の条件」は、`begin` の後、その `context` を渡した `resume`（input、`username`=`alice`、`password`=PW、`features`=[`release`]）を指す。

### 9.2 条件

ID は第 3 版の G-xx を引き継ぐ。中身を変えた物は「変」、変えない物は「同」、第 4 版で足した物は GP-xx である。

| ID | 第 3 版から | 条件 | 期待する結果 | 節 |
|---|---|---|---|---|
| G-01 | 変 | `begin`（`url` は合成の URL） | `input`。欄は `username`（`text`、必須）、`password`（`password`、必須）、`features`（`multiselect`、必須、候補 3 つ）の 3 つだけ。`context` の key は `v` と `base` だけ。合成の Gitea への要求は `GET /api/v1/version` だけ | 5.1、5.2 |
| G-02 | 同 | `begin` の `input` に `token` の key がある | `failed`（`invalid_input`）。要求は 0 | 5.1 |
| G-03 | 同 | `url` が `ftp://…`、userinfo 付き、query 付き、fragment 付き、URL で無い（各 1 件） | どれも `failed`（`invalid_url`）。要求は 0 | 5.1、6.1 |
| G-07 | 同 | 版が `1.22.6` | `failed`（`unsupported_version`） | 5.1 |
| G-08 | 同 | 版が `28.0.0` | `input` | 5.1 |
| G-09 | 同 | `/api/v1/version` が 404、200 で版を読めない（各 1 件） | どちらも `failed`（`unsupported_version`） | 5.1 |
| G-35 | 同 | `/api/v1/version` に接続できない | `failed`（`unsupported_version`） | 5.1 |
| G-36 | 変 | `input` に `token` の key があり `url` も不正 | `failed`（`invalid_input`）。要求は 0 | 5.1 |
| G-54 | 同 | `input` に `url` が無い。`url` の他に `extra` がある（各 1 件） | どちらも `failed`（`invalid_input`）。要求は 0 | 5.1 |
| GP-01 | 新 | `begin` の `context` に `callbackUrl` が無い。在る（各 1 件） | どちらも `input` | 5.1 |
| G-47 | 同 | G-01 の `repo_user` の label | `write:user` の語がある | 5.2 |
| G-44 | 変 | G-01 の画面定義 | `password` 型の欄は 1 つ。Token・OTP の欄が無い | 5.2 |
| G-25 | 変 | `url` が `https://H/`、`https://H:443`、`HTTPS://h` | `begin` の `context.base` はどれも同じ値 | 6.1 |
| G-26 | 変 | `http://H` と `https://H`、`https://H` と `https://H/gitea` | `context.base` はそれぞれ別の値 | 6.1 |
| G-34 | 変 | `http://H:80` と `http://H`、`https://H/gitea//` と `https://H/gitea` | `context.base` はそれぞれ同じ値 | 6.1 |
| G-46 | 変 | `https://H:8443` と `https://H` | `context.base` は別の値 | 6.1 |
| GP-02 | 新（G-17・G-29 の置換） | 基本の条件 | `completed`。`target` は正規化した URL。`credentials` の key は `version`・`url`・`access_token`・`scopes`・`scopes_verified`・`login` だけ。`access_token` は T、`scopes` は [`read:user`,`write:repository`]、`scopes_verified` は `true`、`login` は `alice` | 5.3、6.2 |
| GP-03 | 新（G-37・G-38 の置換） | 基本の条件で合成の Gitea が受けた要求 | 順に `POST /api/v1/users/alice/tokens` が 1 回、`GET /api/v1/user` が 1 回。POST の `Authorization` は `Basic` で、復号した値は `alice:PW`。`Content-Type` は `application/json`。body の key は `name` と `scopes` だけ。`name` は `superbash-` で始まる。`X-Gitea-OTP` が無い。`/login/oauth/` への要求は 0 | 5.3 |
| G-56 | 変 | 基本の条件の検証の要求 | `GET <base>/api/v1/user`。`Authorization` は `token T` | 5.3 |
| G-10 | 変 | `features`=[`release`] | POST の body の `scopes` は [`read:user`,`write:repository`] | 5.2 |
| G-11 | 変 | `features`=[`repo_user`] | `scopes` は [`write:repository`,`write:user`] | 5.2 |
| G-12 | 変 | `features`=[`repo_org`] | `scopes` は [`read:user`,`write:organization`,`write:repository`] | 5.2 |
| G-13 | 変 | `features`=[`repo_user`,`repo_org`,`release`] | `scopes` は [`write:organization`,`write:repository`,`write:user`] | 5.2 |
| G-59 | 変 | [`repo_user`,`release`]、[`repo_org`,`release`]、[`repo_user`,`repo_org`]（各 1 件） | 順に [`write:repository`,`write:user`]、[`read:user`,`write:organization`,`write:repository`]、[`write:organization`,`write:repository`,`write:user`] | 5.2 |
| G-15 | 変 | G-10〜G-13・G-59 の全ての POST の body | `scopes` が空で無い。`all`・`public-only` を含まない。`expires_at` の key が無い | 5.3、8 |
| G-14 | 変 | `features`=[]、[`admin`]、文字列（各 1 件） | どれも `failed`（`invalid_scope_selection`）。要求は 0 | 5.3 |
| G-57 | 変 | `features`=[`release`, 1]、[`release`,`admin`]（各 1 件） | どちらも `failed`（`invalid_scope_selection`）。要求は 0 | 5.3 |
| GP-04 | 新 | `username` が無い、空、`a:b`、`a/b`、文字列で無い。`password` が無い、空。`values` に `extra` がある（各 1 件） | どれも `failed`（`invalid_input`）。要求は 0 | 5.3 |
| GP-05 | 新 | `username` が `a?b`（`GET /user` の `login` も `a?b`） | POST の path は `/api/v1/users/a%3Fb/tokens` | 5.3 |
| GP-06 | 新（G-45 の置換） | POST が 401 を返す。環境変数に token があり、host の `git credential` が値を返せる | `failed`（`authentication_failed`）。POST は 1 回。`GET /api/v1/user` を呼ばない。`git credential fill` を呼ばない。`completed` を返さない | 5.3、5.5 |
| GP-07 | 新（G-20 の置換） | POST が 400、403、404、500 を返す（各 1 件） | どれも `failed`（`issue_failed`）。POST は 1 回 | 5.3 |
| G-39 | 変 | POST が 302（別の URL への redirect）を返す | `failed`（`issue_failed`）。redirect の先へ要求を送らない | 5.3 |
| GP-08 | 新 | POST が 201 で、本文が JSON で無い、`sha1` が無い、空、文字列で無い、空白を含む（`a b`）、制御文字を含む（tab）、ASCII の外の字を含む（各 1 件） | どれも `failed`（`issue_failed`）。`GET /api/v1/user` を呼ばない。`completed` を返さない | 5.3 |
| GP-09 | 新 | 合成の Gitea が POST を受けた後、応答せずに接続を切る | `failed`（`issue_failed`）。POST は 1 回（送り直さない） | 5.3 |
| G-48 | 変 | 基本の条件で、応答に `scopes` の key が無い、`null`、文字列、文字列で無い要素を含む配列（各 1 件） | どれも `failed`（`scope_mismatch`）。`GET /api/v1/user` を呼ばない。`completed` を返さない | 5.3、6.2、8 |
| G-49 | 変 | 基本の条件で、応答の `scopes` が [`write:repository`,`read:user`]（並びだけ違う） | `completed`。`scopes_verified` は `true` | 5.3 |
| G-50 | 変 | 基本の条件で、応答の `scopes` が [`read:user`]、[`read:user`,`write:organization`,`write:repository`]、[`all`]、[`write:repository`,`write:user`]（各 1 件） | どれも `failed`（`scope_mismatch`）。`GET /api/v1/user` を呼ばない | 5.3 |
| G-51 | 変 | 要求が G-11 で、応答の `scopes` が [`write:repository`,`write:user`]、[`read:user`,`write:repository`,`write:user`]（各 1 件） | どちらも `completed`。`scopes_verified` は `true` | 5.3 |
| G-21 | 変 | 基本の条件で、`GET /api/v1/user` が 401 | `failed`（`verification_failed`） | 5.3 |
| G-33 | 変 | 基本の条件で、`login` が文字列で無い | `failed`（`verification_failed`） | 5.3 |
| GP-10 | 新 | 基本の条件で、`login` が `bob`。`login` が `Alice`（各 1 件） | 前者は `failed`（`verification_failed`）、後者は `completed` | 5.3 |
| G-22 | 同 | `resume`（`event.type: poll`） | `failed`（`invalid_input`） | 5.3 |
| GP-11 | 新 | `resume`（`event.type: callback`、`code` あり） | `failed`（`invalid_input`）。要求は 0 | 5.3 |
| GP-12 | 新 | `resume`（input）の `context` に `base` が無い、`v` が 2、`base` が正規化の前の形（末尾に `/`）（各 1 件） | どれも `failed`（`invalid_input`）。要求は 0 | 5.3 |
| GP-13 | 新 | 基本の条件を 2 回 | 2 回の POST の `name` が違う | 5.3 |
| GP-14 | 新 | `begin` の `url` が `http://git.example.test`（loopback で無い）。`resume`（input）の `context.base` が `http://git.example.test`（各 1 件） | どちらも `failed`（`insecure_transport`）。どの host へも要求を送らない | 5.1、5.3、8 |
| G-23 | 変 | この表の全ての条件の stdout・stderr | T は `completed` の `credentials.access_token` にだけある。PW と、`alice:PW` の base64 の文字列は、どこにも無い。`failed` の `reason` は 5.6 の語だけ | 5.4、5.6 |
| G-41 | 変 | GP-02 の `completed` | `credentials` に PW と同じ値が無い。`password`・`refresh_token`・`expires_at` の key が無い | 6.2 |
| G-24 | 変 | GP-02 の間の登録コマンドの file の書込み | 無い | 5.3、6.3 |
| G-58 | 変 | GP-06〜GP-09・G-21・G-48・G-50 の間の file の書込み | 無い | 5.3、6.3 |
| G-43 | 変 | `begin` と `resume`（input）を別々の process で起こす。引き継ぐのは `context` だけ | GP-02 と同じ `completed`。file の書込みは無い | 5.3 |

第 4 版で外した条件（OAuth・callback・client の設定に依る物）: G-04・G-05・G-06・G-16・G-18・G-19・G-27・G-28・G-30・G-31・G-32・G-40・G-42・G-52・G-53・G-55。置き換えた条件: G-17・G-29 → GP-02、G-20 → GP-07・GP-08、G-37・G-38 → GP-03、G-45 → GP-06。

実機でしか確かめられない事（未実施）: 発行 API が実際の Gitea で 201 を返す事、3.2 の scope で各操作が通る事、Basic の無効・2FA・WebAuthn・password の誤りの時の実際の status、共通の登録画面で password の欄が出る事。

### 9.3 #45 の実装の差分と #102 の条件の対応

相手は branch `feat/45-gitea-registration` の `0a0a151`（第 3 版の実装）である。`git diff --stat` と、`registration.ts`・`client-config.ts` の関数の名前の行を読んだだけで、全文は読んでいない。行番号は `registration.ts` の物である。

| # | 現行（`0a0a151`） | 第 4 版で要る変更 | 仕様 | #102 の条件 |
|---|---|---|---|---|
| D-01 | `begin`（167 行〜）が `clientFor`（159 行〜）で `callbackUrl` と client の設定を確かめる | この確認を外す。`callbackUrl` を見ない | 5.1 | GP-01、G-02・G-03・G-36・G-54 |
| D-02 | `MIN_VERSION`（57 行）と `versionSupported`（121 行） | 変えない | 5.1 の 3 | G-07・G-08・G-09・G-35 |
| D-03 | `begin` が返す `input` の欄は `features` だけ | `username`（`text`）・`password`（`password`）を足す。`context` は `{v, base}` のまま | 5.2 | G-01・G-44・G-47 |
| D-04 | `normalizeInstanceUrl`（83 行） | 変えない | 6.1 | G-25・G-26・G-34・G-46 |
| D-05 | `scopesFor`（100 行） | 変えない（出力を認可 URL の query でなく、POST の body の配列に使う） | 5.2 | G-10〜G-13・G-15・G-59 |
| D-06 | `resumeInput`（202 行〜）が PKCE を作り `interaction` を返す | `username`・`password`・`context` の検査、`POST …/tokens`（Basic、1 回、redirect を追わない）、status と `sha1` の検査（字種を含む）、`completed` の返却へ置き換える | 5.3 の 1〜6・9 | GP-02〜GP-09・GP-12・GP-13、G-14・G-39・G-57 |
| D-07 | `scopesMatch`（114 行）を、交換の応答の `scope`（空白区切り）に使う。scope が無い時は `scopes_verified` を `false` にして完了する | 照合の規則は変えない。相手を発行の応答の `scopes`（配列）にする。配列が無い・型が違う時は `scope_mismatch` で断る | 5.3 の 7 | G-48〜G-51 |
| D-08 | `resumeCallback`（234 行〜）の中の `GET /user` の検証 | `resumeInput` の中へ移す。`login` と `username` の照合を足す | 5.3 の 8 | G-21・G-33・G-56、GP-10 |
| D-09 | `resumeCallback`（code の交換） | 外す。`event.type` が `callback`・`poll` の時は `invalid_input` | 5.3 | G-22、GP-11 |
| D-10 | `base64url`（132 行）・`challengeOf`（136 行）（PKCE）、`InteractionContext`、`Step` の `interaction`（36 行） | 外す | 5 章 | GP-03（`/login/oauth/` への要求が 0） |
| D-11 | `client-config.ts`（61 行、`clientConfigResolver`）と、`toolconfig.json` の差分のうち client の設定に当たる分（中身はこの改訂で読んでいない） | 外す | 4 章 | GP-06（fallback が無い） |
| D-12 | `Reason` の語（第 3 版の 5.6） | 5 語を外し、`authentication_failed`・`issue_failed`・`insecure_transport` を足す | 5.6 | G-23 |
| D-13 | `completed` の `credentials` に `refresh_token`・`expires_at`（応答に在る時） | 付けない。`access_token` は `sha1` | 6.2 | GP-02、G-41 |
| D-14 | 秘密の非露出の対象は token・`code_verifier`・client secret | 対象を Token・password・`Authorization: Basic` の値にする | 5.4 | G-23・G-24・G-58・G-43 |
| D-15 | `tests/gitea-registration-flow.test.js`・`gitea-registration-negative.test.js`・`helpers/gitea-registration.js`（#102 の `8a1c005` と同じ名前の file） | 合成の Gitea から `/login/oauth/` の経路を外し、`POST …/tokens` を足す。9.2 の表に合わせる | 9.1、9.2 | 9.2 の全て |
| D-16 | `begin`・`resumeInput` に、`http` の host の検査は無い | 正規化の後に、`http` で loopback で無い時は `insecure_transport` で断る検査を足す。`normalizeInstanceUrl` は変えない（D-04） | 5.1 の 2、5.3 の 1 | GP-14 |

利用の側（#112）と共通側（#47・#48）に、この表の変更は無い。共通側の guard の有無は U-9 に在る。

## 10. 決定と、残る未決・未確定の事項

### 10.1 本人の決定（ADR 0003 の D1）

Gitea の登録は、共通の登録画面で ID と password を受け、Gitea の公式の API で Token を得る。Token の手入力と事前の App 登録は要らない。Gitea に限る。この文書の 4〜6 章は、これを実現する作成者の案である。

### 10.2 第 3 版の Q の決定の扱い

| ID | 第 3 版の決定 | 第 4 版 |
|---|---|---|
| Q1・Q2 | OAuth client の設定と種類 | 当たらない（OAuth を使わない） |
| Q3 | `target` に path を含める | そのまま |
| Q4 | 版を判定できない instance・下限より前は断る。Forgejo は対象外 | 手順はそのまま。下限の根拠が変わった（U-5） |
| Q5 | 付いた scope を集合と包含で照合し、`scopes_verified` で区別する（OAuth の交換の応答に scope が無い時は `false` で完了する） | 照合の規則はそのまま。相手が発行の応答の `scopes` になった。応答に `scopes` が無い・型が違う時は、`false` で完了せず `scope_mismatch` で断る（発行 API の成功の応答の型に `scopes` が在る為。3.5）。この差は作成者の技術の案で、Q5 の決定そのものではない |
| Q6 | `repo_user` の label に `write:user` を明示する | そのまま |
| Q7 | 実行の時の認証 header は #107 | そのまま（7 章で一致を確かめた） |
| Q8 | refresh | 当たらない（PAT に refresh は無い） |
| Q9 | 読んだ版の他は根拠が足りないと明記する | そのまま（3.5） |

### 10.3 未決（決める人の判断が要る。この文書は決めていない）

| ID | 事 | この版の扱い（暫定） | 決まると変わる所 |
|---|---|---|---|
| U-1 | 2FA（TOTP）の利用者。OTP の欄を足して `X-Gitea-OTP` を送るか、未対応のままにするか（ADR 0003 D2） | 未対応。欄を足さず、header を送らない | 5.2 の欄、5.3 の 4、#89 P-31 の「2FA の再送」との関係、GP-03 |
| U-2 | organization・repository への制限（ADR 0003 D2） | 限定を約束しない。発行 API に限定の欄は無い（3.5） | 8 章の否定条件 |
| U-3 | Token の期限。付けるか、長さ（ADR 0003 D2） | 付けない（読んだ範囲では無期限）。`expires_at` を要求に付けられるのは、読んだ中では `v29.0.0` だけ | 5.3 の 4、6.2、7 章、G-15・G-41 |
| U-4 | `http` の instance。password が平文で流れる。実際の登録を許すか | 【未決】のままで、許可として扱わない。決まるまで、loopback でない `http` の URL へは何も送らず `insecure_transport` で断る。loopback の `http` は合成の試験の為だけに通す（技術の案）。6.1 の正規化と利用の側は変えない | 5.1 の 2、5.3 の 1、GP-14 |
| U-5 | 版の下限 | `1.23.0`（第 3 版のまま。根拠は 5.1 の注） | 5.1 の 3、G-07 |
| U-6 | Token の名前の形（ADR 0003 D2） | `superbash-<時刻>-<乱数>` | 5.3、GP-03・GP-13 |
| U-7 | 発行の後に断った時（5.3 の 6〜8）に Gitea に残る Token を削除するか | 削除しない | 5.3、GP-08・G-50 |
| U-8 | OAuth の token と PAT を区別する印 | 付けない（`version` は 1） | 6.2、#107・#112 |
| U-9 | 共通の実装（#47・#48）が初回の登録の `input` の `password` 型を断るか。断る時の扱い | 確かめていない。この文書は #47 の変更を作らない | 5.7 |
| U-10 | 必要な scope の組、発行の後の検証の内容（ADR 0003 D2） | 第 3 版の組と `GET /user` を引き継いだ | 5.2、5.3 の 8 |

### 10.4 未確定（根拠が足りない）

3.5 の【未確定】の全て（失敗の時の実際の status、email の扱い、大文字小文字、`Normalize`、`ParseExpiresAt`、Token の字種、読んでいない版、Forgejo）と、実機での動作。

## 11. 指示との対応

`bb-1ajvu3`・`bb-p4d3cu` の項目に依る。#99 の本文の T5・E5 は、名前が指示に在るだけで、この改訂では本文を読んでいない。

| 指示の項目 | 節 | 状態 |
|---|---|---|
| 現行の Gitea 登録の URL・scope 選択 | 2、5.1、5.2、6.1 | 書いた |
| 公式の発行 API の request・response の型、username の本人確認 | 3.5、5.3 | source の読取りまで。実機は未実施 |
| 主要版の権限・期限 | 3.2、3.5、8 | 4 つの tag だけ。他の版は読んでいない |
| 共通の `begin`・`resume`・step・`credentialRef`・秘密の一時受渡しへの具体の I/F | 4、5、6.3 | 書いた（型を足していない） |
| #107・#112 の `access_token`・URL・scope・期限・refresh の欄との一致 | 7 | 読んだ範囲で一致。変更は要らない |
| 旧 OAuth・callback を Gitea の登録から外す | 3.4、4、5、8、9 | 外した |
| 既存の API 利用と保存キー ADR 0001 の維持 | 6.3、7 | 変えていない |
| Token・ID・PW の非露出、PW の破棄 | 5.4 | 個別コマンドの側を書いた。Host／Center の側は #89 の範囲 |
| Basic 無効・2FA・WebAuthn を回避せず未対応と明示 | 5.5 | 書いた |
| 組織・権限・期限の未合意の項目を決めない | 10.3 | 未決として書き、暫定の扱いを区別した |
| #89 P-13・P-31 との差を差として明示、#47 の変更を作らない | 5.7 | 書いた |
| #102 の最小条件と #45 の差分を 1 対 1 で | 9.1〜9.3 | 書いた |

付録 A は第 3 版のままである。A.1 の葉の手順の案と A.2 の条件の候補のうち、refresh に依る物（A-04・A-05・A-06・A-08・A-09）は、第 4 版の `credentials` には当たらない。利用の側の正は #107 の仕様である。

## 付録 A. #107 へ渡す調査の根拠と案（この文書の仕様ではない）

範囲の分離（`bb-bjwt0d`）の前に書いた、利用の側の内容である。#107 が重ねて調べずに使えるよう残す。ここにある【提案】と条件の候補は、#107 の仕様で決めるまで確定でない。現行の葉の入出力と token の参照の事実は 2 章、操作別の scope は 3.2 にある。

### A.1 葉の手順の案と認証 header の根拠

【設計案】図 7 章、#89 5.9: Server が `(scopeId, "gitea", targetKey)` で `get` し、登録済みの時だけ葉を起こし、stdin の 1 行の JSON `{"credentialRef":"gitea","credentials":{…}}` で渡す（#89 P-27 の確定）。未登録の時、葉は起きない（`not_registered`）。

【提案】葉（`gitea repo create`・`gitea release create`）:

1. stdin の JSON を読む。`credentialRef` が `gitea` で、`credentials` が 6.2 の型（`version` が 1）である事を確かめる。違えば失敗とし、API を呼ばない。
2. `--url` を 6.1 で正規化し、`credentials.url` と一致する事を確かめる。違えば失敗とし、token を送らない（別の対象への流用の禁止。図 3 章）。
3. その操作に要る scope（5.2 の表）が `credentials.scopes` に含まれる事を確かめる（`write:` は同じカテゴリの `read:` を満たす）。足りなければ失敗とし、API を呼ばない。結果は、再登録（操作の選び直し）が要る事を示す。
   - `gitea release create`: `write:repository`。
   - `gitea repo create`: owner が本人か organization かは `GET /user` の後で決まる（2 章）。API を呼ぶ前に、`read:user`・`write:repository` と、`write:user` か `write:organization` の少なくとも一方がある事を確かめる。`GET /user` の後、本人の配下なら `write:user`、organization の配下なら `write:organization` がある事を確かめ、無ければ失敗とし、作成の POST を呼ばない。
4. 期限を確かめる（8 章）。
5. API を呼ぶ。呼ぶ API と分岐は現行のまま（2 章）。

- token を argv・env・出力に載せない。`git credential fill`・環境変数・host の既存の認証へ fallback しない（現行の server 起動の時の扱いと同じ）。
- Server の外で直接起こした時の現行の `git credential fill` の経路を残すかは、この文書は決めない（#99 の範囲の外）。

【事実】現行の header は `Authorization: token <値>` である（2 章）。Gitea の API の認証は、`Authorization` header が空白で 2 つに分かれ、1 つ目が `token` か `bearer` の時、2 つ目を token として取り出す。`v1.23.0` は `token`（この綴りだけ）と `bearer`（大文字小文字を問わない）、`v29.0.0` は両方とも大文字小文字を問わない（[oauth2.go `v1.23.0`](https://github.com/go-gitea/gitea/blob/v1.23.0/services/auth/oauth2.go#L100-L105)、[oauth2.go `v29.0.0`](https://github.com/go-gitea/gitea/blob/v29.0.0/services/auth/oauth2.go#L98-L103)、[httpauth.go `v29.0.0`](https://github.com/go-gitea/gitea/blob/v29.0.0/modules/auth/httpauth/httpauth.go#L26-L47)）。

【提案】header は現行の `Authorization: token <値>` のままにする。【未確定】この形で OAuth の access token が実機で通る事は確かめていない。中間の版は読んでいない（Q7）。

### A.2 試験条件の候補

合成の認可先に、repo・release の API を模した応答を足して使う想定である。

| ID | 条件 | 期待する結果 | 節 |
|---|---|---|---|
| A-01 | 実行: `credentials.url` と違う `--url` で `gitea release create` | 失敗。認可先へ token を送らない | A.1 |
| A-02 | 実行: `scopes` が `read:user write:repository` の資格情報で `gitea repo create` | 失敗（scope の不足、再登録が要る）。認可先へ何も送らない | A.1 |
| A-03 | 実行: `scopes` が G-11 の資格情報で、owner が本人の `gitea repo create`。`expires_at` は未来で、合成の認可先は `GET /user`・`POST /user/repos` に正常に応じる | `GET /user`、`POST /user/repos` を呼び、成功 | A.1 |
| A-04 | 実行: `expires_at` が過去で `refresh_token` がある。認可先は refresh に応じ、新しい token での API は成功する | refresh を 1 回行い、新しい token で API を呼び、成功。file を書かない | 8 |
| A-05 | 実行: `expires_at` が過去で `refresh_token` が無い。`expires_at` が過去で `refresh_token` があり、refresh が 400 を返す（各 1 件） | 失敗（再登録が要る）。API を古い token で呼ばない | 8 |
| A-06 | 実行: API が 401 を返し、refresh の後も 401 | 失敗。refresh は 1 回だけ | 8 |
| A-07 | 実行: stdin が空、`credentialRef` が `gitea` で無い、`version` が 2（各 1 件） | 失敗。認可先へ何も送らない。`git credential fill` を呼ばない | A.1 |
| A-08 | 実行: `expires_at` は未来。API が 1 回目に 401 を返し、認可先は refresh に応じ、新しい token では成功する | refresh を 1 回行い、新しい token で API を呼び直し、成功。file を書かない | 8 |
| A-09 | 実行: `expires_at` が過去で `refresh_token` がある。client の設定が無い | 失敗。API を古い token で呼ばない | 8 |
