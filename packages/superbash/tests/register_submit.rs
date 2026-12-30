//! 登録入口（`register_submit`）の独立テスト（Issue #82）。
//! 仕様 `docs/specs/credential-register-tool.md`（SHA 5ba723d）7 章の T-01〜T-11 と T-14 に 1 対 1 で対応する。
//! 実際の superbash（HTTP）と MCP client で確かめる。toolset は test の中で合成し、値は全て合成である。
//! 葉は、受け取った argv・env・stdin を記録の dir に 1 行ずつ書く。葉が起動されたかは、その記録の行数で見る。

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use common::*;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use serde_json::{Value, json};

const VALUE_ACCOUNT: &str = "synthetic-account-7f3a";
const VALUE_TOKEN: &str = "synthetic-token-91c2";
const VALUE_KEY: &str = "synthetic-key-33b0";
const MARK_OUT: &str = "LEAF-STDOUT-MARK-5d1e";
const MARK_ERR: &str = "LEAF-STDERR-MARK-8a40";

/// 葉（`recv-cli`）。argv の先頭（subcommand）ごとの file に、argv・env・stdin を 1 行の JSON で足す。
/// stdout・stderr には目印を出す。`recv-fail` は 7 で終わり、`recv-slow` は終わらない（20 分で自分から止まる）。
const LEAF_JS: &str = r#"#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const RECORD = __RECORD_DIR__;
const argv = process.argv.slice(2);
const sub = argv[0] || 'none';
process.stdout.write('LEAF-STDOUT-MARK-5d1e\n');
process.stderr.write('LEAF-STDERR-MARK-8a40\n');
let buf = '';
process.stdin.setEncoding('utf8');
process.stdin.on('data', (d) => {
  buf += d;
});
process.stdin.on('end', () => {
  const line = JSON.stringify({ argv, env: process.env, stdin: buf });
  fs.appendFileSync(path.join(RECORD, sub + '.jsonl'), line + '\n');
  if (sub === 'recv-fail') process.exit(7);
  if (sub === 'recv-slow') {
    setTimeout(() => process.exit(9), 20 * 60 * 1000);
    return;
  }
  process.exit(0);
});
"#;

const DIST_MAIN: &str = "export const main = { meta: { name: 'dist-cli' } };\nexport async function run() {\n  return 0;\n}\n";
const DIST_CLI: &str = "#!/usr/bin/env node\nimport { run } from './main.mjs';\nprocess.exitCode = await run(process.argv.slice(2));\n";

fn leaf(name: &str, options: Value) -> Value {
    json!({
        "name": name,
        "description": format!("画面の送信を受ける合成の葉（{name}）。"),
        "tool": "recv-cli",
        "spec": { "subcommand": name, "usage": format!("recv-cli {name}"), "in": { "options": options } }
    })
}

fn screen(name: &str, tool: &str, fields: Value, submit: Option<Value>) -> Value {
    let mut register = json!({
        "available": true,
        "screen": { "title": format!("{name} の登録"), "fields": fields }
    });
    if let Some(s) = submit {
        register["submit"] = s;
    }
    json!({
        "name": name,
        "description": format!("登録画面を宣言する合成の command（{name}）。"),
        "tool": tool,
        "spec": { "subcommand": name, "usage": format!("{tool} {name}") },
        "register": register
    })
}

fn account_token_fields() -> Value {
    json!([
        { "name": "account", "label": "アカウント", "required": true },
        { "name": "token", "label": "トークン", "type": "password", "required": true },
        { "name": "note", "label": "メモ" }
    ])
}

/// 合成の toolset を `dir` に書き、その定義（toolconfig の値）を返す。
fn write_toolset(dir: &Path, record: &Path) -> Value {
    let mode =
        json!({ "mode": { "flag": "--mode", "type": "string", "description": "合成の引数" } });
    let commands = vec![
        screen(
            "alpha",
            "recv-cli",
            account_token_fields(),
            Some(json!({ "command": "recv-a", "args": { "mode": "store" } })),
        ),
        screen(
            "beta",
            "recv-cli",
            json!([{ "name": "key", "label": "鍵", "type": "password", "required": true }]),
            Some(json!({ "command": "recv-b" })),
        ),
        screen(
            "failing",
            "recv-cli",
            account_token_fields(),
            Some(json!({ "command": "recv-fail" })),
        ),
        screen(
            "slow",
            "recv-cli",
            account_token_fields(),
            Some(json!({ "command": "recv-slow" })),
        ),
        screen("nosubmit", "recv-cli", account_token_fields(), None),
        json!({
            "name": "plain",
            "description": "登録画面を宣言しない合成の command。",
            "tool": "recv-cli",
            "spec": { "subcommand": "plain", "usage": "recv-cli plain" }
        }),
        leaf("recv-a", mode),
        leaf("recv-b", json!({})),
        leaf("recv-fail", json!({})),
        leaf("recv-slow", json!({})),
        // T-14: tools/<主体>/dist/ を持つ tool の、register のある要素
        screen(
            "dist-reg",
            "dist-cli",
            json!([
                { "name": "host", "label": "接続先" },
                { "name": "secret", "label": "秘密", "type": "password" },
                { "name": "memo", "label": "メモ", "type": "text", "description": "合成の欄" },
                { "name": "owner", "label": "持ち主", "required": true }
            ]),
            None,
        ),
    ];
    let config = json!({
        "name": "submit-tools",
        "description": "登録入口（register_submit）の独立テスト用の合成の toolset",
        "owner": { "name": "example" },
        "tools": {
            "recv-cli": { "entry": "main.js" },
            "dist-cli": { "entry": "dist/cli.mjs", "module": "dist/main.mjs" }
        },
        "commands": commands
    });

    let exec = |p: &Path, text: &str| {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
        fs::set_permissions(p, fs::Permissions::from_mode(0o755)).unwrap();
    };
    fs::create_dir_all(dir.join(".manifest")).unwrap();
    fs::write(
        dir.join(".manifest/toolconfig.json"),
        serde_json::to_string_pretty(&config).unwrap(),
    )
    .unwrap();
    fs::write(
        dir.join("package.json"),
        "{\n  \"name\": \"submit-tools\",\n  \"version\": \"0.1.0\",\n  \"files\": [\".manifest/\", \"tools/\"]\n}\n",
    )
    .unwrap();
    let record_lit = serde_json::to_string(record.to_str().unwrap()).unwrap();
    exec(
        &dir.join("tools/recv-cli/main.js"),
        &LEAF_JS.replace("__RECORD_DIR__", &record_lit),
    );
    exec(&dir.join("tools/dist-cli/dist/cli.mjs"), DIST_CLI);
    exec(&dir.join("tools/dist-cli/dist/main.mjs"), DIST_MAIN);
    config
}

/// 葉 `sub` の記録（起動 1 回が 1 行）。
fn records(record: &Path, sub: &str) -> Vec<Value> {
    match fs::read_to_string(record.join(format!("{sub}.jsonl"))) {
        Ok(text) => text
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// 全ての葉の起動の回数。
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

async fn call_named(c: &Client, name: &'static str, args: Value) -> CallToolResult {
    let Value::Object(m) = args else { panic!() };
    c.call_tool(CallToolRequestParams::new(name).with_arguments(m))
        .await
        .expect("tools/call")
}

async fn submit(c: &Client, args: Value) -> CallToolResult {
    call_named(c, "register_submit", args).await
}

/// `register_tool` が返す画面の URI。
async fn screen_uri(c: &Client, command: &str) -> String {
    let r = call_named(c, "register_tool", json!({ "command": command })).await;
    assert!(!is_error(&r), "{command}: {}", text(&r));
    r.structured_content.clone().unwrap()["uri"]
        .as_str()
        .unwrap()
        .to_string()
}

/// 「誤りの結果」（P-RES-3）: isError が真、structuredContent が無い、葉が起動されない。
async fn assert_rejected(c: &Client, record: &Path, what: &str, args: Value) {
    let before = launches(record);
    let r = submit(c, args).await;
    assert!(is_error(&r), "{what}: isError が真で無い: {}", text(&r));
    assert!(
        r.structured_content.is_none(),
        "{what}: structuredContent がある: {:?}",
        r.structured_content
    );
    assert_eq!(launches(record), before, "{what}: 葉が起動された");
}

/// T-09: 結果のどこにも、values の値と、葉が出した目印が無い。
fn assert_no_leak(what: &str, r: &CallToolResult) {
    let all = serde_json::to_string(r).unwrap();
    for needle in [VALUE_ACCOUNT, VALUE_TOKEN, VALUE_KEY, MARK_OUT, MARK_ERR] {
        assert!(
            !all.contains(needle),
            "{what}: 結果に {needle} がある: {all}"
        );
    }
}

fn values() -> Value {
    json!({ "account": VALUE_ACCOUNT, "token": VALUE_TOKEN })
}

#[tokio::test]
async fn register_submit_contract_t01_to_t11() {
    let sb = Sandbox::new("t82-submit-contract");
    let record = sb.dir("t82-record");
    let dir = sb.dir("t82-toolset");
    write_toolset(&dir, &record);
    let c = start(&sb, &dir, None).await;

    let alpha = screen_uri(&c, "alpha").await;
    let beta = screen_uri(&c, "beta").await;
    let failing = screen_uri(&c, "failing").await;
    let nosubmit = screen_uri(&c, "nosubmit").await;
    assert!(alpha.ends_with("alpha"), "{alpha}");
    let uri_of = |name: &str| format!("{}{name}", alpha.strip_suffix("alpha").unwrap());

    // T-01: 葉が 1 回起動され、stdin は values の 1 行の JSON、引数は submit.args、結果は 3 項目
    assert_eq!(launches(&record), 0);
    let r = submit(&c, json!({ "uri": alpha, "values": values() })).await;
    assert!(!is_error(&r), "T-01: {}", text(&r));
    assert_eq!(
        r.structured_content,
        Some(json!({ "ok": true, "exit_code": 0, "timed_out": false })),
        "T-01"
    );
    let a = records(&record, "recv-a");
    assert_eq!(a.len(), 1, "T-01: 葉の起動が 1 回で無い");
    assert_eq!(launches(&record), 1, "T-01: 他の葉が起動された");
    let stdin = a[0]["stdin"].as_str().unwrap();
    assert!(
        stdin.ends_with('\n'),
        "T-01: stdin の末尾が改行で無い: {stdin:?}"
    );
    assert_eq!(
        stdin.matches('\n').count(),
        1,
        "T-01: stdin が 1 行で無い: {stdin:?}"
    );
    assert_eq!(
        serde_json::from_str::<Value>(stdin).unwrap(),
        values(),
        "T-01"
    );
    let argv: Vec<&str> = a[0]["argv"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(
        argv.ends_with(&["--mode", "store"]),
        "T-01: 引数が submit.args で無い: {argv:?}"
    );
    // T-09（T-01 の場合）
    assert_no_leak("T-09/T-01", &r);

    // T-10: 葉の argv と env に values の値が無い
    let argv_env = format!("{}{}", a[0]["argv"], a[0]["env"]);
    for needle in [VALUE_ACCOUNT, VALUE_TOKEN] {
        assert!(
            !argv_env.contains(needle),
            "T-10: argv か env に {needle} がある"
        );
    }

    // T-11: 一方の画面の URI で送ると、その command の submit.command の葉だけが起動される
    let r = submit(&c, json!({ "uri": beta, "values": { "key": VALUE_KEY } })).await;
    assert!(!is_error(&r), "T-11: {}", text(&r));
    assert_eq!(records(&record, "recv-b").len(), 1, "T-11");
    assert_eq!(
        records(&record, "recv-a").len(),
        1,
        "T-11: 別の command の葉が起動された"
    );
    assert_eq!(launches(&record), 2, "T-11");
    assert_no_leak("T-09/T-11", &r);

    // T-07: 葉が 0 以外（7）で終わる
    let r = submit(&c, json!({ "uri": failing, "values": values() })).await;
    assert!(is_error(&r), "T-07: {}", text(&r));
    assert_eq!(
        r.structured_content,
        Some(json!({ "ok": false, "exit_code": 7, "timed_out": false })),
        "T-07"
    );
    assert_eq!(records(&record, "recv-fail").len(), 1, "T-07");
    // T-09（T-07 の場合）
    assert_no_leak("T-09/T-07", &r);

    // T-02: A に無い欄を足す
    assert_rejected(
        &c,
        &record,
        "T-02",
        json!({ "uri": alpha, "values": { "account": VALUE_ACCOUNT, "token": VALUE_TOKEN, "extra": "x" } }),
    )
    .await;

    // T-03: 必須の欄を除く。または空の文字列にする
    assert_rejected(
        &c,
        &record,
        "T-03（除く）",
        json!({ "uri": alpha, "values": { "account": VALUE_ACCOUNT } }),
    )
    .await;
    assert_rejected(
        &c,
        &record,
        "T-03（空）",
        json!({ "uri": alpha, "values": { "account": VALUE_ACCOUNT, "token": "" } }),
    )
    .await;

    // T-04: 値の 1 つを string で無い物にする
    for (what, bad) in [
        ("number", json!(1)),
        ("boolean", json!(true)),
        ("null", Value::Null),
        ("object", json!({ "v": VALUE_TOKEN })),
    ] {
        assert_rejected(
            &c,
            &record,
            &format!("T-04（{what}）"),
            json!({ "uri": alpha, "values": { "account": VALUE_ACCOUNT, "token": bad } }),
        )
        .await;
    }

    // T-05: uri・values 以外の key。uri が string で無い。values が object で無い
    assert_rejected(
        &c,
        &record,
        "T-05（他の key）",
        json!({ "uri": alpha, "values": values(), "command": "recv-a" }),
    )
    .await;
    assert_rejected(
        &c,
        &record,
        "T-05（uri が string で無い）",
        json!({ "uri": 1, "values": values() }),
    )
    .await;
    for (what, bad) in [
        ("string", json!("x")),
        ("array", json!([VALUE_ACCOUNT, VALUE_TOKEN])),
        ("null", Value::Null),
    ] {
        assert_rejected(
            &c,
            &record,
            &format!("T-05（values が {what}）"),
            json!({ "uri": alpha, "values": bad }),
        )
        .await;
    }

    // T-06: 画面の URI で無い。宣言の無い command を指す。submit の無い宣言を指す
    for (what, uri) in [
        (
            "画面の URI で無い（固定 URI）",
            "ui://superbash/register".to_string(),
        ),
        (
            "画面の URI で無い（別の scheme）",
            "https://example.invalid/register?command=alpha".to_string(),
        ),
        ("宣言の無い command", uri_of("plain")),
        ("存在しない command", uri_of("no-such-command")),
        ("submit の無い宣言", nosubmit.clone()),
    ] {
        assert_rejected(
            &c,
            &record,
            &format!("T-06（{what}）"),
            json!({ "uri": uri, "values": values() }),
        )
        .await;
    }

    assert_eq!(
        launches(&record),
        3,
        "葉の起動は T-01・T-11・T-07 の 3 回だけ"
    );
    c.cancel().await.unwrap();
}

/// T-08: 葉が待ち時間の内に終わらない。待ち時間は本体の既定（今は 10 分）で、test から縮める手段が無いため、
/// 既定では走らせない（`cargo test --test register_submit -- --ignored`）。待ち時間の値は条件にしない。
#[tokio::test]
#[ignore = "本体の既定の待ち時間（今は 10 分）だけ掛かる"]
async fn register_submit_timeout_t08() {
    let sb = Sandbox::new("t82-submit-timeout");
    let record = sb.dir("t82-record");
    let dir = sb.dir("t82-toolset");
    write_toolset(&dir, &record);
    let c = start(&sb, &dir, None).await;
    let slow = screen_uri(&c, "slow").await;

    let r = tokio::time::timeout(
        Duration::from_secs(18 * 60),
        submit(&c, json!({ "uri": slow, "values": values() })),
    )
    .await
    .expect("T-08: 18 分待っても結果が返らない");
    assert!(is_error(&r), "T-08: {}", text(&r));
    assert_eq!(
        r.structured_content,
        Some(json!({ "ok": false, "exit_code": null, "timed_out": true })),
        "T-08"
    );
    assert_eq!(
        records(&record, "recv-slow").len(),
        1,
        "T-08: 葉の起動が 1 回で無い"
    );
    // T-09（T-08 の場合）
    assert_no_leak("T-09/T-08", &r);
    c.cancel().await.unwrap();
}

/// T-08（短い待ち時間の補助）: `register_submit` の入口は待ち時間を既定に固定していて、MCP からは縮められない。
/// ここでは入口が使うのと同じ部品（`plan_submit` → `Runner::run_scoped_stdin` → `submit_result`）を、
/// 待ち時間だけ短くして直に呼び、時間切れの結果の形を確かめる。入口そのもの（server の `submit`）は通らない。
/// 入口を通す確認は、上の `register_submit_timeout_t08`（既定の待ち時間）で行う。
#[tokio::test]
async fn submit_route_timeout_short_t08() {
    use superbash::mcp::apps;
    use superbash::mcp::exec::{ProjectScope, Runner};

    let sb = Sandbox::new("t82-submit-timeout-short");
    let record = sb.dir("t82-record");
    let dir = sb.dir("t82-toolset");
    write_toolset(&dir, &record);
    let p = prepared_fixture(&sb, &dir);

    let Value::Object(args) = json!({ "uri": apps::screen_uri("slow"), "values": values() }) else {
        unreachable!()
    };
    let plan = apps::plan_submit(&p.commands(), &args).expect("T-08: 実行計画を作れない");
    assert_eq!(plan.command, "recv-slow", "T-08");

    let runner = Runner::new(std::sync::Arc::new(p), sb.dir("runs"));
    let o = runner
        .run_scoped_stdin(
            &plan.command,
            &plan.args_json,
            Duration::from_secs(8),
            &ProjectScope::Missing,
            Some(&plan.stdin),
        )
        .await
        .expect("T-08: 葉を起動できない");
    assert!(
        o.timed_out,
        "T-08: 時間切れに成らない: exit_code={:?}",
        o.exit_code
    );
    assert_eq!(o.exit_code, None, "T-08");

    // server の submit と同じ規則で結果を作る
    let ok = !o.timed_out && o.exit_code == Some(0);
    let r = apps::submit_result(ok, json!(o.exit_code), o.timed_out);
    assert!(is_error(&r), "T-08: {}", text(&r));
    assert_eq!(
        r.structured_content,
        Some(json!({ "ok": false, "exit_code": null, "timed_out": true })),
        "T-08"
    );
    assert_eq!(
        records(&record, "recv-slow").len(),
        1,
        "T-08: 葉の起動が 1 回で無い"
    );
    // T-09（T-08 の場合）
    assert_no_leak("T-09/T-08", &r);
}

fn find_command<'a>(commands: &'a Value, name: &str) -> Option<&'a Value> {
    for c in commands.as_array()? {
        if c["name"] == name {
            return Some(c);
        }
        if let Some(found) = find_command(&c["subcommands"], name) {
            return Some(found);
        }
    }
    None
}

/// 欄を、省略時の値（type は text、required は偽）を埋めた形にそろえる。
/// 生成の経路は定義を型（`ToolConfig`）から書き直すので、省略の有無では無く、欄の意味で比べる。
fn normalized_fields(config: &Value, command: &str) -> Vec<Value> {
    let c = find_command(&config["commands"], command)
        .unwrap_or_else(|| panic!("{command} が定義に無い: {}", config["commands"]));
    c["register"]["screen"]["fields"]
        .as_array()
        .unwrap_or_else(|| panic!("{command} に register.screen.fields が無い: {c}"))
        .iter()
        .map(|f| {
            json!({
                "name": f["name"],
                "label": f["label"],
                "type": f.get("type").filter(|v| !v.is_null()).cloned().unwrap_or(json!("text")),
                "required": f.get("required").filter(|v| !v.is_null()).cloned().unwrap_or(json!(false)),
                "description": f.get("description").cloned().unwrap_or(Value::Null)
            })
        })
        .collect()
}

/// commands の `findManifest` と同じ規則: dir から上へたどり、最初の `.manifest/toolconfig.json` を返す。
fn walk_up_to_manifest(start: &Path) -> Option<PathBuf> {
    let mut dir = start.to_path_buf();
    loop {
        let candidate = dir.join(".manifest/toolconfig.json");
        if candidate.is_file() {
            return Some(candidate);
        }
        if !dir.pop() {
            return None;
        }
    }
}

/// T-14: 本体が生成した package に、元と同じ register.screen.fields があり、
/// 生成物の tools/<主体>/dist/ から上へたどると、その file に届く。
#[test]
fn generated_package_keeps_register_fields_t14() {
    let sb = Sandbox::new("t82-submit-generated");
    let dir = sb.dir("t82-toolset");
    let source = write_toolset(&dir, &sb.dir("t82-record"));
    let p = prepared_fixture(&sb, &dir);

    let generated_path = p.package_root.join(".manifest/toolconfig.json");
    let generated: Value =
        serde_json::from_str(&fs::read_to_string(&generated_path).unwrap()).unwrap();
    for command in ["dist-reg", "alpha"] {
        let want = normalized_fields(&source, command);
        assert!(!want.is_empty());
        assert_eq!(
            normalized_fields(&generated, command),
            want,
            "T-14: {command}"
        );
    }

    // node の __dirname は実体の path なので、実体の path から上へたどる
    let dist = p.package_root.join("tools/dist-cli/dist");
    assert!(dist.is_dir(), "T-14: {} が無い", dist.display());
    let found = walk_up_to_manifest(&dist.canonicalize().unwrap())
        .expect("T-14: dist から上へたどっても toolconfig に届かない");
    assert_eq!(
        found.canonicalize().unwrap(),
        generated_path.canonicalize().unwrap(),
        "T-14: 届いた file が生成物の toolconfig で無い"
    );
}
