# #214 GitHub 登録の製品照合 引継ぎ

- 対象: Issue #214（SB-214-github-registration-product）。Board 指示 bb-tff4ib。
- 枝: `feat/214-github-registration-product`（基点 `3fd55873fdcc24fa4db3748d8a73b7ef449422c3`）。worktree: `repo/sb-214-github-registration-product`。
- この文書は未 commit（作成時点）。

## 2026-12-31 19:22 JST T3 の結果と PR215 の紐付け（最新）

Board 指示 bb-amcbbg・bb-4r6sxu（Sam 由来）を受領して実施した。

### 対象

- 固定候補: `dce8efaa6f661508085a1239313252181f0b75c9`（枝 `candidate/80-integration-with-80-07-bb-k9f09u`、PR215 の head）。
- 独立 worktree: `repo/sb-214-t3-dce8efa`（detached）。実行後の `git status --short` は 0 行。H の元 worktree には触れていない。
- 製品・試験 file への書込みなし。

### 試験の実測（合成だけ、19:21）

`packages/commands` で file 単位に `node --test --test-force-exit --test-timeout=30000 --test-reporter=tap`。

| file | 結果 |
|---|---|
| `tests/github196-initial.test.js` | rc=0 tests 40 / pass 40 / fail 0 / skipped 0 |
| `tests/github196-reauth.test.js` | rc=0 tests 10 / pass 10 / fail 0 / skipped 0 |
| `tests/static.test.js` | rc=0 tests 9 / pass 9 / fail 0 / skipped 0 |
| `tests/github-use.test.js` | rc=0 tests 33 / pass 33 / fail 0 / skipped 0 |

- 4 file の一括実行（`node --test`）も tests 92 / pass 92 / fail 0。stderr はどれも 0 byte。
- sha256 は `github196-initial.test.js` が `6c40d0f9…cfc4d`、`github196-reauth.test.js` が `0ff93aca…0fdb`。H の文書（`docs/handoff-196-github-manifest-tests.md`）の値と一致。
- `node_modules` は無いまま実行できた（Node v24.16.0）。

### 読取りで確かめた事

- `existing` は `op: begin` の request にだけ入る（`packages/superbash/src/mcp/registration.rs` 810〜812 行）。
- 通常利用の stdin は `without_registration(credentials)` を通る（`packages/superbash/src/mcp/server.rs` 499 行）。
- `packages/superbash/src/mcp/relay_form.rs` が在り、`http.rs` 254 行で使う。
- 葉の `lib/registration.ts`・`lib/manifest.ts`・`lib/app.ts`・`lib/register.ts`・`command/credential/register.ts` は 80-07（`3fd55873`）と blob が同一。
- 候補は 80-02（`8362c09`）・80-07（`3fd55873`）・80-12-1（`91498f8`）を祖先に持つ。`packages` と `toolconfig.schema.json` に衝突の印は無い。
- H の top commit（親 `8d235be`）: 旧 3 file の削除、`github196-initial.test.js` への追加（kind の assert、旧 T02 の `assertHidden` と reason、C05 の 3 種と J01〜J03 の 3 種で 42 → 48 流れ）、対応表の文書。

### #214 と PR215 の紐付け

- GraphQL `addCloseIssueReferences`（issueId `I_kwDOV2rQLs8AAAABuYbiyA`、pullRequestIds `PR_kwDOV2rQLs8AAAABbzzJzA`）を 19:21 に実行、rc=0。
- readback: PR215 の `closingIssuesReferences` に #214、Issue #214 の `closedByPullRequestsReferences` に PR215（`gh` と GraphQL の両方）。
- PR215 は OPEN・draft・merged=false、base は `integration/80-mcp-apps`（default は `main`）。Issue #214 は OPEN。
- 取消しは `removeCloseIssueReferences`。merge・公開はしていない。

### 未実施・未確認

- Rust 側の試験（`cargo test`）と build。共通経路の 3 点は code の読取りだけで、動作では確かめていない。
- 葉の dist（`tools/github/dist/cli.mjs`・`main.mjs`）は 80-07 と違う。build し直しての src との一致は確かめていない。
- H の対応表（維持 38・置換 7）の行を旧試験と 1 件ずつ突き合わせる照合。
- `packages/commands` の全試験の一括、T4（実 Host・実 provider）、共通側 T-1〜T-10。

### 再開の手順

1. `check_messages` で Board の次の指示を読む。
2. 再実行する時は `cd repo/sb-214-t3-dce8efa/packages/commands` で上の命令を file 単位に実行し、件数を比べる。
3. 紐付けの確認は `gh pr view 215 --repo agent-hand/superbash --json closingIssuesReferences`。
4. 独立 worktree が要らなくなったら `git worktree remove repo/sb-214-t3-dce8efa`（未実施。Board の判断を待つ）。

## 2026-12-31 19:18 JST T3 待ち（古い状態。上の節が最新）

Board 指示 bb-dex20h（Sam 由来）を受領した。

### Board の判断

- 機能枝の分離は合意済みの構造。80-02・80-07・80-12-1 を全て持つ remote 枝が無い事は、製品不具合ではない。
- T1/T2 の証拠はこの文書（`6758d18`、追記 `9410013`）で固定。別の merge 試算や読取りは繰り返さない。
- いまは実装変更なし。元 worktree は保全。重い試験は実行しない。
- H への具体的な条件は Sam が渡す。

### 状態

- T1: 完了（製品葉に具体修正が要る箇所は見つかっていない）。T2: 製品の書換なし。
- T3: 未実施。H の最終候補の固定 SHA が未着（Board へ SHA の連絡を依頼済み）。
- T4（実 Host）・共通側 T-1〜T-10: 未実施。
- 製品・試験の file は未変更。基点 `3fd55873` からの差分はこの文書だけ。

### 再開の手順

1. `check_messages` で H の最終候補の固定 SHA を受け取る。
2. その SHA の上で次の 4 点を確かめる（重い Mac 全件は実行しない）。
   - `existing.registration` が `op: begin` の request にだけ入る（`registration.rs`）。
   - 通常利用の stdin が `without_registration(credentials)` を通る（`server.rs`）。
   - POST form の中継（`http.rs` の `relay_form`）。
   - GitHub 葉と #52 の接合（`github.ts` の `readCredentials`）。
3. `github196-initial`・`github196-reauth` と H の現行試験をその SHA で実行する（先に `node_modules` の用意が要る）。
4. 結果を Board へ返信し、この文書へ追記する。

## 2026-12-31 19:16 JST 残 T1 の共通境界（古い状態。上の節が最新）

Board 指示 bb-flsm6s・bb-iu4ajy（Sam 由来）を受けた読取りだけの照合。製品・試験の file は変更していない。

### Board の判断（bb-iu4ajy）

- 製品葉は具体差異なし。T2 で不要な製品の書換をしない。
- 旧試験 3 file の退役と未達 assert の補完は H が担当。
- この文書だけを現行の枝へ commit する（Refs #214、製品差分なし）。PR を作るためのコード変更はしない。
- T3 は H の現行試験の固定 SHA の合流後。実 Host は T4 で別。

### 確認できた事実

- 共通側は `origin/integration/80-02-registration`（`8362c09`）に在る。
  - `packages/superbash/src/mcp/server.rs`（1280 行）: 241 行 `existing_registration` の呼出し、260 行 `create_with_existing`、273〜288 行 `existing_registration`（`registration_of` で絞る。`NotRegistered` は None、他の誤りは code）、499 行 `without_registration(credentials)`。
  - `packages/superbash/src/mcp/registration.rs`（1701 行）: 811〜812 行で `op: begin` の request にだけ `existing.registration` を足す。
  - `without_registration` の定義は `credential.rs` 137 行。POST 中継は `http.rs` 27・254 行の `relay_form`。
- #194 の merge `05a5a24`、#193 の merge `b06a439`、#195 の merge `8362c09` は、`3fd55873`（80-07 とこの枝）の祖先でない。
- この枝の `server.rs` は 823 行で、`existing`・`without_registration` の一致が無い。`registration.rs` は無い。
- `without_registration` を持つ remote 枝は `integration/80-02-registration` と `feat/194-registration-metadata` だけ。`80-12-1-github-use`（`91498f8`）・`80-04-mcp-app`（`844f0e7`）・`80-06`・`develop` には無い。

### 19:18 の追記: #52 の接合と merge の試算（読取りだけ）

- `origin/integration/80-12-1-github-use`（`91498f8`）は 80-02 も 80-07 も祖先に持たない。
- この枝の `packages/superbash/src/mcp/server.rs` 460〜461 行は、stdin の bytes に `credentials` を除外なしで入れる（80-02 の 499 行は `without_registration` を通す）。
- 葉 `packages/commands/src/github/lib/github.ts` の `readCredentials`（44〜88 行）は `registration` の欄を参照せず、宣言外の key を拒否する検査も無い。秘密として伏せる登録は 67〜68 行の `accessToken` と `refreshToken` だけ。通常利用での `registration` の非露出は、共通側の `without_registration` だけが担う。
- `git merge-tree` の試算（git 2.36.1 の旧形式）:
  - 80-02（`8362c09`）× `3fd55873`: merge-base `0ab2d5d9`、衝突の印 4 か所。`packages/superbash/src/config.rs` に 3 か所、`toolconfig.schema.json` に 1 か所（file の割当ては awk の集計）。
  - 80-02 × 80-12-1: merge-base `6896d2ea`、衝突の印 0。
- 統合の側で要る事: 上の 2 file の衝突の解消と、統合後の `server.rs` に `without_registration(credentials)` が残る事の確認。
- Board へは bb-iu4ajy への返信で報告済み。handoff の最初の commit は `6758d18`（push 済み）。

### 不足（製品葉の欠陥ではない）

- 製品葉（80-07）と共通側（80-02）を 1 つの commit で持つ枝は remote に見つからない。再認可と POST form の実経路は、H の統合まで成立しない。
- 葉の側に具体修正が要る箇所は見つかっていない。

### 未確認・未実施

- 実 merge での衝突の解消と、その後の build・試験（下の試算は `git merge-tree` だけで、merge は実行していない）。
- 共通側 T-1〜T-10 の試験の実行。T2〜T4。
- 下の 19:13 の節の「未確認」のうち、toolconfig と仕様 3 本の条項ごとの照合、全体の試験の完走。

### 再開の手順

1. `check_messages` で Board の返答を読む。
2. H の統合の固定 SHA を受けたら、その SHA で `github196-initial`・`github196-reauth` と H の現行試験を実行する（先に `node_modules` の用意が要る）。
3. 統合の commit で `server.rs` の `without_registration` と `registration.rs` の `existing` が残っている事を `git grep` で確かめる。

## 2026-12-31 19:13 JST T1 の照合（古い状態。上の節が最新）

### 結論

- 読んだ範囲で、製品側の不足（仕様に在って実装に無い、仕様と違う振る舞い）は見つからなかった。製品差分は作っていない。
- T1 は未完了。下の「未確認」が残る。T2〜T4 は未着手。

### 実測（基点のまま、各 1 回、`packages/commands` で `node --test`）

| 試験 | 結果 |
|---|---|
| `github196-initial` + `github196-reauth` | tests 50 / pass 50 / fail 0 |
| `github-register` | tests 37 / pass 1 / fail 36 |
| `github-register-cli` | tests 8 / pass 7 / fail 1 |
| `argv`・`citty`・`publish` | fail。`Cannot find module 'citty'`（この worktree に `node_modules` が無い） |

log は作業ディレクトリの `.scratch/sb214/`（worktree の外）。

### 旧 37 件の fail の区分

- 30 件: 「順 2: failed の reason: app_config_missing」。旧 helper `tests/helpers/github-register.js` は factory を直接呼び、endpoints を `{ web, api }` だけで渡す（211・295 行）。製品は `home` が無いと `app_config_missing` を返す（`src/github/lib/registration.ts` 307 行）。新 helper は `home` を渡す（`tests/helpers/github196-initial.js` 118 行）。葉の入口は `MANIFEST_HOME` を補う（`src/github/lib/register.ts` 90 行）。
- 6 件 + CLI 1 件: 「begin: failed を期待した。kind: input」。事前の App 設定が無ければ begin で failed、という旧契約の期待。`docs/handoff-196-github-manifest-tests.md` の対応表の「置換」（旧 8・13〜18）と一致する。
- 区分の根拠は fail の message 2 種類と上の行の読取り。30 件を 1 件ずつ個別には追っていない。

### 仕様との照合（親が直接読んだ）

- 仕様: `origin/docs/149-github-manifest-contract:docs/specs/github-app-manifest-registration.md` の 3〜6 章（worktree には無い。枝は `0622e5bc` を含む）。
- 製品: `src/github/lib/registration.ts`・`manifest.ts`・`app.ts`・`register.ts`、`command/credential/register.ts`。
- 不一致は見つからなかった点: begin（空の input、`existing` の形違いは `invalid_input`、App 設定を読まない）、manifest の 8 欄（`default_events`・`hook_attributes` なし）、conversion（201 以外は `exchange_failed`、`pem`・`webhook_secret` を戻り値に入れない）、再認可（同じ App の install URL、App を作り直さない）、`completed.credentials.registration` の `app` 4 欄、`client_secret` が `screen`・`url`・`post` に現れる step を `failed` に替える自己検査。
- `resolveAppConfig` は `src/github` と `tools/github/dist` に一致なし。
- 記録だけ: reason の一覧の `callback_mismatch` は定義 1 行だけで使用箇所が無い（仕様 222 行は begin からこの検査を除く）。

### 配布物

- `tools/github/dist/cli.mjs`・`main.mjs` を worktree の外（`.scratch/sb214/rebuild`）で再 build し、注釈行を除いて一致（`cmp` rc 0）。差は citty の path の注釈 4 行ずつ。esbuild・citty は隣の worktree `impl-111` の物を使った。
- `dist` の合成 begin: `kind: input`、exit 0、HOME の下への書込み 0 件。

### 未確認・未実施

- 共通側（Rust）T-1〜T-10、共通資格保管・接続元キー、通常利用（#52）への受渡しの実行経路。
- `toolconfig.json` の register の記述と実装の条項ごとの照合（出力は取ったが、結果を記録していない）。
- `docs/specs/github-credential-registration.md`・`credential-interface.md` 5.4・`credential-register-tool.md` との条項ごとの照合。
- 全体の試験の完走（`node_modules` が無い）。
- 分担した subagent（run 56862）は結果を返さなかった。独立した第二の照合は無い。

### 変更 file

- `docs/handoff-214-github-registration-product.md`（新規。この文書だけ）。製品・試験の file は未変更。

### Board への報告

- 受領、19:12 中間結果、19:13 T1 結果を bb-tff4ib へ返信した。判断を仰いだ点: 製品差分なしで T2 を進めるか、旧 37 件は H/Sub-12 の試験側の整合待ちでよいか、未確認の読取りを続けるか、この文書の commit・push の要否。返答は未読（作成時点。未読の通知が 1 件在る）。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/sb-214-github-registration-product` で `git status -sb` と HEAD（`3fd55873`）を確かめる。
2. agent-messenger の `check_messages` で Board の返答を読む。
3. 指示が続行なら、未確認の 3 点（共通側と #52 受渡し、toolconfig、残りの仕様 3 本）を読取りで照合し、この文書へ追記する。
4. H/Sub-12 の整合済み試験を受けたら、固定 SHA で `github-register`・`github-register-cli`・`github196-initial`・`github196-reauth` を実行する（先に `node_modules` の用意が要る）。
