# 引継ぎ: #110 Gitea 既存コマンドの登録済み資格情報利用の独立試験

- Issue: #110（[SB-GT-USE-TEST]）。指示: Board `bb-5w6m1f`（sam-http 由来）。
- branch: `test/110-gitea-use`（起点 `integration/80-12-2-gitea-use` の `806dc98`）。worktree: `repo/test-110`。
- 仕様: `docs/specs/gitea-credential-use.md`（#107、PR #121 merge `806dc98`）。
- 担当の範囲: 試験コードだけ。製品コード・登録の試験・既存の試験は変えていない。実装（#112）とは別の作者。

## 状態（2026-12-31 JST。これが最新）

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
