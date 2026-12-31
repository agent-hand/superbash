# 汎用 MCP Host での callback の戻り道（13:23訂正仕様を8章に確定記録）

> 最新の本人承認済み決定は8章とADR 0004。以下の旧提案は履歴であり、矛盾する案は採用しない。

> 2026-12-31、Board `bb-afg8zd`（送り主 sam-http）、session `SB-144-generic-callback-spec`。基点 `03557c1`（PR #146 の head）。対象は #144 の GitHub の callback の供給で、相手の Host が Bantou で無い時も成り立つ形に限る。値・名前・採否は Sam の決定で、この文書は決めない（6 章）。実認可・App の作成・配備・製品と試験と ADR の変更・試験の実行はしていない。
>
> **Board `bb-l6c780` の伝達（2026-12-31。送り主 sam-http）**: 共通案は、標準の `ui/open-link`（Bantou の WebView は Host の選択）・既存の callback・`register_status` とする。Bantou 固有の I/F を必須にしない。U-1・U-2 は未承認の候補のまま。D-5 は未決のまま保留。具体的な新しい I/F・期限の値・実装は、この文書で決めていない。
>
> **撤回（Board の伝達に拠る。本人の原文は読んでいない）**: `callback-logical-uri-proposal.md` の L-1（誰も待ち受けない論理 loopback URI を Host が横取りする）と I-1〜I-4（`returnUrl`、`superbash/auth-webview/open`、Center の転送口）は、共通仕様から外す。Bantou だけで成り立つ物だからである。その文書の本文はこの commit では変えていない。

## 1. 実証済み（この session で親が command の出力で読んだ物だけ）

現行 route は `.scratch/sb50-cb-harness`（`cd593a0`。製品 source は #50 のまま）の `packages/superbash/src/mcp/`。公式資料は 2026-12-31 に `main` の raw を取得した。

| # | 事実 | 場所 |
|---|---|---|
| E-1 | MCP Apps の View → Host の要求 `ui/open-link` は `params: { url }`。成功は空の result、拒否・失敗は error（`-32000`、例 `Link opening denied by user`）。「Host SHOULD open the URL in the user's default browser or a new tab.」。Host の能力は `openLinks?: {}` | `modelcontextprotocol/ext-apps` `specification/2026-01-26/apps.mdx` 631〜632・965〜996 行 |
| E-2 | Manifest flow: `redirect_url` は「The full URL to redirect to after a user initiates the registration of a GitHub App from a manifest」。`state` を付けられ、戻りは `redirect_url?code=…&state=…`。`code` は `POST /app-manifests/{code}/conversions` で `id`・`pem`・`webhook_secret` に換える。3 段全部を 1 時間以内に終える | `github/docs` `registering-a-github-app-from-a-manifest.md` 41・53・64・161〜178 行 |
| E-3 | Manifest の `callback_urls` は 10 個まで。`setup_url` は別の項目 | 同 65・66 行 |
| E-4 | ユーザー認可: `redirect_uri` は App の Callback URL のどれかと一致し、追加の parameter を含められない。`state`・`code_challenge`（`S256` だけ）は「Strongly recommended」。戻りは `code` と `state`。合わない `redirect_uri` は `redirect_uri_mismatch` | `generating-a-user-access-token-for-a-github-app.md` 43〜54・156 行 |
| E-5 | wildcard matching が無効の時、redirect URL は callback URL と完全に一致しなければならない。有効の時も host と port は完全一致 | `data/reusables/apps/redirect-uri-wildcard-matching.md` |
| E-6 | MCP の transport: 「Servers MUST validate the `Origin` header on all incoming connections」「SHOULD bind only to localhost (127.0.0.1)」 | `modelcontextprotocol` `specification/2025-06-18/basic/transports.mdx` 76〜77 行 |
| E-7 | 本体の受け口は `GET /credential/callback`。state が期限内の待ちと一致する時だけ 200、他は全部同じ 400。応答は固定の HTML（`no-store`・`no-referrer`）で、受けた値を埋め込まない。登録コマンドは起こさない | `http.rs` 201〜226・289〜297 行、`registration_events.rs` 30 行 |
| E-8 | callback の route に掛かるのは TCP の peer の範囲（`--host` が CIDR の時）だけ。転送 header は見ない。接続 URL の `repo` の検査は callback の path には掛けない | `http.rs` 6〜8・302〜305 行 |
| E-9 | callback URL は `Events::new(Option<String>)` の明示の値だけ（コメント「待ち受けの host・port から推測しない」）。`bind` と `ConnectionServer` の既定は `Events::new(None)` で、正式起動 `serve_connections(server, &cli.host, cli.port)` に値を渡す所は無い | `registration_events.rs` 216〜217 行、`http.rs` 250・392〜396 行、`server.rs` 1052 行、`main.rs` 86 行 |
| E-10 | state は `begin` と `resume` の度に新しく作り、`callbackUrl` と一緒に個別コマンドへ渡す。受領は一致した待ちの state を 1 回で消費する。query の `state` が無い・空・重複は拒む。待ちの期限は最初の `open` から 600 秒 | `registration.rs` 527〜538・706〜722 行、`registration_events.rs` 25・340〜361・493〜512 行 |
| E-11 | 結果を読めるのは owner（MCP セッション。無ければ scope）が一致する `register_status` だけ（`take_due`・`poll`）。callback を届けた側は固定の HTML しか得ない | `registration.rs` 999〜1015 行、`registration_events.rs` 366〜371 行、`server.rs` 542・560 行 |

基点の既存の文書から引いた物（この session では原 source を読み直していない）: 登録の結果 `View` は `action: {type: open, url}` を出し、state と `callbackUrl` は出さない（`callback-logical-uri-proposal.md` F-3）。`impl-48` の `register.js` は標準の `openLink` を送らない（同 F-5）。GitHub の公式チュートリアルは登録済み App の callback URL の例に `http://localhost:4567/github/callback` を挙げる（同 F-1）。setup callback と OAuth の callback は同じ `/credential/callback` で受け、段階は個別の `context` で区別する（`github-credential-registration.md` GQ-6・10）。

## 2. 技術案: 最小のシーケンス

前提: Superbash の HTTP の待ち受けへ、**利用者の browser から** 届く URL が 1 つ在る（3 章）。公開の DNS は必須でない。browser から届く事だけが必須である。

```mermaid
sequenceDiagram
  participant V as View（iframe）
  participant H as Host（任意）
  participant B as 利用者の browser
  participant G as GitHub
  participant S as Superbash（HTTP）
  V->>S: register（道具。Host 経由）
  S-->>V: waiting, action.url（state 入り）, retryAfterMs
  V->>H: ui/open-link { url }
  H->>B: 開く（一般 Host は既定の browser。Bantou は WebView でもよい）
  B->>G: Manifest の作成 または 認可
  G-->>B: redirect: <callback URL>?code=…&state=…
  B->>S: GET /credential/callback?code=…&state=…
  S-->>B: 200 固定の HTML（閉じてよい）／400
  loop retryAfterMs ごと
    V->>S: register_status（Host 経由。owner の一致）
  end
  S-->>V: 次の waiting（次の段の action.url）または completed／failed／expired
```

| # | 案 | 既存の利用・変わる所 |
|---|---|---|
| G-1 | 開く経路は標準の `ui/open-link` だけにする。Host がどの user agent で開くかは Host の事で、Superbash は知らない。Bantou の WebView は、Bantou が `ui/open-link` の実装として選ぶ物で、共通仕様に独自の能力・要求を足さない | E-1。`register.js` の仮の要求（`superbash/auth-webview/open`）を標準の要求へ替える必要が在る |
| G-2 | 戻り先は本体の既存の `GET /credential/callback`。新しい endpoint・relay・道具・道具の引数を足さない | E-7。変更無し |
| G-3 | 2 段（Manifest の `redirect_url` → conversions、次に認可の `redirect_uri`。setup URL を使う時は 3 段）は、同じ callback URL と、段ごとの新しい state で受ける。段の区別は個別コマンドの `context`。Manifest の `redirect_url`・`callback_urls`（・`setup_url`）には同じ 1 つの URL を書き、wildcard matching に依らない | E-2〜E-5・E-10、GQ-6・10 |
| G-4 | 相関は state → 登録の記録 → owner。registrationId・接続の情報を URL に載せない。Host・View は state を解釈しない | E-10・E-11。変更無し |
| G-5 | 再送: 同じ URL を 2 度開いても state は同じで、2 度目の戻りと browser の再読込みは 400（固定の HTML）。値は上書きされない。期限切れ・取消の後の戻りも同じ 400。やり直しは新しい `register` | E-7・E-10。変更無し |
| G-6 | 秘密: `code` は browser → Superbash の 1 本だけを通り、Host・View・model・道具の結果・log へ出さない。View と Host が見るのは `action.url`（state と `code_challenge` を含む。`code_verifier`・`pem`・token は含まない）だけ。URL・state・`code` を model・会話の履歴・log へ出さない（Board `bb-l6c780`）。現行の登録の結果がこれを満たすかは読んでいない（5 章） | E-7・E-11 |
| G-7 | 完了の UX: browser は固定の「Authorization received. You can close this window.」を出すだけ。View は `retryAfterMs` で `register_status` を呼び続け、次の段の `action` が来たら再び `ui/open-link`、`completed` で完了を出す。`openLinks` の能力が無い、または `ui/open-link` が error の時の fallback は、App（View）の画面の中だけに URL を文字として出し、利用者が自分で開く。この URL を model に見える所（道具の結果の text、`ui/message` など）・会話の履歴・log へ出さない（Board `bb-l6c780`） | E-1。View（`register.js`）の変更 |

## 3. 技術案: サーバー単位の実到達 URL

callback URL はサーバー（起動）ごとに 1 つで、接続ごと・登録ごとに変えない。値の形は origin と任意の path prefix に `/credential/callback` を足した物である。

| # | 案 | 内容 |
|---|---|---|
| U-1（候補。未承認） | 配備者の明示の値 | 起動の時に外向きの base URL を 1 つ受け、`Events::new(Some(base + "/credential/callback"))` を `ConnectionServer` と `Bound` の両方へ渡す（E-9）。置き場（CLI の引数か env か）と名前は未決。検査の案: `http:`／`https:` の絶対 URL、userinfo・query・fragment 無し、host が loopback で無い時は `https:` だけ（`code` が平文で流れるのを避ける） |
| U-2（候補。未承認） | 待ち受けからの導出（loopback に限る） | 明示が無く、`--host` が loopback の literal（`127.0.0.1`・`::1`・`localhost`）の時だけ、`http://<その host>:<実際に bind した port>/credential/callback` を使う。根拠にするのは本体が自分で bind した address（`Bound.addr`）だけ |
| U-3（採らない） | 要求からの導出 | `Host`・`Origin`・`X-Forwarded-*`・`Forwarded` の header、接続 URL の query、道具の引数から作る。どれも要求を出す側が決められる値で、認可の `code` の届け先を他人が決める事になる。`bb-mv8dx1` の不採用（接続元が `callbackUrl` を決める形）と同じ理由 |

導出できる条件と、できない条件（U-2）:

- できる: 本体が loopback で待ち受け、Host と browser が同じ機械で、間に中継が無い。この時、MCP の接続 URL の origin と callback の origin は同じである。
- できない（明示が要る）: reverse proxy・TLS の終端の後ろ（scheme・host・port が外と違う）。path prefix を付ける中継（本体は prefix を知らない）。`--host` が CIDR・`0.0.0.0`・非 loopback（どの名前で外から届くかを本体は知らない）。container の port の写し・SSH の port 転送（外の port が違う）。browser が別の機械に在る。
- 「できない」のに明示が無い時: 今と同じく `callbackUrl` を渡さず、callback を待つ step は `NoCallbackUrl` で拒まれる（E-9・E-10）。推測で埋めない。

配備の側の条件（本体は確かめられない）: 中継は `<prefix>/credential/callback` を本体の `/credential/callback` へ query ごと渡す。`--host` が CIDR の時、callback の peer（browser か中継）がその範囲に入る（E-8）。

## 4. 信頼境界（読解）

- callback の GET は認証が無く、MCP の Host・Origin の確かめ（E-6）の外に在る route である。条件は state の一致と peer の範囲だけ（E-7・E-8）。
- 一般の browser で開くと、state は `action.url` として View・Host・browser の履歴に出る。state を知る者は、自分の `code` を先に届けられる（1 回の消費を奪う）。認可の段は `code_challenge`（E-4）で、`code_verifier` を持つ個別コマンドだけが換えられる。**Manifest の段に PKCE に当たる物は無く**（E-2）、他人が作った App の `code` を掴まされ得る。state の秘匿・1 回の消費・owner の一致・期限だけで、悪意ある `code` の混入を防げるとは断定しない。対策の候補（どれも未決・未実証。新しい I/F・期限の値・実装は決めない）: (a) conversions の結果が、登録の期待する owner・対象と合う事を確かめる（conversions の応答に owner が含まれるかは読んでいない）。(b) 後続のユーザー認可の段で確かめてから `completed` にする。受容か対策かは未決のまま保留（6 章 D-5）。
- Manifest の `code` は 1 時間以内に `pem` へ換えられる値で、認可の `code` より重い。U-1 の「非 loopback は https だけ」はこのための案である。

## 5. 未実証

- Manifest の `redirect_url`・`callback_urls` が `http://127.0.0.1:<port>/…`・`http://localhost:<port>/…` を受理するか（F-1 は登録済み App の設定の例）。
- インストール URL の `state` が setup URL への redirect に付いて戻るか（既存の GQ-7）。
- 一般の Host（Bantou 以外）が `ui/open-link` を実際に既定の browser で開くか、`openLinks` を示すか。Host を動かしていない。
- 2 段・3 段が、最初の `open` から 600 秒の期限（E-10）に収まるか。期限は最初の `open` から数え、後の `open` では延ばさない（`registration_events.rs` 291・313 行と、試験名 `deadline_counts_from_first_open` を読んだ。試験は実行していない）。
- 現行の登録の結果が、`action.url`（state 入り）を model に見える所・会話の履歴・log へ載せているか。読んでいない。
- 中継の後ろでの到達。配備していない。
- この案の実装と試験（#95 の外の 4 Red、#47/#82 の外の 5 Red は、U-1 が決まり正式起動が値を渡すまで Red のまま）。

## 6. 未決（Sam の決定に残す事）

| ID | 決める事 |
|---|---|
| D-1 | U-1（未承認の候補）を採るか。採る時の置き場（CLI の引数か env か）と名前、検査の規則（非 loopback の `http:` を拒むか） |
| D-2 | U-2（未承認の候補。loopback に限る導出）を入れるか。入れる時、#88 P-HK-14 の「推測しない」の文言の直し |
| D-3 | `register.js` を標準の `ui/open-link` へ替える事と、能力が無い Host での URL の文字の表示（G-7）の可否 |
| D-4 | Bantou（#183）は `ui/open-link` の実装として WebView を選ぶだけにし、横取り・転送口（旧 I-3・I-4）を要件から外すか |
| D-5 | Manifest の段の `code` の混入の危険（4 章）。state の秘匿・1 回・owner・期限だけで防げるとは断定しない。候補は、conversions の結果と期待する owner・対象の整合、後続の認可での確認。**未決のまま保留** |
| D-6 | 待ちの期限 600 秒と、Manifest の 1 時間・複数の段との関係 |
| D-7 | 5 章の実証（App の作成と実認可を伴う物）を、誰がいつ行うか |

## 7. 2026-12-31 11:48 追補: 通常の接続URLからの導出と任意オプション（技術案、未確定）

本人 11:47「何で起動設定で指定するの？？メリットは？？」、11:47:59「オプション指定レベルの話」と確認。Samの回答は「通常は自動導出し、導出できない構成でのみ上書きできる任意オプション」。3章のU-1/U-2を次の検討順に変更する提案であり、具体的I/F名・製品実装・実サービス対応を本人が承認したものとは扱わない。

- 第1候補はHTTP直接接続の実接続先からcallbackを導出する。Serverが確認済みのscheme/authority/portとMCP経路に対応する自分のcallback経路を用いる。直接bindされたloopback・IPアドレスの場合でも、利用者のブラウザから同じURLへ到達できることが条件。MCP Hostから到達可能であるだけでは不十分。
- Host/Origin/Forwarded/X-Forwarded-*を無条件に信用してcallbackを組み立てない。authorityを既存の信頼境界（自分の実bindアドレス・明示的な許可済みhost等）と照合できる場合のみ自動導出する。照合できないhostnameやproxy経由は推測で補わない。信頼できる接続先の確定方法は現行コードで要検証。
- reverse proxy、TLS終端、外向きpath prefix、port転送等で自動導出できない場合に限り、配備者が外向きbase URLを任意オプションで明示できる候補とする。通常の直接接続で必須の起動設定を増やさない。明示値の正規化、既存routeとの対応、HTTPS、ブラウザ到達性を確認し、不明時は認可開始前に失敗させる。任意オプションの具体名・設定位置は未確定。
- 標準ui/open-link→GitHub→実HTTP callback→register_statusの共通フロー・接続元相関・秘密非露出は維持。Bantou独自横取りやグローバル公開relayは必須にしない。

試験候補: 直接loopback/IPで正しいcallback、自動導出不可能なproxy構成では設定なしで安全に失敗、任意overrideでpath prefixを保持、不正Host/Forwardedで外部宛先へコードを送らない、別ブラウザ環境で到達できない場合の案内。これらは合成試験の候補であり、実GitHubにおけるredirect URI受理は未実証。


## 8. 2026-12-31 13:23 本人承認済み訂正仕様（最新）

本章と [ADR 0004](../adr/0004-http-callback-url-source.md) の決定が、3章・6章D-1/D-2・7章の旧候補に優先する。待受IP/loopback限定案は撤回し、通常の直接HTTP接続先のHostを基準にする。

### 8.1 確定契約

- 通常接続例: `http://192.168.1.203:3000/mcp` → `http://192.168.1.203:3000/credential/callback`。同じマシンに限定しない。利用者のブラウザからの到達が必要。
- 登録開始時に確定したcallback URLをその登録の状態に保持し、resumeでも同じURLを渡す。サーバー全体で待受IPから1つに固定する旧案は採らない。
- 通常接続から導出できないproxy、TLS終端、外側path prefix/port転送等は、必要な場合だけ任意の起動引数 `--callback-base-url <URL>` で公開側baseを指定する。例: `https://sb.example.com/tools` → `https://sb.example.com/tools/credential/callback`。通常接続では指定不要。
- 既存のHost許可範囲を変更しない。未検証のForwarded/X-Forwarded-*を無条件に信用しない。既存route、stateの消費/owner相関、秘密非露出を維持。導出不可を推測で補わない。
- GitHubがLANのHTTP callbackを受理するか、認可コード等の保護、実ブラウザからの到達は実環境検証条件とし、合成試験だけで実証済みとしない。

### 8.2 現行ソースで確認した事実（設計決定ではない）

#177候補a340ba6の実ソースとCargo.lockのrmcp 3.11.0を読取確認した。

| 項目 | 現行実装の根拠 |
|---|---|
| HTTP要求のHost/URI | `server.rs:524–533,1082–1088`、rmcp `tower.rs:1313–1338`：`context.extensions.get::<Parts>()` から取得できる。rmcpはHost headerをAuthorityとして読み、無い場合uri.authorityを参照し、両方ない場合400。 |
| 既存Host照合 | `http.rs:179–199,284–285`、rmcp `tower.rs:1068–1113,1340–1352`：許可リストと文字列照合（case-insensitive、IPv6括弧除去）。現行リストはloopbackと解決済みhostでport未指定。`0.0.0.0` を待ち受けに指定しても、それだけで別のLAN IP/名前のHostが許可されるわけではない。許可範囲を本件で広げない。 |
| scheme | `http.rs:21,242,366–369`：直接受付はTcpListenerとaxum::serve。現行の直接接続はHTTP。TLS終端proxyの外部schemeは本体から自動確定できない。 |
| 登録状態 | `registration.rs:525–540,712–726`：現状はEventsのサーバー単一callback URLをbegin/resumeへ渡す。訂正仕様実現には登録単位の固定URLに変更する必要がある。 |

### 8.3 技術実装・独立試験の候補（#177/#178、本人が細目まで確定したものではない）

- 通常のbeginで既存Host/peer検査を通った要求のauthorityを取得し、直接HTTPの既存routeからURLを構成する。許可hostの任意portを無条件に使わないため、実際のbind portとの照合を候補とする（直接接続とport転送を区別、明示overrideなら外向きportを設定）。登録状態に固定してresumeでは再導出しない。
- 明示値は絶対HTTP(S) URL、userinfo/query/fragmentなし、prefix維持を技術候補とする。非loopback HTTPにおける認可コード/stateの保護とproviderの受理条件は別途安全性・実環境検証を要する。未確認の条件を勝手に許容したり、既存の認可検査を弱めたりしない。
- 代表合成検証：許可済みLAN IPで直接接続、localhost接続、IPv6形式、同一登録中の別要求でURLを書き換えない、未許可Host・不正authority・不正portを拒否、任意override時の外部origin/path保持、proxy情報の無条件信頼なし。旧loopback専用合格はその範囲の履歴として保持し、訂正仕様を満たす最終合格とは区別する。

#144は仕様のみ。実装変更と独立試験は既存 #177/#178、全体結合は #47/#50/#80 で行う。実認可は未実施。
