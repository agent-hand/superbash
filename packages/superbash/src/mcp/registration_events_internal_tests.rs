//! callback・完了照会・取消の crate 内試験（Issue #95）。
//! 固定 SHA c52f399 の `tests/registration_events.rs` から移植、合成先 72e8b85（#47 dd1ee9a + #50 00ec4dd）、実 binary の callback URL の供給と実 Host は未検証。
//! 仕様 `docs/specs/credential-interface.md`（#89 第 12 版。commit 41a857d）8.3 の T-13〜T-21・T-23・T-27・T-59 に対応すると、T-28・T-29 の callback・poll の経路の分に対応する（T-22・T-25・T-26 は `registration_expiry.rs` に在る。T-52 は #98 だけが扱い、ここでは作らない。実 Host は未検証である。T-47 は #82 の側に在る）。
//! server は process を起こさず、`bind` した `Bound` と `ConnectionServer` に同じ `Events` を渡して待つ。callback URL は `Events::new(Some(..))` で明示注入する（公開の設定・CLI・環境変数、query、Host header からの推測は使わない）。
//! 合成の認可先 i0 の役は試験が行う: 登録コマンドが記録した state を読み、`GET /credential/callback` を送る。
//! 登録コマンドは、起きた回数・受けた `op`・key の一覧・`StartContext` を、記録の dir に 1 行ずつ書く。
//! T-15・T-20 は、加えて `CredentialManager::put_calls()` を見る（移植元では put の回数は見えなかった）。

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use http::{HeaderName, HeaderValue};
use rmcp::ServiceExt;
use rmcp::model::CallToolRequestParams;
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};

use super::{ConnectionServer, RunnerFactory};
use crate::consumer::ToolsetSource;
use crate::credential::CredentialManager;
use crate::mcp::exec::Runner;
use crate::mcp::registration_events::Events;
use crate::npm::Npm;
use crate::prepare::{SourceDir, prepare_sources};
use crate::prepared::{Prepare, PreparedToolset, ToolsetRef};

type Conn = RunningService<RoleClient, ()>;

const I0_URL: &str = "http://127.0.0.1:1/i0/authorize";
const I1_URL: &str = "http://127.0.0.1:1/i1/device";
/// poll 型の最初の待ち時間（Sam の決定: provider の poll は 1〜30 秒）。
const POLL_FIRST_MS: u64 = 2000;
const POLL_NEXT_MS: u64 = 1000;
const CTX_MARK: &str = "CTX-MARK-4c7e19";
const CODE: &str = "synthetic-code-b81f02";
const TOKEN: &str = "synthetic-token-63ad5e";
const ERR_MARK: &str = "LEAF-STDERR-MARK-2f90c4";
const REASON: &str = "LEAF-REASON-MARK-d05a77";
const UNKNOWN_ID: &str = "unknown-registration-0000";
const REPO: &str = "acme@tools";

/// 合成の登録コマンド（`reg-cb`・`reg-cb2`）。stdin の `RegistrationRequest` を読み、1 行の `RegistrationStep` を返す。
/// 検査に通る要求が無い時は、何も出さずに 2 で終わる（仕様 5.4）。
const LEAF_JS: &str = r#"#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const RECORD = __RECORD_DIR__;
const sub = process.argv.slice(2)[0] || 'none';
const interaction = (context) => ({ kind: 'interaction', url: '__I0_URL__', wait: { type: 'callback' }, context });
const done = (target) => ({ kind: 'completed', target, credentials: { secret: '__TOKEN__' } });
function step(req) {
  const begin = req.op === 'begin';
  const ctx = begin ? {} : req.context || {};
  if (sub === 'reg-cb') {
    if (begin) return interaction({ mark: '__CTX__', target: (req.input || {}).target });
    const ev = req.event || {};
    if (ev.type === 'callback' && (ev.params || {}).code === '__CODE__') return done(ctx.target);
    return { kind: 'failed', reason: '__REASON__' };
  }
  if (sub === 'reg-cb2') {
    if (begin) return interaction({ mark: '__CTX__', n: 1 });
    if (ctx.n === 1) return interaction({ mark: '__CTX__', n: 2 });
    return done('t7');
  }
  if (sub === 'reg-poll') {
    if (begin) {
      return { kind: 'interaction', url: '__I1_URL__', wait: { type: 'poll', retryAfterMs: __POLL_FIRST__ }, context: { mark: '__CTX__', n: 0 } };
    }
    if ((req.event || {}).type !== 'poll') return { kind: 'failed', reason: '__REASON__' };
    if (ctx.n < 1) return { kind: 'pending', retryAfterMs: __POLL_NEXT__, context: { mark: '__CTX__', n: ctx.n + 1 } };
    return done('t3');
  }
  return { kind: 'failed', reason: '__REASON__' };
}
let buf = '';
process.stdin.setEncoding('utf8');
process.stdin.on('data', (d) => {
  buf += d;
});
process.stdin.on('end', () => {
  let req = null;
  try {
    req = JSON.parse(buf);
  } catch {}
  const ok = req !== null && typeof req === 'object' && (req.op === 'begin' || req.op === 'resume');
  const ev = (ok && req.event) || {};
  const rec = {
    sub,
    op: ok ? req.op : null,
    keys: ok ? Object.keys(req).sort() : [],
    eventType: ev.type ?? null,
    paramKeys: Object.keys(ev.params || {}).sort(),
    context: ok && req.op === 'resume' ? req.context ?? null : null,
    startContext: ok ? (req.op === 'begin' ? req.context : req.start) ?? null : null,
    envNames: Object.keys(process.env).sort(),
  };
  fs.appendFileSync(path.join(RECORD, sub + '.jsonl'), JSON.stringify(rec) + '\n');
  if (!ok) process.exit(2);
  process.stderr.write('__ERR__\n');
  process.stdout.write(JSON.stringify(step(req)) + '\n');
});
"#;

fn leaf(name: &str) -> Value {
    json!({
        "name": name,
        "description": format!("合成の登録コマンド（{name}）。"),
        "tool": "probe-cli",
        "spec": { "subcommand": name, "usage": format!("probe-cli {name}") }
    })
}

fn probe(name: &str, credential_ref: &str, fields: Value, submit: &str) -> Value {
    json!({
        "name": name,
        "description": format!("登録を宣言する合成の command（{name}）。"),
        "tool": "probe-cli",
        "spec": { "subcommand": name, "usage": format!("probe-cli {name}") },
        "register": {
            "available": true,
            "credentialRef": credential_ref,
            "screen": { "title": format!("{name} の登録"), "fields": fields },
            "submit": { "command": submit }
        }
    })
}

/// 合成の toolset（仕様 8.2 の `probe-cb`・`probe-cb2`）を `dir` に書く。
fn write_toolset(dir: &Path, record: &Path) {
    let config = json!({
        "name": "event-tools",
        "description": "callback・完了照会の独立試験用の合成の toolset",
        "owner": { "name": "example" },
        "tools": { "probe-cli": { "entry": "main.js" } },
        "commands": [
            probe("probe-cb", "probe-c", json!([{ "name": "target", "label": "対象", "required": true }]), "reg-cb"),
            probe("probe-cb2", "probe-c2", json!([]), "reg-cb2"),
            leaf("reg-cb"),
            probe("probe-poll", "probe-p", json!([]), "reg-poll"),
            leaf("reg-cb2"),
            leaf("reg-poll")
        ]
    });
    fs::create_dir_all(dir.join(".manifest")).unwrap();
    fs::write(
        dir.join(".manifest/toolconfig.json"),
        serde_json::to_string_pretty(&config).unwrap(),
    )
    .unwrap();
    fs::write(
        dir.join("package.json"),
        "{\n  \"name\": \"event-tools\",\n  \"version\": \"0.1.0\",\n  \"files\": [\".manifest/\", \"tools/\"]\n}\n",
    )
    .unwrap();
    let js = LEAF_JS
        .replace(
            "__RECORD_DIR__",
            &serde_json::to_string(record.to_str().unwrap()).unwrap(),
        )
        .replace("__I0_URL__", I0_URL)
        .replace("__I1_URL__", I1_URL)
        .replace("__POLL_FIRST__", &POLL_FIRST_MS.to_string())
        .replace("__POLL_NEXT__", &POLL_NEXT_MS.to_string())
        .replace("__CTX__", CTX_MARK)
        .replace("__CODE__", CODE)
        .replace("__TOKEN__", TOKEN)
        .replace("__REASON__", REASON)
        .replace("__ERR__", ERR_MARK);
    let main = dir.join("tools/probe-cli/main.js");
    fs::create_dir_all(main.parent().unwrap()).unwrap();
    fs::write(&main, js).unwrap();
    fs::set_permissions(&main, fs::Permissions::from_mode(0o755)).unwrap();
}

/// 接続 URL の `acme@tools` に、合成の準備済みを返す（git も実 binary も使わない）。
struct FixedPrepare {
    prepared: Arc<PreparedToolset>,
}

impl Prepare for FixedPrepare {
    fn prepare(&self, target: &ToolsetRef) -> anyhow::Result<Arc<PreparedToolset>> {
        let expect = ToolsetRef::parse(REPO).expect("試験の repo");
        if target != &expect {
            anyhow::bail!("接続 URL の repo が試験の指定と違う");
        }
        Ok(self.prepared.clone())
    }
}

/// fd 2 の差し替えは process 全体に効くので、1 度に 1 つだけ行う。
static STDERR_SWAP: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 落とす時に fd 2 を元へ戻す。panic の途中なら、file に入った文（panic の文を含む）を元の stderr へ出す。
struct StderrSwap {
    saved: i32,
    log: PathBuf,
}

impl Drop for StderrSwap {
    fn drop(&mut self) {
        // SAFETY: 自分で複製した fd を 2 へ戻して閉じるだけ。
        unsafe {
            libc::dup2(self.saved, 2);
            libc::close(self.saved);
        }
        if std::thread::panicking() {
            eprintln!("{}", fs::read_to_string(&self.log).unwrap_or_default());
        }
    }
}

/// 起動した in-process server と、記録の dir、server の stderr を受けた file。
struct Stage {
    root: PathBuf,
    record: PathBuf,
    log: PathBuf,
    addr: SocketAddr,
    credentials: Arc<CredentialManager>,
    handle: tokio::task::JoinHandle<()>,
    _swap: Option<StderrSwap>,
}

impl Drop for Stage {
    fn drop(&mut self) {
        self.handle.abort();
        self._swap.take();
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl Stage {
    fn put_calls(&self) -> usize {
        self.credentials.put_calls()
    }
}

/// server を in-process で起動する。callback URL は待ち受け address を知ってから `Events` へ注入し、
/// 同じ instance を登録側と callback の route 側で共有する。stderr は試験の間 file へ向ける
/// （T-28・T-29 の log の部分。子 process では無いので、差し替えは試験が終わるまで戻さない）。
async fn boot(name: &str) -> Stage {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "superbash-t95-internal-{name}-{}-{nanos}",
        std::process::id()
    ));
    let mk = |sub: &str| {
        let d = root.join(sub);
        fs::create_dir_all(&d).unwrap();
        d
    };
    let record = mk("record");
    let toolset = mk("toolset");
    write_toolset(&toolset, &record);
    let sources = vec![SourceDir {
        source: ToolsetSource {
            name: "probe-cli".into(),
            owner: "acme".into(),
            repo: "tools".into(),
            path: None,
        },
        sha: "a".repeat(40),
        dir: toolset,
    }];
    let prepared = Arc::new(
        prepare_sources(
            &Npm::default(),
            "consumer",
            "1.0.0",
            &sources,
            &mk("root"),
            &mk("work"),
        )
        .expect("合成の toolset を準備できない"),
    );
    let cred_root = mk("credentials");
    let credentials = Arc::new(CredentialManager::new(Some(cred_root.clone())));
    let creds = credentials.clone();
    let runs = mk("runs");
    let factory: RunnerFactory = Arc::new(move |prepared| {
        Ok(Runner::new(prepared.clone(), runs.clone())
            .with_credentials(creds.clone(), Some(cred_root.clone())))
    });
    let bound = crate::mcp::http::bind("127.0.0.1", 0)
        .await
        .expect("127.0.0.1 で待ち受けられない");
    let addr = bound.addr;
    let callback = format!("http://{addr}/credential/callback");
    let events = Events::new(Some(callback.clone()));
    let server = ConnectionServer::new(Arc::new(FixedPrepare { prepared }), factory)
        .with_events(events.clone());
    assert_eq!(
        server.events().callback_url(),
        Some(callback.as_str()),
        "Events を ConnectionServer に渡せない"
    );
    let log = root.join("server.log");
    let file = File::create(&log).unwrap();
    let saved = {
        let _lock = STDERR_SWAP.lock().unwrap_or_else(|e| e.into_inner());
        let _ = std::io::stderr().flush();
        // SAFETY: fd 2 を複製し、開いた file を 2 へ重ねるだけ。戻すのは StderrSwap の drop。
        let saved = unsafe { libc::dup(2) };
        assert!(saved >= 0, "fd 2 を複製できない");
        assert!(
            unsafe { libc::dup2(file.as_raw_fd(), 2) } >= 0,
            "fd 2 を file へ向けられない"
        );
        saved
    };
    let bound = bound.with_events(events);
    let handle = tokio::spawn(async move {
        let _ = bound.run_connections(server).await;
    });
    Stage {
        root,
        record,
        log: log.clone(),
        addr,
        credentials,
        handle,
        _swap: Some(StderrSwap { saved, log }),
    }
}

/// T-28・T-29 の log の部分: server の stderr に、合成の値と印が無い。
fn assert_log_clean(what: &str, st: &Stage, states: &[&str]) {
    let _ = std::io::stderr().flush();
    let text = fs::read_to_string(&st.log).unwrap();
    assert_no_leak(&format!("{what}（server の log）"), &text, states);
}

/// header `X-Superbash-Project` を付けた（または付けない）別々の MCP セッション。
async fn connect(addr: SocketAddr, project: Option<&str>) -> Conn {
    let url = format!("http://{addr}/mcp?repo={REPO}");
    let mut headers = HashMap::new();
    if let Some(p) = project {
        headers.insert(
            HeaderName::from_static("x-superbash-project"),
            HeaderValue::from_str(p).unwrap(),
        );
    }
    let mut last = String::new();
    for _ in 0..50 {
        let config = StreamableHttpClientTransportConfig::with_uri(url.clone())
            .custom_headers(headers.clone());
        match tokio::time::timeout(
            Duration::from_secs(5),
            ().serve(StreamableHttpClientTransport::from_config(config)),
        )
        .await
        {
            Ok(Ok(c)) => return c,
            Ok(Err(e)) => last = e.to_string(),
            Err(_) => last = "initialize が 5 秒で終わらない".into(),
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("initialize: {last}");
}

/// 道具の呼出し。結果は JSON の値（`isError`・`structuredContent`・`content`）。
async fn try_call(c: &Conn, name: &'static str, args: Value) -> Result<Value, String> {
    let Value::Object(m) = args else { panic!() };
    c.call_tool(CallToolRequestParams::new(name).with_arguments(m))
        .await
        .map(|r| serde_json::to_value(&r).unwrap())
        .map_err(|e| e.to_string())
}

async fn call(c: &Conn, name: &'static str, args: Value) -> Value {
    try_call(c, name, args).await.unwrap_or_else(|e| {
        panic!("{name}: 道具の呼出しが誤りで返った（道具が未実装の可能性）: {e}")
    })
}

fn status(r: &Value) -> &str {
    r["structuredContent"]["status"]
        .as_str()
        .unwrap_or("<status が無い>")
}

async fn register_status(c: &Conn, id: &str) -> Value {
    call(c, "register_status", json!({ "registrationId": id })).await
}

/// 登録 ID の所を伏せた結果の文字列（別の接続の結果と、未知の ID の結果を比べる）。
async fn shape(c: &Conn, name: &'static str, id: &str) -> String {
    let r = try_call(c, name, json!({ "registrationId": id })).await;
    let s = match r {
        Ok(v) => format!("ok:{v}"),
        Err(e) => format!("err:{e}"),
    };
    s.replace(id, "<id>")
}

/// `register_tool` で URI を得て、`register_submit`（開始）を呼ぶ。(登録 ID, 結果) を返す。
async fn begin(c: &Conn, command: &str, values: Value) -> (String, Value) {
    let t = call(c, "register_tool", json!({ "command": command })).await;
    let uri = t["structuredContent"]["uri"]
        .as_str()
        .unwrap_or_else(|| panic!("{command}: register_tool の結果に uri が無い: {t}"))
        .to_string();
    let r = call(
        c,
        "register_submit",
        json!({ "uri": uri, "values": values }),
    )
    .await;
    let id = r["structuredContent"]["registrationId"]
        .as_str()
        .unwrap_or_else(|| panic!("{command}: register_submit の結果に registrationId が無い: {r}"))
        .to_string();
    (id, r)
}

/// 登録コマンド `sub` の記録（起動 1 回が 1 行）。
fn records(record: &Path, sub: &str) -> Vec<Value> {
    match fs::read_to_string(record.join(format!("{sub}.jsonl"))) {
        Ok(t) => t
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// 全ての登録コマンドの起動の回数。
fn launches(record: &Path) -> usize {
    fs::read_dir(record)
        .unwrap()
        .map(|e| {
            fs::read_to_string(e.unwrap().path())
                .unwrap()
                .lines()
                .count()
        })
        .sum()
}

/// 記録の `n` 番目の起動で、Server が渡した state。
fn state_of(recs: &[Value], n: usize) -> String {
    recs[n]["startContext"]["state"]
        .as_str()
        .unwrap_or_else(|| panic!("起動 {n} の StartContext に state が無い: {}", recs[n]))
        .to_string()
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

/// 合成の認可先 i0 の役: callback を生の HTTP の GET で送る（MCP のセッションも project の header も付けない）。
async fn callback(addr: SocketAddr, state: &str, code: &str) -> (u16, String) {
    let target = format!(
        "/credential/callback?state={}&code={}",
        encode(state),
        encode(code)
    );
    tokio::task::spawn_blocking(move || {
        let req = format!("GET {target} HTTP/1.1\r\nHost: {addr}\r\nAccept: text/html\r\nConnection: close\r\n\r\n");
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

/// `register_status` を、待機中で無くなるまで繰り返す（上限 30 秒）。
async fn settle(c: &Conn, id: &str) -> Value {
    for _ in 0..300 {
        let r = register_status(c, id).await;
        if status(&r) != "waiting" {
            return r;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("register_status が 30 秒待っても待機中のまま");
}

/// 合成の token・code・state・`context` の印・stderr の印・`reason` の文が無い。
fn assert_no_leak(what: &str, text: &str, states: &[&str]) {
    for needle in [CTX_MARK, CODE, TOKEN, ERR_MARK, REASON]
        .iter()
        .chain(states)
    {
        assert!(
            !text.contains(needle),
            "{what}: {needle} が出ている: {text}"
        );
    }
}

fn str_list(v: &Value) -> Vec<&str> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap())
        .collect()
}

/// T-13・T-14・T-27・T-19・T-15・T-20 を、1 つの登録処理で順に確かめる。
#[tokio::test]
async fn callback_flow_t13_t14_t27_t19_t15_t20() {
    let st = boot("t95-callback-flow").await;
    let a1 = connect(st.addr, Some("proj-a")).await;
    let b1 = connect(st.addr, Some("proj-b")).await;

    // T-13: 待機中。action の URL は登録コマンドが返した i0 の URL。context の印・state が無い
    let (id, r) = begin(&a1, "probe-cb", json!({ "target": "t1" })).await;
    assert_eq!(status(&r), "waiting", "T-13: {r}");
    assert_eq!(
        r["structuredContent"]["action"],
        json!({ "type": "open", "url": I0_URL }),
        "T-13: {r}"
    );
    let recs = records(&st.record, "reg-cb");
    assert_eq!(recs.len(), 1, "T-13: 登録コマンドの起動が 1 回で無い");
    assert_eq!(launches(&st.record), 1, "T-13: 他の登録コマンドが起きた");
    assert_eq!(recs[0]["op"], "begin", "T-13: {}", recs[0]);
    assert_eq!(
        str_list(&recs[0]["keys"]),
        ["context", "input", "op"],
        "T-13"
    );
    assert_eq!(
        recs[0]["startContext"]["registrationId"],
        json!(id),
        "T-13: {}",
        recs[0]
    );
    assert!(
        recs[0]["startContext"]["callbackUrl"]
            .as_str()
            .is_some_and(|u| u.contains("/credential/callback")),
        "T-13: begin に callbackUrl が無い: {}",
        recs[0]
    );
    let state = state_of(&recs, 0);
    assert!(!state.is_empty(), "T-13: state が空");
    assert_no_leak("T-13", &r.to_string(), &[&state]);

    // T-14: callback の前の register_status は待機中で、登録コマンドは起きない
    let r = register_status(&a1, &id).await;
    assert_eq!(status(&r), "waiting", "T-14: {r}");
    assert_eq!(launches(&st.record), 1, "T-14: 登録コマンドが起きた");
    assert_no_leak("T-14", &r.to_string(), &[&state]);

    // T-27: 別の接続には、登録 ID が無い時と同じ結果。a1 の登録処理は変わらない
    let other = shape(&b1, "register_status", &id).await;
    let unknown = shape(&b1, "register_status", UNKNOWN_ID).await;
    assert_eq!(other, unknown, "T-27: 未知の登録 ID の結果と違う");
    assert!(
        !other.contains("\"waiting\""),
        "T-27: 別の接続に状態が見える: {other}"
    );
    assert_eq!(launches(&st.record), 1, "T-27: 登録コマンドが起きた");
    assert_eq!(
        status(&register_status(&a1, &id).await),
        "waiting",
        "T-27: a1 の状態が変わった"
    );

    // T-19: 違う state の callback では登録コマンドは起きず、記録は変わらない
    let (code, body) = callback(st.addr, "wrong-state-0000", CODE).await;
    assert_ne!(
        code, 404,
        "T-19: /credential/callback の route が無い: {body}"
    );
    assert_no_leak("T-19 の応答", &body, &[&state, "wrong-state-0000"]);
    assert_eq!(launches(&st.record), 1, "T-19: 登録コマンドが起きた");
    assert_eq!(
        status(&register_status(&a1, &id).await),
        "waiting",
        "T-19: 記録が変わった"
    );
    assert_eq!(launches(&st.record), 1, "T-19: 登録コマンドが起きた");

    // T-15: 正しい callback の後、登録コマンドが 1 回起き、completed になる
    let (code, body) = callback(st.addr, &state, CODE).await;
    assert_ne!(
        code, 404,
        "T-15: /credential/callback の route が無い: {body}"
    );
    assert_no_leak("T-15 の応答", &body, &[&state]);
    let r = settle(&a1, &id).await;
    assert_eq!(status(&r), "completed", "T-15: {r}");
    assert_eq!(
        r["structuredContent"]["registrationId"],
        json!(id),
        "T-15: {r}"
    );
    assert_no_leak("T-15", &r.to_string(), &[&state]);
    assert_eq!(st.put_calls(), 1, "T-15: completed の後 put が 1 回で無い");
    // T-28・T-29: 完了までの server の log に、合成の値・印・登録コマンドの stderr の印が無い
    assert_log_clean("T-28・T-29（T-15 まで）", &st, &[&state]);
    let recs = records(&st.record, "reg-cb");
    assert_eq!(recs.len(), 2, "T-15: resume が 1 回で無い");
    assert_eq!(recs[1]["op"], "resume", "T-15: {}", recs[1]);
    assert_eq!(recs[1]["eventType"], "callback", "T-15: {}", recs[1]);
    assert_eq!(
        recs[1]["context"]["mark"], CTX_MARK,
        "T-15: context が begin の物で無い"
    );
    let params = str_list(&recs[1]["paramKeys"]);
    assert!(
        params.contains(&"code") && !params.contains(&"state"),
        "T-15: params が違う: {params:?}"
    );

    // T-20: 完了の後の同じ state の callback では、登録コマンドは起きない
    let (_, body) = callback(st.addr, &state, CODE).await;
    assert_no_leak("T-20 の応答", &body, &[&state]);
    assert_eq!(
        status(&register_status(&a1, &id).await),
        "completed",
        "T-20"
    );
    assert_eq!(launches(&st.record), 2, "T-20: 登録コマンドが起きた");
    assert_eq!(
        st.put_calls(),
        1,
        "T-20: 完了後の同じ state の callback で put が増えた"
    );

    let _ = a1.cancel().await;
    let _ = b1.cancel().await;
}

/// T-21: callback の到着の後に register_status を 2 つ同時に呼んでも、登録コマンドは 1 回だけ起きる。
#[tokio::test]
async fn concurrent_status_resumes_once_t21() {
    let st = boot("t95-concurrent-status").await;
    let a1 = connect(st.addr, Some("proj-a")).await;
    let (id, r) = begin(&a1, "probe-cb", json!({ "target": "t1" })).await;
    assert_eq!(status(&r), "waiting", "{r}");
    let state = state_of(&records(&st.record, "reg-cb"), 0);
    callback(st.addr, &state, CODE).await;

    let (x, y) = tokio::join!(register_status(&a1, &id), register_status(&a1, &id));
    for r in [&x, &y] {
        assert!(matches!(status(r), "waiting" | "completed"), "T-21: {r}");
    }
    assert_eq!(status(&settle(&a1, &id).await), "completed", "T-21");
    assert_eq!(
        records(&st.record, "reg-cb").len(),
        2,
        "T-21: resume が 1 回で無い"
    );
    assert_eq!(launches(&st.record), 2, "T-21");

    let _ = a1.cancel().await;
}

/// T-16: 2 回の callback。2 回目の state は 1 回目と違い、1 回目の state の 2 度目の callback は受け付けない。
#[tokio::test]
async fn second_callback_uses_new_state_t16() {
    let st = boot("t95-second-callback").await;
    let a1 = connect(st.addr, Some("proj-a")).await;
    let (id, r) = begin(&a1, "probe-cb2", json!({})).await;
    assert_eq!(status(&r), "waiting", "T-16: {r}");
    let first = state_of(&records(&st.record, "reg-cb2"), 0);

    // 1 回目の callback の後、register_status で起こし直され、2 つ目の interaction で待機中に戻る
    callback(st.addr, &first, CODE).await;
    let mut last = Value::Null;
    for _ in 0..300 {
        last = register_status(&a1, &id).await;
        if records(&st.record, "reg-cb2").len() >= 2
            && last["structuredContent"]["action"].is_object()
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let recs = records(&st.record, "reg-cb2");
    assert_eq!(
        recs.len(),
        2,
        "T-16: 1 回目の resume が 1 回で無い（最後の結果: {last}）"
    );
    assert_eq!(status(&last), "waiting", "T-16: {last}");
    assert_eq!(recs[1]["eventType"], "callback", "T-16: {}", recs[1]);
    assert!(
        str_list(&recs[1]["keys"]).contains(&"start"),
        "T-16: resume に start が無い: {}",
        recs[1]
    );
    let second = state_of(&recs, 1);
    assert_ne!(second, first, "T-16: 2 回目の state が 1 回目と同じ");
    assert_eq!(
        recs[1]["context"],
        json!({ "mark": CTX_MARK, "n": 1 }),
        "T-16: context に Server の値が混ざった"
    );
    assert_no_leak("T-16", &last.to_string(), &[&first, &second]);

    // 1 回目の state の 2 度目の callback は受け付けない
    callback(st.addr, &first, CODE).await;
    assert_eq!(
        status(&register_status(&a1, &id).await),
        "waiting",
        "T-16: 使用済みの state で進んだ"
    );
    assert_eq!(
        launches(&st.record),
        2,
        "T-16: 使用済みの state で登録コマンドが起きた"
    );

    // 2 回目の state の callback で完了する
    callback(st.addr, &second, CODE).await;
    assert_eq!(status(&settle(&a1, &id).await), "completed", "T-16");
    assert_eq!(launches(&st.record), 3, "T-16: 起動の回数が 3 で無い");

    let _ = a1.cancel().await;
}

/// T-59・T-23: 取消は登録 ID を作った接続だけ。取消の後の callback では登録コマンドは起きない。
#[tokio::test]
async fn cancel_only_by_owner_then_callback_ignored_t59_t23() {
    let st = boot("t95-cancel").await;
    let a1 = connect(st.addr, Some("proj-a")).await;
    let b1 = connect(st.addr, Some("proj-b")).await;
    let (id, r) = begin(&a1, "probe-cb", json!({ "target": "t1" })).await;
    assert_eq!(status(&r), "waiting", "{r}");
    let state = state_of(&records(&st.record, "reg-cb"), 0);

    // T-59: b1 の取消は、登録 ID が無い時と同じ結果。a1 の登録処理は変わらない
    let other = shape(&b1, "register_cancel", &id).await;
    let unknown = shape(&b1, "register_cancel", UNKNOWN_ID).await;
    assert_eq!(other, unknown, "T-59: 未知の登録 ID の結果と違う");
    assert!(
        !other.contains("\"cancelled\""),
        "T-59: 別の接続が取り消せた: {other}"
    );
    assert_eq!(
        status(&register_status(&a1, &id).await),
        "waiting",
        "T-59: a1 の状態が変わった"
    );

    // T-59・T-23: a1 の取消と、その後の register_status は cancelled
    let r = call(&a1, "register_cancel", json!({ "registrationId": id })).await;
    assert_eq!(
        r["structuredContent"],
        json!({ "registrationId": id, "status": "cancelled" }),
        "T-59: {r}"
    );
    assert_eq!(
        status(&register_status(&a1, &id).await),
        "cancelled",
        "T-59"
    );

    // T-23: 取消の後の callback では登録コマンドは起きない
    let (_, body) = callback(st.addr, &state, CODE).await;
    assert_no_leak("T-23 の応答", &body, &[&state]);
    let r = register_status(&a1, &id).await;
    assert_eq!(status(&r), "cancelled", "T-23: {r}");
    assert_no_leak("T-23", &r.to_string(), &[&state]);
    assert_eq!(
        launches(&st.record),
        1,
        "T-23: 取消の後に登録コマンドが起きた"
    );

    let _ = a1.cancel().await;
    let _ = b1.cancel().await;
}

/// T-17・T-18: poll 型。`retryAfterMs` より前は起こさず、後は 1 回の register_status につき多くて 1 回起こす。
#[tokio::test]
async fn poll_flow_t17_t18() {
    let st = boot("t95-poll-flow").await;
    let a1 = connect(st.addr, Some("proj-a")).await;

    let (id, r) = begin(&a1, "probe-poll", json!({})).await;
    assert_eq!(status(&r), "waiting", "T-17: {r}");
    assert_eq!(
        r["structuredContent"]["action"],
        json!({ "type": "open", "url": I1_URL }),
        "T-17: {r}"
    );
    assert_no_leak("T-17 の開始", &r.to_string(), &[]);
    assert_eq!(
        records(&st.record, "reg-poll").len(),
        1,
        "T-17: begin が 1 回で無い"
    );

    // T-17: retryAfterMs より前の register_status は待機中で、登録コマンドは起きない
    let r = register_status(&a1, &id).await;
    assert_eq!(status(&r), "waiting", "T-17: {r}");
    assert_eq!(
        launches(&st.record),
        1,
        "T-17: 時刻の前に登録コマンドが起きた"
    );

    // T-18: 時刻の後は、1 回の呼出しにつき多くて 1 回。未完了の間は待機中、完了の後は completed
    tokio::time::sleep(Duration::from_millis(POLL_FIRST_MS + 200)).await;
    let mut last = Value::Null;
    for _ in 0..60 {
        let before = launches(&st.record);
        last = register_status(&a1, &id).await;
        let after = launches(&st.record);
        assert!(
            after - before <= 1,
            "T-18: 1 回の register_status で {} 回起きた",
            after - before
        );
        assert_no_leak("T-18", &last.to_string(), &[]);
        if status(&last) != "waiting" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    assert_eq!(status(&last), "completed", "T-18: {last}");
    // T-28・T-29: 完了までの server の log に、合成の値・印・登録コマンドの stderr の印が無い
    assert_log_clean("T-28・T-29（T-18 まで）", &st, &[]);
    assert!(
        last["structuredContent"]["action"].is_null(),
        "T-18: 完了の結果に action がある: {last}"
    );
    let recs = records(&st.record, "reg-poll");
    assert_eq!(
        recs.len(),
        3,
        "T-18: 起動が begin・poll・poll の 3 回で無い"
    );
    assert_eq!(launches(&st.record), 3, "T-18: 他の登録コマンドが起きた");
    for (i, rec) in recs.iter().enumerate().skip(1) {
        assert_eq!(rec["op"], "resume", "T-18: 起動 {i}: {rec}");
        assert_eq!(rec["eventType"], "poll", "T-18: 起動 {i}: {rec}");
        assert_eq!(
            rec["context"],
            json!({ "mark": CTX_MARK, "n": i - 1 }),
            "T-18: 起動 {i} の context が前の応答の物で無い"
        );
    }

    // 完了の後の register_status は起こさない
    assert_eq!(
        status(&register_status(&a1, &id).await),
        "completed",
        "T-18"
    );
    assert_eq!(
        launches(&st.record),
        3,
        "T-18: 完了の後に登録コマンドが起きた"
    );

    let _ = a1.cancel().await;
}

/// T-23 の poll 側（仕様 5.10）: 待機中の取消の後は、照会の時刻を過ぎても登録コマンドは起きない。
#[tokio::test]
async fn cancel_stops_polling() {
    let st = boot("t95-poll-cancel").await;
    let a1 = connect(st.addr, Some("proj-a")).await;
    let (id, r) = begin(&a1, "probe-poll", json!({})).await;
    assert_eq!(status(&r), "waiting", "{r}");

    let r = call(&a1, "register_cancel", json!({ "registrationId": id })).await;
    assert_eq!(
        r["structuredContent"],
        json!({ "registrationId": id, "status": "cancelled" }),
        "取消の結果: {r}"
    );
    tokio::time::sleep(Duration::from_millis(POLL_FIRST_MS + 200)).await;
    for _ in 0..3 {
        let r = register_status(&a1, &id).await;
        assert_eq!(status(&r), "cancelled", "取消の後: {r}");
        assert_no_leak("取消の後", &r.to_string(), &[]);
    }
    assert_eq!(launches(&st.record), 1, "取消の後に登録コマンドが起きた");

    let _ = a1.cancel().await;
}
