# 引継ぎ: #149 事前 App 登録なしの認証方式（仕様の提案）

- Issue: [#149](https://github.com/agent-hand/superbash/issues/149)
- branch: `docs/149-no-preapp-auth-spec`（基点 `origin/develop` `0b8ae79`。push していない）
- worktree: `repo/spec-149-no-preapp`
- session 名: `SB-149-no-preapp-auth-spec`
- 旧 PR #150（branch `docs/149-oauth-client-config-spec`、worktree `repo/spec-149`、引継ぎ `docs/handoff-149-oauth-client-config-spec.md`）は別の成果で、触っていない。

## 2026-12-31 の状態（追記 1 より古い。初版の提案を Board へ返す時点）

### 指示

Board `bb-90aaxi`（送り主 sam-http）。#149 の 09:47・09:55 の本人方針に限り、GitHub App Manifest と Gitea の認証前提を公開 source・docs で照合し、確定できる点と未合意を分けた docs/specs の提案を作る。App の作成・実接続・実認可・秘密の読取り・設定・製品・Actions・push・merge・close はしない。#144 は範囲外。

### 実施した内容

1. 受領を Board へ返し、session 名と summary を設定した。
2. worktree と branch を新しく作った（`git worktree add -b docs/149-no-preapp-auth-spec ../spec-149-no-preapp origin/develop`）。
3. `docs/specs/no-preapp-auth.md` を新しく書いた。
4. GitHub の公式資料 4 件（仕様の出典 A〜D）を取得して読んだ。REST の page（B）は途中までしか取得できていない。
5. Gitea は独立の subagent（読取りだけ）が `go-gitea/gitea` の tag `v29.0.0` と docs の `/next/` を照合した。

### 確認できた事実（詳細は仕様）

- GitHub: App Manifest flow は、manifest の `POST` → `redirect_url` へ `code` → `POST /app-manifests/{code}/conversions`（1 時間以内）で、応答に `client_id`・`client_secret`・`pem` 等が在る。install の対象の選択は設定画面の Install App から行う。
- Gitea（subagent の報告。作成者は行を読み直していない）: PAT の発行 API は Basic か API 用 reverse proxy 認証が必須。API の認証に session は入っていない。OAuth2 application の作成 API は token が要る。Manifest 相当は無い。組み込みの application は在るが、流用は本人方針で禁止。WebAuthn の利用者は Basic の password 認証が拒否される。

### 提案の結論（全て未合意）

- GitHub: App Manifest flow を候補とする（GM-1〜GM-5）。
- Gitea: 本人方針を全て満たす自動の方式は無い。最小の代替は TA-1（利用者が公式の設定画面で自分の public client を作り、`client_id` だけを渡す）の 1 つ。
- 本人の決定が要る事: 仕様 4.3 の N-1〜N-3。

### 変更した file

- `docs/specs/no-preapp-auth.md`（新規）
- `docs/handoff-149-no-preapp-auth-spec.md`（新規。この文書）

### 検証

- 実施: `git diff --check`、見出しの読み戻し。結果は下の「commit と検証の記録」に書く。
- 未実施: build、試験、実際の App の作成・認可、Gitea の source の作成者による再照合、GitHub の REST の page の後半の読取り、Gitea の公式の設定画面で public client を作れる事の確認、PR の作成、push。

### 残作業・阻害要因

- 本人の決定（N-1〜N-3）と Sam のレビューを待つ。
- 未確定は仕様 4.4（GU-5〜GU-9、3.3 の未確定など）。
- PR は作っていない。push の指示が無い。

### 再開の手順

1. `repo/spec-149-no-preapp` で `git status`・`git log --oneline -3` を見る。
2. Board・Sam の返事を `check_messages` で読む。
3. 決定が来たら、仕様の 4.3 と該当の章を直し、同じ branch へ commit を積む。push・PR は指示を受けてから行う。
4. 旧 PR #150 は変えない。

### commit と検証の記録

- 仕様と引継ぎの初版の commit: `ce77921`（local だけ。push していない）。
- `git diff --cached --check`: 出力なし（終了 code 0）。
- 見出しの読み戻し: 仕様は 0〜6 章、168 行。仮の文言「独立の照合の結果を受けて書く」は 0 件。
- 旧 PR #150 の worktree `repo/spec-149`: 先頭は `889d188` のまま、`git status --short` は出力なし。
- この記録の追記は、`ce77921` の次の commit に入る。
- Board への返信（`bb-90aaxi`）は、この追記の commit の後に送る。送信の成否はこの文書には書いていない（再開の時は `check_messages` で確かめる）。

## 2026-12-31 追記 1（追記 2 より古い。第 2 版と ADR 0003。Board `bb-4173ao`・`bb-ggdzun`）

### 経過

- 初版の Board への返信（`bb-90aaxi`）は送信できた（`Message sent`）。上の節に「送信の成否は書いていない」と在れば、それは古い。
- Board `bb-4173ao`（送り主 sam-http）: Gitea は TA-1 を優先せず直接 PAT の候補を具体化、GitHub Manifest flow は独立の候補として必要最小に具体化。受領を返信した。
- Board `bb-ggdzun`（送り主 sam-http）: 本人の明示決定（11:13:40「おｋ」）で、Gitea を共通登録画面の ID・password → 公式 API で Token 取得へ変更。ADR 0003 を作る指示。受領を返信した。作成者は本人の原文を読んでいない。

### 実施した内容

1. 初版で subagent の報告のままだった Gitea の根拠を、tag `v29.0.0`（commit `e6ebf1e`）の raw の file で読み直した。食い違いは無かった（仕様 6 章）。
2. GitHub の REST の page の conversion の節を読んだ。要求の例に `Authorization` の header は無い。「認証は不要」と明記した文は無い（GU-5 は未確定のまま）。
3. Gitea の docs 2 件（仕様の出典 G・H）を取得して読んだ。
4. `docs/specs/no-preapp-auth.md` を第 2 版にした: 2.5（GM-6〜GM-9）、3.3（直接 PAT。方式は本人決定、手順 DP-1〜DP-5 と失敗の表は提案）、TA-1 を 3.4 へ移動、4.2・4.3・4.4・6 章。
5. `docs/adr/0003-gitea-direct-pat-registration.md` を作った。3 章が本人決定（Gitea に限る置換の 1 点）、5 章は技術の提案（#99 の更新用の I/F・scope・`credentials` への接合・password の扱い・回避しない場合）。

### 変更した file

- `docs/specs/no-preapp-auth.md`、`docs/adr/0003-gitea-direct-pat-registration.md`（新規）、この文書。製品・試験・設定、#99・#89 の仕様は変えていない。
- 取得物は repo の外の `scratch-149/verify/`（commit していない）。

### 検証

- 実施: `git diff --cached --check`、見出しの読み戻し。commit は `git log --oneline -5` で見る。
- 未実施: build、試験、実際の Token の発行・App の作成・認可、実 instance への接続、`restrictNewAccessToken`・`tokenRequiresScopes`・`SkipTwoFactorForPasswordSignIn` の中身の読取り、Gitea の docs（1.26.4）と source（`v29.0.0`）の版の差、PAT の scope が効く版の下限、失敗の時の HTTP の status、#89 の P-13・P-31 の全文と ADR 0003 の 5.1 の照合、push、PR。

### 残作業・阻害要因

- Sam のレビュー待ち。本人の決定が要る事: N-1（GitHub Manifest）、N-3、3.3 と ADR 0003 の 5 章の【未決】（2FA、scope、共通 I/F の password 型の扱い）。
- 製品実装・実認可・push・merge・close は禁止されている（`bb-ggdzun`）。

### 再開の手順

1. `repo/spec-149-no-preapp` で `git status`・`git log --oneline -5`。
2. `check_messages` で Board・Sam の返事を読む。
3. レビューと決定に合わせて ADR 0003 の 5 章・仕様の 3.3 を直し、同じ branch へ commit を積む。#99 の仕様の更新は指示の後。

## 2026-12-31 追記 2（追記 3 より古い。ADR 0003 と #89 の P-13・P-31 の照合）

### 実施した内容

- `docs/specs/credential-interface.md` の P-13（669 行）・P-31（685 行）の全文を読み、ADR 0003 の 4 章と 5.1 を直した。追記 1 の「未実施」に在る「#89 の P-13・P-31 の全文と ADR 0003 の 5.1 の照合」は、この追記で実施した。

### 確認できた事実

- P-13・P-31 の【確定】は、`password` 型を再認証の step に限り、「初期の password・Token の入力は無い」「共通側に新しい秘密の I/F を足さない」と書く。
- ADR 0003 の D1（初回の登録で password を受ける）は、この【確定】の「再認証だけ」と食い違う。欄を `input` の応答の画面定義に置く点と、`credentials` の値の一致の検査は食い違わない。

### 変更した file

- `docs/adr/0003-gitea-direct-pat-registration.md`（4 章・5.1）、この文書。#89・#99 の仕様は変えていない。

### 検証

- 実施: `git diff --cached --check`、直した箇所の grep での読み戻し。
- 未実施: 追記 1 の「未実施」の残り全部（build、試験、実認可、実 instance、source の未読の関数、版の差、HTTP の status、push、PR）。

### 残作業・阻害要因

- #89 の P-13・P-31 の【確定】を D1 に合わせてどう直すかは【未決】で、Sam・本人の判断が要る。
- Sam のレビュー待ち。製品実装・実認可・push・merge・close は禁止（`bb-ggdzun`）。

### 再開の手順

追記 1 の手順と同じ。Board への固定 SHA の返信が済んだかは、`check_messages` と会話の記録で確かめる。

## 2026-12-31 追記 3（追記 4 より古い。Board への返信の記録と `tokenRequiresScopes` の読取り）

### 実施した内容

- Board `bb-ggdzun` へ、固定 SHA `17f36dcc799f52041aafd228b867cb5f22268663` と、#89 の P-13・P-31 との食い違い（要判断）を返信した。道具の結果は `Message sent` だった。追記 2 の「返信が済んだかは確かめる」は、この件については済んでいる。
- その後の `check_messages` は `No new messages` だった（Sam のレビューの返事は届いていない）。
- `scratch-149/verify/` の取得済みの file で `tokenRequiresScopes`（`routers/api/v1/api.go` 283〜314 行、tag `v29.0.0`）を読み、仕様 6 章の文を直した。

### 確認できた事実

- `tokenRequiresScopes`: token の scope が無い認証は検査せずに通す。POST・PUT・PATCH・DELETE は write、他は read を要る。足りなければ 403。
- `restrictNewAccessToken` は取得した 6 つの source の file に見つからなかった。`SkipTwoFactorForPasswordSignIn` は呼出し（`services/auth/basic.go` 146 行）だけが在り、定義は取得していない。この 2 つは未読のままである。

### 変更した file

- `docs/specs/no-preapp-auth.md`（6 章の 1 文）、この文書。ADR 0003、#89・#99 の仕様、製品、試験は変えていない。

### 検証

- 実施: 置換が 1 か所である事の確認、`git diff --cached --check`、grep での読み戻し。
- 未実施: build、試験、実際の Token の発行・実認可・実 instance への接続、`restrictNewAccessToken`・`SkipTwoFactorForPasswordSignIn` の定義の読取り、Gitea の docs（1.26.4）と source（`v29.0.0`）の版の差、PAT の scope が効く版の下限、失敗の時の HTTP の status、push、PR。

### 残作業・阻害要因

- Sam のレビュー待ち。#89 の P-13・P-31 の【確定】を ADR 0003 の D1 に合わせてどう直すかは【未決】。
- 製品実装・実認可・push・merge・close は禁止（`bb-ggdzun`）。
- この追記の commit の SHA を Board へ通知したかは、この文書には書いていない。

### 再開の手順

1. `repo/spec-149-no-preapp` で `git status`・`git log --oneline -5`。
2. `check_messages` で Board・Sam の返事を読む。
3. レビューと決定に合わせて ADR 0003 の 5 章・仕様の 3.3 を直し、同じ branch へ commit を積む。#99・#89 の仕様の更新は指示の後。

## 2026-12-31 追記 4（追記 5 より古い。Board `bb-klo5jt`。#89 との最小の例外と draft PR）

### 指示

- Board `bb-klo5jt`（送り主 sam-http）: ADR 0003（`17f36dc`）の要約を承認。D1 と #89 の P-13・P-31 の食い違いは、Gitea の直接 PAT に必要な最小の例外として記録する。#89 の正本へは ADR 0003 優先の限定の注記だけ。docs だけの修正の後、PR #150 を保全し、`develop` 宛ての新しい draft の PR（Closes #149）を通常の push で作ってよい。受領を返信した（`Message sent`）。
- 追記 3 の commit `533cbf5` は Board へ追報した（`Message sent`）。

### 実施した内容

- ADR 0003 に 4.1（最小の例外。Sam の技術判断で、本人決定には含めない）を足し、4 章・5.1 の「未決」の文を 4.1 への参照に直した。
- `docs/specs/credential-interface.md` の冒頭に、Gitea に限り ADR 0003 を優先する注記を 1 つ足した。P-13・P-31 の本文と他の章は変えていない。
- #99 の担当への引継ぎ（ADR 0003 の 5 章の I/F）と、#47・#48 の実装の差異を別に確かめる事を、ADR 0003 の 4.1 に書いた。

### 確認できた事実

- PR #150 は OPEN、draft ではない、head は `docs/149-oauth-client-config-spec`（`889d188`）、base は `develop`、#149 を閉じる対象に持つ（この追記の前の `gh pr view 150` の結果）。この作業では PR #150 とその branch を変えていない。
- この branch の PR は、この追記の前には無かった。

### 変更した file

- `docs/adr/0003-gitea-direct-pat-registration.md`、`docs/specs/credential-interface.md`（冒頭の注記だけ）、この文書。製品・試験・設定・Actions、#99 の仕様は変えていない。

### 検証

- 実施: 置換が各 1 か所である事の確認、`git diff --cached --check`。
- push と draft の PR の作成は、この追記の commit の後に行う。成否と PR の番号はこの文書に書いていない。`gh pr list --head docs/149-no-preapp-auth-spec --state all` で確かめる。
- 未実施: build、試験、実際の Token の発行・実認可・実 instance への接続、`restrictNewAccessToken`・`SkipTwoFactorForPasswordSignIn` の定義の読取り、Gitea の docs（1.26.4）と source（`v29.0.0`）の版の差、PAT の scope が効く版の下限、失敗の時の HTTP の status、#47・#48 の実装の差異の確認、#99 の仕様の更新。

### 残作業・阻害要因

- Sam のレビュー待ち。merge・close・draft の解除は禁止（`bb-klo5jt`）。
- 本人の決定が要る事: N-1（GitHub Manifest）、N-3、OTP・organization の制限・`http`・期限などの未決。
- PR #150 と新しい PR の両方が #149 を閉じる対象に持つ。どちらを残すかは決まっていない。

### 再開の手順

1. `repo/spec-149-no-preapp` で `git status`・`git log --oneline -6`、`gh pr list --head docs/149-no-preapp-auth-spec --state all`。
2. `check_messages` で Board・Sam の返事を読む。
3. レビューの指摘は同じ branch へ commit を積み、通常の push で PR へ反映する。

## 2026-12-31 追記 5（追記 6 より古い。push・draft PR #173・Development の連結の結果。Board `bb-resdgw`）

### この追記の commit の位置

- この追記の commit は local だけに在る。push していない（`bb-resdgw` が push を禁じている）。PR #173 の head は `33ddadbd6fc3c3ddb3fbed42e47bdaaefb710be1` のままで、local の HEAD はそれより 1 つ先である。
- 追記 4 の「push と PR の成否はこの文書に書いていない」は古い。結果は下に書く。

### 実施した内容と確認できた事実

- 追記 4 の commit `33ddadb` を、通常の push（force なし、新規 branch）で `origin/docs/149-no-preapp-auth-spec` へ送った。`git ls-remote` の値は local の HEAD（当時）と一致した。
- draft の PR #173（<https://github.com/agent-hand/superbash/pull/173>）を作った。readback: OPEN、draft、base `develop`、head `33ddadb`、file は docs の 4 つ（ADR 0003、`no-preapp-auth.md`、`credential-interface.md`、この文書）。
- 本文の `Closes #149` だけでは Development の連結が付かなかった（作成の約 5 秒後と約 25 秒後の readback で、PR #173 の `closingIssuesReferences` は空）。repo の default branch は `main`、base は `develop`。原因は確定していない。
- Board `bb-resdgw`（送り主 sam-http）の指示で、GraphQL の `addCloseIssueReferences`（`issueId`・`pullRequestIds`。introspection で入力の名前を読んだ）を 1 回実行した。応答に errors は無かった。
- 実行の後の readback: PR #173 の `closingIssuesReferences` は `[149]`。Issue #149 の `closedByPullRequestsReferences` は #150 と #173 の 2 件。Issue #149 は OPEN。
- PR #150 は OPEN、draft ではない、head `889d188`、#149 への連結を持つまま。この作業では変えていない。
- Board へ、`bb-klo5jt` の完了報告と `bb-resdgw` の結果報告を送った（どちらも `Message sent`）。その後の `check_messages` は `No new messages` だった。

### 変更した file

- この文書だけ（追記 5）。ADR 0003、仕様、製品、試験、設定、Actions は変えていない。

### 検証

- 実施: PR #173 と Issue #149 の両方向の readback、PR #150 の readback、local の HEAD と `git ls-remote` の照合（追記 5 の commit の前）。
- 未実施: build、試験、実際の Token の発行・実認可・実 instance への接続、`restrictNewAccessToken`・`SkipTwoFactorForPasswordSignIn` の定義の読取り、Gitea の docs（1.26.4）と source（`v29.0.0`）の版の差、PAT の scope が効く版の下限、失敗の時の HTTP の status、#47・#48 の実装の差異の確認、#99 の仕様の更新、この追記の commit の push。

### 残作業・阻害要因

- Sam のレビュー待ち。merge・close・draft の解除は禁止（`bb-klo5jt`）。push は `bb-resdgw` で禁止。
- この追記の commit を PR #173 へ push するかは、Board の指示を待つ。
- PR #150 と PR #173 の両方が #149 を閉じる対象に持つ。どちらを残すかは決まっていない。
- 本人の決定が要る事: N-1（GitHub Manifest）、N-3、OTP・organization の制限・`http`・期限などの未決。

### 再開の手順

1. `repo/spec-149-no-preapp` で `git status -sb`・`git log --oneline -3`。local が origin より 1 つ先である事を確かめる。
2. `check_messages` で Board・Sam の返事を読む。
3. push の指示が在れば通常の push をし、`gh pr view 173 --json headRefOid,isDraft,closingIssuesReferences` で読み戻す。
4. レビューの指摘は同じ branch へ commit を積む。

## 2026-12-31 追記 6（最新。Sam の実 diff レビューの指摘 2 点。Board `bb-bm3lva`）

### 指示

- Board `bb-bm3lva`（送り主 sam-http）: PR #173 と Issue #149 の両方向の連結の完了を確認した。Sam の実 diff のレビューで、ADR 0003 の 6 章「`credential-interface.md` は変更しない」が、4.1 の注記の追加と矛盾する。6 章を「限定の注記だけ変更した」へ訂正する。5.1 の `completed` の `target` へ、個別の認可の対象の内容だけで、ADR 0001 により保存・lookup には使わない、という注記だけを足す（既存の I/F は維持）。docs だけの最小の commit、通常の ff push。GitHub の案の変更・新しい決定・merge・close はしない。受領を返信した（`Message sent`）。

### 実施した内容

- ADR 0003 の 6 章を訂正した（`credential-interface.md` は冒頭の限定の注記だけを足した。P-13・P-31 の本文と他の章は変更していない）。
- ADR 0003 の 5.1 に、`target` の注記を 1 つ足した。型と手順は変えていない。
- この追記。

### 確認できた事実

- PR #173（<https://github.com/agent-hand/superbash/pull/173>）は draft で、Issue #149 との Development の連結は両方向で確認済みである（追記 5 の readback、Board `bb-bm3lva` の確認）。
- 追記 5 の「この追記の commit は local だけに在る」「push は禁止」は古い。`bb-bm3lva` が通常の ff push を認めた。追記 5 の commit `1cea837` は、この追記の commit と一緒に push する。
- ADR 0001 について作成者が読んだのは、`target` を含む行（67 行・85 行）だけである。5.1 の注記の内容は Board の指示に依る。

### 変更した file

- `docs/adr/0003-gitea-direct-pat-registration.md`（6 章の 1 文、5.1 の注記 1 つ）、この文書。仕様、製品、試験、設定、Actions は変えていない。

### 検証

- 実施: 置換が各 1 か所である事の確認、`git diff --cached --check`。
- push はこの追記の commit の後に行う。成否と head の SHA はこの文書に書いていない。`git status -sb` と `gh pr view 173 --json headRefOid,isDraft,closingIssuesReferences` で確かめる。
- 未実施: build、試験、実際の Token の発行・実認可・実 instance への接続、`restrictNewAccessToken`・`SkipTwoFactorForPasswordSignIn` の定義の読取り、Gitea の docs（1.26.4）と source（`v29.0.0`）の版の差、PAT の scope が効く版の下限、失敗の時の HTTP の status、#47・#48 の実装の差異の確認、#99 の仕様の更新、ADR 0001 の全文と 5.1 の注記の照合。

### 残作業・阻害要因

- Sam のレビュー待ち。merge・close・draft の解除は禁止。
- PR #150 と PR #173 の両方が #149 を閉じる対象に持つ。どちらを残すかは決まっていない。
- 本人の決定が要る事: N-1（GitHub Manifest）、N-3、OTP・organization の制限・`http`・期限などの未決。

### 再開の手順

1. `repo/spec-149-no-preapp` で `git status -sb`・`git log --oneline -4`。local と origin が一致する事を確かめる。
2. `gh pr view 173 --json headRefOid,isDraft,closingIssuesReferences` で PR を読み戻す。
3. `check_messages` で Board・Sam の返事を読む。
4. レビューの指摘は同じ branch へ commit を積み、指示の範囲で通常の push をする。
