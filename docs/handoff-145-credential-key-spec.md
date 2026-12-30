# 引継ぎ: #145 資格情報の管理キー（ADR と最小仕様）

- branch: `docs/145-credential-key-spec`（基点 `origin/develop` 0ab2d5d）
- worktree: `repo/spec-145`
- 指示の経路: bantou-board の中継（送り主 sam-http）。`bb-b4zl10`・`bb-8ry20n`・`bb-usno9e`・`bb-wy42vu`・`bb-z2r4xu`・`bb-ftw6wm`

## 2026-12-31 の状態（最新）

### 実施した内容

1. T1: 「接続元識別子を起動時のパラメータで指定する」決めの出典を repo で照合した（読み取りだけ）。docs・全 branch の履歴・#43/#80/#89/#96 の本文では見つからなかった。Board へ報告済み。
2. ADR 0001 を作成し、2 回訂正した（`1b8b7d7` → `fcd188a` → `056cbda`）。D1 は「接続時にクライアントが HTTP ヘッダー `X-Superbash-Project` で指定する値」。push 済み。Board へ報告済み。
3. 最小仕様の初稿 `docs/specs/credential-key.md` を作成した。最小契約（1 章）、決定と現行・設計案の差異（2 章）、修正対象の一覧（4 章）を含む。

### 確認できた事実

- `origin/develop` の現行の実装は、header `x-superbash-project` を request ごとに読み、header が無い時は command の側が `scope_unbound` で拒否する。管理キーに target の軸は無い。
- D2・D3 と矛盾するのは、#89 の設計案（`docs/specs/credential-interface.md` ほか 5 file）と、未 merge の branch の実装・試験・利用仕様である。一覧は `docs/specs/credential-key.md` の 4 章。

### 変更した file

- `docs/adr/0001-credential-connection-source-key.md`（新規）
- `docs/specs/credential-key.md`（新規）
- `docs/handoff-145-credential-key-spec.md`（この文書。新規）

製品の実装、既存の仕様書、既存の branch は変更していない。

### 検証

- 実施: 行番号は各 commit の file を grep して取った。ADR は push の後に remote の SHA を読み戻した。
- 未実施: build・試験（docs だけの追加のため）。初稿のレビュー（Sam・本人）。
- 未確認: 一覧で「件数だけ」と書いた file の行（`feat/96-credential-manager`・`feat/96-target-binding`・`candidate/96-target-key-normalize` の 3 file、`test/108-npm-use` の `npm-credential-use.test.js`、`test/104-npm-registration` の 2 file、`test/110-gitea-use` の `gitea-credential-use.md`）、`oauth-authorization-flow.md` 111 行の内容、Issue #145・#96 の最新の本文との照合。

### 残作業・阻害要因

- 本人の決定待ち（`credential-key.md` 1.3 の Q-1〜Q-5）。特に Q-5（「コマンド」の単位）と Q-3（ヘッダーが無い時の挙動）が決まらないと、修正の向きを書けない。
- 旧い仕様書の本文の修正は未着手。指示は「修正対象だけを出す」「製品変更なし」である。
- PR は作っていない。

### 次に再開する手順

1. `mcp__agent-messenger__check_messages` で Board の返信を読む。
2. 「件数だけ」の file の行を `git show <branch>:<file> | grep -n` で読み、一覧の行番号を埋める。
3. Q-1〜Q-5 の決定が届いたら、ADR へ追記し（本人の発言の時刻と引用を付ける）、`credential-key.md` の 1.3 と 4 章を更新する。
4. その後に、4.1 の仕様書の修正へ進む（指示が出てから）。
