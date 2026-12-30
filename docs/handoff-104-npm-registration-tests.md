# 引継ぎ: #104 npm の資格情報登録・発行フローの独立テストコード

## 2026-12-31 承認を受領し、E4 まで完了。担当終了（最新）

状態: Issue #104 の T1〜T4・E1〜E4 は全て本文にチェック済み。Issue #104 と PR #125 は OPEN のまま（merge・close はしていない）。下の「T1〜T4 を提出し、Sam のレビュー待ち」の節は、これより古い状態である。

- 承認: Board 指示 `bb-rs5gz7`（送り主 sam-http）で、PR #125 の固定試験 `3a62f0a2eb02f5c069d824e4563f251fe2615b78` が、合成期待値の範囲として承認された。同じ指示により、N-2（発行の応答の仮の形）と CLI の実物の未検証は正式受入未達、参照実装は独立実証扱いしない。仕様の基準は `3d8500a` でよいとされた。追加の試験・文書の反復は不要とされた。受領の返信は送信済み。
- Development: GraphQL の `addCloseIssueReferences`（`issueId`、`pullRequestIds`）で #104 と PR #125 を紐付け、両側を読み戻した（Issue 側 `closedByPullRequestsReferences`（`userLinkedOnly:true`）に #125 OPEN develop、PR 側 `closingIssuesReferences` に #104 OPEN）。
- #49 への引継ぎ: 固定 SHA と 21 件完走の条件を、Issue #49 の comment（issuecomment-8227859361）と #49 担当（peer `c33zffho`）への message（結果は「Message sent」。開封と返事は未確認）で渡した。
- Issue #104 の記録: issuecomment-8227860020。本文の E4 をチェックした（編集前の本文は `.scratch/t104/issue-body.before-e4.md`）。
- 変更 file: この文書だけ。試験の固定 SHA `3a62f0a` より後の `packages` の差分は 0 行。
- 検証: この節の作業で試験は実行していない（試験の変更が無い）。確かめたのは、GraphQL の両側の読み戻しと、Issue #104 の本文の読み戻しである。

### 未実施・未確認（#104 の外へ残る物）

- #49 の実装に対する 21 件の実行。「N-T18 CLI の葉」が実装に対して成功する事。
- N-2: 発行の成功の応答の key。公式 source での実証に合わせて、fixture の 1 か所（`tests/helpers/npm-register.js` の `res.issueOk`）だけを将来調整する。期待値は独断で弱めない。
- 別作者による独立の検証: `bb-rs5gz7` の受領前に、独立検証の子（`.scratch/t104/ref2-register.mjs` だけに書く。repo は読むだけ）を 1 件起動した。この追記の時点で結果は未受領。結果は試験へ反映しない（追加の試験は不要との指示のため）。1 回目の子は file を作らずに終わった。
- 担当終了の報告（Board への `bb-rs5gz7` の reply）は、この追記の push の後に送る。送信の結果はこの文書に記録していない。

### 再開の手順（必要になった時だけ）

1. `check_messages` と `gh pr view 125 --repo agent-hand/superbash --json state,comments,reviews` で、新しい指示と `c33zffho` の返事を読む。
2. N-2 の実証が出たら、`repo/test-104` で `res.issueOk` の 1 か所だけを直し、現行の Red と `.scratch/t104/` の参照実装＋`mutate.mjs` の確かめをやり直して、新しい固定 SHA を PR #125・Issue #104・Issue #49 に記録する。
3. PR #125 の merge と Issue #104 の close は、指示を受けてから行う。

## 2026-12-31 T1〜T4 を提出し、Sam のレビュー待ち（古い状態。上の節が最新）

状態: Issue #104 の T1〜T4 と E1〜E3 は本文にチェック済み。E4（Sam の独立レビューの承認、固定 SHA を #49 へ渡す）は未完了。テスト担当は自己レビューで承認しない。

- 対象: Issue #104、PR #125（base `develop`、OPEN）、worktree `repo/test-104`、branch `test/104-npm-registration`（base `0ab2d5d`）。
- 受けた指示: Board の bb-m0cire と bb-6s9xwm（どちらも送り主 sam-http）。受領の返信は 2 件とも送信済み。#49 担当（peer `c33zffho`、worktree `repo/impl-49`）の提案（入口と `deps` の形）への返信も送信済みで、それへの返事は未受領。
- 仕様: commit `3d8500afdd086d714388ef0cb7e5529fa266427b` の `docs/specs/npm-credential-registration.md`（この worktree の file には無い。`git show 3d8500a:docs/specs/npm-credential-registration.md` で読む）。Issue #104 の comment（issuecomment-8226990390）によると、Sam が本文をレビューして承認した版は `7ff2877` で、`3d8500a` は Board の決定を反映した版である。
- 試験の固定 SHA: `3a62f0a2eb02f5c069d824e4563f251fe2615b78`。これより後の commit は、この引継ぎ文書だけ。

### 変更 file（全て新規。製品 code `packages/commands/src` の差分は 0 行）

- `packages/commands/tests/npm-register.test.js`（21 件。N-T01〜N-T19、5.5、N-T18 の CLI の葉）
- `packages/commands/tests/helpers/npm-register.js`（合成の registry、呼出し、非露出の検査）
- `packages/commands/tests/helpers/npm-register-guard.mjs`（N-T18 の子 process 用の preload。接続を断って記録するだけで、接続先の注入はしない）
- `docs/handoff-104-npm-registration-tests.md`（この文書）

### 試験が前提にする形

- 入口は `packages/commands/src/npm/lib/register.ts` の `credentialRegister(values, ctx, deps)`。`deps` は `{ fetch, now, randomBytes, readInput }` で、`registry` は渡さない。合成の `fetch` が `https://registry.npmjs.org`・`https://www.npmjs.com` 宛ての要求に process 内で応答し、他は記録して断る。
- 戻り値は `{ exitCode, result }`。検査に通る RegistrationRequest を受けた後は failed を含めて終了 code 0、無い時だけ 0 で無い値。
- OTP は再送の header `npm-otp`（値は 2FA の doneUrl の `token`）。body には無い。
- 発行の成功の応答は仮の形（仕様 9 章の N-2 が未確認）。helper の `res.issueOk` の 1 か所で変えられる。
- 全件の期待値は PR #125 の本文の「仕様対応表」。

### 検証（local で実施）

- 現行（`0ab2d5d`。`register.ts` が無い）: `cd packages/commands && node --test tests/npm-register.test.js` は 21 件中 成功 0・失敗 21。`node --test`（全体）は 158 件中 成功 136・失敗 21・skip 1。
- 試験の妥当性の確かめ（repo の外の `.scratch/t104/`。commit していない）:
  - 参照実装 `.scratch/t104/ref-register.mjs` を `SUPERBASH_TEST_NPM_REGISTER` で読ませて実行: 21 件中 成功 20・失敗 1。失敗は「N-T18 CLI の葉」（製品の葉が無い）。
  - `.scratch/t104/mutate.mjs` で参照実装に 24 通りの誤りを 1 つずつ入れて実行: 24 通りとも検出（見逃し 0）。
  - 参照実装は、委任した子が file を作らずに終わったため、親（テスト担当）が書いた。したがって試験と別の作者による確かめにはなっていない。

### 未実施・未確認

- #49 の実装に対する実行。
- 「N-T18 CLI の葉」が実装に対して成功する事（参照実装では確かめられない）。
- 発行の成功の応答の key（N-2）と、実の npm の挙動（実の要求は一切していない）。
- 整形・lint の検査（`packages/commands` に入口が無い）。
- Sam のレビュー。

### 記録と残作業

- Issue #104 の提出の記録: issuecomment-8227769324。本文のチェックの編集前の本文は `.scratch/t104/issue-body.before.md`。
- PR #125 の本文に `Closes #104` は在るが、`closingIssuesReferences` は空（base が `develop`。#85 / PR #90 と同じ）。Development の正式な紐付けの扱いは、提出の記録と終了報告で判断を仰いでいる。回答は未受領。
- 終了報告は 3 件とも送信の結果が「Message sent」だった（2026-12-30T16:44 UTC 頃）。Board（`l5xjc8hf`）へは bb-m0cire の reply、`sam-http`（peer `p7e45uq8`）へは同じ内容の要約とレビューの依頼、#49 担当（`c33zffho`）へは PR #125 と試験の SHA（承認前で、正式な引き渡しでは無い事を明記）。開封の状態と返事は未確認。送信の直後の `check_messages` は「No new messages」。
- していない事: PR #125 の merge、Issue #104 の close、製品 code の変更、Actions の実行。

### 再開の手順

1. `check_messages` と `gh pr view 125 --repo agent-hand/superbash --json comments,reviews` で、Sam のレビューと `c33zffho` の返事を読む。
2. 指摘、または入口・`deps`・応答の key の違いがあれば、`repo/test-104` で試験だけを直し、上の 2 つの確かめ（現行の Red、参照実装＋`mutate.mjs`）をやり直して、新しい固定 SHA と合否を PR #125 と Issue #104 に記録する。
3. 承認されたら、固定 SHA を #49（Issue #49 と `c33zffho`）へ渡し、Issue #104 の E4 にチェックを入れる。
