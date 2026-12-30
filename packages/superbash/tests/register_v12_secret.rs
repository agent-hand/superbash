//! 登録（固定仕様 v12）の独立試験: 秘密（password・token・context の印・stderr の印）が外へ出ない事（Issue #82）。
//! 仕様 `.scratch/spec-v12-credential-interface.md` 8.3 の T-28（T-05 の分）・T-29・T-53〜T-56 に対応する。
//! 実際の superbash（HTTP）と MCP client で確かめる。toolset・登録コマンド・値は全て合成である。
//! 登録コマンドは、起動 1 回ごとに、受けた op・key の一覧・env の名前・`pw` が合成の password と一致したか
//! だけを記録の dir に 1 行で書く。値そのものは記録しない。起動の回数はその行数で見る。
//! callback の state 照合・poll・保管と通常実行の受渡し・画面の表示は、別の試験 file が扱う。

mod common;

use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use common::{Sandbox, Server, is_error, start_server_stderr_to, text};
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};

type Conn = RunningService<RoleClient, ()>;

/// 合成の password。登録コマンドの script は、この値を部品から組み立てる（file の中にこの文字列を置かない）。
const SYNTH_PW: &str = "SYNTH-PW-secret-5c1e77";
const SYNTH_TOKEN: &str = "SYNTH-TOK-secret-0be4d1";
const SYNTH_CTX: &str = "SYNTH-CTX-secret-b7d2f0";
const SYNTH_ERR: &str = "SYNTH-ERR-secret-93aa16";
const SYNTH_REASON: &str = "SYNTH-REASON-secret-6e02";
const SYNTH_TARGET: &str = "t1";

/// 合成の登録コマンド（8.2 の `probe-direct`・`probe-pw`・`probe-input`）。設定 file の `mode` で応答を切り替える。
/// stdin が閉じられない起動でも止まらないよう、3 秒で記録して終わる。
const LEAF_JS: &str = r#"#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const RECORD = __RECORD_DIR__;
const CONFIG = __CONFIG_FILE__;
const PW = ['SYNTH', 'PW', 'secret', '5c1e77'].join('-');
const TOKEN = 'SYNTH-TOK-secret-0be4d1';
const argv = process.argv.slice(2);
const sub = argv[0] || 'none';
let mode = 'default';
try {
  mode = JSON.parse(fs.readFileSync(CONFIG, 'utf8')).mode || 'default';
} catch (e) {
  mode = 'default';
}
const keys = (o) => (o && typeof o === 'object' ? Object.keys(o) : []);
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
  const ev = isObj && req.event && typeof req.event === 'object' ? req.event : null;
  const values = ev && ev.values && typeof ev.values === 'object' ? ev.values : null;
  const ctx = isObj && req.context && typeof req.context === 'object' ? req.context : null;
  const input = isObj && req.input && typeof req.input === 'object' ? req.input : null;
  const isRequest =
    isObj &&
    ((req.op === 'begin' && !!ctx && ('registrationId' in ctx || 'state' in ctx)) ||
      (req.op === 'resume' && !!ev));
  const outside = argv.join('\n') + '\n' + Object.values(process.env).join('\n');
  const line = JSON.stringify({
    sub,
    mode,
    argc: argv.length,
    envNames: Object.keys(process.env),
    op: isObj && typeof req.op === 'string' ? req.op : null,
    inputKeys: keys(input),
    contextKeys: keys(ctx),
    eventType: ev && typeof ev.type === 'string' ? ev.type : null,
    valuesKeys: keys(values),
    pwMatch: values ? values.pw === PW : null,
    pwOutsideStdin: outside.includes(PW),
    isRequest,
  });
  fs.appendFileSync(path.join(RECORD, sub + '.jsonl'), line + '\n');
  if (!isObj) process.exit(0);
  const out = (o) => process.stdout.write(JSON.stringify(o) + '\n');
  if (mode === 'stderr') process.stderr.write('SYNTH-ERR-secret-93aa16\n');
  const target = (input && input.target) || (ctx && ctx.target) || 't1';
  const mark = { mark: 'SYNTH-CTX-secret-b7d2f0', target };
  const failed = { kind: 'failed', reason: 'SYNTH-REASON-secret-6e02' };
  if (sub === 'probe-direct-reg' && req.op === 'begin') {
    out({ kind: 'completed', target, credentials: { secret: TOKEN } });
  } else if (sub === 'probe-pw-reg' && req.op === 'begin') {
    out({
      kind: 'input',
      screen: {
        title: 'synthetic password step',
        fields: [{ name: 'pw', label: 'password', type: 'password', required: true }],
      },
      context: mark,
    });
  } else if (sub === 'probe-pw-reg' && req.op === 'resume') {
    if (mode === 'failed') out(failed);
    else if (mode === 'pending') out({ kind: 'pending', retryAfterMs: 1000, context: mark });
    else if (mode === 'creds-pw') out({ kind: 'completed', target, credentials: { secret: values ? values.pw : null } });
    else if (mode === 'creds-target') out({ kind: 'completed', target, credentials: { secret: target } });
    else out({ kind: 'completed', target, credentials: { secret: TOKEN } });
  } else if (sub === 'probe-input-reg' && req.op === 'begin') {
    out({
      kind: 'input',
      screen: {
        title: 'synthetic permission step',
        fields: [
          {
            name: 'perm',
            label: 'permission',
            type: 'select',
            required: true,
            options: [
              { value: 'p1', label: 'p1' },
              { value: 'p9', label: 'p9' },
            ],
          },
        ],
      },
      context: mark,
    });
  } else {
    out(failed);
  }
  process.exit(0);
};
process.stdin.setEncoding('utf8');
process.stdin.on('data', (d) => {
  buf += d;
});
process.stdin.on('end', finish);
setTimeout(finish, 3000);
"#;

/// 合成の toolset を `dir` に書く。
fn write_toolset(dir: &Path, record: &Path, config_file: &Path) {
    let reg = |name: &str, cred: &str| {
        json!({
            "name": name,
            "description": format!("登録を宣言する合成の command（{name}）。"),
            "tool": "reg-cli",
            "spec": { "subcommand": name, "usage": format!("reg-cli {name}") },
            "register": {
                "available": true,
                "credentialRef": cred,
                "screen": {
                    "title": format!("{name} の登録"),
                    "fields": [{ "name": "target", "label": "対象", "required": true }]
                },
                "submit": { "command": format!("{name}-reg") }
            }
        })
    };
    let leaf = |name: &str| {
        json!({
            "name": name,
            "description": format!("合成の登録コマンド（{name}）。"),
            "tool": "reg-cli",
            "spec": { "subcommand": name, "usage": format!("reg-cli {name}"), "in": { "options": {} } }
        })
    };
    let config = json!({
        "name": "register-v12-secret-tools",
        "description": "登録（v12）の秘密の否定の独立試験用の合成の toolset",
        "owner": { "name": "example" },
        "tools": { "reg-cli": { "entry": "main.js" } },
        "commands": [
            reg("probe-direct", "probe"),
            reg("probe-pw", "probe-w"),
            reg("probe-input", "probe-i"),
            leaf("probe-direct-reg"),
            leaf("probe-pw-reg"),
            leaf("probe-input-reg")
        ]
    });
    fs::create_dir_all(dir.join(".manifest")).unwrap();
    fs::write(
        dir.join(".manifest/toolconfig.json"),
        serde_json::to_string_pretty(&config).unwrap(),
    )
    .unwrap();
    let package = json!({
        "name": "register-v12-secret-tools",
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
    let config_lit = serde_json::to_string(config_file.to_str().unwrap()).unwrap();
    fs::write(
        &main,
        LEAF_JS
            .replace("__RECORD_DIR__", &record_lit)
            .replace("__CONFIG_FILE__", &config_lit),
    )
    .unwrap();
    fs::set_permissions(&main, fs::Permissions::from_mode(0o755)).unwrap();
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

fn last_record(record: &Path, sub: &str, what: &str) -> Value {
    records(record, sub)
        .pop()
        .unwrap_or_else(|| panic!("{what}: {sub} の記録が無い"))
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

fn sc(r: &CallToolResult) -> Value {
    r.structured_content.clone().unwrap_or(Value::Null)
}

fn status(r: &CallToolResult) -> String {
    sc(r)["status"].as_str().unwrap_or("").to_string()
}

/// 本体の stderr を受ける file の名前（sandbox の根の下）。
const SERVER_STDERR: &str = "v12-server-stderr.log";

/// server の log。仕様 463・586・587・611・612 行は log を検査の対象にするが、読む口を決めていない。
/// この試験 file が起動した本体の stderr を file に受け、それを読む（本体に口は足さない）。
/// 見えるのは stderr に出た物だけで、本体が他の場所へ書く log は見えない。
fn server_log(env: &Env) -> Option<String> {
    fs::read_to_string(env.sb.root.join(SERVER_STDERR)).ok()
}

/// 捕捉が効いている事の確認: listen 中の port から本体の pid を引き、その fd 2（stderr）が捕捉 file を指す。
/// 本体が stderr に何も書かない時、file は空になる。空である事だけでは捕捉が効いているか分からない為に見る。
fn stderr_is_captured(env: &Env) -> bool {
    let port = env.server.addr.port();
    let Ok(out) = std::process::Command::new("lsof")
        .args(["-nP", &format!("-iTCP:{port}"), "-sTCP:LISTEN", "-Fp"])
        .output()
    else {
        return false;
    };
    let mut pids: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.strip_prefix('p').map(str::to_string))
        .collect();
    pids.sort();
    pids.dedup();
    if pids.len() != 1 {
        return false;
    }
    let Ok(out) = std::process::Command::new("lsof")
        .args(["-p", &pids[0], "-a", "-d", "2", "-Fn"])
        .output()
    else {
        return false;
    };
    let Ok(want) = fs::canonicalize(env.sb.root.join(SERVER_STDERR)) else {
        return false;
    };
    let names: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.strip_prefix('n').map(str::to_string))
        .collect();
    eprintln!("stderr_is_captured: pid={} fd2={names:?}", pids[0]);
    names.iter().any(|n| Path::new(n) == want)
}

/// 未確定: 登録処理の記録の「試験用の検査口」（仕様 613 行）。口が決まるまで None を返す。
fn registration_record_dump(_server: &Server, _registration_id: &str) -> Option<String> {
    None
}

/// 未確定: 登録処理の期限を過ぎさせる方法（仕様 613 行）。期限の長さを縮める入口が決まるまで false を返す。
fn force_expire(_server: &Server, _registration_id: &str) -> bool {
    false
}

/// 結果のどこにも、目印の文字列が無い。
fn assert_absent(what: &str, r: &CallToolResult, needles: &[&str]) {
    let all = serde_json::to_string(r).unwrap();
    for n in needles {
        assert!(!all.contains(n), "{what}: 結果に {n} がある: {all}");
    }
}

/// `root` の下の file のうち、`needle` を含む物（symlink は辿らない）。
/// 未確定: 保存したレコードの読み方（仕様 611 行）。保存の場所を仕様から特定していないので、
/// 試験の sandbox の下の全ての file を調べる（保存の根が sandbox の外なら、この検査は届かない）。
fn files_containing(root: &Path, needle: &str) -> Vec<PathBuf> {
    let mut hits = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            let p = e.path();
            let Ok(meta) = fs::symlink_metadata(&p) else {
                continue;
            };
            if meta.is_dir() {
                stack.push(p);
            } else if meta.is_file() {
                if let Ok(bytes) = fs::read(&p) {
                    if bytes.windows(needle.len()).any(|w| w == needle.as_bytes()) {
                        hits.push(p);
                    }
                }
            }
        }
    }
    hits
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

/// 道具の呼出し。プロトコルの error は文字列で返す。
async fn try_call(c: &Conn, name: &'static str, args: Value) -> Result<CallToolResult, String> {
    let Value::Object(m) = args else { panic!() };
    c.call_tool(CallToolRequestParams::new(name).with_arguments(m))
        .await
        .map_err(|e| e.to_string())
}

async fn call_named(c: &Conn, name: &'static str, args: Value) -> CallToolResult {
    try_call(c, name, args).await.expect("tools/call")
}

async fn submit(c: &Conn, args: Value) -> CallToolResult {
    call_named(c, "register_submit", args).await
}

/// `register_tool` が返す画面の URI。
async fn screen_uri(c: &Conn, command: &str) -> String {
    let r = call_named(c, "register_tool", json!({ "command": command })).await;
    assert!(!is_error(&r), "register_tool {command}: {}", text(&r));
    sc(&r)["uri"]
        .as_str()
        .unwrap_or_else(|| panic!("register_tool {command}: uri が無い: {}", sc(&r)))
        .to_string()
}

/// 断られる呼出し: isError=true、`structuredContent.code` が `code`、登録コマンドは起きない、目印が無い。
async fn assert_refused(
    c: &Conn,
    record: &Path,
    what: &str,
    args: Value,
    code: &str,
    absent: &[&str],
) -> CallToolResult {
    let before = launches(record);
    let r = submit(c, args).await;
    assert!(is_error(&r), "{what}: 誤りに成らない: {}", sc(&r));
    assert_eq!(sc(&r)["code"], code, "{what}: code が違う: {}", sc(&r));
    assert_eq!(launches(record), before, "{what}: 登録コマンドが起きた");
    assert_absent(what, &r, absent);
    r
}

/// 終端の後の呼出し: 結果の形は問わない（プロトコルの error でもよい）。登録コマンドは起きず、目印が無い。
async fn assert_no_launch(
    c: &Conn,
    record: &Path,
    what: &str,
    name: &'static str,
    args: Value,
    absent: &[&str],
) {
    let before = launches(record);
    match try_call(c, name, args).await {
        Ok(r) => assert_absent(what, &r, absent),
        Err(e) => {
            for n in absent {
                assert!(!e.contains(n), "{what}: error に {n} がある: {e}");
            }
        }
    }
    assert_eq!(launches(record), before, "{what}: 登録コマンドが起きた");
}

/// 8.2 の接続 a1（proj-a）・b1（proj-b）を持つ環境。
struct Env {
    sb: Sandbox,
    record: PathBuf,
    config: PathBuf,
    server: Server,
    a1: Conn,
    b1: Conn,
}

impl Env {
    async fn new(name: &str) -> Env {
        let sb = Sandbox::new(name);
        let record = sb.root.join("v12-record");
        let toolset = sb.root.join("v12-toolset");
        let config = sb.root.join("v12-mode.json");
        fs::create_dir_all(&record).unwrap();
        fs::create_dir_all(&toolset).unwrap();
        write_toolset(&toolset, &record, &config);
        let server = start_server_stderr_to(&sb, &toolset, &sb.root.join(SERVER_STDERR)).await;
        let a1 = connect(&server, "proj-a").await;
        let b1 = connect(&server, "proj-b").await;
        Env {
            sb,
            record,
            config,
            server,
            a1,
            b1,
        }
    }

    /// 登録コマンドの設定を切り替える。
    fn set_mode(&self, mode: &str) {
        fs::write(&self.config, json!({ "mode": mode }).to_string()).unwrap();
    }

    async fn close(self) {
        let _ = self.a1.cancel().await;
        let _ = self.b1.cancel().await;
        self.server.stop().await;
    }
}

/// T-05 の手順: a1 で `probe-direct` を登録する。
async fn register_direct(env: &Env, what: &str) -> CallToolResult {
    let uri = screen_uri(&env.a1, "probe-direct").await;
    let before = launches(&env.record);
    let r = submit(
        &env.a1,
        json!({ "uri": uri, "values": { "target": SYNTH_TARGET } }),
    )
    .await;
    assert_eq!(
        launches(&env.record),
        before + 1,
        "{what}: 登録コマンドの起動が 1 回で無い: {}",
        sc(&r)
    );
    assert_eq!(status(&r), "completed", "{what}（T-05 の手順）: {}", sc(&r));
    r
}

/// T-53 の 1 回目: a1 で `command` に `register_submit`（target=t1）。結果は入力待ち。登録 ID・stepId・結果を返す。
async fn begin_step(env: &Env, command: &str, what: &str) -> (String, String, CallToolResult) {
    let uri = screen_uri(&env.a1, command).await;
    let before = launches(&env.record);
    let r = submit(
        &env.a1,
        json!({ "uri": uri, "values": { "target": SYNTH_TARGET } }),
    )
    .await;
    assert_eq!(
        launches(&env.record),
        before + 1,
        "{what}: 開始で登録コマンドが 1 回起きない: {}",
        sc(&r)
    );
    assert_eq!(
        status(&r),
        "input_required",
        "{what}: 1 回目の結果が入力待ちで無い: {}",
        sc(&r)
    );
    let id = sc(&r)["registrationId"]
        .as_str()
        .unwrap_or_else(|| panic!("{what}: registrationId が無い: {}", sc(&r)))
        .to_string();
    let step = sc(&r)["stepId"]
        .as_str()
        .unwrap_or_else(|| panic!("{what}: stepId が無い: {}", sc(&r)))
        .to_string();
    (id, step, r)
}

fn pw_args(id: &str, step: &str) -> Value {
    json!({ "registrationId": id, "stepId": step, "values": { "pw": SYNTH_PW } })
}

/// T-28（T-05 の分）: 道具の結果に、合成の token・context の印が無い。
/// 共通 App へ渡る値は画面の表示の試験 file、log は下の `server_log_has_no_secret_t28_t29_t53_t54` が扱う。
#[tokio::test]
async fn direct_result_has_no_token_t28() {
    let env = Env::new("v12-secret-t28").await;
    let r = register_direct(&env, "T-28").await;
    assert_absent("T-28", &r, &[SYNTH_TOKEN, SYNTH_CTX]);
    env.close().await;
}

/// T-29: 登録コマンドが stderr へ合成の印を書く設定で T-05 を行う。道具の結果に印が無い。
#[tokio::test]
async fn stderr_mark_is_not_exposed_t29() {
    let env = Env::new("v12-secret-t29").await;
    env.set_mode("stderr");
    let r = register_direct(&env, "T-29").await;
    assert_eq!(
        last_record(&env.record, "probe-direct-reg", "T-29")["mode"],
        "stderr",
        "T-29: 設定が効いていない"
    );
    assert_absent("T-29", &r, &[SYNTH_ERR, SYNTH_TOKEN]);
    env.close().await;
}

/// T-53: `probe-pw` の追加入力（password 型）。2 回目で登録コマンドが 1 回起き（resume・input）、pw は合成の password と
/// 一致し、結果は completed。2 回の結果と、保存した物に合成の password が無い。
/// 追加入力の画面が `password` 型の欄を含む事・画面の HTML は、画面の表示の試験 file が扱う。
#[tokio::test]
async fn password_step_completes_without_exposing_password_t53() {
    let env = Env::new("v12-secret-t53").await;
    let (id, step, first) = begin_step(&env, "probe-pw", "T-53").await;
    assert_absent("T-53（1 回目）", &first, &[SYNTH_PW, SYNTH_CTX]);

    let before = launches(&env.record);
    let second = submit(&env.a1, pw_args(&id, &step)).await;
    assert_eq!(
        launches(&env.record),
        before + 1,
        "T-53: 2 回目で登録コマンドが 1 回起きない: {}",
        sc(&second)
    );
    let rec = last_record(&env.record, "probe-pw-reg", "T-53");
    assert_eq!(rec["op"], "resume", "T-53: op が resume で無い: {rec}");
    assert_eq!(
        rec["eventType"], "input",
        "T-53: event.type が input で無い: {rec}"
    );
    assert_eq!(
        rec["pwMatch"], true,
        "T-53: pw の値が合成の password と一致しない: {rec}"
    );
    assert_eq!(
        rec["pwOutsideStdin"], false,
        "T-53: 登録コマンドの argv・env に合成の password がある"
    );
    assert_eq!(status(&second), "completed", "T-53: {}", sc(&second));
    assert_absent(
        "T-53（2 回目）",
        &second,
        &[SYNTH_PW, SYNTH_TOKEN, SYNTH_CTX],
    );
    // `put` の呼出し回数（期待 1 回・T-53）は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。

    let hits = files_containing(&env.sb.root, SYNTH_PW);
    assert!(
        hits.is_empty(),
        "T-53: 保存した物に合成の password がある: {hits:?}"
    );
    env.close().await;
}

/// T-54: password を付けた、断られる呼出し。最初の 5 つでは登録コマンドが起きない。最後の 1 つは T-48 と同じ。
/// どの結果・誤りの文にも合成の password が無い。a1 の登録処理は変わらない。
#[tokio::test]
async fn refused_calls_with_password_do_not_launch_t54() {
    let env = Env::new("v12-secret-t54").await;
    let (id, step, _) = begin_step(&env, "probe-pw", "T-54").await;

    // 1: b1 が a1 の registrationId・stepId で
    assert_refused(
        &env.b1,
        &env.record,
        "T-54（b1 が a1 の登録 ID を使う）",
        pw_args(&id, &step),
        "not_found",
        &[SYNTH_PW, SYNTH_CTX],
    )
    .await;
    // 2: a1 が違う stepId で
    assert_refused(
        &env.a1,
        &env.record,
        "T-54（違う stepId）",
        pw_args(&id, "synth-no-such-step"),
        "invalid_input",
        &[SYNTH_PW, SYNTH_CTX],
    )
    .await;
    // 4: probe-input の stepId（password 型の欄が無い画面）に pw の値を付ける
    let (id_i, step_i, _) = begin_step(&env, "probe-input", "T-54（probe-input）").await;
    assert_refused(
        &env.a1,
        &env.record,
        "T-54（password 型の欄が無い画面に pw）",
        pw_args(&id_i, &step_i),
        "invalid_input",
        &[SYNTH_PW, SYNTH_CTX],
    )
    .await;
    // 5: 初期の register_submit の values に pw を付ける
    let uri = screen_uri(&env.a1, "probe-pw").await;
    assert_refused(
        &env.a1,
        &env.record,
        "T-54（初期の values に pw）",
        json!({ "uri": uri, "values": { "target": SYNTH_TARGET, "pw": SYNTH_PW } }),
        "invalid_input",
        &[SYNTH_PW],
    )
    .await;
    // 6: 通常の実行の入口から、probe-pw の登録コマンドの葉を、引数に pw を入れて呼ぶ（T-48 と同じ）
    let what = "T-54（通常の実行の入口）";
    match try_call(
        &env.a1,
        "superbash-command",
        json!({ "name": "probe-pw-reg", "args": { "pw": SYNTH_PW } }),
    )
    .await
    {
        Ok(r) => assert_absent(what, &r, &[SYNTH_PW, SYNTH_TOKEN, SYNTH_CTX]),
        Err(e) => assert!(
            !e.contains(SYNTH_PW),
            "{what}: error に合成の password がある: {e}"
        ),
    }
    for rec in records(&env.record, "probe-pw-reg") {
        // 開始の 1 回（begin）は正規の登録。それ以外に RegistrationRequest を受けた起動が無い
        assert!(
            rec["op"] == "begin" || rec["isRequest"] != true,
            "{what}: 登録コマンドの stdin に RegistrationRequest が渡った: {rec}"
        );
    }

    // a1 の登録処理は変わらない: 正しい再送が通る
    let before = launches(&env.record);
    let r = submit(&env.a1, pw_args(&id, &step)).await;
    assert_eq!(
        status(&r),
        "completed",
        "T-54: 断った後の a1 の正しい再送が通らない: {}",
        sc(&r)
    );
    assert_eq!(
        launches(&env.record),
        before + 1,
        "T-54: 正しい再送で登録コマンドが 1 回起きない"
    );
    assert_absent("T-54（正しい再送）", &r, &[SYNTH_PW]);

    // 3: T-53 の後、同じ stepId でもう 1 度（使用済みの stepId。仕様 458 行）
    assert_refused(
        &env.a1,
        &env.record,
        "T-54（使用済みの stepId）",
        pw_args(&id, &step),
        "invalid_input",
        &[SYNTH_PW],
    )
    .await;
    env.close().await;
}

/// T-55（取消）: `pending` を返す設定で T-53 の 2 回目まで行い、取り消す。以後、登録コマンドは起きない。
#[tokio::test]
async fn pending_then_cancel_stops_launching_t55() {
    let env = Env::new("v12-secret-t55-cancel").await;
    env.set_mode("pending");
    let (id, step, _) = begin_step(&env, "probe-pw", "T-55（取消）").await;
    let before = launches(&env.record);
    let second = submit(&env.a1, pw_args(&id, &step)).await;
    assert_eq!(
        launches(&env.record),
        before + 1,
        "T-55: 2 回目で登録コマンドが 1 回起きない: {}",
        sc(&second)
    );
    assert_absent("T-55（2 回目）", &second, &[SYNTH_PW, SYNTH_CTX]);

    let c = call_named(&env.a1, "register_cancel", json!({ "registrationId": id })).await;
    // 取消の結果の形は確定（仕様 466 行）
    assert_eq!(
        sc(&c),
        json!({ "registrationId": id, "status": "cancelled" }),
        "T-55: 取消の結果が違う"
    );
    assert_absent("T-55（取消）", &c, &[SYNTH_PW, SYNTH_CTX]);

    assert_no_launch(
        &env.a1,
        &env.record,
        "T-55（取消の後の register_submit）",
        "register_submit",
        pw_args(&id, &step),
        &[SYNTH_PW, SYNTH_CTX],
    )
    .await;
    assert_no_launch(
        &env.a1,
        &env.record,
        "T-55（取消の後の register_status）",
        "register_status",
        json!({ "registrationId": id }),
        &[SYNTH_PW, SYNTH_CTX],
    )
    .await;
    // `put` の呼出し回数（期待 0 回・T-55（取消））は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    env.close().await;
}

/// T-55（失敗）: `failed` を返す設定で T-53 を行う。結果は failed。以後、登録コマンドは起きない。
#[tokio::test]
async fn failed_password_step_stops_launching_t55() {
    let env = Env::new("v12-secret-t55-failed").await;
    env.set_mode("failed");
    let (id, step, _) = begin_step(&env, "probe-pw", "T-55（失敗）").await;
    let before = launches(&env.record);
    let second = submit(&env.a1, pw_args(&id, &step)).await;
    assert_eq!(
        launches(&env.record),
        before + 1,
        "T-55: 2 回目で登録コマンドが 1 回起きない: {}",
        sc(&second)
    );
    assert_eq!(status(&second), "failed", "T-55（失敗）: {}", sc(&second));
    assert!(
        sc(&second)["code"].is_string(),
        "T-55（失敗）: 結果に code が無い: {}",
        sc(&second)
    );
    assert_absent(
        "T-55（失敗）",
        &second,
        &[SYNTH_PW, SYNTH_CTX, SYNTH_REASON],
    );

    assert_no_launch(
        &env.a1,
        &env.record,
        "T-55（失敗の後の register_submit）",
        "register_submit",
        pw_args(&id, &step),
        &[SYNTH_PW, SYNTH_CTX],
    )
    .await;
    assert_no_launch(
        &env.a1,
        &env.record,
        "T-55（失敗の後の register_status）",
        "register_status",
        json!({ "registrationId": id }),
        &[SYNTH_PW, SYNTH_CTX],
    )
    .await;
    // `put` の呼出し回数（期待 0 回・T-55（失敗））は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    env.close().await;
}

/// T-55（credentials に pw）: `credentials` に `pw` の値を入れて返す設定で T-53 を行う。結果は failed で、put は呼ばれない。
#[tokio::test]
async fn credentials_equal_to_password_are_rejected_t55() {
    let env = Env::new("v12-secret-t55-creds").await;
    env.set_mode("creds-pw");
    let (id, step, _) = begin_step(&env, "probe-pw", "T-55（credentials に pw）").await;
    let second = submit(&env.a1, pw_args(&id, &step)).await;
    assert_eq!(
        status(&second),
        "failed",
        "T-55（credentials に pw）: {}",
        sc(&second)
    );
    assert_absent("T-55（credentials に pw）", &second, &[SYNTH_PW, SYNTH_CTX]);
    // `put` の呼出し回数（期待 0 回・T-55（credentials に pw））は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    let hits = files_containing(&env.sb.root, SYNTH_PW);
    assert!(
        hits.is_empty(),
        "T-55（credentials に pw）: 保存した物に合成の password がある: {hits:?}"
    );
    env.close().await;
}

/// T-55（期限・記録の検査）: 期限・取消・失敗の後、登録処理の記録に合成の password が無い（試験用の検査口で確かめる）。
#[tokio::test]
async fn registration_record_drops_password_t55() {
    let env = Env::new("v12-secret-t55-record").await;
    env.set_mode("pending");
    let (id, step, _) = begin_step(&env, "probe-pw", "T-55（期限）").await;
    let _ = submit(&env.a1, pw_args(&id, &step)).await;
    assert!(
        force_expire(&env.server, &id),
        "T-55: 期限を過ぎさせる方法が無い"
    );
    let dump = registration_record_dump(&env.server, &id).expect("T-55: 試験用の検査口が無い");
    assert!(
        !dump.contains(SYNTH_PW),
        "T-55: 期限の後、登録処理の記録に合成の password がある"
    );
    assert_no_launch(
        &env.a1,
        &env.record,
        "T-55（期限の後の register_submit）",
        "register_submit",
        pw_args(&id, &step),
        &[SYNTH_PW],
    )
    .await;
    assert_no_launch(
        &env.a1,
        &env.record,
        "T-55（期限の後の register_status）",
        "register_status",
        json!({ "registrationId": id }),
        &[SYNTH_PW],
    )
    .await;
    env.close().await;
}

/// T-56: `credentials` に `target` の欄の入力の値（t1）と同じ値を入れて返す設定で T-53 を行う。結果は completed。
#[tokio::test]
async fn credentials_equal_to_plain_input_are_accepted_t56() {
    let env = Env::new("v12-secret-t56").await;
    env.set_mode("creds-target");
    let (id, step, _) = begin_step(&env, "probe-pw", "T-56").await;
    let second = submit(&env.a1, pw_args(&id, &step)).await;
    assert_eq!(status(&second), "completed", "T-56: {}", sc(&second));
    assert_absent("T-56", &second, &[SYNTH_PW]);
    // `put` の呼出し回数（期待 1 回・T-56）は crate 内試験（src/mcp/register_v12_internal_tests.rs）が確かめる。
    env.close().await;
}

/// T-28・T-29・T-53・T-54 の log の分: server の log に、合成の token・context の印・stderr の印・password が無い。
#[tokio::test]
async fn server_log_has_no_secret_t28_t29_t53_t54() {
    let env = Env::new("v12-secret-log").await;
    env.set_mode("stderr");
    let _ = register_direct(&env, "T-28・T-29（log）").await;
    env.set_mode("default");
    let (id, step, _) = begin_step(&env, "probe-pw", "T-53（log）").await;
    let _ = submit(&env.b1, pw_args(&id, &step)).await;
    let _ = submit(&env.a1, pw_args(&id, &step)).await;
    assert!(
        stderr_is_captured(&env),
        "log: 本体の stderr が捕捉 file を指していない（観測が効いていない）"
    );
    let log = server_log(&env).expect("server の stderr の file を読めない");
    for n in [SYNTH_TOKEN, SYNTH_CTX, SYNTH_ERR, SYNTH_PW] {
        assert!(
            !log.contains(n),
            "T-28・T-29・T-53・T-54: log に {n} がある"
        );
    }
    env.close().await;
}
