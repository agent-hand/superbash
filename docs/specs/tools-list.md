# tools_list 詳細仕様書

- 状態: 草案・第 2 版（PR #87 の Sam のレビュー comment（対象 `0d2a7b3`）の技術判断を反映した。Sam の承認待ちで、承認済みでは無い）
- Issue: [#84](https://github.com/agent-hand/superbash/issues/84)（一覧 #80 の項目 3。実装は #83、独立テストは #85、先行の基盤は #54）
- 基点: `develop` の `c8b4ac5`（この文書の「現行」は、この commit のコードを読んだ結果）
- この文書は仕様書だけで、コード・テスト・配備の変更を含まない。
- #85・#83 の作業は、この文書を Sam が承認した後だけ行う。

## 0. 記述の区分

各項目に次のどれかを付ける。区分の無い文は説明で、要件では無い。

| 区分 | 意味 | 実装・テストの条件にできるか |
|---|---|---|
| 【合意】 | Issue の本文に、本人の指示として時刻つきで記録されている内容（2.1 の R 番号）。作成者は会話の原文を見ていない。Sam がレビューで原文との一致を回答した（2.3 の J0）。 | できる |
| 【Issue 記録】 | Issue の本文にあるが、本人の直接の指示としては記録されていない内容（2.2 の I 番号）。 | Sam の承認の後だけ |
| 【現行】 | 基点のコードがそうなっている、という事実。確定を意味しない。 | できない |
| 【Sam 判断】 | Sam がレビューで技術判断として示した内容（2.3 の J 番号）。本人による新しい合意では無い。 | できる（Sam がこの文書を承認した後） |
| 【未確定】 | 根拠が無く、この文書では決めない事。第 1 版の Q1〜Q5 がこれに当たった。第 2 版では残っていない。 | できない |

## 1. 対象範囲

### 1.1 対象

MCP の道具 `tools_list` が manifest（`.manifest/toolconfig.json`）の command の一覧を返す機能だけ。

- 公開 I/F の入力と返却の形式（5 章）
- command を列挙する範囲（5 章 S-03）
- 返却項目と manifest の宣言値の対応（5 章 S-04、4 章）
- 正常系・異常系の期待結果と、テスト担当（#85）の確認項目（7 章）

### 1.2 対象外

- #47 の credential 登録入口（`register_submit`）。この文書は #47 に依存しない。
- 資格情報の状態による利用可否の動的な判定、認証の判定
- command の実行
- `register_tool`、画面の resource（`ui://superbash/register...`）、MCP Apps の画面（#48）
- MCP の標準 request `tools/list`（道具の一覧）。`tools_list` は道具の名前で、別の物。
- 実 Host での確認、正式な公開・配布

## 2. 根拠

### 2.1 本人の指示（Issue の本文の記録）

| 番号 | 内容（Issue の本文の引用） | 出典 |
|---|---|---|
| R1 | 「`tools_list` はコマンド名・概要・利用可否・不可理由を返し、URIを含めない。何もしないダミーcommandの宣言値だけで検証する。認証判定・実行なし。」 | #54「実装契約（12/26 00:59 本人指示）」 |
| R2 | 「tools_listは普通に、manifestのコマンド一覧を返すくらいのイメージ」 | #83「対応関係」（本人 22:46 JST） |

### 2.2 Issue の記録

| 番号 | 内容 | 出典 |
|---|---|---|
| I1 | register 宣言の有無で抽出せず、manifest のコマンド一覧を返す。 | #83 T02 |
| I2 | 既存返却形式を維持し、URI を追加せず、credential 登録・認証・コマンド実行を行わない。 | #83 E02 |
| I3 | 合成 manifest の期待される全コマンドが欠落・重複なしで返り、register 未宣言コマンドも含む。 | #83 E03 |
| I4 | 宣言に存在しない値の新規仕様は独自に決めない。 | #83 E01 |
| I5 | register 宣言での絞り込みや動的認証判定を要求しない。未定義項目の処理は根拠なく決めない。 | #84 E02 |
| I6 | 未合意の返却項目・既定値を勝手に追加しない。 | #84「対応関係・責務」 |
| I7 | 「tools_listは現段階でregister宣言のあるcommandのみ。正式な全command一覧は親の後続作業。」 | #54「統合結果」 |

### 2.3 Sam の技術判断（PR #87 のレビュー comment、対象 `0d2a7b3`）

Sam の技術判断で、本人による新しい合意では無い。8 章の問いへの回答。ここに無い変更はしない。

| 番号 | 問い | 内容（レビュー comment の引用） |
|---|---|---|
| J0 | Q0 | 「R1は先行基盤の返却項目・URIなし・動的判定/実行なし、R2は本人12/30 22:46の原文と一致。」 |
| J1 | Q1 | 「4キーは維持、register未宣言で値が存在しない available/unavailable_reason は双方null（未定義を表し、false/trueを推定せずmanifestに別定義を追加しない）。既存宣言のboolean/nullはそのまま。」 |
| J2 | Q2 | 「現行の再帰走査、親子空白連結の名前を維持し、registerによる絞り込みだけ撤廃。manifest定義要素（群・子の双方）を各1回、動的実行なし。」 |
| J3 | Q3 | 「既存走査順を変えず、順序に新たな公開保証は加えない。」 |
| J4 | Q4 | 「『manifestのコマンド一覧を返す』に訂正、登録可能性を説明しない。」 |
| J5 | Q5 | 「現行の空配列を維持。」 |

## 3. 現行の実装（基点 `c8b4ac5`）

file は `packages/superbash/` からの相対 path。

### 3.1 道具の定義と入力

- 【現行】道具の名前は `tools_list`（`src/mcp/apps.rs:18`）。定義は `tools_list_tool()`（`src/mcp/apps.rs:42`）。
- 【現行】入力 schema は `{"type":"object","properties":{},"additionalProperties":false}`。
- 【現行】引数が 1 つでもあると error（`isError`）を返す。文言は「tools_list は引数を受け取らない」（`call_tools_list`、`src/mcp/apps.rs:145`）。
- 【現行】道具の説明文は「登録画面を持つ command の一覧を返す。…name を register_tool の command に渡す。」。
- 【現行】配線は `src/mcp/server.rs:517`。

### 3.2 返却

- 【現行】`structuredContent` は `{"tools":[{"name","description","available","unavailable_reason"}]}`。`content` の text は同じ JSON の文字列。
- 【現行】URI は含めない。

### 3.3 列挙の範囲

- 【現行】`entries()`（`src/mcp/apps.rs:118`）と `collect()`（同 99 行目）が、`commands[]` とその下の `subcommands[]` を定義の順に深さ優先で辿り、`register` を宣言した要素だけを出す。
- 【現行】`name` は、親から子までの名前を空白 1 つでつないだ並び（例: `dummy nested`）。
- 【現行】`register` を宣言した要素なら、葉でも群（子を持つ要素）でも出る。`register` を宣言しない要素は、葉でも群でも出ない。
- 【現行】`available` の値、資格情報の状態による絞り込みや判定は無い。

### 3.4 既存の試験

| file | 試験名 | 確かめている事 |
|---|---|---|
| `src/mcp/apps.rs` | `list_register_and_read` | `call_tools_list` が宣言値どおりの 4 項目を返し、画面を宣言しない command は出ない。 |
| `tests/apps.rs` | `register_screens_over_http`（93〜111 行目） | 実 HTTP で、fixture `tests/fixtures/register-tools` の 3 要素（`dummy-ready`・`dummy-blocked`・`dummy nested`）が宣言値どおり返る。`ui://` を含まない。text と `structuredContent` が一致。引数 `{"x":1}` は error。 |

`tests/nested.rs` の `tools_list_is_a_tree_and_tools_call_uses_sequence_names` は標準 request `tools/list` の試験で、この道具の試験では無い。

### 3.5 現行を書いている文書

- `docs/superbash-design.md:479`: 「`register` を宣言した要素だけ」
- `docs/handoff-mcp-apps-base.md:62`: 全 command を対象にする一覧は後続（未着手）
- `README.md:178`: 「`register` を宣言した command の名前・概要・利用可否・不可理由」

## 4. 返却項目と manifest の宣言の対応

| 返却項目 | 型（現行） | 参照元（`src/config.rs`） | manifest での必須・任意 | `register` を宣言しない要素での値 |
|---|---|---|---|---|
| `name` | string | `Command.name`（親からの並び） | 必須 | 宣言がある |
| `description` | string または null | `Command.description`（`Option<String>`） | 型の上は任意 | 宣言がある（省かれていれば null） |
| `available` | boolean（`register` 未宣言の要素は null） | `RegisterDef.available` | `register` の中では必須 | 宣言が無い。null を返す（J1） |
| `unavailable_reason` | string または null | `RegisterDef.unavailable_reason`（`Option<String>`） | 任意 | 宣言が無い。null を返す（J1） |

- 【現行】`register` の形は `toolconfig.schema.json` と `RegisterDef`（`src/config.rs:76`）が定める。必須は `available` と `screen`、任意は `unavailable_reason` と `submit`。
- 【現行】利用可否と不可理由の宣言は `register` の中にしか無い。`Command` に、`register` の外で利用可否を宣言する field は無い。

## 5. 仕様

| 番号 | 区分 | 仕様 | 根拠 |
|---|---|---|---|
| S-01 | 【合意】 | 道具の名前は `tools_list`。入力は引数なしの object。 | R1、現行（#54 で受入済み） |
| S-02 | 【Issue 記録】 | 引数が 1 つでもあれば error を返し、一覧を返さない。 | I2（既存返却形式の維持）、現行 |
| S-03 | 【合意】 | manifest の command の一覧を返す。`register` の宣言の有無で絞らない。 | R2、I1、I5 |
| S-04 | 【合意】 | 各要素は、名前 `name`・概要 `description`・利用可否 `available`・不可理由 `unavailable_reason` の 4 項目。これ以外の項目を足さない。 | R1、I2、I6 |
| S-05 | 【合意】 | 返却に URI を含めない。 | R1、I2 |
| S-06 | 【合意】 | 値は manifest の宣言値のまま返す。superbash は認証の判定、資格情報の状態の参照、command の実行をしない。 | R1、I2、I5 |
| S-07 | 【Issue 記録】 | 返却の枠は現行のまま。`structuredContent` は `{"tools":[...]}`、`content` の text は同じ JSON の文字列。 | I2 |
| S-08 | 【Issue 記録】 | `register` を宣言した要素の 4 項目は、現行と同じ値（4 章の参照元）。 | I2 |
| S-09 | 【Issue 記録】 | 一覧に欠落も重複も無い。 | I3 |
| S-10 | 【Sam 判断】 | `register` を宣言しない要素も 4 つの key を持つ。`available`・`unavailable_reason` は両方 null。null は未定義を表し、true・false を推定しない。manifest に別の宣言を足さない。`register` を宣言した要素の boolean・null は宣言値のまま。 | J1 |
| S-11 | 【Sam 判断】 | 現行の再帰の走査（`commands[]` とその下の `subcommands[]`）を保ち、`register` による絞り込みだけを無くす。manifest が定義する要素を、群も子も、それぞれ 1 回ずつ出す。`name` は現行と同じで、親から子までの名前を空白 1 つでつないだ並び。動的な実行はしない。 | J2 |
| S-12 | 【Sam 判断】 | 現行の走査の順を変えない。順序について新しい公開の保証は加えない。 | J3 |
| S-13 | 【Sam 判断】 | 道具の説明文は「manifest のコマンド一覧を返す」に直す。登録できるかどうかは説明しない。 | J4 |
| S-14 | 【Sam 判断】 | command が 1 つも無い時は、現行と同じ空の配列（`{"tools":[]}`）を返す。 | J5 |

## 6. 現行と仕様の差

| 項目 | 現行 | 仕様 | #83 で要る変更 |
|---|---|---|---|
| 列挙の範囲 | `register` を宣言した要素だけ | `register` の有無で絞らない（S-03） | 要る |
| `register` 未宣言の要素の利用可否 | 出ないので値が無い | `available`・`unavailable_reason` とも null（S-10） | 要る |
| 道具の説明文 | 「登録画面を持つ command の一覧を返す」 | 「manifest のコマンド一覧を返す」（S-13） | 要る |
| 走査・`name` の形・順序・空の時の返却 | 再帰の走査、空白でつないだ並び、定義の順、`{"tools":[]}` | 同じ（S-11・S-12・S-14） | 無い |
| `docs/superbash-design.md:479`・`README.md:178` | 「`register` を宣言した」と記載 | S-03 と合わない | #83 の実装と同時に直す |
| 入力・返却の枠・URI なし | S-01・S-02・S-05・S-07 と同じ | 同じ | 無い |

## 7. 期待結果とテスト担当（#85）の確認項目

合成 manifest は、次の要素を混ぜた物を使う: `register` あり・利用できる宣言の葉、`register` あり・利用できない宣言（理由つき）の葉、`register` なしの葉。加えて、群（子を持つ要素）とその子を、`register` あり・なしの両方で混ぜる（S-11）。

### 7.1 確定している仕様に対応する項目

| 番号 | 種別 | 操作 | 期待結果 | 仕様 |
|---|---|---|---|---|
| T-01 | 正常 | 引数 `{}` で呼ぶ | error で無い。`structuredContent` が `tools` の配列を持つ object。 | S-01、S-07 |
| T-02 | 正常 | 同上 | `register` なしの葉の `name` が一覧にある。 | S-03 |
| T-03 | 正常 | 同上 | `register` ありの 2 つの葉が一覧にあり、4 項目が宣言値と一致（利用できる宣言は `available: true`・`unavailable_reason: null`、利用できない宣言は `false` と宣言した理由）。 | S-03、S-08 |
| T-04 | 正常 | 同上 | 一覧に同じ `name` が 2 回出ない。合成 manifest の対象の要素が欠けない。 | S-09 |
| T-05 | 正常 | 同上 | 全ての要素（`register` あり・なし）の key は `name`・`description`・`available`・`unavailable_reason` の 4 つだけ。 | S-04、S-10 |
| T-06 | 正常 | 同上 | 返却の text に `ui://` を含まない。 | S-05 |
| T-07 | 正常 | 同上 | `content` の text を JSON として読んだ値が `structuredContent` と一致。 | S-07 |
| T-08 | 正常 | 利用できない宣言の要素を含む manifest で呼ぶ | その要素も一覧に出る（`available` の値で絞らない）。command は起動されない。 | S-03、S-06 |
| T-09 | 異常 | 引数 `{"x":1}` で呼ぶ | error（`isError`）。 | S-02 |
| T-10 | 回帰 | 既存の fixture `register-tools` で呼ぶ | 現行の 3 要素（`dummy-ready`・`dummy-blocked`・`dummy nested`）が現行と同じ値で含まれる。 | S-08 |

T-10 は「含まれる」だけを確かめる。現行の `tests/apps.rs` は一覧の完全一致を見ているので、S-03 の実装の後は期待値の変更が要る。その変更は #85 の担当が行い、#83 の実装者は無断で変えない（#83 の本文）。

### 7.2 Sam の判断（2.3）に対応する項目

| 番号 | 期待結果 | 仕様 |
|---|---|---|
| T-11 | `register` なしの要素は 4 つの key を全て持ち、`available` と `unavailable_reason` が両方 null（key の欠落でも、true・false でも無い）。`register` ありの要素の boolean・null は宣言値のまま。 | S-10 |
| T-12 | 群とその子が、`register` の有無に関わらず、それぞれ 1 回ずつ一覧に出る。子の `name` は親から子までの名前を空白 1 つでつないだ並び。command は起動されない。 | S-11 |
| T-13 | 回帰: 現行の走査の順が変わらない（既存の fixture `register-tools` の `register` ありの要素どうしの相対順が、現行と同じ）。順序の新しい公開の保証としては扱わない。 | S-12 |
| T-14 | command が 1 つも無い manifest では、error で無く `{"tools":[]}` を返す。 | S-14 |

T-11〜T-14 は、Sam がこの文書を承認した後に合否の条件にできる。道具の説明文（S-13）は、標準 request `tools/list` が返す `tools_list` の description で確かめられる。

## 8. Sam に求めた判断（第 1 版の記録）

Q0〜Q5 は全て Sam が回答した（2.3 の J0〜J5）。第 2 版で残る未確定事項は無い。下の表は第 1 版の問いの記録で、要件では無い。

| 番号 | 問い | 現行・材料 | 作成者が決めない理由 |
|---|---|---|---|
| Q0 | R1・R2 は Issue の本文の記録から引いた。本人の会話の原文と一致するか。 | #54・#83 の本文 | 作成者は原文を見ていない。 |
| Q1 | `register` を宣言しない command の利用可否と不可理由を、どう返すか。 | 宣言は `register.available`・`register.unavailable_reason` にしか無い（4 章）。考えられる形は、null を返す、key を省く、既定値を置く、manifest に新しい宣言を足す、など。 | どれも宣言に無い値を決める事になり、I4・I5・I6 に当たる。 |
| Q2 | 一覧の対象は、`commands[]` の上の要素だけか、`subcommands[]` の下の葉までか。群（子を持つ要素）を出すか。`name` は現行の「空白でつないだ並び」のままか。 | 現行は `register` のある要素を、葉・群の区別なく、並びの名前で出す（3.3）。R2 は「manifest のコマンド一覧」とだけ言う。 | 「コマンド」が指す範囲の根拠が無い。 |
| Q3 | 一覧の順序を仕様にするか。 | 現行は定義の順の深さ優先。 | 合意も Issue の記録も無い。 |
| Q4 | 道具の説明文の新しい文言。 | 現行は「登録画面を持つ command の一覧を返す。…name を register_tool の command に渡す。」。全 command を返すと、`register` の無い `name` を `register_tool` に渡せば error になる。 | 文言はモデルへ見せる公開 I/F で、合意が無い。 |
| Q5 | command が 1 つも無い時の返却。 | 現行は `{"tools":[]}`。 | 確定の根拠が無い。 |

## 9. 参照

- #54（基盤。Closed）、#80（一覧）、#83（実装）、#85（独立テスト）
- `docs/superbash-design.md` の「登録画面」、`docs/handoff-mcp-apps-base.md`
- `toolconfig.schema.json`、`packages/superbash/tests/fixtures/register-tools/.manifest/toolconfig.json`
