//! #195 共通 I/F の独立試験（実時間の期限切れ。既決 T2/T3 の未試験の分）。
//! 仕様: `.scratch/spec-195-github-app-manifest-registration.md` の 3.2 節・3.3 節（未知・期限切れは同じ 400、
//! 1 回用 id の期限と非露出）、6.4 節（取消・失敗・期限切れで既存 record はそのまま。T-8 の「期限切れ」）、C-13（期限 10 分）。
//!
//! 正式の binary への合成の MCP と HTTP、record の file、葉の起動の記録だけで観測する。製品の型・時計・期限値・
//! 設定には触れない（期限の 10 分は下の `TTL` に仕様から写した値で、製品の定数は引かない）。
//! 実 App・実認可・外部への要求は無い。値は全て合成。
//!
//! 実時間で 10 分強を待つので、試験は `#[ignore]`。通常の `cargo test` では待たない。実行は:
//!   cargo test -p superbash --test registration_expiry_real_ttl_195 -- --ignored --nocapture
//! 前提（#193 の中継 URL・#194 の `existing.registration`）が無い製品では、待つ前に失敗して終わる。
//!
//! 2 つの stage を同時に動かす（待ちは 1 回分）:
//! - polled: 期限まで `register_status` を照会し続ける。待機中から `expired` への切替の時刻も確かめる。
//! - silent: 開始の後は何も呼ばない。期限の後の最初の要求が失効 id の `GET` である場合を確かめる。
//!
//! assert にしていない物: 実 Host が `action.url` を model へ展開しない事（別受入）、
//! 期限の後に同じ接続元で登録をやり直す経路（別の試験条件）。

mod common;
mod reg195_support;

use std::time::{Duration, Instant};

use common::{is_error, text};
use reg195_support::*;
use rmcp::model::CallToolResult;
use serde_json::{Value, json};

/// 登録の期限（仕様 C-13 の 10 分を写した値。製品の定数は引かない）。
const TTL: Duration = Duration::from_secs(10 * 60);
/// 照会の間隔。
const POLL: Duration = Duration::from_secs(10);
/// 期限の後、照会・要求を始めるまでの余裕。
const MARGIN: Duration = Duration::from_secs(2);

const LEAF_URL: &str = "https://provider.example.invalid/apps/new?from=leaf-expiry-195";
const FIELD_MARK: &str = "MARK-FIELDS-EXPIRY-195-c41d";
const REG_MARK: &str = "MARK-REG-EXPIRY-195-7e0a-NOT-A-SECRET";
const TOKEN: &str = "synth-token-expiry-195-b93f";
const FIXED_UNKNOWN_ID: &str = "0123456789abcdef0123456789abcdef";

fn record() -> Value {
    json!({
        "token": TOKEN,
        "extra": "keep-me",
        "registration": { "mark": REG_MARK, "n": 7, "nested": { "k": "v" } }
    })
}

fn plan() -> Value {
    json!({
        "begin": {
            "kind": "interaction",
            "url": LEAF_URL,
            "post": { "fields": { "manifest": FIELD_MARK } },
            "wait": { "type": "callback" },
            "context": { "phase": "expiry195" }
        }
    })
}

fn begin_request(st: &Stage) -> Value {
    let rows = st.launches(SUB_REG);
    rows.iter()
        .filter_map(|r| r["stdin"].as_str())
        .filter_map(|s| serde_json::from_str::<Value>(s.trim()).ok())
        .find(|v| v["op"] == "begin")
        .unwrap_or_else(|| panic!("begin の記録が無い: {rows:?}"))
}

fn state_of(req: &Value) -> String {
    req["context"]["state"]
        .as_str()
        .or_else(|| req["start"]["state"].as_str())
        .unwrap_or_else(|| panic!("state が begin の要求に無い: {req}"))
        .to_string()
}

fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.' || b == b'~' {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// 実際に発行された id と同じ形（同じ文字の集まり・同じ長さ）の、登録の無い合成の id。
/// 末尾の 1 文字はそのまま、それより前を逆順にする（符号化の種類に依らず、文字種と長さが変わらない）。
fn same_shape_unknown(id: &str) -> String {
    let mut v: Vec<char> = id.chars().collect();
    let n = v.len();
    if n > 1 {
        v[..n - 1].reverse();
    }
    v.into_iter().collect()
}

fn form_target(id: &str) -> String {
    format!("{FORM_ROUTE_PREFIX}{id}")
}

fn callback_target(state: &str) -> String {
    format!(
        "{CALLBACK_ROUTE}?state={}&code=synth-code-expiry-195",
        encode(state)
    )
}

/// header の行（`Date` を除く）を並べ直した物。2 つの応答が同じ header である事の比較に使う。
fn head_without_date(r: &Raw) -> Vec<String> {
    let mut v: Vec<String> = r
        .head
        .lines()
        .filter(|l| !l.to_ascii_lowercase().starts_with("date:"))
        .map(|l| l.trim().to_string())
        .collect();
    v.sort();
    v
}

fn assert_same_400(what: &str, got: &Raw, unknown: &Raw) {
    assert_eq!(got.status, 400, "{what}: 400 で無い: {}", got.head);
    assert_eq!(
        unknown.status, 400,
        "{what}: 未知の側が 400 で無い: {}",
        unknown.head
    );
    assert_eq!(got.body, unknown.body, "{what}: 本文が未知の時と違う");
    assert_eq!(
        head_without_date(got),
        head_without_date(unknown),
        "{what}: header が未知の時と違う"
    );
}

/// 始まった登録 1 件と、その観測に要る値。
struct Started {
    st: Stage,
    c: Conn,
    r: CallToolResult,
    reg_id: String,
    id: String,
    state: String,
    before: Vec<u8>,
    entries: Vec<String>,
    /// `register_submit` を送る前の時刻（期限はこれより後に数え始まる）。
    t0: Instant,
    /// `register_submit` の結果を受けた後の時刻（期限はこれより前に数え始まっている）。
    t1: Instant,
}

impl Started {
    fn needles(&self) -> [(&'static str, &str); 6] {
        [
            ("中継の id", self.id.as_str()),
            ("fields の値", FIELD_MARK),
            ("葉の元の url", LEAF_URL),
            ("registration の目印", REG_MARK),
            ("token", TOKEN),
            ("state", self.state.as_str()),
        ]
    }

    /// MCP の結果の非露出。id の在ってよい所は `structuredContent.action.url` だけ。
    fn assert_result_hides(&self, what: &str, r: &CallToolResult) {
        let body = text(r);
        let mut rest = sc(r);
        if let Some(a) = rest.get_mut("action").and_then(Value::as_object_mut) {
            a.remove("url");
        }
        let rest = rest.to_string();
        for (label, needle) in self.needles() {
            assert!(
                !body.contains(needle),
                "{what}: 本文に {label} が出ている: {body}"
            );
            assert!(
                !rest.contains(needle),
                "{what}: structuredContent（action.url 以外）に {label} が出ている: {rest}"
            );
        }
    }

    fn assert_page_hides(&self, what: &str, page: &Raw) {
        for (label, needle) in self.needles() {
            assert!(
                !page.all.contains(needle),
                "{what}: 応答に {label} が出ている: {}",
                page.all
            );
        }
    }

    /// 既存 record の bytes・file の数・権限と、葉の起動の回数（`begin` の 1 回だけ）。
    fn assert_untouched(&self, what: &str) {
        let after = self
            .st
            .record_bytes(PROJECT)
            .unwrap_or_else(|| panic!("{what}: record が消えた"));
        assert_eq!(after, self.before, "{what}: record の bytes が変わった");
        assert_eq!(
            self.st.record_dir_entries(PROJECT),
            self.entries,
            "{what}: record の dir の file が変わった"
        );
        assert_eq!(
            self.st.record_mode(PROJECT),
            Some(0o600),
            "{what}: 権限が 0o600 で無い"
        );
        assert_eq!(
            self.st.launches(SUB_REG).len(),
            1,
            "{what}: 登録コマンドが追加で起きた: {:?}",
            self.st.launches(SUB_REG)
        );
        assert_eq!(
            self.st.launches(SUB_RUN).len(),
            0,
            "{what}: 通常の実行の葉が起きた"
        );
    }

    /// 期限の後の HTTP と、記録・log の確認（MCP は呼ばない）。
    async fn assert_expired_http(&self, what: &str) {
        let addr = self.st.addr();
        // 実際に発行された id と同じ形・同じ長さの、登録の無い合成の値
        let same_len_unknown = same_shape_unknown(&self.id);
        assert_eq!(
            same_len_unknown.len(),
            self.id.len(),
            "{what}: 合成の未知 id の長さが実の id と違う"
        );
        assert_ne!(
            same_len_unknown, self.id,
            "{what}: 合成の未知 id が実の id と同じ"
        );

        // 失効した（未消費の）id は、未知の id と同じ 400。期限の後の最初の要求にする
        let expired = http_get(addr, &form_target(&self.id)).await;
        let unknown = http_get(addr, &form_target(&same_len_unknown)).await;
        let unknown_fixed = http_get(addr, &form_target(FIXED_UNKNOWN_ID)).await;
        assert_same_400(
            &format!("{what}: 失効 id（同じ長さの未知 id と比較）"),
            &expired,
            &unknown,
        );
        assert_same_400(
            &format!("{what}: 失効 id（固定の未知 id と比較）"),
            &expired,
            &unknown_fixed,
        );
        self.assert_page_hides(&format!("{what}: 失効 id の応答"), &expired);
        let again = http_get(addr, &form_target(&self.id)).await;
        assert_same_400(&format!("{what}: 失効 id の 2 回目"), &again, &unknown);

        // 期限の後の callback（正しい state）は、未知の state と同じ 400
        let cb = http_get(addr, &callback_target(&self.state)).await;
        let cb_unknown = http_get(addr, &callback_target("not-the-state-expiry-195")).await;
        assert_same_400(&format!("{what}: 期限の後の callback"), &cb, &cb_unknown);
        self.assert_page_hides(&format!("{what}: 期限の後の callback の応答"), &cb);

        self.assert_untouched(&format!("{what}: 期限の後の HTTP の後"));

        // 葉の起動の記録: id と fields の値は葉へ戻らない。token は登録の葉へ渡らない
        let recorded = serde_json::to_string(&self.st.launches(SUB_REG)).unwrap();
        for (label, needle) in [
            ("中継の id", self.id.as_str()),
            ("fields の値", FIELD_MARK),
            ("token", TOKEN),
        ] {
            assert!(
                !recorded.contains(needle),
                "{what}: 葉の argv・env・stdin に {label} が出ている"
            );
        }
        // 本体の stderr（log）
        let log = self.st.stderr_text();
        for (label, needle) in [
            ("中継の id", self.id.as_str()),
            ("fields の値", FIELD_MARK),
            ("葉の元の url", LEAF_URL),
            ("registration の目印", REG_MARK),
            ("token", TOKEN),
        ] {
            assert!(
                !log.contains(needle),
                "{what}: 本体の stderr に {label} が出ている: {log}"
            );
        }
    }
}

/// 既存 record を置いて、`post` 付きの登録を 1 回始める。前提が無い製品では、ここで（待つ前に）失敗する。
async fn start(name: &str) -> Started {
    let st = boot(name).await;
    st.seed_record(PROJECT, &record());
    let before = st.record_bytes(PROJECT).expect("record を置けていない");
    let entries = st.record_dir_entries(PROJECT);
    assert_eq!(
        entries.len(),
        1,
        "{name}: record の dir が 1 file で無い: {entries:?}"
    );
    st.set_plan(&plan());
    let c = st.connect(PROJECT).await;

    let t0 = Instant::now();
    let r = begin(&c, "t1").await;
    let t1 = Instant::now();
    assert!(
        !is_error(&r),
        "{name}: 登録の開始が誤り: {}",
        result_json(&r)
    );
    assert_eq!(
        sc(&r)["status"],
        "waiting",
        "{name}: 待機中で無い: {}",
        sc(&r)
    );

    // 前提 1（#194）: 既存 record 付きの登録。begin の要求に existing.registration だけが在る
    let req = begin_request(&st);
    assert_eq!(
        req["existing"],
        json!({ "registration": record()["registration"] }),
        "{name}: 前提（既存 record 付きの登録）が無い。begin の要求: {req}"
    );
    assert!(
        !req.to_string().contains(TOKEN),
        "{name}: token が begin の要求に在る"
    );
    let state = state_of(&req);

    // 前提 2（#193）: action.url が中継 URL。id は GET しない（未消費のまま期限を迎える）
    let action = action_url(&r).unwrap_or_else(|| panic!("{name}: action.url が無い: {}", sc(&r)));
    let at = action.find(FORM_ROUTE_PREFIX).unwrap_or_else(|| {
        panic!("{name}: 前提（POST の中継 URL）が無い。action.url が中継 URL で無い: {action}")
    });
    let id = action[at + FORM_ROUTE_PREFIX.len()..].to_string();
    assert!(
        id.len() >= 22 && !id.contains(['/', '?', '#']),
        "{name}: 中継 URL の id の形が違う: {action}"
    );
    assert_ne!(id, state, "{name}: id が state と同じ");
    let reg_id = sc(&r)["registrationId"]
        .as_str()
        .unwrap_or_else(|| panic!("{name}: registrationId が無い: {}", sc(&r)))
        .to_string();

    let s = Started {
        st,
        c,
        r,
        reg_id,
        id,
        state,
        before,
        entries,
        t0,
        t1,
    };
    s.assert_result_hides("register_submit", &s.r);
    s.assert_untouched("登録の開始の直後");
    s
}

async fn status(c: &Conn, reg_id: &str) -> CallToolResult {
    call(c, "register_status", json!({ "registrationId": reg_id })).await
}

/// 期限まで照会を続ける stage。期限（開始から 10 分）の前は必ず待機中、後は必ず `expired`。
async fn polled(s: &Started) {
    let what = "polled";
    let mut polls = 0usize;
    let ended = loop {
        let tb = Instant::now();
        let r = status(&s.c, &s.reg_id).await;
        let ta = Instant::now();
        polls += 1;
        let got = sc(&r)["status"].as_str().unwrap_or("").to_string();
        s.assert_result_hides(&format!("{what}: register_status（{polls} 回目）"), &r);
        s.assert_untouched(&format!("{what}: 照会 {polls} 回目の後"));
        if ta.duration_since(s.t0) < TTL {
            // 期限は t0 より後に数え始まるので、応答を受けた時刻が t0+10 分より前なら必ず期限の前
            assert_eq!(
                got,
                "waiting",
                "{what}: 期限（10 分）の前に待機中で無くなった（開始から {:?}）: {}",
                ta.duration_since(s.t0),
                sc(&r)
            );
        } else if tb.duration_since(s.t1) >= TTL {
            // 期限は t1 より前に数え始まっているので、送る前の時刻が t1+10 分以後なら必ず期限の後
            assert_eq!(
                got,
                "expired",
                "{what}: 期限（10 分）の後に expired で無い（開始から {:?}）: {}",
                tb.duration_since(s.t1),
                sc(&r)
            );
            break r;
        } else {
            assert!(
                got == "waiting" || got == "expired",
                "{what}: 期限の境目で待機中でも expired でも無い: {}",
                sc(&r)
            );
        }
        let until = (s.t1 + TTL + MARGIN).saturating_duration_since(Instant::now());
        tokio::time::sleep(until.clamp(Duration::from_millis(200), POLL)).await;
    };
    assert!(polls >= 2, "{what}: 期限の前の照会が無い");
    assert!(
        sc(&ended)["action"]["url"]
            .as_str()
            .is_none_or(|u| !u.contains(LEAF_URL))
    );

    // expired は終端。照会を重ねても変わらない
    let again = status(&s.c, &s.reg_id).await;
    assert_eq!(
        sc(&again)["status"],
        "expired",
        "{what}: 2 回目の照会: {}",
        sc(&again)
    );
    s.assert_result_hides(&format!("{what}: 期限の後の register_status"), &again);

    s.assert_expired_http(what).await;

    // HTTP の後も expired のまま（失効 id・期限の後の callback で登録が動かない）
    let last = status(&s.c, &s.reg_id).await;
    assert_eq!(
        sc(&last)["status"],
        "expired",
        "{what}: HTTP の後の照会: {}",
        sc(&last)
    );
    s.assert_result_hides(&format!("{what}: HTTP の後の register_status"), &last);
    s.assert_untouched(&format!("{what}: 終わり"));
}

/// 開始の後は何も呼ばない stage。期限の後の最初の要求が、失効 id の `GET` になる。
async fn silent(s: &Started) {
    let what = "silent";
    tokio::time::sleep((s.t1 + TTL + MARGIN).saturating_duration_since(Instant::now())).await;
    assert!(
        Instant::now().duration_since(s.t1) >= TTL,
        "{what}: 待ちが 10 分に足りない"
    );
    s.assert_untouched(&format!("{what}: 期限の直後（要求の前）"));
    s.assert_expired_http(what).await;
}

/// 仕様 3.2・3.3（未知・期限切れは同じ 400、id の期限、非露出）と 6.4（期限切れで既存 record はそのまま）。
/// 実時間で 10 分強を待つ。
#[tokio::test]
#[ignore = "実時間で 10 分強を待つ。実行は `-- --ignored`（file の頭の手順）"]
async fn real_ttl_expiry_keeps_record_and_rejects_unconsumed_relay_id() {
    // 前提の確認（待つ前に失敗して終わる所）は start の中
    let a = start("expiry195-polled").await;
    let b = start("expiry195-silent").await;
    assert_ne!(a.id, b.id, "2 つの登録の中継 id が同じ");

    tokio::join!(polled(&a), silent(&b));

    for s in [a, b] {
        let _ = s.c.cancel().await;
        s.st.server.stop().await;
    }
}
