# #96 register.credentialRef の schema/config の独立候補 引継ぎ

## 2026-12-31 第 1 版（最新の状態。Board bb-tjrbvc・bb-td154b・bb-vki3x5、送り主 sam-http）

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
