# 引継ぎ: #49 npm の資格情報登録・Granular Token 発行フローの実装

## 2026-12-31 T1 の `register` 宣言を足す（Board 指示 `bb-k8x2zt`。最新）

状態: 要素 `npm` に仕様 4 章の `register` 宣言を足した。変更は `packages/commands/.manifest/toolconfig.json` の 1 file（15 行の追加、1 行の置換）と、この文書だけである。製品 code（`src/`）、dist、試験は変えていない。この節より下は、宣言を足す前（head `893b638`）の記録である。

- 指示: Board `bb-k8x2zt`（送り主 sam-http、2026-12-30T17:18Z）。T1 の登録の入口を今この branch に足し、#96 の固定 `fb19024` の schema で照合し、今の develop での不合格は統合の finish gate と明記する。
- 足した宣言: `available: true`、`credentialRef: "npm"`、`screen`（title `npmjs.com 接続`、`fields` は空）、`submit`（command `npm credential register`、`args.stdinJson: true`）。仕様 `docs/specs/npm-credential-registration.md` 4 章の JSON と key・値が同じである。初期画面に password・Token の欄は無い。manifest の中の `credentialRef` は 1 か所。

### 検証（2026-12-31、macOS、node v24.16.0、local。全て合成。実の registry・実認可は無い）

| 対象 | 結果 |
|---|---|
| 変更後の manifest の全体 対 #96 固定 `fb19024` の `toolconfig.schema.json`（repo の外の検査 script `.scratch/t49/validate.cjs`。自作で、ajv ではない） | 合格 |
| `npm.register` 対 `fb19024` の `#/definitions/register` | 合格 |
| `npm.register` 対 この branch の schema（`origin/develop` `0ab2d5d` と差分無し） | 不合格 1 件（`additional property credentialRef`） |
| `node --test tests/npm-register.test.js`（固定 `3a62f0a` の独立試験。試験の 3 file の blob は `3a62f0a` と同じ） | 21 件中 成功 21・失敗 0 |
| `packages/commands` 全体の `node --test` | 158 件中 成功 157・skip 1・失敗 0 |
| `node scripts/build.mjs` のやり直し | dist の差分無し |
| この branch の `packages/superbash` の `cargo test --no-fail-fast` | `gitea_scope_e2e` の 2 件が失敗。他の target は失敗 0 |
| `fb19024` の写し（config・schema・試験は `fb19024`、manifest・tools・`packages/commands/package.json` はこの worktree の変更後）の `cargo test --no-fail-fast` | 全 target 失敗 0（`gitea_scope_e2e` は 2 件中 2 成功） |
| 変更前 `893b638` の写しの `cargo test --no-fail-fast` | 全 target 失敗 0 |

- `gitea_scope_e2e` の 2 件の失敗の文言: `unknown field credentialRef, expected one of available, unavailable_reason, screen, submit`。この branch の `config.rs` の `RegisterDef`（`deny_unknown_fields`）が `credentialRef` を持たないためである。`fb19024` の `RegisterDef` は `credential_ref`（rename `credentialRef`）を持つ。
- #96 の branch `feat/96-credential-manager` の head は読んだ時点で `595853e`。`fb19024` はその祖先で、`fb19024..595853e` の間に `toolconfig.schema.json` と `packages/superbash/src/config.rs` の差分は無い。#96 は develop へ未 merge（PR #132 OPEN）。
- PR #131 に Actions の check は無い（`gh pr checks 131` は no checks reported）。

### 統合の finish gate（この branch 単独では満たせない）

- この branch は、#96（PR #132）が develop へ入るまで、schema の照合が不合格で、`gitea_scope_e2e` の 2 件が失敗する。#131 を #96 より先に develop へ入れると、manifest の読込みが失敗する。入れる順は #96 → #49。
- 入れた後に確かめる事: 統合後の tree で `cargo test`、`node --test`、schema の照合をやり直す。

### 未検証（成功として扱わない）

- 登録の入口から共通の CredentialManager への保存まで（`register_submit` → 葉 `npm credential register` → 保存）の通し。`fb19024` の写しで確かめたのは、変更後の manifest を読めて既存の試験が通る事までで、npm の登録を通す試験は走らせていない。
- N-2（発行の成功の応答の key）: 実の根拠は未確定のまま。fixture `res.issueOk` は変えていない。実機は未達。
- 実の registry への要求、実の認可・発行・2FA、実 publish、Linux での実行。
- `register.ts` 5 行目の comment（npm CLI 12.2.3・npm-profile 13.0.2・npm-registry-fetch 20.0.1）は前の担当の照合の記録で、今の担当は 12.2.3 を読んでいない。今の担当が読んだのは、手元の npm 11.13.0 の同梱物（npm-profile 12.0.1、npm-registry-fetch 19.1.1）で、OTP が header `npm-otp` である事と、`token create` の body に otp の key が無い事である。comment は変えていない。

### 提出と外部の変更（2026-12-30T17:30Z ごろ）

- manifest の `register` 宣言の commit は `42e886d5af074bd6e5c506d109b61a5cca9c7ca5`（`893b638..42e886d` を通常の push。force push はしていない）。これより後の commit は、この文書の追記だけである。
- PR #131 の本文を更新した（入れる順 #96 → #49、照合の表、未検証の項目）。読み戻しで state OPEN、`closingIssuesReferences` に #49。
- Issue #49 の本文のチェックを付けた: T1・T2・T3・T5、E1・E2・E3・E5 の 8 件。T4・E4 は付けていない（共通管理への保存までの通しが未検証のため）。本文の末尾に「チェックの根拠」の節を足した。読み戻しで 8 件の `[x]` と 2 件の `[ ]` を確かめた。Issue は OPEN のまま。
- T1/E1 のチェックは、#96 固定 `fb19024` の schema・config での合成の照合に基づく。今の develop 単独では不合格である（上の finish gate）。
- 変更前の Issue 本文は repo の外の `.scratch/t49/issue49-body-before.md` に在る（戻す時は `gh issue edit 49 --body-file` に渡す）。PR の本文は `.scratch/t49/pr-body-2.md`。
- Board（`bb-k8x2zt` の reply）と Sam への報告は、この追記の push の後に送る。送信の結果は、この文書に記録していない。
- していない事: PR #131 の merge、Issue #49 の close、`src/`・dist・試験の変更、`register.ts` の comment の変更、Actions の実行。

### 再開の手順（この節が最新。下の節の手順 3 は実施済み）

1. `check_messages` と `gh pr view 131 --repo agent-hand/superbash` で、新しい指示と PR の状態を読む。
2. #96（PR #132）が develop へ入ったら、この branch へ develop を取込み（または統合の担当が行う）、`cd packages/superbash && cargo test --no-fail-fast` と `cd packages/commands && node --test` を走らせる。
3. 登録の入口から保存までの通しと N-2 は、指示を受けてから確かめる。実装者は承認済みの独立試験を変えない。
4. merge と Issue の close は Sam が行う。この担当はしない。

## 2026-12-31 再割当の後、保全 worktree を引継ぎ、検証して PR を提出する（宣言を足す前の記録）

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
