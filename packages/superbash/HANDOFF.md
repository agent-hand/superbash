# 引継ぎ: Rust 本体の package 化（Issue #41 SB-MONO-B）

> 注（#74、2026-12-28）: この文書にある CI・`gh pr checks`・GitHub Actions の log・artifact の案内（「再開の手順」を含む）は #74 より前の物。GitHub Actions は廃止済みで、現行の検証は repo の root の `docs/verification.md` に従う。日付の付いた過去の実行結果はそのまま残している。

- Issue: https://github.com/agent-hand/superbash/issues/41 （親 #39。契約の正本は `docs/monorepo-plan.md`）
- branch: `feature/41-rust-package`（基点は親 `feature/sb-monorepo` e62283511adb771d53a964cb77764d32afe969c5。Issue #41 の Development に紐付け済み）。PR は `feature/sb-monorepo` 宛
- worktree（作業した場所）: `.scratch/sb41/wt`。log の控えは `.scratch/sb41/notes/`（repo の外）

## 1. 状態（2026-12-26）

移動と path の修正、手元（macOS arm64）の検証は済み。PR の番号・SHA・CI は 7 章（この章を書いた時点では未作成・未確認）。

## 2. 実施内容

- `git mv` で `Cargo.toml`・`src/`・`wrapper/`・`mcp-app/`・`tests/` を `packages/superbash/` へ移した（183 file。中身を変えたのは下の 2 file だけ）
- root の `Cargo.toml` を workspace の定義だけにした（`members = ["packages/superbash"]`、`resolver = "3"`）。`Cargo.lock`・`target/` は root のまま。`Cargo.lock` に差分は無い
- root に残した schema を読む test の path を直した: `tests/static_checks.rs`（1 か所）、`tests/superbash_json.rs`（2 か所）。`CARGO_MANIFEST_DIR` から `../..`
- fixture を指す script の path を直した: `scripts/npx-smoke.mjs`・`scripts/registry-e2e.mjs`（`tests/fixtures/demo-tools` → `packages/superbash/tests/fixtures/demo-tools`）
- `include_str!` の相対 path（`wrapper/`・`mcp-app/`）は、`src` との相対位置を保ったので変えていない。`.github/workflows/dist.yml` は直す所が無く、変えていない

## 3. 変更ファイル

root の `Cargo.toml`、`packages/superbash/**`（移動 + 上の test 2 file + この文書）、`scripts/npx-smoke.mjs`、`scripts/registry-e2e.mjs`。正確な一覧は `git diff -M --name-status origin/feature/sb-monorepo...HEAD`。

## 4. 検証

実施（macOS arm64、手元、root で実行。2026-12-26）:

- `cargo build --locked` 通過、`cargo fmt --check` 通過、`cargo clippy --all-targets -- -D warnings` 通過
- `cargo test --no-fail-fast`: 167 合格・失敗 0・ignored 2（移行前の手元の記録と同じ件数。ignored は実 GitHub を使う既存の試験で、実行していない）
- `cargo test --lib sandbox` 12 合格、`cargo test --test sandbox` 6 合格、`cargo test --test apps`（MCP Apps、実 HTTP）2 合格
- `cargo build --release --locked` の出力が `target/release/superbash`
- `node scripts/stage-npm.mjs` → `node scripts/pack-check.mjs`: 5 package とも ok（4 つの platform に同じ arm64 の binary を入れた。pack の中身の確認だけで、他 platform の binary の確認ではない）
- `node scripts/npx-smoke.mjs`: initialize / tools/list / tools/call が OK
- 移動の残存: 旧の位置（`src/`・`wrapper/`・`mcp-app/`・`tests/`）に追跡 file 0。件数は src 17・wrapper 2・mcp-app 5・tests 158（うち fixtures 136）で基点と一致。rename は R100 が 180、R098・R092 が各 1（上の test 2 file）。fixtures 以外に同じ blob の重複無し
- `mcp-app/vendor/ext-apps-app-with-deps.js` の sha256 が `vendor/README.md` の値と一致
- 所有範囲（正本 7 章）の外の file の変更 0

未実施・未確認:

- `scripts/registry-e2e.mjs`（手元に verdaccio が無い。path を 1 か所直しただけで、動かしていない。CI の `dist.yml` で動く）
- Linux・darwin-x64 での build と test、sandbox の CI job
- CI の結果

## 5. 親への申し送り（#41 の範囲外。変えていない）

- `docs/*.md` に旧の path（`src/...`・`tests/...`・`wrapper/...`・`mcp-app/...`）の記述が残る（grep の一致行数: `toolset-manifest.md` 11、`toolset-convention.md` 19、`superbash-design.md` 3、`handoff-*.md` 各 8〜23）。`README.md`・`AGENTS.md` は 0
- `packages/superbash/Cargo.toml` の版は 0.5.0 のまま（`tests/cli_args.rs` が 0.5.0 を決め打ちで確かめている。版上げの時に一緒に直す）

## 6. 再開の手順

```sh
cd .scratch/sb41/wt            # branch feature/41-rust-package
git fetch origin && git status -sb
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --no-fail-fast
cargo build --release --locked
B=$PWD/target/release/superbash
node scripts/stage-npm.mjs /tmp/sb41-stage darwin-arm64=$B darwin-x64=$B linux-arm64=$B linux-x64=$B && node scripts/pack-check.mjs /tmp/sb41-stage
```

統合・Issue の close・worktree の後片付けは親が行う。

## 7. PR・SHA・CI

2026-12-26 追記（PR 作成の直後に読み取りで確かめた事実）:

- PR: https://github.com/agent-hand/superbash/pull/56 （`feature/41-rust-package` → `feature/sb-monorepo`）。本文の先頭は `Closes #41`。base が既定 branch でないので、merge で #41 が自動で close されるかは確かめていない（close は親が行う）
- 実装の commit: `4fd5756119b3bb48cd967f1ebe41e4b24b51ca4c`。この追記はその後の docs だけの commit（PR の head は `gh pr view 56 --json headRefOid` で確かめる）
- 証跡のコメント: https://github.com/agent-hand/superbash/pull/56#issuecomment-8074892464
- CI: この追記の時点では結果を確かめていない。`gh pr checks 56 --repo agent-hand/superbash` で見る
