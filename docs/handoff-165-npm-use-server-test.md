# #165 npm 登録済み資格情報利用の Server・実コマンド結合独立試験 引継ぎ

- 対象: Issue [#165](https://github.com/agent-hand/superbash/issues/165)（#80 項目 12.3、#111 の共通接合の終了条件）
- repository: `agent-hand/superbash`
- branch: `test/165-npm-use-server-test`（基点 `3be7625` = `origin/integration/80-12-3-npm-use` の head）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/test-165`
- 成果物: `packages/superbash/tests/npm_use_server_165.rs`（新規。試験 12 件）
- 仕様: #106 の `docs/specs/npm-credential-use.md`（`fa829c0`）6.2 の K-20〜K-26（【撤回】の K-23 を除く）
- 指示: Board の instruction `bb-6ic18r`（受領は返信済み。担当の名前は `SB-165-npm-use-server-test`）

新しい状態を上に足す。古い節は経緯として残す。

## 2026-12-31 第 1 版（試験 file の作成と、固定の製品に対する実行）

### 実施内容

- Server → 実 wrapper → 実 npm 葉 → 偽 npm の隔離 fixture を、試験 file 1 つに作った。製品 code・既存の試験は変えていない。
  - Server は in-process（#137 の seed 試験と同じ形。`bind` + `run_connections`、接続元キーは header `x-superbash-project`）。
  - toolset は実物の wrapper と実物の commands（`.manifest`・`tools`）の写し。npm の葉は commit 済みの dist（build はしていない）。
  - 登録済みの record は合成の値を `CredentialManager::put` で置く。実の登録・実の Token・実の registry・実の publish は使っていない。
  - npm は偽物（PATH の先頭）。PATH は偽の bin と `/usr/bin:/bin` で、偽の bin には実 node の実体への symlink だけを足した（wrapper が葉の `cli.mjs`（`#!/usr/bin/env node`）を直接起こすため）。
  - `PreparedToolset.node` は中継の script。Server が渡した env と stdin の形（値は hash だけ）を記録し、試験用の env（偽の HOME・PATH・TMPDIR・host の認証の偽物）を足して実 node へ渡す。
- 製品との区別（T1）: `Manifest::Declared` は manifest の写しにだけ `npm publish` の `targetBinding: {credentialRef: "npm"}` を足す。`Manifest::Product` は製品の manifest のまま。`t1_*` の 2 件が製品の manifest をそのまま見る。

### 試験 12 件

| 試験 | 見る事 |
|---|---|
| `t1_product_manifest_declares_npm_target_binding` | 製品の manifest の `npm publish` に `targetBinding.credentialRef = npm` が在る |
| `t1_product_manifest_as_is_delivers_registered_credential` | 製品の manifest のまま、登録済みの資格情報で publish が成功する |
| `k24_registered_execute_passes_one_line_json_and_publishes` | K-24: 葉の stdin に 1 行の JSON、合成の publish が成功 |
| `k25_background_execute_passes_the_same_stdin` | K-25: background でも同じ stdin、合成の publish |
| `k22b_same_key_other_session_receives_the_same_credential` | K-22b: 同じ接続元キーの別セッションでも同じ資格情報 |
| `k20_unregistered_is_refused_without_host_fallback` | K-20: 未登録は `not_registered`。葉も npm も起きない |
| `k21_other_package_is_refused_by_the_leaf_without_npm` | K-21: 別 package は葉が起きて終了 code 1、npm は 0 回 |
| `k22_other_origin_key_is_not_supplied` | K-22: 別の接続元キーの登録は渡らない |
| `k22c_other_top_command_credential_is_not_supplied` | K-22c: 別の最上位 command の値は npm の葉へ渡らない（誤りで返る事だけ。識別子は固定していない） |
| `k22d_missing_header_is_scope_unbound` | K-22d: header 無しは `scope_unbound` |
| `k22d_invalid_header_is_scope_invalid` | K-22d: header 不正は `scope_invalid` |
| `k26_sandbox_hides_the_root_and_allows_the_temporary_config` | K-26: `--sandbox` で葉の env に保存の根が無い・根へ書けない・一時の設定 file は作れる（仕組みが使えない時は skip） |

### 確認できた事実（実行の結果。ローカル、Darwin arm64、node v24.16.0、cargo 1.98.1、rustc 1.98.1）

- 実行の対象は隔離の合成 `.scratch/t165-synth`（#96 `de827c5` に #111 `106c33c` を merge した local の commit `0f9ed00`。origin には無い）。そこへ試験 file だけを写して `cargo test --test npm_use_server_165 -- --test-threads=4` を実行した。
- 最終の実行（run5。`rustfmt --edition 2024` の適用の後。file の sha256 `a51a994e18d70752f551b66842f3308079a6322255962b950a7067e7be1033ac`、1114 行）: **12 件中、成功 10・失敗 2**。
- 失敗の 2 件は `t1_*` だけ:
  - `t1_product_manifest_declares_npm_target_binding`: `targetBinding: null`。
  - `t1_product_manifest_as_is_delivers_registered_credential`: 葉が `ok: false`、終了 code 1、error は「Superbash の server からの起動だが、stdin に資格情報が渡されていない。host の認証は使わない（npm は起動していない）」。
- K-26 は run3 の出力で、sandbox の実行が葉の publish（`ok: true`）まで進んでいる（この機械では skip になっていない）。
- 途中の失敗（run1〜run3）は試験側の誤りで、直した: 中継 script の shebang が nodenv の shim を指していた／試験の PATH に node が無かった／`Out::leaf()` が複数行の JSON を行ごとに parse していた。
- `rustfmt --check --edition 2024` は終了 code 0（crate の edition は 2024）。

### Red のままの 2 件（製品未達）

- 合成の製品の manifest（`packages/commands/.manifest/toolconfig.json`）の `npm publish` に `targetBinding` が無い。Server は葉の `target_binding` が在る時だけ資格情報を stdin へ渡すので、製品の manifest のままでは葉へ値が届かない。
- `origin/feat/111-npm-use-adr-0001`（PR #162 の head `49fbfef`）と `origin/integration/80-12-3-npm-use`（`3be7625`）の manifest も、`targetBinding` の出現は 0 件。
- Issue #165 の T1 は「製品の manifest 宣言なしは Red として扱う」なので、期待は変えず Red のまま残した。

### base 単体では compile できない（重要）

- `3be7625`（この branch の基点、PR の base の head）で `cargo test --test npm_use_server_165 --no-run` は失敗する: `superbash::credential` が無い（E0432）、`Runner::with_credentials` が無い（E0599）。
- この 2 つは `origin/feat/96-adr-0001-credential-manager`（`de827c5`、PR #152）に在る。`origin/feat/111-npm-use-adr-0001`（`49fbfef`）には無い。
- `106c33c`・`de827c5` はどちらも `origin/integration/80-12-3-npm-use` の祖先でない。#96 が base に入る前にこの PR を merge すると、この試験 target は compile できない。

### 変更 file

- `packages/superbash/tests/npm_use_server_165.rs`（新規）
- `docs/handoff-165-npm-use-server-test.md`（この文書。新規）

### 未実施・未確認

- Sam による試験 code のレビュー（T4）。
- `packages/superbash` の全部の試験、`packages/commands` の試験、CI、Linux での実行。
- 変異の試験（製品を壊して試験が落ちる事の確認）。
- 製品が `targetBinding` を宣言した後の全件完走（T4 の「#111 製品に対して全件完走」は、今は 10/12）。
- K-22c の結果の識別子（#96 によるので固定していない）。
- push・PR・Development の紐付け・Board と Sam への報告は、この節を書いた時点では未実施。結果は下の追記に書く。

### 次に再開する手順

1. `check_messages` で Board・Sam の返信を読む。
2. この文書の追記で PR の番号・head・`closingIssuesReferences` を確かめる（追記が無ければ、push から未実施）。
3. 製品（#111）が `npm publish` に `targetBinding` を宣言し、#96 が統合枝に入ったら、その合成に対して `cargo test --test npm_use_server_165` を再実行し、12 件の結果を記録する。
4. merge・Close は Board の判断による。

### 第 1 版の追記（PR の提出と Development の紐付け。上の「未実施・未確認」の push・PR の行より新しい状態）

- 試験の commit `bb4c352`（試験 file だけ）と docs の commit `bfddf70` を origin の `test/165-npm-use-server-test` へ push し、PR [#167](https://github.com/agent-hand/superbash/pull/167) を draft で出した（base `integration/80-12-3-npm-use`。本文の先頭に `Closes #165`）。試験 file の固定 SHA は `bb4c352` である。
- 作成の直後は `closingIssuesReferences` が 0 件だった。GraphQL の `addCloseIssueReferences` を 1 回実行した（`issueId` = `I_kwDOV2rQLs8AAAABuPdQlw`、`pullRequestIds` = `PR_kwDOV2rQLs8AAAABbsfSFQ`）。応答は `{"data":{"addCloseIssueReferences":{"clientMutationId":null}}}`。
- 読み戻し: PR #167 は OPEN、draft、base `integration/80-12-3-npm-use`、その時の head `bfddf70`、`mergeable: MERGEABLE`、files は試験 file（+1114）とこの引継ぎ文書の 2 つ、`closingIssuesReferences` に #165 が在る。Issue #165 は OPEN、`closedByPullRequestsReferences` は #167。
- この追記の commit は docs だけで、head は 1 つ進む。merge・Close・draft の解除は行っていない。
- Board と Sam への報告は、この追記を書いた時点では未実施。CI（`gh pr checks`）は読んでいない。

### 第 1 版の追記 2（Board と Sam への報告。上の追記の「報告は未実施」「CI は読んでいない」より新しい状態）

- 上の追記の commit は `3ba62ff`。push の後の読み戻しで、PR #167 は OPEN、draft、head `3ba62ff`、`closingIssuesReferences` に #165。`gh pr checks 167` は「no checks reported」（CI の結果は無い）。
- agent-messenger で報告を送った（どちらも送信の応答は `Message sent`）。
  - Board: instruction `bb-6ic18r` への `reply`（protocol `bantou-board` 0.10.0）。
  - Sam: 同じ内容の message。
- 報告で判断を仰いだ点: (1) #111 の製品に `npm publish` の `targetBinding` の宣言を足す対応の要否と担当、(2) #96 を `integration/80-12-3-npm-use` に入れる順序。
- この追記を書いた時点で、Board・Sam からの返信は無い（直前の `check_messages` は `No new messages`）。
- 残作業は上の「次に再開する手順」のとおり。この追記の commit も docs だけで、head は 1 つ進む。試験 file は `bb4c352` から変えていない。

### 第 2 版の追記（Sam レビュー対応。Board の instruction `bb-p2bgol`。上の「K-22c は識別子を固定していない」「固定 SHA は bb4c352」より新しい状態）

- 指示: 製品の manifest 欠落の Red 2 件は保持。他の registry の routing は決めない。K-25 は既存の `status_path` で `exited`・`exit_code=0`・出力の非露出まで assert。K-26 は実測ログで SKIP でない sandbox 実行と書込拒否の根拠を確認。K-22c は `not_registered` と葉 0 に合わせる。試験 code だけ最小修正、変更した対象だけ 1 回確認、製品変更・新しい PR・追加文書・Development の再操作なし。
- 変更（試験 file だけ。commit `19df539`、+50 −34。これが試験 file の新しい固定 SHA）:
  - K-25: 起動の結果の `status_path` を `common::wait_for`（既存、上限 60 秒）で観測し、`state=exited`・`exit_code=0` を assert。output file・status file・`read_background` の結果に合成の値が無い事、`read_background` でも `exited`・`exit_code=0` を assert。publish の記録と tmp の削除を待つだけの判定と、自前の `wait_for` は削除した。
  - K-22c: `not_registered` と、葉 0・npm 0 を assert。
  - K-26: 判定は変えず、実行の根拠を 1 行出力する。
- 実測（変更した 3 件だけを 1 回。ローカル Darwin arm64、対象は #96 `de827c5` + #111 `106c33c` の local 合成、`cargo test --test npm_use_server_165 -- k25 k26 k22c --nocapture --test-threads=1`）: `3 passed; 0 failed; 9 filtered out`。
  - K-26 は SKIP でない: `leaf.sandbox=true`。偽 npm の publish・ping の両方で `probe={wrote:false, listed:false, writeError:EPERM, listError:EPERM}`。
- push の後の読み戻し: PR #167 は OPEN、draft、base `integration/80-12-3-npm-use`、head `19df539`、`closingIssuesReferences` は #165。Development の再操作はしていない。
- 未実施・未確認:
  - `t1_*` の 2 件は今回は再実行していない（前回の実行で失敗。期待は変えていない）。変更の後の 12 件の通しは実行していない。
  - 指示の前に始めた `packages/superbash` の全 target の実行は途中で終了させた。途中までの結果: lib 68 件と `apps`・`box`・`cachefix`・`cli_args`・`connection`・`consumer_schema`・`credential_root` は成功。`credential_manager` は 12 件に FAILED の表示。`exec_project_env` は合成の上で compile できない（`Runner::with_credential_root` が無い）。この 2 つの原因は調べていない。`e2e` 以降は未実行。
  - CI の check の報告、Linux、変異の試験は前の版のとおり未実施。base `3be7625` 単体で compile できない点（#96 が要る）も変わらない。
- 撤収: 自分の build の生成物を削除した（`.scratch/t165-synth/target` 2,304,728 KB + worktree の `target` 1,135,896 KB = 3,440,624 KB）。source と worktree は残している。再実行には再 build が要る（合成は repo の外の `.scratch/t165-synth`。試験 file は commit と同じ内容を写してある）。
- 報告: Board へ `bb-p2bgol` の `reply`、Sam へ同じ内容の message を送った（どちらも送信の応答は `Message sent`）。
- 次に再開する手順: (1) #111 の製品に `npm publish` の `targetBinding` が入り、#96 が `integration/80-12-3-npm-use` に入ったら、その合成で 12 件を通して実行し結果を記録する。(2) Board・Sam の判断（前の版の 2 点）を `check_messages` で確認する。
- この追記の commit は docs だけで、head は 1 つ進む。試験 file は `19df539` から変えていない。

### 第 3 版の追記（合成 HTTP fixture の設計の先行。Board の instruction `bb-hgwv64`。2026-12-31。上の第 2 版の「次に再開する手順」より新しい状態）

- 指示: 範囲は T2/E2・T3/E3 の確定分だけ。PR #167 の既存 12 件、#106 の改訂中の契約、最新の共通 `6896d2ea` を照合する。既決の共通条件を再利用し、実外部 CLI への期待を取り除く合成 HTTP fixture の設計だけを先行する。#106 の直接 API の細部と未確定の期待は決めない。製品変更なし。#108 の葉試験は触らない。push・merge・close なし。
- この版で行った事は読み取りと、この追記だけである。試験 file・製品・PR は変えていない。build と `cargo test` は実行していない。

#### 照合で確かめた事実（読み取り）

- 枝: `test/165-npm-use-server-test` は `1169c7f` で、upstream と同じ。PR #167 は OPEN・draft、base `integration/80-12-3-npm-use`、head `1169c7f`。
- `6896d2ea`（PR #186 の merge）はこの枝の祖先でない。merge-base は `0ab2d5d9`、枝だけの commit が 47、`6896d2ea` だけの commit が 150。この枝の HEAD には `packages/superbash/src/credential.rs` が無い。`.scratch/t165-synth`（`0f9ed00`）も `6896d2ea` を含まない。
- `6896d2ea` に在る共通 I/F（試験の import と呼出しに対応する物）:
  - `credential.rs`: `ScopeId::Project(String)`、`put(&ScopeId, command_name, &Value)`、`get(&ScopeId, command_name)`。code `not_registered`（35 行）。
  - `mcp/exec.rs`: `Runner::with_credentials(manager, root: Option<PathBuf>)`、`with_sandbox(Sandbox)`、`read_background`、`status_path`。
  - `mcp/http.rs`: `bind(host, port)`、`run_connections(ConnectionServer)`。header 欠落の `scope_unbound`（351 行）。
  - `mcp/server.rs`: `ConnectionServer::new(Arc<dyn Prepare>, RunnerFactory)`、`RunnerFactory`（911 行）、`PROJECT_HEADER = x-superbash-project`（519 行）、`credential_scope` が `scope_unbound`・`scope_invalid` を返す（604〜610 行）、`run_in_background`・`read_background`。
  - `mcp/server.rs` 444〜: `targetBinding` の在る葉は、起こす前に `manager.get(&scope, top_name)` で読み、stdin の 1 行の JSON で渡す。読めない時は葉を起こさない。保存の軸は接続元キーと最上位 command 名だけ。
  - `config.rs`: `TargetBinding { credentialRef, targetArg? }`。
- `6896d2ea` の製品の manifest: `npm publish` に `targetBinding` は無い（HEAD も同じ）。`tools.npm.sandbox` は `network: true`。
- `6896d2ea` の npm の葉（`packages/commands/src/npm/lib/npm.ts`）は `tar`（42 行）と `npm`（144 行）を子 process で起こす。`fetch` などの直接 API の code は grep で見つからなかった。
- `6896d2ea` に在る合成 HTTP の先例: `tests/gitea_scope_e2e.rs` の `start_gitea`（`TcpListener` を `127.0.0.1:0` で開き、method・path・小文字の head・body を記録し、(method, path) の表で固定の応答を返す）、`tests/credential_scope_137_seed.rs` の `spawn_api`（head を記録して 500 を返す）と `start_server`・`connect`・`seed`。`tests/sandbox.rs` 88 行は、`network: true` の tool だけが 127.0.0.1 の試験の server へ繋げる事を見ている。
- #106 の改訂中の契約: 最新は worktree `repo/spec-106-publish-http` の `31957b2`（ローカルだけ、upstream 無し、1390 行）。14 章は未承認で、受入条件 A-1〜A-13 は「どれも未実施」、確かめは合成の受け口（loopback）だけ（F13）と書く。14.7 に残る判断点が 2 つ在る（組 B の file の選択の基準、【#101 候補】の型: `kind: private-registry`・`expiresAt` の null・`http` の registry を受けるか）。`repo/spec-106`（`4aafdaf`）の本文は npm CLI を起こす前提のままである。

#### 合成 HTTP fixture の設計（案。試験 code は未作成）

- 置き場: `tests/npm_use_server_165.rs` の中の helper `start_registry()`。形は `start_gitea` に合わせる。
  - `TcpListener::bind(127.0.0.1:0)`、thread で受ける。返すのは base の URL と `Arc<Mutex<Vec<Seen>>>`（`Seen { method, path, head(小文字), body }`）。
  - 応答は (method, path) の表で引く。表は引数で渡し、表に無い要求は 500 を返して記録する。表の中身（ping の path、PUT の path、応答の body）は #106 の 14 章の承認まで空欄にする。
- `Fx` に registry の URL と `Seen` を足し、PATH 先頭の偽 npm（`FAKE_NPM_JS`、135 行〜）とその記録を外す。
- 判定の置き換え:

| 今の判定（行） | 置き換え | 状態 |
|---|---|---|
| `assert_nothing_started`（654）の「葉 0・npm 0」 | 「葉 0・受け口への要求 0 件」 | 固定できる |
| `assert_code`（661）の `not_registered`・`scope_unbound`・`scope_invalid` | 変えない | 固定できる |
| `assert_stdin`（677）の 1 行の JSON（`credentialRef`・`credentials`） | 変えない（`SHIM_JS` の記録） | 固定できる |
| `assert_no_leak`（640） | 対象に受け口の記録を足す（拒否の系では head・body に合成の値が無い事） | 固定できる |
| K-25 の `status_path`・`read_background`・`exited` | 変えない。`exit_code=0` は葉の成功に依る | 一部が未確定 |
| `assert_npm_used`（745）・`assert_published`（833）の偽 npm の argv・userconfig・記録 | 受け口の記録（要求の数、`Authorization`、body）で見る | 未確定（#106） |
| K-26（1080）の偽 npm の中の書込・一覧の probe | probe の置き場を変える（候補: 試験の shim の側。成り立つかは未確認） | 未確定 |

- 残る依存: 実 node（wrapper・葉・`SHIM_JS`）と実 commands の dist は残る。取り除くのは npm・tar への期待である。

#### 固定差分（確定した共通 I/F だけで決まる分）

- 対象の件: K-20（未登録）、K-22（別の接続元キー）、K-22c（別の top command）、K-22d の 2 件（header の欠落と不正）。葉を起こす前に Server が断るので、受け口への要求 0 件と識別子で判定でき、直接 API の細部に依らない。
- K-22b・K-24・K-25・K-26 は、stdin の受渡し（同じ接続元キーの別 session、background、sandbox の中）の部分だけが固定できる。葉の結果（publish の成否、終了 code、要求の中身）は固定できない。
- この差分の code は書いていない。理由: この枝は `6896d2ea` を含まず `credential.rs` が無いので、枝の上では compile と実行で確かめられない。base を動かす操作は指示に無い。

#### 未確定依存

1. 葉を loopback の受け口へ向ける手段。granular の型は `registry` が `https://registry.npmjs.org/` の固定で、`http` の registry を受ける型（`private-registry`）は【#101 候補】で未承認（14.7 の 2）。これが決まるまで、成功の系（K-24・K-25・K-22b・K-26 の結果の側）は受け口へ届く形を書けない。
2. #106 の 14 章（直接 API）の承認。要求の数・path・`Authorization`・PUT の body・失敗の文は A-2〜A-10 の提案で、未承認・未実施。K-21（別 package を葉が断る）の期待もここに依る。
3. 製品の葉の実装。`6896d2ea` の葉は npm・tar を起こす。直接 API の実装（#111）が入るまで、合成の受け口を使う成功の系は通らない。
4. 製品の manifest の `npm publish` の `targetBinding`。`6896d2ea` にも無く、`t1_*` の 2 件は Red のままである（製品変更は範囲の外）。
5. 試験の base。`test/165-npm-use-server-test` と PR #167 の base（`integration/80-12-3-npm-use`）に `6896d2ea` をどう入れるかは未決。
6. PATH に合成の `npm`・`tar`・`git`・`sh` を置いて 0 件を見る検査（A-6、K-42）を #165 にも持たせるかは未決。
7. `network: true` の npm の tool が sandbox の中から loopback の受け口へ繋がる事は、`tests/sandbox.rs` の先例からの見込みで、npm の葉では実測していない。

#### 未実施・未確認

- 試験 code の作成、build、`cargo test`、CI の確認はしていない。#165 の Issue の本文と PR #172 は、この版では読んでいない。
- 並行の調査 2 件（既存の試験と fixture の棚卸し、共通 scope・sandbox・外部 CLI 無しの検証方法）は完了の記録が在るが、結果の本文は保存済み会話から取り出せなかった。この版の事実は、親が原文を読み直した物だけである。

#### 次に再開する手順

1. 未確定依存の 5（base）の判断を受けたら、`6896d2ea` を含む base の上で固定差分の 5 件を `start_registry()` へ書き換え、その 5 件だけを実行して記録する。
2. 未確定依存の 1・2 が決まったら、応答の表を埋め、成功の系（K-24・K-25・K-22b・K-26・K-21）を書き換える。
3. Board・Sam の返信を `check_messages` で確認する。

- この追記の commit は docs だけで、ローカルに在る（push していない）。試験 file は `19df539` から変えていない。

### 第 3 版の追記 2（Board と Sam への報告。上の「次に再開する手順」の 3 より新しい状態）

- Board へ `bb-hgwv64` の `reply`、Sam へ同じ内容の message を送った（どちらも送信の応答は `Message sent`、delivery は pull）。内容は第 3 版の照合・設計案・固定差分・未確定依存・未確認のとおりで、報告に書いた commit は `699ca77` である。
- 判断を仰いだ点: 未確定依存の 5（試験の base へ `6896d2ea` をどう入れるか）と 1（葉を loopback の受け口へ向ける手段）。
- この追記を書いた時点で、返信は読んでいない。
- 残作業と再開の手順は第 3 版の「次に再開する手順」のとおり。この追記の commit も docs だけで、ローカルに在る（push していない）。試験 file は `19df539` から変えていない。

### 第 3 版の追記 3（並行の調査 ① の結果の扱い。上の「未実施・未確認」の 2 項目めより新しい状態）

- 並行の調査 ①（既存の K-20〜K-26 の試験と fixture の棚卸し）の結果が親へ届いた。中身は道具の呼出し（試験 file の `async fn ` の検索）の 1 ブロックだけで、棚卸しの表・行番号・引用は無かった。調査 ① の成果は無い物として扱う。
- 調査 ②（共通 scope・sandbox・外部 CLI 無しの検証方法）の結果の本文は、この追記の時点でも親の手元に無い。
- 第 3 版の照合・設計案・固定差分・未確定依存は、親が原文を読み直した物だけで書いてあり、この件で変わらない。Board・Sam へ送った報告も同じ前提（調査 2 件の本文は使っていない）である。
- 未実施: 試験 12 件と helper ごとの依存の表（実 node・偽 npm・実 commands の dist・Server の共通 I/F の別）は作っていない。第 3 版の「判定の置き換え」の表は helper 単位までである。
- この追記の commit も docs だけで、ローカルに在る（push していない）。試験 file は `19df539` から変えていない。

## 第 4 版（Board の instruction `bb-1c72dr`。local 候補への接合と test-only の追加。第 3 版より新しい状態）

### 対象

- 枝: `candidate/165-npm-use-server-test-local`（local だけ。upstream 無し、push していない）。worktree: `repo/cand-165-npm-use-server-test`。
- 元の枝 `test/165-npm-use-server-test`（local `d942fbc`、origin `1169c7f`）と PR #167 は動かしていない。

### 実施した事

1. `d942fbc` から候補枝を作り、`6896d2ea` を `--no-ff` で接合した（`c8747df`。衝突 0 件）。
2. `packages/superbash/tests/npm_use_server_165.rs` の末尾へ追記した（`dd29d44`。354 行の追加、削除 0 行。既存の試験と assert は変えていない）。
   - `start_registry`: loopback の受け口。要求を記録するだけで、どの要求にも 500 と空の JSON を返す。registry の応答の期待は持たない。
   - 拒否の系 5 件: `u165_k20_*`、`u165_k22_*`、`u165_k22c_*`、`u165_k22d_missing_header_*`、`u165_k22d_invalid_header_*`。判定は識別子、葉 0、PATH の合成 npm 0、受け口への要求 0、非露出。
   - 既決の部分だけを見る 4 件: `u165_k24_*`（stdin の 1 行 JSON）、`u165_k22b_*`（同じ接続元キーの別セッション）、`u165_k25_*`（background）、`u165_k26_*`（sandbox）。publish の成否と registry の応答は見ない。
   - 受け口の自己確認 1 件: `u165_registry_fixture_records_requests`。

### 実測（ローカル Darwin arm64、cargo 1.98.1、node v24.16.0、`dd29d44` と同じ内容）

- `cargo test --test npm_use_server_165 u165_`: `10 passed; 0 failed; 12 filtered out`。K-26 は SKIP でなく実行された（`leaf.sandbox=true`）。
- `cargo test --test npm_use_server_165`（file 全体）: `15 passed; 7 failed`。
  - 成功した既存 5 件: `k20`、`k22`、`k22c`、`k22d` の 2 件。
  - 失敗した既存 7 件: `t1_*` の 2 件、`k21`、`k22b`、`k24`、`k25`、`k26`。
- `cargo fmt --check`: 整形の後は終了 code 0。`cargo clippy --test npm_use_server_165`: 試験 file への警告 0 件（lib の `exec.rs:351` に既存の警告 1 件）。

### 失敗した既存 7 件について確かめた事

- `t1_product_manifest_declares_npm_target_binding`: 製品の manifest に `targetBinding` が無い。Issue #165 の T1 のとおり Red として残す。
- `k24`・`k22b`・`k26`・`t1_product_manifest_as_is_*`: `assert_published` の `leaf_out["registry"]` が `null`（期待は `https://registry.npmjs.org/`）。
- `k21`: 葉の終了 code が 0（期待は 1）。葉の結果は `ok: true`。
- `k25`: 「npm の env に npm_token がある」。
- 候補枝の状態: #111 の `106c33c` は HEAD の祖先でない。`packages/commands/src/npm` に `stdin`・`credential` を含む file は HEAD で 0 件、`106c33c` で 2 件。`tools/npm/dist` は HEAD と `106c33c` で差が在る（2 files、368 insertions、26 deletions）。
- 上の事実から、`t1_*` 以外の 5 件は、候補枝の葉が stdin の資格情報を使う実装（#111）を持たない事によると見ている。#111 を入れた状態での実行はこの版ではしていないので、原因は確定していない。
- 元の枝 `d942fbc` では比べられなかった（`superbash::credential` が無く E0432、`Runner::with_credentials` が無く E0599 で compile できない）。

### 未実施・未確定

- 成功の系の registry の応答の期待は書いていない（#106 の 14 章の承認待ち）。K-21 の期待も同じである。
- 葉を loopback の受け口へ向ける手段は未確定。`u165_*` の「受け口への要求 0 件」は、葉が受け口の URL を知らない状態での観測である。
- 既存 7 件の期待は変えていない。#111 と製品の manifest の宣言が入るまで Red のままである。
- `packages/superbash` の他の試験 target と CI は実行していない。push・PR の更新・製品の変更はしていない。

### 次に再開する手順

1. Board・Sam の判断を受ける: 候補枝へ #111（`106c33c`）を入れるか、候補の差分を PR #167 の支線へどう載せるか。
2. #111 が入った base で `cargo test --test npm_use_server_165` を再実行し、22 件の結果を記録する。
3. #106 の 14 章と受け口への向け先が決まったら、`start_registry` の応答の表を埋め、成功の系と K-21 を書き換える。
- 取り消し: `git worktree remove repo/cand-165-npm-use-server-test` と `git branch -D candidate/165-npm-use-server-test-local`。

## 第 5 版（Board bb-bfye6m。#101 の登録型 `private-registry` の合成 credential。第 4 版より新しい状態）

- 対象: worktree `repo/cand-165-npm-use-server-test`、枝 `candidate/165-npm-use-server-test-local`（local だけ、push していない）。
- 実施: `packages/superbash/tests/npm_use_server_165.rs` の末尾へ 290 行を追記し、試験 file だけを commit した（`dfe3983`）。既存の試験と assert は変えていない。製品は変えていない。
  - helper: `private_registry_credential`（`kind: "private-registry"`・`registry` は合成の受け口の loopback の http URL・`token`・`expiresAt: null`）、`assert_stdin_private`、`assert_leaf_received_private`。
  - 試験 8 件: `u165_pr_k22_*`、`u165_pr_k22c_*`、`u165_pr_k22d_missing_*`、`u165_pr_k22d_invalid_*`（識別子・葉 0・PATH の合成の npm 0・受け口への request 0・一時の置き場が空・非露出）、`u165_pr_k24_*`、`u165_pr_k22b_*`、`u165_pr_k25_*`、`u165_pr_k26_*`（葉 1 回・stdin が 1 行の JSON・`credentials` の key が 4 つ・値と token の hash が登録と同じ・葉の env に保存の根が無い・非露出。K-25 は background の state が `exited`、K-26 は `leaf.sandbox=true`）。
- 実測（`cargo test --test npm_use_server_165 -- --nocapture`、候補枝、`dfe3983` の内容）: 30 件で 23 passed・7 failed。`cargo fmt --check` は終了 code 0。
  - `u165_*` は 18 件すべて ok（第 4 版の 10 件と今回の 8 件）。K-26 の 2 件は SKIP でなく実行された（`leaf.sandbox=true`）。
  - 既存の `k20`・`k22`・`k22c`・`k22d` の 2 件は ok。
  - 失敗の 7 件は第 4 版と同じ名前: `t1_*` の 2 件、`k21`、`k22b`、`k24`、`k25`、`k26`。panic の位置は、`t1_product_manifest_declares_*` が 857 行（`targetBinding` が Null）、`k24`・`k22b`・`k26`・`t1_*_as_is_*` が 840 行（葉の結果の `registry` が Null、期待は npmjs の URL）、`k21` が 1009 行（終了 code が 0、期待は 1）、`k25` が 770 行。既存の assert は弱めていない。
- 見ていない事（未確定・未検証）:
  - 実 HTTP の応答、直接 publish の詳細、葉の終了 code、受け口へ届く request の形（#106 の確定待ち）。成功の系の `u165_pr_*` は、受け口へ request が届いたかどうかを判定していない。
  - 「非 loopback の http の拒否」は試験にしていない（登録の側の検査で、この file の範囲の外と置いた）。
  - 葉が `private-registry` の型をどう扱うかは読んでいない。確かめたのは、Server の保存（`put`）がこの型の record を受け、葉の stdin へそのまま渡る事だけである。
- 変えていない物: 元の枝 `test/165-npm-use-server-test`（local `a7718ce`、origin `1169c7f`）、PR #167、製品。push・実 registry・秘密・Actions は使っていない。
- 残作業: 既存の成功の系（`k24`・`k22b`・`k25`・`k26`・`k21`・`t1_*`）の期待の書き換えは、#106 の 14 章（直接 API）と葉の実装（#111）、製品 manifest の `targetBinding` が決まってから。
- 次に再開する手順: 1) `cd repo/cand-165-npm-use-server-test && git log --oneline -5` で `dfe3983` とこの版の commit を確かめる。2) `cd packages/superbash && cargo test --test npm_use_server_165` で 23 passed・7 failed を再現する。3) Board・Sam の返信を `check_messages` で読み、決まった応答の表を `start_registry` へ入れる。

### 第 5 版の追記 1（Board と Sam への報告。第 5 版の「次に再開する手順」の 3 より新しい状態）

- Board へ `bb-bfye6m` の `reply`、Sam へ同じ内容の message を送った（どちらも送信の応答は `Message sent`、delivery は pull）。内容は第 5 版の実施・実測・見ていない事・変えていない物のとおりで、報告に書いた commit は `dfe3983` と `616f9a9` である。
- Sam へ判断を仰いだ点: 1) 非 loopback の http の拒否を #165 の試験 file に持たせるか。2) 既存の成功の系の期待の書き換えは、#106 の 14 章・#111・製品 manifest の `targetBinding` の確定後でよいか。
- この追記を書いた時点で、返信は読んでいない。
- 残作業と再開の手順は第 5 版のとおり。この追記の commit も docs だけで、ローカルに在る（push していない）。試験 file は `dfe3983` から変えていない。

## 第 6 版（Board bb-jep291。確定仕様 14.12 の直接 API の Server 結合。第 5 版より新しい状態）

### 対象

- worktree `repo/cand-165-npm-use-server-test`、枝 `candidate/165-npm-use-server-test-local`（local だけ。upstream なし、push していない）。
- 元の枝 `test/165-npm-use-server-test`（local `a7718ce`、remote `1169c7f`）と PR #167 は変えていない。

### 実施した事

- 試験 file `packages/superbash/tests/npm_use_server_165.rs` だけを変えた（commit `5a7203f`、249 行の追加・1 行の削除）。製品・manifest・既存の試験と assert は変えていない。
- `start_registry()` は今までどおり全部の request に 500 を返す。新しい `start_registry_with(true)` だけが、`GET …/-/ping` に 200、PUT に 201、他に 404 を返す。
- `u165_d_*` の 4 件を足した。登録は #101 の登録型（`private-registry`）、manifest は `Manifest::Declared`（写しにだけ宣言を足した試験専用）。
  - `u165_d_registry_fixture_answers_ping_and_put`: 受け口の自己確認。
  - `u165_d_k24_*`・`u165_d_k25_*`（background）・`u165_d_k26_*`（sandbox）: 登録先への request が token の無い ping 1 件と登録の token の付いた PUT 1 件だけである事、host の設定（偽）が指す別の受け口への request が 0 件、PATH の合成の npm が 0 件、非露出。
- 見ない事（葉の試験 #108・#111 の範囲として外した）: 引数の誤り、宛先の不一致、lifecycle script、dry-run、pack の中身、PATH の `tar`・`git`・`sh` の記録、PATH が空の実行、body の field の細部。

### 実測（ローカル、`5a7203f`）

- `cargo test --test npm_use_server_165`: 34 件のうち 24 passed、10 failed。`cargo fmt --check` は終了 code 0。
- 通った物: `u165_*`・`u165_pr_*` の 18 件、`u165_d_registry_fixture_answers_ping_and_put`、既存の `k20`・`k22`・`k22c`・`k22d` の 2 件。
- 失敗（新。Red）: `u165_d_k24_*`・`u165_d_k25_*`・`u165_d_k26_*` の 3 件。どれも「登録先への request が ping と PUT の 2 件でない: []」（0 件）で止まった。K-26 は `leaf.sandbox=true` の出力が在り、SKIP ではない。
- 失敗（既存 7 件。この版の前から失敗中）: `t1_*` の 2 件、`k21`、`k22b`、`k24`、`k25`、`k26`。第 4 版の「失敗した既存 7 件について確かめた事」のとおりで、この版では調べ直していない。
- この枝の葉は `packages/commands/src/npm/lib/npm.ts` の 40 行目で `which('tar', env)`、98 行目で `which('npm', env)` を呼ぶ（読み取りで確認）。

### 未実施・未確認

- Red の 3 件は、最初の assert（request の件数）で止まるので、その後の assert（Authorization、body、host の受け口 0 件、PATH の合成 npm 0 件）は一度も実行されていない。直接 API の葉（#111）が入った状態での Green は未確認。
- Red の 3 件で、PATH の合成の npm が実際に起きたかは測っていない。
- sandbox の中から loopback の受け口へ繋がる事は、葉が request を出していないので未実測のまま。
- 既存の成功の系（失敗中の 7 件）の期待の書き換えはしていない。
- 製品 manifest の `npm publish` の `targetBinding` は無いまま（`t1_*` は Red）。

### 次に再開する手順

1. #111（葉の直接 API）がこの候補枝へ入ったら、`cd packages/superbash && cargo test --test npm_use_server_165 u165_d_` を実行し、3 件の後半の assert まで通るかを見る。
2. 通らない assert が在れば、確定仕様 14.12 と照らして、試験の期待と葉のどちらが違うかを Board・Sam へ報告する（試験を弱めて通さない）。
3. 既存の 7 件の扱い（書き換えるか、`u165_d_*` へ置き換えるか）は Board の判断を受けてから行う。

### 第 6 版の追記 1（Board と Sam への報告。第 6 版の「次に再開する手順」より新しい状態）

- Board へ `bb-jep291` の `reply`、Sam へ同じ内容の message を送った（どちらも送信の応答は `Message sent`、delivery は pull）。内容は第 6 版の実施した事・実測・未実施・未確認のとおりで、報告に書いた commit は `5a7203f` と `723cb67` である。
- 報告に書いた終了条件: #111 が候補枝へ入った後に、`u165_d_` の 3 件が後半の assert まで通る事。
- 判断を仰いだ点: 既存の 7 件を書き換えるか、`u165_d_*` へ置き換えるか。
- 報告の後の `check_messages` は `No new messages` で、この追記の時点で返信は読んでいない。
- 残作業と再開の手順は第 6 版の「次に再開する手順」のとおり。この追記の commit も docs だけで、ローカルに在る（push していない）。

## 第 7 版（Board bb-d623tk。旧 7 件の対応表と先行修正。作業中。第 6 版より新しい状態）

### 指示の原文（bb-d623tk、from sam-http、2026-12-31T05:39:41Z。受領は返信済み）

> #165 同作業の判断回答。5a7203fの新3Redは#111実装で完走確認。旧7件は新仕様と1対1で照合し、旧外部CLI・旧資格形式を前提にした期待のみ変更、既存検証項目が新u165_d_*に全て包含される場合だけ置換可。独自の否定条件・非露出・同期/background/sandbox・引数や結果の契約は維持、skip/弱化不可。7件の対応表を作り、#111に依存しない修正は先行、残りは#111候補で一度だけ実走。製品変更なし、同じ試験反復不要、合成のみ、レビュー前pushなし。

### 着手時に読み取りで確かめた事実（2026-12-31）

- 候補枝の HEAD は `69c2f81`、作業ツリーは clean。元の枝 `test/165-npm-use-server-test` は local `a7718ce`、remote `1169c7f`。
- 旧 7 件: `t1_product_manifest_declares_npm_target_binding`、`t1_product_manifest_as_is_delivers_registered_credential`、`k24_registered_execute_passes_one_line_json_and_publishes`、`k25_background_execute_passes_the_same_stdin`、`k22b_same_key_other_session_receives_the_same_credential`、`k21_other_package_is_refused_by_the_leaf_without_npm`、`k26_sandbox_hides_the_root_and_allows_the_temporary_config`。
- #111 の候補: `106c33c` と `624e476`（`feat/111-npm-use-direct-api`）は、葉が `which('npm')` のままで `fetch`/`node:http` が 0 件、manifest の `targetBinding` が 0 件。直接 API の実装は worktree `repo/impl-111-direct-api` に未 commit の変更として在るだけ（commit は無い）。
- この環境の git は `git merge-tree --write-tree` を受け付けない（旧形式だけ）。合成の予行は別の手段が要る。

### 状態

- 対応表は下に書いた。先行修正（試験 file の編集）と #111 候補での一度の実走は未実施（この節を書いた時点）。

### 旧 7 件の対応表（確定仕様との 1 対 1 の照合。試験 file の編集の前の判定）

根拠: 旧 7 件の本体（`npm_use_server_165.rs` 850〜1130 行）、確定仕様の K-20〜K-26 の行（`/tmp/spec106.md` 325〜334 行）と 14.1 の表、第 4 版の「失敗した既存 7 件について確かめた事」。失敗の原因は第 4 版の観測のままで、#111 を入れた実走では確かめていない。

| 旧試験 | 確定仕様の行 | 第 4 版で観測した失敗 | 旧外部 CLI・旧資格形式を前提にした期待（変える対象） | 維持する独自の検証 | `u165_d_*` への包含 | 処置 | #111 への依存 |
|---|---|---|---|---|---|---|---|
| `t1_product_manifest_declares_npm_target_binding` | Issue #165 の T1（製品の manifest の `targetBinding.credentialRef = npm`） | 製品の manifest に `targetBinding` が無い | 無い | 宣言の有無の判定そのもの | 対応する `u165_d_*` が無い | 変えない。置換しない | 製品の宣言が入るまで Red（製品変更はこの作業の範囲の外） |
| `t1_product_manifest_as_is_delivers_registered_credential` | T1 と K-24 | 結果の `registry` が null（期待は npmjs） | granular＋npmjs の record、`assert_published` の中の偽 npm の起動・一時の設定 file・結果の `registry` = npmjs | 製品の manifest のまま（`Manifest::Product`）で届く事、stdin の形、非露出 | 成り立たない（`u165_d_*` は `Manifest::Declared` だけ） | 名前を残し、期待だけ変える | 在る（宣言と直接 API の葉） |
| `k24_registered_execute_passes_one_line_json_and_publishes` | K-24 | 同上 | 同上 | stdin が 1 行の JSON、`credentials` の key、成功の結果の契約、非露出 | 成り立たない（`u165_d_k24` は結果の `registry` を見ていない） | 名前を残し、期待だけ変える | 在る |
| `k22b_same_key_other_session_receives_the_same_credential` | K-22b | 同上 | 同上 | 別の initialize の 2 つのセッションの両方で同じ資格情報が届く事 | 対応する `u165_d_*` が無い | 名前を残し、期待だけ変える | 在る |
| `k25_background_execute_passes_the_same_stdin` | K-25 | 「npm の env に npm_token がある」 | `assert_npm_used`、「一時の設定の dir が残っていない」、granular＋npmjs | 起動の結果の `id`・`status_path`・`output_path`、status file の `state`=exited・`exit_code`=0、output file・status file の非露出、`read_background` の `state`・`exit_code`、`assert_no_leak` | 成り立たない（`u165_d_k25` は `read_background` の `state`・`exit_code` を見ていない） | 名前を残し、期待だけ変える | 在る |
| `k21_other_package_is_refused_by_the_leaf_without_npm` | K-21（葉が stdin を受けて終了 code 1、npm は起動しない、`not_registered` ではない） | 葉の終了 code が 0、`ok: true` | 無い（期待は確定仕様の行のまま） | 全て | 対応する `u165_d_*` が無い | 変えない。置換しない | 在る（葉が stdin の資格情報を検査する実装） |
| `k26_sandbox_hides_the_root_and_allows_the_temporary_config` | K-26 | 結果の `registry` が null | `assert_published`、「一時の設定 file」、偽 npm の probe に依る「保存の根へ書けない」の観測 | 保存の根が一時の dir の外に在る前提の検査、`leaf.sandbox` = true、env に保存の根が無い事、保存の根への書込の拒否、保存の根に `probe-*` が出来ない事、skip の条件 | 成り立たない（`u165_d_k26` は保存の根への書込の拒否を見ていない） | 名前を残し、期待だけ変える。probe は葉の側の process（shim）へ移して観測を保つ | 在る（成功の系）。probe の移設は依存しない |

- 置換は 0 件である。7 件のどれも、既存の検証項目が `u165_d_*` に全て包含される条件を満たさない。
- 変える期待の向け先: record を #101 の登録型 `private-registry`（loopback の受け口）にし、偽 npm の起動 0 件と、受け口への直接の request を見る。結果の `registry` は、確定仕様 14.1 の「明示の `--registry` の値。無ければ null」に合わせる。
- 未決: K-26 の行の「一時の設定 file は作れる（U-3）」は、14.1 の「子 process 0 件」「host の設定を読まない」の下で観測の対象が無くなる。この部分の期待の扱いは Board・Sam へ確かめる。
- #111 の候補: 直接 API の葉を持つ commit は見つかっていない（上の「着手時に読み取りで確かめた事実」）。一度の実走は、候補の commit が出来るまで実施できない。

### 第 7 版の追記 1（先行修正と実測。上の「状態」より新しい状態）

#### 実施した事（試験 file `packages/superbash/tests/npm_use_server_165.rs` だけ。製品は変えていない）

- 旧 helper の `arg_after`・`assert_npm_used`・`assert_published`（112 行）を消し、`assert_published_direct` を足した。見る事: protocol の誤りでない、葉の結果の `ok`=true・`name`、結果の `registry` が null（確定仕様 14.1）、終了 code 0、誤りでない、葉の起動 1 回と stdin（`assert_leaf_received_private`）、登録先への ping 1 件と登録の token の PUT 1 件だけ・host の設定が指す受け口 0 件・PATH の合成の npm 0 件（`assert_direct_publish`）、非露出（`assert_no_leak`）。
- 消した `assert_npm_used` の検査（npm の env の禁止 key、host の `.npmrc` を使わない、npm の設定に host の認証が無い、一時の設定 file の mode・置き場・中身、`--registry` の引数、publish の対象の dir）は、偽 npm の起動を前提にした観測である。直接 API の側では「PATH の合成の npm 0 件」「host の設定が指す受け口への request 0 件」「PUT の Authorization が登録の token の 1 件」に替えた。1 対 1 の置き換えではない項目（file の mode、publish の対象の dir の引数）は観測の対象が無くなる。この扱いはレビューで確かめる。
- 期待を変えた 5 件: `t1_product_manifest_as_is_delivers_registered_credential`、`k24_registered_execute_passes_one_line_json_and_publishes`、`k22b_same_key_other_session_receives_the_same_credential`、`k25_background_execute_passes_the_same_stdin`、`k26_sandbox_hides_the_root_and_allows_the_temporary_config`。record を `private_registry_credential`（loopback の受け口）にし、host の設定（偽）を別の受け口へ向けた。試験の名前、`Manifest::Product`、2 つのセッション、background の `id`・`status_path`・`output_path`・status file・output file・`read_background` の検査、sandbox の前提の検査・skip の条件・`leaf.sandbox`・保存の根に `probe-*` が出来ない検査は残した。
- `k22b` は、2 つ目のセッションの前に受け口の記録も空にする（`reg.seen` の clear）。
- `k26` の「保存の根へ書けない」の観測を、偽 npm から中継の script（shim）へ移した。shim は `FAKE_PROBE_DIR` が在る時（sandbox の試験だけ）に書込を試みて `probe` を記録する。`k26` は `probe` が object である事と `wrote`=false を見る。
- 変えていない 2 件: `t1_product_manifest_declares_npm_target_binding`、`k21_other_package_is_refused_by_the_leaf_without_npm`。
- 置換・削除・skip にした試験は 0 件。試験の数は 34 件のまま。

#### 実測（ローカル Darwin arm64、2026-12-31）

- `cargo fmt` の後、`cargo test --test npm_use_server_165 --no-run` は成功、warning 0 件。
- `cargo test --test npm_use_server_165 -- u165_ k20_ k22_ k22c_ k22d_ --skip u165_d_k2` : 24 passed、0 failed、10 filtered out。`u165_k26`・`u165_pr_k26` は SKIP でなく実行（`leaf.sandbox=true`）。shim の変更の後も、#111 に依存しない物は通っている。

#### 未実施・未確認

- 旧 7 件（`t1_*` 2 件、`k24`、`k25`、`k22b`、`k21`、`k26`）と `u165_d_k24`・`u165_d_k25`・`u165_d_k26` の計 10 件は、先行修正の後に一度も走らせていない。通るかは未確認。
- #111 候補での一度の実走は未実施。阻害要因: 直接 API の葉を持つ commit が無い。`feat/111-npm-use-direct-api`（`624e476`）の葉は `which('npm')` のまま、manifest の `targetBinding` は 0 件。直接 API の実装は worktree `repo/impl-111-direct-api` の未 commit の変更（`toolconfig.json`、`src/npm/lib/npm.ts`、`tools/npm/dist/cli.mjs`・`main.mjs`、新規の `credential-input.ts`・`registered.ts`、handoff）として在るだけ。他の作業の未 commit の変更なので、こちらからは取り込んでいない。
- `k26` の `probe` の記録が、#111 の葉の下で期待の通りに出るかは未確認（`u165_k26` は `probe` を見ていない）。
- 未決: K-26 の行の「一時の設定 file は作れる（U-3）」の期待の扱い、`assert_npm_used` の観測の対象が無くなる項目の扱い。
- push はしていない。レビューは受けていない。

#### 次に再開する手順

1. #111 の直接 API の葉の commit（候補）が出来たかを確かめる: `git -C repo/impl-111-direct-api log --oneline -3` と `git branch -a --list '*111*' -v`。
2. 出来ていたら、候補枝 `repo/cand-165-npm-use-server-test` と候補の commit を、試験専用の一時の worktree で合成する（この環境の git は `git merge-tree --write-tree` を受け付けないので、一時の worktree で `git merge --no-commit` を使う）。元の枝・候補枝へは push しない。
3. 合成の上で `cargo test --test npm_use_server_165` を一度だけ走らせ、34 件の結果を記録する。同じ試験を繰り返さない。
4. 結果と未決の 2 点を Board（`bb-d623tk`）と Sam へ報告する。

### 第 7 版の追記 2（local commit と途中報告。追記 1 より新しい状態）

- 先行修正と追記 1 は、候補枝の local commit `86aa4ef` にした。push していない。元の枝 `test/165-npm-use-server-test` は local `a7718ce`・remote `1169c7f` のまま。
- 2026-12-31、Board（`bb-d623tk` への reply）と Sam へ途中報告を送る操作を行った。内容: 対応表の結論（5 件変更・2 件変更なし・置換 0 件）、実測（24 passed）、未実走の 10 件、阻害要因。送信の成否はこの追記の時点では未確認（次の再開で `check_messages` と返信の有無で確かめる）。
- 判断を仰いだ点: (1) 一度の実走は #111 の候補 commit を待つか、`repo/impl-111-direct-api` の未 commit の現状を試験専用の一時 worktree へ写して走らせるか。(2) 直接 API で観測の対象が無くなる旧検査（一時の設定 file の mode 0600・TMPDIR の下、publish の対象 dir の引数）の扱い。(3) K-26 の「一時の設定 file は作れる（U-3）」の期待の扱い。
- 報告の直前の確認: 未読 0 件。`repo/impl-111-direct-api` は `624e476` のまま、未 commit 7 件。#111 の枝に新しい commit は無い。
- 追記 2 の後の確認（2026-12-31、この行は上の「送信の成否は未確認」より新しい）: Board と Sam への送信は 2 件とも成功の応答（`Message sent`、delivery: pull）を得た。その後の `check_messages` は未読 0 件で、判断 (1)〜(3) への回答はまだ無い。`repo/impl-111-direct-api` は `624e476` のまま未 commit 7 件、#111 の枝に新しい commit は無い。作業は回答待ち・#111 の候補待ちで停止している。
- 一度の実走は未実施のまま。次は、追記 1 の「次に再開する手順」の 1 から。(1) の回答が「未 commit を写して走らせる」なら、手順 2 の合成を、一時 worktree へ `git -C repo/impl-111-direct-api diff` の適用と新規 2 file の写しで行う（`repo/impl-111-direct-api` は書き換えない）。


## 第 8 版（Board `bb-u807ik`。2026-12-31。第 7 版より新しい状態）

### 指示と回答（第 7 版の判断 (1)〜(3) への回答）

- (1) 未 commit の他担当の差分は写さない。#111 の固定 commit 待ちの 10 件は、候補へ接合して一度だけ実走する。
- (2) 旧の一時の `.npmrc` の mode 0600・TMPDIR の下・npm の引数は、新しい HTTP の方式に存在しない。替わりに、資格情報を含む一時の設定 file が生成されない事、外部 CLI 0 件、登録先の明示の一致、payload・attachment の対象、結果の registry、既存の非露出を見る。
- (3) K-26 の「一時の設定 file は作れる（U-3）」は旧 CLI に固有で不要。sandbox の実行と保存の根への書込不可は維持。shim による観測は製品変更・権限の緩和なし。
- 受領は Board へ返信済み（送信の成功の応答を得た）。

### 実施内容（試験 file だけ。local commit `769ca3b`、push なし）

- `assert_direct_publish` に 3 つの検査を足した。この helper を通る試験は、旧 5 件（`t1_*_delivers`、`k24`、`k22b`、`k25`、`k26`）と `u165_d_k24`・`u165_d_k25`・`u165_d_k26`。
  - 登録先の明示の一致: 登録先へ届いた 2 件の request の `Host` が、登録の registry（loopback の受け口）の authority と同じ。
  - payload・attachment の対象: PUT の body の `versions["1.0.0"]` の `name`・`version`、`_attachments` の名前が対象の package の名前で始まり、`data` が空でない。
  - `assert_no_credential_config_file`（新規の helper）: 一時の置き場（`fx.tmp`。偽の HOME と記録の置き場を除く）に、名前に npmrc を含む file も `_authToken` を含む file も無い。偽の HOME の `.npmrc` に登録の値が無い。
- 既に在った検査（変更なし）: ping 1 件と登録の token の PUT 1 件だけ、host の設定が指す受け口 0 件、PATH の合成の npm 0 件、結果の `registry` が null、`assert_no_leak`。
- `k26_sandbox_hides_the_root_and_allows_the_temporary_config` の説明から「一時の設定 file は作れる」を外した。試験の名前は PR #167 との対応のために変えていない（名前の後半は旧い期待の名残で、本体はその期待を見ていない）。`leaf.sandbox`=true、`probe.wrote`=false、保存の根に `probe-*` が出来ない検査は維持。
- 試験の数は 34 件のまま。置換・削除・skip は 0 件。製品の変更は無い。

### 旧 5 件の旧 assert と新 assert の対応

| 旧（偽 npm の観測） | 新（直接 API） |
| --- | --- |
| 偽 npm の起動（ping・publish）と引数 `--registry` | PATH の合成の npm 0 件。登録先へ `GET /-/ping` 1 件と `PUT /<package>` 1 件。2 件の `Host` が登録の registry |
| npm の env の禁止 key、host の `.npmrc` を使わない、npm の設定に host の認証が無い | host の設定が指す受け口への request 0 件。PUT の `Authorization` が登録の token の 1 件、ping に `Authorization` 無し |
| 一時の設定 file の mode 0600・TMPDIR の下・中身 | 資格情報を含む一時の設定 file が出来ない（`assert_no_credential_config_file`） |
| publish の対象の dir の引数 | PUT の body の `name`・`dist-tags`・`versions`・`_attachments` の対象が package と同じ |
| 結果の `registry` が npmjs | 結果の `registry` が null（確定仕様 14.1） |
| granular＋npmjs の record と stdin | private-registry の record と stdin（`assert_stdin_private`） |
| K-26: 一時の設定 file は作れる（U-3） | 削除（旧 CLI に固有） |
| K-26: 偽 npm の probe で保存の根へ書けない | shim の probe で保存の根へ書けない（`FAKE_PROBE_DIR` は sandbox の試験だけ） |

### 実測と未実施

- `769ca3b` で `cargo fmt` の後、`cargo test --test npm_use_server_165 --no-run` は成功、warning と error の出力は 0 件。
- 24 件の合格（`u165_*`・`u165_pr_*`・`k20`・`k22`・`k22c`・`k22d`・fixture 2 件）は `86aa4ef` の時点の実測である。`769ca3b` では走らせ直していない。`769ca3b` の変更は `assert_direct_publish` とその新しい helper、K-26 の説明だけで、この 24 件は `assert_direct_publish` を呼ばない。
- 10 件（旧 7 件と `u165_d_k24`・`u165_d_k25`・`u165_d_k26`）は未実走。新しく足した 3 つの検査は、一度も実行で確かめていない（Host の head の形、attachment の名前の形が #111 の葉の実際の request と合うかは未確認）。
- push はしていない。レビューは受けていない。

### 次に再開する手順

1. #111 の固定 commit が出来たかを確かめる: `git branch -a --list '*111*' -v`。`repo/impl-111-direct-api` の未 commit の変更は写さない。
2. 出来ていたら、試験専用の一時の worktree で候補枝と固定 commit を `git merge --no-commit` で合成し、`cargo test --test npm_use_server_165` を一度だけ走らせて 34 件の結果を記録する。
3. push は、差分の確認の結果を Board・Sam が見た後に行う。

### 第 8 版の追記 1（差分の確認。PR #167・12.3 の基点との比較。上の節より新しい状態）

読み取りだけで確かめた事実（2026-12-31、候補枝 `candidate/165-npm-use-server-test-local`）:

- 試験 file の固定 SHA: `769ca3bb8c8d0407e8f4f68cb48d430a144ba7ef`。その後の commit は引継ぎ文書だけ。
- 候補だけの非 merge の commit（`c8747df..HEAD`）が触った file は、`packages/superbash/tests/npm_use_server_165.rs` と `docs/handoff-165-npm-use-server-test.md` の 2 つだけ。製品の path（src・tools・toolconfig・Cargo・package.json）は 0 件。
- `6896d2e..HEAD` の差分は 6 file。上の 2 file の他の 4 file（`docs/handoff-106-npm-use-spec.md`、`docs/handoff-108-npm-use-tests.md`、`docs/specs/npm-credential-use.md`、`packages/commands/tests/npm-credential-use.test.js`）は、PR #167 の基点 `3be7625` に在る物と同一で、PR #167 の head `1169c7f` とも同一。`6896d2e` には無い。候補の作業で足した物ではなく、PR #167 の基点の側から来ている。
- PR #167 の head `1169c7f` は候補の祖先。`1169c7f..HEAD` の試験 2 file の差分は +1393 / -145。
- 候補は merge `c8747df` で `6896d2e`（共通 F6）を含む。PR #167 の base（`integration/80-12-3-npm-use`）へそのまま出すと、`6896d2e` の側の製品の commit が差分に混ざる。試験 file は `6896d2e` の `superbash::credential` などに依るので、`3be7625` の上だけでは compile できない（第 1 版の記録の通り）。
- `origin/integration/80-12-3-npm-use` の head は `98abc10`。`6896d2e` の祖先でも候補の祖先でもない。候補に無い commit が 31 件在り、`docs/specs/npm-credential-use.md` の 14 章（確定仕様 14.12 を含む）と `docs/handoff-106-npm-use-spec.md` の更新を含む。候補の tree の仕様の文書は `3be7625` の版（第 4 版）のままで、試験が参照する 14.1・14.12 の本文は候補の tree に無い。
- `3be7625..98abc10` は試験 2 file を触っていない（この 2 file では衝突しない見込み。合成は試していない）。
- 元の枝 `test/165-npm-use-server-test` は local `a7718ce`・remote `1169c7f` のまま。#111 の枝に直接 API の葉の commit は無い（`feat/111-npm-use-direct-api` は `624e476`、`repo/impl-111-direct-api` は未 commit 7 件）。

未決（Board・Sam の判断待ち）:

- push の先と基点。試験だけの差分にするには、基点が `6896d2e` と `98abc10` の両方を含む必要がある。そういう枝が在るかは確かめていない。
- push はしていない。10 件の一度の実走は未実施（#111 の固定 commit 待ち）。

### 第 8 版の追記 2（Board・Sam への報告。追記 1 より新しい状態）

- 追記 1 の commit は `67b737a`（local だけ、push なし）。試験 file の固定 SHA は `769ca3b` のまま。
- 追記 1 の「そういう枝が在るかは確かめていない」の後に確かめた: local の ref の範囲では、`6896d2e` と `98abc10` の両方を含む枝は 0 件（fetch はしていないので、remote の新しい枝は見ていない）。
- 2026-12-31、Board（`bb-u807ik` への reply）と Sam へ報告を送る操作を行った。内容: 固定 SHA、足した 3 つの検査、K-26 の扱い、実測（compile 成功。24 件の合格は `86aa4ef` の時点）、未実走の 10 件、差分の確認の結果、基点の問題（`6896d2e` の製品 commit の混入、`98abc10` の 31 件）。送信の成否はこの追記の時点では未確認（次の再開で `check_messages` と返信の有無で確かめる）。
- 判断を仰いだ点: push の先と基点。
- 直前の `check_messages` は未読 0 件。

次に再開する手順（上の「次に再開する手順」を置き換える）:

1. `check_messages` で Board・Sam の回答を読む。
2. 基点の指定が在れば、試験専用の一時の worktree でその基点の上に試験 2 file だけの差分を作り、`cargo test --test npm_use_server_165 --no-run` で compile を確かめる。push は指定の後。
3. #111 の固定 commit が出来たら（`git branch -a --list '*111*' -v`）、一時の worktree で `git merge --no-commit` で合成し、`cargo test --test npm_use_server_165` を一度だけ走らせて 34 件の結果を記録する。`repo/impl-111-direct-api` の未 commit の変更は写さない。

- 追記 2 の後の確認（2026-12-31、上の「送信の成否は未確認」より新しい）: Board と Sam への送信は 2 件とも成功の応答（`Message sent`、delivery: pull）を得た。追記 2 の commit は `9a6c196`（local だけ、push なし）。基点の指定への回答と #111 の固定 commit は、この行の時点では確かめられていない（再開の手順 1 と 3 で確かめる）。
- 停止の時点の確認（2026-12-31、上の行より新しい）: `check_messages` は未読 0 件で、push の先と基点への回答はまだ無い。#111 の枝に直接 API の葉の固定 commit は無い（`feat/111-npm-use-direct-api` は `624e476` のまま）。`repo/impl-111-direct-api` の未 commit の変更は 7 件から 9 件に増えていた（他担当の作業が進行中と見える。中身は読んでいない、写していない）。作業は、基点の指定と #111 の固定 commit を待って停止している。再開は上の「次に再開する手順」の 1 から。

## 第 9 版（Board `bb-pek2rx`。2026-12-31。第 8 版より新しい状態）

### 指示

- 12.3 の正式の基点 `98abc104` と共通 F6 `6896d2e` の固定の依存だけを、正規の dependency-only の PR に分ける。PR #167 は保全。未確定の製品差分・未 commit を入れない。
- `98abc104` 起点の専用の依存枝に `6896d2e` を通常 merge。競合は勝手に解消せず報告。push の前に固定 SHA と diff の情報を報告。draft PR は Refs #165（Closes なし）。
- 試験候補 `769ca3b` の 2 file の上積みは、依存枝の正式統合の後に作る。
- 受領は Board へ返信済み（送信の成功の応答を得た）。

### 実施内容（local だけ。push なし、PR 作成なし）

- 枝 `deps/165-12-3-f6`、worktree `repo/dep-165-12-3-f6` を `98abc1041c71989efeef513e5ed8d8c9abf57565` 起点で作り、`6896d2ea7724be923af7af58c2eed576e6c89be0` を `git merge --no-ff` した。競合なし。
- 固定 SHA: merge commit `b744610a3658b672e82d7ea8ba0d1765b4b448ca`。親は `98abc104` と `6896d2ea`。
- 依存枝には他の file を足していない（この引継ぎも候補枝の側にだけ書く）。

### 確認できた事実（読み取り）

- `git ls-remote` で `origin/integration/80-12-3-npm-use` の head は `98abc104` と一致。`6896d2ea` は remote の 6 枝（`integration/80-06-credential-manager` など）に含まれる。
- 両方の基点が HEAD の祖先。`98abc104..HEAD` の first-parent の commit は merge の 1 件だけ。status 0 行。両方の親と中身が違う file は 0 件。
- `98abc104..HEAD` は 42 file（`packages/superbash` 31、`toolconfig.schema.json` 1、docs の handoff 10）。`6896d2ea..HEAD` は 5 file（`docs/adr/0002-npm-no-host-information.md`、`docs/handoff-106-npm-use-spec.md`、`docs/handoff-108-npm-use-tests.md`、`docs/specs/npm-credential-use.md`、`packages/commands/tests/npm-credential-use.test.js`）。
- #165 の試験 2 file は依存枝に無い。

### 未実施・残作業

- 依存枝での build・試験は走らせていない。
- push と draft PR の作成は未実施（Board・Sam の承認待ち）。提案: base=`integration/80-12-3-npm-use`、head=`deps/165-12-3-f6`、Refs #165。
- 2026-12-31、この内容を Board（`bb-pek2rx` への reply）と Sam へ送る操作を行った。送信の成否はこの節の時点では未確認。
- 10 件の一度の実走は未実施（#111 の固定 commit 待ち。`repo/impl-111-direct-api` の未 commit は写さない）。

### 次に再開する手順（第 8 版の手順を置き換える）

1. `check_messages` で push・PR 作成の承認を読む。
2. 承認が在れば `git -C repo/dep-165-12-3-f6 push origin deps/165-12-3-f6` の後、draft PR を作る（Refs #165、Closes なし）。push の前に `git ls-remote origin refs/heads/integration/80-12-3-npm-use` が `98abc104` のままかを確かめる。
3. 依存枝が正式に統合された後、その head の上に `769ca3b` の試験 file と handoff の 2 file だけの差分を作り、`cargo test --test npm_use_server_165 --no-run` で compile を確かめる。
4. #111 の固定 commit が出来たら、一時の worktree で合成して `cargo test --test npm_use_server_165` を一度だけ走らせる。

### 第 9 版の追記 1（送信の成否と停止の時点の確認。上の節より新しい状態）

- 2026-12-31、Board（`bb-pek2rx` への reply）と Sam への push 前の報告は、2 件とも成功の応答（`Message sent`、delivery: pull）を得た。上の「送信の成否は未確認」はこの行で置き換える。
- 第 9 版の commit は `fa66d5b`（候補枝、local だけ、push なし）。試験 file の固定 SHA は `769ca3b` のままで、その後の変更は引継ぎ文書だけ。
- 依存枝 `deps/165-12-3-f6` は `b744610`、status 0 行。`git ls-remote origin refs/heads/deps/165-12-3-f6` は 0 行（remote に無い = push していない）。
- 元の枝 `test/165-npm-use-server-test` は local `a7718ce`・remote `1169c7f` のまま。
- 報告の後の `check_messages` は未読 0 件。push・draft PR の作成への承認はまだ無い。作業は承認待ちと #111 の固定 commit 待ちで停止している。再開は上の「次に再開する手順」の 1 から。

## 第 10 版（Board `bb-wcqnwn`。2026-12-31。第 9 版より新しい状態）

### 指示

- 依存だけの候補 `b744610` の通常 push と、依存だけの draft PR（Refs #165、Closes なし）の提出可。npm の依存の固定は `6896d2` のまま（#197 による新しい F6 の先端 `70a556c5` は入れない）。base/head の読み戻し、対象 diff・正式の祖先を本文へ。PR #167 は不変、merge は Sam。試験だけの後続枝は依存の統合の後、#111 の固定製品まで未検証と明記。
- 受領は Board へ返信済み（送信の成功の応答を得た）。

### 実施内容

- `deps/165-12-3-f6`（`b744610a3658b672e82d7ea8ba0d1765b4b448ca`）を origin へ通常 push した（force なし、新しい枝。push exit 0）。push の直前の `ls-remote` で base は `98abc104`、remote に同名の枝は無かった。
- draft PR #199 を作った: https://github.com/agent-hand/superbash/pull/199 。題「deps: 共通 F6 6896d2e を 12.3 の基点へ取り込む（依存だけ。Refs #165）」。

### 確認できた事実（読み戻し）

- PR #199: state=OPEN、draft=true、base=`integration/80-12-3-npm-use`@`98abc104`、head=`deps/165-12-3-f6`@`b744610`、changedFiles=42、closingIssuesReferences=0 件。
- 作成の後の `ls-remote`: `deps/165-12-3-f6`=`b744610`、`integration/80-12-3-npm-use`=`98abc104`、`test/165-npm-use-server-test`=`1169c7f`。
- PR #167: state=OPEN、draft=true、head `1169c7f` のまま（不変）。
- gh の mergeable は作成の直後で UNKNOWN（確かめ直していない）。gh の commits の件数は 100 と出た（取得の上限と見えるが未確認）。

### 未実施・残作業

- 依存枝での build・試験、PR #199 の CI の結果の確認は未実施。
- merge はしていない（Sam が行う）。
- 試験だけの後続枝は未作成（依存の統合の後に作る）。
- 10 件の一度の実走は未実施（#111 の固定 commit 待ち。`feat/111-npm-use-direct-api` は `624e476` のまま。`repo/impl-111-direct-api` の未 commit は写さない）。足した 3 つの検査は実行で未確認。
- 2026-12-31、この内容を Board（`bb-wcqnwn` への reply）と Sam へ送る操作を行った。送信の成否はこの節の時点では未確認。

### 次に再開する手順（第 9 版の手順を置き換える）

1. `check_messages` で Board・Sam の指示を読む。
2. `gh pr view 199 --json state,mergedAt,mergeable,statusCheckRollup` で PR #199 の状態を確かめる。
3. PR #199 が統合された後、`integration/80-12-3-npm-use` の新しい head の上に、`769ca3b` の試験 file と handoff の 2 file だけの差分の枝を作り、`cargo test --test npm_use_server_165 --no-run` で compile を確かめる。push の先（PR #167 の更新か別の PR か）は指示を待つ。
4. #111 の固定 commit が出来たら、一時の worktree で合成して `cargo test --test npm_use_server_165` を一度だけ走らせ、34 件の結果を記録する。

### 第 10 版の追記 1（送信の成否と停止の時点の確認。上の節より新しい状態）

- 2026-12-31、Board（`bb-wcqnwn` への reply）と Sam への報告は、2 件とも成功の応答（`Message sent`、delivery: pull）を得た。上の「送信の成否は未確認」はこの行で置き換える。
- 第 10 版の commit は `2bc0e19`（候補枝、local だけ、push なし）。試験 file の固定 SHA は `769ca3b` のままで、その後の変更は引継ぎ文書だけ。
- PR #199 の再確認: state=OPEN、draft=true、mergeable=MERGEABLE（上の UNKNOWN はこの行で置き換える）、head=`b744610`、statusCheckRollup は 0 件（CI の check は付いていない、または未開始。どちらかは確かめていない）。本文に Closes・Fixes・Resolves の語は 0 件、`Refs #165` は 1 行。
- 報告の後の `check_messages` は未読 0 件。作業は、PR #199 の統合（merge は Sam）と #111 の固定 commit を待って停止している。再開は上の「次に再開する手順」の 1 から。

## 第 11 版（Board `bb-61khtg`。2026-12-31。第 10 版より新しい状態）

### 指示

- PR #199 は正式に統合された（merge `2c309d0e2c5837b6433264af19b1226d4ae1911e`）。正式 12.3 の新しい head と固定 `b744610` の全 tree の一致を確かめる。PR #167 の head `1169c7f` の履歴を保全し、固定の試験 `769ca3b` と handoff の 2 file を新しい基点へ接合する。通常 FF で更新でき、PR の差分が 2 file だけ・製品差分 0 なら PR #167 を再利用する。force は禁止。困難なら変更・新 PR の前に報告。#111 の未 commit は写さない。10 件は #111 の固定候補で一度だけ。
- 受領は Board へ返信済み（送信の成功の応答を得た）。

### 確認できた事実（読み取り）

- `origin/integration/80-12-3-npm-use` = `2c309d0`（親は `98abc10` と `b744610`）。`2c309d0` と `b744610` の tree は同じ（`a9e7a1fa60d9958e4342d82db2b7e54122c045c7`、差分 0 file）。
- PR #199: state=MERGED（mergedAt 2026-12-31T06:03:27Z）。PR #167: OPEN、draft、head `1169c7f`。
- `1169c7f` と `2c309d0` の merge-base は `3be7625849`。merge-base から `1169c7f` までは 6 commit で、file は試験 file と handoff の 2 つだけ。
- 試験 file の blob: `1169c7f`=`e06d85980d32`、`86aa4ef`=`6664b5de05c8`、`769ca3b` 以降=`a88d298c68de`。

### 実施内容（worktree `repo/pr167-165-ff`、枝 `pr167/165-ff-2c309d0`）

- `1169c7f` 起点の枝に `2c309d0` を `git merge --no-ff` した（merge commit `efbf6480ef780631acb7c8578a11f148f2a6fc91`、親は `1169c7f` と `2c309d0`）。競合なし、両方の親と中身が違う file は 0 件。
- その上に、試験 file（`769ca3b` の blob `a88d298c68de`）と、この handoff（候補枝 `bc46d15` の中身に第 11 版を足した物。先頭 62258 byte は `67b737a` の handoff と一致）の 2 file を 1 commit で置いた。
- `1169c7f` が祖先なので、PR #167 の枝 `test/165-npm-use-server-test` は force なしの通常 push（FF）で更新できる形である。

### 検証の区別

- 24 件の合格（#111 に依存しない物）の実測は、試験 file の blob `6664b5de05c8`（`86aa4ef`）の上での物。現行の blob `a88d298c68de` での実走の有無は、上の第 8 版の記録に従う（この節では走らせていない）。
- 旧 7 件と `u165_d_k24`・`u165_d_k25`・`u165_d_k26` の計 10 件は未実走。#111 の固定の製品 commit が出来るまで未検証。`feat/111-npm-use-direct-api` は `624e476` のまま。`repo/impl-111-direct-api` の未 commit は写していない。
- この節の compile の確認と push の結果は、下の追記に書く（この節の時点では未実施）。

### 次に再開する手順（第 10 版の手順を置き換える）

1. `git ls-remote origin refs/heads/test/165-npm-use-server-test` と `gh pr view 167 --json headRefOid,files,baseRefName` で、PR #167 の head と差分（2 file）を確かめる。
2. `check_messages` で Board・Sam の指示を読む。
3. #111 の固定 commit が出来たら、一時の worktree で合成して `cargo test --test npm_use_server_165` を一度だけ走らせ、34 件の結果を記録する。

### 第 11 版の追記 1（compile の確認。上の節より新しい状態）

- 2 file の commit は `db12ace2e78c194a7ed8b389cfedc86f8092278c`（枝 `pr167/165-ff-2c309d0`。親は merge `efbf648`）。
- `2c309d0..db12ace` の差分は試験 file と handoff の 2 file だけ（どちらも A）。2 file 以外の差分は 0 file。試験 file の blob は `a88d298c68de`。`1169c7f` と `2c309d0` は両方とも祖先。`1169c7f..db12ace` の first-parent は 2 commit。
- `cargo test --test npm_use_server_165 --no-run`（`db12ace` の上、ローカル Darwin arm64）: 終了 code 0。試験の数は 34 件。compile の後の status は 0 行。試験は走らせていない。
- push と PR #167 の読み戻しは、この追記の時点では未実施。結果は次の追記に書く。

### 第 11 版の追記 2（PR #167 の更新と読み戻し。上の節より新しい状態）

- 追記 1 の commit は `42ebdc5ca6561148c349349c990bf3be45075f52`。これを origin の `test/165-npm-use-server-test` へ通常 push した（force なし。`1169c7f..42ebdc5` の FF、push exit 0）。push の直前の `ls-remote` で、枝は `1169c7f`、base は `2c309d0` だった。上の「push と PR #167 の読み戻しは未実施」はこの行で置き換える。
- push の後の読み戻し: `ls-remote` で `test/165-npm-use-server-test`=`42ebdc5`、`integration/80-12-3-npm-use`=`2c309d0`、`deps/165-12-3-f6`=`b744610`。PR #167 は state=OPEN、draft=true、base=`integration/80-12-3-npm-use`@`2c309d0`、head=`42ebdc5`、changedFiles=2（`docs/handoff-165-npm-use-server-test.md` と `packages/superbash/tests/npm_use_server_165.rs`）。gh の mergeable は push の直後で UNKNOWN（確かめ直していない）。
- この追記 2 自身の commit は、この後に同じ枝へ通常 push する（handoff だけの変更。試験 file の blob `a88d298c68de` は変えない）。その SHA と読み戻しは Board・Sam への報告に書く。この追記の時点では、その push と報告は未実施。
- PR #167 の題と本文は、この時点では書き換えていない（題に旧い状態の記述「T1 の 2 件は Red」が残っている）。
- 未実施のまま: 10 件の一度の実走（#111 の固定 commit 待ち）、足した 3 つの検査の実行での確認、PR #167 の CI の結果の確認、レビュー。
- worktree と枝: `repo/pr167-165-ff`（枝 `pr167/165-ff-2c309d0`）が PR #167 の head と同じ履歴を持つ。候補枝 `repo/cand-165-npm-use-server-test`（`bc46d15`）と local の枝 `test/165-npm-use-server-test`（`a7718ce`）は古い状態で、push していない。

### 第 11 版の追記 3（PR #167 の題・本文の書き換え。追記 2 より新しい状態）

- 追記 2 の commit は `232e29fec8c8a6481468973c0801e51348da6f2f`。origin の `test/165-npm-use-server-test` へ通常 push した（force なし。`42ebdc5..232e29f` の FF、push exit 0）。上の「その push は未実施」はこの行で置き換える。
- push の後の読み戻し: PR #167 は state=OPEN、draft=true、base=`2c309d0`、head=`232e29f`、changedFiles=2（handoff +616、試験 file +2051）、statusCheckRollup 0 件、closingIssuesReferences 1 件（本文の `Closes #165`。元から在った行で、変えていない）。
- PR #167 の題と本文を書き換えた（`gh pr edit`、exit 0。head が `232e29f` である事を確かめてから）。旧い記述（試験 12 件、T1 の 2 件は Red、base `3be7625`）を、今の状態（試験 34 件、固定 SHA、差分 2 file、旧 5 件の期待の変更、24 件の合格は blob `6664b5de05c8` での実測、10 件は未実走）に替えた。上の「題と本文は書き換えていない」はこの行で置き換える。
- 書き換えの後の読み戻し: 題は「test(#165): npm 登録済み資格情報利用の Server・実コマンド結合独立試験（K-20〜K-26。直接 API の 10 件は #111 の固定 commit まで未実走）」、draft=true、mergeable=MERGEABLE、changedFiles=2。本文が書いた物と一致するかの確認（末尾の改行と CR を揃えた比較）: yes。最初の確認は shell の構文エラーで結果が出ず、やり直した物である。
- 書き換えの前の題と本文の写しは `/tmp/pr167-title-before.txt` と `/tmp/pr167-body-before.md` に在る（一時の置き場で、残る保証は無い）。
- 現行の blob `a88d298c68de` での実走は 0 件（compile だけ）。24 件の合格は `86aa4ef`（blob `6664b5de05c8`）の時点の実測で、`769ca3b` では走らせ直していない。
- この追記 3 の commit は、この後に同じ枝へ通常 push する（handoff だけ）。push の後、PR の本文の head の SHA の行を新しい SHA に書き換える。その結果と Board・Sam への報告は、この追記の時点では未実施。
- 未実施のまま: 10 件の一度の実走（#111 の固定 commit 待ち。`feat/111-npm-use-direct-api` は `624e476`）、足した 3 つの検査の実行での確認、レビュー。CI の check は 0 件。

### 第 11 版の追記 4（追記 3 の push と本文の head の行。追記 3 より新しい状態）

- 追記 3 の commit は `7fc2d2bc252dbdb0d64193da36ee23d30dcf0949`。origin の `test/165-npm-use-server-test` へ通常 push した（force なし。`232e29f..7fc2d2b` の FF、push exit 0）。上の「その push は未実施」はこの行で置き換える。
- push の後の読み戻し: PR #167 は state=OPEN、draft=true、base=`2c309d0`、head=`7fc2d2b`、changedFiles=2（handoff +627、試験 file +2051）、mergeable=MERGEABLE、statusCheckRollup 0 件、closingIssuesReferences 1 件。
- PR #167 の本文の head の SHA の 1 行を `7fc2d2b` に書き換えた（`gh pr edit`、exit 0）。読み戻した本文は書いた物と一致した（末尾の改行と CR を揃えた比較）。追記 3 の本文の一致の確認の結果も yes だった。
- その時点の `check_messages` は未読 0 件。`feat/111-npm-use-direct-api` は `624e476` のまま、`repo/impl-111-direct-api` の未 commit は 11 行（写していない）。
- この追記 4 の commit は、この後に同じ枝へ通常 push し（handoff だけ）、本文の head の行をその SHA に合わせる。その後に Board（`bb-61khtg` への reply）と Sam へ報告を送る。この追記の時点では、その push・本文の書き換え・報告は未実施で、成否は未確認。次の再開で、`git ls-remote origin refs/heads/test/165-npm-use-server-test`、`gh pr view 167 --json headRefOid,body`、`check_messages` で確かめる。
- PR #167 の head は、この後も handoff だけの commit で進む事がある。試験 file の固定は blob `a88d298c68de`（commit `769ca3b` の物）で見る。
- 未実施のまま: 10 件の一度の実走（#111 の固定 commit 待ち）、足した 3 つの検査の実行での確認、現行の blob での 24 件の走らせ直し、レビュー。CI の check は 0 件。
- 次に再開する手順は、第 11 版の「次に再開する手順」の 1〜3 のまま。

### 第 11 版の追記 5（追記 4 の push と Board・Sam への報告。追記 4 より新しい状態。この指示での最後の追記）

- 追記 4 の commit は `58c928c9941ccd12916bf91e1701cd693d787a43`。origin の `test/165-npm-use-server-test` へ通常 push した（force なし。`7fc2d2b..58c928c` の FF、push exit 0）。上の「その push・本文の書き換え・報告は未実施」はこの節で置き換える。
- push の後の読み戻し: PR #167 は state=OPEN、draft=true、base=`2c309d0`、head=`58c928c`、changedFiles=2（handoff +638、試験 file +2051）、statusCheckRollup 0 件。mergeable は push の直後で UNKNOWN（1 つ前の head `7fc2d2b` の時点では MERGEABLE）。本文の head の行を `58c928c` に書き換え（`gh pr edit`、exit 0）、読み戻した本文は書いた物と一致した。
- 2026-12-31、Board（`bb-61khtg` への reply）と Sam へ報告を送った。2 件とも成功の応答（`Message sent`、delivery: pull）を得た。内容: tree の一致、PR #167 の再利用（force なしの FF、`1169c7f` は祖先）、head `58c928c`・base `2c309d0`・差分 2 file・製品の差分 0 file、題と本文の書き換え、検証の区別（compile だけ成功。24 件の合格は旧 blob `6664b5de05c8` での実測で、現行の blob `a88d298c68de` での実走は 0 件。10 件と足した 3 つの検査は未実走）、阻害要因（#111 の固定の製品 commit が無い）。報告への返信は、この追記の時点では受けていない。
- この追記 5 の commit は、同じ枝へ通常 push し（handoff だけ）、本文の head の行をその SHA に合わせる。この 2 つの結果はこの文書には書いていない（未確認として扱う）。確かめ方: `git ls-remote origin refs/heads/test/165-npm-use-server-test` の SHA と、`gh pr view 167 --json headRefOid,body` の head・本文の `- head:` の行が、`git log -1 --format=%H -- docs/handoff-165-npm-use-server-test.md`（worktree `repo/pr167-165-ff`）と同じである事。
- 未実施のまま: 10 件の一度の実走（#111 の固定 commit 待ち。`feat/111-npm-use-direct-api` は `624e476`、`repo/impl-111-direct-api` の未 commit は写していない）、足した 3 つの検査の実行での確認、現行の blob での 24 件の走らせ直し、レビュー。CI の check は 0 件。
- 次に再開する手順は、第 11 版の「次に再開する手順」の 1〜3 のまま。作業の場所は worktree `repo/pr167-165-ff`（枝 `pr167/165-ff-2c309d0`）。

## 第 12 版（Board `bb-j4dnhx`。2026-12-31。第 11 版より新しい状態）

### 指示

- 独立 Server 試験の失敗 1 件（K-26、`k26_sandbox_hides_the_root_and_allows_the_temporary_config`）を、試験の側だけで直す。保存の根への probe を実 sandbox の内側の葉へ移す。判定の削除・緩和・skip はしない。製品・sandbox の設定は変えない。push・新規 Issue/PR はしない。
- 担当の名前は `SB-165-sandbox-probe-test`。

### 作業の場所

- 修正: worktree `repo/sb-165-sandbox-probe-test`、枝 `test/165-sandbox-probe-leaf-local`（local だけ。基点は PR #167 の `7692ef332f32a1495316b266e39c1a99a55ead9d`）。
- 検証: worktree `.scratch/sb165-probe-verify`（detached。固定合成候補 `refs/keep/165-join-4gv0ip` = `69cf5276dc4c93b6fe09d77e6fba35b78e157d11`、tree `268e9cdbb2000bf4f159a86fb7b93c1110160d5a`）。修正した試験 file 1 件だけを写した（status は ` M` の 1 行）。
- 記録: `.scratch/evidence-165-sb-probe/`（`k26-run1.log`、`all34-run1.log`、各 `.meta`、`test-fix.diff`）。修正の前の記録は `.scratch/evidence-165-4gv0ip/`（33 passed・1 failed）。
- 既存の `repo/test-195`、`repo/pr167-165-ff`、`.scratch/t165-join-4gv0ip` には書いていない。

### 確認できた事実（読み取り）

- 起動の連鎖は、Server → 中継の script（`SHIM_JS`）→ `wrapper/run.js` → sandbox の prefix を付けた spawn → `dispatch/run.mjs`。sandbox の内側は最後の process だけ（`wrapper/run.js` の `withSandbox` と `spawn`）。製品の manifest の `tools.npm` は `module` を持つので、葉は `dispatch/run.mjs` で起きる。
- 保存の根の拒否は `src/mcp/exec.rs` が `prefix_for_deny` に渡し、macOS では SBPL の `(deny file-read* file-write* (subpath ...))` になる（`src/sandbox.rs`）。
- 修正の前の probe は `SHIM_JS` の中に在り、sandbox の外で動いていた（前の記録は `wrote=true`・`listed=true`）。

### 実施内容（試験 file 1 件だけ）

- `SHIM_JS` から保存の根への write・list の試みを外した。
- `LEAF_PROBE_MJS` を足した。`sandboxed` の fixture の時だけ、写しの `dispatch/run.mjs` の位置に置き、製品の振り分けの file は写しの `dispatch/run-product.mjs` へ移して同じ process で import する。記録は `sandboxed-<pid>.json`。
- K-26 の判定: `wrote == false` は保った。足した物は、`listed == false`、失敗の code が `EPERM` か `EACCES`、試した path が保存の根、内側の記録が 1 件、対照（保存の根の親は一覧できる）、中継の script の記録に probe が無い事。消した・緩めた判定と skip は無い。
- commit は `96857432ef6fa4826c3419f71e9578959ae6e945`（tree `4cdd56704efaa6c9017fa2ec1fafb370b15f8f35`、試験 file の blob `45ef3c3a55650de95d6f959698581499bf107dd3`、1 file、+103 −21）。`rustfmt --edition 2024 --check` は exit 0。

### 検証の結果（実測。Darwin、node v24.16.0、cargo 1.98.1、`--offline --locked`）

- 検証したのは「固定合成候補 `69cf5276` の tree ＋ 試験 file の blob `45ef3c3a`」。
- K-26 の 1 件を 1 回（`--exact`）: 2026-12-31T06:55:22Z〜06:55:49Z、cargo exit 0、1 passed。
- 34 件を 1 回: 2026-12-31T06:56:00Z〜06:56:01Z、cargo exit 0、34 passed・0 failed・0 ignored。
- 葉の process の実測: `tool=npm`、`wrote=false`（`EPERM`）、`listed=false`（`EPERM`）、対照 `listedParent=true`、中継の記録は `leaf.sandbox=true`。葉からの write・list は拒否されたので、この点での製品不具合の報告は無い。
- 34 件の後、検証 worktree の `target/tmp` の下に `probe-*` は 0 件、`$TMPDIR` の下に `t165-*` は 0 件。

### 未実施・未確認

- push、PR #167 への反映、Sam のレビュー（これから提出する）。
- 基点 `7692ef33` の tree そのものでの実走（走らせたのは固定合成候補の tree の上だけ）。
- #111 の 2 点の後続修正と統合した最終検証（指示で別扱い）。
- Linux（bwrap）での実走。bwrap は保存の根に権限 000 の tmpfs を被せるので、失敗の code が macOS と同じとは確かめていない（判定は `EPERM` と `EACCES` を受ける）。
- 境界の確認を頼んだ read-only の sub-agent（run 2760）の結果は、この追記の時点で受け取っていない。上の境界は親が読んで確かめた物である。
- Board・Sam への結果の報告は、この追記の時点では未送信。

### 次に再開する手順

1. `git -C repo/sb-165-sandbox-probe-test log --oneline -3` で、`9685743` とこの追記の commit が在る事を見る。
2. `check_messages` で、Sam のレビューの結果と sub-agent の結果を読む。
3. 採用の指示が在れば、その指示の方法で PR #167 の枝（`test/165-npm-use-server-test`）へ `9685743` を載せる。指示が無い間は push しない。
4. 走らせ直す時は、`.scratch/sb165-probe-verify` で `cargo test --offline --locked -p superbash --test npm_use_server_165 -- --nocapture`。
5. 後片付け（指示の後）: `git -C repo/develop worktree remove .scratch/sb165-probe-verify`。記録 `.scratch/evidence-165-sb-probe/` と他の担当の worktree は残す。
- 試験 file の元の blob: 基点 `7692ef33` は `a88d298c68deb455c4f39a932ef78b569fe22c01`、固定合成候補 `69cf5276` は `a88d298c68deb455c4f39a932ef78b569fe22c01`（同じ）。
