# 引継ぎ: #46 GitHub App の登録（実装）

- worktree: `repo/impl-46`、branch: `feat/46-github-registration`、基点: `0ab2d5d`
- 仕様: `docs/specs/github-credential-registration.md`（#100）、`docs/specs/credential-interface.md`（#89）
- 状態: **未完了**（T1 の配線まで。push・PR はしていない。develop へは入れない）

## 2026-12-31 時点の最新状態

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
