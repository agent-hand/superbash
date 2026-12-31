# #47（ADR 0001 の登録側）と #96 候補の結合の記録

作成: 2026-12-31。Board 指示 bb-ttgbf3（実測）と bb-cihtaj（保全）による。

この枝は保全用の候補で、試験は Red が残っている。merge・PR・Close の対象では無い。

## 対象

- #47 側: `feat/47-adr-0001-registration` = `86651502`
- #96 候補の固定 SHA: `0c3c8610`（枝 `candidate/96-adr-0001-command-key` の祖先。枝の head `81a977e` との差は docs の commit 2 つだけ）
- merge-base: `0a170c1`
- 結合: `86651502` へ `0c3c8610` を merge した通常の merge commit（この文書を足した commit の 1 つ前）。結合の正確な差分は、その merge commit と各親との `git diff` で得られる。

## 衝突と解消（4 file・13 か所。`mcp/exec.rs` は自動 merge）

- `src/config.rs`（1）: 重複した `TargetBinding` を #47 側の 1 つにした。
- `src/credential.rs`（4）: 候補側の新 I/F（保存の軸は接続元キーと最上位 command 名）。#47 の試験専用の `put_calls`（`cfg(test)`）だけ載せた。
  - crate 内試験 `put_calls_counts_every_call_across_clones` は旧 I/F（`ScopeId::Session`・4 引数）だったので、新 I/F（3 引数、project だけ）に合わせた。衝突の外の手直しはこの 1 か所だけ。
- `src/mcp/apps.rs`（2）: `top_command` は候補側（解決で通った最上位）。`values` は `input` と重複するので足していない。
- `src/mcp/server.rs`（6）: 登録処理（`run_step`・store・caller・status・cancel）は #47 側。実行側の `get` と `credential_scope` は候補側。候補の `submit_credential`（旧登録入口）は載せていない。
- `tests/` は `86651502` と同一（独立試験は変えていない）。

## 決定（bb-cihtaj）

- 同一 top の制約（`credentialRef` を宣言した登録は、画面の要素と `submit.command` が同じ最上位 command の時だけ受ける）は外さない。この枝でも有効のまま。
- 旧 fixture（画面 `probe-x` が別の最上位 `probe-x-reg` へ送る）は新しい契約に合わない。同一 top の中の登録葉へ移す fixture の修正は #82 独立試験の担当へ依頼される（assert・否定・secret の条件は維持）。
- 制約を無効にした測定は合格に扱わない。
- `with_credential_root` を呼ぶ旧 fixture 3 本は #137 の担当。callback の外部 5 Red は #144／#149 の別残件。
- PR135 の旧 branch は保全。単体の旧 I/F へは戻さない。

## 実測（commit 前の結合 tree。同一 top の制約は有効）

- `cargo check`（lib・bin）: 成功。
- `cargo check --all-targets`: 独立試験 3 本が compile できない（`gitea_scope_e2e`・`exec_project_env`・`sandbox_credential_scope`。`Runner::with_credential_root` が無い）。候補の worktree 単体でも同じ 3 本が compile できない。
- 試験（上の 3 本を除く全 target を 1 回）: FAILED 46 本。
  - lib 101 passed / 24 failed
  - `register_step_screen` 0 / 1、`register_v12_input` 1 / 6、`register_v12_manifest` 5 / 1、`register_v12_secret` 0 / 9、`register_v12_state` 2 / 5
  - 他の target は全て ok（下の log）。
- Red の原因の切り分け:
  - 多くは旧 fixture が同一 top の制約で `invalid_input` に成る事による。
  - `register_v12_input` の T-44・T-45・T-47 と `register_v12_state` の T-23・T-59 は、callback URL の供給口が無い事による既知の Red（製品側の `Events::new` は 3 か所とも `None`）。この 5 本が制約と無関係に残る事は、制約を無効にした参考の測定で見た（合格の根拠にはしない）。
- #47 側 `86651502` 単体は lib が compile できない（`server.rs:356` の `put` が 3 引数、`credential.rs:115` は 4 引数）。単体との試験の比較は取っていない。

## 未実施・未確認

- compile できない独立試験 3 本は実行していない。
- 仮の `input.target` 比較と header 無しの拒否は変えていないが、個別の試験結果は上の Red に埋もれ、個別には確認していない。
- rustfmt・clippy は実行していない。

## 次の手順

1. #82 独立試験の候補（同一 top の fixture）が来たら、この枝の head へ 1 回だけ結合し、`cargo test --no-fail-fast` を 1 回実行する。
2. 結果と固定 SHA を Board と Sam へ報告する。

## 試験の log（commit 前の結合 tree）

```
# tree: HEAD 86651502b01fdcb7d132c12554b6329c1fa1b216 + MERGE_HEAD 0c3c8610e3f4c84a809dfaf93fe721d01ebf2da1（commit 前）
# cargo check（lib・bin）
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.97s
# cargo check --all-targets --keep-going
   1 error: could not compile `superbash` (test "exec_project_env") due to 2 previous errors
   1 error: could not compile `superbash` (test "gitea_scope_e2e") due to 1 previous error
   1 error: could not compile `superbash` (test "sandbox_credential_scope") due to 1 previous error
   4 error[E0599]: no method named `with_credential_root` found for struct `Runner` in the current scope
# cargo test --no-fail-fast --lib --bins --test apps --test box --test cachefix --test cli_args --test connection --test consumer_schema --test credential_root --test e2e --test exec_runner_path --test exec_runner --test fetch_sha --test generate_manifest --test gitfix --test mcp --test nested --test prepare --test project_scope --test register_step_screen --test register_v12_input --test register_v12_manifest --test register_v12_secret --test register_v12_state --test registration_callback_http --test sandbox_repo --test sandbox --test static_checks --test tools_list --test toolset_spec --test toolset --test wrapper 
     Running unittests src/lib.rs 
test mcp::server::register_v12_internal_tests::register_v12_internal_input_then_completed_puts_once ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_callback_wait_with_callback_url_waits ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_expiry_never_puts ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_cancel_never_puts ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_completed_puts_once ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_callback_wait_without_callback_url_fails_t26 ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_failed_never_puts ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t05_begin_completed_puts_once ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t30_failed_step_never_puts ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t23_cancel_after_callback_wait_never_puts ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t44_input_resubmit_waits_never_puts ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t45_input_rejections_never_put ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t43_input_step_never_puts ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t30_step_timeout_never_puts ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t30_invalid_step_responses_never_put ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t46_input_rejected_by_command_never_puts ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t47_other_connection_resubmit_never_puts ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t55_credentials_equal_to_password_never_put ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t53_password_step_completed_puts_once ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t55_failed_password_step_never_puts ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t55_pending_then_cancel_never_puts ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t55_pending_then_expiry_shows_no_password ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t59_other_connection_cancel_never_puts ... FAILED
test mcp::server::register_v12_internal_tests::register_v12_internal_t56_credentials_equal_to_plain_input_put_once ... FAILED
test result: FAILED. 101 passed; 24 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.47s
     Running unittests src/main.rs 
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/apps.rs 
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.66s
     Running tests/box.rs 
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.81s
     Running tests/cachefix.rs 
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.74s
     Running tests/cli_args.rs 
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
     Running tests/connection.rs 
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.75s
     Running tests/consumer_schema.rs 
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
     Running tests/credential_root.rs 
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/e2e.rs 
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.46s
     Running tests/exec_runner.rs 
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.51s
     Running tests/exec_runner_path.rs 
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/fetch_sha.rs 
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.67s
     Running tests/generate_manifest.rs 
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/gitfix.rs 
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.30s
     Running tests/mcp.rs 
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.40s
     Running tests/nested.rs 
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.45s
     Running tests/prepare.rs 
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.46s
     Running tests/project_scope.rs 
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/register_step_screen.rs 
test input_required_returns_uri_and_step_html ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.21s
     Running tests/register_v12_input.rs 
test input_resubmit_resumes_and_waits_t44 ... FAILED
test input_resubmit_rejections_t45 ... FAILED
test input_resubmit_from_other_connection_is_not_found_t47 ... FAILED
test input_rejected_by_command_fails_t46 ... FAILED
test begin_launches_once_with_begin_request_t05_t06 ... FAILED
test input_step_returns_input_required_t43 ... FAILED
test result: FAILED. 1 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.99s
     Running tests/register_v12_manifest.rs 
test server_process_does_not_load_package_code_t07 ... FAILED
test result: FAILED. 5 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.89s
     Running tests/register_v12_secret.rs 
test server_log_has_no_secret_t28_t29_t53_t54 ... FAILED
test password_step_completes_without_exposing_password_t53 ... FAILED
test failed_password_step_stops_launching_t55 ... FAILED
test credentials_equal_to_plain_input_are_accepted_t56 ... FAILED
test pending_then_cancel_stops_launching_t55 ... FAILED
test stderr_mark_is_not_exposed_t29 ... FAILED
test direct_result_has_no_token_t28 ... FAILED
test refused_calls_with_password_do_not_launch_t54 ... FAILED
test credentials_equal_to_password_are_rejected_t55 ... FAILED
test result: FAILED. 0 passed; 9 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.36s
     Running tests/register_v12_state.rs 
test cancel_from_other_connection_is_same_as_unknown_id_t59 ... FAILED
test invalid_step_responses_end_failed_t30 ... FAILED
test cancel_after_callback_wait_is_cancelled_t23 ... FAILED
test callback_wait_without_callback_url_fails_t26 ... FAILED
test failed_step_ends_failed_without_reason_t30 ... FAILED
test result: FAILED. 2 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.05s
     Running tests/registration_callback_http.rs 
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s
     Running tests/sandbox.rs 
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.46s
     Running tests/sandbox_repo.rs 
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.35s
     Running tests/static_checks.rs 
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
     Running tests/tools_list.rs 
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.00s
     Running tests/toolset.rs 
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s
     Running tests/toolset_spec.rs 
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/wrapper.rs 
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.34s
# 終了: 101
```
