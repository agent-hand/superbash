# 引継ぎ: MCP Apps の画面提供基盤（Issue #54 SB-APP-BASE）

> 注（2026-12-26、#39 の monorepo 化）: この文書は移行前の記録。文中の `src/`・`tests/`・`wrapper/`・`mcp-app/` は、今は `packages/superbash/` の下にある（対応は `docs/monorepo-plan.md` の 3 章）。本文の path は当時のまま残す。

> 注（#74、2026-12-28）: この文書にある CI・`gh pr checks`・`gh run list`・GitHub Actions の job や log の案内（「再開の手順」を含む）は #74 より前の物。GitHub Actions は廃止済みで、現行の検証は repo の root の `docs/verification.md` に従う。日付の付いた過去の実行結果はそのまま残している。

- Issue: https://github.com/agent-hand/superbash/issues/54 （親 #43。#47/#48 の先行基盤）
- branch: `feature/54-mcp-apps-base`（基点 `develop` 3766c43。Issue の Development に紐付け済み）。PR は `develop` 宛
- worktree（作業した場所）: `.scratch/sb54/wt`

## 1. 状態（2026-12-26）

実装と手元の検証は済み。PR の番号・head の SHA・CI の結果は 5 章に追記する（この章を書いた時点では未作成・未確認）。

## 2. 実施内容

- `superbash-command` は変えず、道具 `tools_list`・`register_tool` を追加（`src/mcp/apps.rs`、配線は `src/mcp/server.rs`）
- `resources/list`・`resources/read` を追加（capability に resources）。固定 URI `ui://superbash/register` は共通 App、`ui://superbash/register?command=...` は command の `register.screen` から作った HTML。read は URI だけで決まり、直前の tool call を見ない
- 定義に `register`（`available`・`unavailable_reason`・`screen`）を追加（`src/config.rs`、`toolconfig.schema.json`、`superbash.schema.json`）
- 共通 App: `mcp-app/register.html`・`mcp-app/register.js`。公式 App SDK は `mcp-app/vendor/ext-apps-app-with-deps.js`（npm `@modelcontextprotocol/ext-apps` 2.2.0 の `dist/src/app-with-deps.js` を編集せず同梱。sha256 と更新手順は `mcp-app/vendor/README.md`）
- test 用の toolset `tests/fixtures/register-tools`（何もしないダミー: `dummy-ready`・`dummy-blocked`・`dummy nested`・`register` 無しの `plain`）
- 道具の数を 1 と決め打ちしていた既存の箇所を直した（`tests/common/mod.rs`、`scripts/mcp-http-client.mjs` ほか）
- 文書: `docs/superbash-design.md` 3.4・6 章、`README.md`

## 3. 変更ファイル

`src/config.rs`、`src/mcp/mod.rs`、`src/mcp/server.rs`、`src/mcp/apps.rs`（新）、`mcp-app/`（新）、`toolconfig.schema.json`、`superbash.schema.json`、`tests/apps.rs`（新）、`tests/fixtures/register-tools/`（新）、`tests/common/mod.rs`、`scripts/mcp-http-client.mjs`、`README.md`、`docs/superbash-design.md`、この文書。正確な一覧は `git diff --stat origin/develop...HEAD`。

## 4. 検証

実施（macOS、手元。2026-12-26）:

- `cargo fmt --check` 通過、`cargo clippy --all-targets` 警告の出力無し、`cargo test` 167 件合格・失敗 0・ignored 2（実 GitHub を使う既存の試験。実行していない）
- `tests/apps.rs`（実際に superbash を HTTP で起動して確かめる。終了条件 01〜05）2 件合格
- 生の HTTP request/response の記録: 起動した superbash に JSON-RPC を POST し、終了条件 01〜04 の 17 項目がすべて OK。記録は PR のコメントに貼る（手元の控えは `.scratch/sb54/notes/http-evidence.txt`、script は同じ dir の `http-evidence.mjs`。どちらも repo の外）

未実施・未確認:

- Host（client）での resource read の中継と実際の表示（#54 の対象外。別の統合受入）
- CI（Linux を含む）の結果
- 一般の JSON Schema 検査器での schema の確認
- `register` の中身の意味の検査（`fields[].name` の重複など）は入れていない。形は serde の `deny_unknown_fields` と必須項目だけで見る

## 5. PR・SHA・CI

2026-12-26 追記（PR 作成の直後に読み取りで確かめた事実）:

- PR: https://github.com/agent-hand/superbash/pull/55 （`feature/54-mcp-apps-base` → `develop`。OPEN、mergeable は MERGEABLE）
- 実装の commit: `d50b50b9c91b602d7fbab80199de8308bc9337ab`。この追記は、その後に載せた docs だけの commit（PR の head はこの追記の commit になる。`gh pr view 55 --json headRefOid` で確かめる）
- 実 HTTP の request/response の記録: https://github.com/agent-hand/superbash/pull/55#issuecomment-8074037177 （`d50b50b` で取得）
- Issue #54 との紐付け: Development の linked branch に `feature/54-mcp-apps-base` がある。PR 本文の先頭は `Closes #54`。Issue #54 の timeline に PR #55 の cross-reference がある
- 注意: PR #55 の `closingIssuesReferences` は空だった。PR の base が `develop` で、repo の既定 branch は `main`。この PR の merge で #54 が自動で close されるかは確かめていない（close は親が行う）
- CI: `d50b50b` に対する 2 run・計 14 job（`cargo`・`darwin-arm64`・`darwin-x64`・`linux-arm64`・`linux-x64`・`sandbox-darwin-arm64`・`sandbox-linux-x64` が各 2 件）は、確かめた時点で全て pending。結果は未確認。その後の結果は PR #55 のコメントと `gh pr checks 55 --repo agent-hand/superbash` で見る

## 6. 残作業・阻害要因

- #54 の範囲の実装の残りは無い。統合・Issue の close・後片付けは親が行う
- 認証・入力の送信/保存・OAuth・正式配布は対象外（#47/#48 側）

### 2026-12-26 追記（終了時点。上の 5 章の CI の記述より新しい）

- 未達・後続仕様: `tools_list` が返すのは `register`（画面）を宣言した command だけ。これは今回のダミーでの検証範囲に限った実装で、将来の「全 command の利用可否の一覧」の完成ではない。全 command を対象にする一覧の仕様と実装は後続（未着手）
- CI: 結果は未確認のまま、親（Sam）の指示で polling を止めて終了した。確認は親が行う。この追記の commit を push したので、CI は新しい head に対して走り直す。head と run は `gh pr view 55 --repo agent-hand/superbash --json headRefOid` と `gh run list --repo agent-hand/superbash --branch feature/54-mcp-apps-base` で見る
- CI が失敗していた場合の修正は未着手（失敗の有無も未確認）
- 認証や追加の実装は不要との指示を受けた。PR 本文の `Closes #54` と、Issue #54 の Development の branch の紐付けは変えていない

## 7. 再開の手順

```sh
cd .scratch/sb54/wt            # branch feature/54-mcp-apps-base
git fetch origin && git status -sb
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cargo test --test apps         # 実 HTTP の 01〜05
```

公式 SDK を更新する時は `mcp-app/vendor/README.md` の手順。画面の項目を増やす時は `src/config.rs` の `ScreenDef`/`FieldDef`、`src/mcp/apps.rs` の `screen_html`、2 つの schema を同時に直す。
