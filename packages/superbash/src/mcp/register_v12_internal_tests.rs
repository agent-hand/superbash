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
  const line = JSON.stringify({
    sub,
    op: isObj && typeof req.op === 'string' ? req.op : null,
    hasCallbackUrl: (!!ctx && 'callbackUrl' in ctx) || (!!start && 'callbackUrl' in start),
    eventType: ev && typeof ev.type === 'string' ? ev.type : null,
  });
  fs.appendFileSync(path.join(RECORD, sub + '.jsonl'), line + '\n');
  const out = (o) => process.stdout.write(JSON.stringify(o) + '\n');
  const op = isObj ? req.op : null;
  const target = (input && input.target) || (ctx && ctx.target) || 't1';
  const mark = { mark: 'SYNTH-CTX-internal', target };
  const failed = { kind: 'failed', reason: 'SYNTH-REASON-internal-88d0' };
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
  else if (sub === 'probe-pw-reg' && op === 'resume') out(ok);
  else out(failed);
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
        "name": "register-v12-internal-tools",
        "description": "登録（v12）の crate 内試験用の合成の toolset",
        "owner": { "name": "example" },
        "tools": { "reg-cli": { "entry": "main.js" } },
        "commands": [
            reg("probe-direct", "probe"),
            reg("probe-cb", "probe-c"),
            reg("probe-fail", "probe-f"),
            reg("probe-pw", "probe-p"),
            leaf("probe-direct-reg"),
            leaf("probe-cb-reg"),
            leaf("probe-fail-reg"),
            leaf("probe-pw-reg")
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
    fs::write(&main, LEAF_JS.replace("__RECORD_DIR__", &record_lit)).unwrap();
    fs::set_permissions(&main, fs::Permissions::from_mode(0o755)).unwrap();
}

/// 使い捨ての dir に組んだ server と、`put` を数える CredentialManager。
struct Env {
    root: PathBuf,
    record: PathBuf,
    server: SuperbashServer,
    credentials: Arc<CredentialManager>,
}

impl Env {
    fn new(name: &str) -> Env {
        Self::build(name, |s| s)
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
        let commands = prepared.commands().to_vec();
        let cred_root = mk("credentials");
        let credentials = Arc::new(CredentialManager::new(Some(cred_root.clone())));
        let runner = Runner::new(Arc::new(prepared), mk("runs"))
            .with_credentials(credentials.clone(), Some(cred_root));
        let server = tune(SuperbashServer::new(commands, runner));
        Env {
            root,
            record,
            server,
            credentials,
        }
    }

    fn caller(&self) -> Caller {
        Caller {
            owner: "conn-a".into(),
            scope_id: format!("project:{PROJECT}"),
        }
    }

    fn project(&self) -> ProjectScope {
        ProjectScope::Valid(PROJECT.into())
    }

    async fn begin(&self, command: &str, callback_url: Option<String>) -> CallToolResult {
        let args = obj(json!({
            "uri": format!("ui://superbash/register?command={command}"),
            "values": { "target": "t1" }
        }));
        self.server
            .submit(&args, &self.project(), &self.caller(), callback_url)
            .await
    }

    async fn resume(&self, r: &CallToolResult, values: Value) -> CallToolResult {
        let args = obj(json!({
            "registrationId": sc(r)["registrationId"],
            "stepId": sc(r)["stepId"],
            "values": values
        }));
        self.server
            .submit(&args, &self.project(), &self.caller(), None)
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
    let env = Env::new("cb");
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
