# GitHub 事前 App 登録なし登録（App Manifest flow）契約仕様（提案・第 1 版）

- 対象: #149 の 13:37 の T2a・T2b・T2c・T3。実装は #46、独立試験は別タスク。
- 状態: 【提案】。Sam のレビュー前。本人の決定が要る事は 8 章の 2 点。第 2 版（2026-12-31）: 2 章の C-9〜C-12 を source で確かめ、state の記述（4 章）と V-8 を訂正した。
- 前提の固定物: #100 `docs/specs/github-credential-registration.md`（以下 #100）、ADR 0004（develop `ac4cf7d`）、Gitea は #99 正式版（`b60bc1c`）で確定済みで対象外。旧 PR173（head `9507cd55`）の `no-preapp-auth.md` 2 章（G-1〜G-8、GU-5〜GU-9、GM-1〜GM-9）の調査を再利用し、再調査していない。
- この文書は製品コードを変えない。実 App 作成・実認可・実 HTTP 要求は行っていない。

## 0. 記述の区分

- 【公式】docs.github.com の本文に書かれている事（取得済みの写しで読んだ）。
- 【現行】branch の source を読んで確かめた事（branch 名と行を付ける）。
- 【提案】この文書が足す設計。未合意。
- 【未実証】公式に記述が無い、または実際の要求で確かめていない事。

出典 A: <https://docs.github.com/en/apps/sharing-github-apps/registering-a-github-app-from-a-manifest>
出典 B: <https://docs.github.com/en/rest/apps/apps#create-a-github-app-from-a-manifest>

## 1. 結論（要約）

1. 個別コマンド（`github credential register` の葉）が manifest を組み立て、conversion と code 交換を HTTP で行う。外部 CLI・token 手入力・事前 App 作成は無い。本体（共通側）は GitHub と通信しない。
2. Manifest flow の開始は `POST` の form である（【公式】A）。現行の `Step::Interaction` は「開く URL」1 本だけを持つ（【現行】）ので、**form を載せた page を出す口が現行に無い**。共通側に「form の中継 page」を 1 つ足す（3 章。共通 I/F の追加はこの 1 点だけ）。
3. `redirect_url`・`setup_url`・`callback_urls` は全て ADR 0004 の callback URL（`start.callbackUrl`）1 本にする。新しい Host 依存・新しい callback path を足さない。
4. conversion が返す App 設定は、登録処理の `context` で段間だけ保持する。`pem`・`webhook_secret` は受けた process で捨てる。#46 の `resolveAppConfig`（常に undefined）は、`context` から App 設定を読む形に置き換える（6 章）。
5. 利用者 credential（`completed` の内容・対象キー・期限）は #100 6 章・7 章のまま。自動 refresh は足さない。期限切れは再登録（既決）。

## 2. 現行 I/F の確認（【現行】）

| 番号 | 事実 | 場所 |
|---|---|---|
| C-1 | 葉の応答は `Input{screen,context}`・`Interaction{url,wait,context}`・`Pending`・`Completed{target,credentials}`・`Failed` の 5 種 | `origin/feat/47-registration-with-96` `packages/superbash/src/mcp/registration.rs:270` 付近 |
| C-2 | `Interaction.url` は `valid_url` で検査する: `http://` か `https://`、制御文字・空白なし、authority が空でなく `@` を含まない。`POST` の本文を運ぶ欄は無い | 同 `registration.rs:306` 付近 |
| C-3 | 画面へは `action: {type:"open", url}` として渡る | 同 `registration.rs:577-578` |
| C-4 | 登録の開始で共通側が `registrationId`・`state`・（設定が在る時だけ）`callbackUrl` を `start` に入れる。state と callback URL は `Events` だけから取る | 同 `registration.rs` の `create` |
| C-5 | callback の受領は `GET /credential/callback`。state が待機中の登録と一致する時だけ 200。固定 HTML を返し、受けた値を埋め込まない。query の値は `deliver_callback(state, params, now)` で登録へ渡す。登録コマンドはここでは起こさない | `origin/feat/177-callback-url-impl` `packages/superbash/src/mcp/http.rs:201` 付近 |
| C-6 | 葉は `run_registration_bounded` で起こす。stdin に要求、stdout・stderr は上限つき、stderr の本文は返さない。`CREDENTIAL_ROOT_ENV` は除く | `origin/feat/47-registration-with-96` `packages/superbash/src/mcp/exec.rs:372` 付近 |
| C-7 | #46 の葉は `Deps.resolveAppConfig` だけから App 設定を得る。`app_config_missing` は `registration.ts` の 220・221・248・270・350・420 行。221 行は `context.callbackUrl` が無い時 | `origin/feat/46-github-registration` `packages/commands/src/github/lib/registration.ts` |
| C-8 | #46 の段階は `features`→`setup`→`oauth`→`confirm`。`begin` は設定の `callback_url` と `context.callbackUrl` の一致を見る（`callback_mismatch`） | 同上 |
| C-9 | `unsetAppConfig` は常に undefined を返す（`export const unsetAppConfig: AppConfigResolver = () => undefined;`）。葉の入口は `resolveAppConfig: io.resolveAppConfig ?? unsetAppConfig` で、`registration.ts` は `deps.resolveAppConfig()` だけから設定を得る | `origin/feat/46-github-registration` `packages/commands/src/github/lib/register.ts:15`・`:85`、`lib/registration.ts:151` |
| C-10 | `CONTEXT_LIMIT` は 32768 | `origin/feat/47-registration-with-96` `packages/superbash/src/mcp/registration.rs:22` |
| C-11 | state は step ごとに新しい。`prepare_state` は「step の起動に渡す新しい state」で、callback URL が在る時だけ `start` を要求に入れる。`deliver_callback` は一致した state を消費する。`open` は待ち方を置き換え、前の state は無効になる。期限は、その登録の最初の `open` の時刻から数える。#46 の葉は resume のたびに `req.start.state` を読む | `origin/feat/177-callback-url-impl` `packages/superbash/src/mcp/registration_events.rs:237-244`・`:295-297`・`:340-363`、`registration.rs:533-535`。`origin/feat/46-github-registration` `lib/registration.ts:243-244`・`:263-264` |
| C-12 | 画面の `mcp-app/register.js`（161 行）に `action` を扱う行は無い（`action` の語の grep に一致が無い）。`type` が open の `action` を作るのは `registration.rs:578` だけで、他は試験である | `origin/feat/47-registration-with-96` |
| C-13 | 登録の期限の既定は 10 分（`pub const DEFAULT_TTL: Duration = Duration::from_secs(10 * 60);`）。`Registry::new(DEFAULT_TTL)`、レコードは `expires_at: now + self.ttl`、`Events::new(None).with_deadline(ttl)` | `origin/feat/47-registration-with-96` `packages/superbash/src/mcp/registration.rs:24`・`:652`・`:661`・`:735` |
| C-14 | App の画面 `register.html` の CSP は `default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; form-action 'none'; base-uri 'none'`。App の画面の中から form を送れない | `origin/feat/47-registration-with-96` `packages/superbash/mcp-app/register.html:5` |
| C-15 | 文書の上では、URL を開く手段は MCP Apps の標準 `ui/open-link`（`params: { url }`）である。ただしこの文書は Board の伝達で「具体的な新しい I/F・期限の値・実装は決めていない」とされている | `origin/develop` `docs/specs/callback-generic-host-proposal.md:7`・`:17`・`:44` |
| C-16 | 利用の時、共通側は `manager.get(&scope, &b.credential_ref, &target_key)` の結果を `{credentialRef, credentials}` として葉の stdin へ渡す。登録の葉の起動では `CREDENTIAL_ROOT_ENV` を除く（`c.env_remove`） | `origin/feat/47-registration-with-96` `packages/superbash/src/mcp/server.rs:448` 付近、`mcp/exec.rs:366` |

確かめていない事（実装の初回タスクで確かめる）: `action` の URL を画面の側で開く実装（C-12 のとおり `register.js` に無い。C-15 の `ui/open-link` を呼ぶ code は読んだ範囲に無い）、10 分（C-13）に App 作成・install・認可の 3 つの画面が収まるか（測っていない）、`context.app` を入れた `context` の実際の大きさ（C-10 の上限との比較は測っていない）。

## 3. form の中継 page（共通 I/F の追加。【提案】）

### 3.1 理由

- 【公式】A: 登録の開始は、`https://github.com/settings/apps/new`（個人）または `https://github.com/organizations/ORGANIZATION/settings/apps/new`（組織）へ、parameter `manifest`（JSON の文字列）を `POST` する form である。`state` は action の query に付ける（A の例: `...apps/new?state=abc123`）。A は「click する link を提供する」と書く。
- C-2 のとおり `Interaction` は URL しか運べない。葉は 1 step で終わる process で、page を出し続けられない。Bantou Host の WebView に POST を組ませる案は、既存 Host 依存の追加になるので採らない。

### 3.2 I/F

葉の応答 `interaction` に、任意の欄 `post` を足す。

```ts
{ kind: 'interaction';
  url: string;                       // form の action（GitHub の公式 URL。state を含む）
  post?: { fields: Record<string, string> };  // 在る時だけ中継 page を使う
  wait: { type: 'callback' };
  context: Record<string, unknown> }
```

共通側（Rust）:

- `Step::Interaction` に `post: Option<Map<String,String>>` を足す。`post` が無い時の動作は現行のまま。
- `post` が在る時、共通側は `url` と `fields` を登録レコードに持ち、画面へ渡す `action.url` を **自分の中継 URL** に差し替える: `<callback URL と同じ origin>/credential/form/<推測できない 1 回用の id>`。origin は ADR 0004 で固定した callback URL から作る（新しい設定を足さない）。
- `GET /credential/form/<id>`: 待機中の登録の id の時だけ 200。固定の HTML（`<form method="post" action="<url>">` と hidden の欄、送信ボタン 1 つ）を返す。値は HTML escape する。script で自動送信しない（A の「click」に合わせる）。header は callback と同じ（`no-store`・`no-referrer`）。未知・期限切れ・取消済みは同じ 400。
- 中継 page は App の画面（`register.html`）とは別の HTTP の文書である。App の画面の CSP（C-14 の `form-action 'none'`）は変えない。中継 page 自身の CSP は `default-src 'none'; form-action <url の origin>` とする（【提案】）。
- 検査: `url` は現行の `valid_url`。`fields` は名前・値とも文字列、合計の大きさに上限を置く（値は実装の初回タスクで決める）。
- 中継 page に秘密は無い（manifest は公開してよい宣言、`state` は callback で照合する値）。`post` の内容は model・MCP の結果・log に出さない（`context` と同じ扱い）。

この口は provider に依らない（「POST で始まる公式画面」一般）。GitHub の語を共通側に入れない。

## 4. シーケンス（T2a・T2b）

```mermaid
sequenceDiagram
  participant U as 利用者(WebView)
  participant S as Superbash 共通側
  participant L as 葉 github credential register
  participant G as GitHub
  S->>L: begin(start{registrationId,state,callbackUrl})
  L-->>S: input(利用機能[, 所有者])
  U->>S: 選択
  S->>L: resume(input)
  L-->>S: interaction(url=apps/new?state, post{manifest}) ctx phase=manifest
  U->>S: GET /credential/form/id
  U->>G: POST manifest（利用者が押す）
  G-->>U: Create GitHub App の画面
  G->>S: GET callback?code&state
  S->>L: resume(callback{code})
  L->>G: POST /app-manifests/{code}/conversions
  G-->>L: slug, client_id, client_secret, pem, ...
  L-->>S: interaction(url=apps/slug/installations/new?state) ctx phase=setup,app{...}
  U->>G: install・対象 repo の選択
  G->>S: GET callback?installation_id[&state]
  S->>L: resume(callback)
  L-->>S: interaction(url=login/oauth/authorize ...) ctx phase=oauth
  U->>G: 認可
  G->>S: GET callback?code&state
  S->>L: resume(callback{code})
  L->>G: code 交換・installation 照合
  L-->>S: input(対象の確認) → completed(target, credentials)
  S->>S: put(scopeId, credentialRef, targetKey, credentials)
```

| 順 | 葉への入力 | 葉の処理 | 応答 | `context`（段間） | 区分 |
|---|---|---|---|---|---|
| 1 | `begin`。input は空 | `start.callbackUrl` と endpoints が在る事だけを見る。App 設定は読まない | `input`（利用機能。8 章 D-2 の決定次第で所有者の欄） | `{v:2, phase:'features'}` | 【提案】 |
| 2 | `resume`（input） | 機能から最小の `default_permissions` を作り、manifest を組む（5 章）。action は個人なら `<web>/settings/apps/new?state=<start.state>` | `interaction`（`post.fields.manifest`） | `phase:'manifest', features` | 【公式】A の形、【提案】 |
| 3 | `resume`（callback。`code`） | `POST <api>/app-manifests/{code}/conversions`。応答の `slug`・`client_id`・`client_secret`・`permissions`・`owner` を取り、`pem`・`webhook_secret` は保持せず捨てる。応答の `permissions` が要求と合う事を見る | `interaction`（`<web>/apps/<slug>/installations/new?state=`） | `phase:'setup', features, app:{slug, clientId, clientSecret, ownerLogin}` | 【公式】A・B、【提案】 |
| 4 | `resume`（callback。`installation_id`） | #100 5.3 の順 3 と同じ。App 設定は `context.app` から読む | `interaction`（authorize。PKCE） | `phase:'oauth'`、`installationId`、`codeVerifier` | #100 |
| 5 | `resume`（callback。`code`） | #100 5.3 の順 4。`context.app.clientSecret` で交換 | `input`（対象の確認） | `phase:'confirm'`。**ここで `app.clientSecret` を落とす**（D-1 の A の時） | #100 |
| 6 | `resume`（input） | #100 5.3 の順 5 | `completed` | 無し | #100・既決 |

- state: 共通側は step の起動のたびに新しい state を `start.state` で渡す（C-11）。葉はその step の `req.start.state` を URL に入れる。順 2・3・4 の待ちは、それぞれ別の state になる。照合と消費は共通側だけが行う（C-5）。葉は state を作らない。
- 期限: 順 2 の送信から順 3 の conversion まで 1 時間以内（【公式】A「You must complete this step ... within one hour」）。共通側の登録の期限の既定は 10 分（C-13）で、こちらが短いので既定のままならこちらに従う。App 作成・install・認可・対象の確認が 10 分に収まるかは測っていない（V-8）。この文書は期限の値を増やさない。収まらない時の扱いは実証の結果を見て別に決める。
- 失敗: conversion の 404・422（【公式】B）は `failed('exchange_failed')`。途中で失敗・取消・期限切れになった時、GitHub の側に作られた App は残る。葉は消さない（消す API に要る認証を持たない。利用者が GitHub の設定画面で消す）。画面の文で知らせるかは実装タスクで決める。
- 権限: 既決の最小権限のまま。`repo.create` は Administration write、`release.create` は Contents write、両方 Metadata read（#100 5.3。#100 の【未確定】はそのまま残る）。新しい scope・対象は足さない。
- 秘密: `code`・`client_secret`・`pem`・token は `context` と葉の process の中だけ。HTML（中継 page・callback page）・model・MCP の結果・log・stderr に出さない。

## 5. manifest の内容（【提案】。欄は【公式】A の表）

| 欄 | 値 | 備考 |
|---|---|---|
| `name` | `superbash-<乱数 8 桁の hex>` | 名前の一意性の規則は読んだ範囲に無い【未実証】 |
| `url` | 必須（A）。値は未定 | 候補: Superbash の公開 repo の URL。Sam のレビューで固定する |
| `redirect_url` | `start.callbackUrl` | ADR 0004 |
| `callback_urls` | `[start.callbackUrl]` | 10 個まで（A） |
| `setup_url` | `start.callbackUrl` | #100 5.2 の 2 段の形を保つ |
| `request_oauth_on_install` | `false` | #100 5.2（選ぶと Setup URL を登録できない） |
| `public` | `false` | A:「only accessible to the owner of the app」 |
| `default_permissions` | 選んだ機能に要る最小 | 4 章 |
| `default_events` | 付けない | webhook を使わない |
| `hook_attributes` | 付けない | 省ける事は【未実証】（GU-6）。A は中の `url` を必須と書くが、object 自体は必須と書いていない |

「Expire user authorization tokens」を manifest で指定する欄は A の表に無い。独立確認の報告では、公式の user access token のページに「新規登録は既定で期限付き」と在る（親はその原文を読み直していない）。Manifest で作った App が同じ既定になるかは【未実証】。期限なしだった時は、既存の `token_not_expiring` で `failed` になる（#100 7.2 のまま）。

## 6. App 設定と利用者 credential のライフサイクル（T2c）

| 物 | 出所 | 保持 | 捨てる時 |
|---|---|---|---|
| `code`（manifest） | 順 3 の callback | 葉の process の中だけ | 順 3 の終わり |
| `pem`・`webhook_secret` | conversion の応答 | 保持しない | 受けた直後 |
| `slug`・`client_id` | 同上 | `context.app` | 登録の終了（D-1 の B では保存） |
| `client_secret` | 同上 | `context.app` | 順 5 の交換の直後（D-1 の B では保存） |
| user access token 等 | 順 5 の交換 | `completed.credentials` → 共通側の `put` | #100 6・7 章のまま |

#46 の改め方（`packages/commands/src/github/lib/registration.ts`。型は【提案】）:

```ts
/** conversion で得て、context で段間だけ運ぶ App 設定。 */
interface AppFromManifest { slug: string; clientId: string; clientSecret: string; ownerLogin: string }
type Phase = 'features' | 'manifest' | 'setup' | 'oauth' | 'confirm';
export interface Deps { endpoints?: Endpoints; fetch?: typeof fetch }  // resolveAppConfig を除く
```

- `AppConfigResolver`・`Deps.resolveAppConfig`・`lib/register.ts` の `unsetAppConfig` を除く。葉から resolver を渡す口は作らない（設定の置き場が要らなくなる）。
- `begin`（220 行）: 設定の読取りと `callback_mismatch` の検査を除く。`callbackUrl` は自分で manifest に入れるので、不一致は起こらない。221 行（`context.callbackUrl` が無い）と endpoints が無い時だけ `app_config_missing` を残す。
- 248・270・350・420 行: `appConfig(deps)` を `context.app` の読取りに替える。形が合わなければ `invalid_input`。
- `permitsAll(cfg.permissions, features)` は、conversion の応答の `permissions` との照合（順 3）に移す。
- `REASONS` は増やさない（conversion の失敗は `exchange_failed`）。
- 葉は file・env・既存の資格情報から App 設定を読まない（handler の直読み無し）。

共通側（Rust）の変更は 3 章だけ。`put`/`get`・対象キー・`StoreJob` は変えない。#100 GQ-4（`client_secret` を manifest にも資格情報にも保存しない）は D-1 の A なら変わらない。

## 7. 公式根拠と未実証の境界

| 番号 | 事 | 区分 |
|---|---|---|
| V-1 | form の宛先・`manifest`・`state`・`redirect_url` への `code`（と `state`）の戻り・1 時間 | 【公式】A |
| V-2 | conversion の応答。B の説明文が明記するのは `id`・`pem`・`webhook_secret`。`slug`・`client_id`・`client_secret`・`owner`・`permissions`・`html_url` は B の 201 の例に在る（独立確認の報告。schema の本文は取得できていない） | 【公式】B（説明文と例）。例の欄が常に返る保証は【未実証】 |
| V-3 | conversion に認証が要らない事 | 【未実証】。B の例に `Authorization` が無い事だけが【公式】（GU-5） |
| V-4 | `redirect_url`・`callback_urls`・`setup_url` に LAN の `http` を GitHub が受理するか | 【未実証】（GU-7、ADR 0004 の 6） |
| V-5 | install URL の `state` が setup URL への戻りに付くか | 【未実証】（#100 5.3）。付かなければ順 4 は成り立たない |
| V-6 | `hook_attributes` の省略（A は中の `url` を webhook を付ける時の必須と書く）、Manifest で作った App の token 期限の既定、App 名の一意性 | 【未実証】 |
| V-7 | GitHub の公式画面（App 作成・install・認可）が Bantou の WebView で動くか | 【未実証】（#89 8.4） |
| V-8 | `action` の URL を画面の側で開く実装（C-12・C-15）、登録の期限 10 分（C-13）に 3 つの画面が収まるか、`context` の実際の大きさ | 【現行】未確認・未測定 |
| V-9 | install の開始 URL `<web>/apps/<slug>/installations/new` | 独立確認が取得した公式ページの範囲に記載が見つからなかった。#100 5.3 の形をそのまま使う。【未実証】 |
| V-10 | setup URL への戻りに `installation_id` が付く。偽装され得るので信用せず、install した利用者の user access token で installation との紐づきを確かめる | 【公式】（About the setup URL。独立確認の報告）。順 5 の照合（#100 5.3）がこれに当たる |
| V-11 | 認可は `login/oauth/authorize`。`redirect_uri` は登録済みの callback のどれかと一致。PKCE は `S256` だけ。user access token は 8 時間、refresh token は 6 か月 | 【公式】（Generating a user access token・Refreshing user access tokens。独立確認の報告） |
| V-12 | callback に loopback（`http://127.0.0.1` 等）・custom scheme を使える事 | 公式記載なし（独立確認の報告）。V-4 と同じく【未実証】 |

V-3〜V-7 は実 App 作成を伴うので、本人の許可の在る実証タスクで確かめる。この文書では確かめていない。

## 8. 本人の決定が要る事（2 点）

### D-1. 再登録のたびに App を作るか、App 設定を保存して使い回すか

既決: 自動 refresh 無し、期限切れは再登録。user access token は 8 時間で切れる（#100 7.1）。

| 案 | 内容 | 利点 | 欠点 |
|---|---|---|---|
| A | 登録ごとに App を作り、`client_secret` は登録の終わりで捨てる | 新しい保存先・新しい I/F が無い。GQ-4 のまま。秘密が残らない | 再登録のたびに利用者の GitHub に App が 1 つ増える。古い App は利用者が手で消す。毎回 App 作成と install の画面を通る |
| B | `slug`・`client_id`・`client_secret` を共通側に保存し、再登録は install 済みなら認可だけにする | App は 1 つ。再登録が短い | 保存先・`begin` へ渡す I/F が新しく要る。GQ-4 の訂正が要る。保存した `client_secret` の保護が要る |

作成者の案: 初回の実装は A（この文書の 4〜6 章は A で書いた）。8 時間ごとの再登録で App が増える事を許容できないなら B で、その時は保存の I/F を別の版で書く。

### D-2. App の所有者を個人に限るか、組織も選べるようにするか

`public:false` の App は所有者だけが使える（A）。form の宛先は個人と組織で違う（A）。

| 案 | 内容 | 影響 |
|---|---|---|
| P | 個人だけ。宛先は `settings/apps/new` 固定 | 入力欄が増えない。組織の repo は対象にできない見込み（private な個人所有 App を組織へ install できるかは【未実証】） |
| Q | 順 1 に任意の欄「組織名」を足し、在れば `organizations/<名>/settings/apps/new` | 組織の repo を対象にできる。利用者に組織での App 作成の権限が要る。入力した名は URL の path に入るので検査が要る |

作成者の案: P で始める。現行の対象キーは account の login で、組織を使う要求が在るなら Q を足す。

## 9. 範囲に入れていない事

実装、独立試験、実 App 作成、実認可、B 案の保存 I/F、#105（利用の時の扱い）、Gitea、callback URL の決め方（ADR 0004）、Bantou の WebView の動作。

## 10. 確認の範囲

- 読んだ物: 2 章の表の source（`git show` で該当の範囲だけ）、#100 の 5〜7 章、ADR 0004、#149 の Issue 本文、A・B の取得済みの写し（`scratch-149/verify/gh-manifest.md`・`gh-rest-apps.md`）、`9507cd55` の `no-preapp-auth.md` の見出しと 2 章の該当行。
- 独立確認の subagent（run 15454）: 公式資料（`docs.github.com` の Manifest・REST conversions・user access token・setup URL・callback URL・refresh の各ページ）の報告を受け取り、5 章・7 章（V-2・V-6・V-9〜V-12）へ統合した。親の既存の読み（V-1 の宛先・`state`・1 時間）と食い違いは無かった。現行 I/F の側は、subagent の検索が作業ディレクトリを読めず結果が無かったので、親が `git show`・`git grep` で読んだ物（2 章）だけに依る。親は subagent が引いた公式ページの原文を自分では読み直していない（A・B の写しを除く）。
- 実行していない物: build、試験、GitHub への要求。
