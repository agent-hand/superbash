# GitHub App 個別登録 詳細仕様書

> **優先（2026-12-31、#145）**: 資格情報の管理キーは、[ADR 0001](../adr/0001-credential-connection-source-key.md) と [credential-key.md](./credential-key.md) を優先する。この文書に次の記述が在る場合、それは決定の前の履歴であり、現行の契約ではない。(1) 保存キーに対象の軸を足す記述（`targetKey`、`targetBinding` の `targetArg` による保存先の選択、`(scopeId, credentialRef, targetKey)` の 3 軸）。(2) header が無い時に MCP セッション単位の scope（`session:<MCP セッション ID>`）へ fallback する記述。該当する行は credential-key.md の 4.1 節の一覧に在る。この注記の他に、この文書の本文は変えていない。

- 状態: 第 2 版。Sam が `ac4ad56` の本文をレビューし、登録の step の列（5.3）と credential の型（6 章）を先行して承認した（Board の指示 `bb-4zosue`、from `sam-http`、2026-12-30T16:12:47Z）。GQ-1〜GQ-19 の決定は 10.1 に書いた。決定と未実証は 10.1 で分けてあり、未実証の点は実証されていない。
- `develop` は `585d29a` で #88・#89 を統合済みである（`bb-4zosue` による。`585d29a` が `origin/develop` の先頭である事は 2026-12-30 に確かめた）。この branch は `585d29a` を取り込んでいない。
- Issue: [#100](https://github.com/agent-hand/superbash/issues/100)（一覧 #80 の項目 7）
- 基点: `develop` の `fcd3e4b`（この文書の「現行」は、branch `docs/100-github-credential-spec` の worktree でこの commit のコードを読んだ結果）
- 基準図: [credential-sequence.md](https://github.com/agent-hand/superbash/blob/b4774e9dd9570b8abba5487bb8fb1e037231706b/docs/specs/credential-sequence.md)（commit `b4774e9`）。この文書は図を変更しない。
- 共通 I/F: #89 の `credential-interface.md` の v12（commit `41a857d8b74583b1d1c8021ad7c963fcd636695f`）。この commit の `credential-sequence.md` は `b4774e9` の物と同じ内容である（blob `d4680ec` が一致）。
- 範囲: 登録の流れ、credential の型と対象キー、期限・refresh、登録時に必要な権限まで（Board の指示 `bb-hk65ps`）。登録済み credential を通常コマンドが使う側の詳細仕様は #105 で、この文書は 9 章で根拠を引き継ぐ。
- この文書は仕様書だけで、コード・テスト・配備の変更を含まない。
- 作成にあたり、実秘密の読み出し、実際の認可・インストール、GitHub への書き込みは行っていない。公式資料は公開ページの閲覧だけで確かめた。GitHub の実際の挙動は 1 件も実証していない。

## 0. 記述の区分

各項目に次のどれかを付ける。区分の無い文は説明で、要件では無い。

| 区分 | 意味 | 実装・テストの条件にできるか |
|---|---|---|
| 【図】 | 基準図（`b4774e9`）に書かれている内容。 | できる |
| 【#89】 | 共通 I/F 仕様（#89 の `credential-interface.md`）に書かれている内容。 | #89 の文書の状態に従う |
| 【公式】 | GitHub の公式資料（docs.github.com）に書かれている内容。取得日時と URL は 2 章。実際の挙動の実証では無い。 | 実証の後だけ |
| 【現行】 | 基点のコードがそうなっている、という事実。確定を意味しない。 | できない |
| 【提案】 | この文書の作成者の案。Sam の承認の前は確定では無い。 | Sam の承認の後だけ |
| 【決定】 | Sam の決定（`bb-4zosue`）。10.1 に書く。 | できる。ただし 10.1 で「未実証」とした点は、合成の実装を先行でき、実証による受入れが要る |
| 【未確定】 | 根拠が無く、この文書では決めない事。何が決まれば定まるかを併記する。 | できない |

5〜9 章の【提案】・【未確定】は、第 1 版（`ac4ad56`）の記述を残している。10.1 に【決定】がある項目は、10.1 が優先する。

## 1. 対象範囲

### 1.1 対象

- 現行の `github repo create`・`github release create` と、GitHub App の API・権限・token 種別の照合（3・4 章。Issue の T1／E1）
- GitHub App の公式インストール画面、setup URL、ユーザー認可（OAuth web application flow）、対象検証の流れ（Issue の T2／E2）
- credential の型、対象キー、期限・refresh、登録の否定試験条件（Issue の T3／E3）。credential の型と対象キーは、登録と利用の接点として定める。

### 1.2 対象外

- 共通側（Server・CredentialManager・共通 App・Host の WebView）の I/F の決定。#89・#88 と基準図に従う。
- 実装（個別登録コマンド、API 実行への移行）と独立テスト。この文書を Sam が承認した後、別の Issue で行う。
- GitHub Enterprise Server、GitHub Marketplace、webhook の利用。
- `macbuild` の GitHub 利用の変更。
- 登録済み credential を `github repo create`・`github release create` が使う側の詳細仕様（stdin の受渡し、API 実行への置換、実行時の失敗・期限・権限の試験条件）。#105 の対象である。3・4 章の照合結果は #105 がそのまま使えるよう残す（9 章）。

## 2. 公式資料の一覧（取得日時つき）

すべて docs.github.com の公開ページ。`https://docs.github.com/api/article?pathname=<path>` から本文を取得した。時刻は UTC。

| 記号 | ページ（path） | 取得日時 |
|---|---|---|
| G-1 | `/en/rest/authentication/permissions-required-for-github-apps` | 2026-12-30T15:58:59Z |
| G-2 | `/en/rest/authentication/endpoints-available-for-github-app-user-access-tokens` | 2026-12-30T15:58:59Z |
| G-3 | `/en/apps/creating-github-apps/registering-a-github-app/about-the-setup-url` | 2026-12-30T15:48:16Z |
| G-4 | `/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app` | 2026-12-30T15:48:16Z、15:59:23Z |
| G-5 | `/en/apps/creating-github-apps/authenticating-with-a-github-app/refreshing-user-access-tokens` | 2026-12-30T15:59:23Z |
| G-6 | `/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-an-installation-access-token-for-a-github-app` | 2026-12-30T15:59:23Z |
| G-7 | `/en/rest/about-the-rest-api/api-versions` | 2026-12-30T15:59:23Z |
| G-8 | `/en/apps/using-github-apps/installing-your-own-github-app` | 2026-12-30T15:59:23Z |
| G-9 | `/en/apps/maintaining-github-apps/modifying-a-github-app-registration` | 2026-12-30T15:59:23Z |
| G-10 | `/en/apps/sharing-github-apps/sharing-your-github-app` | 2026-12-30T15:59:23Z |
| G-11 | `/en/rest/releases/assets` | 2026-12-30T15:59:23Z、16:03:38Z |
| G-12 | `/en/apps/creating-github-apps/registering-a-github-app/registering-a-github-app` | 2026-12-30T16:03:37Z |
| G-13 | `/en/apps/creating-github-apps/registering-a-github-app/about-the-user-authorization-callback-url` | 2026-12-30T16:03:37Z |
| G-14 | `/en/rest/apps/installations` | 2026-12-30T16:03:38Z |

G-1 と G-3 は 2026-12-30T16:03:37Z にも、G-4・G-5・G-10・G-14 は 2026-12-30T16:05:51Z〜16:05:52Z にも取得し直した。

## 3. 現行の GitHub コマンド（【現行】）

対象 file は `packages/commands/src/github/` と `packages/commands/.manifest/toolconfig.json`。行番号は基点 `fcd3e4b` の値。

### 3.1 公開されている論理コマンド

| コマンド | 引数 | 根拠 |
|---|---|---|
| `github repo create <owner/name>` | `--visibility`（public・private・internal。説明文では省略時 private）、`--description` | `command/repo/create.ts:6-10` |
| `github release create <owner/name> <tag>` | `--title`（省略時は tag）、`--notesFile`、`--target`、`--draft`、`--prerelease`、`--assets`（`,` 区切りの path） | `command/release/create.ts:6-15`、`lib/github.ts:55` |

### 3.2 起動する gh の引数

- `repo create`: `['repo', 'create', <owner/name>, '--<visibility>']`、説明があれば `--description=<値>` を足す（`lib/github.ts:37-38`）。
- `release create`: `['release', 'create', <tag>, ...<assets>, '--repo=<owner/name>', '--title=<題>']`、本文の file があれば `--notes-file=<絶対 path>`、無ければ `--notes=`、指定に応じて `--target=<値>`・`--draft`・`--prerelease` を足す（`lib/github.ts:56-60`）。
- `gh` は `which('gh', ctx.env)` で PATH から探し、無ければ `EnvError('gh が PATH に無い')`（`lib/github.ts:15-16`）。引数は配列で `run` へ渡す（`lib/github.ts:17`）。

### 3.3 認証の出所

- file の先頭の comment は「認証は host の gh の認証をそのまま使う（token は読まない・渡さない）」と書く（`lib/github.ts:2`）。
- gh へ渡す環境は、受け取った `env` に `GH_PROMPT_DISABLED`・`NO_COLOR`・`GH_NO_UPDATE_NOTIFIER` を足した物（`lib/github.ts:10-12`）。この file は token の環境変数を設定も削除もしない。
- manifest の `github` の定義に `register` は無い（key は `name`・`description`・`category`・`tool`・`version`・`subcommands`）。`gitea` には `register` があり、`submit.command` は `gitea credential register`、画面は URL と `password` 型の token の 2 欄である。

### 3.4 対象の決め方と検査

- owner・repo は位置引数 `owner/name` から決まり、`common.parseRepo` が形だけを検査する（`lib/github.ts:34,50`、`lib/common.ts:8` の `REPO_RE`）。tag・target も形の検査だけ（`lib/common.ts:9-10`）。
- 実行できる owner・repo を制限する処理は、この file に無い。host の gh の認証が許す対象すべてに実行できる。

### 3.5 出力と失敗

- 開始時に stderr へ対象を 1 行書く（`lib/github.ts:39,61`）。
- 失敗時は、gh の stderr（無ければ stdout）を `ctx.redact` に通し、先頭の数行を `error` に入れて `exitCode: 1` を返す（`lib/github.ts:20-24,41-43,64-66`）。
- 成功時は、gh の出力から最初の URL だけを取り出して返す。URL を自分で組み立てない（`lib/github.ts:26-30`）。

## 4. GitHub App の API・権限・token 種別（【公式】）

### 4.1 現行の操作と REST API の対応

対応づけは作成者による（【提案】）。gh が内部で呼ぶ API を観測した結果では無い。権限・token の欄は G-1 の表の記載どおり（UAT = user access token、IAT = installation access token）。

| 現行の操作 | REST API | G-1 の見出し（権限） | Access | Tokens |
|---|---|---|---|---|
| `repo create`（organization） | `POST /orgs/{org}/repos` | Administration／Repository creation | write | UAT, IAT |
| `repo create`（個人） | `POST /user/repos` | Administration／Repository creation | write | UAT, IAT |
| `release create` | `POST /repos/{owner}/{repo}/releases` | Contents／Workflows | write | UAT, IAT |
| release の確認 | `GET /repos/{owner}/{repo}/releases/tags/{tag}` | Contents | read | UAT, IAT |
| repo の確認 | `GET /repos/{owner}/{repo}` | Metadata | read | UAT, IAT |
| 対象の照合 | `GET /user/installations/{installation_id}/repositories` | Metadata | read | UAT |

- repo 作成の 2 つと release 作成は、G-1 の「Additional Permissions」の欄が ✓、他は ✗ である。
- repo 作成の 2 つは G-1 の「Administration」と「Repository creation」の両方の見出しの下に、release 作成は「Contents」と「Workflows」の両方の見出しの下に載っている。どちらか一方で足りるのか両方要るのかは、表の行だけでは判断していない（【未確定】。G-1 の表の読み方の説明と実証で定まる）。
- `GET /user/installations` と `GET /user/installations/{installation_id}/repositories` は、user access token で使える endpoint の一覧（G-2）に載っている。
- asset のアップロードは `uploads.github.com` の `.../releases/RELEASE_ID/assets?name=...` へ送り、release の応答の `upload_url` を使う（G-11）。G-1 の本文（2026-12-30T16:03:37Z の取得）を `releases/{release_id}/assets` で検索した結果、見つかった行は「Contents」の `GET /repos/{owner}/{repo}/releases/{release_id}/assets`（read、UAT, IAT）だけで、アップロード（`POST`）の行は見つからなかった。G-11 の本文からも、権限を述べる行は検索で見つからなかった。アップロードに要る権限は【未確定】である（G-1 の全文の読み直し、または実証で定まる）。
- `POST /user/repos` は G-1 で IAT も可と書かれているが、個人アカウントへの installation の token で実際に作成できるかは実証していない（【未確定】）。

### 4.2 user access token と installation access token

| 項目 | user access token | installation access token |
|---|---|---|
| 取得 | web application flow。`https://github.com/login/oauth/authorize` → `code` → `POST https://github.com/login/oauth/access_token`（G-4） | App の JWT を `Authorization` に付けて `POST /app/installations/INSTALLATION_ID/access_tokens`（G-6） |
| 取得に要る秘密 | `client_secret`（G-4 で Required） | App の JWT（G-6） |
| 権限 | 「A GitHub App user access token only has permissions that both the user and the app have.」（G-4） | 指定しなければ App に付与された権限すべて。`permissions` で指定できるが、App に無い権限は付かない（G-6） |
| 対象 | ユーザーと App の両方がアクセスできる resource だけ（G-4）。code 交換時の `repository_id` で 1 つの repo へさらに絞れる（G-4） | 指定しなければ installation が許された repo すべて。`repositories`／`repository_ids` で絞れる（最大 500）（G-6） |
| 期限 | 「By default, the user access token expires after 8 hours.」`expires_in` は `28800`（G-4） | 1 時間（G-6） |
| 更新 | refresh token（`ghr_` で始まる。6 か月、`15897600` 秒）。更新にも `client_secret` が要る（device flow で作った token を除く）（G-4・G-5） | 無し。JWT で発行し直す（G-6） |

- G-4 の注記: 「Starting January 5, 2027, newly registered GitHub Apps and OAuth apps on GitHub.com will only support expiring user access tokens.」
- `scope` は GitHub App では権限を決めない。対応する値は `offline_access` だけである（G-4・G-5）。
- PKCE: `code_challenge`・`code_challenge_method`（`S256` だけ）・`code_verifier` が G-4 にあり、「Strongly recommended」と書かれている。
- `redirect_uri` は App の設定の Callback URL のどれかと一致しなければならず、追加の parameter を含められない（G-4）。
- ユーザーは App の認可を取り消せる（G-4）。

### 4.3 App の権限とインストール

- インストール時、App が repository の権限を要する場合に **All repositories** か **Only select repositories** を選ぶ（G-8）。
- App に repository・organization の権限を足した時は、インストール先の各アカウントの承認が要り、承認されるまで新しい権限は効かない。権限を削った時は直ちに効く（G-9）。
- インストール用の URL は `https://github.com/apps/APP-NAME/installations/new` の形で、`state` の query を付けられる（G-10）。

### 4.4 REST API の版

- 対応中の版は `2026-03-10` と `2022-11-28`（後者の終了は March 10, 2028）。header の無い request は `2022-11-28` として扱われる（G-7）。
- 【提案】すべての request に `X-GitHub-Api-Version` を明示する。値は実装時に G-7 を確かめ直して決める。

### 4.5 setup URL・callback URL・インストール時の認可

- App のインストールの後、利用者は setup URL へ redirect される（G-3）。
- G-3 の警告: 「When GitHub redirects users to the setup URL, it includes an `installation_id` query parameter. Bad actors can hit this URL with a spoofed `installation_id`. Therefore, you should not rely on the validity of the `installation_id` parameter. Instead, you should generate a user access token for the user who installed the GitHub App and then check that the installation is associated with that user.」
- **Redirect on update** を選ぶと、installation の更新（repository のアクセスの追加・削除を含む）の後にも setup URL へ redirect される。Setup URL が空なら無視される（G-3・G-12）。
- **Request user authorization (OAuth) during installation** を選んだ App では Setup URL を入力できず、利用者は認可の流れの一部として Callback URL へ redirect される（G-12）。
- setup URL と callback URL は別の物である。callback URL は、web application flow で利用者が App を認可した後の戻り先である（G-3・G-13）。
- callback URL は 10 個まで登録できる。複数ある時は `redirect_uri` で戻り先を示し、`redirect_uri` が無ければ最初の callback URL が使われる（G-13）。
- G-13 の注記: 2027-02-01 から、GitHub.com は fragment を含む redirect URL の認可要求を拒否し、fragment を含む callback URL は登録できなくなる。
- callback URL ごとに wildcard matching を有効・無効にできる。無効の時、redirect URL は callback URL と完全に一致しなければならない。2026-08-03 より前に callback URL が 1 つだけだった App では、その callback URL の wildcard matching が有効になっている（G-13）。
- `GET /user/installations`（user access token でアクセスできる installation の一覧）と `GET /user/installations/{installation_id}/repositories`（user access token でアクセスできる repository の一覧）がある。installation の `repository_selection` は `all` か `selected` である（G-14）。

## 5. 登録の流れ

### 5.1 入口の定義

【図】5.1。manifest の `github` に `register` を足す。

| key | 値 |
|---|---|
| `register.available` | `true` |
| `register.credentialRef` | `github` |
| `register.screen` | title は「GitHub App 接続」、`fields` は空（初期入力は無い） |
| `register.submit` | command は `github credential register`、引数は stdin の JSON |

- 【図】5.1: PAT の貼付けも、利用者の側の CLI の起動も要求しない。初期画面にも追加入力にも、token を手で入れる欄を作らない。
- 【#89】5.2: 認可の画面は、Bantou Host の認可用 WebView で GitHub の公式のページを開く前提である。GitHub の公式の画面が認可用 WebView の中で動くかは実証されていない（#89 8.4）。

### 5.2 App の設定（個別コマンドが参照する物）

【図】5.2: 個別コマンドは、登録済みの GitHub App の slug・client・権限構成・callback の設定を参照する。権限は App の登録時に App の所有者が定義する。【#89】U-12 の確定: provider の設定は個別仕様で決める。

| 項目 | 用途 | 秘密か | 根拠 |
|---|---|---|---|
| App の slug | インストール URL `https://github.com/apps/<slug>/installations/new` | いいえ | G-10 |
| `client_id` | 認可 URL、code 交換、refresh | いいえ | G-4・G-5 |
| `client_secret` | code 交換、refresh | はい | G-4・G-5 |
| callback URL | 認可 URL の `redirect_uri`。App の登録済みの callback URL のどれかと一致させる | いいえ | G-4・G-13 |
| setup URL | インストール後の戻り先。App の側に登録してある事 | いいえ | G-3 |
| 権限構成 | 5.3 の利用機能と必要権限の照合 | いいえ | 4.1・4.3 |

【提案】

- App の設定では **Request user authorization (OAuth) during installation** を選ばない。選ぶと Setup URL を登録できず（G-12）、図 5.3 の「setup callback → ユーザー認可 → OAuth callback」の 2 段の形にならない。
- callback URL の wildcard matching は無効にする（G-13 が、不要なら無効を勧めている）。callback URL と `redirect_uri` に fragment を入れない。
- **Expire user authorization tokens** は選んだままにする（G-12 が強く勧めている。7 章）。
- App の秘密鍵（JWT 用）は、この登録の流れでは使わない。【図】5.3 は user access token の案で、installation access token の方式と自動的に混ぜない。
- `client_secret` は credential（6 章）に入れない。App の設定として、資格情報の保存先とは別に持つ（【図】・【#89】U-12）。（#149 の訂正: この点は 10.1 の GQ-4 の訂正に従う。`github-app-manifest-registration.md` 6.4）

【未確定】（第 1 版の記述。10.1 に【決定】がある項目は 10.1 に従う）

- 設定の置き場と形（file・環境変数など）と、`client_secret` を個別コマンドの process へ渡す経路。配備の方式が決まれば定まる。
- 権限構成の持ち方。設定に書いた値を使うのか、GitHub へ問い合わせて確かめるのか。後者に使える API と必要な認証は、この文書の作成で調べていない。
- setup URL と callback URL を、共通側の同じ endpoint にするか別にするか。#89 の callback endpoint（候補の `GET /credential/callback` は現行に無い）が決まれば定まる。
- setup URL が App の側に登録してある事を、個別コマンドが begin の時点で確かめられるか。確かめられない時は、setup callback が来ないまま期限で終わる（8 章 C04）。

### 5.3 step の列

応答の型は【図】3 章の `RegistrationStep`。state の発行と照合、登録 ID、`stepId`、期限、取消、保存は共通側の責務で、個別コマンドは行わない（【#89】6 章）。

| 順 | 個別コマンドへの入力 | 個別コマンドの処理 | 応答 | 区分 |
|---|---|---|---|---|
| 1 | `op: begin`、input は空 | App の設定（5.2）を読む。足りなければ `failed`（App 設定不足） | `input`（利用機能の選択候補） | 【図】5.2 |
| 2 | `op: resume`、event は input（選んだ機能） | 選んだ機能が App の権限構成で実現できるかを検査する。公式のインストール URL を作る | `interaction`（url、wait は callback） | 【図】5.2 |
| 3 | `op: resume`、event は callback（setup URL への戻り。`installation_id`） | `installation_id` を `context` に一時的に持つ。この時点では信頼しない。ユーザー認可の URL を作る | `interaction`（url、wait は callback） | 【図】5.3、【公式】G-3 |
| 4 | `op: resume`、event は callback（OAuth の戻り。`code`） | code を交換して user access token を得る。その token で installation と repository を照合する | `input`（登録対象の確認。必要な時は選択） | 【図】5.3 |
| 5 | `op: resume`、event は input（選んだ対象） | installation と対象・権限を照合し直し（GQ-18）、選んだ値と照合する。候補外は拒否する。token の期限を検査し、切れていれば成功にしない（GQ-19） | `completed`（target、credentials） | 【図】5.3、【決定】 |

各 step の詳細（【提案】。区分を別に書いた物を除く）:

- 順 1・2 の利用機能: 候補は `repo.create` と `release.create` の 2 つ（現行の 2 つのコマンドに対応。3.1）。必要権限は 4.1 の表による: `repo.create` は Administration（または Repository creation）の write、`release.create` は Contents の write、どちらも Metadata の read。4.1 の【未確定】（2 つの見出しに載る endpoint、asset のアップロード）が定まるまで、この対応は確定しない。
- 【図】5.2: 機能の選択は App の権限を縮小しない。選択は、登録の時に「その機能に要る権限が installation にあるか」を検査する範囲と、登録レコードに書く機能の範囲を決めるだけである。
- 順 2 のインストール URL: `https://github.com/apps/<slug>/installations/new`（G-10）。owner・repository の選択（All repositories／Only select repositories）と権限の承認は GitHub の公式の画面で行い、Superbash の側に同じ画面を作らない（【図】5.2）。
- 順 3 の認可 URL: `https://github.com/login/oauth/authorize` に `client_id`・`redirect_uri`・`state`・`code_challenge`・`code_challenge_method=S256` を付ける（G-4）。`state` は共通側が渡す値を使う。`code_verifier` は個別コマンドが作り、`context` に入れて共通側に預ける。`context` は UI・MCP の結果・log に出ない物として扱う（【#89】5.2・5.5）。
- 順 4 の照合: `GET /user/installations` の結果に、順 3 で持った `installation_id` がある事を確かめる。無ければ、その id を確認済みとして扱わず、`completed` にしない。ある時は `GET /user/installations/{installation_id}/repositories` で repository を得る（G-2・G-14）。installation の account（個人か organization か、login）と `repository_selection` を記録する。
- 順 4 の権限の検査: 選んだ機能に要る権限が installation に無い時は、`completed` にしない。
- 順 5 の対象: 1 回の登録で登録する対象は、1 つの installation（＝ 1 つの account）とする。対象キーは 6.2。
- 順 5 の候補外の値は、やり直しの `input` にせず `failed` にする（やり直しは最初から行う）。

【未確定】（第 1 版の記述。10.1 に【決定】がある項目は 10.1 に従う）

- 順 2 のインストール URL に付けた `state` が、setup URL への redirect に付いて戻るか。G-10 は「you can include a `state` query parameter in the installation URL to preserve the state of the application page and return people back to that state after they install, authenticate, or accept updates to your GitHub App」と書く。setup URL への redirect の query に `state` が付くとは、G-10・G-3 の読んだ範囲に書かれておらず、実証もしていない。戻らない場合、共通側は setup callback を state で登録処理へ結び付けられない（【#89】5.2 の 6 は、callback を state で照合する）。この点が定まらないと、順 3 は成り立たない。
- 既に同じ App がインストール済みの account で、インストール URL を開いた時の GitHub の画面の遷移と、setup URL への redirect の有無。定まらないと、既存 installation の登録の step の列は決まらない（8 章 N05）。
- 順 4 で、installation の権限を確かめる欄。G-14 の応答の schema には installation の `permissions`（required）・`account`・`target_type`・`suspended_at` がある。`permissions` の値の形と、4.1 の見出し（Administration・Contents など）との対応は、この文書の作成で確かめていない。実装の時に G-14 を確かめて決める。
- Only select repositories の installation で、新しい repository を作る権限と、選択済みの repository の関係（【図】5.3 が未検証としている）。
- 順 3 と順 4 の callback を個別コマンドが見分ける方法（event の値で分けるか、`context` に段階を持つか）。#89 の callback の event の形が決まれば定まる。
- `failed` の理由の値と、利用者に見せる文。#89 5.10 の結果の形に従う。

## 6. credential の型と対象キー

登録（この文書）と利用（#105）の接点である。

### 6.1 `completed` の内容

【図】3 章・5.3: 個別コマンドは `completed` で `target` と `credentials` を返し、保存しない。【#89】5.2 の 8: Server が `put(scopeId, credentialRef, targetKey, credentials)` を呼び、保存に成功した後で完了を返す。資格情報の値は UI へ返さない。

【提案】`credentials` の欄:

| 欄 | 型 | 秘密か | 内容 |
|---|---|---|---|
| `kind` | 文字列 | いいえ | 固定値 `github-app-user-token`。installation access token の方式と区別する |
| `accessToken` | 文字列 | はい | user access token |
| `accessTokenExpiresAt` | 時刻（UTC、RFC 3339） | いいえ | 交換の応答の `expires_in` から計算する |
| `refreshToken` | 文字列 | はい | refresh token |
| `refreshTokenExpiresAt` | 時刻（UTC、RFC 3339） | いいえ | 交換の応答の refresh token の期限から計算する |
| `installationId` | 数値 | いいえ | 5.3 の順 4 で照合済みの値 |
| `account` | `{login, id, type}` | いいえ | installation の account。`type` は個人か organization か |
| `repositorySelection` | `all` か `selected` | いいえ | 登録の時点の値（G-14） |
| `repositories` | `{id, fullName}` の配列 | いいえ | `selected` の時、登録の時点で照合できた repository。`all` の時は空 |
| `features` | 文字列の配列 | いいえ | 5.3 の順 1・2 で選び、権限を確かめた機能 |
| `verifiedAt` | 時刻（UTC、RFC 3339） | いいえ | 順 4 の照合の時刻 |

- `client_secret`・`code`・`code_verifier`・`state` は入れない。（#149 の訂正: `client_secret` は、この表の欄とは別の最上位の欄 `registration` にだけ保存する。`github-app-manifest-registration.md` 6.4）
- `repositorySelection`・`repositories`・`features` は登録の時点の写しで、GitHub の側の現在の状態を保証しない。実行の時の対象確認にどう使うかは #105 が決める。

### 6.2 対象キー

【#89】5.6、P-2・P-12 の確定: 登録の後の `target` は、個別側が認証・選択した対象である。欄の無い定義（GitHub）でも default に潰さない。正規化は、登録と実行の両方で一致する規則を個別仕様で固定する。実行する葉は `targetBinding: {credentialRef, targetArg?}` で、対象を指す実行引数を宣言する。

【提案】

- `target` は installation の account の login とする（1 登録 ＝ 1 account）。repository の単位にしない。理由: `github repo create` の対象の repository は、登録の時点では存在しない。現行の 2 つのコマンドは、どちらも位置引数 `owner/name` で対象を指す（3.4）ので、両方から共通に得られるのは owner である。
- 正規化: login を ASCII の小文字にした文字列。登録の時は `account.login` から、実行の時は引数 `owner/name` の `/` より前から、同じ規則で作る。
- 葉の宣言: `github repo create`・`github release create` の両方に、`credentialRef` が `github`、`targetArg` が位置引数 `owner/name` を指す `targetBinding` を書く。

【未確定】（第 1 版の記述。10.1 に【決定】がある項目は 10.1 に従う）

- 実行引数の値（`owner/name`）の一部（owner）からキーを作る変換を、どこで行うか。#89 の `targetBinding` は引数の名前を書く形で、値の一部を取り出す規則を書く欄は、読んだ範囲に無い。#89 か #105 で決める。
- GitHub が login の大文字と小文字を区別しない事は、この文書の作成で公式資料から確かめていない。区別する場合、小文字にする正規化は別の account を同じキーにする。
- account の login が変わった時（改名）の扱い。キーは login で、`account.id` は変わらない前提で写しを持つが、改名の後に登録を引けなくなる事への対処は決めていない。
- 同じ account に対する 2 回目の登録（上書きか、拒否か）。#89 の `put` の置換の規則に従う。

## 7. 期限・refresh

### 7.1 公式の記述（【公式】）

- user access token は 8 時間（`expires_in` は `28800`）、refresh token は 6 か月（`refresh_token_expires_in` は `15897600`）で切れる（G-4・G-5）。
- 「Once you use a refresh token, that refresh token and the old user access token will no longer work.」（G-5）。refresh の応答は、新しい user access token と新しい refresh token である（G-5）。
- refresh の request では `grant_type`（値は `refresh_token`）と `refresh_token` が Required である（G-5）。`client_secret` は 4.2 のとおり。
- refresh token が使う前に切れた時は、web application flow か device flow を通し直して作り直す（G-5）。
- token が切れない設定の App では、応答から `expires_in`・`refresh_token`・`refresh_token_expires_in` が省かれる（G-4・G-5）。
- 期限つきの設定を有効に戻しても、それより前に発行した user access token は切れない（G-5）。
- 利用者は App の認可を取り消せる。取り消すと App は `github_app_authorization` の webhook を受け、G-4 は「you should stop calling the API on behalf of the user who revoked the token」と書く。

### 7.2 登録の時の扱い（【提案】）

- 5.3 の順 4 の交換の応答に `expires_in`・`refresh_token`・`refresh_token_expires_in` のどれかが無い時は、`failed` にする。期限の無い token を登録しない（5.2 の「Expire user authorization tokens を選ぶ」と対になる）。
- `accessTokenExpiresAt`・`refreshTokenExpiresAt`（6.1）は、応答を受けた時刻に各の秒数を足して作る。
- 登録コマンドは、登録の途中で refresh を行わない。
- 【未確定】登録処理の期限（共通側。#89）が 8 時間より長い場合、順 4 と順 5 の間で user access token が切れ得る。登録処理の期限の値が決まれば、この場合を扱う要否が定まる。

### 7.3 登録の後の扱い（登録と利用の接点。詳細は #105）

【#89】U-10 の確定: provider の期限・refresh は個別の定義で扱う。期限の失効を成功として扱わない。

【提案】

- user access token が切れ、refresh token が有効な間は、refresh で続ける。refresh token が切れた時、または認可が取り消された時は、登録をやり直す。やり直しは 5.3 の順 1 から行い、別の短い経路を作らない。
- refresh は 2 つの token を両方とも入れ替える（7.1）。よって refresh の後は、新しい組を保存し直す事が必ず要る。保存し直さなければ、次の実行は働かない token を読む。
- 同じ登録レコードへの refresh は直列にする。同じ refresh token の 2 回目の使用は働かない（7.1）ので、並行の refresh は一方が失敗する。

【未確定】（第 1 版の記述。10.1 に【決定】がある項目は 10.1 に従う）

- refresh を誰が実行し、新しい token を誰が保存するか。図と #89 v12 の読んだ範囲では、保存は登録の `completed` の時の `put` だけで、実行する葉は stdin で `{credentialRef, credentials}` を受け取るだけであり（#89 5.9、P-27）、保存の根を渡されない（#89 5.9）。refresh の結果を保存へ戻す I/F は、読んだ範囲に無い。候補は、(a) Server が実行の前に期限を見て、個別コマンドを refresh 用に起こし、`put` し直す、(b) 実行する葉が refresh し、新しい組を Server へ返す経路を足す、の 2 つで、どちらも #89 の I/F への追加が要る。#89 と #105 で決める。これが決まるまで、登録から 8 時間を過ぎた後の実行に使える token を得る方法は、登録のやり直しだけである（7.1 の期限からの帰結で、実証では無い）。
- 期限のどれだけ前から refresh するか（余裕の秒数）。
- 認可の取消、installation の削除・停止（G-14 の `suspended_at`）を知る方法。webhook はこの文書の対象外（1.2）なので、実行の時の API の失敗でしか分からない。その時の GitHub の応答は実証していない。
- 働かなくなった登録レコードを保存から消すか、残すか。

## 8. 登録の試験条件

- 試験は 1 件も実施していない。この章は条件と期待結果の表だけである。
- 【提案】GitHub の endpoint は合成の HTTP server で代え、秘密の値には識別できる合成の値を使う。実秘密・実際の認可は使わない。#89 8.2 の合成の構成との整合は、実装の Issue で確かめる。
- 「共通側」と書いた行は、#89 の試験条件が受け持つ動作で、個別コマンドの試験では「個別コマンドが起こされない」事だけを確かめる。
- 登録の後の実行の時の条件（未登録、登録と違う owner への実行、token の失効、host の gh のログインが無い環境、登録対象外の操作）は #105 の対象で、ここに置かない（9 章）。

| ID | 条件 | 期待結果 | 区分・根拠 | 期待結果が決まっていない点 |
|---|---|---|---|---|
| N01〜N04 | 正常。個人／organization × All repositories／Only select repositories | 応答の列は 5.3 のとおり（`input` → `interaction` → `interaction` → `input` → `completed`）。`target` は 6.2 のキー、`credentials` は 6.1 の欄。個別コマンドは保存しない | 【図】5.2・5.3、【提案】6 章 | GitHub の実際の画面の挙動（10 章 GQ-7・GQ-9・GQ-17） |
| N05 | 同じ App が既にインストール済みの account | 順 4 の照合を通らずに `completed` にしない | 【図】5.3 | step の列（GQ-8） |
| C01 | App の slug の設定が無い | `begin` で `failed` | 【図】5.2 | — |
| C02 | `client_id` か `client_secret` の設定が無い | `begin` で `failed` | 【図】5.2 | — |
| C03 | callback URL の設定が無い | `begin` で `failed` | 【図】5.2 | 設定はあるが App の側の登録と違う場合を、個別コマンドが検出できるか |
| C04 | setup URL が App の側に登録されていない | setup callback が来ず、共通側の期限で `expired` | 【#89】5.10 | `begin` で検出できるか（5.2） |
| C05 | 選んだ機能に要る権限が App の権限構成に無い | 順 2 で `failed`。`interaction` を返さない | 【図】5.2（検査する事）、【提案】（`failed` にする事） | 権限構成の持ち方（GQ-5） |
| J01〜J03 | setup callback の `installation_id` が、他人の物／存在しない物／認可した利用者の installation の一覧に無い物 | 順 3 は `interaction` を返す（この時点では判定しない）。順 4 で一覧に無いので `failed`。`put` は呼ばれない | 【公式】G-3、【図】5.3、【提案】5.3 | — |
| J04 | setup callback が無いまま OAuth の callback が来る | `failed` | 【提案】 | 段階の見分け方（GQ-10） |
| J05 | setup callback の `installation_id` が無い、または数値で無い | `failed` | 【提案】 | — |
| J06 | OAuth の callback に `code` が無い | `failed` | 【提案】 | 利用者が認可を断った時に GitHub が返す値は確かめていない |
| X01 | code の交換の応答に `expires_in`・`refresh_token`・`refresh_token_expires_in` のどれかが無い | `failed` | 【提案】7.2 | — |
| X02 | code の交換、または照合の API が失敗する | `failed`。`reason` に応答の本文を入れない | 【提案】、【#89】5.10 | — |
| T01・T02 | 順 5 で、候補に無い owner・repository を返す | `failed`。`put` は呼ばれない | 【図】5.3（拒否する事）、【提案】（`failed` にする事） | — |
| T03 | 選んだ機能に要る権限が installation に無い | 順 4 で `failed` | 【提案】5.3 | `permissions` の値の形（5.3） |
| T04 | インストールの後、照合の前に repository の選択が変わる | 順 4 の照合の結果を候補にする | 【図】5.3 | — |
| T05 | 候補を示した後、順 5 の前に選択が変わる | 順 5 で installation と対象・権限を照合し直す。照合し直した結果で確かめられない対象は `completed` にしない | 【決定】GQ-18 | — |
| T06 | 順 5 の時点で user access token の期限が過ぎている | `completed` にしない | 【決定】GQ-19 | — |
| T07 | installation の応答の `suspended_at` が値を持つ、または `account` の id が合わない | `completed` にしない | 【決定】GQ-5（照合する事）、【提案】（`completed` にしない事） | `suspended_at` の実際の値の形は確かめていない |
| V04 | setup callback に `state` が無い、または合わない | 受け入れない。個別コマンドは `installation_id` を受け取らない | 【決定】GQ-7 | 実際の GitHub が setup callback に `state` を返すかは未実証 |
| V01〜V03 | state が違う／使用済み／前の段階の物である callback | 共通側。個別コマンドは起こされない | 【#89】5.5・5.10、P-18 | — |
| P01〜P03 | `stepId` が違う・使用済み、値が画面定義に合わない | 共通側（`invalid_input`）。個別コマンドは起こされない | 【#89】5.10 | — |
| B01・B02 | 別の接続からの `register_status`・継続の `register_submit` | 共通側（`not_found`）。個別コマンドは起こされない | 【#89】5.10 | — |
| D01 | 同じ callback が 2 回届く | 個別コマンドは 1 回だけ起こされ、code の交換は 1 回だけ行われる | 【#89】5.5 | — |
| E01〜E03 | 期限の後・取消の後の callback・入力 | 共通側（`expired`・`cancelled`）。個別コマンドは起こされない | 【#89】5.10、P-26 | — |
| S01 | 合成の user access token・refresh token・`code`・`code_verifier`・`client_secret` | `completed` の `credentials`（token だけ）と `context` 以外の、個別コマンドの出力（`interaction` の `url`、`input` の `screen`、`failed` の `reason`、stderr）に出ない | 【#89】5.5・5.10、【提案】 | 認可 URL に載る `state` の扱い（GQ-16） |
| S02 | すべての `input` の応答 | `password` 型の欄が無い。token を入れる欄が無い | 【図】5.1、【#89】5.2 | — |
| K01 | `completed` を返す | 個別コマンドは保存の場所へ書かない | 【図】3 章、【#89】5.5 | — |
| K02 | `put` が失敗する | 共通側（`store_failed`）。完了にならない | 【#89】5.10 | — |
| K03 | account の login に大文字がある | `target` は小文字にした値 | 【提案】6.2 | 正規化の前提（GQ-12） |

## 9. #105 へ引き継ぐ根拠

#105（登録済み credential を通常コマンドが使う側の詳細仕様）が、調べ直さずに使える物を挙げる。この文書は #105 の内容を決めない。

| 材料 | 場所 | 注意 |
|---|---|---|
| 現行の 2 つのコマンドの引数、起動する gh の引数、認証の出所、対象の検査、出力と失敗 | 3 章 | 基点 `fcd3e4b` のコードを読んだ結果 |
| 現行の操作と REST API・権限・token 種別の対応 | 4.1 | 対応づけは作成者の案で、gh が呼ぶ API の観測では無い。GQ-1〜GQ-3 が未確定 |
| user access token と installation access token の違い | 4.2 | 【公式】。実証は無い |
| REST API の版 | 4.4 | 値は実装の時に確かめ直す |
| 保存される credential の欄と対象キー | 6 章 | credential の型は Sam が承認済み。対象キーは 10.1 の GQ-11〜GQ-13 の決定による。`owner/name` から owner への変換は #105 の論点（GQ-11） |
| 期限・refresh の公式の記述と、接点の未確定 | 7 章 | refresh による取得は個別の責務（10.1 の GQ-14・15）。更新の永続化の I/F は未定で、運用の条件は #105 で整理する。定まるまで、登録から 8 時間を過ぎた後の実行の形は決まらない |
| 共通側の実行の時の受渡し | #89 v12 の 5.9、P-27、U-10、5.10 の `not_registered` | この文書は写していない。#89 を直接読む事 |
| 実行の時の試験の観点 | 下の一覧 | 期待結果は #105 が決める |

実行の時の試験の観点（サブエージェントによる 2 つの文書の整理から。期待結果は未確定）:

- 未登録の時（#89 の `not_registered`。対象のコマンドを起こさない）。
- 登録した account と違う owner への実行（別のキーで未登録になる場合と、取得の後に個別側が対象外と判定する場合を分ける）。
- token の失効（7.3）。
- host の gh のログインが無い環境で動く事。現行は host の gh の認証に依存する（3.3）。API 実行への置換は未実装である。
- GitHub の側では許されるが、登録の対象（6.1 の `features`・`repositories`）の外である操作。
- 登録の後に installation の repository の選択が変わった時。
- `macbuild` が同じ credential を使うか。この文書と #105 の読んだ範囲では決めていない（1.2）。

## 10. Sam の決定と、残る未実証・未確定

### 10.1 決定（【決定】。Board の指示 `bb-4zosue`）

決定の欄は、instruction の短い文を作成者が文に直した物である。原文は `bb-4zosue`。「残る事」の欄は確定では無い。

| 記号 | 決定 | 未実証・未確定のまま残る事 | 引き渡し先 |
|---|---|---|---|
| GQ-1・2・3・9 | 公式の権限を確かめられた機能だけを、選択でき、登録に成功する機能とする | 実証が足りない点（2 つの見出しに載る endpoint の権限、asset のアップロードの権限、個人アカウントでの installation access token、Only select repositories と新しい repository）は未確定のまま。各機能がこの条件を満たすかの当てはめは、この文書では行っていない | asset のアップロードと API の利用の詳細は #105 |
| GQ-4 | App の slug・`client_id`・callback・権限構成は、provider 個別の既存の設定の経路に置く。`client_secret` の実値は manifest に保存しない。資格情報の record（接続元キーと最上位 command `github` の 1 件）の `registration` 欄にだけ保存し、通常の実行の葉へは渡さない（#149 の訂正。規則は `github-app-manifest-registration.md` 6.4。訂正の前は「manifest にも資格情報にも保存しない」） | 実際の設定の経路は未実証。実装は typed resolver と合成の fixture で行う。本番での利用は未確認 | 登録の実装 |
| GQ-5 | 設定の宣言だけで、付与済みの権限を信頼しない。installation の応答の `permissions`・`account`（id）・`suspended_at` を照合する | `permissions` の値の形と 4.1 の見出しとの対応は確かめていない（5.3） | 登録の実装 |
| GQ-6・10 | setup callback も OAuth の callback も、共通の既存の HTTP の `/credential/callback` で受ける。段階（phase）は個別の `context` で区別する | — | 登録の実装 |
| GQ-7 | setup callback で `state` が無い物・合わない物は受け入れない | インストール URL の `state` が実際の callback で返る事は未実証。合成の実装を先行し、実証による受入れを必須とする | 登録の試験・実装 |
| GQ-8 | 既に installation がある時も、認可済みの token で対象を取得し、照合する事を要する | 実際の画面は未実証 | 登録の試験・実装 |
| GQ-11 | 登録は owner を target として確定し、変更しない | `owner/name` から owner への変換は、共通の `targetBinding` の現在の I/F では足りない | #105 へ具体的な論点として引き渡す |
| GQ-12 | login は ASCII の小文字に正規化する。account の id を照合する。改名の時は自動で移行せず、登録し直す | GitHub が login の大文字と小文字を区別しない事は、公式資料から確かめていない（6.2） | 登録の実装 |
| GQ-13 | 同じ対象への新しい登録は、#89 の `put` の原子的な置換とする。古い grant の外部での失効は行わない | — | 登録の実装 |
| GQ-14・15 | refresh による取得は個別の責務とする。I/F を勝手に足さない | 更新の永続化の I/F は未定 | #105 で運用の条件を整理する |
| GQ-16 | action の公式の URL の中の `state` は WebView にだけ渡す。通常の結果・text・log・model へ出さない | — | 登録の実装 |
| GQ-17 | （決定は無い） | 実際の Host では未実証 | 登録の試験 |
| GQ-18 | 選択の後に、対象・権限・installation を照合し直す | — | 登録の実装 |
| GQ-19 | 登録の終了の時に期限を検査し、失効を成功として扱わない | — | 登録の実装 |

- #46・#103 は、承認された部分で先行する（`bb-4zosue`）。

### 10.2 第 1 版の未確定の一覧（問いの内容と場所。答えは 10.1）

| 記号 | 内容 | 場所 | 何で定まるか |
|---|---|---|---|
| GQ-1 | G-1 で 2 つの見出しの下に載る endpoint（repo 作成、release 作成）は、どちらか一方の権限で足りるか | 4.1 | G-1 の表の読み方の説明、実証 |
| GQ-2 | release の asset のアップロードに要る権限 | 4.1 | G-1 の全文の読み直し、実証 |
| GQ-3 | `POST /user/repos` を、個人アカウントの installation の installation access token で実行できるか | 4.1 | 実証。user access token の案（この文書）では使わない |
| GQ-4 | App の設定の置き場と形、`client_secret` を個別コマンドへ渡す経路 | 5.2 | 配備の方式 |
| GQ-5 | App の権限構成の持ち方（設定に書くか、GitHub へ問い合わせるか） | 5.2 | 使える API の調査 |
| GQ-6 | setup URL と callback URL を同じ endpoint にするか | 5.2 | #89 の callback endpoint |
| GQ-7 | インストール URL の `state` が、setup URL への redirect に付いて戻るか。**戻らなければ 5.3 の順 3 は成り立たない** | 5.3 | 実証 |
| GQ-8 | 既にインストール済みの account での画面の遷移と step の列 | 5.3 | 実証 |
| GQ-9 | Only select repositories の installation と、新しい repository の作成の関係 | 5.3 | 実証 |
| GQ-10 | setup callback と OAuth の callback を個別コマンドが見分ける方法 | 5.3 | #89 の callback の event の形 |
| GQ-11 | 実行引数 `owner/name` の一部からキーを作る変換を行う場所 | 6.2 | #89 か #105 |
| GQ-12 | login の大文字・小文字の扱い、改名の時の扱い | 6.2 | 公式資料の確認、Sam の判断 |
| GQ-13 | 同じ account への 2 回目の登録（上書きか拒否か） | 6.2 | #89 の `put` の規則 |
| GQ-14 | refresh を誰が実行し、誰が保存し直すか。**読んだ範囲の #89 v12 に、その I/F が無い** | 7.3 | #89 と #105 |
| GQ-15 | 認可の取消、installation の削除・停止を知る方法 | 7.3 | 実証、#105 |
| GQ-16 | 認可 URL に `state` が載る事と、#89 5.10 の「結果・画面に state を入れない」の関係 | 8 章 S01 | #89 |
| GQ-17 | GitHub の公式の画面が、Host の認可用 WebView の中で動くか | 5.1 | 実証（#89 8.4） |
| GQ-18 | 候補を示した後に選択が変わった時、順 5 で照会し直すか | 8 章 T05 | Sam の判断 |
| GQ-19 | 登録処理の期限が 8 時間より長い場合の扱い | 7.2 | #89 の登録処理の期限 |

## 11. 確認の範囲

- 行った事: 公式資料（2 章の G-1〜G-14）の公開ページの取得と、語による検索・該当の行の読み取り。基点 `fcd3e4b` の `packages/commands/src/github/` と manifest の読み取り。基準図（`b4774e9`）の 5 章と、#89 v12（`41a857d`）の 5.2・5.4・5.5・5.9・5.10、U-10、P-18・P-19・P-26・P-27 の読み取り。
- 行っていない事: GitHub の実際の挙動の実証（App の登録、インストール、認可、API の実行）。実秘密の読み出し。コード・テストの作成と実行。公式資料の全文の通読（検索に掛からなかった記述は見落とし得る）。#89 v12 の全文の通読（読んだ節は上のとおり）。
- 3 章の行番号と manifest の記述は、サブエージェントの報告の後、作成者が基点 `fcd3e4b` の file で 1 つずつ確かめ直し、全て合っていた。試験の観点の整理の一部は、読み取り専用のサブエージェントの報告による。
- 第 2 版の変更は、Sam の決定（`bb-4zosue`）の反映だけで、新しい調査・実証は無い。`develop` `585d29a` の #88・#89 の文書と、この文書の【#89】の引用（v12 `41a857d`）の照合は行っていない。
- Sam が先行して承認したのは、登録の step の列と credential の型である。10.1 に【決定】が無いその他の【提案】は、`bb-4zosue` の文言からは承認の有無を読み取れない。
