# クレデンシャル登録・受渡し仕様案

> **優先（2026-12-31、#145）**: 資格情報の管理キーは、[ADR 0001](../adr/0001-credential-connection-source-key.md) と [credential-key.md](./credential-key.md) を優先する。この文書に次の記述が在る場合、それは決定の前の履歴であり、現行の契約ではない。(1) 保存キーに対象の軸を足す記述（`targetKey`、`targetBinding` の `targetArg` による保存先の選択、`(scopeId, credentialRef, targetKey)` の 3 軸）。(2) header が無い時に MCP セッション単位の scope（`session:<MCP セッション ID>`）へ fallback する記述。該当する行は credential-key.md の 4.1 節の一覧に在る。この注記の他に、この文書の本文は変えていない。

対象: [#89](https://github.com/agent-hand/superbash/issues/89) / [#88](https://github.com/agent-hand/superbash/issues/88)。2026-12-31 00:10、00:22、00:25、00:31、00:38 本人指示に基づき、現行実装と実際の3サービスの認可経路を照合して再設計した。以下は具体的な設計案であり、未実証の接合を完成済みまたはADR合意済みとはしない。公開・配備を含まない。

## 1. 現行実装と設計の差

基点: [6d378b9](https://github.com/agent-hand/superbash/tree/6d378b94b292487f7e3e12cc8d7a552a47c43ffc)。

| 現行 | 今回必要な変更 |
|---|---|
| [apps.rs](https://github.com/agent-hand/superbash/blob/6d378b94b292487f7e3e12cc8d7a552a47c43ffc/packages/superbash/src/mcp/apps.rs#L193-L258) の `plan_submit` は manifest の `register.submit.command` を葉として解決し、固定argsと1行JSONのstdinを組み立てる | ファイルパス・実装コードの直読みをせず、この論理コマンド指定を再利用して登録開始・継続を呼び分ける |
| [server.rs](https://github.com/agent-hand/superbash/blob/6d378b94b292487f7e3e12cc8d7a552a47c43ffc/packages/superbash/src/mcp/server.rs#L142-L166) は `run_scoped_stdin` を1回呼び成否だけ返す | 登録専用の構造化応答をServer内だけで解釈し、次の画面と継続処理へ接続する |
| [register.js](https://github.com/agent-hand/superbash/blob/6d378b94b292487f7e3e12cc8d7a552a47c43ffc/packages/superbash/mcp-app/register.js) は共通Appで画面HTMLを受け、安全なDOMへ変換し、submit後に結果テキストを表示 | 同じ共通Appに初期入力・認可待ち・完了/失敗の表示切替を追加。個別コマンドのHTMLやJSは実行しない |
| [wrapper/run.js](https://github.com/agent-hand/superbash/blob/6d378b94b292487f7e3e12cc8d7a552a47c43ffc/packages/superbash/wrapper/run.js) は論理コマンドを解決し、shellなしで起動 | 既存Runner経由を維持。Superbash本体への個別コードの読込み・import・requireは禁止 |
| [toolconfig.json](https://github.com/agent-hand/superbash/blob/6d378b94b292487f7e3e12cc8d7a552a47c43ffc/packages/commands/.manifest/toolconfig.json) はGiteaにURL/Token手入力欄、GitHub/npmに登録定義なし | Token手入力欄を廃止し、各コマンドが取得方法を実装する |

## 2. 共通登録の状態遷移

**HTMLの中から個別コマンドを呼ばない。** HTMLはMCP Appの標準SDKでサーバーへ要求を届けるだけ。初期画面の内容はサーバーがmanifestから生成する。現行のDOMの安全な表示処理はprovider別画面定義の生成ではない。個別コマンドにHTML/JSを生成・実行させない。

```mermaid
sequenceDiagram
    participant A as Agent
    participant S as Superbash MCP Server
    participant UI as 共通MCP App / Host
    participant U as 利用者
    participant R as 既存Runner
    participant K as 個別コマンド
    participant W as Bantou認可WebView
    participant P as 外部認可サービス
    participant CM as CredentialManager

    A->>S: register_command({command})（現行 register_tool）
    S-->>UI: 共通App + 動的画面URI
    UI->>S: readServerResource(uri)
    S-->>UI: manifestから生成した初期画面HTML
    U->>UI: 初期設定入力・登録開始
    UI->>S: callServerTool(register_submit, uri, values)
    S->>S: 入力検証・登録ID作成・接続元/対象commandを固定
    S->>R: submit.commandを起動（stdin: begin, input, context）
    R->>K: 子プロセス内でbeginRegistrationを実行
    K-->>R: 1行JSONのRegistrationStep
    R-->>S: 検証済みの内部応答へ
    loop 取得途中
        alt 個別コマンドが追加入力を要求
            S-->>UI: 登録ID、stepId、共通画面取得URI
            UI->>S: readServerResource(uri)
            S-->>UI: 個別コマンドの入力定義を共通HTML化
            U->>UI: 権限・設定などを選択
            UI->>S: register_submit({registrationId,stepId,values})
            S->>S: 入力候補とstepを検証
        else 新規外部認可アクション
            S-->>UI: 登録ID、認可URL、待機状態
            U->>UI: 認可画面を開く
            UI->>W: Hostに公式認可URLの表示を要求（各action一度）
            W->>P: 公式認可画面を表示
            U->>W: ログイン・公式画面で承認
            alt OAuth等のcallback型
                P->>S: ブラウザ経由の登録済みcallback URL
                S->>S: state照合、登録IDに結果を保存
            else npm型の完了照会
                Note over P,S: callbackは来ない
            end
            UI->>S: register_status({registrationId})
        else 認可結果待ち・照会待ち
            UI->>S: register_status({registrationId})
        end
        S->>R: 条件成立時のみ再起動（stdin: resume, event, context）
        R->>K: completeRegistration(event,context)
        K-->>S: Runner経由の次のRegistrationStep
        Note over UI,W: 認可完了を確認後、Hostが認可WebViewを閉じて共通Appを次画面へ進める
    end
    alt complete
        S->>CM: put(scopeId,credentialRef,targetKey,credentials)
        CM-->>S: 保存成功
        S-->>UI: completed（資格情報の値は返さない）
        UI->>U: 登録完了表示
    else failed / cancelled / expired
        S-->>UI: failed / cancelled / expired（秘密なし）
    end
```

### 2.1 UI／HostとServerの契約

- `register_command` は今回の設計上の名称、現行 `register_tool` は固定UI URI `ui://superbash/register` と動的画面URIを返す。その既存経路を維持し、名前変更は別途整合する。
- `register_submit({uri,values})` は初期非秘密入力だけを受け、登録IDを作って開始。登録結果は `{registrationId,status,action?}`。actionには利用者に開かせるURLだけを入れる。秘密値・認可コード・内部contextは出さない。
- 個別コマンドが追加選択入力を要求した場合、Serverは返却された項目定義を共通HTMLへ変換して画面URIを返す。UIは同じ共通App内で表示し、`register_submit({registrationId,stepId,values})` でその入力結果を返す。Serverは登録ID・stepId・入力候補の一致を検証し、個別コマンドに継続操作として渡す。再認証が必要な場合のみ個別コマンドはpassword型を要求できる。初回ログインID/passやTokenの入力定義は作らない。Host/Centerの既存登録専用経路でだけその値を転送し、表示・履歴・ログ・モデルへ出さない（6.4）。個別コマンド固有の選択肢・権限判定をServerへ組み込まない。
- 共通Appは `app.callServerTool()` の戻り値で画面表示を更新する。**Gitea・GitHub・npmともにBantou Hostの認可用WebViewで公式ページを開く前提**（本人00:31訂正）。認可完了をServer側のcallback／pollで確認したらHostの制御で認可WebViewを閉じ、共通Appを自動で次画面へ進める。他のWebサイトへの移動やTokenの手入力を利用者へ委ねない。
- 認可用WebViewはMCP App自身のsandbox iframeとは別。MCP Apps標準の `app.openLink({url})` は一般的に外部ブラウザを開く要求で、WebViewを閉じるI/Fは保証しない。Bantouの [Host PR #212](https://github.com/unagents/bantou/pull/212/files) の docs/design/mcp-apps-host.md と mcp-app-host.ts は現時点で既定browserを開く契約（openExternal）であり、本人のWebView設計と食い違う。従ってBantou側の正規WebView開閉I/F、認可完了の連携、各providerのWebView対応を確認/実証してから確定する。現行openLinkで既にできるとは扱わず、既定ブラウザを勝手な代替にしない。
- `register_status({registrationId})` は共通Appの待機中に登録状態を取得する。Server側でcallbackが到着、または個別コマンドが指定する照会時刻に達した時だけ、次の登録処理を起動する。UIが閉じた場合は有効期限で処理を終了。期限・照会頻度は #88 の実証で決め、無制限の待機は行わない。
- 外部認可サービスがブラウザを戻す先は、実環境の認可WebViewから到達可能な、対象OAuth Appへ事前登録したSuperbashのHTTP callback endpointとする。候補ルート `GET /credential/callback` は現行未実装。Mac上のlocalhostやHostのiframeから直接戻るという仮定は禁止。callback応答は秘密の無い共通応答に限り、App側はstatusで完了を知る。HostがWebViewの閉じる処理/共通画面への復帰を行う。利用者による手動復帰を成功条件にしない。
- callback到達経路が用意できない対象でcallback型を成功扱いしない。npmのように外部callback不要の方式はそのまま進める。

根拠: [MCP Apps App API](https://apps.extensions.modelcontextprotocol.io/api/classes/app.App.html)・[公式仕様](https://github.com/modelcontextprotocol/ext-apps/blob/main/specification/2026-01-26/apps.mdx)。

## 3. 個別コマンドを実行するI/F

Superbashは既存manifestの `register.submit.command` が指す登録専用コマンドをRunnerで起動する。実行コードのファイルパスは登録側manifestに指定しない。普通のMCPツール呼出しから内部資格情報や途中状態にアクセスさせない。既存public command一覧のフィルタ仕様は変更しない。

各登録用コマンドの実行プロセスが、stdinの操作から内部の `beginRegistration`／`completeRegistration` を呼び分ける。これは個別コマンド内部のメソッドであり、SuperbashがJSコードを直接importするI/Fではない。

```ts
type InputField = { name: string; label: string; type: "text" | "select" | "multiselect" | "password";
  required: boolean; options?: { value: string; label: string }[] };

type RegistrationRequest =
  | { op: "begin"; input: Record<string, string>; context: StartContext }
  | { op: "resume"; event: { type: "callback"; params: Record<string, string> }
                           | { type: "poll" }
                           | { type: "input"; values: Record<string, string | string[]> }; context: unknown; start?: StartContext };

type RegistrationStep =
  | { kind: "input"; screen: { title: string; fields: InputField[] }; context: unknown }
  | { kind: "interaction"; url: string;
      wait: { type: "callback" } | { type: "poll"; retryAfterMs: number };
      context: unknown }
  | { kind: "pending"; retryAfterMs: number; context: unknown }
  | { kind: "completed"; target: string; credentials: Record<string, unknown> }
  | { kind: "failed"; reason: string };

// individual command internal methods:
interface CredentialRegistration {
  beginRegistration(input: Record<string, string>, context: StartContext): Promise<RegistrationStep>;
  completeRegistration(event: RegistrationRequest & { op: "resume" }): Promise<RegistrationStep>;
}
type StartContext = { registrationId: string; state: string; callbackUrl?: string };
```

- Serverが登録ID/stateを推測困難な値として発行し、開始した接続元・対象コマンド・設定と紐付ける。callback状態は使い捨て。次のcallbackが必要ならServerが新しいstateを発行して継続contextに渡す。provider固有検証（PKCEなど）は個別処理側で実施する。
- 登録専用の子プロセスは型付きの1行JSONをstdinで受け、1行JSONをstdoutへ返す。個別の認可状態・TokenはServerの保護された登録状態にだけ保持し、ログ、Host、MCP結果、通常コマンド出力へ流出させない。Serverはexit code／timeout／出力サイズ／schemaを検査し、異常時は秘密を含まないエラーに変換する。現行Runnerのstdout取込みを利用できるが、この内部結果の分離・非露出は未実証。
- callbackのURL・state・接続元と対象commandの照合、処理の二重実行防止、期限、取消は共通側。providerへのHTTPアクセス・認可URL構成・client情報の解決・認可結果取得/検証は個別側。
- `context` は再起動可能な個別処理の途中状態であり、Serverが保管する。UIへは渡さない。登録時に個別コマンドが資格情報を保存・配置することは禁止。複数callbackが必要な場合はServer発行の新しいstate/callback情報を resume.start に保持し、個別contextと混ぜない。
- `target` は個別側が確認した接続対象の識別値。Serverは元の入力および登録定義に対応することを確認し、scopeId・credentialRef・targetKeyのキーを決定する。別接続・別対象への資格情報の流用は禁止。

## 4. Gitea

### 4.1 初期画面・呼出し定義案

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

既存の論理コマンド名とstdinJsonを利用する。内部の登録モードを置換する設計案であり、直接の実装コードパスは禁止。

### 4.2 beginRegistration 内部

```mermaid
sequenceDiagram
    participant S as Superbash
    participant G as Gitea個別コマンド
    participant C as 登録済みclient設定
    S->>G: beginRegistration({url}, {state,callbackUrl,...})
    G->>G: URL・対象インスタンスを検証
    G->>C: 対象インスタンスのOAuth Application設定を参照
    alt 登録済み設定とcallback URIあり
        C-->>G: client ID・許可済みcallback設定
        G->>G: 利用可能scope候補と各機能の対応を整理
        G-->>S: input(権限候補の選択画面定義, context)
    else 設定未登録・callback不一致
        G-->>S: failed(client設定不足)
    end
```

### 4.3 scope選択と認可開始（個別コマンド責務）

本人00:22指摘：Gitea固有の権限候補・選択値の検証・必要権限の決定は個別コマンドの責務。Gitea公式の認可画面は要求scopeを表示し、「承認/キャンセル」のみで個別scope選択を提供しない（[公式実装](https://github.com/go-gitea/gitea/blob/main/templates/user/auth/grant.tmpl#L13-L28)）。scope一覧のカテゴリと意味は[公式仕様](https://docs.gitea.com/development/oauth2-provider/#scopes)。したがってscopeの選択が必要なら、URL入力後に個別処理から入力定義を返し、Superbashの共通画面で選択する。個別コマンドが機能と利用可能scopeの対応、提示候補、選択値の検証を実装する。必要scopeと実機の対応範囲は未検証。Giteaのscopeを省略すると全アクセスになる仕様があるため、省略せず明示して認可URLを組み立てる。org単位で限定するかどうかは別論点であり、OAuthのscopeが特定orgへ限定されるとはみなさない。

```mermaid
sequenceDiagram
    participant S as Superbash
    participant UI as 共通MCP App
    participant U as 利用者
    participant G as Gitea個別コマンド
    S->>UI: scope候補から生成した共通画面HTML
    U->>UI: 利用権限を選択
    UI->>S: register_submit(registrationId,stepId,values)
    S->>G: Runner経由 resume(input,context)
    G->>G: 選択値と対象機能・scopeを照合
    G->>G: 明示scope、state、PKCEで認可URLを生成
    G-->>S: interaction(url,wait=callback,context)
```

Gitea OAuth Applicationの登録およびredirect URIの一致が必要という事実を省略しない。URL入力だけでClient IDを生成できるとはしない。対象インスタンスに対するclient設定の取得経路が無い場合は未登録。個別コマンドが保持する設定知識は資格情報の保存先とは別である。

**その後:** callback受領後、個別コマンドは `/login/oauth/access_token` でcode交換、当該インスタンスの資格情報であることを検証して `completed(target=url,credentials)` を返す。Tokenの手入力は禁止。根拠: [Gitea OAuth2 Provider](https://docs.gitea.com/development/oauth2-provider/)。

## 5. GitHub

### 5.1 初期画面・呼出し定義案

```json
{
  "name": "github",
  "register": {
    "available": true,
    "credentialRef": "github",
    "screen": {"title":"GitHub App 接続","fields":[]},
    "submit": {"command":"github credential register","args":{"stdinJson":true}}
  }
}
```

現行は [github/lib/github.ts](https://github.com/agent-hand/superbash/blob/6d378b94b292487f7e3e12cc8d7a552a47c43ffc/packages/commands/src/github/lib/github.ts) でhostの `gh repo create` / `gh release create` を利用し、認証はhostのghログインに依存。新しい登録コマンドは #46、GitHub APIによる実行利用は #52 で対応する。今回の仕様案ではPAT貼付や利用者側CLI起動を要求しない。

### 5.2 beginRegistration 内部（個別コマンドが権限・対象選択を管理）

```mermaid
sequenceDiagram
    participant S as Superbash
    participant G as GitHub個別コマンド
    participant C as GitHub App設定
    S->>G: beginRegistration({}, context)
    G->>C: 登録済みGitHub Appのslug、client、権限構成、callback設定を参照
    alt 有効な構成あり
        G->>G: repo作成・release作成等と必要権限の対応を確認
        G-->>S: input(利用機能の選択候補, context)
        S->>G: resume(input, 選択機能)
        G->>G: 選択機能がApp権限構成で実現可能か検証
        G->>G: 公式インストールURLを構成
        G-->>S: interaction(url, wait=callback, context)
    else App設定不足
        G-->>S: failed(App設定不足)
    end
```

- GitHub Appの**権限カテゴリはApp登録時にApp所有者が定義**する。GiteaのようなOAuth scope文字列の自由指定とは異なる。個別コマンドが動作に必要な権限と登録済みAppの設定を照合する。選んだ機能がApp権限を実際に縮小するとはみなさない。権限の異なるAppが必要かは検証対象。
- GitHub公式インストール画面で対象のpersonal account／organizationおよびrepoの選択（All repositories または Only select repositories）・Appの要求権限の承認を行う。これはGitHubが提供する画面なので、Superbashで同じ入力画面を作り直さない。
- Superbashの共通画面はGitHub個別コマンドが求める利用機能選択の表示と値の受渡しのみ。実際のアクセス範囲を検証するのは個別コマンド。

根拠: [App移行の公式説明](https://docs.github.com/en/apps/creating-github-apps/about-creating-github-apps/migrating-oauth-apps-to-github-apps)、[App権限設定](https://docs.github.com/en/apps/creating-github-apps/registering-a-github-app/choosing-permissions-for-a-github-app)。

### 5.3 公式認可後の対象確認・登録

```mermaid
sequenceDiagram
    participant G as GitHub個別コマンド
    participant P as GitHub
    participant S as Superbash
    S->>G: resume(setup callback, context)
    G->>G: installation_idを一時保持（まだ信頼しない）
    G-->>S: interaction(ユーザー認可URL, wait=callback)
    S->>G: resume(OAuth callback, context)
    G->>P: code交換・ユーザーToken取得
    G->>P: 当該ユーザーのinstallation・repositories照合
    P-->>G: 確認済み対象・権限
    G-->>S: input(登録対象の確認/必要時選択, context)
    S->>G: resume(input, 選択対象)
    G->>G: 確認済み権限と選択値を照合
    G-->>S: completed(確認済み対象, credentialValues)
```

今回はインストール後に別途ユーザー認可する構成案。setup URL とOAuth callback URLは事前登録が必要。ユーザーTokenで当該installation・repoを検証し、候補外の選択を拒否する。選択した対象を登録レコードへ関連付け、実行時も対象を確認する。GitHub側の付与範囲自体を狭める場合は公式インストール設定を変更する必要があり、共通画面の選択だけでToken権限が変わるとはしない。installation token方式を採る場合はApp鍵・対象repository_ids・permissions・有効期限をGitHub個別で管理・照合する必要があるが、今回のユーザーToken案と自動的に混ぜない。既存repo選択と新規repo作成の権限の関係も未検証。
根拠: [setup URL](https://docs.github.com/en/apps/creating-github-apps/registering-a-github-app/about-the-setup-url)、[ユーザーToken取得](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app)、[installation tokenの権限縮小](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-an-installation-access-token-for-a-github-app)。

## 6. npm

### 6.1 初期画面・呼出し定義案

```json
{
  "name": "npm",
  "register": {
    "available": true,
    "credentialRef": "npm",
    "screen": {"title":"npmjs.com 接続","fields":[]},
    "submit": {"command":"npm credential register","args":{"stdinJson":true}}
  }
}
```

現行 [npm/lib/npm.ts](https://github.com/agent-hand/superbash/blob/6d378b94b292487f7e3e12cc8d7a552a47c43ffc/packages/commands/src/npm/lib/npm.ts) はhostの `npm publish` に依存し、hostのnpmログイン認証を利用する。登録コマンドは #49 の個別実装対象。今回はnpmjs.comの公式registryに限定した検討で、既存の他registry実行仕様を変更しない。

### 6.2 beginRegistration 内部（個別コマンドが権限・取得方式を決定）

```mermaid
sequenceDiagram
    participant S as Superbash
    participant N as npm個別コマンド
    participant P as registry.npmjs.org
    S->>N: beginRegistration({}, context)
    N->>P: POST /-/v1/login
    P-->>N: loginUrl, doneUrl
    N->>N: URLと接続先を検証
    N-->>S: interaction(loginUrl, wait=poll, context)
    Note over S,N: まずHostのWebViewで公式ログイン。認証完了後に個別scope処理へ
```

npmの「scope」はパッケージ名前空間で、GiteaのOAuth権限カテゴリとは別の概念。個別コマンドはそれらの意味と候補を定義する。Superbashは入力項目・選択結果の受渡しだけを担当する。

### 6.3 Webログイン型（現実に利用できる認証経路）

Bantouの認可WebView内の公式画面でログイン・2FAした後、共通Appの状態確認に応じ個別コマンドが `doneUrl` へGETする。202ならretry-afterを反映した `pending`、200ならTokenを安全に受領する。callbackは不要。ログイン完了をServerが検知後、Hostは認可WebViewを閉じ、共通Appが次の個別コマンド由来の入力画面へ自動で移行する。個別コマンドはここで対象package/scopeと必要権限の選択を要求し、選択後の正規取得方式を判定する。短命セッションTokenで足りる場合は対象照合結果・有効期限を共通へ渡し、Granular Tokenが必要なら6.4の前提に従う。既存Webログイン実装は [npm-profile](https://github.com/npm/npm-profile/blob/main/lib/index.js#L55-L127)、[公式案内](https://docs.npmjs.com/accessing-npm-using-2fa/)。

2025年12月以降、`npm login` で発行されるのは2時間のセッションTokenであり、package単位に制限されたGranular Tokenではない（[公式発表](https://blog.github.com/changelog/2025-12-09-npm-classic-tokens-revoked-session-based-auth-and-cli-token-management-now-available/)）。対象package/scope選択はSuperbashでの使用範囲の制御にしかならず、Token自体がその範囲に狭まるとはみなさない。登録成功と2FAが必要な後続publish成功は別。後続publishの公式認証チャレンジとの接合は未実証、2FAの省略・迂回や永続自動publishを約束しない。

### 6.4 Granular Token発行（ログイン後の具体的なシーケンス）

npmの個別コマンドが、必要なpackageまたは`@scope`、読み書き権限、期限などの候補を返す。organization管理権限はpackage publishの権限とは別なので、publish用途に不要なorganization管理権限は要求しない。

#### 事実と設計の区別

- 公式Webログインで受け取るのは短命のsession token（第1段階）。これを一時状態として保持する。Granular Tokenを取得したという扱いにはしない。
- Granular Token発行は公式CLIの `npm token create` と同じ発行APIを使う（第2段階）。[公式CLI実装 token.js](https://github.com/npm/cli/blob/latest/lib/commands/token.js#L146-L231) が示す通り、選択された権限情報に加え **パスワードの再入力が必要**。2FAチャレンジが返る場合は公式の認証フローを実行する。
- パスワード再入力を公式ログイン画面と同じものとして黙って省略しない。**00:38 Sam技術判断：既存の共通登録画面のpassword欄と登録専用 `register_submit` を採用し、別の秘密入力サービスを新設しない。** npm個別コマンドが再認証input stepのpassword欄を返し、共通側はそれを表示する。既存のregister_submit（App→Host/Center→Superbash）にregistrationId/stepIdを付けて送る。通常のモデル呼出し経路からは受け付けない。現行経路で履歴・ログ・非露出が成立することは未実証のため、下記実証条件に合格するまで本番のパスワード受付を許可しない。Tokenの手入力、passwordの永続保存、新規認証サーバーは採用しない。

```mermaid
sequenceDiagram
    participant U as 利用者
    participant UI as 共通App / Bantou Host
    participant S as Superbash
    participant N as npm個別コマンド
    participant P as npm公式registry/WebView
    Note over S,N: 6.2-6.3のWebログイン完了、session token取得済み
    N-->>S: input(package/scope・権限・期限の定義)
    S-->>UI: 共通選択画面HTML
    U->>UI: 対象と権限を選択
    UI->>S: register_submit(registrationId,stepId,values)
    S->>N: resume(input,context)
    N->>N: 選択範囲を検証しToken発行パラメータを組み立て
    N-->>S: input(password型の再認証画面定義, context)
    alt 登録専用経路の秘密非露出試験に合格
        S-->>UI: 共通HTMLのpassword欄を表示
        U->>UI: npmパスワード再入力
        UI->>S: register_submit(registrationId,stepId,values)
        S->>N: 同一登録処理で個別コマンドに引渡し
        N->>P: POST /-/npm/v1/tokens（session認証＋選択内容＋password）
        alt EOTP + authUrl/doneUrl
            P-->>N: 公式2FA認証チャレンジ
            N-->>UI: S経由 interaction(authUrl, wait=poll)
            UI->>P: Host認可WebViewで公式2FA画面を開く
            U->>P: 公式2FAを承認
            N->>P: GET doneUrl（完了照会）
            P-->>N: OTP結果
            Note over UI,S: 完了検知後WebViewを閉じ共通Appへ自動復帰
            N->>P: 同じToken発行リクエストをOTP付きで再送
        end
        alt 発行成功
            P-->>N: Granular Token と発行設定
            N->>N: 選択した対象・権限との一致を確認
            N-->>S: completed(target,credentials)
            S->>S: 共通保管し、一時password・OTP・session状態を破棄
            S-->>UI: 登録完了（Token非表示、手入力なし）
        else 発行失敗・未対応チャレンジ
            N-->>S: failed（秘密のない理由）
            S-->>UI: 未登録
        end
    else 登録専用経路の非露出未実証
        S-->>UI: 未登録（秘密非露出の実証未成立）
    end
```

#### 発行リクエストの具体内容

次は公式CLIソースで実際に使用されているAPI形状に基づいた例。対象・期限は例示であり、未合意の既定値にはしない。

```json
{
  "name": "superbash-project-registration",
  "password": "<再認証時にのみ取得する値>",
  "packages": ["example-package"],
  "packages_and_scopes_permission": "read-write",
  "expires": 30
}
```

- API: `POST https://registry.npmjs.org/-/npm/v1/tokens`。個別npmコマンドが一時session認証を利用し、`packages`/ `scopes`、`packages_and_scopes_permission`、`expires` 等の選択結果をリクエストに設定する。不要な `packages_all`・`orgs`・`bypass_2fa` は勝手に追加しない。Tokenを実際に発行するのはnpm registry。
- [公式CLIの2FA処理](https://github.com/npm/cli/blob/latest/lib/utils/auth.js#L5-L29) は `EOTP` にproviderの `authUrl` と `doneUrl` があればWeb認証結果を取得してOTP付きで同じ要求を実行する。Serverはこの間のpassword等を当該登録に紐付く一時状態で扱い、成功・中断・期限切れのいずれでも破棄する。classic OTPのみ要求する場合は別の承認済み経路が確立しない限り未登録。OTP・password・Tokenはログ・モデル・通常MCPツール結果に出さない。
- 発行結果で選択対象・権限と照合できることを実証する。発行したGranular Tokenだけを共通側のCredentialManagerへ引き渡し、登録完了通知は値を含まない。
- 表示・登録専用入力・WebView制御・一時状態の管理は共通側、どの入力が必要か、権限候補と発行APIの要求・2FA応答・結果検証はnpm個別コマンドの責務。Host/Centerはpassword型の値を画面確認・ツール履歴・通信ログ・モデルへ展開せず登録専用経路で転送する。Serverは登録ID/stepIdの一致、再認証の要求有無を検証し、指定の登録コマンドへstdinで引き渡す。送信後UI入力値を消去し、Serverは再送に必要な期間だけ登録状態内のメモリに保持し、成功・取消・期限切れ・失敗で破棄する。パスワードはCredentialManagerの永続データに含めない。

**公開運用の制約:** npmは2027年2月28日を目標に2FA-bypass Granular Tokenによる直接publishを終了すると[2026年12月14日付で公式発表](https://blog.github.com/changelog/2026-12-14-npm-ending-bypass-2fa-direct-publishing-feb-28-2027-whats-next-ga/)。2FA付き直接publishは継続可能とされる。stage-only Tokenは直接publish不可、staged publish後の2FA承認が必要で、今回の現行publishとは別。Trusted Publishingやstage-onlyへの切替は本Issueの登録仕様を越えるため追加しない。

実際のnpm認可・token発行・直接publish試験は行っていない。登録専用の保護入力・公式2FA・Granular Token受領の一連の実証を終了条件として扱う。自動的で権限限定された永続登録を完成扱いしない。

## 7. 共通管理と実行時受渡し

```mermaid
sequenceDiagram
    participant S as Superbash
    participant CM as CredentialManager
    participant R as 既存Runner
    participant K as 個別コマンド
    S->>S: 接続contextと実行引数から管理キーを確定
    S->>CM: get(scopeId,credentialRef,targetKey)
    alt 登録済み
        CM-->>S: credentialValues
        S->>R: 通常コマンド起動、stdinに資格情報
        R->>K: 実行時利用
    else 未登録
        CM-->>S: NOT_REGISTERED
    end
```

管理キーは `(scopeId, credentialRef, targetKey)`。明示 `X-Superbash-Project` は既存合意の共有キー、指定なしはMCPセッション単位を案とする。個別側は対象の検証・利用を担当し、保存・配置・検索はServerの共通CredentialManagerのみ。必要なコマンドへ安全なstdin経由で資格情報を渡す。

## 8. 確定前の実証条件

以下は既存#88/#89の仕様レビュー・後続テストの合否条件候補。現時点で外部認可の実動や個別実装完了を主張しない。

- [ ] 現行Runnerで3種の合成登録コマンドを論理名から起動し、開始と継続をstdinで指定、stdoutの型付き応答をServer内へだけ保持。直接コード読込みなし。
- [ ] MCP Appで初期画面→公式リンクを開く→認可待ち→完了/失敗の遷移。実Bantou Hostの認可WebView開閉・Server tool/リソースI/F、実WebViewからのcallback到達・npm poll完了で自動復帰が成立する。現在のHost契約との違いも解消し、3providerの公式画面を実際に検証する。
- [ ] URL入力後の個別コマンドからの追加入力定義を共通Appで表示・選択・再送し、個別側で選択肢の検証後に認可URLを発行する。Gitea型callback・GitHub型複数callback・npm型pollingを各合成サービスで通す。別接続/state不一致、重複、期限/取消、不正Token、callback未到達を試験。正しい結果だけ共通保管。
- [ ] 合成passwordで、登録専用register_submitの送信時にHost/Center/Serverの履歴・確認表示・ログ・通常MCP応答・モデルへ混入しないこと、他のstep・接続から使えないこと、終了/取消/期限時の一時状態破棄、永続保存への混入なしを実証。Token・code・途中状態・stderrも通常MCP応答、モデル、ログ、別接続へ露出させない。Appから送る初期入力はTokenなし。
- [ ] 取得結果の保管・別接続分離・対象コマンドへの受渡しを検証。各provider実物の前提（Gitea client設定、GitHub App設定、npm Token実利用条件）も証拠として明記する。

この文書の目的は包括的な登録I/F・画面遷移の仕様を確立すること。provider固有の実装、実認可、公開・本番配備は別途。