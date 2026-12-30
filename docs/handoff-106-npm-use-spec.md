# #106 npm 既存 publish の登録済み資格情報の利用仕様書 引継ぎ

- 対象: Issue [#106](https://github.com/agent-hand/superbash/issues/106)（一覧 #80 の項目 12.3）
- repository: `agent-hand/superbash`
- branch: `docs/106-npm-use-spec`（基点 develop `585d29a`）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/spec-106`
- 成果物: `docs/specs/npm-credential-use.md`
- 指示: Board の指示 `bb-jtlu4w`（送り主 sam-http）。仕様書の作成だけ。実装（#111）・試験 code（#108）は別担当

新しい状態を下の「追記」に足す。古い節は経緯として残す。

## 2026-12-31 初版の作成

### 実施内容

- Board の指示 `bb-jtlu4w` を開封し、受領と着手を返信した。
- 現行の `npm publish` の葉と共通側（Runner）を読み、棚卸しを書いた（仕様 2 章）。
- #89 第 12 版（基点 `585d29a` の `docs/specs/credential-interface.md`）の実行時の受渡し・失敗の結果と、#101 の登録仕様（credential の型・対象・7.3 の引継ぎ）を照合し、接合の仕様（3 章）、失敗の結果（4 章）、非露出（5 章）、試験の期待（6 章）、未確定（7 章）を書いた。
- 読取りの調査を子へ 3 件割り当てた。現行コマンドの棚卸し（完了）、#89・#101 と利用側の根拠照合（完了）、仕様 2 章の独立照合（1 回目は照合の結果を返さずに終わった。出し直しの結果は「追記」に書く）。

### 確認できた事実

- 基点の `npm publish` の葉は Token も stdin も読まず、host の npm の設定を使う。manifest の npm の葉に `targetBinding`・`credentialRef` の宣言は無い。
- 基点の Rust の code（`packages/superbash/src`）に、実行の時に登録済みの値を stdin で渡す処理は無い。
- #101 の文書は `origin/develop` に統合されている。`7e0cb4f` と、2026-12-31 に読んだ `origin/develop` `0ab2d5d` の間で、`docs/specs/npm-credential-registration.md` に差分は無い。PR #114 の head `60a0a08` の同じ file とも差分は無い。
- #101 の冒頭は、Sam が `7ff2877` の本文をレビューし、登録の流れと typed credential の、合成での実装の範囲を承認した事と、決定を反映した後の本文は Sam のレビューを受けていない事を書く。
- #89 5.10 は、code の名前を第 12 版で固定の名前を採用すると確定した、と書く。
- `credentialRef` の値は、#101 の宣言の例の `npm` である。

### 変更ファイル

- `docs/specs/npm-credential-use.md`（新規）
- `docs/handoff-106-npm-use-spec.md`（この文書。新規）
- 製品 code・試験 code・他の仕様書・図は変えていない。

### 検証

- 実施: 親による、仕様が引く `file:行` と code の突き合わせ（`npm.ts`、`lib/{runtime,secrets,stdin,proc,errors}.ts`、`publish.test.js`、`helpers/publish.js`、`exec.rs`、`server.rs`、`sandbox.rs`、`toolconfig.json`）。#89 5.9・5.10・P-12・P-27 と #101 6 章・7.1・7.3・9 章の原文との突き合わせ。機械検査（表の列の数、`git diff --check`）の結果は「追記」に書く。
- 未実施: build・test、6 章の試験の期待の実行、実の npm への要求、公式の原文（O-1〜O-7）の取り直し（#101 の照合を引用した）、sandbox の中で一時の file を作れるかの確かめ、npm の設定の優先の順の照合、Markdown の表示の確認、Sam のレビュー。

### 残作業・阻害要因

- 仕様は未承認である（Sam のレビュー待ち）。#106 の E3（承認した固定 SHA を #111・#108 へ渡す）は未了。
- Sam の判断が要る点: U-1（他の registry への publish の扱い）、U-2（対象を指す引数）、U-4（2FA を要る package）、U-7（`--dry-run`）、U-8（結果の `code`）。
- #111 の最初に確かめる点: U-3（npm へ Token を渡す方法の成立）、U-11。
- 他の作業に依存する点: U-6（background の stdin。#89 の実装）、U-9（#101 の【提案】の最終承認）。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-106 && git status -sb && git log -3 --oneline` で branch の状態を確かめる。
2. `check_messages` で Board・Sam の返信を読み、PR のレビューとコメントを読む。
3. 修正の指示があれば、仕様の該当の節と 7 章の表を直し、機械検査（表の列の数、`git diff --check`）の後に commit・通常の push をする（Actions は使わない）。
4. Sam が固定 SHA を承認したら、その SHA を #111 と #108 へ書き、#106 の E3 をチェックする。承認の無い SHA は渡さない。

## 追記

（commit・push・PR・報告の結果を、この下に足す）
