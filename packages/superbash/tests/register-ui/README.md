# 共通登録画面（共通 App）の独立試験（Issue #98）

製品の実装（#48）とは別の担当が書いた試験である。製品の file は変更していない。

## 固定した仕様

- #89 `docs/specs/credential-interface.md` 第 12 版（41a857d）: 5.2、8.3、10 章（P-13、P-28〜P-31）
- #88 `docs/specs/oauth-authorization-flow.md` 第 8 版（e4ca93e）: P-HK-9〜11、P-HK-23・24、P-HK-30・31、P-HK-33〜36、P-HK-39

## 構成

- `register-ui.test.mjs`: 試験の本体（UI-01〜UI-14）。
- `helpers/synthetic-host.mjs`: 共通 App の実物（`mcp-app/register.html`・`register.js`・同梱の公式 SDK）を、`src/mcp/apps.rs` の `build_app_html` と同じ組立てで 1 枚にし、headless Chrome の sandbox iframe に載せる。親ページが合成 Host で、共通 App からの要求に答え、全ての message を記録する。Chrome は CDP で操作する。
- superbash 本体・実 Host・実 WebView・provider は使わない。値は全て合成である。認可用 WebView は模型（開閉の記録）だけで、何も開かない。

## 実行の手順

```sh
cd packages/superbash
node --test tests/register-ui/register-ui.test.mjs
```

- node は global の `WebSocket`・`fetch` を使う（実測は v24.16.0）。npm の依存は無い。
- Chrome が要る。既定の場所に無い時は `SUPERBASH_TEST_CHROME` に実行 file を指定する。
- `SUPERBASH_TEST_APP_DIR` は、試験そのものの自己検査（別の App を載せる）のためだけにある。通常は指定しない。

## 項目と対応

| 試験 | 見る事 | 仕様 |
|---|---|---|
| UI-01 | 本体の HTML から title・説明・欄だけを作り直す。HTML の中の script・埋込み・link・外の resource は動かない・読まれない | #89 5.2 |
| UI-02 | 送信を宣言しない画面では送信の button を出さない | #89 5.2 |
| UI-03 | 開始は `register_submit({uri, values})` だけ。必須の欄が空なら送らない | #89 5.2 |
| UI-04 | 認可待ち。表示の要求は action につき 1 つ。`register_status({registrationId})` で状態を取る。Token・password の欄が無い | #89 T-09 |
| UI-05 | `completed` で、操作無しで完了の表示へ進む。結果の `status` だけで認可の画面を閉じてよい時が決まる | #89 T-10・T-12・T-52 |
| UI-06 | `failed` で、失敗の表示へ進み、入力の欄を出さない | #89 T-11 |
| UI-07 | 認可待ち・完了・失敗の表示は互いに違う（結果の text は同じにしてある） | #98 E3 |
| UI-08 | `cancelled`・`expired` で終りの表示へ進む | #88 P-HK-39 |
| UI-09 | `input_required` の `uri` の画面を同じ共通 App に出し、`register_submit({registrationId, stepId, values})` で返す | #89 T-43・T-44・T-50、#88 P-HK-23・24 |
| UI-10 | `password` 型の欄の値は `register_submit` の `values` にだけ入り、送った後は画面・console に残らない。`invalid_input` の後は同じ `stepId` で入れ直せる | #89 T-53・T-54、#88 P-HK-33〜36・T-47 |
| UI-11 | `register_status` が `input_required` を返すと、操作無しで追加の入力の画面へ進む | #89 T-52、#88 T-46 |
| UI-12 | 待ちの間に `action` の URL が替わると、新しい URL の表示を 1 回だけ求める | #89 T-52、#88 P-HK-31 |
| UI-13 | Host が専用の認可 WebView の要求を断っても、外の browser を開く一般の要求（`ui/open-link`）・別の窓・link・埋込み・Token の欄で代りにしない | #88 P-HK-30、#98 E3 |
| UI-14 | 専用の認可 WebView の能力を示さない Host でも、同じく代りにしない | #88 P-HK-30、#98 E3 |

外の browser を開く一般の要求（`ui/open-link`）が 1 件も無い事は、認可待ちを通る全ての試験（UI-04・UI-12〜14）で見る。

## 結果（実測。基点 fcd3e4b の製品の共通 App）

- 14 件中 4 件合格（UI-01〜UI-03、UI-14）、10 件不合格（UI-04〜UI-13）。
- UI-14 が現行の共通 App で合格するのは、現行の App が認可待ちで Host に何も求めないためである。UI-14 は代りの手段を取らない事だけを見るので、何もしない実装は合格する。
- 不合格は、現行の共通 App に無い動作を待つ所で時間切れになる（UI-04〜06・08・11〜13 は「Host への表示の要求」、UI-09・10 は追加の入力の画面の表示）。UI-07 は UI-04〜06 の表示を使うので、それらが不合格の間は不合格になる。
- 実装（#48）の後に全件が合格するかは、実装の後に再実行して確かめる。

## 試験そのものの自己検査（提出物に含めない）

作業用の場所（repo の外）に、仕様の読みどおりに動く最小の参照用 App と、それに違反を 1 つずつ入れた変異版 10 件を作って確かめた。

- 参照用 App: 14 件合格。参照用 App は、専用の認可 WebView の要求（`JUNCTION.displayMethod`）だけを送り、`ui/open-link` は呼ばない。
- 変異版 10 件: 全て、狙った試験が不合格になった（断られた時の `window.open`／link／`ui/open-link` での代替 → UI-13、能力が無い時の `ui/open-link` → UI-14、password の欄を消さない／console に出す → UI-10、同じ action で毎回表示を求める／待ちの画面に iframe を埋め込む → UI-04、完了と失敗の表示が同じ → UI-07、追加の入力に `uri` を付ける → UI-09）。
- 参照用 App は、この試験を書いた担当の仕様の読みで作った物である。読みの誤りはこの検査では見つからない。

## 仕様が決めていない点（仮に置いた物）

実装が別の形に決めた時は、`helpers/synthetic-host.mjs` の次の所だけを合わせる。試験の本体は変えない。

- `JUNCTION.displayMethod`・`JUNCTION.displayCapability`: 共通 App が Host に専用の認可 WebView での表示を求める要求の method と、Host がその能力を示す capability の名前。#89 P-30 は I/F を決めておらず、#48 にも実 Host の側の名前は無い。仮の内部 adapter として、method は `superbash/auth-webview/open`（`params.url`）、capability は `ui/initialize` の結果の `hostCapabilities.experimental["superbash/auth-webview"]` に固定した。実 Host がこの名前に対応しているかは確かめていない。
- `JUNCTION.externalOpenMethod`: MCP Apps 標準の `ui/open-link`（同梱 SDK の `openLink`。説明は「URL to open in the host's browser」）。専用の認可 WebView では無く、外の browser を開く一般の要求として扱う。合成 Host は `openLinks` の能力を示し、届けば受けて記録する。試験は、これが 1 件も無い事を見る。
- `JUNCTION.submitSelector`: 送信の button（現行の `#submit`）。
- `screenHtml`: 本体が画面定義から作る HTML の形。初期画面は現行の `apps.rs` に合わせた。`select`・`multiselect` の欄の HTML の形は仕様に無く、仮に `<select name>`・`<select name multiple>` と `<option value>` を置いた。`multiselect` の値は文字列の配列で送ると仮定した。
- 合成 Host の WebView の模型: 表示の要求で開き、中継した道具の結果の `status` が `waiting` 以外になった時に閉じる。
- 待ち時間: 状態の切替は 8〜15 秒の内に起きる事を待つ。共通 App の `register_status` の間隔がこれより長い実装では、時間切れで不合格になる。間隔は仕様に無い。

## この試験で確かめない事

- 実 Bantou Host の認可用 WebView の開閉・切替、実 WebView からの callback の到達（#89 8.4）。
- superbash 本体の側の動作（`register_status`・`register_cancel` の結果、`stepId` の発行、password の保持と破棄、log）。合成 Host が結果を作って返すだけである。
- Host／Center の側で password が履歴・model・確認表示・log に出ない事（#89 P-31）。
- 3 provider の公式の画面。
