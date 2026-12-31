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

## 2026-12-31 追記: 独立確認の統合（旧。最新は末尾の第 3 版）

- branch・worktree: `docs/149-github-manifest-contract-local`（`repo/spec-149-github-manifest`）。local だけ。push していない。
- 固定 docs SHA: `e43455419bf6ab44914981f5314db72ae359e784`（`docs/specs/github-app-manifest-registration.md`）。
- 実施内容: 独立確認の subagent（run 15454）の公式資料の報告を 5 章・7 章（V-2・V-6・V-9〜V-12）と 10 章へ統合。現行の事実 C-13（登録の期限の既定 10 分）・C-14（`register.html` の CSP `form-action 'none'`）・C-15（`ui/open-link` は文書の上の手段）・C-16（利用の時の stdin）を 2 章へ追加。3.2 に中継 page の CSP、4 章の期限の行を 10 分に合わせて直した。
- 確認できた事実: 上の C-13〜C-16 は `git show`・`git grep` の出力で確認。公式資料は subagent の報告で、親は原文を読み直していない（A・B の写しを除く）。subagent の現行 I/F の検索は作業ディレクトリを読めず結果が無い。
- 変更ファイル: `docs/specs/github-app-manifest-registration.md`、この文書。
- 検証: 置換は 1 行ずつ一致 1 件を確かめて行った。build・試験・GitHub への要求・実 App 作成・実認可は未実施。
- 残作業・阻害要因: 本人の決定 D-1（App を登録ごとに作るか保存して使い回すか）・D-2（所有者を個人に限るか）。V-3〜V-9・V-12 の実証（実 App 作成を伴うので本人の許可が要る）。10 分の期限に 3 つの画面が収まるか未測定。
- 再開の手順: D-1・D-2 の回答を受けて 4〜6 章を確定する。B 案なら保存 I/F の版を別に書く。その後、実証タスクの計画を起こす。

## 2026-12-31 第 3 版（最新の状態。これより前の節は古い状態）

- branch・worktree: `docs/149-github-manifest-contract-local`（`repo/spec-149-github-manifest`）。local だけ。push していない。
- 固定 docs SHA: `42d9c6205d2de0044b5ce742fca0fb47770eddd7`（`docs/specs/github-app-manifest-registration.md`、305 行）。
- きっかけ: Board の技術レビュー bb-mrwra9。第 2 版の「登録ごとに App を作る」案を取り下げた。
- 実施内容:
  - App 設定（`slug`・`clientId`・`clientSecret`・`ownerLogin`）を `completed.credentials.app` に入れ、既存の credential record に保存する形へ改めた（1 章・4 章・6 章）。
  - 4.2 に再認可（期限切れの後、保存済みの App で認可だけをやり直す）を足した。
  - 3.3 に、既存の手段で POST が出来ない根拠と 1 回用 id の規則を足した。
  - 5.1 に、App の所有者（個人・組織）と install・対象の選択の区別を足した。旧 D-2（個人に限るか）は決定事項から外した。
  - 6.2 に、共通側の追加 `existing`（初期入力に `target` が在る時、`begin` の前に `get` して要求に載せる）を足した。
  - 2 章へ C-17〜C-22、7 章へ V-13〜V-16 を足した。8 章の決定事項を D-1（`client_secret` を record に保存してよいか＝#100 GQ-4 の訂正）と D-2（実 App 作成・実認可を伴う実証の許可）に置き換えた。
- 確認できた事実: 親が `git show` で読み直したのは、`begin` の要求（`registration.rs:715`）、`NewRegistration`（`:605`）、`"completed" =>`（`:407`）、`put`/`get` の宣言（`credential.rs:115`・`:152`）、`0o600`・`0o700`（`:248`・`:342`）、`env_remove(CREDENTIAL_ROOT_ENV)`（`exec.rs:324`・`:366`）、#46 の葉の `begin` の `input` の検査（`registration.ts:215-218`）。C-17〜C-22 の他の行番号は独立照合 run 16285 の報告の値で、親は読み直していない。V-13〜V-15 は独立確認 run 16283 の報告で、親は公式ページの原文を読み直していない。
- 変更ファイル: `docs/specs/github-app-manifest-registration.md`、この文書。
- 検証: 置換は各 1 件の一致を assert して行った（python の終了コード 0）。見出しの一覧を読み戻した。build・試験・GitHub への要求・実 App 作成・実認可は未実施。
- 未実証: V-3〜V-9・V-12・V-16（特に V-4: LAN の `http` の callback の受理、V-5: install の戻りの `state`）。10 分の期限に画面が収まるか、`context` の実際の大きさは未測定。3 章の中継 page と 6.2 の `existing` は提案で、実装は無い。
- 残作業・阻害要因: 本人の決定 D-1・D-2。Sam のレビュー（中継 page と `existing` の形）。D-1 が可なら #100 GQ-4・6.1 の訂正（この branch では #100 を変えていない）。T3 は未着手。#149 のチェックは付けていない。
- 再開の手順:
  1. `cd repo/spec-149-github-manifest && git log --oneline -3` で SHA を確かめる。
  2. D-1 の回答が可なら、#100 の GQ-4・6.1 の訂正を別の commit で書く。不可なら 4.2・6.2 を取り下げ、Board へ代案が無い事を報告する。
  3. D-2 の許可が出たら、V-4・V-5 を先に確かめる実証タスクの計画を起こす。
  4. push・PR は Board の指示が在ってから。

## 第 4 版の訂正（Board 指示 bb-vrj7h6。2026-12-31）

以下が最新の状態である。上の第 3 版の記述のうち、保存・取得の軸に関する部分（「対象の account ごとに 1 つ」「scope・credentialRef・対象キーの 1 件」「対象キーは `completed.target` まで決まらない」「初期入力に `target` が在る時だけ `get`」）は誤りで、撤回した。

- branch / worktree: `docs/149-github-manifest-contract-local` / `repo/spec-149-github-manifest`。local だけ。push していない。
- 実施内容: `docs/specs/github-app-manifest-registration.md` を第 4 版に訂正した。1 章 4・5、2 章 C-16〜C-22 の書き直しと C-23・C-24 の追加、4.2（R1〜R3、`target` の入力を除く）、5.1、6.2 の書き直し、6.3 の新設、7 章 V-13・V-14 の出典の区分、8 章。
- 確認できた事実（親が F6 `6896d2ea` を `git show`・`git grep` で読んだ）:
  - `put(scope, command_name, credentials)`・`get(scope, command_name)`。path は `hex_sha256(command_name)` の 1 file。credentialRef・target は軸に無い（`credential.rs:96-128`・`:139-140`）。
  - 保存は一時 file と `rename` による全体の置換え（`credential.rs:143-182`）。
  - 登録の開始で `NewRegistration` に `scope_id` と `top_command` が入る（`server.rs:237-248`）。`begin` の前に `get` に要る 2 つの値は揃っている。ただし登録の経路に `get` の呼出しは無く、`begin` の要求は `op`・`input`・`context` だけ（`registration.rs:722`）。
  - 利用の時は `get` の結果の object 全体を葉の stdin へ渡す（`server.rs:457-466`）。record に `client_secret` を入れると現行のままでは利用の葉へ渡る。
  - ADR 0001 D3・D4、#100 GQ-4（`github-credential-registration.md:395`）の原文。
  - 公式 5 ページの写しで、manifest の宛先（個人・組織）、1 時間、private の install の範囲、100 個の上限、code 交換と refresh の `client_secret`、8 時間・6 か月の文を読んだ。
- 変更ファイル: `docs/specs/github-app-manifest-registration.md`、この文書。製品コードは変えていない。
- 検証: 置換は各 1 件の一致を assert して行った（python の終了コード 0）。古い語（対象キー・account ごと・targetKey・`{target}`）の grep で、残りが撤回の説明と ADR の引用と第 3 版の記録だけである事を見た。build・試験・GitHub への要求・実 App 作成・実認可・秘密の操作は未実施。
- 未検証: C-18 の検査の本体と `resume` の要求の組立て（F6 では読み直していない）、C-22（run 16285 の報告）、HTML・model・log へ `credentials` が出ない事（注釈 2 行だけ）、App 名の一意性と 34 文字・`GET /user/installations` の応答例（run 16283 の報告）、V-3〜V-9・V-12・V-16。
- 未確定（提案）: 6.2 の `existing`（`begin` の前の `get(scope, top_command)`）、6.3（record の最上位の 1 欄を利用の時に除き、`begin` でその欄だけを渡す）、App を作り直す時の入り方、ADR 0001 D4 の再登録の扱い。いずれも実装は無い。
- 残作業・阻害要因: 本人の決定 D-1（GQ-4 の訂正）・D-2（実証の許可）。Sam のレビュー（中継 page・`existing`・6.3）。T3 は未着手。#149 のチェックは付けていない。
- 再開の手順:
  1. `cd repo/spec-149-github-manifest && git log --oneline -3 && git status --short` で状態を確かめる。
  2. Sam のレビューで 6.3 を採るなら、4 章・4.2・6 章の `credentials.app` を `credentials.registration.app` に書き替える。
  3. D-1 が可なら #100 の GQ-4・6.1 の訂正を別の commit で書く。不可なら 4.2・6.2・6.3 を取り下げる。
  4. 未検証の 4 点（C-18、`resume`、C-22、UI・log への非露出）を F6 の code で読む。
  5. push・PR は Board の指示が在ってから。
- Board への報告: 指示 bb-vrj7h6 への返信（訂正版の要約、未検証の一覧、判断を仰ぐ事 D-1・D-2・6.2・6.3・ADR 0001 D4）を agent-messenger で bantou-board へ送信した（2026-12-31。送信の結果は「Message sent」）。Board・Sam からの回答はこの追記の時点で受けていない。

## 第 4 版の追加確認（2026-12-31。bb-vrj7h6 の返信の後）

以下が最新の状態である。上の「第 4 版の訂正」の「未検証」と「再開の手順 4」のうち、次の点はこの追記で読み終えた。

- branch / worktree: `docs/149-github-manifest-contract-local` / `repo/spec-149-github-manifest`。local だけ。push していない。
- 実施内容: 読み取りだけの確認を行い、仕様書の 10 章の末尾に「第 4 版の追加確認」の表を足した。2 章と 6.3 の「読み直していない」の文を、その表を指す文に直した。
- 確認できた事実（親が読んだ。出典の行は仕様書の表に在る）:
  - C-18: `completed` の検査は `target`（空でない文字列）と `credentials`（空でない object）だけ。欄の名前・型の制限は無い。`holds_secret` が真なら保存しない。
  - `resume` の要求は `op`・`event`・`context` と、条件付きの `start`。既存 record を運ぶ欄は無い。
  - C-22: #46 の葉の `begin` は `input` が空の object でなければ `invalid_input`。`target` は login を ASCII の小文字にした値。
  - UI・log: `View` に `credentials` の欄は無い。対象 5 file の test より前に log の macro の一致は無い（`http.rs` は待受けの address の `println!` だけ）。
  - 公式: App の名前は 34 文字まで・GitHub 全体で一意。user access token で install と repository を列挙する REST の項目が在る。manifest の `state`、組織の宛先、1 時間。
- 変更ファイル: `docs/specs/github-app-manifest-registration.md`、この文書。製品コードは変えていない。
- 検証: 置換 2 件は各 1 件の一致を assert して行った。build・試験・GitHub への要求・実 App 作成・実認可・秘密の操作は未実施。
- まだ未検証: `credentials` が HTML・model・log へ出ない事の経路ごとの確認（`format!` の誤りの文、MCP の tool の結果の組立て、葉の stdout・stderr の扱い）。公式ページの全文。V-3〜V-9・V-12・V-16（実際の要求が要る）。
- 未確定（提案）・残作業・阻害要因: 「第 4 版の訂正」の節と同じ（D-1、D-2、6.2・6.3 の採否、ADR 0001 D4。T3 は未着手）。Board・Sam の回答はこの追記の時点で受けていない。
- 再開の手順: 「第 4 版の訂正」の手順 1〜3・5 はそのまま。手順 4 は、残った「経路ごとの確認」だけを F6 の `mcp/server.rs` の登録の tool の結果の組立て（`:196-380` の辺り）と `exec.rs` の登録用の起動（`:350-380` の辺り）で読む。

## 第 4 版の経路の確認（2026-12-31。追加確認の後）

以下が最新の状態である。上の「第 4 版の追加確認」の「まだ未検証」のうち、経路ごとの確認の一部をこの追記で読み終えた。

- branch / worktree: `docs/149-github-manifest-contract-local` / `repo/spec-149-github-manifest`。local だけ。push していない。
- 実施内容: F6 `6896d2ea` の `mcp/server.rs`（`submit`・`run_step`・`store`・`view_result`・`code_result`・`rejected`・`credential_error`）、`mcp/exec.rs`（`command_registration`・`run_registration_bounded`・`BoundedOutcome`）、`mcp/registration.rs`（`parse_step`）を `git show` で読み、仕様書の末尾に「第 4 版の経路の確認」の表を足した。
- 確認できた事実: 登録の tool の MCP の結果は状態と code だけで、葉の出力を返さない。葉の stderr は長さだけを持つ。保存の誤りは固定の code。登録の葉へ保存の根は渡らない。
- 消えていない懸念（6.3）: 利用の時は record の全体が通常の利用の葉の stdin へ渡る。`app.client_secret` を record に入れると通常の利用の葉へも渡る。共通側で外す処理は F6 に無い。採否は未確定（提案のまま）。
- 変更ファイル: `docs/specs/github-app-manifest-registration.md`、この文書。製品コードは変えていない。
- 検証: 読み取りだけ。build・試験・実行・GitHub への要求・実 App 作成・実認可・秘密の操作は未実施。
- まだ未検証: `apps::plan_submit` の誤りの文、`screen` を HTML にする経路、`Events`・callback の route、`context` を持つ箇所。公式ページの全文。V-3〜V-9・V-12・V-16（実際の要求が要る）。
- 未確定・残作業・阻害要因: 「第 4 版の訂正」の節と同じ（D-1、D-2、6.2・6.3 の採否、ADR 0001 D4。T3 は未着手）。Board・Sam の回答はこの追記の時点で受けていない。
- 再開の手順: 1) `mcp__agent-messenger__check_messages` で Board の回答を読む。2) 回答が在ればその指示に沿って仕様書を直す。3) 無ければ上の「まだ未検証」の 4 つを F6 の `apps.rs`・`http.rs`・`registration.rs` で読む。push・実 App 作成・実認可は Board の指示が在ってから。

## bb-ixidb7 の反映（2026-12-31。最新の状態。これより前の節は古い状態）

- branch / worktree: `docs/149-github-manifest-contract-local` / `repo/spec-149-github-manifest`。local だけ。push していない。
- 受けた指示: Board `bb-ixidb7`（from は sam-http）。#149 の残判断への回答。D-1 は Sam の技術判断で GQ-4 を訂正し、既存の scope と `github` の 1 件に登録専用の値を共通側で保管、通常の実行の葉へ渡さない。6.3 の 2 つの規則は採用方向。D-2（実 App 作成・実認可）は不許可で、合成の仕様だけ。実装は始めない。受領は返信済み（送信の結果は「Message sent」）。
- 実施内容: `docs/specs/github-app-manifest-registration.md` に 6.4（同じキー、record の形、利用の時に `registration` を除く、`begin` で `existing: { registration }` だけを渡す、既存の登録の状態、成功の時の置換、取消・失敗・期限切れの維持、App の作り直し、secret の非露出、旧 record の互換、GQ-4 の訂正の文の案、試験の条件 T-1〜T-15）を足した。状態の行、1 章 4〜6、4 章の順 6、4.2、6 章、6.2、6.3、8 章の冒頭、10 章の末尾を合わせた。
- 確認できた事実: 新しく読んだ code・公式ページは無い。6.4 の【現行】の行は第 4 版で読んだ F6 `6896d2ea` の範囲に依る。
- 変更ファイル: 仕様書とこの文書。製品コード、#100 の本文、ADR 0001 は変えていない。
- 検証: 置換は各 1 件の一致を assert して行い、書いた後に grep で読み戻した。build・試験・実行・GitHub への要求・実 App 作成・実認可・秘密の操作は未実施。T-1〜T-15 は未実行。
- 未検証: V-3〜V-9・V-12・V-16（D-2 が不許可なので実証しない。特に V-4 と V-5 は、通らなければ 4 章の順が成り立たない）、`screen` を HTML にする経路、`Events`・callback の route、`context` を記録に持つ箇所、`apps::plan_submit` の誤りの文、既存の record に最上位の `registration` が無い事、公式ページの全文。
- 残作業・阻害要因: 実装（共通側の規則 1・2、中継 page、#46 の葉）は別の作業で、始めていない。#100 GQ-4 の本文の訂正は未実施。欄の名前 `registration` は仮。T3 は未着手。push・PR は Board の指示が要る。
- 再開の手順:
  1. `cd repo/spec-149-github-manifest && git log --oneline -3 && git status --short` で状態を確かめる。
  2. `mcp__agent-messenger__check_messages` で Board の回答を読む。
  3. PR を出す指示が在れば、この branch を push して docs だけの PR にする。#100 GQ-4 の本文の訂正を同じ PR に入れるかは Board に確かめる。
  4. 実装の指示が在れば、6.4 の T-1〜T-10（共通側）と T-11〜T-15（葉）を先に試験として書く。

### 追記: 4.2 の記述の整合（2026-12-31。bb-ixidb7 の反映の後）

- 実施内容: 仕様書 4.2 の 2 か所（App が消されている時の入り方、App を作り直したい時の入り方）に「未確定」「Sam のレビューで決める」が残っていたので、6.4 の「App の作り直し」を指す文に直した。8 章の「以下はこの回答の前の記述」より下は経緯として変えていない。
- commit: `22ce0aa`（bb-ixidb7 の反映）、`88214c6`（4.2 の 1 か所目）、この追記を含む commit（4.2 の 2 か所目と引継ぎ）。全て local だけ。`git ls-remote --heads origin docs/149-github-manifest-contract-local` は空で、remote に branch は無い。
- 検証: 置換は 1 件の一致を assert して行った。`git diff --check` は終了コード 0。build・試験・実行は未実施（docs だけ）。
- Board への最終報告（bb-ixidb7。PR 提出可否・固定 SHA・残る未検証）は、この追記の時点では未送信。送信した時は下に追記する。
- 再開の手順: 上の「bb-ixidb7 の反映」の節の手順と同じ。最終報告が未送信なら、`git rev-parse HEAD` の値を固定 SHA として送る。

### 追記: bb-ixidb7 の最終報告の送信（2026-12-31。最新の状態）

- Board `bb-ixidb7` への最終報告を agent-messenger で bantou-board へ送信した（送信の結果は「Message sent」）。報告した固定 SHA は `f9eb4d07a8a88571f87d9c5e16aa07bd57cfb1cc`。この追記の commit はその後に 1 つ乗り、仕様書は変えていない。
- 報告した内容: PR は提出できる状態（差分は docs の 2 file、`origin/develop` に対して behind 0・ahead 13、`git diff --check` は終了コード 0、remote に同名の branch は無い）。`git merge-tree` は終了コード 128 で失敗し、衝突の確認の結果は得ていない。残る未検証は上の「bb-ixidb7 の反映」の節の一覧と同じ。
- Board へ確かめた事: PR を出す時、#100 GQ-4 の本文の訂正を同じ PR に入れるか。回答はこの追記の時点で受けていない。
- 状態: #149 の設計（docs）は反映済み。実装・build・試験（T-1〜T-15）・実 App 作成・実認可・push・PR は行っていない。
- 再開の手順: `mcp__agent-messenger__check_messages` で Board の回答を読む。push・PR の指示が在れば `git rev-parse HEAD` と `git status --short` を確かめてから行う。

## 2026-12-31 bb-busate の反映と draft PR の提出（最新。これより上は古い状態）

- 指示: Board `bb-busate`（from は `sam-http`。`f9eb4d07` の 6.4 の Sam レビュー）。受領は返信済み。
- branch・worktree: local `docs/149-github-manifest-contract-local`（worktree `repo/spec-149-github-manifest`）。remote は `origin/docs/149-github-manifest-contract`（通常 push。force なし）。
- 実施内容:
  - `docs/specs/github-app-manifest-registration.md`: 欄名 `registration` を技術契約として採用（1 章・6.3・6.4）。App を作り直す選択の UI を取り下げ、既存の App の再認可を優先、失効は `exchange_failed`・破損は `invalid_input` で止める（4.2・6.4）。T-11・T-12 を合わせた。8 章に Sam レビューの要点、10 章に「bb-busate の反映」（明記した場所の表、共通 I/F の差分 I-1〜I-3）を足した。
  - `docs/specs/github-credential-registration.md`（#100）: 10.1 の GQ-4 の「`client_secret` を資格情報に保存しない」だけを訂正。5.2 と 6 章の同じ点の 2 行に参照を足した。GQ-4 の他の記述は変えていない。
  - commit `66c09527f69b4a50ad9280fa7293296c036680b1`（仕様の反映）。この追記の commit はその次。
  - draft PR: https://github.com/agent-hand/superbash/pull/192 （base `develop`、head `docs/149-github-manifest-contract`）。
- 確認できた事実（PR 作成の直後の `gh pr view`）: `isDraft` true、`state` OPEN、`mergeable` MERGEABLE、`mergeStateStatus` CLEAN、files は docs の 3 つだけ。
- 確認できていない事: `closingIssuesReferences` は空だった。本文に `Closes #149` は在るが、GitHub の側で #149 と連結された事は確かめられていない。
- 変更ファイル: 上の 2 つの仕様書と、この引継ぎ文書。製品 code は変えていない。
- 未実施・未検証: 実装、build、試験（T-1〜T-15 は 1 つも未実行）。実 App 作成・実認可・GitHub への実際の要求（V-3〜V-9・V-12・V-16 と実 Host は未実証）。前回「code を読んでいない」とした 4 点（`screen` を HTML にする経路、`Events`・callback の route、`context` を記録に持つ箇所、`apps::plan_submit` の誤りの文）と、既存の record に最上位の `registration` 欄が無い事は、読み取りのコマンドが未実行のままで、確かめていない。
- 行っていない事: merge、PR 173・150 と Gitea の確定分への変更、ADR 0001 の書き替え。
- 残作業・次の手順: (1) Board へ head と mergeable を報告する。(2) #149 との連結が付いていなければ、Board に Development の連結の方法を仰ぐ。(3) PR 192 のレビューの指摘を待つ。失効・破損の後の回復の入り方は未合意で、仕様に固定していない。

### 追記（同日。上の節の続き。最新）

- 引継ぎの追記を commit `72978d7b4d228bcc2b245db770a20b1400946de6` で push した。この追記の commit はその次で、PR 192 の head はこの追記の commit になる（docs だけ）。
- 確認できた事実: repo の default branch は `main`。PR 192 の base は `develop`。push の直後の `gh pr view` は `mergeable` UNKNOWN・`closingIssuesReferences` 空。#149 の timeline には PR 192 からの `cross-referenced` が在る。
- 確認できていない事: PR 192 が #149 の Development に連結された事。timeline の `connected` 1 件がどの PR の物かは読んでいない。
- Board への最終報告（head・mergeable・連結の状態）は、この追記の push の後に送る。送信の成否はこの文書には書いていない（終了報告を見る事）。
- 次の手順: `gh pr view 192 --json headRefOid,mergeable,mergeStateStatus,closingIssuesReferences` で状態を読み直す。連結が無ければ、Board の判断を受けて GitHub の画面の Development から #149 を連結する（本文の `Closes #149` は在る）。
