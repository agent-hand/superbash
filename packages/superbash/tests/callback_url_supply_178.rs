//! Issue #178 の独立試験: 正式の起動（`main` → `serve_connections`）で、実際に bind した loopback の address から
//! 作った callback URL が、既存の登録の流れ（`register_tool` → `register_submit` → 登録コマンドの `begin`）へ渡る事。
//! 参照: 仕様案 `docs/specs/callback-generic-host-proposal.md`（#144・PR146・b086b9e）と、#95 の外側試験（d5bb8f2 の
//! `tests/registration_events.rs`）。
//!
//! この file が確かめる事（#95 の試験と重ねない。state 照合・再開・期限・取消・漏れの確認は #95 の側）:
//! - 追加の設定が無い直接の loopback 起動（IPv4 の空き port・固定 port、扱える時は IPv6）で、登録コマンドが受ける
//!   callback URL が `http://<bind した address>/credential/callback` に成り、登録が待機中に成る。
//! - その URL の path へ送った callback を、既存の route（`GET /credential/callback`）が受ける。
//! - 値は要求の Host・Forwarded・X-Forwarded-* に依らない。
//! - `--host` が CIDR の時は callback URL を渡さず、callback 待ちは失敗で終わる（fail-closed）。
//!
//! 新しい CLI の引数・env・外部への通信・実際の認可・実際の秘密は使わない。toolset・登録コマンド・値は全て合成。
//! 明示の上書き（仕様案 6 章 D-1・D-2 の未決）は扱わない。試験の契約にもしない。
//! 登録コマンドは、受けた op と callback URL・state の文字列だけを、試験の sandbox の中の記録に 1 行で書く。

mod common;

use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use common::{Sandbox, Server, is_error, start_server_with, text};
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};

type Conn = RunningService<RoleClient, ()>;

/// callback の route（既存。Issue #50）。独立試験なので、本体の定数は引かずに文字で持つ。
const CALLBACK_ROUTE: &str = "/credential/callback";
const SYNTH_CODE: &str = "SYNTH-CODE-178-5b1e";
/// 要求の header に入れる偽の名前（`.invalid`。どこにも接続しない）。
const SPOOF_HOST: &str = "spoof-178.example.invalid";

/// 合成の登録コマンド。`begin` には callback 待ちを返す。他は失敗を返す。
/// callback URL と state は、`begin` では `context`、`resume` では `start` に入る（c11f098 の registration.rs）。
/// 置き場を試験の契約にしない為、両方を別々に記録する。
const LEAF_JS: &str = r#"#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const RECORD = __RECORD_DIR__;
const sub = process.argv[2] || 'none';
let buf = '';
let done = false;
const finish = () => {
  if (done) return;
  done = true;
  let req = null;
  try {
    req = JSON.parse(buf);
  } catch (e) {
    req = null;
  }
  const isObj = !!req && typeof req === 'object';
  const obj = (k) => (isObj && req[k] && typeof req[k] === 'object' ? req[k] : null);
  const str = (o, k) => (o && typeof o[k] === 'string' ? o[k] : null);
  const ctx = obj('context');
  const start = obj('start');
  const line = JSON.stringify({
    sub,
    op: isObj && typeof req.op === 'string' ? req.op : null,
    contextCallbackUrl: str(ctx, 'callbackUrl'),
    startCallbackUrl: str(start, 'callbackUrl'),
    contextState: str(ctx, 'state'),
    startState: str(start, 'state'),
  });
  fs.appendFileSync(path.join(RECORD, sub + '.jsonl'), line + '\n');
  const out = (o) => process.stdout.write(JSON.stringify(o) + '\n');
  if (sub === 'probe-cb-reg' && isObj && req.op === 'begin') {
    out({ kind: 'interaction', url: 'http://127.0.0.1:9/synth-178/authorize', wait: { type: 'callback' }, context: { mark: 'SYNTH-CTX-178' } });
  } else {
    out({ kind: 'failed', reason: 'SYNTH-REASON-178' });
  }
  process.stdout.write('', () => process.exit(0));
};
process.stdin.setEncoding('utf8');
process.stdin.on('data', (d) => {
  buf += d;
});
process.stdin.on('end', finish);
setTimeout(finish, 3000);
"#;

/// 合成の toolset（登録を宣言する command `probe-cb` だけ）を `dir` に書く。形は既存の `tests/register_v12_state.rs` と同じ。
fn write_toolset(dir: &Path, record: &Path) {
    let config = json!({
        "name": "callback-url-178-tools",
        "description": "callback URL の供給（#178）の独立試験用の合成の toolset",
        "owner": { "name": "example" },
        "tools": { "reg-cli": { "entry": "main.js" } },
        "commands": [{
            "name": "probe-cb",
            "description": "登録を宣言する合成の command（probe-cb）。",
            "tool": "reg-cli",
            "register": {
                "available": true,
                "credentialRef": "probe-c",
                "screen": {
                    "title": "probe-cb の登録",
                    "fields": [{ "name": "target", "label": "対象", "required": true }]
                },
                "submit": { "command": "probe-cb probe-cb-reg" }
            },
            "subcommands": [{
                "name": "probe-cb-reg",
                "description": "合成の登録コマンド（probe-cb-reg）。",
                "spec": { "usage": "reg-cli probe-cb-reg", "in": { "options": {} } }
            }]
        }]
    });
    fs::create_dir_all(dir.join(".manifest")).unwrap();
    fs::write(
        dir.join(".manifest/toolconfig.json"),
        serde_json::to_string_pretty(&config).unwrap(),
    )
    .unwrap();
    let package = json!({
        "name": "callback-url-178-tools",
        "version": "0.1.0",
        "files": [".manifest/", "tools/"]
    });
    fs::write(
        dir.join("package.json"),
        serde_json::to_string_pretty(&package).unwrap(),
    )
    .unwrap();
    let main = dir.join("tools/reg-cli/main.js");
    fs::create_dir_all(main.parent().unwrap()).unwrap();
    let record_lit = serde_json::to_string(record.to_str().unwrap()).unwrap();
    fs::write(&main, LEAF_JS.replace("__RECORD_DIR__", &record_lit)).unwrap();
    fs::set_permissions(&main, fs::Permissions::from_mode(0o755)).unwrap();
}

/// 正式の binary（`main`）を起動した server と、登録コマンドの記録の dir。
struct Stage {
    _sb: Sandbox,
    record: PathBuf,
    server: Server,
}

/// 既存の起動の helper で server を起こす。`extra` は既存の `--host`・`--port` だけ（新しい引数・env は足さない）。
async fn boot(name: &str, extra: &[&str]) -> Stage {
    let sb = Sandbox::new(name);
    let record = sb.root.join("t178-record");
    let toolset = sb.root.join("t178-toolset");
    fs::create_dir_all(&record).unwrap();
    fs::create_dir_all(&toolset).unwrap();
    write_toolset(&toolset, &record);
    let server = start_server_with(&sb, &toolset, None, extra).await;
    Stage {
        _sb: sb,
        record,
        server,
    }
}

/// `url` へ MCP で繋ぐ。project の header は常に付け、`headers` を足す。
async fn connect(url: String, headers: &[(&'static str, &str)]) -> Conn {
    let mut map = HashMap::new();
    map.insert(
        http::HeaderName::from_static("x-superbash-project"),
        http::HeaderValue::from_static("proj-178"),
    );
    for (k, v) in headers {
        map.insert(
            http::HeaderName::from_static(k),
            http::HeaderValue::from_str(v).unwrap(),
        );
    }
    let config = StreamableHttpClientTransportConfig::with_uri(url).custom_headers(map);
    ().serve(StreamableHttpClientTransport::from_config(config))
        .await
        .expect("initialize")
}

async fn call(c: &Conn, name: &'static str, args: Value) -> CallToolResult {
    let Value::Object(m) = args else { panic!() };
    c.call_tool(CallToolRequestParams::new(name).with_arguments(m))
        .await
        .expect("tools/call")
}

fn sc(r: &CallToolResult) -> Value {
    r.structured_content.clone().unwrap_or(Value::Null)
}

/// 既存の登録の流れ: `register_tool` で画面の URI を得て、`register_submit`（開始）を 1 回呼ぶ。
async fn begin(c: &Conn) -> CallToolResult {
    let t = call(c, "register_tool", json!({ "command": "probe-cb" })).await;
    assert!(!is_error(&t), "register_tool: {}", text(&t));
    let uri = sc(&t)["uri"]
        .as_str()
        .unwrap_or_else(|| panic!("register_tool: uri が無い: {}", sc(&t)))
        .to_string();
    call(
        c,
        "register_submit",
        json!({ "uri": uri, "values": { "target": "t1" } }),
    )
    .await
}

/// 登録コマンド `probe-cb-reg` の記録（起動 1 回が 1 行）。
fn records(record: &Path) -> Vec<Value> {
    match fs::read_to_string(record.join("probe-cb-reg.jsonl")) {
        Ok(t) => t
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// `begin` の起動 1 回の記録から、(渡った callback URL, 渡った state) を返す。
fn begin_record(what: &str, record: &Path) -> (Option<String>, Option<String>) {
    let recs = records(record);
    assert_eq!(
        recs.len(),
        1,
        "{what}: 登録コマンドの起動が 1 回で無い: {recs:?}"
    );
    assert_eq!(recs[0]["op"], "begin", "{what}: begin で無い: {}", recs[0]);
    let pick = |a: &str, b: &str| {
        recs[0][a]
            .as_str()
            .or_else(|| recs[0][b].as_str())
            .map(str::to_string)
    };
    (
        pick("contextCallbackUrl", "startCallbackUrl"),
        pick("contextState", "startState"),
    )
}

/// 供給の確認: 登録コマンドが受けた callback URL が、bind した address と固定の route だけから成る。登録は待機中。
/// 渡った state を返す。
fn assert_supplied(what: &str, st: &Stage, r: &CallToolResult) -> String {
    let (url, state) = begin_record(what, &st.record);
    assert_eq!(
        url.as_deref(),
        Some(format!("http://{}{CALLBACK_ROUTE}", st.server.addr).as_str()),
        "{what}: begin に渡った callback URL が、bind した address の物で無い（結果: {}）",
        sc(r)
    );
    assert_eq!(
        sc(r)["status"],
        "waiting",
        "{what}: 待機中で無い: {} {}",
        sc(r),
        text(r)
    );
    state.unwrap_or_else(|| panic!("{what}: begin に state が渡っていない"))
}

/// 未供給の確認（fail-closed）: callback URL は渡らず、callback 待ちは失敗で終わる。action も出ない。
/// 渡った state（在れば）を返す。
fn assert_not_supplied(what: &str, st: &Stage, r: &CallToolResult) -> Option<String> {
    let (url, state) = begin_record(what, &st.record);
    assert_eq!(url, None, "{what}: callback URL が渡っている");
    assert_eq!(
        sc(r)["status"],
        "failed",
        "{what}: failed で無い: {} {}",
        sc(r),
        text(r)
    );
    assert_eq!(
        sc(r)["code"],
        "registration_failed",
        "{what}: code が違う: {}",
        sc(r)
    );
    assert!(
        sc(r)["action"].is_null(),
        "{what}: action が在る: {}",
        sc(r)
    );
    state
}

/// 合成の認可先の役: callback を生の HTTP の GET で `addr` へ送る。(status, 応答の全体) を返す。
async fn callback(addr: SocketAddr, state: &str) -> (u16, String) {
    let target = format!("{CALLBACK_ROUTE}?state={state}&code={SYNTH_CODE}");
    tokio::task::spawn_blocking(move || {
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
        let code = text
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        (code, text)
    })
    .await
    .unwrap()
}

/// 試験の中の TCP の中継（loopback の空き port で受け、bytes をそのまま `to` へ流す）。
/// client が中継の port へ繋ぐと、要求の Host の port が、本体の bind した port と違う値に成る。
/// 本体の起動・設定は変えない（本体から見ると、接続元が loopback の普通の要求）。
async fn relay(to: SocketAddr) -> (SocketAddr, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        while let Ok((mut a, _)) = listener.accept().await {
            tokio::spawn(async move {
                if let Ok(mut b) = tokio::net::TcpStream::connect(to).await {
                    let _ = tokio::io::copy_bidirectional(&mut a, &mut b).await;
                }
            });
        }
    });
    (addr, task)
}

async fn close(st: Stage, c: Conn) {
    let _ = c.cancel().await;
    st.server.stop().await;
}

/// IPv4 の loopback・空き port（`--host 127.0.0.1 --port 0`）: callback URL は実際に bind した port の物。
/// その URL の path へ送った callback を、既存の route が受ける（200）。応答に state・code は出ない。
#[tokio::test]
async fn ipv4_loopback_port0_supplies_bound_callback_url_and_route_accepts() {
    let what = "#178 IPv4 port 0";
    let st = boot("cb178-v4-port0", &[]).await;
    assert!(st.server.addr.ip().is_loopback() && st.server.addr.is_ipv4());
    assert_ne!(st.server.addr.port(), 0);
    let c = connect(st.server.url(), &[]).await;
    let r = begin(&c).await;
    let state = assert_supplied(what, &st, &r);

    let (code, body) = callback(st.server.addr, &state).await;
    assert_eq!(
        code, 200,
        "{what}: 既存の route が callback を受けない: {body}"
    );
    for needle in [state.as_str(), SYNTH_CODE] {
        assert!(!body.contains(needle), "{what}: 応答に {needle} が出ている");
    }
    close(st, c).await;
}

/// IPv4 の loopback・固定 port（`--host 127.0.0.1 --port <空いていた port>`）: callback URL はその port の物。
#[tokio::test]
async fn ipv4_loopback_fixed_port_supplies_that_port() {
    let what = "#178 IPv4 固定 port";
    // 空き port を 1 つ得て閉じ、その番号を固定の port として渡す。
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let port_s = port.to_string();
    let st = boot("cb178-v4-fixed", &["--port", &port_s]).await;
    assert_eq!(
        st.server.addr,
        format!("127.0.0.1:{port}").parse::<SocketAddr>().unwrap(),
        "{what}: 指定の port で待ち受けていない"
    );
    let c = connect(st.server.url(), &[]).await;
    let r = begin(&c).await;
    assert_supplied(what, &st, &r);
    close(st, c).await;
}

/// IPv6 の loopback（`--host ::1 --port 0`）: callback URL は `http://[::1]:<port>/credential/callback`。
/// この host で `::1` を bind できない時は、確かめずに終わる（その旨を stderr に出す）。
#[tokio::test]
async fn ipv6_loopback_supplies_bracketed_callback_url() {
    let what = "#178 IPv6";
    if TcpListener::bind("[::1]:0").is_err() {
        eprintln!("{what}: この host は ::1 を bind できない。IPv6 は確かめていない");
        return;
    }
    let st = boot("cb178-v6", &["--host", "::1"]).await;
    assert!(st.server.addr.ip().is_loopback() && st.server.addr.is_ipv6());
    let c = connect(st.server.url(), &[]).await;
    let r = begin(&c).await;
    let state = assert_supplied(what, &st, &r);
    let (code, body) = callback(st.server.addr, &state).await;
    assert_eq!(
        code, 200,
        "{what}: 既存の route が callback を受けない: {body}"
    );
    close(st, c).await;
}

/// 要求の Host・Forwarded・X-Forwarded-* に依らない: 試験の中の中継を通し、Host が `localhost:<bind と違う port>` に成る URL で繋ぎ、
/// 偽の Forwarded 系の header を全ての要求に付けても、callback URL は bind した address（`127.0.0.1:<port>`）の物。
#[tokio::test]
async fn callback_url_ignores_host_and_forwarded_headers() {
    let what = "#178 Host・Forwarded";
    let st = boot("cb178-headers", &[]).await;
    // 中継の port へ `localhost` の名前で繋ぐ。要求の Host は `localhost:<中継の port>` で、名前も port も bind した物と違う。
    // Host の名前を 127.0.0.1 に直して URL を作る実装でも、port が違うので下の完全一致で落ちる。
    let (relay_addr, relay_task) = relay(st.server.addr).await;
    assert_ne!(
        relay_addr.port(),
        st.server.addr.port(),
        "{what}: 中継の port が本体の port と同じ"
    );
    let url = format!(
        "http://localhost:{}/mcp?repo=acme@consumer",
        relay_addr.port()
    );
    let forwarded = format!("for=203.0.113.7;host={SPOOF_HOST};proto=https");
    let c = connect(
        url,
        &[
            ("forwarded", forwarded.as_str()),
            ("x-forwarded-host", SPOOF_HOST),
            ("x-forwarded-proto", "https"),
            ("x-forwarded-port", "443"),
            ("x-forwarded-for", "203.0.113.7"),
        ],
    )
    .await;
    let r = begin(&c).await;
    // 期待は `http://127.0.0.1:<port>/credential/callback` の完全一致（`localhost`・偽の名前・https・443 は入らない）。
    assert_supplied(what, &st, &r);
    relay_task.abort();
    close(st, c).await;
}

/// `--host` が CIDR（`127.0.0.1/32`）の時は callback URL を渡さない（外からどの名前で届くかを本体は知らない）。
/// callback 待ちは失敗で終わり、callback の route は 400 を返す（begin に state が渡っていればその state、無ければ合成の値で送る）。
/// 注意: この試験は、callback URL をどの起動でも渡さない本体（c11f098）でも通る。CIDR と単一の loopback の区別は、
/// 同じ file の供給の試験（単一の loopback では渡る）と組で読んで成り立つ。
#[tokio::test]
async fn cidr_host_supplies_no_callback_url_and_fails_closed() {
    let what = "#178 CIDR";
    let st = boot("cb178-cidr", &["--host", "127.0.0.1/32"]).await;
    let c = connect(st.server.url(), &[]).await;
    let r = begin(&c).await;
    let state = assert_not_supplied(what, &st, &r);
    let (code, body) = callback(
        st.server.addr,
        state.as_deref().unwrap_or("synth-state-178"),
    )
    .await;
    assert_eq!(code, 400, "{what}: callback を受けた: {body}");
    close(st, c).await;
}

/// 待ち受けが loopback で無い時（`--host 0.0.0.0`）は callback URL を渡さない。
/// 全 interface で待ち受けるので、既定では実行しない（実行の可否は未決。`--ignored` で明示した時だけ動く）。
#[tokio::test]
#[ignore = "loopback で無い interface で待ち受ける。実行の可否は未決（#178 の残件）"]
async fn non_loopback_bind_supplies_no_callback_url_and_fails_closed() {
    let what = "#178 非 loopback";
    let st = boot("cb178-any", &["--host", "0.0.0.0"]).await;
    assert!(!st.server.addr.ip().is_loopback());
    let port = st.server.addr.port();
    let c = connect(
        format!("http://127.0.0.1:{port}/mcp?repo=acme@consumer"),
        &[],
    )
    .await;
    let r = begin(&c).await;
    assert_not_supplied(what, &st, &r);
    close(st, c).await;
}
