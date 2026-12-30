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
