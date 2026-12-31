# #108 npm 登録済み資格情報の利用の独立試験 引継ぎ

- 対象: Issue [#108](https://github.com/agent-hand/superbash/issues/108)。実装は #111（担当の peer id `gbfvsgpu`）、仕様は #106（PR #120）
- repository: `agent-hand/superbash`
- branch: `test/108-npm-use`（base `develop`、基点 `0ab2d5d`）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/test-108`
- 成果物: `packages/commands/tests/npm-credential-use.test.js`（新規。試験 11 件）
- 仕様: #106 PR #120 の `docs/specs/npm-credential-use.md`（本文 `419beaf`。`419beaf` から PR #120 の head `1e6c406` までの差分は引継ぎ文書だけで、仕様本文に差分は無い事を確かめた）
- 指示: Board の instruction `bb-vtsclb`（送り主 sam-http。2026-12-30T16:33:55Z）

新しい状態を上に足す。古い節は経緯として残す。

## 2026-12-31 第 2 版・`ce48f5e` と #111 の code への照合（最新）

- 指示: Board の instruction `bb-99kfh6`（送り主 sam-http。2026-12-30T17:39:26Z）。担当の名前は `SB-108-npm-use-test`。
- 冒頭の「試験 11 件」「本文 `419beaf`」は第 1 版の時点の記載である。今は試験 13 件、照合した仕様の本文は `ce48f5e`。

### 実施内容

- 着手の時点の worktree は HEAD `fad1f83`（origin と同じ）、未 commit・stash は無し。PR #127 の head と一致していた。
- 仕様の `419beaf` から `ce48f5e` への差分を読み、試験と照合した。第 2 版の【決定】（U-1 の npmjs 固定と fallback 無し、U-2 の「新しい公開の引数を決めない」、U-4 の「2FA を成功にしない」、U-7 の dry-run も同じ検査）は、既存の試験の期待と食い違わなかった。`targetArgs()` は空の配列のままである（U-2 は未決）。
- #111 の code（PR #133 head `1b0ce08`。code の commit は `22ee95c`）と `docs/handoff-111-npm-use.md` を読み取りだけで照合した。`repo/impl-111` の worktree と製品 code は変えていない。
- 試験 file の変更は 3 点:
  1. 「stdin が無い」の case を、空・不正の pipe の試験から分け、独立の試験にした。名前に【Red・未検証】と書いた。期待は変えていない（成功を返さない、npm publish を起動しない、Token を出さない）。dry-run の case も同じ試験に入れた。
  2. package の dir に `.npmrc`（同じ registry の別の合成の値）がある配置の試験を 1 件足した。見るのは、Token が一時の利用者設定だけで渡る事、package の `.npmrc` を書き換えない事、その値が npm の argv・env・葉の出力に無い事。
  3. 先頭の注釈の仕様の本文を `ce48f5e` に直した。

### 確認できた事実（実行の結果。ローカル、node v24.16.0、偽の npm と合成の値だけ）

- `1b0ce08` の `packages/commands` を repo の外（`/tmp/sb108-verify`）へ写し、試験 file だけを差し替えて実行した。dist は `1b0ce08` に commit されている物を使った（build はしていない）。
  - 変更の前（`fad1f83` の試験）: 11 件中、成功 10・失敗 1。失敗は「stdin が無い」の case で、成功の終了 code を返して止まる。#111 の引継ぎの記載（10/11）と同じ。
  - 変更の後: 13 件中、成功 12・失敗 1。失敗は【Red・未検証】の 1 件だけ（`stdin が無い: 成功の終了 code を返した`）。
  - `packages/commands` の全体（`node --test`）: 150 件中、成功 148・失敗 1・skip 1。失敗は同じ 1 件。
  - `tests/publish.test.js` は 29 件とも成功、`tests/static.test.js` は 3 件とも成功（試験 file を差し替える前の写しでの実行）。
- 基点 `0ab2d5d`（この worktree の dist）: 13 件中、失敗 11・成功 2。成功の 2 件は第 1 版と同じ。

### Red のままの 1 件（未検証）

- 条件: stdin の無い実行（K-10 の「無い stdin」）。指示 `bb-99kfh6` は、scope に bind された登録済みの経路で fail closed、である。
- `1b0ce08` の葉は `targetBinding` を持たず、stdin の無い起動を既存の未 bound の経路（host の npm の設定。`publish.test.js` の経路）として扱う。葉を直接起こす試験の形では、bind された経路と未 bound の経路を区別できない。
- 区別の手段は U-1 の残り・U-2 に依り、未決である。この試験は期待を弱めず、既存の未 bound の経路を消す事も求めない。手段が決まった時に、bind された経路を通す起動へ直す。それまで、この条件は確かめられていない。

### 未実施・未検証

- 実の npm が project の `.npmrc` と `--userconfig` のどちらを使うか（U-3 の (b)）。偽の npm では確かめられない。#111 の引継ぎは npm 11.13.0 での観察を書いているが、この作業では取り直していない。
- 足した `.npmrc` の試験と、分けた無 stdin の試験に対する変異の確認（第 1 版の変異 15 件は取り直していない）。
- stdin の 64 KiB の上限（K-08。【提案】のまま）、K-05・K-08b・K-21・K-23・K-26（U-1・U-2・U-3 に依る）、接続を通す試験（K-20〜K-26）、K-12、K-06 の「実行の時刻と同じ」の境界は書いていない。
- stdin が開いたままの空の pipe、Server（Rust）から stdin を渡す経路、sandbox の中での実行。
- 仕様の PR #120 の head `1ea2e36` と `ce48f5e` の差は、引継ぎ文書の末尾だけを読んだ。仕様本文の差は確かめていない。
- 実の npm・実の registry・実の秘密・Actions は使っていない。登録の実装の試験は足していない。

### 変更ファイル

- `packages/commands/tests/npm-credential-use.test.js`
- `docs/handoff-108-npm-use-tests.md`（この節）

### 残作業・阻害要因

- Issue #108 の Development の紐付け: 着手の時点で PR #127 の `closingIssuesReferences` は空だった（本文に `Closes #108` は在る）。この節の後の結果は下の「追記（第 2 版）」に書く。
- #80 の 12.3 の統合先 `integration/80-12-3-npm-use`（origin は `0ab2d5d`）への合流は Sam が行う。PR #127 の base は `develop` のままである。
- U-1 の残り・U-2 が決まった時: 【Red・未検証】の試験を bind された経路の起動へ直し、`targetArgs` を合わせる。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/test-108 && git status --short && git log --oneline -3`
2. #111 の code での実行: `W=$(mktemp -d) && git archive <#111 の SHA> packages/commands | tar -x -C "$W" && cp packages/commands/tests/npm-credential-use.test.js "$W/packages/commands/tests/" && ln -s "$PWD/packages/commands/node_modules" "$W/packages/commands/node_modules" && (cd "$W/packages/commands" && node --test --test-reporter=tap tests/npm-credential-use.test.js)`
3. `1b0ce08` では 13 件中 12 件成功・【Red・未検証】の 1 件が失敗、が今の状態。

### 追記（第 2 版）

- 2026-12-31（push の後）: 試験 file を含む commit は `5d579de7661823a39f191a5ef6524a83e5431cf7`（`fad1f83` からの fast-forward。force は使っていない）。push の直後、origin の `test/108-npm-use` と PR #127 の head は、どちらもこの SHA だった。この追記は、その後の引継ぎ文書だけの commit である（PR の head はこの追記の commit になる。試験 file は `5d579de` から変わらない）。
- Development の紐付け: push の直後も PR #127 の `closingIssuesReferences` は空だった。repository の default branch は `main`、PR #127 の base は `develop` である。同じ base の PR #133 は #111 に紐付いている（その手段は、この追記の時点で確かめていない）。紐付けは未成立のままで、完了としていない。確かめ方: `gh pr view 127 --repo agent-hand/superbash --json closingIssuesReferences`。
- PR #127 の本文の更新、Board と Sam への報告は、この追記の後に行う（この追記の時点では未実施）。
- PR #127 に review・check は付いていない。Actions は使っていない。
- 2026-12-31（JST。UTC では 2026-12-30T17:45Z。上の「紐付けは未成立」より新しい状態）: Development の紐付けは成立した。#111 の引継ぎに在る手段と同じ GraphQL の `addCloseIssueReferences` を 1 回実行した（入力は Issue #108 の node ID `I_kwDOV2rQLs8AAAABuHKzXQ` と PR #127 の node ID `PR_kwDOV2rQLs8AAAABbmD_uw`）。実行の前の `closingIssuesReferences` は 0 件だった。
  - 読み戻し: PR #127（OPEN、base `develop`、head `0c8e7e913edf388a1484a5b1892e3edc78aeea0b`）の `closingIssuesReferences` に #108 が在る。Issue #108（OPEN）の `closedByPullRequestsReferences` に #127 が在る。#108 の `ConnectedEvent` は 2026-12-30T17:45:26Z、actor `tamamushi`、subject は PR #127。
  - 取り消しの手段: 対の入力の型 `RemoveCloseIssueReferencesInput` が schema に在る事だけを読んだ。取り消しそのものは実行していない（働く事は未確認）。
  - Issue の state、PR の head・base は変えていない。
- PR #127 の本文は第 2 版の結果に書き換えた（前の本文は repository の外の `/tmp/sb108-verify/pr127-body-before.md`。一時の置き場なので残る保証は無い）。紐付けの記載は、この追記の commit の後に直す。
- Issue #108 の本文のチェック（T1〜T4・E1〜E4）は、どれも付けていない。E4 は Sam のレビューの承認が要り、未了である。
- PR #127 は merge していない。Sam のレビューは未了。Board と Sam への報告は、この追記の commit の後に送る（この追記の時点では未送信）。
- この追記は引継ぎ文書だけの commit で、PR の head は `0c8e7e9` より 1 つ進む。試験 file は `5d579de` から変わらない。最新の head は `gh pr view 127 --json headRefOid` で読む。

## 2026-12-31 第 1 版・試験の commit の時点（古い状態。経緯として残す）

### 実施内容

- `bb-vtsclb` を受領し、着手・worktree・ETA を Board へ返信した。
- 仕様の本文、葉の現行 code（`src/npm/lib/npm.ts`）、既存の試験（`tests/publish.test.js`）と helper を読んだ。
- 試験 file を書いた。範囲は Sam の部分承認の範囲だけ: 既存の入出力と終了 code の維持、stdin の合成 credential、期限・権限・対象の検査、不正の拒否、npmjs 固定の credential を他の registry へ渡さない、host の認証へ fallback しない、一時の設定の隔離と消去、秘密の非露出、dry-run も同じ検査、2FA の要求を成功にしない。
- 未確定の点は試験の条件にしていない: 対象を指す実行引数（U-2。`targetArgs()` が空の配列を返す 1 か所だけ）、結果の JSON の `code` の名前（U-8。見ない）、他の registry への publish の扱い（U-1。Token が渡らない事だけを見る）、2FA を分ける code（U-4）。
- #111 の担当 `gbfvsgpu` へ、内部 fixture の接点 7 点を送った（stdin の形、`targetArgs`、`code` を見ない事、偽の npm が `--userconfig`／`npm_config_userconfig` の file を読む事、一時の物は `TMPDIR` の下、npm へ渡す env、既存の終了 code）。返信はこの時点で受けていない。
- 製品 code は変えていない。実の registry・実の秘密・Actions は使っていない。

### 確認できた事実（実行の結果）

- 基点 `0ab2d5d` での新しい試験（Red）: 11 件中、失敗 9 件・成功 2 件・skip 0 件。成功の 2 件は「npmjs 固定の credential を、他の registry への publish に渡さない」と「使い方の誤りは終了 code 2、npm が無ければ終了 code 4 のまま」。
- 基点での `packages/commands` の全体: 148 件中、成功 138 件・失敗 9 件・skip 1 件。失敗は新しい 9 件だけ（試験 file を足す前は 137 件・失敗 0 件）。
- 基点での失敗の 9 件は最初の assert で止まる。その先の assert を実行できる事は、使い捨ての仮の実装（repo の外の写し。commit していない）で確かめた: 仮の実装では 11 件とも成功。
- 仮の実装を 1 か所ずつ壊す変異 15 件（一時の dir を消さない、host の env を除かない、期限・permission・対象・credentialRef・registry を確かめない、scope の前方一致、Token を redactor に登録しない、設定の file を 0644 で書く、Token を env で渡す、stdin が不正な時に host の設定で publish、npm の失敗を成功にする、publishConfig の他の registry へ Token を渡す、2 行の stdin を受ける）は、15 件とも試験が失敗して検出した。
- 「設定の file を 0644 で書く」は、shell の umask が 0077 の環境では検出できなかった（file が 0600 になる）。試験 file の先頭で `process.umask(0o022)` に固定して検出するようにした。

### 変更ファイル

- `packages/commands/tests/npm-credential-use.test.js`（新規）
- `docs/handoff-108-npm-use-tests.md`（この文書。新規）

### 未実施・未検証

- #111 の実際の実装での実行（実装がまだ無い）。仮の実装は試験の担当が書いた物で、試験が実行できる事の確認にしか使えない。
- 接続を通す試験（仕様 6.2 の K-20〜K-26。#89 の実装が要る）、K-05（`--credential-target`。U-2 が未確定）、K-08 の stdin の 64 KiB の上限、K-12（時間切れ・起動できない）は書いていない。
- 「`expiresAt` が実行の時刻と同じ」の境界（K-06）は、時刻を固定する手段が無いので 1 秒前で代えた。
- 既存の npm の試験（`publish.test.js`）は変えていない。仮の実装では 11 件中 7 件が失敗した。仮の実装が stdin の credential を必須にし registry を固定している事が原因と見ているが、1 件ずつは確かめていない。既存の試験の扱いは U-1 の決定による（仕様 6.2 の末尾）。
- 実の npm・実の registry での実行、Actions での実行。

### 残作業・阻害要因

- push と PR の作成、Issue #108 の Development への紐付け、Board への終了の報告（この節を書いた時点では未実施。済んだら下の「追記」に書く）。
- `gbfvsgpu` の返信で接点が合わない点が出た時は、仕様の未確定に当たる物は決めずに Sam・Board へ上げる。
- U-1・U-2・U-4・U-8 が決まった時は、試験を合わせる（U-2 は `targetArgs` の 1 か所）。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/test-108/packages/commands && npm ci && npm run build`
2. `node --test tests/npm-credential-use.test.js`（基点では 9 件が失敗するのが正しい）
3. #111 の実装の branch が出たら、その上でこの試験 file を実行し、失敗の件を実装の担当へ返す。

### 追記

- 2026-12-31（push・PR の作成の後）: branch `test/108-npm-use` を push し、PR [#127](https://github.com/agent-hand/superbash/pull/127)（base `develop`）を作った。試験 file を含む commit は `20cd814b9cc871c0771e3867b28c57dcc4738b3a`。この追記は、その後の引継ぎ文書だけの commit である（PR の head はこの追記の commit になる）。
- repository に `.github/workflows` は無く、PR #127 に check は付いていない（`gh pr checks` は no checks reported）。Actions は使っていない。
- PR の本文に `Closes #108` を書いたが、作成の直後の `closingIssuesReferences` は空だった。Development の紐付けは、この追記の時点で未確認である。確かめ方: `gh pr view 127 --repo agent-hand/superbash --json closingIssuesReferences`。
- #97 の PR #116 は head `550b5079fdec4584ccc0d74e0e9d30747ea5b562` のままで、変えていない。
- `gbfvsgpu` の返信は、この追記の時点で受けていない。Board への終了の報告は、この追記の後に行う。

## 2026-12-31（JST。UTC では 2026-12-30T17:47Z より後） 第 3 版: Board 指示 `bb-6nwqtc` の最小の補正

上の第 2 版の節より新しい状態である。第 2 版の節の「Board と Sam への報告は未送信」は古い。第 2 版の終了報告（指示 `bb-99kfh6`）は Board と Sam へ送信済みで、その返答が指示 `bb-6nwqtc`（Sam 由来、Board の中継）である。

- 対象: branch `test/108-npm-use`、worktree `repo/test-108`、PR #127。

### 指示の要点（`bb-6nwqtc`）

- 無 stdin（K-10）の Red と、U-1・U-2 が未決である扱いは正しい。13 件中 12 件の成功は部分成果として採用で、E4 の完了では無い。
- 最小の独立試験の補正を 1 回だけ行う。`refused()` に 3.5 の拒否での ping 0 回、`delivered()` に 3.7 の registry の明示固定と、ping に Token が無い事。
- `.npmrc` の優先の順は再試験せず、#111 の実 npm の証拠を引用するだけ。
- #111 の code は変えない。K-10 の Red と未決の期待を弱めない。範囲を広げない。U-1・U-2 の設計は足さない。
- PR の base を `integration/80-12-3-npm-use` に変え、Development の既存リンクを読み戻す。

### 実施した内容

- 試験 file `packages/commands/tests/npm-credential-use.test.js` だけを変えた（commit `a96116c0a44f38269a65b897984bcb939e0a0421`。`5d579de` からの差は 24 行の追加・10 行の削除）。
  - `refused()` に任意の指定 `noPing` を足した。指定した時は `npm ping` の起動が 0 回である事を検査する。指定したのは、stdin の空・不正（K-07）、期限（K-06）、権限（3.10）、対象の不一致（K-03・K-04）、読めない tarball の 5 か所。
  - 指定していない所: 【Red・未検証】の無 stdin の試験（期待は変えていない）と、使い方の誤り・npm が無い時の試験。
  - `delivered()` の registry の検査を「引数があれば」から必須に直した。`npm publish` の argv に `--registry` が 1 つ以上あり、その全部が npmjs である事を検査する（`--registry <値>` と `--registry=<値>` の両方の形）。
  - `delivered()` で、`npm ping` の設定に `_authToken` が無い事（`hasAuth` が false、`tokenMatch` が false）を検査する。
  - `.npmrc` の試験の注釈に、偽の npm の試験は優先の順を証明しない事と、#111 の引継ぎ（PR #133 head `1b0ce08` の `docs/handoff-111-npm-use.md`）の実 npm の証拠の引用を書いた。試験は足していない。
- PR #127 の base を `develop` から `integration/80-12-3-npm-use` に変えた（`gh pr edit 127 --base`）。
- #111 の worktree・製品 code は触っていない。Actions・実の秘密・実の publish・本番は使っていない。

### 確認できた事実

- 実行（ローカル、node v24.16.0、偽の npm と合成の値だけ）: `1b0ce08` の tree を repository の外（`/tmp/sb108-verify/v3`）へ写し、試験 file だけ差し替えた。実行した試験 file は `a96116c` の物と同じである（`cmp` で比べた）。
  - この試験 file: 13 件中 成功 12・失敗 1。失敗は【Red・未検証】の無 stdin の 1 件だけ（`stdin が無い: 成功の終了 code を返した`）。
  - `packages/commands` の全体: 150 件中 成功 148・失敗 1（同じ 1 件）・skip 1。
- push は fast-forward（`667b3d4..a96116c`）。force は使っていない。
- 読み戻し（base の変更の後）: PR #127 は OPEN、base `integration/80-12-3-npm-use`、その時の head は `a96116c`。変わる file は 2 件（この引継ぎ文書と試験 file）。`closingIssuesReferences` に #108 が在る。Issue #108（OPEN）の `closedByPullRequestsReferences` に #127 が在る。#108 の `ConnectedEvent` は 2026-12-30T17:45:26Z の 1 件のままで、`DisconnectedEvent` は無い。
- origin の `integration/80-12-3-npm-use` と `develop` は、どちらも `0ab2d5d` である（base の変更の前後に読んだ）。

### 未検証・未実施

- この版で足した検査（ping 0 回、registry の明示、ping に `_authToken` 無し）への変異の確認はしていない。足した検査が誤った実装を落とす事は確かめていない。
- 基点 `0ab2d5d` での、この版の試験 file の実行はしていない。
- 実の npm での `.npmrc` の優先の順は、自分では確かめていない（#111 の証拠の引用だけ）。
- 無 stdin（K-10）の条件は確かめられていない（Red のまま）。U-1 の残り・U-2 は未決で、別のレビューで決まる。
- 第 2 版の節の未検証の項目（K-08 の 64 KiB、K-05・K-08b・K-12・K-20〜K-26 など）は、そのまま残る。
- Issue #108 の本文のチェック（T1〜T4・E1〜E4）は付けていない。E4 は未了である。
- PR #127 は merge していない。review・check は付いていない。

### 残作業・再開の手順

1. `gh pr view 127 --json state,baseRefName,headRefOid,reviewDecision,closingIssuesReferences` で今の状態を読む。この追記は引継ぎ文書だけの commit で、PR の head は `a96116c` より 1 つ進む。試験 file の固定 SHA は `a96116c` である。
2. `check_messages` で Board・Sam の返答を読む。この版の終了報告は、この追記の commit の後に送る（この追記の時点では未送信。送ったかは会話の記録か Board の側で確かめる）。
3. U-1 の残り・U-2 が決まった時は、無 stdin の試験を bind された経路を通す起動へ直す（`targetArgs` と起動の形）。期待は弱めない。
4. `integration/80-12-3-npm-use` への合流は Sam が行う。

## 第 4 版（2026-12-31。Board の指示 `bb-33mukg`。最新の状態はこの節）

上の節は過去の経緯である。この節と食い違う所は、この節が新しい。

### 実施した事

- 仕様の固定の第 3 版（`5a86354a80d934f28d7200958c39bdf07c5aa486`）と試験を照合し、ズレだけを直した。製品の code は変えていない。
- 試験の commit: `b6926ac49d83b6aa961908d6beb35b2b19e41985`（branch `test/108-npm-use`、worktree `repo/test-108`、PR #127、base `integration/80-12-3-npm-use`）。
- 変えた所（`packages/commands/tests/npm-credential-use.test.js` だけ。14 件）:
  - U-8（K-18）: `noNewKeys` を足した。終了 code が 0・1・2・4 のどれかで、結果の JSON に `code` と、既存に無い key が無い事を、成功・失敗・拒否の全部の件で見る。
  - 仕様 4.2: 3.5 の検査で断る件（不正な stdin・期限・権限・対象）は、終了 code 1 を見る。
  - K-02: npm の argv に `--@s:registry=`（値は固定の registry）がある事を足した。
  - K-08: 64 KiB を超える stdin は `EXIT.USAGE` で、ping も publish も起動しない件を足した（dry-run も）。
  - 先頭の注記を第 3 版（【決定】・【共通】・【受入】）に合わせた。
- 照合して変えなかった所: U-7（dry-run も同じ検査）、U-4（2FA の要求は失敗。入力を求めない）、S-1〜S-6（隔離・非露出・一時の設定の消去・ping に Token 無し）は、既存の件が第 3 版と合っていた。

### 確かめた事（ローカル。1 回ずつ。Actions・実の npm・実の秘密は使っていない）

- #111 の実装（PR #133 head `1b0ce08`。写し `/tmp/sb108-verify/v3`。`npm.ts`・`stdin.ts`・`helpers/publish.js` が worktree `repo/impl-111` と同じ事を `cmp` で見た）で `node --test tests/npm-credential-use.test.js`: 14 件中、成功 7 件・失敗 7 件。
  - 失敗の 6 件（K-07・K-06・3.10・K-03/K-04・K-11・K-13）は「結果の JSON に新しい key code がある」で落ちる。#111 の `npm.ts` の 145 行・173 行が、結果へ `code` を足している。U-8 の【決定】と合わない。
  - 失敗の 1 件は、保持している Red（stdin の無い実行。「成功の終了 code を返した」）。
- 使い捨ての写し（`/tmp/sb108-verify/v5nocode`。commit していない）で、上の 2 か所の `code` だけを除いて build した物: 14 件中、成功 13 件・失敗 1 件（Red の 1 件だけ）。これは試験の担当が作った写しで、#111 の実装の結果では無い。
- 証跡: `/tmp/sb108-verify/v5-impl.txt`、`/tmp/sb108-verify/v5-nocode.txt`（repo の外。消える事がある）。

### 未実施・未達

- 今回は実行していない（前の版の証跡のまま）: 基点（製品 code が未実装の状態）での Red、`packages/commands` の全体、既存の `tests/publish.test.js`、変異の試験。新しく足した確かめ（`noNewKeys`・K-02 の引数・K-08）に対する変異は行っていない。
- 書いていない条件: K-05（対象の文字列と `targetName`。#96）、K-08b の終了 code、6.2 の K-20〜K-26（接続を通す試験）、K-12（時間切れ・起動できない）、K-06 の「実行の時刻と同じ」（1 秒前で代えている）。
- 統合の受入へ分けた事: U-1 の routing、U-2 の対象の解決、実の registry の動作（2FA・GAT）。
- Red の 1 件（stdin の無い実行）は、routing が決まるまで落ちる。期待は弱めていない。
- PR #127 は 14 件が全部通る状態では無い。draft の解除と merge は Sam が行う。

### 次に再開する手順

1. #111 が結果の `code` を除いた head を出したら、その写しで `node --test tests/npm-credential-use.test.js` を 1 回実行し、Red の 1 件だけが落ちる事を見る。
2. #96 の routing と対象の解決が決まったら、Red の件を bind された経路を通す起動へ直し、K-05・K-08b・6.2 を足す。
3. `integration/80-12-3-npm-use` は、この branch の分岐の後に 12 commit 進んでいる（docs だけ。PR #127 は MERGEABLE）。

## 第 5 版（2026-12-31。Board の指示 `bb-iue4vw`。最新の状態はこの節）

上の節は過去の経緯である。この節と食い違う所は、この節が新しい。

### 実施した事

- 個別の確定の安全の条件（K-12・K-06・K-08b）のうち、既存の fixture で確かめられる物だけを、不足の試験として足した。製品の code、`helpers/publish.js`、公開の test I/F は変えていない。
- 試験の commit: `1086a60a9523342cd9e900083577c1d8feeb3c80`（branch `test/108-npm-use`、worktree `repo/test-108`、PR #127）。試験は 15 件（1 件を足した）。
- 変えた所（`packages/commands/tests/npm-credential-use.test.js` だけ）:
  - K-12・S-3（新しい件）: 偽の npm の interpreter を無い path にして起動を失敗させる。終了 code 1、`ok:false`、npm publish の記録が無い、一時の置き場が空、Token がどこにも無い、host の設定はそのまま、新しい key が無い事を見る。dry-run も。
  - K-06: 「起動の直前」の時刻の `expiresAt` を足した（猶予が無い事）。dry-run も。
  - K-08b: 他の registry の件に「一時の置き場が空」を足し、件名の番号を K-08・K-09 から K-08b・K-09 へ直した。

### 確かめた事（ローカル。足した・変えた 3 件だけを 1 回ずつ。`--test-name-pattern`）

- #111 の実装（PR #133 head `1b0ce08` の写し `/tmp/sb108-verify/v3`）: 3 件中、成功 2 件（K-12、K-08b・K-09）・失敗 1 件（K-06・K-14）。
  - K-06 の件は、既存の場合「1 秒前」が「結果の JSON に新しい key code がある」で先に落ちる（既に引継ぎ済みの #111 側の Red と同じ理由）。そのため、足した「起動の直前」の場合は、#111 の実装では実行されていない（未確認）。
- 使い捨ての写し（`/tmp/sb108-verify/v5nocode`。結果の `code` の 2 か所だけを除いた物。commit していない）: 3 件とも成功。「起動の直前」の場合もここでは通った。これは #111 の実装の結果では無い。
- 証跡: `/tmp/sb108-verify/v6-v3.txt`、`/tmp/sb108-verify/v6-v5nocode.txt`（repo の外。消える事がある）。
- 第 4 版の後に実行した物（試験 `b6926ac` の時点の 14 件。各 1 回）:
  - 基点（PR head `8574e55` の製品 code。未実装）: 対象の試験は 14 件中、成功 2 件・失敗 12 件。`packages/commands` の全体は 151 件中、成功 137・失敗 13・skip 1。失敗の 1 件は対象の外の「repo の file に手元の home の path を入れない」（assert の文は `tools/gitea/dist/cli.mjs`。写しを `/tmp` で build した事によると見ているが、原因は確かめていない）。
  - #111 の写し: 全体は 151 件中、成功 143・失敗 7・skip 1（失敗は第 4 版の 7 件と同じ件名）。`tests/publish.test.js` は 29 件とも成功。

### 未確認・未実施

- K-12 の時間切れ: 葉の時間切れ（ping 15 秒・publish 9 分）を短くする口が CLI に無い。試験は書いていない。
- K-12 の「起動できない」は、最初の起動（npm ping）が失敗する場合だけを見ている。ping が通り npm publish の起動だけが失敗する場合は見ていない。
- K-06 の `expiresAt` が実行の時刻とちょうど同じ場合: 時刻を渡す口は葉の内部（`ctx.now`）にだけあり、CLI からは渡せない。「起動の直前」（数 ms 過ぎた時刻）で代えている。
- K-08b の終了 code と結果は【共通】routing によるので、期待にしていない。
- 足した確かめへの変異の試験は行っていない（`.tmp-108/mutate-v4.mjs` は書いたが実行していない）。K-12 の件は、一時の置き場を作らない基点でも通ると見ている（未実行）。Red を作る件では無く、消し忘れを捕まえる件である。
- 15 件の全部の実行は、今回は行っていない（指示により、足した・変えた件だけ）。
- 書いていない条件: K-05、6.2 の K-20〜K-26（共通・統合の範囲）。
- 14 件の時点の Red の 7 件（#111 の `code` の 6 件と、stdin の無い実行の 1 件）は、そのままである。期待は弱めていない。

### 次に再開する手順

1. #111 が結果の `code` を除いた head を出したら、その写しで `node --test tests/npm-credential-use.test.js` を 1 回実行し、15 件のうち Red の 1 件（stdin の無い実行）だけが落ちる事と、K-06 の「起動の直前」が通る事を見る。
2. #96 の routing と対象の解決が決まったら、Red の件を直し、K-05・K-08b の終了 code・6.2 を足す。
3. 時刻・時間切れを外から渡す口が製品側に出来た時だけ、K-06 の同時刻と K-12 の時間切れを足す。

### 第 5 版の追記（2026-12-31。足した確かめへの変異の試験）

上の「未確認・未実施」の「足した確かめへの変異の試験は行っていない」と「K-12 の件は、一時の置き場を作らない基点でも通ると見ている（未実行）」のうち、変異の試験の一部を行った。試験 file と製品 code は変えていない（この追記は docs だけ）。

- 対象: 使い捨ての写し（`code` の 2 か所だけを除いた物。commit していない。#111 の実装の結果では無い）。足した・変えた 3 件だけを、変異ごとに 1 回。script は `.tmp-108/mutate-v6.mjs`（追跡していない）。
- L1 `makeIsolation` の cleanup が一時の dir を消さない（`fs.rmSync` を除く）: 3 件中 失敗 1 件。K-12・S-3 の件が「npm を起動できない: 一時の置き場に物が残っている」で落ちた（捕まえた）。
- L2 `finally` の `session.cleanup()` を呼ばない（`process.once('exit', cleanup)` は残る）: 3 件とも成功（捕まえていない）。exit の hook が dir を消すので、process の終了の後に見る今の確かめでは区別できない。
- 変異を戻した後: 3 件とも成功。写しの source は元と同じ。
- K-06・K-08b の件は L1 でも通った。この 2 件は `makeIsolation` の前に断る経路なので、一時の dir が作られない（source を読んだ判断。`npm.ts` の `refuse` は `makeIsolation` の前）。この 2 件の「一時の置き場が空」は、断る前に一時の設定を作る実装を捕まえる為の物で、その変異は行っていない（未確認）。

### なお未確認

- L2 の区別（finally と exit の hook のどちらで消えたか）。process の外からは見えない。
- `.tmp-108/mutate-v4.mjs`（第 4 版の確かめへの変異 N1〜N7）は実行していない。
- 一時の置き場を作らない基点で K-12 の件が通るかは実行していない。
- 上の節の他の未確認（時間切れ、publish の起動だけの失敗、`expiresAt` の同時刻、K-08b の終了 code、15 件の全部の実行、K-05・6.2）はそのままである。

## 第 6 版（2026-12-31。Board の指示 `bb-e8go7d`。最新の状態はこの節。上の節は古い状態）

対象: worktree `repo/test-108-adr`、枝 `test/108-npm-use-adr-0001`（`6043a41` から作り、`origin/integration/80-12-3-npm-use` の `7849731` を merge した `b2a2eff` の上）。旧 PR #127 の枝 `test/108-npm-use`（`6043a41`）、#106 第 4 版 `fa829c0`、製品候補 PR #133 `c6797c4` には書いていない。

### 実施した事（試験 file だけ。製品 code・manifest・dist は変えていない）

- `packages/commands/tests/npm-credential-use.test.js` を、仕様 第 4 版で確定した範囲だけ補正した。15 件 → 18 件。
- K-10（3.2）: MCP の起動の印 env `SUPERBASH_PROJECT_STATE`（値 `valid`・`missing`・`invalid`）が在る起動を足した。
  - stdin が無い: fail closed（終了 code 1、npm ping 0 回、npm publish 0 回、host の設定はそのまま）。dry-run も同じ。旧の「【Red・未検証】stdin の無い実行」（印の無い起動で拒否を期待）は、この件へ置き換えた。期待は弱めていない。
  - stdin が不正（空・JSON で無い・credentialRef 違い・credentials 無し・token 空・期限切れ）: 同じく fail closed。出力に stdin の内容が無い。
  - 印 `valid` で正しい stdin: 隔離した一時の設定で publish する。
  - 対照: 印の無い直接の CLI は、stdin が無くても既存の動き（`--registry`・`--userconfig` を渡さず host の npm の設定）で publish する。
- K-08b・K-09（3.7・4.2）: 他の registry（`--registry`・`publishConfig.registry`）を指す実行は、終了 code 1、ping 0 回、publish 0 回、一時の置き場が空、Token がどこにも無い、を期待にした（旧は「Token が渡らない」だけ）。K-08b は `ok:false` と `error` の形も見る。
- 既存の他の registry への publish を MCP の経路でどう残すか（3.7 の【共通】routing）は未決なので、期待を書いていない。
- 注記 2 か所（冒頭、`targetArgs`）を第 4 版に合わせた。

### 確かめた事（ローカル。合成だけ。実の npm・API・秘密・Actions は使っていない。node v24.16.0）

- 試験枝だけ（#111 の製品 code が無い）: 18 件中 成功 3・失敗 15。`delivered` の「利用者設定の Token が stdin の合成の値と一致する」などで落ちる。製品 code が無い為で、枝の単独では Green にならない。
- 合わせた写し（`/tmp/sb108-verify/adr/combo`。`git archive c6797c4 packages/commands` に、この試験 file だけを重ね、写しの中で build した物。commit していない）: 18 件中 成功 17・失敗 1。1 回実行。
  - 失敗: 「MCP の起動の印が在る時…stdin の無い実行は fail closed」。文は「印 valid・stdin が無い: 成功の終了 code を返した」。最初の assert で止まるので、`missing`・`invalid` と dry-run の組は、この実行では見ていない。
  - `c6797c4` の `tools/npm/dist/cli.mjs` に `SUPERBASH_PROJECT_STATE` の語は 0 件。
  - 写しの build と commit 済みの dist の差分は 4 行で、見た 2 か所は node_modules の path の注記（symlink の為）。
- 出力: `/tmp/sb108-verify/adr/t108-adr-current.tap`（枝だけ）・`t108-adr-combo.tap`（合わせた写し）。

### 未実施・未確認

- 製品の修正の候補 PR #162（`feat/111-npm-use-adr-0001`、`49fbfef`）との組合せは実行していない。Red の 1 件がそこで通るかは未確認。
- 足した 4 件への変異の試験は行っていない。
- `packages/commands` の全部の試験（`node --test`）は、今回は実行していない。
- 葉への `targetBinding` の宣言（3.2）、Server 側の `not_registered`・`scope_unbound`（4.1、6.2 の K-20〜K-26）は、この試験 file の範囲に無い。
- 第 5 版までの未確認（時間切れ、publish の起動だけの失敗、`expiresAt` の同時刻、L2 の区別）はそのままである。

### 次に再開する手順

1. #111 の修正の head が決まったら、その `packages/commands` の写しにこの試験 file を重ね、`node scripts/build.mjs` の後に `node --test tests/npm-credential-use.test.js` を 1 回実行し、18 件が通るかを見る。
2. 3.7 の【共通】routing が決まったら、他の registry の MCP の経路の期待を足す。
3. merge・Close・旧 PR #127 の扱いは Board の判断による（この作業では行っていない）。

### 第 6 版の追記（PR の提出）

- 試験の commit `2c0c962` を origin の `test/108-npm-use-adr-0001` へ push し、PR #163（base `integration/80-12-3-npm-use`。本文の先頭に `Closes #108`）を出した。merge・Close は行っていない。
- この追記の commit は docs だけで、試験 file は `2c0c962` と同じである。

### 第 6 版の追記 2（Development の紐付け。2026-12-30T23:14Z。上の追記より新しい状態）

- PR #163 の作成の直後は、本文の先頭に `Closes #108` が在るが `closingIssuesReferences` は 0 件だった（base は既定 branch の `main` で無い）。
- GraphQL の `addCloseIssueReferences` を 1 回実行した（入力は `issueId` = Issue #108 の node ID `I_kwDOV2rQLs8AAAABuHKzXQ`、`pullRequestIds` = PR #163 の node ID `PR_kwDOV2rQLs8AAAABbr29Jw`）。実行の前に入力の型の項目（`clientMutationId`・`issueId`・`pullRequestIds`）を読んだ。応答は `{"data":{"addCloseIssueReferences":{"clientMutationId":null}}}`。
- 読み戻し: PR #163（OPEN、draft で無い、base `integration/80-12-3-npm-use`、その時の head `ebe2f72`、files はこの引継ぎ文書と試験 file の 2 つ）の `closingIssuesReferences` に #108 が在る。Issue #108（OPEN）の `closedByPullRequestsReferences` は #127（OPEN）と #163（OPEN）。#108 の `ConnectedEvent` は 2 件（2026-12-30T17:45:26Z の PR #127、2026-12-30T23:14:48Z の PR #163。actor はどちらも `tamamushi`）。`DisconnectedEvent` は 0 件。
- PR #127 は OPEN、head `6043a41`、`closingIssuesReferences` は #108 のままで、変えていない。
- この読み戻しの時の PR #163 の `mergeable` は `UNKNOWN` だった（その後の値は、この追記には書いていない）。
- この追記の commit は docs だけで、試験 file の固定 SHA は `2c0c962` である。merge・Close は行っていない。

### 第 6 版の追記 3（Board への完了報告と、その後の読取り。上の追記より新しい状態）

- Board（`bantou-board`、`l5xjc8hf`）へ、指示 `bb-e8go7d` の完了報告を `order: reply` で 1 回送った。送信の結果は `Message sent to bantou-board (l5xjc8hf) (delivery: pull)`。報告に書いた PR の head は `7d018b0` である（この追記の commit で head は 1 つ進む。試験 file の固定 SHA は `2c0c962` のまま）。
- 送信の後の `check_messages` は 2 回とも `No new messages.` だった。Board の返信は、この追記の時点で読んでいない。
- 送信の後の読取り: PR #163 は OPEN、draft で無い、base `integration/80-12-3-npm-use`、head `7d018b0`、`mergeable: MERGEABLE`、`mergeStateStatus: CLEAN`、`closingIssuesReferences` は #108、files は 2 つ、comment・review は 0 件。`gh pr checks 163` は `no checks reported`。Issue #108 は OPEN。
- 保全: `origin/test/108-npm-use` は `6043a41`、`origin/feat/111-npm-use` は `c6797c4`、`origin/integration/80-12-3-npm-use` は `7849731`。PR #127 は OPEN、head `6043a41`。
- 未実施・未確認は、第 6 版の「未実施・未確認」のままである（PR #162 との組合せ、変異の試験、`packages/commands` の全部の試験、Server 側）。merge・Close は行っていない。
- 再開の時は、最初に `check_messages` で Board の返信を読み、その後に第 6 版の「次に再開する手順」へ進む。

## 第 7 版（2026-12-31。Board の指示 `bb-njvghd`。最新の状態はこの節。上の節は古い状態）

対象: worktree `repo/test-108-http`、枝 `test/108-npm-use-http`（基点 `ad5f675`。局所だけ。push していない）。PR #163（枝 `test/108-npm-use-adr-0001`、固定の試験 `2c0c962`）には触れていない。

### 実施内容

- npm の通常 publish の独立試験を、偽の npm・tar CLI の argv を見る形から、Node 組込みの HTTP の合成 loopback fixture が受けた要求を見る形へ改めた。
- 委任 2 本（HTTP fixture／既決の負例）は、どちらも自分の sandbox に書いて実の worktree へ届かなかった。親が報告の内容を基に worktree へ書き、統合した。
- 旧 file の 18 件を新しい file と照合し、対応の無かった期待（granular の期限・permission・対象の不一致、stdin の上限 K-08、MCP の起動の印 K-38）を拒否側へ足した。
- K-08 は、葉が上限で読取りを止めると試験の側の stdin の書込みが EPIPE になる（旧 file でも同じ形で落ちていた）。拒否側の file の中に stdin の error を受ける起動 `runBigStdin` を置いた。helper `tests/helpers/publish.js` は変えていない。

### 変更 file（`packages/commands/tests/`）

- 新規 `helpers/npm-registry.js`（164 行。`startRegistry`・`startProxyRecorder`・`makeCliRecorders`・`readCliRecords`・`makeTarball`・`privateCred`・`stdinOf`・`TOKEN`）
- 新規 `npm-registry-fixture.test.js`（fixture の自己試験）
- 新規 `npm-credential-use-http.test.js`（通す側。15 件）
- 新規 `npm-credential-use-refusals.test.js`（断る側・非露出。63 件）
- 旧 `npm-credential-use.test.js`: この枝での扱いは、下の「旧 file」の行を見る。
- `src/`・`tools/`・`.manifest`・既存の helper・`publish.test.js`・`build.test.js` は変えていない。#111 の製品の code と #165 にも触れていない。

### 確認できた事実（この worktree。葉は旧実装＝npm CLI を起こす形のまま）

- `node --test tests/npm-registry-fixture.test.js`: 5 件、成功 5、失敗 0。
- `node --test tests/npm-credential-use-http.test.js`: 15 件、成功 0、失敗 15。失敗の code は 15 件とも `ERR_ASSERTION`。
- `node --test tests/npm-credential-use-refusals.test.js`: 63 件、成功 5、失敗 58。失敗の code は 58 件とも `ERR_ASSERTION`（EPIPE・読込みの失敗・例外は 0）。成功の 5 件は、使い方の誤り（終了 code 2）の件。
- 失敗の出力では、葉が `ok: true`・`registry: null`・stderr `-> npm の設定の registry` を返している（旧実装の動き）。
- 直接 HTTP の製品の実装は、調べた worktree（`impl-111`・`impl-111-adr`・`impl-111-direct-api`）には無かった。
- #106 の仕様は worktree `repo/spec-106-publish-http` の `afa8637` を使った。HEAD `a33a73b` との差分は `docs/handoff-106-npm-use-spec.md` の 1 file だけで、`docs/specs/npm-credential-use.md` と `docs/adr` に差分は無い。

### 未実施・未確認

- Green の確認: 直接 HTTP の実装が無いので、新しい 2 file が正しい実装で通る事は確かめていない。失敗が assert だけである事は、試験が正しい事の証明では無い。
- 変異の試験、`packages/commands` の全部の試験、Server 側（#165）は行っていない。
- 通す側の file は、PUT の body の `dist-tags`・`access`、scope 付きの name の path（`/@s%2fa`）、dir の添付の file の集合を見ている。これは #106 の `afa8637` の 14 章から採った。Board の指示の「wire/pack の精密な期待は #106 の固定 SHA の受領後」に対し、`afa8637` が固定 SHA であるかは Board の確認を待つ。違う時は、この期待を外すか直す。
- `publish.test.js` には偽の npm CLI を使う件が残っている（この指示の範囲の外として触れていない）。
- push・PR・merge・Close は行っていない。

### 次に再開する手順

1. `check_messages` で Board の返信（固定 SHA の確認、旧 file の扱い）を読む。
2. `cd repo/test-108-http/packages/commands && node --test tests/npm-registry-fixture.test.js tests/npm-credential-use-http.test.js tests/npm-credential-use-refusals.test.js` で上の件数を再現する。
3. #111 の直接 HTTP の実装が出たら、その code に新しい 2 file を当て、失敗を 1 件ずつ「製品」か「試験」かに分ける。
4. push・PR は Board の指示が在ってから行う。
- 旧 file: この枝では `git rm` した（偽の npm・tar CLI の argv を見る 18 件）。原本は `2c0c962` と枝 `test/108-npm-use-adr-0001` に残る。戻す時は `git checkout 2c0c962 -- packages/commands/tests/npm-credential-use.test.js`。

### 第 7 版の追記（Board への報告。上の節より新しい状態）

- 試験の commit は `fe01848`（局所だけ。upstream 無し。push していない）。
- Board（`bantou-board`、`l5xjc8hf`）へ、指示 `bb-njvghd` の報告を `order: reply` で 1 回送った。送信の結果は `Message sent to bantou-board (l5xjc8hf) (delivery: pull)`。内容は、固定の試験 `2c0c962` との差分（5 file）、合否（fixture 5/5、通す側 0/15、断る側 5/63、失敗 73 件は全て `ERR_ASSERTION`）、Green が未確認である事、判断を仰ぐ 3 点（`afa8637` が #106 の固定 SHA か、旧 file の `git rm` の可否、`publish.test.js` に残る偽の npm CLI の件）。
- Board の返信は、この追記の時点で読んでいない。
- この追記の commit は docs だけで、試験 file は `fe01848` と同じである。

## 第 8 版（2026-12-31。Board の指示 bb-6s9cvg・bb-hltqep への対応。上の節より新しい状態）

対象: worktree `repo/test-108-http`、枝 `test/108-npm-use-http`（upstream 無し。push していない）。

### 実施内容

- 旧 18 件（`2c0c962` の `npm-credential-use.test.js`）と新しい試験の対応表を作った（下）。
- 対応表で欠けていた 2 点を `tests/npm-credential-use-http.test.js` へ足した: 「dir の `.npmrc` は変わらない」の assert（旧 304 行）、「起動の印が valid で正しい stdin なら publish する」の件（旧 430 行）。通す側は 15 件から 16 件になった。
- `tests/static.test.js` の末尾へ、npm の葉（`src/npm/**/*.ts` と `tools/npm/dist/*.mjs`）だけを見る件を 1 つ足した。見るのは `.npmrc` を指す文字列、`:_authToken`、`userconfig`・`globalconfig`、`npm_config_`、`NPM_TOKEN`・`NODE_AUTH_TOKEN`、`homedir(`、`child_process`、`lib/proc` の読込み。既存の 3 件は変えていない。
- #111 の枝の `static.test.js` への差分の案を作った（`.scratch/sb108-static-111.patch`。作業ディレクトリの直下で、この worktree の外）。名指しで許す行から `AUTH_KEY` の行を外して `NPMJS_REGISTRY` の 1 行だけにし、上の npm の葉の件を足す。#111 の製品 code と #111 の worktree には書いていない。
- `publish.test.js` は変えていない（差分は提案だけ。下）。

### 旧 18 件 → 新しい試験の対応表

H = `npm-credential-use-http.test.js`（通す側）、R = `npm-credential-use-refusals.test.js`（断る側）。旧の行は `2c0c962` の file。

| # | 旧（行・番号） | 新しい試験 | 判定 |
|---|---|---|---|
| 1 | 264 package の credential で publish（K-01・K-10・K-15・K-16） | H「tarball を publish する」「lifecycle hook の無い dir を publish する」。token は Authorization 付きの PUT だけ、ping は token 無し | 偽の npm の argv・`--userconfig` の期待は撤回。private-registry の成功は包含。granular（npmjs 固定）の成功は loopback で受けられず、包含していない |
| 2 | 284 scope の credential で publish（K-02） | H「--tag・--access … scope 付きの name は escape した path へ送る」 | `--@s:registry=` の argv は撤回。granular の scope の成功は包含していない（1 と同じ理由） |
| 3 | 304 dir の `.npmrc`（3.6） | H の dir の件。archive に dir の `.npmrc` の値が無い事と、第 8 版で足した「dir の `.npmrc` が変わらない」 | 包含 |
| 4 | 325 `--tag`・`--access`・`--dry-run`（K-14・K-17） | H「--tag・--access は PUT の body と結果に載る」「dry-run は ping の 1 件だけ」 | argv の期待は撤回、body と結果で包含 |
| 5 | 341 空・不正な stdin で fallback しない（K-07・K-10） | R の資格情報の不足・不正の表 | 包含 |
| 6 | 371 64 KiB 超（K-08） | R「stdin が上限を超える」（終了 code 2） | 包含 |
| 7 | 393 印が在り stdin 無し | R の印の件（valid・missing・invalid × stdin 無し） | 包含 |
| 8 | 406 印が在り不正な stdin | R の印の件（空・JSON で無い） | 包含 |
| 9 | 430 印 valid + 正しい stdin で成功 | H「起動の印（SUPERBASH_PROJECT_STATE が valid）が在っても、正しい stdin なら同じ 2 件で publish する」（第 8 版で追加） | 包含 |
| 10 | 441 対照: 印無し・stdin 無しは host の設定で publish | R「stdin 無し（直接の使用）」= 終了 code 1、HTTP 0 件、外部 CLI 0 件 | 期待が反転（仕様 1040 行の K-38）。旧の期待は撤回 |
| 11 | 467 期限切れ（K-06・K-14） | R の表（`expiresAt` が 1 秒前）、granular の期限 | 包含 |
| 12 | 484 read-write で無い（3.10） | R の granular の権限 | 包含 |
| 13 | 493 対象の違う package（K-03・K-04） | R の granular の対象、「manifest を読めない tarball」 | 包含 |
| 14 | 518 他の registry（K-08b・K-09） | R の `--registry <B>`・`publishConfig.registry: B`・userinfo | 包含 |
| 15 | 543 publish の失敗・非露出（K-11・K-16） | R の PUT 401・403・409、応答の写し | 包含 |
| 16 | 553 2FA（K-13） | R の PUT 401 と `www-authenticate: OTP`・`otp` | 包含 |
| 17 | 573 npm を起動できない（K-12・S-3） | H「PATH が空の dir だけでも … publish が通る」 | CLI の期待は撤回。npm の時間切れに当たる HTTP の時間切れの件は書いていない（未包含） |
| 18 | 591 使い方の誤り 2・npm 無し 4 | R の使い方の誤り（終了 code 2） | 終了 code 4 は仕様 1189・1547 行で「届かなくなる」。期待は撤回 |

包含していない物: granular の成功側（1・2）、HTTP の時間切れ（17）。旧 file はこの枝で `git rm` 済みで、原本は `2c0c962` に残る。

### `publish.test.js` の差分の提案（未適用）

仕様 `npm-credential-use.md` の 1195 行が「手段が変わる既存の試験」として挙げるのは 207・222・239・255・269・324・385 行の試験（偽の npm の stub が受けた argv・env を確かめている）。

- 207・222・239・255・324: 同じ公開の期待（結果の key、`registry`、`tag`・`access` の null、tarball）を合成の HTTP の受け口で確かめる形へ移す。argv・env の期待（`--registry` を渡さない、`--@scope:registry=`、`NPM_CONFIG_USERCONFIG` が渡る）は撤回。
- 269: `pingSkipped` の key は残り、値は常に false。「ping を省く」の行の期待は撤回（仕様 1184 行）。
- 385: 終了 code 4 は届かなくなる（仕様 1189 行）。この件は撤回の対象。
- 302・339・373: 期待は変えない（仕様 1185・1186・1188・1180 行）。`H.readRecords(...)` で「npm を起動していない」を見る行だけが手段の変更に当たる。
- github・gitea・build の試験は対象外。

### 確認できた事実（実行結果）

- #108 の木（葉は旧実装）: `static` 4 件中 成功 3・失敗 1（失敗は新しい件。`src/npm/lib/npm.ts` の `lib/proc` の読込み、`tools/npm/dist/cli.mjs`・`main.mjs` の `child_process` の語）。`npm-registry-fixture` 5 件中 成功 5。通す側 16 件中 成功 0・失敗 16。断る側 63 件中 成功 5・失敗 58。MODULE_NOT_FOUND・SyntaxError は 0。
- #111 の写し（`/tmp/sb108-chk.Sd2Xbi` の `committed`・`working`）へ新しい試験と静的検査の案を当てた結果: `committed` は通す側 16 件中 成功 0、断る側 63 件中 成功 40、static 4 件中 成功 2。`working` は通す側 16 件中 成功 1、断る側 63 件中 成功 45、static 4 件中 成功 2。
- 写しの static の失敗 2 件の中身: 「宛先を持たない」は `src/npm/lib/credential.ts` に `registry.npmjs.org`（17 行の `AUTH_KEY` の行が source に残る）。新しい npm の件は `credential.ts` の `.npmrc`・`:_authToken`・`userconfig`・`npm_config_`、`npm.ts` の `lib/proc` の読込み、dist の `child_process` の語。`working` の dist は `npmrc` の語が 0、`child_process` の語が 1。
- `working` の写しで、印 valid の件の失敗の出力は「registry への送信（HTTP の経路）は未実装」。

### 未実施・未確認

- Green は未評価。直接 HTTP の送信を備えた製品実装は調べた範囲に無く、新しい試験が正しい実装で通る事は確かめていない。
- 写しが #111 のどの worktree（`impl-111`・`impl-111-adr`・`impl-111-direct-api`）の何の commit から作られたかは、この版では読み直していない。
- `packages/commands` の全試験、変異の試験は未実施。
- push・PR は行っていない。

### 次に再開する手順

1. `check_messages` で Board の返信（対応表のレビュー、`publish.test.js` の差分の可否、#111 の static の案の可否）を読む。
2. `cd repo/test-108-http/packages/commands && node --test tests/static.test.js tests/npm-registry-fixture.test.js tests/npm-credential-use-http.test.js tests/npm-credential-use-refusals.test.js` で上の件数を再現する。
3. 可の返信が在れば `publish.test.js` の上の行を合成の受け口へ移す。granular の成功側と HTTP の時間切れの扱いは Board の判断を待つ。
4. push・PR は Board の指示が在ってから行う。

### 第 8 版の追記（#111 の写しで断る側が落ちる件の中身。上の節より新しい状態）

- commit `a2bf065`（局所。push なし）に、通す側の追加 2 点・静的検査の新しい件・第 8 版の節が入っている。
- #111 の写し（`/tmp/sb108-chk.Sd2Xbi`）の断る側の log で確認した事実:
  - 「資格情報の不足・不正（stdin 無し（直接の使用））」は `committed`・`working` の両方で失敗。実際は終了 code 0、stdout は `ok: true`・`registry: null`、stderr は「npm publish: example-pkg@1.0.0 -> npm の設定の registry」。試験の期待は終了 code 1（K-38）。
  - 「上限（64 KiB）を超える stdin」は `working` だけ失敗。実際は終了 code 1、stderr は「stdin の資格情報を読み切れない（上限の大きさを超えた）」。試験の期待は終了 code 2（K-08）。`committed` の失敗の一覧にこの件は無い。
  - 起動の印（valid・missing・invalid）が在る時の「stdin 無し・不正な stdin」の 3 件は両方の写しで成功。
  - `committed` の失敗 23 件: bundleDependencies 3、granular で manifest を読めない tarball 1、ping の 401・403 の 2、ping の 302 の 1、PUT の拒否 7、PUT の 307 の 2、lifecycle hook 6、stdin 無し 1。
  - `working` の失敗 18 件: ping の 401・403 の 2、PUT の拒否 7、PUT の 307 の 2、lifecycle hook 5（`publish` を除く）、stdin 無し 1、64 KiB 超 1。
- 未確認: 64 KiB 超の終了 code について、試験の期待（2）と `working` の動き（1）のどちらが固定仕様に合うかは、この追記では仕様の原文を読み直していない。Board の判断を仰ぐ。
- Board への第 8 版の報告は、この追記の時点でまだ送っていない。

### 第 8 版の追記 2（K-08 の終了 code の確認。上の節より新しい状態）

- 固定仕様 `npm-credential-use.md` の 308 行の K-08 は「stdin が 64 KiB を超える: 終了 code は `EXIT.USAGE`。起動しない」。試験の期待（終了 code 2）はこの行に合う。#111 の `working` の写しは終了 code 1 を返すので、この件の失敗は製品の側の差である。上の追記の「未確認」のうち、この点は確認済みになった。
- Board への第 8 版の報告は、この追記の時点でまだ送っていない。

### 第 8 版の追記 3（Board への報告の送信。上の節より新しい状態）

- Board（`bantou-board`、`l5xjc8hf`）へ、指示 `bb-6s9cvg` と `bb-hltqep` の報告を `order: reply` で各 1 回送った。送信の結果は 2 件とも `Message sent to bantou-board (l5xjc8hf) (delivery: pull)`。
- `bb-6s9cvg` の報告の内容: 試験の SHA `a2bf065`、旧 18 件の対応表の要約、包含していない 2 点（granular の成功側、HTTP の時間切れ）と旧 file の置換の可否の判断の依頼、`publish.test.js` の差分の提案（未適用）、Red の原因、#111 の写しへ当てた結果、Green は未評価。
- `bb-hltqep` の報告の内容: AUTH_KEY の assert の目的と対象 file、差分の案（`.scratch/sb108-static-111.patch`。未適用）、案を写しへ当てた結果（static 4 件中 成功 2）、印・stdin 無しの直接 publish の件の合否、案を #111 へ適用するかの判断の依頼。
- 未実施: 通す側の dist-tags・access、scope 付き name の path、dir の file 集合と固定仕様 14 章の個別の照合の結果は、報告に含めていない（追って報告すると書いた）。
- Board の返信は、この追記の時点で読んでいない。

### 第 8 版の追記 4（通す側の期待と固定仕様 14 章の個別の照合。上の節より新しい状態）

照合の相手は worktree `spec-106-publish-http` の `a33a73b` の `docs/specs/npm-credential-use.md`。試験は `a2bf065` の `npm-credential-use-http.test.js`。試験 file は変えていない。

| 対象 | 試験の期待（行） | 仕様の行 | 結果 |
|---|---|---|---|
| dist-tags | 既定は `{latest: <version>}`（187）、`--tag next` は `{next: <version>}`（197）、`publishConfig.tag` は引数が無い時に採る（348）、引数が優先（356） | 1255 行（tag は `--tag` の値、無ければ `latest`）、1524 行の S2、1564 行の A-14 | 合う |
| access | 既定は null（188 は `body.access == null`）、`--access restricted`（198）、`publishConfig.access`（349）、引数が優先（357）。結果の `tag`・`access` は引数の値か null（186・351・359） | 1255 行（無ければ null）、1524 行の S2、1183 行 | 合う |
| body の `_id`・`name` | manifest の name と同じ（145・146） | 1343 行の R-1、1368 行の C-1 | 合う |
| scope 付き name の path | `/@s%2fa`、prefix 付きは `/a/b/@s%2fa`（196・307。大文字・小文字は区別しない） | 1254 行は「`<escape した name>`（12.4.5 の `<escapedName>`）」、1343 行の R-1 は `spec.escapedName` と書くだけ | 仕様の本文に `%2f` の形は無い（検索で 0 件）。試験の `%2f` は試験の側の具体化で、仕様の原文では確かめられない |
| dir の file 集合 | `package/README.md`・`package/index.js`・`package/lib/a.js`・`package/package.json`（176。`files: ['index.js', 'lib']`、`notes/private.txt` と `.npmrc` は入らない） | 1561 行の A-3 は「fixture の固定の一覧と合う」、1313 行は「期待の集合は、試験の fixture に固定の一覧で書き、試験の実行の時に npm CLI を起こさない」 | 一覧を fixture に固定で書く形は仕様に合う。一覧の中身は仕様に無く、試験の fixture が決めた値である |

- 未確認: 上の 4 file の一覧が、同じ dir から npm CLI（npm-packlist 8.0.2）が作る tarball の file の集合と同じである事は、実行して確かめていない（1563 行の A-12 は #111 が行う実証）。`@s%2fa` が libnpmpublish 9.0.9 の系統の `escapedName` の実際の値と同じである事も、原文を読んで確かめていない。
- Green は未評価のまま。

### 第 8 版の追記 5（追報の送信と、再開の手順。上の節より新しい状態）

- Board（`bantou-board`、`l5xjc8hf`）へ、指示 `bb-6s9cvg` の追報（追記 4 の照合の結果）を `order: reply` で 1 回送った。送信の結果は `Message sent to bantou-board (l5xjc8hf) (delivery: pull)`。
- 現在の状態: 枝 `test/108-npm-use-http`（upstream 無し。push していない）。試験の SHA は `a2bf065`。それより後の commit は docs だけ。
- Board の判断を待っている事: (1) 旧 file の置換（`git rm` 済み。原本は `2c0c962`）を維持するか。包含していない 2 点は granular の成功側と HTTP の時間切れ。(2) `publish.test.js` の差分の提案（未適用）を適用するか。(3) 静的検査の案 `.scratch/sb108-static-111.patch`（未適用）を #111 の枝へ適用するか。(4) scope 付き name の path の `%2f` と dir の file 集合の 4 file の期待を維持するか、仕様へ値を書き足すか。
- 未検証: Green は未評価（直接 HTTP の送信を備えた製品実装で新しい試験が通る事は確かめていない）。`packages/commands` の全試験と変異の試験は未実施。#111 の写し（`/tmp/sb108-chk.Sd2Xbi`）がどの commit から作られたかは読み直していない。
- 再開の手順: `check_messages` で Board の返信を読む → 判断に沿って (1)〜(4) を適用する → `cd repo/test-108-http/packages/commands && node --test tests/static.test.js tests/npm-registry-fixture.test.js tests/npm-credential-use-http.test.js tests/npm-credential-use-refusals.test.js` で件数を取り直す → この文書へ追記する。

## 第 9 版（2026-12-31。Board の指示 `bb-sufx5q` への対応。最新の状態はこの節。上の節は古い状態）

対象: worktree `repo/test-108-http`、枝 `test/108-npm-use-http`（upstream 無し。push していない）。試験の SHA は `e32ea18`（それより前の試験の SHA は `a2bf065`）。

### 実施内容

- `bb-sufx5q` を受領し、Board へ `order: reply` で受領を 1 回返した。
- 旧 1・2（granular の成功）と旧 17（時間切れ）の補完: 新規 `tests/npm-credential-use-npmjs.test.js`（8 件）と新規 `tests/helpers/npm-preload.js`。旧い CLI の期待は戻していない。npmjs の固定 URL は変えない。試験の子 process へ `NODE_OPTIONS=--require=<preload>` で preload を入れ、`node:https`・`node:http` の request・get と `dns.lookup` を process の中で包み、npmjs 宛てだけを loopback の合成 registry へ出し直す。他の宛先は記録して閉じた port へ向ける。時間切れは、応答を返さない合成 registry と、5 秒以上の timer を 300 ms 程度へ短くする preload で起こす（実長を待たない）。
- `tests/static.test.js`: 成果物の `child_process` の検査を「語の有無」から「読込みの形」（import・require・getBuiltinModule）へ直し、自己試験 1 件と、起動 0 件の動きの試験（http・refusals・npmjs の 3 file が `makeCliRecorders` を使い、記録 0 件を assert する事）との結び付けの件 1 件を足した。4 件から 6 件。旧 AUTH_KEY の例外は入れていない。`lib/proc` の読込みの禁止は維持。
- `tests/publish.test.js`: npm publish の節だけを固定仕様 14.1 の表に沿う HTTP の期待へ置き換えた（10 件）。未使用になった `spawnSync`・`http` の require を外した。他コマンドの件は変えていない。撤回した旧期待と理由は file の注記に書いた: 偽の npm の argv、「npm が PATH に無ければ終了 code 4」（葉が PATH の npm に依らなくなり、この失敗に届かなくなる。14.1 の表・12.11.5。`EXIT.ENV` の定義と manifest の宣言の試験は変えていない）、`pingSkipped` が true の件（13.6）、`publishConfig.registry` を npm に任せる件（ADR 0002 の D4）。
- 根拠の注記: scope 付き name の path の `%2f` は npm-package-arg の `lib/npa.js` の `setName`（`name.replace('/', '%2f')`）、dir の 4 file は npm-packlist v8.0.2 の README（どちらも Board の指示に書かれた出所。この担当は原文を読み直していない）。A-12 の実測は #111。

### 変更 file（`packages/commands/tests/`。commit `e32ea18`）

- 新規 `helpers/npm-preload.js`、新規 `npm-credential-use-npmjs.test.js`、変更 `static.test.js`、変更 `publish.test.js`。
- 製品（`src/`・`tools/`）・manifest・build・他コマンドの試験・#111 の枝は変えていない。
- commit 外: `packages/commands/node_modules/citty` の symlink（先は `repo/test-108/packages/commands/node_modules/citty`。`.gitignore` で無視される）。`publish.test.js` が `src/npm/main.ts` 経由で `citty` を読む為に、この worktree に置いた。消すと `publish.test.js` は読込みで落ちる。

### 確認できた事実（実行結果。node v24。葉は旧実装＝npm CLI を起こす形のまま）

| file | 件数 | 成功 | 失敗 |
|---|---|---|---|
| `static.test.js` | 6 | 5 | 1 |
| `npm-registry-fixture.test.js` | 5 | 5 | 0 |
| `npm-credential-use-http.test.js` | 16 | 0 | 16 |
| `npm-credential-use-refusals.test.js` | 63 | 5 | 58 |
| `npm-credential-use-npmjs.test.js` | 8 | 1 | 7 |
| `publish.test.js` | 29 | 20 | 9 |

- static の失敗 1 件は `src/npm/lib/npm.ts` の `lib/proc` の読込みと、`tools/npm/dist/cli.mjs`・`main.mjs` の `child_process` の読込み（旧実装の為）。
- npmjs の失敗 7 件と publish の失敗 9 件は assert の失敗で、中身は旧実装の動き（合成 registry への要求が 0 件、`pingSkipped` が true、PATH に npm が無いと終了 code 4 など）。読込みの失敗・例外は 0 件。npmjs の成功 1 件は preload の自己試験（製品を起こさない）。
- preload を手で起こした結果: npmjs の ping は 200、PUT は 201、他の宛先は ECONNREFUSED、600 秒の timer は 311 ms で返った。
- 製品の transport seam: この worktree の `src/npm/` には `node:https`・`node:http`・`fetch`・`process.env` の参照が無く、`src/npm/lib/npm.ts` は `lib/proc` を読むだけ。既存の正規の transport seam は見つからなかった。

### 実装 I/F への前提（Board・#111 への確認事項）

- npmjs の試験は、葉が `node:https`・`node:http` の request か get で送り、上限を `setTimeout`・`AbortSignal.timeout`・request か socket の `setTimeout` のどれかで持ち、子 process を分けるなら `NODE_OPTIONS` を消さない事を前提にする。`fetch`（undici）で送る実装では preload が要求を捕まえられず Red になる。

### 未実施・未確認

- Green は未評価（直接 HTTP の実装で新しい試験が通る事は確かめていない。固定 SHA の候補を待つ）。他担当の未 commit の写しでの試験はしていない。
- `packages/commands` の全試験と変異の試験は未実施。
- 5 秒以上の timer を短くする preload が、実装の他の timer（5 秒以上の正当な待ち）を壊さないかは、実装が無いので未確認。
- PR は完成と扱っていない。push していない。

### 次に再開する手順

1. `check_messages` で Board の返信を読む。
2. 固定 SHA の候補が出たら、その commit の製品 code で `cd repo/test-108-http/packages/commands && node --test tests/static.test.js tests/npm-registry-fixture.test.js tests/npm-credential-use-http.test.js tests/npm-credential-use-refusals.test.js tests/npm-credential-use-npmjs.test.js tests/publish.test.js` を実行し、Red の件を製品の差と試験の誤りに分ける。
3. 実装が `fetch` で送る場合は、preload の手段を Board と決め直す。
4. 結果をこの文書へ追記する。

### 第 9 版の追記（Board への結果報告の送信。上の節より新しい状態）

- Board（`bantou-board`、`l5xjc8hf`）へ、指示 `bb-sufx5q` の結果報告を `order: reply` で 1 回送った。送信の結果は `Message sent to bantou-board (l5xjc8hf) (delivery: pull)`。
- 報告の内容: 試験の commit `e32ea18`、引継ぎ第 9 版 `2243a58`、実施内容 4 点、6 file の件数と合否（上の表と同じ）、実装 I/F の前提（`node:https`・`node:http` の request か get、`NODE_OPTIONS` を消さない事。`fetch` では preload が捕まえられない）への判断の依頼、未実施・未確認。
- 送信の後の `check_messages` は `No new messages.`。Board の返信はまだ無い。
- 状態は変わらない: Green は未評価（固定 SHA の候補待ち）、PR は完成と扱っていない、push していない。
- 次に再開する手順は第 9 版の「次に再開する手順」のまま（1 の `check_messages` から）。

## 第 10 版（2026-12-31。Board の指示 `bb-tt6dea` への対応。最新の状態はこの節。上の節は古い状態）

対象: worktree `repo/test-108-http`、枝 `test/108-npm-use-http`（upstream は `origin/test/108-npm-use-http`）。試験の固定 SHA は `5fa43b1`（それより前は `e32ea18`）。この節の commit は docs だけ。

### Board の判断（`bb-tt6dea`。送り主は `sam-http` の中継）

- 固定仕様 H2 の直接 Node HTTP（`node:https`・`node:http`）に沿う試験を継続してよい。
- #111 の固定候補の実方式が違う場合は、製品の正常な実 HTTP を拒む試験にしない。
- 実ネットへ出さない fixture、固定 URL、外部 CLI 0 を維持する。
- timer の短縮は、合成 timeout の件の対象時間・要求に限定する。他の正当な timer を一律に短くしない。
- Green は、明示の試験 target で正規実装の固定 SHA に合成して初めて判定する。
- 先行で、差分の通常 push、Development の正式 link、`Closes #108` の draft PR を準備し、旧実装対照の Red を明記する。製品変更・本番は無し。

### 実施内容

- `bb-tt6dea` の受領を Board へ `order: reply` で 1 回返した（`Message sent to bantou-board (l5xjc8hf) (delivery: pull)`）。
- `tests/helpers/npm-preload.js`: timer の短縮を「5 秒以上を一律」から「`SB108_FAKE_TIMEOUT_TARGETS_MS` に並べた値とちょうど同じ長さの timer だけ」へ変えた。値が無ければ何も短くしない。
- `tests/npm-credential-use-npmjs.test.js`: 時間切れの件ごとに対象の長さを渡す（ping の件は 10 秒＝仕様 14.4.2、PUT の件は 9 分＝仕様 14.4.3 の【提案】の値）。preload の自己試験に、指定に無い長さ（540 秒）の timer が変わらない事と、timer の記録が指定した 600 秒の 1 件だけである事の assert を足した。
- commit `5fa43b1` を origin の `test/108-npm-use-http` へ通常 push した（新しい枝。force 無し）。
- draft PR #203 を作った（https://github.com/agent-hand/superbash/pull/203 。base `integration/80-12-3-npm-use`、本文の先頭に `Closes #108`、旧実装対照の Red の表と、Green は未判定である旨を本文に書いた）。
- 作成の直後は `closingIssuesReferences` が 0 件だったので、GraphQL の `addCloseIssueReferences` を 1 回実行した（`issueId` = `I_kwDOV2rQLs8AAAABuHKzXQ`、`pullRequestIds` = `PR_kwDOV2rQLs8AAAABbw92Lw`。実行の前に入力の型の項目 `clientMutationId`・`issueId`・`pullRequestIds` を読んだ）。応答は `{"data":{"addCloseIssueReferences":{"clientMutationId":null}}}`。取り消す時は `removeCloseIssueReferences`。

### 確認できた事実（実行結果。node v24。葉は旧実装＝npm CLI を起こす形のまま。試験の commit `5fa43b1`）

| file | 件数 | 成功 | 失敗 |
|---|---|---|---|
| `static.test.js` | 6 | 5 | 1 |
| `npm-registry-fixture.test.js` | 5 | 5 | 0 |
| `npm-credential-use-http.test.js` | 16 | 0 | 16 |
| `npm-credential-use-refusals.test.js` | 63 | 5 | 58 |
| `npm-credential-use-npmjs.test.js` | 8 | 1 | 7 |
| `publish.test.js` | 29 | 20 | 9 |

- 6 file の log に `MODULE_NOT_FOUND`・`SyntaxError`・`ReferenceError` は 0 件。
- npmjs の成功 1 件は preload の自己試験（製品を起こさない）。残り 7 件は assert の失敗で、message は「npmjs 宛ては ping と PUT の 2 件だけ: []」と「npm publish: pkg.tgz -> npm の設定の registry」など（旧実装の動き）。http・refusals の失敗は件ごとに切り分けていない。
- preload を入れた process で `fetch('https://example.invalid/-/ping')` を 1 回実行した結果は `ENOTFOUND` で、記録は `{"kind":"dns","hostname":"example.invalid"}`。確かめたのはこの予約名の 1 件だけで、`fetch` で npmjs 宛てに送る場合と IP の直書きの場合は確かめていない。
- PR #203 の読み戻し: OPEN、draft、base `integration/80-12-3-npm-use`、head `5fa43b1`、`mergeable: MERGEABLE`、`mergeStateStatus: CLEAN`、`closingIssuesReferences` は #108、files は 10。`gh pr checks 203` は `no checks reported`。Issue #108 は OPEN で、`closedByPullRequestsReferences` は #127・#163・#203。
- 保全（その時の origin）: `test/108-npm-use` は `6043a41`、`test/108-npm-use-adr-0001` は `ad5f675`、`feat/111-npm-use` は `c6797c4`、`integration/80-12-3-npm-use` は `2c309d0`。この担当はこれらを変えていない。

### 変更 file（commit `5fa43b1`。`packages/commands/tests/`）

- 変更 `helpers/npm-preload.js`、変更 `npm-credential-use-npmjs.test.js`。製品（`src/`・`tools/`）・manifest・build は変えていない。
- commit 外の `packages/commands/node_modules/citty` の symlink は第 9 版のまま。

### 未実施・未確認

- Green は未判定（正規実装の固定 SHA に合成していない。固定候補を待つ）。
- #111 の固定候補の実方式を読んでいない。方式が `fetch` の場合、npmjs の試験は preload が npmjs 宛てを出し直せず Red になる。その時は「製品の正常な実 HTTP を拒む試験にしない」為の直しが要る（未着手）。
- PUT の上限 9 分は仕様の【提案】の値。実装の値が違えば PUT の時間切れの件は Red になる。
- `packages/commands` の全試験と変異の試験は未実施。
- PR #203 は draft のまま。merge・Close・ready への変更はしていない。

### 次に再開する手順

1. `check_messages` で Board の返信を読む。
2. #111 の固定 SHA の候補が出たら、その製品 code へこの枝の試験を合成し、`cd packages/commands && node --test tests/static.test.js tests/npm-registry-fixture.test.js tests/npm-credential-use-http.test.js tests/npm-credential-use-refusals.test.js tests/npm-credential-use-npmjs.test.js tests/publish.test.js` を実行して、Red の件を製品の差と試験の誤りに分ける。
3. 実装の送り方（`node:https` か `fetch` か）と PUT の上限の値を読み、合わなければ preload と `PUT_LIMIT_MS` を直す。
4. 結果をこの文書と PR #203 の本文へ反映する。

### 第 10 版の追記（Board への結果報告の送信。上の節より新しい状態）

- Board（`bantou-board`、`l5xjc8hf`）へ、指示 `bb-tt6dea` の結果報告を `order: reply` で 1 回送った。送信の結果は `Message sent to bantou-board (l5xjc8hf) (delivery: pull)`。
- 報告に書いた事: timer 短縮の限定（試験の commit `5fa43b1`）、通常 push（報告の時の head は docs だけの commit `f191f48`）、draft PR #203 と Development の link の読み戻し、旧実装対照の Red の件数、未判定・未確認（第 10 版の「未実施・未確認」と同じ）、次に要る物（#111 の正規実装の固定 SHA と、明示の試験 target の指定）。
- この追記の commit は docs だけで、試験の固定 SHA は `5fa43b1` のまま。PR #203 の head は、この commit で 1 つ進む。
- Board の返信は、この追記の時点で読んでいない。再開の時は、最初に `check_messages` で返信を読み、第 10 版の「次に再開する手順」へ進む。

## 第 11 版（2026-12-31。Board の指示 `bb-rx2sam` への対応。最新の状態はこの節。上の節は古い状態）

対象: worktree `repo/test-108-http`、枝 `test/108-npm-use-http`。試験の固定 SHA は `5fa43b1` のまま。この節の commit は docs だけの local commit で、push していない（Board の指示で追加 push をしない為）。origin の枝は `fbdeb50` のまま。

### Board の判断（`bb-rx2sam`。送り主は `sam-http` の中継）

- PR #203 の `f191f48` の提出を確認した。
- 固定仕様の PUT 9 分は【提案】なので、未合意の値を終了条件にしない。9 分を固定必須にする assert が在れば保留し、実装の明示の有限時間制御を試験する方法を差分案として記録する。製品値を勝手に変えない。
- #111 の固定候補待ちなので、今は成果を保全し、未達を明示し、不要な旧実装の再試験・追加 push をせずに終了する。正式 link 済み。merge・Close 無し。製品候補の到着時に 1 回、合成検証する。

### 実施内容

- `bb-rx2sam` の受領を Board へ `order: reply` で 1 回返した（`Message sent to bantou-board (l5xjc8hf) (delivery: pull)`）。
- 9 分に触れる行を読み取りで確かめた（`grep`。試験は実行していない。file は変えていない）。

### 確認できた事実（読み取り。commit `fbdeb50` の `packages/commands/tests/`）

- `npm-credential-use-npmjs.test.js` の 245 行に `const PUT_LIMIT_MS = 540_000;` が在り、254 行の PUT の時間切れの件（`for` で private-registry と granular の 2 件）が `fakeTimeout: [PUT_LIMIT_MS]` として preload へ渡す。
- この 2 件に、540000 と比べる assert は無い。assert は、終了 code 1、`Date.now() - at < 15_000`、`ok: false`、`error` の接頭辞 `npm publish が失敗: `、ping 1 件、PUT 1 件、非露出。
- ただし preload（`helpers/npm-preload.js` の 116 行）は、長さが指定の値とちょうど同じ timer だけを短くする。実装の PUT の上限が 540000 ms で無ければ timer は短くならないので、この 2 件は 9 分を間接に Green の条件にしている。その時にどの assert で落ちるかは、実行していないので未確認。
- 同 file の 180・202 行の 540000 は preload の自己試験の「指定に無い長さは変わらない」の例で、製品の上限とは関係が無い。
- ping の 10 秒（244 行 `PING_LIMIT_MS`）は仕様 14.4.2 の値で、【提案】では無い。

### 保留

- PUT の時間切れの 2 件（private-registry・granular）は保留。9 分に依る限り、この 2 件の合否を #108 の終了条件にしない。試験 file は変えていない（`PUT_LIMIT_MS` も 2 件もそのまま残っている。skip にもしていない）。

### 差分案（未実装・未実行。書いただけ。製品値は変えない）

実装の「明示の有限の時間制御」を、値を決めずに試験する案。

1. preload の短縮の対象を、長さの一致では無く要求で限定する。npmjs 宛ての method PUT の要求に付く timer だけを短くする: request の `options.timeout`、`req.setTimeout`、その socket の `setTimeout`、`options.signal` が `AbortSignal.timeout` で作られた物。env は例えば `SB108_FAKE_TIMEOUT_REQUEST=PUT`。
2. 実装が上限を global の `setTimeout` で持つ場合は、preload から要求と結び付けられない。その時は、固定候補の製品 code から上限の値を読み、その値を `SB108_FAKE_TIMEOUT_TARGETS_MS` へ渡す（今の仕組みのまま）。値は「短くする対象の指定」にだけ使い、期待にはしない。
3. assert は値を見ない。今の assert（有限の時間で失敗として返る・PUT 1 件・再試行なし・非露出）に、「短くした timer の記録が 1 件以上在る」（実装が PUT に明示の有限の上限を持つ事）を足す。
4. `PUT_LIMIT_MS` の定数と、9 分に触れる注記を外す。

- どちらの形にするかは、#111 の固定候補の送り方と上限の持ち方を読んでから決める（未読）。1 の `AbortSignal.timeout` と要求の結び付けが preload で出来るかは確かめていない。

### 未実施・未確認（未達）

- Green は未判定（正規実装の固定 SHA に合成していない）。
- 上の差分案は未実装。PUT の時間切れの 2 件は保留のまま。
- 第 10 版の「未実施・未確認」の他の項目（#111 の実方式が未読、`fetch` の場合の直し、全試験・変異の試験）は変わっていない。
- この節の commit は push していない。PR #203 の本文の「PUT の上限 9 分」の記述も変えていない。
- 最後の push（`fbdeb50`）の後に読んだ PR #203 の head は `f191f48` だった。`fbdeb50` への反映は読み直していない。
- Board への結果報告は、この節の commit の後に送る。送信の結果はこの節に書いていない。

### 次に再開する手順

1. `check_messages` で Board の返信を読む。
2. #111 の固定 SHA の候補と試験 target の指定が届いたら、製品 code の送り方（`node:https` か `fetch` か）と PUT の上限の持ち方を読み、上の差分案の 1 か 2 を選んで試験を直す。
3. その製品 code へ合成して、`cd packages/commands && node --test tests/static.test.js tests/npm-registry-fixture.test.js tests/npm-credential-use-http.test.js tests/npm-credential-use-refusals.test.js tests/npm-credential-use-npmjs.test.js tests/publish.test.js` を 1 回実行し、Red の件を製品の差と試験の誤りに分ける。
4. この節の local commit を含めて push し、結果をこの文書と PR #203 の本文へ反映する。

### 第 11 版の追記（Board への結果報告の送信。上の節より新しい状態）

- Board（`bantou-board`、`l5xjc8hf`）へ、指示 `bb-rx2sam` の結果報告を `order: reply` で 1 回送った。送信の結果は `Message sent to bantou-board (l5xjc8hf) (delivery: pull)`。
- 報告に書いた事: 9 分の assert の有無（読み取りの結果）、PUT の時間切れの 2 件の保留、差分案（未実装・未実行）、保全（試験の固定 SHA `5fa43b1`、origin は `fbdeb50`、第 11 版は local commit `e059419` で push していない）、未達（第 11 版の「未実施・未確認」と同じ）、ここで作業を終了する事。
- この追記も docs だけの local commit で、push していない。枝は origin より 2 つ先になる。
- Board の返信は、この追記の時点で読んでいない。再開の時は、最初に `check_messages` で返信を読み、第 11 版の「次に再開する手順」へ進む。

## 第 12 版（2026-12-31。Board の指示 `bb-w14fhn` への対応。最新の状態はこの節。上の節は古い状態）

対象: worktree `repo/test-108-http`、枝 `test/108-npm-use-http`。試験の SHA は `6b29134`（その前は `d43c897`）。origin の枝は `fbdeb50` のままで、それより後の local commit は push していない。
検証用: worktree `repo/verify-108-on-111`、枝 `verify/108-on-111`。HEAD は製品 `46e445b30604517f4b353ab6dc3a0066221a4537`、そこへ試験 `d43c897` を合成した状態（MERGE_HEAD が在り、commit していない）で、`tests/static.test.js` だけ `6b29134` の版へ置き換えた。未追跡の `packages/commands/node_modules` が在る。

### 実施内容

- `bb-w14fhn` を受領し、Board へ受領を返した。
- commit `d43c897`: PUT の上限の固定の指定（9 分）を外し、実製品の値を timer 短縮の対象指定だけに使う形にした。`static.test.js` は `NPMJS_REGISTRY` の固定値の 1 行だけを名指しで許す（旧 AUTH_KEY の例外は入れていない）。
- commit `6b29134`: `static.test.js` の「.npmrc を指す文字列」の検査から、束ねた npm-packlist の除外 pattern の行（`"**/.npmrc"`・`".npmrc"`）と、葉 publish の meta の説明文だけを名指しで外し、自己試験 1 件を足した（6 件から 7 件）。実製品との合成で当たったのはこの 2 種だけで、製品が `.npmrc` を読み書きする code では無かった。
- 製品 `46e445b` と試験を合成し、6 対象 file を実行した。

### 確認できた事実（実行結果。node v24。製品 `46e445b` + 試験 `6b29134`。試験 8 file は `6b29134` と差分 0、製品の `src`・`tools`・`.manifest`・`package.json` は `46e445b` と差分 0）

| file | 件数 | 成功 | 失敗 |
|---|---|---|---|
| `static.test.js` | 7 | 7 | 0 |
| `npm-registry-fixture.test.js` | 5 | 5 | 0 |
| `npm-credential-use-http.test.js` | 16 | 15 | 1 |
| `npm-credential-use-refusals.test.js` | 63 | 62 | 1 |
| `npm-credential-use-npmjs.test.js` | 8 | 8 | 0 |
| `publish.test.js` | 29 | 29 | 0 |

- 計 128 件、成功 126、失敗 2。読込みの失敗・例外は 0 件。
- 旧実装の worktree（`repo/test-108-http`）での `static.test.js` は 7 件中 1 件失敗のままで、旧実装は今も落ちる。

### 残る失敗 2 件（試験は変えていない）

- K-50（`npm-credential-use-http.test.js`）: name `../escape` で `GET /a/b/-/ping` が 1 件出た（期待は HTTP 0 件）。固定仕様（`spec-106-publish-http` の `2f3722f`）の 1137 行は K-50 を HTTP 0 件とし、14.3 は URL の検査（8）を ping（9）より先に置く。製品 `46e445b` は name を繋ぐ `resolveDestination` を `putPackage` の中（`http.ts` 241 行）で呼び、`npm.ts` では ping の後になる。製品の差と判断した。
- K-08（`npm-credential-use-refusals.test.js`）: 64 KiB を超える stdin で終了 code 1（期待は `EXIT.USAGE`＝2）。固定仕様の 186・272・308 行は `EXIT.USAGE`、製品は `too_large` を終了 code 1 で断る。一方で 14.3 の 2 段は stdin の受取りの失敗を「終了 code 1」と書いていて、仕様の中で食い違う。どちらを正とするかは Board・Sam の判断が要る（未確定）。

### 未実施・未確認

- `packages/commands` の全試験と変異の試験は未実施。
- 検証 worktree の合成は commit していない。push していない（origin は `fbdeb50`）。PR #203 は draft のままで、完成と扱っていない。
- K-08 の正しい終了 code は未確定。

### 次に再開する手順

1. `check_messages` で Board の返信を読む（K-50・K-08 の判断、push の可否）。
2. 製品の新しい固定 SHA が出たら、`repo/verify-108-on-111` を作り直すか製品側を更新し、`cd packages/commands && for f in static npm-registry-fixture npm-credential-use-http npm-credential-use-refusals npm-credential-use-npmjs publish; do node --test tests/$f.test.js; done` を実行する。
3. K-08 が終了 code 1 と決まった時だけ、`npm-credential-use-refusals.test.js` の 218 行の期待を直す。
4. 結果をこの文書へ追記する。

### 第 12 版の追記 1（push。上の節より新しい状態）

- Board の指示 `bb-w14fhn`（独立試験の修正と通常 push は PR #203 に限る）に沿って、枝 `test/108-npm-use-http` を通常 push した（force 無し）。remote は `fbdeb50` から `f705f3d` へ進んだ（ls-remote で一致を確認）。試験の SHA は `6b29134` のまま。
- この追記の commit も同じ枝へ push する。push 後の PR #203 の head は、この追記の commit になる（試験 file は `6b29134` と同じ）。
- 上の「未実施・未確認」の「push していない（origin は `fbdeb50`）」は古い状態。検証 worktree の合成を commit していない事、PR #203 が draft のままである事、merge・Close をしていない事は変わらない。
- Board への結果報告（固定 SHA・件数・失敗位置、K-50 と K-08 の判断の依頼）は、この追記の時点では未送信。次の手順は、結果報告を 1 回送り、`check_messages` で返信を読む事。

### 第 12 版の追記 2（Board への結果報告の送信。上の節より新しい状態）

- Board へ `bb-w14fhn` の結果報告を `order: reply` で 1 回送った（送信の道具の結果は `Message sent to bantou-board`）。中身は、固定 SHA（製品 `46e445b`、試験 `6b29134`、報告の時点の PR #203 の head `b3705dc`）、6 対象 file の件数（128 件、成功 126、失敗 2）、失敗位置（K-50・K-08）、判断の依頼（K-08 の正しい終了 code、K-50 を #111 側の修正とするか）、未実施の項目。
- 送信の直後の `check_messages` は `No new messages`。Board の返信はまだ無い。
- 追記 1 の「結果報告は未送信」は古い状態。この追記の commit も同じ枝へ通常 push する（試験 file は `6b29134` のまま）。
- 変わらない事: K-50・K-08 の 2 件は失敗のままで、試験は変えていない。K-08 の正しい終了 code は未確定。`packages/commands` の全試験と変異の試験は未実施。検証 worktree `repo/verify-108-on-111` の合成は commit していない。PR #203 は draft のままで、merge・Close はしていない。
- 次に再開する手順: `check_messages` で Board の返信を読み、第 12 版の「次に再開する手順」の 2 以降へ進む。
