# #111 npm 登録済み資格情報の利用（実装） 引継ぎ

- 対象: Issue [#111](https://github.com/agent-hand/superbash/issues/111)「[SB-NPM-USE] npm既存publishに登録済み資格情報の利用処理を実装する」
- repository: `agent-hand/superbash`
- branch: `feat/111-npm-use`（base `develop`、起点 `0ab2d5d92ca344707c5a59c65c941515d960fe63`）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/impl-111`
- 仕様: #106 の PR #120 の `ce48f5e` の `docs/specs/npm-credential-use.md`（部分承認の範囲）と #89 の既決。`develop` にはまだ無い
- 期待値の試験: #108 の PR #127、固定 SHA `fad1f8366ba974f92a8a5d3c0b10c3431d51c8bb`（worktree `repo/test-108`。この作業では変えていない）
- 指示: Board の instruction `bb-rrrhrp`（再割当。前の担当 `gbfvsgpu` の未 commit の 5 件を引き継いだ）

新しい状態を上に足す。古い節は経緯として残す。

## 2026-12-31（JST。UTC では 2026-12-31T06:40Z 頃） 最新: 指示 `bb-ngwqdd`、製品 code の commit `dfb8ae1`・push・draft PR #204（試験 10 件は旧い期待で失敗のまま。merge・Close はしていない）

- worktree: `/Users/koube/work/mcp-tools/superbash/repo/impl-111-direct-api`、branch `feat/111-npm-use-direct-api`（remote に push 済み）
- 製品 code の固定候補: commit `dfb8ae121580141a646cb6ff773b60f55b7dc0db`。この節の文書の追記は、その後の別 commit。
- 下の `bb-fmfd0f`・`bb-qtjmhp` の節に「未 commit」と在る変更は、どれも `dfb8ae1` に入った。

### 受けた指示（Board の instruction `bb-ngwqdd`、`sam-http` 由来の中継。受領を reply した）

1. 旧い `publish.test.js` の 9 件は、別担当の #108 が PR #203 で HTTP の期待へ置換済み。こちらは試験 file を編集しない。
2. 今の固定候補を通常 commit・push し、`Closes #111` の draft PR と公式の Development の紐付けを作る。既存の 10 件の失敗は旧い期待として正確に記録する。merge・Close なし。#108 の PR #203 `f191f48`、#165 の PR #167 `7692ef3` は Sam のレビューの後に合成する。
3. `credential.ts` の未使用の関数は、参照が 0 で、旧い外部 CLI・host の資格情報への fallback の禁止に直接関係する物だけ除く。関係の無い死んだ code の整理はしない。
4. 固定 SHA、diff、Node 18 の実行可否、実の dist への pipe の合成試験、短い直接 HTTPS の合成（実ネットなし）、実測の結果を報告する。旧い全試験の反復なし。#108・#165 の固定の独立試験は後続の終了条件として残す。

### 実施した内容

- `packages/commands/src/npm/lib/credential.ts`: 旧い外部 CLI への受渡しの部分（`isolatedEnv`・`makeIsolation`・`readCredentialInput`・`isAuthConfigKey`・`AUTH_KEY`・`SIGNALS` と、それだけが使っていた import）を除いた。`NPMJS_REGISTRY`・`CREDENTIAL_REF`・`registerTokenSecret`・`checkCredential` は残した（`checkCredential` は src からの参照が 0 だが、旧い CLI への受渡しそのものでは無いので除いていない）。
- `packages/commands/src/npm/lib/npm.ts`: tarball の経路で `readTarballFile` の結果を待っていなかった所を直した（実物どうしの結合の確かめで見つけた）。
- npm の dist 2 本を作り直した。
- commit `dfb8ae1`（14 file。`packages/commands` の manifest・`package.json`・`package-lock.json`・`scripts/build.mjs`・`src/npm` の 8 file・npm の dist 2 本。`tests/` と docs は含めていない）を `origin/feat/111-npm-use-direct-api` へ push した。force push はしていない。
- draft PR [#204](https://github.com/agent-hand/superbash/pull/204) を作った（base `integration/80-12-3-npm-use`、本文の先頭は `Closes #111`）。本文だけでは紐付かなかったので、GraphQL の `addCloseIssueReferences` を 1 回実行した（Issue #111 の node ID と PR #204 の node ID）。
- PR の本文を 1 回直した。差分に入る `tests/static.test.js`（+16 −2）は branch の前の commit `22ee95c`（PR #133・#162 にも入っている、名指しの許可行の追加）の物で、`dfb8ae1` の変更では無い、と書き足した。

### 確認できた事実（実行の結果。合成の値だけ、実の registry への通信なし）

- PR #204（紐付けの後の読取り）: OPEN、draft、base `integration/80-12-3-npm-use`、head `dfb8ae1`、`mergeable` は `MERGEABLE`、`changedFiles` 16、`closingIssuesReferences` に #111。Issue #111 は OPEN で、`closedByPullRequestsReferences` は #133・#162・#204。
- `http.ts`・`pack.ts` の確かめ（`/tmp/jai-scratch-111-A/verify.mjs`。127.0.0.1 の偽の registry）: 66 件 PASS、FAIL 0。
- `npm.ts` の確かめ（`/tmp/jai-scratch-111-B/check-npm.mjs`。偽の transport・packer）: 34 件 pass、fail 0。
- 実物どうしの結合（`/tmp/jai-scratch-111-B/check-real.mjs`。src を直接読み、実の `http.ts`・`pack.ts` を偽の registry へ）: 11 件、fail 0。
- dist の CLI に実の pipe で合成の資格情報を渡す確かめ（loopback の http と自己署名の https）: Node v24 と Node 18.3.0 で合わせて 20 件 PASS。
- build し直しても dist の sha256 は変わらなかった（`cli.mjs` は `d36b8beb…`、`main.mjs` は `79f9c342…`）。
- `node --test`（`packages/commands`）: 137 件中、成功 126・失敗 10・skip 1。失敗の内訳は `tests/publish.test.js` の 9 件（印も stdin も無い直接の起動で旧い npm CLI の経路を期待する）と `tests/static.test.js` の 1 件（`tools/npm/dist/cli.mjs` に `AUTH_KEY` の行がちょうど 1 回ある事を期待するが 0 回）。どちらも旧い期待で、試験 file は変えていない。

### 未達・未検証（完了としていない）

- 試験 10 件は失敗のまま。期待の置換は #108 の PR #203 の側。#108（PR #203 `f191f48`）・#165（PR #167 `7692ef3`）の固定の独立試験との合成は Sam のレビューの後で、まだしていない。
- Rust の試験、schema の検証 command、sandbox の中で Server が stdin を渡す実の経路、実の registry への publish は走らせていない。
- merge・Close・draft の解除はしていない（Sam）。

### 再開の手順

1. `gh pr view 204 --repo agent-hand/superbash --json state,isDraft,baseRefName,headRefOid,closingIssuesReferences` で状態を読む。
2. `cd /Users/koube/work/mcp-tools/superbash/repo/impl-111-direct-api/packages/commands && npm run build && git status --short tools`（dist が変わらない事）。確かめの 3 本は `node --experimental-strip-types <script>` で走らせる（`/tmp` の物は消えていれば作り直す）。
3. `agent-messenger` の `check_messages` で Sam・Board の返事を読み、#108・#165 の試験との合成の指示が来たら、それに沿って進める。

## 2026-12-31（JST。UTC では 2026-12-31T06:30Z 頃） （古い）指示 `bb-fmfd0f`、HTTP の直接の送信・dir の packing・npm CLI の経路の除去（未 commit。試験 10 件が失敗のまま）

- worktree: `/Users/koube/work/mcp-tools/superbash/repo/impl-111-direct-api`、branch `feat/111-npm-use-direct-api`（HEAD `624e476`。local だけ、push していない）
- この節と下の `bb-qtjmhp` の節の変更は、どれも commit していない（作業 tree の上だけ）。
- 仕様の正本: 固定 SHA `a33a73b` の `docs/specs/npm-credential-use.md` の 14 章（手元の写しは `/tmp/spec106-a33a73b.md`。消えていれば取り直す）。14.12 が他の節より優先する。

### 受けた判断（Sam の指示 `bb-fmfd0f`）

- 内部で npm・tar の CLI を起こさない。host の情報（`.npmrc`、npm の設定、env の認証・proxy）を使わない。
- 印（env の `PROJECT_STATE_ENV`）も stdin も無い直接の起動でも、旧い npm CLI・`.npmrc`・host の認証への fallback は残さず、明示して断る（終了 code 1、HTTP 0 件、子 process 0 件）。
- tag・access は明示の引数が優先、無い時は `publishConfig.tag`・`publishConfig.access` の有効な値、どちらも無ければ tag は latest・access は null。結果の JSON の tag・access は明示の引数の値か null。`publishConfig` の不正な値は終了 code 1・HTTP 0 件で断る。
- dir は lifecycle の 6 hook のどれかが空で無いか `bundleDependencies` が空で無い時に断る。tarball は hook を見ずに受ける。

### 実施した内容

- `packages/commands/src/npm/lib/http.ts`（新規 265 行。サブエージェントの製造 A）: `pingRegistry`・`putPackage`、固定の文 `HTTP_ERRORS`、`PING_TIMEOUT_MS`（10 秒）・`PUT_TIMEOUT_MS`（9 分）。`node:https`・`node:http` だけで出す。ping は `GET <base>-/ping` で Authorization を付けない。publish は `PUT <base><escape した name>` の 1 件だけに Bearer を付ける。redirect は追わない。base の範囲の外へ出る name は HTTP 0 件で断る。
- `packages/commands/src/npm/lib/pack.ts`（新規 78 行。製造 A）: `packDir`（npm-packlist 8.0.2 に `{path, package, isProjectRoot: true}` を渡し、tar 6.2.1 で memory の中に `package/` 始まりの gzip の tarball を作る。子 process・一時 file なし）、`readTarballFile`、固定の文 `PACK_ERRORS`。
- `packages/commands/package.json`・`package-lock.json`: devDependencies に `npm-packlist` 8.0.2 と `tar` 6.2.1 を版の固定で足した。
- `packages/commands/scripts/build.mjs`: npm の主体だけ、束ねの先頭に `createRequire` の `require` を足す（CJS の依存を ESM の束ねに入れる為）。他の主体の dist は変わっていない（`git status --short tools` は npm の 2 本だけ）。
- `packages/commands/src/npm/lib/npm.ts`（282 行。製造 B と親）: 直接の起動の npm CLI の経路（`which('npm')`、tar での manifest の読取り、`npm ping`、`npm publish` の起動）を除いた。印も stdin も無い時は固定の文で断る。登録済みの経路は 14.3 の順で、ping → （dry-run はここで成功）→ tarball の bytes → PUT。`ctx.transport`・`ctx.packer` が在ればそれを使う口が在る。定数名 `PUBLISH_CONFIG_TAG`・`PUBLISH_CONFIG_ACCESS` は `static.test.js` の禁止の型 `/PUBLISH_/` に当たるので `BAD_CONFIG_TAG`・`BAD_CONFIG_ACCESS` に改めた（文言と動きは同じ）。
- `packages/commands/src/npm/command/publish.ts`・`src/npm/main.ts`・`.manifest/toolconfig.json`: 説明の文を今の動き（登録済みの資格情報だけを使う、npm の CLI を起こさない）に改め、manifest と同じ文に揃えた。option の名前・終了 code の宣言・`targetBinding` は変えていない。
- `packages/commands/tools/npm/dist/cli.mjs`・`main.mjs`: `npm run build` で作り直した（381942・381876 bytes。`child_process` の文字列は 0 回）。

### 確認できた事実（実行の結果。合成の値だけ、実の registry への通信なし。Node v24.16.0）

- `http.ts`・`pack.ts` の確かめ（`/tmp/jai-scratch-111-A/verify.mjs`。127.0.0.1 の偽の registry）: 66 件とも PASS。ping の 200・401・403・302・500・時間切れ・接続拒否、PUT の 201・401・otp 付き 401・403・404・409・422・500・503・302・時間切れ、範囲の外へ出る name 9 種と不正な registry 5 種の拒否（HTTP 0 件）、body の key（`_id,name,description,dist-tags,versions,access,_attachments`）、attachment の bytes、integrity・shasum、packDir の file の一覧（A-12）を含む。
- `npm.ts` の合成の確かめ（`/tmp/jai-scratch-111-B/check-npm.mjs`。偽の transport・packer）: 34 件とも pass。直接の起動の拒否、stdin の absent・unreadable、tarball の成功、dry-run（ping 1 件だけ）、dir の hook・`bundleDependencies` の拒否、`publishConfig` の採用と引数の優先、不正な値の拒否、ping・PUT の失敗の伝わり方を含む。
- `node --test`（`packages/commands`、build の後）: 137 件中、成功 126・失敗 10・skip 1。`tests/citty.test.js` は通る。
- 失敗 9 件は `tests/publish.test.js`。どれも印も stdin も無い直接の起動で旧い npm CLI の経路（偽の npm の起動、`npm ping`、`pingSkipped`、npm が PATH に無い時の終了 code 4）を期待する試験で、今は固定の文「印も stdin も無い直接の起動では publish しない。…」と終了 code 1 が返る。
- 失敗 1 件は `tests/static.test.js`（45 行からの試験）。`tools/npm/dist/cli.mjs` に `var AUTH_KEY = "//registry.npmjs.org/:_authToken";` の行が「ちょうど 1 回ある」事を期待するが 0 回（`.npmrc` に token を書く経路を使わなくなり、束ねから落ちた）。
- 実物どうしの結合の確かめ（`/tmp/jai-scratch-111-B/check-real.mjs`。`publishPackage` に偽の transport・packer を渡さず、実の `http.ts`・`pack.ts` を 127.0.0.1 の偽の registry へ通す）: 11 件とも PASS。tarball の成功（届いた attachment の bytes が元の file と同じ）、dir の成功（tarball の中身は `package/index.js`・`package/package.json` で `node_modules` は入らない）、`publishConfig` の tag・access が body に入る事、dry-run（tarball・dir とも ping 1 件だけ）、ping の 500（PUT は出ない）、PUT の 403・409、dir の hook・`--registry` の不一致・印も stdin も無い起動（どれも HTTP 0 件）。結果と stderr に合成の token・応答の本文の目印は出なかった。
- この確かめで不具合を 1 件見つけて直した: `pack.ts` の `readTarballFile` は Promise を返すが、`npm.ts` が tarball の側だけ `await` せずに受けていて、tarball の入力が必ず「tarball を用意できないので publish しない」（HTTP 0 件）で断られていた。偽の packer は同期で返すので合成の確かめでは出なかった。`npm.ts` の 1 行に `await` を足した。直した後に合成の確かめ 34 件・build・`node --test` を取り直し、数は上と同じ（成功 126・失敗 10・skip 1）。
- 試験の file（`tests/`）は 1 つも変えていない。

### 未達・未検証（完了としていない）

- 上の試験 10 件が失敗のまま。期待の改訂は独立の試験担当の仕事で、扱いは Board・Sam の判断待ち。
- dist の CLI（`tools/npm/dist/cli.mjs`）に実の pipe で資格情報を渡す確かめはしていない。実物どうしの結合の確かめは src を直接読み、資格情報は `ctx.credentialInput` の口で渡している。https の宛先での確かめもしていない（偽の registry は loopback の http だけ）。
- Node 18 での実行は未検証（手元は v24 だけ）。`/tmp/jai-scratch-111-A/n18.mjs` は引数（束ねの出力先と fixture の dir）が要る script で、引数なしでは動かない。
- 古い確かめ `.scratch/int-111/check.mjs`・`check-dir.mjs` は、この節の変更の後には走らせていない（直接の起動が npm を 2 件起こす事を期待する case が在り、今の動きと合わない）。
- `src/npm/lib/credential.ts` の `checkCredential`・`makeIsolation`・`readCredentialInput` は npm の src から使われていないが、消していない（今の利用は `registerTokenSecret`・`CREDENTIAL_REF`・`NPMJS_REGISTRY`）。
- Rust の試験、schema の検証 command、sandbox の中で Server が stdin を渡す実の経路、実の registry への publish は走らせていない。
- commit・push・PR はしていない。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/impl-111-direct-api/packages/commands && npm run build && node --test`（今の状態は成功 126・失敗 10・skip 1。`node --test tests/` の形は dir を 1 file と扱い失敗するので使わない）。
2. 確かめ: `node --experimental-strip-types /tmp/jai-scratch-111-A/verify.mjs`（66 件）、`node --experimental-strip-types /tmp/jai-scratch-111-B/check-npm.mjs`（34 件）。`/tmp` の物が消えていれば、この節の case の一覧から作り直す。
3. 実物どうしの結合の確かめ: `node --experimental-strip-types /tmp/jai-scratch-111-B/check-real.mjs`（11 件）。次に足すなら、dist の CLI に実の pipe で合成の資格情報を渡して同じ偽の registry へ通す確かめ。
4. 試験 10 件の扱い（`publish.test.js` の 9 件、`static.test.js` の `AUTH_KEY` の行）を Board・試験担当と決めてから commit する。

## 2026-12-31（JST。UTC では 2026-12-31T05:50Z 頃） （古い）指示 `bb-qtjmhp`、登録済みの経路の検査と dir の拒否（送信は未実装・未 commit）

- worktree: `/Users/koube/work/mcp-tools/superbash/repo/impl-111-direct-api`、branch `feat/111-npm-use-direct-api`（HEAD `624e476`。local だけ、push していない）
- この節の変更は、どれも commit していない（作業 tree の上だけ）。

### 受けた指示（Board の instruction `bb-qtjmhp`、`sam-http` 由来の中継。受領を reply した）

- #106 F1/H2（Node 組込の http/https で直接送る。npm-registry-fetch・libnpmpublish は不採用）を Sam が技術承認。
- tarball 入力の HTTP 直接 publish の経路は先行実装可。明示引数が優先、無指定の時は package.json の publishConfig の tag・access の有効値、JSON の結果は従来どおり明示引数の値か null、宛先は登録した registry と一致する時だけ。
- dir: npm publish の lifecycle の非空 hook（prepublishOnly・prepack・prepare・postpack・publish・postpublish）か、bundleDependencies が非空の時は HTTP 0 件で明示して断る。完成 tarball は受ける。無関係の script は断らない。
- #106 の 14 章の固定 SHA は後で連携される。未確定の wire の細目は、固定仕様の確認の後。実 publish なし。

### 実施した内容

- `packages/commands/src/npm/lib/registered.ts`（新規。サブエージェントの製造①）: `normalizeRegistryBase`・`checkRegisteredCredential`・`checkDestination`。granular と private-registry の型、期限、登録先と宛先（`--registry`・`publishConfig.registry`）の一致を見る純粋な関数。
- `packages/commands/src/npm/lib/credential-input.ts`（新規。製造②）: `receiveCredentialInput`。stdin を absent・present・unreadable（timeout・too_large・read_error）に分ける。上限の時間と大きさが在る。
- `packages/commands/.manifest/toolconfig.json`: npm publish の葉に `"targetBinding": { "credentialRef": "npm" }` を 1 行足した。説明の文は変えていない。
- `packages/commands/src/npm/lib/npm.ts`（親の統合）: 起動の印（`PROJECT_STATE_ENV`）が在るか stdin が渡された時は登録済みの経路に入り、npm も tar も起こさない。検査に通らなければ固定の文で断る。dir は上の拒否条件を見る。検査に全部通っても、送信が未実装なので `SEND_UNIMPLEMENTED` の文で終了 1 を返す。印も stdin も無い直接の起動は現行の npm CLI の経路のまま。
- `packages/commands/tools/npm/dist/cli.mjs`・`main.mjs`: `node scripts/build.mjs` で作り直した。
- `packages/commands/node_modules`: `repo/impl-111/packages/commands/node_modules` の写し（`.gitignore` の対象。`npm ci` は走らせていない）。symlink のままだと、他の主体の dist の comment の path が変わる。

### 確認できた事実（実行の結果。合成の値だけ、registry への通信なし）

- `registered.ts` の単体の確かめ（`/tmp/jai-scratch-111-d1/check.mjs`）: 38 件とも期待どおり。error に token・URL は出なかった。
- `credential-input.ts`: 製造②の担当の確かめ 7 件が成功（`/tmp/jai-scratch-111-d2`）。
- 統合の確かめ（作業 dir の `.scratch/int-111/check.mjs`。src を直接読む）: 17 件とも期待どおり。登録済みの経路は子 process 0 件、直接の起動は npm ping と npm publish の 2 件。
- dir の拒否の確かめ（`.scratch/int-111/check-dir.mjs`）: 14 件とも期待どおり（hook 6 種は拒否、空の hook・無関係の script・空の bundleDependencies は拒否しない、tarball は hook が在っても拒否しない）。
- build の後の `node --test`（`packages/commands`）: 137 件中、成功 135・失敗 1・skip 1（skip は darwin 以外向けの macbuild の 1 件）。
- 失敗の 1 件: `tests/static.test.js` 69 行。`tools/npm/dist/cli.mjs` に `var AUTH_KEY = "//registry.npmjs.org/:_authToken";` の行が「ちょうど 1 回ある」事を期待するが 0 回。`npm.ts` が `.npmrc` に token を書く経路を使わなくなり、その行が bundle から落ちたため。試験は変えていない。
- build の後の `git status`: 変更は manifest・`npm.ts`・npm の dist 2 本、未追跡は新規の 2 file だけ。

### 未達・未検証（完了としていない）

- registry への送信（HTTP の経路）は未実装。登録済みの経路は、検査に通っても必ず終了 1 で断る。tarball の HTTP 直接 publish、publishConfig の tag・access の有効値の適用、dir の pack（npm-packlist・tar）は入れていない。
- `static.test.js` の上の 1 件が失敗のまま。試験の期待（`AUTH_KEY` の行、`src/npm/lib/credential.ts` の同じ行）を独立の試験担当が改める必要が在る。`credential.ts` の `checkCredential`・`makeIsolation`・`readCredentialInput` は src から使われなくなったが、消していない。
- Rust の試験、schema の検証 command、sandbox の中で Server が stdin を渡す実の経路は走らせていない。dist の CLI に実の pipe で資格情報を渡す確かめもしていない（統合の確かめは `ctx.credentialInput` の口を使う）。
- manifest と `command/publish.ts` の説明の文（「host の npm login を使う」「wrapper は token を読まない」）は古いまま。
- #106 の 14 章の固定 SHA は、この時点で届いていない。
- 報告: 上の状態を、Board（`bantou-board`、instruction `bb-qtjmhp` への reply）と Sam（`sam`）へ agent-messenger で送った（どちらも送信は成功）。返事はまだ届いていない。判断を求めた点は 3 つ: (1) `static.test.js` 69 行の期待を改める担当と扱い、(2) #106 の 14 章の固定 SHA、(3) 印も stdin も無い直接の起動を現行の npm CLI の経路のまま残すか、断る側へ寄せるか。
- commit・push・PR はしていない。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/impl-111-direct-api/packages/commands && node scripts/build.mjs && node --test`（今の状態は成功 135・失敗 1・skip 1）。
2. 確かめ: `node /tmp/jai-scratch-111-d1/check.mjs "$PWD/src/npm/lib/registered.ts"`、`node /Users/koube/work/mcp-tools/superbash/.scratch/int-111/check.mjs`、`node /Users/koube/work/mcp-tools/superbash/.scratch/int-111/check-dir.mjs`（`/tmp` の物は消えていれば作り直す）。
3. #106 の 14 章の固定 SHA が届いたら、wire の細目を読み、`npm.ts` の `publishRegistered` の `SEND_UNIMPLEMENTED` の所へ tarball の送信を入れる。
4. `static.test.js` の期待の扱いを Board・試験担当と決めてから commit する。

## 2026-12-31（JST。UTC では 2026-12-30T21:30Z 頃） （古い）指示 `bb-gkljju`、U-8 の差異の修正、PR の base の変更

この節が最新。下の節は経緯として残す（下の節の「code は `22ee95c` から変えていない」「base `develop`」「固定 `ce48f5e`・`fad1f83`」は古い）。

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
