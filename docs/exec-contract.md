# 接続単位の toolset 実行の契約（#34 SB-EXEC-A）

親 #34 が固定する。子 #36・#35・#38・#53 はこの文書と `packages/superbash/src/prepared.rs` の型を共通の入力にする。ここに無い項目・query・fallback を各実装で足さない。変える時は親が Sam に出す。

- 基点: `develop` 3cb3cd473ca290f67d475a571b2db7449663515c
- 統合 branch: `feature/sb-exec-direct`（PR 先 `develop`）。子は統合 branch から分岐し、PR 先は統合 branch
- 対象外: MCP 接続の認証、#43 の credential、正式配布・版上げ

## 1. 接続 URL

```
http://<host>:<port>/mcp?repo=<利用側 repo>
```

- `repo` が指すのは **`.superbash.json` を root に持つ利用側 repo**。toolset 本体の場所を query に書く手段は無い。本体は、取った定義から解く（3 章）。
- 値は既存の新記法だけ（`docs/toolset-manifest.md` 2.1 の #5・#9）: `owner@repo[@version]`、任意で `github:` を前置。`version` は定義の選択キー（Git の ref ではない。3.1 の規則のまま）。取得先は GitHub だけ。
- 旧記法（npm の package・URL・local の path・`github:owner/repo`）は受けない。旧へ落とさない。
- query はこの 1 つ。ref・SHA・subdir・秘密を URL に置く項目は無い。
- 誤り（rmcp の service に渡す前に HTTP 400。本文に理由を 1 行）: `repo` が無い、2 つ以上ある、空、新記法として読めない、旧記法、知らない query がある。
- 非公開 repo: 新しい認可は足さない。取得は host の git（`git fetch --depth=1` と `git archive`。3 章）で、server を動かす利用者の Git の既存の資格で届く物だけが取れる。届かなければ準備の失敗（4.4）。

## 2. 解決の単位と protocol 版

- 指定は **request ごと**に URL から解く。session には頼らない。rmcp 3.11.0 は request の `http::request::Parts` を `RequestContext.extensions` に入れる（`tower.rs`）ので、handler（`initialize`・`list_tools`・`call_tool`・`get_info` 相当）はそこから `repo` を読む。
- rmcp 3.11.0 が知っている版: 2024-11-05・2025-03-26・2025-06-18・2025-11-25（initialize のある最新）・2026-07-28（最新）。**対応と書くのは #38 と親が実測した版だけ**。実測していない版を対応済みと書かない。
- 同じ指定（3.3 の key が同じ）は server の process の中で準備済みを共有する。指定が違えば command の集合・Runner・job を共有しない。

## 3. 定義から本体を解く

- 利用側 repo の root の `.superbash.json` は **参照の一覧だけ**を持つ（Sam 2026-12-26 決定。旧 U1 はこれで決着）。最上位は version の配列のままで、`toolset[]` の要素は `name`・`source`・`path` の 3 つ。

```json
[{"version":"1.0.0","toolset":[{"name":"macbuild","source":"agent-hand@superbash","path":"packages/commands"}]}]
```

- `source`: 供給側の repo。`owner@repo` だけ（version・ref を足さない）。
- `path`: 供給側の repo の root からの相対 path。
- `name`: 供給側の定義から選ぶ tool の名前。
- 参照側に `entry`・`commands`・`sha` は書かない。供給側の既存の定義 `<path>/.manifest/toolconfig.json` から読む（`tools` のうち key が `name` の物と、`commands[]` のうち `tool` が `name` の物）。本体は供給側の既存の dist の実体を取る。
- version の選択には `packages/superbash/src/manifest.rs` の既存の SemVer の規則を共用してよい。
- 失敗はどれも fallback しない。ここに無い書き方（別の項目・query）を各実装で足さない。
- `superbash.schema.json`・`docs/toolset-manifest.md`・README はまだこの形に直していない（現行 schema の tool の要素は `name,entry,module,sandbox,sha,commands`）。直すのは A の担当（Sam 2026-12-25T23:35Z の指示）。#34 の旧経路の削除では触っていない。
- 利用側 repo に `.superbash.json` が無い時は誤り（`docs/toolset-manifest.md` 5 章の新記法の規則のまま）。旧の `.manifest/toolconfig.json` だけの repo は接続 URL からは選べない（`.manifest/toolconfig.json` を読むのは、参照が指す供給側だけ）。

### 3.1 snapshot の時点

今の「起動した時の snapshot」は「その server の process が、その指定を初めて解いた時の snapshot」に読み替える。同じ process の中で同じ指定を取り直さない。

### 3.2 取得と準備の分離

#36 は「定義と本体を取る」と「取った物から実行 dir を作る」を別の関数にする。実装は `src/prepare.rs` で、取得は `NpmPrepare`（`fetch_and_prepare`）、実行 dir を作るのは `prepare_sources`（取得済みの `SourceDir` の列を受け、取得はしない）。将来 Bantou が保持する定義を渡す時の境界はここ。今回は組み込み Core 化をしない。

### 3.3 同一性（key）

`generate_exec_dir` が組んだ package の中身の hash（依存を入れる前。選んだ version と、source ごとに実際に取った commit の SHA を `package.json` の `superbash` の項に書くので hash に入る）。`--allow-cmd` は廃止なので、定義の全 command が対象。key が同じなら同じ実行 dir。

## 4. 準備（#36）

### 4.1 返す物（`PreparedToolset`）

- `package_root`: 不変の実行 dir の絶対 path。生成した package の中身と、導入済みの依存（`node_modules`）を持つ。返した後に書き換えない。
- `node`: Node.js の実行 file の絶対 path。
- `wrapper`: `package_root` の下の wrapper（`run.js`）の絶対 path。
- `config`: 選んだ定義（`ToolConfig`）。実行できる command は `config.commands` の全部（定義の並び順）、sandbox の定義は `config.tools`。
- `key`: 3.3。

tarball は実行に使わない（`npm pack` で作る必要は無い）。

### 4.2 完了の判定と置き方

- 一時の dir で作り、依存の導入まで終えてから rename で key の dir に置く。key の dir にあるのは完成した物だけ。
- 再利用の前に `package.json`・`wrapper`・`node_modules`（依存がある時）があるかを見る。欠けていれば破損として key の dir を除き、作り直す。

### 4.3 排他

- process の中: 同じ key の準備は同時に 1 つ。後から来た request は終わるのを待って同じ結果を使う。
- process の間: rename が負けた側は自分の一時の dir を捨て、置かれている物を使う。

### 4.4 失敗

- 取得・定義の検査・version の選択・依存の導入の失敗は、その request の JSON-RPC の誤りで返す（理由を文面に入れる）。待ち受けは続け、他の指定には波及しない。
- 失敗は覚えない（次の request でやり直す）。未完成の dir を残さない。

## 5. 実行（#35）

- `Runner` は `PreparedToolset` を受け取り、`<node> <wrapper> <name> <args_json>` を shell・npx・npm を経ずに起動する。foreground と background は同じ経路。
- 今のまま保つ物: sandbox の prefix（`SANDBOX_ENV`）、stdin は null、process group、timeout、job の管理、CWD、stdout・stderr・終了 code の形、単一の MCP tool と command 名・引数・結果。
- `node`・`wrapper`・`package_root` が無い時は明示の誤り。npx・npm でやり直さない。toolset 自身が意図して呼ぶ npm は対象外。
- `Runner` は key ごとに 1 つ。同じ指定の 2 接続は job の名前空間を共有する（今は全 session で 1 つを共有しており、それより広げない）。

## 6. 接続（#38）

- `mcp/http.rs`: 1 章の検査と、request → `repo` → `Prepare::prepare` → その指定の command と `Runner` への振り分け。準備と実行の中身は書かない（`Prepare` と `Runner` を呼ぶだけ）。
- 指定の無い server を起動できる（接続 0 でも待ち受ける）。
- fixture は `Prepare` の試験用の実装で作る（#36 の完成を待たない）。

## 7. CLI（#53）

- 削除して明示で拒む: `<TOOLSET>` の位置引数・`--toolset-file`・`--toolset-version`・`--allow-cmd`・`--only-install`。別名・互換の受付を残さない。
- 残す: `--host`・`--port`・`--sandbox`。引数無しで起動する。

## 8. 書き込みの範囲

| 担当 | 範囲（`packages/superbash/` の下） |
|---|---|
| 親 #34 | `src/prepared.rs`（型）、`src/modes.rs` の最終の接合、`docs/exec-contract.md`・設計書・README、統合 fixture |
| #36 | `src/generate.rs`・`src/npm.rs`・`src/fetch.rs`、準備の専用 module と専用 test |
| #35 | `src/mcp/exec.rs`、直接実行の専用 module と専用 test |
| #38 | `src/mcp/http.rs`・`src/mcp/server.rs`、接続の専用 test |
| #53 | `src/cli.rs`・`src/main.rs`、help・旧 CLI の test・docs・呼び出し例 |

`src/modes.rs` は子が書かない（要る変更は PR の本文に書き、親が合流で入れる）。これは分担した時の規則。`src/modes.rs` と `src/install.rs` は #34 の旧経路の削除で無くなり、今の接合は `src/main.rs` の `serve`（`NpmPrepare` を `ConnectionServer` に渡す）。9 章の「親の合流（`modes.rs`）」も同じく当時の記述。

## 9. 順序

親の契約（この文書と型）→ #36・#35・#38・#53 は並行 → 親の合流（`modes.rs`）→ 実接合・回帰・cold/warm の計測 → 親の PR → `develop`。
