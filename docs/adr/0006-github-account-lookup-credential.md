# ADR 0006: GitHub の対象一覧は公式 OAuth App の device flow で取り、その資格情報は保存しない

- 状態: **撤回**（2027-01-01、指示 bb-xcs3lh）。本人は `client_id` のソースへの埋め込みを許可していない。公式 OAuth App は作らない。代わりの方式は #230 で検討中で、以下は経緯として残す
- 対象 Issue: #230
- 記録日: 2027-01-01
- 関連: ADR 0001（保存キー）、`docs/specs/github-app-manifest-registration.md`（以下「登録仕様」）、`docs/specs/credential-interface.md` 5.4

## 1. 前提

本人の発言（Sam の指示と #230 の本文の引用による）:

- 「ログイン踏むのは構わないけど、それも含めてスコープで閉じないとNGだから」
- 「保持して良いんだけど、スコープで閉じろって言ったの」

この発言と Sam の指示から、次を前提とする。

1. 資格情報は、接続元キーと最上位 command `github` の 1 件の record に閉じる。新しい保存の範囲を作らない。
2. 共有してよいのは、公式 OAuth App のクライアント定義（`client_id`）だけである。同じ利用者でも、別の接続元では改めて認可する。
3. 一覧用と操作用（Manifest で作る GitHub App）の資格情報は、用途を分ける。
4. 画面は、対象を 1 つ選ぶ → 操作を複数選ぶ → GitHub の画面、の順とする。
5. 登録済みの接続元の再登録は、今までどおり同じ App の再認可とする。対象の選び直しは足さない。

## 2. 決定

### D1. OAuth App の device flow を使う

| 案 | client secret | 判断 |
|---|---|---|
| A. OAuth App の device flow | 不要（公式: 「The `client_secret` is not needed for the device flow.」） | **採用** |
| B. OAuth App の web flow と PKCE | 必要（公式の表で必須の欄） | 配布物へ秘密を入れる事になるので不採用 |
| C. 共通の GitHub App の device flow | 不要 | user token で所属一覧がどこまで返るかを公式資料で確認できないので不採用 |

公式資料は、device flow は phishing に悪用されうるので「constrained environment (CLIs, IoT devices, or headless systems)」以外では有効にしない事を勧めている。Superbash は headless の server・CLI が認可を仲介するので、この範囲として採る。

### D2. scope は `read:org` だけ

- 公式の説明は「Read-only access to organization membership, organization projects, and team membership.」。所属だけに限るより狭い scope は資料に無い。
- 返った scope が `read:org` ちょうどで無い token は使わず、`permission_missing` で止まる。

### D3. 一覧用の資格情報は保存しない

保持は許されているが、前提 5 により、保存した一覧用の資格情報を使う場面が無い。使わない資格情報は持たない。

- access token・refresh token は、一覧を読み終えた葉の process の中で捨てる。`context`・`completed`・record に入れない。
- record の形と保存キーは変えない。`registration` の中身も `app` だけのまま。
- 新しい接続元で初めて登録する時は、必ずログインから始まる。別の接続元の値を探さない。
- 対象の選び直しを将来足す時は、この決定を見直す。その時の置き場所は、同じ record の `registration` の中に限る。

### D4. 確認の文字は汎用の欄 `userCode` で出す

device flow では、利用者が公式の画面へ短い確認の文字を入れる。今までの契約には待ちの画面に出す欄が無いので、`interaction` に省略できる `userCode` を足す（形は `credential-interface.md` 5.4）。device code は `context` にだけ入れ、画面と道具の結果へ出さない。

### D5. `client_id` が無い間は従来の画面のまま

公式 OAuth App をまだ作っていないので、`LOOKUP_CLIENT_ID` は値を持たない。その間、本番の登録は従来の入力（機能と所有者の名前）で始まる。値を入れた時から、初回の登録が 3 章の流れになる。

## 3. 流れ（record が無い初回）

| 順 | 応答 | `phase` | 内容 |
|---|---|---|---|
| 1 | `interaction`（poll） | `lookup` | `POST <web>/login/device/code`（`client_id`・`scope`）。利用者は `<web>/login/device` で `userCode` を入れて認可する。応答の `verification_uri` は使わない |
| 2 | `interaction`（poll）か次へ | `lookup` | `POST <web>/login/oauth/access_token`（`client_id`・`device_code`・`grant_type`）。待つ間は同じ `url`・`userCode` を返す |
| 3 | `input` | `owner` | scope を確かめ、`GET /user` と `GET /user/memberships/orgs?state=active` の全 page を読む。個人と Organization を一覧に出す |
| 4 | `input` | `operations` | 選んだ値を候補と照合し、対象を見出しに出して操作を選ばせる |
| 5 | `interaction`（form） | `manifest` | 照合済みの候補から Manifest の送り先を決める。以後は登録仕様 4 章の順 3〜6 のまま |

- 候補は id で見分ける。選んだ対象の id を `owner_id` として次の段へ運び、install 先の account の id と同じ事を確かめる。違えば登録しない。
- 保存は `completed` の 1 回だけのまま。途中で取消・失敗・期限切れになった時は何も保存せず、既存の record は変わらない。
- 途中で終わった登録の認可は引き継がない。次の登録ではログインからやり直す。

再認可（`registration.app` が在る）は登録仕様 4.2 のままで、一覧にも一覧用の認可にも進まない。

## 4. 期限と失敗

公式資料によると、2027-01-05 以降に作る OAuth App は期限付きの token だけになる（access token は 8 時間、refresh token は使わないまま 6 か月）。一覧用の token は受けた直後に使って捨てるので、refresh はしない。応答に `expires_in`・`refresh_token` が在っても無くても動作は同じである。操作用の GitHub App の token の期限の規則は変えない。

| 事 | 動き |
|---|---|
| `authorization_pending` | 同じ間隔で待つ |
| `slow_down` | 応答の新しい間隔で待つ。無ければ 5 秒足す。共通側の上限（30 秒）を超える時は `exchange_failed` |
| 利用者の拒否（`access_denied`） | `authorization_denied` |
| code の期限切れ（`expired_token`、または葉の時計で期限を過ぎた） | `token_expired`。自動でやり直さない |
| `device_flow_disabled`・`incorrect_client_credentials` | `app_config_missing` |
| scope の違い | `permission_missing` |
| 一覧を読み切れない・形が違う | `verification_failed`。途中までの一覧や、個人だけの一覧に見せかけない |
| 所属が 0 件 | 個人だけの一覧を出す |

code の期限は公式の既定で 15 分だが、共通側の待ちの期限（既定 10 分）が先に来る。

利用者は GitHub の設定で認可を取り消せる。葉から取り消す API は client secret が要るので使わない。捨てた token は、GitHub の側では期限か取消まで有効である。

## 5. 検証（全て合成。実 GitHub は使わない）

| 番号 | 条件 | 期待 | 試験 |
|---|---|---|---|
| L-1 | 別の接続元で登録を開始 | 前の接続元の一覧用の値が無い | 保存しない事を L-4 で確かめる。接続元の分離は既存の試験 |
| L-4 | 正常な一連の流れ | 一覧用の token・device code が、画面、結果、`completed` の記録に無い | `github-lookup-230.test.js` |
| L-5 | device flow の要求 | `client_id` と `read:org` だけを送り、`client_secret` が無い | 同上 |
| L-6 | pending・slow_down・拒否・期限・設定の誤り・通信の失敗 | 4 章のとおり | 同上 |
| L-7 | 複数 page・0 件・途中の失敗 | 全件、個人だけ、`verification_failed` | 同上 |
| L-8 | 候補に無い対象・余分な値・改変 | `failed`。Manifest を作らない | 同上 |
| L-9 | 個人・Organization の選択、install 先の id の違い | 送り先が一致する。id が違えば登録しない | 同上 |
| L-10 | 再認可 | 一覧へ進まない | 同上 |
| L-11 | `client_id` が無い | 従来の画面のまま | 同上 |
| L-12 | `userCode` の形・待ちの間だけの表示 | 次の段・終りで消える | `registration.rs`、`register-ui` UI-27 |

## 6. 公式 OAuth App の登録設定（提案。未作成・未承認）

| 項目 | 提案 | 理由・注意 |
|---|---|---|
| 所有者 | Organization `agent-hand` | 配布元の repository と同じ所有者にする。個人の所有だと、その個人の account に依存する。作るには、その Organization の管理の権限が要る（公式） |
| Application name | `Superbash` | 認可の画面で利用者が見分ける名前。使えるかは作成の時に確かめる |
| Homepage URL | `https://github.com/agent-hand/superbash` | Manifest の `url` と同じ公開の URL |
| Application description | `GitHub の登録で、対象の個人・Organization の一覧を読むために使う` | 任意の欄 |
| Authorization callback URL | `https://github.com/agent-hand/superbash` | device flow の要求に callback の欄は無い。空にできるかは公式に記載が無いので、公開の URL を入れる。内部の URL は入れない |
| Enable Device Flow | 有効 | 無効だと `device_flow_disabled` で止まる |
| Expire user access tokens | 有効のまま | 2027-01-05 以降に作る App では無効にできない（公式）。token は直ぐ捨てるので影響しない |
| client secret | 作らない・受け取らない・配らない | device flow では使わない。作成の時に自動で作られるかは公式に記載が無い。作られても、どこにも保存しない |

- 必要な値は、公開の値の `client_id` 1 つだけである。
- 設定の位置は `packages/commands/src/github/lib/register.ts` の `LOOKUP_CLIENT_ID` の 1 か所。値を入れて `npm run build` で配布物（`tools/github/dist/`）へ写す。
- 環境変数・引数・設定 file では受けない。登録の葉は外から設定を読まない規則のままにする。
- 値を入れる変更は、実認可での確認と一緒に別の承認で行う。

## 7. 残っている事

- 6 章の設定の承認と、公式 OAuth App の作成。
- 実認可での確認。
- 公式資料で確かめられていない事:
  - OAuth App の利用を制限している Organization が一覧に出るか。SAML SSO を済ませていない Organization には token の access が無い（公式）が、一覧から消えるかの記載は無い。出ない Organization は選べない。
  - 選んだ Organization に App を作れるかの事前の判定。`role` は `admin`・`member`・`billing_manager` で、App manager を区別しない。このため role で候補を除かず、可否は GitHub の画面に任せる。

## 8. 出典

- [Creating an OAuth app](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/creating-an-oauth-app)
- [Authorizing OAuth apps](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps)
- [Scopes for OAuth apps](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps)
- [Best practices for creating an OAuth app](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/best-practices-for-creating-an-oauth-app)
- [REST API endpoints for organization members](https://docs.github.com/en/rest/orgs/members)
- [REST API endpoints for OAuth authorizations](https://docs.github.com/en/rest/apps/oauth-applications)
