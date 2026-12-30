# 引継ぎ: #137 新 T3「変更後の試験」（合成 seed・合成の葉の版）

- branch: `test/137-credential-scope-seed`（worktree `repo/test-137-seed`）
- 基点: #96 の固定候補 `f1e2b48860b95630b952338022ddf4f498a70ece`（`candidate/96-adr-0001-command-key`。product は `0c3c8610e3f4c84a809dfaf93fe721d01ebf2da1`）
- 指示: Board の instruction `bb-6nqrqw`（sam-http 由来）
- 関連: 基点 Red は branch `test/137-credential-scope`（worktree `repo/test-137-scope`、`docs/handoff-137-credential-scope-test.md`）。旧 target 軸の試験は PR #140（`repo/test-137`、head `0e9754d`）。

## 1. 状態（2026-12-31。最新）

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
