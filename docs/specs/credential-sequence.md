# クレデンシャルのシーケンス

対象: [#89 共通資格情報管理と個別コマンドの受渡しI/F](https://github.com/agent-hand/superbash/issues/89)。

**対象は資格情報の取得・登録・管理・受渡しだけ。** 接続開始、MCP初期化、コマンドの処理・実行結果、OAuthの内部手順は含めない。登場する「共通資格情報管理」はSuperbashの論理的な責務を表し、具体クラス・API名、保存形式は本図で決定しない。

## 1. 資格情報の取得・登録

```mermaid
sequenceDiagram
    participant A as エージェント
    participant S as Superbash共通入口
    participant M as 個別コマンドのmanifest
    participant U as 共通登録画面・利用者
    participant C as 共通資格情報管理

    A->>S: 対象コマンドの資格情報登録要求
    S->>M: 必要な資格情報と取得方式を参照
    M-->>S: 宣言
    S->>U: 宣言に基づく資格情報取得画面
    alt 手入力
        U-->>S: 登録入力
    else 外部認可
        Note over U,S: 共通OAuthによる取得（内部シーケンスは #88）
        U-->>S: 共通OAuthで取得した結果
    end
    S->>S: 宣言に基づく入力・取得結果の確認
    S->>C: 接続元／明示project、対象、資格情報
    C->>C: 対象範囲の資格情報を登録・管理
    C-->>S: 登録結果
    S-->>A: 登録成否
```

## 2. 資格情報の取得・個別コマンドへの受渡し

```mermaid
sequenceDiagram
    participant S as Superbash共通処理
    participant M as 個別コマンドのmanifest
    participant C as 共通資格情報管理
    participant K as 個別コマンド

    S->>M: 対象コマンドが必要とする資格情報を参照
    M-->>S: 宣言
    S->>C: 既存接続元／明示project・対象に対応する資格情報を取得
    C->>C: 接続元／共有グループと対象を照合
    alt 対応する資格情報を利用可能
        C-->>S: 対応する資格情報
        S->>K: 必要な資格情報のみ受け渡す
        Note over K: 資格情報の配置・保管・別接続の検索は担当しない
    else 未登録または利用不可
        C-->>S: 利用不可
        Note over S: 必要な場合は図1の登録へ。別接続の資格情報を流用しない
    end
```

## 責務の境界

- 個別コマンド: 必要な資格情報・取得方式をmanifestで宣言し、受け渡された資格情報を利用する。
- Superbash共通側: 宣言の解釈、取得の入口、検証、接続元／明示project単位の管理・配置・取得、個別コマンドへの受渡し。
- 共通OAuthの具体仕様は[#88](https://github.com/agent-hand/superbash/issues/88)。本図のメッセージは論理的な責務の表現であり、具体的なメソッド・データ型・保管先・受渡し形式は#89で確定する。
- 2026-12-30 23:30の本人訂正に従い、資格情報の配置を個別コマンドの責務とする旧記述は採用しない。
