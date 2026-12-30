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

## 2026-12-31 01:05 JST 時点（最新。第 2 版）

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
