# 引継ぎ: #107 Gitea 既存コマンドの登録済み資格情報の利用 詳細仕様

- Issue: [#107](https://github.com/agent-hand/superbash/issues/107)
- worktree: `repo/spec-107`、branch: `docs/107-gitea-use-spec`（起点 `develop` の `585d29a`。Issue の Development に紐付け済み）
- 成果物: `docs/specs/gitea-credential-use.md`（第 2 版。固定 SHA `832f5551e8a44347c37902496b51f7b35ac1ce52`）
- PR: draft [#121](https://github.com/agent-hand/superbash/pull/121)（base は `integration/80-12-2-gitea-use`。2026-12-31 03:38 JST に `develop` から移した）

## 2026-12-31 03:44 JST 時点（古い状態。第 3 版の提出まで）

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

## 2026-12-31 最終レビューの反映と E3 のチェック（古い状態。第 3 版の承認まで。最新は末尾の第 4 版の節）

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

## 2026-12-31 07:14 JST 時点（古い状態。第 4 版の提出まで。最新は末尾の節）

この節が最新である。上の全ての節は、この節より前の状態である。上の節の「新しい指示が無ければ作業は無い」は、下の指示が届く前の記述である。

- 対象: branch `docs/107-gitea-use-t4-credential-key`、worktree `repo/spec-107-t4`（基点は `origin/integration/80-12-2-gitea-use` の `806dc98`）。draft PR [#151](https://github.com/agent-hand/superbash/pull/151)（base `integration/80-12-2-gitea-use`）。
- 指示: Board の指示 `bb-lual6d`（Issue #107 の T4/E4。ADR 0001 による仕様補正）と `bb-wk5bn9`（冒頭の注記だけで終えず、実仕様の差分を入れる事。既存の local の branch を変えない事）。
- 正本: `origin/develop` の `0b8ae795` の `docs/adr/0001-credential-connection-source-key.md` と `docs/specs/credential-key.md`。
- 実施した事: `docs/specs/gitea-credential-use.md` を第 4 版にした。commit `f827b204ddb7bab3fda7f1627176b64f60215deb`（push 済み。local と remote の SHA が同じ事を確かめた）。
  - 管理キーの 3 軸（`scopeId`・`credentialRef`・`targetKey`）を撤回し、接続元キー（`X-Superbash-Project` の値）とトップレベルの command 名 `gitea` に対する一件とした（0.3、4.2）。
  - 葉の宣言は `targetBinding` の `credentialRef`（`gitea`）を維持し、`targetArg` を撤回した（4.1）。
  - Server が `--url` を正規化して保存キーにする事（旧 U-1）を撤回した。対象の一致は葉の使用時検証で確かめ、違う時は `target_not_allowed`（終了 code 4）とした（4.2、4.7）。
  - header が無い時は `scope_unbound`、型に合わない時は `scope_invalid` で葉は起きず、セッション単位の scope へ fallback しないとした（4.3、4.7）。
  - 試験条件の GU-20・GU-22・GU-25 の期待を直し、GU-26・GU-27 を足した。5.6 の 2 行を直した。6 章に U-7 を、7 章に E4 の行を、9 章（#112・#110 への引継ぎ）を足した。
  - stdin の形、Server 起動で stdin が無い・不正の時の拒否、host の認証へ fallback しない事、直接起動の CLI の経路、秘密の非露出は変えていない。
- 仕様書の固定 SHA: `f827b204ddb7bab3fda7f1627176b64f60215deb`（第 4 版）。第 3 版の固定 SHA は `3313574ac1f5881a12bfee1262621c643e8ade3c` のままで、integration には PR #121 で入っている。
- 変更した file: `docs/specs/gitea-credential-use.md`、この引継ぎ文書。製品・試験のコードは変えていない。
- 検証: `git diff --check`（終了 code 0）、表の列数の確認（不一致なし）、旧表記（`targetKey`・`targetArg`・セッション単位・`scopeId`）が残る行の読み戻し。残りは、撤回・履歴の記述と `0a170c1` の読取りの事実の行である。
- 未実施: build、試験の実行、Actions の起動、実物の Gitea への接続。#96・#112・#110 の branch の今の中身は読んでいない。第 3 版の期待で既に書かれた実装・試験が在るかは確かめていない。
- 未完了:
  - 第 4 版は Sam のレビューを受けていない。
  - Issue #107 の T4/E4 のチェックは付けていない。
  - PR #151 は draft のままで、merge していない。
  - 既存の local の branch `docs/107-gitea-use-spec-adr-0001`（worktree `repo/spec-107-adr`。`1843bbb`・`ce04dd3`）は、指示により変えていない。push もしていない。残すか消すかは決めていない。
  - 同じ接続元キーと `gitea` への 2 回目の登録の扱い、異なる command 間の共有は未決定である（ADR 0001 D4。仕様書の U-7）。
- 再開の手順: `git -C repo/spec-107-t4 status` と `gh pr view 151 --json headRefOid,isDraft,state,baseRefName` で状態を読む。Sam のレビューの結果が届いたら、仕様書を直し、固定 SHA を PR #151 の本文とこの文書で更新する。承認が届いた後に、Issue #107 の T4/E4 をチェックする。draft の解除と merge は Sam が行う。作業の控えは `.scratch/bblual6d/`（repo の外。残る保証は無い）。
- 提出後の読み戻し（PR #151）（上の追記の push の後）: PR #151 は draft・OPEN、base は `integration/80-12-2-gitea-use`、head は上の追記を含む `6954303b233b6b38856b179d789cbdef47559d0e`（remote の branch と同じ）、file は仕様書とこの文書の 2 件、`mergeable` は `UNKNOWN` だった。本文の 1 行目は `Closes #107` だが、`closingIssuesReferences` は 3 回の読取りとも空だった。原因は確かめていない（PR #121 でも、base が default branch でない時に同じ事が起きた記録が上の 01:34 JST の節に在る）。Issue #107 の Development に PR #151 が紐付くかも確かめていない。Issue #107 は OPEN で、T4/E4 は未チェックである。local の branch `docs/107-gitea-use-spec-adr-0001` は `ce04dd3` のままで、worktree に未 commit の変更は無い。この追記の commit で、branch の head は `6954303` から 1 つ進む（仕様書の固定 SHA `f827b20` は変わらない）。
- 追加の残作業: PR #151 と Issue #107 の紐付け（closing の対象が空の件）を確かめ、要る時は Sam の判断で紐付ける。Board へは `bb-wk5bn9` の返信 2 件で結果と判断を仰ぐ事（紐付け、Sam のレビュー、既存の local の branch の扱い）を報告した。受け取られた事は確かめていない。

## 2026-12-31 07:18 JST 時点（最新。Sam の承認と PR #151 の ready まで）

この節が最新である。上の全ての節は、この節より前の状態である。上の節の「Sam のレビューを受けていない」「draft のまま」「closing の対象が空」は、この節で古くなった。

- 指示: Board の指示 `bb-fbkf0n`（送り主 sam-http）。第 4 版 `f827b204` を Sam がレビューで承認した。レビューの原文は読んでおらず、指示の本文だけが根拠である。受領は返信した。
- 実施した事:
  - 仕様書のレビュー状態の記述 3 行（冒頭の第 4 版の行、7 章の E4 の行、9.3）を、Sam 承認済みに直した。commit `bf4397246d7d47f5094db283c0db7af65beed0f1`（push 済み）。`f827b20` からの仕様書の差は、この 3 行だけである（`git diff --stat f827b20 bf43972` は 3 insertions・3 deletions）。
  - PR #151 の本文のレビュー状態を承認済みに直した。
  - PR #151 を ready にした（`gh pr ready 151`）。
  - PR #151 と Issue #107 の link: `Closes #107` の本文だけでは closing の参照が空だった。GraphQL の `addCloseIssueReferences`（引数は `issueId` と `pullRequestIds`）で紐付けた。1 回目は引数名の誤りで schema の検証に落ち、実行されなかった。2 回目で成功した。
- 確認した事（コマンドの結果。この追記の commit の前）: PR #151 は OPEN・draft でない・未 merge・`mergeable` は `MERGEABLE`、base は `integration/80-12-2-gitea-use`、head は `bf43972`（remote の branch と同じ）、file は仕様書とこの文書の 2 件。PR #151 の `closingIssuesReferences` は #107。Issue #107 は OPEN で、`closedByPullRequestsReferences` は #121 と #151、`linkedBranches` は `docs/107-gitea-use-spec` だけである。local の branch `docs/107-gitea-use-spec-adr-0001` は `ce04dd3` のままである（指示により保全。削除しない）。
- 仕様書の SHA: Sam が承認した版は `f827b204ddb7bab3fda7f1627176b64f60215deb`。仕様書の最終 commit は `bf4397246d7d47f5094db283c0db7af65beed0f1`（状態の記述の更新だけ）。この追記の commit で branch の head は `bf43972` から 1 つ進む（仕様書は変わらない）。
- 変更した file: `docs/specs/gitea-credential-use.md`、この引継ぎ文書。製品・試験のコードは変えていない。
- 未実施: build、試験の実行、Actions の起動、実物の Gitea への接続。PR #151 の check の結果は見ていない。
- 未完了:
  - PR #151 の merge と Issue #107 の Close（Sam が行う）。
  - Issue #107 の T4/E4 のチェックは付けていない（`bb-fbkf0n` に指示が無い為。Board へ報告した後の判断による）。
  - 同じ接続元キーと `gitea` への 2 回目の登録の扱い、異なる command 間の共有は未決定である（ADR 0001 D4。仕様書の U-7）。
- 再開の手順: `gh pr view 151 --json state,isDraft,headRefOid,closingIssuesReferences` で状態を読む。新しい指示が無ければ、この作業に残りは無い。T4/E4 のチェックの指示が届いた時は、Issue #107 の本文の該当の行だけを直す。

## 2026-12-31 10:11 JST 時点（最新。第 5 版の改訂案・直接起動から外部 process を除く）

この節が最新である。上の全ての節は、この節より前の状態である。PR #151（第 4 版）の状態は、この作業では読み直しておらず、変えていない。

- 指示: Board の指示 `bb-apq0vn`（送り主 sam-http）。セッション名 `SB-107-gitea-no-helper-spec`。本人の判断「内部でコマンドを実行する前提は禁止」により、#112（PR #138、`683c3aa`）に残る直接起動の `git credential fill` を外部 process なしにする仕様の改訂案だけを書く。docs-only。push・PR は Sam のレビューの後。受領は返信した。
- branch・worktree: local の branch `docs/107-gitea-no-helper-spec`（起点 `f85629e`）、worktree `repo/spec-107-no-helper`。push していない。
- 実施した事: `docs/specs/gitea-credential-use.md` の冒頭に第 5 版の案の 1 行を足し、末尾に 10 章（10.1〜10.8）を足した。1〜9 章の本文は変えていない。仕様書の commit は `483e7d7d02de59e4602fcd9fe0108297b8905cd1`。
- 確認できた事実（読取り。実行はしていない）: `683c3aa` の `gitea.ts:30`・`:34` が `git` を探して `git credential fill` を子 process として起こす。読んだ範囲に、直接起動で token を env・引数・設定 file から受ける既存の所は無い。公式の資料（git-credential、gitcredentials、git-credential-store、Gitea API Usage）は 10.2 に書いた。
- 案の要点: 真に衝突するのは直接起動の token の出所だけである。最小案は A（直接起動も既存の stdin の 1 行の JSON）・B（env の `GITEA_TOKEN`）・C（`store` の file を葉が読む。推奨しない）・D（直接起動の廃止。採らない）。この文書の推奨は A。#110 の更新条件は 10.5 の対応表。
- 変更した file: `docs/specs/gitea-credential-use.md`、この引継ぎ文書。製品・試験のコードは変えていない。
- 未実施: build、試験の実行、Actions、実物の Gitea への接続、実物の秘密の読取り、push、PR の作成。
- 未合意（Sam の判断待ち）: 仕様書の 10.7 の U-8〜U-12（token の出所の案、helper の token での直接起動が通らなくなる事、案 A の必須の項目、error と manifest の文、他の葉への適用）。
- 残作業: Sam のレビュー。承認の後に、10 章を本文（0.1・0.3・4.3・4.9・5 章・6 章・9 章）へ反映した第 5 版にし、push と PR を行う。#112 の実装と #110 の試験の更新は、それぞれの担当の作業である。
- 再開の手順: `git -C repo/spec-107-no-helper status` と `git -C repo/spec-107-no-helper log --oneline -3` で状態を読む。Sam の判断（U-8）が届いたら、10.6 の表の所を本文で直し、固定 SHA をこの文書に書く。

### 2026-12-31 10:12 JST 追記（Board への完了報告の送信と、10 章の読み戻し）

上の節の続きで、この追記が最新である。

- Board へ `bb-apq0vn` の完了報告を返信した（agent-messenger、pull 配信。送信の結果は `Message sent`）。Board と Sam が読んだ事は確かめていない。報告の内容は、差分（仕様書の commit `483e7d7`、head `dbcf2f1`）、根拠、真の衝突の 1 点、最小案 A〜D、#110 の更新条件、未合意 U-8〜U-12、未実施の事である。
- 報告の前に、仕様書 10.2 が引く行番号を実物と読み合わせた。`683c3aa` の `gitea.ts:29-41`・`:90-96`、`proc.ts:33-37`、`use.ts:64`・`:104`、`.manifest/toolconfig.json:499`・`:510`・`:552`・`:565`・`:632`、`a3b51b2` の `exitcodes.test.js:3`・`:20-21`・`:43` は記述と合った。`packages/commands/src/gitea` で道具を探す・起こす所は `gitea.ts:30` の 1 件だけだった（`git grep`）。
- 10 章の表の列数の検査（各表で行ごとの列数が同じ事）の結果: 7 個の表で、列数が合わない行は 0 件だった。
- この追記の commit で branch の head は `dbcf2f1` から 1 つ進む。仕様書は `483e7d7` から変わらない。push・PR はしていない。
- 残作業と再開の手順は、上の節のまま変わらない（Sam の U-8 の判断待ち）。

### 2026-12-31 10:14 JST 追記（10.5 の訂正）

この追記が最新である。上の節と追記のうち、仕様書の commit を `483e7d7` とした所、書き換えの対象を `publish.test.js:477`・`:512` とした所は、この追記で古くなった。

- 10.5 の対応表を `683c3aa` の `publish.test.js` の試験の名前の一覧と読み合わせ、誤りを 2 点見つけて直した。
  - 行番号が 1 行ずれていた。正しくは `:478`・`:504`・`:513`・`:538`・`:550`・`:585` で、Server 起動の試験は `:615` と `:696` である（`:102` は合っていた）。
  - 「`:606` より後の検査は変えない」とした行は正しくなかった。`:615` の試験の末尾（`:687-692`）が、直接起動で stdin を読まず `git credential fill` を呼ぶ事を見ている。この所は書き換えが要る（表に 1 行を足した）。`:660`・`:685`・`:768` の「呼ばない」の検査は変えない。
- 10.8 の「読んだ物」「確かめていない事」を、実際に読んだ範囲に合わせた（`giteaSetup` は `:464-474` を読んだ）。
- 仕様書の最新の commit は `5b12d58da99bc74d7a8c62780f34558e057f5f26`。`483e7d7` からの差は 10.5 と 10.8 だけで、1〜9 章は変えていない。10 章の表の列数の検査は、7 個の表で合わない行が 0 件だった。
- Board への最初の完了報告は、訂正の前の内容（head `dbcf2f1`、書き換えの対象が `:477`・`:512`）である。訂正の報告は、この追記の commit の後に送る。この文書には、送った結果を書いていない。
- push・PR・build・試験の実行はしていない。残作業と再開の手順は変わらない（Sam の U-8 の判断待ち）。

### 2026-12-31 10:14 JST 追記（訂正の報告の送信）

この追記が最新である。上の追記の「訂正の報告は、この追記の commit の後に送る。この文書には、送った結果を書いていない」は、この追記で古くなった。

- Board へ `bb-apq0vn` の訂正の報告を返信した（agent-messenger、pull 配信。送信の結果は `Message sent`）。Board と Sam が読んだ事は確かめていない。内容は、最新の SHA（仕様書 `5b12d58`、その時の head `ffabcf1`）、`publish.test.js` の行番号の訂正、`:687-692` の書き換えが要る事、訂正後の #110 の更新条件である。
- この追記の commit で branch の head は `ffabcf1` から 1 つ進む。仕様書は `5b12d58` から変わらない。Board へ伝えた head `ffabcf1` は、この追記の分だけ古い。
- push・PR・build・試験の実行はしていない。remote に同じ名前の branch は無い。
- 残作業: Sam のレビューと U-8〜U-12 の判断。承認の後に、10.6 の表の所を本文へ反映した第 5 版にし、push と PR を行う。
- 再開の手順: `git -C repo/spec-107-no-helper status` と `git -C repo/spec-107-no-helper log --oneline -6` で状態を読む。agent-messenger の未読を `check_messages` で読む。Sam の判断（U-8）が届いたら、10.6 の表の所を本文で直し、固定 SHA をこの文書に書く。

## 2026-12-31 10:26 JST 時点（最新。第 5 版・直接起動も共通の stdin に一本化。Sam のレビュー前）

この節が最新である。上の「第 5 版の改訂案」の節とその追記（案 A〜D を Sam の U-8 の判断待ちとした所、10 章を未レビューの案とした所、10.6 を「採られた時に置き換わる所」とした所）は古くなった。

### 実施内容

- Board の指示 `bb-or5iai`（送り主 sam-http。2026-12-31T01:23:04Z）を開封し、受領を返信した（送信の結果は `Message sent`）。内容: 本人の判断「マシン上の情報は一切使わない」。#107 は案 A の既存の共通の stdin に一本化する。直接起動でも `git credential fill`・env・host の設定・マシンに保存された credential を使わない。新しい入力・env・保存形式・登録の流れ・ADR は足さない（ADR は Sam の側の #106 を参照）。docs-only。push・PR は Sam のレビューの後。
- `docs/specs/gitea-credential-use.md` を第 5 版にした。冒頭の版の行、0.1・0.3 の該当の行、0.4（新設。補正の一覧）、3.4 の注、4.3、4.8、4.9、5.1、5.2（GU-07 の書換え、GU-28・GU-29 の追加）、5.6、6 章（U-3 の更新、U-8〜U-13）、7 章（E5）、8 章、9 章の該当の文、10 章（案の章から、決定・#110 の対応表・非互換の章へ書き直した）。

### 確認できた事実

- 仕様書の第 5 版の固定 SHA は `310cffa7b4a877e6100b40f7705f45e9823bb242` である（local だけ。push していない）。起点は `c1bc93c`、第 4 版は `f85629e`。
- 表の列数の検査（行ごとの `|` の数が表の中で同じ事）は、合わない行が元より増えていない（script の出力による）。`git diff --check` の指摘は無かった。
- `docs/adr` はこの worktree に無い。`origin/develop` の `docs/adr` に `#106` の語は見つからなかった。#106 は指示の語のまま参照し、中身は読んでいない。

### 変更した file

- `docs/specs/gitea-credential-use.md`、`docs/handoff-107-gitea-credential-use.md`。製品コード・試験コードは変えていない。

### 検証と未実施

- 実施: 上の列数の検査、`git diff --check`。
- 未実施: build、試験の実行、Actions、実物の Gitea への接続、push、PR。PR #151 は読み直しておらず、変えていない。
- Board への提出の報告は、この追記の commit の後に送る。この節には、送った結果を書いていない。

### 残作業・阻害要因

- Sam のレビュー待ち。承認の後に push と PR を行う。
- 未確定: U-11（error と manifest の文。#112）、U-12（他の葉。対象外）、U-13（端末で stdin を繋がない時の扱い）、U-9 の案内の文と時期。

### 再開の手順

1. `git -C repo/spec-107-no-helper status` と `git -C repo/spec-107-no-helper log --oneline -8` で状態を読む。
2. agent-messenger の未読を `check_messages` で読む。
3. Sam の承認が届いたら、branch `docs/107-gitea-no-helper-spec` を push し、PR を作る。指摘が届いたら、仕様書を直して固定 SHA をこの文書に書き直す。

### 2026-12-31 10:27 JST 追記（第 5 版の提出の報告の送信）

この追記が最新である。上の節の「Board への提出の報告は、この追記の commit の後に送る。この節には、送った結果を書いていない」は、この追記で古くなった。

- Board へ `bb-or5iai` の提出の報告を返信した（agent-messenger、pull 配信。送信の結果は `Message sent`）。Board と Sam が読んだ事は確かめていない。内容は、仕様書の第 5 版の固定 SHA `310cffa7b4a877e6100b40f7705f45e9823bb242`、diff の取り方（`git diff f85629e 310cffa -- docs/specs/gitea-credential-use.md`。+185 / -22）、本人の指示による変更点、非互換（10.7）、#110 の改訂の対応表（10.5）、検証と未確定の事である。
- この追記の commit で branch の head は `fe9bae9` から 1 つ進む。仕様書は `310cffa` から変わらない。
- 提出の後の読み戻しで確かめた事: worktree は clean。`f85629e` からの変更 file は仕様書とこの文書の 2 つだけ。表の列数の検査は 29 個の表で合わない行が 0 件。`git diff --check` の指摘は無い。古い語（「改訂案」「未レビュー」「案 B での」）の残りは 0 件。remote に同じ名前の branch は無い。
- push・PR・build・試験の実行はしていない。残作業と再開の手順は、上の節のとおりである（Sam のレビュー待ち）。

### 2026-12-31 10:29 JST 追記（第 5 版の読み戻しの訂正。固定 SHA が変わった）

この追記が最新である。上の節と追記に書いた固定 SHA `310cffa7b4a877e6100b40f7705f45e9823bb242` と「+185 / -22」は、この追記で古くなった。

- 提出の後に、10 章と 3 章の外に残る直接起動の記述を読み戻した。直す所が 2 つ在った。0.2 の U-2 の行の「既存の経路を使うのは直接起動の CLI だけである」と、4.4 の冒頭の「Server から起こされた時」が、第 5 版の注なしで残っていた。どちらにも第 5 版の注を足した。
- U-13 を読取りで更新した（`683c3aa`。実行はしていない）。`lib/stdin.ts:8` は stdin が端末の時に読まずに `UsageError` を投げ、`gitea/lib/use.ts:66-70` は読取りの error を `invalid_input` の失敗に替える。端末では入力を待たずに拒否になると読める。閉じられない pipe が stdin の時に待ち続ける可能性は未確定のまま残した。`use.ts` の `fail` の定義は読んでいない。
- 10.8・10.9 の U-13 の記述と、読んだ物の一覧を合わせた。
- 仕様書の第 5 版の固定 SHA は `2066080d30eb80245036749d857b8fcd496a87fe` である（local だけ。push していない）。diff は `git diff f85629e 2066080 -- docs/specs/gitea-credential-use.md`（+187 / -24）。
- 検証: 表の列数の検査は 29 個の表で合わない行が 0 件。`git diff --check` の指摘は無い。build・試験の実行・push・PR はしていない。
- Board への訂正の報告（新しい固定 SHA）は、この追記の commit の後に送る。この追記には、送った結果を書いていない。未読は 2026-12-31 10:27 JST の `check_messages` で 0 件だった。
- 残作業と再開の手順は、上の節のとおりである（Sam のレビュー待ち。承認の後に push と PR）。

### 2026-12-31 10:32 JST 追記（`bb-xvdv8p`: U-13 の終了条件・ADR 0002 の参照。固定 SHA が変わった）

この追記が最新である。上の追記に書いた固定 SHA `2066080d30eb80245036749d857b8fcd496a87fe` と「+187 / -24」、「push・PR はしていない」「Sam の承認の後に push と PR」は、この追記で古くなった。

- Board の指示 `bb-xvdv8p`（送り主 sam-http。2026-12-31T01:28:26Z）を受領し、受領を返信した（送信の結果は `Message sent`）。指示は、U-13 を終了条件に整理する事、`readStdinText` の実コードを 1 箇所照合する事、ADR 0002 の参照を明示する事、docs の差分だけを `integration/80-12-2-gitea-use` 宛の専用 branch で push して draft PR（Closes #107）を作る事である。merge・製品・試験・実認可・秘密・Actions は禁止である。
- 仕様書に書いた事: U-13 を確定の終了条件にした（6 章、10.10）。10.10 に、`lib/stdin.ts:8` の照合、既存の code での実現可否の表、#110 の対応（GU-30 の提案）を書いた。0.4・10.1・10.8・U-12 の「Sam の側の #106」を、#106 の ADR 0002 の参照へ直した。
- 確かめた事（読取りだけ）: `lib/stdin.ts` は `683c3aa`・`origin/integration/80-12-2-gitea-use`（`1eb6f49`）・`origin/develop`（`0b8ae79`）で同じ内容である。`use.ts:32-33` の `fail` は `EnvError` を作る。ADR 0002 は local の branch `docs/106-npm-direct-api-spec`（`922f6a2`）にだけ在り、remote の枝にも PR にも無い。`f85629e` は `origin/integration/80-12-2-gitea-use` の祖先で、integration の側は merge の 1 commit（`1eb6f49`）だけ進んでいる。
- 仕様書の第 5 版の固定 SHA は `2558db112bbc4b8dd4eded2b7bd55c6a6c38e691` である。diff は `git diff f85629e 2558db1 -- docs/specs/gitea-credential-use.md`（+219 / -24）。
- 検証: 表の列数の検査は 30 個の表で合わない行が 0 件。`git diff --check` の指摘は無い。build・試験の実行はしていない。
- 未確定: 閉じられない pipe が stdin の時の扱い（10.10）。U-11、U-12、U-9 の案内。Server が葉へ stdin を渡す方法は、今回の照合では読んでいない。
- push と draft PR の作成は、この追記の commit の後に行う。この追記には、その結果を書いていない。結果は次の追記に書く。

### 2026-12-31 10:34 JST 追記（`bb-xvdv8p`: push・draft PR #171・Issue #107 との連結まで）

この追記が最新である。上の追記の「push と draft PR の作成は、この追記の commit の後に行う」は、この追記で済みになった。

- 実施した事:
  - branch `docs/107-gitea-no-helper-spec` を remote へ push した（新しい branch。force はしていない）。
  - draft PR [#171](https://github.com/agent-hand/superbash/pull/171) を作った。base は `integration/80-12-2-gitea-use`、本文の 1 行目は `Closes #107`。
  - PR #171 と Issue #107 の連結: `Closes #107` の本文だけでは `closingIssuesReferences` が空だった（2 回の読取り。repository の既定の branch は `main`）。GraphQL の `addCloseIssueReferences`（`issueId`・`pullRequestIds`）を 1 回実行した。入力の型を先に読み、欄の名前が合う事を確かめてから実行した。応答は `{"data":{"addCloseIssueReferences":{"clientMutationId":null}}}`、終了 code は 0。PR #151 の時と同じ手順である。
- 確認した事（コマンドの結果。2026-12-31T01:34:16Z の読み戻し。この追記の commit の前）: PR #171 は OPEN・draft・未 merge・`mergeable` は `MERGEABLE`、base は `integration/80-12-2-gitea-use`、head は `04f21155020093670cf5a27cf829ecdfd39eef54`（remote の branch・local と同じ）。file は仕様書（+219 / -24）とこの文書（+116 / -0）の 2 件。PR #171 の `closingIssuesReferences` は #107（OPEN）。Issue #107 は OPEN で、`closedByPullRequestsReferences` は #121（MERGED）・#151（MERGED）・#171（OPEN）、timeline に #171 の `ConnectedEvent`（2026-12-31T01:34:11Z）が在る。`gh run list --branch docs/107-gitea-no-helper-spec` は 0 件で、この branch に `.github/workflows` は無い。
- 仕様書の第 5 版の固定 SHA は `2558db112bbc4b8dd4eded2b7bd55c6a6c38e691` のままである。この追記の commit で branch の head は `04f2115` から 1 つ進む（仕様書は変わらない）。この追記の push の結果は、この追記には書いていない。
- 変更した file: `docs/specs/gitea-credential-use.md`、この引継ぎ文書。製品・試験のコードは変えていない。
- していない事: merge、PR の ready 化、Issue の close、Issue #107 の本文の変更、build、試験の実行、Actions の起動、実物の Gitea への接続、実認可、秘密の操作。
- 未確定・残作業: Sam のレビュー（未了）。閉じられない pipe が stdin の時の扱い（10.10）。U-11、U-12、U-9 の案内。#106 の ADR 0002 は remote に無く未統合で、統合の時に本文が変わるかは確かめていない。#112 の `prepare` の変更と #110 の GU-30 は、それぞれの担当の作業である。
- 取り消す時: 連結は `removeCloseIssueReferences`（入力の型 `RemoveCloseIssueReferencesInput` に `issueId`・`pullRequestIds` が在る事だけを読んだ。実行はしていない）。PR は close し、branch は `git push origin --delete docs/107-gitea-no-helper-spec`。どれも Sam の判断を受けてから行う。
- 再開の手順: `gh pr view 171 --json state,isDraft,headRefOid,mergeable,closingIssuesReferences` で状態を読む。Sam のレビューの指摘が届いた時は、worktree `repo/spec-107-no-helper` で仕様書を直し、固定 SHA をこの文書と PR の本文に書き直して push する。承認の指示が届いた時は、仕様書のレビュー状態の記述と PR の本文を直し、指示が在る時だけ ready にする。merge はしない。

### 2026-12-31 10:35 JST 追記（`bb-xvdv8p`: 引継ぎの push の結果と、Board への結果報告の送信）

この追記が最新である。上の追記の「この追記の push の結果は、この追記には書いていない」は、この追記で済みになった。

- 実施した事:
  - 上の追記の commit `880b772` を remote へ push した（`04f2115..880b772`。force はしていない）。
  - Board（`bantou-board`、id `l5xjc8hf`）へ、`bb-xvdv8p` の結果報告を agent-messenger で 1 回送った（protocol `bantou-board`、order `reply`）。道具の応答は `Message sent to bantou-board (l5xjc8hf) (delivery: pull)` である。Board が読んだか、Sam へ届いたかは確かめていない。
- 確認した事（コマンドの結果。2026-12-31T01:34:56Z の読み戻し。この追記の commit の前）: local の head と remote の branch は `880b772a6f9e6941b6bf7b72b9fa941f595ab569` で一致。PR #171 は OPEN・draft、base は `integration/80-12-2-gitea-use`、`closingIssuesReferences` は #107、file は仕様書（+219 / -24）とこの文書（+132 / -0）の 2 件。Issue #107 は OPEN。`gh run list --branch docs/107-gitea-no-helper-spec` は 0 件。`mergeable` はこの読取りでは `UNKNOWN` だった（head `04f2115` の時は `MERGEABLE`）。
- 仕様書の第 5 版の固定 SHA は `2558db112bbc4b8dd4eded2b7bd55c6a6c38e691` のままである。この追記の commit で head は `880b772` から 1 つ進む（仕様書は変わらない）。この追記の push の結果は、この追記には書いていない。
- 変更した file: この引継ぎ文書だけ。
- していない事: merge、PR の ready 化、Issue の close、build、試験の実行、製品・試験コードの変更、Actions の起動、実物の Gitea への接続、実認可、秘密の操作。
- 未確定・残作業: Sam のレビュー（未了）と、報告への Board・Sam の返信（未着）。他の未確定は上の追記のままである。
- 再開の手順: `check_messages` で返信を読む。`gh pr view 171 --json state,isDraft,headRefOid,mergeable,closingIssuesReferences` で状態を読む。以降は上の追記の再開の手順に従う。

### 2026-12-31 10:37 JST 追記（`bb-xvdv8p`: 最後の push の結果と `mergeable` の再読取り。Sam のレビュー待ち）

この追記が最新である。上の 2 つの追記の見出しから「最新」の語を外した（本文は変えていない）。上の追記の本文に残る「この追記が最新である」は、その時点の記述である。

- 実施した事: 上の追記の commit `c503e26` を remote へ push した（`880b772..c503e26`。force はしていない）。その後は読取りだけである。
- 確認した事（コマンドの結果。2026-12-31T01:36:44Z の読み戻し。この追記の commit の前）: local の head と remote の branch は `c503e2621c3b43c32d4756f24c706fd4ccfed17e` で一致。PR #171 は OPEN・draft、base は `integration/80-12-2-gitea-use`、`closingIssuesReferences` は #107。`mergeable` は 3 回の読取りとも `MERGEABLE`、`mergeStateStatus` は `CLEAN`（前の 2 回の `UNKNOWN` は push の直後の読取りだった）。PR の review は 0 件、comment は 0 件。Issue #107 は OPEN。`gh run list --branch docs/107-gitea-no-helper-spec` は 0 件。`check_messages` は `No new messages.` で、Board・Sam の返信は届いていない。
- Board へ送った結果報告には head を `880b772` と書き、引継ぎの追記で進む事を添えた。その後の head は `c503e26` で、この追記の commit でもう 1 つ進む。仕様書の第 5 版の固定 SHA は `2558db112bbc4b8dd4eded2b7bd55c6a6c38e691` のままである。
- この追記の push: commit の後に push し、local の head と remote の branch の一致を読み戻しで確かめる。結果をこの文書へは追記しない（追記の度に head が進む為）。push が失敗した時だけ追記する。したがって、この文書の最後の追記がこれである時、remote の branch の head はこの追記の commit である想定で、再開の時に下の手順で確かめる。
- 変更した file: この引継ぎ文書だけ。
- していない事: merge、PR の ready 化、Issue の close、build、試験の実行、製品・試験コードの変更、Actions の起動、実物の Gitea への接続、実認可、秘密の操作。
- 未確定・残作業: Sam のレビュー（未了）。報告への返信（未着）。閉じられない pipe が stdin の時の扱い（10.10）、U-11、U-12、U-9 の案内。#106 の ADR 0002 は未統合。
- 再開の手順: `git -C repo/spec-107-no-helper rev-parse HEAD` と `git ls-remote --heads origin docs/107-gitea-no-helper-spec` が一致する事を読む。`check_messages` で返信を読む。`gh pr view 171 --json state,isDraft,headRefOid,mergeable,closingIssuesReferences` で状態を読む。以降は 10:34 JST の追記の再開の手順に従う。

### 2026-12-31 10:40 JST 追記（最新。`bb-52qabb`: 第 5 版の Sam の承認と、ADR 0002 の参照の更新。固定 SHA が変わった）

この追記が最新である。上の追記の見出しから「最新」の語を外した（本文は変えていない）。上の追記に残る「ADR 0002 は remote にも PR にも無い」「Sam のレビューは未了」は古い状態で、この追記で置き換わる。

- 指示: Board の `bb-52qabb`（送り主 sam-http）。要約は「PR #171 の第 5 版のレビュー完了。既存の stdin への一本化、helper の禁止、U-13・GU-30、旧い試験の対応表は承認。ADR 0002 の古い記述を PR #170・固定仕様 `93d3580` へ更新し、第 5 版の Sam の承認と E5 を反映する。閉じない pipe は未確定のまま。docs のみ 1 回 push。引継ぎ追記の為の再 push は不要。merge・close・実行なし」である。受領は agent-messenger で返信した（道具の応答は `Message sent`）。
- 実施した事: 仕様書の 9 か所を直した（冒頭の第 5 版の行の 2 か所、0.4 の前文、6 章の U-12、7 章の E5、10 章の前文、10.1、10.8 の 2 行）。要件・試験条件・未確定の一覧は変えていない。
- 確認した事（コマンドの結果。2026-12-31T01:39Z の読取り）: PR #170 は OPEN・draft・`mergedAt` は null、base は `integration/80-12-3-npm-use`、head は `docs/106-npm-direct-api-spec`（head は `ee1087e`）、`closingIssuesReferences` は #106。commit `93d3580` は `origin/docs/106-npm-direct-api-spec` に含まれ、ADR 0002 の状態の行は「確定（本人の明示決定。2026-12-31）。Sam レビュー済」、見出しは D1〜D10 である。`922f6a2` から `93d3580` の ADR の差（+32 / -33）の中身は読んでいない。
- 仕様書の新しい固定 SHA: `24ec2b657f91885cef7e9479e7837b8f69f23f00`。第 4 版 `f85629e` から +219 / -24、Sam が承認した `2558db1` から +8 / -8。表の列数の検査は 30 個の表で合わない行が 0 件、`git diff --check` の指摘は無い。
- push と PR の本文: この追記の commit の後に、branch を 1 回 push し、PR #171 の本文（固定 SHA、ADR の参照、レビュー状態）を直す。指示により、その結果をこの文書へ追記する為の再 push はしない。したがって push と本文の更新の結果は、この文書に書いていない。再開の時に下の手順で確かめる。
- 変更した file: `docs/specs/gitea-credential-use.md`、この引継ぎ文書。
- していない事: merge、PR の ready 化、Issue の close、build、試験の実行、製品・試験コードの変更、Actions の起動、実物の Gitea への接続、実認可、秘密の操作。
- 未確定・残作業: 閉じられない pipe が stdin の時の扱い（10.10）。U-11、U-12、U-9 の案内。PR #170・#171 の統合（どちらも draft）。#112 の `prepare` の変更と #110 の GU-30 は、それぞれの担当の作業である。
- 再開の手順: `git -C repo/spec-107-no-helper rev-parse HEAD` と `git ls-remote --heads origin docs/107-gitea-no-helper-spec` が一致する事を読む。`gh pr view 171 --json state,isDraft,headRefOid,mergeable,closingIssuesReferences,body` で状態と本文の固定 SHA を読む。`check_messages` で指示を読む。指示が無い限り、merge・ready 化・close はしない。
