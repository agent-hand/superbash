# 引継ぎ: #45 Gitea 個別コマンドの資格情報登録フローの実装

- Issue: [#45](https://github.com/agent-hand/superbash/issues/45)
- worktree: `repo/impl-45`、branch: `feat/45-gitea-registration`（起点 `origin/develop` `0ab2d5d`）
- 基準: 仕様 `docs/specs/gitea-credential-registration.md` 第 3 版（#99、`5858ee0`）、共通 I/F `docs/specs/credential-interface.md` 第 12 版（#89）、独立試験 #102 PR [#123](https://github.com/agent-hand/superbash/pull/123) の固定 SHA `2427769597931e4f4745c580d6147e3cbe009095`

## 2026-12-31 02 時台 JST（最新。担当の引継ぎ後、commit の直前まで）

### 受けた指示

- Board `bb-c3hqhw`（送り主 sam-http）: #45 の再割当て。前担当（peer `r63aera6`）は撤収済み。保全されていた worktree の未 commit 12 件を引き継いで続行する。reset / stash / clean・新規の枝は禁止。固定 SHA の 69 件を実製品で完走し、PR と SHA を出す事が終了条件。実認可・実秘密・実公開・Actions は無し。JUNCTION の環境設定・CLI は合成 fixture だけ。公開 I/F を勝手に足さない。
- 受領は Board へ返信済み（送信は成功）。agent-messenger の名前は `SB-45-gitea-registration`、summary は `#45 feat/45-gitea-registration repo/impl-45`。

### 引き継いだ時の状態（前担当の作業。この担当は中身を変えていない）

- 引継ぎ文書は無かった（#45 専用の文書はこの file が初めて）。前担当の意図は code と comment から読んだ。
- 未 commit 12 件:
  - 変更 5: `packages/commands/.manifest/toolconfig.json`、`packages/commands/src/gitea/command/credential/register.ts`、`packages/commands/tests/publish.test.js`、`packages/commands/tools/gitea/dist/cli.mjs`、`packages/commands/tools/gitea/dist/main.mjs`
  - 削除 1（stage 済み）: `packages/commands/src/gitea/lib/register.ts`（旧い `{url, token}` の手入力の登録）
  - 新規 6: `packages/commands/src/gitea/lib/registration.ts`、`packages/commands/src/gitea/lib/client-config.ts`、`packages/commands/tests/registration.test.js`、`packages/commands/tests/gitea-registration-flow.test.js`、`packages/commands/tests/gitea-registration-negative.test.js`、`packages/commands/tests/helpers/gitea-registration.js`

### 実装の中身（code の読取りによる）

- `gitea credential register --stdin-json`: stdin の 1 行の JSON（`RegistrationRequest`。`op` は `begin` か `resume`）を受け、stdout に 1 行の JSON（`RegistrationStep`）を返す。旧い `--url` と `{url, token}` の形は無くした（token の手入力を受けない）。
- `registration.ts`: `begin`（input の key の検査 → URL の正規化 → client の設定と `callbackUrl` の照合 → `GET /api/v1/version` で 1.23.0 以上）→ `resume`（input: 選択値から scope を決め、PKCE S256 の認可 URL を返す）→ `resume`（callback: 設定を引き直す → code の交換 → 応答の scope の集合と包含による照合 → `GET /api/v1/user` → `completed`）。`failed` の `reason` は固定の 11 語。保存・配置はしない。file を書かない。
- `client-config.ts`: client の設定の resolver。env `SUPERBASH_GITEA_OAUTH_CLIENTS_FILE` が指す JSON file（絶対 path）から読む。無い時に他の取得方法へ fallback しない。
- manifest の `register` の画面は URL の 1 欄だけ（`token` の欄を無くした）。
- `publish.test.js` から旧い登録の試験 2 件を除き、登録の試験は `tests/registration.test.js`（18 件）へ移してある。

### この担当が実施した事と結果

- 試験 3 file（`gitea-registration-flow.test.js`、`gitea-registration-negative.test.js`、`helpers/gitea-registration.js`）が固定 SHA `2427769` の file と同じ内容である事を `cmp` で確かめた（3 件とも同じ）。試験は変えていない。
- 仕様書が `5858ee0` と、共通 I/F が `46ebb58` と、それぞれ worktree の HEAD で同じである事を `git diff --quiet` で確かめた。
- 固定 SHA の独立試験 2 file を実製品（`tools/gitea/dist/cli.mjs`。step ごとに別 process）で実行: 69 件中 69 件が合格、不合格 0（flow 28 件・negative 41 件）。
- `tests/registration.test.js` を加えた 3 file: 87 件中 87 件が合格。
- `packages/commands` 全体の `node --test`: 222 件中、合格 221・skip 1・不合格 0。
- `node scripts/build.mjs` をやり直し、`tools/gitea/dist/cli.mjs`・`main.mjs` が build の前と同じである事を `cmp` で確かめた（dist は src と合っている）。
- `git diff --check` は指摘無し。削除した `lib/register.ts` への参照は、`packages` の下の src・試験・manifest に残っていない（grep）。
- repo に `.github/workflows` は無い（push で Actions は動かない）。

### 確かめていない事・未確定の事

- 実機の Gitea での全ての動作（認可、token の発行、各 API、WebView の表示、callback の到達）。試験は全て 127.0.0.1 の合成の認可先と合成の値による。
- client の設定の置き場（env `SUPERBASH_GITEA_OAUTH_CLIENTS_FILE` と file の形）は、仕様 5.5・Q1 で未確定で、#102 の helper の `JUNCTION` の仮置きに合わせた物である。確定した公開 I/F ではない。Sam の決定が要る。
- 交換の要求の body は JSON、`GET /api/v1/user` の header は `Authorization: Bearer <値>` である（前担当の選択）。仕様 10 章は body の形式を「実装の T1 で公式ソースと照合」としているが、この担当は公式ソースを読み直していない（`registration.ts` の comment に、前担当が v1.23.0・v29.0.0 のソースを読んだとある。合成の認可先は両方の形を受ける）。
- Server 側（#82・#95・#97・#98）との結合。登録の葉だけを試した。通常のコマンドの利用（#107・#112）は範囲外で、変えていない。
- Linux での実行。
- `docs/handoff-credentials.md` などの旧い記述（`gitea credential register --url`、`{url, token}`）は過去の記録として残してある。

### 残作業と再開の手順

1. `cd repo/impl-45 && git status -sb && git log --oneline -3` で、実装の commit があるかを確かめる。
2. 下の「提出の記録」で、commit・push・PR（`Closes #45`、base `develop`）・#45 のチェック・Board への報告のうち済んだ物を確かめ、残りを行う。記録が無い項目は未実施として扱う。
3. 試験をやり直す時: `cd packages/commands && node --test tests/gitea-registration-flow.test.js tests/gitea-registration-negative.test.js`（69 件）。
4. `check_messages` で Sam・Board の返信を読む。PR の merge・Close・後片付けは Sam が行う（#45 の作業規約）。

## 提出の記録

- （旧）この節を最初に書いた時点では、commit・push・PR・#45 のチェック・Board への完了の報告は未実施だった。下が最新である。
- 2026-12-31 02 時台 JST: 実装の commit は `dafb5695790b8626534c1e55285cf68605ef51d4`（実装・試験・dist・この文書の初版。実装の固定 SHA）。commit の直前に、試験 3 file の blob が固定 SHA `2427769` と同じである事を `git hash-object` と `git rev-parse` で確かめた。
- 同: branch `feat/45-gitea-registration` を origin へ push した（新規の branch）。push の後、`git ls-remote` で origin の先頭が `dafb569` である事を確かめた。
- 同: PR [#129](https://github.com/agent-hand/superbash/pull/129) を作成した（base `develop`、OPEN、draft ではない、本文の 1 行目は `Closes #45`）。
- 同: Development の紐付け。base が `develop`（既定 branch は `main`）なので、本文の `Closes #45` だけでは紐付かなかった（`closingIssuesReferences` は空）。新規の branch は禁止なので `gh issue develop` は使わず、GraphQL の `addCloseIssueReferences`（引数は `issueId` と `pullRequestIds`）で紐付けた。1 回目は引数の名前を誤って失敗し（何も変わっていない）、2 回目で通った。読み戻しで、PR #129 の `closingIssuesReferences` に #45、#45 の `closedByPullRequestsReferences` に 129 がある事を確かめた。外す時は GitHub の画面の Development 欄から行う。merge で #45 が自動で閉じるかは確かめていない（base が既定 branch でない。`docs/handoff-exec.md` には手で閉じた先例がある）。
- 同: #45 の T1〜T5・E1〜E5 の 10 件にチェックを付け、読み戻しで確かめた（未チェック 0、Issue は OPEN）。元の本文は worktree の外の `.issue-45-body.before.md`（作業ディレクトリの直下。repo には入れていない）に残した。戻す時は `gh issue edit 45 --body-file <その file>`。
  - チェックの根拠は、合成の認可先での 69 件の合格と code の読取りである。実装そのものへの Sam のレビューは受けていない。
  - T5 の「#102 承認済み」: PR #123 は OPEN で、Sam の承認の有無をこの担当は確かめていない。試験は Board の指示 `bb-c3hqhw` が指定した固定 SHA `2427769` の物を使った。
- Board（`bantou-board`、`bb-c3hqhw` への reply）と Sam（peer `sam`）への完了の報告: （旧）この行を最初に書いた時点では送っていなかった。最新は次の行である。
- 2026-12-31 02 時台 JST: 完了の報告を送った。Board（`bantou-board`、peer id `l5xjc8hf`、`bb-c3hqhw` への reply）と Sam（peer `sam`、id `wlkcok91`）の 2 通で、どちらも送信は成功した（delivery は pull）。返信はまだ受けていない。報告に書いた PR head は `12b19bf41827597fc84bcf28c8650711a6229c95`、実装の固定 SHA は `dafb569`。この追記の commit で PR head はもう 1 つ進む（その事は報告に書いてある。差は引継ぎ文書だけ）。
  - Sam へ判断を求めた事: (1) client の設定の置き場（env `SUPERBASH_GITEA_OAUTH_CLIENTS_FILE`）をこのままにして良いか、(2) 交換の要求の body（JSON）と `Authorization: Bearer` の公式ソースとの照合、(3) merge で #45 が自動で閉じるか。
- 状態: Sam のレビュー待ち。PR の merge・#45 の Close・後片付けは Sam が行う（#45 の作業規約）。
- 次の手順: `check_messages` で Sam・Board の返信を読む。指摘があれば直し、69 件をやり直し、新しい SHA を PR #129・Sam・Board へ伝える。client の設定の置き場（env `SUPERBASH_GITEA_OAUTH_CLIENTS_FILE`）の扱いは Sam の決定を待つ。

## 2026-12-31 Board の指示 `bb-9v3txg`（送り主 sam-http）への対応（この節が最新。上の「状態」「次の手順」は旧い）

- 対象: PR #129、branch `feat/45-gitea-registration`、worktree `repo/impl-45`。
- 修正の commit（新しい実装の固定 SHA）: `25c1af28e9fda7a577ed2a1eb31c8889eda06a3c`。前の固定 SHA `dafb569` からの code の差は次の 2 file だけである。
  - `packages/commands/.manifest/toolconfig.json`: 登録の葉の stdout の説明の `kind は form・redirect・completed・failed` を、実コードの `input・interaction・completed・failed` へ直した（1 行）。
  - `packages/commands/src/gitea/lib/client-config.ts`: env `SUPERBASH_GITEA_OAUTH_CLIENTS_FILE` は合成の fixture のための仮の口で、本番の公開 I/F として承認されていない事をコメントに書いた（2 行。機能は変えていない）。
- `register.credentialRef` は足していない。理由（実測）: manifest の gitea の `register` へ `"credentialRef": "gitea"` を一時的に足すと、`packages/superbash/src/config.rs` の `RegisterDef`（`deny_unknown_fields`）が `unknown field credentialRef` で manifest 全体を拒否し、`cargo test --test gitea_scope_e2e` は 2 件とも不合格になった。root の `toolconfig.schema.json` の `register` も `additionalProperties: false` で `credentialRef` を持たない。仕様 4 章（`docs/specs/gitea-credential-registration.md`）と #89 5.3 は `credentialRef` を必須とするので、schema・`config.rs` 側（#89 8 章の表では `toolconfig.schema.json`・`config.rs` に足す物）が入った後に、manifest へ `"credentialRef": "gitea"` を足す必要がある。試した後、manifest は元へ戻した（`grep -c credentialRef` は 0）。
- 検証の結果（`25c1af2` の内容で実行）:
  - 独立試験 3 file は固定 SHA `2427769` と同じ blob（`git hash-object` で一致。変えていない）。
  - 独立試験 2 file: 69 件中 69 件合格。`registration.test.js`・`spec.test.js`・`static.test.js` を加えた 5 file: 97 件中 97 件合格。
  - `npm run build` をやり直し、dist に差分は無かった（足したのはコメントと manifest の説明だけ）。
  - `cargo test --test static_checks`: 2 件合格。
  - `packages/commands` の全体（222 件）は、この修正の後にはやり直していない。
- 【未解決・この枝で入った不合格】`cargo test --manifest-path packages/superbash/Cargo.toml --test gitea_scope_e2e` の `register_screen_submit_registers_gitea_token_for_project_end_to_end` が不合格（1 合格・1 不合格）。`origin/develop`（`0ab2d5d`）では 2 件とも合格する。
  - 中身: 216 行目。試験は `register_submit` へ `values: {url, token}` を送るが、応答は `values に画面に無い欄がある`（`isError: true`、`structuredContent` 無し）。
  - 原因: この枝の manifest の gitea の画面の欄は `url` だけ（仕様 4 章・#89 P-13 に沿う）。`develop` は `url`・`token`。試験は #43 の旧い形（token の手入力）を前提にしている。
  - この担当は `packages/superbash` の試験を変えていない（指示 `bb-9v3txg` の範囲外）。前回の提出（`dafb569`）の時は cargo の試験を走らせておらず、この不合格を報告していなかった。
  - 要る判断: この e2e を新しい登録の経路（#82・#96 など Server 側）に合わせて直す担当と時期。直るまで、PR #129 を `develop` へ merge すると `gitea_scope_e2e` が 1 件落ちる。
- 未検証（前回から変わらない）: 実機の Gitea・WebView・callback、Server 側（#82・#95・#97・#98）との結合、Linux、merge で #45 が自動で閉じるか。PR の `mergeable` は `d97fbbf` の時点で `MERGEABLE`・`CLEAN` だった。
- Board・Sam への再提出の報告: （旧）この行を最初に書いた時点では送っていなかった。最新は次の行である。
- 2026-12-31: 再提出の報告を送った。Board（`bantou-board`、peer id `l5xjc8hf`、`bb-9v3txg` への reply）と Sam（peer `sam`、id `wlkcok91`）の 2 通で、どちらも送信は成功した（delivery は pull）。この行を書いた時点で返信は受けていない。報告に書いた実装の固定 SHA は `25c1af28e9fda7a577ed2a1eb31c8889eda06a3c`、PR head は `e716d5c5ceab761469ba4606830cc1c03b36474f`。この追記の commit で PR head はもう 1 つ進む（その事は報告に書いてある。差はこの文書だけ）。
  - 報告に書いた要判断: `gitea_scope_e2e` の不合格 1 件を直す担当と時期。`register.credentialRef` は schema・`config.rs` 側が入った後に足す。
  - 前回の提出の報告への訂正（cargo の試験を走らせていなかった事）も、同じ 2 通に書いた。
- 状態: 指示 `bb-9v3txg` の範囲の作業は終了。Sam のレビュー・判断待ち。merge・#45 の Close はしていない。
- 再開の手順: `gh pr view 129 --json headRefOid,state` で head を確かめ、`check_messages` で返信を読む。merge・#45 の Close はしない（Sam が行う）。

## 2026-12-31 Board の指示 `bb-l6kerj`（送り主 sam-http）への対応（この節が最新。上の各節の「状態」「再開の手順」は旧い）

- 対象: PR #129、branch `feat/45-gitea-registration`、worktree `repo/impl-45`。担当は新しい会話の `SB-45-gitea-registration`（引継ぎ）。
- 引き継いだ時の状態（実測）: worktree の HEAD は `7db28357ce5a9fb62edb304126cbefebaf930b4f` で origin と同じ、未 commit の変更・stash は無し。reset / stash / clean はしていない。
- 指示の固定値の確認（実測）: 統合枝 `origin/integration/80-08-gitea-registration` の先頭は `97670e4166366ee2101e7cee14261480fcc310a6`（PR #123 の merge）で、`8a1c005` を含む。この枝との merge-base は `0ab2d5d`。
- 独立試験 3 file（flow・negative・helpers）の blob は、`7db2835`・`8a1c005`・統合枝・`2427769` の 4 つで同じ（`git rev-parse <ref>:<path>`）。統合枝側の差分は、この 3 file と `docs/handoff-102-gitea-registration-tests.md` だけである。
- PR #129 の base を `develop` から `integration/80-08-gitea-registration` へ変えた（`gh pr edit 129 --base …`）。読み戻し: base は統合枝、head は `7db2835` のまま、OPEN、draft ではない、`MERGEABLE`・`CLEAN`、`closingIssuesReferences` は #45、#45 の `closedByPullRequestsReferences` は 129、#45 は OPEN。戻す時は `gh pr edit 129 --base develop`。
  - 手元の試行 merge はしていない（git 2.36.1 は `merge-tree --write-tree` を持たない）。衝突が無い事の根拠は GitHub の `MERGEABLE`・`CLEAN` の表示だけである。
- 差分の検証:
  - 応答の `kind`: manifest の登録の葉の stdout の説明は `input・interaction・completed・failed`。`src/gitea/lib/registration.ts` の `kind` の文字列もこの 4 語だけ（grep）。一致していたので直していない。
  - `register.credentialRef`: manifest には無い（`grep -c` は 0）。足していない。`toolconfig.schema.json` と `packages/superbash/src/config.rs` に `credentialRef` があるのは #96 系の枝（`origin/feat/96-credential-manager`、`origin/feat/47-registration-with-96` など）だけで、統合枝と `develop` には無い（どちらも 0 件）。#96 の枝の schema では `register.credentialRef` は任意の文字列（`minLength: 1`）である。統合枝の `config.rs` で manifest が拒否される事は、この担当は測り直していない（前の節の `bb-9v3txg` の実測による）。schema・`config.rs` が統合枝へ入った後に `"credentialRef": "gitea"`（仕様 4 章）を足す。
  - client の設定（env `SUPERBASH_GITEA_OAUTH_CLIENTS_FILE`、file の `redirect_uri`）: 変えていない。#102 の合成 fixture の仮定に合わせた仮の口で、承認された新しい設定ではない。その事を PR #129 の本文へ追記した。
- 試験（1 回だけ）: HEAD `7db2835`、node v24.16.0 で `node --test tests/gitea-registration-flow.test.js tests/gitea-registration-negative.test.js` は 69 件中 69 件合格、不合格 0。実行の前後で worktree に変更は無い。`25c1af2` から `7db2835` の差分はこの文書だけ。この節を足す commit も文書だけなので、試験はやり直していない。
- この対応でやり直していない物: `registration.test.js` などを加えた 97 件、`packages/commands` の全体、`cargo test`。前の節の `gitea_scope_e2e` の不合格 1 件（`register_screen_submit_registers_gitea_token_for_project_end_to_end`）は、統合枝を base にした状態では測っていない。
- 未検証（変わらない）: 実機の Gitea・WebView・callback（実 Host）、Server 側（#47・#82・#95・#96・#97・#98）との結合、Linux、merge で #45 が自動で閉じるか。
- PR #129 の本文: 末尾へ追記した（既存の文は変えていない）。元の本文は worktree の外の `.pr-129-body.before.md`（作業ディレクトリの直下）にある。戻す時は `gh pr edit 129 --body-file <その file>`。本文の反映はこの commit の後に行うので、再開の時に `gh pr view 129 --json body` で確かめる。
- Board・Sam への報告: この commit と push の後に送る。送信の結果はこの文書に書いていない。再開の時は `check_messages` と相手の返信で確かめ、確かめられなければ未送信として扱う。
- 状態: Sam の判断待ち（`register.credentialRef` を足す時期、`gitea_scope_e2e` の扱い、client の設定の置き場、merge）。merge・#45 の Close はしていない。
- 再開の手順: `gh pr view 129 --json baseRefName,headRefOid,state,mergeable` で base と head を確かめ、`check_messages` で返信を読む。`credentialRef` を足す時は、統合枝に schema・`config.rs` が入った事を `git show origin/integration/80-08-gitea-registration:toolconfig.schema.json | grep -c credentialRef` で確かめてから、manifest を直し、69 件と `cargo test --test gitea_scope_e2e` を走らせる。

## 2026-12-31 Board の指示 `bb-gfcj20`（送り主 sam-http）への対応（この節が最新。上の `bb-l6kerj` の節の「状態」「再開の手順」は旧い）

- 指示の要点: `e817932` から専用の枝 `candidate/45-credential-ref` を切り、`register.credentialRef: gitea` の 1 箇所だけを足す。#96 の確定 schema を scratch で併せて照合する。PR #129 の head は壊さない。PR は追加しない。`gitea_scope_e2e` の旧い期待は書き換えない。client の設定は足さない。69 件は再実行しない。merge・#45 の Close は Sam の判断で保留。
- 前の節の後の事実: Board（`bb-l6kerj` の reply）と Sam への報告は送信できた（道具の結果は `Message sent`）。その後に `bb-gfcj20` が届き、受領の reply も送信できた。
- candidate（実測）: 枝 `candidate/45-credential-ref`、worktree `repo/cand-45-cref`、SHA `e067dc6de7498ce1bab22a3c660872dc78c7bc7e`。親は `e817932a48a5b111b7eb8c4f979b7c5d7d4fc0a4`。差分は `packages/commands/.manifest/toolconfig.json` の 1 行の追加だけ（gitea の `register` の `available` の次の行に `"credentialRef": "gitea"`）。通常の push で origin にある（`git ls-remote` で同じ SHA）。この枝を head にした PR は 0 件。
- 他の宣言の不変（実測）: manifest を JSON として読み、`register.credentialRef` を除いて `e817932` の manifest と比べると同じ。`credentialRef` を持つ `register` は gitea の 1 つだけ。`git diff --check` は指摘無し。`Gitea接続` を含む file は manifest だけで、別の生成元は見つからなかった（`packages`・`scripts` の grep）。
- JSON Schema での照合（実測。Python の `jsonschema`、Draft 7）:
  - candidate の manifest × #96 の schema（`origin/feat/96-credential-manager`、`0a170c1`）: エラー 0。
  - `e817932` の manifest × #96 の schema: エラー 0。
  - candidate の manifest × 旧い schema（`e817932` の `toolconfig.schema.json`）: エラー 1（`commands[3].register` に `credentialRef` は許されない）。
  - `e817932` の manifest × 旧い schema: エラー 0。
- `config.rs` での受理（実測。`cargo test --test gitea_scope_e2e`）:
  - #96 の木（`0a170c1`、detached の scratch）に candidate の manifest を置く: `unknown field` は出ない。1 合格・1 不合格。不合格は `register_screen_submit_registers_gitea_token_for_project_end_to_end`（`values に画面に無い欄がある`）。
  - 同じ木に `e817932` の manifest を置く（対照）: 同じ 1 合格・1 不合格、同じ message。不合格は `credentialRef` に依らない。
  - candidate の木そのもの（旧い `config.rs`）: 2 件とも不合格（`unknown field credentialRef`）。この 1 行は、schema・`config.rs` が入る前の PR #129 へは取り込めない。
- していない事: 69 件の再実行（指示による。candidate の上でも走らせていない）、`gitea_scope_e2e` の書換え（#110・#137 の担当との境界）、client の設定の追加、PR の追加、merge、#45 の Close。#96 の木での確認は `gitea_scope_e2e` の 2 件と JSON Schema だけで、#96 の他の試験は走らせていない。
- PR #129: base は `integration/80-08-gitea-registration`、OPEN、`MERGEABLE`。head は、この節を足す文書だけの commit で `e817932` から 1 つ進む（manifest・code は `e817932` と同じ。SHA は `git log -1` で見る）。candidate はこの commit を含まない。
- 片付け: scratch `.scratch/t45-cref-on-96` は `git worktree remove --force` で消した。`repo/cand-45-cref` は残してある。`/tmp/sb45-*` は照合用の一時 file で、消してよい。
- Board・Sam への最終報告: この commit と push の後に送る。送信の結果はこの文書に書いていない。再開の時は `check_messages` と相手の返信で確かめ、確かめられなければ未送信として扱う。
- 状態: この担当の作業は `bb-gfcj20` の範囲で終了。Sam の判断待ち（#96 の合流の後の 1 差分の取込み、merge、#45 の Close）。
- 再開の手順（#96 が統合枝へ入った後）: `git show origin/integration/80-08-gitea-registration:toolconfig.schema.json | grep -c credentialRef` が 0 で無い事を確かめる。`repo/impl-45` で `git cherry-pick e067dc6` を行い、差分が manifest の 1 行だけである事を確かめる。69 件（`node --test tests/gitea-registration-flow.test.js tests/gitea-registration-negative.test.js`）と `cargo test --test gitea_scope_e2e` を走らせ、通常の push を行い、Board と Sam へ報告する。candidate を捨てる時は `git push origin --delete candidate/45-credential-ref`、`git worktree remove repo/cand-45-cref`、`git branch -D candidate/45-credential-ref`。

### 2026-12-31 `bb-gfcj20` の節への追記（報告の送信の結果。この追記が最新）

- 上の節の「Board・Sam への最終報告: 送信の結果はこの文書に書いていない」は旧い。最終報告は、Board（`bb-gfcj20` の reply）と Sam の両方へ送信できた（道具の結果は `Message sent`）。相手が読んだ事・返信は確かめていない。
- その最終報告には、PR #129 の `mergeable` を「`fd6b101` の push の直後は UNKNOWN、読み直し中」と書いた。その後の読み直し（head `fd6b101bec9fc5ab79c1dc0cb1833f68dff56b14`）は `MERGEABLE`・`CLEAN`、OPEN、draft ではない、`closingIssuesReferences` は #45、#45 は OPEN であった。
- この追記の commit で PR #129 の head は `fd6b101` から 1 つ進む（文書だけ。manifest・code は `e817932` と同じ。SHA は `git log -1` で見る）。candidate `e067dc6` は動かしていない。
- 訂正（`mergeable` の読み直しの結果と新しい head）は、この commit と push の後に Board と Sam へ送る。その送信の結果はこの文書に書いていない。再開の時は `check_messages` と相手の返信で確かめ、確かめられなければ未送信として扱う。
- 状態・再開の手順は、上の `bb-gfcj20` の節のままである。

## 2026-12-31 Board の指示 `bb-tc2d0c`（送り主 sam-http）への対応（この節が最新。上の `bb-gfcj20` の節の「状態」「再開の手順」は旧い）

- 指示の要点: #45 の個別完了処理だけ。PR #129 の head `7310f64` と candidate `e067dc6` を保全・照合し、candidate の manifest の 1 行を PR #129 の枝へ取り込む。統合枝との merge の可否と schema を照合する。#102 の 69 件は再実行しない。製品の余計な変更・既存の試験の編集はしない。merge・#45 の Close は Sam。
- 前提（実測）: 統合枝 `origin/integration/80-08-gitea-registration` の先頭は `5606f8a19e4d2a405367174fb78fe1ec0fa50ecd`（PR #142 の merge。PR #142 は MERGED）。`97670e4` からの差分は `packages/superbash/src/config.rs`（21 行の追加）と `toolconfig.schema.json`（1 行の追加）だけ。schema の `register.credentialRef` は任意の文字列（`minLength: 1`）。
- 保全（実測）: 作業の前、`origin/feat/45-gitea-registration` は `7310f642624b180f439c661f1f7f6711f7078dd3`、`origin/candidate/45-credential-ref` は `e067dc6de7498ce1bab22a3c660872dc78c7bc7e`。candidate の枝と worktree `repo/cand-45-cref` は動かしていない。
- 取込み（実測）: scratch の worktree（`.scratch/t45-cref-pick`、detached）で `7310f64` の上へ `e067dc6` を cherry-pick した commit が `5eac1f6cc67a7e9dbc4091ee3242bf1631008b38`。`7310f64` との差分は `packages/commands/.manifest/toolconfig.json` の 1 行の追加（gitea の `register` に `"credentialRef": "gitea"`）だけ。`git diff --check` は指摘無し。`credentialRef` を持つ `register` は gitea の 1 つだけ。枝 `feat/45-gitea-registration` は `git merge --ff-only 5eac1f6` で進めた。
- 統合枝との merge の可否（実測）: `5eac1f6` へ `5606f8a` を `git merge --no-commit --no-ff` で試すと、衝突無し（tree `808e370444d97f7f718792b1255f035e35656c60`）。試した後 `git merge --abort` で戻した。merge の commit は作っていない。
- JSON Schema での照合（実測。Python の `jsonschema` 4.26.0、Draft 7）:
  - `5eac1f6` 単体（この枝の旧い `toolconfig.schema.json`）: エラー 1（`commands[3].register` に `credentialRef` は許されない）。
  - `5eac1f6` と `5606f8a` の試し merge の木: エラー 0。
  - 対照（`7310f64` の manifest × 統合枝の schema）: エラー 0。
- 注意: この枝は統合枝より 9 commit 後ろで、枝だけの木には PR #142 の schema・`config.rs` が無い。枝だけの木では旧い schema が manifest を拒否する（上のエラー 1。旧い `config.rs` の `unknown field` は `bb-gfcj20` の節の実測で、今回は測り直していない）。manifest が通るのは統合枝と merge した木である。統合枝をこの枝へ merge する事はしていない。
- 独立試験の blob（実測。`git rev-parse <rev>:<path>`）: `tests/gitea-registration-flow.test.js`（`fab25f6`）、`tests/gitea-registration-negative.test.js`（`141dc38`）、`tests/helpers/gitea-registration.js`（`d21dae0`）は、`7310f64`・`e067dc6`・`8a1c005`・`2427769`・`5606f8a` で同じ。
- 製品の code の同一性（実測）: 69 件を実行した head `7db2835` と `5eac1f6` の差分（`docs` を除く）は、manifest の 1 行だけ。
- していない事: 69 件の再実行（指示による）、`cargo test`（`gitea_scope_e2e` を含む。merge した木での `config.rs` の受理は code を読んだだけで、実行していない）、他の試験、既存の試験の編集、製品の他の変更、統合枝の merge、PR #129 の merge、#45 の Close、実 Host・共通保存の通し（#80 の統合管理）。Actions・実秘密・実認可・本番の変更は無い。
- この節を足す commit で head は `5eac1f6` から 1 つ進む（文書だけ。SHA は `git log -1` で見る）。push と PR #129 の読み戻し、Board・Sam への報告は、この commit の後に行う。その結果はこの文書に書いていない。再開の時は `git ls-remote origin refs/heads/feat/45-gitea-registration`、`gh pr view 129 --json baseRefName,headRefOid,state,isDraft,mergeable,mergeStateStatus,closingIssuesReferences`、`check_messages` で確かめ、確かめられなければ未実施として扱う。
- 片付け: `.scratch/t45-cref-pick` は `git worktree remove` で消す。`.scratch/pylib-sb45`（`jsonschema`）、`.scratch/sb45-validate.py`、`/tmp/sb45-*` は照合用で、消してよい。`.scratch/venv-sb45` は作成に失敗した残りで、消してよい。
- 状態: この担当の作業は `bb-tc2d0c` の範囲で終了。Sam の判断待ち（PR #129 の merge、#45 の Close）。
- 再開の手順: 上の 3 つの確認の後、Sam の指示を待つ。merge した木で確かめる時は、detached の scratch で `git merge origin/integration/80-08-gitea-registration` を行い、`cargo test --test gitea_scope_e2e` と 69 件（`node --test tests/gitea-registration-flow.test.js tests/gitea-registration-negative.test.js`）を走らせる。

## 2026-12-31 Board の指示 `bb-huv5si`（送り主 sam-http）への対応: 直接 PAT の実装（この節が最新。上の各節の「状態」「再開の手順」は OAuth 版の物で旧い）

- 指示の要点: Gitea 直接 PAT の合成実装範囲（begin/resume、PAT 発行、scope の厳密照合、sha1 は printable ASCII、GET /user の一致、既存の credential 型・保存責務、外部 CLI・host fallback の禁止）を、製品の独立 worktree で T→E の順に当該の葉だけ実装する。#102 の試験は改変不可。共通 password guard の差異は別報告。PR174・ADR173 の未統合は親の責務で、着手の待ち条件にしない。
- 場所: worktree `repo/impl-45-direct-pat`、枝 `feat/45-gitea-direct-pat-local`（ローカルだけ。upstream 無し。push していない）。基点は `5af6c63c110f8b0ada38f4e36d9f945e62e5a2ef`（PR #129 の merge）。
- 実装の commit: `d146a542bd6ef1267460c160e4d3a6d9d5bccca9`。この節を足す commit はその次で、文書だけ（SHA は `git log -1` で見る）。
- 変更 file（`5af6c63..d146a54`、7 file、+533 −794）:
  - `packages/commands/src/gitea/lib/registration.ts`（直接 PAT へ書換え）
  - `packages/commands/src/gitea/command/credential/register.ts`（client の設定の解決を外す）
  - `packages/commands/src/gitea/lib/client-config.ts`（削除）
  - `packages/commands/.manifest/toolconfig.json`（説明文 2 か所）
  - `packages/commands/tests/registration.test.js`（#45 の葉の試験の書換え）
  - `packages/commands/tools/gitea/dist/cli.mjs`・`main.mjs`（build の結果）
- 実装の中身: begin は URL の検査・正規化と `GET /api/v1/version` だけで、input（username・password・features）を返す。context は `v`・`base` だけ。resume（input）は `POST /api/v1/users/<username>/tokens`（Basic）を 1 回だけ呼び、201 の他は失敗、sha1 の字種、scopes の照合の後、`GET /api/v1/user`（`token <sha1>`）で login の一致（ASCII の大小を無視）を確かめて completed を返す。redirect は追わない。送り直さない。file を書かない。callback・poll の resume は `invalid_input`。
- 固定実装候補（本人の決定ではない。仕様の【提案】【未決】のまま）: 下限の版 1.23.0、http は loopback（127.0.0.1・[::1]）だけ、OTP 非対応、期限・refresh 無し、選択 features → 従来の最小 scope、Token の名前 `superbash-<UTC 時刻>-<16 進 8 字>`。未決の拡張・実サービス対応は宣言していない。

### 実測の結果（2026-12-31、node v24.16.0、`packages/commands`）

- T（実装前。新しい `tests/registration.test.js` × 旧 dist）: 21 件中 2 件通過・19 件失敗。
- E（実装・build の後）: 同じ 21 件が全件通過。
- `tests/spec.test.js`・`tests/static.test.js`・`tests/citty.test.js`: 16 件全件通過。
- `npm test` 全体: 225 件、通過 171、失敗 53、skip 1。失敗は `tests/gitea-registration-flow.test.js`（26 件）と `tests/gitea-registration-negative.test.js`（27 件）だけ。この 2 file は第 3 版 OAuth の経路の試験で、基点 `5af6c63` では 69 件全件通過（一時 worktree で実測し、除いた）。
- #102 の 3 file（上の 2 file と `tests/helpers/gitea-registration.js`）は `5af6c63` と `d146a54` で差分無し。
- build の再現: 2 回の build で `tools/gitea/dist/*.mjs` の shasum が同じ。`git diff --check` の出力無し。
- #102 側の直接 PAT 試験との結合（一時 worktree `repo/.join-45-102pat`、detached、測定後に除いた。#102 の枝・worktree は変えていない）:
  - `test/102-gitea-direct-pat-local` の `bceaaa0de478f82d11122b53b5ac6be6a2d99dd4` の `tests/gitea-direct-pat-basic.test.js`（+ `tests/helpers/gitea-direct-pat.js`）: 4 件全件通過。
  - worktree `repo/test-102-direct-pat` の未 commit の `tests/gitea-direct-pat-flow.test.js`（測定時の shasum `9aa9c8d6cc5f2349a041f78fbc1bdc4e2bc2c52b`、17412 byte）を複製して実行: 23 件全件通過。この file は未 commit で、#102 の担当が書いている途中の可能性がある。内容が変われば結果は変わり得る。

### していない事・確かめていない事

- push、PR の作成、merge、#45 の操作。
- `cargo test`、server（Superbash 本体）との通し、実際の Gitea・実 ID・実 password・実 Token での確認。合成の loopback の Gitea だけで確かめた。
- 仕様の文書（第 4 版、PR174 `ed94055`）・ADR173 のこの枝への取込み（親の責務）。
- `tests/helpers/gitea-registration.js` と `docs/handoff-102-gitea-registration-tests.md` には OAuth 版の語（`SUPERBASH_GITEA_OAUTH_CLIENTS_FILE` 等）が残る。#102 の物なので触っていない。
- 共通 password guard の差異は、この文書ではなく Board への別報告で送った（送信の結果・相手の受領はこの文書に書いていない）。

### 残作業・阻害要因

- この枝単体では `npm test` が 53 件赤（#102 の OAuth 版の試験）。#102 の試験が直接 PAT 版へ置き換わるまで緑にならない。置換えは #102 の担当と親の判断で、この担当は改変しない。
- push・PR・統合の先は未指示。

### 再開の手順

1. `git -C repo/impl-45-direct-pat log --oneline -3` と `git status --short` で、`d146a54` とこの節の commit、未 commit の変更が無い事を見る。
2. `cd repo/impl-45-direct-pat/packages/commands && npm ci && npm run build && node --test tests/registration.test.js` で 21 件を見る（build の後に dist の差分が出ない事も見る）。
3. `git -C repo/develop rev-parse test/102-gitea-direct-pat-local` と `git -C repo/test-102-direct-pat status --short` で #102 側の進みを見て、進んでいれば detached の一時 worktree で結合して測り直す。
4. `check_messages` で Board・Sam の指示を読む。push・PR は指示の後に行う。
- 取り消す時: `git worktree remove repo/impl-45-direct-pat` と `git branch -D feat/45-gitea-direct-pat-local`（ローカルだけの物）。

## 2026-12-31 `bb-n7fv4l` への対応（draft PR #176 の作成と Development の紐付け）

対象 branch は `feat/45-gitea-direct-pat-local`、worktree は `repo/impl-45-direct-pat`。指示の元は bantou-board の `bb-n7fv4l`（`sam-http` 由来）。上の `bb-huv5si` の節の「push・PR なし」「upstream 無し」は、この節の時点で古い状態である。

### 実施した事

- 受領を Board へ返信した。
- `git push -u origin feat/45-gitea-direct-pat-local`（通常 push、force なし。remote に同名の枝は無かった）。
- draft PR #176 を作った（https://github.com/agent-hand/superbash/pull/176）。base は `integration/80-08-gitea-registration`、head は `feat/45-gitea-direct-pat-local`。本文に、固定の SHA・branch・変更 file、旧い条件の Red 53 件と新しい条件の 27 件（basic 4 + 未 commit の flow 23）の区別を書いた。
- Development の紐付けを GraphQL の `addCloseIssueReferences` で作った（#45 と PR #176）。

### 確認できた事実（実測）

- push の前: 統合枝 `origin/integration/80-08-gitea-registration` の先頭は `5af6c63c110f8b0ada38f4e36d9f945e62e5a2ef`。この枝は 2 commit 先行・0 後行。
- PR #176 の作成直後: head `48f8aa87d7834ccca110d79c03e6e72c50c2354e`、OPEN、draft、変更 8 file（+581 −794）。`closingIssuesReferences` は空だった（本文の `Closes #45` だけでは紐付かなかった。repo の既定 branch は `main`）。
- mutation の後の読み戻し: PR #176 の `closingIssuesReferences` に #45、#45 の `closedByPullRequestsReferences` に #129 と #176。#45 は OPEN。PR #176 は OPEN・draft・`MERGEABLE`。
- PR #176 の file: `docs/handoff-45-gitea-registration.md` と、`packages/commands` の下の `.manifest/toolconfig.json`・`src/gitea/command/credential/register.ts`・`src/gitea/lib/client-config.ts`・`src/gitea/lib/registration.ts`・`tests/registration.test.js`・`tools/gitea/dist/cli.mjs`・`tools/gitea/dist/main.mjs`。
- この節を足す commit は文書だけで、PR #176 の head は `48f8aa8` から 1 つ進む（SHA は `git log -1` で見る）。製品・dist・試験は `d146a54` のまま。

### していない事・確かめていない事

- 製品・旧い試験の追加の変更。#102 の旧い OAuth の試験 53 件の削除・skip・ignore。
- merge、PR #176 の close、#45 の close、draft の解除。
- この対応での試験のやり直し（数字は `bb-huv5si` の節の実測のまま）。PR #176 の CI の結果は読んでいない。
- `cargo test`、server との通し、実際の Gitea・実秘密での確認、PR #174・PR #173 の取込み。

### 残作業・阻害要因

- この枝単体の `npm test` は 53 件赤のまま。正式な試験の置換えは、#102 の担当が旧い条件との対応をレビューした後。
- #102 の `tests/gitea-direct-pat-flow.test.js` は測定時に未 commit（shasum `9aa9c8d6cc5f2349a041f78fbc1bdc4e2bc2c52b`）。23 件は仮の合格。
- merge・統合は Sam と Board の指示を待つ。

### 再開の手順

1. `gh pr view 176 --repo agent-hand/superbash --json state,isDraft,headRefOid,mergeable,closingIssuesReferences` で PR の状態と紐付けを読む。
2. `git -C repo/impl-45-direct-pat status --short` と `git -C repo/impl-45-direct-pat rev-list --left-right --count '@{u}'...HEAD` で、未 commit の変更と remote との差が無い事を見る。
3. `git -C repo/develop rev-parse test/102-gitea-direct-pat-local` と `git -C repo/test-102-direct-pat status --short` で #102 側の進みを見る。
4. `check_messages` で Board・Sam の指示を読む。
- 紐付けを外す時: GitHub の画面の PR #176 の Development から #45 を外す。
