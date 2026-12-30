# #101 npm 資格情報登録仕様 引継ぎ

- 対象: Issue [#101](https://github.com/agent-hand/superbash/issues/101)「npm資格情報登録・Granular Token発行の詳細仕様」
- repository: `agent-hand/superbash`
- branch: `docs/101-npm-credential-spec`（base `develop`、起点 `fcd3e4b3dbff30f0f503f4e1c8adb74036e814fb`。`gh issue develop` で #101 の Development に紐付け済み）
- worktree: `/Users/koube/work/mcp-tools/superbash/repo/spec-101`
- 成果物: `docs/specs/npm-credential-registration.md`
- 基準の図（Sam が作成。変更しない）: `docs/specs/credential-sequence.md` @ `b4774e9dd9570b8abba5487bb8fb1e037231706b`
- 共通 I/F: #89 第 12 版 `41a857d8b74583b1d1c8021ad7c963fcd636695f`
- 指示: Board の instruction `bb-ixg2xc`（着手）、`bb-ij1zsf`（範囲の縮小）

新しい状態を上に足す。古い節は経緯として残す。

## 2026-12-31 第 1 版・範囲の縮小の後（最新）

### 実施内容

- Board の指示 `bb-ij1zsf`（送り主 sam-http。2026-12-30T15:59:50Z）を開封し、受領と作業状態を返信した。内容: 登録と利用を分ける。#101 は登録の仕様・credential の型・対象キー・期限／refresh・登録の時に要る権限まで。通常のコマンドでの利用は #106。追加の調査・実装はしない。
- 更新後の #101 の本文（updatedAt 2026-12-30T15:58:49Z）と #106 の本文を読んだ。
- 仕様を直した（commit の前。版は第 1 版のまま）: 参照を #89 第 12 版へ更新、5.4〜5.6 を P-31 の確定（再送の間は個別の `context` に一時の値を保持）に合わせて N-1 を解決済みにした、7 章を「対象キー・登録の時に要る権限・#106 への引継ぎ」へ書き直した、publish の接合の試験条件 N-T20〜N-T25 を外した（試験条件は N-T01〜N-T19 の 19 件）、10 章を更新後の終了条件に合わせた。
- publish の接合について調べた事（現行の `npm publish` の読取り、公式の 2FA・終了予定の照合、接合で決める点の一覧）は、仕様の 3 章・2.2・7.3 に残した。#106 はここを出発点にできる。

### 確認できた事実

- 現行の `npm publish` は host の npm の設定を使い、token も stdin も読まない。npm の登録の宣言・登録コマンドは現行に無い。
- 公式の根拠の版: npm CLI `12.2.3`（`7aa36da5`）、npm-profile `13.0.2`（`8588838d`）。公式の出所の間で合わない点（終了の時期の表記、`npm login` の token の種類の記述、期限の上限）は仕様の 2.2・9 章にある。
- #89 第 12 版は、`targetBinding: {credentialRef, targetArg?}` の形と、P-31 の再送の間の保持を確定している（`20dcab4` との差分の該当の行を読んだ。全文は読み直していない）。
- T1 の時刻: 公式 source の照合の結果を受けたのは 2026-12-30T15:51:31Z（会話の記録の時刻）。現行 code の照合を仕様 3 章へ書いた時刻は記録していない。引継ぎ文書の最初の書込みが 15:59:20Z（file の更新時刻）で、仕様の最初の書込みはその前である。

### 変更ファイル

- `docs/specs/npm-credential-registration.md`（新規）
- `docs/handoff-101-npm-credential-spec.md`（この文書。新規）

### 検証

- 実施: 仕様本文の機械検査（表の列の数、試験条件・未確定の番号の重複、未定義の参照、外した番号 N-T20〜N-T25 の残り、`git diff --check`）。結果は、この節の下の「追記」に書く。
- 未実施: build・test、試験条件 N-T01〜N-T19 の実行、実の npm へのログイン・Token の発行・publish、公式の原文の親による取り直し（サブエージェントの照合による）、#89 第 12 版の全文の通読、第三者の突き合わせ、Markdown の表示の確認。

### 残作業・阻害要因

- commit・push・PR は、この節を書いた時点で未実施である。結果は「追記」に書く。
- 仕様は未承認である（Sam のレビュー待ち）。E4（承認した固定 SHA を登録の試験・実装と #106 へ渡す）は未了。
- Sam の判断が要る点: N-9（古い Token・session の失効）、N-10（session token だけの登録を定義するか）。
- 実測・追加の照合が要る点: N-2〜N-8、N-14、N-15。実の npm への要求は、この作業の範囲に無い。
- #106 へ渡した点: N-11〜N-13（仕様 7.3）。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-101 && git status -sb && git log -3 --oneline` で branch の状態を確かめる。
2. PR のレビューの指摘と Board の指示を読み、仕様の該当の節と 9 章の表を直す。版を上げる時は、冒頭の「状態」と、この文書の先頭へ新しい節を足す。
3. 直した後、表の列の数と番号の重複を検査し、`git diff --check` の後に commit・push する（Actions は使わない）。
4. 承認の後、固定 SHA を #49 と #106 へ伝え、#101 の E4 をチェックする。

### 追記

（commit・push・PR の結果をここへ足す）
