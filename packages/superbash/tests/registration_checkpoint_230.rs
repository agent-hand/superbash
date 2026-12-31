//! #230: 登録の途中で、登録専用の値だけを保存する口（docs/specs/credential-interface.md 5.4）。
//! 値は全て合成。実 App・実認可・外部への要求は無い。

mod common;
mod reg195_support;

use serde_json::{Value, json};

use common::{is_error, text};
use reg195_support::*;

const MARK: &str = "MARK-CHECKPOINT-230-v5t1";

fn saved() -> Value {
    json!({ "discovery": { "clientSecret": MARK } })
}

fn input_with(registration: Value) -> Value {
    json!({
        "kind": "input",
        "screen": { "title": "続き", "fields": [{ "name": "v", "label": "値", "type": "text", "required": true }] },
        "context": {},
        "registration": registration
    })
}

fn record(st: &Stage, project: &str) -> Option<Value> {
    st.record_bytes(project)
        .map(|b| serde_json::from_slice(&b).unwrap())
}

async fn status_of(c: &Conn) -> Value {
    let r = call(c, "open_settings", json!({})).await;
    sc(&r)["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == TOP)
        .unwrap()["credentialStatus"]
        .clone()
}

/// 途中保存した値は、取消の後も残り、同じ接続元の次の登録だけへ渡る。資格情報としては未登録のまま。
#[tokio::test]
async fn checkpoint_survives_cancel_and_stays_in_its_scope() {
    let st = boot("ckpt230-reuse").await;
    st.set_plan(&json!({ "begin": input_with(saved()) }));
    let a = st.connect(PROJECT).await;
    let r = begin(&a, "t1").await;
    assert!(!is_error(&r), "{}", text(&r));
    assert_eq!(sc(&r)["status"], "input_required", "{}", sc(&r));
    assert!(!result_json(&r).contains(MARK), "結果に出ている");
    assert_eq!(
        record(&st, PROJECT),
        Some(json!({ "registration": saved() }))
    );
    assert_eq!(st.record_mode(PROJECT), Some(0o600));

    let id = sc(&r)["registrationId"].clone();
    let c = call(&a, "register_cancel", json!({ "registrationId": id })).await;
    assert_eq!(sc(&c)["status"], "cancelled");
    assert_eq!(
        record(&st, PROJECT),
        Some(json!({ "registration": saved() }))
    );

    // 未登録として扱う: 設定一覧と通常の実行
    assert_eq!(status_of(&a).await, "unregistered");
    let run = run_normal(&a).await;
    assert!(is_error(&run));
    assert_eq!(sc(&run)["code"], "not_registered", "{}", sc(&run));
    assert!(st.launches(SUB_RUN).is_empty(), "葉を起こした");

    // 次の登録へ existing として渡る。別の接続元へは渡らない
    let b = st.connect("proj-230-other").await;
    for c in [&a, &b] {
        begin(c, "t1").await;
    }
    let begins: Vec<Value> = st
        .launches(SUB_REG)
        .iter()
        .map(|l| serde_json::from_str(l["stdin"].as_str().unwrap()).unwrap())
        .collect();
    assert_eq!(begins.len(), 3);
    assert!(begins[0].get("existing").is_none());
    assert_eq!(begins[1]["existing"], json!({ "registration": saved() }));
    assert!(begins[2].get("existing").is_none(), "別の接続元へ渡った");
    assert!(!st.stderr_text().contains(MARK), "log に出ている");
}

/// 利用中の record では、登録専用の欄だけが替わる。
#[tokio::test]
async fn checkpoint_keeps_the_usable_credential() {
    let st = boot("ckpt230-merge").await;
    st.seed_record(
        PROJECT,
        &json!({ "token": "synth", "registration": { "old": 1 }, "x": [1] }),
    );
    st.set_plan(&json!({ "begin": input_with(saved()) }));
    let c = st.connect(PROJECT).await;
    begin(&c, "t1").await;
    assert_eq!(
        record(&st, PROJECT),
        Some(json!({ "token": "synth", "registration": saved(), "x": [1] }))
    );
    assert_eq!(status_of(&c).await, "registered");
    assert!(!is_error(&run_normal(&c).await));
    let stdin = st.launches(SUB_RUN)[0]["stdin"].to_string();
    assert!(!stdin.contains(MARK), "通常の実行へ渡った");
}

/// 形の違う値・完了や失敗の応答に在る値・保存の失敗では、登録を止め、次の画面へ進まない。
#[tokio::test]
async fn bad_checkpoint_fails_the_registration() {
    let st = boot("ckpt230-bad").await;
    let c = st.connect(PROJECT).await;
    for bad in [
        input_with(json!({})),
        input_with(json!("x")),
        json!({ "kind": "completed", "target": "t1", "credentials": { "token": "synth" }, "registration": saved() }),
    ] {
        st.set_plan(&json!({ "begin": bad }));
        let r = begin(&c, "t1").await;
        assert_eq!(sc(&r)["status"], "failed", "{bad}: {}", sc(&r));
        assert_eq!(record(&st, PROJECT), None, "{bad}");
    }
    // 壊れた record の上には書かない（登録の開始で断る）
    st.seed_record_bytes(PROJECT, b"{broken");
    st.set_plan(&json!({ "begin": input_with(saved()) }));
    assert!(is_error(&begin(&c, "t1").await));
    assert_eq!(st.record_bytes(PROJECT).unwrap(), b"{broken");
}
