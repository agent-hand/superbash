# ADR 0006: GitHub の対象一覧は、agent-hand が所有する製品の GitHub App の device flow で取る

- 状態: 方向は確認済み（指示 bb-1cr9pu）。App の登録設定（6 章）は承認待ち。App は未作成で、本番では無効
- 対象 Issue: #230
- 記録日: 2027-01-01（同日に改訂。経緯は 8 章）
- 関連: ADR 0001（保存キー）、`docs/specs/github-app-manifest-registration.md`（以下「登録仕様」）、`docs/specs/credential-interface.md` 5.4

## 1. 前提

1. 製品の App は Organization `agent-hand` が所有する。個人が所有する App を製品で共用しない。
2. 製品で共有するのは、公開の値の `client_id` だけである。client secret・private key は作らず、配らない。
3. 利用者の token と操作の対象は、接続元キーと最上位 command `github` の 1 件に閉じる。同じ利用者でも、別の接続元では改めて認可する。
4. 画面は、対象を 1 つ選ぶ → 操作を複数選ぶ → GitHub の画面、の順とする。
5. 登録済みの接続元の再登録は、今までどおり操作用 App の再認可とする。
6. 利用者に、GitHub の管理画面での編集や削除を求めない。

## 2. 決定

### D1. 一覧用は、権限を持たない製品の GitHub App とする

| | GitHub App（採用） | OAuth App |
|---|---|---|
| 要る権限 | なし。[`GET /user/memberships/orgs`](https://docs.github.com/en/rest/orgs/members?apiVersion=2026-03-10) は「does not require any permissions」 | `read:org`（所属の他に project・team も読める） |
| Organization の制限 | OAuth App の制限の対象ではない | 新しい Organization は、[OAuth App の制限が既定で有効](https://docs.github.com/en/organizations/managing-oauth-access-to-your-organizations-data/about-oauth-app-access-restrictions) |
| 未確認の事 | install していない Organization が全て出るか（7 章） | 制限している Organization が出るか |

install は要らない。公式に「An app does not need to be installed in order for a user to authorize the app.」とある。

### D2. device flow を使う

device flow は `client_id` だけで token を得られる。web flow は code の交換に client secret が必須なので、使わない。

公式は、device flow を CLI・IoT・headless 以外では有効にしない事を勧めている。Superbash は headless の server・CLI が認可を仲介するので、この範囲として採る。

### D3. 一覧用の token は保存しない

- 使う場面が初回の登録だけなので、一覧を読み終えた葉の process の中で捨てる。`context`・`completed`・record に入れない。
- 取消の API は client secret が要るので、葉からは取り消せない。捨てた token は、GitHub の側では最長 8 時間有効である。App に権限が無いので、repository の操作には使えない。
- record の形と保存キーは変えない。

### D4. 実際の操作は、選んだ対象が所有する操作用 App に絞る

- 対象と操作を選んだ後、その対象の所有で、選んだ操作の最小権限だけを持つ非公開の App を Manifest で作る（登録仕様のまま）。
- 通常の実行が使うのは、この操作用 App の token だけである。製品の App の token は使わない。
- よって GitHub の側でも、選んだ対象と選んだ操作の権限に絞られる。製品の App に操作の権限を足さない。
- 操作用 App の secret は、今と同じく、その接続元の record の登録専用の欄だけに在る。

### D5. 確認の文字は汎用の欄 `userCode` で出す

device flow では、利用者が公式の画面へ短い確認の文字を入れる。`interaction` の省略できる `userCode`（形は `credential-interface.md` 5.4）を、共通 App が認可待ちの画面に出す。device code は `context` にだけ入れる。

GitHub の画面の開き方は変えない。専用の認可 WebView を持つ Host では WebView、標準の `openLinks` だけの Host では link を使う（ADR 0005）。`userCode` は Host へ渡さず、登録の画面に出すので、どちらの Host でも同じに動く。

### D6. `client_id` が無い間は従来の画面のまま

`LOOKUP_CLIENT_ID` に値が無い間、登録は従来の入力（機能と所有者の名前）で始まる。値を入れた時から 3 章の流れになる。

## 3. 流れ（record が無い初回）

| 順 | 画面 | `phase` | 内容 |
|---|---|---|---|
| 1 | GitHub | `lookup` | `POST <web>/login/device/code`（`client_id` だけ）。利用者は `<web>/login/device` でログインし、`userCode` を入れて製品の App を認可する |
| 2 | 待ち | `lookup` | `POST <web>/login/oauth/access_token`（`client_id`・`device_code`・`grant_type`）。待つ間は同じ `url`・`userCode` を返す |
| 3 | Superbash | `owner` | `GET /user` と `GET /user/memberships/orgs?state=active` の全 page を読み、個人と Organization の一覧から 1 つ選ばせる |
| 4 | Superbash | `operations` | 選んだ対象を見出しに出し、操作を複数選ばせる |
| 5 | GitHub | `manifest`〜`oauth` | 選んだ対象の所有で操作用 App を作り、install と認可をする（登録仕様 4 章の順 3〜5） |
| 6 | Superbash | `confirm` | 登録の対象を確かめて完了する。record を 1 件保存する |

- 候補は id で見分ける。選んだ対象の id と、install 先の account の id が違えば登録しない。
- 途中で取消・失敗・期限切れになった時は何も保存せず、既存の record は変わらない。

再認可（`registration.app` が在る）は登録仕様 4.2 のままで、一覧にも製品の App の認可にも進まない。

## 4. 期限と失敗

| 事 | 動き |
|---|---|
| `authorization_pending` | 同じ間隔で待つ |
| `slow_down` | 応答の新しい間隔で待つ。無ければ 5 秒足す。共通側の上限（30 秒）を超える時は `exchange_failed` |
| 利用者の拒否（`access_denied`） | `authorization_denied` |
| code の期限切れ | `token_expired`。自動でやり直さない |
| `device_flow_disabled`・`incorrect_client_credentials` | `app_config_missing` |
| scope の付いた token が返った | `permission_missing`（GitHub App の token の scope は常に空。公式） |
| 一覧を読み切れない・形が違う | `verification_failed`。途中までの一覧や、個人だけの一覧に見せかけない |
| 所属が 0 件 | 個人だけの一覧を出す |

応答の `refresh_token` は使わずに捨てる。

## 5. 検証（全て合成。実 GitHub は使わない）

`packages/commands/tests/github-lookup-230.test.js` で、次を確かめる。

- 送る値が `client_id` だけで、scope と client secret が無い事。
- 4 章の失敗の全て。複数 page・0 件・途中の失敗。
- 候補に無い対象・操作、余分な値、改変した `context` の拒否。
- 個人・Organization のそれぞれで、ログインから登録の完了まで。選んだ対象の送り先と、最小の権限。
- 一覧用の token が、画面・結果・record・操作用の API の要求に無い事。
- install 先の id の違い、再認可、`client_id` が無い時の従来の動き。

`userCode` と一覧の表示は、`registration.rs` の単体試験と `register-ui` の UI-25〜UI-27 で確かめる。

## 6. 製品の GitHub App の登録設定（承認待ち・未作成）

作る場所: Organization `agent-hand` の Settings → Developer settings → GitHub Apps → New GitHub App

| 項目 | 設定 | 理由 |
|---|---|---|
| GitHub App name | `Superbash` | 34 文字以内で、GitHub 全体で一意（公式）。使われていた時は `Superbash by agent-hand` |
| Description | `Superbash の GitHub 登録で、対象の個人・Organization の一覧を読むために使う` | 任意 |
| Homepage URL | `https://github.com/agent-hand/superbash` | 必須 |
| Callback URL | 空 | device flow では無視される（公式） |
| Expire user authorization tokens | 有効 | 捨てた token を 8 時間で切らせる |
| Request user authorization during installation | 無効 | install しない |
| **Enable Device Flow** | **有効** | 必須 |
| Setup URL | 空 | install しない |
| Webhook の Active | 無効 | 使わない |
| **Permissions** | **全て No access** | 所属一覧に権限は要らない |
| **Where can this GitHub App be installed?** | **Any account** | 「Only on this account」だと、`agent-hand` の member しか認可できない（公式） |
| client secret・private key | **作らない** | device flow では不要 |

- 作成の後に要る値は、公開の `client_id` 1 つだけである。
- 設定する所は `packages/commands/src/github/lib/register.ts` の `LOOKUP_CLIENT_ID` の 1 か所。`npm run build` で配布物へ写す。
- 「Any account」なので、誰でもこの App を install できる。権限が無いので、install されても得られる access は無い。
- `client_id` は公開の値なので、他人が同じ値で認可の画面を出せる。得られるのは、認可した本人の所属の一覧などに限られる。

## 7. 実際の GitHub で確かめる事

1. **App を install していない Organization が、一覧に全て出るか。** API の説明は「Lists all of the authenticated user's organization memberships」だが、別の資料には「The app can only access resources in an account where it is installed.」とある。どちらが優先かの記載は無い。非公開の所属と、SAML SSO のある Organization も含めて確かめる。
2. 出ない時は、OAuth App の `read:org` に替える判断が要る。替える時の変更は、`scope` の送信と検査、6 章の設定に限られる。
3. 選んだ Organization に App を作れるかは、GitHub の画面で決まる。API の `role` は App manager を区別しないので、候補を除くのには使わない。

## 8. 経緯（どれも採らない）

| 案 | 採らない理由 |
|---|---|
| OAuth App と `read:org` | 権限が広く、OAuth App の制限を受ける。7 章の 1 が成り立たない時の代わりとして残す |
| 個人が所有する App の共用 | 製品が個人の account に結び付く |
| 接続元ごとに一覧用 App を作る | App を API で消せず、利用者の account に残り続ける |
| 公開 App の install 画面で対象を選ぶ | App が両方の操作の権限を持つ |

## 9. 出典

- [Registering a GitHub App](https://docs.github.com/en/apps/creating-github-apps/registering-a-github-app/registering-a-github-app)
- [Generating a user access token for a GitHub App](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app)
- [Authenticating with a GitHub App on behalf of a user](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/authenticating-with-a-github-app-on-behalf-of-a-user)
- [Making a GitHub App public or private](https://docs.github.com/en/apps/creating-github-apps/registering-a-github-app/making-a-github-app-public-or-private)
- [Best practices for creating a GitHub App](https://docs.github.com/en/apps/creating-github-apps/about-creating-github-apps/best-practices-for-creating-a-github-app)
