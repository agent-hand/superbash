# 論理 callback URI と Host 向け I/F の技術案（1 枚。proposal。未合意）

> 2026-12-31、Board `bb-0i4i6w`（送り主 sam-http）、session `SB-144-callback-supply-spec`。`callback-url-realization-paths.md` の 9〜12 章（R2）の D-1・D-2 への技術案である。値・名前・採否は Sam の決定で、この文書は決めない（4 章）。対象は GitHub の callback の供給と、一般の共通イベントの機構に限る（Gitea は 2 章の末尾。`bb-hbw817`）。実認可・App の作成・配備・製品の実装・試験の実行はしていない。
>
> **レビュー用の注記（Board `bb-92pllu`、送り主 sam-http）**: この文書の案は本人の承認を得ていない（Board の伝達では本人へ照会中）。未承認の物: L-1 の port と path の値、`returnUrl` という項目の名前（I-1・I-2）、Manifest での受理の実証（未実施）、Host（Bantou #183）の変更（I-3・I-4）。本人の決定として反映したのは、Gitea の旧 callback の経路が不要である事だけである（Board `bb-hbw817` の伝達に拠る。承認の原文は読んでいない）。

## 1. 事実（この session で親が command の出力で見た物だけ）

| # | 事実 | 場所 |
|---|---|---|
| F-1 | GitHub の公式チュートリアルの Prerequisites は「Before following this tutorial, you must set a callback URL for your app. … your callback URL can be `http://localhost:4567/github/callback`.」と書く。対象は登録済みの GitHub App の callback URL である | `github/docs` の `main` の `building-a-login-with-github-button-with-a-github-app.md` 34〜38 行 |
| F-2 | 同じ資料は、配備の時は callback URL を本番の物へ替えるよう書く（「`http://localhost:4567` is only available locally to your computer」）。callback URL は 10 個まで持てる | 同 399〜405 行、`about-the-user-authorization-callback-url.md` 18 行 |
| F-3 | 登録の結果 `View` が出す key は `registrationId`・`status`・`code`・`stepId`・`screen`・`action`（`{type: open, url}`）・`retryAfterMs` で、`callbackUrl` と state は無い | `repo/impl-47`（`17c8370`）の `mcp/registration.rs` 550〜584 行 |
| F-4 | `Screen` の field は `title` と `fields` である。`impl-47` の `apps.rs` の道具の `_meta.ui` は `resourceUri` と `visibility` だけ | 同 112〜115 行、`mcp/apps.rs` 79・103・119 行 |
| F-5 | `impl-48`（`0a895d7`）の `register.js` は、`waiting` の `action` を受けると、Host の能力 `experimental["superbash/auth-webview"]` が在る時だけ、要求 `superbash/auth-webview/open` を `params: { url }` で送る。コメントは、名前が仮である事（仕様 P-30 が未確定）と、SDK の `openLink` を送らない事を書く | `packages/superbash/mcp-app/register.js` 188〜207・245 行 |
| F-6 | `impl-47` の `register.js`（161 行）に `action`・`openLink`・`callback` に当たる行は無い。`impl-47` と `impl-48` は互いの祖先ではない | `git merge-base --is-ancestor` の両方向 |
| F-7 | Host（bantou の PR #212 `6c1e280`）の `McpAppHostDeps` の member は `callTool`・`readResource`・`cancel`・`close`・`confirmViewTool`・`confirmOpenLink`・`openExternal`・`dropView`・`onHeight`・`onInitialized`・`onLog`・`onStatus`・`newCallId` である。設計書の View → Host の表は、列挙した method の他を「error を返す」と書く | `packages/ui/api/mcp-app-host.ts` 37〜56 行、`docs/design/mcp-apps-host.md` の表 |
| F-8 | 本体の callback の route は `CALLBACK_PATH`（`/credential/callback`）の GET で、コメントは「MCP のセッションも `repo` も持たない GET。接続元の範囲の確かめは同じに掛かる」。受理は 200、他は 400 | `impl-47` の `mcp/http.rs` 207〜214・289〜297 行 |

読んでいない物: App Manifest の `redirect_url` の検査の規則、GitHub の callback URL の wildcard の節の本文、`impl-48` の Rust の側の登録の結果の形（`pub struct View` は `impl-48` の `src` に無かった）、Host の `hostCapabilities` の組立て、未設定の method を `AppBridge` がどう落とすか。

## 2. D-1 の案: 論理 loopback callback URI

「論理」は、誰もその address で待ち受けず、認可用 WebView が読み込む前に横取りする事を指す。URI は provider へ出す名札と、Host が横取りを見分ける印の 2 つの役だけを持つ。

| 案 | 形（例。固定値の合意ではない） | 配備・global URL の設定 | provider の受理 | 所見 |
|---|---|---|---|---|
| L-1 | 製品に固定の `http://localhost:<port>/credential/callback` | 不要 | 登録済み App の callback URL としては公式の例と同じ形（F-1）。Manifest の `redirect_url` での受理は**別の未実証** | 提案。path を本体の `CALLBACK_PATH` と揃えると、Center は path と query をそのまま転送できる |
| L-2 | 製品に固定の `http://127.0.0.1:<port>/…` | 不要 | 公式の資料の例を読んでいない。未実証 | L-1 が受理されない時の次の候補 |
| L-3 | 独自 scheme（例 `bantou://…`） | 不要 | 読んでいない。未実証。本体の `interaction` の URL の検査が scheme を限る（`ftp://` を断る試験が在る）ので、本体の検査との整合も未確認 | 採らない |
| L-4 | 配備ごとの到達できる URL | 要る | — | 指示（`bb-q0r5mf`・`bb-0i4i6w`）の外。採らない |

L-1 を採る時の性質:

- M-1 は「正式起動で `Events::new(Some(<製品の定数>))` を `ConnectionServer::with_events` へ渡す」に成る。待ち受けの host・port から推測しない（定数である）。#88 P-HK-14 の「既存の HTTP の設定の明示の値」の文言は、定数を許す形へ直す必要が在る。
- 危険: 横取りしない user agent（既定の browser）で開くと、`code` と state を載せた要求が利用者の機械の `localhost:<port>` へ出て、そこで待つ別の process が受け取り得る。したがって L-1 は「認可の URL は認可用 WebView でだけ開く」事と組でだけ成立する。`impl-48` の `register.js` は既に `openLink` を送らない（F-5）。
- Gitea: この案の対象の外である。Board `bb-hbw817`（送り主 sam-http）の伝達では、本人が 2026-12-31 11:13:40 に、Gitea の登録を「共通登録画面の ID/PW → 公式の PAT 発行 API」へ変える事を明示して承認した。したがって Gitea の登録は callback に依らない（#149 の ADR 0003 は作成中。#99・#45・#102 は別）。この文書は Gitea の旧 OAuth の経路を正式の必要として扱わない。

## 3. D-2 の案: Host 向けの最小の追加 I/F

**既存の欄で callback の識別情報を Host へ返せる物は無い**（F-3・F-4・F-5・F-7。読んだ範囲）。現行で Host へ届くのは認可の URL（`action.url`）だけである。下は最小の追加の案で、名前は全部仮である。

| # | 所 | 追加 | 既存の利用 |
|---|---|---|---|
| I-1 | Superbash `View::to_json` | `action` に戻り先の 1 項目を足す: `{type: "open", url, returnUrl}`。値は `Events::callback_url()`（論理 URI。秘密ではない）。state・`context` は今まで通り出さない | `View`（F-3）。key の追加だけ |
| I-2 | Superbash `register.js` | `superbash/auth-webview/open` の `params` を `{ url, returnUrl }` にする | F-5 の要求。params の 1 項目の追加だけ |
| I-3 | Bantou UI・Desktop（#183） | 能力 `superbash/auth-webview`（仮）を示し、要求を受けたら認可用 WebView で `url` を開く。navigation の scheme・host・port・path が `returnUrl` と完全に一致する時だけ、読み込まずに横取りし、query を I-4 へ渡して WebView を閉じる。一致しない navigation は中継しない | 無い（新規。M-2） |
| I-4 | Bantou Center（#183） | 口 1 つ（例 `mcpAppDeliverCallback(appSessionId, query)`）。`appSessionId` から接続を引き、`new URL(conn.url).origin` + `/credential/callback?` + query の GET を 1 回出す。返すのは受理か否かだけ | `conn.url`（`mcp-apps.ts` 185 行）と本体の既存の route（F-8）。新規は口と GET（M-3） |

守る事（要件の案）:

- `code`・state を載せた query は、WebView → Desktop → Center → 本体の 1 本だけを通す。View（iframe）・model・道具の結果・log へ出さない。I-3 の要求の結果は View へ中身を返さない（`register.js` は結果を使わない。F-5）。View は今まで通り `register_status` で結果を知る。
- 接続の固定: 転送先は、要求を出した View の `appSessionId` の接続だけ。URL・origin を View や query から受け取らない（設計書「接続の URL は UI にも View にも渡さない」と合う）。
- state・owner の固定: 照合は本体の既存の `deliver_callback`（state）と `take_due`（owner）のまま。Host・Center は state を解釈しない。
- 1 回の認可用 WebView につき横取りは 1 回。`returnUrl` は `http:`／`https:` の絶対 URL だけを受ける。

本体に新しい endpoint・待ち受け・道具・道具の引数は足さない。変わる公開 I/F は、登録の結果の `action` の 1 項目（I-1）と、仮の要求の `params`（I-2）である。

## 4. 本人（Sam）の決定に残す事

| ID | 決める事 |
|---|---|
| S-1 | L-1 を採るか。採る時の port と path の値（2 章の例は合意ではない） |
| S-2 | I-1 の項目の名前と、登録の結果の形を変える事の可否（#47・#48・#98 の試験に掛かる） |
| S-3 | I-2・I-3 の能力と要求の正規の名前（仕様 P-30 が未確定） |
| S-4 | I-3・I-4 を #183 の要件に足すか |
| S-5 | Manifest の `redirect_url` が L-1 の形を受理するかの実証を、誰がいつ行うか（App の作成を伴う） |
| S-6 | #88 P-HK-14 の文言の直し |

## 5. 未実証

- Manifest の `redirect_url`・`callback_urls` が `http://localhost:<port>/…` を受理するか（F-1 は登録済みの App の設定の例で、Manifest の検査の記載ではない）。
- 認可用 WebView（Tauri）で、読込みの前に navigation を横取りできるか。実装も試作もしていない。
- Center から本体の `/credential/callback` への GET の到達（読解だけ）。

#95 の外の 4 Red と #47/#82 の外の 5 Red は、S-1・S-2 が決まり M-1 が実装されるまで Red のままである。これらの合成の外部の試験は、共通機構の履歴と GitHub の用途として維持する（`bb-hbw817`）。Gitea の旧 OAuth の必要を示す物としては扱わない。
