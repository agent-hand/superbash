# 引継ぎ: #49 npm の資格情報登録・Granular Token 発行フローの実装

## 2026-12-31 正式 PR の準備: PR #184 向けの ff 候補と依存 merge 候補を local に作った（Board 指示 `bb-8detw2`、送り主 sam-http。この節が最新。push はしていない）

### 指示の要点

- 固定の局所候補 `45e28026f404c28a94ae6e72fd98d361b6ce1f37`（manifest `28180db`）を保全する。
- 専用 worktree・別 local 枝で、PR #184 へ manifest の最終 file と証跡 docs だけを載せる ff 候補を作る。
- 機能 9 の正式基点へ正式 feature6（`6896d2ea`）だけを合成する依存 merge 候補を別 local 枝で作り、push せず保全する。
- 既存の独立試験・製品の変更、試験の不要な再実行、外部認証、Actions、merge、close はしない。base 差分過大・remote 相違なら停止報告。

### 確認できた事実（2026-12-31 04:41Z〜04:50Z 頃、主 repo は `repo/develop`、origin `https://github.com/agent-hand/superbash.git`、fetch なし）

- remote の先端（`git ls-remote`）: `feat/49-npm-private-registry` = `350e53d9ff26a2e585a93cb1b492375a9a268855`、`integration/80-09-npm-registration` = `3213f4f11a43979ddfddb7cd555b702d865fea4b`、`integration/80-06-credential-manager` = `6896d2ea7724be923af7af58c2eed576e6c89be0`。候補の作成の後も同じ。
- PR #184: OPEN・draft、head `350e53d`、base `integration/80-09-npm-registration`、mergeable `MERGEABLE`、6 files +558 −10、本文 1 行目 `Closes #49`。`gh` の `baseRefOid` の表示は `4df141b`（base 枝の先端は `3213f4f`）。
- Development: PR #184 の `closingIssuesReferences` に #49。Issue #49（OPEN）の `closedByPullRequestsReferences` に #131 と #184。
- 親子: `350e53d` は `45e28026` の祖先。`3213f4f` は `45e28026` の祖先で、`350e53d` の祖先では無い。`6896d2ea` は `3213f4f`・`350e53d`・`45e28026` のどれの祖先でも無い。
- `350e53d..45e28026` は 154 commit、47 files +17865 −231（共通依存を含む）。このため `45e28026` への ff はしていない。
- 固定候補は不変: `repo/cand-49-initial-select` は `7fcfc3d`（`candidate/49-initial-select-local`、作業ツリー clean）、`repo/impl-49-private` は `350e53d`。

### 作った物（どちらも local だけ。remote に枝は無い）

- ff 候補 A: worktree `repo/sb-49-pr184-ff`、枝 `candidate/49-pr184-manifest-docs-local`、commit `2fb216416e8204a2ab63e13205b5268e02052492`（親 `350e53d`、ahead 1・behind 0）。
  - 変更は 2 file だけ: `packages/commands/.manifest/toolconfig.json`（20 行）と `docs/handoff-49-npm-registration.md`（107 行）。`git diff --stat 350e53d 2fb2164` は 2 files +123 −4。
  - 2 file の blob は固定候補 `45e28026` と一致（manifest `248cfd08dc62b6efb20708944f425bd7895aa456`、docs `8cc4d76cac044a038987e4ab88641156fd02c32b`）。manifest は `28180db` の blob とも一致。
  - `git diff --stat 3213f4f...2fb2164` は 7 files +679 −12。
  - この節の追記は、A の上の別の docs だけの commit である（SHA は `git log` で読む）。
- 依存 merge 候補 B: worktree `repo/sb-49-dep-f6-on-f9`、枝 `candidate/80-09-dep-feature6-local`、commit `d28b6606a55adcad15639c4fa2e24825dafba287`（親 1 `3213f4f`、親 2 `6896d2ea`、merge-base `0ab2d5d92ca344707c5a59c65c941515d960fe63`）。
  - 競合は 2 file: `packages/superbash/src/config.rs`（3 か所）、`toolconfig.schema.json`（1 か所）。`git merge-file --theirs` で競合の塊だけ `6896d2ea` 側を採った。解消の結果の blob は 2 file とも `6896d2ea` の blob と一致（`config.rs` `6953643f`、schema `e4bd3d32`）。
  - 機能 9 側（`7c9399d`）の既存検査 `check_credentials`（`register.credentialRef` の空の拒否）は残っている（`config.rs` 393・510・528 行）。消えたのは doc comment の 2 行だけ。
  - `git diff --shortstat 3213f4f d28b660`: 42 files +17198 −231。`git diff --stat 6896d2ea d28b660`: 22 files +3875 −65（機能 9 側の file）。
  - B の manifest は `3213f4f` と同じ blob（`b21a00c8`）。A を B へ合成する試算（`git merge-tree <mb> B A`、mb `1b24188`）の競合の印は 0。

### 停止の理由（判断を仰ぐ点）

- A の manifest は欄の型 `select` と `options` を使う。`toolconfig.schema.json` の `"select"` は `3213f4f`・`350e53d` に 0 件、`6896d2ea`・B に 1 件。`config.rs` の `FieldType` は `3213f4f` では `Text`・`Password` だけである。
- このため、A だけを PR #184 へ push すると、B が機能 9 の基点へ合流するまで、PR #184 の head の manifest は base の schema・読込みが受けない形になる見込みである（source の読取りによる判断。読込みの実行では確かめていない）。
- push はしていない。A の push の時期（B の合流の後か）は Board・Sam の判断を仰ぐ。

### 検証

- A の manifest と B の schema は `JSON.parse` で読めた。
- `cd repo/sb-49-pr184-ff/packages/commands && node --test`（A 単体、1 回）: 113 件中 成功 109・失敗 3・skip 1。失敗は `tests/argv.test.js`・`tests/citty.test.js`・`tests/publish.test.js` で、3 file とも `Cannot find module 'citty'`（この worktree に `node_modules` が無い）。3 file は `350e53d` と A の間で変わっていない。成功として扱わない。

### 未実施・未確認

- push、PR #184 の更新・本文の編集、merge、close、Actions、外部認証（どれもしていない）。
- `cargo` の build・試験（A・B とも）、B の上での試験、A と B の合成の実物の作成と試験。
- A の manifest の schema 検査（`350e53d` の schema に対する実行）。
- 「葉 47/47 合格」の実測の記録は、この文書の中に見つけていない（`bb-oo9acd` の節に「47 件の試験は再実行不要」の記載と、接合試験 `1 passed; 0 failed` の記載が在る）。47 件は再実行していない。
- `node_modules` を入れた状態での `packages/commands` の全体試験。

### 再開の手順

1. `check_messages` で Board・Sam の返信（A の push の可否と時期、B の扱い）を読む。
2. `git -C repo/develop ls-remote origin refs/heads/feat/49-npm-private-registry refs/heads/integration/80-09-npm-registration` で remote が `350e53d`・`3213f4f` のままかを確かめる。異なれば停止して報告する。
3. push の指示を受けた時だけ: `cd repo/sb-49-pr184-ff && git push origin candidate/49-pr184-manifest-docs-local:feat/49-npm-private-registry`（force なし。ff で無ければ止める）。その後 PR #184 の head・files・Development を読み戻す。
4. B（`candidate/80-09-dep-feature6-local`）は親の処理を待つ。push しない。
5. 取り消し: `git -C repo/develop worktree remove ../sb-49-pr184-ff && git -C repo/develop branch -D candidate/49-pr184-manifest-docs-local`（B も同じ形）。固定候補 `repo/cand-49-initial-select` には触れない。

## 2026-12-31 表題・説明を両方対応の表現へ直し、接合試験を行った（Board 指示 `bb-oo9acd`、送り主 sam-http。旧記録。最新は上の `bb-8detw2` の節）

状態: 局所の候補だけ。push・PR・merge・close・Issue の変更はしていない。worktree `repo/cand-49-initial-select`、branch `candidate/49-initial-select-local`（upstream 無し）。

### 指示の要点（`bb-oo9acd`）

- 表題・説明を npmjs 専用から両方対応の表現へ最小変更する。manifest のみ。
- `registryType` は先頭 `npmjs` の既定選択で `required` を足さない。`registry` は任意。private 必須と npmjs＋非空 URL の拒否は葉で維持する。条件分岐の UI は足さない。
- 47 件の試験は再実行不要。初期画面 → 実 HTTP `register_submit` → 葉の合成の接合試験を行う。#47 の実装は変えない。固定 SHA と結果を提出して終了。
- 前の節の「判断を仰ぐ点」の 3 点は、この指示で決まった（1: 文言を直す。2: 葉で止める現状を維持。3: `required` 無し）。

### 変更（commit `28180db`、manifest だけ）

- `git diff --numstat 84167c8 28180db`: `2 1 packages/commands/.manifest/toolconfig.json`
- JSON として比べた差は 2 箇所で、要素 `npm` の中の差は 2 箇所（機械的に取り出した旧 → 新）:
  - `npm.register.screen.description`: null → "npmjs / Private Registry を選択し、Private Registry の場合は URL を入力"
  - `npm.register.screen.title`: "npmjs.com 接続" → "npm レジストリ接続"
- `28180db` の `register.screen.fields`（名前・型・候補）: `[["registryType", "select", ["npmjs", "private-registry"]], ["registry", null, []]]`。`required` の付いた欄: `[]`。
- 製品 code・試験・schema・dist・#47 の実装は変えていない。
- manifest に `npmjs.com` または `正規の registry` を含む行が 2 行残る（行 [369, 373]）。今回の指示の範囲に入るかは判断していない。

### 接合試験（合成。秘密・認可・外部アクセス無し）

- 方法: `packages/superbash/tests/gitea_scope_e2e.rs` の仕組み（実 HTTP の server、合成の sandbox）を写した一時の試験 file `tests/tmp_npm_initial_e2e.rs` に試験 `npm_initial_screen_submit_reaches_leaf` を足し、127.0.0.1 の合成 registry を相手に走らせた。試験 file は削除済みで repo には無い。写しは `/tmp/m49-e2e.rs`、記録は `/tmp/m49-e2e.log`（どちらも `/tmp` で、消える）。
- 結果: `test result: ok. 1 passed; 0 failed`。記録に残るのは成功した実行 1 回で、それより前の試行の有無はこの節を書く時点で確かめ直していない。
  - `register_tool`（`command: npm`）→ `ui://superbash/register?command=npm`。
  - その URI の resource: `registryType`・`private-registry`・`Private Registry`・`npmjs`・`<select`・`registry` の欄の 6 項目とも含む。命令の指定が無い `ui://superbash/register` は 6 項目とも含まない（診断の出力）。
  - `registryType: bogus`: `invalid_input`（`isError: true`）。registry への要求 0 件。
  - `npmjs`＋URL: `status: failed`、`code: registration_failed`。registry への要求 0 件。
  - `private-registry`＋合成 URL: `status: input_required`。registry への要求は `GET /-/static/ui-options.js` の 1 件だけで、`authorization` header 無し。その後 `register_cancel` で `cancelled`。
- 試験の時点の manifest は表題・説明の編集の後の物（作業ツリー。後で `28180db` として commit した内容と `cmp` で一致を確かめた退避 file と同じ）。

### その他の検証（表題・説明の編集の後、2026-12-31、macOS、local）

- `tests/npm-register.test.js` 21/21、`tests/npm-private-register-{interface,negative,success}.test.js` 26/26。
- `cd packages/commands && node --test`: 139 件中 成功 135・失敗 3・skip 1（前の節と同じ件数）。
- `cargo test --lib` 131/131、`cargo test --test consumer_schema` 2/2。
- schema（`/tmp` の `jsonschema`、Draft7Validator）: `b972f97`・`84167c8`・`28180db` とも誤り 0 件。陰性対照 3 種（候補の `label` を抜く、画面に未知の key、`description` を数値）はどれも 1 件を検出。
- Red: `cargo test --test gitea_scope_e2e` は 0/2（`gitea_scope_e2e.rs` の 363 行と 413 行で panic。`--test-threads=1` でも同じ）。manifest を `b972f97` と `84167c8` の内容へ一時的に戻しても同じ 2 件が同じ箇所で失敗した（今回の編集が原因では無い）。`docs/handoff-137-credential-scope-seed-test.md` に既に記録が在る。原因は調べていない。#47 の実装は変えていない。

### 未実施・未確認（成功として扱わない）

- 画面の実際の表示（browser・host での描画）、Linux での実行、実の registry・実の認証。
- 接合試験は `private-registry` の追加入力の画面までで止めた。`username`・`password` の送信より先と、`npmjs`＋空の経路（外部の `registry.npmjs.org` へ出るため）は、実 HTTP では走らせていない。
- `gitea_scope_e2e` の 2 件の失敗の原因。

### 再開の手順（この節が最新）

1. `check_messages` で Board・Sam の返答を読む。`bb-oo9acd` は「固定 SHA・結果提出、終了」で、追加の指示が無ければ作業は無い。
2. `cd repo/cand-49-initial-select && git status --short && git log --oneline -4` で候補の状態を確かめる（push していない）。manifest の固定 SHA は `28180db`。
3. 正式の統合・push・PR への反映は親が行う。この担当は指示無しに行わない。

## 2026-12-31 局所の候補で npm の初期画面に区分の選択を足す（Board 指示 `bb-x1m1k9`、方針確認 `bb-2nahy6`。旧記録。最新は上の `bb-oo9acd` の節）

状態: 局所の候補だけ。push・PR・Issue の変更はしていない。正式の統合は親が行う（`bb-2nahy6`）。この節は候補 branch の上にだけ在り、`feat/49-npm-private-registry`（PR #184）の文書には無い。

- worktree `repo/cand-49-initial-select`、branch `candidate/49-initial-select-local`（upstream 無し）。編集の前の HEAD は `b972f97`（`3213f4f` へ `350e53d`＝PR #184 の head と `e5df361`＝#182 の初期 select を局所 merge した物）。
- `config.rs`・`toolconfig.schema.json` は `e5df361` と同じ blob（前の確認）。#96 の取込みは局所の隔離合成だけで、PR へは混ぜない。
- 仕様: `d30f09c` の `docs/specs/npm-credential-registration.md` の 12.13・12.14。

### 変更 file

- `packages/commands/.manifest/toolconfig.json` だけ（16 行の追加、1 行の削除）。要素 `npm` の `register.screen.fields` を空配列から 2 欄にした。
  - `registryType`: `select`。候補は `npmjs`（先頭）と `private-registry`（表示 `Private Registry`）。
  - `registry`: 型の指定無し（text）。説明「Private Registry を選んだ時だけ必要。npmjs の時は空のままにする」。
  - どちらにも `required` は付けていない（担当の判断。submit を直接呼ぶ空 input の既存経路を保つため。Board の判断待ち）。
- 製品 code・試験・schema・`apps.rs`・dist は変えていない。title `npmjs.com 接続` も変えていない。

### 検証（2026-12-31、macOS、node v24.16.0、cargo 1.98.1、local。全て合成）

- #104 の固定の試験（無改変、編集の後）: `tests/npm-register.test.js` 21 件中 成功 21。`tests/npm-private-register-{interface,negative,success}.test.js` 26 件中 成功 26。
- 編集の前の同じ 26 件: 一時停止の無い 2 回は 26/26。途中で SIGSTOP の一時停止を挟んだ 1 回だけ 24/26（2 件が 20 秒超で応答 null）。一時停止が原因かは未確認。
- `cd packages/commands && node --test`（編集の後）: 139 件中 成功 135・失敗 3・skip 1。失敗は `argv`・`citty`・`publish` の 3 file で、manifest を HEAD へ戻しても同じ 3 file が失敗した（編集が原因では無い）。`argv`・`citty` は `Cannot find module 'citty'`。`publish` の失敗の中身は読んでいない。
- 葉の直接の呼出し（画面が送る形の値。`/tmp` の一時の試験で、repo には無い）: `npmjs`＋空の `registry` は interaction（`POST https://registry.npmjs.org/-/v1/login` の 1 つ）。`private-registry`＋URL は input（`username`・`password` の画面）。`npmjs`＋URL と、空の区分＋空は `bad_request`。`private-registry`＋空は `registry_invalid`。
- `cd packages/superbash && cargo test --lib`: 131 件中 成功 131（`--lib apps` は 9/9）。`cargo test --test consumer_schema`: 2/2。
- schema（`/tmp` に入れた `jsonschema`、Draft7Validator）: 編集の後の manifest は誤り 0 件、HEAD も 0 件。陰性対照（候補の `label` を抜く、欄に未知の key を足す）はどちらも 1 件を検出。
- 別 subagent の read-only の差分レビュー: 機能上の不一致は無し。要確認が下の 2 点。

### 判断を仰ぐ点（未決）

1. title `npmjs.com 接続` と、同じ要素の説明（「npmjs.com の資格情報の登録」「接続先は正規の registry に固定」）が、Private Registry を選べる画面と食い違う。12.14 は title の変更を求めていないので変えていない。
2. 既定の `npmjs` のまま URL を入れて送ると、葉が `bad_request` で止まる（`register.ts` 363 行。12.14 の「npmjs では private URL を使わない」には合う）。画面の側では止まらない。
3. 2 欄とも `required` 無しでよいか。

### 報告と返信待ち（2026-12-31。`f25725a` の後に追記）

- Board（peer `bantou-board`、`bb-x1m1k9` の reply、protocol `bantou-board`、pull）と Sam（peer `sam`、pull）へ、この節の事実と上の 3 点を送った。報告に書いた HEAD は `f25725a` で、これより後の commit はこの文書の追記だけである。
- 送信の後の `check_messages` は `No new messages.` だった。3 点はどれも未決である。
- `bb-2nahy6` の受領は、作業の途中で Board へ返信済み。

### 未実施・未確認（成功として扱わない）

- 実際の superbash（HTTP）で、画面 → `register_submit` → 葉の begin までを通した実行。値の受渡しは、code の読取り（`apps.rs` の `plan_submit`、`mcp-app/register.js`）と、葉の直接の呼出しと、`apps` の unit 試験で確かめただけである。
- 画面の実際の表示、`cargo test` の `--lib`・`consumer_schema` 以外の結合試験、Linux での実行、実の registry・実の認証。

### 再開の手順（旧記録。最新は文頭の `bb-oo9acd` の節）

1. `check_messages` で、上の 3 点への Board・Sam の返答を読む。
2. `cd repo/cand-49-initial-select && git status --short && git log --oneline -3` で、候補の状態を確かめる（push していない）。
3. `cd packages/commands && node --test tests/npm-register.test.js` と、`tests/npm-private-register-*.test.js` の 3 file で 21・26 を確かめる。
4. 返答で文言・必須の扱いが決まったら、manifest の同じ場所だけを直し、3 と `cargo test --lib` と schema の検証をやり直す。
5. 正式の統合・push・PR への反映は親が行う。この担当は指示無しに行わない。

## 2026-12-31 Private Registry の登録を既存の入口へ足す（Board 指示 `bb-77ism5`、送り主 sam-http。上の節より前の記録）

状態（最新。Board 指示 `bb-0kt0bd` の後）: 実装 `ce132f0205292361fa32c627a2ac323d35f6cd5d` を専用の remote branch `feat/49-npm-private-registry` へ通常 push し、draft の PR #184（base `integration/80-09-npm-registration`）を作り、Issue #49 の Development に紐付けた。merge・Issue の close はしていない。Issue #49 は OPEN。詳細は下の「push・draft PR・Development の紐付け」。この節の中で「push していない」と書く箇所は、`bb-0kt0bd` より前の記録である。C1 の初期画面の宣言（manifest）は未実装（下の「未達・阻害要因」）。実の registry での確認は 1 件もしていない。

- 対象: Issue #49（既存の製品への Private Registry の登録の追加だけ）。task 名 `SB-49-npm-private-registry-impl`、peer 名も同じ名前にした（`set_name`）。
- worktree `repo/impl-49-private`、branch `feat/49-npm-private-registry`（新規。起点は `1b24188`）。既存の `repo/impl-49`・branch `feat/49-npm-registration` は変えていない。取り消しは `git worktree remove repo/impl-49-private` と `git branch -D feat/49-npm-private-registry`。
- 仕様: #101 の `docs/specs/npm-credential-registration.md` の 12 章・12.13（指示の固定 `25f291dc`。読んだ写しは repo の外の `.scratch/sb49-priv-t1/spec.md`）。12 章は「仕様候補」で、承認済みの決定では無い。
- 独立試験: #104 の local の `c574550`。4 file（`tests/npm-private-register-success.test.js`、`tests/npm-private-register-negative.test.js`、`tests/helpers/npm-private-register.js`、`tests/helpers/npm-private-register-guard.mjs`）を repo の外の `.scratch/sb49-priv-t5/` へ取り出し、`git show c574550:<path>` との `diff -q` で 4 file とも一致を確かめた。この branch へ試験の file は入れていない。`repo/test-104-private-registry` の未 commit の変更（別担当の作業中）は読んでも使ってもいない。

### 実施内容（T1〜T5）

- T1: 仕様 12 章と既存の `register.ts`・`registry.ts`・`static.test.js`・独立試験の対応を読んだ。
- T2: `begin` の `input` が空の時は既存の npmjs の経路のまま。`input` は `registryType`・`registry` の 2 key だけを受ける。`registryType: "npmjs"`（`registry` 無しか空）は既存の経路、`"private-registry"` は Private Registry の経路、他は `bad_request`。Private Registry の `begin` は URL を `<base>` にして公開設定から版を読み、読めた時だけ `kind: "input"`（`username` text・`password` password、必須）を返す。context は `phase`・`registry`・`version` だけで、password は入れない。
- T3: 版は `6.11.6`・`7.0.0`・`7.2.1` だけを受ける。6 系は Basic で token の発行、7 系は Web login の後、その token の Bearer で token の発行。宛先はどれも `<base>` に相対の path を繋ぎ、origin と prefix が変わる時は要求しない。`redirect: 'manual'`。失敗から他の方式・再送へ進まない。
- T4: 発行された token を `whoami` で 1 回確かめ、`username` が入力の ID と完全一致の時だけ `completed`（`target` は `<base>`、`credentials` は `kind: "private-registry"`・`registry`・`token`・`expiresAt: null`）。失敗の時に失効の要求は送らない。
- T5: 下の「検証」。
- 受ける URL は https と、loopback（`127.0.0.1`・`localhost`・`[::1]`）の http だけ。userinfo 付きは受けない。
- 失敗の `reason` に足した 4 つ（`registry_invalid`・`version_unknown`・`auth_failed`・`verify_failed`）は、仕様 12.7 で値が未定のため、この実装の候補である。

### 変更 file（`ce132f0`）

- `packages/commands/src/npm/lib/private-registry.ts`（新規。相対の path、公開設定の接頭辞、版の一覧、`privateBase`・`privateUrl`・`publicVersion`）。
- `packages/commands/src/npm/lib/register.ts`（`begin` の入力の分岐、`privateBegin`・`privateIssue`・`callPrivate`、`resume` の `phase: private-auth`）。
- `packages/commands/tests/static.test.js`: 製品に固有の 2 つの文字列（公開設定の接頭辞、Web login の相対の path）の例外を、`src/npm/lib/private-registry.ts` と `tools/npm/dist/cli.mjs`・`main.mjs` の 3 file に限り、引用符付きの完全一致で足した。既存の試験の file を変えたのは、この 1 file だけである。
- `packages/commands/tools/npm/dist/cli.mjs`・`main.mjs`（build の生成物）。
- manifest（`.manifest/toolconfig.json`）と `toolconfig.schema.json` は変えていない。

### 検証（2026-12-31、macOS、node v24.16.0、local。全て合成。`ce132f0` の commit の後に走らせた）

- `cd packages/commands && node --test`: 158 件中 成功 157・skip 1・失敗 0。
- `node --test tests/npm-register.test.js`（npmjs の独立試験）: 21 件中 成功 21・失敗 0。
- #104 の `c574550` の 2 file（`.scratch/sb49-priv-t5/packages/commands` で、`SUPERBASH_TEST_NPM_CLI=<この worktree の tools/npm/dist/cli.mjs>` を付けて実行）: 23 件中 成功 23・失敗 0（P-S01〜P-S10、P-N01〜P-N13）。
- `npm run build` のやり直しで `tools/npm/dist/cli.mjs`・`main.mjs` の shasum は変わらなかった（commit の前に確認）。

### 未達・阻害要因（成功として扱わない）

- C1 の初期画面の宣言: 仕様 12.13 は `registryType` を「既存 `select` 型」と書くが、`toolconfig.schema.json` の欄の型は `text`・`password` だけで、`HEAD`・`origin/develop`・`develop`・`origin/integration/80-09-npm-registration`・`docs/101-npm-private-registry-spec`・`25f291dc`・`c574550` の 7 つの ref で `"select"` は 0 件だった。このため manifest の `register.screen`（`fields: []`）は変えていない。葉は `begin(input={registryType, registry})` を受けるが、画面からこの 2 つを入れる経路は無い。schema と共通 App の側の判断が要る。
- Issue の Development への紐付け: branch を push していないので行っていない（指示は push 無し）。Issue #49 の `closedByPullRequestsReferences` は PR #131 だけである。
- 実の registry・実の認証・実の token の発行は 1 件もしていない。対応の宣言はできない。
- 未実施: Linux での実行、Server 側との結合、`c574550` より後の #104 の試験（別担当が提出中の版）での実行、12.6 の明示の設定の I/F（未合意。実装していない）、loopback で無い http（未合意。受けない）。
- 軽量の subagent への分担はしていない（読取りも実装も、この担当が行った）。

### 報告と返信待ち（2026-12-31。`4eb9e71` の後に追記）

- Board（peer `bantou-board`、id `l5xjc8hf`）へ、指示 `bb-77ism5` の reply（protocol `bantou-board`、pull）を送った。内容はこの節の事実（場所、SHA `ce132f0`・`4eb9e71`、実装、変更 file、検証の 157・21・23、未達、未実施）である。
- Sam（peer `sam`、id `wlkcok91`）へ、結果の要点と判断を仰ぐ 4 点を送った（pull）。
- 判断を仰いだ 4 点: (1) `select` 型を schema と共通 App の側でどう扱うか（C1 の初期画面の宣言の前提）。(2) push してよいか（Development の紐付けの前提）。(3) 失敗の `reason` の 4 値（`registry_invalid`・`version_unknown`・`auth_failed`・`verify_failed`）でよいか。(4) `tests/static.test.js` の例外の扱いでよいか。
- 送信の後の `check_messages` は `No new messages.` だった。Board・Sam の返信は、この追記の時点で受け取っていない。4 点はどれも未決である。
- peer 名は `SB-49-npm-private-registry-impl` にした（`set_name`）。

### push・draft PR・Development の紐付け（2026-12-31。Board 指示 `bb-0kt0bd`、送り主 sam-http。`b7434a2` の後に追記）

- 指示の要点: 製品担当は manifest・schema・apps を追加で変えない（共通側の仕様は Sam が整理する）。T2〜T5 の履歴だけを Development に紐付ける。専用の remote branch へ通常 push し、draft の PR（`Closes #49`、旧 PR は保全）を作り、head と差分を両方向で確かめる。失敗の `reason` は候補のままで、既存の npmjs の語彙との対照だけを出す。`static.test.js` の例外の 2 文字列・3 file・差分を PR 本文に明示する。#104 の新版（PR #181 の最新の固定）の独立試験は、担当の修正の完了後に実行する。未達の初期画面を隠さない。merge・close はしない。
- 受領を Board へ返信した（`bb-0kt0bd` の reply）。上の「判断を仰いだ 4 点」のうち (1)・(2)・(3)・(4) は、この指示で扱いが示された（(1) は Sam が共通側を整理、(2) は push 可、(3) は候補のまま対照だけ、(4) は PR 本文に明示して Sam のレビュー用）。
- push: `git push -u origin feat/49-npm-private-registry`（通常の push。force 無し）。push の時の head は `b7434a22fabf5c310729f5441b83a6f8ffe18474`。
- PR: #184（https://github.com/agent-hand/superbash/pull/184）、draft、OPEN、base `integration/80-09-npm-registration`、head `feat/49-npm-private-registry`。本文の 1 行目は `Closes #49`。本文に、未達の初期画面、`static.test.js` の例外（2 文字列・3 file・差分）、失敗の `reason` の対照表、`c574550` の 23/23 と npmjs の 21/21 を書いた。本文の元は repo の外の `.scratch/sb49-priv-t1/pr-body.md`。
- head と差分の確認（作成の直後）: local と remote の head はどちらも `b7434a2`、`HEAD..origin/<branch>` と逆はどちらも 0 件、tree の差分は両方向とも無し。PR の file の一覧（6 file）は `git diff --name-only origin/integration/80-09-npm-registration...HEAD` と一致。manifest・schema・`mcp-app`・`apps.rs` に当たる file は差分に 0 件。merge-base は `1b24188`（作成の時点で、統合先 `4df141b` に対して ahead 3・behind 7）。
- Development: 作成の直後は PR #184 の `closingIssuesReferences` が空だった（既定 branch は `main`）。GraphQL の `addCloseIssueReferences`（`issueId`、`pullRequestIds`）で #49 と PR #184 を紐付け、両側を読み戻した（PR 側 `closingIssuesReferences` に #49、Issue 側 `closedByPullRequestsReferences` に #131・#184、Issue #49 は OPEN）。
- 旧 PR・旧 branch の保全: PR #131 は MERGED で head `1b2418875d23141ca81ad3b0d1ef7d95746e6b72`、紐付けは #49 のまま。remote の `feat/49-npm-registration` も `1b24188` のまま。
- この追記の commit を同じ branch へ通常 push する。push の後の head は、この文書には書いていない（`git log -1` と PR #184 で確かめる）。
- 未実施のまま: 初期画面の宣言（C1）、#104 の新版（PR #181）の独立試験での実行、実の registry での確認、Linux での実行、Server 側との結合。

### push の後の確認（2026-12-31。`da25f64` の後に追記）

- `da25f64`（上の節の追記）を通常 push した後、local と remote の head はどちらも `da25f643deee8fcc4417e43410668b643622218b`、tree の差分は両方向とも無し、PR #184 の file は 6 件で local の差分と一致、紐付けは PR 側 #49・Issue 側 #131・#184、Issue #49 は OPEN だった。
- mergeable: `gh pr view 184` は head `da25f64` で `mergeable: MERGEABLE`・`mergeStateStatus: CLEAN` を返した（push の直後は `UNKNOWN` で、取り直した値）。統合先 `4df141b` に対して ahead 4・behind 7。local の `git merge-tree --write-tree` は usage の表示で終わり、実行できていない。local での merge の試行はしていない。
- 仕様 branch `origin/docs/101-npm-private-registry-spec` が `25f291d` から `d30f09c` へ進んだ（1 commit、仕様 file に 10 行の追加。12.14「初期登録画面の選択欄の不足と最小接合（Sam技術候補）」）。読んだ範囲の要点: 12.13 の「既存select型」は後続の画面の型に限る。初期の `register.screen.fields` の `type:"select"` は #182（共通側）と #183（別担当の試験）で扱う。#49 の manifest は、区分 `registryType`（npmjs が最初の選択肢、private-registry の表示名は Private Registry）と、任意の text 欄 `registry` にする。12.14 は「Sam技術候補」で、承認済みの決定では無い。出力は 1 行 240 字で切って読んだので、各行の後ろは読んでいない。
- 12.14 に対して、この branch では何も変えていない（`bb-0kt0bd` の「manifest・schema・apps を追加で変えない」による）。葉の実装が 12.14 に合うか（private の URL の未入力を begin で拒否する、npmjs の時に private の URL を使わない、等）の照合はしていない。
- 結果の報告（Board への `bb-0kt0bd` の reply と Sam への送信）は、この追記の commit を push した後に送る。送信の成否と返信は、この文書には書いていない。

### PR #181 の最新の固定（26 条件）での実測と、仕様 12.14 の照合（2026-12-31。Board `bb-1fjjwb`。`1b51ed9` の後に追記）

- 指示: Board `bb-1fjjwb`（送り主 sam-http、2026-12-31T03:29Z）。PR #181 head `2726b50`（code `24f95f8`）の 26 条件を `ce132f0` の製品へ試験専用の隔離合成で適用して実測する。Red が在れば製品側だけを直し、test は変えない。manifest は #182 の select 対応まで触らない。#101 12.14（`d30f09c`）を読む。merge・close は無し。受領は Board へ返信した。
- 合成（2 回目。結果に使った物）: `git worktree add --detach .scratch/sb49-priv-t6-wt ce132f0`（repo の外の detached worktree）へ、`2726b50` の試験 5 file（`tests/helpers/npm-private-register-guard.mjs` `528113d`、`tests/helpers/npm-private-register.js` `ec088c8`、`tests/npm-private-register-interface.test.js` `221273a`、`tests/npm-private-register-negative.test.js` `b53ad24`、`tests/npm-private-register-success.test.js` `7afe1fa`）だけを重ねた。5 file の blob は `2726b50` と一致。`packages/commands/src`・`packages/commands/tools`・`toolconfig.schema.json` は `ce132f0` と差分無し。`tools/npm/dist/cli.mjs` の blob は `52facab` で、`ce132f0` とこの worktree の物と同じ。env の上書き（`SUPERBASH_TEST_NPM_CLI`・`SUPERBASH_TEST_NPM_REGISTER`）は外した。
- 結果（macOS、node v24.16.0、local。全て合成）: `node --test` の 3 file で 26 件中 成功 26・失敗 0・skip 0（P-I01〜P-I03、P-N01〜P-N13、P-S01〜P-S10）。終了 code 0。log は `.scratch/sb49-priv-t6/run2.log`。同じ合成先で既存の `tests/npm-register.test.js` は 21 件中 成功 21・失敗 0（`run2-npmjs.log`）。
- 1 回目の実行（結果に使っていない）: 試験 5 file だけを置いた `.scratch/sb49-priv-t6/packages/commands` で、`SUPERBASH_TEST_NPM_CLI` を付けて走らせた。P-N・P-S の 23 件は成功、I/F の試験 file は `Cannot find module './helpers/npm-register.js'` で読込みに失敗し、P-I01〜P-I03 は 1 件も実行されなかった（集計は 24 件中 成功 23・失敗 1。`run1.log`）。既存の helper `npm-register.js` を置かなかった合成の不足で、製品の失敗では無い。このため合成を作り直して 2 回目を走らせた。「1 回適用」の指示に対して、実行は合計 2 回である。
- 製品・test の変更: 無し。Red が無かったので製品は `ce132f0` のまま。この branch へ試験の file は入れていない。manifest・schema・apps も変えていない。
- 12.14（`d30f09c`）は全文を読んだ。葉の `begin` の実測（自作の probe `.scratch/sb49-priv-t6/probe-1214.test.js`。独立試験では無く、表示だけで assert は無い。同じ合成先の helper を使った。`probe.log`）:

| 入力 | 結果 | 要求 |
| --- | --- | --- |
| `registryType: private-registry`、`registry` の key 無し・空文字・空白だけ | `failed`、reason `registry_invalid` | 0 件 |
| `registryType: npmjs`、`registry` に private の URL | `failed`、reason `bad_request` | 0 件 |
| `registryType: npmjs`、`registry` が空文字 | `interaction`（npmjs の begin） | `POST https://registry.npmjs.org/-/v1/login` の 1 件。Private Registry へは 0 件 |
| `registryType` が候補外（`other`）・空文字 | `failed`、reason `bad_request` | 0 件 |
| `registryType` 無しで `registry` だけ | `failed`、reason `bad_request` | 0 件 |

- 12.14 との照合: 「private の URL 未入力を個別の begin で拒否」は、上の 1 行目の通り拒否する。「空 input の既存経路を維持」は P-I03 が通っている。「npmjs を選ぶ場合には private URL を使用しない」は、葉は URL を使わない（要求 0 件）が、無視して npmjs の begin へ進むのでは無く `bad_request` で失敗にする（`register.ts:363`）。12.14 は `registry` を常に表示する任意の text 欄とするので、npmjs を選んで URL を入れた送信は、今の葉では登録が始まらない。「使用しない」が「無視して進む」の意味かは、12.14 の文からは決まらない。Sam の判断待ちで、製品は変えていない。
- 未実施のまま: 初期画面の宣言（manifest。#182 の後）、Host が select の値を submit で渡せるかの確認、初期 manifest→HTML→`register_submit`→葉の経路（#183 の試験）、実の registry での確認、Linux での実行、Server 側との結合。
- 合成先の片付け: `git -C repo/impl-49-private worktree remove --force ../../.scratch/sb49-priv-t6-wt`（未追跡の試験 5 file が在るので `--force` が要る）。`.scratch/sb49-priv-t6/` は log と probe で、消しても repo に影響は無い。片付けはしていない。
- 結果は PR #184 のコメントにも書いた（https://github.com/agent-hand/superbash/pull/184#issuecomment-8243113605 。投稿の時の PR の head は 1b51ed9）。この節の追記は、1 回目の挿入が見出しの重複（「再開の手順（この節が最新）」が 2 か所）で中止になり、コメントの投稿の後にやり直した物である。Board・Sam への報告の成否は、この文書には書いていない。

### 再開の手順（`bb-77ism5` の時点の記録。最新は文頭の節）

1. `check_messages` で Board の返信を読む。
2. `cd repo/impl-49-private && git log --oneline -3 && git status --short` で、`ce132f0` とこの文書の commit が在り、作業ツリーが clean である事を確かめる。
3. `cd packages/commands && npm run build && node --test` と、上の「検証」の #104 の実行で 157・21・23 を確かめる。
4. `select` 型の扱いが決まったら、要素 `npm` の `register.screen.fields` に `registryType`・`registry` を足し、`spec.test.js` と全体の試験を通す。
5. push・draft PR #184・Development の紐付けは `bb-0kt0bd` で実施済み（上の節）。merge・close は、指示を受けてから行う。実装者は承認済みの独立試験を変えない。
6. manifest・schema・apps は、Sam の共通側の仕様が出るまで変えない（`bb-0kt0bd`）。手順 4 はその後である。着手の前に、仕様 branch の 12.14 を全文で読み（`git show origin/docs/101-npm-private-registry-spec:docs/specs/npm-credential-registration.md`）、葉の `begin` の入力の扱いを 12.14 と照合する。
7. PR #181 の最新の固定（head 2726b50）の 26 条件は bb-1fjjwb で実測済み（26/26。上の節）。#181 の head が進んだ時は、同じ合成の手順で走らせ直す。
8. npmjs を選んで registry に URL が入った時の扱い（今は bad_request）は、Sam の判断が出てから変える。判断が出るまで製品は変えない。

## 2026-12-31 PR #131 の base を統合先へ合わせ、candidate で確定 schema と照合する（Board 指示 `bb-po48gz`。上の節より前の記録）

状態: 製品 code・manifest・dist・試験は変えていない。この節の作業で変えたのは、PR #131 の base（`develop` → `integration/80-09-npm-registration`）と、この文書だけである。追加の実装は不要と判断した（要素 `npm` の `register` 宣言は `42e886d` で実装済みで、#96 の schema に合う）。この節より下は、それより前の記録である。

- 指示: Board `bb-po48gz`（送り主 sam-http、2026-12-30T20:22Z）。PR #131 と worktree `repo/impl-49` を保全して引継ぐ。#104 は PR #125 で統合先へ merge 済み（merge `575a3032`）。統合先は `integration/80-09-npm-registration`。
- 固定 SHA: PR #131 の head は、この節の追記の前で `26f7742126f10d119ef7366fcccb5c3eaf127097`（製品の最後の変更は `42e886d`）。統合先 `575a3032bb9580b2c77b7dbff49c0ad93de94b9e`。#96 の head `0a170c1f2bb71b0354c7715d0dc18bd3e555a4b7`（PR #132、base `develop`、OPEN）。独立試験の固定 `3a62f0a`。

### 照合の結果

| 対象 | 結果 |
|---|---|
| 独立試験の 3 file の blob（`npm-register.test.js` `fce60bb`、`helpers/npm-register.js` `ab284ba`、`helpers/npm-register-guard.mjs` `741a348`） | `3a62f0a`・#104 head `c1bd772`・統合先 `575a303`・PR head `26f7742` で同じ。`repo/impl-49` での 21 件の再実行はしていない（同一 source のため） |
| manifest の `npm.register`（`available: true`、`credentialRef: "npm"`、`screen.fields` は空、`submit.command: npm credential register`、`args.stdinJson: true`） | #96 head `0a170c1` の schema の `register` が受ける key の範囲に収まる。初期画面に Token・password の欄は無い |
| `fb19024..0a170c1` の `toolconfig.schema.json`・`packages/superbash/src/config.rs` | 差分無し |
| 統合先 `575a303` の schema・`config.rs` | `origin/develop` `0ab2d5d` と差分無し。`credentialRef` を持たない。`origin/integration/*` のどの branch の schema にも `credentialRef` は無い。#96 は統合先の祖先ではない |
| PR head の manifest 対 統合先の schema（`.scratch/t49/validate.cjs`。自作で ajv ではない） | 不合格 1 件（`$.commands[1].register: additional property credentialRef`） |
| PR head を統合先へ merge する時の衝突（`git merge-tree` の旧形式） | 衝突の印 0。統合先の側で merge-base `3a62f0a` から変わった file は `docs/handoff-104-npm-registration-tests.md` だけ |

### candidate での合成検査（local だけ。push していない）

- worktree `repo/cand-49-on-96`、branch `candidate/49-npm-register-on-96`、head `a9be3eb4aad2d243df8ac4f46bd8867f9aabc159`。#96 head `0a170c1` へ PR head `26f7742` を `git merge --no-ff` した物で、衝突は無かった。schema・`config.rs` の blob は `0a170c1` と同じ、manifest の blob は `26f7742` と同じ、試験 3 file の blob は `3a62f0a` と同じ。
- 消す時: `git -C repo/develop worktree remove ../cand-49-on-96` と `git -C repo/develop branch -D candidate/49-npm-register-on-96`。

| 対象（macOS、node v24.16.0、local。全て合成） | 結果 |
|---|---|
| manifest の全体 対 candidate の schema（`validate.cjs`） | 合格 |
| `packages/superbash` の `cargo test --no-fail-fast` | 全 target 失敗 0（`gitea_scope_e2e` は 2 件中 2 成功） |
| `node --test tests/npm-register.test.js` | 21 件中 成功 21・失敗 0 |
| `packages/commands` 全体の `node --test`（`node_modules` 無し） | 113 件中 成功 109・skip 1・失敗 3。3 file（`argv`・`citty`・`publish`）が `Cannot find module 'citty'`。#96 head 単独の worktree `repo/impl-96` でも同じ 3 file が失敗する（92 件中 成功 88・skip 1・失敗 3） |
| 同（`repo/impl-49/packages/commands/node_modules` への一時の symlink。citty 0.2.2、esbuild 0.28.2） | 158 件中 成功 157・skip 1・失敗 0 |

- 一時の symlink の下で `node scripts/build.mjs` をやり直すと、dist の 8 file に 2 行ずつの差分が出た。差分は bundle された citty の path の comment 行（`// node_modules/citty/...` → `// ../../../impl-49/packages/commands/node_modules/citty/...`）で、symlink が原因である。symlink は消し、dist は `git checkout -- packages/commands/tools` で commit 済みの状態へ戻した。candidate の中に実の `node_modules` を入れた build の再現性は確かめていない。

### 外部の変更

- PR #131 の base を `develop` から `integration/80-09-npm-registration` へ変えた（`gh pr edit 131 --base`）。戻す時は `gh pr edit 131 --base develop`。読み戻し: state OPEN、head `26f7742`（変更無し）、`mergeable` MERGEABLE、`mergeStateStatus` CLEAN、`closingIssuesReferences` に #49、Issue #49 の側の `closedByPullRequestsReferences` に #131、Issue は OPEN。PR の差分は 13 file。Actions の check は無い。
- PR #131 の本文は変えていない。本文の「入れる順」の節は base が `develop` の時の記述のままである。
- していない事: PR #131 の merge、Issue #49 の close・本文の編集、candidate の push、`src/`・manifest・dist・試験の変更、実の registry への要求、実の認可・発行、Actions の実行。

### 統合の finish gate と未達（成功として扱わない）

- 統合先 `integration/80-09-npm-registration` は #96 の schema・`config.rs` を含まない。PR #131 を今の統合先へ入れた tree は、schema の照合が不合格で、`gitea_scope_e2e` の 2 件が失敗する（下の表。実測）。#96 を統合先（またはその上流）へ先に入れる順が要る。扱いは Sam の判断を仰ぐ。
- 統合先へ merge した tree での実測（追記。local だけ、push していない）: worktree `repo/cand-49-on-80-09`、branch `candidate/49-on-integration-80-09`、head `9b2f602b8d24fa8be979b86b53bf87dd3a3c1c30`。統合先 `575a303` へ PR head `d39fc1b` を `git merge --no-ff` した物で、衝突は無かった。schema・`config.rs` の blob は統合先と同じ（`0ac5127`・`86c708e`）、manifest の blob は PR head と同じ（`b21a00c`）、試験 3 file の blob は `3a62f0a` と同じ。消す時: `git -C repo/develop worktree remove ../cand-49-on-80-09` と `git -C repo/develop branch -D candidate/49-on-integration-80-09`。

| 対象（`9b2f602`、macOS、local。全て合成） | 結果 |
|---|---|
| manifest の全体 対 この tree の schema（`validate.cjs`） | 不合格 1 件（`$.commands[1].register: additional property credentialRef`） |
| `packages/superbash` の `cargo test --no-fail-fast` | `gitea_scope_e2e` の 2 件が失敗（`toolconfig.json の形が不正: unknown field credentialRef`）。他の target は失敗 0 |
| `node --test tests/npm-register.test.js` | 21 件中 成功 21・失敗 0 |
| `packages/commands` 全体の `node --test` | この tree では走らせていない |

- 登録の入口から共通の CredentialManager への保存までの通し（`register_submit` → 葉 `npm credential register` → 保存）は未検証。candidate で確かめたのは、manifest を読めて既存の試験が通る事までである。
- N-2（発行の成功の応答の key）は未確定のまま。fixture `res.issueOk` は変えていない。
- Linux での実行、実の registry・認可・2FA・publish は未実施。

### 再開の手順（古い記録。最新は上の同名の節）

1. `check_messages` と `gh pr view 131 --repo agent-hand/superbash --json baseRefName,headRefOid,state,mergeable` で、新しい指示と PR の状態を読む。
2. #96 が統合先へ入ったら、統合先へ PR head を merge した tree で `cd packages/superbash && cargo test --no-fail-fast`、`cd packages/commands && node --test`（`node_modules` が要る）、`node ../../.scratch/t49/validate.cjs <schema> <manifest>` をやり直す。
3. PR #131 の本文の「入れる順」の節を新しい base に合わせるかは、Sam の指示を受けてから行う。
4. 通しの試験と N-2 は、指示を受けてから確かめる。実装者は承認済みの独立試験を変えない。merge と Issue の close は Sam が行う。

## 2026-12-31 T1 の `register` 宣言を足す（Board 指示 `bb-k8x2zt`。上の節より前の記録）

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

### 再開の手順（`bb-k8x2zt` の時点の記録。最新は文頭の節。下の節の手順 3 は実施済み）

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
