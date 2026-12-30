# #111 npm 登録済み資格情報の利用（実装） 引継ぎ

- 対象: Issue [#111](https://github.com/agent-hand/superbash/issues/111)「[SB-NPM-USE] npm既存publishに登録済み資格情報の利用処理を実装する」
- repository: `agent-hand/superbash`
- branch: `feat/111-npm-use`（base `develop`、起点 `0ab2d5d92ca344707c5a59c65c941515d960fe63`）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/impl-111`
- 仕様: #106 の PR #120 の `ce48f5e` の `docs/specs/npm-credential-use.md`（部分承認の範囲）と #89 の既決。`develop` にはまだ無い
- 期待値の試験: #108 の PR #127、固定 SHA `fad1f8366ba974f92a8a5d3c0b10c3431d51c8bb`（worktree `repo/test-108`。この作業では変えていない）
- 指示: Board の instruction `bb-rrrhrp`（再割当。前の担当 `gbfvsgpu` の未 commit の 5 件を引き継いだ）

新しい状態を上に足す。古い節は経緯として残す。

## 2026-12-31（JST。UTC では 2026-12-30T23 時台） 最新: 指示 `bb-qat4nr`、Server の印による fail closed、候補 PR #162

この節が最新。下の節は経緯として残す（下の節の「K-10 の stdin が無い case は入れていない」「guard は取り消した」「決まるまで code は変えない」は、この節の branch では古い）。先頭の一覧の branch・worktree は旧候補（PR #133）の物で、この節の作業は下の別の branch・worktree で行った。

- branch: `feat/111-npm-use-adr-0001`（基点 `c6797c4bde961a6e8179be9f6f401a53f289f689`。PR #133 の head と同じ commit）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/impl-111-adr`
- 候補 PR: [#162](https://github.com/agent-hand/superbash/pull/162)（base `integration/80-12-3-npm-use`）
- code の固定 SHA: `106c33c963fded9361e563329a401bed490c4345`
- 旧候補: PR #133（branch `feat/111-npm-use`、head `c6797c4`、worktree `repo/impl-111`）は動かしていない。

### 受けた指示（Board の instruction `bb-qat4nr`、`sam-http` 由来の中継。受領を reply した）

- session 名 `SB-111-npm-use-adr`。#111 の npm の既存 publish の利用の実装だけを始める。PR #133 の `c6797c4` の旧候補を保全し、専用の worktree・branch で行う。
- #106 の修正中の `60b3d6e` と、既決の #107 U2／#96 の marker の契約に基づき、既存の `SUPERBASH_PROJECT_STATE` の「存在」で MCP 起動を識別する（値が `missing`・`invalid` でも MCP）。MCP で stdin が不足・不正なら fail closed。host の認証への fallback は禁止。marker の無い直接の CLI は現行の経路を維持する。
- #108 の独立の試験の K10 の Red は、必要な 1 回だけ確かめる。製品の最小の修正。
- 宣言 `targetBinding.credentialRef=npm` は既決だが、既存の他の registry の MCP の利用の経路を黙って止める問題のため、今回は付与も公開の routing の変更もしない（候補の提案と検証は別の判断）。
- 新しい認証の経路・registry の廃止・登録フロー・SDK・新しい I/F・試験の code の変更はしない。
- 固定 SHA の候補 PR・Development・`Closes #111`、実測と残件を報告して終了する。Actions・実の publish・実の API・秘密・merge・Close・自主の追加の PR・文書は禁止。

### 実施した内容

- `repo/impl-111` から `git worktree add ../impl-111-adr -b feat/111-npm-use-adr-0001 c6797c4` で専用の worktree と branch を作った。
- `packages/commands/src/npm/lib/npm.ts` の `publishInner` を変えた（11 行の追加・2 行の削除）。
  - `src/lib/credentials.ts` の `PROJECT_STATE_ENV` を import し、`env[PROJECT_STATE_ENV] !== undefined` を Server からの起動の印として扱う。値は見ない。
  - 印が在るか、stdin に資格情報が在る時は、登録済みの資格情報を使う経路として扱う（registry は npmjs に固定）。
  - その経路で stdin の資格情報が無い時は、npm ping も npm publish も起動せずに断る（終了 code 1、既存の結果の形。key `code` は足さない）。
  - 印が無く stdin も無い起動は `c6797c4` のまま（host の npm の設定）。
- `npm run build` で `tools/npm/dist/cli.mjs`・`main.mjs` を作り直した。`packages/commands/node_modules` は `repo/impl-111` から写した（git の追跡の対象で無い）。
- commit `106c33c` を `origin/feat/111-npm-use-adr-0001` へ通常の push をした（新しい branch。force は使っていない）。
- PR #162 を作った（本文の 1 行目は `Closes #111`）。作成の直後は `closingIssuesReferences` が空だったので、GraphQL の `addCloseIssueReferences` を 1 回実行した（入力は `issueId`＝Issue #111 の node ID、`pullRequestIds`＝PR #162 の node ID）。
- agent-messenger の name を `SB-111-npm-use-adr` にし、summary を設定した。

### 確認できた事実（実行の結果）

- `packages/commands` の全体（修正と build の後、#108 の試験 file を置かない状態）: 137 件中、pass 136・fail 0・skip 1。
- #108 の試験（worktree `repo/test-108` の HEAD `6043a41313dcb306980801bb60c6516064b01a70` の `packages/commands/tests/npm-credential-use.test.js` を、無改変でこの worktree の `tests/` に写して 1 回実行し、実行の後に消した）: 15 件中、pass 14・fail 1。fail は「【Red・未検証】stdin の無い実行は、登録済みの経路では host の認証へ fallback せず、npm publish を起動しない（K-10。U-1・U-2 が未決）」の 1 件。この試験 file に `SUPERBASH_PROJECT_STATE` を渡す所は無い（grep で 0 件）。
- 印を付けた起動の合成の確かめ（file にしていない一時の script。合成の Token と、試験の helper の偽の npm だけ。40 通り: `--dry-run` の有無 × 印 無し・`valid`・`missing`・`invalid`・空の文字列 × stdin 無し・空・不正・正）:
  - 印が在り、stdin が無し・空・不正の 24 通り: 全て終了 code 1、`ok` は false、ping 0 回、publish 0 回。
  - 印が在り、stdin が正しい 8 通り: 終了 code 0、publish の argv に `--userconfig` が在る。
  - 印が無く、stdin が無い 2 通り: 終了 code 0、publish の argv に `--userconfig` は無い。
  - 印が無く、stdin が空・不正の 4 通りは終了 code 1、stdin が正しい 2 通りは終了 code 0 で `--userconfig` が在る。
  - 40 通りの全てで、一時の dir の残りは 0、出力と偽の npm の記録に合成の Token は無く、結果に key `code` は無い。
- Server の側（この branch の source の読取り。実行による確かめでは無い）: `packages/superbash/src/mcp/exec.rs` の `command` は、全ての起動に `PROJECT_STATE_ENV` を付け（285 行）、stdin を `Stdio::null()` にする（295 行）。stdin を pipe にするのは `run_scoped_stdin` に bytes を渡した時だけで、`server.rs` でそれを呼ぶのは登録画面の `submit`（151 行）だけである。通常の `execute` は `run_scoped`（251 行）と `start_background_scoped`（223 行）を使う。
- push の後: `git ls-remote` の `refs/heads/feat/111-npm-use-adr-0001` は `106c33c`、`refs/heads/feat/111-npm-use` は `c6797c4` だった。
- PR #162（紐付けの後の読取り。head `106c33c` の時点）: OPEN、`isDraft` は false、base `integration/80-12-3-npm-use`、`mergeable` は `MERGEABLE`、`changedFiles` 6、`closingIssuesReferences` に #111、`statusCheckRollup` は 0 件。mutation の応答は `issue{number:111,state:OPEN}`、終了 code 0。
- Issue #111 は OPEN で、`closedByPullRequestsReferences` に #133 と #162 が在る。PR #133 は OPEN、head `c6797c4`、`closingIssuesReferences` に #111 のまま。

### 変更ファイル

- code の commit `106c33c`: `packages/commands/src/npm/lib/npm.ts`、`packages/commands/tools/npm/dist/cli.mjs`・`main.mjs`（build の結果）。
- この文書は、その後の文書だけの commit で足した（PR #162 の head はその commit に進む。code の固定 SHA は `106c33c` のまま）。

### 影響の範囲・未達・未検証（完了としていない）

- 上の Server の読取りの通りなら、この修正の後、Server 経由の通常の `execute` の `npm publish` は、Server が資格情報を stdin で渡す実装が入るまで、宛先の registry に依らず全て断られる（他の registry 宛ても含む）。Rust の Server から葉を起こす経路では実行していない。
- #108 の K-10 の Red の 1 件は残る（試験が印を渡さないので、直接の CLI の経路として動く。試験は変えていない）。
- 既存の `publish.test.js` の npm の試験に印を足した時の結果は、この branch では実行していない（下の `bb-gkljju` の節には、同じ趣旨の guard で 4 件が fail した記録が在る）。
- `targetBinding.credentialRef=npm` の宣言の付与、他の registry の経路の routing、`targetName` と Server の対象の文字列の一致は入れていない（指示による）。
- #106 の `60b3d6e` の仕様は、`SUPERBASH_PROJECT_STATE`・U-2・K-10・fail closed の行を grep で読んだだけで、全体を条ごとに突き合わせてはいない。
- 実の registry・実の秘密・実の API・Actions・実の 2FA、npm 11.13.0 以外の版、sandbox の中、stdin が開いたままの空の pipe は未検証。
- この branch に専用の試験は足していない。PR #162 の review・merge・close は行っていない。checks は報告なし。
- 候補が 2 つ（PR #133 と #162）在り、どちらも #111 に紐付いている。どちらを採るかは Sam の判断。

### 再開の手順

1. `gh pr view 162 --repo agent-hand/superbash --json state,baseRefName,headRefOid,isDraft,mergeable,closingIssuesReferences` で状態を読む。
2. `cd /Users/koube/work/mcp-tools/superbash/repo/impl-111-adr/packages/commands && node scripts/build.mjs && node --test`（137 件中 pass 136・skip 1 が今の状態。build の後に `git status --short` が空である事も見る）。
3. Board・Sam の判断を `check_messages` で読む。採る候補、Server が stdin で資格情報を渡す実装の担当、`targetBinding` の宣言の扱いが決まるまで、code は変えない。
4. PR #162 を取り下げる時は、PR を close し、`git push origin --delete feat/111-npm-use-adr-0001` で branch を消す（どちらも Sam の判断の後）。

## 2026-12-31（JST。UTC では 2026-12-30T21:30Z 頃） （古い）指示 `bb-gkljju`、U-8 の差異の修正、PR の base の変更

（古い。最新は上の `bb-qat4nr` の節）この節は旧候補 PR #133・branch `feat/111-npm-use` の状態。下の節は経緯として残す（下の節の「code は `22ee95c` から変えていない」「base `develop`」「固定 `ce48f5e`・`fad1f83`」は古い）。

### 受けた指示（Board の instruction `bb-gkljju`、`sam-http` 由来の中継。受領を reply した）

- session 名 `SB-111-npm-use`。#111 の既存の npm publish の利用の接合を個別の完了へ進める。既存の PR・branch・worktree を使い、作り直さない。
- 仕様の固定は #106 第 3 版 `5a86354a80d934f28d7200958c39bdf07c5aa486`（PR #120 は `integration/80-12-3-npm-use` へ統合済み）。
- #108 の独立の試験は別の担当。試験は変えない。承認待ちで個別の実装を止めない。
- 現行の code に対し、確定済みの範囲の差異だけを最小に直す。U-1・U-2 の routing・target の共通の I/F が未確定の所の実装、新しい env・新しい公開の flag は禁止。実の registry の受入は統合の側。
- PR の base は `integration/80-12-3-npm-use`、`Closes #111`。merge・draft の解除は Sam。Actions・実の npm・実の秘密・本番の変更はしない。

### 実施した内容

- 第 3 版 `5a86354` と、実装が合わせていた `ce48f5e` の `docs/specs/npm-credential-use.md` の差を読んだ（121 行の追加・82 行の削除）。
- 差異の修正（code の commit `01e8aa58b82de2fdaea914b6c60845420f0085d5`）: 第 3 版 4.2 の U-8（新しい key `code` も新しい error の識別子も公開の結果へ足さない）に合わせ、登録済みの資格情報を使う実行の失敗の結果から `code`（`credential_invalid`・`credential_expired`・`target_mismatch`・`publish_failed`）を除いた。`error` の文・終了 code・他の key は変えていない。
- `origin/feat/111-npm-use` へ通常の push をした（force は使っていない）。
- PR #133 の base を `develop` から `integration/80-12-3-npm-use` へ変えた（`gh pr edit 133 --base`。戻す時は `--base develop`）。本文も今の状態に書き換えた。

### 試して取り消した変更（commit していない）

- 「既存の env `SUPERBASH_PROJECT_STATE` が在り、stdin に資格情報が無い時は断る」という guard を `npm.ts` に一度足し、取り消した。理由:
  - 既存の `publish.test.js` の npm の試験の env へその marker を足した一時の写しで、4 件が fail した（`--registry` が無い時に npm 自身の設定へ任せる既存の動きが断られる）。指示の「既存コマンドと入出力維持」に反する。
  - どの起動を登録済みの経路と見なすかは、未確定の U-1・U-2 の routing で、実装は禁止されている。
  - 無改変の #108 の試験は、guard が在っても 14 pass・1 fail のままだった。15 件 pass になったのは、試験の一時の写しへ marker を足した時だけだった。

### 確認できた事実（実行の結果）

- `5a86354` は `origin/integration/80-12-3-npm-use`（`d4aadb6d92538c5064ca952af15b87e79e0887a1`）の祖先。この branch と `integration` の merge-base は `0ab2d5d`。
- `packages/commands` の全体（guard を取り消し、`code` を除いて build した後の tree）: 137 件中、pass 136・fail 0・skip 1。
- #108 の試験（`origin/test/108-npm-use` の `83f5cf1d0c46c3d64ede9eed008813fae44815b0` の `npm-credential-use.test.js` を、無改変で `/tmp` の一時の写しに置いて実行。実行の後に消した）: 15 件中、pass 14・fail 1。fail は「【Red・未検証】stdin の無い実行は、登録済みの経路では host の認証へ fallback せず、npm publish を起動しない（K-10。U-1・U-2 が未決）」の 1 件。
- src と dist に、上の 4 つの識別子の `code:` の行は残っていない（grep で 0 件）。
- push の後: `git ls-remote` の `refs/heads/feat/111-npm-use` は `01e8aa5` で、手元の HEAD と同じだった。
- PR #133（push と base の変更の後の読取り）: OPEN、base `integration/80-12-3-npm-use`、head `01e8aa5`、`mergeable` は `MERGEABLE`、`changedFiles` 6、`closingIssuesReferences` に #111、`isDraft` は false（draft の状態は変えていない）、`statusCheckRollup` は空。Issue #111 は OPEN で、`closedByPullRequestsReferences` に #133 が在る。

### 変更ファイル（commit `01e8aa5`）

- `packages/commands/src/npm/lib/credential.ts`
- `packages/commands/src/npm/lib/npm.ts`
- `packages/commands/tools/npm/dist/cli.mjs`・`main.mjs`（build の結果）
- この文書は、その後の文書だけの commit で足した（PR #133 の head はその commit に進む）。

### 未達・未検証（完了としていない）

- K-10 の「stdin が無い」case（#108 の Red の 1 件）。登録済みの経路と既存の未 bound の経路を葉の側で見分ける I/F（U-1・U-2 の routing、#96）が未確定で、入れていない。今の葉は、stdin が `/dev/null`・端末の時は既存の経路（host の npm の設定）として動く。
- 3.5 の 4（`targetName` と Server の対象の文字列の一致）、`targetBinding` の宣言は入れていない（#96 による）。
- 第 3 版の差のうち、今回 code を合わせたのは U-8 だけ。他の節（S-1〜S-6、U-7、U-4）は、#108 の試験の 14 件の pass と、下の節の source の照合・合成の実行に依る。今回、それらを 1 件ずつ仕様の条と突き合わせ直してはいない。
- 実の registry・実の秘密・Actions・実の 2FA、npm 11.13.0 以外の版、sandbox の中、Rust の Server から stdin を渡す経路、stdin が開いたままの空の pipe は未検証。
- この branch に専用の試験は足していない（試験は #108 の担当）。
- PR #133 の review・merge は行っていない。checks は報告なし。

### 再開の手順

1. `gh pr view 133 --repo agent-hand/superbash --json state,baseRefName,headRefOid,isDraft,closingIssuesReferences` で状態を読む。
2. `cd /Users/koube/work/mcp-tools/superbash/repo/impl-111/packages/commands && node scripts/build.mjs && node --test`（137 件中 pass 136・skip 1 が今の状態）。
3. #108 の試験は `git show origin/test/108-npm-use:packages/commands/tests/npm-credential-use.test.js` を `/tmp` の写しに置いて実行する（worktree の `tests/` には置かない）。
4. U-1・U-2 の routing の I/F が決まったら、`npm.ts` の `publishInner` の `credIn === undefined` の時の扱いをそれに合わせる。決まるまで code は変えない。

## 2026-12-31（JST。UTC では 2026-12-30T17:36Z 頃） （古い）判断 `bb-b313dj` の受領、Development の紐付け、照合と証跡

（古い。最新は上の `bb-gkljju` の節）下の節の「未決 1・2」と「次の手」は、この節で置き換わる。この節の時点では code は `22ee95c` から変えていない。

### 受けた判断（Board の instruction `bb-b313dj`、Sam 由来の中継。受領を reply した）

- #106 の固定 `ce48f5e` の U-1・3.1／3.7 の両条件を維持する。
- 共通管理から登録済みの資格情報を使う経路は、不足・不正で fail closed。host の認証への fallback は禁止。
- 未登録は Server が葉の起動の前に断る。stdin で空・不正を受けた葉も断る。
- 既存の未 bound の経路は消さない。ただし `/dev/null`・TTY を、登録済みの経路の成功扱いにはしない。
- U1／U2 の判別の I/F が未決なので、現時点で全件合格・完了としない。公開の引数の追加・既存の試験の期待の変更は禁止。
- #108 は別の担当へ割当の準備中（K-10 の期待は弱めない）。
- PR #133 は `Closes #111` と Development の正式な紐付けを確かめて訂正する。code の再実装は要らない。
- 新しい設計・実の publish は試さない。同じ試験を反復しない。成果の固定と、残件・合成試験の条件の報告の後に終了する。

### 実施した内容

- PR #133 の本文の先頭を `Refs #111` から `Closes #111` に直した（`gh pr edit`）。
- 本文だけでは紐付かなかった（`closingIssuesReferences` が空。repository の default branch は `main`、PR の base は `develop`）。#106 の引継ぎに在る手段と同じ GraphQL の `addCloseIssueReferences` を 1 回実行した（入力は Issue #111 の node ID と PR #133 の node ID）。
- PR #120 の `ce48f5e..1ea2e36` の差を読んだ。
- 既存の source（`credential.ts`・`npm.ts`・`src/lib/proc.ts`・`src/lib/runtime.ts`）を読んで、秘密の流れを照合した（読取りだけ。実行による確かめでは無い）。
- 公式 npm の `--prefix` の該当の source を読み、下に保存した。

### 確認できた事実

- 紐付け（読み戻し）: PR #133（OPEN、base `develop`、head `d34901d2df4011cff1142900fb1c100214068b93`）の `closingIssuesReferences` に #111（OPEN）が在る。Issue #111 の `closedByPullRequestsReferences` に #133（OPEN）が在る。#111 の `ConnectedEvent` は 2026-12-30T17:35:40Z、actor `tamamushi`、subject は PR #133。
- PR #133 の checks: `no checks reported on the 'feat/111-npm-use' branch`（17:34Z 頃の読取り）。review は読んでいない。
- 下の節の未決 2 について: `ce48f5e..1ea2e36` の commit は 2 件（`fdd0b9a`・`1ea2e36`）で、変わった file は `docs/handoff-106-npm-use-spec.md` だけ。`docs/specs/npm-credential-use.md` の差は無い。
- source の照合（`22ee95c` の時点の行）:
  - Token を書く所は `credential.ts` 126 行の利用者設定 file（`flag: 'wx'`、mode 0600、dir は `mkdtempSync` の後に 0700）だけ。npm へ渡す引数（135・136 行）は file と dir の path で、Token の値は入らない。ping 用（136 行）は空の設定 file を指す。
  - env: `isolatedEnv` が `NPM_TOKEN`・`NODE_AUTH_TOKEN` と、`npm_config_` の認証・設定 file・registry に当たる名前を除く。Token を env に足す所は無い。
  - registry: `npm.ts` 103 行で npmjs に固定。`--registry` が npmjs と違う時は 146-147 行で断り、npm を起動しない。`publishConfig.registry` が違う時は 114 行で `FailError`。scope 付きの名前には `--@scope:registry=<npmjs>` を足す。
  - log: `npm.ts` の `ctx.stderr.write` は 126 行（label・名前・版・registry）と 164 行（固定の文）の 2 か所で、Token・設定 file の path は書かない。npm の出力を結果に入れる所（82-83・172-173 行）は `redact` を通す。Token は 98 行で、検査より先に `addSecret` へ足す。`proc.ts` の `run` は argv・env を出力しない。
  - 一時の dir は `publishPackage` の `finally` と、`exit`・SIGINT・SIGTERM・SIGHUP で消す。
- 公式 npm の `--prefix` の証跡: npm 11.13.0、`@npmcli/config` 10.8.1、`lib/index.js` の sha256 は `938b85a17fde9f2355497fd4befc9bac45d406fb4afacd8af63322796697ff06`。
  - 696-701 行: `loadLocalPrefix` は `const cliPrefix = this.#get('prefix', 'cli')` が在れば `this.localPrefix = cliPrefix` として return する（cwd から上へ探さない）。
  - 682-689 行: `loadProjectConfig` は `resolve(this.localPrefix, '.npmrc')` を project の設定として読む。

### 合成試験の条件（下の節の実行の結果に対応。反復しない）

- 実の秘密・実の registry・network を使っていない。Token は `synthetic-` で始まる作った文字列。registry は閉じた localhost の port（`http://127.0.0.1:9/`）、`--dry-run`、`--fetch-retries 0`。
- npm は `env -i` で起動し、`PATH`・`HOME`（一時の dir）・`npm_config_cache`（一時の dir）・`npm_config_update_notifier=false` だけを渡した。`--userconfig`・`--globalconfig` は一時の file。作業の dir は `/tmp/sb111-*` で、実行の後に消した。
- 確かめた版は npm 11.13.0 の 1 つだけ。

### 残件・未検証（完了としていない）

- U1／U2 の判別の I/F が未決。今の葉は、stdin が pipe・socket・file の時を登録済みの経路として扱い（空・不正は断る）、`/dev/null`・端末の時は既存の未 bound の経路（host の npm の設定）として動く。登録済みの経路で stdin が `/dev/null`・端末になった時に、葉の側でそれを見分けて断る手段は入っていない（判別の I/F が決まってから）。
- #108 の固定 `fad1f83` の試験は 11 件中、成功 10・失敗 1 のまま（「stdin が無い」の case）。#108 の側の扱いは別の担当。
- Server（Rust）から stdin を渡す経路、sandbox の中、npm 11.13.0 以外の版、stdin が開いたままの空の pipe での実行は未検証。
- 上の source の照合のうち、log・argv に Token が出ない事を、この節の作業では実行で確かめていない（読取りだけ）。
- stdin の繋ぎと `--prefix` を確かめる専用の試験は、この branch に無い。
- 紐付けの取り消しの手段は確かめていない。
- PR #133 は merge していない。review・Actions は見ていない（checks は報告なし）。

### 報告

- Board・Sam への最終の報告は、この節の commit の push の後に送る。送信の結果は、この文書には書いていない（会話の記録に在る）。

### 再開の手順

1. `gh pr view 133 --repo agent-hand/superbash --json state,headRefOid,closingIssuesReferences` で状態を読む。
2. Board・Sam から U1／U2 の判別の I/F の判断が届いているかを `check_messages` で読む。届くまで code は変えない。
3. 判断が届いたら、`credential.ts` の `readCredentialInput` と `npm.ts` の `publishPackage` をそれに合わせ、下の節の「再開の手順」1・2 で確かめる。

## 2026-12-31 時点の状態（古い。実装の commit の時点。push・PR は下の「追記」）

### 実施した内容

- 前の担当の未 commit の変更（`credential.ts` の新規、`npm.ts`・`static.test.js`・dist の 2 件）を読み、そのまま引き継いだ。
- 足した物（この担当）:
  - `credential.ts` の `readCredentialInput`: stdin が pipe・socket・file の時だけ読む。`/dev/null`・端末の時は `undefined` を返す。
  - `npm.ts` の `publishPackage`: 呼ぶ側が `ctx.credentialInput` を渡していなければ `readCredentialInput()` で読む。前の担当の変更では、CLI から `ctx.credentialInput` へ繋ぐ所が無かった。
  - npm の起動の dir を現行と同じ package の dir（tarball はその dir）に戻し、隔離は `--prefix <一時の dir>` で行う形に変えた（前の担当の形は、npm を一時の dir で起動）。
- dist（`tools/npm/dist/cli.mjs`・`main.mjs`）は `npm run build` の直接の生成物。

### 確認できた事実（実行の結果）

- `packages/commands` の全体（#108 の試験 file を入れない状態）: 137 件中、成功 136 件・失敗 0 件・skip 1 件。
- #108 の試験（`fad1f83` の `tests/npm-credential-use.test.js` を一時に写して実行し、実行の後に消した）: 11 件中、成功 10 件・失敗 1 件。
  - 失敗の 1 件は「stdin の資格情報が無い・不正な時は、host の認証へ fallback せず、npm publish を起動しない（K-07・K-10）」。最初の case「stdin が無い」で、成功の終了 code を返して止まる。
  - その case の 1 行だけを外した写しでは 11 件とも成功（空・不正の case は通る）。これは固定 SHA の試験の結果では無い。
- npm の設定の優先の順（npm 11.13.0、`@npmcli/config` 10.8.1。合成の値、network なし、`npm config get`／`config ls`）:
  - cwd が package の dir かその子の時、project の `.npmrc` が `--userconfig` の値を上書きした（`overridden by project`）。
  - cwd が package の外の時、または `--prefix` を一時の dir に向けた時は、`--userconfig` の値が使われた。source では `loadLocalPrefix` が cli の `prefix` で先に return する。
  - 親の dir だけにある `.npmrc` は読まれなかった。
- `npm publish <絶対 path> --dry-run --prefix <一時の dir>`（registry は閉じた localhost の port、秘密なし）: dir でも tarball でも終了 code 0。project の `.npmrc` の `ignore-scripts=true` は効かなかった（`prepublishOnly` が走った）。一時の dir に file は足されなかった。

### 変更ファイル

- `packages/commands/src/npm/lib/credential.ts`（新規）
- `packages/commands/src/npm/lib/npm.ts`
- `packages/commands/tests/static.test.js`（承認済みの名指しの例外: 固定値の 2 行と、その dist の行だけ）
- `packages/commands/tools/npm/dist/cli.mjs`・`main.mjs`
- `docs/handoff-111-npm-use.md`（この文書。新規）

### 未決（Sam の判断が要る）

1. stdin が無い時の動き。仕様の中で期待が割れている。
   - 断る側: 3.9 の表（「stdin が無い」は `credential_invalid`、npm を起動しない）と K-10（「無い stdin: 起動しない」）。#108 の試験はこちら。
   - 保つ側: 3.7 の U-1 の残り（「決まるまで、#111 は既存の経路を消す・止める変更を入れない」）と 6.2 の末尾（`publish.test.js` の期待を変えない）。既存の npm の試験は stdin を渡さずに成功を期待する。
   - 今の実装は保つ側（stdin が `/dev/null`・端末なら現行の動き）。断る側へ寄せるなら `readCredentialInput` が `undefined` の時に `credential_invalid` で断るように変え、`publish.test.js` の npm の試験の期待も変える事になる。
2. PR #120 の head は、この時点で `1ea2e364ff74f7fd0b4f2faa86dd2c0aec798af2`。指示の固定は `ce48f5e`。実装は `ce48f5e` の仕様に合わせた。新しい head との差は読んでいない。

### 未実施・未検証

- 実の npm publish、実の秘密、実の registry、Actions（指示で行わない）。
- npm 11.13.0 以外の版での `--prefix` の隔離。
- sandbox の中（Rust の Server から stdin を渡す経路）での実行。Rust の側は `exec.rs` の `run_scoped_stdin`（stdin が無ければ `Stdio::null()`）を grep で見ただけ。
- stdin が開いたままの空の pipe の時（親が pipe を閉じない時）: `readCredentialInput` は EOF まで待つ。既存の試験は stdin を `ignore` で起動するので当たらない。実際の呼び方では確かめていない。
- この branch には、stdin の繋ぎと `--prefix` を確かめる専用の試験を足していない（確かめは #108 の試験の一時の写しと、上の合成の実行による）。
- `targetBinding` の宣言の付与、対象を指す実行引数（U-2）、他の registry の経路の扱い（U-1 の残り）、2FA、refresh は入れていない（独自に決めない範囲）。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/impl-111/packages/commands && npm ci && npm run build && node --test`
2. #108 の試験: `git show fad1f83:packages/commands/tests/npm-credential-use.test.js > tests/npm-credential-use.test.js && node --test tests/npm-credential-use.test.js; rm tests/npm-credential-use.test.js`（10 件成功・1 件失敗が今の状態）
3. 上の未決 1 が決まったら、`credential.ts` の `readCredentialInput` と `npm.ts` の `publishPackage` を合わせる。

### 追記

- 2026-12-31: 実装の commit `22ee95cb5325ede4727f2546d20dd52a3f267431` を `origin/feat/111-npm-use` へ push した（`git ls-remote` で同じ SHA を確かめた）。
- 2026-12-31: PR [#133](https://github.com/agent-hand/superbash/pull/133) を作成した（base `develop`、head `feat/111-npm-use`、作成の時点で OPEN、本文は `Refs #111`）。merge はしていない。review・CI の結果は見ていない。
- この追記は、その後の文書だけの commit で足した（PR #133 の head はこの commit に進む）。
- 2026-12-31: PR #133 の head が `8647a6591fc223f95bf41b92e32348ce7ed38bf3` の時点で、Sam（`sam`）と Board（`bantou-board`、instruction `bb-rrrhrp` への reply）へ、上の未決 1・2 の判断の依頼を agent-messenger で送った（どちらも送信は成功）。返事はまだ届いていない。この行は、その後の文書だけの commit で足した。
- （古い）次の手: 未決 1（stdin が無い時の動き）の判断を待つ。判断が届くまで、実装は「保つ側」のまま変えない。→ 判断は `bb-b313dj` で届いた。最新は上の節。
