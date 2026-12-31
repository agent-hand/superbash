# 共通 OAuth 認可フロー 詳細仕様書

> **優先（2026-12-31、#145）**: 資格情報の管理キーは、[ADR 0001](../adr/0001-credential-connection-source-key.md) と [credential-key.md](./credential-key.md) を優先する。この文書に次の記述が在る場合、それは決定の前の履歴であり、現行の契約ではない。(1) 保存キーに対象の軸を足す記述（`targetKey`、`targetBinding` の `targetArg` による保存先の選択、`(scopeId, credentialRef, targetKey)` の 3 軸）。(2) header が無い時に MCP セッション単位の scope（`session:<MCP セッション ID>`）へ fallback する記述。該当する行は credential-key.md の 4.1 節の一覧に在る。この注記の他に、この文書の本文は変えていない。

- 状態: 第 8 版（指示 `bb-w6rjub` は、第 7 版 commit `0cca90b6772f426a6ac7f82e2e195c4facbecfd0` の正本 6.10・7.5 を「Sam技術レビューとして承認」と書く。本人の承認では無い。第 8 版は、同じ指示による、#89 との I/F の矛盾をなくす文面の修正である。直した所は 2.12 に書いた。第 8 版そのものの承認は受けていない。第 6 版は commit `8fc2809a01620861a342ffffa686fc5ebbf1dc1c` である。第 7 版は指示 `bb-458x1i`（S06 の最終レビュー）により直した。直した所は 2.11 に書いた。正本は 6.10 系（6.10.1〜6.10.14）と 7.5 だけである。第 3 版は commit `f99de419219c34b738148540dc12efa98c00b9d8`、第 4 版は commit `828b22c88b839a68d898612324e8b61fddaee2bf`、第 5 版は commit `56aa03ad136d27a0432760b78e55de5078fb4f8a` である。第 4 版は指示 `bb-otbcvv` と `bb-lqe6po` により、第 5 版は指示 `bb-iezway` により、第 6 版は指示 `bb-ih0su2` と `bb-4u124j` により直した。直した所は 2.7・2.8・2.9・2.10 に書いた。第 2 版は PR #91 の Sam のレビュー [issuecomment-8224497350](https://github.com/agent-hand/superbash/pull/91#issuecomment-8224497350) を、第 3 版は指示 `bb-1qrx0a`（#88 の本文の 2026-12-30 23:53〜23:54 の本人指示）、指示 `bb-fzi71c`（同 23:56 の本人の発言）、指示 `bb-sjngp8`（#88 の本文の節「2026-12-30 23:56 本人指摘・12/31 00:01 Sam設計案（最新）」と #89 の図 `68cdffa`）、指示 `bb-8g6fi5`（#88 の本文の先頭の節「2026-12-31 00:04 本人訂正（最優先）」と #89 の図 `ebb9795`）、指示 `bb-qrxgq0`（本人 2026-12-31 00:10 の指示と #89 の図 `c57601e`）を反映した。第 2 版で直した所は 2.5 の末尾、第 3 版で直した所は 2.6 の末尾に書いた。5 章以降は全て作成者の提案。第 3 版は、提案を不変部分と未決部分に分けた（5.6）。個別 command との協調による登録の具体形は 6.10 に書いた。既存案との差分は 6.10.6、未実証の事項は 6.10.7、決めていない事は 6.10.8 に分けた。6.1〜6.9 と 7.1〜7.4、9 章の Q2・Q6 は履歴で、実装とテストの条件では無い（2.11 の S21））
- Issue: [#88](https://github.com/agent-hand/superbash/issues/88)（一覧 #80 の項目 5。実装は #50）
- 基点: `develop` の `e4c2e3f`（この文書の「現行」は、branch `docs/88-oauth-spec` の worktree でコードを読んだ結果）
- この文書は仕様書だけで、コード・テスト・配備の変更を含まない。
- #50 の実装は、この文書を Sam が承認した後だけ行う。

## 0. 記述の区分

#81 の仕様書 `docs/specs/credential-register-tool.md` と同じ区分を使う。区分の無い文は説明で、要件では無い。

| 区分 | 意味 | 実装・テストの条件にできるか |
|---|---|---|
| 【合意】 | #88 の本文が「本人指示」「本人訂正」「確認済み」と書いている内容（2.1 の G 番号）、PR #91 の Sam のレビューが本人の指示・否定として書いている内容（2.5 の G5・G6）、および #88 の本文の 2026-12-30 23:53 から 2026-12-31 00:04 までの本人の指示・指摘・訂正（2.6 の G7〜G10。ただし G8 のうち相対 path の宣言の部分は、#88 の本文の今の版が撤回と書くので、要件にしない）、および指示 `bb-qrxgq0` が書く 2026-12-31 00:10 の本人の指示（2.6 の G11）。 | できる |
| 【Issue 記録】 | 既存の Issue の本文にはあるが、本人の直接の合意を確認できていない内容（2.2 の I 番号）。未確定。 | できない |
| 【現行】 | 基点のコードがそうなっている、という事実。確定を意味しない。 | できない |
| 【提案】 | 作成者の案。未承認。 | Sam の承認の後だけ |

## 1. 対象範囲

### 1.1 対象

共通 OAuth 認可フローについて、どこに・何を・どの順に入れるかを決める（#88 の S01〜S04）。

### 1.2 対象外（#88 の本文による）

- 個別 provider の実装、実認可、鍵、本番の配備
- 個別の GitHub App 認証（#46）。共通機能の構成要件にも終了条件にもしない。
- コードとテストコードの実装（#50）
- 接続の認証。共通 OAuth に混ぜない（2.1 の G3）。
- 利用者が Token を手入力する登録。禁止で、fallback としても作らない（2.6 の G7・G8）。
- Gitea の個別の実装。この文書に出る Gitea は例である（2.6 の G8）。

## 2. 根拠

作成者は、本人の会話の原文を見ていない。2.1 は #88 の本文（Sam が書いた物）の引用である。

### 2.1 本人の合意（#88 の本文の記載）

| 番号 | 日時（JST） | 内容（#88 の本文の記載） |
|---|---|---|
| G1 | 2026-12-25 22:52〜22:54 | 標準 OAuth の開始を Superbash 共通側で扱う方向は確認済み。 |
| G2 | 2026-12-25 22:52〜22:54 | 公式認可画面を利用する方向は確認済み。 |
| G3 | 2026-12-30 23:30（本人訂正。旧記載に優先） | 資格情報の配置をコマンド責務としない。接続元毎（明示された project 共有を含む）の資格情報管理・配置・取得は共通側の責務。コマンド側は必要な資格情報を宣言し、共通側から渡された資格情報を利用する。具体的な保管先・識別・共有・受渡し I/F は対応する仕様で確定し、共通 OAuth に接続認証を混ぜない。 |
| G4 | 2026-12-30 23:17（本人指示） | #88 は、どこにどう何を入れるかを決める仕様作成の Issue で、Sam がレビューする。 |

#88 の本文が、合意で無いと書いている物: token 交換を含む具体 I/F、callback の経路、処理単位。これらは #88 で仕様化する対象で、新規仕様を本人合意として扱わない。

G1・G2 は「方向」の確認である。具体形は含まない。

### 2.2 既存の Issue 記録（未確定。本人の合意として扱わない）

| 番号 | 所在 | 記載の内容 |
|---|---|---|
| I1 | #50 の本文「責務」 | 認可方式を manifest で宣言する。Superbash 側で標準認可コードフローの開始、callback、state/PKCE 検証、token 交換、期限/取消/結果の扱いを完結させる。 |
| I2 | #50 の本文「責務」 | コマンドに `beginRegistration` 等の独自開始メソッドを要求しない。 |
| I3 | #50 の本文「責務」 | client 設定・秘密はサーバー側の管理済み参照で、manifest に実値を入れない。 |
| I4 | #50 の本文「責務」 | GitHub App の公式インストール／repo 選択ページへの遷移も宣言的に扱う。provider 固有の認可情報検証/配置は、対象 module の register へ委譲する。 |
| I5 | #50 の本文「タスク」 | 親の共通 manifest の authorization 型を入力に、接続と対象を固定した短命認可要求・URL を生成する。許可済み HTTPS 先・redirect URI を検証する。 |
| I6 | #50 の本文「タスク」 | callback、state/PKCE、code 交換、credential 値の安全な受渡しを一箇所に集約し、#47 の固定登録入口に引き渡す。モデル/チャット/log へ返さない。 |
| I7 | #50 の本文「タスク」 | 合成 OAuth server で成功、取消、期限、state 不一致、別接続、redirect 不正を検証する。App 側は #48、URL Mode は別子。 |
| I8 | #81 の仕様書 2.2 の I4（#43・#47 の本文） | 宣言の方式は `form` と `authorization` の 2 つ。具体型は GO で固定する。 |

#50 の本文は、自分の責務・方式を「旧案」とし、具体的な処理の配置・I/F、token 交換等の責務範囲は #88 で確定する、承認されていない記述を実装条件にしない、と書いている。

### 2.3 #81 の仕様書との関係

- `docs/specs/credential-register-tool.md` の冒頭の状態の行は「草案・第 3 版…承認済みでは無い」のままである（1 章より前の 3 行目）。承認は PR #86 のコメントで行われた、と `docs/handoff.md` の #81 の節が記録している。文書の中の表記は直っていない。
- #81 の仕様書の【合意】R1 は「コマンド側が manifest と、登録・配置・実行の専用メソッドを持つ」（2026-12-25 21:18）。この文書の G3（2026-12-30 23:30）は「資格情報の配置をコマンド責務としない」で、「旧記載に優先」と書かれている。配置の責務について 2 つは一致しない。この文書は G3 を採る。#81 の仕様書の側をどう直すかは、この文書の対象では無い（4 章の D6）。

### 2.4 ADR

repo の中に ADR という名前の文書は無い（git の管理下の file の名前を `adr` で探して 0 件）。

### 2.5 PR #91 の Sam のレビューの記載（第 2 版で足した根拠）

出所は、PR #91 の Sam のレビュー（issuecomment-8224497350）と、Sam が作った #89 の図 `docs/specs/credential-sequence.md` である。図の commit は、レビューが `1cce9999094967d9d61832920d62aa514c2bc46f` を、指示 `bb-a5y9ne` が最新として `397b612344d9ab92693f4317960cc4ca6b25065a`（branch `docs/89-credential-interface-spec`）を挙げる。作成者が読んだのは後者だけである。作成者は本人の会話の原文を見ていない。

| 番号 | 扱い | 内容（レビューと図の記載） |
|---|---|---|
| G5 | 【合意】（レビューの記載） | 本人 2026-12-30 23:42「register_commond がトリガー」。登録の起点は `register_command`（現行のコードでは `register_tool` の名前）。 |
| G6 | 【合意】（レビューの記載） | app-only の visibility の metadata の指定は、本人が 2026-12-30 に否定済み。`visibility: ["app"]` を契約・要件にしない。UI から呼ばれる処理と、MCP の公開・可視性の制御を混同しない。 |
| S1 | Sam の設計（#89 のレビューの対象。本人の合意では無い） | 共通側の資格情報の管理の入口は `CredentialManager.put(scopeId, credentialRef, targetKey, values)`。手入力の登録と OAuth の取得の結果は同じ入口へ渡る。`scopeId` は、header `X-Superbash-Project` があれば project の単位、無ければ Superbash が発行した MCP の session ID の単位。 |
| S2 | Sam のレビューの指示 | callback の URI は、client の設定に登録した `redirect_uri` として持ち、開始と交換で同じ値を使う。待ち受けの host から外向きの URL を推測しない。client の設定は本体の既存の state の根の側の明示の参照で、実値を manifest に置かない。開始の前の検査は、構文・必須の設定・一致まで（到達の実測は配備ごと。指示 `bb-a5y9ne`）。 |
| S3 | Sam のレビューの指示 | 600 秒・64 件・30 秒などは内部の技術上の候補で、本人の合意として扱わない。固定値・新しい上限を利用者の I/F の要件として増やさない。合成の試験は、短くできる・注入できる時間で行う。 |

第 2 版で直した所:

1. 起点と順序: `register_command` → 共通 App → `authorize_start`・`authorize_result` の順を書いた（5.5、7.2、7.4、T-01）。引渡しの先を #89 の `put` にした（6.7）。header の無い接続を一律に `scope_unbound` で断る案を撤回し、session の単位にした。型に合わない header は断る（6.2、6.3、6.9、T-07・T-08）。
2. `visibility: ["app"]` を要件から外した（5.4、5.5、6.2、6.3、T-18）。
3. `redirect_uri` を client の設定の明示の値にした。待ち受けからの推測を止めた（6.5 の P-CB-6、6.8、6.9、T-15・T-23、9 章の Q3）。
4. 600 秒・64 件・30 秒・64 KiB を要件から外した。記録の数の上限と `busy` を削った（6.4、6.6、6.9、T-04・T-15・T-22、9 章の Q6）。
5. 手入力と OAuth の結果が同じ管理の入口へ入る事を書いた（6.7、7.3）。

### 2.6 2026-12-30 23:53 から 2026-12-31 00:10 までの本人の指示・発言・訂正（第 3 版で足した根拠）

出所は 7 つである。(a) #88 の本文の節「2026-12-30 23:53〜23:54 本人指示」（Sam が書いた物。作成者が第 3 版の作業の初めに読んだ時は、本文の先頭にあり、題に「（最新）」が付いていた）。(b) 指示 `bb-1qrx0a`。(c) 指示 `bb-fzi71c`。(d) Sam が作った #89 の図 `docs/specs/credential-sequence.md` の commit `db5490b197d3c77775400e451a12559060d3479e`（作成者はこの版を読んだ）。(e) 指示 `bb-sjngp8` と、それが指す #88 の本文の節「2026-12-30 23:56 本人指摘・12/31 00:01 Sam設計案（最新）」、および #89 の図の commit `68cdffa2a56bf0f5a1f0d811296dfb975b39efb1`。(f) 指示 `bb-8g6fi5` と、それが指す #88 の本文の先頭の節「2026-12-31 00:04 本人訂正（最優先）」、および #89 の図の commit `ebb9795eeda5e037fcce291cea23cc7c23c5168f`（作成者はこの版の全文を読んだ）。(g) 指示 `bb-qrxgq0` と、#89 の図の commit `c57601eda14d82d72f98081b094df5249e3f3d63`（作成者はこの版の全文を読んだ。この文書が図として引くのは、断りの無い限りこの版である）。#88 の本文に 2026-12-31 00:10 の節は、作成者が読んだ時（本文の更新の時刻 2026-12-30T15:05:29Z）には無い。作成者は本人の会話の原文を見ていない。

| 番号 | 扱い | 内容 |
|---|---|---|
| G7 | 【合意】（#88 の本文の記載） | Token をユーザーが手入力する方式は禁止。 |
| G8 | 【合意】（#88 の本文の記載。相対 path の部分は下の S6・G9 により要件にしない） | 初回画面の入力定義（例: Gitea URL）と、資格情報の取得方式の宣言は別。入力 URL から宣言された相対認可パス／交換パスを解決できる共通 OAuth 方式、対象インスタンスに対応する OAuth client 設定の参照を具体化する。Client ID/redirect URI の事前登録が必要で、未設定時に Token 入力へ fallback しない。Gitea は例示であり、個別 provider の実装は対象外。 |
| H1 | 本人の発言（指示 `bb-fzi71c` の記載。23:56。問いの形で、確定した指示では無い） | 「個々の細かい差分をコマンド側の知識としてコマンド側に持たせたうえで、superbashの共通基盤は都度コマンドと協調して動く仕様が必要なんじゃないの？」 |
| S4 | Sam の指示（`bb-1qrx0a`） | 共通 OAuth は、絶対の endpoint だけで無く、宣言の `baseUrlField` と相対の `authorization_path`・`token_path` で、入力した URL に同一 origin で解決する。client は、対象の instance の登録済みの OAuth Application の設定を参照する。開始の I/F は `uri` と初期設定の `values`（Token は不可）。認可の結果から共通の `put` へ渡す。client が未設定の時は誤りで、手入力の Token への fallback は不可。 |
| S5 | Sam の設計（#89 の図 `db5490b`。#89 のレビューの対象） | 宣言の例は、`register.screen.fields`（初回画面の項目）と `register.authorization`（取得の定義）を分ける。相対の形の例は `baseUrlField`・`authorization_path`・`token_path`・`client`。開始は `authorize_start({uri, values})`。`register_submit` は「手入力を許された設定・素材のみ」。 |
| S6 | Sam の指示（`bb-fzi71c`。S4 より後） | 宣言だけで全 provider の差分を共通側に実装する旧案は確定しない。共通フローが個別 command 側の登録処理を共通 I/F で呼び出し、次のアクション・認可結果処理を協調する方向を、Sam と本人が検討中。旧相対パス宣言だけを確定要件化しない。既存の初期画面・Token 手入力禁止・共通保存・認可遷移/結果受領等の不変部分を整理する。認可差分の細部は未決として保全する。#50 は実装しない。 |
| G9 | 【合意】（#88 の本文の節「2026-12-30 23:56 本人指摘・12/31 00:01 Sam設計案（最新）」の記載。この節は本人の指摘と Sam の設計案を並べて書き、作成者は境を本文から分けられない。右は、設計案の I/F の名前を除いた部分） | 個々のサービス固有の差分は個別コマンド側の知識・処理とし、Superbash共通基盤は共通I/Fを通じて都度協調する。旧「宣言だけで全取得処理を共通側で完結し、個別処理は呼ばない」案を撤回する。初回画面の入力定義・Tokenのユーザー手入力禁止・資格情報の接続元単位の保存/配置は共通側を維持。個別コマンドに保管先を選ばせない。 |
| S7 | Sam の設計案（指示 `bb-sjngp8`、#89 の図 `68cdffa`、#88 の本文の同じ節。型・名前と認可結果受領の具体経路はレビューの対象。呼び方の部分は下の G10・S8 が直した） | 共通側が個別 handler の `beginRegistration(input)`・`completeRegistration(result, context)` を呼び、次の操作・取得結果を協調して処理する。 |
| G10 | 【合意】（#88 の本文の先頭の節「2026-12-31 00:04 本人訂正（最優先）」の記載） | 個別コマンドの実行コードの直読みは禁止。共通基盤がhandlerのファイルパスを指定して直接load/import/requireしない。既存のコマンド実行境界を通じて登録用操作を要求し、個別コード側で処理する設計。具体的な呼出し形式はレビュー対象。3コマンド個別の定義追加は本人の「まて」により保留中。 |
| S8 | Sam の設計案（指示 `bb-8g6fi5`、#89 の図 `ebb9795`。固定 I/F の名前・型はレビューの対象。具体の呼出し方式は未決） | 図の順序: 画面は `register_submit({uri, values})` で登録を始める。共通側は「コマンド実行I/F」で個別コマンドへ `beginRegistration(input)` を求め、`RegistrationStep`（`authorize` は `url` と `context`、`completed` は `credentials`、`failed` は `reason`）を受ける。`authorize` の間、共通側が画面へ次の操作を渡し、認可の戻り値を共通の受領経路で受け、`completeRegistration(result, context)` を求める。成功した時だけ、共通側が `CredentialManager` の `put(scopeId, credentialRef, targetKey, credentialValues)` を呼ぶ。manifest に実行コードの file path・module 参照は書かない。登録操作は MCP クライアントやモデルから直接呼ぶ公開ツールでは無い。固有の認可先、必要な登録済み OAuth Application の情報、サービスごとの処理は handler が持つ。共通側は途中状態を登録処理に結び付けて持ち、共通の画面・遷移・結果受領を行う。context や秘密を MCP クライアントへ返さない。個別コマンドに browser や Host を直接制御させず、保存先も渡さない。認可結果・状態の検証と安全な引渡し、browser・Host・callback の具体的な経路は #88 で具体化する。宣言の例の項目は `credentialRef`・`targetFields`・`screen` である。 |
| G11 | 【合意】（指示 `bb-qrxgq0` の記載。本人 2026-12-31 00:10。#88 の本文には、作成者が読んだ時は無い） | 「ちゃんと包括した現実的な仕様に落とせ」。具体の I/F を含まない。 |
| S9 | Sam の設計案（指示 `bb-qrxgq0`、#89 の図 `c57601e`。図は自分を「具体的な設計案であり、未実証の接合を完成済みまたはADR合意済みとはしない」と書く。本人の合意では無い） | 現行のコードと 3 つのサービスの認可経路を照合した設計案である。個別の処理は、既存の manifest の `register.submit.command` が指す登録の葉を既存の Runner で起動し、stdin の 1 行の JSON（`op` が `begin`・`resume`）で求め、stdout の 1 行の JSON（`RegistrationStep`。`kind` は `interaction`・`pending`・`completed`・`failed`）を Server の中だけで解釈する。画面は `register_submit({uri, values})` で始め、`register_status({registrationId})` で状態を取る。結果は `{registrationId, status, action?}` である。認可の型は 2 つで、callback 型（Gitea、GitHub。GitHub は install の後に利用者の認可がある）と、完了を照会する型（npm。`doneUrl` を照会し、callback は来ない）である。callback は、対象の OAuth App に前もって登録した Superbash の HTTP の endpoint で受ける（候補 `GET /credential/callback`。現行は未実装）。登録 ID と `state` は Server が発行し、callback の状態は使い捨てである。provider への HTTP、認可 URL の構成、client 情報の解決、認可結果の取得と検証（PKCE など）は個別の側である。保存・配置・検索は Server の `CredentialManager` だけが行う。Token の手入力欄は廃止する。図の 8 章は、確定前の実証条件を挙げる。図は Gitea・GitHub・npm の定義案と内部の順序も書くが、この文書は写さない。 |

相対 path の宣言（S4・S5）について、#88 の本文の今の版は「旧相対パス宣言のみの方法は上記最新指摘により撤回」と書く。G8 の右の文は、作成者が第 3 版の作業の初めに読んだ時の #88 の本文の文である。この文書は相対 path の宣言を要件にしない（扱いは 6.1.1）。

S7 と S8 は、個別の処理の呼び方で違う。この文書は後の G10・S8 を採る。共通側は command 側の code を load・import・require しない。登録操作は既存の command 実行境界で求める。G10 は、具体的な呼出し形式をレビューの対象と書く。

S8 と S9 は、呼出し方式の具体さと、開始・交換の分担で違う。この文書は後の S9 を採り、共通の側の具体形を 6.10 に書く。S9 は Sam の設計案で、本人の合意では無い。G11 は具体の I/F を含まない。

第 3 版で直した所:

1. 提案を、不変部分と未決部分に分けた（5.6）。未決としていた事項の今の扱いは、5.6 の末尾の表に書いた。
2. Token の手入力の禁止と、fallback をしない事を入れた（1.2、6.1 の P-DEC-7、6.7、6.8、7 章、8 章）。
3. 開始の入力に、初期画面の `values` を足した（6.2 の P-ST-2）。
4. 認可の差分の決め方の候補を並べた（6.1.1）。どれも確定しない。未確定事項を足した（9 章）。
5. 個別 command との協調による登録の具体形を書いた（6.10）。共通側は command 側の code を load・import・require しない（G10）。登録の葉を既存の Runner で起動し、stdin の操作と stdout の結果でやり取りする（S9）。callback 型と照会型、登録の状態、callback の到達と `state` の管理を書いた。
6. 既存案との差分（6.10.6）、未実証の事項（6.10.7）、決めていない事（6.10.8）を分けた。
7. 責務の表（7.5）、テスト条件（8 章の T-26 以降）、未確定事項（9 章）、必要な変更（10 章）を 6.10 に合わせた。
8. Gitea・GitHub・npm の個別の定義と実装は足していない。

### 2.7 2026-12-31 00:22 の本人の指摘と、指示 `bb-otbcvv`（第 4 版で足した根拠）

出所は 3 つである。(a) 指示 `bb-otbcvv`（bantou-board の中継。送り主は `sam-http`）。(b) #88 の本文の先頭の節「2026-12-31 00:22 本人指摘（最新）」。(c) #89 の図の commit `8d3ef6cc3125dfc516814b2b32efd65d9a2f29c1`（作成者はこの版の全文を読んだ）。作成者は本人の会話の原文を見ていない。作成者は、図が引く Gitea の公式実装（`grant.tmpl`）と公式仕様の頁を読んでいない。

| 番号 | 区分 | 記載 |
|---|---|---|
| G12 | 【合意】（#88 の本文の節「2026-12-31 00:22 本人指摘（最新）」の記載） | Gitea公式OAuth認可画面はscopeの表示と承認/取消のみで個別scope選択はない。本人指摘によりサービス固有の権限候補・選択値の検証・認可URL生成は個別コマンドの責務とする。共通側は個別コマンドから返された追加入力画面の定義を共通HTMLに変換し、選択結果を登録処理のstepへ返す。具体的なscope候補、org限定、実機の対応は未決・未検証。実装指示ではない。 |
| S10 | Sam の設計案（指示 `bb-otbcvv`、#89 の図 `8d3ef6c`。本人の合意では無い） | 図 `8d3ef6c` は、図 `c57601e`（S9）に次を足した。結果 `RegistrationStep` に、`kind` が `input` の物（`screen` は `title` と `fields`、`context`）。`resume` の `event` に、`type` が `input` の物（`values`）。項目の型 `InputField`（`name`、`label`、`type` は `text`・`select`・`multiselect`、`required`、`options`）。個別コマンドが追加選択入力を要求した場合、Serverは返却された項目定義を共通HTMLへ変換して画面URIを返す。UIは同じ共通App内で表示し、`register_submit({registrationId,stepId,values})` でその入力結果を返す。Serverは登録ID・stepId・入力候補の一致を検証し、個別コマンドに継続操作として渡す。個別コマンド固有の選択肢・権限判定をServerへ組み込まない。図の Gitea の例は、scope を省略せず明示して認可 URL を組み立てると書き、必要 scope と実機の対応範囲は未検証、org 単位で限定するかどうかは別論点と書く。 |
| S11 | Sam の指示（指示 `bb-otbcvv`） | 個別コマンド固有のscope要求・候補の選択/検証を追加inputステップで処理し、共通側は表示/入力受領/step相関を担当する。既存callback/pollと両立。scope省略が全アクセスになり得るので明示指定を個別責務とする。具体scope/org限定未決。#89 P-18のresumeにServer発行state情報と個別contextを区別する指摘も妥当、型に反映。旧6.1〜6.9は旧案であることを明示、実装条件に混ぜない。仕様・テスト条件のみ再提出、製品実装なし。 |

図の 2 つの版の差分（`git diff c57601e 8d3ef6c`）は、冒頭の文、2 章の図の loop、2.1 の 1 項、3 章の型、4 章の Gitea の例、8 章の 1 項である。6.10 が S9 として引く記載のうち、差分に出ない所は 2 つの版で同じである。

S11 の「#89 P-18」が指す物を、作成者は確かめていない。図 `8d3ef6c` の 3 章の型の `resume` の `context` は `unknown` のままで、Server が発行した値の項目を持たない。この文書は、区別を P-HK-5 に書いた。後の図 `d1a1a17` は、型に項目 `start` を足した（2.8 の S12）。

第 3 版（commit `f99de41`）から直した所:

1. 追加の入力を足した（6.10.9、P-HK-22〜P-HK-27。P-HK-5・P-HK-6・P-HK-11・P-HK-16・P-HK-17・P-HK-19・P-HK-21 を直した）。
2. `resume` の入力で、本体が発行した値（`start`）と、個別の側の `context` を分けた（P-HK-5）。`state` は葉の起動のたびに新しく作る（P-HK-17）。
3. 6.1〜6.9 と 7.1〜7.4 の見出しに【旧案】と書き、注を直した。6.10 が旧案から引き継ぐ項目を 6.10.10 に並べた。T-01〜T-25 は旧案の試験である。
4. 試験 T-40〜T-44 を足した。6.10.7 に 1 項、6.10.8 に 4 項を足した。
5. 具体の権限の候補と、組織の単位の限定は決めていない。Gitea・GitHub・npm の個別の定義と実装は足していない。

### 2.8 2026-12-31 00:25 の本人の指示と、指示 `bb-lqe6po`（第 4 版で足した根拠）

出所は 3 つである。(a) 指示 `bb-lqe6po`（bantou-board の中継。送り主は `sam-http`）。(b) #88 の本文の先頭の節「2026-12-31 00:25 本人指示（最新）」。(c) #89 の図の commit `d1a1a173b02cbbefcb3edc724b289b53e175cad1`。作成者は、図 `8d3ef6c` からの差分の全てと、この版の 2.1・3 章・8 章を読んだ。作成者は本人の会話の原文を見ていない。作成者は、図が引く GitHub と npm の公式の頁を読んでいない。

| 番号 | 区分 | 記載 |
|---|---|---|
| G13 | 【合意】（#88 の本文の節「2026-12-31 00:25 本人指示（最新）」の記載。この節は、本人の指示の引用と、Sam の図の整理を並べて書く。かぎ括弧の中が引用である） | 「今のGiteaでの設計をベースにgithubとnpmも見直して」。GitHub Appの権限構成と公式org/repo選択、npm Webログインの短命セッションTokenとGranular Tokenの発行（別の認証・2FAと安全な受渡し経路の検証が必要）を区別する。個別providerの処理は本体に入れず、共通側は追加入力・callback/poll・共通保存を扱う。実装・実認可は未検証、個別providerの実装指示ではない。 |
| S12 | Sam の設計案（指示 `bb-lqe6po`、#89 の図 `d1a1a17`。本人の合意では無い） | 図 `d1a1a17` は、図 `8d3ef6c`（S10）から次を変えた。型の `resume` に、省ける項目 `start`（`StartContext`）を足した。「複数callbackが必要な場合はServer発行の新しいstate/callback情報を resume.start に保持し、個別contextと混ぜない。」GitHub の例: 個別コマンドが利用機能の選択候補を `input` で返し、選択機能が App の権限構成で実現可能かを検証する。GitHub Appの権限カテゴリはApp登録時にApp所有者が定義する。対象の account・organization・repo の選択と権限の承認は GitHub の公式の画面で行い、Superbashで同じ入力画面を作り直さない。共通画面の選択だけでToken権限が変わるとはしない。既存repo選択と新規repo作成の権限の関係も未検証。npm の例: 個別コマンドが対象と登録方式の候補を `input` で返す。Web ログイン型は照会で進む。`npm login` で発行されるのは2時間のセッションTokenであり、package単位に制限されたGranular Tokenではない。対象package/scope選択はSuperbashでの使用範囲の制御にしかならず、Token自体がその範囲に狭まるとはみなさない。登録成功と2FAが必要な後続publish成功は別。Granular Token 型は、生成結果をSuperbashへ手入力させず自動受渡しできる公式経路は未確認で、安全な認証経路が確定し実証されるまでこの方式を登録可能扱いしない。実際のnpm認可・token発行・直接publish試験は行っていない。 |
| S13 | Sam の指示（指示 `bb-lqe6po`） | 最新図 d1a1a173b02cbbefcb3edc724b289b53e175cad1。GitHub/npm個別例はSamが見直し済。共通input/callback/pollを維持、個別の取得方式と公式画面の差を本体に組み込まない。npm Webログイン短命TokenとGranular Token発行は別、安全な追加認証経路未成立で登録成功扱いしない。具体provider実装を足さず共通I/F・未検証条件に最新図を参照して固定SHA再提出。 |

図の 2 つの版の差分（`git diff 8d3ef6c d1a1a17`）は、冒頭の文、3 章の型の `resume` の 1 行と `context` の項、5 章の GitHub の例、6 章の npm の例である。2 章の図、2.1、8 章は 2 つの版で同じである。

指示 `bb-lqe6po` により直した所:

1. `resume` で本体が発行した値を渡す項目の名前を、図の型に合わせて `start` にした（P-HK-5）。
2. 個別の取得方式と公式の画面の差を本体に入れない事を書いた（6.10.11、P-HK-28・P-HK-29）。試験 T-45 を足した。
3. 6.10.7 に、npm と GitHub の未実証の事項を 2 項足した。
4. 共通の I/F（`input`・callback・照会）は変えていない。Gitea・GitHub・npm の個別の定義と実装は足していない。

### 2.9 2026-12-31 00:31 の本人の訂正と、指示 `bb-iezway`（第 5 版で足した根拠）

出所は 3 つである。(a) 指示 `bb-iezway`（bantou-board の中継。送り主は `sam-http`）。(b) #88 の本文の先頭の節「2026-12-31 00:31 本人訂正（最新）」。(c) #89 の図の commit `835a434269b55741f3513cdfaa2cfb51a7ff5f33`（file の blob は `bd49537e817c76ec3088c77999a6f6835db18581`）。作成者は、図 `d1a1a17` からの差分の全てを読んだ。作成者は本人の会話の原文を見ていない。作成者は、Bantou の PR #212 とその file（`docs/design/mcp-apps-host.md`、`mcp-app-host.ts`）を読んでいない。下の PR #212 についての記載は、#88 の本文と図の記載を引いた物である。

| 番号 | 区分 | 記載 |
|---|---|---|
| G14 | 【合意】（#88 の本文の節「2026-12-31 00:31 本人訂正（最新）」の記載。この節は、本人の訂正と Sam の整理を並べて書き、作成者は境を本文から分けられない） | Gitea・GitHub・npmすべてBantouの認可用WebView前提。npmだけ外部ブラウザにしない。ログイン先行、完了は型に応じcallbackまたはpollで自動検知し、HostがWebViewを閉じ共通Appへ復帰する。利用者に認可以降の手動操作を委ねない。BantouのPR #212のHostは現状open-linkを既定ブラウザへ送る実装であり、認可用WebViewの正規開閉と完了連携を実機で検証する必要がある。現在実装済みとは扱わず、既定ブラウザへの勝手な代替をしない。Bantou製品実装変更指示ではない。 |
| S14 | Sam の設計案（指示 `bb-iezway`、#89 の図 `835a434`。本人の合意では無い） | 図 `835a434` は、図 `d1a1a17`（S12）から次を変えた。順序の図に「Bantou認可WebView」を足し、共通 App は「Hostに公式認可URLの表示を要求」し、「認可完了を確認後、Hostが認可WebViewを閉じて共通Appを次画面へ進める」。「Gitea・GitHub・npmともにBantou Hostの認可用WebViewで公式ページを開く前提」。認可完了をServer側のcallback／pollで確認したらHostの制御で認可WebViewを閉じ、共通Appを自動で次画面へ進める。他のWebサイトへの移動やTokenの手入力を利用者へ委ねない。認可用WebViewはMCP App自身のsandbox iframeとは別。MCP Apps標準の `app.openLink({url})` は一般的に外部ブラウザを開く要求で、WebViewを閉じるI/Fは保証しない。Bantouの Host PR #212 の docs/design/mcp-apps-host.md と mcp-app-host.ts は現時点で既定browserを開く契約（openExternal）であり、本人のWebView設計と食い違う。Bantou側の正規WebView開閉I/F、認可完了の連携、各providerのWebView対応を確認/実証してから確定する。現行openLinkで既にできるとは扱わず、既定ブラウザを勝手な代替にしない。callback の戻り先は、実環境の認可WebViewから到達可能な endpoint とする。callback応答は秘密の無い共通応答に限り、App側はstatusで完了を知る。利用者による手動復帰を成功条件にしない。npm の例: 先に `POST /-/v1/login` で照会を待つ `interaction` を返し、ログイン完了をServerが検知後、Hostは認可WebViewを閉じ、共通Appが次の個別コマンド由来の入力画面へ自動で移行する。実証の条件: 実Bantou Hostの認可WebView開閉、実WebViewからのcallback到達・npm poll完了で自動復帰が成立する。現在のHost契約との違いも解消し、3providerの公式画面を実際に検証する。 |
| S15 | Sam の指示（指示 `bb-iezway`） | Gitea/GitHub/npm全てBantouの認可用WebView前提、外部既定browserへの代替はしない。npmログイン先行、callback/poll完了検知でHostがWebViewを閉じ共通Appに自動復帰。Bantou PR212現行 docs/design/mcp-apps-host.md とmcp-app-host.ts は既定browser openExternalで食い違い、HostのWebView開閉/復帰は実証条件。#89図のff-only/参照、#88/#89共通仕様・未検証条件の該当箇所のみ反映し固定SHA再提出。Bantou/個別provider/製品の実装指示はなし。 |

図の 2 つの版の差分（`git diff d1a1a17 835a434`）は、冒頭の文、順序の図（参加者と 3 行と注 1 つ）、画面と Host の項 2 つ、callback の戻り先の項、npm の例の図と説明、実証の条件の 1 項である。3 章の型は差分に出ない。

指示 `bb-iezway` により直した所:

1. 認可の公式の画面を Bantou の Host の認可用の WebView で開く前提を書いた（6.10.12、P-HK-30〜P-HK-32）。P-HK-12 の「SDK の `openLink` で Host に開かせる」を直した。
2. 5.6 の N5、6.10.1 の callback 型の行、7.5 の表を、WebView の前提に合わせた。
3. 6.10.7 に 11（Host の WebView の開閉と復帰、Bantou の PR #212 の現行との食い違い）を足し、2・3 を直した。6.10.8 に 15 を足した。試験 T-46 を足した。9 章の Q5・Q9、10 章を合わせた。
4. 5.4・5.5 の「利用者の browser」と `ui/open-link` の記載、6.1〜6.9・7.1〜7.4（旧案）の同じ記載は、第 2 版の案のまま残した。一致しない所は 6.10.12 を採る。
5. #89 の図は参照しただけで、この branch へ取り込んでいない。共通の I/F（`begin`・`resume`、`input`・callback・照会）は変えていない。Bantou・個別の provider・製品の実装は足していない。

### 2.10 2026-12-31 00:36 の本人の指示、00:38 の Sam の技術決定と、指示 `bb-ih0su2`・`bb-4u124j`（第 6 版で足した根拠）

出所は 6 つである。(a) 指示 `bb-ih0su2`（bantou-board の中継。送り主は `sam-http`）。(b) #88 の本文の節「2026-12-31 00:36 本人指示（最新）」。(c) #89 の図の commit `213b38d1d37762067193cc45e0e0d3309027f558`（file の blob は `e53dd1ca80c528cf2fcf4ab0d3c86660cb2fa335`）。(d) 指示 `bb-4u124j`（同じ中継。送り主は `sam-http`）。(e) #88 の本文の先頭の節「2026-12-31 00:38 Sam技術決定（本人「早く決めて」）」。(f) #89 の図の commit `b4774e9dd9570b8abba5487bb8fb1e037231706b`（file の blob は `d4680ec27dbff285e4362326c2c71caf7f748f25`）。

作成者が読んだ範囲: 図 `docs/specs/credential-sequence.md` の、`835a434` から `213b38d` への差分と、`213b38d` から `b4774e9` への差分。`213b38d` から `b4774e9` の間には、この file の他に 2 つの file の変更がある（1 つは `docs/specs/credential-interface.md`）。作成者はその 2 つを読んでいない。作成者は本人の会話の原文を見ていない。作成者は、図が引く npm の CLI の source と npm の文書を読んでいない。npm についての下の記載は、#88 の本文と図の記載を引いた物である。

| 番号 | 区分 | 記載 |
|---|---|---|
| G15 | 【合意】（#88 の本文の節「2026-12-31 00:36 本人指示（最新）」の記載。この節は、本人の指示と Sam の整理を並べて書き、作成者は境を本文から分けられない） | npmのGranular Token発行過程を具体化する。公式ログイン（短命session token取得）→対象package/scope・権限選択→password再認証→公式Token発行API→必要時公式WebViewで2FA→Token自動取得・共通保存。password/OTP/Tokenを通常MCP引数・モデル・ログに出さない保護再認証入力と一時状態の接合は未実証、具体的な方式は確定前にレビューする。個別Token発行API・権限候補はnpm個別処理であり、共通側は保護入力・WebView・状態管理を担う。実装指示ではない。 |
| S16 | Sam の設計案（指示 `bb-ih0su2`、#89 の図 `213b38d` の 6.4。本人の合意では無い。再認証の入力の経路の部分は、下の S18・S19 が替えた） | 図 `213b38d` は、図 `835a434` の 6.4 を「Granular Token発行（ログイン後の具体的なシーケンス）」に替えた。公式Webログインで受け取るのは短命のsession token（第1段階）で、一時状態として保持し、Granular Tokenを取得したという扱いにはしない。Granular Token発行は公式CLIの `npm token create` と同じ発行APIを使い（第2段階）、選択された権限情報に加えパスワードの再入力が必要で、2FAチャレンジが返る場合は公式の認証フローを実行する。パスワード再入力を公式ログイン画面と同じものとして黙って省略しない。ユーザーに生成済みTokenをコピーして貼り付けさせる代替は行わない。図の順序: 個別コマンドが発行のAPIを呼び、EOTP で authUrl と doneUrl がある時は `interaction`（wait は poll）を返し、Host認可WebViewで公式2FA画面を開き、完了検知後WebViewを閉じ共通Appへ自動復帰する。発行成功の時、個別コマンドが選択した対象・権限との一致を確認して `completed` を返し、共通側が保管し、一時password・OTP・session状態を破棄する。Serverはこの間のpassword等を当該登録に紐付く一時状態で扱い、成功・中断・期限切れのいずれでも破棄する。classic OTPのみ要求する場合は別の承認済み経路が確立しない限り未登録。OTP・password・Tokenはログ・モデル・通常MCPツール結果に出さない。実際のnpm認可・token発行・直接publish試験は行っていない。登録専用の保護入力・公式2FA・Granular Token受領の一連の実証を終了条件として扱う。 |
| S17 | Sam の指示（指示 `bb-ih0su2`。「通常MCP入力へ秘密を直接渡す仕様にしない」の部分は、下の S18〜S20 が具体にした） | 本人00:36 npm再認証の具体整理指示を受けSam図213b38d 6.4へGranular Token発行APIとpassword/公式2FAの順を追加。共通側については保護再認証入力の経路と一時状態・非露出が未実証、通常MCP入力へ秘密を直接渡す仕様にしないこと、別provider処理を本体へ追加しないことだけ整合。#89はff-only、#88は図参照でよい。仕様書/試験条件だけ固定SHA再提出、製品・Host実装はしない。 |
| S18 | Sam の技術決定（#88 の本文の先頭の節「2026-12-31 00:38 Sam技術決定（本人「早く決めて」）」の記載。本人の合意では無い。節は「これはSamの技術判断であり未実証の動作/利用者合意ADRを捏造しない」と書く） | npm再認証は個別コマンドがpassword型のinput stepを返し、共通MCP Appの登録専用 `register_submit({registrationId,stepId,values})` の既存経路を使う。新認証サービスなし。Host/Centerは値をモデル・履歴・ログに渡さず一時転送しServerはstep照合の上で個別コマンドへstdin引渡し。password/OTP等は登録完了・失敗・取消・期限時に破棄し永続保存しない。Token自動取得・手入力禁止。非露出・メモリ寿命・他step/接続への流用防止を合成試験で実証してから実運用可。これはSamの技術判断であり未実証の動作/利用者合意ADRを捏造しない。個別provider・製品実装は別指示。 |
| S19 | Sam の設計案（#89 の図 `b4774e9` の、`213b38d` からの差分。本人の合意では無い） | 型 `InputField` の `type` に `password` を足した。再認証が必要な場合のみ個別コマンドはpassword型を要求できる。初回ログインID/passやTokenの入力定義は作らない。Host/Centerの既存登録専用経路でだけその値を転送し、表示・履歴・ログ・モデルへ出さない。既存の共通登録画面のpassword欄と登録専用 `register_submit` を採用し、別の秘密入力サービスを新設しない。npm個別コマンドが再認証input stepのpassword欄を返し、共通側はそれを表示する。既存のregister_submit（App→Host/Center→Superbash）にregistrationId/stepIdを付けて送る。通常のモデル呼出し経路からは受け付けない。現行経路で履歴・ログ・非露出が成立することは未実証のため、下記実証条件に合格するまで本番のパスワード受付を許可しない。Tokenの手入力、passwordの永続保存、新規認証サーバーは採用しない。図の順序は、登録専用経路の秘密非露出試験に合格した時だけ共通HTMLのpassword欄を表示し、そうで無い時は未登録（秘密非露出の実証未成立）とする。Serverは登録ID/stepIdの一致、再認証の要求有無を検証し、指定の登録コマンドへstdinで引き渡す。送信後UI入力値を消去し、Serverは再送に必要な期間だけ登録状態内のメモリに保持し、成功・取消・期限切れ・失敗で破棄する。パスワードはCredentialManagerの永続データに含めない。実証の条件: 合成passwordで、登録専用register_submitの送信時にHost/Center/Serverの履歴・確認表示・ログ・通常MCP応答・モデルへ混入しないこと、他のstep・接続から使えないこと、終了/取消/期限時の一時状態破棄、永続保存への混入なしを実証。 |
| S20 | Sam の指示（指示 `bb-4u124j`） | 同一レビューの最新Sam技術決定（本人00:38『早く决めて』）。npmのpassword型再認証inputは既存登録専用register_submit({registrationId,stepId,values})で共通App→Host/Center→Server→個別Runner stdin、別秘密入力サービス新設しない。値を履歴・確認表示・ログ・モデルへ出さず、メモリ限定で成功/失敗/取消/期限時破棄、永続管理対象外。Tokenは手入力なし。実装前に合成試験条件と非露出の実証必須。最新図/Issueを共通仕様へ反映し固定SHA再提出、製品/個別provider/Host実装なし。#89 ff-only、#88図参照。 |

S16・S17 と S18〜S20 は、再認証の password の入力の経路で違う。この文書は後の S18〜S20 を採る。password の型の再認証の入力は、既存の `register_submit` で受ける。別の秘密入力のサービスを作らない。これは Sam の技術決定で、本人の合意としては書かない。非露出は未実証で、この文書は成立を主張しない（6.10.7 の 12）。

指示 `bb-ih0su2` と `bb-4u124j` により直した所:

1. password の型の再認証の入力の扱いを書いた（6.10.13、P-HK-33〜P-HK-37）。P-HK-21・P-HK-22・P-HK-27 を直した（第 5 版までは、追加の入力に `password` の型は無かった）。
2. 試験 T-47・T-48 を足した。合成の葉での条件で、実装の前の条件である（S20）。
3. 6.10.7 に 12（password の非露出と破棄。Host/Center の側を含む）を足し、9 に第 6 版の注を足した。6.10.8 に 16 を足した。
4. 7.5 の表、9 章の Q8・Q9、10 章を合わせた。
5. npm の発行の API・権限の候補・2FA の応答・結果の検証は個別の側の事で、この文書は定義しない。本体に provider ごとの処理を足していない（S17）。共通の I/F（`begin`・`resume`、`input`・callback・照会）の種類は変えていない。変えたのは、`input` の欄の `type` に `password` を足した事だけである。
6. #89 の図は参照しただけで、この branch へ取り込んでいない（S17・S20）。製品・個別の provider・Host の実装は足していない。

### 2.11 S06 の最終レビューと、指示 `bb-458x1i`（第 7 版で足した根拠）

出所は 1 つである。指示 `bb-458x1i`（bantou-board の中継。送り主は `sam-http`）。レビューの対象は第 6 版（commit `8fc2809`）である。

作成者が読んだ範囲: 指示の本文だけである。#89 の仕様書の今の版（branch `docs/89-credential-interface-spec` の `da5bf33`。題は第 10 版）は読んでいない。指示が「#89と共有する」と書く判断が #89 の仕様書にどう書かれているかは確かめていない。#88 の本文は、2026-12-30T15:40:04Z の版の初めの 3 節（00:38、00:36、00:31 の見出し）までを見て、そこに 00:40 の記載は無かった。それより後ろは読んでいない。作成者は本人の会話の原文を見ていない。Issue #47・#48・#50・#95・#96 は、題と状態（どれも OPEN）だけを見た。

| 番号 | 区分 | 記載 |
|---|---|---|
| S21 | Sam の技術判断と指示（指示 `bb-458x1i`。本人の合意では無い） | 同一#88 S06最終レビュー（8fc2809）: 6.10系だけを正本、旧6.1–6.9/7.1–7.4とQ2/Q6は履歴の明記。#89と共有する確定Sam技術判断: public名は現行register_tool、register_submit開始/step入力、register_status、register_cancel（App登録専用の同じ登録ID/接続相関）。status waiting/input_required/completed/failed/cancelled/expired、input_requiredでstepId/uri、actionはUI専用URL。stepId/stateはServer発行使い捨て、resume.startに次callback候補state、wait.callbackのときだけ有効、照合済stateをcallback paramsから除去。既存HTTP Server上の/credential/callback（ブラウザ到達・事前登録URI実証必須、stdio範囲外）。callback/pollイベント相関・期限・取消・再開タイミングを#50、状態機械及びRunner内部respondを#47、storeを#96、画面を#48。個別側が権限候補、URL、code交換・poll、refresh等を実装。本体はprovider分岐なし。P-HK-37独自の配備切替設定は新設しない、保護再認証password型stepと登録専用submitの非露出実証を受入必須にする。通常MCP経路は登録専用stdin/ID/putなし、秘密をモデル/履歴/ログに出さない。passwordは同じ発行＋2FA再送まで一時memory、成功/失敗/取消/期限時破棄、永続禁止。具体provider/Host経路は個別仕様/#48・Bantou依存、未実証とする。安全時間/sizeは既存Runner上限とfixture条件で固定し無制限は禁止。上記だけ最終SHAを速やかに再提出、追加実装・不要文書反復なし。 |
| G16 | 指示 `bb-458x1i` が本人の承認として書く記載（作成者は、本人の会話の原文と、#88 の本文の該当の記載を見ていない） | 本人00:40 Issue再構成/並行作業承認（#95テスト→#50実装）。 |

指示 `bb-458x1i` により直した所:

1. 正本を 6.10 系（6.10.1〜6.10.14）と 7.5 だけにした。6.1〜6.9、7.1〜7.4、9 章の Q2・Q6 は履歴と明記した（状態の行、6 章と 7 章の前書き、9 章）。
2. 6.10.14 を足した（P-HK-38〜P-HK-46）。公開の道具の名前、`register_cancel`、`status` の名前、`stepId` と `state`、callback の path、通常の MCP の経路、個別の側の分担、時間と大きさの限り、Issue の分担である。
3. `status` の `input` を `input_required` に替えた（P-HK-11・P-HK-16・P-HK-22〜P-HK-24）。葉の結果の `kind` の `input` は変えていない。
4. P-HK-37 の、password の欄の受付の独自の切替え（作成者の案）を取り下げ、非露出の実証を受入の必須の条件にした。T-47・T-48 を合わせた。
5. password の値を持つ期間を、S21 の記載に替えた（P-HK-36）。
6. 試験 T-49〜T-51 を足した。合成の葉での条件で、実行していない。
7. 5.6 の N1、7.5 の表、9 章、10 章を合わせた。製品・個別の provider・Host の実装は足していない。

### 2.12 Sam の技術レビューの承認と、指示 `bb-w6rjub`（第 8 版で足した根拠）

出所は 1 つである。指示 `bb-w6rjub`（bantou-board の中継。送り主は `sam-http`）。対象は第 7 版（commit `0cca90b`）である。

作成者が読んだ範囲: 指示の本文だけである。指示は「追加調査・製品実装・文書反復なし」と書く。作成者は、この版で、#89 の仕様書、#88 の本文、現行の code（`reason` の既存の値、HTTP の設定、session の扱い）を読んでいない。#89 と矛盾が無くなったかは、作成者は確かめていない。

| 番号 | 区分 | 記載 |
|---|---|---|
| S22 | Sam の技術レビューの承認と指示（指示 `bb-w6rjub`。本人の合意では無い） | #88 PR91 0cca90b の正本6.10/7.5を実レビュー済、Sam技術レビューとして承認。#89とI/F矛盾をなくす最終一回の文面修正だけ：P-HK-39 input_requiredはトップレベル {registrationId,status,stepId,uri}（stepラッパー無し）、action={type:'open',url}。P-HK-10/23/24/40は同じprojectであっても登録ID/step/画面/取消は開始したHTTP MCPセッションにのみ許可、別接続/未知IDは同じ not_found、無効step/値 invalid_input、既存codeと衝突する場合のみ既存名優先。P-HK-40 cancel成功{registrationId,status:'cancelled'}、既終端は現statusを維持、実行中取消の競合は#47/#50の合成試験で確定しput禁止を条件。P-HK-36 再送時は個別側contextに同発行/2FA再送で必要な一時値、共通側はopaque memory/終了破棄（新規I/Fなし）、#89も同じ。P-HK-42 HTTP登録のみ、stdio登録は対象外、session無い場合scope_unbound。P-HK-14 callbackUrlは明示既存HTTP設定の値を使い、具体の既存設定利用箇所は#50初回実装/試験で照合し、推測Hostや別server禁止。P-HK-31 新しいactionが来た場合も前WebViewを閉じて切替、Host外部browser代替無し。6.10.14優先、試験期待を整合、仕様のみ修正して固定SHA提出、追加調査・製品実装・文書反復なし。 |

指示 `bb-w6rjub` により直した所:

1. `input_required` の結果を top level の `{registrationId, status, stepId, uri}` にし、入れ物 `step` をやめた。`action` を `{type: 'open', url}` にした（P-HK-9・P-HK-16・P-HK-23・P-HK-39）。
2. 登録 ID・step・画面・取消を、登録を始めた HTTP の MCP の session にだけ許した。別の session と知らない登録 ID は同じ `not_found`、無効な step と値は `invalid_input` にした（P-HK-10・P-HK-23・P-HK-24・P-HK-39・P-HK-40、6.9 の表）。
3. `register_cancel` の結果の形と、終った登録での扱いを S22 の記載にした。葉の起動の間の取消の競合は #47 と #50 の合成の試験で確定すると書いた（P-HK-40）。
4. 再送で要る一時の値は個別の側が `context` に持つと書いた（P-HK-36）。
5. 登録は HTTP の時だけとし、session の無い要求は `scope_unbound` とした（P-HK-42）。
6. `callbackUrl` は既存の HTTP の設定の明示の値を使うと書いた（P-HK-14）。
7. 新しい `action` が来た時の WebView の切替えを書いた（P-HK-31）。
8. 試験の期待を合わせ、T-52 を足した。実行していない。

作成者の読みで足した所（S22 が書かない所）: 開始の `register_submit` の `values` の検査に合わない時も `invalid_input` とする事（P-HK-39）。画面の resource を別の session が読む時の断り方（P-HK-23）。「put禁止を条件」を、取消の後に引渡し点を呼ばない事と読んだ事（P-HK-40）。

## 3. 現行の実装

この章は全て【現行】で、仕様の確定では無い。path は repo の root から。

### 3.1 OAuth に当たる物は無い

`oauth`・`pkce`・`code_verifier`・`redirect_uri`・`authorization_code`・`client_id`・`ui/open-link`・`elicitation` を、大文字小文字を区別せずに git の管理下の全 file で探した（`packages/superbash/mcp-app/vendor` と `docs/handoff*.md` を除く）。`oauth` が `docs/specs/credential-register-tool.md` に出るだけで、他の語は 0 件である。認可の開始、callback、token 交換のコードは無い。

### 3.2 manifest の宣言

- 供給側の宣言は `<toolset>/.manifest/toolconfig.json`。型は `toolconfig.schema.json` と `packages/superbash/src/config.rs`。
- credential に関わる宣言は、command の要素の `register`（`RegisterDef`）だけである。項目は `available`、`unavailable_reason`、`screen { title, description, fields[] }`、`submit { command, args }`。欄の型は `text` と `password`。
- `RegisterDef`・`SubmitDef`・`ScreenDef`・`FieldDef` は `deny_unknown_fields` を持つ。宣言に知らない key を足すと、読込みが誤りになる。
- 認可方式・認可先・client・scope・redirect を表す項目は、schema にも型にも無い。
- 実例は `packages/commands/.manifest/toolconfig.json` の Gitea の 1 件（欄は `url` と `token`、`submit.command` は `gitea credential register`）。個別 command の内容で、共通の仕様では無い。
- commands の側の型 `CredentialManifest`（`packages/commands/src/lib/credentials.ts`）は `{ command, version: 1, form?: { fields } }` で、外部認可の項目は無い。`CredentialStatus.state` に `expired`、error code に `expired` はある。

### 3.3 MCP の道具と capability

- 公開する道具は固定の 4 つ: `superbash-command`、`tools_list`、`register_tool`、`register_submit`（`packages/superbash/src/mcp/server.rs` の `list_tools`）。
- server の capability は `enable_tools()` と `enable_resources()` だけである（`server.rs` の 2 か所）。
- server から client への要求（elicitation など）を出すコードは無い（3.1 の `elicitation` が 0 件）。
- 依存の `rmcp` 3.11.0 は、URL の elicitation の型を持つ（`UrlElicitationCapability`、`ElicitationMode::Url`、`ElicitRequestParams::UrlElicitationParams`）。superbash が有効にしている `rmcp` の feature は `server` と `transport-streamable-http-server`。
- `register_submit` は、引数 `uri` と `values` を `apps::plan_submit` で検査し、宣言の `submit.command` の葉を起動して、`values` を 1 行の JSON で stdin だけへ渡す。結果は `ok`・`exit_code`・`timed_out`。葉の出力は返さない（詳細は #81 の仕様書 3.3）。

### 3.4 HTTP の接続

- 待ち受けは Streamable HTTP で、endpoint は `/mcp` の 1 つ（`packages/superbash/src/mcp/http.rs`）。router は `axum::Router::new().route_service(ENDPOINT, service)` で、他の route は無い。callback を受ける path は無い。
- 既定の待ち受けは `127.0.0.1:7391`（`cli.rs`）。`--host` に CIDR を渡すと、その範囲の自 host の address で待ち受け、TCP の peer の address が範囲に入る要求だけを通す。転送 header は見ない。
- Host と Origin の確かめは `rmcp` の設定で行う。許す Origin は `http://localhost:*`・`http://127.0.0.1:*`・`http://[::1]:*` と、待ち受けの host。
- 認証は無い（`http.rs` の冒頭の注記「認証は仕様に無いので足さない」）。TLS の処理は読んだ範囲に無い。
- 接続単位の時、接続 URL の `repo` を session に固定し、別の指定の要求を拒否する（`server.rs`）。
- project 名は header `x-superbash-project` で要求ごとに読み、session には覚えない（#81 の仕様書 3.4）。

### 3.5 MCP App（画面）

- 共通 App の URI は `ui://superbash/register`。HTML は本体が宣言から作る（`apps.rs` の `screen_html`）。
- 画面の CSP は `default-src 'none'`、`form-action 'none'`、`base-uri 'none'`（`script-src` と `style-src` は `'unsafe-inline'`）。`connect-src` の指定は無いので、画面の中から外部へ通信できない。
- `packages/superbash/mcp-app/register.js` が App の SDK で呼ぶ物は、`readServerResource`、`callServerTool`、`addEventListener("toolresult")`、`connect` の 4 つである。外部の URL を開く呼出しは無い。
- 同梱の SDK（`@modelcontextprotocol/ext-apps` 2.2.0。`mcp-app/vendor/`）の中には、`openLink` が 4 か所、`ui/open-link` が 3 か所ある。superbash は使っていない。

### 3.6 command の実行と資格情報

- 本体は葉の process へ env で渡す: `SUPERBASH_PROJECT_STATE`、`SUPERBASH_PROJECT`（正しい値の時だけ）、`SUPERBASH_CREDENTIAL_ROOT`（`packages/superbash/src/mcp/exec.rs`）。継いだ同名の env は消してから設定する。
- 保存の根は server の環境から決める: `$XDG_STATE_HOME`（絶対 path の時だけ）、無ければ `$HOME/.local/state`、その下の `superbash/credentials`。
- scope の directory は `<根>/<sha256("project:<名前>") の hex の先頭 32 文字>`。command ごとの directory はその下。本体と commands の `credentials.ts` が同じ算出を持つ。
- 資格情報の保存（配置）と、実行時の取り出し（`resolve`）は、葉の process の中の `CredentialCore` と `CredentialProvider` が行う。本体は directory を作り、env を渡すだけである。
- `--sandbox` の時、tool の宣言 `sandbox.network` が偽なら、葉の process は外部へ通信できない（macOS は `(deny network*)`、Linux は `--unshare-net`。unix socket は許す）。scope の directory は書込みの許可に足される。

### 3.7 依存

- `packages/superbash/Cargo.toml` の直接の依存は `sha2`・`anyhow`・`clap`・`libc`・`rmcp`・`axum`（`http1`・`tokio`）・`serde`・`serde_json`・`tar`・`tokio`。HTTP の client、乱数、base64 の crate は直接の依存に無い。
- `Cargo.lock` には `reqwest` 0.13.5、`rand` 0.10.4、`base64` 0.23.1、`url` 2.5.9 の記載がある。`reqwest` を依存に書いている package は `rmcp` だけである。
- commands の側で HTTP を使う所は、`src/macbuild/lib/upload.ts`（`http.createServer`）と `src/gitea/lib/gitea.ts`（`fetch`）である。どちらも個別 command の処理で、共通の lib（`src/lib`）には無い。

## 4. 現行・合意と #50 の旧案の照合

| 番号 | #50 の旧案（2.2） | 現行（3 章） | 合意との関係 |
|---|---|---|---|
| D1 | 認可方式を manifest で宣言する（I1・I8）。 | 宣言は `register` の手入力の欄だけ。認可の項目は無く、未知の key は拒否される（3.2）。 | 宣言の具体形は合意に無い。G3 は「コマンド側は必要な資格情報を宣言する」まで。 |
| D2 | Superbash 側で開始する（I1・I2）。 | 開始の道具も処理も無い（3.1・3.3）。 | G1（方向）と合う。入口の具体形は合意に無い。 |
| D3 | 公式の認可ページへ遷移する（I4）。 | 画面は外部の URL を開かない。CSP は外部への通信を許さない。server は elicitation を使わない（3.3・3.5）。 | G2（方向）と合う。利用者の browser を開く手段は合意に無い。 |
| D4 | callback を Superbash 側で受ける（I1・I6）。 | HTTP の route は `/mcp` だけ。待ち受けは既定で loopback、TLS の処理は無い（3.4）。 | callback の経路は合意に無い（#88 の本文）。 |
| D5 | state/PKCE の検証、token 交換を Superbash 側で行う（I1・I6）。 | 無い。本体の直接の依存に HTTP の client は無い（3.7）。葉の process は sandbox で通信を絞られる事がある（3.6）。 | token 交換の配置は合意に無い（#88 の本文）。 |
| D6 | provider 固有の認可情報の検証/配置は、対象 module の register へ委譲する（I4）。結果を #47 の固定登録入口に引き渡す（I6）。 | 配置は葉の process の中の `CredentialProvider.register` が行う（3.6）。 | G3 は「資格情報の配置をコマンド責務としない」「管理・配置・取得は共通側の責務」。I4 の「配置を register へ委譲」と現行は、G3 と一致しない。#81 の仕様書の R1・S-04 とも一致しない（2.3）。 |
| D7 | client 設定・秘密はサーバー側の管理済み参照（I3）。 | client の設定を持つ場所は無い。 | 合意に無い。 |
| D8 | 接続と対象を固定した短命の認可要求（I5）。別接続を拒否する（I7）。 | 接続の識別は、URL の `repo`（session に固定）と、要求ごとの project header。認証は無く、project 名の詐称は防がない（3.4、#81 の仕様書 3.4）。 | G3 は「接続元毎（明示された project 共有を含む）」。識別の具体形は「対応する仕様で確定」で、この文書の合意に無い。G3 は、共通 OAuth に接続認証を混ぜない、とも書く。 |
| D9 | 期限/取消/結果の扱い（I1）。 | `register_submit` の結果は成否と終了 code だけ。状態 `expired` は commands の型にあるが、期限の条件の値は無い（3.2・3.3）。 | 合意に無い。 |
| D10 | 合成 OAuth server で検証する（I7）。 | 合成の OAuth server の fixture は無い（3.1）。 | #88 の E04 が、独立した合成 OAuth を使う試験を求めている。 |
| D11 | GitHub App の install／repo 選択ページへの遷移も宣言的に扱う（I4）。 | 無い。 | #88 の本文は、個別 provider の処理を共通へ混入しない、#46 を構成要件にしない、と書く。 |
| D12 | （旧案に記載は無い） | 実例の Gitea の宣言は、欄 `url` と `token` を持ち、利用者が Token を入力して `register_submit` で渡す（3.2）。 | G7（Token の手入力は禁止）と一致しない。この宣言の直しは個別の command の事で、この文書の対象では無い（9 章）。 |
| D13 | コマンドに `beginRegistration` 等の独自開始メソッドを要求しない（I2）。 | 葉の process は起動のたびに終わる。`sandbox.network` が偽の tool の葉は外部へ通信できない（3.6）。 | G9 は、サービス固有の差分を個別 command の側の知識・処理とし、共通側が共通 I/F を通じて都度協調すると書く。G10 は、既存の command 実行境界を通じて登録用操作を求めると書く。I2 とは向きが違う。この文書の具体形は 6.10 である。 |

### 4.1 S01 の時点で確かめていない事

- 本人の会話の原文（2.1 は #88 の本文の引用）。
- 実 Host が、URL の elicitation と `ui/open-link` に対応するか。
- build と test は実行していない（文書だけ）。

## 5. 処理の境界と配置の比較（S02）

この章から 10 章までは全て【提案】である。Sam の承認までは、実装とテストの条件にしない。

### 5.1 処理の単位

認可コードフローを、次の 7 つの単位に分ける。

| 単位 | 内容 |
|---|---|
| U-a 宣言 | command が、認可で得る資格情報が要る事と、認可先を宣言する。 |
| U-b 開始 | 認可要求（state、PKCE の値、認可 URL）を作り、接続と対象に結び付けて覚える。 |
| U-c 遷移 | 利用者の browser で、認可先の公式の画面を開く。 |
| U-d 受取り | 認可先からの redirect（callback）を受け、state を確かめる。 |
| U-e 交換 | 認可 code を token と交換する（PKCE の verifier と client の情報を使う）。 |
| U-f 引渡し | 得た資格情報を、資格情報の管理（保管・配置）へ渡す。 |
| U-g 結果 | 成否を、開始した側へ返す。 |

### 5.2 置ける場所

| 記号 | 場所 | 現行の性質（3 章） |
|---|---|---|
| 本体 | Superbash 本体（Rust。`packages/superbash`） | 常駐する。HTTP を待ち受ける。sandbox の外で動く。 |
| 共通 lib | commands の共通 lib（TS。`packages/commands/src/lib`）。葉の process の中で動く | 起動のたびに終わる。`--sandbox` で通信を絞られる事がある。 |
| 個別 | 個別 command の葉 | 同上。command ごとの実装。 |
| 画面 | MCP App（Host の中の iframe） | CSP で外部へ通信できない。 |

### 5.3 token 交換（U-e）の配置の比較

| 案 | 配置 | 合意との関係 | 現行で足りない物 | 問題 |
|---|---|---|---|---|
| X | 本体 | G1（開始を共通側で扱う）、G3（管理・配置・取得は共通側）と合う。 | HTTP の client の直接の依存、乱数、base64url。 | 本体に外向きの通信が増える。 |
| Y | 共通 lib（葉の process） | 共通 lib を「共通側」と読めば G3 と合う。読み方は合意に無い。 | 本体が覚えた verifier と client の情報を、葉へ渡す経路。 | `sandbox.network` が偽の tool では交換できない。callback は常駐する本体でしか受けられないので、U-d と U-e が 2 つの process に分かれ、verifier と client の秘密が process の境界を越える。 |
| Z | 個別 | G1・G3 と合わない。 | — | command ごとに OAuth の処理を持つ。#88 の「個別 provider の処理を共通へ混入しない」の逆（共通の処理が個別へ出る）。 |

提案は X である。理由: callback（U-d）を受けられるのは常駐する本体だけで、state・verifier を覚えた所で交換まで終えると、秘密が process の境界を越えない。sandbox の設定に左右されない。

### 5.4 開始（U-b）と受取り（U-d）の配置の比較

| 単位 | 候補 | 評価 |
|---|---|---|
| U-b の入口 | (1) 画面から呼ぶ道具を足す | 画面（共通 App）が、`register_submit` と同じ経路（SDK の `callServerTool`）で呼ぶ。MCP の公開・可視性の制御（`visibility` の metadata）は、この文書の要件にしない（2.5 の G6）。提案はこれ。 |
| | (2) `register_submit` に相乗りする | 引数（`uri`・`values` だけ）と結果（`ok`・`exit_code`・`timed_out`）の契約が #81 の仕様書で決まっていて、変える事になる。採らない。 |
| | (3) `register_command` の結果に認可 URL を入れる | 起点の道具の結果に、認可 URL と state が出る。画面を経る順序（2.5 の G5）にならない。採らない。 |
| U-c の手段 | (1) 画面が Host へ `ui/open-link` を頼む | 同梱の SDK に `openLink` がある（3.5）。画面の CSP を変えない。提案はこれ。 |
| | (2) server が URL の elicitation を出す | `rmcp` 3.11.0 に型はある（3.3）。URL Mode の導線は #51 の責務（#81 の仕様書 1.2）。この文書では採らず、妨げない形にする（6.3 の結果は画面に依らない）。 |
| U-d の経路 | (1) 本体の同じ待ち受けに route を 1 つ足す | 待ち受けと、接続元の範囲の検査（peer の address）をそのまま使える。提案はこれ。 |
| | (2) 別の port で待ち受ける | 設定と範囲の検査が 2 つになる。採らない。 |
| | (3) 外部の中継を置く | 配備が要る。#88 の対象外。採らない。 |

### 5.5 提案する最小構成

登録の起点は `register_command`（現行の `register_tool`）である（2.5 の G5）。順序は、(1) エージェントが `register_command` を呼ぶ、(2) その結果の `uri` で共通 App が画面を出す（画面の HTML は本体が `register.screen` から作る。#89 の図）、(3) 利用者が画面で初期設定（接続先の URL など。Token は入力しない）を入れて認可の開始を選び、画面が `authorize_start` を `uri` と `values` で呼ぶ、(4) 画面が `authorize_result` で結果を問い合わせる。`authorize_start`・`authorize_result` は、画面の後に呼ぶ内部の I/F で、登録の起点では無い。

| 単位 | 配置 | 入れる物 |
|---|---|---|
| U-a | command の package の `.manifest/toolconfig.json`（`register` の中） | 宣言 `authorization`（6.1） |
| U-b | 本体 | 画面から呼ぶ道具 `authorize_start`（6.2）、認可要求の一時の記録（6.4） |
| U-c | 画面 → Host | `ui/open-link`（7.2） |
| U-d | 本体 | HTTP の route `GET /oauth/callback`（6.5） |
| U-e | 本体 | token endpoint への POST（6.6） |
| U-f | 本体（共通側の資格情報の管理へ渡す所まで） | 引渡し点（6.7）。先は共通側の資格情報の管理の `put`（#89）。保管の形は、この文書で決めない（9 章の Q1） |
| U-g | 本体 | 画面から呼ぶ道具 `authorize_result`（6.3） |

第 2 版は「共通 lib、個別 command、葉の process には、OAuth の処理を入れない」としていた。#88 の本文の今の版は、旧「宣言だけで全取得処理を共通側で完結し、個別処理は呼ばない」案を撤回すると書く（2.6 の G9）。第 3 版は、この一文を撤回する。上の表の U-a・U-e と下の図は第 2 版の案（宣言だけで本体が全てを行う形）で、G9 と一致しない部分を含む。G9・G10・S9 に合わせた具体形は 6.10 に書いた。この節の表と図のうち 6.10 と一致しない所は、6.10 を採る。

```mermaid
sequenceDiagram
  participant AG as エージェント
  participant APP as 画面（MCP App）
  participant HOST as Host
  participant SB as Superbash 本体
  participant BR as 利用者の browser
  participant AS as 認可先（authorization server）
  participant CM as 資格情報の管理（#89）
  AG->>SB: register_command(command)
  SB-->>HOST: 結果（画面の uri）
  HOST->>APP: 共通 App を表示（画面の HTML は本体が作る）
  APP->>SB: authorize_start(uri, values)
  SB->>SB: 宣言と client を解決、state・PKCE を作り記録
  SB-->>APP: handle、authorization_url、expires_in
  APP->>HOST: ui/open-link(authorization_url)
  HOST->>BR: URL を開く
  BR->>AS: 認可の画面（公式）
  AS-->>BR: redirect（code、state）
  BR->>SB: GET /oauth/callback?code=..&state=..
  SB->>SB: state を確かめ、記録を消費
  SB->>AS: POST token endpoint（code、code_verifier、client）
  AS-->>SB: token の応答
  SB->>CM: put(scopeId, credentialRef, targetKey, values)
  CM-->>SB: 登録の結果
  SB-->>BR: 固定の HTML（秘密を含まない）
  APP->>SB: authorize_result(handle)
  SB-->>APP: state（pending・done・failed）
```

### 5.6 不変部分と未決部分（第 3 版）

指示 `bb-fzi71c`（2.6 の S6）により、認可の差分の細部は確定しない。G9 は個別 command の側と協調する事を、G10 は既存の command 実行境界で登録操作を求める事を書くが、具体の呼出し形式はレビューの対象である。5.5 と 6〜8 章の提案を、次の 2 つに分ける。

不変部分（認可の差分の決め方がどれになっても変わらない物）:

| 番号 | 内容 | 根拠 | この文書の所 |
|---|---|---|---|
| N1 | 登録の起点は現行の `register_tool` である（S21。名前を替えない。第 6 版までは `register_command`（現行の `register_tool`）と書いた）。初期画面は、本体が `register.screen` から作る。 | G5、S5 | 5.5、7.2 |
| N2 | 利用者は Token を手入力しない。失敗や未設定の時も、Token の入力へ切り替えない。 | G7、G8 | 1.2、P-DEC-7、6.7、6.8、7 章 |
| N3 | 初期画面の入力の定義（`register.screen.fields`）と、資格情報の取得方式の宣言は別の物である。 | G8、S5 | 6.1 の P-DEC-1 |
| N4 | 得た資格情報は、共通側の資格情報の管理の入口（#89 の `put`）へ渡す。配置を command の責務にしない。 | G3、S1 | 6.7 |
| N5 | Bantou の Host の認可用の WebView で認可先の公式の画面を開き（G14。第 4 版までは「利用者の browser で遷移」と書いた）、認可の結果を共通フローが受け取り、成否を画面へ返す。 | G1、G2、S6 | 6.2〜6.5、6.9、7.2 |
| N6 | client ID と redirect URI は、認可先に前もって登録した物を使う。未設定は誤りである。 | G8、S2 | 6.8 |
| N7 | 共通側は、個別 command の実行コードの file を load・import・require しない。個別 command の登録操作は、既存の command 実行境界を通じて求める。 | G10 | 6.10 の P-HK-1・P-HK-2 |
| N8 | サービス固有の差分は、個別 command の側の知識・処理とする。共通側は共通 I/F を通じて都度協調する。個別 command に保管先を選ばせない。 | G9 | 6.10、6.7 |

未決部分（第 3 版の途中まで未決としていた事項。今の扱いは表の下に書く）:

| 番号 | 事項 | 候補 | 関わる提案 |
|---|---|---|---|
| V1 | 認可と交換の endpoint の決め方。 | 6.1.1 の候補 A・B・C。 | P-DEC-2、P-DEC-4、P-ST-5 の endpoint の出所 |
| V2 | 共通フローが command 側の登録処理を呼ぶ共通 I/F（呼ぶ時点、渡す物、返る「次のアクション」の形）。 | G9 は協調する事を、G10 は既存の command 実行境界で求める事を書く。操作の名前と型（S8 の `beginRegistration`・`completeRegistration`・`RegistrationStep`）はレビューの対象で、G10 の時点では、具体の呼出し形式はレビューの対象である。 | 5.5 の「個別 command に OAuth の処理を入れない」、P-DEC-6 |
| V3 | 認可の結果の処理（code と token の交換、応答の解釈）の分担。 | 本体が全て行う（5.3 の案 X。第 1 版のレビューは X を確認済みと書いた）。G9 は、宣言だけで共通側が全取得処理を完結する旧案を撤回と書く。#89 の図 `68cdffa` の Gitea の例は、handler が共通 OAuth 支援を利用しつつ、当該インスタンス固有の交換・結果処理で Token を取得すると書く。共通の支援の範囲は未決である（6.10）。 | 6.6 の全体 |
| V4 | 対象の instance に対応する client の設定の引き方。 | 名前だけで引く（第 2 版）。名前と instance の origin で引く（S4）。S8 は、必要な登録済み OAuth Application の情報を handler が持つと書く。 | P-CL-1 の引き方、6.8 の全体 |
| V5 | 認可の URL を組み立てる側と、`state`・PKCE の値を作る側。 | 本体が全て作る（6.2 の P-ST-5・P-ST-6。第 2 版）。個別の側が URL を返す（S8）。共通側が `state` と `redirect_uri` を作って渡し、個別の側が URL に入れる（第 3 版の途中の作成者の案）。 | P-ST-5、P-ST-6 |
| V6 | 画面が登録を始める時に呼ぶ道具の名前。 | `authorize_start`（6.2）。`register_submit({uri, values})`（S8 の図）。 | P-ST-1、7.3 |

指示 `bb-qrxgq0` と S9 により、この文書は V1〜V6 を次の通りに扱う。どれも S9（Sam の設計案）に依る【提案】で、本人の合意では無い。未実証の事項は 6.10.7 に、決めていない事は 6.10.8 に分けた。

| 番号 | 今の扱い | 所 |
|---|---|---|
| V1 | 認可と交換の endpoint を宣言に書かない。個別の側が決める。 | P-HK-13、6.10.6 |
| V2 | 既存の登録の葉（`register.submit.command`）を既存の Runner で起動し、stdin の 1 行の JSON で操作を求め、stdout の 1 行の JSON で結果を受ける。 | 6.10.2 |
| V3 | code の交換と、結果の取得・検証は個別の側が行う。本体は交換しない。 | P-HK-13 |
| V4 | client の情報は個別の側が解決する。引き方は個別の command の事で、この文書は決めない。 | P-HK-13 |
| V5 | 登録 ID・`state`・callback の URL は本体が決めて渡す。認可の URL の組立てと PKCE は個別の側が行う。 | P-HK-4、P-HK-13、P-HK-15 |
| V6 | `register_submit` で始め、`register_status` で状態を取る。`authorize_start`・`authorize_result` は足さない。 | P-HK-9、P-HK-10 |

6.1〜6.9 の提案のうち、上と一致しない物は撤回する（一覧は 6.10.6）。

V2 について、現行から言える事（事実だけ。案では無い）: 葉の process は起動のたびに終わり、callback を待てない。`sandbox.network` が偽の tool の葉は外部へ通信できない（3.6）。本体が葉へ値を渡す既存の経路は、argv の JSON・stdin・env である（3.3、3.6）。#81 の仕様書の R1 は「コマンド側が manifest と、登録・配置・実行の専用メソッドを持つ」と書く（2.3）。

## 6. 共通 I/F の具体形（S03）

第 4 版の注: 6.1〜6.9 は旧案（第 2 版の案に第 3 版の途中の直しを入れた物）である。実装とテストの条件では無い。今の案は 6.10 だけである。6.10 が旧案から引き継ぐ項目は 6.10.10 に、撤回した提案は 6.10.6 に書いた。本文は経緯として残す。

第 7 版の注（2.11 の S21）: 正本は 6.10 系（6.10.1〜6.10.14）だけである。6.1〜6.9 は履歴で、6.10.10 が番号で引く項目の他は条件では無い。6.10.1〜6.10.13 と 6.10.14 が違う所は 6.10.14 を採る。

### 6.1 【旧案】宣言（U-a）

| ID | 提案 |
|---|---|
| P-DEC-1 | 宣言の場所は、toolconfig の command の要素の `register` の中の、新しい任意の項目 `authorization` とする。型は `toolconfig.schema.json` と `config.rs` の `RegisterDef` に足す（`deny_unknown_fields` を付ける）。 |
| P-DEC-2 | 項目は次の 4 つだけ。`authorization_endpoint`（string、必須）、`token_endpoint`（string、必須）、`scopes`（string の配列。省いた時は空）、`client`（string、必須。client の設定の参照名。型は `^[a-z][a-z0-9-]{0,63}$`）。 |
| P-DEC-3 | 宣言に、client id・client secret・token の実値を書かない。`client` は名前だけで、実値は本体の側が持つ（6.8）。 |
| P-DEC-4 | `authorization_endpoint` と `token_endpoint` は `https` の URL とする。host が `127.0.0.1`・`[::1]`・`localhost` の時だけ `http` を許す（合成の認可先での試験のため）。fragment のある URL、userinfo のある URL は誤りとする。検査は toolconfig の読込みの時に行い、誤りの時は読込みが失敗する。 |
| P-DEC-5 | `authorization` と `submit` は、同じ `register` に両方あってよい。`authorization` がある時、`screen.fields` は空でよい。 |
| P-DEC-6 | provider の名前、provider ごとの分岐、install の画面などの項目は作らない（4 章の D11）。 |
| P-DEC-8 | 宣言に、個別 command の実行コードの file path・module 参照の項目を作らない（2.6 の G10・S8、5.6 の N7）。 |
| P-DEC-7 | 取得方式の宣言（`authorization`）のある `register` の `screen.fields` に、`type` が `password` の欄を置かない。検査は toolconfig の読込みの時に行う（利用者に Token を入力させない。5.6 の N2）。作成者の案で、`text` の欄に Token を入れさせる宣言は防げない（9 章）。 |

P-DEC-2 と P-DEC-4 は、endpoint を絶対の URL で宣言する形（6.1.1 の候補 A）で、未決である（5.6 の V1）。P-DEC-3・6・7・8 は、候補がどれになっても同じである。P-DEC-1・5 の項目 `authorization` は、宣言だけで取得方式を表す形（候補 A・B）の入れ物で、候補 C だけを採る時に要るかは未決である。

例（合成の command。実在の provider では無い）:

```json
"register": {
  "available": true,
  "screen": { "title": "fixture の認可" },
  "authorization": {
    "authorization_endpoint": "https://auth.example.test/authorize",
    "token_endpoint": "https://auth.example.test/token",
    "scopes": ["read"],
    "client": "fixture"
  }
}
```

### 6.1.1 【旧案】認可の差分の決め方の候補（未決。5.6 の V1〜V3）

この節は候補の一覧で、提案 ID を持たない。どれも確定しない。

| 候補 | 内容 | 出所 | 分かっている事 |
|---|---|---|---|
| A | 宣言に、認可と交換の endpoint を絶対の URL で書く（P-DEC-2）。 | 第 1・2 版 | 利用者が入力した URL で認可先が変わる対象（例: 自前の Gitea）を表せない。 |
| B | 宣言に、初期画面の欄の名前（`baseUrlField`）と、相対の `authorization_path`・`token_path` を書く。本体が、入力した URL と同一 origin で解決する。client は対象の instance の設定を引く。 | G8、S4、S5（#89 の図 `db5490b`） | S6 は「旧相対パス宣言だけを確定要件化しない」と書く。#88 の本文の今の版は「旧相対パス宣言のみの方法は上記最新指摘により撤回」と書く。決めていない細部: 入力した URL の path（例: `/gitea`）を残すか、入力した URL の検査の範囲、client の設定の key。 |
| C | 差分の知識を command 側が持つ。共通フローが、command 側の登録処理を共通 I/F で呼び、次のアクションと認可の結果の処理を協調する。 | H1、S6、G9、G10、S8、S9 | G9 はこの方向を書く。操作の名前と型の案は S8 にある（レビューの対象）。S9 が具体の呼出し方式を書く。この文書の具体形は 6.10、現行の制約は 5.6 の末尾。 |

G9 は、宣言だけで共通側が全取得処理を完結し、個別処理を呼ばない形（A・B だけの形）を撤回と書く。この文書は C を採り、A・B の宣言（`authorization`）を置かない（6.10.6）。

### 6.2 【旧案】開始の道具 `authorize_start`（U-b）

| ID | 提案 |
|---|---|
| P-ST-1 | 道具を 1 つ足す。名前は `authorize_start`。`register_command`（現行の `register_tool`）の結果の `uri` で出た画面（共通 App）が呼ぶ。`_meta.ui.visibility` の指定は、この文書の契約・要件にしない（2.5 の G6）。 |
| P-ST-2 | 入力は `uri`（string、必須）と `values`（object。省いた時は空）。`uri` の形は `register_submit` の `uri` と同じ（画面の URI）。`values` は初期画面の入力で、key は宣言の `screen.fields` の `name` だけ、値は string、`required` の欄は空で無い事。他の key は誤り（2.6 の S4・S5）。`values` を認可先の決定にどう使うかは未決である（5.6 の V1）。 |
| P-ST-3 | 検査の順: (1) 引数の key、(2) `uri` の型、(3) 画面の URI である事、(4) 宣言を引ける事、(5) その宣言に `authorization` がある事、(5-2) `values` が P-ST-2 に合う事、(6) 要求の scope を決められる事（表の下の注）、(7) `client` の参照を解決できる事（P-CL-3）、(8) `redirect_uri` の設定が検査に通る事（P-CL-5）。最初に合わなかった所で誤りを返す。 |
| P-ST-4 | 成功の結果は `isError` が偽で、`structuredContent` は `{ handle, authorization_url, expires_in }`。`handle` は結果の問合せに使う乱数（32 byte の base64url）、`expires_in` は秒。 |
| P-ST-5 | `authorization_url` は、`authorization_endpoint` に query を足した物: `response_type=code`、`client_id`、`redirect_uri`、`scope`（`scopes` を空白でつないだ物。空の時は付けない）、`state`、`code_challenge`、`code_challenge_method=S256`。 |
| P-ST-6 | `state` は 32 byte の乱数の base64url。`code_verifier` は 32 byte の乱数の base64url（43 文字）。`code_challenge` は verifier の SHA-256 の base64url（padding 無し）。`handle` と `state` は別の値にする。 |
| P-ST-7 | 誤りの結果は `isError` が真で、`structuredContent` は `{ reason }`。`reason` は 6.9 の表の値。 |
| P-ST-8 | 結果の text に、`authorization_url`・`handle`・`state` を入れない（text は model に渡り得る。`structuredContent` だけに置く）。 |

P-ST-3 の (6) について: 資格情報は接続元（project の共有を含む）ごとの物である（G3）。scope は、#89 の図の `scopeId`（2.5 の S1）と同じ決め方にする。project の header がある時は project の単位、無い時は、その接続の MCP の session の単位である。header が型に合わない時だけ `scope_invalid` で断る。第 1 版の、header の無い接続を一律に `scope_unbound` で断る案は撤回した。header の名前と値の型は【現行】（3.4）をそのまま使う。`scopeId` の具体形は #89 で確定し、この文書は新しく決めない。

### 6.3 【旧案】結果の道具 `authorize_result`（U-g）

| ID | 提案 |
|---|---|
| P-RS-1 | 道具を 1 つ足す。名前は `authorize_result`。画面が呼ぶ。`visibility` の扱いは P-ST-1 と同じ（要件にしない）。 |
| P-RS-2 | 入力は `handle`（string、必須）だけ。 |
| P-RS-3 | 結果の `structuredContent` は `{ state, reason? }`。`state` は `pending`・`done`・`failed`。`failed` の時だけ `reason`（6.9）を持つ。`isError` は `failed` の時だけ真。 |
| P-RS-4 | 要求の scope（P-ST-3 の (6)。project、または session）が、開始の時と同じである時だけ答える。違う時と、`handle` を知らない時は、どちらも `failed` と `reason: unknown_handle` を返す（区別を返さない）。 |
| P-RS-5 | `done`・`failed` の記録は、期限（6.4）まで残し、同じ `handle` へ同じ答えを返す。 |
| P-RS-6 | 結果に、code・token・verifier・client の情報・認可先が返した文（`error_description` など）を入れない。 |

道具を 2 つに分ける理由: 画面は、URL を受け取ってから browser を開く。1 回の呼出しでは、URL を返す事と、完了を待つ事を両立できない。

### 6.4 【旧案】認可要求の一時の記録

| ID | 提案 |
|---|---|
| P-PD-1 | 記録は本体の memory の中だけに置く。file に書かない。本体が再起動すると消える（その後の callback は `state` を知らない扱い、問合せは `unknown_handle`）。 |
| P-PD-2 | 1 件の内容: `handle`、`state`、`code_verifier`、command の名前、scope（project 名、または session の ID）、接続単位の時の `repo`、`client` の参照名、開始の時の `values`、`redirect_uri`、作った時刻、状態（`pending`・`done`・`failed` と `reason`）。 |
| P-PD-3 | 記録は期限を持つ。期限を過ぎた `pending` は `failed`（`expired`）にする。期限の長さは実装の内部の値で、この文書は値を要件にしない（候補は 600 秒。内部の技術上の候補で、本人の合意では無い）。試験が短い値を注入できる作りにする。 |
| P-PD-4 | 期限切れの記録は、開始と問合せの時に掃除する。記録の数の上限は、この文書の要件にしない（第 1 版の 64 件と `busy` は削った）。 |
| P-PD-5 | `state` は 1 回だけ使える。callback で `state` が一致した時、成否に関わらず、その `state` を消費する。2 回目は知らない `state` として扱う。 |

### 6.5 【旧案】callback（U-d）

| ID | 提案 |
|---|---|
| P-CB-1 | 本体の router に route を 1 つ足す: `GET /oauth/callback`。他の method は 405。 |
| P-CB-2 | 接続元の範囲の検査（TCP の peer の address）は、`/mcp` と同じく当てる。接続単位の URL の検査（`repo` の必須）は、この path には当てない（browser の redirect は `repo` を持たない。対象は `state` の記録で決まる）。 |
| P-CB-3 | project の header は読まない（browser は付けない）。対象の接続・scope・command は、`state` の記録からだけ決める。 |
| P-CB-4 | 処理の順: (1) query の `state` を読む。無い・知らない・期限切れ・消費済みの時は 400 と固定の HTML を返し、何も変えない。(2) 記録を消費する（P-PD-5）。(3) query に `error` がある時は、`access_denied` なら `denied`、他は `provider_error` で `failed` にする。(4) `code` が無い時は `provider_error`。(5) token を交換する（6.6）。(6) 引渡し点へ渡す（6.7）。(7) 記録を `done` にする。 |
| P-CB-5 | 応答は固定の HTML で、成功・失敗の 2 種類の文だけを持つ。query の値、code、token、認可先の文を入れない。CSP は `default-src 'none'`。`Cache-Control: no-store` と `Referrer-Policy: no-referrer` を付ける。 |
| P-CB-6 | `redirect_uri` は、client の設定に登録した値（P-CL-1）をそのまま使う。開始（P-ST-5）と交換（P-TX-1）で、同じ値を 1 字も変えずに使う。待ち受けの host・port から外向きの URL を推測しない（remote の接続がある）。開始の前の検査は、設定がある事と、構文（P-CL-5）までである。その URI が利用者の browser から本体の `/oauth/callback` へ実際に届くかは配備ごとの事で、本体は実測しない（9 章の Q3）。 |
| P-CB-7 | 本体の log に、query の全体・code・state・token を出さない。 |

### 6.6 【旧案】token の交換（U-e）

| ID | 提案 |
|---|---|
| P-TX-1 | 本体が `token_endpoint` へ POST する。body は `application/x-www-form-urlencoded` で、`grant_type=authorization_code`、`code`、`redirect_uri`（開始の時と同じ値）、`client_id`、`code_verifier`。 |
| P-TX-2 | client の設定に secret がある時は、HTTP の Basic 認証で送る。無い時は付けない（public client）。 |
| P-TX-3 | redirect には従わない。待ち時間と、読む応答の body の大きさに限りを持つ。限りの値は実装の内部の値で、この文書は値を要件にしない（候補は 30 秒・64 KiB。内部の技術上の候補で、本人の合意では無い）。試験が短い・小さい値を注入できる作りにする。 |
| P-TX-4 | 成功は、status が 200 で、body が JSON の object で、`access_token`（空で無い string）を持つ時。他は全て `exchange_failed`。 |
| P-TX-5 | 応答の項目のうち、`access_token`・`token_type`・`refresh_token`・`expires_in`・`scope` を取り出し、引渡し点へ渡す。他の項目は捨てる。 |
| P-TX-6 | refresh（token の更新）、取消（revocation）は、この文書の範囲に入れない（9 章の Q4）。 |

### 6.7 【旧案】引渡し点（U-f）

| ID | 提案 |
|---|---|
| P-HD-1 | 引渡しの先は、共通側の資格情報の管理の登録の入口とする。#89 の図では `CredentialManager.put(scopeId, credentialRef, targetKey, values)` である（2.5 の S1）。手入力の登録（`register_submit`）と同じ入口へ渡す。OAuth の処理が渡す物は、開始の時に決めた scope、command の名前、P-TX-5 の値、受け取った時刻。受け取る物は成否だけ。 |
| P-HD-2 | 失敗の時、記録は `failed`（`store_failed`）にする。 |
| P-HD-3 | `credentialRef` と `targetKey` の決め方、`values` の中の名前、保管の形、共有、command への受渡し I/F は、#89 で確定する（G3 の「対応する仕様」）。この文書は決めない。OAuth の処理は、`put` の向こうを知らない。#89 の図は Sam の設計で、#89 のレビューの対象である。 |
| P-HD-4 | 引渡しの先として、現行の `register_submit` の経路（葉の stdin へ渡し、葉の process の中の `CredentialProvider.register` が配置する）を使う事は、提案しない。G3（配置をコマンド責務としない）と一致しないためである。 |

### 6.8 【旧案】client の設定の参照

| ID | 提案 |
|---|---|
| P-CL-1 | client の設定は本体の側が持つ。1 件は `{ client_id（必須）, redirect_uri（必須）, client_secret（任意） }` で、宣言の `client` の名前で引く。`redirect_uri` は、認可先に登録した値と同じ物を、設定する人が書く。 |
| P-CL-2 | 設定の置き場所は、本体の既存の state の根の側とし、宣言の `client` の名前で明示に参照する（2.5 の S2）。file の案は `<$XDG_STATE_HOME または $HOME/.local/state>/superbash/oauth-clients.json`（mode 0600。名前を key にした object）。資格情報の保存の根（3.6）と同じ決め方で、request・args からは決めない。file の名前と形は作成者の案である（9 章の Q2）。 |
| P-CL-3 | file が無い、file の形が違う、名前が無い、`client_id` が無い時、`authorize_start` は `client_unresolved` を返す。 |
| P-CL-4 | 設定の値は、道具の結果・log・葉の process の env に出さない。`redirect_uri` は `authorization_url` の query にだけ出る。 |
| P-CL-5 | `redirect_uri` が無い時、または構文が合わない時、`authorize_start` は `redirect_invalid` を返し、記録を作らず、認可先へ何も送らない。構文は、scheme が `http` か `https` の絶対 URI で、host があり、fragment と userinfo が無い事。TLS の要否と到達の可否は検査しない（配備ごとの事）。 |

### 6.9 【旧案】失敗の時の `reason`

| `reason` | 出る所 | 条件 |
|---|---|---|
| `invalid_request` | start・result | 引数の key・型・URI の形が合わない |
| `not_declared` | start | 宣言が無い、または `authorization` が無い |
| `redirect_invalid` | start | P-CL-5 |
| `scope_invalid` | start | project の header が型に合わない（状態が `invalid`） |
| `client_unresolved` | start | P-CL-3 |
| `unknown_handle` | result | P-RS-4 |
| `expired` | result | P-PD-3 |
| `denied` | result | callback の `error` が `access_denied` |
| `provider_error` | result | callback の `error` が他の値、または `code` が無い |
| `exchange_failed` | result | P-TX-4 |
| `store_failed` | result | P-HD-2 |
| `registration_failed` | `register_submit`・`register_status` | P-HK-7、P-HK-14、P-HK-18、P-HK-20 |
| `not_found` | `register_submit`・`register_status`・`register_cancel` | P-HK-10、P-HK-24、P-HK-40（第 8 版。6.10 系では `unknown_handle` の代り） |
| `invalid_input` | `register_submit` | P-HK-24、P-HK-39（第 8 版。6.10 系では `invalid_request` の代り） |
| `scope_unbound` | `register_submit`・`register_status`・`register_cancel` | P-HK-42（第 8 版。session の無い要求） |

知らない `state` の callback は、どの記録にも結び付かないので、道具の結果には出ない（browser に 400 を返すだけ）。

### 6.10 個別 command との協調による登録（第 3 版。第 4 版で 2.7 の G12・S10・S11 と、2.8 の G13・S12・S13 を足した。第 5 版で 2.9 の G14・S14・S15 を足した。第 6 版で 2.10 の G15・S16〜S20 を足した。第 7 版で 2.11 の S21 により 6.10.14 を足した）

この節は、G9・G10 を条件にして、S9 の設計案を #88 の範囲（共通の側の認可結果の取得・協調と、実証の条件）で具体にする。名前と型は S9・S10・S12 の物を使う。S9・S10・S12 は Sam の設計案で、本人の合意では無い。追加の入力は 6.10.9 に書いた。Gitea・GitHub・npm の個別の定義と実装は書かない（個別の command の Issue の対象）。3 つのサービスは、共通の側が支える認可の型の出所としてだけ引く。順序の図は #89 の図 `b4774e9` にある。password の型の再認証の入力は 6.10.13 に書いた。認可用の WebView の前提は 6.10.12 に書いた。この文書は図を写さない。

#### 6.10.1 認可の型

| 型 | 待つ物 | S9 が例に挙げるサービス | 共通の側が行う事 |
|---|---|---|---|
| callback 型 | 認可用の WebView（6.10.12）が、本体の callback の endpoint へ戻る | Gitea（1 回）、GitHub（install の後に利用者の認可があり、複数回） | `state` を発行し、callback を受け、`state` を照合して、戻りの値を登録の記録に置く |
| 照会型 | 個別の側が外部の完了を照会する。callback は来ない | npm（`doneUrl` の照会） | 個別の側が指定した時刻より後の `register_status` で、登録の葉を再び起動する |

共通の側は、型を宣言から知らない。開始と再開の結果の `wait` で知る（P-HK-6）。1 つの登録の中で、待ちが複数回続いてよい。追加の入力（6.10.9）は型では無く、開始と再開のどの結果にも現れてよい。callback 型と照会型のどちらとも一緒に使える。

#### 6.10.2 登録の葉の呼出し

| ID | 提案 |
|---|---|
| P-HK-1 | 共通側（本体）は、個別 command の実行コードの file を load・import・require しない。toolconfig の宣言に、実行コードの file path・module 参照の項目を作らない（G10、P-DEC-8）。 |
| P-HK-2 | 個別の処理は、宣言の `register.submit.command` が指す登録の葉を、既存の Runner で起動して求める。葉の解決は現行の `register_submit` と同じである（3.3）。呼出しのための新しい宣言の項目は足さない（S9）。 |
| P-HK-3 | 入力は stdin の 1 行の JSON だけで渡す（現行の `register_submit` と同じ経路。3.3）。`op` は `begin`（開始）と `resume`（再開）の 2 つである。 |
| P-HK-4 | `begin` の入力は、`input`（初期画面の `values`。P-ST-2 の検査を通った物）と、`context`（`registrationId`、`state`、`callbackUrl`。`callbackUrl` は設定がある時だけ）である。保管先を渡さない（G9）。 |
| P-HK-5 | `resume` の入力は、`event`、`context`、`start` の 3 つである。`event` は、callback の戻り（`type` が `callback`、`params` は callback の query の名前と値）、照会（`type` が `poll`）、追加の入力（`type` が `input`、`values`。S10）のどれかである。`context` は、前の結果が返した個別の側の値で、本体は中を読まず、変えずに返す。`start` は、本体が発行した値（`registrationId`、`state`、`callbackUrl`。`callbackUrl` は設定がある時だけ）で、`begin` の `context` と同じ形である（S12 の型の `start`）。`state` は起動のたびに新しい値である（P-HK-17）。本体は、発行した値を個別の側の `context` の中に入れない（S12）。S12 の型は `start` を省ける項目とし、複数 callback が必要な場合に保持すると書く。全ての `resume` で `start` を渡す事は作成者の案である（6.10.8 の 1）。 |
| P-HK-6 | 結果は stdout の 1 行の JSON（S9 の `RegistrationStep`）で、`kind` は 5 つである。`input`（`screen` は `title` と `fields`、`context`。S10。扱いは 6.10.9）、`interaction`（`url`、`wait`、`context`。`wait` は callback を待つか、`retryAfterMs` の後に照会するか）、`pending`（`retryAfterMs`、`context`）、`completed`（`target`、`credentials`）、`failed`（`reason`）。 |
| P-HK-7 | 本体は、葉の exit code・時間切れ・出力の大きさ・結果の形を検査する。合わない時は `registration_failed` とする（P-HK-20）。葉の stdout・stderr を、道具の結果・画面・Host・log に出さない。 |
| P-HK-8 | 登録の操作を、MCP の client や model が直接呼ぶ道具として公開しない。登録の記録と `context` は、普通の command の実行から読めない（S9）。 |

#### 6.10.3 画面との契約

| ID | 提案 |
|---|---|
| P-HK-9 | 画面は `register_submit({uri, values})` で登録を始める。本体は、`values` を検査し（P-ST-2）、登録 ID と `state` を作り、接続元（P-ST-3 の (6) の scope）・command・`values` に結び付けて記録してから、`begin` を求める。結果の `structuredContent` は `{registrationId, status, action?}` である。`action` は `{type: 'open', url}` で、`url` には、利用者に開かせる URL だけを入れる（第 8 版。2.12 の S22）。本体は、登録を始めた HTTP の MCP の session も記録に結び付ける（P-HK-10）。 |
| P-HK-10 | 道具を 1 つ足す。名前は `register_status`、入力は `registrationId` だけ、結果の形は P-HK-9 と同じである。第 8 版（2.12 の S22）: 登録を始めた HTTP の MCP の session からの要求にだけ答える。project が同じでも、別の session（別の接続）には答えない。別の session の時と、`registrationId` を知らない時は、どちらも `failed` と `not_found` を返し、2 つは結果から見分けられない（第 7 版までは、scope が同じ時だけ答え、`unknown_handle` を返すと書いた）。 |
| P-HK-11 | `status` は `waiting`・`input_required`・`completed`・`failed`・`cancelled`・`expired` である。`failed` の時だけ `reason`（6.9）を持つ。結果に、資格情報・認可 code・`context`・個別の側の理由の文を入れない。結果の text に URL と `registrationId` を入れない（P-ST-8 と同じ扱い）。`status` の名前は S21 による（第 6 版までは `input_required` を `input` と書いた）。 |
| P-HK-12 | 画面は、`action` の URL の表示を Host に求める。Host は、認可用の WebView で公式の画面を開く（G14、P-HK-30）。外部の既定の browser を代りに使わない。画面が Host に求める I/F は未決である（6.10.8 の 15）。SDK の `openLink` で既にできるとは扱わない（S14）。外部の site を画面の iframe に埋め込まない。個別 command は HTML・JS を作らず、browser・WebView・Host を操作しない（S9）。 |

#### 6.10.4 callback、state、再開

| ID | 提案 |
|---|---|
| P-HK-13 | 分担。本体: 登録 ID と `state` の発行、callback の受領、`state`・接続元・command の照合、二重の起動の防止、期限、登録の記録の保持、`put` の呼出し。個別の側: provider への HTTP、認可の URL の組立て、client の情報の解決、PKCE、code の交換、認可結果の取得と検証（S9）。本体は、認可先と交換の通信をしない。 |
| P-HK-14 | callback の endpoint は、本体の HTTP の route 1 つである。path は `GET /credential/callback` である（S9、S21。現行には無い。第 6 版までは候補と書いた）。`callbackUrl` は、本体の既存の HTTP の設定の明示の値を使い、待ち受けの host・port から推測しない（2.5 の S2、2.12 の S22）。推測した Host と、別の server を使わない（S22）。既存の設定のどこを使うかは、#50 の初めの実装と試験で照合する（S22。作成者は、この版で現行の設定を読んでいない）。設定が無い時、本体は `begin` に `callbackUrl` を渡さず、葉が callback を待つ `interaction` を返したら `registration_failed` とする（S9 は、callback の到達経路が用意できない対象で callback 型を成功扱いしないと書く）。照会型はそのまま進める。P-CB-2・P-CB-3・P-CB-5・P-CB-7 は、この route に同じに当てる。 |
| P-HK-15 | `state` は推測の難しい乱数で（作り方は P-ST-6 の `state` と同じ）、1 回だけ使える。callback の `state` が、無い・知らない・期限切れ・消費済みの時は 400 と固定の HTML を返し、何も変えない。一致した時は `state` を消費し、query の値を登録の記録に置く。本体は query の他の値を解釈しない。callback の処理の中では、登録の葉を起動しない。 |
| P-HK-16 | 再開は、`register_status` の時と、追加の入力を受けた時（P-HK-24）にだけ行う。(a) 記録に未処理の callback の値がある時は、`resume` を callback の `event` で求める。(b) 待ちが照会で、指定の時刻を過ぎた時は、`resume` を照会の `event` で求める。(c) 追加の入力を待つ時は葉を起動せず、`input_required` と、同じ `stepId`・`uri` を返す（P-HK-23）。(d) 他の時は葉を起動せず、今の `status` を返す。1 つの登録について、同時に起動する葉は 1 つだけである。起動の間に来た `register_status` は、葉を起動せず `waiting` を返す。 |
| P-HK-17 | `begin` と `resume` の結果の扱い。本体は、葉を起動するたびに新しい `state` を作って渡す。`input`: P-HK-22 に進む。`interaction`: `context` を記録に置き、callback を待つ時は、その起動で渡した `state` を、callback を待つ有効な値にし、`action` を返し、`waiting` とする。他の結果の時、その起動で渡した `state` は捨てる。`pending`: `context` を記録に置き、`retryAfterMs` が過ぎるまで葉を起動せず、`waiting` とする。`completed`: P-HK-18 に進む。`failed`: `failed`・`registration_failed` とする。 |
| P-HK-18 | `completed` の時、本体は、`target` が開始の時の入力と宣言に対応する事を確かめ、`scopeId`・`credentialRef`・`targetKey` を決めて、引渡し点（6.7）へ渡す。対応しない時は `registration_failed` とし、渡さない。保管に成功した時だけ `completed` にする。保管に失敗した時は `store_failed` である（P-HD-2）。対応の規則の具体形は #89 で確定する（9 章の Q1）。 |
| P-HK-19 | 登録の記録は、本体の memory の中だけに置く（P-PD-1 と同じ）。1 件の内容は、`registrationId`、今の `state`、command の名前、scope、接続単位の時の `repo`、`values`、個別の側の `context`、待ちの種別と次に照会できる時刻、未処理の callback の値、追加の入力を待つ時の `stepId` と入力の定義、作った時刻、`status` である。記録は期限を持ち、期限を過ぎた `waiting` は `expired` にする。画面が閉じた登録も期限で終わる。期限と照会の間隔の値は、この文書の要件にしない。試験が短い値を注入できる作りにする（P-PD-3 と同じ扱い）。 |
| P-HK-20 | 個別の側が返した失敗の理由の文は、道具の結果と画面へ返さない。`reason` は固定の値 `registration_failed` とする。葉を起動できない時、時間切れの時、結果の形が合わない時も、同じ値とする。作成者の案である。 |

#### 6.10.5 Token の手入力の禁止

| ID | 提案 |
|---|---|
| P-HK-21 | `register_submit` が受ける `values` は、秘密で無い入力（初期の入力と、追加の入力）である。例外は 1 つで、再認証の時の `password` の型の欄の値である（6.10.13。第 6 版で足した。S18〜S20）。宣言の `screen.fields` に、Token を入れさせる欄を置かない（G7、S9）。`type` が `password` の欄を持つ宣言の扱い（読込みで断るか、欄の型を消すか）は未決である（6.10.8）。初期の画面の宣言に、初回のログインの ID・password と Token の入力の定義を作らない（S19）。P-DEC-7 は、この項目に替える。 |

#### 6.10.6 既存案との差分

既存案は、第 2 版の提案（6.1〜6.9、7.1〜7.4）と、第 3 版の途中の案である。

| 既存案 | 今の扱い |
|---|---|
| 宣言 `authorization`（P-DEC-1・2・4・5、6.1.1 の候補 A・B） | 撤回する。G9 による。S9 の宣言の例に、取得方式の項目は無い。 |
| P-DEC-3（宣言に実値を書かない）、P-DEC-6、P-DEC-8 | 残す。 |
| P-DEC-7 | P-HK-21 に替える。 |
| 道具 `authorize_start`・`authorize_result`（6.2、6.3） | 撤回する。`register_submit` と `register_status` に替える。P-ST-2 の `values` の検査、P-ST-3 の (6) の scope の決め方、P-ST-8、P-RS-4〜P-RS-6 は残して当てる。 |
| 本体が認可の URL と PKCE の値を作る（P-ST-5、P-ST-6 の PKCE の部分） | 撤回する。個別の側が行う。`state` の作り方だけを残す。 |
| 認可要求の一時の記録（6.4） | 置き場所と期限の扱いを残す。内容は P-HK-19 に替える。本体は `code_verifier` と client の参照名を持たない。 |
| callback（6.5） | path の候補を替える（P-HK-14）。本体は query の `error`・`code` を解釈せず、交換と引渡しを callback の中で行わない（P-CB-4 の (3)〜(7) を撤回する）。P-CB-6 の `redirect_uri` は `callbackUrl` に替える。 |
| token の交換（6.6）、5.3 の案 X | 撤回する。交換は個別の側が行う（S9）。 |
| 引渡し点（6.7） | 残す。渡す値は `completed` の `credentials` である。 |
| client の設定（6.8） | 撤回する。client の情報は個別の側が解決する。本体に残る設定は callback の URL だけである（P-HK-14）。 |
| `reason`（6.9） | `invalid_request`・`not_declared`・`scope_invalid`・`unknown_handle`・`expired`・`store_failed`・`registration_failed` を残す。`redirect_invalid`・`client_unresolved`・`denied`・`provider_error`・`exchange_failed` は本体から出ない。個別の側の失敗は `registration_failed` になる。 |
| 7.3 の「`register_submit` の引数・検査・結果は変えない」「葉の process を起動しない」 | 撤回する。`register_submit` の結果を替え、登録の葉を起動する。 |
| 第 3 版の途中の案（呼出し方式を未決とした P-HK-1〜P-HK-10） | この節の P-HK-1〜P-HK-21 に替えた。 |
| 第 3 版（commit `f99de41`）の 6.10 | 追加の入力を足した（6.10.9）。`resume` の入力に `start` を足し、本体が発行した値と個別の側の `context` を分けた（P-HK-5）。`state` は葉の起動のたびに新しく作る（P-HK-17）。 |

#### 6.10.7 未実証の事項

この文書は、次のどれについても、成立を主張しない。1〜3・6〜8 は S9・S10 の 8 章が実証の条件として挙げる物、4・5 は作成者が足した物、9・10 は S12 が未確認・未検証と書く物、11 は G14・S14 が検証・実証の対象と書く物、12 は S18・S19 が未実証と書く物である。

1. 現行の Runner で、登録の葉を論理名から起動し、stdin で開始と再開を指定し、stdout の結果を本体の中だけに保つ事。S9 は「現行Runnerのstdout取込みを利用できるが、この内部結果の分離・非露出は未実証」と書く。
2. 実 Host が、認可用の WebView の開閉（下の 11）・`callServerTool`・resource の読出しに対応する事（9 章の Q5）。
3. 実環境の認可用の WebView から、callback の endpoint へ届く事（9 章の Q3）。
4. `--sandbox` の時、`sandbox.network` が偽の tool の葉は外部へ通信できない（3.6）。登録の葉が provider と通信できる条件。
5. 登録の葉を、`superbash-command` から model が起動できるか。できる時に、`begin`・`resume` の入力を作れるか（P-HK-8）。
6. callback 型（1 回）、callback 型（複数回）、照会型を、合成のサービスで通す事。
7. 各 provider の実物の前提（Gitea の client の設定、GitHub App の設定、npm の Token の実利用の条件）。この文書の対象では無い。
8. 個別の側が返した追加の入力の定義を、共通 App で表示し、選択し、再び送り、個別の側が選択値を検証した後で認可の URL を出す事（S10）。Gitea で要る権限と実機の対応の範囲（S10 は未検証と書く）。
9. npm の取得方式。S12 は、`npm login` で発行されるのは 2 時間のセッション Token で、package 単位に制限された Granular Token では無いと書く。S12 は、Granular Token の発行について、生成結果を手入力させず自動で受け渡せる公式の経路は未確認で、安全な認証経路が確定し実証されるまで、この方式を登録可能として扱わないと書く。この文書も、その間、この方式の登録を成功として扱わない（P-HK-29）。登録の成功と、2FA が要る後の publish の成功は別である。S12 は、実際の npm の認可・Token の発行・直接の publish の試験を行っていないと書く。第 6 版の注: 図 `213b38d`・`b4774e9` の 6.4 は、Granular Token の発行について、S12 の記載を、発行の API と再認証の順序の設計案に替えた（S16、S19）。図 `b4774e9` も、実際の npm の認可・Token の発行・直接の publish の試験を行っていないと書く。未実証の事は下の 12 に書いた。
10. GitHub の取得方式。S12 は、GitHub App の権限のカテゴリは App の登録の時に App の所有者が定義し、共通の画面の選択だけで Token の権限が変わるとはしないと書く。権限の異なる App が要るかは、S12 が検証対象と書く。既存の repository の選択と、新しい repository の作成の権限の関係は、S12 が未検証と書く。
11. Bantou の Host の認可用の WebView。G14 は、Bantou の PR #212 の Host は現状 open-link を既定ブラウザへ送る実装であると書く。S14 は、PR #212 の `docs/design/mcp-apps-host.md` と `mcp-app-host.ts` は現時点で既定 browser を開く契約（openExternal）で、本人の WebView の設計と食い違うと書く。作成者は PR #212 を読んでいない。次のどれも実証していない。(a) Host が認可用の WebView で公式の画面を開く正規の I/F。(b) callback または照会の完了を本体が検知した後で、Host が WebView を閉じ、共通 App が次の画面へ自動で進む事。(c) 認可用の WebView から callback の endpoint へ届く事。(d) 3 つの provider の公式の画面が WebView で動く事（この文書の対象では無い）。この文書は、これらが成立するまで、`openLink` で既にできるとは扱わず、既定の browser を代りにしない。
12. password の型の再認証の入力の非露出。S19 は、現行経路で履歴・ログ・非露出が成立することは未実証で、実証条件に合格するまで本番のパスワード受付を許可しないと書く。S18 は、非露出・メモリ寿命・他step/接続への流用防止を合成試験で実証してから実運用可と書く。次のどれも実証していない。(a) Host と Center が、`register_submit` の `values` の中の password の値を、履歴・確認の表示・通信の log・model へ出さずに本体へ転送する事。Bantou の側の事で、作成者は Bantou の code を読んでいない。(b) 本体が、値を道具の結果・画面の resource・log・stdout・stderr に出さない事。(c) 本体が、値を当該の登録の memory の記録の中だけに持ち、成功・失敗・取消・期限切れのどれでも破棄し、永続の保存に書かない事。(d) 値が、他の step・他の接続から使えない事。(e) 既存の Runner が登録の葉へ stdin で値を渡す時に、値が log と通常の command の出力へ出ない事。(f) `register_submit` が、通常の model の呼出しの経路から受け付けられない事（S19。現行の `register_submit` の公開の範囲は 3 章と #81 の仕様書にある）。これらの実証は、受入の必須の条件である（S21、P-HK-37）。この文書は、これらが成立するまで、再認証が要る方式の登録を成功として扱わない。第 6 版の「受付を既定で行わない」は取り下げた（P-HK-37）。8 章の T-47・T-48 は (b)〜(d) の本体の側の条件で、(a)(e)(f) を含まない。

#### 6.10.8 この節が決めない事

1. `resume` の `start` を、どの `resume` で渡すか。図 `d1a1a17` の型は `start` を省ける項目とし、複数 callback が必要な場合に保持すると書く。この文書は、全ての `resume` で渡す案を書いた（P-HK-5、P-HK-17）。
2. 取消の操作。S9 は状態 `cancelled` と「取消は共通側」を書くが、取消を求める操作を書かない。
3. callback の URL の設定の置き場所と形。
4. 期限、照会の間隔、葉の出力の大きさの限りの値。
5. 登録の葉の起動で、現行の env（`SUPERBASH_CREDENTIAL_ROOT` など。3.6）を渡すか。S9 は、登録の時に個別 command が資格情報を保存・配置する事を禁止と書く。
6. `type` が `password` の欄を持つ宣言の扱い（P-HK-21）。
7. `register_tool` から `register_command` への名前の変更（S9 は別途整合すると書く）。
8. `target` と、入力・宣言との対応の規則（#89）。
9. #81 の仕様書の `register_submit` の契約の直し。この文書は #81 の仕様書を変えない。
10. 共通 lib（`packages/commands/src/lib`）に、`begin`・`resume` の型や支援を置くか。
11. 具体の権限の候補、要る権限、組織の単位の限定（G12・S11 は未決と書く）。個別の command の事である。
12. `status` の `input` と、`step`（`stepId`・`uri`）の名前と形（P-HK-23）。
13. `text` の欄で秘密を求める入力の定義の扱い（P-HK-27）。
14. 追加の入力の欄の数と、選択肢の数の限りの値。
15. 画面が Host に認可用の WebView の表示を求める I/F と、完了を Host が知って WebView を閉じる連携の形。Bantou の側の事である。S14 は、確認・実証してから確定すると書く。
16. password の型の再認証の入力について、次の事。(a) password の欄の受付を有効にする切替えの形と置き場所（P-HK-37）。(b) 本体が「再認証の要求の有無」を検証する方法（S19 は Server が検証すると書くが、方法を書かない。P-HK-33）。(c) 「再送に必要な期間」の範囲（S19。何の再送かを図は書かない。P-HK-36）。(d) 2FA が classic の OTP だけを求める時の経路（S16 は、別の承認済み経路が確立しない限り未登録と書く）。(e) Host と Center の側の、値を履歴・確認の表示・log・model へ出さない仕組み。Bantou の側の事である。

第 7 版の注（2.11 の S21）: 上のうち、次は 6.10.14 で決まった。1（`resume` の `start` に次の callback の候補の `state` を入れる。P-HK-41）、2（取消の操作は `register_cancel`。P-HK-40）、3 のうち path（P-HK-42。設定の置き場所と形は決めていない）、7（名前は現行の `register_tool` のまま。P-HK-38）、12 のうち `status` の名前（P-HK-39）、16 の (a)（切替えを作らない。P-HK-37）と (c)（P-HK-36）。4 は P-HK-45 が扱い、具体の値は決めていない。新しく決めていない事を 1 つ足す。17. 2FA の後の再送で、password の値を葉へ渡す形（どの `resume` の入力に入れるか）。S21 は期間だけを書き、形を書かない。 第 8 版: 17 は P-HK-36 で決まった（個別の側が `context` に持つ。S22）。3 の設定は、既存の HTTP の設定の明示の値を使う（P-HK-14。使う箇所の照合は #50）。

#### 6.10.9 追加の入力（第 4 版。2.7 の G12・S10・S11）

個別の側は、サービス固有の選択（例: 求める権限）を利用者に求める時、結果 `input` で入力の定義を返す。本体は定義を共通の画面にし、入力を受けて、個別の側へ返す。

| ID | 提案 |
|---|---|
| P-HK-22 | 葉が `input` を返した時、本体は `screen` の形を検査する。`fields` の各項目は `name`・`label`・`type`・`required` を持つ。`type` は `text`・`select`・`multiselect`・`password` のどれかである（`password` は第 6 版で足した。扱いは 6.10.13）。`select` と `multiselect` は 1 つ以上の `options`（`value`・`label`）を持つ。`name` は重ならない。合わない時は `registration_failed` とする（P-HK-7）。合う時、本体は `stepId` を発行し、`stepId`・`screen`・`context` を記録に置き、`status` を `input_required` とする。 |
| P-HK-23 | `status` が `input_required` の時、道具の結果は、top level の `{registrationId, status, stepId, uri}` である（第 8 版。2.12 の S22。入れ物 `step` は作らない。第 7 版までは `{registrationId, status, step}` と書いた）。`uri` は、本体が `screen` から作る画面の resource の URI である。画面は、同じ共通 App の中で、この resource を読んで表示する（S10）。本体は、`title`・`label`・`options` の文字を文字として出し、HTML・JS として解釈させない。個別 command は HTML・JS を作らない（P-HK-12）。resource は、登録を始めた HTTP の MCP の session の要求にだけ返す（S22）。別の session の要求は、知らない URI の時と同じ扱いで断る（断り方は作成者の読みである。S22 は、画面を開始した session にだけ許すと書く）。 |
| P-HK-24 | 画面は `register_submit({registrationId, stepId, values})` で入力を返す。本体は順に確かめる。(1) 要求が、登録を始めた HTTP の MCP の session の物で、`registrationId` を知っている。合わない時は `not_found` である（P-HK-10 と同じ扱い。S22）。(2) 登録の `status` が `input_required` で、`stepId` が今の step の物である。(3) `values` の key が `fields` にあり、`required` の項目が空で無く、`text` の値は文字列、`select` の値は `options` の `value` の 1 つ、`multiselect` の値は `options` の `value` だけの配列である。(2) か (3) に合わない時は `invalid_input` を返し（S22。第 7 版までは `invalid_request`）、葉を起動せず、記録と step を変えない（利用者は同じ step で入れ直せる）。全て合う時、`stepId` を消費し、`resume` を追加の入力の `event` で求める（P-HK-5）。結果の形は P-HK-9 と同じである。消費した `stepId` の要求は (2) に合わない。 |
| P-HK-25 | 本体が行うのは、表示、入力の受領、形の検査（P-HK-24 の (3)）、step の相関だけである（S11）。本体は、選択肢の意味、権限の候補、機能と権限の対応を持たず、判定しない。選択値がサービスの上で妥当かの検証、求める権限の決定、認可の URL の組立ては個別の側が行う（G12）。本体は、葉が返した認可の URL を変えず、URL の中の権限の指定を検査しない。権限の指定を省かず明示する事は個別の側の責務である（S11）。具体の権限の候補と、組織の単位の限定は未決で、この文書は決めない（6.10.8 の 11）。 |
| P-HK-26 | 追加の入力は、`begin` と、どの `resume` の結果にも現れてよく、1 つの登録の中で複数回あってよい。1 つの登録が持つ待ちは、どの時も 1 種類である（callback、照会、追加の入力のどれか）。`input` の間も期限は進み、期限を過ぎた登録は `expired` にする（P-HK-19）。`input` の間は有効な `state` が無いので、届いた callback は 400 になる（P-HK-15、P-HK-17）。 |
| P-HK-27 | 追加の入力の欄に、Token・認可 code を入れさせない（G7、P-HK-21）。初回のログインの ID・password を入れさせる欄も作らない（S19）。`type` が `password` の欄は、再認証が要る時だけ使える（6.10.13。第 5 版までは `password` の型は無かった）。`text` の欄で秘密を求める定義を本体が見分ける方法は未決である（6.10.8 の 13）。追加の入力の `values` は、登録の記録と葉の stdin の他に出さない。 |

#### 6.10.10 旧案から引き継ぐ項目（第 4 版）

6.1〜6.9 と 7.1〜7.4 は旧案で、実装とテストの条件では無い（S11）。見出しに【旧案】と書いた。6.10 が番号で引く次の項目だけは、6.10 の一部として読む。旧案の他の項目は、6.10 の条件に入れない。

| 引き継ぐ項目 | 6.10 で引く所 |
|---|---|
| 旧案の P-DEC-3・P-DEC-6・P-DEC-8 | 6.10.6、P-HK-1 |
| 旧案の P-ST-2（`values` の検査） | P-HK-4、P-HK-9 |
| 旧案の P-ST-3 の (6)（scope の決め方） | P-HK-9 |
| 旧案の P-ST-6 のうち `state` の作り方 | P-HK-15 |
| 旧案の P-ST-8 | P-HK-11 |
| 旧案の P-RS-4〜P-RS-6 | P-HK-10、6.10.6 |
| 旧案の P-PD-1・P-PD-3 | P-HK-19 |
| 旧案の P-CB-2・P-CB-3・P-CB-5・P-CB-7 | P-HK-14 |
| 旧案の 6.7 の引渡し点（P-HD-2 の `store_failed` を含む） | P-HK-18 |
| 旧案の 6.9 の `reason` のうち、6.10.6 が残すと書く物 | P-HK-10、P-HK-18、P-HK-20、P-HK-24 |

8 章の T-01〜T-25 は旧案の試験で、条件では無い。

#### 6.10.11 個別の取得方式と公式の画面の差（第 4 版。2.8 の G13・S12・S13）

| ID | 提案 |
|---|---|
| P-HK-28 | 本体が知る待ちは、callback、照会、追加の入力の 3 つだけである（P-HK-26）。本体は、資格情報の取得方式（例: Web のログイン、Token の発行、App の導入）と、provider の公式の画面が何を選ばせるかを知らず、それで分岐しない（S13）。取得方式や対象の候補を利用者に選ばせる時、個別の側は `input` を使う（6.10.9）。provider の公式の画面が選ばせる事（例: 対象の組織と repository）を、本体は共通の画面で作り直さない（S12）。 |
| P-HK-29 | 本体が登録を `completed` にするのは、葉が `completed` を返し、保管に成功した時だけである（P-HK-18）。安全な取得の経路が成立しない方式について、個別の側は `failed` を返す（S12 の npm の例）。本体はこれを `registration_failed` とし、引渡し点を呼ばない（P-HK-20）。本体は、追加の入力で選ばれた対象や権限が、得た資格情報の実際の範囲を狭めるとは扱わない（S12）。資格情報の種類・寿命・範囲の確認は個別の側が行う。登録の `completed` は、後の command の実行の成功を意味しない。 |

#### 6.10.12 認可用の WebView（第 5 版。2.9 の G14・S14・S15）

| ID | 提案 |
|---|---|
| P-HK-30 | 認可の公式の画面は、Bantou の Host の認可用の WebView で開く。全ての provider に共通の前提で、本体は provider で分けない（G14）。外部の既定の browser を代りに使わない。認可用の WebView は、画面（MCP App の sandbox の iframe）とは別の物である（S14）。 |
| P-HK-31 | 完了の検知は本体が行う。callback 型は callback の受領と `state` の照合、照会型は照会の `resume` の結果である（6.10.1）。画面は `register_status` の結果の `status` で完了を知る（P-HK-10）。WebView を閉じる事と、共通 App へ戻す事は Host が行う。本体と個別 command は、WebView を開閉する操作を持たない。利用者の手動の復帰を、成功の条件にしない（S14）。第 8 版（2.12 の S22）: 登録の途中で新しい `action` が来た時も、Host は前の WebView を閉じて、新しい `action` の URL へ切り替える。Host の外部の browser で代りに開く事はしない。Host が完了を知る経路は未決である（6.10.8 の 15）。 |
| P-HK-32 | 待ちの後の結果が `input` の時、共通 App は、利用者の操作無しに追加の入力の画面へ進む（S14 の npm の例は、ログインが先で、入力が後である）。待ちと追加の入力の順序は個別の側が決め、本体は順序で分岐しない（6.10.1）。callback への応答は、秘密を含まない共通の応答に限る（S14）。 |

#### 6.10.13 password の型の再認証の入力（第 6 版。2.10 の G15・S16〜S20）

この節は Sam の技術決定（S18〜S20）を共通の側の条件にした物で、本人の合意では無い。非露出は未実証である（6.10.7 の 12）。本体は、npm を含むどの provider の名前でも分岐しない（S17、P-HK-28）。

| ID | 提案 |
|---|---|
| P-HK-33 | 個別の側は、利用者の再認証が要る時だけ、`input` の `fields` に `type` が `password` の欄を返せる（S19）。本体は、その欄を共通の画面の password の入力の欄として出す。別の秘密入力のサービスと、新しい認証の server を作らない（S18、S19）。Token を入れさせる欄と、初回のログインの ID・password を入れさせる欄は作らない（G7、S19、P-HK-27）。生成済みの Token を利用者に写させて入れさせる代りの方法をとらない（S16）。欄が再認証の物かを本体が確かめる方法は未決である（6.10.8 の 16 の (b)）。 |
| P-HK-34 | 画面は、password の欄の値を、他の追加の入力と同じ `register_submit({registrationId, stepId, values})` で返す。本体の検査は P-HK-24 と同じで、password の欄の値は文字列である。本体は、値を `resume` の追加の入力の `event` の `values` に入れ、既存の Runner 経由で登録の葉の stdin へ渡す（P-HK-5、S19）。本体は、値の中身を解釈せず、発行の要求・2FA の応答・結果の検証を行わない（S17、7.5）。再認証の後で provider の公式の画面での確認が要る時、葉は今の型の `interaction` を返し、本体は他の待ちと同じに扱う（6.10.1、P-HK-30）。 |
| P-HK-35 | 本体は、password の欄の値を、道具の結果（text と `structuredContent`）、画面の resource、log、本体の stdout・stderr、失敗の文に出さない（S18、S20）。検査に合わない時の `invalid_request` の結果にも、値を入れない。本体は、値を memory の登録の記録の中だけに持ち、file と、資格情報の保管（`put` の向こう）に書かない。値は永続の管理の対象では無い（S20）。本体が引渡し点へ渡すのは、葉が `completed` で返した資格情報だけである（P-HK-18）。 |
| P-HK-36 | 本体は、password の欄の値を、登録が `completed`・`failed`・`cancelled`・`expired` のどれかになった時に破棄する（S18〜S20）。本体が値を持つ期間は、S21 が書く「同じ発行＋2FA再送まで」である（第 6 版は範囲を未決と書いた）。値は memory の中だけに持ち、永続の保存に書かない（S21）。第 8 版（2.12 の S22）: 同じ発行と 2FA の後の再送で要る一時の値は、個別の側が `context` に入れて持つ。本体は `context` を、中身を見ない値として memory に持ち、登録が終った時に破棄する。再送のための新しい I/F は作らない。S22 は #89 も同じと書く（作成者は #89 の側の記載を確かめていない）。`stepId` は 1 回で消費し、消費した `stepId` の要求と、別の scope からの要求では、値は葉へ渡らない（P-HK-24。S18 の「他step/接続への流用防止」）。 |
| P-HK-37 | 第 7 版で替えた。本体は、password の欄の受付のための独自の配備の切替えの設定を持たない（S21）。第 6 版の「既定で断る」「切替えを 1 つ持つ」は作成者の案で、取り下げる。代りに、保護再認証の password の型の step と、登録専用の `register_submit` の非露出の実証（6.10.7 の 12）を、受入の必須の条件にする（S21）。実証が済むまで、再認証が要る方式の登録を成立したと扱わない（S19 の「本番のパスワード受付を許可しない」、P-HK-29）。 |

#### 6.10.14 S06 の最終レビューで決まった事（第 7 版。2.11 の S21・G16）

この節は Sam の技術判断（S21）を条件にした物で、本人の合意では無い。6.10.1〜6.10.13 と違う所は、この節を採る。S21 が書かず作成者が足した所は、各項目に作成者の案と書いた。

第 8 版の注（2.12 の S22）: P-HK-39・P-HK-40・P-HK-42 を直し、P-HK-9・P-HK-10・P-HK-14・P-HK-16・P-HK-23・P-HK-24・P-HK-31・P-HK-36 を合わせた。6.10.1〜6.10.13 と 7.5 に、6.10 系の道具の結果として `unknown_handle`、`invalid_request`、入れ物 `step`、「同じ scope」と書く所が残っていれば、順に `not_found`、`invalid_input`、top level の `stepId`・`uri`、「登録を始めた HTTP の MCP の session」と読む。

| ID | 提案 |
|---|---|
| P-HK-38 | 公開の道具の名前。登録の起点は現行の `register_tool` のままで、名前を替えない。登録の道具は、`register_submit`（開始と、step の入力）、`register_status`、`register_cancel` の 3 つである。3 つは App の登録専用で、同じ登録 ID と、同じ接続の相関（P-HK-10 の scope）で扱う（S21）。 |
| P-HK-39 | `status` は `waiting`・`input_required`・`completed`・`failed`・`cancelled`・`expired` である（S21）。6.10.1〜6.10.13 と 8 章が `status` の値として書く `input` は `input_required` と読む。葉の結果の `kind` の `input` は変えない。`input_required` の時、結果は top level の `{registrationId, status, stepId, uri}` である。入れ物 `step` は作らない（第 8 版。2.12 の S22。第 7 版は入れ物 `step` を作成者の案として残した）。`action` は `{type: 'open', url}` で、UI 専用の URL である（S21、S22）。失敗の `reason` の名前は、別の session と知らない登録 ID が `not_found`、無効な step と値が `invalid_input` である。現行の code の既存の値と衝突する時だけ、既存の名前を採る（S22。作成者は、この版で現行の code の値と照合していない）。開始の `register_submit` の `values` の検査（P-ST-2）に合わない時も `invalid_input` とする（作成者の読みである。S22 は「無効step/値」と書く）。画面が利用者に開かせる URL だけを入れ（P-HK-9）、結果の text に入れない（P-HK-11）。 |
| P-HK-40 | `register_cancel`。入力は `registrationId` だけである。登録を始めた HTTP の MCP の session で無い時（project が同じでも）と、`registrationId` を知らない時は、どちらも `failed` と `not_found` を返し、何も変えない（P-HK-10 と同じ扱い。S22）。`waiting` か `input_required` の登録は `cancelled` にし、有効な `state` と `stepId` を無効にし、記録の `context`・未処理の callback の値・password の欄の値を破棄し、引渡し点を呼ばない。取消が成った時の結果は `{registrationId, status: 'cancelled'}` である。既に終った登録では、何も変えず、今の `status` を保って返す（S22。第 7 版は作成者の案と書いた）。入力の形は作成者の案である。葉の起動の間に来た取消の競合は、#47 と #50 の合成の試験で確定する（S22、P-HK-46）。S22 は「put禁止を条件」と書く。作成者は、取消の後に引渡し点（`put`）を呼ばない事と読んだ。 |
| P-HK-41 | `stepId` と `state` は本体が発行し、1 回だけ使える（S21）。`resume` の `start` の `state` は、次の callback の候補の値で、その起動の結果の `wait` が callback の時だけ有効になる（P-HK-5、P-HK-17 と同じ）。本体は、callback の query から照合済みの `state` を除き、残りを記録に置いて、`resume` の callback の `event` の `params` にする（S21。P-HK-15 に足す）。 |
| P-HK-42 | callback は、既存の HTTP の Server の上の `/credential/callback` で受ける（S21、P-HK-14）。callback のための別の待ち受けを作らない。認可用の WebView からの到達と、provider に前もって登録した URI での実証は必須である（S21。未実証。6.10.7 の 3・11）。第 8 版（2.12 の S22）: 登録は HTTP の時だけである。stdio で動く本体での登録は対象の外である（第 7 版は callback 型の範囲の外と書いた）。session の無い要求は `scope_unbound` で断る（`scope_unbound` は、第 1 版が header の無い接続を断る案に使い、第 2 版で撤回した名前である。ここでは session の無い要求に使う）。 |
| P-HK-43 | 通常の MCP の経路（登録専用で無い道具）は、登録専用の stdin（`begin`・`resume`）、登録 ID、`put` を持たない。秘密を model・履歴・log に出さない（S21。P-HK-8 に足す）。現行でこれが成立するかは未実証である（6.10.7 の 5・12）。 |
| P-HK-44 | 個別の側が、権限の候補、URL、code の交換、照会、refresh などを実装する。本体は provider で分岐しない（S21、P-HK-13、P-HK-28）。refresh の時点と、本体からの求め方は、この文書は決めない。 |
| P-HK-45 | 時間と大きさの限り。登録の葉の起動の時間と出力の大きさは、既存の Runner の上限で固定する。試験は fixture の条件で固定する。無制限にしない（S21）。上限の具体の値は、この文書に書かない。作成者は、この版で現行の Runner の値を読み直していない。 |
| P-HK-46 | Issue の分担（S21）。callback と照会の event の相関・期限・取消・再開の時点は #50。S21 が「状態機械及びRunner内部respond」と書く物は #47。store は #96。画面は #48。試験は #95（題は「callback・完了照会・WebView復帰の独立試験を実装する」）で、順序は #95 の試験が先、#50 の実装が後である（G16）。具体の provider と Host の経路は、個別の仕様・#48・Bantou に依り、未実証である（S21）。この文書の P-HK の各項目を、どの Issue が実装するかの対応は、この文書は書かない。 |

## 7. 責務と依存（S04）

第 4 版の注: 7.1〜7.4 は旧案（第 2 版の案）の表と図で、実装とテストの条件では無い。今の責務と依存は 7.5 だけである。本文は経緯として残す。

第 7 版の注（2.11 の S21）: 7.1〜7.4 は履歴である。正本は 7.5 だけである。

### 7.1 【旧案】責務の表

| 物 | 行う事 | 行わない事 |
|---|---|---|
| 本体の OAuth の処理（新しい module。例 `packages/superbash/src/mcp/oauth.rs`） | U-b・U-d・U-e・U-g、引渡し点の呼出し | 保管の形を決める事、provider ごとの分岐、token の更新 |
| 本体の `http.rs` | route `GET /oauth/callback` を足す | 認証、TLS |
| 本体の `config.rs`・`toolconfig.schema.json` | 宣言 `authorization` の型と検査 | 実値を持つ事 |
| 本体の `apps.rs`・`server.rs` | 道具 2 つの定義と振分け | — |
| 画面（`mcp-app/register.js`。#48 の責務） | `authorization` のある宣言で開始の button を出す。`authorize_start` を呼び、`ui/open-link` を頼み、`authorize_result` を問い合わせて結果を出す | 外部への通信、token を扱う事 |
| 共通 lib（`packages/commands/src/lib`） | 何も足さない | OAuth の処理 |
| 個別 command | `authorization` を宣言する。渡された資格情報を使う（G3） | 開始・callback・交換・配置 |
| 資格情報の管理（共通側。#89） | `put` の向こう: 保管・識別・共有・command への受渡し | — |

### 7.2 【旧案】画面との依存

- 登録の起点は `register_command`（現行の `register_tool`）である（2.5 の G5）。その結果の `uri` で共通 App が画面を出し、`authorization` のある宣言では、画面の認可の開始の button が `authorize_start` を呼ぶ。画面を経ずに OAuth を始める入口は作らない。
- 画面は、`authorize_start` の `structuredContent.authorization_url` を、App の SDK の `openLink` で Host へ渡す。画面の CSP は変えない。
- Host が `ui/open-link` に対応しない・断る時、画面は URL を画面の中に字で出し、利用者が自分で開く。この時も URL は model に渡らない。
- 画面の問合せの間隔と回数は、#48 の側で決める。本体は間隔に依らない（P-RS-5）。
- 本体の 2 つの道具は、画面が無くても呼べる（試験は画面を使わない）。URL Mode（#51）が後から同じ本体の処理を使う事を妨げない。

### 7.3 【旧案】`register_submit`（#81 の仕様書）との関係

- `register_submit` の引数・検査・結果は変えない。
- `authorize_start`・`authorize_result` は `register_submit` を呼ばない。葉の process を起動しない。
- 手入力の登録（`register_submit`）と OAuth の取得の結果は、同じ共通側の管理の入口（#89 の図の `put`）へ入る。`register_submit` の側を `put` へつなぐ変更は #89 の対象で、この文書では決めない。
- #81 の仕様書の S-04（配置は command の側の専用メソッド）と G3 の不一致（2.3）は、この文書では解かない（9 章の Q1）。

### 7.4 【旧案】依存の向き

```mermaid
flowchart LR
  DECL[宣言 authorization（command の package）] --> OAUTH[本体の OAuth の処理]
  CL[client の設定（本体の側）] --> OAUTH
  APP[画面 #48] -->|道具 2 つ| OAUTH
  RC[register_command（現行の register_tool）] -->|結果の uri| APP
  OAUTH -->|put| STORE[資格情報の管理 #89]
  STORE -.->|受渡し I/F は #89 で確定| CMD[個別 command]
```

本体の OAuth の処理は、個別 command の code と、特定の provider に依らない。

### 7.5 6.10 を採る時の責務と依存（第 3 版）

| 物 | 行う事 | 行わない事 |
|---|---|---|
| 本体（`apps.rs`・`server.rs` と、登録の記録の新しい module） | 登録 ID と `state` の発行、登録の記録、登録の葉の起動（既存の Runner 経由）、結果の検査、callback の受領と照合、二重の起動の防止、期限、`put` の呼出し、`register_submit`・`register_status`・`register_cancel`、追加の入力の画面の生成・入力の形の検査・step の相関 | provider への HTTP、認可の URL の組立て、PKCE、code の交換、個別 command の実行コードの load・import・require、provider ごとの分岐、取得方式ごとの分岐、選択肢の意味の解釈、権限の判定、provider の公式の画面が選ばせる事の作り直し、WebView の開閉、再認証の password の中身の解釈、その値の永続の保存と、道具の結果・log への出力（6.10.13） |
| 本体の `http.rs` | callback の route を 1 つ足す | 認証、TLS |
| 画面（`mcp-app/register.js`。#48 の責務） | 初期の入力、追加の入力、`register_submit`、認可の URL の表示を Host に求める事（I/F は未決。6.10.8 の 15）、`register_status` の問合せ、待ち・完了・失敗の表示 | 外部への通信、Token の入力、個別 command の HTML・JS の実行 |
| 既存の Runner | 論理 command の解決と起動（現行のまま） | — |
| Bantou の Host（この repository の外） | 認可用の WebView の開閉、完了の後で共通 App へ戻す事（G14。未実証。6.10.7 の 11）。`register_submit` の password の値を、履歴・確認の表示・log・model へ出さずに転送する事（S18〜S20。Host と Center。未実証。6.10.7 の 12） | — |
| 個別 command の登録の葉 | `begin`・`resume` の処理。サービス固有の差分の知識（認可先、client の情報、権限の候補と選択値の検証、権限を明示した認可の URL、交換、結果の検証）を持つ（G9、G12） | 資格情報の保存・配置、保管先を選ぶ事（G3、G9）、browser・WebView・Host の操作、callback の受領、HTML・JS の生成 |
| 資格情報の管理（共通側。#89） | `put` の向こう: 保管・識別・共有・command への受渡し | — |

依存の向きは、本体 → 既存の Runner → 登録の葉である。本体と登録の葉の間は process の境界で、やり取りは stdin と stdout の 1 行の JSON だけである。本体は、個別 command の code と、特定の provider の名前に依らない。手入力の登録は無くなり（G7）、資格情報が `put` へ入る経路は、登録の葉が `completed` を返した時の 1 つである。

## 8. 提案を承認した場合のテスト条件（S04）

この章は 5〜7 章の【提案】が承認された時だけ有効になる。全て、合成の command（fixture の toolconfig）と、合成の認可先で確かめる。実 Host、実在の provider、実の秘密、#46 は要らない。

第 4 版の注: T-01〜T-25 は旧案（第 2 版の案。本体が開始・交換を全て行う形）の試験で、実装とテストの条件では無い。今の条件の候補は T-26 以降だけである。T-26 以降は、合成の登録の葉（fixture の toolconfig の `register.submit.command` が指す葉。stdin の `op` に応じて、試験が指定した結果を stdout に 1 行で返し、受けた stdin を記録する）と、引渡し点の代わりの物で確かめる。本体は外部と通信しないので、合成の認可先は要らない。T-26 以降が通っても、6.10.7 の未実証の事項（実 Host、実の browser からの到達、実物の provider）が成立したとは言わない。

合成の認可先: 試験の process が loopback で起こす HTTP の server。`/authorize` は、受けた query を記録し、指定された応答（code と state を付けた redirect、または `error` を付けた redirect）を返す。`/token` は、受けた body と header を記録し、`code_verifier` の SHA-256 が `/authorize` で受けた `code_challenge` と一致する時だけ、指定された token の応答を返す。試験は browser を使わず、HTTP の client で `authorization_url` と callback を順にたどる。

引渡し点は、試験では、受けた値を記録する代わりの物に差し替える（`put` の代わり。#89 の実装を要しない）。期限（P-PD-3）と、交換の待ち時間・大きさの限り（P-TX-3）は、試験が短い・小さい値を注入する。実時間で長く待つ試験は作らない。

| ID | 対応 | 入力 | 期待結果 |
|---|---|---|---|
| T-01 | P-ST-4〜6、P-CB-4、P-TX-1・4・5、P-HD-1、P-RS-3 | project の header が正しい接続で、`register_tool`（`register_command`）を呼び、その結果の `uri` で `authorize_start`。URL をたどり、合成の認可先が code を返し、callback へ届く。`authorize_result` を呼ぶ | start は `handle`・`authorization_url`・`expires_in` を返す。URL の query は P-ST-5 の通りで、`code_challenge_method` は `S256`。`/token` は P-TX-1 の body を受ける。引渡し点は 1 回呼ばれ、scope（その project）・command の名前・token の値が合う。callback の応答は成功の HTML。result は `done` |
| T-02 | P-RS-3、P-PD-3 | T-01 の start の直後（callback の前）に `authorize_result` | `pending`。`isError` は偽 |
| T-03 | P-CB-4 の (3)・(4)、6.9 | (a) 合成の認可先が `error=access_denied` と state を返す。(b) `error=server_error` と state を返す。(c) state だけを返し、`code` も `error` も無い | どれも `/token` は呼ばれない。引渡し点は呼ばれない。result は (a) `failed`・`denied`、(b)・(c) `failed`・`provider_error` |
| T-04 | P-PD-3 | 期限を短い値に注入する。start の後、時刻を期限より先へ進めてから callback | callback は 400。`/token` は呼ばれない。result は `failed`・`expired` |
| T-05 | P-CB-4 の (1) | 記録に無い `state` で callback | 400。`/token` は呼ばれない。既存の `pending` の記録は `pending` のまま |
| T-06 | P-PD-5 | T-01 の callback を、同じ `state` でもう 1 回送る | 2 回目は 400。`/token` と引渡し点の呼出しは 1 回のまま。result は `done` のまま |
| T-07 | P-RS-4 | (a) project `a` で start。project `b` の接続、header の無い接続から、同じ `handle` で result。(b) header の無い session S1 で start。header の無い別の session S2 から、同じ `handle` で result | どれも `failed`・`unknown_handle`。開始した側（project `a`、session S1）からの result は影響を受けない |
| T-08 | P-ST-3 の (6) | (a) header の無い接続で start し、T-01 と同じにたどる。(b) 型に合わない header の接続で start | (a) 開始でき、result は `done`。引渡し点が受ける scope は、その接続の session の単位で、project の単位では無い。(b) `scope_invalid`。記録は増えない |
| T-09 | P-DEC-2・4 | `authorization` に知らない key がある toolconfig、`http` で loopback で無い endpoint、fragment・userinfo のある endpoint、型に合わない `client` | 読込みが誤りで終わる |
| T-10 | P-ST-3 の (5)、P-CL-3 | `authorization` の無い宣言の URI で start。`client` の名前が設定に無い状態で start | `not_declared`、`client_unresolved` |
| T-11 | P-TX-4 | `/token` が 400 を返す、JSON で無い body を返す、`access_token` の無い JSON を返す | どれも result は `failed`・`exchange_failed`。引渡し点は呼ばれない |
| T-12 | PKCE（P-ST-6、P-TX-1） | T-01 と同じ。合成の認可先は verifier を確かめる | 一致する（`/token` が成功を返す）。verifier は 43 文字以上で、start の結果と URL に出ない |
| T-13 | P-ST-8、P-RS-6、P-CB-5・7、P-CL-4 | T-01・T-03・T-11 の全ての道具の結果（text と `structuredContent`）、callback の応答、本体の stdout・stderr | 合成の code・`access_token`・`refresh_token`・verifier・`client_secret` の文字列を含まない。start の結果の text は `authorization_url`・`handle`・`state` を含まない |
| T-14 | P-HD-2 | 引渡し点が失敗を返す | result は `failed`・`store_failed`。callback の応答は失敗の HTML |
| T-15 | P-ST-3 の (8)、P-CB-6、P-CL-5 | client の設定の `redirect_uri` が、無い・相対の URI・scheme が `http` と `https` の他・fragment がある・userinfo がある、の各状態で start | どれも `redirect_invalid`。記録は増えない。合成の認可先は要求を受けない |
| T-16 | P-TX-2 | secret のある client、無い client で T-01 | secret のある時だけ、`/token` が Basic 認証の header を受ける |
| T-17 | P-CB-1・2 | `POST /oauth/callback`。接続元の範囲の外からの `GET /oauth/callback`。接続単位の本体で `repo` の無い callback | 405。403。`repo` の検査では断られない |
| T-18 | P-ST-1、P-RS-1、7.3 | `tools/list` | `authorize_start`・`authorize_result` がある。`register_tool`・`register_submit` の定義は変わらない（`visibility` の値は、この試験の合否にしない） |
| T-19 | 7.1、P-DEC-6 | 本体の OAuth の module と宣言の型を、provider の名前（例: `github`）で探す | 0 件 |
| T-20 | P-ST-2、P-ST-7、P-RS-2 | start に `uri` 以外の key、string で無い `uri`、画面の URI で無い `uri`。result に `handle` 以外の key、string で無い `handle` | どれも `isError` は真で、`structuredContent` は `{ reason: invalid_request }` だけ。記録は増えない |
| T-21 | P-RS-5 | T-01 の後と T-03 の後に、同じ `handle` で result を 2 回呼ぶ | 2 回とも同じ答え（`done`、`failed`・`denied`） |
| T-22 | P-TX-3 | `/token` が 302 を返す。`/token` が待ち時間を越えて応答しない（待ち時間は短い値を注入する）。`/token` が大きさの限りを越える body を返す（限りは小さい値を注入する） | どれも result は `failed`・`exchange_failed`。302 の先は要求を受けない。引渡し点は呼ばれない |
| T-23 | P-CB-3、P-CB-6、P-PD-2 | client の設定の `redirect_uri` を、待ち受けの host・port と違う host 名・port の値にして T-01 を行う（callback は、試験が本体の `/oauth/callback` へ直接送る）。callback の要求に、start の時と違う値の project の header を付ける | `/authorize` と `/token` が受ける `redirect_uri` は、設定の値と 1 字も違わない。待ち受けの host・port は入らない。引渡し点が受ける scope は start の時の値 |
| T-24 | P-DEC-3、P-DEC-5、P-TX-5 | (a) `authorization` に `client_id`・`client_secret` の key を書いた toolconfig。(b) `authorization` と `submit` の両方を持つ toolconfig、`authorization` があり `screen.fields` が空の toolconfig。(c) `/token` が P-TX-5 の 5 項目の他の項目も返す | (a) 読込みが誤りで終わる。(b) 読める。(c) 引渡し点が受けるのは 5 項目だけ |
| T-25 | P-PD-1 | start の後、本体を起動し直してから、callback と result | callback は 400、result は `failed`・`unknown_handle`。本体の state の directory に、認可要求の記録の file は無い |
| T-26 | P-DEC-8、P-HK-1 | `register` に、実行コードの file path・module 参照の key（例: `handler`）を書いた toolconfig。`toolconfig.schema.json` の `register` の定義と、宣言の型 | 読込みが誤りで終わる。schema と型に、その項目は無い |
| T-27 | P-HK-2〜P-HK-6、P-HK-9〜P-HK-11、P-HK-13、P-HK-15〜P-HK-18、P-HD-1 | callback 型（1 回）。`register_tool` の結果の `uri` で `register_submit`。葉は `begin` に callback を待つ `interaction` を返す。試験が callback の route へ、`state` と合成の code を送る。`register_status` を呼ぶ。葉は `resume` に `completed` を返す | `register_submit` の結果は `registrationId`・`waiting`・`action`（葉が返した URL）。葉が受けた stdin は 1 行の JSON で、1 回目は `op` が `begin`（`input` は `values`、`context` は `registrationId`・`state`・`callbackUrl`）、2 回目は `op` が `resume`（callback の `event` と、葉が返した `context`）。callback の応答は固定の HTML。`register_status` は `completed`。引渡し点は 1 回呼ばれ、scope・command・`credentials` が合う。本体は外部へ HTTP を送らない |
| T-28 | P-HK-15、P-HK-17 | callback 型（複数回）。葉は、1 回目の `resume` に、callback を待つ `interaction` をもう 1 度返す。試験は、(a) 1 回目の `state` でもう 1 度 callback を送り、(b) 新しい `action` に結び付く `state` で callback を送る | 1 回目の `resume` の後の `register_status` は `waiting` と新しい `action`。(a) は 400 で、葉は起動されない。(b) の後の `register_status` で 2 回目の `resume` が起こり、`completed`。引渡し点は 1 回 |
| T-29 | P-HK-6、P-HK-16、P-HK-17 | 照会型。葉は `begin` に、照会を待つ `interaction`（`retryAfterMs`）を返し、1 回目の `resume` に `pending`、2 回目に `completed` を返す。試験は時刻を注入し、指定の時刻の前と後に `register_status` を呼ぶ | 時刻の前の `register_status` は葉を起動せず `waiting`。後の `register_status` で `resume`（照会の `event`）が 1 回ずつ起こる。最後は `completed`。callback の route は要求を受けない |
| T-30 | P-HK-15 | `state` が、無い・記録に無い・消費済みの callback | どれも 400。登録の記録は変わらない。葉は起動されない |
| T-31 | P-HK-10 | (a) project `a` で開始し、project `b` の接続と、header の無い接続から、同じ `registrationId` で `register_status`。(b) 記録に無い `registrationId` で `register_status`。(c) project `a` の別の HTTP の MCP の session から、同じ `registrationId` で `register_status`（第 8 版） | どれも `failed`・`not_found` で、結果は同じ形である。葉は起動されない。開始した側からの `register_status` は影響を受けない |
| T-32 | P-HK-16 | T-27 の callback の後、葉が `resume` に応えるまでの間に、`register_status` をもう 1 つ送る | 葉の `resume` の起動は 1 回。間の `register_status` は `waiting`。引渡し点は 1 回 |
| T-33 | P-HK-7、P-HK-20 | 葉が、0 で無い exit code で終わる、時間切れ（短い値を注入する）、JSON で無い出力、`kind` を知らない結果、大きさの限りを越える出力（小さい値を注入する）、`failed` と理由の文、を返す。`begin` と `resume` のそれぞれで行う | どれも `failed`・`registration_failed`。引渡し点は呼ばれない。道具の結果に、葉の stdout・stderr と理由の文は出ない |
| T-34 | P-HK-8、P-HK-11、P-CB-5、P-CB-7 | T-27〜T-29・T-33 の全ての道具の結果（text と `structuredContent`）、callback の応答、本体の stdout・stderr。`tools/list` | 合成の code・`credentials` の値・`context` の値を含まない。結果の text は URL と `registrationId` を含まない。`tools/list` に `register_submit`・`register_status` があり、`begin`・`resume` を直接求める道具と、`authorize_start`・`authorize_result` は無い |
| T-35 | P-HK-18、P-HD-2 | (a) 葉が、開始の時の入力に対応しない `target` で `completed` を返す。(b) 引渡し点が失敗を返す | (a) `failed`・`registration_failed`。引渡し点は呼ばれない。(b) `failed`・`store_failed` |
| T-36 | P-HK-19 | 期限を短い値に注入する。開始の後、時刻を期限より先へ進めてから、callback と `register_status`。別に、開始の後に本体を起動し直してから、callback と `register_status` | 期限: callback は 400、`register_status` は `expired`、葉は起動されない。起動し直し: callback は 400、`register_status` は `failed`・`not_found`。本体の state の directory に、登録の記録の file は無い |
| T-37 | P-HK-14、P-CB-2、P-CB-3 | (a) callback の URL の設定が無い本体で、葉が callback を待つ `interaction` を返す。(b) 同じ本体で照会型（T-29）。(c) 設定の値を、待ち受けの host・port と違う値にして T-27。(d) callback の route への `POST`、接続元の範囲の外からの `GET` | (a) `begin` の `context` に `callbackUrl` は無い。結果は `failed`・`registration_failed`。(b) `completed` まで進む。(c) 葉が受ける `callbackUrl` は、設定の値と 1 字も違わない。(d) 405、403 |
| T-38 | P-ST-2、P-ST-3 の (6)、P-HK-9 | `register_submit` に、`screen.fields` に無い key の `values`、`required` の欄が空の `values`、型に合わない project の header。header の無い接続で T-27 | 前の 2 つは `invalid_input`（第 8 版。P-HK-39）、3 つ目は `scope_invalid` で、葉は起動されず、記録は増えない。header の無い接続は開始でき、引渡し点が受ける scope は session の単位 |
| T-39 | 7.5、P-DEC-6 | 本体の登録の module と宣言の型を、provider の名前（例: `github`）で探す。本体の code を、個別 command の file を読み込む呼出しで探す | どちらも 0 件 |
| T-40 | P-HK-5、P-HK-6、P-HK-17、P-HK-22〜P-HK-25 | 追加の入力の後に callback 型。葉は `begin` に `input`（`select` の欄 1 つと `multiselect` の欄 1 つ。`label` の 1 つは `<script>` を含む文字）を返す。画面の resource を読む。`register_submit({registrationId, stepId, values})` を送る。葉は `resume` に、callback を待つ `interaction` を返す。後は T-27 と同じ | 開始の `register_submit` の結果は、top level の `registrationId`・`status`（`input_required`）・`stepId`・`uri` で、入れ物 `step` と `action` は無い。resource の HTML は欄と選択肢を持ち、`label` の文字を要素として含まない。葉が受けた 2 回目の stdin は `op` が `resume` で、`event` は `type` が `input` と送った `values`、`context` は葉が返した値と同じ、`start` は `registrationId`・`state`・`callbackUrl` を持つ。`start` の `state` は `begin` の時の値と違う。結果の `action` は `{type: 'open', url}` で、`url` は、葉が返した URL と 1 字も違わない。`begin` の時の `state` での callback は 400。`resume` の時の `state` での callback の後、`register_status` で `completed`。引渡し点は 1 回 |
| T-41 | P-HK-24 | T-40 の `input` の時に、(a) 違う `stepId`、(b) `fields` に無い key、(c) `required` の欄が空、(d) `options` に無い値の `select`、(e) `options` に無い値を含む `multiselect`、(f) 別の project の接続からの要求と、同じ project の別の HTTP の MCP の session からの要求、(g) 正しい `values`、(h) (g) と同じ `stepId` でもう 1 度 | (a)〜(e) は `invalid_input`。(f) はどちらも `not_found`。(a)〜(f) で葉は起動されず、記録と step は変わらない。(g) で `resume` が 1 回起こる。(h) は `invalid_input` で、葉は起動されない |
| T-42 | P-HK-16、P-HK-22、P-HK-26 | (a) 葉が、`type` を知らない欄、`options` の無い `select`、`name` の重なる欄、のどれかを持つ `input` を返す。(b) `input` の間に `register_status`。(c) `input` の間に、`begin` の時の `state` で callback。(d) 期限を短い値に注入し、`input` の間に時刻を期限より先へ進めて、`register_status` と、step の `register_submit` | (a) どれも `failed`・`registration_failed`。(b) `input_required` と、同じ `stepId`・`uri`。葉は起動されない。(c) 400。記録は変わらない。(d) `register_status` は `expired`。`register_submit` で葉は起動されない |
| T-43 | P-HK-5、P-HK-26 | 追加の入力が途中に来る形。(a) callback 型: 葉は `begin` に `interaction`、callback の `resume` に `input`、入力の `resume` に `completed`。(b) 照会型: 葉は `begin` に照会を待つ `interaction`、照会の `resume` に `input`、入力の `resume` に `pending`、次の照会の `resume` に `completed`。葉が返す `context` は、`state` と `registrationId` という名前の key を持つ値にする | どちらも `completed` まで進み、引渡し点は 1 回ずつ。どの `resume` でも、葉が受けた `context` は直前に返した値と同じで、本体が発行した値は `start` にだけある |
| T-44 | P-HK-25、P-HK-27、7.5 | (a) 葉が、権限の指定の query を持たない URL の `interaction` を返す。(b) T-40〜T-43 の全ての道具の結果（text と `structuredContent`）と、本体の stdout・stderr。(c) 本体の登録の module を、合成の葉が選択肢の `value` に使った文字で探す | (a) `action` の URL は葉が返した物と同じで、本体は断らない（権限の明示は個別の側の責務で、本体は検査しない）。(b) 追加の入力の `values` の値と `context` の値を含まない。(c) 0 件 |
| T-45 | P-HK-28・P-HK-29 | 取得方式の選択。(a) 葉は `begin` に `input`（方式の `select` の欄 1 つ）、入力の `resume` に、照会を待つ `interaction`、照会の `resume` に `completed` を返す。(b) 同じ `input` で別の値を選び、葉は入力の `resume` に `failed` と理由の文を返す。(c) 本体の登録の module を、合成の葉が方式の `value` に使った文字で探す | (a) `completed` まで進み、引渡し点は 1 回。callback の route は要求を受けない。(b) `failed`・`registration_failed`。引渡し点は呼ばれない。道具の結果に理由の文は出ない。(c) 0 件 |
| T-46 | P-HK-30〜P-HK-32 | 待ちが先で、追加の入力が後の順序。(a) 葉は `begin` に、照会を待つ `interaction`、照会の `resume` に `input`、入力の `resume` に `completed` を返す。(b) 葉は `begin` に、callback を待つ `interaction`、callback の `resume` に `input`、入力の `resume` に `completed` を返す。(c) (b) の callback への応答の本文。Host の WebView の開閉と復帰は、合成の試験に含まない（6.10.7 の 11） | (a)(b) `register_status` の `status` は `waiting`、`input`、`completed` の順に変わり、引渡し点は 1 回。本体は順序で断らない。(c) 資格情報・認可 code・`context` を含まない |
| T-47 | P-HK-33〜P-HK-36 | password の型の再認証の入力。合成の password は、他に現れない目印の文字にする。(a) 葉は `begin` に `input`（`select` の欄 1 つ）、入力の `resume` に `input`（`type` が `password` の欄 1 つ）、次の入力の `resume` に `completed` を返す。2 つ目の step の画面の resource を読み、`register_submit({registrationId, stepId, values})` で目印を送る。(b) (a) の全ての道具の結果（text と `structuredContent`）、画面の resource、本体の stdout・stderr と log を、目印で探す。(c) (a) の後で、保管の内容（引渡し点が受けた値と、保管の file）を目印で探す。(d) 2 つ目の step で、違う `stepId`、消費した `stepId`、別の project の接続から、目印を送る。(e) 2 つ目の step で、password の欄を空にして送る。(f) 葉が、目印を受けた `resume` に `failed` を返す形と、期限を短い値に注入して password の step の後で期限を過ぎる形と、(a) の形のそれぞれで、終った後の登録の記録を、試験用の観測点から目印で探す。Host と Center の履歴・確認の表示・通信の log・model は、合成の試験に含まない（6.10.7 の 12） | (a) 2 つ目の step の resource の HTML は password の型の入力の欄を持つ。葉が受けた 3 回目の stdin は `op` が `resume` で、`event` の `values` に目印がある。`completed` まで進み、引渡し点は 1 回。(b) 0 件。(c) 0 件。(d) 違う `stepId` と消費した `stepId` は `invalid_input`、別の project は `not_found`。どれも葉は起動されず、結果に目印は無い。(e) `invalid_input`。葉は起動されない。(f) どの形でも 0 件 |
| T-48 | P-HK-24、P-HK-35 | 葉が `begin` に `input`（`text` の欄 1 つ）を返し、`fields` に無い key `password` を足した `values` で `register_submit` を送る（第 6 版の (a) は、P-HK-37 の切替えを取り下げたので除いた） | `invalid_input`。葉は起動されず、結果は送った値を含まない |
| T-49 | P-HK-38、P-HK-39 | (a) 本体の道具の定義。(b) T-40 の形で、葉が `input` を返した後の道具の結果。(c) T-27 の形の、開始の `register_submit` の結果（第 8 版） | (a) `register_tool`・`register_submit`・`register_status`・`register_cancel` がある。`register_command` は無い。(b) 結果は top level の `registrationId`・`status`（`input_required`）・`stepId`・`uri` で、key `step` は無い。text は URL と `registrationId` を含まない。(c) `action` は `type` が `open` で、`url` を持つ |
| T-50 | P-HK-40 | 取消。(a) T-27 の形で callback を待つ間に `register_cancel`。その後で、callback と `register_status`。(b) T-40 の形で `input_required` の間に `register_cancel`。その後で、その `stepId` の `register_submit`。(c) 別の project の接続、同じ project の別の HTTP の MCP の session、記録に無い `registrationId` で `register_cancel`。(d) T-47 の形で、目印を送った後の照会の待ちの間に `register_cancel`。終った後の登録の記録を、試験用の観測点から目印で探す。(e) `completed` の登録に `register_cancel` | (a) 結果は `{registrationId, status: 'cancelled'}`。callback は 400、`register_status` は `cancelled`。葉は起動されず、引渡し点は呼ばれない。(b) 結果は (a) と同じ形。`register_submit` は `invalid_input` で、葉は起動されない。(c) どれも `failed`・`not_found`。元の登録は変わらない。(d) 0 件。(e) `completed` のままで、引渡し点は増えない |
| T-51 | P-HK-41、P-HK-42 | (a) T-27 の形で、callback の route `/credential/callback` へ、`state`・合成の code・他の query 1 つを送る。葉が受けた `resume` の stdin を見る。(b) T-28 の形で、葉が `resume` に callback を待つ `interaction` を返した時と、`pending` を返した時のそれぞれで、その起動の `start` の `state` で callback を送る | (a) `event` の `params` に `state` は無く、code と他の 1 つはある。`start` の `state` は、callback で送った `state` と違う値である。(b) `interaction` の時は通る。`pending` の時は 400 で、記録は変わらない |
| T-52 | P-HK-42 | session の無い HTTP の要求で、`register_submit`・`register_status`・`register_cancel`（第 8 版） | どれも `failed`・`scope_unbound`。葉は起動されず、記録は増えない |

#88 の本文と #50 の旧案（I7）が挙げる場合との対応: 成功 T-01、取消 T-03、期限 T-04、state 不一致 T-05・T-06、別接続 T-07、redirect・endpoint の不正 T-09・T-15。

表に出ない提案の項目と、その理由:

| 項目 | 理由 |
|---|---|
| P-DEC-1 | 宣言の場所の定めで、T-09・T-24 の読込みの試験が前提にしている。 |
| P-CL-1 | T-10・T-16 が前提にしている（client の設定の形）。 |
| P-CL-2 | 置き場所は未確定の候補である（9 章の Q2）。決まった後に試験を足す。 |
| P-HD-3、P-HD-4、P-TX-6 | 範囲の外を定める項目で、動きを持たない。 |
| P-PD-4 | 掃除は T-04 の期限の動きに含まれる。上限は要件にしない定めで、動きを持たない。 |
| P-HK-12 | 画面（#48）と実 Host の動きで、この表に含めない（6.10.7 の 2）。 |
| P-HK-21、P-DEC-7 | `password` の欄を持つ宣言の扱いが未決である（6.10.8 の 6）。決まった後に試験を足す。 |
| 6.10.7 の 12 の (a)(e)(f) | Host・Center・既存の Runner・通常の model の呼出しの経路での非露出は、実 Host を含む実証で、この表に含めない。再認証が要る欄かの検証（6.10.8 の 16 の (b)）は未決で、決まった後に試験を足す。 |
| P-HK-37 | 受入の条件の定めで、実証は Host と Center を含む（6.10.7 の 12）。本体の側の条件は T-47 である。 |
| P-HK-43 | 登録の葉を通常の経路から起動できるかが未実証である（6.10.7 の 5）。条件は #95 で決める。 |
| P-HK-44 | 本体が provider で分岐しない事は T-39 が確かめる。個別の側の実装は、この文書の対象では無い。 |
| P-HK-45 | 時間切れと大きさの限りの動きは T-33 が確かめる。既存の Runner の上限の値に固定する事の確認は、値が決まった後に #95 で足す。 |
| P-HK-46 | Issue の分担の定めで、動きを持たない。 |
| P-HK-40 の、葉の起動の間の取消 | 競合の扱いは #47 と #50 の合成の試験で確定する（S22）。条件は、取消の後に引渡し点が呼ばれない事である。 |
| P-HK-31 の、新しい `action` での WebView の切替え | Host の動きで、この表に含めない。 |
| P-HK-14 の、既存の HTTP の設定の利用の箇所 | #50 の初めの実装と試験で照合する（S22）。本体の側の条件は T-37 である。 |

第 7 版の注: T-26 以降は条件で、実行していない。試験の実装は #95 である（P-HK-46）。

第 8 版の注: 試験の期待を 6.10.14 に合わせた（T-31・T-36・T-38・T-40〜T-42・T-47〜T-50）。T-52 を足した。どれも実行していない。

画面（#48）と実 Host での確認は、この表に含めない。

## 9. 未確定事項

| 番号 | 事項 | この文書の扱い | 決める所 |
|---|---|---|---|
| Q1 | 引渡し点の先（`put` の `credentialRef`・`targetKey`・`values` の具体形、保管先、共有、command への受渡し I/F）。#81 の仕様書の R1・S-04 と G3 の不一致の解消。 | `put` へ渡す所までを決めた（P-HD-1・3）。先は決めない。試験は代わりの物で行う。この先が決まるまで、#50 を実装しても、得た token を command から使えない。 | #89（Sam のレビューが示した） |
| Q2 | 【履歴】client の設定の file の名前と形、登録の手順。 | 置き場所は、本体の既存の state の根の側の明示の参照とした（2.5 の S2、P-CL-2）。file の名前と形は作成者の案。登録の手順は決めていない。 | Sam のレビュー |
| Q3 | `redirect_uri` が本体の `/oauth/callback` へ届くための配備（外向きの host、TLS、中継）と、到達の実測。 | `redirect_uri` は client の設定の明示の値とした（P-CB-6、P-CL-5）。配備と実測は対象外。 | 配備ごと |
| Q4 | token の更新（refresh）、取消。 | 範囲に入れない（P-TX-6）。#50 の旧案の「期限/取消」のうち、この文書が扱うのは認可要求の期限（P-PD-3）と、利用者の拒否（`denied`）だけ。 | 未定 |
| Q5 | 実 Host が `ui/open-link` に対応するか。第 5 版: 実 Host が認可用の WebView の開閉と復帰に対応するか（G14）。 | 確かめていない。対応しない時の画面の動き（7.2）は旧案の記載である。認可の画面は認可用の WebView で開く前提とし（6.10.12）、既定の browser を代りにしない。成立は主張しない（6.10.7 の 11）。 | #48、Bantou の Host |
| Q6 | 【履歴】道具の名前（`authorize_start`・`authorize_result`）、path（`/oauth/callback`）、`reason` の名前、期限・待ち時間・大きさの限りの値。 | 内部の技術上の案で、本人の合意では無い（2.5 の S3）。期限・待ち時間・大きさの値は要件にしない（P-PD-3、P-TX-3）。 | Sam のレビュー、実装（#50） |
| Q7 | GitHub App の install／repo 選択の画面への遷移（I4）。 | 入れない（P-DEC-6）。 | #46 |
| Q8 | 6.10.8 の 1〜16（15 は Host の認可用の WebView の I/F、16 は password の欄の受付の切替え・再認証の検証の方法・値を持つ期間など。1〜14 は、`resume` で本体が発行した値を渡す項目、取消の操作、callback の URL の設定、限りの値、登録の葉へ渡す env、`password` の欄、名前の変更、`target` の対応の規則、#81 の仕様書の直し、共通 lib の支援、具体の権限の候補と組織の単位の限定、`input`・`step` の名前、秘密を求める `text` の欄、欄と選択肢の数の限り）。 | 決めない。 | Sam のレビュー、#89、#81 の仕様書 |
| Q9 | 6.10.7 の未実証の事項。 | 成立を主張しない。T-26 以降は合成の葉での条件で、実 Host・Center・認可用の WebView・実物の provider を含まない。password の非露出のうち Host と Center の側は、T-47・T-48 に含まない。 | #50 の実装と実証、#48、配備ごと |
| Q10 | Gitea・GitHub・npm の個別の定義と実装。実例の Gitea の宣言（Token の欄を持つ。4 章の D12）の直し。 | この文書の対象では無い。#89 の図（今の版は `d1a1a17`）が定義案と例を書くが、この文書は写さない。 | 個別の command の Issue（図は GitHub を #46、npm を #49 と書く） |
| Q11 | 結果の入れ物 `step`、`register_cancel` の入力・結果の形と終った登録での扱い（P-HK-40）、全ての `resume` で `start` を渡す事、`reason` の名前 `registration_failed`・`unknown_handle` の使い回し。 | 作成者の案（P-HK-5、P-HK-10、P-HK-11、P-HK-20、P-HK-23）。 | Sam のレビュー |

Q2 と、Q6 のうち `authorize_start`・`authorize_result`・`/oauth/callback` と交換の限りの値は、6.10.6 で撤回した提案に関わる物で、今は問いにならない。

第 7 版の注（2.11 の S21）: Q2 と Q6 は履歴で、今の問いでは無い。Q6 のうち今も残る事は、`reason` の名前（Q11）と、限りの値（P-HK-45）である。Q8 のうち、6.10.8 の 1・2・7、3 の path、12 の `status` の名前、16 の (a)(c) は 6.10.14 で決まった。6.10.8 の 17（2FA の後の再送で password の値を葉へ渡す形）は Q8 に入る。Q4 のうち refresh は個別の側が実装する（P-HK-44）。token の取消（revocation）は決めていない。Q3 の path は `/credential/callback` である（P-HK-42）。

第 8 版の注（2.12 の S22）: Q11 のうち、入れ物 `step`（作らない）、`register_cancel` の結果の形と終った登録での扱い、`unknown_handle` の使い回し（6.10 系では `not_found` に替えた）は決まった。6.10.8 の 17 も決まった（P-HK-36）。

## 10. 現行との差と、必要な変更

変更は #50 で行う。この PR では行わない。下の表のうち、6.1、6.2・6.3、6.4〜6.6、6.8、8 章の行は第 2 版の案の変更で、6.10.6 で撤回した提案に関わる所は当てない。6.10 を採る時の変更は、末尾の 6.10 の行である。第 7 版: Issue の分担は P-HK-46 に書いた（#50・#47・#96・#48・#95）。この章が「#50 で行う」と書く所は、その分担で読む。

| 提案 | 本体（Rust）の変更 | commands（TS）の変更 | その他 |
|---|---|---|---|
| 6.1 | `config.rs` に型を足す。読込みの時の検査 | 無い | `toolconfig.schema.json` に定義を足す |
| 6.2・6.3 | `apps.rs` に道具の定義 2 つ、`server.rs` に振分け | 無い | — |
| 6.4〜6.6 | 新しい module。`http.rs` に route。直接の依存を足す: HTTP の client（`reqwest` は `rmcp` の依存として lock に既にある）、乱数、base64url。SHA-256 は既存の `sha2` | 無い | — |
| 6.7 | 共通側の管理の `put` を呼ぶ所だけ | 無い | 先は #89（Q1） |
| 6.8 | 設定の file を読む処理 | 無い | Q2 |
| 7.2 | 無い | 無い | `mcp-app/register.js`（#48） |
| 8 章 | 合成の認可先の fixture と test（`packages/superbash/tests`） | 無い | — |
| 6.10、7.5 | `apps.rs`・`server.rs`（`register_submit` の結果の変更、`register_status` の定義と振分け、登録の葉の stdout の解釈、追加の入力の画面の生成と入力の検査、`register_cancel` の定義と振分け、`password` の欄の値の非露出・破棄）、登録の記録の新しい module、`http.rs` に callback の route、乱数と base64url。HTTP の client は足さない | 登録の葉を `begin`・`resume` に対応させる事は個別の command の Issue で、#50 の対象では無い。共通 lib は未決（6.10.8 の 10） | `mcp-app/register.js`（#48）。合成の登録の葉の fixture と test（T-26 以降）。認可用の WebView の開閉は Bantou の Host の事で、この repository の変更では無い |
