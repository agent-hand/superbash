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

## 根拠調査の追記（2026-12-31、Board `bb-3okazw`、送り主 sam-http、session `SB-144-callback-evidence`。調査の記録としてはこの節が最新。上の「停止の指示」は有効なまま）

- 指示: #144 の仕様調査だけ。GitHub App と Gitea の callback URL の条件、LAN の IP・port の登録可否、WebView から直接戻る経路、Device Flow の版と org・repo の選択、#45/#46 との比較、推奨を 1 つ。config の追加・app の作成・認可・秘密の表示・実装・PR・push は禁止。
- 実施: 読取りだけ。GitHub の資料（`github/docs` の `main` の Markdown 6 本と reusable 3 本）、Gitea の `v1.23.0`〜`v29.0.0` の source、`repo/impl-45`（`0a0a151`）、`repo/impl-46`（`ee6d8ca`）、`origin/feat/50-registration-events`（`e53cfa5`）の `http.rs`、#89 の 244 行を読んだ。
- 成果物: 作業ディレクトリ直下の `.report-144-callback-evidence.md`（repo の外。根拠 URL・該当コード・実測していない事・比較と推奨）。
- 確認できた事: GitHub の `redirect_uri` は登録値と完全一致（wildcard matching が有効なら host・port 一致と下位の path）。Gitea の照合は小文字化と末尾の `/` の除去の後の完全一致で、`v1.23.0` の登録の検査は http/https と port だけを見る。Gitea の Device Flow の識別子は `v29.0.0` で初めて `models/auth/oauth2.go` に在る。#45/#46 の照合は文字列の一致。
- 推奨（未承認の案）: 現行の callback 型のまま、`http://<本体の LAN の IP>:<port>/credential/callback` を provider に登録し、同じ値を #144 の案 A で本体へ渡す。Device Flow へは替えない。
- 変更ファイル: この引継ぎ文書への追記と、repo の外の報告書だけ。仕様書 `docs/specs/callback-url-supply.md` は変えていない。commit・push はしていない（この追記は未 commit）。
- 試験・検証: 実施していない（調査だけ）。
- 未実測: GitHub の画面が http の LAN の address を受け付けるか。対象の Gitea の host と版。既存の App の登録値。Gitea `v29.0.0` の `DetectInvalidOAuth2ApplicationRedirectURI` の本体。実 Bantou Host の WebView から本体の LAN の address への到達。`/credential/callback` が Host・Origin の確かめに入るか。Device Flow の scope と setup の戻り。http の平文の受容。
- 再開の手順: Sam・Board の判断を待つ。推奨が採られたら、仕様書の 2.3 と 6 章（U-2・U-6）へ報告書の G1〜G9・T1〜T5 を根拠として入れ、未実測の 1・4・5・6 を実証の条件に足す。push と PR #146 の merge は指示が出るまでしない。

## 独立確認の追記（2026-12-31、Board `bb-idce3p`、送り主 sam-http、session `SB-144-callback-evidence-review`。調査の記録としてはこの節が最新。上の「停止の指示」は有効なまま）

- 指示: #144 T1 の未確認点だけを読取りで独立に確認する。登録・設定変更・secret/token の読取り・実認可・公開 URL の新設・ネットワーク変更・PR・push・製品変更・Actions・重い試験は禁止。PR #146 を書き直さない。
- 成果物: 作業ディレクトリ直下の `.report-144-callback-evidence-review.md`（repo の外。実測・読解・未実証の区分と行番号）。
- 実測した事: PR #146 は OPEN で head は `59be7ad`（handoff の 2 行だけの commit）。`feat/50` の `http.rs`（`e53cfa5` と同じ）は、`bind` が `Events::new(None)`（250 行）、route は `ENDPOINT` と `GET /credential/callback`（291〜298 行）、共通の layer は peer の範囲と `repo` の検査だけ（299〜311 行）。Bantou（`unagents/bantou` の `main` `4580997`、PR #212 `6c1e280`）の `src-tauri` に `on_navigation`・`on_new_window`・callback の受け口は無く、link は `plugin:shell|open` で既定の browser に開く。`gitea.grrow.app` は認証無しの GET が全部 Cloudflare Access の login へ 302。Gitea `v1.23.0`・`v29.0.0` の登録の検査は http/https と port だけ（`DetectInvalidOAuth2ApplicationRedirectURI` は `IsValidURL` か custom scheme）。`gh` では既存の GitHub App の設定を読めない（401・403）。
- 読解に留まる事: callback の route は Host・Origin の確かめの外。CIDR で無い `--host` は接続元を絞らない。provider からの redirect を出すのは Bantou desktop の機械の既定の browser。本体から Gitea への token の交換は Cloudflare Access に止められる見込み。
- 未実証: `gitea.grrow.app` の実版。実 instance・GitHub の画面での LAN の http の URL の登録。既存の App の設定。既定の browser から本体の LAN の address への到達。Access の policy。詳しくは報告書の 6 章。
- 変更ファイル: この引継ぎ文書への追記（未 commit）と、repo の外の報告書だけ。仕様書・製品 code は変えていない。commit・push・PR の操作はしていない。
- 試験・検証: 試験は実行していない。読取りの command（`git`・`grep`・`curl` の GET・`gh api` の GET）だけ。
- 再開の手順: Sam・Board の判断を待つ。版の確認が要る時は、Cloudflare Access を通れる人が `https://gitea.grrow.app/api/v1/version` を読む。仕様書へ入れる時は、2.4 に報告書の H1〜H8、2.1 に S6〜S9、2.3 に T8〜T12 を根拠として足し、「認可用 WebView」と既定の browser の食い違いを 6 章の未確定に足す。

## 実現経路の整理の追記（2026-12-31、Board `bb-ngo0zy`、送り主 sam-http、session `SB-144-callback-url-contract`。記録としてはこの節が最新。上の「停止の指示」は有効なまま）

- 指示: #144 の仕様未確定の残件だけ。正式起動の `Events(None)` を解消する実現経路の具体案を、外部公開と事前の App 登録を前提にせずに 1 枚へ整理する。未合意の公開 I/F・環境変数・新しい global endpoint・外部 browser を決めない。旧 PR #146 の契約をそのまま流用しない。docs-only の local 差分。実認可・設定変更・実 App 登録・秘密・実 API・製品と test の変更・push・merge・Actions は禁止。
- 実施: 読取りだけ。`.scratch/sb50-cb-harness` の `registration_events.rs`・`registration.rs`・`server.rs`・`http.rs`・`main.rs` の該当行、#88 の 6.10.12、`github/docs` の `registering-a-github-app-from-a-manifest.md`（`curl` の GET と grep。本文の全部は読んでいない）、前の 2 つの報告書。Bantou の source はこの session では読み直していない。
- 成果物: `docs/specs/callback-url-realization-paths.md`（新規。未 commit。案で、未合意）。
- 書いた事: 現行の確定・供給・受領・相関の型とメソッドと path。Host から本体への callback の既存の経路は読んだ範囲に無い事（#183 の未実装として分けた）。GitHub は Manifest flow で `context.callbackUrl` を manifest に書く案。Gitea は #149 まで保留。npm は poll で分離。経路の候補 R1〜R3 と最小案（相関は変えず、製品の差分は `Events::new(Some(url))` を `ConnectionServer::with_events` へ渡す 1 点。値の供給口は決めていない）。
- 変更ファイル: 上の新規 file と、この引継ぎ文書への追記だけ。どちらも未 commit。`callback-url-supply.md`・製品 code・試験は変えていない。commit・push・PR の操作はしていない。
- 試験・検証: 実行していない。文書の内容に、別の者による確認は付いていない。
- 未検証: 新規 file の 7 章の 1〜9（manifest の URL の制約、form の POST を出す経路、conversions の応答と秘密の置き場、install・認可の戻りの接合、Gitea の #149、#183 の WebView、遠隔の到達、harness の worktree の commit）。
- 残作業・阻害要因: 値の供給口と、redirect を誰が出すか（R1 か R2 か）は Sam の判断待ち。
- 再開の手順: `git -C repo/spec-144 status --short` で未 commit の 2 file を確かめる。Sam・Board の判断が出たら、新規 file の 4・5 章を決定に置き換え、7 章の 1〜4 を読取りで埋める。commit・push・PR #146 の扱いは指示が出るまでしない。
- 補足（同じ session、終了報告の後の裏取り。読取りだけ）: `.scratch/sb50-cb-harness` の HEAD は `cd593a0`（試験専用の別 package を足した commit。commit の文は製品の source を無変更と書く）で、未 commit の変更は無い。新規 file の 1 章の行番号（`main.rs` 84・86、`server.rs` 1047〜1054、`http.rs` 394、`registration.rs` 527〜539・708〜722、`server.rs` 1060 の `ConnectionServer::with_events`）は `sed`・`grep` の出力と一致した。新規 file の前書きと 7 章の 8 をこの事実に直した。上の「未検証」のうち「harness の worktree の commit」は解消、`develop`・PR #126 の head との差は未検証のまま。

## 1 案への絞り込みの追記（2026-12-31、Board `bb-q0r5mf`、送り主 sam-http、session `SB-144-callback-supply-spec`。記録としてはこの節が最新）

- 対象: worktree `repo/spec-144-r2`、branch `docs/144-callback-supply-spec-r2`（起点 `e343dc3`。local だけ。push していない）。旧担当の `repo/spec-144` には書いていない。PR #146（OPEN、head `59be7ad`）には触れていない。
- 保全: `repo/spec-144` の未 commit の変更（この文書への 36 行の追記と、未追跡の `docs/specs/callback-url-realization-paths.md`）を、作業ディレクトリ直下の `.scratch/144-preserve-bbq0r5mf/` へ写した（`a11-uncommitted.diff` の shasum `6c38088a…`、新規 file `3fec1ca8…`、`HEAD.txt`）。同じ内容をこの worktree へ再現し、shasum の一致を見た。
- 実施: 読取りだけ。Issue #144・#149・#95・#47 の本文、PR #146 の仕様書、前の 2 つの報告書、`github/docs` の Manifest flow の資料の 36〜90・156〜195 行。Host の側（`unagents/bantou` の `main` `4580997`、PR #212 `6c1e280`、Issue #183）は読取りだけの子 1 件に分担し、親は行を読み直していない。
- 変更ファイル: `docs/specs/callback-url-realization-paths.md`（前書きの注記 1 段と 8〜11 章の追加。1〜7 章の本文は変えていない）、この引継ぎ文書。製品・試験・設定・`callback-url-supply.md` は変えていない。
- 書いた事: Host に認可用 WebView・navigation の横取り・接続先への GET の既存の I/F は無い（8 章）。提案は R2 の 1 案（9 章）。最小の必要変更 M-1〜M-3（10 章）。Sam の判断が要る D-1〜D-4（11 章）。
- 結論: 現状の code と I/F だけでは `Events(None)` は解消できない。`url` の値の供給（D-1）は決めていない。
- 試験・検証: 試験は実行していない（既知の Red の再実行は不要の指示）。文書の 8 章は子の報告で、親と別の者による 2 度目の確認は付いていない。
- 未実証: GitHub が manifest の URL に http・公開の DNS に無い host を受理するか。Center から本体の `/credential/callback` への GET の到達（読解だけ）。Gitea の事前登録無しの経路（#149）。子が読んでいない範囲（仕様書の 8 章の末尾に列挙）。
- 残作業・阻害要因: T2/E2 は D-1 が未決のため未達。T3/E3（Sam のレビュー）は未実施。PR は出していない（push 禁止）。
- 再開の手順: `git -C repo/spec-144-r2 log --oneline -3` と `git status --short` で状態を確かめる。Sam・Board の D-1〜D-4 の判断を受けたら、9〜11 章を決定に置き換え、#183 へ M-2・M-3 を伝える。push・PR・PR #146 の扱いは指示が出るまでしない。

### 追補（同じ session。親の読み直しと D-2 の更新。この段が最新）

- 実施: 読取りだけ。local の `repo/impl-47`（`17c8370`）の `main.rs`・`mcp/server.rs`・`mcp/registration.rs`・`mcp/http.rs` の該当行と、`gh api` で `unagents/bantou` の `main` `4580997`・PR #212 `6c1e280` の `src-tauri/src` の直下・`platform.ts`・`mcp-app-host.ts`・`mcp-apps.ts` を grep した。
- 確認できた事実: 登録の結果（`View`）は `callbackUrl` と state を Host へ出さず、URL は `action.url` だけ（仕様書 12 章の P-3）。Host の側は、親が見た範囲で 8 章と矛盾しない（P-7〜P-11）。
- 変更ファイル: `docs/specs/callback-url-realization-paths.md`（11 章の D-2 の行の書換えと 12 章の追加）、この文書。
- 結論の更新: R2 は M-1〜M-3 に加えて D-2 の決定が要る。D-1 と D-2 は決めていない。T2/E2 は未達のまま、T3/E3 は未実施のまま。
- 未実施: 試験、要求の送信による到達の確認、Host の `src-tauri/src` の下の dir と他の package の読取り、push・PR。
- 再開の手順は上の節と同じ。判断を受ける項目は D-1〜D-4。

### 追補 2（2026-12-31、Board `bb-0i4i6w`、送り主 sam-http。同じ session・同じ worktree。この段が最新）

- 指示: D-1 を未解決のまま返さず、配備・global URL の設定が要らない論理 loopback callback URI を候補として比べる。D-2 は既存の欄の有無を実コードで確かめ、必要なら Host 向けの最小の I/F 案だけを書く。docs に 1 枚。実認可・配備・製品の実装・push は禁止。
- 実施: 読取りだけ。`github/docs` の 2 つの資料（`.scratch/144-r2/` に取得）、`repo/impl-47`（`17c8370`）の `registration.rs`・`apps.rs`・`http.rs`、`repo/impl-48`（`0a895d7`）の `register.js`、bantou の PR #212（`6c1e280`）の `mcp-app-host.ts` と設計書。
- 確認できた事実: 公式チュートリアルの Prerequisites に `http://localhost:4567/github/callback` の例が在る（登録済み App の callback URL）。callback の識別情報を Host へ返せる既存の欄は、読んだ範囲に無い。`impl-48` の `register.js` は仮の要求 `superbash/auth-webview/open` を `{url}` で送る。
- 変更ファイル: `docs/specs/callback-logical-uri-proposal.md`（新規）、この文書。前の commit は `ddf18c4`（12 章と D-2 の更新。終了コード 0 を確認）。
- 書いた事: D-1 の案 L-1（製品に固定の論理 loopback URI）、D-2 の案 I-1〜I-4、Sam の決定 S-1〜S-6、未実証 4 点。全部 proposal で未合意。
- 試験・検証: 試験は実行していない。Manifest での受理、WebView の横取り、Center からの GET の到達は未実証。
- 残作業: T2/E2 は S-1・S-2 の決定待ち。T3/E3（Sam のレビュー）は未実施。push・PR はしていない。
- 再開の手順: `git -C repo/spec-144-r2 log --oneline -4` で状態を確かめ、S-1〜S-6 の決定を受けて 2 つの仕様書を決定へ書き換える。#183 への連絡と push・PR は指示が出てから。

### 追補 3（2026-12-31、Board `bb-hbw817`、送り主 sam-http。前提の更新。この段が最新）

- 指示: Gitea の登録は callback 非依存に成った（本人の 11:13:40 の承認の伝達）。#144 は GitHub の callback の供給と一般の共通イベントに限る。R2 の論理 URL 案の docs をこの事実で調整するだけで、設計の変更は無し。
- 実施: `docs/specs/callback-logical-uri-proposal.md` の冒頭・2 章の Gitea の行・5 章・末尾を直し、`docs/specs/callback-url-realization-paths.md` に 13 章を足した。未実証は 3 点（Manifest での受理、WebView の横取り、Center からの GET の到達）に成った。
- 確認していない事: 本人の承認の原文、#149 の ADR 0003。Board の伝達だけに拠る。
- 変更ファイル: 上の 2 つとこの文書。local commit だけ。push・PR・試験の実行はしていない。
- 残作業と再開の手順は追補 2 と同じ（S-1〜S-6 の決定待ち。T2/E2 未達、T3/E3 未実施）。

### 追補 4（2026-12-31、Board `bb-92pllu`、送り主 sam-http。この段が最新）

- 指示: Sam のレビューのため、旧 PR #146（head `59be7ad`）と祖先・差分を確かめ、通常の fast-forward が可能ならその head へ docs だけを更新する。L-1 は承認として扱わない。force・merge・draft 解除・close・実認可・製品変更・Actions は禁止。
- 確認できた事実（実測）: `59be7ad` は local `8a9cca9` の祖先（`merge-base --is-ancestor` が成功、`HEAD..59be7ad` は空）。PR #146 は OPEN・draft ではない・base `develop`・head branch `docs/144-callback-supply-spec`・closing の Issue の紐付けは空。`origin/develop...HEAD` の差分は `docs/` の 4 file だけ。
- 実施: `callback-logical-uri-proposal.md` の冒頭に未承認の項目の注記を足し、この追補と合わせて 1 commit にした。この commit を PR #146 の head branch へ通常の push（force 無し）で送る手順である。push の結果と固定の head は、この文書には書いていない（Board への報告に在る。Board の指示で、引継ぎの再 push はしない）。
- していない事: PR の本文・題・draft の状態の変更、merge、close、新しい PR の作成、試験の実行、`repo/spec-144`（a11 の tree）への書込み。
- 残作業: S-1〜S-6 の決定待ち（追補 2）。T2/E2 未達、T3/E3 は Sam のレビュー待ち。
- 再開の手順: `gh pr view 146 --json headRefOid` と `git -C repo/spec-144-r2 rev-parse HEAD` が同じかを確かめ、決定を受けて仕様書を書き換える。

### 追補 5（2026-12-31、Board `bb-afg8zd`、送り主 sam-http。追補 6 が最新）

- session `SB-144-generic-callback-spec`。worktree `repo/spec-144-generic`、branch `docs/144-generic-callback-spec`（基点 `03557c1`＝PR #146 の head。local だけ）。`repo/spec-144-r2` と PR #146 には書いていない。
- 指示: 相手の Host が Bantou で無い時にも成り立つ仕様案を docs 1 枚で出す。Bantou だけの loopback 捕捉は共通仕様から撤回。標準 `ui/open-link` → GitHub → 利用者の browser が Superbash の実 HTTP callback へ戻る → `register_status` で完了を得る。固定の global relay・Bantou 必須の独自 I/F を足さない。製品・test・ADR の変更、実認可、push・merge は禁止。
- 実施: `docs/specs/callback-generic-host-proposal.md` を新規に書いた（実証済み E-1〜E-11、技術案 G-1〜G-7・U-1〜U-3、未実証、未決 D-1〜D-7 を分けた）。
- 確認できた事実（実測。command の出力）: 公式資料 5 つを raw で取得して該当行を読んだ（MCP Apps `2026-01-26/apps.mdx` の `ui/open-link` と `openLinks`、GitHub の Manifest flow・user access token・callback URL・wildcard の reusable、MCP transports `2025-06-18`）。現行 route は `.scratch/sb50-cb-harness`（`cd593a0`）の `http.rs`・`registration_events.rs`・`registration.rs`・`server.rs`・`main.rs` を読んだ。取得した資料は `.scratch/sb144-generic-src/` に在る（追跡外）。
- 確認していない事: 本人の 11:26 の発言と Sam の回答の原文（Board の伝達だけ）。`callback-logical-uri-proposal.md` の F-1・F-3・F-5 と `github-credential-registration.md` の GQ-6・10 は既存の文書からの引用で、原 source を読み直していない。`main.rs` の CLI の定義（`cli.host`・`cli.port` の型と既定）。
- 変更ファイル: 上の 1 file とこの文書。`callback-logical-uri-proposal.md` の本文は変えていない（撤回は新しい文書の冒頭に書いた）。
- 検証: 試験・build は実行していない（docs だけ）。mermaid の描画は確かめていない。
- していない事: push、PR の作成・更新、merge、製品・test・ADR の変更、実サービスへの認可、App の作成。
- 残作業: D-1〜D-7 の決定待ち。決定の後、`callback-url-supply.md` と `callback-logical-uri-proposal.md` をこの案と整合させる（今は旧い案のまま）。
- 再開の手順: `git -C repo/spec-144-generic log --oneline -3` で head を確かめ、Board の決定を `callback-generic-host-proposal.md` の 6 章へ反映する。PR #146 へ載せるかは Board の指示を待つ。

### 追補 6（2026-12-31、Board `bb-l6c780`、送り主 sam-http。この段が最新）

- 指示: 共通案は標準 `ui/open-link`（Bantou の WebView は Host の選択）・既存 callback・`register_status`。Bantou 固有 I/F を必須にしない。U-1（明示 base）・U-2（loopback 限定の導出）は未承認の候補。G-7 の URL の文字の fallback は App 内だけで、model・履歴・log へ URL・state・code を出さない。D-5 は断定せず、候補（conversions の結果と期待 owner・対象の整合、後続認可での確認）を書いて未決保留。新 I/F・TTL・実装は決めない。祖先関係を確かめ、通常の ff push で PR #146 を更新し、本文に撤回・未承認・未実証を書く。merge・close・製品・test・実認可は禁止。
- 実施: `callback-generic-host-proposal.md` を上のとおり直した（冒頭の注記、G-6・G-7、U-1・U-2 の見出し、4 章、5 章、D-1・D-2・D-5）。この追補と合わせて 1 commit にし、PR #146 の head branch `docs/144-callback-supply-spec` へ通常の push（force 無し）で送る手順である。push の結果と固定の head はこの文書に書いていない（Board への報告に在る）。
- 確認できた事実（実測）: `git fetch` の後、`origin/docs/144-callback-supply-spec` は `03557c1` で、local の祖先（`merge-base --is-ancestor` が成功、`HEAD..remote` は空）。PR #146 は OPEN・draft・base `develop`・closing の Issue は #144。Issue #144 の側からも PR #146 が紐付いている。待ちの期限は最初の `open` から数え、後の `open` では延ばさない（`registration_events.rs` 291・313 行。読んだだけ）。追補 5 で未確認とした引用の行（`http.rs`・`server.rs` 542・560・1052、`main.rs` 86、`registration.rs` 999〜1015、`apps.mdx` 631〜632・996、Manifest 41・64〜66、user access token 156）は読み直して合っていた。
- 確認していない事: `main.rs` の CLI の定義の本体（`cli.host`・`cli.port` を使う 86 行だけ読んだ）。現行の登録の結果が `action.url` を model に見える所へ載せているか。conversions の応答に owner が含まれるか。mermaid の描画。旧文書の F-1・F-3・F-5 の原 source。
- 変更ファイル: `docs/specs/callback-generic-host-proposal.md` とこの文書。試験・build は実行していない。
- 残作業: D-1〜D-7 の決定待ち（D-5 は保留）。`callback-url-supply.md` と `callback-logical-uri-proposal.md` は旧い案のまま。
- 再開の手順: `gh pr view 146 --json headRefOid` と `git -C repo/spec-144-generic rev-parse HEAD` が同じかを確かめ、決定を 6 章へ反映する。
