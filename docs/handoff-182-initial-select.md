# 引継ぎ: #182 SB-182-initial-select（初期登録画面の単一 select）

- worktree: `/Users/koube/work/mcp-tools/superbash/repo/impl-182-initial-select`、branch: `feat/182-initial-select`（基準 `c11f098`）。
- 変更は全て未 commit・未 push。push / merge / close は指示で禁止されている。
- 指示: bantou-board（`l5xjc8hf`）の instruction `bb-y5fru1`（発信者は sam-http と記載、2026-12-31T03:29:04Z 受信）。範囲は #101 PR172 `d30f09cc` §12.14 の技術候補に限定。T1（実コードを読み最小差分を特定）と、T2/T3（初期 manifest の select options、HTML、候補値の検証）だけ先行可。multiselect・条件分岐・他コマンドの追加は範囲外。Host の別 repository は変更禁止。終了条件は #183 別担当の独立試験。

## 2026-12-31 第 2 版（最新の状態）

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
