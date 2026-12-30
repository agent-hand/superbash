# クレデンシャルのシーケンス

対象: [#89](https://github.com/agent-hand/superbash/issues/89)。2026-12-30 23:56 の本人指摘を反映した設計案。固定I/F名・型はレビュー対象。2026-12-31 00:04 本人訂正：**共通基盤から個別コマンドの実行コードを直接読み込むことは禁止。**旧「宣言だけで登録し、個別コマンドを呼ばない」案は撤回する。

対象は資格情報の取得・登録・実行時の受渡しのみ。**起点は `register_command`（現行名 `register_tool`）。** Tokenは利用者に手入力させない。個別コマンドは資格情報の取得先ごとの知識・処理を持つが、保存・配置はSuperbash共通側の責務とする。

## 1. 初期設定画面と登録フロー

```mermaid
sequenceDiagram
    participant A as エージェント
    participant S as Superbash共通処理
    participant K as 個別コマンド
    participant H as MCP Apps Host
    participant UI as 共通MCP App
    participant U as 利用者
    participant CM as CredentialManager

    A->>S: register_command({command})
    S->>S: manifestのregister宣言を確認（コードの直読みなし）
    S-->>H: tool result {uri: 動的URI}
    H->>S: resources/read(ui://superbash/register)
    S-->>H: 共通App HTML/JS
    H->>UI: 共通Appを起動、tool resultを配送
    UI->>H: readServerResource({uri: 動的URI})
    H->>S: resources/read(動的URI)
    S->>S: manifestのregister.screenから共通HTML生成
    S-->>H: 生成HTML
    H-->>UI: 生成HTML
    UI->>U: 初期設定画面を表示
    U->>UI: 接続先URLなどを入力、登録開始
    UI->>S: register_submit({uri,values})
    S->>S: 初期入力を検証、登録処理を開始
    S->>K: コマンド実行I/Fで beginRegistration(input)
    K->>K: 接続先固有の検査・認可方法の決定
    K-->>S: RegistrationStep
    loop 外部認可等の追加処理が必要な間
        S->>UI: 次の操作（認可画面URLなど）
        UI->>U: 共通操作で認可画面を開く
        U->>H: 外部認可サービスで承認
        H-->>S: 認可戻り値（共通受領経路）
        S->>K: コマンド実行I/Fで completeRegistration(result,context)
        K->>K: 固有のコード交換・結果検証
        K-->>S: RegistrationStep
    end
    alt 資格情報取得成功
        S->>CM: put(scopeId,credentialRef,targetKey,credentialValues)
        CM-->>S: 保存成功
        S-->>UI: 登録完了
    else 取得失敗または保存失敗
        S-->>UI: 登録失敗
    end
```

認可戻り値の受領は論理的な共通経路を示す。ブラウザ・Host・callbackの具体的な経路は #88。個別コマンドにブラウザやHostを直接制御させず、保存先も渡さない。

### 宣言と個別処理の接合案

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
    }
  }
}
```

- `screen` は初期画面のみ。SuperbashがHTMLを生成し、共通MCP AppはそのHTMLを表示する。Tokenや認可コードの手入力欄は作らない。
- manifestに実行コードのファイルパス・モジュール参照は記述しない。Superbashは既存のコマンド実行境界を通じ、対象コマンドへ登録操作を要求する。コードの直接読み込み・import・requireは行わない。具体的な操作の指定・入出力方式はレビュー対象。登録操作はMCPクライアントやモデルから直接呼ぶ公開ツールではない。
- 固有認可先、必要な登録済みOAuth Applicationの情報、サービスごとの処理はhandlerが持つ。共通基盤へGitea専用の処理を追加しない。

### 個別コマンドとの共通I/F案

```ts
type RegistrationStep =
  | { type: "authorize"; url: string; context: unknown }
  | { type: "completed"; credentials: Record<string, unknown> }
  | { type: "failed"; reason: string };

interface CredentialRegistrationHandler {
  beginRegistration(input: Record<string, string>): Promise<RegistrationStep>;
  completeRegistration(result: unknown, context: unknown): Promise<RegistrationStep>;
}
```

- `beginRegistration` は初期設定から資格情報取得処理を開始する。ユーザーの操作が必要なら、その操作内容（例: 認可URL）を共通側に返す。
- Superbashは途中状態を当該登録処理に紐付けて保持し、共通の画面・遷移・結果受領を行う。認可結果・状態の検証と安全な引渡しは #88 にて具体化する。contextや秘密をMCPクライアントへ返さない。
- `completeRegistration` は認可の戻り値および途中状態を受け、固有処理を進め、必要に応じて次の操作、最終資格情報、または失敗を返す。
- 成功した資格情報を実際に保管するのは共通側の `CredentialManager`。handlerは保存先を選ばない。共通側が保管に成功した場合だけ登録完了とする。

### Giteaの具体例

1. Gitea URLを初期設定画面で入力する。
2. SuperbashがGitea handlerの `beginRegistration({url})` を呼ぶ。
3. Gitea handlerが入力されたインスタンスを確認し、当該インスタンスのOAuth Application設定を解決し、Giteaの認可先等を組み立てて `authorize` を返す。Client ID等が未設定なら失敗を返す。URLだけでOAuth Applicationが自動登録されるとは仮定しない。
4. Superbashは共通UI/Hostでその認可画面へ遷移、認可結果を受領する。
5. SuperbashがGitea handlerの `completeRegistration` を呼ぶ。handlerは共通OAuth支援を利用しつつ、当該インスタンス固有の交換・結果処理でTokenを取得し、結果として資格情報を共通側へ返す。
6. Superbashが接続元と対象URLの組み合わせを管理キーとする保護保管を行う。利用者はTokenを入力しない。

公式の認可・交換先の根拠: [Gitea OAuth2 Provider](https://docs.gitea.com/development/oauth2-provider/)。Gitea固有の実装・Client ID取得方法の確定は個別対応の範囲。

## 2. 利用時の資格情報取得と受渡し

```mermaid
sequenceDiagram
    participant S as Superbash共通処理
    participant M as コマンドmanifest
    participant CM as CredentialManager
    participant K as 個別コマンド

    Note over S: 対象command・実行引数・接続contextは取得済み
    S->>M: credentialRefとtargetBindingを取得
    M-->>S: 参照定義
    S->>S: scopeIdとtargetKeyを確定
    S->>CM: get(scopeId,credentialRef,targetKey)
    alt 登録済み
        CM-->>S: CredentialValues
        S->>K: 既存Runnerで対象entryを起動、stdinで資格情報を渡す
        Note over K: 保存先の選択・検索・配置はしない
    else 未登録
        CM-->>S: NOT_REGISTERED
        Note over S: 別接続・別対象にfallbackしない
    end
```

## 3. 共通契約（設計案）

| 項目 | 責務 |
|---|---|
| 登録入口 | `register_command({command})` が動的URIを返し、固定 `ui://superbash/register` で共通Appを起動する |
| 画面 | 共通側がmanifestの初期入力定義よりHTMLを生成。共通Appは受信HTMLを表示 |
| 個別登録I/F | 共通側が既存コマンド実行境界を通じて `beginRegistration` / `completeRegistration` を要求する。コードの直読み禁止 |
| 共通認可 | 画面遷移、認可結果受領、状態管理及び標準処理の支援は共通側。provider固有の判断はhandler |
| 管理キー | `(scopeId, credentialRef, targetKey)` を共通側で決定 |
| scopeId | 明示指定された `X-Superbash-Project` ごとに共有、未指定時はMCPセッション単位に分離 |
| 保管 | 共通CredentialManagerのみ。個別handler・commandが保管先を指定・参照しない |
| 実行時渡し方 | 既存Runnerのentry起動、stdinの1行JSON `{credentialRef,credentials:{…}}`。argvやモデルへの秘密値出力はしない |

ここでは個別コマンドと共通基盤の接合を定義する。製品実装指示ではない。詳細型、エラー、認可callback経路と実装整合は #88・#89 のレビューで確定する。
