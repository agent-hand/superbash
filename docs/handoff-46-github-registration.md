# 引継ぎ: #46 GitHub App の登録（実装）

- worktree: `repo/impl-46`、branch: `feat/46-github-registration`、基点: `0ab2d5d`
- 仕様: `docs/specs/github-credential-registration.md`（#100）、`docs/specs/credential-interface.md`（#89）
- 状態: **未完了**（draft PR #128 を出した。develop へは merge していない。残りは下の「最新状態」の節）

## 最新状態（2026-12-31、App Manifest flow への改訂。Board 指示 `bb-zo7yh1`）

この節が最新。下の節（「旧: 固定 URL を葉へ配線した後」以降）は全て古い状態で、食い違う所はこの節が正しい。

- worktree: `repo/impl-46-manifest`、branch: `feat/46-github-manifest-registration`、基点: `ee6d8ca`（旧 branch `feat/46-github-registration` と draft PR #128 は触っていない）
- 正本: PR192 固定 `0622e5bc20ef1a3c36161f72aa597a32bdd5fb1b` の `docs/specs/github-app-manifest-registration.md` 3〜6 章（作業用の写しは repo の外の `.scratch/sb46-manifest-ctx/spec.md`）
- 状態: **未完了**。葉の実装と合成試験まで。push・PR・merge はしていない（Sam の指示後）。

### 実施内容

- `src/github/lib/manifest.ts`（新規）: 初回の経路の部品。`manifestName`・`ownerOf`・`buildManifest`・`manifestAction`・`installUrl`・`convertManifest`。conversion の応答の `pem`・`webhook_secret` は戻り値に入れず保持しない。
- `src/github/lib/app.ts`（新規）: `existing.registration.app` の型と検査。`appOf`・`existingOf`・`registrationOf`・`installationFor`・`ownerMatches`・`holds`。
- `src/github/lib/registration.ts`（書替え）: 初回は manifest → conversion → install → authorize → 確認 → completed。`existing.registration.app` が正しい形なら同じ App の認可から始める。形の違う `existing` は `invalid_input`、再認可の code 交換の失敗は `exchange_failed` で止まり、初回の経路へ移らない（App を自動で作り直さない）。`Deps.resolveAppConfig` は除いた。`interaction` に `post: { fields }` を足した。
- `src/github/lib/register.ts`（書替え）: resolver を除き、stdin の要求の `existing` を渡す。`GITHUB_ENDPOINTS` は基点 `ee6d8ca` から在る物をそのまま残した。
- `tests/github-manifest.test.js`・`tests/github-app.test.js`・`tests/github-registration.test.js`（新規、全て合成 fixture）。
- `tests/github-usage.test.js`（新規、commit `013a06d` の後に追加）: T-15。利用の葉（`repo create`・`release create`）の source が `registration`・`existing`・App の設定を読まず、登録の部品と互いに import しない事を見る。利用の葉の file は基点 `ee6d8ca` から変えていない（`git diff --stat` が空）。
- `tools/github/dist/{cli,main}.mjs` を build し直した。
- 分担: 初回の部品と再認可の部品を subagent 2 つへ file 境界で分けた。再認可側（`app.ts`）は完了、初回側（`manifest.ts`）の subagent は完了しなかったので親が書いた。統合は親。

### 検証の結果（実測）

- 新しい GitHub の試験 4 file: 28 件中 28 件成功（登録の 3 file が 26 件、T-15 の `github-usage.test.js` が 2 件）。
- T-15 を足した後の `node --test tests/*.test.js`: 148 件、成功 142、失敗 5、skip 1（失敗は下と同じ 5 件。skip の 1 件は `upload/release: darwin 以外では終了 4、受け口と一時保存を作らない` で、GitHub の登録とは別の試験）。
- `node --test tests/*.test.js`（build の前）: 146 件、成功 140、失敗 5。
- 失敗 5 件は基点 `ee6d8ca` の写し（`git archive`）でも同じ 5 件で失敗する（基点: 120 件、成功 114、失敗 5）。内訳は葉の一覧の期待値 4 件（`exitcodes.test.js` 2・`publish.test.js` 1・`spec.test.js` 1）と、`static.test.js`「宛先を持たない」1 件（`register.ts` の `GITHUB_ENDPOINTS` の行）。今回の変更で増えた失敗は無い。
- `npm run build`: 成功。`tools/github/dist/cli.mjs credential register` へ `{"op":"begin","input":{},"context":{}}` → `{"kind":"failed","reason":"app_config_missing"}` で終了 0。JSON でない stdin → 終了 2、stdout は空。

### 未実施・未検証

- 実際の GitHub との通信・App 作成・conversion・install・認可は一切していない（不許可）。試験は全て合成 fixture で、実 provider の応答の形（V4・V5）は確かめていない。
- 共通側（#193・#194）との結合。`interaction.post`（form の中継 page）と begin の `existing` は葉の側だけの実装で、共通側が受ける事は確かめていない。Rust の試験は実行していない。
- T-5・T-6 は仕様 6.4 の表で「共通」の項目で、葉の試験は書いていない（共通側の担当）。葉の項目 T-11〜T-15 には試験が在る。ただし T-15 は source を読む静的な検査で、`registration` の無い `credentials` を渡して通常の command を実際に走らせる試験ではない（利用の葉は host の `gh` を起動するだけで credential record を読まないため）。
- #196 の独立試験・#103 の試験との合成は実行していない。

### Sam の判断 `bb-3iv3ii` の反映（2026-12-31。この節が、上の「実施内容」「検証の結果」と下の「旧: Sam への確認事項」より新しい）

判断の原文（Board 経由、sam-http 由来、2026-12-31T05:57Z。受領は返信済み）の要点と、葉へ入れた差分。

1. manifest の `url` 欄。判断: 既定値 `https://github.com/agent-hand/superbash` を固定する。`endpoints.home` は合成 fixture 用の注入だけで、未指定の時に GitHub の web の基点を使わない。
   - 差分: `register.ts` に `MANIFEST_HOME`（上の値の定数 1 行）を足し、葉の入口は `{ home: MANIFEST_HOME, ...(io.endpoints ?? GITHUB_ENDPOINTS) }` を渡す。`registration.ts` は `home` が無い時に web の基点で代えるのを止め、manifest を組む順 2 で `app_config_missing` を返す（`home` を使わない再認可の開始は進む）。
   - `GITHUB_ENDPOINTS` の行は基点 `ee6d8ca` と同じ字面のまま（#103 の static の例外が完全一致の 1 行を前提にするため。`grep -cxF` で src・dist の 3 file とも 1 件）。途中で一度この行に `home` を足したが、戻して別の定数に分けた。
2. 再認可の利用機能。判断: installation の権限からは「選択可能な候補」だけを出す。権限が在る全機能を黙って登録しない（#100 5.3・6.1）。R2 の既存の対象確認の input で候補を示して選ばせ、R3 で再照合する。候補外・権限不足は拒否。追加の画面・新しい保存欄・App の作り直しは無し。初回の選択の契約は変えない。
   - 差分: 再認可の R2 の確認画面に `features`（multiselect、候補だけ）を足した。再認可の `context` は `features` を持たず `reauth: true` と `candidates` を持つ（`context` は step の間の受け渡しで、credential record の欄は増やしていない）。R3 は選ばれた機能を検査する: 未選択・知らない機能は `invalid_feature_selection`、候補外は照合の要求を出す前に `feature_not_permitted`、候補を示した後に権限が減っていれば再照合で `permission_missing`。`candidates` と `features` の両方を持つ `context`・`reauth` の形違いは `invalid_input`。初回の確認画面は `target` だけのまま。
3. T-15。判断: 実行側 #196 の独立試験の項目で、静的な検査だけで完了扱いにしない。`tests/github-usage.test.js` は補助の検査として残すが、T-15 は**未完了**（#196 の側）。

検証（実測、この反映の後）:

- GitHub の試験 4 file: 30 件中 30 件成功（反映の前は 28 件。足した 2 件は「再認可: 機能は候補から選ばせ…」と「manifest の url: endpoints.home が無い時は…」）。
- `node --test tests/*.test.js`: 150 件、成功 144、失敗 5、skip 1。失敗は基点 `ee6d8ca` と同じ 5 つの試験名（葉の一覧 4 件と static「宛先を持たない」1 件）。
- static「宛先を持たない」の失敗の message は変わった。反映の前: `src/github/lib/register.ts に /['"`]https?:\/\/[A-Za-z0-9]/`（`GITHUB_ENDPOINTS` の行）。反映の後: `src/github/lib/register.ts に /https:\/\/github\.com\//`（`MANIFEST_HOME` の行）。試験の数は増えていないが、掛かる検査は増えている。
- `npm run build`: 成功。build 済みの葉へ `{"op":"begin","input":{},"context":{}}` → `{"kind":"failed","reason":"app_config_missing"}`、終了 0。JSON でない stdin → stdout は 0 byte。
- 利用の葉の file は基点から無変更（`git diff --stat ee6d8ca` が空）。

未解決・未検証（この反映で増えた物）:

- `MANIFEST_HOME` の行（src と dist の各 1 行）は、#103 の static の例外（`GITHUB_ENDPOINTS` の完全一致の 1 行だけ）に入っていない見込み。#103 の試験との合成はこの反映の後に実行していないので、合成で static が Red になるかは未検証。例外へ足すかは #103 の担当と Sam の判断（Board へ報告した）。
- 再認可の確認画面の `multiselect` と `candidates` を共通側（#193・#194）が中継できる事は確かめていない。
- 実際の GitHub では何も確かめていない（既定値の repo が public である事は Sam の側の確認で、この作業では確かめていない）。

### 旧: Sam への確認事項（`bb-3iv3ii` で回答済み。下の 2 点は反映の前の状態）

1. manifest の `url` 欄の値。URL の定数は足さず、`endpoints.home` で外から受け、無い時は web の基点を入れている（仮置き）。
2. 再認可の時の利用機能。入力画面を通らないので、installation の実際の権限が満たす機能を採っている。

### 残作業・再開の手順

1. `cd repo/impl-46-manifest/packages/commands && node --test tests/github-*.test.js` で 30 件成功を再現する。全体は `node --test tests/*.test.js`（失敗は上の 5 件だけのはず）。
2. agent-messenger の `check_messages` で Board の続報を確かめる。確認事項 2 点は `bb-3iv3ii` で回答を受け、反映した（上の節）。残るのは `MANIFEST_HOME` の行の static の例外の扱いと、レビューの後の source-only PR の指示。
3. T-15 は実行側 #196 の独立試験で確かめる（`bb-3iv3ii`）。この branch の静的な検査だけでは完了ではない。
4. #193・#194 共通側の実装との結合で、`post`・`existing` の形を確かめる（未実施）。仕様の写し（`.scratch/sb46-manifest-ctx/spec.md`）との照合は先頭 `f01222a` で済ませた: 3.2 の `post`（`{ fields: Record<string,string> }`）、4.2 の R1（`existing` の形違いは `invalid_input`、`context` は `phase:'oauth'`・`app`・`reauth:true`）、R2（code 交換の後、installation が在れば `input`、無ければ同じ App の install）、R3（`credentials.registration` に同じ `app`）は、実装と `tests/github-registration.test.js` の試験に合っている。これは仕様の文と葉の合成試験の照合で、共通側の code との照合ではない。
5. push・PR・merge・close は Sam の指示を受けてから。

## 旧: 公式の GitHub の固定 URL を葉へ配線した後（2026-12-31、worktree `repo/impl-46`）

下の 3 つの「旧」の節より新しい。食い違う所はこの節が正しい。

### 実施内容

- `packages/commands/src/github/lib/register.ts` に `GITHUB_ENDPOINTS`（web は `https://github.com`、api は `https://api.github.com`）を置き、葉の本番の経路（`credentialRegister`）は `io.endpoints ?? GITHUB_ENDPOINTS` を渡す形にした。URL の定数は src ではこの 1 か所だけ。`registration.ts` は宛先を外から受ける形のまま。
- `tools/github/dist/{cli,main}.mjs` を build し直した（定数が各 1 行入る）。
- 文字列の分割と、static の規則の緩和はしていない。`tests/static.test.js` は変えていない。
- 上の配線は commit `d968441` として `feat/46-github-registration` へ push した。remote の branch と draft PR #128 の head が `d968441` で一致する事を読み戻した（draft・OPEN）。この追記の commit で head は進む。
- PR #128 の本文の末尾に「追記（head d968441）: 公式の GitHub の固定 URL の配線と、既知 Red」の節を足した（読み戻しで「既知 Red」の記載を確認）。元の本文は repo の外の `.scratch/impl46/pr128-body.before.md` に残した。
- `bb-y7x3tt` の準備操作は実施した（2026-12-30T17:00:38Z）。対象の 1 枠だけに `/new` と enter を各 1 回送り、どちらも終了 0。`--force` は使っていない。送信の後、対象の jai-tui と peer の PID は同じで、画面は空の prompt と「新しい会話」の表示。結果は Board へ返信済み。
- `bb-vuc90b` への結果の報告（配線・検証の件数・finish gate）も Board へ返信済み。この追記の時点で続報は無い。

### #103 の独立試験との合成（2026-12-30T17:10Z ごろに実測。#103 の tests はこの branch に入れていない）

- SB-103-github-registration-test から連絡を受けた（正式な経路ではないので、承認済みの指示としては扱っていない。書かれた事実は下の通り自分で確かめた）。
- draft PR #130（`test/103-github-registration`、`develop` 宛て、draft・OPEN）。確かめた時点の head は `826d118`。試験の固定 SHA は `7ee3a093cc00cd7008abe6c245d7208d9918e694` で、PR の head の祖先。`develop` との差は `packages/commands/tests` の 7 file だけ。
- 合成の実測: この branch の `26be93a` の tree に固定 SHA の `packages/commands/tests` を重ねた物を、repo の外の `.scratch/impl46/combo-7ee3a09` に `git archive` で展開して実行した。`node --test` は **184 件中 183 成功・0 失敗・1 skip**（終了コード 0）、登録試験 2 file は **45 件中 45 成功**。この branch だけの 5 失敗（葉の一覧 4 + static 1）は合成では 0 件。worktree と branch は変えていない。
- 接点 1（static）: #103 の側が許すのは次の完全に同じ 1 行だけ、file ごとに 1 回まで（連絡の内容）。この branch では 3 file とも `grep -cxF` で 1 件と確かめた。字下げ・comment・key・名前・置き場所を変える時は、先に #103 の担当へ連絡する。
  - `src/github/lib/register.ts`: `export const GITHUB_ENDPOINTS: Endpoints = { web: 'https://github.com', api: 'https://api.github.com' };`
  - `tools/github/dist/cli.mjs`・`main.mjs`: `var GITHUB_ENDPOINTS = { web: "https://github.com", api: "https://api.github.com" };`
- 接点 2（葉の一覧）: #103 の側は `github credential register` を `exitcodes.test.js`・`publish.test.js`・`spec.test.js` に足した（連絡の内容）。葉の名前・順・終了 code の説明を変える時も、先に連絡する。
- 未決: #103 の tests をこの branch へ取り込むか・その時期は Sam の判断待ち。Board へ判断を頼んだ。PR #130 は Sam のレビューを受けていない（連絡の内容）。上の finish gate の「static の調整の後の再実行」「葉の一覧 4 件」は、合成では解消を確かめたが、この branch 単体では失敗 5 件のまま。

### Board の指示（どちらも sam-http 由来。受領は返信済み）

- `bb-vuc90b`（2026-12-30T16:56Z）: (a) #96 の schema の受け側が実装されるまで draft のまま保つ。見込み待ちで止まらず、今できる製品コードを完了する。(b) 公式の GitHub の固定 URL を、必要な src の箇所と直接生成の dist だけに狭く許可する。static の期待の調整は #103 の独立試験の担当が行い、製品の担当は配線を先に実装して良い。唯一の既知 Red として明記する。文字列の分割・全体の緩和は禁止。(c) Messenger の改名は Sam の peer 一覧で確認済み。JAI の内部に正規の機能が無いなら、直接の書換えは不要。
- `bb-y7x3tt`（2026-12-30T16:57Z）: #46 とは別の 1 回だけの準備操作（cmux の対象 1 枠の確認と `/new`）。記録は repo の外の `.scratch/cmux-new-bb-y7x3tt.txt`。#46 は続行。

### 検証の結果（配線の後、commit の前の作業ツリーで実行）

- `npm run build`: 終了コード 0。
- `packages/commands` の `node --test`: 137 件中 **131 成功・5 失敗・1 skip**。失敗は、前からの 4 件（葉の一覧の期待値に `github credential register` が無い）と、**既知 Red 1 件**: `tests/static.test.js` の「宛先を持たない: …URL の定数・URL を組む code が無い」。上の固定 URL の定数に掛かる。`bb-vuc90b` (b) で許可された物で、期待の調整は #103 の担当。
- #103 の登録試験（`test-103` の未追跡の 3 file を一時的に写して実行、後で除いた）: **45 件中 45 成功**。
- build 済みの葉へ、App の設定が無い状態で `begin` を渡す: 出力は `{"kind":"failed","reason":"app_config_missing"}`、終了コード 0。
- repo の外の煙試験: **29 件中 29 成功**（承認済みの試験ではない）。

### 未実施・未検証（finish gate）

- static の期待の調整（#103 の担当）が入った後の `node --test` の再実行。
- 葉の一覧の期待値 4 件の解消（#103 の追加差分が要る）。
- #96 の受け側（`register.credentialRef`）が `develop` に入った後の、Rust の server での manifest の読込み。
- App の設定の本番の resolver（配備口は未合意）。今の葉は App の設定が無く、`app_config_missing` を返す。
- 公式の GitHub への実通信、WebView の実証、T4 の server 結合。
- PR #128 の CI の結果。

### 再開の手順

1. `cd repo/impl-46/packages/commands && npm ci && npm run build && node --test` で 131・5・1 を再現する。
2. 下の「旧: commit 641e8f3」の節の再開の手順 2 で #103 の登録試験の 45 成功を再現する。
3. `check_messages` で Board の続報を確かめ、#103 の static の調整と葉の一覧の差分、#96 の受け側が入ったら取り込んで、上の finish gate を順に確かめる。

## 旧: draft PR #128 を出した時点（固定 URL の配線の前）

下の 2 つの「旧」の節より新しく、上の「最新状態」の節より古い。

### 実施内容

- branch `feat/46-github-registration` を origin へ push し、draft PR #128（https://github.com/agent-hand/superbash/pull/128、`develop` 宛て）を作成した。作成の時点の head は `641e8f3`（remote の branch と PR の一覧で読み戻した）。この追記の commit で head は進む。
- repo の外の煙試験 `.scratch/impl46/smoke.cjs` を、今の接点（camelCase の key、`endpoints`、厳しくした `isRegistrationRequest`）に書き換えた。古い版は `.scratch/impl46/smoke.old-keys.cjs` に残した。製品コードと独立試験は変えていない。
- agent-messenger の名前を `SB-46-github-registration`、要約を「#46 feat/46-github-registration …」に設定した（Board の指示 `bb-7ovqst`）。

### Board の指示（`bb-7ovqst`、sam-http 由来、2026-12-30T16:52Z。受領と結果は返信済み）

- #46 の作業は続行する。
- agent-messenger と JAI のセッション名を `SB-46-github-registration` にする。実行中の会話を `/new`・再起動しない。

### 検証の結果

- 煙試験（書き換えた後）: **29 件中 29 成功**（終了コード 0）。合成 fixture だけを使う。承認済みの試験ではなく、repo には入れていない。
- `set_name`・`set_summary` は成功の応答を得た。自分の側での読み戻しは出来ていない（`list_peers` は他のセッションだけを返し、`get_broker` は登録名を返さない）。Board の側での確認を頼んだ。
- #103 の登録試験の 45 件成功と、`node --test` の 132 成功・4 失敗・1 skip は、下の「旧: commit 641e8f3」の節の結果のまま。PR を出した後に実行し直していない。

### 未実施・未検証

- JAI 側の正規のセッション名の変更。手元の道具に該当する物が無く、セッションの記録にも名前の欄が無いので、実施していない。記録の file は書き換えていない。Board へ手順の指示を頼んだ。
- 下の「旧: commit 641e8f3」の節の「未実施・未検証」のうち、push と PR 以外は全て残っている（葉の本番の経路の `endpoints` と固定 URL、App の設定の本番の resolver、Rust の server での manifest の読込み、葉の一覧の期待値 4 件、実通信・WebView の実証、T4 の server 結合）。
- PR #128 の CI の結果は確かめていない（2026-12-30T16:54Z の時点で check は 0 件）。
- **#96 への依存（2026-12-31 に確認）**: manifest（`packages/commands/.manifest/toolconfig.json`）の `github.register` は `credentialRef: "github"` を持つ。`origin/develop`（`0ab2d5d`）の `toolconfig.schema.json` と `packages/superbash/src/config.rs` には `credentialRef` が無く（grep で 0 件）、この branch と `repo/impl-47` の schema の `register` は `additionalProperties: false` で、`credentialRef` を定義していない。受け側（schema の `register.credentialRef` と `config.rs` の `credential_ref`）が在るのは `repo/impl-96` の作業ツリーだけで、その HEAD は `develop` と同じ `0ab2d5d`（commit されていない）。確認は key の比較と grep による。schema の検証器（`jsonschema`・`ajv` は手元に無い）と Rust の server での読込みは実行していない。#96 の受け側が `develop` に入るまで、この manifest が server で読めるかは未検証。

### 再開の手順

1. `gh pr view 128 --repo agent-hand/superbash` で PR の状態と CI を確かめる。
2. agent-messenger の `check_messages` で Board の続報（セッション名の確認、#103・#47 の後継の進み、App の設定の配備口の判断）を確かめる。2026-12-30T16:56Z ごろ、Board へ次の 3 点の判断を頼んだ（`bb-7ovqst` への返信。この追記の時点で回答は無い）: (a) #96 の受け側（`register.credentialRef`）が `develop` に入る見込みと順番、#46 は #96 の後に merge する前提で draft のまま待つので良いか。(b) `static.test.js` 53 行目の規則に掛かる、公式の GitHub の URL の固定 URL 化の例外の可否（決まるまで葉の本番の経路への `endpoints` の配線には着手しない）。(c) JAI 側のセッション名変更の手順。
3. 下の「旧: commit 641e8f3」の節の再開の手順 1・2 で試験の結果を再現する。
4. static の例外が決まったら、公式の GitHub の URL を固定 URL として置き、葉の本番の経路へ `endpoints` を渡す。
5. #103 の葉の一覧の追加差分と #47 の schema 側が入ったら取り込み、失敗 4 件の解消と server での読込みを確かめる。

## 旧: #103 の登録試験に接点を合わせた時点（commit 641e8f3、PR を出す前）

下の「旧: T1 の配線」の節より新しく、上の「最新状態」の節より古い。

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

### `bb-gw8o4v`: 既存 PR128 への提出の照合（2026-12-31。この節が上のどの節よりも新しい）

指示（Board 経由、Sam）: 製品 code と static・独立試験は変えない。PR128 と機能 7 の正式な最新 head に対する祖先・差分を照合し、通常の fast-forward で PR128 を更新でき、差分が製品の葉・対象の補助試験・docs・dist だけなら push と提出をする。force 無し、新しい重複 PR 無し。`MANIFEST_HOME` の行の static の例外は、#196 の独立試験の担当へ Sam が連携する（この branch では対応しない）。

照合の実測（push の前。固定 SHA `bd306832ac03b09cddf0c0bd7233d5fe535bf742`）:

- PR128: OPEN・draft、base `develop`、head branch `feat/46-github-registration`、head `ee6d8ca`。`closingIssuesReferences` は空、`mergeable` は `UNKNOWN`（照会の時点）。#46 を題に持つ open の PR は 128 だけ。branch `feat/46-github-manifest-registration` の PR は無い。
- `ee6d8ca` は `bd30683` の祖先（behind 0 / ahead 6）。通常の fast-forward で更新できる。
- `ee6d8ca..bd30683` の差分は 11 file: 葉 4（`src/github/lib/` の `app.ts`・`manifest.ts`・`register.ts`・`registration.ts`）、補助試験 4（`tests/github-app`・`github-manifest`・`github-registration`・`github-usage` の各 `.test.js`）、dist 2（`tools/github/dist/cli.mjs`・`main.mjs`）、docs 1（この文書）。
- 機能 7 の head `origin/integration/80-07-github-registration` = `9691d42`。merge-base は `0ab2d5d`。80-07 に在ってこの branch に無い commit は 7 件、逆は 14 件。80-07 が merge-base から変えた 10 file と上の 11 file に重なりは無く、3 者 merge の試算（`git merge-tree`）で競合の印は 0。
- `origin/develop` = `0ad7c99`: behind 51 / ahead 14。重なる file は無く、競合の印は 0。

#103 の独立試験との合成の実測（worktree の外の写し `.scratch/sb46-manifest-ctx/combo-bd30683-7ee3a09…`。`bd30683` の `packages/commands` に、#103 の固定 SHA `7ee3a09` の `tests/` を重ねた。この branch と #103 の試験は書き換えていない）:

- 全体 197 件、成功 158、失敗 38、skip 1。
- **#103 の登録試験 2 file（`github-register-cli.test.js`・`github-register.test.js`）は 45 件中、成功 8・失敗 37。** PR128 の本文に在る旧 head の時の記録は 45 件中 45 成功だったので、Manifest flow への書替えの後に 37 件が失敗へ変わった。
- 37 件の失敗の message の内訳: 30 件は「順 2: failed の reason: app_config_missing」（期待 interaction、実際 failed）、6 件は「begin: failed を期待した。kind: input」、1 件は「App の設定が無いので failed」。
- #103 の helper は `createGithubRegistration({ resolveAppConfig, endpoints, now })` で、`endpoints` に `{ web, api }` だけを渡す（`home` は無い）。App の設定を resolver で渡す前の契約の形。失敗の原因は message と helper の該当行を読んだだけで、個々の試験は追っていない（未確定）。
- static「宛先を持たない」は 1 件失敗（`src/github/lib/register.ts` の `MANIFEST_HOME` の行。52 行目の `https://github.com/` の検査）。
- この branch の補助試験 4 file は、合成でも 30 件中 30 件成功。

未達のまま（完了ではない）:

- T-15 は実行側 #196 の独立試験の項目。この branch の `github-usage.test.js` は補助の静的な検査だけ。
- 共通側 #193・#194 との合成、Rust の試験は未実施。
- 実際の GitHub との通信・App の作成・conversion・install・認可は一切していない。
- #103 の登録試験 37 件の失敗と、static の `MANIFEST_HOME` の行。どちらも独立試験の側の判断が要り、この branch では直していない。

push と PR128 の本文の更新は、この追記の commit の後に行う。結果は下の追記を見る。追記が無い時は未実施として扱い、`git ls-remote origin refs/heads/feat/46-github-registration` と `gh pr view 128 --repo agent-hand/superbash` で確かめる。

### bb-gw8o4v の結果: push と PR128 の本文の更新（2026-12-31。この節が最新）

- push: 実施済み。force 無しの fast-forward で feat/46-github-registration を ee6d8ca から ff395b07848bbfc1c91b25731454a1c38785aac6 へ更新した（git ls-remote で確認）。製品 code の先頭は bd30683 のまま。この節の commit も同じ branch へ push する（引継ぎ文書だけの変更）。
- PR128 の本文: 更新済み。先頭行は Closes #46。最新の節に head・差分 11 file・補助試験 30 件中 30 件成功・#103 との合成（登録試験 45 件中、成功 8・失敗 37）・未達（T-15、共通合成、実 provider）を書いた。旧本文は下に「古い」と明記して残した。
- 更新の後の照会（gh pr view 128）: OPEN・draft、mergeable=MERGEABLE、mergeStateStatus=CLEAN、closingIssuesReferences（Development）は 空（#46 が入っていない。要対応）。
- していない事: merge、close、draft の解除、新しい PR の作成、force push、製品 code と static・独立試験の変更、再試験。
- 旧本文の写し: 作業ディレクトリの .scratch/sb46-manifest-ctx/pr128-body-before.md（repo の外）。

残作業・再開の手順（指示が届いてから）:

1. Board（bantou-board）の未読を check_messages で読む。この節の報告の後は、指示が無い限り作業しない。
2. #103・#196 の独立試験の側が新しい契約（Manifest flow、MANIFEST_HOME の行の例外）へ直された後、その SHA の tests を worktree の外の写しへ重ねて合成を実測し直す。
3. 共通側 #193・#194 の確定の後、post・existing の結合と Rust の試験を実測する。
4. 実際の GitHub での確認は、Sam の明示の指示が在る時だけ行う。

### bb-gw8o4v の追記: Development が空の理由と残り（2026-12-31。上の「結果」の節への補足）

- PR128 の本文の先頭行は `Closes #46` だが、`gh pr view 128 --json closingIssuesReferences` は本文の更新の後も空だった（2 回の照会で同じ）。
- 実測: PR128 の base は `develop`、repo の default branch は `main`。GitHub は default branch 向けの PR でだけ closing keyword を解釈するので、これが原因と見ている（推定。GitHub の画面では確かめていない）。
- Development への #46 の紐付けは未達。base を変える事と、画面からの手動の紐付けはしていない（指示の範囲の外。Sam の判断を待つ）。
- 引継ぎの commit `9060bdc` の push の直後の照会は mergeable=UNKNOWN（GitHub の再計算中）。その前の head `ff395b0` の時点では MERGEABLE・CLEAN だった。最新の値は `gh pr view 128 --repo agent-hand/superbash --json mergeable,mergeStateStatus,headRefOid` で確かめる。

### bb-tq9px1: 確認の入力で宣言外の key を拒否する最小修正（2026-12-31。この節が最新）

- 指示: Board `bb-tq9px1`（from `sam-http`）。範囲は既存 `resumeConfirm` の許可 key の検査だけ。
- worktree・枝: `repo/impl-46`、`feat/46-github-registration`。修正前に `ee6d8ca` から固定 head `463b307`（`origin/feat/46-github-registration`）へ fast-forward した。
- 製品 commit: `d244ac22c5c4af38cd8589962857327486e2b649`（親は `463b307`）。

実施内容:

- `packages/commands/src/github/lib/registration.ts` の `resumeConfirm`: `event.values` が object で、確認画面が宣言した欄（初回は `target`、再認可は `target` と `features`）以外の key を持つ時、`failed('invalid_input')` を返す。検査は target の照合と `verify`（fetch）の前に在る。
- reason を `invalid_input` にした根拠: 仕様 `docs/specs/github-credential-registration.md` の 8 章 P01〜P03 が「値が画面定義に合わない」を `invalid_input` としている。T01・T02 が求めるのは `failed` である事だけで、5.3 は `failed` の理由の値を未確定としている。
- `tools/github/dist/cli.mjs`・`main.mjs` を `npm run build` で再生成した（各 +2 行）。
- 変えていない事: 権限・対象の照合、credentials の欄、repository の入力 I/F（足していない）、`event.values` が object で無い時の結果（従来どおり `invalid_target_selection`）、`resumeFeatures` と callback 系。

変更ファイル（3 file、+8 行）: `packages/commands/src/github/lib/registration.ts`、`packages/commands/tools/github/dist/cli.mjs`、`packages/commands/tools/github/dist/main.mjs`。この節の追記は別の commit。

実測（各 1 回、修正後の作業ツリー。commit の前）:

- `node --test tests/github-registration.test.js`: 11 件中 11 成功。
- `node --test tests/github-*.test.js`（4 file）: 30 件中 30 成功、失敗 0、skip 0。
- 一時の合成確認（repo の外の `.jai-tmp/sb46-confirm-check.cjs`。追跡していない。fetch は偽）: 15 件中 15 成功。初回に `repository`・`repositories`・`owner`・`features`・値が undefined の key を足すと `failed/invalid_input` で fetch 0 回。再認可に `repository`・`owner` を足すと同じ。宣言どおりの入力は初回・再認可とも `completed`。候補外の target、values 無し・配列・空は従来どおり `invalid_target_selection`。
- dist: `npm run build` をもう 1 回行い、`tools/*/dist/*.mjs` の sha256 が一致。build と上の試験は、どれも 1 秒未満。
- `git diff --check`: 出力なし。

未実施・未確認:

- #196 の独立試験の全件（別担当が固定候補の後に行う）、`packages/commands` の全体試験、Rust・全 workspace、実際の GitHub での確認。
- `resumeFeatures` は `values.features` と `values.owner` だけを読み、宣言外の key の検査は無い（code の読取り。今回の範囲の外で、変えていない）。
- 読取りだけの独立レビュー（サブエージェント）は、この追記の時点で結果が未着。
- push と Board への固定候補の報告は、この追記の commit の後に行う。この節の下に結果の追記が無い時は未実施として扱い、`git ls-remote origin refs/heads/feat/46-github-registration` で確かめる。

再開の手順:

1. `cd repo/impl-46 && git log --oneline -3 && git status --short`（製品 commit `d244ac2` と、この追記の commit が在り、変更 0 件である事）。
2. push が未実施なら、force 無しで `git push origin feat/46-github-registration`（fast-forward だけ）。その後 `git ls-remote` で head を確かめ、Board へ `bb-tq9px1` の返信で SHA を報告する。
3. 合成確認をやり直す時: `node ../../.jai-tmp/sb46-confirm-check.cjs`（`repo/impl-46` で）。

### bb-tq9px1 の結果: push（2026-12-31。この節が最新）

- push: 実施済み。force 無しの fast-forward で `feat/46-github-registration` を `463b307` から `45de72d1321e1bd1e9cc4e7f4fb215c39302855e` へ更新した（push の直前に fetch して `463b307` が祖先である事を確かめ、直後の `git ls-remote` で `45de72d` を確認）。
- 製品 code の先頭は `d244ac22c5c4af38cd8589962857327486e2b649`。`45de72d` とこの節の commit は引継ぎ文書だけの変更で、この節の commit も同じ枝へ fast-forward で push する。
- していない事: PR128 の本文の更新、merge、close、draft の解除、force push、push の後の再試験、`gh pr view` での照会。
- 読取りだけの独立レビュー（サブエージェント）: この節の時点で結果は未着。指摘の有無は未確認。
- 残り: Board へ `bb-tq9px1` の返信で固定候補の SHA を報告する。レビューの結果が届いたら Board へ伝える。#196 の独立試験の全件は別担当。
- 再開の手順: `git ls-remote origin refs/heads/feat/46-github-registration` が `repo/impl-46` の `git rev-parse HEAD` と一致する事を確かめ、Board の未読を `check_messages` で読む。
