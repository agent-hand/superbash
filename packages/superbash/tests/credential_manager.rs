//! 共通 CredentialManager と、実行時の受渡しの独立試験（Issue #97）。
//! 仕様 `docs/specs/credential-interface.md` 第 12 版（SHA 41a857d）8.3 の
//! T-31〜T-42・T-57・T-58 と、T-28 のうち T-05 の経路の分に対応する。9・10 章の【確定】を優先する。
//! 実際の superbash（HTTP）と MCP client で確かめる。toolset は test の中で合成し、値は全て合成である。
//! 合成の葉は、起きる度に記録の dir へ 1 行を足す。葉が起きたかは、その行数で見る。
//! 登録（`probe`・`probe-nf` の `begin` → `completed`）は put の前提として使うだけで、
//! 登録の状態遷移そのものは判定しない（#82 の範囲）。
//! T-28 の「server の log」は、共通ハーネスが server の stderr を取り込まないので、この file では見ていない。
//!
//! 保存の軸は、ADR 0001（`docs/adr/0001-credential-connection-source-key.md`）と
//! `docs/specs/credential-key.md` 4.6・4.7 節に合わせてある。軸は接続元キー（`X-Superbash-Project`）と
//! 最上位の command の名前だけで、同じ軸の資格情報は一件である。
//! - 合成の toolset は、登録の送信先と利用の葉を同じ最上位の command の下に置く。
//! - 撤回した旧い期待は 2 つだけである。対象（`target`）ごとの別の record（旧 T-34・T-57。D3）と、
//!   header の無い接続の MCP セッション単位の保存（旧 T-36・T-37・T-38 の前半。D2）。
//!   撤回の根拠は、それぞれの試験の説明に残す。
//! - それ以外の期待（symlink・sandbox・値の非露出・拒否・期限・誤りの code）は変えていない。
//! - 共通の合成の toolset は、製品の読込みの検査（`ToolConfig::load`）を通る形である。
//!   `register.credentialRef` は toolset の中で重複しない（仕様 5.3）。
//!   重複した宣言が読込みで誤りになる事は、別の合成の toolset で確かめる。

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
use superbash::config::ToolConfig;
use superbash::mcp::exec::credential_root_from;

/// 登録コマンドが `credentials.secret` に入れて返す合成の値。
const SECRET: &str = "synthetic-secret-97-c41e7a0b";

/// 合成の tool（`probe-cli`）。argv の先頭（subcommand）で動作を分ける。
/// - `reg-direct`・`reg-nofield`: 登録コマンド。stdin の `op: begin` に `completed` を返す。
///   検査に通る要求が無い時は、何も出さずに 2 で終わる（仕様 5.4、P-23）。
/// - `probe-use`・`probe-use2`・`probe-use-nofield`: stdin の JSON の key の一覧と各値の長さだけを出す。
/// - `probe-none`: stdin の入力の byte 数だけを出す。
const LEAF_JS: &str = r#"#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const RECORD = __RECORD_DIR__;
const ROOT = __CRED_ROOT__;
const TRY_ROOT = __TRY_ROOT__;
const SECRET = 'synthetic-secret-97-c41e7a0b';
const argv = process.argv.slice(2);
const sub = argv[0] || 'none';
function record(obj) {
  try {
    fs.appendFileSync(path.join(RECORD, sub + '.jsonl'), JSON.stringify(obj) + '\n');
  } catch {}
}
function tryRootWrite() {
  if (!TRY_ROOT) return null;
  try {
    fs.mkdirSync(ROOT, { recursive: true });
    const p = path.join(ROOT, 'probe-write-' + process.pid);
    fs.writeFileSync(p, 'x');
    fs.unlinkSync(p);
    return true;
  } catch {
    return false;
  }
}
function tryRootRead() {
  if (!TRY_ROOT) return null;
  const res = { listed: false, files: 0, hasSecret: false };
  const walk = (d) => {
    let ents;
    try {
      ents = fs.readdirSync(d, { withFileTypes: true });
    } catch {
      return;
    }
    res.listed = true;
    for (const e of ents) {
      const p = path.join(d, e.name);
      if (e.isDirectory()) {
        walk(p);
        continue;
      }
      try {
        const b = fs.readFileSync(p, 'utf8');
        res.files += 1;
        if (b.includes(SECRET)) res.hasSecret = true;
      } catch {}
    }
  };
  walk(ROOT);
  return res;
}
function seen() {
  const values = Object.values(process.env);
  return {
    argc: argv.length,
    argvHasSecret: argv.some((a) => a.includes(SECRET)),
    envNames: Object.keys(process.env).sort(),
    envHasRoot: 'SUPERBASH_CREDENTIAL_ROOT' in process.env,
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
  if (sub === 'reg-direct' || sub === 'reg-nofield') {
    const ok = obj && obj.op === 'begin' && obj.input && typeof obj.input === 'object' && obj.context;
    record({
      ...seen(),
      op: obj ? obj.op : null,
      inputKeys: ok ? Object.keys(obj.input).sort() : null,
      contextKeys: ok && typeof obj.context === 'object' ? Object.keys(obj.context).sort() : null,
      requestKeys: obj ? Object.keys(obj).sort() : null,
      existing: obj && obj.existing !== undefined ? obj.existing : null,
      rootRead: tryRootRead(),
      rootWrite: tryRootWrite(),
    });
    if (!ok) process.exit(2);
    const target = sub === 'reg-nofield' ? 't7' : obj.input.target;
    process.stdout.write(JSON.stringify({ kind: 'completed', target, credentials: { secret: SECRET } }) + '\n');
    process.exit(0);
  }
  if (sub === 'probe-none') {
    record({ ...seen(), stdinBytes: buf.length });
    process.stdout.write('PROBE-OUT ' + JSON.stringify({ leaf: sub, stdinBytes: buf.length }) + '\n');
    process.exit(0);
  }
  const creds = obj && obj.credentials && typeof obj.credentials === 'object' ? obj.credentials : null;
  const lengths = {};
  for (const [k, v] of Object.entries(creds || {})) lengths[k] = typeof v === 'string' ? v.length : -1;
  const s = seen();
  const out = {
    leaf: sub,
    argc: s.argc,
    argvHasSecret: s.argvHasSecret,
    envHasRoot: s.envHasRoot,
    envHasRootPath: s.envHasRootPath,
    envHasSecret: s.envHasSecret,
    stdinBytes: buf.length,
    stdinLines: buf.split('\n').filter((l) => l.length > 0).length,
    stdinEndsWithNewline: buf.endsWith('\n'),
    stdinKeys: obj ? Object.keys(obj).sort() : null,
    credentialRef: obj && typeof obj.credentialRef === 'string' ? obj.credentialRef : null,
    credentialKeys: creds ? Object.keys(creds).sort() : null,
    lengths,
    rootRead: tryRootRead(),
    rootWrite: tryRootWrite(),
  };
  record({ ...out, envNames: s.envNames });
  process.stdout.write('PROBE-OUT ' + JSON.stringify(out) + '\n');
  process.exit(0);
});
"#;

/// 葉（最上位の command の下の要素）。最上位に `spec.subcommand` を置かないので、argv の先頭は葉の名前になる。
fn leaf(name: &str, options: Value, binding: Option<Value>) -> Value {
    let mut c = json!({
        "name": name,
        "description": format!("合成の葉（{name}）。"),
        "spec": { "usage": format!("probe-cli {name}"), "in": { "options": options } }
    });
    if let Some(b) = binding {
        c["targetBinding"] = b;
    }
    c
}

/// 登録の宣言。`submit` は送信先の葉の並びの名前（最上位の名前から書く）。
fn register_decl(title: &str, credential_ref: &str, fields: Value, submit: &str) -> Value {
    json!({
        "available": true,
        "credentialRef": credential_ref,
        "screen": { "title": format!("{title} の登録"), "fields": fields },
        "submit": { "command": submit, "args": { "stdinJson": true } }
    })
}

/// 最上位の command（群）。共通の保存の軸は、接続元キーとこの名前である（ADR 0001）。
fn top(name: &str, register: Option<Value>, leaves: Vec<Value>) -> Value {
    let mut c = json!({
        "name": name,
        "description": format!("合成の最上位の command（{name}）。"),
        "tool": "probe-cli",
        "subcommands": leaves
    });
    if let Some(r) = register {
        c["register"] = r;
    }
    c
}

/// 合成の toolset（仕様 8.2 のうち #97 で使う分）を `dir` に書く。
fn write_toolset(dir: &Path, record: &Path, root: &Path, try_root: bool) {
    let target =
        json!({ "target": { "flag": "--target", "type": "string", "description": "合成の対象" } });
    let stdin_json = json!({ "stdinJson": { "flag": "--stdin-json", "type": "boolean", "description": "stdin で JSON を受ける" } });
    let bind = |r: &str| Some(json!({ "credentialRef": r }));
    let target_field =
        json!([{ "name": "target", "label": "対象", "type": "text", "required": true }]);
    // 登録の送信先と利用の葉は、同じ最上位の command の下に置く（ADR 0001。保存の軸は最上位の名前）。
    let commands = vec![
        top(
            "probe",
            Some(register_decl(
                "probe",
                "probe",
                target_field.clone(),
                "probe reg-direct",
            )),
            vec![
                leaf("reg-direct", stdin_json.clone(), None),
                leaf("probe-use", target.clone(), bind("probe")),
                leaf("probe-use2", target.clone(), bind("probe")),
                leaf("probe-none", json!({}), None),
            ],
        ),
        top(
            "probe-nf",
            Some(register_decl(
                "probe-nf",
                "probe-nf",
                json!([]),
                "probe-nf reg-nofield",
            )),
            vec![
                leaf("reg-nofield", stdin_json, None),
                leaf("probe-use-nofield", target.clone(), bind("probe-nf")),
            ],
        ),
        // 別の最上位から、`probe` の credentialRef を名指しする葉（受け取れてはならない）
        top(
            "other",
            None,
            vec![leaf("probe-foreign", target, bind("probe"))],
        ),
        // 別の最上位の登録の宣言が、`probe` の登録コマンドへ送る（受けてはならない）。
        // `credentialRef` は toolset の中で一意の値にする（重複は読込みで誤りになる。仕様 5.3）。
        // 送信先は、別の最上位 `probe` の葉のままである。
        top(
            "cross",
            Some(register_decl(
                "cross",
                "cross",
                target_field,
                "probe reg-direct",
            )),
            vec![leaf("cross-none", json!({}), None)],
        ),
    ];
    let config = json!({
        "name": "credential-tools",
        "description": "共通 CredentialManager の独立試験用の合成の toolset",
        "owner": { "name": "example" },
        "tools": { "probe-cli": { "entry": "main.js" } },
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
        "{\n  \"name\": \"credential-tools\",\n  \"version\": \"0.1.0\",\n  \"files\": [\".manifest/\", \"tools/\"]\n}\n",
    )
    .unwrap();
    let lit = |p: &Path| serde_json::to_string(p.to_str().unwrap()).unwrap();
    let main = dir.join("tools/probe-cli/main.js");
    fs::create_dir_all(main.parent().unwrap()).unwrap();
    fs::write(
        &main,
        LEAF_JS
            .replace("__RECORD_DIR__", &lit(record))
            .replace("__CRED_ROOT__", &lit(root))
            .replace("__TRY_ROOT__", if try_root { "true" } else { "false" }),
    )
    .unwrap();
    fs::set_permissions(&main, fs::Permissions::from_mode(0o755)).unwrap();
}

/// test ごとの使い捨ての場所と、合成の toolset。
struct Prep {
    sb: Sandbox,
    dir: PathBuf,
    record: PathBuf,
    /// server が決める保存の根（HOME/.local/state/superbash/credentials）
    root: PathBuf,
    /// `--sandbox` の試験の時だけ持つ、一時の dir の持ち主（`Prep` の終了の時に撤収する）
    _tmp: Option<TmpDir>,
}

/// この試験が自分で作った一時の dir。終了の時（失敗の時も含む）に、その dir だけを消す。
struct TmpDir(PathBuf);

impl Drop for TmpDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// `--sandbox` の試験の記録の dir。sandbox の既定の write（一時の dir）に入る `/tmp` の下の、
/// この試験だけの場所にする。test の置き場（target の下）は sandbox の write に入らず、
/// 葉の記録が 0 行になるためである。保存の根は test の置き場に残す（write に入れない）。
///
/// 既に在る dir は使わず、消しもしない。`create_dir` で新しく作れた一意の dir だけを使い、
/// 返す `TmpDir` がその dir を撤収する（同時に走る試験と衝突せず、残置もしない）。
fn sandbox_record_dir(name: &str) -> (TmpDir, PathBuf) {
    use std::os::unix::fs::DirBuilderExt;
    let pid = std::process::id();
    for n in 0..100u32 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .subsec_nanos();
        let top = Path::new("/tmp").join(format!("superbash-test-97-{name}-{pid}-{nanos}-{n}"));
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

fn prep(name: &str, try_root: bool) -> Prep {
    let sb = Sandbox::new(name);
    let dir = sb.dir("credential-tools");
    let home = sb.root.join("home");
    let root = credential_root_from(None, Some(home.as_os_str())).expect("保存の根を決められない");
    let (tmp, record) = if try_root {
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
    write_toolset(&dir, &record, &root, try_root);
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
    /// 道具の結果でなく、MCP の protocol の誤り（transport の段の拒否）で返った。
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

    /// 道具の結果の `structuredContent.code`（無い時は空）。
    fn code(&self) -> &str {
        self.value["structuredContent"]["code"]
            .as_str()
            .unwrap_or("")
    }

    /// 葉が stdout に出した `PROBE-OUT <JSON>` の JSON。
    fn probe(&self) -> Option<Value> {
        let mut all = Vec::new();
        strings(&self.value, &mut all);
        all.iter().find_map(|s| {
            s.lines().find_map(|l| {
                let i = l.find("PROBE-OUT ")?;
                serde_json::from_str(l[i + "PROBE-OUT ".len()..].trim()).ok()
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

/// background で実行し、葉の出力（`PROBE-OUT`）が読めるまで待つ。起動の結果と、読み取りの結果を返す。
async fn exec_background(c: &Conn, name: &str, args: Value) -> (Out, Out) {
    let started = tool(
        c,
        "superbash-command",
        json!({ "action": "execute", "name": name, "args": args, "run_in_background": true }),
    )
    .await;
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
    if !r.json.contains("ui://") {
        eprintln!("register_tool({command}) の結果に URI が無い: {}", r.json);
    }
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

/// 登録する（`register_tool` で URI を得て `register_submit` を呼ぶ）。
async fn register(c: &Conn, command: &str, values: Value) -> Out {
    let uri = register_uri(c, command)
        .await
        .unwrap_or_else(|| panic!("{command} の画面取得 URI が得られない"));
    tool(
        c,
        "register_submit",
        json!({ "uri": uri, "values": values }),
    )
    .await
}

/// `uri_from` の接続で画面取得 URI を得て、`c` の接続で送信する。
/// header の無い接続・型に合わない header の接続の、送信の拒否を確かめる時に使う。
async fn submit_via(uri_from: &Conn, c: &Conn, command: &str, values: Value) -> Out {
    let uri = register_uri(uri_from, command)
        .await
        .unwrap_or_else(|| panic!("{command} の画面取得 URI が得られない"));
    tool(
        c,
        "register_submit",
        json!({ "uri": uri, "values": values }),
    )
    .await
}

async fn register_ok(c: &Conn, command: &str, values: Value) -> Out {
    let r = register(c, command, values).await;
    assert!(
        !r.error && r.status() == "completed",
        "{command} の登録が completed にならない: {}",
        r.json
    );
    r
}

/// 葉が、資格情報 `credential_ref` を stdin の 1 行の JSON で受け取った（仕様 5.9、P-27）。
fn assert_received(o: &Out, credential_ref: &str, what: &str) {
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
    assert_eq!(p["credentialRef"], json!(credential_ref), "{what}: {p}");
    assert_eq!(p["credentialKeys"], json!(["secret"]), "{what}: {p}");
    assert_eq!(p["lengths"]["secret"], json!(SECRET.len()), "{what}: {p}");
}

/// 道具の結果が誤り（`isError`）で、`structuredContent.code` が `code` と完全に一致する。
/// protocol の誤り（transport の段の拒否）はここでは通さない。その判定は T-58 のように別に行う。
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

/// 保存の根の下で、合成の値をそのまま含む file。
fn files_with_secret(root: &Path) -> Vec<PathBuf> {
    files_under(root)
        .into_iter()
        .filter(|f| {
            fs::read(f)
                .map(|b| String::from_utf8_lossy(&b).contains(SECRET))
                .unwrap_or(false)
        })
        .collect()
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

/// T-31: 登録の後、同じ接続の `probe-use`（対象 t1）は、stdin の 1 行の JSON で値を受け取る。
#[tokio::test]
async fn t31_leaf_receives_credentials_on_stdin() {
    let p = prep("cm_t31", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    let r = exec(&a1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_received(&r, "probe", "T-31");
    assert_eq!(p.count("probe-use"), 1);
}

/// Issue #194（仕様 6.4 規則 1）: record の最上位に `registration` が在っても、通常の実行の葉へは渡さない。
/// 他の欄は変えず、record の bytes も変えない。foreground と background の両方で確かめる。
/// record は、登録で出来た file を合成の内容（`registration` 付き）へ書き換えて用意する。
#[tokio::test]
async fn i194_registration_field_is_not_passed_to_normal_execution() {
    const MARKER: &str = "synthetic-marker-194-5d2c";
    let p = prep("cm_i194_filter", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    let before = exec(&a1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_received(&before, "probe", "#194 書き換え前");
    let plain_bytes = before.probe().unwrap()["stdinBytes"].clone();

    let files = files_under(&p.root);
    assert_eq!(files.len(), 1, "record が 1 つでない: {files:?}");
    let record = &files[0];
    let body = format!(
        "{{\"secret\":\"{SECRET}\",\"registration\":{{\"app\":{{\"clientSecret\":\"{MARKER}\"}}}}}}\n"
    );
    fs::write(record, &body).unwrap();

    let r = exec(&a1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_received(&r, "probe", "#194 foreground");
    assert_eq!(
        r.probe().unwrap()["stdinBytes"],
        plain_bytes,
        "#194 foreground: stdin が `registration` の無い record の時と同じ長さでない"
    );
    assert!(
        !r.json.contains(MARKER),
        "#194 foreground: 結果に登録専用の値がある"
    );

    let (started, bg) = exec_background(&a1, "probe probe-use2", json!({ "target": "t1" })).await;
    assert_received(&bg, "probe", "#194 background");
    assert_eq!(
        bg.probe().unwrap()["stdinBytes"],
        plain_bytes,
        "#194 background"
    );
    assert!(!started.json.contains(MARKER) && !bg.json.contains(MARKER));

    // 通常の実行は record を書き換えない（`registration` は保存に残る）。
    assert_eq!(
        fs::read(record).unwrap(),
        body.as_bytes(),
        "record が変わった"
    );
    assert_eq!(files_under(&p.root).len(), 1);
}

/// Issue #194（仕様 6.4 規則 2）: 登録の開始で、既存の record の `registration` だけを `begin` の `existing` に渡す。
/// record 無し・旧 record（`registration` 無し）は現行の要求のまま。`completed` で record の全体が置き換わる。
#[tokio::test]
async fn i194_begin_receives_only_the_existing_registration() {
    const MARKER: &str = "synthetic-marker-194-b81f";
    let p = prep("cm_i194_begin", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    let plain_keys = json!(["context", "input", "op"]);

    // record 無し: 現行の要求。
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    let first = p.records("reg-direct").pop().unwrap();
    assert_eq!(first["requestKeys"], plain_keys, "record 無し: {first}");

    // 旧 record（`registration` 無し）: `existing` は付かない。
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    let second = p.records("reg-direct").pop().unwrap();
    assert_eq!(second["requestKeys"], plain_keys, "旧 record: {second}");
    assert_eq!(second["existing"], Value::Null);

    // `registration` の在る record: `existing.registration` だけが渡る。他の欄（secret）は渡らない。
    let files = files_under(&p.root);
    assert_eq!(files.len(), 1, "record が 1 つでない: {files:?}");
    let record = &files[0];
    let registration = json!({ "app": { "clientSecret": MARKER, "n": [1, null] } });
    let body = json!({ "secret": SECRET, "registration": registration }).to_string();
    fs::write(record, &body).unwrap();
    let r = register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    assert!(!r.json.contains(MARKER), "登録の結果に登録専用の値がある");
    let third = p.records("reg-direct").pop().unwrap();
    assert_eq!(
        third["requestKeys"],
        json!(["context", "existing", "input", "op"]),
        "{third}"
    );
    assert_eq!(third["existing"], json!({ "registration": registration }));
    assert_eq!(third["argvHasSecret"], json!(false));
    assert_eq!(third["envHasSecret"], json!(false));
    assert!(!third["envNames"].to_string().contains(MARKER));
    assert_eq!(p.count("reg-direct"), 3);

    // `completed`: 同じ 1 file が全体で置き換わる（前の record と混ぜない）。権限は 0o600。
    let after = files_under(&p.root);
    assert_eq!(after, vec![record.clone()], "file が 1 つのままでない");
    let stored: Value = serde_json::from_slice(&fs::read(record).unwrap()).unwrap();
    assert_eq!(stored, json!({ "secret": SECRET }));
    assert_eq!(
        fs::metadata(record).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

/// Issue #194（仕様 6.4）: 既存の record が読めない（壊れている）時、登録の開始は失敗し、葉は起きず、file は変わらない。
#[tokio::test]
async fn i194_broken_record_fails_begin_without_running_the_leaf() {
    let p = prep("cm_i194_broken", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    assert_eq!(p.count("reg-direct"), 1);
    let files = files_under(&p.root);
    assert_eq!(files.len(), 1, "record が 1 つでない: {files:?}");
    let broken = b"{\"secret\": not-json".to_vec();
    fs::write(&files[0], &broken).unwrap();

    let r = register(&a1, "probe", json!({ "target": "t1" })).await;
    assert_code(&r, "store_failed", "#194 壊れた record");
    assert_eq!(p.count("reg-direct"), 1, "葉が起きた");
    assert_eq!(fs::read(&files[0]).unwrap(), broken, "file が変わった");
    assert_eq!(files_under(&p.root), files);
}

/// T-32: 同じ project の別の MCP セッションは、同じ値を受け取る。
#[tokio::test]
async fn t32_same_project_other_session_shares() {
    let p = prep("cm_t32", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    let a2 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    let r = exec(&a2, "probe probe-use", json!({ "target": "t1" })).await;
    assert_received(&r, "probe", "T-32");
}

/// T-33: 別の project は `not_registered`。葉は起きない。
#[tokio::test]
async fn t33_other_project_is_not_registered() {
    let p = prep("cm_t33", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    let b1 = connect(&server, Some("proj-b")).await;
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    let r = exec(&b1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_code(&r, "not_registered", "T-33");
    assert_eq!(p.count("probe-use"), 0, "T-33: 葉が起きた");
}

/// T-34: 実行引数の対象（`target`）は保存の軸ではない。対象が違っても、同じ接続元キー・同じ最上位の
/// command の一件の資格情報を受け取る（ADR 0001 D3）。
/// 撤回: 旧い期待「別の対象（t2）は `not_registered`」は、対象ごとの別の record が前提で、D3 と矛盾する
/// （credential-key.md 4.7）。対象が合わない時の失敗の形は使用時検証で、個別仕様の範囲である。
#[tokio::test]
async fn t34_target_arg_is_not_a_storage_axis() {
    let p = prep("cm_t34", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    let r = exec(&a1, "probe probe-use", json!({ "target": "t2" })).await;
    assert_received(&r, "probe", "T-34");
    assert_eq!(p.count("probe-use"), 1);
}

/// T-35: 同じ最上位の command の中の葉どうしは、同じ資格情報を受け取る（管理キーが同じ）。
/// 別の最上位の command の葉は受け取らない（credential-key.md 4.7 の再設定。単位は最上位の command 名）。
#[tokio::test]
async fn t35_unit_is_top_command() {
    let p = prep("cm_t35", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    let r = exec(&a1, "probe probe-use2", json!({ "target": "t1" })).await;
    assert_received(&r, "probe", "T-35");
    assert_eq!(p.count("probe-use2"), 1);
    // 別の最上位（probe-nf）の葉には、probe の資格情報は渡らない
    let r = exec(&a1, "probe-nf probe-use-nofield", json!({ "target": "t1" })).await;
    assert_code(&r, "not_registered", "T-35 別の最上位");
    assert_eq!(p.count("probe-use-nofield"), 0, "T-35: 葉が起きた");
}

/// T-36: header の無い接続は、登録も実行も `scope_unbound`。MCP セッションの ID を保存の軸にしない（ADR 0001 D2）。
/// 撤回: 旧い期待「header の無い接続の登録は、その MCP セッションだけが受け取る」は、セッション単位の
/// 保存の廃止（credential-key.md 4.6）で撤回した。
#[tokio::test]
async fn t36_no_header_is_scope_unbound_not_per_session() {
    let p = prep("cm_t36", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    let n1 = connect(&server, None).await;
    let n2 = connect(&server, None).await;
    let r = submit_via(&a1, &n1, "probe", json!({ "target": "t1" })).await;
    assert_code(&r, "scope_unbound", "T-36 n1 の登録");
    assert_eq!(p.count("reg-direct"), 0, "T-36: 登録コマンドが起きた");
    let r = exec(&n1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_code(&r, "scope_unbound", "T-36 n1");
    let r = exec(&n2, "probe probe-use", json!({ "target": "t1" })).await;
    assert_code(&r, "scope_unbound", "T-36 n2");
    assert_eq!(p.count("probe-use"), 0, "T-36: 葉が起きた");
    assert_eq!(
        files_under(&p.root),
        Vec::<PathBuf>::new(),
        "T-36: 保存の根に file が作られた"
    );
}

/// T-37: header の無い接続の登録は project へ渡らず、project の登録は header の無い接続へ渡らない。
/// 撤回: 旧い版は header の無い接続の登録が completed になる事（セッション単位の保存）を前提にしていた。
/// その前提だけを D2 で撤回し、「互いに渡らない」事と「葉が起きない」事はそのまま確かめる。
#[tokio::test]
async fn t37_no_header_and_project_do_not_cross() {
    let p = prep("cm_t37", false);
    let server = p.serve(&[]).await;
    let n1 = connect(&server, None).await;
    let a1 = connect(&server, Some("proj-a")).await;
    let r = submit_via(&a1, &n1, "probe", json!({ "target": "t1" })).await;
    assert_code(&r, "scope_unbound", "T-37 header の無い接続の登録");
    let r = exec(&a1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_code(&r, "not_registered", "T-37 header の無い接続 → project");
    // 逆向き: a1 が登録した後、header の無い別の接続 n2 で使う
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    let n2 = connect(&server, None).await;
    let r = exec(&n2, "probe probe-use", json!({ "target": "t1" })).await;
    assert_code(&r, "scope_unbound", "T-37 project → header の無い接続");
    assert_eq!(p.count("probe-use"), 0, "T-37: 葉が起きた");
}

/// T-38: header の無い接続の登録は保存の根に file を作らない。project の登録は server の再起動の後も残る。
/// 撤回: 旧い版の前半「セッションの登録は繋ぎ直しで消える」は、セッション単位の保存が前提で、D2 で撤回した。
/// 「保存の根に file が無い」事と、後半（再起動の後も残る）は変えていない。
#[tokio::test]
async fn t38_no_header_stores_nothing_and_project_survives_restart() {
    let p = prep("cm_t38", false);
    let server = p.serve(&[]).await;
    let a0 = connect(&server, Some("proj-a")).await;
    let n1 = connect(&server, None).await;
    let r = submit_via(&a0, &n1, "probe", json!({ "target": "t1" })).await;
    assert_code(&r, "scope_unbound", "T-38 n1 の登録");
    let _ = a0.cancel().await;
    let _ = n1.cancel().await;
    let n1 = connect(&server, None).await;
    let r = exec(&n1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_code(&r, "scope_unbound", "T-38 繋ぎ直した n1");
    assert_eq!(p.count("probe-use"), 0, "T-38: 葉が起きた");
    // この時点で project の登録は無いので、保存の根に record の file は 1 つも作られていてはならない
    assert_eq!(
        files_under(&p.root),
        Vec::<PathBuf>::new(),
        "T-38: project の登録の前に、保存の根に file が作られた"
    );
    // 合成の値を持つ file も在ってはならない
    assert_eq!(
        files_with_secret(&p.root),
        Vec::<PathBuf>::new(),
        "T-38: header の無い接続の値が保存の根にある"
    );

    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    let _ = a1.cancel().await;
    let _ = n1.cancel().await;
    server.stop().await;

    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    let r = exec(&a1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_received(&r, "probe", "T-38 再起動の後の a1");
}

/// T-39: 型に合わない header は、登録も実行も `scope_invalid`。登録コマンドも葉も起きない。
#[tokio::test]
async fn t39_malformed_header_is_scope_invalid() {
    let p = prep("cm_t39", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    let x1 = connect(&server, Some("a/b")).await;
    let uri = match register_uri(&x1, "probe").await {
        Some(u) => u,
        None => register_uri(&a1, "probe")
            .await
            .expect("probe の画面取得 URI が得られない"),
    };
    let r = tool(
        &x1,
        "register_submit",
        json!({ "uri": uri, "values": { "target": "t1" } }),
    )
    .await;
    assert_code(&r, "scope_invalid", "T-39 register_submit");
    assert_eq!(p.count("reg-direct"), 0, "T-39: 登録コマンドが起きた");
    let r = exec(&x1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_code(&r, "scope_invalid", "T-39 probe-use");
    assert_eq!(p.count("probe-use"), 0, "T-39: 葉が起きた");
}

/// T-40（sandbox 無し）: 登録コマンドと葉の env に保存の根が無く、argv・env に合成の値が無い。
#[tokio::test]
async fn t40_root_and_secret_are_not_in_env_or_argv() {
    let p = prep("cm_t40", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    let reg = p.records("reg-direct");
    assert_eq!(reg.len(), 1, "T-40: 登録コマンドは 1 回起きる");
    for key in [
        "envHasRoot",
        "envHasRootPath",
        "envHasSecret",
        "argvHasSecret",
    ] {
        assert_eq!(
            reg[0][key],
            json!(false),
            "T-40 登録コマンド {key}: {}",
            reg[0]
        );
    }
    let r = exec(&a1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_received(&r, "probe", "T-40");
    let out = r.probe().unwrap();
    for key in [
        "envHasRoot",
        "envHasRootPath",
        "envHasSecret",
        "argvHasSecret",
    ] {
        assert_eq!(out[key], json!(false), "T-40 葉 {key}: {out}");
    }
}

/// T-40（`--sandbox`）: 登録コマンドと葉から、保存の根への書込みは失敗し、
/// 既に在る合成の record の file は 1 つも読めない。読めた時・書けた時は失敗とする。
#[tokio::test]
async fn t40_sandbox_denies_writes_to_the_root() {
    let p = prep("cm_t40_sandbox", true);
    let server = p.serve(&["--sandbox"]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    // 読取りの試行が意味を持つように、保存の根に t1 の record が在る事を host の側で確かめる
    assert!(
        !files_under(&p.root).is_empty(),
        "T-40: project の登録の後、保存の根に record の file が無い"
    );
    // 2 回目の登録コマンドは、probe の record が在る状態で起きる。
    // 同じ接続元キー・同じ最上位への再登録が置換か拒否かは未決定（ADR 0001 D4）なので、ここでは固定しない。
    // 別の最上位（probe-nf。未登録）の正当な初回の登録を使う。
    register_ok(&a1, "probe-nf", json!({})).await;
    let first = p.records("reg-direct");
    assert_eq!(
        first.len(),
        1,
        "T-40: probe の登録コマンドの記録が 1 行ある"
    );
    let second = p.records("reg-nofield");
    assert_eq!(
        second.len(),
        1,
        "T-40: probe-nf の登録コマンドの記録が 1 行ある"
    );
    let reg: Vec<Value> = first.into_iter().chain(second).collect();
    for (i, rec) in reg.iter().enumerate() {
        assert_eq!(
            rec["rootWrite"],
            json!(false),
            "T-40 登録コマンド {i} 書込み: {rec}"
        );
        assert_eq!(
            rec["rootRead"]["files"],
            json!(0),
            "T-40 登録コマンド {i} 読取り: {rec}"
        );
        assert_eq!(
            rec["rootRead"]["hasSecret"],
            json!(false),
            "T-40 登録コマンド {i} 読取り: {rec}"
        );
    }
    let r = exec(&a1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_received(&r, "probe", "T-40 sandbox");
    let out = r.probe().unwrap();
    assert_eq!(out["rootWrite"], json!(false), "T-40 葉 書込み: {out}");
    assert_eq!(out["rootRead"]["files"], json!(0), "T-40 葉 読取り: {out}");
    assert_eq!(
        out["rootRead"]["hasSecret"],
        json!(false),
        "T-40 葉 読取り: {out}"
    );
}

/// T-41: 保存の根を書けない時、登録は失敗し、途中の file が残らず、後の実行は `not_registered`。
#[tokio::test]
async fn t41_store_failure_leaves_nothing() {
    let p = prep("cm_t41", false);
    fs::create_dir_all(&p.root).unwrap();
    fs::set_permissions(&p.root, fs::Permissions::from_mode(0o500)).unwrap();
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    let r = register(&a1, "probe", json!({ "target": "t4" })).await;
    let reg_count = p.count("reg-direct");
    let left = files_under(&p.root);
    let used = exec(&a1, "probe probe-use", json!({ "target": "t4" })).await;
    let use_count = p.count("probe-use");
    // 後片付け（次回の実行で dir を消せるように戻す）を、判定の前に行う
    fs::set_permissions(&p.root, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(reg_count, 1, "T-41: 登録コマンドは 1 回起きる");
    // 正規の登録の終端の失敗: status=failed と code=store_failed（isError は必須にしない。#82 との確定）
    assert!(!r.transport, "T-41: protocol の誤りで返った: {}", r.json);
    assert_eq!(
        r.status(),
        "failed",
        "T-41: status が failed でない: {}",
        r.json
    );
    assert_eq!(
        r.code(),
        "store_failed",
        "T-41: structuredContent.code が store_failed でない: {}",
        r.json
    );
    assert!(!r.json.contains(SECRET), "T-41: 結果に合成の値がある");
    assert_eq!(left, Vec::<PathBuf>::new(), "T-41: 途中の file が残った");
    assert_code(&used, "not_registered", "T-41 後の実行");
    assert_eq!(use_count, 0, "T-41: 葉が起きた");
}

/// T-42: 資格情報を宣言しない葉の stdin に入力が無い。background の実行でも T-31 と同じ値を受け取る。
#[tokio::test]
async fn t42_no_stdin_for_undeclared_leaf_and_background_receives() {
    let p = prep("cm_t42", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    let r = exec(&a1, "probe probe-none", json!({})).await;
    assert!(!r.error, "T-42 probe-none: {}", r.json);
    let out = r.probe().expect("T-42: probe-none の出力が無い");
    assert_eq!(
        out["stdinBytes"],
        json!(0),
        "T-42: probe-none の stdin に入力がある"
    );
    let (_, read) = exec_background(&a1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_received(&read, "probe", "T-42 background");
}

/// T-57: 欄の無い定義でも登録でき、登録コマンドが返した `target`（t7）は保存にも lookup にも使わない。
/// 実行引数の対象が t7 でも t8 でも、同じ一件の資格情報を受け取る（ADR 0001 D3）。
/// 撤回: 旧い期待「キーは返した `target` から作られ、t8 は `not_registered`」は、対象ごとの別の record が
/// 前提で、D3 と矛盾する（credential-key.md 4.6「`completed.target` は認可対象の内容だけ」・4.7）。
#[tokio::test]
async fn t57_returned_target_is_not_a_storage_axis() {
    let p = prep("cm_t57", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    register_ok(&a1, "probe-nf", json!({})).await;
    let r = exec(&a1, "probe-nf probe-use-nofield", json!({ "target": "t7" })).await;
    assert_received(&r, "probe-nf", "T-57 t7");
    let r = exec(&a1, "probe-nf probe-use-nofield", json!({ "target": "t8" })).await;
    assert_received(&r, "probe-nf", "T-57 t8");
    assert_eq!(p.count("probe-use-nofield"), 2);
    // 別の最上位（probe）の葉には、probe-nf の資格情報は渡らない
    let r = exec(&a1, "probe probe-use", json!({ "target": "t7" })).await;
    assert_code(&r, "not_registered", "T-57 別の最上位");
    assert_eq!(p.count("probe-use"), 0, "T-57: 葉が起きた");
}

/// T-58: header が無く、MCP セッションも無い HTTP の要求は、登録も実行も `scope_unbound`。
#[tokio::test]
async fn t58_no_header_and_no_session_is_scope_unbound() {
    let p = prep("cm_t58", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    let uri = register_uri(&a1, "probe")
        .await
        .expect("probe の画面取得 URI が得られない");
    let addr = server.addr;
    let call = |id: u32, name: &str, arguments: Value| {
        json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call",
                "params": { "name": name, "arguments": arguments } })
    };
    let bodies = [
        (
            "register_submit",
            call(
                1,
                "register_submit",
                json!({ "uri": uri, "values": { "target": "t1" } }),
            ),
        ),
        (
            "probe-use",
            call(
                2,
                "superbash-command",
                json!({ "action": "execute", "name": "probe probe-use", "args": { "target": "t1" } }),
            ),
        ),
    ];
    for (what, body) in bodies {
        let reply =
            tokio::task::spawn_blocking(move || post_raw(addr, "/mcp?repo=acme@consumer", &body))
                .await
                .unwrap();
        assert!(
            reply.contains("scope_unbound"),
            "T-58 {what}: scope_unbound にならない: {reply}"
        );
    }
    assert_eq!(p.count("reg-direct"), 0, "T-58: 登録コマンドが起きた");
    assert_eq!(p.count("probe-use"), 0, "T-58: 葉が起きた");
}

/// T-28 のうち T-05 の経路の分: 登録と実行（通常・background）の道具の結果に、合成の値が無い。
#[tokio::test]
async fn t28_tool_results_do_not_contain_the_secret() {
    let p = prep("cm_t28", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    let reg = register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    assert!(
        !reg.json.contains(SECRET),
        "T-28: register_submit の結果に合成の値がある"
    );
    let r = exec(&a1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_received(&r, "probe", "T-28");
    assert!(!r.json.contains(SECRET), "T-28: 実行の結果に合成の値がある");
    let (started, read) = exec_background(&a1, "probe probe-use", json!({ "target": "t1" })).await;
    assert!(
        !started.json.contains(SECRET),
        "T-28: background の起動の結果に合成の値がある"
    );
    assert!(
        !read.json.contains(SECRET),
        "T-28: background の出力に合成の値がある"
    );
    let _ = p;
}

/// ADR 0001 D3・credential-key.md 4.6: 別の最上位の command からは、`credentialRef` を名指ししても
/// 資格情報に届かない（登録の側も、利用の側も）。同じ最上位の葉は受け取る。
#[tokio::test]
async fn adr0001_other_top_command_cannot_reach_the_credential() {
    let p = prep("cm_adr_other_top", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    // 登録の側: 別の最上位（cross）の宣言から、probe の登録コマンドへは送れない
    let r = register(&a1, "cross", json!({ "target": "t1" })).await;
    assert!(
        !r.transport,
        "cross の登録: protocol の誤りで返った: {}",
        r.json
    );
    assert!(r.error, "cross の登録が誤りにならない: {}", r.json);
    assert_ne!(
        r.status(),
        "completed",
        "cross の登録が completed: {}",
        r.json
    );
    assert!(
        !r.json.contains(SECRET),
        "cross の登録の結果に合成の値がある"
    );
    assert_eq!(
        p.count("reg-direct"),
        0,
        "cross の登録で登録コマンドが起きた"
    );
    assert_eq!(
        files_under(&p.root),
        Vec::<PathBuf>::new(),
        "cross の登録で保存の根に file が作られた"
    );
    let r = exec(&a1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_code(&r, "not_registered", "cross の登録の後の probe");
    assert_eq!(p.count("probe-use"), 0, "葉が起きた");

    // 利用の側: probe を登録しても、別の最上位（other）の葉は、credentialRef が同じでも受け取らない
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    let r = exec(&a1, "other probe-foreign", json!({ "target": "t1" })).await;
    assert_code(&r, "not_registered", "別の最上位の葉");
    assert_eq!(p.count("probe-foreign"), 0, "別の最上位の葉が起きた");
    // 同じ最上位の葉は受け取る
    let r = exec(&a1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_received(&r, "probe", "同じ最上位の葉");
}

/// ADR 0001 D3: 同じ接続元キー・同じ最上位の command の資格情報は一件である。
/// 2 つ目の登録（別の対象）が置換か拒否かは未決定（D4）なので、その結果は判定しない。
/// どちらでも、record は増えず、別の session も同じ一件を受け取り、別の接続元キーには渡らない。
#[tokio::test]
async fn adr0001_one_record_per_key_and_command() {
    let p = prep("cm_adr_one_record", false);
    let server = p.serve(&[]).await;
    let a1 = connect(&server, Some("proj-a")).await;
    let a2 = connect(&server, Some("proj-a")).await;
    let b1 = connect(&server, Some("proj-b")).await;
    register_ok(&a1, "probe", json!({ "target": "t1" })).await;
    let first = files_under(&p.root).len();
    assert!(first > 0, "登録の後、保存の根に record の file が無い");
    let r = register(&a1, "probe", json!({ "target": "t2" })).await;
    assert!(
        !r.transport,
        "2 つ目の登録: protocol の誤りで返った: {}",
        r.json
    );
    assert!(
        !r.json.contains(SECRET),
        "2 つ目の登録の結果に合成の値がある"
    );
    assert_eq!(
        files_under(&p.root).len(),
        first,
        "2 つ目の登録で record の file が増えた（対象ごとの別の record）"
    );
    for (c, target, what) in [
        (&a1, "t1", "a1 t1"),
        (&a1, "t2", "a1 t2"),
        (&a2, "t2", "a2 t2"),
    ] {
        let r = exec(c, "probe probe-use", json!({ "target": target })).await;
        assert_received(&r, "probe", what);
    }
    assert_eq!(p.count("probe-use"), 3);
    let r = exec(&b1, "probe probe-use", json!({ "target": "t1" })).await;
    assert_code(&r, "not_registered", "別の接続元キー");
    assert_eq!(p.count("probe-use"), 3, "別の接続元キーで葉が起きた");
}

/// 仕様 5.3（`register.credentialRef` は toolset の中で重複しない。検査は toolset の読込みの時）。
/// 共通の合成の toolset は読込みの検査を通る。その `cross` の `credentialRef` だけを `probe` と
/// 同じ値にした別の合成の toolset は、`ToolConfig::load` が誤りにする（server・登録・実行は使わない）。
#[test]
fn register_credential_ref_duplicate_is_rejected_at_load() {
    let p = prep("cm_dup_register_ref", false);
    if let Err(e) = ToolConfig::load(&p.dir) {
        panic!("共通の合成の toolset が読込みで誤りになった: {e:#}");
    }
    let dup = p.sb.dir("credential-tools-dup");
    write_toolset(&dup, &p.record, &p.root, false);
    let path = dup.join(".manifest/toolconfig.json");
    let mut cfg: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let cross = cfg["commands"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|c| c["name"] == "cross")
        .expect("合成の toolset に cross が無い");
    assert_eq!(
        cross["register"]["credentialRef"],
        json!("cross"),
        "共通の合成の toolset の cross の credentialRef が一意の値で無い"
    );
    assert_eq!(
        cross["register"]["submit"]["command"],
        json!("probe reg-direct"),
        "cross の送信先が別の最上位 probe の葉で無い"
    );
    cross["register"]["credentialRef"] = json!("probe");
    fs::write(&path, serde_json::to_string_pretty(&cfg).unwrap()).unwrap();
    let msg = match ToolConfig::load(&dup) {
        Ok(_) => panic!("credentialRef の重複した宣言が読込みを通った"),
        Err(e) => format!("{e:#}"),
    };
    assert!(
        msg.contains("credentialRef"),
        "読込みの誤りが credentialRef の検査の物で無い: {msg}"
    );
}
