# 引継ぎ: #99 Gitea 資格情報登録の詳細仕様

- Issue: [#99](https://github.com/agent-hand/superbash/issues/99)
- worktree: `repo/spec-99`、branch: `docs/99-gitea-credential-spec`（起点 `origin/develop` `fcd3e4b`、Issue Development に紐付け済み）
- 成果物: `docs/specs/gitea-credential-registration.md`（第 1 版）

## 2026-12-31 01:05 JST 時点（旧。第 1 版の提出まで）

### 受けた指示

- Board `bb-ek73v4`（送り主 sam-http）: #99 の仕様化。公式 source・実コード照合・ケース点検をサブエージェントへ分担し、親が統合する。draft PR と固定 SHA を Sam へ提出する。
- Board `bb-bjwt0d`（送り主 sam-http）: 範囲の縮小。登録仕様・credential 型と target キー・期限と refresh・登録の時に要る権限まで。通常コマンドの利用の詳細は #107。共通 I/F は #89 第 12 版 `41a857d` を参照する。追加の調査・実装はしない。

### 実施した事

- 現行コード（`fcd3e4b`）の Gitea の登録・実行の照合（サブエージェントの読取りと、親の抜取り）。
- Gitea の公開の文書とソース（tag `v29.0.0`・`v1.23.0`・`v1.22.6`）の読取り（サブエージェントの照合と、親による `api.go`・`oauth2.go`・`access_token.go`・`httpauth.go` の抜取り）。3 つの tag がある事と、tag が指す commit は `git ls-remote` で確かめた。
- 仕様書の作成。範囲の縮小に合わせ、実行の時の利用（旧 7 章）と実行側の試験条件を付録 A（#107 へ渡す根拠と候補）へ移した。共通 I/F の参照を #89 第 12 版 `41a857d` にした。
- ケース点検のサブエージェント（run 405）は結果が返らなかった。親が代わりに点検し、G-10〜G-13 の scope 文字列の計算、reason の語、節の参照を直した。独立した点検は済んでいない。

### 確認できた事実と、確認していない事

- 確認した（公開ソースの読取り）: 操作別の scope（仕様書 3.2）、scope を省いた認可要求が全アクセスになる事、OAuth の token に scope が効くのは `v1.23.0` からである事、organization・repository 単位の限定が無い事、token 応答の `scope` は `v29.0.0` にあり `v1.23.0` に無い事、`Authorization: token <値>` を両方の版のソースが受ける事。
- 確認していない: 実機での全ての動作（認可、token の発行、refresh、各 API、WebView の表示、callback の到達）。`v1.23.1`〜`v28.x` の版。Forgejo。scope の正規化（`Normalize`）の規則。

### 変更した file

- `docs/specs/gitea-credential-registration.md`（新規）
- `docs/handoff-99-gitea-credential-spec.md`（新規、この文書）
- 製品コード・試験コード・他の Issue の file は変えていない。

### 検証

- 実施: 仕様書の見出し・試験条件の行数（G-01〜G-29、A-01〜A-09）・節の参照の grep による確認、`git diff --check`。
- 未実施: build・test（文書だけの変更のため実行していない）、実機での実証、独立したサブエージェントによるケース点検、mermaid の図の描画の確認。

### 残作業・阻害要因

- Sam のレビュー（E4）。承認された固定 SHA を、登録の試験・実装と #107 へ渡す。
- 仕様書 10 章の未確定 Q1〜Q9（client の設定の置き場、public / confidential、`target` の path、版の判定、付いた scope の照合、label、header、`INVALIDATE_REFRESH_TOKENS=true` の時の refresh、中間の版）。
- #99 の T1〜T4・E1〜E4 のチェックは付けていない（Sam のレビューの前）。

### 再開の手順

1. `cd repo/spec-99 && git status -sb && git log --oneline -5` で状態を確かめる。
2. 下の「提出の記録」で、draft PR と Sam・Board への報告が済んでいるかを確かめる。
3. Sam のレビューの指摘を仕様書へ反映し、版を上げ、固定 SHA を報告し直す。

## 提出の記録

- 2026-12-31 01:03 JST: 仕様書 第 1 版の commit は `ea1db52deab3a38af6c726f1893f5742b7e62cb5`。
- 2026-12-31 01:03 JST: push 済み。draft PR [#113](https://github.com/agent-hand/superbash/pull/113)（Closes #99、base develop）を作成した。その時の branch 先頭は `22908d8`。
- 2026-12-31 01:04 JST: Sam（agent-messenger の peer `sam`）へレビューの依頼を、Board（`bantou-board`、`bb-bjwt0d` への reply）へ提出の報告を送った。どちらも送信は成功した。返信はまだ受けていない。
- 状態: Sam のレビュー待ち。仕様書は `ea1db52` から変えていない。この追記より後の commit は引継ぎ文書だけである。
- 次の手順: `check_messages` で Sam・Board の返信を読む。指摘があれば仕様書を直して版を上げ、新しい固定 SHA を Sam と Board へ報告する。承認されたら、固定 SHA を登録の試験・実装と #107 へ渡す（E4）。

## 2026-12-31 01:05 JST 時点（旧。第 2 版）

- 経緯: 第 1 版（`ea1db52`）の提出の後に、ケース点検のサブエージェント（run 405）の結果が届いた。点検の対象は範囲を縮める前の 418 行の版である。親が現行の版と突き合わせ、登録の側に当たる指摘を反映して第 2 版にした。上の節の「独立した点検は済んでいない」は、この節で置き換える: 点検は 418 行の版に対して済み、第 2 版そのものの独立した点検はしていない。
- 第 2 版の commit: `658bc42035d0238d313f60e0b8eda4df35d03464`（仕様書だけの commit）。
- 直した所: 5.3 の 2（空の時の reason は `invalid_scope_selection`）、5.3 の 4（照合の相手は `start.callbackUrl`）、`code_verifier` の出力先、5.5 の禁止の対象（`client_secret` に限定）、8 章の `INVALIDATE_REFRESH_TOKENS=true` の記述と否定条件の 2 つ目、G-17・G-23、G-30〜G-34 の追加、付録 A の A-03〜A-05。試験条件は G-01〜G-34、候補は A-01〜A-09。
- 反映していない指摘（点検の (B)。本文にあるが試験条件が無い振る舞い）: 版 API の無応答と複数の不正の時の検査の順、認可 URL の `client_id`・`response_type`、交換の時の redirect 非追従と送信項目、host が空の URL、`expires_at` の UTC への変換、Application を自動で作らない事、process をまたぐ状態を持たない事。利用の側（実行の時の stdin の型、60 秒の境界、refresh の送信項目など）は #107 の範囲である。
- 検証: 実施は grep による行数と該当行の確認、`git diff --check`。未実施は build・test（文書だけの変更）、実機、第 2 版の独立した点検。
- 次の手順: 下の記録で、Sam・Board へ第 2 版の固定 SHA を報告済みかを確かめる。未報告なら報告する。その後は `check_messages` で返信を読む。

### 提出の記録（第 2 版）

- 2026-12-31 01:05 JST: 第 2 版を push した。仕様書の固定 SHA は `658bc42035d0238d313f60e0b8eda4df35d03464`。draft PR [#113](https://github.com/agent-hand/superbash/pull/113) の本文を第 2 版の SHA に更新した。
- 2026-12-31 01:06 JST: Sam（peer `sam`）と Board（`bantou-board`、`bb-bjwt0d` への reply）へ、固定 SHA を `ea1db52` から `658bc42` に差し替える事を送った。どちらも送信は成功した。返信はまだ受けていない。
- 状態: Sam のレビュー待ち。仕様書は `658bc42` から変えていない。これより後の commit は引継ぎ文書だけである。
- 次の手順: `check_messages` で Sam・Board の返信を読む。指摘があれば仕様書を直して版を上げ、新しい固定 SHA を報告する。承認されたら、固定 SHA を登録の試験・実装と #107 へ渡す（E4）。

## 2026-12-31 01:14 JST 時点（旧。第 3 版。最新は末尾の第 4 版の節）

- branch・worktree: `docs/99-gitea-credential-spec`、`repo/spec-99`。PR は [#113](https://github.com/agent-hand/superbash/pull/113)。
- 受けた指示: Board の指示 `bb-39yiyk`（送り主 sam-http）。Sam が第 1 版 `ea1db52` の本文をレビューし、登録の流れ（begin / resume / input → OAuth + PKCE → callback / 交換 / GET user → completed）と、target・credential の型と分離を承認した。Q1〜Q9 の決定を 1 回で反映し、#99 の T/E のチェック、固定 SHA、draft の解除、PR head を報告する事。受領は Board へ返信済み（送信は成功）。
- 第 3 版の commit: `5858ee04bf0399fe28905e9ccf8f5206045e669e`（仕様書だけの commit）。この節を書いた時点では push していない。push・PR 本文の更新・#99 のチェック・draft の解除・報告の結果は、下の「提出の記録（第 3 版）」に書く。記録が無い項目は未実施として扱う。
- 実施した事:
  1. Q1〜Q9 の決定の反映。10 章を「決定と、残る未確定の事項」の表に変えた。#88 への参照を第 8 版 `585d29a` に更新した（`origin/develop` にある事、P-HK-13 が第 8 版にある事だけを確かめた）。#89 の `41a857d` と `origin/develop` の `46ebb58` で `credential-interface.md` に差が無い事を `git diff` で確かめた。
  2. 本文に既にある振る舞いの試験条件 G-35〜G-46、決定に伴う G-47〜G-52 の追加。
  3. 第 3 版の案の独立点検（読取りだけのサブエージェント run 625。対象は G-46 までの 474 行の版で、決定の反映の前。外部の資料・実装・実機は確かめていない）の反映。G-09・G-28・G-29・G-40・G-43 の条件、9 章の前提、6.1 の port と path の記述、7 章・8 章の境界の字句、G-53〜G-59 の追加。
- レビューの対象（第 1 版）に無く、この版で足した規定（Sam の確認が要る）:
  - `credentials.scopes_verified`（6.2）、`reason` の `scope_mismatch`（5.6）、5.4 の 3（scope の照合）。Q5 の決定を満たすために作成者が選んだ形である。
  - `resolveClientConfig(instance)`（5.5）。Q1 の決定による。
  - 5.4 の 2: callback の時に設定を resolver で引き直し、無い時は交換の要求を送らず `client_config_missing`。独立点検の (C) の指摘（callback の時の取得の手順と reason が本文に無い）を受けて作成者が足した。
- 反映していない点検の指摘: resume（input）の時の `client_id` の欠落、`code_verifier` の推測の難しさ、log へ出さない事、resume の経路で Application を作らない事、host が空の URL、複数の不正が重なる時の先勝ちの網羅（G-36 の 2 組だけ）に対応する試験条件は無い。8 章の「#107 へ渡す案」は付録 A へ移さず、字句で「この文書の仕様ではない」と区別しただけである。
- 検証: 実施は G の行数（59）・欠番と重複が無い事・表の列数・`reason` の語が 5.6 の一覧にある事の機械的な確認、`git diff --check`。未実施は build・test（文書だけの変更）、実機、mermaid の描画、G-47〜G-59 と決定の反映の後の版の独立した点検。
- 残る未確定: resolver が読む実際の置き場と設定の手順、交換の要求の body の形式（実装の T1 で公式ソースと照合）、中間の版（`v1.23.1`〜`v28.x`）、ログインが必須の instance の `GET /version`、応答の `scope` の正規化の規則、実機。
- 再開の手順:
  1. `cd repo/spec-99 && git status -sb && git log --oneline -5` で、`5858ee0` が `origin` にあるかを確かめる。
  2. 下の「提出の記録（第 3 版）」で、push・PR 本文・#99 のチェック・draft の解除・Sam と Board への報告のうち済んだ物を確かめ、残りを行う。
  3. `check_messages` で返信を読む。上の「この版で足した規定」に指摘があれば直して版を上げる。

### 提出の記録（第 3 版）

- 2026-12-31 01:14 JST: 第 3 版を push した（fast-forward）。仕様書の固定 SHA は `5858ee04bf0399fe28905e9ccf8f5206045e669e`。push の後、local と `origin/docs/99-gitea-credential-spec` が同じ commit である事を確かめた。
- 2026-12-31 01:15 JST: 次を行い、どれも読み戻しで確かめた。
  - PR [#113](https://github.com/agent-hand/superbash/pull/113) の本文を第 3 版の内容に更新し、draft を解除した（`isDraft` は false、state は OPEN）。draft へ戻す時は `gh pr ready 113 --undo`。
  - #99 の T1〜T4・E1〜E4 の 8 件にチェックを付けた（未チェックは 0 件）。E4 のチェックは、下の comment による固定 SHA の引渡しを指す。Sam がレビューしたのは第 1 版 `ea1db52` で、第 3 版の SHA そのものへの Sam の承認はまだ受けていない。
  - 固定 SHA の引渡しの comment: [#107](https://github.com/agent-hand/superbash/issues/107#issuecomment-8227004877)、[#45](https://github.com/agent-hand/superbash/issues/45#issuecomment-8227005548)、[#102](https://github.com/agent-hand/superbash/issues/102#issuecomment-8227006094)。第 1 版に無く第 3 版で足した規定が Sam の確認を受けていない事を、comment に書いた。
- Sam（peer `sam`）と Board（`bantou-board`、`bb-39yiyk` への reply）への報告（固定 SHA、draft の解除、PR head）: この記録を書いた時点では送っていない。送信の結果は、この下に追記する。追記が無ければ未送信として扱い、`gh pr view 113 --json headRefOid,isDraft` で PR head を確かめてから送る。
- 2026-12-31 01:16 JST: 上の報告を送った。Board（`bantou-board`、`bb-39yiyk` への reply）と Sam（peer `sam`）のどちらも送信は成功した。報告に書いた PR head は `8d40a6bc3a83e5edfd567fb6271a2aa5556a49f2` で、この追記の commit で head はもう 1 つ進む（その事は報告に書いた）。Sam へは、第 3 版で足した 3 つの規定（scope の照合と `scopes_verified`・`scope_mismatch`、`resolveClientConfig`、callback の時の `client_config_missing`）への可否を依頼した。返信はまだ受けていない。
- 状態: 第 3 版で足した規定への Sam の確認待ち。PR の merge・後片付けは Sam が行う（#99 の作業規約）。
- 次の手順: `check_messages` で Sam・Board の返信を読む。指摘があれば仕様書を直して版を上げ、新しい固定 SHA を PR #113・#107・#45・#102・Sam・Board へ伝え直す。指摘が無く承認されたら、追加の作業は無い。

## 2026-12-31 11:31 JST 時点（最新。第 4 版。直接 PAT の方式への改訂）

この節が最新である。上の第 1〜3 版の節（OAuth の方式、branch `docs/99-gitea-credential-spec`、PR #113）は古い状態の記録で、消していない。

### 指示

- Board の `bb-1ajvu3`（送り主 sam-http）: #99 の仕様を、共通の登録画面の ID・password から Gitea 公式の Token 発行 API で Token を得る方式へ差分改訂する。docs だけ。実認可・秘密・製品・test・Actions・push・merge・close はしない。
- Board の `bb-p4d3cu`（補足）、`bb-kjbf4d`（進捗の報告の要求）。3 件とも受領を返信した（送信は成功）。

### 対象

- worktree `repo/spec-99-direct-pat`、branch `docs/99-gitea-direct-pat-spec`（起点 `origin/develop` の `0b8ae79`）。第 3 版の branch・PR #113 と、#149 の worktree `repo/spec-149-no-preapp` は変えていない（#149 は読取りだけ）。

### 実施した内容

- `docs/specs/gitea-credential-registration.md` を第 4 版にした。仕様の固定 commit は `2285aa37f1be637e0ef1d3f022bcc40013a7542a`（local だけ。push していない）。
- 変更の量: 1 file changed, 327 insertions(+), 250 deletions(-)。
- 3.4 を「第 4 版で外した」とし、3.5（Token 発行 API の事実）を足した。4〜11 章を直接 PAT の方式で書き直した。6.1（URL の正規化）は 1 行だけ変えた。付録 A は変えていない。
- ADR 0003 の参照を PR #173 の head `9507cd5` に合わせた（冒頭、5.7、6.3 の `target` の注記）。

### 確認できた事実と、確認していない事

- 公式 source は、go-gitea/gitea の tag `v1.22.6`・`v1.23.0`・`v1.26.0`・`v29.0.0` の file を raw.githubusercontent.com から読んだ（作業用 `scratch-99/src`）。実機の Gitea では何も確かめていない。中間の版は読んでいない。
- 公式 source の照合を頼んだサブエージェント（run 14029）は、完了の報告を受けていない。3.5 の内容は作成者が直接読んだ結果に依る。独立した照合は無い。
- ADR 0003 は `9507cd5` で、4.1 と 6 章の全文、他の章の password・target を含む行を読んだ。
- 共通の実装（#47・#48）が、初回の登録の `input` の `password` 型を断る guard を持つかは確かめていない（仕様の 10 章 U-9）。

### 検証

- 実施: 試験条件の ID（50 行）の重複が無い事、表の列数、`failed` の `reason` の語（8 種）が 5.6 に在る事、`git diff --check`。どれも不一致は無かった。
- 未実施: build・test（文書だけの変更）、実機、mermaid の描画、第 4 版の独立した点検、Sam のレビュー、9.3 の #45 の行番号と `impl-45`（`0a0a151`）の再照合。

### 未決（仕様の 10.3 に在る。この改訂は決めていない）

- OTP（2FA）の入力の扱い、organization・repository への制限、Token の期限、`http` の instance への password の送信、対応する版の下限、Token の名前、発行の後に断った時に残る Token の削除、PAT である事の印、scope の組。

### 残作業・阻害要因

- push・PR は指示で禁じられているので、していない。Sam・Board の指示を待つ。
- 第 4 版の【提案】は、本人の合意も Sam のレビューも無い。
- #107・#45・#102 への固定 SHA の引渡しはしていない。

### 再開の手順

1. `cd repo/spec-99-direct-pat && git status -sb && git log --oneline -3` で、`2285aa3` とこの追記の commit が在る事を確かめる。
2. `check_messages` で Board・Sam の返信を読む。指摘が在れば仕様を直して版を上げる。
3. push と PR の指示が来たら、ADR 0003（PR #173）が `develop` に入ったかを確かめ、冒頭の「ADR 0003 は … `origin/develop` には無い」の文を現状に合わせてから出す。
