# 旧 #103（45 件）と #196 の試験の対応表

- 対象: Issue #196（GitHub 葉固有の独立試験）。試験は `packages/commands/tests/github196-initial.test.js`（A、37 件）と `github196-reauth.test.js`（B、9 件）、helper は `helpers/github196-initial.js`・`helpers/github196-reauth.js`。
- 旧試験: #103 の固定 commit `7ee3a093cc00cd7008abe6c245d7208d9918e694` の `github-register.test.js`・`github-register-cli.test.js`・`helpers/github-register.js`（計 45 件）。旧試験 file は develop へ持ち込まない（指示 bb-nlaz5l）。
- 番号: A1〜A37 は A の test の順、B1〜B9 は B の test の順（A+B を 1 回で実行した時の 1〜37、38〜46）。

## 固定 SHA

| 物 | SHA |
|---|---|
| 試験の基点（develop） | `0ad7c99` |
| 固定仕様（#149、PR192） | `0622e5bc20ef1a3c36161f72aa597a32bdd5fb1b` |
| 製品（#46、PR128 の製品 commit） | `d244ac22c5c4af38cd8589962857327486e2b649` |
| PR128 の head（d244ac22 の後は docs だけ、との指示 bb-fyogh3 の記載） | `91bd16a4a9e494af8557ee0b9c3421fdba97552e` |
| 旧試験（#103） | `7ee3a093cc00cd7008abe6c245d7208d9918e694` |

試験 file の sha256:

- `github196-initial.test.js`: `6f31832f1d85a2b119cfdf54a351c4282c2097effe3a3a337454813d2a1529ce`
- `github196-reauth.test.js`: `0f6b609211930436b3705da7ae8f1addc14f3fa5150b2822cc2fc1d813640f5a`
- `helpers/github196-initial.js`: `08b892e9626a2a35b9763b63340b699ee0cfd84b0744598627d8e26e2bcd6e61`
- `helpers/github196-reauth.js`: `f8973a6d5c69cb963f68222d550801c8a719f0d17485fbd8c103415f9071e5e9`

## 実測（合成。実 App・実通信なし）

| 候補 | 実行 | 結果 |
|---|---|---|
| develop `0ad7c99` + 製品 `d244ac22`（ローカルの合成、push なし） | A+B を 1 回の `node --test`（`packages/commands`） | tests 46 / pass 46 / fail 0 |
| develop `0ad7c99` + 製品 `463b307a`（製品の修正の前） | 同上 | tests 46 / pass 45 / fail 1。fail は A22（旧 T02。候補に無い repository を足した入力が completed になる。expected failed / actual completed） |
| develop `0ad7c99` だけ（製品 #46 なし） | A・B を別々に実行 | どちらも file の読み込みで止まる（`../src/github/lib/registration.ts` が無い、MODULE_NOT_FOUND）。この実測は A・B の途中の版で行い、最終の版では再実測していない |

- 旧試験 45 件を旧の固定 commit の上で実行: pass 0 / fail 45（製品が無い）。
- 旧試験 45 件を develop + 製品 `463b307a` の上で実行: pass 8（旧 1〜7・19）/ fail 37（旧 8〜18・20〜45）。fail の表示は `app_config_missing` か「begin: failed を期待した。kind: input」。
- 独立レビュー（実装と別の新規セッション）: A・B とも Approve 相当、必須指摘なし。

## 対応表（case 単位）

扱い: 維持 = 旧の合格条件を新試験が見ている / 置換 = 明示の仕様変更で期待を置き換えた。assert 単位で欠ける物は次の節に分ける。

| 旧 no | 旧 記号・内容 | 新 test | 扱い | 備考 |
|---|---|---|---|---|
| 1 | 5.1（manifest の github に register） | A28 | 維持 | 実 `tools/github/dist/cli.mjs` と同じ入口。入力・assert は旧 CLI 試験と同じ（独立レビューの確認） |
| 2〜7 | P-23（stdin が RegistrationRequest で無い 6 種） | A29〜A34 | 維持 | 同上 |
| 8 | C01〜C03・K01（CLI。App 設定が無い環境の begin → failed、state 非出力、保存の場所へ書かない） | A35 | 置換 + 維持 | failed の期待だけ置換（begin は input）。合成 HOME・終了 code 0・credentials 非出力・保存の一覧の前後一致（K01）・stdout / stderr に state が無い事は維持 |
| 9〜12 | N01〜N04（正常。User / Organization × all / selected） | A10〜A13、A36、A37 | 維持 | 応答の型の検査、wait、authorize URL の fragment 空、code_challenge、code_verifier の長さ、repository の照会の Authorization、token 交換の時点（A36）、完成 record、process の stdout / stderr の非露出（A37）を見る。欠ける物は次の節 |
| 13〜18 | C01〜C03（slug・client_id / client_secret・callback URL・App 設定の不足 → failed） | A1 | 置換 | 旧 resolver（App 設定を事前に持つ）専用の期待。A1 は begin が input である事、宛先を消した世界で provider へ要求しない事、failed 3 種の非露出を見る |
| 19 | C05（機能に要る権限が足りない） | A8 | 維持 | 照合の位置が conversion の応答の permissions へ移る |
| 20 | J01（他人の installation） | A16 | 維持 | |
| 21 | J02（存在しない installation） | A17 | 維持 | |
| 22 | J03（利用者の一覧に無い installation） | A18 | 維持 | |
| 23 | J04（setup の戻りが無いまま OAuth の callback） | A15 | 維持 | |
| 24〜27 | J05（installation_id が無い・空・abc・12abc） | A15 | 維持 | 旧は空・abc・12abc に `setup_action: 'install'` を付けていた。A15 のこの 3 種には付いていない |
| 28 | J06（OAuth の callback に code が無い） | A19 | 維持 | |
| 29〜31 | X01（expires_in / refresh_token / refresh_token_expires_in が無い） | A20 | 維持 | 3 種それぞれ token 交換 1 回を見る |
| 32〜34 | X02（code の交換の誤り応答・500、照合の API の 500） | A21 | 維持 | |
| 35 | T01（候補に無い owner） | A22 | 維持 | 順 5 の target の options が 1 つ以上である事を見る |
| 36 | T02（候補に無い repository） | A22 | 維持 | 候補外の repository を足した入力は failed、credentials を返さない。製品 `463b307a` では fail、`d244ac22` では pass |
| 37〜38 | T03（権限が無い・read だけ） | A23 | 維持 | |
| 39 | T04（照合の前に repository の選択が変わる） | A24 | 維持 | selected の世界で一覧を別の 1 件へ差し替え、completed の repositories がその 1 件 |
| 40〜42 | T05（installation が消える・権限が減る・repository が減る） | A25 | 維持 | 順 6 の確認の時に照合の API が呼ばれる事、failed の非露出を見る |
| 43 | T06（token の期限切れ） | A26 | 維持 | 旧は期限 + 1 秒、新は期限ちょうど |
| 44〜45 | T07（suspended_at・account の id が変わる） | A27 | 維持 | |

件数（case 単位）: 維持 38（旧 1〜7、9〜12、19〜45）、置換 7（旧 8、13〜18。旧 8 は K01 と非出力を維持）。計 45。
以前に報告した「維持 31」は、CLI 層の旧 1〜7 の追加と assert 単位の照合の前の数で、取り下げる。

## 置換の理由（旧 8 の failed、旧 13〜18）

- 旧試験は、App の設定（slug・client_id・client_secret・callback URL）を事前に持つ前提で、設定が無い時の begin を failed と期待していた（旧 resolver）。
- 固定仕様 `docs/specs/github-app-manifest-registration.md`（`0622e5bc`）の初回は manifest から App を作る流れで、begin は機能の入力（input）を返す。A1 の根拠コメントは「4 章 順 1・6 章 begin」。
- 指示 bb-a3qrv4 は、K01 を「現 begin（input）のまま保存 0 を検証」と定めている。

## assert 単位で欠ける物・未確認の物

在る（旧の行と新試験の行を読んで確かめた）:

- 旧 test 84〜86 行（照合の API、repository の照会、user access token）: A 343〜345 行・386〜388 行。
- 旧 test 87 行（登録対象の候補）: A 347〜348 行（target の options が登録対象の 1 件）。
- 旧 test 93 行（D01。完走の後も code の交換は 1 回）: A 331 行（`walk(w, 6)` は 313 行で、その後に回数が 1）。
- 旧 helper `assertCompleted` の account・installationId・repositorySelection・selected の repositories・features・2 つの期限の値・verifiedAt: A 355〜367 行・401 行。
- 旧 test 92 行（確認の後の照合し直し）: A10〜A13 は照合の回数が合計 2 以上（344 行）だけを見る。順 6 で回数が増える事は A25 の 587〜596 行が 3 種（installation が消える・権限が減る・repository が減る）で見る。

未達（新試験に無い）:

- 完成 record の credentials の欄の集合と kind（旧 helper 415〜416 行）。固定仕様 6.4（268〜316 行）に明記が無いので足していない。契約根拠の照合（指示 bb-j2s9q5）: kind は `docs/specs/github-credential-registration.md` の 251 行（80-07 の tip `9691d427` と `91bd16a4`）に「固定値 github-app-user-token」と在り（【提案】の印）、旧固有では無い。新試験に kind の検査は無い（未達のまま）。欄の集合は同 file の 6.1（`91bd16a4` の 247〜261 行、【提案】の印）の表が旧 `CREDENTIAL_KEYS` と同じ 11 欄だが、固定仕様 162 行・208 行で `credentials.registration` が加わるので、「11 欄ちょうど」は旧固有。
- 旧 9〜12 の K01（旧 test 97 行。正常の完走の後に保存の場所が空）。commit `cd9ea24` の時点の K01 は A35（CLI の begin の前後）だけ（指示 bb-a3qrv4 の範囲）。commit `a69971f` で追加（指示 bb-j2s9q5）: A 751〜769 行（HOME・XDG_STATE_HOME を空の一時 dir へ差し替え、完走の後に空）。製品の `src/github` 配下に HOME・XDG・`process.env` を読む行は grep で一致が無く、この test は構造的な確認に留まる（動作での確認は未）。
- 失敗系の process の stdout・stderr の検査。旧は `Flow.call`（旧 helper 311〜327 行）が全ての呼び出しで stdout・stderr を記録し、`assertNoLeak`（旧 helper 446〜459 行）を旧 test の 18 か所で掛けていた。commit `cd9ea24` の時点で process の出力を見るのは A35（CLI の begin）と A37（正常の walk 1 本）だけ。commit `a69971f` で追加（指示 bb-j2s9q5）: A 828〜989 行（失敗の 42 流れ: conversion の失敗 9、J04・J05 8、J06 4、X01 3、X02 6、T01 4、T02 1、T03 2、T05 の installation 消失・権限減少 2、T06 1、T07 2）と B 464〜547 行（再認可の失敗: T-12b の 10 形、T-12c の 3 形）。含めていない物: 旧 C05、J01〜J03、二重処理、begin の failed。捕捉が書き込みを記録する事は、A は空文字の write が 1 件記録される事、B は合成 stream で確かめる。秘密そのものを書いて検出できるかは A では未確認。A の `assertHidden`（49〜64 行）は応答の step だけを見る。
- 旧 36（T02）の reason の検査（旧 helper 404〜408 行の `assertFailed`: reason が空で無い、provider の応答の本文が無い）。A22 の 538〜539 行は kind が failed である事と credentials が無い事だけを見る。契約根拠の照合（指示 bb-j2s9q5）: reason に応答の本文を入れない事は `docs/specs/github-credential-registration.md` の 340 行（X02、【提案】の印）に根拠が在る。reason が空で無い事の定めは、読んだ範囲では未確認。どちらも足していない（未達のまま）。
- 旧 42（T05、repository が減る）の completed の包括検査（旧 test 306 行の `assertCompleted`）。A25 の 578〜581 行は kind が completed である事と repositories の 1 件だけを見る。commit `a69971f` で追加（指示 bb-j2s9q5）: A 772〜803 行（同じ入力の completed の record に、正常系と同じ内容の検査: target、accessToken・refreshToken、3 つの時刻、verifiedAt、account、installationId、repositorySelection、repositories、features、code・code_verifier・state が無い事）。credentials の欄の集合と kind は見ていない。

未確認:

- A の失敗系の test ごとに `assertHidden` が掛かっているかは、test 単位では照合していない。
- `helpers/env.js` の `ROOT` は 9 行の `path.resolve(__dirname, '..', '..')`（読んで確かめた。A28〜A35 の入口。実測では A28〜A35 は pass）。
- commit `a69971f` の追加分（A 3 件・B 1 件）を含む A+B は、固定 `91bd16a4` の上で親が 1 回実行し、tests 50 / pass 50 / fail 0 / skipped 0（2026-12-31、stderr は空）。追加分の独立レビューは、この節を書いた時点で未完了。

## 新規（旧 #103 に対応の無い test）

- A2・A3（manifest の form: User / Organization）、A4（最小権限、機能・所有者の不正）、A5（conversion の要求と install の URL）、A6（conversion の失敗・欄の欠落）、A7（manifest の callback の code）、A9（二重処理、段に合わない event）、A14（install 先と App の所有者の分離）。
- B1〜B8（仕様 6.4 の T-11〜T-15）、B9（静的。対象は GitHub 葉、そこから import される共通依存、`tools/github/dist`。指示 bb-0kk2im）。

## 未実証

- 実 provider（実 App の作成、実認可、実 Host）は未実証。試験は全て合成（V-3・V-4・V-9 などは test 名に「未」と書いた物が在る）。
- 共通の MCP HTTP callback・POST 中継は #195 の試験の範囲で、ここでは見ていない。

## 旧 #103 の 3 file の退役（2026-12-31、指示 bb-mihdhj。この節が最新の状態）

- 対象 branch・worktree: `candidate/80-integration-with-80-07-bb-k9f09u`（`repo/sb-80-integration-H`）。親 commit は `8d235be27f`。
- 経緯: #80 統合の branch には旧 3 file（`packages/commands/tests/github-register.test.js`・`github-register-cli.test.js`・`helpers/github-register.js`）が入っていて、`github-register.test.js` は 37 件中 36 件、`github-register-cli.test.js` は 8 件中 1 件が失敗していた。旧 helper は `resolveAppConfig` を注入し `endpoints` に `home` を持たない旧契約で、現 `register.ts` にその I/F が無い（指示 bb-mihdhj の記載）。旧 3 file を Manifest 方式へ書き直す指示は bb-mihdhj で撤回された。
- 実施: 旧 3 file を `git rm` で削除した（黙った skip では無い。履歴は残り、最後に在る commit は `7ee3a093cc00cd7008abe6c245d7208d9918e694`、旧試験の固定 commit は `7ee3a093cc00cd7008abe6c245d7208d9918e694`）。旧 45 件と現 #196 の対応は、この文書の「対応表（case 単位）」（維持 38・置換 7）。
- 未達 assert の扱い（上の「未達」の節は bb-mihdhj の前の状態。以下が最新）:
  - 完成 record の kind: A の正常系（旧 N01〜N04）に `credentials.kind === 'github-app-user-token'` を追加した。根拠は製品 `registration.ts` の `CREDENTIAL_KIND`。欄の集合「11 欄ちょうど」は旧固有なので足していない（未達のまま）。
  - 旧 36（T02）の failed: A22 に `assertHidden(got)`（欄は kind・reason だけ、reason は REASONS の語、応答の本文・秘密を含まない）と reason が空で無い事を追加した。
  - 旧 C05・J01〜J03 の出力捕捉: 「4章 秘密［旧 S01 の失敗系］」の流れへ C05 の 3 種と J01〜J03 の 3 種を足した（42 → 48 流れ）。二重処理と begin の failed は含めていない（begin の failed は現契約に無い）。
- 変更 file: `packages/commands/tests/github196-initial.test.js`（追加だけ）、旧 3 file の削除、この文書。製品 `src/` は変えていない。
- 試験 file の sha256（上の「固定 SHA」の節の値は古い）:
  - `github196-initial.test.js`: `6c40d0f990fd48aa32a1d29bb17e479dd2639790affe8d6726b5dbdfcc3cfc4d`
  - `github196-reauth.test.js`: `0ff93aca68272604652b4b5831280702927382c57c2483c4e6c9fb16e1f00fdb`
- 実測（旧 3 file の削除後、`packages/commands` で file 単位に `node --test --test-force-exit --test-timeout=30000`、合成だけ）:
- `github196-initial.test.js`: rc=0 tests 40 pass 40 fail 0 cancelled 0 skipped 0 
- `github196-reauth.test.js`: rc=0 tests 10 pass 10 fail 0 cancelled 0 skipped 0 
- `static.test.js`: rc=0 tests 9 pass 9 fail 0 cancelled 0 skipped 0 
- `github-use.test.js`: rc=0 tests 33 pass 33 fail 0 cancelled 0 skipped 0 - 未実施: `packages/commands` の全試験の一括実行、他 package の試験、build、実 provider の確認、追加分の独立レビュー。
- 中断した作業: 旧 helper の書き直しを委任したサブ実行（Sub-12）は、退役の時点で作業 tree への差分が無く、成果は採用していない。
- 再開の手順: `cd repo/sb-80-integration-H/packages/commands` で上の 4 file を同じ命令で実行して件数を確かめる。旧試験を参照する時は `git show 7ee3a093cc00cd7008abe6c245d7208d9918e694:packages/commands/tests/github-register.test.js`。
