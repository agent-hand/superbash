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
