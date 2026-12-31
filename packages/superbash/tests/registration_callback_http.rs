//! 外部認可の callback（`GET /credential/callback`。Issue #50）を、生の HTTP から確かめる。
//! 登録の state machine（#47）は通さない。`Events` を試験が直接持ち、待ちの開始と再開の受取りを行う。
//! 合成の認可先の役は、MCP のセッションも `repo` も付けない GET を送る。

mod common;

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::bail;
use common::Sandbox;
use superbash::mcp::exec::Runner;
use superbash::mcp::http::bind;
use superbash::mcp::registration_events::{
    CALLBACK_HTML_OK, CALLBACK_HTML_REJECTED, CALLBACK_PATH, Cancel, Due, Event, Events, Wait,
};
use superbash::mcp::server::{ConnectionServer, RunnerFactory};
use superbash::prepared::{Prepare, PreparedToolset, ToolsetRef};

const CALLBACK_URL: &str = "https://callback.example.test/credential/callback";
const ID: &str = "reg-1";
const OWNER: &str = "conn-a1";
const CODE: &str = "SYNTHETIC-CODE-0123456789";

/// この試験は toolset を準備しない（callback は `repo` を持たない）。
struct NoPrepare;

impl Prepare for NoPrepare {
    fn prepare(&self, target: &ToolsetRef) -> anyhow::Result<Arc<PreparedToolset>> {
        bail!("試験用の準備は toolset を持たない: {}", target.repo)
    }
}

/// `events` が `None` なら、`Bound` の既定（どの callback も受けない）のまま起こす。
async fn start(name: &str, events: Option<Events>) -> SocketAddr {
    let sb = Sandbox::new(name);
    let runs = sb.dir("runs");
    let factory: RunnerFactory =
        Arc::new(move |p: &Arc<PreparedToolset>| Ok(Runner::new(p.clone(), runs.clone())));
    let server = ConnectionServer::new(Arc::new(NoPrepare), factory);
    let mut bound = bind("127.0.0.1", 0).await.unwrap();
    if let Some(ev) = events {
        bound = bound.with_events(ev);
    }
    let addr = bound.addr;
    tokio::spawn(async move {
        let _keep = sb;
        let _ = bound.run_connections(server).await;
    });
    addr
}

struct Reply {
    status: u16,
    head: String,
    body: String,
}

fn get_blocking(addr: SocketAddr, target: &str) -> Reply {
    let req = format!(
        "GET {target} HTTP/1.1\r\nHost: {addr}\r\nAccept: text/html\r\nConnection: close\r\n\r\n"
    );
    let mut s = TcpStream::connect(addr).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    let mut raw = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        match s.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => raw.extend_from_slice(&buf[..n]),
        }
    }
    let text = String::from_utf8_lossy(&raw).into_owned();
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((text.as_str(), ""));
    let status = head
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    Reply {
        status,
        head: head.to_string(),
        body: body.to_string(),
    }
}

async fn get(addr: SocketAddr, target: String) -> Reply {
    tokio::task::spawn_blocking(move || get_blocking(addr, &target))
        .await
        .unwrap()
}

async fn callback(addr: SocketAddr, state: &str) -> Reply {
    get(addr, format!("{CALLBACK_PATH}?state={state}&code={CODE}")).await
}

/// callback 型の待ちを始め、有効にした state を返す。
fn open_callback(ev: &Events) -> String {
    let state = ev
        .prepare_state()
        .unwrap()
        .expect("callback URL があるので state が出る");
    ev.open(
        ID,
        OWNER,
        Wait::Callback {
            state: state.clone(),
        },
        Instant::now(),
    )
    .unwrap();
    state
}

/// 応答は固定の HTML だけで、state・code を含まない。
fn assert_fixed(r: &Reply, status: u16, html: &str, secrets: &[&str]) {
    assert_eq!(r.status, status, "{}\n{}", r.head, r.body);
    assert_eq!(r.body, html, "{}", r.head);
    let all = format!("{}\n{}", r.head, r.body);
    for s in secrets {
        assert!(!all.contains(s), "応答に値が出ている");
    }
    let head = r.head.to_lowercase();
    assert!(head.contains("cache-control: no-store"), "{head}");
    assert!(head.contains("referrer-policy: no-referrer"), "{head}");
}

/// T-15・T-20 の #50 の部分: 正しい state の callback は 1 回だけ受け、再開は 1 つの呼出しだけが得る。
#[tokio::test]
async fn valid_callback_is_accepted_once() {
    let ev = Events::new(Some(CALLBACK_URL.to_string()));
    let addr = start("cb-valid", Some(ev.clone())).await;
    let state = open_callback(&ev);
    assert_eq!(ev.take_due(ID, OWNER, Instant::now()), Due::Waiting);

    let r = callback(addr, &state).await;
    assert_fixed(&r, 200, CALLBACK_HTML_OK, &[&state, CODE]);

    // 同じ state の 2 度目は、未知の state と同じ応答（消費済み）
    let again = callback(addr, &state).await;
    assert_fixed(&again, 400, CALLBACK_HTML_REJECTED, &[&state, CODE]);

    match ev.take_due(ID, OWNER, Instant::now()) {
        Due::Resume(Event::Callback { params }) => {
            assert!(params.contains(&("code".to_string(), CODE.to_string())));
            assert!(
                params.iter().all(|(k, _)| k != "state"),
                "params に state がある"
            );
        }
        other => panic!("再開にならない: {other:?}"),
    }
    assert_eq!(ev.take_due(ID, OWNER, Instant::now()), Due::Waiting);
}

/// T-19 の #50 の部分: 合わない callback は記録を変えず、後の正しい callback は通る。
#[tokio::test]
async fn wrong_callbacks_do_not_change_the_record() {
    let ev = Events::new(Some(CALLBACK_URL.to_string()));
    let addr = start("cb-wrong", Some(ev.clone())).await;
    let state = open_callback(&ev);
    let other = ev.prepare_state().unwrap().unwrap();

    let mut replies = vec![callback(addr, &other).await];
    for target in [
        CALLBACK_PATH.to_string(),
        format!("{CALLBACK_PATH}?code={CODE}"),
        format!("{CALLBACK_PATH}?state=&code={CODE}"),
        format!("{CALLBACK_PATH}?state={state}&state={state}&code={CODE}"),
        format!("{CALLBACK_PATH}?state=%zz&code={CODE}"),
    ] {
        replies.push(get(addr, target).await);
    }
    for r in &replies {
        assert_fixed(r, 400, CALLBACK_HTML_REJECTED, &[&state, &other, CODE]);
    }
    assert_eq!(ev.take_due(ID, OWNER, Instant::now()), Due::Waiting);

    let r = callback(addr, &state).await;
    assert_fixed(&r, 200, CALLBACK_HTML_OK, &[&state, CODE]);
    assert!(matches!(
        ev.take_due(ID, OWNER, Instant::now()),
        Due::Resume(Event::Callback { .. })
    ));
}

/// T-22 の #50 の部分: 期限の後の callback は受けず、照会は期限切れになる。
#[tokio::test]
async fn callback_after_the_deadline_is_rejected() {
    let ev = Events::new(Some(CALLBACK_URL.to_string())).with_deadline(Duration::from_millis(100));
    let addr = start("cb-expired", Some(ev.clone())).await;
    let state = open_callback(&ev);
    tokio::time::sleep(Duration::from_millis(200)).await;

    let r = callback(addr, &state).await;
    assert_fixed(&r, 400, CALLBACK_HTML_REJECTED, &[&state, CODE]);
    assert_eq!(ev.take_due(ID, OWNER, Instant::now()), Due::Expired);
}

/// T-23 の #50 の部分: 取消の後の callback は受けず、照会は取消済みになる。
#[tokio::test]
async fn callback_after_cancel_is_rejected() {
    let ev = Events::new(Some(CALLBACK_URL.to_string()));
    let addr = start("cb-cancelled", Some(ev.clone())).await;
    let state = open_callback(&ev);
    assert_eq!(ev.cancel(ID, OWNER, Instant::now()), Cancel::Cancelled);

    let r = callback(addr, &state).await;
    assert_fixed(&r, 400, CALLBACK_HTML_REJECTED, &[&state, CODE]);
    assert_eq!(ev.take_due(ID, OWNER, Instant::now()), Due::Cancelled);
}

/// callback URL を渡していない起動（既定）は、どの callback も受けない。state も出ない（T-26 の前提）。
#[tokio::test]
async fn default_server_accepts_no_callback() {
    let addr = start("cb-default", None).await;
    let r = get(addr, format!("{CALLBACK_PATH}?state=abc&code={CODE}")).await;
    assert_fixed(&r, 400, CALLBACK_HTML_REJECTED, &["abc", CODE]);

    let ev = Events::new(None);
    assert_eq!(ev.prepare_state(), Ok(None));
}

/// `repo` の検査は `/mcp` に残り、callback には掛からない。
#[tokio::test]
async fn repo_check_stays_on_mcp_only() {
    let ev = Events::new(Some(CALLBACK_URL.to_string()));
    let addr = start("cb-repo", Some(ev.clone())).await;
    let mcp = get(addr, "/mcp".to_string()).await;
    assert_eq!(mcp.status, 400, "{}\n{}", mcp.head, mcp.body);
    assert_ne!(mcp.body, CALLBACK_HTML_REJECTED);

    let state = open_callback(&ev);
    let r = callback(addr, &state).await;
    assert_fixed(&r, 200, CALLBACK_HTML_OK, &[&state, CODE]);
}
