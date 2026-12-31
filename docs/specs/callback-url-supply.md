# HTTP 起動時の OAuth callback URL 供給契約 詳細仕様（草案）

対象: [#144](https://github.com/agent-hand/superbash/issues/144)（#80 項目 5・全体統合のうち、callback URL の供給元だけ）。第 1 版（草案）、2026-12-31。

- 範囲: 配備者が明示した callback URL を、本体が起動の時に受け取り、`Events::new(Some(url))` へ渡すまでの契約（供給元・値の形式・検査・未設定の時の動作・配備の手順・HTTP の受入条件）。
- この文書は仕様案である。製品コード・試験コード・既存の設定は変えていない。試験は実行していない（既知の Red の再実行は #144 が禁じる）。実際の認可・実 Host・実秘密は使っていない。
- 指示: Board `bb-og3jfs`（送り主 sam-http）。
- 補訂（2026-12-31、commit `e799deb` の後）: Bantou/HTTP の境界の子の報告は本文が無かったので、同じ項目を親が `git grep`・`git show` で読み直し、2.1・2.4・2.6 を直した。直した所は、本体が読む env（`PATH`・`TMPDIR` を足した）、`with_events` の呼出しの有無（branch ごとに分けた）、token 交換の body の `redirect_uri` である。4 章以降の提案は変えていない。
- 共通 I/F: #88 `docs/specs/oauth-authorization-flow.md`（第 8 版）、#89 `docs/specs/credential-interface.md`（第 12 版）、図 `docs/specs/credential-sequence.md`。個別: `gitea-credential-registration.md`、`github-credential-registration.md`。
- ADR は未確定である。4 章以降の I/F は全て【提案】で、Sam のレビューと合意の前に固定しない（#144 の T3）。

印の意味: 【事実】は読んだコード・固定仕様・引継ぎにある事。【確定】は既存の仕様・指示が決めている事。【提案】はこの文書が足した案（未合意）。【未確定】は根拠が足りず決めていない事。

## 1. 範囲

- 含む: callback URL の供給元の比較、推す案の置き場・値の形式・検査・未設定の時の動作、起動・Host・試験の順序、受入条件。
- 含まない: `Events`・route・相関の処理（#50 PR #126 が実装済み）、個別コマンドの client の設定の置き場（Gitea の Q1、GitHub の 5.2）、Bantou の Host の WebView の I/F（#89 P-30）、callback が実際に届く配備（外向きの host・TLS・中継。#88 Q3）、製品実装、試験コード。実装 Issue と独立試験 Issue は、合意の後に切る。

## 2. 現行の事実（T1/E1）

### 2.1 本体の起動と設定

【事実】（`origin/develop` と、#50 の `origin/feat/50-registration-events`、#47 の `origin/feat/47-registration-with-96` の読取り）

| 項目 | 現行 | 根拠 |
|---|---|---|
| 起動の引数 | `--sandbox`・`--host`（address か CIDR）・`--port` の 3 つだけ | `packages/superbash/src/cli.rs` の `Cli`、`docs/exec-contract.md` 7 章（「残す: `--host`・`--port`・`--sandbox`」） |
| 本体が読む env | `XDG_STATE_HOME`・`HOME`（`main.rs`。資格情報の保存の根）、`PATH`（`npm.rs`・`prepare.rs`・`sandbox.rs`）、`HOME`・`TMPDIR`（`sandbox.rs`）。callback URL・外向きの URL に当たる env は無い | `feat/50`（`e53cfa5`）の `packages/superbash/src` を `env::var(_os)?\(` で grep した結果（file 名が試験の物は除いた）: `main.rs` 48・49 行、`npm.rs` 36 行、`prepare.rs` 337 行、`sandbox.rs` 51・52・126 行。`develop`（`0ab2d5d`）の `main.rs` 48・49 行も同じ |
| state の根 | `$XDG_STATE_HOME`（絶対 path の時だけ）、無ければ `$HOME/.local/state`。資格情報はその下の `superbash/credentials` | `exec.rs` の `credential_root_from` |
| launchd の雛形 | 引数は `--host 127.0.0.1 --port 7391`、env は `PATH` だけ | `contrib/launchd/io.example.superbash.plist` |
| 接続 URL | `http://<host>:<port>/mcp?repo=<利用側 repo>`。query はこの 1 つで、知らない query は HTTP 400 | `docs/exec-contract.md` 1 章 |
| 接続元の検査 | Host は loopback（と `--host` の値）だけ、接続元は TCP の peer の address だけで決め、転送 header は見ない。認証は無い | `README.md` の待ち受けの節 |
| callback の受け口 | `GET /credential/callback`（#50 の branch に在る。`develop` には無い） | `feat/50` の `mcp/http.rs` の `CALLBACK_PATH` の route |
| 製品の起動での callback URL | `feat/50`（`e53cfa5`）: `bind` が `Events::new(None)` を作る（`mcp/http.rs` 250 行）。`Bound::with_events` は 257 行に定義が在り、grep した file（`main.rs`・`http.rs`・`server.rs`・`registration.rs`・`registration_events.rs`・`exec.rs`・`cli.rs`）に呼出しは無い。`feat/47`（`17c8370`）: `bind` は同じく `Events::new(None)`（`http.rs` 250 行）。`http.rs` 394 行が `bind(host, port).await?.with_events(server.events().clone())` で server の側の `Events` を route へ渡すが、その元は `server.rs` 1053 行の `Events::new(None)` である。`main.rs` に `Events`・`with_events` の行は、どの branch にも無い。`Some(url)` を作るのは試験の code だけである（`http.rs` 480・535 行、`registration.rs` 1213 行など） | 左の各行、`docs/handoff-47-registration.md` 追記 7 |
| 無設定の時の `begin`・`resume` | `begin` の `context` は `registrationId` と `state` が必須で、`callbackUrl` は `events.callback_url()` が `Some` の時だけ入る。`resume` の `start` は、state と callback URL の両方が在る時だけ入る | `feat/47`（`17c8370`）の `mcp/registration.rs` 706〜714 行、531〜535 行 |
| 起動の引数の struct | `Cli` の field は `sandbox`・`host`・`port` の 3 つ | `feat/50` の `cli.rs` 16〜30 行 |
| ADR | `origin/develop` の `docs/` に、名前に adr を含む物は無い | `git ls-tree --name-only origin/develop docs/` |
| 明示の callback URL に当たる既存の設定 | 見つからなかった | `docs/handoff-50-registration-events.md` 24 行、`handoff-47` 追記 6 |

### 2.2 固定仕様が求める事

【確定】

- #88 P-HK-14: `callbackUrl` は「本体の既存の HTTP の設定の明示の値」を使い、待ち受けの host・port から推測しない。推測した Host と別の server を使わない。設定が無い時は `begin` に `callbackUrl` を渡さず、葉が callback を待つ `interaction` を返したら `registration_failed`。照会型は進める。既存の設定のどこを使うかは #50 で照合する、とあり、照合の結果は「無い」である（2.1）。
- #88 P-HK-42: callback は既存の HTTP の Server の上で受け、別の待ち受けを作らない。
- #89: `StartContext.callbackUrl` は任意。渡していない登録で `wait.type: callback` が返れば失敗（T-26）。
- 図 2.1: 戻り先は、認可用 WebView から到達でき、対象の OAuth App へ事前に登録した Superbash の HTTP callback endpoint。localhost・Host の iframe へ直接戻る仮定は禁止。
- Board `bb-of67hh`（`handoff-47` 追記 7 の記載による）: 起動の引数 `--callback-url` の案は撤回済み。既定の URL と Host header からの推測は入れない。

### 2.3 provider の redirect URI の事前登録の契約

【事実】（個別仕様の記載による。この文書の作業では provider の公式資料を読み直していない）

| provider | 契約 | 根拠 |
|---|---|---|
| Gitea | instance ごとに OAuth Application と redirect URI を前もって登録する。交換の時の `redirect_uri` は認可要求の値と文字列で一致。登録値との比較は ASCII の小文字化と末尾の `/` 1 つの除去の後 | `gitea-credential-registration.md` 3.4・5.5 |
| Gitea（個別コマンド） | client の設定の `redirect_uri` が `context.callbackUrl` と文字列で一致しなければ `failed`（`callback_mismatch`）。設定の置き場は未確定（Q1） | 同 5.1 の 5、5.5、G-06・G-31 |
| GitHub | `redirect_uri` は App の Callback URL のどれかと一致し、追加の parameter を含められない。callback URL は 10 個まで。fragment は入れない。setup URL は callback URL と別の物 | `github-credential-registration.md` 4.5・5.2（G-4・G-13） |

帰結: 同じ文字列が 3 か所に要る。(a) provider の側の登録値、(b) 個別コマンドの client の設定、(c) 本体の `callbackUrl`。(a)・(b) は設定する人が書く。(c) を書く口だけが無い。

### 2.4 Bantou の接続・運用

【事実】Bantou の Host の code はこの repo に無い。固定仕様にあるのは、認可用 WebView で公式の画面を開く前提（#89 H13）と、Host PR #212 が現状は既定 browser を開く契約である事（#89 8.4、図 2.1）だけである。Bantou が本体へ callback URL を渡す経路は、読んだ仕様のどこにも無い。

【事実】親が `origin/develop`（`0ab2d5d`）の docs・README・contrib を読んだ範囲では、次の通りである。

- 起動: launchd の user agent の雛形が `npx -y superbash@0.1.2 --host 127.0.0.1 --port 7391` を起動し、env は `PATH` だけを渡す（`contrib/launchd/io.example.superbash.plist`、`README.md` の「常駐」）。Bantou が本体を起動する、と書いた文は読んだ範囲に無い。
- 接続: 接続 URL は `/mcp?repo=owner@repo[@version]` で、利用側 repo を request ごとに選ぶ（`docs/exec-contract.md` 1 章、`README.md` 18 行）。
- TLS・中継: 「TLS の処理は読んだ範囲に無い」（#88 の `oauth-authorization-flow.md` 293 行）。`redirect_uri` が本体へ届くための配備（外向きの host、TLS、中継）と到達の実測は「対象外」（同 983 行 Q3）。
- 到達: 実 Bantou Host の認可用 WebView から callback endpoint への到達は、合成の構成では確かめられない、と #89 が書く（`credential-interface.md` 628 行）。

【事実】独立の確認について。読取りだけの子 2 件のうち、provider の境界の報告は 2.6 に統合した。Bantou/HTTP の境界の子は、前置きの 1 行だけを返し、報告の本文が無かった。そのため 2.1・2.2・2.4 に、親と別の者による確認は付いていない。補訂で、子に頼んだ項目のうち code の側（`Events` の作り方、引数、env、route、無設定の時の動作、ADR の有無）を親が読み直して 2.1 に書いた。Bantou の側の接続・運用（URL の決め方、中継、TLS、誰が起動するか）は、上の 4 点より先を読んでいない。

### 2.5 Red の証跡（再実行していない）

【事実】どれも、実 binary に callback URL が渡らない事が共通の原因と引継ぎにある。

- #95 の外の試験 4 件（`handoff-50` 106 行）: `callback_flow_t13_t14_t27_t19_t15_t20`、`second_callback_uses_new_state_t16`、`concurrent_status_resumes_once_t21`、`cancel_only_by_owner_then_callback_ignored_t59_t23`。`status` が `failed`（`registration_failed`）で期待は `waiting`。in-process の fixture（`Events` へ注入）では 6 passed（同 172 行）。
- #47/#82 の外の試験 5 件（`handoff-47` 追記 10〜12）: T-44・T-45・T-47・T-23・T-59。

### 2.6 子の確認の統合（provider の境界）

【事実】読取りだけの子（provider の境界）の報告による。親は下の行を自分では読み直していない。根拠の commit は、Gitea の実装 `feat/45-gitea-registration` の `0a0a151`、GitHub の実装と仕様 `feat/46-github-registration` の `ee6d8ca` である。どちらも `develop` には入っていない。

| 項目 | 子が確認した事 | 根拠 |
|---|---|---|
| Gitea の照合 | `config.redirect_uri !== callbackUrl` なら `callback_mismatch`。`callbackUrl` が文字列で無い・設定が無い・`client_id` が無い時は `client_config_missing`。この関数の中に redirect URI の正規化は無い | `packages/commands/src/gitea/lib/registration.ts` 158–163 行 |
| Gitea の認可 URL | `redirect_uri` は、照合を通った client の設定の `redirect_uri` | 同 216–228 行 |
| Gitea の client の設定 | env `SUPERBASH_GITEA_OAUTH_CLIENTS_FILE` が指す JSON file から読む。code のコメントは、この env を「合成の fixture のための仮の口」「本番の公開 I/F として承認されていない」と書く | `packages/commands/src/gitea/lib/client-config.ts` 1–8・16 行 |
| GitHub の照合 | 設定が無ければ `app_config_missing`。`cfg.callback_url !== redirect_uri` なら `callback_mismatch`。前後に正規化は無い | `packages/commands/src/github/lib/registration.ts` 350–351 行 |
| GitHub の callback | setup callback も OAuth の callback も、共通の `/credential/callback` で受ける、と 395 行にある。同じ file の 418 行の表では、GQ-6「setup URL と callback URL を同じ endpoint にするか」が未決の欄に残る | `docs/specs/github-credential-registration.md` 395・418 行 |
| GitHub の設定の経路 | GQ-4: App の slug・`client_id`・callback・権限構成は provider 個別の既存の設定の経路に置く。実際の経路は未実証 | 同 393 行 |
| npm | callback 型を使わない。`start`・`callbackUrl` は読まない | `docs/specs/npm-credential-registration.md` 128 行（`ee6d8ca`） |

子が見つけなかった物（この文書も決めていない）:

- redirect URI を「誰が、どの画面へ、どの文字列を登録するか」を scheme・host・port・path・末尾の `/`・query まで固定した現行の契約文。
- redirect URI に https を必須とする、または host が localhost である事を禁じる現行の条項。在るのは「Mac 上の localhost や Host の iframe から直接戻るという仮定は禁止」（#89 244 行、図 91 行）で、URI の host を禁じる文では無い。
- provider が callback URL の形式に課す制約を、repo の docs が公式文書から引用した文。

子が読めなかった物: Gitea の token 交換の body の `redirect_uri`（`registration.ts` 253 行以降）、GitHub の `app-config.ts` の全文、#88 の 227 行 S21 の後半。

補訂で親が読んだ物（token 交換の body）: Gitea（`0a0a151` の `registration.ts` 250〜256 行）の body は `grant_type`・`code`・`redirect_uri`・`client_id`・`code_verifier` を持つ。GitHub（`ee6d8ca` の `registration.ts` 354〜360 行）の body は `client_id`・`client_secret`・`code`・`redirect_uri`・`code_verifier` を持つ。どちらも変数 `redirect_uri` を入れるが、その変数がどこから来るか（設定の値か、`start.callbackUrl` か）は、読んだ行に無い。GitHub の `app-config.ts` と #88 の S21 の後半は、親も読んでいない。

親の読み（2.3）との違い: 矛盾は無い。2.3 は個別仕様の記載、この節は実装 branch の code である。どちらも、個別コマンドの照合は文字列の一致で、本体が値を変えると合わなくなる事を示す（4.2 の「正規化しない」の根拠）。

## 3. 供給元の候補の比較（T2/E2）

| 案 | 供給元 | 既存の流用 | 評価 |
|---|---|---|---|
| A | state の根の下の、本体の設定 file（起動の時に 1 回読む） | 根の決め方（`XDG_STATE_HOME`・`HOME`）は既存。file は新規 | **推す。** 新しい引数・env が無い。値の出所が server で 1 つ（`Events` の形を変えない）。#88 S2 の「本体の既存の state の根の側の明示の参照」と同じ向き。試験は既存の `XDG_STATE_HOME` の隔離で実 binary に渡せる |
| B | 起動の引数 `--callback-url` | 無し（新しい flag） | 撤回済み（`bb-of67hh`）。Sam が撤回を覆さない限り採らない |
| C | 接続 URL の query（`repo` と同じ置き場） | 無し（契約 1 章の「query はこの 1 つ」を変える） | 値が接続ごとになり `Events`（server で 1 つ）の形が変わる。値を決めるのが配備者でなく接続元になる |
| D | 接続元の header | 無し | C と同じ。加えて、Host header からの推測に近い形になりやすい |
| E | 個別コマンドの client の設定の `redirect_uri` を本体が使う | 無し | `begin` の前に本体が値を持てない。#89 の `StartContext` と Gitea 5.1 の一致検査を変える事になる |
| F | 新しい env | 無し | 指示が禁じる。launchd の雛形の変更も要る |

【事実】既存の設定をそのまま流用できる案は無い（2.1）。A は、既存の根の決め方だけを流用する最小の案である。

## 4. 【提案】案 A の I/F

### 4.1 置き場

- path: `<state>/superbash/server.json`。`<state>` は 2.1 の state の根（`credential_root_from` と同じ決め方。request・args からは決めない）。資格情報の dir（`superbash/credentials`）の中では無く、その隣である。
- 形: JSON の object 1 つ。key は `callbackUrl`（文字列）だけ。知らない key は誤り。

```json
{ "callbackUrl": "https://superbash.example.test/credential/callback" }
```

- 秘密では無い（認可 URL に出る値）。file の mode は要件にしない。

### 4.2 値の検査（起動の時。待ち受ける前）

| # | 検査 | 根拠 |
|---|---|---|
| CS-V1 | 絶対 URI で、scheme は `http` か `https` | #88 P-CL-5 と同じ構文 |
| CS-V2 | host が在る。userinfo・fragment・query が無い | P-CL-5、GitHub の G-4（追加の parameter 不可）・G-13（fragment 不可） |
| CS-V3 | 【未確定】path の制約。候補は (a) `/credential/callback` と等しい、(b) `/credential/callback` で終わる（中継が prefix を付ける配備を許す。4.8） | P-HK-14 の route。どちらにするかは決めていない（6 章の U-2） |
| CS-V4 | 【未確定】長さの上限を置くか、置く時の値 | 根拠になる固定仕様を見つけていない（6 章の U-8） |

- 本体は値を正規化しない。読んだ文字列を 1 字も変えずに `Events::new(Some(url))` へ渡す（Gitea の個別コマンドが文字列の一致を見るため）。
- TLS の要否・到達の可否・待ち受けの host/port との関係は検査しない（配備ごと。#88 Q3）。

### 4.3 未設定・誤りの時

| 状態 | 動作 |
|---|---|
| file が無い | `Events::new(None)`（今と同じ）。callback 型は `registration_failed`、照会型は進む（P-HK-14、#89 T-26）。起動は止めない |
| state の根が決まらない | file が無い時と同じ（既存の警告のまま） |
| file は在るが、読めない・JSON で無い・知らない key・CS-V1〜V4 に合わない | 待ち受ける前に、理由を stderr に出して終了する（`--sandbox` の誤りと同じ扱い）。黙って「無し」に落とさない |

- 読むのは起動の時の 1 回だけ。値を変えたら再起動する。reload は作らない。
- 既定の値は無い。Host header・`--host`・`--port` から補わない。

### 4.4 本体の中の受渡し

`main.rs` が file を読み、`Events::new(Some(url))` を 1 つ作り、`ConnectionServer::with_events` と `Bound::with_events` へ同じ物を渡す（`handoff-50` の再開の手順 4 と同じ形。`Events` の形は変えない）。

### 4.5 設定の責務

- 値を決めて書くのは配備者（本体を起動する人）だけである。接続元（Host・共通 App・model）、登録の入力、個別コマンドは、この値を決めない・渡さない。
- 同じ文字列を 3 か所に置く責務は配備者にある: (a) provider の事前登録値、(b) 個別コマンドの client の設定の `redirect_uri`、(c) この file の `callbackUrl`（2.3 の帰結）。
- 本体は (a) を読めず、(b) の置き場は未確定（U-5）なので、本体は 3 つの同値性を検査しない。(b) と (c) の不一致は個別コマンドが `begin` で見つける（Gitea は `callback_mismatch`。2.3）。(a) との不一致は provider の側の拒否で初めて分かる。
- 本体が保証するのは、file の文字列を 1 字も変えずに `context.callbackUrl` へ渡す事だけである（4.2）。

### 4.6 葉・登録の入力から書けない事

- 要件: 登録の葉・通常の tool の葉・`register_submit` の `values`・接続の query と header のどれからも、この file を作る・書き換える経路を作らない。本体は file を読むだけで、書かない。
- 理由: 値は認可の戻り先である。葉や入力が書き換えられると、認可コードの届け先を変えられる。
- 【未確定】`--sandbox` の時に、tool の process からこの path へ実際に書けないかは確かめていない（U-4）。sandbox 無しの時は、本体と同じ利用者で動く process は file system の上では書ける。その時の扱い（所有者・mode の検査を足すか）も決めていない。
- 起動の時に 1 回だけ読む（4.9）ので、起動の後の書換えは再起動まで効かない。

### 4.7 資格情報の保管の領域との分離

- 資格情報の根は `<state>/superbash/credentials`（`credential_root_from`）で、その下は project の scope dir と CredentialManager の領域である。この file はその中に置かず、隣の `<state>/superbash/server.json` に置く。
- 分ける理由: (1) 資格情報の根は葉へ渡る・sandbox で開く対象になり得る領域で、配備の設定を同じ所に置かない。(2) この file は秘密で無く、project の scope にも属さない（server で 1 つ）。(3) 資格情報の削除・移行が配備の設定を消さない。
- CredentialManager はこの file を読まない・書かない。この file を読む code は資格情報の領域を触らない。
- #88 P-CL-2 の client の設定の file の案（`<state>/superbash/oauth-clients.json`）とも別の file である。まとめるかは決めていない（U-5）。

### 4.8 reverse proxy の path prefix と固定の route

- 本体の route は `GET /credential/callback` で固定である（P-HK-14、P-HK-42）。この文書は route を変えない・足さない。本体は prefix を解釈しない。
- 中継が外向きに prefix を付ける配備（例: 外向きは `https://host.example.test/superbash/credential/callback`）を許すなら、対応は次である: 中継が prefix を外し、本体には `/credential/callback` として届ける。`callbackUrl` には外向きの文字列（prefix 付き）をそのまま書く。本体は、届いた要求の path と `callbackUrl` の path を比べない（相関は state で行う。#50 の実装のまま）。
- 【未確定】prefix を許すか（CS-V3 の (b)）、許さないか（(a)）。中継を使う配備が在るかは、読んだ資料に無い（2.4）。許さない時は、外向きの path も `/credential/callback` に限る。
- 中継の転送 header（`Forwarded` など）から値を作る事はしない（2.1 の接続元の検査、2.2）。

### 4.9 実行時の変更と reload

- 読むのは起動の時の 1 回だけである。file の監視・signal・道具・HTTP による reload は作らない。実行の時に値を変える I/F は無い。
- 値を変える手順は、file を書き換えて本体を再起動する事である。再起動の前に始まった登録の扱いは、既存の登録の状態の規則（memory の中だけ。再起動で失われる）のままで、この文書は足さない。
- 理由: 値は provider の登録値・個別の設定と同時に変える物で、本体だけを動かしたまま替える利点が無い。reload を足すと、進行中の登録の state と戻り先の対応が崩れる。

## 5. 【提案】順序

### 5.1 配備（設定する人）

1. 認可用 WebView から本体の `/credential/callback` へ届く外向きの URL を決める（配備の事。この文書は決めない）。
2. その文字列を provider に登録する（Gitea の OAuth Application の redirect URI、GitHub App の Callback URL）。
3. 同じ文字列を、個別コマンドの client の設定の `redirect_uri` に書く（置き場は個別仕様。未確定）。
4. 同じ文字列を `<state>/superbash/server.json` の `callbackUrl` に書く。
5. 本体を再起動する。

### 5.2 起動と登録

```mermaid
sequenceDiagram
    participant D as 配備者
    participant S as superbash
    participant H as Bantou Host / 共通 App
    participant L as 登録コマンド
    participant P as provider
    D->>S: server.json を置いて起動
    S->>S: 読む・検査（誤りなら待ち受けず終了）
    S->>S: Events::new(Some(url)) を route と登録の側へ
    H->>S: register_submit
    S->>L: begin（context.callbackUrl = url、state）
    L->>L: 設定の redirect_uri と一致を検査
    L-->>S: interaction（url、wait: callback）
    S-->>H: waiting と action
    H->>P: 認可用 WebView で公式の画面
    P->>S: GET <url>?state=…
    S-->>P: 200 の固定 HTML
    H->>S: register_status
    S->>L: resume（callback）
```

Host の側は、本体へ callback URL を渡さない。Host の WebView の開閉は #89 P-30 のままで、この文書は変えない。

### 5.3 試験（独立試験 Issue で作る。この文書は条件だけ）

実 binary の試験は、既存の `XDG_STATE_HOME` の隔離の中に `superbash/server.json` を置いて起動する。新しい引数・env は要らない。

| ID | 条件 | 期待 |
|---|---|---|
| CS-01 | file 無しで起動し、callback 型の登録 | `begin` に `callbackUrl` が無い。`registration_failed`（#88 T-37 (a)、#89 T-26 を弱めない） |
| CS-02 | file 無しで照会型 | `completed` まで進む（T-37 (b)） |
| CS-03 | 待ち受けの host・port と違う値を書いて起動し、callback 型 | 葉が受ける `callbackUrl` は file の値と 1 字も違わない（T-37 (c)）。`waiting` になる |
| CS-04 | CS-03 の後、試験が本体の `/credential/callback?state=…` へ直接 GET | 200。次の `register_status` で `resume` |
| CS-05 | JSON で無い・知らない key・相対 URI・scheme 違い・userinfo・fragment・query の各 file（path の制約と長さの上限の条件は、U-2・U-8 が決まった後に足す） | どれも待ち受けずに終了し、stderr に理由。port は開かない |
| CS-06 | 要求の Host header を file の値と違う物にして登録 | `callbackUrl` は file の値のまま（Host から作らない） |
| CS-07 | 起動の後に file を書き換える | 再起動まで値は変わらない |
| CS-08 | 2.5 の Red 9 件を、file を置いた実 binary で実行 | 通るかは未実行。受入の判定に使う |

実 Host・実 WebView・実 provider での到達は、#88 6.10.7 の 3・11 のまま未実証で、この文書の受入に含めない（弱めもしない）。

## 6. 未確定

| ID | 事項 | 今の案 |
|---|---|---|
| U-1 | 案 A を採るか（B の撤回を保つか、C を採るか） | A。Sam のレビューで決める（ADR 未確定） |
| U-2 | CS-V3 を「等しい」にするか「終わる」にするか（reverse proxy の prefix を許すか。4.8） | 決めていない。中継が path を書き換える配備の有無は確かめていない |
| U-8 | 値の長さの上限を置くか、置く時の値 | 決めていない |
| U-9 | sandbox 無しの時に、file の所有者・mode を起動の時に検査するか（4.6） | 決めていない |
| U-3 | file の名前と形（`server.json`、key は `callbackUrl`） | 作成者の案 |
| U-4 | `--sandbox` の時、tool の process が `server.json` を書き換えられるか | 未検証。読むのは起動の時だけで、値は provider の登録値とも一致が要る |
| U-5 | 個別コマンドの client の設定の置き場（同じ文字列の 2 つ目の置き場） | 個別仕様（Gitea の Q1）。この文書は決めない |
| U-6 | provider ごとに違う callback URL が要るか | 要らない読み（server で 1 つ。GitHub は 10 個まで登録できる）。実機では確かめていない。GitHub の GQ-6（setup URL と callback URL を同じ endpoint にするか）は個別仕様の表で未決のまま残る（2.6） |
| U-7 | P-HK-14 の文言「既存の HTTP の設定」を、合意の後にどう直すか | #88 の側の文面の修正として別に行う |
