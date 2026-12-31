//! #95 の期限の crate 内試験（T-22・T-25・T-26）。
//!
//! 固定 SHA c52f399 の `tests/registration_expiry.rs` の期待を移植、合成先 72e8b85（#47 dd1ee9a + #50 00ec4dd）、実 binary と実 Host は未検証。
//!
//! callback の HTTP route は通していない。期限の後の callback は、server と同じ `Events`（`Clone` は内側の `Arc` を共有する）の `deliver_callback` を直接呼ぶ。渡す `now` は `Instant::now() + fixture が進めた分` で、`Registry::now`（`advance_registration_clock`）と同じずれにする。実時間では待たない。
//!
//! `with_registration_ttl` は `Registrations::new` で registry を作り直し、callback URL の無い `Events` に戻す。`with_events` は `Registrations::default()`（TTL 600 秒）を作り直してから `Events` を差し替える。両方を順に呼ぶと片方が消えるので、この fixture は `Events::new(...).with_deadline(TTL)` を `with_events` だけに渡す。Registry の既定 TTL も 600 秒で、試験が入れる期限と一致する。callback URL は `Events::new(Some/None)` の明示注入だけ（実 binary・公開設定・CLI・環境変数・query・Host header は使わない）。

use super::*;
use crate::consumer::ToolsetSource;
use crate::credential::CredentialManager;
use crate::mcp::registration_events::{Delivered, Events};
use crate::npm::Npm;
use crate::prepare::{SourceDir, prepare_sources};
use serde_json::{Map, Value, json};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

const TTL: Duration = Duration::from_secs(600);
const CALLBACK_URL: &str = "http://127.0.0.1:9/credential/callback";
const CODE: &str = "SYNTH-CODE-expiry-91c2aa";
const TOKEN: &str = "SYNTH-TOK-expiry-3a7c10";
const PROJECT: &str = "p1";

/// 合成の登録コマンド。起動 1 回を 1 行の JSON で記録する（受けた要求そのもの）。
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
  let req = null;
  try { req = JSON.parse(buf); } catch (e) { req = { parseError: true, raw: buf }; }
  const line = JSON.stringify({ sub, request: req });
  fs.appendFileSync(path.join(RECORD, sub + '.jsonl'), line + '\n');
  const out = (o) => process.stdout.write(JSON.stringify(o) + '\n');
  const op = req && req.op;
  if (sub === 'probe-cb-reg' && op === 'begin') {
    out({
      kind: 'interaction',
      url: 'http://127.0.0.1:9/synth/authorize',
      wait: { type: 'callback' },
      context: { mark: 'SYNTH-CTX-expiry', target: 't1' },
    });
  } else {
    out({ kind: 'completed', target: 't1', credentials: { secret: __TOKEN__ } });
  }
  process.stdout.write('', () => process.exit(0));
};
process.stdin.setEncoding('utf8');
process.stdin.on('data', (d) => { buf += d; });
process.stdin.on('end', finish);
setTimeout(finish, 3000);
"#;

fn write_toolset(dir: &Path, record: &Path) {
    let config = json!({
        "name": "registration-expiry-internal-tools",
        "description": "期限の crate 内試験用の合成の toolset",
        "owner": { "name": "example" },
        "tools": { "reg-cli": { "entry": "main.js" } },
        "commands": [
            {
                "name": "probe-cb",
                "description": "登録を宣言する合成の command（probe-cb）。",
                "tool": "reg-cli",
                "register": {
                    "available": true,
                    "credentialRef": "probe-c",
                    "screen": {
                        "title": "probe-cb の登録",
                        "fields": [{ "name": "target", "label": "対象", "required": true }]
                    },
                    "submit": { "command": "probe-cb probe-cb-reg" }
                },
                "subcommands": [{
                    "name": "probe-cb-reg",
                    "description": "合成の登録コマンド（probe-cb-reg）。",
                    "spec": { "usage": "reg-cli probe-cb-reg", "in": { "options": {} } }
                }]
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
        serde_json::to_string_pretty(&json!({
            "name": "registration-expiry-internal-tools",
            "version": "0.1.0",
            "files": [".manifest/", "tools/"]
        }))
        .unwrap(),
    )
    .unwrap();
    let main = dir.join("tools/reg-cli/main.js");
    fs::create_dir_all(main.parent().unwrap()).unwrap();
    let record_lit = serde_json::to_string(record.to_str().unwrap()).unwrap();
    let token_lit = serde_json::to_string(TOKEN).unwrap();
    let js = LEAF_JS
        .replace("__RECORD_DIR__", &record_lit)
        .replace("__TOKEN__", &token_lit);
    fs::write(&main, js).unwrap();
    fs::set_permissions(&main, fs::Permissions::from_mode(0o755)).unwrap();
}

struct Fixture {
    root: PathBuf,
    record: PathBuf,
    server: SuperbashServer,
    credentials: Arc<CredentialManager>,
    /// server の registry が持つ `Events` と同じ内側（HTTP route は通さない）。
    events: Events,
    /// `advance_registration_clock` と同じずれ。`deliver_callback` の `now` に足す。
    skew: Duration,
}

impl Fixture {
    fn new(name: &str, callback_url: Option<String>) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "superbash-expiry-internal-{name}-{}-{nanos}",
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
        let events = Events::new(callback_url).with_deadline(TTL);
        let server = SuperbashServer::new(commands, runner).with_events(events.clone());
        Fixture {
            root,
            record,
            server,
            credentials,
            events,
            skew: Duration::ZERO,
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

    async fn begin(&self) -> CallToolResult {
        let args = obj(json!({
            "uri": "ui://superbash/register?command=probe-cb",
            "values": { "target": "t1" }
        }));
        self.server
            .submit(&args, &self.project(), &self.caller())
            .await
    }

    async fn status(&self, id: &str) -> CallToolResult {
        let args = obj(json!({ "registrationId": id }));
        self.server
            .status(&args, &self.project(), &self.caller())
            .await
    }

    fn advance(&mut self, by: Duration) {
        self.skew += by;
        self.server.advance_registration_clock(by);
    }

    /// HTTP route は通さない。期限判定に使う時刻は、進めた clock と同じずれの `Instant`。
    fn callback(&self, state: &str, code: &str) -> Delivered {
        let now = Instant::now() + self.skew;
        self.events
            .deliver_callback(state, vec![("code".into(), code.to_string())], now)
    }

    fn puts(&self) -> usize {
        self.credentials.put_calls()
    }

    fn launches(&self) -> Vec<Value> {
        match fs::read_to_string(self.record.join("probe-cb-reg.jsonl")) {
            Ok(t) => t
                .lines()
                .filter(|l| !l.is_empty())
                .map(|l| serde_json::from_str(l).unwrap())
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    /// 記録 directory の全ファイルの行数。`probe-cb-reg` 以外の sub の起動も数える。
    fn launches_all(&self) -> usize {
        fs::read_dir(&self.record)
            .unwrap()
            .map(|e| {
                fs::read_to_string(e.unwrap().path())
                    .unwrap()
                    .lines()
                    .filter(|l| !l.is_empty())
                    .count()
            })
            .sum()
    }
}

impl Drop for Fixture {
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

fn id_of(r: &CallToolResult) -> String {
    sc(r)["registrationId"]
        .as_str()
        .expect("registrationId が無い")
        .to_string()
}

fn begin_request(seen: &[Value]) -> &Value {
    &seen[0]["request"]
}

fn begin_state(seen: &[Value]) -> String {
    begin_request(seen)["context"]["state"]
        .as_str()
        .expect("begin の context.state が無い")
        .to_string()
}

/// T-22: 期限を過ぎてからの callback の後は `expired`。登録コマンドは起きず、`put` は呼ばれない。
#[tokio::test]
async fn callback_after_expiry_is_expired_t22() {
    let mut f = Fixture::new("t22", Some(CALLBACK_URL.to_string()));
    let r = f.begin().await;
    assert_eq!(status_of(&r), "waiting", "T-22: {}", sc(&r));
    let id = id_of(&r);
    let seen = f.launches();
    let state = begin_state(&seen);

    f.advance(TTL + Duration::from_secs(1));
    assert_eq!(
        f.callback(&state, CODE),
        Delivered::Ignored,
        "T-22: 期限の後の callback が受理された"
    );
    let r = f.status(&id).await;
    assert_eq!(status_of(&r), "expired", "T-22: {}", sc(&r));
    assert_eq!(
        f.launches().len(),
        1,
        "T-22: 期限の後に登録コマンドが起きた"
    );
    assert_eq!(f.puts(), 0, "T-22: put が呼ばれた");
    assert_eq!(f.launches_all(), 1, "T-22: 別の sub の登録コマンドが起きた");
    let text = serde_json::to_string(&r).unwrap();
    for needle in [CODE, TOKEN, state.as_str()] {
        assert!(!text.contains(needle), "T-22: {needle} が出ている: {text}");
    }
}

/// T-25: callback が来ないまま期限まで照会を繰り返すと、待機中の後に `expired`。成功にならない。
#[tokio::test]
async fn status_until_expiry_is_expired_t25() {
    let mut f = Fixture::new("t25", Some(CALLBACK_URL.to_string()));
    let r = f.begin().await;
    assert_eq!(status_of(&r), "waiting", "T-25: {}", sc(&r));
    let id = id_of(&r);

    f.advance(TTL - Duration::from_secs(1));
    let r = f.status(&id).await;
    assert_eq!(status_of(&r), "waiting", "T-25: 期限の前: {}", sc(&r));

    f.advance(Duration::from_secs(2));
    for _ in 0..2 {
        let r = f.status(&id).await;
        assert_eq!(status_of(&r), "expired", "T-25: 期限の後: {}", sc(&r));
    }
    assert_eq!(f.launches().len(), 1, "T-25: 登録コマンドが起きた");
    assert_eq!(f.puts(), 0, "T-25: put が呼ばれた");
    assert_eq!(f.launches_all(), 1, "T-25: 別の sub の登録コマンドが起きた");
}

/// T-26: callback URL を渡していない登録処理で、登録コマンドが `wait: callback` を返すと `failed`。
#[tokio::test]
async fn callback_wait_without_callback_url_fails_t26() {
    let f = Fixture::new("t26", None);
    let r = f.begin().await;
    assert_eq!(status_of(&r), "failed", "T-26: {}", sc(&r));
    assert!(
        sc(&r)["action"].is_null(),
        "T-26: 失敗の結果に action がある: {}",
        sc(&r)
    );
    let seen = f.launches();
    assert_eq!(seen.len(), 1, "T-26: begin が 1 回で無い");
    let first = begin_request(&seen);
    assert!(
        first["context"]["callbackUrl"].is_null(),
        "T-26: callbackUrl を渡している: {first}"
    );
    assert_eq!(f.puts(), 0, "T-26: put が呼ばれた");
    assert_eq!(f.launches_all(), 1, "T-26: 別の sub の登録コマンドが起きた");
}
