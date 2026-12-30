# 引継ぎ: #49 npm の資格情報登録・Granular Token 発行フローの実装

## 2026-12-31 再割当の後、保全 worktree を引継ぎ、検証して PR を提出する（最新）

状態: 実装（`edb6b8c`）は前の担当（peer `c33zffho`。撤収済み）が commit 済み。今の担当（peer 名 `SB-49-npm-registration`）は、Board の指示 `bb-jh3ltd`（送り主 sam-http）で引継ぎ、製品 code と試験は変えていない。この節の作業で足したのは、この文書だけである。Issue #49 は OPEN。T1 の manifest の `register` 宣言は未実装（下の「残作業」）。

- 対象: Issue #49、worktree `repo/impl-49`、branch `feat/49-npm-registration`（base `develop` `0ab2d5d`）。
- 引継ぎの時の状態: HEAD `71a357060279233667dd72c255c32eb76acc48e3`、`origin/develop` より ahead 3（`3a62f0a` #104 の試験、`edb6b8c` #49 の実装、`71a3570` 固定 SHA の取込）、作業ツリーは clean、remote に branch は無かった（`git ls-remote --heads origin 'feat/49*'` が空）。
- 仕様: `docs/specs/npm-credential-registration.md` @ `3d8500a`（`git diff --stat 3d8500a HEAD` でこの file の差分は無い）。共通 I/F は #89 の `docs/specs/credential-interface.md`。
- 独立試験: PR #125 の固定 SHA `3a62f0a2eb02f5c069d824e4563f251fe2615b78`。試験の 3 file（`tests/npm-register.test.js`、`tests/helpers/npm-register.js`、`tests/helpers/npm-register-guard.mjs`）は、`git diff --stat 3a62f0a HEAD` で差分が無い。

### 変更 file（`edb6b8c`。前の担当の commit）

- `packages/commands/src/npm/lib/register.ts`（入口 `credentialRegister(values, ctx, deps)`）、`packages/commands/src/npm/lib/registry.ts`（接続先の定数と `officialUrl`）。
- `packages/commands/.manifest/toolconfig.json`: 葉 `npm credential register` の宣言（`credential` → `register`）。要素 `npm` の `register`（登録画面）の宣言は足していない。
- `packages/commands/tests/static.test.js`: 接続先の定数の例外を `src/npm/lib/registry.ts` と `tools/npm/dist/cli.mjs`・`main.mjs` の 3 file に限って足した。`exitcodes.test.js`・`publish.test.js`・`spec.test.js` は葉の名前の一覧に 1 行を足した。
- `tools/npm/dist/`（build の生成物）。
- この節で足した file: `docs/handoff-49-npm-registration.md` だけ。

### 検証（2026-12-31、macOS、node v24.16.0、local。全て合成の fetch）

- `cd packages/commands && node --test tests/npm-register.test.js`: 21 件中 成功 21・失敗 0（N-T01〜N-T19、5.5、N-T18 の CLI の葉）。
- `cd packages/commands && node --test`（全体）: 158 件中 成功 157・skip 1・失敗 0。
- `node scripts/build.mjs` のやり直しの後、`git status --short` と `git diff --stat` は空（dist は build の前と同じ）。

### 公式 source の読取り（手元の npm 11.13.0 の同梱物。実の registry への要求はしていない）

- 同梱の版: npm-profile 12.0.1、npm-registry-fetch 19.1.1。
- OTP: `npm-registry-fetch/lib/index.js` 243〜245 行で `headers['npm-otp'] = opts.otp`。`lib/utils/auth.js` の `otplease` は、`EOTP` で `err.body.authUrl`・`doneUrl` がある時に `webAuthOpener` の結果の `token` を `otp` として `fn({ ...opts, otp })` を呼び直す。`lib/commands/token.js` の `create` の body（`tokenData`）に otp の key は無い。実装は header `npm-otp` で送り、body に入れていない（N-T14 が確かめる）。
- EOTP の判定: `npm-registry-fetch/lib/check-response.js` 75〜101 行（401 で `www-authenticate` に `otp`、または header が無く body が `/one-time pass/` に合う）。
- login: `npm-profile/lib/index.js` の `webAuth` は `POST /-/v1/login`、`webAuthCheckLogin` は 200 で `token` が要り、202 は `retry-after`（秒）、他は失敗。
- 発行: `token.js` の `create` は `POST /-/npm/v1/tokens`、常に送る key は `name`・`password`、条件付きで `packages`・`scopes`・`packages_and_scopes_permission`・`expires`（`parseInt`）など。
- `register.ts` 5 行目の comment は npm CLI 12.2.3・npm-profile 13.0.2・npm-registry-fetch 20.0.1 と書いている（前の担当の記載）。今の担当は 12.2.3 の source を読み直していない。読んだのは上の 11.13.0 の同梱物である。comment は変えていない。
- N-2（発行の成功の応答の key）: `token.js` の `create` が応答から読む key は `key`・`updated`（消す）、`token`、`cidr_whitelist`、`expires` だけで、応答の `packages`・`scopes`・`packages_and_scopes_permission` の有無は、この source からは分からない。公式の根拠が無いので、fixture `res.issueOk` は変えていない。

### 未実施・未確認

- 実の npm registry への要求、実の認可・発行・2FA、実 publish、Actions（どれもしていない）。
- 発行の成功の応答の実物の形（N-2）。実物が対象・権限の key を返さない時、今の実装は `issue_mismatch`（未登録）にする。
- Server 側（#96 ほか）との結合。`packages/superbash/src` に `credentialRef`・`RegistrationRequest`・`registrationId` の語は grep で見つからなかった。
- Linux での実行、整形・lint（`packages/commands` に入口が無い）。

### 残作業・阻害要因

- T1 の manifest の `register` 宣言（仕様 4 章。`credentialRef: npm` を含む）は未実装。`toolconfig.schema.json` の `register` は `additionalProperties: false` で `credentialRef` の key を持たず、今の server の `register_submit` は RegistrationRequest を送らない。Board の指示 `bb-jh3ltd` のとおり、#96 の schema との接合を finish gate に残した。
- Issue #49 の本文の T/E のチェックは付けていない（T1 が上の理由で未完のため。扱いは Sam の判断を仰ぐ）。
- PR: #131（https://github.com/agent-hand/superbash/pull/131 、base `develop`、OPEN）。作成の時の head は `0a5eef8ea30c13ea0ef129c9b7af21af4f4b15f0` で、これより後の commit はこの文書の追記だけである。branch `feat/49-npm-registration` は新規に push した（force push はしていない）。PR の本文は `.scratch/t49/pr-body.md`（repo の外）。
- Development: 作成の直後は `closingIssuesReferences` が空だったので、GraphQL の `addCloseIssueReferences`（`issueId`、`pullRequestIds`）で #49 と PR #131 を紐付け、両側を読み戻した（PR 側 `closingIssuesReferences` に #49、Issue 側 `closedByPullRequestsReferences`（`userLinkedOnly:true`）に #131 OPEN develop）。
- Board（`bb-jh3ltd` の reply）と Sam への報告は、この追記の push の後に送る。送信の結果は、この文書に記録していない。
- していない事: PR #131 の merge、Issue #49 の close、Issue #49 の本文の編集、製品 code・試験の変更、Actions の実行。

### 再開の手順

1. `check_messages` と `gh pr list --repo agent-hand/superbash --head feat/49-npm-registration --state all` で、新しい指示と PR の状態を読む。
2. `cd repo/impl-49/packages/commands && node --test tests/npm-register.test.js` で 21 件を確かめる。
3. #96 の schema が `register.credentialRef` を受けるようになったら、要素 `npm` に仕様 4 章の `register` を足し、`spec.test.js` と全体の試験を通す。
4. N-2 の実証が出たら、#104 の担当の手順（`docs/handoff-104-npm-registration-tests.md` の再開の手順 2）で fixture の 1 か所だけを直す。実装者は承認済みの試験を変えない。
5. merge と Issue の close は、指示を受けてから行う。
