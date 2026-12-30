# 引継ぎ: 資格情報の核（#43）

- 親 Issue: https://github.com/agent-hand/superbash/issues/43
- branch: `feature/sb-credentials`（worktree `.scratch/sb-release/wt43`。2026-12-28T10:59Z の時点で `3ee9202` まで push 済み、draft PR #78。最新の状態は末尾の節）
- 契約の草案: `.scratch/sb-release/c43/contract-review-draft.md`（repo の外。15 節が scope の決め方）

## 2026-12-28T10:40Z の状態

### 実施内容

- `packages/commands/src/lib/credentials.ts` を足した。`CredentialCore`（status・register・resolve・redact）、`ProjectScopeResolver`、`UnboundScopeResolver`、`FixtureScopeResolver`、`CredentialError`。
- scope は、利用側が HTTP 接続設定の追加 header `X-Superbash-Project` で指定する project 名から決める（サムの 2026-12-28T10:33Z の指示）。header が無ければ `scope_unbound`、値が型に合わない・空・複数なら `scope_invalid` で拒否し、他の scope へ fallback しない。
- 保存先は `<root>/<sha256("project:<名前>") の hex の先頭 32 文字>/<command>`。project 名を path に使わない。
- `packages/commands/src/lib/credentials.test.ts` を足した（合成の provider と合成の token だけを使う fixture の test）。

### 確認できた事実

- `packages/commands` で `npm ci --ignore-scripts` の後、`node --test` は tests 132・pass 131・fail 0・skipped 1。`node scripts/build.mjs` は終了 0 で、build の後の差分は足した 2 file だけ。
- `npm ci` の前は `citty` が無く、`argv`・`citty`・`publish` の 3 test と build が失敗した（worktree に依存が入っていなかった）。
- 現行の `packages/superbash/src/mcp/http.rs` に、利用側の追加 header を読む code は grep した範囲に無い。

### 未実装・未検証（完了ではない）

- Rust 側の配線（header を読み、値を command の process へ渡す）は未実装。このため実 HTTP 接続からは資格情報の核を使えない。
- `CredentialCore` の既定の resolver は `UnboundScopeResolver`（全て拒否）のまま。どの command からも核を呼んでいない。
- header 名 `X-Superbash-Project` と値の型（`^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$`）は実装者の案で、サムの確認を得ていない。以前の合意の原文は見つかっていない。
- 秘密の入力経路、実登録、実鍵、実 OAuth 登録、実公開は扱っていない（別の gate）。
- `npm test`・`npm pack --dry-run`・Rust の test はこの変更では実行していない。

### 次に再開する手順

1. サムに header 名と値の型の確認を取る（草案 15.6 の 1）。
2. Rust 側の配線の形を決める（草案 15.6 の 2）。`mcp/http.rs` で header を読み、`mcp/exec.rs` の command 起動へ渡す経路を設計する。
3. `cd packages/commands && npm ci --ignore-scripts && node --test && node scripts/build.mjs` で現状を再確認してから続ける。
4. push と PR は、サムの指示を受けてから行う。

## 2026-12-28T10:41Z の追記（報告の送付と返答待ち）

- 上の内容を local commit `6965775`（`feature/sb-credentials`、origin より先、push なし）にした。
- agent-messenger の `sam-http` 宛の報告は届かなかった（peer の一覧に `sam-http` が無い）。同じ報告を `sam`（ID wlkcok91）宛に pull で送り、送信は成功した。開封と返答は未確認。
- 返答待ちの確認: (1) header 名 `X-Superbash-Project` と値の型、(2) push と PR の可否、(3) Rust 側の配線の設計に進んでよいか。
- 再開の時は、まず `check_messages` で `sam`・`sam-http` の返答を読む。返答が無ければ push・PR はしない。

## 2026-12-28T11:00Z の状態（最新。上の 2 節は古い状態）

上の節の「push はしていない」「Rust 側の配線は未実装」「返答待ち」は、この節で置き換わった。

### サムの返答（2026-12-28T10:46Z、`sam` ID wlkcok91）

- header 名 `X-Superbash-Project` と、値の型（1〜64 文字、先頭は英数字、以降は英数字と `.` `_` `-`、大文字小文字を区別）を最小の契約として採用。
- #43 限定の fixture の commit `6965775` は draft PR と通常 push が可。
- Rust の HTTP 配線は設計から隔離 fixture まで着手可。条件: request 単位の scope、Runner の共有と資格情報を使わない実行を壊さない、header が無い時に他の scope へ fallback しない、server 側で検証し安全な scope だけを対象の process へ渡す。
- 秘密の実入力、本番、実 OAuth はまだ不可。

### 実施内容

- draft PR #78（https://github.com/agent-hand/superbash/pull/78 、base `main`、head `feature/sb-credentials`）を作った。
- commit `3ee9202`（push 済み）で Rust 側の配線を足した。
  - `packages/superbash/src/mcp/exec.rs`: `ProjectScope`（`Missing`・`Invalid`・`Valid(String)`）と `from_header_values`。`Runner::command` が scope を受け、`Valid` の時だけ env `SUPERBASH_PROJECT` を tool の process へ渡す。それ以外の時は同じ名前の env を `env_remove` する。状態は env `SUPERBASH_PROJECT_STATE`（`valid`・`missing`・`invalid`）で渡す。`run`・`start_background` は引数を変えず（scope は `Missing`）、`run_scoped`・`start_background_scoped` を足した。
  - `packages/superbash/src/mcp/server.rs`: `call_tool` が request ごとに `Parts` の header `x-superbash-project` を全部読み、`ProjectScope` を決めて `call` へ渡す。session には覚えない。HTTP の request で無い時は `Missing`。
  - test を足した: `tests/project_scope.rs`（4 件）、`tests/exec_project_env.rs`（1 件）、`tests/connection.rs` の `project_header_reaches_the_tool_per_request`（1 件）。

### 確認できた事実（HEAD `3ee9202`、2026-12-28T10:59Z）

- `packages/superbash` で `cargo fmt --check` は終了 0。`cargo test` は終了 0、`test result` の合計は passed 159・failed 0・ignored 0。
- 足した test（`project_scope` 4 件、`project_scope_reaches_the_tool_process_env`、`project_header_reaches_the_tool_per_request`）は ok。
- PR #78 の head は `3ee9202`、draft、OPEN。checks の報告は無い（repo の Actions は無効）。

### 未実装・未検証（完了ではない）

- commands 側（`packages/commands`）に env `SUPERBASH_PROJECT`・`SUPERBASH_PROJECT_STATE` を読む code は無い。`ConnectionContext.projectHeader` を env から組む所が未実装で、HTTP の header から `CredentialCore` までは繋がっていない。
- `CredentialCore` の既定の resolver は `UnboundScopeResolver`（全て拒否）のまま。どの command からも核を呼んでいない。
- wrapper（`packages/superbash/wrapper/run.js`）は 2 つの env をそのまま tool へ継ぐ前提で、wrapper の変更と wrapper 単体の test はしていない。
- sandbox を使う実行で 2 つの env が tool まで届くかは確かめていない。
- `packages/commands` の `node --test`・build は `3ee9202` では取り直していない（10:40Z の結果は `6965775` の内容に対する物。`3ee9202` は `packages/commands` を変えていない）。`npm test`・`npm pack --dry-run` は未実行。
- 契約の草案（`.scratch/sb-release/c43/contract-review-draft.md`、repo の外）へ env の名前を反映していない。review も受けていない。
- 秘密の入力経路、実登録、実鍵、実 OAuth 登録、実公開は扱っていない（サムの指示でまだ不可）。

### 次に再開する手順

1. `check_messages` でサムの返答を読む。
2. `cd .scratch/sb-release/wt43 && git status --short && git log --oneline origin/main..HEAD` で状態を確かめる。
3. `cd packages/superbash && cargo fmt --check && cargo test` で現状を再確認する。
4. commands 側で env `SUPERBASH_PROJECT_STATE`・`SUPERBASH_PROJECT` から `ConnectionContext.projectHeader` を組む所を足す（`missing` は空、`invalid` は `scope_invalid` になる形、`valid` は値 1 つ）。合成の provider だけの fixture の test を足す。
5. sandbox を使う実行で env が届くかを test で確かめる。
6. 契約の草案 15 章へ env の名前と 3 状態を書き、サムへ報告する。draft の解除と merge はサムの指示を受けてから行う。

## 2026-12-28T11:01Z の追記（報告の送付と返答待ち。最新）

- 上の 11:00Z の節を引継ぎの commit として push した。その直後、`git ls-remote` の branch の先頭と `gh pr view 78` の head が local の HEAD と一致した（draft、OPEN、commits 5）。
- agent-messenger の `sam`（ID wlkcok91）宛に、到達点・未実装・確認したい点を pull で送り、送信は成功した。開封と返答は未確認。
- 返答待ちの確認: (1) env の名前 `SUPERBASH_PROJECT`・`SUPERBASH_PROJECT_STATE` でよいか、(2) commands 側で env から `ConnectionContext.projectHeader` を組む所（合成の provider だけの fixture の test まで）へ進んでよいか。
- 上の「次に再開する手順」の 4 以降は、(1)(2) の返答を読んでから始める。env の名前が変わる時は `packages/superbash/src/mcp/exec.rs` の `PROJECT_ENV`・`PROJECT_STATE_ENV` と、test 3 file（`tests/project_scope.rs`・`tests/exec_project_env.rs`・`tests/connection.rs`）を合わせて直す。

## 2026-12-28T11:10Z の追記（commands 側の接合と sandbox 下の test。最新）

対象: worktree `.scratch/sb-release/wt43`、branch `feature/sb-credentials`、draft PR #78。上の 11:01Z の節は古い状態（返答待ち）で、この節が最新。

### 実施内容

- agent-messenger の `sam` から返答を受け、env の名前 `SUPERBASH_PROJECT`・`SUPERBASH_PROJECT_STATE` の採用と、commands 側の接合へ進むことの GO を得た。
- `aaf59f5`: `packages/commands/src/lib/credentials.ts` に `connectionFromEnv(env, id)` を足した。server が渡す 2 つの env から `ConnectionContext` を組む。test は `packages/commands/src/lib/credentials.test.ts`（合成の provider だけ）。
- `5fb0860`: `packages/superbash/tests/sandbox.rs` に、実際の sandbox の prefix の下でも project の env が tool の process に届くことの test を足した。

### 確認できた事実

- push 済み。`gh pr view 78` は head `5fb0860`、draft、OPEN、commits 8。
- `packages/superbash` で `cargo fmt --check` は終了 0、`cargo test` は合計 passed 160・failed 0・ignored 0（2026-12-28T11:09Z に取り直した）。
- `packages/commands` で `npm test`（`node --test`）は終了 0。集計: tests 134 pass 133 fail 0 skipped 1 （この追記の直前に取り直した）。
- `connectionFromEnv` を参照しているのは `credentials.ts` と `credentials.test.ts` だけ（`git grep` の結果）。実際の command からはまだ呼んでいない。

### 未実装・未検証

- 実際の command が `connectionFromEnv` で接続の文脈を組み、資格情報の核を使う所は未実装。
- 合成でない provider を使った確認は未実施。
- 実際の MCP client が header `X-Superbash-Project` を付けた時の端から端までの確認は未実施（test は生の POST と `Runner` の直呼びまで）。
- draft の解除と merge は指示待ちで、行っていない。

### 次に再開する手順

1. `cd .scratch/sb-release/wt43` で `git status --short` が空、`git rev-parse --short HEAD` が remote の branch の先頭と同じことを確かめる。
2. agent-messenger の `check_messages` で `sam` の指示を読む。どの command から接合するかの指示が無ければ `sam` に確認する。
3. 指示を受けた command で `connectionFromEnv()` を呼ぶ所を実装し、`packages/commands` で `npm test`、`packages/superbash` で `cargo test` を通す。
4. 作業を止める時はこの文書へ追記してから commit・push する。

## 2026-12-28T11:11Z の追記（接合先の候補の調査。返答待ち。最新）

対象: worktree `.scratch/sb-release/wt43`、branch `feature/sb-credentials`、draft PR #78。code の変更は無い（調査のみ）。直前の節の到達点はそのまま有効。

### 実施内容

- `sam` へ到達点と質問（最初に接合する command、draft の扱い）を agent-messenger で送った。この追記の時点で返答は届いていない。
- `packages/commands/src` の各 command が資格情報をどう扱うかを `git grep` で調べた（読み取りだけ）。

### 確認できた事実

- command は `gitea`・`github`・`macbuild`・`npm` の 4 つ。
- token を自分で取り出しているのは `gitea` だけ（`src/gitea/lib/gitea.ts` の `fetchToken` が `git credential fill` で取り、`ctx.addSecret` で redactor に登録する）。
- `github` は host の gh の認証を、`npm` は host の npm の設定をそのまま使う（どちらも token を読まないと comment にある）。
- `macbuild` は config が指す env の名前で値を受ける（`src/macbuild/lib/tauri.ts`、`release.ts`）。
- `connectionFromEnv` と `CredentialCore` を呼んでいる command は無い（参照は `lib/credentials.ts` と `lib/credentials.test.ts` だけ）。

### 未実装・未検証

- 直前の節の「未実装・未検証」から変化なし。接合の実装には着手していない。
- `gitea` を最初の接合先にする案は候補であって、`sam` の承認は得ていない。

### 次に再開する手順

1. agent-messenger の `check_messages` で `sam` の返答を読む。
2. 接合先の指示があればその command で、無ければ `gitea` を候補として `sam` に確認してから、`connectionFromEnv()` で接続の文脈を組む所を実装する。
3. `packages/commands` で `npm test`、`packages/superbash` で `cargo test` を通し、この文書へ追記してから commit・push する。

## 2026-12-28T11:15Z の追記（実際の MCP client からの test。返答待ち。最新）

対象: worktree `.scratch/sb-release/wt43`、branch `feature/sb-credentials`、draft PR #78。上の 11:11Z の節までは古い状態で、この節が最新。

### 実施内容

- `6eabdde`: `packages/superbash/tests/connection.rs` に `project_header_from_a_real_mcp_client_reaches_the_tool` を足した。rmcp の client が `custom_headers` で `x-superbash-project` を付け、`tools/call` の結果に tool の process の env が出ることを見る（値あり・header 無し・不正な値 `a/b` の 3 通り）。
- このために dev-dependencies へ `http = "1.5.0"` を足した（`packages/superbash/Cargo.toml`、`Cargo.lock` は 1 行追加）。

### 確認できた事実

- `cargo test --test connection` は 8 件成功・失敗 0。
- `packages/superbash` で `cargo fmt --check` は終了 0、`cargo test` は合計 passed 161・failed 0・ignored 0（commit の直前に取り直した）。
- push 済み。local の HEAD と remote の branch の先頭はどちらも `6eabdde`。
- この追記の直前の `gh pr view 78`: head 6eabdde、draft=true、OPEN、commits 11。push の直後は head が `8644b5a` のままだった。
- `packages/commands` はこの節では変えておらず、`npm test` も取り直していない（最後の結果は 11:10Z の節）。

### 未実装・未検証

- 実際の command が `connectionFromEnv` を呼ぶ所は未実装。最初に接合する command は `sam` に確認中で、返答はまだ無い。
- 合成でない provider を使った確認は未実施。
- Linux の bwrap の下での env の確認は未実施（sandbox の test を走らせたのは macOS だけ）。
- rmcp 以外の MCP client での確認は未実施。
- draft の解除と merge は指示待ちで、行っていない。

### 次に再開する手順

1. `cd .scratch/sb-release/wt43` で `git status --short` が空、`git rev-parse --short HEAD` が remote の branch の先頭と同じことを確かめる。
2. agent-messenger の `check_messages` で `sam` の返答（接合する command、draft の扱い）を読む。
3. 指示を受けた command で `connectionFromEnv()` を呼ぶ所を実装し、`packages/commands` で `npm test`、`packages/superbash` で `cargo test` を通す。
4. 作業を止める時はこの文書へ追記してから commit・push する。

## 2026-12-28T11:28Z の追記（Gitea の fetchToken への接合。未 commit。最新）

上の各節は古い状態。worktree `.scratch/sb-release/wt43`、branch `feature/sb-credentials`、HEAD `992db88`（この節の変更は未 commit・未 push）。

### 実施内容

- `packages/commands/src/gitea/lib/credential.ts` を新規追加。gitea の資格情報 provider（接続先の protocol と host ごとに scope × command の directory へ token を保存）、`registerProjectToken`、`projectToken`。
- `packages/commands/src/gitea/lib/gitea.ts` の `fetchToken` を変更。`SUPERBASH_PROJECT_STATE` が env にある時は project scope に登録した token だけを使い、未登録・`missing`・`invalid`・型に合わない project 名は `EnvError`（終了 code 4）で拒否する。`git credential fill` へは fallback しない。env が無い時は従来どおり `git credential fill`。
- `packages/commands/tests/publish.test.js` に test を 1 件追加（合成の token と fake の Gitea・fake の git credential を使用）。
- `npm run build` で `packages/commands/tools/gitea/dist/cli.mjs`・`main.mjs` を作り直した（追跡対象の file で、差分が出ている）。

### 確認できた事実

- `packages/commands` で `node --test`: 135 件中 134 件通過、失敗 0、skip 1（`upload/release: darwin 以外では終了 4…`。今回の変更と無関係）。
- 追加した test で確認した内容: 未登録は `not_registered`、state `missing` は `scope_unbound`、state `invalid` と型に合わない project 名は `scope_invalid` で終了 code 4。拒否時は API の要求 0 件、fake の git credential の呼び出し記録なし。`proj-a` に登録すると `proj-a` では登録した token で API に届き、`proj-b` は `not_registered`。
- test は `tools/gitea/dist/cli.mjs` を起動する。source を変えた後は build し直さないと古い挙動のまま走る（build 前は 1 件失敗した）。
- Rust 側（`packages/superbash/src/mcp/exec.rs`）が定義する env は `SUPERBASH_PROJECT` と `SUPERBASH_PROJECT_STATE`。保存の根を表す env は Rust 側と docs に見当たらない。

### 未実装・未検証

- 保存の根の env 名 `SUPERBASH_CREDENTIAL_ROOT`（無ければ `XDG_STATE_HOME`、`HOME/.local/state` の下の `superbash/credentials`）は仮の名前。Rust 側は渡しておらず、sandbox の下でその path へ読み書きできるかは未検証。
- 「env 自体が無い時は `git credential fill` を残す」は `sam` の指示に明記が無い解釈。未確認。
- token を登録する経路（UI や MCP の tool）は未実装。今は `registerProjectToken` を直接呼ぶだけ。
- Superbash の server から実際の MCP client 経由で gitea の tool を呼ぶ通しの test は未実施。
- github・npm など他の command への接合は未着手。
- commit・push・PR の更新は未実施。PR は draft のまま（draft 解除・merge は不可の指示）。

### 次に再開する手順

1. `sam` の返答（保存の根の env 名、env が無い時の扱い）を `check_messages` で確認する。
2. 返答に合わせて `credential.ts` の `credentialRoot` と `fetchToken` の分岐を直し、`npm run build` の後に `node --test` を実行する。
3. 差分（source 2 件、test 1 件、dist 2 件、この文書）を commit し、指示があれば push する。

## 2026-12-28T11:50Z の追記（保存の根を server が決める配線・sandbox の write を scope dir へ絞る。最新）

上の各節は古い状態。特に 11:28Z の節の「保存の根は仮の名前」「XDG_STATE_HOME・HOME へ fallback」は、この節で置き換えた。worktree `.scratch/sb-release/wt43`、branch `feature/sb-credentials`。この節の変更は local に commit する（push は未実施）。

### `sam` の指示（この節の前提）

- 保存の根は npm cache の下に置かない。CLI 引数は足さない。
- server が `$XDG_STATE_HOME`（未指定なら `$HOME/.local/state`）の下の `superbash/credentials` を決める。
- command 側は server が渡した値以外へ fallback しない。
- sandbox の write を scope dir へ絞れるか確認する。

### 実施内容

- `packages/superbash/src/mcp/exec.rs`: `CREDENTIAL_ROOT_ENV`（`SUPERBASH_CREDENTIAL_ROOT`）、`credential_root_from`（XDG_STATE_HOME が絶対 path ならそれ、無ければ HOME/.local/state。どちらも使えなければ None）、`credential_scope_dir`（`<root>/<sha256("project:<name>") の hex 先頭 32 文字>`）、`Runner::with_credential_root` を追加。tool の process では server の env の `SUPERBASH_CREDENTIAL_ROOT` を外し、server が決めた絶対 path の時だけ渡す。sandbox の時は、project が valid の呼び出しに限り scope dir を 0700 で作って write に足す。
- `packages/superbash/src/sandbox.rs`: `prefix_for_with(tool, extra_write)` を追加（その呼び出しだけ write を足す。tool の定義の write は広げない）。`prefix_for` はこれを空で呼ぶ。
- `packages/superbash/src/main.rs`: 起動時に `credential_root_from` で根を決めて各 Runner へ渡す。決まらない時は警告を出し、env を渡さない。
- `packages/commands/src/gitea/lib/credential.ts`: `credentialRoot` から XDG_STATE_HOME・HOME の fallback を外した。`SUPERBASH_CREDENTIAL_ROOT` が無い・空・相対 path は `EnvError`。
- test: `packages/superbash/tests/credential_root.rs`（新規）、`tests/sandbox_credential_scope.rs`（新規）、`tests/exec_project_env.rs`（変更）、`packages/commands/tests/publish.test.js`（根を渡す・根が無い時の拒否を追加）。
- `npm run build` で `packages/commands/tools/gitea/dist/cli.mjs`・`main.mjs` を作り直した。

### 確認できた事実

- `packages/superbash`: `cargo fmt --check` 終了 0、`cargo clippy --all-targets` の warning・error 0 件、`cargo test` 合計 passed 166・failed 0・ignored 0（macOS）。
- `packages/commands`: `npm test` は 135 件中 pass 134・fail 0・skip 1（clippy の修正より前の実行。その後 `packages/commands` は変えていない）。
- `credential_root.rs`: Rust の scope dir の key は `proj-a` で `9259befc868e69f3408f36181a826bf8`（commands の `src/lib/credentials.ts` と同じ算出であることを test に固定）。
- `publish.test.js`: 根が無い時は終了 code 4、error に `SUPERBASH_CREDENTIAL_ROOT` を含み、`HOME/.local/state/superbash` を作らない。
- `sandbox_credential_scope.rs` は macOS の sandbox の下で通過した（scope dir への書き込みと、scope が無い呼び出しでは在る scope dir へ書けないことを確かめる test）。

### 未実装・未検証

- Linux の bwrap の下での確認は未実施（sandbox の test を走らせたのは macOS だけ）。
- 「`SUPERBASH_PROJECT_STATE` 自体が無い時は `git credential fill` を残す」は `sam` の指示に明記が無い解釈のまま。未確認。
- token を登録する経路（UI や MCP の tool）は未実装。
- Superbash の server から実際の MCP client 経由で gitea の tool を呼ぶ通しの test は未実施。
- github・npm など他の command への接合は未着手。
- push・PR の更新は未実施。PR 78 は draft のまま（draft 解除・merge は不可の指示）。

### 次に再開する手順

1. `cd .scratch/sb-release/wt43` で `git status --short` と `git log --oneline -3` を見て、この節の commit が在ること、remote の branch の先頭（この節の時点で `992db88`）との差を確かめる。
2. agent-messenger の `check_messages` で `sam` の返答（push の可否、env が無い時の扱い、次に接合する command）を読む。
3. push の指示があれば `git push origin feature/sb-credentials` の後、`gh pr view 78` で head を確かめる。
4. Linux の bwrap での確認は、Linux の環境で `cargo test --test sandbox_credential_scope` を実行する。

## 2026-12-28T11:55Z の追記（Superbash の経路で project の状態の env が欠けた時は missing として渡す。最新）

上の各節は古い状態。11:50Z の節の「`SUPERBASH_PROJECT_STATE` 自体が無い時は `git credential fill` を残す、は未確認」は、この節で置き換えた。worktree `.scratch/sb-release/wt43`、branch `feature/sb-credentials`。この節の変更は local に commit する（push は未実施）。

### `sam` の指示（この節の前提）

- MCP 経路で状態の env が欠けた時は、host の既存認証（`git credential fill`）へ fallback させず拒否する。
- Superbash の外から直に起動する CLI だけ、今までの動き（`git credential fill`）を残す。
- 欠落・上書きの拒否を test で確かめる。

### 実施内容

- `packages/superbash/wrapper/run.js`: tool を起動する前に、`SUPERBASH_PROJECT_STATE` が無ければ `missing` を置く。在る値は書き換えない。
- `packages/superbash/wrapper/dispatch.mjs`: module を読み込む前に同じ処理を置く（振り分けの file を直に起こした時も同じ）。
- `packages/superbash/tests/box.rs`: `project_state_is_never_absent_on_the_superbash_route` を追加（wrapper 経由・振り分けの file の直起動で env が無い時に `missing` が届くこと、`valid`・`invalid`・`missing` を渡した時はそのまま届くこと）。
- `packages/superbash/tests/fixtures/box-tools/tools/box-cli/dist/main.mjs`: `echo` の出力に `projectState` を足した（test 用の fixture）。
- `packages/commands` は変えていない。直に起動する CLI（`cli.mjs`）は wrapper を通らないので、状態の env が無ければ今までどおり `git credential fill` を使う。

### 確認できた事実

- `packages/superbash`: `cargo test` は全 file で failed 0（`box.rs` の変更後に実行）。`cargo clippy --all-targets` の warning・error 0 件。`cargo fmt --check` 終了 0。macOS での実行。
- `packages/commands`: `node --test` は 135 件中 pass 134・fail 0・skip 1（wrapper の変更後に実行）。
- gitea は `SUPERBASH_PROJECT_STATE=missing` を `scope_unbound`、`invalid` と型に合わない project 名を `scope_invalid` で拒否し、API も `git credential fill` も呼ばない（`packages/commands/tests/publish.test.js` の既存の test）。
- server（`src/mcp/exec.rs`）は継いだ `SUPERBASH_PROJECT`・`SUPERBASH_CREDENTIAL_ROOT` を外し、`SUPERBASH_PROJECT_STATE` を常に渡す（`tests/exec_project_env.rs` の既存の test）。

### 未実装・未検証

- 実際の MCP client から server・wrapper を通して gitea の tool を呼び、header が無い時に拒否される所までの通しの test は未実施（確かめたのは wrapper と gitea の command のそれぞれ）。
- Linux の bwrap の下での確認は未実施。
- token を登録する経路（UI や MCP の tool）は未実装。登録は `registerProjectToken`（関数）だけ。
- github・npm など他の command への接合は未着手。
- push・PR の更新は未実施。PR 78 は draft のまま（draft 解除・merge は不可の指示）。remote の先頭はこの節の時点で `93e6b94`。

### 次に再開する手順

1. `cd .scratch/sb-release/wt43` で `git status --short` と `git log --oneline -3` を見て、この節の commit が在ることと remote（`93e6b94`）との差を確かめる。
2. agent-messenger の `check_messages` で `sam` の返答（push の可否、次の作業）を読む。
3. push の指示があれば `git push origin feature/sb-credentials` の後、`gh pr view 78` で head を確かめる。
4. 通しの test は `packages/superbash/tests/connection.rs` の実際の MCP client の test を土台に、gitea の tool を header 無しで呼んで `scope_unbound` を確かめる。

## 2026-12-28 追記: 通しの test と wrapper の修正（#43。最新の状態）

対象: branch `feature/sb-credentials`、worktree `.scratch/sb-release/wt43`。

### 実施内容

- `777a2f6`: wrapper の経路で project の状態の env が無い時は `missing` を渡す（host の既存認証へ fallback させない）。
- `3e0437e`: `packages/superbash/tests/gitea_scope_e2e.rs` を追加（128 行、test 1 件 `project_header_decides_gitea_credential_scope_end_to_end`）。実際の MCP client → server → 実物の wrapper → 実物の gitea（`packages/commands` の dist）を通し、header `X-Superbash-Project` の有無・値で gitea の資格情報の解決が変わる事と、拒否の時は API を呼ばない事（待ち受けだけの listener）を確かめる。

### 検証の結果

- 成功: `cargo test --test gitea_scope_e2e`（`packages/superbash` で実行）は 1 passed、0 failed（2026-12-28 に再実行）。
- 成功: `cargo fmt --check` は終了コード 0。
- 成功（2026-12-28 12:14Z、HEAD `822c0c7` で実行）: `packages/superbash` の `cargo test` は全 target で failed 0（終了コード 0）。`packages/commands` の `npm test`（`node --test`）は tests 135、pass 134、fail 0、skipped 1（darwin 以外向けの 1 件）。
- 未実施: この 2 commit の後の `cargo clippy --all-targets` の結果は、この文書には記録していない。

### 未完了・阻害要因

- push していない。remote `origin/feature/sb-credentials` は `93e6b94` のまま、local が 2 commit（とこの追記の commit）先。
- 理由: push の許可は agent-messenger の `sam`（id wlkcok91）から届いたが、規約が承認済みと定める送信元は `sam-http`。`sam-http` は 2026-12-28 12:12Z の peer 一覧に居ない。

### 再開の手順

1. `sam-http` からの push の許可、またはユーザー本人の許可を確認する。
2. HEAD が変わっていれば、`packages/superbash` で `cargo test`、`packages/commands` で `npm test` を再実行する（変わっていなければ上の結果のまま）。
3. `git push origin feature/sb-credentials`。

## 2026-12-28 12:21Z 追記: 残件の調査（読み取りだけ。code は変えていない）

対象: branch `feature/sb-credentials`、worktree `.scratch/sb-release/wt43`。

### 確認できた事実

- 手元（Darwin arm64）では Linux の実行手段が使えなかった: `docker info` は daemon（`~/.orbstack/run/docker.sock`）に接続できない、`orb list` は出力なし、`limactl list` は「running under rosetta」の fatal で終了。
- `registerProjectToken`（`packages/commands/src/gitea/lib/credential.ts:86`）は、`packages` の `.ts`・`.rs`（dist・node_modules・target を除く）を grep した範囲で、定義の他に呼び出し元が見つからなかった。
- `projectToken` は `gitea.ts:32` から、env `SUPERBASH_PROJECT_STATE` が定義されている時だけ呼ばれる。
- `github` は host の gh の認証を、`npm` は host の npm の設定をそのまま使う（各 lib の先頭の comment の記載）。
- `packages/commands/.manifest/toolconfig.json` の `gitea`・`github`・`npm` の sandbox の write は `~/.npm`・`~/.config/gh`・`$TMPDIR`、network は true。

### 未実施・未完了

- Linux の bwrap の下での `cargo test --test sandbox_credential_scope` は未実施（上の理由）。
- Gitea の token の登録経路（`registerProjectToken` を呼ぶ command・画面）は未着手。
- github・npm への接合は未着手。
- push していない（理由は前の節と同じ）。

### 再開の手順

1. push はユーザー本人または `sam-http` の許可を確認してから行う。
2. Linux の環境（OrbStack を起動する、または Linux の host）で `packages/superbash` の `cargo test --test sandbox_credential_scope` と `--test sandbox` を実行する。
3. 登録経路と github・npm の接合は、範囲の指示を受けてから着手する。

## 2026-12-28 12:39Z 追記: 登録画面の server 側の範囲（#43。調査のみ、code の変更なし）

対象: branch `feature/sb-credentials`、worktree `.scratch/sb-release/wt43`。

### 確認できた事実（読み取りと検索の結果）

- `packages/superbash/src/mcp/apps.rs`（513 行）: 道具 `register_tool` は command の名前を受けて画面の URI だけを返す。resource `ui://superbash/register?command=<名前>` は画面定義（`RegisterDef`）から HTML を作る。入力欄の型は text と password。
- `src/mcp/` と `mcp-app/register.js`（64 行）を検索して、`submit` は 0 件。`register.js` に `postMessage`・`callTool`・`tools/call`・`fetch(` は 0 件。
- test の fixture（`tests/fixtures/register-tools`）の画面の説明は「入力しても何も起きない」。
- 上から、画面の入力値を server が受け取る経路は見つかっていない（検索語に無い名前の実装がある可能性は未確認）。

### 未実施

- `apps.rs` と `register.js` の全文の通読。
- Gitea の登録経路の実装（toolconfig.json の gitea への register 定義、`registerProjectToken` を呼ぶ入口、入力値を渡す経路）。範囲の指示待ち。
- push。本人または `sam-http` の許可待ち。

### 再開の手順

1. `apps.rs` と `mcp-app/register.js` を通読し、入力値を渡す経路が本当に無いかを確定する。
2. 範囲の指示を受けてから、入力値の受け渡しの設計を決めて実装する。
3. push は許可を確認してから `git push origin feature/sb-credentials`。

## 2026-12-28 追記: 登録画面の入力値の経路の読み取り確認（#43。最新の状態）

対象: branch `feature/sb-credentials`、worktree `.scratch/sb-release/wt43`。code は変えていない（読み取りだけ）。

- `packages/superbash/mcp-app/register.js`（全 64 行）: tool result の URI を `readServerResource` へ渡し、返った HTML を `sandbox=""` の iframe の srcdoc に入れるだけ。form・input の値を読む処理、server へ送る処理は無い。
- `packages/superbash/src/mcp/apps.rs` の `screen_html`: CSP は `default-src 'none'; form-action 'none'`、script を入れない。
- `src/mcp/server.rs`: 登録画面まわりの道具は `tools_list` と `register_tool` だけ。`register_tool` は URI だけを返す。
- `packages/commands` の `registerProjectToken`（`src/gitea/lib/credential.ts`）: 定義の行を除いた参照は 2 行（node_modules と dist を除く grep）。
- 未実装: 画面の入力値を受け取って資格情報を保存する経路。範囲の指示を受けてから着手する。
- push は保留のまま（理由は前の節のとおり）。

## 2026-12-28T13:04Z の状態（最新。これより上の「push は保留」は古い状態）

対象: branch `feature/sb-credentials`、worktree `.scratch/sb-release/wt43`。

### 実施内容

- agent-messenger の `sam-http`（id p7e45uq8、peer 一覧に在席）の指示を受けて、`93e6b94..ef81272` の 7 commit を push した（force なし）。
- push の結果を `sam-http`（p7e45uq8）へ pull で送った（送信は成功。開封と返答は未確認）。

### 確認できた事実（2026-12-28T13:04Z に読み取り）

- local の HEAD、`git ls-remote` の `refs/heads/feature/sb-credentials`、PR 78 の head はすべて `ef81272`。local の先行は 0 commit。
- PR 78 は OPEN・draft のまま（draft 解除と merge はしていない）。
- `gh run list --branch feature/sb-credentials` は 0 件。
- push 前の検証（code の変更は `3e0437e` が最後）: `packages/superbash` の `cargo test` は失敗 0、`packages/commands` の `npm test` は 135 件中 pass 134・fail 0・skip 1。

### 未実装・未検証（完了ではない）

- Gitea の登録経路（共通 manifest、個別 HTML なし）と、合成 fixture での登録から利用までの E2E は未着手。
- Linux の bwrap での確認は、この Mac では実行していない。
- この節を足した commit は push していない（local のみ）。

### 再開の手順

1. `check_messages` で `sam-http` の返答を読む。
2. `sam-http` の指示の原文で次の実装の範囲を確かめてから、登録経路の実装に着手する。実秘密・実登録・本番は使わない。
3. 変更の後は `packages/superbash` で `cargo test`・`cargo clippy --all-targets`・`cargo fmt --check`、`packages/commands` で `npm test` を実行する。

## 2026-12-28T13:15Z 追記: Linux の bwrap での確認（#43。最新。これより上の「Linux の bwrap は未実施」は古い状態）

対象: branch `feature/sb-credentials`、worktree `.scratch/sb-release/wt43`。`sam-http`（p7e45uq8）の指示で、既存の 203（proA1706）への ssh 接続と隔離作業域を使った。

### 実施内容

- 203 の `~/sb74-xbuild/sb43-bwrap` を新しく作り、local の HEAD `eb11e12` を `git archive` で `src/` へ送った（既存の file は変えていない。取り消しはこの directory の削除）。
- `packages/superbash` で `cargo test --test sandbox --test sandbox_credential_scope --test sandbox_repo -- --nocapture` を実行した（`CARGO_TARGET_DIR` は同じ directory の `target/`、log は `test-sandbox.log`）。

### 確認できた事実

- 環境: Ubuntu 24.04 LTS、Linux 7.0.0-42-generic x86_64、bubblewrap 0.9.0、cargo 1.94.1。`unprivileged_userns_clone=1`、`apparmor_restrict_unprivileged_userns=0`。
- 結果: `sandbox` 7 件、`sandbox_credential_scope` 1 件（`only_the_project_scope_dir_is_writable`）、`sandbox_repo` 2 件がすべて ok、失敗 0、ignored 0。
- skip ではない根拠: log に `skip`・`not available`・`unavailable` は 0 件、`superbash: sandbox: bwrap` の行がある。

### 未実施・未検証

- Linux での `cargo test` 全体と `packages/commands` の `npm test` は実行していない（上の 3 つの test だけ）。
- Gitea の登録経路と、合成 fixture での登録から利用までの E2E は未実装。
- `eb11e12` とこの節の commit は push していない（local のみ）。

### Gitea 登録経路の見積（予想。実測ではない）

- 前回の 60〜90 分は、画面の入力値を server が受け取る経路が既にある前提だった。12:39Z の調査でその経路が見つからず（`submit` 0 件、`register.js` に `postMessage`・`callTool`・`tools/call`・`fetch(` 0 件）、(a)〜(c) の工程が加わった。
- (a) `apps.rs`・`register.js` の通読と受け渡し方式の決定 30〜40 分 / (b) server 側の受け口の実装（秘密を log と応答に出さない） 60〜80 分 / (c) `register.js` の送信の実装 20〜30 分 / (d) toolconfig.json の gitea の register 定義と `registerProjectToken` の入口 30〜40 分 / (e) 合成 fixture の E2E 40〜50 分 / (f) 全体の検証と引継ぎ 15〜20 分。合計 約 3 時間 15 分〜4 時間 20 分。

### 再開の手順

1. `packages/superbash/src/mcp/apps.rs` と `mcp-app/register.js` を通読し、(a) の方式を決める。
2. (b)〜(e) を実装する。実秘密・実登録・本番は使わない。
3. `packages/superbash` で `cargo test`・`cargo clippy --all-targets`・`cargo fmt --check`、`packages/commands` で `npm test`。Linux の再確認は 203 の `~/sb74-xbuild/sb43-bwrap` と同じ手順を新しい directory で行う。

## 2026-12-28 追記: gitea credential register（command 側の登録の入口。最新の状態）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`、HEAD: `953b320`。下記の変更は未 commit。
- 実施内容: `gitea credential register --url <url>` を追加した。token は stdin で受け、argv・env・出力に載せない。project scope の資格情報へ保存するだけで、Gitea の API も git credential fill も呼ばない。
- 変更ファイル（packages/commands）: 新規 `src/gitea/command/credential/`、`src/gitea/lib/register.ts`、`src/lib/stdin.ts`。変更 `src/gitea/main.ts`、`.manifest/toolconfig.json`（葉の追加、`spec.in.stdin` の記述）、`tests/publish.test.js`、`tests/helpers/publish.js`（`runPublish` の input）、`tests/exitcodes.test.js`、`tests/spec.test.js`、`tools/gitea/dist/{cli,main}.mjs`（build の生成物）。
- 検証（実施済み・合成の値だけ）:
  - `npm run build` 成功。
  - `npm test`（packages/commands）: 136 件中 pass 135・fail 0・skipped 1。
  - 追加した test「gitea credential register: token は stdin で受け…」単体 1/1 成功（使い方の誤りは終了 2 で保存先を作らない、保存の根・scope が無い時は終了 4、登録した project だけがその token で API を呼べる、別 project は not_registered、出力に token が出ない）。
  - `cargo test --test consumer_schema --test gitea_scope_e2e`（packages/superbash）: 2 passed と 1 passed、失敗 0。
- 未実施・未検証:
  - 画面・server の経路（register.js・register.html・server.rs から この入口を呼ぶ部分）は未着手。方式案を sam-http へ送り、承認待ち。
  - 実物の Gitea・実物の token での確認は行っていない（安全が証明されない状態で実秘密は送らない、という sam-http の指示）。
  - Rust の `SpecIn` に stdin の欄は無い。manifest の `spec.in.stdin` を Rust 側が読み捨てることは上の 2 test が通ることでしか確かめていない。cargo の全 test は未実行。
  - skipped 1 件の中身は未確認。
- 残作業: 方式案の承認後に画面・server の経路を実装し test を足す。cargo の全 test を実行する。commit と PR。
- 再開の手順: `.scratch/sb-release/notes-43-register.md` の追記 1〜5 を読む → `check_messages` で sam-http の返信を確かめる → 承認があれば server.rs 425-500 と register.js から着手、無ければ `cd packages/superbash && cargo test` を実行する。

## 2026-12-28 追記2: cargo 全 test と skip の確認（上の追記の「未実行・未確認」を更新）

- `cd packages/superbash && cargo test`（darwin、未 commit の変更を含む worktree）: 終了コード 0。全ての test binary で `test result: ok`、failed 0・ignored 0。上の追記で「cargo の全 test は未実行」とした項目は実行済みになった。
- `npm test` の skipped 1 件は「upload/release: darwin 以外では終了 4、受け口と一時保存を作らない」。darwin 上の実行で skip された。darwin 以外での実行結果は今回は確認していない。
- 引き続き未実施: 画面・server の経路（sam-http の承認待ち）、実物の Gitea・実 token での確認、`cargo clippy --all-targets`・`cargo fmt --check`、Linux での再確認、commit と PR。
- 再開の手順: `check_messages` で sam-http の返信を確かめる → 承認があれば server.rs と register.js から着手、commit・PR の可否も返信に従う。返信が無い間は `cargo clippy --all-targets` と `cargo fmt --check` を実行する。

## 2026-12-28 追記3: clippy と fmt の確認（追記2 の「未実施」を更新。最新の状態）

- `cd packages/superbash && cargo fmt --check`: 終了コード 0（差分の出力なし）。
- `cargo clippy --all-targets`: 終了コード 0、`^warning` の行は 0 件。どちらも darwin、未 commit の変更を含む worktree で実行した。
- 引き続き未実施: 画面・server の経路（register.js・register.html・server.rs。sam-http の承認待ち）、実物の Gitea・実 token での確認、Linux での再確認、commit と PR。
- 阻害要因: sam-http へ方式案の可否と commit・PR の可否を問い合わせ済みで、この時点で返信が無い。
- 再開の手順: `check_messages` で sam-http の返信を確かめる → 方式案の承認があれば server.rs と register.js から着手し test を足す → commit・PR は返信に従う。

## 2026-12-28 追記4: 画面から server への送信の経路（fixture まで。最新の状態。追記3 の「画面・server の経路は未実施」を更新）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78）。この追記と下記の変更は同じ commit に入れる。直前の HEAD は `f12b73b`（command 側の `gitea credential register`）。
- sam-http の設計 GO（2026-12-28T13:33Z）: command manifest → 共通 Host 画面 → server 限定経路、project scope、合成値のみ、URL・token を出力・argv・env に載せない。
- 実施内容（packages/superbash）:
  - `src/config.rs`: `register.submit`（`SubmitDef`: `command` と固定の `args`）を追加。宣言がある画面だけ送信できる。
  - `src/mcp/apps.rs`: app-only の道具 `register_submit`（`_meta.ui.visibility` は `["app"]`）、送信の計画（`plan_submit`）、結果（`submit_result`）。送信できる画面の form に `data-submit` を付ける。
  - `src/mcp/exec.rs`: `run_scoped_stdin`。入力値は 1 行の JSON にして葉の stdin だけへ渡す。
  - `src/mcp/server.rs`: `register_submit` を受け、request の header の project scope で葉を起動する。command の出力は返さず、成否と終了 code だけ返す。
  - `mcp-app/register.js`・`register.html`: 登録の button を足し、iframe の欄の値を `register_submit` へ渡す。iframe の sandbox を `""` から `"allow-same-origin"` へ変えた（欄の値を共通 App が読むため。script と form の送信は許していない）。
  - `tests/apps.rs`、`tests/common/mod.rs`、`tests/fixtures/register-tools`（manifest と `noop-cli/main.js` の `receive`）。
- 検証（darwin、合成の値だけ）:
  - `cargo fmt --check` 終了 0。`cargo clippy --all-targets` 終了 0、`^warning` 0 件。
  - `cargo test` 終了 0、`test result: FAILED` の行は 0 件。
  - `tests/apps.rs` の 06: `register_submit` の visibility が `["app"]`、合成の値が stdin で fixture の command へ届く（fixture は値が argv か env にあると終了 5 で答える）、値が違う時・欄が足りない時は誤り、結果の文字列に合成の値が出ない。
- 未実施・未検証（完了ではない）:
  - 入力値は `register_submit` の tools/call の引数に入る。Host（Bantou など）がこの引数を記録・redaction するかは確かめていない。app-only の visibility を Host が実際に守るかも、実物の Host では確かめていない。この 2 点が確かめられるまで実秘密は送らない。
  - sandbox を `allow-same-origin` にした変更は sam-http の確認を受けていない。
  - 実物の command（`gitea credential register`）の manifest へ `register.submit` を書く作業、実物の Gitea・実 token での確認、Linux での再確認、実物の Host 上での画面の操作。
  - packages/commands の toolconfig の schema に `submit` を足したかは確かめていない。
- 再開の手順: `check_messages` で sam-http の返信を確かめる → Host の記録・redaction の経路を調べて結果を報告 → 承認があれば `gitea credential register` の manifest に `register.submit` を書き、`gitea_scope_e2e` に画面経由の test を足す。

## 2026-12-28 追記5: toolconfig.schema.json に register.submit を追加（最新の状態。追記4 の「schema に submit を足したかは確かめていない」を更新）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78）。直前の HEAD は `85dde40`。この追記と schema の変更は同じ commit に入れる。
- 確認できた事実: `85dde40` の時点で `toolconfig.schema.json` の `register` に `submit` が無く、`additionalProperties: false` のため fixture の `register.submit` は schema 上は不正だった。
- 実施内容: `toolconfig.schema.json` の `definitions.register.properties` に `submit`（`command` 必須の string、`args` は object、`additionalProperties: false`）を追加。`src/config.rs` の `SubmitDef` に合わせた。変更 file はこの 1 つと本書だけ。
- 検証（darwin）: `cargo test --test static_checks --test consumer_schema` 終了 0、4 件 ok・failed 0。全 test・fmt・clippy はこの変更の後には再実行していない（Rust の source は変えていない）。
- 進行中: `85dde40` までの差分の独立レビュー（読み取りだけのサブエージェント）を依頼した。結果は未受領で、指摘への対応は未実施。
- 未実施・未検証（追記4 から変わらず）: Host が `register_submit` の引数を記録・redaction するか、app-only の visibility を守るか。sandbox の `allow-same-origin` の可否（sam-http へ判断を依頼済み、返信なし）。実物の `gitea credential register` の manifest への `register.submit` の記載、`gitea_scope_e2e` の画面経由の test、Linux での再確認、実物の Host・実 Gitea での確認。
- 再開の手順: レビュー結果を読み、高・中の指摘を直して fmt・clippy・全 test を通す → `check_messages` で sam-http の返信を確かめる → 承認があれば実物の manifest へ進む。

## 2026-12-28 追記6: 実物の gitea の manifest へ register を記述し、画面経由の E2E を追加（最新の状態。追記5 の「実物の manifest への記述は未実施」を更新）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78）。直前の HEAD は `1beba63`。この追記と下記の変更は同じ commit に入れる。この追記の時点では push していない。
- 実施内容（変更 file）:
  - `packages/commands/.manifest/toolconfig.json`: `gitea credential register` に `register`（画面の欄と送信先）を記述。
  - `packages/commands/src/gitea/lib/register.ts`、`packages/commands/src/gitea/command/credential/register.ts`: stdin の 1 行 JSON で入力値を受ける経路。
  - `packages/commands/tools/gitea/dist/{cli.mjs,main.mjs}`: `npm run build` の再生成物。
  - `packages/commands/tests/publish.test.js`: 上記の test を追加。
  - `packages/superbash/tests/gitea_scope_e2e.rs`: 画面経由（`register_submit`）の E2E を追加。
- 検証（darwin、合成の値だけ。実物の Gitea・実 token は使っていない。API は local の偽 server で 500 を返す）:
  - `cargo test --test gitea_scope_e2e`: 2 passed。確かめた事: project の header が無い送信は誤りで結果に値が出ない／token の欄が欠けた送信は誤り／proj-a の登録は `ok: true, exit_code: 0, timed_out: false` だけを返す／登録は API を呼ばない／runs の file に token が無い／別の project（proj-b）は `not_registered` で API を呼ばない／登録した project は `authorization: token <合成の値>` で API を呼ぶ／道具の結果に token が出ない。
  - `npm test`（packages/commands）: 136 pass / 1 skip。`cargo test`（全 suite）ok、`cargo fmt --check` ok。
  - その後 `cargo clippy --fix` で新しい test の `collapsible_if` 1 件を直し、`cargo fmt --check` 終了 0、`cargo clippy --all-targets` の warning なし、`cargo test --test gitea_scope_e2e --test apps` は通過。全 suite の `cargo test` はこの修正の後には再実行していない（変更は test file 1 つの書き換えだけ）。
- 独立レビューの結果（読み取りだけのサブエージェント）:
  - iframe の調査（サブ実行 29180）: 中 2 件・低 1 件。いずれも未対応。
    - 中: 内側 iframe の `sandbox=allow-same-origin`（`mcp-app/register.html:17`、`register.js:59`）。推奨は、内側 iframe をやめて欄を外側の文書へ DOM API で作る案。
    - 中: 外側の `register.html` に CSP の meta が無い。
    - 低: `apps.rs` の `field.name`・`placeholder` の escape を test で担保する。レビュー側も「確認が必要」としており、漏れの有無は未確認。
  - 登録経路のレビュー（サブ実行 29078）と Host の調査（29178）: 完了しているが、この追記の時点で本文を読み直せておらず、指摘への対応は未実施。
- 未実施・未検証（完了ではない）:
  - 上記レビューの指摘への対応。
  - Host が `register_submit` の引数を記録・redaction するか、app-only の visibility を守るか。実物の Host 上での画面の操作。確かめられるまで実秘密は送らない。
  - sandbox の `allow-same-origin` の可否（sam-http へ判断を依頼済み、返信なし）。
  - 実物の Gitea・実 token での確認、Linux での再確認。
- 再開の手順: サブ実行 29078・29178 の本文を read_history で読み、高・中の指摘を整理 → `allow-same-origin` をやめる案（外側の DOM へ欄を作る）と外側の CSP を実装し、fmt・clippy・全 test を通す → push して sam へ報告 → Host の確認の方法を sam と決める。

## 2026-12-28 追記7: 登録画面の内側 iframe と allow-same-origin をやめ、欄を DOM API で作る形へ変更（最新の状態。追記4 の「sandbox を allow-same-origin にした」を更新）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78）。直前の HEAD は `611e377`（local だけ。この追記の時点で origin へは未 push）。この追記と下の変更は同じ commit に入れる。
- 経緯: 独立レビュー（読み取りだけのサブエージェント）の指摘のうち、内側 iframe の `allow-same-origin` と、外側の `register.html` に CSP が無い点に対応した。
- 実施内容（変更 file）:
  - `packages/superbash/mcp-app/register.html`: 内側の iframe を `<div id="screen" hidden></div>` に替え、CSP の meta（`default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; form-action 'none'; base-uri 'none'`）を足した。
  - `packages/superbash/mcp-app/register.js`: server が作った画面の HTML を `DOMParser` で読み、文字（`textContent`）と欄の属性だけを DOM API でこの文書へ作り直す。`innerHTML`・`srcdoc`・iframe は使わない。欄の値は `register_submit` へ渡す。
  - `packages/superbash/src/mcp/apps.rs`: 共通 App に iframe と `allow-same-origin` が無いことを確かめる unit test の期待値。
  - `packages/superbash/tests/apps.rs`: 04・05 の期待値を新しい構成に合わせた（test 名は `app_js_passes_uri_through_and_builds_fields_by_dom`）。
- 検証（darwin、合成の値だけ）: `cargo fmt --check` 終了 0。`cargo clippy --all-targets` で `^warning`・`^error` の行は 0 件。`cargo test` の `test result` は全 suite が ok、failed 0。
- 未実施・未検証（完了ではない）:
  - `register.js` は test で source の文字列を確かめただけ。browser や実物の Host で実行して、欄の表示・送信が動くことは確かめていない。CSP の meta が Host の中で意図どおり効くかも未確認。
  - この変更の後に `packages/commands` の `npm test` は再実行していない（command 側の source は変えていない）。Linux での再確認も未実施。
  - Host が `register_submit` の引数を記録・redaction するか、app-only の visibility を守るか（追記4 から変わらず）。確かめられるまで実秘密は送らない。
  - 実物の Gitea・実 token での確認。レビューの低の指摘への対応。
  - `611e377` とこの commit の push。
- 再開の手順: `check_messages` で sam / sam-http の返信を確かめる → push の可否を確かめて push → 実物の Host（browser）で登録画面の表示と送信を合成の値で確かめる → Host の記録・redaction を確かめた後に実 token へ進む。

## 2026-12-28 追記8: `611e377`・`2972761` を push 済み（最新の状態。追記7 の「push は未実施」を更新）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78）。
- 確認できた事実: `git push origin HEAD:feature/sb-credentials` が終了 0（`1beba63..2972761`、force なし）。push 後の fetch で origin との差は 0/0。
- この追記は文書だけの変更。source と test は `2972761` から変えていない。
- 未実施・未検証（追記7 から変わらず。完了ではない）:
  - `register.js` を browser や実物の Host で実行しての表示・送信の確認、CSP の meta が Host の中で効くかの確認。
  - Host が `register_submit` の引数を記録・redaction するか、app-only の visibility を守るか。確かめられるまで実秘密は送らない。
  - 実物の Gitea・実 token での確認、Linux での再確認、`2972761` の後の `packages/commands` の `npm test` の再実行、レビューの低の指摘への対応。
- 再開の手順: `check_messages` で sam-http の返信を確かめる → 実物の Host（browser）で登録画面の表示と送信を合成の値で確かめる → Host の記録・redaction を確かめた後に実 token へ進む。

## 2026-12-28 追記9: `2972761` の後の `packages/commands` の `npm test` を再実行（最新の状態。追記8 の「`npm test` の再実行」は未実施から実施済みへ）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78）。実行時の HEAD は `d0588e6`。
- 検証（darwin）: `packages/commands` で `npm test` を実行。tests 137、pass 136、fail 0、skipped 1（darwin 以外向けの 1 件）。実行後の `git status --short` は空。
- この追記は文書だけの変更。source と test は `2972761` から変えていない。
- sam-http（peer id p7e45uq8）へ到達点と未検証の項目を報告済み。実物の Host での登録画面の確認を、こちらで進めるか #183 の担当（JAI280-TUI）へ依頼するかの指示を求めた。返信はまだ無い。
- 未実施・未検証（完了ではない）:
  - `register.js` を browser や実物の Host で実行しての表示・送信の確認、CSP の meta が Host の中で効くかの確認。
  - Host が `register_submit` の引数を記録・redaction するか、app-only の visibility を守るか。確かめられるまで実秘密は送らない。
  - 実物の Gitea・実 token での確認、Linux での再確認、レビューの低の指摘への対応。
- 再開の手順: `check_messages` で sam-http の返信を確かめる → 指示に従い、実物の Host（browser）で登録画面の表示と送信を合成の値で確かめる → Host の記録・redaction を確かめた後に実 token へ進む。

## 2026-12-28 追記10: Linux（203）で `cargo test` 全体を再確認（最新の状態。追記9 の「Linux での再確認」は未実施から、cargo test だけ実施済みへ）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78）。対象の commit は `20056e0`（origin と同じ）。
- sam-http の指示（2026-12-28T14:15Z）: 実 Host 本番や設定変更はまだ不可。#183 担当（peer id 21wegmiu）への連携は読取照合に限定して許可。子3件（DOM/CSP の browser 合成 fixture、実 Host source の visibility/redaction 差と否定ケース、Linux 短回帰・独立読取）を使い、親は統合と最小修正。実 Desktop 本番操作・Mac 署名 build・Actions・実 secret は使わない。
- 実施内容: 203（ssh の Host 名は小文字の `proa1706`、user は vagrant。大文字の `proA1706` は `~/.ssh/config` に一致せず認証で拒まれた）の隔離作業域 `~/sb74-xbuild/sb43-linux-20056e0` へ `git archive HEAD` を展開し、`packages/superbash` で `cargo test` を実行した。書き込みはこの新しい directory だけ。
- 確認できた事実（Linux 7.0.0-42 x86_64、cargo 1.94.1、bwrap 0.9.0、合成の値だけ）: `cargo test` 終了 0。`test result` は全 suite が ok、failed 0。`register_screen_submit_registers_gitea_token_for_project_end_to_end`・`project_header_decides_gitea_credential_scope_end_to_end`・`app_js_passes_uri_through_and_builds_fields_by_dom`・`register_screens_over_http` は ok。log は 203 の `~/sb74-xbuild/sb43-linux-20056e0/test-all.log`。
- この追記は文書だけの変更。source と test は `2972761` から変えていない。
- 未実施・未検証（完了ではない）:
  - Linux での `packages/commands` の `npm test`（`npm ci` に registry への接続が要るため実行していない）。Linux での clippy・fmt。
  - 子3件（model は gemini-3.8-flash）は実行中で、この追記の時点で結果を受け取っていない。結果の統合と最小修正は未実施。
  - `register.js` を browser や実物の Host で実行しての表示・送信の確認、CSP の meta が Host の中で効くかの確認。
  - Host が `register_submit` の引数を記録・redaction するか、app-only の visibility を守るか。確かめられるまで実秘密は送らない。
  - 実物の Gitea・実 token での確認、レビューの低の指摘への対応。
- 再開の手順: 子3件の結果を受け取る（途切れていたら、完了済みの成果を調べて未完了の分だけ出し直す）→ 指摘を統合して最小修正 → darwin と 203 で `cargo test` を再実行 → sam-http（p7e45uq8）へ ETA と結果を報告。203 の作業域は `sb43-linux-20056e0` と `sb43-bwrap` で、不要になれば directory ごと削除できる。

## 2026-12-28 追記11: 登録画面を headless browser の合成 fixture で実行し、必須欄が空の時は送信しない確認を追加（最新の状態。追記10 の「`register.js` を browser で実行しての確認」は未実施から、合成 fixture だけ実施済みへ）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78）。変更前の HEAD は `9b2515c`。
- 実施内容:
  - 子1（gemini-3.8-flash）が作った probe（worktree の外の `.scratch/sb-release/probe43-dom/`、commit の対象外）を親が直して再実行した。子の script は `page.frame({ name: '' })` の誤りと、代役 Host の `ui/initialize` の応答に `hostContext` が無い誤りで止まっていたため、`run_rerun2.js`・`run_rerun3.js` として直した。d を無条件に合格と書く script だったため、判定は観測値で行った。
  - `packages/superbash/mcp-app/register.js`: 送信の処理で、必須の欄が空なら tools/call を出さず、「必須の欄が空」と表示してその欄へ focus する確認を追加。
  - `packages/superbash/tests/apps.rs`: `app_js_passes_uri_through_and_builds_fields_by_dom` に、上の確認の文字列の期待値を 1 行追加。
- 確認できた事実（darwin、Google Chrome の headless、playwright-core、合成の値だけ、代役 Host）:
  - a 正常: `register_submit` 宛の tools/call は 1 回、引数は入力値と一致、成功の後の欄は空。
  - b 悪意の画面 HTML: `__pwn` は未定義、外への request 0 件、navigation 無し、作られた DOM に script・iframe・form・on* 属性は残らない。
  - c CSP: fetch・img・外部 script は meta の CSP で拒まれた（enforce の違反 3 件）。
  - d 否定: 修正前は必須欄が空のまま tools/call が 1 回出た（値は空文字）。修正後の再実行（`run_rerun3.js`）では 0 件。localStorage・sessionStorage・cookie は空。Host が誤りを返した時、欄の値は欄に残る（type は password のまま。結果の文面に値は出ない）。
- 検証: darwin の `packages/superbash` で `cargo test` 全体。終了 0、passed 169、failed 0、ignored 0（log は `/tmp/sb43-cargo-full.log`）。
- 変更ファイル: `packages/superbash/mcp-app/register.js`、`packages/superbash/tests/apps.rs`、この文書。
- 子2（実 Host source の読み取り）・子3（独立読取レビュー）は完了。Host 側のブロッカーは PR 78 の本文へ節として追記済み（編集前の本文は `.scratch/sb-release/pr78-body-before.md`）。
- 未実施・未検証（完了ではない）:
  - この変更の後の Linux（203）での `cargo test`、clippy・fmt、`packages/commands` の `npm test` の再実行。
  - 実物の Host（Bantou Desktop）での登録画面の表示・送信、CSP の meta が Host の中で効くかの確認。今回の観測は代役 Host だけ。
  - Host が `register_submit` の引数を記録・redaction するか、app-only の visibility を守るか。確かめられるまで実秘密は送らない。
  - Host が誤りを返した時に欄の値を消すかどうかの判断、子3 の低の指摘への対応、実物の Gitea・実 token での確認。
- 再開の手順: `git status` と `git log --oneline -3` で commit と push の状態を確かめる → 203 の隔離作業域で `cargo test` を再実行 → sam-http（`list_peers` で現在の peer id を確かめる）へ結果を報告。

## 2026-12-28 追記12: `5121b00` の push と、その後の Linux・clippy・fmt・npm の再確認（最新の状態。追記11 の未実施のうち下記 4 点を実施済みへ）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78、draft）。`5121b00` を origin へ通常の push で送った（`9b2515c..5121b00`、push 後の origin との差 0/0）。
- 検証（すべて `5121b00` の内容）:
  - Linux（203 = proa1706、`uname` は Linux 7.0.0-42-generic、`git archive 5121b00` を新しい隔離 directory `~/sb74-xbuild/sb43-linux-5121b00` へ展開）: `packages/superbash` で `cargo test` 全体。終了 0、passed 170、failed 0、ignored 0（log は 203 の `~/sb74-xbuild/sb43-linux-5121b00/cargo-full.log`）。darwin は passed 169 で、1 件の差の内訳は確かめていない。
  - darwin: `cargo clippy --all-targets -- -D warnings` 終了 0、warning・error の行 0。`cargo fmt --check` 終了 0。
  - darwin: `packages/commands` で `npm test`（`node --test`）。終了 0、tests 137、pass 136、fail 0、skipped 1（`upload/release: darwin 以外では終了 4…` の 1 件）。
- 変更ファイル: この文書だけ。
- 未実施・未検証（完了ではない。追記11 から残る物）:
  - 実物の Host（Bantou Desktop）での登録画面の表示・送信、CSP の meta が Host の中で効くかの確認。browser での観測は代役 Host だけ。
  - Host が `register_submit` の引数を記録・redaction するか、app-only の visibility を守るか。確かめられるまで実秘密は送らない。
  - Host が誤りを返した時に欄の値を消すかどうかの判断、子3 の低の指摘への対応、実物の Gitea・実 token での確認。
  - Linux での clippy と `npm test` は回していない（Linux は `cargo test` だけ）。
  - 203 の `~/sb74-xbuild/sb43-linux-5121b00` は残してある（不要になったら削除）。
- 再開の手順: `git status` と `git rev-list --left-right --count @{u}...HEAD` で push の状態を確かめる → sam-http（`list_peers` で現在の peer id を確かめる。2026-12-28 時点は `p7e45uq8`）へ報告し、Host 側の確認の進め方の指示を受ける。

## 2026-12-29 追記13: sam-http への報告と bantou-board の照会への返信（最新の状態。追記12 の再開手順を置き換える）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78）。この追記の前の origin と local は `d4e1e60`（差 0/0）。`gh pr view 78` は OPEN・draft、mergeable は UNKNOWN、review の判定なし。
- 実施内容: 追記11・12 の結果を sam-http（peer id `p7e45uq8`）へ agent-messenger で送信した（送信は成功の応答。返信は未受領）。伺った 2 点は、Host 側の確認（visibility・引数の記録）の進め方と担当、Host の誤り時に欄の値を消すか。
- bantou-board（`l5xjc8hf`、instructionId `bb-ny3167`、発信者は sam-http と記載）から、最終 SHA・完了試験・残作業・正式配布時刻見込みの照会と「新規実装は開始しない」の指示を受け、事実だけの返信を出した（送達の結果はこの追記の時点で未確認）。正式配布時刻の見込みは「出せる根拠がない」と返した。
- 変更ファイル: この文書だけ。code の変更・試験の追加実行は無い。
- 未実施・未検証: 追記12 の一覧のまま変わらない。
- 再開の手順: 報告は送り直さない。`check_messages` で sam-http・bantou-board の返信を確かめ、指示があるまで新規実装・実秘密・実 Host には触れない。

## 2026-12-29 追記14: sam-http の「全担当指示待ち確認」への返信（最新の状態。再開の手順は追記13 のまま）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78、draft）。この追記の前の origin と local は `3ac16a0`（差 0/0、worktree は clean）。
- 実施内容: sam-http（peer id `p7e45uq8`、bantou-board 0.5.0 の `instruct`、宛先 `SB-RELEASE`）から、PR 78 の実作業・停止状態、Sam 判断待ちの未決事項、受領済みの指示で継続できるか、保全済みかの照会を受け、事実だけの返信を出した（送達の結果はこの追記の時点で未確認）。照会には「新規実装・配布・再開は依頼していない」とある。
- 返信の要点: 実作業は無く停止中。保全は済み（push 済み、引継ぎは追記11〜13）。受領済みの指示だけでは継続できない。Sam 判断待ちは次の 3 点。
  1. Host 側の確認（実物の Host での表示・送信、CSP の meta、`register_submit` の引数の記録・redaction、app-only の visibility）の進め方と担当。
  2. Host が誤りを返した時に欄の値を消すか。
  3. PR 78 を draft から外す時期と merge の判断。
- 変更ファイル: この文書だけ。code の変更・試験の追加実行は無い。
- 未実施・未検証: 追記12 の一覧のまま変わらない。
- 再開の手順: 追記13 のまま。報告は送り直さず、`check_messages` で返信を確かめ、指示があるまで新規実装・配布・実秘密・実 Host には触れない。

## 2026-12-29 追記15: bantou-board の照会 `bb-nok36v` への回答（最新の状態。再開の手順は追記13 のまま）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78、draft）。この追記の前の origin と local は `03efce0`（差 0/0、worktree は clean）。
- 実施内容: bantou-board（`l5xjc8hf`、instructionId `bb-nok36v`、発信者は sam-http と記載）から、追記14 の直接メッセージと同じ内容の照会を受けた。照会には「直接メッセージは重複につき board 照会に一度だけ回答」とあるが、直接メッセージへの返信（追記14）は board の照会を読む前に送信済みだった。board へは同じ内容の回答を 1 件出し、直接の返信を送信済みであることも書いた（送達の結果はこの追記の時点で未確認）。
- 変更ファイル: この文書だけ。code の変更・試験の追加実行は無い。
- 未実施・未検証: 追記12 の一覧のまま変わらない。Sam 判断待ちの 3 点は追記14 のまま。
- 再開の手順: 追記13 のまま。報告は送り直さず、`check_messages` で返信を確かめ、指示があるまで新規実装・配布・実秘密・実 Host には触れない。

## 2026-12-29 追記16: bantou-board の照会 `bb-8eoq8y` への回答（最新の状態。再開の手順は追記13 のまま）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78、draft）。この追記の前の origin と local は `0b289fc`（差 0/0、worktree は clean）。
- 実施内容: bantou-board（`l5xjc8hf`、bantou-board 0.6.0、instructionId `bb-8eoq8y`、発信者は sam-http と記載）から、最新差分・残タスク・実 Host の阻害・正式 release の見込みの照会を受けた。照会には「新規実装・merge/publish/Actions 等は行わない」とある。読み取りだけで状態を確かめ、回答を 1 件出した（送達の結果はこの追記の時点で未確認）。
- 確認できた事実（`gh pr view 78` と git、読み取りだけ）: state=OPEN、isDraft=true、mergeable=MERGEABLE、mergeStateStatus=CLEAN、reviewDecision は空、statusCheckRollup は空、base=main。main に対して ahead 35 / behind 0、差は 44 files、+3992 / -110。
- 食い違い: 照会には「API で mergeable=false」とあるが、gh の表示は MERGEABLE だった。理由は未確認。`git merge-tree --write-tree` は手元の git が古く実行できず（終了 129）、衝突の有無を独自には確かめていない。
- 回答の要点: 残タスクと Sam 判断待ちの 3 点は追記12・追記14 のまま。実物の Host では一度も動かしておらず、表示・送信、CSP の meta の効き、`register_submit` の引数の記録・redaction、app-only の visibility の 4 点が未確認。正式 release の日付は出せないと回答した。
- 変更ファイル: この文書だけ。code の変更・試験の追加実行は無い。
- 未実施・未検証: 追記12 の一覧のまま変わらない。`mergeable` の食い違いの理由も未確認。
- 再開の手順: 追記13 のまま。報告は送り直さず、`check_messages` で返信を確かめ、指示があるまで新規実装・配布・merge・実秘密・実 Host には触れない。

## 2026-12-29 追記17: bantou-board の指示 `bb-57lslx`（結合確認に着手）の即報と Host 担当への照会（最新の状態。追記13 の再開手順を置き換える）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78、draft）。この追記の前の origin と local は `5f802b5`（差 0/0、worktree は clean）。
- 受けた指示: bantou-board（`l5xjc8hf`、instructionId `bb-57lslx`、発信者は sam-http と記載、2026-12-29 03:57 JST 受信）。#43 / PR 78 の結合確認に即着手すること。Host 担当の JAI280-TUI（#183 / PR212）と連携し、隔離済みの実 Host（本番設定・既存セッションに触れない）でダミーの資格情報だけを使う。確認は 4 点: 登録 UI の表示と submit、CSP の拒否、Host の記録にダミー値が露出しないこと、app-only の道具がモデル向けの一覧に出ないこと。誤り時に入力値を消す最小修正は、必要なら独立した差分と Issue の根拠を示して検討する。実秘密・実 Gitea / token・Actions・正式 merge / publish・Mac build / sign は禁止。Host 候補が使えない場合は欠けた前提だけを即報する。別機能・不要な full 再試験は禁止。Linux の clippy / npm は 203 の TUI build 優先のため最小化する。
- 実施内容:
  1. 読み取りだけで状態を確かめた（worktree は `5f802b5` で clean）。
  2. board へ着手の即報（着手時刻、欠けた前提、必要工程、所要、終了条件）を 1 件送信した（broker の表示は `Message sent`）。
  3. JAI280-TUI（`21wegmiu`）へ照会を 1 件送信し、返信待ちを broker に登録した。照会の内容は 5 点: MCP Apps を実装した Host の path・branch・SHA と PR212 に入っているか、隔離して起動する手順、app-only の道具をモデル向けの一覧から除く実装の有無と場所、tools/call の引数を Host が書く先、iframe の sandbox 属性と Host が付ける CSP。
- 確認できた事実（手元の Host 候補、読み取りだけ）:
  - `superbash-bantou`: branch `r20-signing-keychain`、`3c1b59c`。直下は `service`・`tools`・`scripts` などで、Host（Tauri + Nuxt）の構成ではない。
  - `r5-bantou`: git の repository ではない。
  - `.scratch/bt-mcp/bantou`: branch `fix/jai-cap-mcp-136`、`39cc29fe`。`ext-apps`・`AppBridge`・`ui://`・`visibility` の検索（ts / vue / rs / json、node_modules などは除外）で、MCP Apps の実装らしい file は出なかった。未実装とは断定していない。
- 未実施・未検証（この追記の時点）:
  - 隔離済みの実 Host での 4 点確認は未着手。JAI280-TUI の返信が無く、Host の所在・起動手順・記録の保存先が未受領。
  - 合成の代役 Host での観測（追記11）は実 Host の確認の代わりにはならない。
  - 誤り時に欄の値を消す修正は未実装（指示では「必要なら独立差分で検討」）。
  - 追記12 の未実施の一覧と、追記16 の `mergeable` の食い違いは変わらない。
- 変更ファイル: この文書だけ。code の変更・試験の追加実行は無い。
- 再開の手順:
  1. `check_messages` で JAI280-TUI（`21wegmiu`）と board の返信を確かめる。照会と即報は送り直さない。
  2. Host の前提を受領したら、wt43 の superbash を隔離 Host へ合成の値（`fixture-fake-token-12345`、`http://127.0.0.1:9/`）だけで接続し、4 点を確かめる。Host の記録は合成の値を grep して露出を見る。
  3. Host に MCP Apps の表示が無い、または隔離して起動できない場合は、欠けた前提だけを board へ即報する（instructionId `bb-57lslx` への reply）。
  4. 4 点それぞれに 合格・不合格・未確認 と観測値を付けて board へ報告し、この文書へ追記する。
  5. 実秘密・実 Gitea / token・Actions・merge / publish・Mac build / sign は行わない。

## 2026-12-29 追記18: `5ca9509` の push と、board の指示 `bb-m1ko15`（Host 受入用の準備）の実施（最新の状態。追記17 の再開手順を置き換える）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78、draft）。この追記の前の origin と local は `5ca9509`（差 0/0、worktree は clean）。
- `5ca9509`: 登録の送信が失敗した時も秘密の欄（password）を消す修正（board の判断 `bb-2v524n` に対応）。通常の push で送った（`dbea46c..5ca9509`、force なし）。repo の Actions は無効（`enabled:false`）で、wt43 の tree に `.github/workflows` は無い。push 後の `gh run list` の先頭 2 件は 2026-12-26 の run のままだった。
- 受けた指示: bantou-board（`l5xjc8hf`、instructionId `bb-m1ko15`、発信者は sam-http と記載）。Host PR212 の 2 点（確認 UI の秘密の平文、app-only のモデル向け除外）は Host 担当が修正する。SB は既存の合成試験を再走せず、Host 受入に渡すダミー設定と 4 項目の検証コマンド・観測点を準備して Host 担当へ直接共有する。他の変更・実秘密・本番・Mac build・Actions は禁止。Host 修正後の結合実行は SB が担当する。
- JAI280-TUI（`21wegmiu`）からの共有:
  - 2026-12-28T19:04Z: 2 点は wt-parent で実装中（未 commit）。Superbash との実 Host 結合検証は未着手。
  - 2026-12-28T19:10Z（source と既存 script の読み取りで、実測ではないとの記載）: 接続は HTTP の MCP server だけ（stdio は UNSUPPORTED_TRANSPORT）。隔離手順は bantou 側 `.scratch/mca-183/accept` の `start-center3.sh`・`start-fixture3.sh`。既存 fixture に register_submit 相当は無い。画面（sandbox iframe）は Tauri の desktop だけが配り、desktop の起動には build が要る（未実行、要否を調査中）。質問: SB の http 起動 command、port、認証 header の要否、ダミー値の形、道具名。
- 実施内容:
  1. JAI280-TUI へ共有を送信済み（`Message sent` を確認）: 接続 URL の形（`http://<host>:<port>/mcp?repo=<owner>@<repo>`）、header `x-superbash-project: proj-a`、`XDG_STATE_HOME` による保存先の隔離、道具（`tools_list`・`register_tool`・`register_submit`）、画面（`ui://superbash/register?command=gitea`、欄は `url` と `token`）、ダミー値（`http://127.0.0.1:9/`、`fixture-fake-token-12345`）、4 項目ごとの期待結果と観測点。
  2. board へ `bb-m1ko15` と `bb-2v524n` の reply を送信済み（2 件とも `Message sent to bantou-board (l5xjc8hf)` を確認）。
- 確認できた事実: 既定の listen は `127.0.0.1:7391`（`packages/superbash/src/cli.rs` の `DEFAULT_HOST`・`DEFAULT_PORT`）。
- 未解決の前提:
  - 実 binary は `repo` を `https://github.com/{owner}/{repo}.git` から git fetch する（`packages/superbash/src/fetch.rs`）。合成試験（`tests/gitea_scope_e2e.rs`）は準備を代役にしているので、実 Host 結合には gitea の command を含む toolset の repo 指定が要る。どの repo を使うかは未確定。
  - 画面の表示に desktop の build が要る場合、Mac build 禁止との関係の判断が要る（board へ伝えた）。
- 未実施・未検証:
  - 実 Host での 4 項目は未実施。
  - JAI280-TUI の 19:10Z の質問への回答は送信済み（`Message sent to JAI280-TUI (21wegmiu)` を確認）。根拠は `cli.rs` と README の読み取りで、実測ではない。内容: 起動は `superbash [--host <host>] [--port <port>] [--sandbox]`、既定の待ち受けは `127.0.0.1:7391`、endpoint は `/mcp`、認証 header は不要（README に「認証は無い」。Host と Origin は loopback だけを通し、違えば 403）、道具名は `register_submit`。
  - この追記の commit・push の結果は、この文書には書いていない。`git log` と origin との差で確かめる。
- 変更ファイル: この文書だけ。code の変更・試験の実行は無い。
- 再開の手順:
  1. board への reply 2 件の送信結果（`Message sent`）を記録で確かめる。確認できた物は送り直さない。
  2. JAI280-TUI の質問への回答は送信済み。送り直さない。
  3. この追記を commit し、通常の push で PR 78 へ送る（Actions は無効）。
  4. Host 側 2 点の commit と SHA を待ち、toolset の repo 指定と desktop build の判断を得てから、ダミー値だけで 4 項目を実行し、項目ごとに 合格・不合格・未確認 と観測値を board へ報告する。
  5. 実秘密・実 Gitea / token・本番・Actions・merge / publish・Mac build / sign は行わない。

## 2026-12-29 追記19: bantou-board の指示 `bb-gau9lk`（scope 訂正）の記録（最新の状態。追記18 の再開手順 4 を置き換える）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78、draft）。この追記の前の origin と local は `c54bb4a`（差 0/0、worktree は clean）。
- 受けた指示: bantou-board（`l5xjc8hf`、instructionId `bb-gau9lk`、発信者は sam-http と記載、2026-12-28T19:24:25Z 送信）。本人による scope 訂正。共通 MCP モデル直結の proxy / adapter 改修と、直接 call 拒否の新仕様案は撤回。対象は、既存 #43 / PR 78 の合意済み実装、既存の MCP Apps 仕様、現在の Host 経路だけ。ダミー検証済みの結果と、実 Host 未実施・実秘密不可を区別して記録する。追加の実装・再試験・本番・Actions・Mac build・merge・publish はしない。Host 子C の既存画面修正と結合可能性を待ち、実 Host 未達は明示する。
- 実施内容: この追記と、board への reply 1 件（この追記と同じ回に送信。送信結果はこの文書には書いていない。記録の `Message sent` で確かめる）。code の変更・試験の実行・build は無い。
- 区別して記録する状態:
  - ダミー検証済み（合成の値と合成の代役 Host だけ。実 Host の確認の代わりにはならない）:
    - darwin の `cargo test` 全体: passed 169、failed 0（追記の記録どおり。行は「検証: darwin の `packages/superbash` で `cargo test` 全体」）。
    - Linux（203）の `cargo test` 全体: `5121b00` の archive で passed 170、failed 0（同じく記録どおり）。Linux の clippy と `npm test` は回していない。
    - 上の 2 件より後の commit（`5ca9509` を含む）に対する試験の結果は、この追記では確かめ直していない。追記18 とその前の記録を参照する。
  - 実 Host 未実施: 追記17 の 4 点（登録 UI の表示と submit、CSP の拒否、Host の記録にダミー値が露出しないこと、app-only の道具がモデル向けの一覧に出ないこと）は、実 Host では 1 点も実行していない。合格・不合格のどちらでもなく未確認。
  - 実秘密不可: Host が `register_submit` の引数を記録・redaction するか、app-only の visibility を守るかが実 Host で確かめられるまで、実秘密は送らない（追記4 から変わらず）。
- scope 訂正の反映:
  - SB 側は、直接 call 拒否と proxy / adapter 改修を実装していない。確認の対象にもしない。4 点の定義は追記17 のまま（app-only は「モデル向けの一覧に出ないこと」まで）。
  - JAI280-TUI が 2026-12-28 に共有した Host 側の作業には「直接呼出しの拒否」が含まれていた。その扱いは Host 側と board の間の事項で、SB からは指示していない。
- 未実施・未検証: 実 Host での 4 点。追記18 に書いた 2 件（toolset の repo 指定、画面の表示に desktop の build が要る場合の Mac build 禁止との関係）は判断を受け取っていない。
- 変更ファイル: この文書だけ。
- 再開の手順:
  1. `check_messages` で board と JAI280-TUI（`list_peers` で現在の peer id を確かめる）の連絡を確かめる。`bb-gau9lk` への reply は送り直さない。
  2. Host 子C の既存画面修正と、結合できるかどうかの連絡を待つ。SB から追加の実装・再試験は始めない。
  3. 結合の実行を指示された場合だけ、ダミー値（`fixture-fake-token-12345`、`http://127.0.0.1:9/`）で追記17 の 4 点を実行し、項目ごとに 合格・不合格・未確認 と観測値を board へ報告する。
  4. 実秘密・実 Gitea / token・本番・Actions・merge / publish・Mac build / sign は行わない。

## 2026-12-29 追記20: 既存 toolset 候補 `agent-hand/superbash-bantou` の manifest の読取確認（最新の状態。追記19 の再開手順に追加する）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78、draft）。この追記の前の origin と local は `2f18bba`（差 0/0、worktree は clean）。
- 受けた指示（sam-http、2026-12-28T19:25Z）: 既存 toolset 候補はユーザー指定済みの `agent-hand/superbash-bantou`（既存 0.1.1 系）。既存 repo の manifest に gitea command があるかを読取確認だけ行う。無ければその事実だけ記録し、新 repo・command 改修はしない。Mac dev build は本人例外未承認、Host 未達のまま保全。追加実装・新しい実試験なし。
- 実施内容: `gh api` の読み取りだけ（repo 情報、tags、releases、branches、tree、`.manifest/toolconfig.json`）。clone・書き込み・build・試験はしていない。
- 確認できた事実:
  - repo は public、archived ではない。default branch は `main`（head `f1445ef`、2026-12-22T15:23:56Z）。
  - tag と release は `v0.10.0-rc.1`（`a134bb0`、prerelease）の 1 件だけ。0.1.1 に一致する tag・release は見えなかった。branch は一覧の先頭 20 件だけを見ており（全件は未確認）、その中に 0.1.1 を含む名前は無い。
  - `.manifest/toolconfig.json` に gitea command はある。`main`: version 0.9.0、`v0.10.0-rc.1`: version 0.10.0-rc.1。どちらも `gitea repo create` と `gitea release create` を持つ。top-level の command は `main` で macbuild・npm・github・gitea・release。
  - どちらの ref の manifest にも `register`（登録画面の宣言）を持つ command は、どの階層にも無い（`"register"` を含む行は 0）。manifest の説明では、gitea の token は実行時に `git credential fill` で引く。
- 未確認: 「既存 0.1.1 系」がどの ref・package を指すか。登録画面の宣言が無い manifest に対する superbash の登録画面の実際の挙動（実行していない）。
- 変更ファイル: この文書だけ。code・試験・build の変更や実行は無い。
- 状態の区別（追記19 から変更なし）: ダミー検証済み（合成値と代役 Host だけ）／実 Host 未実施（追記17 の 4 点はすべて未確認）／実秘密不可。Mac dev build は未承認で、実行していない。
- 残作業・阻害要因: Host 側の画面修正と結合可否の連絡待ち。既存 repo の manifest に登録画面の宣言が無いことと、0.1.1 系の ref が見当たらないことの扱いは、sam の判断待ち（新 repo・command 改修は指示により行わない）。
- 次に再開する手順: 1) `check_messages` で sam-http・bantou-board・JAI280-TUI の連絡を確認する。2) 指示が無い限り、実装・試験・build・結合は行わない。3) 結合の実行を指示された場合は追記18 の手順 4 から。

## 2026-12-29 追記21: sam-http の指示により追加作業を停止（最新の状態。追記20 の「sam の判断待ち」を置き換える）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78、draft）。この追記の前の origin と local は `25f2826`（差 0/0、worktree は clean）。
- 受けた指示（sam-http、2026-12-28T19:29:49Z）: 0.1.1 の ref の確認は不要。既存の main と rc の manifest に gitea があり register が無いことを事実として記録する。別 repo や command の追加はしない。`bb-8eoq8y`（PR 78 と次期作業の進捗・配布見込みの報告）は報告済みなので最終 reply で完了を記録する（配布そのものは完了としない）。実 Host 結合の `bb-57lslx` は未達で、Host 候補・承認待ち。追加作業を止めて結果を報告する。
- 確認できた事実（追記20 の読取結果。新しい確認はしていない）: 既存 repo の `main`（version 0.9.0）と `v0.10.0-rc.1` の `.manifest/toolconfig.json` には gitea command があり、どちらにも `register`（登録画面の宣言）を持つ command は無い。
- 判断の確定: 0.1.1 の ref は確認しない。別 repo の作成と command の追加は行わない。
- 状態の区別（追記19・20 から変更なし）: ダミー検証済み（合成値と代役 Host だけ）／実 Host 未実施（追記17 の 4 点はすべて未確認）／実秘密不可。Mac dev build は未承認で、実行していない。
- `bb-8eoq8y`: 報告は完了。配布（正式 release）は未完了。
- `bb-57lslx`: 未達。実 Host での結合は 1 件も実行していない。Host 側の候補と承認を待つ。
- 変更ファイル: この文書だけ。code・試験・build の変更や実行は無い。
- 未実施: board への最終 reply 2 件（`bb-8eoq8y`、`bb-57lslx`）は、この追記の push の後に送る。送信の結果はこの文書に記録していないので、再開時に会話の記録で確かめる。
- 残作業・阻害要因: Host 側の画面修正（確認 UI での秘密の非表示、app-only の道具の除外）と結合可否の連絡、および承認。
- 次に再開する手順: 1) `check_messages` で sam-http・bantou-board・JAI280-TUI の連絡を確認する。2) 最終 reply 2 件の送信の記録を確かめる。3) 指示が無い限り、実装・試験・build・結合は行わない。4) 結合の実行を指示された場合は追記18 の手順 4 から。

## 2026-12-29 追記22: 最終 reply の送信と bb-ycniyv の終了（最新の状態。追記21 の「未実施: 最終 reply 2 件」を置き換える）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78、draft）。この追記の前の origin と local は `058837e`（差 0/0、worktree は clean）。board と sam-http への報告に書いた head はこの `058837e`。
- 実施内容（送信だけ。いずれも送信成功の応答まで確認し、相手側の開封は確認していない）:
  - board へ `bb-8eoq8y` の最終 reply を送信。内容: 報告は完了、配布（正式 release）は未完了。
  - board へ `bb-57lslx` の最終 reply を送信。内容: 未達。実 Host での結合は 1 件も実行していない。
  - sam-http へ結果報告を送信。
  - board から指示 `bb-ycniyv`（from sam-http、2026-12-28T19:43:01Z）を受信。内容: `bb-57lslx` の終了報告の整理だけ。toolset repo の追加指定の判断は不要（既存の事実記録で終了）。Mac desktop build の判断も現在不要（未承認・実行なし・実 Host 結合は未達停止）。旧 2 質問は撤回済み。追加の実装・試験・build・配布は一切しない。
  - board へ `bb-ycniyv` の最終 reply を送信。内容: 両質問は判断不要、実結合未達停止。
- 状態の区別（追記19〜21 から変更なし）: ダミー検証済み（合成値と代役 Host だけ）／実 Host 未実施（追記17 の 4 点はすべて未確認）／実秘密不可。Mac dev build は未承認で、実行していない。
- 変更ファイル: この文書だけ。code・試験・build の変更や実行は無い。
- 未実施・未確認: 実 Host 結合、正式 release、送信した reply の開封確認。
- 残作業・阻害要因: 現時点で自分側の残作業は無い。実 Host 結合は Host 側の候補・承認と画面修正の連絡が来るまで停止。
- 次に再開する手順: 1) `check_messages` で連絡を確認する。2) 指示が無い限り、実装・試験・build・結合・配布は行わない。3) 結合の実行を指示された場合は追記18 の手順 4 から。

## 2026-12-29 追記23: sam-http の指示（0.6.0 の配布実績の照合と次版の手順）への報告 2 件と、欠けた前提の照会（最新の状態。追記22 の後の状況）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78、draft）。この追記の前の worktree は clean、origin との差は 0/0。
- 受けた指示（sam-http `p7e45uq8`、2026-12-28T22:35:10Z）: 0.6.0 は以前の正式 npm 配布実績を registry で照合し、GitHub の release / tag が未作成なら現状を明記する。0.6.0 は上書きせず、次版の正式 npm と必要な artifact の手順を確定する。既存の合成試験の再走は不要で、Host との隔離結合・最小修正を先に進める。Host の正規 dev 確認は 21 担当に許可済み。Mac の正式 build / sign は禁止。
- 訂正（同、22:35:24Z）: 正式 build / 配布は 203 の既存正規経路のみ（103 は誤記）。
- 実施内容（読み取りと送信だけ。code の変更・build・pack・公開・試験の実行は無い）:
  1. sam-http へ報告を送信した（22:36Z 頃、broker の表示は `Message sent`）。内容: npm の 5 package（superbash・superbash-darwin-arm64・superbash-darwin-x64・superbash-linux-arm64・superbash-linux-x64）とも versions に 0.6.0 があり、dist-tags の latest は 0.6.0。公開時刻は 2026-12-28 09:20:05Z〜09:41:37Z。GitHub の remote の tag は v0.5.0 だけ、release の一覧も 0.5.0 だけで、v0.6.0 の tag と release は未作成。origin/main と PR 78 の branch の `packages/superbash/Cargo.toml` と `npm/` の 5 つの `package.json` は全て 0.6.0。PR 78 は OPEN・draft・MERGEABLE、head `7a01fc5`。
  2. 0.6.0 の経路を作業記録と sha256 で確かめ、sam-http へ続報と照会を送信した（22:40Z 頃、broker の表示は `Message sent`）。
- 確認できた事実（0.6.0 の経路）:
  - build: 実行 file 4 種は 203（ssh の Host 名 `proa1706`）の専用 root `~/sb74-xbuild` で build した記録がある。darwin 2 種は commit `e5a3d27`・rustc 1.100.0・zig 0.17.1 の `cargo zigbuild --release --locked`、linux 2 種は `build-linux-v2.sh`（source `e5a3d27`）。scp で手元の `.scratch/sb-release/x1100-v2`・`linux-v2` へ写した file の sha256 は、`v2-pack/stage` の 4 file と一致した。
  - pack と公開: 手元の mac（`MacBook-Pro2023.local`）の `.scratch/sb-release/v2-pack` で行った記録がある（公開は `publish-060-v2.sh`、npm の既存 login。`--execute` と `--verify` が終了 0 の記録）。
  - 指示と訂正の本文に「203 の既存正規経路」の定義は無い。origin/main の `docs/handoff*.md` にも 0.6.0 の build 経路の記述は無い。
- sam-http へ送った次版の手順の案（未確定）: (a) 版番号を 0.6.0 より上へ上げる（番号は未決定） (b) 203 の `~/sb74-xbuild` の新しい directory で対象 commit を 4 target build し sha256 を記録 (c) `stage-npm.mjs`・`pack-check.mjs` で 5 tarball を作り照合 (d) npm へ公開し registry と照合 (e) GitHub の tag・release。
- 照会中（欠けた前提、回答は未受領）: (c) の pack と (d) の npm 公開を 0.6.0 と同じく手元の mac で行うことが「203 の既存正規経路」に含まれるか、それとも 203 上で行うか。203 に npm の login があるかは未確認。
- 未実施・未検証:
  - 次版の版番号の決定、build・pack・公開、GitHub の tag・release の作成（v0.6.0 も未作成のまま）。
  - 案 (a)〜(e) と `docs/verification.md` の 5 章・7 章との照合。
  - PR 78 の merge。
  - Host との隔離結合の 4 点受入（1 件も未実行。JAI280-TUI `21wegmiu` へ submit の仕組み・CSP・起動方法は回答済みで、Host 側 2 点の commit SHA と実行可能時刻は未受領）。
- 変更ファイル: この文書だけ。
- 再開の手順:
  1. `check_messages` で sam-http と JAI280-TUI の返信を確かめる（peer id は `list_peers` で確かめる）。報告 2 件と照会は送り直さない。
  2. sam-http が pack・公開の host を回答したら、案 (a)〜(e) を `docs/verification.md` の 5 章・7 章と照合して手順を確定し、sam-http へ送る。build・pack・公開は指示があるまで実行しない。
  3. Host 側の commit SHA と実行可能時刻を受領したら、追記17 の再開手順 2〜4 のとおり合成の値だけで 4 点を確かめる。
  4. 0.6.0 は上書きしない。Mac の正式 build / sign、実秘密の使用は行わない。

## 2026-12-29 追記24: Host 結合用 fixture の作成・実測と JAI280-TUI への引渡し（最新の状態。追記23 の「Host との隔離結合」の項を更新する）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78、draft）、HEAD `35e47ea`。この追記の前の worktree は clean、origin との差は 0/0。
- 実施内容（2026-12-28T23:03Z〜23:06Z。code・試験 code の変更、build、pack、公開は無い）:
  1. 主 repo の `.scratch/sb-release/host-fixture/`（git の管理外）に Host 結合用の script を作った。既存の実行 file `wt43/target/debug/superbash` と `tests/fixtures/register-tools` を使い、127.0.0.1 だけで待ち受ける（既定 port 17391、保存先は `host-fixture/run/` だけ）。
  2. curl で直接（Host なし）実測した。
  3. JAI280-TUI（`21wegmiu`）へ一式の案内（23:05Z 頃）と、合成値の訂正（23:06Z 頃）を送った。broker の表示はどちらも `Message sent`。
- file と SHA-256:
  - `start.sh` 76422a2d525899de548f0c987408c7ac7990dc475bbdb2ea3e6be924457cf4a7
  - `verify.sh` b1a296df59b0ce49cb96ea0c67a3d7b4565adbaa88fad3ea9f57af54ff1f5038
  - `verify-submit.sh` 261951501016d3005b43588840a85540e839f0fa507ae4eaea374e8152d61528（失敗経路の合成値）
  - `extract.py` ec2b5a893965a2421f0ba5538727f154ff909dea1d8105036dfbe7d6fea45a7b
  - `verify-submit-ok.sh` c8ba6ca70c29aef391385c52db8878ed6eb89fda212824f707d4fb2bbe91cf05（成功経路の合成値）
  - 実行 file `wt43/target/debug/superbash` dbd7a48a354a15b5ce0bc974c75a10c7738f8cf149f69e343030d2617160409a（`start.sh` が起動前に照合する）
- 確認できた事実（SB 側の実測、Host なし）:
  - 起動して `superbash: listening on http://127.0.0.1:17391/mcp` が出る。SIGTERM で止まり、port は解放される。
  - `register_tool` が `ui://superbash/register?command=<name>` を返す。固定 App `ui://superbash/register` の CSP の meta は `default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; form-action 'none'; base-uri 'none'`。
  - Origin が loopback 以外の initialize は 403。
  - `register_submit`（command `dummy-ready`）: `account=synthetic-account`・`token=synthetic-token-0001` で `ok:true, exit_code:0`、応答に token は 0 件。それ以外の値（例 `fixture-account` / `fixture-fake-token-12345`）は `isError:true, exit_code:3`。これは fixture の `tools/noop-cli/main.js:25` の仕様どおり。
  - `account` を空にすると `必須の欄が空: account`。`dummy-blocked` への送信は `この画面は送信を宣言していない`。
  - 失敗経路の token は `run`・`start.out`・`start.err` に 0 件。成功経路の token が `run/` で一致するのは fixture の `main.js` の複製 2 件（比較用の定数）だけ。
- JAI280-TUI の状況: 1 通目の受領の返信あり（23:05:50Z。SHA の照合と script の読み取りをこれから行う、fixture は未起動、という内容）。訂正（2 通目）への返信は未受領。
- 未実施・未検証:
  - 実 Host での 4 点受入（登録 UI の表示と submit、iframe 内の CSP の効き、Host の記録への非露出、app-only の道具が model 向け一覧に出ないこと）。1 件も未実行。
  - `verify.sh` が出す tools/list の `_meta` の内容は、この追記では結果を書き写していない（必要なら再実行して確かめる）。
  - 追記23 の未実施項目（次版の版番号・build・pack・公開、tag・release、PR 78 の merge、pack・公開の host の照会への回答）は変わらず。
- 変更ファイル: この文書だけ。`host-fixture/` は git の管理外。
- 再開の手順:
  1. `check_messages` で JAI280-TUI と sam-http の返信を確かめる（peer id は `list_peers` で確かめる）。案内と訂正は送り直さない。
  2. JAI280-TUI から 4 点の結果か詰まった点が来たら、SB 側の原因なら最小の修正を PR 78 に入れ、合成値だけで再実測する。
  3. 配布済みの 5 file は内容を変えない（SHA を伝えてあるため）。変えるときは別名の file を足し、SHA を伝える。
  4. fixture を同時に 2 つ起動しない（`run/` を共有する）。0.6.0 は上書きしない。Mac の正式 build / sign、実秘密の使用は行わない。

## 2026-12-29 追記25: JAI280-TUI の受領と SHA 照合の返信（最新の状態。追記24 の「訂正（2 通目）への返信は未受領」を置き換える）

- worktree: `.scratch/sb-release/wt43`、branch: `feature/sb-credentials`（PR 78、draft）。この追記の前の HEAD は `18f2f68`（追記24 の commit、push 済み）、worktree は clean、origin との差は 0/0。
- 実施内容: `check_messages` の読み取りだけ。code の変更、build、fixture の起動、送信は無い。
- 確認できた事実（JAI280-TUI `21wegmiu` の返信、2026-12-28T23:06:44Z と 23:08:25Z）:
  - 合成値の訂正を受領した。成功経路の値と失敗経路の値の区別、3 点目の判定条件を了解した、という内容。
  - 実物の SHA-256 は案内の 5 件（`start.sh`・`verify.sh`・`verify-submit.sh`・`extract.py`・`wt43/target/debug/superbash`）と一致し、`verify-submit-ok.sh` も一致した、という内容（照合は JAI280-TUI 側の報告で、こちらでは再確認していない）。
  - fixture の起動と 4 点の検証は未実施。保存先と port 17391 の空きを確かめてから 1 つだけ起動する、という内容。
- 未実施・未検証: 追記24 と同じ（実 Host での 4 点受入は 1 件も未実行。追記23 の未実施項目も変わらず。sam-http への pack・公開の host の照会は回答未受領）。
- 変更ファイル: この文書だけ。
- 残作業・阻害要因: 自分側で今進められる作業は無い。JAI280-TUI の 4 点の結果と sam-http の回答を待っている。
- 再開の手順: 追記24 の再開の手順 1〜4 のとおり。JAI280-TUI が fixture を起動する予定なので、こちらからは port 17391 で fixture を起動しない。

## 2026-12-29 追記26: PR 78 の merge、0.7.0 の 203 正式 build・pack・dry-run（公開は保留。最新の状態。追記23〜25 の「次版の版番号・build・pack、PR 78 の merge は未実施」を置き換える）

- branch: この追記は `docs/handoff-070-pack`（`origin/main` `4314431` から作成）。`feature/sb-credentials`（PR 78、head `ed7c359`）は main へ merge 済み。
- 受けた指示（sam-http）: 正式 build / 配布は 203 の既存正規経路だけ（103 は誤記との訂正あり）。203 の `~/sb74-xbuild` で 4 target を build し、SHA を照合して Mac で pack。その後の指示で、公開はせず dry-run と registry の確認までに止める。
- 実施内容と確認できた事実（道具の出力で確認）:
  - PR 78 は MERGED。merge commit `4314431`、mergedAt 2026-12-28T23:48:51Z。`origin/main` の `packages/superbash/Cargo.toml` は 0.7.0。merge 前の head `ed7c359` で、toolchain 1.100.0 の fmt・clippy・test は終了 0（passed=169、failed=0）。独立 review の判定は「merge 可」。
  - 203（`proa1706`）の `~/sb74-xbuild`: source は `git archive 4314431` を `src/superbash-4314431/` へ展開。`build-darwin-070.sh`・`build-linux-070.sh` は前版 `build-*-v2.sh` の path だけを置き換えた写し（`target-070`・`logs-070`）。2026-12-28T23:51:32Z に開始し、4 target（aarch64-apple-darwin、x86_64-apple-darwin、x86_64-unknown-linux-gnu、aarch64-unknown-linux-gnu）とも rc=0。出力は `run-070.out`。既存の v2 の物は上書き・削除していない。
  - 4 binary を手元へ取り、203 側の sha256 と一致を確かめた（一覧は下の `BIN-SHA256-203.txt`）。
  - 署名: repo の docs・npm・scripts と 203 の build script に署名の手順は無い。0.7.0 の darwin-arm64 には LC_CODE_SIGNATURE があり、darwin-x64 には無い。手元の前版 0.6.0 の stage は darwin-arm64 が adhoc・linker-signed、darwin-x64 は未署名で、同じ形。Developer ID 署名・公証の要否は未確認。
  - 手元（Mac）の `.scratch/sb-release/v070-pack/`（git の管理外）で stage・pack-check・pack を行い、tarball 5 件を作った（`stage.log`・`pack-check.log`・`pack.log`、sha256 は下の `SHA256SUMS-070.txt`）。
  - registry（`https://registry.npmjs.org/`）: 5 package とも `0.7.0` は終了 1・`E404`、latest は 0.6.0。`npm whoami` は `tamamushi`。`npm publish --dry-run --access public` は 5 件とも終了 0。dry-run の後も 5 件とも E404。dry-run の成功は認証と公開権限を保証しない。
  - 0.6.0 の tarball との比較: 5 package とも file 一覧は同じ。`package.json` の差は version と、本体の optionalDependencies 4 件の 0.6.0→0.7.0 だけ。
  - #43 の本文: 終了条件 3 に「実運用相当 Host 受入」がある。issue の state は CLOSED。
  - 上の結果は sam-http（`p7e45uq8`）へ pull で報告済み（build 途中の報告と dry-run の結果の 2 通）。公開の可否の回答は、この追記の時点で未受領。
- 未実施・未検証:
  - npm への公開、公開後の registry 照合（`docs/verification.md` 7 の block）、0.7.0 の tag・Release。どれも行っていない。
  - 実 Host での 4 点受入は 1 件も未実行（追記24・25 のまま）。
  - `npm owner ls` の結果は、この追記には書き写していない（公開の直前に 5 package で取り直す）。
- 変更ファイル: この文書だけ。203 の `~/sb74-xbuild` に `src/superbash-4314431*`・`build-*-070.sh`・`target-070/`・`logs-070/`・`run-070.out` を足した。手元の `.scratch/sb-release/v070-pack/` は git の管理外。
- 残作業・阻害要因: 公開は sam-http の指示で保留中。指示が来るまで公開・tag・Release は行わない。
- 再開の手順:
  1. `check_messages` で sam-http の回答を確かめる（peer id は `list_peers` で確かめる）。dry-run の報告は送り直さない。
  2. 公開の指示が来たら、`docs/verification.md` 7 のとおりに行う。直前に tarball 5 件の sha256 を `SHA256SUMS-070.txt` と照合し、5 package の E404、`npm whoami`、`npm owner ls` を取り直す。順番は OS・CPU の 4 つが先、本体 `superbash` が最後。全部に `--registry https://registry.npmjs.org/` を付ける。
  3. 受理の表示の後に E404 が続いても公開をやり直さない。見えるまで読み取りで待ち、5 件の照合が通ってから tag `v0.7.0`（`4314431`）と Release を作る。
  4. tarball と 203 の binary は作り直さない（SHA を報告済み）。0.6.0 の物は上書きしない。
- 203 の binary の sha256（`v070-pack/BIN-SHA256-203.txt` の写し）:

```
b686072d5955afee49e9af4199d5641a6c2dd4c5dd87a91d184b4061bbc48e25  bins/aarch64-apple-darwin/superbash
f6ba19f1e87e9c0130d56da470d8d1edb4c1cbb65b9cd4f0ff8ac599f1b29e92  bins/aarch64-unknown-linux-gnu/superbash
98e7dba46be27088bbafa01ba0fae269847004cb4201bba39c0019f771e6b1f6  bins/x86_64-apple-darwin/superbash
296c7968e1c431035aa8d029d52f47b6ef3ad4355dbc16bb6f6b4e48257a50ce  bins/x86_64-unknown-linux-gnu/superbash
```

- tarball の sha256（`v070-pack/SHA256SUMS-070.txt` の写し）:

```
404884f2db6bec728ff3bb60efc51f359a8de6354dab59a1dfa0da3825322919  superbash-0.7.0.tgz
f0c0fb3f2ad2eae3f8f64b647b4d82492adbab5d0dfc979570a8ba075d54e3f2  superbash-darwin-arm64-0.7.0.tgz
4449e94872d4ec6cea0a353aebdd940041b6a65fa029f3f42e06708189c3383d  superbash-darwin-x64-0.7.0.tgz
3080787ac582ab5891d34e13a25f78ee6fb3183d4ae837c50628b944bd999ecd  superbash-linux-arm64-0.7.0.tgz
03fb139446d6e52383bf29cab7d4ffdcee6a2fce5d29a476abd6b10888dde8e7  superbash-linux-x64-0.7.0.tgz
```

## 2026-12-30 追記27: sam-http の状況照会への回答（調査のみ。最新の状態。追記26 の未実施項目は変わらず）

- branch: `docs/handoff-070-pack`。code・設定・配布物の変更なし。
- 受けた指示（sam-http `p7e45uq8`、2026-12-30T11:53:00Z）: 正式配布済みの版、203 と Mac の実配置、0.7.0 候補との差と配備ブロッカーを、読み取りだけで確認して報告。新規 build・設定変更・配布・切替・再試験は禁止。
- 確認できた事実（2026-12-30 11:53Z 頃の読み取り）:
  - npm registry: 5 package とも latest は 0.6.0。`superbash@0.7.0` は E404。
  - GitHub: tag と Release は `v0.5.0` だけ見えた。main は `4314431`。
  - 203: `superbash.service` が npx の `superbash@0.5.0`（linux-x64）を 127.0.0.1:7391 で稼働（12/23 20:14 起動、toolset は `superbash-bantou#v0.10.0-rc.1`）。`~/sb74-xbuild/target-070` に 0.7.0 の 4 binary がある。
  - Mac: global 導入なし。npx cache は 0.4.2。動いているのは wt43 の debug build（127.0.0.1:17391、12/29 08:08 起動）だけ。
- 未測定: 203・Mac の endpoint を実際に利用している client（接続元・利用 log）。
- 配備ブロッカー: npm 公開・tag・Release は指示により保留。実 Host の 4 点受入は 1 件も未実行。Developer ID 署名・公証の要否は未確認。203 の service を 0.7.0 へ切り替える指示は未受領。
- 報告: 上の内容を sam-http へ pull で送った。
- 変更ファイル: この文書だけ。試験の実施なし。
- 再開の手順: 追記26 の再開の手順 1〜4 のまま。指示が来るまで公開・tag・Release・切替は行わない。

## 2026-12-30 追記28: #43 が閉じた経緯・4 項目・合成 fixture の照会への回答（調査のみ。最新の状態。追記26・27 の未実施項目は変わらず）

- branch: `docs/handoff-070-pack`。code・設定・配布物の変更なし。build・試験・fixture の起動なし。
- 受けた指示（sam-http `p7e45uq8`、2026-12-30）: #43 を close した経緯、4 項目、合成 fixture の経路・手順、最小残件を読み取りで報告する。
- 確認できた事実（`gh` とこの文書の読み取り）:
  - #43 は CLOSED、closedAt 2026-12-28T23:48:52Z、stateReason は COMPLETED。PR 78 の本文に `Closes #43` があり、PR 78 の mergedAt は 23:48:51Z（`4314431`）。時刻と本文から merge に伴う自動 close と見ている。close の操作者は確かめていない。
  - #43 の本文の終了条件 1〜4 の checkbox は全て未チェック。条件 3 に「実運用相当Host受入」がある。終了条件を確かめて閉じた記録は無い。
  - 4 項目（登録 UI の表示と submit、iframe 内の CSP の効き、Host の記録への非露出、app-only の道具が model 向け一覧に出ないこと）は、実 Host では 1 件も未実行。
  - 合成 fixture の場所・endpoint・合成値は追記24 のとおり（`.scratch/sb-release/host-fixture/`、`http://127.0.0.1:17391/mcp`）。JAI280-TUI の最後の連絡は追記25（SHA 一致、起動と 4 点は未実施）で、その後の結果は未受領。
- 未確認: 127.0.0.1:17391 で動いている wt43 の debug build（追記27）を誰が起動したか、Host が接続したか。
- 報告: 上の内容と最小残件を sam-http へ pull で 1 通送った（送信結果は作業記録の `Message sent` で確かめる。この文書には結果を書いていない）。#43 を reopen するか、Host 受入を別 Issue で追うかの判断を仰いだ。
- 最小残件: (a) Host 側 2 点修正の commit SHA と実行可能の連絡（未受領） (b) 画面表示に desktop build が要る場合の Mac dev build の可否 (c) ダミー値だけで 4 点を実行し、項目ごとに 合格・不合格・未確認 を報告。
- 未実施・未検証: 追記26・27 と同じ（npm 公開、registry 照合、tag・Release、203 の切替、実 Host の 4 点、Developer ID 署名・公証の要否）。#43 の reopen もしていない。
- 変更ファイル: この文書だけ。
- 再開の手順:
  1. `check_messages` で sam-http と JAI280-TUI の返信を確かめる（peer id は `list_peers` で確かめる）。この報告は送り直さない。
  2. #43 の扱い（reopen か別 Issue か）は指示が来てから行う。
  3. 公開の指示が来たら追記26 の再開の手順 2〜4 のとおり。4 点の実行の指示が来たら追記24 の再開の手順のとおり。

## 2026-12-30 追記29: 仕様訂正の受領（app-only tool の model 向け一覧からの除外は撤回。調査・実装なし。最新の状態）

- branch: `docs/handoff-070-pack`。code・設定・配布物の変更なし。build・試験・fixture の起動なし。
- 受けた指示（sam-http `p7e45uq8`、2026-12-30T12:08:35Z 送信）: 光部さんの明示による仕様訂正。app-only tool を model 向け一覧から除外することは本人未合意。#43 の受入 4 項目のうち、この除外条件は合意済みとして扱わず撤回する。Host 側にも停止指示済みと記載。実装変更・試験・仕様追加・配布・切替はしない。残りの既存合意済みの合成登録・秘密非露出経路の引継ぎだけ行い、受領報告の後に終了する。
- この訂正で変わる読み方（これより上の追記は古い状態として読む）:
  - 追記17 以降の「実 Host の 4 点受入」のうち、「app-only の道具が model 向けの一覧に出ないこと」は受入条件から外れる。残るのは 3 点（登録 UI の表示と submit、iframe 内の CSP の効き、Host の記録へのダミー値の非露出）。この 3 点が合意済みかどうかの個別の確認は、この指示には書かれていない。
  - 追記18 の「Host PR212 の 2 点」のうち、app-only の model 向け除外は Host 側で停止と記載されている（Host 側の実際の状態は未確認）。
  - Superbash 側の code は変えていない。main `4314431` には `register_submit` を app-only（`_meta.ui.visibility` が `["app"]`）とする実装が入ったままである。これを残すか直すかの指示は受けていない。勝手に変えない。
- 実施内容: 指示の受領と、この追記だけ。
- 未実施・未検証: 追記26・27・28 と同じ（npm 公開、registry 照合、tag・Release、203 の切替、実 Host での受入、Developer ID 署名・公証の要否、#43 の reopen）。0.7.0 は pack と dry-run まで。
- 変更ファイル: この文書だけ。
- 再開の手順:
  1. `check_messages` で sam-http の指示を確かめる（peer id は `list_peers` で確かめる）。指示が無い間は実装・試験・公開・切替をしない。
  2. 既存合意済みの合成登録・秘密非露出経路の内容は、追記28 と、それより上の該当の追記（入力値の経路の読み取り確認、Linux の bwrap での確認、probe の結果）を読む。
  3. 公開の指示が来たら追記26 の再開の手順 2〜4 のとおり。実 Host の受入の指示が来たら、上の 3 点だけを対象に追記24 の再開の手順を読み替える。

## 2026-12-30 追記30: 追加訂正の受領（`register_submit` への `visibility:["app"]` の付与・使用そのものが未合意。現状は保全。調査・実装なし。最新の状態）

- branch: `docs/handoff-070-pack`。code・設定・配布物の変更なし。build・試験・fixture の起動なし。
- 受けた指示（sam-http `p7e45uq8`、2026-12-30 12:10Z ごろ受信。追記29 の仕様訂正への追加訂正）: `register_submit` に `visibility:["app"]` を付けて使うこと自体が未合意。これを前提にした試験・実装・公開はしない。現状は保全する。追加実装は指示されていない。原文は作業記録（セッション履歴の 2026-12-30T12:10:42Z の `check_messages` の結果）にある。
- この訂正で変わる読み方（追記29 の該当箇所を置き換える）:
  - 追記29 は「model 向け一覧からの除外」だけを撤回と書いた。追加訂正により、`register_submit` へ `visibility:["app"]` を付けること・使うこと自体が未合意の扱いになる。
  - main `4314431` と 0.7.0 の pack 済みの成果物には、この未合意の付与が入ったままである（追記29 に記載のとおり。この追記では読み直していない）。保全の指示なので、取り除く変更も、これを前提にした試験・公開もしていない。
  - したがって 0.7.0 は、この点の扱いが決まるまで公開しない。公開・tag・Release・203 の切替は、明示の指示があるまで行わない。
  - 実 Host の受入（追記29 の残り 3 点）も、app-only の付与を前提にした確認は行わない。
- 実施内容: 指示の受領と、この追記だけ。
- 未実施・未検証: 追記26〜29 と同じ（npm 公開、registry 照合、tag・Release、203 の切替、実 Host での受入、Developer ID 署名・公証の要否、#43 の reopen）。`visibility` の付与を残すか外すかの判断と、その実装も未実施（指示なし）。
- 変更ファイル: この文書だけ。
- 再開の手順:
  1. `check_messages` で sam-http の指示を確かめる（peer id は `list_peers` で確かめる）。指示が無い間は実装・試験・公開・切替をしない。
  2. `visibility` の付与の扱い（残す・外す）の指示が来たら、`git grep -n visibility origin/main -- packages/superbash/src` で付与箇所を確かめてから着手する。外す場合は 0.7.0 の pack をやり直す必要がある（追記26 の手順）。
  3. 既存合意済みの合成登録・秘密非露出経路の参照先は追記29 の再開の手順 2 のとおり。

## 2026-12-30 追記31: 203 の 0.5.0 から 0.6.0 への配備可否の照会への回答（調査のみ。最新の状態。Host 0.7.0 受入とは切り離した件）

- branch: `docs/handoff-070-pack`。code・設定・配布物の変更なし。203 への接続なし。build・試験・service の操作なし。
- 受けた指示（sam-http `p7e45uq8`、2026-12-30T12:21:58Z 送信）: 公開済み 0.6.0 と 203 で稼働中の 0.5.0 の配備差分を、Host 0.7.0 受入と切り離して整理する。出力は (1) 0.6.0 配備可能か (2) 実行担当・コマンド・順序 (3) 最短所要 (4) 不足。service の停止・設定変更・権限変更・新規配備・publish・Actions・0.7.0 の変更・無用な試験は禁止。
- 確認できた事実（既存の記録と読み取りだけ）:
  - npm: `superbash@0.6.0` は registry に在る（`npm view` で version と tarball を確認）。
  - 203 の unit（`.scratch/ts-a/issue25-release-deploy-050.md` の 12/24 の記録）: user unit `~/.config/systemd/user/superbash.service`。`ExecStart=/usr/bin/npx -y superbash@0.5.0 --host 127.0.0.1 --port 7391 github:agent-hand/superbash-bantou#v0.10.0-rc.1`、`WorkingDirectory=%h/.local/share/superbash/work`、`Restart=on-failure`。実行 user は `vagrant`（非 root）。sudo は使っていない。linger は yes。
  - 同じ記録の戻し方: `systemctl --user disable --now superbash.service` → unit file を削除 → `systemctl --user daemon-reload`。これは新規配備の取り消しで、版の更新の手順ではない。
  - toolset: `agent-hand/superbash-bantou` の `v0.10.0-rc.1` にも既定 branch にも `.superbash.json` は無い（`gh api` で 404）。`.manifest/toolconfig.json` は在る。tag は `v0.10.0-rc.1` だけ見えた。
  - 0.6.0 の CLI: 0.6.0 版上げ commit `23c6cfd` の README・CLI の読み取りでは、起動引数での toolset 指定を終了 code 2 で拒む。0.6.0 の binary での実測はしていない。
- 判断: 現行の unit の版だけを 0.6.0 に替える配備はできない見込み（起動引数の toolset 指定が拒まれ、toolset 側に `.superbash.json` が無い）。先に toolset 側の対応が要る。
- 未確認・不足:
  - toolset 側へ `.superbash.json` を入れる件（12/24 の記録では Draft の PR）の現在の状態。
  - 0.6.0 での `ExecStart` の確定形と、その形での起動の実測。
  - 版の更新の手順の正本文書（在るのは 0.5.0 の新規配備の記録と戻し方だけ）。0.6.0 更新の実行担当の指定の記録も無い。0.5.0 の配備は TS-A の記録である。
  - 203 の endpoint を使っている client（停止影響）。203 の常駐での tools/call、再起動後の自動起動は 12/24 の時点で未検証のまま。
  - `.scratch/r21/switch/rc1-switch.sh` は在る事だけ確かめた。中身は読んでいない。
  - 203 の現在の状態は今回読んでいない（追記27 の 11:53Z 頃の読み取りが最後）。
- 報告: 上の内容を sam-http へ pull で送る（送信結果は作業記録の `Message sent` で確かめる。この文書には結果を書いていない）。
- 変更ファイル: この文書だけ。
- 再開の手順:
  1. `check_messages` で sam-http の指示を確かめる。指示が無い間は 203 の service・設定に触れない。
  2. 0.6.0 配備の指示が来たら、先に toolset 側の `.superbash.json` の状態を `gh` で読み、`23c6cfd` の README で 0.6.0 の toolset 指定の形を確かめてから手順を書く。
  3. 仕様訂正の件は追記29・30、公開の件は追記26 のとおり。
