# Gitea 個別登録フロー詳細仕様

対象: [#99](https://github.com/agent-hand/superbash/issues/99)（#80 項目 8。Gitea 個別側だけ）。第 2 版、2026-12-31。

- 版: 第 1 版は commit `ea1db52`。第 2 版（この版）は、第 1 版のケース点検（読取りだけのサブエージェント。範囲を縮める前の版を対象にした）の結果のうち、登録の側に当たる物を反映した。新しい調査・仕様の追加は無い。直した所: 5.3 の 2（空の時の `reason`）・4（照合の相手）・`code_verifier` の出力先、5.5 の禁止の対象、8 章の `true` の instance の記述と否定条件の 2 つ目、G-17、G-23、G-30〜G-34 の追加（本文に既にある振る舞いの条件）、付録 A の A-03〜A-05 の前提。

- 範囲: 登録のフロー、登録の結果の `credentials` の型と `target`、期限と refresh、登録の時に要る権限まで（#99 の本文、Board の指示 `bb-bjwt0d`、送り主 sam-http）。通常のコマンドが登録済みの資格情報を使う側の詳細は [#107](https://github.com/agent-hand/superbash/issues/107) の仕様で決める。この文書は、その接点（6 章・7 章）と、#107 へ渡す調査の根拠（付録 A）だけを持つ。
- 基準図: [credential-sequence.md `b4774e9`](https://github.com/agent-hand/superbash/blob/b4774e9dd9570b8abba5487bb8fb1e037231706b/docs/specs/credential-sequence.md)（以下「図」）の 2〜4 章・7 章。
- 共通 I/F: #89 `docs/specs/credential-interface.md`（第 12 版、`41a857d`。契約は Sam の技術レビューで承認済みと同書にある。本人の ADR 合意とは別）、#88 `docs/specs/oauth-authorization-flow.md`（第 6 版、`8fc2809`）。どちらも未 merge の branch の版である。この文書は共通 I/F を変えない。共通側に無くて個別側に要る事は 10 章に未確定として書く。
- 現行コードの基点: `fcd3e4b`（この branch の起点、`origin/develop`）。
- この文書は仕様案である。製品コード・試験コードは変えていない。実際の Gitea への認可・token の発行・API の実行はしていない。Secret は使っていない。

印の意味: 【事実】は読んだコード・公式ソースにある事。【設計案】は図にある事。【提案】は図に無く、この文書が足した案。【未確定】は根拠が足りず決めていない事。

## 1. 範囲

- 含む: Gitea の登録（URL の入力 → scope の選択 → WebView での認可 → callback → code の交換 → `completed`）の個別コマンドの側の I/F、`target` と `credentials` の型、登録の時に要る権限、期限と refresh、登録の試験条件。
- 含まない: 共通側（Server・共通 App・CredentialManager・Host の WebView）の仕様、GitHub・npm、通常のコマンド（`gitea repo create`・`gitea release create`）が資格情報を使う側の詳細（#107）、製品実装、試験コード、実機での実証。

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
| OAuth・PKCE・callback・client の設定 | 無い | #88 3 章の検索結果（`oauth` などの語が製品コードに 0 件） |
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

【未確定】`v1.23.0` より後で `v29.0.0` より前の版の scope の要件、organization の repo の作成の要件が変わった版。各操作が実機で通る事。

### 3.3 organization・repository への限定（E1）

【事実】読んだ `v1.23.0`・`v29.0.0` の OAuth の scope には、特定の organization・repository を名前や ID で指定して限定する仕組みが無い。scope は決まったカテゴリの集合で、grant は利用者・Application・scope を持ち、対象の repo の一覧を持たない（[scope parser](https://github.com/go-gitea/gitea/blob/v29.0.0/models/auth/access_token_scope.go#L247-L272)、[grant](https://github.com/go-gitea/gitea/blob/v29.0.0/models/auth/oauth2.go#L516-L528)）。Application を organization の所有で登録しても、その organization だけへの限定にはならない。

結論: 取得した token は、認可した利用者が届く全ての organization・repository に、選んだカテゴリの範囲で効く。この文書は、org 単位の限定を約束しない。

### 3.4 endpoint・client・期限

【事実】`v29.0.0`。

- 認可 `/login/oauth/authorize`、token `/login/oauth/access_token`（[web.go](https://github.com/go-gitea/gitea/blob/v29.0.0/routers/web/web.go#L605-L624)）。
- public client は PKCE が必須で、`S256` を受ける。confidential client は、交換と refresh に client secret が要る（[oauth2_provider.go](https://github.com/go-gitea/gitea/blob/v29.0.0/routers/web/auth/oauth2_provider.go#L288-L324)）。
- 登録した redirect URI との比較は、ASCII の小文字化と末尾の `/` 1 つの除去の後で行う。交換の時の `redirect_uri` は、認可要求の値と文字列で一致しなければならない（[oauth2.go](https://github.com/go-gitea/gitea/blob/v29.0.0/models/auth/oauth2.go#L176-L217)、[交換](https://github.com/go-gitea/gitea/blob/v29.0.0/routers/web/auth/oauth2_provider.go#L709-L719)）。
- 既定の期限: access token 3600 秒、refresh token 730 時間、`INVALIDATE_REFRESH_TOKENS=false`（[app.example.ini](https://github.com/go-gitea/gitea/blob/v29.0.0/custom/conf/app.example.ini#L624-L664)）。`true` の時、使った refresh token は再び使えない。値は instance の設定で変わる。
- refresh の要求に scope の欄は無い。保存済みの grant で再発行する。
- OAuth Application は、利用者の設定・organization の設定・管理者の画面、または `POST /api/v1/user/applications/oauth2` で登録する。名前と redirect URI が要る。client ID は登録の後に Gitea が作る。provider は `[oauth2] ENABLED=false` で無効にできる（既定は有効）。

【未確定】Forgejo の仕様と Gitea との差。今回の一次情報では読んでいない。同じとも違うとも扱わない。

## 4. 宣言（manifest）

【設計案】図 4.1。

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

- 初期画面の欄は `url` だけである。Token・password の欄は無い（#89 P-13 の確定）。
- Gitea の登録は、どの step でも `password` 型の欄を返さない【提案】。
- 論理コマンド名 `gitea credential register` と `stdinJson` は現行のまま使う。stdin の中身は、現行の `{url, token}` から #89 5.4 の `RegistrationRequest` へ置き換わる。現行の `{url, token}` の形は受けない。

実行する側の宣言（#89 P-12。形は第 12 版で確定: 葉の command の要素に `targetBinding: {credentialRef, targetArg?}`）の中身は #107 で決める。接点として要る事は 7 章に書く。

## 5. 登録の個別 I/F（T2）

型は図 3 章の `RegistrationRequest`・`RegistrationStep` である。この章は Gitea の中身だけを決める。

```mermaid
sequenceDiagram
    participant S as Superbash Server
    participant G as gitea credential register
    participant C as OAuth client の設定
    participant P as Gitea
    S->>G: begin(input={url}, context={registrationId,state,callbackUrl})
    G->>G: url を検査・正規化（6.1）
    G->>C: 正規化した url の client の設定を引く
    G->>P: GET /api/v1/version
    G-->>S: input(scope 選択の画面定義, context)
    S->>G: resume(event=input{features}, context, start)
    G->>G: 選択値を検査、scope を決定、PKCE を作成
    G-->>S: interaction(認可 URL, wait=callback, context)
    S->>G: resume(event=callback{code}, context, start)
    G->>P: POST /login/oauth/access_token
    G->>P: GET /api/v1/user
    G-->>S: completed(target, credentials)
```

### 5.1 `begin`

入力: `input.url`、`context.registrationId`・`context.state`・`context.callbackUrl`。

順に行う。最初に合わなかった所で `failed` を返す。

1. `input` の key が `url` だけである事。違えば `failed`（`invalid_input`）。
2. `url` を 6.1 の規則で検査し、正規化する。合わなければ `failed`（`invalid_url`）。
3. `context.callbackUrl` がある事。無ければ `failed`（`client_config_missing`）。
4. 正規化した URL に対応する OAuth client の設定（5.5）を引く。無い、または `client_id` が無ければ `failed`（`client_config_missing`）。
5. 設定の `redirect_uri` が `context.callbackUrl` と文字列で一致する事。違えば `failed`（`callback_mismatch`）。
6. 【提案】`GET <base>/api/v1/version` を呼び、版が `1.23.0` 以上である事を確かめる（3.1。それより前の版は OAuth の token に scope が効かず、全アクセスになる）。応答が得られない、版を読めない、`1.23.0` より前の時は `failed`（`unsupported_version`）。比較は数値の major・minor・patch で行う（`28.0.0` は `1.27.3` より新しい）。
7. `input` を返す（5.2）。

`begin` は、認可 URL を作らない。`begin` の `context.state` は認可 URL に使わない（認可 URL には、5.3 の `resume` の `start.state` を使う。#89 P-18）。

【未確定】6 の版の判定。`GET /version` は scope が要らないが、instance がログインを必須にしている時の応答、Forgejo が返す版の文字列は読んでいない。判定できない instance を断る事でよいかは Q4。

### 5.2 scope の選択（`input`）

【提案】返す画面定義:

```json
{
  "kind": "input",
  "screen": {
    "title": "Gitea で許可する操作",
    "fields": [{
      "name": "features", "label": "利用する操作", "type": "multiselect", "required": true,
      "options": [
        {"value":"repo_user","label":"自分の配下に repository を作る"},
        {"value":"repo_org","label":"organization の配下に repository を作る"},
        {"value":"release","label":"release を作り asset を上げる"}
      ]
    }]
  },
  "context": {"v":1, "base":"<正規化した URL>"}
}
```

選択値と要求する scope（3.2 の `v29.0.0` の表から）:

| 選択値 | 使う葉と API | 要求する scope |
|---|---|---|
| `repo_user` | `gitea repo create`: `GET /user`、`POST /user/repos` | `write:user`、`write:repository` |
| `repo_org` | `gitea repo create`: `GET /user`、`POST /orgs/{org}/repos` | `read:user`、`write:organization`、`write:repository` |
| `release` | `gitea release create`: `POST …/releases`、`POST …/assets` | `write:repository` |
| （常に足す） | 5.4 の検証: `GET /user` | `read:user` |

- 要求する scope は、選んだ値の scope の和集合に `read:user` を足した物である。`write:user` がある時は `read:user` を付けない（含まれる）。並びは固定の順（上の表の scope の名前の昇順）にする。
- この対応は個別コマンドが持つ。Server は選択肢の意味を知らない（図 4.3）。
- `write:user` は、利用者の設定の変更も許すカテゴリである。Gitea は自分の配下の repo の作成にこれを求めるので、狭められない。画面の label でこれを隠さない【未確定】（label の文は Q6）。
- `v1.23.0` では `POST /orgs/{org}/repos` に `write:repository` は要らないが、版で要求を変えない（多めに要求する側に倒す）【提案】。

### 5.3 `resume`（`event.type: input`）

入力: `event.values.features`（文字列の配列）、`context`（5.2 の値）、`start`（`registrationId`・新しい `state`・`callbackUrl`）。

1. `features` が文字列の配列で、1 つ以上あり、全て 5.2 の選択値である事。違えば `failed`（`invalid_scope_selection`）。Server も候補との一致を検査する（#89 P-29）が、個別コマンドは自分でも検査する。
2. scope を決める。**scope が空の認可 URL を作らない**（E2）。和集合が空になる時は `failed`（`invalid_scope_selection`）とし、`interaction` を返さない。OIDC の scope（`openid` など）だけの要求もしない。`all` と `public-only` は要求しない。
3. PKCE の `code_verifier`（推測の難しい値）と `code_challenge`（`S256`）を作る。
4. client の設定を引き直し、5.1 の 4・5 を再び確かめる。5 の照合の相手は `start.callbackUrl` である（`context` に `callbackUrl` は無い）。合わない時の `reason` は 5.1 と同じである。
5. 認可 URL を作る: `<base>/login/oauth/authorize?client_id=…&redirect_uri=…&response_type=code&scope=<空白でつないだ scope>&state=<start.state>&code_challenge=…&code_challenge_method=S256`。
6. `{kind:"interaction", url, wait:{type:"callback"}, context:{v:1, base, scopes, code_verifier, redirect_uri}}` を返す。

- `url` は、正規化した `base` に `/login/oauth/authorize` を足した物だけである。これが、Gitea の「provider の正規の URL」（#89 P-21）である。scheme は `base` と同じ（`http` もあり得る）。
- `code_verifier` は `context` に入れる。`context` 以外（stderr、`failed` の `reason`、log、`completed` の `credentials`）に出さない。`context` は Server の memory だけに置かれ、UI へ出ない（図 3 章）。個別コマンドは process をまたいで状態を持たない。

### 5.4 `resume`（`event.type: callback`）

入力: `event.params`（callback の query。`state` は Server が照合して除いた後の物。#89 P-19）、`context`（5.3 の値）。

1. `params.error` がある時は `failed`（`authorization_denied`）。`params.code` が無い時は `failed`（`callback_invalid`）。
2. `POST <base>/login/oauth/access_token` に、`grant_type=authorization_code`・`code`・`redirect_uri`（`context` の値。認可 URL と同じ文字列）・`client_id`・`code_verifier` を送る。confidential client の時は client secret も送る。redirect は追わない。status が 200 でない、応答に `access_token` が無い時は `failed`（`exchange_failed`）。
3. `GET <base>/api/v1/user` を、得た access token で呼ぶ。200 で `login` が文字列である事を確かめる。違えば `failed`（`verification_failed`）。これが「当該インスタンスの資格情報である事」の検証である（図 4.3）。
4. `completed` を返す（6.2）。

- 取得した token を、stdout の `completed` の `credentials` 以外（stderr、`failed` の `reason`、log）に出さない。
- 個別コマンドは保存しない。file を書かない（図 3 章）。
- `event.type: poll` の `resume` は Gitea では使わない。来た時は `failed`（`invalid_input`）。

【事実】token の応答の型は、`v29.0.0` では `access_token`・`token_type`・`expires_in`・`refresh_token`・`id_token`（任意）・`scope`（任意）を持ち、`scope` には grant の scope を正規化した値が入る（[access_token.go `v29.0.0`](https://github.com/go-gitea/gitea/blob/v29.0.0/services/oauth2_provider/access_token.go#L76-L83)、[同 L285-L287](https://github.com/go-gitea/gitea/blob/v29.0.0/services/oauth2_provider/access_token.go#L285-L287)）。`v1.23.0` の応答の型に `scope` は無い（[access_token.go `v1.23.0`](https://github.com/go-gitea/gitea/blob/v1.23.0/services/oauth2_provider/access_token.go#L66-L72)）。

【未確定】応答に `scope` がある版で、要求した scope と照合する方法（Q5）。正規化の規則（`Normalize`）は読んでいないので、文字列の比較でよいかは決めていない。`scope` が無い版（`v1.23.0`）では、要求した scope が付いた事を登録の時に確かめる方法は無い。交換の body の形式（form か JSON か）は、実装の時に公式ソースで決める。

### 5.5 OAuth Application の設定と不足の時（E2）

【事実】Gitea では、instance ごとに OAuth Application を前もって登録し、redirect URI を登録しなければならない（3.4）。URL の入力だけで client ID は作れない。

【設計案】図 4.2・4.3: client の情報は個別コマンドが解決する。設定の取得経路が無い対象は未登録とする。個別コマンドが持つ設定の知識は、資格情報の保存先とは別である。

【提案】設定の 1 件:

| key | 必須 | 内容 |
|---|---|---|
| `instance` | 必須 | 6.1 で正規化した URL。これで引く |
| `client_id` | 必須 | Gitea が作った client ID |
| `redirect_uri` | 必須 | Gitea の Application に登録した値。Server の `callbackUrl` と同じ文字列 |
| `client_secret` | 任意 | confidential client の時だけ |

- 不足の時は `failed` を返す。Token の入力へ fallback しない。host の `git credential`・環境変数の token へ fallback しない。
- `client_secret` を、`completed` の `credentials`・`context`・出力に入れない。`client_id` と `redirect_uri` は認可 URL に出る値で、`redirect_uri` は `context` にも入れる（5.3）。`instance` は `target`・`credentials.url` と同じ値である（6.2）。
- Application の登録（Gitea の画面・API の操作）は、設定する人が行う。登録コマンドは Application を作らない。

【未確定】設定の置き場と、設定する手順（Q1）。図は「登録済みclient設定」とだけ書く。#88 P-HK-13 は、引き方を個別の command の事とする。public client（PKCE だけ）と confidential client のどちらを標準にするか（Q2）。

### 5.6 `failed` の `reason`

【提案】個別コマンドは、次の固定の語だけを `reason` に入れる。URL・入力の値・Gitea の応答の文を入れない。Server はこれを画面・model へそのまま出さない（#89 P-22）。

`invalid_input`・`invalid_url`・`client_config_missing`・`callback_mismatch`・`unsupported_version`・`invalid_scope_selection`・`authorization_denied`・`callback_invalid`・`exchange_failed`・`verification_failed`。

## 6. target と credentials（T3）

### 6.1 URL の検査と正規化、`target`

【提案】登録（`input.url`）と実行（`--url`）で同じ規則を使う（#89 P-2 の確定: 規則は個別仕様で固定する）。

1. WHATWG の URL として読める事。scheme は `http` か `https`。
2. userinfo・query・fragment があれば断る。host が空なら断る。
3. 正規化した値は `<scheme>://<host>[:<port>]<path>` である。scheme と host は小文字（URL の parser による）。既定の port（`http` の 80、`https` の 443）は付けない。path は末尾の `/` を全て除く。path が `/` だけの時は空にする。

- `target` は、この正規化した値である。`https://Git.Example.com/`・`https://git.example.com:443` は、どちらも `https://git.example.com` になる。
- `http://…` と `https://…`、port の違い、path の違いは、別の `target` である。
- `base` は `target` と同じ値で、API は `<base>/api/v1/…`、認可は `<base>/login/oauth/…` である。

現行との差【事実】: 現行の登録は protocol と host だけを接続先とし、path を使わない（2 章）。【未確定】sub path で動く instance を別の対象として分ける上の規則でよいか（Q3）。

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
    "refresh_token": "…",
    "expires_at": "2026-12-31T02:00:00Z",
    "scopes": ["read:user","write:repository"],
    "login": "alice"
  }
}
```

| key | 必須 | 内容 |
|---|---|---|
| `version` | 必須 | 型の版。1 |
| `url` | 必須 | `target` と同じ値 |
| `access_token` | 必須 | 交換で得た値 |
| `refresh_token` | 任意 | 応答にある時だけ |
| `expires_at` | 任意 | 応答の `expires_in` から作った UTC の時刻。無い時は付けない |
| `scopes` | 必須 | 認可 URL で要求した scope |
| `login` | 必須 | 5.4 の `GET /user` の `login` |

- `credentials` は JSON の object で、型は個別仕様が決める（#89 P-11 の確定）。
- client secret、`code_verifier`、認可 code、`state` を入れない。

### 6.3 共通保存と個別利用の境界（E2）

| 事 | 共通側（Server） | Gitea 個別コマンド |
|---|---|---|
| 登録 ID・`state` の発行と照合、callback の受領、期限、取消 | する | しない |
| URL の検査、client の設定の解決、scope の候補と決定、認可 URL、PKCE、交換、検証 | しない | する |
| `scopeId`・`targetKey` の決定、`put`・`get`、保存先 | する | しない（保存先を知らない） |
| `target`・`credentials` の中身 | 中を読まない（`target` を入力と照合してキーにする） | 決める |
| 実行の時の Gitea の API、期限の判定、refresh | しない | する |

## 7. 登録と利用の接点（#107 へ渡す事）

通常のコマンドが資格情報を使う側の詳細は #107 で決める。この文書が接点として固定するのは次である。

- 資格情報の名前: `credentialRef` は `gitea`（4 章）。
- 対象: `target` は 6.1 で正規化した URL である。実行の側は、対象を指す値を同じ 6.1 の規則で正規化する（#89 P-2・P-12 の確定: 登録と実行の両方で一致する規則を個別仕様で固定する）。
- 型: `credentials` は 6.2 の型（`version` は 1）である。実行の時は、stdin の 1 行の JSON `{"credentialRef":"gitea","credentials":{…}}` で渡される（#89 P-27 の確定）。
- 権限: `credentials.scopes` は、認可 URL で要求した scope である。操作ごとに要る scope は 3.2 と 5.2 にある。
- 期限: `expires_at`・`refresh_token` の意味と refresh の条件は 8 章にある。

## 8. 期限・refresh・否定条件（T3）

この章は、登録が返す `expires_at`・`refresh_token` の意味と、利用の側が守る条件を定める。葉の中の手順の詳細と、実行の時の試験条件は #107 で決める（候補は付録 A.2）。

【事実】既定では access token は 3600 秒で切れる（3.4）。#89 U-10 の確定: provider の期限・refresh は個別の定義で扱い、期限の失効を成功として扱わない。#89 には、実行の時に葉が資格情報を書き換える I/F が無い（登録の `put` だけである）。

【提案】

- 葉は、`expires_at` が現在の時刻より前（余裕 60 秒）の時、または API が 401 を返した時、`refresh_token` があれば `POST <base>/login/oauth/access_token`（`grant_type=refresh_token`、`refresh_token`、`client_id`、confidential の時は client secret）で新しい access token を得て、その実行の中だけで使う。401 による取り直しは 1 回だけである。
- 葉は、新しい token を保存しない（保存は共通側だけ。6.3）。
- refresh が失敗した時、`refresh_token` が無い時、取り直した後も 401 の時は、失敗とする。結果は再登録が要る事を示す。成功として扱わない。他の認証へ fallback しない。
- refresh には client の設定（5.5）が要る。実行の時に設定が無ければ失敗とする。

【未確定】（Q8）上の案は、`INVALIDATE_REFRESH_TOKENS=false`（既定）の instance で、refresh token の期限（既定 730 時間）まで動く。`true` の instance では、1 回目の refresh で保存済みの refresh token が無効になり、葉は新しい値を保存できないので、2 回目から失敗する。これを解くには、実行の時に更新した資格情報を共通側へ返す I/F が要るが、#89 に無い。この文書は共通 I/F を足さない。決まるまで、`true` の instance では、保存済みの access token の期限（instance の設定による。既定は 3600 秒）が切れた後、refresh で動くのは 1 回の実行だけで、その次の実行から再登録が要る。

否定条件（してはならない事）:

- scope を省いた認可 URL、OIDC の scope だけの認可 URL を作らない。
- Token・password の入力欄を作らない。入力された値を token として `credentials` に入れて `completed` を返さない（`access_token` は 5.4 の交換で得た値だけである。`url` は入力を 6.1 で正規化した値で、これは入れる）。
- client の設定が無い時に、他の取得方法へ fallback しない。
- 版を確かめられない instance、`1.23.0` より前の instance を登録しない（Q4）。
- 登録コマンドが保存・配置をしない。葉が保存先を読まない。
- 別の `target` の資格情報で API を呼ばない。
- org・repo 単位に限定された token であると表示・記録しない（3.3）。
- 期限切れ・refresh の失敗・scope の不足を成功にしない。

## 9. 試験条件（T3）

合成の認可先（Gitea の `/api/v1/version`・`/login/oauth/authorize`・`/login/oauth/access_token`・`/api/v1/user` を模した loopback の HTTP server）だけを使う。実際の Gitea、実際の token は使わない。この文書は条件だけを決め、試験コードは書かない。共通側の条件（state の照合、期限、取消、別接続）は #89 の T-xx にあり、ここに書かない。通常のコマンドの利用の側の条件は #107 で決める（候補は付録 A.2）。

前提: 合成の認可先の版は `1.23.0`、client の設定は `instance`=合成の URL・`client_id`=c1・`redirect_uri`=`callbackUrl` と同じ値。

| ID | 条件 | 期待する結果 | 節 |
|---|---|---|---|
| G-01 | `begin`（`url` は合成の URL） | `input`。欄は `features`（`multiselect`、必須、候補 3 つ）。認可先への要求は `GET /api/v1/version` だけ | 5.1、5.2 |
| G-02 | `begin` の `input` に `token` の key がある | `failed`（`invalid_input`）。認可先へ何も送らない | 5.1 |
| G-03 | `url` が `ftp://…`、userinfo 付き、query 付き、fragment 付き、URL で無い（各 1 件） | どれも `failed`（`invalid_url`）。認可先へ何も送らない | 5.1、6.1 |
| G-04 | `context.callbackUrl` が無い | `failed`（`client_config_missing`） | 5.1 |
| G-05 | その URL の client の設定が無い | `failed`（`client_config_missing`）。`input` を返さない | 5.1、5.5 |
| G-06 | 設定の `redirect_uri` が `callbackUrl` と 1 字違う | `failed`（`callback_mismatch`） | 5.1 |
| G-07 | 認可先の版が `1.22.6` | `failed`（`unsupported_version`） | 5.1 |
| G-08 | 認可先の版が `28.0.0` | `input`（`1.27.3` より新しいと判定する） | 5.1 |
| G-09 | `/api/v1/version` が 404、または版の文字列を読めない | `failed`（`unsupported_version`） | 5.1 |
| G-10 | `resume`（input、`features`=[`release`]） | `interaction`、`wait` は `callback`。`url` の `scope` は `read:user write:repository`、`state` は `start.state`、`code_challenge_method` は `S256`、`redirect_uri` は設定の値 | 5.3 |
| G-11 | `features`=[`repo_user`] | `scope` は `write:repository write:user`（`read:user` を付けない） | 5.2 |
| G-12 | `features`=[`repo_org`] | `scope` は `read:user write:organization write:repository` | 5.2 |
| G-13 | `features`=[`repo_user`,`repo_org`,`release`] | `scope` は `write:organization write:repository write:user` | 5.2 |
| G-14 | `features`=[]、`features`=[`admin`]、`features` が文字列（各 1 件） | どれも `failed`（`invalid_scope_selection`）。`interaction` を返さない | 5.3 |
| G-15 | G-10〜G-13 の全ての `url` | `scope` の query が空で無い。`all`・`public-only`・`openid` を含まない。`url` は `<base>/login/oauth/authorize` で始まる | 5.3、8 |
| G-16 | G-10 の `begin` と `resume` で `state` が違う値 | 認可 URL の `state` は `resume` の `start.state` | 5.1、5.3 |
| G-17 | G-10 の続きの `resume`（callback、`code` あり）。認可先は token を返し、`GET /api/v1/user` は 200 で `login` は文字列 | `completed`。`target` は正規化した URL。`credentials` は 6.2 の型で、`scopes` は G-10 の要求と同じ。認可先が受けた交換の要求の `code_verifier` は、認可 URL の `code_challenge` に対応し、`redirect_uri` は認可 URL と同じ文字列 | 5.4、6.2 |
| G-18 | callback の `params` に `error=access_denied` | `failed`（`authorization_denied`）。交換の要求を送らない | 5.4 |
| G-19 | callback の `params` に `code` も `error` も無い | `failed`（`callback_invalid`） | 5.4 |
| G-20 | 交換が 400 を返す。交換の応答に `access_token` が無い（各 1 件） | `failed`（`exchange_failed`） | 5.4 |
| G-21 | 交換は成功し、`GET /api/v1/user` が 401 | `failed`（`verification_failed`）。`completed` を返さない | 5.4 |
| G-22 | `resume`（`event.type: poll`） | `failed`（`invalid_input`） | 5.4 |
| G-23 | G-01〜G-22・G-28 の全ての stdout・stderr | 合成の token の値は `completed` の `credentials` だけにある。`code_verifier` の値は `interaction` の `context` だけにある。client secret の値はどこにも無い。`failed` の `reason` は 5.6 の語だけ | 5.3、5.4、5.5、5.6、6.2 |
| G-24 | G-17 の間の登録コマンドの file の書込み | 無い | 5.4、6.3 |
| G-25 | `url` が `https://H/`、`https://H:443`、`HTTPS://h`（H は同じ host） | `target` はどれも同じ値 | 6.1 |
| G-26 | `url` が `http://H` と `https://H`、`https://H` と `https://H/gitea` | それぞれ別の `target` | 6.1 |
| G-27 | `begin` の後に client の設定を消し、`resume`（input、`features`=[`release`]） | `failed`（`client_config_missing`）。`interaction` を返さない | 5.3 |
| G-28 | 設定に `client_secret` がある（confidential client）。`resume`（callback、`code` あり） | 交換の要求に client secret がある。`completed` の `credentials` に client secret の値が無い | 5.4、5.5、6.2 |
| G-29 | 交換の応答に `expires_in` と `refresh_token` が無い | `completed`。`credentials` に `expires_at` と `refresh_token` が無い | 5.4、6.2 |
| G-30 | 設定に `client_id` が無い | `failed`（`client_config_missing`）。`input` を返さない | 5.1 |
| G-31 | `resume`（input）で、設定の `redirect_uri` が `start.callbackUrl` と 1 字違う | `failed`（`callback_mismatch`）。`interaction` を返さない | 5.3 |
| G-32 | callback の `params` に `error` と `code` の両方がある | `failed`（`authorization_denied`）。交換の要求を送らない | 5.4 |
| G-33 | 交換は成功し、`GET /api/v1/user` が 200 で `login` が文字列で無い | `failed`（`verification_failed`）。`completed` を返さない | 5.4 |
| G-34 | `url` が `http://H:80` と `http://H`、`https://H/gitea//` と `https://H/gitea` | それぞれ同じ `target` | 6.1 |

実機でしか確かめられない事（この文書の試験条件の外。未実施）: 3.2 の scope で各操作が実際に通る事、Host の WebView で Gitea の認可の画面が開く事、callback が Server に届く事。

## 10. 未確定の事項

| ID | 事 | 作成者の案 |
|---|---|---|
| Q1 | OAuth client の設定の置き場と設定の手順（5.5） | host の側の設定として持ち、manifest に実値を書かない。置き場は実装の前に決める |
| Q2 | public client（PKCE だけ）と confidential client のどちらを標準にするか | public client。client secret を持たずに済む |
| Q3 | `target` に path を含める事（6.1）。現行は protocol と host だけ | 含める |
| Q4 | 版の判定（5.1 の 6）。判定できない instance・`1.23.0` より前を断る事。Forgejo の扱い | 断る。Forgejo は未確認のまま対象にしない |
| Q5 | 付いた scope を登録の時に確かめる方法（5.4）。応答の `scope` は `v29.0.0` にあり、`v1.23.0` に無い | 応答に `scope` がある時は要求と照合し、無い時は要求した scope を `scopes` に記録するだけとする。照合の方法は、正規化の規則を読んでから決める |
| Q6 | 選択肢の label の文と、`write:user` の範囲の見せ方（5.2） | 実装の前に決める |
| Q7 | 実行の時の認証 header の形（付録 A.1。決めるのは #107）。`token <値>` は `v1.23.0`・`v29.0.0` のソースでは受ける。実機は未確認 | 現行の `Authorization: token <値>` のまま |
| Q8 | `INVALIDATE_REFRESH_TOKENS=true` の instance での refresh（8 章）。共通側に更新の I/F が無い | #89 の側の判断を待つ。この文書は I/F を足さない |
| Q9 | `v1.23.1`〜`v28.x` の scope の要件、実機での各操作 | 実証の時に確かめる |

## 11. 終了条件との対応

#99 の本文（範囲を縮めた後）の終了条件による。

| 終了条件 | 節 | 状態 |
|---|---|---|
| E1 公式根拠と未確認点明記 | 3 章、10 章の Q4・Q5・Q9 | 公開の文書とソースの読取りまで。実機は未実施 |
| E2 初期入力、個別 step、公式 WebView、Token 手入力なし、共通保存への引渡し | 4、5.1〜5.5、6.2、6.3 | 書いた。Q1・Q2 は未確定。WebView での表示は実機で未確認 |
| E3 対象照合・不足/拒否・資格情報非露出の条件明記 | 5.4〜5.6、6.1、8、9 | 書いた。Q3・Q8 は未確定 |
| E4 Sam 承認の固定 SHA を登録試験/実装と #107 に引渡す | 7、付録 A | 未（Sam のレビューの前） |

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
