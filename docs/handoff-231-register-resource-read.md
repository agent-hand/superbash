# #231 設定一覧から登録画面への resources/read での遷移 引継ぎ

- worktree: `repo/sb-231-register-resource-read`、branch: `fix/231-register-resource-read`、起点: 0.7.2 `750b7d1c4dede14eda75d6fac3c6638b7f5136b4`
- Issue: https://github.com/agent-hand/superbash/issues/231 （親 #213、Host の側は unagents/bantou#274）
- 指示: Board `bb-7vba1p`（protocol `bantou-board`、Sam 由来）。セッション名 `SB-231-register-resource-read`。
- 固定候補: `565cac260788457730308b99410eb252249ef384`（この文書の commit はその後）

## 2027-01-01 実装・試験・証跡（最新）

### 実施内容

- `mcp-app/settings.js`: 登録の button は `register_tool` を呼ばず、`ui://superbash/register?command=<名前>` を共通 App の処理（`register.js`、変更なし）へ渡す。
- `src/mcp/apps.rs`・`src/mcp/server.rs`: `open_settings` の成功の `content` に標準の `resource_link` を 1 つ加えた。`resources/list` と同じ宣言（`register_resource`）を使う。
- `docs/adr/0007-settings-register-resource-navigation.md`: 決定・許可の範囲・失敗の扱い。0006 は #230 の枝が使っている。
- `tests/register-ui/settings-nav-231.test.mjs`（新規）と `tests/open_settings_219.rs`（期待値の更新）。
- `docs/superbash-design.md`・`tests/register-ui/README.md` に 1 項目ずつ追記。

### 確認できた事実

- NAV-01〜05: 5 件合格（固定候補）。`src`・`mcp-app` が基点と同じ build（`repo/sb-226-host-theme` の binary）では NAV-04 以外の 4 件が不合格。
- `cargo test` 全体は失敗 0、UI-01〜24 は 24 件合格（どちらも `142dfa17`。その後の差分は ADR の改番と試験の追加）。固定候補で `open_settings_219`・`apps`・`static_checks` を再実行して合格。
- `cargo fmt --check`・`cargo clippy --all-targets -- -D warnings` は不合格。指摘の箇所は既存の行（`apps.rs`、`exec.rs`、`gitea_use_server.rs`、`register_v12_secret.rs`）で、変えていない。
- #230 の作業中の差分（2027-01-01 時点）は `apps.rs`・`tests/register-ui/README.md` で重なるが、`git apply --check` は通る。
- PR: https://github.com/agent-hand/superbash/pull/232 （OPEN、draft で無い、base `main`、`CLEAN`、`Closes #231`）。結果と画像は Issue #231 の comment `8263563842`。
- Development: 枝は `gh issue develop` で作り、PR の作成前は `gh issue develop --list 231` に出た。PR の作成後は出力が空で、Issue との連結は PR #232（`closingIssuesReferences` に #231）になっている。#226 と同じ動き。

### 証跡と #274 への引渡し（同じ Mac、repo の外、commit していない）

- `.capture-231/fixture-274/`: 正規の manifest の応答（`tools/list`・`resources/list`・`open_settings`・設定画面・登録画面。`SHA256SUMS` あり）。
- `.capture-231/synthetic/`: 合成の command の応答そのまま（`rpc-nav-*.jsonl`。開始・継続・状態・取消・追加入力の画面を含む）と画面の画像。`SHA256SUMS` あり。
- 画像の枝: `evidence/231-register-navigation-capture`（`173589b0be151481b5c2c24d33c6888f3173574f`、親なし）。取り消す時はこの枝を削除する。

### 未実施・残作業

- Bantou との合成接合（#274）、実際の外部認可、Bantou の実画面、Actions、Mac の正式 build・署名、統合・配布。
- 画像と PR の Sam レビュー待ち。Issue 本文の checkbox は変えていない。
- #230 と #231 の統合の順番は Sam の判断。

### 再開の手順

1. `cd repo/sb-231-register-resource-read && git status --short && git log --oneline -4`
2. PR と Issue #231 のコメントでレビューの結果を確認する。
3. 試験: `cd packages/superbash && cargo build && node --test tests/register-ui/settings-nav-231.test.mjs`、`cargo test`。
4. #274 用の応答の取り直し: `bash .capture-231/fetch-canonical.sh`（作業領域の root で実行）。
