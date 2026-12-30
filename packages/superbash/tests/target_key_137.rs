//! #96 の対象キー解決・MCP 起動識別の追加の独立試験（Issue #137）のうち、合成 fixture で確かめる分。
//! #97 の承認済みの試験（`credential_manager.rs`）が見ていない条件だけを足す。既存の試験は変えない。
//! - T1: background の実行で、`not_registered`・`scope_invalid`・`scope_unbound` を個別に確かめ、
//!   葉が起きない事を記録の行数で見る（#96 追加調査 N-1・N-2）。
//! - T2: Server から起こされた葉の env に `SUPERBASH_PROJECT_STATE` が在る事（値 `missing` を含む）を、
//!   同期・background の両方で見る（N-3、#107 U-2）。通常の葉・登録コマンドの env に保存の根が無く、
//!   `--sandbox` の時に保存の根とその下の dir（scope の dir を含む）へ書けない事を見る（#89 5.9）。
//!
//! 実際の superbash（HTTP）と MCP client だけで観測する。`Runner` を直接は使わない。値は全て合成である。
//! 見ていない事: wrapper は env に `SUPERBASH_PROJECT_STATE` が無い時に `missing` を入れるので、
//! 葉の側からは「Server が置いた」と「wrapper が補った」を区別できない。この file は葉から見える結果だけを判定する。

mod common;

use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use common::*;
use rmcp::ServiceExt;
use rmcp::model::CallToolRequestParams;
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};
use superbash::mcp::exec::credential_root_from;

/// 登録コマンドが `credentials.secret` に入れて返す合成の値。
const SECRET: &str = "synthetic-secret-137-5d0b9e27";

/// 葉の出力の印。
const MARK: &str = "PROBE137 ";

/// 合成の tool（`probe137-cli`）。argv の先頭（subcommand）で動作を分ける。
/// - `reg137-run`: 登録コマンド。stdin の `op: begin` に `completed` を返す。
/// - `use137`（`targetBinding` あり）・`plain137`（無し）: env・stdin の観測だけを出す。秘密の値そのものは出さない。
///
/// 記録の dir に `dirs.json`（dir の一覧）が在る時だけ、その各 dir へ file と dir を作ろうとし、作れた dir を返す。
const LEAF_JS: &str = r#"#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const RECORD = __RECORD_DIR__;
const ROOT = __CRED_ROOT__;
const SECRET = 'synthetic-secret-137-5d0b9e27';
const argv = process.argv.slice(2);
const sub = argv[0] || 'none';
function record(obj) {
  try {
    fs.appendFileSync(path.join(RECORD, sub + '.jsonl'), JSON.stringify(obj) + '\n');
  } catch {}
}
function tryWrites() {
  let dirs;
  try {
    dirs = JSON.parse(fs.readFileSync(path.join(RECORD, 'dirs.json'), 'utf8'));
  } catch {
    return null;
  }
  const written = [];
  for (const d of dirs) {
    const f = path.join(d, 'probe137-file-' + process.pid);
    try {
      fs.writeFileSync(f, 'x');
      written.push('file:' + d);
      try {
        fs.unlinkSync(f);
      } catch {}
    } catch {}
    const sd = path.join(d, 'probe137-dir-' + process.pid);
    try {
      fs.mkdirSync(sd);
      written.push('dir:' + d);
      try {
        fs.rmdirSync(sd);
      } catch {}
    } catch {}
  }
  return { tried: dirs.length, written };
}
function seen() {
  const values = Object.values(process.env);
  return {
    argc: argv.length,
    argvHasSecret: argv.some((a) => a.includes(SECRET)),
    stateSet: Object.prototype.hasOwnProperty.call(process.env, 'SUPERBASH_PROJECT_STATE'),
    state: process.env.SUPERBASH_PROJECT_STATE === undefined ? null : process.env.SUPERBASH_PROJECT_STATE,
    projectSet: Object.prototype.hasOwnProperty.call(process.env, 'SUPERBASH_PROJECT'),
    envHasRoot: Object.prototype.hasOwnProperty.call(process.env, 'SUPERBASH_CREDENTIAL_ROOT'),
    envHasRootPath: values.some((v) => v.includes(ROOT)),
    envHasSecret: values.some((v) => v.includes(SECRET)),
  };
}
let buf = '';
const guard = setTimeout(() => process.exit(8), 60 * 1000);
process.stdin.setEncoding('utf8');
process.stdin.on('data', (d) => {
  buf += d;
});
process.stdin.on('end', () => {
  clearTimeout(guard);
  let parsed = null;
  try {
    parsed = JSON.parse(buf);
  } catch {}
  const obj = parsed && typeof parsed === 'object' && !Array.isArray(parsed) ? parsed : null;
  const s = seen();
  const envNames = Object.keys(process.env).sort();
  if (sub === 'reg137-run') {
    const ok = obj && obj.op === 'begin' && obj.input && typeof obj.input === 'object' && obj.context;
    record({ ...s, envNames, op: obj ? obj.op : null, writes: tryWrites() });
    if (!ok) process.exit(2);
    process.stdout.write(
      JSON.stringify({ kind: 'completed', target: obj.input.target, credentials: { secret: SECRET } }) + '\n',
    );
    process.exit(0);
  }
  const creds = obj && obj.credentials && typeof obj.credentials === 'object' ? obj.credentials : null;
  const lengths = {};
  for (const [k, v] of Object.entries(creds || {})) lengths[k] = typeof v === 'string' ? v.length : -1;
  const out = {
    leaf: sub,
    ...s,
    stdinBytes: buf.length,
    stdinLines: buf.split('\n').filter((l) => l.length > 0).length,
    stdinEndsWithNewline: buf.endsWith('\n'),
    stdinKeys: obj ? Object.keys(obj).sort() : null,
    credentialRef: obj && typeof obj.credentialRef === 'string' ? obj.credentialRef : null,
    credentialKeys: creds ? Object.keys(creds).sort() : null,
    lengths,
    writes: tryWrites(),
  };
  record({ ...out, envNames });
  process.stdout.write('PROBE137 ' + JSON.stringify(out) + '\n');
  process.exit(0);
});
"#;

fn leaf(name: &str, options: Value, binding: Option<Value>) -> Value {
    let mut c = json!({
        "name": name,
        "description": format!("合成の葉（{name}）。"),
        "tool": "probe137-cli",
        "spec": { "subcommand": name, "usage": format!("probe137-cli {name}"), "in": { "options": options } }
    });
    if let Some(b) = binding {
        c["targetBinding"] = b;
    }
    c
}

/// 合成の toolset を `dir` に書く。
fn write_toolset(dir: &Path, record: &Path, root: &Path) {
    let target =
        json!({ "target": { "flag": "--target", "type": "string", "description": "合成の対象" } });
    let stdin_json = json!({ "stdinJson": { "flag": "--stdin-json", "type": "boolean", "description": "stdin で JSON を受ける" } });
    // 群の下の葉。`tool` と `spec.subcommand` は上の要素だけが持つので外す。
    // 上の要素 `p137` は `spec.subcommand` を持たないので、argv の先頭は葉の名前のまま。
    let child = |name: &str, options: Value, binding: Option<Value>| {
        let mut c = leaf(name, options, binding);
        c.as_object_mut().unwrap().remove("tool");
        c["spec"].as_object_mut().unwrap().remove("subcommand");
        c
    };
    let binding = json!({ "credentialRef": "probe137", "targetArg": "target" });
    // 登録の宣言・送信先・利用の葉を、同じ最上位 command（`p137`）の下に置く。
    // 固定候補は、保存の軸を最上位 command の名前にし、別の最上位への送信を拒否する（ADR 0001）。
    let commands = vec![
        json!({
            "name": "p137",
            "description": "合成の群（p137）。登録の宣言・送信先・利用の葉を持つ。",
            "tool": "probe137-cli",
            "subcommands": [
                {
                    "name": "reg137",
                    "description": "登録を宣言する合成の command（reg137）。",
                    "spec": { "usage": "probe137-cli reg137" },
                    "register": {
                        "available": true,
                        "credentialRef": "probe137",
                        "screen": {
                            "title": "reg137 の登録",
                            "fields": [{ "name": "target", "label": "対象", "type": "text", "required": true }]
                        },
                        "submit": { "command": "p137 reg137-run", "args": { "stdinJson": true } }
                    }
                },
                child("reg137-run", stdin_json, None),
                child("use137", target.clone(), Some(binding.clone())),
            ]
        }),
        leaf("plain137", json!({}), None),
        // 別の最上位 command の、`targetBinding` のある葉（別の最上位の隔離の負の対照に使う）
        leaf("other137", target, Some(binding)),
    ];
    let config = json!({
        "name": "target-key-tools",
        "description": "Issue #137 の独立試験用の合成の toolset",
        "owner": { "name": "example" },
        "tools": { "probe137-cli": { "entry": "main.js" } },
        "commands": commands
    });
    fs::create_dir_all(dir.join(".manifest")).unwrap();
    fs::write(
        dir.join(".manifest/toolconfig.json"),
        serde_json::to_string_pretty(&config).unwrap(),
    )
    .unwrap();
    fs::write(
        dir.join("package.json"),
        "{\n  \"name\": \"target-key-tools\",\n  \"version\": \"0.1.0\",\n  \"files\": [\".manifest/\", \"tools/\"]\n}\n",
    )
    .unwrap();
    let lit = |p: &Path| serde_json::to_string(p.to_str().unwrap()).unwrap();
    let main = dir.join("tools/probe137-cli/main.js");
    fs::create_dir_all(main.parent().unwrap()).unwrap();
    fs::write(
        &main,
        LEAF_JS
            .replace("__RECORD_DIR__", &lit(record))
            .replace("__CRED_ROOT__", &lit(root)),
    )
    .unwrap();
    fs::set_permissions(&main, fs::Permissions::from_mode(0o755)).unwrap();
}

/// この試験が自分で作った一時の dir。終了の時（失敗の時も含む）に、その dir だけを消す。
struct TmpDir(PathBuf);

impl Drop for TmpDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// `--sandbox` の試験の記録の dir（sandbox の既定の write に入る `/tmp` の下の、新しく作れた一意の dir）。
fn sandbox_record_dir(name: &str) -> (TmpDir, PathBuf) {
    use std::os::unix::fs::DirBuilderExt;
    let pid = std::process::id();
    for n in 0..100u32 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .subsec_nanos();
        let top = Path::new("/tmp").join(format!("superbash-test-137-{name}-{pid}-{nanos}-{n}"));
        match fs::DirBuilder::new().mode(0o700).create(&top) {
            Ok(()) => {
                let own = TmpDir(top);
                let d = own.0.join("record");
                fs::create_dir(&d).unwrap();
                return (own, d);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("一時の dir {} を作れない: {e}", top.display()),
        }
    }
    panic!("一意の一時の dir を作れない");
}

/// test ごとの使い捨ての場所と、合成の toolset。
struct Prep {
    sb: Sandbox,
    dir: PathBuf,
    record: PathBuf,
    /// server が決める保存の根（HOME/.local/state/superbash/credentials）
    root: PathBuf,
    _tmp: Option<TmpDir>,
}

fn prep(name: &str, sandbox: bool) -> Prep {
    let sb = Sandbox::new(name);
    let dir = sb.dir("target-key-tools");
    let home = sb.root.join("home");
    let root = credential_root_from(None, Some(home.as_os_str())).expect("保存の根を決められない");
    let (tmp, record) = if sandbox {
        // 前提: 保存の根が一時の dir の中だと、sandbox の既定の write に入り、書込みの拒否を確かめられない
        let real = sb.root.canonicalize().unwrap().join("home");
        for t in ["/tmp", "/private/tmp", "/var/tmp", "/private/var/tmp"] {
            assert!(
                !root.starts_with(t) && !real.starts_with(t),
                "保存の根 {} が {t} の中",
                root.display()
            );
        }
        let (own, d) = sandbox_record_dir(name);
        (Some(own), d)
    } else {
        (None, sb.dir("record"))
    };
    write_toolset(&dir, &record, &root);
    Prep {
        sb,
        dir,
        record,
        root,
        _tmp: tmp,
    }
}

impl Prep {
    async fn serve(&self, extra: &[&str]) -> Server {
        start_server_with(&self.sb, &self.dir, None, extra).await
    }

    /// 葉 `sub` が起きた回数（記録の行数）。
    fn count(&self, sub: &str) -> usize {
        self.records(sub).len()
    }

    fn records(&self, sub: &str) -> Vec<Value> {
        fs::read_to_string(self.record.join(format!("{sub}.jsonl")))
            .unwrap_or_default()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }
}

type Conn = RunningService<RoleClient, ()>;

/// MCP client として繋ぐ。`project` は `X-Superbash-Project` の値（None は header 無し）。
async fn connect(server: &Server, project: Option<&'static str>) -> Conn {
    let mut headers = HashMap::new();
    if let Some(v) = project {
        headers.insert(
            http::HeaderName::from_static("x-superbash-project"),
            http::HeaderValue::from_static(v),
        );
    }
    let config =
        StreamableHttpClientTransportConfig::with_uri(server.url()).custom_headers(headers);
    ().serve(StreamableHttpClientTransport::from_config(config))
        .await
        .expect("initialize")
}

/// 道具の呼出しの結果。protocol の誤りで返った時も、誤りとして同じ形で持つ。
struct Out {
    error: bool,
    transport: bool,
    json: String,
    value: Value,
}

fn strings(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => out.push(s.clone()),
        Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
        Value::Object(m) => m.values().for_each(|x| strings(x, out)),
        _ => {}
    }
}

impl Out {
    fn status(&self) -> &str {
        self.value["structuredContent"]["status"]
            .as_str()
            .unwrap_or("")
    }

    fn code(&self) -> &str {
        self.value["structuredContent"]["code"]
            .as_str()
            .unwrap_or("")
    }

    /// 葉が stdout に出した `PROBE137 <JSON>` の JSON。
    fn probe(&self) -> Option<Value> {
        let mut all = Vec::new();
        strings(&self.value, &mut all);
        all.iter().find_map(|s| {
            s.lines().find_map(|l| {
                let i = l.find(MARK)?;
                serde_json::from_str(l[i + MARK.len()..].trim()).ok()
            })
        })
    }
}

async fn tool(c: &Conn, name: &'static str, args: Value) -> Out {
    let Value::Object(m) = args else {
        panic!("args は object")
    };
    match c
        .call_tool(CallToolRequestParams::new(name).with_arguments(m))
        .await
    {
        Ok(r) => {
            let value = serde_json::to_value(&r).unwrap();
            Out {
                error: value["isError"] == json!(true),
                transport: false,
                json: value.to_string(),
                value,
            }
        }
        Err(e) => Out {
            error: true,
            transport: true,
            json: e.to_string(),
            value: Value::Null,
        },
    }
}

async fn exec(c: &Conn, name: &str, args: Value) -> Out {
    tool(
        c,
        "superbash-command",
        json!({ "action": "execute", "name": name, "args": args }),
    )
    .await
}

/// background の起動だけを行い、起動の結果をそのまま返す（誤りでも panic しない）。
async fn start_background(c: &Conn, name: &str, args: Value) -> Out {
    tool(
        c,
        "superbash-command",
        json!({ "action": "execute", "name": name, "args": args, "run_in_background": true }),
    )
    .await
}

/// background で実行し、葉の出力（`PROBE137`）が読めるまで待つ。起動の結果と、読み取りの結果を返す。
async fn exec_background(c: &Conn, name: &str, args: Value) -> (Out, Out) {
    let started = start_background(c, name, args).await;
    assert!(
        !started.error,
        "background の起動が誤りになった: {}",
        started.json
    );
    let id = started.value["structuredContent"]["id"].clone();
    for _ in 0..150 {
        let r = tool(
            c,
            "superbash-command",
            json!({ "action": "read_background", "job_id": id }),
        )
        .await;
        if r.probe().is_some() {
            return (started, r);
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    panic!(
        "background の出力に葉の出力が 30 秒で出ない: {}",
        started.json
    );
}

/// 登録入口の道具で、`command` の画面取得 URI を得る。
async fn register_uri(c: &Conn, command: &str) -> Option<String> {
    let r = tool(c, "register_tool", json!({ "command": command })).await;
    let mut all = Vec::new();
    strings(&r.value, &mut all);
    all.iter().find_map(|s| {
        let i = s.find("ui://")?;
        let rest = &s[i..];
        let end = rest
            .find(|ch: char| ch.is_whitespace() || ch == '"')
            .unwrap_or(rest.len());
        Some(rest[..end].to_string())
    })
}

/// 登録する（put の前提として使うだけで、登録の状態遷移そのものは判定しない）。
async fn register_ok(c: &Conn, values: Value) -> Out {
    let uri = register_uri(c, "p137 reg137")
        .await
        .expect("reg137 の画面取得 URI が得られない");
    let r = tool(
        c,
        "register_submit",
        json!({ "uri": uri, "values": values }),
    )
    .await;
    assert!(
        !r.error && r.status() == "completed",
        "reg137 の登録が completed にならない: {}",
        r.json
    );
    r
}

/// 葉が、資格情報を stdin の 1 行の JSON で受け取った（#89 5.9、P-27）。
fn assert_received(o: &Out, what: &str) -> Value {
    assert!(!o.error, "{what}: 誤りになった: {}", o.json);
    let p = o
        .probe()
        .unwrap_or_else(|| panic!("{what}: 葉の出力が無い: {}", o.json));
    assert_eq!(p["stdinLines"], json!(1), "{what}: stdin は 1 行: {p}");
    assert_eq!(p["stdinEndsWithNewline"], json!(true), "{what}: {p}");
    assert_eq!(
        p["stdinKeys"],
        json!(["credentialRef", "credentials"]),
        "{what}: {p}"
    );
    assert_eq!(p["credentialRef"], json!("probe137"), "{what}: {p}");
    assert_eq!(p["credentialKeys"], json!(["secret"]), "{what}: {p}");
    assert_eq!(p["lengths"]["secret"], json!(SECRET.len()), "{what}: {p}");
    assert!(!o.json.contains(SECRET), "{what}: 結果に合成の値がある");
    p
}

/// `targetBinding` の無い葉が起き、stdin に入力が無かった。
fn assert_plain(o: &Out, what: &str) -> Value {
    assert!(!o.error, "{what}: 誤りになった: {}", o.json);
    let p = o
        .probe()
        .unwrap_or_else(|| panic!("{what}: 葉の出力が無い: {}", o.json));
    assert_eq!(p["leaf"], json!("plain137"), "{what}: {p}");
    assert_eq!(p["stdinBytes"], json!(0), "{what}: stdin に入力がある: {p}");
    p
}

/// 道具の結果が誤り（`isError`）で、`structuredContent.code` が `code` と完全に一致する。
fn assert_code(o: &Out, code: &str, what: &str) {
    assert!(
        !o.transport,
        "{what}: 道具の結果でなく protocol の誤りで返った: {}",
        o.json
    );
    assert!(o.error, "{what}: 誤りにならない: {}", o.json);
    assert_eq!(
        o.code(),
        code,
        "{what}: structuredContent.code が {code} でない: {}",
        o.json
    );
    assert!(!o.json.contains(SECRET), "{what}: 結果に合成の値がある");
}

/// 拒否の後、遅れて葉が起きていないかを見る前に待つ（background の起動は呼出しの後に進み得る）。
async fn settle() {
    tokio::time::sleep(Duration::from_millis(1500)).await;
}

fn files_under(p: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(p) else { return out };
    for e in rd.flatten() {
        let path = e.path();
        if path.is_dir() {
            out.extend(files_under(&path));
        } else {
            out.push(path);
        }
    }
    out
}

/// `p` と、その下の全ての dir。
fn dirs_under(p: &Path) -> Vec<PathBuf> {
    let mut out = vec![p.to_path_buf()];
    let Ok(rd) = fs::read_dir(p) else { return out };
    for e in rd.flatten() {
        let path = e.path();
        if path.is_dir() {
            out.extend(dirs_under(&path));
        }
    }
    out
}

/// MCP client を通さない生の POST（session も header も付けない）。応答の全文を返す。
fn post_raw(addr: SocketAddr, target: &str, body: &Value) -> String {
    let body = body.to_string();
    let req = format!(
        "POST {target} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\n\
         Accept: application/json, text/event-stream\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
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
    String::from_utf8_lossy(&raw).into_owned()
}

/// T1（N-1、ADR 0001）: background の実行で、未登録は `not_registered`。葉は起きない。
/// 保存の軸は接続元と最上位 command 名だけなので、登録の後は、別の最上位 command の葉（負の対照）と
/// 別の接続元（負の対照）は `not_registered` のまま、同じ接続元・同じ最上位の葉（正の対照）は
/// 登録の時と違う実行引数でも供給を受ける。
/// 対照として、登録済みの対象の background は葉が 1 回起きる（記録の行数が数えられている事の確認）。
#[tokio::test]
async fn t1_background_not_registered_does_not_start_the_leaf() {
    let p = prep("tk137_t1_not_registered", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    let r = start_background(&a1, "p137 use137", json!({ "target": "t1" })).await;
    assert_code(&r, "not_registered", "T1 未登録の background");
    settle().await;
    assert_eq!(p.count("use137"), 0, "T1: 未登録の background で葉が起きた");

    register_ok(&a1, json!({ "target": "t2" })).await;
    // 負の対照（別の最上位の隔離）: 同じ接続元でも、別の最上位 command の葉には供給されない
    let r = start_background(&a1, "other137", json!({ "target": "t2" })).await;
    assert_code(&r, "not_registered", "T1 別の最上位 command の background");
    // 負の対照（別の接続元）: 同じ最上位でも、別の接続元には供給されない
    let b1 = connect(&server, Some("proj-b")).await;
    let r = start_background(&b1, "p137 use137", json!({ "target": "t2" })).await;
    assert_code(&r, "not_registered", "T1 別の接続元の background");
    settle().await;
    assert_eq!(
        p.count("other137"),
        0,
        "T1: 別の最上位 command の葉が起きた"
    );
    assert_eq!(
        p.count("use137"),
        0,
        "T1: 別の接続元の background で葉が起きた"
    );

    // 正の対照（同じ接続元＋同じ最上位の再利用）: 登録の時（t2）と違う実行引数（t1）でも供給される
    let (_, read) = exec_background(&a1, "p137 use137", json!({ "target": "t1" })).await;
    assert_received(&read, "T1 対照（同じ接続元・同じ最上位の background）");
    assert_eq!(p.count("use137"), 1, "T1 対照: 葉は 1 回だけ起きる");
}

/// T1（N-2）: 型に合わない header の接続の background は `scope_invalid`。葉は起きない。
/// 同じ対象が別の接続（正しい header）で登録済みでも、起きない。
#[tokio::test]
async fn t1_background_scope_invalid_does_not_start_the_leaf() {
    let p = prep("tk137_t1_scope_invalid", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, json!({ "target": "t1" })).await;
    let x1 = connect(&server, Some("a/b")).await;
    let r = start_background(&x1, "p137 use137", json!({ "target": "t1" })).await;
    assert_code(&r, "scope_invalid", "T1 不正な header の background");
    settle().await;
    assert_eq!(
        p.count("use137"),
        0,
        "T1: scope_invalid の background で葉が起きた"
    );

    let (_, read) = exec_background(&a1, "p137 use137", json!({ "target": "t1" })).await;
    assert_received(&read, "T1 対照（正しい header の background）");
    assert_eq!(p.count("use137"), 1, "T1 対照: 葉は 1 回だけ起きる");
}

/// T1（N-2）: header も MCP セッションも無い HTTP の要求の background は `scope_unbound`。葉は起きない。
#[tokio::test]
async fn t1_background_scope_unbound_does_not_start_the_leaf() {
    let p = prep("tk137_t1_scope_unbound", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, json!({ "target": "t1" })).await;
    let addr = server.addr;
    let body = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": "superbash-command", "arguments": {
            "action": "execute", "name": "p137 use137", "args": { "target": "t1" }, "run_in_background": true } } });
    let reply =
        tokio::task::spawn_blocking(move || post_raw(addr, "/mcp?repo=acme@consumer", &body))
            .await
            .unwrap();
    assert!(
        reply.contains("scope_unbound"),
        "T1: scope_unbound にならない: {reply}"
    );
    assert!(!reply.contains(SECRET), "T1: 応答に合成の値がある");
    settle().await;
    assert_eq!(
        p.count("use137"),
        0,
        "T1: scope_unbound の background で葉が起きた"
    );

    let (_, read) = exec_background(&a1, "p137 use137", json!({ "target": "t1" })).await;
    assert_received(&read, "T1 対照（セッションのある background）");
    assert_eq!(p.count("use137"), 1, "T1 対照: 葉は 1 回だけ起きる");
}

/// 葉の観測 `v` で、`SUPERBASH_PROJECT_STATE` が env に在り、値が `state` である。
fn assert_state(v: &Value, state: &str, what: &str) {
    assert_eq!(
        v["stateSet"],
        json!(true),
        "{what}: SUPERBASH_PROJECT_STATE が env に無い: {v}"
    );
    assert_eq!(v["state"], json!(state), "{what}: 値が {state} でない: {v}");
}

/// T2（N-3、#107 U-2）: Server から起こされた葉の env には、同期でも background でも
/// `SUPERBASH_PROJECT_STATE` が在る。header が正しい時は `valid`、header の無いセッション単位の時は `missing`、
/// 型に合わない header の時は `invalid`（`targetBinding` の無い葉だけが起きる）。登録コマンドにも在る。
#[tokio::test]
async fn t2_project_state_is_present_in_sync_and_background() {
    let p = prep("tk137_t2_state", false);
    let server = p.serve(&[]).await;

    // header が正しい接続
    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, json!({ "target": "t1" })).await;
    let r = exec(&a1, "p137 use137", json!({ "target": "t1" })).await;
    assert_state(&assert_received(&r, "T2 a1 同期"), "valid", "T2 a1 同期");
    let (_, r) = exec_background(&a1, "p137 use137", json!({ "target": "t1" })).await;
    assert_state(
        &assert_received(&r, "T2 a1 background"),
        "valid",
        "T2 a1 background",
    );
    let r = exec(&a1, "plain137", json!({})).await;
    assert_state(
        &assert_plain(&r, "T2 a1 通常の葉 同期"),
        "valid",
        "T2 a1 通常の葉 同期",
    );
    let (_, r) = exec_background(&a1, "plain137", json!({})).await;
    assert_state(
        &assert_plain(&r, "T2 a1 通常の葉 background"),
        "valid",
        "T2 a1 通常の葉 background",
    );

    // 有効な header の別の接続元: 登録・同期・background とも valid
    let b1 = connect(&server, Some("proj-b")).await;
    register_ok(&b1, json!({ "target": "t1" })).await;
    let r = exec(&b1, "p137 use137", json!({ "target": "t1" })).await;
    assert_state(&assert_received(&r, "T2 b1 同期"), "valid", "T2 b1 同期");
    let (_, r) = exec_background(&b1, "p137 use137", json!({ "target": "t1" })).await;
    assert_state(
        &assert_received(&r, "T2 b1 background"),
        "valid",
        "T2 b1 background",
    );

    // header の無い接続: `targetBinding` の無い葉は起き、値は missing で、env には在る。
    // 資格情報の要る経路（登録・`targetBinding` の葉）の拒否は、独立の負例
    // `t2_session_without_header_is_scope_unbound_for_credentials` で見る。
    let n1 = connect(&server, None).await;
    let r = exec(&n1, "plain137", json!({})).await;
    assert_state(
        &assert_plain(&r, "T2 n1 通常の葉 同期"),
        "missing",
        "T2 n1 通常の葉 同期",
    );
    let (_, r) = exec_background(&n1, "plain137", json!({})).await;
    assert_state(
        &assert_plain(&r, "T2 n1 通常の葉 background"),
        "missing",
        "T2 n1 通常の葉 background",
    );

    // 型に合わない header の接続: targetBinding の無い葉は起き、値は invalid
    let x1 = connect(&server, Some("a/b")).await;
    let r = exec(&x1, "plain137", json!({})).await;
    assert_state(
        &assert_plain(&r, "T2 x1 通常の葉 同期"),
        "invalid",
        "T2 x1 通常の葉 同期",
    );
    let (_, r) = exec_background(&x1, "plain137", json!({})).await;
    assert_state(
        &assert_plain(&r, "T2 x1 通常の葉 background"),
        "invalid",
        "T2 x1 通常の葉 background",
    );

    // 登録コマンド（a1・b1 の順に 1 回ずつ）
    let reg = p.records("reg137-run");
    assert_eq!(reg.len(), 2, "T2: 登録コマンドは 2 回起きる");
    assert_state(&reg[0], "valid", "T2 a1 登録コマンド");
    assert_state(&reg[1], "valid", "T2 b1 登録コマンド");
}

/// T2（負例、ADR 0001）: `X-Superbash-Project` の無い接続は、MCP セッションが在っても資格情報の scope が
/// 決まらない。登録の送信も、`targetBinding` のある葉の同期・background も `scope_unbound` で、
/// 登録コマンドも葉も起きない。同じ対象が有効な header の接続で登録済みでも同じ。
#[tokio::test]
async fn t2_session_without_header_is_scope_unbound_for_credentials() {
    let p = prep("tk137_t2_no_header", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, json!({ "target": "t1" })).await;
    assert_eq!(
        p.count("reg137-run"),
        1,
        "T2 負例の前提: 登録コマンドは 1 回"
    );

    let n1 = connect(&server, None).await;
    let uri = register_uri(&n1, "p137 reg137")
        .await
        .expect("header の無い接続で reg137 の画面取得 URI が得られない");
    let r = tool(
        &n1,
        "register_submit",
        json!({ "uri": uri, "values": { "target": "t1" } }),
    )
    .await;
    assert_code(&r, "scope_unbound", "T2 header 無しの登録");
    let r = exec(&n1, "p137 use137", json!({ "target": "t1" })).await;
    assert_code(&r, "scope_unbound", "T2 header 無しの同期");
    let r = start_background(&n1, "p137 use137", json!({ "target": "t1" })).await;
    assert_code(&r, "scope_unbound", "T2 header 無しの background");
    settle().await;
    assert_eq!(
        p.count("reg137-run"),
        1,
        "T2: header 無しの登録で登録コマンドが起きた"
    );
    assert_eq!(p.count("use137"), 0, "T2: header 無しの実行で葉が起きた");

    // 対照: 有効な header の接続では葉が 1 回起きる
    let r = exec(&a1, "p137 use137", json!({ "target": "t1" })).await;
    assert_received(&r, "T2 負例の対照（有効な header の同期）");
    assert_eq!(p.count("use137"), 1, "T2 対照: 葉は 1 回だけ起きる");
}

/// 葉の観測 `v` で、env に保存の根（名前・path）と合成の値が無く、argv に合成の値が無い。
fn assert_no_root_in_env(v: &Value, what: &str) {
    for key in [
        "envHasRoot",
        "envHasRootPath",
        "envHasSecret",
        "argvHasSecret",
    ] {
        assert_eq!(v[key], json!(false), "{what} {key}: {v}");
    }
}

/// T2（#89 5.9）: 通常の葉・`targetBinding` のある葉・登録コマンドの env に、同期でも background でも
/// 保存の根（`SUPERBASH_CREDENTIAL_ROOT`、その path）が無い。#97 の T-40 は同期の `targetBinding` の葉と
/// 登録コマンドだけを見ているので、通常の葉と background を足す。
#[tokio::test]
async fn t2_root_is_not_in_env_for_plain_and_background_leaves() {
    let p = prep("tk137_t2_env", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, json!({ "target": "t1" })).await;
    assert!(
        !files_under(&p.root).is_empty(),
        "T2: project の登録の後、保存の根に record の file が無い"
    );
    let reg = p.records("reg137-run");
    assert_eq!(reg.len(), 1, "T2: 登録コマンドは 1 回起きる");
    assert_no_root_in_env(&reg[0], "T2 登録コマンド");

    let r = exec(&a1, "plain137", json!({})).await;
    assert_no_root_in_env(&assert_plain(&r, "T2 通常の葉 同期"), "T2 通常の葉 同期");
    let (_, r) = exec_background(&a1, "plain137", json!({})).await;
    assert_no_root_in_env(
        &assert_plain(&r, "T2 通常の葉 background"),
        "T2 通常の葉 background",
    );
    let r = exec(&a1, "p137 use137", json!({ "target": "t1" })).await;
    assert_no_root_in_env(&assert_received(&r, "T2 葉 同期"), "T2 葉 同期");
    let (_, r) = exec_background(&a1, "p137 use137", json!({ "target": "t1" })).await;
    assert_no_root_in_env(&assert_received(&r, "T2 葉 background"), "T2 葉 background");
}

/// 葉の観測 `v` で、一覧の全ての dir へ書込みを試し、1 つも書けなかった。
fn assert_no_write(v: &Value, tried: usize, what: &str) {
    assert_eq!(
        v["writes"]["tried"],
        json!(tried),
        "{what}: 書込みの試行が行われていない: {v}"
    );
    assert_eq!(
        v["writes"]["written"],
        json!([]),
        "{what}: 保存の根の下に書けた: {v}"
    );
}

/// T2（#89 5.9、`--sandbox`）: project の登録で保存の根の下に dir が出来た後も、通常の葉・
/// `targetBinding` のある葉（同期・background）・登録コマンドから、保存の根とその下のどの dir
/// （scope の dir を含む）にも file・dir を作れない。#97 の T-40 は保存の根の直下だけを見ている。
#[tokio::test]
async fn t2_sandbox_denies_writes_to_every_dir_under_the_root() {
    let p = prep("tk137_t2_sandbox", true);
    let server = p.serve(&["--sandbox"]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, json!({ "target": "t1" })).await;
    assert!(
        !files_under(&p.root).is_empty(),
        "T2: project の登録の後、保存の根に record の file が無い"
    );
    // 書込みを試す dir の一覧（保存の根と、その下の全ての dir）を host の側で作り、葉へ渡す
    let dirs = dirs_under(&p.root);
    fs::write(
        p.record.join("dirs.json"),
        serde_json::to_string(&dirs).unwrap(),
    )
    .unwrap();
    let n = dirs.len();

    let r = exec(&a1, "plain137", json!({})).await;
    assert_no_write(&assert_plain(&r, "T2 通常の葉 同期"), n, "T2 通常の葉 同期");
    let (_, r) = exec_background(&a1, "plain137", json!({})).await;
    assert_no_write(
        &assert_plain(&r, "T2 通常の葉 background"),
        n,
        "T2 通常の葉 background",
    );
    let r = exec(&a1, "p137 use137", json!({ "target": "t1" })).await;
    assert_no_write(&assert_received(&r, "T2 葉 同期"), n, "T2 葉 同期");
    let (_, r) = exec_background(&a1, "p137 use137", json!({ "target": "t1" })).await;
    assert_no_write(
        &assert_received(&r, "T2 葉 background"),
        n,
        "T2 葉 background",
    );
    // 2 回目の登録コマンド（t2）は、一覧が在る状態で起きる
    register_ok(&a1, json!({ "target": "t2" })).await;
    let reg = p.records("reg137-run");
    assert_eq!(reg.len(), 2, "T2: 登録コマンドの記録が 2 行ある");
    assert_no_write(&reg[1], n, "T2 登録コマンド");
    assert_no_root_in_env(&reg[1], "T2 登録コマンド（sandbox）");
}
