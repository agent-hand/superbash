# 引継ぎ: #144 HTTP 起動時の OAuth callback URL 供給契約の仕様書

- 対象: [#144](https://github.com/agent-hand/superbash/issues/144)。指示は Board `bb-og3jfs`（送り主 sam-http）。session 名は `SB-144-callback-supply-spec`。
- branch: `docs/144-callback-supply-spec`（base は `develop` の `0ab2d5d`）。worktree: `repo/spec-144`。
- 更新: 2026-12-31（第 1 版の草案を出した時点）。

## 停止の指示（2026-12-31、Board `bb-2vaylg`、送り主 sam-http。この節が最新）

- 指示の内容: 現時点は仕様案で ADR は未承認である。PR #146 は merge しない。これ以上の push・実装・試験の追加は不要である。Bantou の側の接続・運用の未確認の範囲は明示済みとして、手元の docs を保全する。Sam が内容を確認し、判断事項を本人へ提示する。
- この節は、指示に従ってローカルの commit だけにした。push していない。remote の branch と PR #146 の head は `59be7ad` のままである。
- 再開の条件: Sam・Board から次の指示が来るまで、この branch へ push しない。PR #146 を merge しない。実装・試験を足さない。指示が来たら、その決定（U-1〜U-9）に沿って仕様書の 6 章を直す。下の節の「残る未確認」は、そのまま残っている。

## 補訂の後の状態（2026-12-31。上の節より古い）

- Bantou/HTTP の境界の子の結果は前置きの 1 行だけで、報告の本文が無かった。親が同じ項目のうち code の側を `git grep`・`git show` で読み直し、仕様書の 2.1・2.4・2.6 を直した（冒頭に「補訂」の行を足した）。仕様書の【未統合】の段は無くなった。
- 直した事実: 本体が読む env は `XDG_STATE_HOME`・`HOME` だけでは無く、`PATH`（`npm.rs`・`prepare.rs`・`sandbox.rs`）と `TMPDIR`（`sandbox.rs`）も読む。callback URL に当たる env が無い事は変わらない。下の「確認できた事実」の env の行と、Board への初めの報告の env の記述は、この点で古い。
- 足した事実: `feat/47`（`17c8370`）の `http.rs` 394 行は server の `Events` を route へ渡すが、元は `server.rs` 1053 行の `Events::new(None)`。`main.rs` に `Events` の行はどの branch にも無い。token 交換の body は Gitea・GitHub とも `redirect_uri` を持つ（変数の出所は読んでいない）。`origin/develop` の `docs/` に adr は無い。
- 残る未確認: 2.1・2.2・2.4 に、親と別の者による確認は付いていない。Bantou の側の接続・運用は、仕様書 2.4 の 4 点より先を読んでいない。GitHub の `app-config.ts` の全文、#88 の S21 の後半、Gitea・GitHub の交換の `redirect_uri` の変数の出所は読んでいない。
- 下の「残作業」の 1 項目め（子の報告の未統合）と「再開の手順」の 2 は、上の通りに置き換わった。再開の時は、残る未確認を読むか、Sam のレビューの決定を待つ。
- Board への訂正: 補訂の commit `4e6ef0f` を push した後、`bantou-board` へ `bb-og3jfs` の reply として、初めの報告の env の記述の訂正と補訂の内容を送った（送信の結果は `Message sent`。Board・Sam からの返事はまだ無い）。同じ訂正をもう一度送らなくて良い。
- PR の確認: `4e6ef0f` の push の後、`gh pr view 146` で state は OPEN、head は `4e6ef0f`、file は docs の 2 件だった。`closingIssuesReferences` は空のままである。
- 検証: `git diff --check` だけ。試験・描画の確認・独立の点検は未実施のままである。

## PR を作った時点の状態（2026-12-31。上の節より古い）

- commit `8b6f295` を `docs/144-callback-supply-spec` へ push し、`develop` 向けの docs-only PR [#146](https://github.com/agent-hand/superbash/pull/146)（本文に `Closes #144`）を作った。レビュー・merge はまだである。
- PR を作った直後の `gh pr view 146` では `closingIssuesReferences` が空だった（本文に `Closes #144` は在る）。原因は確かめていない。Issue #144 の Development には、`gh issue develop` で branch `docs/144-callback-supply-spec` が付いている。merge の時に #144 が自動で閉じるかは未確認である。
- この追記より下は、PR を作る前に書いた記録である。

## 実施内容

- `docs/specs/callback-url-supply.md`（第 1 版・草案）を新規に書いた。仕様書だけで、製品コード・試験コード・既存の設定は変えていない。
- 読取りだけの子 2 件（Bantou/HTTP の境界、provider の境界）に事実の確認を頼んだ。provider の境界の報告は 2.6 節に統合した。

## 確認できた事実（詳細と根拠は仕様書 2 章）

- 起動の引数は `--sandbox`・`--host`・`--port` だけ。本体が読む env は `XDG_STATE_HOME`・`HOME` だけ。launchd の雛形が渡す env は `PATH` だけ。
- `feat/50-registration-events` と `feat/47-registration-with-96` の `http.rs` の `bind` は `Events::new(None)` を作る。
- 明示の callback URL に当たる既存の設定は見つからなかった。そのまま流用できる既存の設定は無い。
- Gitea・GitHub の個別コマンドは、設定の値と `callbackUrl` を文字列の一致で照合する（子の報告による。親は該当の行を読み直していない）。

## 提案（未合意。ADR 未確定）

- 案 A: `<state>/superbash/server.json` の `callbackUrl`（起動の時に 1 回読む。新しい引数・env は無い）。値の検査・未設定の時の動作・順序・試験の条件 CS-01〜CS-08 は仕様書 4・5 章。
- 未確定は仕様書 6 章の U-1〜U-9。

## 変更ファイル

- `docs/specs/callback-url-supply.md`（新規）
- `docs/handoff-144-callback-supply-spec.md`（新規。この文書）

## 検証

- 実施: `git diff --check`（commit の前）。
- 未実施: 試験の実行（既知の Red の再実行は #144 が禁じる）、実 Host・実 WebView・実 provider での確認、Markdown と mermaid の描画の確認、第三者による独立の点検。

## 残作業・阻害要因

- Bantou/HTTP の境界の子の報告の本文を、仕様書へ統合していない。子は完了したが、親が報告の本文を読み直せなかった。仕様書の 2.1・2.2・2.4 は親が自分で読んだ範囲だけで書いてあり、2.4 に【未統合】と明記してある。
- provider の境界の子が読めなかった物: Gitea の token 交換の body の `redirect_uri`（`registration.ts` 253 行以降）、GitHub の `app-config.ts` の全文、#88 の S21 の後半。
- Sam のレビューと合意が要る（U-1 の案の選択、U-2 の path の制約など）。合意の前に実装 Issue・独立試験 Issue は切らない。

## 再開の手順

1. `repo/spec-144` で `git status -sb` と `git log --oneline -3` を見る。
2. Bantou/HTTP の境界の確認をやり直すか、子の報告の本文を取り直し、仕様書の 2.1・2.2・2.4 と突き合わせて【未統合】の段を直す。
3. Sam のレビューの決定を受けたら、6 章の未確定を決定に置き換え、版を上げる。
4. 合意の後、#88 P-HK-14 の文言の修正（U-7）、実装 Issue、独立試験 Issue を別に切る。
