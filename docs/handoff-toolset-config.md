# 引継ぎ: `.superbash.json` の型・schema・version 選択・正規化（#26 TS-C）

> 注（2026-12-26、#39 の monorepo 化）: この文書は移行前の記録。文中の `src/`・`tests/`・`wrapper/`・`mcp-app/` は、今は `packages/superbash/` の下にある（対応は `docs/monorepo-plan.md` の 3 章）。本文の path は当時のまま残す。

> 注（#74、2026-12-28）: この文書にある CI・`gh pr checks`・`gh run list`・GitHub Actions の job や log の案内（「再開の手順」を含む）は #74 より前の物。GitHub Actions は廃止済みで、現行の検証は repo の root の `docs/verification.md` に従う。日付の付いた過去の実行結果はそのまま残している。

- 担当: TS-C。Issue: agent-hand/superbash #26。契約: `docs/toolset-manifest.md`（#25）の 3 章・3.1・6 章。
- branch: `feat/toolset-config-next`（worktree `.scratch/ts-c/wt`）。PR 先: `feat/toolset-manifest-next`。マージは TS-A。
- この文書の時点: 2026-12-23。base は `54921ce`。実装の最後の commit は `ca99a74`（これより後は docs だけ）。merge 後の最新の状態は 9 章（1〜8 章は merge 前の時点の記録）。

## 1. 実施内容

| 項番 | 内容 | 物 |
|---|---|---|
| 1.1 | 正例・異常例 fixture（Sonnet 5.5 へ委譲して作り、親が契約に合わせて直した） | `tests/fixtures/superbash-json/{valid,invalid,expected}/`、`cases.json`、`README.md` |
| 2 | 型・JSON schema・version 選択 | `src/manifest.rs`（新規）、`superbash.schema.json`（新規） |
| 3 | 既存 `ToolConfig` への正規化 | `src/manifest.rs` の `normalize`・`select`、`src/config.rs` に `Serialize` |
| 4.1 | 変換比較・試験一覧（Sonnet 5.5 へ委譲） | 上の `expected/`・`cases.json`・`README.md`、`tests/superbash_json.rs` |

公開 I/F（契約 6 章の名前のとおり）:

```rust
pub const MANIFEST_PATH: &str = ".superbash.json";
pub struct Selected { pub version: String, pub toolconfig: serde_json::Value, pub config: ToolConfig, pub shas: BTreeMap<String, String> }
pub fn select(text: &str, name: &str, version: Option<&str>) -> anyhow::Result<Selected>;
```

失敗は `ManifestError`（`anyhow::Error::downcast_ref::<ManifestError>()` で `code` を取れる。`code.as_str()` は `cases.json` の code と同じ 18 種）。ほかに `Manifest::{parse, load, load_file, versions, select, normalize}`、`SemVer`、`is_full_sha` が pub。

## 2. 決めた挙動（試験で確かめた物）

- 最上位は配列。version 要素の key は `version`・`toolset`・`description`・`owner` だけ。tool の key は `name`・`entry`・`module`・`sandbox`・`sha`・`commands` だけ。知らない key は `unknown-field`。toolset に名前の階層は無い。
- 検査はファイル全体（選ばれない version の中の不正も誤り）。
- version の比較: 先頭の `v` を 1 つ外すのは、外した残りが SemVer 2.0.0 の時だけ（`v0.1.1` と `0.1.1` は同じ版。`vnightly` と `nightly` は別。`v` 単独は SemVer でない 1 つの version）。契約 3.1 の 2026-12-23 の変更に合わせた（commit `ca99a74`）。
- 省略時: SemVer の最新。安定版を優先し、無ければ最新の prerelease。SemVer の版が無ければ `no-default-version`。build metadata だけが違う版が最上位で並ぶと省略時は `duplicate-version`（明示なら選べる）。
- sha: 16 進の 40 桁だけ。大文字は受けて、`shas` には小文字で出す。64 桁・短縮・branch 名・tag 名は `invalid-sha`。sha は内部 toolconfig に入れない。
- tool の name: path の 1 要素（空・`.`・`..`・`/`・`\`・空白・制御文字は不可、`superbash-run` は予約）。`-lead`・`.hidden` は通る。
- command の `tool` は省略可。書くなら所属 tool の name と一致（違えば `tool-mismatch`）。正規化で必ず入る。
- 正規化後の commands は、toolset の並び順 → 各 tool の commands の並び順。options・positionals は書いた順のまま。

## 3. 変更ファイル

- 新規: `src/manifest.rs`、`superbash.schema.json`、`tests/superbash_json.rs`、`tests/manifest_wrapper.rs`、`tests/support/schema-check.mjs`、`tests/fixtures/superbash-json/`（valid 13・invalid 74・expected 19 ファイル、`cases.json`、`README.md`）、この文書
- 変更: `src/config.rs`（`Serialize` の derive と `skip_serializing_if`、`OrderedMap` の `Serialize`、`SpecIn::is_empty`。検査の規則は変えていない）、`src/lib.rs`（`pub mod manifest;` の 1 行）、`Cargo.toml`・`Cargo.lock`（`serde_json` に `preserve_order`）
- 触っていない: `toolconfig.schema.json`、`docs/toolset-manifest.md`、`src/fetch.rs`・`generate.rs`・`modes.rs`・`cli.rs`、`tests/common/`、既存 fixture

## 4. 検証の結果（実測。base `54921ce` へ rebase した後の `ca99a74`）

- `cargo fmt --check`: 通過
- `cargo clippy --all-targets -- -D warnings`: 警告無し
- `cargo test`: 138 件合格、失敗 0、ignored 2（下）。旧の回帰（box・cachefix・e2e・install・mcp・nested・sandbox・toolset・wrapper ほか）を含む
  - lib の unit test 51 件（`manifest` の分を含む）
  - `tests/superbash_json.rs` 5 件: `cases.json` の正例 22 件が期待値と一致、異常例 80 件が期待の code で失敗、fixture の全ファイルが `cases.json` に載っている、schema が正例を通し形の誤りを落とす（node で `tests/support/schema-check.mjs` を起動）、新 schema の定義が旧 schema と同じ（`command` は `tool` が省ける事だけ違う）
  - `tests/manifest_wrapper.rs` 3 件: `select` の結果を既存の生成へ渡し、既存の wrapper が読んで argv を組む（省略時の版、`v0.1.0` と `nightly` の明示、定義の順と code）
- ignored 2 件はこの branch の物ではない: `toolset_file_succeeds_after_wiring`（2.2 の接合後に親が有効化）、`github_real_snapshot_and_sha`（実 GitHub）。どちらも実行していない
- 環境: macOS、cargo 1.98.1、node v24.16.0

## 5. 未検証・未実装

- `prepare`（`src/modes.rs`）からの `manifest::select` の呼び出しと、取得層（`fetch_local`・`fetch_tool_at`）との結合は未実装（A の範囲）。`modes.rs` には仮の枝が残っている
- 実 GitHub の repo にある `.superbash.json` での確認は未実施（superbash-bantou にまだ無い）
- schema の検査は `tests/support/schema-check.mjs`（この repo 用の最小の検査器）だけで行った。一般の JSON Schema 検査器（ajv など）では未確認
- 複数の規則に同時に当たる入力での code の判定順は未試験（異常例は 1 ファイル 1 原因）
- node が無い環境では `schema_accepts_valid_and_rejects_structural_invalid` が失敗する（skip にしていない）
- Windows・Linux では未実行

## 6. 合流で見てほしい点（A へ）

1. `serde_json` の `preserve_order` を有効にした。crate 全体で `serde_json::Value` の object が書いた順を保つようになる（`Selected.toolconfig` で options の順を保つため）。この branch では全回帰が通ったが、`Value` の key が辞書順である事に頼る箇所を A・B の側で足していないか確かめてほしい
2. `fetch::MANIFEST_FILE`（B）と `manifest::MANIFEST_PATH`（C）は同じ値。どちらかへ寄せる
3. `fetch_tool_at` は大文字の SHA を拒む。`Selected.shas` は小文字にしてあるので、そのまま渡せる
4. `select` の `name` は内部 toolconfig の name（package の名前）。呼ぶ側が渡す
5. `src/lib.rs` の `pub mod manifest;` は 1 行の追加（base `54921ce` への rebase では衝突無し）

## 7. 経緯（古い状態）

- 初めは module 名を `superbash_json`、定数を `SUPERBASH_JSON_PATH` としていた。契約 6 章に合わせて `manifest`・`MANIFEST_PATH` に改めた（今の名前が正）
- 初めは sha に 64 桁も受け、`v` は SemVer かどうかを見ずに外していた。契約の 3 章と 3.1 の更新に合わせて改めた（上の 2 章が正）
- commit は rebase で 2 回付け替わった（`cc53339` → `999edb6` → `a0d1aaf`、`1e1415c` → `ca99a74`）。古い SHA は remote に無い

## 8. 再開の手順（merge 前の時点。古い。今は 9 章の手順を使う）

```sh
cd .scratch/ts-c/wt            # branch feat/toolset-config-next
git fetch origin feat/toolset-manifest-next && git rebase FETCH_HEAD   # base が進んでいたら
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

- 契約 3 章・3.1 が変わったら: `src/manifest.rs` の `version_key`・`Manifest::select`・`is_full_sha` と unit test、`tests/fixtures/superbash-json/cases.json`・`README.md`、`superbash.schema.json` の description を合わせる
- fixture を足したら `cases.json` に載せる（載っていないファイルは `every_fixture_file_is_listed_in_cases` が落とす）
- 結合（A）: `fetch_local`／`fetch_toolset` の `manifest` の文面を `manifest::select(text, name, version)` に渡し、`Selected.toolconfig` を `GenerateInput.toolconfig` へ、`Selected.shas` を `fetch_tool_at` へ渡す。その後 `toolset_file_succeeds_after_wiring` の `#[ignore]` を外す

## 9. merge 後の状態（2026-12-23。最新）

確認できた事実:

- PR: https://github.com/agent-hand/superbash/pull/29 （`feat/toolset-config-next` → `feat/toolset-manifest-next`）。2026-12-23T14:02:58Z に merge 済み。merge commit は `eb3aa2a`
- TS-C の最終 SHA（PR #29 の head）: `74d46f0c06ff2c6026d10e9ba7e3d9d85ca0084c`。統合 branch がこれを含む事を `git merge-base --is-ancestor` で確かめた
- merge の後、統合 branch に A の commit が載った（題からの把握。TS-C は中身を review していない）: `31042d1`（`prepare` での version 選択・SHA 指定 tool の接合）、`090d489`（定義 file の名前を `manifest::MANIFEST_PATH` へ寄せる）、`9ea0849`（mcp の説明文の並びを `preserve_order` に依らない形に）、`b0a9694`（新記法は `.superbash.json` 必須）。6 章の 1・2 と 5 章の 1 項目目は A の側で対応済み
- A の引継ぎは `docs/handoff-toolset-manifest.md`、B の引継ぎは `docs/handoff-toolset-fetch.md`

検証の結果（実測）:

- 統合 branch `bd02c06`（macOS、手元）: `cargo fmt --check` 通過、`cargo clippy --all-targets -- -D warnings` 警告無し、`cargo test` 147 件合格・失敗 0・ignored 2（`github_real_snapshot_and_sha`、`github_real_new_notation_requires_manifest`。どちらも実 GitHub を使う試験で、実行していない）
- PR #29 の CI（head `74d46f0`、2 run で計 14 job）: pass 10（`cargo`・`linux-x64`・`linux-arm64`・`sandbox-linux-x64`・`darwin-x64` が各 2 件）、fail 0、pending 4（`darwin-arm64` 2 件、`sandbox-darwin-arm64` 2 件）。5 章で未実行とした Linux は、この CI の範囲で確認できた

未検証（残り）:

- CI の `darwin-arm64`・`sandbox-darwin-arm64` の 4 job は queued のままで、結果を確認していない
- 実 GitHub の repo にある `.superbash.json` での確認
- 一般の JSON Schema 検査器（ajv など）での schema の確認
- 複数の規則に同時に当たる入力での code の判定順
- node が無い環境（schema の試験 1 件が失敗する）、Windows

残作業: TS-C の範囲には無い。この 9 章の追記は docs だけの commit で、統合 branch 宛の PR にしてある（番号は #26 のコメント）。

再開の手順:

```sh
cd .scratch/ts-c/wt            # branch feat/toolset-config-next
git fetch origin feat/toolset-manifest-next && git merge --ff-only FETCH_HEAD
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
gh pr checks 29 --repo agent-hand/superbash   # darwin-arm64 の残りを見る
```

契約 3 章・3.1 が変わった時と fixture を足す時の手順は 8 章のまま有効。8 章の「結合（A）」の項は A が実装済みなので不要。
