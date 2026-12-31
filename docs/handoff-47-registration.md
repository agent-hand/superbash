# 引継ぎ: #47 共通 credential 登録 MCP ツールの製品実装

- Issue: #47（[SB-CRED-B]）。PR は `develop` 宛て、本文に `Closes #47`、Development に正式リンクする（PR は未作成）。
- worktree: `repo/impl-47`、branch: `feat/47-registration-state`、基点: `585d29a`（develop `585d29ab656b2cba0b5ce66f2c9ccf2c69560bd4`）。
- 指示: Board `bb-92tob7`（送り主 sam-http）。
- 正本の仕様: `docs/specs/credential-interface.md`（#89 第 12 版。5〜8 章と 9・10 章の【確定】が衝突する時は後者）、`docs/specs/oauth-authorization-flow.md`（#88 第 8 版。6.10 系だけが正本）。

## 状態（最新: 2026-12-31 01:20 JST ごろ）

- 製品コードは未作成。build・試験は未実施。commit は無い。
- 実施した事: 指示の受領と続報を Board へ送信。worktree・branch・HEAD の確認（未コミット変更なし）。`apps.rs`・`server.rs`・`exec.rs`・`config.rs`・仕様 2 本の読取り。
- 分担（子は別の推論セッション。成果は未確認）:
  - 子 A: `packages/superbash/src/mcp/registration.rs`（新規。登録 ID・begin/resume/state/step・status/cancel・typed 内部応答・上限）。メモは `.scratch/impl47-A-notes.md`（作業ディレクトリ直下）。
  - 子 B: `packages/superbash/src/config.rs` の manifest 検証・論理登録葉、schema、製品側 fixture。メモは `.scratch/impl47-B-notes.md`。
  - 親: `server.rs`・`apps.rs`・`mod.rs` の最小接合（`register_submit` の新契約、`register_status`、`register_cancel`）と統合。

## 固定値（Board `bb-92tob7`・`bb-y5q4r3`。Sam の技術判断）

| 項目 | 値 |
|---|---|
| 登録専用の同期 step の stdout | 65536 bytes（改行含む）。超えれば失敗 |
| opaque context の UTF-8 JSON | 32768 bytes |
| step の stderr | 非露出。65536 bytes を超えれば失敗 |
| 既定 timeout | 10 分 |
| 時間切れの試験 | 試験用の内部注入で 100ms。公開設定は足さない |
| invalid な入力・未知の ID | `isError=true` + `structuredContent` の固定 code |
| 正規の失敗終端 | `structuredContent` の `status=failed` + code |
| 通常実行・background | 変更なし |

## 範囲外（実装しない）

- #50: callback・poll の transport、event、期限の相関。
- #96: common store、通常実行の stdin。
- #48: UI。
- 実認可、秘密、GitHub Actions、公開、本番。
- 既存の試験コード（`tests/*.rs`、#82 の試験）は変えない。

## 未決

- 試験用 timeout 注入の入口の名前と形（#82 担当 cau56lhj から照合の依頼あり。未回答）。

- #50 との接点: 2026-12-31 01:30 JST ごろ、j68013rz（#50 担当を名乗る。`repo/impl-50`、`feat/50-registration-events`）から案が届いた（`registration_events.rs` の `Events::open`・`take_due`・`finish_resume`・`cancel`、callback の route は #50 が `http.rs` に足す、待ちの期限は #50 が持つ）。正式な経路では無いので合意はしていない。事実だけ返信し、Board へ判断（担当の確認、期限の分け方、登録 ID・owner の型をどちらが定義するか）を依頼した。回答は下の項のとおり届いた。
- Board の判断回答（`bb-ko3d3n`、送り主 sam-http、2026-12-31 01:32 JST ごろ。受領を返信済み）: (a) j68013rz は正式な #50 担当。既存の担当 Issue 内の型・接点だけを直接調整してよい。別タスクの発注は禁止。(b) 待ちの期限・相関・排他は #50。#47 の既定 10 分は同期 step の実行 timeout。期限を二重に管理しない。(c) #47 の `registration.rs` の登録 ID・owner の型を共用する。試験用の内部注入口は #95・#50 と合わせ、公開設定は足さない。仕様から外れる点だけ Sam に戻す。
- #50 の編集範囲の通知（2026-12-31 01:32 JST ごろ、j68013rz。合意では無い）: #50 が触る既存 file は `src/mcp/mod.rs`（`pub mod registration_events;` の 1 行）と `src/mcp/http.rs`（`Bound` に `events` の field と `with_events`、`GET /credential/callback` の route、`repo` query の検査を `/mcp` だけにする）。`server.rs`・`apps.rs`・`exec.rs`・`config.rs` は #50 では編集しないとの事。#47 からは「`http.rs` を触る予定は今は無い。`mod.rs` は統合時に衝突し得る」と返信した。`Events` の接合（`server.rs` 側）は未決。
- #50 の現状と注入口の案（2026-12-31 01:36 JST ごろ、j68013rz の申告。こちらでは未確認）: `repo/impl-50` に `src/mcp/registration_events.rs` を作成し、同 file の単体試験 19 件が成功したとの事。clippy・`http.rs` の route・#95 の試験は未実施、commit は無いとの事。登録 ID・owner は今は仮に `&str` で受けており、#47 の型が届いたら合わせるとの事。注入口の案は `Events::new(callback_url: Option<String>).with_deadline(Duration)`（既定 600 秒、試験 100ms）、`Bound::with_events(Events)`、Runner 側に `with_events(Events)`。公開している口は open / prepare_state / deliver_callback / take_due / finish_resume / cancel / parse_callback_query、定数 DEFAULT_DEADLINE・POLL_MIN_MS(1000)・POLL_MAX_MS(30000)・CALLBACK_PATH(/credential/callback)。#47 からは「`Events` を受ける場所（Runner か、登録の状態を持つ側か）は型と接合の形が出てから決める。合意はしていない」と返信した。
- #50 からの依頼（2026-12-31 01:44 JST ごろ、j68013rz の申告。こちらでは未確認）: `repo/impl-50` に local commit 3 件（3e729ef・efa3d02・40ca7f8。push・PR は未実施との事）。`http.rs` に `Bound::with_events(Events)` と `GET /credential/callback` を足したとの事。依頼は (1) 登録 ID・owner の型の名前と module、(2) `Events` を受ける場所の希望、(3) `mod.rs` の衝突に備えた merge の順（#50 は #47 の後に rebase で構わないとの事）。#47 からは「(1) 未確定。確定したら path と署名を送る。(2) 未決定。Runner の `with_events` 案は候補として預かるが合意はしていない。(3) #47 が先という順に支障は無いが、merge の順と時期は Sam のレビューと Board の判断で決まるので希望として扱う」と返信した。
- worktree の実状態（2026-12-31 01:45 JST ごろに `git status` で確認）: 未 commit の変更は `packages/superbash/src/mcp/exec.rs`（+164 行）と `mod.rs`（+1 行）。`registration.rs` はまだ無い。子 A・B は作業中で、成果の中身は未確認。build・試験は未実施。
- #82 からの依頼（2026-12-31 01:45 JST ごろ、cau56lhj の申告。こちらでは未確認）: #82（独立試験、PR #124）の担当との事。Sam のレビュー指示 `bb-bd6lnv` により、空関数 `assert_put_calls` と ignored 6 件を無くし全件 Green を終了条件にするとの事。求められた内部の入口は (1) put の呼出し回数を試験から観測する口、(2) 登録 step の timeout と登録処理の期限を短くする入口と時間切れの code 名、(3) callbackUrl が None の登録処理を作る入口。正式な経路では無いので合意はしていない。#47 からは「いずれも未定。branch と予定 path、Runner の builder という候補、待ちの期限は #50 の担当である事」だけ返信した。時間切れの code 名は仕様 5.10 を読んでから送ると伝え、2026-12-31 01:50 JST ごろに送った（step の時間切れは 5.4 P-21 により登録失敗で、5.10 の表では `failed`・`registration_failed`。専用の code 名は表に無い。登録処理の期限切れは `expired` で #50 の担当）。Board へ判断（#82 と直接調整してよいか、put の観測口を #47 と #96 のどちらが持つか）を `bb-ko3d3n` への返信として依頼した。回答は未着。
- 試験用 timeout 注入の入口の候補: `Runner` の builder（`with_credential_root` と同じ形）。試験は `ConnectionServer::new(prepare, factory)` を in-process で組めるので、公開設定を足さずに届く。未決定。

## 残作業と再開の手順

1. 子 A・B の成果（上のメモ 2 つと `git -C repo/impl-47 status --short`）を確認する。
2. `server.rs`・`apps.rs`・`mod.rs` を接合する。
3. `packages/superbash` で `cargo check` を 1 本ずつ実行する（Mac の負荷を見る）。
4. 注入の入口を決め、cau56lhj と Board へ伝える。
5. #47 の T01〜T16 を順に、E の証跡を付けて進める。T15 は #82 の承認済み SHA で全件完走する。
6. 中断・終了の都度、この文書を更新する。

## 統合の既知差分と統合条件（Board 指示 bb-j1px3x、送り主 sam-http、2026-12-30T17:10Z 受領）

以下は Board の指示の記載で、この担当は自分で確かめていない。

- #45 は PR129 で固定 `25c1af2`。独立 69/69、修正対象 97/97。#45 の旧担当は終了。
- 現行 Server の `gitea_scope_e2e` は旧画面の `{url, token}` を送るため 1 件 Red。#89 の新仕様は `url` のみで、Token の手入力は禁止。旧 e2e は戻さない。

統合条件（未達）:

1. #47/#96 共通の新登録 I/F・schema を完成させる。
2. 完成の後、独立試験担当の新契約テスト（#82・#95・#97）と整合させる。
3. 試験を弱めない（旧 `{url, token}` へ合わせる変更・試験の削除や緩和で Red を消さない）。

## 最新の状態（2026-12-31 02:35 JST ごろ。これより上の「残作業と再開の手順」「未決」の記述は古い）

対象: worktree `repo/impl-47`、branch `feat/47-registration-state`、HEAD `585d29a`。変更は全て未 commit。

### 実施した事

- `src/config.rs`（`validate_registration`）、`src/mcp/registration.rs`（新規）、`src/mcp/server.rs`・`apps.rs`・`exec.rs`・`mod.rs` の接合（`register_submit` の新しい形、`register_status`、`register_cancel`）。
- `server.rs` に `with_step_timeout`・`with_credential_put`（型 `CredentialPut = Arc<dyn Fn(&StoreJob) -> Result<(), &'static str> + Send + Sync>`）を置いた。`main.rs` はどちらも呼んでいない。
- 仮の判断（仕様の確認が要る。未承認）: `credentialRef` を宣言した command の無い toolset では、`plan_submit` の誤りを従来の形（文だけ、`structuredContent` 無し）で返す。在る toolset では固定 code（`invalid_input`）を返す。既存の `tests/apps.rs` と #82 の `assert_refused` を両立させる為。
- #82 の枝 `test/82-credential-register-v12`（`f632268`）の試験 4 本を `git show` で `packages/superbash/tests/register_v12_{state,input,manifest,secret}.rs` へ書き出した（未追跡。commit・stage はしていない。内容は変えていない。取り消しは 4 file の削除）。

### 検証の結果（実行して確認した物）

- 既存の試験: #82 の 4 本を置く前の `cargo test` は全 `test result` が ok。置いた後の `cargo test` は passed=158・failed=1 で、失敗は `register_v12_input` の 1 件（cargo は失敗した試験 binary で止まるので、それより後の binary はこの実行では走っていない）。
- #82 の 4 本を個別に実行した結果:
  - `register_v12_manifest`: 4 passed / 0 failed / 2 ignored
  - `register_v12_input`: 6 passed / 1 failed
  - `register_v12_state`: 0 passed / 6 failed / 2 ignored
  - `register_v12_secret`: 2 passed / 6 failed / 2 ignored

### 失敗 13 件の原因（確定。どれも未修正）

1. `store_failed`（5 件: input の T-05/T-06、secret の T-28・T-29・T-53・T-56）。`completed` の保存（put）が未接合。保存の実体（#96 の `CredentialManager`、`repo/impl-96` の `src/credential.rs`）はこの worktree に無い。#96 の `put` の署名は `put(&ScopeId, credential_ref, target_key, &Value)`。
2. `missing field flag`（state の 6 件全て）。`tests/register_v12_state.rs` 194 行の option `target` に `flag` が無い。`toolconfig.schema.json` と `config.rs` の `OptionDef` はどちらも `flag` を必須にしている。
3. `registration_failed`（secret の T-55・T-54）。fixture の `pending`（107 行）に `retryAfterMs` が無く、`probe-input-reg` の欄（111〜130 行）に `type` が無い。仕様 `docs/specs/credential-interface.md` 298〜310 行の型はどちらも必須で、343 行（P-21）は必須の key の欠けを登録失敗とする。`parse_step`・`parse_screen` は仕様どおり拒否している。

### 未実施

- clippy、fmt の確認、commit、push、PR。
- step の時間切れの試験（#82 側は ignored）。
- #50 の `Events` との接合。
- ignored 6 件（state 2・manifest 2・secret 2）は実行していない。

### 阻害要因（判断待ち）

- 2026-12-31 02:30 JST ごろ、`sam` へ判断を依頼した（送信済み、回答は未着）: (a) 上の 2・3 は #82 の fixture を直すか、仕様・schema を緩めるか。(b) 上の 1 は #47 を #96 の枝に載せ直すか、#96 の merge を待つか、仮の保存を置くか。put の観測口の持ち主（`bb-ko3d3n` への返信で依頼済み）も未回答。
- #47 は試験 file を変えない。仕様を緩める実装は指示が無い限り行わない。

### 再開の手順

1. `check_messages` で `sam`・`bantou-board` の回答を読む。
2. (b) の回答に沿って保存を接合する（`main.rs` で `with_credential_put` を呼ぶ）。その後 `cargo test --test register_v12_input --test register_v12_secret` で 1 の 5 件を確かめる。
3. (a) の回答が「fixture を直す」なら、#82 の新しい SHA の 4 本を書き出し直して 4 本を再実行する。「仕様を緩める」なら、仕様の改版を確認してから `OptionDef.flag`・`parse_screen`・`parse_step` を直す。
4. 仮の判断（`plan_submit` の誤りの形の分岐）の確認を Sam へ依頼する。
5. `cargo test` 全体、clippy を通してから commit する。

## 最新の状態（2026-12-31 02:55 JST ごろ。これより上の「最新の状態（02:35）」の記述は古い）

対象: worktree `repo/impl-47`、branch `feat/47-registration-with-96`（local のみ。upstream なし、push していない）。code の head は `0f41cf5`。既存の枝 `feat/47-registration-state`（`9eb6c8c`、保全 commit）は動かしていない。

根拠の指示: Board `bb-zzirgl`・`bb-jxr481`（どちらも送り主 sam-http）。

### 実施した事（commit 順）

- `9eb6c8c`（`feat/47-registration-state`）: 未 commit だった #47 の成果の保全 commit。
- `7a6f121`: #96（PR132 head `0a170c1`）を `--no-ff` で merge。衝突は `src/config.rs`・`src/mcp/apps.rs`・`src/mcp/server.rs`。#47 の状態遷移（registry）を残し、`completed` の保存を実 `CredentialManager::put` へ接合（呼出しは `server.rs` の `store` の 1 か所）。password 型で受けた値と同じ credentials は登録失敗にする（`registration.rs`）。仮の保存は置いていない。
- `0c578fd`: `exec.rs` の `command_registration` を `prefix_for_deny` に替え、`credential_deny`（共通の保存の根）を登録コマンドの sandbox にも渡す。
- `0f41cf5`: `credential.rs` に `#[cfg(test)]` の `put_calls: Arc<AtomicUsize>` と `pub(crate) fn put_calls(&self) -> usize`（`put` の入口で成否を問わず加算、`Clone` で共有）。`src/mcp/register_v12_internal_tests.rs`（doc comment だけ）を `server.rs` の末尾で `#[cfg(test)] #[path]` の子 module として繋いだ。公開 API・feature・env・CLI は足していない。試験の本体は #82 が書く。
- SB-82 へ、merge の SHA と、接点（名前・署名・置き場所・cfg・届く範囲）を送信済み。返信は未着。

### 検証の結果（実行して確認した物）

- `7a6f121` で #97 `9a39d95` の `tests/credential_manager.rs`（未追跡の写し、内容は同一）を全件 1 回: 15 通過・1 失敗（`t40_sandbox_denies_writes_to_the_root`）。`0c578fd` の修正後に、その 1 件だけを再実行して通過。16 件の全件は `0c578fd` 以降では再実行していない。
- `0c578fd` で `credential_manager` を除く全件（lib・bins・tests）を 1 回: 既存の試験 binary は全て失敗 0。#82 の 4 本（この時点の写しは fixture 補正前の版）は input・manifest が失敗 0（manifest は 2 件 ignored）、secret が 2 失敗、state が 6 失敗。clippy は警告 1 件（`run_registration_bounded` の引数が 8 個）、fmt は差分なし。
- `0f41cf5`: 通常 build・試験 build とも error 0。`cargo test --lib` は 70 通過・0 失敗（`put_calls_counts_every_call_across_clones` を含む）。release の binary の `strings` に `put_calls` は 0 件（対照の `listening on` は 1 件）。
- `0f41cf5` で #82 の 4 本を `2d7e4ab` の版に置き換えて 1 回（未追跡。commit していない）: 7 通過・24 失敗。
  - input 0/7、manifest 2/4、secret 3/7、state 2/6（通過/失敗）。
  - 失敗 18 件は、試験側が出す「put の呼出し回数を観測する内部 fixture が製品に無い」の Red。#82 が `put_calls` へ繋ぐまで残る。
  - 失敗 6 件は口が無い物: T-55（期限を過ぎさせる方法）、T-49（基点の版の一覧の得方）、T-30（時間切れ。待ち時間の内に結果が返らない）、T-26（callbackUrl を渡さない登録処理）、T-07（読み込んだ file を調べる方法）、server の log を読む手段。

### 未実施・未検証

- `0f41cf5` での全件の回帰（lib 以外の tests）と #97 の 16 件の再実行。
- put が呼ばれない事・1 回だけ呼ばれる事の検証（#82 の crate 内試験が未着）。
- push、PR、PR への結果の記載。
- #50 の `Events` との接合。clippy の警告 1 件は未修正。

### 確認できた事実（#82 の口について）

- `put_calls` は lib の `#[cfg(test)]` なので、`tests/` の結合試験（server は子 process）からは届かない。
- step の timeout: `SuperbashServer::with_step_timeout` は在るが `main.rs` は呼ばず、CLI・env の口は無い。
- ttl: `SuperbashServer::new` は `Registrations::default()`（`DEFAULT_TTL` 10 分）固定。clock の注入は無い（`registration.rs` は `Instant::now()` を直接呼ぶ）。
- callbackUrl の欠落: crate 内では `submit(args, project, caller, None)` で作れる。結合試験からの入口は見当たらない。
- log: `server.rs`・`registration.rs`・`exec.rs` に `eprintln!`・`tracing`・`log` の出力は 0 件。`tests/common` の `start_server_with` は stderr を設定していない。

### 阻害要因（判断待ち・相手待ち）

- #82 の試験本体（crate 内 module）の到着待ち。
- ttl・clock の内部 fixture、log の捕捉経路、T-49・T-07 の観測方法は、誰が何を用意するか未確定（Board へ報告済み。回答は未着）。
- 仮の判断（`credentialRef` の無い toolset での `plan_submit` の誤りの形）は未承認のまま。

### 再開の手順

1. `check_messages` で SB-82・`bantou-board` の返信を読む。
2. #82 の新しい SHA が来たら、未追跡の写し 4 本と crate 内 module を取り直し、`cargo test --no-fail-fast --test register_v12_state --test register_v12_input --test register_v12_manifest --test register_v12_secret` と `cargo test --lib` を実行する。#47 は試験 file を変えない。
3. ttl・clock の内部 fixture を #47 が用意する判断なら、`#[cfg(test)]` だけで足す（公開 API・feature・env・CLI は足さない）。
4. 全件の回帰と #97 の 16 件を head で 1 回実行し、固定 SHA と結果を PR に出す（push と PR は未実施）。
5. 未追跡の写し（`tests/credential_manager.rs`、`tests/register_v12_*.rs`）は commit しない。

## 2026-12-31 追記: draft PR #135、T-55 用の内部 fixture、`27191d6` での全件の実測（最新）

この節が最新。上の節の「push、PR は未実施」「`0f41cf5` での全件の回帰は未実施」「ttl・clock の fixture は判断待ち」は古い状態。

- branch: `feat/47-registration-with-96`（worktree `repo/impl-47`）。remote は `origin`（agent-hand/superbash）。
- 根拠の指示: Board `bb-etfvhf`（送り主 sam-http）。受領は返信済み。

### 実施内容

- `feat/47-registration-with-96` を通常 push し、draft PR #135 を作った（base `integration/80-02-registration`、本文に `Closes #47` と #96 合成 `7a6f121` = `0a170c1` の merge の依存を記載）。merge・Close はしていない。
- `27191d6`: T-55 用の `#[cfg(test)]` の内部 fixture を足した。
  - `registration.rs`: `Registry` の時刻の取得を `now()` に集めた。試験 build だけ `skew` と `pub(crate) fn advance(&self, by)` を持つ。通常 build は `Instant::now()` のままで、`DEFAULT_TTL`（10 分）は変えていない。
  - `server.rs`: `#[cfg(test)] pub(crate)` の `with_registration_ttl(self, ttl) -> Self`（共有の前にだけ効く）と `advance_registration_clock(&self, by)`。
  - `register_v12_internal_tests.rs`: 接点の説明に上の 2 つを足した（本体は #82 が書く）。
  - T-30 の timeout は既存の `with_step_timeout` に crate 内試験から届くので、足していない。
  - 公開 API・feature・env・CLI・製品の log 機構・観測 I/F は足していない。

### Board の判断（`bb-etfvhf`）

- (a) T-55・T-30 に要る分だけ `#[cfg(test)]` の内部 fixture で clock・短い ttl・timeout を足す。
- (b) 製品の log 機構は足さない。stderr の捕捉は #82/#95 側。
- (c) T-49・T-07 は #82 側。製品に観測 I/F は足さない。

### 検証の結果（実行して確認した物）

- `5f486d1` で #97 を除く全件を 1 回: `register_v12_*` 以外の試験 binary は全て失敗 0。`register_v12_*` の 4 本（`2d7e4ab` の版、未追跡）は 7 通過・24 失敗。
- fixture（commit 前の作業 tree）: build は error 0、`cargo test --lib` は 71 通過・0 失敗（`test_clock_expires_a_waiting_registration` を含む）。clippy は既存の警告 1 件（`run_registration_bounded` の引数 8 個）、fmt は差分なし。release の binary の `strings` に `advance_registration_clock`・`with_registration_ttl`・`put_calls` は 0 件（対照の `listening on` は 1 件）。
- `27191d6` で全件（lib・bins・tests、#97 の `tests/credential_manager.rs` を含む）を 1 回: `register_v12_*` 以外は全て失敗 0。`credential_manager` は 16 通過・0 失敗。lib は 71 通過。`register_v12_*` の 4 本は 7 通過・24 失敗（input 0/7、manifest 2/4、secret 3/7、state 2/6。通過/失敗）。

### 未実施・未検証

- put が呼ばれない事・1 回だけ呼ばれる事、T-55 の期限、T-30 の時間切れを #82 の試験で確かめる事（#82 の crate 内試験が未着。fixture 側の単体は `test_clock_expires_a_waiting_registration` だけ）。
- `register_v12_*` の 24 件の失敗の内訳は `27191d6` では数え直していない（数は `0f41cf5` の時と同じ）。
- この引継ぎの commit の後の head での再実行（差は文書だけ）。
- #50 の `Events` との接合。clippy の警告 1 件は未修正。
- 仮の判断（`credentialRef` の無い toolset での `plan_submit` の誤りの形、`store` の target の照合）は未承認のまま。

### 阻害要因

- #82 の試験本体（crate 内 module と、結合試験側の直し）の到着待ち。

### 再開の手順

1. `check_messages` で SB-82・`bantou-board` の返信を読む。
2. #82 の新しい SHA が来たら、未追跡の写し 4 本と `src/mcp/register_v12_internal_tests.rs` の本体を取り直し、`packages/superbash` で `cargo test --no-fail-fast --lib --bins` と全ての `--test` を 1 回実行する。#47 は試験 file を変えない。
3. 結果と固定 SHA を PR #135 に書く。全件完走まで draft のままにし、merge・Close はしない。
4. 未追跡の写し（`tests/credential_manager.rs`、`tests/register_v12_*.rs`）は commit しない。

## 2026-12-31 追記 2: `action` と `retryAfterMs` の確定仕様への修正（最新）

この節が最新。1 つ上の節の「再開の手順」は有効。上の節の「remote の head は `e61c04c`」は古い状態。

- branch: `feat/47-registration-with-96`（worktree `repo/impl-47`）。draft PR #135。
- 根拠の指示: Board `bb-aydt8q`（送り主 sam-http）。受領は返信済み。

### 実施内容

- `e190954`（`packages/superbash/src/mcp/registration.rs` だけ）:
  - `View::to_json` の `action` を `{type: "open", url}` にした（`docs/specs/credential-interface.md` の 256 行・668 行の記述と同じ形）。
  - `RETRY_AFTER_MIN_MS` を 1,000、`RETRY_AFTER_MAX_MS` を 30,000 にした（以前は 1 と 10 分の仮の値）。範囲の外は登録失敗のまま（丸めない）。
  - lib の試験 2 件を足した（`retry_after_is_limited_to_one_to_thirty_seconds`、`view_action_is_an_open_action_with_the_url`）。
- callback は触っていない。`server.rs` の `callback_url` は今も Host header から組み立てている（P-HK-14 と不整合のまま）。#50 の `Events::callback_url` への接続は、#50 担当の固定差分を親が後で統合する（`bb-aydt8q`）。#47 は callback 関連の実装を増やさない。

### 検証の結果（実行して確認した物）

- commit 前の同じ内容の作業 tree で全件（lib・bins・tests、#97 の 16 件を含む）を 1 回: `register_v12_*` 以外の試験 binary は全て失敗 0。lib は 73 通過・0 失敗。`credential_manager` は 16 通過・0 失敗。`register_v12_*` の 4 本（`2d7e4ab` の版、未追跡）は 7 通過・24 失敗（input 0/7、manifest 2/4、secret 3/7、state 2/6。通過/失敗）。
- fmt は差分なし。clippy は既存の警告 1 件（`run_registration_bounded` の引数 8 個）。

### 未実施・未検証

- `retryAfterMs` の 1〜30 秒を共通側の範囲として書いた仕様書の行は見つけていない（`npm-credential-registration.md` の N-6 は provider 側の丸め）。根拠は Board の指示だけ。範囲の外を丸めるか失敗にするかは確認していない（現状は失敗）。
- `e190954` の commit の後の head での再実行と、release の binary の確認。
- PR #135 の Development リンク（`closingIssuesReferences` が空）。付け方は調査中。
- callback の Host header 推測の解消（#50 の統合待ち）。
- 上の節の未検証の項目（#82 の試験本体待ち）はそのまま。

## 2026-12-31 追記 3: #82 の crate 内試験の本体（`e492a25`）の取り込みと、外の 4 本の失敗 24 件の分類（最新）

この節が最新。上の節の「remote の head は `2d7b170`」「#82 の試験本体待ち」は古い状態。

- branch: `feat/47-registration-with-96`（worktree `repo/impl-47`）。draft PR #135。

### 実施内容

- `156074c`: `packages/superbash/src/mcp/register_v12_internal_tests.rs` を、#82 の `e492a25`（branch `test/82-credential-register-v12`）の本体に置き換えた。413 行、sha256 `7f31a98a959cb70d0f341c604c2b6a033af1c535c98a044c5be51b925e7807f8`（SB-82 の申告と一致を確認）。中身は #82 の物のままで、#47 は変えていない。
- 外の 4 本（`tests/register_v12_*.rs`）も `e492a25` の版に取り直した（未追跡のまま。commit していない）。`e492a25` と `2d7e4ab` の差は crate 内試験と #82 の引継ぎ文書だけで、外の 4 本の中身は同じ。

### 検証の結果（実行して確認した物）

- `156074c` と同じ内容の作業 tree（commit の前）で全件（lib・bins・tests、#97 の 16 件を含む）を 1 回:
  - lib は 80 通過・0 失敗。`register_v12_internal_*` の 7 件は全て通過（completed で put 1 回、input の後の completed で put 1 回、failed・cancel・期限切れで put 0 回、callbackUrl 無しの callback 待ちは失敗、callbackUrl 有りは待つ）。
  - `register_v12_*` 以外の試験 binary は全て失敗 0。`credential_manager` は 16 通過・0 失敗。
  - 外の 4 本は 7 通過・24 失敗（input 0/7、manifest 2/4、secret 3/7、state 2/6。通過/失敗）。
  - fmt は差分なし。clippy は既存の警告 1 件。
- 失敗 24 件の文面を全件読んだ:
  - 18 件は、4 本それぞれの `assert_put_calls`（input 218 行、manifest 180 行、secret 256 行、state 281 行）が出す Red。この関数は引数を `_sb` で受けて使わず、必ず panic する。製品側の変更では通らない。
  - 6 件は外の試験に口が無い物: T-26（state 541 行）、T-49（manifest 471 行）、T-07（manifest 361 行）、T-55 の期限（secret 789 行）、server の log（secret 842 行）、T-30 の時間切れ（state 606 行、`Elapsed`）。

### 未実施・未検証

- `156074c` の commit の後の head での再実行（実測は commit の前の同じ内容の作業 tree）。release の binary の確認。
- 外の 4 本の 24 件を通す事。外の試験（server は子 process）から `#[cfg(test)]` の口には届かない。外の 4 本をどう扱うか（削る・crate 内へ移す・残す）は #82 と Board の判断で、未確定。
- T-30 の時間切れ: crate 内試験は `with_step_timeout` を使っていない（SB-82 の申告）。時間切れの検証は未着。
- PR #135 の Development リンク（`closingIssuesReferences` が空）。#126 は base を変えた 2 分後に `connected` の event で #50 に繋がっていた。#135 での付け方は未特定。
- callback の Host header 推測の解消（#50 の統合待ち）。#50 の `Events` との接合。clippy の警告 1 件。

### 再開の手順

1. `check_messages` で SB-82・`bantou-board` の返信を読む。
2. 外の 4 本の扱いが決まったら、#82 の新しい SHA から取り直して全件を 1 回実行する。#47 は試験 file を変えない。
3. T-30 の時間切れの crate 内試験が来たら、同じ path に sha256 を照合して採り、`cargo test --lib` を実行する。
4. 未追跡の写し（`tests/credential_manager.rs`、`tests/register_v12_*.rs`）は commit しない。

## 2026-12-31 追記: Host からの callback URL の推測の解消、Development リンク、#50 との試し merge

branch `feat/47-registration-with-96`、worktree `repo/impl-47`。基点は `dd1ee9a`。Board の指示 `bb-v55bfx` に沿う。この節が最新で、上の節の「未実施・未検証」のうち下記で触れた項目は、この節の記載を優先する。

### 実施した事

- `packages/superbash/src/mcp/server.rs`: request の Host から callback URL を作る仮の関数 `callback_url` と定数 `CALLBACK_PATH` を削った（仕様 P-HK-14「推測しない」）。`Inner` に `callback_url: Option<String>`（既定 `None`）を足し、`SuperbashServer::with_callback_url(Option<String>)` で明示の値を渡す形にした。`submit` の引数は変えていない。
- `with_callback_url` は製品の起動（`main.rs`・`http.rs`）からは呼んでいない。配備側の設定口が未決（Board `bb-mv8dx1`）のため。この状態では `begin` に `callbackUrl` は渡らない。
- PR #135 の Development を、GraphQL の `addCloseIssueReferences`（`issueId`・`pullRequestIds`）で Issue #47 と結んだ。取り消しは `removeCloseIssueReferences`。
- 試験 file と #50 の差分は変えていない。

### 検証の結果（実行して確認した物）

- `dd1ee9a`（変更の前）で全件を 1 回: `register_v12_*` 以外は失敗 0（lib 80、`credential_manager` 16 を含む）。外の 4 本は 7 通過・24 失敗（Red 18 件、口が無い物 6 件）。
- 今回の差分を入れた作業 tree（commit の前）で全件を 1 回: 通過・失敗の一覧は `dd1ee9a` と同じ（diff なし）。lib 80 通過、`register_v12_internal_*` 7 件通過、`register_v12_*` 以外は失敗 0、外の 4 本は 7 通過・24 失敗のまま。
- `cargo fmt --check` は rc=0。`cargo clippy --lib --bins --tests` は rc=0（`src` 側の警告は既存の `exec.rs` 374 行の 1 件。他の 2 件は未追跡の写し `tests/register_v12_secret.rs`）。
- release の binary（差分込み）に対する `strings`: `put_calls`・`advance_registration_clock`・`with_registration_ttl`・`register_v12_internal` は 0 件（対照の `listening on` は 1 件）。
- PR #135 の readback: `closingIssuesReferences` に #47、draft のまま、本文 1 行目は `Closes #47`。
- #50（PR #126、head `00ec4dd`）を `dd1ee9a` + 今回の差分へ試しに merge（使い捨ての `repo/trial-47-50`、commit なし）:
  - 衝突は `src/mcp/mod.rs` の 1 か所（`pub mod` の行。両方を残せば済む）。`http.rs` は自動で合成。`cargo check --lib --bins --tests` は rc=0。
  - lib 102 通過、`connection` 8 通過、`registration_callback_http` 6 通過。`mcp` は 12 通過・1 失敗。
  - 失敗は `http_endpoint_origin_and_host_checks`（`tests/mcp.rs` 513 行、repo の無い `/other` が 400 で無く 404）。`00ec4dd` 単独（`repo/only-50`）で 3 回とも再現し、#47 単独では 3 回とも通る。`00ec4dd` の `http.rs` は repo の検査に `req.uri().path() == ENDPOINT` の条件を足している。SB-50 へ伝えた（返信は未着）。

### 未実施・未検証

- この commit の後の head での全件の再実行（実測は commit の前の同じ内容の作業 tree）。
- `with_callback_url` と #50 の `Events`（`Bound::with_events`）へ同じ値を渡す接合。配備側の設定口（`bb-mv8dx1`）が未決。製品の起動で callback 型の登録が通る事は未検証（crate 内試験は `callbackUrl` 無しで失敗終端になる事と、`submit` に直接渡した時に待ちに入る事だけを確かめている）。
- 外の 4 本の 24 件。SB-82 が crate 内試験への移し替えを作業中（`bb-tp86ag`）。T-49・T-07・server の log（secret 842 行）は SB-82 が未切り分け。T-30 の時間切れの crate 内試験は未着。
- #50 の側の `tests/mcp.rs` の失敗の解消（#50 の担当）。解消後の合成での全件。
- clippy の既存の警告 1 件。

### 残っている使い捨ての worktree

- `repo/trial-47-50`（detached、`dd1ee9a` に `00ec4dd` を `--no-commit` で merge し、今回の差分を当てた物）と `repo/only-50`（detached、`00ec4dd`）。どちらも commit なし。要らなくなったら `git worktree remove --force <path>`。

### 再開の手順

1. `check_messages` で SB-50・SB-82・`bantou-board` の返信を読む。
2. SB-50 が `http.rs` を直した新しい SHA を知らせたら、`repo/trial-47-50` を作り直して同じ試し merge と `cargo test --lib --test registration_callback_http --test connection --test mcp` を実行する。
3. 配備側の設定口が決まったら、その値を `with_callback_url` と `Events::new` の両方へ渡す繋ぎを足し、callback 型の登録を端から端まで確かめる。
4. SB-82 の新しい SHA が来たら、crate 内試験を sha256 を照合して採り、全件を 1 回実行する。#47 は試験 file を変えない。未追跡の写しは commit しない。

## 2026-12-31 追記 5: `80fd7f9` での全件の実測と、外の試験 5 件の失敗の位置の変化（最新。上の節の訂正を含む）

branch `feat/47-registration-with-96`、worktree `repo/impl-47`、head `80fd7f9`（remote と同じ。PR #135 は draft のまま）。

### 訂正

- 上の節「Host からの callback URL の推測の解消」の「通過・失敗の一覧は `dd1ee9a` と同じ」は、試験名ごとの通過・失敗については正しいが、失敗の理由は同じで無い。外の試験 5 件は、失敗の位置が手前へ動いた（下記）。
- 同じ節の「未実施: この commit の後の head での全件の再実行」は、下記のとおり実施した。

### 検証の結果（`80fd7f9` で実行して確認した物）

- 全件を 1 回（34 本）: `register_v12_*` 以外は失敗 0。lib 80 通過、`register_v12_internal_*` 7 件通過。外の 4 本は 7 通過・24 失敗（input 0/7、manifest 2/4、secret 3/7、state 2/6）。試験名ごとの通過・失敗の一覧は commit の前の作業 tree と同じ（250 行、diff なし）。
- release の binary に対する `strings`: `put_calls`・`advance_registration_clock`・`with_registration_ttl`・`register_v12_internal` は 0 件（対照の `listening on` は 1 件）。
- 失敗 24 件の理由の内訳: `dd1ee9a` は Red 18・他 6。`80fd7f9` は Red 13・他 11。
- 理由が変わった 5 件: T-23・T-59（`tests/register_v12_state.rs` 488 行）、T-44・T-45・T-47（`tests/register_v12_input.rs` 510・556・658 行）。
  - `dd1ee9a`: callback 待ち（`waiting`）に入った後、put の回数を観測する口が無い Red（state 281 行・input 218 行）で失敗。
  - `80fd7f9`: 応答が `status: failed`・`code: registration_failed` で、`waiting` を期待する手前の assert で失敗。
- 原因の見立て（log の突き合わせによる推定。個別には確かめていない）: 外の試験は binary を起動して `wait: callback` を返す登録コマンドを使う。`80fd7f9` で Host からの組み立てを外したので、製品の起動からは `begin` に `callbackUrl` が渡らず、callback 待ちの応答が失敗終端になる。callback URL を明示で渡す設定口は未決（Board `bb-mv8dx1`）。

### 意味

- `80fd7f9` は仕様 P-HK-14（推測しない）には沿うが、設定口が決まるまで、製品の起動では callback 型の登録が待ちに入らない。`dd1ee9a` までは Host からの推測で待ちに入っていた。
- 戻すか保つかは Board の判断待ち。#47 の側では revert していない。試験 file は変えていない。

### SB-50 からの返信（2026-12-30T18:28Z、受領済み）

- `http_endpoint_origin_and_host_checks` の失敗は SB-50 の scratch でも再現。`req.uri().path() != CALLBACK_PATH` に替える修正は scratch の local commit だけで、`feat/50-registration-events` へは未反映（SB-50 の報告。こちらでは未検証）。
- 接合の口は 2 案: #47 の `SuperbashServer::with_callback_url(Option<String>)` と、SB-50 の試作の `with_events`（`Events::callback_url()` から取る）。どちらに寄せるかは Board の判断待ち。

### 残作業・阻害要因

- Board の判断待ち: (a) callback URL の設定口（`bb-mv8dx1`）、(b) 接合の口をどちらに寄せるか、(c) 設定口が決まるまで `80fd7f9` を保つか戻すか。
- 外の 4 本の 24 件（SB-82 が作業中）。上の 5 件は、設定口か試験の側の渡し方が決まるまで `waiting` に届かない。

### 再開の手順

1. `check_messages` で `bantou-board`・SB-50・SB-82 の返信を読む。
2. (c) が「戻す」なら `git revert 80fd7f9` の `server.rs` の分だけを戻して push し、全件を 1 回実行して 5 件が Red へ戻る事を確かめる。「保つ」なら (a)(b) の決定に沿って繋ぎを足す。
3. その後は上の節の再開の手順 2〜4 に同じ。

## 2026-12-31 追記 6: Board `bb-gejpgg` の判断、SB-82 の `1f60046` の取り込み、callback URL の設定口の調査（最新）

branch `feat/47-registration-with-96`、worktree `repo/impl-47`。この節の commit の親は `f047c71`。PR #135 は draft のまま。

### Board `bb-gejpgg`（sam-http 由来）の判断

- (c) Host header からの推測へ戻さない。`80fd7f9` の向きを保つ（P-HK-14、#89 T26）。追記 5 の再開の手順 2（「戻す」の場合）は不要になった。
- (b) #50 の `Events` を state・相関・callback URL・待ち期限の単一の正本とする。#47 の `Registry` は登録記録と put の責務に限り、`with_events` の接合に寄せる。`with_callback_url` を独立した二重の正本にしない。#50 の担当ソースは直接変えず、候補 patch を受けて統合する。
- (a) 実配備で callback URL を供給する既存の正式な設定・起動 I/F の有無を read-only で確かめる。無ければ新しい公開 I/F は作らず、最小の設定口の案を報告する。
- #95 は別担当。長い sleep・poll は足さない。終われば報告して停止する。

### 実施した事

- SB-82 の `test/82-credential-register-v12` の `1f6004625a90df2bdf7489b313c37edb5d3b724e` から 5 file を取り込んだ。`src/mcp/register_v12_internal_tests.rs` は sha256 `d490d1eeb97dc1596e65c32f240ef93ed02b0945cf9af556b67c9115da21a29d`（SB-82 の通知の値と一致、1056 行・26 件）。外の 4 本（`tests/register_v12_{input,manifest,secret,state}.rs`）は同じ commit の物で、`assert_put_calls` は 0 件。試験 file は手で変えていない。
- この節の commit に入れたのは、crate 内試験とこの文書の 2 file だけ。外の 4 本と `tests/credential_manager.rs` は未追跡の写しのまま（#82・#97 の担当の物）。
- 製品のソースは `80fd7f9` から変えていない。`with_events` への寄せ替えは未実施。

### 検証の結果（親 `f047c71` + 取り込みの作業 tree で実行して確認した物）

- `cargo check --lib --bins --tests`: errors 0。`cargo fmt --check`: 差分なし。
- 全件を 1 回（34 本）: `register_v12_*` 以外は失敗 0。lib 99 通過、crate 内試験 26 件通過。
- 外の 4 本: 20 通過・11 失敗（input 4/3、manifest 4/2、secret 8/2、state 4/4）。SB-82 の隔離合成の実測と同じ。
  - `registration_failed` の 5 件: T-44・T-45・T-47（input 502・548・650 行）、T-23・T-59（state 478 行）。製品の起動から callback URL が渡らない事に当たる（下記 (a)）。
  - 外の試験の側に手段が無い 5 件: T-49（manifest 461 行）、T-07（manifest 351 行）、T-55 の期限（secret 781 行）、server の log（secret 834 行）、T-26（state 531 行）。
  - 時間切れ 1 件: T-30（state 596 行、`Elapsed`）。
- release の binary の `strings`: `put_calls`・`advance_registration_clock`・`with_registration_ttl`・`with_step_timeout`・`register_v12_internal` は 0 件（対照の `listening on` は 1 件）。
- `src` の口の属性: `put_calls`（`credential.rs` 111 行）・`with_registration_ttl`・`advance_registration_clock`（`server.rs` 88・98 行）は `#[cfg(test)]`。`with_step_timeout`（`server.rs` 69 行）は `pub` で `cfg(test)` が付いていない。

### (a) callback URL の設定口の調査（read-only。値と秘密は読んでいない）

読んだ範囲では、callback URL を供給する既存の正式な設定・起動 I/F は見つからなかった。

- 起動の引数: `packages/superbash/src/cli.rs` の `--sandbox`・`--host`・`--port` の 3 つだけ。`--host`・`--port` は待ち受けの設定で、P-HK-14 はここからの推測を禁じる。
- 環境変数: `main.rs` が読むのは `XDG_STATE_HOME`・`HOME`（資格情報の保存の根）だけ。`src` に callback URL を読む環境変数は無い。
- 起動の call-site: `main.rs` 86 行 `http::serve_connections(server, &cli.host, cli.port)`。#47 の `with_callback_url` の呼出しは定義の他に無い。
- #50（`00ec4dd`）: `http.rs` の `bind` の既定は `Events::new(None)`。`Bound::with_events` は定義だけで、試験の外に呼出しは無い。`main.rs`・`cli.rs` は #50 でも SB-50 の scratch（`.scratch/join-50-47-v2`）でも差分が無い。
- 配備手順: `README.md`（起動の引数 61 行、launchd 117 行〜）と `contrib/launchd/io.example.superbash.plist` の引数は `--host`・`--port` だけ。plist に `EnvironmentVariables` の key は在るが、callback の語は無い。
- 仕様: P-HK-14（`docs/specs/oauth-authorization-flow.md` 671 行）は「既存の設定のどこを使うかは #50 の初めの実装と試験で照合する」、742 行は「設定の置き場所と形は決めていない」、969 行は未決の項目として挙げる。
- 帰結: 実 binary では `begin` に `callbackUrl` が渡らず、callback 型の登録は `registration_failed` になる（P-HK-14 の「設定が無い時」の扱い）。実 binary での callback は未達。

### 最小の設定口の案（未合意・未実装。Board の判断待ち）

- 起動の引数を 1 つ足す（名前の案 `--callback-url <絶対 URL>`。既定は無し）。`cli.rs` は「起動の引数は server の運用の設定だけ」としており、既存の 3 つと同じ置き場になる。
- `main.rs` でその値から `Events::new(<値>)` を 1 つ作り、HTTP の側（`Bound::with_events`）と登録の側（`with_events`）へ同じ物を渡す。`with_callback_url` は `with_events` への寄せ替えの時に削る。
- 理由: P-HK-14 が明示の値を求める事、Host・`--host`・`--port` からの推測が不可である事、値の出所を 1 つにできる事。
- 構文の検査（P-CL-5 と同じにするか）と、`README.md`・plist の雛形の追記は未検討。

### 残作業・阻害要因

1. 設定口の案への Board の判断（未着）。決まるまで外の 5 件（T-44・T-45・T-47・T-23・T-59）は通らない。
2. `with_events` への寄せ替え: SB-50 の候補 patch を受けて統合する（未受領）。#50 の `00ec4dd` 単独の `http_endpoint_origin_and_host_checks` の失敗の修正は、SB-50 の scratch の local commit だけで、#50 の branch へは未反映。
3. 外の 6 件（T-49・T-07・T-55・log・T-26・T-30）: SB-82 の切り分け・移し替え待ち。#47 の側で試験 file は変えない。
4. `with_step_timeout` が `cfg(test)` で無い事の扱いは未判断。
5. 使い捨ての worktree `repo/trial-47-50`・`repo/only-50` が残っている（commit なし。`git worktree remove --force` で消せる）。

### 再開の手順

1. `check_messages` で `bantou-board`・SB-50・SB-82 の返信を読む。
2. `cd repo/impl-47 && git status --short && git log --oneline -3` で head と未追跡の写しを確かめる。
3. SB-50 の候補 patch が届いたら、sha を照合して `with_events` へ寄せ替え、`with_callback_url` を削る。全件を 1 回実行する。
4. 設定口が決まったら `cli.rs`・`main.rs` に足し、外の 5 件が `waiting` に入る事を全件の実行で確かめる。
5. SB-82 の新しい版が届いたら、sha256 を照合して 5 file を同じ commit の物に揃える。

## 2026-12-31 追記 7: Board `bb-of67hh` で設定口の案を撤回、callback URL の責務の照合、T-05・T-06 の修正（最新。追記 6 の案の訂正を含む）

対象: 接合候補 `f57c6aa`。作業域は使い捨ての `repo/cand-47-50`（local の branch `fix/47-begin-state-on-join`、head `f57c6aa`、未 commit）。`repo/impl-47` は branch `feat/47-registration-with-96`、head `5ec2a22`。

### 訂正（追記 6 に対して）

- 追記 6 の「最小の設定口の案」（`--callback-url`）は、Board `bb-of67hh`（sam-http 由来、2026-12-30T18:45Z）で撤回された。追加の実装はしない。既定の URL と Host header からの推測も入れない。
- 追記 6 の再開の手順 4（設定口を `cli.rs`・`main.rs` に足す）は無効。

### 実施した事

- `bb-of67hh` を受領して返信した。照合の報告も同じ instructionId で返信した（送信済み。Board の判断は未着）。
- T-05・T-06 の修正を `repo/cand-47-50` に当てた（未 commit）。`begin` の context に state を必ず渡し、`callbackUrl` は在る時だけ渡す。
  - `packages/superbash/src/mcp/registration_events.rs`: `issue_state` を追加。
  - `packages/superbash/src/mcp/registration.rs`: `begin` の start の組み立て、`candidate_state: Some(state)`、注記 1 行。
  - 差分の控え: 作業ディレクトリの `.scratch/cand-47-50-begin-state.diff`（`packages/superbash/src` の未 commit の差分の全体。今回の 4 か所以外の差分も含み、その由来はこの session では確かめていない）。
- callback URL の責務を、仕様と実コードで読み取りだけで照合した。

### 確認できた事実（`f57c6aa`）

- 受け口は在る: `GET /credential/callback`（`http.rs` 294 行、`CALLBACK_PATH`）。
- Server の `callbackUrl` は、試験以外では `Events::new(None)` だけ（`http.rs` 250、`registration.rs` 661、`server.rs` 1039）。`with_events` は定義だけで、`main.rs` からの呼び出しは無い。`cli.rs` の引数は `--sandbox`・`--host`・`--port` のみ。
- 個別側: `packages/commands/src/gitea/command/credential/register.ts` は 18 行で token の保存だけ。`resolveClientConfig`・`client_id`・`redirect_uri` は `packages/commands/src` に 0 件。GitHub の登録コマンドは見当たらない。
- 認可 WebView・Host header の接点は `packages/superbash/src` に 0 件。Bantou Host の側のコードはこのリポに無く、読んでいない。
- 仕様: `credential-sequence.md` 91 行は戻り先を「対象 OAuth App へ事前登録した Superbash の HTTP callback endpoint」とする。Gitea の仕様 5.1 の手順 3・5 は `context.callbackUrl` と設定の `redirect_uri` の文字列一致を求め、5.5 の設定の置き場は未確定（Q1）。P-HK-14 は「既存の設定のどこを使うかは #50 の実装で照合する」のまま。
- 読み（決定ではない）: 実値が定義されるのは個別側の client 設定の `redirect_uri` だけで、Server がその値を得る経路は仕様でも実装でも決まっていない。

### 検証の結果（`repo/cand-47-50` の未 commit の作業 tree で実行）

- 実行: `cargo test --no-fail-fast --lib --test register_v12_input --test registration_callback_http`（log は `/tmp/sb47-fix-test.log`）。
- 通過: lib 121、crate 内試験 26、#50 の callback の試験 6、T-05・T-06。`cargo fmt --check` は rc 0。
- 失敗: T-44・T-45・T-47（`registration_failed`）。#82 の偽コマンドは再送の後に `wait: callback` を返し（`register_v12_input.rs` 79 行）、試験の server は `start_server(&sb, &dir, None)` で callback URL 無しで起動する。`NoCallbackUrl`（`registration.rs` 833 行）で拒まれる読みに合うが、stderr での確定はしていない。`80fd7f9` 以後の log からこの形で落ちている。
- 未実施: 全件の実行、`register_v12_state`（T-15・T-26）・`manifest`・`secret` の実行、`resume` の `start`（`registration.rs` 531 行）の扱いの変更。

### 残作業・阻害要因

1. Board の判断待ち（未着）: (1) Server が `callbackUrl` を得る経路。(2) 決まるまで T-44・T-45・T-47・T-15 を #47 の完了条件から外すか、#82 の側で前提を直すか。
2. T-05・T-06 の修正は未 commit・未 push。接合の branch への反映は未実施。
3. 追記 6 の残作業 2〜5 は変わらず残る。

### 再開の手順

1. `check_messages` で `bantou-board` の `bb-of67hh` への判断を読む。
2. `cd repo/cand-47-50 && git status --short && git diff --stat` で未 commit の差分が残っている事を確かめる（無ければ `.scratch/cand-47-50-begin-state.diff` と照合する）。
3. 全件を 1 回実行し、T-05・T-06 の通過と他の試験への影響を確かめてから、commit の可否を Board に確認する。
4. `callbackUrl` の経路が決まるまで、設定口・既定 URL・Host 推測を足さない。#82 の試験 file は #47 の側で変えない。

## 2026-12-31 追記 8: Board `bb-muqzic` への対応、最小差分の固定、PR #135 へのコメント（最新）

対象: branch `feat/47-registration-with-96`（worktree `repo/impl-47`、head `5ec2a22`、PR #135 draft）。接合候補は `repo/cand-47-50`（local の branch `fix/47-begin-state-on-join`、head `f57c6aa`、未 commit の差分あり）。

### 実施した事

- PR #129（#45、head `7db2835`）と PR #128（#46、head `ee6d8ca`）の callback URL・client 設定の照合を Board へ報告した（送信済み）。指示の commit `25c1af28`・`d968441` と各 head の差は、引継ぎ文書だけ（各 2 commit）。
- T-05・T-06 の最小差分を patch に固定した: `.scratch/cand-47-50-begin-state-minimal.patch`（作業ディレクトリの直下の `.scratch`。3 hunk・55 行、sha256 の先頭 `5669c178f2e1`）。中身は `registration.rs` の 697・723 行の hunk と、`registration_events.rs` の `issue_state` の追加。
- PR #135 へコメント 1 件で記録した: https://github.com/agent-hand/superbash/pull/135#issuecomment-8231386372

### 確認できた事実

- `5ec2a22` は `begin` の context に `state` を必ず入れる（`registration.rs` 686 行）。`state` が欠けるのは接合候補 `f57c6aa` の側だけ。
- patch は素の `f57c6aa` に `git apply --check` が通る（一時 index。作業 tree は変えていない）。
- `repo/cand-47-50` の作業 tree（`f57c6aa` + patch + 整形だけの hunk 3 件 + crate 内試験の変更）で全件を 1 回実行: 270 通過・11 失敗。T-05・T-06 は通過。lib 121、`registration_callback_http` 6 は通過。
- 失敗 11 件: `registration_failed` が 5 件（T-44・T-45・T-47・T-23・T-59）、試験の側の手段が未定の Red が 5 件（T-26・T-07・T-49・T-55・T-28/29/53/54）、時間切れが 1 件（T-30）。
- `main.rs` は `Events` を繋がず、`cli.rs` に callback URL の引数は無い。外の試験は `start_server(&sb, &dir, None)` で起動する。

### 未検証・未確認

- patch だけを当てた tree での試験の実行。
- `registration_failed` の 5 件の原因（`NoCallbackUrl` の読み。stderr での確定は未実施）。
- T-15 の個別の結果（log の検索に出なかった）。
- `mod.rs` と `registration.rs` 952・1006 行の整形の差の由来、`repo/cand-47-50` の `register_v12_internal_tests.rs` の差（`1f60046` と 40 行）の由来。

### 変更した file

- この文書（未 commit）。
- 作業ディレクトリ直下の `.scratch/cand-47-50-begin-state-minimal.patch`、`.scratch/pr-135-comment-begin-state.md`（git の外）。
- ソースの commit・push は無い。`repo/cand-47-50` の差分も未 commit のまま。

### 残作業・阻害要因

- callback URL をどこから `Events` へ供給するかは未決定（Board `bb-of67hh` で `--callback-url` の案は撤回。既定の URL と Host header からの推測は入れない）。決まるまで、callback 型に頼る 5 件は通らない読み。
- patch を PR の head へ入れるか、接合の側で持つかは Board の判断待ち。

### 再開の手順

1. `check_messages` で Board の返事を読む。
2. patch だけの検証: `f57c6aa` の使い捨て worktree を作り、`git apply` で patch を当て、#82 の試験 file 4 件を置いて `cargo test --no-fail-fast` を実行する。
3. `registration_failed` の 5 件は、T-44 を 1 件だけ実行し、server の stderr で `NoCallbackUrl` かを確かめる。

## 2026-12-31 追記 9: patch だけを当てた tree での試験（最新）

対象: 使い捨ての worktree `.scratch/patch-only-f57`（作業ディレクトリ直下。`f57c6aa` の detached HEAD + `.scratch/cand-47-50-begin-state-minimal.patch` + #82 の試験 file 4 件。未 commit）。追記 8 の「未検証: patch だけを当てた tree での試験」の続き。

### 実施した事と結果

- `cargo test --no-fail-fast --test register_v12_input --test register_v12_state --test registration_callback_http` を 1 回実行（log は `/tmp/sb47-patch-only2.log`）。
  - `register_v12_input`: 4 通過・3 失敗（T-44・T-45・T-47）。T-05・T-06（`begin_launches_once_with_begin_request_t05_t06`）は通過。
  - `register_v12_state`: 4 通過・4 失敗（T-26・T-59・T-23・T-30）。
  - `registration_callback_http`: 6 通過。
- lib の試験は compile できない（`/tmp/sb47-patch-only.log`）。`E0061` が 2 件: `src/mcp/register_v12_internal_tests.rs` の 227・238 行が `submit` に引数を 4 個渡すが、method は 3 個。この file は patch が触っていない（`git status` で変更なし）ので、`f57c6aa` に元から在る不整合。`repo/cand-47-50` の作業 tree で lib が通ったのは、この file の未 commit の変更（`1f60046` と 40 行の差）が在るため。

### 未検証・未確認

- lib の試験の、patch だけの tree での結果（compile できないので 0 件）。
- T-44 の `registration_failed` の原因（log に `NoCallbackUrl` の文字列は 0 件。server の stderr は未取得）。
- `register_v12_manifest`・`register_v12_secret` と他の試験は、この tree では未実行。
- T-15 の個別の結果（名前に `t15` を含む試験が見つからない）。

### 変更した file

- この文書（未 commit）。使い捨ての worktree `.scratch/patch-only-f57`（残してある）。ソースの commit・push は無い。

### 残作業・阻害要因

- 接合候補に要る物は patch の 3 hunk だけでは足りず、`register_v12_internal_tests.rs` の `submit` の呼び出しの修正（引数 3 個へ）も要る。どの差分を誰の branch で持つかは Board の判断待ち。
- callback URL を `Events` へ供給する箇所は未決定のまま（追記 7・8 と同じ）。

### 再開の手順

1. `check_messages` で Board の返事を読む。
2. 使い捨ての worktree を消す時: `git -C repo/cand-47-50 worktree remove --force ../../.scratch/patch-only-f57`。
3. T-44 の原因の確定: 試験の server の stderr を取る口を `tests/common/mod.rs` で確かめ、T-44 を 1 件だけ実行する。

## 2026-12-31 追記 10: T-44 の `registration_failed` の原因の確定（最新）

対象: 使い捨ての worktree `.scratch/patch-only-f57`（追記 9 と同じ。`f57c6aa` + patch + #82 の試験 file 4 件。未 commit）。追記 9 の「未検証: T-44 の原因」の続き。

### 実施した事と結果

- T-44（`input_resubmit_resumes_and_waits_t44`）を 1 件だけ実行: `status: failed`・`code: registration_failed` で落ちる（`register_v12_input.rs` 502 行。log は `/tmp/sb47-t44.log`）。
- 経路の読み:
  - fixture は `perm=p1` の resume に `wait: { type: 'callback' }` の interaction を返す（`register_v12_input.rs` 77〜79 行）。
  - `resume` は、`prepare_state()` が値を返し、かつ callback URL が在る時だけ `candidate_state` を入れる（`registration.rs` 531〜536 行）。`server.rs` 1039 行と `http.rs` 250 行は `Events::new(None)`。
  - state が `None` の callback 型は、`registration.rs` 833 行で `NoCallbackUrl` に成る。
- 実測での確定: 833 行の `NoCallbackUrl` を一時的に `Expired` へ替えて T-44 を実行すると、status が `failed` から `expired` に変わった（`/tmp/sb47-t44-probe.log`）。T-44 は 833 行を通っている。
- 替えた file は元に戻した（sha256 の先頭 `267ab7b3f9954528` で前後一致）。

### 未検証・未確認

- T-45・T-47・T-23・T-59 の原因（個別には未確認。同じ 833 行かは読みだけ）。
- T-26・T-30 の原因。
- lib の試験の patch だけの tree での結果、`register_v12_manifest`・`register_v12_secret`、T-15（追記 9 と同じ）。

### 変更した file

- この文書（未 commit）。ソースの commit・push は無い。使い捨ての worktree は残してある。

### 残作業・阻害要因

- T-44 は、実 binary の `Events` に callback URL が供給されない限り通らない。供給する箇所は未決定のまま（Board の判断待ち。追記 7・8 と同じ）。
- patch と crate 内試験の修正をどの branch で持つかも Board の判断待ち（追記 9 と同じ）。

### 再開の手順

1. `check_messages` で Board の返事を読む。
2. 残り 4 件（T-45・T-47・T-23・T-59）を確かめる時: 同じ手順（833 行を一時的に `Expired` へ替え、該当の試験だけ実行し、file を戻して sha256 を照合）。
3. 使い捨ての worktree を消す時: `git -C repo/cand-47-50 worktree remove --force ../../.scratch/patch-only-f57`。

## 2026-12-31 追記 11: `registration_failed` の残り 4 件の原因の確定（最新）

対象: 使い捨ての worktree `.scratch/patch-only-f57`（追記 9・10 と同じ。`f57c6aa` + patch + #82 の試験 file 4 件。未 commit）。追記 10 の「未検証: T-45・T-47・T-23・T-59 の原因」の続き。

### 実施した事と結果

- `registration.rs` 833 行の `NoCallbackUrl` を一時的に `Expired` へ替えて 4 件を実行（`/tmp/sb47-4probe.log`）。
  - T-45・T-47: status が `failed` から `expired` に変わった。T-44 と同じ 833 行を通る（resume で state が無い callback 型）。
  - T-23・T-59: `registration_failed` のまま。833 行は原因で無い。どちらも `register_v12_state.rs` 478 行（T-13 の手順「待機中で無い」）で落ちる。
- `registration_events.rs` 273 行の `NoCallbackUrl` を一時的に `Expired` へ替えて T-23・T-59 を実行（`/tmp/sb47-273probe.log`）: 両方とも status が `failed` から `expired` に変わった。273 行（`phase_of` の `callback_url` が `None`）を通る。fixture の `probe-cb-reg` は begin に callback 型の interaction を返す（`register_v12_state.rs` 117〜118 行）。
- 替えた file は 2 回とも元に戻した（sha256 の先頭: `registration.rs` は `267ab7b3f9954528`、`registration_events.rs` は `4ce87dc3656428c0`。前後一致）。

### まとめ（実測で確定した範囲）

- `registration_failed` の 5 件は、すべて `NoCallbackUrl` を通る: T-44・T-45・T-47 は `registration.rs` 833 行、T-23・T-59 は `registration_events.rs` 273 行。
- 実 binary は `Events::new(None)`（`server.rs` 1039 行、`http.rs` 250 行）。

### 未検証・未確認

- callback URL を供給した時に、この 5 件が通るか（供給する箇所が未決定なので未実施）。
- T-26・T-30 の原因。
- lib の試験の patch だけの tree での結果（compile できない。追記 9）、`register_v12_manifest`・`register_v12_secret` のこの tree での結果、T-15。

### 変更した file

- この文書（未 commit）。ソースの commit・push は無い。使い捨ての worktree は残してある。

### 残作業・阻害要因

- callback URL を `Events` へ供給する箇所は未決定のまま（Board の判断待ち。追記 7・8 と同じ）。
- patch と crate 内試験の修正（追記 9）をどの branch で持つかも Board の判断待ち。
- PR #135 のコメントは追記 8 の時点の内容で、追記 9〜11 の実測は未反映。

### 再開の手順

1. `check_messages` で Board の返事を読む。
2. T-26・T-30 を調べる時: `.scratch/patch-only-f57/packages/superbash` で `CARGO_TARGET_DIR=<repo/cand-47-50>/target cargo test --test register_v12_state -- t26 t30 --nocapture --test-threads=1`。
3. 使い捨ての worktree を消す時: `git -C repo/cand-47-50 worktree remove --force ../../.scratch/patch-only-f57`。

## 2026-12-31 追記 12: T-26・T-30（時間切れ）の落ち方の確認（最新）

対象: 使い捨ての worktree `.scratch/patch-only-f57`（追記 9〜11 と同じ。`f57c6aa` + patch + #82 の試験 file 4 件。未 commit）。追記 11 の「未検証: T-26・T-30 の原因」の続き。

### 実施した事と結果

- `cargo test --test register_v12_state -- t26 t30 --nocapture --test-threads=1` を 1 回実行（`/tmp/sb47-t26-t30.log`）: 2 通過・2 失敗。
  - 通過: `failed_step_ends_failed_without_reason_t30`、`invalid_step_responses_end_failed_t30`。
  - 失敗: `callback_wait_without_callback_url_fails_t26`（531 行）、`step_timeout_ends_failed_t30`（596 行、`Elapsed`）。
- T-26（読み取り）: `disable_callback_url` が常に `false` を返す（`register_v12_state.rs` 280〜282 行。注記は「方法が決まるまで false を返す」）。試験が 531 行の assert で自ら止まる。本体の動作までは進んでいない。
- T-30 の時間切れ（読み取り）:
  - 試験が待つ上限は 30 秒（`register_v12_state.rs` 45 行 `STEP_TIMEOUT_WAIT`）。fixture の `timeout` mode は終わらない（130〜132 行）。
  - 本体の既定の step timeout は 10 分（`server.rs` 46 行 `DEFAULT_STEP_TIMEOUT`）。`run_step` は `self.inner.step_timeout` を渡す（280 行）。
  - `with_step_timeout`（`server.rs` 75 行）の呼び出し元は `src` と `tests` に無い。`cli.rs`・`main.rs` に timeout の記述は無い。
  - 試験の注記（42〜44 行）: 試験は TEST 専用の内部注入で短い値にする決まりだが、注入の入口の名前と形は未決で、この file はまだ注入していない。

### まとめ（patch だけの tree の外の試験 3 file、失敗 7 件）

- callback URL の未供給（実測で確定。追記 10・11）: T-44・T-45・T-47・T-23・T-59。
- 試験の側の手段が未定（読み取り）: T-26（callback URL を渡さない登録処理を作る方法）、T-30 の時間切れ（短い step timeout を注入する入口）。

### 未検証・未確認

- 短い step timeout を注入した時に T-30 の時間切れが通るか（未実行）。
- callback URL を供給した時に 5 件が通るか（未実行）。
- lib の試験の patch だけの tree での結果（compile できない。追記 9）、`register_v12_manifest`・`register_v12_secret` のこの tree での結果、T-15。

### 変更した file

- この文書（未 commit）。ソースの commit・push は無い。使い捨ての worktree は残してある（ソースは patch の状態。sha256 の先頭は `registration.rs` が `267ab7b3f9954528`、`registration_events.rs` が `4ce87dc3656428c0`）。

### 残作業・阻害要因（どれも Board の判断待ち）

- callback URL を `Events` へ供給する箇所。
- step timeout を試験から短くする入口の名前と形（実 binary への口。`with_step_timeout` は在るが呼び出し元が無い）。
- callback URL を渡さない登録処理を試験から作る方法（T-26）。
- patch と crate 内試験の修正（追記 9）を持つ branch。PR #135 のコメントへ追記 9〜12 の実測を足すか。

### 再開の手順

1. `check_messages` で Board の返事を読む。
2. 判断が来たら、その箇所だけを `repo/cand-47-50` か指示の branch で実装し、該当の試験を実行する。
3. 使い捨ての worktree を消す時: `git -C repo/cand-47-50 worktree remove --force ../../.scratch/patch-only-f57`。

## 2026-12-31 追記 13: patch だけの tree での `register_v12_manifest`・`register_v12_secret`、T-15 の所在（最新）

対象: 使い捨ての worktree `.scratch/patch-only-f57`（追記 9〜12 と同じ。`f57c6aa` + patch + #82 の試験 file 4 件。未 commit）。追記 12 の「未検証: `register_v12_manifest`・`register_v12_secret`、T-15」の続き。

### 実施した事と結果

- `cargo test --no-fail-fast --test register_v12_manifest --test register_v12_secret -- --test-threads=1` を 1 回実行（`/tmp/sb47-po-manifest-secret.log`）。
  - `register_v12_manifest`: 4 通過・2 失敗。失敗は `command_list_and_arguments_match_baseline_t49`（461 行「T-49: 基点の版の一覧の得方が決まっていない」）、`server_process_does_not_load_package_code_t07`（351 行「T-07: 読み込んだ file を調べる方法が無い」）。
  - `register_v12_secret`: 8 通過・2 失敗。失敗は `registration_record_drops_password_t55`（781 行「T-55: 期限を過ぎさせる方法が無い」）、`server_log_has_no_secret_t28_t29_t53_t54`（834 行「server の log を読む手段が無い」）。
  - 4 件とも、試験の側の文で止まっている。compile の error は無い。
- T-15: 名前に `t15` を含む試験は `tests` と `src` に無い。記述は `tests/registration_callback_http.rs` 131 行の注記（「T-15・T-20 の #50 の部分: 正しい state の callback は 1 回だけ受け、再開は 1 つの呼出しだけが得る」）だけ。`repo/cand-47-50` の `register_v12_internal_tests.rs` にも記述は無い。

### まとめ（patch だけの tree、外の試験 5 file + `registration_callback_http`）

- 失敗は 11 件: callback URL の未供給が 5 件（実測で確定。T-44・T-45・T-47・T-23・T-59）、試験の側の手段が未定が 6 件（T-26、T-30 の時間切れ、T-49、T-07、T-55、T-28/29/53/54）。
- `registration_callback_http` は 6 通過（追記 9）。

### 未検証・未確認

- T-15 の全体（#50 の部分より外）を確かめる試験が在るか。
- lib の試験の patch だけの tree での結果（compile できない。追記 9）。
- callback URL を供給した時に 5 件が通るか、短い step timeout を注入した時に T-30 の時間切れが通るか（未実行）。
- この tree で実行していない他の試験 file。

### 変更した file

- この文書（未 commit）。ソースの commit・push は無い。使い捨ての worktree は残してある。

### 残作業・阻害要因（どれも Board の判断待ち。追記 12 と同じ）

- callback URL を `Events` へ供給する箇所、step timeout を試験から短くする入口、T-26 の手段、patch と crate 内試験の修正を持つ branch、PR #135 のコメントへ追記 9〜13 の実測を足すか。

### 再開の手順

1. `check_messages` で Board の返事を読む。
2. 判断が来たら、その箇所だけを `repo/cand-47-50` か指示の branch で実装し、該当の試験を実行する。
3. 使い捨ての worktree を消す時: `git -C repo/cand-47-50 worktree remove --force ../../.scratch/patch-only-f57`。

### T-15 の補足（command で読んだ値をそのまま記録）

- `registration_callback_http.rs` 131 行の注記の下の試験の名前: `valid_callback_is_accepted_once`（空なら読めなかった）。
- `/tmp/sb47-patch-only2.log` でのその試験の行: `test valid_callback_is_accepted_once ... ok`（空なら log に見つからない）。

## 2026-12-31 追記 14: Board `bb-yfuyq9` への対応。3 hunk の commit・push、検証の停止（最新）

対象: 接合候補の branch `fix/47-begin-state-on-join`（worktree `repo/cand-47-50`）と、この文書の branch `feat/47-registration-with-96`（worktree `repo/impl-47`、PR #135 draft）。追記 8〜13 は Board への続報 1〜7 の内容で、この追記でまとめて commit する。

### Board の判断（`bb-yfuyq9`）

- 旧 tree・patch だけの tree での再試験、poll、追加検証は止める。
- T-05・T-06 の 3 hunk を `f57c6aa` 起点の `fix/47-begin-state-on-join` へ製品の最小差分として commit・push する。#50 の元 branch は変えない。
- #82 の古い試験 file は更新しない。最新（`45c8871` 以降）の独立差分を最終統合の時に採る。
- #95 の PR #119 は機能統合枝へ merge・close 済み（`a32aa4e`）、#97 の PR #116 も merge・close 済み（`8286268`）。どちらも Board の伝達で、この session では未確認。
- T-30・T-26 の観測は #82 の既存の内部 `cfg(test)` fixture の対応とし、こちらで新しい公開口・試験口は足さない。
- callback URL の新しい設定の案は撤回済みで、未決として残す。

### 実施した事と確認できた事実

- `fix/47-begin-state-on-join` へ commit `f8799ec46de4a87b2451980fcfbe7e77862fe59e`（親 `f57c6aa`）を作り、push した。remote の head は同じ SHA（`git ls-remote` で確認）。
  - 中身は 2 file・3 hunk（`registration.rs` +6 −5、`registration_events.rs` +7）。staged の patch-id は `.scratch/cand-47-50-begin-state-minimal.patch` と一致（先頭 `47b11e9a7172`）。
  - push の後も `feat/50-registration-events` は `e53cfa5`、`feat/47-registration-with-96` は `5ec2a22` のまま（`git ls-remote`）。
- `f8799ec` と、追記 9〜13 で試験した tree（`.scratch/patch-only-f57`）の `packages/superbash/src` の差: 差の在る file は 0 件（`git diff --name-only`。0 なら、追記 9〜13 の実測は `f8799ec` のソース + #82 の古い試験 file 4 件での結果に当たる）。
- 実測のまとめ（追記 9〜13。`f8799ec` の commit の後に試験は実行していない）: T-05・T-06 は通過。外の試験の失敗は 11 件（callback URL の未供給が 5 件: T-44・T-45・T-47・T-23・T-59。試験の側の手段が未定が 6 件: T-26、T-30 の時間切れ、T-49、T-07、T-55、T-28/29/53/54）。lib の試験は compile できない（`register_v12_internal_tests.rs` 227・238 行の `submit` の引数。`f57c6aa` に元から在る）。

### 未検証・未確認

- `f8799ec` の checkout そのものでの試験の実行（Board の指示で追加の検証は止めた）。
- lib の試験の結果、callback URL を供給した時の 5 件、短い step timeout での T-30、T-15 の全体。
- #82 の最新の独立差分（`45c8871` 以降）、#95・#97 の merge 後の統合枝との組み合わせ。

### 変更した file

- `fix/47-begin-state-on-join`: `packages/superbash/src/mcp/registration.rs`、`packages/superbash/src/mcp/registration_events.rs`（`f8799ec`、push 済み）。
- `feat/47-registration-with-96`: この文書だけ（docs だけの commit。SHA は PR #135 のコメントと Board への最終報告に記す）。
- `repo/cand-47-50` の作業 tree には未 commit の差分が残る（`mod.rs` と `registration.rs` の整形の hunk、`register_v12_internal_tests.rs`、#82 の試験 file 4 件）。`repo/impl-47` の未追跡の試験 file 5 件も残る。

### 残条件

- callback URL を `Events` へ供給する箇所（未決）。
- #82 の最新の独立差分と #95 の独立差分を最終統合で採る事。crate 内試験の `submit` の呼び出しの不整合もそこで解ける見込みだが未確認。
- T-26・T-30 の時間切れは #82 の内部 fixture の対応待ち。

### 再開の手順

1. `check_messages` で Board の指示を読む。
2. 最終統合の指示が来たら、`f8799ec` を起点に指示の差分を採り、該当の試験を実行する。
3. 使い捨ての worktree を消す時: `git -C repo/cand-47-50 worktree remove --force ../../.scratch/patch-only-f57`。

## 2026-12-31 追記 15: `f8799ec` を PR #135 の branch へ local で取り込み（Board `bb-7afdox`・`bb-ya5xq2`。最新）

対象: branch `feat/47-registration-with-96`（worktree `repo/impl-47`）。この追記の前の head は `03a3271`。push していない（origin は `68a99e7`）。

### 実施した事

- `f8799ec` を merge した（merge commit `dab9615`、親 `68a99e7` と `f8799ec`。衝突なし）。3 hunk は patch としては当たらない（PR の branch に `registration_events.rs` が無い）ので merge にした。`f8799ec` の側の 12 commit（#50 の接合 `fa6ce89`・`a3a4f7d` を含む）が branch へ入る。
- `src/mcp/register_v12_internal_tests.rs` を #82 の `d99ffdf` の版へそのまま置き換えた（commit `03a3271`。blob は `d99ffdf` と同一）。merge だけの tree では `submit` の引数の数が合わず lib の試験が compile できない（`E0061` が 3 件、282・293・502 行）ため。
- Board `bb-ya5xq2` に従い、T-23・T-26・T-59 は実行していない。先に出していた合成接合（3 段の merge と 3 件の試験）のコマンドは、worktree を作る前に中止した。

### 確認できた事実

- 使い捨ての worktree `.scratch/join-bb7afdox`（`68a99e7` + `f8799ec` の merge `8702a77` + crate 内試験の置き換え。未 commit）で `cargo test --no-fail-fast --lib -- --skip t23 --skip t26 --skip t59` を 1 回実行: 119 通過・0 失敗・3 除外（log は `/tmp/sb47-join-lib.log`）。
- `repo/impl-47` の `packages/superbash/src` は、その使い捨ての worktree と同一（`diff -rq` で差なし）。
- merge 後の `src` と `68a99e7` の差は `http.rs`・`mod.rs`・`registration.rs`・`registration_events.rs`・`server.rs` と crate 内試験。`registration.rs` 705 行に `issue_state` の呼び出し、`registration_events.rs` 247 行に定義が在る。

### 未検証・未確認

- `repo/impl-47` そのものでの試験の実行（上の結果は `src` が同一の使い捨ての worktree での物）。
- 外の試験（`tests/` の全 file）と、crate 内試験の `t23`・`t26`・`t59` の 3 件。
- `a32aa4e5`（`origin/integration/80-05-oauth`）と `d99ffdf` の全体の merge。衝突の有無は未確認。
- 全件の受入（#82 の最終固定試験）。終了時に行う決まり。

### 変更した file

- commit 済み（local）: merge `dab9615`、`03a3271`（crate 内試験 1 file）、この文書の commit。
- 未追跡のまま: `packages/superbash/tests/` の `credential_manager.rs` と `register_v12_*.rs` 4 件。
- 使い捨ての worktree `.scratch/join-bb7afdox`・`.scratch/patch-only-f57` は残してある。

### 残作業・阻害要因

- push は未実施。lib の試験が compile できない head を挟まないよう、merge と crate 内試験の commit を同時に push する準備にしてある。push の可否は Board へ確認中。
- callback URL を `Events` へ供給する箇所は未決定のまま。推測では入れない。
- 次の作業: #50 PR #126 の実イベント接合を、既存の契約で出来る範囲だけ固定する（state とイベントの相関）。

### 再開の手順

1. `check_messages` で Board の返事を読む。
2. push の指示が来たら `git -C repo/impl-47 push origin feat/47-registration-with-96`。取り込みをやめる時は `git -C repo/impl-47 reset --hard 68a99e7`。
3. #50 の実イベント接合: `repo/impl-50`（head `8b10c13`、PR #126）と `repo/impl-47` の `registration_events.rs`・`http.rs`・`server.rs` の差を読み、契約が決まっている state・相関の部分だけを実装して lib の試験を実行する。

## 2026-12-31 追記 16: 取り込みの push（Board `bb-fcjwrt`。追記 17 が最新）

対象: branch `feat/47-registration-with-96`（worktree `repo/impl-47`、PR #135 draft）。追記 15 の「push は未実施」はこの追記で古い状態になった。

### 実施した事

- Board `bb-fcjwrt`（compile できない head は push しない。候補の SHA を先に共有する）に従い、候補の head `293bf03ff84657f17991138f8f5c95ccb808d737` を Board へ共有してから push した。
- push は fast-forward（`68a99e7..293bf03`、15 commit）。強制 push はしていない。

### 確認できた事実

- push の後、`git ls-remote` の head は `293bf03`、PR #135 の head も `293bf03`（draft、OPEN、mergeable は UNKNOWN）。
- push の前に `repo/impl-47` そのもので `cargo test --no-run --lib` は成功（誤り 0 件、log は `/tmp/sb47-impl47-build.log`）。
- crate 内試験の blob は #82 の未承認版 `d99ffdf8e81d3d056e5db16572f60cc04deaf9f9` の物と同一。
- `68a99e7` との差のうち追跡中の `tests/` は `registration_callback_http.rs` の 1 file（239 行の追加、`f8799ec` の側から来た物）。

### 未検証・未確認

- `repo/impl-47` そのものでの試験の実行（lib の 119 通過・3 除外は、`src` が同一の使い捨ての worktree での結果）。
- 外の試験の全 file、crate 内試験の `t23`・`t26`・`t59`。
- `a32aa4e5` と `d99ffdf` の全体の merge、全件の受入（最終承認版の #82 を使う終了条件は維持）。
- PR #135 の CI の結果と mergeable の確定。

### 変更した file

- この文書（この追記の commit は local だけで、push していない）。ソースの変更は無い。
- 未追跡のまま: `packages/superbash/tests/` の `credential_manager.rs` と `register_v12_*.rs` 4 件。

### 残作業・阻害要因

- #50 PR #126 の実イベント接合を、既存の契約で決まっている範囲だけ固定する。実行済みの API・未合意の設定は追加しない。callback URL を `Events` へ供給する箇所は未決定のまま。
- 使い捨ての worktree `.scratch/join-bb7afdox`・`.scratch/patch-only-f57` は残してある。

### 再開の手順

1. `check_messages` で Board の返事を読む。
2. `git -C repo/impl-47 diff 8b10c13 HEAD -- packages/superbash/src/mcp/registration_events.rs` で #50 との差（20 行）を読み、契約に在る部分だけを扱う。
3. この追記の commit の push は、Board の指示か次の push と一緒に行う。

## 2026-12-31 追記 17: callback の route と登録の記録の `Events` の共有（追記 18 が最新）

対象: branch `feat/47-registration-with-96`（worktree `repo/impl-47`、PR #135 draft）。追記 16 の「残作業」のうち、#50 との接合の読み取りはこの追記で進んだ。

### 実施した事

- #50（local の `8b10c13`）と HEAD の差を読んだ。`registration_events.rs` の #47 の側の追加は `Next::Idle`・`Phase::Idle` と `issue_state`。
- 製品の起動の経路は `main.rs` の `ConnectionServer::new` → `http::serve_connections` の一本で、`main.rs` に `with_events` の呼び出しは無い。
- `serve_connections` は、`bind` と `ConnectionServer::new` がそれぞれ作った `Events::new(None)` を使っていて、callback の route と登録の記録が別の `Events` を見ていた（`8b10c13` も同じ形）。
- `packages/superbash/src/mcp/http.rs` の `serve_connections` で `bind(host, port).await?.with_events(server.events().clone())` を呼ぶ形へ変えた（注釈 1 行と 1 行の置き換え）。API と設定の追加は無い。

### 確認できた事実

- 変更が working tree に在る状態で、`cargo test --no-fail-fast --lib --test registration_callback_http` は lib 122 件通過・0 件失敗・0 件除外、`registration_callback_http` 6 件通過（log は `/tmp/sb47-wire-test3.log`）。
- `cargo fmt --check` の `http.rs` への指摘は 0 件。`src/mcp/mod.rs` 3 行と `src/mcp/registration.rs` 953・1007 行への指摘は、今回触っていない file の物で、直していない。
- 途中、検査のコマンドの誤りで `git stash` が走り、変更が一度 stash へ退避された。stash の中身（`842ebf1` の上、`http.rs` だけ）を確かめてから `git stash pop` で戻した。stash は空。その間の 2 回目の試験結果は変更なしの tree の物で、検証には使っていない。

### 未検証・未確認

- `serve_connections` が同じ `Events` を共有する事を直接確かめる試験は無い（`serve_connections` を呼ぶのは `main.rs` 86 行だけ）。
- callback URL が `Events` へ供給されない今の状態では、この変更の前後で挙動の差は観測していない。
- 追記 16 の未検証の項目（外の試験の全 file、`t23`・`t26`・`t59`、全体の merge、全件の受入、PR #135 の CI）はそのまま。

### 変更した file

- `packages/superbash/src/mcp/http.rs`（未 commit。取り消しは `git -C repo/impl-47 checkout -- packages/superbash/src/mcp/http.rs`）。
- この文書（local の docs commit。push していない）。origin の head は `293bf03` のまま。
- 未追跡のまま: `packages/superbash/tests/` の `credential_manager.rs` と `register_v12_*.rs` 4 件。

### 残作業・阻害要因

- `http.rs` の変更を commit・push するかは Board の判断待ち。
- callback URL を `Events` へ供給する箇所は未決定のまま。
- 使い捨ての worktree `.scratch/join-bb7afdox`・`.scratch/patch-only-f57` は残してある。

### 再開の手順

1. `check_messages` で Board の返事を読む。
2. `git -C repo/impl-47 status --short` と `git -C repo/impl-47 diff -- packages/superbash/src/mcp/http.rs` で、未 commit の変更が残っている事を確かめる。
3. Board が認めたら `http.rs` を commit し、`cargo test --no-run --lib` の成功を確かめてから、候補の SHA を共有して push する。

## 2026-12-31 追記 18: `Events` の共有の commit と push（Board `bb-ha2ts9`。追記 19 が最新）

対象: branch `feat/47-registration-with-96`（worktree `repo/impl-47`、PR #135 draft）。追記 17 の「`http.rs` は未 commit」「Board の判断待ち」はこの追記で古い状態になった。

### 実施した事

- Board `bb-ha2ts9`（この 1 行は #47 の PR #135 の branch へ統合差分として commit、通常の FF push 可。#50 の PR #126 へ重複して変更しない。全件の再実行は不要）を受領した。
- `packages/superbash/src/mcp/http.rs` の `serve_connections` の変更（+2 -1）を `a2ea36af88b703e8511d60d711a99108a3b7433e` として commit した。
- 候補の SHA・diff・実測を Board へ共有してから、fast-forward で push した（`293bf03..a2ea36a`、4 commit: docs 3 件と `http.rs` 1 件）。強制 push はしていない。

### 確認できた事実

- push の後、`git ls-remote` の head は `a2ea36a`、PR #135 の head も `a2ea36a`（draft、OPEN、mergeable は UNKNOWN）。
- `a2ea36a` で `cargo test --no-run --lib` は成功（rc=0、log は `/tmp/sb47-wire-norun.log`）。
- commit の前、同じ内容の working tree で lib 122 件通過・0 件失敗、`registration_callback_http` 6 件通過（追記 17 の実測）。

### 未検証・未確認

- `ConnectionServer` の `events()` を `with_events` へ渡して同じ `Events` の受入を直接確かめる既存の試験は無い（`tests/registration_callback_http.rs` は別に作った `Events` を渡す形）。新しい試験は足していない。
- `a2ea36a` そのものでの試験の実行（compile だけ確認）。
- 追記 16 の未検証の項目（外の試験の全 file、`t23`・`t26`・`t59`、全体の merge、全件の受入、PR #135 の CI と mergeable）はそのまま。

### 変更した file

- `packages/superbash/src/mcp/http.rs`（`a2ea36a`、push 済み）。
- この文書（この追記の commit は local だけで、push していない）。
- 未追跡のまま: `packages/superbash/tests/` の `credential_manager.rs` と `register_v12_*.rs` 4 件。

### 残作業・阻害要因

- callback URL を `Events` へ供給する箇所は未決定のまま（新しい I/F・設定は推測で足さない）。
- 最終承認版の #82 を使う全件の受入は未実施。
- 使い捨ての worktree `.scratch/join-bb7afdox`・`.scratch/patch-only-f57` は残してある。

### 再開の手順

1. `check_messages` で Board の返事を読む。
2. `git -C repo/impl-47 status --short` と `git -C repo/impl-47 log --oneline origin/feat/47-registration-with-96..HEAD` で、local だけの docs commit を確かめる。
3. この追記の commit の push は、Board の指示か次の push と一緒に行う。

## 2026-12-31 追記 19: Board `bb-346pam` による停止（古い状態。追記 20 が最新）

対象: branch `feat/47-registration-with-96`（worktree `repo/impl-47`、PR #135 draft）。追記 18 の「次の指示を待つ」はこの追記で古い状態になった。

### 実施した事

- Board `bb-346pam` を受領した。内容: `a2ea36a` の push と既存のイベント接合は確認済み。統合受入は、#82 の試験の最終版・#96 の候補・callback 供給の仕様が確定した後に行う。今は独立作業を増やさず、未追跡の試験と local の docs を保全し、固定 SHA・未達・作業域を報告して終える。候補へ新しい設定を足さない。branch・成果物の削除と再試行は禁止。
- この追記のほかに、file の変更・試験の実行・push はしていない。

### 確認できた事実（固定 SHA）

- origin と PR #135 の head: `a2ea36af88b703e8511d60d711a99108a3b7433e`（追記 18 の時点の実測。draft、OPEN、mergeable は UNKNOWN）。
- local の head は、この追記の docs commit（その 1 つ前は追記 18 の `a6f5378`）。origin より先の commit は docs だけ。

### 未達・未検証

- 最終承認版の #82 を使う統合受入（全件）。
- callback URL を `Events` へ供給する箇所（仕様が未確定。新しい I/F・設定は足していない）。
- 同じ `Events` の受入を直接確かめる試験（既存に無く、足していない）。
- `a2ea36a` そのものでの試験の実行（compile だけ確認）。外の試験の全 file、`t23`・`t26`・`t59`、`a32aa4e5` と `d99ffdf` の全体の merge、PR #135 の CI と mergeable。

### 保全している物（消さない）

- 未追跡の試験 file: `packages/superbash/tests/` の `credential_manager.rs`、`register_v12_input.rs`、`register_v12_manifest.rs`、`register_v12_secret.rs`、`register_v12_state.rs`。
- local だけの docs commit（追記 18・19）。push していない。
- 使い捨ての worktree `.scratch/join-bb7afdox`・`.scratch/patch-only-f57`。

### 再開の手順

1. #82 の試験の最終版・#96 の候補・callback 供給の仕様が確定した事を Board か Sam の指示で確かめる。
2. `git -C repo/impl-47 status --short` と `git -C repo/impl-47 log --oneline origin/feat/47-registration-with-96..HEAD` で、未追跡の 5 file と local の docs commit が残っている事を確かめる。
3. 確定した版を取り込み、`cargo test --no-run --lib` の成功を確かめてから統合受入を実行する。local の docs commit はその時の push と一緒に出す。

## 2026-12-31 追記 20: Board `bb-z6tojx` による #47 の既存修正（最新）

対象: branch `feat/47-registration-with-96`（worktree `repo/impl-47`、PR #135 draft、base `integration/80-02-registration`）。追記 19 の「停止」はこの追記で古い状態になった。

### 実施した事

- Board `bb-z6tojx`（Sam 由来）を受領し、受領・着手を返信した。session 名は `SB-47-registration-state`。
- `origin/integration/80-02-registration`（head `2a358fa`、#82 の承認済み試験の PR #124 を含む）を merge した。merge commit は `7240877`。
- 修正 commit `a96c13eacbb49e65206fc60063b38808d8cff894`:
  - `input_required` の結果が `uri` を返す。
  - その `uri` の `resources/read` が追加入力のフォーム HTML（`form[data-submit]`・`select`・`multiple`・`option`）を返す。
  - 変更 file: `packages/superbash/src/mcp/apps.rs`、`src/mcp/registration.rs`、`src/mcp/server.rs`、新規の実装側試験 `tests/register_step_screen.rs`（4 file、+458 / -3）。
- 今回の編集由来の fmt 差分（`apps.rs`、`register_step_screen.rs`）だけ `rustfmt --edition 2024` で整形した。
- callback 供給・対象キーの未決部分には触れていない。新しい I/F・設定は足していない。Actions・実秘密・実認可は使っていない。旧 #45 は変更していない。

### 確認できた事実

- 承認済み試験の dir（`packages/superbash/tests`）を `2a358fa` と比べると、変更・削除は 0 件、追加は 2 file。`register_step_screen.rs` は今回の新規。`registration_callback_http.rs` は PR の head `a2ea36a` に元から在る #50 の file（commit `40ca7f8`、blob `bae7c69`）で、今回は変えていない。独立試験は無改変。
- `cargo test --no-fail-fast`（`a96c13e`、worktree に未追跡の `credential_manager.rs` を含む状態）: 結果行 37、合格 293、失敗 5、ignored 0。
  - `register_step_screen` 1/1、`apps` 2/2、lib 123/123、`register_v12_manifest` 6/6、`register_v12_secret` 9/9、`credential_manager` 16/16（未追跡の local file）。
  - 失敗 5 件: `register_v12_input` の T-44・T-45・T-47（4 合格 / 3 失敗）、`register_v12_state` の T-23・T-59（5 合格 / 2 失敗）。全て `waiting` を期待する所で `status: failed / code: registration_failed` になる。Issue が既知の未達とする顔ぶれと同じ。原因は callback URL の供給が未確定な事と判断した（判断であり、原因を切り分ける試験はしていない）。
- #98 の合成 I/F（worktree `repo/test-98`、head `f4f704e`）の `helpers/synthetic-host.mjs` の `screenHtml` が作る `<form>` と `<h1>` は、`register_step_screen` が `resources/read` で得た HTML（`target/tmp/register-step-screen.html`）と文字列で一致した。
- `cargo clippy --all-targets`: error 無し、warning だけ。`cargo fmt --check`: `src/mcp/mod.rs` 1 か所と `src/mcp/registration.rs` 2 か所の差分が残る（今回の編集より前から在る差分と見て触っていない）。
- push 前の origin と PR #135 の head は `a2ea36a`。PR #135 は OPEN・draft・MERGEABLE、本文に `Closes #47`。

### 未達・未検証

- T-23・T-59・T-44・T-45・T-47（callback URL を `Events` へ供給する箇所と対象キーの仕様が未確定）。
- 実 Host との結合（#80 統合側の担当）。#98 の `register-ui` 試験そのものの実行はしていない（`screenHtml` との文字列照合だけ）。
- PR #135 の CI（Actions は使っていない）。PR は draft のまま。
- 残っている fmt 差分 3 か所と clippy の warning。

### 保全している物（消さない）

- 未追跡の `packages/superbash/tests/credential_manager.rs`（worktree に残置）。
- merge の前に未追跡だった `register_v12_input.rs`・`register_v12_manifest.rs`・`register_v12_secret.rs`・`register_v12_state.rs` の写し: 作業 dir 直下の `.scratch/impl-47-untracked-tests-pre-2a358fa/`。
- 使い捨ての worktree `.scratch/join-bb7afdox`・`.scratch/patch-only-f57`。

### 再開の手順

1. `git -C repo/impl-47 status -sb` と `git ls-remote origin refs/heads/feat/47-registration-with-96` で、local と origin の head が同じ事を確かめる。
2. callback 供給・対象キーの仕様が Board か Sam の指示で確定したら、既存の責務内で実装し、`cargo test --test register_v12_input --test register_v12_state` で 5 件を確かめる。
3. 統合受入と実 Host 結合は #80 統合側の指示に従う。PR #135 の draft 解除は Board の判断を待つ。

### push の結果（追記 20 の続き。2026-12-31）

- 追記 20 の docs commit `9e6b92f4f7c840f68da50d85fba77573cc4e9e4b` までを、force なしの fast-forward（`a2ea36a..9e6b92f`）で origin の `feat/47-registration-with-96` へ push した。`git ls-remote` と PR #135 の `headRefOid` が `9e6b92f` で一致する事を確かめた。上の「push 前の origin と PR #135 の head は `a2ea36a`」は push 前の古い状態。
- この節の docs commit は `9e6b92f` の次の commit で、同じ branch へ push する（自分自身の SHA はここに書けない。再開手順 1 の照合で確かめる）。
- push 直後の PR #135 は OPEN・draft、base `integration/80-02-registration`、mergeable は UNKNOWN だった（push 前は MERGEABLE）。CI は見ていない。
- Board `bb-z6tojx` へ終了報告（修正・固定 SHA・試験件数・Closes #47・残件）を返信し、session の summary を更新した。draft 解除と callback 仕様の確定は Board の指示待ち。

### PR #135 の本文の更新（追記 20 の続き 2。2026-12-31）

- 上の「push の結果」の節の docs commit は `c48cc84f26504a9f41ad72201fb6f95b9d5bd152`。push 後の origin と PR #135 の head がこの SHA で一致する事を確かめた。Board へは head の SHA の訂正（`9e6b92f` → `c48cc84`）を返信した。
- その後の読み取りで、PR #135 は OPEN・draft、mergeable は MERGEABLE、mergeStateStatus は CLEAN、checks は 0 件、closingIssuesReferences は [47] だった。
- PR #135 の本文の末尾に「追記: 追加入力の画面の修正（Board `bb-z6tojx`、`a96c13e`）」の節を足した（修正の内容、実測の件数、未達）。既存の本文は変えていない。読み戻しで `a96c13e` の記載を確かめた。
- この節の docs commit は `c48cc84` の次の commit（自分自身の SHA はここに書けない。再開手順 1 の照合で確かめる）。code と試験 file の変更は無い。
- Board からの新しい返信は、この時点では無い。

## 2026-12-31 追記 21: Board `bb-4d5f1c` による `Record.secrets` の破棄の直接証跡（旧。最新は追記 22）

- 指示: callback の 5 Red は再実行しない（#50 で供給元を整理中）。`Record.secrets` の失敗・取消・期限・完了時の破棄の直接証跡を出す。既存試験に無ければ実装側 test を 1 本だけ足し、その test だけ 1 回実行する。fmt 差分 3 か所は整形する。draft 解除と merge はしない。
- 確認した事実: 直接確かめる既存試験は無かった。`src/mcp/register_v12_internal_tests.rs` の T-55 の注記に「`Record.secrets` は crate 内試験からも読めないので確かめていない」と在り、`src` の中で `secrets` を含む行は `registration.rs` の製品側とこの注記だけだった。
- 追加: `src/mcp/registration.rs` の `mod tests` に `terminal_states_discard_record_secrets` を 1 本足した。`#[cfg(test)]` の中だけで、公開 I/F・設定は足していない。承認済み #82 の試験 file は変えていない。
  - `Registry::create` で作った記録の `secrets` へ合成の値を直接 1 件入れ（`resume_input` 経由では無い）、次の後に `secrets` と `input` が空で状態が終端である事を assert する: `terminate(Failed, registration_failed)`、`end_for(EventError::Cancelled)`、`end_for(EventError::Expired)`、`touch(expires_at)`、`terminate(Completed, None)`。
  - `Registry` 越しの期限（`advance(60s)` の後の `view` が `Expired`）でも、map の中の記録の `secrets` が空である事を assert する。
  - `Registry::cancel`・`finish_store`・`poll`・`resume_input` の各経路そのものは、この test では通していない。grep で見た範囲では、`registration.rs` の `.status = ` の代入は `terminate` の中の 1 か所の他は `Waiting`・`InputRequired` への代入だけで、これらの経路は `terminate` か `end_for` を呼んでいる。
- 実測の経緯: 1 回目は `--exact` に module の経路を欠いた名前を渡した為、0 件実行・124 件除外で、test は走っていない。`--list` で完全名を確かめた後に 1 回実行し、1 合格・0 失敗（完全名は下の行）。他の試験は再実行していない（全件の最後の実測は追記 20 の `a96c13e`）。
- 整形: `cargo fmt` で `src/mcp/mod.rs` 1 か所と `src/mcp/registration.rs` 2 か所を整形した。その後の `cargo fmt --check` は差分 0 件。変わった file はこの 2 つだけ。
- 未実施: draft 解除・merge。callback の 5 Red（T-23・T-59・T-44・T-45・T-47）の再実行と修正。実 Host との結合。CI。
- 再開手順: 1) `git ls-remote origin refs/heads/feat/47-registration-with-96` と local の head を照合する。2) Board の次の指示（callback 仕様の確定、draft 解除）を待つ。
- 実行した command: `cargo test --lib mcp::registration::tests::terminal_states_discard_record_secrets -- --exact`。
- code の commit: `6e9ba65c45e5d9a4812132bec56f46b8baa628e3`（test 1 本と整形）。この節の docs commit はその次の commit。
- clippy（`--all-targets`、1 回）: `registration.rs` を指す位置は「」。

## 2026-12-31 追記 22: Board `bb-yoz93i` による ADR 0001 の登録側の対応（最新。未 compile・未結合）

- 対象: worktree `repo/impl-47-adr`、枝 `feat/47-adr-0001-registration`（基点 `17c83707`）。旧 PR #135 の worktree `repo/impl-47`（枝 `feat/47-registration-with-96`、head `17c83707`、未 commit の docs 追記と untracked の `packages/superbash/tests/credential_manager.rs`）は触っていない。
- 指示の要点: caller の header 無し／不正を `scope_unbound`／`scope_invalid` へ戻し session fallback を廃止。`store` は接続元と top-level の command 名を `put(scope, command_name, credentials)` へ渡し、`completed.target` を保存キーに使わない。初期 `input.target` 比較は増設しない。未 compile の時は差分証跡と原因を明示し、#96 候補の提供後に結合する。
- code の commit: `a868af01bc2fa0bd2dfdee3cb4889e12ef3789d9`（local のみ。push していない）。変更は 3 file（+59 / -17）。
  - `src/mcp/server.rs`: `caller` は header 無しで `scope_unbound` を返す（MCP セッションへ落とさない）。owner は従来どおり MCP セッション（無ければ scope）。`store` は `project:` の scope だけを受け、`put(&scope, &job.top_command, credentials)` を呼ぶ。`session:` の scope と `DEFAULT_TARGET_KEY`／`completed.target` の保存キーは `store` から除いた。header 無しの `register_submit` は `submit_unbound` へ回し、credentialRef を宣言しない画面の従来の送信だけを通す（登録処理は `scope_unbound`）。
  - `src/mcp/apps.rs`: `Submission.top_command`（URI の名前の先頭の語）を追加。
  - `src/mcp/registration.rs`: `top_command` を `NewRegistration`・`Record`・`StoreJob` に通した。相関（owner／state／registrationId／stepId）と秘密破棄の処理は変えていない。
- 確認できた事実:
  - `cargo fmt --check` は差分 0 件、`git diff --check` は exit 0。
  - 基点単体の `cargo check --all-targets` は失敗。error は 1 件で `server.rs:356` の E0061（`put` は 4 引数、渡しているのは 3 引数）。原因は、この枝の `src/credential.rs` が旧 I/F（`put(scope, credential_ref, target_key, credentials)`）のままである事。
  - #96 候補の新 I/F（`put(scope, command_name, credentials)`／`get(scope, command_name)`、`ScopeId` は `Project` だけ）は、worktree `repo/impl-96-adr`（枝 `candidate/96-adr-0001-command-key`、head `e7f7c5d9`）の未 commit 差分（`config.rs`・`credential.rs`・`mcp/apps.rs`・`mcp/server.rs`）にしか無く、固定 SHA が無い。この時の `git diff` の sha256 の先頭は `a4e2a65d69ad6165`。
  - 候補の枝と基点の merge-base は `0a170c1f`。候補の枝には `registration.rs`・`registration_events.rs`・`register_v12_internal_tests.rs` が無い（基点から見て 64 commit 分の差）。
- 残している物（この枝では変えていない）:
  - `store` の先頭の「仮」の `input.target` と `completed.target` の比較（既存。増設も削除もしていない。扱いは Board の判断待ち）。
  - 実行側の `get(&scope, &b.credential_ref, &target_key)`（`server.rs` 471 行付近）と `credential_scope` の `Scope::Session`（634 行付近）。#96 担当の範囲。
  - 試験 file・fixture は変えていない。
- 未実施・未検証: compile の成功、全ての試験の実行（`store` の変更後は 1 件も実行していない）、#96 候補との結合、clippy、push、PR、CI。
- 見込み（未確認）: #96 候補の `credential.rs` に `put_calls` が無い為、`register_v12_internal_tests.rs` の `Env::put_calls` は結合の時にそのままでは compile できない可能性が在る。旧保存先（credentialRef＋target）を見る既存試験の期待は、結合後に実測して Board へ報告する（無断で変えない）。
- 再開手順: 1) `git -C repo/impl-47-adr rev-parse HEAD` を照合する。2) #96 担当が候補を commit して SHA を出すのを待つ。3) scratch の worktree で候補の SHA と `a868af0` を結合し、`cargo check --all-targets` → 登録の試験の順に実測する。4) 結果と固定 SHA を Board へ報告する。
- この節の docs commit は `a868af0` の次の commit（自分自身の SHA はここに書けない）。

## 2026-12-31 追記 23: Board `bb-pqrgxm` による #47 最終合成（最新。追記 22 は旧）

追記 22 の「未 compile・未結合」は古い状態。この追記が最新。

- 枝: `feat/47-registration-final`（新規）。worktree: `repo/impl-47-final`。基点は既存候補 `candidate/47-96-adr-0001-join` の head `1a24d0fea832bbbfe10c78a2223ea8f2a2291a51`（既存の枝は動かしていない）。

### 実施した事

- 合成 1: #96 最終製品（PR #152、`de827c5c2ede8201d8f763ad3068134c00b5e929`、相対 root の拒否の修正を含む）を merge。衝突なしの自動 merge（`credential.rs`・`exec.rs` は auto-merge）。merge commit `a268649d7c84977746ebb4901bb4c8e2ef851e18`（親 `1a24d0f`・`de827c5`）。
  - 候補は `0c3c861` を既に含む。入ったのは `0c3c861..de827c5` の分だけ（重複取込なし）。
- 合成 2: #82 承認済み試験（PR #157 merge `1a137c05efd5ff8a8d9955fcd42a4f3c58da044c`、test `098afb9`）を merge。衝突なしの自動 merge。merge commit `193380b8cd9c6713b89963e795b469bf7869bf51`（親 `a268649`・`1a137c05`）。
  - 候補は `2a358fa` を既に含む。入ったのは `098afb9` と `27814db`（docs）だけ（重複取込なし）。
- 手での衝突解消は無い。試験コードは手で変えていない。
- push・PR は、この追記の commit の後に行う。PR 番号と push 後の head は、作業 dir 直下の `handoff-47-adr-join-note.md` と PR 本文に記録する（この文書には未記載）。

### 確認できた事実（合成固定 SHA `193380b`）

- merge の前の `ls-remote`: 候補 `1a24d0f`、`feat/96-adr-0001-credential-manager` `de827c5`、`integration/80-02-registration` `1a137c05`、`test/82-registration-adr-same-top` `27814db`（`1a137c05` の第 2 親）。
- #82 の試験 file（`src/mcp/register_v12_internal_tests.rs`、`tests/register_v12_{input,manifest,secret,state}.rs`、`tests/fixtures`）は `1a137c05` と同一（`git diff --quiet`）。
- `tests/` 全体の `1a137c05` との差は、#47・#96 側の 3 file の追加だけ（`credential_manager.rs`・`register_step_screen.rs`・`registration_callback_http.rs`）。
- `cargo check --lib --bins`: exit 0（#82 の merge を commit する前の、同じ内容の tree で 1 回）。
- 試験（`193380b`、clean な tree で 1 回だけ）: `cargo test --no-fail-fast --lib --test register_v12_input --test register_v12_manifest --test register_v12_secret --test register_v12_state`、exit 101。
  - lib: 127 passed / 0 failed。
  - `register_v12_manifest`: 6 / 0。`register_v12_secret`: 9 / 0。
  - `register_v12_input`: 4 passed / 3 failed（T-44・T-45・T-47）。
  - `register_v12_state`: 5 passed / 2 failed（T-23・T-59）。
  - log: 作業 dir 直下の `handoff-47-final-test.log`（commit しない）。
- 失敗の 5 本は全て、`waiting` を期待する所で `failed`／`registration_failed`。両方の試験 file の注記（callback URL を供給する入口が未定義。入口が決まるまで Red のまま）と同じ止まり方。
- 製品側の `Events::new` は 3 か所とも `None`（`registration.rs:668`・`server.rs:1052`・`http.rs:250`）。

### 未達・未検証

- callback の外の 5 Red（T-23・T-44・T-45・T-47・T-59）は残したまま。#144 の URL 供給が未合意の為、新しい構造・設定は足していない。
- 5 本が `NoCallbackUrl` の経路で止まる事は、個別には追っていない（止まり方と注記の一致、`Events::new(None)` の確認まで）。
- 実行していない物: 上の 5 target 以外の試験 target（`credential_manager`・`register_step_screen`・`registration_callback_http`・`gitea_scope_e2e`・`exec_project_env`・`sandbox_credential_scope` など）、`cargo check --all-targets`、rustfmt、clippy。
- この追記の commit の後の再 check・再試験はしていない（文書だけの commit）。
- merge・Issue の Close・Actions・実秘密・本番は無し。#137・#112 の試験には触れていない。

### 保全している物（消さない）

- `candidate/47-96-adr-0001-join` `1a24d0f`（worktree `.scratch/t47-adr-join`）、`feat/47-adr-0001-registration` `8665150`、`feat/47-registration-with-96` `17c8370`（PR #135）、`feat/96-adr-0001-credential-manager` `de827c5`（PR #152）。

### 再開の手順

1. `repo/impl-47-final`（枝 `feat/47-registration-final`）で続ける。
2. callback URL の供給（#144）が合意されたら、その実装の後に上の試験コマンドを 1 回実行し、5 Red の変化を記録する。それまで製品も試験も変えない。
3. merge・Close は Board／Sam の指示が在るまで行わない。
