# ADR 0006: GitHub の対象一覧の取得に使う資格情報（提案）

- 状態: 提案（Sam の確認待ち。実装なし）
- 対象 Issue: #230
- 記録日: 2027-01-01
- 基点: `750b7d1c`
- 関連: ADR 0001（保存キー）、`docs/specs/github-app-manifest-registration.md`（以下「登録仕様」）

## 1. 決まっている事

本人の発言（Sam の指示 bb-8hehgq と #230 の本文の引用による）:

- 「ログイン踏むのは構わないけど、それも含めてスコープで閉じないとNGだから」
- 「保持して良いんだけど、スコープで閉じろって言ったの」

この発言と Sam の指示から、次を前提とする。

1. 一覧を取る為のログインと、その資格情報の保持は許される。
2. 資格情報は、接続元キーと最上位 command `github` の 1 件の record に閉じる。別の接続元・別の command と共有しない。同じ利用者でも、別の接続元では改めて認可する。
3. 共有してよいのは、公式 OAuth App のクライアント定義（`client_id`）だけである。
4. 一覧用と操作用（Manifest で作る GitHub App）の資格情報は、用途を分ける。
5. 画面は、対象を 1 つ選ぶ → 操作を複数選ぶ → GitHub の画面、の順とする。

OAuth App の作成、実際の認可、秘密の配置は、この ADR の範囲に入れない。

## 2. 認証の経路

| 案 | client secret | 判断 |
|---|---|---|
| A. OAuth App の device flow | 不要（公式: 「The `client_secret` is not needed for the device flow.」） | **推奨** |
| B. OAuth App の web flow と PKCE | 必要（公式: PKCE を使っても必須の欄のまま） | 配布物へ秘密を入れる事になるので採らない |
| C. 共通の GitHub App の device flow | 不要 | user token で所属一覧がどこまで返るかを公式資料で確認できないので採らない |

案 A には、公式の注意がある。GitHub は、device flow は phishing に悪用されうるので「constrained environment (CLIs, IoT devices, or headless systems)」以外では有効にしない事を勧め、秘密を配れる場合は PKCE の方が望ましいと書いている。Superbash は利用者の端末や server で動く CLI の server で、秘密を配らない事が前提なので案 A を推す。採否は 8 章の判断 1 とする。

### 要求する scope

`read:org` だけ。公式の説明は「Read-only access to organization membership, organization projects, and team membership.」で、所属だけに限るより狭い scope は資料に無い。repository・release の操作には使えない。

### 使う API

| 要求 | 使う値 |
|---|---|
| `GET /user` | `login`・`id`（個人の候補と、保存した資格情報の持ち主の確認） |
| `GET /user/memberships/orgs?state=active` | `organization.login`・`organization.id`・`role` |

全 page を読む。読み切れない時は、途中までの一覧を出さずに失敗とする。

## 3. record の構造

保存キーは変えない（ADR 0001 D3）。既存の登録専用の欄 `registration` に、`accountLookup` を 1 つ足す。

```ts
type GithubRecord = {
  // 既存のまま: 操作用 GitHub App の資格情報
  kind: "github-app-user-token"; accessToken: string; /* ... */
  registration: {
    app: { slug: string; clientId: string; clientSecret: string; ownerLogin: string }; // 既存のまま
    accountLookup?: AccountLookup;                                                      // 追加
  };
};

type AccountLookup = {
  clientId: string;                 // 発行元の OAuth App。今の定義と違えば使わない
  userId: number;                   // 認可した利用者
  scopes: string[];                 // 応答で確かめた scope
  accessToken: string;
  accessTokenExpiresAt?: string;    // 期限の無い token なら省略
  refreshToken?: string;
  refreshTokenExpiresAt?: string;
};
```

- 候補の一覧と role は保存しない。使う度に取り直す。
- `accountLookup` が無い既存の record は、そのまま有効とする。移行の処理は要らない。
- `client_id` は秘密ではないので、GitHub の葉の定数として配る。

### 渡してよい所

| 場所 | `accountLookup` |
|---|---|
| 登録の開始の要求（`existing.registration`） | 渡す（既存の規則のまま） |
| 段間の `context`、登録の葉の process | 渡す |
| 通常の実行の葉 | **渡さない**。共通側の `without_registration` が `registration` ごと除く |
| 画面、道具の結果、model、log、argv、env、誤りの文 | **渡さない** |

共通側の保存・取得・除外は、今の実装のまま足りる。共通側は `accountLookup` という名前も中身も知らない。

## 4. 流れ

### 4.1 初回（record が無い）

| 順 | 葉の応答 | 内容 |
|---|---|---|
| 1 | `interaction`（poll） | `POST /login/device/code`。利用者は `https://github.com/login/device` で、画面に出た code を入れて認可する |
| 2 | `pending` または次へ | `authorization_pending` は同じ間隔、`slow_down` は応答の新しい間隔で待つ |
| 3 | `input` | token の scope と利用者を確かめ、個人と Organization の一覧を出す（1 つ選択） |
| 4 | `input` | 選んだ対象を見出しに出し、操作を選ぶ（複数選択） |
| 5 | `interaction` 以降 | 選んだ対象から Manifest の送り先を決める。以後は登録仕様 4 章の順 3〜6 のまま |
| 6 | `completed` | `registration.app` と `registration.accountLookup` を入れて 1 件で保存する |

- 順 3 の候補は、`context` に login・id・種類を持つ。送られた値が候補に無ければ `failed` とする。Manifest の送り先は、送られた値ではなく候補から作る。
- 登録の完了の時、install 先の account の id が、順 3 で選んだ候補の id と同じ事を確かめる。
- 保存は `completed` の 1 回だけのまま。途中で取消・失敗した時は、一覧用の token も保存されず、既存の record は変わらない。次の登録では、もう一度ログインする。

### 4.2 再認可（`registration.app` が在る）

登録仕様 4.2 のまま、同じ App で認可し直す。対象の選択には進まない。一覧用の token も使わない。`completed` では、受け取った `accountLookup` を変えずに入れ直す。

したがって、**今の規則のままでは、保存した一覧用の資格情報を使う場面が無い**。扱いは 8 章の判断 3 とする。

### 4.3 対象の選び直し（判断 3 で採る時だけ）

1. 保存済みの `accountLookup` の access token で一覧を取る。
2. 期限切れなら refresh token で更新する。
3. 更新できない、`401`、`clientId` の不一致、scope の不足の時は、同じ接続元の中で 4.1 の順 1 からログインし直す。別の接続元の資格情報は探さない。
4. 新しい登録が `completed` になった時に、record の全体を置き換える。それまでは前の record が有効である。

### 4.4 期限と失効

- 公式資料によると、2027-01-05 以降に登録する OAuth App は期限付きの token だけになる。access token は 8 時間、refresh token は使わないまま 6 か月で切れる。
- refresh を使うと前の refresh token は無効になる。更新した値は `completed` まで保存されないので、途中で失敗すると保存済みの token は使えなくなる。その時は 4.3 の 3 でログインし直す。
- 利用者は GitHub の設定で OAuth App の認可を取り消せる。葉から取り消す API は client secret が要るので、使わない。
- 一覧用の token の失効は、通常の `github` command の実行に影響しない。

## 5. 失敗の時の動き

| 事 | 動き |
|---|---|
| 利用者が認可を断る（`access_denied`） | `failed`（`authorization_denied`） |
| code の期限切れ（`expired_token`） | `failed`（`token_expired`）。自動でやり直さない |
| `device_flow_disabled`・`incorrect_client_credentials` | `failed`（`app_config_missing`） |
| scope に `read:org` が無い | `failed`（`permission_missing`） |
| 一覧を取れない、形が違う | `failed`（`verification_failed`）。個人だけの一覧に見せかけない |
| 所属する Organization が 0 件 | 個人だけの一覧を出す |

`failed` の理由は既存の語だけを使う。

## 6. 共通側に要る変更

1. 画面の表示の宣言（`display: "list"`・`submitLabel`）。どちらも省略でき、省略時は今の見た目のまま。
2. device flow の code の表示。`interaction` に省略できる欄 `userCode` を足し、共通 App が認可待ちの画面に出す。今の契約には、待ちの画面に値を出す欄が無い。採否は 8 章の判断 2 とする。

poll の待ち、`pending`、保存、`registration` の除外は、今の実装に在る。どちらの変更にも、provider の名前による分岐は入れない。

## 7. 検証の条件（全て合成。実 GitHub は使わない）

| 番号 | 条件 | 期待 |
|---|---|---|
| L-1 | 接続元 A で保存した後、接続元 B で登録を開始 | B の要求に A の値が無く、B はログインから始まる |
| L-2 | `accountLookup` の在る record で `github` の通常の command を実行 | 葉の stdin に `registration` と一覧用の token が無い |
| L-3 | `github` の record が在る状態で `gitea`・`npm` の登録と実行 | 一覧用の token がどの要求にも無い |
| L-4 | 目印を入れた token で登録を通す | 画面、道具の結果、argv、env、stderr、誤りの文に目印が無い |
| L-5 | device flow の要求 | `client_id` と `scope=read:org` だけを送り、`client_secret` が無い |
| L-6 | `authorization_pending`・`slow_down`・`access_denied`・`expired_token` | 4 章・5 章のとおり。間隔より早く要求しない |
| L-7 | 個人 1 件と Organization 複数、複数 page、0 件、途中の page の失敗 | 全件が出る。0 件は個人だけ。失敗は `failed` |
| L-8 | 候補に無い対象、改変した値 | `failed`。Manifest の送り先を作らない |
| L-9 | 個人・Organization のそれぞれを選ぶ | Manifest の送り先が一致し、install 先の id も照合される |
| L-10 | 途中の取消・失敗・期限切れ | 既存の record の bytes が変わらない |
| L-11 | `accountLookup` の無い既存の record | 再認可と通常の実行が変更の前と同じ |
| L-12 | 表示の宣言の無い画面 | HTML と見た目が変更の前と同じ |

## 8. 残る判断

| 番号 | 判断 | 推奨 |
|---|---|---|
| 1 | device flow を採るか | 採る。秘密を配らずに済む唯一の経路。公式の注意（2 章）は受け入れる必要がある |
| 2 | 待ちの画面に code を出す汎用の欄 `userCode` を足すか | 足す。無いと利用者が code を入力できない |
| 3 | 登録済みの接続元で「対象の選び直し」を出来るようにするか | 出来るようにするなら `accountLookup` を保存する。しないなら使う場面が無いので保存しない |

判断 3 は、「App を作り直す選択の画面は持たない」とした以前の決定（登録仕様 6.4）の変更になる。

## 9. 公式資料で確かめられていない事

- `read:org` の token で、OAuth App の利用を制限している Organization や、SAML SSO を済ませていない Organization が一覧に出るか。後者は、公式に「the user access token will not have access to that organization」とある。出ない Organization は選べない。
- 一般の member や App manager が、選んだ Organization に App を作れるかの事前の判定。`role` は `admin`・`member`・`billing_manager` だけで、App manager を区別しない。このため role で候補を除かず、可否は GitHub の画面に任せる。
- OAuth App の device flow で得た token の refresh に client secret が要らない事。GitHub App の資料には明記があるが、OAuth App の資料は該当箇所の原文を確認できていない。要る場合は、refresh をせずログインし直す。

## 10. 出典

- [Authorizing OAuth apps](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps)
- [Scopes for OAuth apps](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps)
- [Best practices for creating an OAuth app](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/best-practices-for-creating-an-oauth-app)
- [REST API endpoints for organization members](https://docs.github.com/en/rest/orgs/members)
- [REST API endpoints for OAuth authorizations](https://docs.github.com/en/rest/apps/oauth-applications)
- [Refreshing user access tokens](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/refreshing-user-access-tokens)
