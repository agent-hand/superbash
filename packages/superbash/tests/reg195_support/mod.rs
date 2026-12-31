//! #195（登録の共通 I/F の追加）の独立試験の共通 fixture。親（統合担当）だけが書く。
//! 使う側は `mod common; mod reg195_support;` の順で宣言する（この file は `crate::common` を引く）。
//! toolset・登録コマンド・値は全て合成。実 App・実認可・外部への要求は無い。
//!
//! 合成の toolset: 最上位 command `probe195`（登録を宣言）。subcommand は登録コマンド `probe195-reg` と
//! 通常の実行 `probe195-run`。葉は起動 1 回ごとに `{sub, argv, env, stdin}` を記録の dir に 1 行で書き、
//! 登録コマンドの応答は `plan.json`（`Stage::set_plan`）から引く。
#![allow(dead_code)]

use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};

use crate::common::{Sandbox, Server, is_error, start_server_with_stderr_to, text};

pub type Conn = RunningService<RoleClient, ()>;

/// 最上位 command（保存の軸の名前）。
pub const TOP: &str = "probe195";
/// 登録コマンドの subcommand。
pub const SUB_REG: &str = "probe195-reg";
/// 通常の実行の subcommand。
pub const SUB_RUN: &str = "probe195-run";
/// 既定の接続元キー。
pub const PROJECT: &str = "proj-195";
/// plan に無い op への既定の応答（failed）の理由。結果・log に出ない事の確認に使える。
pub const SYNTH_REASON: &str = "SYNTH-REASON-195-7a3c";
/// 通常の実行の葉が stdout に出す 1 行。
pub const RUN_OK: &str = "SYNTH-RUN-OK-195";
/// callback の route（既存）。
pub const CALLBACK_ROUTE: &str = "/credential/callback";
/// 中継 page の route の前置き（仕様 3.2）。
pub const FORM_ROUTE_PREFIX: &str = "/credential/form/";
/// 最上位 command の登録の宣言と、通常の実行の targetBinding が指す credentialRef。
pub const CREDENTIAL_REF: &str = "probe195-c";
/// `run_normal` が通常の実行に渡す target の値。
pub const RUN_TARGET: &str = "t1";

const LEAF_JS: &str = r#"#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const RECORD = __RECORD_DIR__;
const argv = process.argv.slice(2);
const sub = argv[0] || 'none';
let buf = '';
let done = false;
const finish = () => {
  if (done) return;
  done = true;
  const line = JSON.stringify({ sub, argv, env: process.env, stdin: buf });
  fs.appendFileSync(path.join(RECORD, sub + '.jsonl'), line + '\n');
  const end = (s) => process.stdout.write(s, () => process.exit(0));
  if (sub !== 'probe195-reg') {
    end('SYNTH-RUN-OK-195\n');
    return;
  }
  let req = null;
  try {
    req = JSON.parse(buf);
  } catch (e) {
    req = null;
  }
  let plan = {};
  try {
    plan = JSON.parse(fs.readFileSync(path.join(RECORD, 'plan.json'), 'utf8'));
  } catch (e) {
    plan = {};
  }
  if (!req || typeof req !== 'object') {
    process.exit(0);
  }
  const type = req.event && typeof req.event.type === 'string' ? req.event.type : '';
  const key = req.op === 'begin' ? 'begin' : 'resume:' + type;
  if (typeof plan.stderr === 'string') process.stderr.write(plan.stderr);
  let resp = plan[key];
  if (resp === undefined) resp = plan[req.op];
  if (resp === undefined) resp = { kind: 'failed', reason: 'SYNTH-REASON-195-7a3c' };
  end(JSON.stringify(resp) + '\n');
};
process.stdin.setEncoding('utf8');
process.stdin.on('data', (d) => {
  buf += d;
});
process.stdin.on('end', finish);
setTimeout(finish, 3000);
"#;

fn write_toolset(dir: &Path, record: &Path) {
    let config = json!({
        "name": "registration-195-tools",
        "description": "登録の共通 I/F（#195）の独立試験用の合成の toolset",
        "owner": { "name": "example" },
        "tools": { "reg-cli": { "entry": "main.js" } },
        "commands": [{
            "name": TOP,
            "description": "登録を宣言する合成の command（probe195）。",
            "tool": "reg-cli",
            "register": {
                "available": true,
                "credentialRef": "probe195-c",
                "screen": {
                    "title": "probe195 の登録",
                    "fields": [{ "name": "target", "label": "対象", "required": true }]
                },
                "submit": { "command": format!("{TOP} {SUB_REG}") }
            },
            "subcommands": [
                {
                    "name": SUB_REG,
                    "description": "合成の登録コマンド（probe195-reg）。",
                    "spec": { "usage": "reg-cli probe195-reg", "in": { "options": {} } }
                },
                {
                    "name": SUB_RUN,
                    "description": "合成の通常の実行（probe195-run）。",
                    "spec": {
                        "usage": "reg-cli probe195-run",
                        "in": { "options": { "target": { "flag": "--target", "type": "string", "description": "対象" } } }
                    },
                    "targetBinding": { "credentialRef": CREDENTIAL_REF, "targetArg": "target" }
                }
            ]
        }]
    });
    fs::create_dir_all(dir.join(".manifest")).unwrap();
    fs::write(
        dir.join(".manifest/toolconfig.json"),
        serde_json::to_string_pretty(&config).unwrap(),
    )
    .unwrap();
    let package = json!({
        "name": "registration-195-tools",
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

/// 起動した server（正式の binary）と、記録・log の置き場。
pub struct Stage {
    pub sb: Sandbox,
    /// 葉の記録の dir（`<sub>.jsonl` と `plan.json`）。
    pub record: PathBuf,
    /// 本体の stderr を向けた file。
    pub stderr_path: PathBuf,
    pub server: Server,
}

/// server を起こす（待ち受けは loopback、空き port）。`name` は test ごとに別の名前にする。
pub async fn boot(name: &str) -> Stage {
    boot_with(name, &[]).await
}

/// `boot` に、本体の起動の option を足す（Issue #240）。
pub async fn boot_with(name: &str, extra: &[&str]) -> Stage {
    let sb = Sandbox::new(name);
    let record = sb.root.join("t195-record");
    let toolset = sb.root.join("t195-toolset");
    let stderr_path = sb.root.join("t195-server-stderr.log");
    fs::create_dir_all(&record).unwrap();
    fs::create_dir_all(&toolset).unwrap();
    write_toolset(&toolset, &record);
    let server = start_server_with_stderr_to(&sb, &toolset, extra, &stderr_path).await;
    Stage {
        sb,
        record,
        stderr_path,
        server,
    }
}

impl Stage {
    pub fn addr(&self) -> SocketAddr {
        self.server.addr
    }

    /// 登録コマンドの応答を決める。key は `begin` と `resume:<event.type>`（無ければ `resume`）。
    /// 値は葉が stdout に 1 行で出す JSON そのもの。key が無い op には `failed`（理由 `SYNTH_REASON`）。
    /// 任意の key `stderr`（文字列）は、登録コマンドが stderr に出す文字。step の間で呼び直してよい。
    pub fn set_plan(&self, plan: &Value) {
        fs::write(
            self.record.join("plan.json"),
            serde_json::to_string(plan).unwrap(),
        )
        .unwrap();
    }

    /// subcommand `sub` の起動の記録（起動 1 回が 1 行。`{sub, argv, env, stdin}`）。
    pub fn launches(&self, sub: &str) -> Vec<Value> {
        match fs::read_to_string(self.record.join(format!("{sub}.jsonl"))) {
            Ok(t) => t
                .lines()
                .map(|l| serde_json::from_str(l).unwrap())
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    /// 全ての葉の起動の回数。
    pub fn launch_count(&self) -> usize {
        self.launches(SUB_REG).len() + self.launches(SUB_RUN).len()
    }

    /// 本体の stderr（log）の全体。
    pub fn stderr_text(&self) -> String {
        String::from_utf8_lossy(&fs::read(&self.stderr_path).unwrap_or_default()).into_owned()
    }

    /// 接続元キー `project` で MCP に繋ぐ。
    pub async fn connect(&self, project: &str) -> Conn {
        let mut headers = HashMap::new();
        headers.insert(
            http::HeaderName::from_static("x-superbash-project"),
            http::HeaderValue::from_str(project).unwrap(),
        );
        let config = StreamableHttpClientTransportConfig::with_uri(self.server.url())
            .custom_headers(headers);
        ().serve(StreamableHttpClientTransport::from_config(config))
            .await
            .expect("initialize")
    }

    /// 接続元キー `project`・最上位 command `TOP` の record の file の path。
    pub fn record_path(&self, project: &str) -> PathBuf {
        // 保存の根は server が決める（XDG_STATE_HOME が無いので HOME/.local/state/superbash/credentials。
        // HOME は `Sandbox::env` の `<root>/home`）。scope dir は製品の公開関数、file 名は最上位 command 名の sha256 の hex。
        use sha2::{Digest, Sha256};
        let root = self.sb.root.join("home/.local/state/superbash/credentials");
        let hex: String = Sha256::digest(TOP.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        superbash::mcp::exec::credential_scope_dir(&root, project).join(format!("{hex}.json"))
    }

    /// record を JSON で置く（権限 0o600）。server の起動の後に呼んでよい。
    pub fn seed_record(&self, project: &str, record: &Value) {
        self.seed_record_bytes(project, serde_json::to_string(record).unwrap().as_bytes());
    }

    /// record の file を任意の bytes で置く（壊れた file の合成）。
    pub fn seed_record_bytes(&self, project: &str, bytes: &[u8]) {
        let path = self.record_path(project);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    }

    /// record の file の bytes（無ければ None）。
    pub fn record_bytes(&self, project: &str) -> Option<Vec<u8>> {
        fs::read(self.record_path(project)).ok()
    }

    /// record の file と同じ dir に在る file の名前（1 file のままである事の確認）。
    pub fn record_dir_entries(&self, project: &str) -> Vec<String> {
        let path = self.record_path(project);
        let mut names: Vec<String> = match fs::read_dir(path.parent().unwrap()) {
            Ok(rd) => rd
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect(),
            Err(_) => Vec::new(),
        };
        names.sort();
        names
    }

    /// record の file の権限（下位 9 bit）。
    pub fn record_mode(&self, project: &str) -> Option<u32> {
        fs::metadata(self.record_path(project))
            .ok()
            .map(|m| m.permissions().mode() & 0o777)
    }
}

pub async fn call(c: &Conn, name: &'static str, args: Value) -> CallToolResult {
    let Value::Object(m) = args else { panic!() };
    c.call_tool(CallToolRequestParams::new(name).with_arguments(m))
        .await
        .expect("tools/call")
}

pub fn sc(r: &CallToolResult) -> Value {
    r.structured_content.clone().unwrap_or(Value::Null)
}

/// 結果の全体（本文・structuredContent を含む）を 1 つの文字列にする。非露出の確認に使う。
pub fn result_json(r: &CallToolResult) -> String {
    serde_json::to_string(r).unwrap()
}

/// 結果の `action.url`。
pub fn action_url(r: &CallToolResult) -> Option<String> {
    sc(r)["action"]["url"].as_str().map(str::to_string)
}

/// 登録の開始: `register_tool` で画面の URI を得て、`register_submit` を 1 回呼ぶ。
pub async fn begin(c: &Conn, target: &str) -> CallToolResult {
    let t = call(c, "register_tool", json!({ "command": TOP })).await;
    assert!(!is_error(&t), "register_tool: {}", text(&t));
    let uri = sc(&t)["uri"]
        .as_str()
        .unwrap_or_else(|| panic!("register_tool: uri が無い: {}", sc(&t)))
        .to_string();
    call(
        c,
        "register_submit",
        json!({ "uri": uri, "values": { "target": target } }),
    )
    .await
}

/// 通常の実行（`probe195 probe195-run`）を 1 回呼ぶ。
pub async fn run_normal(c: &Conn) -> CallToolResult {
    call(
        c,
        "superbash-command",
        json!({
            "action": "execute",
            "name": format!("{TOP} {SUB_RUN}"),
            "args": { "target": RUN_TARGET }
        }),
    )
    .await
}

/// 生の HTTP の応答。
pub struct Raw {
    pub status: u16,
    /// header の部分（status 行を含む）。
    pub head: String,
    pub body: String,
    /// 応答の全体。
    pub all: String,
}

impl Raw {
    /// header `name`（大文字小文字は問わない）の全ての値。
    pub fn headers(&self, name: &str) -> Vec<String> {
        self.head
            .lines()
            .skip(1)
            .filter_map(|l| l.split_once(':'))
            .filter(|(k, _)| k.trim().eq_ignore_ascii_case(name))
            .map(|(_, v)| v.trim().to_string())
            .collect()
    }

    pub fn header(&self, name: &str) -> Option<String> {
        self.headers(name).into_iter().next()
    }
}

/// 生の HTTP/1.1 の要求を `addr` へ 1 回送る（`Connection: close`）。`target` は path と query。
/// `Host` は `addr`。`headers` を足す。`body` が空で無ければ `Content-Length` を付ける。
pub async fn http(
    addr: SocketAddr,
    method: &str,
    target: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> Raw {
    let mut req = format!("{method} {target} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n");
    for (k, v) in headers {
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    if !body.is_empty() {
        req.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    req.push_str("\r\n");
    req.push_str(body);
    tokio::task::spawn_blocking(move || {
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
        let all = String::from_utf8_lossy(&raw).into_owned();
        let status = all
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let (head, body) = match all.split_once("\r\n\r\n") {
            Some((h, b)) => (h.to_string(), b.to_string()),
            None => (all.clone(), String::new()),
        };
        Raw {
            status,
            head,
            body,
            all,
        }
    })
    .await
    .unwrap()
}

/// `GET <target>`（`Accept: text/html`）。
pub async fn http_get(addr: SocketAddr, target: &str) -> Raw {
    http(addr, "GET", target, &[("Accept", "text/html")], "").await
}

/// `url`（`http://<authority>/<path>?<query>`）から path と query の部分を返す。
pub fn path_and_query(url: &str) -> String {
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))
        .unwrap_or(url);
    match rest.find('/') {
        Some(i) => rest[i..].to_string(),
        None => "/".to_string(),
    }
}
