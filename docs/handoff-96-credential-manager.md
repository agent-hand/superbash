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

## 2026-12-31 第 8 版（古い状態。最新は末尾の第 10 版。担当 SB-96-target-binding、Board bb-153vt1 の後、担当停止の時点）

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

## 2026-12-31 第 9 版（古い状態。最新は下の第 10 版。担当 SB-96-target-binding、Board bb-bkbsgz・bb-xtypl7・bb-zszdf6 の後）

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

## 2026-12-31 第 10 版（古い状態。最新は下の第 11 版。担当 SB-96-credential-manager、Board bb-tjrbvc・bb-e60ljl・bb-rnjwda の後）

第 9 版までは古い状態。この版が最新。対象 branch: `candidate/96-target-key-normalize`（worktree `repo/cand-96-target-key`、基点 `candidate/96-no-credential-root-env` の `e7f7c5d`）。**push していない（local だけ）。**

### 実施内容

- `register.credentialRef` の schema/config の独立候補は PR #141（80-06）・#142（80-08）・#143（80-09）で、3 本とも MERGED（`gh pr list` で確認）。詳細は枝 `candidate/96-register-credential-ref-schema` の `docs/handoff-96-register-credential-ref-schema.md` 第 3 版。
- 対象キー: 登録の `target` と実行の `targetArg` の値を、同じ関数 `credential::normalize_target_key` で `targetKey` にする変更を local commit した。固定 SHA は `beb2723bfa0ba493040f44c3add0fb34ec48add3`。
  - 規則: `http` / `https` の URL で、userinfo・query・fragment が無い物だけを変える。scheme と host を小文字にし、既定の port（80 / 443）を落とし、path の末尾の `/` を落とす。path の大文字・小文字は保つ。それ以外の値（`default`、`acme/tool`、`localhost:3000`、`ssh://...`、空文字など）は変えない。
  - 新しい op・env・targetArg・I/F・個別保管は足していない。

### 変更 file（`beb2723bfa0ba493040f44c3add0fb34ec48add3`、4 file、+96 / -1）

- `packages/superbash/src/credential.rs`（関数と単体試験 3 件）
- `packages/superbash/src/mcp/server.rs`（登録の put の前と、実行の targetArg の 2 か所）
- `packages/superbash/Cargo.toml`（`url` を依存へ追加）、`Cargo.lock`（+1 行）

### 確認できた事実（実測。local、`--offline`）

- 候補の単体: `cargo fmt --check`・`cargo check --lib --bins`・`cargo clippy --lib --bins` は exit 0。`cargo test --lib` は 69 passed / 0 failed。
- #137 の T3（scratch `.scratch/t96-key-join` = この候補 + `f822b62` + `0e9754d` の merge、HEAD `c90b193`。試験 file は `0e9754d` のまま変えていない）: `gitea_stdin_137` 1 passed、`gitea_target_137` 3 passed、`target_key_137` 6 passed、failed 0。log は `.scratch/t96-key-t3-run.log`。
- 同じ scratch で `gitea_scope_e2e` を除いた全試験（`--lib --bins` と試験 file 30 本、`--test-threads=1`）: 216 passed / 0 failed / 0 ignored。log は `.scratch/t96-key-full-run.log`。

### 未実施・未検証

- `tests/gitea_scope_e2e.rs` は compile 不能（E0599、`Runner::with_credential_root` が無い。第 9 版に記録済みの不整合）で、実行していない。試験は変えていない。
- clippy の warning の件数はこの版に記録していない（exit 0 だけ）。
- 正規化の前の形の `targetKey` で既に保存された資格情報が在る場合の扱い（読めなくなるか）は未確認。移行の処理は入れていない。
- この正規化の規則が #107 の U-1 の実現の方法として承認されたかは未確定（Board・Sam の判断待ち）。案B（`proposal-96-target-resolve.md`）は未承認のままで、実装していない。
- remote・Actions・実秘密を使う確認はしていない。

### 残作業・阻害要因

- 候補の push と PR 作成は、Board・Sam の判断を受けてから行う。merge・close はこの担当はしない。
- `.scratch/t137-join` は #137 担当の未 commit の変更が在るので触っていない。
- PR #132 と #96 の closing の紐付け（`addCloseIssueReferences`）は設定済み。外す時は `removeCloseIssueReferences`。

### 再開の手順

1. `git -C repo/cand-96-target-key log --oneline -3` で `beb2723` とこの文書の commit を確かめる。`git ls-remote --heads origin candidate/96-target-key-normalize` が空なら未 push。
2. agent-messenger の `check_messages` で Board の返信を読む。push の指示が在れば `git push origin candidate/96-target-key-normalize:candidate/96-target-key-normalize`（通常 push）。
3. T3 を取り直す時: `.scratch/t96-key-join/packages/superbash` で `cargo test --offline --no-fail-fast --test gitea_target_137 --test target_key_137 --test gitea_stdin_137 -- --test-threads=1`。
4. 取り消す時: `git worktree remove --force .scratch/t96-key-join`、候補は `git branch -D candidate/96-target-key-normalize`（worktree を外した後）。

## 2026-12-31 第 11 版（古い状態。最新は下の第 12 版。担当 SB-96-credential-manager、Board bb-tz93u3 の後）

対象 branch: `candidate/96-target-key-normalize`、worktree: `repo/cand-96-target-key`。

### 11.1 指示（bb-tz93u3、sam-http 由来・Board の中継）の要点

- http(s) に見える全 credentialRef の targetKey を共通の側で推測して正規化する仕様は未合意。`beb2723` を全体実装の確定としない。
- 候補は remote へ保存だけ行う（通常 push。PR・merge なし）。
- #99/#107 の確定規則、#105 owner、#106 package/scope の扱い、opaque な URL 状キーへの影響、保存済みキーが読めなくなる場合、既存 I/F で解決できるかを具体化して報告する。
- provider 固有の判断を共通に混ぜない。新 op・env・I/F を勝手に足さない。製品の追加実装はしない。
- `gitea_scope_e2e` の既知の不整合は #80 統合事項で、再試験しない。

### 11.2 実施内容・確認できた事実

- 受領を Board へ返信した。
- `candidate/96-target-key-normalize` を通常 push した。push の時の remote head は `44a050553fd222aab3fec8df58277fd8f470d412`。この head の PR は 0 件（`gh pr list --state all`）。merge・強制 push はしていない。この第 11 版の commit はその後に同じ branch へ足した物である。
- 報告を Board へ送った（`bb-tz93u3` への reply）。内容は 11.3〜11.5。
- 読み取りで確かめた事:
  - 候補の正規化は `mcp/server.rs` の 2 か所（登録の `target`、実行の `targetArg` の値）で呼ばれ、credentialRef を見ない。
  - レコードの file 名は `sha256(credentialRef)` の dir の下の `sha256(targetKey).json`（`credential.rs` の `record_path`）。
  - `f822b62` の manifest で `targetBinding` を持つのは gitea の 2 つの葉（`credentialRef: gitea`、`targetArg: url`）。
  - `f822b62` の `docs/specs` に GitHub・npm の利用仕様の file は無い（在るのは登録仕様）。
  - `origin/develop` の `packages/superbash/src` と `packages/commands/.manifest` に `targetBinding` の一致行は無い（grep）。

### 11.3 この案（beb2723）の扱いの整理（報告した内容）

- Gitea（#99 6.1、#107 U-1）: 6.1 に書かれた項目は実装し、T3 の 3 件が通った。#107 4.2 は実現の方法と新しい公開 I/F を未確定としており、この案は Gitea の個別の規則を共通の側へ置いている（未合意）。percent-encoding・dot segment・IDN で葉の `giteaTarget` と同じ値になるかは未確認。
- GitHub（登録仕様の提案、GQ-11・GQ-12）: `target` は login の小文字、実行の引数は `owner/name`。この案は `owner/name` を変えないので一致せず、満たさない。
- npm（登録仕様 7.1 の提案）: `target` は package の名前か `@scope` の文字列そのもの。登録が `@scope` で対象が `@scope/name` の時に当たらず、満たさない。`npm publish` のどの引数が対象を指すかは未確認。
- opaque な URL 状キー: http(s) の形の target を持つどの credentialRef にも効き、表記だけが違う 2 つの対象が同じレコードになる。
- 保存済みキー: この案より前に正規化されていない値で `put` したレコードは、案の後は `not_registered` になる（移行の処理は無い）。正規化済みの値で保存した物は読める。実運用の保存済みレコードの有無は未確認。
- 結論: `targetBinding {credentialRef, targetArg?}` だけでは #96 全体は解決できない。`beb2723` は Gitea の 1 例を共通の推測で通した物である。

### 11.4 不足する最小 I/F の案（ADR 前提。未合意・未実装）

- 要件: (i) 実行引数から targetKey を作る規則を個別の側が持つ (ii) 候補を複数返せる（npm）。
- 案 A（宣言）: `targetBinding` に任意の field を 1 つ足し、キーの作り方を閉じた列挙の名前で書く。新しい process・op・env は要らない。個別の規則の名前と実装が共通へ入る。
- 案 B（葉が返す）: 実行の前に葉が候補 `targets[]` を返し、Server が順に `get` する。新しい op と env の印が要る（`docs/proposal-96-target-resolve.md` 3 章。Sam のレビュー待ちのまま）。
- どちらにするか、Gitea だけ先に通すかは Sam の判断待ち。

### 11.5 テスト・検証（第 10 版から追加の実行は無い）

- 実施済み（第 10 版の実測。scratch `.scratch/t96-key-join` = `beb2723` + `f822b62` + `0e9754d`、試験は無変更、`--test-threads=1`）: `gitea_target_137` 3/3、`target_key_137` 6/6、`gitea_stdin_137` 1/1。`gitea_scope_e2e` を除く全試験 216 passed / 0 failed。候補の単体で fmt・check・clippy は exit 0、lib 69 passed。
- 未実施・未検証: `gitea_scope_e2e`（compile 不能 E0599。#80 統合事項で再試験しない）。GitHub・npm の葉での実測（`targetBinding` を持つ葉が無い）。実物の Gitea・GitHub・npm への接続。Actions。
- 未特定: 指示の「既存 T3 marker 部分」。#137 の引継ぎ・3 つの試験 file・候補の src を `marker`・`マーカ` で探して該当が無かった。Board へ確認を求めた。

### 11.6 変更ファイル

- この版で変えたのは `docs/handoff-96-credential-manager.md` だけ。製品と試験は変えていない。

### 11.7 残作業・阻害要因・次に再開する手順

1. `check_messages` で Board の返信を読む。待っている判断: 案 A・案 B の選択（ADR）、Gitea だけ先に通すか、「T3 marker 部分」の指定。
2. 判断が出るまで、製品の実装・PR の作成・merge はしない。`beb2723` は保全した候補で、確定ではない。
3. scratch `.scratch/t96-key-join` は自分用（取り消しは `git worktree remove --force .scratch/t96-key-join`）。`.scratch/t137-join` は #137 担当の物で触らない。

## 2026-12-31 第 12 版（古い状態。最新は下の第 13 版。担当 SB-96-credential-manager、Board bb-ieqpc5 の後）

対象 branch: `candidate/96-target-key-normalize`、worktree: `repo/cand-96-target-key`。

### 12.1 指示（bb-ieqpc5、sam-http 由来・Board の中継）の要点

- 共通 I/F 不足の判断は Sam が仕様決定として切り出す。
- 「T3 marker」の意味: 既存の `SUPERBASH_PROJECT_STATE` の存在（値 `missing` を含む）による MCP 経由の判定、stdin 不足・不正時の fail closed、host fallback なし、同期・background、保存 root の env と scope dir の非供給（Issue #96 の 03:40 の T3/E3、#137 の T2/E2）。第 11 版 11.5 の「未特定」はこれで解消した。
- 既存候補 `e7f7c5d` の証跡と #137 の 20 回の合格を確認し、#96 の製品修正が要る箇所だけを特定する。再試験・新 env・無用な変更はしない。schema・marker・対象キー候補の境界を固定 SHA でまとめ、判断待ちで終了する。

### 12.2 実施内容

- 受領を Board へ返信した。
- 読み取りだけで確認した（git show・git grep・gh の参照）。再試験、製品と試験の変更、PR の作成、merge はしていない。
- 結果を Board へ送った（`bb-ieqpc5` への reply。送信の結果は sent、delivery は pull）。内容は 12.3〜12.6。返信はまだ受けていない。

### 12.3 marker T3 の既存証跡（確認できた事実）

製品（`e7f7c5d9479a70dd4a44f78149b02f3439a26c79` の `packages/superbash/src/mcp/exec.rs`、`Runner::command` 259-293 行）:

- 286 行で `SUPERBASH_PROJECT_STATE` を常に置く（`project.state()`）。282-285 行で `SUPERBASH_PROJECT` を消し、`Valid` の時だけ置く。
- 289 行で `SUPERBASH_CREDENTIAL_ROOT` を `env_remove` する。この file の使用行に、置く行は無い。
- sandbox の write に足す scope dir は空の `Vec`。保存の根は deny へ渡す。
- stdin は `Stdio::null`。`run_scoped_stdin`（315 行）と `start_background_scoped_stdin`（386 行）が在り、pipe の行は 326・427 行。
- `wrapper/run.js` 137 行と `wrapper/dispatch.mjs` 33 行は、印が無い時に `missing` を入れる。

試験（`0e9754d5628fc0cf76234a755fd42a3d96f38c8e` = PR #140 の head、OPEN、base `integration/80-06-credential-manager`）:

- `gitea_stdin_137.rs`（blob `ed0500f`）: 計 20 回（`runs_done == 20` の assert）。内訳は #137 の引継ぎ 4.2 の記述で、stdin 5 種、印 `missing`・`valid`、同期・background。毎回 終了 code 4・`invalid_input`・合成 git の呼出し 0 回・API への request 0 件・出力に合成の秘密なし。最後に保存の根に file が無い事を見る。
- `exec_project_env.rs`（blob `e57f0ba`）: 同期と background で `root=<unset>`。state は valid・missing・invalid。
- `sandbox_credential_scope.rs`（blob `3187feb`）: 保存の根の下はどこも書けない（対照の runs は書ける）。

合格の記録（今回は再実行していない）:

- #137 担当の引継ぎ 4.3: scratch `6504835`（`e7f7c5d` + `f822b62` + `44339a9`）で `gitea_stdin_137` 1 件、`exec_project_env` 1 件、`sandbox_credential_scope` 1 件、`target_key_137` 6 件が成功。
- 第 10 版の自分の実測: scratch `c90b193`（`beb2723` + `f822b62` + `0e9754d`、試験は無変更）で `gitea_stdin_137` 1 passed、`target_key_137` 6 passed、`gitea_scope_e2e` を除く全体 216 passed / 0 failed。log は `.scratch/t96-key-full-run.log`。
- `beb2723` と `e7f7c5d` で `exec.rs`・`wrapper/run.js`・`wrapper/dispatch.mjs`・`sandbox.rs` の blob は同じ（`f9dfae3`・`070aef9`・`0dd3b12`・`819dd4d`）。

### 12.4 #96 の製品修正が要る箇所

- `e7f7c5d` の中では、marker T3 のための追加の製品修正は見つからなかった。
- 未統合なのは `8999ca4eb7503fa385ab1690498f2489d3de7c0d`（`exec.rs` 1 file、+5/-34。保存の根を env へ渡さない、`with_credential_root` と scope dir の write 追加を除く）。
- これを含まない所:
  - PR #132 の head `0a170c1f2bb71b0354c7715d0dc18bd3e555a4b7`（OPEN、base `develop`）: `exec.rs` 317 行で根を env に置き、285 行で scope dir を作る。
  - `integration/80-06-credential-manager` `9cac5c6c71402272a4f04d931c6073bd35b1e6e8` と `develop` `0ab2d5d92ca344707c5a59c65c941515d960fe63`: どちらも 292 行で根を env に置き、262 行で scope dir、229 行に `with_credential_root`。80-06 は `0a170c1` も含まず、`src/credential.rs` が無い。印を置く行（285 行）は両方に在る。
- 葉の側: `f822b62bc1ab19e6fa51793b5b25fa508998b3a4`（#112）は 80-06・develop に入っていない。20 回の合格は `f822b62` の葉との組合せでの結果である。
- 試験の側（製品ではない）: 80-06 と `e7f7c5d` の `exec_project_env.rs`（`7923f87`）・`sandbox_credential_scope.rs`（`a66093d`）は旧版で、更新版は PR #140 に在る。`gitea_scope_e2e.rs`（`d5008aa`）は `with_credential_root` を呼ぶので候補の src の上で compile できない（E0599。#80 統合事項、再試験していない）。

### 12.5 境界（固定 SHA）

- schema: `7069bec3f04a6640b105d6f0112147a36d9f6b1c`。PR #141 MERGED（80-06、merge `9cac5c6c71402272a4f04d931c6073bd35b1e6e8`）、PR #142 MERGED（80-08、PR head `9edca31315fa64907d83c6f6859b0127f3285046`、枝の head `5af6c63c110f8b0ada38f4e36d9f945e62e5a2ef`）、PR #143 MERGED（80-09、PR head `7c9399d8237d75fdde5211966c11848b78458459`、枝の head `4df141b9c7b36166f374e7fc0ea350284d3b2d69`）。develop は `7069bec` を含まない。
- marker: 製品は `8999ca4`（先端 `e7f7c5d`。remote `candidate/96-no-credential-root-env` = `e7f7c5d`。この枝を head にした PR は一覧に無かった）。試験は `0e9754d`（PR #140）。葉は `f822b62`。
- 対象キー候補: `beb2723bfa0ba493040f44c3add0fb34ec48add3`（`Cargo.toml`・`Cargo.lock`・`credential.rs`・`server.rs` の 4 file、+96/-1）。remote `candidate/96-target-key-normalize` に在る（`beb2723` + 引継ぎ文書の commit）。PR なし、未承認。`8999ca4` が変える `exec.rs` とは file が重ならない。

### 12.6 未確認

- 80-06 の `exec.rs` の stdin 経路の内訳（grep の一致 3 行の中身は読んでいない）。
- 80-06 の葉 `gitea.ts` の `PROJECT_STATE_ENV` 2 行の内容。
- `8999ca4` を 80-06 へ載せた時の衝突の有無（試していない）。
- 実物の Gitea への接続、Actions。

### 12.7 変更ファイル・テスト

- この版で変えたのは `docs/handoff-96-credential-manager.md` だけ。製品と試験は変えていない。
- テストは実行していない（指示で再試験は不要）。

### 12.8 残作業・阻害要因・次に再開する手順

1. `check_messages` で Board の返信を読む。待っている判断: 共通 I/F の仕様決定（Sam）、marker の候補 `8999ca4` をどの枝へどの形で出すか、PR #132・#140 の扱い。
2. 判断が届くまで、製品の実装・PR の作成・merge はしない。報告の再送もしない。
3. scratch `.scratch/t96-key-join` は自分用（取り消しは `git worktree remove --force .scratch/t96-key-join`）。`.scratch/t137-join` は #137 担当の物で触らない。

## 2026-12-31 第 13 版（最新の状態。担当 SB-96-credential-manager、Board bb-fo5kn4 の後）

対象 branch: `candidate/96-target-key-normalize`（この文書の置き場）、worktree: `repo/cand-96-target-key`。schema の PR の枝は `candidate/96-register-credential-ref-schema-on-80-07`、worktree: `repo/cand-96-schema-on-80-07`。

### 13.1 指示（bb-fo5kn4、sam-http 由来・Board の中継）の要点

- 既存 PR #132 と候補 worktree を保全し、#96 の実装担当として再開する。
- 最優先: `7069bec3`（register.credentialRef の schema 限定差分）を `integration/80-07-github-registration` へ、#142・#143 と同じ差分・専用 worktree で出し、PR 差分と manifest 読込の証拠を出す。PR #128・#130 の draft 解除・merge・テスト改変はしない。
- 次: #96 の既存候補の範囲で、旧 targetKey 保存軸を廃止し接続元キー＋コマンド一件管理とする ADR 0001 適合の実装差分を、file・関数・影響 I/F として整理する。
- #145 の修正 I/F の Sam レビューまで、新 I/F と製品変更の先行実装はしない。未決定の点（欠落時・形式・再登録・コマンド間共有）を新設しない。再試験はしない。
- #96 の T1/E1 の結果と schema 準備完了を報告して終了する。

### 13.2 実施内容

- 開始報告を Board へ返信した（送信の結果は sent、delivery は pull）。セッション名を `SB-96-credential-manager` にした。
- `7069bec3` を `integration/80-07-github-registration`（`0ab2d5d`）へ `cherry-pick -x` し、枝を push して PR #147 を作った。
- schema 照合と `ToolConfig::load` の読込を local で 1 回ずつ実測した（13.3）。
- ADR 0001（`056cbda` の版）、#145 の契約案（`docs/145-credential-key-spec` `8e0326c` の `docs/specs/credential-key.md`）、Issue #96 の本文、候補 `e7f7c5d`・`f822b62`・`1257e70` の該当箇所を読み取りだけで確認した（13.4〜13.6）。
- 製品と試験は変えていない。再試験、merge、PR #128・#130・#132 への操作、Actions の利用はしていない。

### 13.3 schema の準備（確認できた事実）

- PR #147: https://github.com/agent-hand/superbash/pull/147 。OPEN、draft でない、MERGEABLE / CLEAN、2 file +22/-0。
  - base `integration/80-07-github-registration` `0ab2d5d92ca344707c5a59c65c941515d960fe63`
  - head `candidate/96-register-credential-ref-schema-on-80-07` `8f366b484c213bd3434c7437fcbffc4862f5c1ff`
  - 本文の 1 行目は `Refs #96, Refs #46`。
- `git patch-id --stable` は `7069bec3` と `8f366b4` で同じ（`2c579bdc3c812ccaccae3ca05b248d5a9fdf94c2`）。#142・#143 の値（第 12 版の時点の schema 側の引継ぎ 第 3 版に記録）と同じである。
- schema 照合（`packages/superbash/tests/consumer-schema/check.mjs`。旧 = `0ab2d5d` の schema、新 = PR の schema）: 80-07 の `packages/commands` の manifest と fixture 7 件は旧・新とも true。PR #128 の head `ee6d8ca` の manifest は旧で false、新で true。stderr は両方とも 0 byte。
- `ToolConfig::load`（一時の試験 file。PR 本文の記載では実行後に削除し commit していない。この版の時点で worktree の HEAD は `8f366b4`、未 commit の変更は 0 件）: `base: Ok`、`impl46: Ok`、`impl46-empty: Err command github の register.credentialRef が空`。1 passed。
- 証拠の置き場: `.scratch/cand-96-schema-on-80-07-evidence/`（`load.log`、`result.old.json`、`result.new.json`、`schema.old.json`、`schema.new.json`、`ls-remote.before`、`ls-remote.after`、`pr-body.md`、`in/`）。
- 未実施: この head での全件の build・全試験・fmt・clippy、PR #128 の head をこの差分の上へ載せた枝での試験。

### 13.4 #96 T1 の結果（現行の保管経路と固定仕様の差。読み取りだけ）

Issue #96 の定義: T1 = 現行の保管経路と固定仕様の差を照合する。E1 = 個別コマンドに保存・配置の責務を残さない変更範囲の確定。

前提: `0a170c1..6dc6003` の `packages` の差は `mcp/exec.rs` 1 file だけなので、候補 `e7f7c5d` の `credential.rs`・`mcp/server.rs`・`config.rs` は PR #132 の head `0a170c1` と同じである。

候補 `e7f7c5d` の保管経路（`packages/superbash/src`）:

- `credential.rs`: `DEFAULT_TARGET_KEY`（固定値 `default`）、`ScopeId::{Session, Project}`、`SessionKey { scope, credential_ref, target_key }`、`CredentialManager::put(scope, credential_ref, target_key, credentials)`、`CredentialManager::get(scope, credential_ref, target_key)`、`store_project`・`load_project`（どちらも `target_key` を受ける）、`record_path(root, project, credential_ref, target_key)`。
- 保存 path: `credential_scope_dir(root, project)`（`sha256("project:<name>")` の先頭 32 文字。`mcp/exec.rs`）の下の `<sha256(credentialRef)>/<sha256(targetKey)>.json`。
- `mcp/server.rs`: 登録の後、葉が返した `target`（空で無い時）か `DEFAULT_TARGET_KEY` を `target_key` にして `manager.put` を呼ぶ。実行の時、`targetBinding` のある葉は起こす前に資格情報を読み、stdin の 1 行の JSON で渡す。
- `config.rs`: `TargetBinding`（`credentialRef`・`targetArg`）の型と検査（行は #145 の契約案 4.3 の `feat/96-credential-manager` の行と同じ）。
- `mcp/apps.rs`: `Submission.credential_ref`（201 行）、`plan_submit`（207 行）。
- `main.rs`: `CredentialManager::new(credential_root)` と `Runner::with_credentials`。
- manifest: `e7f7c5d` の `packages/commands/.manifest/toolconfig.json` には `targetBinding`・`credentialRef`・`targetArg` の語は無い。`f822b62`（#112）には葉 2 つの `targetBinding`（`credentialRef` が `gitea`、`targetArg` が `url`。511〜513・567〜569 行）が在る。

ADR 0001 との差:

| ADR | 候補の現状 | 差 |
|---|---|---|
| D1（接続元キーは `X-Superbash-Project` の値） | #145 の契約案 G-1 は `origin/develop` で差異なしとする。候補の側は今回この点を読み直していない | 差は見つかっていない |
| D2（セッション ID の同一性ではない） | `ScopeId::Session` と memory の保存（`SessionKey`）が在る | 矛盾する。直し方はヘッダーが無い時の挙動（未決定）に依る |
| D3（一件。targetKey・targetBinding を保存キーに足さない） | `put`・`get`・`record_path`・`SessionKey`・`DEFAULT_TARGET_KEY`、`server.rs` の `target_key` の決定、`TargetBinding.targetArg` | 矛盾する |
| D4（コマンド間の共有は未決定） | 保存 path の 2 段目は `credentialRef` の sha256。command 名では無い | 管理キーの「コマンド」の単位（#145 の Q-5）が未決定。この担当は選ばない |

葉の側に残る保存の責務（`packages/commands/src`。`e7f7c5d`・`f822b62`・`origin/integration/80-06-credential-manager`・`ee6d8ca` の 4 つで grep の出力は同じ）:

- `lib/credentials.ts`: `scopeDir = path.join(root, key, command)`（229 行）、`ensureDir`（230 行）、`fs.mkdirSync`（149 行）、`fs.writeFileSync`（158 行）。
- `gitea/lib/credential.ts`: `SUPERBASH_CREDENTIAL_ROOT` を必須として読む（23・34〜36 行）、`path.join(ctx.scopeDir, name)`（43 行）、`registerProjectToken`（86 行）、`projectToken`（91 行）。
- `f822b62` の `gitea/lib/use.ts` は、stdin の `{"credentialRef":"gitea","credentials":{…}}` を受け、`--url` を正規化した値と `credentials.url` を比べる（2・4 行の comment）。

### 13.5 #96 E1 の結果（変更範囲の整理。確定では無い）

範囲は下の通り整理した。直す向きは #145 の修正 I/F の Sam レビューと未決定の点に依るので、E1 は「確定」としていない。Issue #96 の checkbox は変えていない。

| # | file・関数 | 最小差分の内容 | 待つ決定 |
|---|---|---|---|
| 1 | `credential.rs` の `put`・`get`・`store_project`・`load_project`・`record_path`・`SessionKey`・`DEFAULT_TARGET_KEY` | 引数と構造体から `target_key` を外し、定数を除く。保存は接続元キーと 2 つ目の軸で 1 file にする | 2 つ目の軸の単位（Q-5） |
| 2 | `mcp/server.rs` の登録の後の処理 | 葉が返す `target` から `target_key` を作る処理を除く。`target` を資格情報の内容としてどう持つかは決めない | #145 の修正 I/F |
| 3 | `mcp/server.rs` の実行の時の処理 | `targetArg` の引数から `target_key` を作る処理を除く | #145 の修正 I/F |
| 4 | `config.rs` の `TargetBinding` と `toolconfig.schema.json` | `targetArg` を除く。葉と資格情報を結ぶ宣言の名前と形は決めない | #145 の修正 I/F、Q-5 |
| 5 | `f822b62` の manifest の葉 2 つ | `targetBinding.targetArg` を除く。`use.ts` の `--url` と `credentials.url` の照合は使用時検証として残る | #112 の担当との分担 |
| 6 | `credential.rs` の `ScopeId::Session` と memory の保存 | D2 と矛盾するが、今は触る向きを決めない | ヘッダーが無い時の挙動（Q-3） |
| 7 | `packages/commands/src/lib/credentials.ts`、`gitea/lib/credential.ts` | 葉の側の保存・配置（scope dir の作成、file の書込み、保存の根の env の読取り）を除く範囲 | 各葉の担当との分担。呼出しが残っているかは未確認 |

影響する I/F:

- Rust の内部: `CredentialManager::put`・`get` の引数。
- 宣言: `toolconfig.schema.json` と manifest の `targetBinding`。
- 保存の配置: `<scope dir>/<sha256(credentialRef)>/<sha256(targetKey)>.json`。既に保存された record の扱いは決めていない。
- stdin の契約 `{"credentialRef", "credentials"}`: `targetKey` を含まない（`f822b62` の `use.ts` 2 行）。保存軸の廃止だけで形の変更が要るかは未検証。
- 試験（製品では無い。対応表は #145 の担当）: `credential_manager.rs` の `t57_target_key_comes_from_the_returned_target`、`target_key_137.rs`、`gitea_target_137.rs`、`register_v12_state.rs`（#145 の契約案 4.4 の一覧）。

既存候補の位置づけ:

- schema `7069bec3`（PR #141・#142・#143 は MERGED、#147 は OPEN）: `register.credentialRef` の宣言だけで、`targetBinding`・`CredentialManager`・runner を含まない。Q-5 が `credentialRef` を単位にしない決定になった時の影響は未確認。
- marker T3 の候補 `8999ca4`（先端 `e7f7c5d`）: `mcp/exec.rs` 1 file で、targetKey の軸を持つ `credential.rs`・`mcp/server.rs`・`config.rs` と file が重ならない。保全している。ADR 適合のための追加の変更は、今回の読み取りでは見つからなかった。
- 対象キーの正規化の候補 `beb2723`（先端 `1257e70`。`normalize_target_key`）: targetKey の保存軸を前提にするので D3 と矛盾する。採用を提案しない。枝は消さずに残す。

### 13.6 保全の状態（この版の時点の読み戻し）

- PR #132: OPEN、draft でない、base `develop`、head `0a170c1f2bb71b0354c7715d0dc18bd3e555a4b7`。変えていない。
- remote: `candidate/96-no-credential-root-env` = `e7f7c5d`、`candidate/96-register-credential-ref-schema` = `a25dc90`、`candidate/96-register-credential-ref-schema-on-80-08` = `9edca31`、`-on-80-09` = `7c9399d`、`feat/96-target-binding` = `19c3188`、`feat/96-credential-manager` = `0a170c1`。`candidate/96-target-key-normalize` はこの版の commit の前は `1257e70`。
- `repo/impl-96-tb`: local は `6dc6003`（`e7f7c5d` の後の文書の commit 1 件が未 push）、未追跡の `packages/superbash/tests/credential_manager.rs` が 1 件。どちらも触っていない。
- PR #140: OPEN、head `0e9754d`。PR #135・#138: OPEN、draft。PR #141・#142・#143: MERGED。
- PR #128・#130: 操作していない。

### 13.7 変更ファイル・テスト

- PR #147 の枝: `toolconfig.schema.json`（+1）、`packages/superbash/src/config.rs`（+21）。cherry-pick の 1 commit。
- この枝: この文書だけ。
- 実施した検証: 13.3 の schema 照合と読込、patch-id、PR の状態の読み戻し。
- 未実施: 13.3 の末尾の項目、13.5 の差分の実装と試験（指示により先行実装なし）。

### 13.8 未確認

- 候補の側の header の読取り（D1）の行。
- 葉の側の保存の code（13.5 の 7）が `f822b62` で実際に呼ばれているか。`e7f7c5d` に `gitea/lib/use.ts` が在るか。
- `e7f7c5d` の `mcp/server.rs` の実行の時の `get` の呼出しの行（今回読んだのは 306〜322 行まで。行は #145 の契約案 4.3 の記載に依る）。
- 13.5 の差分を当てた時の compile と既存の試験の結果。

### 13.9 残作業・阻害要因・次に再開する手順

1. `check_messages` で Board の返信を読む。待っている判断: PR #147 の merge（Sam）、#145 の修正 I/F のレビュー、Q-5・Q-3・Q-1・Q-2・Q-4。
2. `gh pr view 147 -R agent-hand/superbash --json state,headRefOid,mergeable,mergeStateStatus` で head が `8f366b4` のままかを確かめる。base が動いて衝突した時は、解消せずに Board と Sam へ報告する。
3. 判断が届いた後、13.5 の 1〜4 を `e7f7c5d` を基点にした新しい候補の枝で実装する。`beb2723` は基点にしない。
4. 判断が届くまで、製品の実装・merge・再試験はしない。
5. Board への終了報告（bb-fo5kn4 への reply）は、この版の commit の後に送る。送信の結果はこの版には書いていない。

### 13.10 補記（2026-12-31。13.8 の未確認 3 点の読み取りの結果と、終了報告の送信の結果）

13.8 と 13.9 の 5 はこの補記の前の状態。最新はこの補記。読み取りだけで、製品・試験は変えていない。

終了報告:

- Board（`bantou-board`、id `l5xjc8hf`）へ `bb-fo5kn4` の reply を送信した（delivery: pull。道具の結果は `Message sent to bantou-board`）。
- その後の `check_messages` は `No new messages.`。返信は未受領。

`e7f7c5d` の `packages/superbash/src/mcp/server.rs`（`git grep` と 322〜380 行の読み取り）:

- 登録後: 252〜254 行で `target_key` を決め（無い時は `DEFAULT_TARGET_KEY`）、255 行の `manager.put(` へ 258 行で `&target_key` を渡す。
- 実行時: 327〜338 行で `b.target_arg` から `target_key` を決める。`target_arg` が None、または引数が無い・Null の時は `DEFAULT_TARGET_KEY`。空でない string はその値。それ以外は `invalid_input`「対象の引数は空でない string」。
- 342 行: `manager.get(&scope, &b.credential_ref, &target_key)`。成功の時、344〜347 行で stdin を `{"credentialRef", "credentials"}` と改行で組む。失敗の時は `e.code()` と「資格情報を読めない」。
- 339〜341 行: `runner.credentials()` が無い時は `not_registered`。

header の読取り（D1。`e7f7c5d`）:

- `mcp/server.rs` 404 行: `PROJECT_HEADER = "x-superbash-project"`。408〜418 行: `fn project_scope` が `ProjectScope::from_header_values` を呼ぶ。
- `mcp/exec.rs` 103 行: `enum ProjectScope`。120〜128 行: 値が 0 件は `Missing`、それ以外の一致しない形は `Invalid`、`Valid(String)`。
- `mcp/server.rs` 432〜436 行: `Valid(v)` は `Scope::Project(v)`。`Missing` は `context` から続く式（436 行より後は読んでいない）。
- ADR 0001 の D1 との適合の判定は、この読み取りではしていない（行の位置の確認だけ）。

葉の側の保存の code の呼出し（`packages/commands/src`、`*.test.ts` を除く `git grep`）:

- `e7f7c5d`: `gitea/lib/register.ts` 94 行が `registerProjectToken` を呼ぶ。`gitea/lib/gitea.ts` 32 行が、`PROJECT_STATE_ENV` が在る時に `projectToken` を呼ぶ。`gitea/lib/use.ts` は無い（`gitea/lib` は `credential.ts`・`gitea.ts`・`register.ts` の 3 件）。
- `f822b62`: `gitea/lib/register.ts` 94 行が `registerProjectToken` を呼ぶ（登録の側の保存は呼ばれている）。`projectToken` は `credential.ts` 91 行の定義だけが出て、呼出しはこの grep では見つからなかった。`gitea/lib/use.ts` が在る（`gitea/lib` は 4 件）。
- 両方: `credential.ts` 23 行 `CREDENTIAL_ROOT_ENV = 'SUPERBASH_CREDENTIAL_ROOT'`、33〜36 行 `credentialRoot`（無い時・絶対 path でない時は `EnvError`）、81〜82 行で `CredentialCore` を `root: credentialRoot(env)` で作る。

`e7f7c5d` の `config.rs`: 78 行 `target_binding: Option<TargetBinding>`、85〜89 行 `TargetBinding { credential_ref, target_arg: Option<String> }`、107 行 `credential_ref: Option<String>`（register）、413〜421 行が空文字の検査。

まだ未確認:

- `mcp/server.rs` 436 行より後（`Missing` の時の scope の決め方の続き）。
- `f822b62` の `projectToken` が test 以外・`packages/commands/src` の外から呼ばれるか。
- 13.5 の差分を当てた時の compile と既存の試験の結果（指示により先行実装なし）。

次に再開する手順は 13.9 の 1〜4 のまま。

### 13.11 補記（2026-12-31。PR #147 の状態の変化と、13.10 の未確認 2 点の読み取りの結果）

13.3・13.6・13.9 の 1〜2 の PR #147 の記載と、13.10 の「まだ未確認」はこの補記の前の状態。最新はこの補記。読み取りだけで、製品・試験は変えていない。

PR の状態（`gh pr view` の読み戻し）:

- PR #147: MERGED、head `8f366b484c213bd3434c7437fcbffc4862f5c1ff`（13.3 の head と同じ）。merge の操作はこの担当ではしていない。merge commit と base の先端は、この補記の時点では読んでいない。
- PR #132: OPEN、draft でない、MERGEABLE/CLEAN、head `0a170c1f2bb71b0354c7715d0dc18bd3e555a4b7`。変えていない。

Board との往復:

- 13.10 の補足を `bb-fo5kn4` の reply として送信した（delivery: pull。道具の結果は `Message sent to bantou-board`）。
- その後の `check_messages` は `No new messages.`。返信は未受領。

`e7f7c5d` の `packages/superbash/src/mcp/server.rs` 404〜446 行（読み取り）:

- 408〜419 行 `fn project_scope`: `context.extensions` に `Parts` が無い時は `ProjectScope::Missing`（HTTP の request で無い時は header が無い時と同じ扱い、と comment に在る）。在る時は `x-superbash-project` の全ての値を `ProjectScope::from_header_values` へ渡す。
- 426 行: `SESSION_HEADER = "mcp-session-id"`。
- 430〜446 行 `fn credential_scope`: `Valid(v)` は `Scope::Project(v)`。`Missing` は header `mcp-session-id` が在り、str に直せて、空でない時に `Scope::Session(値)`、それ以外は `Err("scope_unbound")`。`Missing`・`Valid` 以外は `Err("scope_invalid")`。
- つまり候補は、project の header が無い時に session の scope へ落ちる。13.5 で D2 と矛盾すると書いた `ScopeId::Session` の入口はこの関数。ヘッダー欠落時の挙動は未決定のままなので、直す向きは決めていない。

`f822b62` の `projectToken` の呼出し（repo 全体の `git grep`、test を含む）:

- code では `packages/commands/src/gitea/lib/credential.ts` 91 行の定義だけが出た。呼出しは見つからなかった（他の一致は `docs/` の 5 行）。
- `packages/commands/src/gitea/lib/gitea.ts`: 13 行が `PROJECT_STATE_ENV` を、14 行が `./use.ts` の `stdinCredential`・`requireOwnerScope` を import する。91 行に `ctx.env[PROJECT_STATE_ENV] !== undefined` の分岐が在る（分岐の中身は読んでいない）。`fetchToken` の comment は「直接起動の時の token を取る。server から起動された時は呼ばない」。
- `./use.ts` を import するのは `gitea/lib/gitea.ts` 14 行だけ（`packages/commands/src` の `git grep`）。
- 13.10 の通り、登録の側の `registerProjectToken` は `gitea/lib/register.ts` 94 行から呼ばれている。つまり `f822b62` では、葉の側の保存の code のうち、登録の書込みは呼ばれ、使用の読込み（`projectToken`）は定義だけが残る。
- `packages/commands/tools/gitea/dist/` の bundle に `projectToken` の一致は無かった。bundle が `f822b62` の source から作り直された物かは確かめていない。

まだ未確認:

- PR #147 の merge commit と、merge 後の `integration/80-07-github-registration` の先端。merge 後の base での build・試験。
- `f822b62` の `gitea.ts` 91 行の分岐の中身。
- 13.5 の差分を当てた時の compile と既存の試験の結果（指示により先行実装なし）。

次に再開する手順（13.9 の 1〜2 を置き換える。3〜4 はそのまま）:

1. `check_messages` で Board の返信を読む。待っている判断: #145 の修正 I/F のレビュー、Q-5・Q-3・Q-1・Q-2・Q-4。PR #147 の merge は済み。
2. `git ls-remote --heads origin integration/80-07-github-registration` と `gh pr view 147 -R agent-hand/superbash --json mergeCommit,mergedAt` で merge 後の先端を読む。

### 13.12 補記（2026-12-31。Board の指示 bb-6r6us4 の受領。現在の状態は停止・保全）

13.9 と 13.11 の「待っている判断」「次に再開する手順」はこの補記の前の状態。最新はこの補記。

受けた指示（`bantou-board` の instruction `bb-6r6us4`、from `sam-http`、2026-12-30T21:47:24Z。要旨）:

- PR #147 は 2 file の差分が #141 と完全一致、manifest 読込の実測を確認の上、Sam が機能別の枝へ merge 済み（指示の本文では `3b5dfcae`）。
- #96 T1 の候補一覧は受領された。#145 が最小 I/F を PR #148 へまとめている。
- 管理の単位: 既存 Gitea の `const COMMAND='gitea'` と `CredentialCore` の scope/command、caller==command で、top-level の単位の証拠が在る（指示の本文の記載。この担当では照合していない）。
- 旧 Gitea の個別 provider が内部で protocol+host の hash で多件化していた点は修正の対象。
- header 欠落は既存の fail closed を維持する。未決の再登録などは新設しない。
- 現段階は追加の実装・試験を停止する。PR #132 と候補を保全する。#145 のレビューの後に、同じ #96 のタスクで続行する。
- PR #147 merge 済みの報告以外、新たな作業はしない。

この担当の対応:

- 指示を受領した。この補記の commit の後に、Board へ受領と PR #147 merge 済みの報告を返信する（送信の結果はこの補記には書いていない）。
- 13.11 の読み取り（指示を読む前に済ませた物）の後、製品・試験の変更、再試験、merge、新しい読み取りの調査はしていない。
- 保全: PR #132（OPEN、head `0a170c1`）、候補の枝、`repo/impl-96-tb` の未 push commit `6dc6003` と未追跡 `packages/superbash/tests/credential_manager.rs` は触っていない。

指示と、この文書の前の記載との関係（判定はしていない。続行の時に確かめる点）:

- 13.11 に書いた通り、候補 `e7f7c5d` の `credential_scope` は project の header が無い時に `mcp-session-id` の session の scope へ落ち、どちらも無い時だけ `scope_unbound` になる。指示の「header 欠落は既存 fail closed を維持」がこの挙動のどこを指すかは、PR #148 の I/F で確かめる。
- 13.5 の (e)（`ScopeId::Session` の向き）と Q-5（管理の単位）は、指示と PR #148 の内容で決まる見込み。PR #148 はこの担当ではまだ読んでいない。

未実施・未検証（変わらず）:

- PR #147 の merge 後の base での build・試験。
- 13.5 の差分の実装・compile・試験。
- `f822b62` の `gitea.ts` 91 行の分岐の中身。

次に再開する手順（#145 のレビューの後、Board か Sam から続行の指示が届いた時）:

1. `check_messages` で指示を読む。届くまで作業しない。
2. PR #148（#145 の最小 I/F）を読み、13.5 の差分の一覧と照らす。
3. `git ls-remote --heads origin` で PR #132 の head `0a170c1` と候補の枝が変わっていないことを確かめる。
4. `e7f7c5d` を基点にした新しい候補の枝で実装する。`beb2723` は基点にしない。
