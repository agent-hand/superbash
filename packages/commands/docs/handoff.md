# handoff: packages/commands（#42 SB-MONO-C）

日付: 2026-12-25。親は #39、計画の正本は repo の root の `docs/monorepo-plan.md`（e622835 の時点）。

## した事

- 旧 repo（agent-hand/superbash-bantou の main f1445ef）の command を `packages/commands/` に移した。
- package と toolconfig の名前は `superbash-commands`、版は 0.9.0（旧 repo の番号を写した仮の値）。`private: true` で、npm には公開しない。
- tool は主体ごとに 4 つ: `macbuild`・`npm`・`github`・`gitea`。呼べる葉は 10 個。
  - `macbuild info`・`macbuild tauri`・`macbuild sign`・`macbuild upload`・`macbuild release`
  - `npm publish`
  - `github repo create`・`github release create`
  - `gitea repo create`・`gitea release create`
- source は `src/<名前>/`（共通は `src/lib/`）、build の結果は `tools/<名前>/dist/cli.mjs` と `dist/main.mjs`（repo に commit する）。
- 検証は手元で流す（repo の root の `docs/verification.md` の 6。linux と macos で `npm ci`・build・`git diff --exit-code`・test）。以前の `.github/workflows/commands.yml` は #74 で削除した。

## 移していない物

- 旧 repo の常駐の service の dir（署名用 Mac のリリースの受付。keychain の設定を含む）。
- 旧 repo の tool `release`（葉 3 個）。
- 旧 repo の tool `publish` という入口（`npm`・`github`・`gitea` の 3 つの tool に分けた。`publish` の名前の互換の bin は足していない）。

`macbuild upload` の一時の HTTP の受け口（`src/macbuild/lib/upload.ts`）は残している。

## 確かめた事（Linux、node v22.22.0）

- `npm run build` をし直して `tools/*/dist/*.mjs` の sha256 が変わらない。
- `node --test`: tests 117、pass 86、fail 0、skipped 31（うち 19 は「darwin 専用」。残り 12 は skip の理由の文字列が出力に無く、内訳は確かめていない）。
- `npm pack --dry-run`: `superbash-commands` 0.9.0、12 file（`.manifest/toolconfig.json`・`LICENSE`・`README.md`・`package.json`・`tools/<名前>/dist/` の 8 file）。
- 計画の受入の観点（旧 service の dir とその名前・専用 socket・旧 tool `release` と `publish` の dir への参照）の文字列を `packages/commands`（node_modules・tests/fixtures を除く）で grep して 0 行。`socket` の文字列は `macbuild upload` の HTTP の接続の後始末と test の注記だけ。

## 確かめていない事

- macOS での test（darwin 専用の 19 件）。この作業は Linux の host でした。
- `commands.yml` の GitHub Actions での実行（YAML として読める事だけ確かめた）。
- README の「superbash への登録」の設定の例を、今の superbash で動かす事。
- superbash から toolset として `packages/commands` を渡して呼ぶ事。

## 残っている事・注意

- 設定の file・lock・log・upload の置き場の名前は旧 repo の名前（`superbash-bantou`）のまま。変えるなら host の設定の移行と合わせて別の課題にする。
- repo の中の subdir を remote から toolset として指す記法は #34 の範囲で、ここでは扱っていない。
- 版 0.9.0 と名前は仮。統合の時に決め直す。
- `docs/handoff-macbuild-sign-release.md` と `docs/macbuild-sign-release.md` は旧 repo の時の文書で、file の path だけ今の配置に直してある。
