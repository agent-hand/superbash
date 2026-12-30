# 引継ぎ: #145 資格情報の管理キー（ADR と最小仕様）

- branch: `docs/145-credential-key-spec`（基点 `origin/develop` 0ab2d5d）
- worktree: `repo/spec-145`
- 指示の経路: bantou-board の中継（送り主 sam-http）。`bb-b4zl10`・`bb-8ry20n`・`bb-usno9e`・`bb-wy42vu`・`bb-z2r4xu`・`bb-ftw6wm`

## 2026-12-31 の状態（初稿の提出の時点。最新は末尾の「追記 7」）

### 実施した内容

1. T1: 「接続元識別子を起動時のパラメータで指定する」決めの出典を repo で照合した（読み取りだけ）。docs・全 branch の履歴・#43/#80/#89/#96 の本文では見つからなかった。Board へ報告済み。
2. ADR 0001 を作成し、2 回訂正した（`1b8b7d7` → `fcd188a` → `056cbda`）。D1 は「接続時にクライアントが HTTP ヘッダー `X-Superbash-Project` で指定する値」。push 済み。Board へ報告済み。
3. 最小仕様の初稿 `docs/specs/credential-key.md` を作成した。最小契約（1 章）、決定と現行・設計案の差異（2 章）、修正対象の一覧（4 章）を含む。

### 確認できた事実

- `origin/develop` の現行の実装は、header `x-superbash-project` を request ごとに読み、header が無い時は command の側が `scope_unbound` で拒否する。管理キーに target の軸は無い。
- D2・D3 と矛盾するのは、#89 の設計案（`docs/specs/credential-interface.md` ほか 5 file）と、未 merge の branch の実装・試験・利用仕様である。一覧は `docs/specs/credential-key.md` の 4 章。

### 変更した file

- `docs/adr/0001-credential-connection-source-key.md`（新規）
- `docs/specs/credential-key.md`（新規）
- `docs/handoff-145-credential-key-spec.md`（この文書。新規）

製品の実装、既存の仕様書、既存の branch は変更していない。

### 検証

- 実施: 行番号は各 commit の file を grep して取った。ADR は push の後に remote の SHA を読み戻した。
- 未実施: build・試験（docs だけの追加のため）。初稿のレビュー（Sam・本人）。
- 未確認: 一覧で「件数だけ」と書いた file の行（`feat/96-credential-manager`・`feat/96-target-binding`・`candidate/96-target-key-normalize` の 3 file、`test/108-npm-use` の `npm-credential-use.test.js`、`test/104-npm-registration` の 2 file、`test/110-gitea-use` の `gitea-credential-use.md`）、`oauth-authorization-flow.md` 111 行の内容、Issue #145・#96 の最新の本文との照合。

### 残作業・阻害要因

- 本人の決定待ち（`credential-key.md` 1.3 の Q-1〜Q-5）。特に Q-5（「コマンド」の単位）と Q-3（ヘッダーが無い時の挙動）が決まらないと、修正の向きを書けない。
- 旧い仕様書の本文の修正は未着手。指示は「修正対象だけを出す」「製品変更なし」である。
- PR は作っていない。

### 次に再開する手順

1. `mcp__agent-messenger__check_messages` で Board の返信を読む。
2. 「件数だけ」の file の行を `git show <branch>:<file> | grep -n` で読み、一覧の行番号を埋める。
3. Q-1〜Q-5 の決定が届いたら、ADR へ追記し（本人の発言の時刻と引用を付ける）、`credential-key.md` の 1.3 と 4 章を更新する。
4. その後に、4.1 の仕様書の修正へ進む（指示が出てから）。

## 2026-12-31 追記 2（上の節の「未確認」と「次に再開する手順」の 2 を置き換える）

### 実施した内容

- 初稿（`d182d02`）で「件数だけ」と書いた file の該当行を `git grep -n` で読み、`docs/specs/credential-key.md` の 4 章の 7 行を行番号と内容で埋めた。6 章の「読んでいない物」も合わせて直した。
- `oauth-authorization-flow.md` 111 行（`origin/develop`）を読み、4.1 の行を埋めた。
- 初稿の提出は Board へ報告済み（`bb-8ry20n` への reply）。その後の `check_messages` は「No new messages」だった。

### 確認できた事実

- `origin/feat/96-credential-manager`（0a170c1）と `origin/feat/96-target-binding`（19c3188）は、grep の出力（1 行 170 文字まで）が行番号・内容とも同じだった（`config.rs` 12 件・`credential.rs` 25 件・`mcp/server.rs` 10 件）。`credential.rs` の `record_path` は `targetKey` の sha256 を file 名に使う。
- `origin/candidate/96-target-key-normalize`（1257e70）は、上に加えて `normalize_target_key` と試験 `target_key_tests` を持つ（12・29・12 件）。
- `origin/test/108-npm-use`（6043a41）の 20 件のうち 19 件は試験の中の関数 `targetArgs` で、宣言の `targetArg` では無い。残りの 378 行は注記である。
- `origin/test/104-npm-registration`（c1bd772）の 2 件は npm の値の名前 `session` で、該当しない。
- `origin/test/110-gitea-use`（29b1f29）の `gitea-credential-use.md` の 17 件は、`targetBinding` の宣言、管理キー `(scopeId, credentialRef, targetKey)`、U-1 の箇所である。
- `oauth-authorization-flow.md` 111 行は表の S8 の行で、`put(scopeId, credentialRef, targetKey, credentialValues)` を書く。

### 変更した file

- `docs/specs/credential-key.md`（9 行の置換）
- `docs/handoff-145-credential-key-spec.md`（この追記）

### 検証

- 実施: 置換の前に各行の先頭を照合した。件数は grep の出力の行を数えて合わせた。
- 未実施: build・試験（docs だけの変更のため）。初稿のレビュー（Sam・本人）。
- 未確認（残り）: `origin/feat/96-credential-manager` の docs の 6 file の該当行。grep の出力で切れた 140〜170 文字より後ろ。`feat/96-credential-manager` と `feat/96-target-binding` の 3 file の全体が同じか。`target_key_137.rs` の t1・t2 の期待が変わるか。Issue #145・#96 の最新の本文との照合。本人の会話の原文。

### 残作業・阻害要因

- 本人の決定待ち（Q-1〜Q-5）は変わらない。Board の返信はまだ無い。
- 旧い仕様書の本文の修正は未着手（指示待ち）。PR は作っていない。

### 次に再開する手順

1. `mcp__agent-messenger__check_messages` で Board の返信を読む。
2. Q-1〜Q-5 の決定が届いたら、ADR へ追記し（本人の発言の時刻と引用を付ける）、`credential-key.md` の 1.3 と 4 章を更新する。
3. 指示が出たら、4.1 の仕様書の修正へ進む。
4. 余力が在れば、上の「未確認（残り）」を読み取りで埋める。

## 2026-12-31 追記 3（指示 `bb-n621dy`・`bb-71np8q`）

### 実施した内容

1. `docs/specs/credential-key.md` を第 2 稿にした。1.4 節（Q-5 の訂正。既存のトップレベルの command 単位を変えない）、2 章の G-3（Gitea の provider の file 名は実質 3 軸で D3 と矛盾する）、4.5 節（現行の実装の修正対象）、4.6 節（#47 と #96 の境界の最小 I/F）、4.7 節（独立試験の名前と引数）を訂正・追加した。
2. Issue #145 へ既存の branch を GraphQL `createLinkedBranch` で link しようとした。応答は `linkedBranch: null` で、Issue の linked branch は空のままだった。branch の SHA と ref の数は変わっていない。迂回はしていない。branch の link は未確認である。
3. base `develop`・本文 `Closes #145` の docs だけの PR を作る（この追記の commit の直後。番号と参照の確認の結果は次の追記に書く）。

### 訂正した誤り

- 上の節の「管理キーに target の軸は無い」は誤りである。共通の directory は 2 軸だが、Gitea の provider が `protocol://host` の hash の file を作る（`packages/commands/src/gitea/lib/credential.ts` 42・43 行）。
- 上の節の「Q-5 が決まらないと修正の向きを書けない」は古い。既存の単位はトップレベルの `gitea` である。

### 検証

- 実施: 行番号は `origin/develop` 0ab2d5d と各 branch の file を grep・sed で読んだ。
- 未実施: build・試験（docs だけの追加のため）。Sam・本人のレビュー。
- 未確認: grep の出力で切れた 140〜200 文字より後ろ、npm の `credentialRef` の定数の値、`t58` の期待が変わるか、Issue #96 の最新の本文。

### 次に再開する手順

1. `gh pr list --head docs/145-credential-key-spec --state all` で PR の有無と番号を確かめる。
2. `gh pr view <PR> --json closingIssuesReferences` と `gh issue view 145 --json closedByPullRequestsReferences` で双方の参照を確かめる。
3. `mcp__agent-messenger__check_messages` で Board の返信を読む。

## 2026-12-31 追記 4（追記 3 の「実施した内容」の 3 と「次に再開する手順」を置き換える）

### 実施した内容

1. 第 2 稿と追記 3 を commit `99fe0d8` として push した（push の後に fetch し、local と remote の SHA の一致を確かめた）。
2. PR #148 を作った（https://github.com/agent-hand/superbash/pull/148 。base `develop`、head `docs/145-credential-key-spec`、本文の先頭は `Closes #145`）。PR の file は docs の 3 file だけである。
3. 作成の直後は、PR の `closingIssuesReferences` と Issue #145 の `closedByPullRequestsReferences` がどちらも空だった。GraphQL `addCloseIssueReferences` を 1 回実行した後は、PR の側が `[145]`、Issue の側が `[148]` になった（`gh pr view 148 --json closingIssuesReferences` と `gh issue view 145 --json closedByPullRequestsReferences` で読んだ）。

### 未確認・未完了

- Issue #145 への branch の link: `createLinkedBranch` の応答は `linkedBranch: null` で、PR の作成の後に読んだ `linkedBranches` も空だった。迂回はしていない。未確認のままである。
- Sam・本人のレビューは未実施。PR は merge していない。
- build・試験は実行していない（docs だけの追加のため）。
- 追記 3 の「未確認」（grep の出力で切れた行の後ろ、npm の `credentialRef` の定数の値、`t58` の期待、Issue #96 の最新の本文）は残っている。

### 次に再開する手順

1. `mcp__agent-messenger__check_messages` で Board の返信（レビューの結果、branch の link の扱い）を読む。
2. レビューの指摘は、同じ branch へ追加 commit で直す（PR #148 に載る）。
3. 未決定の点（再登録、異なる command 間の共有、header が無い時の挙動、値の形式、葉の宣言の名前）の決定が届いたら、ADR へ本人の発言の時刻と引用を付けて追記し、`docs/specs/credential-key.md` を更新する。
4. 旧い仕様書の本文の修正は、指示が出てから着手する。

## 2026-12-31 追記 5（指示 `bb-wp7d2j`。追記 4 の「次に再開する手順」はそのまま有効）

### 実施した内容

1. 追記 4 は commit `c36de4d` として push した（fetch の後に local と remote の SHA の一致を確かめた。PR #148 の head も同じ SHA だった。PR の参照は `[145]`、Issue #145 の参照は `[148]`、どちらも OPEN）。
2. `docs/specs/credential-key.md` へ 4.8 節を足した。#47 担当の差分（`origin/feat/47-registration-with-96` 17c8370 の `mcp/server.rs`）を、保存キー（修正対象）と登録の相関の owner（対象外）に分けて書いた。header が無い時は現行の拒否を変えず、session への fallback は置かない。対象の検証は個別側の範囲とした。

### 未確認・未完了

- 4.8 節の行番号と内容は #47 担当の報告（Board の中継）による。私は読み直していない。
- #137 の S1〜S7 の本文は読んでいない。
- `StoreJob.command` と `credential_ref` の値が違う場合にどちらを保存の軸にするかは未決定。同時の再登録も未決定。
- Issue #145 への branch の link は未確認のまま（追記 4）。
- Sam・本人のレビューは未実施。PR #148 は merge していない。build・試験は実行していない（docs だけ）。

## 2026-12-31 追記 6（指示 `bb-rshnce` の差戻し。追記 5 の「未決定」のうち保存の軸は下の 2 で置き換える）

### 実施した内容

1. 追記 5 は commit `6b7d01f` として push した（local・remote・PR #148 の head の SHA の一致を確かめた）。Board へ報告した後に、Sam のレビューの差戻し `bb-rshnce` が届いた。
2. `docs/specs/credential-key.md` を第 3 稿にした。
   - 4.6 節: #96 の内部の I/F を `put(scope, command_name, credentials)`・`get(scope, command_name)` と書いた。`command_name` は解決済みのトップレベルの command 名（`gitea`・`github`・`npm`）で、登録と実行が同じ名前を使う。異なる command 間の共有は足さない。
   - 4.6 節: 新しい manifest の I/F は作らない。`register.credentialRef`・`targetBinding.credentialRef`・stdin の `{credentialRef, credentials}` は維持し、`targetArg` による保存先の選択だけを除く。
   - 4.6 節: `completed.target` は認可対象の内容だけ。`Scope::Session` での保存は廃止。登録の相関の owner・registrationId・state は別。
   - 4.7 節: `t35` を「同じトップレベルの command の中は同一、異なるトップレベルの command は分離」へ直した。#137 の S1〜S7 を Board の記載の 4 分類で書いた。期待の弱化ではなく ADR による再設定と書いた。
   - 4.8 節: `StoreJob.command` の行の「この文書は決めない」を訂正した。
3. 旧い仕様書 6 file（`credential-interface.md`・`credential-sequence.md`・`oauth-authorization-flow.md`・`npm-credential-registration.md`・`github-credential-registration.md`・`gitea-credential-registration.md`）の題の直後に、ADR 0001 と `credential-key.md` を優先する注記を 1 つずつ足した（各 file 2 行の追加。本文の行は変えていない）。

### 確認できた事実

- `origin/feat/47-registration-with-96` 17c8370 の `config.rs` 189〜215 行の `resolve` は、語の先頭でトップレベルの `Command` を名前で引く。`mcp/server.rs` 237〜243 行は `NewRegistration.command` に `plan.command` を渡す（どちらも今回読んだ）。

### 未確認・未完了

- `plan.command` が submit の葉である事は Board の記載による。`plan_submit` の中は読んでいない。
- #137 の S1〜S7 の本文と番号ごとの対応は読んでいない。
- 旧い仕様書の本文の行の修正はしていない（注記だけ）。
- Issue #145 への branch の link は未確認のまま（追記 4）。
- Sam・本人の再レビューは未実施。PR #148 は merge していない。build・試験は実行していない（docs だけ）。

### 次に再開する手順

1. `mcp__agent-messenger__check_messages` で Board の返信（再レビューの結果）を読む。
2. 指摘は同じ branch へ追加 commit で直す（PR #148 に載る）。
3. 旧い仕様書の本文の行の修正は、指示が出てから着手する。

## 2026-12-31 追記 7（最新。指示 `bb-2h59ia`。Sam の技術レビュー承認と最終の追記）

### 実施した内容

1. 追記 6 は commit `37a467d` として push した（local・remote・PR #148 の head の SHA の一致を確かめた）。Sam が `37a467d` を技術レビューで承認した（Board の指示 `bb-2h59ia`、送り主 sam-http）。本人の決定は ADR 0001 だけである。
2. `docs/specs/credential-key.md` の題と冒頭の状態を「第 3 版。Sam の技術レビューで承認済み」にした。
3. 同じ文書へ 4.9 節を足した。修正 Issue の対応表（#96・#47・#137・#46）、#137 の実測の記載（S6 は履歴の合成の対照で、正式の合格条件ではない）、残作業（#105・#106・#107 の利用仕様への注記）である。

### 未確認・未完了

- #137 の実測（基点 0ab2d5d、3 pass・1 Red）は Board の記載による。私は実行していない。S1〜S7 の本文も読んでいない。
- #46 の branch の修正箇所は洗い出していない。
- #105・#106・#107 の利用仕様（各 feature branch）への ADR 優先の注記は未実施。各 feature branch で足す必要がある。
- 追記 6 の未確認（`plan_submit` の中、4.8 節の行番号、Issue #145 への branch の link）はそのまま残る。
- build・試験は実行していない（docs だけ）。PR #148 は merge していない。merge は Sam が行う。

### 次に再開する手順

1. PR #148 の merge は Sam が行う。この担当は merge しない。
2. #96・#47・#137・#46 の修正は各 Issue の担当が行う。この文書の 4.6〜4.9 節を基準にする。
3. #105・#106・#107 の各 feature branch へ、ADR 0001 と `credential-key.md` を優先する注記を足す（指示が出てから）。
