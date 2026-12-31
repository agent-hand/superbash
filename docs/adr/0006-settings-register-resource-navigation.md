# ADR 0006: 設定一覧から登録画面へは resources/read で進み、open_settings は resource_link を返す

- 状態: 採用（本人の承認 2027-01-01 04:11 JST と、その範囲の技術接合 04:14 JST。Issue #231 の本文の記録による。作成者は会話の原文を読んでいない）
- 対象 Issue: #231（親 #213）、Host の側は [Bantou #274](https://github.com/unagents/bantou/issues/274)
- 基点: 0.7.2 `750b7d1c4dede14eda75d6fac3c6638b7f5136b4`

## 背景

設定一覧（`ui://superbash/settings`）の登録の button は、道具 `register_tool` を呼び、返った URI を `resources/read` で読んでいた。`register_tool` は model にも見せる道具（`_meta.ui.visibility` を宣言しない）なので、Host は View からの呼出しに実行の確認を求める。画面を切り替えるだけの操作で、確認が重なる。

`register_tool` が返す URI は command の名前だけから決まり、`resources/read` は URI だけから画面を決める。道具の呼出しは、画面を得るために要らない。

## 決定

1. 設定一覧の登録の button は、道具を呼ばずに `ui://superbash/register?command=<符号化した名前>` を作り、共通 App（`mcp-app/register.js`）の既存の処理へ渡す。`resources/read` はその処理が 1 回行う。
2. 符号化は server の `screen_uri` と同じ形（`A-Z a-z 0-9 - . _ ~` 以外の UTF-8 の byte を大文字の `%XX`）にする。server は他の形を受けない。
3. `open_settings` の成功の `content` は、これまでの text の後に、MCP 標準の `resource_link` を 1 つ持つ。中身は `resources/list` の共通 App の宣言と同じ（`uri` は `ui://superbash/register`。command の名前・登録状態・秘密は入れない）。`structuredContent` と text は変えない。失敗の結果には入れない。
4. `register_tool` の宣言・入力・結果は変えない。他の Host と agent のために残す。
5. 新しい URI の形・独自の metadata は作らない。

## 許可の範囲と失敗

superbash が検査する事:

| 要求 | 結果 |
|---|---|
| `ui://superbash/register`（完全一致） | 共通 App の HTML |
| `?command=<名前>` で、その接続の toolset にあり `register` を宣言した command | 画面の HTML |
| 無い command・`register` を宣言しない command・空の名前・正規で無い符号化・余分な query・前方だけが一致する URI | error（resource not found） |
| `?step=<stepId>` で、登録を始めた接続元と違う接続・知らない `stepId` | error（同じ error。区別を返さない） |

- `?command=` の画面は、接続の toolset の宣言（題・説明・欄）だけから作る。資格情報も登録状態も含まない。`open_settings` を先に呼んだかは検査しない（`register_tool` の結果の URI を読む場合と同じで、変えていない）。
- 失敗は共通 App が登録画面の側に表示する。`register_tool` など他の道具で代りにしない。利用者は「一覧へ戻る」で戻れる。

Host が決める事（この repo では実装も検査もしない。Bantou #274）:

- `resource_link` を、Host が自分で起動した `open_settings` の結果からだけ、同じ接続の関連画面として扱う事。
- 関連画面と URI が一致する、`visibility: ["app"]` の道具（`register_submit`・`register_status`・`register_cancel`）だけ追加の確認を省く事。

`resource_link` は関連の宣言で、それだけで許可を与える物では無い。

## 選ばなかった案

- `register_tool` を `visibility: ["app"]` に変える: 他の Host と agent が呼べなくなる。
- 独自の metadata で関連画面を示す: 標準の `resource_link` で足りる。
- 全ての command の URI を `resource_link` で並べる: 宣言の URI は 1 つで、query は同じ App の中の画面の指定に過ぎない。

## 影響

- `open_settings` の `content` を「text 1 つだけ」と決めて読む client は、2 つ目の block を受ける。`content[0]` は変わらない。
- `resource_link` を扱わない Host では、表示は変わらず、`register_submit` などの確認はその Host の今の扱いのまま残る。
