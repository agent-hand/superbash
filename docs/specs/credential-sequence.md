# クレデンシャルのシーケンス

対象: [#89](https://github.com/agent-hand/superbash/issues/89)。2026-12-30 23:42 本人指示を反映。**登録の起点は `register_command`。** 現行コードでは同じ役割のツールが `register_tool` という名前で実装されている。ここでは本人指示の名称で設計を記述する。

対象はクレデンシャルの登録と取得・受渡しのみ。接続開始、一般コマンドの実行・結果、OAuth内部手順は含めない。

## 1. 登録シーケンス

```mermaid
sequenceDiagram
    participant A as エージェント
    participant S as Superbash MCP / 共通処理
    participant M as コマンドmanifest
    participant H as MCP Apps Host
    participant UI as 共通MCP App
    participant U as 利用者
    participant CM as CredentialManager

    A->>S: register_command({command})
    S->>M: commandのregister宣言の存在を確認
    M-->>S: register宣言
    Note over S,H: tool定義の ui.resourceUri = ui://superbash/register
    S-->>H: tool result {uri: 動的URI}
    H->>S: resources/read(ui://superbash/register)
    S-->>H: 共通App HTML/JS
    H->>UI: 共通Appをロード、tool resultを配送
    UI->>H: readServerResource({uri: 動的URI})
    H->>S: resources/read(動的URI)
    S->>M: URIのcommandに対応するregister.screenを読む
    M-->>S: title, description, fields, authorization宣言
    S->>S: 共通HTML生成処理で画面HTMLを生成
    S-->>H: resource contents（生成HTML）
    H-->>UI: 生成HTML
    UI->>U: 取得したHTMLを表示（フォーム再生成なし）
    U->>UI: 接続先など初期設定を入力（Token入力欄なし）
    alt OAuth認可
        UI->>S: authorize_start({uri,values: 初期設定})
        S->>S: manifestで初期設定・取得方式を検証
        S-->>UI: 認可画面URL
        Note over UI,S: 共通OAuth取得処理（内部は#88）
        S->>S: 認可結果から資格情報を取得
    else 手入力を許された設定・素材のみ
        UI->>S: register_submit({uri,values})
        Note over UI,S: Token自体の手入力は禁止。取得経路が未定義なら登録しない
    end
    S->>S: 取得した資格情報と接続contextを確認
    alt 資格情報の取得成功
        S->>CM: put(scopeId,credentialRef,targetKey,credentialValues)
        CM->>CM: 共通側が管理キーを確定して保護保管
        CM-->>S: 登録結果
        S-->>UI: 登録成否
    else 取得失敗または取得方式が未定義
        S-->>UI: 未登録／取得失敗
    end
    Note over S,CM: 登録時は個別コマンドのentry・メソッドを呼ばない
    Note over S,CM: 資格情報の登録・配置・保管は共通側のみ
```

### 登録画面の生成I/F（明確化）

- `register_command` は引数 `{command: string}` を受け、登録定義の存在を検証して **結果に動的な画面取得URIだけ**（例: `{uri:"ui://superbash/register?command=gitea"}`）を返す。
- 登録ツール定義の `_meta.ui.resourceUri` は固定 `ui://superbash/register`。Hostは固定URIを `resources/read` して共通App HTML/JSを起動する。
- 共通AppのJSはtool resultの `uri` をそのままSDKの `readServerResource({uri})` でHostへ渡す。Hostが動的URIを `resources/read` する。
- SuperbashはURI中のcommand名を解決し、そのコマンドのmanifestの `register.screen.title`、`description`、`fields[]`（`name`、`label`、`type: text/password`、`required`、`description`）を読み、サーバー側の共通レンダラーでタイトル・入力欄・登録ボタンを含むHTMLを生成する。外部認可方式では共通の認可開始ボタンを生成する（OAuth宣言の具体I/Fは#88）。コマンド独自のHTMLは置かない。
- `resources/read` は生成済みのHTMLを返す。Appは読み取ったHTMLを表示するだけで、manifestを解析してフォームをクライアントのJSで再生成しない。入力値の送信は`register_submit({uri,values})`。

## 具体例：初回画面の入力定義と資格情報の取得定義を分ける

**ユーザーがTokenを手入力する方式は禁止（本人2026-12-30 23:53訂正）。** 画面の入力欄は、接続先URLなど取得処理に必要な初期設定を宣言する。Tokenや認可コードを入力項目にしない。

以下は共通OAuth取得の合成例。特定のprovider（Gitea等）の対応方式はこの例で決定しない。

```json
{
  "name": "example",
  "register": {
    "available": true,
    "credentialRef": "example",
    "targetFields": ["url"],
    "screen": {
      "title": "接続設定",
      "fields": [
        {"name":"url", "label":"接続先URL", "type":"text", "required":true}
      ]
    },
    "authorization": {
      "authorization_endpoint": "https://auth.example.test/authorize",
      "token_endpoint": "https://auth.example.test/token",
      "client": "example",
      "scopes": ["read"]
    }
  }
}
```

- **入力定義:** `register.screen.fields` は初回画面の項目（ここではURL）だけを表す。
- **取得定義:** `register.authorization` は、資格情報をどこからどの方式で取得するかを表す。Tokenの実値・client secret等はmanifestに書かない。
- **登録処理:** `register_command({command:"example"})` が登録用画面URIを返す。SuperbashのHTML生成処理はURL入力欄と認可開始ボタンを生成する。Appは表示だけ。
- 利用者がURLを入力して認可を開始すると `authorize_start({uri, values:{url}})`。URLを初期設定として共通側で検証し、宣言の取得定義で標準OAuthを進める（詳細は#88）。認可結果からTokenを取得した後、**共通側の `CredentialManager.put(scopeId,"example",targetKey,{token})`** へ渡す。個別コマンドを起動して登録しない。
- 登録先は共通側がscopeId・credentialRef・targetKeyで決める。Tokenを利用者へ入力させるfallbackは設けない。OAuth以外のToken取得方式が必要なら、取得方式の宣言と共通処理を明確にした上で別途仕様化する。

### Giteaのように初回入力のURLで認可先が変わる場合

```json
{
  "name": "gitea",
  "register": {
    "available": true,
    "credentialRef": "gitea",
    "targetFields": ["url"],
    "screen": {
      "title": "Gitea接続",
      "fields": [
        {"name":"url","label":"Gitea URL","type":"text","required":true}
      ]
    },
    "authorization": {
      "baseUrlField": "url",
      "authorization_path": "/login/oauth/authorize",
      "token_path": "/login/oauth/access_token",
      "client": "gitea"
    }
  }
}
```

共通側は初回入力の `url` を使い、この同じGiteaインスタンスを基点として認可先・交換先を解決する。動的な実行や個別コマンドの呼出しによってURLを取得するのではなく、上記の宣言を処理する。clientの実値は対象インスタンスに対応する登録済みOAuth Application設定から参照する（Client ID・redirect URIの事前登録が必要）。ユーザーにTokenを手入力させない。URLだけでOAuth ApplicationのClient IDが得られるとはみなさず、設定がない場合にToken入力へ切り替えない。

実際の認可要求・callback・交換は共通OAuth #88。公式根拠: [Gitea OAuth2 Provider](https://docs.gitea.com/development/oauth2-provider/)。

## 2. 実行時の資格情報取得と受渡し

```mermaid
sequenceDiagram
    participant S as Superbash共通処理
    participant M as コマンドmanifest
    participant CM as CredentialManager
    participant K as 個別コマンド

    Note over S: 対象command・実行引数・接続contextは取得済み
    S->>M: commandのcredentialRefとtargetKeyの参照定義を取得
    M-->>S: credentialRef、targetBinding
    S->>S: scopeIdとtargetKeyを確定
    S->>CM: get(scopeId,credentialRef,targetKey)
    alt 登録済み
        CM-->>S: CredentialValues
        S->>K: 既存Runnerで対象entryを起動、stdinにcredentialRefとCredentialValuesを渡す
        Note over K: 受け取るだけ。保存先の選択・検索・配置はしない
    else 未登録
        CM-->>S: NOT_REGISTERED
        Note over S: 別接続・別対象へfallbackしない。登録シーケンスへ
    end
```

## 3. 具体的な共通契約（Samの設計決定）

<table>
<thead><tr><th>項目</th><th>採用する仕様</th></tr></thead>
<tbody>
<tr><td>登録入口</td><td><code>register_command({command:string})</code> で画面取得URIを返す。現行の <code>register_tool</code> 相当。</td></tr>
<tr><td>登録入力</td><td><code>register_submit({uri:string, values:Record&lt;string,string&gt;})</code> は許された入力に限る。Token手入力禁止。OAuthは <code>authorize_start({uri,values})</code> で初期設定を受け付け、取得結果は#88の共通処理から同じ管理入口へ渡す。</td></tr>
<tr><td>宣言</td><td>初期画面の入力定義は <code>register.screen.fields</code>。資格情報の取得方法は別の <code>register.authorization</code> 宣言。実行対象側は参照する <code>credentialRef</code> と、登録時の対象識別値に実行引数を対応させる <code>targetBinding</code> を宣言。コマンド固有の保存処理は持たない。</td></tr>
<tr><td>管理キー</td><td><code>(scopeId, credentialRef, targetKey)</code>。同名資格情報でも別scope・別対象なら別レコード。対象識別値のない資格情報は固定のdefaultキーとする。</td></tr>
<tr><td>scopeId</td><td>接続設定に明示された <code>X-Superbash-Project</code> があればproject単位で共有。指定なしの場合はSuperbash発行のMCPセッションIDで個別に分離し、別セッションへ流用しない。project headerは信頼環境における明示共有キーであり、利用者本人の認証手段ではない。</td></tr>
<tr><td>保管</td><td>Superbashサーバーが所有する共通CredentialManager。既存の共通credential rootを使用し、project単位の情報を永続化、セッション単位の情報は当該セッションに限定する。個別コマンドは保管先に直接アクセスしない。</td></tr>
<tr><td>内部I/F</td><td><code>put(scopeId, credentialRef, targetKey, values)</code> と <code>get(scopeId, credentialRef, targetKey)</code>。管理キーはSuperbashが確定し、モデルや個別コマンドの指定で別scopeを選択させない。</td></tr>
<tr><td>実行時の受渡し</td><td>登録時には個別コマンドを呼ばない。利用時のみ、manifestの対象commandから既存のtool/entryを解決し、Runnerが通常の <code>node wrapper commandName argsJson</code> 呼出しで起動する。共通側が取得した1行JSON <code>{credentialRef, credentials: {…}}</code> を当該コマンドのstdinへ渡す。資格情報取得専用の新しいコマンドメソッドは設けない。資格情報をargv・MCP実行引数に追加せず共通保管先への直接参照もさせない。</td></tr>
</tbody>
</table>

この図はクレデンシャルI/Fの設計であり、コマンドの実装・OAuth内部の追加仕様ではない。本人23:30の訂正に従い、旧仕様書の「コマンド側で資格情報を配置・保存」は採用しない。上表の具体名・管理キー・受渡し形式を #89 のレビュー対象とし、現行実装名との整合を同Issueで整理する。
