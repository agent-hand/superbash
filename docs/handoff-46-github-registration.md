# 引継ぎ: #46 GitHub App の登録（実装）

- worktree: `repo/impl-46`、branch: `feat/46-github-registration`、基点: `0ab2d5d`
- 仕様: `docs/specs/github-credential-registration.md`（#100）、`docs/specs/credential-interface.md`（#89）
- 状態: **未完了**（T1 の配線まで。push・PR はしていない。develop へは入れない）

## 最新状態（2026-12-31、#103 の登録試験に接点を合わせた後）

下の「旧」の節より新しい。食い違う所はこの節が正しい。

### 実施内容

- `src/github/lib/register.ts`: `createGithubRegistration({ resolveAppConfig, endpoints, now, fetch, addSecret })` を export し、`beginRegistration(input, start)` と `completeRegistration({ op, event, context, start })` を返す形にした。#103 の helper（`tests/helpers/github-register.js`）が期待する接点。
- `src/github/lib/registration.ts`:
  - App の設定の key を camelCase（`slug`・`clientId`・`clientSecret`・`callbackUrl`・`setupUrl`・`apiVersion`・`permissions`）にした。
  - GitHub の宛先は設定から外し、`endpoints: { web, api }` で受ける。`endpoints` が無い時は `app_config_missing`。URL の定数はまだ置いていない。
  - `isRegistrationRequest` を厳しくした。`begin` は `input` と `context` が object、`resume` は `event.type` が文字列で `context` の key がある事。満たさない stdin は終了 2 で stdout は空。
  - `repository_selection` が `all` の時も、順 4・5 の照合で repository の照会（`per_page=1`）を 1 回行う。一覧は持たない。
- `tools/github/dist/{cli,main}.mjs` を build し直した。

### Board の指示（`bb-xjcrcb`、sam-http 由来、2026-12-30T16:50Z。受領は返信済み）

- #46 は既存の cmux 枠で続行する。新規セッションは作らない。
- #103 の旧担当の作業 tree は保全され、後継担当へ Board が引き継ぐ（葉の一覧の期待値 4 件と狭い static 例外の指示は伝達済みとの事）。#47 の schema 側も後継が既存 worktree で続行する。
- App の設定の本番の配備口は未合意。typed resolver・合成 fixture の固定 URL・既存の合成範囲を先に確定し、未決事項は別の finish gate として残す。
- 独立試験の書換え・再実行待ちで止まらず、今の製品コードを branch に固定して PR を出す。

### 検証の結果

- #103 の登録試験（`test-103` の未追跡の `tests/github-register-cli.test.js`・`tests/github-register.test.js`・`tests/helpers/github-register.js`）を、この worktree の `tests/` へ一時的に写して実行: **45 件中 45 成功**。実行の後に写しを除いた（この branch には入れていない。試験の内容は変えていない）。#103 の側は未追跡で、後で変わり得る。
- `packages/commands` の `node --test`（この branch の試験だけ）: 137 件中 132 成功・4 失敗・1 skip。失敗は下の「旧」の節と同じ 4 件（葉の一覧の期待値）。
- repo の外の煙試験 `.scratch/impl46/smoke.cjs` は古い key（`client_id`・`web_origin` など）で書いた物。今の実装での結果: 終了コード 1、出力の末尾「total 29 ok 7 NG 22」。直していない。

### 未実施・未検証（この時点）

- 葉の本番の経路は `endpoints` を渡していないので、App の設定が有っても `app_config_missing` になる。公式の GitHub の URL を固定 URL として置く変更は未実施（`tests/static.test.js` の例外の範囲に掛かる）。
- App の設定の本番の resolver（配備口は未合意。別の finish gate）。未実施。
- Rust の server での manifest の読込み。`register.credentialRef` の受け側は `impl-96`・`impl-47` の worktree に在る事を確かめたが、合流はしておらず、読込み試験も Rust の試験も実行していない。
- 葉の一覧の期待値 4 件（#103 の側の追加差分）。未解消。
- push と PR。この節を書いた時点では未実施。
- 実際の GitHub との通信・認可・WebView の実証、T4 の server 結合。未実施。

### 再開の手順

1. `cd repo/impl-46/packages/commands && npm ci && npm run build && node --test` で 132・4・1 を再現する。
2. `repo/test-103/packages/commands/tests/` の `github-register-cli.test.js`・`github-register.test.js`・`helpers/github-register.js` を `tests/` へ一時的に写し、`node --test tests/github-register-cli.test.js tests/github-register.test.js` で 45 成功を再現して、写しを除く。
3. `git log --oneline -3` と `git status` で commit の状態を確かめ、branch の push と PR の有無を確かめる。無ければ Board の指示 `bb-xjcrcb` に従って出す。
4. agent-messenger の `check_messages` で Board の続報を確かめる。
5. 以降は下の「旧」の節の再開の手順 3〜5 と同じ。

## 旧: T1 の配線の時点（commit 9b7c86b）の状態

### 実施内容

- `src/github/lib/registration.ts`（新規）: 登録処理の本体。個別仕様 5.3 の step の列と 6.1 の credential。App の設定は typed resolver（`Deps.resolveAppConfig`）で外から受ける。GitHub の宛先は、現在は resolver の `web_origin`・`api_origin` から受ける形。
- `src/github/lib/register.ts`、`src/github/command/credential/{index,register}.ts`（新規）、`src/github/main.ts`（`credential` 群を追加）: 登録葉 `github credential register`。stdin の 1 行の JSON（`RegistrationRequest`）を受け、stdout へ 1 行の JSON（`RegistrationStep`）を返す。`runLeaf` は使わない（`credentials` を伏せずに 1 行で出すため）。
- `.manifest/toolconfig.json`: `github.register`（`available: true`、`credentialRef: github`、title「GitHub App 接続」、`fields: []`、`submit.command: github credential register`）と、`credential` 群・葉 `register` を追加。
- `tools/github/dist/{cli,main}.mjs`: `npm run build` の生成物。

### Board の判断（`bb-r3s2wz`、sam-http 由来、2026-12-30T16:40Z。受領は返信済み）

1. 独立試験（#103）は実装担当が書き換えない。葉の一覧の期待値は #103 の追加差分だけで調整する。
2. manifest は隔離 branch で #100 の仕様どおりに実装する。#47 の schema 側の完成と合流の後に読込み試験をする。develop へ壊れた状態で入れない。
3. typed resolver と合成 fixture で実装する。本番値の置き場・env・stdin の追加は未確定で、独断で足さない。公式の GitHub の URL は provider 固有の固定 URL として必要な箇所だけ。static ルールの例外は該当 source と dist の狭い範囲に限り、#103 と調整する。試験の回避は禁止。setup の state 無しは拒否。実証は finish gate。

### 検証の結果

- 作業前の基準（`packages/commands` で `npm ci` → `npm run build` → `node --test`）: 137 件中 136 成功・1 skip・失敗 0。
- 変更後の `node --test`: 137 件中 **132 成功・4 失敗・1 skip**。失敗 4 件は、葉の一覧を固定した期待値に `github credential register` が無いことによる。
  - `tests/exitcodes.test.js`「表は全部の葉を覆う」
  - `tests/exitcodes.test.js`「終了 code の説明に挙がる道具は…」（`TOOLS_OF` にこの葉が無く、53 行目で TypeError）
  - `tests/publish.test.js:72`「manifest の木: …葉は 6 つ…」
  - 「toolconfig.json の tools と、入れ子の commands の木」
  - これらは判断 1 により #103 の側の追加差分で調整する。この branch では書き換えていない。
- `tests/static.test.js`・`tests/citty.test.js`・`tests/module.test.js`: 14 件成功。
- build 後の `tools/github/dist/cli.mjs credential register` の起動: 設定なしの `begin` は `{"kind":"failed","reason":"app_config_missing"}` で終了 0。要求の形で無い stdin と空の stdin は終了 2 で stdout は空。
- 登録処理の煙試験（合成 fixture、repo の外の `.scratch/impl46/smoke.cjs`）: 29 件成功。承認済みの試験ではなく、repo には入れていない。

### 未実施・未検証

- Rust の server での manifest の読込み。`register.credentialRef` は、現行の `toolconfig.schema.json`（`additionalProperties: false`）と `config.rs`（`deny_unknown_fields`）が受け付けない見込み。受け側は #47 子 B の担当。この branch では読込み試験も Rust の試験も実行していない。
- 公式の GitHub の URL を固定 URL にする変更。現在の resolver の origin から受ける形は判断 3 と合っていない。`tests/static.test.js` の例外を #103 と調整した後に行う。
- App の設定の本番の resolver。葉は現在、設定を得られず `app_config_missing` を返す（置き場は未確定）。
- #103 の GitHub の登録の試験。この引継ぎの時点で `test-103` に無かったので、実行していない。
- 実際の GitHub との通信・認可・WebView の実証（finish gate）。
- T4（結果を共通の CredentialManager へ渡す）の server 側との結合、T5（#103 の試験の完走・PR）。

### 残作業・阻害要因

- #103 の側: 葉の一覧の期待値 4 件の追加差分、static ルールの例外の範囲、GitHub の登録の試験。
- #47 子 B: `register.credentialRef` を受ける schema と `config.rs`。
- App の設定の置き場の決定（Board・Sam の判断）。

### 再開の手順

1. `cd repo/impl-46/packages/commands && npm ci && npm run build && node --test` で上の結果（132・4・1）を再現する。
2. agent-messenger の `check_messages` で Board の続報を確かめる。
3. #103 の追加差分が入ったら取り込み、失敗 4 件が消える事を確かめる。
4. static の例外が決まったら、`src/github/lib/registration.ts` の宛先を固定 URL にし、resolver から origin を外す。
5. #47 の schema 側と合流し、server での読込み試験をする。通るまで develop へ入れない。
