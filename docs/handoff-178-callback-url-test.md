# 引継ぎ: #178 callback URL の供給の独立試験（直接の loopback 起動）

担当名 SB-178-callback-url-test。指示は Board `bb-ob6kg7`（送り主 sam-http）。#177 の実装者とは別の担当。

## 2026-12-31 の状態（最新）

### 場所

- worktree `repo/test-178`、branch `test/178-callback-url-test`、基点 `c11f098`（#96 の統合 commit）。
- 試験の commit: `a9a7608f68646a70ef28b5782f383ce5bb2a55dd`（2 file、+490 −1）。この文書はその上に重ねた docs だけの commit。
- local だけ。push・merge・close はしていない。Actions・外部通信・実認証・実 secret は使っていない。
- 確認用の detached worktree（local だけ。`git worktree remove --force .scratch/sb178-green-check` で消せる）: `.scratch/sb178-green-check` = #177 候補 `a340ba6`。試験の 2 file を複写しただけで、commit していない。

### 実施内容

- `packages/superbash/tests/callback_url_supply_178.rs`（新規、485 行）。正式の binary（`main` → `serve_connections`）を既存の helper で起動し、合成の toolset と合成の登録コマンドで、`register_tool` → `register_submit` → 登録コマンドの `begin` に渡った callback URL を記録して確かめる。
- `packages/superbash/tests/common/mod.rs`（+5 −1）。`start_server_inner` は、extra に `--port` が在る時に既定の `--port 0` を足さない（固定 port の試験の為）。
- 製品 file（`src/` 配下）は変えていない。新しい CLI 引数・env は足していない。明示の上書き（#144 の未決）は扱っていない。

### 試験の一覧

| 試験 | 確かめる事 |
|---|---|
| `ipv4_loopback_port0_supplies_bound_callback_url_and_route_accepts` | `--host 127.0.0.1 --port 0`。begin に渡った URL が `http://<bind した address>/credential/callback` と完全一致、結果は `waiting`。渡った state で `GET /credential/callback` が 200、応答に state・code が出ない |
| `ipv4_loopback_fixed_port_supplies_that_port` | 固定 port。URL がその port の物 |
| `ipv6_loopback_supplies_bracketed_callback_url` | `--host ::1`。URL が `http://[::1]:<port>/credential/callback`、callback が 200。`::1` を bind できない host では確かめずに終わる |
| `callback_url_ignores_host_and_forwarded_headers` | 試験の中の TCP の中継を通し、Host が `localhost:<bind と違う port>` に成る URL で繋ぎ、偽の Forwarded・X-Forwarded-* を付ける。URL は bind した address の物と完全一致 |
| `cidr_host_supplies_no_callback_url_and_fails_closed` | `--host 127.0.0.1/32`。URL は渡らず、`failed` / `registration_failed`、action 無し。callback の route は 400 |
| `non_loopback_bind_supplies_no_callback_url_and_fails_closed` | `--host 0.0.0.0`。`#[ignore]`（全 interface で待ち受ける為。`--ignored` の時だけ動く） |

### 実測（`cargo test -p superbash --test callback_url_supply_178`）

| tree | 結果 |
|---|---|
| `c11f098`（この worktree。#177 は未実装） | 1 passed、4 failed、1 ignored。供給の 4 件が FAILED、CIDR の 1 件が ok |
| #177 候補 `a340ba6`（`.scratch/sb178-green-check` へ 2 file を複写） | 5 passed、0 failed、1 ignored。`-- --ignored` で非 loopback の 1 件も ok |

- `cargo fmt -p superbash -- --check` は exit 0。
- 上の 2 つは、中継を足した最終の内容で測った。commit `a9a7608` はその内容のまま。
- 中継を足す前の内容で測った物: `cargo test -p superbash --no-run`（全試験の build）は通り、`--test mcp` は 13 passed。`common/mod.rs` はその後変えていない。
- 候補 `a340ba6` で `--test register_v12_state` は 6 passed、1 failed（`callback_wait_without_callback_url_fails_t26`）。

### 独立観点のレビュー

- 1 回目（run 50026）は前置きの 1 行だけを返し、指摘が無かった。2 回目（run 50122）で指摘を得た。レビュー担当は読むだけで、試験は再実行していない。
- 直した物: 高 1 件（Host の独立性の試験が、Host の `localhost` を `127.0.0.1` に直す実装でも通る）→ 中継で Host の port を bind と違う値にした。CIDR の試験の説明文を assert の範囲に合わせた。
- 直していない物（残件）:
  - IPv6 を bind できない host では、試験が何も確かめずに passed に成る。
  - route の確認は 200 と応答の非露出まで。登録の再開は #95 の試験の範囲として見ていない。
  - 固定 port は、空き port を得て閉じてから本体が bind するまでに競合の余地が在る。再試行は無い。
  - CIDR の試験は、URL をどの起動でも渡さない本体でも通る。供給の試験と組で読む。state が渡らない時は合成の state で 400 を見ている。
  - `common/mod.rs` の判定は `--port` の完全一致だけ。`--port=N` の形は見ない。
  - 合成の登録コマンドは、stdin が 3 秒で終わらないと空の記録を書く（失敗の方向の揺れ）。
  - 偽の header が全ての要求に乗った事自体は確かめていない。
  - 制約 7（#95 の試験との重複）について、レビュー担当は #95 の試験 file の本文を読んでいない。重複の有無は実装した側の照合だけ。

### 未実施・未検証

- 全試験（`cargo test -p superbash --no-fail-fast`）は、最終の内容では実行していない。
- `register_v12_state::callback_wait_without_callback_url_fails_t26` は変えていない。#177 の PR 本文は、#178 の担当が URL 未供給の条件へ合わせる（Board `bb-rgnikb`）と書くが、今回の指示 `bb-ob6kg7` に無いので手を付けていない。候補では Red のまま。
- 非 loopback（0.0.0.0）の試験を既定で動かすかは未決。
- #177 の正式な head（`0a85634` / 固定 SHA `cfc2591`）の上では測っていない。測ったのは `a340ba6`。

### 再開の手順

1. `cd repo/test-178 && git log -2 --format='%h %s'` で `a9a7608` とこの文書の commit を確かめる。
2. Red の再現: `cargo test -p superbash --test callback_url_supply_178`（1 passed・4 failed・1 ignored が期待）。
3. Green の確認: #177 の製品 commit を含む tree へ `tests/callback_url_supply_178.rs` と `tests/common/mod.rs` を持ち込んで同じコマンド（5 passed・1 ignored が期待）。非 loopback は `-- --ignored`。
4. T-26 の扱いと残件の採否は Sam・Board の判断を待つ。
