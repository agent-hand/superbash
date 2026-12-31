//! #195 共通 I/F の独立試験（form の中継 page）。
//! 仕様: `.scratch/spec-195-github-app-manifest-registration.md` の 3.2 節・3.3 節と、6.4 節 T-9 のうち
//! 中継 page・callback page の HTML への非露出。正式の binary への合成の HTTP と MCP の結果だけで観測し、
//! 製品の中の型には依らない。実 App・実認可・外部への要求は無い。
//! assert にしていない物: 期限切れ（長い待ちが要る）、`fields` の合計の上限値（仕様で未定）、
//! GET 以外の method（仕様に無い）、実 Host が id を model へ展開しない事（別受入）。

mod common;
mod reg195_support;

use std::time::Duration;

use common::{is_error, text};
use reg195_support::*;
use rmcp::model::CallToolResult;
use serde_json::{Value, json};

const LEAF_ORIGIN: &str = "https://provider.example.invalid";
const LEAF_URL: &str = "https://provider.example.invalid/apps/new?from=leaf-195";
const LEAF_URL_NEXT: &str = "https://provider.example.invalid/apps/next?from=leaf-next-195";
const FIELD_MARK: &str = "MARK-FIELDS-195-9f2e";
const SYNTH_CODE: &str = "synth-code-195";
const UNKNOWN_ID: &str = "0123456789abcdef0123456789abcdef";

fn interaction(url: &str, post: Option<Value>) -> Value {
    let mut v = json!({
        "kind": "interaction",
        "url": url,
        "wait": { "type": "callback" },
        "context": { "phase": "relay195" }
    });
    if let Some(p) = post {
        v["post"] = p;
    }
    v
}

fn fields(pairs: &[(&str, &str)]) -> Value {
    let mut m = serde_json::Map::new();
    for (k, v) in pairs {
        m.insert((*k).to_string(), json!(v));
    }
    json!({ "fields": Value::Object(m) })
}

fn post_plan() -> Value {
    json!({ "begin": interaction(LEAF_URL, Some(fields(&[("manifest", FIELD_MARK)]))) })
}

/// 直近の `begin` の要求（登録コマンドの stdin）。
fn last_begin_request(st: &Stage) -> Value {
    let rows = st.launches(SUB_REG);
    rows.iter()
        .rev()
        .filter_map(|r| r["stdin"].as_str())
        .filter_map(|s| serde_json::from_str::<Value>(s.trim()).ok())
        .find(|v| v["op"] == "begin")
        .unwrap_or_else(|| panic!("begin の記録が無い: {rows:?}"))
}

fn ctx(req: &Value, key: &str) -> String {
    req["context"][key]
        .as_str()
        .or_else(|| req["start"][key].as_str())
        .unwrap_or_else(|| panic!("{key} が begin の要求に無い: {req}"))
        .to_string()
}

fn origin_of(url: &str) -> String {
    let (scheme, rest) = if let Some(r) = url.strip_prefix("https://") {
        ("https", r)
    } else if let Some(r) = url.strip_prefix("http://") {
        ("http", r)
    } else {
        panic!("origin を取れない: {url}");
    };
    let auth = rest.split(['/', '?', '#']).next().unwrap_or("");
    format!("{scheme}://{auth}")
}

/// `action.url` が `<callback URL の origin>/credential/form/<id>` の形である事を確かめ、id を返す。
fn relay_id(action: &str, callback_url: &str) -> String {
    let prefix = format!("{}{FORM_ROUTE_PREFIX}", origin_of(callback_url));
    assert!(
        action.starts_with(&prefix),
        "action.url が中継 URL で無い: {action} （期待の前置き {prefix}）"
    );
    let id = &action[prefix.len()..];
    assert!(
        !id.is_empty() && !id.contains('/') && !id.contains('?') && !id.contains('#'),
        "path が /credential/form/<id> の形で無い: {action}"
    );
    assert!(
        id.len() >= 22,
        "id が 128 bit 以上の乱数を表せる長さで無い（base64url で最小 22 文字）: {id}"
    );
    id.to_string()
}

fn assert_waiting(r: &CallToolResult) {
    assert!(!is_error(r), "登録が誤り: {}", result_json(r));
    assert_eq!(sc(r)["status"], "waiting", "待機中で無い: {}", sc(r));
}

struct Open {
    r: CallToolResult,
    id: String,
    state: String,
    reg_id: String,
}

/// plan を決めた後に登録を 1 回開始し、中継 URL の id・state・登録 ID を取る。
async fn open(st: &Stage, c: &Conn) -> Open {
    let r = begin(c, "t1").await;
    assert_waiting(&r);
    let req = last_begin_request(st);
    let callback = ctx(&req, "callbackUrl");
    let state = ctx(&req, "state");
    let action = action_url(&r).unwrap_or_else(|| panic!("action.url が無い: {}", sc(&r)));
    let id = relay_id(&action, &callback);
    assert_ne!(id, state, "id が state と同じ");
    let reg_id = sc(&r)["registrationId"]
        .as_str()
        .unwrap_or_else(|| panic!("registrationId が無い: {}", sc(&r)))
        .to_string();
    Open {
        r,
        id,
        state,
        reg_id,
    }
}

async fn status(c: &Conn, reg_id: &str) -> CallToolResult {
    call(c, "register_status", json!({ "registrationId": reg_id })).await
}

async fn cancel(c: &Conn, reg_id: &str) {
    let r = call(c, "register_cancel", json!({ "registrationId": reg_id })).await;
    assert!(!is_error(&r), "register_cancel: {}", result_json(&r));
    assert_eq!(sc(&r)["status"], "cancelled", "取消にならない: {}", sc(&r));
}

/// callback の後、`register_status` で再開を進め、葉の次の起動が済んだ後の結果を返す。
async fn drive(st: &Stage, c: &Conn, reg_id: &str, before: usize) -> CallToolResult {
    let mut r = status(c, reg_id).await;
    for _ in 0..100 {
        if st.launch_count() > before && sc(&r)["status"] != "running" {
            return status(c, reg_id).await;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
        r = status(c, reg_id).await;
    }
    panic!("再開の葉が起きない: {}", result_json(&r));
}

fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn callback_target(state: &str) -> String {
    format!("{CALLBACK_ROUTE}?state={}&code={SYNTH_CODE}", encode(state))
}

fn form_target(id: &str) -> String {
    format!("{FORM_ROUTE_PREFIX}{id}")
}

fn apos() -> String {
    char::from(39u8).to_string()
}

/// 属性の引用符を外して小文字にした HTML（`method=post` 等を引用符の種類に依らず探す為）。
fn norm(html: &str) -> String {
    html.replace('"', "")
        .replace(&apos(), "")
        .to_ascii_lowercase()
}

fn unescape(html: &str) -> String {
    let mut s = html.to_string();
    let q = '"'.to_string();
    let a = apos();
    for e in ["&quot;", "&#34;", "&#x22;", "&#X22;"] {
        s = s.replace(e, &q);
    }
    for e in ["&#39;", "&apos;", "&#x27;", "&#X27;"] {
        s = s.replace(e, &a);
    }
    for e in ["&lt;", "&#60;", "&#x3c;", "&#x3C;"] {
        s = s.replace(e, "<");
    }
    for e in ["&gt;", "&#62;", "&#x3e;", "&#x3E;"] {
        s = s.replace(e, ">");
    }
    for e in ["&amp;", "&#38;", "&#x26;"] {
        s = s.replace(e, "&");
    }
    s
}

/// 結果の全体から `action.url` だけを除く（id が在ってよい唯一の所）。
fn strip_action_url(v: &mut Value) {
    match v {
        Value::Object(m) => {
            if let Some(Value::Object(a)) = m.get_mut("action") {
                a.remove("url");
            }
            for (_, child) in m.iter_mut() {
                strip_action_url(child);
            }
        }
        Value::Array(items) => {
            for child in items.iter_mut() {
                strip_action_url(child);
            }
        }
        _ => {}
    }
}

/// MCP の結果のうち、`structuredContent.action.url` 以外の所に needle が無い。
fn assert_result_hides(what: &str, r: &CallToolResult, needles: &[(&str, &str)]) {
    let body = text(r);
    let mut whole: Value = serde_json::from_str(&result_json(r)).unwrap();
    strip_action_url(&mut whole);
    let rest = whole.to_string();
    for (label, needle) in needles {
        assert!(
            !body.contains(needle),
            "{what}: 結果の本文（content の text）に {label} が出ている: {body}"
        );
        assert!(
            !rest.contains(needle),
            "{what}: 結果の action.url 以外に {label} が出ている: {rest}"
        );
    }
}

/// 仕様 3.2「中継 URL への差し替え」と 3.3 の表「state との関係」。
/// `post` が在ると `action.url` は callback URL と同じ origin の `/credential/form/<id>` で、葉の url では無い。
/// id は state と別の値で、128 bit 以上を表せる長さ。2 回の登録で違う。
#[tokio::test]
async fn post_replaces_action_url_with_one_shot_id() {
    let st = boot("relay195-url").await;
    st.set_plan(&post_plan());
    let c = st.connect(PROJECT).await;

    let first = open(&st, &c).await;
    assert_ne!(action_url(&first.r).as_deref(), Some(LEAF_URL));
    cancel(&c, &first.reg_id).await;

    let second = open(&st, &c).await;
    assert_ne!(first.id, second.id, "2 回の登録で id が同じ");
    assert_ne!(
        first.id, second.state,
        "1 回目の id が 2 回目の state と同じ"
    );
    assert_ne!(first.reg_id, second.reg_id);
    cancel(&c, &second.reg_id).await;

    let _ = c.cancel().await;
    st.server.stop().await;
}

/// 仕様 3.2「GET /credential/form/<id>」。最初の 1 回は 200 で、`<form method="post" action="<葉の url>">` と
/// hidden の欄（fields の名前と値）と送信ボタン 1 つ。script による自動送信は無い。
#[tokio::test]
async fn first_get_returns_fixed_form_without_script() {
    let st = boot("relay195-get").await;
    st.set_plan(&post_plan());
    let c = st.connect(PROJECT).await;
    let o = open(&st, &c).await;

    let raw = http_get(st.addr(), &form_target(&o.id)).await;
    assert_eq!(raw.status, 200, "{} / {}", raw.head, raw.body);
    let n = norm(&raw.body);
    assert_eq!(
        n.matches("<form").count(),
        1,
        "form が 1 つで無い: {}",
        raw.body
    );
    assert!(
        n.contains("method=post"),
        "method=post が無い: {}",
        raw.body
    );
    assert!(
        n.contains(&format!("action={LEAF_URL}")),
        "action が葉の url で無い: {}",
        raw.body
    );
    assert_eq!(
        n.matches("type=hidden").count(),
        1,
        "hidden の欄が 1 つで無い: {}",
        raw.body
    );
    assert!(
        n.contains("name=manifest"),
        "hidden の名前が無い: {}",
        raw.body
    );
    assert!(
        n.contains(&format!("value={}", FIELD_MARK.to_ascii_lowercase())),
        "hidden の値が無い: {}",
        raw.body
    );
    let typed = n.matches("type=submit").count();
    let buttons = n.matches("<button").count();
    assert!(
        typed == 1 || (typed == 0 && buttons == 1 && !n.contains("type=button")),
        "送信ボタンが 1 つで無い: {}",
        raw.body
    );
    assert!(!n.contains("<script"), "script がある: {}", raw.body);

    let _ = c.cancel().await;
    st.server.stop().await;
}

/// 仕様 3.2「値の HTML escape」。欄の名前・値と url の `" < > & '` は生のまま出ず、escape されて 3 か所に在る。
#[tokio::test]
async fn form_html_escapes_name_value_and_url() {
    let q = '"'.to_string();
    let a = apos();
    let token = format!("XQ{q}<>&{a}ZQ");
    let url = format!("{LEAF_ORIGIN}/new?q={token}");
    let name = format!("n{token}");
    let value = format!("v{token}");
    let st = boot("relay195-esc").await;
    st.set_plan(&json!({ "begin": interaction(&url, Some(fields(&[(&name, &value)]))) }));
    let c = st.connect(PROJECT).await;
    let o = open(&st, &c).await;

    let raw = http_get(st.addr(), &form_target(&o.id)).await;
    assert_eq!(raw.status, 200, "{} / {}", raw.head, raw.body);
    for bad in [
        token.clone(),
        format!("XQ{q}"),
        "<>".to_string(),
        ">&".to_string(),
        format!("&{a}"),
        format!("{a}ZQ"),
    ] {
        assert!(
            !raw.body.contains(&bad),
            "生の特殊文字（{bad}）が HTML に出ている: {}",
            raw.body
        );
    }
    assert!(
        unescape(&raw.body).matches(&token).count() >= 3,
        "escape を戻した時に、名前・値・url の 3 か所が揃わない: {}",
        raw.body
    );

    let _ = c.cancel().await;
    st.server.stop().await;
}

/// 仕様 3.2「header」と 3.3 の表「非露出」「外部の宛先」。
/// `Cache-Control: no-store` と `Referrer-Policy: no-referrer` は callback page と同じ。
/// CSP は `default-src 'none'; form-action <url の origin>` で、origin は 1 つだけ。
#[tokio::test]
async fn relay_headers_match_callback_and_csp_is_one_origin() {
    let st = boot("relay195-hdr").await;
    st.set_plan(&post_plan());
    let c = st.connect(PROJECT).await;
    let o = open(&st, &c).await;

    let raw = http_get(st.addr(), &form_target(&o.id)).await;
    assert_eq!(raw.status, 200, "{} / {}", raw.head, raw.body);
    let cb = http_get(st.addr(), &callback_target("not-the-state")).await;
    assert_eq!(cb.status, 400, "{} / {}", cb.head, cb.body);
    for name in ["cache-control", "referrer-policy"] {
        assert_eq!(
            raw.header(name).map(|v| v.to_ascii_lowercase()),
            cb.header(name).map(|v| v.to_ascii_lowercase()),
            "{name} が callback page と違う"
        );
    }
    assert_eq!(
        raw.header("cache-control")
            .map(|v| v.to_ascii_lowercase())
            .as_deref(),
        Some("no-store")
    );
    assert_eq!(
        raw.header("referrer-policy")
            .map(|v| v.to_ascii_lowercase())
            .as_deref(),
        Some("no-referrer")
    );
    let csps = raw.headers("content-security-policy");
    assert_eq!(csps.len(), 1, "CSP の header が 1 つで無い: {}", raw.head);
    let folded = csps[0].split_whitespace().collect::<Vec<_>>().join(" ");
    let folded = folded.trim_end_matches(';').trim_end();
    assert_eq!(
        folded,
        format!("default-src 'none'; form-action {LEAF_ORIGIN}"),
        "CSP が仕様の形で無い: {}",
        csps[0]
    );

    let _ = c.cancel().await;
    st.server.stop().await;
}

/// 仕様 3.3 の表「期限」（最初の GET の成功で消費）。同じ id への 2 回目の GET は 400。
#[tokio::test]
async fn second_get_of_the_same_id_is_400() {
    let st = boot("relay195-once").await;
    st.set_plan(&post_plan());
    let c = st.connect(PROJECT).await;
    let o = open(&st, &c).await;

    let first = http_get(st.addr(), &form_target(&o.id)).await;
    assert_eq!(
        first.status, 200,
        "最初の GET: {} / {}",
        first.head, first.body
    );
    let second = http_get(st.addr(), &form_target(&o.id)).await;
    assert_eq!(
        second.status, 400,
        "2 回目の GET: {} / {}",
        second.head, second.body
    );
    assert!(
        !second.all.contains(FIELD_MARK),
        "2 回目の応答に fields の値が出ている"
    );
    assert!(
        !second.all.contains(LEAF_URL),
        "2 回目の応答に葉の url が出ている"
    );

    let _ = c.cancel().await;
    st.server.stop().await;
}

/// 仕様 3.2「GET」（無効な id は 400）と 3.3 の表「期限」（既存の phase の遷移で失効）。
/// 未知の id・取消済み・callback 受領後・次の step への置換え後は、互いに同じ 400（status と本文）。
/// 期限切れは登録の期限までの待ちが要るので、ここでは試験にしない。
#[tokio::test]
async fn unknown_cancelled_callback_and_replaced_share_the_same_400() {
    let st = boot("relay195-invalid").await;
    let unknown = http_get(st.addr(), &form_target(UNKNOWN_ID)).await;
    assert_eq!(
        unknown.status, 400,
        "未知の id: {} / {}",
        unknown.head, unknown.body
    );
    let same = |what: &str, r: &Raw| {
        assert_eq!(
            r.status, unknown.status,
            "{what}: status が未知の id と違う: {}",
            r.head
        );
        assert_eq!(r.body, unknown.body, "{what}: 本文が未知の id と違う");
    };

    st.set_plan(&post_plan());
    let c = st.connect(PROJECT).await;

    // 取消済み
    let o = open(&st, &c).await;
    cancel(&c, &o.reg_id).await;
    same("取消済み", &http_get(st.addr(), &form_target(&o.id)).await);

    // callback 受領後（中継 page は未だ開いていない）
    let o = open(&st, &c).await;
    let before = st.launch_count();
    let cb = http_get(st.addr(), &callback_target(&o.state)).await;
    assert_eq!(cb.status, 200, "callback の受領: {} / {}", cb.head, cb.body);
    same(
        "callback 受領後",
        &http_get(st.addr(), &form_target(&o.id)).await,
    );
    // plan に resume が無いので、再開は failed で終わる（次の登録の前に終端にする）
    let ended = drive(&st, &c, &o.reg_id, before).await;
    assert_ne!(sc(&ended)["status"], "waiting", "{}", sc(&ended));

    // 次の step への置換え後
    st.set_plan(&json!({
        "begin": interaction(LEAF_URL, Some(fields(&[("manifest", FIELD_MARK)]))),
        "resume:callback": interaction(LEAF_URL_NEXT, Some(fields(&[("manifest", "next-field-195")])))
    }));
    let o = open(&st, &c).await;
    let callback_url = ctx(&last_begin_request(&st), "callbackUrl");
    let before = st.launch_count();
    let cb = http_get(st.addr(), &callback_target(&o.state)).await;
    assert_eq!(
        cb.status, 200,
        "置換え前の callback: {} / {}",
        cb.head, cb.body
    );
    let next = drive(&st, &c, &o.reg_id, before).await;
    assert_waiting(&next);
    let next_action =
        action_url(&next).unwrap_or_else(|| panic!("置換え後の action.url が無い: {}", sc(&next)));
    let id_new = relay_id(&next_action, &callback_url);
    assert_ne!(o.id, id_new, "置換え後も id が同じ");
    same(
        "次の step への置換え後",
        &http_get(st.addr(), &form_target(&o.id)).await,
    );
    // 新しい id は生きている（置換えで出来た中継 page は次の step の値）
    let fresh = http_get(st.addr(), &form_target(&id_new)).await;
    assert_eq!(
        fresh.status, 200,
        "置換え後の新しい id: {} / {}",
        fresh.head, fresh.body
    );
    assert!(
        norm(&fresh.body).contains(&format!("action={LEAF_URL_NEXT}")),
        "{}",
        fresh.body
    );
    assert!(
        !fresh.body.contains(FIELD_MARK),
        "前の step の fields が残っている: {}",
        fresh.body
    );
    cancel(&c, &o.reg_id).await;

    let _ = c.cancel().await;
    st.server.stop().await;
}

/// 仕様 3.2「検査」と 3.3 の表「外部の宛先」（form の action は https だけ）。
/// `post` 付きの `http://`、`valid_url` が拒む url（authority の `@`、空白、制御文字）、文字列で無い `fields` の値は
/// 登録失敗で、中継 URL は出来ない。`fields` の合計の上限値は仕様で未定なので見ない。
#[tokio::test]
async fn rejected_post_does_not_create_a_relay_page() {
    let st = boot("relay195-reject").await;
    let c = st.connect(PROJECT).await;
    let ok_fields = || Some(fields(&[("manifest", FIELD_MARK)]));
    let control = format!("https://provider.example.invalid/a{}", char::from(1u8));
    let cases: Vec<(&str, Value)> = vec![
        (
            "http",
            interaction("http://provider.example.invalid/apps/new", ok_fields()),
        ),
        (
            "userinfo",
            interaction(
                "https://user@provider.example.invalid/apps/new",
                ok_fields(),
            ),
        ),
        (
            "whitespace",
            interaction("https://provider.example.invalid/a b", ok_fields()),
        ),
        ("control", interaction(&control, ok_fields())),
        (
            "field-number",
            interaction(LEAF_URL, Some(json!({ "fields": { "manifest": 1 } }))),
        ),
        (
            "field-object",
            interaction(
                LEAF_URL,
                Some(json!({ "fields": { "manifest": { "nested": true } } })),
            ),
        ),
        (
            "fields-not-object",
            interaction(LEAF_URL, Some(json!({ "fields": "manifest" }))),
        ),
    ];
    let mut failures = Vec::new();
    for (label, step) in cases {
        st.set_plan(&json!({ "begin": step }));
        let r = begin(&c, "t1").await;
        let failed = is_error(&r) || sc(&r)["status"] == "failed";
        let all = result_json(&r);
        if !failed || all.contains(FORM_ROUTE_PREFIX) {
            failures.push(format!("{label}: {all}"));
            // 待機中のまま残った登録は、次の case の前に取り消す
            if let Some(id) = sc(&r)["registrationId"].as_str() {
                let _ = call(&c, "register_cancel", json!({ "registrationId": id })).await;
            }
        }
        assert!(
            !all.contains(FIELD_MARK),
            "{label}: 失敗の結果に fields の値が出ている: {all}"
        );
    }
    assert!(
        failures.is_empty(),
        "登録が失敗にならない、または中継 URL が出来ている:\n{}",
        failures.join("\n")
    );

    let _ = c.cancel().await;
    st.server.stop().await;
}

/// 仕様 3.2 の冒頭（`post` は任意の欄。無い時は現行のまま）。`action.url` は葉の url で、既存の callback の GET が通る。
#[tokio::test]
async fn absent_post_keeps_leaf_url_and_callback_get() {
    let st = boot("relay195-nopost").await;
    st.set_plan(&json!({ "begin": interaction(LEAF_URL, None) }));
    let c = st.connect(PROJECT).await;
    let r = begin(&c, "t1").await;
    assert_waiting(&r);
    assert_eq!(
        action_url(&r).as_deref(),
        Some(LEAF_URL),
        "post 無しなのに action.url が葉の url で無い: {}",
        sc(&r)
    );
    let state = ctx(&last_begin_request(&st), "state");
    let cb = http_get(st.addr(), &callback_target(&state)).await;
    assert_eq!(cb.status, 200, "callback の GET: {} / {}", cb.head, cb.body);

    let _ = c.cancel().await;
    st.server.stop().await;
}

/// 仕様 3.2「非露出」、3.3 の表「state との関係」「非露出」、6.4 T-9（中継 page・callback page の HTML）。
/// id の在ってよい所は `structuredContent.action.url` だけ。id・`fields` の値・葉の元の url は、結果の本文・
/// `action.url` 以外の structuredContent・`register_status` の結果・本体の stderr に出ない。
/// state は中継 page に出ない（この試験の葉の url は state を含まない）。id を state として送る callback は拒否で、
/// 登録は待機のまま。callback page に id・fields・state は出ない。
/// 実 Host が `action.url` を model へ展開しない事は、この試験の対象外（別受入）。
#[tokio::test]
async fn id_and_fields_stay_out_of_results_logs_and_pages() {
    let st = boot("relay195-hide").await;
    st.set_plan(&post_plan());
    let c = st.connect(PROJECT).await;
    let o = open(&st, &c).await;
    let hidden = [
        ("id", o.id.as_str()),
        ("fields の値", FIELD_MARK),
        ("葉の元の url", LEAF_URL),
    ];
    assert_result_hides("register_submit", &o.r, &hidden);
    let s = status(&c, &o.reg_id).await;
    assert_waiting(&s);
    assert_result_hides("register_status", &s, &hidden);

    // id を state として送っても照合は通らず、未知の state と同じ応答。登録は待機のまま
    let junk = http_get(st.addr(), &callback_target("not-the-state")).await;
    let as_state = http_get(st.addr(), &callback_target(&o.id)).await;
    assert_eq!(
        as_state.status, 400,
        "id を state にした callback: {}",
        as_state.head
    );
    assert_eq!(
        as_state.body, junk.body,
        "id を state にした時の本文が未知の state と違う"
    );
    let s = status(&c, &o.reg_id).await;
    assert_eq!(
        sc(&s)["status"],
        "waiting",
        "id を state にしただけで待ちが消えた: {}",
        sc(&s)
    );

    // 中継 page に state は出ない
    let page = http_get(st.addr(), &form_target(&o.id)).await;
    assert_eq!(page.status, 200, "中継 page: {} / {}", page.head, page.body);
    assert!(
        !page.all.contains(&o.state),
        "中継 page に state が出ている: {}",
        page.all
    );
    assert!(
        !page.head.contains(&o.id),
        "中継 page の header に id が出ている: {}",
        page.head
    );
    assert!(
        !page.body.contains(&o.id),
        "中継 page の本文に id が出ている: {}",
        page.body
    );

    // callback page に id・fields・state は出ない
    let before = st.launch_count();
    let ok = http_get(st.addr(), &callback_target(&o.state)).await;
    assert_eq!(
        ok.status, 200,
        "正しい state の callback: {} / {}",
        ok.head, ok.body
    );
    for (label, needle) in [
        ("id", o.id.as_str()),
        ("fields の値", FIELD_MARK),
        ("state", o.state.as_str()),
    ] {
        assert!(
            !ok.all.contains(needle),
            "callback page に {label} が出ている: {}",
            ok.all
        );
    }
    let ended = drive(&st, &c, &o.reg_id, before).await;
    assert_result_hides("再開の後の register_status", &ended, &hidden);

    // 葉の起動の記録（argv・env・stdin）と本体の stderr
    let recorded = serde_json::to_string(&st.launches(SUB_REG)).unwrap();
    assert!(
        !recorded.contains(&o.id),
        "葉の argv・env・stdin に id が出ている"
    );
    assert!(
        !recorded.contains(FIELD_MARK),
        "葉への要求に fields の値が戻っている"
    );
    let log = st.stderr_text();
    for (label, needle) in hidden {
        assert!(
            !log.contains(needle),
            "本体の stderr に {label} が出ている: {log}"
        );
    }

    let _ = c.cancel().await;
    st.server.stop().await;
}
