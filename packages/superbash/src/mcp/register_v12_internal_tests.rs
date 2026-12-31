//! 登録（v12）の crate 内試験（#82）。外の試験（tests/register_v12_*.rs）からは観測できない点だけを確かめる:
//! `put` の呼出し回数、`callbackUrl` を渡さない開始（T-26）、試験用の clock による期限切れ。
//! 合成の toolset は使い捨ての dir に作り、server は process を起こさず `SuperbashServer` を直接呼ぶ。

use super::*;
use crate::consumer::ToolsetSource;
use crate::credential::CredentialManager;
use crate::mcp::registration::Status;
use crate::npm::Npm;
use crate::prepare::{SourceDir, prepare_sources};
use serde_json::{Map, Value, json};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

const SYNTH_TOKEN: &str = "SYNTH-TOK-internal-3a7c10";
const SYNTH_PW: &str = "SYNTH-PW-internal-e41b92";
const SYNTH_REASON: &str = "SYNTH-REASON-internal-88d0";
const PROJECT: &str = "p1";

/// 合成の登録コマンド。起動 1 回を 1 行で記録する。
const LEAF_JS: &str = r#"#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const RECORD = __RECORD_DIR__;
const TOKEN = 'SYNTH-TOK-internal-3a7c10';
const PW = ['SYNTH', 'PW', 'internal', 'e41b92'].join('-');
const LIMIT = __STDOUT_LIMIT__;
let mode = 'default';
try {
  mode = fs.readFileSync(path.join(RECORD, 'mode.txt'), 'utf8').trim() || 'default';
} catch (e) {
  mode = 'default';
}
const argv = process.argv.slice(2);
const sub = argv[0] || 'none';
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
  const input = obj('input');
  const start = obj('start');
  const ctx = obj('context');
  const ev = obj('event');
  const evValues = ev && ev.values && typeof ev.values === 'object' ? ev.values : null;
  const outside = argv.concat(Object.values(process.env)).join(' ');
  const line = JSON.stringify({
    sub,
    op: isObj && typeof req.op === 'string' ? req.op : null,
    hasCallbackUrl: (!!ctx && 'callbackUrl' in ctx) || (!!start && 'callbackUrl' in start),
    eventType: ev && typeof ev.type === 'string' ? ev.type : null,
    pwMatch: evValues ? evValues.pw === PW : null,
    pwOutsideStdin: outside.includes(PW),
  });
  fs.appendFileSync(path.join(RECORD, sub + '.jsonl'), line + '\n');
  const out = (o) => process.stdout.write(JSON.stringify(o) + '\n');
  const op = isObj ? req.op : null;
  const target = (input && input.target) || (ctx && ctx.target) || 't1';
  const mark = { mark: 'SYNTH-CTX-internal', target };
  const failed = { kind: 'failed', reason: 'SYNTH-REASON-internal-88d0' };
  const values = ev && ev.values && typeof ev.values === 'object' ? ev.values : null;
  const ok = { kind: 'completed', target, credentials: { secret: TOKEN } };
  if (sub === 'probe-direct-reg' && op === 'begin') out(ok);
  else if (sub === 'probe-cb-reg' && op === 'begin')
    out({ kind: 'interaction', url: 'http://127.0.0.1:9/synth/authorize', wait: { type: 'callback' }, context: mark });
  else if (sub === 'probe-pw-reg' && op === 'begin')
    out({
      kind: 'input',
      screen: { title: 'synthetic password step', fields: [{ name: 'pw', label: 'password', type: 'password', required: true }] },
      context: mark,
    });
  else if (sub === 'probe-pw-reg' && op === 'resume') {
    if (mode === 'failed') out(failed);
    else if (mode === 'pending') out({ kind: 'pending', retryAfterMs: 1000, context: mark });
    else if (mode === 'creds-pw') out({ kind: 'completed', target, credentials: { secret: values ? values.pw : null } });
    else if (mode === 'creds-target') out({ kind: 'completed', target, credentials: { secret: target } });
    else out(ok);
  } else if (sub === 'probe-input-reg' && op === 'begin')
    out({
      kind: 'input',
      screen: { title: 'synthetic input step', fields: [{ name: 'perm', label: 'perm', type: 'text', required: true }] },
      context: mark,
    });
  else if (sub === 'probe-input-reg' && op === 'resume' && ev && ev.type === 'input') {
    if (values && values.perm === 'p1')
      out({ kind: 'interaction', url: 'http://127.0.0.1:9/synth/authorize', wait: { type: 'callback' }, context: mark });
    else out(failed);
  } else if (sub === 'probe-bad-reg' && op === 'begin') {
    if (mode === 'unknown-kind') out({ kind: 'mystery', target, credentials: { secret: TOKEN } });
    else if (mode === 'completed-no-credentials') out({ kind: 'completed', target });
    else if (mode === 'not-json') process.stdout.write('this line is not json\n');
    else if (mode === 'two-lines') {
      out(ok);
      out(ok);
    } else if (mode === 'exit-nonzero') {
      process.stdout.write(JSON.stringify(ok) + '\n', () => process.exit(3));
      return;
    } else if (mode === 'oversize') out({ ...ok, pad: 'x'.repeat(LIMIT + 1) });
    else if (mode === 'timeout') {
      setInterval(() => {}, 1000);
      return;
    } else if (mode === 'wrong-target') out({ kind: 'completed', target: target + '-other', credentials: { secret: TOKEN } });
    else if (mode === 'bad-screen') out({ kind: 'input', screen: { title: 42, fields: 'not-a-list' }, context: mark });
    else out(failed);
  } else out(failed);
  process.stdout.write('', () => process.exit(0));
};
process.stdin.setEncoding('utf8');
process.stdin.on('data', (d) => {
  buf += d;
});
process.stdin.on('end', finish);
setTimeout(finish, 3000);
"#;

fn write_toolset(dir: &Path, record: &Path) {
    let reg = |name: &str, cred: &str| {
        json!({
            "name": name,
            "description": format!("登録を宣言する合成の command（{name}）。"),
            "tool": "reg-cli",
            "register": {
                "available": true,
                "credentialRef": cred,
                "screen": {
                    "title": format!("{name} の登録"),
                    "fields": [{ "name": "target", "label": "対象", "required": true }]
                },
                "submit": { "command": format!("{name} {name}-reg") }
            },
            "subcommands": [{
                "name": format!("{name}-reg"),
                "description": format!("合成の登録コマンド（{name}-reg）。"),
                "spec": { "usage": format!("reg-cli {name}-reg"), "in": { "options": {} } }
            }]
        })
    };
    let config = json!({
        "name": "register-v12-internal-tools",
        "description": "登録（v12）の crate 内試験用の合成の toolset",
        "owner": { "name": "example" },
        "tools": { "reg-cli": { "entry": "main.js" } },
        "commands": [
            reg("probe-direct", "probe"),
            reg("probe-cb", "probe-c"),
            reg("probe-fail", "probe-f"),
            reg("probe-pw", "probe-p"),
            reg("probe-input", "probe-i"),
            reg("probe-bad", "probe-b"),
            // ADR 0001 の否定 case 用: credentialRef を宣言し、別の最上位（probe-direct）の葉へ送る宣言
            json!({
                "name": "probe-cross",
                "description": "別の最上位の葉へ送る登録を宣言する合成の command（probe-cross）。",
                "tool": "reg-cli",
                "register": {
                    "available": true,
                    "credentialRef": "probe-x",
                    "screen": {
                        "title": "probe-cross の登録",
                        "fields": [{ "name": "target", "label": "対象", "required": true }]
                    },
                    "submit": { "command": "probe-direct probe-direct-reg" }
                },
                "subcommands": [{
                    "name": "probe-cross-reg",
                    "description": "合成の登録コマンド（probe-cross-reg）。",
                    "spec": { "usage": "reg-cli probe-cross-reg", "in": { "options": {} } }
                }]
            })
        ]
    });
    fs::create_dir_all(dir.join(".manifest")).unwrap();
    fs::write(
        dir.join(".manifest/toolconfig.json"),
        serde_json::to_string_pretty(&config).unwrap(),
    )
    .unwrap();
    let package = json!({
        "name": "register-v12-internal-tools",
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
    let js = LEAF_JS
        .replace("__RECORD_DIR__", &record_lit)
        .replace("__STDOUT_LIMIT__", &STEP_STDOUT_LIMIT.to_string());
    fs::write(&main, js).unwrap();
    fs::set_permissions(&main, fs::Permissions::from_mode(0o755)).unwrap();
}

/// 使い捨ての dir に組んだ server と、`put` を数える CredentialManager。
struct Env {
    root: PathBuf,
    record: PathBuf,
    server: SuperbashServer,
    credentials: Arc<CredentialManager>,
    prepared: Arc<crate::prepared::PreparedToolset>,
}

impl Env {
    fn new(name: &str) -> Env {
        Self::build(name, |s| s)
    }

    /// callback URL（`CB`）を持つ `Events` を渡した server（#50 の接合の後の渡し方）。
    fn with_cb(name: &str) -> Env {
        Self::build(name, |s| {
            s.with_events(crate::mcp::registration_events::Events::new(Some(
                CB.to_string(),
            )))
        })
    }

    fn build(name: &str, tune: impl FnOnce(SuperbashServer) -> SuperbashServer) -> Env {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "superbash-v12-internal-{name}-{}-{nanos}",
            std::process::id()
        ));
        let mk = |sub: &str| {
            let d = root.join(sub);
            fs::create_dir_all(&d).unwrap();
            d
        };
        let (toolset, record) = (mk("toolset"), mk("record"));
        write_toolset(&toolset, &record);
        let sources = vec![SourceDir {
            source: ToolsetSource {
                name: "reg-cli".into(),
                owner: "acme".into(),
                repo: "tools".into(),
                path: None,
            },
            sha: "a".repeat(40),
            dir: toolset,
        }];
        let prepared = prepare_sources(
            &Npm::default(),
            "consumer",
            "1.0.0",
            &sources,
            &mk("root"),
            &mk("work"),
        )
        .expect("合成の toolset を準備できない");
        let prepared = Arc::new(prepared);
        let commands = prepared.commands().to_vec();
        let cred_root = mk("credentials");
        let credentials = Arc::new(CredentialManager::new(Some(cred_root.clone())));
        let runner = Runner::new(prepared.clone(), mk("runs"))
            .with_credentials(credentials.clone(), Some(cred_root));
        let server = tune(SuperbashServer::new(commands, runner));
        Env {
            root,
            record,
            server,
            credentials,
            prepared,
        }
    }

    fn caller(&self) -> Caller {
        Caller {
            owner: "conn-a".into(),
            scope_id: format!("project:{PROJECT}"),
            host: None,
        }
    }

    fn project(&self) -> ProjectScope {
        ProjectScope::Valid(PROJECT.into())
    }

    async fn begin(&self, command: &str, callback_url: Option<String>) -> CallToolResult {
        // callback URL は `Events` から来る（#50 の接合。`submit` の引数では渡さない）。
        // 試験が意図した有無・値と、server が持つ値が同じ事を確かめる（条件の保持）。
        assert_eq!(
            callback_url.as_deref(),
            self.server.inner.registry.events().callback_url(),
            "begin: 試験の callback URL と server の Events の callback URL が違う"
        );
        let args = obj(json!({
            "uri": format!("ui://superbash/register?command={command}"),
            "values": { "target": "t1" }
        }));
        self.server
            .submit(&args, &self.project(), &self.caller())
            .await
    }

    async fn resume(&self, r: &CallToolResult, values: Value) -> CallToolResult {
        let args = obj(json!({
            "registrationId": sc(r)["registrationId"],
            "stepId": sc(r)["stepId"],
            "values": values
        }));
        self.server
            .submit(&args, &self.project(), &self.caller())
            .await
    }

    fn id_args(r: &CallToolResult) -> Map<String, Value> {
        obj(json!({ "registrationId": sc(r)["registrationId"] }))
    }

    fn put_calls(&self) -> usize {
        self.credentials.put_calls()
    }

    fn records(&self, sub: &str) -> Vec<Value> {
        match fs::read_to_string(self.record.join(format!("{sub}.jsonl"))) {
            Ok(t) => t
                .lines()
                .map(|l| serde_json::from_str(l).unwrap())
                .collect(),
            Err(_) => Vec::new(),
        }
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn obj(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(m) => m,
        _ => panic!("object で無い"),
    }
}

fn sc(r: &CallToolResult) -> Value {
    r.structured_content.clone().unwrap_or(Value::Null)
}

fn status_of(r: &CallToolResult) -> String {
    sc(r)["status"].as_str().unwrap_or("").to_string()
}

fn assert_absent(what: &str, r: &CallToolResult, needles: &[&str]) {
    let all = serde_json::to_string(r).unwrap();
    for n in needles {
        assert!(!all.contains(n), "{what}: 結果に {n} がある: {all}");
    }
}

/// T-05・T-53・T-56: `completed` で `put` は 1 回。結果に資格情報は出ない。
#[tokio::test]
async fn register_v12_internal_completed_puts_once() {
    let env = Env::new("direct");
    let r = env.begin("probe-direct", None).await;
    assert_eq!(status_of(&r), "completed", "completed で無い: {}", sc(&r));
    assert_eq!(env.records("probe-direct-reg").len(), 1);
    assert_eq!(env.put_calls(), 1, "put が 1 回で無い");
    assert_absent("completed", &r, &[SYNTH_TOKEN]);
}

/// T-26: `callbackUrl` を渡さない開始で callback 待ちの応答が来たら失敗終端。`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_callback_wait_without_callback_url_fails_t26() {
    let env = Env::new("t26");
    let r = env.begin("probe-cb", None).await;
    let rec = env.records("probe-cb-reg");
    assert_eq!(rec.len(), 1, "登録コマンドの起動が 1 回で無い");
    assert_eq!(
        rec[0]["hasCallbackUrl"], false,
        "begin に callbackUrl が渡っている: {}",
        rec[0]
    );
    assert_eq!(status_of(&r), "failed", "failed で無い: {}", sc(&r));
    assert_eq!(sc(&r)["code"], "registration_failed", "{}", sc(&r));
    assert!(sc(&r)["action"].is_null(), "action が在る: {}", sc(&r));
    assert_eq!(env.put_calls(), 0);
}

/// 対照: `callbackUrl` を渡した開始では、同じ応答で待ちに入り、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_callback_wait_with_callback_url_waits() {
    let env = Env::with_cb("cb");
    let r = env
        .begin(
            "probe-cb",
            Some("http://127.0.0.1:1/credential/callback".to_string()),
        )
        .await;
    let rec = env.records("probe-cb-reg");
    assert_eq!(rec.len(), 1);
    assert_eq!(rec[0]["hasCallbackUrl"], true, "{}", rec[0]);
    assert_eq!(
        status_of(&r),
        Status::Waiting.as_str(),
        "待ちで無い: {}",
        sc(&r)
    );
    assert!(sc(&r)["action"]["url"].is_string(), "{}", sc(&r));
    assert_eq!(env.put_calls(), 0);
}

/// T-30: 登録コマンドの `failed` は失敗終端。reason は出ず、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_failed_never_puts() {
    let env = Env::new("fail");
    let r = env.begin("probe-fail", None).await;
    assert_eq!(status_of(&r), "failed", "{}", sc(&r));
    assert_eq!(sc(&r)["code"], "registration_failed", "{}", sc(&r));
    assert_absent("failed", &r, &[SYNTH_REASON, SYNTH_TOKEN]);
    assert_eq!(env.put_calls(), 0);
}

/// 入力の step を経た `completed` で `put` は 1 回。password は結果に出ない。
#[tokio::test]
async fn register_v12_internal_input_then_completed_puts_once() {
    let env = Env::new("pw");
    let r = env.begin("probe-pw", None).await;
    assert!(sc(&r)["stepId"].is_string(), "stepId が無い: {}", sc(&r));
    assert_eq!(env.put_calls(), 0, "入力待ちで put が呼ばれた");
    let done = env.resume(&r, json!({ "pw": SYNTH_PW })).await;
    assert_eq!(status_of(&done), "completed", "{}", sc(&done));
    assert_absent("resume", &done, &[SYNTH_PW, SYNTH_TOKEN]);
    assert_eq!(env.records("probe-pw-reg").len(), 2);
    assert_eq!(env.put_calls(), 1);
}

/// T-55（取消）: 入力待ちの取消の後は再開できず、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_cancel_never_puts() {
    let env = Env::new("cancel");
    let r = env.begin("probe-pw", None).await;
    assert!(sc(&r)["stepId"].is_string(), "{}", sc(&r));
    let c = env.server.cancel(&Env::id_args(&r), &env.caller());
    assert_ne!(
        status_of(&c),
        Status::Waiting.as_str(),
        "取消の後も待ち: {}",
        sc(&c)
    );
    let again = env.resume(&r, json!({ "pw": SYNTH_PW })).await;
    assert_ne!(status_of(&again), "completed", "{}", sc(&again));
    assert_eq!(
        env.records("probe-pw-reg").len(),
        1,
        "取消の後に登録コマンドが起きた"
    );
    assert_eq!(env.put_calls(), 0);
}

/// 期限: 試験用の clock を期限の先へ進めると `expired`。再開はできず、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_expiry_never_puts() {
    let env = Env::build("expire", |s| {
        s.with_registration_ttl(Duration::from_secs(60))
    });
    let r = env.begin("probe-pw", None).await;
    assert!(sc(&r)["stepId"].is_string(), "{}", sc(&r));
    env.server
        .advance_registration_clock(Duration::from_secs(61));
    let s = env
        .server
        .status(&Env::id_args(&r), &env.project(), &env.caller())
        .await;
    assert_eq!(
        status_of(&s),
        Status::Expired.as_str(),
        "expired で無い: {}",
        sc(&s)
    );
    let again = env.resume(&r, json!({ "pw": SYNTH_PW })).await;
    assert_ne!(status_of(&again), "completed", "{}", sc(&again));
    assert_eq!(env.records("probe-pw-reg").len(), 1);
    assert_eq!(env.put_calls(), 0);
}

// ---- 外の試験の put 観測 20 か所に、T 番号で 1:1 に対応する試験（Board の指示 bb-tp86ag） ----
// 上の 7 件はそのまま残す。T-48（通常の入口）は別に足す。

const CB: &str = "http://127.0.0.1:1/credential/callback";
const SYNTH_EXTRA: &str = "SYNTH-EXTRA-internal-5c0d77";
const NO_SUCH_ID: &str = "synth-no-such-registration";
const DIRECT_URI: &str = "ui://superbash/register?command=probe-direct";
const BAD_MODES: [&str; 8] = [
    "unknown-kind",
    "completed-no-credentials",
    "not-json",
    "two-lines",
    "exit-nonzero",
    "oversize",
    "wrong-target",
    "bad-screen",
];

impl Env {
    fn caller_b(&self) -> Caller {
        Caller {
            owner: "conn-b".into(),
            scope_id: format!("project:{PROJECT}"),
            host: None,
        }
    }

    fn set_mode(&self, mode: &str) {
        fs::write(self.record.join("mode.txt"), mode).unwrap();
    }

    async fn submit_as(&self, caller: &Caller, args: Value) -> CallToolResult {
        self.server
            .submit(&obj(args), &self.project(), caller)
            .await
    }

    /// 登録コマンドの起動の総数（記録の行数）。
    fn launches(&self) -> usize {
        fs::read_dir(&self.record)
            .unwrap()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "jsonl"))
            .map(|e| fs::read_to_string(e.path()).unwrap().lines().count())
            .sum()
    }
}

fn code_of(r: &CallToolResult) -> String {
    sc(r)["code"].as_str().unwrap_or("").to_string()
}

fn step_args(r: &CallToolResult, step: &str, values: Value) -> Value {
    json!({ "registrationId": sc(r)["registrationId"], "stepId": step, "values": values })
}

fn step_of(r: &CallToolResult) -> String {
    sc(r)["stepId"]
        .as_str()
        .unwrap_or_else(|| panic!("stepId が無い: {}", sc(r)))
        .to_string()
}

/// T-01: `register_tool` は画面の URI を返すだけ。登録コマンドは起きず、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t01_register_tool_never_puts() {
    let env = Env::new("t01");
    let r = apps::call_register_tool(
        env.prepared.commands(),
        &obj(json!({ "command": "probe-direct" })),
    );
    let all = serde_json::to_string(&r).unwrap();
    assert_ne!(r.is_error, Some(true), "T-01: {all}");
    assert!(all.contains(DIRECT_URI), "T-01: URI が無い: {all}");
    assert_eq!(env.launches(), 0, "T-01: 登録コマンドが起きた");
    assert_eq!(env.put_calls(), 0, "T-01");
}

/// T-05: 開始で登録コマンドが 1 回起き、`completed` で `put` は 1 回。
#[tokio::test]
async fn register_v12_internal_t05_begin_completed_puts_once() {
    let env = Env::new("t05");
    let r = env.begin("probe-direct", None).await;
    assert_eq!(status_of(&r), "completed", "T-05: {}", sc(&r));
    assert_absent("T-05", &r, &[SYNTH_TOKEN]);
    let rec = env.records("probe-direct-reg");
    assert_eq!(rec.len(), 1, "T-05: 起動が 1 回で無い");
    assert_eq!(rec[0]["op"], "begin", "T-05: {}", rec[0]);
    assert_eq!(env.put_calls(), 1, "T-05");
}

/// T-08: 宣言に無い欄・必須の欄の欠落は `invalid_input`。登録コマンドは起きず、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t08_bad_values_never_put() {
    let env = Env::new("t08");
    let extra = env
        .submit_as(
            &env.caller(),
            json!({ "uri": DIRECT_URI, "values": { "target": "t1", "extra": SYNTH_EXTRA } }),
        )
        .await;
    assert_eq!(
        code_of(&extra),
        "invalid_input",
        "T-08（宣言に無い欄）: {}",
        sc(&extra)
    );
    assert_absent("T-08（宣言に無い欄）", &extra, &[SYNTH_EXTRA]);
    let missing = env
        .submit_as(&env.caller(), json!({ "uri": DIRECT_URI, "values": {} }))
        .await;
    assert_eq!(
        code_of(&missing),
        "invalid_input",
        "T-08（必須の欄が無い）: {}",
        sc(&missing)
    );
    assert_eq!(env.launches(), 0, "T-08: 登録コマンドが起きた");
    assert_eq!(env.put_calls(), 0, "T-08");
}

/// T-23（取消の部分）: callback 待ちの取消は `cancelled`。登録コマンドは起きず、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t23_cancel_after_callback_wait_never_puts() {
    let env = Env::with_cb("t23");
    let r = env.begin("probe-cb", Some(CB.to_string())).await;
    assert_eq!(status_of(&r), Status::Waiting.as_str(), "T-23: {}", sc(&r));
    let c = env.server.cancel(&Env::id_args(&r), &env.caller());
    assert_eq!(
        status_of(&c),
        Status::Cancelled.as_str(),
        "T-23: {}",
        sc(&c)
    );
    assert_eq!(sc(&c)["registrationId"], sc(&r)["registrationId"], "T-23");
    assert_absent("T-23", &c, &[SYNTH_TOKEN, "SYNTH-CTX-internal"]);
    assert_eq!(env.launches(), 1, "T-23: 取消で登録コマンドが起きた");
    assert_eq!(env.put_calls(), 0, "T-23");
}

/// T-30（probe-bad の 8 通り）: 規定外の応答はどれも失敗終端で、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t30_invalid_step_responses_never_put() {
    for mode in BAD_MODES {
        let env = Env::new(&format!("bad-{mode}"));
        env.set_mode(mode);
        let r = env.begin("probe-bad", None).await;
        assert_eq!(status_of(&r), "failed", "T-30（{mode}）: {}", sc(&r));
        assert_eq!(
            code_of(&r),
            "registration_failed",
            "T-30（{mode}）: {}",
            sc(&r)
        );
        assert_absent(mode, &r, &[SYNTH_TOKEN, SYNTH_REASON]);
        assert_eq!(
            env.records("probe-bad-reg").len(),
            1,
            "T-30（{mode}）: 起動の回数"
        );
        assert_eq!(env.put_calls(), 0, "T-30（{mode}）");
    }
}

/// T-30（時間切れ）: 登録コマンドが終わらないと失敗終端で、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t30_step_timeout_never_puts() {
    let env = Env::build("timeout", |s| {
        s.with_step_timeout(Duration::from_millis(800))
    });
    env.set_mode("timeout");
    let r = tokio::time::timeout(Duration::from_secs(30), env.begin("probe-bad", None))
        .await
        .expect("T-30（時間切れ）: 待ち時間の内に結果が返らない");
    assert_eq!(status_of(&r), "failed", "T-30（時間切れ）: {}", sc(&r));
    assert_eq!(
        code_of(&r),
        "registration_failed",
        "T-30（時間切れ）: {}",
        sc(&r)
    );
    assert_eq!(env.put_calls(), 0, "T-30（時間切れ）");
}

/// T-43: 入力の step は入力待ちを返す。`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t43_input_step_never_puts() {
    let env = Env::with_cb("t43");
    let r = env.begin("probe-input", Some(CB.to_string())).await;
    step_of(&r);
    assert_eq!(env.records("probe-input-reg").len(), 1, "T-43");
    assert_eq!(env.put_calls(), 0, "T-43");
}

/// T-44: 追加入力の再送で登録コマンドが 1 回起き（resume・input）、結果は待ち。`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t44_input_resubmit_waits_never_puts() {
    let env = Env::with_cb("t44");
    let r = env.begin("probe-input", Some(CB.to_string())).await;
    step_of(&r);
    let next = env.resume(&r, json!({ "perm": "p1" })).await;
    assert_eq!(
        status_of(&next),
        Status::Waiting.as_str(),
        "T-44: {}",
        sc(&next)
    );
    let rec = env.records("probe-input-reg");
    assert_eq!(rec.len(), 2, "T-44: 起動の回数");
    assert_eq!(rec[1]["op"], "resume", "T-44: {}", rec[1]);
    assert_eq!(rec[1]["eventType"], "input", "T-44: {}", rec[1]);
    assert_eq!(env.put_calls(), 0, "T-44");
}

/// T-45: 違う stepId・画面定義に無い欄・必須の欄の欠落・使用済みの stepId は `invalid_input`。`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t45_input_rejections_never_put() {
    let env = Env::with_cb("t45");
    let r = env.begin("probe-input", Some(CB.to_string())).await;
    let step = step_of(&r);
    for (what, args) in [
        (
            "違う stepId",
            step_args(&r, &format!("{step}-wrong"), json!({ "perm": "p1" })),
        ),
        (
            "画面定義に無い欄",
            step_args(&r, &step, json!({ "perm": "p1", "extra": SYNTH_EXTRA })),
        ),
        ("必須の欄が無い", step_args(&r, &step, json!({}))),
    ] {
        let x = env.submit_as(&env.caller(), args).await;
        assert_eq!(code_of(&x), "invalid_input", "T-45（{what}）: {}", sc(&x));
        assert_absent(what, &x, &[SYNTH_EXTRA]);
    }
    assert_eq!(env.launches(), 1, "T-45: 断った再送で登録コマンドが起きた");
    let ok = env.resume(&r, json!({ "perm": "p1" })).await;
    assert_eq!(
        status_of(&ok),
        Status::Waiting.as_str(),
        "T-45: {}",
        sc(&ok)
    );
    assert_eq!(env.launches(), 2, "T-45: 正しい再送の起動");
    let used = env.resume(&r, json!({ "perm": "p1" })).await;
    assert_eq!(
        code_of(&used),
        "invalid_input",
        "T-45（使用済みの stepId）: {}",
        sc(&used)
    );
    assert_eq!(
        env.launches(),
        2,
        "T-45: 使用済みの stepId で登録コマンドが起きた"
    );
    assert_eq!(env.put_calls(), 0, "T-45");
}

/// T-46: 追加入力を登録コマンドが断ると失敗終端。action は返らず、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t46_input_rejected_by_command_never_puts() {
    let env = Env::with_cb("t46");
    let r = env.begin("probe-input", Some(CB.to_string())).await;
    step_of(&r);
    let next = env.resume(&r, json!({ "perm": "p9" })).await;
    assert_eq!(status_of(&next), "failed", "T-46: {}", sc(&next));
    assert!(
        sc(&next)["code"].is_string(),
        "T-46: code が無い: {}",
        sc(&next)
    );
    assert!(
        sc(&next)["action"].is_null(),
        "T-46: action が在る: {}",
        sc(&next)
    );
    assert_absent("T-46", &next, &[SYNTH_REASON]);
    assert_eq!(env.records("probe-input-reg").len(), 2, "T-46");
    assert_eq!(env.put_calls(), 0, "T-46");
}

/// T-47: 別の接続の再送は、登録 ID が無い時と同じ結果。元の接続の登録処理は変わらず、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t47_other_connection_resubmit_never_puts() {
    let env = Env::with_cb("t47");
    let r = env.begin("probe-input", Some(CB.to_string())).await;
    let step = step_of(&r);
    let unknown = env
        .submit_as(
            &env.caller_b(),
            json!({ "registrationId": NO_SUCH_ID, "stepId": step, "values": { "perm": "p1" } }),
        )
        .await;
    let other = env
        .submit_as(
            &env.caller_b(),
            step_args(&r, &step, json!({ "perm": "p1" })),
        )
        .await;
    assert_eq!(code_of(&unknown), "not_found", "T-47: {}", sc(&unknown));
    assert_eq!(sc(&other), sc(&unknown), "T-47: 別の接続の結果が違う");
    assert_eq!(
        env.launches(),
        1,
        "T-47: 別の接続の再送で登録コマンドが起きた"
    );
    let ok = env.resume(&r, json!({ "perm": "p1" })).await;
    assert_eq!(
        status_of(&ok),
        Status::Waiting.as_str(),
        "T-47: {}",
        sc(&ok)
    );
    assert_eq!(env.put_calls(), 0, "T-47");
}

/// T-55（失敗）: password の step を登録コマンドが断ると失敗終端。以後は登録コマンドが起きず、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t55_failed_password_step_never_puts() {
    let env = Env::new("t55-failed");
    env.set_mode("failed");
    let r = env.begin("probe-pw", None).await;
    step_of(&r);
    let second = env.resume(&r, json!({ "pw": SYNTH_PW })).await;
    assert_eq!(
        status_of(&second),
        "failed",
        "T-55（失敗）: {}",
        sc(&second)
    );
    assert!(
        sc(&second)["code"].is_string(),
        "T-55（失敗）: {}",
        sc(&second)
    );
    assert_absent("T-55（失敗）", &second, &[SYNTH_PW, SYNTH_REASON]);
    assert_eq!(env.records("probe-pw-reg").len(), 2, "T-55（失敗）");
    let again = env.resume(&r, json!({ "pw": SYNTH_PW })).await;
    assert_ne!(
        status_of(&again),
        "completed",
        "T-55（失敗）: {}",
        sc(&again)
    );
    assert_absent("T-55（失敗の後の再送）", &again, &[SYNTH_PW]);
    let s = env
        .server
        .status(&Env::id_args(&r), &env.project(), &env.caller())
        .await;
    assert_eq!(
        status_of(&s),
        "failed",
        "T-55（失敗の後の status）: {}",
        sc(&s)
    );
    assert_eq!(
        env.records("probe-pw-reg").len(),
        2,
        "T-55（失敗）: 失敗の後に登録コマンドが起きた"
    );
    assert_eq!(env.put_calls(), 0, "T-55（失敗）");
}

/// T-55（credentials に pw）: `password` の値を `credentials` に入れた応答は失敗終端で、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t55_credentials_equal_to_password_never_put() {
    let env = Env::new("t55-creds");
    env.set_mode("creds-pw");
    let r = env.begin("probe-pw", None).await;
    step_of(&r);
    let second = env.resume(&r, json!({ "pw": SYNTH_PW })).await;
    assert_eq!(
        status_of(&second),
        "failed",
        "T-55（credentials に pw）: {}",
        sc(&second)
    );
    assert_absent("T-55（credentials に pw）", &second, &[SYNTH_PW]);
    assert_eq!(env.put_calls(), 0, "T-55（credentials に pw）");
}

/// T-56: 通常の欄の値と同じ `credentials` は受け付け、`put` は 1 回。
#[tokio::test]
async fn register_v12_internal_t56_credentials_equal_to_plain_input_put_once() {
    let env = Env::new("t56");
    env.set_mode("creds-target");
    let r = env.begin("probe-pw", None).await;
    step_of(&r);
    assert_eq!(env.put_calls(), 0, "T-56: 入力待ちで put が呼ばれた");
    let second = env.resume(&r, json!({ "pw": SYNTH_PW })).await;
    assert_eq!(status_of(&second), "completed", "T-56: {}", sc(&second));
    assert_absent("T-56", &second, &[SYNTH_PW]);
    assert_eq!(env.put_calls(), 1, "T-56");
}

/// T-59: 別の接続の取消は、登録 ID が無い時と同じ結果。元の接続は取り消せる。`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t59_other_connection_cancel_never_puts() {
    let env = Env::with_cb("t59");
    let r = env.begin("probe-cb", Some(CB.to_string())).await;
    assert_eq!(status_of(&r), Status::Waiting.as_str(), "T-59: {}", sc(&r));
    let unknown = env.server.cancel(
        &obj(json!({ "registrationId": NO_SUCH_ID })),
        &env.caller_b(),
    );
    let other = env.server.cancel(&Env::id_args(&r), &env.caller_b());
    assert_eq!(code_of(&unknown), "not_found", "T-59: {}", sc(&unknown));
    assert_eq!(sc(&other), sc(&unknown), "T-59: 別の接続の結果が違う");
    assert_ne!(
        status_of(&other),
        Status::Cancelled.as_str(),
        "T-59: {}",
        sc(&other)
    );
    let c = env.server.cancel(&Env::id_args(&r), &env.caller());
    assert_eq!(
        status_of(&c),
        Status::Cancelled.as_str(),
        "T-59: {}",
        sc(&c)
    );
    let s = env
        .server
        .status(&Env::id_args(&r), &env.project(), &env.caller())
        .await;
    assert_eq!(
        status_of(&s),
        Status::Cancelled.as_str(),
        "T-59: {}",
        sc(&s)
    );
    assert_eq!(env.launches(), 1, "T-59: 登録コマンドが起きた");
    assert_eq!(env.put_calls(), 0, "T-59");
}

const SYNTH_CTX: &str = "SYNTH-CTX-internal";

/// T-48: 通常の実行の入口から `probe-cb` の登録コマンドの葉を呼ぶ。`op`・`input`・`context` の名前の値を入れた呼出しも行う。
/// 登録コマンドの stdin に登録の request（`op`）が渡らず、登録 ID が作られず、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t48_normal_entry_never_puts() {
    let env = Env::new("t48");
    let cases = [
        ("T-48（引数が無い）", json!({})),
        (
            "T-48（op・input・context の名前の値）",
            json!({ "op": "begin", "input": { "target": "t1" }, "context": { "mark": "synth-arg" } }),
        ),
    ];
    for (what, args) in cases {
        let call =
            obj(json!({ "action": "execute", "name": "probe-cb probe-cb-reg", "args": args }));
        let r = env
            .server
            .call(call, &env.project(), Ok(Scope::Project(PROJECT.into())))
            .await;
        assert_absent(what, &r, &[SYNTH_TOKEN, SYNTH_CTX]);
        assert!(
            sc(&r).get("registrationId").is_none(),
            "{what}: 結果に registrationId がある: {}",
            sc(&r)
        );
        let recs = env.records("probe-cb-reg");
        eprintln!("{what}: 葉の起動の記録 {} 件", recs.len());
        for rec in recs {
            assert!(
                rec["op"].is_null(),
                "{what}: 登録コマンドの stdin に登録の request が渡った: {rec}"
            );
        }
    }
    assert_eq!(env.put_calls(), 0, "T-48");
}

/// T-53: `probe-pw` の追加入力（password 型）。2 回目で登録コマンドが 1 回起き（resume・input）、pw は合成の password と
/// 一致し、argv・env には無い。結果は completed で、`put` は 1 回。
#[tokio::test]
async fn register_v12_internal_t53_password_step_completed_puts_once() {
    let env = Env::new("t53");
    let first = env.begin("probe-pw", None).await;
    step_of(&first);
    assert_eq!(
        status_of(&first),
        "input_required",
        "T-53（1 回目）: {}",
        sc(&first)
    );
    assert_absent("T-53（1 回目）", &first, &[SYNTH_PW, SYNTH_CTX]);
    assert_eq!(env.put_calls(), 0, "T-53: 入力待ちで put が呼ばれた");

    let before = env.launches();
    let second = env.resume(&first, json!({ "pw": SYNTH_PW })).await;
    assert_eq!(
        env.launches(),
        before + 1,
        "T-53: 2 回目で登録コマンドが 1 回起きない: {}",
        sc(&second)
    );
    let rec = env
        .records("probe-pw-reg")
        .pop()
        .expect("T-53: probe-pw-reg の記録が無い");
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
    assert_eq!(status_of(&second), "completed", "T-53: {}", sc(&second));
    assert_absent(
        "T-53（2 回目）",
        &second,
        &[SYNTH_PW, SYNTH_TOKEN, SYNTH_CTX],
    );
    assert_eq!(env.put_calls(), 1, "T-53");
}

/// T-55（取消）: `pending` を返す設定で T-53 の 2 回目まで行い、取り消す。以後、登録コマンドは起きず、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t55_pending_then_cancel_never_puts() {
    let env = Env::new("t55-cancel");
    env.set_mode("pending");
    let first = env.begin("probe-pw", None).await;
    step_of(&first);
    let before = env.launches();
    let second = env.resume(&first, json!({ "pw": SYNTH_PW })).await;
    assert_eq!(
        env.launches(),
        before + 1,
        "T-55（取消）: 2 回目で登録コマンドが 1 回起きない: {}",
        sc(&second)
    );
    assert_absent("T-55（2 回目）", &second, &[SYNTH_PW, SYNTH_CTX]);
    assert_eq!(
        env.put_calls(),
        0,
        "T-55（取消）: pending で put が呼ばれた"
    );

    let c = env.server.cancel(&Env::id_args(&first), &env.caller());
    assert_eq!(
        status_of(&c),
        Status::Cancelled.as_str(),
        "T-55（取消）: {}",
        sc(&c)
    );
    assert_absent("T-55（取消）", &c, &[SYNTH_PW, SYNTH_CTX]);

    let after = env.launches();
    let again = env.resume(&first, json!({ "pw": SYNTH_PW })).await;
    assert_ne!(
        status_of(&again),
        "completed",
        "T-55（取消の後の再送）: {}",
        sc(&again)
    );
    assert_absent("T-55（取消の後の再送）", &again, &[SYNTH_PW, SYNTH_CTX]);
    let s = env
        .server
        .status(&Env::id_args(&first), &env.project(), &env.caller())
        .await;
    assert_absent("T-55（取消の後の status）", &s, &[SYNTH_PW, SYNTH_CTX]);
    assert_eq!(
        env.launches(),
        after,
        "T-55（取消）: 取消の後に登録コマンドが起きた"
    );
    assert_eq!(env.put_calls(), 0, "T-55（取消）");
}

/// T-30（probe-fail）: 登録コマンドが `failed` を返すと、結果は `failed`。`reason` の文は結果に無く、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_t30_failed_step_never_puts() {
    let env = Env::with_cb("t30-fail");
    let r = env.begin("probe-fail", Some(CB.to_string())).await;
    assert_eq!(status_of(&r), "failed", "T-30（probe-fail）: {}", sc(&r));
    assert!(sc(&r)["code"].is_string(), "T-30（probe-fail）: {}", sc(&r));
    assert_absent("T-30（probe-fail）", &r, &[SYNTH_REASON, SYNTH_TOKEN]);
    assert_eq!(env.launches(), 1, "T-30（probe-fail）");
    assert_eq!(env.put_calls(), 0, "T-30（probe-fail）");
}

/// T-55（期限）: `pending` を返す設定で T-53 の 2 回目まで行い、試験用の clock を期限の先へ進める。
/// 状態は `expired`。以後の `register_status`・再送の結果に合成の password は無く、登録コマンドは起きず、`put` は呼ばれない。
/// 記録の中身そのもの（`Record.secrets`）は crate 内試験からも読めないので、ここでは確かめていない。
#[tokio::test]
async fn register_v12_internal_t55_pending_then_expiry_shows_no_password() {
    let env = Env::build("t55-expire", |s| {
        s.with_registration_ttl(Duration::from_secs(60))
    });
    env.set_mode("pending");
    let first = env.begin("probe-pw", None).await;
    step_of(&first);
    let before = env.launches();
    let second = env.resume(&first, json!({ "pw": SYNTH_PW })).await;
    assert_eq!(
        env.launches(),
        before + 1,
        "T-55（期限）: 2 回目で登録コマンドが 1 回起きない: {}",
        sc(&second)
    );
    assert!(
        !Status::Expired.as_str().eq(&status_of(&second)),
        "T-55（期限）: clock を進める前に expired: {}",
        sc(&second)
    );
    assert_absent("T-55（期限・2 回目）", &second, &[SYNTH_PW, SYNTH_CTX]);

    env.server
        .advance_registration_clock(Duration::from_secs(61));
    let after = env.launches();
    let s = env
        .server
        .status(&Env::id_args(&first), &env.project(), &env.caller())
        .await;
    assert_eq!(
        status_of(&s),
        Status::Expired.as_str(),
        "T-55（期限）: expired で無い: {}",
        sc(&s)
    );
    assert_absent("T-55（期限の後の status）", &s, &[SYNTH_PW, SYNTH_CTX]);

    let again = env.resume(&first, json!({ "pw": SYNTH_PW })).await;
    assert_ne!(
        status_of(&again),
        "completed",
        "T-55（期限の後の再送）: {}",
        sc(&again)
    );
    assert_absent("T-55（期限の後の再送）", &again, &[SYNTH_PW, SYNTH_CTX]);
    let s2 = env
        .server
        .status(&Env::id_args(&first), &env.project(), &env.caller())
        .await;
    assert_eq!(
        status_of(&s2),
        Status::Expired.as_str(),
        "T-55（期限の後の再送の後）: expired で無い: {}",
        sc(&s2)
    );
    assert_absent(
        "T-55（期限の後の再送の後の status）",
        &s2,
        &[SYNTH_PW, SYNTH_CTX],
    );
    assert_eq!(
        env.launches(),
        after,
        "T-55（期限）: 期限の後に登録コマンドが起きた"
    );
    assert_eq!(env.put_calls(), 0, "T-55（期限）");
}

/// ADR 0001（同じ最上位）: credentialRef を宣言した登録が別の最上位 command の葉へ送る宣言は `invalid_input`。
/// 登録コマンドは起きず、`put` は呼ばれない。
#[tokio::test]
async fn register_v12_internal_adr0001_cross_top_submit_never_puts() {
    let env = Env::new("adr-cross");
    let r = env.begin("probe-cross", None).await;
    assert_eq!(
        code_of(&r),
        "invalid_input",
        "ADR 0001（別の最上位への送信）: {}",
        sc(&r)
    );
    assert!(
        sc(&r).get("registrationId").is_none_or(Value::is_null),
        "ADR 0001: registrationId が作られた: {}",
        sc(&r)
    );
    assert_absent("ADR 0001（別の最上位への送信）", &r, &[SYNTH_TOKEN]);
    assert_eq!(env.launches(), 0, "ADR 0001: 登録コマンドが起きた");
    assert_eq!(env.put_calls(), 0, "ADR 0001");
}
