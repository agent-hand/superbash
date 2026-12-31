//! 追加入力の画面（Issue #47 T6/E6 の 12/31 05:28 追記）を、実際の superbash（HTTP）と MCP client で確かめる実装側の試験。
//! `input_required` の結果が `registrationId`・`status`・`stepId`・`uri` を持ち、その `uri` の `resources/read` が
//! 対応する step のフォーム HTML（`form[data-submit]`・`select`・`multiple`・`option`）を返す事を見る。
//! 承認済みの独立試験（register_v12_*.rs）とは別の file で、toolset・登録コマンド・値は全て合成である。

mod common;

use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use common::{Sandbox, Server, is_error, start_server, text};
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult, ReadResourceRequestParams};
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};

type Conn = RunningService<RoleClient, ()>;

const APP_MIME: &str = "text/html;profile=mcp-app";
const SYNTH_CTX: &str = "SYNTH-CTX-step-4c1d77";

/// 合成の登録コマンド。begin で追加入力（select・multiselect・text）を求める。他は failed。
const LEAF_JS: &str = r#"#!/usr/bin/env node
'use strict';
let buf = '';
process.stdin.setEncoding('utf8');
process.stdin.on('data', (d) => {
  buf += d;
});
process.stdin.on('end', () => {
  let req = null;
  try {
    req = JSON.parse(buf);
  } catch (e) {
    req = null;
  }
  const out = (o) => process.stdout.write(JSON.stringify(o) + '\n');
  if (!req || typeof req !== 'object') {
    process.exit(0);
  }
  if (process.argv[2] === 'probe-step-reg' && req.op === 'begin') {
    out({
      kind: 'input',
      screen: {
        title: '権限の選択',
        fields: [
          {
            name: 'perm',
            label: '権限 <b>',
            type: 'select',
            required: true,
            options: [
              { value: 'p1', label: '読取 <i>P1</i>' },
              { value: 'p2', label: '書込' },
            ],
          },
          {
            name: 'scopes',
            label: '範囲',
            type: 'multiselect',
            options: [
              { value: 's1', label: 'S1' },
              { value: 's2', label: 'S2' },
              { value: 's3', label: 'S3' },
            ],
          },
          { name: 'note', label: 'メモ', type: 'text' },
        ],
      },
      context: { mark: 'SYNTH-CTX-step-4c1d77' },
    });
  } else {
    out({ kind: 'failed', reason: 'SYNTH-REASON-step' });
  }
  process.exit(0);
});
"#;

/// 同じ画面定義から期待するフォーム（#98 の合成 Host の `screenHtml` と同じ並び）。
const EXPECTED_FORM: &str = "<form id=\"fields\" autocomplete=\"off\" data-submit=\"1\">\n\
<div class=\"field\">\n\
<label for=\"field-0\">権限 &lt;b&gt;</label>\n\
<select id=\"field-0\" name=\"perm\" required>\n\
<option value=\"p1\">読取 &lt;i&gt;P1&lt;/i&gt;</option>\n\
<option value=\"p2\">書込</option>\n\
</select>\n\
</div>\n\
<div class=\"field\">\n\
<label for=\"field-1\">範囲</label>\n\
<select id=\"field-1\" name=\"scopes\" multiple>\n\
<option value=\"s1\">S1</option>\n\
<option value=\"s2\">S2</option>\n\
<option value=\"s3\">S3</option>\n\
</select>\n\
</div>\n\
<div class=\"field\">\n\
<label for=\"field-2\">メモ</label>\n\
<input id=\"field-2\" name=\"note\" type=\"text\">\n\
</div>\n\
</form>";

fn write_toolset(dir: &Path) {
    let config = json!({
        "name": "register-step-screen-tools",
        "description": "追加入力の画面の試験用の合成の toolset",
        "owner": { "name": "example" },
        "tools": { "reg-cli": { "entry": "main.js" } },
        "commands": [
            {
                "name": "probe-step",
                "description": "登録を宣言する合成の command（probe-step）。",
                "tool": "reg-cli",
                "spec": { "subcommand": "probe-step", "usage": "reg-cli probe-step" },
                "register": {
                    "available": true,
                    "credentialRef": "probe-s",
                    "screen": {
                        "title": "probe-step の登録",
                        "fields": [{ "name": "target", "label": "対象", "required": true }]
                    },
                    "submit": { "command": "probe-step-reg" }
                }
            },
            {
                "name": "probe-step-reg",
                "description": "合成の登録コマンド（probe-step-reg）。",
                "tool": "reg-cli",
                "spec": { "subcommand": "probe-step-reg", "usage": "reg-cli probe-step-reg", "in": { "options": {} } }
            }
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
        "{\n  \"name\": \"register-step-screen-tools\",\n  \"version\": \"0.1.0\",\n  \"files\": [\".manifest/\", \"tools/\"]\n}\n",
    )
    .unwrap();
    let main = dir.join("tools/reg-cli/main.js");
    fs::create_dir_all(main.parent().unwrap()).unwrap();
    fs::write(&main, LEAF_JS).unwrap();
    fs::set_permissions(&main, fs::Permissions::from_mode(0o755)).unwrap();
}

fn sc(r: &CallToolResult) -> Value {
    r.structured_content.clone().unwrap_or(Value::Null)
}

async fn connect(server: &Server, project: &'static str) -> Conn {
    let mut headers = HashMap::new();
    headers.insert(
        http::HeaderName::from_static("x-superbash-project"),
        http::HeaderValue::from_static(project),
    );
    let config =
        StreamableHttpClientTransportConfig::with_uri(server.url()).custom_headers(headers);
    ().serve(StreamableHttpClientTransport::from_config(config))
        .await
        .expect("initialize")
}

async fn call_named(c: &Conn, name: &'static str, args: Value) -> CallToolResult {
    let Value::Object(m) = args else { panic!() };
    c.call_tool(CallToolRequestParams::new(name).with_arguments(m))
        .await
        .expect("tools/call")
}

/// `resources/read` の結果（JSON の形）。error は文字列で返す。
async fn read(c: &Conn, uri: &str) -> Result<Value, String> {
    c.read_resource(ReadResourceRequestParams::new(uri))
        .await
        .map(|r| serde_json::to_value(&r).unwrap())
        .map_err(|e| e.to_string())
}

#[tokio::test]
async fn input_required_returns_uri_and_step_html() {
    let sb = Sandbox::new("register-step-screen");
    let dir = sb.root.join("step-toolset");
    fs::create_dir_all(&dir).unwrap();
    write_toolset(&dir);
    let server = start_server(&sb, &dir, None).await;
    let a1 = connect(&server, "proj-a").await;
    let b1 = connect(&server, "proj-b").await;

    let r = call_named(&a1, "register_tool", json!({ "command": "probe-step" })).await;
    assert!(!is_error(&r), "register_tool: {}", text(&r));
    let uri0 = sc(&r)["uri"].as_str().expect("uri").to_string();

    // 開始: 追加入力待ち。結果は registrationId・status・stepId・uri だけ（画面定義・context は載らない）。
    let r = call_named(
        &a1,
        "register_submit",
        json!({ "uri": uri0, "values": { "target": "t1" } }),
    )
    .await;
    assert!(!is_error(&r), "register_submit: {}", text(&r));
    let body = sc(&r);
    assert_eq!(body["status"], "input_required", "{body}");
    let id = body["registrationId"]
        .as_str()
        .expect("registrationId")
        .to_string();
    let step = body["stepId"].as_str().expect("stepId").to_string();
    let uri = body["uri"].as_str().expect("uri").to_string();
    let mut keys: Vec<&str> = body
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort();
    assert_eq!(
        keys,
        ["registrationId", "status", "stepId", "uri"],
        "{body}"
    );
    assert_eq!(
        uri,
        format!("ui://superbash/register?step={step}"),
        "{body}"
    );
    let all = serde_json::to_string(&r).unwrap();
    assert!(!all.contains(SYNTH_CTX), "結果に context がある: {all}");

    // その uri の resources/read: 対応する step のフォーム HTML。
    let res = read(&a1, &uri)
        .await
        .unwrap_or_else(|e| panic!("{uri}: {e}"));
    let contents = res["contents"].as_array().unwrap();
    assert_eq!(contents.len(), 1, "{res}");
    assert_eq!(contents[0]["uri"], uri.as_str(), "{res}");
    assert_eq!(contents[0]["mimeType"], APP_MIME, "{res}");
    let html = contents[0]["text"].as_str().unwrap().to_string();
    // 照合用（#98 の合成 Host の screenHtml との比較に使う）
    let dump = Path::new(env!("CARGO_TARGET_TMPDIR")).join("register-step-screen.html");
    fs::write(&dump, &html).unwrap();
    assert!(html.contains("<h1 id=\"title\">権限の選択</h1>"), "{html}");
    assert!(html.contains(EXPECTED_FORM), "{html}");
    assert!(!html.contains("<script"), "{html}");
    assert!(!html.contains("<b>") && !html.contains("<i>"), "{html}");
    assert!(!html.contains(SYNTH_CTX), "{html}");

    // 読んでも記録は変わらない: もう一度同じ HTML が返る。
    let again = read(&a1, &uri)
        .await
        .unwrap_or_else(|e| panic!("{uri}: {e}"));
    assert_eq!(again["contents"][0]["text"], html.as_str());

    // 他の接続・知らない step は、知らない URI と同じ扱い（error）。
    let other = read(&b1, &uri).await;
    let unknown = read(&a1, "ui://superbash/register?step=nosuchstep").await;
    assert!(other.is_err(), "他の接続が読めた: {other:?}");
    assert!(unknown.is_err(), "知らない step が読めた: {unknown:?}");
    assert_eq!(
        other.unwrap_err(),
        unknown.unwrap_err().replace("nosuchstep", &step)
    );

    // 取消の後は、開始した接続からも読めない。
    let r = call_named(&a1, "register_cancel", json!({ "registrationId": id })).await;
    assert!(!is_error(&r), "register_cancel: {}", text(&r));
    assert_eq!(sc(&r)["status"], "cancelled", "{}", sc(&r));
    let after = read(&a1, &uri).await;
    assert!(after.is_err(), "取消の後に読めた: {after:?}");

    let _ = a1.cancel().await;
    let _ = b1.cancel().await;
    server.stop().await;
}
