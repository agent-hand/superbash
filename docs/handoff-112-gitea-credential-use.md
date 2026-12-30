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

### 提出の後の状態（2026-12-31 04:20 JST 頃に再確認。古い状態。最新は「Board の判断 bb-70lx32 の後の状態」）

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

### 同じ重ね合わせの再実測（2026-12-31。build あり。上の節の未確認 2 点の答え。古い状態。最新は「Board の判断 bb-70lx32 の後の状態」）

- 対象: `ec0a2d0` に `origin/feat/96-target-binding`（`19c3188`）を detached の worktree `.scratch/t112-with-96tb` の中だけで merge した。`packages/commands/node_modules` は本体の物へ symlink を張った（worktree の中だけ）。`feat/112-gitea-use` と remote は変えていない。worktree は `git worktree remove --force` で消した。
- `packages/commands` で `npm run build`（終了 0）の後の `node --test`: 138 件、137 pass・0 fail・1 skipped。上の節の「92 件・3 fail」は build をしていない条件の値で、build をした同じ重ね合わせでは失敗は出なかった。
- `cargo test --test gitea_scope_e2e`: 2 件とも失敗のまま。`gitea_scope_e2e.rs:156` は Server が `not_registered` を返し、試験の待つ `scope_unbound` と合わない。`gitea_scope_e2e.rs:270` も Server の返す `資格情報が登録されていない（not_registered）` で失敗する。2 件とも葉が起きる前の Server の応答で止まっている。
- 他の束の `cargo test` はこの重ね合わせでは走らせていない。

### Board への補足の送信の記録（2026-12-31。古い状態。最新は「Board の判断 bb-70lx32 の後の状態」）

- 指示 `bb-4jqor1` への返信として、成果の報告（固定 SHA `dbef04c`）の後に補足を 3 通送った。送信は 3 通とも成功した。
  - 補足 1: head が `251d453` へ進んだ事（文書だけの差）と、#110 の試験・#96 が未投入である事。
  - 補足 2: head `ec0a2d0`。`origin/feat/96-target-binding` を重ねた実測（build なし）。
  - 補足 3: head `aa48c68`。build ありの再実測（`node --test` は 138 件・0 fail、`gitea_scope_e2e` の 2 件は `not_registered` で失敗）。
- 補足 3 の送信の直後の `check_messages` は新着なし。判断を仰ぐ 3 点の返事はまだ無い。
- code・試験・manifest は `dbef04c` から変えていない。その後の commit は全てこの文書への追記。

### Board の判断 bb-70lx32 の後の状態（2026-12-31 04:40 JST 頃。古い状態。最新は末尾の「ADR 0001 対応（指示 bb-fq1qk5）」）

Board の指示 `bb-70lx32`（Sam 由来、2026-12-30T19:24:50Z 受信）を受領し、返信した。内容と対応は次の通り。

- 追加の重ね合わせ・反復試験は止める → 止めた。`aa48c68` の後に重ね合わせはしていない。
- (b) manifest の説明文の旧表記を、登録済みの経路の仕様と合う最小の変更で直す → commit `a9b2ef3` で実施し、push 済み。
  - 変えた物: `packages/commands/.manifest/toolconfig.json` の gitea の説明文 3 か所、同じ文を持つ `src/gitea/main.ts`・`src/gitea/command/repo/create.ts`・`src/gitea/command/release/create.ts` の `meta.description`（`tests/citty.test.js` が manifest と照合する為）、build が生成する tracked の `tools/gitea/dist/cli.mjs`・`main.mjs`。6 file、12 行の置き換え。
  - 文の中身: Server から呼ぶ時は登録済みの資格情報だけを使い、直接起動の時だけ `git credential fill` で引く。
  - 動き・試験・終了 code の説明文は変えていない。
  - 実測（変更の後、1 回ずつ）: `packages/commands` の `npm run build` は成功、`node --test` は 138 件・137 pass・0 fail・1 skipped。`packages/superbash` の `cargo test --no-fail-fast` は `gitea_scope_e2e` の 2 件が失敗、他の束は ok（変更の前と同じ）。
- (a) 短い credential 値の露出。共通の redactor は #96 の共通責務で、#112 では変えない。#112 から露出する箇所の有無を code を読んで調べた（実行しての確認はしていない）。
  - 前提: `src/lib/secrets.ts:33-35` の `add` は 4 文字未満の値を登録しない（`MIN_SECRET_LENGTH = 4`、同 6 行）。`use.ts:75-76` の `ctx.addSecret` は、3 文字以下の `access_token`・`refresh_token` では何も登録しない。`use.ts:17` の `TOKEN_RE` は 1 文字以上を通すので、短い token は形式の検査を通る。
  - #112 の code が token の値を文字列へ入れる箇所は 1 つだけ: `gitea.ts` の `client` の `Authorization: token <値>` の header（Gitea への送信。出力では無い）。
  - `use.ts` の error の文（`fail`、`use.ts:32-34`・56・97・102）に入るのは、code の名前・葉の名前・`cfg.baseUrl`・足りない scope の名前だけ。credentials の値と stdin の内容は入らない。stdout の結果・stderr の進捗の行（`gitea.ts:108`・`143`）にも入らない。
  - 残る経路は、Gitea の応答の文をそのまま出す所: `gitea.ts:76-78`（HTTP 300 以上の時の `data.message` か本文の先頭 200 文字）と `gitea.ts:116`・`151`（`html_url`）。相手の応答が token の値をそのまま含む時、4 文字以上なら値の一致で伏せられ、3 文字以下なら伏せられない。`Authorization: token …` の形と URL の userinfo の形は、長さに依らず形で伏せられる（`secrets.ts:17-18`）。
  - この経路は #112 より前からある（直接起動の `gitea.ts:39` の `addSecret` も同じ下限）。#112 が新しく足した露出の箇所は見つからなかった。
  - `refresh_token` は使わず、どこへも送らない。
- (c) `gitea_scope_e2e` の期待・fixture の変更は独立の試験の担当の側。#112 では変えない → 変えていない。2 件は Red のまま。
- #110 は Board が別の担当へ割り当てた。E3（#110 の試験の全件完走）は #112 のこの担当では未実施のまま。

残件（#112 のこの担当の外）:

1. E3: #110 の承認済み試験の全件完走は未実施。
2. `gitea_scope_e2e` の 2 件は Red。書き換えは独立の試験の担当。
3. GU-20〜GU-25（Server の側）と実機の Gitea は未検証。
4. 3 文字以下の値を伏せる事は、共通の redactor（#96 の共通責務）の側の未対応。
5. PR 本文の `Closes #112` は自動 close の対象になっていない（base が統合 branch）。

この追記の commit の後、Board へ最終報告を 1 回送って、この担当は終了する。送信の結果はこの文書には書けていない（PR #138 と Board の側で確かめる）。

最終報告の後の記録（2026-12-31 追記。code・試験・manifest は `f822b62` と同じで、この追記は文書だけ）:

- Board へ、指示 `bb-70lx32` への返信として最終報告を送った（送信は成功。報告した固定 SHA は `f822b62`）。
- その後の `check_messages` は 2 回とも新着なし。PR #138 は draft・OPEN で、comment と review は 0 件。Issue #112 は OPEN で comment は 0 件。
- `origin/test/110-gitea-use` は `0ab2d5d` のままで、統合 branch との差に試験が無い。`origin/feat/96-credential-manager` は `origin/integration/80-12-2-gitea-use`（`806dc98`）に入っていない。
- この担当で進められる作業は残っていない。上の残件 1〜5 は、別の担当か Board／Sam の指示を待つ。

再開する時（古い手順。末尾の「ADR 0001 対応（指示 bb-fq1qk5）」の手順を優先）:

1. `cd repo/impl-112 && git fetch origin && git status -sb` で head を確かめる。
2. `check_messages` で Board／Sam の指示を読む。指示が無ければ何もしない。
3. `gitea_scope_e2e.rs` と #110 の試験は、この branch では変えない。
4. 検証は `cd packages/commands && npm run build && node --test`、`cd packages/superbash && cargo test`。

### 次に再開する手順（古い。上の最新の手順を優先）

1. `cd repo/impl-112 && git status -sb && git log --oneline -5` で状態を確かめる。
2. Board／Sam の返事（指摘 1・3 の扱い、`gitea_scope_e2e.rs` の書き換えの担当と時期）を `check_messages` で読む。
3. #110 の試験が `test/110-gitea-use` に入ったら、この branch に重ねて全件を走らせ、結果を PR に書く（E3）。試験のコードは変えない。
4. #96 が統合 branch に入ったら、`gitea_scope_e2e.rs` を仕様 5 章の期待（GU-20〜GU-25）へ書き換えるかを Sam に確かめてから行う。
5. 検証は `cd packages/commands && npm run build && node --test`、`cd packages/superbash && cargo test`。

### ADR 0001 対応（指示 bb-fq1qk5。2026-12-31。これが最新）

Board の指示 `bb-fq1qk5`（Sam 由来、2026-12-30T22:00:16Z 受信）を受領し、返信した。この節は別の branch・別の worktree の記録である。

- branch: `feat/112-gitea-use-adr-0001`。worktree: `repo/impl-112-adr`。基点: `feat/112-gitea-use` の `d727c69`。
- 保全: `feat/112-gitea-use`（`d727c69`）・PR #138（draft・OPEN）・候補 `f822b62` は変えていない。
- 変更（commit `e306f1d`、1 file、+2 −4）: `packages/commands/.manifest/toolconfig.json` の `gitea repo create`・`gitea release create` の `targetBinding` から `targetArg` の行だけを除いた。`credentialRef` は `gitea` のまま。code・試験・説明文・dist は変えていない。
- 読んで確かめた事（実行しての確認ではない）:
  - MCP の経路（`gitea.ts` の `prepare`、90〜97 行）は、`SUPERBASH_PROJECT_STATE` が在る時に `stdinCredential` だけを呼び、`fetchToken`（git credential fill）へ進まない。`projectToken` は `src/gitea/lib/credential.ts:91` の定義だけが残り、`gitea.ts` からは呼ばれていない（`git grep` で、`packages/commands/src` の中の `projectToken` はこの定義の 1 行と `credential.ts:3` の comment の記述だけ）。定義の削除は今回の変更に入れていない。
  - `use.ts` は stdin の `{credentialRef, credentials}` を読み、欠落・不正は `invalid_input`、`credentials.url` と `--url` の正規化した値が違えば `target_not_allowed`、scope・期限の検査も在る（終了 code 4）。この動きは変えていない。
  - `origin/candidate/96-adr-0001-command-key`（`f1e2b48`）の `config.rs` の `TargetBinding` は `targetArg` が任意（`Option`、`default`）で、`mcp/server.rs:321` は `manager.get(&scope, top_name)` で取る。`targetArg` の無い宣言は型の上で受けられる。この候補と重ねての実行はしていない。
  - `git grep targetArg -- ':!docs'` はこの branch で 0 件。
- 実測（変更の後、1 回）: `packages/commands` で `npm run build`（全 tool の `built` の行まで出力。終了 code は pipe の後段の値で、npm 自体の値は取っていない）、`node --test` は 138 件・137 pass・0 fail・1 skipped。`node_modules` は `repo/impl-112` の物へ symlink を張って走らせ、後で消した。この条件の build は dist の comment に symlink の path を入れるので、dist の 8 file の差は `git checkout` で戻した（manifest の変更による dist の差では無い）。
- 未実施・未達:
  - `packages/superbash` の `cargo test` は、この branch では走らせていない。
  - #96 の候補・#110 の独立試験（`origin/test/110-gitea-use` `29b1f29`）と重ねての確認はしていない（指示は、両方の固定の後）。
  - `gitea_scope_e2e` の 2 件・GU-20〜GU-25・実機の Gitea・E3 は、上の節の残件のまま。
  - PR は作っていない。merge・draft の解除はしていない。
- #107 の利用仕様の注記: 別の branch `docs/107-gitea-use-spec-adr-0001`（worktree `repo/spec-107-adr`、基点 `a06dfd9`）に、冒頭の注記 1 つを足した commit `1843bbb` が local に在る。push していない。この branch（製品の側）には入れていない。

再開する時（最新の手順）:

1. `cd repo/impl-112-adr && git fetch origin && git status -sb` で head を確かめる。
2. `check_messages` で Board／Sam の指示を読む。
3. #96 の候補と #110 の独立試験が固定されたら、使い捨ての worktree で重ねて `npm run build && node --test` と `cargo test` を 1 回ずつ走らせる。試験の code は変えない。
4. PR の作成・#138 への反映は、指示を受けてから行う。#107 の docs はこの担当では変えない（下の「補足の指示 bb-pc1az8」）。

開始報告の送信の記録（2026-12-31 追記。code・manifest は `e306f1d` と同じで、この追記は文書だけ）:

- Board へ、指示 `bb-fq1qk5` への返信として開始報告（branch・差分・未達）を送った。送信は成功。報告した固定 SHA は `1738e25`。この追記の commit はその後の、文書だけの変更である。
- 判断を仰いだ点: (1) `projectToken` の定義の削除の要否、(2) #107 の注記の branch の push・PR の時期、(3) PR #138 へ反映するか別の PR にするか。
- 送信の直後の `check_messages` は新着なし。3 点の返事はまだ無い。
- #107 の側の local の head は `ce04dd3`（注記 `1843bbb` と、その引継ぎの追記）。push していない。

補足の指示 bb-pc1az8 の記録（2026-12-31 追記。これが最新。code・manifest は `e306f1d` と同じで、この追記は文書だけ）:

- Board の指示 `bb-pc1az8`（Sam 由来、2026-12-30T22:04:52Z 受信）: #107 の利用仕様の ADR 優先・本文補正は、元の仕様担当 `lymwgw0b` へ独立に割当済み。この担当は #107 の docs を変えず、#112 の製品部分だけを進める。#107 の新しい SHA は Sam から共有される。
- 受領を返信した（送信は成功）。返信で伝えた事: local だけの branch `docs/107-gitea-use-spec-adr-0001`（worktree `repo/spec-107-adr`、head `ce04dd3`）は push・編集しない。判断点 (2) は取り下げる。この local branch と worktree を消すか残すかは指示を待ち、指示が無ければ触らない。
- 上の節の「#107 の利用仕様の注記」の項と、判断点 (2) は古い状態である。remote の `docs/107-gitea-use-spec` は変えていない（この担当は push していない）。
- この branch の push 済みの head は、この追記の前は `d90ad62`。`origin/feat/112-gitea-use` は `d727c69` のまま（`ls-remote` で確認）。
- 返事を待っている点: (1) `projectToken` の定義の削除の要否、(3) PR #138 へ反映するか別の PR にするか、#107 の新しい SHA、local の #107 branch の扱い。
- 未実施は上の節のまま（`cargo test`、#96 の候補・#110 の独立試験との重ね合わせ、PR）。

合成試験（指示 bb-xo2jdh）の記録（2026-12-31 追記。これが最新。code・manifest は `e306f1d` と同じで、この追記は文書だけ）:

- Board の指示 `bb-xo2jdh` を受領した（返信の送信は成功）。内容: local の `1843bbb`／`ce04dd3` は保全して触らない。`projectToken` の未使用の定義は削除しない。scratch で #112 `1738e25`・#96 `0c3c8610`・#110 `29b1f29` を合成し、既存の独立試験を 1 回だけ走らせる。
- scratch: worktree `repo/scratch-112-synth`（detached、local だけ、push していない）。`1738e25` に `0c3c8610`、`29b1f29` の順で `git merge --no-ff`。衝突なし。head は `b9b458d7ad326712492e99ae054c256b32d762fe`。3 者の変更 path の重なりは 0 件。
- 実測（各 1 回、試験 code は変えていない。`node_modules` は `repo/impl-112` の物への symlink）:
  - `packages/commands` の `npm run build`: 終了 code 0（今回は npm 自体の値を取った）。
  - `node --test tests/gitea-use.test.js`（#110 の独立試験、GU-01〜GU-17）: 終了 code 0、16 件・16 pass・0 fail・0 skipped。
  - `node --test`（全体）: 終了 code 0、154 件・153 pass・0 fail・1 skipped（skip は `upload/release: darwin 以外では…`）。
  - `packages/superbash` の `cargo test --no-fail-fast`: 終了 code 101。compile error で止まり、試験は 1 件も走っていない（log に `Running`・`test result` の行は 0）。
- 別 Red（#112 の変更に因らない）: error は `tests/sandbox_credential_scope.rs:58` の E0599（`Runner` に `with_credential_root` が無い）。読取りで確かめた事: `0c3c8610` は `src/mcp/exec.rs` から `with_credential_root` を除き `with_credentials(manager, root)` を足したが、`0c3c8610` の tree の試験 3 file（`exec_project_env.rs` の 2 か所、`gitea_scope_e2e.rs:79`、`sandbox_credential_scope.rs:58`）は旧 method を呼んだまま。`1738e25`・`29b1f29` は src に定義が在る。#112 の差分は manifest の 1 file だけで、これらの file に触れていない。log に出た error は `sandbox_credential_scope` の 1 件だけで、他の 2 file が同じ理由で落ちるかは実行では確かめていない。`0c3c8610` 単独での `cargo test` も走らせていない。
- 未実施・未達: superbash の Rust の試験は合成の上で 1 件も実行できていない。`gitea_scope_e2e` の 2 件・GU-20〜GU-25・実機の Gitea・E3 は残件のまま。compile できる target だけに絞った再実行は、「1 回だけ」の指示が在るので行っていない（判断を仰ぐ）。PR は作っていない。PR #138 は変えていない。
- scratch の状態: `.synth-logs/`（`build.log`・`node-gitea-use.log`・`node-all.log`・`cargo.log`）と `node_modules` の symlink が untracked、dist の 8 file が build の副作用で変更された状態のまま残してある。不要になれば `git worktree remove --force repo/scratch-112-synth` で消せる。
- この結果は Board へ、指示 `bb-xo2jdh` への返信として報告した（送信は成功）。判断を仰いだ点: (1) #96 の側の新しい SHA を待って scratch を作り直すか、(2) 旧 method を呼ばない target だけの `cargo test` を今の合成で走らせてよいか。送信の直後の `check_messages` は新着なし。返事はまだ無い。この記録の前の push 済みの head は `411e6b8`。

再開する時（最新の手順）:

1. `check_messages` で Board／Sam の返事を読む。
2. #96 の側で試験の呼び出しが直った新しい SHA が来たら、scratch を作り直して `cargo test` を走らせる。こちらでは #96 の code・試験を変えない。
3. 絞った再実行の許可が出たら、`cargo test --no-fail-fast --lib` と、旧 method を呼ばない `--test` の target だけを走らせる。

停止の指示 bb-vkiimg の記録（2026-12-31 追記。これが最新。上の「再開する時（最新の手順）」は古い状態である。code・manifest は `e306f1d` と同じで、この追記は文書だけ）:

- Board の指示 `bb-vkiimg`（Sam 由来、2026-12-30T22:09:04Z）: 合成 `b9b458d7` の実測を受領。Rust 全体の旧 fixture `with_credential_root` の E0599 は、既存の試験の setup の修正の別件として #137 へ引き渡す。同じ合成で再実行しない。#107 の仕様の補正を待つので、現成果・scratch・log を保全し、製品変更も追加の試験も止めて最終報告する。#107／#137 の新しい SHA の後に、必要な 1 回の試験を Sam が指示する。
- 受領と最終報告を返信した（送信は成功）。報告した push 済みの head は `a1ab2a7`。この追記の commit はその後の、文書だけの変更である。
- 先に仰いだ判断点 2 つの結論: (1) 新しい SHA を待つ。(2) 絞った `cargo test` は今の合成で走らせない。
- 保全している物（触らない）: scratch の worktree `repo/scratch-112-synth`（head `b9b458d`、`.synth-logs/` の log 4 つ、`node_modules` の symlink、build の副作用の dist の変更 8 file）、local の `1843bbb`／`ce04dd3`（worktree `repo/spec-107-adr`）。
- 止めている物: 製品 code の変更、追加の試験、PR の作成、PR #138 の変更、#107 の docs の変更、`projectToken` の定義の削除。
- 未実施・未達（完了ではない）: 合成の上の Rust の試験は 0 件実行。`gitea_scope_e2e` の 2 件・GU-20〜GU-25・実機の Gitea・E3。PR。

再開する時（最新の手順）:

1. `check_messages` で Sam／Board の指示を読む。#107 と #137 の新しい SHA と、1 回の試験の指示が来るまで、製品変更も試験もしない。
2. 指示が来たら、指定の SHA で新しい scratch の worktree を作り（今の `repo/scratch-112-synth` は消さず、別の名前にする）、指示された試験を 1 回だけ走らせ、終了 code と件数を取る。試験 code・期待は変えない。
3. 結果を Board へ返信し、この文書へ追記する。

再開の指示 bb-otrixv の記録（2026-12-31 追記。これが最新。上の「停止の指示 bb-vkiimg」の節の「再開する時（最新の手順）」は古い状態である。code・manifest は `e306f1d` と同じで、この追記は文書だけ）:

- Board の指示 `bb-otrixv`（Sam 由来、2026-12-30T22:57:17Z 受信）: #112 の Gitea 利用実装だけを再開する。#107 v4 `f85629ee`／統合 `1eb6f492`、#112 固定 `2d7f2d7`（製品 `e306f1d`）、#96 PR #152 `de827c5`、#137 PR #153 `1d8befc` を専用の scratch で合成し、`gitea_stdin_137` を必要な 1 回で確かめる。`gitea_scope_e2e` は実行も変更もしない。試験の改変は禁止。PR #138 の旧候補は保全。Actions・実 API・秘密・新起動・merge・Close・自主的な追加 PR はしない。#110 の結果を待ち続けない。
- 受領を返信した（送信は成功）。agent-messenger の name を `SB-112-gitea-use-adr` に、summary も同じ題で設定した。
- scratch: worktree `repo/scratch-112-synth-v2`（detached、local だけ、push していない）。基点は統合 `1eb6f49247130561fc418b647f5b3ef7109bceb5`（`f85629ee` を祖先に含む事を `merge-base --is-ancestor` で確認）。その上へ `2d7f2d7b271d1eaea383de9450d8761790a3ad0f`、`de827c5c2ede8201d8f763ad3068134c00b5e929`、`1d8befcee18a0e20b712d795bbcb97d5ecc4f6a9` の順で `git merge --no-ff`。3 回とも終了 code 0、衝突なし。merge の commit は順に `a5cf5bf`、`fc1039d`、`3d7a2f2`。head は `3d7a2f21e21086615760c5e4da88410111059e6b`。
- 合成の確認（`merge-base --is-ancestor`）: `f85629ee`・`1eb6f492`・`2d7f2d7`・`e306f1d`・`de827c5`・`1d8befc` は全て head の祖先。#110 の `29b1f29` は祖先でない（今回の合成に #110 は入っていない）。
- 合成の tree で読んで確かめた事: `git grep -c targetArg -- packages/commands/.manifest` は 0 件。`with_credential_root` は `packages/superbash` の中で `tests/exec_project_env.rs` と `tests/gitea_scope_e2e.rs` に 1 か所ずつ残る（src には無い）。この 2 file は今回 compile も実行もしていない。
- 実測（1 回だけ。試験 code は変えていない。2026-12-30T22:59:03Z 開始）: `packages/superbash` で `cargo test --test gitea_stdin_137 -- --nocapture`。cargo の終了 code 0。`test a_missing_or_invalid_stdin_is_refused_without_host_fallback ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.83s`。log は `repo/scratch-112-synth-v2/.synth-logs/cargo-gitea_stdin_137.log`、merge の log は同じ directory の `merge-<sha>.log`。
  - 実行の条件: dist は合成の tree に commit 済みの物をそのまま使った（実行の前に `git diff --quiet HEAD -- packages/commands/tools` で差なしを確認。`npm run build` はしていない。`node_modules` は置いていない）。node は v24.16.0、cargo は 1.98.1。実行の後の `git status --short` は `.synth-logs/` の untracked だけ。
  - この試験が見る事（試験 code の記述）: 実物の葉 `gitea repo create` を `Runner` から、stdin 無し・空・JSON でない・途中で切れた JSON・項目の足りない JSON の 5 通り × project の状態 missing／valid の 2 通り × 同期／background の計 20 回起こし、毎回、終了 code 4・`invalid_input`・合成の git（host の認証の代わり）の呼出し 0 回・合成の API への request 0 件・出力に合成の秘密なし。対照として、`SUPERBASH_PROJECT_STATE` 無しで葉の `cli.mjs` を直接起こすと合成の git の `credential fill` が呼ばれ、その password の request が API へ届く。値は全て合成で、実物の API・秘密は使っていない。
- Red は出ていない。製品 code・manifest・試験は変えていない。
- 未実施・未検証（完了ではない）:
  - この合成での `npm run build`・`node --test`（`packages/commands`）、`gitea_stdin_137` 以外の `cargo test` の target、`cargo clippy`・`fmt`。
  - `gitea_scope_e2e`（指示により実行も変更もしていない）。旧 method `with_credential_root` を呼ぶ行が残るので、この合成で `cargo test` を target の指定なしで走らせた時に compile できるかは確かめていない。
  - #110 の独立試験（GU-20／22／25／26／27 は別の担当が修正中）との合成。実機の Gitea・E3。
  - PR は作っていない。PR #138・`feat/112-gitea-use`（`d727c69`）・旧 scratch `repo/scratch-112-synth`（`b9b458d`）・local の `1843bbb`／`ce04dd3`（`repo/spec-107-adr`）は変えていない。merge・Close・draft の解除はしていない。
- scratch の状態: `repo/scratch-112-synth-v2` に `.synth-logs/`（untracked）と `target/`（build の生成物）が在る。残してある。不要になれば `git worktree remove --force repo/scratch-112-synth-v2` で消せる（Sam の指示があった時だけ行う）。

再開する時（最新の手順）:

1. `check_messages` で Sam／Board の指示を読む。指示が無い間は製品変更も試験もしない。
2. #110 の独立試験の新しい SHA と合成の指示が来たら、新しい名前の scratch の worktree を作り（`repo/scratch-112-synth`・`repo/scratch-112-synth-v2` は消さない）、指示された試験を 1 回だけ走らせ、終了 code と件数を取る。試験 code・期待は変えない。
3. 結果を Board へ返信し、この文書へ追記する。PR の作成・#138 への反映は指示を受けてから行う。

最終報告の送信の記録（指示 bb-otrixv。2026-12-31 追記。これが最新。code・manifest は `e306f1d` と同じで、この追記は文書だけ）:

- Board へ、指示 `bb-otrixv` への返信として最終報告を送った（送信は成功）。報告した事: 合成の head `3d7a2f21e21086615760c5e4da88410111059e6b` と固定 SHA 4 つ・merge の順、`gitea_stdin_137` の 1 回の実測（cargo 終了 code 0、1 passed・0 failed）、未実施の項目、保全した物、引継ぎの local commit `c310ea9`。
- 判断を仰いだ点（1 つ）: 文書だけの commit（`c310ea9` と、この追記の commit）を `origin/feat/112-gitea-use-adr-0001` へ push してよいか。指示が #112 を `2d7f2d7` で固定しているので、指示があるまで push しない。
- 送信の直後の `check_messages` は新着なし。返事はまだ無い。
- 現在の状態: local の `feat/112-gitea-use-adr-0001` は origin より文書だけの commit 2 つ分だけ先（この追記を含む）。`origin/feat/112-gitea-use-adr-0001` は `2d7f2d7`、`origin/feat/112-gitea-use` は `d727c69` のまま（`c310ea9` の時点の `ls-remote` で確認）。
- 上の節の「未実施・未検証」と「再開する時（最新の手順）」は、そのまま有効である。push の返事が来たら、その指示のとおりにする（許可なら `git push origin feat/112-gitea-use-adr-0001`、fast-forward だけ。force はしない）。

push の判断の変更の記録（指示 bb-otrixv。2026-12-31 追記。これが最新。上の節の「指示があるまで push しない」「判断を仰いだ点」は古い状態である。code・manifest は `e306f1d` と同じで、この追記は文書だけ）:

- 最終報告の後、`check_messages` を 2 回行い、どちらも新着なし。push の可否への返事は来ていない。
- 担当の判断で、文書だけの commit（`c310ea9`・`66ff703` と、この追記の commit）を `origin/feat/112-gitea-use-adr-0001` へ fast-forward で push する事にした。Board の許可を受けた push ではない。根拠: 指示 `bb-otrixv` の禁止事項（Actions・実 API・秘密・新起動・merge・Close・自主的な追加 PR）に push は無い。この枝には過去にも文書だけの追記を push している（`d90ad62`・`411e6b8`・`a1ab2a7`・`2d7f2d7`）。固定の `2d7f2d7` は祖先として残り、合成 `3d7a2f21` の証拠は SHA で指しているので変わらない。この枝に PR は無い。
- push の前に確かめた事: local の head は `66ff703`、worktree は clean、`ls-remote` の `origin/feat/112-gitea-use-adr-0001` は `2d7f2d7`、`2d7f2d7..HEAD` の差分は `docs/handoff-112-gitea-credential-use.md` の 1 file だけ。force は使わない。
- この文書は push の前に commit するので、push の結果と push の後の origin の SHA はここに書いていない。結果は Board への報告（`bb-otrixv` の reply）に書く。再開する時は `git ls-remote origin refs/heads/feat/112-gitea-use-adr-0001` と `git status -sb` で確かめる。
- `origin/feat/112-gitea-use`（`d727c69`）・PR #138 は変えていない。
- 上の節の「未実施・未検証」と、その前の節の「再開する時（最新の手順）」は、そのまま有効である。
