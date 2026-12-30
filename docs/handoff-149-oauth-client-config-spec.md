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
