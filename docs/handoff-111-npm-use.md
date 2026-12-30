# #111 npm 登録済み資格情報の利用（実装） 引継ぎ

- 対象: Issue [#111](https://github.com/agent-hand/superbash/issues/111)「[SB-NPM-USE] npm既存publishに登録済み資格情報の利用処理を実装する」
- repository: `agent-hand/superbash`
- branch: `feat/111-npm-use`（base `develop`、起点 `0ab2d5d92ca344707c5a59c65c941515d960fe63`）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/impl-111`
- 仕様: #106 の PR #120 の `ce48f5e` の `docs/specs/npm-credential-use.md`（部分承認の範囲）と #89 の既決。`develop` にはまだ無い
- 期待値の試験: #108 の PR #127、固定 SHA `fad1f8366ba974f92a8a5d3c0b10c3431d51c8bb`（worktree `repo/test-108`。この作業では変えていない）
- 指示: Board の instruction `bb-rrrhrp`（再割当。前の担当 `gbfvsgpu` の未 commit の 5 件を引き継いだ）

新しい状態を上に足す。古い節は経緯として残す。

## 2026-12-31 時点の状態（実装の commit の時点。push・PR は下の「追記」）

### 実施した内容

- 前の担当の未 commit の変更（`credential.ts` の新規、`npm.ts`・`static.test.js`・dist の 2 件）を読み、そのまま引き継いだ。
- 足した物（この担当）:
  - `credential.ts` の `readCredentialInput`: stdin が pipe・socket・file の時だけ読む。`/dev/null`・端末の時は `undefined` を返す。
  - `npm.ts` の `publishPackage`: 呼ぶ側が `ctx.credentialInput` を渡していなければ `readCredentialInput()` で読む。前の担当の変更では、CLI から `ctx.credentialInput` へ繋ぐ所が無かった。
  - npm の起動の dir を現行と同じ package の dir（tarball はその dir）に戻し、隔離は `--prefix <一時の dir>` で行う形に変えた（前の担当の形は、npm を一時の dir で起動）。
- dist（`tools/npm/dist/cli.mjs`・`main.mjs`）は `npm run build` の直接の生成物。

### 確認できた事実（実行の結果）

- `packages/commands` の全体（#108 の試験 file を入れない状態）: 137 件中、成功 136 件・失敗 0 件・skip 1 件。
- #108 の試験（`fad1f83` の `tests/npm-credential-use.test.js` を一時に写して実行し、実行の後に消した）: 11 件中、成功 10 件・失敗 1 件。
  - 失敗の 1 件は「stdin の資格情報が無い・不正な時は、host の認証へ fallback せず、npm publish を起動しない（K-07・K-10）」。最初の case「stdin が無い」で、成功の終了 code を返して止まる。
  - その case の 1 行だけを外した写しでは 11 件とも成功（空・不正の case は通る）。これは固定 SHA の試験の結果では無い。
- npm の設定の優先の順（npm 11.13.0、`@npmcli/config` 10.8.1。合成の値、network なし、`npm config get`／`config ls`）:
  - cwd が package の dir かその子の時、project の `.npmrc` が `--userconfig` の値を上書きした（`overridden by project`）。
  - cwd が package の外の時、または `--prefix` を一時の dir に向けた時は、`--userconfig` の値が使われた。source では `loadLocalPrefix` が cli の `prefix` で先に return する。
  - 親の dir だけにある `.npmrc` は読まれなかった。
- `npm publish <絶対 path> --dry-run --prefix <一時の dir>`（registry は閉じた localhost の port、秘密なし）: dir でも tarball でも終了 code 0。project の `.npmrc` の `ignore-scripts=true` は効かなかった（`prepublishOnly` が走った）。一時の dir に file は足されなかった。

### 変更ファイル

- `packages/commands/src/npm/lib/credential.ts`（新規）
- `packages/commands/src/npm/lib/npm.ts`
- `packages/commands/tests/static.test.js`（承認済みの名指しの例外: 固定値の 2 行と、その dist の行だけ）
- `packages/commands/tools/npm/dist/cli.mjs`・`main.mjs`
- `docs/handoff-111-npm-use.md`（この文書。新規）

### 未決（Sam の判断が要る）

1. stdin が無い時の動き。仕様の中で期待が割れている。
   - 断る側: 3.9 の表（「stdin が無い」は `credential_invalid`、npm を起動しない）と K-10（「無い stdin: 起動しない」）。#108 の試験はこちら。
   - 保つ側: 3.7 の U-1 の残り（「決まるまで、#111 は既存の経路を消す・止める変更を入れない」）と 6.2 の末尾（`publish.test.js` の期待を変えない）。既存の npm の試験は stdin を渡さずに成功を期待する。
   - 今の実装は保つ側（stdin が `/dev/null`・端末なら現行の動き）。断る側へ寄せるなら `readCredentialInput` が `undefined` の時に `credential_invalid` で断るように変え、`publish.test.js` の npm の試験の期待も変える事になる。
2. PR #120 の head は、この時点で `1ea2e364ff74f7fd0b4f2faa86dd2c0aec798af2`。指示の固定は `ce48f5e`。実装は `ce48f5e` の仕様に合わせた。新しい head との差は読んでいない。

### 未実施・未検証

- 実の npm publish、実の秘密、実の registry、Actions（指示で行わない）。
- npm 11.13.0 以外の版での `--prefix` の隔離。
- sandbox の中（Rust の Server から stdin を渡す経路）での実行。Rust の側は `exec.rs` の `run_scoped_stdin`（stdin が無ければ `Stdio::null()`）を grep で見ただけ。
- stdin が開いたままの空の pipe の時（親が pipe を閉じない時）: `readCredentialInput` は EOF まで待つ。既存の試験は stdin を `ignore` で起動するので当たらない。実際の呼び方では確かめていない。
- この branch には、stdin の繋ぎと `--prefix` を確かめる専用の試験を足していない（確かめは #108 の試験の一時の写しと、上の合成の実行による）。
- `targetBinding` の宣言の付与、対象を指す実行引数（U-2）、他の registry の経路の扱い（U-1 の残り）、2FA、refresh は入れていない（独自に決めない範囲）。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/impl-111/packages/commands && npm ci && npm run build && node --test`
2. #108 の試験: `git show fad1f83:packages/commands/tests/npm-credential-use.test.js > tests/npm-credential-use.test.js && node --test tests/npm-credential-use.test.js; rm tests/npm-credential-use.test.js`（10 件成功・1 件失敗が今の状態）
3. 上の未決 1 が決まったら、`credential.ts` の `readCredentialInput` と `npm.ts` の `publishPackage` を合わせる。

### 追記

- 2026-12-31: 実装の commit `22ee95cb5325ede4727f2546d20dd52a3f267431` を `origin/feat/111-npm-use` へ push した（`git ls-remote` で同じ SHA を確かめた）。
- 2026-12-31: PR [#133](https://github.com/agent-hand/superbash/pull/133) を作成した（base `develop`、head `feat/111-npm-use`、作成の時点で OPEN、本文は `Refs #111`）。merge はしていない。review・CI の結果は見ていない。
- この追記は、その後の文書だけの commit で足した（PR #133 の head はこの commit に進む）。
- 2026-12-31: PR #133 の head が `8647a6591fc223f95bf41b92e32348ce7ed38bf3` の時点で、Sam（`sam`）と Board（`bantou-board`、instruction `bb-rrrhrp` への reply）へ、上の未決 1・2 の判断の依頼を agent-messenger で送った（どちらも送信は成功）。返事はまだ届いていない。この行は、その後の文書だけの commit で足した。
- 次の手: 未決 1（stdin が無い時の動き）の判断を待つ。判断が届くまで、実装は「保つ側」のまま変えない。
