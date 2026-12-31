//! 設定メニューの入口 `open_settings` の試験（Issue #219 の T5。T1〜T4 の終了条件 E1〜E4 を確かめる）。
//!
//! - E1: 標準 `tools/list` に `open_settings` が出て、`_meta.ui.resourceUri` と `entrypoints`（global）を返す。
//! - E2: 引数無しの結果が `tools_list` の 4 項目と一致し、`credentialStatus` が既存の保存の軸
//!   （接続元キーと最上位の command の名前）に従う。
//! - E3: `ui://superbash/settings` の `resources/read` が App の HTML を返す。HTML に入る `mcp-app/settings.js` を
//!   node の上の最小の DOM で動かし、状態別の表示と、一覧 0 件・取得の誤りの区別を確かめる。
//! - E4: 項目の選択が既存の登録画面の URI へ繋がる（Issue #231 で、`register_tool` を呼ばずに URI を渡す形へ変えた）。
//!   `register_tool` の直接の呼出しも変わらず動く。
//!
//! - Issue #224: 画面は最上位の command だけを、コマンド名・登録状態・操作の 3 列の表で出す。
//!   下の要素（実行用のサブコマンド）・概要・利用できない理由の文は出さない。
//!   最上位の識別の根拠: manifest の検証（`src/config.rs`）が command の `name` の空白を禁じ、
//!   一覧の下の要素の `name` は親から子までを空白 1 つでつないだ並びである。
//!
//! 実際の superbash（HTTP）と MCP client で確かめる。toolset は test の中で合成し、値は全て合成である。
//! 合成の葉は、起きる度に記録の dir へ 1 行を足す。葉が起きたかは、その file の有無で見る。
//! 読取の失敗（`StoreFailed`）による `unknown` は、この file では作っていない（接続元キー無しの `unknown` だけを見る）。

mod common;

use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use common::*;
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, ReadResourceRequestParams};
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};
use superbash::mcp::exec::credential_root_from;

const SETTINGS_URI: &str = "ui://superbash/settings";
const APP_MIME: &str = "text/html;profile=mcp-app";
const KEYS: [&str; 4] = ["name", "description", "available", "unavailable_reason"];
/// 登録コマンドが `credentials.secret` に入れて返す合成の値。
const SECRET: &str = "synthetic-secret-219-7be40c1d";

/// 合成の tool（`probe-cli`）。argv の先頭が `reg-direct` の時は登録コマンドとして `completed` を返す。
const LEAF_JS: &str = r#"#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const RECORD = __RECORD_DIR__;
const sub = process.argv[2] || 'none';
let buf = '';
const guard = setTimeout(() => process.exit(8), 60 * 1000);
process.stdin.setEncoding('utf8');
process.stdin.on('data', (d) => {
  buf += d;
});
process.stdin.on('end', () => {
  clearTimeout(guard);
  try {
    fs.appendFileSync(path.join(RECORD, sub + '.jsonl'), JSON.stringify({ sub }) + '\n');
  } catch {}
  let obj = null;
  try {
    obj = JSON.parse(buf);
  } catch {}
  if (sub === 'reg-direct') {
    const ok = obj && obj.op === 'begin' && obj.input && typeof obj.input === 'object' && obj.context;
    if (!ok) process.exit(2);
    process.stdout.write(
      JSON.stringify({ kind: 'completed', target: obj.input.target, credentials: { secret: 'synthetic-secret-219-7be40c1d' } }) + '\n',
    );
    process.exit(0);
  }
  process.stdout.write('ok\n');
  process.exit(0);
});
"#;

/// `mcp-app/settings.js` を、最小の DOM と偽の App class の上で動かす node の script。
/// 引数 1 = settings.js の path。結果は stdout の JSON 1 つ。
const HARNESS_JS: &str = r#"'use strict';
const fs = require('node:fs');
const src = fs.readFileSync(process.argv[2], 'utf8');
class El {
  constructor(tag) {
    this.tag = tag;
    this.children = [];
    this.dataset = {};
    this.hidden = false;
    this.disabled = false;
    this.textContent = '';
    this.className = '';
    this.listeners = {};
  }
  append(...nodes) {
    this.children.push(...nodes);
  }
  replaceChildren(...nodes) {
    this.children = [...nodes];
  }
  addEventListener(type, fn) {
    (this.listeners[type] ??= []).push(fn);
  }
  click() {
    for (const fn of this.listeners.click ?? []) fn();
  }
  querySelectorAll(tag) {
    const out = [];
    const walk = (e) => {
      for (const c of e.children) {
        if (c.tag === tag) out.push(c);
        walk(c);
      }
    };
    walk(this);
    return out;
  }
}
const ids = {};
const byId = (id) => (ids[id] ??= new El('div'));
// settings.html の初めの状態
byId('register-view').hidden = true;
byId('cancel').hidden = true;
byId('settings-table').hidden = true;
byId('settings').dataset.state = 'waiting';
const document = { getElementById: byId, createElement: (tag) => new El(tag) };
const calls = [];
let respond = () => ({ content: [] });
class Base {
  constructor() {
    this.handlers = {};
  }
  addEventListener(type, fn) {
    (this.handlers[type] ??= []).push(fn);
  }
  async callServerTool(req) {
    calls.push(JSON.parse(JSON.stringify(req)));
    return respond(req);
  }
  connect() {
    return Promise.resolve();
  }
}
const Sdk = new Function('document', 'SuperbashBaseApp', src + '\nreturn SuperbashSdkApp;')(document, Base);
const app = new Sdk();
// register.js の代り: toolresult へ処理を付ける（settings.js はこれを Host へ繋がずに持つ）
const passed = [];
app.addEventListener('toolresult', (r) => passed.push(r));
const hostHandlers = app.handlers.toolresult ?? [];
const deliver = (r) => {
  for (const fn of hostHandlers) fn(r);
};
const tick = () => new Promise((r) => setTimeout(r, 0));
const allText = (e) => [e.textContent, ...e.children.flatMap(allText)].filter((s) => s);
const snap = () => ({
  tableHidden: byId('settings-table').hidden,
  texts: [byId('settings-status').textContent, ...allText(byId('settings-items'))].filter((s) => s),
  state: byId('settings').dataset.state,
  settingsHidden: byId('settings').hidden,
  registerHidden: byId('register-view').hidden,
  status: byId('settings-status').textContent,
  statusHidden: byId('settings-status').hidden,
  items: byId('settings-items').children.map((li) => ({
    tag: li.tag,
    unavailable: li.querySelectorAll('span').map((s) => s.textContent),
    command: li.dataset.command,
    credentialStatus: li.dataset.credentialStatus,
    lines: li.children.map((c) => ({ cls: c.className, text: c.textContent })),
    buttons: li.querySelectorAll('button').map((b) => b.textContent),
  })),
});
(async () => {
  const out = { hostHandlerCount: hostHandlers.length, initial: snap() };
  // 引数 2（任意）= open_settings の tools の JSON の file。そのまま渡して表示を見る
  if (process.argv[3]) {
    deliver({ content: [], structuredContent: { tools: JSON.parse(fs.readFileSync(process.argv[3], 'utf8')) } });
    out.real = snap();
  }
  const list = {
    content: [],
    structuredContent: {
      tools: [
        { name: 'reg', description: '登録済みの物', available: true, unavailable_reason: null, credentialStatus: 'registered' },
        { name: 'unreg', description: null, available: false, unavailable_reason: '準備中', credentialStatus: 'unregistered' },
        { name: 'plain', description: null, available: null, unavailable_reason: null, credentialStatus: 'not_required' },
        { name: 'plain sub', description: null, available: null, unavailable_reason: null, credentialStatus: 'not_required' },
        { name: 'reg run', description: '実行用の手順 --flag', available: true, unavailable_reason: null, credentialStatus: 'not_required' },
        { name: 'unk', description: null, available: true, unavailable_reason: null, credentialStatus: 'unknown' },
        { name: 'odd', description: null, available: true, unavailable_reason: null, credentialStatus: 'something-else' },
        { name: 'missing', description: null, available: true, unavailable_reason: null },
      ],
    },
  };
  deliver(list);
  out.list = snap();
  deliver({ content: [], structuredContent: { tools: [] } });
  out.empty = snap();
  deliver({ isError: true, content: [{ type: 'text', text: 'boom-219' }] });
  out.error = snap();
  deliver({ content: [], structuredContent: {} });
  out.noTools = snap();
  deliver({
    content: [],
    structuredContent: { tools: [{ name: 'a b', description: null, available: true, unavailable_reason: null, credentialStatus: 'not_required' }] },
  });
  out.onlySubs = snap();

  deliver(list);
  out.passedBeforeClick = passed.length;
  const again = { content: [], structuredContent: { tools: [list.structuredContent.tools[0]] } };
  respond = () => again;
  byId('settings-items').children[1].querySelectorAll('button')[0].click();
  await tick();
  out.afterClick = {
    calls: calls.slice(),
    passedCount: passed.length,
    passed: passed[0] ?? null,
    snap: snap(),
  };
  byId('back').click();
  await tick();
  out.afterBack = { calls: calls.slice(), reset: passed[1] ?? null, passedCount: passed.length, snap: snap() };
  // Issue #231: 符号化が要る名前（server の encode と同じ形になるか）
  const odd = "a!'()*~&?%日";
  deliver({ content: [], structuredContent: { tools: [{ name: odd, credentialStatus: 'unregistered' }] } });
  byId('settings-items').children[0].querySelectorAll('button')[0].click();
  out.oddUri = passed[passed.length - 1].structuredContent.uri;
  process.stdout.write(JSON.stringify(out));
})().catch((e) => {
  process.stderr.write(String(e && e.stack ? e.stack : e));
  process.exit(1);
});
"#;

fn leaf(name: &str, options: Value) -> Value {
    json!({
        "name": name,
        "description": format!("合成の葉（{name}）。"),
        "spec": { "usage": format!("probe-cli {name}"), "in": { "options": options } }
    })
}

fn top(name: &str, credential_ref: Option<&str>, leaves: Vec<Value>) -> Value {
    let mut c = json!({
        "name": name,
        "description": format!("合成の最上位の command（{name}）。"),
        "tool": "probe-cli",
        "subcommands": leaves
    });
    if let Some(r) = credential_ref {
        c["register"] = json!({
            "available": true,
            "credentialRef": r,
            "screen": {
                "title": format!("{name} の登録"),
                "fields": [{ "name": "target", "label": "対象", "type": "text", "required": true }]
            },
            "submit": { "command": format!("{name} reg-direct"), "args": { "stdinJson": true } }
        });
    }
    c
}

/// 合成の toolset。`probe`・`spare` は `register.credentialRef` を宣言し、`other` は宣言しない。
fn write_toolset(dir: &Path, record: &Path) {
    let stdin_json = json!({ "stdinJson": { "flag": "--stdin-json", "type": "boolean", "description": "stdin で JSON を受ける" } });
    let config = json!({
        "name": "settings-tools",
        "description": "open_settings の試験用の合成の toolset",
        "owner": { "name": "example" },
        "tools": { "probe-cli": { "entry": "main.js" } },
        "commands": [
            top("probe", Some("probe"), vec![leaf("reg-direct", stdin_json.clone()), leaf("probe-none", json!({}))]),
            top("spare", Some("spare"), vec![leaf("reg-direct", stdin_json)]),
            top("other", None, vec![leaf("other-none", json!({}))]),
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
        "{\n  \"name\": \"settings-tools\",\n  \"version\": \"0.1.0\",\n  \"files\": [\".manifest/\", \"tools/\"]\n}\n",
    )
    .unwrap();
    let main = dir.join("tools/probe-cli/main.js");
    fs::create_dir_all(main.parent().unwrap()).unwrap();
    fs::write(
        &main,
        LEAF_JS.replace(
            "__RECORD_DIR__",
            &serde_json::to_string(record.to_str().unwrap()).unwrap(),
        ),
    )
    .unwrap();
    fs::set_permissions(&main, fs::Permissions::from_mode(0o755)).unwrap();
}

struct Prep {
    sb: Sandbox,
    dir: PathBuf,
    record: PathBuf,
    /// server が決める保存の根
    root: PathBuf,
}

fn prep(name: &str) -> Prep {
    let sb = Sandbox::new(name);
    let dir = sb.dir("settings-tools");
    let record = sb.dir("record");
    let home = sb.root.join("home");
    let root = credential_root_from(None, Some(home.as_os_str())).expect("保存の根を決められない");
    write_toolset(&dir, &record);
    Prep {
        sb,
        dir,
        record,
        root,
    }
}

impl Prep {
    async fn serve(&self) -> Server {
        start_server_with(&self.sb, &self.dir, None, &[]).await
    }

    /// 葉が起きた記録の file の数。
    fn started(&self) -> usize {
        fs::read_dir(&self.record).map(|d| d.count()).unwrap_or(0)
    }
}

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(files_under(&p));
        } else {
            out.push(p);
        }
    }
    out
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

/// 道具を呼び、結果を JSON の形で返す（protocol の誤りは panic）。
async fn tool(c: &Conn, name: &'static str, args: Value) -> Value {
    let Value::Object(m) = args else {
        panic!("args は object")
    };
    let r = c
        .call_tool(CallToolRequestParams::new(name).with_arguments(m))
        .await
        .unwrap_or_else(|e| panic!("{name}: {e}"));
    serde_json::to_value(&r).unwrap()
}

/// error で無い結果の `structuredContent.tools`。
fn tools_of(r: &Value) -> Vec<Value> {
    assert_ne!(r["isError"], json!(true), "{r}");
    r["structuredContent"]["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("structuredContent.tools が無い: {r}"))
        .clone()
}

async fn settings(c: &Conn) -> Vec<Value> {
    tools_of(&tool(c, "open_settings", json!({})).await)
}

fn status_of<'a>(tools: &'a [Value], name: &str) -> &'a str {
    tools
        .iter()
        .find(|t| t["name"] == json!(name))
        .unwrap_or_else(|| panic!("{name} が一覧に無い: {tools:?}"))["credentialStatus"]
        .as_str()
        .unwrap_or_else(|| panic!("{name} の credentialStatus が文字列でない"))
}

fn strings(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => out.push(s.clone()),
        Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
        Value::Object(m) => m.values().for_each(|x| strings(x, out)),
        _ => {}
    }
}

/// `register_tool` の結果から、画面取得 URI を得る。
fn uri_in(r: &Value) -> String {
    let mut all = Vec::new();
    strings(r, &mut all);
    all.iter()
        .find_map(|s| {
            let i = s.find("ui://")?;
            let rest = &s[i..];
            let end = rest
                .find(|ch: char| ch.is_whitespace() || ch == '"')
                .unwrap_or(rest.len());
            Some(rest[..end].to_string())
        })
        .unwrap_or_else(|| panic!("結果に URI が無い: {r}"))
}

/// `resources/read` の HTML と MIME。
async fn read_html(c: &Conn, uri: &str) -> (String, String) {
    let r = c
        .read_resource(ReadResourceRequestParams::new(uri))
        .await
        .unwrap_or_else(|e| panic!("{uri}: {e}"));
    let v = serde_json::to_value(&r).unwrap();
    let contents = v["contents"].as_array().unwrap();
    assert_eq!(contents.len(), 1, "{v}");
    (
        contents[0]["text"].as_str().unwrap().to_string(),
        contents[0]["mimeType"].as_str().unwrap_or("").to_string(),
    )
}

/// E1: 標準 `tools/list` が `open_settings` と、その resourceUri・global の entrypoints を返す。
/// 既存の `tools_list`・`register_tool` は一覧に残り、設定メニューの宣言は付かない。
#[tokio::test]
async fn e1_tools_list_announces_open_settings_with_global_entrypoint() {
    let p = prep("os219_e1");
    let server = p.serve().await;
    let c = connect(&server, Some("proj-a")).await;
    let tools = serde_json::to_value(c.list_all_tools().await.expect("tools/list")).unwrap();
    let tools = tools.as_array().unwrap();
    let by_name = |name: &str| {
        let hits: Vec<&Value> = tools.iter().filter(|t| t["name"] == json!(name)).collect();
        assert_eq!(hits.len(), 1, "{name} が 1 つでない: {tools:?}");
        hits[0].clone()
    };

    let open = by_name("open_settings");
    assert_eq!(
        open["_meta"]["ui"]["resourceUri"],
        json!(SETTINGS_URI),
        "{open}"
    );
    assert_eq!(
        open["_meta"]["ui"]["entrypoints"],
        json!([{ "type": "global" }]),
        "{open}"
    );
    assert_eq!(open["inputSchema"]["type"], json!("object"), "{open}");
    assert_eq!(open["inputSchema"]["properties"], json!({}), "{open}");
    assert!(open["inputSchema"].get("required").is_none(), "{open}");

    // 既存の 2 道具は残り、設定メニューの宣言は付かない
    let list = by_name("tools_list");
    let register = by_name("register_tool");
    for t in [&list, &register] {
        assert!(t["_meta"]["ui"].get("entrypoints").is_none(), "{t}");
        assert_ne!(t["_meta"]["ui"]["resourceUri"], json!(SETTINGS_URI), "{t}");
    }
    assert!(
        register["_meta"]["ui"]["resourceUri"]
            .as_str()
            .is_some_and(|u| u.starts_with("ui://superbash/")),
        "{register}"
    );
    assert_eq!(
        register["inputSchema"]["properties"]
            .as_object()
            .map(|m| m.keys().cloned().collect::<Vec<_>>()),
        Some(vec!["command".to_string()]),
        "{register}"
    );
    c.cancel().await.ok();
    server.stop().await;
}

/// E2: 引数無しの `open_settings` は、`tools_list` と同じ並び・同じ 4 項目に `credentialStatus` を加えた物を返す。
/// 状態は、接続元キーと最上位の command の名前の軸に従う。開くだけでは、登録も葉の実行も起きない。
#[tokio::test]
async fn e2_open_settings_matches_tools_list_and_follows_credential_key() {
    let p = prep("os219_e2");
    let server = p.serve().await;
    let a = connect(&server, Some("proj-a")).await;
    let b = connect(&server, Some("proj-b")).await;
    let none = connect(&server, None).await;

    // 4 項目と並びは tools_list と一致する
    let listed = tools_of(&tool(&a, "tools_list", json!({})).await);
    let raw = tool(&a, "open_settings", json!({})).await;
    let opened = tools_of(&raw);
    let names: Vec<&str> = opened.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        [
            "probe",
            "probe reg-direct",
            "probe probe-none",
            "spare",
            "spare reg-direct",
            "other",
            "other other-none"
        ]
    );
    assert_eq!(listed.len(), opened.len());
    for (l, o) in listed.iter().zip(&opened) {
        let o = o.as_object().unwrap();
        let mut keys: Vec<&str> = o.keys().map(String::as_str).collect();
        keys.sort_unstable();
        let mut want: Vec<&str> = KEYS.iter().copied().chain(["credentialStatus"]).collect();
        want.sort_unstable();
        assert_eq!(keys, want, "{o:?}");
        for k in KEYS {
            assert_eq!(l[k], o[k], "{k} が tools_list と違う: {l} / {o:?}");
        }
    }
    // text の内容は structuredContent と同じで、URI は入れない
    let text: Value = serde_json::from_str(raw["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(text, raw["structuredContent"]);
    assert!(
        !raw["structuredContent"].to_string().contains("ui://"),
        "{raw}"
    );
    // Issue #231: content の 2 つ目は、登録画面（固定 URI）への標準の resource_link。他の block は無い
    assert_eq!(raw["content"].as_array().unwrap().len(), 2, "{raw}");
    assert_eq!(
        raw["content"][1],
        json!({
            "type": "resource_link",
            "uri": "ui://superbash/register",
            "name": "superbash-register",
            "description": "登録画面を表示する共通 App（MCP Apps）",
            "mimeType": APP_MIME
        }),
        "{raw}"
    );

    // 登録の前: credentialRef を宣言した最上位は unregistered、それ以外は not_required
    assert_eq!(status_of(&opened, "probe"), "unregistered");
    assert_eq!(status_of(&opened, "spare"), "unregistered");
    for name in [
        "probe reg-direct",
        "probe probe-none",
        "spare reg-direct",
        "other",
        "other other-none",
    ] {
        assert_eq!(status_of(&opened, name), "not_required", "{name}");
    }
    // 接続元キーが無い接続は、宣言した物を unknown にする（未登録としては扱わない）
    let headerless = settings(&none).await;
    assert_eq!(status_of(&headerless, "probe"), "unknown");
    assert_eq!(status_of(&headerless, "spare"), "unknown");
    assert_eq!(status_of(&headerless, "other"), "not_required");
    // 開くだけでは、葉は起きず、保存も無い
    assert_eq!(p.started(), 0, "open_settings だけで葉が起きた");
    assert!(
        files_under(&p.root).is_empty(),
        "open_settings だけで保存が出来た"
    );

    // 引数は受けない
    let bad = tool(&a, "open_settings", json!({ "command": "probe" })).await;
    assert_eq!(bad["isError"], json!(true), "{bad}");
    assert!(!bad.to_string().contains("resource_link"), "{bad}");

    // proj-a で probe を登録する（既存の register_tool → register_submit）
    let uri = uri_in(&tool(&a, "register_tool", json!({ "command": "probe" })).await);
    let done = tool(
        &a,
        "register_submit",
        json!({ "uri": uri, "values": { "target": "t1" } }),
    )
    .await;
    assert_eq!(
        done["structuredContent"]["status"],
        json!("completed"),
        "{done}"
    );
    assert_eq!(files_under(&p.root).len(), 1);

    // 同じ接続元キー・同じ最上位だけが registered になる
    let raw_after = tool(&a, "open_settings", json!({})).await;
    let after = tools_of(&raw_after);
    assert_eq!(status_of(&after, "probe"), "registered");
    assert_eq!(status_of(&after, "spare"), "unregistered");
    assert_eq!(status_of(&after, "probe reg-direct"), "not_required");
    assert_eq!(status_of(&settings(&b).await, "probe"), "unregistered");
    assert_eq!(status_of(&settings(&none).await, "probe"), "unknown");
    // 値・保存の場所は返さない
    let json = raw_after.to_string();
    assert!(!json.contains(SECRET), "結果に合成の値がある");
    assert!(
        !json.contains(p.root.to_str().unwrap()),
        "結果に保存の根がある"
    );

    for c in [a, b, none] {
        c.cancel().await.ok();
    }
    server.stop().await;
}

/// E3（server の側）: `ui://superbash/settings` の `resources/read` が、設定メニューの App の HTML を返す。
/// HTML には `mcp-app/settings.js` がそのまま入る（下の node の試験が動かす物と同じ）。
#[tokio::test]
async fn e3_settings_resource_returns_app_html() {
    let p = prep("os219_e3");
    let server = p.serve().await;
    let c = connect(&server, Some("proj-a")).await;
    let (html, mime) = read_html(&c, SETTINGS_URI).await;
    assert_eq!(mime, APP_MIME);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("mcp-app");
    let js = fs::read_to_string(root.join("settings.js")).unwrap();
    let register_js = fs::read_to_string(root.join("register.js")).unwrap();
    assert!(
        html.contains(&js),
        "HTML に settings.js がそのまま入っていない"
    );
    assert!(!html.contains("__SUPERBASH_APP_MODULE__"), "置き換え残り");
    assert!(html.contains("const SuperbashBaseApp = "));
    assert_eq!(html.matches("</script").count(), 1);
    for want in [
        "<div id=\"settings\" data-state=\"waiting\">",
        "<h1 id=\"settings-title\">Superbash 設定</h1>",
        "<table id=\"settings-table\" hidden>",
        "<thead><tr><th scope=\"col\">コマンド名</th><th scope=\"col\">登録状態</th><th scope=\"col\">操作</th></tr></thead>",
        "<tbody id=\"settings-items\"></tbody>",
        "<div id=\"register-view\" hidden>",
        "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; form-action 'none'; base-uri 'none'\">",
    ] {
        assert!(html.contains(want), "HTML に {want} が無い");
    }
    // 既存の共通 App の処理（register.js）は、変えずに使う（登録の処理を新しく書いていない）
    // Issue #231: 登録の button は register_tool を呼ばず、登録画面の URI を渡す
    assert!(!js.contains("name: \"register_tool\""));
    assert!(js.contains("ui://superbash/register?command="));
    assert!(
        !js.contains("register_submit"),
        "settings.js が登録の送信を自分で行う"
    );
    assert!(register_js.contains("name: \"register_submit\","));
    for banned in [
        "<iframe",
        "innerHTML",
        "outerHTML",
        "insertAdjacentHTML",
        "document.write",
        "fetch(",
        "XMLHttpRequest",
        "localStorage",
        "sessionStorage",
        "eval(",
    ] {
        assert!(!js.contains(banned), "settings.js に {banned} がある");
    }
    // 一覧の resources/list にも出る
    let listed =
        serde_json::to_value(c.list_all_resources().await.expect("resources/list")).unwrap();
    assert!(
        listed
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["uri"] == json!(SETTINGS_URI) && r["mimeType"] == json!(APP_MIME)),
        "{listed}"
    );
    c.cancel().await.ok();
    server.stop().await;
}

/// E3・E4（画面の側）: `mcp-app/settings.js` を node の上で動かし、状態別の表示、一覧 0 件と取得の誤りの区別、
/// button が道具を呼ばずに登録画面の URI を共通 App の処理へ渡す事を確かめる（Issue #231）。
#[test]
fn e3_e4_settings_js_renders_states_and_routes_selection_to_register_uri() {
    let sb = Sandbox::new("os219_js");
    let harness = sb.dir("harness").join("harness.js");
    fs::write(&harness, HARNESS_JS).unwrap();
    let js = Path::new(env!("CARGO_MANIFEST_DIR")).join("mcp-app/settings.js");
    let out = std::process::Command::new("node")
        .arg(&harness)
        .arg(&js)
        .output()
        .expect("node を起動できない");
    assert!(
        out.status.success(),
        "harness が失敗した: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: Value = serde_json::from_slice(&out.stdout).expect("harness の出力が JSON でない");

    // Host の toolresult を受けるのは設定メニューの処理 1 つだけ（共通 App の処理は Host へ繋がない）
    assert_eq!(v["hostHandlerCount"], json!(1), "{v}");
    assert_eq!(v["initial"]["state"], json!("waiting"));

    // 一覧: 状態別の表示
    let list = &v["list"];
    assert_eq!(list["state"], json!("list"), "{list}");
    assert_eq!(list["statusHidden"], json!(true));
    let items = list["items"].as_array().unwrap();
    assert_eq!(items.len(), 6, "{items:?}");
    assert_eq!(list["tableHidden"], json!(false), "{list}");
    // #224: 行は最上位だけで、欄は コマンド名・登録状態・操作 の 3 つ。下の要素・概要・利用できない理由の文は出さない
    for item in items {
        assert_eq!(item["tag"], json!("tr"), "{item}");
        let cls: Vec<&str> = item["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["cls"].as_str().unwrap())
            .collect();
        assert_eq!(cls, ["name", "credential", "action"], "{item}");
        assert!(!item["command"].as_str().unwrap().contains(' '), "{item}");
    }
    let shown = list["texts"].to_string();
    for hidden in [
        "reg run",
        "plain sub",
        "登録済みの物",
        "実行用の手順",
        "準備中",
    ] {
        assert!(
            !shown.contains(hidden),
            "画面に {hidden} が出ている: {shown}"
        );
    }
    let credential = |item: &Value| -> Option<String> {
        item["lines"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["cls"] == json!("credential"))
            .map(|l| l["text"].as_str().unwrap().to_string())
    };
    let has_line = |item: &Value, cls: &str, text: &str| {
        item["lines"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["cls"] == json!(cls) && l["text"] == json!(text))
    };
    // registered: 登録済み・再登録
    assert_eq!(items[0]["command"], json!("reg"));
    assert_eq!(items[0]["credentialStatus"], json!("registered"));
    assert_eq!(credential(&items[0]).as_deref(), Some("登録済み"));
    assert_eq!(items[0]["buttons"], json!(["再登録"]));
    assert!(has_line(&items[0], "name", "reg"), "{}", items[0]);
    assert!(
        !has_line(&items[0], "description", "登録済みの物"),
        "{}",
        items[0]
    );
    // unregistered: 未登録・登録。利用できない理由も出す
    assert_eq!(items[1]["credentialStatus"], json!("unregistered"));
    assert_eq!(credential(&items[1]).as_deref(), Some("未登録"));
    assert_eq!(items[1]["buttons"], json!(["登録"]));
    assert!(
        items[1]["unavailable"] == json!(["利用不可"]),
        "{}",
        items[1]
    );
    // not_required: 資格情報の表示も button も無い
    assert_eq!(items[2]["credentialStatus"], json!("not_required"));
    assert_eq!(items[2]["command"], json!("plain"));
    assert_eq!(credential(&items[2]).as_deref(), Some("資格不要"));
    assert_eq!(items[2]["unavailable"], json!([]));
    assert_eq!(items[2]["buttons"], json!([]));
    // unknown・知らない値・値無し: 確認できないと出し、button は無い（未登録として扱わない）
    for (i, status) in [(3, "unknown"), (4, "something-else"), (5, "unknown")] {
        assert_eq!(items[i]["credentialStatus"], json!(status), "{}", items[i]);
        assert_eq!(
            credential(&items[i]).as_deref(),
            Some("確認不能"),
            "{}",
            items[i]
        );
        assert_eq!(items[i]["buttons"], json!([]), "{}", items[i]);
    }

    // 一覧 0 件と、取得の誤りは別の状態
    let empty = &v["empty"];
    assert_eq!(empty["state"], json!("empty"), "{empty}");
    assert_eq!(empty["status"], json!("コマンドが無い"));
    assert_eq!(empty["statusHidden"], json!(false));
    assert_eq!(empty["items"], json!([]));
    assert_eq!(empty["tableHidden"], json!(true));
    // 下の要素だけの一覧も、行が無いので 0 件の表示
    let only_subs = &v["onlySubs"];
    assert_eq!(only_subs["state"], json!("empty"), "{only_subs}");
    assert_eq!(only_subs["items"], json!([]));
    assert_eq!(only_subs["tableHidden"], json!(true));
    let error = &v["error"];
    assert_eq!(error["state"], json!("error"), "{error}");
    assert!(
        error["status"].as_str().unwrap().contains("boom-219"),
        "{error}"
    );
    assert_eq!(error["statusHidden"], json!(false));
    assert_eq!(error["items"], json!([]));
    assert_eq!(error["tableHidden"], json!(true));
    assert_eq!(v["noTools"]["state"], json!("error"), "{}", v["noTools"]);

    // 選択: 道具は呼ばず、登録画面の URI を register_tool の結果と同じ形で共通 App の処理へ 1 度渡す
    assert_eq!(
        v["passedBeforeClick"],
        json!(0),
        "Host の結果が共通 App の処理へ流れた"
    );
    let click = &v["afterClick"];
    assert_eq!(click["calls"], json!([]), "{click}");
    assert_eq!(click["passedCount"], json!(1), "{click}");
    let unreg = "ui://superbash/register?command=unreg";
    assert_eq!(
        click["passed"],
        json!({ "content": [{ "type": "text", "text": unreg }], "structuredContent": { "uri": unreg } }),
        "{click}"
    );
    assert_eq!(
        v["oddUri"],
        json!(superbash::mcp::apps::screen_uri("a!'()*~&?%日")),
        "符号化が server と違う"
    );
    assert_eq!(click["snap"]["settingsHidden"], json!(true));
    assert_eq!(click["snap"]["registerHidden"], json!(false));

    // 一覧へ戻る: open_settings を引数無しで呼び直し、一覧を出し直す
    let back = &v["afterBack"];
    assert_eq!(
        back["calls"],
        json!([{ "name": "open_settings", "arguments": {} }]),
        "{back}"
    );
    assert_eq!(back["snap"]["state"], json!("list"), "{back}");
    assert_eq!(back["snap"]["settingsHidden"], json!(false));
    assert_eq!(back["snap"]["registerHidden"], json!(true));
    assert_eq!(back["snap"]["items"].as_array().unwrap().len(), 1);
}

/// Issue #224 の E3: 実際の manifest（`packages/commands/.manifest/toolconfig.json`）の全項目を `open_settings` の形で
/// 画面へ渡し、最上位の command だけが行になる事を確かめる。登録状態は合成である（実際の資格情報は読まない）。
#[test]
fn issue224_real_manifest_shows_top_level_rows_only() {
    fn walk(c: &Value, parent: &str, status: &str, out: &mut Vec<Value>) {
        let name = c["name"].as_str().unwrap();
        // 最上位の識別の根拠: command の name は空白を含まない（src/config.rs の検証）
        assert!(!name.contains(char::is_whitespace), "name に空白: {name:?}");
        let full = if parent.is_empty() {
            name.to_string()
        } else {
            format!("{parent} {name}")
        };
        out.push(json!({
            "name": full,
            "description": c["description"],
            "available": Value::Null,
            "unavailable_reason": Value::Null,
            "credentialStatus": status
        }));
        for s in c["subcommands"].as_array().into_iter().flatten() {
            walk(s, &full, "not_required", out);
        }
    }

    let manifest =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../commands/.manifest/toolconfig.json");
    let config: Value =
        serde_json::from_str(&fs::read_to_string(&manifest).expect("manifest を読めない")).unwrap();
    // credentialRef を宣言した最上位へ、合成の状態を順に割り当てる。宣言の無い物は not_required
    let cycle = ["registered", "unregistered", "unknown"];
    let mut declared = 0usize;
    let mut tools = Vec::new();
    let mut tops: Vec<(String, &str)> = Vec::new();
    for c in config["commands"].as_array().unwrap() {
        let status = if c["register"]["credentialRef"].is_string() {
            declared += 1;
            cycle[(declared - 1) % cycle.len()]
        } else {
            "not_required"
        };
        tops.push((c["name"].as_str().unwrap().to_string(), status));
        walk(c, "", status, &mut tools);
    }
    // Issue #224 の時点の実際の一覧: 全 24 項目、最上位 4 件
    assert_eq!(tools.len(), 24, "manifest の項目数が変わった");
    assert_eq!(tops.len(), 4, "manifest の最上位の数が変わった");

    let sb = Sandbox::new("os224_real");
    let dir = sb.dir("harness");
    let harness = dir.join("harness.js");
    let input = dir.join("tools.json");
    fs::write(&harness, HARNESS_JS).unwrap();
    fs::write(&input, serde_json::to_string(&tools).unwrap()).unwrap();
    let js = Path::new(env!("CARGO_MANIFEST_DIR")).join("mcp-app/settings.js");
    let out = std::process::Command::new("node")
        .arg(&harness)
        .arg(&js)
        .arg(&input)
        .output()
        .expect("node を起動できない");
    assert!(
        out.status.success(),
        "harness が失敗した: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: Value = serde_json::from_slice(&out.stdout).expect("harness の出力が JSON でない");
    let real = &v["real"];
    assert_eq!(real["state"], json!("list"), "{real}");
    assert_eq!(real["tableHidden"], json!(false));
    let items = real["items"].as_array().unwrap();
    assert_eq!(items.len(), tops.len(), "{items:?}");
    for (item, (name, status)) in items.iter().zip(&tops) {
        let (label, buttons) = match *status {
            "registered" => ("登録済み", json!(["再登録"])),
            "unregistered" => ("未登録", json!(["登録"])),
            "unknown" => ("確認不能", json!([])),
            _ => ("資格不要", json!([])),
        };
        assert_eq!(item["command"], json!(name), "{item}");
        assert_eq!(item["credentialStatus"], json!(status), "{item}");
        assert_eq!(
            item["lines"],
            json!([
                { "cls": "name", "text": name },
                { "cls": "credential", "text": label },
                { "cls": "action", "text": "" }
            ]),
            "{item}"
        );
        assert_eq!(item["buttons"], buttons, "{item}");
        assert_eq!(item["unavailable"], json!([]), "{item}");
    }
    // 下の要素の名前と、概要の文は、画面のどこにも出ない
    let texts: Vec<&str> = real["texts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t.as_str().unwrap())
        .collect();
    let joined = texts.join("\n");
    for t in &tools {
        let name = t["name"].as_str().unwrap();
        if name.contains(' ') {
            assert!(!texts.contains(&name), "下の要素 {name} が画面に出ている");
        }
        if let Some(d) = t["description"].as_str().filter(|d| !d.is_empty()) {
            assert!(!joined.contains(d), "概要が画面に出ている: {d}");
        }
    }
}

/// E4（server の側）: 一覧の名前をそのまま既存の `register_tool` へ渡すと、個別の画面の URI が返り、その URI を読める。
/// `register_tool` の直接の呼出しの結果は、`open_settings` の前後で変わらない。
#[tokio::test]
async fn e4_listed_name_reaches_existing_register_tool_and_direct_call_is_unchanged() {
    let p = prep("os219_e4");
    let server = p.serve().await;
    let c = connect(&server, Some("proj-a")).await;

    // 直接の呼出し（open_settings の前）
    let direct_before = tool(&c, "register_tool", json!({ "command": "probe" })).await;
    assert_ne!(direct_before["isError"], json!(true), "{direct_before}");

    // 一覧で button が出る物（unregistered）の名前を、そのまま register_tool へ渡す
    let opened = settings(&c).await;
    let selectable: Vec<&str> = opened
        .iter()
        .filter(|t| t["credentialStatus"] == json!("unregistered"))
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(selectable, ["probe", "spare"]);
    let mut uris = Vec::new();
    for name in &selectable {
        let r = tool(&c, "register_tool", json!({ "command": name })).await;
        assert_ne!(r["isError"], json!(true), "{name}: {r}");
        let uri = uri_in(&r);
        assert_ne!(uri, SETTINGS_URI);
        let (html, mime) = read_html(&c, &uri).await;
        assert_eq!(mime, APP_MIME, "{uri}");
        assert!(
            html.contains(&format!("{name} の登録")),
            "{uri} の画面に題が無い"
        );
        uris.push(uri);
    }
    assert_ne!(uris[0], uris[1]);

    // 直接の呼出しは、open_settings の後も同じ結果
    let direct_after = tool(&c, "register_tool", json!({ "command": "probe" })).await;
    assert_eq!(direct_before, direct_after);
    assert_eq!(uri_in(&direct_after), uris[0]);

    // ここまでは開く・読むだけで、葉は起きず、保存も無い
    assert_eq!(p.started(), 0);
    assert!(files_under(&p.root).is_empty());

    // 既存の登録の処理で登録でき、一覧の状態が変わる
    let done = tool(
        &c,
        "register_submit",
        json!({ "uri": uris[0], "values": { "target": "t1" } }),
    )
    .await;
    assert_eq!(
        done["structuredContent"]["status"],
        json!("completed"),
        "{done}"
    );
    assert_eq!(p.started(), 1);
    assert_eq!(status_of(&settings(&c).await, "probe"), "registered");

    c.cancel().await.ok();
    server.stop().await;
}
