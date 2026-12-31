# npm 個別資格情報登録と Granular Token 発行 詳細仕様書

> **改訂案（2026-12-31、未承認）**: 12 章に、区分 Private Registry の登録の経路の比較を足した（Board の指示 `bb-d7lctt`・`bb-rossry`・`bb-3sfbb5`、送り主 sam-http）。Sam のレビューを受けていない。1〜11 章の本文は変えていない。食い違う所の扱いは 12.7 に示す。

> **優先（2026-12-31、#145）**: 資格情報の管理キーは、[ADR 0001](../adr/0001-credential-connection-source-key.md) と [credential-key.md](./credential-key.md) を優先する。この文書に次の記述が在る場合、それは決定の前の履歴であり、現行の契約ではない。(1) 保存キーに対象の軸を足す記述（`targetKey`、`targetBinding` の `targetArg` による保存先の選択、`(scopeId, credentialRef, targetKey)` の 3 軸）。(2) header が無い時に MCP セッション単位の scope（`session:<MCP セッション ID>`）へ fallback する記述。該当する行は credential-key.md の 4.1 節の一覧に在る。この注記の他に、この文書の本文は変えていない。

- 対象 Issue: [#101](https://github.com/agent-hand/superbash/issues/101)（#80 項目 9。npm 個別側の登録・取得・利用の詳細仕様書だけ）
- 状態: 第 1 版。Sam が `7ff2877` の本文をレビューし、登録の begin・poll・login → 対象と権限の選択 → 再認証 → GAT の発行・2FA の再送と、typed credential の、合成での実装の範囲を承認した（Board の指示 `bb-4v8ejq`、送り主 sam-http）。同じ指示の決定（N-2〜N-10、N-14、N-15）を 9 章と本文へ 1 回だけ反映した。反映の後の本文は、Sam のレビューを受けていない。
- 基準の図: [`docs/specs/credential-sequence.md` @ `b4774e9`](https://github.com/agent-hand/superbash/blob/b4774e9dd9570b8abba5487bb8fb1e037231706b/docs/specs/credential-sequence.md)（6 章 npm。Sam が作成。この文書では変更しない）
- 共通 I/F: #89 `docs/specs/credential-interface.md` 第 12 版 `41a857d8b74583b1d1c8021ad7c963fcd636695f`（PR #94。その版の冒頭に、契約は Sam の技術レビューで承認されたとある）。作成者が章を通して読んだのは第 11 版 `20dcab4` の 5 章・8〜10 章で、第 12 版は `20dcab4` との差分のうち npm・password・`targetBinding`・P-12・P-31 に関わる行を読んだ。 #88 第 8 版と #89 第 12 版は `develop` `585d29a` に統合された（Board の指示 `bb-4v8ejq` による）。
- 範囲: 登録の仕様だけ（Board の指示 `bb-ij1zsf`）。通常のコマンドでの利用（既存の publish との接合）は [#106](https://github.com/agent-hand/superbash/issues/106) の対象である。この文書は、登録と利用の接点（credential の型・対象キー・期限）と、#106 へ引き継ぐ根拠（7.3）だけを書く。
- 現行の code の基点: `origin/develop` `fcd3e4b3dbff30f0f503f4e1c8adb74036e814fb`
- 実装は #49 の対象で、この文書の対象外である。この作業では、npm への実ログイン・実 Token 発行・実 publish・製品 code の変更・試験 code の追加を行っていない。

## 0. 記述の区分

| 印 | 意味 |
|---|---|
| 【現行】 | 基点の code を読んで確かめた事 |
| 【公式】 | npm の公式の source・文書・発表に書かれている事（2.2 の照合による。実動は確かめていない） |
| 【設計案】 | 基準の図（`b4774e9`）と #89 の確定に書かれている事 |
| 【提案】 | 図・#89 が決めていない点について、この文書が出す案（未承認） |
| 【未確定】 | 根拠が足りず、この文書が決めない事（9 章に番号を付ける） |

印の無い文は説明である。

## 1. 対象範囲

### 1.1 対象

- npmjs.com の公式 registry（`https://registry.npmjs.org/`）に対する、資格情報の登録（Web ログイン → 対象・権限・期限の選択 → password の再入力 → Granular Access Token の発行 → 2FA からの復帰）。
- 登録コマンド `npm credential register` が、#89 の `RegistrationRequest`・`RegistrationStep` で受け渡す値。
- 発行した資格情報の型・対象キー・期限（refresh の有無）と、登録の時に要る権限。
- 試験条件（合成の registry だけを使う）。

### 1.2 対象外

- 共通側（Server・共通 App・Host・CredentialManager）の I/F そのもの（#89・#88）。
- npmjs.com 以外の registry。現行の `npm publish` の、他の registry への実行仕様は変えない（図 6.1）。
- staged publish・stage-only Token・Trusted Publishing・CI からの publish（図 6.4「公開運用の制約」。追加しない）。
- 2FA の省略・迂回（`bypass_2fa`）、Token の手入力、password の永続保存、新しい認証 server。
- 通常のコマンドでの利用（登録した資格情報を使う publish。#106）。
- 製品の実装（#49）、試験 code、GitHub Actions。

## 2. 根拠

### 2.1 図と #89

- 図 6.1〜6.4（`b4774e9`）。6.4 は、2026-12-31 00:38 の Sam の技術判断（既存の共通登録画面の password 欄と登録専用の `register_submit` を採用し、別の秘密入力サービスを新設しない）を含む。
- #89 の 5 章（型は 5.4）と、10 章の【確定】（P-2・P-11・P-12・P-13・P-21・P-22・P-23・P-27・P-31、U-10）。確定の出所は #89 の 10 章の記載である。第 12 版（`41a857d`）で、P-12 の `targetBinding` の形と、P-31 の再送の間の保持が確定した。

### 2.2 公式の source・文書の照合（2026-12-31。T1）

照合は、読取り専用のサブエージェントが公開ページから行った。親（この文書の作成者）は、原文を取り直していない。行番号は照合の報告のままである。実際の registry への要求は 1 つも送っていない。

| 番号 | 出所 | 【公式】書かれている事 |
|---|---|---|
| O-1 | npm CLI `12.2.3`（registry の `gitHead` `7aa36da5c867b71fc7ea905f0392fc872f769cc6`）[`lib/commands/token.js`](https://github.com/npm/cli/blob/7aa36da5c867b71fc7ea905f0392fc872f769cc6/lib/commands/token.js) | `token create` は `POST /-/npm/v1/tokens`（242〜245 行）。常に送る key は `name`・`password`（198〜201 行）。条件付きで送る key は `description`・`packages`・`packages_all`・`scopes`・`orgs`・`packages_and_scopes_permission`・`orgs_permission`・`expires`・`cidr_whitelist`・`bypass_2fa`（203〜237 行）。`password` が無ければ入力を求める（193〜196 行） |
| O-2 | 同 [`lib/utils/auth.js`](https://github.com/npm/cli/blob/7aa36da5c867b71fc7ea905f0392fc872f769cc6/lib/utils/auth.js) | `EOTP` で `err.body.authUrl`・`err.body.doneUrl` がある時、Web 認証の結果の `token` を `otp` として同じ操作をやり直す（15〜22 行）。無い時は OTP の入力を求める（25〜28 行） |
| O-3 | npm-profile `13.0.2`（`gitHead` `8588838d5d293a7e94c3b0a73a70285d57c4947d`）[`lib/index.js`](https://github.com/npm/npm-profile/blob/8588838d5d293a7e94c3b0a73a70285d57c4947d/lib/index.js) | `POST /-/v1/login` の応答から `loginUrl`・`doneUrl` を取り、どちらも http(s) の URL で無ければ失敗（63〜72 行）。`doneUrl` への GET が 200 なら `token` が要り、202 なら `retry-after`（秒）が 0 より大きい時に待って繰り返し、他は失敗（118〜136 行） |
| O-4 | npm docs [creating-and-viewing-access-tokens](https://docs.npmjs.com/creating-and-viewing-access-tokens/)、[about-access-tokens](https://docs.npmjs.com/about-access-tokens/)（表示の最終編集 2026-09-10） | package・scope の権限の表示は `No access`・`Read-only`・`Read and write (publish and stage)`・`Read and write (stage only)`。特定の選択は最大 50。organization の権限は、組織の設定・team・user の管理で、package の publish の権限を与えない。Bypass 2FA は既定で false。期限は少なくとも 1 日先 |
| O-5 | npm docs [requiring-2fa-for-package-publishing…](https://docs.npmjs.com/requiring-2fa-for-package-publishing-and-settings-modification/)（2026-08-03） | package の publish の既定は「2FA、または bypass 2FA 付きの granular token」。`Require two-factor authentication and disallow tokens` の設定では、token で publish できない |
| O-6 | GitHub Changelog [2025-12-09](https://github.blog/changelog/2025-12-09-npm-classic-tokens-revoked-session-based-auth-and-cli-token-management-now-available/) | “when you use npm login you’ll receive a two-hour session token … These sessions automatically expire after two hours”。session token は token の一覧に出ない。granular token は `npm token create` か Web で作る。“write tokens limited to 90 days maximum” |
| O-7 | GitHub Changelog [2026-12-14](https://github.blog/changelog/2026-12-14-npm-ending-bypass-2fa-direct-publishing-feb-28-2027-whats-next-ga/) | “npm is targeting February 28, 2027, to end direct publishing with granular access tokens (GATs) that bypass two-factor authentication (2FA). … npm will automatically expire all bypass-2FA GATs with direct-publishing access.”。“Direct publishing with 2FA remains available” |

照合で一致しなかった点・確かめられなかった点（どれも 9 章へ入れた）:

- 終了の時期の表記が出所で違う。O-7 は 2027-02-28、[2026-07-08 の Changelog](https://github.blog/changelog/2026-07-08-npm-install-time-security-and-gat-bypass2fa-deprecation/) は “around January 2027”、CLI `12.2.3` の警告文は “will stop working in January 2027”。この文書は、日付の新しい O-7 の 2027-02-28 を「予定」として書き、確定の日付として扱わない。
- 2 時間の session token は O-6 の記述である。CLI `12.2.3` の login の source は期間を書いていず、[npm-login の docs](https://docs.npmjs.com/cli/v12/commands/npm-login/) は「legacy token of publish type を生成する」と書いていて、O-6 と合わない。現在の server の動作は確かめていない。
- 期限の上限 90 日は O-6 にあり、O-4 の本文には無い。既定の日数は、CLI docs が「server が決める」とだけ書く。
- 発行の応答の key（Token の値、期限、対象、権限を表す名前）、`POST /-/v1/login`・`doneUrl` の実際の host、OTP を再送に付ける方法（header の名前）、`EOTP` を返す条件は、照合の報告に無い。
- tag `v12.2.3` の Git の object の SHA は取れていない（内容の一致だけ確かめた）。

### 2.3 session token と Granular Token の区分（E1）

| | session token | Granular Access Token（GAT） |
|---|---|---|
| 得る方法 | 公式の Web ログイン（O-3） | `POST /-/npm/v1/tokens`（O-1）。password の再入力が要る |
| 期間 | 2 時間（O-6 の記述。現在の動作は未確認） | 発行の時に指定（O-1 の `expires`）。上限は 9 章 N-3 |
| 範囲 | package 単位に狭まらない（図 6.3） | `packages`・`scopes` と権限で狭まる（O-1・O-4） |
| この文書での扱い | 登録の途中の一時状態。保存しない（5.6） | 登録の結果として共通側へ渡す唯一の資格情報 |

## 3. 現行の実装（`fcd3e4b` を読んだ結果。T1）

- 【現行】`packages/commands/src/npm/lib/npm.ts`（全 156 行）は、host の `npm` を引数の配列で起こして publish する。「認証は host の npm の設定（npm login）をそのまま使う。token は読まない」（3 行の comment）。
- 【現行】引数は `publish <絶対 path>`、`--registry`（指定した時だけ）、`--json`、scope 付きの package で `--registry` がある時の `--@scope:registry=`、`--tag`、`--access`、`--dry-run`（111〜117 行）。OTP を渡す引数は無い。
- 【現行】`--registry` が無い時は npm 自身の設定のままで、宛先を持たない（96 行）。`--registry` と package の `publishConfig.registry` が違う時は publish しない（106〜109 行）。
- 【現行】publish の前に `npm ping`（retry 無し、10 秒）で届くかを確かめ、届かなければ publish を起こさない（72〜86、141〜142 行）。`--registry` が無く、scope 付きか `publishConfig.registry` を持つ package では ping を省く（137〜139 行）。
- 【現行】失敗の文は `redact` を通す（80〜81、147〜148 行）。stdin は読まない（読んだ範囲に stdin を読む code が無い）。
- 【現行】manifest（`packages/commands/.manifest/toolconfig.json`）の npm の説明は「host の npm の設定（npm login）を使う」（311 行）、usage は `npm publish [--registry <url>] [--tag <tag>] [--access <public|restricted>] [--dry-run] <target>`（320 行）。この file の `"register"` は 638 行と 675 行だけで、npm の要素（310 行から）の読んだ範囲に `register` の宣言は無い。
- 【現行】共通 App `packages/superbash/mcp-app/register.js` が欄の型として分けるのは `password` と `text` だけで（75 行）、送信の後、成功なら全ての欄、失敗なら `password` の欄を消す（151〜152 行）。`register.js` と `src/mcp/apps.rs` に `select`・`multiselect` の語は見つからなかった。
- 【現行】`packages/commands/src/npm/command/publish.ts`（全 21 行）の引数は `registry`・`tag`・`access`・`dryRun` と位置引数 `target` だけで、`publishPackage` を `runLeaf('npm', …)` で呼ぶ。`packages/commands/src/npm` の下に、`stdin`・`NODE_AUTH_TOKEN`・`NPM_TOKEN`・`npmrc` の語は grep で見つからなかった。
- 【現行】manifest の npm の要素の `subcommands` は `publish` の 1 つで、終了 code は 0（publish できた）・1（publish の失敗、届かない、registry の不一致）・2（使い方の誤り）・4（host の設定の誤り・npm が無い）（316〜363 行）。
- 【現行】`packages/commands` の下（`node_modules`・`dist` を除く `.ts`・`.mjs`・`.js`）で `publishPackage`・`npm/lib/npm` を含む file は、`npm.ts` と `publish.ts` の 2 つだけだった。`publishPackage` を直接呼ぶ試験の file は、この grep では見つからなかった（別の経路で npm の葉を試す file があるかは確かめていない）。

図・#89 との差: 登録コマンド `npm credential register`、`credentialRef: npm` の宣言、stdin で資格情報を受ける経路は、どれも現行に無い。

## 4. 宣言

【設計案】図 6.1 のとおり。

```json
{
  "name": "npm",
  "register": {
    "available": true,
    "credentialRef": "npm",
    "screen": {"title": "npmjs.com 接続", "fields": []},
    "submit": {"command": "npm credential register", "args": {"stdinJson": true}}
  }
}
```

- 初期画面に欄は無い。password・Token の欄を初期画面に置かない（#89 P-13）。
- 【提案】登録コマンドの接続先は `https://registry.npmjs.org/` に固定し、入力・env・npm の設定 file から変えられないようにする。host の `.npmrc` の認証情報は読まない。
- 【提案】登録コマンドは、npm CLI を起こさず、registry の HTTP の API を直接呼ぶ（CLI は password と OTP を端末で尋ねるため。O-1・O-2）。利用する library の選定は #49 で決める。

## 5. 登録の手順（T2）

### 5.1 段階と応答の対応

登録コマンドは 1 回の起動で 1 つの `RegistrationStep` を返して終わる。段階は `context.phase` で持ち越す。

| 段階 | 受ける要求 | registry への要求 | 返す応答 | 次の `context.phase` |
|---|---|---|---|---|
| S1 開始 | `begin`（`input` は空） | `POST /-/v1/login` | `interaction`（`url` は `loginUrl`、`wait.type: poll`） | `login` |
| S2 ログイン待ち | `resume`（`poll`） | `GET doneUrl` | 202: `pending`。200 で `token` あり: `input`（選択の画面） | `login`／`select` |
| S3 選択 | `resume`（`input`） | 無し | `input`（`password` 型の再認証の画面） | `reauth` |
| S4 発行 | `resume`（`input`） | `POST /-/npm/v1/tokens` | 成功: `completed`。`EOTP` で `authUrl`・`doneUrl` あり: `interaction`（`url` は `authUrl`、`wait.type: poll`） | 無し／`otp` |
| S5 2FA 待ち | `resume`（`poll`） | `GET doneUrl`（2FA の物）。200 の後、S4 と同じ発行の要求を OTP 付きで再送 | 202: `pending`。再送の成功: `completed` | `otp`／無し |

- 上の表に無い組合せ（例: `phase: login` に `event.type: input`、`event.type: callback`）は、`failed` を返す。npm は callback 型を使わない。`start`・`callbackUrl` は読まない。
- どの段階でも、決めた形で無い応答・200／202 で無い状態・通信の失敗は `failed` とする。別の取得方法へ切り替えない。

### 5.2 S1・S2（Web ログイン）

- 【設計案】`begin` で `POST /-/v1/login` を呼び、`loginUrl`・`doneUrl` を受け、URL と接続先を検証して `interaction` を返す（図 6.2）。利用者は Bantou Host の認可用 WebView の中の公式の画面でログインと 2FA を行う。Server の起こし直しで `doneUrl` へ GET し、202 なら retry-after を反映した `pending`、200 なら Token を受ける（図 6.3）。
- 【決定】（N-5）URL の検査。`loginUrl`・`doneUrl` は `https` で、公式の host の URL の時だけ使う。合わない時は `failed`（`url_invalid`）。認証の値（session token・password・OTP の結果・GAT）を、公式の host の他へ送らない。host の集合の案は `www.npmjs.com`・`registry.npmjs.org` で、実際の応答の host の実測は未実施である（実測の結果は、この案と別に記す）。`interaction.url` に使うのは `loginUrl` だけで、`doneUrl` は `context` にだけ置く。
- 【決定】（N-6）`retryAfterMs` は、202 の `retry-after`（秒）× 1000。header が無い・0 以下・数で無い時は 1000。1000 より小さい値は 1000 へ、30000 より大きい値は 30000 へ丸める。待ちの全体は共通側の期限で終わり、無制限には待たない。
- 【提案】200 で受けた `token`（session token）は、`context.session` に置く。`context` は Server の memory だけに置かれる（#89 P-20）。stdout の応答の他へ書かない。

### 5.3 S3（対象・権限・期限の選択）

【設計案】ログインの完了の後、個別コマンドが対象の package・scope と要る権限の選択を要求する（図 6.3・6.4）。npm の scope は package の名前空間で、OAuth の権限の区分とは別である（図 6.2）。organization の管理の権限は要求しない（図 6.4、O-4）。

【提案】選択の画面（`screen.title`: 「npm Token の対象と期限」）:

| `name` | `type` | 必須 | 内容 |
|---|---|---|---|
| `targetType` | `select` | ○ | `package`（1 つの package）・`scope`（1 つの `@scope`） |
| `targetName` | `text` | ○ | package の名前（`name` か `@scope/name`）、または `@scope` |
| `permission` | `select` | ○ | 候補は `read-write` の 1 つ（publish に要る権限。`Read and write (publish and stage)` に当たる。O-4） |
| `expires` | `select` | ○ | 期限の日数。候補は `7`・`30`・`90` で、利用者が明示で選ぶ。既定の値は置かない（図「未合意の既定値にはしない」）。候補の他の値は受けない（N-3 の決定） |

- 1 回の登録で選べる対象は 1 つとする（管理キーの `target` を 1 つにするため。7.1）。複数の package は、登録を分ける。
- 登録コマンドの検査: `targetType` と `targetName` の形が合う（package は npm の名前の規則、小文字だけ。scope は `@` で始まり `/` を含まない）、`permission`・`expires` が候補にある。合わない時は `failed`。共通側の検査（候補・型・必須。#89 P-29）とは別に行う。
- 【決定】（N-7）利用者がその package・scope へ publish できるかを、発行の前に registry へ問い合わせる事はしない。公式の根拠で確かめていない API を作って呼ばない。条件は、発行の結果の対象・権限の検証（5.4）である。権限が無い時は、発行か後の publish が失敗する。
- 検査に通った選択は `context.issue`（`name`・`packages` か `scopes`・`packages_and_scopes_permission`・`expires`）に置き、`password` 型の画面を返す。
- 【現行】との差: 現行の共通 App は `select` を扱わない（3 章）。`select` の表示は共通側の実装（#89）に依存する。

### 5.4 S4（password の再入力と発行）

【設計案】図 6.4。

- 再認証の画面（`screen.title`: 「npm パスワードの再入力」）の欄は、`password` 型・必須の `password` の 1 つだけ。初回のログインの ID・password や Token の欄は作らない。
- 値は、登録専用の `register_submit({registrationId, stepId, values})` でだけ届き、Server が `resume`（`event.type: input`）の stdin の `values` で登録コマンドへ渡す。通常の実行の入口からは受けない。
- 図 8 章の 4 つ目の実証条件（合成の password の非露出）に合格するまで、本番の password の受付は許可されない。その間、npm の登録は本番で完了しない（結果は未登録）。受付の可否を決めるのは共通側で、登録コマンドは判定しない。
- 発行の要求は `POST https://registry.npmjs.org/-/npm/v1/tokens`。認証は `context.session` の session token。body:

```json
{
  "name": "superbash-<登録コマンドが作る乱数>",
  "password": "<再認証で受けた値>",
  "packages": ["<targetName>"],
  "packages_and_scopes_permission": "read-write",
  "expires": 30
}
```

- `targetType: scope` の時は、`packages` の代わりに `scopes: ["@scope"]` を送る。
- `packages_all`・`orgs`・`orgs_permission`・`bypass_2fa`・`cidr_whitelist` は送らない（図 6.4）。
- 【決定】（N-8）`name` は `superbash-` と、登録コマンドが作る乱数の文字列とする。登録 ID・state・scopeId・利用者の入力を `name` に入れない（npm の Token の一覧に出るため）。長さ・文字・重複の扱いは、公式の制約を実証して、それに合わせる（この文書では値を決めていない。実証は未実施）。
- 【提案】登録コマンドは、password を、発行の要求の body の他（stdout・stderr・file・env・子 process の引数）へ書かない。`context` に置くのは、2FA の再送が要る時だけである（5.5）。
- 【決定】（N-2）発行の成功の後、応答の対象・権限が選択と一致する事を確かめ、合う時だけ `completed` を返す（図「選択した対象・権限との一致を確認」）。違う時は `failed`（`issue_mismatch`）。応答に照合できる項目が無い時は、公式の読取りの確認の経路で対象・権限を確かめられる事が実証できている場合に限り、その確認の後で `completed` とする。確かめられない時は `failed`（未登録）とする。発行の応答の key と、読取りの確認の経路は、この作業で確かめていない。

### 5.5 S5（2FA からの復帰）

【設計案】図 6.4。`EOTP` に `authUrl`・`doneUrl` がある時、`interaction`（`authUrl`、`wait.type: poll`）を返し、利用者は認可用 WebView の公式の画面で 2FA を承認する。完了の後、同じ発行の要求を OTP 付きで再送する。`authUrl`・`doneUrl` の無い `EOTP`（classic OTP だけの要求）は、承認済みの別の経路が無い限り `failed`（未登録）とする。OTP の手入力の欄は作らない。

- 【提案】`authUrl`・`doneUrl` の検査は 5.2 と同じ。OTP の結果は、再送の要求の他へ書かない。
- 【設計案】再送に要る password（#89 第 12 版 P-31 の確定。Board の指示 `bb-dhnj0g`）: 同じ発行の再送の間は、個別の `context` に必要な一時の値を保持し、終了の時に破棄する。共通側に新しい秘密の I/F を足さない。
- 【提案】登録コマンドは、S4 が `EOTP` の `interaction` を返す時に限り、password を `context.reauth` に置く。S5 の再送は、`context.issue` と `context.reauth` から S4 と同じ body を作り、OTP を付けて 1 回だけ送る。再送の後の応答（`completed`・`failed`）に `context` を入れない。S4 が `EOTP` 以外で終わる時は、password を `context` に置かない。
- 【提案】再送が再び `EOTP` を返した時は `failed`（`otp_failed`）とし、2FA をやり直さない。
- 【決定】（N-4）OTP を再送に付ける方法（header・payload）は、#49 の最初に npm CLI の公式の実装で確かめて固定する。推測で実装しない。この文書の照合では確かめていない。

### 5.6 一時状態と破棄

| 値 | 置き場 | 破棄 |
|---|---|---|
| session token | `context.session`（Server の memory） | `completed`・`failed` の応答に入れない。登録処理の終わり（完了・失敗・取消・期限）で、Server が記録ごと捨てる |
| `doneUrl`（ログイン・2FA） | `context` | 同上 |
| password | 登録コマンドの memory（起動の間）。S4 が `EOTP` の `interaction` を返す時だけ `context.reauth`（Server の memory。#89 P-31 の確定） | 再送の後の応答に `context` を入れない。登録処理の終わりで、Server が記録ごと捨てる。`credentials` に入れない |
| OTP の結果 | 登録コマンドの memory（再送の間だけ） | process の終わり |
| 発行した GAT | `completed` の `credentials` だけ | 共通側が保管する |

- 【決定】（N-9）登録コマンドは、session token と、置き換えた古い GAT を、registry の側で失効させる要求を自動では送らない（アカウントの変更は範囲の外）。行うのは、共通の一時の値の破棄だけである。session token の期間は O-6 の記述による。
- 【提案】登録コマンドは、file を作らず、保存の根を参照しない（#89 P-6）。stderr に秘密・URL の query・registry の応答の本文を書かない。

### 5.7 通常の実行の入口との境界

【設計案】#89 P-23 の確定。`npm credential register` の葉を通常の実行の入口から起こした時、登録専用の stdin は渡らない。

【提案】登録コマンドは、stdin に検査に通る `RegistrationRequest` が無い時、registry へ要求を送らず、`context`・`credentials` を出力せず、0 で無い終了 code で終わる。

### 5.8 `failed` の `reason`

【提案】`reason` は次の固定の語だけとし、registry の応答の文・入力の値・URL を入れない（共通側は、これを固定の安全な error に置き換える。#89 P-22）。

`bad_request`・`login_start_failed`・`url_invalid`・`login_poll_failed`・`selection_invalid`・`issue_failed`・`otp_unsupported`・`otp_failed`・`issue_mismatch`

## 6. 資格情報の型と期限（T3）

【設計案】`credentials` は JSON の値の object で、具体の型は個別仕様が決める（#89 P-11）。password は入れない（#89 P-13）。

【提案】

```ts
type NpmCredentials = {
  kind: "granular";
  registry: "https://registry.npmjs.org/";
  token: string;                       // 発行した GAT。秘密
  targetType: "package" | "scope";
  targetName: string;                  // 7.1 の target と同じ値
  permission: "read-write";
  expiresInDays: number;               // 発行の要求に入れた日数
  expiresAt: string;                   // 期限。応答の値、無ければ発行の要求の前の時刻＋要求の日数（下の「期限」）
};
```

- `completed` の `target` は `targetName` と同じ文字列とする（7.1）。
- 期限（N-2 の決定）: 更新（refresh）はしない。期限の後は登録し直す。期限の失効を成功として扱わない（#89 U-10）。`expiresAt` は、発行の応答が期限を返した時はその値を使う。返さない時は、発行の要求を送る前の時刻に、要求した日数を足した値とする（実際の期限より長く扱わない）。どちらでも決められない時は `failed`（未登録）とする。期限の無い credential（null・無期限）は作らない。
- 【決定】（N-10）session token だけで登録を完了させる事は禁止で、GAT の取得を必須とする。図 6.3 の「短命セッションTokenで足りる場合」の経路は定義しない。

## 7. 対象キー・登録の時に要る権限・利用の側への引継ぎ（T1・T3）

### 7.1 `target` と `targetKey`

【設計案】登録の後の `target` は、個別側が認証・選択した対象で、欄の無い定義でも default に潰さない。正規化は、登録と実行の両方で一致する規則を個別仕様で固定する（#89 P-2）。実行する葉は `targetBinding: {credentialRef, targetArg?}` で対象を指し、`targetArg` を書かないのは対象を持たない credential だけである（#89 第 12 版 P-12）。npm の credential は対象を持つので、利用する葉は `targetArg` を持つ。

【提案】

- `target` は、選択した package の名前（`name`・`@scope/name`）か `@scope` の文字列そのもの。registry は 1 つに固定なので `target` に入れない。
- 正規化はしない。登録（5.3）は小文字の npm の名前の形だけを受け、他は断る。利用の側（#106）も、同じ形だけを受ける事を前提にする。これで、表記だけが違う同じ対象は生じない。
- 同じ scopeId で同じ `target` を登録し直すと、前のレコードは置き換わる（#89 5.8）。registry の側の前の Token は残る（自動では失効させない。N-9 の決定）。

### 7.2 登録の時に要る権限

既存の操作は `npm publish` の 1 つである（3 章）。登録が Token に求める権限は、その操作に要る最小とする。

| 項目 | 登録が求める値 | 根拠 |
|---|---|---|
| 対象 | 選択した 1 つの package、または 1 つの `@scope` | 図 6.4、5.3 |
| package・scope の権限 | `read-write`（`Read and write (publish and stage)` に当たる） | O-1、O-4 |
| `packages_all` | 送らない | 図 6.4 |
| organization の権限（`orgs`・`orgs_permission`） | 送らない。組織の管理の権限は publish の権限を与えない | 図 6.4、O-4 |
| `bypass_2fa` | 送らない（既定は false） | 図 6.4、O-4 |
| `cidr_whitelist` | 送らない | 図 6.4 |

- 【公式】発行の要求には、Web ログインの session と、password の再入力が要る（O-1）。2FA の要求が返り得る（O-2）。
- 登録する利用者が、選んだ package・scope へ publish できる事は、登録の前提である。登録コマンドは発行の前にこれを確かめない（N-7）。権限が足りない時、registry が発行を断れば `failed`（`issue_failed`）になる。発行が通って後の publish が断られる場合があるかは、確かめていない。
- `read-write` の値の文字列（`packages_and_scopes_permission` に入れる値）は、図 6.4 の例による。CLI の source が受ける値の一覧は、照合の報告に無い（N-2 と合わせて確かめる）。

### 7.3 利用の側（#106）へ引き継ぐ根拠

通常のコマンドでの利用は #106 が決める。この節は、この作業で分かった事を材料として残す物で、仕様として決めていない。

- 【現行】`npm publish` の引数に package の名前は無い。対象の `<target>` は tarball か dir の path で、名前は葉が manifest から読む。stdin も Token も読まず、host の npm の設定を使う。`--registry` で他の registry へも publish できる（3 章）。
- 【設計案】資格情報を使う葉が未登録の時、葉を起こさず、host の既存の認証へ fallback しない（#89 5.9）。実行の時は、Server が `targetArg` の実行引数から `targetKey` を作り、stdin の 1 行の JSON `{credentialRef, credentials}` を渡す（#89 P-12・P-27）。
- 上の 2 つから生じる、#106 で決める点: (1) Server は実行引数だけからは package の名前を得られないので、対象を指す実行引数が要る。(2) 現行の葉にそのまま `targetBinding` を付けると、host の `npm login` に依る現行の publish（他の registry を含む）が未登録で止まる。(3) 葉は、stdin の `credentials.targetName` と manifest の `name`（package なら一致、scope なら `targetName + /` で始まる）、`publishConfig.registry`、`expiresAt` を確かめる必要がある。(4) 葉から npm CLI へ Token を渡す方法（argv と Server からの env に載せない。一時の設定 file と `--userconfig` の案は、sandbox の中で成り立つか確かめていない。N-12）。
- 【公式】package の publish の既定は「2FA、または bypass 2FA 付きの granular token」である（O-5）。この文書の登録は `bypass_2fa` を送らないので、2FA を要る設定の package では、登録した GAT での publish に 2FA の要求が返り得る。登録の成功と publish の成功は別である（図 6.3。接合は未実証。N-13）。
- 【公式】`Require two-factor authentication and disallow tokens` の package は、Token で publish できない（O-5）。
- 【公式】bypass-2FA の GAT による直接 publish は、2027-02-28 を目標に終わる予定で、2FA 付きの直接 publish は続く（O-7。時期の表記の違いは 2.2、N-15）。この文書の登録は bypass を使わないので、この予定で登録の手順は変わらない。
- staged publish・stage-only Token・Trusted Publishing・CI の経路は、足さない（図 6.4）。

## 8. 試験条件（T3）

### 8.1 合成の構成

実在の registry・実の秘密は使わない。合成の registry（loopback の HTTP の stub）と合成の値だけを使う。試験 code はこの作業で作っていない。どれも未実施である。

- 合成の registry r0: `POST /-/v1/login`（合成の `loginUrl`・`doneUrl` を返す）、`GET doneUrl`（決めた回数まで 202 と `retry-after`、その後 200 と合成の session token）、`POST /-/npm/v1/tokens`（受けた header と body の key の一覧を記録し、設定で、成功・`EOTP`＋`authUrl`／`doneUrl`・`authUrl` の無い `EOTP`・401・選択と違う対象を返す応答、を切り替える）。
- 【決定】（N-14）接続先を r0 へ向ける事は、内部の試験での注入だけで行う。製品に、registry を任意に切り替える口（引数・env・設定）を置かない。注入の形は、試験の設計で決める。
- 発行の成功の応答の形は、実物の形を確かめていないので、合成の形は仮である（N-2）。

### 8.2 条件

| 番号 | 手順 | 期待結果 | 項目 |
|---|---|---|---|
| N-T01 | 登録コマンドに `begin`（`input: {}`）を渡す | r0 への要求は `POST /-/v1/login` の 1 つ。応答は `interaction`、`url` は r0 の `loginUrl`、`wait.type` は `poll`。応答に `doneUrl` が `context` の他に無い | 5.2 |
| N-T02 | r0 が `https` で無い／決めた host で無い `loginUrl`・`doneUrl` を返す設定で N-T01 | `failed`。`interaction` は返らない | 5.2 |
| N-T03 | N-T01 の後、r0 が 202（`retry-after: 3`）の間に `resume`（`poll`） | `pending`、`retryAfterMs` は 3000。`context.phase` は `login` | 5.2 |
| N-T04 | r0 が 202 で `retry-after` 無し／`0`／数で無い値／1 より小さい値／30 より大きい値 | `pending`。`retryAfterMs` は、無し・`0`・数で無い値・1 より小さい値で 1000、30 より大きい値で 30000 | 5.2 |
| N-T05 | r0 が 200 と session token を返した後に `resume`（`poll`） | `input`。画面は 5.3 の 4 つの欄だけで、`password` 型の欄が無い。stdout の `context` の他に session token が無い。stderr に無い | 5.2、5.3、5.6 |
| N-T06 | r0 が 200 で `token` 無し／500／接続を断つ | `failed`。`credentials`・session token を出力しない | 5.1 |
| N-T07 | N-T05 の後、`resume`（`input`、package・`read-write`・`30`） | r0 への要求は無い。応答は `input` で、欄は `password` 型・必須の 1 つだけ。`context.issue` に選択が入り、`context` に password の key が無い | 5.3、5.4 |
| N-T08 | N-T05 の後、形の合わない `targetName`（大文字、空、`targetType: scope` で `/` を含む）、候補に無い `permission`・`expires` で `resume`（`input`） | `failed`。r0 への要求は無い | 5.3 |
| N-T09 | N-T07 の後、`resume`（`input`、`password` は合成の password）。r0 は成功を返す | r0 が受けた body の key は `name`・`password`・`packages`・`packages_and_scopes_permission`・`expires` だけ。`packages_all`・`orgs`・`bypass_2fa`・`cidr_whitelist` が無い。認証は session token。応答は `completed`、`target` は選んだ名前、`credentials` は 6 章の型で、合成の password と session token を含まない | 5.4、6 |
| N-T10 | `targetType: scope` で N-T07・N-T09 | body は `packages` の代わりに `scopes`。`target` は `@scope` | 5.4、7.1 |
| N-T11 | N-T09 で、発行した `name` を 2 回の登録で比べ、登録 ID・state・入力の値との一致を調べる | `name` は `superbash-` で始まり、登録 ID・state・入力の値を含まない | 5.4 |
| N-T12 | r0 が、選択と違う対象・権限を返す設定、対象・権限の項目の無い応答を返す設定、期限を返さない設定で N-T09 | 違う時と、項目が無く読取りの確認ができない時は `failed` で、`credentials` を出力しない。期限を返さない時は、`expiresAt` が発行の要求の前の時刻＋要求の日数で、null で無い | 5.4、6 |
| N-T13 | r0 が `EOTP`＋`authUrl`・`doneUrl` を返す設定で N-T09 | `interaction`、`url` は `authUrl`、`wait.type` は `poll`。合成の password は `context.reauth` の他に無い | 5.5 |
| N-T14 | N-T13 の後、2FA の `doneUrl` が 202 の間と、200 になった後に `resume`（`poll`） | 202 の間は `pending`。200 の後、S4 と同じ body に OTP を付けた再送が 1 回起き、`completed`。その応答に `context` が無く、`credentials` に合成の password が無い。再送に r0 が再び `EOTP` を返す設定では `failed` | 5.5 |
| N-T15 | r0 が `authUrl` の無い `EOTP` を返す設定で N-T09 | `failed`。OTP を入力する画面定義は返らない | 5.5 |
| N-T16 | r0 が 401 を返す設定で N-T09（password の誤りに当たる） | `failed`。応答・stderr に合成の password が無い。Token の入力へ切り替える画面定義は返らない | 5.1、5.4 |
| N-T17 | 各段階に、5.1 の表に無い `event`（`phase: login` に `input`、`callback` など）、知らない `phase`、欠けた `context` を渡す | `failed`。r0 への要求は無い | 5.1 |
| N-T18 | 登録コマンドを、stdin 無し／空／`RegistrationRequest` で無い JSON で起こす | r0 への要求は無い。stdout に `context`・`credentials` が無い。終了 code は 0 で無い | 5.7 |
| N-T19 | N-T01〜N-T16 の全ての起動で、stdout・stderr・作られた file・子 process の引数を調べる | 合成の password・session token・OTP の結果・GAT が、決めた置き場（5.6）の他に無い。file は作られていない | 5.6 |

### 8.3 この試験条件で確かめられない事

- 実の registry の応答の形・host・期限の上限・`EOTP` の条件（2.2 の未確認の点）。
- 認可用 WebView の中で npm の公式のログイン・2FA の画面が動く事、完了の後の自動の復帰（#89 8.4、図 8 章）。
- Host・Center の側で password が履歴・確認表示・log・model へ出ない事（図 8 章の 4 つ目の条件）。
- 共通側の動作（保管、別接続の分離、`password` 型の値の破棄）。#89 の T-27〜T-42、T-53〜T-59 による。
- 登録した GAT での publish（通常のコマンドでの利用。#106）。

## 9. 未確定・未確認と、Sam の決定

【決定】の印の行は、Board の指示 `bb-4v8ejq`（送り主 sam-http、2026-12-30T16:09:50Z）の決定である。決定の後も実測・確認が残る点は、その行に書いた。

| 番号 | 内容 | 決める所 |
|---|---|---|
| N-1 | 【解決】2FA の後の再送に要る password の渡し方。#89 第 12 版 P-31 の確定で決まった（5.5） | — |
| N-2 | 【決定】応答から対象・権限を照合する。項目が欠けている時は、公式の読取りの確認の経路が実証できる場合だけ `completed`、できなければ未登録。期限は公式の応答を優先し、欠けている時は発行の時刻＋要求の期限（実際の値より長く扱わない。確かめられなければ未登録）。null・無期限は禁止（5.4、6）。残り: 発行の応答の key と、読取りの確認の経路の確認 | 実装・試験の時 |
| N-3 | 【決定】`7`・`30`・`90` を、公式の根拠のある候補として明示で選ばせる。既定は無い。根拠の外の期限は受けない（5.3）。上限 90 日の出所は O-6 | — |
| N-4 | 【決定】OTP の header・payload は、npm CLI の公式の実装を #49 の最初に確かめて固定する。推測で実装しない（5.5） | #49 |
| N-5 | 【決定】公式の URL だけを使う。認証の値を任意の host へ渡す事は禁止（5.2）。残り: 実際の host の実測（未実施。別に記す） | 実装・試験の時 |
| N-6 | 【決定】provider の poll の再試行の既定は 1000ms。1000〜30000ms の範囲へ丸める。無制限の待機はしない（5.2） | — |
| N-7 | 【決定】不明な API を作らない。条件は、発行の結果の対象・権限の検証である（5.3、5.4） | — |
| N-8 | 【決定】`name` は乱数。既存の公式の制約の実証に合わせる（5.4）。残り: 制約の実証 | 実装・試験の時 |
| N-9 | 【決定】旧い GAT・session token を、registry から自動で失効させない（アカウントの変更は範囲の外）。共通の一時の値の破棄だけを行う（5.6、7.1） | — |
| N-10 | 【決定】session token だけでの登録の完了は禁止。GAT の取得を必須とする（6） | — |
| N-11 | 【#106 へ】実行の側の接合（7.3）。`targetBinding` の形は #89 第 12 版で確定した | #106 |
| N-12 | 【#106 へ】葉から npm CLI へ Token を渡す方法（7.3） | #106 |
| N-13 | 【#106 へ】2FA を要る package への publish の、公式の認証チャレンジとの接合（7.3） | #106。図は未実証としている |
| N-14 | 【決定】合成の fixture は、内部の試験での注入だけ。製品に、任意の registry へ切り替える口を置かない（8.1） | 試験の設計 |
| N-15 | 【決定】2027-02-28 を予定として、根拠（O-7）と共に書く（2.2、7.3）。実際の利用への影響は #106 で別に扱う | #106 |

## 10. Issue の終了条件との対応

#101 の本文（2026-12-30T15:58:49Z に更新された物）による。

| 条件 | この文書の箇所 | 状態 |
|---|---|---|
| E1 公式の根拠と未確認の点の明記（対象の版、既存の操作に要る最小の権限） | 2.2、2.3、3、7.2、9 | 記載した。公式の原文は、サブエージェントの照合による |
| E2 初期入力、個別の step、公式の WebView、Token の手入力なし、共通保存への引渡し | 4、5、6 | 記載した |
| E3 対象の照合・不足／拒否・資格情報の非露出の条件 | 5.4〜5.8、7.1、7.2、8 | 記載した。試験は未実施 |
| E4 Sam の承認した固定 SHA を、登録の試験・実装と #106 へ渡す | 冒頭の「状態」、9 | Sam は `7ff2877` の本文を承認した（Board の指示 `bb-4v8ejq`）。決定を反映した commit の SHA は、PR #114 と引継ぎに記し、Board へ報告する |

## 11. 確認の範囲

- 読んだ物: Issue #101 の本文、図（`b4774e9`）の 6〜8 章、更新後の #101 と #106 の本文、#89 の仕様（`20dcab4`）の 5 章・8〜10 章と、第 12 版（`41a857d`）との差分の該当の行、`packages/commands/src/npm/lib/npm.ts` の全文、`packages/commands/src/npm/command/publish.ts` の全文、`toolconfig.json` の 306〜324 行・344〜366 行・630〜640 行・672〜680 行と grep の結果の行、`register.js`・`apps.rs` の grep の結果の行。
- 読んでいない物: `packages/commands/src/npm` の `main.ts`・`module.ts`・`cli.ts`・`command/help.ts` の本文、`toolconfig.json` の npm の要素の 325〜343 行、#89 第 12 版の全文（差分の該当の行だけ読んだ）、`wrapper/run.js`、`server.rs` の送信の処理の本体、#88 の仕様の本文、Bantou の Host の code、2.2 の公式の原文（サブエージェントの報告による）。
- 実施していない物: build・test、試験条件 N-T01〜N-T19 の実行、実の npm へのログイン・Token の発行・publish、第三者の突き合わせ。
- 決定の反映（2026-12-30、Board の指示 `bb-4v8ejq`）: 9 章の N-2〜N-10・N-14・N-15 と、本文の該当の行（冒頭、5.2〜5.6、6、7.1、8.1、N-T04、N-T12、10 章）を書き換えた。この反映で、追加の調査・実測・実装はしていない。

## 12. 第 2 版の改訂案: Private Registry の登録の経路の比較（未承認）

> 状態: 改訂案（2026-12-31）。Sam のレビューを受けていない。Board の指示 `bb-d7lctt`・`bb-rossry`・`bb-3sfbb5`（送り主 sam-http）による。1〜11 章の本文は変えていない。

### 12.1 範囲と前提

- 区分 Private Registry の登録で、ID と password を受けて token を得る経路を比べる。最初の検証の対象は Verdaccio である（ADR 0002 の D10。公開の設定・型・表示に製品名は入れない）。
- `webLogin` の feature flag が off の時に使える 2 経路だけを比べる（指示 `bb-rossry`）。
- 既存の token の手入力は未合意で、この章は足していない。
- 根拠は公式の source と文書の読取りだけである。実の registry への要求、ログイン、認可は 1 件も行っていない。

### 12.2 照合した source と版

| 呼び名 | 固定した commit | 読んだ物 |
|---|---|---|
| 6.x | `54f38c67ff8a0dc534c795c7894090300e63810c` | API の user route、Web UI の user route、npm の `@verdaccio/auth` 8.1.11 の `build/auth.js` |
| 7.x | `398531020f84d57b60a72634c3659397c290ba21` | `package.json`（`@verdaccio/auth` 9.0.0-next-9.53 に依存）。`src/lib/auth*.ts` は 3〜12 行で、実体は packages 側に在ると見た |
| master | `77c62a4099c572ebc2dbe6045483e16533b1a139` | `packages/api/src/user.ts`、`packages/web/src/api/user.ts`、`packages/auth/src/auth.ts`・`utils.ts`、`packages/middleware/src/middlewares/web/web-urls.ts`、`packages/api/src/require-otp.ts` |

文書: 公式の 6→7 の移行の記事、`webLogin` の文書、2FA の文書、設定の文書（どれも 2026-12-31 に取得）。

7.x の挙動の根拠に master の packages の source を使っている。7.x の公開版が読んだ master の commit と同じ source である事は、照合していない（12.6 の U-1）。

### 12.3 経路 A: `PUT /-/user/org.couchdb.user:<name>`（npm の legacy login）

判定: **既存ユーザー専用の経路としては不採用**。

- 6.x: 認証済みの `remote_user.name` が body の `name` と一致する時だけ、`authenticate` を通して token を返す（201）。それ以外は `auth.add_user` へ進む（API の user route の 45〜109 行）。`@verdaccio/auth` 8.1.11 は、JWT の設定の時に API 全体で `Authorization: Basic` を受けて `authenticate` を呼ぶ（`build/auth.js` 317〜341 行）。
- master: 同じ形である。`remoteName` が body の `name` と一致した時だけ `issueLoginToken`（`packages/api/src/user.ts` 148〜181 行）、それ以外は `auth.add_user`（197 行〜）。Sam の独立の読取り（指示 `bb-3sfbb5`）も同じ結果である。
- 移行の記事: 7 は package の API で Basic を受けず、`GET` と `PUT` の `/-/user/org.couchdb.user:<name>` の login route だけ Basic を受ける（`security.api.basicLogin`、既定 true）。
- 帰結: 認証が失敗した時、または未確定の時、この PUT は新規作成の側へ進む。登録が開いている registry では、ID の打ち間違いで利用者が作られ得る。
- 存在確認の `GET` を先に置く案: `GET` 自体は作成しない。しかし `GET` と `PUT` は別の要求で、`PUT` の条件は変わらない。作成の側へ進む可能性を排除できないので、無条件には採らない（指示 `bb-3sfbb5` と同じ判断）。
- `-rev/<rev>` の付いた PUT: 読んだ範囲で route の定義を確認できていない（12.6 の U-2）。採否を判定していない。

### 12.4 経路 B: `POST /-/verdaccio/sec/login`（Web UI 専用の login）

判定: **7.x では採用の候補**。**6.x は未確認のため、採否を決めない**。

- 作成しない事: 6.x・master とも、この route は body の `username` と `password` で `auth.authenticate` だけを呼ぶ。route の中に `add_user` の呼出しは無い（master `packages/web/src/api/user.ts` 29〜67 行、6.x の Web UI の user route 18〜52 行）。
- 応答: 成功は `{ token, username }`。token は `security.web.sign` の設定で `jwtEncrypt` した JWT である。認証の失敗は 401、`username`・`password` の型が合わない時は 400。
- master には `PUT /signup` が別に在り、`add_user` を呼ぶ。`flags.createUser` が true の時だけ登録される別の route で、この経路では呼ばない。
- path: `WebUrls.user_login` は `/login`、namespace は `/-/verdaccio/` と `/sec/`（`web-urls.ts` 12・25・28 行）。完全な path は、公式の文書（dev/plugin-theme）の記載による。
- 利用の側で使えるか:
  - 7.x: 移行の記事に、Web UI の session token を package の API の Bearer token として受ける、と在る（#6354。7.0.0 に含まれ、最初は 7.0.0-next-7.31）。
  - 6.x: 文書に記載を見つけていない。source でも確認できていない（12.6 の U-3）。

### 12.5 docs 案: 初期 URL・次の段階・対応版

| 項目 | 案 |
|---|---|
| 受ける入力 | registry の URL（設定のフローで受ける。ADR 0002 の D3・D10）、ID、password。password は保存しない |
| 初期 URL | `<registry の URL>/-/verdaccio/sec/login` へ `POST`、body は JSON の `{ username, password }` |
| 次の段階 | 応答の `token` を登録の資格情報にする。保存の前に、その token を Bearer に付けた読取りだけの要求（`GET /-/whoami`）で、利用者名が入力の ID と一致する事を確かめる案。401・400・それ以外は `failed` にして、何も保存しない |
| 対応版 | 7.0.0 以上（Web UI の token を API が受けるのは 7.0.0-next-7.31 から、と文書に在る）。6.x は未確認で、対応版に入れない |
| 使わない経路 | 経路 A（`PUT /-/user/...`）。作成の副作用を排除できない |

この案は、ID と password を受ける入力を足す。採るかどうかは Sam の決定である（12.6 の Q-1）。

### 12.6 未確認の事と、Sam の決定が要る事

未確認（source・文書で確かめていない）:

- U-1: 7.x の公開版の source が、読んだ master の commit と同じ挙動である事。
- U-2: `PUT /-/user/.../-rev/<rev>` の route の定義と条件（6.x・7.x）。
- U-3: 6.x で、Web UI の token を package の API が Bearer として受けるか。API の設定（JWT か legacy）で変わると見ているが、読んでいない。
- U-4: Web UI の token の期限（`security.web.sign` の既定値）。短い時は、登録した資格情報が早く切れる。6 章の期限の扱いとの整合は未検討である。
- U-5: 2FA が有効な利用者の時の経路 B の挙動。読んだ route の範囲（29〜67 行）に OTP の検査は無いが、別の層で掛かるかは読んでいない。
- U-6: `GET /-/whoami` が Web UI の token で利用者名を返す事。
- U-7: 認証の plugin を差し替えた registry での挙動。
- 実の registry での動作は、どれも確かめていない。

Sam の決定が要る事:

- Q-1: ID と password を受ける登録の入力を、区分 Private Registry に足すか。
- Q-2: 対応版を 7.0.0 以上に限るか。6.x を対象にするなら、U-3 の確認が先に要る。
- Q-3: 期限の短い token（U-4）を登録の資格情報として認めるか。

### 12.7 1〜11 章との関係

1〜11 章は npmjs の登録の仕様で、この章は区分 Private Registry の経路の比較だけを足す。1〜11 章の手順・型・試験条件は変えていない。この章の案が承認されるまで、1〜11 章と食い違う所は 1〜11 章が優先する。

### 12.8 この章で行っていない事

- 実の registry への要求、ログイン、token の発行。
- 製品の code、試験の code、設定の変更。
- 既存の token の手入力の追加。
- push と PR。

### 12.9 追補: token 発行 API を優先する候補（未承認。指示 `bb-9d26m7`・`bb-x4ls8e`）

> 状態: 候補（2026-12-31）。Sam のレビューを受けていない。12.5 の「応答の `token` を登録の資格情報にする」案は、Sam の方針（Web の 1h token は保存しない）で採らない方向であり、この節の候補が置き換える。12.3（経路 A の不採用）は変えていない。根拠は公開 tarball の読取りだけで、実の registry への要求、token の発行は 1 件も行っていない。

#### 12.9.1 Sam の方針（指示 `bb-x4ls8e`）

- Web の 1h token は保存しない。`POST /-/npm/v1/tokens` で発行した token を登録する案を優先する。
- 認証試行の fallback は禁止。認証方式は事前に判別するか、設定項目で指定する。
- 2FA は回避せず、公式の要求に従う。
- 保存するのは server 発行の token だけ。raw password と Web token は保持しない。
- 自動失効の操作は勝手に追加しない。

#### 12.9.2 読んだ版

| 呼び名 | 読んだ物 |
|---|---|
| 6.x 公開版 | 公開 npm の `verdaccio` 6.11.6（dist-tag `latest-6`）の tarball、`@verdaccio/auth` 8.1.11、`@verdaccio/config` 8.4.3、`@verdaccio/middleware` 8.2.5 |
| 7.x | v7.0.0 の `@verdaccio/*` の build。公開 npm の dist-tag `latest` は 7.2.1 で、7.2.1 は読んでいない |

#### 12.9.3 読取りで確かめた事（実動作は未確認）

| 項目 | 6.11.6 | v7.0.0 |
|---|---|---|
| token 発行 | `POST /-/npm/v1/tokens`。`req.remote_user.name` と body の `password` で `auth.authenticate`、`storage.saveToken`（`build/api/endpoint/api/v1/token.js` 53〜86 行）。route に `add_user` は無い | 同じ path。`remote_user.name` と body の `password`（`api/build/v1/token.js` 42〜53 行） |
| Basic で token route を呼ぶ | `remote_user` が立つ（`@verdaccio/auth` 8.1.11。legacy は `auth.js` 359〜398 行、JWT 設定は 317〜341 行） | 401 になる（`auth.js` 371〜381、427〜435 行）。Basic の素通しは login の path だけ |
| Web UI の token で token route を呼ぶ | 既定（legacy）では 403。`security.api.jwt` の設定の時は受ける | 既定でも JWT 設定でも Bearer で受ける |
| token route の 2FA | route に OTP の処理は見当たらない | scope `auth` の `requireOtp` が掛かる（`api/build/index.js` 48〜52、76 行）。`flags.tfa` の既定は false |
| Web login route の 2FA | 読んだ範囲に記述無し | `web/build/api/user.js` に OTP の処理は見当たらない |
| `X-Powered-By` | `config.user_agent` が在る時だけ `getUserAgent` の値（`build/api/index.js` 42〜46 行）。無い時は header を出さない | `getUserAgent(config.user_agent)` の値（`middleware` の `user-agent.js` 6 行） |
| Web UI の公開設定 | `ui-options.js` と HTML に `version`・`flags`・`login` を載せる（`middleware` 8.2.5 の `ui-options.js` 24、40〜42、65〜70 行、`render-web.js` 70〜84 行）。`web.enable` が false の時は配線されない（`build/api/index.js` 65 行） | `ui-options.js` と HTML に載せる（`render-web.js` 71〜85 行）。`version`（`ui-options.js` 39 行）と `login`（24 行）は読んだ。`flags` の行は読んでいない |
| 公開設定を匿名で取れるか | `Authorization` が無い要求を `webUIJWTmiddleware` は止めない（`auth.js` 490 行） | 同じ。匿名の `remote_user` を立てて通す（`auth.js` 530〜533 行） |

- `getUserAgent` は、設定が `true` か未指定の時 `name/version`、文字列の時その文字列、`false` の時 `hidden` を返す（`@verdaccio/config` の `agent.js`）。config の constructor は、`user_agent` が未定義の時 `getUserAgent(false)` を入れる（8.4.3 の `config.js` 79〜81 行、v7.0.0 の `config.js` 68〜70 行）。
- v7.0.0 の `requireOtp`: `flags.tfa` が off、利用者が未設定、登録が pending の時は何も求めない。求める時は `npm-otp` header。無い・誤りの時は 401、`WWW-Authenticate: otp`、`npm-notice`（`require-otp.js` 37〜66 行）。

#### 12.9.4 事前の判別についての帰結

- `X-Powered-By` は設定で任意の文字列・`hidden` になるので、版の判別の根拠にしない。
- Web UI の公開設定の `version` は、Web UI が有効な時だけ取れる。API の認証の設定（legacy か JWT か）は、読んだ範囲の公開設定に載らない。
- 読んだ範囲では、token 発行の認証方式を確実に判別できる公開の endpoint は見つかっていない。

#### 12.9.5 候補

| 項目 | 候補 |
|---|---|
| 認証方式の指定 | registry の登録情報に「token 発行の認証方式」を 1 項目持つ。値は `basic` と `web-login`。指定した方式だけを 1 回試す。失敗しても他の方式を試さない |
| `basic`（6.x） | `Authorization: Basic` を付けて `POST /-/npm/v1/tokens` へ `{password, readonly:false, cidr_whitelist:[]}` を 1 回送る |
| `web-login`（7.x） | `POST /-/verdaccio/sec/login` → 返った Web token を Bearer に付けて `POST /-/npm/v1/tokens`。Web token は発行の後に捨てる |
| 保存する物 | token route が返した token だけ。password と Web token は保存しない |
| 使わない経路 | `PUT /-/user/...`（12.3）、signup の route |
| 失効 | 登録コマンドは失効の要求（`DELETE`）を自動では送らない（5.6 の N-9 と同じ扱い） |
| 2FA | 401 と `WWW-Authenticate: otp` を受けた時は、5.5 に合わせて `failed`（`otp_unsupported`）にする。OTP の手入力の欄は足さない。Sam の方針「公式の要求に従う」が `npm-otp` の入力を足す意味なら 5.5 を変える必要が在り、Sam の決定が要る（Q-G） |

#### 12.9.6 未確認と、Sam の決定が要る事

未確認:

- 7.2.1 の挙動。
- v7.0.0 の公開設定に `flags` が載るか。static の namespace の完全な path。
- `remote_user` が匿名のまま token route へ POST した時の結果。
- legacy の token が password の変更の後に使えるか。`security.api.jwt.sign` の期限の既定値。
- auth plugin を差し替えた registry での挙動。
- auth-and-writes の利用者の publish 時の OTP。利用の側（#106 3.9 の U-4）は「OTP の中継を足さない」と決めているので、2FA の要求が返る利用者の publish は失敗になると見るが、実の registry で確かめていない。
- 実の registry での動作は、どれも確かめていない。

Sam の決定が要る事:

- Q-D: 認証方式を設定項目で指定する候補を採るか。Web UI の公開設定の `version` を補助に使うか。
- Q-E: 6.x の legacy の token は name・password を AES で暗号化して含む（`@verdaccio/auth` 8.1.11 の `utils.js` 66〜84 行）。「raw password を保持しない」の方針に合うと扱うか。
- Q-F: 登録の解除の時も失効の要求を送らない、で良いか。
- Q-G: token 発行で OTP を求められた時、`failed` にするか、OTP の入力を足して 5.5 を変えるか。
