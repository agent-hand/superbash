# 事前 App 登録なしの認証方式（GitHub App Manifest・Gitea）詳細仕様（提案）

対象: [#149](https://github.com/agent-hand/superbash/issues/149)。第 2 版（提案）、2026-12-31。

- 第 2 版（Board `bb-4173ao`、送り主 sam-http）: Gitea に直接 PAT の候補（3.3）を足し、手作業の TA-1 より前に置いた。GitHub に必要最小の具体化（2.5）を足した。直接 PAT の前提である「Gitea は Bantou の共通の登録画面で ID・password を受け、公式 API で Token を得る（Token 手入力・事前 App 登録は不要）」への変更は、Board `bb-ggdzun`（送り主 sam-http）が本人の明示決定（11:13:40「おｋ」）として伝えた。記録は `docs/adr/0003-gitea-direct-pat-registration.md`。決定の範囲は Gitea のこの 1 点である。3.3 の手順・scope・失敗の扱い・OTP の入力と、GitHub（2 章）は技術の提案のままで、本人の合意は無い。

- 範囲: Issue #149 の 09:47・09:55 の本人方針（事前 App 登録なし、公式 WebView、Token 手入力なし、外部 CLI 禁止、個別コマンドの責務）に限り、GitHub と Gitea で公式に成り立つ手順を公開資料で照合し、確定できる点と未合意を分ける。
- この文書は仕様の提案である。製品コード・試験コード・設定は変えていない。App の作成、実際の接続、実際の認可、秘密の読取りはしていない。試験は実行していない。
- 指示: Board `bb-90aaxi`（送り主 sam-http）。
- 基点: `origin/develop` `0b8ae79`。branch `docs/149-no-preapp-auth-spec`、worktree `repo/spec-149-no-preapp`。
- 旧 PR #150（`docs/149-oauth-client-config-spec`、`oauth-client-config-supply.md`）は保全する。この文書は旧 PR の file を変えず、置き換えもしない。旧 PR の案（事前登録済みの client 設定の供給）は、09:47 の本人判断で実装の前提から外れている。
- 範囲外: callback URL の供給（#144。別担当）、接続元キー別の資格情報（ADR 0001）、登録の UI、実装。

## 0. 記述の区分

- 【本人方針】Issue #149 の 09:47・09:50 の記録に在る本人の判断。言い換えで強めない。
- 【公式】公開の公式資料で読んだ事。URL を添える。資料の取得は 2026-12-31 で、要約を介した読取りである（原文の全文を逐語で照合してはいない）。
- 【提案】この文書が足した案。未合意。
- 【未決】本人または Sam の決定が要る事。
- 【未確定】公式資料で確かめられなかった事。

## 1. 前提（本人方針）

| 番号 | 内容 | 出典 |
|---|---|---|
| H-1 | 配備者による事前の App 作成を必要としない方式を再検討する | 09:47 |
| H-2 | 公式のログインを Bantou の WebView で行う | 09:47 |
| H-3 | Token の手入力をしない | 09:47 |
| H-4 | サービス固有の権限・対象の判定は個別コマンドの側。利用者の資格情報の管理は共通の側 | 09:47 |
| H-5 | 既存の別 App の `client_id` を流用しない。password・Token を DOM やモデルへ抜き出さない | 09:47 |
| H-6 | 個別コマンドの内部処理を外部 CLI（npm、gh、tea、credential helper 等）へ委譲しない。公式 HTTP API か正式なライブラリで行う | 09:50 |
| H-7 | App を一切作らないか、その場で作るかは別の判断として区別する | 09:47 |

## 2. GitHub: App Manifest flow

### 2.1 公式資料で読んだ手順

出典 A: <https://docs.github.com/en/apps/sharing-github-apps/registering-a-github-app-from-a-manifest>
出典 B: <https://docs.github.com/en/rest/apps/apps#create-a-github-app-from-a-manifest>
出典 C: <https://docs.github.com/en/apps/using-github-apps/installing-your-own-github-app>
出典 D: <https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app>

| 段 | 内容 | 出典 |
|---|---|---|
| G-1 登録の開始 | manifest を JSON の文字列にして、parameter `manifest` で `POST` する。宛先は個人が `https://github.com/settings/apps/new`、組織が `https://github.com/organizations/ORGANIZATION/settings/apps/new`。`state`（推測できない乱数。CSRF 対策）を付けられる | 【公式】A |
| G-2 manifest の欄 | `name`、`url`（必須。App の homepage）、`hook_attributes`（中の `url` は必須と書かれている）、`redirect_url`、`callback_urls`（10 個まで）、`setup_url`、`description`、`public`、`default_events`、`default_permissions`、`request_oauth_on_install`、`setup_on_update` | 【公式】A |
| G-3 戻り | 利用者が Create GitHub App を押すと、GitHub は `redirect_url` へ一時的な `code`（と `state`）を付けて戻す | 【公式】A |
| G-4 conversion | `POST /app-manifests/{code}/conversions`。3 段を 1 時間以内に終える。応答は 201（他に 404、422）。応答の例に `id`・`slug`・`owner`・`permissions`・`events`・`html_url`・`client_id`・`client_secret`・`webhook_secret`・`pem` が在る | 【公式】A・B |
| G-5 所有 | 登録した人が App の登録を所有し、設定の編集・削除・移譲ができ、自分の account へ install できる | 【公式】A |
| G-6 install と対象の選択 | 設定画面の Install App から、install 先の account を選ぶ。App が repository の権限を要る時は All repositories か Only select repositories を選び、後者では対象の repository を選ぶ。可視性が「Only on this account」の App は作成した account にだけ install できる | 【公式】C |
| G-7 権限 | App が要る権限は manifest の `default_permissions` で宣言する。利用者の token は、利用者と App の両方が持つ権限・両方が届く resource に限られる | 【公式】A・D |
| G-8 利用者の token（web flow） | `https://github.com/login/oauth/authorize`（`client_id` 必須、`redirect_uri`・`state`・`code_challenge`・`code_challenge_method`=`S256` は強く推奨）→ callback に `code` → `POST https://github.com/login/oauth/access_token`（`client_id`・`client_secret`・`code` が必須、`code_verifier` は強く推奨） | 【公式】D |
| G-9 token の期限 | 期限付きの token の応答では、`expires_in` は常に `28800`（8 時間）、`refresh_token_expires_in` は常に `15897600`（6 か月）と書かれている。期限付きが既定かどうかは、今回の読取りでは確かめていない | 【公式】D |
| G-10 device flow | 使う前に App の設定で device flow を有効にする必要が在る。token の要求の欄として挙がっているのは `client_id`・`device_code`・`grant_type` である。`client_secret` を使わないと明記した文は読めていない | 【公式】D |

### 2.2 本人方針との照合

| 方針 | 判定 | 根拠・残る事 |
|---|---|---|
| H-1 事前登録なし | 満たす見込み | G-1〜G-4。利用者の操作の中で App が作られる |
| H-2 公式 WebView | 条件付き | G-1 の最初の要求は `POST` で、manifest を載せた form を送る元の page が要る。その page は GitHub の物では無い。ログイン・作成の承認・install・認可の画面は GitHub の公式の画面である |
| H-3 Token 手入力なし | 満たす見込み | `code` は redirect で届き（G-3、G-8）、秘密は API の応答で届く（G-4） |
| H-5 流用・抜出なし | 満たす見込み | App は利用者ごとに新しく作られる。cookie・DOM を読まない |
| H-6 外部 CLI なし | 満たす見込み | G-4・G-8 は HTTP の要求である |

### 2.3 【提案】確定できる点

- GM-1: GitHub の登録は「App をその場で作る」方式（H-7 の後者）を候補とする。個別コマンド（GitHub の登録の葉）が manifest の組立て、G-4 の conversion、G-8 の code の交換を HTTP で行う。本体は GitHub と通信しない（#88 P-HK-13 の分担のまま）。
- GM-2: `default_permissions`・`public`・install の対象の案内は個別コマンドの事である（H-4）。
- GM-3: G-4 の応答の `client_secret`・`pem`・`webhook_secret` は秘密である。manifest（toolset の宣言）・log・道具の結果・モデルへ出さない。
- GM-4: `state` を必ず付け、戻りで照合する。G-8 では PKCE（`S256`）を使う。
- GM-5: G-3 の `redirect_url` と G-8 の `callback_urls` に入れる値は #144 が供給する値を使う。この文書はその値の決め方を決めない。

### 2.4 【未決】【未確定】

| 番号 | 内容 | 区分 |
|---|---|---|
| GU-1 | G-4 の応答の `client_id`・`client_secret`・`pem` を、誰がどこに持つか。H-4 は利用者の資格情報を共通の側とするが、利用者ごとの App の設定がそれに当たるかは決まっていない | 【未決】 |
| GU-2 | G-1 の `POST` を出す page を誰が出すか（本体の HTTP、WebView の側）と、それを H-2 の範囲とするか | 【未決】 |
| GU-3 | App の所有者を個人にするか組織にするか、App の名前の付け方（名前の重複の扱い） | 【未決】 |
| GU-4 | 利用者の token だけを使うか、installation の token（`pem` が要る）も使うか | 【未決】 |
| GU-5 | G-4 の認証の要否。B の全文を取得し直して読んだ。この endpoint の節が挙げる header は `accept` だけで、要求の例は `curl -L -X POST https://api.github.com/app-manifests/CODE/conversions` で、`Authorization` の header が無い（Issue #149 09:55 の記録と一致）。「認証は不要」と明記した文は、読んだ節に無い。実際の要求で確かめてはいない | 【未確定】（例に認証 header が無い事は【公式】） |
| GU-6 | `hook_attributes` を省けるか。A は中の `url` を必須と書くが、`hook_attributes` 自体は必須と書いていない | 【未確定】 |
| GU-7 | `redirect_url`・`callback_urls` の scheme・host の制約（http、LAN 内の host）。A に制約の記述は見つからなかった | 【未確定】 |
| GU-8 | install の画面へ直接進む URL。C は設定画面からの手順（Developer settings → GitHub Apps → Edit → Install App）だけを書く。WebView でこの手順を利用者に辿らせるか、manifest の `request_oauth_on_install`・`setup_url` で繋ぐかは決まっていない | 【未確定】 |
| GU-9 | device flow を manifest で有効にできるか。A の欄の一覧に該当の欄は無い | 【未確定】 |
| GU-10 | 作成の途中で止めた時、token の失効、App の削除の時の扱い | 【未決】 |

### 2.5 【提案】必要最小の具体化（第 2 版。未合意）

GM-1 を採る場合に限る案である。callback・redirect の URI の値は #144 の範囲で、ここでは決めない。

| 番号 | 事 | 案 | 残る事 |
|---|---|---|---|
| GM-6 | conversion の応答の秘密の管理 | 葉が G-4 の応答を受け、既存の登録の専用メソッドを通して共通の側の資格情報の管理へ渡す。葉は file・env・stdout・log へ書かない。持つ値は `client_id`・`client_secret`（G-8 の code の交換に必須）と利用者の token。`pem` は GU-4 で installation の token を使うと決めた時だけ持ち、使わないなら保存しない。`webhook_secret` は webhook を使わないなら保存しない | 持ち主は【未決】（GU-1、N-3）。共通の側の保存の形は ADR 0001 の範囲で、この文書は決めない |
| GM-7 | 公式の `POST` の form | A の例と同じ形の form（`action` は `https://github.com/settings/apps/new?state=<乱数>`、`method` は `post`、欄は `manifest` の 1 つ）だけを持つ page を出す。page に秘密は無い。A は「click する link を提供する」と書くので、送信は利用者の操作で行う。その先の画面は GitHub の物である | page を出す主体は【未決】（GU-2） |
| GM-8 | 所有者 | 既定は利用者の個人の account（`/settings/apps/new`）。組織の所有は、組織名を入れた URL（G-1）を使う別の選択とする。`public` は `false` にする | 個人か組織かは【未決】（GU-3）。`public: false` が C の「Only on this account」に当たる事は確かめていない |
| GM-9 | install と必要な権限 | `default_permissions` は個別コマンドが要る最小の組を宣言する（H-4）。利用者の token は利用者と App の両方が届く resource に限られる（G-7）ので、対象の repository を持つ account への install を手順に入れる。`request_oauth_on_install` を `true` にし、install の後に認可へ進める（A の欄の説明）。対象は利用者が GitHub の画面で選ぶ（G-6） | 組織への install に組織の側の承認が要るかは、今回の資料で読んでいない。install の画面へ進む経路は GU-8 |

## 3. Gitea

### 3.1 公開 source・docs で読んだ事

照合は独立の subagent（Sub-01、読取りだけ）が行った。参照は `go-gitea/gitea` の tag `v29.0.0`（subagent の申告）と、docs.gitea.com の `/next/`（開発版の page。v29.0.0 に固定した docs の URL は 404 だった）。作成者は、その後 tag `v29.0.0`（`git ls-remote` で commit `e6ebf1e`）の raw の file を取得し、T-1・T-2・T-4・T-5・T-6・T-8・T-10 の関数と行を `grep`・`awk` で読み直した（6 章）。T-6 の `rejectPublicOnly()` が applications の group に付く事（1211〜1219 行）も読んだ。T-3 の `tokenRequiresScopes` の中身（`routers/api/v1/api.go` 283〜314 行）は作成者が読んだ: token の scope が無い認証（`GetDoerTokenScope` が無しを返す時）は検査せずに通す。要求の method が POST・PUT・PATCH・DELETE なら write、他は read を要る水準とする。scope が足りなければ 403 を返す。`restrictNewAccessToken` は、取得した file の中に見つからず、subagent の報告のままである。`SkipTwoFactorForPasswordSignIn` は呼出し（`services/auth/basic.go` 146 行）だけを読み、定義は取得した file に無く、読んでいない。

出典 E: <https://docs.gitea.com/next/development/api-usage/>
出典 F: <https://docs.gitea.com/next/development/oauth2-provider/>

| 番号 | 内容 | 出典 |
|---|---|---|
| T-1 PAT の発行 | `POST /api/v1/users/{username}/tokens` は `reqSelfOrAdmin()`・`reqBasicOrRevProxyAuth()`・`reqToken()` を通る。`reqBasicOrRevProxyAuth` は、Basic で署名済みか、API 用の reverse proxy 認証が有効でその方式で署名済みの時だけ通し、他は 401 `auth required` | `routers/api/v1/api.go` 1111〜1119 行、358〜367 行 |
| T-2 Basic の中身 | Basic は、password の欄（または username）を token として先に検証し、token で無ければ `ENABLE_BASIC_AUTHENTICATION` が有効な時だけ username と password でログインする。Bearer の OAuth2 token だけではこの endpoint は通らない | `services/auth/basic.go`（`parseAuthBasic`、`Basic.Verify`）、E |
| T-3 scope | `POST` は `write:user` が要る。発行する token の scope は必須（空は 400）。token で認証した時、新しい token の scope と期限は認証に使った token を超えられない | `api.go` 283〜312 行、`routers/api/v1/user/app.go` 99〜106 行、`services/auth/access_token.go`（`restrictNewAccessToken`） |
| T-4 2FA | TOTP は header `X-Gitea-OTP`。WebAuthn を登録済みの利用者は、Basic の password 認証が拒否される | `basic.go` 146〜158 行、E |
| T-5 API と session | API の認証の group は OAuth2・HTTP 署名・Basic（任意で reverse proxy）で、session は入っていない | `api.go` の `buildAuthGroup` 882〜892 行 |
| T-6 OAuth2 application の作成 | `POST /api/v1/user/applications/oauth2` は `reqToken()` と `tokenRequiresScopes(User)`、`rejectPublicOnly()` を通る。署名が無ければ 401 `token is required`。`ConfidentialClient`・`RedirectURIs`・`EnableDeviceFlow` を受け、client secret を生成して返す | `api.go` 1210〜1219 行、1280 行、317〜324 行、`user/app.go` 191〜235 行 |
| T-7 public client | public client の authorization code は PKCE が必須。device flow は confidential で無い時だけ有効にできる | F、`models/auth/oauth2.go` 316 行付近 |
| T-8 redirect URI | 登録の時に通るのは、`IsValidURL` を通る URL か、`[oauth2] CUSTOM_SCHEMES` に挙げた scheme だけ（例の設定の初期値は空）。照合の時、confidential で無く、`http` で loopback の IP で port 付きなら、port を外した URI も登録の URI と照合する。docs は loopback に `http://127.0.0.1/` を使い `localhost` を避けるよう書く | `services/forms/user_form.go` 264〜272 行、`oauth2.go` 207〜216 行、F |
| T-9 Manifest 相当 | 無い。`v29.0.0` の file 名に該当は無く、F にも記述が無い | subagent の走査 |
| T-10 組み込みの application | `BuiltinApplications` に git-credential-oauth・Git Credential Manager・gitea-cli・Gitea App・gitea-vscode の client ID が定義され、既定（`DEFAULT_APPLICATIONS`）で登録される。編集・削除はできない | `oauth2.go` 71〜106 行、F |

### 3.2 本人方針との照合

| 経路 | 判定 | 具体的な制約 |
|---|---|---|
| WebView でログイン → PAT の発行 API | 成り立たない | T-1・T-5。WebView のログインが作るのは session で、API は session を認証に使わない。session cookie の抜出しは H-5 で禁止 |
| ID・password を Bantou が受け取り、Basic で PAT の発行 API へ渡す | H-2・H-5 と整合しない | T-1・T-2。password を受け取るのは Bantou の入力欄で、公式のログイン画面では無い。WebView のログインの結果から password は得られない（DOM から読むのは H-5 で禁止）。加えて T-4（WebAuthn の利用者は拒否、TOTP は別の入力が要る）、`ENABLE_BASIC_AUTHENTICATION` が無効の instance では通らない |
| その場で OAuth2 application を API で作る | 成り立たない | T-6。作成の API が token を要る。最初の token を得る手段が上の 2 行しか無い |
| Manifest 相当 | 無い | T-9 |
| 組み込みの application の client ID を使う | 採らない | T-10 は事実として在るが、H-5（別 App の `client_id` の流用の禁止）に当たる |

【提案】結論: Gitea では、H-1（事前登録なし）・H-2（公式 WebView）・H-3（Token 手入力なし）・H-5 を全て満たし、利用者の操作無しに自動で繋がる公式の方式は、読んだ範囲に無い。Issue #149 09:55 の記録と同じ結論で、今回は source の行で裏付けた。

### 3.3 直接 PAT（第 2 版。方式は本人決定、手順は【提案】）

- 本人決定（Board `bb-ggdzun` の伝達。ADR 0003）: Gitea は、WebView の方式を「Bantou の共通の登録画面で ID・password を受け、公式 API で Token を得る」方式へ置き換える。Token の手入力と事前の App 登録は要らない。これは Gitea に限る H-2 の変更である。3.2 の表の 2 行目（H-2 と整合しない）は、変更の前の方針に対する判定として残す。
- 下の P は資料で読んだ事、DP と失敗の表は【提案】で、本人の合意は無い。

出典 G: <https://docs.gitea.com/api/operations/user-create-token/>
出典 H: <https://docs.gitea.com/1.26/development/api-usage/>（page は 1.26.4 の文書と表示する）

G・H は作成者が 2026-12-31 に取得し、HTML から文字を抜いて読んだ。source は tag `v29.0.0` である。docs の 1.26 と source の `v29.0.0` の版の関係は確かめていない。

| 番号 | 内容 | 出典 |
|---|---|---|
| P-1 | `POST /users/{username}/tokens`。要求の例は header `Authorization: Basic <credentials>`、body は `name`・`scopes`・`expires_at`。応答は 201 と default（error）。応答の欄は `id`・`name`・`scopes`・`sha1`・`token_last_eight`・`created_at`・`expires_at`・`last_used_at` | 【公式】G |
| P-2 | この endpoint は「special endpoint で、BasicAuth と password で認証する必要が在る」。例は `curl -u 'username:password'` と `{"name":...,"scopes":[...]}` | 【公式】H |
| P-3 | 応答の `sha1` が token で、返るのは 1 回だけ。平文では保存されず、一覧の `GET` では出ない | 【公式】H |
| P-4 | 2FA が有効の時に Basic で API を使うには、header `X-Gitea-OTP`（one time password）を足す | 【公式】H |
| P-5 | 既定では権限のごく限られた token ができる。権限は `scopes` で与える。画面に出る分類は activitypub・admin・issue・misc・notification・organization・package・repository・user で、それぞれ read か write。`all` は全てを read と write にする | 【公式】H |
| P-6 | scope の名前は `read:`・`write:` に activitypub・admin・misc・notification・organization・package・issue・repository・user・commitstatus を付けた物と、`all`、`public-only`（注釈は「limited to public orgs/repos」） | `models/auth/access_token_scope.go` 58〜90 行 |
| P-7 | scope が不正なら 400、空なら 400（`access token must have a scope`）、作成が `ErrAlreadyExist` を返せば 400、成功は 201 | `routers/api/v1/user/app.go` 99〜123 行 |
| P-8 | Basic の password の経路: `EnableBasicAuth` が無効なら Basic は適用されない。ログインの後、WebAuthn の登録が在れば `basic authorization is not allowed while WebAuthn enrolled` の error、無ければ TOTP を検査する（2FA を飛ばす条件 `SkipTwoFactorForPasswordSignIn` の中身は読んでいない） | `services/auth/basic.go` 122〜166 行 |

【提案】手順（DP）:

- DP-1: Bantou の共通の登録画面が、instance の URL・ID・password・scope の選択を受ける。値は既存の登録の経路だけを通り、モデル・履歴・log・道具の結果へ出さない。
- DP-2: 個別コマンド（Gitea の登録の葉）が、P-1 の `POST` を HTTP で 1 回送る（Basic、`name`・`scopes`）。外部 CLI を使わない（H-6）。
- DP-3: 応答の `sha1`（token）だけを、登録の専用メソッドを通して共通の側へ保存する。password は保存せず、要求の後に捨てる。葉は password と token を秘密の伏せの対象へ登録する。
- DP-4: scope は、個別コマンドが要る最小の組を示す（H-4）。`all` を既定にしない。
- DP-5: 失敗は失敗として返し、別の経路へ自動で切り替えない。回避の手段（session cookie、DOM、組み込みの application の ID）を使わない。

| 場合 | 扱い（案） | 根拠 |
|---|---|---|
| ID・password が違う | 失敗。再入力は利用者の操作 | P-8。HTTP の status は確かめていない |
| 2FA（TOTP）の利用者 | 回避しない。one time password の欄を足して `X-Gitea-OTP` を送るか、未対応として失敗にするかは【未決】。本人の合意は無い | P-4、P-8 |
| WebAuthn を登録済み | 失敗。この方式では未対応と示す。回避しない | P-8 |
| instance が Basic の password 認証を無効にしている | 失敗。この方式では未対応と示す。回避しない | P-8。401 `auth required` になると読める（T-1）が、実際の応答は確かめていない |
| scope が不正・空、作成が既存と衝突 | 失敗（400） | P-7 |
| 発行の後の検証の失敗 | 既存の登録の検証の規則に従う。発行済みの token の削除をするかは【未決】 | — |

本人方針との照合:

| 方針 | 判定 |
|---|---|
| H-1 事前登録なし | 満たす。App を作らない（H-7 の前者） |
| H-2 公式 WebView | Gitea に限り、本人決定で置き換えた（ADR 0003）。password を受けるのは Bantou の共通の登録画面である |
| H-3 Token 手入力なし | 満たす。token は API の応答で届く |
| H-5 | password は利用者が自分で入れる（DOM から抜かない）。別 App の ID を使わない。モデルへ出さない事は DP-1 の条件 |
| H-6 外部 CLI なし | 満たす |

scope と対象の制約の違い（GitHub との比較）:

- Gitea の PAT: 読んだ範囲の制約は scope の分類（P-6）と `public-only` である。G の要求の例の body は `name`・`scopes`・`expires_at` の 3 つで、特定の organization・repository に限る欄は読んだ範囲に無い。選んだ scope の範囲で、その利用者が届く organization・repository に効くと読めるが、実際の動作は確かめていない。
- GitHub の App: 権限は `default_permissions`、対象は install の時に account と repository で選ぶ（G-6、G-7）。
- この差は個別コマンドの側の事（H-4）で、共通の側は token を中身を見ずに持つ。組織の制限を足すかどうかは決まっておらず、本人の合意は無い。

【未決】必要な scope の組、2FA の利用者の扱い、token の `name` の付け方、`expires_at` を付けるか、`http` の instance を拒むか、発行の後の検証の内容、既存の仕様（#99）への接合（ADR 0003 の提案の節）。

【未確定】対象の実環境の Gitea の版と設定（Basic の有効・無効）。G・H の版と source の版の差。reverse proxy 認証の instance での扱い（T-1）。

### 3.4 【提案】手作業の代替案 TA-1（直接 PAT の決定の後は優先しない。未合意。記録として残す）

- TA-1: 利用者が、WebView の中の Gitea の公式の設定画面で、自分の OAuth2 application（public client）を自分で作り、表示された `client_id`（秘密では無い）だけを Bantou へ渡す。その後は公式の authorization code + PKCE（T-7）を WebView で行い、個別コマンドが code を HTTP で交換する。
- 満たす事: 配備者の事前登録は無い（H-1。App は利用者が自分で、その場で作る。H-7 の後者）。ログインと認可は公式の画面（H-2）。Token・password・client secret を入力しない（H-3。public client は secret を使わない）。別 App の ID を使わない（H-5）。外部 CLI を使わない（H-6）。
- 満たさない事: 利用者の手作業（application の作成と、`client_id` 1 つの受渡し）が残る。GitHub の Manifest のような自動の作成では無い。
- 【未確定】公式の設定画面で一般の利用者が public client を作れる事と、その画面の path は、今回の照合の対象に入れておらず、確かめていない。redirect URI に入れる値は #144 の範囲で、この文書は決めない（T-8 は制約の事実だけ）。
- 【未決】`client_id` の受渡しを「手入力」として H-3 の趣旨に反すると見るか。反すると見る場合、Gitea は今回の方式の対象外になる。

## 4. 確定できる点と未合意の分離

### 4.1 既存の仕様のまま言える事（新しい決定では無い）

| 番号 | 内容 | 根拠 |
|---|---|---|
| K-1 | provider への HTTP、認可の URL の組立て、PKCE、code の交換は個別コマンドの側。本体は認可先と通信しない | #88 P-HK-13（旧 PR #150 の 2.1 に引用） |
| K-2 | 個別コマンドの内部で外部 CLI を起こさない | H-6 |
| K-3 | 秘密（GitHub の `client_secret`・`pem`・`webhook_secret`、token）を manifest・log・道具の結果・モデルへ出さない | #100 GQ-4、H-5、GM-3 |
| K-4 | 既存の別 App の `client_id` を使わない。session cookie・DOM から値を取らない | H-5 |
| K-5 | callback の値は #144 の供給に従う | #144（未合意。別担当） |

### 4.2 【提案】この文書が足す事（未合意）

- GitHub: GM-1〜GM-5（2.3）と GM-6〜GM-9（2.5）。App Manifest flow を独立の候補とする。本人の合意は無い。
- Gitea: 方式（直接 PAT）は本人決定（ADR 0003）。その手順 DP-1〜DP-5 と失敗の扱い（3.3）は提案である。TA-1（3.4）は手作業が残るので優先しない。

### 4.3 【未決】本人の決定が要る事

| 番号 | 内容 |
|---|---|
| N-1 | GitHub を App Manifest flow で進めるか（GU-1〜GU-4、GU-10 の決定を含む） |
| N-2 | Gitea: 方式は直接 PAT に決まった（本人決定、ADR 0003）。残るのは 3.3 の【未決】（必要な scope、2FA の利用者の扱い、`name`・`expires_at`、検証、#99 への接合）で、どれも本人の合意は無い |
| N-3 | その場で作った App の設定（GitHub は秘密を含む）の持ち主。旧 PR #150 の B 案（本体が保護して持ち、登録の葉だけへ渡す）を、利用者ごとの App にも当てるか。B 案は未承認である |

### 4.4 【未確定】

GU-5〜GU-9（2.4）、2.5 の「残る事」、3.3・3.4 の未確定、T-8 の `IsValidURL` が呼ぶ `validPort` の本体（`IsValidURL` 自体は作成者が読んだ。scheme が `http` か `https` で、port が `validPort` を通る事を見る）、各 instance が `DEFAULT_APPLICATIONS`・`ENABLE_BASIC_AUTHENTICATION` を変えているか、対象の実環境の Gitea の版。

## 5. 範囲に入れていない事

- #144（callback URL の供給）。GM-5・TA-1 は値を使う側としてだけ触れる。
- 旧 PR #150 の file。変えていない。この branch に `oauth-client-config-supply.md` は無い。
- 実装、試験、実際の App の作成・接続・認可、秘密の読取り、設定、Actions。

## 6. 確認の範囲

- GitHub: 出典 A〜D を 2026-12-31 に取得して読んだ。A と B は、その後 `docs.github.com/api/article/body` から本文の全体を取得し直した（A は 17765 byte、B は 69707 byte）。B は conversion の節を読み、A は欄の表と手順を `grep` で読んだ。
- Gitea: subagent の報告（3.1）に加え、作成者が tag `v29.0.0` の 6 file（`routers/api/v1/api.go`、`routers/api/v1/user/app.go`、`services/auth/basic.go`、`models/auth/oauth2.go`、`services/forms/user_form.go`、`modules/validation/helpers.go`）を取得して、次を読み直した。`reqBasicOrRevProxyAuth`（358〜368 行）と `buildAuthGroup`（882〜893 行）は関数の全体。`/tokens` の group（1111〜1115 行）、`reqToken`（317〜323 行）、`CreateAccessToken` の scope の 400（105 行）、`CreateOauth2Application`（191〜220 行）、`basic.go` の `x-oauth-basic`（55 行）・`EnableBasicAuth`（133 行）・WebAuthn の拒否（147〜153 行）・`X-Gitea-OTP`（177 行）、`BuiltinApplications`（71〜96 行）、`normalizePublicClientRedirectURI`（207〜212 行）、device flow の条件（316 行）、`DetectInvalidOAuth2ApplicationRedirectURI`（264〜273 行）は該当の行。subagent の報告と食い違う所は無かった。
- 既存の仕様（#88・#99・#100）は、旧 PR #150 の 2.1 の引用を通して参照し、全文は読み直していない。
