# ADR 0003: Gitea の登録は、共通の登録画面の ID・password から公式 API で Token を得る方式とする

- 状態: 確定（本人の明示決定。2026-12-31）。3 章の決定だけが確定で、5 章は技術の提案である
- 対象 Issue: #149（関連: #99）
- 記録日: 2026-12-31
- 番号: 0002 は別の PR（#170、npm）が予約済みと Board の指示 `bb-ggdzun` に在る。この branch の `docs/adr/` に在るのは 0001 だけである

## 1. この ADR の範囲

2026-12-31 の 11:13:40 に本人が明示した決定だけを 3 章に記録する。
3 章に書いていない設計は、この ADR では決めていない。
5 章は作成者の技術の提案で、本人の合意は無い。

## 2. 根拠（本人の発言）

時刻と発言、照会の内容は、Sam の指示（bantou-board の中継）に書かれた物である。
この ADR の作成者は、本人の会話の原文と、本人へ送られた照会の原文を直接は読んでいない。

| 番号 | 時刻 | 内容 | 引用元の指示 |
|---|---|---|---|
| S1 | 11:13:40 より前 | Sam から本人への照会。指示の記述: 「Bantou共通登録画面でID/PWを受けるという本人の方針変更候補」「本人へこの一点を照会中、まだ承認扱いしない」 | bb-4173ao |
| S2 | 11:13:40 | 本人の発言『おｋ』。指示の記述: 「直前に照会したGiteaを共通登録画面ID/PW→公式APIでToken取得へ変更（Token手入力・事前App登録不要）を承認」 | bb-ggdzun |

## 3. 決定

### D1. Gitea の登録は、WebView の方式を直接 PAT の方式へ置き換える

- Gitea の登録では、共通の登録画面で ID と password を受け、Gitea の公式の API で Token を得る。
- 利用者による Token の手入力は要らない。
- 事前の App（OAuth2 Application）の登録は要らない。
- この置換は Gitea に限る。

根拠: S1・S2。

### D2. 今回決めていない事

次は、本人の合意として記録しない。

- Gitea 以外の provider の方式
- GitHub の方式（App Manifest flow を含む）
- 2FA（one time password）の入力の扱い
- organization・repository への制限
- 共通 I/F への追加・変更
- 必要な scope の組、Token の名前・期限、発行の後の検証の内容

## 4. 従来の仕様の扱い

- `docs/specs/gitea-credential-registration.md`（#99、第 3 版）は、WebView での認可・callback・code の交換による登録を書く。D1 と合わない箇所は #99 の仕様の更新の対象である。この ADR では同書を変えていない。
- 同書 4 章の「初期画面の欄は `url` だけである。Token・password の欄は無い」「Gitea の登録は、どの step でも `password` 型の欄を返さない【提案】」は、D1 と合わない。
- `docs/specs/credential-interface.md`（#89）の P-13・P-31 は、`password` 型の欄の扱いを決めている。同書 15 行は、図が「再認証の時だけ `password` 型を要求できる」とすると書く。D1 は初回の登録で password を受けるので、共通 I/F の側に合わせる変更が要るかを確かめる必要が在る。作成者は P-13（669 行）・P-31（685 行）の全文を読んだ。両方の【確定】は「初期画面に password・Token の欄は無い」「`password` 型は再認証の `input` だけで受ける」「`password` は再認証の step だけで受ける」「初期の password・Token の入力は無い」「共通側に新しい秘密の I/F を足さない」と書く。D1 は初回の登録で password を受けるので、この【確定】の「再認証だけ」「初期の password の入力は無い」と食い違う。この食い違いの扱いは 4.1 に書く。P-13 の「`credentials` に `password` 型で受けた値と同じ値が在れば登録を断る」は、Token（応答の `sha1`）が password と別の値なので、D1 と食い違わない。
- `docs/specs/no-preapp-auth.md`（#149）の 3.3 が、この決定の技術の根拠（Gitea の docs と source で読んだ事）を持つ。

### 4.1 #89 の P-13・P-31 との関係（最小の例外。Sam の技術判断で、本人の合意ではない）

Board の指示 `bb-klo5jt`（送り主 sam-http）が、D1 と #89 の P-13・P-31 の【確定】の食い違いを、Gitea の直接 PAT に必要な最小の例外として記録すると決めた。これは Sam の技術判断で、3 章の本人決定には含めない。

- 共通の初期画面（URL・設定）に Token の入力を足さない。
- Gitea の個別の登録 step でだけ、ID・password を既存の `password` 型の秘密の経路で受ける。
- 再認証の他の password の入力を、一般に無制限には開放しない。
- #89 の正本（`docs/specs/credential-interface.md`）には、ADR 0003 を優先する限定の注記だけを足した。共通仕様の全体の再設計と、他の provider の変更はしていない。
- OTP、organization の制限、`http` の instance、期限などの未決（D2、5 章の【未決】）は、そのままである。

引継ぎ:

- 5 章の具体の I/F は、#99 の担当へ引き継ぐ。#99 の仕様の更新は、この ADR では行っていない。
- 既存の #47・#48 に実装の差異が在るかは、別に確かめる。この ADR の作成者は確かめていない。

## 5. 技術の提案（決定ではない。本人の合意は無い）

#99 の仕様の更新のための案である。Sam のレビューの前の物である。根拠の番号（P-1〜P-8、T-1）は `docs/specs/no-preapp-auth.md` の 3 章の物である。

### 5.1 手順と I/F（既存の型 `RegistrationRequest`・`RegistrationStep` を使う。型を足さない）

1. 初期画面（宣言の `register.screen.fields`）は、現行の案と同じ `url` だけとする。
2. `begin`: URL の検査と正規化は #99 の 6.1 のままとする。`{kind:"input"}` を返す。欄は `username`（`text`、必須）、`password`（`password`、必須）、`features`（`multiselect`、必須。選択肢は #99 の 5.2 と同じ）。`context` は `{v, base}` だけで、秘密を入れない。
3. `resume`（`event.type: input`）: 同じ process の中で、`POST <base>/api/v1/users/<username>/tokens` を 1 回送る。header は `Authorization: Basic`（username と password）と `Content-Type: application/json`、body は `name` と `scopes`（P-1、P-2）。password は `context`・stdout・stderr・log・`failed` の `reason` へ出さず、要求の後に捨てる。
4. 応答が 201 の時、応答の `sha1`（Token。P-3）で `GET <base>/api/v1/user` を呼び、`login` を確かめる（#99 の 5.4 の 4 と同じ検証）。
5. `{kind:"completed", target, credentials}` を返す。`interaction`（WebView）と callback は使わない。OAuth の client の設定（#99 の 5.5）は要らない。

- 送るのは Gitea の公式の `POST` だけである。外部 CLI、session cookie、DOM、Gitea の組み込みの application の ID は使わない。
- 上の 2 は、初回の登録で `password` 型の欄を返す。欄を置く場所（初期画面ではなく `input` の応答の画面定義）は P-13 の (a) と合う。しかし P-13・P-31 の【確定】は `password` 型を再認証の step に限るので、初回の登録で返す事は現行の【確定】と食い違う（4 章）。型は足さない。この食い違いは 4.1 の最小の例外として扱う（Sam の技術判断）。
- 上の 5 の `completed` の `target` は、個別の認可の対象の内容だけを表す。[ADR 0001](0001-credential-connection-source-key.md) により、資格情報の保存と lookup には使わない。既存の I/F は変えない（Board の指示 `bb-bm3lva`、Sam のレビューによる注記）。

### 5.2 必要な scope

- 選択値と scope の対応は #99 の 5.2 の表を使う案である（`repo_user`: `write:user`・`write:repository`、`repo_org`: `read:user`・`write:organization`・`write:repository`、`release`: `write:repository`、検証のために常に `read:user`）。scope の名前は PAT でも同じである（P-6）。
- `all` と `public-only` は要求しない。scope が空の要求を送らない（Gitea は 400 を返す。P-7）。
- #99 の 3.2 の最小 scope は `v29.0.0` の `api.go` に依る。PAT の scope がどの版から効くかは読んでいない【未確定】。#99 の 5.1 の版の下限（`1.23.0`。OAuth の token の scope が根拠）を PAT にそのまま使えるかは【未決】。

### 5.3 既存の型への接合（`credentials`）

#99 の 6.2 の型に対する案:

| key | 案 |
|---|---|
| `version`・`url`・`login` | 現行の案のまま |
| `access_token` | 応答の `sha1` の値 |
| `refresh_token` | 付けない（PAT に refresh は無い） |
| `expires_at` | 要求に `expires_at` を付けた時だけ。付けるかは【未決】 |
| `scopes` | 要求した scope |
| `scopes_verified` | 応答の `scopes`（P-1）と要求を #99 の 5.4 の 3 の規則で照合して通った時だけ `true` |

- OAuth の token と PAT を区別する印（`version` を上げる、または種別の key を足す）が要るかは【未決】。
- 利用の側の認証 header は現行の `Authorization: token <token>`（#99 の 2 章）で、PAT と合う。利用の側の詳細は #107 の範囲である。
- #99 の 8 章の refresh は PAT には当たらない。期限の扱いの更新は #99 の仕様の更新で行う。

### 5.4 password と Token の扱い

- password は保存しない。共通側の保持は #89 の P-31 の既存の規則（登録状態の中の memory だけ、成功・取消・期限切れ・失敗で破棄、永続のデータに含めない）に従う案である。
- Token は `completed` の `credentials` だけに出す。モデル・履歴・道具の結果・log へ出さない（#99 の 5.4 と同じ）。
- `http` の instance では password が平文で流れる。拒むかは【未決】。

### 5.5 回避しない場合

次は回避せず、`failed` を返す。別の経路（Token の手入力、WebView、cookie）へ自動で切り替えない。

| 場合 | 根拠 | 扱いの案 |
|---|---|---|
| instance が Basic の password 認証を無効にしている | P-8、T-1 | 未対応として失敗 |
| 利用者が WebAuthn を登録している | P-8 | 未対応として失敗 |
| 利用者が 2FA（TOTP）を使っている | P-4、P-8 | 未対応として失敗にするか、one time password の欄を足して `X-Gitea-OTP` を送るかは【未決】（D2） |
| ID・password の誤り、scope の誤り、作成の衝突（400） | P-7、P-8 | 失敗 |

- `failed` の `reason` の語（#99 の 5.6 への追加）は #99 の仕様の更新で決める。失敗の時の HTTP の status は実際の応答で確かめていない。
- `username` に email を入れた時の扱いは読んでいない（要求の path は username である）。

## 6. この ADR で変更しない物

製品の実装、試験、`docs/specs/gitea-credential-registration.md` は変更しない。`docs/specs/credential-interface.md` は、冒頭に ADR 0003 を優先する限定の注記（4.1）だけを足した。P-13・P-31 の本文と他の章は変更していない。
実際の Gitea への認証・Token の発行はしていない。
