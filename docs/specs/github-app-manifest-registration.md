# GitHub 事前 App 登録なし登録（App Manifest flow）契約仕様（提案・第 1 版）

- 対象: #149 の 13:37 の T2a・T2b・T2c・T3。実装は #46、独立試験は別タスク。
- 状態: 【提案】。実装は無い。Sam レビューの反映（2026-12-31。Board 指示 bb-busate）: 欄名 `registration` を既存の record の内部の技術契約として採用した。App 作り直しの選択 UI は取り下げ、既存の App の再認可を優先し、失効・破損は明示の誤りにする（自動で App を作り直さない）。#100 GQ-4 の「`client_secret` を保存しない」を同じ PR で訂正した（4.2・6.3・6.4・8 章）。第 4 版の残判断の反映（2026-12-31。Board 指示 bb-ixidb7）: D-1 は Sam の技術判断で「GQ-4 を訂正する」、6.3 の 2 つの規則は採用方向、D-2（実 App 作成・実認可）は不許可と回答された。保管と再認可の規則・旧 record の互換・試験条件を 6.4 に書いた。第 4 版（2026-12-31）: Board の指示（bb-vrj7h6）を受け、保存・取得の軸の記述を ADR 0001 と F6 `6896d2ea` に合わせて訂正した。第 3 版の「対象の account ごとに 1 つ」「scope・credentialRef・対象キーの 1 件」「対象キーは `completed.target` まで決まらない」は撤回した（2 章 C-16〜C-24、4.2、5.1、6.2、6.3、8 章）。第 3 版（2026-12-31）: Board の技術レビュー（bb-mrwra9）を受け、「登録ごとに App を作る」案を取り下げた。App 設定を既存の credential record に入れ、期限切れの後は同じ App で認可だけをやり直す形に改めた（4.2・5.1・6・8 章）。本人の決定が要る事は 8 章の 2 点。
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
4. App は、接続元キーと最上位 command `github` の組に 1 つだけ持つ（ADR 0001 D3。record が 1 件なので App 設定も 1 つ）。conversion が返す `slug`・`client_id`・`client_secret` は `completed.credentials` の `registration.app` 欄（6.3・6.4）に入れ、既存の credential record（接続元キーと最上位 command 名で決まる 1 件。C-17）に保存する。App の所有者・installation・許可された repository は保存キーではなく record の内容である。別の保管場所は作らない。`pem`・`webhook_secret` は受けた process で捨てる。期限切れの後は、保存済みの App で認可だけをやり直す（4.2）。App は増えない。#46 の `resolveAppConfig`（常に undefined）は除く（6 章）。
5. 共通側に足す I/F は 2 つ: form の中継 page（3 章）と、登録の開始で既存 record を葉へ渡す欄 `existing`（6.2）。保存の型・`put`/`get`・保存の軸は変えない。新しい key・複数の credential は作らない。`client_secret` を利用の時の葉へ渡さないための規則は 6.3 の 2 つ（bb-busate で技術契約として採用。未実装）。自動 refresh は足さない。期限切れは再登録（既決）で、その再登録が再認可になる。
6. #100 GQ-4（`client_secret` を資格情報に保存しない）は訂正する（D-1。bb-ixidb7 で Sam の技術判断として回答された。8 章）。訂正の文の案は 6.4。#100 の本文はこの branch では書き替えていない。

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
| C-16 | 利用の時、共通側は `manager.get(&scope, top_name)` の結果を `{credentialRef, credentials}` として葉の stdin へ渡す（record の object 全体。欄を選ぶ処理は無い）。直前の注釈は「保存の軸は接続元キーと最上位 command 名だけ（ADR 0001）。実行引数は使わない。」。葉の起動では `CREDENTIAL_ROOT_ENV` を除く（`c.env_remove`） | F6 `6896d2ea` `packages/superbash/src/mcp/server.rs:456-466`、`mcp/exec.rs:307`・`:343`（親が `git show` で読んだ） |
| C-17 | record の型は `serde_json::Value`。`put(&self, scope: &ScopeId, command_name: &str, credentials: &Value)`・`get(&self, scope: &ScopeId, command_name: &str) -> Result<Value, CredentialError>`。`command_name` の注釈は「解決済みの最上位 command の名前」。`ScopeId` は `Project(name)`。path は `credential_scope_dir(root, project).join(format!("{}.json", hex_sha256(command_name)))`。credentialRef・対象 account・org / repo・target は引数にも path にも無い。file は `0o600`、directory は `0o700` | F6 `6896d2ea` `packages/superbash/src/credential.rs:96-128`・`:139-140`・`:191`・`:201`・`:280`・`:295`（同上） |
| C-18 | （旧 branch の報告。F6 では読み直していない）`completed.credentials` の検査は「空でない JSON object」だけ。key の whitelist は無い。例外は `holds_secret`（`password` 型で受けた入力の文字列がそのまま入っていると保存しない） | 同 `mcp/registration.rs:407-421`・`:248-258`（同上） |
| C-19 | `begin` の要求は `json!({ "op": "begin", "input": new.input, "context": start })` だけ。`start` は `registrationId`・`state`・任意の `callbackUrl`。既存の `credentials` を運ぶ欄は無い。葉は保存の根を env で受けない（C-16） | F6 `6896d2ea` `mcp/registration.rs:715-722`。`resume` の要求は F6 では読み直していない（run 16285 の旧 branch の報告では欄なし） |
| C-20 | 登録の開始の時点で、保存の軸の 2 つは共通側に揃っている。共通側は `NewRegistration { owner: caller.owner.clone(), scope_id: caller.scope_id.clone(), command: plan.command, top_command: plan.top_command, credential_ref, input: plan.input }` を組んでから `registry.create(new)` を呼ぶ。`top_command` の注釈は「登録を宣言した要素の最上位 command の名前（保存の軸。ADR 0001）」。保存は `.put(` に `&job.top_command` を渡す。`StoreJob.target` の注釈は「`completed.target`。保存キーには使わない」で、`want != job.target` の比較に使う。`manager.get(` の一致は `server.rs:457`（利用の時）だけで、登録の開始の経路に `get` の呼出しは無い | F6 `6896d2ea` `mcp/server.rs:237-248`・`:341`・`:356-358`・`:457`、`mcp/registration.rs:607-628`（同上） |
| C-21 | 同じ接続元キー・同じ最上位 command 名への `put` は同じ path の file へ書く（C-17）。record は 1 件だけである。`store_project` は `serde_json::to_vec(credentials)` の全体を一時 file（`0o600`）へ書き、`fs::rename(&tmp, &path)` で置き換える。前の record と混ぜる処理は無いので、前の欄は新しい `completed` に入れ直さない限り残らない。既に在る record が通常の file でない時（symlink 等）は書く前に `StoreFailed`。ADR 0001 D4 は「同じコマンドの再登録の扱い」を未決定としている | F6 `6896d2ea` `credential.rs:143-182`（親が `git show` で読んだ）、`origin/develop` `docs/adr/0001-credential-connection-source-key.md:70-75` |
| C-22 | #46 の葉の `begin` は `input` が空の object でなければ `invalid_input`。葉が `completed.target` に入れる値は account の login を小文字にした値（保存キーではない。C-20） | `origin/feat/46-github-registration` `lib/registration.ts:215-218`・`:120-122`（run 16285 の報告） |
| C-23 | ADR 0001 D3:「同じ接続元キーと同じコマンドに対する資格情報は一件である」「複数の資格情報から選択する仕様はない」「targetKey・targetBinding を保存キーとして追加する仕様はない」「認可対象と権限は、個別の資格情報の内容であり、保存キーとは区別する」。D1: 接続元キーは HTTP ヘッダー `X-Superbash-Project` の値 | `origin/develop` `docs/adr/0001-credential-connection-source-key.md:62-68`、D1 |
| C-24 | #100 GQ-4:「App の slug・`client_id`・callback・権限構成は、provider 個別の既存の設定の経路に置く。`client_secret` の実値は manifest にも資格情報にも保存しない」 | `origin/develop` `docs/specs/github-credential-registration.md:395` |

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
  autoSubmit?: true;                 // #214。post が在る時だけ意味を持つ（ADR 0008）
  wait: { type: 'callback' };
  context: Record<string, unknown> }
```

共通側（Rust）:

- `Step::Interaction` に `post: Option<Map<String,String>>` を足す。`post` が無い時の動作は現行のまま。
- `post` が在る時、共通側は `url` と `fields` を登録レコードに持ち、画面へ渡す `action.url` を **自分の中継 URL** に差し替える: `<callback URL と同じ origin>/credential/form/<推測できない 1 回用の id>`。origin は ADR 0004 で固定した callback URL から作る（新しい設定を足さない）。
- `GET /credential/form/<id>`: 待機中の登録の id の時だけ 200。固定の HTML（`<form method="post" action="<url>">` と hidden の欄、送信ボタン 1 つ）を返す。値は HTML escape する。script で自動送信しない（A の「click」に合わせる）。【#214 で改訂】葉が `autoSubmit: true` を返し、宛先の origin が toolset の静的な `autoSubmitOrigin` と一致し、ADR 0008 の他の条件も満たす時だけ、固定の script で自動で送る。他は手で押す。header は callback と同じ（`no-store`・`no-referrer`）。未知・期限切れ・取消済みは同じ 400。
- 中継 page は App の画面（`register.html`）とは別の HTTP の文書である。App の画面の CSP（C-14 の `form-action 'none'`）は変えない。中継 page 自身の CSP は `default-src 'none'; form-action <url の origin>` とする（【提案】）。【#214】自動の page だけ、script の sha256 と `frame-ancestors 'none'` を足す（ADR 0008）。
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
| 期限 | その step の待ちが有効な間だけ。登録の期限（C-13）、取消、次の step への置換え、callback の受領で無効になる。最初の `GET` の成功で消費し、2 回目は 400。【#214】自動で送ってよい form への、画面遷移で無い要求（prefetch・HEAD・iframe・fetch）は 400 で、消費しない（ADR 0008） |
| 非露出 | id と `fields` は model・MCP の結果の本文・log・stderr に出さない。画面へ渡す `action.url` にだけ入る。中継 page の応答は `no-store`・`no-referrer` |
| 外部の宛先 | form の `action` は `https` だけ。中継 page の CSP の `form-action` はその origin 1 つに限る。宛先の origin を葉の宣言と照らすかは実装の設計で決める。【#214】自動で送る時は、toolset の静的な `autoSubmitOrigin` と完全に一致する事を必須にする。手で押す時は照らさない（ADR 0008） |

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
  U->>G: POST manifest（#214: 条件を満たせば自動。他は利用者が押す。ADR 0008）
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
  S->>S: put(scope, top_command, credentials)
```

| 順 | 葉への入力 | 葉の処理 | 応答 | `context`（段間） | 区分 |
|---|---|---|---|---|---|
| 1 | `begin`。input は空 | `start.callbackUrl` と endpoints が在る事だけを見る。App 設定は読まない | `input`（利用機能と App の所有者。5.1） | `{v:2, phase:'features'}` | 【提案】 |
| 2 | `resume`（input） | 機能から最小の `default_permissions` を作り、manifest を組む（5 章）。action は個人なら `<web>/settings/apps/new?state=<start.state>`、組織なら `<web>/organizations/<名>/settings/apps/new?state=<start.state>` | `interaction`（`post.fields.manifest`） | `phase:'manifest', features` | 【公式】A の形、【提案】 |
| 3 | `resume`（callback。`code`） | `POST <api>/app-manifests/{code}/conversions`。応答の `slug`・`client_id`・`client_secret`・`permissions`・`owner` を取り、`pem`・`webhook_secret` は保持せず捨てる。応答の `permissions` が要求と合う事を見る | `interaction`（`<web>/apps/<slug>/installations/new?state=`） | `phase:'setup', features, app:{slug, clientId, clientSecret, ownerLogin}` | 【公式】A・B、【提案】 |
| 4 | `resume`（callback。`installation_id`） | #100 5.3 の順 3 と同じ。App 設定は `context.app` から読む | `interaction`（authorize。PKCE） | `phase:'oauth'`、`installationId`、`codeVerifier` | #100 |
| 5 | `resume`（callback。`code`） | #100 5.3 の順 4。`context.app.clientSecret` で交換 | `input`（対象の確認） | `phase:'confirm'`。`app` は順 6 まで保つ | #100 |
| 6 | `resume`（input） | #100 5.3 の順 5。`credentials` に `registration:{app:{slug, clientId, clientSecret, ownerLogin}}` を足す | `completed` | 無し | #100・既決 |

- state: 共通側は step の起動のたびに新しい state を `start.state` で渡す（C-11）。葉はその step の `req.start.state` を URL に入れる。順 2・3・4 の待ちは、それぞれ別の state になる。照合と消費は共通側だけが行う（C-5）。葉は state を作らない。
- 期限: 順 2 の送信から順 3 の conversion まで 1 時間以内（【公式】A「You must complete this step ... within one hour」）。共通側の登録の期限の既定は 10 分（C-13）で、こちらが短いので既定のままならこちらに従う。App 作成・install・認可・対象の確認が 10 分に収まるかは測っていない（V-8）。この文書は期限の値を増やさない。収まらない時の扱いは実証の結果を見て別に決める。
- 失敗: conversion の 404・422（【公式】B）は `failed('exchange_failed')`。途中で失敗・取消・期限切れになった時、GitHub の側に作られた App は残る。葉は消さない（消す API に要る認証を持たない。利用者が GitHub の設定画面で消す）。画面の文で知らせるかは実装タスクで決める。
- 権限: 既決の最小権限のまま。`repo.create` は Administration write、`release.create` は Contents write、両方 Metadata read（#100 5.3。#100 の【未確定】はそのまま残る）。新しい scope・対象は足さない。
- 秘密: `code`・`pem` は葉の process の中だけ。`client_secret`・token は `context`・葉の process・credential record だけ。HTML（中継 page・callback page）・model・MCP の結果・log・stderr に出さない。

### 4.2 再認可（期限切れの後。App を作らない。【提案】）

上の表は初回（App を作る）の経路である。期限切れの後の再登録は、保存済みの App を使う。自動 refresh は足さない。

| 順 | 葉への入力 | 葉の処理 | 応答 |
|---|---|---|---|
| R1 | `begin`。input は空。要求に `existing`（6.2）が在る | `existing.registration.app` の形を見る。正しければ manifest・conversion を飛ばす。`existing` が無い時は初回の経路（順 1）へ。`existing` が在って形が違う（破損）時は `failed`（`invalid_input`）で止め、App を作らない | `interaction`（authorize。PKCE。`client_id` は `app.clientId`）。`context` は `phase:'oauth', app, reauth:true` |
| R2 | `resume`（callback。`code`） | `app.clientSecret` で code 交換。`GET /user/installations` で、`app_slug` が `app.slug` の installation を探す | 在れば `input`（対象の確認）。無ければ `interaction`（install。順 3 の URL）で、以後は初回の順 4 から |
| R3 | `resume`（input） | #100 5.3 の順 5 | `completed`（`credentials.registration` に同じ `app` を入れ直す。C-21） |

- 再認可で利用者が通る GitHub の画面は認可の 1 つだけ（install が残っている時）。App 作成と install は通らない。
- 既存の App の web application flow で token を取り直せる事、code 交換に `client_secret` が要る事は【公式】（V-14）。
- 失敗（失効）: App が GitHub の側で消されている・secret が無効の時は、認可の画面か code 交換で止まり、`exchange_failed` または期限切れになる。葉は明示の誤りで止まり、初回の経路へ自動で移らない（App を作り直さない）。既存の record は変わらない（6.4）。保存済みの `app` の形が違う（破損）時は R1 で `invalid_input`。その後の回復の入り方（record を消す、App を作り直す）は bb-busate で未合意とされ、この版では固定しない。
- 機能を足して App の権限が足りない時は、既存の `permission_missing`。App の権限を葉から変える手段は持たない。
- 再認可の開始に `target` の入力は要らない。保存の軸（接続元キーと最上位 command 名）は、登録の開始の時点で共通側が持っている（C-20）。第 3 版の「共通側は対象キーで `get` する」は誤りで、撤回した。
- App を作り直す選択の UI（bb-ixidb7 の反映で書いた「同じ App で認可し直す / App を作り直す」）は取り下げた（bb-busate: 未合意・不要）。`existing.registration.app` が正しい形で在る時は、常に同じ App の再認可になる。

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

- 【#230】初回の順 1 は「一覧用 App の作成と認可 → 対象を 1 つ選ぶ → 操作を選ぶ」に替わった（ADR 0006）。所有者は名前の入力ではなく一覧から決まり、install 先は account の id でも照合する。4 章の表の順 1（機能と所有者の入力）は旧い形である。
- 対象の組織・repo の選択は削らない。組織の repo を対象にする時は、その組織を所有者にして App を作る（private な App は所有者の account にしか install できないため）。
- 組織への install には、登録の権限とは別に install の権限が要る（【公式】。App manager の役割は install の権限を含まない）。権限が無い時、GitHub は承認の依頼にする場合がある。その時の戻りは【未実証】（V-16）。
- App の所有者・installation の id・許可された repository は record の内容であり、保存キーではない（C-23）。接続元キーと `github` の組に record は 1 件なので、その接続元で使える App は 1 つ、install 先は（`public:false` なので）その所有者の account 1 つである。別の所有者に替える時は登録し直しで、record は置き換わる（C-21）。古い App は GitHub に残り、利用者が消す。第 3 版の「対象キーが所有者の login と同じなので App と record が 1 対 1」という説明は撤回した。
- 組織名は URL の path に入るので、英数字とハイフンだけを通す（【提案】）。
- `public:true`（誰でも install・認可できる）は採らない。

## 6. App 設定と利用者 credential のライフサイクル（T2c）

| 物 | 出所 | 保持 | 捨てる時 |
|---|---|---|---|
| `code`（manifest） | 順 3 の callback | 葉の process の中だけ | 順 3 の終わり |
| `pem`・`webhook_secret` | conversion の応答 | 保持しない | 受けた直後 |
| `slug`・`client_id`・`client_secret`・`ownerLogin` | 同上 | 段間は `context.app`。完了で `completed.credentials.registration.app` → 共通側の `put` | record が置換・削除される時。再認可の `completed` に同じ `app` を入れ直す（C-21） |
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
- `begin`（215〜220 行）: `input` の検査は現行のまま（空の object だけ。C-22）。`existing.registration.app` が在れば 4.2、無ければ初回。設定の読取りと `callback_mismatch` の検査を除く。`callbackUrl` は自分で manifest に入れるので、不一致は起こらない。221 行（`context.callbackUrl` が無い）と endpoints が無い時だけ `app_config_missing` を残す。
- 248・270・350・420 行: `appConfig(deps)` を `context.app` の読取りに替える。形が合わなければ `invalid_input`。
- `permitsAll(cfg.permissions, features)` は、conversion の応答の `permissions` との照合（順 3）に移す。
- `REASONS` は増やさない（conversion の失敗は `exchange_failed`）。
- 葉は file・env から App 設定を読まない。既存の資格情報は、共通側が stdin の要求に載せた `existing` だけから受ける（handler の直読み無し）。

### 6.2 既存 record を登録の開始へ渡す（共通 I/F の追加。【提案】）

既存だけで出来る事（【現行】F6 `6896d2ea`）:

- `completed.credentials` に `registration.app` 欄を足して保存する。保存先は、接続元キーと最上位 command 名で決まる 1 件（C-17）。新しい key・別の保管場所・新しい method は要らない（欄名の検査が無い事は C-18。旧 branch の報告）。
- 登録の開始の時点で、`get` に要る 2 つの値（`caller.scope_id` と `plan.top_command`）は共通側に揃っている（C-20）。入力の `target` も `completed` も待たずに `get(scope, top_command)` を呼べる。

既存だけでは出来ない事:

- 登録の開始の経路に `get` の呼出しが無い。`begin` の要求に既存 record を運ぶ欄が無い（C-19・C-20）。葉は保存の根を受けない（C-16）。
- #100 GQ-4 は `client_secret` を資格情報に保存しないと決めていた（C-24）。bb-busate により、この点だけを同じ PR で訂正した（6.4）。

足す物（これだけ。実装は無い）:

1. 登録の開始で、共通側は `registry.create` の前に `get(scope, top_command)` を呼ぶ。record の最上位に欄 `registration` が在れば、`begin` の要求に `existing: { registration }` だけを足す（6.3）。record が無い時・欄が無い時は足さない（現行と同じ要求）。それ以外の読取りの失敗は登録の開始を失敗にする（6.4）。`resume` には足さない。
2. `existing` は stdin の要求だけで渡す。argv・env・保存の根は現行どおり渡さない。model・MCP の結果・log に出さない（`context` と同じ扱い）。
3. 葉は `existing.registration.app` だけを読む。古い token は使わない。

足さない物: 新しい保存キー、複数の credential、別の保管場所、record の列挙、`put`/`get` の宣言の変更、初期入力の `target`、自動 refresh。`existing` は provider に依らない（GitHub の語を共通側に入れない）。

第 3 版からの訂正: 第 3 版は「初期入力に `target` が在る時だけ `get(scope, credentialRef, target)` を行う」と書いた。保存の軸に credentialRef と target は無い（C-17）ので誤りである。`target` の入力と、#46 の `begin` の `input` の検査の変更は要らなくなった。

### 6.3 `client_secret` を要らない所へ渡さない事（【提案】。bb-busate で技術契約として採用。未実装）

Board の条件（bb-vrj7h6）: `client_secret` は共通側の保護された record にだけ持ち、通常の利用の葉・HTML・model・log へ渡さない。

現行 I/F で確かめた事（F6 `6896d2ea`）:

- 通常の利用の葉へは渡る。`server.rs:457-466` は `get` の結果の object 全体を `credentials` として stdin に載せ、欄を選ばない（C-16）。record に `app.clientSecret` を入れると、現行のままでは利用の葉へ渡る。既存 I/F だけでは Board の条件を満たせない。
- UI・log について、F6 の `mcp/registration.rs` には注釈「`context`・state・`credentials` は、ここから UI・log へ出さない。`View` は秘密を持たない。」（`:4`）と「UI へ返せる状態。秘密（`context`・state・`credentials`・`reason`）を持たない。」（`:553`）が在る。これは注釈の文である。追加確認で grep の範囲は確かめた（10 章の末尾）。HTML・model・log へ `credentials` が出ない事を code の経路の全部を追って確かめてはいない（未検証）。

条件を満たす最小の案（bb-busate で採用。未実装）:

- record の最上位に、登録の時だけ使う欄を 1 つ決める（名前は `registration`。bb-busate で、既存の opaque な record の内部の技術契約として採用。provider に依らない）。
- 共通側は、利用の時はこの欄を除いた object を `credentials` として渡す。登録の `begin` では、この欄だけを `existing: { registration }` として渡す（古い token は登録の葉へも渡らない）。
- 共通側は欄の中身を解釈しない。足す規則は「最上位の 1 欄を利用の時に除く」「`begin` でその欄だけを渡す」の 2 つ。
- GitHub の葉は `registration.app` に `slug`・`clientId`・`clientSecret`・`ownerLogin` を入れる。4 章・4.2・6 章の欄の名前はこの形に書き替えた（bb-ixidb7 の反映）。

採らない時は、利用の葉へ `client_secret` が渡り、Board の条件に反する。bb-ixidb7 で採用方向と回答され、bb-busate（`f9eb4d07` の 6.4 の Sam レビュー）で欄の名前 `registration` を技術契約として採用した。

### 6.4 登録専用値の保管と再認可の規則（bb-ixidb7・bb-busate の反映。欄名と規則は技術契約として採用。実装は無い）

6.2・6.3 をまとめ、残っていた未確定の点を埋める。共通側は `registration` の中身を解釈しない。

| 事 | 規則 | 根拠・区分 |
|---|---|---|
| 同じキー | 保存・取得は接続元キーと最上位 command 名（`github`）の 1 件だけ。新しい key・複数の credential・別の保管場所は作らない | C-17・C-23。【現行】のまま |
| record の形 | 最上位の欄 `registration` が登録専用の値（GitHub は `registration.app` に `slug`・`clientId`・`clientSecret`・`ownerLogin`）。それ以外の欄が利用の時の値（token 等） | 6.3。【提案】 |
| 利用の時（規則 1） | 共通側は `get` の結果から最上位の `registration` を除いた object を `credentials` として葉の stdin へ渡す | 6.3。【提案】。現行は全体を渡す（C-16） |
| 登録の開始（規則 2） | 共通側は `registry.create` の前に `get(scope, top_command)` を呼び、`registration` が在れば `begin` の要求に `existing: { registration }` だけを足す。token 等は登録の葉へ渡さない。`resume` には足さない | 6.2。【提案】。2 つの値が揃う事は C-20 |
| 既存の登録の状態 | record 無し: `existing` 無し、初回の経路。record 在り・`registration` 無し（旧 record）: `existing` 無し、初回の経路。`registration` 在り: `existing` を渡す。葉は形が正しければ 4.2（再認可）、形が違えば `failed`（`invalid_input`）で止まり、初回の経路へ移らない。record 無し以外の読取りの失敗: 登録の開始を失敗にし、葉を起こさない（既存の App を知らないまま作り直して置き換える事を避ける） | 【提案】 |
| 成功の時の置換 | `put` は `completed` の時だけ。record の全体を置き換える（一時 file と `rename`）。共通側は前の record と混ぜない。葉は `completed.credentials.registration` に `app` を必ず入れる（再認可では `existing` から受けた同じ値） | C-21。置換は【現行】、葉の義務は【提案】 |
| 取消・失敗・期限切れ | `put` を呼ばない。既存の record（token と `registration`）はそのまま残る。保存の途中の失敗でも、`rename` の前なら前の file が残る | 保存の呼出しは `completed` の適用の後だけ（C-20・10 章「経路の確認」の `store`）。【現行】を読んだ範囲。試験では確かめていない |
| 既存の App の優先 | `existing.registration.app` が正しい形で在る時、葉は必ず同じ App で再認可する。App を作り直す選択の UI は持たない。失効（App が消された・secret が無効）は `exchange_failed`、破損（形が違う）は `invalid_input` の明示の誤りで止まり、葉も共通側も自動で App を作り直さない。record は変わらない。その後の回復の入り方はこの版で固定しない | bb-busate。bb-ixidb7 の反映で書いた「App の作り直し」の選択は取り下げた |
| secret の非露出 | `registration` が在ってよい所: record の file（`0o600`）、`begin` の stdin の要求、登録の葉の process、段間の `context`。出さない所: 通常の実行の葉、argv、env、MCP の結果（本文・`structuredContent`）、`screen`・中継 page・callback page の HTML、log、stderr、`failed` の理由 | Board の条件。共通側の経路は 10 章で読んだ範囲。`screen`・`context` の保持の経路は未検証 |

旧 record との互換:

- `registration` の無い record（この変更の前に保存された物、他の provider の物）は、利用の時は現行と同じ内容で葉へ渡る（除く欄が無い）。登録の開始では `existing` が付かず、現行と同じ要求になる。移行の処理は要らない。
- 第 3 版の形（最上位の `app`）は実装されていないので、その形の record は無い。
- 最上位の `registration` は「利用の時に渡さない欄」の予約名になる。各 provider の葉は、利用の時に要る値をこの名前の下に置かない。既存の record（Gitea 等）に同じ名前の欄が無い事は、実装の初回に確かめる（未検証）。

#100 GQ-4 の訂正の文（訂正の全体の案。bb-busate により、このうち「`client_secret` を保存しない」の点だけを、同じ PR で #100 の GQ-4 の行へ反映した。slug・`client_id` の置き場の記述は #100 の本文を変えていない）:

> App の `slug`・`client_id`・`client_secret` は manifest に入れない。conversion で得た値を、共通側の credential record（接続元キーと最上位 command `github` の 1 件）の `registration` 欄にだけ保存する。通常の実行の葉へは渡さない。callback と権限構成は、葉が manifest を組む時に決める。

ADR 0001 D4（同じコマンドの再登録の扱い）は ADR では未決定のままである。ADR は本人の決定の記録なので、この反映では書き替えていない。上の「成功の時の置換」「取消・失敗・期限切れ」が、bb-ixidb7 の回答に沿った設計の側の規則である。

試験の条件（全て合成。実 App・実認可・GitHub への実際の要求は使わない。D-2）:

| 番号 | 側 | 条件 | 期待 |
|---|---|---|---|
| T-1 | 共通 | `registration` の在る record で通常の command を実行 | 葉の stdin の `credentials` に `registration` が無い。他の欄は record と同じ |
| T-2 | 共通 | `registration` の無い旧 record で通常の command を実行 | stdin は変更の前と同じ |
| T-3 | 共通 | `registration` の在る record で登録を開始 | `begin` の要求に `existing.registration` が在り、record の値と同じ。token 等の他の欄は要求に無い |
| T-4 | 共通 | record 無しで登録を開始 | 要求の欄は `op`・`input`・`context` だけ（現行と同じ） |
| T-5 | 共通 | 旧 record（`registration` 無し）で登録を開始 | `existing` が無い |
| T-6 | 共通 | `resume` | 要求に `existing` が無い |
| T-7 | 共通 | `completed` | 同じ接続元キー・同じ最上位 command 名の 1 file が全体で置き換わる。file は 1 つのまま、権限は `0o600` |
| T-8 | 共通 | `failed`・取消・期限切れ・`holds_secret`・`target` の不一致・保存の失敗 | 既存の record の bytes が変わらない |
| T-9 | 共通 | `registration` に目印の文字列を入れて登録と利用を通す | 目印が MCP の結果（本文・`structuredContent`）、`View` の JSON、中継 page・callback page の HTML、argv、env、log の出力に現れない |
| T-10 | 共通 | record の file が壊れている状態で登録を開始 | 開始が失敗し、葉は起きず、file は変わらない |
| T-11 | 葉 | `begin` に正しい `existing.registration.app` | authorize の `interaction`（`client_id` は保存済みの値）。manifest・conversion への要求が無い |
| T-12 | 葉 | (a) `existing` 無し (b) `existing` が在って形が違う (c) 再認可の code 交換が失敗（失効の合成） | (a) 初回の経路（manifest から） (b) `failed`（`invalid_input`） (c) `failed`（`exchange_failed`）。(b)(c) では manifest・conversion への要求が無い |
| T-13 | 葉 | 初回・再認可のそれぞれの `completed` | `credentials.registration.app` が在る（再認可では受けた値と同じ）。`pem`・`webhook_secret` が `context`・`credentials` に無い |
| T-14 | 葉 | 全ての段 | `clientSecret` が `screen`・`interaction.url`・`post.fields`・`failed` の理由に無い |
| T-15 | 葉（利用） | `registration` の無い `credentials` で通常の command | 動作が変更の前と同じ。`registration` を要求しない |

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
| V-13 | private な App は所有者の account にだけ install できる（「If you set your GitHub App registration to private, it can only be installed on the account that owns the app. Only members of the organization that owns it can authorize it.」）。登録できる App は 100 個まで（「A user or organization can register up to 100 GitHub Apps, but there is no limit to how many GitHub Apps can be installed on an account.」）。App 名は GitHub 全体で一意、34 文字以内 | 【公式】（Making a GitHub App public or private・Registering a GitHub App）。引用の 2 文は親が取得した写しで読んだ。App 名の一意性と 34 文字は run 16283 の報告で、親は原文を読み直していない |
| V-14 | code 交換の `client_secret` は「Required. The client secret for your GitHub App.」。refresh では「Required unless the user access token was generated using the device flow.」。user access token は 8 時間（`expires_in` は 28800）、refresh token は 6 か月。期限切れの後に既存の App の web application flow で取り直せる事、`GET /user/installations` の応答例に `account`・`app_slug` が在る事は run 16283 の報告 | 【公式】（Generating a user access token・Refreshing user access tokens）。`client_secret` と期限の文は親が写しで読んだ。残りは報告で、親は読み直していない |
| V-15 | 既存の `client_secret` を後から API で取り直す手段 | 公式記載なし（同上）。「保存しなければ再認可できない」という 6 章の前提はこれに依る |
| V-16 | 組織の宛先への Manifest の POST が通る権限の判定、組織所有の private な App の install・認可が 4 章の順で通るか、install が承認の依頼になった時の戻り | 【未実証】 |

V-3〜V-7・V-16 は実 App 作成を伴うので、本人の許可の在る実証タスクで確かめる。この文書では確かめていない。

## 8. 判断が要った事（2 点。bb-ixidb7 で回答済み）

回答（Board 指示 bb-ixidb7。2026-12-31。指示の文は「Sam 技術判断」）:

- D-1: GQ-4 を訂正する。登録専用の値は、既存の record（接続元キーと `github` の 1 件）に共通側で保管し、通常の実行の葉へは渡さない。6.3 の 2 つの規則は採用方向。規則の全体は 6.4。
- D-2: 実 App 作成・実認可は許可しない。合成の仕様（試験は合成の応答）だけで進める。V-3〜V-7・V-16 は【未実証】のまま残る。

Sam レビュー（Board 指示 bb-busate。2026-12-31。対象は `f9eb4d07` の 6.4）:

- 欄名 `registration` は、既存の opaque な record の内部の技術契約として採用する（6.3・6.4）。
- #100 GQ-4 は、旧い「`client_secret` を保存しない」の点だけを同じ PR で訂正し、この文書への参照を足す。
- App 作り直しの追加 UI は未合意・不要で、固定しない。既存の App の再認可を優先し、失効・破損は明示の誤りにする（自動で App を作り直さない。4.2・6.4）。
- 実 GitHub の V-4・V-5 と実 Host は【未実証】のまま。試験は合成（T-1〜T-15）。

以下はこれらの回答の前の記述で、経緯として残す。

第 2 版からの変更:

- 「登録ごとに App を作る」案（旧 D-1 の A）は取り下げた。8 時間ごとに App が増え、登録できる App は 100 個まで（V-13）で、運用にならない（Board bb-mrwra9）。
- 旧 D-2（所有者を個人に限るか）は決定事項から外した。所有者は順 1 で個人・組織のどちらも選べ、対象の repo の選択は残す（5.1）。
- 新しい I/F（3 章の中継 page、6.2 の `existing`、6.3 の欄の除外）の形は Sam のレビューで決める。本人の決定にしない。
- ADR 0001 D4 は「同じコマンドの再登録の扱い」を未決定としている（C-21）。4.2（再登録で record を置き換え、`app` を入れ直す）は、その未決定の点に対する提案であり、決定ではない。

### D-1. `client_secret` を credential record に保存してよいか（#100 GQ-4 の訂正）

| 案 | 内容 | 結果 |
|---|---|---|
| 可（作成者の案） | GQ-4 を「`client_secret` は manifest に入れない。共通側の credential record（接続元キーと `github` の 1 件）にだけ入れる」に訂正する。GQ-4 の前半（slug・`client_id` 等を provider 個別の設定の経路に置く）も、同じ record に置く形に替わる（C-24 との相違） | App は接続元キーと `github` の組に 1 つ。再登録は認可の画面 1 つ。project の scope では `client_secret` が `0o600` の file に残る（C-17）。利用の時の葉へ渡さないには 6.3 の追加が要る（未確定） |
| 不可 | GQ-4 のまま | 再認可が出来ない（code 交換に `client_secret` が要る。V-14。後から取り直す API は公式に無い。V-15）。残るのは、取り下げた「毎回 App を作る」か、利用者が GitHub の設定画面で secret を作り直して入力する形（手入力で、制約に反する） |

device flow は `client_secret` 無しで token を取れると独立確認（run 15454）の報告に在るが、App の設定で事前に有効にする操作が要り、manifest の欄（A の表）に無い。採らない。

### D-2. 実 App 作成・実認可を伴う実証を許可するか

V-3〜V-7・V-16 は、実際に App を作らないと確かめられない。特に V-4（LAN の `http` の callback を GitHub が受理するか）と V-5（install の後の戻りに `state` が付くか）は、通らなければ 4 章の順が成り立たない。

- 許可する時に決める事: 実証に使う account（個人 1 つ。組織の経路も確かめるなら組織 1 つ）。作った App は実証の後に消す。
- 許可しない時: V-4・V-5 が【未実証】のまま #46 の実装に入る事になる。作成者の案は、実装の前に実証する。

## 9. 範囲に入れていない事

実装、独立試験、実 App 作成、実認可、6.3 の実装、再登録の案内の文、#105（利用の時の扱い）、Gitea、callback URL の決め方（ADR 0004）、Bantou の WebView の動作。

## 10. 確認の範囲

- 読んだ物: 2 章の表の source（`git show` で該当の範囲だけ）、#100 の 5〜7 章、ADR 0004、#149 の Issue 本文、A・B の取得済みの写し（`scratch-149/verify/gh-manifest.md`・`gh-rest-apps.md`）、`9507cd55` の `no-preapp-auth.md` の見出しと 2 章の該当行。
- 独立確認の subagent（run 15454）: 公式資料（`docs.github.com` の Manifest・REST conversions・user access token・setup URL・callback URL・refresh の各ページ）の報告を受け取り、5 章・7 章（V-2・V-6・V-9〜V-12）へ統合した。親の既存の読み（V-1 の宛先・`state`・1 時間）と食い違いは無かった。現行 I/F の側は、subagent の検索が作業ディレクトリを読めず結果が無かったので、親が `git show`・`git grep` で読んだ物（2 章）だけに依る。親は subagent が引いた公式ページの原文を自分では読み直していない（A・B の写しを除く）。
- 実行していない物: build、試験、GitHub への要求。
- 第 3 版の独立確認: run 16283（公式資料。組織の経路・private の install の範囲・再認可・上限）と run 16285（現行 I/F。record の型・`completed` の検査・`begin` の要求・対象キーの時点）の報告を 2 章（C-17〜C-22）・5.1・6.2・7 章（V-13〜V-16）へ統合した。C-17〜C-22 の行番号は run 16285 の報告の値。親は `begin` の要求の行・`put`/`get` の宣言・`env_remove`・葉の `begin` の `input` の検査だけを `git show` で読み直した。run 16283 が引いた公式ページの原文は親は読み直していない。
- 第 4 版（bb-vrj7h6）: 親が F6 `6896d2ea` を `git show`・`git grep` で読み、C-16・C-17・C-19・C-20 を書き直し、C-23・C-24 を足した。公式は A・Making a GitHub App public or private・Registering a GitHub App・Refreshing user access tokens・Generating a user access token の 5 ページを取得し、V-1 の宛先と 1 時間、V-13・V-14 の引用の文を写しで読んだ。`store_project` の本体（`credential.rs:143-182`）は読んだ（C-21）。C-18 の検査の本体、C-22、`resume` の要求の組立ては、第 4 版の追加確認で親が読んだ（10 章の末尾「第 4 版の追加確認」）。HTML・model・log への非露出は grep の範囲だけを確かめた（同じ節。経路の全部は未検証）。実 App 作成・実認可・秘密の操作・push は行っていない。

### 第 4 版の追加確認（2026-12-31。親が `git show`・`git grep` と公式ページの写しで読んだ）

読み取りだけで行った。build・試験・GitHub への要求は行っていない。

| 項目 | 確かめた事 | 出典 |
|---|---|---|
| C-18 の検査の本体 | `completed` の parse は、`target` が空でない文字列である事（違えば `StepError::Shape`）と、`credentials` が空でない object である事（違えば `StepError::Credentials`）だけを見る。欄の名前・型・大きさの検査は無い。`completed` を適用する時は `holds_secret(&credentials, &rec.secrets)` が真なら保存せずに失敗にする（注釈: 「`password` 型で受けた値をそのまま `credentials` に入れた応答は登録失敗」）。それ以外は `StoreJob` を返す | F6 `6896d2ea` `packages/superbash/src/mcp/registration.rs:407-422`・`:862-885` |
| `resume` の要求 | 要求に入る欄は `op`（`resume`）・`event`・`context` と、state と callback URL が在る時の `start`（`registrationId`・`state`・`callbackUrl`）。既存の record を運ぶ欄は無い | 同 `registration.rs:526-537` |
| C-22（#46 の葉） | `begin` は `input` と `context` が object でなければ `invalid_input`、`Object.keys(input).length !== 0` でも `invalid_input`。`target` は `normalizeLogin(v.account.login)`。`normalizeLogin` は ASCII の大文字を小文字にする | `origin/feat/46-github-registration`（先頭 `ee6d8ca`） `packages/commands/src/github/lib/registration.ts:215-218`・`:377`・`:121-123` |
| UI・log（grep の範囲） | `View` の欄は `registration_id`・`status`・`code`・`step_id`・`screen`・`action_url`・`retry_after_ms` で、`to_json` が出すのもこの 7 つに対応する欄だけ。`Job` の `request` は非公開の欄で、`stdin()` で bytes にする（注釈: 「`request` は stdin へだけ渡す」）。`mcp/server.rs`・`exec.rs`・`apps.rs`・`http.rs` で `job.credentials` に一致するのは `server.rs:359`（保存の呼出しの引数）だけ。`mcp/registration.rs`・`server.rs`・`apps.rs`・`exec.rs`・`credential.rs` の最初の `#[cfg(test)]` より前に、`info!`・`warn!`・`error!`・`debug!`・`trace!`・`println!`・`eprintln!`・`dbg!` の一致は無い。`http.rs` は待受けの address を出す `println!` 2 行（`:387`・`:395`）だけ | F6 `6896d2ea` `registration.rs:553-600`、`server.rs:312`・`:359` |
| 公式: App の名前 | 「The name cannot be longer than 34 characters.」「The name must be unique across GitHub. You cannot use the same name as an existing GitHub account, unless it is your own user or organization name.」 | 【公式】Registering a GitHub App（http 200 の写し） |
| 公式: install の確認の API | REST の「GitHub App installations」のページに「List app installations accessible to the user access token」（「Lists installations of your GitHub App that the authenticated user has explicit permission (`:read`, `:write`, or `:admin`) to access.」）と「List repositories accessible to the user access token」が在る。応答例に `app_slug`・`repository_selection`・`account` が在る | 【公式】`docs.github.com/en/rest/apps/installations`（http 200 の写し） |
| 公式: manifest の `state` | 「You can also include a `state` parameter for additional security.」。組織の例は `https://github.com/organizations/ORGANIZATION/settings/apps/new?state=abc123` への form POST。「You must complete all three steps in the GitHub App Manifest flow within one hour.」 | 【公式】Registering a GitHub App from a manifest（http 200 の写し） |

この確認の限界:

- UI・log の行は、上に挙げた語の grep に一致が無い事と、型の欄を読んだ事だけである。`format!` で作る誤りの文、MCP の tool の結果の組立て、葉の stdout・stderr の扱いを経路ごとに追ってはいない。「`credentials` が HTML・model・log へ出ない」とは、この確認だけでは言えない。
- 公式の文は写しの中の語の前後を読んだだけで、ページの全文は読んでいない。実際の要求で確かめた物は無い。

### 第 4 版の経路の確認（2026-12-31。親が F6 `6896d2ea` を `git show`・`git grep` で読んだ）

読み取りだけで行った。build・試験・実行は行っていない。上の「この確認の限界」の 1 つ目のうち、次の経路は読み終えた。

| 経路 | 読んだ事 | 出典（F6 `6896d2ea` `packages/superbash/src/mcp/`） |
|---|---|---|
| 登録の 1 step の結果 | `run_step` は葉を `run_registration_bounded` で起こし、`parse_step` の結果を `registry.apply` へ渡す。返す物は `view_result(&view)` か `code_result(...)` だけ。注釈は「出力は返さない」 | `server.rs:300-330` |
| MCP の結果の中身 | `view_result` の本文は `view.status.as_str()`、`structured_content` は `view.to_json()`（`step_id` が在る時は `screen` を外して `uri` を足す）。`code_result`・`rejected` の本文は code か `code: detail`、`structured_content` は `{code}` だけ | `server.rs:574-601` |
| 保存の失敗 | `store` の誤りは `&'static str` の code（`REGISTRATION_FAILED`・`STORE_FAILED`・`e.code()`）。`credentials` を文に入れる箇所は無い。`registry.create` の誤りは `Err(_)` で捨てて `REGISTRATION_FAILED` | `server.rs:245-248`・`:333-362` |
| 葉の stderr | `BoundedOutcome` の欄は `stdout`・`stderr_bytes`（長さ）・`stdout_exceeded`・`stderr_exceeded`・`exit_code`・`timed_out`。stderr の本文は欄に無い（`err.lock().unwrap().len()` だけを入れる） | `exec.rs:48-55`、`run_registration_bounded` の末尾 |
| 葉の stdout | `parse_step` は時間切れ・上限・終了 code・1 行の JSON を検査し、誤りは `StepError` の列挙値で返す。読んだ範囲に stdout の本文を誤りの文へ入れる箇所は無い | `registration.rs:343-372` |
| 登録の葉の起動 | `command_registration` は `CREDENTIAL_ROOT_ENV` を `env_remove` し、引数は `wrapper`・`name`・`args_json`。要求は stdin の pipe へ書く。sandbox が在る時は保存の根を deny に入れる | `exec.rs:313-345`・`run_registration_bounded` の先頭 |
| 利用の時の誤り | `credential_error(e.code(), "資格情報を読めない")`。本文は固定の文と code、`structured_content` は `{code}` | `server.rs:468`・`:614-618` |

この確認から言える事と言えない事:

- 言える事: 上の経路では、`completed.credentials` と `Job` の要求（6.2 の `existing` を足した時はそれも入る）は、登録の tool の MCP の結果（本文・`structured_content`）と葉の stderr の経由では返らない。
- 6.3 の懸念はこの確認では消えない: 利用の時、共通側は record の全体を `{credentialRef, credentials}` として葉の stdin へ渡す（`server.rs:457-466`）。record に `app.client_secret` を入れると、通常の利用の葉へもそれが渡る。通常の利用の葉の stdout・stderr は `outcome_result` が本文と `structured_content` に入れて返す（`server.rs:620-636`）。葉が出さない事は葉の実装に依る。共通側で `app` を外して渡す処理は F6 に無い。
- 読んでいない物: `apps::plan_submit` が返す誤りの文の中身（`rejected(INVALID_INPUT, &message)` の `message`）、`input` の step の `screen` を HTML にする経路（`resources/read`）、`Events`・callback の route（`http.rs`）、`context` を記録に持つ箇所。`screen` は葉が作るので、葉が秘密を `screen` に入れない事は葉の実装に依る。
- 実行して確かめた物は無い。

### bb-ixidb7 の反映（2026-12-31）

- 行った事: 状態の行、1 章 4〜6、4 章の順 6、4.2 の R1・R3、6 章の表と `begin` の項、6.2、6.3 の区分、6.4 の新設、8 章の冒頭の回答。欄の名前を `credentials.registration.app`・`existing.registration` に書き替えた。
- 新しく読んだ code・公式ページは無い。6.4 の【現行】の行は、2 章と上の 2 つの確認の節で読んだ範囲に依る。
- 6.4 の規則と試験の条件は設計であり、実装・試験・build は行っていない。T-1〜T-15 は 1 つも実行していない。
- 未検証のまま残る物: V-3〜V-9・V-12・V-16（D-2 が不許可なので実証しない）、`screen` を HTML にする経路、`Events`・callback の route、`context` を記録に持つ箇所、`apps::plan_submit` の誤りの文、既存の record に最上位の `registration` が無い事、公式ページの全文。

### bb-busate の反映（2026-12-31）

Sam レビュー（対象は `f9eb4d07` の 6.4）を受けて変えた所:

- 欄名 `registration` を、既存の opaque な record の内部の技術契約として採用した（1 章・6.3・6.4）。「仮」の記述を除いた。
- App を作り直す選択の UI を取り下げた（4.2・6.4）。正しい形の `existing.registration.app` が在れば常に同じ App の再認可。失効は `exchange_failed`、破損は `invalid_input` で止まり、自動で App を作り直さない。その後の回復の入り方は固定していない。
- T-11・T-12 を上の規則に合わせた（6.4）。
- #100（`github-credential-registration.md`）は、10.1 の GQ-4 の行の「`client_secret` を資格情報に保存しない」だけを訂正し、同じ点を書いた 5.2 と 6 章の 2 行に、この文書 6.4 への参照を足した。GQ-4 の他の記述（slug・`client_id`・callback・権限構成の置き場）は変えていない。

Board が明記を求めた事の場所:

| 事 | 場所 |
|---|---|
| 合成の実装・独立試験の条件 T-1〜T-15 | 6.4 |
| 公式根拠と未実証の境界（V-1〜V-16。V-4・V-5 と実 Host は【未実証】） | 7 章 |
| POST 中継の責務（共通側が持つ事、1 回用 id、非露出） | 3.2・3.3 |

共通 I/F の差分（これだけ。全て未実装）:

| 番号 | 差分 | 場所 |
|---|---|---|
| I-1 | 葉の応答 `interaction` の任意の欄 `post: { fields }` と、共通側の中継 page `GET /credential/form/<id>` | 3.2・3.3 |
| I-2 | 登録の開始で共通側が `get(scope, top_command)` を呼び、最上位の `registration` が在れば `begin` の要求に `existing: { registration }` だけを足す | 6.2・6.4 |
| I-3 | 利用の時、共通側は `get` の結果から最上位の `registration` を除いた object を `credentials` として葉へ渡す | 6.3・6.4 |

変えない物: 保存の型、`put`/`get` の宣言、保存の軸（接続元キーと最上位 command 名）、`resume` の要求、callback の照合（state）。

この反映で行っていない事: 製品 code の変更、build、試験（T-1〜T-15 は未実行）、実 App 作成、実認可、GitHub への実際の要求。
