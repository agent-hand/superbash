# callback URL の実現経路の整理（1 枚。案。未合意）

> 第 2 版の追記（2026-12-31、Board `bb-q0r5mf`、session `SB-144-callback-supply-spec`）: 8 章以降を足した。1〜7 章は前の session（`SB-144-callback-url-contract`）の本文のままで、この session では読み直していない。5 章の 5（R1 か R2 かを決めない）は、9 章の提案（R2）で置き換える案である。9 章以降も未合意の proposal で、Sam のレビューの前に固定しない。

対象: #144 の仕様未確定の残件。Board `bb-ngo0zy`（送り主 sam-http）、session `SB-144-callback-url-contract`、2026-12-31。

- この文書は読取りだけで書いた案である。公開 I/F・環境変数・新しい endpoint・外部 browser の利用は、どれも決めていない。製品・試験・設定は変えていない。実認可・App 登録・実 API は行っていない。
- 旧 #144（PR #146、`callback-url-supply.md`）の契約（案 A の `server.json`、事前登録した URL を 3 か所に置く前提）は、ここでは前提にしない。
- 印: 【実測】= command の出力で見た。【読解】= source・資料の行から導いた（動かしていない）。【未検証】= 確かめていない。【案】= この文書の提案。
- 読んだ code は worktree `.scratch/sb50-cb-harness`（#47 と #50 を合わせた物。HEAD は `cd593a0`、未 commit の変更は無い。この commit は試験専用の別 package を足した物で、commit の文は製品の source を無変更と書く。1 章の行番号は `sed`・`grep` の出力で照合した）。Bantou の側は `.report-144-callback-evidence-review.md` の H1〜H8（`unagents/bantou` の `main` `4580997`、PR #212 `6c1e280`）に依り、この session では読み直していない。

## 1. 現行（誰が何時に何をするか）

| 段 | 現行の型・メソッド・path | 事実 |
|---|---|---|
| 確定 | `Events::new(callback_url: Option<String>)`（`mcp/registration_events.rs`） | 【読解】server で 1 つ。作った後に替える口は無い。待ち受けの host・port から推測しない（コメント P-HK-14） |
| 正式起動 | `main.rs` 84・86 行 → `ConnectionServer::new(prepare, factory)` → `http::serve_connections` | 【読解】`ConnectionServer::new` が `Events::new(None)` を持つ（`server.rs` 1047〜1054 行）。`serve_connections` は `bind(..).with_events(server.events().clone())`（`http.rs` 394 行）で同じ物を route へ渡す。`main.rs` に `with_events` の呼出しは無い。よって正式起動は常に `None` |
| 供給（begin） | `Registry::create`（`mcp/registration.rs` 708〜722 行） | 【読解】`context` に `registrationId`・`state`（`Events::issue_state`）を必ず入れ、`callbackUrl` は `events.callback_url()` が `Some` の時だけ入れる |
| 供給（resume） | `resume`（同 527〜539 行） | 【読解】`prepare_state()` と `callback_url()` の両方が在る時だけ `start: {registrationId, state, callbackUrl}` を入れる。resume ごとに新しい state |
| 有効化 | `Events::open(id, owner, Wait::Callback { state }, now)` | 【読解】この時に state が有効になる。callback URL が `None` なら `EventError::NoCallbackUrl`（code は `registration_failed`） |
| 受領 | `GET /credential/callback`（`CALLBACK_PATH`）→ `Events::deliver_callback(state, params, now)` | 【読解】HTTP を受けて state を照合するのは Superbash 本体。待ち中の state と一致する時だけ 200（`Delivered::Accepted`）、他は同じ 400。固定の HTML。step は起こさない |
| 再開 | `register_status` → `Events::take_due(id, owner, now)` → `Due::Resume(Event::Callback { params })` | 【読解】1 つの呼出しだけが得る。owner が違えば `NotFound` |
| 期限 | `DEFAULT_DEADLINE` 600 秒 | 【読解】最初の `open` から数える |

`Some(url)` を作るのは試験の code だけである（指示の記載: #47/#50 の実 HTTP 合成は `with_events(Some(loopback))`）。

## 2. Bantou Host の側（#183 の事実として分ける）

- 【実測・前の報告 H1〜H7】`main` と PR #212（`feature/183-mcp-apps-host`、OPEN・未 merge）の読んだ範囲に、認可用の WebView を作る code・`on_navigation`・`on_new_window`・callback の受け口は無い。`ui/open-link` は同意の後 `plugin:shell|open` で既定の browser に開く。
- 【読解】よって「WebView が localhost 等への redirect を受けた時に Host から Superbash へ渡す既存の経路」は、読んだ範囲に無い。Host から Superbash への既存の経路は MCP の接続（`/mcp?repo=...`）だけで、登録の道具（`register_status`・`register_submit`・`register_cancel`）に callback の値を受ける引数は無い。
- 【読解】現状で provider からの redirect の GET を出すのは、Bantou desktop の機械の既定の browser である（H8）。#88 P-HK-30 は既定の browser を代りにしないと書くので、仕様と Host の実装は一致していない。認可用の WebView の実装は #183 の側の未実装で、この文書は成立を主張しない。

## 3. provider ごとの整理

| provider | 事前の App 無しの経路 | callback との関係 |
|---|---|---|
| GitHub | 【読解】Manifest flow（`github/docs` `main` の `registering-a-github-app-from-a-manifest.md`）: (1) `https://github.com/settings/apps/new`（org は `/organizations/ORG/settings/apps/new`）へ `manifest`（JSON の文字列）を POST する form。`state` を query に付けられる（53・85・92 行）。(2) GitHub が `redirect_url` へ `code`（と `state`）を付けて戻す（161〜167 行）。(3) `POST /app-manifests/{code}/conversions`（178 行）。3 段を 1 時間以内（41・173 行）。manifest に `redirect_url`・`callback_urls`（10 個まで）・`setup_url` を書ける（64〜66 行） | 【案】`redirect_url`・`callback_urls`・`setup_url` に、その登録の `context.callbackUrl` を書けば、provider への事前登録と個別コマンドの設定の 2 か所が要らなくなり、値の出所は本体の 1 か所になる。戻りは全部 `GET /credential/callback` と `state` の照合（1 章）で受けられ、resume ごとの新しい state が複数回の戻り（manifest → install → 利用者の認可）に合う |
| Gitea | 【未検証】事前の OAuth Application 無しの公式の経路は確かめていない（#149。この repo の docs に #149 の記載は見つからなかった）。前の報告では Device Flow は `v29.0.0` だけに在る | 経路が確かまるまで、callback 型は事前登録が要る物として残る |
| npm | 照会型（poll）。`start`・`callbackUrl` を読まない（`npm-credential-registration.md` 128 行。前の報告の記載） | callback URL と無関係。`Events(None)` のままで進む。この件から分離する |

## 4. 実現経路の候補（どれも未合意。決めていない）

| 候補 | redirect を受ける物 | callback URL の値 | 遠隔 server | 現行との差分 |
|---|---|---|---|---|
| R1: user agent が本体へ直接 GET | Superbash の `GET /credential/callback`（既存） | user agent の機械から本体へ届く URL。本体は自分で推測できないので、起動の時に 1 回、外から与える口が要る | user agent の機械から本体の address へ届く時だけ成立。loopback は同じ機械の時だけ。#89 244 行は Mac 上の localhost へ直接戻る仮定を禁じる | 製品の差分は `ConnectionServer` へ `Events::new(Some(url))` を渡す 1 か所（`with_events` は既存）。値の供給口は未決（旧案 A・引数・接続の query は、それぞれ未合意・撤回・不採用） |
| R2: Host の認可用 WebView が redirect を横取りし、Host が本体へ渡す | Host（WebView の navigation）。その後 Host が、MCP の接続に使っている本体の address の `GET /credential/callback?<同じ query>` を出す（endpoint は既存） | WebView が横取りできれば、到達できる必要が無い。ただし値を誰が決めるかは Host と本体の新しい取決めになる | MCP の接続が届く所なら成立する見込み（user agent から本体への別の到達が要らない） | Host の側は全部未実装（#183）。本体の側は値の供給が R1 と同じく要る。P-HK-14（推測しない）との整合は未決 |
| R3: callback を使わない（Device Flow など） | 無し（poll） | 要らない | 成立 | 個別コマンドの作り直し。GitHub は App の設定で有効にする事が要り（前の報告 G7）、事前の App が前提になる。Gitea は版に依る |

## 5. 【案】最小案

1. 相関は変えない: `Events`・`GET /credential/callback`・state の照合・`take_due` は現行のまま使う。新しい endpoint・待ち受けは足さない。
2. 製品の差分は 1 点に限る: 正式起動で `Events::new(Some(url))` を作り、`ConnectionServer::with_events` へ渡す（`serve_connections` は既に同じ物を route へ渡す）。**`url` の供給口は、この文書では決めない**（Sam の判断待ち）。
3. GitHub は Manifest flow で、`context.callbackUrl` を manifest に書く（3 章）。事前登録と、個別コマンドの側の callback URL の設定・`callback_mismatch` の照合は、この経路では要らなくなる（#46 の側の変更。別の判断）。
4. Gitea は #149 の結果まで保留。npm は poll のまま分離。
5. redirect を誰が出すか（R1 か R2 か）は、#183 の認可用 WebView の設計と一緒に決める。外部 browser を前提にしない。

## 6. 信頼境界

- callback の GET は認証が無い。条件は state の一致だけ（32 bytes を `/dev/urandom` から取り hex。長さの他は時間が中身に依らない比較。1 回で消費。期限 600 秒）。
- 【読解・前の報告 S7〜S9】callback の route に掛かるのは peer の address の範囲だけで、`--host` が CIDR で無い時は絞らない。Host・Origin の確かめの外と読める。
- 登録の所有: `take_due`・`cancel` は owner の一致を見る。callback を届けた者は、結果を読めない（固定の HTML だけ）。
- http の時、`code`・`state` は平文で流れる。Manifest flow の `code` は 1 時間以内に App の設定へ換えられる値で、OAuth の `code` より重い。受容の判断は出ていない。
- `callbackUrl` を接続元が決める形は、`bb-mv8dx1` で不採用。値は配備の側の物である。

## 7. 未検証点

1. GitHub が manifest の `redirect_url`・`callback_urls`・`setup_url` に http・loopback・private IP・port 付きの URL を受けるか。資料の例は `https://example.com/...` だけで、制約の文は grep した語の範囲に見ていない。本文の全部は読んでいない。
2. Manifest flow の入口は form の POST である。現行の登録の `action` は開く URL（GET）で、POST の form を誰が出すかの経路は無い。新しい page・endpoint が要るかは決めていない。
3. `POST /app-manifests/{code}/conversions` の応答の中身（171 行は `id` より先を読んでいない）と、その秘密の置き場。
4. Manifest flow の後の install と利用者の認可の戻りが、同じ `callbackUrl` と state で順に受けられるか（#46 の `setup` → `oauth` の順との接合）。
5. Gitea の事前 App 無しの公式の経路（#149）。対象の instance の版（前の報告 T7）。
6. #183 の認可用 WebView: 実装が無いので、redirect の横取り・Host からの GET・完了の検知は全部未検証。Host が MCP の接続に使う address から `/credential/callback` を出せるかも未検証。
7. 遠隔 server の時に、user agent の機械から本体へ届くか（R1）。実 network で GET していない。
8. `.scratch/sb50-cb-harness`（HEAD `cd593a0`）と、`develop`・PR #126 の head との差。行番号はこの worktree の物である。1 章のうち `main.rs` 84・86 行、`server.rs` 1047〜1054 行（`Events::new(None)` は 1052 行）、`http.rs` 394 行、`registration.rs` 527〜539・708〜722 行、`ConnectionServer::with_events`（`server.rs` 1060 行）は出力で照合した。`open`・`deliver_callback`・`take_due` は定義の行（294・340・366 行）を見ただけで、本体は読み直していない。
9. この文書の内容に、親と別の者による確認は付いていない。

## 8. Host の側の再照合（2026-12-31、`bb-q0r5mf`。読取りだけの子 1 件の報告。親は行を読み直していない）

対象は `unagents/bantou` の `main` `458099709d8c8a3d09525692f88d163d9117265d` と PR #212（OPEN・draft、base `feature/superbash-mcp-apps`、head `feature/183-mcp-apps-host` の `6c1e280264dea6c3180eb0138c87479c7f15ebfc`。前の照合から進んでいない）。子は対象の tree（`main` 275 file、PR 297 file）を読んだと報告した。

| # | 区分 | 事実 | 場所 |
|---|---|---|---|
| H9 | 実測（子） | `on_navigation`・`on_new_window`・`WebviewBuilder`・`credential/callback`・`window.open` は両方の ref で 0 件。`WebviewWindowBuilder` は本窓（`MAIN_WINDOW_LABEL`）だけ | `packages/desktop/src-tauri/src/workspace.rs` 1・197 行 |
| H10 | 実測（子） | `openExternal` は `plugin:shell|open`（既定の browser） | `main` の `platform.ts` 27・44 行、PR の head では 28・47 行。`packages/ui/api/center.ts` 85・92 行 |
| H11 | 実測（子） | Issue #183 は OPEN。本文は「公式認可は Bantou 内の認可用 WebView で実施し、既定ブラウザへの代替は不可」と書き、同じ本文が現行の PR #212 は既定の browser を開くと書く。コメント 2 件に WebView・open-link・navigation・callback の記載は無い | #183 の本文 |
| H12 | 実測（子） | MCP の server の URL を持つのは Center である（`effectiveRaw` → `conn.url`）。接続は `StreamableHTTPClientTransport(new URL(c.url))`。Desktop が持つのは Center の URL（`center_url`）だけ | `packages/center/src/mcp-apps.ts` 167〜205・217〜222 行、`packages/desktop/src-tauri/src/terminal.rs` 4・25 行 |
| H13 | 読解（子） | 接続先の origin へ任意の path の GET を出す関数・command は、読んだ範囲に無い。Desktop から Center への呼出しで見たのは POST だけ。設計書 22 行は「UI は MCP サーバーへ直接つながない」 | `center_graphql.rs` 137 行、`center_key.rs` 252〜263 行、`center_mcp.rs` 171 行、`attachment.rs` 137 行、PR の `docs/design/mcp-apps-host.md` 22 行 |
| H14 | 実測（子） | MCP App の外側の iframe は `sandbox="allow-scripts allow-same-origin"`。View から Host へ頼める操作で code に見たのは `tools/call`・`onreadresource`・`onopenlink` | PR の `McpAppPanel.vue` 337 行、`mcp-app-host.ts` 140〜180 行 |

子が読んでいない範囲: #183 の本文の他の節の全文、cross-reference の OPEN の PR（#233・#241・#243）が #183 を実装対象にするか、`packages/center` の `mcp-apps.ts` の他の file の生の HTTP GET、`mcp-app-host.ts` の 140 行より前、`AppBridge` が未設定の method をどう落とすか。

帰結【読解】: 「認可用 WebView が callback の navigation を受け取り、接続先へ返す」ための既存の I/F は、Host の側に 1 つも無い。足りない物は 3 つである: (1) 認可用 WebView そのもの、(2) navigation の横取り、(3) 接続先の origin の `/credential/callback` へ GET を出す関数。(3) は接続先の URL を持つ Center の側に要る（H12）。

## 9. 【提案】絞り込んだ 1 案: R2（未合意）

**現状の code と I/F だけでは、正式起動の `Events(None)` は解消できない。** 下は、解消に要る最小の変更を 1 つの経路に絞った案である。

経路（誰が何をするか）:

1. Superbash は正式起動で `Events::new(Some(url))` を持つ（製品の差分は 5 章の 2 の 1 点。`url` の供給は 11 章の D-1）。
2. 登録の `begin`・`resume` は、現行のまま `callbackUrl` と state を葉へ渡す（1 章）。
3. Host は認可の URL を認可用 WebView で開く（#183 の本文の要件。H11）。
4. provider が `url?state=…&…` へ redirect する。WebView はこの navigation を読み込まずに横取りする。
5. Host は横取りした URL の query をそのまま Center へ渡し、Center が MCP の接続先（`conn.url`）の origin の `GET /credential/callback?<同じ query>` を出す。
6. Superbash は現行のまま state を照合し、200 か 400 を返す。次の `register_status` で再開する（1 章）。

R2 に絞る理由:

- R1（user agent が本体へ直接 GET）は、user agent の機械から本体の address へ届く事が成立の条件で、遠隔の配備で保証できない。到達する URL を配備ごとに決めて provider へ登録する事になり、指示（`bb-q0r5mf`）が禁じる「新たな global URL・server 設定」の決定に当たる。現状で GET を出すのは既定の browser で（H10）、#183 の本文（H11）と合わない。
- R3（callback を使わない）は個別コマンドの認可方式の作り直しで、#149 の範囲に入る。指示は #149 へ広げない。
- R2 は、既に MCP の接続が届いている経路（Center → 本体）だけを使う。user agent から本体への別の到達が要らない。本体の相関（`Events`・route・state・`take_due`）は 1 行も変えない。

到達性【読解。要求を送って確かめていない】: 5 の GET は、MCP の接続と同じ出元（Center）から同じ origin へ出る。本体の callback の route に掛かるのは peer の address の範囲だけ（前の報告 S7）なので、MCP の接続が通る配備なら通る見込みである。Center と本体の間に中継が在る配備での path の扱いは読んでいない。

provider へ出す URI:

- GitHub（Manifest flow。3 章）: manifest の `redirect_url`・`callback_urls`（10 個まで）・`setup_url` はどれも「full URL」と書かれる（資料 64〜66 行）。この session で 36〜90 行と 156〜195 行を読み、scheme・host・port を限る文は無かった。R2 では WebView が読み込む前に横取りするので、URL が解決・到達できる必要は無いが、**GitHub が http や公開の DNS に無い host の URL を受理するかは未実証**である（7 章の 1 のまま）。Manifest flow を採るかは #149 の判断で、この文書は決めない。
- Gitea: 事前の App 登録無し・公式 WebView・token の手入力無しを全部満たす公式の方式は確認されていない（#149 の 09:55 の記載）。この文書は Gitea の経路を主張しない。事前登録をする場合の登録の検査（http/https と port だけ。前の報告 T8・T9）は、方針（事前登録無し）の外である。

## 10. 最小の必要変更（どれも未実装・未合意。この Issue は実装しない）

| # | 所 | 変更 | 既存で足りない根拠 |
|---|---|---|---|
| M-1 | Superbash 本体 | 正式起動で `Events::new(Some(url))` を作り `ConnectionServer::with_events` へ渡す | 1 章（`ConnectionServer::new` が `Events::new(None)`。`main.rs` に `with_events` の呼出しが無い） |
| M-2 | Bantou desktop（#183） | 認可用 WebView と、`url` への navigation の横取り | H9・H10 |
| M-3 | Bantou Center（#183） | 接続先（`conn.url`）の origin の `GET /credential/callback?<query>` を出す関数と、Desktop からそれを呼ぶ口 | H12・H13 |

本体に新しい endpoint・待ち受け・道具の引数は足さない（P-HK-42 のまま）。M-2・M-3 は Bantou の中の I/F で、形は #183 の側で決める。

## 11. Sam の判断が要る事（この文書は決めていない）

| ID | 事項 | 分かっている事 |
|---|---|---|
| D-1 | M-1 の `url` の値を誰がどこで与えるか | 既存の供給口は無い（PR #146 の 2.1）。既知の候補は、旧案 A の `server.json`（未合意）、起動の引数（`bb-of67hh` で撤回）、接続の query（`bb-mv8dx1` で不採用）、待ち受けの host・port からの推測（P-HK-14 が禁止）で、今そのまま採れる物は無い。R2 では値が到達できる必要が無くなるので、要件は「provider が受理する」「Host が横取りの対象と見分けられる」の 2 つに減る。これを満たす値の決め方（製品に固定の値を持つか、配備の側が与えるか）は、新しい取決めになるので決めていない |
| D-2 | Host が横取りの対象の URL をどう知るか | 現行の登録の結果（`View`）は `callbackUrl` を Host へ見せない（12 章の P-3）。Host へ出る URL は `action.url`（認可の URL）だけである。見分け方の候補は、(a) `View` に項目を足す（公開 I/F の変更）、(b) Host と本体が同じ固定の値を知る（D-1 の取決め）、(c) Host が `action.url` の中の `redirect_uri` を読む（provider ごとの形に依る。GitHub の Manifest flow は form の POST で、URL の query に戻り先が出ない読み）で、どれも決めていない |
| D-3 | R2 を採るか | 採る時は #183 に M-2・M-3 を要件として足す。#88 P-HK-14 の「既存の HTTP の設定の明示の値」の文言の直しも要る |
| D-4 | GitHub の URL の受理の実証を誰がいつ行うか | App の作成を伴うので、この Issue では行えない |

#95 の外の 4 Red と #47/#82 の外の 5 Red は、M-1 と D-1 が決まり実装されるまで Red のままである。試験の条件は弱めない。この session では試験を実行していない。

## 12. 親の読み直し（2026-12-31、`bb-q0r5mf`。8 章の子の報告のうち下の行だけを親が command の出力で見た）

本体の側（local の worktree `repo/impl-47`、`feat/47-registration-with-96` の `17c8370`、`packages/superbash/src`）:

| # | 事実（実測） | 場所 |
|---|---|---|
| P-1 | `main.rs` で `Events`・`with_events`・`ConnectionServer` に当たる行は 9 行（import）と 84 行（`ConnectionServer::new(prepare, factory)`）だけである | `main.rs` 9・84 行 |
| P-2 | `ConnectionServer::new` は `events: Events::new(None)` を持つ。`with_events` は「共有の前にだけ効く。既定は callback URL 無し（callback を待つ登録は失敗に成る）」と書く | `mcp/server.rs` 1047〜1065 行 |
| P-3 | UI へ返す `View` の field は `registration_id`・`status`・`code`・`step_id`・`screen`・`action_url`・`retry_after_ms` である。`to_json` が出す key は `registrationId`・`status`・`code`・`stepId`・`screen`・`action`（`{type: open, url}`）・`retryAfterMs` で、`callbackUrl` と state は無い。コメントは「秘密（`context`・state・`credentials`・`reason`）を持たない」 | `mcp/registration.rs` 550〜584 行 |
| P-4 | `begin` の `context` は `registrationId` と `state` を必ず入れ、`callbackUrl` は `events.callback_url()` が在る時だけ入れる | 同 708〜714 行 |
| P-5 | 葉が `interaction` の `wait: callback` を返し、state が無い時は、登録を閉じる枝へ入る（コメント「callback URL が無設定（state を渡していない）。callback 型は登録失敗」） | 同 819〜832 行 |
| P-6 | callback の受け口は `parse_callback_query` と `deliver_callback` で、受理なら 200、他は 400 を返す。利用側 repo の query の検査は、path が `CALLBACK_PATH` の時は掛けない | `mcp/http.rs` 207〜214・305 行 |

Host の側（`gh api` の読取り。`unagents/bantou`）:

| # | 事実（実測） | 場所 |
|---|---|---|
| P-7 | `main` の head は `458099709d8c8a3d09525692f88d163d9117265d`。PR #212 は open・draft で head は `6c1e280264dea6c3180eb0138c87479c7f15ebfc` | `gh api` の応答 |
| P-8 | `packages/desktop/src-tauri/src` の直下の file（下の dir は見ていない）で、`on_navigation`・`on_new_window`・`WebviewBuilder`・`credential/callback` は両方の ref で 0 件。`WebviewWindowBuilder` は `workspace.rs` の 1 行（import）と 197 行（`MAIN_WINDOW_LABEL`）だけ | `main` と PR の head |
| P-9 | `openExternal` は `plugin:shell|open` を呼ぶ | `main` の `packages/desktop/src/tauri/platform.ts` 27・44 行 |
| P-10 | PR の `mcp-app-host.ts` が `bridge` に置く handler は `onsandboxready`・`oninitialized`・`onsizechange`・`onloggingmessage`・`onrequestdisplaymode`・`oncalltool`・`onreadresource`・`onopenlink` の 8 つ。`onopenlink` は `confirmOpenLink` の後に `openExternal` を呼ぶ | PR の `packages/ui/api/mcp-app-host.ts` 115〜175 行 |
| P-11 | PR の `packages/center/src/mcp-apps.ts` は、接続の設定を `effectiveRaw` から取り（168 行）、`url: conn.url`（185 行）、`new URL(String(raw.url))`（198 行）、`StreamableHTTPClientTransport(new URL(c.url), …)`（222 行）を持つ。この file に `fetch(` の行は無い | 同 file |

親が見ていない範囲: Host の `src-tauri/src` の下の dir、`packages/ui`・`packages/center` の他の file、Issue #183 の本文、iframe の `sandbox` 属性（H14）、Desktop から Center への呼出し（H13 の行）。これらは 8 章の子の報告のままである。

帰結【読解】:

- 8 章の帰結（Host に既存の I/F が無い）は、親が見た範囲（P-8〜P-11）と矛盾しない。
- R2 の 4（横取り）には、Host が戻り先の URL を知る事が要る。現行の `View` はそれを出さない（P-3）。したがって R2 は、M-1〜M-3 に加えて D-2 の決定が無いと成立しない。10 章の「本体に新しい endpoint・待ち受け・道具の引数は足さない」は変わらないが、D-2 の (a) を採る時は登録の結果の形（公開 I/F）が変わる。
- 本体の受け口は、利用側 repo の query 無しで callback を受ける（P-6）ので、M-3 の GET は `conn.url` の origin と `/credential/callback` と横取りした query だけで作れる読みである。要求を送って確かめてはいない。

## 13. 前提の更新（2026-12-31、Board `bb-hbw817`、送り主 sam-http。この章が上の章の Gitea の記載より新しい）

- 伝達された事実: 本人が 2026-12-31 11:13:40 に、Gitea の登録を「共通登録画面の ID/PW → 公式の PAT 発行 API」へ変える事を明示して承認した。Gitea の登録は callback に依らない。#149 の ADR 0003 は作成中で、#99・#45・#102 は別に扱う。この session は承認の原文と ADR を読んでいない（Board の伝達だけ）。
- この文書の範囲: #144 は GitHub の callback の供給と、一般の共通イベントの機構に限る。上の章に在る Gitea の旧 OAuth（callback を使う経路）の記載は古い前提で、正式の必要として扱わない。
- 試験: 既存の合成の外部の 4 Red（#95）と 5 Red（#47/#82）は、共通機構の履歴と GitHub の用途として維持する。
- 設計: R2 と `callback-logical-uri-proposal.md` の案（L-1、I-1〜I-4）は変えていない。変えたのは対象の範囲の記載だけである。
