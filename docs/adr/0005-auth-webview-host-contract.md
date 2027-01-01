# ADR 0005: 認可 WebView の Host 契約（汎用 experimental capability `auth-webview`）

- 状態: Sam レビュー済み（2026-12-31。指示 `bb-ozt3ph`、対象は初版 `49794c7`）。機能契約は採用、8 章の 7 点は確定。実 Host での成立は未検証（10 章）
- 対象 Issue: #206（#80 の項目 4 の未確定事項 P-30。#48 の単体完了とは別の、実 Host との接合）
- 記録日: 2026-12-31（初版 `49794c7`。この版はレビューの反映）
- 基点: `integration/80-04-mcp-app` の `1eed007a30dd04f251ce711627885b7ebc8b12cb`
- 番号: 0001〜0004 は他の branch にあり、この基点には `docs/adr/` が無い。番号は指示のとおり 0005 とした

## 1. この ADR の範囲

共通 App（MCP App の View）が、認可の公式の画面の表示を Host に求める I/F と、Host と App の責務を記録する。
製品コード・試験・仕様書（`docs/specs/`）は、この ADR では変えない。実 Host での認可・GitHub Actions も行わない。

決めるのは App と Host の間の契約だけである。Server の側の結果の形（`action` に URL を入れる、`register_status` で状態を返す）は変えない。

## 2. 根拠（本人の承認と Sam の技術判断）

承認の文は、Issue #206 の本文と、bantou-board が中継した Sam の指示 `bb-krwscu`・`bb-ozt3ph` に書かれた物である。
この ADR の作成者は、本人の会話の原文を直接は読んでいない。

Issue #206 の本文の記載（引用）:

> 本人 2026-12-31 17:12 JST 承認：Bantouは専用WebView、他Hostは標準リンクを許可。MCP Apps標準 ui/open-link の意味は変えない。Bantouは汎用 experimental capability `auth-webview` の {available:boolean} を提示し、Desktop true/非対応shell false。専用open/closeは {id,url}/{id} の明示request、同一Viewの要求ID、古いcloseはno-op、失敗/未対応表示、ネイティブ一窓、通常リンク不変。能力なしの他Hostは標準open-linkが利用可能なら使用可、登録poll/結果表示は同じ、外部窓の自動閉鎖は保証しない。能力ありfalseまたは専用open拒否・失敗時には標準リンクへ代替しない。

項目に分ける。区別は指示 `bb-ozt3ph` による（「本人原文の承認はA1（標準Host互換含む）と提示案、A2以降はその範囲のSam技術判断として区別」）。

| 番号 | 内容 | 区別 |
|---|---|---|
| A1 | Bantou は専用の認可 WebView で開く。他の Host は標準のリンクを使ってよい（標準の Host との互換を含む） | 本人の原文での承認（A1 と、提示された案） |
| A2 | MCP Apps 標準の `ui/open-link` の意味は変えない。通常のリンクの動きは変えない | A1 の範囲の中の Sam の技術判断 |
| A3 | Bantou は、汎用の experimental capability `auth-webview` を `{available: boolean}` で示す。Desktop は `true`、対応しない shell は `false` | 同上 |
| A4 | 専用の open は `{id, url}`、close は `{id}` の明示の request とする | 同上 |
| A5 | `id` は同じ View の要求 ID である。古い close は no-op とする | 同上 |
| A6 | 失敗・未対応は表示する | 同上 |
| A7 | ネイティブの認可の窓は 1 つとする | 同上 |
| A8 | 能力を示さない他の Host では、標準の open-link が使えるなら使ってよい | 同上 |
| A9 | 登録の poll と結果の表示は、どの Host でも同じである | 同上 |
| A10 | 外部の窓を自動で閉じる事は保証しない | 同上 |
| A11 | 能力があって `false` の時、または専用の open が拒否・失敗した時は、標準のリンクへ代替しない | 同上 |

4〜8 章の method 名・結果の形・競合の扱いは、指示 `bb-krwscu` の技術 I/F と、レビューの指示 `bb-ozt3ph` の確定を作成者が文書にした物である。本人が各行を個別に承認した物では無い。

## 3. 実測

### 3.1 同梱 SDK の読取り（作成者）

対象は同梱の SDK `packages/superbash/mcp-app/vendor/ext-apps-app-with-deps.js`（`vendor/README.md` の記載では npm `@modelcontextprotocol/ext-apps` 2.2.0、sha256 `be6f5bafeff83ef89d8722df37714f462e87704cd9ed9ea01e9cb289ae40b3f2`）。2026-12-31 に基点 `1eed007a` の file を文字列の検索で読んだ。動かしての確認はしていない。

| 番号 | 実測 |
|---|---|
| M1 | `ui/open-link` の request の params は `url` だけで、説明は「URL to open in the host's browser」である |
| M2 | `ui/open-link` の結果は `isError`（任意の boolean。説明は「True if the host failed to open the URL (e.g., due to security policy).」）で、他の key も通す |
| M3 | `app.openLink(params, options)` は、初期化済みを確かめて `ui/open-link` の request を送る。`sendOpenLink` は同じ物である |
| M4 | Host の capability の schema に `experimental`（説明は「Experimental features keyed by identifier.」。識別子を key とし、値は文字列を key とする object）と `openLinks`（任意の `{}`。説明は「Host supports opening external URLs.」）がある |
| M5 | `app.getHostCapabilities()` は、初期化で受けた Host の capability をそのまま返す |
| M6 | `app.request(request, resultSchema, options)` は、標準に無い method では結果の schema を第 2 引数に求める（無いと `TypeError`「... is not a spec method; pass a result schema as the second argument to request().」） |
| M7 | App の側の `assertCapabilityForMethod` が見るのは `sampling/createMessage` だけである |
| M8 | Host から App への request `ui/resource-teardown`（params は `{}`）があり、App は `onteardown` で受ける。App から Host への通知 `ui/notifications/request-teardown` がある |

読み取れる事:

- 標準の `ui/open-link` には、開いた物を閉じる要求と、開いた物を識別する ID が無い（M1・M2）。専用の WebView の開閉を標準の method の意味を変えずに足すには、別の method が要る（A2）。
- `{available: boolean}` は `experimental` の値の形に収まる（M4）。標準に無い method は `app.request` に結果の schema を渡せば送れる（M6）。

### 3.2 InMemoryTransport での実測（Sam。指示 `bb-ozt3ph` の記載）

次は Sam のレビューの指示に書かれた実測である。作成者は再現しておらず、手順と記録は読んでいない。「203」は指示の表記のままである。

- 環境: 203、AppBridge 1.7.5、sdk 1.32.2、InMemoryTransport。

| 番号 | 実測（指示の記載） |
|---|---|
| M9 | experimental capability が伝播した |
| M10 | カスタムの handler が受理された |
| M11 | 未登録の method は `-32601` になった |
| M12 | 標準の open-link は 0 件だった |

- 実 iframe では未検証である（指示の記載）。

## 4. 決定: capability

Host は、`ui/initialize` の結果の `hostCapabilities.experimental["auth-webview"]` で能力を示す。

```json
{ "experimental": { "auth-webview": { "available": true } } }
```

- 名前は `auth-webview` で、Host の名前・製品の名前を含めない（汎用。A3）。
- `available: true`: 専用の認可 WebView を開閉できる（Bantou Desktop）。
- `available: false`: この capability を知っているが、今の環境では専用の WebView を出せない（Bantou の対応しない shell）。
- key が無い: この契約を知らない Host（他の Host）。
- key があって `available` が boolean で無い時は、`false` と同じに扱う（fail closed）。

App が見る 3 つの場合:

| 場合 | `experimental["auth-webview"]` | App の動き |
|---|---|---|
| C1 | `{available: true}` | 専用の `auth-webview/open` を送る（5 章）。`ui/open-link` は送らない |
| C2 | `{available: false}`、または key があって `available` が不正 | 表示の要求を送らない。未対応を表示する。`ui/open-link` へ代替しない（A11） |
| C3 | key が無い | `hostCapabilities.openLinks` があれば、標準の `ui/open-link` を使ってよい（A8）。意味は標準のままで、外部の窓を閉じる事は保証しない（A10）。`openLinks` も無ければ、未対応を表示し、何も送らない（送信 0） |

### 追記（2027-01-01、#240）: 外部の入口と C1〜C3

- Host へ渡す `url` は、`--callback-base-url` が在る時、中継 form ではその path の前置きを含む URL になる（ADR 0004 の 7）。method・params・検査は変わらない。
- C1〜C3 の分け方と、C1・C2 で標準のリンクへ代替しない規則（A6・A11）は変えない。専用の open の拒否・失敗でも、これまでどおり代替しない。
- 専用の WebView を持たない Host の環境で標準のリンクを使わせるには、Host がその環境で `auth-webview` の key を示さない（C3）。`available: false` は「代替もしない」の意味のまま残す。どちらを示すかは Host の判断で、Superbash は Host の名前で分けない。

## 5. 決定: request

どちらも App から Host への JSON-RPC の request で、成功の結果は空の object `{}` である。

| method | params | 成功の結果 | 意味 |
|---|---|---|---|
| `auth-webview/open` | `{ "id": string, "url": string }` | `{}` | 専用の認可 WebView で `url` を開く |
| `auth-webview/close` | `{ "id": string }` | `{}` | その `id` で開いた WebView を閉じる |

- `id` は View が付ける要求 ID で、秘密では無い、View の中で一意な短い文字列である。open ごとに新しくする。
- Host は、WebView を「開いた View」と「その `id`」の組で持つ（同一 View / generation。A5）。どの View からの要求かは Host の側の View の相関で決め、`id` の値では決めない。`id` で他の View の WebView へは届かない。
- close は、同じ View の今の `id` と一致する時だけ WebView を閉じる。古い `id`・知らない `id`・既に閉じた `id` の close は何もせず、成功の `{}` を返す（no-op。A5）。
- 古い open・close は世代で抑える。開く途中に届いた、その `id` の close は、その open の取消として扱う。
- open の成功は、Host が WebView を開く事を受けた事を表す。認可の完了は表さない。完了は、どの Host でも `register_status` の poll で知る（A9）。
- 拒否・失敗は JSON-RPC の error で返す（既存の SDK の error の形。この契約のための新しい error code は足さない）。窓が塞がっている時（busy）も同じである。
- App は、失敗を「認可画面を開けない」と表示する。表示に URL・秘密を出さない。`ui/open-link`・別の窓・link・埋込みで代替しない（A6・A11）。
- `url` の検査は、Host の既存の URL の検査を再利用する。`http`・`https` だけを受け、userinfo のある URL を拒否し、長さの上限は 2048 文字とする。同意は毎回取る。provider・URL の allowlist は新しく作らない。native の ACL の隔離は保つ。
- 標準の `ui/open-link` の method・params・結果・意味は変えない。Bantou の通常のリンクの動きも変えない（A2）。

## 6. Host と App の責務

| 役 | 行う事 | 行わない事 |
|---|---|---|
| Host（Bantou） | capability を示す。`url` を検査して同意を取り、open で専用の WebView を開く。同じ View の新しい open では、前の窓を閉じてから開く。一致する close で閉じる。View の teardown でその View が開いた WebView を閉じる。ネイティブの認可の窓を 1 つに保つ（A7） | 他の View が開いた WebView を勝手に閉じる事。`ui/open-link` の意味を変える事。認可の完了の判定。利用者が窓を手で閉じた時に認可の成功を知らせる事 |
| App（共通 App） | capability を見て C1〜C3 を選ぶ。open ごとに `id` を付ける。7 章の close が必須の場面で、直前の専用の `id` を close する。失敗・未対応を表示する。`register_status` を poll して結果を表示する | C1・C2 での `ui/open-link` への代替。無断の再試行。URL・Token を画面の入力欄で扱う事。外部サイトの埋込み。無限の待ち |
| Server | `action` の URL と `register_status` の状態を返す（今の形のまま） | Host の WebView の制御 |

## 7. 正常・失敗・競合・取消の I/F

close が必須の場面（C1 で専用の open を送った後）: App は、次のどの遷移でも、直前の専用の `id` の close を送る。

- `input_required` への遷移
- 終りの状態（`completed`・`failed`・`cancelled`・`expired`）
- 利用者の取消
- teardown
- 新しい action

| 番号 | 場面 | Host | App |
|---|---|---|---|
| F1 | 正常（C1） | open `{id, url}` に `{}` を返し、WebView を開く | 待ちを表示して poll する。`completed` で close `{id}` を送り、完了を表示する |
| F2 | action の URL が替わる | 同じ View の新しい open を受けたら、前の窓を閉じてから、新しい `url`・新しい `id` で開く。古い open・close は世代で抑える | 直前の `id` の close を送り、新しい `id` で open を 1 回送る。古い `id` の close が後から届いても no-op になる |
| F3 | 古い close | 今の `id` と違う close に `{}` を返し、何もしない | 結果を成功として扱う |
| F4 | open の拒否・失敗（C1） | JSON-RPC の error を返す | 「認可画面を開けない」と表示する（URL・秘密を出さない）。代替も無断の再試行もしない。poll と結果の表示は続ける（A9） |
| F5 | `available: false`・`available` が不正（C2） | 何も受けない | 未対応を表示する。代替しない |
| F6 | 他の View が窓を持っている（busy） | 新しい open を error で拒否する。持っている View の WebView は閉じない（A7） | F4 と同じ（区別しない） |
| F7 | View の teardown | その View が開いた WebView を閉じ、その `id` を無効にする | `ui/resource-teardown` を受けたら、今の `id` の close を送る（届かなくても Host が閉じる） |
| F8 | 利用者の取消・期限・失敗 | 一致する close で閉じる | `register_cancel` の後、または `cancelled`・`expired`・`failed` を見た後に close を送り、終りを表示する |
| F9 | 能力の無い Host（C3） | 標準の `ui/open-link` を標準の意味で扱う | `openLinks` があれば `ui/open-link` を送ってよい。close は送らない。外部の窓は閉じられない前提で、poll と結果の表示は同じにする（A9・A10）。`openLinks` が無ければ未対応を表示し、何も送らない |
| F10 | `input_required` への遷移 | 一致する close で閉じる | 直前の専用の `id` の close を送ってから、追加の入力の画面を出す |
| F11 | 開く途中の close | その open を取消として扱い、窓を残さない | 結果を成功として扱う |
| F12 | 利用者が窓を手で閉じる | 認可の成功を知らせない | 表示へ戻り、poll と取消を続ける |
| F13 | C3 で `ui/open-link` が `isError: true` を返す、または throw する | （標準のまま） | 失敗を表示する。無断の再試行も代替もしない。poll は続ける |

poll は、どの場合も既存の期限・取消で閉じる。無限の待ちは無い。

## 8. Sam のレビューで確定した点

初版 `49794c7` で未確定とした 7 点は、指示 `bb-ozt3ph`（Sam の実読レビュー）で次のとおり確定した。指示は、これを「既存仕様に沿う技術判断」とする。本人が各点を個別に承認した物では無い。

| 番号 | 点 | 確定 | 反映先 |
|---|---|---|---|
| 1 | 拒否・失敗の error と、busy の区別 | JSON-RPC の error（既存の SDK の error の形）。個別の新しい error code は不要。URL・秘密を出さず「認可画面を開けない」と表示する。busy も同じ | 5 章、F4・F6 |
| 2 | 同じ View の新しい open | 前の窓を閉じてから開く。古い open・close は世代で抑える。開く途中の close は取消として扱う。他の View は拒否する | 5 章、F2・F6・F11 |
| 3 | 利用者が窓を手で閉じた時 | 認可の成功を知らせない。App は表示へ戻り、poll・取消 | F12 |
| 4 | C3 で `openLinks` も無い時 | 未対応を表示し、送信は 0 | 4 章 C3、F9 |
| 5 | key があって `available` が不正な時 | `false` と同じ（fail closed） | 4 章 C2、F5 |
| 6 | `url` の検査 | Host の既存の URL の検査を再利用する。`http`・`https` だけ、userinfo は拒否、上限 2048 文字、毎回同意。provider・URL の allowlist は新設しない。native の ACL の隔離を保つ | 5 章 |
| 7 | 標準の `openLink` の `isError`・throw | 表示する。無断の再試行・代替は無い | F13 |

同じ指示で足された点: poll は既存の期限・取消で閉じ、無限の待ちは無い。`input_required` への遷移の時も直前の専用の close が必須で、終りの状態・取消・teardown・新しい action も同じである（7 章）。`id` は秘密で無い、View の中で一意な短い文字列で、Host の側の View の相関を信用し、他の View へ越境できない（5 章）。

名称・型・分岐（C1〜C3）は初版から変えていない。

## 9. 現行の物との差（この ADR では直さない）

基点 `1eed007a` の現行の物は仮の I/F で、この契約と次の点が違う。実装と独立試験は別の Issue で合わせる。

| 物 | 現行 | この ADR |
|---|---|---|
| capability の名前（`mcp-app/register.js` の `AUTH_WEBVIEW_CAPABILITY`、試験の `JUNCTION.displayCapability`） | `superbash/auth-webview`。key があるかだけを見る | `auth-webview`。`available` の真偽を見る |
| open の method（`AUTH_WEBVIEW_METHOD`、`JUNCTION.displayMethod`） | `superbash/auth-webview/open`、params は `{url}` | `auth-webview/open`、params は `{id, url}` |
| close | 無い | `auth-webview/close` `{id}`。`input_required`・終りの状態・取消・teardown・新しい action で必須 |
| 失敗の表示 | 専用の要求の結果・失敗を使わない | 「認可画面を開けない」と表示する |
| 能力の無い Host（試験 UI-14） | `ui/open-link` を送らない事を求める | `openLinks` があれば `ui/open-link` を使ってよい（C3）。無ければ未対応を表示し、送信 0 |
| 断られた時（試験 UI-13） | 代替しない | 同じ（F4） |
| 仕様 `docs/specs/credential-interface.md` の P-30 | 未決。「外部の browser への代替はしない」 | C1・C2 では代替しない。C3 は標準のリンクを許す |

## 10. 検証の状態

- 実施（作成者）: 3.1 の SDK の文字列の検索、9 章の現行の物の読取り、2 章の引用と Issue #206 の本文の一致の照合。
- 実施（Sam。指示の記載）: 初版 `49794c7` の実読レビュー、3.2 の InMemoryTransport での実測。作成者は再現していない。
- 未実施: 実 iframe・実 Host（Bantou Desktop・対応しない shell・他の Host）での動作、Bantou の Host の実装との照合（作成者は読んでいない）、製品と試験の変更、GitHub Actions。
- この契約が実 Host で成立するとは、この ADR は主張しない。
