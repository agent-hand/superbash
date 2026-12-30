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

## 2026-12-31 第 6 版（古い状態。最新は下の第 7 版。Board bb-5m4vx0 の後、元担当終了の時点）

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

## 2026-12-31 第 7 版（古い状態。最新は下の第 8 版。担当 SB-96-target-binding、Board bb-kxnw94・bb-6mcpy8 の後、Sam のレビュー待ちで中断）

- worktree: `repo/impl-96-tb`、branch: `feat/96-target-binding`、HEAD `0a170c1`（PR #132 の固定 SHA と同じ。この版で commit は無い）。
- 元の worktree `repo/impl-96`（`feat/96-credential-manager`）は変更していない。

### 実施内容

- 登録と実行の `targetKey` の一致を、Gitea・GitHub・npm の個別仕様と `0a170c1` の実装で照合した（読取りのみ。子の独立照合を含む）。
- Board `bb-6mcpy8` に従い、code は変更していない。案B（葉に対象の解決を問い合わせる起動）を、#89 に対する差分の提案として `docs/proposal-96-target-resolve.md`（208 行、未追跡）にまとめた。確定仕様の文書（`docs/specs/`）には混ぜていない。
- T3 の既存試験を実行した。

### 確認できた事実

- `targetBinding` は `credentialRef` と `targetArg` だけ（`config.rs` 85〜89 行）。Server は `targetArg` の実行引数の文字列をそのまま `targetKey` にする（`server.rs` 327 行〜）。
- 既存の宣言だけでは、3 provider とも登録と実行のキーは一致しない（表記が最初から同じ時だけ当たる）。Gitea は URL の正規化、GitHub は `owner/name` からの owner の取出と小文字化、npm は実行引数が path で package 名が無い事が不足。
- 葉の側は `SUPERBASH_PROJECT_STATE` の有無で分け、値では分けない（`packages/commands/src/gitea/lib/gitea.ts` 32 行）。wrapper は env が無い時に `missing` を置く（`run.js` 137 行、`dispatch.mjs` 33 行）。
- `check_credentials`（`config.rs` 410〜431 行）に、`register` と `targetBinding` の同居を断る検査と、`targetArg` のある葉を module のある tool に限る検査は無い。

### 試験の結果（実測。すべて `0a170c1`）

- `exec_project_env`: 1 passed。同期・background とも `SUPERBASH_PROJECT_STATE` が葉へ渡る。
- `credential_manager`（未追跡の複写、blob `22cb88b2`）: 16 passed / 0 failed。
- `gitea_scope_e2e`: 2 passed / 0 failed。
- `packages/commands` の `tests/publish.test.js`（`gitea: project scope` と `gitea credential register` の 3 件）: 3 passed / 0 failed。実行の前に `npm ci --ignore-scripts` を行った（`node_modules/` は `.gitignore` の対象）。
- 実行の後、`/tmp` の `superbash-test-` で始まる物は 0 個。

### 未実施・未検証

- 案B の実装（未承認。Sam のレビュー待ち）。T2/E2 の差異（文字列そのままの `targetKey`）は解消していない。
- background の否定の試験。`credential_manager.rs` の `exec_background` の呼出しは T-42（正常）と T-28（秘密の非露出）だけで、background で `not_registered`・`scope_unbound`・`scope_invalid` を確かめる試験は grep で見つからない。
- `credential_manager.rs` と `gitea_scope_e2e.rs` に `PROJECT_STATE`・`missing`・`fallback` の語は無い。MCP Server 経由で値が `missing` の時に stdin の資格情報の不足・不正を拒否する事を、直接に確かめる試験は見つからない。
- 実物の葉が、実行の時に stdin から資格情報を読む事。`packages/commands/src` で stdin を読むのは `gitea/lib/register.ts`（登録）だけで、実行の側の読取りは grep で見つからない。`projectToken` の取得元は読んでいない。
- `packages/commands` の試験の全件、`cargo test` の全件、Linux（bwrap）。

### 残作業・阻害要因

- 阻害: 案B は新しい I/F なので Sam の承認が要る。提案は区別のために env の印を足す形で、Issue #96 の「同名の新 env を増やさない」との関係も Sam の判断が要る。
- 不足試験の追加は独立担当（#97）の範囲。この担当は #97 の試験 code を変更しない。

### 変更 file（この版）

- `docs/proposal-96-target-resolve.md`（新規、未追跡）。
- この文書（追記、未 commit）。
- code の変更は無い。`packages/superbash/tests/credential_manager.rs` は SB-97 の物の未追跡の複写で、commit しない。

### 再開の手順

1. agent-messenger で Board（`bantou-board`）の返信を `check_messages` で読む。
2. 案B が承認された時: `docs/proposal-96-target-resolve.md` の型のとおりに `server.rs`（`targetKey` の決定）、`exec.rs`（解決の起動）、`dispatch.mjs`、`config.rs`（`check_credentials` の 2 つの検査）、葉の解決を実装し、`cargo test -p superbash` と `packages/commands` の試験を走らせる。
3. 承認されない・変更の時: 指示された型へ提案文書を直し、code は承認まで変更しない。
4. 提案文書とこの追記の commit は、Board の指示を受けてから行う。

## 2026-12-31 第 8 版（最新の状態。担当 SB-96-target-binding、Board bb-153vt1 の後、担当停止の時点）

- worktree: `repo/impl-96-tb`、branch: `feat/96-target-binding`。
- Board `bb-153vt1` の許可: `docs/proposal-96-target-resolve.md` とこの文書だけを、docs-only で通常の commit・push をする。この版の追記はその commit に含める。commit の SHA は `git log -1 --format=%H -- docs/proposal-96-target-resolve.md` で確かめる（この文書には書けない）。
- 製品 code の変更は無い。draft の解除・merge はしていない。追加の調査・全件の試験はしていない（Board の指示）。

### 未承認の仕様案（Sam の判断待ち。実装しない）

`docs/proposal-96-target-resolve.md` の次の 4 点は、どれも未承認である。

- 解決の起動を区別する新しい env の印。
- 応答の `targets: string[]`。
- stdin の `op`。
- manifest の検査 2 つ（`register` と `targetBinding` の同居を断る／`targetArg` のある葉を module のある tool に限る）。

T2/E2 の差異（実行引数の文字列をそのまま `targetKey` にする。`server.rs` 327 行〜）は解消していない。

### #97 独立担当向けの不足試験（T/E。この担当は試験 code・既存 fixture を変更していない）

根拠は第 7 版の「未実施・未検証」。エラーの code 名は `server.rs` の現行の物に合わせる事。

| 番号 | T（試験する事） | E（合格の条件） |
|---|---|---|
| N-1 | `run_in_background: true` で、`targetBinding` のある葉を、その scope・対象に登録が無い状態で実行する | 結果は `not_registered`。葉の process は起きない（実行の記録が 0 件）。同期の実行と同じ code |
| N-2 | `run_in_background: true` で、scope が未確定の接続と、scope が不正の接続から、`targetBinding` のある葉を実行する | それぞれ `scope_unbound`・`scope_invalid`。葉の process は起きない。他の scope の資格情報が渡らない |
| N-3 | MCP Server 経由で、葉へ渡る `SUPERBASH_PROJECT_STATE` の値が `missing` の時に、stdin の資格情報が無い・型に合わない状態で葉を実行する（同期と background の両方） | 葉は拒否で終わる。host の既存認証（`git credential fill` など）を呼ばない（呼出しの記録が 0 件）。値ではなく env の有無で分かれる事を、値が `missing` 以外の時と同じ結果で確かめる |
| N-4 | 実物の葉（gitea）を Server 経由で実行し、stdin の 1 行の JSON の資格情報で API を呼ぶ | API の代わりの listener に届く request の認証が、stdin で渡した合成の値である。argv・env・出力にその値が無い |
| N-5 | 対象の違う登録（同じ `credentialRef`、別の `target`）がある状態で、登録の無い対象を指して実行する（同期と background の両方） | `not_registered`。別の対象の資格情報が渡らない |

- N-4 の前提は【未確認】: `packages/commands/src` で実行の時に stdin から資格情報を読む経路は grep で見つかっていない（stdin を読むのは `gitea/lib/register.ts` だけ。`projectToken` の取得元は読んでいない）。経路が無い時は、試験の前に実装の側の未達として Sam へ報告する。

### 再開の手順

1. この担当（SB-96-target-binding）は、固定 SHA と URL を Board へ報告して停止する。
2. 案B の採否は Sam が決める。承認された時は第 7 版の「再開の手順」2 から行う。承認まで code は変更しない。
3. 上の N-1〜N-5 は #97 の独立担当が試験にする。

## 2026-12-31 第 9 版（旧い状態。最新は第 10 版。担当 SB-96-target-binding、Board bb-bkbsgz・bb-xtypl7・bb-zszdf6 の後）

第 8 版までは古い状態。この版が最新。

### 実施内容

- #89 5.9 に合わせ、保存の根を tool の process へ渡さない最小修正を `packages/superbash/src/mcp/exec.rs` だけに入れた（5 insertions / 34 deletions）。`Runner::with_credential_root` と、sandbox の write へ scope dir を足す処理を除いた。
- Board bb-zszdf6（Sam の判断）に従い、専用の branch `candidate/96-no-credential-root-env` を `19c3188` から作り、`exec.rs` だけを局所 commit した。固定 SHA は `8999ca4eb7503fa385ab1690498f2489d3de7c0d`。push していない。
- PR #132 の本枝 `feat/96-target-binding` は local・origin とも `19c3188` のまま（commit の後に `git rev-parse` で確認）。
- #137 担当（SB-137-target-key-test）と #110 担当（SB-110-gitea-use-test）へ、下の旧 call サイトと fixture の差を agent-messenger で共有した。

### 確認できた事実（実測）

- `cargo check --lib --bins`: exit 0。warning / error の行なし。
- `cargo fmt --check`: exit 0。`cargo test --lib`: 66 passed / 0 failed。固定試験 `credential_manager`（未追跡の複写。commit しない）: 16 passed / 0 failed。compile できた他の試験 file は全て 0 failed。/tmp の残り 0 個。
- `cargo check --tests`: exit 101。E0599（`Runner` に `with_credential_root` が無い）で次の 3 試験が compile 不能。試験は変更していない。
  - `tests/sandbox_credential_scope.rs:58`
  - `tests/exec_project_env.rs:81` と `:87`
  - `tests/gitea_scope_e2e.rs:79`
- 上の 3 file は `repo/test-137`・`repo/test-110` の同名 file と内容が同じ（`diff -q`）。

### 旧 3 試験の fixture が期待している旧契約（新契約と合わない行）

- `exec_project_env.rs`: 37 行（fixture が `SUPERBASH_CREDENTIAL_ROOT` を stderr へ出す）、78〜84 行（決めた根の絶対 path が葉へ渡る事を期待）、86〜88 行（相対 path の根を起動の前に拒否）。75 行（根を決めない時は `root=<unset>`）は新契約と同じ向き。
- `sandbox_credential_scope.rs`: 1〜2 行の趣旨と 63〜79 行（自分の project の scope dir へ tool が書ける事、server が 0700 で作る事を期待）。81〜99 行（他の project の dir・根の直下・scope 無しでは書けない）は新契約と同じ向き。
- `gitea_scope_e2e.rs`: 76〜79 行（`with_credential_root(cred)` の Runner で gitea の葉を通す）。
- `packages/commands/tests/publish.test.js`: 612〜620・657〜675・706〜710 行が `SUPERBASH_CREDENTIAL_ROOT` を葉へ渡す。620 行は、根の env が無い時に葉の error がその名前を含む事を期待する。
- 葉の側 `packages/commands/src/gitea/lib/credential.ts:23` に `CREDENTIAL_ROOT_ENV` の定義が残っている。葉の code は変更していない。

### 未実施・未検証

- clippy は Finished の行までしか見ていない（warning の有無は未確認）。
- candidate の SHA で、Server 経由の実物の gitea の葉が project scope で動くかは未確認（葉は根の env を前提にした code が残る。stdin から資格情報を読む実行の経路は grep で見つかっていない）。
- 旧 3 試験の置換え・新契約の独立試験は未実施（この担当は試験を書かない。削除もしない）。
- 案B（対象キーの解決）は未承認のまま。実装していない。

### 残作業・阻害要因

- 承認済みの新契約の独立試験（#137・#110 の担当）が接合された後、合流の判断を Sam が行う。それまで candidate を PR #132 の本枝へ入れない。
- 製品の権限の緩和と試験の削除は禁止（bb-zszdf6）。

### 変更 file（この版）

- `packages/superbash/src/mcp/exec.rs`（`8999ca4`）
- `docs/handoff-96-credential-manager.md`（この追記。candidate branch の上の別 commit）

### 再開の手順

1. `repo/impl-96-tb` で `git switch candidate/96-no-credential-root-env`、`git log --oneline -3` で `8999ca4` を確かめる。
2. agent-messenger の `check_messages` で Board・#137・#110 の返信を読む。
3. 独立試験が届いたら、candidate の上で `cargo check --tests` と全試験を実行し、結果を Board へ報告する。合流の可否は Sam の判断を待つ。
4. 取り消す時: `git switch feat/96-target-binding && git branch -D candidate/96-no-credential-root-env`。

## 2026-12-31 第 10 版（最新の状態。Board bb-1lphw0 の後。ADR 0001 適合の候補）

第 9 版までの `targetKey`・`targetArg`・Session scope を前提にした記述は旧い状態である。管理キーの正本は ADR 0001 と `docs/specs/credential-key.md`（PR #148、`3793313`、MERGED）。

- worktree: `repo/impl-96-adr`。枝: `candidate/96-adr-0001-command-key`。基点: `e7f7c5d`（`candidate/96-no-credential-root-env`。marker `8999ca4` を含む）。
- product の commit: `0c3c861`。PR #132 の枝 `feat/96-credential-manager`（`0a170c1`）と既存の candidate は変更していない。

### 実施内容

- `credential.rs`: `put(scope, command_name, credentials)`・`get(scope, command_name)` にした。保存の軸は接続元キー（project）と最上位 command 名だけ。`DEFAULT_TARGET_KEY`・`target_key`・`Scope::Session`（memory の保存）を除いた。symlink の境界・原子的な保存・mode の扱いは基点の処理を残した。
- `config.rs`: `Resolved::Leaf` に `top`（解決で実際に通った最上位の要素）を足した。`targetBinding.targetArg` は宣言として読むだけで、保存先の決定には使わない。manifest の名前・schema は変更していない。
- `mcp/server.rs`: `credential_scope` は project の header だけを見る。無ければ `scope_unbound`、不正なら `scope_invalid`。MCP の session ID への fallback を除いた。通常実行は `get(scope, top.name)`、登録は `put(scope, plan.top_command, credentials)`。stdin の形 `{credentialRef, credentials}` は変更していない。`completed.target` は形だけ確かめ、保存先には使わない。
- `mcp/apps.rs`: `Submission.top_command` を足した（`submit.command` を `resolve` して得た最上位の名前）。`credentialRef` を宣言した登録で、宣言した要素の最上位と送信先の最上位が違う時は `plan_submit` が拒否する。`credentialRef` の無い登録は従来のまま。

### 確認できた事実（実測。`0c3c861` の tree）

- `cargo fmt -p superbash -- --check`: exit 0。`cargo clippy -p superbash --lib --bins -- -D warnings`: exit 0。
- `cargo test -p superbash --lib`: 67 passed / 0 failed（足した unit test `submit_top_command_is_resolved_top_and_other_top_is_refused` を含む）。
- 試験 target 24 件（compile できない 3 件を除く）: 全て exit 0・0 failed。最終の tree（`f1e2b48`、作業 tree の変更 0 件）で実行し直した結果である。同じ tree で `cargo test -p superbash --lib` は 67 passed / 0 failed。
- `packages/superbash/tests` の変更: 0 件。
- `packages/commands/.manifest/toolconfig.json` に `credentialRef`・`targetBinding`・`targetArg` の行は無い（grep 0 件）。`register` を持つのは `gitea` で、`submit.command` は `gitea credential register`。

### 未実施・未検証

- `exec_project_env`・`gitea_scope_e2e`・`sandbox_credential_scope` の 3 試験は compile できない（`Runner::with_credential_root` が基点 `e7f7c5d` の src に無い。今回の差分より前から在る）。実行していない。
- 承認済みの固定試験 `credential_manager`（第 9 版で 16 passed と書いた未追跡の複写）は、この worktree に無く、実行していない。旧い I/F（`put` の 4 引数・Session scope）を呼ぶ試験が新しい I/F で compile できるかは未確認。
- ADR 0001 の新契約の独立試験（#137 の担当の S1〜S7）は未接合で、未実行。
- 実物の gitea の葉を Server 経由で通す確認は未実施。実秘密・本番・Actions・merge は使っていない。
- clippy は `--lib --bins` だけ。`--all-targets` は上の 3 試験が compile できないので未確認。

### #47 担当と重なる箇所

- `mcp/server.rs` の `submit_credential`（登録の caller と `put` の呼出し）、`credential_scope`、`call` の中の `get` の呼出し。
- `mcp/apps.rs` の `Submission`（`top_command` の追加）と `plan_submit`。
- この枝では compile に要る最小の差分だけを入れた。登録の状態相関（`StoreJob`・owner の session ID）は `e7f7c5d` に無く、触っていない。#47 の枝（`feat/47-registration-with-96`、`17c8370`）へ合わせる時は、`put`・`get` の引数と `top_command` の出所を揃える。

### 残作業・阻害要因

- 旧契約の試験（`t36`〜`t38`・`t58`、`target_key_137.rs`、`gitea_target_137.rs`）の扱いは、#137 の担当と Sam 経由で調整する。この担当は試験 file を変更しない。
- 合流の可否は Sam の判断を待つ。PR #132 の本枝へは入れない。

### 変更 file（この版）

- `packages/superbash/src/config.rs`・`credential.rs`・`mcp/apps.rs`・`mcp/server.rs`（`0c3c861`）
- `docs/handoff-96-credential-manager.md`（この追記。別の commit）

### 再開の手順

1. `repo/impl-96-adr` で `git status --short --branch` と `git log --oneline -3` を見て、`0c3c861` を確かめる。
2. agent-messenger の `check_messages` で Board・#47・#137 の返信を読む。
3. 独立試験が届いたら、この枝の上で `cargo check -p superbash --all-targets` と全試験を実行し、結果を Board へ報告する。
4. 取り消す時: `git push origin --delete candidate/96-adr-0001-command-key`（push 済みの時）、`git worktree remove repo/impl-96-adr`、`git branch -D candidate/96-adr-0001-command-key`。

## 第 11 版（2026-12-31）: integration/80-06-credential-manager 向けの専用 PR の準備（Board 指示 bb-477ho8）

この節が最新の状態である。第 10 版までは過去の経緯として残す。

- worktree: `repo/impl-96-adr`。PR 用の枝: `feat/96-adr-0001-credential-manager`。確定済みの枝 `candidate/96-adr-0001-command-key`（`81a977e`）は動かしていない。
- product の commit は `0c3c861` のまま。`81a977e` からこの枝の head までの `packages/superbash/src` と `toolconfig.schema.json` の差は 0 件。

### 実施内容

- 向け先 `integration/80-06-credential-manager`（`9cac5c6`）を merge した（`c265dde`）。旧形式の `git merge-tree` では `config.rs` に衝突の印が 2 か所出たが、`git merge -X ours` は衝突 0 件で通り、`config.rs` と schema は `81a977e` と同じ内容になった。向け先から入った物は `docs/handoff-96-register-credential-ref-schema.md`・`docs/handoff-97-credential-manager-tests.md`・`packages/superbash/tests/credential_manager.rs` の 3 file。
- 未承認の旧提案 `docs/proposal-96-target-resolve.md`（targetKey の案 B）を、この枝からだけ外した。枝 `candidate/96-adr-0001-command-key` には残っている。
- 試験 file は変更していない（向け先との `packages/superbash/tests` の差は 0 件）。

### 検証の結果（merge 後の tree で実行）

- `cargo fmt -p superbash -- --check`: exit 0。
- `cargo clippy -p superbash --lib --bins -- -D warnings`: exit 0。
- `cargo test -p superbash --lib`: 67 passed / 0 failed。
- 試験 target 24 件: exit 0・0 failed。
- `credential_manager`（#97 の固定試験）: 1 passed / 15 failed。通ったのは T-58。14 件は登録が「送信先の command が別の最上位 command に属する」で拒否された。fixture は `probe-direct`（`credentialRef: probe`）の送信先が別の最上位 `reg-direct` で、利用側の葉 `probe-use` も別の最上位である（`credential_manager.rs` 174-208 行）。T-41 は「登録コマンドは 1 回起きる」が 0 回で失敗した。同じ拒否が原因かは、出力からは確認していない。
- `exec_project_env`・`gitea_scope_e2e`・`sandbox_credential_scope`: compile 不可（`Runner::with_credential_root` が src に無い）。未実行。

### 未実施・未検証

- `cargo clippy --all-targets`。
- ADR 0001 の独立試験（#137）との接合と実行。
- 実物の gitea の葉を Server 経由で通す確認（#47・#112 の接合の後）。
- 旧提案を外した後の tree での試験の再実行（外したのは文書 1 file だけ）。

### 残る具体差分（報告だけ。変更していない）

- `toolconfig.schema.json` の `targetBinding` の description に「対象（targetKey）は targetArg の名前の実行引数から決める」が残り、`register.credentialRef` の description に「葉の targetBinding.credentialRef と同じ名前で結ぶ」が残る。実装は保存先の決定に `targetArg` を使わない（`config.rs` 82 行の comment）ので、説明文が実装と合っていない。

### 次に再開する手順

1. この枝の draft PR の番号と head の SHA を、この文書の次の追記で確かめる。
2. 独立担当の fixture 修正（最上位の跨ぎ、#82）と旧 method の 2 file の修正が向け先へ入ったら、向け先を取り込み直して `credential_manager` と 3 試験を実行する。試験 file はこの枝で変更しない。
3. schema の説明文の扱いは Sam の判断を待つ。
4. PR #132（`feat/96-credential-manager`、旧候補）は merge・close・削除をしない。

### 第 11 版の追記（2026-12-31）: draft PR の作成

- draft PR #152 を作成した（https://github.com/agent-hand/superbash/pull/152）。base は `integration/80-06-credential-manager`、head は `feat/96-adr-0001-credential-manager`、作成時の head は `050946c`。この追記の commit で head は進む（`git log -1` で確かめる）。
- 本文は `Refs #96` で、issue #96 は閉じない。作成の直後、issue #96 は OPEN、PR #132 は OPEN・head `0a170c1` のままだった。
- 作成直後の mergeable は `UNKNOWN` だった。確かめ直した結果は Board への報告に書く。
- 上の「次に再開する手順」の 1 はこの追記で済んだ。2〜4 は残っている。

### 第 11 版の追記 2（2026-12-31）: PR 本文の修正と相互 link

- 上の追記の「本文は `Refs #96` で、issue #96 は閉じない」は古い。指示 `bb-477ho8` の原文は「Closes #96 の正式 PR 相互 link」なので、PR #152 の本文の 1 行目を `Closes #96` に替え、PR #132 を旧候補として保持する旨を足した。
- PR #132 に、#152 への link の comment を 1 件足した。PR #132 の merge・close・削除はしていない。
- PR #152 の mergeable・issue #96・PR #132 の状態の確かめ直しの結果は、Board への報告（`bb-477ho8` の reply）に書く。この文書には結果を書いていない。
- 残作業は上の「次に再開する手順」の 2〜4 のまま。

## 第 12 版（2026-12-31）: schema の description の修正と Development 参照（Board 指示 bb-lj7gu4）

この節が最新の状態である。第 11 版までは過去の経緯として残す。第 11 版の「残る具体差分」と「次に再開する手順」の 3（schema の説明文の扱いは Sam の判断を待つ）は、この節で済んだ。

- worktree: `repo/impl-96-adr`。枝: `feat/96-adr-0001-credential-manager`。PR #152（draft、base `integration/80-06-credential-manager`）。

### 実施内容

- `toolconfig.schema.json` の description を 3 か所だけ直した（commit `3b1f374cfb26e1c6b036c5039d4d5c7361ee317d`、1 file、3 行の入替え）。`targetBinding` の description、`targetBinding.properties.targetArg` の description（新しく足した）、`register.properties.credentialRef` の description である。
- 内容は ADR 0001 の D3 と `docs/specs/credential-key.md` 4.6 節（develop の `3793313`、PR #148 は MERGED）に合わせた。保存の軸は接続元キーと解決済みの最上位 command 名だけ、`credentialRef` は宣言で保存キーでは無い、`targetArg` は保存先の決定に使わない、と書いた。
- 公式の mutation `addCloseIssueReferences` を 1 回だけ実行した（issue #96 と PR #152。exit 0）。実行前、PR #152 の closingIssuesReferences は空だった。

### 確認できた事実

- 3 つの description を除いた JSON の構造は `97b5811` と同じだった（python の比較で True）。schema の shape・validation は変えていない。
- `97b5811..3b1f374` の変更 file は `toolconfig.schema.json` だけ。`81a977e` から `3b1f374` までの `packages/superbash/src` の差は 0 件。向け先との `packages/superbash/tests` の差は 0 件。
- 読み戻し: PR #152 の closingIssuesReferences は 96。issue #96 の closedByPullRequestsReferences は 132（OPEN、develop 向け）と 152（OPEN、draft）。issue #96 は OPEN、PR #132 は OPEN・head `0a170c1` のまま。

### 未実施・未検証

- 試験の再実行（指示で不要とされた）。`static_checks.rs` は schema を JSON として読む試験で、この commit の後は実行していない。
- draft の解除・merge・Close はしていない。
- push の直後、PR #152 の mergeable は `UNKNOWN` だった。確かめ直した結果は Board への報告（`bb-lj7gu4` の reply）に書く。
- 第 11 版の未実施の項目（`clippy --all-targets`、#137 の独立試験との接合、実物の gitea の葉の確認）は残っている。

### 残作業・阻害要因

- `credential_manager`（#97 の固定試験）の 15 件の Red は、独立担当の fixture 補正へ回す（指示 `bb-lj7gu4`）。この枝では試験 file を変更しない。
- 3 試験（`exec_project_env`・`gitea_scope_e2e`・`sandbox_credential_scope`）は compile 不可のまま。

### 次に再開する手順

1. 独立担当の fixture 補正が向け先 `integration/80-06-credential-manager` へ入ったら、向け先を取り込み直して `credential_manager` と 3 試験を実行する。
2. PR #132（旧候補）は merge・close・削除をしない。PR #152 の draft の解除と merge は指示を待つ。

## 第 13 版（2026-12-31）: 相対 path の保存の根の拒否の回帰の修正候補（Board 指示 bb-hnrjv0、送り主 sam-http）

この節が最新の状態である。第 12 版までは過去の経緯として残す。この節の内容は PR #152 の枝には入っていない（専用の候補枝だけ）。

- worktree: `repo/fix-96-relroot`。枝: `candidate/96-relative-root-reject`（基点は PR #152 の head `5c1ed06d6c9c9730edf71bc15a333da41993c440`）。
- 修正の commit: `387460f30e04f7082f1a06986099b7987b344048`。
- `repo/impl-96-adr`（PR #152）と `repo/test-137-testonly`（PR #153）の worktree・枝は変更していない。

### 実施内容

- 原因: 旧 `Runner::with_credential_root` の時は `Runner::command()` の中で相対 path の根を拒否していた（`9cac5c6` の `src/mcp/exec.rs` 288-290 行）。`with_credentials` への置換で、この検査が無くなっていた。
- `src/mcp/exec.rs`: `Runner::command()` の `check_prepared` の直後で、`credential_deny` が相対 path の時に `bail!` する（6 行）。同期（`run_scoped_stdin`）と background（`start_background_scoped_stdin`）は、どちらも `command()` を通る。
- `src/credential.rs`: `CredentialManager::put`・`get` は、根が相対 path の時に `store_failed` を返す（根が None の時と同じ扱い）。単体試験 `relative_root_is_store_failed_and_nothing_is_written` を 1 件足した。
- 公開の I/F・仕様・保存の構造は変えていない。変更 file は上の 2 つだけ（`5c1ed06..387460f` は 37 行の追加、2 行の削除）。

### 確認できた事実（実測）

- scratch の合成: `.scratch/t96-relroot-join`（`5c1ed06` へ PR #153 の head `1d8befcee18a0e20b712d795bbcb97d5ecc4f6a9` を merge した `2c91fa528b0ebbc9b7a1043764bcd811d0c87592`、その上へ `387460f` を cherry-pick した `1e1d7f76cf720ac7177d37a46d17b11a9bcde6be`）。target は `.scratch/t96-relroot-target`。
- 修正なし（`2c91fa5`）: `--test exec_project_env` は 1 passed・1 failed。失敗は `relative_credential_root_is_refused_before_launch`（log: `.scratch/t96-relroot-before.log`）。
- 修正あり（`1e1d7f7`）: `--test exec_project_env` は 2 passed・0 failed（log: `.scratch/t96-relroot-after.log`）。
- 修正あり（`1e1d7f7`）の関連の短い試験（log: `.scratch/t96-relroot-related.log`）: `sandbox_credential_scope` 1 passed、`credential_root` 4 passed、`exec_runner` 4 passed、`credential_scope_137_seed` 4 passed、`--lib credential` 6 passed。
- `credential_manager` は `1e1d7f7` で 1 passed・15 failed。修正なしの `2c91fa5` でも 1 passed・15 failed で、試験ごとの結果の一覧は同じだった（`.scratch/t96-relroot-cm-before.txt` と `.scratch/t96-relroot-cm-after.txt` の diff が空）。第 12 版に書いた fixture 側の Red で、この修正では変えていない。
- background の入口: scratch の `tests/exec_project_env.rs` へ一時の試験を足して測った（commit していない。測った後に `git checkout` で戻した）。相対 path の根で `start_background_scoped`・`start_background`・`run` が Err、根が None の Runner は `run_scoped` が exit 0・`start_background_scoped` が Ok。3 passed（log: `.scratch/t96-relroot-bg.log`）。
- 候補の worktree（`387460f` の編集の時点）: `cargo fmt --all -- --check` は exit 0、`cargo clippy -p superbash --lib --bins -- -D warnings` は警告なしで終わった、`cargo test -p superbash --lib credential` は 6 passed。

### 未実施・未検証

- `clippy --all-targets` と試験の全件の実行。基点 `5c1ed06` 単独では `sandbox_credential_scope`・`gitea_scope_e2e`（と `exec_project_env`）が、無くなった `with_credential_root` を呼ぶので compile できない（第 12 版に既出。この修正より前からの状態）。
- `gitea_scope_e2e`・`gitea_stdin_137`（Gitea の未結合の Red）は指示により実行していない。`target_key_137` も実行していない。
- background の拒否を固定する試験は、候補の枝に入れていない（一時の試験で測っただけ）。
- Actions・実物の秘密・実物の API・本番での確認、PR #152 への反映、merge・Close はしていない。

### 残作業・阻害要因

- PR #152 への反映は Sam のレビューの後（指示 `bb-hnrjv0`）。
- scratch（`.scratch/t96-relroot-join`・`.scratch/t96-relroot-target`・`.scratch/t96-relroot-*.log`・`*.txt`）は残してある。

### 次に再開する手順

1. `check_messages` で Board・Sam の返信を読む。指示が無い間は何もしない。
2. 反映の指示が来たら、`repo/impl-96-adr` で `git cherry-pick 387460f` を行い、PR #153 の試験を合成した tree で `cargo test -p superbash --test exec_project_env` を測り直す。
3. scratch の削除は Sam の指示があった時だけ行う（`git worktree remove .scratch/t96-relroot-join`）。

## 第 14 版（2026-12-31）: 相対 root 拒否の修正を PR #152 の枝へ反映（Board 指示 bb-f1bsks）

この節が最新の状態である。第 13 版までは過去の経緯として残す。第 13 版の「PR152 への反映は Sam のレビュー後」は古く、この節で反映した。

- worktree: `repo/impl-96-adr`。枝: `feat/96-adr-0001-credential-manager`。PR #152（base `integration/80-06-credential-manager`）。
- 元の候補: worktree `repo/fix-96-relroot`、枝 `candidate/96-relative-root-reject`（`a51a877`）。残してある。

### 実施内容

- Sam のレビュー承認（指示 `bb-f1bsks`）を受け、修正 commit `387460f30e04f7082f1a06986099b7987b344048` だけをこの枝へ cherry-pick した。この枝での commit は `a061d722f0f9c920f29bc898224be3de357aedbb`。
- 第 13 版の文書の commit `a51a877` もこの枝へ cherry-pick し、この第 14 版を追記した（文書だけ）。追加の PR は作っていない。

### 確認できた事実

- cherry-pick の前、この枝は origin・worktree とも `5c1ed06` で、未 commit の変更は無かった。元の候補 worktree は `a51a877` で、未 commit の変更は無かった。
- `git diff 5c1ed06 387460f` と `git diff 5c1ed06 a061d72` は同じ内容だった（diff が空）。変更は `packages/superbash/src/credential.rs` と `packages/superbash/src/mcp/exec.rs` の 2 file、37 行の追加と 2 行の削除。
- `a061d72` で `cargo fmt --all -- --check` は exit 0、`cargo test -p superbash --lib credential` は 6 passed・0 failed。
- background の入口の拒否は、一時の試験で測った実測の証跡として残す（作業ディレクトリの `.scratch/t96-relroot-bg.log`、3 passed）。この一時の試験は commit していない。

### 未実施・未検証

- `a061d72` での試験は上の 2 つだけ。試験の全件、`credential_manager` の 15 件の Red の再実行、`clippy --all-targets` は実行していない（指示 `bb-f1bsks` で、いまは繰り返さないとされた）。
- scratch で始めた `target_key_137` の修正前後の比較と試験 target への clippy は、指示 `bb-f1bsks` の受領で中止した。結果は無い。
- `gitea_scope_e2e`・`gitea_stdin_137` は実行していない。
- background の拒否を固定する正式の試験は、この枝に入れていない（独立試験の修正は別担当）。
- merge・Close・draft の解除・Actions・実 API・本番の操作はしていない。
- push の結果と push 後の origin の SHA は、Board への報告（`bb-f1bsks` の reply）に書く。この文書は push の前に commit するため、ここには結果を書いていない。

### 残作業・阻害要因

- 第 12 版の残作業（`credential_manager` の 15 件の Red は独立担当の fixture 補正へ回す）は変わらない。
- scratch（作業ディレクトリの `.scratch/t96-relroot-*`）は残してある。削除は指示があった時だけ行う。

### 次に再開する手順

1. `git ls-remote --heads origin feat/96-adr-0001-credential-manager` で、origin がこの文書の commit を指している事を確かめる。
2. 独立担当の fixture 補正と background の拒否の正式の試験が向け先へ入ったら、向け先を取り込み直して `credential_manager`・`exec_project_env`・`sandbox_credential_scope` を実行する。
3. PR #152 の draft の解除と merge、PR #132 の扱いは指示を待つ。

## 第 15 版（2026-12-31）: PR #152 への push の結果と、#97・#137 の試験との合成の実測（Board 指示 bb-f1bsks・bb-hlenfw）

この節が最新の状態である。第 14 版までは過去の経緯として残す。第 14 版の「push の結果はこの文書に書いていない」と「次に再開する手順」の 1 は、この節で済んだ。

- worktree: `repo/impl-96-adr`。枝: `feat/96-adr-0001-credential-manager`。PR #152（base `integration/80-06-credential-manager`）。

### 実施内容

- 第 14 版までの 3 commit（`a061d72`・`6adf944`・`d1a90ef`）を origin のこの枝へ push した（force なしの fast-forward。`5c1ed06` から `d1a90ef11e55263c66e90fb30f4e810569060b95`）。
- 別の scratch `.scratch/t96-final-join`（作業ディレクトリの下、detached）で、`d1a90ef` へ向け先の head `07163a33b3925a52a84ce54331f77d41c973380a`（#97 の独立試験 PR #155 の merge、試験 18 件）を merge し（`47bd59ddeb4c0275d77ffbfc41d1baae324e2cd4`）、その上へ PR #153 の head `1d8befcee18a0e20b712d795bbcb97d5ecc4f6a9`（#137 の試験）を merge した。固定合成 SHA は `8e7687bfc227801899ade9edd2d328d5eeb52abb`（tree `171db7b1acfd23f649b4111a71069adc3f8ba53a`）。合成は push していない。
- 合成の上で、試験を 1 回だけ実行した（log: `.scratch/t96-final-run.log`）。

### 確認できた事実（実測）

- push の後、`git ls-remote` で origin のこの枝は `d1a90ef` だった。
- 2 回の merge はどちらも衝突なし（exit 0）。手での編集はしていない。
- 合成の `packages/superbash/src` は `d1a90ef` と同じ（diff が空）。合成の `tests/credential_manager.rs` は `07163a33` と同じ（diff が空）。
- `cargo test -p superbash --no-fail-fast --test credential_manager --test credential_scope_137_seed --test target_key_137 --test exec_project_env --test sandbox_credential_scope` は exit 0。
  - `credential_manager`（#97）: 18 passed・0 failed・0 ignored。
  - `credential_scope_137_seed`: 4 passed・0 failed。
  - `target_key_137`: 7 passed・0 failed。
  - `exec_project_env`: 2 passed・0 failed。
  - `sandbox_credential_scope`: 1 passed・0 failed。
- 第 12 版・第 13 版に書いた `credential_manager` の 15 件の Red は、`07163a33` の試験 file との合成では出なかった（18 passed）。
- 試験の後、PR #152 の worktree と origin は `d1a90ef`、PR #153 の worktree は `1d8befc` のままだった。

### 未実施・未検証

- `gitea_scope_e2e`・`gitea_stdin_137`（#137 の実物の Gitea。#47・#112 の結合の後）は実行していない。
- 上の 5 target の他の試験、`clippy`、`cargo fmt` は、合成の上では実行していない。
- この第 15 版の commit（文書だけ）の上では、試験を実行していない。
- この枝へ試験コードは入れていない。background の拒否を固定する正式の試験は別担当。
- push の後の PR #152 の mergeable・CI の状態は確かめていない。merge・Close・draft の解除・Actions・実 API・本番の操作はしていない。

### 残作業・阻害要因

- PR #152 の draft の解除と merge、PR #132・PR #153 の扱いは指示を待つ。
- scratch（`.scratch/t96-relroot-*`・`.scratch/t96-final-join`・`.scratch/t96-final-*.log`）は残してある。削除は指示があった時だけ行う。

### 次に再開する手順

1. `check_messages` で Board・Sam の指示を読む。指示が無い間は何もしない。
2. `git ls-remote --heads origin feat/96-adr-0001-credential-manager` で、origin がこの文書の commit を指している事を確かめる。
3. 実物の Gitea の試験（`gitea_scope_e2e`・`gitea_stdin_137`）は、#47・#112 の結合の後に指示を受けてから実行する。
