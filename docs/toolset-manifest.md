# 利用側 repo の root の `.superbash.json`（version 別の toolset の参照）

この文書は `.superbash.json` の形と version の選択の正本。接続・準備・実行の契約の正本は [exec-contract.md](exec-contract.md)（#34）。矛盾は #34 で Sam へ。
**未実装の物をこの文書は「動く」と書かない**（7 章に状態を書く）。

## 1. 範囲

- `.superbash.json` は **利用側 repo** の root に置く。version ごとに「どの供給側 repo の、どの tool を使うか」の参照だけを書く。
- command の詳細（入口・引数の形・sandbox）は書かない。供給側の repo の既存の定義 `<path>/.manifest/toolconfig.json`（設計 3 章）から読む。
- 取得先は GitHub だけ。GHCR・npm registry への公開は扱わない。
- 無くした物（互換の受付も残さない）:
  - 起動時の toolset 指定: 位置引数 `<toolset>`・`--toolset-file`・`--toolset-version`・`--allow-cmd`・`--only-install`。渡すと終了 code 2 で拒む。
  - `.superbash.json` に command の詳細を書く旧の形（tool の要素の `entry`・`module`・`sandbox`・`sha`・`commands`）。読み込みの時に誤り。
  - 位置引数の旧記法（npm の package・URL・local の path・`github:owner/repo`）。

## 2. 指定のしかた

- `npx` で起動するのは HTTP MCP server 本体だけ。起動の引数は `--host`・`--port`・`--sandbox`。
- toolset は、agent が接続する URL の query で利用側 repo を指して選ぶ。

```
http://<host>:<port>/mcp?repo=owner@repo[@version]
```

- `owner`・`repo` は `[A-Za-z0-9._-]+`。任意で `github:` を前置できる。
- `version` は `.superbash.json` の **選択キー**で、Git の ref ではない。tag を checkout しない。取るのは repo の既定の branch の snapshot。
- query は `repo` の 1 つだけ。ref・SHA・subdir・秘密を URL に置く項目は無い。
- `repo` が無い・2 つ以上ある・空・この形として読めない・知らない query がある時は HTTP 400（exec-contract.md 1 章）。

## 3. `.superbash.json`

最上位は配列。要素は 1 つの version と、その参照の配列。

```json
[
  {
    "version": "1.0.0",
    "toolset": [
      { "name": "macbuild", "source": "agent-hand@superbash", "path": "packages/commands" }
    ]
  }
]
```

version の要素:

| key | 必須 | 内容 |
|---|---|---|
| `version` | 必須 | 選択キー。空でなく、空白・制御文字・`@` を含まない |
| `toolset` | 必須 | 参照の配列。空は誤り |
| `description` | 省ける | 説明 |
| `owner` | 省ける | 持ち主の覚え書き。形は問わない（文字列に限らない。superbash は中身を読まない） |

参照の要素（`toolset[]`）:

| key | 必須 | 内容 |
|---|---|---|
| `name` | 必須 | 供給側の定義から選ぶ tool の名前。英数字で始まり、英数字・`.`・`_`・`-` だけ |
| `source` | 必須 | 供給側の GitHub の repo。`owner@repo` だけ（version・ref を足さない） |
| `path` | 省ける | 供給側の repo の root からの相対 path の dir。省くと root |

- 知らない key は誤り（version の要素・参照の要素とも）。
- 参照の要素に `entry`・`module`・`sandbox`・`sha`・`commands` があれば、旧の形として誤り（黙って読み飛ばさない）。
- `name` は 1 つの version の中で重複できない。
- `path` は repo の中の dir だけ。絶対 path・`.`・`..`・`\`・空の要素は誤り。symlink・file を指す時は取得の時に誤り。
- 形の検査は [`superbash.schema.json`](../superbash.schema.json) でできる。schema で見ない物は 6 章。

### 3.1 version の選択

- 明示（`repo=owner@repo@version`）: 記載値と一致する要素を選ぶ。先頭の `v` を 1 つ外すのは、外した残りが SemVer 2.0.0 として読める時だけ（`0.1.1` と `v0.1.1` は同じ。`vnext` と `next` は別の物）。そうして揃えた後が同じ要素が 2 つあれば「重複」で、明示・省略のどちらでも読み込みの時点で誤り。
- 省略: `v` を外した後が SemVer 2.0.0 の物だけを候補にし、安定版（prerelease 無し）の最大。安定版が無ければ prerelease の最大（SemVer の順）。build metadata だけが違う物は重複として誤り。SemVer でない version（`nightly` など）は明示した時だけ選べる。候補が 1 つも無ければ誤り。
- 無い version の明示は誤り（ある version の一覧を添える）。
- version を選んでも code は固定されない（取るのは既定の branch の snapshot）。

## 4. 参照から本体を解く

1. 利用側 repo の既定の branch の snapshot を取り、root の `.superbash.json` を読んで version を選ぶ。利用側 repo の root の `package.json` には頼らない（`npm pack` を使わない）。
2. 選んだ version の参照ごとに、`source` の repo の既定の branch の snapshot を取る。同じ repo は 1 回だけ取り、取り直さない。
3. snapshot の `path`（無ければ root）の下の `.manifest/toolconfig.json` を読む。使うのは `tools` のうち key が `name` の物と、`commands[]` のうち `tool` が `name` の物だけ。実体は同じ場所の `tools/<name>/`。
4. 選んだ物を 1 つの定義にまとめ、実行 dir を作る。置き場の key には、実際に取った commit の SHA と選んだ version が入る（中身・選択が違えば dir が分かれる）。

- 失敗はどれも fallback しない: 利用側 repo に `.superbash.json` が無い、不正、version が無い、`source` に届かない、`path` が無い・repo の外へ出る、供給側に `.manifest/toolconfig.json` が無い、`name` の tool が無い。旧の `.manifest/toolconfig.json` だけの repo は接続 URL からは選べない（それを読むのは参照が指す供給側だけ）。
- 非公開 repo: 新しい認可は足さない。server を動かす利用者の Git の資格で届く物だけが取れる。
- snapshot の時点は「その server の process が、その指定を初めて解いた時」。同じ process の中で同じ指定を取り直さない（exec-contract.md 3.1）。

## 5. 誤りの一覧（読み込み。どれも準備を始めない）

- JSON として読めない、最上位が配列でない、要素が object でない。
- 空の配列、`toolset` が無い・配列でない・空。
- `version` が無い・文字列でない・空・空白や `@` を含む、version の重複。
- 知らない key、旧の形の key（3 章）。
- `name` が無い・形が違う・重複。
- `source` が無い・`owner@repo` でない・version 付き・旧記法。
- `path` が repo の中の相対 path でない。
- 無い version の明示、省略で選べる候補が無い。

## 6. schema で見ない物

`superbash.schema.json` は形だけを見る。次は読み込み（`packages/superbash/src/consumer.rs`）で誤りにする。両者が違う時は読み込みが正。

- version の重複（`v` を外して揃えた後の一致を含む）と、省略の時の候補の有無。
- 1 つの version の中の `name` の重複。
- `source` の細かい見分け（数字で始まる repo 名は `github:owner@1repo` と `github:` を付ける）。
- 取得して初めて分かる物（4 章の失敗）。

## 7. 実装の状態

- 読み込みと version の選択: `packages/superbash/src/consumer.rs`（選択の規則は `packages/superbash/src/manifest.rs` の `select_version` を共用）。
- 取得と実行 dir の準備（4 章）: #36。接続 URL の `repo` の受付: exec-contract.md と #34 の各 Issue。状態はそちらに書く。
- 起動時の旧 5 項目の拒否（#53）: 実装済み。
