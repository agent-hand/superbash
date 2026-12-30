# #88 S01 読取照合の子 3 件の結果（原文の保全。未検証）

この文書は、#88 の旧担当が読み取り専用の子 3 件へ委任した読取照合の結果を、内容を変えずに置いた物である。経緯は `docs/handoff.md` の「2026-12-30 #88 担当の切替」の節にある。

- 状態: 未検証。旧担当は、結果をコードと突き合わせていない。統合も要約もしていない。S01 は未完了のままである。
- 読んだ対象: worktree `repo/spec-88`、branch `docs/88-oauth-spec`、基点の commit `e4c2e3fa65dfc550c4ef555c32d44c9dbd687e13`。
- 届いた時期: 引継ぎの commit `1c3bed0bbad17a27eb3b9cb2b765b3583506587a` の push（2026-12-30T14:25Z）の後。
- 子は file を変えていない、と各結果が述べている。試験も実行していない。
- 各結果の中の「未確認」「未読」は、子が自分で書いた範囲の限界である。新しい担当は、使う前に該当の行を読み直す事。
- 結果 3 は、`docs/specs/credential-register-tool.md` の冒頭が「草案・第3版。承認済みでは無い」と書いている、と指摘している。旧担当はこの指摘を確かめていない。#81 の承認は PR #86 のコメントで行われた（`docs/handoff.md` の #81 の節）。

---

## 結果 1: manifest の宣言と生成

調査結果です。書き込みは依頼どおり行っていません（`docs/handoff.md` も未更新）。

## 1. 宣言の形

- **供給側の正本**は `<toolset>/.manifest/toolconfig.json`。TypeScript 側も「定義の正本」と書いている（`packages/commands/src/lib/manifest.ts:1-2`）。Rust の読み込み定数は `TOOLCONFIG_PATH`（`packages/superbash/src/config.rs:9`）。形の対応先は `toolconfig.schema.json`（同ファイル `:1`、schema の description は設計 `docs/superbash-design.md` 3章。その設計文書は未読）。
- **利用側**の `.superbash.json` は version ごとの参照一覧だけ。command の詳細は書かない（`docs/toolset-manifest.md:8-9`、`superbash.schema.json:3-4`、`packages/superbash/src/consumer.rs:3-5`）。選択規則の文書上の正本は `docs/toolset-manifest.md:3`。schema と読み込みが違うときは読み込みが正（`docs/toolset-manifest.md:96`）。
- **生成物**は実行 dir の `.manifest/toolconfig.json`。`toolconfig: Some` なら正規化した JSON を書き、`None` なら元ファイルを写す（`packages/superbash/src/generate.rs:233-244`）。`.superbash.json` 自体は生成しない。
- **toolconfig の主な型**（`packages/superbash/src/config.rs`）: `ToolConfig`（`schema?`, `name`, `description?`, `owner?`, `tools`, `commands`）`:12-22`。`ToolDef`（`entry`, `module?`, `sandbox?`）`:25-37`。`SandboxDef`（`write`, `network`）`:41-48`。`Command`（`name`, `description?`, `category?`, `tool?`, `version?`, `spec?`, `subcommands`, `register?`）`:54-74`。`Spec` / `SpecIn` / `OptionDef` / `PositionalDef` / `ArgType` `:212-322`。`RegisterDef` / `SubmitDef` / `ScreenDef` / `FieldDef` / `FieldType` `:80-128`。schema の required は `name`,`tools`,`commands` と tool の `entry`、command の `name`,`tool`（`toolconfig.schema.json:7,26,48`）。
- **`.superbash.json` の型**: `ConsumerManifest` → `ConsumerVersion`（`version`, `toolset`）→ `ToolsetSource`（`name`, `owner`, `repo`, `path?`）（`consumer.rs:78-96,136-187`）。schema の required は version 要素が `version`,`toolset`、参照が `name`,`source`（`superbash.schema.json:10,31`）。`description` と `owner` は任意（`docs/toolset-manifest.md:52-53`）。知らない key は拒否（`consumer.rs:227-235,145`）。
- `toolset_spec.rs` は manifest のフィールド型ではなく、`source` 文字列の分類（`parse_spec`。`consumer.rs:273`）。

## 2. credential に関する宣言項目

schema と `config.rs` に、名前が `credential` / `env` / `secret` の宣言フィールドは無い（`toolconfig.schema.json` と `superbash.schema.json` の `credential` 検索は一致なし。`secret` も schema に一致なし）。

| 項目 | 型 | 意味 | 必須 |
|---|---|---|---|
| `register` | `RegisterDef` | 登録画面。ある要素だけ MCP に出る。判定はしない | 任意（`config.rs:72-74`、schema `:56,71`） |
| `available` | `bool` | 利用可否の宣言値 | `register` があるとき必須（`config.rs:83`、schema `:131`） |
| `unavailable_reason` | `string?` | 利用できない理由の宣言値 | 任意（`config.rs:85-86`） |
| `screen` | `ScreenDef` | HTML の元。`title` 必須、`description?`、`fields` は空可 | 必須（`config.rs:87,102-107`、schema `:131,151-153`） |
| `fields[]` | `FieldDef` | `name`,`label` 必須。`type` は `text`/`password`（既定 text）。`required` 既定 false。`description?` | 欄自体は任意（`config.rs:113-128`、schema `:160-172`） |
| `submit` | `SubmitDef?` | あるときだけ `register_submit`。入力は葉の stdin の 1行 JSON。argv・env には入れない | 任意（`config.rs:88-90`、schema `:142-145`） |
| `submit.command` | `string` | 起動する葉の並び名 | `submit` があるとき必須（`config.rs:96`） |
| `submit.args` | object | 固定引数。入力値は入れない | 任意（空なら省略）（`config.rs:98-99`） |

- 実例の command 名 `credential` は宣言型ではなく Gitea の command（`packages/commands/.manifest/toolconfig.json:634-641`）。その `register` は `:675-702`（fields `url`,`token`、`submit.command` = `gitea credential register`）。
- fixture の `register` は `packages/superbash/tests/fixtures/register-tools/.manifest/toolconfig.json:22-96`。`token` は field の name であって OAuth 項目ではない（`:33-37`）。
- 実行時の資格情報ディレクトリは manifest 外（`packages/superbash/src/mcp/exec.rs:78-92`）。ここは依頼範囲の「宣言」ではない。

## 3. 読み込みと生成

**読み込み（確認した順）**

1. 利用側の文面を `ConsumerManifest::parse` が検査し、`select` → `manifest::select_version`（`consumer.rs:136,192,208-210`、`manifest.rs:98`）。
2. 取得後、`prepare.rs:130` が `prepare_sources` を呼ぶ（親関数名は 100–179 行未読のため未確認）。
3. source ごとに symlink を拒んで `ToolConfig::load`（`prepare.rs:226-230`、`config.rs:325-331`）。`tools[name]` と `tool == name` の command だけマージ（`prepare.rs:231-260`）。
4. TypeScript は別経路。`findManifest` が親へ `.manifest/toolconfig.json` を探し、`JSON.parse` のみ（schema 検査なし）（`manifest.ts:9-22`）。

**生成**

1. `prepare_sources` がマージ済み `ToolConfig` を `serde_json::to_value` し、`generate_exec_dir` へ渡す（`prepare.rs:290-304`）。
2. `generate_exec_dir` が stage を作り `build_package` を呼ぶ（`generate.rs:71-78`。78行以降の hash・rename は未読）。
3. `build_package` が `tools/<name>/` を写し、`.manifest/toolconfig.json` を書き、必要なら dispatch、wrapper、`package.json`（`superbash.manifestVersion` と `shas`）を書く（`generate.rs:209-275`）。
4. 期待値の試験は `packages/superbash/tests/generate_manifest.rs:73-95`（指定 toolconfig を package へ書き、`ToolConfig::load` できること）。試験は実行していない。

## 4. OAuth 語の出現

検索は作業ディレクトリの `search`（部分一致）。`docs/handoff.md` の一致は依頼どおり列挙から除く。

- `oauth`: `packages` は vendor の巨大1行だけヒット（`packages/superbash/mcp-app/vendor/ext-apps-app-with-deps.js:57`）。返った抜粋に語は見えず、行全体は未確認。`docs`、`packages/superbash/src`、`packages/protocol` は一致なし。
- `client_id`: リポジトリ直下検索で同じ vendor 行のみ。抜粋に語は見えず、未確認。schema は未検索。
- `authorize`: `docs` は一致なし。`packages` は未検索。
- `redirect`: `docs` と `packages/superbash/src` は一致なし。他は未検索。
- `callback`: `packages/superbash/src` は一致なし。`docs` の結果は返っておらず未確認。
- `token`: schema のフィールド名としては無し。出現は説明・field 名・赤入れ試験。例: `packages/superbash/src/mcp/server.rs:348,811-818`、`packages/commands/.manifest/toolconfig.json:639,657,696`。`docs` は `docs/handoff.md` 以外にも `docs/specs/credential-register-tool.md:96,200,262`、`docs/verification.md:126,179`、`docs/handoff-credentials.md` ほか多数。OAuth token エンドポイントの宣言は見ていない。
- `scope`: `packages/superbash/src` は project の資格情報 scope と npm の `@scope`（`mcp/exec.rs:90-92`、`toolset_spec.rs:4,9,100`）。OAuth scope フィールドは未確認（schema には無し）。

`packages/commands` 全体と schema を、上記の語のすべてでは検索していない。

## 5. 新しい宣言項目を足すときの依存（事実のみ）

- 供給側の形なら `toolconfig.schema.json` の `definitions` と `packages/superbash/src/config.rs` の対応 struct。`load` は `serde_json::from_str` のあと `validate`（`config.rs:325-336`）。`deny_unknown_fields` は `SandboxDef`・`RegisterDef`・`SubmitDef`・`ScreenDef`・`FieldDef` にある（`:42,81,94,101,112`）。`ToolConfig` と `Command` には付いていない。
- 生成は `ToolConfig` を `to_value` して書く（`prepare.rs:290`、`generate.rs:236-237`）。serde に載るフィールドは写る。`generate.rs` が個別キーを組み立てているのは `package.json` 側（`:258-270`）。
- 試験・実例: `packages/superbash/tests/generate_manifest.rs`、`tests/fixtures/register-tools/.manifest/toolconfig.json`、`packages/commands/.manifest/toolconfig.json`。
- `manifest.ts` は `any`（`:21-25`）。型定義の変更箇所は無い。使う側がキーを読むなら呼び出し側（未列挙）。
- `.superbash.json` に足すなら `superbash.schema.json` と `consumer.rs` の `deny` 許可リスト（`:145,284`）と `LEGACY_KEYS`（`:18`）。`docs/toolset-manifest.md` の表（`:48-62`）。
- `toolset_spec.rs` は source 文字列の分類だけなので、JSON の新キーだけでは依存しない。

---

## 結果 2: MCP・HTTP・MCP App

調査は読み取りだけです。ファイルは変更していません。行番号は読んだ箇所の事実です。

## 1. ツール一覧と tools/call

- 公開ツールは固定 4 件です。`ConnectionServer::list_tools` が接続 URL の `repo` で `SuperbashServer` を選び、その `list_tools` が `self.tool()`、`tools_list`、`register_tool`、`register_submit` を返します（`packages/superbash/src/mcp/server.rs:488-497`, `:764-770`）。ページング引数は使いません。
- 名前の規則は定数です。`superbash-command`（`server.rs:25`）、`tools_list` / `register_tool` / `register_submit`（`apps.rs:16-20`）。command 名を MCP ツール名にはしません。command は `superbash-command` の引数 `name`（空白区切りの葉）です（`server.rs:59-64`, `:176-177`）。
- `superbash-command` の入力スキーマは `server.rs:46-82` の手書き JSON です。command ごとの `in` はスキーマではなく、説明文 `describe_commands` に入ります（`server.rs:330-385`）。`tools_list` は空 object（`apps.rs:45-49`）、`register_tool` は `command` 必須（`apps.rs:57-66`）、`register_submit` は `uri` と `values` 必須（`apps.rs:81-88`）。
- 経路は `ConnectionServer::call_tool`（`server.rs:773-779`）→ `select`（`:716-721`）→ `SuperbashServer::call_tool`（`:501-525`）です。`register_submit` は `submit`（`:143-163`）、`superbash-command` は `call`（`:168` 以降）、残りは `apps::call_tools_list` / `call_register_tool` です。未知名は `McpError::invalid_params`（`:521-524`）。
- 実行は `Runner::run_scoped` / `start_background_scoped`（`server.rs:216-248`）。結果は `CallToolResult` を `into()` して返します（`:510-519`）。

## 2. HTTP

- 経路は `main` → `serve` → `http::serve_connections`（`main.rs:15-22`, `:84`, `http.rs:287-290`）。
- ルートは `POST` 等の列挙が無く、`axum::Router::new().route_service("/mcp", StreamableHttpService)` の 1 本だけです（`http.rs:24`, `:243-248`）。メソッドは rmcp 側。superbash 側の列挙は未確認。
- bind は `--host` 既定 `127.0.0.1`、`--port` 既定 `7391`（`cli.rs:8-9`, `:29-35`）。`bind` は `TcpListener::bind((host, port))`（`http.rs:206-219`）。`/` を含む host は CIDR として自アドレス 1 つを選びます（`http.rs:162-171`）。port `0` は OS の空き port（コメント `cli.rs:34`。実測は未実施）。
- 認証ヘッダは足さない、とファイル先頭に書いてあります（`http.rs:4`）。通す条件は TCP peer の CIDR（無ければ全許可、`http.rs:91` 付近と `:250-256`）と、Host/Origin 許可（`http.rs:174-201`）です。
- セッションは `LocalSessionManager`（`http.rs:244`）。`repo` は request の URL から毎回解き、session の最初の指定と違えば拒否します（`server.rs:659-663`, `:696-714`）。query は `repo` 1 つだけ（`server.rs:569-594`）。project は header `x-superbash-project` を request ごとに見ます（`server.rs:276-291`）。
- MCP 以外の HTTP 経路は、この Router にはありません。コールバック用の別 path もありません。別経路を足すには `http.rs:248` の Router を変える必要があります（これは構造からの推測）。
- stdio トランスポートの語は `packages/superbash/src` に出現なし（search `stdio`）。HTTP 以外の接続は未確認。

## 3. MCP App

- `resources/list` は固定 URI `ui://superbash/register` だけ（`server.rs:448-463`, `apps.rs:21-23`）。`?command=` 付きは `register_tool` が返し、`resources/read` が URI だけで HTML を決めます（`server.rs:470-486`, `apps.rs:329-368`）。
- UI が呼ぶツールは `register_submit` です（`register.js:139-142`）。visibility は `app` だけ（`apps.rs:92-94`）。
- 値の経路は、DOM の input → `{uri, values}` → `app.callServerTool`（`register.js:132-142`）→ `plan_submit`（`apps.rs:201`）→ command の stdin（`server.rs:143-156`）。結果に入力値は入れません（`apps.rs:257-271`）。
- `register.html` は status / screen / 登録 button と CSP、inline module の枠です（`register.html:5`, `:23-28`）。`register.js` は tool result の URI を `readServerResource` に渡し、DOMParser で欄を作り直し、送信します（`register.js:1-12`, `:108-129`, `:132-158`）。
- 別タブや外部 URL を開く呼び出しは、`register.js` / `register.html` に `location` / `href` / `open(` の出現なし。画面 HTML の CSP は `form-action 'none'`（`apps.rs:441`）。vendor SDK の中身は未読なので、SDK 自体の手段は未確認。

## 4. 結果の形

- 成功は `CallToolResult::success` の text `content` に `structured_content` を足します。`superbash-command` の foreground は `stdout` / `stderr` / `exit_code` / `timed_out`（`server.rs:295-312`）。時間切れは `CallToolResult::error` でも同じ structured を付けます（`:306-311`）。
- 引数誤り・起動失敗は text だけの `CallToolResult::error` で、structured は付けません（`server.rs:293-294`, `apps.rs:141-142`）。未知ツールは MCP error（`server.rs:521-524`）。
- `register_submit` の失敗でも structured `{ok, exit_code, timed_out}` を付けます（`apps.rs:257-271`）。起動不能だけ structured なし（`server.rs:161`）。
- `_meta` はツール定義側だけです（`apps.rs:70-74`, `:92-94`）。CallToolResult に `_meta` を付けるコードは、読んだ範囲では見ていません。

## 5. 語の出現

検索は作業ディレクトリの search（小文字の部分一致）です。大文字だけの別表記は未検索です。

- `oauth` / `authorize` / `callback` / `redirect` / `pkce` / `code_verifier`: `packages/superbash/src`、`tests`、`mcp-app/register.js`、`register.html`、`scripts` で出現なし。
- `token`: `server.rs:348`（出力に秘密が含まれうる、という説明）、`server.rs:811-818`（誤りの文に query の token を写さない試験）。`scripts/pack-check.mjs:1` と `scripts/registry-e2e.mjs:6` は npm の token の話で、OAuth ではありません。
- `state`: OAuth の state ではなく、job の状態（`server.rs:122`, `:343-345`）と資格情報の保存先 `$HOME/.local/state`（`exec.rs:78-87`）です。`scripts` は出現なし。

---

## 結果 3: command 実行境界と credential

調査結果です。対象は `repo/spec-88`（branch `docs/88-oauth-spec`、commit `e4c2e3fa`）の読み取りだけです。ファイル変更・テスト実行はしていません。`docs/handoff-credentials.md` も、依頼が書き込み禁止のため更新していません。

文書冒頭は「草案・第3版。承認済みでは無い」と書いています（`docs/specs/credential-register-tool.md:3`）。依頼文の「承認済み」とは一致しません。

## 1. 本体がコマンドを起動する経路（コードを読んだ事実）

- 起動は `<node> <wrapper> <name> <args の JSON>`。shell・npx・npm は使わない（`packages/superbash/src/mcp/exec.rs:1-4`, `268-291`）。`node`・`wrapper`・`package_root` が無い、または絶対 path でない時は誤りで終わり、npx・npm へ戻らない（`exec.rs:186-212`）。テストの期待も同じ（`packages/superbash/tests/exec_runner.rs:1-3`, `63-76`, `116-153`）。
- 引数は wrapper、コマンド名、args JSON の 3 つ（`exec.rs:291`）。登録の固定引数は `submit.args` で、値そのものは argv に入れない、と仕様書の現行記述にある（`docs/specs/credential-register-tool.md:163`）。呼び出し側は `plan.args_json` を渡す（`packages/superbash/src/mcp/server.rs:151-157`）。
- 通常は stdin を null（`exec.rs:292`）。`run_scoped_stdin` に bytes がある時だけ pipe し、書き終えて閉じる。秘密は argv・env に載せず stdin で渡す、とコメントにある（`exec.rs:316-343`）。登録は `register_submit` が `plan.stdin` を渡す（`server.rs:140-157`）。
- 明示して渡す env は次だけを確認した。`SUPERBASH_PROJECT`（`valid` の時だけ）、`SUPERBASH_PROJECT_STATE`（`valid` / `missing` / `invalid`）、`SUPERBASH_CREDENTIAL_ROOT`（server が決めた絶対 path の時だけ）。同名は先に消す（`exec.rs:64-68`, `283-290`）。`--sandbox` の時は prefix を `SUPERBASH_SANDBOX` に JSON で渡す（`exec.rs:269-277`, `packages/superbash/src/sandbox.rs:18`）。`env_clear` は読んだ範囲に無い。親 env の継承は未確認。
- stdout・stderr は pipe して文字列化する。終了 code は `ExitStatus::code()`、signal の時は `128 + signal`。時間切れは `exit_code: None`、`timed_out: true`（`exec.rs:36-42`, `343-368`）。既定の待ちは 10 分（`exec.rs:26-29`）。登録は `resolve_timeout(None)` なのでこの既定（`server.rs:154`）。切れても drain は最大 2 秒（`exec.rs:34`, `360-364`）。process group を SIGKILL する（`exec.rs:214-232`, `353-356`）。
- background は同じ `command()` だが、待ちの上限は掛けず、出力を `runs/<id>/output`（0600）、状態を `status.json` に書く。dir は 0700（`exec.rs:1-4`, `371-430`）。
- sandbox は任意（`Runner.sandbox: Option`。`exec.rs:178`, `255-258`）。無効なら prefix を付けない（`exec.rs:269-281`）。有効時、tool 定義が無ければ network は false、write は package dir・runs dir・`$TMPDIR`・`/tmp`・`/var/tmp`（`sandbox.rs:292-314`, `336-351`）。network false のとき bwrap は `--unshare-net`、SBPL は `(deny network*)`。unix socket の outbound・bind・inbound は許す（`sandbox.rs:235-272`）。読み取りは bwrap では `/` を ro-bind し、絞らない（`sandbox.rs:235-236`）。
- `consumer.rs` と `prepare.rs` を `credential` と `oauth` で検索したが一致なし。コマンド起動の本体は `exec.rs` と `server.rs` の `submit` まで確認した。`server.rs` の通常 `execute` が `run` を呼ぶ行は、読んだ 120–190 行の外で未確認。

## 2. credential の保存・受け渡し（コードを読んだ事実）

- 保存の根は本体が決める。`$XDG_STATE_HOME` が絶対 path ならその下、無ければ `$HOME/.local/state` の下の `superbash/credentials`。どちらも使えなければ `None` で env を渡さない（`exec.rs:70-82`）。テストの期待と一致（`packages/superbash/tests/credential_root.rs:1-33`）。コマンド側は `SUPERBASH_CREDENTIAL_ROOT` が無い・空・相対なら拒否し、XDG や HOME へ fallback しない（`packages/commands/src/gitea/lib/credential.ts:27-34`）。
- scope は `project:<名前>`。directory 名は `sha256("project:<name>")` の hex 先頭 32 文字。本体と commands で同じ算出、とコメントとテストにある（`exec.rs:84-94`, `credential_root.rs:36-47`）。名前の型は 1–64 文字、先頭は英数字、以降は英数字と `.` `_` `-`（`exec.rs:114-120`, `packages/commands/src/lib/credentials.ts:88-89`）。header が無いと `missing` / `scope_unbound`、複数・型不一致は `invalid` / `scope_invalid`。他の scope へ fallback しない（`credentials.ts:4-8`, `96-106`, `exec.rs:108-148`）。詐称は防がない、と注記がある（`credentials.ts:5`, `95`）。
- コマンド側の保存は scope × command の directory（0700）。`ensureDir` は mkdir と chmod を 0700 にする（`credentials.ts:9`, `157-160`）。`writeAtomic` のコメントは既定 mode 0600 と書く。関数本体は読めていないので、実際の chmod は未確認。
- gitea は `{token}` の JSON を、`sha256("<protocol>://<host>")` の hex 先頭 32 文字 + `.json` に書く（`gitea/lib/credential.ts:36-68`）。読む側も書く側もコマンド側の `giteaProvider`。本体は path を作り env で渡すだけで、token の中身は読まない（`exec.rs` の `token` 検索は一致なし）。
- sandbox 有効かつ project が `valid` の時、その scope dir だけを write に足す。保存の根全体は入れない。渡す前に 0700 で作る（`exec.rs:269-277`, `sandbox.rs:376-388`）。テストは、自分の scope dir だけ書け、他 project・根の直下・scope 無しでは書けない、と期待する（`packages/superbash/tests/sandbox_credential_scope.rs:1-4`, `75-99`）。このテストは今回実行していない。
- `resolve` は `GITEA_TOKEN` を、その command の子 process 用 env として返す（`credentials.ts:62-64`, `gitea/lib/credential.ts:70-73`）。本体が子へ token を env で渡す経路は、読んだ範囲に無い。

## 3. gitea の登録の流れ（コードを読んだ事実）

- 入口は本体の `register_submit`。`plan_submit` の検査の後、葉を `run_scoped_stdin` で起こし、終了 code と時間切れだけを結果にする。葉の stdout・stderr は結果に使わない（`server.rs:140-163`。検査順と結果の形は仕様書 3.3 の記述、`credential-register-tool.md:144-168`）。`plan_submit` の実装ファイルは今回読んでいない。
- 葉は `gitea credential register`。token は stdin。`--stdin-json` の時は 1 行の JSON `{ url, token }`。argv・env・出力に token を載せない、と meta にある（`packages/commands/src/gitea/command/credential/register.ts:11-16`, `index.ts:4-8`）。
- 検証は葉の `credentialRegister`。url は http/https、認証情報を含めない、host 必須。token は空・空白・制御文字を拒む。誤りの文に値は入れない（`packages/commands/src/gitea/lib/register.ts:17-41`, `72-90`）。Gitea の API は呼ばない。token の実在は検証しない。保存だけ、とファイル先頭にある（`register.ts:1-5`）。
- 保存は `registerProjectToken` → `CredentialCore.register` → `giteaProvider.register` の `writeAtomic`（`gitea/lib/credential.ts:84-88`, `63-68`）。`CredentialCore` は scope を決め、manifest で `token` を検証し、provider へ委譲する、と仕様書 3.5 が現行として書く（`credential-register-tool.md:184-195`）。`CredentialCore.register` の実装本体は、今回の読みが `writeAtom` の手前で切れており未確認。
- 分かれ目: 本体は検査（A の画面定義）、起動、env、scope dir の作成、終了 code の公開。コマンドは url・token の形、ファイルへの保存、解決時の `GITEA_TOKEN`。

## 4. 仕様書の決まり（文書を読んだ事実。この文書は未承認）

- 0 章: 【合意】だけが実装条件。【現行】【提案】【Issue 記録】は条件にできない（`credential-register-tool.md:11-18`）。
- 1.1: 対象は manifest、登録入口、入力検証、専用メソッドへの委譲、結果の公開契約（同:22-28）。
- 1.2 対象外の原文: 「OAuth の実装（#50）、ファイルの入力の処理」（同:38）。他に画面、個別 command の認証、実 Host 確認。
- 5 章【合意】: S-01 コマンド側が manifest と専用メソッドを持つ。S-02 共通入口が manifest で検証。S-03 検証後にその専用メソッドへ委譲。S-04 保存・実行は専用メソッド。共通入口は検証と委譲だけ。S-05 接続元ごとに保管し別接続へ流用しない。S-06 追加 header などで指定した project 相当のグループ内で共有（同:220-241）。入口の名前・引数・結果項目は【合意】に無い、と注意がある（同:217-218）。
- 6 章は全て【提案】。6.2 P-IF-1・2: 入口は現行の `register_submit` を流用。入力は `uri` と `values`（同:294-304）。6.3 P-RES-1〜3: 結果は `ok`・`exit_code`・`timed_out` と `isError`。入力値と葉の stdout・stderr は入れない（同:308-318）。6.4 P-DLG-1・2: `submit.command` の葉を `submit.args` 付きで起動し、values は 1 行 JSON で stdin だけ。葉の中は共通仕様にしない（同:322-329）。
- OAuth・file を対象外・別作業とする箇所: 1.2（上の引用）。2.2 I5「OAuth・manifest の確定は未承認」（同:68）。9 章「OAuth とファイルの実装は別の作業である。…未対応の型を将来にわたって禁じない」（同:382）。11 章「OAuth とファイルの実装は別の作業で、この文書は将来の型を禁じない」（同:401）。6.1 P-DEC-4 は `file`・外部認可を後から足す事を禁じない（同:248）。

## 5. 外部 HTTP と listen（コードと設定だけ）

- コマンドのコードに外向き HTTP がある。gitea は `fetch(apiBase + apiPath)` で `redirect: 'manual'`（`packages/commands/src/gitea/lib/gitea.ts:61`, `65`）。登録葉は API を呼ばない（`register.ts:5`）。
- `--sandbox` が無い時、runner は network を拒む prefix を付けない（`exec.rs:269-281`）。この時の OS 側の制限は未確認。
- `--sandbox` があり、tool 定義の `network` が true なら、bwrap の `--unshare-net` も SBPL の `(deny network*)` も付かない（`sandbox.rs:247-249`, `268-272`, `336-347`）。`toolconfig.json` では macbuild・github・gitea・npm がすべて `"network": true`（`packages/commands/.manifest/toolconfig.json:17`, `29`, `41`, `53`）。定義が無い tool は network false（`sandbox.rs:348-351`）。
- listen のコードは `packages/commands/src` では macbuild だけ見つかった。`http.createServer`（`macbuild/lib/upload.ts:87`）と `server.listen({ host, port })`（同:137）。gitea 配下の `listen(` は、その検索では一致なし。sandbox が network を許す時に bind を拒む別ルールは、読んだ `sandbox.rs` に無い。network false の時は IP network を拒み、unix socket の bind だけ許す（`sandbox.rs:268-272`）。

## 6. 語の出現

検索は部分一致。大文字小文字を無視する正規表現は、この検索道具では効かず literal だった。

- `packages/commands/src`: `oauth`・`OAuth`・`authorize`・`refresh`・`token exchange` は一致なし。`authorization` は伏字の正規表現だけ（`packages/commands/src/lib/secrets.ts:17`）。`callback` は zip/stream の引数名（`macbuild/lib/app-zip.ts:148` ほか、`download.ts:34`, `upload.ts:104`）。OAuth callback ではない。`redirect` は fetch の `redirect: 'manual'`（`gitea/lib/gitea.ts:65-80`）と、redirect を追わない download（`macbuild/lib/download.ts:1`, `42`）。
- `exec.rs`・`sandbox.rs`・`consumer.rs`・`prepare.rs`: `oauth` は一致なし。`exec.rs` の `token` も一致なし。`sandbox.rs` の `network-bind` は unix socket 用（`sandbox.rs:271`）。
- `docs/handoff-credentials.md` の `oauth` 検索は一致なし。ただし冒頭節に「実 OAuth 登録」という日本語がある（`docs/handoff-credentials.md:35`）。この節は 2026-12-28 の記録で、Rust 配線は未実装と書いている（同:30-31）。今回読んだ `exec.rs` には配線がある。引継ぎ冒頭は現行コードと一致しない。末尾の最新節は読んでいない。
- 日本語の「トークン交換」は検索していない。未確認。
