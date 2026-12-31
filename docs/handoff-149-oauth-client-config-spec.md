# 引継ぎ: #149 OAuth client 設定の供給契約（仕様案）

- branch: `docs/149-oauth-client-config-spec`（基点 `origin/develop` `0b8ae79`）
- worktree: `repo/spec-149`
- 指示の経路: bantou-board の中継（送り主 sam-http）。`bb-5iv60u`
- Issue: #149（Development の紐付けは `gh issue develop 149 --name docs/149-oauth-client-config-spec --base develop` で作った。`gh issue develop --list 149` に branch が出る事を確かめた）

## 2026-12-31 の状態（初稿の提出の時点）

### 実施した内容

1. #149 の本文、#88（P-HK-13・V3・V4・P-CL-1〜5）、#99（5.5・Q1・Q2）、#100（5.2・GQ-4）、図 `credential-sequence.md`、#89 `credential-interface.md`、ADR 0001 の該当の行を読んだ。
2. 実装を読取りだけで照合した。Gitea: `origin/integration/80-08-gitea-registration` `5af6c63`・`origin/feat/45-gitea-registration` `0a0a151`。GitHub: `origin/feat/46-github-registration` `ee6d8ca` と worktree `repo/impl-46-appconfig`（`ea1339b`）の `docs/handoff-46-github-registration.md`。本体: `origin/feat/47-registration-with-96` `17c8370`、`origin/feat/96-credential-manager` `0a170c1`。
3. #144 の草案（worktree `repo/spec-144`、PR #146、OPEN）の U-5 と 2.1 を読んだ。
4. 仕様案 `docs/specs/oauth-client-config-supply.md`（第 1 版、草案）を作成した。

### 確認できた事実

- GitHub の本番の resolver は無い（`unsetAppConfig` が常に undefined）。Gitea は env `SUPERBASH_GITEA_OAUTH_CLIENTS_FILE` の指す file を読む resolver が在るが、file の注釈は「仮の口で、本番の公開 I/F として承認されていない」と書く。
- 本体に、client の設定を読む・運ぶ経路は無い（`StartContext` に欄が無い。起動の引数・env に該当が無い）。
- #47 の `command_registration` は `env_clear` を呼ばない。
- `--sandbox` の profile は読取りを既定で許し、読取りを拒むのは資格情報の保存の根だけである（profile の文面からの読み）。
- #88 の P-CL-1（本体の側が持つ。節の見出しは【旧案】）と、P-HK-13・#99 Q1・#100 GQ-4（個別の側が解決する・持つ）は、持ち主の書き方が違う。

### 仕様案の結論（全て【提案】。未合意）

- 第一候補は A（個別コマンドの typed resolver が、参照の指す file から自分で読む。本体は読まず、運ばない）。
- A は、`client_secret` の file を sandbox の中の他の tool が読める点（M-4）を解いていない。受け入れない時の代わりは B（本体が読み、登録専用 I/F の stdin で渡す）。
- 契約 CC-1〜CC-11、#144 との境界（6 章）、受入条件の候補 CS-1〜CS-6。

### 本人の決定が要る事（仕様 8.1）

- D-1 供給の構造（A／B）、D-2 sandbox の中からの読取りを受け入れるか、D-3 置き場の参照の方法と名前、D-4 file の形、D-5 provider ごとに別の file か、D-6 GitHub の `client_secret` を同じ file に置くか、D-7 #88 の P-CL-1 の文面の扱い。
- 作成者は D-3〜D-6 を決めていない。新しい path・env の名前を提案していない。

### 変更した file

- `docs/specs/oauth-client-config-supply.md`（新規）
- `docs/handoff-149-oauth-client-config-spec.md`（この文書。新規）

製品コード、試験コード、既存の仕様書、既存の branch は変更していない。

### 検証

- 実施: 引用した ref と行は `git show`・`git grep`・worktree の file の読取りで取った。書いた後に、行番号 4 か所を読み直して直した（Gitea の `ClientConfig` の行、`main.rs` の行、`SANDBOX_ENV`、80-08 の `server.rs`・`exec.rs` の行）。
- 未実施: build、試験の実行、実際の認可、実秘密・実際の設定 file の読取り（docs だけのため。指示でも禁止）。
- 未確認: 仕様 8.2 の U-1〜U-6。特に U-5（`--sandbox` で他の tool が実際に file を読めるか）と、`secrets.ts` の規則で env の path の文字列が伏せられるか（正規表現からの読み）、`handoff-46` 72 行の「`registration.ts` は変えない」の見込み。#88・#99・#100 の全文は読み直していない。本体が読む env の `PATH`・`TMPDIR` は #144 の草案の引用である。

### 残作業・阻害要因

- Sam のレビューと、本人の D-1〜D-7 の決定を待つ。
- #144（PR #146）は未合意。この仕様は #144 の案を前提にしていない。
- 実装（#46 の resolver、#45 の注釈の修正）は、決定の後に各 Issue の担当が行う。この担当は実装しない。

### 次に再開する手順

1. `mcp__agent-messenger__check_messages` で Board の返信（レビューの結果・決定）を読む。
2. 指摘は同じ branch へ追加 commit で直す（同じ PR に載る）。
3. D-1 が決まったら、仕様の 4・5・9 章の【提案】を決定に合わせて書き直し、D-7 の文面の修正は指示が出てから着手する。
4. merge は Sam が行う。この担当は merge しない。

## 2026-12-31 追記 1（追記 2 より古い。PR の作成と、Development の紐付けの状態）

上の「初稿の提出の時点」の節は PR の作成の前の状態である。この節が最新である。

### 実施した内容

1. 初稿を commit `f143baf` として `origin/docs/149-oauth-client-config-spec` へ push した（local と remote の SHA の一致を確かめた）。
2. docs-only の PR #150（base `develop`、OPEN、draft でない）を作成した。本文の 1 行目は `Closes #149`。PR の変更 file は、仕様とこの引継ぎの 2 つだけである。
3. Development の紐付けを、Issue の側と PR の側の両方から読んだ（読取りだけ）。

### 確認できた事実

- Issue の側: #149 の `linkedBranches` に `docs/149-oauth-client-config-spec` が在り、その branch の `associatedPullRequests` に #150（OPEN）が出る。
- PR の側: #150 の `closingIssuesReferences` は空である。#149 の timeline の #150 からの参照は `willCloseTarget: false`、#149 の `closedByPullRequestsReferences` も空である。作成の直後と、20 秒後の 2 回読んで同じだった。
- repository の default branch は `main` で、#150 の base は `develop` である。
- 比較: `develop` 向けの OPEN の PR #146・#128 も `closingIssuesReferences` は空である。#148（`develop` 向け、MERGED）は `[145]` で、#145 の timeline には actor `tamamushi` の `ConnectedEvent`（#148）が在る。

### 未確認・未完了

- PR の側の closing 参照（`Closes #149` が効く状態）は成立していない。原因は確かめていない。base が default branch でない為という読みは作成者の推測である。
- #148 と同じ形にするには、GitHub の画面の Development からの手動の紐付けが要ると読める（#145 の `ConnectedEvent` からの読み。作成者は実行していない。迂回もしていない）。
- このままでは、#150 を `develop` へ merge しても #149 が自動で閉じない見込みである（未確認）。
- PR #150 の review の依頼（`reviewRequests`）は空である。Sam への提出は Board への報告で行う。
- 初稿の節の未実施・未確認（build・試験・実際の認可をしていない、仕様 8.2 の U-1〜U-6）はそのまま残る。

### 次に再開する手順

1. `mcp__agent-messenger__check_messages` で Board の返信（レビューの結果、D-1〜D-7 の決定、PR の側の紐付けの扱い）を読む。
2. PR の側の紐付けは、指示が出た方法で行う。指示が無ければ触らない。
3. 指摘は同じ branch へ追加 commit で直す（PR #150 に載る）。
4. merge は Sam が行う。この担当は merge しない。

## 2026-12-31 追記 2（追記 3 より古い。Sam の内容レビューを受けた第 2 版）

- 指示: Board `bb-5yznrc`（送り主 sam-http）。PR #150 `d1ea803` の内容レビュー。案 A の「他の tool が `client_secret` を読める」は受け入れられないリスクで、第一の推しから外す。B（本体が保護して持ち、登録の葉だけへ渡す）を提案として具体化する。本人への方針の確認は送信済みで、未承認。実秘密の置き場・新しい env は決めない。docs だけ。

### 実施した内容

1. `docs/specs/oauth-client-config-supply.md` を第 2 版にした。冒頭に第 2 版の行を足し、2.5（登録専用の経路の実装）を足し、4 章以降を書き直した。2.1〜2.4・3 章は変えていない（`git diff` の削除行で確かめた）。
2. 4 章: A を第一の推しから外し、B を第一の推しにした。5 章: 保持（本体）と解決（個別の resolver）の区別、契約 CB-1〜CB-14、流れの図。6 章: #144 との境界。7 章: 受入条件の候補 CS-1〜CS-9。8 章: 未決 D-1〜D-13、未確定 U-1〜U-8。9 章: 実装タスクへの対応。
3. 2.5 の行番号は `origin/feat/47-registration-with-96`（`17c8370`）を `git grep`・`git show` で照合して直した。
4. 初めに 2.5 と U-8 へ「#89 の P-23 は未決」と書いたが、誤りだった。`credential-interface.md` 678 行の P-23 は【確定】である（通常の入口からは `RegistrationRequest` を stdin に渡さない。葉の呼出しを断る案は取り下げ）。2.5・CB-4・U-8 を直した。

### 確認できた事実

- 登録の要求は `Registry::create`（`registration.rs` 701 行）・`resume`（525 行）が組む。葉は `run_step` の `run_registration_bounded`（`server.rs` 277 行）で起こされる。登録の経路へ入るのは `credential_ref` が在る時だけ（`server.rs` 236 行）。
- 読取りの拒否は `credential_deny`・`prefix_for_deny`（`exec.rs` 307〜310 行、351〜354 行）。登録の起動にも付く。`--sandbox` が無い時は付かない（`main.rs` 66〜68 行）。
- PR #150 と Issue #149 の相互参照: 第 2 版の push の前の読み戻しで、`gh pr view 150` の `closingIssuesReferences` は `[149]`、Issue #149 の `closedByPullRequestsReferences` は `[150]` だった。両方向が出ているので、`addCloseIssueReferences` をもう一度は実行していない。

### Board への報告

- 第 2 版の commit `7c19cf8` を push した後、`bantou-board` へ `bb-5yznrc` の reply として、結論（B を第一の推し。未承認）、契約の要点、未決 D-1〜D-13、未確定、相互参照の読み戻し、検証の範囲を送った（送信の結果は `Message sent`。Board・Sam からの返事はまだ無い）。同じ報告をもう一度送らなくて良い。
- push の後の読み戻し: PR #150 は OPEN、head `7c19cf8`、file は docs の 2 件、`closingIssuesReferences` は `[149]`。Issue #149 は OPEN、`closedByPullRequestsReferences` は `[150]`。この追記の commit で head は `7c19cf8` より 1 つ進む（内容は引継ぎの追記だけ）。

### 検証

- 実施: `git diff --check`（出力なし）、見出しと 2.5 の読み戻し、行番号の照合。
- 未実施: build、試験、mermaid の描画の確認、独立の点検、実際の認可。5 章は提案で、実装して確かめた物は無い。

### 残作業・阻害要因

- B は未承認である。本人の決定（8.1 の D-1・D-3〜D-13）と Sam の再レビューを待つ。
- 未確定は仕様書 8.2 の U-1〜U-8。特に U-5（読取りの拒否が足した path に効くか）、U-6（80-08・80-07 の統合 branch に `run_registration_bounded` が無い）、U-7（`Record` の書出しと本体の出力の網羅）。
- #88・#99・#100 の全文は読み直していない。

### 再開の手順

1. `repo/spec-149` で `git status`・`git log --oneline -3` を見る。
2. `gh pr view 150 --repo agent-hand/superbash --json state,headRefOid,closingIssuesReferences` で PR の状態を見る。
3. Board・Sam の返事を `check_messages` で読む。決定が来たら、8.1 の該当の行と 5 章を直し、同じ branch へ追加の commit を積む。merge はしない。
4. 作業用の file は `scratch-149/`（worktree の外。commit しない）。

## 2026-12-31 追記 3（最新。第 2 版の提出の後の点検）

追記 2 の「未実施」のうち、mermaid の描画の確認と、仕様書の中の参照の点検を実施した。仕様書は変えていない（head `2445a8f` の文面のまま）。

### 実施した内容と結果

- mermaid の描画: 5.3 の図を取り出し、`npx -y @mermaid-js/mermaid-cli@11` で SVG にした。終了 code は 0。SVG に `Syntax error in text` と `class="error-icon"` の要素は無い。participant 4（箱は上下で 8）、矢印の文 7、Note 2 で、図の元の数と同じである。GitHub の画面での表示は見ていない。
- ID の点検（script）: 表で定義した ID は CB 14・CS 9・D 13・U 8・M 5。重複は無い。本文から参照している ID で未定義の物は無い。第 1 版の ID（`CC-`）の残りは無い。表の列数の不一致は無い。
- 状態の読み戻し（`2445a8f` の時点）: PR #150 は OPEN、base `develop`、review・comment は 0 件。`develop` との差は docs の 2 件だけ。PR #150 → #149、#149 → PR #150 の両方向が出ている。`gh issue develop --list 149` に branch が出る。
- `check_messages` は 2 回とも新着なし。Board・Sam の返事はまだ無い。

### 未実施（変わらない）

- build、試験、独立の点検、実際の認可。5 章の契約は提案で、実装して確かめた物は無い。
- 仕様書 8.2 の U-1〜U-8。

### 残作業・再開の手順

- 追記 2 の「残作業・阻害要因」「再開の手順」のままである。本人の決定（8.1）と Sam の再レビューを待つ。merge はしない。
- 描画に使った一時 file は `scratch-149/mmd/`（worktree の外。commit しない）。
