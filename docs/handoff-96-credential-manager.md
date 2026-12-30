# 引継ぎ: #96 共通 CredentialManager の実装

- worktree: `repo/impl-96`、branch: `feat/96-credential-manager`。変更は全て未 commit・未 push。
- 固定の試験: `packages/superbash/tests/credential_manager.rs`（#97 の固定版 `550b5079` と同一。blob `510257a7`。変更しない）。
- 指示: Board `bb-8prl94`（本体）、`bb-kuc06t`（追加。`register.credentialRef` の受入を #47 と #89 共通契約に沿って揃える。個別コマンドを旧仕様へ戻さない）。

## 2026-12-31 第 1 版（古い状態。最新は下の第 2 版）

### 実施内容

- `src/credential.rs`（新規）: `ScopeId { Session, Project }`、`CredentialError { NotRegistered, StoreFailed }`（`code()` は `not_registered` / `store_failed`）、`CredentialManager`（`new(root)`・`put`・`get`）、`DEFAULT_TARGET_KEY = "default"`。
- `src/config.rs`: `TargetBinding { credentialRef, targetArg? }`、`RegisterDef.credentialRef`、`check_credentials`。
- `toolconfig.schema.json`: `definitions.targetBinding`、`register.credentialRef`。`command`・`subcommand` の `properties` から `targetBinding` への `$ref` を足した（この版で修正。足す前は定義だけで参照が 0 件で、誤った形の `targetBinding` が schema を通っていた）。
- `src/mcp/exec.rs`: `Runner::with_credentials` / `credentials()`、`start_background_scoped_stdin`、`credential_deny`（sandbox で保存の根を読めず・書けなくする）。
- `src/mcp/server.rs`: `register_submit` は scope 判定 → 登録コマンドの stdin に `{op:begin,input,context}` → stdout が completed の時だけ `put` を 1 回。葉の実行は `targetBinding` が在る時に `get` して stdin へ 1 行の JSON。
- `src/mcp/http.rs`・`apps.rs`・`sandbox.rs`・`main.rs`・`lib.rs`: 上の配線。

### 確認できた事実（実測）

- `cargo test --no-fail-fast`（schema の `$ref` を足す前に実行）: `credential_manager` は 15 passed / 1 failed。他の全 suite は通過（lib 64 件、`gitea_scope_e2e` 2 件を含む）。
- `cargo fmt --all -- --check` は exit 0、`cargo clippy -p superbash --all-targets -- -D warnings` は exit 0（どちらも schema の `$ref` を足す前。その後の変更は JSON だけ）。
- schema の `$ref` を足した後: `static_checks`・`consumer_schema`・`toolset_spec` は通過。既存 fixture の toolconfig 7 件は schema を通る。
- `register.credentialRef: "gitea"` の受入（合成の toolconfig 8 件を `tests/consumer-schema/check.mjs` と `ToolConfig::load` の両方に通した）:
  - 通る 3 件（`gitea` を結ぶ形、`credentialRef` の無い形、`targetArg` の無い `targetBinding`）: schema も config も通す。
  - 拒否する 5 件（`register.credentialRef` が空・数値、`targetBinding.credentialRef` が空・欠落、`targetBinding` の未知の key）: schema も config も拒否。
  - 測っていない: 葉でない要素に書いた `targetBinding`（config は `check_credentials` で拒否する実装。schema 側の扱いは未検証）。

### 失敗している試験（未解決）

- `t40_sandbox_denies_writes_to_the_root`: 749 行目の assert（登録コマンドの記録の行数）で失敗。
- 記録の場所だけを `/tmp` に替えた一時の写しでは通った（`rootWrite=false`、`rootRead.files=0`、`envHasRoot=false`）。一時の写しは削除済み。
- 固定の試験は記録を `target/tmp/<name>/record` に書く。fixture の tool に sandbox の項が無く、`--sandbox` の既定の書込み許可にその dir が入っていないため、記録が 0 行になる、と見ている。
- 固定の試験は変えていない。実装側で記録の dir を書けるようにする変更もしていない。どちらで直すかは Board・Sam の判断待ち。

### #47（SB-47-registration-state、`repo/impl-47`）との調整（2026-12-30 に合意）

- `config.rs`: 型と serde の key 名は双方で同じ。統合の時は #47 の `validate_registration` を残し、#96 の `check_credentials` を落とす。
- `toolconfig.schema.json`: #47 は変更していない。#96 の差分を正とする。
- `exec.rs`: #47 は `BoundedOutcome`・`command_registration`・`run_registration_bounded`・`pump_capped` の追加と `use` 2 行。関数名は重ならない。`use` の行と `impl Runner` 内の挿入位置は近接し得る。
- `put`: #47 の `registration.rs` は `put` を呼ばない。統合の時は server が `StoreJob` を受けた 1 か所で `put` を呼ぶ形へ寄せる。統合までは #96 の `server.rs` の呼出しを残す。`put`・`get`・`credentials()` の署名は #47 へ送信済み。

### 変更ファイル

- 変更: `packages/superbash/src/{config.rs,lib.rs,main.rs,sandbox.rs}`、`packages/superbash/src/mcp/{apps.rs,exec.rs,http.rs,server.rs}`、`toolconfig.schema.json`。
- 新規: `packages/superbash/src/credential.rs`、この文書。
- index に在るだけ（内容は固定版のまま）: `packages/superbash/tests/credential_manager.rs`。

### 未実施・未検証

- commit・push・PR。
- schema の `$ref` を足した後の全体の `cargo test`（関連の 3 suite だけ再実行した）。
- 旧 `gitea_scope_e2e` はこの branch で変更していない（現状は 2 件通過）。共通統合の時の独立試験側の課題として残す。
- `put` の回数を直接数える内部の試験は無い。
- #47 との実際の統合（merge・rebase）。

### 残作業・阻害要因

- `t40_sandbox_denies_writes_to_the_root` の直し方の判断（Board・Sam へ照会済み、回答待ち）。

### 再開の手順

1. `check_messages` で Board（`bantou-board`）・`sam`・SB-47 の返信を読む。
2. t40 の判断に従う。固定の試験側を直す判断なら #97 の担当の更新を待って取り込み、実装側で直す判断なら指示された範囲だけを変える。
3. `cd packages/superbash && cargo test --no-fail-fast`、`cargo fmt --all -- --check`、`cargo clippy -p superbash --all-targets -- -D warnings` を取り直す。
4. 全件通過を確かめてから commit し、この文書を更新する。

### 基点

- この版を書いた時の HEAD: `0ab2d5d docs: GitHub App credential registration specification (#100)`（`git log --oneline -n 1`）。

## 2026-12-31 第 2 版（古い状態。最新は下の第 3 版）

### Board の判断（`bb-ecuc30`、sam-http 由来）

- T40 は判断 (a)。記録用の fixture 自身の書込み口だけを正規の sandbox 定義で許すか、既に許可済みの `/tmp` の専用の記録先へ変える。credential root とアクセス禁止の検査対象は許可しない。製品側の sandbox 許可は緩めない。
- fixture の修正は #97 の独立試験の作者の別枠（Sam が引継ぐ）。実装担当（#96）は固定の試験を変更しない。
- 現差分を commit・PR 提出へ進める。T40 は fixture 修正の後に 1 件だけ再実行する。全件の完走は #47 統合の時。試験の反復はしない。

### この版で行った事

- 第 1 版の後に始めた全体の試験の取り直しは、上の指示で取り消した。schema の `$ref` を足した後の全体の `cargo test`・fmt・clippy は未実施（その後の変更は `toolconfig.schema.json` と文書だけ。`static_checks`・`consumer_schema`・`toolset_spec` は通過済み）。
- 固定の試験 `packages/superbash/tests/credential_manager.rs` は commit に入れない。PR #116（`test/97-credential-manager`、base `develop`）が同じ path を足すため、複製を入れると #97 側の fixture 修正と衝突する。index から外し、worktree には untracked のまま残している（内容は `550b5079` と同一）。
- この branch 単体では `credential_manager` の試験は走らない。#116 を取り込んだ状態で走らせる。

### #47 との重複解消の合意（確定。詳細は第 1 版の同名の節）

- `config.rs`: 統合の時は #47 の `validate_registration` を残し、#96 の `check_credentials` を落とす。型と key 名は同じ。
- `toolconfig.schema.json`: #96 の差分を正とする。
- `exec.rs`: 関数名の重なりは無い。`use` の行と `impl Runner` 内の挿入位置が近接し得る。
- `put`: 統合の時は server が `StoreJob` を受けた 1 か所へ寄せる。統合までは #96 の `server.rs` の呼出しを残す。

### 残作業

- #97 側の fixture 修正の取込みの後、`cargo test --test credential_manager t40_sandbox_denies_writes_to_the_root` の 1 件だけを再実行する。
- #47 統合の時に `cargo test --no-fail-fast`・fmt・clippy を全件走らせる。
- 葉でない要素の `targetBinding` を schema がどう扱うかは未検証。
- `/tmp/sb96-target` が残っている（中身と由来は未確認。消していない）。

### 再開の手順

1. `check_messages` で Board・`sam`・SB-47 の連絡を読む。
2. #116 の更新を取り込み、上の 1 件を再実行する。
3. 結果をこの文書と Board へ記録する。

## 2026-12-31 第 3 版（古い状態。最新は下の第 4 版）

### 実施内容

- 実装の差分を commit `fb19024`（`feat: 共通の資格情報管理と実行時の受渡しを足す (#96)`）にし、`origin/feat/96-credential-manager` へ push した。
- PR #132（base `develop`）を作成した: https://github.com/agent-hand/superbash/pull/132
- 固定の試験 `packages/superbash/tests/credential_manager.rs` は commit に入れていない（worktree に untracked で残る。内容は `550b5079` と同一）。

### 検証の状態（第 2 版から変化なし）

- commit の後に試験・fmt・clippy は走らせていない（Board `bb-ecuc30` の「試験の反復なし」）。
- 最後の全体の実行は schema の `$ref` を足す前で、`credential_manager` 15 passed / 1 failed、他の suite は通過、fmt・clippy は exit 0。`$ref` の後は `static_checks`・`consumer_schema`・`toolset_spec` だけ通過を確認した。
- `t40_sandbox_denies_writes_to_the_root` は失敗のまま（#97 側の fixture 修正待ち）。
- PR の CI: repo に `.github/workflows` は無い。

### 残作業・再開の手順

- 第 2 版の「残作業」「再開の手順」のまま。PR #132 のレビューの指摘が来たら、この branch で対応する。

## 2026-12-31 第 4 版（古い状態。最新は下の第 5 版）

### 確認できた事実

- PR #132 は OPEN、mergeable は MERGEABLE、mergeStateStatus は CLEAN（`gh pr view 132` で読んだ）。レビューの判定はまだ無い。
- SB-97（#97 の試験担当、peer `7pjvtqdl`）から、Board 指示 `bb-73dvp6` に基づく T40 fixture の限定修正の連絡を受けた。内容: `--sandbox` の試験の記録 dir を `target/tmp/<name>/record` から `/tmp/superbash-test-97/<name>/record` へ移す。期待値は変えない。`repo/impl-96` の未追跡の `packages/superbash/tests/credential_manager.rs` を修正版で上書きし、`cargo test -p superbash --test credential_manager t40_` を 1 回実行する、との事。差し支えなしと返信した。
- 上書きの後の未追跡 file は blob `ec2a924b`（固定版 `550b5079` は `510257a7`）。差は 30 行で、読んだ範囲では `sandbox_record_dir` の追加、`try_root` の時の記録 dir の切替、保存の根が `/tmp` 類の中に無い事の assert。
- `/tmp/superbash-test-97` が在る。

### 未検証・未実施

- 修正版での `t40_sandbox_denies_writes_to_the_root` の結果は未確認（SB-97 の実行結果と固定 SHA が未着。#96 側では実行していない）。
- 第 3 版の未実施の項目（commit の後の全体の試験・fmt・clippy、#47 との統合）はそのまま。
- 追跡 file はこの版で変えていない（この文書だけ）。

### 再開の手順

1. `check_messages` で SB-97 の結果と固定 SHA を読む。
2. 結果が通過なら、Board `bb-ecuc30` の「1 件だけ再実行」を #96 側で重ねるかを結果を見て決め、Board と `sam` へ報告する。失敗なら panic の行と記録の行数を SB-97 から受け取り、製品側の sandbox 許可を緩めない範囲で原因を切り分ける。
3. 結果をこの文書へ足す。

## 2026-12-31 第 5 版（古い状態。最新は下の第 6 版）

対象: branch `feat/96-credential-manager`、worktree `repo/impl-96`、PR #132。

### 実施内容

- Board 指示 `bb-l1tj22` を受領し、`packages/superbash/src/credential.rs` だけを直した（commit `689544f`、push 済み）。
  - `stays_inside`（canonicalize の比較）と `tighten_below_root` を外し、`walk_below_root` に替えた。root の下を 1 段ずつ `symlink_metadata` で確かめ、symlink と directory でない物は `store_failed`。作成（0700）と chmod は、その段を確かめた後にだけ行う。root 自身は設定された path として信頼し、権限は変えない。
  - 既に在る record が symlink・通常 file でない物なら、保存・読取りとも `store_failed`。
  - rename の後の path 経由の chmod を外した（一時 file を 0600 で作って rename する）。
  - 読取りで途中の段が無い時は `not_registered`。
  - 内部の試験を 2 件足した: `project_symlink_below_root_is_refused_and_outside_dir_is_untouched`、`project_symlink_to_another_scope_or_target_is_refused`。
- SB-97 から T40 fixture の修正の結果を受け取った（試験 code `07f156d`、当時の PR #116 head `b4f915e`、t40_ 2 件が通過）。
- SB-97 が Board `bb-j5e0an` で T40 の記録 dir を一意の temp dir へ替える再修正を行う。全体の試験の間は上書きを待ってもらい、終了後に「上書き可」を送った。

### 確認できた事実（commit の前の worktree で実測。commit の内容は同じ）

- `cargo test --no-fail-fast`: 全 suite が通過、失敗 0（lib 66 件、`credential_manager` 16 件、`sandbox` 7 件、`sandbox_credential_scope` 1 件、`gitea_scope_e2e` 2 件を含む）。macOS の sandbox-exec。
- その時の未追跡の `packages/superbash/tests/credential_manager.rs` は blob `ec2a924b` で、`07f156d` の版と同一。
- `cargo fmt --all -- --check` 終了 0、`cargo clippy -p superbash --all-targets -- -D warnings` 終了 0。
- local・origin・PR #132 の head が `689544f` で一致。PR #132 は OPEN、MERGEABLE、CLEAN。

### 未実施・未検証

- Linux（bwrap）での試験。
- SB-97 の再修正版（一意の temp dir）での `credential_manager` 16 件。新しい固定 SHA は未受領。
- commit `689544f` の後の全体の試験の取り直し（内容は試験した worktree と同じ）。
- #47 との統合（`config.rs`・`exec.rs` の重なり。合意済みの方針は第 3 版）。
- `walk_below_root` は確認と操作が別の system call で、その間に段を差し替える競合は防いでいない（fd を基準にした openat 系の実装ではない）。Board へ報告済みの残る限界。

### 変更 file（この版）

- `packages/superbash/src/credential.rs`（`689544f`）
- この文書

### 再開の手順

1. `check_messages` で SB-97 の新しい固定 SHA と Board の返答を読む。SB-97 の連絡が届くまで `repo/impl-96` で cargo を走らせない。
2. 届いたら、未追跡の試験 file の blob を固定 SHA と比べ、`cargo test -p superbash --test credential_manager` を 1 回走らせる。
3. 結果を Board と `sam` へ報告し、この文書へ足す。

## 2026-12-31 第 6 版（最新の状態。Board bb-5m4vx0 の後、担当終了の時点）

対象: branch `feat/96-credential-manager`、worktree `repo/impl-96`、PR #132。

### 実施内容

- Board 指示 `bb-5m4vx0`（`sam-http` 由来）を受領した。内容: 固定 `689544f` の `credential.rs` を候補として承認。openat 系の実装は今は足さない。その限界と Linux 未検証を明記する。#97 の最終固定 SHA が届いたら fixture T40 だけを確かめ（全件の重複実行なし）、PR #132 の固定を保全し、最終報告して担当を終える。#47 との統合での全件の完走と merge / close は Sam 側。
- SB-97 から最終固定 SHA を受け取った: 試験 code `9a39d959b49e986d373c0cf255caf38b4c22847a`、PR #116 head `32acb139630521a2af12bd28052f927cebfb35dc`（head は docs だけの commit と SB-97 が連絡）。
- `repo/impl-96`（HEAD `595853e`）で `cargo test -p superbash --test credential_manager t40_` を 1 回だけ走らせた。

### 確認できた事実

- 未追跡の `packages/superbash/tests/credential_manager.rs` の blob は `22cb88b2`。`9a39d95` の版、`origin/test/97-credential-manager`（`32acb13`）の版と同一。
- `t40_` は 2 passed / 0 failed / 14 filtered out（`t40_root_and_secret_are_not_in_env_or_argv`、`t40_sandbox_denies_writes_to_the_root`）。macOS の sandbox-exec。
- 実行の前後とも `/tmp` の `superbash-test-97-` で始まる物は 0 個。
- 実行の時点で PR #132 は OPEN、MERGEABLE、CLEAN、head `595853e`。`689544f` の後の commit は docs（この文書）だけ。

### 未実施・未検証

- `9a39d95` の版での `credential_manager` 16 件の全件（Board 指示で重複実行をしない。全 16 件が通ったのは `07f156d` の版。`9a39d95` で確かめたのは `t40_` の 2 件だけ）。
- Linux（bwrap）での試験。
- #47 との統合と、統合後の全件の完走（Sam 側）。
- merge / close（Sam 側。この担当では行っていない）。

### 残る限界（Board が今回は対応しないと判断）

- `walk_below_root` は確認と操作が別の system call。同一 OS ユーザーが、その間に段を差し替える競合は防いでいない（fd を基準にした openat 系の実装ではない）。Board `bb-5m4vx0` は、これを既存の契約（server 所有 0700、sandbox は root を拒否）を越える脅威とし、今は実装を足さないとした。

### 変更 file（この版）

- この文書だけ。code の変更は無い。

### 再開の手順

1. この担当（SB-96）は終了。続きは #47 との統合の担当または Sam が行う。
2. 統合の時は、`packages/superbash/tests/credential_manager.rs` を `9a39d95` の版（blob `22cb88b2`）にして、`cargo test --no-fail-fast` を全件走らせる。`config.rs`・`exec.rs` の重なりの方針は第 3 版を見る。
3. Linux（bwrap）で同じ試験を走らせる。
4. `repo/impl-96` の未追跡の試験 file は SB-97 が置いた物で、この branch には commit していない（正本は PR #116）。
