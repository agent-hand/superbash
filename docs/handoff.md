# 引継ぎ（全般）

作業別の引継ぎは `docs/handoff-*.md` にある。この文書は、作業別の文書を持たない作業の引継ぎを新しい順に追記する。

## 2026-12-30 #82 独立テスト T-01〜T-15 の追加と PR #92 の提出（#82 の最新の状態）

状態（最新）: テスト専用の PR #92 を `develop` 宛てに作成し、Sam のレビュー待ち。merge はしていない。T-08（MCP 経由・既定待ち）と T-12・T-13・T-15 は不合格のまま提出している。製品コードは変えていない。#47（実装）は未着手（この担当は着手しない）。

対象 branch は `test/82-credential-register`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/test-82`。基点は `c8b4ac5`、commit は `51a4920ec6144dc93246fa5de341a66c076d210a`（push 済み）。指示の元は sam-http（T-08 の進捗の照会と、「追加の長時間試験はせず、`51a4920` のテスト専用 PR をすぐ作成する」という指示）。

### 実施内容

- 仕様書 `docs/specs/credential-register-tool.md`（`5ba723d`）を基に、テストを 3 file 足した（下の「変更 file」）。既存のテストと製品コードは変えていない。
- `test/82-credential-register` を push した（基点 `c8b4ac5` に commit を 1 個足す fast-forward。force は使っていない）。
- PR #92 を作成した: https://github.com/agent-hand/superbash/pull/92 （base `develop`、head `51a4920`、3 file、+809/-0）。本文に、実行手順、項目ごとの結果、T-08 の不合格と根拠、commands 側の不合格の理由を書いた。
- sam-http へ、T-08 の実測結果、指示の受領、PR の URL を報告した（3 通）。
- T-08 の原因の確認用に作った使い捨ての `tests/zz_probe_keepalive.rs`（330 秒待ち）は、Sam の指示で実走を途中で取り消し、file を削除した。commit していない。結果は得ていない。

### 確認できた事実（基点 `c8b4ac5` の製品コードに対する実測）

- Rust 側 `cargo test --test register_submit`（既定）: 3 件合格・1 件 ignore。合格は `register_submit_contract_t01_to_t11`（T-01〜T-07・T-09〜T-11）、`submit_route_timeout_short_t08`（T-08 の補助）、`generated_package_keeps_register_fields_t14`（T-14）。
- T-08（MCP 経由・既定待ち、`register_submit_timeout_t08`、`#[ignore]`）: **不合格**。テスト側の上限 18 分を待っても結果が返らず、1081.20 秒で終了した。葉 `recv-slow` の起動は記録に 1 回残っている。
- T-08 の補助（`Runner::run_scoped_stdin` を直接呼ぶ、待ち 8 秒）: 合格。時間切れの結果を返す。
- commands 側 `node --test`（`npm ci` の後、全体）: 142 件中 137 件合格・4 件不合格・1 件 skip。不合格は新規の T-12・T-13・T-15（2 件）だけ。導出関数が未実装のため。
- commands 側 `node --test tests/credential-manifest.test.js`: 5 件中 1 件合格・4 件不合格。
- `register_submit` の入口は待ち時間を `resolve_timeout(None)`（既定 10 分）に固定している（`packages/superbash/src/mcp/server.rs:154`）。MCP から縮める手段は無い。
- 本体の session は `LocalSessionManager::default()`（`packages/superbash/src/mcp/http.rs:242`）。rmcp 3.11.0 の既定 `keep_alive` は 300 秒。
- 読み戻し（PR 作成の後）: PR #92 は `OPEN`、head は `51a4920`、レビューの判定は空、コメントは 0 件。`repo/test-82` は clean。確認用テストの残プロセスは無い。

### 未確定・未検証

- T-08 が MCP 経由でだけ結果を返さない原因は未確定。rmcp の session の無通信切断（既定 300 秒）は候補で、実行では確かめていない。テスト側の不備の可能性も排除していない。
- T-12・T-13・T-15 は、導出関数の実装の後の再実行をしていない。
- `test/82-credential-register` は `c8b4ac5` を基点にしていて、`develop` の先端（`f98faa2` より後）を取り込んでいない。PR #92 が競合なく merge できるかは確かめていない。
- Linux での実行、clippy、fmt は実施していない。

### 変更 file

- `packages/superbash/tests/register_submit.rs`（T-01〜T-11・T-14。branch `test/82-credential-register`）
- `packages/commands/tests/credential-manifest.test.js`（T-12・T-13・T-15。同上）
- `packages/commands/tests/helpers/credential-manifest.js`（導出関数を読む接点。同上）
- `docs/handoff.md`（この節と、下の節の見出しの注記。`develop` へ直接 commit した）
- git の管理外: `/Users/koube/work/mcp-tools/superbash/.scratch/t82-pr-body.md`（PR 本文の元）

### 残作業・阻害要因

- PR #92 の Sam のレビュー待ち。指摘が来たら同じ branch へ commit を足す。
- T-08 の MCP 経由の不合格の原因調査と修正は、Sam の指示で #47 の担当へ渡す。追加の長時間試験はしない。
- 導出関数（#47）が `packages/commands/src/lib/credential-manifest.ts` の `deriveCredentialManifest` 以外の名前・file で実装された時は、`tests/helpers/credential-manifest.js` の `MODULE` と `EXPORT` の 2 行だけを合わせる。

### 再開の手順

1. `check_messages` で sam-http の返信を確かめる。
2. `gh pr view 92 --repo agent-hand/superbash --json state,reviewDecision,headRefOid,mergeable,comments` で PR の状態を読む。
3. 修正が要る時は `cd /Users/koube/work/mcp-tools/superbash/repo/test-82`、`git status -sb` で clean と `origin` との差を確かめてから始める。
4. Rust 側は `cd packages/superbash && cargo test --test register_submit`。T-08 の既定待ちは `-- --ignored` で、1 回に約 10〜18 分かかる。Sam の指示が無い限り走らせない。
5. commands 側は `cd packages/commands && npm ci && node --test`。

## 2026-12-30 #81 PR #86 の `develop` への統合、#81 の close、専用 worktree と branch の撤収（#81 については最新。#82 の状態は上の節が最新で、この節の「#82 は未着手」は旧い記述）

状態（最新）: PR #86 を `develop` へ merge し、#81 を閉じ、専用の worktree と branch を撤収した。#81 の作業はこれで終わり。#82・#47 は未着手（この担当は着手しない）。文書だけの統合で、製品の完了では無い。

対象 branch は `develop`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/develop`。指示の元は bantou-board の `bb-ki8t99`（統合の指示）と `bb-oraiwk`（統合対象の補足。`5ba723d` からの差分が handoff だけなら `11a5e20` を統合対象にしてよい）。

### 実施内容

- merge の前の確認（読み取りだけ、2026-12-30T14:16:04Z）: Actions は `enabled: false`、`.github/workflows` の file は head と `develop` のどちらも 0、run は `5ba723d` と `11a5e20` のどちらも 0 件、PR #86 は `MERGEABLE` / `CLEAN`、差分は `docs/handoff.md` と `docs/specs/credential-register-tool.md` の 2 file、`5ba723d..11a5e20` の差分は `docs/handoff.md` だけ、仕様書の blob は `c59a88c80b71ccbf37b1b78b0a364d7cccbdd9c6`、#81 の紐付けは PR #86。
- PR #86 を merge commit 方式で merge した（`gh pr merge 86 --merge --match-head-commit 11a5e2016db35bcded0a062477cf0fd6bf9e236b`）。merge commit は `f98faa2493cd63c48382f7e290224c3408074a19`、時刻は 2026-12-30T14:16:46Z。`CONTRIBUTING.md` は merge 方式を定めていないので、承認済みの commit `5ba723d` を履歴に残す方式を選んだ。
- #81 は merge では自動で閉じなかった（宛先が `develop` で既定 branch が `main`）。手で閉じた（理由は completed、2026-12-30T14:17:17Z）。
- 撤収: worktree `repo/spec-81` を `git worktree remove` で外し、local の branch `docs/81-credential-register-spec` を `git branch -d` で消し、remote の同じ branch を `git push origin --delete` で消した。先端の `11a5e20` は `develop` に含まれるので、SHA から復元できる。
- local の `develop` を `f98faa2` へ fast-forward した。

### 確認できた事実（読み戻し、2026-12-30T14:17:23Z）

- PR #86 は `MERGED`、merge commit は `f98faa2`。
- `origin/develop` の先端は `f98faa2`。`5ba723d` と `11a5e20` はどちらも `develop` の祖先。
- `c8b4ac5..f98faa2` の差分は `docs/handoff.md` と `docs/specs/credential-register-tool.md` の 2 file だけ。
- `develop` の上の `docs/specs/credential-register-tool.md` の blob は `c59a88c80b71ccbf37b1b78b0a364d7cccbdd9c6`（承認済みと同じ）。
- #81 は `CLOSED`（`COMPLETED`）。
- `f98faa2` の Actions の run は 0 件。Actions は `enabled: false`。
- `git worktree list` は `repo/develop`・`repo/spec-84`・`repo/test-82` の 3 個。`repo/spec-81` は無い。`*81-credential*` の branch は local にも remote にも無い。

### 未確定・未検証

- 本体が生成した package に `register` が残る事は、コードを読んだだけで、実行では確かめていない（仕様書の T-14 で確かめる事項）。
- 仕様書の mermaid の図は、GitHub の上での表示を確かめていない。
- build・test は実施していない（文書だけの変更）。
- `git merge-tree --write-tree` による競合の試算は終了コード 128 で失敗した。原因は調べていない。競合が無い事は、`develop` の先端が merge-base と同じ `c8b4ac5` だった事と、GitHub の `MERGEABLE` / `CLEAN` で判断した。
- `repo/spec-84` と `repo/test-82` は別の作業の worktree で、この担当は触れていない。`repo/test-82` は `c8b4ac5` のままで、`f98faa2` を取り込んでいない。

### 変更 file

- `docs/handoff.md`（この節と、下の節の見出しの注記。`develop` へ直接 commit した）

### 残作業・阻害要因

- #81 の残作業は無い。
- #82（独立試験）は、承認済みの仕様書（commit `5ba723d`、blob `c59a88c`）を基に別の担当が行う。#47（実装）は #82 の後。
- 最終の PR で仕様書が承認内容から変わる場合は、Sam の再レビューが必須。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/develop`、`git fetch origin`、`git status -sb` で `origin/develop` との差が無い事を確かめる。
2. `git rev-parse origin/develop:docs/specs/credential-register-tool.md` が `c59a88c80b71ccbf37b1b78b0a364d7cccbdd9c6` を返す事を確かめる。
3. #82 に着手する担当は、`repo/test-82` で `develop` の先端を取り込んでから始める。

## 2026-12-30 #81 仕様書の承認と S06 の記録、親（`develop`）への統合の引継ぎ（旧い状態。最新は上の節。この節の「merge はしていない」は merge の前の記述）

状態（最新）: 仕様書の第 3 版を Sam が承認した。#81 の S01〜S06・E01〜E06 にチェックを入れ、承認済みの固定 SHA と blob を #81 に記録した。PR #86 は OPEN のままで、merge はしていない。#82・#47 は未着手（この担当は着手しない。#82 は別の担当が行う）。文書だけの承認で、製品の完了では無い。

対象 branch は `docs/81-credential-register-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-81`、PR は #86（宛先 `develop`）。指示の元は bantou-board の `bb-wtfnbk`（Sam の承認の中継）。承認は [PR #86 のコメント](https://github.com/agent-hand/superbash/pull/86#issuecomment-8223565094)（2026-12-30T14:12:07Z）。

### 承認済みの仕様書

- 固定 commit SHA: `5ba723d5da5bdbfef322f203e10170afabe7993d`
- 仕様書の blob SHA: `c59a88c80b71ccbf37b1b78b0a364d7cccbdd9c6`（`docs/specs/credential-register-tool.md`）
- 承認の範囲（承認コメントの記載）: J1（P-DEC-1〜7）と J2（現行の入口・結果・委譲の流用）を、#81・#82・#47 の範囲内の Sam の技術判断として承認。本人が新しく合意した事項という意味では無い。受入の対象は、共通宣言の一元化、既存 I/F の維持、独立試験 T-01〜T-15。個別の Gitea の移行、OAuth・file の実装、project 共有の実装、Host、公開は含まない。
- 最終の PR で仕様書が承認内容から変わる場合は、再レビューが必須。

### 実施内容

- #81 の本文: S01〜S06・E01〜E06 の 12 個にチェックを入れ、末尾に「承認済み仕様書（S06 / E06）」の節（固定 SHA・blob・承認コメントの URL）を足した。
- #81 へのコメント: 各 S/E の証拠の表、承認の範囲、制約の確認、未検証の項目を書いた（[issuecomment-8223604612](https://github.com/agent-hand/superbash/issues/81#issuecomment-8223604612)）。
- この追記を同じ branch へ commit した。そのため PR #86 の head は `5ba723d` の次の commit になる。この commit は `docs/handoff.md` だけを変え、仕様書は変えていない。

### 確認できた事実

- #81 の読み戻し（2026-12-30T14:13Z）: チェック済み 12、未チェック 0、本文に固定 SHA と blob がある、state は OPEN。
- 承認の時点の PR #86: head は `5ba723d`、OPEN、宛先 `develop`、差分は `docs/specs/credential-register-tool.md` と `docs/handoff.md` の 2 ファイル、`closingIssuesReferences` に #81。
- SHA `5ba723d` の Actions の run は 0 件。

### 未確定・未検証

- 本体が生成した package に `register` が残る事は、コードを読んだだけで、実行では確かめていない（仕様書の T-14 で確かめる事項）。
- 仕様書の mermaid の図は、GitHub の上での表示を確かめていない。
- build・test は実施していない（文書だけの変更）。
- PR #86 の merge の可否（`mergeable`）は、承認の直後の読み取りでは `UNKNOWN` だった。

### 変更 file

- `docs/handoff.md`（この追記と、下の節の見出しの注記）

### 残作業・阻害要因（親への統合）

- PR #86 を `develop` へ統合する作業は、この担当は行っていない。統合する人への注意は次のとおり。
  - 統合の前後で、`docs/specs/credential-register-tool.md` の blob が `c59a88c80b71ccbf37b1b78b0a364d7cccbdd9c6` のままである事を確かめる。変わる場合は Sam の再レビューが要る。
  - `docs/handoff.md` は `develop` の側の追記と衝突し得る。衝突した時は、両方の節を残す。
  - 宛先は `develop` で、repo の既定 branch は `main`。PR の merge だけでは #81 が自動で閉じない場合がある。その時は #81 を手で閉じる。
  - GitHub Actions は使わない。
- #82（独立試験）は、固定 SHA `5ba723d` から別の担当が着手する。#47（実装）は #82 の後。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-81`、`git fetch origin`、`git status -sb` で `origin/docs/81-credential-register-spec` との差が無い事を確かめる。
2. `git rev-parse origin/docs/81-credential-register-spec:docs/specs/credential-register-tool.md` が `c59a88c80b71ccbf37b1b78b0a364d7cccbdd9c6` を返す事を確かめる。
3. `gh pr view 86 --repo agent-hand/superbash --json state,headRefOid,mergeable,closingIssuesReferences` で PR の状態を読み、Sam の指示に従って統合する。
4. 統合の後、`develop` の上で 2 の blob を確かめ、#81 の state を読む。

## 2026-12-30 #81 仕様書の第 3 版（PR #86 の再レビューの残り 1 点への修正）（旧い状態。最新は上の節）

状態（再提出の時点。今は上の節のとおり承認された）: 再レビューの残り 1 点（6.1 の宣言の一元化）を直し、同じ branch へ commit を足して再提出した。Sam のレビュー待ち。仕様は承認されていない。S06（承認済み SHA の固定）は未実施。#82・#47 は未着手（禁止されている）。

対象 branch は `docs/81-credential-register-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-81`、PR は #86（宛先 `develop`）。指示の元は bantou-board 経由の Sam の再レビューで、内容は [PR #86 のコメント](https://github.com/agent-hand/superbash/pull/86#issuecomment-8223395038)。修正の前の head は `d6aca39`。

### 実施内容

- `docs/specs/credential-register-tool.md` を第 3 版にした（377 行 → 407 行）。直したのは 6.1、6.5 の表の 1 行、7 章の T-12〜T-15、8 章の前書きの 1 文、9 章、11 章の 2 行、冒頭の状態の行、2 章の 1 文、5 章の注意の 1 行。他の章は変えていない。仕様書とこの追記は同じ commit（`d6aca39` の次）に入れた。force push はしていない。
- 6.1: 第 2 版の案（`CredentialManifest` を別に書き、test で toolconfig と照合する）を取り下げた。手書きの定義が 2 つ残るためである。替わりの案は、欄を手で書く場所を toolconfig の `register.screen.fields`（A）だけにし、`CredentialManifest` の欄（B）を commands の共通の関数が実行時に A から導出する物（P-DEC-1〜7）。A（宣言）と B（`CredentialProvider`。実行時の契約）の責務の区別を表で書いた。
- 7 章: T-12 を導出の試験に替え、T-13（A だけの変更で検査が変わる）・T-14（本体が生成した package に `register` が残り、`dist` から届く）・T-15（`register` の無い command と、toolconfig の無い場所は誤り）を足した。
- 9 章: Sam に求める判断を J1（6.1）と J2（6.2〜6.4）の 2 件にした。第 2 版の J3・J4 と、#47 の旧い条件とのズレは、再レビューの記載に従い、判断を求めない事項へ移した。

### 確認できた事実（基点 `c8b4ac5` のコードを読んだ結果）

- commands の `src/lib/manifest.ts` の `loadManifest`・`toolCommands` は、source からも build 済みの `dist` からも上へたどって `.manifest/toolconfig.json` を読む。今の利用元は `help.ts`。file の path を引数で受け取れる。
- commands の `package.json` の `files` は `.manifest/` と `tools/`。
- 本体は、新記法では `prepare.rs` が `ToolConfig` を serialize した値を `generate.rs` が生成物の `.manifest/toolconfig.json` へ書く。旧の経路は file を写す。`Command.register` は `Serialize` を持ち、`skip_serializing_if = "Option::is_none"` である。
- B の欄は source の literal（Gitea は `src/gitea/lib/credential.ts` の `giteaProvider` の中。欄は `token` だけ）。
- commands の test は `node --test`。`tests/*.test.js` は `src/lib/*.ts` を直接 `require` している。
- 読み戻し（script）: 407 行、表の列数の不揃いは 0、code fence は閉じている、P-DEC-1〜7 と T-01〜T-15 の参照がある。

### 未確定・未検証

- 6 章の提案（P-DEC・P-IF・P-RES・P-DLG）は未承認。6.1 の導出案は Sam のレビュー上の技術案を受けた物で、本人の合意では無い。
- 生成した package に `register` が残る事は、コードを読んだだけで、実行では確かめていない。仕様書では T-14 で確かめる事項にしてある。
- 導出の関数は書いていない（実装は #47）。関数の名前と置く file は仕様書で固定していない。
- Gitea の provider を導出へ移すと、B の宣言は `url` と `token` になる。この移行は個別 command の対応で、行っていない。
- 2.1 の R 番号は、PR コメントにある Sam の再照合の結果の引用で、作成者は会話の原文を見ていない。
- 3.2 の mermaid の図は、GitHub の上での表示を確かめていない。
- build・test は実施していない（文書だけの変更）。

### 変更 file

- `docs/specs/credential-register-tool.md`（上の箇所）
- `docs/handoff.md`（この追記と、下の節の見出しの注記）

### 残作業・阻害要因

- Sam のレビューと、J1・J2 の判断。これが無いと S06 へ進めない。
- S06 は承認の後だけ行う。PR #86 の merge は行っていない。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-81`、`git fetch origin`、`git status -sb` で `origin/docs/81-credential-register-spec` との差が無い事を確かめる。
2. `gh pr view 86 --repo agent-hand/superbash --json state,headRefOid,closingIssuesReferences,reviews,comments` で、レビューの状態を読む。
3. 指摘を受けたら、指摘の範囲だけを直して同じ branch へ commit を足す（force はしない）。
4. 承認を受けたら、その時の head SHA を S06 として #81 と Sam へ報告する。#47 のタスクと 7 章の T 番号の対応は、承認の後に Sam が Issue の側で整える。

## 2026-12-30 #81 仕様書の第 2 版（PR #86 のレビュー差戻しへの修正）（旧い状態。最新は上の節）

状態（再提出の時点。今は上の節のとおり第 3 版を再提出した）: 差戻しの必須 4 点を受けて仕様書を書き直し、同じ branch へ commit を足して再提出した。Sam の再レビュー待ち。仕様は承認されていない。S06（承認済み SHA の固定）は未実施。#82・#47 は未着手（禁止されている）。

対象 branch は `docs/81-credential-register-spec`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-81`、PR は #86（宛先 `develop`）。指示の元は bantou-board の `bb-g0y7j8`（Sam の差戻しの中継）。差戻しの内容は [PR #86 のコメント](https://github.com/agent-hand/superbash/pull/86#issuecomment-8223141170)。

### 実施内容

- `docs/specs/credential-register-tool.md` を第 2 版として全体を書き直した（444 行 → 377 行、0〜11 章）。仕様書とこの追記は同じ commit（`8851ea2` の次）に入れた。force push はしていない。
- 必須 1: 【合意】を、Sam が会話の原文を再照合した物（R1・R6・R7a・R7b・R8・R9）だけにした。Issue の本文や引継ぎだけにある記載（旧版の R2〜R5・R10、R7 の header の名前と型）は【Issue 記録】（I 番号。未確定）へ移した。
- 必須 2: `tools_list` と画面の提供を 10 章の参照事項にし、#81・#82 の終了条件から外した。
- 必須 3: 宣言の二重管理を 3.1・3.2 に図と型で書いた。一元化の候補を 1 つだけ【提案】（未承認）として 6.1 に出した（正本を toolconfig の `register` にし、`CredentialManifest` を test で照合する）。入口・結果・委譲は現行を流用する案（6.2〜6.4）で、道具・認可方式・引数の制約は足していない。
- 必須 4: 【合意】だけの仕様項目（S-01〜S-06。5 章）と、提案を承認した場合のテスト条件（T-01〜T-12。7 章）を別の表に分け、入口・入力・期待結果・異常条件を付けた。
- 旧版の未確定 13 件（U1〜U13）は、Sam に求める判断 4 件（J1〜J4。9 章）と、仕様にしない物（8 章）に整理した。旧版の番号との対応は 11 章。

### 確認できた事実（基点 `c8b4ac5` のコードを読んだ結果）

- `packages/commands/.manifest/toolconfig.json` は git で管理された手書きの file で、README は manifest を正本としている。`CredentialManifest`（TS の source）はここから作られておらず、両者を照合する仕組みは無い。
- Gitea の例: toolconfig の欄は `url` と `token`、`CredentialManifest` の欄は `token` だけ。
- 本体は葉の stdout・stderr を取り込むが、`register_submit` の結果には `ok`・`exit_code`・`timed_out` しか使わない。
- `CredentialProvider` を持つ command は Gitea だけ。
- 読み戻し（script）: 377 行、表の列数の不揃いは無い、【未確定】の残りは 0。

### 未確定・未検証

- 6 章の提案（P-DEC・P-IF・P-RES・P-DLG）は未承認。7 章の条件は、承認された提案に対応する行だけが有効になる。
- 2.1 の R 番号は、PR コメントにある Sam の再照合の結果の引用で、作成者は会話の原文を見ていない。
- 5 章の S-02 の異常条件と、S-05・S-06 を合わせた読みは、作成者の読み取り（J4 で確認を求めている）。
- 3.2 の mermaid の図は、GitHub の上での表示を確かめていない。
- build・test は実施していない（文書だけの変更）。

### 変更 file

- `docs/specs/credential-register-tool.md`（全体を書き直した）
- `docs/handoff.md`（この追記と、下の旧い節の見出しの注記）

### 残作業・阻害要因

- Sam の再レビューと、J1〜J4 の判断。これが無いと S06 へ進めない。
- S06 は承認の後だけ行う。PR #86 の merge は行っていない。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-81`、`git fetch origin`、`git status -sb` で `origin/docs/81-credential-register-spec` との差が無い事を確かめる。
2. `gh pr view 86 --repo agent-hand/superbash --json state,headRefOid,closingIssuesReferences,reviews,comments` で、再レビューの状態を読む。
3. 指摘を受けたら、指摘の範囲だけを直して同じ branch へ commit を足す（force はしない）。J1・J2 が承認されたら、7 章の T 番号と #47 のタスクの対応を付け直す（旧版の 8.5 は削ってある）。
4. 承認を受けたら、その時の head SHA を S06 として #81 と Sam へ報告する。

## 2026-12-30 #81 credential 登録 MCP ツールの詳細仕様書（草案）の作成と PR #86 の提出（旧い状態。最新は上の節）

状態（提出の時点。今は上の節のとおり差戻しを受けて第 2 版を再提出した）: S01〜S05 は提出済みで、Sam のレビュー待ち。S06（承認済み SHA の固定）は未実施。仕様は承認されていない。

対象 branch は `docs/81-credential-register-spec`（基点は `develop` の `c8b4ac5`）、worktree は `/Users/koube/work/mcp-tools/superbash/repo/spec-81`。PR は #86（宛先 `develop`、OPEN）。指示の元は bantou-board の `bb-w0ww2k` と sam-http の補足。

### 実施内容

- #81・#47・#80・#82・#43・#54・#50・#48 の本文と、基点のコード（`packages/commands/src/lib/credentials.ts`、`packages/superbash/src/mcp/apps.rs`・`server.rs`・`exec.rs`、`toolconfig.schema.json`、gitea の登録 command）を読んだ。
- `docs/specs/credential-register-tool.md` を新規に書いた（444 行、0〜9 章）。記述を【合意】【現行】【未確定】に区分した。
- commit `79915b8`（仕様書 1 ファイルだけ）を push し、PR #86 を作った。
- PR #86 と #81 の Development の紐付けを、GraphQL の `addCloseIssueReferences`（入力は `issueId` と `pullRequestIds`）で作った。
- この追記を同じ branch へ commit した。そのため PR #86 の head は `79915b8` の次の commit になる。仕様書の内容は `79915b8` から変えていない。

### 確認できた事実

- PR 本文の `Closes #81` だけでは紐付かなかった（作成直後の `closingIssuesReferences` は空）。repo の既定 branch は `main`、PR の宛先は `develop`。
- mutation の後の読み戻し（2026-12-30T13:52Z 頃）: #81 の `closedByPullRequestsReferences` に #86、PR #86 の `closingIssuesReferences` に #81、#81 の timeline に `ConnectedEvent`（13:52:35Z）がある。#81 は OPEN。
- GitHub Actions: repo 設定は `enabled: false`、`.github/workflows` は無い。SHA `79915b8` の run は 0 件（`actions/runs?head_sha=` の `total_count`）。
- ADR の文書は repo に無い。
- 仕様書の中の参照番号（R1〜R10・D1〜D8・U1〜U13・F1〜F7・N1〜N6・A1〜A6）は、どれも定義の範囲内（script で数えた）。

### 未確定・未検証

- 未確定事項 U1〜U13 は、仕様書では決めていない。Sam の判断が要る。影響の大きい順は仕様書の 9.3。
- 仕様書の R1・R8・R9 は Sam の照合結果の引用で、作成者は会話の原文を見ていない。
- R7（project header の採用）は `docs/handoff-credentials.md` の記録だけを確認した。
- 仕様書の内容のレビューは受けていない（#81 は、作成者だけでレビューを完結させないと定めている）。
- build・test は実施していない（文書だけの変更）。

### 変更 file

- `docs/specs/credential-register-tool.md`（新規。`79915b8`）
- `docs/handoff.md`（この追記）

### 残作業・阻害要因

- Sam の仕様レビューと、U1〜U13 の判断。これが無いと S06 へ進めない。
- S06: 承認された後に、承認済みの SHA を固定して #81 へ記録する。承認の前には行わない。
- PR #86 の merge は行っていない。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/spec-81`、`git fetch origin`、`git status -sb` で `origin/docs/81-credential-register-spec` との差が無い事を確かめる。
2. `gh pr view 86 --repo agent-hand/superbash --json state,headRefOid,closingIssuesReferences,reviews,comments` で、レビューと紐付けの状態を読む。
3. Sam の指摘・判断を受けたら、仕様書の該当する章と 5 章の U の表を直し、同じ branch へ commit を足す（force はしない）。
4. 承認を受けたら、その時の head SHA を S06 として #81 と Sam へ報告する。

## 2026-12-30 作業フォルダとリモート branch の整理、branch 運用の規約化

状態: 完了。対象 branch は `develop`、worktree は `/Users/koube/work/mcp-tools/superbash/repo/develop`（通常の clone。追加の worktree は無い）。

### 実施内容

- 作業フォルダ `/Users/koube/work/mcp-tools/superbash` の配下を `repo/develop/`（`agent-hand/superbash` の `develop` の clone）だけにした。Claude Code が管理する `.claude/` は残した。
- `agent-hand/superbash` のリモート branch を 26 本削除した。
  - `develop` の祖先に入っていた 13 本: `feat/71-version-release`・`feat/host-cidr`・`feat/toolset-config-next`・`feat/toolset-fetch-next`・`feat/toolset-manifest-next`・`feature/74-no-actions`・`feature/sb-exec-cli`・`feature/sb-exec-connection`・`feature/sb-exec-design-docs`・`feature/sb-exec-prepare`・`feature/sb-exec-prepare-accept`・`feature/sb-exec-runner`・`feature/sb-exec-spec-docs`
  - PR がマージ済みで、PR の head SHA とリモートの先端が一致していた 13 本: `docs/76-verification-publish`（#77）・`docs/superbash-concept`（#37）・`feature/sb-credentials`（#78）・`r0-read-background`（#19）・`s4-move`・`s5-http`・`s6-doc`・`s7-convention`・`s8-nest`・`s9-box`・`s10-sandbox`・`s11-relpath`・`s11-sbfix`（#1〜#9）
- `CONTRIBUTING.md` を追加した（`1f905ed`）。`develop` を開発中の変更を含む最新の branch、`main` を安定版の最新の branch とし、リリース時は version tag と同じ version の `release/v<version>` を切る運用を定めた。
- `main` を `develop` へ merge した（`a14b014`）。merge 前は `main` が `develop` より 47 commit 先行していた（PR #78 の 0.7.0 版上げを含む）。
- `main` を `develop` と同じ `a14b014` まで fast-forward した。PR は経由せず直接 push した。`main` の内容の差分は `CONTRIBUTING.md` の追加だけ。

### 削除したローカルの物（復元できない）

- 旧 clone: `superbash-core`・`ts-b-fetch`（`agent-hand/superbash`）、`superbash-bantou`（別 repo `agent-hand/superbash-bantou` の clone）
- `.scratch`（worktree 25 個とメモ類）・`.jai-command-runs`・`r20-deploy`・`r4-deploy`・`r5-bantou`・`r6-jaitui`・`r7-binone`・`HANDOFF-2026-12-06.md`
- リモートに無かった commit: branch `ts-a/wire-trial`（`ade443c`）・`r20-ci-probe-intel`（`5223b6c`）・`r2-sweep-test`（`bb2b1dc`）、worktree `sb53/mergecheck`・`mergecheck-b`・`mergecheck-c`・`ts-a/wt-cidr-merge`・`r21/review-int` の HEAD
- 未 commit の変更: `sb53/mergecheck`（4 file）・`sb53/mergecheck-b`（5 file）・`r21/review-int`（1 file）・`r20/wt-r10` の未追跡の `STATE.md`

### 確認できた事実

- リモートの branch は `develop`・`main`・`docs/070-release-handoff`（`ec819dc`）・`docs/handoff-070-pack`（`a0763df`）の 4 本（`git ls-remote --heads origin`）。
- `docs/070-release-handoff` と `docs/handoff-070-pack` は `main` にも `develop` にも未マージで、マージ済みの PR も無い。そのため削除していない。
- この文書の commit の前は、`main` と `develop` が同じ commit `a14b014` だった。
- `agent-hand/superbash-bantou` のリモート branch は触っていない。

### 変更 file

- `CONTRIBUTING.md`（新規）
- `docs/handoff.md`（新規。この文書）

### 検証

- 実施: `git ls-remote` でのリモート branch の確認、`git diff --stat origin/main develop` での差分確認、`ls -A` での配下の確認。
- 未実施: build・test（`cargo test` 等）。`main` を `develop` へ merge した後の検証は走らせていない。merge で入った内容の差分は `CONTRIBUTING.md` だけで、code は `main` と同一。

### 残作業

- `docs/070-release-handoff` と `docs/handoff-070-pack` の扱い（マージするか、削除するか）は未決定。
- `CONTRIBUTING.md` の規約のうち、branch 名 `release/v<version>`、切る元を `develop` とする点、リリース後に `develop` へ merge で戻す点は、作成時に補った内容。運用に合わなければ直す。
- この文書の commit は `develop` だけに入る。`main` へは次のリリースで入る。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/develop`
2. `git fetch --prune origin` の後、`git status -sb` で `develop...origin/develop` を確認する。
3. 残作業の 2 本は `git log origin/develop..origin/docs/handoff-070-pack` 等で内容を読んでから扱いを決める。
