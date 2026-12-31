# GitHub 事前 App 登録なし登録（App Manifest flow）契約仕様（提案・第 1 版）

- 対象: #149 の 13:37 の T2a・T2b・T2c・T3。実装は #46、独立試験は別タスク。
- 状態: 【提案】。Sam のレビュー前。第 3 版（2026-12-31）: Board の技術レビュー（bb-mrwra9）を受け、「登録ごとに App を作る」案を取り下げた。App 設定を既存の credential record に入れ、期限切れの後は同じ App で認可だけをやり直す形に改めた（4.2・5.1・6・8 章）。本人の決定が要る事は 8 章の 2 点。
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
2. Manifest flow の開始は `POST` の form である（【公式】A）。現行の `Step::Interaction` は「開く URL」1 本だけを持つ（【現行】）ので、**form を載せた page を出す口が現行に無い**。共通側に「form の中継 page」を 1 つ足す（3 章）。
3. `redirect_url`・`setup_url`・`callback_urls` は全て ADR 0004 の callback URL（`start.callbackUrl`）1 本にする。新しい Host 依存・新しい callback path を足さない。
4. App は対象の account ごとに 1 つだけ作る。conversion が返す `slug`・`client_id`・`client_secret` は `completed.credentials` の `app` 欄に入れ、既存の credential record（scope・credentialRef・対象キーの 1 件）にそのまま保存する。別の保管場所は作らない。`pem`・`webhook_secret` は受けた process で捨てる。期限切れの後は、保存済みの App で認可だけをやり直す（4.2）。App は増えない。#46 の `resolveAppConfig`（常に undefined）は除く（6 章）。
5. 共通側に足す I/F は 2 つ: form の中継 page（3 章）と、登録の開始で既存 record を葉へ渡す欄 `existing`（6.2）。保存の型・`put`/`get`・対象キーの規則は変えない。自動 refresh は足さない。期限切れは再登録（既決）で、その再登録が再認可になる。
6. #100 GQ-4（`client_secret` を資格情報に保存しない）の訂正が要る。これが本人の決定 D-1（8 章）。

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
| C-17 | record の型は `serde_json::Value`。`put(scope, credential_ref, target_key, credentials: &Value)`・`get(scope, credential_ref, target_key) -> Value`。欄名の検査は無い。project の scope は file で、一時 file は `0o600`、親 directory は `0o700`、symlink の record は読み書きしない。path は `<scope dir>/<sha256(credentialRef)>/<sha256(targetKey)>.json` | `origin/feat/47-registration-with-96` `packages/superbash/src/credential.rs:115-121`・`:152-157`・`:192-197`・`:248`・`:342`（行番号は独立照合 run 16285 の報告） |
| C-18 | `completed.credentials` の検査は「空でない JSON object」だけ。key の whitelist は無い。例外は `holds_secret`（`password` 型で受けた入力の文字列がそのまま入っていると保存しない） | 同 `mcp/registration.rs:407-421`・`:248-258`（同上） |
| C-19 | `begin` の要求は `json!({ "op": "begin", "input": new.input, "context": start })` だけ。`start` は `registrationId`・`state`・任意の `callbackUrl`。`resume` も既存の `credentials` を運ぶ欄を持たない。登録の葉は保存の根を env でも sandbox でも読めない（C-16） | 同 `mcp/registration.rs:708-715`・`:524-535`、`mcp/exec.rs:336-369`（同上） |
| C-20 | 対象キーは `completed.target` で初めて決まる。`NewRegistration` は `scope_id`・`credential_ref`・`input`。初期入力に `target` が在る時は `completed.target` と不一致なら失敗にするだけで、`begin` の前の `get` には使わない。credentialRef 単位で record を並べる method は無い | 同 `mcp/registration.rs:605-611`・`:304-336`（同上） |
| C-21 | 同じ 3 つ組への `put` は record 全体を置き換える。前の欄は、新しい `completed` に入れ直さない限り残らない | 同 `credential.rs` の `put`（同上）、#100 GQ-13 |
| C-22 | #46 の葉の `begin` は `input` が空の object でなければ `invalid_input`。対象キーは account の login を小文字にした値 | `origin/feat/46-github-registration` `lib/registration.ts:215-218`・`:120-122`（同上） |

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

### 3.3 既存の手段で POST が出来ない根拠と、1 回用 id の最小の規則

既存の手段で出来ない根拠（【現行】）:

- App の画面（iframe）の中: `register.html` の CSP が `form-action 'none'`（C-14）。画面の中の form は送れない。
- `ui/open-link`: 引数は `{ url }` だけ（C-15）。URL を開く事しか出来ず、本文を付けられない。
- 葉の応答: `Interaction` は URL 1 本だけ（C-2）。葉は 1 step で終わる process で、page を出し続けられない。

1 回用 id の規則（【提案】。値と実装は Sam のレビューと実装タスクで決める。本人の決定にしない）:

| 事 | 規則 |
|---|---|
| 持ち主 | その `interaction` を返した登録レコード 1 件。id から引けるのはその登録の `url` と `fields` だけ |
| state との関係 | id は state と別の乱数（128 bit 以上）。id を知っていても callback の照合は通らない。callback は現行どおり state だけで照合する（C-5・C-11） |
| 期限 | その step の待ちが有効な間だけ。登録の期限（C-13）、取消、次の step への置換え、callback の受領で無効になる。最初の `GET` の成功で消費し、2 回目は 400 |
| 非露出 | id と `fields` は model・MCP の結果の本文・log・stderr に出さない。画面へ渡す `action.url` にだけ入る。中継 page の応答は `no-store`・`no-referrer` |
| 外部の宛先 | form の `action` は `https` だけ。中継 page の CSP の `form-action` はその origin 1 つに限る。宛先の origin を葉の宣言と照らすかは実装の設計で決める |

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
| 1 | `begin`。input は空 | `start.callbackUrl` と endpoints が在る事だけを見る。App 設定は読まない | `input`（利用機能と App の所有者。5.1） | `{v:2, phase:'features'}` | 【提案】 |
| 2 | `resume`（input） | 機能から最小の `default_permissions` を作り、manifest を組む（5 章）。action は個人なら `<web>/settings/apps/new?state=<start.state>`、組織なら `<web>/organizations/<名>/settings/apps/new?state=<start.state>` | `interaction`（`post.fields.manifest`） | `phase:'manifest', features` | 【公式】A の形、【提案】 |
| 3 | `resume`（callback。`code`） | `POST <api>/app-manifests/{code}/conversions`。応答の `slug`・`client_id`・`client_secret`・`permissions`・`owner` を取り、`pem`・`webhook_secret` は保持せず捨てる。応答の `permissions` が要求と合う事を見る | `interaction`（`<web>/apps/<slug>/installations/new?state=`） | `phase:'setup', features, app:{slug, clientId, clientSecret, ownerLogin}` | 【公式】A・B、【提案】 |
| 4 | `resume`（callback。`installation_id`） | #100 5.3 の順 3 と同じ。App 設定は `context.app` から読む | `interaction`（authorize。PKCE） | `phase:'oauth'`、`installationId`、`codeVerifier` | #100 |
| 5 | `resume`（callback。`code`） | #100 5.3 の順 4。`context.app.clientSecret` で交換 | `input`（対象の確認） | `phase:'confirm'`。`app` は順 6 まで保つ | #100 |
| 6 | `resume`（input） | #100 5.3 の順 5。`credentials` に `app:{slug, clientId, clientSecret, ownerLogin}` を足す | `completed` | 無し | #100・既決 |

- state: 共通側は step の起動のたびに新しい state を `start.state` で渡す（C-11）。葉はその step の `req.start.state` を URL に入れる。順 2・3・4 の待ちは、それぞれ別の state になる。照合と消費は共通側だけが行う（C-5）。葉は state を作らない。
- 期限: 順 2 の送信から順 3 の conversion まで 1 時間以内（【公式】A「You must complete this step ... within one hour」）。共通側の登録の期限の既定は 10 分（C-13）で、こちらが短いので既定のままならこちらに従う。App 作成・install・認可・対象の確認が 10 分に収まるかは測っていない（V-8）。この文書は期限の値を増やさない。収まらない時の扱いは実証の結果を見て別に決める。
- 失敗: conversion の 404・422（【公式】B）は `failed('exchange_failed')`。途中で失敗・取消・期限切れになった時、GitHub の側に作られた App は残る。葉は消さない（消す API に要る認証を持たない。利用者が GitHub の設定画面で消す）。画面の文で知らせるかは実装タスクで決める。
- 権限: 既決の最小権限のまま。`repo.create` は Administration write、`release.create` は Contents write、両方 Metadata read（#100 5.3。#100 の【未確定】はそのまま残る）。新しい scope・対象は足さない。
- 秘密: `code`・`pem` は葉の process の中だけ。`client_secret`・token は `context`・葉の process・credential record だけ。HTML（中継 page・callback page）・model・MCP の結果・log・stderr に出さない。

### 4.2 再認可（期限切れの後。App を作らない。【提案】）

上の表は初回（App を作る）の経路である。期限切れの後の再登録は、保存済みの App を使う。自動 refresh は足さない。

| 順 | 葉への入力 | 葉の処理 | 応答 |
|---|---|---|---|
| R1 | `begin`。input は `{target}`。要求に `existing`（6.2）が在る | `existing.credentials.app` の形を見る。正しければ manifest・conversion を飛ばす。無い・形が違う時は初回の経路（順 1）へ | `interaction`（authorize。PKCE。`client_id` は `app.clientId`）。`context` は `phase:'oauth', app, reauth:true` |
| R2 | `resume`（callback。`code`） | `app.clientSecret` で code 交換。`GET /user/installations` で、`app_slug` が `app.slug`、`account` の login が `target` の installation を探す | 在れば `input`（対象の確認）。無ければ `interaction`（install。順 3 の URL）で、以後は初回の順 4 から |
| R3 | `resume`（input） | #100 5.3 の順 5 | `completed`（同じ `target`。`credentials` に同じ `app` を入れ直す。C-21） |

- 再認可で利用者が通る GitHub の画面は認可の 1 つだけ（install が残っている時）。App 作成と install は通らない。
- 既存の App の web application flow で token を取り直せる事、code 交換に `client_secret` が要る事は【公式】（V-14）。
- 失敗: App が GitHub の側で消されている・secret が無効の時は、認可の画面か code 交換で止まり、`exchange_failed` または期限切れになる。その後は `target` を付けない初回の経路で作り直す（App が 1 つ出来る。古い App が残っていれば利用者が消す）。
- 機能を足して App の権限が足りない時は、既存の `permission_missing`。App の権限を葉から変える手段は持たない。
- `target` の出所: 利用の時、共通側は対象キーで `get` する（C-16）ので、期限切れの失敗は対象キーを知っている。再登録の案内に `target` を含める文は #105 の範囲。

## 5. manifest の内容（【提案】。欄は【公式】A の表）

| 欄 | 値 | 備考 |
|---|---|---|
| `name` | `superbash-<乱数 8 桁の hex>` | GitHub 全体で一意・34 文字以内（V-13）。この形は 18 文字。衝突した時の GitHub の画面の動きは【未実証】 |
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

### 5.1 App の所有者と、install・対象の選択は別の事

| 事 | どこで選ぶ | 根拠 |
|---|---|---|
| App の所有者（個人か、どの組織か） | 順 1 の画面。「自分の account」か組織名 1 つ。form の宛先がここで決まる | 【公式】A（宛先が個人と組織で違う）。組織は owner か、その組織の全 App を管理する権限を持つ人（V-13 と同じ報告） |
| install 先の account | GitHub の install の画面。`public:false` なので所有者の account だけが選べる | 【公式】（V-13） |
| 対象の repository | GitHub の install の画面（All repositories / Only select repositories）。その後、#100 5.3 の対象の確認（順 5→6）を通る | 【公式】（Installing a GitHub App。run 16283 の報告）、#100 |

- 対象の組織・repo の選択は削らない。組織の repo を対象にする時は、その組織を所有者にして App を作る（private な App は所有者の account にしか install できないため）。
- 組織への install には、登録の権限とは別に install の権限が要る（【公式】。App manager の役割は install の権限を含まない）。権限が無い時、GitHub は承認の依頼にする場合がある。その時の戻りは【未実証】（V-16）。
- 対象キーは install 先の account の login（C-22）で、所有者の login と同じになる。よって App 1 つと credential record 1 件が 1 対 1 に対応する。`app` 欄をその record に置く理由はこれである。
- 組織名は URL の path に入るので、英数字とハイフンだけを通す（【提案】）。
- `public:true`（誰でも install・認可できる）は採らない。

## 6. App 設定と利用者 credential のライフサイクル（T2c）

| 物 | 出所 | 保持 | 捨てる時 |
|---|---|---|---|
| `code`（manifest） | 順 3 の callback | 葉の process の中だけ | 順 3 の終わり |
| `pem`・`webhook_secret` | conversion の応答 | 保持しない | 受けた直後 |
| `slug`・`client_id`・`client_secret`・`ownerLogin` | 同上 | 段間は `context.app`。完了で `completed.credentials.app` → 共通側の `put` | record が置換・削除される時。再認可の `completed` に同じ `app` を入れ直す（C-21） |
| `existing`（6.2） | 共通側の `get` | `begin` の要求の中だけ。葉は `app` を `context.app` へ移す | `begin` の終わり |
| user access token 等 | 順 5 の交換 | `completed.credentials` → 共通側の `put` | #100 6・7 章のまま |

#46 の改め方（`packages/commands/src/github/lib/registration.ts`。型は【提案】）:

```ts
/** conversion で得て、context で段間だけ運ぶ App 設定。 */
interface AppFromManifest { slug: string; clientId: string; clientSecret: string; ownerLogin: string }
type Phase = 'features' | 'manifest' | 'setup' | 'oauth' | 'confirm';
export interface Deps { endpoints?: Endpoints; fetch?: typeof fetch }  // resolveAppConfig を除く
```

- `AppConfigResolver`・`Deps.resolveAppConfig`・`lib/register.ts` の `unsetAppConfig` を除く。葉から resolver を渡す口は作らない（設定の置き場が要らなくなる）。
- `begin`（215〜220 行）: `input` は `{}` か `{target}` だけを通す。`existing.credentials.app` が在れば 4.2、無ければ初回。設定の読取りと `callback_mismatch` の検査を除く。`callbackUrl` は自分で manifest に入れるので、不一致は起こらない。221 行（`context.callbackUrl` が無い）と endpoints が無い時だけ `app_config_missing` を残す。
- 248・270・350・420 行: `appConfig(deps)` を `context.app` の読取りに替える。形が合わなければ `invalid_input`。
- `permitsAll(cfg.permissions, features)` は、conversion の応答の `permissions` との照合（順 3）に移す。
- `REASONS` は増やさない（conversion の失敗は `exchange_failed`）。
- 葉は file・env から App 設定を読まない。既存の資格情報は、共通側が stdin の要求に載せた `existing` だけから受ける（handler の直読み無し）。

### 6.2 既存 record を登録の開始へ渡す（共通 I/F の追加。【提案】）

既存だけで出来る事（【現行】）:

- `completed.credentials` に `app` 欄を足して保存する。共通側は中身を見ない（C-17・C-18）。別の保管場所・新しい保存の method は要らない。
- 利用の時の葉は、保存した object 全体を stdin で受ける（C-16）。

既存だけでは出来ない事（【現行】）:

- 登録の `begin`・`resume` に既存 record を運ぶ欄が無い。登録の葉は保存の根を読めない（C-19）。
- `get` に要る対象キーは `completed` まで決まらない。`begin` の前に `get` を呼ぶ処理が無い（C-20）。
- #46 の葉は `begin` の `input` が空でないと拒む（C-22）。
- #100 GQ-4・6.1 は `client_secret` を資格情報に入れないと決めている。

足す物（これだけ）:

1. 登録の開始の初期入力に `target` が在る時、共通側は `begin` の前に `get(scope, credentialRef, target)` を行い、record が在れば要求に `existing: { target, credentials }` を足す。無い時・`target` が無い時は足さない（現行と同じ要求）。`resume` には足さない。
2. `existing` は stdin の要求だけで渡す。argv・env・保存の根は現行どおり渡さない。model・MCP の結果・log に出さない（`context` と同じ扱い）。
3. 葉は `existing.credentials.app` だけを読む。古い token は使わない。

足さない物: 別の保管場所、record の列挙、対象キーの規則の変更、`put` の変更、自動 refresh。`existing` は provider に依らない（GitHub の語を共通側に入れない）。

残る事: 利用の時の葉にも `app.clientSecret` が渡る（共通側は中身を解釈しないので除けない。C-16）。利用の葉は token と同じ信頼の範囲で扱う。隠す仕組みはこの版に入れない。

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
| V-13 | private な App は所有者の account にだけ install できる。個人・組織とも登録できる App は 100 個まで。App 名は GitHub 全体で一意、34 文字以内 | 【公式】（Making a GitHub App public or private・Registering a GitHub App。独立確認 run 16283 の報告。親は原文を読み直していない） |
| V-14 | 期限切れの後、既存の App の web application flow で user access token を取り直せる。code 交換の `client_secret` は Required。`GET /user/installations` の応答例に installation の `account`・`app_slug` が在る | 【公式】（Refreshing user access tokens・Generating a user access token・REST installations。同上） |
| V-15 | 既存の `client_secret` を後から API で取り直す手段 | 公式記載なし（同上）。「保存しなければ再認可できない」という 6 章の前提はこれに依る |
| V-16 | 組織の宛先への Manifest の POST が通る権限の判定、組織所有の private な App の install・認可が 4 章の順で通るか、install が承認の依頼になった時の戻り | 【未実証】 |

V-3〜V-7・V-16 は実 App 作成を伴うので、本人の許可の在る実証タスクで確かめる。この文書では確かめていない。

## 8. 本人の決定が要る事（2 点）

第 2 版からの変更:

- 「登録ごとに App を作る」案（旧 D-1 の A）は取り下げた。8 時間ごとに App が増え、登録できる App は 100 個まで（V-13）で、運用にならない（Board bb-mrwra9）。
- 旧 D-2（所有者を個人に限るか）は決定事項から外した。所有者は順 1 で個人・組織のどちらも選べ、対象の repo の選択は残す（5.1）。
- 新しい I/F（3 章の中継 page、6.2 の `existing`）の形は Sam のレビューで決める。本人の決定にしない。

### D-1. `client_secret` を credential record に保存してよいか（#100 GQ-4 の訂正）

| 案 | 内容 | 結果 |
|---|---|---|
| 可（作成者の案） | GQ-4 を「`client_secret` は manifest に入れない。資格情報 record では `app` 欄にだけ入れる」に訂正する | App は対象の account ごとに 1 つ。再登録は認可の画面 1 つ。project の scope では `client_secret` が `0o600` の file に残る（C-17）。利用の時の葉にも渡る（6.2） |
| 不可 | GQ-4 のまま | 再認可が出来ない（code 交換に `client_secret` が要る。V-14。後から取り直す API は公式に無い。V-15）。残るのは、取り下げた「毎回 App を作る」か、利用者が GitHub の設定画面で secret を作り直して入力する形（手入力で、制約に反する） |

device flow は `client_secret` 無しで token を取れると独立確認（run 15454）の報告に在るが、App の設定で事前に有効にする操作が要り、manifest の欄（A の表）に無い。採らない。

### D-2. 実 App 作成・実認可を伴う実証を許可するか

V-3〜V-7・V-16 は、実際に App を作らないと確かめられない。特に V-4（LAN の `http` の callback を GitHub が受理するか）と V-5（install の後の戻りに `state` が付くか）は、通らなければ 4 章の順が成り立たない。

- 許可する時に決める事: 実証に使う account（個人 1 つ。組織の経路も確かめるなら組織 1 つ）。作った App は実証の後に消す。
- 許可しない時: V-4・V-5 が【未実証】のまま #46 の実装に入る事になる。作成者の案は、実装の前に実証する。

## 9. 範囲に入れていない事

実装、独立試験、実 App 作成、実認可、利用の時の葉から `app` 欄を隠す仕組み、再登録の案内の文、#105（利用の時の扱い）、Gitea、callback URL の決め方（ADR 0004）、Bantou の WebView の動作。

## 10. 確認の範囲

- 読んだ物: 2 章の表の source（`git show` で該当の範囲だけ）、#100 の 5〜7 章、ADR 0004、#149 の Issue 本文、A・B の取得済みの写し（`scratch-149/verify/gh-manifest.md`・`gh-rest-apps.md`）、`9507cd55` の `no-preapp-auth.md` の見出しと 2 章の該当行。
- 独立確認の subagent（run 15454）: 公式資料（`docs.github.com` の Manifest・REST conversions・user access token・setup URL・callback URL・refresh の各ページ）の報告を受け取り、5 章・7 章（V-2・V-6・V-9〜V-12）へ統合した。親の既存の読み（V-1 の宛先・`state`・1 時間）と食い違いは無かった。現行 I/F の側は、subagent の検索が作業ディレクトリを読めず結果が無かったので、親が `git show`・`git grep` で読んだ物（2 章）だけに依る。親は subagent が引いた公式ページの原文を自分では読み直していない（A・B の写しを除く）。
- 実行していない物: build、試験、GitHub への要求。
- 第 3 版の独立確認: run 16283（公式資料。組織の経路・private の install の範囲・再認可・上限）と run 16285（現行 I/F。record の型・`completed` の検査・`begin` の要求・対象キーの時点）の報告を 2 章（C-17〜C-22）・5.1・6.2・7 章（V-13〜V-16）へ統合した。C-17〜C-22 の行番号は run 16285 の報告の値。親は `begin` の要求の行・`put`/`get` の宣言・`env_remove`・葉の `begin` の `input` の検査だけを `git show` で読み直した。run 16283 が引いた公式ページの原文は親は読み直していない。
