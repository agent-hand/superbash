# 引継ぎ: #137 新 T3「変更後の試験」（合成 seed・合成の葉の版）

- branch: `test/137-credential-scope-seed`（worktree `repo/test-137-seed`）
- 基点: #96 の固定候補 `f1e2b48860b95630b952338022ddf4f498a70ece`（`candidate/96-adr-0001-command-key`。product は `0c3c8610e3f4c84a809dfaf93fe721d01ebf2da1`）
- 指示: Board の instruction `bb-6nqrqw`（sam-http 由来）
- 関連: 基点 Red は branch `test/137-credential-scope`（worktree `repo/test-137-scope`、`docs/handoff-137-credential-scope-test.md`）。旧 target 軸の試験は PR #140（`repo/test-137`、head `0e9754d`）。

## 1. 状態（2026-12-31 の最初の時点。最新の状態は 7 章）

- 作成した file: `packages/superbash/tests/credential_scope_137_seed.rs`（新規）。製品の code、既存の試験 file は変更していない。
- 実行: `cd repo/test-137-seed/packages/superbash && cargo test --no-fail-fast --test credential_scope_137_seed -- --test-threads=1 --nocapture`
- 結果: 4 passed / 0 failed。合成の葉の版で 3 回実行し、3 回とも同じ（3 回目は「異なる top 名」を assert に変えた後）。ログは `repo/test-137-seed/target/t137-credential-scope-seed-run{,2,3}.log`（git の管理外）。

| 試験 | ケース | 結果 |
|---|---|---|
| `s2_each_initialize_with_the_same_key_gets_its_own_mcp_session` | S-2 | 合格。同じキーの生の `initialize` 2 回で `Mcp-Session-Id` が異なる |
| `same_key_and_command_share_one_credential_across_sessions_and_other_keys_get_none` | S-1・S-3・S-4・S-7、異なる top 名 | 合格 |
| `s5_credential_registered_for_one_target_is_not_sent_to_another_target` | S-5・S-7 | 合格（合成の葉による代役。下の「確かめられていない事」を参照） |
| `s6_one_key_and_command_do_not_hold_two_credentials_selected_by_target` | S-6 | 合格。期待は基点 Red と同じで、弱めていない |

- 観測（期待に入れていない物）:
  - S-6: 同じキー・同じ command への 2 回目の `put` は成功した。その後、A の実行は `T_A` を送らず、B の実行は `T_B` を送った（Q-1 は未決定なので、置換か拒否かの期待は置いていない）。
  - 異なる top 名: `credprobe` に置いた token は、同じキーの `credprobe2` の実行で API へ届かなかった（request 0 件）。結果には `not_registered` が出た（code は期待に入れていない）。

## 2. 組み方

- 固定候補の実物の `gitea` には `targetBinding` の葉が無く、共通の保存から葉への供給の経路を通せなかった。そのため、`targetBinding` を持つ合成の葉（最上位の葉 `credprobe`・`credprobe2`、tool `cred-cli`）の toolset を試験の中で作り、それで server を立てる。
- 登録の画面・登録の葉は通さない。server と同じ `CredentialManager` へ `put(scope, command_name, credentials)` で合成の credential を置く（合成 seed）。scope は `ScopeId::Project(<header の値>)`。
- 接続元キーは接続時の header `X-Superbash-Project`。API は合成の listener、token は合成の値。
- 合成の葉は、stdin の資格情報の `url` が引数 `--url` と同じ時だけ、その URL へ token を付けて送る。token は出力しない。

## 3. 確かめられていない事（合格を根拠にしない事）

- S-5 の「対象が合わない時に送らない」は、合成の葉が自分で行う照合である。実物の個別種別（gitea）の認可対象の検証を確かめた物ではない。
- 実物の gitea の葉が共通の保存から token を受け取る事。
- 正式な登録 I/F を通した登録（この版は合成 seed）。
- T1/T2（background の拒否、stdin、sandbox、env の非露出・marker）は、この branch に入っていない。PR #140 の物は変更していない。固定候補の上での T1/T2 は未実施。
- 新 T3/E3 全体は未完了。この結果を「新 T3 の完了」と扱わない。

## 4. 期待を置いていない点

再登録の扱い（Q-1）、header が無い時（Q-3）、値の形式（Q-4）、command の単位（Q-5）、対象が合わない時・未供給の時の失敗の code。

## 5. 次に再開する手順

1. Board（Sam）へ結果を報告し、判断を受ける（T1/T2 をこの固定候補へ載せる方法、PR の base）。
2. T1/T2 を固定候補の I/F で組む時は、拒否・漏洩・marker の条件を弱めない。旧い複数 target・session の期待だけを ADR 0001 に沿って明示して変える。
3. 正式な登録 I/F が確定したら、合成 seed を登録 I/F に替えた版を別の file で作る。期待（S-1〜S-7）は変えない。
4. 再実行は 1 章の command。

## 6. 旧 fixture 3 file の最小修正案（2026-12-31 追記。Board の指示 bb-phh7g9。file は変更していない）

- 状態: 合成 seed 版は commit `40e5db7`（追加）と `ab44f84`（rustfmt の整形だけ。期待の変更なし）として `test/137-credential-scope-seed` へ push 済み。整形後の実行は 4 passed / 0 failed（`target/t137-credential-scope-seed-run4.log`）。
- 下の 3 file は、固定候補で `Runner::with_credential_root` が無く compile できない（E0599）。修正案は、追跡しない一時の複写（`tests/zz_tmp_*.rs`）に当てて固定候補の上で実行し、実行後に削除した（`git status` 0 行、HEAD `ab44f84`）。既存の 3 file、製品の code は変更していない。
- 根拠の分け方: 3 file の不一致は、どれも「保存の根を tool の process へ渡さない（#89 5.9）」と「旧い Token 手入力・葉が自分で保存する経路」から来ている。対象 axis（targetKey を除く、ADR 0001）の変更から来る修正は、この 3 file には見つからなかった。

| file | 案 | 実測 | 根拠 |
|---|---|---|---|
| `sandbox_credential_scope.rs` | 58 行を `with_credentials(Arc::new(CredentialManager::new(Some(root))), Some(root))` に替える。72〜79 行（自分の scope dir へ書ける、server が 0700 で作る）を「自分の scope dir も、在る状態で、tool からは書けない」に替え、対照として既定の write（一時の dir）へは書ける事を足す。使わなくなる `PermissionsExt` の import を除く。81〜99 行（他の project の dir・根の直下・scope 無し）は変えない | 1 passed / 0 failed（`target/t137-zz_tmp_sandbox_cred.log`） | 根を tool へ渡さない（#89 5.9）。拒否の条件は増やす向きで、弱めていない |
| `exec_project_env.rs` | 77〜88 行を「共通の保存と根を `with_credentials` で渡しても、葉の env に `SUPERBASH_CREDENTIAL_ROOT` は無い（`root=<unset>`）」に替える。相対 path の根を起動の前に拒否する期待（86〜88 行）は、その I/F が無いので除く。他の行は変えない | 1 passed / 0 failed（`target/t137-zz_tmp_exec_env.log`） | 根を tool へ渡さない（#89 5.9） |
| `gitea_scope_e2e.rs` | 79 行を `with_credentials` に替えるだけでは通らない。試験の側だけの最小修正は無い | 0 passed / 2 failed（`target/t137-zz_tmp_gitea_e2e.log`） | 下を参照 |

- `gitea_scope_e2e.rs` の失敗の内容（期待は変えずに 79 行だけ替えた複写）:
  - `project_header_decides_gitea_credential_scope_end_to_end`: header が無い接続で `scope_unbound` を期待したが、葉が「`SUPERBASH_CREDENTIAL_ROOT` が無い」で終了 code 4 を返した。
  - `register_screen_submit_registers_gitea_token_for_project_end_to_end`: `register_submit` が `{ ok: false, exit_code: 4 }` を返した（期待は `ok: true, exit_code: 0`）。
  - 読み取りで確かめた事: 固定候補の `packages/commands/src/gitea/lib/credential.ts` は `SUPERBASH_CREDENTIAL_ROOT` から根を決め、登録（`registerProjectToken`）も葉が自分で保存する。固定候補の gitea には `targetBinding` の葉が無い。
  - 読み取りで確かめた事: #112 の合成 `b9b458d`（`repo/scratch-112-synth`）の gitea の葉 2 つは `targetBinding.credentialRef: gitea` を持ち、`lib/use.ts` が stdin の typed credential を検査する。ただし同じ tree にも旧 3 file はそのまま（`with_credential_root` のまま）で、`credential.ts:23` の定義も残っている。この tree の上での `gitea_scope_e2e.rs` の実行は未実施。
  - 案: 固定候補の上ではこの file を直さない。期待（`scope_unbound`・`scope_invalid`・`not_registered` の区別、拒否の時に API へ接続しない、token を結果・runs へ出さない）は弱めない。#112 の葉と正式な登録 I/F が載った基点が決まってから、その基点で 79 行の置き換えと登録の経路の置き換えを行う。試験を通すために根の env・書込み権限を製品へ戻さない。

### 未実施・未検証

- 上の修正案は既存の 3 file へ当てていない（commit していない）。Board（Sam）の判断を待つ。
- `packages/commands/tests/publish.test.js` の旧い期待（`SUPERBASH_CREDENTIAL_ROOT` を葉へ渡す行）は、この作業で実行も変更もしていない。
- `sandbox_credential_scope` の複写は macOS（sandbox-exec）の 1 回の実行だけ。Linux（bwrap）は未実施。
- T1/T2 の固定候補の上での実施、新 T3/E3 全体は未完了のまま。

### 次に再開する手順

1. Board（Sam）の判断を受ける: (a) `sandbox_credential_scope.rs`・`exec_project_env.rs` の案をどの branch へ当てるか、(b) `gitea_scope_e2e.rs` を載せる基点（#112 の葉 + 登録 I/F）。
2. (a) が決まったら、上の表の通りに 2 file を直し、`cargo test --test sandbox_credential_scope --test exec_project_env -- --test-threads=1` で確かめる。
3. (b) が決まるまで `gitea_scope_e2e.rs` は変更しない。

## 7. 旧 fixture 2 file と T1/T2 の組み込み（2026-12-31 追記。Board の指示 bb-oyr0bc。古い状態。最新は 8 章）

1〜6 章は古い時点の記録で、この章が最新の状態である。6 章の「file は変更していない」「T1/T2 は未実施」は、この章で置き換わる。

### 実施した事

- `5f457a8`: `exec_project_env.rs`・`sandbox_credential_scope.rs` を固定候補の I/F（`Runner::with_credentials`）へ移した。相対 path の根の拒否は、独立の試験 `relative_credential_root_is_refused_before_launch` として残した（消していない）。
- `9bb6ce9`: T1/T2（`target_key_137.rs`・`gitea_stdin_137.rs`）を置いた。`target_key_137.rs` は fixture を同じ最上位 `p137` の下へ組み替えた（PR #140 の head `0e9754d` の版との差は 46 行の追加・33 行の削除）。`gitea_stdin_137.rs` は PR #140 の版と同一。
- 製品の code は変更していない。`f1e2b48..9bb6ce9` で変わった file は `packages/superbash/tests/` の 5 file とこの文書だけ。PR #140（`test/137-target-key`）は変更していない。
- `gitea_scope_e2e.rs` は変更していない（保留。既存の期待は弱めていない）。

### 合否（固定 SHA `9bb6ce997cc7d4c84f2b2a92fdd5ae28e4d34bf1`、基点は固定候補 `f1e2b48`、macOS、`--test-threads=1`、各 1 回）

| file | 結果 | ログ（`repo/test-137-seed/target/`、git の管理外） |
|---|---|---|
| `credential_scope_137_seed` | 4 passed / 0 failed | `t137-credential_scope_137_seed-head-9bb6ce9.log` |
| `exec_project_env` | 1 passed / 1 failed | `t137-exec_project_env-head-9bb6ce9.log` |
| `sandbox_credential_scope` | 1 passed / 0 failed | `t137-sandbox_credential_scope-head-9bb6ce9.log` |
| `target_key_137` | 4 passed / 2 failed | `t137-target_key_137-head-9bb6ce9.log` |
| `gitea_stdin_137` | 0 passed / 1 failed | `t137-gitea_stdin_137-head-9bb6ce9.log` |

### Red 4 件の内容（どれも期待は弱めていない。製品は変更していない）

1. `exec_project_env::relative_credential_root_is_refused_before_launch`: 相対 path の根を `CredentialManager::new` と `Runner::with_credentials` へ渡しても、`run_scoped` が Err にならない。
   - 読み取りで確かめた事: 正規の起動（`src/main.rs:47`）は `credential_root_from` で根を決め、`src/mcp/exec.rs:84` が絶対 path だけを通す。
   - 読み取りで確かめた事: `CredentialManager::new`（`src/credential.rs:76`）と `Runner::with_credentials`（`src/mcp/exec.rs:233`）には絶対 path の検査が無い。`src/credential.rs` に `is_absolute` の呼出しは無い。
   - 結論: 絶対 path の保証は正規の起動の経路にだけ在り、Manager/Runner の境界には旧条件と同等の拒否が無い。差分として Red のまま報告する。
2. `target_key_137::t1_background_not_registered_does_not_start_the_leaf`（`target_key_137.rs:526`）: 対象 `t2` だけを登録した後、対象 `t1` の background が `not_registered` にならず起動した。旧い「対象ごと」の期待と、固定候補の保存の軸（接続元キー + 最上位 command 名）との差。
3. `target_key_137::t2_project_state_is_present_in_sync_and_background`（`target_key_137.rs:480`）: 登録が `scope_unbound` で返り、completed にならない。固定候補の `credential_scope`（`src/mcp/server.rs:406`）は header が無い時に `scope_unbound` を返す。失敗した接続が header 無しの接続である事は、この code からの推定で、行ごとの確認はしていない。
4. `gitea_stdin_137::a_missing_or_invalid_stdin_is_refused_without_host_fallback`（`gitea_stdin_137.rs:224`）: 実物の gitea の葉が `invalid_input` でなく「`SUPERBASH_CREDENTIAL_ROOT` が無い」で終わる。固定候補の gitea の葉は stdin の経路（#112）を持たない。

- `target_key_137` で合格した 4 件: `t1_background_scope_invalid_does_not_start_the_leaf`、`t1_background_scope_unbound_does_not_start_the_leaf`、`t2_root_is_not_in_env_for_plain_and_background_leaves`、`t2_sandbox_denies_writes_to_every_dir_under_the_root`。

### 試験専用の branch（PR は未作成）

- branch `test/137-credential-scope-testonly`（worktree `repo/test-137-testonly`）。base `integration/80-06-credential-manager` の `9cac5c6c71402272a4f04d931c6073bd35b1e6e8` の上に、試験 5 file とこの文書だけを置く。製品の code は含まない。head の SHA は `git ls-remote origin refs/heads/test/137-credential-scope-testonly` で確かめる。
- base 単独では compile できない。`cargo test --no-run` の結果: `target_key_137` だけ成功、他の 4 file は失敗（`superbash::credential` が無い E0432・E0433、`Runner::with_credentials` が無い E0599）。ログは `target/t137-testonly-base-9cac5c6-*-build.log`。
- そのため base の上での実行は未実施。PR は作っていない（統合の承認待ち）。
- `test/137-credential-scope-seed` は base の子孫でなく、base との差に製品の code が入る。この branch をそのまま PR にすると試験専用にならない。

### 未実施・未検証

- base `9cac5c6` の上での試験の実行（compile できないため）。
- Linux（bwrap）での実行。各 file の実行は macOS の 1 回だけ。
- `gitea_scope_e2e.rs` の修正（#47 + #96 + #112 の候補に依存。保留）。
- `packages/commands/tests/publish.test.js` の旧い期待は、実行も変更もしていない。
- 新 T3/E3 全体は未完了。

### 次に再開する手順

1. Board（Sam）の判断を受ける: 試験専用 PR を開く時期（候補の API が base へ入った後か、今の base へ draft で開くか）、Red 4 件の扱い。
2. 候補の API（`superbash::credential`、`Runner::with_credentials`）が base へ入ったら、`repo/test-137-testonly` を新しい base へ rebase し、5 file を `cargo test --no-fail-fast --test <名前> -- --test-threads=1` で実行してから PR を開く。
3. 再実行は `cd repo/test-137-seed/packages/superbash` で同じ command。

## 8. Red 4 件の扱いと試験専用の draft PR（2026-12-31 追記。Board の指示 bb-b2jxbq。最新）

7 章までは古い状態。最新の状態はこの章。対象 branch は `test/137-credential-scope-seed`（worktree `repo/test-137-seed`、固定候補 `f1e2b48` の上）と `test/137-credential-scope-testonly`（worktree `repo/test-137-testonly`、base `integration/80-06-credential-manager` = `9cac5c6`）。製品の code と PR #140（head `0e9754d`）は変更していない。

### 実施した事

- (2) `target_key_137.rs` の T1: 旧い「対象別の `not_registered`」の期待を、ADR 0001 の軸（接続元キー + 最上位 command）に合わせた正・負の対照へ変更した（同一接続元 + 同一最上位での再利用、別最上位の隔離）。
- (3) `target_key_137.rs` の T2: 有効な `X-Superbash-Project` を送る形にし、header 無しの拒否は独立の負例 `t2_session_without_header_is_scope_unbound_for_credentials` として保持した。
- (1) `exec_project_env.rs` の `relative_credential_root_is_refused_before_launch`: Red を維持した（期待は弱めていない）。
  - 正規入口 `credential_root_from`（`src/mcp/exec.rs:80`、呼出しは `src/main.rs:47`）は、相対 path の `XDG_STATE_HOME`・`HOME` を使わず、絶対 path の値が無ければ None を返す。既存の `tests/credential_root.rs` がこれを見ており、seed の作業 tree で 4 件 pass（`target/t137-credential_root-b2jxbq.log`）。
  - 観測: `CredentialManager::new(Some(相対 path))` と `Runner::with_credentials(manager, Some(相対 path))` は相対の根を受け取り、`run_scoped` は Err を返さない（試験の失敗がこの観測）。
  - 正規入口では「相対の根を持つ Runner が起動前に拒否する」事と同等の拒否を確かめられないので、試験を置換していない。
- (4) `gitea_stdin_137.rs` と `gitea_scope_e2e` は #112/#47/#96 の合流後まで実施しない（着手していない）。
- commit: seed `7afd001`（(2)(3) と 7 章の追記）、試験専用 `a4df4c8`（`target_key_137.rs` を seed と同じ内容へ）。どちらも push 済み。

### 合否（固定 SHA `7afd0018a74d1b37755a261fe0faf080b13e565d`、基点は固定候補 `f1e2b48`、macOS、`--test-threads=1`、各 1 回。ログは `repo/test-137-seed/target/t137-<名前>-rerun-7afd001.log`）

| file | 結果 |
|---|---|
| `credential_scope_137_seed` | 4 passed / 0 failed |
| `exec_project_env` | 1 passed / 1 failed（`relative_credential_root_is_refused_before_launch`。(1)） |
| `sandbox_credential_scope` | 1 passed / 0 failed |
| `target_key_137` | 7 passed / 0 failed |
| `gitea_stdin_137` | 0 passed / 1 failed（`a_missing_or_invalid_stdin_is_refused_without_host_fallback`。`invalid_input` にならない。(4)） |

### 基点 `9cac5c6` 単独（試験専用の worktree。`target_key_137.rs` を seed の内容にした状態で実測）

- `credential_scope_137_seed`・`exec_project_env`・`sandbox_credential_scope`・`gitea_stdin_137` は compile できない（E0432・E0433・E0599・E0277。ログは `repo/test-137-testonly/target/t137-testonly-base-9cac5c6-<名前>-build-b2jxbq.log`）。
- `target_key_137` は build が通り、0 passed / 7 failed（登録が `exit_code: 2` で完了しない、未登録の background が誤りにならない）。

### 未実施・未検証

- (4) `gitea_stdin_137` の修正と `gitea_scope_e2e`（#112/#47/#96 の合流後）。
- 各試験は 1 回の実行だけ。Linux・CI では実行していない。
- 候補の API が base へ入った後の rebase と再実行。
- この章の追記の commit の後は、試験を実行し直していない（追記は文書だけ）。

### 次に再開する手順

1. draft PR の番号と状態は `gh pr list --head test/137-credential-scope-testonly --state all` で確かめる（merge・Close はしない）。
2. #112/#47/#96 が合流したら、`repo/test-137-testonly` を新しい base へ rebase し、5 file を `cd packages/superbash && cargo test --no-fail-fast --test <名前> -- --test-threads=1` で実行する。その後に (4) と `gitea_scope_e2e` に着手する。
3. (1) は、相対の根の拒否を製品のどこで行うかの仕様が決まるまで Red のまま置く（Board の判断待ち）。

### draft PR #153 と issue #137 の連結（2026-12-31 追記。最新）

- draft PR #153 を作成した: https://github.com/agent-hand/superbash/pull/153 （base `integration/80-06-credential-manager`、head `test/137-credential-scope-testonly`、OPEN、draft。merge・Close はしていない）。
- 作成時の head は `c52495d`。この追記の commit で head は進む（文書だけ）。試験 5 file は固定 SHA `7afd001` と差分 0 行。
- **未達**: issue #137 との正式な連結（Development）は付いていない。
  - 本文の先頭に `Closes #137` を書いたが、PR #153 の `closingIssuesReferences` は空（base が既定 branch `main` でない）。
  - API の `createLinkedBranch`（既存の branch `test/137-credential-scope-testonly` を指定）を 1 回実行し、`linkedBranch: null` が返った。`gh issue develop --list 137` は空のまま。再試行はしていない。
  - issue #137 の `closedByPullRequestsReferences` は PR #140 だけ（PR #140 の連結は ConnectedEvent で付いている）。
- PR #140（head `0e9754d`、OPEN）は変更していない。

### 次に再開する手順（連結）

1. issue #137 または PR #153 の画面の Development 欄から、PR #153 を issue #137 へ手で連結する（権限のある人の操作。Board へ依頼済みかは Board への報告で確かめる）。
2. 連結の確認: `gh pr view 153 --json closingIssuesReferences` に 137 が出る事。

### issue #137 との連結が付いた（2026-12-31 追記。bb-tan1ch。最新。上の「未達」は古い状態）

- Board の指示 bb-tan1ch に従い、GraphQL の `addCloseIssueReferences(issueId, pullRequestIds)` を 1 回実行した（issue #137、PR #153）。エラーなしで返った。
- 読み戻しで双方を確認した。
  - PR #153 の `closingIssuesReferences`: 137
  - issue #137 の `closedByPullRequestsReferences`: PR #140（OPEN）と PR #153（OPEN、draft）
- 実行時の PR #153 の head は `d8b3235`。この追記の commit で head は進む（文書だけ）。
- `createLinkedBranch` は再試行していない。`gh issue develop --list 137` の linked branch は付けていない。
- PR #153 は OPEN・draft のまま。merge・Close はしていない。issue #137 は OPEN。
- PR #140（head `0e9754d`、OPEN）は変更していない。製品と試験の code は変更していない。
- Red 2 件（`exec_project_env::relative_credential_root_is_refused_before_launch`、`gitea_stdin_137::a_missing_or_invalid_stdin_is_refused_without_host_fallback`）は維持している。

### 残作業と次に再開する手順（最新）

1. 連結の手順は不要になった（上の「次に再開する手順（連結）」は古い状態）。
2. #112/#47/#96 の合流後に、`gitea_stdin_137` と `gitea_scope_e2e` を実施する。
3. 候補の API が base `integration/80-06-credential-manager` へ入った後に、`test/137-credential-scope-testonly` を rebase し、試験 5 file を再実行する。
4. 未実施: Linux・CI での実行、複数回の実行。

## 9. `gitea_stdin_137` の対照の修正と draft PR #186（2026-12-31 追記。Board の指示 bb-vv2mtl・bb-6lkauw・bb-79dui0。最新）

8 章までの `gitea_stdin_137` の記述（「合流後まで実施しない」）は古い状態。この章が最新。対象 branch は `test/137-credential-scope-test-fix`（worktree `repo/test-137-credential-scope-test-fix`、base `integration/80-06-credential-manager` = `c11f098`）。製品の code は変更していない。

### 実施した事

- `packages/superbash/tests/gitea_stdin_137.rs` だけを変更した（試験の commit は `eb6fd7c` と `7503fcf`。固定 SHA は `7503fcff1fdaf18de3e75963eb5fede7c7fe9bf9`、blob `02141a5`）。この章の追記の commit で head は進む（文書だけ）。
  - 直接起動（`SUPERBASH_PROJECT_STATE` 無しで葉の `cli.mjs` を起こす）の期待を、host の認証への fallback から、拒否へ変えた: 終了 code 4、`gitea repo create: 登録済みの資格情報を使えない（invalid_input）` の一致、合成の秘密の非露出、合成の git の呼出し 0、API への request 0。
  - レビュー指摘の最小修正: API 0 件の判定は、直接起動の後に目印の request を送り応答を読み終えてから数える／`git_calls` は記録の file が無い時だけ 0 回とし、他の読取りの失敗は試験の失敗にする／probe に読み書きの timeout を付け、応答の読取りの失敗を無視しない／冒頭の doc comment の文を直した。
  - server 側（`// server からの起動（Runner 経由）` から末尾）は `eb6fd7c` とバイト同一（shasum の比較）。`eb6fd7c` の同じ範囲は、起点とバイト同一である事を読取りレビューで確認している。
- 通常 push した（force なし）。draft PR #186 を作成した: https://github.com/agent-hand/superbash/pull/186 （base `integration/80-06-credential-manager`、OPEN、draft。merge・Close はしていない）。
- issue #137 との連結: 本文の `Closes #137` だけでは `closingIssuesReferences` が空だったので、GraphQL の `addCloseIssueReferences` を 1 回実行した。読み戻しで、PR #186 の `closingIssuesReferences` に 137、issue #137 の `closedByPullRequestsReferences` に PR #186（OPEN、draft）が出た。issue #137 は OPEN。

### 合否（対象は `gitea_stdin_137` の 1 試験、macOS、各 1 回。試験の blob `02141a5`）

| 製品 | 結果 | log（作業 dir の `.scratch`、repo の外） |
|---|---|---|
| `eee3479`（#112 の葉を含む既存の合成） | Green（1 passed・0 failed） | `sb137-fix2-ref-run.log` |
| 起点 `c11f098` | Red（既知）。213 行、直接起動が exit 1（期待 4）、合成の API へ `GET /user` が届く | `sb137-fix2-base-run.log` |

- 起点側は 1 回目に Green と出たが、無効な測定として捨てた: target を `eee3479` 側と共有していて、log に `Compiling` が無く、参照側で build した試験 binary を再利用した。試験 file を touch して build し直した 2 回目（`Compiling` が起点側の path）が上の Red。
- 修正前の blob `f8f094f`（`eb6fd7c`）の実測: `eee3479` で Green、`c11f098` で Red（199 行、同じ理由）。起点のままの試験は `c11f098` で Red（server 側 224 行、`SUPERBASH_CREDENTIAL_ROOT が無い`。原因の code は読んでいない）。

### 既知の Red の依存

- 起点の葉 `packages/commands/src/gitea/lib/gitea.ts` の `fetchToken` は、印の無い直接起動で `git credential fill` の password を使う。除く commit は `97eba99`（#112、`origin/feat/112-gitea-use`。起点を含まない枝）。この branch は製品を取り込まない。

### 未実施・未検証

- 他の試験（共通 14/19 を含む）・workspace 全体・clippy の実行。試験の差分は 1 file だけ。
- Linux・CI での実行、複数回の実行。
- 修正後の blob の差分に対する、別の担当の読取りレビュー（指摘を受けた修正の後は未実施）。

### 次に再開する手順

1. #112 の葉（`97eba99` を含む）が base へ入った後、この branch を rebase し、`cargo test -p superbash --test gitea_stdin_137` が Green になる事を確かめる。複数の worktree で target を共有する時は、試験 file を build し直させる。
2. merge・Close・draft の解除は Board の指示を待つ。
