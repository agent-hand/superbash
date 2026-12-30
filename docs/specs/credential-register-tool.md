# credential 登録 MCP ツール 詳細仕様書

- 状態: 草案（Sam のレビュー前。承認済みでは無い）
- Issue: [#81](https://github.com/agent-hand/superbash/issues/81)（一覧 #80 の項目 2。実装は #47、独立テストは #82）
- 基点: `develop` の `c8b4ac5`（この文書の「現行」は、この commit のコードを読んだ結果）
- この文書は仕様書だけで、コード・テスト・配備の変更を含まない。

## 0. 記述の区分

各項目に次のどれかを付ける。区分の無い文は説明で、要件では無い。

| 区分 | 意味 |
|---|---|
| 【合意】 | 2 章の根拠（R 番号）がある内容。実装とテストはこれに従う。 |
| 【現行】 | 基点のコードがそうなっている、という事実。仕様として確定した事を意味しない。 |
| 【未確定】 | 合意の根拠を作成者が確認できていない内容。5 章の U 番号で Sam へ報告する。実装・テストの条件にしない。 |

## 1. 対象範囲（S01）

### 1.1 対象

#81 の本文が挙げる 5 つ。

1. 共通 credential manifest の宣言（6 章）
2. 登録入口（credential 登録 MCP ツールの公開 I/F。7 章）
3. 入力検証（8 章）
4. 専用メソッドへの委譲（8 章）
5. 結果の公開契約（7 章・8 章）

### 1.2 対象外

- MCP Apps の画面の実装（#48）、URL Mode の入力導線（#51）
- 個別 command の認証の実装（#44 macbuild、#45 Gitea、#46 GitHub、#49 npm）、GitHub API での実行（#52）
- OAuth の実装（#50）
- 製品の運用、正式な公開・配布
- `_meta.ui.visibility` の指定、モデルへ見せる道具の一覧の制御（#81 が「新規要件にしない」と明記。U2・U10）

個別 command に固有の宣言（欄の名前、保存の形、接続先など）は、この文書に持ち込まない。例として出す時は「例」と書く。

## 2. 根拠（S01）

「確認の方法」は、作成者（この文書を書いた担当）がどう確かめたかを示す。本人の会話の原文は作成者には見えていない。会話に由来する根拠は、Issue の本文に写された記載、または Sam の照合結果（2026-12-30T13:43Z の sam からの連絡）を経由している。

| 番号 | 日時（JST） | 内容 | 確認の方法 |
|---|---|---|---|
| R1 | 2026-12-25 21:18 | 各 command の側に manifest を置く。登録ツールは、指定されたツールの manifest から受け入れ口の検証だけをして、command の側が提供する専用メソッドへ渡す。何を求めるかと、配置・実行は command の側。 | Sam の照合結果の引用。原文は未確認。 |
| R2 | 2026-12-25 22:42–22:43 | manifest 駆動の共通 MCP App。command の側の credential manifest が唯一の入力定義。HTML の生成は共通 App だけ。登録フローの順序。秘密値をモデル・履歴・ログへ返さない。UI で任意の path・任意のメソッドを指定させない。 | #43 の本文「12/25 22:43 JST 明示契約」を読んだ。Sam の照合結果にも同じ時刻の記載がある。 |
| R3 | 2026-12-25 22:45 | 契約承認ゲート。共通型・登録メソッド・状態・エラー・version は Sam がレビューして承認（GO）するまで固定しない。型は「現時点の型は案」と書かれている。 | #43 の本文「契約承認ゲート（22:45 JST）」を読んだ。GO の記録は作成者は見つけていない。 |
| R4 | 2026-12-25 22:54 | 宣言の方式は手入力 `form` と外部認可 `authorization` の 2 つ。具体型は「サムのレビュー GO で固定する」。#47（登録入口）・#48（共通 App）・#50（認可フロー）・#51（URL Mode）は別の責務。各登録メソッドは利用側の CLI・既存の認証環境に依存しない。 | #43 の本文「12/25 22:54 JST 合意」と #47 の本文「22:54 JST 責務補正」を読んだ。 |
| R5 | 2026-12-25 23:39 | #54 だけ先行可。接続元の識別・共有グループ・実登録・保存・OAuth・manifest の確定は未承認。 | #43 の本文「12/25 23:39 JST 先行実装」を読んだ。 |
| R6 | 2026-12-26 00:59–01:01 | #54 の画面基盤。`tools_list`・`register_tool` を追加する。`register_tool` は画面を取る URI だけを返す。画面の HTML は server が作る。画面基盤に実登録を混ぜない。 | #54 の本文「実装契約（12/26 00:59 本人指示）」を読んだ。Sam の照合結果にも記載がある。 |
| R7 | 2026-12-28 19:46（10:46Z） | 利用側が project 名を運ぶ header `X-Superbash-Project` と、値の型（1〜64 文字、先頭は英数字、以降は英数字と `.` `_` `-`）を最小の契約として採用。 | `docs/handoff-credentials.md` にある sam の返答の記録を読んだ。本人の合意かどうかは作成者は確認していない。 |
| R8 | 2026-12-29 15:33 | Sam の照合結果の記載は「ADR記載なしは独自判断」。 | Sam の照合結果の引用。原文は未確認。 |
| R9 | 2026-12-30 22:08–22:34 | 共通宣言そのものと、個別 command の対応を分ける。#81 の仕様書、#82 の独立テスト、Sam のレビュー、#47 でのテスト完走を求める。 | Sam の照合結果の引用。原文は未確認。#81・#82・#47・#80 の本文とは整合する。 |
| R10 | 2026-12-25 | クレデンシャルの管理・実行時の受渡しは、現行の暫定実装を最終仕様と見なさない。具体的方式は未合意。未合意の仕様を独断で実装しない。 | repo の `AGENTS.md`「合意済みの設計原則（2026-12-25）」を読んだ。 |

ADR: repo の中に ADR という名前の文書は見つかっていない。Sam の連絡でも、既存の担当が「ADR 文書なし」と報告済みとある。この文書は ADR を根拠にしていない。

Issue の本文（#47・#80・#81・#82）だけにある記載は、それだけでは【合意】にしない（#81 の本文の指示）。

## 3. 現行の実装（S01。基点 `c8b4ac5`）

この章は全て【現行】で、仕様の確定では無い。

### 3.1 宣言は 2 か所にある

| | A: toolconfig の `register` | B: commands の `CredentialManifest` |
|---|---|---|
| 所在 | `toolconfig.schema.json` の `register`、`packages/superbash/src/config.rs` の `RegisterDef` | `packages/commands/src/lib/credentials.ts` |
| 読む側 | Superbash 本体（Rust）。画面の HTML と送信の検査に使う | command の process の中の `CredentialCore` |
| 形 | `available`（必須）、`unavailable_reason`、`screen { title（必須）, description, fields[] }`（必須）、`submit { command（必須）, args }` | `{ command, version: 1, form?: { fields[] } }` |
| 欄 | `name`（必須）、`label`（必須）、`type`、`required`、`description` | `name`、`type`、`required`、`maxLength` |
| 欄の型 | `text`・`password`（既定は `text`） | `text`・`password`・`file`（`file` の入力は `validateInput` が拒否する） |
| `required` の既定 | `false` | `true` |
| 外部認可の宣言 | 無い | 無い |

例（Gitea。個別 command の内容なので、共通の仕様では無い）: A の欄は `url` と `token`、B の欄は `token` だけ。

### 3.2 公開している MCP の道具

| 道具 | 入力 | 結果 | project header を読むか |
|---|---|---|---|
| `tools_list` | 無し（引数があれば誤り） | `structuredContent.tools[]` の各要素が `name`・`description`・`available`・`unavailable_reason`。値は A の宣言どおりで、判定はしない。A の宣言がある command だけが出る | 読まない |
| `register_tool` | `command`（string、必須。他の key は誤り） | `structuredContent.uri`（text にも同じ値）だけ。形は `ui://superbash/register?command=<名前を符号化した物>` | 読まない |
| `register_submit` | `uri`（string、必須）、`values`（object、値は string、必須。他の key は誤り） | `structuredContent` は `ok`（boolean）・`exit_code`・`timed_out`（boolean）だけ。text は「登録した」「登録できなかった」「登録できなかった（時間切れ）」。失敗の時は `isError` の結果。command の出力は返さない | 読む |

- `register_tool` の `_meta` は `ui.resourceUri`（と旧い形の `ui/resourceUri`）で共通 App の固定 URI `ui://superbash/register` を指す。
- `register_submit` の `_meta` は `ui.resourceUri` と `ui.visibility: ["app"]` を持つ。
- 既存の `superbash-command` は、この文書の対象では無い。

### 3.3 `register_submit` の検査の順（`apps.rs` の `plan_submit`）

上から順に確かめ、最初に合わなかった所で誤りを返す。誤りの文に入力値は入れない。

1. 引数の key は `uri` と `values` だけ。
2. `uri` は string。
3. `uri` は画面の URI（`ui://superbash/register?command=...`）で、符号化は `register_tool` が作る形だけ。
4. URI の名前で A の宣言を引ける。名前は空白を 1 つに揃えた形と一致する。
5. その宣言に `submit` がある。
6. `values` は object。
7. `values` の key は全て `screen.fields` にある。値は全て string。
8. `required` が真の欄は、空で無い string がある。
9. `submit.command` は葉の command。
10. `values` を 1 行の JSON（末尾に改行）にして、葉の stdin だけへ渡す。argv と env には入れない。固定の引数は `submit.args`。

起動した葉の終了 code が 0 で、時間切れで無い時だけ `ok` が真になる。

### 3.4 接続と scope

- 利用側は HTTP の header `x-superbash-project` で project 名を指定する。本体は request ごとに読み、session には覚えない。
- 値が無い時は `missing`、型に合わない・空・複数ある時は `invalid`、型に合う時は `valid`。
- 本体は葉の process へ env で渡す: `SUPERBASH_PROJECT_STATE`（`missing`・`invalid`・`valid`）、`SUPERBASH_PROJECT`（`valid` の時の値）、`SUPERBASH_CREDENTIAL_ROOT`（保存の根。server が決めた絶対 path）。継いだ同名の env は消してから設定する。
- command の側は `connectionFromEnv` と `ProjectScopeResolver` で scope を決める。header が無い時は `scope_unbound`、型に合わない時は `scope_invalid` で拒否し、他の scope へ fallback しない。
- project 名の詐称は防がない（信頼できる環境が前提、とコードの注記にある）。

### 3.5 command の側の共通契約（`credentials.ts`）

- `CredentialProvider` は `manifest`・`status(ctx)`・`register(ctx, input)`・`resolve(ctx)` を持つ。
- `CredentialStatus` は `state`（`unset`・`ready`・`invalid`・`expired`）、`source`（`registered`・`none`）、`fields`（欄ごとの `set`・`unset`。値は返さない）、`detail`。
- error code は `scope_unbound`・`scope_invalid`・`target_not_allowed`・`invalid_input`・`expired`・`not_registered`・`handler_failed`。
- `validateInput` は、宣言に無い項目、必須の欠落、型 `file`、不明な型、空の文字列、長すぎる値（既定の上限は 4096 文字）、改行・NUL を `invalid_input` で拒否する。message に値は入れない。
- 保存先は scope × command ごとの directory（0700）。

## 4. 現行と合意の差（S01）

| 番号 | 差 | 関係する根拠 |
|---|---|---|
| D1 | 入力の宣言が A と B の 2 か所にあり、内容が一致しない場合がある（3.1 の例）。合意は「command の側の credential manifest が唯一の入力定義」。 | R2 |
| D2 | A と B で `required` の既定と欄の型の集合が違う。 | R2 |
| D3 | #43 の 22:45 の型の案は `schemaVersion` と `inputSchema`（JSON Schema）。現行の B は `version: 1` と `form.fields`。どちらについても Sam の GO の記録を作成者は見つけていない。 | R3 |
| D4 | 合意の方式は `form` と `authorization` の 2 つ。現行は `form` だけ（#80 の項目 2 にも同じ記載）。 | R4 |
| D5 | 合意の登録フローの最後は「状態取得／結果表示」。現行の `register_submit` の結果は成否と終了 code だけで、`CredentialStatus` も error code も返さない。 | R2 |
| D6 | 合意は「登録対象の固定登録メソッドへ dispatch」。現行の本体は A の `submit.command` が指す葉の command を起動するだけで、`CredentialProvider.register` を呼ぶのは command の process の中。本体が呼ぶ相手は宣言された任意の葉で、登録メソッドに固定されていない。 | R1・R2 |
| D7 | 現行の本体は、送信の前に B の宣言での検証をしない（A の `screen.fields` で検査する）。B での検証は command の process の中で行う。 | R1 |
| D8 | 合意の登録フローの 2 番目は「manifest／設定状態取得」。現行の登録の道具（3.2 の 3 つ）には、B の manifest と `CredentialStatus` を利用側へ返す物が無い。`tools_list` は A の `available` を宣言どおり返すだけで、状態の判定はしない。 | R2 |

## 5. 未確定事項（S01。Sam へ報告する）

ここに挙げた物は、この文書では決めない。6 章以降で触れる時は【未確定】と U 番号を付ける。

| 番号 | 未確定の内容 | 現行（参考） | 影響する #47 のタスク |
|---|---|---|---|
| U1 | 登録入口の道具の正確な名前と、入口が 1 つの道具か（状態取得・schema 取得を別の道具にするか）。 | `register_submit` | T02〜T04・T10 |
| U2 | `_meta.ui.visibility` の指定。#81 により要件にしない。 | `["app"]` を付けている | — |
| U3 | 期限の条件（何に期限を付けるか、値、期限切れの時の結果）。 | 状態と error code に `expired` はあるが、条件の値は無い | T08 |
| U4 | 重複登録（同じ対象へ 2 回目の登録）の時の結果。 | 例の Gitea は確認なしで置き換える | T12 |
| U5 | `authorization` の宣言の具体型と、認可結果を登録入口へ渡す形。 | 宣言が無い | T05・T13 |
| U6 | 型 `file` の入力の運び方。 | 拒否する | T05・T13 |
| U7 | 宣言の正本（A と B のどちらか、または統合した形）と、具体型（`version`・`form.fields` か、`schemaVersion`・`inputSchema` か）。 | 3.1 | T01〜T03・T05 |
| U8 | 結果の返却契約（状態を返すか、error code を公開するか、その集合）。 | `ok`・`exit_code`・`timed_out` | T10 |
| U9 | 接続元の範囲（「別接続への誤登録」の定義）。project header は R7 で採用の記録があるが、R5 では接続元の識別・共有グループは未承認。header が無い・不正な時の登録入口の結果も含む。 | header が無い時は command が `scope_unbound` で失敗し、入口の結果は `ok: false` だけ（理由は返らない） | T06 |
| U10 | モデルへ見せる道具の一覧の制御。#81 により要件にしない。 | — | — |
| U11 | 入力値・返却・ログの扱いのうち、合意（秘密値をモデル・履歴・ログへ返さない）より細かい条件（長さの上限、禁止する文字など）。 | B は上限 4096 文字、改行・NUL を拒否。A には無い | T11 |
| U12 | 登録の待ち時間の上限。 | 本体の既定の timeout を使う | T10 |
| U13 | 本体から対象の固定登録メソッドを呼ぶ具体的な経路と、秘密値を渡す形。R2 は「登録メソッドの引数・戻り値・エラー、秘密とファイルの安全な受渡しを親が最初に固定」としており、固定（GO）の記録を作成者は見つけていない。 | A の `submit.command` が指す葉の process を起動し、値を 1 行の JSON で stdin だけへ渡す（D6） | T09 |

## 6. 共通 credential manifest の宣言（S02）

### 6.1 位置づけ

- 【合意】command の側の credential manifest が、登録の入力の唯一の定義である（R1・R2）。
- 【合意】manifest は、選択された command の module が共通の型で提供する。command ごとに別の schema 形式や、任意の実行メソッド名を作らない（R2）。
- 【合意】manifest が示す物は、必要な項目・型・必須・説明・secret 入力・ファイル等の受入型と検証 schema、および状態取得・登録メソッドの契約（R2）。
- 【合意】manifest は宣言だけで、HTML・画面テンプレート・UI 部品を持たない（R2）。
- 【合意】manifest に秘密の実値を入れない（R4）。
- 【合意】何を求めるかと、配置・実行は command の側が決める。本体と共通 App は、配置先や認証方式を独自に判断・二重実装しない（R1・R2）。
- 【合意】`.superbash.json` は接続側の toolset 選択の定義で、credential manifest・配置処理・秘密値の写しを要求しない（R2）。
- 【合意】宣言の方式は、手入力の `form` と外部認可の `authorization` の 2 つ（R4）。
- 【未確定】2 つの方式の具体型（項目名・判別の方法・version の表し方）。R3・R4 は「Sam のレビュー GO で固定する」としており、GO の記録を作成者は見つけていない（U5・U7）。

### 6.2 宣言が表す意味

項目の「意味」は【合意】（R2）。「具体的な名前と形」は全て【未確定】（U7）で、右の列は現行の B（`credentials.ts`）での表し方を参考として示す。

| 意味 | 根拠 | 現行の B（参考。【現行】） |
|---|---|---|
| どの command の宣言か | R2 | `command`（string） |
| 宣言の版 | R2（「バージョン」を固定する、とある） | `version`（値は `1` だけ） |
| 方式（`form` か `authorization` か） | R4 | `form` があるか無いか。`authorization` は表せない（D4） |
| 入力の項目の並び | R2 | `form.fields`（配列） |
| 項目の名前 | R2 | `fields[].name` |
| 項目の型 | R2 | `fields[].type`（`text`・`password`・`file`） |
| 項目が必須か | R2 | `fields[].required`（省いた時は `true`） |
| 項目の説明 | R2 | 無い（A の `screen.fields[].label`・`description` にある。D1） |
| secret 入力か | R2 | `type` が `password` の時 |
| ファイルの受入 | R2 | `type` に `file` はあるが、入力は拒否する（U6） |
| 検証 schema | R2 | `fields[].maxLength`（省いた時は 4096）と、共通の `validateInput`（3.5） |

### 6.3 現行の型 B の正確な意味（【現行】）

U7 で B がそのまま承認された場合に、実装者とテスト担当が同じ解釈になるよう、現行の意味を書く。承認されるまでは仕様では無い。

```ts
interface CredentialManifest {
  command: string;
  version: 1;
  form?: { fields: CredentialField[] };
}
interface CredentialField {
  name: string;
  type: 'text' | 'password' | 'file';
  required?: boolean;   // 省いた時は true
  maxLength?: number;   // 省いた時は 4096
}
```

- `form` を省いた宣言は、入力の項目を持たない。
- 入力は「項目の名前 → string」の対応。`validateInput` は次を `invalid_input` で拒否し、message に値を入れない: 宣言に無い項目、必須の項目の欠落、型 `file` の項目、不明な型、空の文字列、`maxLength` を超える値、改行・NUL を含む値。
- 型 `password` の項目の値は、登録の処理の間、伏字化の対象に登録される。
- 状態は `CredentialStatus`（3.5）。項目ごとの `set`・`unset` は返すが、値は返さない。

### 6.4 共通の宣言に入れない物

- 【合意】個別 command に固有の内容（項目の実際の名前、保存の形、接続先、認証の方法）は、その command の manifest の値として書く物で、共通の型には入れない（R1・R9）。
- 【合意】画面の部品・HTML（R2）。
- 【合意】秘密の実値、client の秘密（R4）。
- 【合意】任意の path・任意のメソッド名を利用側に指定させる項目（R2）。

### 6.5 実装者・テスト担当への注意

- 6.1 と 6.4 の【合意】は、実装とテストの条件にできる。
- 宣言の具体形（どの JSON・どの型を受理し、どれを拒否するか）は U7 が確定するまで条件にできない。#82 の Q03（共通 manifest 宣言のテスト）は、U7 の確定が前提になる。
- `authorization` の宣言は U5、型 `file` の入力は U6 が確定するまで条件にできない。
- A（toolconfig の `register`）と B のどちらを正本にするかは U7 に含む。この文書は、どちらかを正本と決めていない。

## 7. credential 登録 MCP ツールの公開 I/F（S03）

### 7.1 道具の構成と名前

- 【合意】登録ツールは、指定された対象の manifest から受け入れ口の検証だけをして、command の側が提供する専用メソッドへ渡す（R1）。
- 【合意】`tools_list` と `register_tool` という名前の道具がある。`register_tool` は command の名前を受け取り、画面を取る URI だけを返す。`register_tool` 自体は登録・保存・認証をしない（R6）。
- 【合意】画面の基盤（`tools_list`・`register_tool`・画面の resource）に実登録を混ぜない（R6）。
- 【現行】入力値を受けて登録を行う入口は `register_submit` という 1 つの道具（3.2）。
- 【未確定】登録を行う入口の正確な名前。入口を 1 つの道具にするか、schema の取得・状態の取得を別の道具にするか（U1）。
- 【未確定】`_meta.ui.visibility` は要件にしない（U2）。モデルへ見せる道具の一覧の制御も要件にしない（U10）。

### 7.2 入力

- 【合意】登録の対象は、許可された接続・command から解決した物に限る。利用側に任意の path・任意のメソッドを指定させない（R2）。
- 【合意】入力の項目は、対象の command の manifest が定める物だけ（R1・R2）。
- 【合意】秘密値をモデル・履歴・ログへ返さない（R2）。
- 【現行】`register_submit` の入力（3.2・3.3）:

| 引数 | 型 | 必須 | 意味 |
|---|---|---|---|
| `uri` | string | 必須 | `register_tool` が返した画面の URI。対象の command をここから決める |
| `values` | object（値は全て string） | 必須 | 画面の欄の名前 → 値 |

  他の key は誤り。
- 【未確定】対象の指し方（画面の URI か、command の名前か）は U1 に含む。
- 【未確定】`authorization` の認可結果を入口へ渡す形（U5）、型 `file` の値の運び方（U6）、値の細かい条件（U11）。

### 7.3 結果

- 【合意】登録フローの最後は、状態の取得と結果の表示（R2）。
- 【合意】結果に秘密値を入れない（R2）。
- 【現行】`register_submit` の結果（3.2）:

| 場合 | `isError` | text | `structuredContent` |
|---|---|---|---|
| 葉の終了 code が 0 で、時間切れで無い | 偽 | `登録した` | `{ ok: true, exit_code: 0, timed_out: false }` |
| 葉の終了 code が 0 以外 | 真 | `登録できなかった` | `{ ok: false, exit_code: <終了 code>, timed_out: false }` |
| 時間切れ | 真 | `登録できなかった（時間切れ）` | `{ ok: false, exit_code: null, timed_out: true }` |

  葉の command の stdout・stderr は結果に入れない。`CredentialStatus` と command の側の error code（3.5）は結果に出ない（D5）。
- 【未確定】結果の返却契約（状態を返すか、失敗の理由を返すか、その項目）（U8）。待ち時間の上限（U12）。

### 7.4 エラー

- 【合意】manifest の検証に合わない入力は、専用メソッドへ渡さない（R1・R2）。
- 【合意】許可されていない対象への登録は受け付けない（R2）。
- 【合意】エラーに秘密値を入れない（R2）。
- 【現行】`register_submit` が葉を起動する前に返す誤り（3.3 の順。全て `isError` が真の結果で、`structuredContent` は無い。文に入力値は入らない）:

| 順 | 条件 | text |
|---|---|---|
| 1 | `uri`・`values` 以外の key がある | `register_submit は uri と values だけを受け取る` |
| 2 | `uri` が string で無い・無い | `uri（string）が必要` |
| 3 | `uri` が画面の URI で無い | `画面の URI では無い` |
| 4 | URI の名前で登録の宣言を引けない・名前が揃えた形と違う | `登録画面の無い command` |
| 5 | 宣言に `submit` が無い | `この画面は送信を宣言していない` |
| 6 | `values` が object で無い・無い | `values（object）が必要` |
| 7 | `values` に宣言に無い欄がある | `values に画面に無い欄がある` |
| 7 | `values` の値に string で無い物がある | `values の値は string` |
| 8 | 必須の欄が無い・空 | `必須の欄が空: <欄の名前>` |
| 9 | `submit.command` が葉で無い | `送信先の command が葉では無い` |

- 【現行】葉を起動できなかった時は `isError` が真で、text は `登録の command を起動できない`。
- 【現行】command の側の拒否（`scope_unbound`・`scope_invalid`・`invalid_input` など。3.5）は、葉の終了 code が 0 以外になるだけで、入口の結果では区別できない（7.3 の 2 行目）。
- 【現行】定義の無い道具の名前は、MCP の protocol の誤り（invalid params）になる。
- 【未確定】公開する誤りの集合と表し方（code を持つか、text の文言を契約にするか）（U8）。上の表の文言は現行の値で、契約として確定していない。
- 【未確定】期限切れの時の結果（U3）、重複登録の時の結果（U4）、接続元が合わない・project header が無い・不正な時の結果（U9）。

### 7.5 実装者・テスト担当への注意

- 7.1〜7.4 の【合意】は、実装とテストの条件にできる。
- 道具の名前・引数・結果の項目・誤りの文言を条件にするテスト（#82 の Q04）は、U1 と U8 の確定が前提になる。
- 期限（#47 の T08）は U3、重複（T12）は U4、接続元（T06）は U9 が確定するまで条件にできない。#47 の本文も「未確定なら完了扱いしない」としている。

## 8. 登録の手順と責務の境界（S04）

### 8.1 責務の境界

| 担当 | 責務 | 区分・根拠 |
|---|---|---|
| 共通（Superbash 本体の登録入口） | 許可された接続・command から登録の対象を解決する | 【合意】R2 |
| 共通 | 対象の command の manifest で、入力の受入を検証する | 【合意】R1・R2 |
| 共通 | 検証を通った入力を、対象の command の固定の登録メソッドへ渡す | 【合意】R1・R2 |
| 共通 | 状態を取得し、結果を返す | 【合意】R2（返す項目は【未確定】U8） |
| command の側 | 何を求めるか（manifest の中身）を決める | 【合意】R1・R2 |
| command の側 | 受け取った入力の検証・配置・実行での利用 | 【合意】R1・R2 |
| command の側 | 状態の取得 | 【合意】R2 |

- 【合意】共通の側は、配置先や認証方式を独自に判断しない。command の側の処理を二重に実装しない（R2）。
- 【合意】共通の側は、command の名前・provider に固有の分岐を持たない。command を足しても、共通の側を変えない（R2 の受入の条件）。
- 【合意】登録入口は HTML を作らない。画面は共通 App（#48）の責務（R2・R4）。
- 【合意】OAuth の開始・callback・code の交換は #50 の責務で、登録入口は行わない（R4）。
- 【合意】各登録メソッドは、利用側の CLI・既存の認証環境に依存しない（R4）。

### 8.2 処理順

【合意】登録フローの順序（R2。#43 の本文「12/25 22:43 JST 明示契約」の記載の順）。

| 順 | 手順 | 担当 | この文書での扱い |
|---|---|---|---|
| F1 | 許可された接続・command を解決する | 共通 | 対象。接続元の範囲は【未確定】U9 |
| F2 | manifest と設定状態を取得する | 共通（中身は command の側が提供） | 対象。取得の入口は【未確定】U1、宣言の形は【未確定】U7 |
| F3 | 共通 MCP App が入力画面を作る | 共通 App | 対象外（#48） |
| F4 | manifest で入力を検証する | 共通 | 対象。検証の具体条件は【未確定】U5・U6・U7・U11 |
| F5 | 登録対象の固定の登録メソッドへ渡す | 共通 | 対象。渡す経路は【未確定】U13 |
| F6 | command の側が検証・配置・実行での利用をする | command の側 | 対象外（個別 command の実装） |
| F7 | 状態を取得し、結果を表示する | 共通（状態は command の側が提供） | 対象。返す項目は【未確定】U8 |

- 【合意】F4 に合わない入力は F5 へ進めない（R1・R2）。
- 【合意】F1 で解決できない対象・許可されていない対象は、F2 以降へ進めない（R2）。
- 【合意】F1〜F7 のどこでも、秘密値をモデル・履歴・ログへ返さない（R2）。
- 【未確定】期限の確認をどの手順で行うか（U3）。重複登録の確認をどの手順で行うか（U4）。
- 【未確定】F2 の「設定状態取得」と F7 の「状態取得」を、登録入口の同じ道具が行うか、別の道具が行うか（U1）。

### 8.3 現行の手順（【現行】）

本体の側は 3.3 の 1〜10。その後、起動された葉の command の process の中で `CredentialCore.register`（`credentials.ts`）が呼ばれた時の順は次のとおり。

1. command の名前で provider を引く。無い時は `target_not_allowed`。
2. 接続の情報から scope を決める（3.4）。決められない時は `scope_unbound`・`scope_invalid`。
3. 保存の根・scope・command の directory を作る。
4. provider の manifest（B）で入力を検証する（`validateInput`。3.5）。合わない時は `invalid_input`。
5. 型 `password` の欄の値を伏字化の対象に登録する。
6. provider の `register(ctx, input)` を呼ぶ。
7. 返った `CredentialStatus` を伏字化して返す。

- 1〜7 で起きた誤りは、message を伏字化した `CredentialError` として投げ直す。`CredentialError` で無い誤りは `handler_failed` になり、元の誤りは付けない。
- directory を作る（3）のは、入力の検証（4）より前。
- 7 の `CredentialStatus` と誤りの code は、本体の `register_submit` の結果には出ない（7.3・D5）。
- 葉の command が stdin の JSON を読んで `CredentialCore.register` を呼ぶまでの経路は、command ごとの実装で、共通の仕様では無い。

### 8.4 現行の手順と合意の処理順の対応

| 合意 | 現行 | 差 |
|---|---|---|
| F1 | 本体: 3.3 の 3〜5（URI の名前で A の宣言を引く）。command の側: 8.3 の 1・2 | 対象の解決が本体（A）と command の側（provider の表）の 2 か所にある。D1 |
| F2 | 登録の道具には無い | D8 |
| F4 | 本体: 3.3 の 6〜8（A の `screen.fields` で検査）。command の側: 8.3 の 4（B で検証） | D7 |
| F5 | 本体: 3.3 の 9・10（A の `submit.command` の葉を起動） | D6 |
| F7 | 本体: `ok`・`exit_code`・`timed_out` を返す | D5 |

### 8.5 #47 のタスクとの対応

「条件にできる事」は【合意】だけを挙げる。「確定が要る事」が残るタスクは、その U 番号が確定するまで、実装とテストの条件を決められない。

| #47 | 手順 | 条件にできる事（【合意】） | 確定が要る事（【未確定】） |
|---|---|---|---|
| T02 対象の解決 | F1 | 許可された command だけを解決し、それ以外を拒否する（R2） | 対象の指し方 U1、宣言の正本 U7 |
| T03 schema の取得 | F2 | 対象の command の manifest の宣言どおりに返す。別の command の宣言を返さない（R2） | 取得の入口 U1、宣言の形 U7 |
| T04 状態の取得 | F2・F7 | 状態は command の側の状態取得から得る。本体が独自に判定しない（R2） | 取得の入口 U1、返す項目 U8 |
| T05 入力の検証 | F4 | manifest に合わない入力を、登録メソッドを呼ぶ前に拒否する（R1・R2） | 宣言の形 U7、`authorization` U5、`file` U6、細かい条件 U11 |
| T06 接続元の照合 | F1 | — | 接続元の範囲 U9 |
| T07 対象の照合 | F1・F5 | 選択された対象と違う対象・許可されていない対象へ渡さない（R2） | 対象の指し方 U1 |
| T08 期限 | — | — | U3（#47 も「未確定なら完了扱いしない」） |
| T09 委譲 | F5 | 選択された対象の固定の登録メソッドだけを呼ぶ。共通の側に command 固有の処理を足さない（R1・R2） | 呼ぶ経路と秘密値を渡す形 U13 |
| T10 結果の返却 | F7 | 結果に秘密値を入れない（R2） | 返す項目 U8、待ち時間 U12、入口の名前 U1 |
| T11 入力値・返却・ログ | F1〜F7 | 秘密値をモデル・履歴・ログへ返さない（R2） | 細かい条件 U11 |
| T12 重複登録 | — | — | U4（#47 も「未確定なら完了扱いしない」） |
| T13 異なる入力形式 | F1〜F7 | 異なる command と追加の合成 command で、共通の側を変えずに同じ入口から対象の登録メソッドだけが呼ばれる（R2 の受入の条件） | 入力形式の具体（`authorization` U5、`file` U6） |

T01 は根拠の照合（この文書の 1〜5 章が入力になる）。T14〜T16 は試験と提出で、この文書は条件を定めない。

### 8.6 実装者・テスト担当への注意

- 8.1 と 8.2 の【合意】は、実装とテストの条件にできる。
- 8.3 は現行の事実で、この順を契約として確定していない。現行の順を条件にするテストは、U7・U8・U13 の確定が前提になる。
- 8.4 の差（D1・D5〜D8）を、現行と合意のどちらへ寄せるかは、この文書では決めていない。

## 9. 合意済みの正常系・異常系と未確定事項（S05）

### 9.1 合意済みの正常系

全て【合意】。「形は未確定」の列にある U 番号が確定するまで、具体的な名前・項目・値はテストの条件にできない。

| 番号 | 内容 | 根拠 | 形は未確定 |
|---|---|---|---|
| N1 | `tools_list` と `register_tool` がある。`register_tool` は command の名前を受け取り、画面を取る URI だけを返す。登録・保存・認証はしない。 | R6 | — |
| N2 | 許可された command を対象に、その command の manifest に合う入力を登録入口へ渡すと、対象の command の固定の登録メソッドへ渡る。 | R1・R2 | U1・U7・U13 |
| N3 | 登録フローの最後に、状態を取得し、結果を表示する。状態は command の側が提供する。 | R2 | U1・U8 |
| N4 | 入力の項目は、対象の command の manifest の宣言どおりになる。本体と共通 App は、項目を重ねて定義しない。 | R1・R2 | U7 |
| N5 | 異なる既存の command 2 種以上と、追加の合成 command で、共通の側を変えずに、同じ登録入口から当該 command の登録メソッドだけが呼ばれる。 | R2（受入の条件） | U1・U5・U6・U7・U13 |
| N6 | 宣言の方式は `form` と `authorization` の 2 つ。 | R4 | U5・U7 |

### 9.2 合意済みの異常系

全て【合意】。拒否した時の結果の表し方（code・文言・項目）は【未確定】（U8）。

| 番号 | 内容 | 根拠 |
|---|---|---|
| A1 | manifest の検証に合わない入力は、登録メソッドへ渡さない。 | R1・R2 |
| A2 | 許可されていない対象への登録は受け付けない。選択された対象と違う command の登録メソッドは呼ばない。 | R2 |
| A3 | 利用側に、任意の path・任意のメソッドを指定させない。 | R2 |
| A4 | 正常・異常のどの結果にも、秘密値をモデル・履歴・ログへ返さない。 | R2 |
| A5 | manifest に秘密の実値を入れない。 | R4 |
| A6 | 画面の基盤（`tools_list`・`register_tool`・画面の resource）は実登録をしない。 | R6 |

#43 の本文のタスク 3 には「不正 target／入力／期限切れ／不正接続・別ツールセットを拒否」とある。このうち期限切れ（U3）と不正接続・別ツールセット（U9）は、条件と期待結果について合意の根拠を作成者が確認できていないので、この表に入れていない。

### 9.3 未確定事項

一覧は 5 章の U1〜U13。この文書はどれも決めていない。Sam の判断が要る物を、#47・#82 への影響の大きい順に並べる。

| 順 | U 番号 | 決まらないと進められない事 |
|---|---|---|
| 1 | U7 | 宣言の正本と具体型。#82 の Q03、#47 の T02・T03・T05 の条件を書けない。 |
| 2 | U1・U8 | 登録入口の名前・構成と、結果・誤りの返却契約。#82 の Q04、#47 の T03・T04・T10 の条件を書けない。 |
| 3 | U13 | 本体から登録メソッドを呼ぶ経路と、秘密値を渡す形。#82 の Q05、#47 の T09 の条件を書けない。 |
| 4 | U9 | 接続元の範囲。#47 の T06 の条件を書けない。 |
| 5 | U3・U4 | 期限と重複。#47 の T08・T12 は、#47 の本文により、未確定なら完了扱いにできない。 |
| 6 | U5・U6 | `authorization` と `file`。#47 の T13 の「異なる入力形式」の範囲が決まらない。 |
| 7 | U11・U12 | 値の細かい条件と待ち時間。#47 の T10・T11 の条件の一部。 |
| — | U2・U10 | #81 により要件にしない。判断は求めない。 |

### 9.4 レビューで確かめてほしい事

- 2 章の R1・R8・R9 は、Sam の照合結果の引用で、作成者は会話の原文を見ていない。内容と日時が原文と合うか。
- R7（project header の採用）を本人の合意として扱ってよいか。作成者は `docs/handoff-credentials.md` の記録だけを確認している。
- 4 章の D1・D5〜D8 を、現行と合意のどちらへ寄せるか。この文書は決めていない。
- 9.1・9.2 に、合意の根拠が無い物が入っていないか。合意があるのに落ちている物が無いか。
