//! #240: `--callback-base-url` の path の前置きを、中継 form と callback の両方で保つ（ADR 0004 の 7〜10）。
//! 外側の入口は、前置きを外して 2 つの page の GET だけを渡す合成の中継で模す。値は全て合成で、実 provider へは繋がない。

mod common;
mod reg195_support;

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};

use common::{is_error, text};
use reg195_support::*;

const PREFIX: &str = "/api/mcp-auth/conn-1";
const LEAF_URL: &str = "https://provider.invalid/apps/new?state=";
const FIELD: &str = "MARK-FIELD-240-c7d2";
const CODE: &str = "MARK-CODE-240-9f31";

/// 前置きを外す合成の入口。2 つの page の GET だけを渡し、他は 404。渡した path（query は除く）を記録する。
struct Entry {
    addr: SocketAddr,
    target: Arc<Mutex<Option<SocketAddr>>>,
    passed: Arc<Mutex<Vec<String>>>,
}

impl Entry {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let target = Arc::new(Mutex::new(None));
        let passed = Arc::new(Mutex::new(Vec::new()));
        let (t, p) = (target.clone(), passed.clone());
        std::thread::spawn(move || {
            for s in listener.incoming().flatten() {
                let to = *t.lock().unwrap();
                let _ = Self::serve(s, to, &p);
            }
        });
        Entry {
            addr,
            target,
            passed,
        }
    }

    fn serve(
        mut s: TcpStream,
        to: Option<SocketAddr>,
        passed: &Mutex<Vec<String>>,
    ) -> std::io::Result<()> {
        s.set_read_timeout(Some(Duration::from_secs(5)))?;
        let mut head = Vec::new();
        let mut b = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") && head.len() < 16384 {
            if s.read(&mut b)? == 0 {
                break;
            }
            head.push(b[0]);
        }
        let head = String::from_utf8_lossy(&head).into_owned();
        let mut words = head.split_whitespace();
        let (method, target) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
        let inner = target.strip_prefix(PREFIX).unwrap_or("");
        let path = inner.split('?').next().unwrap_or("");
        let ok = method == "GET"
            && (path == CALLBACK_ROUTE || path.starts_with(FORM_ROUTE_PREFIX))
            && !path.contains("..");
        let (Some(to), true) = (to, ok) else {
            return s.write_all(
                b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
        };
        passed.lock().unwrap().push(path.to_string());
        let mut up = TcpStream::connect(to)?;
        up.set_read_timeout(Some(Duration::from_secs(5)))?;
        up.write_all(
            format!("GET {inner} HTTP/1.1\r\nHost: entry.example\r\nConnection: close\r\n\r\n")
                .as_bytes(),
        )?;
        let mut body = Vec::new();
        let _ = up.read_to_end(&mut body);
        s.write_all(&body)
    }
}

fn plan() -> Value {
    json!({
        "begin": {
            "kind": "interaction",
            "url": LEAF_URL,
            "post": { "fields": { "manifest": FIELD } },
            "wait": { "type": "callback" },
            "context": {}
        },
        "resume:callback": {
            "kind": "completed",
            "target": "t1",
            "credentials": { "token": "synth-token-240" }
        }
    })
}

fn stdin_of(launch: &Value) -> Value {
    serde_json::from_str(launch["stdin"].as_str().unwrap()).unwrap()
}

async fn status(c: &Conn, id: &Value) -> Value {
    sc(&call(c, "register_status", json!({ "registrationId": id })).await)
}

/// 前置き付きの入口だけを通って、最初の form から完了まで進む。使った form・state は 2 度目に受けない。
/// 別の接続元は結果を読めず、資格情報は始めた接続元にだけ入る。値は log・画面へ出ない。
#[tokio::test]
async fn form_and_callback_work_through_a_prefixed_entry() {
    let entry = Entry::start();
    let base = format!("http://{}{PREFIX}", entry.addr);
    // 末尾の / の有無で URL は変わらない
    let st = boot_with(
        "prefix240-flow",
        &["--callback-base-url", &format!("{base}/")],
    )
    .await;
    *entry.target.lock().unwrap() = Some(st.server.addr);
    st.set_plan(&plan());
    let a = st.connect(PROJECT).await;
    let b = st.connect("proj-240-other").await;

    let r = begin(&a, "t1").await;
    assert!(!is_error(&r), "{}", text(&r));
    let id = sc(&r)["registrationId"].clone();
    let form = action_url(&r).unwrap();
    assert!(
        form.starts_with(&format!("{base}{FORM_ROUTE_PREFIX}")),
        "form の URL が入口の下に無い: {form}"
    );
    let ctx = stdin_of(&st.launches(SUB_REG)[0])["context"].clone();
    assert_eq!(ctx["callbackUrl"], format!("{base}{CALLBACK_ROUTE}"));
    let state = ctx["state"].as_str().unwrap().to_string();

    // form: 入口を通して 1 回だけ。CSP などは本体の物がそのまま届く
    let page = http_get(entry.addr, &path_and_query(&form)).await;
    assert_eq!(page.status, 200, "{}", page.body);
    assert!(page.body.contains(FIELD) && page.body.contains("https://provider.invalid/apps/new"));
    assert_eq!(
        page.header("content-security-policy").as_deref(),
        Some("default-src 'none'; form-action https://provider.invalid")
    );
    assert_eq!(page.header("cache-control").as_deref(), Some("no-store"));
    assert_eq!(
        page.header("referrer-policy").as_deref(),
        Some("no-referrer")
    );
    assert_eq!(
        http_get(entry.addr, &path_and_query(&form)).await.status,
        400,
        "form を 2 度使えた"
    );

    // callback: 知らない state は断り、正しい state は 1 回だけ
    let back = |s: &str| format!("{PREFIX}{CALLBACK_ROUTE}?code={CODE}&state={s}");
    assert_eq!(http_get(entry.addr, &back("unknown")).await.status, 400);
    assert_eq!(status(&a, &id).await["status"], "waiting");
    let ok = http_get(entry.addr, &back(&state)).await;
    assert_eq!(ok.status, 200, "{}", ok.body);
    assert_eq!(http_get(entry.addr, &back(&state)).await.status, 400);

    // 別の接続元からは見えない。始めた接続元だけが完了する
    assert_eq!(status(&b, &id).await["code"], "not_found");
    assert_eq!(status(&a, &id).await["status"], "completed");
    let resume = stdin_of(st.launches(SUB_REG).last().unwrap());
    assert_eq!(resume["event"]["params"]["code"], CODE);
    assert_eq!(resume["start"]["callbackUrl"], ctx["callbackUrl"]);
    assert!(st.record_bytes(PROJECT).is_some());
    assert!(st.record_bytes("proj-240-other").is_none());

    let form_id = form.rsplit('/').next().unwrap();
    for (what, needle) in [
        ("code", CODE),
        ("state", state.as_str()),
        ("form の値", FIELD),
        ("form の id", form_id),
    ] {
        assert!(!st.stderr_text().contains(needle), "log に {what} が在る");
        assert!(!ok.body.contains(needle), "戻りの page に {what} が在る");
    }
    assert!(
        entry
            .passed
            .lock()
            .unwrap()
            .iter()
            .all(|p| p == CALLBACK_ROUTE || p.starts_with(FORM_ROUTE_PREFIX))
    );
}

/// 本体の route は変わらない: 前置き付きの path は本体では受けず、前置きを外すのは外側の入口の役である。
#[tokio::test]
async fn server_routes_stay_unprefixed() {
    let base = format!("https://entry.example{PREFIX}");
    let st = boot_with("prefix240-routes", &["--callback-base-url", &base]).await;
    st.set_plan(&plan());
    let c = st.connect(PROJECT).await;
    let r = begin(&c, "t1").await;
    let form = action_url(&r).unwrap();
    let id = form
        .strip_prefix(&format!("{base}{FORM_ROUTE_PREFIX}"))
        .unwrap_or_else(|| panic!("form の URL が入口の下に無い: {form}"));
    let prefixed = http_get(st.server.addr, &format!("{PREFIX}{FORM_ROUTE_PREFIX}{id}")).await;
    assert_ne!(prefixed.status, 200, "前置き付きの path を本体が受けた");
    let direct = http_get(st.server.addr, &format!("{FORM_ROUTE_PREFIX}{id}")).await;
    assert_eq!(direct.status, 200, "本体の route で受けない");
}

/// 前置きの無い入口と、指定の無い loopback の接続は、これまでと同じ URL になる。
#[tokio::test]
async fn without_a_prefix_the_urls_are_unchanged() {
    for (name, extra, base) in [
        (
            "prefix240-bare",
            &["--callback-base-url", "https://entry.example"][..],
            Some("https://entry.example"),
        ),
        ("prefix240-loopback", &[][..], None),
    ] {
        let st = boot_with(name, extra).await;
        st.set_plan(&plan());
        let c = st.connect(PROJECT).await;
        let r = begin(&c, "t1").await;
        let base = base
            .map(str::to_string)
            .unwrap_or_else(|| format!("http://{}", st.server.addr));
        let form = action_url(&r).unwrap();
        assert!(
            form.starts_with(&format!("{base}{FORM_ROUTE_PREFIX}")),
            "{name}: {form}"
        );
        assert_eq!(
            stdin_of(&st.launches(SUB_REG)[0])["context"]["callbackUrl"],
            format!("{base}{CALLBACK_ROUTE}"),
            "{name}"
        );
        assert_eq!(
            http_get(
                st.server.addr,
                form.strip_prefix(&base).expect("入口の下の path")
            )
            .await
            .status,
            200,
            "{name}"
        );
    }
}
