# 引継ぎ: #112 Gitea 既存 repo/release の登録済み資格情報の利用（実装）

- Issue: [#112](https://github.com/agent-hand/superbash/issues/112)
- worktree: `repo/impl-112`、branch: `feat/112-gitea-use`（基点 `integration/80-12-2-gitea-use` の `806dc98`）
- 仕様: `docs/specs/gitea-credential-use.md`（#107 第 3 版。固定 `3313574`）
- 指示: Board `bb-4jqor1`（Sam 由来）。受領は返信済み
- PR: draft [#138](https://github.com/agent-hand/superbash/pull/138)（base `integration/80-12-2-gitea-use`）。本文に `Closes #112` がある。Issue の Development には branch `feat/112-gitea-use` が紐付いている（`gh issue develop --list 112` で確認）。ただし GitHub の `willCloseTarget` は false で、`closedByPullRequestsReferences` は空（既定の branch は `main`、PR の base は統合 branch）。この PR の merge だけでは #112 は自動で閉じない見込みで、Close は親（Sam）の統合の側になる

## 2026-12-31 JST 時点（最新。実装の commit と draft PR の提出まで）

### 実施した事

- `621cff2` feat: `SUPERBASH_PROJECT_STATE` が env にある時（値が `missing` でも）、葉は stdin の 1 行の JSON（`credentialRef: gitea` と `credentials`）だけを使う。形式 → 対象（`--url` と `credentials.url` を正規化して照合）→ scope → 期限の順に確かめ、失敗は終了 code 4。`git credential fill`・環境変数・保存の根へは進まない。印が無い直接起動は今までの経路のまま。
  - 新規: `packages/commands/src/gitea/lib/use.ts`
  - 変更: `packages/commands/src/gitea/lib/gitea.ts`、`packages/commands/.manifest/toolconfig.json`（`gitea repo create`・`gitea release create` に `targetBinding`、終了 code 4 の説明）、`packages/commands/tests/publish.test.js`、`packages/commands/tools/gitea/dist/*.mjs`（build の出力）
- `af9c9b2` test: `publish.test.js` に葉の側の補足を 1 件（GU-02・04・05・09〜16 に当たる範囲）。
- 登録（`gitea credential register`）、Server（`packages/superbash/src`）、#110 の試験、`gitea_scope_e2e.rs` は変えていない。新しい API・設定は足していない。

### 実測した結果（`af9c9b2`）

| 対象 | 結果 |
|---|---|
| `packages/commands` で `node --test` | 138 件: 137 pass・1 skipped・0 fail |
| `packages/superbash` で `cargo test` | `gitea_scope_e2e` の 2 件が失敗。他の試験の束は全て ok |
| `gitea_scope_e2e` の失敗の中身 | 葉が `invalid_input`（終了 code 4）を返す。試験は葉の結果に `scope_unbound` などが出る旧い形を期待している（`:156`、`:260`） |
| 使い捨ての worktree で `feat/96-credential-manager`（`0a170c1`）を重ねた時 | 葉は起きず、Server が `not_registered` を返す所まで進む。試験の `Runner` が `with_credentials` を使っていない為（片付け済み。branch・remote は変えていない） |

### 未達・未検証（完了として扱わない）

- E3: #110 の承認済み試験の全件完走は未実施。`origin/test/110-gitea-use` は `0ab2d5d` で、試験がまだ無い。
- `gitea_scope_e2e.rs` の 2 件は Red のまま。仕様 5 章は「書き換えが要る」とするが、書き換えは #96 の接合（`with_credentials`、`not_registered` を Server が返す形）が基点に入ってからになる。#96 はこの branch にも `integration/80-12-2-gitea-use` にも入っていない。
- GU-20〜GU-25（Server の側）は未検証。GU-25 (a) は #96 の `0a170c1` の読取りでは満たさない（仕様 4.2 の記載のまま。期待は弱めていない）。
- 実機の Gitea では確かめていない（`Authorization: token <access_token>` で OAuth の token が通る事。仕様 4.4 の未確定）。実秘密・実認可・実 publish・Actions は使っていない。

### 独立照合（読取りだけのサブエージェント）の指摘と扱い

1. 4 文字未満の `access_token` は共通の redactor（`src/lib/secrets.ts` の `MIN_SECRET_LENGTH = 4`）で伏せられない。直すと共通の動作か仕様 4.4 の形式条件が変わる為、変えていない。Sam の判断が要る。
2. 葉の側の試験の不足 → `af9c9b2` で補った（GU-10 の全ての組、GU-11 の host・port・path 違い、GU-14 の 30 秒後は試験に無い）。
3. manifest の gitea の説明文（`toolconfig.json` の `:499`・`:510`・`:566` 付近）が「token は git credential fill で引く」のまま。仕様の必須ではない為、変えていない。

### 提出の後の状態（2026-12-31 04:20 JST 頃に再確認。これが最新）

- Board へ、指示 `bb-4jqor1` への返信として成果・未達・判断を仰ぐ 3 点を送った（送信は成功。その時の固定 SHA は `dbef04c`。この追記の commit はその後の、文書だけの変更）。
- その後の `check_messages` は 2 回とも新着なし。PR #138 は draft・OPEN で、comment と review は 0 件。
- `origin/test/110-gitea-use` は `0ab2d5d` のままで、統合 branch との差に試験が無い。Issue #110 は OPEN。#110 の PR は見つからない。E3 は進められない（試験を実装者が書く事は禁止されている）。
- `origin/feat/96-credential-manager` は `origin/integration/80-12-2-gitea-use`（`806dc98`）に入っていない。`origin/feat/96-target-binding` が別にある（中身は読んでいない）。`gitea_scope_e2e.rs` の書き換えと GU-20〜GU-25 は進められない。
- 止まっている理由は上の 2 つの外の依存と、Sam／Board の判断待ち（指摘 1・3、`gitea_scope_e2e.rs` の担当と時期）。

### `origin/feat/96-target-binding` を重ねた実測（2026-12-31 04:20 JST 頃。使い捨ての worktree、片付け済み）

- 対象: `251d453` に `origin/feat/96-target-binding`（`19c3188`。`origin/feat/96-credential-manager` を含む）を detached の worktree `.scratch/t112-with-96tb` の中だけで merge した。衝突は無い。`feat/112-gitea-use` と remote は変えていない。worktree は `git worktree remove --force` で消した。
- 差の範囲（`git diff --stat`）: `packages/superbash/src/`（`credential.rs` の新規、`config.rs`・`main.rs`・`mcp/*`・`sandbox.rs`）、`toolconfig.schema.json`、docs 2 件。`packages/commands` は差に含まれない。
- `cargo test --test gitea_scope_e2e`: 0 passed・2 failed。`project_header_decides_gitea_credential_scope_end_to_end` は `gitea_scope_e2e.rs:156` で、Server が `not_registered` を返し、試験が待つ `scope_unbound` と合わない。`register_screen_submit_registers_gitea_token_for_project_end_to_end` は `gitea_scope_e2e.rs:270` で失敗（文は取っていない）。#96 を重ねてもこの 2 件は通らない。
- `packages/commands` の `node --test`: 92 件、88 pass・3 fail・1 skipped。失敗は `tests/argv.test.js`・`tests/citty.test.js`・`tests/publish.test.js` の file 単位。この worktree では `npm run build` をしていない。原因は未確認（build の無い事が原因かは確かめていない）。`feat/112-gitea-use` の本体での実測（138 件、137 pass・1 skipped・0 fail、`af9c9b2`）とは別の条件の値で、置き換えない。
- 他の束の `cargo test` はこの重ね合わせでは走らせていない。

### 同じ重ね合わせの再実測（2026-12-31。build あり。上の節の未確認 2 点の答え。これが最新）

- 対象: `ec0a2d0` に `origin/feat/96-target-binding`（`19c3188`）を detached の worktree `.scratch/t112-with-96tb` の中だけで merge した。`packages/commands/node_modules` は本体の物へ symlink を張った（worktree の中だけ）。`feat/112-gitea-use` と remote は変えていない。worktree は `git worktree remove --force` で消した。
- `packages/commands` で `npm run build`（終了 0）の後の `node --test`: 138 件、137 pass・0 fail・1 skipped。上の節の「92 件・3 fail」は build をしていない条件の値で、build をした同じ重ね合わせでは失敗は出なかった。
- `cargo test --test gitea_scope_e2e`: 2 件とも失敗のまま。`gitea_scope_e2e.rs:156` は Server が `not_registered` を返し、試験の待つ `scope_unbound` と合わない。`gitea_scope_e2e.rs:270` も Server の返す `資格情報が登録されていない（not_registered）` で失敗する。2 件とも葉が起きる前の Server の応答で止まっている。
- 他の束の `cargo test` はこの重ね合わせでは走らせていない。

### Board への補足の送信の記録（2026-12-31。これが最新）

- 指示 `bb-4jqor1` への返信として、成果の報告（固定 SHA `dbef04c`）の後に補足を 3 通送った。送信は 3 通とも成功した。
  - 補足 1: head が `251d453` へ進んだ事（文書だけの差）と、#110 の試験・#96 が未投入である事。
  - 補足 2: head `ec0a2d0`。`origin/feat/96-target-binding` を重ねた実測（build なし）。
  - 補足 3: head `aa48c68`。build ありの再実測（`node --test` は 138 件・0 fail、`gitea_scope_e2e` の 2 件は `not_registered` で失敗）。
- 補足 3 の送信の直後の `check_messages` は新着なし。判断を仰ぐ 3 点の返事はまだ無い。
- code・試験・manifest は `dbef04c` から変えていない。その後の commit は全てこの文書への追記。

### 次に再開する手順

1. `cd repo/impl-112 && git status -sb && git log --oneline -5` で状態を確かめる。
2. Board／Sam の返事（指摘 1・3 の扱い、`gitea_scope_e2e.rs` の書き換えの担当と時期）を `check_messages` で読む。
3. #110 の試験が `test/110-gitea-use` に入ったら、この branch に重ねて全件を走らせ、結果を PR に書く（E3）。試験のコードは変えない。
4. #96 が統合 branch に入ったら、`gitea_scope_e2e.rs` を仕様 5 章の期待（GU-20〜GU-25）へ書き換えるかを Sam に確かめてから行う。
5. 検証は `cd packages/commands && npm run build && node --test`、`cd packages/superbash && cargo test`。
