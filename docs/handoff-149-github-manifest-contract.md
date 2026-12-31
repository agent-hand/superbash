# 引継ぎ: #149 GitHub 事前 App 登録なし（Manifest flow）契約仕様

- 作業名: SB-149-github-manifest-contract（Board 指示 `bb-baur91`、送り主 sam-http）
- worktree: `repo/spec-149-github-manifest`、local branch `docs/149-github-manifest-contract-local`（基点 develop `b60bc1c`）
- push・PR・Issue 更新・merge・close・実 App 作成・実認可・Actions は行っていない。

## 2026-12-31 第 1 版（旧。固定 SHA a858384。最新は末尾の第 2 版）

### 実施内容

- `docs/specs/github-app-manifest-registration.md` を新規作成（提案・第 1 版）。T2a・T2b・T2c の内容を 1 本のシーケンスで書いた。
- 現行 I/F を `git show` で確認（仕様 2 章の C-1〜C-8）。#100 の 5〜7 章、ADR 0004、#149 Issue 本文、公式資料の取得済みの写し（`scratch-149/verify/`）を照合。

### 確認できた事実

- `Step::Interaction` は URL だけを運び、POST の form を出す口が無い（`feat/47-registration-with-96` の `registration.rs`）。
- callback は `GET /credential/callback` が state で照合し、query を登録へ渡す（`feat/177-callback-url-impl` の `http.rs`）。
- #46 の `app_config_missing` は `registration.ts` の 220・221・248・270・350・420 行。

### 結論（提案。未合意）

- 共通側に form の中継 page（`interaction.post` と `GET /credential/form/<id>`）を 1 つ足す。他の共通 I/F は変えない。
- App 設定は `context.app` で段間だけ運び、`resolveAppConfig` を除く。`pem`・`webhook_secret` は捨てる。
- 本人の決定が要る事: D-1（登録ごとに App を作るか、保存して使い回すか）、D-2（所有者を個人に限るか）。

### 変更ファイル

- `docs/specs/github-app-manifest-registration.md`（新規）
- `docs/handoff-149-github-manifest-contract.md`（新規。この文書）

### 検証

- 実施: 文書の読み戻し、local commit。
- 未実施: build、試験、GitHub への実要求、仕様 7 章の V-3〜V-8 の実証。
- 未確認: `CONTEXT_LIMIT` の実値、同じ state での 3 回の callback、`register.js` の `action.open` の扱い、`lib/register.ts` の `unsetAppConfig`（Issue 本文の記録に依った）。

### 残作業・阻害要因

- 独立確認の subagent の結果を受け取っておらず、未統合。受領後に仕様へ差分を反映する。
- Sam のレビュー、D-1・D-2 の本人判断。
- T3（#46 の実装・独立試験への引渡し）は未着手。#149 Issue のチェックは付けていない。
- manifest の `url`（homepage）の値が未定。

### 再開の手順

1. `cd repo/spec-149-github-manifest && git log --oneline -3` で固定 SHA を確かめる。
2. subagent の結果を仕様の 2 章・7 章と突き合わせ、食い違いを直して commit する。
3. Board へ SHA・結論・D-1/D-2 を報告し、レビューの指示を待つ。push・PR は指示が在ってから。

## 2026-12-31 第 2 版（最新）

### 実施内容

- 第 1 版で未確認とした現行 I/F を `git show`・`git grep` で読み、仕様の 2 章（C-9〜C-12）・4 章の state の行・7 章の V-8 を直した。

### 確認できた事実

- `unsetAppConfig` は `feat/46-github-registration` の `lib/register.ts:15` に在り、`:85` で既定として使われる。`registration.ts:151` が `deps.resolveAppConfig()` を呼ぶ。
- `CONTEXT_LIMIT` は 32768（`feat/47-registration-with-96` の `registration.rs:22`）。
- state は step の起動ごとに新しく作られ、callback の受領で消費される（`feat/177-callback-url-impl` の `registration_events.rs`）。第 1 版の「3 回の戻りに同じ state を使う」は誤りで、訂正した。
- `mcp-app/register.js` に `action` を扱う行は無い。

### 変更ファイル

- `docs/specs/github-app-manifest-registration.md`（2 章・4 章・7 章・冒頭の状態）
- `docs/handoff-149-github-manifest-contract.md`（この節）

### 検証

- 実施: 置換の件数の assert（各 1 件）、差分の読み戻し、local commit。
- 未実施: build、試験、GitHub への実要求、仕様 7 章の V-3〜V-7 の実証。
- 未確認: `action` の URL を開く主体、登録全体の期限の値、`context` の実際の大きさ。

### 残作業・阻害要因

- 独立確認の subagent の結果は、この版の時点でも受け取っておらず、未統合。
- Sam のレビュー、D-1・D-2 の本人判断、manifest の `url` の値。T3 は未着手。#149 のチェックは付けていない。

### 再開の手順

1. `cd repo/spec-149-github-manifest && git log --oneline -3` で固定 SHA を確かめる。
2. subagent の結果が届いたら、仕様の 2 章・7 章と突き合わせ、食い違いだけを直して commit する。
3. Board の指示を待つ。push・PR は指示が在ってから。

## 2026-12-31 追記: 独立確認の統合（最新の状態。これより前の節は古い状態）

- branch・worktree: `docs/149-github-manifest-contract-local`（`repo/spec-149-github-manifest`）。local だけ。push していない。
- 固定 docs SHA: `e43455419bf6ab44914981f5314db72ae359e784`（`docs/specs/github-app-manifest-registration.md`）。
- 実施内容: 独立確認の subagent（run 15454）の公式資料の報告を 5 章・7 章（V-2・V-6・V-9〜V-12）と 10 章へ統合。現行の事実 C-13（登録の期限の既定 10 分）・C-14（`register.html` の CSP `form-action 'none'`）・C-15（`ui/open-link` は文書の上の手段）・C-16（利用の時の stdin）を 2 章へ追加。3.2 に中継 page の CSP、4 章の期限の行を 10 分に合わせて直した。
- 確認できた事実: 上の C-13〜C-16 は `git show`・`git grep` の出力で確認。公式資料は subagent の報告で、親は原文を読み直していない（A・B の写しを除く）。subagent の現行 I/F の検索は作業ディレクトリを読めず結果が無い。
- 変更ファイル: `docs/specs/github-app-manifest-registration.md`、この文書。
- 検証: 置換は 1 行ずつ一致 1 件を確かめて行った。build・試験・GitHub への要求・実 App 作成・実認可は未実施。
- 残作業・阻害要因: 本人の決定 D-1（App を登録ごとに作るか保存して使い回すか）・D-2（所有者を個人に限るか）。V-3〜V-9・V-12 の実証（実 App 作成を伴うので本人の許可が要る）。10 分の期限に 3 つの画面が収まるか未測定。
- 再開の手順: D-1・D-2 の回答を受けて 4〜6 章を確定する。B 案なら保存 I/F の版を別に書く。その後、実証タスクの計画を起こす。
