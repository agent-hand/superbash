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
