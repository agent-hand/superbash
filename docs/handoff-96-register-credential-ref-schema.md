# #96 register.credentialRef の schema/config の独立候補 引継ぎ

## 2026-12-31 第 1 版（古い状態。push 前の記録。最新は末尾の第 2 版。Board bb-tjrbvc・bb-td154b・bb-vki3x5、送り主 sam-http）

対象 branch: `candidate/96-register-credential-ref-schema`（worktree `repo/cand-96-schema`）。基点は `origin/integration/80-06-credential-manager` の `8286268`。local だけに在り、push していない。PR は無い。

### 実施内容

- `0a170c1`（PR #132 の head。`fb19024` と schema・config.rs の差分は無い）から、`register.credentialRef` の該当だけを抜き出した。製品の commit は `7069bec3f04a6640b105d6f0112147a36d9f6b1c`。
  - `toolconfig.schema.json`: `definitions.register.properties` に `credentialRef`（string、minLength 1）を 1 行。文面は `0a170c1` と同じ。
  - `packages/superbash/src/config.rs`: `RegisterDef.credential_ref: Option<String>`（7 行。`0a170c1` と同じ）。`validate` から呼ぶ `check_credentials` は、`register.credentialRef` の空文字の拒否だけ（bail の文言は `0a170c1` と同じ）。
- 含めていない物: `targetBinding`（schema・`Command.target_binding`・`struct TargetBinding`・その検査）、`credential.rs`、exec・server・http・sandbox の変更。
- 未 commit・未 push の成果の保全（複製だけ。元の worktree は未変更）: `.scratch/preserve-96-20261231/`（impl-96・impl-96-tb の未追跡 `tests/credential_manager.rs`、impl-96-tb の未 push commit `6dc6003` の format-patch、measure-137 の staged 一式と未追跡試験 2 件）。

### 確認できた事実（実測）

- schema 照合（`tests/consumer-schema/check.mjs`、旧 = `8286268`、新 = 候補）: 既存 fixture 7 件と `packages/commands` の manifest は旧・新とも通過。`credentialRef` を持つ `repo/cand-45-cref`（gitea）・`repo/cand-49-on-96`（npm）の manifest は旧で拒否、新で通過。合成の空文字・数値・null は新旧とも拒否、文字列は新だけ通過。入力と結果は `.scratch/cand-96-schema-evidence/`。
- `cargo fmt --check -p superbash`: exit 0。
- `cargo test --lib --test static_checks`: lib 61 passed / 0 failed、static_checks 2 passed / 0 failed。
- `ToolConfig::load`（一時の試験 file で確認。file は削除済みで commit していない）: `credentialRef` 無し = Ok、`"probe"` = Ok、`""` = Err「command dummy-ready の register.credentialRef が空」。
- `RegisterDef` の構造体リテラルは src・tests に無く、None の追加は不要だった。

### 未実施・未検証

- 全件の build・全試験（`cargo test` 全体、`cargo check --tests`、clippy）は実行していない（bb-td154b の指示）。
- 空文字の拒否の恒久の試験は足していない（確認は一時 file だけ）。
- 仕様 5.3 の「`available: true` の時に必須」「toolset の中で重複しない」の検査は `0a170c1` にも無く、この候補にも無い。
- #45・#49 の候補をこの候補の上へ載せた時の試験は未実施。

### 残作業・阻害要因

- push と PR の作成、合流の可否は Board（Sam）の判断を待つ。

### 変更 file

- `toolconfig.schema.json`、`packages/superbash/src/config.rs`（`7069bec3f04a6640b105d6f0112147a36d9f6b1c`）
- `docs/handoff-96-register-credential-ref-schema.md`（この文書。別 commit）

### 再開の手順

1. `repo/cand-96-schema` で `git log --oneline -3` と `git status --short` を確かめる。
2. agent-messenger の `check_messages` で Board の返信を読む。
3. push の指示が在る時だけ: `git push origin candidate/96-register-credential-ref-schema:candidate/96-register-credential-ref-schema`（強制 push はしない）。
4. 取り消す時: `repo/develop` で `git worktree remove --force ../cand-96-schema && git branch -D candidate/96-register-credential-ref-schema`。

## 2026-12-31 第 2 版（最新の状態。Board bb-e60ljl、送り主 sam-http）

対象 branch: `candidate/96-register-credential-ref-schema`（worktree `repo/cand-96-schema`）。remote に保存済み。

### 実施内容

- 明示の refspec で通常 push した（強制 push なし）。push の前後の `git ls-remote --heads origin` の差は、この branch の 1 行の追加だけ。
- PR #141 を作った（https://github.com/agent-hand/superbash/pull/141 、base `integration/80-06-credential-manager`、READY、本文の先頭は `Refs #96`、Closes は書いていない）。
- この第 2 版の追記（文書だけの commit）を同じ branch へ通常 push した。製品の差分は `7069bec3f04a6640b105d6f0112147a36d9f6b1c` の 2 file のまま。

### 確認できた事実（実測。PR 作成の直後）

- PR #141: state OPEN、isDraft false、mergeable MERGEABLE、mergeStateStatus CLEAN、head `56f16a5`（この追記の前）、checks の報告は 0 件、`closingIssuesReferences` は空。file は `config.rs` +21、`toolconfig.schema.json` +1、この文書。
- issue #96 の Development: GraphQL の `linkedBranches` は空、`gh issue develop --list 96` の出力も空。正式に関連された branch は 1 本も無い。PR #132（base `develop`、head `0a170c1`）の `closingIssuesReferences` も空。
- 重複の検査の既存の場所: `origin/feat/47-registration-with-96`（`a2ea36a`、PR #135、base `integration/80-02-registration`）の `config.rs` の `validate_registration`。`register.credentialRef` の空（`trim` の後）と、toolset の中の重複を拒否する。
- `available: true` の時の `credentialRef`・`submit` の必須: 同じ関数の注釈に「ここでは検査しない（登録の開始の時に断る）」と在る。登録の開始の側の実装の場所は未確認。
- PR #132 の本文の合意: 統合の時は `config.rs` は #47 の `validate_registration` を残し、#96 の `check_credentials` を落とす。

### 未実施・未検証

- 第 1 版の「未実施・未検証」はそのまま（再試験はしていない。bb-e60ljl の指示）。
- この追記の push の後の PR の mergeable は、この文書に書いていない（Board への報告を見ること）。

### 残作業・阻害要因

- merge は Sam が行う。この担当は merge・close をしない。
- 別残件（この候補へは入れない）: `available: true` の時の必須、toolset の中の重複の検査。担当は #47（PR #135）の `validate_registration` と登録の開始の処理。統合の時に #141 の `check_credentials` と `validate_registration` が重なる（空文字の判定は #141 が `== ""`、#47 が `trim().is_empty()`）。
- Development の正式関連: #96 に関連された branch が無いので「維持」する対象が無い。関連を足すかは Board の判断を待つ。
- 次の作業（bb-tjrbvc）: #137 の実測 `b75888f`（末尾 slash 付きの利用の not_registered）の確認と、登録と利用の対象キーの一致。T3 stdin/marker の既存確定作業。

### 再開の手順

1. `gh pr view 141 -R agent-hand/superbash --json headRefOid,mergeable,mergeStateStatus,state` で PR の状態を確かめる。
2. agent-messenger の `check_messages` で Board の返信を読む。
3. #137 は `repo/measure-137`（`.scratch/preserve-96-20261231/` に保全の複製が在る）と PR #140 から確認を始める。試験コードは変えない。
