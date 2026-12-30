//! 期限と callback 設定の独立試験（Issue #95）。
//! 仕様 `docs/specs/credential-interface.md`（#89 第 12 版。commit 41a857d）8.3 の T-22・T-25・T-26 に対応する。
//! HTTP の結合試験（`registration_events.rs`）とは分け、実時間を待たない内部の fixture で確かめる。
//!
//! fixture 契約（Sam の指示 `bb-crfs2l`）:
//! - 製品の公開 CLI・環境変数は増やさない。登録の状態機械と event の内部 constructor へ、
//!   試験専用の時計・期限・callback 設定（明示の `None`）を入れる。
//! - 下の `RegistrationTestConfig` と `RegistrationFixture` は、試験の側が求める形である。
//!   製品（#47・#50）の型の名前と形が決まったら、`fixture()` の中だけを製品の constructor に繋ぐ。
//! - 期限の値（`TTL`）は試験が入れる値で、製品の既定値では無い（既定値は #88 の実証で決める。仕様 8.4）。
//!
//! 現状: 製品の内部 constructor が無いので、`fixture()` は理由を示して panic し、3 件とも Red である。
//! 期待条件は書いてあるが、製品の上では 1 度も実行されていない。

#![allow(dead_code)]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};

const CALLBACK_URL: &str = "http://127.0.0.1:1/credential/callback";
const I0_URL: &str = "http://127.0.0.1:1/i0/authorize";
const CODE: &str = "synthetic-code-b81f02";
const TOKEN: &str = "synthetic-token-63ad5e";
/// 試験が入れる期限。実時間では待たず、`advance` で進める。
const TTL: Duration = Duration::from_secs(600);

/// 試験専用の設定。製品の内部 constructor が受ける物。
pub struct RegistrationTestConfig {
    /// 登録処理の期限。開始の時刻から数える。
    pub ttl: Duration,
    /// `begin` の `StartContext.callbackUrl` に渡す URL。`None` は「渡さない」を明示する。
    pub callback_url: Option<String>,
}

/// 合成の登録コマンド。stdin の `RegistrationRequest` を受け、`RegistrationStep` を返す。
pub type Leaf = Box<dyn FnMut(&Value) -> Value + Send>;

/// 試験が製品の登録の状態機械に求める操作。時計は fixture が持ち、`advance` だけで進む。
pub trait RegistrationFixture {
    /// 登録処理を 1 つ始める（`register_submit` の最初の呼出しに当たる）。返り値は `structuredContent`。
    fn begin(&mut self) -> Value;
    /// `register_status` に当たる。返り値は `structuredContent`。
    fn status(&mut self, registration_id: &str) -> Value;
    /// callback の受領に当たる。
    fn callback(&mut self, state: &str, code: &str);
    /// 試験の時計を進める。実時間は待たない。
    fn advance(&mut self, by: Duration);
    /// 資格情報の保管（`put`）が呼ばれた回数。
    fn puts(&self) -> usize;
}

/// 製品の内部 constructor への接続点。#47・#50 の実装の後に、この中だけを書き換える。
fn fixture(_config: RegistrationTestConfig, _leaf: Leaf) -> Box<dyn RegistrationFixture> {
    panic!(
        "Red: 登録の状態機械の内部 constructor（試験専用の時計・期限・callback 設定を受ける物）が製品に無い。#47・#50 の実装の後に fixture() を繋ぐ"
    )
}

type Seen = Arc<Mutex<Vec<Value>>>;

/// callback 型の合成の登録コマンド。受けた要求を `Seen` に残す。
fn callback_leaf() -> (Leaf, Seen) {
    let seen: Seen = Arc::default();
    let log = seen.clone();
    let leaf: Leaf = Box::new(move |req: &Value| {
        log.lock().unwrap().push(req.clone());
        if req["op"] == "begin" {
            json!({ "kind": "interaction", "url": I0_URL, "wait": { "type": "callback" }, "context": {} })
        } else {
            json!({ "kind": "completed", "target": "t1", "credentials": { "secret": TOKEN } })
        }
    });
    (leaf, seen)
}

fn launches(seen: &Seen) -> usize {
    seen.lock().unwrap().len()
}

fn status(r: &Value) -> &str {
    r["status"].as_str().unwrap_or("")
}

fn id_of(r: &Value) -> String {
    r["registrationId"]
        .as_str()
        .unwrap_or_else(|| panic!("registrationId が無い: {r}"))
        .to_string()
}

/// `begin` で Server が渡した state。
fn begin_state(seen: &Seen) -> String {
    let seen = seen.lock().unwrap();
    seen[0]["context"]["state"]
        .as_str()
        .unwrap_or_else(|| panic!("begin の StartContext に state が無い: {}", seen[0]))
        .to_string()
}

fn with_callback() -> RegistrationTestConfig {
    RegistrationTestConfig {
        ttl: TTL,
        callback_url: Some(CALLBACK_URL.to_string()),
    }
}

/// T-22: 期限を過ぎてからの callback の後は `expired`。登録コマンドは起きず、`put` は呼ばれない。
#[test]
fn callback_after_expiry_is_expired_t22() {
    let (leaf, seen) = callback_leaf();
    let mut f = fixture(with_callback(), leaf);
    let r = f.begin();
    assert_eq!(status(&r), "waiting", "T-22: {r}");
    let id = id_of(&r);
    let state = begin_state(&seen);

    f.advance(TTL + Duration::from_secs(1));
    f.callback(&state, CODE);
    let r = f.status(&id);
    assert_eq!(status(&r), "expired", "T-22: {r}");
    assert_eq!(launches(&seen), 1, "T-22: 期限の後に登録コマンドが起きた");
    assert_eq!(f.puts(), 0, "T-22: put が呼ばれた");
    let text = r.to_string();
    for needle in [CODE, TOKEN, state.as_str()] {
        assert!(!text.contains(needle), "T-22: {needle} が出ている: {text}");
    }
}

/// T-25: callback が来ないまま期限まで照会を繰り返すと、待機中の後に `expired`。成功にならない。
#[test]
fn status_until_expiry_is_expired_t25() {
    let (leaf, seen) = callback_leaf();
    let mut f = fixture(with_callback(), leaf);
    let r = f.begin();
    assert_eq!(status(&r), "waiting", "T-25: {r}");
    let id = id_of(&r);

    f.advance(TTL - Duration::from_secs(1));
    let r = f.status(&id);
    assert_eq!(status(&r), "waiting", "T-25: 期限の前: {r}");

    f.advance(Duration::from_secs(2));
    for _ in 0..2 {
        let r = f.status(&id);
        assert_eq!(status(&r), "expired", "T-25: 期限の後: {r}");
    }
    assert_eq!(launches(&seen), 1, "T-25: 登録コマンドが起きた");
    assert_eq!(f.puts(), 0, "T-25: put が呼ばれた");
}

/// T-26: callback URL を渡していない登録処理で、登録コマンドが `wait: callback` を返すと `failed`。
#[test]
fn callback_wait_without_callback_url_fails_t26() {
    let (leaf, seen) = callback_leaf();
    let config = RegistrationTestConfig {
        ttl: TTL,
        callback_url: None,
    };
    let mut f = fixture(config, leaf);
    let r = f.begin();
    assert_eq!(status(&r), "failed", "T-26: {r}");
    assert!(
        r["action"].is_null(),
        "T-26: 失敗の結果に action がある: {r}"
    );
    assert_eq!(launches(&seen), 1, "T-26: begin が 1 回で無い");
    let first = seen.lock().unwrap()[0].clone();
    assert!(
        first["context"]["callbackUrl"].is_null(),
        "T-26: callbackUrl を渡している: {first}"
    );
    assert_eq!(f.puts(), 0, "T-26: put が呼ばれた");
}
