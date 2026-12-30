# credential 登録 MCP ツール 詳細仕様書

- 状態: 草案・第 2 版（Sam のレビュー差戻し [PR #86 のコメント](https://github.com/agent-hand/superbash/pull/86#issuecomment-8223141170) の必須 4 点を受けた修正。承認済みでは無い）
- Issue: [#81](https://github.com/agent-hand/superbash/issues/81)（一覧 #80 の項目 2。実装は #47、独立テストは #82）
- 基点: `develop` の `c8b4ac5`（この文書の「現行」は、この commit のコードを読んだ結果）
- この文書は仕様書だけで、コード・テスト・配備の変更を含まない。
- #82 の作業は、この文書を Sam が承認した後だけ行う。

## 0. 記述の区分

各項目に次のどれかを付ける。区分の無い文は説明で、要件では無い。

| 区分 | 意味 | 実装・テストの条件にできるか |
|---|---|---|
| 【合意】 | 本人の会話の原文を Sam が再照合した内容（2.1 の R 番号）。 | できる |
| 【Issue 記録】 | 既存の Issue の本文や引継ぎの記録にはあるが、本人の直接の合意も ADR も確認できていない内容（2.2 の I 番号）。未確定。 | できない |
| 【現行】 | 基点のコードがそうなっている、という事実。確定を意味しない。 | できない |
| 【提案】 | 作成者の案。未承認。 | Sam の承認の後だけ |

## 1. 対象範囲

### 1.1 対象

#81 の本文が挙げる 5 つ。

1. 共通 credential manifest の宣言（5 章の S-01、6.1 の提案）
2. 登録入口（6.2 の提案）
3. 入力検証（5 章の S-02）
4. 専用メソッドへの委譲（5 章の S-03・S-04、6.4 の提案）
5. 結果の公開契約（6.3 の提案）

### 1.2 対象外

- `tools_list` と画面の提供（`register_tool`・画面の resource）。既存の参照事項として 10 章に置くだけで、#81・#82 の終了条件に含めない。`tools_list` は #80 の項目 3 と #83〜#85 で別に管理される。
- MCP Apps の画面の実装（#48）、URL Mode の入力導線（#51）
- 実 Host での確認
- 個別 command の認証の実装（#44 macbuild、#45 Gitea、#46 GitHub、#49 npm）、GitHub API での実行（#52）。個別の provider を足す・合わせる作業は、共通の型の完了条件にしない。
- OAuth の実装（#50）、ファイルの入力の処理
- 製品の運用、正式な公開・配布
- `_meta.ui.visibility` の指定、モデルへ見せる道具の一覧の制御。#81 が「新規要件にしない」としている。この文書は、これらに仕様を付けない。

個別 command の内容を出す時は「例」と書く。

## 2. 根拠

作成者（この文書を書いた担当）は、本人の会話の原文を見ていない。2.1 は、Sam が原文を再照合した結果（上の PR コメント）の引用である。

### 2.1 本人の合意（Sam が会話の原文を再照合した物）

| 番号 | 日時（JST） | 内容（PR コメントの記載） |
|---|---|---|
| R1 | 2026-12-25 21:18 | コマンド側が manifest と、登録・配置・実行の専用メソッドを持つ。共通入口が入力検証・委譲する。 |
| R6 | 2026-12-26 00:59–01:01 | 画面提供の基本 I/F。登録実装を含まない。 |
| R7a | 2026-12-25 23:01 | 接続元の資格情報保管。同一マシンの別接続への流用禁止。 |
| R7b | 2026-12-25 23:29 | 接続時の追加ヘッダーなどで project 名相当を指定したグループ内の共有。 |
| R8 | 2026-12-29 15:33 | 「ADRに残してない内容は…勝手に判断したもの」。 |
| R9 | 2026-12-30 | 仕様、独立テスト、レビュー、#47 の完走。 |

R7a・R7b について、正確な header の名前、値の正規表現、header が無い時の挙動は合意では無い（PR コメントの記載）。これらは【現行】（3.4）と【Issue 記録】（I7）である。

### 2.2 既存の Issue 記録（未確定。本人の合意として扱わない）

| 番号 | 所在 | 記載の内容 | 旧版の番号 |
|---|---|---|---|
| I2 | #43 の本文「12/25 22:43 JST 明示契約」 | manifest 駆動の共通 MCP App。credential manifest が唯一の入力定義。登録フローの順序（接続・command の解決、manifest と設定状態の取得、画面、検証、固定の登録メソッドへ dispatch、状態取得と結果表示）。秘密値をモデル・履歴・ログへ返さない（非露出の契約）。任意の path・任意のメソッドを指定させない。 | R2 |
| I3 | #43 の本文「契約承認ゲート（22:45 JST）」 | 共通型・登録メソッド・状態・エラー・version は GO まで固定しない。型は `schemaVersion` と `inputSchema` で、「現時点の型は案」と書かれている。GO の記録は見つかっていない。型の案は案のまま。 | R3 |
| I4 | #43 の本文「12/25 22:54 JST 合意」、#47 の本文「22:54 JST 責務補正」 | 宣言の方式は `form` と `authorization` の 2 つ。具体型は GO で固定する。#47・#48・#50・#51 は別の責務。 | R4 |
| I5 | #43 の本文「12/25 23:39 JST 先行実装」 | #54 だけ先行可。接続元の識別・共有グループ・実登録・保存・OAuth・manifest の確定は未承認。 | R5 |
| I7 | `docs/handoff-credentials.md` の 12/28 10:46Z の記録 | header の名前 `X-Superbash-Project` と、値の型（1〜64 文字、先頭は英数字、以降は英数字と `.` `_` `-`）。 | R7 の一部 |
| I10 | repo の `AGENTS.md`「合意済みの設計原則（2026-12-25）」 | クレデンシャルの管理・実行時の受渡しは、現行の暫定実装を最終仕様と見なさない。具体的方式は未合意。PR コメントの再照合の対象には挙がっていない。 | R10 |

### 2.3 ADR

repo の中に ADR という名前の文書は無い。R8 により、ADR に無い内容を合意として扱わない。この文書は ADR を根拠にしていない。

## 3. 現行の実装（基点 `c8b4ac5`）

この章は全て【現行】で、仕様の確定では無い。

### 3.1 入力の宣言は 2 か所にある

| | A: toolconfig の `register` | B: commands の `CredentialManifest` |
|---|---|---|
| 所在 | `packages/commands/.manifest/toolconfig.json`（手書き。git で管理。README は manifest を正本としている）。型は `toolconfig.schema.json` と `packages/superbash/src/config.rs` の `RegisterDef` | `packages/commands/src/lib/credentials.ts` の型。値は各 command の source（例: `src/gitea/lib/credential.ts`） |
| 読む側 | Superbash 本体（Rust）。画面の HTML と、送信の検査に使う | command の process の中の `CredentialCore` |
| 形 | `available`（必須）、`unavailable_reason`、`screen { title（必須）, description, fields[] }`（必須）、`submit { command（必須）, args }` | `{ command, version: 1, form?: { fields[] } }` |
| 欄 | `name`（必須）、`label`（必須）、`type`、`required`、`description` | `name`、`type`、`required`、`maxLength` |
| 欄の型 | `text`・`password`（省いた時は `text`） | `text`・`password`・`file`（`file` の入力は `validateInput` が拒否する） |
| `required` を省いた時 | `false` | `true` |
| 値の長さ | 宣言が無い | `maxLength`（省いた時は 4096） |
| 未知の key | `ScreenDef`・`FieldDef`・`SubmitDef` は拒否する | TS の型だけ |
| 外部認可の宣言 | 無い | 無い |

A と B を照合する仕組みは無い。B は A から作られていない。

例（Gitea。個別 command の内容で、共通の仕様では無い）: A の欄は `url`（必須）と `token`（`password`、必須）。B の欄は `token`（`password`）だけ。`url` は B の検証を通らず、葉の command が自分で検査している。

### 3.2 二重管理の図と型

```mermaid
flowchart LR
  subgraph CMD[packages/commands（command の側）]
    A[A: .manifest/toolconfig.json の register]
    B[B: CredentialManifest（TS の source）]
    LEAF[葉の command（submit.command）]
    CORE[CredentialCore.register から provider.register]
  end
  subgraph BODY[Superbash 本体（Rust）]
    RD[RegisterDef（config.rs）]
    PLAN[plan_submit（apps.rs）]
  end
  A -->|読む| RD --> PLAN
  PLAN -->|検査の後、値を stdin へ| LEAF --> CORE
  B -->|validateInput| CORE
  A -.-|照合なし| B
```

A の型（`config.rs`。serde の属性は省いた）:

```rust
pub struct RegisterDef { available: bool, unavailable_reason: Option<String>, screen: ScreenDef, submit: Option<SubmitDef> }
pub struct ScreenDef   { title: String, description: Option<String>, fields: Vec<FieldDef> }
pub struct FieldDef    { name: String, label: String, ty: FieldType /* JSON では type */, required: bool /* 省くと false */, description: Option<String> }
pub enum   FieldType   { Text /* 既定 */, Password }
pub struct SubmitDef   { command: String, args: Map<String, Value> }
```

B の型（`credentials.ts`）:

```ts
interface CredentialManifest { command: string; version: 1; form?: { fields: CredentialField[] } }
interface CredentialField {
  name: string;
  type: 'text' | 'password' | 'file';
  required?: boolean;   // 省いた時は true
  maxLength?: number;   // 省いた時は 4096
}
interface CredentialProvider<I = Record<string, string>> {
  manifest: CredentialManifest;
  status(ctx): Promise<CredentialStatus>;
  register(ctx, input: I): Promise<CredentialStatus>;
  resolve(ctx): Promise<CredentialUse>;
}
```

### 3.3 登録の入口 `register_submit`

入力は `uri`（string、必須）と `values`（object、値は全て string、必須）。`_meta` は `ui.resourceUri` と `ui.visibility: ["app"]` を持つ。

検査の順（`apps.rs` の `plan_submit`）。上から確かめ、最初に合わなかった所で誤りを返す。誤りは `isError` が真の結果で、`structuredContent` は無く、文に入力値は入らない。

| 順 | 条件 | 合わない時の text |
|---|---|---|
| 1 | 引数の key は `uri` と `values` だけ | `register_submit は uri と values だけを受け取る` |
| 2 | `uri` は string | `uri（string）が必要` |
| 3 | `uri` は画面の URI（`ui://superbash/register?command=...`）で、符号化は `register_tool` が作る形 | `画面の URI では無い` |
| 4 | URI の名前で A の宣言を引ける。名前は空白を 1 つに揃えた形と一致する | `登録画面の無い command` |
| 5 | その宣言に `submit` がある | `この画面は送信を宣言していない` |
| 6 | `values` は object | `values（object）が必要` |
| 7 | `values` の key は全て `screen.fields` にある。値は全て string | `values に画面に無い欄がある`、`values の値は string` |
| 8 | `required` が真の欄は、空で無い string がある | `必須の欄が空: <欄の名前>` |
| 9 | `submit.command` は葉の command | `送信先の command が葉では無い` |

検査を通ると、`values` を 1 行の JSON（末尾に改行）にして、`submit.command` の葉の stdin だけへ渡す。argv と env には入れない。固定の引数は `submit.args`。待ち時間は本体の既定（`exec.rs` の `DEFAULT_TIMEOUT`、10 分）。

結果:

| 場合 | `isError` | text | `structuredContent` |
|---|---|---|---|
| 葉の終了 code が 0 で、時間切れで無い | 偽 | `登録した` | `{ ok: true, exit_code: 0, timed_out: false }` |
| 葉の終了 code が 0 以外 | 真 | `登録できなかった` | `{ ok: false, exit_code: <終了 code>, timed_out: false }` |
| 時間切れ | 真 | `登録できなかった（時間切れ）` | `{ ok: false, exit_code: null, timed_out: true }` |
| 葉を起動できない | 真 | `登録の command を起動できない` | 無い |

本体は葉の stdout・stderr を取り込むが、結果には使わない。

### 3.4 接続と scope

- 利用側は HTTP の header `x-superbash-project` で project 名を指定する。本体は request ごとに読み、session には覚えない。`register_submit` と `superbash-command` だけが読む。
- 値が無い時は `missing`、型（`^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$`）に合わない・空・複数ある時は `invalid`、型に合う時は `valid`。
- 本体は葉の process へ env で渡す: `SUPERBASH_PROJECT_STATE`、`SUPERBASH_PROJECT`（`valid` の時の値）、`SUPERBASH_CREDENTIAL_ROOT`（保存の根）。継いだ同名の env は消してから設定する。
- command の側は `connectionFromEnv` と `ProjectScopeResolver` で scope を決める。header が無い時は `scope_unbound`、型に合わない時は `scope_invalid` で拒否し、他の scope へ fallback しない。この時、入口の結果は `ok: false` だけで、理由は返らない。
- 保存先は scope × command ごとの directory（0700）。
- project 名の詐称は防がない（信頼できる環境が前提、とコードの注記にある）。

### 3.5 葉の中で専用メソッドが呼ばれるまで

`CredentialCore.register(conn, command, input)`（`credentials.ts`）の順:

1. command の名前で provider を引く。無い時は `target_not_allowed`。
2. 接続の情報から scope を決める（3.4）。
3. 保存の根・scope・command の directory を作る。
4. provider の manifest（B）で入力を検証する（`validateInput`）。宣言に無い項目、必須の欠落、型 `file`、不明な型、空の文字列、`maxLength` を超える値、改行・NUL を `invalid_input` で拒否する。
5. 型 `password` の欄の値を伏字化の対象に登録する。
6. provider の `register(ctx, input)` を呼ぶ。
7. 返った `CredentialStatus` を伏字化して返す。

`CredentialStatus` は `state`（`unset`・`ready`・`invalid`・`expired`）、`source`、`fields`（欄ごとの `set`・`unset`）、`detail`。error code は `scope_unbound`・`scope_invalid`・`target_not_allowed`・`invalid_input`・`expired`・`not_registered`・`handler_failed`。

葉が stdin の JSON を読んで `CredentialCore.register` を呼ぶまでは、command ごとの実装である。例（Gitea）: 葉 `gitea credential register` は `stdinJson: true` の時、stdin の 1 行の JSON `{ url, token }` を読み、key と `url`・`token` の形を自分で検査し、`{ token }` だけを `CredentialCore.register` へ渡す。成功すると stdout に `{ ok: true, protocol, host, state }` を出して終了 code 0 で終わる。`CredentialProvider` を持つ command は、基点では Gitea だけである。

## 4. 現行と根拠の差

| 番号 | 差 | 比べた相手 |
|---|---|---|
| D1 | 入力の宣言が A と B の 2 か所にあり、照合が無い。内容が一致しない例がある（3.1 の Gitea）。 | 【合意】R1（コマンド側が manifest を持つ）。「唯一の入力定義」という言い方は【Issue 記録】I2 |
| D2 | A と B で、`required` を省いた時の値と、欄の型の集合が違う。 | 同上 |
| D3 | I3 の型の案は `schemaVersion` と `inputSchema`。現行は A も B も欄の並び（`fields`）。 | 【Issue 記録】I3（案のまま） |
| D4 | I4 の方式は `form` と `authorization`。現行は A も B も手入力の欄だけ。 | 【Issue 記録】I4 |
| D5 | I2 の登録フローの最後は「状態取得／結果表示」。現行の結果は成否と終了 code だけ。 | 【Issue 記録】I2 |
| D6 | I2 は「固定登録メソッドへ dispatch」。現行の本体は A の `submit.command` が指す葉を起動する。`CredentialProvider.register` を呼ぶのは葉の process の中。 | 【合意】R1（委譲する）は満たす。「固定」という条件は【Issue 記録】I2 |
| D7 | 本体の入口の検証は A で行う。B での検証は葉の process の中で行う。 | 【合意】R1（共通入口が入力検証する）。A を command の側の manifest と見るかで評価が変わる（6.1） |
| D8 | I2 の登録フローの 2 番目は「manifest／設定状態取得」。現行の道具には、B の manifest と `CredentialStatus` を返す物が無い。 | 【Issue 記録】I2 |

## 5. 確定済みの仕様項目（【合意】だけ）

この章の項目だけが、今の時点で実装とテストの条件にできる。入口の具体的な名前・引数・結果の項目は【合意】に無いので、この表では「共通の登録入口」と書く。具体形は 6 章の【提案】で、承認の後に 7 章の条件になる。

| ID | 仕様 | 根拠 | 入口と入力 | 期待結果 | 異常条件 |
|---|---|---|---|---|---|
| S-01 | 各 command の側が、自分の manifest（入力の宣言）と、登録・配置・実行の専用メソッドを持つ。 | R1 | 入口は無い（構成の条件）。対象は、登録に対応する command | その command の側に、宣言と専用メソッドがある | 宣言または専用メソッドが、共通の側だけにある |
| S-02 | 共通の登録入口は、指定された command の manifest で入力を検証する。 | R1 | 共通の登録入口。入力は、対象の command の指定と入力値 | manifest に合う入力は検証を通る | manifest に合わない入力は検証を通らず、S-03 の委譲をしない |
| S-03 | 共通の登録入口は、検証を通った入力を、その command の側の専用メソッドへ委譲する。 | R1 | S-02 と同じ | 指定された command の専用メソッドが呼ばれる | 指定と違う command の専用メソッドが呼ばれる |
| S-04 | 登録・配置・実行は command の側の専用メソッドが行う。共通の登録入口が行うのは入力検証と委譲である。 | R1 | S-02 と同じ | 配置（保存）は専用メソッドの中で起きる | 共通の登録入口が、配置・実行を自分で行う |
| S-05 | 資格情報は接続元ごとに保管し、同一マシンの別接続へ流用しない。 | R7a | 共通の登録入口と、実行時の参照。入力は、接続元が違う 2 つの接続 | 一方の接続元で登録した資格情報は、その接続元の物として保管される | 別接続から、その資格情報を使える |
| S-06 | 接続時の追加ヘッダーなどで project 名相当を指定し、そのグループの中で資格情報を共有する。 | R7b | S-05 と同じ。入力は、同じ project 名相当を指定した 2 つの接続 | 一方で登録した資格情報を、もう一方から使える | — |

注意:

- S-02 の異常条件（合わない入力を委譲しない）は、R1 の「入力検証・委譲する」からの作成者の読み取りである。
- S-05 と S-06 を合わせた読み（同じ project 名相当を指定した接続が 1 つのグループで、グループの外へは流用しない）は作成者の読み取りである。原文と合うかは 9 章の J4 で確認を求める。
- S-05・S-06 の header の名前、値の型、header が無い・不正な時の挙動は【現行】（3.4）で、条件にしない。
- 実行時の参照は #81 の対象外で、S-05・S-06 のうち #81 に関わるのは登録の側だけである。

## 6. 提案（未承認）

この章は全て【提案】である。Sam の承認までは、実装とテストの条件にしない。どの提案も、現行に道具・認可方式・引数の制約を足さない。

### 6.1 共通の宣言の一元化（旧版の D1・D2・D3、U7）

候補は 1 つ。

| ID | 提案 |
|---|---|
| P-DEC-1 | 入力の欄の宣言の正本を A（command の package の `.manifest/toolconfig.json` にある `register.screen.fields`）の 1 か所にする。型は現行の `RegisterDef`（3.2）をそのまま使い、新しい形式を作らない。 |
| P-DEC-2 | B（`CredentialManifest.form.fields`）を持つ command では、B の欄の名前の集合・型・必須が A と一致する。一致は commands の test で照合する。 |
| P-DEC-3 | `required` は、省いた時の値を当てはめた後で比べる（A は `false`、B は `true`）。省いた時の値そのものは変えない。 |
| P-DEC-4 | 共通の宣言の欄の型は `text` と `password`。B の `file` は共通の宣言に含めない（現行でも入力は拒否している）。 |
| P-DEC-5 | 共通の登録入口の検証は、A による現行の検査（3.3 の 6〜8）とする。B の `validateInput`（3.5 の 4）は、葉の process の中の検査として残す。 |

既存の形式を使う理由:

- A は command の package の中にあり、command の側が持つ manifest である（S-01）。本体が読んでいる宣言は A だけなので、本体の入口が「指定された command の manifest で検証する」（S-02）を満たせるのは A である。
- A には公開済みの schema（`toolconfig.schema.json`）があり、README が manifest を正本としている。
- commands には、手書きの定義を manifest と test で照合する既存の作法がある（citty の定義を `tests/citty.test.js` が manifest と照合している）。P-DEC-2 は同じ作法である。
- I3 の型の案（`schemaVersion`・`inputSchema`）は案のままで、採ると本体と command の両方に JSON Schema の検証を新しく作る事になる。

範囲の区切り:

- 共通の型の完了条件は、P-DEC-2 の照合が合成の command（fixture）で働く事までとする。
- 既存の provider（例: Gitea の A と B の差）を合わせる作業と、provider を持たない command へ provider を足す作業は、個別 command の対応で、共通の型の完了条件にしない。

### 6.2 登録入口の公開 I/F（旧版の U1）

| ID | 提案 |
|---|---|
| P-IF-1 | 登録入口は、現行の `register_submit` の 1 つを流用する。道具を足さない。 |
| P-IF-2 | 入力は現行の `uri` と `values`（3.3）。対象の command は `uri` から決める。 |

流用できる根拠:

- `uri` が指す command の A で検証し（S-02）、その command が A に宣言した葉へ渡す（S-03）。
- 引数は `uri` と `values` だけで、他の key は誤りになる。対象は A の宣言がある command に限られる。

宣言や状態を取得する別の道具は提案しない。それらは I2 にあるだけで、【合意】に無い。

### 6.3 結果の公開契約（旧版の U8）

| ID | 提案 |
|---|---|
| P-RES-1 | 葉を起動した後の結果は、現行の 3 項目 `ok`・`exit_code`・`timed_out` と `isError`（3.3 の結果の表の上 3 行）。 |
| P-RES-2 | 結果に、入力値と、葉の stdout・stderr を入れない（現行）。 |
| P-RES-3 | 葉を起動する前の誤り（3.3 の検査の表）は、`isError` が真で `structuredContent` が無く、葉を起動しない。text の文言は契約にしない。 |

流用できる根拠: R1 が求めるのは入力検証と委譲で、結果の項目は【合意】に無い。現行の 3 項目で、成功・失敗・時間切れを区別できる。

状態（`CredentialStatus`）や error code を結果に入れる形は提案しない。I2 にあるだけで【合意】に無く、入れるには葉の stdout の形を共通に決める変更が要る。

### 6.4 専用メソッドの呼び出し（旧版の U13）

| ID | 提案 |
|---|---|
| P-DLG-1 | 委譲は現行の経路を流用する。A の `submit.command` が指す葉を `submit.args` 付きで起動し、`values` を 1 行の JSON（末尾に改行）で stdin だけへ渡す。argv と env には入れない。 |
| P-DLG-2 | 葉の中の処理（検査・配置・保存）は command の側の専用メソッドの責務で、共通の仕様にしない（S-04）。 |

流用できる根拠: 起動する葉は、command の側が自分の manifest に宣言した物である（S-01・S-03）。

現行との差で、提案しない物: I2 の「固定登録メソッド」に当たる制約（`submit.command` に宣言できる葉を限る事）は足さない。現行の条件は「葉である事」（3.3 の 9）だけである。

### 6.5 現行との差と、必要最小限の変更

| 提案 | 本体（Rust）の変更 | commands（TS）の変更 |
|---|---|---|
| P-DEC-1〜5 | 無い | A と B の照合の test を足す（共通）。既存の provider の合わせ込みは個別 command の対応 |
| P-IF-1・2 | 無い | 無い |
| P-RES-1〜3 | 無い | 無い |
| P-DLG-1・2 | 無い | 無い |

変更は #47 で行う。この PR では行わない。

## 7. 提案を承認した場合のテスト条件

この章は 6 章の【提案】が承認された時だけ有効になる。承認されていない提案に対応する行は条件にしない。全て合成の command（fixture）で確かめられ、実 Host と個別 command は要らない。

「誤りの結果」は、`isError` が真で、`structuredContent` が無く、葉が起動されない事を指す（P-RES-3）。

| ID | 対応 | 入口と入力 | 期待結果 |
|---|---|---|---|
| T-01 | S-02・S-03、P-IF-2、P-DLG-1、P-RES-1 | `register_submit`。`uri` は `submit` のある宣言を持つ command の画面の URI。`values` は A の必須の欄を全て空で無い string で持つ。葉は終了 code 0 で終わる | 葉が 1 回起動される。葉の stdin は `values` の 1 行の JSON。引数は `submit.args`。結果は `isError` が偽で `{ ok: true, exit_code: 0, timed_out: false }` |
| T-02 | S-02、P-DEC-5 | T-01 の `values` に、A に無い欄を足す | 誤りの結果 |
| T-03 | S-02、P-DEC-5 | T-01 の `values` から必須の欄を除く。または空の文字列にする | 誤りの結果 |
| T-04 | S-02、P-DEC-5 | T-01 の `values` の値の 1 つを string で無い物にする | 誤りの結果 |
| T-05 | P-IF-2 | `uri`・`values` 以外の key を足す。または `uri` を string で無い物にする。または `values` を object で無い物にする | 誤りの結果 |
| T-06 | S-03、P-IF-2 | `uri` が画面の URI で無い。または宣言の無い command を指す。または `submit` の無い宣言を指す | 誤りの結果 |
| T-07 | P-RES-1 | T-01 と同じ入力。葉は終了 code n（0 以外）で終わる | `isError` が真で `{ ok: false, exit_code: n, timed_out: false }` |
| T-08 | P-RES-1 | T-01 と同じ入力。葉が待ち時間の内に終わらない | `isError` が真で `{ ok: false, exit_code: null, timed_out: true }`。待ち時間の値は条件にしない |
| T-09 | P-RES-2 | T-01・T-07・T-08 の各場合。葉は stdout・stderr に目印の文字列を出す | 結果のどこにも、`values` の値と目印の文字列が無い |
| T-10 | P-DLG-1 | T-01 と同じ入力 | 葉の argv と env に `values` の値が無い |
| T-11 | S-03、P-DLG-1 | `submit` のある宣言を持つ command が 2 つある。一方の画面の URI で送る | その command の `submit.command` の葉だけが起動される |
| T-12 | P-DEC-2・3・4 | 合成の command の A と B。(a) 欄の名前・型・必須が一致する。(b) 名前・型・必須のどれか 1 つが違う | (a) は照合が通る。(b) は照合が落ちる |

## 8. 既存の Issue の記述との不一致（新しい要件にしない）

次の物は、既存の Issue に記述があるが、【合意】を確認できていない。この文書は仕様にせず、判断も求めない。#47 のタスクの扱いは、既存の Issue の記述との不一致として残る。

| 旧版の番号 | 既存の Issue の記述 | 現行 | この文書の扱い |
|---|---|---|---|
| U3 | #47 の T08（期限）、#43 のタスク 3「期限切れ…を拒否」 | 状態と error code に `expired` はある。期限の条件の値は無い | 仕様にしない |
| U4 | #47 の T12（重複登録） | 例の Gitea は、確認なしで置き換える | 仕様にしない |
| U11 | #47 の T11（入力値・返却・ログ） | B は上限 4096 文字で、改行・NUL を拒否する。A には無い | 文字・長さの制約を足さない。B の検査は現行のまま（P-DEC-5） |
| U12 | #47 の T10（結果の返却） | 本体の既定の待ち時間（10 分） | 値を仕様にしない（T-08） |
| U2・U10 | #81「新規要件にしない」 | `register_submit` の `_meta` に `ui.visibility: ["app"]` がある | 仕様を付けない |
| D5・D8 | I2 の「manifest／設定状態取得」「状態取得／結果表示」 | 状態を返す道具は無い | 提案しない（6.2・6.3） |
| — | I2 の非露出の契約（モデル・履歴・ログ）、任意の path・メソッドの禁止 | 3.3 のとおり | 本人の合意として扱わない。現行の流用の範囲だけを P-IF-2・P-RES-2 に出している |

## 9. Sam に求める判断

旧版の未確定 13 件は、次の 4 件にまとめる。他は 8 章と 11 章で扱いを決めてある。

| 番号 | 求める事 | 決まると進む事 |
|---|---|---|
| J1 | 6.1 の P-DEC-1〜5（宣言の正本を A にし、B を照合する）を承認するか。 | 7 章の T-02〜T-04・T-12、#47 の宣言まわり |
| J2 | 6.2〜6.4 の P-IF・P-RES・P-DLG（現行の入口・結果・委譲の流用）を承認するか。 | 7 章の T-01・T-05〜T-11 |
| J3 | 確認だけ: 共通の宣言に、`authorization` と `file` を今の時点で含める必要があるか。提案は含めない（P-DEC-4、D4）。個別の OAuth・ファイルの処理は #81 に入れない。 | 含める必要が無ければ、6.1 のままで閉じる |
| J4 | 確認だけ: S-05・S-06 の読み（5 章の注意の 2 つ目）が原文と合うか。 | S-05・S-06 を条件に使えるか |

## 10. 参照事項（#81・#82 の終了条件に含めない）

- 【合意】R6: 画面提供の基本 I/F は、登録実装を含まない。
- 【現行】`tools_list` は引数を取らず、A の宣言がある command の `name`・`description`・`available`・`unavailable_reason` を宣言どおり返す。`register_tool` は `command` を受け取り、画面の URI（`ui://superbash/register?command=...`）だけを返す。どちらも project header を読まない。
- `tools_list` は #80 の項目 3 と #83〜#85 で別に管理される。画面は #48。この文書は、これらに条件を付けない。

## 11. 旧版（`79915b8`）の番号との対応

| 旧版 | 第 2 版での扱い |
|---|---|
| R1・R6・R8・R9 | 2.1（PR コメントの記載に合わせた） |
| R2・R3・R4・R5・R10 | 2.2 の I2・I3・I4・I5・I10（【Issue 記録】） |
| R7 | 2.1 の R7a・R7b（【合意】）と、2.2 の I7・3.4（header の名前・型・無い時の挙動は【Issue 記録】と【現行】） |
| U1・U8・U13 | 6.2・6.3・6.4 の提案（J2） |
| U7、D1・D2・D3 | 6.1 の提案（J1） |
| U5・U6 | J3（確認だけ） |
| U9 | S-05・S-06、3.4、J4 |
| U2・U3・U4・U10・U11・U12 | 8 章 |
| N1・A6、7.1 の `tools_list`・`register_tool` | 10 章（終了条件に含めない） |
| N2〜N6、A1〜A5 | 【合意】に当たる物は S-01〜S-04。I2・I4 だけが根拠の物（非露出、任意の path・メソッドの禁止、`form`・`authorization` の区分、状態の表示）は 8 章 |
| 8.5（#47 のタスクとの対応） | 削った。旧版は I2 を【合意】として条件を書いていた。J1・J2 の後に、7 章の T 番号で対応を付け直す |
