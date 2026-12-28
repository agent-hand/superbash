# 検証（GitHub Actions を使わない）

この repo は GitHub Actions を使わない（#74）。`.github/workflows/` は無く、push・pull request で自動に走る検証は無い。
検証は下のコマンドを手元で流し、結果（コマンド・終了 code・log の末尾・対象の commit）を PR に書く。流していない項目は「未検証」と書く。

検証の前に `git rev-parse HEAD` と `git status --short` を読む。旧 workflow は commit を checkout して検証していたが、手元では commit していない内容も検証できてしまう。staged・unstaged・未追跡の検証対象 file がある時は、その結果を commit の検証結果として扱わない（6 の `git diff --exit-code -- .` は staged の差分を検出しない）。

コマンドの block は bash 用で、block ごとに 1 つの script として流す（file に保存して `bash <file>`。対話の shell に 1 行ずつ貼らない）。各 block の先頭の `set -euo pipefail` で、途中のコマンドや pipeline の左側が失敗した時点で止まり、終了 code が 0 以外になる。最後まで通って終了 code が 0 の時だけ、その block を合格とする。

## 1. 旧 workflow の job との対応

| 旧 workflow / job | 手元の代替 | 節 |
|---|---|---|
| `dist.yml` / `cargo` | `cargo fmt --check`・`cargo clippy`・`cargo test` | 2 |
| `dist.yml` / `npx-smoke`（darwin-arm64・darwin-x64・linux-x64・linux-arm64） | OS・CPU ごとに build、`npx-smoke.mjs`、`stage-npm.mjs`・`pack-check.mjs`、`registry-e2e.mjs` | 3 |
| `dist.yml` / `sandbox`（linux-x64・darwin-arm64） | `cargo test --test sandbox`・`cargo test --lib sandbox` と skip の確かめ | 4 |
| `dist.yml` / `npm-packages` | 4 つの実行 file から 5 つの package を組み立て、`npm pack` で tarball にする | 5 |
| `commands.yml` / `linux`・`macos` | `packages/commands` で `npm ci`・build・`git diff --exit-code`・`npm test` | 6 |
| `publish.yml` / `build`・`publish` | 5 の tarball を手で公開する（指示がある時だけ） | 7 |

必要な物: Rust、node 22（`packages/commands` の test は 22.18 以上）、npm。Linux の sandbox の test は bubblewrap。

Rust の版: 旧 workflow の `cargo` job と `publish.yml`（公開する実行 file の build）は 1.100.0、Rust を設定する他の job（`npx-smoke`・`sandbox`）は stable だった（`commands.yml` の job、`dist.yml` の `npm-packages`、`publish.yml` の `publish` には Rust を設定する step が無かった）。repo に `rust-toolchain` の file は無いので、版はコマンドで選ぶ。2 の検証と、公開する実行 file（5・7 で使う物）の build は 1.100.0 で流す:

```
set -euo pipefail
rustup toolchain install 1.100.0 --profile minimal --component rustfmt --component clippy
rustc +1.100.0 --version
```

3 の build と 4 の sandbox は、旧 job と同じ stable で流す。手元の既定の toolchain は変えず、コマンドに `+stable` を付けて選ぶ:

```
set -euo pipefail
rustup toolchain install stable --profile minimal
rustc +stable --version
```

別の CPU 用に build する時は `rustup target add --toolchain <stable または 1.100.0> <triple>` も要る。使った `rustc` の版を結果に書く。1.100.0 以外で作った実行 file は公開に使わない。

## 2. cargo（fmt・clippy・test）

repo の root で:

```
set -euo pipefail
T=$(mktemp -d)
cargo +1.100.0 fmt --check
cargo +1.100.0 clippy --all-targets -- -D warnings
cargo +1.100.0 test -- --nocapture 2>&1 | tee "$T/cargo-test.log"
if command -v claude >/dev/null 2>&1 || [ -n "${SUPERBASH_E2E_CLAUDE:-}" ]; then echo "claude: あり"; else echo "claude: 無し"; fi
grep -n "SKIP: claude" "$T/cargo-test.log" || echo "SKIP: claude の行は無い"
```

Claude Code の test は、結果を次の 3 つに分けて書く（block の最後の 2 行の出力で見分ける）。

- 不在の skip: log に `SKIP: claude が PATH にも` がある。旧 job は runner に `claude` が無い事と、この行が出た事を確かめていた（旧 job と同じ状態）。
- 認証の skip: log に `SKIP: claude が未ログイン` がある。`claude` はあるが test は走っていない。「Claude Code の test は未検証」と書く。
- 実機で走った: `claude` があり、`SKIP: claude` の行が無く、`cargo test` が成功した。

`cargo test` の成功だけでは、この 3 つは区別できない。

## 3. OS・CPU ごとの build と npx の試験

対象の OS・CPU の上で、repo の root で:

```
set -euo pipefail
T=$(mktemp -d)
trap '[ -f "$T/registry-e2e/verdaccio.pid" ] && kill "$(cat "$T/registry-e2e/verdaccio.pid")" 2>/dev/null || true' EXIT
cargo +stable build --release --locked
node scripts/npx-smoke.mjs target/release/superbash "$T/smoke"
B="$PWD/target/release/superbash"
node scripts/stage-npm.mjs "$T/stage" darwin-arm64="$B" darwin-x64="$B" linux-arm64="$B" linux-x64="$B"
node scripts/pack-check.mjs "$T/stage"
npm install --prefix "$T/verdaccio-tool" verdaccio@6.11.3 --no-audit --no-fund
node scripts/registry-e2e.mjs target/release/superbash "$T/registry-e2e" "$T/verdaccio-tool/node_modules/verdaccio/bin/verdaccio"
```

- `npx-smoke.mjs` と `registry-e2e.mjs` は公開の npm には出さない。`registry-e2e.mjs` は 127.0.0.1 の verdaccio だけを使う。
- `trap` の行は verdaccio の後始末で、途中で失敗して止まった時にも走る。終わった後に `pgrep -fl verdaccio` で残りが無い事を見る。
- `npx-smoke.mjs`・`registry-e2e.mjs`・本体の `bin/superbash.js` は、package の名前を `process.platform`-`process.arch`（node の物）で決める。別の CPU 用の実行 file を emulation で動かしても、node が元の CPU の物なら、その CPU の package 名での解決は試験した事にならない。
- Linux は container の中で流せる（例: `node:22-bookworm` に rustup で Rust を入れ、worktree を読み取り専用で mount し、写しの上で上のコマンドを流す）。container の CPU は `uname -m` で確かめて結果に書く。
- 別の CPU 用に実行 file だけを作る時は `cargo +stable build --release --locked --target <triple>`（例: `x86_64-apple-darwin`、`x86_64-unknown-linux-gnu`）。出力は `target/<triple>/release/superbash`。cross build は実行の試験の代わりにならない。
- 公開する実行 file を作る時は `cargo +1.100.0 build --release --locked`（別の CPU 用は `--target <triple>` も付ける。1 の「Rust の版」）。

4 つの key（darwin-arm64・darwin-x64・linux-x64・linux-arm64）のうち、その CPU の node と実行環境で流せなかった物は「未検証」と書く。

## 4. sandbox

Linux（bubblewrap が要る。`bwrap --version` で確かめる）と macOS で、repo の root で:

```
set -euo pipefail
T=$(mktemp -d)
cargo +stable test --test sandbox -- --nocapture 2>&1 | tee "$T/sandbox-test.log"
cargo +stable test --lib sandbox
if grep -q "SKIP: sandbox が使えない" "$T/sandbox-test.log"; then echo "sandbox の実機 test が skip になった"; exit 1; fi
```

- `set -o pipefail` があるので、`tee` に繋いだ行も `cargo test` が失敗すればそこで止まる。
- skip になった時は不合格（sandbox の仕組みが使えていない）。
- 旧 job は ubuntu 24.04 の runner で `sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0` をしていた。手元の host の設定は変えない。container などで非特権の user namespace が使えず skip になった時は、合格とせず「未検証」と書く。

## 5. 配布物（5 つの package と tarball）

4 つの OS・CPU の実行 file（3 の手順で build した物。公開に使う物は 1.100.0 で build する）を集めて、repo の root で:

```
set -euo pipefail
T=$(mktemp -d)
node scripts/stage-npm.mjs "$T/stage" \
  darwin-arm64=<darwin-arm64 の実行 file> \
  darwin-x64=<darwin-x64 の実行 file> \
  linux-arm64=<linux-arm64 の実行 file> \
  linux-x64=<linux-x64 の実行 file>
node scripts/pack-check.mjs "$T/stage"
mkdir -p "$T/tarballs"
for p in superbash superbash-darwin-arm64 superbash-darwin-x64 superbash-linux-arm64 superbash-linux-x64; do
  npm pack "$T/stage/$p" --pack-destination "$T/tarballs"
done
test "$(ls "$T/tarballs" | wc -l | tr -d ' ')" = 5
(cd "$T/tarballs" && shasum -a 256 *.tgz)
```

publish はしない・token は要らない。tarball の sha256 と、どの commit・どの環境で build した実行 file かを結果に書く。

## 6. packages/commands（TypeScript の toolset）

Linux と macOS で（macbuild の darwin 専用の test は macOS でだけ走る）:

```
set -euo pipefail
cd packages/commands
npm ci
npm run build
git diff --exit-code -- .
npm test
```

`git diff --exit-code -- .` は、commit してある `tools/<名前>/dist/` が source から作り直した物と同じである事の確かめ。差分が出たら不合格。

## 7. npm への公開

自動の公開は無い。公開は指示がある時だけ、5 の tarball を手で出す。

- 出す前に、対象の commit、5 つの tarball の sha256、`npm view <package>@<版> version --json --registry https://registry.npmjs.org/` が未公開である事を確かめる。未公開と扱うのは、終了 code が非 0 で、出力の JSON の `error.code` が `E404` の時だけ。それ以外（network の失敗など）は判定できないので、公開しない。
- 認証は手元の既存の npm login を使う。`npm whoami --registry https://registry.npmjs.org/` の出力が、公開に使うつもりの account 名と完全に一致する事、`npm owner ls <package> --registry https://registry.npmjs.org/` の一覧にその account 名が居る事を、5 つの package すべてで確かめる。どれかが失敗したら公開しない。
- 順番は OS・CPU ごとの 4 つ（`superbash-darwin-arm64`・`superbash-darwin-x64`・`superbash-linux-arm64`・`superbash-linux-x64`）を先、本体 `superbash` を最後。
- `npm publish <tarball> --access public --registry https://registry.npmjs.org/`。旧 `publish.yml` の `--provenance` は GitHub Actions の中で付けていた物で、手元の公開には付けない。
- まず `--dry-run` で通す。dry-run の成功は認証と公開権限を保証しない。認証と権限は上の `npm whoami` と `npm owner ls` で確かめる。
- 公開の後、package ごとに読み戻して照合する。下の block は、registry の `dist.integrity` が手元の tarball の sha512 と一致し、registry から取り直した tarball の sha256 が 5 の sha256 と一致する時だけ、終了 code が 0 になる。取得の失敗・不一致は不合格で、そこで止めて残りを公開しない。

  ```
  set -euo pipefail
  P='<package>'; V='<版>'; F='<tarball の path>'; WANT_S='<5 の sha256>'
  REG=https://registry.npmjs.org/
  LOCAL_S=$(shasum -a 256 "$F" | cut -d' ' -f1)
  test -n "$WANT_S"
  test "$LOCAL_S" = "$WANT_S"
  WANT_I="sha512-$(openssl dgst -sha512 -binary "$F" | openssl base64 -A)"
  GOT_I=$(npm view "$P@$V" dist.integrity --registry "$REG")
  URL=$(npm view "$P@$V" dist.tarball --registry "$REG")
  T=$(mktemp)
  trap 'rm -f "$T"' EXIT
  curl -fsSL "$URL" -o "$T"
  GOT_S=$(shasum -a 256 "$T" | cut -d' ' -f1)
  test -n "$GOT_I"
  test "$GOT_I" = "$WANT_I"
  test "$GOT_S" = "$WANT_S"
  echo "VERIFY_OK $P@$V"
  ```

  `dist.shasum` は SHA-1 なので、判定には使わない。
- 公開が受理された（`+ <package>@<版>` と出た）直後は、`npm view` がまだ E404 を返す事がある。0.6.0 の公開では、見えるまで数分かかった package があった。この時は公開をやり直さない。`npm view` で見えるまで読み取りだけで待ち、それから上の block で照合する。同じ版は二度と公開できない。
- 受理の表示が出た物、または公開の結果が分からない物は、E404 だけで未公開と判断しない。見えるまで読み取りだけで待つ。続きの公開を自動で行う script を使う場合も同じで、その script が E404 だけで未公開と判定するなら、見えるまで再開を任せない。
- 途中で止まった時は、どの package が公開済みかを `npm view` で確かめ、未公開の物だけを続きから出す。公開済みの物はもう一度出さず、上の block で照合だけ行う。
- registry は手元の npm の設定（`.npmrc`・環境変数）に任せない。`npm view`・`npm whoami`・`npm owner ls`・`--dry-run`・`npm publish`・読み戻しの全部に `--registry https://registry.npmjs.org/` を付ける。
- token・OTP は file・log・コマンドの引数に書かない。

## 8. 結果の書き方

PR には項目ごとに次を書く。

- 対象の commit（SHA）と、流した環境（OS・CPU・node・rustc の版）
- コマンドと終了 code、log の末尾
- 流していない項目と理由（「未検証」）
