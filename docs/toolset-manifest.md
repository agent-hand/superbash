# repo 直下の `.superbash.json`（version 別の toolset 定義）: 共有契約

担当 TS-A（#25）。TS-B（#27 取得）・TS-C（#26 schema）とこの文書を正本として合わせる。矛盾は #25 で Sam へ。
状態: 契約の固定（項番 1）。実装は項番 2 以降。**未実装の物をこの文書は「動く」と書かない**（各節に状態を書く）。
基点: 本体 0.4.2（main 3a6c58d）。統合 branch `feat/toolset-manifest-next`。

## 1. 範囲

- 新記法: toolset の repo 直下に `.superbash.json` を置き、version ごとの tool 集合を書く。
- 旧記法: `.manifest/toolconfig.json`（設計 3 章）。移行の間はそのまま動く（互換）。
- 配布は既存の GitHub repo から npm に取らせる形のまま。GHCR・npm registry への追加公開は今回しない。
- 変えない物: `npm pack` での取得、`tools/<name>/` の配置、生成 package の `.manifest/toolconfig.json`・`package.json`/`bin`、npx 実行、`--only-install`、`--allow-cmd`、`--sandbox`、HTTP MCP。

## 2. CLI

```
superbash [option...] <toolset>
superbash [option...] --toolset-file <path> [--toolset-version <version>]
```

- `<toolset>` と `--toolset-file` は排他で、どちらか 1 つが必須。
- `--toolset-version` は `--toolset-file` の時だけ（位置引数と一緒なら誤り。位置引数の版は記法の中に書く）。
- CLI に SHA の option は無い（SHA は定義 file の中だけ）。
- 他の option（`--only-install`・`--allow-cmd`・`--sandbox`・`--host`・`--port`）は今のとおり。

### 2.1 位置引数の見分け（上から順。最初に当たった物）

| # | 形 | 扱い |
|---|---|---|
| 1 | `file:` で始まる、`.`・`/`・`~` で始まる | 旧: local の path（今のとおり npm に渡す） |
| 2 | `://` を含む、`git+` で始まる、`git@` で始まる | 旧: URL（npm に渡す） |
| 3 | `@` で始まる（`@scope/pkg[@版]`） | 旧: npm の scoped package |
| 4 | `github:` で始まり、残りに `/` がある（`github:owner/repo[#ref]`） | 旧: npm の github 指定 |
| 5 | `github:` で始まり、残りが `owner@repo[@version]` | **新** |
| 6 | `github:` 以外の `<語>:` で始まる（`gitlab:`・`bitbucket:`・`gist:` など。`npm:` は別扱いで、接頭辞を外した registry の指定を旧として渡す） | 旧のまま npm に渡す。新記法の取得先としては**未対応**（`gitlab:owner@repo` の形は誤りで返す） |
| 7 | `/` を含む（`owner/repo[#ref]`） | 旧: npm の github の省略形 |
| 8 | `name@<数字で始まる語>`（`tools@1.0.0`） | 旧: npm の `name@版` |
| 9 | `owner@repo` または `owner@repo@version`（`@` が 1 つか 2 つ、各部が空でない） | **新**（取得先は既定の GitHub） |
| 10 | `@` を含まない語（`tools`） | 旧: npm の package 名 |

- 新記法の `owner`・`repo` は `[A-Za-z0-9._-]+`。`version` は空でない語で、`@`・`/`・空白を含まない。形が合わなければ誤り（npm に流さない）。
- **互換の差（要周知）**: scope 無しの npm package を dist-tag で指す `name@latest` の形は、#9 に当たり新記法（owner=`name`、repo=`latest`）と読む。dist-tag を使うなら `npm:name@latest` と明示する（resolver が旧の npm の指定 `name@latest` に直して渡す）か、scoped（`@scope/pkg@latest`）にするか、版の数字で書く。`github:` を付けた物は常に GitHub として読む（Sam 2026-12-23 決定）。数字で始まる名前の repo を新記法で指す時は `github:owner@1repo` と prefix を付ける（#5 が #8 より先）。
- 取得先の prefix を解く境界は `fetch` の resolver（TS-B）に 1 か所だけ置く。実装のある取得先は `github` だけ。
- 新記法の `version` は **manifest の選択キー**で、Git の ref ではない。tag を checkout しない。取るのは repo の既定の branch の、起動した時の snapshot。

### 2.2 誤り（どれも取得・待ち受けを始める前に終了 code 非 0）

- 位置引数も `--toolset-file` も無い / 両方ある / 位置引数が 2 つ以上。
- 位置引数 + `--toolset-version`。
- 新記法で部分が空（`owner@`・`@repo@`・`a@b@`）、`@` が 3 つ以上、使えない字。
- `--toolset-file` の path が無い・file でない（読む段で誤り）。

## 3. `.superbash.json`

最上位は配列。要素は 1 つの version と、その tool の配列。

```json
[
  {
    "version": "0.1.1",
    "toolset": [
      {
        "name": "macbuild",
        "entry": "dist/cli.mjs",
        "module": "dist/main.mjs",
        "sha": "<省ける。40 桁の Git commit SHA>",
        "sandbox": { "write": ["~"], "network": true },
        "commands": [ { "name": "build", "spec": { "subcommand": "build" } } ]
      }
    ]
  }
]
```

- 名前付きの toolset の階層は持たない（`toolset` は tool の配列）。
- tool の要素: `name`（必須。`tools/<name>/` の `<name>`）・`entry`（必須）・`module`・`sandbox`（旧 `ToolDef` と同じ意味）・`sha`（省ける）・`commands`（旧 `commands[]` と同じ形。`spec`・`subcommands` を再利用）。
- `commands[]` の上の要素の `tool` は書かなくてよい。正規化で、入っている tool の `name` にする。書いてあって違う名前なら誤り。
- 知らない key は誤り（version の要素と tool の要素。`commands` の中は旧と同じ扱い）。
- 検査（旧 `validate` と同じ物を正規化の後に通す）: tool の `name` の重複、全 tool を通した上の要素の command 名の重複、`name` の空白、`help` の予約、`spec.subcommand` は上の要素だけ、葉の `spec`、sandbox の path の形。tool の `name` は path の 1 要素（`/`・`\`・`..`・`.`・空は誤り）。`entry`・`module` は相対で `..` を含まない。
- `sha`: 16 進 40 桁（小文字・大文字とも可、正規化で小文字）。短い SHA・branch 名・tag 名は誤り。

### 3.1 version の選択

- 明示: 記載値と一致する要素を選ぶ。先頭の `v` を 1 つ外すのは、外した残りが SemVer 2.0.0 として読める時だけ（`0.1.1` と `v0.1.1` は同じ。`vnext` と `next` は別の物で、SemVer でない version は別の文字列に変えない。Sam 2026-12-23 決定）。そうして揃えた後が同じ要素が 2 つあれば「重複」で誤り（明示・省略のどちらでも、読み込みの時点で誤り）。
- 省略: `v` を外した後が SemVer 2.0.0 の物だけを候補にし、安定版（prerelease 無し）の最大。安定版が無ければ prerelease の最大（SemVer の順）。build metadata だけが違う物は重複として誤り。SemVer でない version（`nightly` など）は明示した時だけ選べる。候補が 1 つも無ければ誤り。
- 誤り: 空の配列、`version` が無い・空・文字列でない、`toolset` が無い・配列でない、無い version の明示（ある version の一覧を添える）。
- version を選んでも code は固定されない（取るのは既定の branch の snapshot）。code を固定するのは tool の `sha` だけ。

## 4. 取得と SHA

- `sha` の無い tool: 起動の時に取った repo の snapshot（1 回の `npm pack`）の `tools/<name>/` を使う。`.superbash.json` もこの同じ snapshot から読む。
- `sha` のある tool: 同じ repo の、その commit の `tools/<name>/` だけを使う。他の tool には波及しない。同じ SHA は 1 回だけ取る。
- 失敗（どれも fallback しない。既定の branch の物で代えない）: 形の違う SHA、届かない SHA、その commit に `tools/<name>/` が無い、別の repo。
- `dependencies` は起動の時の snapshot の `package.json` から写す。`sha` のある tool がある時は、その commit の `package.json` の `dependencies` を snapshot の物と照らし、同じ名前で版の指定が違う物、または commit 側にだけある物が 1 つでもあれば誤りで止める（混ぜて生成しない。Sam 2026-12-23 決定。状態: 実装済み（commit 31042d1。試験は `tests/wire.rs`））。
- local（`--toolset-file`）: 定義 file を直に読む。tool の置き場は **定義 file の親 dir** の `tools/<name>/`。`package.json`（name・version・dependencies）も親 dir の物。元の file・repo は書き換えない。
- local で `sha` のある tool: 定義 file の親 dir が Git の作業 tree の根で、その commit が local の object にある時だけ、その commit の `tools/<name>/` を local の Git から取り出す。それ以外は拒む（remote に取りに行かない）。
- 旧の local の経路（`./x`・`file:`）は今のとおり npm に渡す。

## 5. 新旧の見分け（取った後）

| 取った snapshot | 扱い |
|---|---|
| `.superbash.json` がある | 新。`.manifest/toolconfig.json` が一緒にあっても新を使う（stderr に 1 行） |
| `.superbash.json` が無く `.manifest/toolconfig.json` がある | 旧記法で取った時だけ旧（今のとおり）。新記法で取った時は誤り（下） |
| どちらも無い | 誤り。実行を始めない |

- 新記法（`owner@repo[@version]`）で取って `.superbash.json` が無い時: version の明示の有無に関わらず誤り。旧へ黙って落とさない（Sam 2026-12-23 決定。#25 の「Sam回答： (b)」。それまでは「version の明示が無ければ旧として動かす」だった）。誤りの文に、旧の定義を使う時の書き方（`github:owner/repo`）を出す。
- 旧の明示の形（`github:owner/repo`・npm の package・local の path・URL）で取って `.superbash.json` が無い時: 今のとおり旧として動かす（互換は別の規則として保つ）。`--toolset-version` は `--toolset-file` 専用なので、この経路に version の明示は無い。
- 旧記法で取って `.superbash.json` がある時: 新として読み、version は省略の規則。
- `.superbash.json` があって不正な時・指定の version が無い時は誤り。`.manifest/toolconfig.json` が一緒にあっても旧へは落とさない（Sam 2026-12-23 決定）。
- npm の tarball に入るよう、toolset の `package.json` の `files` に `.superbash.json` を足す事（作法）。

## 6. 実装の境界（Rust の I/F）

書き込みの範囲: A = `packages/superbash/src/cli.rs`・`main.rs`・`modes.rs`・`generate.rs`・docs・統合 fixture。B = `packages/superbash/src/fetch.rs`・`npm.rs`・取得の補助 module・取得専用 fixture。C = `packages/superbash/src/config.rs`・`packages/superbash/src/manifest.rs`（新規）・schema・その fixture。`packages/superbash/src/lib.rs` の `pub mod` の追加は各自 1 行（衝突は A が合流で解く）。

名前は下のとおりに合わせる（中の作りは各担当）。

```rust
// --- TS-B: packages/superbash/src/fetch.rs ---
pub enum ToolsetSpec {
    /// 旧。npm にそのまま渡す文字列（相対 path は今の resolve_toolset で解く）
    Legacy(String),
    /// 新。version は manifest の選択キー（ref にしない）
    GitHub { owner: String, repo: String, version: Option<String> },
}
pub fn parse_spec(spec: &str) -> anyhow::Result<ToolsetSpec>;          // 2.1 の表
impl ToolsetSpec { pub fn npm_spec(&self) -> String; }                 // GitHub は `github:owner/repo`

/// 取った物の出どころ（SHA の取得に使う）
pub enum Source { Npm(String), GitHub { owner: String, repo: String }, LocalFile(PathBuf) }

/// 既存の FetchedToolset に足す: `source: Source`、`manifest: Option<String>`（root の .superbash.json の文面）
pub fn fetch_toolset(npm: &Npm, toolset: &str, workdir: &Path) -> Result<FetchedToolset>; // 署名は今のまま
pub fn fetch_local(file: &Path) -> Result<FetchedToolset>;             // dir = file の親。name/version は親の package.json
/// `tools/<name>/` の dir を返す。sha ごとに workdir の下へ 1 回だけ取る
pub fn fetch_tool_at(npm: &Npm, source: &Source, sha: &str, tool: &str, workdir: &Path) -> Result<PathBuf>;

// --- TS-C: packages/superbash/src/manifest.rs ---
pub const MANIFEST_PATH: &str = ".superbash.json";
pub struct Selected {
    /// 選んだ要素の version（記載のまま）
    pub version: String,
    /// 正規化した内部の toolconfig（生成 package の .manifest/toolconfig.json にそのまま書く）
    pub toolconfig: serde_json::Value,
    /// 検査済みの同じ物
    pub config: crate::config::ToolConfig,
    /// tool の名前 → 小文字 40 桁の SHA（sha のある tool だけ）
    pub shas: std::collections::BTreeMap<String, String>,
}
/// text = .superbash.json の文面、name = 内部 toolconfig の name（package の名前）、version = 明示の選択キー
pub fn select(text: &str, name: &str, version: Option<&str>) -> anyhow::Result<Selected>;

// --- TS-A: packages/superbash/src/generate.rs（GenerateInput に足す）---
/// tool の名前 → 写す元の dir。無い tool は toolset_dir/tools/<name>
pub tool_dirs: &'a BTreeMap<String, PathBuf>,
/// Some なら .manifest/toolconfig.json をこの内容で書く（None は toolset_dir から写す = 旧）
pub toolconfig: Option<&'a serde_json::Value>,
/// 新記法で選んだ version と SHA（生成 package の package.json の `superbash` の項と、置き場の key に入る）
pub selected: Option<&'a SelectedInfo>,
```

- 内部の toolconfig の `name` は、取った package の `name`（`npm pack` の返り値）。
- 生成 package の `version` は、新では選んだ manifest の version が SemVer として読める時はその正規化した形（先頭の `v` を外した物）。SemVer でない選択キー（`nightly` など）の時と旧の経路は、今のとおり toolset の `package.json` の版（Sam 2026-12-23 決定。状態: 実装済み（commit 31042d1。試験は `tests/wire.rs`））。選んだ manifest の version は `package.json` の `superbash.manifestVersion`、tool ごとの SHA は `superbash.shas` に書く（中身の hash に入るので、同じ版で中身・選択が違う物は置き場の dir が分かれる）。
- `prepare`（`modes.rs`）が両 mode 共通で: 引数の解釈 → 取得（B）→ 新旧の見分け → 選択・正規化（C）→ SHA の tool の取得（B）→ 生成（A）。途中の失敗は作業 dir を消して返し、置き場の key の dir・`npm link`・待ち受けは始めない。
- 安全: 取った物の `tools/<name>/` が dir でない・symlink で外を向く時、`entry`・`module` が `tools/<name>/` の外へ解ける時は生成の前に誤り。秘密（環境変数・token）は log に出さない。

## 7. fixture（統合。A が持つ）

- `packages/superbash/tests/fixtures/manifest-tools/`: `.superbash.json`（`0.1.0`・`0.1.1`・`0.2.0-rc.1`・`nightly`）、`package.json`、`tools/alpha/`・`tools/beta/`。旧 `.manifest/toolconfig.json` は置かない。
- `packages/superbash/tests/fixtures/example-tools/` などの旧 fixture は変えない（旧の回帰）。
- 取得専用（2 つの commit を持つ repo など）は B、変換の正例・不正例は C の持ち物。

## 8. 未決・未検証

- 2.1 の互換の差（`name@<dist-tag>`）は Sam の 2026-12-23 の回答で決定（新記法に読む。dist-tag は `npm:name@<tag>` の明示）。`npm:name@<tag>` を旧の `name@<tag>` に直して npm に渡す所は `packages/superbash/src/toolset_spec.rs` に実装した（`npm:` の後が registry の名前でない形は誤り）。
- 3.1 の `v` の扱い、4 章の `dependencies` の照合、6 章の生成 package の `version` は、上の各節のとおり決定済みで実装済み（`v` は ca99a74、他は 31042d1。試験は `packages/superbash/tests/superbash_json.rs`・`packages/superbash/tests/wire.rs`）。
- GitHub からの実取得（`github:owner/repo` を npm に渡す形）は、この契約の時点では未実測だった。2026-12-23 に実測した（`packages/superbash/tests/fetch_sha.rs` の `github_real_snapshot_and_sha` と fresh npx。結果は `docs/handoff-toolset-manifest.md`）。
- 新記法で取った repo に `.superbash.json` が無く version の明示も無い時の扱いは、2026-12-23 に #25 で Sam が決定した（誤りで止める。5 章）。未決ではない。
- superbash-bantou の新定義への変換の例は、署名側 #21 の候補が決まってから別 branch で用意する。
