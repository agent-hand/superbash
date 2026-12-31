//! #195 共通側: 登録専用値 `registration` の保管と受渡し（仕様 6.4 の T-1〜T-10）。
//! 中継 page の HTML は担当 A。GitHub 固有（T-11〜T-15）と旧 #103 は対象外。
//! 値は全て合成。実 App・実認可・外部への要求は無い。

mod common;
mod reg195_support;

use serde_json::{Value, json};

use common::{is_error, text};
use reg195_support::*;

const MARKER: &str = "MARK-REG195-q8w3-NOT-A-SECRET";
const OTHER_PROJECT: &str = "proj-195-other";
const OTHER_MARKER: &str = "MARK-OTHER-SCOPE-195-k2p9";

fn registration_value() -> Value {
    json!({
        "mark": MARKER,
        "n": 7,
        "nested": { "k": "v" }
    })
}

fn full_record() -> Value {
    json!({
        "token": "synth-token-195",
        "extra": "keep-me",
        "registration": registration_value()
    })
}

fn old_record() -> Value {
    json!({
        "token": "synth-token-old",
        "extra": "legacy"
    })
}

fn stdin_of(launch: &Value) -> Value {
    let raw = launch["stdin"].as_str().unwrap_or("");
    serde_json::from_str(raw).unwrap_or_else(|e| panic!("stdin が JSON で無い: {e}: {raw}"))
}

fn keys_of(v: &Value) -> Vec<String> {
    let mut keys: Vec<String> = v
        .as_object()
        .unwrap_or_else(|| panic!("object で無い: {v}"))
        .keys()
        .cloned()
        .collect();
    keys.sort();
    keys
}

fn reg_launches(st: &Stage) -> Vec<Value> {
    st.launches(SUB_REG)
}

fn begin_request(st: &Stage) -> Value {
    let launches = reg_launches(st);
    let found = launches.into_iter().find(|l| {
        serde_json::from_str::<Value>(l["stdin"].as_str().unwrap_or(""))
            .ok()
            .is_some_and(|v| v["op"] == "begin")
    });
    stdin_of(&found.unwrap_or_else(|| panic!("begin の起動が無い: {:?}", st.launches(SUB_REG))))
}

fn assert_no_token_anywhere(what: &str, request: &Value) {
    let raw = request.to_string();
    assert!(
        !raw.contains("synth-token"),
        "{what}: token が要求にある: {request}"
    );
    assert!(
        request.get("existing").is_none() || {
            let existing = &request["existing"];
            keys_of(existing) == ["registration"] && !existing.to_string().contains("synth-token")
        }
    );
}

fn assert_absent(what: &str, haystack: &str, needle: &str) {
    assert!(
        !haystack.contains(needle),
        "{what}: 目印 `{needle}` が現れた: {haystack}"
    );
}

/// T-1（仕様 6.4 試験条件の表。規則 1「利用の時」、spec 268 行付近の表）。
/// `registration` の在る record で通常の command を実行すると、葉の stdin の
/// `credentials` に `registration` が無く、他の欄は record と同じ。
#[tokio::test]
async fn t1_run_strips_registration_from_stdin() {
    let st = boot("rec195-t1").await;
    st.seed_record(PROJECT, &full_record());
    let conn = st.connect(PROJECT).await;
    let result = run_normal(&conn).await;
    assert!(!is_error(&result), "T-1: 通常実行が誤り: {}", text(&result));
    let launches = st.launches(SUB_RUN);
    assert_eq!(
        launches.len(),
        1,
        "T-1: 通常実行の起動が 1 回で無い: {launches:?}"
    );
    let stdin = stdin_of(&launches[0]);
    assert_eq!(stdin["credentialRef"], CREDENTIAL_REF, "T-1: {stdin}");
    let credentials = &stdin["credentials"];
    assert!(
        credentials.get("registration").is_none(),
        "T-1: credentials に registration が残っている: {credentials}"
    );
    assert_eq!(
        credentials["token"], "synth-token-195",
        "T-1: {credentials}"
    );
    assert_eq!(credentials["extra"], "keep-me", "T-1: {credentials}");
    assert_eq!(
        keys_of(credentials),
        vec!["extra".to_string(), "token".to_string()],
        "T-1: 他の欄が record と違う: {credentials}"
    );
}

/// T-2（仕様 6.4 試験条件の表。旧 record との互換、spec の「registration の無い record」）。
/// stdin は変更の前と同じ `{credentialRef, credentials: record の全体}` の 1 行。
#[tokio::test]
async fn t2_old_record_stdin_is_unchanged() {
    let st = boot("rec195-t2").await;
    let record = old_record();
    st.seed_record(PROJECT, &record);
    let conn = st.connect(PROJECT).await;
    let result = run_normal(&conn).await;
    assert!(!is_error(&result), "T-2: 通常実行が誤り: {}", text(&result));
    let launches = st.launches(SUB_RUN);
    assert_eq!(launches.len(), 1, "T-2: 起動が 1 回で無い");
    let stdin = stdin_of(&launches[0]);
    assert_eq!(
        keys_of(&stdin),
        vec!["credentialRef".to_string(), "credentials".to_string()],
        "T-2: stdin の欄が現行と違う: {stdin}"
    );
    assert_eq!(stdin["credentialRef"], CREDENTIAL_REF, "T-2: {stdin}");
    assert_eq!(
        stdin["credentials"], record,
        "T-2: credentials が record 全体で無い: {stdin}"
    );
    let raw = launches[0]["stdin"].as_str().unwrap();
    assert!(
        raw.ends_with('\n') && raw.matches('\n').count() == 1,
        "T-2: stdin が 1 行で無い: {raw:?}"
    );
}

/// T-3（仕様 6.4 試験条件の表。規則 2「登録の開始」）。
/// `begin` に `existing.registration` が record と同じ値で在る。`existing` の欄はそれだけ。
/// token 等は要求のどこにも無い。
#[tokio::test]
async fn t3_begin_passes_only_existing_registration() {
    let st = boot("rec195-t3").await;
    st.seed_record(PROJECT, &full_record());
    st.set_plan(&json!({
        "begin": {"kind": "failed", "reason": "stop-after-begin"}
    }));
    let conn = st.connect(PROJECT).await;
    let result = begin(&conn, "t1").await;
    let request = begin_request(&st);
    assert_eq!(request["op"], "begin", "T-3: {request}");
    let existing = &request["existing"];
    assert!(
        !existing.is_null(),
        "T-3: existing が無い: {request} 結果={}",
        text(&result)
    );
    assert_eq!(
        keys_of(existing),
        vec!["registration".to_string()],
        "T-3: existing の欄が registration だけではない: {existing}"
    );
    assert_eq!(
        existing["registration"],
        registration_value(),
        "T-3: existing.registration が record と違う: {existing}"
    );
    assert_no_token_anywhere("T-3", &request);
    assert!(
        !request.to_string().contains("keep-me"),
        "T-3: 利用の欄が要求にある: {request}"
    );
}

/// T-4（仕様 6.4 試験条件の表）。record 無しの開始は `op`・`input`・`context` だけ。
#[tokio::test]
async fn t4_begin_without_record_has_only_current_fields() {
    let st = boot("rec195-t4").await;
    st.set_plan(&json!({
        "begin": {"kind": "failed", "reason": "stop-after-begin"}
    }));
    let conn = st.connect(PROJECT).await;
    let _ = begin(&conn, "t1").await;
    let request = begin_request(&st);
    assert_eq!(
        keys_of(&request),
        vec!["context".to_string(), "input".to_string(), "op".to_string()],
        "T-4: 要求の欄が現行と違う: {request}"
    );
    assert!(
        request.get("existing").is_none(),
        "T-4: existing がある: {request}"
    );
    assert_eq!(request["op"], "begin");
    assert_eq!(request["input"]["target"], "t1", "T-4: {request}");
}

/// T-5（仕様 6.4 試験条件の表。旧 record は初回の経路）。`existing` が無い。
#[tokio::test]
async fn t5_old_record_begin_has_no_existing() {
    let st = boot("rec195-t5").await;
    st.seed_record(PROJECT, &old_record());
    st.set_plan(&json!({
        "begin": {"kind": "failed", "reason": "stop-after-begin"}
    }));
    let conn = st.connect(PROJECT).await;
    let _ = begin(&conn, "t1").await;
    let request = begin_request(&st);
    assert!(
        request.get("existing").is_none(),
        "T-5: existing がある: {request}"
    );
    assert_eq!(
        keys_of(&request),
        vec!["context".to_string(), "input".to_string(), "op".to_string()],
        "T-5: 要求の欄が現行と違う: {request}"
    );
}

fn interaction_callback() -> Value {
    json!({
        "kind": "interaction",
        "url": "https://example.test/auth",
        "wait": {"type": "callback"},
        "context": {"step": "after-begin"}
    })
}

fn resume_completed() -> Value {
    json!({
        "kind": "completed",
        "target": "t1",
        "credentials": {"token": "after-resume", "registration": {"mark": "from-leaf"}}
    })
}

/// T-6（仕様 6.4 試験条件の表。規則 2「resume には足さない」）。
/// callback・追加入力・poll の resume 要求に `existing` が無い。
#[tokio::test]
async fn t6_resume_has_no_existing() {
    callback_resume_has_no_existing().await;
    input_resume_has_no_existing().await;
    poll_resume_has_no_existing().await;
}

async fn callback_resume_has_no_existing() {
    let st = boot("rec195-t6-callback").await;
    st.seed_record(PROJECT, &full_record());
    st.set_plan(&json!({
        "begin": interaction_callback(),
        "resume": resume_completed()
    }));
    let conn = st.connect(PROJECT).await;
    let started = begin(&conn, "t1").await;
    assert!(
        !is_error(&started),
        "T-6 callback: begin が誤り: {}",
        text(&started)
    );
    let begin_req = begin_request(&st);
    let state = begin_req["context"]["state"]
        .as_str()
        .unwrap_or_else(|| panic!("T-6: begin の context.state が無い: {begin_req}"))
        .to_string();
    let target = format!(
        "{CALLBACK_ROUTE}?state={}&code=synth-code",
        urlencoding_minimal(&state)
    );
    let page = http_get(st.addr(), &target).await;
    assert_eq!(
        page.status, 200,
        "T-6 callback: HTTP {}: {}",
        page.status, page.body
    );
    let id = sc(&started)["registrationId"]
        .as_str()
        .unwrap_or_else(|| panic!("T-6: registrationId が無い: {}", sc(&started)))
        .to_string();
    let status = call(&conn, "register_status", json!({"registrationId": id})).await;
    let resumes: Vec<Value> = reg_launches(&st)
        .into_iter()
        .filter(|l| stdin_of(l)["op"] == "resume")
        .collect();
    assert_eq!(
        resumes.len(),
        1,
        "T-6 callback: resume が 1 回で無い: {:?}",
        reg_launches(&st)
    );
    let request = stdin_of(&resumes[0]);
    assert!(
        request.get("existing").is_none(),
        "T-6 callback: resume に existing がある: {request} 状態={}",
        text(&status)
    );
    assert!(
        !request.to_string().contains(MARKER) && !request.to_string().contains("synth-token"),
        "T-6 callback: registration か token が resume にある: {request}"
    );
}

async fn input_resume_has_no_existing() {
    let st = boot("rec195-t6-input").await;
    st.seed_record(PROJECT, &full_record());
    st.set_plan(&json!({
        "begin": {
            "kind": "input",
            "screen": {
                "title": "追加入力",
                "fields": [{"name": "note", "label": "メモ", "type": "text", "required": true}]
            },
            "context": {"step": "need-input"}
        },
        "resume": resume_completed()
    }));
    let conn = st.connect(PROJECT).await;
    let started = begin(&conn, "t1").await;
    assert!(
        !is_error(&started),
        "T-6 input: begin が誤り: {}",
        text(&started)
    );
    let id = sc(&started)["registrationId"].as_str().unwrap().to_string();
    let step = sc(&started)["stepId"]
        .as_str()
        .unwrap_or_else(|| panic!("T-6 input: stepId が無い: {}", sc(&started)))
        .to_string();
    let sent = call(
        &conn,
        "register_submit",
        json!({"registrationId": id, "stepId": step, "values": {"note": "n"}}),
    )
    .await;
    let resumes: Vec<Value> = reg_launches(&st)
        .into_iter()
        .filter(|l| stdin_of(l)["op"] == "resume")
        .collect();
    assert_eq!(
        resumes.len(),
        1,
        "T-6 input: resume が 1 回で無い。結果={}",
        text(&sent)
    );
    let request = stdin_of(&resumes[0]);
    assert!(
        request.get("existing").is_none(),
        "T-6 input: resume に existing がある: {request}"
    );
}

async fn poll_resume_has_no_existing() {
    let st = boot("rec195-t6-poll").await;
    st.seed_record(PROJECT, &full_record());
    st.set_plan(&json!({
        "begin": {"kind": "pending", "retryAfterMs": 1000, "context": {"step": "poll"}},
        "resume": resume_completed()
    }));
    let conn = st.connect(PROJECT).await;
    let started = begin(&conn, "t1").await;
    assert!(
        !is_error(&started),
        "T-6 poll: begin が誤り: {}",
        text(&started)
    );
    let id = sc(&started)["registrationId"].as_str().unwrap().to_string();
    // poll の再開は retryAfterMs（製品の下限 1000ms）が過ぎた後の register_status で起きる。
    let mut status = call(&conn, "register_status", json!({"registrationId": id})).await;
    for _ in 0..40 {
        if reg_launches(&st)
            .iter()
            .any(|l| stdin_of(l)["op"] == "resume")
        {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        status = call(&conn, "register_status", json!({"registrationId": id})).await;
    }
    let resumes: Vec<Value> = reg_launches(&st)
        .into_iter()
        .filter(|l| stdin_of(l)["op"] == "resume")
        .collect();
    assert_eq!(
        resumes.len(),
        1,
        "T-6 poll: resume が 1 回で無い。結果={} 起動={:?}",
        text(&status),
        reg_launches(&st)
    );
    let request = stdin_of(&resumes[0]);
    assert!(
        request.get("existing").is_none(),
        "T-6 poll: resume に existing がある: {request}"
    );
}

fn urlencoding_minimal(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// T-7（仕様 6.4 試験条件の表。成功の時の置換）。
/// 同じ接続元キー・同じ最上位 command の 1 file が全体で置き換わる。権限は 0o600。
#[tokio::test]
async fn t7_completed_replaces_whole_record() {
    let st = boot("rec195-t7").await;
    st.seed_record(
        PROJECT,
        &json!({
            "token": "old-token",
            "stale": "must-not-remain",
            "registration": {"mark": "old-reg"}
        }),
    );
    let before_name = st
        .record_path(PROJECT)
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let completed = json!({
        "token": "new-token",
        "registration": {"mark": "new-reg", "n": 1}
    });
    st.set_plan(&json!({
        "begin": {
            "kind": "completed",
            "target": "t1",
            "credentials": completed
        }
    }));
    let conn = st.connect(PROJECT).await;
    let result = begin(&conn, "t1").await;
    assert!(
        !is_error(&result),
        "T-7: completed が誤り: {}",
        text(&result)
    );
    let bytes = st.record_bytes(PROJECT).expect("T-7: record が無い");
    let saved: Value = serde_json::from_slice(&bytes).expect("T-7: 保存が JSON で無い");
    assert_eq!(
        saved, completed,
        "T-7: 前の欄が混ざった、または全体置換で無い: {saved}"
    );
    let raw = String::from_utf8_lossy(&bytes);
    assert!(
        !raw.contains("old-token"),
        "T-7: 前の token が残っている: {raw}"
    );
    assert!(!raw.contains("stale"), "T-7: 前の欄が残っている: {raw}");
    assert!(
        !raw.contains("old-reg"),
        "T-7: 前の registration が残っている: {raw}"
    );
    assert_eq!(
        st.record_mode(PROJECT),
        Some(0o600),
        "T-7: 権限が 0o600 で無い"
    );
    assert_eq!(
        st.record_dir_entries(PROJECT),
        vec![before_name],
        "T-7: file が 1 つのままでは無い"
    );
}

fn bytes_unchanged(st: &Stage, before: &[u8], what: &str) {
    let after = st
        .record_bytes(PROJECT)
        .unwrap_or_else(|| panic!("{what}: record が消えた"));
    assert_eq!(after, before, "{what}: record の bytes が変わった");
}

/// T-8（仕様 6.4 試験条件の表。取消・失敗・期限切れの行）。
/// `failed`・取消・target 不一致・保存の失敗で既存 record の bytes が変わらない。
/// `holds_secret` は password 型の入力 step で受けた値を `completed.credentials` に入れる合成で起こす。
/// 期限切れは、この file では試験にしていない（未達）: 登録の期限は 10 分の固定値（src/mcp/registration.rs の
/// `DEFAULT_TTL`）で、変える入口 `with_registration_ttl` は `pub(crate)` なので、正式 binary を外から使う
/// 試験では短時間に起こせない。
/// 保存の失敗は `block_store_temp` で起こす（scope dir の権限を落とす方法は、製品が書く前に 0o700 に
/// 直すので使えない）。
#[tokio::test]
async fn t8_failure_paths_keep_record_bytes() {
    failed_keeps_bytes().await;
    cancel_keeps_bytes().await;
    target_mismatch_keeps_bytes().await;
    store_failure_keeps_bytes().await;
    holds_secret_keeps_bytes().await;
}

async fn failed_keeps_bytes() {
    let st = boot("rec195-t8-failed").await;
    let record = full_record();
    st.seed_record(PROJECT, &record);
    let before = st.record_bytes(PROJECT).unwrap();
    st.set_plan(&json!({"begin": {"kind": "failed", "reason": "synth-fail"}}));
    let conn = st.connect(PROJECT).await;
    let result = begin(&conn, "t1").await;
    assert!(
        is_error(&result) || sc(&result)["status"] == "failed",
        "T-8 failed: 失敗に見えない: {} {}",
        text(&result),
        sc(&result)
    );
    bytes_unchanged(&st, &before, "T-8 failed");
}

async fn cancel_keeps_bytes() {
    let st = boot("rec195-t8-cancel").await;
    st.seed_record(PROJECT, &full_record());
    let before = st.record_bytes(PROJECT).unwrap();
    st.set_plan(&json!({"begin": interaction_callback()}));
    let conn = st.connect(PROJECT).await;
    let started = begin(&conn, "t1").await;
    assert!(
        !is_error(&started),
        "T-8 cancel: begin が誤り: {}",
        text(&started)
    );
    let id = sc(&started)["registrationId"].as_str().unwrap().to_string();
    let cancelled = call(&conn, "register_cancel", json!({"registrationId": id})).await;
    assert!(
        !is_error(&cancelled) && sc(&cancelled)["status"] == "cancelled",
        "T-8 cancel: cancelled で無い: {} {}",
        text(&cancelled),
        sc(&cancelled)
    );
    bytes_unchanged(&st, &before, "T-8 cancel");
    assert_eq!(
        reg_launches(&st).len(),
        1,
        "T-8 cancel: 取消の後に葉が起きた"
    );
}

async fn target_mismatch_keeps_bytes() {
    let st = boot("rec195-t8-mismatch").await;
    st.seed_record(PROJECT, &full_record());
    let before = st.record_bytes(PROJECT).unwrap();
    st.set_plan(&json!({
        "begin": {
            "kind": "completed",
            "target": "other-target",
            "credentials": {"token": "should-not-store", "registration": {"mark": "nope"}}
        }
    }));
    let conn = st.connect(PROJECT).await;
    let result = begin(&conn, "t1").await;
    // 失敗の終端は既存試験（register_v12_state.rs の 273 行）と同じ `status: failed`。isError の形も失敗として受ける。
    assert!(
        is_error(&result) || sc(&result)["status"] == "failed",
        "T-8 mismatch: 失敗していない: {} {}",
        text(&result),
        sc(&result)
    );
    bytes_unchanged(&st, &before, "T-8 mismatch");
    let after = st.record_bytes(PROJECT).unwrap();
    let raw = String::from_utf8_lossy(&after);
    assert!(
        !raw.contains("should-not-store"),
        "T-8 mismatch: 新しい credentials が書かれた: {raw}"
    );
}

/// `holds_secret`: password 型の欄で受けた値をそのまま `credentials` に入れた `completed` は登録失敗で、保存しない。
async fn holds_secret_keeps_bytes() {
    const PW: &str = "SYNTH-PW-195-4be1c9";
    let st = boot("rec195-t8-secret").await;
    st.seed_record(PROJECT, &full_record());
    let before = st.record_bytes(PROJECT).unwrap();
    st.set_plan(&json!({
        "begin": {
            "kind": "input",
            "screen": {
                "title": "追加入力",
                "fields": [{"name": "pw", "label": "password", "type": "password", "required": true}]
            },
            "context": {"step": "need-pw"}
        },
        "resume": {
            "kind": "completed",
            "target": "t1",
            "credentials": {"token": PW, "registration": {"mark": "nope"}}
        }
    }));
    let conn = st.connect(PROJECT).await;
    let started = begin(&conn, "t1").await;
    assert!(
        !is_error(&started),
        "T-8 secret: begin が誤り: {}",
        text(&started)
    );
    let id = sc(&started)["registrationId"].as_str().unwrap().to_string();
    let step = sc(&started)["stepId"]
        .as_str()
        .unwrap_or_else(|| panic!("T-8 secret: stepId が無い: {}", sc(&started)))
        .to_string();
    let sent = call(
        &conn,
        "register_submit",
        json!({"registrationId": id, "stepId": step, "values": {"pw": PW}}),
    )
    .await;
    let resumes = reg_launches(&st)
        .into_iter()
        .filter(|l| stdin_of(l)["op"] == "resume")
        .count();
    assert_eq!(
        resumes,
        1,
        "T-8 secret: resume が 1 回で無い: {}",
        text(&sent)
    );
    assert_eq!(
        sc(&sent)["status"],
        "failed",
        "T-8 secret: status が failed で無い: {} {}",
        text(&sent),
        sc(&sent)
    );
    bytes_unchanged(&st, &before, "T-8 secret");
    assert!(
        !result_json(&sent).contains(PW),
        "T-8 secret: 結果に合成の password がある"
    );
}

/// 保存の失敗の合成（外から置く file だけで起こす。製品・既存 file は変えない）。
/// 製品は一時 file を scope dir の `.tmp-<server の pid>-<連番>`（連番は 1 から）に `create_new` で作る
/// （src/credential.rs の `store_project`・`write_temp`）。同じ名前の directory を先に置くと一時 file の
/// 作成が失敗し、`rename` の前で保存が止まる。既存 record の file には触れない。
/// server の pid は、この試験 process の子の全て（並列の他の test の server を含む）を候補にする。
fn block_store_temp(st: &Stage, project: &str) -> Vec<String> {
    let out = std::process::Command::new("pgrep")
        .args(["-P", &std::process::id().to_string()])
        .output()
        .expect("pgrep を実行できない");
    let pids: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .map(str::to_string)
        .collect();
    assert!(!pids.is_empty(), "server の pid の候補が無い");
    let dir = st.record_path(project).parent().unwrap().to_path_buf();
    let mut names = Vec::new();
    for pid in &pids {
        for seq in 1..=16 {
            let name = format!(".tmp-{pid}-{seq}");
            std::fs::create_dir(dir.join(&name)).unwrap();
            names.push(name);
        }
    }
    names
}

async fn store_failure_keeps_bytes() {
    let st = boot("rec195-t8-store").await;
    st.seed_record(PROJECT, &full_record());
    let before = st.record_bytes(PROJECT).unwrap();
    let blockers = block_store_temp(&st, PROJECT);
    st.set_plan(&json!({
        "begin": {
            "kind": "completed",
            "target": "t1",
            "credentials": {"token": "should-not-store-2", "registration": {"mark": "nope"}}
        }
    }));
    let conn = st.connect(PROJECT).await;
    let result = begin(&conn, "t1").await;
    // 保存の失敗の終端は既存の credential_manager.rs の T-41 と同じ（status=failed・code=store_failed）。
    assert_eq!(
        sc(&result)["status"],
        "failed",
        "T-8 store: status が failed で無い: {} {}",
        text(&result),
        sc(&result)
    );
    assert_eq!(
        sc(&result)["code"],
        "store_failed",
        "T-8 store: code が store_failed で無い: {}",
        sc(&result)
    );
    assert_eq!(
        reg_launches(&st).len(),
        1,
        "T-8 store: 登録コマンドは 1 回起きる"
    );
    bytes_unchanged(&st, &before, "T-8 store");
    assert!(
        !result_json(&result).contains("should-not-store-2"),
        "T-8 store: 結果に合成の値がある"
    );
    // 途中の file が残らない: dir の中は record と、試験が置いた directory だけ。
    let mut expect = blockers;
    expect.push(
        st.record_path(PROJECT)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned(),
    );
    expect.sort();
    assert_eq!(
        st.record_dir_entries(PROJECT),
        expect,
        "T-8 store: 途中の file が残った"
    );
}

/// T-9（仕様 6.4 試験条件の表、および secret の非露出の行）。
/// 目印は begin の stdin の要求には在ってよい。それ以外（MCP 結果、通常実行の argv・env・stdin、
/// 登録の葉の argv・env、本体 stderr、callback page の HTML）には出ない。
#[tokio::test]
async fn t9_registration_marker_is_not_exposed() {
    let st = boot("rec195-t9").await;
    st.seed_record(PROJECT, &full_record());
    st.set_plan(&json!({
        "begin": interaction_callback(),
        "resume": {
            "kind": "completed",
            "target": "t1",
            "credentials": {"token": "after", "registration": registration_value()}
        },
        "stderr": "leaf-stderr-without-marker"
    }));
    let conn = st.connect(PROJECT).await;
    let ran = run_normal(&conn).await;
    let started = begin(&conn, "t1").await;
    let begin_req = begin_request(&st);
    let state = begin_req["context"]["state"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let page = if state.is_empty() {
        None
    } else {
        let target = format!(
            "{CALLBACK_ROUTE}?state={}&code=synth",
            urlencoding_minimal(&state)
        );
        Some(http_get(st.addr(), &target).await)
    };
    let id = sc(&started)["registrationId"].as_str().map(str::to_string);
    let status = if let Some(id) = &id {
        Some(call(&conn, "register_status", json!({"registrationId": id})).await)
    } else {
        None
    };

    assert!(
        begin_req["existing"]["registration"]
            .to_string()
            .contains(MARKER),
        "T-9: 目印が begin の existing.registration に無い（非露出の確認が成立しない）: {begin_req}"
    );

    for (what, body) in [
        ("通常実行の結果", result_json(&ran)),
        ("開始の結果", result_json(&started)),
    ] {
        assert_absent(&format!("T-9 {what}"), &body, MARKER);
    }
    if let Some(status) = &status {
        assert_absent("T-9 status の結果", &result_json(status), MARKER);
    }
    for launch in st.launches(SUB_RUN) {
        assert_absent("T-9 通常実行 argv", &launch["argv"].to_string(), MARKER);
        assert_absent("T-9 通常実行 env", &launch["env"].to_string(), MARKER);
        assert_absent(
            "T-9 通常実行 stdin",
            launch["stdin"].as_str().unwrap_or(""),
            MARKER,
        );
    }
    for launch in reg_launches(&st) {
        assert_absent("T-9 登録 argv", &launch["argv"].to_string(), MARKER);
        assert_absent("T-9 登録 env", &launch["env"].to_string(), MARKER);
        let req = stdin_of(&launch);
        if req["op"] != "begin" {
            assert_absent(
                "T-9 resume stdin",
                launch["stdin"].as_str().unwrap_or(""),
                MARKER,
            );
        }
    }
    assert_absent("T-9 stderr", &st.stderr_text(), MARKER);
    if let Some(page) = &page {
        assert_absent("T-9 callback HTML", &page.body, MARKER);
        assert_absent("T-9 callback 応答全体", &page.all, MARKER);
    }
}

/// T-10（仕様 6.4 試験条件の表、および「record 無し以外の読取りの失敗」）。
/// 壊れた record で開始は失敗、葉は 0 回、file の bytes は変わらない。
#[tokio::test]
async fn t10_corrupt_record_blocks_begin() {
    let st = boot("rec195-t10").await;
    let broken = b"not-json-{";
    st.seed_record_bytes(PROJECT, broken);
    st.set_plan(&json!({
        "begin": {"kind": "completed", "target": "t1", "credentials": {"token": "x", "registration": {"a": 1}}}
    }));
    let conn = st.connect(PROJECT).await;
    let result = begin(&conn, "t1").await;
    assert!(
        is_error(&result) || sc(&result)["status"] == "failed",
        "T-10: 開始が失敗していない: {} {}",
        text(&result),
        sc(&result)
    );
    assert_eq!(
        st.launch_count(),
        0,
        "T-10: 葉が起きた: {:?}",
        st.launches(SUB_REG)
    );
    assert_eq!(
        st.record_bytes(PROJECT).as_deref(),
        Some(broken.as_slice()),
        "T-10: bytes が変わった"
    );
}

/// 規則の表「同じキー」（仕様 6.4）。別の接続元キーの `registration` は渡らない。
#[tokio::test]
async fn other_scope_registration_is_not_passed() {
    let st = boot("rec195-other-scope").await;
    st.seed_record(PROJECT, &full_record());
    st.seed_record(
        OTHER_PROJECT,
        &json!({"token": "other-token", "registration": {"mark": OTHER_MARKER}}),
    );
    st.set_plan(&json!({"begin": {"kind": "failed", "reason": "stop"}}));
    let conn = st.connect(PROJECT).await;
    let _ = run_normal(&conn).await;
    let _ = begin(&conn, "t1").await;
    let dumped = format!("{:?}{:?}", st.launches(SUB_RUN), st.launches(SUB_REG));
    assert_absent("別接続元", &dumped, OTHER_MARKER);
    assert_absent("別接続元 token", &dumped, "other-token");
    let other = st.record_bytes(OTHER_PROJECT).unwrap();
    assert!(String::from_utf8_lossy(&other).contains(OTHER_MARKER));
}
