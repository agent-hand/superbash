# 共通資格情報管理と個別コマンドの受渡し I/F 詳細仕様書

> **優先（2026-12-31、#145）**: 資格情報の管理キーは、[ADR 0001](../adr/0001-credential-connection-source-key.md) と [credential-key.md](./credential-key.md) を優先する。この文書に次の記述が在る場合、それは決定の前の履歴であり、現行の契約ではない。(1) 保存キーに対象の軸を足す記述（`targetKey`、`targetBinding` の `targetArg` による保存先の選択、`(scopeId, credentialRef, targetKey)` の 3 軸）。(2) header が無い時に MCP セッション単位の scope（`session:<MCP セッション ID>`）へ fallback する記述。該当する行は credential-key.md の 4.1 節の一覧に在る。この注記の他に、この文書の本文は変えていない。

- 状態: 第 12 版。契約は Sam の技術レビューで承認された（Board の指示 `bb-dhnj0g`、送り主 sam-http）。これは Sam の技術レビューの承認で、本人の ADR 合意とは別である。
- 優先: 5〜8 章の記述と、9・10 章の【確定】が衝突する時は、9・10 章の【確定】を優先する。
- Issue: [#89](https://github.com/agent-hand/superbash/issues/89)（一覧 #80 の項目 6）
- 基点: この文書の「現行」は、`develop` の `e4c2e3f` のコードを読んだ結果。図の基点は `6d378b9` で、3 章が挙げる file には 2 つの commit の間に差分が無い（11 章）。
- シーケンス図と設計案: [credential-sequence.md](./credential-sequence.md)（Sam が作成。commit `b4774e9`、blob `d4680ec27dbff285e4362326c2c71caf7f748f25`）。この文書は図を変更しない。図への提案は 10 章に分けて書く。
- 版の違い:
  - 第 1 版〜第 6 版は、旧い図（最後は commit `ebb9795`）が前提。第 4 版の「宣言だけで共通側が取得する」方式、第 5 版の `register.handler`（file のパス）は、どちらも図の側で撤回された。第 6 版は、登録操作を要求する方式を未決としていた。
  - 第 7 版は、図の commit `c57601e` を反映した。登録操作の呼出しは `register.submit.command` の既存の論理名を使い、stdin の `op`（`begin`・`resume`）で呼び分ける。応答は `kind` を持つ 1 行の JSON で、待ち方は callback 型と poll 型の両方がある。`register_status`、`StartContext`、`completed` の `target` を足した。図から消えた `targetFields`・`targetBinding` は外した。試験条件の番号は付け直した（第 6 版の番号とは対応しない）。
  - 第 8 版は、図の commit `8d3ef6c`・`d1a1a17`・`835a434` を反映した（Board の指示 `bb-ik6sp0`・`bb-ulldfg`・`bb-qcegoa`）。足した物: 個別コマンドが返す追加入力（`RegistrationStep` の `input`、`InputField`）、`stepId`、`register_submit({registrationId, stepId, values})` からの `resume`（`event.type: input`）、`resume` の `start`（Server が発行する次の state の情報。個別の `context` と分ける）、通常の MCP 実行と登録専用プロトコルの境界（5.4）、試験条件 T-43〜T-51。P-15 は取り下げ、P-18・P-23 は書き直した（10 章）。`835a434` の分として、認可画面を Bantou Host の認可用 WebView で開く前提（5.2）と、Host の WebView の開閉・共通 App への復帰を未検証の条件（8.1・8.4、P-30、T-52）に入れた。
  - 第 9 版は、図の commit `213b38d` を反映した。図の差分は 6.4（npm の Granular Token 発行）だけで、図 2・3・7・8 章は変わっていない。この commit についての Board の指示は、この版を書いた時点では届いていない。個別 provider の内容は写していない。共通 I/F に関わる点として、登録の途中の秘密の値（再認証の password）の入力経路が図 3 章の型に無い事を、未決の項目に足した（5.2、8.4、P-31）。
  - 第 10 版は、図の commit `b4774e9` を反映した。図の差分は、冒頭の日時、2.1（再認証の時だけ `password` 型を要求できる）、3 章の `InputField` の `type`（`password` を足した）、6.4（00:38 の Sam の技術判断: 既存の共通登録画面の password 欄と登録専用の `register_submit` を採用する）、8 章の 4 つ目の実証条件（合成の password）である。個別 provider の内容は写していない。共通 I/F に関わる点として、`InputField` の型、追加入力での `password` 型の扱い（5.2・5.4）、試験条件 T-53〜T-55、8.1・8.4 を直し、P-13・P-31 を書き直した。
  - 第 11 版は、第 10 版（commit `da5bf33`）の最終レビューで Sam の技術判断として固定された内容（Board の指示 `bb-gi7e7h`、送り主 sam-http）を反映した。図は `b4774e9` のままで、変わっていない。10 章の P の各項目と 9 章の U の各項目に【確定】を書き足し、確定と合わない作成者の案は【取下げた案】とした。本文は、5.4 の `url` の検査、5.10、8.2〜8.4 を直し、試験条件 T-56〜T-59 を足した（合計 59 件）。作成者は Sam の発言の原文を見ていない。
  - 第 12 版（この版）は、第 11 版（commit `4ab2acd`）の本文のレビューの結果（Board の指示 `bb-dhnj0g`、送り主 sam-http）を反映した。契約は承認で、残っていた文面の衝突と試験条件の矛盾だけを直した。新しい調査・仕様の追加は無い。図は `b4774e9` のままである。直した所: 冒頭の優先の明記、5.1・7 章・8.2 の登録入口の名前（`register_tool`）、7 章の改名の行の削除、8.2 と T-57 の `credentialRef`、T-49、T-52、5.10 の error の名前と `register_cancel` の結果、8.4、U-6、P-12、P-20、P-21、P-23、P-31、5.2・5.6 の旧い案への優先の明記。試験条件は 59 件のままである。
- 図の 4〜6 章（Gitea・GitHub・npm の開始経路）は、この文書に写さない。個別 provider の内容は図を参照する。
- この文書は仕様書だけで、コード・テスト・配備の変更を含まない。

## 0. 記述の区分

| 区分 | 意味 | 実装・テストの条件にできるか |
|---|---|---|
| 【合意】 | 本人の発言・指摘として、#89 の本文と Board の指示が伝えた内容（2.1 の H・R 番号）。作成者は会話の原文を見ていない。 | できる |
| 【設計案】 | credential-sequence.md（`b4774e9`）の内容（Sam の設計案）。同文書は「具体的な設計案であり、未実証の接合を完成済みまたはADR合意済みとはしない」としている。 | Sam の承認の後だけ |
| 【現行】 | 基点のコードがそうなっている、という事実。確定を意味しない。 | できない |
| 【提案】 | 図が決めていない点に対する作成者の案。未承認。 | Sam の承認の後だけ |
| 【撤回】 | #89 の途中の図・この文書の旧い版にあったが、後で取り下げた内容。 | できない |
| 【失効】 | #81 の仕様にあったが、本人の訂正で採用しない内容。 | できない |

確定している物は【合意】だけである。【設計案】と【提案】は、どちらも未承認で、レビューの対象である。

## 1. 対象範囲

### 1.1 対象

資格情報の登録と、取得・個別コマンドへの受渡しの、共通 I/F だけ（H2）。

1. 設計案の共通部分の具体化と、図が決めていない点の整理（5 章）
2. 現行との差（4 章）と変更箇所（7 章）
3. 個別 provider に依存しない試験条件と、未検証の事項（8 章）

### 1.2 対象外

- 接続の開始、MCP の初期化、一般のコマンド実行と実行結果
- 個別 provider の認証手順と実装（図の 4〜6 章。Gitea・GitHub・npm）、個別コマンドの登録処理の中身、client の設定の置き場
- callback の endpoint の実装方式と到達経路、期限・照会頻度の値（図は #88 の実証で決めるとしている）
- `tools_list`（#83〜#85）
- MCP 接続そのものの認証の追加、project 名の詐称の防止
- 製品コード・テストコードの変更、実秘密、実認可、本番、公開

## 2. 根拠

### 2.1 本人の合意

H1・H2 は #89 の本文の引用。H3・H4 は Board の指示 `bb-m1ag9f`、H5 は Board の指示 `bb-r86ci7`（どちらも送り主 sam-http）の引用。H6〜H8 は #89 の本文（2026-12-30T15:02:06Z の時点）の記載で、本人の発言の引用では無い。H9 は図（`ebb9795`）の冒頭の記載で、本人の発言の引用では無い。H10 は図（`c57601e`）の冒頭と Board の指示 `bb-m7ssaw`（送り主 sam-http）の記載で、本人の発言の引用では無い。H11 は図（`d1a1a17`）の冒頭と Board の指示 `bb-ik6sp0`、H12 は図（`d1a1a17`）の冒頭と Board の指示 `bb-ulldfg`（どちらも送り主 sam-http）の記載で、本人の発言の引用では無い。H13 は図（`835a434`）の冒頭・2.1 と Board の指示 `bb-qcegoa`（送り主 sam-http）の記載で、本人の発言の引用では無い。R は [credential-register-tool.md](./credential-register-tool.md) 2.1 の記録。

| 番号 | 日時（JST） | 内容 |
|---|---|---|
| H1 | 2026-12-30 23:30 | 「資格情報の配置は、コマンド責務じゃない」「逆にコマンド責務とするならどうやって、接続元毎の四角管理を実現するんだよ？」 |
| H2 | 2026-12-30 23:37:36 | 「クレデンシャルのシーケンスだけだ。余計に広げるな」 |
| H3 | 2026-12-30 23:41 | 「誤魔化しが多すぎる。ちゃんと決めろ」 |
| H4 | 2026-12-30 23:42 | 「register_commondがトリガーなんだろ？」（引用のまま。図は `register_command` と書く） |
| H5 | 2026-12-30 23:45 | 「宣言に基づく登録画面っていう記述が曖昧」 |
| H6 | 2026-12-30 23:53〜23:54 | Token の手入力は禁止。初期画面の入力と、資格情報の取得処理を区別する。（同じ時の「相対パスの宣言だけの方法」は H8 で撤回） |
| H8 | 2026-12-30 23:56 | 個々のサービスに固有の差分は、個別コマンドの側の知識・処理とする。Superbash の共通基盤は、共通 I/F を通じて都度協調する。「宣言だけで全取得処理を共通側で完結し、個別処理は呼ばない」案は撤回する。初回画面の入力定義、Token の手入力の禁止、資格情報の接続元単位の保存・配置は、共通側のまま維持する。個別コマンドに保管先を選ばせない。 |
| H9 | 2026-12-31 00:04 | 共通基盤から個別コマンドの実行コードを直接読み込むことは禁止。 |
| H10 | 2026-12-31 00:10 | 包括的な仕様を求めた（図 `c57601e` の冒頭と Board の指示 `bb-m7ssaw` の記載による。発言の原文は見ていない）。 |
| H11 | 2026-12-31 00:22 | 指摘があり、Sam が図を `8d3ef6c` へ更新した（Board の指示 `bb-ik6sp0` の記載: 個別コマンドが、サービスに固有の権限候補の定義を input step で返し、共通側が画面の HTML を作る案）。指摘の原文は見ていない。 |
| H12 | 2026-12-31 00:25 | 要望があり、Sam が GitHub・npm の個別例を見直した（図 `d1a1a17`。Board の指示 `bb-ulldfg` の記載による）。要望の原文は見ていない。 |
| H13 | 2026-12-31 00:31 | 訂正があった（図 `835a434` の 2.1 と Board の指示 `bb-qcegoa` の記載による: Gitea・GitHub・npm の全てで Bantou の認可用 WebView が前提で、外部の既定 browser への代替はしない。npm はログインが先行する。callback・poll の完了の検知で Host が WebView を閉じ、共通 App に自動で復帰する）。訂正の原文は見ていない。 |
| H14 | 2026-12-31 00:38 | 図（`b4774e9`）の冒頭が、本人指示の日時に足した物。内容は図の冒頭に書かれていない。図 6.4 は、同じ時刻の「Sam技術判断」として、既存の共通登録画面の password 欄と登録専用の `register_submit` の採用を書く。発言の原文は見ていない。 |
| R1 | 2026-12-25 21:18 | コマンド側が manifest と、登録・配置・実行の専用メソッドを持つ。共通入口が入力検証・委譲する。**「配置」は H1 で失効**。 |
| R7a | 2026-12-25 23:01 | 接続元の資格情報保管。同一マシンの別接続への流用禁止。 |
| R7b | 2026-12-25 23:29 | 接続時の追加ヘッダーなどで project 名相当を指定したグループ内の共有。 |

（H7 は第 4 版で使った番号で、内容が H8 で撤回されたため欠番にした。）

【合意】から直接言える事（この文書で確定として扱う物）:

- C1: 資格情報の保存・配置は共通側が行う。個別コマンド（登録コマンドを含む）は保管先を選ばない（H1・H8）。
- C2: 資格情報は接続元の単位で分け、明示した project の中だけで共有する（R7a・R7b・H8）。
- C3: Token を利用者に手入力させない。初回画面は初期設定の入力だけである（H6・H8）。
- C4: サービスに固有の知識・処理は個別コマンドの側が持ち、共通側は共通 I/F で協調する（H8）。
- C5: 登録の起点は `register_command` である（H4）。
- C6: 共通基盤は、個別コマンドの実行コードを直接読み込まない（H9）。

#89 の本文は、Sam の図の型・名前と、認可結果の受領の具体的な経路を、レビューの対象としている。この文書は、それらを確定として扱わない。

### 2.2 設計案

credential-sequence.md（`b4774e9`）の次の部分。

| 図の章 | 内容 | この文書での扱い |
|---|---|---|
| 1 | 現行実装と設計の差 | 3 章・4 章で照合する |
| 2、2.1 | 共通登録の状態遷移、UI／Host と Server の契約 | 5.1・5.2 |
| 3 | 個別コマンドを実行する I/F（`InputField`・`RegistrationRequest`・`RegistrationStep`・`StartContext`） | 5.3〜5.5 |
| 4〜6 | Gitea・GitHub・npm の初期画面・呼出し定義案と開始経路 | 写さない。待ち方の型（callback・複数回の callback・poll）と、追加入力の step がある事だけを 5.2・8 章で使う |
| 7 | 共通管理と実行時受渡し | 5.6〜5.9 |
| 8 | 確定前の実証条件 | 8.1 |

言葉について: この文書の「登録コマンド」は、`register.submit.command` が指す葉を指す。「登録処理」は、1 回の `register_submit` から完了・失敗までの、共通側の 1 件の記録を指す。`beginRegistration`・`completeRegistration` は個別コマンドの内部のメソッドで、共通側が呼ぶ I/F では無い（図 3 章）。

## 3. 現行の実装（`e4c2e3f` を読んだ結果）

この章は全て【現行】。図（`b4774e9`）の基点は `6d378b9` である。`e4c2e3f` と `6d378b9` の間で、この章が挙げる file に差分が無い事は `git diff --stat` で確かめた（対象の path は 11 章）。

### 3.1 登録の入口と画面

| 事実 | 所在 |
|---|---|
| 画面の URI を返す道具の名前は `register_tool`。`register_command` という名前は `packages/superbash/src` に無い。 | `packages/superbash/src/mcp/apps.rs:19`（`REGISTER_TOOL`）、`server.rs:518` |
| `resources/read` は、固定の URI（`REGISTER_URI`）には共通 App の HTML を、`?command=<名前>` を付けた URI にはその command の `register.screen` から作った HTML を返す。知らない URI・`register` の無い command は何も返さない。 | `apps.rs:339-365`（`parse_uri`・`read`） |
| 画面の HTML は本体が作る（`screen_html`・`screen_html_with`）。`register.submit` がある時だけ、送信できる画面として作る。 | `apps.rs:355-361` |
| 生成する HTML は、title・説明・form（欄ごとの label・input・hint）だけで、button を含まない。送信できる画面では form に `data-submit="1"` の印を付ける。script は入れず、CSP の meta で `default-src 'none'`・`form-action 'none'` を指定する。定義の文字列は `esc` を通す。 | `apps.rs:430-470`（`screen_html_with`） |
| `register_tool` の道具の定義は `_meta.ui.resourceUri` に固定の `ui://superbash/register`（`REGISTER_URI`）を持つ（旧い形の key `ui/resourceUri` も付ける）。`register_submit` の定義は同じ URI と `visibility: ["app"]` を持つ。 | `apps.rs:70-74`・`92-94` |
| 共通 App（`mcp-app/register.js`）は、tool result の URI をそのまま `readServerResource({uri})` へ渡す。 | `register.js`（`showScreen`）、`apps.rs` の test `app_html_embeds_sdk_and_passes_uri_as_is` |
| 共通 App は、得た HTML を `DOMParser` で読み、title・説明・欄（label・name・type・required・hint）を取り出して、自分の文書へ DOM API で作り直す。HTML の文字列は挿し込まない。test は `innerHTML`・`<iframe`・`allow-same-origin` が無い事を確かめている。 | `register.js`（`buildScreen`）、`apps.rs` の同じ test |
| 登録の button は共通 App の側の要素（`#submit`）で、画面の form に `data-submit` がある時だけ出す。 | `register.js`（`showScreen`） |
| 送信の道具は `register_submit`（引数は `uri` と `values`）。 | `apps.rs:21`（`REGISTER_SUBMIT`）、`server.rs:508` |
| `register_submit` は `apps::plan_submit` で `values` を検査し、`register.submit.command` の葉を `run_scoped_stdin` で起こして、値を stdin の 1 行の JSON で渡す。結果は終了 code だけを使う。 | `server.rs:142-166` |
| 保存は葉の process の中で行う。`CredentialCore.register` が scope × command の directory を作り、provider の `register` が file へ書く。例（Gitea）: 接続先ごとの file に `writeAtomic`。 | `packages/commands/src/lib/credentials.ts`、`packages/commands/src/gitea/lib/credential.ts` |
| 登録 handler に当たる物（`beginRegistration`・`completeRegistration`・`RegistrationHandler`）は、`packages/superbash/src`・`packages/commands/src`・`toolconfig.schema.json` の grep で見つからなかった。 | grep（語: `beginRegistration`・`completeRegistration`・`begin_registration`・`complete_registration`・`RegistrationHandler`・`nextAction`） |
| 認可の開始・OAuth・client の設定に当たる物も、同じ範囲の grep で見つからなかった。 | grep（語: `authorize_start`・`authorization`・`oauth`・`client_id`・`clientId`・`redirect_uri`・`redirectUri`） |

### 3.2 宣言

| 事実 | 所在 |
|---|---|
| command が資格情報について宣言できるのは `register`（`available`・`unavailable_reason`・`submit`・`screen`）だけ。 | `toolconfig.schema.json`、`packages/superbash/src/config.rs` |
| `credentialRef` と、実行する側の参照定義に当たる項目は無い。`ScreenDef`・`FieldDef` は `deny_unknown_fields`。 | `config.rs:100-122` |
| 例（Gitea）: `register` は `available: true`、`screen`（欄 `url`・`token`）、`submit`（`command: "gitea credential register"`、`args: {stdinJson: true}`）。Token を画面の欄で受ける形である。 | `packages/commands/.manifest/toolconfig.json:675-703` |
| 例（Gitea）: 登録用の葉 `gitea credential register` がある。manifest の説明では、URL は http か https で認証情報を入れない、protocol と host が登録の接続先になる、token は空白・改行・制御文字を受けない、としている（説明文を読んだ。葉の code との照合はしていない）。 | `toolconfig.json:638-671` |

### 3.3 scope

| 事実 | 所在 |
|---|---|
| header `x-superbash-project` を request ごとに読み、`ProjectScope`（`Missing`・`Invalid`・`Valid(名前)`）にする。 | `server.rs:261` 付近 |
| 型は 1〜64 文字、先頭は英数字、以降は英数字と `.` `_` `-`。値が 2 つ以上なら `Invalid`。 | `exec.rs` の `valid_project_name`・`ProjectScope::from_header_values` |
| 指定が無い接続を接続ごとに分ける仕組みは無い。指定が無い時は `scope_unbound` で拒否する。 | `credentials.ts` の `ProjectScopeResolver` |
| HTTP は `LocalSessionManager` を使い、session ごとに `for_session()` で server の値を作る。 | `packages/superbash/src/mcp/http.rs:223`・`242`、`server.rs:684` |
| 道具の呼出し処理から MCP セッション ID を取れるかは確認していない。 | — |

### 3.4 保管

| 事実 | 所在 |
|---|---|
| 保存の根は `$XDG_STATE_HOME`、無ければ `$HOME/.local/state` の下の `superbash/credentials`。 | `exec.rs` の `credential_root_from` |
| project の scope dir は、根の下の `sha256("project:<名前>")` の hex 先頭 32 文字。 | `exec.rs` の `credential_scope_dir`、`tests/credential_root.rs` |
| 本体（Rust）は保存の中身を読み書きしない。場所を決めて渡すだけ。 | `exec.rs:258-292` |

### 3.5 個別コマンドの起動と実行時の受渡し

| 事実 | 所在 |
|---|---|
| 葉は `node <wrapper> <command 名> <引数の JSON>` の形で起こす。本体が個別コマンドの code を動かす経路は、この process の起動だけである（本体は Rust、個別コマンドは JS）。 | `exec.rs:294` 付近（`Runner::command`） |
| wrapper は、module のある tool は振り分けの file を tool の名前つきで起こし、無ければ `entry` を直に起こす。葉は `stdio: 'inherit'` で起こす。 | `packages/superbash/wrapper/run.js:128-131`・`139` |
| 本体は env `SUPERBASH_PROJECT_STATE`・`SUPERBASH_PROJECT`・`SUPERBASH_CREDENTIAL_ROOT` を葉へ渡す。値そのものは渡さない。 | `exec.rs:281-292` |
| `--sandbox` で project が `Valid` の時、scope dir を 0700 で作り、その呼出しの write に足す。 | `exec.rs:258-273`、`tests/sandbox_credential_scope.rs` |
| sandbox の profile は `(allow default)` と `(deny file-write*)` で始まり、test は profile に `file-read` が無い事を確かめている。read を制限する記述は、grep の範囲では見つかっていない。 | `packages/superbash/src/sandbox.rs:260`・`485` |
| 通常の実行の stdin は `Stdio::null()`。stdin を渡せるのは `run_scoped_stdin` だけ。 | `exec.rs:295`・`319-334` |
| background の実行は `Runner::command` で作った command の stdout・stderr を差し替えて起こす。stdin を渡す経路は、読んだ範囲に無い。 | `exec.rs:395-420` |
| `packages/commands/src` で stdin を読むのは `gitea/lib/register.ts`（`lib/stdin.ts` の `readStdinText`、上限 64 KiB）だけ。 | `register.ts:9`・`72`、`lib/stdin.ts:7` |
| 例（Gitea）: 葉の `projectToken` が `CredentialCore.resolve` を呼び、保存 file を読んで token を取り出す。 | `gitea/lib/credential.ts`、`gitea/lib/gitea.ts` |
| 未登録などの code は葉が出す: `scope_unbound`・`scope_invalid`・`not_registered` ほか。 | `credentials.ts` の `CredentialErrorCode`、`tests/gitea_scope_e2e.rs` |
| wrapper は葉の process を `spawn(exe, exeArgv, { stdio: 'inherit' })` で起こす（shell を通さない）。葉の stdin・stdout は wrapper の物を引き継ぐ。 | `wrapper/run.js:139` |
| 振り分けの file は、起こされた process の中で、toolconfig の `tools.<名前>.module` の file を `import()` で読み込み、`run(args)` を呼ぶ。この file が wrapper の言う `dispatch/run.mjs` として置かれる事は確かめていない。 | `wrapper/dispatch.mjs:14-18`・`37-40` |
| `register_status`・`registrationId`・`credential/callback`・`openLink` は、`packages/superbash/src`・`packages/superbash/mcp-app` の grep で見つからなかった。 | grep |

## 4. 設計案と現行の差

| 項目 | 設計案（`b4774e9`） | 現行 | 差 |
|---|---|---|---|
| 登録入口 | `register_command({command})`。現行の `register_tool` の経路を維持し、名前の変更は別途整合する | `register_tool` | **名前が違う**（変更の時期は未決） |
| 画面の取得 | 固定の URI で共通 App、動的 URI で Server が manifest から作った初期画面の HTML | 同じ 2 段（`apps.rs` の `read`） | 同じ |
| 画面の表示 | 共通 App に、初期入力・認可待ち・完了・失敗の表示の切替を足す。個別コマンドの HTML・JS は実行しない | 初期入力の表示と、送信の後の結果の文の表示だけ | **認可待ち・完了・失敗の表示が無い** |
| 画面の入力欄 | 初期の非秘密の入力だけ。Token の手入力欄を廃止する（C3） | 欄の内容に制限は無い。例（Gitea）は `token` の欄を宣言している | **Token を画面の欄で受けている** |
| 登録の開始 | `register_submit({uri, values})`。Server が入力を検証し、登録 ID を作り、接続元と対象 command を固定して、`submit.command` を `op: begin` で起こす。結果は `{registrationId, status, action?}` | 同じ名前・同じ引数。`submit.command` の葉を 1 回起こし、成否だけを返す | 入口と、起こす葉の指定は同じ。**stdin の中身、応答の解釈、結果の形が違う** |
| 追加入力 | 個別コマンドが追加入力を要求した時、Server が、返された項目定義を共通の HTML へ変換して、画面の URI を返す。共通 App は `register_submit({registrationId, stepId, values})` で入力結果を返す | 無い | **無い** |
| 登録の継続 | `register_status({registrationId})`。callback の到着、または照会の時刻に達した時だけ、Server が `op: resume` で登録コマンドを起こし直す | 無い | **無い** |
| 認可の戻り | Superbash の HTTP の callback endpoint（候補 `GET /credential/callback`）。Server が state を照合する | 無い | **無い** |
| 個別コマンドの応答 | stdout の 1 行の JSON（`RegistrationStep`）。Server の中だけで解釈する | 終了 code だけを使う | **応答を解釈していない** |
| 保存 | Server が `CredentialManager.put(scopeId, credentialRef, targetKey, credentials)`。登録の時に個別コマンドが保存・配置する事は禁止 | 登録コマンドの process が保存する | **保存の主体が逆** |
| 宣言 | `register` に `available`・`credentialRef`・`screen`・`submit`（論理コマンド名と `stdinJson`）。実行コードの file のパスは書かない | `available`・`unavailable_reason`・`submit`・`screen` | **`credentialRef` が無い**。`submit` は同じ形 |
| 管理キー | `(scopeId, credentialRef, targetKey)`。Server が決める | scope × command の directory と、provider が決める file 名 | **キーを個別コマンドの code が決めている** |
| scopeId | 明示の `X-Superbash-Project` は共有キー。指定なしは MCP セッション単位（案） | header があれば project 単位。無ければ拒否 | **指定の無い接続に scope が無い** |
| 実行時の受渡し | 通常のコマンドを起こし、stdin で資格情報を渡す | env で場所と project 名を渡す。stdin は null | **値を渡していない** |

採用しない旧記述:

- 【失効】credential-register-tool.md（#81）の、配置・保存を command の側の責務とする記述。H1 による。
- 【失効】#81 の、`register.submit.command` の葉が資格情報を保存する方式。C1 による。失効の対象は葉が保存する事で、葉を起こす事では無い。
- 【失効】Token を登録画面の欄で受ける方式。C3 による。
- 【撤回】第 4 版の `register.authorization`・`authorize_start`、「登録の時に個別コマンドを呼ばない」。H8 による。
- 【撤回】第 5 版の `register.handler`（file のパス）と、handler の file を読み込んでメソッドを呼ぶ案。H9 による。
- 【撤回】第 6 版の「`register.submit.command` の葉は起こさない」「登録操作の葉を別に持つ」案、`RegistrationStep` の `type: authorize`、`register.targetFields`・`targetBinding`。図の `c57601e` に合わせて取り下げた。

## 5. I/F の具体化

各節は、先に【設計案】（図に書いてある事）を写し、次に「図が決めていない点」を【提案】として書く。

### 5.1 登録入口と初期設定画面

【設計案】

- 登録入口の道具の名前は `register_tool` である（P-8 の確定。改名しない）。図の `register_command` は図の意味上の名前である。`register_tool` は、固定の UI の URI `ui://superbash/register` と、動的な画面の URI を返す。この経路を維持する。
- 初期画面の内容は、Server が manifest から生成する。HTML の中から個別コマンドを呼ばない。個別コマンドに HTML・JS を生成・実行させない。
- 現行の DOM の安全な表示処理は、provider 別の画面定義の生成では無い。

図が決めていない点【提案】:

- `register_tool` と画面の HTML の生成では、個別コマンドの process を起こさない。
- 宣言が無い時と `available: false` の時の返し方は、現行のまま変えない。
- 名前は `register_tool` のままにし、改名はしない（P-8 の確定）。
- 「Token の入力欄を作らない」事の強制の方法は P-13。

### 5.2 登録の状態遷移

【設計案】図 2 章・2.1 による。

1. 共通 App が `register_submit({uri, values})` を呼ぶ。`values` は初期の非秘密の入力だけである。
2. Server が入力を検証し、登録 ID を作り、接続元と対象 command を固定する。
3. Server が既存の Runner で `submit.command` を起こし、stdin で `op: begin`・`input`・`context` を渡す。応答は 1 行の JSON の `RegistrationStep` で、Server が検証して内部の応答にする。
4. 取得の途中では、Server が共通 App へ、登録 ID・認可画面の URL・待機状態を返す。`register_submit` の結果は `{registrationId, status, action?}` で、`action` には利用者に開かせる URL だけを入れる。秘密の値・認可コード・内部の `context` は出さない。
5. 共通 App は、Host に、公式の認可 URL の表示を要求する（各 action につき 1 度）。Gitea・GitHub・npm のどれも、Bantou Host の認可用 WebView で公式のページを開く前提である（H13）。認可用 WebView は、MCP App 自身の sandbox iframe とは別である。既定の browser を代替にしない。他の Web サイトへの移動や Token の手入力を、利用者へ委ねない。
6. 待ち方は 2 つある。
   - callback 型: 外部認可サービスが、認可用 WebView の中の遷移で、登録済みの callback URL へ戻す（図 2 章の図の矢印の文は「ブラウザ経由」のままで、図 2.1 は「実環境の認可WebViewから到達可能」とする）。Server が state を照合し、登録 ID に結果を保存する。
   - poll 型: callback は来ない。個別コマンドが指定する照会の時刻を待つ。
7. 共通 App は待機中に `register_status({registrationId})` で状態を取得する。Server は、callback が到着した時、または照会の時刻に達した時だけ、登録コマンドを `op: resume` で起こし直す。応答が `completed`・`failed` になるまで、4〜7 と、下の追加入力を繰り返す。
8. `completed` の時、Server が `put(scopeId, credentialRef, targetKey, credentials)` を呼ぶ。保存に成功した後、共通 App へ `completed` を返す。資格情報の値は返さない。
9. `failed`・`cancelled`・`expired` の時は、秘密を含まない結果を返す。

追加入力（図 2 章の loop の最初の枝と 2.1）:

- 個別コマンドが追加入力を要求した時（応答が `input`）、Server は、登録 ID・`stepId`・共通の画面を取得する URI を共通 App へ返す。
- 共通 App が `readServerResource(uri)` を呼び、Server は、個別コマンドの入力定義を共通の HTML にして返す。共通 App は、同じ共通 App の中で表示する。
- 利用者が選んだ後、共通 App が `register_submit({registrationId, stepId, values})` で入力結果を返す。Server は、登録 ID・`stepId`・入力候補の一致を検証し、個別コマンドに継続の操作として渡す（`op: resume`、`event.type: input`）。
- 個別コマンドに固有の選択肢・権限の判定を、Server へ組み込まない。
- 再認証が要る時だけ、個別コマンドは `password` 型の欄を要求できる。初回のログインの ID・password や Token の入力定義は作らない。Host／Center の既存の登録専用の経路でだけその値を転送し、表示・履歴・log・model へ出さない（図 2.1、図 6.4）。現行の経路で履歴・log・非露出が成立する事は未実証で、図 8 章の実証条件に合格するまで、本番の password の受付は許可しない（図 6.4）。

その他:

- callback の戻り先は、実環境の認可用 WebView から到達できる、対象の OAuth App へ事前に登録した Superbash の HTTP の callback endpoint とする。候補の `GET /credential/callback` は現行に無い。Mac 上の localhost や Host の iframe から直接戻るという仮定は禁止である。
- callback の応答は、秘密の無い共通の応答に限る。共通 App は `register_status` で完了を知る。
- 認可の完了を Server の側の callback・poll で確かめた後、Host の制御で認可用 WebView を閉じ、共通 App を自動で次の画面へ進める。利用者による手動の復帰を、成功の条件にしない。
- MCP Apps 標準の `app.openLink({url})` は、一般には外部の browser を開く要求で、WebView を閉じる I/F は保証しない。Bantou の Host PR #212 の `docs/design/mcp-apps-host.md` と `mcp-app-host.ts` は、現時点で既定の browser を開く契約（openExternal）で、WebView の前提と食い違う（図 2.1 の記載による。この文書の作業では PR #212 を読んでいない）。Bantou の側の正規の WebView の開閉の I/F、認可完了の連携、各 provider の WebView 対応は、確認・実証してから確定する。現行の `openLink` で既にできるとは扱わない（8.4、P-30）。
- callback の到達経路が用意できない対象で、callback 型を成功扱いしない。
- UI が閉じた時は、有効期限で処理を終える。期限・照会頻度は #88 の実証で決め、無制限の待機は行わない。

図が決めていない点【提案】:

- 2 の検証は、現行の `plan_submit` と同じ向きとする（`uri` から宣言を引く。`values` を `register.screen.fields` で検査する）。合わない時は登録コマンドを起こさない。
- 2 の時に、接続 context から `scopeId` を決め（5.7）、登録処理の記録に入れる。後の callback・`register_status`・個別コマンドの応答で、`scopeId` と `credentialRef` を変えない。
- `status` の値の集合（P-14）。図にある名前は `completed`・`failed`・`cancelled`・`expired` で、待機中と入力待ちの名前は図に無い。案: `waiting`・`input_required` を足し、6 つとする。
- `register_submit` と `register_status` の結果は同じ形とする。`action` は `{type: "open", url}` とし、`structuredContent` だけに置く（結果の text は model に渡り得る）。
- 入力待ちの結果の形（P-28）。図の結果の形 `{registrationId, status, action?}` には、`stepId` と画面の URI を置く欄が無い。案: 入力待ちの時、`structuredContent` に `stepId` と `uri` を足す。`action` は付けない。
- `stepId` を作る側（P-28）。図の `RegistrationStep` の `input` に `stepId` は無い。案: Server が、`input` の応答 1 つにつき 1 つ、推測の難しい値として発行する。1 回受け付けたら無効にする。
- 追加入力の `register_submit` の検査（P-29）。次が全て合う時だけ、登録コマンドを `op: resume` で起こす: 登録 ID がその接続の作った物である、`stepId` が記録の待っている物と一致する、`values` の key が画面定義の欄だけである、必須の欄がある、`select` の値は `options` の 1 つである、`multiselect` の値は全て `options` にある。合わない時は `invalid_input`（5.10）とし、記録を変えない。値を権限として認めるかの判定は、個別コマンドが行う。
- 追加入力の画面の HTML は、初期画面と同じ作り方とする（定義の文字列を文字として扱い、script を入れない。共通 App は DOM API で作り直す）。現行の画面定義と共通 App が `select`・`multiselect`・`options` を扱えるかは、確認していない（11 章）。
- `register_submit` は、`uri` を持つ呼出し（開始）と、`registrationId`・`stepId` を持つ呼出し（追加入力）のどちらかだけを受ける。両方を持つ呼出しは `invalid_input` とする。
- `register_status` は、現行の `register_submit` と同じく `visibility: ["app"]` とする。登録 ID を作った接続以外からの呼出しは、登録 ID が無い時と同じ結果で断る（P-25）。
- `register_status` が登録コマンドを起こし直すのは、1 つの条件の成立につき 1 回とする。起こし直した process が終わる前の `register_status` は、待機状態だけを返す（二重実行の防止。図 3 章）。
- 取消の入口（P-26）。図は取消を共通側の責務とし、結果に `cancelled` を挙げるが、取消を要求する道具は書いていない。 確定（P-26）: `register_cancel` を、同じ共通登録 App の用途で足す（5.10）。
- 認可用 WebView を開く要求と閉じる契機（P-30）。図は、共通 App が Host に表示を要求し、認可完了の確認の後に Host が WebView を閉じるとするが、要求の I/F の名前と、Host が完了を知る経路は書いていない。この文書は決めない。Server の側の結果の形（`action` に URL を入れる、`register_status` で状態を返す）は、どちらに決まっても変えない案とする。
- 登録の途中の秘密の値の入力（P-31）。図（`b4774e9`）は、第 9 版が未決とした経路を、既存の共通登録画面の `password` 欄と登録専用の `register_submit` に決めた（図 6.4 の 00:38 の Sam の技術判断。別の秘密入力サービスは新設しない）。図は、Server が登録 ID・`stepId` の一致と再認証の要求の有無を検証して、登録コマンドへ stdin で引き渡し、再送に必要な期間だけ登録状態の中の memory に保持し、成功・取消・期限切れ・失敗で破棄し、CredentialManager の永続のデータに含めないとする。図が決めていない点の案: (a) Server は、`password` 型の欄を、`input` の応答の画面定義でだけ受ける。初期画面（`register.screen.fields`）の `password` 型は受けない（P-13）。(b) `password` 型の値は、追加入力の `register_submit`（`registrationId`・`stepId` を持つ呼出し）でだけ受け、その `stepId` の画面定義に `password` 型の欄がある時に限る。(c) Server は値を登録処理の記録の memory にだけ置き、`resume`（`event.type: input`）の stdin の `values` でだけ登録コマンドへ渡す。結果・画面の HTML・log に入れない。(d) 応答の `credentials` に、その登録処理で受けた `password` 型の値と同じ値がある時は、登録失敗とし、`put` を呼ばない。(e) Server が「再認証の要求」を見分ける印は、図の型に無い。`password` 型の欄がある事だけで見分ける案とする。再認証の password と、初回のログインの password・Token を、画面定義から機械的に区別する事はできない（P-13 と同じ限界）。(f) 保持の期間と、後の `resume` へ渡し直す条件は、図に値が無い。この文書は決めない。(g) Host／Center の側の非表示・非記録は Bantou の側の条件で、この文書の合成の構成では確かめられない（8.4）。 この項の (a)〜(g) は旧い案である。10 章の P-13・P-31 の【確定】と食い違う時は、【確定】を優先する。
- 現行の「結果は終了 code だけ」の扱いは、登録コマンドについては使わない（応答の JSON を解釈する）。

### 5.3 宣言と登録コマンドの指定

【設計案】図 3 章と、図 4.1・5.1・6.1 の定義案に共通する形。

| key | 意味 |
|---|---|
| `register.available` | 現行と同じ |
| `register.credentialRef` | 共通管理で参照する資格情報の識別子 |
| `register.screen` | 初期画面の title と欄。欄が無い定義もある（`fields: []`） |
| `register.submit.command` | 登録専用コマンドの論理名（既存の key）。Runner がこの名前で起こす |
| `register.submit.args` | 既存の `{"stdinJson": true}` |

- 実行コードの file のパスは、manifest に指定しない。
- Superbash 本体への、個別コードの読込み・import・require は禁止である（C6）。既存の Runner 経由を維持する。
- 普通の MCP の道具の呼出しから、内部の資格情報や途中状態にアクセスさせない。既存の public command 一覧のフィルタの仕様は変更しない。

図が決めていない点【提案】:

- `register.credentialRef` は、`available: true` の時に必須とする。toolset の中で重複しない。検査は toolset の読込みの時に行う。
- `register.submit` は、`available: true` の時に必須とする。`submit.command` が toolset の葉として解決できない宣言は、読込みで誤りにする。
- 実行する側の宣言。図 7 章は「接続contextと実行引数から管理キーを確定」と書くが、どの葉がどの `credentialRef` を使い、どの実行引数が対象を指すかの宣言は図に無い。案: 葉の command の要素に `credentialRef`（1 つ）と、対象を指す実行引数の名前（1 つ。任意）を書く。key の名前と要否は P-12。
- 登録コマンドを通常の実行の入口から呼べるか（P-23）。現行の例（Gitea）の `gitea credential register` は、`commands` の葉として宣言されている。通常の入口から `op: begin` を送れると、応答の `context` や `completed` の `credentials` が、通常のコマンドの出力として model へ出る。図は「アクセスさせない」とし、一覧のフィルタは変えないとしているが、断る方法は書いていない。境界の案は 5.4 に書く。
- 現行の振り分けの file は、子 process の中で tool の module を `import()` する（3.5）。図が禁じているのは「Superbash本体への」読込みで、起こした子 process の中の読込みは既存の Runner の経路である。この読み方でよいかは P-17。

### 5.4 個別コマンドを実行する I/F

【設計案】図 3 章。名前と型は未承認である。

```ts
type InputField = { name: string; label: string; type: "text" | "select" | "multiselect" | "password";
  required: boolean; options?: { value: string; label: string }[];
  display?: "list" };   // #230。select・multiselect だけ

type RegistrationRequest =
  | { op: "begin"; input: Record<string, string>; context: StartContext }
  | { op: "resume"; event: { type: "callback"; params: Record<string, string> }
                           | { type: "poll" }
                           | { type: "input"; values: Record<string, string | string[]> }; context: unknown; start?: StartContext };

type RegistrationStep =
  | { kind: "input"; screen: { title: string; fields: InputField[]; submitLabel?: string }; context: unknown }   // submitLabel は #230
  | { kind: "interaction"; url: string;
      wait: { type: "callback" } | { type: "poll"; retryAfterMs: number };
      context: unknown }
  | { kind: "pending"; retryAfterMs: number; context: unknown }
  | { kind: "completed"; target: string; credentials: Record<string, unknown> }
  | { kind: "failed"; reason: string };

type StartContext = { registrationId: string; state: string; callbackUrl?: string };
```

追加入力の画面の表示の宣言（#230。Sam の承認 bb-lgdgsr）:

- `display: "list"` は、候補を常に並べて出す宣言である。共通 App は `select` を radio、`multiselect` を checkbox の一覧で描く。無い時は従来の選択欄のまま。
- `submitLabel` は送信の button の文字である。無い時は「登録」のまま。空の文字列は画面定義の誤りとする。
- `display` が `"list"` 以外の時と、`text`・`password` の欄に在る時は、画面定義の誤りとする。
- 宣言は表示だけを変える。送る値の形と、必須・候補の検査は変えない。
- 共通側は宣言だけを見る。command・provider の名前で表示を分けない。
- 初期画面の定義（`register.screen`）には足さない。

登録の途中の保存（#230）:

- `input`・`interaction`・`pending` の応答は、最上位に省略できる `registration`（空でない object）を持てる。登録の完了を待たずに残す必要が在る、登録専用の値だけを入れる。token など、利用の時の値を入れない。
- Server は、次の段を画面へ出す前に保存する。保存のキーは今までと同じ（接続元キーと最上位 command の 1 件）。record が在れば最上位の `registration` だけを替え、他の欄は変えない。
- 保存に失敗した時、`completed`・`failed` の応答に在る時、形が違う時、`password` 型の欄の値を含む時は、登録失敗とする。
- `registration` だけの record は未登録として扱う。設定一覧は未登録と示し、通常の実行は `not_registered` で断る。次の登録の開始では、`existing` として葉へ渡す。
- Server は中身を解釈しない。画面・道具の結果・log へ出さない。

- 登録専用の子 process は、型付きの 1 行の JSON を stdin で受け、1 行の JSON を stdout へ返す。process の中で、`op` から内部の `beginRegistration`・`completeRegistration` を呼び分ける。
- Server は、exit code・timeout・出力の大きさ・schema を検査し、異常の時は秘密を含まないエラーに変換する。
- 責務の線:
  - 共通側: callback の URL・state・接続元と対象 command の照合、処理の二重実行の防止、期限、取消。
  - 個別側: provider への HTTP のアクセス、認可 URL の構成、client 情報の解決、認可結果の取得と検証、provider に固有の検証（PKCE など）。
- 登録の時に、個別コマンドが資格情報を保存・配置する事は禁止である。
- 複数の callback が要る時は、Server が発行した新しい state・callback の情報を `resume` の `start` に保持し、個別の `context` と混ぜない。
- 図は「現行Runnerのstdout取込みを利用できるが、この内部結果の分離・非露出は未実証」としている。

待ち方と、次に起こす条件:

| 応答 | Server の次の動作 | 次の `resume` の `event` |
|---|---|---|
| `input` | 画面定義を共通の HTML にし、登録 ID・`stepId`・画面の URI を共通 App へ返す。追加入力の `register_submit` を待つ（5.2） | `{type: "input", values}` |
| `interaction`、`wait.type: callback` | URL を共通 App へ返す。callback の到着を待つ | `{type: "callback", params}` |
| `interaction`、`wait.type: poll` | URL を共通 App へ返す。`retryAfterMs` の後の `register_status` で起こし直す | `{type: "poll"}` |
| `pending` | 待機状態を返す。`retryAfterMs` の後の `register_status` で起こし直す | `{type: "poll"}` |
| `completed` | `target` を確認し、`put` する（5.6・5.8） | — |
| `failed` | 登録失敗を返す | — |

図が決めていない点【提案】:

- 起動の形は、現行の `run_scoped_stdin` と同じとする（`node <wrapper> <command 名> <引数の JSON>`、固定の引数は `submit.args`）。1 回の要求につき 1 process。`begin` と `resume` は別の process になる。
- stdin は、JSON の後に改行を 1 つ付けて閉じる（現行の登録の送信と同じ）。
- 応答の検査（P-21）。次はどれも登録失敗とし、`put` を呼ばない: 終了 code が 0 で無い、時間切れ、stdout が上限を超える、stdout が 1 行の JSON で無い、`kind` が 5 つ（`input`・`interaction`・`pending`・`completed`・`failed`）のどれでも無い、必須の key が無い・型が違う、`input` の `screen` が画面定義の型に合わない、`url` が、個別仕様が固定した provider の正規の URL（`http`・`https`）で無い（P-21 の確定。第 10 版までの「`https` に限る」は取り下げた）、`credentials` が空、`retryAfterMs` が範囲の外。
- `wait.type: callback` を、`begin` に `callbackUrl` を渡していない登録処理で返した時は、登録失敗とする（図 2.1 の「callback 型を成功扱いしない」）。
- `resume` の `params`（P-19）。案: callback の query の key と値。`state` は Server が照合した後に取り除く。
- `credentials` の値の型と key の名前（P-11）。確定: `credentials` は JSON の値の object で、具体の型は個別仕様が決める。
- `failed` の `reason`（P-22）。個別コマンドの書いた文を、そのまま画面・model へ出さない。
- `input`・`interaction` を続けて返せる回数、`pending` の回数、`retryAfterMs` の上限と下限は、図に値が無い（P-21）。
- 個別コマンドが `begin` で、外部認可を経ずに `completed` を返す事は、型の上ではできる。`input` の値をそのまま `credentials` に入れると、Token の手入力と同じになる（C3 に反する）。扱いは P-13。
- 登録コマンドの stderr の扱い。図 8 章は stderr を露出させない対象に挙げている。案: stderr は結果・画面へ出さず、log にも本文を出さない。
- 通常の MCP 実行と登録専用プロトコルの境界（P-23。Board の指示 `bb-ik6sp0`、送り主 sam-http による。以下は【提案】）:
  - 公開の `tools/list` のフィルタは変えない。登録コマンドの葉が一覧に出るか出ないかは、現行のままとする。
  - 登録専用プロトコルは、stdin の `RegistrationRequest` と、stdout の `RegistrationStep` を Server の中だけで扱う経路の組である。Server がこれを使うのは、`register_submit`・`register_status`・callback の受領から登録コマンドを起こす時だけとする。
  - 通常の実行の入口（道具の呼出し）から同じ葉を起こす時は、`RegistrationRequest` を stdin に渡さない。呼出しの引数から stdin の JSON を組み立てる経路を足さない。登録 ID・state を発行せず、登録処理の記録を作らず、`put` を呼ばない。
  - 通常の実行の stdout は、現行どおり道具の結果になる。そのため登録コマンドは、stdin に検査に通る `RegistrationRequest` が無い時、`context`・`credentials` を出力せずに、0 で無い終了 code で終わる（個別コマンドの側の条件）。
  - 登録専用プロトコルで起こした process の stdout・stderr は、通常の実行の結果・background の出力の取得・log の経路へ流さない。

### 5.5 state と途中状態の隔離

【設計案】図 3 章。

- Server が、登録 ID と state を推測の難しい値として発行し、開始した接続元・対象コマンド・設定と紐付ける。
- callback の state は使い捨てである。次の callback が要る時は、Server が新しい state を発行して、継続の context に渡す。複数の callback が要る時は、Server が発行した新しい state・callback の情報を `resume.start` に保持し、個別の `context` と混ぜない。
- `context` は、起こし直せる個別処理の途中状態で、Server が保管する。UI へは渡さない。
- 個別の認可状態・Token は、Server の保護された登録状態にだけ保持する。log、Host、MCP の結果、通常のコマンドの出力へ流出させない。

図が決めていない点【提案】:

- `resume` の `start` を渡す時（P-18）。図（`d1a1a17`）は、`resume` に `start?: StartContext` を足した（第 7 版の P-18 の指摘に対応する。Board の指示 `bb-ik6sp0`・`bb-ulldfg`）。図は「複数callbackが必要な場合」に保持するとするが、Server は、登録コマンドが次に callback を待つかを、起こす前には知らない。案: `begin` に `callbackUrl` を渡した登録処理では、全ての `resume`（`callback`・`poll`・`input`）で、新しく発行した state を入れた `start` を渡す。`start.registrationId`・`start.callbackUrl` は `begin` と同じ値とする。応答が `interaction` の `wait.type: callback` の時だけ、その state を有効にして前の state を無効にし、他の応答の時は捨てる。有効な state は常に 1 つ以下である。`callbackUrl` を渡していない登録処理では `start` を渡さない。
- Server は、state・`callbackUrl` を、個別コマンドの `context` の中へ書き足さない。`context` は、個別コマンドが返した値のまま保管して渡す。
- `context` は JSON にできる値に限り、大きさの上限を置く（P-20）。Server は、応答の `context` で、登録処理の記録の `context` を置き換える。
- 登録処理の記録は、Server の memory だけに置き、file へ書かない（P-20）。server の再起動で、途中の登録処理は消える。
- 記録が持つ物: 登録 ID、接続の識別、`scopeId`、対象 command、`credentialRef`、検査済みの `input`、有効な state（1 つ）、待っている入力の `stepId`（1 つ。5.2）、`context`、待ち方、次に起こせる時刻、期限、状態。
- callback の受領の時に Server が確かめる事: state が有効な記録の物と一致する、期限の内である、その記録が callback を待っている。合わない時は、登録コマンドを起こさず、記録を変えない。
- callback は別の HTTP の要求として届くので、MCP の接続と同じ接続である事は確かめられない。結び付けは state だけで行う。`register_status` の側で接続を確かめる（5.2）。
- 登録コマンドの process の env と sandbox（P-6）: `SUPERBASH_CREDENTIAL_ROOT` を渡さない。保存の根を write に足さない。network は、provider との通信に要るので閉じない。

### 5.6 管理キーと target

【設計案】図 3 章・7 章。

- 管理キーは `(scopeId, credentialRef, targetKey)`。
- `target` は、個別側が確認した接続対象の識別値である。Server は、元の入力および登録定義に対応する事を確認し、`scopeId`・`credentialRef`・`targetKey` のキーを決定する。
- 別の接続・別の対象への資格情報の流用は禁止である。
- 実行の時は、接続 context と実行引数から管理キーを確定する。

図が決めていない点【提案】:

- 「元の入力に対応する事」の確かめ方（P-2）。入力の欄がある定義では、欄の値と `target` を比べられる。欄が無い定義（`fields: []`）では、比べる入力が無い。値をそのまま比べると、URL の末尾の `/` などの表記の違いで一致しない。
- `target` から `targetKey` を作る規則と、実行の時に実行引数から同じ `targetKey` を得る方法（P-2・P-12）。登録と実行で同じ値にならないと、登録済みの資格情報を引けない。
- 対象を持たない credential だけが、固定の default の `targetKey` を使う（P-12 の確定: `targetBinding` に `targetArg` を書かないのは、対象を持たない credential だけである）。この節の案と 10 章の【確定】（P-2・P-12）が食い違う時は、【確定】を優先する。
- キーに command 名が入らないので、同じ `credentialRef` を使う葉どうしは同じレコードを受け取る。現行の `CredentialCore.resolve` は「呼んでいる command が同じ時だけ返す」ので、単位が変わる。

### 5.7 scopeId

【設計案】図 7 章。

| 接続 | scopeId |
|---|---|
| `X-Superbash-Project` が明示されている | 既存の合意の共有キー（R7b） |
| 指定が無い | MCP セッション単位（案） |

図が決めていない点【提案】:

- header の値が型に合わない・複数ある時は、セッション単位へ読み替えずに `scope_invalid` で拒否する（現行と同じ）。P-1。
- project の scopeId の文字列は、現行の `project:<名前>` を使う。セッションの scopeId は `session:<MCP セッション ID>`。接頭辞が違うので衝突しない。
- MCP セッション ID が無い接続（stdio など）の扱いは P-4。 確定（P-4）: 今回は HTTP の接続の登録だけを対象にし、セッションが割り当てられていない時は `scope_unbound` とする。stdio の対応は足さない。
- 登録の scopeId は、`register_submit` を受けた時の接続 context で決め、後で決め直さない（5.2）。

### 5.8 保管と CredentialManager

【設計案】図 7 章。

- 保存・配置・検索は、Server の共通の CredentialManager だけが行う。個別側は、対象の検証と利用を担当する。
- `put(scopeId, credentialRef, targetKey, credentials)`、`get(scopeId, credentialRef, targetKey)`。`get` は値、または `NOT_REGISTERED` を返す。

図が決めていない点【提案】（U-2）:

- 置き場は本体（`packages/superbash`、Rust）。保存の根と scope dir の算出は既にある（3.4）。
- project 単位のレコードは `<credential root>/<scope dir>/` の下の file（directory 0700、file 0600、一時 file からの rename）。file 名は本体が決め、入力の文字列をそのまま path に使わない。
- セッション単位のレコードは本体の memory だけに置く。セッションの終了・server の再起動で消える。
- `put` は同じキーの既存レコードを置き換える。失敗した時は途中の内容を残さず、登録の結果を失敗とする。
- 現行の保存 file の移行は決めない（U-3）。

### 5.9 実行時の受渡し

【設計案】図 7 章。

- Server が管理キーを確定して `get` する。登録済みの時、既存の Runner で通常のコマンドを起こし、stdin で資格情報を渡す。
- 未登録の時は `NOT_REGISTERED`。

図が決めていない点【提案】:

- stdin の形（P-27）。図（`b4774e9`）には JSON の形が無い（旧い図には `{credentialRef, credentials}` があった）。案: 1 行の JSON `{"credentialRef":"…","credentials":{…}}` と改行 1 つ。
- 起動の argv の形は変えない。秘密を argv・env に載せない。
- 資格情報を使うと宣言していない葉には stdin を渡さない（現行の `Stdio::null()` のまま）。
- 未登録・scope の誤りの時は、対象の command を起こさない。別の接続・別の対象・host の既存認証へ fallback しない。
- `SUPERBASH_CREDENTIAL_ROOT` を葉へ渡さない。scope dir を sandbox の write に足さない。
- background の実行でも同じ JSON を渡す。現行の background の起動には、stdin を渡す経路が読んだ範囲に無い（U-6）。
- 取得した資格情報の期限切れ・更新の扱いは図に無い（U-10）。

### 5.10 失敗時の結果

図は、`failed`・`cancelled`・`expired`、`NOT_REGISTERED`、`failed` の `reason: string` だけを書いている。次は【提案】として書いた物である。第 11 版で、error の名前を現行の小文字にする事（P-3）、`status` の値の集合（P-14）、個別コマンドの `reason` を固定の安全な error に置き換える事（P-22）、`scope_invalid`（P-1）、`scope_unbound`（P-4）、別の接続に未知の登録 ID と同じ error を返す事（P-25）は確定した。他の個々の code の名前（`registration_failed`・`not_found`・`store_failed`・`invalid_input`）も、第 12 版で、この表の固定の名前を採用すると確定した（`bb-dhnj0g`。既存の code と衝突する時だけ、既存の名前を優先する）。code の名前は、現行の `CredentialErrorCode` の小文字の名前に合わせた（P-3）。

| 条件 | 登録 | 実行 | status・code |
|---|---|---|---|
| header が型に合わない | 登録コマンドを起こさない | 起こさない | `scope_invalid` |
| scopeId を決められない（P-4 の場合） | 登録コマンドを起こさない | 起こさない | `scope_unbound` |
| 初期入力・実行引数が宣言に合わない | 登録コマンドを起こさない | 起こさない | `invalid_input` |
| 登録コマンドを起こせない、応答が検査に通らない | `put` を呼ばない | — | `failed`（`registration_failed`） |
| 個別コマンドが `failed` を返した | `put` を呼ばない | — | `failed`（`registration_failed`） |
| `target` が入力・登録定義に対応しない | `put` を呼ばない | — | `failed`（`registration_failed`） |
| state が合わない callback | 登録コマンドを起こさない。記録を変えない | — | callback の応答は共通の HTML だけ |
| 期限が切れた | 以後、登録コマンドを起こさない | — | `expired` |
| 取り消された | 以後、登録コマンドを起こさない | — | `cancelled` |
| 登録 ID が無い、別の接続からの `register_status`・継続の `register_submit` | 登録コマンドを起こさない | — | `not_found` |
| 継続の `register_submit` の `stepId` が、待っている入力の物と違う・使用済みである | 登録コマンドを起こさない。記録を変えない | — | `invalid_input` |
| 継続の `register_submit` の値が、`input` の画面定義に合わない | 登録コマンドを起こさない。記録を変えない | — | `invalid_input` |
| そのキーに登録が無い | — | 起こさない | `not_registered` |
| 保存・読取ができない | 途中の内容を残さない。完了としない | 起こさない | `store_failed` |

- 結果・画面・log に、入力値、`context`、state、認可コード、取得した値、個別コマンドの `reason` の文・stderr を入れない。
- どの失敗でも、利用者に Token を入力させる経路へ切り替えない（C3）。
- 取消（P-26 の確定）: 共通登録 App から `register_cancel({registrationId})` を呼ぶ。`visibility: ["app"]`。登録 ID を作った接続だけが呼べ、他の接続には登録 ID が無い時と同じ結果を返す。取り消した後、登録コマンドは起こさず、登録処理の記録の `context`・`password` 型の値を捨てる。結果の形（確定。`bb-dhnj0g`）: `{registrationId, status: "cancelled"}`。

## 6. 責務の境界

「担当しない」の列のうち、保存・保存先・scope の決定と Token の手入力は【合意】（C1〜C3）、コードの直接の読込みは【合意】（C6）による。他は【設計案】による。

| 主体 | 担当する | 担当しない |
|---|---|---|
| 個別コマンド（manifest） | `register` の宣言（`credentialRef`・`screen`・`submit` の論理コマンド名） | 画面の HTML・JS、実行コードの file のパスの指定 |
| 個別コマンド（登録コマンド） | 対象の検査、認可 URL の構成、client 情報の解決、provider への HTTP のアクセス、認可結果の取得と検証、provider に固有の検証、サービスに固有の権限候補の定義（`input` の画面定義）と選択値の検証、`target` と資格情報を応答で返す事 | 保存・配置、保存先の選択・参照、scopeId・targetKey の決定、state の発行と照合、期限・取消、画面の HTML の生成、browser・Host の制御 |
| 個別コマンド（通常の実行） | 対象の検証、stdin で受け取った資格情報の利用 | 保存先の選択・検索・配置、資格情報の取得 |
| 共通側（Server） | 初期画面と、`input` の画面定義からの追加入力の画面の生成、入力の検証（画面定義との照合）、登録 ID・state・`stepId` の発行と照合、Runner での登録コマンドの起動、応答の検査、callback の受領と照合、二重実行の防止、期限、取消、途中状態の保管、キーの確定、`put`・`get`、stdin での受渡し | provider に固有の分岐・認可先の知識、権限候補・scope の知識と選択値の意味の検証、provider への HTTP のアクセス、本体への個別コードの読込み |
| 共通 App | 初期入力・追加入力・認可待ち・完了・失敗の表示、`register_submit`・`register_status` の呼出し、認可 URL の表示の Host への要求（I/F は未確定。P-30） | 個別コマンドの呼出し、個別コマンドの HTML・JS の実行、外部サイトの埋込み |
| 利用者 | 初期設定の入力、追加入力の選択、公式の画面での承認 | Token・認可コードの入力 |

## 7. 変更箇所（【提案】。実装はこの文書の対象外）

| 所在 | 現行 | 変更 |
|---|---|---|
| `toolconfig.schema.json`、`config.rs` | `register` に `available`・`unavailable_reason`・`submit`・`screen` | `register.credentialRef` と、実行する側の宣言 `targetBinding`（P-12）、5.3 の検査を足す |
| `apps.rs` の `plan_submit` | `submit.command` の葉を解決し、固定の引数と、値の 1 行の JSON の stdin を組み立てる | 葉の解決はそのまま使う。stdin を `RegistrationRequest`（`op: begin`）にする |
| `server.rs` の `submit` | `run_scoped_stdin` を 1 回呼び、成否だけを返す | 登録処理の記録を作り、応答の `RegistrationStep` を検査して、`{registrationId, status, action?}` を返す。`completed` の時に `put` する。`input` の時は `stepId` を発行し、画面定義から追加入力の画面を作る。継続の `register_submit`（`registrationId`・`stepId`・`values`）を受け、`op: resume`・`event.type: input` で登録コマンドを起こす |
| 本体に新設 | 無い | 道具 `register_status`・`register_cancel`（どちらも app 専用。`visibility: ["app"]`）、登録処理の記録（memory だけ）、state の発行と照合、期限、二重実行の防止 |
| 本体に新設（#88 と重なる） | 無い | HTTP の callback endpoint（候補 `GET /credential/callback`）。応答は共通の HTML だけ |
| `exec.rs` の `Runner`、`wrapper/run.js` | 葉を起こす。stdio は引き継ぐ | 起動の形は変えない。登録コマンドの stdout を Server の中だけで扱う経路、timeout、出力の上限を足す。個別コードの読込みは足さない |
| `mcp-app/register.js`、`apps.rs` の test | 初期画面の表示、`register_submit`、結果の文の表示 | 追加入力・認可待ち・完了・失敗の表示の切替、追加入力の再送、認可 URL の表示の Host への要求（I/F は未確定。P-30）、`register_status` の呼出しを足す |
| 本体に新設 | 無い | CredentialManager（`put`・`get`） |
| `server.rs` の `call`、`exec.rs` の `Runner` | stdin は null。env で場所を渡す | 資格情報を使う葉は、起動の前に `get` し、stdin で渡す。未登録は起こさない |
| `exec.rs:395-420`（background） | stdin を渡す経路が無い | 足す |
| `exec.rs:258-292` | `SUPERBASH_CREDENTIAL_ROOT` を渡し、scope dir を write に足す | どちらもやめる |
| `sandbox.rs` の profile | read の制限が見つかっていない | 保存の根を個別コマンドの read から外すかを決める（P-6） |
| scope の決定 | header だけ | 指定が無い時に MCP セッション ID を使う。呼出し処理へ ID を届ける経路が要る（U-5） |
| 通常の実行の入口（`server.rs` の `call`）、`tools/list` | この表の他の行を除き、変更の対象にしない | 一覧のフィルタは変えない。登録専用の要求（`RegistrationRequest`）を、通常の実行の入口から渡す経路を足さない（5.4） |
| 個別コマンドの package | 登録コマンドは値を受けて保存する（例: Gitea）。GitHub・npm には登録の定義が無い | 登録コマンドを `op` で呼び分ける形にし、保存をやめる。通常の実行は stdin の資格情報を読む。command ごとの移行は #89 の対象外（図: GitHub は #46、npm は #49） |
| 既存の test | `exec_project_env.rs`・`sandbox_credential_scope.rs`・`gitea_scope_e2e.rs` が、現行の env・write・葉での保存を固定している | 期待結果が変わるので書き換えが要る |

依存関係:

- callback 型の登録は、callback endpoint と、その到達経路（#88）に依存する。poll 型の登録、`begin` で終わる登録、`get`、実行時の受渡しは、callback endpoint が無くても確かめられる。
- 個別 command の移行は、5.4 の型と 5.9 の stdin の形に依存する。
- 5.6 の `targetKey` の規則が決まらないと、登録した資格情報を実行の時に引く処理は実装できない。

## 8. 実証条件と試験条件

### 8.1 図の実証条件との対応

図 8 章の 5 つは、どれも未実施である（図も「現時点で外部認可の実動や個別実装完了を主張しない」としている）。

| 図 8 章の条件 | この文書の試験条件 | 状態 |
|---|---|---|
| 現行 Runner で 3 種の合成登録コマンドを論理名から起動し、開始と継続を stdin で指定、stdout の型付き応答を Server 内へだけ保持。直接コード読込みなし | T-05〜T-08、T-13〜T-18、T-33、T-48、T-49 | 未実施 |
| MCP App で、初期画面→公式リンクを開く→認可待ち→完了・失敗の遷移。実 Bantou Host の認可 WebView の開閉・Server tool・リソース I/F、実 WebView からの callback の到達・npm の poll の完了での自動復帰。現在の Host 契約との違いの解消と、3 provider の公式画面の実際の検証 | 画面の遷移は T-09〜T-12、T-52。実 Host・実 WebView・Host 契約・provider の公式画面は 8.4 | 未実施 |
| URL 入力後の、個別コマンドからの追加入力定義を、共通 App で表示・選択・再送し、個別側で選択肢の検証の後に認可 URL を発行する。Gitea 型 callback・GitHub 型複数 callback・npm 型 polling を各合成サービスで通す。別接続・state 不一致、重複、期限・取消、不正 Token、callback 未到達。正しい結果だけ共通保管 | T-13〜T-26、T-43〜T-47、T-50、T-51 | 未実施 |
| 合成の password で、登録専用の `register_submit` の送信の時に、Host・Center・Server の履歴・確認表示・ログ・通常 MCP 応答・モデルへ混入しない事、他の step・接続から使えない事、終了・取消・期限の時の一時状態の破棄、永続保存への混入なし。Token・code・途中状態・stderr も通常 MCP 応答、モデル、ログ、別接続へ露出させない。App から送る初期入力は Token なし | T-27〜T-30、T-53〜T-55。Host・Center の履歴・確認表示・ログは 8.4 | 未実施 |
| 取得結果の保管・別接続分離・対象コマンドへの受渡し。各 provider 実物の前提も証拠として明記 | T-31〜T-42。provider 実物の前提は 8.4 | 未実施 |

### 8.2 合成の構成

合成の toolset、合成の登録コマンド、合成の認可先、合成の値だけを使う。実在の provider・実の秘密は使わない。契約（9・10 章の【確定】）は Sam の技術レビューで承認された（`bb-dhnj0g`。本人の ADR 合意とは別）。

合成の認可先:

- i0（callback 型）: 認可の要求を受けると、指定の callback URL へ、state と合成の code を付けて戻す。拒否を返す設定にもできる。交換で、長さの決まった合成の token を返す。
- i1（poll 型）: 開始の要求に、合成の login の URL と照会の URL を返す。照会は、決めた回数まで「未完了」を返し、その後に合成の token を返す。

合成の command（どれも `register.submit.command` で自分の登録コマンドを指す。登録コマンドは、起きた回数、受けた `op` と key の一覧、env の名前の一覧を、試験が読める所へ記録する）:

- `probe-direct`: `credentialRef: probe`、欄は `target`（text、必須）。`begin` で、外部認可を経ずに `completed`（`target` は入力の値、`credentials` は key `secret` の合成の値）を返す。
- `probe-cb`: `credentialRef: probe-c`、欄は `target`。`begin` で `interaction`（i0 の URL、`wait: callback`、`context` は合成の印）を返す。`resume` で、受けた `context` の印を記録し、i0 で交換して `completed` を返す。拒否の時は `failed` を返す。
- `probe-cb2`: `credentialRef: probe-c2`、欄は無い。`begin` と 1 回目の `resume` で `interaction`（`wait: callback`）を返し、2 回目の `resume` で `completed` を返す。
- `probe-poll`: `credentialRef: probe-p`、欄は無い。`begin` で i1 を呼び、`interaction`（`wait: poll`）を返す。`resume` で i1 へ照会し、未完了なら `pending`、token があれば `completed` を返す。
- `probe-input`: `credentialRef: probe-i`、欄は `target`。`begin` で `input`（画面定義は title と欄 `perm`。候補は p1・p9。候補の表し方は図の `InputField` による。`context` は合成の印）を返す。`resume`（`event.type: input`）で、受けた `context` の印と `values` の key を記録し、`perm` が p1 なら `interaction`（i0 の URL、`wait: callback`）を返し、p9 なら `failed` を返す（p9 は、画面定義の上では通るが、登録コマンドが対象との照合で認めない値）。その後の `resume`（callback）は `probe-cb` と同じ。
- `probe-pw`: `credentialRef: probe-w`、欄は `target`。`begin` で `input`（画面定義は title と、`password` 型の必須の欄 `pw`。`context` は合成の印）を返す。`resume`（`event.type: input`）で、`values` の key と、`pw` の値が合成の password と一致したかどうかだけを記録し（値そのものは記録しない）、`completed`（`target` は入力の値、`credentials` は key `secret` の合成の値）を返す。設定で、`credentials` に `pw` の値を入れて返す事、`failed` を返す事、`pending` を返す事もできる。
- `probe-nofield`: `credentialRef: probe-nf`（この command と `probe-use-nofield` だけが使う）、欄は無い。`begin` で `completed`（`target` は t7、`credentials` は key `secret` の合成の値）を返す。
- `probe-fail`: `begin` で `failed` を返す。
- `probe-bad`: 検査に通らない応答を返す（設定で切り替える）: 知らない `kind`、`credentials` の無い `completed`、JSON で無い行、2 行、0 で無い終了 code、上限を超える出力、時間切れ、入力と違う `target`、型に合わない `screen` を持つ `input`。
- `probe-use`: 資格情報 `probe` を使う通常の葉。argv の個数、stdin の JSON の key の一覧、各値の長さだけを出力し、保存の根への書込みを試みて成否だけを出力する。
- `probe-use2`: `probe-use` と同じ資格情報 `probe` を使う別の葉。
- `probe-use-nofield`: 資格情報 `probe-nf` を使う通常の葉。`targetBinding` の `credentialRef` は `probe-nf` で、`targetArg` を持つ。出力は `probe-use` と同じ。
- `probe-none`: 資格情報を使わない葉。stdin に入力があるかだけを出力する。

接続:

- a1・a2: header `proj-a`（別々の MCP セッション）
- b1: header `proj-b`
- n1・n2: header 無し（別々の MCP セッション）
- x1: 型に合わない header

「登録（接続、command、入力）」は、`register_tool` で URI を得て、`register_submit` を呼び、要る時は追加入力の再送、認可先での承認、`register_status` を経て、`completed` か失敗が返るまでを指す。

### 8.3 試験条件

| 番号 | 手順 | 期待結果 | 項目 |
|---|---|---|---|
| T-01 | 登録入口の道具を `{command: probe-direct}` で呼ぶ | 結果は動的な画面取得 URI。登録コマンドは起きない | 5.1 |
| T-02 | `resources/read(ui://superbash/register)` | 共通 App の HTML・JS。command ごとの画面の内容を含まない | 5.1 |
| T-03 | T-01 の URI を `resources/read` する | `register.screen` の title・欄を含む HTML。宣言に無い入力欄は無い。登録コマンドは起きない | 5.1 |
| T-04 | `register` 宣言の無い command を指す URI を `resources/read` する | 画面を返さない | 5.1 |
| T-05 | a1 で `probe-direct` に `register_submit`（target=t1） | 登録コマンドが 1 回起きる。stdin は 1 行の JSON で、`op` は `begin`、`input` の key は `target` だけ、`context` の key は `registrationId`・`state`（`callbackUrl` は任意）。結果は `completed` | 5.2、5.4 |
| T-06 | T-05 の登録コマンドの起動の argv | 現行と同じ形（command 名と引数の JSON）。file のパス・秘密が無い | 5.3、5.4 |
| T-07 | 本体の process が読み込んだ file を、T-05 の前後で比べる | 個別コマンドの package の code が、本体の process に読み込まれていない | 5.3 |
| T-08 | a1 で、宣言に無い欄を付けて／必須の欄を欠いて `register_submit` | `invalid_input`。登録コマンドは起きない。誤りの文に値が無い | 5.2 |
| T-09 | 共通 App で `probe-cb` の初期画面から登録を開始する | 認可待ちの表示になる。URL を開く操作は、Host への表示の要求 1 つになる（要求の I/F は P-30 の決定による）。共通 App の iframe への外部サイトの埋込みが無い。Token を入力する欄が無い | 5.2 |
| T-10 | T-09 の後、i0 で承認し、共通 App が `register_status` を呼ぶ | 完了の表示になる。表示に資格情報の値が無い | 5.2 |
| T-11 | i0 を拒否の設定にして T-09・T-10 を行う | 失敗の表示になる。Token を入力する画面・欄は出ない | 5.2、5.10 |
| T-12 | `probe-poll` で T-09 と同じ操作を行う | 認可待ちの表示の後、`register_status` の繰返しで完了の表示になる | 5.2 |
| T-13 | a1 で `probe-cb` に `register_submit`（target=t1） | 結果は待機中で、`action` の URL は登録コマンドが返した i0 の URL。結果に `context` の印・state が無い。`put` は呼ばれていない | 5.2、5.4 |
| T-14 | T-13 の後、i0 が callback URL へ戻す前に `register_status` を呼ぶ | 待機中。登録コマンドは起きない | 5.2 |
| T-15 | T-13 の後、i0 で承認し、`register_status` を呼ぶ | 登録コマンドが 1 回起きる。`op` は `resume`、`event.type` は `callback`、`context` の印は `begin` が返した物と同じ。結果は `completed` | 5.2、5.4、5.5 |
| T-16 | a1 で `probe-cb2` を登録する | `interaction` が 2 回返り、2 回の callback の後に `completed`。2 回目の認可で使われた state は 1 回目と違う。1 回目の state での 2 度目の callback は受け付けない | 5.5 |
| T-17 | a1 で `probe-poll` に `register_submit` の後、`retryAfterMs` より前に `register_status` を呼ぶ | 待機中。登録コマンドは起きない | 5.2、5.4 |
| T-18 | T-17 の後、`retryAfterMs` を過ぎてから `register_status` を繰り返す | 1 回の呼出しにつき登録コマンドは多くて 1 回起きる。`op` は `resume`、`event.type` は `poll`。i1 が未完了の間は待機中、token を返した後は `completed` | 5.2、5.4 |
| T-19 | T-13 の後、違う state を付けた callback を送る | 登録コマンドは起きない。記録は変わらない（後の正しい callback で完了できる）。callback の応答は共通の HTML だけ | 5.5、5.10 |
| T-20 | T-15 の後、同じ state の callback をもう 1 度送る | 登録コマンドは起きない。`put` は増えない | 5.5 |
| T-21 | T-13 の後、callback の到着の後に `register_status` を 2 つ同時に呼ぶ | 登録コマンドは 1 回だけ起きる | 5.2 |
| T-22 | T-13 の後、期限を過ぎてから callback を送り、`register_status` を呼ぶ | `expired`。登録コマンドは起きない。`put` は呼ばれない | 5.2、5.10 |
| T-23 | T-13 の後、取り消してから callback を送る（`register_cancel({registrationId})`） | `cancelled`。登録コマンドは起きない。`put` は呼ばれない | 5.2、5.10 |
| T-24 | i0 が不正な token を返す設定で `probe-cb` を登録する | 登録コマンドが `failed` を返し、結果は `failed`。`put` は呼ばれない | 5.4、5.10 |
| T-25 | T-13 の後、callback を送らずに `register_status` を期限まで繰り返す | 待機中の後に `expired`。成功にならない | 5.2 |
| T-26 | callback URL を渡していない登録処理で、登録コマンドが `wait: callback` を返す | `failed` | 5.4 |
| T-27 | T-13 の後、b1 が a1 の `registrationId` で `register_status` を呼ぶ | 登録 ID が無い時と同じ結果。登録コマンドは起きない。a1 の登録処理は変わらない | 5.2、5.5 |
| T-28 | T-05・T-15・T-18 の、道具の結果、共通 App へ渡る値、server の log | 合成の token・code・state・`context` の印が無い | 5.5、5.10 |
| T-29 | 登録コマンドが stderr へ合成の印を書く設定で T-05 を行う | 道具の結果・共通 App へ渡る値・log に印が無い | 5.4 |
| T-30 | a1 で `probe-fail` を登録する／`probe-bad` の各設定で登録する | どれも `failed`。`put` は呼ばれない。個別コマンドの `reason` の文は結果に無い。Token を入力する画面・欄は出ない | 5.4、5.10 |
| T-31 | T-05 の後、a1 で `probe-use`（対象 t1） | stdin に 1 行の JSON。`credentials` の key は `secret` だけで、値の長さは登録コマンドの返した値と一致 | 5.9 |
| T-32 | T-05 の後、a2 で `probe-use`（対象 t1） | T-31 と同じ（project の中の共有） | 5.7 |
| T-33 | T-05 の後、b1 で `probe-use`（対象 t1） | `not_registered`。葉は起きない | 5.6、5.7 |
| T-34 | T-05 の後、a1 で `probe-use`（対象 t2） | `not_registered`。t1 の値は渡らない | 5.6 |
| T-35 | T-05 の後、a1 で `probe-use2`（対象 t1） | T-31 と同じ値を受け取る（単位は credentialRef） | 5.6 |
| T-36 | n1 で登録（`probe-direct`、target=t1）し、n1 と n2 で `probe-use`（対象 t1） | n1 は値を受け取る。n2 は `not_registered` | 5.7 |
| T-37 | T-36 の後、a1 で `probe-use`。T-05 の後、n1 で `probe-use`（どちらも他方の登録を行っていない状態） | どちらも `not_registered`（セッションと project の間で渡らない） | 5.7 |
| T-38 | T-36 の後、n1 を切って繋ぎ直す。T-05 の後、server を再起動する | n1 は `not_registered` で、保存の根に n1 の値の file が無い。a1 は値を受け取る | 5.8 |
| T-39 | x1 で `register_submit`、x1 で `probe-use` | どちらも `scope_invalid`。登録コマンドも葉も起きない | 5.7、5.10 |
| T-40 | T-05 の登録コマンドの env、T-31 の葉の env・argv。`--sandbox` で、登録コマンドと葉が保存の根へ書く | env に `SUPERBASH_CREDENTIAL_ROOT` が無い。argv に合成の値が無い。書込みは失敗する | 5.5、5.9 |
| T-41 | 保存の根を書けない状態にして、a1 で登録（`probe-direct`、target=t4） | 登録コマンドは `completed` を返すが、結果は失敗。途中の file が残らない。後の実行は `not_registered` | 5.8、5.10 |
| T-42 | T-05 の後、a1 で `probe-none`。T-31 を background の実行で行う | `probe-none` の stdin に入力が無い。background でも T-31 と同じ | 5.9 |
| T-43 | a1 で `probe-input` に `register_submit`（target=t1） | 登録コマンドが 1 回起きる（`op` は `begin`）。結果は入力待ちで、`stepId` を持つ。追加入力の画面は、登録コマンドが返した画面定義の title・欄だけを含み、共通側が作った物である。結果に `context` の印・state が無い。`put` は呼ばれていない | 5.2、5.4 |
| T-44 | T-43 の後、a1 で `register_submit`（T-43 の `registrationId`・`stepId`、values は perm=p1） | 登録コマンドが 1 回起きる。`op` は `resume`、`event.type` は `input`、`values` の key は `perm` だけ、`context` の印は `begin` が返した物と同じ。結果は待機中で、`action` の URL は登録コマンドが返した i0 の URL。その後、T-15 と同じ手順で `completed` | 5.2、5.4、5.5 |
| T-45 | T-43 の後、違う `stepId` で／画面定義に無い欄を付けて／必須の欄を欠いて `register_submit`。T-44 の後、T-43 の `stepId` でもう 1 度 `register_submit` | どれも `invalid_input`。登録コマンドは起きない。記録は変わらない。誤りの文に値が無い | 5.2、5.10 |
| T-46 | T-43 の後、a1 で `register_submit`（perm=p9） | 登録コマンドが `failed` を返し、結果は `failed`。`action` の URL は返らない。`put` は呼ばれない | 5.4、5.10 |
| T-47 | T-43 の後、b1 が a1 の `registrationId`・`stepId` で `register_submit` | 登録 ID が無い時と同じ結果。登録コマンドは起きない。a1 の登録処理は変わらない | 5.2、5.5 |
| T-48 | 通常の実行の入口（道具の呼出し）から、`probe-cb` の登録コマンドの葉を呼ぶ。引数に `op`・`input`・`context` の名前の値を入れた呼出しも行う | 登録コマンドの stdin に `RegistrationRequest` が渡らない。登録処理の記録・登録 ID・state が作られない。`put` は呼ばれない。結果に合成の token・`context` の印が無い | 5.4 |
| T-49 | `tools/list` と command の一覧を、基点の版と比べる | 既存の command の一覧とフィルタは基点と同じで、既存の葉の出方（出る・出ない）は変わらない。足した `register_status`・`register_cancel` は app 専用（`visibility: ["app"]`）で、既存の visibility の経路で扱い、model に公開する道具にならない。5.2 が定める `register_submit` の引数の他に、登録専用の要求を通常の実行の入口で受ける道具・引数は増えていない | 5.4 |
| T-50 | `probe-input` の画面定義の title・label に、HTML の tag と script の文字列を入れて T-43 を行う | 追加入力の画面では文字として表示される。script は実行されない。共通 App の文書へ HTML の文字列として挿し込まれない | 5.2 |
| T-51 | T-44 の `resume`（`event.type: input`）で、登録コマンドが受けた stdin の key を記録する。その後、`begin` で渡した state を付けた callback と、`resume` の `start` で渡した state を付けた callback を、この順に送る | `resume` の stdin に `start` があり、`start.state` は `begin` の state と違う。`context` は登録コマンドが返した印だけで、Server の state・`callbackUrl` を含まない。`begin` の state の callback では登録コマンドは起きず、記録は変わらない。`start` の state の callback では登録コマンドが 1 回起きる | 5.5 |
| T-52 | 合成の Host（表示の要求を記録する）で T-09・T-10、T-12、T-43 を行う | `register_status` の結果が完了・失敗・入力待ちになった後、利用者の操作無しで、共通 App の表示が次の画面（完了、失敗、追加入力）へ進む。結果の `status` だけで、認可の画面を閉じてよい時を判断できる。結果の `action` が新しい URL に変わる時も、前の認可の画面を閉じる、または新しい URL へ切り替える要求が記録される。実 Host が WebView を閉じる・切り替える事は未実証で、この試験では確かめない（8.4） | 5.2 |
| T-53 | a1 で `probe-pw` に `register_submit`（target=t1）。その後、a1 で `register_submit`（その `registrationId`・`stepId`、values は pw=合成の password） | 1 回目の結果は入力待ちで、追加入力の画面は `password` 型の欄を含む。2 回目で登録コマンドが 1 回起き（`op` は `resume`、`event.type` は `input`）、`pw` の値は合成の password と一致する。結果は `completed`。2 回の道具の結果・共通 App へ渡る値・画面の HTML・server の log に、合成の password が無い。保存したレコードに合成の password が無い | 5.2、5.4、5.8 |
| T-54 | T-53 の 1 回目の後、b1 が a1 の `registrationId`・`stepId` で／a1 が違う `stepId` で、合成の password を付けて `register_submit`。T-53 の後、同じ `stepId` でもう 1 度 `register_submit`。`probe-input` の `stepId`（`password` 型の欄が無い画面）に `pw` の値を付けて `register_submit`。初期の `register_submit({uri, values})` の `values` に `pw` を付ける。通常の実行の入口から、`probe-pw` の登録コマンドの葉を、引数に `pw` を入れて呼ぶ | 最初の 5 つでは登録コマンドが起きない。断る時の結果は 5.10 による。最後の 1 つは T-48 と同じで、登録コマンドの stdin に `RegistrationRequest` が渡らない。どの結果・誤りの文・log にも合成の password が無い。a1 の登録処理は変わらない | 5.2、5.4、5.10 |
| T-55 | `probe-pw` が `pending` を返す設定で T-53 の 2 回目まで行い、その後に期限を過ぎさせる／取り消す（`register_cancel({registrationId})`）。`failed` を返す設定で T-53 を行う。`credentials` に `pw` の値を入れて返す設定で T-53 を行う | 期限・取消・失敗の後、登録処理の記録に合成の password が無い（試験用の検査口で確かめる）。以後の `register_submit`・`register_status` で登録コマンドは起きない。`credentials` に `pw` の値を入れた応答の結果は `failed` で、`put` は呼ばれない | 5.2、5.5、5.10 |
| T-56 | `probe-pw` が、`credentials` に `target` の欄の入力の値（t1。`password` 型で無い欄の値）と同じ値を入れて返す設定で T-53 を行う | 結果は `completed`。`put` は 1 回呼ばれる（通常の入力と同じ値は拒否しない。拒否するのは `password` 型で受けた値との一致だけ） | 5.2、5.4 |
| T-57 | a1 で `probe-nofield` を登録する。その後、a1 で `probe-use-nofield`（対象 t7）と `probe-use-nofield`（対象 t8） | 対象 t7 は値を受け取る。対象 t8 は `not_registered`（欄の無い定義でも、`targetKey` は default にならず、登録コマンドが返した `target` から作られる。登録と実行は同じ `credentialRef`（`probe-nf`）を使う） | 5.6 |
| T-58 | `X-Superbash-Project` が無く、MCP セッションが割り当てられていない HTTP の要求で、`register_submit` と `probe-use` を呼ぶ | どちらも `scope_unbound`。登録コマンドも葉も起きない | 5.7、5.10 |
| T-59 | T-13 の後、b1 が a1 の `registrationId` で `register_cancel`。その後、a1 が `register_cancel`、`register_status`、callback の順に行う | b1 の結果は登録 ID が無い時と同じで、a1 の登録処理は変わらない。a1 の `register_cancel` と、その後の `register_status` の結果は `cancelled`。登録コマンドは起きない。`put` は呼ばれない | 5.2、5.10 |

### 8.4 期待結果を決めていない条件・この試験条件で確かめられない事

- 登録コマンドを通常の実行の入口から起こした時に、葉が返す終了 code と出力の文（T-48 は、登録が始まらない事と、秘密が出ない事だけを確かめる）。
- 登録と実行で表記だけが違う対象の正規化（P-2・P-12 の確定: 両方で一致する規則を個別仕様で固定する）。規則は個別仕様の側にあり、この文書の合成の構成では t1 などの同じ文字列だけを使う。`targetBinding` の宣言の形は確定した（P-12）。
- 葉・登録コマンドが保存の根を **読む** 試み、sandbox が無効な時の T-40（P-6）。
- stdio の接続（P-4・U-15 の確定: 今回の対象外。試験条件に入れていない）。HTTP の MCP セッション ID を呼出し処理から取れる事は未実証である（U-5）。
- T-07 の確かめ方（本体が読み込んだ file を観測する方法）。
- 期限・照会頻度・回数の上限の値（#88 の実証で決める）。
- 5.10 の code の名前が既存の code と衝突するかの照合（衝突する時だけ既存の名前を優先する。照合は未実施）と、`action` の形。
- 実 Bantou Host の認可用 WebView の開閉・Server tool・リソース I/F の動作、実 WebView から callback endpoint への到達、callback・poll の完了の後の共通 App への自動の復帰。合成の構成では確かめられない。`action` が新しい URL に変わる時に、実 Host が前の WebView を閉じる・切り替える事も未実証である（T-52）。
- Bantou の Host の現行の契約（PR #212。既定の browser を開く openExternal）と WebView の前提の食い違いの解消。Bantou の側の作業で、この文書の対象外である。
- Gitea・GitHub・npm の公式の画面が、認可用 WebView の中で動くか（図 8 章「3providerの公式画面を実際に検証する」）。
- Host・Center の側で、`password` 型の値が、確認表示・ツール履歴・通信 log・model へ出ない事（図 6.4、図 8 章）。合成の構成が確かめるのは Server の側（T-53〜T-55）だけである。図は、実証条件に合格するまで、本番の password の受付を許可しないとしている。
- `password` 型の値の保持（P-31 の確定）: 同じ発行の再送の間は、個別の `context` に必要な一時の値を保持し、終了の時に破棄する。合成の構成が確かめるのは、完了・失敗・取消・期限での破棄（T-55）だけである。
- 各 provider の実物の前提（図 4〜6 章: Gitea の client 設定、GitHub App の設定、npm の Token の実利用の条件）。個別対応の範囲で、この文書の試験条件に入れていない。

## 9. 未確定・未確認

| 番号 | 内容 |
|---|---|
| U-2 | 5.8 の置き場（本体の Rust）、file の形式、セッション単位を memory だけにする事。 【確定】project の単位は、既存の server の credential root を使う。セッションの単位は memory に置く。 |
| U-3 | 現行の保存 file（例: Gitea）を新しいレコードへ移すか、登録し直しにするか。 【確定】旧い保管は勝手に移行しない。新しい契約の登録を使う。 |
| U-4 | `SUPERBASH_PROJECT`・`SUPERBASH_PROJECT_STATE` を葉へ渡し続けるか。現行の wrapper と振り分けの file は、状態の env が無い時に `missing` を入れている（`run.js:137`、`dispatch.mjs:33`）。資格情報以外の用途は確認していない。 【確定】既存の、秘密で無い project の env は渡し続ける。 |
| U-5 | 呼出し処理から MCP セッション ID を取れるか。`for_session()` で session ごとの値を持てる事までは読んだ。 【確定】HTTP のセッション ID を取れる事は、実証で確かめる（未実証）。 |
| U-6 | background の実行へ stdin を渡す経路の足し方（現行は読んだ範囲に無い）。 【確定】指示の語は「backgroundなしbounded step」である。確定（`bb-dhnj0g`）: 登録の step（登録コマンドの 1 回の起動）だけを、background にしない、上限時間のある同期の実行とする。通常の実行の background は既存の動作を維持し、資格情報を stdin で渡す（T-42 は維持する）。 |
| U-7 | credential-register-tool.md の失効した記述を、その文書の側で直すか。この文書は直していない。 【確定】旧い #81 の記述は、明示して superseded とする。この文書の 4 章の【失効】がその明示である。credential-register-tool.md の本文は、この版でも直していない。 |
| U-9 | 第 7 版が挙げた #88 の草案（`1c222ea`）と図の不一致（旧 P-15）は、旧い草案に対する物である。#88 は `f99de419` で協調型へ更新済みである（Board の指示 `bb-ik6sp0` の記載による）。`f99de419` の全文と図（`b4774e9`）の突き合わせは、この文書ではしていない。 |
| U-10 | 取得した資格情報の期限切れ・更新・取消しの扱い。図に無い。 【確定】provider の期限・refresh は、#99・#100・#101 の個別の定義で扱う。期限の失効を成功として扱わない。 |
| U-12 | client の設定（OAuth Application・GitHub App）の置き場。図は、個別コマンドが保持する設定知識とし、資格情報の保存先とは別としている。この文書は決めない。 【確定】provider の設定は個別仕様で決める。 |
| U-14 | 現行の Runner の stdout の取込みで、登録コマンドの応答を通常の出力から分離できるか。図も未実証としている。現行の `run_scoped_stdin` が stdout をどう扱うかは、この版では読み直していない。 【確定】Runner での非露出は、試験で実証する（未実証。T-28・T-29）。 |
| U-15 | callback endpoint を、MCP と同じ HTTP の server に置くか。stdio の接続の時に callback 型を使えるか。 【確定】既存の HTTP の server に `/credential/callback` を定義する。stdio は対象外。 |

（U-1・U-8・U-11・U-13 は、図の `c57601e` で決まった、または P の項目へ移したので、欠番にした。）

## 10. 図への提案（Sam へ。図はこの文書では変更していない）

番号は旧い版から引き継いだ。P-5・P-7・P-9・P-10・P-16・P-24 は、図の更新で対象が無くなった、または他の項目に入れたので、取り下げた。P-25〜P-27 は第 7 版で足した。第 8 版では、P-15 を取り下げ、P-18・P-23 を書き直し、P-28〜P-30 を足した。第 9 版では、P-31 を足した。第 10 版では、P-13・P-31 を書き直した。第 11 版では、各項目の「作成者の案」の欄に【確定】を書き足した。第 12 版では、Board の指示 `bb-dhnj0g` の分（U-6、P-12、P-20、P-21、P-23、P-31）を直した。【確定】は、Board の指示 `bb-gi7e7h`（送り主 sam-http）が、第 10 版（`da5bf33`）の最終レビューでの Sam の技術判断として伝えた内容である。確定と合わない案には【取下げた案】を付けた。図（`b4774e9`）は変わっていないので、確定した内容のうち図に無い物は、この表が出所である。

| 番号 | 図に無い点・現行と合わない点 | 作成者の案 |
|---|---|---|
| P-1 | header が型に合わない・複数ある時の scopeId | セッション単位へ読み替えずに拒否（`scope_invalid`） 【確定】型に合わない header・複数の header は `scope_invalid` で拒否する。 |
| P-2 | `target` が「元の入力および登録定義に対応する」事の確かめ方と、`targetKey` を作る規則。欄の無い定義（図 5.1・6.1）では、比べる入力が無い | 【取下げた案】欄がある定義は、対象を指す欄を宣言で 1 つ選び、決めた正規化（そのまま／URL の scheme と host）の後で `target` と比べる。欄が無い定義は、`targetKey` を固定の default にし、`target` はキーに使わない 【確定】登録の後の `target` は、個別側が認証・選択した対象で、共通側が scope と照合してキーにする。GitHub・npm のように欄が無い定義でも default に潰さない。default にするのは、対象を持たない credential だけである。正規化は、登録と実行の両方で一致する規則を個別仕様で固定する（T-57）。 |
| P-3 | `NOT_REGISTERED` と、現行の code の名前 `not_registered`。5.10 の他の名前 | 外へ出す名前は現行の小文字にする 【確定】現行の小文字の error の名前を使う。 |
| P-4 | MCP セッション ID が無い接続（stdio など）で、header も無い時 | 拒否（`scope_unbound`）。または server の process を 1 セッションと見なす 【確定】今回は HTTP の接続の登録だけを対象にする。セッションが割り当てられていない時は `scope_unbound`（T-58）。stdio の対応は足さない。「server の process を 1 セッションと見なす」案は取り下げた。 |
| P-6 | 個別コマンドが保存先を参照しない事の強制。現行の sandbox の profile に read の制限が見つかっていない。sandbox が無効な時は強制できない | sandbox で、葉と登録コマンドの両方について、保存の根の read・write を拒否する。無効な時は「場所を渡さない」までとする 【確定】個別コマンドへ保存先を渡さない。既存の sandbox で、保存の根が露出しない事と権限の制限を実証する。sandbox の新設はしない。左の案の「read・write を拒否する」が既存の sandbox の設定で成り立つかは未実証で、成り立たない時に規則を足す事は確定の範囲に無い。 |
| P-8 | `register_command` への名前の変更の時期と、旧名 `register_tool` を残すか | 【取下げた案】この I/F の実装と同じ時に変え、旧名は残さない 【確定】実装の名前は `register_tool` のままにする。`register_command` は図の意味上の名前で、改名は今回しない。 |
| P-11 | `credentials: Record<string, unknown>` の値の型と key の名前 | 【取下げた案】値は文字列に限る。key の名前は個別コマンドが決め、同じ `credentialRef` を使う葉と揃える 【確定】`credentials` は JSON の値の object とする。具体の型は個別仕様が決める。 |
| P-12 | 実行する側の宣言。図 7 章は「実行引数から管理キーを確定」とするが、葉が使う `credentialRef` と、対象を指す実行引数を示す宣言が無い | 葉の command の要素に `credentialRef`（1 つ）と、対象を指す実行引数の名前（任意）を書く。名前が無い葉は default の `targetKey` を使う 【確定】`targetBinding` は、対象の command が参照する `credentialRef` と、実行引数の対象識別子である。対象を持たない credential だけが default の `targetKey` を使う。宣言の形（確定。`bb-dhnj0g`）: 葉の command の要素に `targetBinding: {credentialRef: string, targetArg?: string}`。`targetArg` を書かないのは、対象を持たない credential だけである。図（`b4774e9`）の型に `targetBinding` は無い。 |
| P-13 | 「Token を手入力させない」の強制。(a) 欄の名前や型から、Token の欄かどうかを機械的に決められない。図（`b4774e9`）は `InputField` に `password` 型を足し、再認証の時だけ要求できるとするが、再認証の password と、初回のログインの password・Token を、画面定義から区別する印は無い。(b) 個別コマンドは `begin` で、`input` の値をそのまま `credentials` に入れて `completed` を返せる | (a) 初期画面（`register.screen.fields`）の `type` には `password` を認めない。`password` 型は `input` の応答の画面定義でだけ受ける。(b) Server が、`credentials` の値と、`input` の値・追加入力で受けた値が一致する時に登録を断る。これで防げるのは、そのままの写しだけである。第 9 版までの案（欄の `type` から `password` を外す）は、図の `password` 型と合わないので取り下げた 【確定】初期画面に password・Token の欄は無い。`password` 型は再認証の `input` だけで受ける。password そのものは `credentials` に保存しない。同じ秘密の値の混入は拒否する。URL などの通常の入力と同じ値は正常とする。左の (b) は、`password` 型で受けた値との一致だけを断る形に狭める（T-55・T-56）。 |
| P-14 | `status` の値の集合と `action` の形。待機中と入力待ちの名前が図に無い | `waiting`・`input_required`・`completed`・`failed`・`cancelled`・`expired`。`action` は `{type: "open", url}`。どちらも `structuredContent` だけに置く 【確定】`status` は左の 6 つ。`action` の URL と、`stepId`・`uri` は、共通 UI 専用とする。 |
| P-15 | 【取下げ】#88 の旧い草案（`1c222ea`）との不一致。#88 は `f99de419` で協調型へ更新済みである（Board の指示 `bb-ik6sp0` の記載による） | 無し（U-9） |
| P-17 | 「Superbash本体への個別コードの読込み・import・requireは禁止」の範囲。現行の振り分けの file（`wrapper/dispatch.mjs`）は、起こされた子 process の中で、tool の module を `import()` する | 禁止は本体（Rust の server の process）への読込みを指し、Runner が起こした子 process の中の既存の読込みは含まない、と図に書く 【確定】本体が個別の code を直接読み込む事は禁止。子 process の中の既存の dispatch は認める。 |
| P-18 | `resume` の `start?: StartContext`（図 `d1a1a17` で足された）を、Server がいつ渡し、渡した state をいつ有効にするか。図は「複数callbackが必要な場合」とするが、Server は、登録コマンドが次に callback を待つかを、起こす前には知らない | `callbackUrl` を渡した登録処理の全ての `resume` で、新しい state を入れた `start` を渡す。応答が `interaction` の `wait.type: callback` の時だけその state を有効にし、他は捨てる（5.5。T-51） 【確定】`resume.start` には候補の state を新しく発行し、応答が callback 待ちの時だけ有効にする。 |
| P-19 | `resume` の `params` の中身 | callback の query の key と値。`state` は Server が照合した後に取り除く 【確定】照合済みの state は、callback の値から取り除く。 |
| P-20 | `context` の制約と、登録処理の記録の置き場 | JSON にできる値。大きさの上限を置く。本体の memory だけに置き、file・log・道具の結果に出さない 【確定】`context` は JSON で、memory だけに置き、上限を置く。上限は既存の Runner の上限による。実値の調査は、実装と独立試験の初回のタスクで行い、両者で同じ値に固定する（`bb-dhnj0g`）。 |
| P-21 | 応答の検査の項目、`interaction`・`pending` の回数、`retryAfterMs` の範囲、timeout、出力の上限、`url` の scheme | 【取下げた案】5.4 の検査。値は #88 の実証で決める。`url` は `https` に限り、試験では loopback の `http` を許す 【確定】既に許可されている Gitea の HTTP(S) の接続を禁止しない。`url` は provider の正規の URL だけとする（正規の URL は個別仕様が固定する）。時間・大きさは、既存の Runner の上限による。実値の調査は未実施で、実装と独立試験の初回のタスクで行い、両者で同じ値に固定する（`bb-dhnj0g`）。 |
| P-22 | `failed` の `reason: string` の扱い | 個別コマンドの文を画面・model へそのまま出さない。Server の決まった code に置き換える 【確定】固定の安全な error に置き換える。 |
| P-23 | 通常の MCP 実行と登録専用プロトコルの境界。図は「アクセスさせない」とし、public command 一覧のフィルタは変えないとしている。現行の例（Gitea）の登録コマンドは `commands` の葉である | 一覧のフィルタは変えない。通常の入口からは `RegistrationRequest` を stdin に渡さず、登録 ID・state を発行せず、`put` を呼ばない。登録コマンドは、検査に通る要求が stdin に無い時、`context`・`credentials` を出さずに終わる（5.4。T-48・T-49）。第 7 版の案（葉の呼出しを断る、1 回限りの印）は取り下げた 【確定】通常の MCP 実行には、登録専用の stdin・ID・`put` が無い。登録の葉は、正規の要求が無ければ秘密を出力しない。`tools/list` は変えない。確定（`bb-dhnj0g`）: 既存の command の一覧とフィルタは変えない。足す app 専用の `register_status`・`register_cancel` は、既存の visibility の経路で扱い、model に公開する道具にしない（T-49）。 |
| P-25 | `register_status` を呼べる範囲 | `visibility: ["app"]`。登録 ID を作った接続だけ。他の接続には、登録 ID が無い時と同じ結果を返す 【確定】既存の登録専用 App の導線を使う。登録 ID を接続と対応付ける。別の接続には、未知の ID と同じ error を返す。 |
| P-26 | 取消の入口。図は取消を共通側の責務とし、結果に `cancelled` を挙げるが、要求する道具が無い | 共通 App からの道具（案: `register_cancel({registrationId})`）を足す。または、取消は期限だけとし、`cancelled` を外す 【確定】`register_cancel` を、同じ共通登録 App の用途で足す（5.10、T-23・T-59）。「取消は期限だけ」の案は取り下げた。 |
| P-27 | 実行の時に stdin で渡す資格情報の形。図（`b4774e9`）に形が無い | 1 行の JSON `{"credentialRef":"…","credentials":{…}}`（旧い図の形） 【確定】1 行の JSON の stdin `{credentialRef, credentials}`。 |
| P-28 | `stepId` を作る側と、入力待ちの結果の形。図の `RegistrationStep` の `input` に `stepId` は無く、結果の形 `{registrationId,status,action?}` に `stepId`・画面の URI の欄が無い | `stepId` は Server が発行し、1 回の受付で無効にする。入力待ちの結果は `structuredContent` に `stepId` と `uri` を足す 【確定】`stepId` は Server が発行する使い捨ての物。`input_required` の結果に `stepId`・`uri` を入れる。 |
| P-29 | 追加入力の検査の範囲。図は「入力候補とstepを検証」とする。`options` の数・文字列の長さの上限、`text` の欄の値の制限は図に無い | 共通側は、画面定義との一致（欄の名前、必須、`options` にある値）だけを検査する。値を権限として認めるかは個別コマンドが判定する。上限の値は #88 の実証で決める 【確定】候補・型・必須の検査は共通側。権限の意味は個別側。 |
| P-30 | 認可用 WebView を開く要求の I/F と、閉じる契機。図は、Host の WebView で開き、完了の確認の後に Host が閉じるとするが、共通 App から Host への要求の I/F と、Host が完了を知る経路を書いていない。MCP Apps 標準の `openLink` は閉じる I/F を保証しない（図 2.1） | この文書は決めない。Bantou の側の I/F が決まった時に、5.2・T-09・T-52 を合わせる。Server の側の結果の形は変えない 【確定】Host の側の WebView の契約の実証は、この文書と別に行う。外部の browser への代替はしない。 |
| P-31 | 登録の途中の秘密の値（再認証の password）の入力。図（`b4774e9`）は、`InputField` の `password` 型と、登録専用の `register_submit`（`registrationId`・`stepId` 付き）で受けると決めた（第 9 版の「型に無い」の指摘は解消した）。図に無い点: Server が「再認証の要求」を見分ける印、Server が値を保持する期間と後の `resume` へ渡し直す条件、Host／Center が `password` 型の値を見分ける方法 | `password` 型は `input` の応答の画面定義でだけ受ける。値は登録処理の記録の memory にだけ置き、`resume`（`event.type: input`）の stdin でだけ渡し、成功・取消・期限切れ・失敗で捨てる。`credentials` に同じ値がある時は登録を断る。保持の期間と、Host／Center の側の形は、この文書は決めない（5.2、T-53〜T-55、8.4） 【確定】`password` は再認証の step だけで受ける。値は memory の中の一時の物で、当該の発行の試行と 2FA の再送に限って保持し、完了・失敗・取消・期限で破棄する。通常の履歴・model・確認表示・log に出ない事は、Host／Center の側で実証する。 確定（`bb-dhnj0g`）: 同じ発行の再送の間は、個別の `context` に必要な一時の値を保持し、終了の時に破棄する。初期の password・Token の入力は無い。共通側に新しい秘密の I/F を足さない。 |

## 11. 確認の範囲

- この文書の【現行】は、基点のファイルを読んだ結果で、実行して確かめた物では無い。
- 図の基点 `6d378b9` との差: `git diff --stat e4c2e3f 6d378b9` を、`packages/superbash/src/mcp`・`packages/superbash/mcp-app`・`packages/superbash/wrapper`・`packages/superbash/src/config.rs`・`packages/superbash/src/sandbox.rs`・`packages/commands/.manifest/toolconfig.json`・`packages/commands/src/lib`・`packages/commands/src/gitea`・`toolconfig.schema.json` について実行し、差分が無い事を確かめた。他の path は比べていない。
- 読んだ物: `packages/superbash/src/mcp/exec.rs`・`server.rs`（一部）・`apps.rs`（道具の定義 2 つ・`parse_uri`・`read`・`screen_html_with`・test の一部と grep）・`http.rs`（grep）、`mcp-app/register.js`（160 行目まで）、`sandbox.rs`（`prefix_for_with` と grep）、`config.rs`（`RegisterDef` 周り）、`wrapper/run.js`（96〜159 行）、`wrapper/dispatch.mjs`（全 45 行）、`packages/commands/src/lib/credentials.ts`・`lib/secrets.ts`・`lib/stdin.ts`（grep）、`gitea/lib/credential.ts`、`packages/commands/.manifest/toolconfig.json`（630-705 行）、`toolconfig.schema.json`（grep）、`packages/superbash/tests/` の資格情報の test（一部は子の調査の報告による）。
- #88 の草案は、別の worktree の `docs/specs/oauth-authorization-flow.md`（commit `1c222ea`）の 6.1〜6.3・6.7〜6.9・7.3 だけを読んだ。`f99de419` の版は、語の grep だけを行い、全文は読んでいない。
- 図は `d1a1a17`（全 352 行）を読み、`835a434`（全 347 行）は `d1a1a17` からの差分だけを読んだ。`213b38d`（全 416 行）は `835a434` からの差分（6.4 と、その後ろの 1 文）だけを読んだ。`b4774e9` は `213b38d` からの差分（冒頭の日時、2.1、3 章の `InputField`、6.4、8 章の 4 つ目の条件）だけを読んだ。Bantou の Host PR #212（`docs/design/mcp-apps-host.md`・`mcp-app-host.ts`）は読んでいない。食い違いの記述は、図 2.1 と Board の指示 `bb-qcegoa` の記載による。4〜6 章は、この文書に写していない。
- 現行の画面定義（`config.rs` の `FieldDef`）と共通 App（`register.js` の `buildScreen`）が、`select`・`multiselect`・`options` を扱えるかは、読んでいない。
- 読んでいない物: sandbox の Linux の側の方針、`ConnectionServer` の処理の本体、`wrapper/run.js` の 1〜95 行、`apps.rs` の `plan_submit` と `server.rs` の `submit` の本体（図 1 章の記載と旧い版の読取りによる）、`gitea/lib/register.ts` の検査の code、gitea 以外の command の資格情報の扱いの全体、図が根拠に挙げる外部の公式文書（MCP Apps、Gitea、GitHub、npm）。
