# monorepo 化の正本（Issue #39 SB-MONO-A）

> 注（#74、2026-12-28）: 文中の `.github/workflows/` の file（`dist.yml`・`publish.yml`・`commands.yml`・`ci.yml`）と workflow・CI の記述は #74 より前の記録。GitHub Actions は廃止済みで、workflow の file は削除した。現行の検証は `docs/verification.md` に従う。

- 親 Issue: https://github.com/agent-hand/superbash/issues/39
- 子: #41 SB-MONO-B（Rust 本体の package 化）、#42 SB-MONO-C（TS command の統合）
- 状態（2026-12-26 更新）: #41・#42 を親 branch `feature/sb-monorepo` に合流し（e609b9d）、親が 6 章の統合の確認（一体の build・pack、`packages/commands` を local の path で渡した隔離 MCP での 4 主体 10 葉の発見と無害な呼び出し）を行った。結果は `docs/handoff-monorepo.md` の 7 章。版上げ・公開・配布・切替、#34 の接合、9 章の未決は行っていない。この文書の 2〜5 章の `src/` などの表記は、対応表の移行元と、`packages/commands` の中の相対 path
- この文書が、子が従う共通の契約。子は独自に構成・設定値の形を足さない。変える必要が出たら親（Sam 経由）に出す

## 1. 固定した基点

| 対象 | 値 |
|---|---|
| superbash `develop` | `8ba57790618a793fdf8b5627eed15c97eb404cc5`（Merge PR #55。`Cargo.toml` は 0.5.0） |
| 親 branch | `feature/sb-monorepo`（上の SHA から作成。Issue #39 の Development に紐付け済み） |
| 旧 `agent-hand/superbash-bantou` `main` | `f1445ef4554c12bd92ccad36e230d37d7274fb9e`（`package.json` は 0.9.0） |
| 子の基点 | この文書を載せた親 branch の commit（`git log -1 --format=%H origin/feature/sb-monorepo -- docs/monorepo-plan.md`） |

旧 repo からは、上の SHA の file を写す（履歴は持ち込まない。写した commit の message に旧 SHA を書く）。旧 repo 自体は読むだけで、変えない。

## 2. 目標の構成

```text
Cargo.toml                 workspace だけ（members = ["packages/superbash"]、resolver = "3"）
Cargo.lock                 root のまま
toolconfig.schema.json     root のまま（公開の URL を変えない）
superbash.schema.json      root のまま
npm/                       root のまま（本体 + OS・CPU ごと 4 つの package の雛形）
scripts/                   root のまま（stage-npm・pack-check・npx-smoke・registry-e2e・mcp-http-client）
contrib/ docs/ README.md AGENTS.md LICENSE .gitignore .github/   root のまま
packages/
  superbash/               Rust 本体（#41）
    Cargo.toml             [package] superbash（依存は今のまま）
    src/  wrapper/  mcp-app/  tests/
  commands/                TS の command（#42）。それ自体が 1 つの toolset の root
    package.json  package-lock.json  .gitignore  README.md
    scripts/build.mjs
    src/{macbuild,github,gitea,npm}/   主体ごと（command/・main.ts・cli.ts・module.ts・固有の lib/・types）
    src/lib/                           2 つ以上の主体が使う共有の lib だけ
    .manifest/toolconfig.json
    tools/{macbuild,github,gitea,npm}/dist/{cli.mjs,main.mjs}   build の成果物（commit する）
    tests/  docs/
```

決めた理由（観測した事実）:

- `target/` を root に残すと、workflow の `target/release/superbash` と `cargo fmt/clippy/test` の呼び方が変わらない（`dist.yml`・`publish.yml` がこの path を使っている）
- `scripts/stage-npm.mjs` は root の `npm/superbash`・`npm/platforms/<key>`・`LICENSE` を読む。root に残せば配布の入口は変わらない
- `docs/toolset-convention.md` が `raw.githubusercontent.com/agent-hand/superbash/main/toolconfig.schema.json` を公開の参照先にしている。schema を動かすとこの URL が切れる
- superbash は toolset の `tools/<name>/` の中だけを生成 package に写す（`generate.rs`）。だから成果物は `tools/<主体>/dist/` に置き、source は `src/` に分ける
- toolset は build の段無しで取得される（`npm pack`）ので、`dist/` は commit し、「build し直して差分が無い」を検証で確かめる（旧 repo と同じ扱い。#74 より前は CI、今は手元で流す。手順は `docs/verification.md`）

## 3. 対応表: Rust 本体（#41）

| 移行元（develop 8ba5779） | 移行先 | 備考 |
|---|---|---|
| `Cargo.toml` の `[package]`・依存 | `packages/superbash/Cargo.toml` | root は workspace の定義だけにする |
| `src/`（12 file）・`src/mcp/`（5 file。#54 の `apps.rs` を含む） | `packages/superbash/src/` | |
| `wrapper/`（`dispatch.mjs`・`run.js`） | `packages/superbash/wrapper/` | `src` との相対位置を保つ（`include_str!` の path を変えない） |
| `mcp-app/`（`register.html`・`register.js`・`vendor/` 3 file。#54） | `packages/superbash/mcp-app/` | 同上。vendor の file は編集しない（sha256 は `vendor/README.md`） |
| `tests/*.rs`（19 file。#54 の `apps.rs` を含む）・`tests/common/`・`tests/support/` | `packages/superbash/tests/` | |
| `tests/fixtures/`（136 file。#54 の `register-tools` を含む） | `packages/superbash/tests/fixtures/` | |
| `toolconfig.schema.json`・`superbash.schema.json`（#54 の `register` を含む） | 動かさない | 読む側（`tests/static_checks.rs` の `root.join(...)` など）の path を workspace の root 向きに直す |
| `Cargo.lock`・`npm/`・`scripts/`・`contrib/` | 動かさない | 動かした物を指す path が script にあれば #41 が直す |
| `.github/workflows/dist.yml` | 動かさない | 必要な path の修正だけ #41。`publish.yml` は変えない |

#41 の受入の観点: root で `cargo fmt --check`・`cargo clippy --all-targets -- -D warnings`・`cargo test` が移行前と同じ件数で通る（移行前の手元の記録は 167 合格・ignored 2）、`cargo build --release` の出力が `target/release/superbash`、`scripts/stage-npm.mjs` + `scripts/pack-check.mjs` が通る、同じ file が 2 か所に残っていない。

## 4. 対応表: TS の command（#42）

旧 repo の公開 command は 13。うち 10 を移し、`release` の 3 つは移さない。

| 旧（tool） | command | 新の tool | 新の source |
|---|---|---|---|
| macbuild | `macbuild info`・`tauri`・`sign`・`upload`・`release` | `macbuild` | `src/macbuild/command/{info,tauri,sign,upload,release}.ts` |
| publish | `github repo create`・`github release create` | `github` | `src/github/command/repo/create.ts`・`release/create.ts` |
| publish | `gitea repo create`・`gitea release create` | `gitea` | `src/gitea/command/repo/create.ts`・`release/create.ts` |
| publish | `npm publish` | `npm` | `src/npm/command/publish.ts` |
| release | `release prepare-upload`・`submit`・`status` | 無し | 移さない（5 章） |

| 移行元（旧 main f1445ef） | 移行先（`packages/commands/` の下） | 備考 |
|---|---|---|
| `tools/macbuild/src/`（29 file） | `src/macbuild/` | `command/`・`main.ts`・`cli.ts`・`module.ts`・固有の `lib/` |
| `tools/publish/src/command/{github,gitea,npm}/` | `src/{github,gitea,npm}/command/` | 群の `index.ts` の扱いは旧 #32 の目標構成に合わせて #42 が決める |
| `tools/publish/src/lib/{github,gitea,npm}.ts` | `src/{github,gitea,npm}/lib/` | 主体固有 |
| `tools/publish/src/lib/{common,runtime}.ts` | `src/lib/` | github・gitea・npm の共有 |
| `tools/publish/src/{main,cli,module}.ts`・`command/help.ts` | `src/{github,gitea,npm}/` に主体ごとに作り直す | publish の中間層は無くす |
| 各 tool の `lib/argv.ts`（3 つとも同じ blob）・`lib/output.ts`（macbuild・release で同じ blob） | `src/lib/` | 1 つにする |
| 各 tool の `lib/{errors,help,manifest,proc,secrets}.ts`（tool の間で blob が違う） | #42 が差分を見て決める | 中身が tool の名前だけの差なら `src/lib/` に 1 つ、挙動が違えば主体固有の `lib/` |
| `tools/*/dist/` | `tools/{macbuild,github,gitea,npm}/dist/{cli.mjs,main.mjs}` | 写さず、新しい source から build し直す |
| `.manifest/toolconfig.json` | `.manifest/toolconfig.json` | `tools` の key を `macbuild`・`github`・`gitea`・`npm` にする。`entry` は `dist/cli.mjs`、`module` は `dist/main.mjs`。`sandbox` は旧の値を写す（`github`・`gitea`・`npm` は旧 `publish` の値）。`release` は書かない |
| `scripts/build.mjs` | `scripts/build.mjs` | 入口を `src/<主体>/{cli,module}.ts` に変える。service の build の節は消す |
| `package.json`・`package-lock.json` | 同名 | `files` は `.manifest/`・`tools/` だけ。devDependencies は `citty` 0.2.2・`esbuild` 0.28.2 のまま |
| `tests/`（service・release 専用でない物）・`tests/fixtures/`・`tests/helpers/` | `tests/` | 参照 path を新構成に直す。`spec.test.js` は release を除いた 10 command に合わせる |
| `docs/macbuild-sign-release.md`・`docs/handoff-macbuild-sign-release.md` | `docs/` | service に依る記述は「持ち込んでいない」と分かる形にする |
| `.github/workflows/ci.yml` | repo の root の `.github/workflows/commands.yml`（新規） | `packages/commands` で `npm ci`・build・`git diff --exit-code`・`npm test` |
| `.gitignore` | `packages/commands/.gitignore` | |

変えない物: MCP から見える command の名前（上の 10）・引数・stdout・終了 code、署名・公開の処理、`macbuild upload` の一時 HTTP（macbuild の中で起動して終わる）。

## 5. 持ち込まない物（旧 repo には残す）

- `tools/release/`（16 file）と command `release prepare-upload`・`submit`・`status`
- `service/`（17 file: `src/` 13・`dist/release-service.mjs`・`keychain/` 3）
- `tests/` のうち service・release 専用の物（`release-bundle`・`release-daemon`・`release-helper-owner`・`release-keychain-setup`・`release-keychain`・`release-minisign`・`release-publish`・`release-service`・`release-signing` の各 `.test.js`）。`release.test.js` は中身を見て #42 が判定する
- `docs/release-service.md`・`docs/release-service-ops.md`
- `scripts/build.mjs` の service の節、`package.json` の `files` の `service/dist/`・`service/keychain/`

#42 の受入の観点: `packages/commands` に `service/`・`release-service`・専用 socket・`tools/release` への参照が残っていない（grep で示す）、`npm pack --dry-run --json` の中身が `package.json`・`.manifest/toolconfig.json`・`tools/<4 主体>/dist/{cli,main}.mjs`（と README・LICENSE）だけ。

## 6. build・参照の契約

| 項目 | 決めた事 |
|---|---|
| Cargo | root は virtual workspace。package は `packages/superbash` の 1 つ。lock・`target/` は root。版は 0.5.0 のまま（版上げは親が統合の後に行う） |
| TS の package | `packages/commands` は単独の npm project（root に npm の workspace は作らない）。名前は `superbash-commands`、toolconfig の `name` も同じ。版は親が決めるまで旧の 0.9.0 を写す。npm には公開しない |
| TS の build | `npm ci && npm run build`（esbuild。`cli.mjs` は shebang と実行 bit 付き、`module` は読み込んでも走らない。target は node18）。`dist/` は commit、差分無しは手元の検証で確かめる（`docs/verification.md`。#74 より前は CI） |
| 本体の npm pack | 今のまま: `cargo build --release` → `scripts/stage-npm.mjs`（root の `npm/` + `target/release/superbash`）→ `scripts/pack-check.mjs`。5 つの package |
| toolset としての参照 | `packages/commands` を toolset の root として渡す（今ある local の path の形）。統合の確認は `superbash <絶対 path>/packages/commands` で行う |
| JSON の定義 | 今回は旧と同じ `.manifest/toolconfig.json`。`.superbash.json` への移行・Bantou 側の定義の形は別（9 章） |

依存の順: この正本 → #41 と #42（並行。互いの成果物に依らない）→ 親の統合（一体で build・pack、無害な fixture で確認）→ #34 の接合・Bantou #186 の定義 → 版上げ・配布・切替（別の承認）→ #40。

## 7. 所有の境界

| 担当 | 触ってよい file |
|---|---|
| #41 | root の `Cargo.toml`・`Cargo.lock`、`packages/superbash/**`、移行元の `src/`・`wrapper/`・`mcp-app/`・`tests/`（移動）、`scripts/*.mjs` と `.github/workflows/dist.yml` のうち path の修正だけ |
| #42 | `packages/commands/**`、`.github/workflows/commands.yml`（新規） |
| 親（#39） | `docs/**`（この文書を含む）、`README.md`、`AGENTS.md`、root の `.gitignore`、`toolconfig.schema.json`・`superbash.schema.json`、`npm/**`、`.github/workflows/publish.yml`、版の数字 |

- 同じ file を 2 つの担当が変えない。担当外の file の変更が要る時は親に出す
- 子の branch: `feature/41-rust-package`・`feature/42-ts-commands`。基点は 1 章の「子の基点」。worktree は別々。PR は `feature/sb-monorepo` 宛
- 子は自分の引継ぎ文書を自分の範囲に置く（#41 は `packages/superbash/HANDOFF.md`、#42 は `packages/commands/docs/handoff.md`）。`docs/` への反映は親が統合の時に行う

## 8. 対象外・禁止（この段階）

- 旧 repo・稼働中の service・正式の署名鍵・設定・release の成果物の削除・移動・変更
- npm への公開・版上げ・正式配布・切替（`publish.yml` を動かさない）
- #34 の接続時の toolset 選択・直接実行、credential の実装
- 公開・秘密を使う実操作（確認は無害な fixture だけ）

## 9. 未決・確認が要る事（親が Sam に出す）

1. remote からの参照: 今の toolset の指定（`src/toolset_spec.rs`）に repo の中の subdir を指す記法は無い。`packages/commands` を remote から取る形（URL の指定・`.superbash.json` の置き場）は #34 と Bantou #186 の契約で決める。この正本では決めていない
2. tool の key が `publish` → `github`・`gitea`・`npm` に分かれる。MCP の command 名は変わらないが、`--only-install` で入る bin の名前は tool の key なので `publish` が無くなり 3 つになる。これを互換の差として受け入れるか（2026-12-25 追記: `--only-install` は CLI から削除済みで、#34 の旧経路の削除で `src/install.rs` も無くなった。bin の名前の差を問う対象は無くなった）
3. `service/keychain/`（署名専用 keychain の準備の 3 file）は `service/` の下なので持ち込まない側に入れた。旧 `tools/macbuild/src` に `service/` への参照は無い（grep で確認）が、署名の運用で別に要るかは未確認
4. toolset の名前 `superbash-commands` と、写す版 0.9.0 の扱い
