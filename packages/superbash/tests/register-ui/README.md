# 共通登録画面（共通 App）の独立試験（Issue #98、#207）

製品の実装（#48、#208）とは別の担当が書いた試験である。製品の file は変更していない。

- #98: 試験の最初の版（UI-01〜UI-14）。
- #207: 認可の画面の表示の I/F の期待を、固定 ADR 0005 の契約に合わせ（UI-04〜UI-14 の該当の assert）、UI-15〜UI-22 を足した。

## 固定した仕様

- #89 `docs/specs/credential-interface.md` 第 12 版（41a857d）: 5.2、8.3、10 章（P-13、P-28〜P-31）
- #88 `docs/specs/oauth-authorization-flow.md` 第 8 版（e4ca93e）: P-HK-9〜11、P-HK-23・24、P-HK-30・31、P-HK-33〜36、P-HK-39
- #206 `docs/adr/0005-auth-webview-host-contract.md`（ADR 0005、8ff8a1e8）: C1〜C3、F1〜F13、5〜7 章

## 構成

- `register-ui.test.mjs`: 試験の本体（UI-01〜UI-27）。
- `helpers/synthetic-host.mjs`: 共通 App の実物（`mcp-app/register.html`・`register.js`・同梱の公式 SDK）を、`src/mcp/apps.rs` の `build_app_html` と同じ組立てで 1 枚にし、headless Chrome の sandbox iframe に載せる。親ページが合成 Host で、共通 App からの要求に答え、全ての message を記録する。Chrome は CDP で操作する。
- superbash 本体・実 Host・実 WebView・provider は使わない。値は全て合成である。認可用 WebView は模型（開閉の記録）だけで、何も開かない。

- `settings-nav-231.test.mjs`: 設定一覧から登録画面への遷移の結合試験（NAV-01〜NAV-05、Issue #231、ADR 0007）。上の 2 つと違い、実際の superbash を起動し、その `resources/read` の HTML を載せる。先に `cargo build` が要る。実行の方法と環境変数は file の先頭に書いた。

## 実行の手順

```sh
cd packages/superbash
node --test tests/register-ui/register-ui.test.mjs
```

- node は global の `WebSocket`・`fetch` を使う（実測は v24.16.0）。npm の依存は無い。
- Chrome が要る。既定の場所に無い時は `SUPERBASH_TEST_CHROME` に実行 file を指定する。
- `SUPERBASH_TEST_APP_DIR` は、別の App の dir（`register.html`・`register.js`・`vendor/`）を載せるためにある。試験そのものの自己検査と、merge の前の製品の候補の確認に使う。通常は指定しない。
- 全件を file の順に実行する。UI-07・UI-14〜17・UI-19・UI-22 は、前の試験（UI-04・UI-05・UI-14）が記録した表示と比べるので、単独では実行できない（前の試験が不合格の時は、これらも不合格になる）。

## 合成 Host の能力の 3 つの場合（ADR 0005）

- C1: `hostCapabilities.experimental["auth-webview"]` が `{ available: true }`。共通 App は専用の `auth-webview/open`（`{ id, url }`）・`auth-webview/close`（`{ id }`）を使う。
- C2: key があり、`available` が `true` 以外（`false`、文字列、数、`available` 無し）。共通 App は表示の要求を何も送らず、未対応を表示する。
- C3: key が無い。Host が `openLinks` を示す時だけ、標準の `ui/open-link` を action につき 1 回送る。`openLinks` も無い時は未対応を表示する。

## 項目と対応

| 試験 | 見る事 | 仕様 |
|---|---|---|
| UI-01 | 本体の HTML から title・説明・欄だけを作り直す。HTML の中の script・埋込み・link・外の resource は動かない・読まれない | #89 5.2 |
| UI-02 | 送信を宣言しない画面では送信の button を出さない | #89 5.2 |
| UI-03 | 開始は `register_submit({uri, values})` だけ。必須の欄が空なら送らない | #89 5.2 |
| UI-04 | 認可待ち。表示の要求は action につき 1 つ。`register_status({registrationId})` で状態を取る | #89 T-09 |
| UI-05 | `completed` で、操作無しで完了の表示へ進む | #89 T-10・T-12・T-52 |
| UI-06 | `failed` で、失敗の表示へ進み、入力の欄を出さない | #89 T-11 |
| UI-07 | 認可待ち・完了・失敗の表示は互いに違う（結果の text は同じにしてある） | #98 E3 |
| UI-08 | `cancelled`・`expired` で終りの表示へ進む | #88 P-HK-39 |
| UI-09 | `input_required` の `uri` の画面を同じ共通 App に出し、`register_submit({registrationId, stepId, values})` で返す | #89 T-43・T-44・T-50、#88 P-HK-23・24 |
| UI-10 | `password` 型の欄の値は `register_submit` の `values` にだけ入り、送った後は画面・console に残らない。`invalid_input` の後は同じ `stepId` で入れ直せる | #89 T-53・T-54、#88 P-HK-33〜36・T-47 |
| UI-11 | `register_status` が `input_required` を返すと、操作無しで追加の入力の画面へ進む | #89 T-52、#88 T-46 |
| UI-12 | 待ちの間に `action` の URL が替わると、新しい URL の表示を 1 回だけ求める | #89 T-52、#88 P-HK-31 |
| UI-13 | Host が表示の要求を断っても、別の窓・link・埋込み・Token の欄で代りにしない | #88 P-HK-30、#98 E3 |
| UI-14 | C3（`openLinks` 有）: 標準の `ui/open-link` を action につき 1 回だけ送り、専用の open・close は送らず、poll と結果の表示は同じ | ADR 0005 C3・F9・A8〜A10 |
| UI-15 | C2: `available` が `false`・不正の Host では、表示の要求を何も送らず、未対応を表示する。未対応の表示の後も `register_status` の poll は続き、その後の状態で送信 0・URL の非露出を見る | ADR 0005 C2・F5・A9・A11 |
| UI-16 | C3 で `openLinks` も無い Host: 未対応を表示し、何も送らない。poll の継続・送信 0・非露出は UI-15 と同じに見る | ADR 0005 C3・F9・A9 |
| UI-17 | C3 の標準リンクの失敗（`isError: true`・throw）: 失敗を表示し、再試行も代替もせず、poll は続ける | ADR 0005 F13 |
| UI-18 | 複数の action と古い id: 新しい action ごとに新しい id で開き、各 id の close を 1 回ずつ送り、最後の close は今の id | ADR 0005 F1〜F3 |
| UI-19 | 専用の open の拒否・busy: 「認可画面を開けない」と表示し、再試行も代替もせず、poll と結果の表示は続ける | ADR 0005 F4・F6・A11 |
| UI-20 | 利用者の取消と手で閉じた窓: 手で閉じられても開き直さず poll を続け、取消で直前の id の close を送り、取消の後に poll も open も足さない | ADR 0005 F8・F12 |
| UI-21 | teardown: `ui/resource-teardown` を受けたら、今の id の close を送り、その後は poll も open も足さない | ADR 0005 F7 |
| UI-22 | open の応答の遅延（8 秒）: 応答を待つ間に完了すると、close が遅延の間に届き（合成 Host の取消の記録にその id があり、open の event が無い）、open は 1 回、close はその id に 1 回で、窓は開かず、遅れた応答で表示が戻らない | ADR 0005 F11・5 章 |
| UI-25 | 欄の `display: "list"` は radio・checkbox の一覧になり、送る値の形・必須の検査は選択欄と同じ。`submitLabel` は button の文字になる | #230 |
| UI-26 | 表示の宣言が無い画面と、知らない `display` は、前と同じ選択欄と「登録」のまま | #230 |
| UI-27 | 認可待ちの `action.userCode` を待つ間だけ出す。同じ action では開き直さず、次の画面・終りで消す | #230 |

## 結果（実測。2026-12-31、node v24.16.0、macOS の Google Chrome）

- 製品の候補（#208 の PR #211 の head `fa0053275f46b98420af5707c9f8e86d547e6c01` の `register.js` だけを、repo の外の写しに取り込み、`SUPERBASH_TEST_APP_DIR` で指した）: 22 件中 22 件合格（1 回の実行、約 133 秒）。
- 基点 `2fca44f1`（`integration/80-04-mcp-app`）の製品の共通 App: 22 件中 4 件合格（UI-01〜UI-03、UI-10）、18 件不合格。
  - UI-04〜06・08・11〜13・18・20・21 は、専用の `auth-webview/open` を待つ所で時間切れになる（UI-09 は入力の後の表示の要求）。
  - UI-07・UI-14〜17・UI-19・UI-22 は、前の試験の表示が得られていないために不合格になる。
- #208 が `integration/80-04-mcp-app` に入った後の再実行は、まだしていない。

## 試験そのものの自己検査

- #98 の版（UI-01〜UI-14、旧 I/F）では、作業用の場所（repo の外）に参照用 App と変異版 10 件を作って確かめた（参照用 App は 14 件合格、変異版は全て狙った試験が不合格）。この結果は旧 I/F の試験に対する物で、今の 22 件には当てはまらない。
- #207 の版（今の 22 件）では、参照用 App と変異版による自己検査はしていない。確かめたのは、上の 2 つの実行（契約に合わせた候補は全件合格、合わせる前の App は 18 件不合格）だけである。
- そのため、「送らない事」を見る試験（UI-15・UI-16 など）が、違反した App を実際に不合格にするかは確かめていない。

## 仕様が決めていない点・試験の側で置いた物

実装が別の形に決めた時は、`helpers/synthetic-host.mjs` の次の所だけを合わせる。

- `JUNCTION.displayMethod`（`auth-webview/open`）・`JUNCTION.closeMethod`（`auth-webview/close`）・`JUNCTION.displayCapability`（`auth-webview`）: ADR 0005 の名前である。実 Host がこの名前に対応しているかは確かめていない。
- `JUNCTION.externalOpenMethod`: MCP Apps 標準の `ui/open-link`（同梱 SDK の `openLink`）。合成 Host は届けば記録する。
- `JUNCTION.openFailedText`: 専用の open の拒否・失敗の時の表示に含まれる文「認可画面を開けない」（ADR 0005 5 章・F4）。
- `JUNCTION.submitSelector`・`JUNCTION.cancelSelector`: 送信と取消の button（現行の `#submit`・`#cancel`）。
- `screenHtml`: 本体が画面定義から作る HTML の形。初期画面は現行の `apps.rs` に合わせた。`select`・`multiselect` の欄の HTML の形は仕様に無く、仮に `<select name>`・`<select name multiple>` と `<option value>` を置いた。`multiselect` の値は文字列の配列で送ると仮定した。
- 合成 Host の WebView の模型: open で開く（開いている時は前の窓を閉じてから開く）。close は今の id と一致する時だけ閉じ、古い id・知らない id は何もせず `{}` を返す。開く途中に届いた close はその open の取消として扱い、窓を残さない。道具の結果の `status` からは閉じない。
- 待ち時間: 状態の切替は 8〜20 秒の内に起きる事を待つ。共通 App の `register_status` の間隔がこれより長い実装では、時間切れで不合格になる。間隔は仕様に無い。

## この試験で確かめない事

- 実 Bantou Host の認可用 WebView の開閉・切替、実 WebView からの callback の到達（#89 8.4）。
- superbash 本体の側の動作（`register_status`・`register_cancel` の結果、`stepId` の発行、password の保持と破棄、log）。合成 Host が結果を作って返すだけである。
- Host／Center の側で password が履歴・model・確認表示・log に出ない事（#89 P-31）。
- 3 provider の公式の画面。
