# 引継ぎ: #177 callback URL の供給（直接の loopback 起動）

担当名 SB-177-callback-url-impl。指示は Board `bb-ybfow2`・`bb-0opyi2`（Sam 由来）。

## 2026-12-31 12:30 頃の状態（最新）

### 場所

- worktree `repo/impl-177`、branch `feat/177-callback-url-impl`、基点 `c11f098`（`origin/integration/80-06-credential-manager`）。
- 製品の固定 SHA: `cfc259124c0fe8bca9c23edcc28a6fa8ccb4f26d`。この文書の commit はその上に重ねた docs だけの commit。
- local だけ。push・merge・close はしていない。Actions・実 GitHub・secret は使っていない。
- 検証用の detached worktree（local だけ。`git worktree remove` で消せる）:
  - `.scratch/sb177-verify` = `9e806db`（#95 試験 `d5bb8f2` + `a1af051` + `cfc2591` の cherry-pick）
  - `.scratch/sb177-base` = `c11f098`
- log: `.scratch/logs-177/`（01〜11）。build は `repo/impl-177/target` を共用した。

### 実施内容

- T1 照合: `c11f098` の `ConnectionServer::new` と `http::bind` は共に `Events::new(None)`。`serve_connections` は `server.events()` を `Bound` へ渡すだけで、実 main に callback URL の供給元が無かった。`registration.rs` は `events.callback_url()` が Some の時だけ `callbackUrl` を渡す。
- T2 実装（commit 2 つ）:
  - `a1af051` `packages/superbash/src/mcp/http.rs`（+39 -1）。`loopback_callback_url(addr, allow)` を足し、`serve_connections` で、明示の URL が無く、`--host` が CIDR で無く、実際に bind した address が loopback の時だけ `http://<Bound.addr>/credential/callback` を作り、同じ `Events` を `ConnectionServer` と `Bound` へ渡す。他は None のまま。unit 試験 1 件を足した。
  - `cfc2591` `packages/superbash/src/mcp/registration_events.rs`（comment だけ +3 -1）。`Events::new` の comment を、直接の loopback 起動の例外と整合させた（`bb-0opyi2`）。
- 足していない物: 新しい CLI・env・relay、非 loopback・proxy・override の I/F（#144 の確定待ち）。要求の Host・Origin・Forwarded・X-Forwarded-* は見ない。
- 試験 file は改変していない。

### 実測の結果

| 対象 | tree | 結果 | log |
|---|---|---|---|
| `tests/registration_events.rs`（#95 の外側。blob `0f80031`、`d17afc3` と同一） | `9e806db` | 6 passed 0 failed。旧 Red 4 件（`callback_flow_t13_t14_t27_t19_t15_t20`・`concurrent_status_resumes_once_t21`・`second_callback_uses_new_state_t16`・`cancel_only_by_owner_then_callback_ignored_t59_t23`）が ok | `10-verify2-registration_events.log` |
| `tests/registration_callback_http.rs` | `9e806db` | 6 passed | `10-verify2-registration_callback_http.log` |
| `tests/register_v12_state.rs` | `9e806db` | 6 passed 1 failed（T-26） | `10-verify2-register_v12_state.log` |
| lib | `9e806db` | 137 passed | `11-verify2-lib.log` |
| 全試験（`cargo test -p superbash --no-fail-fast`） | `cfc2591` | 40 binary、passed 314、failed 5 | `06-impl-all.log` |
| 4 binary（下の Red の比較用） | `c11f098` | 下の表 | `08-base-*.log` |

`cfc2591` の全試験の Red 5 件:

| 試験 | `c11f098` 単体 | 判定 |
|---|---|---|
| `register_v12_state::callback_wait_without_callback_url_fails_t26`（276 行。期待 `failed`、実測 `waiting` と `action.url`） | ok | 今回の変更で Red に成った。期待矛盾（下） |
| `gitea_scope_e2e` の 2 件 | 同じ 2 件が同じ panic の場所で Red | 今回の変更に依らない |
| `gitea_stdin_137` の 1 件 | 同じ場所で Red | 同上 |
| `register_step_screen::input_required_returns_uri_and_step_html` | 同じ場所で Red | 同上 |

`register_v12_state` は、`c11f098` 単体では `cancel_after_callback_wait_is_cancelled_t23` と `cancel_from_other_connection_is_same_as_unknown_id_t59` が Red（473 行。`failed`、期待 `waiting`）で T-26 が ok。変更後はこの 2 件が ok で T-26 が Red。

### 期待矛盾（未解決。Sam・Board の判断待ち）

- 外側の T-26 は、既存の loopback 起動（`--host 127.0.0.1 --port 0`）のまま `callbackUrl` が渡らない事を期待する。loopback で URL を供給する今回の動作と両立しない。
- 内部の T-26（`register_v12_internal_callback_wait_without_callback_url_fails_t26`）は lib 137 passed に含まれる。
- 外側の T-26 の扱い（非 loopback の起動へ移す等）は決めていない。試験の改変は禁止の指示なので、手を付けていない。

### 未検証・未実施

- 非 loopback・CIDR で None に成る事は unit 試験（`loopback_callback_url_uses_only_the_bound_loopback_address`）だけ。実 binary では実行していない。
- `--host localhost`・`::1` の実起動（URL は bind した address の literal に成る）。
- 実 browser・実 Host・実 GitHub での redirect URI の受理。
- `c11f098` 単体の全試験（4 binary だけ実行した）。
- `gitea_scope_e2e`・`gitea_stdin_137`・`register_step_screen` の Red の原因（失敗の文に `SUPERBASH_CREDENTIAL_ROOT が無い` が出る。調べていない）。
- clippy。

### 残作業・再開の手順

1. Board の返事（T-26 の扱い、#144 の確定）を `check_messages` で読む。
2. 再現: `cd .scratch/sb177-verify && CARGO_TARGET_DIR=$PWD/../../repo/impl-177/target cargo test -p superbash --test registration_events`。
3. T-26 の扱いが決まったら、#178（別担当の試験）と合わせる。試験の改変は指示が出るまでしない。
4. 非 loopback・proxy・override は #144 の確定の後。
5. push・PR は指示が出てから。

## 2026-12-31 追記 2: `bb-rgnikb` への対応（push・draft PR #180・Development の紐付け）。この節が最新

上の節のうち次は古い: 「未検証」の clippy、「残作業・再開の手順」の 1・3・5（T-26 の判断待ち、push・PR は指示待ち）。

### 指示（Board `bb-rgnikb`、from sam-http）

- 外側 T-26 は #178 の別担当が URL 未供給の条件へ合わせ、失敗の assert を維持する。製品担当の変更は不要。
- 基点でも Red の 4 件は別 issue で保持する。
- #177 の Development へ branch を紐付け、`0a85634` を通常の ff push、製品だけの draft PR（`Closes #177`、feature5 統合枝向け）。
- T3 override は実装・仕様決定しない。#178 の最終試験と正式統合は Sam。merge・close 無し。

### 実施した事と読み戻し

- Issue #177 に linked branch `feat/177-callback-url-impl` を GraphQL `createLinkedBranch` で基点 `c11f098` に作り、`c11f098..0a85634` を ff push した（force 無し）。
- draft PR #180（https://github.com/agent-hand/superbash/pull/180 ）を base `integration/80-05-oauth` で作った。本文 1 行目は `Closes #177`。
- base は PR の作成の前に `52df5f6` から `f122133`（PR #169 の merge commit、2026-12-31 12:12:45 +0900）へ動いた。`f122133` は `c11f098` を祖先に含み、PR の差分は #177 の 3 commit・3 file +111 −2 だけ。PR 本文の「base と差分の注意」の節をこの実測値へ直した（旧い本文は作業機の `.scratch/logs-177/15-pr-body.md`）。
- 本文の `Closes #177` だけでは PR 側の紐付けは付かなかった（`closingIssuesReferences` は空、timeline は `willCloseTarget=false`。repository の既定 branch は `main`）。GraphQL `addCloseIssueReferences`（`issueId`・`pullRequestIds`）を 1 回実行して付けた。取り消しは `removeCloseIssueReferences`。
- 読み戻し（head `0a85634` の時点）:
  - PR #180: OPEN、draft、base `integration/80-05-oauth`（`f122133`）、head `0a85634fc5692ca03e3642f7023ba1856cfc6f1d`、`MERGEABLE`・`CLEAN`、3 file +111 −2、`closingIssuesReferences` は `[177]`。
  - Issue #177: OPEN、`linkedBranches` に `feat/177-callback-url-impl`（その branch の PR は #180）、`closedByPullRequestsReferences` に #180、`ConnectedEvent`（2026-12-31T03:17:50Z）。
- 試験 merge（`git merge --no-commit --no-ff 0a85634`。一時 worktree、abort して除いた）: `52df5f6`・`d5bb8f2`（PR #169 の head）・`f122133` の上で 1 回ずつ、どれも競合 0 件。`c11f098..f122133` が触る 6 file と #177 の 3 file の重なりは 0 件。
- clippy（`cargo clippy -p superbash --all-targets`、`0a85634`）: error 行 0、warning 行 8。変更した 2 file（`src/mcp/http.rs`・`src/mcp/registration_events.rs`）を指す行は 0。log は `12-clippy-0a85634.log`。
- この節を足す commit で head は `0a85634` から 1 つ進む（docs だけ。SHA は `git log -1` で見る）。製品の固定 SHA は `cfc2591` のまま。

### 未検証・未実施（最新）

- base `f122133` との merge 結果の tree では試験を実行していない（実測は検証 tree `9e806db` と `cfc2591` 単体）。
- 非 loopback・CIDR で URL 無しに成る事は unit 試験だけ。`--host localhost`・`::1` の実起動、実 browser・実 provider は未実行。
- `c11f098` 単体の全試験（4 binary だけ）。基点でも Red の 4 件の原因。
- Actions は実行していない。
- T3（fail-closed と override の契約）は未実装・未決定（#144 の確定待ち）。

### 再開の手順（最新）

1. `check_messages` で Board の返事を読む。
2. `gh pr view 180 --repo agent-hand/superbash --json state,isDraft,baseRefOid,headRefOid,mergeable,mergeStateStatus,closingIssuesReferences` で状態を読む。
3. 外側 T-26 は #178 の担当が直す。製品側と試験 file は指示が出るまで触らない。
4. merge・close・#178 の最終試験・正式統合は Sam。
5. 作業機に残る物: worktree `.scratch/sb177-verify`（`9e806db`）・`.scratch/sb177-base`（`c11f098`）、log `.scratch/logs-177/`（01〜21）。後片付けは Sam の指示を待つ。
