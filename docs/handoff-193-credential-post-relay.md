# 引継ぎ: #193 共通 POST 中継の製品実装

最終更新: 2026-12-31（push 済み、draft PR #202 作成済み。Development の link は成立。merge・Close はしていない）

## 最新: #193/#194/#195 の local 合成と部分受入の検証（2026-12-31、Board 指示 bb-jvfupb）

この節が最新。下の節は push・PR・link までの記録で、そのまま残す。

### 実施内容

- 専用の local 合成 worktree `.scratch/sb-join-193-194-195`（detached）を作り、次の固定 SHA を統合した。remote は変えていない（push なし）。
  - #193（PR 202）: `439c294a47fb1bdb2b4c8bb8732359b4e93807d7`
  - #194（PR 200）: `362986ad57fa7ec3e57d79e883daf61e14545931`
  - #195（PR 201）: `bdefb6a39f6d7b3f10d3e06011eee4063ab666b0`
- 3 つの基点はどれも `9c3ed66`。
- 合成の commit（local だけ）:
  - `35151eefb34fb56e4dbe2fbd4a1c7b102844c8bc`（#193 + #194。tree `3ddf668a456c968524bdafb00763d286e4a0f15f`）
  - `24f395b6910ddc8a1d9bfe1d04cd29a5773d4d1d`（+ #195。tree `37c21524a0d9e1d88c8145ce5eabedf28c84a197`）

### 競合と合成の実差分

- 競合は `packages/superbash/src/mcp/registration.rs` の 1 file だけ。場所は `mod tests` の末尾（#193 と #194 が同じ位置へ別々の試験を足した）。
- 解消は、両方の試験をそのまま残す並べ替えだけ（#193 の試験 → #194 の試験の順。共通の 4 行を 2 つの試験それぞれに置き、閉じ括弧と空行を 1 組足した）。試験の本文と assert は変えていない。
- `registration.rs` の `#[test]` の数: 基点 8、#193 13、#194 9、合成 14（= 8 + 5 + 1）。
- #195 の merge は競合なし（試験 4 file と引継ぎ文書 1 file の追加だけ）。
- 合成後の `rustfmt --check`（registration.rs）と `cargo check --tests` は通過。

### 試験の結果（合成 `24f395b` で 1 回だけ実行）

- `reg195_fixture_smoke`: 1 件 通過。
- `registration_existing_record_195`: 11 件 通過（t1〜t10 と `other_scope_registration_is_not_passed`）。
- `registration_form_relay_195`: 9 件 通過。
- 計 21 件 通過、失敗 0、ignored 0。
- 追加で lib の単体試験（`cargo test --lib`）180 件 通過（合成で `registration.rs` の試験 module を触ったため）。
- log: `/tmp/sb-join-193-194-195/`（local だけ）。

### 到達していない assert（試験 source の記述による）

- 期限切れ: `registration_existing_record_195.rs`（T-8 の注記）と `registration_form_relay_195.rs`（冒頭と 453 行目付近）で、試験にしていないと明記されている。
- `fields` の合計の上限値: `registration_form_relay_195.rs` で、仕様で未定のため見ないと明記されている。
- 3 つの試験 file と `reg195_support/mod.rs` に `#[ignore]`・環境変数による skip・早期 return の試験は見つからなかった（grep で確認。`mod.rs` 60・67 行目の `return` は fixture の script の中）。

### 未検証・未実施

- 合成での全 cargo 試験・clippy（指示により実行していない）。
- 実認可・実 provider・本番・Actions（指示により触っていない）。
- 最終承認・merge・Close（今回は部分受入の検証だけ）。
- 基点で既に失敗している 3 件（`gitea_scope_e2e` 2 件、`gitea_stdin_137` 1 件）の原因は調べていない。

### 次に再開する手順

1. agent-messenger の `check_messages` で Board・Sam の判断を読む。
2. 期限切れの試験（別担当の #195）が届いたら、同じ合成のやり方で新しい固定 SHA を統合し、指示された target だけを実行する。
3. 合成 worktree が不要になったら `git worktree remove .scratch/sb-join-193-194-195` で消す（合成の commit はどの branch にも無い）。

## 最新の状態（2026-12-31、Board instruction `bb-irkpr6` の後）

この節が最新。下の `bb-uzppo9` の節に在る「Development の link は未成立」「付け方は判断待ち」の記述は古い。

- Sam の指示（`bb-irkpr6`、Sam 由来）: GitHub GraphQL `addCloseIssueReferences` を Issue #193 と PR #202 の node ID で 1 回実行し、両側から readback する。枝・base は変えない。拒否は迂回しない。merge・Close 無し。
- 実行: `addCloseIssueReferences(input:{issueId:"I_kwDOV2rQLs8AAAABuUjDtA", pullRequestIds:["PR_kwDOV2rQLs8AAAABbw9vJg"]})` を 1 回だけ実行し、誤り無しで `issue{number:193,state:OPEN}` が返った。再実行はしていない。
- readback（実行の直後に GraphQL で読んだ）: PR #202 の `closingIssuesReferences` に #193、Issue #193 の `closedByPullRequestsReferences` に #202（draft、OPEN）。Issue #193 の timeline に PR #202 の `ConnectedEvent`（2026-12-31T06:31:13Z、actor `tamamushi`）。
- 実行の時点の PR #202: draft、OPEN、merged=false、base `integration/80-02-registration`、head `e4dddc841846841968d38306a42d74b611497ff6`。Issue #193 は OPEN。この節を足した handoff だけの commit がその上に乗る（最新の head は `git ls-remote --heads origin feat/193-credential-post-relay` で読む）。
- 製品の file はこの指示では変えていない。再試験もしていない。

### 未達（最新）

- #195 の固定独立試験の全件（PR #201、別担当。未実行）。
- 実 browser・実 Host での動作、`action.url` が Host からモデルへ渡らない事（未検証）。
- #194 の固定 PR #200 との合成（未実施）。
- 基点と同じ 3 Red（`gitea_scope_e2e` 2 件、`gitea_stdin_137` 1 件。直していない、原因未調査）。

### 次に再開する手順（最新）

1. agent-messenger の `check_messages` で Sam・Board の次の指示を読む。
2. 指示が在れば #194 の PR #200 との合成、レビュー指摘の修正を行う。
3. merge・Close は指示が在るまでしない。

## 前の状態（2026-12-31、Board instruction `bb-uzppo9` の後。古い）

この節は link を付ける前の記録。下の「対象」以降は push 前の記録で、「local のみ」「push なし」「レビュー待ち」の記述は古い。

- Sam の判断（`bb-uzppo9`、Sam 由来）: `relay_form.rs` の module doc の根拠文書への参照行は残す。文書が基点に無い事は PR 本文に書く。docs の取込みはしない。既存 5 file と handoff だけを通常 push し、`Closes #193` の draft PR を作る。merge・Close は禁止。同じ tree の再試験は不要。
- push: `git push -u origin feat/193-credential-post-relay`（通常 push、exit 0）。PR 作成の時点の remote head は `52d4ef819368cc1019199bb1777acea9ec336543`。この節を足した commit がその上に 1 つ以上乗る（最新の head は `git ls-remote --heads origin feat/193-credential-post-relay` で読む）。
- draft PR: https://github.com/agent-hand/superbash/pull/202 （base `integration/80-02-registration`、draft、OPEN）。file は 5 file と この handoff の 6 件だけ。本文は作業ディレクトリの `.scratch/logs-193/07-pr-body.md`。
- base を `integration/80-02-registration` にした理由: head が基点 `9c3ed66` と一致し、#195 の PR #201 も同じ base。
- Development の link: **未成立**。PR #202 の `closingIssuesReferences` は空、Issue #193 の `closedByPullRequestsReferences` も空（作成直後に GraphQL で読んだ）。PR #201 の `closingIssuesReferences` も空。原因は確かめていない（推測: base が default branch でないので `Closes` の語が効かない）。
  - 追記（handoff の push の後に GraphQL で読んだ事実）: default branch は `main`。Issue #193 の timeline に PR #202 からの `CrossReferencedEvent` が在り、`willCloseTarget` は `false`。同じ base `integration/80-02-registration` の PR #161（MERGED）は `closingIssuesReferences` に #47 を持ち、Issue #47 の `closedByPullRequestsReferences` に #135・#161 が在る（同じ base でも link が付いた先例）。先例の link の付け方: Issue #47 の timeline に、PR #135（2026-12-30T18:19:17Z）と PR #161（2026-12-30T23:07:16Z）の `ConnectedEvent`（actor `tamamushi`）が在り、#47 への `CrossReferencedEvent` は読めた範囲で全て `willCloseTarget: false`。つまり先例の link は `Closes` の語ではなく、別の接続操作で付いている（操作の手段が画面か API かは未確認）。Issue #193 の timeline には `ConnectedEvent` が無い。
  - この担当は link を付ける操作をしていない（PR 本文の `Closes #193` だけ）。
- Issue #193 は OPEN のまま。

### 未達（最新）

- Development の正式な双方向 link（上のとおり未成立。付け方は Sam・Board の判断待ち）。
- #195 の固定独立試験の全件（PR #201、別担当。未実行）。
- 実 browser・実 Host での動作、`action.url` が Host からモデルへ渡らない事（未検証）。
- #194 の固定 PR #200 との合成（#195 独立試験の Sam レビューの後）。
- 基点と同じ 3 Red（下の「検証の結果」の 3 件。直していない、原因未調査）。
- push 後・commit 後の再試験はしていない（指示により不要）。

### 次に再開する手順（最新）

1. agent-messenger の `check_messages` で、Development の link の付け方についての Sam・Board の返事を読む。
2. 指示された方法で link を付け、PR 側（`closingIssuesReferences`）と Issue 側（`closedByPullRequestsReferences`）の両方から読んで確かめる。
3. #195 の独立試験の Sam レビューの後、指示が在れば #194 の PR #200 との合成を行う。
4. merge・Close は指示が在るまでしない。

## 対象

- Issue: https://github.com/agent-hand/superbash/issues/193
- 指示: bantou-board instruction `bb-ozdah1`（Sam 由来）
- branch: `feat/193-credential-post-relay`（local のみ。upstream 未設定、origin に同名 branch 無し）
- worktree: `repo/impl-193`
- 基点: `9c3ed66cb178f41ba315d3e0ce7cd319d8048e3d`（#47 正式）。F5 正式 `7c386733` は `9c3ed66` の祖先（`git merge-base --is-ancestor` で確認）
- 製品 commit: `22f201413981c69789ae53218172967504e4ccad`
- 担当の名前（agent-messenger）: `SB-193-credential-post-relay`

## 実施内容

- `interaction` の任意の欄 `post: { fields }` を読む（`Step::Interaction` に `post` を追加、誤りは `StepError::Post`）。
- `post` が在る時、待機中（callback 待ち）の登録に form を結び付け、画面へ渡す URL を `<callback URL の origin>/credential/form/<1 回用 id>` に差し替える。元の url と fields は `Events` の中だけに持つ。
- `GET /credential/form/{id}`（axum 0.8 の書式）を追加。有効な待ちの最初の 1 回だけ 200 と form の HTML、他は同じ 400 と固定 HTML。
- 1 回用 id は callback の state と別の乱数。取消・期限・待ちの置換え・callback 受領で無効。
- 既存の callback の route・応答は変えていない。`by_repo` の `repo` 検査は中継 page の path にも掛けない（callback と同じ扱い）。

## 変更ファイル（5 件、790 insertions / 11 deletions）

- `packages/superbash/src/mcp/registration.rs`
- `packages/superbash/src/mcp/registration_events.rs`（`FORM_PATH_PREFIX`、`MAX_POST_FIELDS_BYTES`、`PostForm`、`Events::attach_form`、`Events::take_form`）
- `packages/superbash/src/mcp/http.rs`（`form_response`、route、middleware の条件）
- `packages/superbash/src/mcp/relay_form.rs`（新規。`escape`、`https_origin`、`render`、`FORM_HTML_REJECTED`、`FORM_CSP_REJECTED`）
- `packages/superbash/src/mcp/mod.rs`（`pub mod relay_form;`）

`tests/`、`apps.rs`、`server.rs`、`mcp-app/`、`docs/`（この文書を除く）は変えていない。

## 検証の結果（証跡は作業ディレクトリの `.scratch/logs-193/`）

| 項目 | 結果 | 証跡 |
|---|---|---|
| `cargo fmt -p superbash --check` | exit 0 | `01-fmt.log` |
| `cargo test -p superbash --no-fail-fast`（commit 前の作業ツリー。commit 内容と同じ 5 ファイル） | 42 binary、passed 383、failed 3。lib は 175 passed | `02-impl-all.log` |
| 追加した単体試験 28 件 | 28 件 ok | `04-new-tests.txt` |
| 基点 `9c3ed66` の `gitea_scope_e2e`・`gitea_stdin_137` | failed 3（下と同じ試験・同じ panic の場所） | `03-base-2bin.log` |
| `cargo clippy -p superbash --all-targets` | exit 0、warning 10 行。場所は `exec.rs` 1、`tests/register_v12_manifest.rs` 1、`tests/register_v12_secret.rs` 2、`tests/registration_events.rs` 2（今回書いていないファイル） | `05-clippy.log` |
| 製品の差分（`9c3ed66..22f2014`） | 997 行、sha256 `b85b90dccf424a6066fb2577a4c9bbbcca30f6ed8617564a3acc150c8dfe61b7` | `06-product.patch` |

失敗 3 件（基点でも同じ場所で失敗。今回の変更で増えた失敗は無い）:

- `gitea_scope_e2e::registration_then_use_of_gitea_credential_end_to_end`（`gitea_scope_e2e.rs:402`）
- `gitea_scope_e2e::project_header_decides_gitea_credential_scope_end_to_end`（`gitea_scope_e2e.rs:363`）
- `gitea_stdin_137::a_missing_or_invalid_stdin_is_refused_without_host_fallback`（`gitea_stdin_137.rs:213`）

## 未検証・未実施

- Sam のレビュー（未受領）。
- #195 の固定独立試験の全件実行（別担当 `SB-195-registration-common-test`。共通型と URL 経路は送付済み。試験は未受領・未実行）。
- push、draft PR（`Closes #193`）、正式 Development の確認。レビュー前 push なしの指示により未実施。
- 基点 `9c3ed66` の全試験と clippy（基点は上の 2 binary だけ実行した）。
- 失敗 3 件の原因（調べていない）。
- 実 browser・実 Host での動作。`action` の URL は `registration.rs` の `to_json` で `action: { type: "open", url }` に入る。この値が Host からモデルへ渡らない事は確かめていない。
- 実 provider・実 App・認証・秘密・Actions・本番は指示により触っていない。
- commit 後の再試験（commit は試験した作業ツリーの 5 ファイルをそのまま入れた。commit 後の `git status` は空）。

## 補足

- `relay_form.rs` の module doc に、根拠の文書名 `docs/specs/github-app-manifest-registration.md` が 1 行在る（文書名の参照だけ。provider の処理は無い）。この文書は基点 `9c3ed66` の tree に無い（`git ls-tree -r HEAD docs` で確認。PR 192 の側の文書）。参照の行を残すか消すかは Sam の判断待ち。
- local の追加物: `.scratch/sb193-base`（基点の detached worktree。`git worktree remove` で消せる）、`.scratch/logs-193/`。

## 次に再開する手順（push 前の古い記録。最新は冒頭の節）

1. agent-messenger の `check_messages` で Sam・Board のレビュー結果を読む。
2. 指摘が在れば `repo/impl-193` で直し、`cargo fmt --check`・`cargo test -p superbash --no-fail-fast`・`cargo clippy` をやり直して証跡を更新する。
3. レビュー通過と #195 の独立試験の全件の結果を確かめてから、`git push -u origin feat/193-credential-post-relay` と `Closes #193` の draft PR を作る。
4. 正式 Development の確認の後、この文書を更新して終了報告する。
