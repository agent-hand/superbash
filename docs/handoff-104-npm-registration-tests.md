# 引継ぎ: #104 npm の資格情報登録・発行フローの独立テストコード

## 2026-12-31 12:15 時点の最新: bb-kd7gsn の照合・提出（これより下の節は古い状態）

対象: branch `test/104-npm-registration`（worktree `repo/test-104-private-registry`、local branch `test/104-npm-private-registry-local`）。

### 実施内容

- Board の指示 bb-kd7gsn を受領し、返信した（12:10）。
- 仕様の固定 SHA `25f291dc2782fb4e227d4d91e1188ae0c66c5e45` の 12.13 と、既存の 23 件の試験を 1 回照合した。不足だけを `packages/commands/tests/npm-private-register-interface.test.js`（3 件。P-I01〜P-I03）で補った。未決の条件は足していない。
  - P-I01: `begin` は版の確認だけを先に行い、`username`（text）と `password`（password）の必須欄だけの追加入力を返す。
  - P-I02: userinfo の付いた registry の URL は failed で、追加入力を返さず、認証の要求を送らない。
  - P-I03: `begin` の input が空の時と `registryType` が npmjs の時は同じ経路で、Private Registry へ要求しない。
- helper `packages/commands/tests/helpers/npm-private-register.js` の冒頭の comment を直した（仕様 SHA を `25f291d` に、C1・C2 を 12.13 の技術候補の記述に）。下の古い節に在る「helper の冒頭に `b2c186d` と未承認の記述が残る」は解消済み。
- 子 B（run 14879。旧契約で依頼した物）が commit 済みの `npm-private-register-negative.test.js` を上書きしていた（HEAD 比 +62/−42）。採用せず、`.scratch/t104p/negative.childB.<時刻>.js` へ退避して `git checkout` で HEAD へ戻した。子 A の成果も使っていない。
- commit `4e4dce9`（helper と interface 試験の 2 file）を作り、`origin/test/104-npm-registration` へ force 無しの ff で push した（`c1bd772..4e4dce9`）。
- draft PR #181（https://github.com/agent-hand/superbash/pull/181）を作った。base は `integration/80-09-npm-registration`、本文の先頭に `Closes #104`。

### 確認できた事実（実測）

- `node --test`、3 file・26 件、試験の commit `4e4dce9`:
  - この worktree の CLI（Private Registry の葉が無い）: pass 0・fail 26。
  - #49 の実装 worktree（`repo/impl-49`）の CLI: pass 1・fail 25。通る 1 件は P-I02 で、Private Registry が未実装のまま failed になるためであり、実装の証拠では無い。
  - 参照 CLI（`.scratch/t104p/ref-cli.mjs`。repo 外。試験の道具の自己確認で、製品では無い）: pass 26・fail 0。
- 12:12 の 1 回目の「Red 1」は 26 件成功と出たが、環境変数 `SUPERBASH_TEST_NPM_CLI` が shell 関数の呼出しの後も残っていた疑いが在り、証拠に使っていない。上の数字は `env -u` で外して取り直した物である。
- 製品差分: 統合枝との merge-base（`c1bd772`）比で `packages/commands/src`・`packages/commands/tools` の差分は 0 行。PR #181 は 6 file、+1357/−1 で、全て `tests/` と `docs/` の下。
- PR #181: OPEN、draft、MERGEABLE、作成時の head は `4e4dce93715507f6090304ad99a4ae2ad2c93827`。

### 未成立・未実施

- **Development の紐付けは両方向とも成立していない。**
  - Issue 側: `createLinkedBranch`（既存 branch、1 回だけ）は `linkedBranch: null` を返し、Issue #104 の `linkedBranches` は空のまま。
  - PR 側: PR #181 の `closingIssuesReferences` は空。Issue #104 の timeline には #181 の相互参照が在るが `willCloseTarget: false`。
  - 原因は未確認（推測: 既存の branch は `createLinkedBranch` で紐付けられない。base が既定 branch で無い PR の `Closes` は紐付けにならない）。merge 済みの PR #125 は Issue の timeline に ConnectedEvent が在る。
- Private Registry を実装した製品での Green は未確認。
- 誤りを 1 つずつ入れる確かめ、package 全体の `node --test`、整形・lint は未実施。
- 実認証・実 registry への通信・merge・Issue の close はしていない。
- 子 B（run 14879）の停止は確認していない。後から試験 file を上書きする可能性が残る。

### 次に再開する手順

1. `check_messages` で Board の返事を読む。
2. `cd repo/test-104-private-registry && git status --short` で、子 B による上書きが無い事を確かめる。在れば退避して `git checkout -- <file>` で戻す。
3. Development の紐付けは、Board・本人の判断を待つ（手段の候補: GitHub の画面で Issue #104 の Development に PR #181 を手で紐付ける）。branch の削除・作り直しはしない。
4. 試験を実行する時は `env -u SUPERBASH_TEST_NPM_CLI -u SUPERBASH_TEST_NPM_PRIVATE_REGISTER` を付けて、環境変数の残りを避ける。

## 2026-12-31 Private Registry の独立試験を既存の実入口へ付け替え（最新。未 push・レビュー前）

対象: worktree `repo/test-104-private-registry`、branch `test/104-npm-private-registry-local`（親 commit `c1bd772`）。指示は Board の bb-btoige・bb-i7mvln（Sam 由来）。

### 実施内容

- 仕様の根拠: #101 PR #172 の branch `docs/101-npm-private-registry-spec` の固定 SHA `25f291dc2782fb4e227d4d91e1188ae0c66c5e45` の `docs/specs/npm-credential-registration.md` 12.13（共通登録 I/F への接合。本人の新決定では無く、合成の独立試験用の技術候補）。12.5 までは `b2c186d` で読んだ。
- 入口は既存の実入口だけ: build 済みの CLI の葉 `npm credential register`（`tools/npm/dist/cli.mjs`）を 1 要求につき 1 つの子 process で起こし、stdin に 1 行の JSON（RegistrationRequest の `op: begin`・`resume`）、stdout の 1 行の JSON（RegistrationStep）を読む。独自の入口 `privateRegistryRegister` を仮定した形は削除した。製品の内部の関数名・module 名は固定していない。
- 初期の `begin` の input は `{ registryType: 'private-registry', registry: <URL> }`（12.13）。ID・password は `kind: 'input'` の画面の `text` 型 1 つ・`password` 型 1 つへ入れ、`resume` の `event.values` で渡す。欄の名前は helper が画面から読むので固定していない。
- 合成の registry は preload（`npm-private-register-guard.mjs`）で子 process の `globalThis.fetch` を差し替えた物。宛先は合成の loopback `http://127.0.0.1:4873` だけで、socket の接続は全て断って記録する。実の registry・実の資格は使っていない。

### 変更 file（全て新規。製品 code `packages/commands/src` の差分は 0 行）

- `packages/commands/tests/helpers/npm-private-register.js`
- `packages/commands/tests/helpers/npm-private-register-guard.mjs`
- `packages/commands/tests/npm-private-register-success.test.js`（P-S01〜P-S10 の 10 件）
- `packages/commands/tests/npm-private-register-negative.test.js`（P-N01〜P-N13 の 13 件）
- 旧 npmjs の 3 file（`tests/npm-register.test.js` `fce60bb`・`tests/helpers/npm-register.js` `ab284ba`・`tests/helpers/npm-register-guard.mjs` `741a348`）は blob が HEAD と一致で、変更していない。

### 検証（local で実施。12:07 の実測）

`cd packages/commands && node --test --test-reporter=tap tests/npm-private-register-<success|negative>.test.js`。CLI は env `SUPERBASH_TEST_NPM_CLI` で差し替える。

| 対象 | success | negative |
| --- | --- | --- |
| この worktree `c1bd772` の build 済み CLI（葉が無い） | 10 件中 成功 0・失敗 10 | 13 件中 成功 0・失敗 13 |
| #49 `repo/impl-49` `1b24188` の build 済み CLI | 10 件中 成功 0・失敗 10 | 13 件中 成功 0・失敗 13 |
| 参照 CLI（repo の外の `.scratch/t104p/ref-cli.mjs`。fixture の自己確認で、製品の成功の証拠では無い。commit していない） | 10 件中 成功 10 | 13 件中 成功 13 |

- Red の理由: この worktree は終了 code 2・stderr「npm: 未知の副 command: credential register」。#49 は `begin` に `failed`（`reason` は `bad_request`）・終了 code 0 を返し、合成の registry への要求は 0 件。
- 参照 CLI は親（テスト担当）が書いたので、試験と別の作者による確かめにはなっていない。

### 未実施・未確認

- Private Registry を実装した製品に対する実行（Green の確認）。実の registry・実の認証は一切していない。
- 誤りを 1 つずつ入れる確かめ（旧 `mutate.mjs` に当たる物）。
- `node --test`（package 全体）の実行、整形・lint。
- push、PR の作成・更新、Sam のレビュー。
- 委任した子 A・B は旧契約（独自入口）で依頼した物で、その成果は使っていない。success の file は子 A の出力を親が実入口版へ直した物（P-S07）、negative の file は親が書いた。子が後から file を上書きしていないかは、commit 後の `git status` で見る事。
- helper の冒頭の comment は、仮定 C1・C2 を「未承認」と書き、仕様の SHA を `b2c186d` と書いたままである（12.13 の `25f291d` で技術候補として固定済み）。動作には影響しない。次に helper を触る時に直す。

### 試験が期待値を置いていない点（未決のまま）

`failed` の `reason` の値、失敗の時の終了 code、明示の設定（認証方式の指定）、3 つの版（6.11.6・7.0.0・7.2.1）の他の版、loopback で無い http・https の扱い、同じ origin への redirect、期限の key を含む発行の応答、入力そのものが不正な時の扱い。

### 再開の手順

1. `check_messages` で Board・Sam の返事を読む。
2. `cd repo/test-104-private-registry && git status --short && git log --oneline -3` で、commit 済みの状態と未追跡の file が無い事を確かめる。
3. #49 の合成実装候補が出たら、`SUPERBASH_TEST_NPM_CLI=<その worktree>/packages/commands/tools/npm/dist/cli.mjs` で上の 2 つの試験を実行し、合否を Board へ報告する。push・PR は指示を受けてから行う。

## 2026-12-31 承認を受領し、E4 まで完了。担当終了（古い状態。旧 npmjs の 21 条件の分。上の節が最新）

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

## 2026-12-31 12:25 追記: Sam のレビュー（bb-ts0tq9）の 2 点の修正と提出（最新）

対象: branch test/104-npm-registration（local の作業 branch は test/104-npm-private-registry-local、worktree は repo/test-104-private-registry）。PR #181（draft、base integration/80-09-npm-registration）。これより前の節は古い状態。

### 実施内容
- guard（tests/helpers/npm-private-register-guard.mjs）: preload の child_process の wrapper を、記録の後、実行の前に例外で断る形に直した（以前は real.apply で実際に起動していた）。試験の process から CLI を起こす経路（helper の cp.spawn）は preload の外で、変えていない。
- P-I03（tests/npm-private-register-interface.test.js）: 空 input と明示 npmjs の両方に、既存の N-T01 と同じ期待（kind interaction、終了 code 0、POST https://registry.npmjs.org/-/v1/login の 1 件、url、wait.type poll、context.phase login、doneUrl は context の中だけ）を置いた。両方 failed の一致では通らない。
- helper（tests/helpers/npm-private-register.js）: setup と makeRegistry に npmjsLogin（既定 null）を足した。渡した時だけ、合成の registry が npmjs の login の開始に応える。既定の動作（他 origin は記録して断る）は同じ。socket は開かない。
- 既存の npm-register.test.js、helpers/npm-register.js、helpers/npm-register-guard.mjs は変更無し（git diff で確認）。
- commit: ��push 済み。remote の head の読み戻しが一致）。

### 検証の結果（実測）
- guard の probe（execFileSync・spawnSync・execFile・CJS の spawn・exec）: 5 経路とも例外、marker の file は 0 件、events の記録は 5 行。
- 参照 CLI（.scratch/t104p/ref-cli.mjs。製品では無い。commit しない）で 3 file: tests 26、pass 26、fail 0。
- #49 の CLI（repo/impl-49 の dist/cli.mjs）で interface: P-I01 と P-I03 が fail、P-I02 が pass。P-I03 の失敗の理由は、明示 npmjs が failed（reason=bad_request）。3 file では tests 26、pass 1、fail 25。
- この branch の既定の CLI で 3 file: tests 26、pass 0、fail 26（Red）。

### Development の紐付け
- PR 側は成立: PR #181 の closingIssuesReferences に #104、#104 側に #181 の ConnectedEvent、willCloseTarget true（読み戻しで確認）。
- #104 の linked branch は空のまま（未実施）。

### 未実施・残作業
- 製品の実装は無い（Red のまま）。PR #181 の merge・close はしていない。
- 未決の点（userinfo を拒否する時の要求の数、URL が無い時の扱い、欄の並び、failed の reason の値 など）は期待値にしていない。
- 参照 CLI の npmjs の begin は校正用の道具で、repo の外（.scratch/t104p）に在る。

### 再開の手順
1. Sam・Board の再レビューの結果を check_messages で読む。
2. 再確認は packages/commands で: SUPERBASH_TEST_NPM_CLI=<参照 CLI の絶対 path> node --test tests/npm-private-register-*.test.js（26 件 pass のはず）。env 無しでは 26 件 fail のはず。
3. 追加の指摘が在れば、同じ local branch で直し、通常の push（force 無し）で origin の test/104-npm-registration へ出す。
