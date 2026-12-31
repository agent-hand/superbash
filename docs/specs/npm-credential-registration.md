# npm 個別資格情報登録と Granular Token 発行 詳細仕様書

> **改訂（2026-12-31。12.0.2 の範囲は Sam の承認済み、実の provider は未検証）**: 12 章は、区分 Private Registry の登録の仕様である（Sam 技術案の具体化。Board の指示 `bb-i7x5qo`、送り主 sam-http。以前の指示 `bb-d7lctt`・`bb-rossry`・`bb-3sfbb5`・`bb-9d26m7`・`bb-x4ls8e`・`bb-04thso` の調査を根拠に含む）。指示 `bb-2y2f71`（送り主 sam-http）の最終レビューで、Sam が 12.0.2 の範囲を承認した（Sam の技術決定で、本人の決定・ADR では無い。実の provider では未検証）。1〜11 章の本文は変えていない。現行の読み方（既決・承認済みの技術決定・対象外の未決・履歴の区分）は 12.0 に示す。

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
- npmjs.com 以外の registry。現行の `npm publish` の、他の registry への実行仕様は変えない（図 6.1）。注記（指示 `bb-qkrhdk` の照合）: この行は、区分 npmjs だけを扱った初版の範囲である。区分 Private Registry の登録は、ADR 0002 の D3・D10（PR #170 に在る。未 merge）に基づいて 12 章で扱う。 この記述は、区分 Private Registry については履歴で、現行の契約では無い（12.0.4）。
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
  - 注記（指示 `bb-qkrhdk` の照合）: 上の宣言と「初期画面に欄は無い」「接続先の固定」は、区分 npmjs だけの初版の形である。区分 Private Registry の時の接続先は、初期の入力の `registry` で受ける（12.13・12.14）。PR #184（`89c60b0`）の manifest は、title が「npm レジストリ接続」で、`fields` に `registryType`（select）と `registry`（型の指定なし。schema の既定は text）を持つ。env・npm の設定 file・host の `.npmrc` を読まない点は、どちらの区分でも同じである（ADR 0002 の D1）。 この記述は、区分 Private Registry については履歴で、現行の契約では無い（12.0.4）。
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

## 12. 第 3 版の改訂: Private Registry の登録（Sam 技術案の具体化。12.0.2 の範囲は Sam の承認済み、実の provider は未検証）

> 状態: 12.0.2 の範囲は Sam の承認済み（2026-12-31、指示 `bb-2y2f71`、送り主 sam-http。Sam の技術決定で、本人の決定・ADR では無い）。実の provider は未検証。Board の指示 `bb-i7x5qo`（送り主 sam-http）の Sam 技術案を具体化した物である。1〜11 章の本文は変えていない。この章の以前の版（経路 A・B の比較、Web token を保存する案、認証方式を常に設定で指定する案）は、この版が置き換える。以前の本文は commit `7635708` に在る。根拠は公開 npm の tarball と公式の source・文書の読取りだけで、実の registry への要求、ログイン、token の発行は 1 件も行っていない。

### 12.0 現行の読み方（既決・承認済みの技術決定・対象外の未決）

> 指示 `bb-8z6xq0`（送り主 sam-http）の整理である。12 章を 1 つの仕様として読む為の区分である。指示 `bb-2y2f71`（送り主 sam-http）で、12.0.2 の範囲は Sam の承認済みになった（実の provider は未検証）。本人の決定は足していない。12.1 より後の節は根拠と細目である。この節と食い違う所は、この節が優先する。

#### 12.0.1 既決（本人の決定。この章の承認を待たない。提案では無い）

| # | 既決 | この章の該当 |
|---|---|---|
| K1 | npm の登録は、区分 npmjs と区分 Private Registry を扱う | 12.13・12.14 |
| K2 | どちらの区分を使うかは、設定で指定する | 12.14 の `registryType` |
| K3 | マシン上の情報・`.npmrc`・環境変数・CLI を使わない | 12.13 |
| K4 | 利用者による Token の手入力は禁止 | 12.10・12.13 |
| K5 | 既存の登録の UI と共通 I/F を使う | 12.13 |
| K6 | Private Registry は URL を入力で受ける | 12.3 の P1・12.13 |
| K7 | 資格情報の保存のキーは、接続元のキーと最上位の command 名だけ。同じ接続元と同じ `npm` で、2 つの資格情報は併存しない | 12.0.2 の「保存」「再登録」 |

出所: K1〜K6 は Board の指示 `bb-qkrhdk` の確定事項と ADR 0002（PR #170 に在り、未 merge）。K7 は ADR 0001 と `credential-key.md`。

#### 12.0.2 既存実装との対応（Sam の承認済みの技術決定。検証は合成の範囲だけで、実の provider は未検証。本人の決定では無い）

承認（指示 `bb-2y2f71`、送り主 sam-http。`41bab52` の技術候補に対する Sam の最終レビュー）: Sam が次を承認し、固定した。既存の登録の入口、`registryType`・`registry`、3 つの版の完全一致だけ、server の発行した opaque な token、型（`kind: "private-registry"`・`registry`・`token`・`expiresAt: null`。期限不明で、無期限の保証では無い）。区分 Private Registry の 2FA の `issue_failed`、非 loopback の http の拒否（https と、loopback の fixture だけが例外）、2048 文字の上限は、現行の技術条件として維持する。これは Sam の技術決定で、本人の決定・ADR（12.0.1）とは分ける。実の provider では未検証である。

照合の対象は、PR #184 の head `89c60b0`（`packages/commands/src` と `.manifest` は、固定候補 `45e28026` と差が無い）と、#104 の試験 `2726b50` である。実の registry では 1 件も確かめていない。

| 項目 | 現行の技術条件（Sam の承認済み） | 節 |
|---|---|---|
| 入口 | 既存の `npm credential register` の `begin`・`resume` | 12.13 |
| 区分の指定 | 初期の画面の select `registryType`（`npmjs`・`private-registry`）と、text `registry` | 12.14 |
| 区分 npmjs で URL が在る時 | `bad_request` で断る | 12.14 |
| URL の受理 | https と、host が `127.0.0.1`・`localhost`・`[::1]` の http だけ。他の http と、2048 文字を超える URL は断る | 12.13 |
| 対応する版 | `version` が 6.11.6・7.0.0・7.2.1 のどれかと完全に一致する時だけ。他は版が不明で失敗。6 系・7 系の全体への対応は謳わない | 12.3・12.4・12.8 |
| 認証の入力 | 追加入力の `username`（text）と `password`（password）。Token・OTP の欄は無い | 12.13 |
| 手順 | 版の読取り → 標準の処理を 1 回 → whoami の検査。他の方式へ切り替えない。別の origin への redirect に従わない | 12.3〜12.5 |
| 結果の型 | `kind: "private-registry"`、`registry`、opaque な `token`、`expiresAt: null` | 12.5.3 |
| 保存 | 共通側が `put(scope, command_name, credentials)` で保存し、`get(scope, command_name)` で引く。`command_name` は最上位の `npm`。`completed` の `target`（registry の URL）と区分は、保存のキーに入らない | ADR 0001、`credential-key.md` |
| 失敗の `reason` | 12.7 の「現行の技術的挙動」。2FA の要求は `issue_failed` | 12.7 |
| token の扱い | 発行元の opaque な token のまま。復号しない。平文を取り出さない | 12.11 の Q-E |

- 保存の照合で読んだ物: `credential-key.md`（`origin/develop`）の「保存キーの command 名」と、`origin/integration/80-09-npm-registration` の `packages/superbash/src/credential.rs` の `put`（97 行）・`get`（118 行。引数は `scope` と `command_name`）。
- 併存（既決。ADR 0001。指示 `bb-kwumba`、送り主 sam-http）: 同じ接続元で区分 npmjs と区分 Private Registry の両方を登録する時、キーは同じ `(scope, npm)` で、2 つは併存しない。保持するのは 1 件である。
- 再登録（共通側の現行の挙動。`origin/integration/80-09-npm-registration` の `2b12b42` の原文の読取りで、この改訂で機能は足していない）: 新しい登録が `completed` で終わった時だけ、共通側が `put` を 1 回呼び、同じキーの 1 件を置き換える。失敗と取消の時は `put` へ進まないので、既存の 1 件はそのまま残る。
  - `packages/superbash/src/mcp/registration.rs` の `apply`: 保存の材料（`StoreJob`）を返すのは `Step::Completed` の分岐だけで、走行中に取消・期限切れになった時と、`password` 型で受けた値を `credentials` に入れた応答の時は返さない（862〜885 行）。`Step::Failed` と error は保存へ進まない（806〜808 行）。取消（`cancel`、946〜955 行）は記録を `cancelled` で終わらせる。
  - `packages/superbash/src/credential.rs` の `store_project`: 一時 file を書いてから `rename` で置き換える。途中で失敗した時は一時 file を消し、既存の record は書き換えない（143〜182 行）。
  - 同じ file の試験は、同じ project・同じ command の 2 回目の `put` の後、record が 1 つで、値が後の物である事を見ている（361〜365 行）。取消の後に `put` が呼ばれない事は `register_v12_internal_tests.rs` の試験（449 行〜）が見ている。この文書の作業では、これらの試験を実行していない。
  - 区分 Private Registry の登録を通した再登録（npmjs の後に Private Registry、またはその逆）の試験は、読んだ範囲に無い。

#### 12.0.3 今回の対象外の未決（決めていない。足していない）

- 対応の範囲を 3 つの版より広げるか（Q-H）。
- 明示の設定・方式の選択の I/F（12.6、Q-I）。
- 個別の製品名を設定・型・表示に入れる事。入れていない（ADR 0002 の D10）。
- 5.8 に無い 4 語（`registry_invalid`・`version_unknown`・`auth_failed`・`verify_failed`）を 5.8 へ足すか（12.7）。指示 `bb-2y2f71` は、この点に触れていない。
- 他の追加の設定。今回の対象外である（指示 `bb-2y2f71`）。
- 型を 6 章と PR #170 の本文へ反映する時期。#106 への固定の型の連携は Sam が行う（指示 `bb-2y2f71`）。Q-B・Q-C（引継ぎ文書）。
- 登録の解除と、発行済みの token の失効（revoke）。今回の認証の設定の仕様に要らない別の未決で、足していない（Q-F）。

以前この一覧に在った 2 点は、指示 `bb-kwumba`（送り主 sam-http）で外した: 同じ接続元での 2 つの区分の併存（既決。12.0.1 の K7、12.0.2 の「併存」）と、legacy の token を opaque のまま保管へ渡す事（技術方針として良い。12.11 の Q-E）。

指示 `bb-2y2f71`（送り主 sam-http）で外した物: 2FA の `reason`（`issue_failed` を維持。12.7）、非 loopback の http の拒否と 2048 文字の上限（現行の技術条件として維持。12.13）、型と `expiresAt: null`（旧 Q-J・Q-K。12.5.3 の型で確定）。どれも Sam の技術決定で、本人の決定・ADR では無い。

#### 12.0.4 履歴として読む記述（現行の契約では無い）

- 1.2 の「npmjs.com 以外の registry」を対象外とする行と、4 章の、初期の画面に欄が無い・接続先を固定する記述: 区分 npmjs だけの初版の記述である。区分 Private Registry については履歴である。
- 12.2・12.5 の「6 系・7 系」: 処理の呼び名である。「先頭の数で処理を選ぶ」は以前の案である。
- 12.6 の明示の設定: 未合意の候補で、現行の手順に入っていない。
- 12.7 の以前の表の「5.5 の `otp_unsupported` に合わせる」: 12.7 の照合で置き換えた。
- 12.12 の「行っていない事」と、12.13・12.14 の作業の割当ての文（#104・#49・#182・#183 が何を作るか）: 各指示の時点の記録である。
- 12.1 より後の節に残る「候補」「技術案」「技術候補」「未合意」「承認の後に」の語: 指示 `bb-2y2f71` より前の記録である。12.0.2 の範囲は Sam の承認済みで、12.0.3 の未決はそのままである。

### 12.1 範囲と位置づけ

- 区分 Private Registry の登録で、ID と password を受けて、server の発行した token を得る手順の候補である。最初の検証の対象は Verdaccio である（ADR 0002 の D10。公開の設定・型・表示に製品名は入れない）。
- この章の 12.0.2 の範囲は、Sam の承認済みの技術決定である（指示 `bb-2y2f71`）。本人の決定・ADR では無く、ADR には書いていない。実の provider は未検証である。
- 改訂（指示 `bb-81wwkt`、送り主 sam-http。レビューの指摘の 4 点だけ）: token 発行の成功応答の key と型（12.5.1）、成功した token の whoami の検査（12.5.2）、Private Registry の credential の型の案（12.5.3）、registry の base path からの URL の解決（12.4.1）。この 4 点の他は変えていない。
- 明示の設定の I/F（12.6）は未合意で、候補として書いている。
- 1〜11 章は区分 npmjs の登録の仕様である。区分 Private Registry については、既決（12.0.1）が 1〜11 章の古い記述より優先し、その古い記述は履歴である（12.0.4）。この章の承認済みの範囲（12.0.2）を 5〜7 章へ反映する時期は決まっていない。それまで、区分 npmjs の契約は 1〜11 章のままである。

### 12.2 Sam 技術案の要点（指示 `bb-i7x5qo`）

- 通常は、Registry URL と同じ origin の公開の `GET /-/static/ui-options.js` から `version` をデータとして読む。JS として実行しない。
- 読んだ版で、標準の 6 系・7 系の処理を内部で選ぶ。根拠は、読取りで確かめた 6.11.6・7.0.0・7.2.1 である。 現行の技術候補は、この 3 つの版と完全に一致する時だけ処理を選ぶ（12.0.2）。「系」は処理の呼び名で、6 系・7 系の全体への対応を意味しない。
- 明示の設定が要るのは、Web UI が無効、版が不明、非標準の構成の時だけである。
- 認証の失敗から他の方式を試さない。
- ID と password を入力で受ける。server の発行した token を自動で取得する。
- 既存の OTP の手入力は禁止。
- Web token と password は破棄する。保存するのは opaque な token だけである。
- 既存のアカウントだけを対象にする。利用者を作らない。
- 版から設定までは判別できないので、非標準の構成・2FA などは失敗を明示する。
- 対応の宣言は、実証した範囲に限る。

### 12.3 手順の候補

| 段階 | 内容 | 失敗の時 |
|---|---|---|
| P1 | registry の URL（設定のフローで受ける。ADR 0002 の D3・D10）、ID、password を受ける | — |
| P2 | 版を読む（12.4）。明示の設定（12.6）は未合意で、現行の技術候補には無い | 版を読めない時は `failed`。認証の要求は 1 件も送らない |
| P3 | 読んだ `version` が 6.11.6・7.0.0・7.2.1 のどれかと完全に一致する時だけ、標準の処理を 1 つ選ぶ（12.5。6.11.6 は 6 系の処理、7.0.0・7.2.1 は 7 系の処理） | 一致しない時は `failed`（版が不明） |
| P4 | 選んだ処理を 1 回だけ行う | `failed`。他の方式を試さない（12.7） |
| P5 | token 発行の route が返した token（12.5.1）を Bearer に付けて、whoami の検査（12.5.2）を 1 回行う。通った時だけ、その token を登録の資格情報（12.5.3）にする | `failed`。何も保存しない |
| P6 | password と Web token を破棄する。失敗の時も同じである | — |

### 12.4 版の読取り（P2）の候補

- 要求: `GET <base>-/static/ui-options.js`。`<base>` は registry の base の URL である（12.4.1）。registry の URL の path の prefix を捨てない。`Authorization` を付けない。ID・password を送らない。
- 本文の扱い: 文字列として読む。`window.__VERDACCIO_BASENAME_UI_OPTIONS=` で始まり `;` で終わる形の時だけ、間の部分を JSON として解析し、`version` の文字列を取り出す。script として評価しない。
- 版が不明と扱う時: 200 で無い、形が合わない、JSON として解析できない、`version` が文字列で無い、空文字、6.11.6・7.0.0・7.2.1 のどれとも完全には一致しない（12.0.2。以前の文は「先頭の数が 6 でも 7 でも無い」で、履歴である）。
- 別の origin への redirect には従わない（12.4.1）。
- `X-Powered-By` は、版の判別の根拠にしない。設定で任意の文字列・`hidden` になる（12.9）。

#### 12.4.1 registry の base path からの URL の解決（候補）

以前の版は、版の GET を registry の URL の origin の直下へ送る形で、path の prefix を捨てていた。次へ改める。

- `<base>` は、設定のフローで受けた registry の URL から query と fragment を除き、path の末尾が `/` で無い時は `/` を足した物である。例: `https://host.example/npm` の `<base>` は `https://host.example/npm/`。
- この章の要求の宛先は、どれも `<base>` に相対の path（先頭に `/` を付けない）を繋いで作る: `-/static/ui-options.js`、`-/verdaccio/sec/login`、`-/npm/v1/tokens`、`-/whoami`。12.5 の表の `/-/…` は、この相対の path を指す。
- 作った URL の origin は、registry の URL の origin と同じである。応答の本文の値（`ui-options.js` の `base` など）を、宛先の決定に使わない。
- 別の origin への redirect には、どの要求でも従わない。その時は `failed` とし、ID・password・Web token・token を別の origin へ送らない。
- 読取りの根拠: 公開設定の `base` は `getPublicUrl(config.url_prefix, …)` の値で、`combineBaseUrl` が `wrapPrefix(prefix)` を host の URL に繋ぐ（`@verdaccio/url` 13.1.11・14.0.0-next-9.53 の `build/index.js`。前者は `@verdaccio/middleware` 8.2.5、後者は 9.0.0-next-9.53 の依存）。`wrapPrefix` は、空で無い prefix の前後に `/` を補う。registry が、公開の URL に path の prefix を持つ構成を想定している事の根拠である。
- 未確認: server が各 route を `url_prefix` の下で受けるか、reverse proxy が prefix を除くかは読んでいない。`VERDACCIO_PUBLIC_URL` の設定の時の挙動と、実の registry での動作も確かめていない（12.11）。

### 12.5 標準の処理（P3・P4）

| 系 | 処理 | 読取りの根拠 |
|---|---|---|
| 6 系 | `Authorization: Basic`（ID と password）を付けて、`POST /-/npm/v1/tokens` へ `{password, readonly:false, cidr_whitelist:[]}` を 1 回送る | 6.11.6 は、legacy の設定でも JWT の設定でも、Basic で `remote_user` が立つ。token の route は `remote_user.name` と body の `password` で `authenticate` を呼ぶ |
| 7 系 | `POST /-/verdaccio/sec/login` へ `{username, password}` を 1 回送る。返った Web token を Bearer に付けて、`POST /-/npm/v1/tokens` へ同じ body を 1 回送る。Web token は、その後に破棄する | 7.0.0 は、token の route への Basic が 401 になり、Web token の Bearer は既定でも JWT の設定でも受ける。7.2.1 の token の route は 7.0.0 と挙動の差が無い（差分は 12 行で、lodash の除去） |

- 表の「6 系」は 6.11.6、「7 系」は 7.0.0・7.2.1 を指す。他の版には、どちらの処理も行わない（12.0.2）。
- どちらの処理も `PUT /-/user/org.couchdb.user:<name>` と signup の route を呼ばない（12.10）。読んだ token の route と Web login の route に、`add_user` の呼出しは無い。
- token の route の成功応答の key と型は 12.5.1 に固定する。
- 登録コマンドは、失効の要求（`DELETE`）を自動では送らない（5.6 の N-9 と同じ扱い）。whoami の検査（12.5.2）で失敗した時も同じである。

#### 12.5.1 token 発行の成功応答（読取りで固定）

`POST -/npm/v1/tokens` の成功の時、route は次の object を `normalizeToken` に通して返す（6.11.6 は `build/api/endpoint/api/v1/token.js` 89〜96 行。7.0.0・7.2.1 は `@verdaccio/api` の `build/v1/token.js` の `route.post` の中）。

| key | 型 | 値 | 6.11.6 | 7.0.0 | 7.2.1 |
|---|---|---|---|---|---|
| `token` | string | 発行した token の本体。server は mask した値だけを保存する（7.0.0・7.2.1 の source の注記） | 在る | 在る | 在る |
| `user` | string | 認証した利用者名 | 在る | 在る | 在る |
| `key` | string | token の識別子（7.0.0・7.2.1 は `generateRandomHexString(16)` の値） | 在る | 在る | 在る |
| `cidr` | array | 要求の `cidr_whitelist` | 在る | 在る | 在る |
| `readonly` | boolean | 要求の `readonly` | 在る | 在る | 在る |
| `created` | string | 作成の時刻。`new Date(created).toISOString()` の形 | 在る | 在る | 在る |
| `cidr_whitelist` | array | `cidr` と同じ値、無ければ `[]` | 無い | 在る | 在る |

- 期限の key は、3 つの版のどれにも無い。応答から token の期限は分からない。
- 7.2.1 の `@verdaccio/config` の既定は `security.api = { legacy: true }` で、API の token の署名の期限の既定は、この既定の中に無い（`build/security.js` 3〜9 行）。JWT を設定した時の期限は読んでいない（12.11）。
- 7.0.0・7.2.1 は、`readonly` が boolean で無い時と `cidr_whitelist` が配列で無い時に `BAD_DATA` を返す。granular の指定（`packages`・`scopes`・`orgs` など）は、警告を記録して無視する。6.11.6 の同じ検査は、今回は読めていない。
- status: 7.0.0・7.2.1 の成功の経路と、7.2.1 の `final` middleware（`final.js` 7〜40 行）に、status を設定する行は無い。Express の既定の 200 と読めるが、実動作は確かめていない。`Cache-Control` は付く。
- 【提案】登録の側は、status が 2xx で、本文が JSON の object で、`token` が空で無い文字列の時だけ、成功とする。それ以外は `failed`。使う key は `token` だけで、他の key は保存しない。`token` の中身を解析しない（opaque）。

#### 12.5.2 成功した token の whoami の検査（以前の案を戻す）

以前の版（commit `7635708` の 419 行）に在った検査を戻す。

- 要求: `GET -/whoami`（`<base>` に相対。12.4.1）。`Authorization: Bearer <12.5.1 の token>` を付ける。1 回だけ送る。読取りだけの要求である。
- 読取りの根拠: 3 つの版とも、path は `/-/whoami`（`USER_API_ENDPOINTS.whoami`）で、`remote_user.name` が在る時は `{ "username": <name> }` を返し、無い時は `getUnauthorized`（401）を返す（6.11.6 の `build/api/endpoint/api/whoami.js`、7.0.0・7.2.1 の `@verdaccio/api` の `build/whoami.js`）。
- 【提案】通る条件: status が 2xx で、本文が JSON の object で、`username` が文字列で、入力の ID と完全に一致する。大文字・小文字の変換と前後の空白の除去はしない。
- 通らない時（401、400、その他の status、形が合わない、利用者名の不一致、別の origin への redirect）は `failed`。何も保存しない。他の方式を試さない（12.7）。
- この時、発行済みの token は server の側に残る。登録コマンドは、自動の失効の要求を足さない（12.5）。
- 未確認: 発行した token を Bearer に付けた whoami が、実の registry で利用者名を返す事（以前の版の U-6。12.11）。

#### 12.5.3 Private Registry の credential の型（Sam の承認で確定。指示 `bb-2y2f71`）

利用の側（#106、PR #170 の `npm-credential-use.md`）は、3.4 で 6 章の型をそのまま根拠にし（U-9）、12.12.2 で「型と項目は #101 と共通の I/F で決める。この節は型を確定しない」としている。区分 Private Registry の型が無いと、利用の側へ渡せない。次の型で確定した（指示 `bb-2y2f71`、送り主 sam-http。Sam の技術決定で、本人の決定・ADR では無い。実の provider は未検証）。

```ts
type PrivateRegistryCredentials = {
  kind: "private-registry";   // 技術案（指示 `bb-5z9lcy`）。製品の固有名を入れない（ADR 0002 の D10）
  registry: string;           // 登録した registry の base の URL（12.4.1 の <base>）
  token: string;              // server の発行した token（12.5.1 の token）。opaque。秘密
  expiresAt: string | null;   // provider が返した期限の事実だけ。返さない時は null（期限不明。無期限の保証では無い）
};

type NpmCredentials = NpmjsGranularCredentials | PrivateRegistryCredentials;  // kind で分ける
```

- `NpmjsGranularCredentials` は、6 章の現行の型（`kind: "granular"`）をそのまま指す。npmjs の GAT の型と、期限を必須とする決まり（6 章の N-2）は変えない。この案は、それと分けた別の variant である。
- 入れる物は、provider の事実だけである: registry、server の発行した opaque な token、期限。`targetType`・`targetName`・`permission`・`expiresInDays` は入れない（token の route は対象・権限の指定を受けず、期限を返さない。12.5.1）。
- 12.5.1 の応答に期限の key は無いので、今の読取りの範囲では `expiresAt` は常に `null` になる。登録の側は、期限を推定で作らない。
- 秘密: password と Web token は入れない（保存しない。12.3 の P6）。`token` は server の発行した opaque な token としてだけ扱う。
- 利用の側への境界: 利用の側は `kind` で分け、`registry` との一致の検証（ADR 0002 の D4）と `token` の Bearer の付与に、この 3 項目だけを使う。host の認証への fallback は無い（D1・D9）。
- 【確定】（技術案は指示 `bb-5z9lcy`、確定は指示 `bb-2y2f71`。どちらも送り主 sam-http。12.11 の旧 Q-J・Q-K）:
  - `kind` の値は `"private-registry"` とする。製品の固有名を入れない。
  - `completed` の `target`（7.1）は、正規化済みの registry の URL（12.4.1 の `<base>`）とする。対象の内容としてだけ使う。保存のキーと lookup には使わない（ADR 0001）。
  - provider が期限を返さない時は `expiresAt: null` とする。意味は「期限不明」で、無期限の保証では無い。
  - npmjs の GAT の期限を必須とする決まり（6 章の N-2）は変えない。
- #106 への型の引渡し: 利用の側（#106、PR #170）へ渡す区分 Private Registry の型は、この節の `PrivateRegistryCredentials` である。PR #170 の 12.12.2 が「#101 と共通の I/F で決める」とした型に当たる。6 章と PR #170 の 3.4 の本文は、この改訂では変えていない。#106 への固定の型の連携は Sam が行う（指示 `bb-2y2f71`）。

### 12.6 明示の設定（未合意の候補）

> この節は候補である。I/F は合意されていない。

- 要る時: Web UI が無効、版が不明、非標準の構成（12.2）。
- 候補: registry の登録情報に「token 発行の認証方式」を 1 項目持つ。値は `basic`（6 系の処理）と `web-login`（7 系の処理）。指定が在る時は、版を読まずに、その方式だけを 1 回行う。
- 決まっていない事: 項目の名前・値・置き場、設定のフローでの聞き方、指定と読んだ版が食い違う時の扱い。
- 現行の技術候補（PR #184）に、この設定は無い。版が不明の時は失敗とし、別の方式へ切り替えない（12.13）。方式の選択の項目は、合意が在るまで足さない。

### 12.7 失敗の扱い

| 状況 | 扱い |
|---|---|
| 版を読めない（Web UI が無効、形が合わない、3 つの版と一致しない） | `failed`（版が不明）。認証の要求は送らない |
| 401・403、その他の認証の失敗 | `failed`。他の方式を試さない。何も保存しない |
| 401 と `WWW-Authenticate: otp`（2FA の要求） | `failed`。OTP の入力の欄は足さない。`reason` は下の「2FA の `reason`」 |
| 非標準の構成（auth plugin の差替えなど）で、標準の処理が通らない | `failed`。版からは事前に判別できない |

区分 Private Registry の 2FA の要求の `reason` は、`issue_failed` を維持する（指示 `bb-2y2f71`、送り主 sam-http。現行の技術条件）。5.8 へ反映する時期と、5.8 に無い語を足すかは決まっていない。

現行の技術的挙動（PR #184 `89c60b0` の `register.ts`。検証は合成の試験の範囲。本人の決定では無い）: URL を受理できない時は `registry_invalid`、版を読めない時は `version_unknown`、7 系の Web login が通らない時と 6 系で ID に `:` が在る時は `auth_failed`、token の発行が 2xx で無い時と応答に `token` の文字列が無い時は `issue_failed`、whoami が通らない時は `verify_failed`。6 系の password の誤りと 2FA の要求は、token の発行の失敗として `issue_failed` になる。`registry_invalid`・`version_unknown`・`auth_failed`・`verify_failed` は 5.8 の 9 語に無く、5.8 へ足すかは未合意である。

2FA の `reason`（指示 `bb-8z6xq0` の照合。製品は変えていない）:

- 既存の公開の語（区分 npmjs。`register.ts` @ `89c60b0`）: `otp_unsupported` は、発行が OTP を求めた応答に `authUrl`・`doneUrl` の文字列が無い時に返る（222 行）。`otp_failed` は、OTP を付けた再送が再び OTP を求めた時に返る（220 行。5.5）。422 行も `otp_failed` を返す。
- 固定の期待値（`packages/commands/tests/npm-register.test.js` @ `45e28026`）: 12 行の `REASONS` は 5.8 の 9 語で、89 行が `failed` の `reason` をこの 9 語に限る。394 行が `otp_failed`、412 行が `otp_unsupported` を期待値にしている。どれも区分 npmjs の試験である。
- 区分 Private Registry の試験（#104。`npm-private-register-*.test.js` と helper の C4）は、`reason` の値を期待値にしていない。2FA の場合（P-N13）は、`failed` である事と、秘密を出力・file に残さない事を見る。
- 絞った候補: 製品を変えない条件では `issue_failed`（現行の挙動。既存の語を、発行の失敗として使う）。`otp_unsupported` を区分 Private Registry に使うと、既存の意味（OTP を求めた応答に Web の認証の URL が無い）を広げ、製品の変更も要るので、この改訂では採らない。`otp_failed` は OTP を送った後の失敗の語で、OTP を送らないこの経路には当たらない。指示 `bb-2y2f71`（送り主 sam-http）で、この `issue_failed` を現行の技術条件として維持する事になった（Sam の技術決定。本人の決定では無い）。

### 12.8 対応の宣言

- 宣言できる範囲は、実証した範囲に限る（指示 `bb-i7x5qo`）。
- 現在の根拠は、6.11.6・7.0.0・7.2.1 の source の読取りだけである。実の registry での動作は 1 件も確かめていないので、今は対応版を宣言しない。 合成の fixture の試験（#104）は、`version` がこの 3 つと完全に一致する場合を対象にしている。
- 6 系・7 系の全体への対応は謳わない。3 つの版の他の版は、版が不明として失敗にする（12.0.2）。3 つの版の完全一致だけ、は Sam の承認済みである（指示 `bb-2y2f71`）。範囲を広げるかは今回の対象外で、未決である（12.11 の Q-H）。

### 12.9 根拠（読取り。実動作は未確認）

読んだ物:

| 呼び名 | 読んだ物 |
|---|---|
| 6.11.6 | 公開 npm の `verdaccio` 6.11.6（dist-tag `latest-6`）の tarball、`@verdaccio/auth` 8.1.11、`@verdaccio/config` 8.4.3、`@verdaccio/middleware` 8.2.5 |
| 7.0.0 | v7.0.0 の `@verdaccio/*` の build |
| 7.2.1 | 公開 npm の `verdaccio` 7.2.1（dist-tag `latest`）と `@verdaccio/{api,auth,config,core,middleware,server,web}` 9.0.0-next-9.53 の tarball |
| source | 6.x `54f38c67ff8a0dc534c795c7894090300e63810c`、7.x `398531020f84d57b60a72634c3659397c290ba21`、master `77c62a4099c572ebc2dbe6045483e16533b1a139` の user route・auth |
| 文書 | 公式の 6→7 の移行の記事、`webLogin`・2FA・設定の文書（2026-12-31 に取得） |

確かめた事:

| 項目 | 6.11.6 | 7.0.0 | 7.2.1 |
|---|---|---|---|
| 公開設定の path | `/-/static/ui-options.js`（`render-web.js` 70 行）。本文に `version` | 同じ path（71〜85 行） | 同じ path（71 行） |
| 有効の条件 | `web.enable`（既定 true。`build/api/index.js` 65 行） | `web.enabled`、無ければ `web.enable`（既定 true） | 同左（`server.js` 81 行） |
| `version` の値 | `res.locals.app_version`、無ければ空文字 | 同左 | `options.version`、package の version、空文字の順（`server.js` 29 行） |
| 匿名での取得 | `Authorization` の無い要求を止めない（`auth.js` 490 行） | 匿名の `remote_user` で通す（`auth.js` 530〜533 行） | 7.0.0 との差分の該当の行は `isNil` の置換えだけ |
| 認証方式の公開 | 無い | 無い | `capabilities` は `provenance: true` だけ |
| token の発行 | `POST /-/npm/v1/tokens`（`token.js` 53〜86 行） | 同じ path（42〜53 行） | 同じ path（41〜52 行） |
| token の route への Basic | `remote_user` が立つ（legacy は `auth.js` 359〜398 行、JWT は 317〜341 行） | 401（`auth.js` 371〜381、427〜435 行） | 7.0.0 と同じ |
| token の route への Web token | 既定（legacy）は 403。`security.api.jwt` の設定の時は受ける | 既定でも JWT の設定でも Bearer で受ける | legacy の handler に JWT の Bearer を受ける分岐が在る（`auth.js` 431〜436 行） |
| token の route の 2FA | OTP の処理は見当たらない | scope `auth` の `requireOtp`（`api/build/index.js` 48〜52、76 行）。`flags.tfa` の既定は false | 同じ（49〜52、77 行） |
| Web login の 2FA | 読んだ範囲に記述無し | OTP の処理は見当たらない | grep で該当無し |
| `X-Powered-By` | `user_agent` の設定の時だけ付く | 常に付く | 同左 |

- `getUserAgent` は、設定が `true` か未指定の時 `name/version`、文字列の時その文字列、`false` の時 `hidden` を返す（`@verdaccio/config` の `agent.js`）。
- 7.0.0 の `requireOtp` は、`flags.tfa` が off、利用者が未設定、登録が pending の時は何も求めない。求める時は `npm-otp` header で、無い・誤りの時は 401 と `WWW-Authenticate: otp` を返す（`require-otp.js` 37〜66 行）。
- 7.2.1 の auth は、旧い形式（sealed で無い）の legacy token の認証の失敗を 401 に固定する（`auth.js` 408〜411 行）。
- 6.x の legacy の token は、name・password を AES で暗号化して含む（`@verdaccio/auth` 8.1.11 の `utils.js` 66〜84 行）。

### 12.10 使わない経路と、採らなかった案

- `PUT /-/user/org.couchdb.user:<name>`（npm の legacy login）: 使わない。6.x・master とも、認証済みの利用者名が body の `name` と一致する時だけ token を返し、それ以外は `add_user` へ進む（6.x の user route 45〜109 行、master `packages/api/src/user.ts` 148〜181、197 行〜）。先に `GET` を置いても `PUT` の条件は変わらない（指示 `bb-3sfbb5` と同じ判断）。
- signup の route: 使わない。
- Web token を登録の資格情報として保存する案: 採らない（Sam の方針。指示 `bb-x4ls8e`）。
- 認証方式を常に設定で指定する案: Sam 技術案で、版の読取りによる内部の選択に置き換えた。明示の設定は 12.6 の時だけである。
- 既存の token の手入力: 未合意で、足していない。

### 12.11 未確認と、Sam の決定が要る事

未確認:

- 実の registry での動作（どれも確かめていない）。
- 6.11.6・7.0.0・7.2.1 の他の版の挙動。
- server が各 route を `url_prefix` の下で受けるか、reverse proxy が prefix を除くか。`VERDACCIO_PUBLIC_URL` の設定の時の挙動（12.4.1）。
- 発行した token を Bearer に付けた `GET -/whoami` が、実の registry で利用者名を返す事（12.5.2）。
- token の発行の成功応答の status の実の値。6.11.6 の `readonly`・`cidr_whitelist` の検査（12.5.1）。
- 7.2.1 の Web login（`web/build/api/user.js`）の差分 81 行のうち、先頭 20 行より後。
- `remote_user` が匿名のまま token の route へ POST した時の結果。
- legacy の token が password の変更の後に使えるか。`security.api.jwt` を設定した時の token の期限。
- auth plugin を差し替えた registry での挙動。
- auth-and-writes の利用者の publish の時の OTP（利用の側は #106）。
- `PUT /-/user/.../-rev/<rev>` の route の定義（使わない経路なので、採否に影響しない）。

Sam の決定が要る事:

- Q-E: 6.x の legacy の token は、name・password を AES で暗号化して含む（12.9）。【技術方針】（指示 `bb-8z6xq0`・`bb-kwumba`、送り主 sam-http。`bb-kwumba` で「技術方針で良い」とされた。本人の決定・ADR では無い）: この token は server が発行した物で、合意済みの登録の手順で取得すべき credential そのものである。発行元の opaque な token のまま、共通の保管へ渡す。登録の側は、token を復号しない、token から平文（name・password）を取り出さない、password の平文を保存しない、平文を得る為の再取得をしない。保存するのは token の文字列だけである。
  - 発行元: registry の server。`POST -/npm/v1/tokens` の成功応答の `token`（12.5.1）。
  - リスク: 6.x の legacy の token は name・password を暗号化して含む（12.9）ので、保管した token は password に由来する値を持つ。token と server の側の秘密の両方が漏れた時に password が復元され得るかは、12.9 の読取りからの推測で、確かめていない。保管の秘密の扱いは共通側に依る。
  - 範囲: 読取りで確かめた 6.11.6・7.0.0・7.2.1 だけである。実の provider では 1 件も確かめていない。
  - 失効（revoke）は別の未決で、足していない（Q-F）。
- Q-F: 登録の解除の時に失効の要求を送るか。この文書の範囲は登録だけで（冒頭の「範囲」）、登録の手順は失効の要求を送らない（12.5）。解除はこの作業に要らないので、未決のまま保留する。解除・失効の I/F は足していない。
- Q-H: 対応の範囲を、読取りで確かめた 3 つの版より広げるか（先頭の数が 6 か 7 の版の全体など）。現行の技術候補・PR #184（`89c60b0`）の実装・#104 の試験（`2726b50`）は、6.11.6・7.0.0・7.2.1 と完全に一致する時だけで、他は版が不明である（12.0.2）。広げる事は今回の対象外で未決であり、広げていない（指示 `bb-2y2f71`）。
- Q-I: 明示の設定の I/F（12.6）の名前・値・置き場と、指定と読んだ版が食い違う時の扱い。 現行の技術候補には無く、足していない。
- Q-J（確定。指示 `bb-2y2f71`、送り主 sam-http。Sam の技術決定）: Private Registry の credential の型（12.5.3）。`kind` は `"private-registry"`、`completed` の `target` は正規化済みの registry の URL（対象の内容としてだけ。保存のキーと lookup に使わない。ADR 0001）。6 章と PR #170 の 3.4 の本文へ反映する時期は決まっていない。
- Q-K（確定。指示 `bb-2y2f71`、送り主 sam-http。Sam の技術決定）: 応答が期限を返さない時の `expiresAt`（12.5.1・12.5.3）。`expiresAt: null` とし、意味は「期限不明」である。無期限の保証では無い。npmjs の GAT の期限を必須とする決まりは変えない。

以前の版の問いの扱い: Q-1（ID と password の入力）・Q-D（認証方式の指定）・Q-G（OTP の扱い）は、Sam 技術案（12.2）の内容に置き換わった。Q-2・Q-3 は、Web token を保存しない方針で無くなった。Q-B・Q-C は引継ぎ文書に在り、未回答である。

### 12.12 この章で行っていない事

- 実の registry への要求、ログイン、token の発行、認可。
- 製品の code、試験の code、設定の変更。
- ADR の変更。
- 既存の token の手入力の追加。自動の失効の追加。認証の fallback の追加。
- PR #172 に含まれる、本書の他の文書（指示 `bb-81wwkt` の言う他の 8 docs）の変更。それらは #145 の確定済みの内容に依存する物で、指示 `bb-81wwkt` の改訂では変えていない。
- remote への push。

### 12.13 共通登録I/Fへの接合（Sam技術レビューの合成実装候補）

11:50以降の独立試験#104で、既存入口を使わず別のprivate登録関数を仮定した差異を解消する。ここは本人の新決定・ADRではなく、本人の既決方針（同じnpmコマンドの設定、npmjs/Private Registry、registry URL指定、ホスト情報不使用）を満たす最小の技術候補である。

- 既存の `npm credential register` と `RegistrationRequest` の `op: begin/resume`、`RegistrationStep` を使う。別の公開コマンド、別の内部関数名を試験契約にしない。
- 初期画面の通常値は既存npmjs。区分選択は既存 `select` 型の `registryType`（値 `npmjs` / `private-registry`）、Private Registry URL は既存 `text` 型の `registry`。入力は `begin(input={registryType:"private-registry",registry:"https://registry.example/npm/"})`。npmjsの既存 `begin(input={})` を互換維持し、明示 `registryType:"npmjs"` は既存npmjs経路。Private RegistryのみURL必須、初期画面へのpassword/Tokenの追加禁止。条件付き画面の新I/Fは足さない。
- Private Registryのbeginは登録URLの正規化及び既存候補の公開バージョン確認を先行、対応経路が判別できた場合だけ既存 `kind:"input"` で `username`(text) と `password`(password) の必須欄を返す。最初の追加inputで個別の認証を受けるための限定例外はGiteaと同じ既存password型の技術候補とし、他providerや全入力欄へ拡張しない。passwordはcontextへ入れず、resume(input) の秘密経路から受ける。個別コマンドが12.5の候補に従うHTTP手順を実施し、whoami照合成功時だけcompletedで12.5.3の型を返す。保存は共通側。認証失敗による別方式へのfallback・Token入力・OTP入力・host認証・外部CLIは禁止のまま。
- URLは12.4.1を維持し、userinfoは拒否、同origin・base pathを保持、redirectは追わない。非loopbackのHTTPで実passwordを送る方針は未合意のため、合成試験はloopbackだけ、実HTTPは許可とみなさない。現在の技術的挙動（PR #184 `89c60b0` の `private-registry.ts` の `privateBase`。本人の決定では無い）: https と、host が `127.0.0.1`・`localhost`・`[::1]` の http だけを受け、他の http は `registry_invalid` で断る。長さが 2048 文字を超える URL も断る。この 2 つは、現行の技術条件として維持する（指示 `bb-2y2f71`、送り主 sam-http。https と、loopback の fixture だけが例外。本人の決定では無い）。
- 公開版の6.11.6・7.0.0・7.2.1の合成fixtureを対象に、12.5.3のkind private-registry、opaque token、expiresAt:null（期限不明）、正規化registry、completed.targetは保存キーに不使用を技術候補として固定し、npmjs GATの期限必須を維持する。版不明・非標準の任意設定I/Fは未決で、今は別方式に切り替えず失敗とする。実対応範囲は実測後にのみ宣言。

#104は新しい公開/内部I/Fではなく、この既存葉のbegin/resumeの実入口に対して独立試験を作る。#49は別担当で合成実装候補を作る。既存npmjs独立21条件を維持し、実provider認証は未実証。


### 12.14 初期登録画面の選択欄の不足と最小接合（Sam技術候補）

§12.13の「既存select型」は後続の `RegistrationStep.screen` の型に限る。正式 c11f098 の `toolconfig.schema.json:175`、`config.rs FieldType` の初期manifestでは text/password のみ。`mcp/apps.rs` の初期 `screen_html_with` / `validate_submit` と後続画面のレンダリング・検証は別。後続 `registration.rs FieldKind::Select` は既に options の value/label と単一文字列選択を扱う。本人が決定した npmjs / Private Registry 区分の実入力を成立させるため、既存の単一選択契約を初期定義でも扱えるようにする。新しい本人ADR決定としては扱わない。

- #182 共通側、#183 別担当試験。初期 `register.screen.fields` の `type:"select"` に、既存後続画面と同じ `options:[{value,label}]` を宣言できる。空/不正な候補・重複値・候補外の入力は既存後続selectとの意味整合を確認した上で拒否。既存 text/password と初期 URI / submit I/F、CSP、文字列escape、秘密経路は変えない。初期multiselectや条件付き項目表示、独自Host専用手段、新MCP toolは追加しない。
- #49 manifest の区分は `registryType`、選択肢は npmjs（既定の最初の選択肢）と private-registry（表示名 Private Registry）。`registry` は任意の text 欄として表示し、説明で Private Registry 時だけ必要と示す。既存フォーム送信を維持し、private のURL未入力を個別のbeginで拒否。npmjsを選ぶ場合にはprivate URLを使用しない、空inputの既存経路は必ず維持する。現在の技術的挙動（PR #184 `89c60b0` の `register.ts`。Issue #49 の本文は Sam の技術判断として記している。本人の決定では無い）: `registryType` が `npmjs` で `registry` が空で無い時は、URL を無視せず `bad_request` で断る（`registry` が無い時と空文字の時は既存の npmjs の経路）。`registryType` と `registry` の他の key が在る入力と、2 つの値の他の `registryType` も `bad_request` である。上の「使用しない」は、この拒否を指す。password/Tokenを初期欄へ載せない。
- Hostが通常の単一select値を既存submit経路で渡せるかは実コード・合成受入で確認する。Host未検証を完了扱いしない。必要なHost作業が見つかった場合は既存Host契約との食い違いとして別途明記し、この候補で勝手に実装範囲を拡大しない。
- 初期manifest→HTML→register_submit(values)→既存葉begin、選択肢の候補外拒否、既存フォーム回帰を#183が独立検証し、#182は承認済み試験で受入。#49は実manifestと葉の通常/Private Registry両経路を完成させる。実認証・外部CLI・ホスト認証利用なし。
