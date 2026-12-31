//! Issue #178 の独立試験（訂正版）: 正式の起動（`main` → `serve_connections`）で、通常の HTTP 接続先の Host から作った
//! callback URL が、既存の登録の流れ（`register_tool` → `register_submit` → 登録コマンドの `begin`）へ渡る事。
//! 正本: ADR 0004（`docs/adr/0004-http-callback-url-source.md`）と訂正仕様 8 章
//! （`docs/specs/callback-generic-host-proposal.md`）。どちらも PR146 の固定 SHA e134b42d。
//! 旧版（58b6922）の「bind した loopback の address だけから作る」期待は撤回された（履歴として残るのは git の側）。
//!
//! 確定の契約（ADR 0004 の 1〜5、8.1）として確かめる事:
//! - 接続先の Host（`127.0.0.1:<port>`・`localhost:<port>`・`[::1]:<port>`）から `http://<Host>/credential/callback` が作られ、
//!   登録が待機中に成る。待ち受けの IP を基準にしない（Host が `localhost` なら URL も `localhost`）。
//! - 登録の開始で決まった URL は、同じ登録の `resume` でも同じ（途中の要求の Host が変わっても書き換わらない）。
//! - `--callback-base-url <URL>` を渡した時は、その origin と path prefix を保った URL に成り、既存の route が callback を受ける。
//! - 許可されていない Host の要求は今までどおり拒否され、登録コマンドは起きない（既存の Host の許可範囲は変えない）。
//! - Forwarded・X-Forwarded-* の値は URL に入らない。
//!
//! #177 の技術 I/F（Board bb-j04gnv で共有。本人の ADR が port の細目まで決めたという意味では無い）として確かめる事:
//! - Host の port が実際に bind した port と違う時は、callback URL を渡さない（接続は成立し、callback 待ちは失敗で終わる）。
//!
//! 技術候補（8.3）のままで、試験にしない事:
//! - 明示値の正規化（userinfo・query・fragment・末尾の `/`）と、不正な値の時の起動の失敗の形。試験にしない。
//! - `--host` が CIDR の時に URL を渡すか。試験にしない（旧版の CIDR の試験は除いた）。
//!
//! この file で確かめられない事: 許可済みの LAN の authority（例 `192.168.1.203:3000`）での供給。本体の許可 Host は
//! loopback の名前と `--host` の値だけ。LAN の address を許可に載せるには `--host` をその値にする必要が在り、それはその address の
//! bind を伴う（実ネットワークでの待ち受けは行わない）。`localhost`（bind の IP と違う名前）の試験が、Host を基準にする事だけを代わりに確かめる。
//!
//! #95 の試験（state 照合・再開の結果・期限・取消・owner・漏れ）とは重ねない。外部への通信・実際の認可・実際の秘密は使わない。
//! toolset・登録コマンド・値は全て合成。登録コマンドは、受けた op と callback URL・state の文字列だけを記録に 1 行で書く。

mod common;

use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{Sandbox, Server, is_error, start_server_with, text};
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

type Conn = RunningService<RoleClient, ()>;

/// callback の route（既存。Issue #50）。独立試験なので、本体の定数は引かずに文字で持つ。
const CALLBACK_ROUTE: &str = "/credential/callback";
const SYNTH_CODE: &str = "SYNTH-CODE-178-5b1e";
/// 要求の header に入れる偽の名前（`.invalid`。どこにも接続しない）。
const SPOOF_HOST: &str = "spoof-178.example.invalid";
/// 明示の上書きに渡す合成の base（`.invalid`。どこにも接続しない）。形は 8.1 の例（origin + path prefix）と同じ。
const OVERRIDE_BASE: &str = "https://sb-178.example.invalid/tools";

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

/// 既存の起動の helper で server を起こす。`extra` は起動の引数（`--host`・`--port`、上書きの試験だけ `--callback-base-url`）。
/// 待ち受けは常に loopback（既定は `--host 127.0.0.1 --port 0`）。env は足さない。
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

/// `url` へ MCP で繋ぐ。project の header は常に付け、`headers` を足す。繋げない時（initialize の拒否など）は Err。
async fn try_connect(url: String, headers: &[(&'static str, &str)]) -> Result<Conn, String> {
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
    let serving = ().serve(StreamableHttpClientTransport::from_config(config));
    match tokio::time::timeout(Duration::from_secs(30), serving).await {
        Ok(Ok(c)) => Ok(c),
        Ok(Err(e)) => Err(e.to_string()),
        Err(_) => panic!("initialize が 30 秒で終わらない（拒否でも成功でも無い）"),
    }
}

async fn connect(url: String, headers: &[(&'static str, &str)]) -> Conn {
    try_connect(url, headers).await.expect("initialize")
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

/// 記録 1 行から、渡った callback URL を返す（置き場は `context` と `start` のどちらでも良い）。
fn url_of(rec: &Value) -> Option<String> {
    rec["contextCallbackUrl"]
        .as_str()
        .or_else(|| rec["startCallbackUrl"].as_str())
        .map(str::to_string)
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
    let state = recs[0]["contextState"]
        .as_str()
        .or_else(|| recs[0]["startState"].as_str())
        .map(str::to_string);
    (url_of(&recs[0]), state)
}

/// 接続先の Host（`authority`）から作った時の callback URL。
fn url_for(authority: &str) -> String {
    format!("http://{authority}{CALLBACK_ROUTE}")
}

/// 供給の確認: 登録コマンドが受けた callback URL が `expected` と完全一致。登録は待機中。渡った state を返す。
fn assert_supplied(what: &str, st: &Stage, r: &CallToolResult, expected: &str) -> String {
    let (url, state) = begin_record(what, &st.record);
    assert_eq!(
        url.as_deref(),
        Some(expected),
        "{what}: begin に渡った callback URL が期待と違う（結果: {}）",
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

/// `buf` の中の Host の行（行頭の `host:`。大文字小文字は問わない）の値を `host` に替える。(替えた後, 替えた行の数) を返す。
fn rewrite_host(buf: &[u8], host: &str) -> (Vec<u8>, usize) {
    let mut out = Vec::with_capacity(buf.len() + host.len() + 8);
    let mut hits = 0;
    let mut i = 0;
    while i < buf.len() {
        let line_start = i >= 2 && &buf[i - 2..i] == b"\r\n";
        if line_start
            && buf.len() - i >= 5
            && buf[i..i + 5].eq_ignore_ascii_case(b"host:")
            && let Some(end) = buf[i..].windows(2).position(|w| w == b"\r\n")
        {
            out.extend_from_slice(b"host: ");
            out.extend_from_slice(host.as_bytes());
            hits += 1;
            i += end;
            continue;
        }
        out.push(buf[i]);
        i += 1;
    }
    (out, hits)
}

/// 要求の header（`head`。末尾の空行まで）から body の長さ（Content-Length）を返す。無ければ 0。
/// chunked の要求は中継が body の終わりを追えないので、明示の失敗にする（この file の client は使わない）。
fn content_length(head: &[u8]) -> usize {
    let text = String::from_utf8_lossy(head);
    let mut len = 0;
    for line in text.split("\r\n").skip(1) {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let k = k.trim();
        assert!(
            !k.eq_ignore_ascii_case("transfer-encoding"),
            "中継: transfer-encoding の要求は扱わない: {line}"
        );
        if k.eq_ignore_ascii_case("content-length") {
            len = v.trim().parse().expect("中継: content-length が数で無い");
        }
    }
    len
}

/// 試験の中の TCP の中継（合成の fixture）。loopback の空き port で受け、本体（`to`。loopback）へ流す。
/// client → 本体の向きだけ、要求の Host の行を、試験が決めた値に替える。本体の起動・設定は変えない
/// （本体から見ると、接続元が loopback で、Host がその値の普通の要求）。loopback の外では待ち受けない。
struct Relay {
    addr: SocketAddr,
    host: Arc<Mutex<String>>,
    rewrites: Arc<AtomicUsize>,
    task: tokio::task::JoinHandle<()>,
}

impl Relay {
    async fn start(to: SocketAddr, host: String) -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let host = Arc::new(Mutex::new(host));
        let rewrites = Arc::new(AtomicUsize::new(0));
        let (h, n) = (host.clone(), rewrites.clone());
        let task = tokio::spawn(async move {
            while let Ok((client, _)) = listener.accept().await {
                let (h, n) = (h.clone(), n.clone());
                tokio::spawn(async move {
                    let Ok(upstream) = tokio::net::TcpStream::connect(to).await else {
                        return;
                    };
                    let (mut cr, mut cw) = client.into_split();
                    let (mut ur, mut uw) = upstream.into_split();
                    let down = tokio::spawn(async move {
                        let _ = tokio::io::copy(&mut ur, &mut cw).await;
                        let _ = cw.shutdown().await;
                    });
                    // 要求の header の終わり（空行）まで溜めてから、Host の行を 1 回だけ替える。body は Content-Length の分をそのまま流す。
                    // read の境界で割れた Host の行や、body の中の `host:` を誤って扱わない為。
                    let mut pending: Vec<u8> = Vec::new();
                    let mut body_left = 0usize;
                    let mut buf = vec![0u8; 16 * 1024];
                    'conn: loop {
                        let k = match cr.read(&mut buf).await {
                            Ok(0) | Err(_) => break,
                            Ok(k) => k,
                        };
                        pending.extend_from_slice(&buf[..k]);
                        loop {
                            if body_left > 0 {
                                let take = body_left.min(pending.len());
                                if take == 0 {
                                    break;
                                }
                                if uw.write_all(&pending[..take]).await.is_err() {
                                    break 'conn;
                                }
                                pending.drain(..take);
                                body_left -= take;
                                continue;
                            }
                            let Some(end) = pending.windows(4).position(|w| w == b"\r\n\r\n")
                            else {
                                break;
                            };
                            let head: Vec<u8> = pending.drain(..end + 4).collect();
                            let now = h.lock().unwrap().clone();
                            let (out, hits) = rewrite_host(&head, &now);
                            n.fetch_add(hits, Ordering::SeqCst);
                            body_left = content_length(&head);
                            if uw.write_all(&out).await.is_err() {
                                break 'conn;
                            }
                        }
                    }
                    let _ = uw.shutdown().await;
                    down.abort();
                });
            }
        });
        Self {
            addr,
            host,
            rewrites,
            task,
        }
    }

    /// 中継へ繋ぐ MCP の URL。
    fn url(&self) -> String {
        format!("http://{}/mcp?repo=acme@consumer", self.addr)
    }

    /// これより後の要求の Host を替える。
    fn set_host(&self, host: String) {
        *self.host.lock().unwrap() = host;
    }

    /// Host の行を替えた回数（要求 1 つにつき 1。header だけを見るので body は数えない）。
    fn rewrites(&self) -> usize {
        self.rewrites.load(Ordering::SeqCst)
    }
}

impl Drop for Relay {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn close(st: Stage, c: Conn) {
    let _ = c.cancel().await;
    st.server.stop().await;
}

/// 既存互換: IPv4 の loopback・空き port へ直接繋ぐ（Host は `127.0.0.1:<port>`）。callback URL はその Host の物。
/// その URL の path へ送った callback を、既存の route が受ける（200）。応答に state・code は出ない。
#[tokio::test]
async fn direct_ipv4_host_supplies_callback_url_and_route_accepts() {
    let what = "#178 直接 IPv4";
    let st = boot("cb178-v4-port0", &[]).await;
    assert!(st.server.addr.ip().is_loopback() && st.server.addr.is_ipv4());
    assert_ne!(st.server.addr.port(), 0);
    let c = connect(st.server.url(), &[]).await;
    let r = begin(&c).await;
    let state = assert_supplied(what, &st, &r, &url_for(&st.server.addr.to_string()));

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

/// 既存互換: 固定 port（`--port <空いていた port>`）へ直接繋ぐ。callback URL はその port の物。
#[tokio::test]
async fn direct_ipv4_fixed_port_supplies_that_port() {
    let what = "#178 直接 IPv4 固定 port";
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
    assert_supplied(what, &st, &r, &url_for(&format!("127.0.0.1:{port}")));
    close(st, c).await;
}

/// IPv6 の形: `--host ::1` へ直接繋ぐ（Host は `[::1]:<port>`）。callback URL は `http://[::1]:<port>/credential/callback`。
/// この host で `::1` を bind できない時は、失敗にする（確かめていない事を passed と見せない）。
#[tokio::test]
async fn direct_ipv6_host_supplies_bracketed_callback_url() {
    let what = "#178 直接 IPv6";
    if let Err(e) = TcpListener::bind("[::1]:0") {
        panic!(
            "{what}: この host は ::1 を bind できない（{e}）。IPv6 の供給は確かめられていない（passed では無い）"
        );
    }
    let st = boot("cb178-v6", &["--host", "::1"]).await;
    assert!(st.server.addr.ip().is_loopback() && st.server.addr.is_ipv6());
    let c = connect(st.server.url(), &[]).await;
    let r = begin(&c).await;
    let expected = url_for(&format!("[::1]:{}", st.server.addr.port()));
    let state = assert_supplied(what, &st, &r, &expected);
    let (code, body) = callback(st.server.addr, &state).await;
    assert_eq!(
        code, 200,
        "{what}: 既存の route が callback を受けない: {body}"
    );
    close(st, c).await;
}

/// 接続先の Host が基準（ADR 0004 の 1）: 待ち受けは `127.0.0.1`、要求の Host は `localhost:<bind した port>`（許可済みの名前）。
/// callback URL は `http://localhost:<port>/credential/callback`。待ち受けの IP（`127.0.0.1`）から作った URL では無い。
/// Forwarded・X-Forwarded-* の偽の値は URL に入らない（完全一致で確かめる）。
#[tokio::test]
async fn connection_host_is_the_basis_and_forwarded_headers_are_not_trusted() {
    let what = "#178 Host 基準・Forwarded";
    let st = boot("cb178-host-basis", &[]).await;
    let authority = format!("localhost:{}", st.server.addr.port());
    let relay = Relay::start(st.server.addr, authority.clone()).await;
    let forwarded = format!("for=203.0.113.7;host={SPOOF_HOST};proto=https");
    let c = connect(
        relay.url(),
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
    assert!(
        relay.rewrites() > 0,
        "{what}: 中継が Host を 1 度も替えていない（試験の前提が成り立っていない）"
    );
    let state = assert_supplied(what, &st, &r, &url_for(&authority));
    let (code, body) = callback(st.server.addr, &state).await;
    assert_eq!(
        code, 200,
        "{what}: 既存の route が callback を受けない: {body}"
    );
    close(st, c).await;
}

/// 登録の単位で URL を固定する（ADR 0004 の 3、8.1）: `localhost:<port>` の Host で開始し、その後の要求の Host を
/// `127.0.0.1:<port>`（これも許可済み）に替えてから callback → `register_status` で `resume` を起こす。
/// `resume` に渡る callback URL は、開始の時の URL（`localhost`）と同じ。
#[tokio::test]
async fn callback_url_is_fixed_for_the_registration_across_host_change() {
    let what = "#178 登録中の URL 固定";
    let st = boot("cb178-fixed-url", &[]).await;
    let port = st.server.addr.port();
    let first = format!("localhost:{port}");
    let relay = Relay::start(st.server.addr, first.clone()).await;
    let c = connect(relay.url(), &[]).await;
    let r = begin(&c).await;
    let expected = url_for(&first);
    let state = assert_supplied(what, &st, &r, &expected);
    let id = sc(&r)["registrationId"]
        .as_str()
        .unwrap_or_else(|| panic!("{what}: registrationId が無い: {}", sc(&r)))
        .to_string();

    // ここから後の要求の Host は `127.0.0.1:<port>`。同じ MCP の接続（同じ owner）のまま。
    relay.set_host(format!("127.0.0.1:{port}"));
    let before = relay.rewrites();
    let (code, body) = callback(st.server.addr, &state).await;
    assert_eq!(
        code, 200,
        "{what}: 既存の route が callback を受けない: {body}"
    );
    for _ in 0..60 {
        let _ = call(&c, "register_status", json!({ "registrationId": id })).await;
        if records(&st.record).len() >= 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    // 遅れて記録される 2 回目の resume を見逃さない為、少し待ち、`register_status` をもう 1 回呼んでから数える。
    tokio::time::sleep(Duration::from_secs(1)).await;
    let _ = call(&c, "register_status", json!({ "registrationId": id })).await;
    let recs = records(&st.record);
    assert!(
        relay.rewrites() > before,
        "{what}: Host を替えた後の要求が中継を通っていない（試験の前提が成り立っていない）"
    );
    assert_eq!(
        recs.len(),
        2,
        "{what}: callback の後に登録コマンドが 1 回だけ起き直していない: {recs:?}"
    );
    assert_eq!(
        recs[1]["op"], "resume",
        "{what}: resume で無い: {}",
        recs[1]
    );
    assert_eq!(
        url_of(&recs[1]).as_deref(),
        Some(expected.as_str()),
        "{what}: resume に渡った callback URL が、開始の時の URL と違う: {}",
        recs[1]
    );
    close(st, c).await;
}

/// 既存の Host の許可範囲は変えない（ADR 0004 の 5）: 許可されていない Host（TEST-NET の LAN 風の address・`.invalid` の名前）の
/// 要求は拒否され、登録コマンドは起きない。待ち受けは `127.0.0.1` のままで、Host だけを中継で替える。
/// 注意: この試験は callback URL を渡さない旧い本体でも通る（変えない事の確認）。供給の試験と組で読む。
#[tokio::test]
async fn unpermitted_host_is_rejected_and_launches_nothing() {
    let what = "#178 未許可 Host";
    let st = boot("cb178-unpermitted", &[]).await;
    let port = st.server.addr.port();
    for host in [format!("192.0.2.10:{port}"), format!("{SPOOF_HOST}:{port}")] {
        let relay = Relay::start(st.server.addr, host.clone()).await;
        let got = try_connect(relay.url(), &[]).await;
        assert!(
            relay.rewrites() > 0,
            "{what}: 中継が Host を 1 度も替えていない（{host}）"
        );
        if let Ok(c) = got {
            let _ = c.cancel().await;
            panic!("{what}: 許可されていない Host（{host}）で MCP の接続が成立した");
        }
        assert!(
            records(&st.record).is_empty(),
            "{what}: 登録コマンドが起きている（{host}）"
        );
    }
    st.server.stop().await;
}

/// Host の port が実際に bind した port と違う時（許可済みの名前 `localhost` + 中継の port）は、callback URL を渡さない。
/// 期待は #177 の技術 I/F（Board bb-j04gnv）に合わせた物で、本人の ADR が port の細目まで決めたという意味では無い。
/// 既存の Host の許可範囲は変えないので、MCP の接続は成立する。登録コマンドは URL 無しで 1 回起き、callback 待ちは失敗で終わる。
/// X-Forwarded-Port に実際の bind の port を入れても、URL は渡らない（Forwarded 系は見ない）。
/// 注意: この試験は callback URL をどの起動でも渡さない旧い本体でも通る。供給の試験と組で読む。
#[tokio::test]
async fn host_port_mismatch_supplies_no_callback_url_and_fails() {
    let what = "#178 Host の port 不一致";
    let st = boot("cb178-port-mismatch", &[]).await;
    let relay = Relay::start(st.server.addr, String::new()).await;
    assert_ne!(relay.addr.port(), st.server.addr.port());
    relay.set_host(format!("localhost:{}", relay.addr.port()));
    let bind_port = st.server.addr.port().to_string();
    let c = connect(
        relay.url(),
        &[
            ("x-forwarded-host", SPOOF_HOST),
            ("x-forwarded-proto", "https"),
            ("x-forwarded-port", bind_port.as_str()),
        ],
    )
    .await;
    let r = begin(&c).await;
    assert!(
        relay.rewrites() > 0,
        "{what}: 中継が Host を 1 度も替えていない（試験の前提が成り立っていない）"
    );
    let (url, _) = begin_record(what, &st.record);
    assert_eq!(
        url,
        None,
        "{what}: port が違う Host なのに callback URL が渡っている（結果: {}）",
        sc(&r)
    );
    assert_eq!(
        sc(&r)["status"],
        "failed",
        "{what}: URL 無しなのに failed で無い: {} {}",
        sc(&r),
        text(&r)
    );
    assert!(
        sc(&r)["action"].is_null(),
        "{what}: action が在る: {}",
        sc(&r)
    );
    close(st, c).await;
}

/// 任意の上書き（ADR 0004 の 4、8.1）: `--callback-base-url https://<名前>/tools` を渡すと、callback URL は
/// `https://<名前>/tools/credential/callback`（origin と path prefix を保つ）。要求の Host・Forwarded 系には依らない。
/// 本体の既存の route（`/credential/callback`）は、その登録の state の callback を受ける（200。応答に state・code は出ない）。
/// 値の細かな正規化と不正な値の扱いは未確定なので、ここでは確かめない。
#[tokio::test]
async fn override_base_url_keeps_origin_and_prefix_and_route_accepts() {
    let what = "#178 上書き";
    let st = boot("cb178-override", &["--callback-base-url", OVERRIDE_BASE]).await;
    let relay = Relay::start(
        st.server.addr,
        format!("localhost:{}", st.server.addr.port()),
    )
    .await;
    let c = connect(
        relay.url(),
        &[
            ("x-forwarded-host", SPOOF_HOST),
            ("x-forwarded-proto", "http"),
            ("x-forwarded-port", "8443"),
        ],
    )
    .await;
    let r = begin(&c).await;
    let expected = format!("{OVERRIDE_BASE}{CALLBACK_ROUTE}");
    let state = assert_supplied(what, &st, &r, &expected);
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

// 旧版（58b6922）から除いた試験と理由:
// - `callback_url_ignores_host_and_forwarded_headers`: 「Host に依らず bind した address」の期待。ADR 0004 の 1 と逆なので撤回。
//   Forwarded 系を信頼しない事は、上の Host 基準・port 不一致・上書きの試験が確かめる。
// - `cidr_host_supplies_no_callback_url_and_fails_closed`: 「`--host` が CIDR なら未供給」の期待。訂正仕様は CIDR の時の扱いを
//   定めていない（導出できない条件の細目は未確定）。固定しない。
// 外側 T-26（`tests/register_v12_state.rs`）は、起動の条件だけを「許可済みの Host だが port が bind と違う」へ替えた
// （Board bb-j04gnv。失敗の assert は元のまま）。
