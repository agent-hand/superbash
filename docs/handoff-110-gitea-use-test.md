# 引継ぎ: #110 Gitea 既存コマンドの登録済み資格情報利用の独立試験

- Issue: #110（[SB-GT-USE-TEST]）。指示: Board `bb-5w6m1f`（sam-http 由来）。
- branch: `test/110-gitea-use`（起点 `integration/80-12-2-gitea-use` の `806dc98`）。worktree: `repo/test-110`。
- 仕様: `docs/specs/gitea-credential-use.md`（#107、PR #121 merge `806dc98`）。
- 担当の範囲: 試験コードだけ。製品コード・登録の試験・既存の試験は変えていない。実装（#112）とは別の作者。

## 状態（2026-12-31 JST 早朝まで。古い状態。最新は末尾の「状態の追記」）

### 実施した事

- `packages/commands/tests/gitea-use.test.js` を新規に書いた（16 件。合成の Gitea・合成の `git`・合成の資格情報だけを使う。登録の処理は起こさない）。
- 既存の helper（`tests/helpers/publish.js`・`env.js`）は変えずに使った。

### 仕様と試験の対応（T1・E1）

| 仕様 5 章 | 試験（`gitea-use.test.js` の題の先頭） | 見る事 |
|---|---|---|
| GU-01・GU-06 | `GU-01・GU-06` | 本人の repo。`GET /user`・`POST /user/repos`、header は token A、git は起きない |
| GU-02・GU-06 | `GU-02・GU-06` | organization の repo |
| GU-03・GU-06 | `GU-03・GU-06` | `write:repository` だけで release と asset |
| GU-04 | `GU-04` | `--url` の表記違いでも正規化の後の照合で成功 |
| GU-05 | `GU-05` | `expires_at` 無し・`scopes_verified` false 等でも成功 |
| GU-07 | `GU-07` | 直接起動は `git credential fill` の経路のまま |
| GU-08 | `GU-08` | `url` 無しは null、redirect を追わない、asset の失敗 |
| GU-09 | `GU-09` | `SUPERBASH_PROJECT_STATE` の値で scope を判定しない |
| GU-10・GU-17 | `GU-10・GU-17`、`GU-10`（引数の誤りは終了 code 2） | stdin の不足・不正は `invalid_input`（終了 code 4）。host fallback なし |
| GU-11・GU-17 | `GU-11・GU-17` | 対象 URL の照合。`target_not_allowed`、要求は 0 |
| GU-12・GU-13・GU-17 | `GU-12・GU-17`、`GU-13・GU-17` | 権限の不足は終了 code 4、scope の名前を出す |
| GU-14・GU-17 | `GU-14・GU-17` | `expired`。refresh しない |
| GU-15・GU-17 | `GU-15・GU-17` | 401・403 は終了 code 1。呼び直さない |
| GU-16・GU-17 | `GU-16・GU-17` | 応答に混ざった A・R を出さない |
| GU-20〜GU-25（5.4、Server を通す条件） | **未実装** | 下の「残作業・阻害要因」 |

未登録（`not_registered`）は仕様 4.7 で Server が返し葉は起きない条件（GU-21〜GU-23）なので、葉の試験には無い。葉の側で見られるのは「stdin が無ければ `invalid_input` で fallback しない」（GU-10）まで。

### 実測（node v24.16.0、`packages/commands` で `node --test`）

| 対象 | `gitea-use.test.js` | 全件 |
|---|---|---|
| この branch（製品コードは `806dc98` のまま。Red） | 16 件、2 pass・14 fail | 153 件、138 pass・14 fail・1 skipped |
| `feat/112-gitea-use`（`d727c69`）に同じ試験 file を置き `npm run build` した使い捨ての worktree | 16 件、16 pass・0 fail | 154 件、153 pass・0 fail・1 skipped |

- Red で通る 2 件は `GU-07`（直接起動）と `GU-10`（引数の誤りは終了 code 2）で、現行の動作の維持を見る物。
- 全件の失敗 14 件は全てこの新しい file の物。既存の試験の失敗は無い。
- #112 に重ねた実測は `.scratch/t110-on-112`（detached、commit していない）で行った。`feat/112-gitea-use` と remote は変えていない。

### 未実施

- `cargo test`（Rust の試験は足していないので走らせていない）。
- 実機・実物の Gitea・実秘密・Actions・実認可・publish は使っていない（指示のとおり）。

### 残作業・阻害要因

- GU-20〜GU-25（Server を通す条件）は書いていない。理由: レコードを登録の処理なしで置くには #96 の `CredentialManager`／`Runner::with_credentials` が要るが、`origin/integration/80-12-2-gitea-use`（`806dc98`）に入っていない（`origin/feat/96-target-binding` にだけある）。今書くとこの branch で compile できない。#96 が統合 branch に入った後に `packages/superbash/tests/` へ足す。GU-25 (a) は #96 の読取り（`0a170c1`）では満たさない見込みで、Red のまま保持する対象。
- 仕様 5.6 の「書き換えが要る」既存の試験（`publish.test.js:606`、`gitea_scope_e2e.rs:131`）は変えていない。担当と時期は Sam／Board の判断待ち。

### 次に再開する手順

1. `cd repo/test-110 && git status -sb && git log --oneline -5`。
2. `check_messages` で Board／Sam の返事を読む。
3. #96 が統合 branch に入ったら、GU-20〜GU-25 を `packages/superbash/tests/` に足す（合成のレコードを `CredentialManager` で置く。登録の画面は使わない）。
4. 検証: `cd packages/commands && npm ci && node --test`、Rust を足した後は `cd packages/superbash && cargo test`。

## 状態の追記（2026-12-31 04:55 JST 頃。これが最新）

上の節は commit `eb605b6` の時点の記録。食い違う所はこの節を優先する。

### 実施した事

- `test/110-gitea-use` を push した（`0ab2d5d..eb605b6`、fast-forward）。
- draft PR #139 を `integration/80-12-2-gitea-use` 向けに作った（https://github.com/agent-hand/superbash/pull/139）。
- Board の指示 `bb-8tgi0h`・`bb-o7inwu` に受領と現状を返信した。
- 製品ソースと既存の試験は変えていない。

### 追加の実測（使い捨ての worktree `.scratch/t110-on-112`、detached、commit なし）

| 対象 | 結果 |
|---|---|
| #112 `f822b62` に同じ試験 file を置き `npm run build`。`node --test tests/gitea-use.test.js` | 16 件、16 pass・0 fail |
| 同上。`node --test` 全件 | 154 件、153 pass・0 fail・1 skipped |
| 同上。`cargo test --test gitea_scope_e2e`（既存の試験、変更なし） | 0 pass・2 fail |

- `d727c69` と `f822b62` の差は `docs/handoff-112-gitea-credential-use.md` の 7 行だけ（docs の外の差は 0 件）。
- `gitea_scope_e2e` の失敗の中身:
  - `project_header_decides_gitea_credential_scope_end_to_end`: 156 行目の assert で panic。project header 無しで `scope_unbound` を期待する所へ、応答は `gitea repo create: 登録済みの資格情報を使えない（invalid_input）`・終了 code 4。
  - `register_screen_submit_registers_gitea_token_for_project_end_to_end`: 260 行目で panic。260 行目は未登録の project（`proj-b`）で `not_registered` を期待する assert。その時の応答の本文は読んでいない。
- 上の「未実施」の `cargo test` は、この 1 つの試験 file についてだけ実施済みになった。`cargo test` の全件は走らせていない。統合 branch `806dc98` での `gitea_scope_e2e` も自分では走らせていない。

### 試験と仕様の独立照合（サブエージェント、読み取りだけ）

結果は届いたが、指摘は未精査・未反映。試験 file は `eb605b6` のまま。届いた判定（行番号は `gitea-use.test.js`）:

- 充足: GU-01・02・15・16。
- 不足: GU-03（`repo/tag/assets/draft/prerelease` の型・値）、GU-04・05・09（asset 付きの条件でない。153–166、185–190、207–211、273–277）、GU-06（H が無い事の検査が Authorization だけ）、GU-07（既存のケース全体でない。216–238）、GU-08（URL 無しで `ok` を見ない 244–245、asset 失敗の URL は末尾一致だけ 263）、GU-12・13（禁止 code が固定の一覧だけ）、GU-17（file の比較が各実行の直後でない）。
- 不足／過剰: GU-04（localhost の到達性を必須にしている）、GU-10・11・14（`（invalid_input）` 等の括弧の形を見ない。stderr にも同じ code を求めるのは仕様に明記が無い。112–120、372–377）。
- 62–69・102・105・179・193: `FAKE_CRED_RECORD` を設定していないので、`cred.log` が無い事の検査は helper が起きても検知しない、という指摘。
- 照合の側の実行: 16 件、2 pass・14 fail・0 skipped（この branch、想定どおり）。
- これらは照合者の静的な読みで、自分では 1 件ずつ仕様と突き合わせていない。#112 の実装が 16 件を通す事は、試験が十分な事の証明ではない。

### 残作業・阻害要因

- 上の照合の指摘を 1 件ずつ仕様（4.2〜4.8、5.2・5.3）と突き合わせ、妥当な物を試験へ反映する。反映後は `806dc98`（Red）と `f822b62`（Green）の両方で再実測する。
- GU-18・GU-19: 仕様（`806dc98`）に該当する行が無い（5.3 は GU-17 まで、5.4 は GU-20 から）。Board へ場所の指示を求めた。返事は未着。
- GU-20〜GU-25: 未作成。理由は上の節のとおり。レコード無しで書ける GU-21 を今の統合 branch の公開 I/F だけで書けるかは未確認。
- `gitea_scope_e2e` の 2 件の失敗は #112 の側の動作と既存の期待の食い違い。期待は変えていない。扱いは Sam／Board の判断待ち。

### 次に再開する手順

1. `cd repo/test-110 && git status -sb && git log --oneline -5`、`gh pr view 139 --repo agent-hand/superbash`。
2. `check_messages` で Board／Sam の返事（GU-18・19 の場所、`gitea_scope_e2e` の扱い）を読む。
3. 照合の指摘を精査して `packages/commands/tests/gitea-use.test.js` へ反映し、`cd packages/commands && node --test tests/gitea-use.test.js` を `806dc98` の側と `.scratch/t110-on-112`（`f822b62`、`npm run build` 後）の側で走らせる。
4. commit・push し、PR #139 の本文の実測と未達を合わせる。

## 追記（2026-12-31、GU-20〜GU-25。これより上の「GU-20〜GU-25: 未作成」は古い状態）

### Board の指示 `bb-yy3kp0`（sam-http 由来）

- GU-18・GU-19 は仕様に無いので追加しない。確定。
- 既存の 16/16 の証跡は保持し、再実行しない。
- GU-20〜GU-25 は、既存の `CredentialManager` の put/get を別の scratch で使い、登録フローを起こさずに試験用レコードを置けるかを照合する。製品の新 I/F・新 env は足さない。書ける範囲だけ作り、対象キーの解決が未確定の物は未達と明記する。試験は弱めない。
- 受領と PR 番号（#139、head `5ed346b`）は返信済み。

### 実施した事・確認できた事実

- 使い捨ての worktree `.scratch/t110-on-96`（detached、`0a170c1`）に `f822b62`（#112）を `git merge --no-commit --no-ff` で重ねた。commit していない。この組合せの commit は存在しない。
- 試験 file `packages/superbash/tests/gitea_use_server.rs` を、その scratch にだけ書いた（未追跡。branch には入れていない）。
- レコードは `CredentialManager::new(Some(root))`・`put(&ScopeId::Project(..), "gitea", target, &record)` で置き、`Runner::new(..).with_credentials(manager, Some(root))` で Server に渡した。登録の処理は起こしていない。製品コードは変えていない。
- 葉の env・argv は、振り分けの file（`dispatch/run.mjs`）の前に置いた記録用の shim で見る。shim は実行権限（0700）が要る（無いと wrapper が `EACCES` で落ちる）。
- 実測: `cd .scratch/t110-on-96/packages/superbash && cargo test --test gitea_use_server` → 6 passed・3 failed。
  - 通った 6 件: GU-20、GU-21、GU-22、GU-23、GU-24、GU-25 (b)（scheme・host・port・path の各 1 件を 1 つの試験の中で回す）。
  - 落ちた 3 件: `gu25a_host_uppercase_gets_the_record`、`gu25a_trailing_slash_gets_the_record`、`gu25a_default_port_gets_the_record_server_side_only`。どれも Server が `not_registered` を返し、葉が起きない。仕様 5.4 の GU-25 の行が `0a170c1` の未達（#96）として書いている挙動と同じ。期待は弱めていない。
- PR #139 の branch（`806dc98` の上）の `packages/superbash/src/lib.rs` に `pub mod credential` は無い。この file を今の branch に入れると `cargo test` は compile で止まる見込み（走らせて確かめてはいない）。
- `SB-96-target-binding` から、#96 の候補 `8999ca4` は `Runner::with_credential_root` を除く、という共有があった（正式な経路の指示ではない。情報として扱った）。`8999ca4` の上では走らせていない。

### 未達・未検証

- GU-25 (a) の 3 件は Red。対象キーの解決（表記違いの `--url` を同じレコードへ引く方法）は #96・共通の側で未確定。
- GU-25 (a) の既定の port の 1 件は、port 80 で待ち受けられないので葉を stub にしている。確かめるのは Server の側（葉が起き、t1 のレコードが stdin で渡る事）までで、葉の成功は確かめない。
- GU-21 の「H は届かない」は、合成の Gitea への要求が 0 件である事で確かめている。H の値を置いた検査はしていない。
- `cargo test` の全件、`8999ca4` の上での実行、統合 branch での実行はしていない。
- 独立照合の指摘（GU-03〜14・17）は、未精査・未反映のまま。

### 残作業・阻害要因

- 試験 file の置き場所は Board の判断待ち（案 A: #96 と #112 が統合 branch に入った後に #139 へ足す。案 B: 別の branch・別の PR。案 C: 今 #139 へ足す）。指示があるまで branch へ入れない。
- scratch は未追跡なので、`git worktree remove` で file が消える。消す前に退避する。

### 次に再開する手順

1. `check_messages` で Board の返事（置き場所）を読む。
2. `cd repo/test-110/.scratch/t110-on-96/packages/superbash && cargo test --test gitea_use_server` で 6 passed・3 failed を再現する（`packages/commands/tools/gitea/dist` は merge で入った物を使う）。
3. 指示に従って file を置き、置いた先の木で再実測してから commit・push し、PR の本文を合わせる。
4. 独立照合の指摘を仕様と突き合わせ、`packages/commands/tests/gitea-use.test.js` へ反映する。

- 試験 file の sha256: `431ba1c38547d851abdca809f025d289ea4561ebde2f3839fe65a7e942c1dd2c`（554 行、`.scratch/t110-on-96/packages/superbash/tests/gitea_use_server.rs`）。

## 追記（2026-12-31 05:15 JST 頃、Board の指示 `bb-54y7z4`。これが最新。上の「独立照合の指摘は未精査・未反映」「置き場所は Board の判断待ち」は古い状態）

### Board の指示 `bb-54y7z4`（sam-http 由来）

- 案 A を基本とする。Server の試験 9 件は消さず、専用の候補 branch `candidate/110-server-tests` に試験 file だけを commit する。製品の差分・compile できない物を PR #139 の本枝へ入れない。PR の追加は不要。
- #96・#112 の統合後に、候補の試験を #139 へ接合する。
- 独立照合の GU-03〜14・17 の指摘は、不足が確定した物だけ葉試験を直す。新しい製品 API、権限の緩和、試験の弱化は禁止。
- 受領は返信済み。

### 実施した事・確認できた事実

- 候補 branch `candidate/110-server-tests` を `5ed346b` から切り、`packages/superbash/tests/gitea_use_server.rs`（554 行、sha256 `431ba1c38547d851abdca809f025d289ea4561ebde2f3839fe65a7e942c1dd2c`）だけを commit して通常 push した。commit は `2fe260b`。`git ls-remote` で remote に在る事を確認済み。この枝単独では compile しない（#96 の `CredentialManager` が要る）。この枝の上では走らせていない。実測は上の節の 6 passed・3 failed（`.scratch/t110-on-96`）のまま。
- 葉試験 `packages/commands/tests/gitea-use.test.js` に反映した指摘:
  - GU-03: 結果の `repo`・`tag`・`draft`・`prerelease`・`assets` の値を検査する。
  - GU-04・05・09: GU-03 と同じ asset 付きの条件にし、release の POST と asset の POST の 2 回・両方の header・asset の中身を検査する（`assertReleaseWithAsset`）。
  - GU-06: H が Authorization だけでなく、要求の URL・全 header・body に無い事を検査する。
  - `FAKE_CRED_RECORD` を設定し、credential helper が起きたら `cred.log` に残るようにした。
  - GU-08: url 無しの応答で `ok` が真である事を検査する。
  - GU-10・11・14: code の名前を全角の括弧つき（`（invalid_input）` など）で検査する。終了 code 4 を数値でも固定する。
  - GU-12・13: 一覧に無い名前でも、括弧つきの code があれば落とす。stderr は `gitea:` で始まる行だけを見る（進行表示の `（private）` を code と誤って拾い GU-13 が落ちた為。試験の側の誤りで、製品の不備ではない）。
  - GU-17: file の比較を各実行の直後に行う（GU-10・11・12・13・14・15）。
- 採らなかった指摘: 「stderr にも code を求めるのは過剰」。仕様が、同じ文を `gitea: <error>` として stderr にも書くと定めている為。
- 反映していない指摘（採否を決めていない。試験は変えていない）:
  - GU-07: 直接起動の既存のケース（organization・release・失敗系）の追加。
  - GU-08: asset 失敗の時の URL が末尾一致だけである点。
  - GU-04: host の大文字の条件が localhost の到達性を必須にしている点。

### 実測（node、`packages/commands` で `node --test`）

- `.scratch/t110-on-112`（`f822b62`、#112 の実装）に修正後の試験 file を置いて `tests/gitea-use.test.js`: 16 件・16 pass・0 fail。
- 本枝（製品コード未実装）で同じ file: 16 件・2 pass・14 fail（修正前と同じ件数）。
- 本枝で `tests/publish.test.js`: 29 件・29 pass。
- 指示は「変更対象だけ試験」だったが、最後の確認で 16 件を 1 回ずつ走らせた。

### 未達・未検証

- 16 件が `f822b62` で通る事は、試験が十分である事の証明ではない。修正後の試験の独立照合は取っていない。
- GU-25 (a) の 3 件は Red（#96 の未達）。既定の port の 1 件は葉を stub にしており、確かめるのは Server の側までである。
- GU-21 は、葉が起きない事と合成の Gitea への要求が 0 件である事までを確かめている。秘密が出力に出ない事は、H の値を置いた検査をしておらず、観測が足りない。
- `cargo test` の全件、`8999ca4` の上での実行、統合 branch での実行はしていない。

### 残作業・阻害要因

- #96・#112 が統合 branch に入った後、`candidate/110-server-tests` の試験 file を #139 へ接合し、その木で再実測する。
- 反映していない 3 件の指摘の採否を決める。
- PR #139 の本文を、この節の実測と未達に合わせる（未実施）。

### 次に再開する手順

1. `cd repo/test-110 && git fetch origin && git status -sb && git log --oneline -5`、`gh pr view 139 --repo agent-hand/superbash`。
2. `check_messages` で Board／Sam の返事を読む。
3. 統合 branch に #96・#112 が入ったかを `git log origin/integration/80-12-2-gitea-use` で確かめる。入っていれば、#139 を追従させ、`git checkout origin/candidate/110-server-tests -- packages/superbash/tests/gitea_use_server.rs` で試験 file を取り込み、`cargo test --test gitea_use_server` と `node --test tests/gitea-use.test.js` を走らせる。
4. scratch（`.scratch/t110-on-112`・`t110-on-96`・`cand-110`）は未追跡の物を含む。消す前に `.scratch/keep` の退避を確かめる。

## 追記（2026-12-31 05:30 JST 頃。これが最新。上の節の「PR #139 の本文を合わせる（未実施）」「Sam への報告」は古い状態）

- 葉試験の修正と上の節は `d7a499b` で commit・通常 push した（`5ed346b` からの fast-forward）。`git ls-remote` と `gh pr view 139` で head が `d7a499b` である事を確認した。
- 結果・差分・SHA を Sam と Board（`bb-54y7z4` への reply）へ送信した。返事はまだ無い（送信後の `check_messages` は 2 回とも 0 件）。
- PR #139 の本文を、上の節の実測・反映・未達に合わせて更新した。読み戻して送った本文と一致する事を確認した。draft・OPEN のまま。古い本文は `.scratch/keep/pr139-body-old.md`（未追跡）に退避してある。戻す時は `gh pr edit 139 --repo agent-hand/superbash --body-file .scratch/keep/pr139-body-old.md`。
- PR の本文の「`d7a499b` の試験 file」は、試験 file を最後に変えた commit を指す。この追記の commit は引継ぎ文書だけを変える。
- 残作業は上の節のまま: #96・#112 の統合後の接合と再実測、反映していない 3 件（GU-07・GU-08 の URL・GU-04 の localhost）の採否（Sam へ判断を依頼済み）、修正後の試験の独立照合。

## 追記（2026-12-31 05:50 JST 頃、Board の指示 `bb-8dh7ix`。これが最新。上の節の「反映していない 3 件の採否（判断待ち）」は古い状態）

### Board の指示 `bb-8dh7ix`（sam-http 由来）

- 試験はこれ以上反復しない。採否未決の 3 点は、仕様の本文と既存の assert の範囲だけで結論する。GU-21 の秘密の非露出が未観測である事を明示する。
- PR #139 の本文を、最終候補の固定 SHA、葉 16/16、Server 6/3（候補枝、未組込）と正規化の未達の区別に更新し、製品変更なしを確認する。Sam の最終レビューへ出す。
- #96・#112 の統合が要る 9 件は候補枝に保全し、今は PR #139 に混ぜない。新しい I/F・試験の弱化はしない。
- 受領は返信済み。

### 実施した事・確認できた事実（この節では試験を 1 件も走らせていない。試験 file も変えていない）

- 採否未決の 3 点の結論（全て「試験の変更なし」）:
  - GU-07 の既存ケースの追加: 不要。既存の `publish.test.js` の `setup`（43 行目）は `baseEnv`（`helpers/publish.js:103`）だけで env を組み、親の env を引き継がない。`giteaSetup`（464 行目）も `SUPERBASH_PROJECT_STATE` を足さない。既存の `:477`〜`:584` がそのまま仕様の条件に当たる。
  - GU-08 の asset 失敗の URL の末尾一致: 不足ではない。現行の `publish.test.js:600` も同じ `endsWith('/releases/tag/v1')` で、仕様の期待は「現行と同じ結果」。
  - GU-04 の localhost の到達性: 過剰ではない。host の大文字は仕様 383 行目が求める条件。localhost が 127.0.0.1 に解決しない環境ではこの 1 件が落ちる。
- 製品変更なしの確認: merge-base `806dc98` からの `git diff --stat` と PR の file 一覧は、`docs/handoff-110-gitea-use-test.md` と `packages/commands/tests/gitea-use.test.js` の追加だけ。候補 branch は `5ed346b` からの差分が `gitea_use_server.rs` 554 行だけ。
- PR #139 の本文を更新し、読み戻して送った本文と一致する事を確認した。draft・OPEN のまま。直前の本文は `.scratch/keep/pr139-body-v2.md`（未追跡）。
- 固定 SHA: 葉試験を最後に変えた commit は `d7a499b`。候補 branch は `2fe260b`。この追記の commit は引継ぎ文書だけを変える。

### 未達・未検証（変わらない）

- GU-21 の秘密の非露出は観測していない。
- Server の 9 件は 6 passed・3 failed（GU-25 (a) の正規化、#96 の未達）。候補 branch の上では未実行、PR #139 に未組込。
- 修正後の試験の独立照合、`cargo test` の全件、`8999ca4`・統合 branch での実行はしていない。

### 次に再開する手順

1. `check_messages` で Sam の最終レビューの結果を読む。この追記の後に Sam と Board へ最終報告を送る（送信の成否は会話の記録で確かめる。この文書を書いた時点では未送信）。
2. #96・#112 が統合 branch に入ったら、上の節の手順 3 で候補の試験を接合し、再実測する。

## 追記（2026-12-31 08:05 JST 頃、Board の指示 `bb-2ax07a`。これが最新。上の節の「Server の 9 件は 6 passed・3 failed」「GU-25 (a) の正規化は #96 の未達」「候補 branch に保全し PR #139 に混ぜない」は第 3 版の期待に基づく古い状態）

### Board の指示 `bb-2ax07a`（sam-http 由来）

- #110 の独立試験だけを、#107 第 4 版（ADR 0001、`f85629ee`／PR #151 統合 `1eb6f492`）に合わせる。専用の worktree・branch を使い、旧 #110（`29b1f29`）の成果を保全する。
- URL の不一致は葉の `target_not_allowed`（終了 code 4、API 0）、同じ key の別 session・別の key、header の不正・欠落の拒否を、合成の登録済み credential で確かめる。登録フローは起こさない。
- #96 は修正中なので試験コードだけ先行し、既存の固定候補で実行できる分を 1 回だけ実行する。未結合の Red はそのまま。#112 の製品は変えない。
- 受領と実着手は返信済み。

### 対象

- worktree: `repo/test-110-adr`、branch: `test/110-gitea-use-adr-0001`（base は `origin/integration/80-12-2-gitea-use` `1eb6f492`。`origin/test/110-gitea-use` `29b1f29` を merge した `1511ad1` の上）。
- PR: #160（draft・OPEN、base `integration/80-12-2-gitea-use`）。https://github.com/agent-hand/superbash/pull/160
- 旧 PR #139（head `29b1f29`）と `candidate/110-server-tests`（`2fe260b`）は変えていない。

### 実施した事

- `packages/superbash/tests/gitea_use_server.rs` を第 4 版の期待で新しく書いた（11 件、`479dbce`）。旧候補（`2fe260b` の 9 件）との差:
  - 接続は header `X-Superbash-Project` を付ける。レコードは `CredentialManager::put(&ScopeId::Project(..), "gitea", ..)` で置く（対象はキーでなく `credentials.url`）。
  - GU-22・GU-25 (b): Server の `not_registered` ではなく、葉が起きて `target_not_allowed`（終了 code 4）。t1・t2・別の server への要求 0。
  - GU-25 (a): host の大文字・末尾の `/` は成功。既定の port は葉を stub にし、Server が `--url` を書き換えずに葉へ渡し、レコードが stdin で届く所まで。
  - GU-26（header 無しは `scope_unbound`、`a/b` は `scope_invalid`。葉は起きない）、GU-27（同じ header の別の MCP セッション）を足した。
- 葉の試験 `packages/commands/tests/gitea-use.test.js` は `29b1f29` から変えていない。

### 実測（1 回だけ）

- 合成の木: `repo/scratch-110-adr-synth`（detached、`9604d55`。`1511ad1` に #96 `origin/feat/96-adr-0001-credential-manager` `de827c5` と #112 `origin/feat/112-gitea-use-adr-0001` `2d7f2d7` を merge。conflict なし。push していない）。試験 file は `479dbce` の物と sha256 が一致（`e0306594…`）。未追跡で置いてある。
- `cargo test --test gitea_use_server --no-fail-fast -- --test-threads=4`: 11 passed / 0 failed。
- `node --test --test-reporter=tap tests/gitea-use.test.js`（node v24.16.0）: 16 pass / 0 fail。dist は #112 の commit 済みの物（build し直していない）。

### 確認できた事実

- base からの差分は `docs/handoff-110-gitea-use-test.md`・`packages/commands/tests/gitea-use.test.js`・`packages/superbash/tests/gitea_use_server.rs` の 3 file だけ（製品の変更なし）。
- `.github/workflows` は無い。push で Actions は起きない。
- PR #160 の本文の先頭に `Closes #110` を書いたが、`closingIssuesReferences` は空（base が既定 branch `main` でない。#138・#139 と同じ。#151 は同じ base で 107 が入っている）。Issue #110 は OPEN のまま。

### 未達・未検証

- この branch 単体では `gitea_use_server.rs` は `superbash::credential` が無く build できない見込み（未結合 Red）。単体では実行していない。葉の試験もこの branch 単体では今回実行していない。
- #96 の最終版・#112 が統合 branch に入った後の再実測。
- GU-25 (a) の既定の port の、葉の正規化による成功。
- GU-21 の秘密の非露出（レコードが無く A がどこにも無い条件なので観測にならない）。
- `cargo test` の全件、独立照合。
- Development の紐付け（上の通り空。UI での手動の紐付けはしていない）。

### 次に再開する手順

1. `check_messages` で Sam・Board の返事を読む。Development の紐付けの扱い（UI での手動の紐付けか、このままか）の判断があれば従う。
2. #96・#112 が `origin/integration/80-12-2-gitea-use` に入ったら、`git merge origin/integration/80-12-2-gitea-use` で追従し、`packages/superbash` で `cargo test --test gitea_use_server`、`packages/commands` で `node --test tests/gitea-use.test.js` を走らせる。
3. `repo/scratch-110-adr-synth` は実測用の scratch。消す時は `git worktree remove`（未追跡の試験 file は branch に commit 済み）。
4. merge・Close・#112 の製品変更・実 API・追加 PR はしない。

### 追記（2026-12-31、報告の送信後）

- PR #160 の本文は読み戻しで確認した（手元の file との差は末尾の改行 1 個だけ）。
- 完了報告を送信した: `bantou-board` へ `bb-2ax07a` の reply、`sam` へ同じ内容。どちらも送信は成功（delivery: pull）。送信の時点で返事は無い。
- 報告で判断を仰いだ点: Development の紐付け（`closingIssuesReferences` が空）を UI で手動で紐付けるか、このままにするか。返事が来るまで何もしない。
- 未達・未検証の一覧は上の節のまま変わらない（branch 単体の実行、#96 最終版・#112 統合後の再実測、GU-25 (a) の葉の正規化、GU-21 の非露出、`cargo test` の全件、独立照合）。
- 次の一手: `check_messages` で返事を読む。その後は上の「次に再開する手順」の 2 以降。

## 追記（2026-12-31、Board の指示 `bb-db4i4f`。これが最新。上の節の「GU-25 (a) の既定の port」「GU-21 の秘密の非露出」「Development の紐付け」の未達は、この節で置き換える）

対象: branch `test/110-gitea-use-adr-0001`（worktree `repo/test-110-adr`）、PR #160、Issue #110。

### Board の指示 `bb-db4i4f`（sam-http 由来）

PR #160 のレビューの残 2 点。(1) GU-25 (a) の既定の port を、特権 port を bind せず、既存の URL 正規化と `stdinCredential` の実関数を使う合成の単体の対照で足す。(2) GU-21 に、合成の host credential の値が tool 結果などに出ない assert を既存 fixture で足す。既存 16 件の他の条件は変えない。対象の試験だけ 1 回。`addCloseIssueReferences` を 1 度と双方の読み戻し。製品変更・追加 PR・merge・Close・Actions はしない。

### 実施した事

- `packages/commands/tests/gitea-use.test.js` に試験を 1 件追加（+74 行、削除 0 行。既存 16 件は変えていない）。`GU-25 (a) 既定の port`。
  - (1) 実物の `normalizeUrl` と `stdinCredential` を直接呼ぶ。http の `:80`・https の `:443` の省略と明示（5 件）は token と scopes を返す。既定でない port・scheme 違い（4 件）は `target_not_allowed`。
  - (2) 葉を起こす（実物の `giteaTarget` を通る）。期限切れの資格情報にして、対象の照合の後・network へ出る前で止める。対象が同じなら `expired`、違えば `target_not_allowed`。合成の Gitea への要求は 0。
- `packages/superbash/tests/gitea_use_server.rs` の GU-21 に assert を追加（+25 行、削除 0 行）。合成の H を試験 process の env（`GITEA_TOKEN`・`GITEA_ACCESS_TOKEN`・`GIT_PASSWORD`）に置き、tool の結果・合成の Gitea・sandbox の下の全ての file に H が無い事を見る。
- commit `762a5db7c8ad22aeca9e79fef99b5b3725360c31` を `origin/test/110-gitea-use-adr-0001` へ push した（`70ab770..762a5db`、fast-forward）。
- `addCloseIssueReferences` を 1 度だけ実行した（成功）。

### 実測（各 1 回）

- 実行した木: 合成の木 `repo/scratch-110-adr-synth`（HEAD `9604d55dc04fcef303f030d2ca8fe77de42a7b64`）に、上の 2 file を copy した物。
- 葉: `node --test tests/gitea-use.test.js` → tests 17・pass 17・fail 0（log `/tmp/t110-db4i4f-leaf.tap`）。
- Server: `cargo test --test gitea_use_server` → 11 passed・0 failed（log `/tmp/t110-db4i4f-server.log`）。
- 試験 file の sha256: 葉 `8402864d3a31bf7ad6af17ca80ca5c5de23aba6dd30cf9b0be36313ca0e3db41`、Server `245bfcc68fbe2fcc66503a1b9f4a9f04559e5d3b383ae0c4ac9e5c53d2b6660b`（branch の file と合成の木の file で同じ値）。

### 確認できた事実

- 読み戻し: PR #160 は OPEN、`closingIssuesReferences` は [110]。Issue #110 は OPEN、`closedByPullRequestsReferences` は [160]。
- `.github/workflows` に workflow は無く、この branch の Actions の実行履歴は 0 件だった（push の前の確認）。
- `git diff` で、2 file とも削除した行は 0。

### 未達・未検証

- この branch 単体では `gitea_use_server.rs` は build できない（`/tmp/t110-branch-server.log` に E0432・E0599。`superbash::credential` が無い）。実測は合成の木だけ。
- 既定の port での、Gitea への要求までの成功（port 80・443 を bind しないので、検査を通る所までしか見ていない）。
- `giteaTarget` は export が無い。直接呼ぶ部分は同じ式で baseUrl を作っている（実物の `giteaTarget` は葉を起こす部分が通る）。
- GU-21 の H は試験 process の env に置くので、同じ binary の他の Server 試験の葉にも継がれる場合がある。その影響の切り分けはしていない（11 件は合格）。
- #96 の最終版・#112 が統合 branch に入った後の再実測、`cargo test` の全件、独立照合。
- PR #160 の本文は更新していない（本文の「葉の試験 16 件」は今 17 件）。

### 次に再開する手順

1. `check_messages` で Sam・Board の返事を読む。
2. #96・#112 が `origin/integration/80-12-2-gitea-use` に入ったら、`git merge origin/integration/80-12-2-gitea-use` で追従し、`packages/superbash` で `cargo test --test gitea_use_server`、`packages/commands` で `node --test tests/gitea-use.test.js` を走らせる。
3. 紐付けを外す時は `removeCloseIssueReferences`（指示がある時だけ）。
4. merge・Close・製品変更・実 API・追加 PR はしない。

## 追記（2026-12-31 10:55 JST 頃、Board の指示 `bb-dfw9h1`、Issue #110 T5/E5。これが最新。上の節の「GU-07 は直接起動で git credential fill の token を使う」「葉の試験 18 件」は第 4 版までの古い状態）

対象: branch `test/110-gitea-use-adr-0001`（worktree `repo/test-110-adr`）、PR #160、Issue #110。基点の HEAD は `a3b51b2`。仕様は #107 第 5 版の固定 `24ec2b657f91885cef7e9479e7837b8f69f23f00` の 10.4・10.5・10.10。

### 実施した事（試験 3 file だけ。製品コードは変えていない）

- `packages/commands/tests/gitea-use.test.js`（+157 −23）: GU-07 を書き換え（直接起動も stdin の資格情報だけ。stdin が無ければ `invalid_input`・終了 code 4・要求 0。対象不一致は `target_not_allowed`。git・helper は起きない）。GU-28・GU-29・GU-30 を追加。試験は 18 件から 21 件。
- `packages/commands/tests/publish.test.js`（HEAD 比 +206 −67）: 10.5 の行番号の基準である `683c3aa` の版を `git merge-file` で取り込み、その上に 10.5 の更新を載せた。`683c3aa` 比は +46 −22 で、中身は 10.5 の表の行だけ（`:478` の token の出所を stdin に・fill の入力の検査を除く、`:504`・`:538`・`:550`・`:585` は準備だけ、`:513` は「stdin が無い」、`:615` 末尾の期待の反転、`:102` の語境界の照合）。helper の値は罠 `GITEA_HOST_TRAP`（合成）にした。
- `packages/commands/tests/exitcodes.test.js`（+3 −3）: gitea の 2 葉が使う道具を `[]` に、注釈を更新。

### 旧仕様と変わる期待（対照）

| 試験 | 旧（第 4 版まで） | 新（第 5 版） |
|---|---|---|
| GU-07 | 直接起動は helper の token で成功。stdin を使わない。`cred.log` 2 行 | 直接起動も stdin だけ。stdin 無しは `invalid_input`（4）・要求 0。`cred.log` 無し |
| GU-28（新） | — | 直接起動・Server 起動の 10 条件で、合成の git・gh・tea・curl の起動 0、`cred.log` 無し |
| GU-29（新） | — | PATH に git が無くても Server 起動の repo・release と直接起動が成功 |
| GU-30（新） | — | 端末の stdin は読まず `invalid_input`（4）、要求 0、待たない |
| publish `:478` | fill に protocol・host が渡る事を見る | token は stdin。fill を呼ばない |
| publish `:513` | `FAKE_CRED_NONE` で「token が取れない」 | stdin 無しで `（invalid_input）`、API を呼ばない |
| publish `:615` 末尾 | 直接起動は stdin を読まず helper の token で成功 | stdin を読み `target_not_allowed`（4）、要求は増えない |
| publish `:102`・exitcodes `:20-21` | 終了 code 4 の説明に git を含む。道具は git | gh も git も道具として含まない（語境界）。道具は `[]` |

GU-01〜06・08〜17、GU-20〜27（`gitea_use_server.rs`）は変えていない。

### 実測（各 1 回。`node --test tests/gitea-use.test.js tests/exitcodes.test.js tests/publish.test.js`）

- Red: 旧実装 `683c3aa` の木（`.scratch/sb110-t5/synth`）に試験 3 file を置いた物。tests 55・pass 43・fail 12（log `/tmp/sb110-t5-run3.tap`）。落ちたのは GU-07・GU-28・GU-29、exitcodes の道具の照合、publish の終了 code 4 の説明、直接起動の gitea 6 件、`:615` の試験。GU-30 は旧実装でも合格。
- Green（参考）: 同じ `683c3aa` に、scratch だけの仮の実装（`gitea.ts` の分岐を常に stdin にする 1 行と、終了 code 4 の説明の文の差し替え）を当てた木（`.scratch/sb110-t5/green`）。tests 55・pass 55・fail 0（log `/tmp/sb110-t5-green2.tap`）。仮の実装は commit していない。#112 の実装ではない。
- 試験 file の sha256（branch と 2 つの scratch の木で同じ）: publish `7c594955d1731a0708322f83145ac28d72a51453acbd223225c48e788553044c`、gitea-use `7ba600088b3b32170b5fbce06a8a9477c6da30efc5a2a0aec1a0ae240017d31b`、exitcodes `7252828e20ab0306d94ea30ccd2dc035090c8689306b8885f1536aa26d96d551`。

### 独立照合（読み取りだけの subagent、run 13196）

- 10.5 の表の行は、対応済みまたは部分。未対応の行は無い。
- subagent が「やり過ぎ」とした 3 点（Server 起動の試験の本体、補足試験、register の後半）は HEAD `a3b51b2` との比較による物。`683c3aa` には同じ名前の試験が `:615`・`:696`・`:771`・`:817` に在り、`683c3aa` 比の差分にこれらの期待の変更は無い（親が `git diff 683c3aa` で確認）。
- 直接起動が helper の token を前提にした試験は、見た範囲では残っていない。

### 未達・未検証

- GU-28 は試験が挙げた 10 条件だけ（10.5 の「全ての条件」の網羅ではない）。
- GU-29 は GU-01 の公開設定・description までは見ていない。
- GU-30 は Web UI・Token の入力を起こさない事の検査を持たない。擬似端末の結合試験は無い。
- `:513` の error の文は `（invalid_input）` だけを見ている。#112 の確定文との一致は未確認。
- #112 の実物の実装での実測は未実施。`gitea_use_server.rs`（GU-20〜27）は今回走らせていない。`spec.test.js` への影響は未確認。
- この branch の `publish.test.js` は `683c3aa` の内容を含む。`683c3aa` が統合先に入る前提であり、統合先との競合は未確認。
- Sam のレビューは未了。merge・Close はしていない。

### 次に再開する手順

1. `check_messages` で Sam・Board の返事を読む。
2. #112 の固定 SHA が出たら、その木に試験 3 file を置いて上の `node --test` を 1 回走らせる。
3. 指摘があれば上の未達から対応する。製品変更・Actions・merge・Close はしない。

### 追記の続き（2026-12-31 11:00 JST 頃、同じ指示 `bb-dfw9h1`。上の T5 の節の後の状態）

- 試験の commit `8b4e90ccbb9136641147a5d669fd42f0d448e8d9` を `origin/test/110-gitea-use-adr-0001` へ push した（`a3b51b2..8b4e90c`、fast-forward）。push の後、HEAD と origin が同じ値である事を確認した。
- PR #160 の本文の末尾に「T5 の追記」の節を足した（既存の本文は消していない）。読み戻し: PR は OPEN、head は `8b4e90c`、`closingIssuesReferences` は [110]。本文の照合: 改行を除いても差が残る（未解決）。元の本文は `/tmp/sb110-pr160-body.before-t5.md`、送った本文は `/tmp/sb110-pr160-body.after-t5.md`。
- この追記の commit は引継ぎ文書だけ。試験 3 file は `8b4e90c` と同じ（sha256 は上の節の値）。
- Issue #110 の T5・E5 のチェックは付けていない（Sam のレビューが未了）。

### 訂正（2026-12-31 11:05 JST 頃、同じ指示 `bb-dfw9h1`。これが最新。すぐ上の「本文の照合: 改行を除いても差が残る（未解決）」は古い記録）

- PR #160 の本文の照合をやり直した結果: 行末の CR と末尾の空行を除くと、送った file と一致（差は読み戻しの末尾の空行 1 行だけ）。先の照合の差分は `91d90` の空行 1 行だった。
- branch の HEAD は、引継ぎ文書だけの commit が `8b4e90c` の後に 2 つ続く（`a98b82f` と、この訂正の commit）。試験 3 file は `8b4e90c` から変えていない。Sam へ提出する固定の試験 SHA は `8b4e90ccbb9136641147a5d669fd42f0d448e8d9`。
- 残作業: Sam のレビュー待ち。次に再開する手順は上の T5 の節の通り。

### 追記（2026-12-31 11:10 JST 頃、同じ指示 `bb-dfw9h1`。独立照合の疑問点 1 件の確認。これが最新）

- 疑問点「`assertClean` に足した 1 行が Server 起動の既存試験の期待を厳しくしたか」を読み取りだけで確かめた。
- `a3b51b2` と現行の `assertClean` の差は 1 行の追加だけ: `assert.deepEqual(H.readRecords(ctx.record).map((x) => x.name), [], ...)`（合成の道具 git・gh・tea・curl の記録が空）。併せて `useSetup` の合成の道具が `['git']` から `TRAP_TOOLS`（git・gh・tea・curl）に増えた。
- この検査は `assertClean` を呼ぶ既存の試験（GU-01〜05・08〜16 など、Server 起動）にも掛かる。検査としては厳しくなっている。
- 旧実装 `683c3aa` の Red（`/tmp/sb110-t5-run3.tap`）で落ちた `gitea-use.test.js` の試験は GU-07・GU-28・GU-29 だけ。既存の Server 起動の試験の合否は、この 1 行で変わっていない。
- 試験 3 file は `8b4e90c` から変えていない。この追記の commit は引継ぎ文書だけ。
- 残作業と再開の手順は上の T5 の節の通り（Sam のレビュー待ち）。

### 追記（2026-12-31 11:25 JST 頃、同じ指示 `bb-dfw9h1`。#112 の実物の実装での実測と競合の確認。これが最新。上の「#112 の実物の実装での実測は未実施」「spec.test.js への影響は未確認」「統合先との競合は未確認」は古い状態）

- #112 の branch `origin/feat/112-gitea-use` が `97eba991d38e1493a7780a295da285f4630021f5`（「直接起動でも token は stdin の資格情報だけを使う」。親は `683c3aa`）に進んでいた。
- 実測（1 回）: `97eba99` の scratch の worktree（`.scratch/sb110-t5/impl112`）に、`8b4e90c` の試験 3 file（sha256 は上の T5 の節と同じ）を置き、build の後に `node --test tests/gitea-use.test.js tests/exitcodes.test.js tests/publish.test.js tests/spec.test.js` を実行。tests 62・pass 62・fail 0。記録は `/tmp/sb110-t5-impl112.tap`。
- `spec.test.js` 単体（7 件）は、旧実装 `683c3aa` の木と仮の実装の木のどちらでも 7 pass・0 fail。
- `97eba99` と `8b4e90c` の試験 file の差: publish +46 −22、exitcodes +3 −3、`gitea-use.test.js` は `97eba99` に無い。
- 競合の確認（scratch の worktree `.scratch/sb110-t5/mergechk` で `8b4e90c` へ `git merge --no-commit --no-ff` を試し、中止した。branch は変えていない）:
- `origin/integration/80-12-2-gitea-use` (`817827a`): 競合なし / merge の後も試験 3 file は 8b4e90c と同じ
- `origin/feat/112-gitea-use` (`97eba99`): 競合あり: packages/commands/tests/publish.test.js 
- 先に `git merge-tree --write-tree` で出た「競合あり」は、手元の git 2.36.1 がこの option を受け付けず usage を出して失敗した物で、競合の判定ではない。
- なお未検証: `gitea_use_server.rs`（GU-20〜27）は今回走らせていない。GU-28・GU-29・GU-30 の網羅の不足、`:513` の error 文の #112 の確定文との一致は、上の T5 の節の通り。
- 試験 3 file は `8b4e90c` から変えていない。この追記の commit は引継ぎ文書だけ。残作業は Sam のレビュー待ち。

### 追記（2026-12-31 11:35 JST 頃、同じ指示 `bb-dfw9h1`。#112 の branch との競合の中身。これが最新）

- `origin/feat/112-gitea-use`（`97eba99`）を `8b4e90c` へ merge する時の競合は `packages/commands/tests/publish.test.js` の 2 箇所だけ（scratch の worktree `.scratch/sb110-t5/mergechk` で試し、中止した。branch は変えていない）。
  1. `giteaSetup` の `grun`: こちらは直接起動の時に既定で資格情報を stdin に流す。`97eba99` 側は `683c3aa` のまま（opts をそのまま渡す）。
  2. `:615` の試験の末尾（直接起動）: こちらは `target_not_allowed`（第 5 版 10.5 で期待を逆にした所）。`97eba99` 側は旧い期待（git credential fill で成功）。
- `683c3aa..97eba99` は `packages/commands/tests` の file を変えていない（numstat が空）。触ったのは `src/gitea`・`src/lib/secrets.ts`・manifest・README・`tools/gitea/dist` の 10 file。
- merge-base は、`97eba99` とは `806dc98b`、統合先 `817827a` とは `1eb6f492`。こちらの branch は `683c3aa` の `publish.test.js` を merge ではなく内容の取り込みで持つので、両側の変更として競合する。
- 競合の `publish.test.js` をこちら側（`8b4e90c`）で採ると、試験 3 file と `docs` を除いた `97eba99` との差は `packages/superbash/tests/gitea_use_server.rs` の追加（+730）だけ。
- 上の実測（`97eba99` に `8b4e90c` の試験 3 file を置いて 62 pass）は、この「こちら側を採る」解決と同じ試験 3 file の組合せ。ただし merge の結果の木そのものでは走らせていない。`gitea_use_server.rs` も走らせていない。
- 競合の解決（merge の commit）はしていない。どちらの branch を先に統合するか・誰が解決するかは Sam・Board の判断待ち。
- 再開する手順: `check_messages` で返事を読む。解決を頼まれたら、`publish.test.js` の 2 箇所をこちら側で採り、`node --test` の 4 file と `gitea_use_server.rs` を走らせてから報告する。
