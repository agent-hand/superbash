//! #82 の独立試験のうち、crate の内側でしか観測できない物を置く場所（Board 指示 bb-jxr481）。
//!
//! 試験の本体は #82 が書く。#47 が用意する接点は次の通りで、どれも `#[cfg(test)]` の中だけにあり、
//! 公開 API・feature・env・CLI は足していない。
//!
//! - `crate::credential::CredentialManager::put_calls(&self) -> usize`
//!   その manager（と `Clone`）で `put` が呼ばれた回数。成否を問わず数える。
//! - この module は `server.rs` の子なので、`use super::*;` で `SuperbashServer` の
//!   `submit` / `status` / `cancel`、`Caller`、`code` などの private な物へ届く。
//! - `submit` の引数 `callback_url` に `None` を渡すと、callbackUrl の欠落を作れる。
//! - step の上限は `SuperbashServer::with_step_timeout`（T-30 の時間切れ）。
//! - `SuperbashServer::with_registration_ttl(self, ttl) -> Self`（共有の前にだけ効く）と
//!   `SuperbashServer::advance_registration_clock(&self, by)`（T-55 の期限）。
//!   clock は登録処理の記録が見る時刻だけを進める。通常 build の既定値（ttl 10 分）は変えない。
