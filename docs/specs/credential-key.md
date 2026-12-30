# 資格情報の管理キーの最小仕様（第 3 版）

- 状態: 第 3 版。Sam の技術レビューで承認済み（指示 `bb-2h59ia`、送り主 sam-http。対象は commit `37a467d`）。これは Sam のレビューの承認である。本人の決定は ADR 0001 だけである。
- 経緯: 第 3 稿（2026-12-31。指示 `bb-rshnce` の差戻しを受けて、0 章・1.3 節・4.6〜4.8 節・5 章を訂正し、旧い仕様書 6 file の冒頭に優先の注記を足した。第 2 稿までの経緯: 指示 `bb-n621dy` を受けて 1.4 節・2 章の G-3・4.5〜4.7 節を訂正・追加した。指示 `bb-wp7d2j` を受けて 4.8 節を追加した。レビュー前。Sam・本人の確認は未実施）
- 対象 Issue: #145
- 基点: `origin/develop` 0ab2d5d
- 上位の決定: [ADR 0001](../adr/0001-credential-connection-source-key.md)（D1〜D4）
- 作成日: 2026-12-31

## 0. 記述の区分

- 【確定】ADR 0001 に書かれた本人の決定。この文書は言い換えで強めない。
- 【事実】repo を読んで確かめた内容。branch と commit を併記する。
- 【未決定】本人の合意を確認するまで決めない点。この文書は案も選ばない。
- 【未確認】この文書の作成で読んでいない・確かめていない点。

この文書は製品の実装を変更しない。旧い仕様書の本文の行は書き換えない（4 章は修正対象の一覧である）。ただし第 3 稿で、4.1 節の 6 file の冒頭に、ADR 0001 とこの文書を優先する注記を 1 つずつ足した（指示 `bb-rshnce` の (5)）。旧い仕様書の、保存キーに対象の軸を足す行と、セッション単位の scope へ fallback する行は、決定の前の履歴であり、固定の契約として扱わない。

## 1. 最小契約

### 1.1 管理キー

【確定】（D1・D2・D3）

- 資格情報の管理キーは、接続元キーとコマンドの 2 つである。
- 接続元キーは、クライアントが接続する時に HTTP ヘッダー `X-Superbash-Project` で明示指定する値である。Superbash サーバーの起動引数では指定しない。
- 「同じ接続元」は接続元キーの同一性である。物理端末の同一性でも、セッション ID の同一性でもない。キーが同じなら、セッションが変わっても同じ接続元である。
- 同じ接続元キーと同じコマンドに対する資格情報は一件である。複数の資格情報から選択する仕様はない。
- targetKey・targetBinding を保存キーとして追加する仕様はない。

### 1.2 保存キーに入れない物

【確定】（D3）認可対象と権限は、個別の資格情報の内容であり、保存キーとは区別する。

指示 `bb-8ry20n` の記載: 認可対象/権限は資格情報内容と使用時検証であり、保存キーではない。

- 登録で得た対象（例: Gitea の URL、GitHub の account、npm の package 名）は、資格情報の内容として持つ。
- 使う時に、実行の対象と資格情報の内容が合うかを確かめる処理は、使用時検証である。合わない時にどう失敗するかは、個別仕様の範囲で、この文書は決めない。

### 1.3 この文書が決めない点

【未決定】（D4）

- Q-1: 同じコマンドの再登録の扱い（置換か拒否か）。
- Q-2: 異なるコマンド間での資格情報の共有。決定が出るまで共有は足さない。呼んだ command が同じでない時の既存の拒否を維持する（4.6 節）。

【未決定】（D1 が決めていない点）

- Q-3: ヘッダーが無い時の挙動。新しい決定はしない。既存の拒否（`scope_unbound`・`scope_invalid`）を維持し、セッション単位の scope へ fallback しない（4.5・4.6 節）。
- Q-4: 値の形式の制約。

### 1.4 「コマンド」の単位（Q-5 の訂正。2026-12-31、指示 `bb-n621dy`）

初稿は Q-5 を「記録から決められない」と書いた。これは誤りで、既存の実装に単位が在る。この文書は新しい単位を決めず、既存の単位を変えない。

【事実】`origin/develop` 0ab2d5d の Gitea

- `packages/commands/src/gitea/lib/credential.ts` 24 行は `const COMMAND = 'gitea'` である。67 行は manifest の `command` に `COMMAND` を渡す。登録（87 行）と解決（93 行）も `COMMAND` を渡す。
- `packages/commands/src/lib/credentials.ts` 226〜229 行は、保存の directory を scope の hash と command 名で作る。264 行は、呼んだ command が同じでない時に拒否する。
- manifest（`packages/commands/.manifest/toolconfig.json`）の `register` は、トップレベルの `gitea` にだけ在る。submit の command は `gitea credential register` である。
- つまり、既存の Gitea の単位は、葉（`gitea repo create` など）ではなく、トップレベルの `gitea` である。登録の葉と利用の葉は、同じ `gitea` の下に在る。

【事実】GitHub・npm

- `origin/develop` の manifest の `github`・`npm` に `register` は無い。`packages/commands/src/github`・`packages/commands/src/npm` に資格情報の利用は見つからなかった。
- 未 merge の branch では、`origin/feat/46-github-registration`（ee6d8ca）の manifest 525〜527 行の `register` が `credentialRef` を `github` とする。`origin/feat/52-github-api`（ae85fd7）の `github/lib/github.ts` 73 行と、`origin/feat/111-npm-use`（c6797c4）の `npm/lib/credential.ts` 49 行は、受け取った `credentialRef` を定数と比べる。npm の定数の値は【未確認】。

維持する根拠は 2 点である。既存の Gitea がトップレベルの command 名を単位に動いている事と、指示 `bb-n621dy` が既存の単位の維持を求めている事である。葉の単位へ変える決定は、ADR 0001 にも本人の発言の記録にも無い。

## 2. 決定と現行・設計案の差異

【事実】`origin/develop` 0ab2d5d と、未 merge の branch を読んだ結果である。

| 番号 | 決定 | 現行の実装（`origin/develop`） | #89 の設計案と未 merge の実装 | 差異 |
|---|---|---|---|---|
| G-1 | D1: 接続元キーは `X-Superbash-Project` の値 | header `x-superbash-project` を request ごとに読む（`packages/superbash/src/mcp/server.rs` 258〜274 行）。起動引数は `--host`・`--port`・`--sandbox` だけ（`packages/superbash/src/cli.rs`） | 同じ header を使う | 差異は見つからなかった |
| G-2 | D2: セッション ID の同一性ではない | header が無い時、command の側は `scope_unbound` で拒否する（`docs/specs/credential-register-tool.md` 3.4 節）。セッション単位の保存は無い | header が無い時の scopeId を `session:<MCP セッション ID>` とする（`credential-interface.md` 401・406・421 行）。`origin/feat/47-registration-with-96` 17c8370 に `Scope::Session` が在る（`credential.rs` 20〜25 行、`mcp/server.rs` 548・612 行） | 設計案と未 merge の実装が D2 と矛盾する。現行の拒否は D2 と矛盾しないが、Q-3 は未決定 |
| G-3 | D3: 保存キーに targetKey・targetBinding を足さない | 共通の directory は scope × command の 2 軸である（`packages/commands/src/lib/credentials.ts` 226〜229 行）。ただし Gitea の provider は、その下に `protocol://host` の sha256 を名前にした file を作る（`packages/commands/src/gitea/lib/credential.ts` 42・43 行）。実質は 3 軸の個別保存である（初稿の「target の軸は無い」は誤りで、訂正した） | 管理キーは `(scopeId, credentialRef, targetKey)`（`credential-interface.md` 382 行）。葉の宣言は `targetBinding: {credentialRef, targetArg?}`（同 666 行の P-12） | 設計案と未 merge の実装が D3 と矛盾する。現行の Gitea の provider の file 名も D3 と矛盾する（4.5 節） |
| G-4 | D3: 一件。選択する仕様はない | — | 試験条件 T-57 は、同じ接続・同じ資格情報で対象 t7 は値を受け取り、対象 t8 は未登録とする（`credential-interface.md` 615 行） | 対象ごとに別レコードを前提にしており、D3 と矛盾する |
| G-5 | D4: 異なるコマンド間の共有は未決定 | 呼んでいる command が同じ時だけ返す（`credential-interface.md` 392 行の記載） | 同じ `credentialRef` を使う葉どうしは同じレコードを受け取る（同じ行） | 設計案は、未決定の点を決めた形になっている |

T1 の出典照合の結果（Board へ報告済み。`bb-8ry20n` の続報）: 「接続元識別子を起動時のパラメータで指定する」決めの出典は、repo の docs・全 branch の履歴・#43/#80/#89/#96 の本文では見つからなかった。この点は、その後の本人の発言（ADR 0001 の S5・S6）で、接続時の `X-Superbash-Project` の指定として確定した。

## 3. 一覧の作り方と限界

- 探した語: `targetKey`・`targetArg`・`targetBinding`・`target_key`・`target_arg`・`target_binding`・`TargetBinding`・`DEFAULT_TARGET`・`completed.target`・`複数候補`・`正規化`・`session:`・`セッション単位`。
- 行番号は、各 commit の file を grep した結果である。grep の出力は 1 行を 140〜150 文字で切って読んだ。
- 【未確認】行の全文を読んでいない箇所が在る。grep の出力は 1 行 140〜170 文字で切って読んだ。4 章で「件数だけ」と書いた箇所は、該当行を読んでいない。
- `packages/superbash/src/mcp/http.rs` の 1 件は `session::local::LocalSessionManager` の import で、該当しない。一覧から除いた。
- `docs/handoff-*.md` の該当行は、経緯の記録なので一覧に入れていない。
- どの branch も `origin/develop` に merge されていない（4.2〜4.4 の全 branch。`git merge-base --is-ancestor` で確かめた）。

## 4. 修正対象の一覧

### 4.1 仕様（`origin/develop` 0ab2d5d に在る物）

| file | 行 | 内容 | 矛盾する決定 |
|---|---|---|---|
| `docs/specs/credential-interface.md` | 184・186・231・382・383・415 | 管理キー `(scopeId, credentialRef, targetKey)` と、`put`・`get` の引数 | D3 |
| 同 | 390・391・505・622・660・666 | `target` から `targetKey` を作る規則、正規化、`targetBinding`・`targetArg` の宣言（P-2・P-12） | D3 |
| 同 | 484・543 | `toolconfig.schema.json`・`config.rs` の変更箇所、合成の構成の `targetBinding` | D3 |
| 同 | 615 | 試験条件 T-57（対象ごとの別レコード） | D3 |
| 同 | 187・401・405・406・421・639・659 | header の指定が無い時のセッション単位の scopeId（`session:<MCP セッション ID>`）、セッション単位のレコードの置き場 | D2 |
| 同 | 392 | 同じ `credentialRef` を使う葉どうしの共有 | D4（未決定。決定を待つ） |
| `docs/specs/credential-sequence.md` | 74・133・395・405 | `put`・`get` の `targetKey`、キーの決定、「指定なしは MCP セッション単位を案とする」 | D2・D3 |
| `docs/specs/oauth-authorization-flow.md` | 84・431・594・596・675・981 | 引渡し点 `put(scopeId, credentialRef, targetKey, values)` と、`targetKey` の決め方への参照 | D3 |
| 同 | 111 | 表の S8 の行（Sam の設計案の記述）。「成功した時だけ、共通側が `CredentialManager` の `put(scopeId, credentialRef, targetKey, credentialValues)` を呼ぶ」と書く | D3 |
| `docs/specs/npm-credential-registration.md` | 46・242〜249・274・275・339 | 7.1 節 `target` と `targetKey`、`targetBinding`、`targetArg` から `targetKey` を作る記述 | D3 |
| `docs/specs/github-credential-registration.md` | 245・268・273・274・278・279・357・398・399 | `put` の `targetKey`、login の小文字への正規化をキーにする記述、`targetBinding`、GQ-11・GQ-12 | D3 |
| `docs/specs/gitea-credential-registration.md` | 120・328・337・473 | `targetBinding` の宣言、`scopeId`・`targetKey` の決定、`(scopeId, "gitea", targetKey)` の `get` | D3 |

修正対象に入れなかった行（理由つき）:

- `gitea-credential-registration.md` の 6.1 節（273〜285 行）と 133・134・153・155・184・213・246 行: URL の検査と正規化は、OAuth client の設定を引く処理と `credentials.url` の値に使う。保存キーとしての使い方（337・473 行）だけが対象である。6.1 節の「`target` は、この正規化した値である」（281・282 行）は、保存キーから外した後の位置づけ（資格情報の内容）へ書き直す要否を、修正の時に確かめる。
- 同 478 行（`--url` を正規化し `credentials.url` と一致する事を確かめる）: 使用時検証であり、1.2 と合う。
- `credential-interface.md` の 10・197 行: 版の履歴と撤回の記録である。
- `docs/specs/credential-register-tool.md`: 探した語は 0 件。

### 4.2 利用仕様（未 merge の branch）

| branch（commit） | file | 行 | 内容 |
|---|---|---|---|
| `origin/docs/105-github-use-spec`（fe7bb4e） | `docs/specs/github-credential-use.md` | 34・108・113・129〜133・330 | 管理キーの `targetKey`、`targetBinding: {credentialRef: "github", targetArg: "repo"}`、owner から `targetKey` を作る変換（UQ-1、案 A・案 B） |
| `origin/docs/106-npm-use-spec`（4aafdaf） | `docs/specs/npm-credential-use.md` | 99・101・107・111・117・179・308 | `targetArg` を足さない決定（U-2）、Server が `targetKey` を作るための対象の解決、`targetBinding` を付けた時の影響 |
| `origin/docs/107-gitea-use-spec`（b04e7c4） | `docs/specs/gitea-credential-use.md` | 28・60・164・169・172・177・193〜198・208 | `targetBinding`（`credentialRef` が `gitea`、`targetArg` が `url`）、`targetKey` の決定と正規化の担当（U-1） |
| 同 | 同 | 226・231 | セッション単位の scope の記述（D2） |
| `origin/test/110-gitea-use`（29b1f29） | `docs/specs/gitea-credential-use.md` | 28・60・143・164・169・172・177・193・195・197・198・208・234・235・359・442・452（17 件） | 葉の宣言 `targetBinding`（`credentialRef` が `gitea`、`targetArg` が `url`。28・164・169・172 行）、管理キー `(scopeId, credentialRef, targetKey)`（177 行）、Server の `targetKey` の決め方と正規化の U-1（193〜208・452 行）、manifest の 2 つの葉へ `targetBinding` を足す項（359 行）。`packages` には探した語は `http.rs` の 1 件（該当しない）だけだった |

`npm-credential-use.md` の 61・75 行は、基点に宣言が無い事を書いた【事実】の行で、対象に入れていない。

### 4.3 実装（未 merge の branch。`origin/develop` には無い）

| branch（commit、PR） | file | 行 | 内容 |
|---|---|---|---|
| `origin/feat/47-registration-with-96`（17c8370、#135） | `packages/superbash/src/config.rs` | 75〜78・117〜122・412・438〜450・461〜477 | `TargetBinding` の型（`credentialRef`・`targetArg`）と検査 |
| 同 | `packages/superbash/src/credential.rs` | 17・18 | 固定の `DEFAULT_TARGET_KEY` |
| 同 | 同 | 20〜25・62・126・159 | `Scope::Session`、セッション単位の memory の保存（D2） |
| 同 | 同 | 58・119・135・147・156・168・179・192〜208・281〜283 | `put`・`get`・`record_path` の `target_key` の引数と、保存 path への使用 |
| 同 | `packages/superbash/src/mcp/server.rs` | 326〜335・390・421〜448 | 登録の後の `target_key` の決定、`targetBinding` のある葉の `targetArg` からの `target_key` の決定と `get` |
| 同 | 同 | 321・322・548・612 | `session:` の scopeId（D2） |
| `origin/feat/96-credential-manager`（0a170c1、#132） | `packages/superbash/src` の `config.rs`・`credential.rs`・`mcp/server.rs` | `config.rs` 74〜89・409〜425、`credential.rs` 17〜25・58・62・97〜192・265・267・388・389・430、`mcp/server.rs` 252〜258・287・318〜342・442（12・25・10 件） | `TargetBinding` の型と宣言の検査（`config.rs`）。`DEFAULT_TARGET_KEY`、`ScopeId::Session`、保存と読出しの引数 `target_key`、`record_path` が `targetKey` の sha256 を file 名に使う事（`credential.rs` 177〜180 行）。登録の `target` と実行引数からの `target_key` の決定、`manager.get(&scope, &b.credential_ref, &target_key)`、`Scope::Session`（`mcp/server.rs`）。docs の 6 file の該当は件数だけで、行は【未確認】 |
| `origin/feat/96-target-binding`（19c3188） | 同じ 3 file | `config.rs` 74〜89・409〜425、`credential.rs` 17〜25・58・62・97〜192・265・267・388・389・430、`mcp/server.rs` 252〜258・287・318〜342・442（12・25・10 件） | grep の出力（1 行 170 文字まで）は、行番号・内容とも `origin/feat/96-credential-manager` と同じだった。file の全体が同じかは【未確認】 |
| `origin/candidate/96-target-key-normalize`（1257e70） | 同じ 3 file | `config.rs` 74〜89・409〜425、`credential.rs` 17〜25・50・55・88・92・127〜222・295・297・418・419・460・697・698、`mcp/server.rs` 252〜259・288・319〜345・445（12・29・12 件） | 上の 2 つの branch と同じ種類の箇所に加えて、`normalize_target_key`（`credential.rs` 25 行の定義、`mcp/server.rs` 254・335 行の呼出し）と、その試験 `target_key_tests`（`credential.rs` 697 行）が在る |
| `origin/feat/112-gitea-use`（d727c69、#138） | `packages/commands/.manifest/toolconfig.json` | 511〜513・567〜569 | 葉 2 つの `targetBinding`（`targetArg` は `url`） |

`origin/feat/111-npm-use`（c6797c4）・`origin/feat/52-github-api`（ae85fd7）・`origin/feat/46-github-registration`（ee6d8ca）の `packages` には、探した語は `http.rs` の 1 件（該当しない）だけだった。

### 4.4 独立試験（未 merge の branch）

| branch（commit、PR） | file | 行 | 内容 |
|---|---|---|---|
| `origin/test/137-target-key`（0e9754d、#140） | `packages/superbash/tests/target_key_137.rs` | 151・181 ほか（11 件） | 合成の葉の `targetBinding`（`targetArg` は `target`）。11 件のうち 40・495・671・725・759・760・804 行は `targetBinding` の有無を説明する comment |
| 同 | `packages/superbash/tests/gitea_target_137.rs` | 11・15・199、試験 275・339・378 行 | `targetKey` を正規化した URL とする前提。`t3_real_gitea_uses_only_the_token_registered_for_the_same_target`・`t3_real_gitea_trailing_slash_is_the_same_target_in_register_and_use`・`t3_real_gitea_sub_path_is_a_separate_target` |
| `origin/test/97-credential-manager`（32acb13） | `packages/superbash/tests/credential_manager.rs` | 170・195・891 | 合成の葉の `targetBinding`、`t57_target_key_comes_from_the_returned_target`。同じ file は `origin/integration/80-06-credential-manager`（9cac5c6）と `origin/test/137-target-key` にも在る（どちらも 3 件） |
| `origin/feat/47-registration-with-96`（17c8370、#135） | `packages/superbash/tests/register_v12_state.rs` | 145・147・191 | 合成の葉の `targetBinding` |
| `origin/test/108-npm-use`（6043a41、#127） | `packages/commands/tests/npm-credential-use.test.js` | 378（残りの 19 件は 37・262〜533） | 378 行は「#111 の code では葉に `targetBinding` が付いていない」と書く注記である。残りの 19 件は、試験の中の関数 `targetArgs`（37 行。空の配列を返す）とその呼出しで、宣言の `targetArg` では無い |
| `origin/test/104-npm-registration`（c1bd772） | `packages/commands/tests/helpers/npm-register.js`・`packages/commands/tests/npm-register.test.js` | 41・454（各 1 件） | 該当しない。当たった語は npm の値の名前 `session` で、管理キーの語では無い |

`target_key_137.rs` の t1・t2 の試験（580〜807 行。未登録・`scope_invalid`・`scope_unbound` の時に葉を起こさない事、env と sandbox）は、名前の上では target に依らない。試験の本体が `targetBinding` の葉を使うので、宣言の形が変われば合成の構成の修正が要る。試験の期待が変わるかは【未確認】。

`origin/test/109-github-use`（3382b96）・`origin/test/102-gitea-registration`（8a1c005）・`origin/test/103-github-registration`（b5c9d02）・`origin/test/82-credential-register`（51a4920）の `packages` には、探した語は `http.rs` の 1 件（該当しない）だけだった。

### 4.5 現行の実装（`origin/develop` 0ab2d5d）

| file | 行 | 内容 | 矛盾する決定 |
|---|---|---|---|
| `packages/commands/src/gitea/lib/credential.ts` | 41〜43 | `giteaProvider(target)` が、`protocol://host` の sha256 の先頭 32 文字に `.json` を付けた名前の file を使う。同じ接続元キー・同じ command でも、host ごとに別の資格情報になる | D3 |
| 同 | 82・86・91 | `giteaProvider(target)` を渡す箇所と、`registerProjectToken(target, …)`・`projectToken(target, …)` の引数 `target` | D3（file 名を対象に依らなくする時に、引数の扱いの確認が要る） |

変えない物（指示 `bb-n621dy`。新しい決定はしない）:

- header が無い時の `scope_unbound`、複数・型に合わない時の `scope_invalid`、他の scope へ fallback しない事（`packages/commands/src/lib/credentials.ts` 5・90・101 行）。
- 再登録の扱いと、異なる command 間の共有（D4 で未決定）。この文書は足さない。

### 4.6 最小 I/F（#47 と #96 の境界）

【事実】`origin/feat/47-registration-with-96` 17c8370 の `packages/superbash/src/credential.rs` の公開の I/F は次である。

| 行 | 現在の形 | D2・D3 に合わせる変更 |
|---|---|---|
| 18 | `pub const DEFAULT_TARGET_KEY` | 削除する（D3） |
| 24 | `pub enum ScopeId { Session(String), Project(String) }` | `Session` は D2 と矛盾する。header が無い時は現行の `scope_unbound` を変えないので、`Session` は修正対象である |
| 115 | `put(scope, credential_ref, target_key, credentials)` | `put(scope, command_name, credentials)` にする（D3。下の「保存キーの command 名」） |
| 152 | `get(scope, credential_ref, target_key)` | `get(scope, command_name)` にする（同上） |

呼ぶ側（同じ branch の `packages/superbash/src/mcp/server.rs`）:

- 326〜330 行: 登録の後に `job.target` から `target_key` を決める処理を除く。
- 421〜448 行: 葉の `targetArg` から `target_key` を決める処理を除き、`get` を 2 つの引数で呼ぶ。
- 319〜322 行: `session:` の scopeId の分岐（D2）。

**保存キーの command 名**（指示 `bb-rshnce` の (1)。第 2 稿の「`target_key` だけを除く」は、任意の `credentialRef` が別の保存の軸になり得るので訂正した）

- #96 の内部の I/F は、`put(scope, command_name, credentials)` と `get(scope, command_name)` である。
- `command_name` は、呼ぶ側が解決したトップレベルの command 名である（`gitea`・`github`・`npm`。葉の名前ではない）。登録と実行は同じ名前を使う。
- 【事実】同じ branch の `packages/superbash/src/config.rs` 189〜215 行の `resolve` は、語の並びの先頭（190 行）で、トップレベルの `Command` を名前で引く（193 行）。トップレベルの名前は、この既存の解決から取る。新しい解決の規則は足さない。
- 【事実】`packages/superbash/src/mcp/server.rs` 237〜243 行は、`NewRegistration` の `command` に `plan.command` を、`credential_ref` に plan の `credential_ref` を渡す。`plan.command` が submit の葉である事は Board の記載（`bb-rshnce`）で、この文書の作成者は `plan_submit` の中を読んでいない（【未確認】）。登録の側は、葉の名前をそのまま保存キーに使わず、既存の `resolve`・`split_seq`（`config.rs` 171 行）で得るトップレベルの名前を使う。
- 異なる command 間の共有は足さない。呼んだ command が同じでない時の既存の拒否（1.4 節の `credentials.ts` 264 行）を維持する。

**manifest の宣言と stdin**（指示 `bb-rshnce` の (2)）

- 新しい manifest の I/F は作らない。既存の `register.credentialRef` と、葉の `targetBinding.credentialRef` は、接続と資格情報の要否の宣言として、現時点では維持する。
- 除くのは、`targetArg` による保存先の選択だけである。
- `credentialRef` の値は、トップレベルの command 名と同じ値である現行の個別の宣言を使う。任意の `credentialRef` で別の command の資格情報を参照しない。
- 宣言の名前の変更と新しい共有は別の判断で、この文書は決めない。
- stdin の既存の形 `{credentialRef, credentials}` は、名前を増やさずに維持する。

**対象・scope・登録の相関**（指示 `bb-rshnce` の (3)）

- `completed.target` は認可対象の内容だけである。保存にも lookup にも使わない。
- 既存の個別の側の、認可対象と権限の検証は維持する。共通の側に provider 固有の比較は足さない。
- header が無い時・型に合わない時の既存の拒否を維持するので、`Scope::Session` での保存は廃止する。
- 登録の相関に使う owner・registrationId・登録の state は、保存キーとは別の物で、この廃止の対象に入れない。

### 4.7 独立試験（T3）の名前と引数

| file（branch） | 行 | 名前・引数 | 要る変更 |
|---|---|---|---|
| `gitea_target_137.rs`（`origin/test/137-target-key`） | 201 | helper `register(manager, url, token, what)`。中で `put(&ScopeId::Project(..), "gitea", target, &credentials)` を呼ぶ | `put` の 3 つ目の引数 `target` を除く |
| 同 | 275・339・378 | `t3_real_gitea_uses_only_the_token_registered_for_the_same_target`・`t3_real_gitea_trailing_slash_is_the_same_target_in_register_and_use`・`t3_real_gitea_sub_path_is_a_separate_target` | 対象ごとの別レコードが前提で、D3 と矛盾する。対象が合わない時の失敗の形は使用時検証で、個別仕様の範囲である（この文書は決めない） |
| `credential_manager.rs`（`origin/test/97-credential-manager`） | 635・891 | `t34_other_target_is_not_registered`・`t57_target_key_comes_from_the_returned_target` | 対象ごとの別レコードが前提で、D3 と矛盾する |
| 同 | 659・674・692 | `t36_session_scope_is_per_session`・`t37_session_and_project_do_not_cross`・`t38_session_is_memory_only_and_project_survives_restart` | セッション単位の scope が前提で、D2 と矛盾する |
| 同 | 647 | `t35_unit_is_credential_ref` | 同じトップレベルの command の中の葉どうしは、同じ資格情報を受け取る（管理キーが同じなので、共有ではなく同一である）。異なるトップレベルの command は従来どおり分ける。試験の名前と期待は、この単位（`command_name`）へ再設定する |
| 同 | 905 | `t58_no_header_and_no_session_is_scope_unbound` | 条件に「MCP セッションも無い」を含む。期待が変わるかは【未確認】 |
| 同 | 162・175 | helper `leaf(name, options, binding)`・`registrable(name, credential_ref, fields, submit)` | `binding` の中の `targetArg` を除く |
| `target_key_137.rs`（`origin/test/137-target-key`） | 143 | helper `leaf(name, options, binding)` | 同上 |

この表の変更は、既存の試験の期待を弱める物ではない。ADR 0001 による契約の変更に合わせた、期待の再設定である（指示 `bb-rshnce` の (4)）。

#137 の独立試験の新しい場合（S1〜S7）。Board の記載による分類は次の 4 つである。S1〜S7 の本文と、番号ごとの対応は、この文書の作成者は読んでいない（【未確認】）。

| 分類（Board の記載） | 期待（この文書の 1 章・4.6 節から言える範囲） |
|---|---|
| 同じキーで別の session | 同じ接続元キー・同じ command なら、session が変わっても同じ資格情報を受け取る（D2） |
| 異なるキー | 接続元キーが違えば、別の資格情報である。他のキーの資格情報は受け取らない |
| 複数の対象が共存できない事 | 同じ接続元キー・同じ command の資格情報は一件で、対象ごとの別レコードは無い（D3）。2 つ目の登録が置換か拒否かは未決定（D4） |
| 非露出 | 資格情報の値が応答・記録に出ない事。既存の期待を変えない |

### 4.8 #47 担当の差分の反映（指示 `bb-wp7d2j`）

この節の行番号と内容は、#47 担当の報告（Board の中継 `bb-wp7d2j`、対象は `origin/feat/47-registration-with-96` 17c8370）による。この文書の作成者は、この節の行を読み直していない（【未確認】）。4.6 節の行番号は作成者が読んだ範囲で、範囲の取り方が違う。

| 箇所（`packages/superbash/src/mcp/server.rs`） | 担当の報告 | この仕様での位置づけ |
|---|---|---|
| 533〜554 行（caller） | header が無い時に session scope へ fallback する | 修正対象（D2）。header が無い時は、現行の拒否（`scope_unbound`）を変えない。session への fallback は置かない |
| 553 行（owner） | 登録の相関に使う MCP session ID | 保存キーとは別の物である。D2 が否定するのは保存キーとしてのセッション ID で、登録の相関の owner は対象に入れない |
| 305〜339 行（store） | `Scope::Session`・`target_key`・`put` | 修正対象（D2・D3）。4.6 節の `put`・`get` の変更と同じ箇所である |
| 初期の `input.target` と `completed.target` の仮の比較 | 登録の入力と完了の対象を比べる | 対象の検証は、保存キーではなく個別側（資格情報の内容と使用時検証）の範囲である（1.2 節）。`completed.target` は認可対象の内容だけで、保存キーにも lookup にも使わない。共通の側に provider 固有の比較は足さない（4.6 節） |
| 登録の state（`Step::Completed`・`StoreJob.target`・apply 407〜420・620・854〜876 行） | 登録の完了から保存までに `target` を運ぶ | `target` を保存キーへ渡す経路は修正対象（D3）。`target` を資格情報の内容として運ぶ事は妨げない |
| `StoreJob.command` | 未使用で、`credential_ref` を保存の軸に使っている | 1.4 節の単位（既存の Gitea はトップレベルの command `gitea`）と合わせる箇所である。`gitea` では command 名と `credentialRef` の値が同じである。保存の軸は 4.6 節の `command_name`（解決済みのトップレベルの command 名）で、`credential_ref` の値は保存の軸に使わない（指示 `bb-rshnce`。第 2 稿の「この文書は決めない」を訂正した） |

境界と未決定:

- #96 の側の境界は、scope・`put`・`get`・`record_path`・`targetBinding` である（担当の報告）。4.6 節の表と同じ範囲である。
- Registry の create は登録 ID の単位である（担当の報告）。同時の再登録の扱いは未決定で、この文書は足さない（D4）。
- #137 の独立試験の担当は、S1〜S7 の場合分けを整理済みである（Board の記載: 同じキーで別の session、異なるキー、複数の対象が共存できない事、非露出）。S1〜S7 の本文は、この文書の作成者は読んでいない（【未確認】）。4.7 節の試験の変更は、この整理に合わせて確かめる。

### 4.9 修正 Issue の対応表と残作業（指示 `bb-2h59ia`）

この文書と ADR 0001 は docs だけである。実装・試験・個別仕様の修正は、次の Issue で行う。

| 修正 Issue | 範囲 | この文書の該当箇所 |
|---|---|---|
| #96 | 共通の資格情報の管理（`credential.rs` の `put`・`get`、`ScopeId::Session`、`DEFAULT_TARGET_KEY`、葉の `targetBinding` の `targetArg`） | 4.6 節 |
| #47 | 登録（`mcp/server.rs` の caller・store、登録の state から保存までの `target` の経路、保存キーに使う command 名） | 4.6・4.8 節 |
| #137 | 独立試験（名前・引数・期待の再設定、S1〜S7） | 4.7 節 |
| #46 | GitHub の登録（branch `origin/feat/46-github-registration`）。`register.credentialRef` の値は、トップレベルの command 名と同じ `github` を使う | 1.4・4.6 節。この branch の他の修正箇所は、この文書の作成者は洗い出していない（【未確認】） |

#137 の実測（Board の記載。この文書の作成者は実行していない）:

- 指示 `bb-2h59ia` の記載は次である。「#137実測基点 0ab2d5d 3pass1Red S6（同じキー+giteaにA/B別token両立）を履歴の合成対照/正式合格条件でない」。
- S6（同じ接続元キーと `gitea` に、A・B の別の token が両立する場合）は、履歴の合成の対照である。正式の合格条件ではない。D3 では、同じ接続元キー・同じ command の資格情報は一件である。
- 3 pass・1 Red のどの番号が Red かは、上の記載より先は、この文書の作成者は確かめていない（【未確認】）。

残作業（この PR では行っていない）:

- 旧い個別の利用仕様（#105 GitHub・#106 npm・#107 Gitea）は `origin/develop` に無く、各 feature branch（`origin/docs/105-github-use-spec`・`origin/docs/106-npm-use-spec`・`origin/docs/107-gitea-use-spec`）に在る。4.1 節の 6 file と同じ、ADR 0001 とこの文書を優先する注記を、各 feature branch で足す必要がある。

## 5. 次に決める事（決める人: 本人。確認の経路: Sam）

1. Q-5 は 1.4 節で訂正した（既存のトップレベルの command 単位を変えない）。本人の確認は Sam の経路で受ける。既存の宣言（`register.credentialRef`・`targetBinding.credentialRef`）は維持する。宣言の名前の変更と新しい共有は別の判断である（4.6 節）。
2. Q-3（ヘッダーが無い時の挙動）。新しい決定が出るまで既存の拒否を維持し、`Scope::Session` での保存は廃止する（4.6 節）。
3. Q-1・Q-2（再登録の扱い、異なるコマンド間の共有）。
4. Q-4（値の形式の制約）。

## 6. 確認の範囲

- 読んだ物: `origin/develop` 0ab2d5d の `docs/specs` の 7 file、4.2〜4.4 に行番号を書いた file の該当行（grep の出力）、ADR 0001。
- 第 2 稿で追加で確かめた物: `origin/feat/96-credential-manager` の docs で語が当たる 10 file のうち、9 file は `origin/develop` と blob が同じである。`docs/handoff-96-credential-manager.md` だけがこの branch に在る（経緯の記録なので一覧に入れない）。`origin/feat/96-credential-manager` と `origin/feat/96-target-binding` の `config.rs`・`credential.rs`・`mcp/server.rs` は blob が同じである。4.3 節のこの 2 点の【未確認】は解けた。Issue #145 の本文は 2026-12-31 に読んだ。
- 読んでいない物: grep の出力で切れた 140〜200 文字より後ろ、本人の会話の原文、Issue #96 の最新の本文。
- 実行していない物: build、試験。この文書は docs だけの追加である。
