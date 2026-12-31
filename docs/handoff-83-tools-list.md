# 引継ぎ: #83 tools_list を manifest の全 command の一覧にする

## 2026-12-31 時点の状態

状態: 実装と手元の検証は済み。PR #93 を提出済みで、レビュー・統合・#83 の close は未実施（親が行う）。

- Issue: https://github.com/agent-hand/superbash/issues/83
- PR: https://github.com/agent-hand/superbash/pull/93 （base `develop`、本文の先頭は `Closes #83`）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/impl-83`
- branch: `feat/83-tools-list`（`gh issue develop` で作成し、#83 の Development に紐付けた）
- base: `origin/develop` `6d378b94b292487f7e3e12cc8d7a552a47c43ffc`
- 指示: bantou-board の instruction `bb-bo5hkz`（Sam 由来）
- 仕様（固定）: `46f4fbe67485e087fd8dc168f4809caee29391fe` の `docs/specs/tools-list.md`（#84、PR #87）
- 承認済み独立テスト（固定）: `a042192b7d4ae206333e787d81f8c4916d8fd3e4`（#85、PR #90）

## 実施内容

| commit | 内容 |
|---|---|
| `7bd50d9c73c2b16d1616215e531b3cea8b9444cb` | 承認済み独立テストの packages 配下 5 file を固定 SHA から変更なしで取込み |
| `dedcdf1ee0697a2ad6ffbbfd2b9ef932ea5972a5` | 実装。`tools_list` が `register` の宣言の有無で絞らず全要素を返す。`register` を宣言しない要素の `available`・`unavailable_reason` は null。説明文を「manifest のコマンド一覧を返す」に変更 |
| `9b0daf9a955005266a0c787ff1a014617c36b248` | `toolconfig.schema.json` の `register` の description の文言を新しい挙動に合わせた |
| この文書の commit | この引継ぎ文書の追加（`git log -1 -- docs/handoff-83-tools-list.md` で見る） |

- `register_tool` の対象（`register` を宣言した要素）と、その error 文の候補一覧は変えていない。候補一覧は `entries` の結果を `register` の有無で絞って作る。
- `name` の並び（空白 1 つ）と走査の順（定義の順の深さ優先）は変えていない。
- `src/mcp/apps.rs` 内の単体試験 `list_register_and_read` は旧挙動の完全一致だったので、期待値を直した（固定テスト 5 file の外）。
- 対象外で、変えていない物: 動的な認証の判定、URI の追加、#47 への依存、個別 command の起動、登録の道具の名前。

## 変更 file

- `packages/superbash/src/mcp/apps.rs`、`packages/superbash/src/config.rs`（コメントだけ）
- `README.md`、`docs/superbash-design.md`、`toolconfig.schema.json`（説明の文言だけ）
- 取込み（変更なし）: `packages/superbash/tests/apps.rs`、`packages/superbash/tests/tools_list.rs`、`packages/superbash/tests/fixtures/tools-list-tools/` の `.manifest/toolconfig.json`・`package.json`・`tools/mark-cli/main.js`
- `docs/handoff-83-tools-list.md`（この文書）
- `docs/handoff.md` は触っていない（親が管理）。

## 確認できた事実

- 固定テスト 5 file の blob は `a042192` と `9b0daf9` で全件一致（`git rev-parse <commit>:<path>`）。tests 配下の base からの差はこの 5 file だけ。
- 検証は `dedcdf1` に schema の 1 行を加えた作業ツリーで実行した。その内容を commit した物が `9b0daf9`。

| コマンド | 結果 |
|---|---|
| `cargo fmt --all -- --check` | 終了 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 終了 0 |
| `cargo test -p superbash --test tools_list` | 15 passed / 0 failed |
| `cargo test -p superbash --test apps` | 2 passed / 0 failed |
| `cargo test --workspace` | 30 suite、184 passed / 0 failed / 0 ignored |

- 独立レビュー: 別セッションの子による読み取りだけのソース照合を 3 回依頼した。1・2 回目は報告を返さず未実施。3 回目は、仕様 S-01〜S-14 と実装、対象外の変更の有無、単体試験の期待値、文書の文言を、見た範囲で成立と判定し、重大な指摘は無かった。子は cargo を実行していない。`plan_submit` の全文は子の照合の範囲外。
- PR #93 の `closingIssuesReferences` は空だった（base が `develop`）。merge で #83 が自動で close されるかは確かめていない。

## 経緯の注意

- 最初の 2 commit（`52441d2`・`846d242`）は、1 つ目の commit message から固定 SHA が抜けていたので、push の前に message だけ作り直した（tree は同一）。この 2 つの SHA は origin に無い。原因は bash 3.2 が `$T（` を別の変数として展開した事。commit message は `-F <file>` で渡す。

## 未実施

- GitHub Actions は廃止済み（#74）で、CI の結果は無い。
- 実 Host での表示、実秘密・本番での確認。
- この文書の commit の後の cargo の再実行（差はこの文書だけ）。

## 残作業・阻害要因

- Sam のレビューと、#84（PR #87）・#85（PR #90）・#83（PR #93）の統合、#83 の close。親が行う。PR #90 を単独で `develop` へ merge しない。
- `docs/superbash-design.md` が指す `docs/specs/tools-list.md` は、この branch に無い。PR #87 の統合で入る。
- 阻害要因は無い。

## 再開の手順

```sh
cd /Users/koube/work/mcp-tools/superbash/repo/impl-83
git fetch origin && git status -sb          # feat/83-tools-list...origin/feat/83-tools-list
gh pr view 93 --repo agent-hand/superbash --json state,headRefOid,reviews,comments
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings
cargo test -p superbash --test tools_list   # 15 件
cargo test -p superbash --test apps         # 2 件
cargo test --workspace
```

指摘を受けたら、同じ branch へ commit を足す（force はしない）。固定テスト 5 file は変えない。変更が要る時は Sam の承認を先に取る。

## 追記 2026-12-31: 引継ぎ文書の commit 後の再検証（最新）

上の「未実施」にある「この文書の commit の後の cargo の再実行」は、この追記で実施済みに変わった。それ以外の記述は変わらない。

- 対象: `3bccc3696c6b0cf8c5d86c1627b8c977ff789b81`（この追記の前の HEAD。作業ツリーは clean、origin と一致）。

| コマンド | 結果 |
|---|---|
| `cargo fmt --all -- --check` | 終了 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 終了 0 |
| `cargo test -p superbash --test tools_list` | 15 passed / 0 failed |
| `cargo test -p superbash --test apps` | 2 passed / 0 failed |
| `cargo test --workspace` | 30 suite、184 passed / 0 failed / 0 ignored |

- PR #93 はこの時点で OPEN、レビュー 0 件、コメント 0 件。agent-messenger の未読は無かった。
- Board（instruction `bb-bo5hkz`）への提出報告は 2026-12-30 に送信済み。
- 未実施: この追記の commit の後の cargo の再実行（差はこの文書だけ）。CI、実 Host での表示、実秘密・本番での確認は引き続き未実施。
- 残作業と再開の手順は上の節のまま（Sam のレビュー待ち。統合と #83 の close は親）。

## 追記 2026-12-31（2）: `323615d` での再検証（最新）

直前の追記の「未実施: この追記の commit の後の cargo の再実行」は、実施済みに変わった。

- 対象: `323615dbfa02e27499a176d57edfb5a9644af59c`（作業ツリーは clean、origin と一致）。検証済みの tree `9b0daf9` との差は `docs/handoff-83-tools-list.md` だけ（`git diff --name-status 9b0daf9 323615d`）。

| コマンド | 結果 |
|---|---|
| `cargo fmt --all -- --check` | 終了 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 終了 0 |
| `cargo test -p superbash --test tools_list` | 15 passed / 0 failed |
| `cargo test -p superbash --test apps` | 2 passed / 0 failed |
| `cargo test --workspace` | 30 suite、184 passed / 0 failed / 0 ignored |

- この時点の PR #93: OPEN、mergeable は MERGEABLE、レビュー 0 件、コメント 0 件。Issue #83 は OPEN。agent-messenger の未読は無かった。
- Board（instruction `bb-bo5hkz`）へ、提出報告のあと追報を 2 回送信済み（head が `323615d` へ進んだ事、`323615d` での再検証の結果）。
- この追記（2）の commit は文書だけで、その後の cargo の再実行はしていない。再開の時は `git diff --name-status 9b0daf9 HEAD` で差がこの文書だけである事を確かめる。
- 引き続き未実施: CI（Actions 廃止済み）、実 Host での表示、実秘密・本番での確認。
- 残作業と再開の手順は上の節のまま（Sam のレビュー待ち。統合と #83 の close は親）。
