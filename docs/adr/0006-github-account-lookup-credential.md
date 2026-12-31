# ADR 0006: GitHub の対象一覧は、接続元ごとに 1 つの一覧用 App で取り、App の設定だけを残す

- 状態: 方式は本人と合意済み（2027-01-01、担当のセッション）。一覧のために増える GitHub の操作は、名前が入力済みの画面の「Create GitHub App」と「Authorize」を 1 回ずつ押す事だけ、が条件。実際の GitHub では未確認（7 章）。App は作っていない
- 対象 Issue: #230
- 記録日: 2027-01-01（同日に改訂。経緯は 8 章）
- 関連: ADR 0001（保存キー）、`docs/specs/github-app-manifest-registration.md`（以下「登録仕様」）、`docs/specs/credential-interface.md` 5.4

## 1. 前提

1. 製品で共通の App を作らない。配布物に `client_id`・secret を入れない。
2. App は、登録の流れの中で作る。利用者に、事前の App 登録や GitHub の設定画面での編集・削除を求めない。
3. App と token は、接続元キーと最上位 command `github` の 1 件に閉じる。同じ利用者でも、別の接続元と共有しない。
4. 画面は、対象を 1 つ選ぶ → 操作を複数選ぶ → GitHub の画面、の順とする。
5. 公開の App や、選んでいない操作の権限を持つ App を使わない。
6. 登録済みの接続元の再登録は、今までどおり操作用 App の再認可とする。

## 2. 決定

### D1. 一覧用と操作用の 2 つの App を使う

| | 一覧用 App | 操作用 App |
|---|---|---|
| 用途 | 所属の一覧を読む | repository・release の作成 |
| 所有者 | 登録する利用者個人 | 選んだ対象 |
| 権限 | なし（`default_permissions` は空） | 選んだ操作の最小権限 |
| 公開 | 非公開 | 非公開 |
| install | しない | 対象の account に行う |
| 名前 | `superbash-list-<乱数>` | `superbash-<乱数>` |

1 つの App で済ませる公式の手段は見つからない。App の権限の変更は設定画面だけで、非公開の App は所有者の account にしか install できない。

根拠（公式）:

- 所属の一覧 `GET /user/memberships/orgs` は、GitHub App の user token で使え、権限が要らない。
- 利用者は、App を install しなくても認可できる。

### D2. 一覧用 App の設定は、作った直後に保存して使い続ける

GitHub に App を消す API は無い。忘れると、やり直す度に別の App が増える。そこで `slug`・`clientId`・`clientSecret` だけを、作った直後に record の `registration.discovery` へ保存する。

```ts
registration: {
  discovery?: { slug: string; clientId: string; clientSecret: string };
  app?: { slug: string; clientId: string; clientSecret: string; ownerLogin: string };
}
```

- 登録の途中の保存は、共通の口（`credential-interface.md` 5.4 の「登録の途中の保存」）を使う。
- `registration` だけの record は未登録として扱う。
- 登録の完了の時も、再認可の時も、同じ値を残す。
- 通常の実行には `registration` ごと渡さない（既存の規則）。
- pem・webhook secret・一覧用の token・候補の一覧は保存しない。

### D3. 一覧用の token は、一覧を読んだ直後に失効させる

`DELETE /applications/{client_id}/grant` で認可を取り消す。公式によると、その利用者のその App の token は全て消える。3 回まで試し、204 が返らなければ登録を止める。一覧を読み切れなかった時も、取り消してから止める。

取消の要求は、認証に一覧用 App の `clientId`・`clientSecret` の Basic 認証を使い、本文に `access_token` を入れる。どちらの値も、接続元の record と登録の葉の process の中だけに在る。配布物には入らない。

### D4. 一覧用 App の作り直しは、利用者が明示で選んだ時だけ

GitHub で App が消された事を、葉が確実に知る公式の方法は見つからない。自動で作り直すと、消されていない App を増やし得る。

- 保存済みの一覧用 App が在る時、登録の開始で「作成済みの App を使う」「App を作り直す（GitHub で削除した時だけ）」を選ばせる。
- code の交換で App の値が通らない時（`incorrect_client_credentials`、404）は、「一覧用 App を使えない」と示して同じ選択を出す。自動では試し直さない。
- 認可の画面が GitHub の 404 で止まった時は、葉に何も届かない。利用者が取り消して登録を始め直すと、同じ選択が出る。
- 作り直した時、保存済みの設定は、新しい App が出来た時に初めて置き換わる。

## 3. 流れ（操作用 App の無い初回）

| 順 | 画面 | `phase` | 内容 |
|---|---|---|---|
| 1 | GitHub | `discovery-manifest` | ログインし、一覧用 App を作る。**`registration.discovery` が在れば、代わりに D4 の選択を出す** |
| 2 | GitHub | `discovery-oauth` | 設定を保存してから、一覧用 App を認可する（PKCE） |
| 3 | なし | | code を token に替え、`GET /user` と所属の全 page を読み、認可を取り消す |
| 4 | Superbash | `owner` | 個人と Organization の一覧から 1 つ選ぶ |
| 5 | Superbash | `operations` | 選んだ対象を見出しに出し、操作を複数選ぶ |
| 6 | GitHub | `manifest`〜`oauth` | 選んだ対象の所有で操作用 App を作り、install と認可をする（登録仕様 4 章の順 3〜5） |
| 7 | Superbash | `confirm` | 対象を確かめて完了する |

- 候補は id で見分ける。選んだ対象の id と、install 先の account の id が違えば登録しない。
- App の作成の画面では、公式の仕様で利用者のクリックが要る。Manifest で開くので、出るのは App 名の欄だけで、名前は入力済みになる（公式の説明による。実際の画面は未確認）。
- GitHub の画面の開き方は、今までの `interaction` のまま（ADR 0005）。

再認可（`registration.app` が在る）は登録仕様 4.2 のままで、一覧にも一覧用の認可にも進まない。

## 4. App が残る条件

**増えない条件**: 一覧用 App は、接続元ごとに 1 つ。やり直しでも、完了の後の再登録でも、利用者が作り直しを選ばない限り作らない。

**使わない App が GitHub に残る場合**:

1. GitHub が App を作った後、設定を保存する前に止まった（通信の失敗、保存の失敗、process の停止）。
2. 操作用 App を作った後、登録の完了の前にやめた。操作用 App は完了の時にだけ保存する（既存の動き）ので、やり直すともう 1 つ作る。
3. Superbash の record を消した。
4. GitHub で消していないのに、利用者が作り直しを選んだ。

どれも Superbash からは消せない。App は 1 account 100 個までなので、一覧用 App の分だけで、1 人あたり接続元 100 件ほどが上限になる。

2 を減らすには操作用 App も途中で保存すればよい。ただし今の規則では、保存した App が在ると必ずその App の再認可になり、対象を選び直せなくなる。このため、この ADR では変えない。

## 5. 失敗と切断

| 事 | 動き |
|---|---|
| 一覧用 App の設定を保存できない | 登録失敗。次の画面へ進まない |
| 途中で取り消した・期限切れになった | 一覧用 App の設定は残る。次は D4 の選択から始まる |
| 一覧用 App が GitHub で消されていた | D4 のとおり、示して選ばせる |
| 認可を断った | `authorization_denied` |
| code の交換の失敗 | `exchange_failed` |
| 一覧を読み切れない、認可を取り消せない | `verification_failed`。途中までの一覧を出さない |
| 所属が 0 件 | 個人だけの一覧を出す |
| code の交換の後、取消の前に process が止まった | token は最長 8 時間で切れる。権限は無く、保存もしない |
| 保存した `discovery` の形が違う | `invalid_input`。App を作り直さない |
| 接続先の URL が変わった | App に登録した戻り先と合わず、認可が失敗する（操作用 App と同じ既存の制約） |

接続をやめる時の処理は、次の 4 つを分ける。**今の Superbash に登録を解除する機能は無い。** 追加はこの ADR に含めない。

| 処理 | 一覧用 App | 操作用 App |
|---|---|---|
| ローカルの停止（record を使わない・消す） | 通常の実行には元から渡らない | record を消せば実行できなくなる。token は GitHub の側で有効なまま |
| token の失効 | 使う度に済んでいる | 同じ API で可能（未実装） |
| install の解除 | install していない | **できない**。解除の API は App の秘密鍵が要り、保存していない。利用者が GitHub で行う |
| App の登録の削除 | **できない**（API が無い） | **できない**（同じ） |

## 6. 検証（全て合成。実 GitHub は使わない）

- `packages/commands/tests/github-lookup-230.test.js`: 初回・やり直し・再認可、途中保存の値、取消の順と再試行、一覧の全 page と失敗、候補の検査、個人・Organization の完了まで、2 つの App の値が混ざらない事。
- `packages/superbash/tests/registration_checkpoint_230.rs`: 途中保存、取消の後の再利用、別の接続元への非公開、未登録の扱い、利用中の資格情報の維持、誤った値の拒否。

## 7. 実際の GitHub で確かめるまで成立と言えない事

1. **App を install していない Organization が、一覧に全て出るか。** API の説明は「Lists all of the authenticated user's organization memberships」だが、別の資料には「The app can only access resources in an account where it is installed.」とある。
2. 権限が空の Manifest を GitHub が受け付けるか。
3. 認可を取り消した後、同じ App で認可し直せるか。
4. Manifest で開いた作成の画面に、App 名の他の入力が出ないか。
5. 消された App の code の交換が、D4 の 2 つの応答のどちらかを返すか。他の応答なら `exchange_failed` で止まり、登録を始め直すと D4 の選択が出る。

## 8. 経緯（どれも採らない）

| 案 | 採らない理由 |
|---|---|
| OAuth App または GitHub App を製品で共用し、`client_id` を配布する | 本人の判断で中止 |
| 外部の設定で `client_id` を受ける | 事前の App 登録が要り、接続元の間で共用できてしまう |
| 公開 App の install 画面で対象を選ぶ | App が公開になり、両方の操作の権限を持つ |

## 9. 出典

- [Registering a GitHub App from a manifest](https://docs.github.com/en/apps/sharing-github-apps/registering-a-github-app-from-a-manifest)
- [List organization memberships for the authenticated user](https://docs.github.com/en/rest/orgs/members?apiVersion=2026-03-10)
- [Authenticating with a GitHub App on behalf of a user](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/authenticating-with-a-github-app-on-behalf-of-a-user)
- [Delete an app authorization](https://docs.github.com/en/rest/apps/oauth-applications)
- [Deleting a GitHub App](https://docs.github.com/en/apps/maintaining-github-apps/deleting-a-github-app)
- [Making a GitHub App public or private](https://docs.github.com/en/apps/creating-github-apps/registering-a-github-app/making-a-github-app-public-or-private)
- [Registering a GitHub App](https://docs.github.com/en/apps/creating-github-apps/registering-a-github-app/registering-a-github-app)
