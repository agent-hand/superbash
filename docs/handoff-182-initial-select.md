# 引継ぎ: #182 SB-182-initial-select（初期登録画面の単一 select）

- worktree: `/Users/koube/work/mcp-tools/superbash/repo/impl-182-initial-select`、branch: `feat/182-initial-select`（基準 `c11f098`）。
- 変更は全て未 commit・未 push。push / merge / close は指示で禁止されている。
- 指示: bantou-board（`l5xjc8hf`）の instruction `bb-y5fru1`（発信者は sam-http と記載、2026-12-31T03:29:04Z 受信）。範囲は #101 PR172 `d30f09cc` §12.14 の技術候補に限定。T1（実コードを読み最小差分を特定）と、T2/T3（初期 manifest の select options、HTML、候補値の検証）だけ先行可。multiselect・条件分岐・他コマンドの追加は範囲外。Host の別 repository は変更禁止。終了条件は #183 別担当の独立試験。

## 2026-12-31 第 6 版（最新の状態）

第 5 版の「空文字の value の option と同じ name の欄が validate を通るかは cargo で実行していない」「merge 後の base での fmt・test はしていない」は古い状態。base `ebb9e30` で実行した。所見への対応（製品の変更）は変わらず 0 件。この節の commit は文書だけで、枝 `feat/182-initial-select` にだけ在る。

### 実施内容

- `git worktree add --detach ../verify-182-base origin/integration/80-06-credential-manager`（`ebb9e30`）で使い捨ての worktree を作った。
- その `packages/superbash/src/config.rs` の末尾へ一時の試験 mod `review_182_probe` を足し、5 つの形の config を `ToolConfig::validate` へ通して結果を出力した。一時の試験は commit していない。`git checkout --` で戻し、`git status --short` が空である事を見た。
- 戻した後の素の base で `cargo fmt --all -- --check`、`cargo test --lib initial_select`、`cargo test --test register_initial_select_183` を実行した。
- `git worktree remove ../verify-182-base`（force なし、exit 0）で消した。`CARGO_TARGET_DIR` は `impl-182-initial-select/target` を使った。
- 製品の変更・merge・close・force・Actions の起動はしていない。

### 確認できた事実（実測、base `ebb9e30`）

- 一時の試験の出力（どれも `validate` が `Ok(())`）:
  - 必須の select に空文字の value の option（`{"value":"","label":"none"}` と `a`）: `Ok(())`。所見 2 の前半（宣言できる）を再現。
  - 同じ name `k` の text の欄と select の欄: `Ok(())`。所見 6 の前提（name の重複を拒まない）を再現。
  - 同じ name `k` の text の欄 2 つ: `Ok(())`。
  - name が空文字の欄: `Ok(())`（Rust の検査は通る。schema は `minLength: 1`）。
  - 対照（正しい select 1 つ）: `Ok(())`。
- 素の base の `cargo fmt --all -- --check` は exit 0。
- `cargo test --lib initial_select`: 4 passed、0 failed（`config::initial_select_182_tests` の 2 件、`mcp::apps::initial_select_182_tests` の 2 件）。
- `cargo test --test register_initial_select_183`（#183、PR #187 の試験）: 6 passed、0 failed。
- 一時の試験が在る状態で `cargo test select`（名前に select を含む試験だけ）を実行し、出力の抜き出しに FAILED と error の行は出なかった。
- 片付けの後: `../verify-182-base` は無い。`impl-182-initial-select` の `git status -sb` は origin と一致で変更なし。

### 未実施・未検証

- 所見 2 の後半（必須の select で空文字の候補を送ると `plan_submit` が拒む）と、所見 6 の `plan_submit` の挙動（同じ name の時に最初の欄だけで検査する）は実行していない。コードの読みのまま。
- 所見 1・3・4 の browser の挙動は実行していない。
- base `ebb9e30` での clippy と全体試験（filter なしの `cargo test`）はしていない。既存ベース Red（clippy `exec.rs:351`、全体試験 5 対象）は第 1 版の実測のまま。
- 実物の Host での select の動作は未検証。
- 所見への対応（製品の変更）は 1 件もしていない。

### 残作業・阻害要因

- 所見の扱い（別 Issue にするか、どの枝で直すか）は Board・Sam の判断待ち。この節の時点で `check_messages` は新着なし。#182 は閉じているので、指示なしに製品は変えない。
- #80 項目 9 への合流は親担当（第 3 版の実測）。

### 再開の手順

1. `check_messages` で Board・Sam の返信を読む。
2. 対応の指示が出たら、`git fetch origin --prune` の後、`origin/integration/80-06-credential-manager` の先端から新しい枝を切る。`feat/182-initial-select` は merge 済みなので製品の commit を足さない。
3. この節の 5 つの形を、拒む事を確かめる試験として先に書き（今は通るので Red になる）、その後に `check_field_options` と name の検査を直す。`plan_submit` 側の再現（所見 2 の後半・6）も同じ枝で試験にする。

## 2026-12-31 第 5 版（古い状態。第 6 版で更新）

第 4 版の「Sam のレビュー待ち」「subagent の結果は未着」「merge の時に #182 が閉じるかは未確認」は古い状態。PR #188 は merge 済み、#182 は閉じた。独立レビューの所見が出た。この節の commit は文書だけで、枝 `feat/182-initial-select` にだけ在る（base へは入っていない）。

### 実施内容

- 独立レビューの委任を 3 回行った。run 15043 と run 15197 は道具ブロックを出しただけで終わり、所見は 0 件。3 回目（run 15289）は差分と周辺コードを依頼文へ埋め込み、道具なしで報告させ、所見 12 件を得た。
- レビューが「確認できず」とした点を read-only で実測した（下記）。
- PR #188 と #182 の状態、base の先端を読み取りで確かめた。
- 製品の変更・merge・close・force・Actions の起動はしていない。

### 確認できた事実（実測）

- PR #188: MERGED、mergedBy `tamamushi`、mergedAt 2026-12-31T04:28:11Z、merge commit `4eec24755ff4a22590e6234e999bf48c9d6cf68e`、head `a130adc`、base `integration/80-06-credential-manager`。この作業では merge していない。
- Issue #182: CLOSED、stateReason COMPLETED、closedAt 2026-12-31T04:29:01Z。
- `git fetch origin --prune` の後、`origin/integration/80-06-credential-manager` は `ebb9e30`（PR #187 `test/183-initial-select-test` の merge。その 1 つ前が `4eec247`）。`e5df361` と `a130adc` は base の祖先（`git merge-base --is-ancestor` が 0）。
- remote の枝 `feat/182-initial-select` は残っている。
- `register.js`（e5df361）に `innerHTML`・`outerHTML`・`insertAdjacentHTML`・`document.write`・`setAttribute`・`eval(`・`Function(` の行は無い（grep の出力が空）。
- `config.rs`（e5df361）の `validate_registration` の walk が `register.screen.fields` に行う検査は `check_field_options` だけ。`screen.fields`・`f.name`・`field.name` の grep に、欄の name の重複・空を拒む行は出ない。追加入力の画面の `parse_screen`（registration.rs 154 行）は name の空と重複を拒む。
- `validate_values`（registration.rs 243 行）は検査を通った欄を `out` へ入れる。必須で無い select の空は `continue` で `out` へ入らない。初期画面の `plan_submit` は values をそのまま stdin と input へ入れる。
- `step_html`（apps.rs 447-466 行）の select の出力は `<select id name{multiple}{required}>` と `<option value>` で、初期画面と同じ形。
- `screen_html`・`screen_html_with` の呼出しは apps.rs の 512・514・580 行だけ。

### 独立レビュー（run 15289）の所見（未対応。重大度はレビューの付けた物）

レビューは貼った資料だけを読んだ物で、cargo も browser も実行していない。browser の挙動に関する部分はレビュー側の推論。

1. 重大: 必須で無い select に「選ばない」を送る手段が UI に無い（宣言した option だけを出し、空の option を足さない）。
2. 重大: 空文字の value の option を宣言できる（`check_field_options` も schema も拒まない）。必須の select では、その候補を選んでも `plan_submit` と register.js が「必須の欄が空」で拒む。
3. 中: 必須の select は、利用者が選ばなくても最初の候補が送られる。
4. 中: 送信成功の後、select へ `field.value = ""` をしてから `selectedIndex` を戻す経路は、空文字の value の option の有無で結果が変わる。
5. 中: schema と Rust の検査のずれ。schema だけ通る形: select で options なし、select で無い欄の options、value の重複、value の空文字。
6. 中: 同じ name の欄が複数ある時、`plan_submit` は最初の欄だけで検査する。上の実測の通り、config.rs の grep に name の重複を拒む行は出ない。
7. 軽微: 必須で無い select の空文字が stdin と input に残る（追加入力の画面では落ちる）。
8. 軽微: 画面 HTML の `<style>` の selector に select が無い（App 経由の表示は register.html の CSS が担う）。
9. 情報: escape と CSP は資料の範囲で足りる。`&` を含む value の往復は試験に無い。
10. 情報: text・password の出力と、select の無い画面の register.js は基点と同じに読める。
11. 情報: 1 つの `.field` に select と input の両方がある時、register.js は select を採る（製品の HTML では起きない）。
12. 情報: 試験が確かめていない物: register.js の全体、必須の select の既定の選択、成功後の selectedIndex、空文字の option、同名の欄、schema の条件、追加入力の画面との stdin の差。

### 未実施・未検証

- 上の所見への対応（製品の変更）は 1 件もしていない。所見は merge 済みの `e5df361` に対する物。
- 所見 1・3・4 の browser の挙動は実行して確かめていない。
- 同じ name の欄 2 つの config が実際に validate を通るか、空文字の value の option が通るかは、cargo で実行していない（コードの読みと grep だけ）。
- 既存ベース Red（clippy `exec.rs:351`、全体試験 5 対象）の再実行、merge 後の base（`ebb9e30`）での fmt・clippy・test はしていない。#183 の試験（PR #187）と合わせた結果も未確認。
- 実物の Host での select の動作は未検証。

### 残作業・阻害要因

- 所見の扱い（別 Issue にするか、どの枝で直すか）は Board・Sam の判断待ち。#182 は閉じているので、指示なしに製品は変えない。
- #80 項目 9（`integration/80-09-npm-registration`）への合流は親担当（第 3 版の実測: 3 file が競合）。

### 再開の手順

1. `check_messages` で Board・Sam の返信を読む。
2. 対応の指示が出たら、`git fetch origin --prune` の後、`origin/integration/80-06-credential-manager` の先端（この節の時点で `ebb9e30`）から新しい枝を切る。`feat/182-initial-select` は merge 済みなので製品の commit を足さない。
3. 先に所見 2・6 を cargo の試験で再現してから直す（空文字の value の option、同じ name の欄）。

## 2026-12-31 第 4 版（古い状態。第 5 版で更新）

第 3 版の「push・PR は未実施」は古い状態。push、draft PR、Development の連結まで済んだ。この節の commit は文書だけの変更で、製品は `e5df361` のまま。

### 実施内容

- 提出の前に `git fetch origin --prune` を行い、`origin/integration/80-06-credential-manager`（`c11f098`）との差分を確かめた。
- `gh issue develop 182 --name feat/182-initial-select --base integration/80-06-credential-manager` で #182 の Development に枝を紐付けた（remote に `c11f098` の枝が出来た）。
- `git push -u origin feat/182-initial-select:feat/182-initial-select`（force なし、`c11f098..8c19789` の fast-forward）。
- draft PR #188 を作った: https://github.com/agent-hand/superbash/pull/188 （base `integration/80-06-credential-manager`、本文の 1 行目は `Closes #182`）。
- 本文の `Closes #182` だけでは連結が付かなかったので、GraphQL の `addCloseIssueReferences`（入力は `issueId` と `pullRequestIds`。`docs/handoff.md` の PR #86 の記録と同じ方法）を 1 回実行した。
- PR 本文の下書きに使った作業ディレクトリ直下の一時 file `.pr-182-body.md` は削除した。
- merge・close・force・追加の製品変更・GitHub Actions の起動はしていない。

### 確認できた事実（実測）

- 提出の前: 基点との差は 0/4（`e5df361`・`ce137ce`・`aeee289`・`8c19789`）。`git diff --name-status origin/integration/80-06-credential-manager...HEAD` は 6 file（引継ぎ文書 1 と製品 5: `register.html`・`register.js`・`config.rs`・`mcp/apps.rs`・`toolconfig.schema.json`）、+460/-26。`e5df361` と HEAD の間で、引継ぎ文書を除く差分は空。
- PR #188（連結の後の読み戻し）: OPEN、draft、base `integration/80-06-credential-manager`、head `8c197897de518a2af2e7e4b30f0e27a1abaa3cac`、changedFiles 6、+460/-26、`closingIssuesReferences` に #182。この節の commit の push で head は 1 つ進む（`gh pr view 188 --json headRefOid` で見る）。
- Issue #182（同じ読み戻し）: OPEN、`linkedBranches` に `feat/182-initial-select`、`closedByPullRequestsReferences` に #188（draft、OPEN）、timeline に `ConnectedEvent`（2026-12-31T04:21:56Z、actor `tamamushi`、PR #188）。
- 連結の前: PR #188 の `closingIssuesReferences` は 3 回の読み直しで空、#182 の timeline の #188 からの参照は `willCloseTarget: false` だった。repo の default branch は `main`。
- `.github/workflows` の一覧は空、`gh pr checks` は「no checks reported」、`gh run list --branch feat/182-initial-select` の出力は空。
- `git fetch` で `origin/test/183-initial-select-test` が新しく見えた（#183 側の push。この作業では触っていない）。

### 未実施・未検証

- 別 subagent（run 15043）の `e5df361` の read-only レビューの結果は、この節の commit の時点で未着。届いたら Board へ報告する。PR 本文の「結果は未着」もその時点の状態。
- 既存ベース Red（clippy `exec.rs:351` の 1 件、全体試験 5 対象）の再実行はしていない。第 1 版の実測のまま。commit の後の fmt・test の再実行もしていない。
- PR #188 を merge した時に #182 が自動で閉じるかは未確認（merge は行わない）。
- 第 2 版の未実施・未検証（実物の Host、browser での動作など）は変わらず残る。

### 残作業・阻害要因

- Sam のレビュー待ち。merge・close、#80 項目 9（`integration/80-09-npm-registration`）への合流は親担当。80-09 へ載せると 3 file が競合し、select の前提も無い（第 3 版の実測）。
- subagent のレビュー結果の受領と報告。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/impl-182-initial-select`、`git status -sb` が空で origin と一致、`git log -6 --oneline` を見る。
2. `gh pr view 188 --json state,isDraft,headRefOid,baseRefName,closingIssuesReferences,reviews,comments` で PR の状態とレビューを読む。
3. `check_messages` で Board・Sam の返信を読む。subagent（run 15043）の結果が届いていれば Board へ報告し、この文書へ足す。
4. 製品の変更・merge・close は指示が出るまで行わない。

## 2026-12-31 第 3 版（古い状態。第 4 版で更新）

第 2 版の「push・PR。指示が出るまで行わない」は指示 `bb-d6v74o`・`bb-irq15a` で更新された。この節の commit の時点では push・PR は未実施。結果は後の追記を見る。

### 実施内容

- Board の instruction `bb-d6v74o`（発信者は sam-http と記載、2026-12-31T04:15:40Z）を受領し、受領の reply を送信した。内容は、#182 の正式 PR 提出（名称 SB-182-initial-select-pr、Issue の Development 紐付け、通常 push、機能 9 の統合基点を確認して draft PR、Closes #182）、製品 5 file の差分要点と既存ベース Red のレビュー、別 subagent の差分 read-only レビュー。追加の製品変更なし、force・実認可・Actions・merge/close 禁止、ベース不整合なら先に報告し無理に push しない。
- `git fetch origin --prune` の後、統合基点を read-only で確認した。製品・試験の変更はしていない。
- ベース不整合を Board へ `bb-d6v74o` の reply として報告した（pull、送信の結果は「Message sent」）。
- Board の instruction `bb-irq15a`（発信者は sam-http と記載、2026-12-31T04:18:00Z）を受領し、受領の reply を送信した。内容は、base を `integration/80-06-credential-manager` にする（共通 select は #96 正式 `c11f098` に依存する為）、差分が `e5df361` の製品 5 file と引継ぎだけである事を確かめて draft PR（Closes #182）、Development の両方向、#80 項目 9 への最終合流は親担当、別機能差分の push・追加製品改変・merge/close なし。
- 別 subagent（run 15043）へ `e5df361` の差分だけの read-only レビューを委任した。この節の commit の時点で結果は未着。

### 確認できた事実（実測、git 2.36.1）

- worktree の status は空だった。HEAD は `aeee289`（この節の commit の前）、upstream 無し、origin に `feat/182*` の枝は無い。
- `origin/integration/80-06-credential-manager` の先端は `c11f098`。`aeee289` との差は 0/3（製品 `e5df361` の 5 file +320/-26、引継ぎ文書 2 commit）。
- 機能 9 の `origin/integration/80-09-npm-registration`（`3213f4f`）は `c11f098` を含まない。分岐点 `0ab2d5d`、80-09 だけに 22 commit、HEAD だけに 136 commit。three-dot の差分は 40 file、+16309/-227。
- `git merge-tree c11f098 origin/integration/80-09-npm-registration e5df361`（書込みなし）: `config.rs`・`mcp/apps.rs`・`toolconfig.schema.json` が changed in both、競合の印（`+<<<<<<<`）が 1 件。
- 80-09 の `packages/superbash/src/mcp/apps.rs` は 643 行（`c11f098` は 922 行）。`apps.rs`・`config.rs` の `Select` の一致は 80-09 が 0 件、`c11f098` が 2 件。`register.html`・`register.js` は 80-09 と `c11f098` で差が無い。
- `c11f098` を含む remote 枝: `integration/80-05-oauth`・`integration/80-06-credential-manager`・`feat/177-callback-url-impl`・`test/137-credential-scope-test-fix`・`test/178-callback-url-test`。
- #49 の PR #184（base 80-09、head `350e53d`）も `c11f098` を含まない。
- `gh issue develop --list` は #182・#183 とも空だった。#182 を title/body に含む PR は無かった。
- #183 の枝 `test/183-initial-select-test` は local で `a2bc4fb`（基点 `c11f098`）。origin に `test/183*` は無い。

### 未実施・未検証（この節の commit の時点）

- push、Issue の Development 紐付け、draft PR、Development と PR の双方向の確認。
- 別 subagent のレビュー結果の受領と、Sam 向けの差分要点（escape、CSP、values、select options、互換）の報告。
- 既存ベース Red（clippy `exec.rs:351` の 1 件、全体試験 5 対象）の再実行。今回は行っていない。第 1 版の実測のまま。
- 第 2 版の未実施・未検証（実物の Host、browser での動作など）は変わらず残る。

### 残作業・阻害要因

- base は `bb-irq15a` で `integration/80-06-credential-manager` に決まった。#80 項目 9（80-09）への合流は親担当で、この枝では行わない。80-09 へ載せると 3 file が競合し、select の前提も無い（上の実測）。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/impl-182-initial-select`、`git status --short` が空、`git log -5 --oneline` で `e5df361` と文書の commit を確かめる。
2. `git ls-remote --heads origin 'feat/182*'` と `gh pr list --head feat/182-initial-select --state all` で push・PR が済んでいるか確かめる。済んでいれば後の追記に従う。
3. 未実施なら、`git fetch` の後に `git diff --name-status origin/integration/80-06-credential-manager...HEAD` が製品 5 file と この文書だけである事を確かめ、`gh issue develop 182 --name feat/182-initial-select --base integration/80-06-credential-manager` で紐付け、force なしで push、draft PR（base 80-06、Closes #182）を出し、Issue の Development と PR の双方向を確かめる。
4. `check_messages` で Board・Sam の返信を読み、subagent（run 15043）の結果を Board へ報告する。

## 2026-12-31 第 2 版（古い状態。第 3 版で更新）

第 1 版の「変更は全て未 commit」「Host 側は未確定・コードの場所が未特定」「commit は未実施」は古い。下が最新。

### 実施内容

- Board の instruction `bb-bcfqgf`（発信者は sam-http と記載、2026-12-31T03:56:23Z）を受領した。内容は、#182 の状況を 1 回報告、T1 の Host の実確認（別 repo 変更なし）、固定製品 SHA、残作業。#183 の独立側が未 commit 差分で予備 6/6 を確認済みと書かれている。全面再試験は不要との指定。
- 製品の 5 file を local commit した: `e5df361507f886a7cd6a0f4de7b40924d632b1c5`（短縮 `e5df361`、親 `c11f098`、branch `feat/182-initial-select`、320 insertions / 26 deletions）。push はしていない。commit の内容は、第 1 版で試験した未 commit の差分と同じ 5 file。commit の後に試験の再実行はしていない。
- この引継ぎ文書は製品 commit に含めず、別の local commit にする。

### Host 側の read-only 確認（コードを読んだ範囲）

- 読んだ場所: `/Users/koube/work/orchestration/bantou/wt-81-parent`（branch `feat/81-parent-integration`、HEAD `1ff1fe45`）。一部は `wt-81-parent-256`（branch `try/81-parent-with-256`、HEAD `b7d6faa0`）。Host の repository は変更していない。
- `packages/ui/api/mcp-app-host.ts` と `packages/center/src/mcp-apps.ts` は、2 つの worktree で同一（cmp exit 0）。`packages/ui/components/McpAppPanel.vue` は差が在る（差分 23 行。sandbox・arguments・args・values を含む行の差は 0 件）。
- 外側の iframe: `McpAppPanel.vue`（`wt-81-parent` の 402 行、`wt-81-parent-256` の 393 行）で `sandbox="allow-scripts allow-same-origin"`。
- 内側の iframe: `packages/ui/mcp-app/sandbox-proxy.html:38` で、`params.sandbox` が string で無い時の値は `allow-scripts allow-same-origin allow-forms`。同 52 行で `f.srcdoc = params.html`。
- CSP: `packages/ui/api/mcp-app-sandbox-util.ts` の `buildMcpAppCsp` が `default-src 'none'`、`script-src`・`style-src` に `'self'` `'unsafe-inline'` を組み立てる（32〜34 行）。`mcpAppHtmlWithCsp` が View の HTML の前に `<meta http-equiv="Content-Security-Policy">` を付ける（50〜52 行）。
- View からの `tools/call`: `mcp-app-host.ts:132-159` の `bridge.oncalltool` は `params.arguments ?? {}` を `deps.callTool(appSessionId, callId, name, args, "VIEW")` へそのまま渡す。その前に道具ごとの同意（`deps.confirmViewTool(name, args)`）が在る。
- Center: `mcp-apps.ts:399-426` の `callTool` は、道具の有無、`allowed`、`visibility` に `app` が在るか、`args` が object か（`isRec`）、`callId` の重複だけを検査し、`s.client.callTool({ name, arguments: args })` を呼ぶ。
- 読んだ範囲（`mcp-app-host.ts` 128-168、`mcp-apps.ts` 399-428、3 file への grep）に、`values` の中身・欄の種類・password に依存して値を落とす・変える処理は見当たらなかった。
- 判断: 読んだ範囲では、Host が単一 select の値（string）を妨げる処理は見つからなかった。Host の変更は不要と見ている。ただし下の未確認が残るので、実機での確定では無い。

### 未実施・未検証（最新）

- 実物の Host（Bantou Desktop）での初期画面の select の表示・操作・送信。
- `deps.confirmViewTool` と `deps.callTool` の実体、UI と Center の間の層（設計文書の `mcpAppCallTool(... arguments: JSON ...)`）の本文は読んでいない。
- `1ff1fe45` が Host の `main` に入っているか。`bantou.git` の `main` は `45809970`。`wt-81-parent` は `bantou.git` の worktree 一覧に出ず、`branch --contains` は結果が空だった（エラー出力は捨てていた）ので未確定。
- browser（代役 Host）での変更後の register.js の動作確認。
- `e5df361` に対する #183 担当（peer `SB-183-initial-select-test`、`eneznzta`）の独立試験。
- push・PR。指示が出るまで行わない。

### 残作業・阻害要因（最新）

- Board（`l5xjc8hf`）へ `bb-bcfqgf` の reply を 1 通送信した（2026-12-31、pull、送信の結果は「Message sent」）。内容は固定製品 SHA `e5df361`、Host の read-only 確認、未確認 3 点、残作業。返信はこの追記時点で未受領。引継ぎ文書の commit は `ce137ce` と、この追記の commit の 2 つ（どちらも文書だけ）。
- clippy の失敗 1 件（`exec.rs:351`、差分の外）と全体試験の失敗 5 対象（基準 `c11f098` でも同じ 5 対象が失敗）の扱いは Sam の判断が要る。

### 再開の手順（最新）

1. `cd /Users/koube/work/mcp-tools/superbash/repo/impl-182-initial-select`、`git log -3 --oneline` で `e5df361` とこの文書の commit を確かめ、`git status --short` が空である事を確かめる。
2. `check_messages` で bantou-board・sam-http の返信を読む。`bb-bcfqgf` の reply が未送信なら Board へ送る。
3. 指示が出たら push・PR。出るまで行わない。

## 2026-12-31 第 1 版（古い状態。第 2 版で更新）

### 実施内容

- T1（読取り）: 基準 `c11f098` の共通 App `packages/superbash/mcp-app/register.js` は、画面 HTML の `.field` の中の `input[name]` だけを作り直し、送信時も `#fields input[name]` だけを集める。そのため、基準のままでは初期画面に `<select>` を足しても写されず、`register_submit` の `values` に入らない。共通 App の変更が必要と判断した。
- T2/T3（local 実装）: 下の 5 file を変更した。
  - `packages/superbash/src/config.rs`: 初期画面の欄の型に select と options を追加。`check_field_options` で、select は重複の無い options を必須とし、他の型は options を持てないようにした。
  - `toolconfig.schema.json`: 上と同じ形を schema に追加。
  - `packages/superbash/src/mcp/apps.rs`: 初期画面の HTML に単一 `<select name>` と `<option value>` を出す（escape する）。`plan_submit` は、select の値が宣言済みの option の value である時だけ受け入れる。
  - `packages/superbash/mcp-app/register.js`: `buildScreen` が `select[name]:not([multiple])` と option の value・文字を写す。送信時の selector に `#fields select[name]` を追加。送信後に select の `selectedIndex` が負なら 0 へ戻す。
  - `packages/superbash/mcp-app/register.html`: CSS の対象に `#screen select` を追加。
- 単体試験を追加した: `config::initial_select_182_tests`（2 件）、`mcp::apps::initial_select_182_tests`（2 件）。
- Board へは開始報告 1 通だけ送信済み（03:29:24Z）。この文書の作成時点で、T1 の結果と実装の到達点の報告は未送信。

### 確認できた事実（実測）

- `git status --short`: 上の 5 file の変更だけ（この文書の追加の前）。`git diff --stat` は 320 insertions / 26 deletions。
- `cargo fmt --all -- --check`: exit 0。
- `cargo test --lib`: 131 passed / 0 failed。#182 の 4 件を含む。
- `static_checks`・`consumer_schema`・`toolset_spec`: 2・2・4 件、全て通過。
- #183 担当の試験 `register_initial_select_183.rs`（worktree `repo/test-183-initial-select`）を一時コピーで実行: 6 件全て通過。コピーは実行後に削除した。#183 の worktree は変更していない。これは実装側の照合で、#183 担当による独立試験の代わりではない。
- `cargo clippy -p superbash --all-targets -- -D warnings`: exit 101。エラーは 1 件で、`packages/superbash/src/mcp/exec.rs:351` の `run_registration_bounded`（`too_many_arguments` 8/7）。`exec.rs` は `c11f098` との差分が無い（`git diff --quiet c11f098 -- packages/superbash/src/mcp/exec.rs` が exit 0）。環境は rustc 1.98.1、clippy 0.1.98。基準 `c11f098` での clippy の実行そのものは行っていない。
- 全体試験（`cargo test`）: 5 対象（`gitea_scope_e2e`・`gitea_stdin_137`・`register_step_screen`・`register_v12_input`・`register_v12_state`）が失敗。基準 `c11f098` の清浄な worktree で同じ 5 対象を実行し、同じ 5 対象が失敗した。今回の変更では修正していない。

### Host 側の read-only 確認（未完了）

- subagent の 1 回目（run 12229）は register.js の読取りまでで、Host 側の結論を返さなかった。2 回目（run 12625）は途中で中断した。
- 自分で読取りだけで確認した範囲: `/Users/koube/work/orchestration/bantou/bantou.git` の `main`（作業記録上の SHA は `4580997`）には `desktop/` が無く、`packages/desktop`・`packages/center-app` などが在る。`main` の `packages` を MCP Apps に関わる語（mcp-app、ext-apps、AppBridge、callServerTool、register_submit、srcdoc、`ui://`）で検索し、表示・中継の処理は見つからなかった（一致は試験 file 1 件だけ）。直近 30 ref でも一致は 0 件。
- 結論: Host が select の値を妨げるかどうかは未確定。MCP Apps を表示・中継する Host のコードの場所を特定できていない。

### 未実施・未検証

- 実物の Host（Bantou Desktop）での初期画面の select の表示・操作・送信。
- browser（代役 Host）での変更後の register.js の動作確認。
- Host 側の sandbox 属性・CSP・`arguments.values` の中継時の加工の有無（コードの場所が未特定）。
- #183 担当（peer `SB-183-initial-select-test`、`eneznzta`）による独立試験。
- commit。

### 残作業・阻害要因

- Board と Sam への T1 の結果・到達点の報告。
- MCP Apps を実装した Host の path・branch・SHA が不明。Sam か Host 担当への照会が要る。
- clippy の失敗 1 件と全体試験の失敗 5 対象は今回の差分の外に在る。扱いは Sam の判断が要る。

### 再開の手順

1. `cd /Users/koube/work/mcp-tools/superbash/repo/impl-182-initial-select`、`git status --short` で 5 file の変更とこの文書だけである事を確かめる。
2. `check_messages` で bantou-board・sam-http の返信を読む。報告が未送信なら、Board へ `instructionId` `bb-y5fru1` の reply として送る。
3. Host のコードの場所の回答を受けたら、read-only で sandbox・CSP・values の中継を読む。Host の repository は変更しない。
4. commit・push・merge は指示が出るまで行わない。
