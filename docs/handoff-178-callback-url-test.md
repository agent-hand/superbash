# 引継ぎ: #178 callback URL の供給の独立試験（直接の loopback 起動）

担当名 SB-178-callback-url-test。指示は Board `bb-ob6kg7`（送り主 sam-http）。#177 の実装者とは別の担当。

## 2026-12-31 の状態（旧い状態。最新は末尾の「追記 3」）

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

## 2026-12-31 追記 2: Board `bb-w7gdlb` への対応（T-26 の条件合わせ・push・draft PR #185）。旧い状態（最新は末尾の「追記 3」）

上の節のうち次は古い: `#[ignore]` の非 loopback（0.0.0.0）の試験（除いた）、「5 passed・1 ignored」の実測、IPv6 を bind できない時に確かめずに終わる動き、「未実施」の push・PR。

### 指示（Board `bb-4ik85m`・`bb-w7gdlb`、from sam-http）

- 外側 T-26 を callback URL 未供給の条件へ合わせ、同じ失敗の assert を残す。
- 0.0.0.0 の実 bind はしない。ignored を完了扱いにしない。IPv6 が使えない時は pass と偽らない。
- #177 正式 head `4b3a15a` と #95 正式 `f1221337` の合成で、対象試験と T-26 だけを実測する。
- override は未決。製品の変更は無し。Development・通常の ff push・feature5 統合枝向けの test-only draft PR（`Closes #178`）。merge・close 無し。

### 実施した事

- `packages/superbash/tests/register_v12_state.rs`: 外側 T-26（`callback_wait_without_callback_url_fails_t26`）の起動を `Env::start(..., [--host 127.0.0.1/32])` にした。assert（起動 1 回・`startHasCallbackUrl` が false・failed・action 無し）は変えていない。
- `packages/superbash/tests/callback_url_supply_178.rs`: 0.0.0.0 を bind する `#[ignore]` の試験を除いた。IPv6 の試験は、`::1` を bind できない時に panic する（以前は stderr に出して return）。
- 試験の固定 SHA は `58b69226faf6899fce6902a127c607143f0868f2`。これより後の commit はこの文書だけ（head は `git log -1` で見る）。`f1221337...58b6922` は 4 file +558 −5、`src/` 配下は 0 file。
- branch `test/178-callback-url-test` を origin へ通常 push した（新規 branch、force 無し）。
- draft PR #185（https://github.com/agent-hand/superbash/pull/185 ）を base `integration/80-05-oauth` で作った。本文 1 行目は `Closes #178`。本文の写しは作業機の `.scratch/logs-178/pr-body.md`。
- 本文の `Closes #178` だけでは PR 側の紐付けは付かなかった（作成直後の `closingIssuesReferences` は空）。GraphQL `addCloseIssueReferences` を 1 回実行して付けた（結果は `.scratch/logs-178/add-close-ref.json`）。取り消しは `removeCloseIssueReferences`。

### 実測

| 対象 | tree | 結果 |
|---|---|---|
| `--test callback_url_supply_178` | 合成（`f1221337` に `4b3a15a`、`58b6922` を順に `merge --no-ff`。競合 0 件。head `9a66a3d`、tree `0f06968`。使い捨て worktree `.scratch/sb178-compose`、push していない） | 5 passed、0 failed、0 ignored |
| `--test register_v12_state callback_wait_without_callback_url_fails_t26` | 同じ合成 | 1 passed |
| `--lib loopback_callback_url` | 同じ合成 | 1 passed |
| `--test callback_url_supply_178` | `c11f098` + 試験の変更（commit の前の作業 tree。内容は `58b6922` と同じ） | 1 passed（CIDR）、4 failed（供給の 4 件） |
| `--test register_v12_state` | 同上 | 5 passed、2 failed（T-23・T-59）。T-26 は ok |

- IPv6 は、この host（`lo0` に `::1` が在る）で実際に bind して測った。
- `cargo fmt -p superbash -- --check` は exit 0。

### 読み戻し（head `58b6922` の時点）

- PR #185: OPEN、draft、base `integration/80-05-oauth`（`f1221337`）、head `58b69226faf6899fce6902a127c607143f0868f2`、`MERGEABLE`・`CLEAN`、4 file +558 −5、`closingIssuesReferences` は `[178]`。
- Issue #178: OPEN、`closedByPullRequestsReferences` に #185、`ConnectedEvent`（2026-12-31T03:27:47Z、subject は #185）。`linkedBranches` は空（`createLinkedBranch` は使っていない。branch は先に push した）。
- `git ls-remote origin refs/heads/test/178-callback-url-test` は `58b6922`、local の HEAD と同じ。

### 未検証・未実施（最新）

- 待ち受けが loopback で無い時（例 `--host 0.0.0.0`）の未供給は、外側では起動して確かめていない。確かめるのは #177 の製品 unit `loopback_callback_url_uses_only_the_bound_loopback_address` だけ。
- 合成では上の 3 つのコマンドだけを測った。全試験・clippy は実行していない。Actions は実行していない。
- 2 回目の変更（T-26 の条件合わせ・ignored の除去・IPv6 の panic）は、独立観点のレビューを受けていない（レビューは 1 回目の試験 file まで）。
- CIDR の試験と T-26 は、URL をどの起動でも渡さない本体でも通る。供給の試験と組で意味を持つ。
- 固定 port の試験は、空き port を閉じてから本体が bind するまでに競合の余地が在る（再試行は無い）。
- Issue #178 の `linkedBranches` は空。linked branch が要るかは Board・Sam の判断待ち。
- この PR だけを統合枝へ入れると、供給の 4 試験は #177（PR #180）が入るまで Red。

### 残作業・再開の手順

1. `repo/test-178`（branch `test/178-callback-url-test`）で `git status`・`git log -3` を見る。
2. Board・Sam の判断（merge の順、linked branch の要否、override の決定）を待つ。merge・close はしない。
3. 使い捨て worktree `.scratch/sb178-green-check`（`a340ba6` + 試験 file の複写）と `.scratch/sb178-compose`（`9a66a3d`）は残っている。要らなければ `git worktree remove --force` で除く。
4. 再実測は、合成の worktree で `cargo test -p superbash --test callback_url_supply_178` と `cargo test -p superbash --test register_v12_state callback_wait_without_callback_url_fails_t26`。

## 2026-12-31 追記 3: 訂正仕様（ADR 0004・8 章）と #177 の技術 I/F への訂正（Board `bb-4ojdli`・`bb-j04gnv`）。旧い状態（最新は末尾の「追記 4」）

追記 2 までの期待（「bind した loopback の address だけから URL を作る」「`--host` が CIDR なら未供給」）は、仕様の訂正で撤回した。追記 2 の「実測」「未検証」のうち、この 2 つを前提にした記述は旧い。

### 指示

- `bb-4ojdli`（from sam-http）: 独立試験を PR146 の固定 SHA `e134b42d4a6d9203220380dc5f1aa7a23034b485` の ADR 0004（`docs/adr/0004-http-callback-url-source.md`）と訂正仕様 8 章（`docs/specs/callback-generic-host-proposal.md`）へ合わせる。
- `bb-j04gnv`（from sam-http）: #177 の技術 I/F の共有。Host の port 省略は 80、実際の bind の port と違う・不正な authority は callbackUrl 未供給。port 不一致の試験は 3 択をやめて未供給を期待する。外側 T-26 は旧い失敗 assert を保ち、実際に未供給に成る合成 fixture へ限る。本人の ADR が port の細目まで決めたという意味では無い。#95 の既存 assert・他の試験は弱めない。変更後の固定 SHA・Red・Green の提出は製品の固定後。

### 場所・固定 SHA

- worktree `repo/test-178`、branch `test/178-callback-url-test`。
- 試験の固定 SHA（local だけ。push していない）: `eab67bf5be6672d54a37aa5fcfc03ac271537684`。親は `089564676806de44d6d08395da46d2ea85cfe9c4`（訂正の 1 回目）、その親は `05f8ad68`（追記 2 の文書）。これより後の commit はこの文書だけ。
- origin の branch と PR #185 の head は、この追記の作業では更新していない（local の追跡 ref で見て、試験の commit 2 つが origin より先）。
- merge-base（`c11f098`）から `eab67bf` までの `packages/superbash/src` の変更は 0 file。

### 実施した事

- `packages/superbash/tests/callback_url_supply_178.rs` を書き換えた（8 件）:
  - `direct_ipv4_host_supplies_callback_url_and_route_accepts`・`direct_ipv4_fixed_port_supplies_that_port`・`direct_ipv6_host_supplies_bracketed_callback_url`: 接続先 Host から `http://<Host>/credential/callback`。
  - `connection_host_is_the_basis_and_forwarded_headers_are_not_trusted`: 待ち受け `127.0.0.1`・Host `localhost:<port>` で URL は `localhost`。Forwarded / X-Forwarded-* は入らない。
  - `callback_url_is_fixed_for_the_registration_across_host_change`: 開始後に Host を替えても resume の URL は開始時と同じ。
  - `unpermitted_host_is_rejected_and_launches_nothing`: 未許可 Host は拒否、登録コマンドの起動 0。
  - `host_port_mismatch_supplies_no_callback_url_and_fails`: 許可済みの名前で port が bind と違う時、URL 未供給・`failed`・action 無し（`bb-j04gnv`）。
  - `override_base_url_keeps_origin_and_prefix_and_route_accepts`: `--callback-base-url https://sb-178.example.invalid/tools` → `…/tools/credential/callback`。
  - 撤回: 「Host に依らず bind address」「CIDR なら未供給」の 2 試験。
- `packages/superbash/tests/register_v12_state.rs` の T-26: 起動の条件を CIDR から「許可済み Host（`127.0.0.1`）だが port が bind と違う」へ替えた（中身を替えない loopback の TCP 中継 `forward` を通す）。失敗の assert（起動 1 回・`startHasCallbackUrl` が false・failed・action 無し）は元のまま。足した assert は中継の前提確認 2 つ。`Env::start` と `start_server_with` の利用は除き、`58b6922` より前の `Env::new`・`start_server` へ戻した。`connect_url` を足した。
- 別の subagent（run 17224、読むだけ）の仕様照合レビュー: 判定は全体として軽微。対象は `0895646`。指摘の反映は 3 つ: 中継の Host 書換えを header の終わりまで溜めて 1 回にする（body は Content-Length の分を流す。transfer-encoding の要求は明示の失敗）、resume の回数は 2 行目の後に 1 秒待ち `register_status` をもう 1 回呼んでから数える、冒頭 comment の LAN authority の理由を直す。
- 編集に使った script は作業機の `.scratch/logs-178/`（`edit-bb-j04gnv.py`・`edit-review-17224.py`・`edit-warn-recs.py`）。

### 実測（旧製品。基点 `c11f098`、#177 の供給なし。commit の直前の作業 tree、内容は `eab67bf` と同じ）

| 対象 | 結果 |
|---|---|
| `cargo test -p superbash --test callback_url_supply_178` | 2 passed、6 failed、0 ignored。失敗 5 件は begin の callback URL が None、`override_…` は起動の 1 行が出ずに終了。合格は `unpermitted_host_…` と `host_port_mismatch_…` |
| `cargo test -p superbash --test register_v12_state` | 5 passed、2 failed（T-23・T-59）。T-26 は ok |
| `cargo fmt -p superbash -- --check` | exit 0。warning 0 |

### 未検証・未実施（最新）

- 訂正後の製品（#177）での Green は測っていない。製品の固定 SHA を待つ（`bb-j04gnv`）。
- `0895646` より後の変更（port 不一致の期待、T-26 の中継、レビューの反映）は、独立のレビューを受けていない。
- 許可済みの LAN authority（例 `192.168.1.203:3000`）の供給は、外側では確かめていない。許可に載せるには `--host` をその値にする必要が在り、bind を伴う為。評価は製品 unit か合成 fixture で行う（`bb-j04gnv`）。レビューの案（network namespace 内の loopback に TEST-NET の address を付ける）は試していない。
- `host_port_mismatch_…` と T-26 は、URL をどの起動でも渡さない旧い本体でも通る。供給の試験と組で意味を持つ。
- Host の port 省略（=80）と不正な authority の未供給は、外側の試験にしていない。
- 固定 port の試験の競合の余地（追記 2 に記載）は残っている。
- push、PR #185 の本文・head の更新、Actions、全試験、clippy は行っていない。PR #185 の本文は旧い期待（bind address・CIDR）のまま。
- #95 の試験 file は触れていない。

### 残作業・再開の手順

1. `repo/test-178` で `git status`・`git log -4` を見る（試験の固定は `eab67bf`、その後はこの文書の commit）。
2. Board から #177 の製品の固定 SHA が届いたら、使い捨て worktree でその SHA に `eab67bf` の試験 file 2 つ（`callback_url_supply_178.rs`・`register_v12_state.rs`）を重ね、`cargo test -p superbash --test callback_url_supply_178` と `cargo test -p superbash --test register_v12_state` を測る。期待は 178 の file が 8 件合格、T-26 が合格（T-23・T-59 は供給が入れば変わり得る。実測で記録する）。
3. 失敗が出たら、試験の誤りか製品の差かを分けて Board へ報告する。試験を製品に合わせて弱めない。
4. push と PR #185 の更新（head・本文）は Board・Sam の指示の後。merge・close はしない。
5. 追記 2 の使い捨て worktree（`.scratch/sb178-green-check`・`.scratch/sb178-compose`）は旧い期待の物。残っているかは `git worktree list` で見る。

### 追記 3 の後の状態（2026-12-31、Board への報告）

- Board（`bantou-board`）へ `bb-j04gnv` の中間結果を送った（送信は成功。固定 SHA `eab67bf`、旧製品での実測、未検証の一覧、次に要る物）。Board からの返信はまだ無い（送信の直前の `check_messages` は新着 0 件）。
- 待ちは 2 つ: #177 の製品の固定 SHA、push と PR #185 の更新の可否の指示。届くまで試験 file は変えない。

## 2026-12-31 追記 4: Board `bb-qaci0d` への対応（PR #185 の通常 push と本文の置換）。この節が最新

### 実施した事

- 受領を Board へ返した（送信は成功）。
- push（force 無し）: remote の旧 head `05f8ad68` が local HEAD の祖先である事、作業 tree が clean である事、差分が試験 file 2 つ（`callback_url_supply_178.rs`・`register_v12_state.rs`）とこの文書だけである事（`src/` は 0 file）を確かめてから `05f8ad6..86355e4` を push した。push の直後の `git ls-remote` は `86355e4`。
- PR #185 の本文を置き換えた: ADR 0004・訂正仕様 8 章（実 HTTP Host 基準・登録単位の固定・任意の `--callback-base-url`）、未供給の T-26 の期待、旧製品での Red（8 件中 6 failed）、Green は未測定。置換前の本文は作業機の `.scratch/logs-178/pr-body-before-qaci0d.md`、置換後は `.scratch/logs-178/pr-body-qaci0d.md`。
- この追記の commit も同じ条件（remote head が `86355e4`、差分はこの文書だけ）で push する。PR の head はこの追記の commit（`git log -1` と `git ls-remote origin refs/heads/test/178-callback-url-test` で見る）。試験の固定 SHA は `eab67bf5be6672d54a37aa5fcfc03ac271537684` のまま。

### 未検証・未実施（最新）

- 訂正後の製品（#177）での Green は測っていない。製品の固定 SHA を待つ。
- `0895646`..`eab67bf` の差分の読むだけのレビュー（別 subagent、run 17448）は、この追記の時点で結果が届いていない。試験 file は変えていない。
- 追記 3 の未検証の項目（LAN authority、port 省略、不正な authority、固定 port の競合、全試験・clippy・Actions）は変わらない。
- merge・close・製品変更・追加試験・実認可は行っていない。

### 再開の手順

1. `repo/test-178` で `git status`・`git log -3`、`gh pr view 185 --repo agent-hand/superbash --json headRefOid,isDraft,closingIssuesReferences` を見る。
2. run 17448 のレビュー結果が届いていれば、重大の指摘だけを Board へ報告する。試験 file の変更は Board の指示の後（`bb-qaci0d` は追加の試験変更を認めていない）。
3. #177 の製品の固定 SHA が届いたら、追記 3 の手順 2 のとおりに測る。
