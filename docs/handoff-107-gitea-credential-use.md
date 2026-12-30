# 引継ぎ: #107 Gitea 既存コマンドの登録済み資格情報の利用 詳細仕様

- Issue: [#107](https://github.com/agent-hand/superbash/issues/107)
- worktree: `repo/spec-107`、branch: `docs/107-gitea-use-spec`（起点 `develop` の `585d29a`。Issue の Development に紐付け済み）
- 成果物: `docs/specs/gitea-credential-use.md`（第 2 版。固定 SHA `832f5551e8a44347c37902496b51f7b35ac1ce52`）
- PR: draft [#121](https://github.com/agent-hand/superbash/pull/121)（base は `integration/80-12-2-gitea-use`。2026-12-31 03:38 JST に `develop` から移した）

## 2026-12-31 03:44 JST 時点（最新。第 3 版の提出まで）

対象: worktree `repo/spec-107`、branch `docs/107-gitea-use-spec`、draft PR #121（base `integration/80-12-2-gitea-use`）。

### 受けた指示

- Board `bb-qp91h8`（Sam 由来の指示の中継）: 第 2 版（`832f555`）への Sam の判断を仕様書へ最小追記して第 3 版を提出する。実装・試験の追加はしない。draft は維持する。E3 には触らない。
  - U-1: 正規化して同じ URL は同じ資格情報で成功、別の scheme・host・port・path は拒否（GU-25 の期待として固定）。#96 の raw の `targetKey` は契約との差として明記する。共通の側の実現の方法と新しい公開 I/F は決めない。
  - U-2: 既存の `SUPERBASH_PROJECT_STATE` が env にある事で Server 起動を識別する。`missing` を含め値では判定しない。MCP 起動で stdin が足りなければ fail closed。直接起動の CLI だけが既存の経路。新しい env は足さない。
  - U-5: 既存の終了 code 4 と、scope の名前を入れた秘密を含まない文。新しい code は足さない。
  - U-3・U-4・実機の未検証の表記は維持する。
- レビューの原文は PR #121 と Issue #107 に無く、指示の本文の要約だけが根拠である。

### 実施した事

- `bb-qp91h8` の受領を Board へ返信した。
- 仕様書を第 3 版にした（commit `cef9506be4bd0e21b91d5c9f07a18082b2659445`）。変えた所: 冒頭の版の記述、0.2（新設。第 2 版のレビューで決まった事）、4.2（U-1 の確定と、`0a170c1` との差）、4.3（U-2 の確定）、4.7（U-5 の確定）、5 章の GU-25（期待を固定）、6 章の U-1・U-2・U-5 の行、7 章の E2・E3 の行、8 章（第 3 版で足した事）。
- node v24.16.0 の `new URL` に `giteaTarget` と同じ式を当て、21 件の入力の結果を見た（葉のコード自体は実行していない）。結果は仕様書 8 章に書いた。
- PR #121 の本文を第 3 版に合わせた。

### 確認できた事実と、確認していない事

- 確認した（コマンドの結果）: 仕様書の commit は `cef9506`。push 直後の remote の branch の head は同じ SHA だった。`git diff --check` は終了 code 0。第 2 版からの差分（`git diff -U0`）を読み戻し、上の「変えた所」だけである事を見た。
- 確認した（コマンドの結果、03:45 JST ごろ。引継ぎの commit `ab2163b` の push と PR 本文の更新の後の読み戻し）: PR #121 は draft・OPEN・base `integration/80-12-2-gitea-use` で、本文の 1 行目は `Closes #107`、本文に第 3 版の固定 SHA がある。`mergeable` は `UNKNOWN` だった（push の直後。その後の値は、この追記の時点では見ていない）。Issue #107 の `linkedBranches` に `docs/107-gitea-use-spec` があり、`closedByPullRequestsReferences` に PR #121 がある。PR #121 の `closingIssuesReferences` は #107 である。Issue #107 は OPEN で、T1〜T3・E1・E2 はチェック済み、E3 は未チェックである。`cef9506` から後、仕様書の file に差は無い（`git diff --stat` が空）。
- Board（`bb-qp91h8` への reply）と Sam への第 3 版の提出の報告は、commit `3a99078` の push の後に送信した（道具の結果は 2 件とも送信済み。相手が読んだ事は確かめていない）。報告には、5.6 の表の抜けを足すかの判断の依頼を入れた。その読み戻し（push の約 8 秒後）でも、PR #121 の `mergeable` は `UNKNOWN`、`reviewDecision` は空、Issue #107 の紐付けは上と同じだった。
- 確認した（node の実行）: 仕様書 4.2 の (b)(c) の記述（host の小文字化、既定の port の除去、既定でない port の保持、末尾の `/` の除去、path の大文字の保持、`/a/../b`→`/b`、`%2F`・`%7E` の保持、IDN の punycode、IPv6 の形、中身の無い `?`・`#` の通過）は、実行の結果と合った。
- 独立照合は取れていない: URL の正規化と既存の試験の一覧（5.6）の照合を、資料を貼って道具なしのサブエージェントに頼んだが、中断して報告は途中までだった。途中までの報告のうち「`%7E` は `~` になる」は、上の node の実行（`%7E` のまま残る）と食い違い、誤りと判断した。5.6 の照合（照合 B）の報告は得ていない。（この行は第 3 版の提出の時点の状態である。その後に届いた報告は次の 3 行）
- 提出の後に届いた独立照合の報告（道具なしのサブエージェント 1 件。資料は依頼の本文に貼った物だけで、実行はせず WHATWG の知識からの導出である）。仕様書には反映していない（仕様書の file は `cef9506` のまま）。
- 照合 A（URL の正規化。19 件の入力）: 17 件は、親の node v24.16.0 の実行と同じ結果だった。食い違いは 2 件で、報告は「`%7E` は `~` になる」「host の末尾の dot は消える」としたが、node の実行ではどちらも残った（`/%7Euser`、`git.example.com.`）。実行の結果を採り、仕様書 4.2 と 8 章の記述は変えていない。報告の他の指摘: `normalizeUrl` に「host が空なら断る」（#99 6.1 の規則 2）に当たる明示の検査は無く、`https:///` は parser の失敗で断られる（node の実行でも断られた）。#99 6.1 の「query・fragment があれば断る」を入力の文字列で見るか解析後の値で見るかは、6.1 の文面だけでは決まらない。
- 照合 B（5.6 の表）: 表に行が無い gitea に関わる試験として `publish.test.js:72`・`:88`・`:102`・`:114`・`:141`・`:169` と、`citty.test.js`・`module.test.js`・`static.test.js`・`helpers/publish.js` を挙げた。影響の見込みは、`:102` が「受ける」、`:72`・`:114`・`:141`・`:169` が「受けない」、`:88` と 4 つの file は「資料からは判断できない」である（名前から言える範囲）。表の行が畳んで落とした期待として、`:512` の不正な URL の `EXIT.USAGE`・409 の status 1・要求の数、`:537` の 307 の status 1 と別の server への要求 0、`:549` の authorization と `--url` 無しの `EXIT.USAGE`、`:584` の「url を返さなければ null」、`:606` の個別の対応（`SUPERBASH_CREDENTIAL_ROOT` 無し、`STATE=missing`→`scope_unbound`、`invalid`・`bad name`→`scope_invalid`、登録後の status 0、`proj-b` の `not_registered`）、`:654` の中の利用の検査を挙げた。`spec.test.js` の `:77` より後が未確認である事も「1:1」に足りない点とした。
- 親の読取りで分かった 5.6 の抜け（仕様書には未反映）: `publish.test.js:102` は、gitea の 2 つの葉の終了 code 4 の説明が `gh` を含まず `git` を含む事を検査する。5.6 の表には `exitcodes.test.js:43` の行はあるが、`publish.test.js:102` の行は無い。`publish.test.js:72`・`:88`・`:169`、`citty.test.js`・`module.test.js`・`static.test.js` の gitea を含む試験も 5.6 の表に行が無い（新しい仕様の影響を受けるかは判断していない）。第 3 版は Sam の判断の最小追記に限ったので、5.6 は変えていない。
- 確認していない: build・test・Actions、実物の Gitea への接続、実物の認可と秘密の操作。#89 の P-2・P-12・U-4 の本文（第 3 版では読み直していない。番号は指示の本文による）。`0a170c1` の後の #96 の変更。

### 変更した file

- `docs/specs/gitea-credential-use.md`（第 3 版。commit `cef9506`）
- `docs/handoff-107-gitea-credential-use.md`（この追記）
- 製品コード・試験コードは変えていない。

### 検証

- 実施: 差分の読み戻し、`git diff --check`、古い表記（`期待は未決`・`案を持たない` など）が残っていない事の grep、push の後の remote の head の照合、node の `new URL` の実行 21 件。
- 未実施: build・test（文書だけの変更）、Actions の起動、実物の Gitea への接続、仕様書の独立した点検、5.6 の独立照合。

### 残作業・阻害要因

- Sam の最終の読み戻しと承認（E3）。承認された固定 SHA の、実装（#112）と独立試験（#110）の担当への引渡し。
- U-1 の実現の方法（共通の側での正規化の主体と公開 I/F）は #96・共通の側で未確定である。`0a170c1` は GU-25 (a) の期待を満たさない。
- 5.6 の表の抜け（上の `publish.test.js:102` など）を仕様書に足すかは、Sam・Board の判断を待つ。
- PR #121 は draft のままである。外すかは Sam・Board の指示を待つ。

### 再開の手順

1. `cd repo/spec-107 && git status --short --branch && git log --oneline -3` で状態を確かめる。
2. `gh pr view 121 --json state,isDraft,headRefOid,reviewDecision` と、Board の新しい指示（check_messages）を確かめる。
3. Sam の承認が届いたら、承認された固定 SHA を下の「提出の記録」と PR に書き、#112・#110 の担当へ渡す。修正の指示なら、該当の節へ反映して版を上げる。

## 2026-12-31 03:40 JST 時点（古い状態。第 2 版の提出まで）

### 受けた指示

- Board `bb-3i9vsd`（送り主 sam-http）: #107 の仕様書の改訂だけ。Sam の第 1 版のレビューの既承認範囲を反映する。U-1・U-2 は #96・共通の実コードの照合で根拠のある範囲だけを書き、未確定の境界を決めない。U-5 は既存の error の体系から名前を検証し、新しい code を作らない。U-6 の実物の Gitea は受入で未検証を残す。既存の試験との差を 1:1 に整理する。PR #121 を `integration/80-12-2-gitea-use` へ移し、Sam の再レビュー用に提出する。試験の実装・製品の変更・実物の認可と秘密・新しい API・Actions は無し。
- Sam の第 1 版のレビューの原文は、PR #121 と Issue #107 に無かった。根拠は指示の本文の要約だけである。

### 実施した事

- 着手時の照合: worktree `repo/spec-107`、branch `docs/107-gitea-use-spec`、head `c5e1783`、仕様書 `bd911f8`。他担当の追加変更は無かった。
- #96 の実装の worktree `repo/impl-96`（branch `feat/96-credential-manager`、`0a170c1`）の読取り（U-1・U-2・U-5）。読取りだけで、その worktree は変更していない。
- 仕様書の改訂（第 2 版）、commit `832f555`、push（fast-forward）。
- PR #121 の base を `integration/80-12-2-gitea-use` へ移し、本文を第 2 版へ更新した。draft のままである。
- Issue #107 の本文の T1・T2・T3・E1・E2 にチェックを入れた。E3 は Sam の承認が前提なので入れていない。編集前の本文は、この Mac の `/tmp/issue107-body.hW4xUv` に退避した（一時 file）。

### 第 2 版で変えた所

- 0.1: 既承認範囲と節の対応の表を足した。【確定】の印を足した。
- 2 章: #96 の実装 `0a170c1` を、読取りの根拠として足した（確定した契約としては使わない）。
- 4.2（U-1）: `0a170c1` は `--url` の空でない文字列をそのまま `targetKey` にし、Rust の側に URL の正規化は無い。表記違いの扱いは未確定のまま残した。GU-25 の期待は未決のままである。
- 4.3（U-2・U-3）: `0a170c1` では `SUPERBASH_PROJECT_STATE` は葉の起動で常に置かれ、値は `missing`・`invalid`・`valid` だけである。契約としての固定は未確定。U-3 は確定（Server 起動での host の fallback は禁止。既存の直接起動の CLI の経路だけを残す）。
- 4.6（U-4）: 確定（refresh を新しく作らない。期限切れは `expired` で失敗を明示する）。
- 4.7（U-5）: `scope_insufficient` を取り下げた。既存の体系に該当の名前が無く、名前を付けない失敗（終了 code 4）にした。
- 5 章: GU-09 と、5.6（既存の試験との 1:1 の対応）を足した。

### 確認できた事実と、確認していない事

- 事実（読み戻し）: `origin/docs/107-gitea-use-spec` は `832f555`。PR #121 は OPEN・draft、base は `integration/80-12-2-gitea-use`、`MERGEABLE`、変更 file は 2 つ、closing の対象は #107。checks は報告されていない。
- 第 1 版の時点の「closing の紐付けが未成立」は古い状態である。今は #107 が入っている。
- U-1・U-2 は、読取りだけのサブエージェントの独立照合 1 件が親の読取りと一致した。
- URL の正規化の比較と、既存の試験の一覧（5.6）は、独立照合が取れていない。サブエージェント 3 件が報告を返さず、親の読取りだけが根拠である。
- `giteaTarget` と #99 6.1 の比較は、コードの読取りと、同じ式の node `v24.16.0` の 1 行の評価による。製品コードと登録の側の実装を起こして比べてはいない。
- `spec.test.js` の `:77` より後は読んでいない。
- `0a170c1` は作業中の版である。その後の変更は確かめていない。

### 変更した file

- `docs/specs/gitea-credential-use.md`（`832f555`）
- `docs/handoff-107-gitea-credential-use.md`（この追記）

### 検証

- 実施: 仕様書の読み戻し、`git diff --check`（0）、表の列数の確認、push と PR・Issue の読み戻し。
- 未実施: build・test（文書だけの変更）、Actions の起動、実物の Gitea への接続、実物の秘密・認可・公開の操作、仕様書の全体の独立した点検。

### 残作業・阻害要因

- Sam の再レビュー（E3）。承認の後に、固定 SHA を実装（#112）と独立試験（#110）の担当へ渡す。
- Sam の判断が要る事: U-1（表記違いの扱いと正規化の主体。GU-25 の期待）、U-2（`SUPERBASH_PROJECT_STATE` を「Server から起こされた印」として契約に固定するか）、U-5（scope が足りない時に既存の名前を当てるか、新しい名前を承認するか）。
- U-6 は受入試験で未検証のまま残る。
- PR #121 は draft のままである。draft を外すかは Sam・Board の指示による。
- branch の起点は `585d29a` のままで、rebase・merge はしていない。

### 再開の手順

1. `cd repo/spec-107 && git status --short --branch && git log --oneline -4` で状態を確かめる。
2. `gh pr view 121 --json state,isDraft,baseRefName,headRefOid,reviewDecision` と Board の新しい指示を確かめる。
3. Sam の決定が届いたら、仕様書 6 章の U-1・U-2・U-5 と該当の節（4.2・4.3・4.7、5.4 の GU-25）へ反映し、版を上げ、新しい固定 SHA を PR と下の「提出の記録」に書く。
4. 承認された固定 SHA を、実装（#112）と独立試験（#110）の担当へ渡し、Issue #107 の E3 にチェックを入れる。

## 2026-12-31 01:34 JST 時点（古い状態。第 1 版の提出まで）

### 受けた指示

- Board `bb-4g0mph`（送り主 sam-http）: #107 の仕様書の作成だけ。worktree `repo/spec-107`、branch `docs/107-gitea-use-spec`、起点 `develop` `585d29a`、Development の正式な紐付け、`Closes #107`。成果は `docs/specs/gitea-credential-use.md`。#89 第 12 版 `41a857d8` の共通の受渡しと、#99 の登録型・調査根拠を参照する（最終承認前の部分は未確定と分ける）。現行コマンドの棚卸しを先に行う。既存処理の再利用、登録フローの再設計なし、#112 以外の機能拡張なし。実装・試験コードは別担当。重い build・Actions・実物の秘密・実物の認可・実物の公開はしない。PR を固定 SHA で提出して終了する。

### 実施した事

- 現行コード（`585d29a`）の `gitea repo create`・`gitea release create` の棚卸し（親の読取り）。
- #89 第 12 版、#99、既存の試験と文書の読取り（読取りだけのサブエージェント 3 件。親が統合し、行番号は親が取り直した）。
- #99 は、サブエージェントが読んだ第 2 版 `658bc42` ではなく、merge 済みの第 3 版（`origin/develop` の `ca0eb0b`）を根拠にした。第 2 版との差分と、接点の章（6〜8 章、10 章、付録 A）は親が読んだ。
- 仕様書 第 1 版の作成、commit、Development の紐付け、push、draft PR の作成。

### 確認できた事実と、確認していない事

- 確認した（コード・文書の読取り）: 仕様書 3 章の現行の契約（引数、出力、終了 code、token の出所、fallback の有無、試験が固定している事）。#89 第 12 版 `41a857d8` と `585d29a` の `docs/specs/credential-interface.md`・`credential-sequence.md` に差が無い事（`git diff`）。PR #113（#99）が merge 済みである事。
- 確認した（コマンドの結果）: 仕様書の commit は `bd911f899c440935ba7cb03d78f2d1167553b413`。push 直後の remote の branch の head は同じ SHA。`gh issue develop --list 107` に `docs/107-gitea-use-spec` が出る。PR #121 は draft・OPEN・base `develop`。
- 確認した（コマンドの結果、01:35 JST）: PR #121 の本文の 1 行目は `Closes #107` だが、GitHub は closing の紐付けとして認識していない（`closingIssuesReferences` は空、Issue #107 の `closedByPullRequestsReferences` は空、timeline の `CrossReferencedEvent` の `willCloseTarget` は false）。本文を同じ内容で保存し直しても変わらなかった。default branch は `main`、PR の base は `develop` である。同じ base の PR #113 も #99 の timeline では `willCloseTarget` が false で、紐付きは後の `ConnectedEvent`（actor は tamamushi、2026-12-30T16:18:33Z）による。原因が base が default branch でない事だとは確かめていない（推測）。
- 確認していない: 実行による全ての動作（build・試験は実行していない）。`giteaTarget` の `baseUrl` と #99 6.1 の正規化が同じ値になる事。実物の Gitea での header・scope。Gitea の公式の資料（この作業では読んでいない。scope と header の根拠は #99 の記述による）。

### 変更した file

- `docs/specs/gitea-credential-use.md`（新規。commit `bd911f8`）
- `docs/handoff-107-gitea-credential-use.md`（新規、この文書）
- 製品コード・試験コード・他の Issue の file は変えていない。

### 検証

- 実施: 仕様書の全文の読み戻し、`要照合` の残りが 0 件である事の grep、`git diff --check`、見出しと U-1〜U-6 の番号の確認。
- 未実施: build・test（文書だけの変更）、Actions の起動、実物の Gitea への接続、仕様書の独立した点検（別のサブエージェントによる点検は行っていない）、試験条件 GU の番号・節参照の機械的な確認。

### 残作業・阻害要因

- Sam の仕様レビュー（E3）。この版に確定は無く、仕様書が決める事は全て提案である。
- Sam の判断が要る事（仕様書 6 章）: U-1（Server が `--url` から `targetKey` を得る時の正規化の主体。案なし。GU-25 の期待は未決）、U-2（`SUPERBASH_PROJECT_STATE` が #96 の後も全ての起動で定義されるか）、U-3（直接起動の `git credential fill` の経路を残すか）、U-4（refresh を行わない案）、U-5（`scope_insufficient` の名前）、U-6（実機の確認は受入試験へ）。
- PR #121 と Issue #107 の closing の紐付けが未成立である（上の事実）。branch の Development への紐付けは出来ている。PR を Issue に紐付ける操作（#113 で行われた connect に当たる物）は、この作業では行っていない。このままでは merge しても #107 は自動で閉じない見込みである（推測）。Sam・Board の対応が要る。
- branch の起点は指示どおり `585d29a` で、`origin/develop` より遅れている。#99 の file はこの branch に無く、仕様書は commit を固定して参照している。merge の前に develop との関係の確認が要る。

### 再開の手順

1. `cd repo/spec-107 && git status --short --branch && git log --oneline -3` で状態を確かめる。
2. `gh pr view 121 --json state,isDraft,headRefOid,reviewDecision` と Board の新しい指示を確かめる。
3. Sam の決定が届いたら、仕様書 6 章の U-1〜U-6 と該当の節（4.2・4.3・4.6・4.7、5.4 の GU-25）へ反映し、版を上げ、新しい固定 SHA を PR と下の「提出の記録」に書く。
4. 承認された固定 SHA を、実装（#112）と独立試験（#110）の担当へ渡す。

## 提出の記録

- 第 3 版: 仕様書の固定 SHA `cef9506be4bd0e21b91d5c9f07a18082b2659445`。draft PR #121（base は `integration/80-12-2-gitea-use`）。Sam の最終の読み戻し用。PR の head は、この引継ぎ文書の commit で先へ進む（仕様書の file は `cef9506` から変えていない）。
- 第 2 版: 仕様書の固定 SHA `832f5551e8a44347c37902496b51f7b35ac1ce52`。draft PR #121（base は `integration/80-12-2-gitea-use`）。Sam の再レビュー用。PR の head は、この引継ぎ文書の commit で先へ進む（仕様書の file は `832f555` から変えていない）。
- 第 1 版: 仕様書の固定 SHA `bd911f899c440935ba7cb03d78f2d1167553b413`。draft PR #121。PR の head は、この引継ぎ文書の commit で先へ進む（仕様書の file は `bd911f8` から変えていない）。

## 2026-12-31 最終レビューの反映と E3 のチェック（最新の状態）

この節が最新である。上の「第 3 版の提出」の節の「E3 は未完了」「5.6 の抜けは判断待ち」は、この節より前の状態である。

- 対象: branch `docs/107-gitea-use-spec`、worktree `repo/spec-107`、draft PR #121（base `integration/80-12-2-gitea-use`）。
- 指示: Board の指示 `bb-7hhrou`（Sam の最終レビューの要約）。第 3 版 `cef9506` の承認、5.6 への 1 行の追記と回帰の維持の明記、E3 のチェック、読み戻し、終了報告。レビューの原文は読んでおらず、指示の本文だけが根拠である。
- 実施した事:
  - 仕様書 `docs/specs/gitea-credential-use.md` の 5.6 の表に `publish.test.js:102`（gitea の 2 つの葉の終了 code 4 の説明の検査）の 1 行を足した。「表に行が無い既存の試験は、回帰として維持する（期待を変えない）」の 1 文を足した。版の行と 7 章の E3 の行を承認済みの記述に直した。commit `3313574ac1f5881a12bfee1262621c643e8ade3c`（push 済み）。
  - Issue #107 の E3 をチェックした（本文の差は E3 の 1 か所だけである事を diff で確かめた）。
  - PR #121 の本文の固定 SHA・独立照合・5.6 の 3 行を直した。
- 仕様書の固定 SHA: `3313574ac1f5881a12bfee1262621c643e8ade3c`。Sam が承認した第 3 版は `cef9506be4bd0e21b91d5c9f07a18082b2659445` で、その後の差は上の追記だけである。`3313574` 自体を Sam が読み戻した事は確かめていない。
- 読み戻しで確かめた事（この追記の commit の前。head は `3313574`）: PR #121 は draft・OPEN、base は `integration/80-12-2-gitea-use`、本文の 1 行目は `Closes #107`、closing の対象は #107。Issue #107 は OPEN で、Development に branch `docs/107-gitea-use-spec` と PR #121 が紐付く。T1〜T3・E1〜E3 は全てチェック済み。PR #121 の `mergeable` は `UNKNOWN` だった。
- 変更した file: `docs/specs/gitea-credential-use.md`、この引継ぎ文書。製品・試験のコードは変えていない。
- 検証: `git diff --check`、差分の読み戻し、5.6 の表の列数（全行 7）。build・test・Actions・実物の Gitea への接続は行っていない（文書だけの変更）。
- 途中の失敗: Issue・PR の編集のコマンドが 1 回、`sh` の構文の誤り（`<( )`）で編集の前に止まった。編集は行われておらず、同じ内容を別の形でやり直して成功した。
- 残作業: draft の解除と merge は Sam が行う（この担当は行わない）。固定 SHA の実装・独立テスト担当への引渡しは、PR #121 の本文とこの文書に書いた所までで、相手が受け取った事は確かめていない。5.6 の他の指摘（上の照合 B）は、指示により仕様書へ入れていない。
- 再開の手順: 新しい指示が無ければ作業は無い。指示が来た時は、`git -C repo/spec-107 status` と `gh pr view 121 --json headRefOid,isDraft,state,baseRefName` で状態を読み、仕様書を変える時は固定 SHA を PR #121 の本文とこの文書で更新する。編集前の本文の退避は `/tmp/issue107-body-before-e3.md` と `/tmp/pr121-body-before-v3b.md`（一時の場所で、残る保証は無い）。

## 2026-12-31 #107 の終了と、保守準備 `bb-cnnbmk`（最新の状態）

この節が最新である。上の「最終レビューの反映と E3 のチェック」の節の「draft・OPEN」は、この節より前の状態である。

- 指示: Board の指示 `bb-cnnbmk`（送り主 `sam-http` の中継）。#107 の最終提出 `3313574`・PR #121 `90db846` は Sam が読み戻して承認済み、旧仕事は終了、draft の解除と merge はこの担当は行わない。次の単一の保守準備として、完了済みの peer `eneznzta`（JAI PID 3804、peer PID 3862、cmux surface `A9A57C00-05AC-40A9-A7D2-C58FB392059D`）を read-only で照合し、条件が全て合う時だけ `/new` と Enter を 1 度発行する。
- PR #121 の状態（2026-12-30T18:53Z の読み戻し）: MERGED、draft では無い、head は `90db846`。解除と merge はこの担当は行っていない。
- 照合で確かめた事（読取りだけ）: PID 3804 は `jai-tui`（ttys010）、PID 3862 は messenger-client で peer `eneznzta` の PID と一致。surface の tty は ttys010。会話の保存 `20261230-175939-8430b5.json` は 319 turn、最後は `bb-vd7xxs` の終了報告（18:47:41Z）、handoff の `pending` は空、`active=false`、`uncertain=false`。CPU 時間は 3 秒間増えず、入力欄は空。3804 の子は messenger の MCP（PID 3805 の下）だけ。3804 が起こした実行の process は全て終了済み。
- 照合で確かめられなかった事: 画面の下端の「背景ジョブの終了・成功は未確認」の文言の出所（jai-tui の実体からは見つからなかった）。handoff の `backgroundJobs` の 3 件は全て process が終了済みで status は 0、`checkInvalidated=True` だったので、古い表示と判断して進めた。
- 実施した事: 2026-12-30T18:53:13Z に `cmux send --surface <S> -- '/new'`（exit 0）、入力欄が `/new` である事を読んだ後、`cmux send-key --surface <S> enter`（exit 0）。各 1 度だけ。`--force` は使っていない。
- 発行の後の実測: PID 3804・3862 は起動時刻が同じまま生きている（22:49:24・22:49:26 JST の起動）。peer `eneznzta` は broker に残っている（PID 3862、Last seen 18:53:27Z）。画面は「新しい会話」で入力欄は空。旧会話の file は 319 turn のまま、18:53:14Z に保存された。
- 未確認: 新しい会話のセッション file は見つかっていない（最初の入力まで作られない仕組みかは確かめていない）。peer `eneznzta` の summary は旧作業（#50）のままである。
- 行っていない事: 新規の起動、tmux、他の surface の操作、強制停止、製品・試験のコードの変更。
- 変更した file: この引継ぎ文書だけ。
- 残作業: 無い。次の Issue は Sam が別に割り当てる。
- 再開の手順: 指示が来た時は、`mcp__agent-messenger__check_messages` で本文を読み、受領を Board へ返す。`eneznzta` の状態を見る時は `ps -p 3804,3862` と `cmux read-screen --surface A9A57C00-05AC-40A9-A7D2-C58FB392059D --lines 8` を使う（読取りだけ）。

## 2026-12-31 保守補助 bb-duw152・bb-9qgg5n（最新の状態）

この節が最新である。上の bb-cnnbmk の節は、この節より前の状態である。

- 指示: Board の指示 bb-duw152（送り主 sam-http の中継）。203 の peer 8nsmsv97（jai-203-sam PID 1519377、peer PID 1519428、SSH Host proa1706 の tmux pane %8）を read-only で照合し、条件が全て実測できた時だけ /new と Enter を 1 回発行する。Mac の無名 peer zo57q86f（PID 89500）が空きの JAI TUI かを read-only で照合する。続く指示 bb-9qgg5n で、/new は未発行なら発行しない事になった。
- 203 pane %8: /new も Enter も発行していない。入力は一切していない。
- 203 の実測（read-only。2026-12-30T18:59:18Z・19:00:03Z・19:01:03Z の 3 回）: 下端は 3 回とも「応答中」「委任1/20 実行中1」。PID 1519377 の CPU 時間は 06:15:56 から 06:16:07 に増えた。セッション file 20261230-180903-42fc3d.json は 19:00:50Z に更新。画面の本文には、#411 の停止と Board（bb-aocnkj）への終了報告の送信済み、子 A（run 120186）は停止手段が無く未停止、とあった。PID 1519377（pts/2、jai-203-sam:0.0）と peer PID 1519428 は 12/28 06:11 UTC の起動のまま生きている。
- Mac の実測（read-only）: zo57q86f の PID 89500 は messenger-client で、親の JAI TUI は PID 73634（ttys007、cwd /Users/koube/work/tools/jai、12/24 05:21:04 JST 起動、--model claude-fable-5-2 --resume 20261223-202104-a2f479）。cmux は window:1000060000、workspace:1000060000（題 claude）、pane:1000060003、surface:1000060003（題 claude --model fable）。surface の UUID: BFF894E3-068A-47D1-805E-0BF20788F415
- Mac の空きの根拠（19:00:17Z と 19:01:04Z）: 画面は「完了」で入力欄は空。CPU 時間は 4:23.02 のまま。子は messenger の MCP だけ。会話の保存は 1245 turn、最終更新 2026-12-30T08:15:46Z、active=false、pending 空、uncertain=false。最後の応答は「現在の作業: なし。#382 の実装は割当の確定待ち」。読取りの範囲では空きに見える。
- 未確認: 203 の子 A がいつ止まるか。Mac 枠の #382 の割当の待ちが今も有効か。Mac 枠への入力はしていないので、入力を受け付けるかは確かめていない。
- 行っていない事: 新規の起動、pane・surface への入力、他の枠の操作、設定・秘密の操作、強制停止、製品・試験のコードの変更。#412 は扱っていない。
- 変更した file: この引継ぎ文書だけ。
- 残作業: 203 の /new は保留（bb-9qgg5n）。再開は Sam・Board の指示を待つ。
- 再開の手順: 指示が来たら check_messages で本文を読み、受領を Board へ返す。203 を見る時は ssh proa1706 で ps -p 1519377,1519428 と tmux capture-pane -p -t %8 を読む。下端が「完了」で入力欄が空、セッション file の handoff が active=false・pending 空、子 run が全て終了、を実測できた時だけ発行の可否を Board へ問う。

## 2026-12-31 保守補助 bb-duw152 の終了（bb-fnf537。最新の状態）

この節が最新である。上の bb-duw152・bb-9qgg5n の節の「残作業: 203 の /new は保留」は、この節で終了に変わった。

- 指示: Board の指示 bb-fnf537（送り主 sam-http の中継）。bb-duw152 の作業を終了する。203 は子 A が未停止なので入力は禁止。Mac の zo57q86f は、surface の UUID と旧割当・idle の照合の結果だけを報告する。追加の入力と別の作業は無い。
- 203 pane %8: /new も Enter も発行していない。入力は一切していない。最後の実測は 2026-12-30T19:01:03Z で、下端は「応答中」「委任1/20 実行中1」だった。その後は読んでいない。
- Mac の zo57q86f: surface の UUID は BFF894E3-068A-47D1-805E-0BF20788F415（cmux の --id-format の読取り）。他の識別と idle の根拠は上の節のとおりで、19:01:04Z より後は読んでいない。
- 検証: 上の節の行末の空白は commit 5a64bcc で除き、git diff --check は 0、remote の head と一致を確かめた。
- 未確認: 203 の子 A の停止。Mac 枠が入力を受け付けるか（入力していない）。
- 変更した file: この引継ぎ文書だけ。製品・試験のコードは変えていない。
- 残作業: 無い。203 の /new は、この作業では行わない。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。

## 2026-12-31 保守補助 bb-ycsz7i（Mac zo57q86f の /new。最新の状態）

この節が最新である。上の bb-fnf537 の節の「残作業: 無い」の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-ycsz7i（送り主 sam-http の中継）。Mac の空き JAI zo57q86f を再照合し、全て実測できた時だけ既存 surface へ /new と Enter を各 1 回（--force なし）発行する。新規起動・他枠・203 の操作・強制停止・製品変更は禁止。
- 発行前の照合（2026-12-30T19:07:37Z・19:07:44Z・19:08:06Z の 3 回）: surface の UUID BFF894E3-068A-47D1-805E-0BF20788F415 は surface:1000060003・ttys007 に対応。JAI TUI は PID 73634（起動 12/24 05:21:04、cwd /Users/koube/work/tools/jai、--resume 20261223-202104-a2f479）、peer は PID 89500。画面の下端は「完了」で入力欄は空、CPU 時間は 4:23.02 のまま、子は messenger の MCP（PID 89443）だけ、会話保存は 1245 turn・active=false・pending 空・uncertain=false・backgroundJobs null・sha256 09b795db…。
- 実施: 19:08:06Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。どちらも --force なし。他の入力は無い。
- 発行後の確認（19:08:13Z・19:08:28Z）: 画面の下端は「新しい会話」で入力欄は空。PID 73634／89500 は起動時刻が同じで生きている。子は 89443 だけ。surface の UUID・tty は同じ。
- 旧会話の保全: 保存 file 20261223-202104-a2f479.json は 1245 turn、最後の応答（08:15:41Z）、サイズ 11047307、generation 21 が発行前と同じ。sha256 は c46cfa5d… に変わった（file の updatedAt が 19:08:07Z になった）。
- 未検証: 旧会話の turn 列の全文が発行前と同じ事（発行前に turn 列の hash を取っていない）。新しい会話の保存 file（19:08:28Z の時点で新しい file は見当たらない）。list_peers での zo57q86f の表示（発行後は同じ cwd の範囲だけを読み、そこには出ない）。新しい会話が入力を受け付ける事（入力していない）。
- 変更した file: この引継ぎ文書だけ。製品・試験のコードは変えていない。203 と他の枠は操作していない。
- 残作業: 無い。#412 Logger は Sam が別に割り当てる。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261223-202104-a2f479。

## 2026-12-31 保守補助 bb-p5uwxl（Mac a11c6iq4 の /new。最新の状態）

この節が最新である。上の bb-ycsz7i の節の「残作業: 無い」の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-p5uwxl（送り主 sam-http の中継）。Mac の a11c6iq4（SB-95、Messenger PID 95988）の空きを確かめ、旧会話の保存・入力欄の空・他作業と子と未完了指示が無い事・同一の cmux surface／PID／peer／tty を実測できた時だけ /new と Enter を各 1 回発行する。他枠・新規起動・tmux・製品変更は禁止。
- 発行前の照合（2026-12-30T19:15:09Z〜19:16:25Z）: surface の UUID 063E1EF8-2403-4166-88D5-4D9B69AF8E9A は surface:1000060002・ttys006 に対応。JAI TUI は PID 95929（起動 12/31 03:29:39、args は jai-tui --mode auto --model claude-fable-5-2）、peer は PID 95988（95929 → 95930 → 95986 → 95988 の連鎖）。入力欄は空、画面の下端は「委任2/20 実行中0 背景ジョブの終了・成功は未確認」、CPU 時間は 0:38.68 のまま、子は messenger の MCP（PID 95930）だけ。
- 画面の「背景ジョブの終了・成功は未確認」の扱い: .jai-command-runs の 95929 の分 3 件（1798655562682-95929-3・1798655716346-95929-18・1798655891443-95929-23）は status が全て 0 で、ttys006 には login・bash・jai-tui の 3 process だけが居た。これを根拠に、他作業は無いと判断して発行した。画面の表示そのものは「完了」ではなかった。
- 旧会話の特定: 20261230-182939-a6d69d.json（createdAt 18:29:39.017Z が PID 95929 の起動時刻と合い、背景ジョブの ID に 95929 が入っている）。278 turn、active=false、uncertain=false、サブ実行 3 件は outcome ok。pending は空ではなく、サブ実行 233（完了=true）の記録が残っていた。Board の指示 7 件は全て reply 済み。発行前の file の sha256 は c36c9cb9…、turn 列の sha256 は c06472aef99ff37c…。
- 実施: 19:16:25Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。どちらも --force なし。他の入力は無い。
- 発行後の確認（19:16:33Z）: 画面の下端は「新しい会話」で入力欄は空。PID 95929／95988 は起動時刻が同じで生きている（CPU 時間 0:38.69）。子は 95930 だけ。surface の UUID・tty は同じ。
- 旧会話の保全: 発行後も 278 turn で、turn 列の sha256 は c06472aef99ff37c… のまま一致した。サイズは 1905395 のまま。file の sha256 は edf4b11c… に変わった（updatedAt が 19:16:26.768Z になった）。
- 未検証: 新しい会話の保存 file（19:16:34Z の時点で新しい file は見当たらない）。新しい会話が入力を受け付ける事（入力していない）。#95 PR119 の merge と Board の done（指示の本文の記載で、こちらでは読んでいない。当枠の旧会話の最後の読み戻しでは PR #119 は OPEN だった）。
- 変更した file: この引継ぎ文書だけ。製品・試験のコードは変えていない。他の枠は操作していない。
- 残作業: 無い。#110 の指示は Sam が Board から直接行う。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-182939-a6d69d。

## 2026-12-31 保守補助 bb-ko8t78／bb-nyruxs（203 の 8nsmsv97 の /new。中断の指示より先に実行済み。最新の状態）

この節が最新である。上の bb-p5uwxl の節の「残作業: 無い」の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-ko8t78（送り主 sam-http の中継、19:24:21Z）。203 の 8nsmsv97（JAI PID 1519377、Messenger PID 1519428、pts/2、pane %8、/home/vagrant/jai-203-sam/work）を read-only で照合し、条件が揃った時だけ既存 pane へ /new と Enter を各 1 回発行する。続いて bb-nyruxs（19:26:18Z）で、本人指示の撤回による中断が届いた（未発行なら発行しない、実行済みならその事実だけ報告して止める）。
- 経過: 照合と発行を 1 本にした SSH コマンド（Host proa1706、user vagrant）を 19:26:17Z に開始した。203 の側では 19:26:21Z に発行まで進んだ。中断の指示を読んだのはその後で、その時点で手元の ssh は優先入力のため一時停止中だった。つまり /new は中断の指示を読む前に実行済みである。
- 発行前の照合（2026-12-30T19:25:02Z〜19:26:21Z）: pane %8 は PID 1519377（起動 12/28 06:11:04、--resume 20261225-052820-311dc1）・pts/2・cwd /home/vagrant/jai-203-sam/work。peer 1519428 は 1519377 → 1519385 → 1519405 → 1519406 → 1519428 の連鎖。入力欄は空、CPU 時間は 06:17:35 のまま、子は messenger の MCP（PID 1519385）だけ。会話保存は 20261230-180903-42fc3d.json（344 turn、active=false、uncertain=false、Board の指示 10 件は全て reply 済み、サブ実行 3 件は outcome ok）。file の sha256 は 86aab751…、turn 列の sha256 は 2bb44d158378e7c1…。
- 判断を入れた点: 画面の下端は「完了」ではなく「委任1/20 実行中0 背景ジョブの終了・成功は未確認」だった。保存の pending は空ではなく（5361 文字、サブ実行 120186 完了=true の記録）、backgroundJobs も null ではなかった。.jai-command-runs の 1519377 の分 158 件のうち 5 件は status が 0 ではない（status 2 が 2 件、status 無しが 3 件で、うち 1 件は state cancelled）。158 件の PID は全て生きておらず、/tmp/tmux-1001/a411a4 のソケットに応答する server は無く、a-411・wt-411・a411a4 を含む process も無かった。これを根拠に、動いている他作業は無いと判断して発行した。
- 実施: 19:26:21Z に tmux send-keys -l で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、tmux send-keys で Enter を 1 回（終了コード 0）。force・kill・権限変更は無い。他の入力は無い。
- 発行後の確認（19:26:29Z と、別の read-only の接続で 19:26:53Z）: 画面の下端は「新しい会話」で入力欄は空。PID 1519377／1519428 は起動時刻が同じで生きている（CPU 時間 06:17:35 のまま）。子は 1519385 だけ。pane %8・pts/2 は同じ。203 の側に先の script は残っていない。
- 旧会話の保全: 発行後も 344 turn で、turn 列の sha256 は 2bb44d158378e7c1… のまま一致した。サイズは 2428672 のまま。file の sha256 は f8344c59… に変わった（updatedAt が 19:26:22.423Z になった）。
- 中断の後: 手元の ssh（実行 ID 1798658777452-8148-296）は一度止めたままにし、203 の側の完了を別の接続で読んでから再開して出力だけを受け取った（status 0）。203 へ追加の入力はしていない。旧会話へは戻していない（戻す操作は指示に無い）。
- 未検証: 新しい会話の保存 file（19:26:53Z の時点で新しい file は見当たらない）。新しい会話が入力を受け付ける事（入力していない）。list_peers での 8nsmsv97 の発行後の表示（読んでいない）。
- 変更した file: この引継ぎ文書だけ。製品・試験のコードは変えていない。他の枠（%9・%10）は操作していない。#413／#414 の作業はしていない。
- 残作業: 無い。203 の 8nsmsv97 を旧会話へ戻すかは Sam の判断を待つ（戻す時は jai-tui --resume 20261230-180903-42fc3d。実行中の TUI の中での戻し方は確かめていない）。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。

## 2026-12-31 保守補助 bb-85x43l（Mac eneznzta の /new と fc4wvi9t の読取り。最新の状態）

この節が最新である。上の bb-ko8t78／bb-nyruxs の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-85x43l（送り主 sam-http の中継、2026-12-30T19:50:01Z）。#112 の eneznzta（peer PID 3862）を照合し、Board の旧指示・未保存・子稼働が無い時だけ、同じ cmux surface の JAI で /new を 1 度だけ実行する。fc4wvi9t（ttys026）は読取りだけで、独立の JAI セッションか重複 peer かを確かめる。新規起動・ターミナル・他枠の変更・別作業は禁止。
- 対象の識別: peer PID 3862 の祖先は 3860 → 3805 → JAI TUI の PID 3804（起動 12/30 22:49:24 JST、ttys010、cwd /Users/koube/work/mcp-tools/superbash、jai-tui --mode auto --model claude-fable-5-2）。surface は surface:1000060021（UUID A9A57C00-05AC-40A9-A7D2-C58FB392059D）。
- 発行前の照合（19:50:35Z、19:51:12Z〜19:51:20Z、19:51:58Z）: 会話保存 20261230-185314-302449.json は 204 turn、active=false、uncertain=false、pending 空、backgroundJobs null、サブ実行 2 件は ok。Board の指示 bb-4jqor1 と bb-70lx32 はどちらも reply 済み。子孫は messenger の MCP の連鎖だけ。入力欄は空で、画面と CPU 時間（3:06.29）は変わらなかった。file の sha256 は 2ad399e8…、turn 列の sha256 は dfc534dc9720643c…。
- 判断を入れた点: 画面の下端は「完了」ではなく「作業は終わっていない。条件を満たす成果は確認できていない…」というハーネスの表示だった。.jai-command-runs の 3804 の分 10 件のうち 2 件は status が 0 ではない（state cancelled で status 無しが 1 件、status 2 が 1 件）が、PID は生きていない。保存が active=false で、最終報告が Board へ返信済みである事を根拠に発行した。
- 実施: 19:51:58Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。どちらも --force なし。他の入力は無い。
- 発行後の確認（19:52:06Z）: 画面の下端は「新しい会話」で入力欄は空。PID 3804／3862 は起動時刻が同じで生きている。子は 3805 だけ。surface の UUID・tty・cwd は同じ。
- 旧会話の保全: 発行後も 204 turn で、turn 列の sha256 は発行前と一致した。サイズは 2067229 のまま。file の sha256 は cff99d2e… に変わった（updatedAt が 19:51:59.809Z になった）。戻す時は jai-tui --resume 20261230-185314-302449。
- 元 worktree の保全: repo/impl-112 は発行の前後とも branch feat/112-gitea-use、head d727c69、upstream と一致、dirty 0、stash 0。
- fc4wvi9t（読取りだけ）: peer PID 96232（messenger-client）は ttys026 にあり、親の連鎖は 96230 → 96073 → 95970。95970 は /Users/koube/.local/bin/claude --session-id 02b1c411-c821-47bb-ba80-bf2d1762cae2（起動 12/30 21:44:58 JST）。surface は surface:1000060027（UUID 5FC6D8EF-AA6D-4A1D-834F-62B1AC616BA7、題「claude」）。祖先に jai-tui は無い。JAI TUI の重複 peer ではなく、別 surface の独立した Claude Code のセッションである。誰が開いたかと今の作業内容は確かめていない。操作していない。
- 未検証: 新しい会話の保存 file（19:52:07Z の一覧では特定できていない）。新しい会話が入力を受け付ける事（入力していない）。
- 変更した file: この引継ぎ文書だけ。製品・試験のコードは変えていない。他の枠は操作していない。
- 残作業: 無い。#137 の試験は Sam が直接割り当てる。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。

## 2026-12-31 保守補助 bb-402nh1（#96 czg5ibam と #82 7pjvtqdl の /new。最新の状態）

この節が最新である。上の節までの「残作業: 無い」の後に届いた、別の作業の記録である。

- 指示: Board の指示 bb-402nh1。#96 の czg5ibam と #82 の 7pjvtqdl を read-only で照合し、条件が揃った枠だけ既存 surface へ /new と Enter を各 1 回（--force なし）発行する。
- #96 czg5ibam（JAI PID 2700／peer PID 2758、surface UUID D1B4FFF0-BD39-4C58-9611-3CC384CECFBC）: 2026-12-30T20:03Z 台に /new と Enter を各 1 回発行した（どちらも終了コード 0、--force なし）。発行後の画面は「新しい会話」で入力欄は空、PID 2700／2758 は同じ起動時刻、旧会話の turn 列の hash は発行前後で同じ、worktree と remote の candidate/96-no-credential-root-env（e7f7c5d）も同じ。20:05:16Z の読取りでも画面は「新しい会話」。
- #82 7pjvtqdl（JAI PID 29171／peer PID 29229、子 PID 29172、surface UUID A4F5B3BB-00CF-4CD0-8268-02B2A154EB8B＝surface:1000060032・ttys011、会話保存 20261230-173048-5bd28c.json）: 1 回目の照合では未返信の instruction が 1 件（bb-jxr481）と出たので発行しなかった。会話保存を読むと、bb-jxr481 は #47 の会話（20261230-165306-456a71.json）が Board から受けて返信した指示で、#82 の会話では履歴検索の引数とその結果の引用にだけ出る。#82 の会話が Board から直接受けた指示は 8 件（bb-5cfuoj・bb-qrthzz・bb-tp86ag・bb-7mwb5o・bb-ic4b26・bb-q97tvs・bb-mwvlyj・bb-zcl1hw）。
- #82 の再照合（20:05:07Z）: 条件を「Board から直接受けた指示のうち、assistant の send_message に reply が無い物が 0 件」に直した。結果は active=False・uncertain=False・pending 空・未返信 0 件・758 turn、画面の下端は「背景ジョブの終了・成功は未確認」で入力欄は空、「応答中」「実行中」の表示なし、CPU 時間 2:22.82 のまま、子は 29172 だけ。
- #82 の実施（20:05:08Z）: cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。どちらも --force なし。他の入力は無い。
- #82 の発行後（20:05:15Z）: 画面の下端は「新しい会話」で入力欄は空。PID 29171／29229 は同じ起動時刻。子は 29172 だけ。旧会話は 758 turn で turn 列の sha256（1f05722d…）が発行前と同じ（file の updatedAt は 20:05:09Z になった）。worktree repo/test-82r は branch test/82-credential-register-v12・head e8dc39a・upstream e8dc39a・未 commit の変更は docs/handoff-82-credential-register-v12.md の 1 件（diff の hash 5c1b7b68…）で発行前後とも同じ。remote の test/82-credential-register-v12 は e8dc39a のまま。
- 未検証: #82 の画面の「背景ジョブの終了・成功は未確認」が指すジョブの終了と成否（子 process は 29172 だけという事までを読んだ）。#82 の worktree に残る未 commit の引継ぎ文書の中身（触れていない）。新しい会話の保存 file。両枠の新しい会話が入力を受け付ける事（入力していない）。未返信 0 件の判定は会話保存の文字列の照合によるもので、Board の側の記録とは突き合わせていない。
- 変更した file: この引継ぎ文書だけ。製品・試験のコードは変えていない。他の枠は操作していない。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は、#82 は jai-tui --resume 20261230-173048-5bd28c。

## 2026-12-31 保守補助 bb-bq6pe2（czg5ibam の 2 回目の /new。最新の状態）

この節が最新である。上の bb-402nh1 の節の「残作業: 無い」の後に届いた、別の作業の記録である。

- 指示: Board の指示 bb-bq6pe2（送り主 sam-http の中継）。czg5ibam（JAI PID 2700／peer PID 2758）の空き・保存・未返信なしを確かめ、既存 surface へ /new と Enter を 1 度だけ発行し、旧会話・ローカル監査文書・前 worktree の保全と、同じ PID／peer／surface の blank を返信する。#47 の 59tl31rx には触れない。新規起動・強制・他枠の変更は禁止。
- 対象: surface UUID D1B4FFF0-BD39-4C58-9611-3CC384CECFBC＝surface:1000060020・ttys009。JAI TUI は PID 2700（起動 12/30 22:36:14、cwd /Users/koube/work/mcp-tools/superbash）、peer は PID 2758（起動 12/30 22:36:15）、子は PID 2701（messenger の MCP）だけ。この枠は bb-402nh1 で 20:03Z 台に 1 度 /new 済みで、今回の対象はその後の会話（保存 20261230-200342-c14370.json、peer の名前は SB-test-pr-base-align）。
- 発行前の照合（2026-12-30T20:12:58Z・20:13:06Z・20:13:51Z）: 入力欄は空、「応答中」「実行中」の表示なし、CPU 時間は 4:19.87 のまま。会話保存は 49 turn・active=False・uncertain=False・pending 空・backgroundJobs null。Board から直接受けた指示は bb-yj22oh と bb-csobrl の 2 件で、reply の無い物は 0 件。最後の応答（20:11:13Z）は bb-csobrl の完了報告。
- 発行前の画面の下端は「完了」ではなく「作業は終わっていない。条件を満たす成果は確認できていない（…」（末尾は画面幅で切れていて読めていない）だった。上の実測から空きと判断して発行した。
- 実施（20:13:52Z）: cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。どちらも --force なし。他の入力は無い。
- 発行後（20:13:59Z）: 画面の下端は「新しい会話」で入力欄は空。PID 2700／2758 は同じ起動時刻。子は 2701 だけ。surface の UUID・ref・tty は同じ。CPU 時間は 4:19.88。
- 旧会話の保全: 20261230-200342-c14370.json は 49 turn・サイズ 224840 で、turn 列の sha256（f4d6275e…）が発行前と同じ（file の updatedAt は 20:13:53Z になった）。
- ローカル監査文書の保全: 作業ディレクトリ直下の handoff-SB-test-pr-base-align.md（6074 byte、更新 12/31 05:11:13 JST）は sha256 c464da66… が発行前後で同じ。リポには commit されていない。
- worktree の保全: repo/impl-96（feat/96-credential-manager・0a170c1）、repo/impl-96-tb（candidate/96-no-credential-root-env・6dc6003）、repo/test-98（test/98-registration-ui・f4f704e）、repo/test-102（test/102-gitea-registration・8a1c005）は、branch・head・status・diff の hash・未追跡 file の hash・stash 数が発行前後で同じ。impl-96 と impl-96-tb には未追跡の packages/superbash/tests/credential_manager.rs が 1 件ずつ残っている。
- remote: candidate/96-no-credential-root-env e7f7c5d、feat/96-credential-manager 0a170c1、feat/96-target-binding 19c3188、test/102-gitea-registration 8a1c005、test/98-registration-ui f4f704e で、発行前後とも同じ。
- 未検証: 発行前の画面の下端の表示が指す内容の全文。新しい会話の保存 file。新しい会話が入力を受け付ける事（入力していない）。未返信 0 件の判定は会話保存の文字列の照合によるもので、Board の側の記録とは突き合わせていない。#98／#102 の merge・Close の状態（こちらでは読んでいない）。「前 worktree」がどれを指すかは指示に無く、上の 4 つを対象にした。repo/impl-96-tb の local head 6dc6003 と remote の e7f7c5d の差の中身。
- 変更した file: この引継ぎ文書だけ。製品・試験のコードは変えていない。#47 の 59tl31rx と他の枠は操作していない。
- 残作業: 無い。#45 の登録実装の後続は Sam が直接割り当てる。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-200342-c14370。

## 2026-12-31 保守補助 bb-cjahma（#47 59tl31rx と #82 7pjvtqdl の /new。最新の状態）

この節が最新である。上の節の「残作業: 無い」の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-cjahma。#47 59tl31rx と #82 7pjvtqdl を読取りで照合し、枠ごとに条件が全て揃った時だけ既存 surface へ /new と Enter を各 1 回（--force なし）発行する。
- #47 59tl31rx の発行前の照合（2026-12-30T20:16:41Z〜20:18:55Z）: JAI TUI は PID 2846（起動 12/30 22:38:41、ttys022、cwd /Users/koube/work/mcp-tools/superbash）、peer は PID 2908、surface の UUID は 3FB8DBC5-C3D2-4F22-A706-D7266B4AD6CF（surface:1000060024）。会話保存 20261230-165306-456a71.json は 877 turn・active=False・uncertain=False・pending 空、直接受けた instruction 19 件に未返信は無く bb-346pam は返信済み。backgroundJobs 17 件は全て status の file が在り、終了コードは 0、pid の生存は無い。画面の入力欄は空、CPU 時間は 7:36.15 のまま、子は messenger の MCP（PID 2847、孫 2905）だけ。画面の下端には「背景ジョブの終了・成功は未確認」の表示が在った。
- #82 7pjvtqdl の発行前の照合（同じ時間帯）: JAI TUI は PID 29171（起動 12/31 01:03:35、ttys011）、peer は PID 29229、surface の UUID は A4F5B3BB-00CF-4CD0-8268-02B2A154EB8B（surface:1000060032）。20:16:41Z の時点では会話保存が active=True で CPU 時間も増えていたので待ち、20:16:42Z の応答の後に active=False になった。会話保存 20261230-200509-47150e.json は 81 turn・uncertain=False・pending 空、直接受けた instruction 2 件に未返信は無く bb-5szb8d は返信済み、backgroundJobs は無い。画面の入力欄は空、CPU 時間は 2:35.88 のまま、子は messenger の MCP（PID 29172、孫 29227）だけ。
- 実施: #47 へ 20:18:55Z、#82 へ 20:19:08Z に、cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。どちらも --force なし。他の入力は無い。
- 発行後の確認（20:19:02Z・20:19:15Z・20:19:40Z）: 2 枠とも画面の下端は「新しい会話」で入力欄は空。JAI と peer の起動時刻は発行前と同じ。surface の UUID・tty は同じ。list_peers（同じ cwd の範囲、20:19Z）に 59tl31rx は PID 2908、7pjvtqdl は PID 29229 で出ている。
- 旧会話の保全: turn 列の sha256 は発行の前後で同じ（#47 は 3958a0ba…、#82 は 23b0dc8e…）。turn 数とサイズ（11161726・664524）も同じで、file の updatedAt だけが発行の時刻に変わった。
- 成果の保全: repo/impl-47（feat/47-registration-with-96、head 19ab4d0、origin a2ea36a より docs の 2 commit 先で未 push、未追跡 5 file）、repo/test-82r（test/82-credential-register-v12、head db793d6、docs/handoff-82-credential-register-v12.md が未 commit の変更）、repo/test-82、remote の 4 branch、.scratch/t82-handoff-local-after-db793d6.patch（bedd6ab8…）、.scratch/impl47-parent-notes.md（1b72013d…）は発行の前後で同じ。.scratch 全体の照合は不一致だったが、20:18:42Z 以降に変わった file は .scratch/t137-join の中だけ（5471 件）で、その外は 0 件だった。
- 持ち越しの注意: #82 の旧会話の最後の画面には、引継ぎ文書の 20:12Z 以降の 7 節が未 commit で作業 tree と上の patch にだけ在り、置き場所の判断を Sam と Board へ依頼して返信待ち、と書かれていた。この判断は未決のままである。#47 の統合受入は未実施のままである。
- 未検証: 2 枠の新しい会話の保存 file の特定。新しい会話が入力を受け付ける事（入力していない）。.scratch/t137-join を書き換えた process（pgrep では見つからなかった）。
- 変更した file: この引継ぎ文書だけ。製品・試験のコード、他の worktree、他の枠は変えていない。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-165306-456a71（#47）、jai-tui --resume 20261230-200509-47150e（#82）。
- Board への報告（追記）: bb-cjahma の受領の返信は 2026-12-30T20:16Z に送信済み。完了報告は、上の記録を push した後（HEAD 35b3488 の後）に bantou-board（l5xjc8hf）へ送信し、「Message sent」の結果を得た。Board からの応答は未確認である。

## 2026-12-31 保守補助 bb-n5up3k（#110 a11c6iq4 の /new。最新の状態）

この節が最新である。上の bb-cjahma の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-n5up3k（Sam 由来）。終了済みの #110 a11c6iq4 だけを読取りで照合し、条件が揃った時だけ既存 surface へ /new と Enter を各 1 回発行する。新規起動・強制・他枠の操作はしない。
- 発行前の照合（2026-12-30T20:22:46Z〜20:25:06Z）: JAI TUI は PID 95929（起動 12/31 03:29:39、ttys006、cwd /Users/koube/work/mcp-tools/superbash）、peer は PID 95988（95929 の曾孫。間は 95930・95986）、surface の UUID は 063E1EF8-2403-4166-88D5-4D9B69AF8E9A（surface:1000060002、tty=ttys006 の一致は 1 行、表題は「~/work/business」）。会話保存 20261230-191626-7a0712.json は 402 turn・active=False・uncertain=False、直接受けた instruction 7 件に未返信は無く bb-z8olkk は返信済み、undelivered は無い。画面の入力欄は空、CPU 時間は 1:29.19 のまま、保存 file の mtime も不変、子は messenger の MCP（PID 95930、孫 95986）だけ。
- 発行前に個別に確かめた 2 点: (1) handoff の pending は空でなく（1230 文字）、中身は「サブ実行 2018 … 完了=true」の依頼文 1 件だった。最後の turn は assistant の応答で、本文がサブ実行 2018 の結果に答えており、道具の呼出しは無かった。(2) backgroundJobs 4 件は .jai-command-runs の status が全て 0、記録された pid（13745・26662・64529・67086）の生存は無い。ただし state の file は「running」のままで、画面の下端にも「背景ジョブの終了・成功は未確認」の表示が在った。
- 実施: 20:25:06Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。--force なし。他の入力は無い。
- 発行後の確認（20:25:13Z）: 画面の下端は「新しい会話」で入力欄は空。JAI と peer の起動時刻は発行前と同じ。surface の UUID・tty は同じ。子は 95930 だけ。
- 旧会話の保全: turn 列の sha256 は発行の前後で同じ（370d630e…）。turn 数 402 とサイズ 5532624 も同じで、updatedAt だけが 20:25:07Z に変わった。
- 成果の保全（発行の前後で同じ）: repo/test-110（test/110-gitea-use、head 29b1f29、upstream と同じ、追跡 file の変更なし、stash 0）、remote の test/110-gitea-use と refs/pull/139/head は 29b1f29、candidate/110-server-tests は local・remote とも 2fe260b。未追跡の repo/test-110/.scratch/keep と pr-110-body.md（9 file、照合 4425366a…）、局所の引継ぎ補遺 .scratch/keep/handoff-110-addendum-bb-z8olkk.md（9e987be1…）、docs/handoff-110-gitea-use-test.md（b70e62d2…）、scratch の worktree 3 つ（cand-110 2fe260b、t110-on-112 f822b62、t110-on-96 0a170c1。status と diff の照合）。
- 持ち越しの注意: #110 の旧会話の最後の応答には、docs/handoff-110-gitea-use-test.md は更新しておらず（commit すると PR #139 の head が動くため）、最新の状況は未追跡の補遺にだけ在り、追記を入れるかどうかは Board に指示を求めている、と書かれていた。この判断は未決のままである。補遺は remote に無い。
- 未検証: 新しい会話の保存 file の特定。新しい会話が入力を受け付ける事（入力していない）。
- 変更した file: この引継ぎ文書だけ。製品・試験のコード、他の worktree、他の枠は変えていない。
- 残作業: 無い。次の割当は Sam が行う。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。#110 の旧会話へ戻す時は jai-tui --resume 20261230-191626-7a0712。
- 追記（2026-12-30T20:26Z 頃）: bb-n5up3k の完了報告を Board（bantou-board）へ送信した（send_message の結果は「Message sent to bantou-board」）。Board からの返信は未確認。この会話の保存に出た bb-jxr481 は、読めた範囲（turn 448〜452）では他の枠（#82・#47）の会話保存を走査した結果の引用で、この会話宛ての指示ではなかった（turn 453 は未読）。

## 2026-12-31 保守補助 bb-634p6b（#45 czg5ibam の /new。最新の状態）

この節が最新である。上の bb-n5up3k の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-634p6b（Sam 由来）。終了済みの #45 czg5ibam を読取りで照合し、条件が揃った時だけ同一 surface へ /new と Enter を各 1 回発行する。新規起動・他枠の変更・強制はしない。
- 発行前の照合（2026-12-30T20:28:00Z〜20:28:59Z）: JAI TUI は PID 2700（起動 12/30 22:36:14、ttys009、cwd /Users/koube/work/mcp-tools/superbash）、peer は PID 2758（2700 の曾孫。間は 2701・2756）、surface の UUID は D1B4FFF0-BD39-4C58-9611-3CC384CECFBC（surface:1000060020、tty=ttys009 の一致は 1 行）。会話保存 20261230-201353-e1e722.json は 67 turn・active=False・uncertain=False・pending 空、直接受けた instruction 2 件（bb-gfcj20・bb-l6kerj）に未返信は無く bb-gfcj20 は返信済み、undelivered は無く、backgroundJobs は 0 件。画面の入力欄は空、CPU 時間は 4:28.81 のまま、保存 file の mtime も不変、子は messenger の MCP（PID 2701、孫 2756）だけ。
- 発行前に在った注意の 2 点: (1) 画面の下端に「作業は終わっていない。条件を満たす成果は確認できていない（…」の表示が在った（右側は切れて読めていない）。最後の turn は 20:25:57Z の assistant の最終報告で、以後の動きは無かった。(2) PID 2700 の過去の背景ジョブの跡 12 件のうち 3 件は status が空（2 件）か 74（1 件）だった。記録された pid の生存は無い。
- 実施: 20:28:59Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。--force なし。他の入力は無い。
- 発行後の確認（20:29:06Z）: 画面の下端は「新しい会話」で入力欄は空。JAI と peer の起動時刻は発行前と同じ。surface の UUID・tty は同じ。子は 2701 だけ。
- 旧会話の保全: turn 列の sha256 は発行の前後で同じ（0a91c776…）。turn 数 67 とサイズ 533542 も同じで、updatedAt だけが 20:29:00Z に変わった。
- 成果の保全（発行の前後で同じ）: repo/impl-45（feat/45-gitea-registration、head 7310f64、変更なし、stash 0）、repo/cand-45-cref（candidate/45-credential-ref、head e067dc6、変更なし、stash 0）、2 つの worktree の docs/handoff-45-gitea-registration.md（43492a79…・af563063…）、.scratch/45 と .scratch/t82-ctx45.txt（照合 885c5583…）、remote の feat/45-gitea-registration と refs/pull/129/head は 7310f64、candidate/45-credential-ref は e067dc6。
- 持ち越しの注意: #45 の旧会話の最後の応答には、訂正の送信結果は引継ぎ文書に書いていない（追記すると PR129 の head が進むため）、Sam の判断待ち（#96 合流後の 1 行の取込み、merge、#45 の Close）、と書かれていた。この判断は未決のままである。
- 未検証: 新しい会話の保存 file の特定。新しい会話が入力を受け付ける事（入力していない）。
- 変更した file: この引継ぎ文書だけ。製品・試験のコード、他の worktree、他の枠は変えていない。
- 残作業: 無い。次は Sam が #106 の仕様レビュー対応を割り当てる。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。#45 の旧会話へ戻す時は jai-tui --resume 20261230-201353-e1e722。
- 追記（2026-12-30T20:30Z 頃）: bb-634p6b の完了報告を Board（bantou-board）へ送信した（send_message の結果は「Message sent to bantou-board」）。Board からの返信は未確認。list_peers（20:29Z）に czg5ibam は PID 2758 で出ていた。その Summary は PR129 head 7db28357 のままで、実際の head 7310f64 と異なる（変更していない）。

## 2026-12-31 保守補助 bb-nv35lz・bb-alyoek（#48 59tl31rx の /new。最新の状態）

この節が最新である。上の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-nv35lz（#48 59tl31rx を照合し、条件が揃った時だけ /new と Enter を各 1 回）と bb-alyoek（未発行なら実終端・未返信なしを照合して 1 回だけ実施、発行済みなら二度送らない。repo/impl-48 の local の doc-only 最新 0a895d7 は保全）。どちらも受領を Board へ返信した。
- 待ち: 2026-12-30T20:31:45Z〜20:37:59Z は画面が「応答中」、会話保存 20261230-201856-074ba0.json が active=True、CPU 時間も増えていたので、読取りだけで待った。20:38:26Z と 20:38:41Z に停止（active=False、応答中の表示なし、CPU 時間 7:48.01 のまま）を 2 回続けて確認した。
- 発行前の照合（20:39:21Z〜20:39:29Z）: JAI TUI は PID 2846（起動 12/30 22:38:41、ttys022）、peer は PID 2908、surface の UUID は 3FB8DBC5-C3D2-4F22-A706-D7266B4AD6CF（surface:1000060024）。会話保存は 118 turn・active=False・uncertain=False・pending 空・backgroundJobs 無し・undelivered 無し。直接受けた instruction は bb-k7i2aw と bb-68uzbm の 2 件で未返信は無い。画面の入力欄は空で下端は「完了」、子は messenger の MCP（PID 2847、孫 2905）だけ、tty の process は 2846・44580・44581 だけ。
- 実施: 20:39:29Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。--force なし。他の入力は無い。二度目は送っていない。
- 発行後の確認（20:39:36Z）: 画面の下端は「新しい会話」で入力欄は空。JAI と peer の起動時刻、surface の UUID・tty は発行前と同じ。list_peers（同じ cwd の範囲）に 59tl31rx は PID 2908 で出ている。
- 旧会話の保全: turn 列の sha256（1245e6af…）、turn 数、サイズ（1205905）は発行の前後で同じで、file の updatedAt だけが変わった。
- 成果の保全: repo/impl-48（feat/48-registration-app）は head 0a895d7、origin 6cba220 より 6 commit 先（180411a・6be3a20・4034ae5・4a9ef5d・b7bf6d7・0a895d7、全て未 push）、作業 tree の変更無し、stash 無し。remote は 6cba220 のまま。.scratch/sb48-join（7 file）と worktree の一覧も発行の前後で同じ。push していない。
- 報告: bb-nv35lz と bb-alyoek の完了報告を Board へ送信した（send_message の結果はどちらも「Message sent to bantou-board」）。Board からの返信は未確認。
- bb-jxr481 について: この会話の保存の照合で未返信と出たが、該当箇所（turn 449）は他の枠（#47）の会話保存を走査した出力の引用で、本文も #47 宛ての判断回答だった。この会話宛ての指示ではないと判断した（turn 453 以降の全文は読んでいない）。
- 持ち越しの注意: #48 の旧会話の最後の報告では、追加入力の送信の結合、callback 待ちの結合、実 Bantou Host での受入、2 度目の独立レビューなどが未達のままである。list_peers の 59tl31rx の summary は「#47 feat/47-registration-state repo/impl-47」のままで、変えていない。
- 未検証: 新しい会話の保存 file の特定。新しい会話が入力を受け付ける事（入力していない）。
- 変更した file: この引継ぎ文書だけ。製品・試験のコード、他の worktree、他の枠は変えていない。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-201856-074ba0（#48）。

## 2026-12-31 保守補助 bb-al6t1l（#49 7pjvtqdl の /new。最新の状態）

この節が最新である。上の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-al6t1l（from sam-http）。#49 7pjvtqdl の bb-ng1bzk の最終終了について、既存の同一 cmux 枠の新しい会話化だけを行う。旧会話の保存・全返信・実停止・空入力・子の稼働なしを読取りで確認し、揃った時だけ /new と Enter を各 1 回。PR131 head 1b24188、repo/impl-49、local 候補 a9be3eb・9b2f602、scratch は保全し、push しない。受領は Board へ返信した。
- 発行前の照合（2026-12-30T20:41:28Z〜20:42:35Z）: JAI TUI は PID 29171（起動 12/31 01:03:35、ttys011）、peer は PID 29229（起動 12/31 01:03:36）、surface の UUID は A4F5B3BB-00CF-4CD0-8268-02B2A154EB8B（surface:1000060032、一致 1 行）。会話保存 20261230-201909-5eaa7d.json は 73 turn・サイズ 637235・active=False・uncertain=False・pending 空・backgroundJobs 無し・undelivered 無し。直接受けた instruction は bb-ng1bzk と bb-po48gz の 2 件で未返信は無い。最後の turn は 20:34:22Z の assistant。画面の入力欄は空、応答中の表示は無く、CPU 時間は 2:44.82 のまま、会話保存の mtime も不変。子は messenger の MCP（PID 29172、孫 29227）だけ、tty の process は 28586・28587・29171 だけ。画面の下端には「作業は終わっていない。条件を満たす成果は確認できていない…」の表示が在った。
- 実施: 20:42:35Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。--force なし。他の入力は無い。新規起動・他枠への操作は無い。
- 発行後の確認（20:42:43Z・20:43:13Z）: 画面の下端は「新しい会話」で入力欄は空。JAI と peer の起動時刻、surface の UUID・tty は発行前と同じ。子は PID 29172 だけ。list_peers（同じ cwd の範囲）に 7pjvtqdl は PID 29229 で出ている。
- 旧会話の保全: turn 列の sha256（e3cfd9da…）、turn 数 73、サイズ 637235 は発行の前後で同じで、file の updatedAt だけが 20:42:37Z に変わった。
- 成果の保全: repo/impl-49（feat/49-npm-registration、head 1b2418875d23141ca81ad3b0d1ef7d95746e6b72、remote も同じ）、repo/cand-49-on-96（a9be3eb）、repo/cand-49-on-80-09（9b2f602）は、head・作業 tree（変更無し・未追跡 0・stash 0）とも発行の前後で同じ。reflog の最新は発行前の時刻（05:32:06・05:23:27・05:30:08 +0900）。.scratch/t49（18474 file、内容の照合 a267e74b…）と .scratch/t82-*49* の 6 file も同じ。push していない。
- 照合の不一致: git worktree list 全体の hash だけが発行の前後で不一致だった（11af8d71… → c227fae3…）。#49 の 3 worktree の行は同じ。20:42:14Z 以降に HEAD の file が動いた worktree は cand-96-schema だけ（05:42:42 +0900）だった。発行前の一覧そのものは保存していないので、これが不一致の原因というのは推定である。cand-96-schema には触れていない。
- 持ち越しの注意: #49 の旧会話の最後の報告では、正本 repo/impl-49/docs/handoff-49-npm-registration.md に bb-ng1bzk の受領・終了は未記載で、git 管理外の .scratch/t49/handoff-addendum-bb-ng1bzk.md に覚え書きが在る。登録の入口から保存までの通し、N-2、Linux・実 registry は未達のままである。#96 の schema 承認前に PR #131 は merge しない、という指示も旧会話に在る。
- 未検証: 新しい会話の保存 file の特定（作成時刻での抽出では特定できなかった）。新しい会話が入力を受け付ける事（入力していない）。
- 変更した file: この引継ぎ文書だけ。製品・試験のコード、他の worktree、他の枠は変えていない。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-201909-5eaa7d（#49）。

## 2026-12-31 保守補助 bb-u52pfc（#105 a11c6iq4 の /new。最新の状態）

この節が最新である。上の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-u52pfc（from sam-http）。#105 a11c6iq4 の最終終了（bb-ucxghb）について、既存の同一 cmux 枠の新しい会話化だけを行う。実終端・全返信・会話保存・空入力・子の稼働なしを確認し、揃った時だけ /new と Enter を各 1 回。repo/spec-105、旧候補、引継ぎ控えは保全し push しない。元 branch の削除・他枠への操作・新規起動はしない。受領は Board へ返信した。
- 発行前の照合（2026-12-30T20:45:56Z〜20:46:50Z）: JAI TUI は PID 95929（起動 12/31 03:29:39、ttys006）、peer は PID 95988（起動 12/31 03:29:39）、surface の UUID は 063E1EF8-2403-4166-88D5-4D9B69AF8E9A（surface:1000060002、一致 1 行）。会話保存 20261230-202507-56f626.json は 59 turn・サイズ 398485・active=False・uncertain=False・pending 空・backgroundJobs 無し・undelivered 無し。直接受けた instruction は bb-fwjv36 と bb-ucxghb の 2 件で未返信は無い。最後の turn は 20:33:57Z の assistant。画面の入力欄は空、下端は「完了」、応答中の表示は無く、CPU 時間は 1:34.20 のまま、会話保存の mtime も不変。子は messenger の MCP（PID 95930、孫 95986）だけ、tty の process は 74295・74390・95929 だけ。
- 実施: 20:46:50Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。--force なし。他の入力は無い。新規起動・他枠への操作・branch の削除は無い。
- 発行後の確認（20:46:57Z）: 画面の下端は「新しい会話」で入力欄は空。JAI と peer の起動時刻、surface の UUID・tty は発行前と同じ。子は PID 95930 だけ。CPU 時間は 1:34.21。list_peers（同じ cwd の範囲）に a11c6iq4 は PID 95988、名前 SB-105-github-use-spec で出ている（summary の文面は #110 のままだった）。
- 旧会話の保全: turn 列の sha256（87c43db2…）、turn 数 59、サイズ 398485 は発行の前後で同じで、file の updatedAt だけが 20:46:51Z に変わった。
- 成果の保全: repo/spec-105（docs/105-github-use-spec、head fe7bb4e3ae45dfa248822f349208d2ea762e9660、remote の branch と refs/pull/117/head も同じ、作業 tree 変更無し・未追跡 0・stash 0）は発行の前後で同じ。作業ディレクトリ直下の .handoff-105-completion-note.md（627e7d51…、2669 byte）と .handoff-105-postpush.patch（dbce5a1c…、2744 byte）は内容・サイズ・mtime とも同じ。.pr-105-body-v1.md・.pr-105-body-v2.md・.pr-105-body.md・.uq-105-section10.md は存在の一覧が同じ（内容の hash は取っていない）。push していない。
- 持ち越しの注意: #105 の旧会話の最後の報告では、repo/spec-105/docs/handoff-105-github-use-spec.md の最新の節は bb-fwjv36 の時点で、完了処理の記録は上の 2 つの控えにだけ在る。UQ-1・UQ-6 は共通 I/F の確定待ちと書かれていた。
- 未検証: 指示に在る「PR117 は統合済み、#105 は Close 済み」の現状（旧会話の 20:33Z の読み戻しでは PR #117 は OPEN、Issue #105 は OPEN だった。その後の状態は確かめていない）。新しい会話の保存 file の特定。新しい会話が入力を受け付ける事（入力していない）。
- 変更した file: この引継ぎ文書だけ。製品・試験のコード、他の worktree、他の枠は変えていない。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-202507-56f626（#105）。

## 2026-12-31 保守補助 bb-puv88y（#137 eneznzta の /new。最新の状態）

この節が最新である。上の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-puv88y（from sam-http）。#137 eneznzta の実終了（bb-z0vgrr、05:42:29）について、既存の cmux 枠を新しい会話にする。実停止・全返信・会話保存・入力空・子の稼働なしを照合し、全て揃った時だけ同じ surface へ /new と Enter を各 1 回（強制なし）。repo/test-137、.scratch/t137-join、.scratch/t137-t3-run.log、handoff-137-stop-note.md はそのまま保全。git 操作・push・他枠への操作・新規起動はしない。受領は Board へ返信した。
- 発行前の照合（2026-12-30T20:49:04Z〜20:49:56Z）: JAI TUI は PID 3804（起動 12/30 22:49:24、ttys010）、peer は PID 3862（起動 12/30 22:49:26）、surface の UUID は A9A57C00-05AC-40A9-A7D2-C58FB392059D（surface:1000060021、一致 1 行）。会話保存 20261230-195159-f5a320.json は 363 turn・サイズ 5536038・active=False・uncertain=False・pending 空・undelivered 無し。直接受けた instruction は bb-16906v・bb-76rn06・bb-885rxp・bb-z0vgrr の 4 件で未返信は無い。最後の turn は 20:42:29Z の assistant。backgroundJobs は 1 件（1798660708600-3804-435）で、status の file の内容は 0、記録の pid 64548 は生きていない。画面の入力欄は空、応答中の表示は無く、下端には「背景ジョブの終了・成功は未確認」の表示が在った。CPU 時間は 3:54.25 のまま、会話保存の mtime も不変。子は messenger の MCP（PID 3805、孫 3860）だけ、tty の process は 3804・73840・73841 だけ。t137・test-137 を名前に含む process は 0 件。
- 実施: 20:49:56Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。--force なし。他の入力は無い。新規起動・他枠への操作は無い。
- 発行後の確認（20:50:03Z）: 画面の下端は「新しい会話」で入力欄は空。JAI と peer の起動時刻、surface の UUID・tty は発行前と同じ。子は PID 3805 だけ。CPU 時間は 3:54.27。list_peers（同じ cwd の範囲）に eneznzta は PID 3862、名前 SB-137-target-key-test で出ている。
- 旧会話の保全: turn 列の sha256（d31d1160…）、turn 数 363、サイズ 5536038 は発行の前後で同じで、file の updatedAt だけが 20:49:57Z に変わった。
- 成果の保全: repo/test-137（test/137-target-key、head 0e9754d5628fc0cf76234a755fd42a3d96f38c8e、remote の branch も同じ、作業 tree 変更無し・stash 0）、.scratch/t137-join（detached HEAD 65048354eeb4d607994ed867ff9e4378a3eee000、変更 3 file と未追跡 1 file、diff と未追跡の hash）、.scratch/t137-t3-run.log（35a51d8b…、1757 byte）、作業ディレクトリ直下の handoff-137-stop-note.md（903ab0cc…、3658 byte）は、内容・サイズ・mtime とも発行の前後で同じ。#137 の成果への git は読取りだけ（--no-optional-locks の rev-parse・status・diff・ls-files・stash list・ls-remote）で、commit・push はしていない。
- 持ち越しの注意: #137 の旧会話の最後の報告では、T3 は 1 件成功・2 件失敗（Red）で、失敗は末尾 / 付きの URL での利用が not_registered になる 2 か所。枝 test/137-target-key 単体では compile できず、端からの登録 → 利用の通しと T4/E4 は未実施と書かれていた。
- 未検証: PR140 の現状（head が 0e9754d である事は remote の branch の値で見ただけで、PR の画面は確かめていない）。.scratch/t137-join の target 配下の変化。新しい会話の保存 file の特定。新しい会話が入力を受け付ける事（入力していない）。
- 変更した file: この引継ぎ文書だけ。製品・試験のコード、他の worktree、他の枠は変えていない。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-195159-f5a320（#137）。

## 2026-12-31 保守補助 bb-ru1s66（#106 7pjvtqdl の /new。最新の状態）

この節が最新である。上の bb-puv88y の節は、これより前の別の単一作業の記録である。

- 指示: Board の指示 bb-ru1s66（from sam-http）。#106 7pjvtqdl の作業終了報告（bb-hqwhzq）と、PR120 の統合・#106 の Close を受けて、既存の同じ cmux 枠を新しい会話にする。実終端・全返信・会話保存・空入力・子の稼働なしを照合し、全て揃った時だけ /new と Enter を各 1 回。repo/spec-106・旧 branch・引継ぎ控えは保全し、削除・push・他枠の変更はしない。受領は Board へ返信した。
- 発行を見送った時点（2026-12-30T20:54:18Z〜20:54:41Z）: 画面に「応答中」の表示が在り、会話保存の mtime が進んでいたので発行しなかった。
- 発行前の照合（20:55:06Z〜20:56:46Z）: JAI TUI は PID 29171（起動 12/31 01:03:35、ttys011）、peer は PID 29229（起動 12/31 01:03:36、29171 → 29172 → 29227 → 29229）、surface の UUID は A4F5B3BB-00CF-4CD0-8268-02B2A154EB8B（surface:1000060032、一致 1 行）。会話保存 20261230-204237-520f86.json は 54 turn・サイズ 363026・active=False・uncertain=False・pending 空・backgroundJobs 0 件・undelivered 無し。直接受けた instruction は bb-hqwhzq の 1 件で未返信は無い。最後の turn は 20:54:08Z の assistant。.jai-command-runs の PID 29171 の跡は 14 件で、status の無い物・pid が生きている物は 0 件。画面の入力欄は空、応答中の表示は無く、45 秒の観測で画面は同じ。下端には「作業は終わっていない。条件を満たす成果は確認できていない（新し…」の表示が在った（続きは画面の幅で切れていて読めていない）。CPU 時間は 2:50.42 のまま、会話保存の mtime も不変。子は messenger の MCP の系列（29172 → 29227 → 29229）だけ、tty の process は 28586・28587・29171 だけ。spec-106 を名前に含む process は 0 件。
- 実施: 20:56:46Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。--force なし。他の入力は無い。新規起動・他枠への操作は無い。
- 発行後の確認（20:56:53Z）: 画面の下端は「新しい会話」で入力欄は空。JAI と peer の起動時刻、surface の UUID・tty は発行前と同じ。子は PID 29172 だけ。CPU 時間は 2:50.43。
- 旧会話の保全: turn 列の sha256（6b5b19cd…）、turn 数 54、サイズ 363026 は発行の前後で同じで、file の updatedAt だけが 20:56:47Z に変わった。
- 成果の保全: repo/spec-106（docs/106-npm-use-spec、head 4aafdaf35e9947db2b88f24bc06e7b15a6401c21、local の branch・追跡の ref・remote の branch も同じ、作業 tree 変更無し・stash 0）、repo/spec-106/docs/handoff-106-npm-use-spec.md（fe3ef01b…、39226 byte）、.scratch/sb106_handoff_append.md（b1842169…、5434 byte）、.scratch/sb106_handoff_append2.md（be31828c…、2954 byte）、.tmp-108/docs_handoff-106-npm-use-spec.md（3aa9f590…、4875 byte）は、内容・サイズ・mtime とも発行の前後で同じ。#106 の成果への git は読取りだけ（--no-optional-locks の rev-parse・status・stash list・ls-remote）で、commit・push・削除はしていない。
- 持ち越しの注意: #106 の旧会話の最後の報告では、引継ぎの 20:53Z 節（commit 4aafdaf）は branch docs/106-npm-use-spec にだけ在り base integration/80-12-3-npm-use には入っておらず、base へ入れるかは Board に指示を求めている、と書かれていた。PR の head 242ce85 と branch の head 4aafdaf は別である。
- 未検証: PR120 の MERGED と Issue #106 の CLOSED（#106 の旧会話の 20:53:56Z の出力で見ただけで、この作業では確かめていない）。下端の表示の全文と、それが指す内容。新しい会話の保存 file の特定。新しい会話が入力を受け付ける事（入力していない）。
- 変更した file: この引継ぎ文書だけ。製品・試験のコード、他の worktree、他の枠は変えていない。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-204237-520f86（#106）。

## 2026-12-31 保守補助 bb-gvp0lr（#47 czg5ibam の /new。未発行・Board の判断待ち。最新の状態）

この節が最新である。上の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-gvp0lr（from sam-http）。#47 czg5ibam の最終報告 bb-4d5f1c（05:57:48）の後の実終端・会話保存・全返信・空入力・子稼働なしを照合し、揃った場合だけ同じ cmux surface へ /new と Enter を各 1 回。PR135 の最終 17c83707、旧 #45 の作業を含む全 worktree・branch、未追跡の credential_manager.rs と scratch は保全。git 操作・push・削除・新規起動・他枠の変更はしない。受領は Board へ返信した。
- 結果: /new と Enter は発行していない。2026-12-30T21:01:34Z の前提確認は NG（command に impl-47 または cand-47 を含む process が 24 件）。
- 揃っていた物（21:01:34Z〜21:01:52Z）: JAI TUI は PID 2700（起動 12/30 22:36:14、ttys009）、peer は PID 2758（起動 12/30 22:36:15）、surface は D1B4FFF0-BD39-4C58-9611-3CC384CECFBC（surface:1000060020、一致 1 行）。会話保存 20261230-202900-f16670.json は 184 turn・サイズ 1945274・active=False・uncertain=False・pending 空・undelivered 無し。直接受けた instruction は bb-4d5f1c・bb-z6tojx で未返信は無い。最後の turn は 20:58:09Z の assistant。backgroundJobs は 1 件（1798664087971-2700-435）で status の file の内容は 0、記録の pid は生きていない。.jai-command-runs の PID 2700 の分 13 件のうち status の file が無い物が 2 件（1798647429645-2700-99 の pid 51869、1798647676590-2700-102 の pid 62974）在るが、その pid と process group に生きている process は無かった。入力欄は空、応答中の表示は無く、下端に「背景ジョブの終了・成功は未確認」の表示が在った。CPU 時間 4:48.56 と会話保存の mtime は不変。JAI 2700 の子孫は messenger の MCP（2701 → 2756 → 2758）だけ。
- 揃っていない物（21:02:12Z〜21:02:55Z）: 24 件は 12 組（親が PID 1 の `node …/wrapper/run.js probe-bad-reg {}` と、その子の `node …/tools/reg-cli/main.js probe-bad-reg`）。repo/impl-47/target/tmp/v12-state-t30-timeout 配下が 9 組（起動 12/31 02:47〜03:38 JST）、repo/cand-47-50/target/tmp/v12-state-t30-timeout 配下が 3 組（起動 03:53〜04:02 JST）。どの jai-tui の子孫でもない。15 秒間 CPU 時間は不変で全て S。調べた 2 件（12498・14887）に待受 port は無く、cwd は各 target/tmp/v12-state-t30-timeout。どの会話が起動したかは確かめていない。
- 保全（発行前の 1 回だけ実測）: repo/impl-47 は feat/47-registration-with-96、head 17c83707ab5e3d2e42b7c7efa9ec36d6ec40a330、remote の branch も同じ、未追跡は packages/superbash/tests/credential_manager.rs（5eb5b1d5…、37810 byte）だけ。repo/cand-47-50 は fix/47-begin-state-on-join head f8799ec4（変更 3 file と未追跡 4 file）。repo/impl-45 は 7310f642、repo/cand-45-cref は e067dc6d でどちらも変更無し。git の worktree は 49 件を数えた。旧会話の turn 列の sha256（d911d4ed…）は 2 回の実測で同じ。
- 未実施・未検証: 保全の 2 回目の比較（command の末尾が sh の構文エラーで実行されなかった。`<( )` を sh で使ったため）。孤児 24 件を起動した会話の特定。PR135 の画面。
- 行っていない事: /new・Enter の発行、process の停止、git の書込み・push・削除（この引継ぎ文書の commit と push を除く）、新規起動、他枠への操作。
- 阻害要因: 孤児 24 件を「子稼働なし」の「子」に含めるかが指示から読み取れない。Board へ (1) 含めずに発行してよいか、(2) 含めるなら停止は誰が行うか、を照会した。
- 再開の手順: check_messages で Board の返答を読む。発行する指示なら、前提確認（上の「揃っていた物」の各項目と、Board が決めた孤児の扱い）をやり直し、全て揃った時だけ surface D1B4FFF0-… へ `cmux send -- '/new'` と `cmux send-key enter` を各 1 回。前後で保全の比較を行う（diff は file へ書き出して比べ、`<( )` は使わない）。旧会話へ戻す時は jai-tui --resume 20261230-202900-f16670（#47）。

## 2026-12-31 保守補助 bb-j6w175（#47 の孤児 12 組の後片付けと /new。未実施・Board の判断待ち。最新の状態）

この節が最新である。上の bb-gvp0lr の節の続きで、bb-gvp0lr の照会への Board の返答が bb-j6w175 である。

- 指示: Board の指示 bb-j6w175（from sam-http）。#47 の合成 fixture `target/tmp/v12-state-t30-timeout` 配下、command が `node wrapper/run.js probe-bad-reg` と `tools/reg-cli/main.js probe-bad-reg` に一致、孤児（親 PID 1 またはその子）、起動時刻が旧試験、全 session・本番処理の子孫でない、15 秒 CPU 不変、socket・書込み・稼働なし、と個々に再照合できた 12 組だけを対象に、PID と起動時刻を再確認して通常の SIGTERM だけ（force・KILL なし）、停止確認。条件が 1 つでも不一致なら触らず報告。その後 #47 の実終端・worktree と旧会話の保全・全返信を再確認し、同じ surface へ /new と Enter を各 1 回。新規起動禁止。15 分以内。受領は Board へ返信した。
- 結果: SIGTERM は 1 件も送っていない。/new と Enter も発行していない。理由は「15 秒 CPU 不変」の不一致。
- CPU 時間の実測（2026-12-30T21:05:23Z〜21:06:43Z）: 15 秒の比較を 3 回。1 回目（21:05:23Z〜41Z）は変化あり（どの PID かは記録していない）。2 回目（21:06:12Z〜）は 24 件とも不変。3 回目（続く 15 秒）は 12498 が 0:00.82→0:00.83、44777 が 0:00.63→0:00.64。21:02:40Z と 21:05:41Z の値を比べると、子の側（reg-cli/main.js）の 14887・29182・32561・45428・49659・63500・72020・82124・96105 が 0.01〜0.02 秒増えていた。wrapper の側 12 件は全ての実測で不変。増加の原因は確かめていない。
- 一致した条件（24 件とも）: command の一致、所在は repo/impl-47（9 組）と repo/cand-47-50（3 組）、PID と起動時刻は 21:02:12Z の実測と同じ（12/31 02:47:15〜04:02:52 JST）、wrapper の親は PID 1、子の親はその wrapper、process group は各組の 2 件だけ、jai-tui の子孫ではない、状態は S、network の socket 0 件、書込みで開いた通常 file 無し、fixture の dir に 60 分以内に変わった file 無し。fd 0・1・2 は pipe で、12468 と 12498 について調べた範囲では同じ pipe を持つ他の process は無かった（残り 11 組は未確認）。
- 対象の PID（wrapper=子）: 12468=12498、14688=14887、29110=29182、32422=32561、44684=44777、45402=45428、49518=49659、63378=63500、71879=72020、82046=82124、84363=84489、96029=96105。
- 別件の事実: 同じ形の孤児が .scratch/t82-synth 配下に 30 件（15 組、起動 02:35〜04:06 JST）在る。指示の対象ではないので触っていない。
- 訂正: 再照合の出力の anc=ANCESTOR_NG は、path の superbash が bash に一致した照合式の誤り。実際の親は各組の wrapper。
- 作った物: 測定値の控え .scratch/bbj6w175/（c1.txt・c2.txt・c3.txt・pipes.txt）。作業ディレクトリ直下の .scratch で、どの repo の追跡対象でもない。
- 行っていない事: SIGTERM・KILL、/new・Enter の発行、新規起動、他枠への操作、git の書込み・push・削除（この引継ぎ文書の commit と push を除く）。
- 未実施・未検証: #47 の実終端・保全・全返信の再確認（発行の直前に行う物なので、まだ行っていない）。bb-gvp0lr の節に書いた保全の 2 回目の比較。孤児を起動した会話の特定。
- 阻害要因: 子の側の 0.01 秒程度の増加を「CPU 不変」の範囲として扱ってよいかを Board へ照会した。15 分の期限（指示は 21:04:23Z）は、この照会の返答待ちで越える見込み。
- 再開の手順: check_messages で Board の返答を読む。SIGTERM を送る指示なら、上の PID 表の各組について、起動時刻・command・親・process group を直前に再確認し、`kill -TERM` を PID 指定で送り（process group 指定や pkill は使わない）、ps で停止を確かめる。その後 bb-gvp0lr の節の「揃っていた物」を再確認し、全て揃った時だけ surface D1B4FFF0-BD39-4C58-9611-3CC384CECFBC へ `cmux send -- '/new'` と `cmux send-key enter` を各 1 回。保全の比較は file へ書き出して cmp で比べる。

## 2026-12-31 保守補助 bb-2klg8i（#47 の孤児 12 組の SIGTERM と /new。完了。最新の状態）

この節が最新である。上の bb-gvp0lr・bb-j6w175 の節（未発行・判断待ち）は古い状態で、この節で完了した。

- 指示: Board の指示 bb-2klg8i（from sam-http）。CPU の完全な不変は必要条件から外す。S 状態、旧試験専用 cwd、PID・起動時刻の一致、親 PID 1、他 session の子孫でない、network socket 無し、write open 無し、fixture 更新 60 分無しを満たす同一の wrapper・子の組に限り通常 SIGTERM。直前再確認し異なる物は触らない。force・KILL なし。停止確認後 #47 の同一枠へ /new を 1 回。t82 の孤児 30 件は操作しない。受領は Board へ返信した。
- 孤児 12 組（2026-12-30T21:08:54Z〜57Z）: 組ごとの直前再確認が 12 組とも一致し、24 件へ PID 指定の `kill -TERM` を送った（終了コードは 24 件とも 0、触らなかった組は 0）。2 秒後の確認で、同じ PID・起動時刻の process は 24 件とも無かった。impl-47・cand-47 を名前に含む process は 0 件。KILL・pkill・process group 指定は使っていない。t82 の孤児は前後とも同じ 30 件で、操作していない。対象の PID は上の bb-j6w175 の節の表と同じ。記録は .scratch/bbj6w175/term.log。
- /new の発行前の照合（21:10:02Z〜21:10:10Z）: JAI TUI は PID 2700（起動 12/30 22:36:14、ttys009）、peer は PID 2758（起動 12/30 22:36:15）、surface は D1B4FFF0-BD39-4C58-9611-3CC384CECFBC（surface:1000060020、一致 1 行）。会話保存 20261230-202900-f16670.json は 184 turn・サイズ 1945274・active=False・uncertain=False・pending 空・undelivered 無し。直接受けた instruction は bb-4d5f1c・bb-z6tojx で未返信は無い。最後の turn は 20:58:09Z の assistant。backgroundJobs 1 件は status の file が在り、記録の pid は生きていない。入力欄は空、応答中の表示は無く、下端に「背景ジョブの終了・成功は未確認」の表示が在った。CPU 時間 4:48.57 と保存の mtime は 6 秒間不変。子は messenger の MCP（2701→2756→2758）だけ。
- 実施: 21:10:10Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。--force なし。他の入力、新規起動、他枠への操作は無い。
- 発行後の確認（21:10:17Z）: 画面の下端は「新しい会話」で入力欄は空。JAI と peer の起動時刻、surface の UUID・tty は発行前と同じ。list_peers に czg5ibam は PID 2758 で出ている。
- 旧会話の保全: turn 列の sha256（d911d4ed…）、turn 数 184、サイズ 1945274 は前後で同じ。file の updatedAt だけが 21:10:11Z に変わった。
- 成果の保全（前後の控え snap1.txt・snap2.txt を cmp で比較して同一）: repo/impl-47（feat/47-registration-with-96、head 17c83707ab5e3d2e42b7c7efa9ec36d6ec40a330、remote の branch も同じ、未追跡 packages/superbash/tests/credential_manager.rs 37810 byte）、repo/cand-47-50（fix/47-begin-state-on-join、head f8799ec46de4a87b2451980fcfbe7e77862fe59e、変更 3 file と未追跡 4 file）、repo/impl-45（head 0a0a1515）、repo/cand-45-cref（head e067dc6d）、worktree 51 件と local branch の一覧。git は読取りだけ（--no-optional-locks）。
- 未検証: 24 件の終了の仕方（居なくなった事を見ただけ）。fd 0・1・2 の pipe の相手（調べたのは 1 組だけ）。新しい会話の保存 file の特定。新しい会話が入力を受け付ける事（入力していない）。
- 残っている物: .scratch/t82-synth 配下の同じ形の孤児 30 件（15 組）。指示の対象外で、触っていない。
- 作った物: 測定の控え .scratch/bbj6w175/（c1〜c3.txt、pipes.txt、chk.py、term.log、new.log、snap1.txt、snap2.txt）。どの repo の追跡対象でもない。
- 変更した file: この引継ぎ文書だけ。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-202900-f16670（#47）。

## 2026-12-31 保守補助 bb-a9joeu（#50 a11c6iq4 の /new。完了。最新の状態）

この節が最新である。上の bb-2klg8i の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-a9joeu（from sam-http）。#50 a11c6iq4 について、bb-vdwgeq（05:59:50）の終了返信後の実停止・全返信・会話保存・空入力・子稼働なしを照合し、揃った時だけ同じ cmux surface へ /new と Enter を各 1 回。repo/impl-50（local docs-only 8b10c13 と未 commit の handoff）、.scratch/t50-on-8005（d8f2659）、.scratch/t50-join-a2ea（4cdb5a1、未 commit の mount 8 行・logs）、patch.py を保全。git 操作・push・削除・新規起動・force なし。孤児 fixture が在っても停止せず対象を報告し、実際のセッションと無関係な事を確認する。受領は Board へ返信した。
- 発行前の照合（2026-12-30T21:12:07Z〜21:13:17Z）: JAI TUI は PID 95929（起動 12/31 03:29:39、ttys006）、peer は PID 95988（起動 12/31 03:29:39）、surface は 063E1EF8-2403-4166-88D5-4D9B69AF8E9A（surface:1000060002、一致 1 行）。会話保存 20261230-204651-e405e2.json は 68 turn・サイズ 738547・active=False・uncertain=False・pending 空・undelivered 無し。直接受けた instruction は bb-32q6ok・bb-vdwgeq・bb-wyzrkz で未返信は無い。最後の turn は 20:59:50Z の assistant。backgroundJobs は 0 件。入力欄は空、応答中の表示は無く、下端は「完了」。CPU 時間 1:41.84 と保存の mtime は不変（15 秒間と直前の 6 秒間）。子は messenger の MCP の鎖（95930→95986→95988）だけで、peer の子は無い。tty の process は 74295・74390・95929 だけ。t50・impl-50 を名前に含む process は 0 件。
- 実施: 21:13:17Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。--force なし。他の入力、新規起動、他枠への操作は無い。
- 発行後の確認（21:13:24Z）: 画面の下端は「新しい会話」で入力欄は空。JAI と peer の起動時刻、surface の UUID・tty は発行前と同じ。list_peers に a11c6iq4 は PID 95988 で出ている。
- 旧会話の保全: turn 列の sha256（e5110351…）、turn 数 68、サイズ 738547 は前後で同じ。file の updatedAt だけが 21:13:18Z に変わった。
- 成果の保全（前後の控え snap1.txt・snap2.txt を比較）: repo/impl-50（feat/50-registration-events、head 8b10c1308c5970150e7ffc9199643e5dcae23439、upstream と remote の branch は e53cfa5985dbe827afe9ce6396a68b2c0035bd0d、未 commit は docs/handoff-50-registration-events.md の 105 行追加だけ、stash 0）、.scratch/t50-on-8005（detached d8f2659d8d45ffa59d26db942ad30223e2fb067d、変更無し）、.scratch/t50-join-a2ea（detached 4cdb5a1252c5262ded696637fb93c38d51bdce36、未 commit は packages/superbash/src/mcp/server.rs の 8 行追加だけ）、.scratch/t50-on-8005-logs（2 file）、.scratch/t50-join-a2ea-logs（3 file）、.scratch/t50-shared-events/patch.py（bfecbb65…、1009 byte）は、内容の hash・サイズ・mtime とも前後で同じ。
- 前後で違った 1 行: local branch 一覧の hash（57a96991…→1a125cc1…）。その時間帯に更新された ref は candidate/96-target-key-normalize の 1 本だけ（21:13:24Z の commit「docs(#96): 引継ぎ 第 11 版」、44a05055→1e00091f）で、この作業の操作ではない。#50 の旧 branch feat/50-registration-events（8b10c13）と join/50-47-registration-events（fa6ce89a）は残っている。worktree は前後とも 52 件。#50 の成果への git は読取りだけ（--no-optional-locks）。
- 孤児 fixture（停止していない）: target/tmp 配下で動いている物は .scratch/t82-synth の v12-state-t30-timeout の 30 件（15 組。親 PID 1 が 15 件、その子が 15 件。起動 12/31 02:35:46〜04:06:39）だけで、t50・impl-50・cand-50 配下には 0 件。#50 の JAI の鎖（95929・95930・95986・95988）の子孫に含まれる物は 0 件。発行の前後で同じ 30 件の PID。一覧は .scratch/bba9joeu/orph1.txt。
- 未検証: 30 件を起動した session の特定（#50 の鎖の子孫でない事と所在を見ただけ）。新しい会話の保存 file の特定。新しい会話が入力を受け付ける事（入力していない）。
- 作った物: 測定の控え .scratch/bba9joeu/（new.log、snap1.txt、snap2.txt、s1.txt、s2.txt、orph1.txt、orph_pids.txt、orph_pids2.txt）。どの repo の追跡対象でもない。
- 変更した file: この引継ぎ文書だけ。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-204651-e405e2（#50）。

## 2026-12-31 保守補助 bb-e9w50z（#109 eneznzta の /new。完了。最新の状態）

この節が最新である。上の bb-a9joeu の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-e9w50z（from sam-http）。#109 eneznzta について、bb-o0v7hn（06:02:12）の最終終了返信と PR136 の統合・Close 済みを踏まえ、既存の同じ cmux 枠を新しい会話にするだけ。実停止・全返信・保存・空入力・子稼働なしを照合後、同じ surface へ /new と Enter を各 1 回。repo/test-109（head 3382b968）、.scratch/109-bb8rpgnc と仮修正 6/6・対照 2/6 の証跡、既存 branch を保全。git 操作・push・削除・force・他枠・新規起動なし。受領は Board へ返信した。
- 発行前の照合（2026-12-30T21:15:38Z〜21:16:46Z）: JAI TUI は PID 3804（起動 12/30 22:49:24、ttys010）、peer は PID 3862（起動 12/30 22:49:26）、surface は A9A57C00-05AC-40A9-A7D2-C58FB392059D（surface:1000060021、一致 1 行）。会話保存 20261230-204957-ed68b1.json は 70 turn・サイズ 561215・active=False・uncertain=False・pending 空・undelivered 無し。直接受けた instruction は bb-8rpgnc・bb-o0v7hn で未返信は無い。最後の turn は 21:02:39Z の assistant。backgroundJobs は 0 件。入力欄は空、応答中の表示は無い。下端には「作業は終わっていない。条件を満たす成果は確認できていない（新しい…」の表示が在った。CPU 時間 4:03.89 と保存の mtime は不変（15 秒間と直前の 6 秒間）。子は messenger の MCP の鎖（3805→3860→3862）だけで、peer の子は無い。tty の process は 3804・73840・73841 だけ。test-109・109-bb8rpgnc・t109 を名前に含む process は 0 件。
- 実施: 21:16:46Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。--force なし。他の入力、新規起動、他枠への操作は無い。
- 発行後の確認（21:16:53Z）: 画面の下端は「新しい会話」で入力欄は空。JAI と peer の起動時刻、surface の UUID・tty は発行前と同じ。list_peers に eneznzta は PID 3862、名前 SB-109-github-use-test で出ている。
- 旧会話の保全: turn 列の sha256（c9267570…）、turn 数 70、サイズ 561215 は前後で同じ。file の updatedAt だけが 21:16:47Z に変わった。
- 成果の保全（前後の控え snap1.txt・snap2.txt の 13 行が同一）: repo/test-109（test/109-github-use、head 3382b968121a5d05b57289e171ce734dc0f3b26d、upstream と remote の branch も同じ、作業 tree 変更無し・未追跡無し・stash 0）、local の branch refs/heads/test/109-github-use、worktree 52 件、.scratch/109-bb8rpgnc（target と node_modules を除く 784 file。内容の hash 96adfb6a…、名前・サイズ・mtime の hash f7adf6f7…）。git は読取りだけ（--no-optional-locks）。
- 証跡の file の合否の行: gu25-v3b.log は tests 6・pass 6・fail 0。gu25-ctl.log、gu25-v3.log、gu25.log は tests 6・pass 2・fail 4。仮修正・対照との対応は file 名と数から見ただけで、経緯は確かめていない。combo・combo-ctl・combo-v3 は git の作業 tree ではない写しである。
- target/tmp 配下で動いている物: .scratch/t82-synth の 30 件だけ（前後で同じ件数）。操作していない。
- 未検証: PR136 の統合・Close の現状（remote の branch の値を見ただけ）。.scratch の他の 109 関連（109-bbma9jiz-* など）の前後比較。新しい会話の保存 file の特定。新しい会話が入力を受け付ける事（入力していない）。
- 作った物: 測定の控え .scratch/bbe9w50z/（new.log、snap1.txt、snap2.txt）。どの repo の追跡対象でもない。
- 変更した file: この引継ぎ文書だけ。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-204957-ed68b1（#109）。

## 2026-12-31 保守補助 bb-16jhpy（#45 7pjvtqdl の /new。完了。最新の状態）

この節が最新である。上の bb-e9w50z の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-16jhpy（from sam-http）。#45 7pjvtqdl について、最終停止 bb-4y4tva（06:05:49）と PR129 merge・#45 Close 後の既存の同じ cmux 枠を新しい会話にする。実終端・会話保存・全返信・空入力・子稼働なしを照合し、同じ surface へ /new と Enter を各 1 回（force なし）。repo/impl-45（postmerge docs head 0a0a151）、candidate e067dc6、.scratch/t45・その他の証跡を保全。git 操作・push・削除・新規起動・他枠変更なし。受領は Board へ返信した。
- 発行前の照合（2026-12-30T21:19:03Z〜21:20:10Z）: JAI TUI は PID 29171（起動 12/31 01:03:35、ttys011）、peer は PID 29229（起動 12/31 01:03:36）、surface は A4F5B3BB-00CF-4CD0-8268-02B2A154EB8B（surface:1000060032、一致 1 行）。会話保存 20261230-205647-8d17b3.json は 58 turn・サイズ 410641・active=False・uncertain=False・pending 空・undelivered 無し。直接受けた instruction は bb-tc2d0c・bb-4y4tva で未返信は無い。最後の turn は 21:05:48Z の assistant。backgroundJobs は 0 件。入力欄は空、応答中の表示は無く、下端の表示は「完了」。CPU 時間（2:55.35〜2:55.36）と保存の mtime は不変（15 秒間と直前の 6 秒間）。子は messenger の MCP の鎖（29172→29227→29229）だけで、peer の子は無い。tty の process は 28586・28587・29171 だけ。impl-45・t45・cand-45 を名前に含む process は 0 件。
- 実施: 21:20:10Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。--force なし。他の入力、新規起動、他枠への操作は無い。
- 発行後の確認（21:20:17Z）: 画面の下端は「新しい会話」で入力欄は空。JAI と peer の起動時刻、surface の UUID・tty は発行前と同じ。list_peers に 7pjvtqdl は PID 29229、名前 SB-45-gitea-registration で出ている。
- 旧会話の保全: turn 列の sha256（c9fd74af…）、turn 数 58、サイズ 410641 は前後で同じ。file の updatedAt だけが 21:20:11Z に変わった。
- 成果の保全（前後の控え snap1.txt・snap2.txt の 7 行が同一）: repo/impl-45（feat/45-gitea-registration、head 0a0a1515553dc36f6fc050dd8aea048f28f78704、upstream と remote の branch も同じ、作業 tree 変更無し・未追跡無し・stash 0）、repo/cand-45-cref（candidate/45-credential-ref、head e067dc6de7498ce1bab22a3c660872dc78c7bc7e、remote の branch も同じ、作業 tree 変更無し、upstream の設定は無い）、local の branch 2 本、worktree 52 件、.scratch/45（6 file。内容の hash 8b006843…、名前・サイズ・mtime の hash 9ddb2723…）、作業ディレクトリ直下の .issue-45-body.before.md（e8c381c4…、2311 byte）。git は読取りだけ（--no-optional-locks）。
- 指示との差: 指示の .scratch/t45 は存在しない。在るのは .scratch/45 で、これを保全の対象として比較した。
- 残っている一時物: /tmp/sb45-* が 12 件（a.txt、b.txt、base-manifest.json、before.md、body-now.md、cand-manifest.json、now-head.md、pylib、schema-old.json、schema96.json、val.py、venv）。#45 の旧会話の最後の報告は一時物の片付けを未確認としていた。.scratch の pylib-sb45・venv-sb45・sb45-validate.py は名前の一覧に出ていない。どれも触っていない。
- target/tmp 配下で動いている物: .scratch/t82-synth の 30 件だけ。操作していない。
- 未検証: PR129 の merge と #45 の Close の現状（remote の branch の値を見ただけ）。/tmp/sb45-* の中身と前後比較（名前の一覧だけ）。新しい会話の保存 file の特定。新しい会話が入力を受け付ける事（入力していない）。
- 作った物: 測定の控え .scratch/bb16jhpy/（new.log、snap1.txt、snap2.txt）。どの repo の追跡対象でもない。
- 変更した file: この引継ぎ文書だけ。
- 残作業: 無い。/tmp/sb45-* の片付けは指示に無いので行っていない（Board へ報告済み）。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-205647-8d17b3（#45）。

## 2026-12-31 保守補助 bb-cbgojn（#137 と PR140 の公式紐付けの確認。変更なしで完了。最新の状態）

この節が最新である。上の bb-16jhpy の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-cbgojn（from sam-http）。PR140 の head・base・READY/MERGEABLE・Closes #137 を読取りで確認し、Issue #137 の closedByPullRequestsReferences と PR140 の closingIssuesReferences を userLinkedOnly で両側確認する。空の場合だけ addCloseIssueReferences を 1 回行い読み戻す。linkedBranches は確認だけ。試験成果・branch・worktree・commit・push は触らず、merge・Close しない。受領は Board へ返信した。
- 確認できた事実（2026-12-30T21:21:54Z〜21:21:56Z、agent-hand/superbash、GraphQL の読取り 1 回）: PR140 は state OPEN、isDraft false、mergeable MERGEABLE、mergeStateStatus CLEAN、head は test/137-target-key の 0e9754d5628fc0cf76234a755fd42a3d96f38c8e、base は integration/80-06-credential-manager、本文に「Closes #137」の行が在る。PR140 の closingIssuesReferences(userLinkedOnly:true) は 1 件（#137）。Issue #137 の closedByPullRequestsReferences(userLinkedOnly:true, includeClosedPrs:true) は 1 件（PR140）。userLinkedOnly なしでも両側 1 件。Issue #137 は state OPEN、linkedBranches は 0 件。
- 実施: 両側とも空ではないので addCloseIssueReferences は実行していない（mutation は 0 回）。linkedBranches は変更していない。merge・Close、試験成果・branch・worktree への操作、他枠への操作、新規起動は無い。
- 未検証: 既に在る紐付けを誰がいつ付けたか。CI の check の個別の結果（mergeStateStatus の値を見ただけ）。
- 作った物: 読取りの控え .scratch/bbcbgojn/（before.json、before.err）。どの repo の追跡対象でもない。
- 変更した file: この引継ぎ文書だけ。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。

## 2026-12-31 保守補助 bb-psrveq（#96 59tl31rx の /new。完了。最新の状態）

この節が最新である。上の bb-cbgojn の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-psrveq（from sam-http）。#96 59tl31rx について、bb-ieqpc5 の最終報告（06:17:22）後の実終端・全返信・会話保存・入力空・子稼働なしを照合し、揃った時だけ同じ cmux surface へ /new と Enter を各 1 回。repo/impl-96・cand-96-schema・cand-96-target-key・candidate の各枝と未 commit・scratch を保全（候補 remote 1e00091f を含む）。git 操作・push・削除・新規起動・force なし。受領は Board へ返信した。
- 発行前の照合（2026-12-30T21:25:04Z〜21:25:19Z）: JAI TUI は PID 2846（起動 12/30 22:38:41、ttys022）、peer は PID 2908（起動 12/30 22:38:42）、surface は 3FB8DBC5-C3D2-4F22-A706-D7266B4AD6CF（surface:1000060024、一致 1 行）。会話保存 20261230-203930-888226.json は 292 turn・サイズ 3111224・active=False・uncertain=False・pending 空・undelivered 無し。直接受けた instruction 7 件（bb-e60ljl、bb-ieqpc5、bb-rnjwda、bb-td154b、bb-tjrbvc、bb-tz93u3、bb-vki3x5）に未返信は無い。最後の turn は 21:18:06Z の assistant。入力欄は空、応答中の表示は無い。CPU 時間（8:29.07）と保存の mtime は 15 秒間不変。子は messenger の MCP の鎖（2847→2905→2908）だけで、peer の子は無い。tty の process は 2846・44580・44581 だけ。impl-96・cand-96・t96-key・on-96 を名前に含む process は 0 件。
- 背景ジョブ: 発行前の画面の下端は「背景ジョブの終了・成功は未確認」だった。保存に記録された背景ジョブ 3 件（1798663336809-2846-459、1798663420082-2846-462、1798663810363-2846-475）は status file がすべて終了コード 0 で、生存 PID は 0 件だった。
- 実施: 21:25:19Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。--force なし。他の入力、新規起動、他枠への操作は無い。
- 発行後の確認（21:25:26Z）: 画面の下端は「新しい会話」で入力欄は空（empty_after=1）。JAI と peer の起動時刻、surface の UUID・tty は発行前と同じ。list_peers に 59tl31rx は PID 2908、名前 SB-96-credential-manager で出ている。
- 旧会話の保全: turn 列の sha256（1a72ee67…）、turn 数 292、サイズ 3111224 は前後で同じ。file の updatedAt だけが 21:25:20Z に変わった。
- 成果の保全（前後の控え snap1.txt・snap2.txt の 17 行が同一）: repo/impl-96（feat/96-credential-manager、head 0a170c1f2bb71b0354c7715d0dc18bd3e555a4b7、upstream も同じ、未追跡 packages/superbash/tests/credential_manager.rs の 1 件）、repo/impl-96-tb（candidate/96-no-credential-root-env、head 6dc6003d0bf74c35131ee5260115b51fedf775f6、同名の未追跡 1 件）、repo/cand-96-schema（head a25dc9022a105c74afc214384afb3dec49af8208）、repo/cand-96-schema-on-80-08（9edca31315fa64907d83c6f6859b0127f3285046）、repo/cand-96-schema-on-80-09（7c9399d8237d75fdde5211966c11848b78458459）、repo/cand-96-target-key（candidate/96-target-key-normalize、1257e7051810a75199eace838d04816eeb7027ae）、repo/cand-49-on-96（a9be3eb4aad2d243df8ac4f46bd8867f9aabc159）、.scratch/t96-key-join（detached c90b1931a64a61957d924248f69de35824477f85、24027 file、名前・サイズ・mtime の hash 577a62ed…）、96・candidate を名前に含む local と remote の branch の一覧、worktree 52 件、.scratch/cand-96-schema-evidence（32 file、内容の hash be973e9a…）、.scratch/preserve-96-20261231（7 file、内容の hash 0762219f…）、.scratch/t96-key-full-run.log と t96-key-t3-run.log、/tmp の 96 を含む名前 3 件（sb45-schema96.json、sb96-comments.txt、sb96-target）。stash はどの worktree も 0 件。git は読取りだけ（--no-optional-locks）。
- 指示との差: 1e00091f は local の object としては commit で在るが、remote の ref の値としては 0 件だった。remote の candidate/96-no-credential-root-env は e7f7c5d9479a70dd4a44f78149b02f3439a26c79、local の同名 branch は 6dc6003 で一致していない。どちらも前後で不変で、変更していない。
- 未検証: 1e00091f がどの ref から到達できるか。/tmp の 96 関連 3 件の中身（名前だけ比較）。t96-key-join の内容の hash（名前・サイズ・mtime だけ比較）。新しい会話の保存 file の特定。新しい会話が入力を受け付ける事（入力していない）。
- 作った物: 測定の控え .scratch/bbpsrveq/（new.log、snap1.txt、snap2.txt）。どの repo の追跡対象でもない。
- 変更した file: この引継ぎ文書だけ。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-203930-888226（#96）。

## 2026-12-31 保守補助 bb-jjx1r0（#144・#52・#108 の 3 枠の /new。完了。最新の状態）

この節が最新である。上の bb-psrveq の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-jjx1r0（from sam-http）。完了済みの既存 cmux 枠の再利用準備だけ。#144 czg5ibam（21:27:16Z 終了、local e343dc3 未 push を保全）、#52 a11c6iq4（21:27:04Z 終了、PR134 draft を保全）、#108 eneznzta（21:29:48Z 終了、PR127 head 6043a413 を保全）の各 1 枠を、終了・idle・作業域と証跡の保全を確認した後に既存の /new で各 1 度クリアし、同一 PID・peer・枠と新規の空セッションを確認した順に報告する。新規起動・tmux・kill・履歴/branch/未 push 成果の削除は禁止。59tl31rx（#145 作業中）と 7pjvtqdl（#111）には触れない。受領と枠ごとの報告 3 通は Board へ送信した。
- 手順: 照合と発行は .scratch/bbjjx1r0/slot.sh で枠ごとに行った。直前の照合が全部揃った時だけ cmux send で /new を 1 回、cmux send-key で enter を 1 回（--force なし）。条件は、surface と tty の一致 1 行、入力欄が空、応答中の表示無し、JAI の CPU 時間と会話保存の mtime が 15 秒間不変、子が messenger の MCP の鎖だけ、peer の子無し、tty の process が既知の 3 件だけ、作業域の名前を含む process 0 件、会話保存が active=False・uncertain=False・pending 空・未返信無し・undelivered 無しで turn 数と turn 列の sha256 が事前の値と同じ事。
- #144 czg5ibam（発行 2026-12-30T21:35:49Z、終了コードはどちらも 0）: JAI は PID 2700（起動 12/30 22:36:14、ttys009）、peer は PID 2758、surface は D1B4FFF0-BD39-4C58-9611-3CC384CECFBC（surface:1000060020）。会話保存 20261230-211011-5377a2.json は 190 turn・サイズ 2864068、直接受けた instruction 3 件（bb-2vaylg、bb-og3jfs、bb-so4y8b）に未返信無し、最後の turn は 21:27:16Z。発行前の画面の下端は「背景ジョブの終了・成功は未確認」で、保存に記録された背景ジョブ 1 件（1798665367694-2700-471）の status file は終了コード 0 だった。発行後（21:35:56Z）は下端が「新しい会話」、入力欄は空、JAI と peer の起動時刻・surface・tty・MCP の鎖（2701→2756→2758）は同じ。旧会話の turn 列の sha256（873e1f86…）・turn 数・サイズは前後で同じ。保全の控え 5 行が同一: repo/spec-144 は docs/144-callback-supply-spec の head e343dc3a431d7112eef6959d595b0fc4ba5efac7、作業 tree 変更無し・未追跡無し・stash 0。remote の同名 branch は 59be7ad3d70a8b6540ef2e7a94513f72873faf8e で、local の e343dc3 は未 push のまま不変。docs/handoff-144-callback-supply-spec.md の hash も不変。
- #52 a11c6iq4（発行 2026-12-30T21:37:27Z、終了コードはどちらも 0）: 1 回目の照合（21:36:27Z〜）は 15 秒間に JAI の CPU 時間が 1:47.89 から 1:47.91 へ動いたので発行しなかった。条件を変えずに照合し直し、2 回目（21:37:12Z〜）で揃った。JAI は PID 95929（起動 12/31 03:29:39、ttys006）、peer は PID 95988、surface は 063E1EF8-2403-4166-88D5-4D9B69AF8E9A（surface:1000060002）。会話保存 20261230-211318-fa4017.json は 88 turn・サイズ 497394、直接受けた instruction 2 件（bb-bwdtku、bb-s2auxb）に未返信無し、最後の turn は 21:27:04Z、背景ジョブの記録は 0 件、発行前の下端は「完了」。発行後（21:37:34Z）は下端が「新しい会話」、入力欄は空、JAI と peer の起動時刻・surface・tty・MCP の鎖（95930→95986→95988）は同じ。旧会話の turn 列の sha256（508868b8…）・turn 数・サイズは前後で同じ。保全の控え 9 行が同一（1 回目・2 回目とも）: repo/impl-52 は feat/52-github-api の head ae85fd79e3f6474ac10cb8a3220ec3f3e9b5798d、upstream・remote の同名 branch・refs/pull/134/head も同じ値、作業 tree 変更無し・未追跡無し・stash 0。作業ディレクトリ直下の scratch-52（143 file、内容の hash bc2b5169…）、/tmp/sb52-full-f5a3bef.log、/tmp/sb52-full.log、/tmp/sb52-head-github.ts、.scratch/t82-ctx52.txt の hash も不変。
- #108 eneznzta（発行 2026-12-30T21:37:53Z、終了コードはどちらも 0）: JAI は PID 3804（起動 12/30 22:49:24、ttys010）、peer は PID 3862、surface は A9A57C00-05AC-40A9-A7D2-C58FB392059D（surface:1000060021）。会話保存 20261230-211647-483867.json は 82 turn・サイズ 838509、直接受けた instruction 2 件（bb-33mukg、bb-iue4vw）に未返信無し、最後の turn は 21:29:48Z、背景ジョブの記録は 0 件。発行前の画面の下端は「完了」ではなく「作業は終わっていない。条件を満たす成果は確認できていない（新しい…」（以降は画面で切れている）だった。旧会話の最後の報告は未実行・未検証の項目と「#111 が code を除いた head を出したら 15 件を 1 回実行する」という次の手順を残している。指示が終了済みとしている枠で、会話保存は active=False・未返信無しだったので発行し、この点は Board へ報告した。発行後（21:38:00Z）は下端が「新しい会話」、入力欄は空、JAI と peer の起動時刻・surface・tty・MCP の鎖（3805→3860→3862）は同じ。旧会話の turn 列の sha256（ceb9ceef…）・turn 数・サイズは前後で同じ。保全の控え 6 行が同一: repo/test-108 は test/108-npm-use の head 6043a41313dcb306980801bb60c6516064b01a70、upstream・remote の同名 branch・refs/pull/127/head も同じ値、作業 tree 変更無し・未追跡無し・stash 0。作業ディレクトリ直下の .tmp-108（146 file、内容の hash 19732100…）と /tmp/sb108-verify（617 file、内容の hash c34c2079…）も不変。
- 3 枠に共通: 発行後の list_peers に 3 件とも同じ peer の PID・名前で出ている。旧会話の file は updatedAt だけが発行の直後の時刻に変わった。git は読取りだけ（--no-optional-locks）。push・削除・新規起動・tmux・kill はしていない。59tl31rx と 7pjvtqdl の枠には入力も操作もしていない。
- 未検証: 3 枠とも、新しい会話の保存 file の特定と、新しい会話が入力を受け付ける事（入力していない）。PR134 が draft である事と PR127 の状態（remote の ref の値を見ただけ）。worktree の件数は 53 件で、以前の節の 52 件から 1 件増えているが、増えた 1 件の特定はしていない（3 枠の照合の前後では不変）。
- 作った物: .scratch/bbjjx1r0/（slot.sh、new-144.log、new-52.log、new-52-try2.log、new-108.log、snap1-*.txt、snap2-*.txt）。new-52.log は 2 回目の内容で上書きされており、1 回目（発行しなかった回）の出力の file は残っていない。どの repo の追跡対象でもない。
- 変更した file: この引継ぎ文書だけ。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-211011-5377a2（#144）、20261230-211318-fa4017（#52）、20261230-211647-483867（#108）。

## 2026-12-31 保守補助 bb-fjonlc（#111 7pjvtqdl の /new。完了。最新の状態）

この節が最新である。上の bb-jjx1r0 の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-fjonlc（from sam-http）。#111 既存枠 7pjvtqdl の終了報告 bb-3vpjdq（21:44:42Z）は回収済み。PR133 head c6797c4・worktree repo/impl-111・証跡の保全を確認し、既存 cmux の同じ surface へ /new と Enter を各 1 回（force なし）、同一 PID/peer・空の新会話を実確認して報告する。終了・idle・未返信無し・保全を確認できないなら行わない。新規起動・tmux・kill・履歴削除・既存 branch 操作なし。他枠 #145/#96/#137/#47 には触れない。受領と結果は Board へ送信した。
- 手順: bb-jjx1r0 と同じ .scratch/bbjjx1r0/slot.sh を条件を変えずに使った。事前の読取りで chk.py が need=True を出したのは、第 2 引数に bb-3vpjdq を渡して「返信済み」と出ただけで、slot.sh は bb-none を渡すので need=False になる事を script を読んで確かめた。
- 発行前の照合（2026-12-30T21:46:53Z〜21:47:09Z）: JAI は PID 29171（起動 12/31 01:03:35、ttys011）、peer は PID 29229（起動 12/31 01:03:36）、surface は A4F5B3BB-00CF-4CD0-8268-02B2A154EB8B（surface:1000060032、一致 1 行）。会話保存 20261230-212011-04a8b6.json は 86 turn・サイズ 1031064・active=False・uncertain=False・pending 空・undelivered 無し。直接受けた instruction 3 件（bb-3vpjdq、bb-gkljju、bb-xtehfc）に未返信無し、最後の turn は 21:44:41Z の assistant。入力欄は空、応答中の表示無し。CPU 時間（3:02.10）と保存の mtime は 15 秒間不変。子は messenger の MCP の鎖（29172→29227→29229）だけで peer の子は無い。tty の process は 28586・28587・29171 だけ。impl-111・sb111・tmp-111・scratch-111 を名前に含む process は 0 件。
- 注意点: 発行前の画面の下端は「完了」ではなく「背景ジョブの終了・成功は未確認」だった。保存に記録された背景ジョブは 1 件（1798665818000-29171-471）で、status file は終了コード 0、生きている process は無い。旧会話の最後の報告は未達を残している（K-10 が fail のまま、targetBinding の宣言と仕様 3.5 の 4 が未実装、S-1〜S-6・U-7・U-4 は未検証、再開は #145/#96 の routing が決まってから npm.ts の publishInner の credIn === undefined の扱いを合わせる所から）。Board へ報告した。
- 実施: 21:47:09Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。--force なし。
- 発行後の確認（21:47:16Z）: 画面の下端は「新しい会話」、入力欄は空。JAI と peer の起動時刻、surface の UUID・tty、MCP の鎖は発行前と同じ。list_peers に 7pjvtqdl は PID 29229、名前 SB-111-npm-use で出ている。旧会話の turn 列の sha256（7162f562…）・turn 数・サイズは前後で同じで、updatedAt だけが 21:47:10Z に変わった。
- 成果の保全（前後の控え snap1-111.txt・snap2-111.txt の 9 行が同一）: repo/impl-111 は feat/111-npm-use の head c6797c4bde961a6e8179be9f6f401a53f289f689、upstream・remote の同名 branch・refs/pull/133/head も同じ値、作業 tree 変更無し・未追跡無し・stash 0。.scratch/111（2 file、内容の hash 413b70ed…）、/tmp/impl111-test.log、/tmp/sb111-spec-5a86354.md、/tmp/static-111.out、repo/impl-111/docs/handoff-111-npm-use.md の hash も不変。git は読取りだけ（--no-optional-locks）。
- していない事: 新規起動・tmux・kill・履歴削除・既存 branch の操作。#145・#96・#137・#47 の枠への入力と操作（list_peers と会話保存の候補の読取りに出ただけ）。
- 未検証: PR133 の状態（remote の ref の値を見ただけ）。新しい会話の保存 file の特定。新しい会話が入力を受け付ける事（入力していない）。worktree は 55 件で、bb-jjx1r0 の時の 53 件から増えた 2 件は特定していない（今回の照合の前後では不変）。
- 作った物: .scratch/bbjjx1r0/ に new-111.log、snap1-111.txt、snap2-111.txt を追加した。どの repo の追跡対象でもない。
- 変更した file: この引継ぎ文書だけ。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-212011-04a8b6（#111）。

## 2026-12-31 保守補助 bb-kym3fa（#145 59tl31rx の /new。完了。最新の状態）

この節が最新である。上の bb-fjonlc の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-kym3fa（from sam-http）。#145 59tl31rx の最終終了報告 bb-2h59ia（21:53:29Z）は回収済み、PR148 は正式 merge（0b8ae795）、Issue145 は Close、との記載。既存 cmux 枠の同じ surface で、終了・idle・未返信無し・保全を確認した後に /new と Enter を各 1 回（force なし）、同一 PID/peer と空の新会話を実測して報告する。旧 worktree、source branch docs/145-credential-key-spec、PR 履歴を保全（今回は削除なし）。新規起動・tmux・kill・他 session 操作は禁止。受領と結果は Board へ送信した。
- 手順: bb-jjx1r0 と同じ .scratch/bbjjx1r0/slot.sh を条件を変えずに使った。
- 発行前の照合（2026-12-30T21:56:05Z〜21:56:21Z）: JAI は PID 2846（起動 12/30 22:38:41、ttys022）、peer は PID 2908（起動 12/30 22:38:42）、surface は 3FB8DBC5-C3D2-4F22-A706-D7266B4AD6CF（surface:1000060024、一致 1 行）。会話保存 20261230-212520-6263cb.json は 206 turn・サイズ 2600931・active=False・uncertain=False・pending 空・undelivered 無し。直接受けた instruction 12 件（bb-2h59ia を含む）に未返信無し、最後の turn は 21:53:29Z の assistant。入力欄は空、応答中の表示無し。CPU 時間（8:58.24）と保存の mtime は 15 秒間不変。子は messenger の MCP の鎖（2847→2905→2908）だけで peer の子は無い。tty の process は 2846・44580・44581 だけ。spec-145・impl-145・sb145・tmp-145・scratch-145 を名前に含む process は 0 件。
- 注意点: 発行前の画面の下端は「完了」ではなく「背景ジョブの終了・成功は未確認」だった。保存に記録された背景ジョブは 5 件で、status file はどれも終了コード 0、生きている process は無い。旧会話の最後の報告は未確認・未実施を残している（#137 の実測は未実行、#46 の branch の修正箇所は未洗い出し、plan_submit の中と 4.8 節の行番号は未読、Issue #145 への branch の link は未達、#105・#106・#107 への注記は未着手、build・試験は未実行）。Board へ報告した。
- 実施: 21:56:21Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。--force なし。
- 発行後の確認（21:56:28Z）: 画面の下端は「新しい会話」、入力欄は空。JAI と peer の起動時刻、surface の UUID・tty、MCP の鎖は発行前と同じ。list_peers に 59tl31rx は PID 2908、名前 SB-145-target-spec で出ている。旧会話の turn 列の sha256（25324d8c…）・turn 数・サイズは前後で同じで、updatedAt だけが 21:56:22Z に変わった。
- 成果の保全（前後の控え snap1-145.txt・snap2-145.txt の 9 行が同一）: repo/spec-145 は docs/145-credential-key-spec の head 3793313bee7a61e5fbc939e24b2c9b00b5de909b、upstream・remote の同名 branch・refs/pull/148/head も同じ値、作業 tree 変更無し・未追跡無し・stash 0。/tmp/am-0145（368 file）、/tmp/issue-145.err、/tmp/issue-145.json、/tmp/pr145.md、/tmp/pr145b.md の hash も不変。.scratch に 145 を名前に含む物は無かった。remote の develop は 0b8ae795e143732d3ef4de563a3319867996625e。git は読取りだけ（--no-optional-locks）。
- していない事: branch の削除、新規起動、tmux、kill、他 session への入力と操作（他枠は list_peers と会話保存の候補の読取りに出ただけ）。
- 未検証: PR148 の merge の状態と Issue #145 の Close（remote の ref の値を見ただけで、API では確かめていない）。新しい会話の保存 file の特定。新しい会話が入力を受け付ける事（入力していない）。worktree は 58 件で、bb-fjonlc の時の 55 件から増えた 3 件は特定していない（今回の照合の前後では不変）。
- 作った物: .scratch/bbjjx1r0/ に new-145.log、snap1-145.txt、snap2-145.txt を追加した。どの repo の追跡対象でもない。
- 変更した file: この引継ぎ文書だけ。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-212520-6263cb（#145）。

## 2026-12-31 保守補助 bb-77jspp（#46 7pjvtqdl の /new。完了。最新の状態）

この節が最新である。上の bb-kym3fa の節の後に届いた、別の単一作業の記録である。

- 指示: Board の指示 bb-77jspp（from sam-http）。#46 7pjvtqdl の最終終了報告 bb-2vj7ad（21:56:32Z）は回収済み、との記載。旧 PR128/130（draft）、feat/46-github-registration ee6d8ca、調査専用枝 local ea1339b（repo/impl-46-appconfig）を保全し、既存 cmux の同一 surface で終了・idle・未返信無し・保全を確認した後に /new と Enter を各 1 回（force なし）、同一 PID/peer と空の新会話を実測して報告する。新規起動・tmux・kill・履歴/branch 削除・他枠変更なし。受領と結果は Board へ送信した。
- 手順: bb-jjx1r0 と同じ .scratch/bbjjx1r0/slot.sh を条件を変えずに使った。
- 発行前の照合（2026-12-30T21:58:52Z〜21:59:08Z）: JAI は PID 29171（起動 12/31 01:03:35、ttys011）、peer は PID 29229（起動 12/31 01:03:36）、surface は A4F5B3BB-00CF-4CD0-8268-02B2A154EB8B（surface:1000060032、一致 1 行）。会話保存 20261230-214710-da1534.json は 55 turn・サイズ 539882・active=False・uncertain=False・pending 空・undelivered 無し。直接受けた instruction は bb-2vj7ad・bb-4zrrzy で未返信無し、最後の turn は 21:56:32Z の assistant。背景ジョブの記録は 0 件。入力欄は空、応答中の表示無し、下端の表示は「完了」。CPU 時間（3:06.92）と保存の mtime は 15 秒間不変。子は messenger の MCP の鎖（29172→29227→29229）だけで peer の子は無い。tty の process は 28586・28587・29171 だけ。impl-46・sb46・tmp-46・scratch-46・appconfig を名前に含む process は 0 件。
- 実施: 21:59:08Z に cmux send で /new を 1 回（終了コード 0、入力欄に「/new」を読み戻し）、cmux send-key で enter を 1 回（終了コード 0）。--force なし。
- 発行後の確認（21:59:15Z）: 画面の下端は「新しい会話」、入力欄は空。JAI と peer の起動時刻、surface の UUID・tty、MCP の鎖は発行前と同じ。list_peers に 7pjvtqdl は PID 29229、名前 SB-46-github-registration で出ている。旧会話の turn 列の sha256（83ed18dd…）・turn 数・サイズは前後で同じで、updatedAt だけが 21:59:09Z に変わった。
- 成果の保全（前後の控え snap1-46.txt・snap2-46.txt の 5 行が同一）: repo/impl-46 は feat/46-github-registration の head ee6d8ca530f747615dccd07153a5b6b44fe7e351、upstream・remote の同名 branch・refs/pull/128/head も同じ値、作業 tree 変更無し・未追跡無し・stash 0。repo/impl-46-appconfig は investigate/46-app-config-resolver の head ea1339b5a9bb62cfd80ecd4dc95b168a0b57127a、upstream の設定は無く、remote の一覧にこの枝は出ていない。作業 tree 変更無し・未追跡無し・stash 0。refs/pull/130/head は b5c9d020daafe093f9bfbe5e31bbe0bd0a73d996、refs/pull/128/merge は 5f532644…、refs/pull/130/merge は f5d524cb…。.scratch と /tmp に #46 の名前の候補は見つからなかった（名前の pattern で探しただけ）。git は読取りだけ（--no-optional-locks）。
- 旧会話の最後の報告: 再開は #149 の仕様レビューの後に Board から #46 再開の指示が届いてから、としている。
- していない事: 新規起動、tmux、kill、履歴と branch の削除、他枠への入力と操作（他枠は list_peers と会話保存の候補の読取りに出ただけ）。
- 未検証: PR128・PR130 が draft である事（remote の ref の値を見ただけで、API では確かめていない）。新しい会話の保存 file の特定。新しい会話が入力を受け付ける事（入力していない）。worktree は 59 件で、bb-kym3fa の時の 58 件から増えた 1 件は特定していない（今回の照合の前後では不変）。
- 作った物: .scratch/bbjjx1r0/ に #46 の控え（new-46.log、snap1-46.txt、snap2-46.txt）を追加した。どの repo の追跡対象でもない。
- 変更した file: この引継ぎ文書だけ。
- 残作業: 無い。
- 再開の手順: 新しい指示が来たら check_messages で本文を読み、受領を Board へ返してから着手する。旧会話へ戻す時は jai-tui --resume 20261230-214710-da1534（#46）。
