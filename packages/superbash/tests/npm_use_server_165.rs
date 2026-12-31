//! Issue #165: Server → 実 wrapper → 実 npm 葉 → 偽 npm の結合試験。
//! 仕様 `docs/specs/npm-credential-use.md`（`fa829c0`）6.2 の K-20〜K-26（【撤回】の K-23 を除く）。
//!
//! 構成:
//! - Server は in-process（#137 の seed 試験と同じ。`bind` + `run_connections`、接続元キーは header）。
//! - toolset は実物の wrapper・実物の commands（`.manifest`・`tools`）の写し。npm の葉は実物の dist。
//! - 登録済みの record は合成の値を `CredentialManager::put` で置く（実の登録・実の Token は使わない）。
//! - npm は偽物（PATH の先頭。実の npm・registry へは届かない。PATH に実 npm の dir を入れない）。
//! - `PreparedToolset.node` は中継の script。Server が渡した env と stdin の形（値は hash だけ）を記録し、
//!   試験用の env（偽の HOME・PATH・TMPDIR・host の認証の偽物）を足して、実 node へ argv と stdin を
//!   そのまま渡す。試験 process の env は変えない。
//!
//! 製品との区別（T1）:
//! - `Manifest::Declared` は、manifest の写しにだけ `npm publish` の `targetBinding: {credentialRef: "npm"}`
//!   を足す（6.2 の前提の宣言）。製品の file は変えない。
//! - `Manifest::Product` は製品の manifest のまま。`t1_*` の 2 件は、製品に宣言が無い間は Red になる。

mod common;

use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use common::Sandbox;
use rmcp::ServiceExt;
use rmcp::model::CallToolRequestParams;
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use superbash::config::ToolConfig;
use superbash::credential::{CredentialManager, ScopeId};
use superbash::mcp::exec::Runner;
use superbash::mcp::http::bind;
use superbash::mcp::server::{ConnectionServer, RunnerFactory};
use superbash::prepared::{Prepare, PreparedToolset, ToolsetRef};
use superbash::sandbox::{Mechanism, PathEnv, Sandbox as Sbx};

type Client = RunningService<RoleClient, ()>;

const NPMJS: &str = "https://registry.npmjs.org/";
const KEY_1: &str = "proj-k1";
const KEY_2: &str = "proj-k2";
const PKG_A: &str = "t165-synthetic-pkg-a";
const PKG_B: &str = "t165-synthetic-pkg-b";
/// 合成の値（実の Token ではない）。
const TOKEN: &str = "synthetic-registered-credential-value-0165";
const TOKEN_KEY_2: &str = "synthetic-other-key-credential-value-0165";
const TOKEN_OTHER_TOP: &str = "synthetic-other-top-credential-value-0165";
const HOST_FILE_TOKEN: &str = "synthetic-host-npmrc-value-0165";
const HOST_ENV_TOKEN: &str = "synthetic-host-env-value-0165";
const HOST_NODE_AUTH: &str = "synthetic-host-node-auth-value-0165";
const EXPIRES: &str = "2999-01-01T00:00:00.000Z";

/// 中継の script（`PreparedToolset.node`）。先頭に `#!<実 node>` を付けて書く。
const SHIM_JS: &str = r#"'use strict';
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const crypto = require('node:crypto');
const { spawn } = require('node:child_process');
const cfg = JSON.parse(fs.readFileSync(__filename + '.json', 'utf8'));
const sha = (s) => crypto.createHash('sha256').update(s).digest('hex');
let kind = 'other';
try {
  const st = fs.fstatSync(0);
  kind = st.isFIFO() ? 'fifo' : st.isSocket() ? 'socket' : st.isFile() ? 'file' : st.isCharacterDevice() ? 'chardev' : 'other';
} catch {
  kind = 'closed';
}
const rec = {
  name: process.argv[3] === undefined ? null : process.argv[3],
  credentialRootEnv: Object.keys(process.env).filter((k) => k.toUpperCase().includes('CREDENTIAL_ROOT')),
  projectState: process.env.SUPERBASH_PROJECT_STATE === undefined ? null : process.env.SUPERBASH_PROJECT_STATE,
  project: process.env.SUPERBASH_PROJECT === undefined ? null : process.env.SUPERBASH_PROJECT,
  sandbox: process.env.SUPERBASH_SANDBOX !== undefined,
  stdin: { kind },
};
function summarize(buf) {
  const text = buf.toString('utf8');
  const s = { kind, bytes: buf.length, newlines: text.split('\n').length - 1, endsWithNewline: text.endsWith('\n'), json: false };
  try {
    const v = JSON.parse(text);
    s.json = true;
    s.topKeys = Object.keys(v).sort();
    s.credentialRef = v.credentialRef === undefined ? null : v.credentialRef;
    const c = v.credentials;
    if (c && typeof c === 'object') {
      s.credentialKeys = Object.keys(c).sort();
      if (typeof c.token === 'string') s.tokenSha256 = sha(c.token);
      s.fields = {};
      for (const k of ['kind', 'registry', 'targetType', 'targetName', 'permission', 'expiresAt']) {
        if (c[k] !== undefined) s.fields[k] = c[k];
      }
    }
  } catch {
    s.json = false;
  }
  return s;
}
function launch(input) {
  fs.writeFileSync(path.join(cfg.record, 'leaf-' + process.pid + '.json'), JSON.stringify(rec));
  const child = spawn(cfg.node, process.argv.slice(2), {
    env: { ...process.env, ...cfg.env },
    stdio: [input === null ? 'inherit' : 'pipe', 'inherit', 'inherit'],
  });
  if (input !== null) {
    child.stdin.on('error', () => {});
    child.stdin.end(input);
  }
  child.on('error', () => process.exit(127));
  child.on('exit', (code, signal) => {
    if (signal) process.exit(128 + (os.constants.signals[signal] || 0));
    process.exit(code === null ? 1 : code);
  });
}
if (kind === 'fifo' || kind === 'socket') {
  const chunks = [];
  process.stdin.on('data', (d) => chunks.push(d));
  process.stdin.on('end', () => {
    const buf = Buffer.concat(chunks);
    rec.stdin = summarize(buf);
    launch(buf);
  });
} else {
  launch(null);
}
"#;

/// 偽の npm（#108 の試験の STUB と同じ観測。Token の値は書かず hash だけを記録する）。
const FAKE_NPM_JS: &str = r#"'use strict';
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const args = process.argv.slice(2);
const env = process.env;
const kind = args[0] === 'ping' ? 'ping' : args[0] === 'publish' ? 'publish' : 'other';
const sha = (s) => crypto.createHash('sha256').update(s).digest('hex');
function opt(name) {
  for (let i = 0; i < args.length; i++) {
    if (args[i] === '--' + name) return args[i + 1];
    if (args[i].startsWith('--' + name + '=')) return args[i].slice(name.length + 3);
  }
  return undefined;
}
const envKey = Object.keys(env).find((k) => k.toLowerCase() === 'npm_config_userconfig');
const fromArg = opt('userconfig');
const userconfig = fromArg !== undefined ? fromArg : envKey ? env[envKey] : null;
const config = { path: userconfig === undefined ? null : userconfig, fromArg: fromArg !== undefined, exists: false, hasAuth: false, authKeys: [], tokenSha256: [], fileMode: null };
if (userconfig) {
  try {
    const text = fs.readFileSync(userconfig, 'utf8');
    config.exists = true;
    config.fileMode = fs.statSync(userconfig).mode & 0o777;
    for (const line of text.split('\n')) {
      const m = /^\s*(\S*?):_authToken\s*=\s*(.*?)\s*$/.exec(line);
      if (!m) continue;
      config.hasAuth = true;
      config.authKeys.push(m[1]);
      config.tokenSha256.push(sha(m[2]));
    }
  } catch {
    // 読めない file は exists:false のまま
  }
}
let probe = null;
if (env.FAKE_PROBE_DIR) {
  probe = { wrote: false, listed: false };
  try {
    fs.writeFileSync(path.join(env.FAKE_PROBE_DIR, 'probe-' + process.pid), 'x');
    probe.wrote = true;
  } catch (e) {
    probe.writeError = (e && e.code) || 'error';
  }
  try {
    fs.readdirSync(env.FAKE_PROBE_DIR);
    probe.listed = true;
  } catch (e) {
    probe.listError = (e && e.code) || 'error';
  }
}
if (env.FAKE_RECORD) {
  try {
    fs.writeFileSync(
      path.join(env.FAKE_RECORD, 'npm-' + process.pid + '.' + kind + '.json'),
      JSON.stringify({ kind, args, cwd: process.cwd(), envKeys: Object.keys(env).sort(), tmpdir: env.TMPDIR || null, home: env.HOME || null, config, probe }),
    );
  } catch {
    // 記録できない時は、試験の側が「記録が無い」で落ちる
  }
}
process.exit(0);
"#;

#[derive(Clone, Copy, PartialEq)]
enum Manifest {
    /// 写しにだけ 6.2 の前提の宣言を足す（製品ではない）。
    Declared,
    /// 製品の manifest のまま。
    Product,
}

fn sha_hex(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// 実 node の binary。PATH の `node` が版管理の shim（shell script）の事が在り、script は
/// shebang の解釈器に使えないので、`process.execPath` で実体へ解決する。
fn real_node() -> PathBuf {
    let found = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|d| d.join("node"))
        .find(|p| p.is_absolute() && p.is_file())
        .expect("node が PATH に無い");
    let out = std::process::Command::new(&found)
        .args(["-e", "process.stdout.write(process.execPath)"])
        .output()
        .expect("node を起動できない");
    assert!(out.status.success(), "node の execPath を取れない: {out:?}");
    let p = PathBuf::from(String::from_utf8(out.stdout).unwrap().trim());
    assert!(
        p.is_absolute() && p.is_file(),
        "node の実体が無い: {}",
        p.display()
    );
    p
}

fn product_manifest() -> Value {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../commands/.manifest/toolconfig.json");
    serde_json::from_str(&fs::read_to_string(p).unwrap()).unwrap()
}

/// manifest の `npm publish` の葉。
fn npm_publish_mut(config: &mut Value) -> &mut Value {
    config["commands"]
        .as_array_mut()
        .expect("commands")
        .iter_mut()
        .find(|c| c["name"] == "npm")
        .expect("manifest に npm が無い")["subcommands"]
        .as_array_mut()
        .expect("npm の subcommands")
        .iter_mut()
        .find(|c| c["name"] == "publish")
        .expect("manifest に npm publish が無い")
}

fn write_exec(path: &Path, node: &Path, body: &str) {
    fs::write(path, format!("#!{}\n{body}", node.display())).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

struct FixedPrepare {
    root: PathBuf,
    node: PathBuf,
}

impl Prepare for FixedPrepare {
    fn prepare(&self, _target: &ToolsetRef) -> anyhow::Result<Arc<PreparedToolset>> {
        Ok(Arc::new(PreparedToolset {
            key: "key-commands-165".into(),
            node: self.node.clone(),
            wrapper: self.root.join("wrapper/run.js"),
            config: ToolConfig::load(&self.root)?,
            package_root: self.root.clone(),
        }))
    }
}

struct Fx {
    _sb: Sandbox,
    url: String,
    runs: PathBuf,
    record: PathBuf,
    tmp: PathBuf,
    home: PathBuf,
    cred: PathBuf,
    /// sandbox の試験だけ、`$TMPDIR` の下に作る置き場（後で消す）。
    volatile: Option<PathBuf>,
    manager: Arc<CredentialManager>,
    pkg_a: PathBuf,
    pkg_b: PathBuf,
}

impl Drop for Fx {
    fn drop(&mut self) {
        if let Some(v) = &self.volatile {
            let _ = fs::remove_dir_all(v);
        }
    }
}

fn write_package(dir: &Path, name: &str) {
    fs::create_dir_all(dir).unwrap();
    fs::write(
        dir.join("package.json"),
        json!({ "name": name, "version": "1.0.0" }).to_string(),
    )
    .unwrap();
}

/// 隔離 fixture を作り、Server を立てる。
async fn start(name: &str, manifest: Manifest, sandboxed: bool) -> Fx {
    let sb = Sandbox::new(name);
    let runs = sb.dir("runs");
    let root = sb.root.canonicalize().unwrap_or(sb.root.clone());
    let runs = runs.canonicalize().unwrap_or(runs);
    let cred = root.join("credentials");
    fs::create_dir_all(&cred).unwrap();
    let node = real_node();

    // 実物の wrapper・commands の写し（#137 の結合試験と同じ組み方）
    let src = Path::new(env!("CARGO_MANIFEST_DIR"));
    let commands = src.join("../commands");
    assert!(
        commands.join("tools/npm/dist/main.mjs").is_file(),
        "npm の dist が無い。packages/commands を build してから実行する"
    );
    let pkg = root.join("pkg");
    common::copy_dir(&commands.join(".manifest"), &pkg.join(".manifest"));
    common::copy_dir(&commands.join("tools"), &pkg.join("tools"));
    fs::copy(commands.join("package.json"), pkg.join("package.json")).unwrap();
    common::copy_dir(&src.join("wrapper"), &pkg.join("wrapper"));
    fs::create_dir_all(pkg.join("dispatch")).unwrap();
    fs::copy(
        src.join("wrapper/dispatch.mjs"),
        pkg.join("dispatch/run.mjs"),
    )
    .unwrap();
    if manifest == Manifest::Declared {
        let path = pkg.join(".manifest/toolconfig.json");
        let mut config: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        npm_publish_mut(&mut config)["targetBinding"] = json!({ "credentialRef": "npm" });
        fs::write(&path, serde_json::to_string_pretty(&config).unwrap()).unwrap();
    }

    // 記録と一時の置き場。sandbox の時は、既定の write（$TMPDIR）の中に置く。
    let (base, volatile) = if sandboxed {
        let t = PathEnv::from_process().unwrap().tmpdir;
        let t = t.canonicalize().unwrap_or(t);
        let d = t.join(format!("t165-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        (d.clone(), Some(d))
    } else {
        (root.clone(), None)
    };
    let record = base.join("record");
    let tmp = base.join("tmp");
    let home = root.join("home");
    let bin = root.join("bin");
    let work = root.join("work");
    for d in [&record, &tmp, &home, &bin, &work] {
        fs::create_dir_all(d).unwrap();
    }
    // host の認証（偽）。葉・npm がこれらへ fallback しない事を確かめるため、どの試験でも置く。
    fs::write(
        home.join(".npmrc"),
        format!("//registry.npmjs.org/:_authToken={HOST_FILE_TOKEN}\n"),
    )
    .unwrap();
    write_exec(&bin.join("npm"), &node, FAKE_NPM_JS);
    // wrapper は葉の cli.mjs（`#!/usr/bin/env node`）を直接起こすので、PATH に node が要る。
    // 実 node の dir（実 npm が在る）は入れず、実体への symlink だけを置く。
    let _ = fs::remove_file(bin.join("node"));
    std::os::unix::fs::symlink(&node, bin.join("node")).unwrap();
    let shim = root.join("node-shim");
    write_exec(&shim, &node, SHIM_JS);
    let mut env = json!({
        // 実 npm の dir は入れない（偽の npm だけが引ける）
        "PATH": format!("{}:/usr/bin:/bin", bin.display()),
        "HOME": home,
        "TMPDIR": tmp,
        "FAKE_RECORD": record,
        "NPM_TOKEN": HOST_ENV_TOKEN,
        "NODE_AUTH_TOKEN": HOST_NODE_AUTH,
        "npm_config_userconfig": home.join(".npmrc"),
    });
    if sandboxed {
        env["FAKE_PROBE_DIR"] = json!(cred);
    }
    fs::write(
        root.join("node-shim.json"),
        json!({ "node": node, "record": record, "env": env }).to_string(),
    )
    .unwrap();

    let pkg_a = work.join("pkg-a");
    let pkg_b = work.join("pkg-b");
    write_package(&pkg_a, PKG_A);
    write_package(&pkg_b, PKG_B);

    let manager = Arc::new(CredentialManager::new(Some(cred.clone())));
    let shared = manager.clone();
    let (f_runs, f_cred) = (runs.clone(), cred.clone());
    let factory: RunnerFactory = Arc::new(move |p: &Arc<PreparedToolset>| {
        let mut r = Runner::new(p.clone(), f_runs.clone())
            .with_credentials(manager.clone(), Some(f_cred.clone()));
        if sandboxed {
            let mech = Mechanism::detect()?;
            let env = PathEnv::from_process()?;
            r = r.with_sandbox(Sbx::new(
                mech,
                env,
                &p.package_root,
                &f_runs,
                &p.config.tools,
            ));
        }
        Ok(r)
    });
    let server = ConnectionServer::new(
        Arc::new(FixedPrepare {
            root: pkg,
            node: shim,
        }),
        factory,
    );
    let bound = bind("127.0.0.1", 0).await.unwrap();
    let addr = bound.addr;
    tokio::spawn(async move {
        let _ = bound.run_connections(server).await;
    });
    Fx {
        _sb: sb,
        url: format!("http://{addr}/mcp?repo=acme@one"),
        runs,
        record,
        tmp,
        home,
        cred,
        volatile,
        manager: shared,
        pkg_a,
        pkg_b,
    }
}

/// 3.4 の型の合成の record。
fn npm_credential(target: &str, token: &str) -> Value {
    json!({
        "kind": "granular",
        "registry": NPMJS,
        "token": token,
        "targetType": "package",
        "targetName": target,
        "permission": "read-write",
        "expiresAt": EXPIRES,
    })
}

impl Fx {
    fn seed(&self, key: &str, command: &str, value: &Value) {
        assert!(
            self.manager
                .put(&ScopeId::Project(key.to_string()), command, value)
                .is_ok(),
            "合成の record を置けない（key={key} command={command}）"
        );
    }

    fn seed_npm(&self, key: &str, target: &str, token: &str) {
        self.seed(key, "npm", &npm_credential(target, token));
    }

    fn records(&self, prefix: &str, suffix: &str) -> Vec<Value> {
        let mut v = Vec::new();
        if let Ok(rd) = fs::read_dir(&self.record) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.starts_with(prefix)
                    && n.ends_with(suffix)
                    && let Ok(t) = fs::read_to_string(e.path())
                    && let Ok(j) = serde_json::from_str(&t)
                {
                    v.push(j);
                }
            }
        }
        v
    }

    /// 葉の process（wrapper）の起動の記録。
    fn leaves(&self) -> Vec<Value> {
        self.records("leaf-", ".json")
    }

    /// 偽の npm の起動の記録（全て）。
    fn npm_calls(&self) -> Vec<Value> {
        self.records("npm-", ".json")
    }

    fn clear_records(&self) {
        for e in fs::read_dir(&self.record).unwrap().flatten() {
            let _ = fs::remove_file(e.path());
        }
    }
}

async fn try_connect(url: &str, key: Option<&'static str>) -> Result<Client, String> {
    let mut headers = HashMap::new();
    if let Some(k) = key {
        headers.insert(
            http::HeaderName::from_static("x-superbash-project"),
            http::HeaderValue::from_static(k),
        );
    }
    let config =
        StreamableHttpClientTransportConfig::with_uri(url.to_string()).custom_headers(headers);
    ().serve(StreamableHttpClientTransport::from_config(config))
        .await
        .map_err(|e| e.to_string())
}

async fn connect(url: &str, key: Option<&'static str>) -> Client {
    try_connect(url, key)
        .await
        .unwrap_or_else(|e| panic!("initialize が通らない（key={key:?}）: {e}"))
}

/// 道具の呼出しの結果。protocol の誤りで返った時も、同じ形で持つ。
struct Out {
    error: bool,
    transport: bool,
    json: String,
    value: Value,
}

impl Out {
    fn code(&self) -> &str {
        self.value["structuredContent"]["code"]
            .as_str()
            .unwrap_or("")
    }

    fn exit_code(&self) -> Option<i64> {
        self.value["structuredContent"]["exit_code"].as_i64()
    }

    /// 葉が stdout に出した結果の JSON（`ok` を持つ object）。葉は整形した複数行で出すので、
    /// `{` で始まる行から末尾までを後ろの候補から順に parse する。
    fn leaf(&self) -> Option<Value> {
        let stdout = self.value["structuredContent"]["stdout"].as_str()?;
        let mut starts: Vec<usize> = Vec::new();
        let mut pos = 0;
        for l in stdout.split_inclusive('\n') {
            if l.starts_with('{') {
                starts.push(pos);
            }
            pos += l.len();
        }
        starts.into_iter().rev().find_map(|s| {
            let v: Value = serde_json::from_str(stdout[s..].trim()).ok()?;
            v.get("ok").is_some().then_some(v)
        })
    }
}

async fn tool(c: &Client, args: Value) -> Out {
    let Value::Object(m) = args else {
        panic!("args は object")
    };
    match c
        .call_tool(CallToolRequestParams::new("superbash-command").with_arguments(m))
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

async fn publish(c: &Client, target: &Path) -> Out {
    tool(
        c,
        json!({ "action": "execute", "name": "npm publish", "args": { "target": target } }),
    )
    .await
}

async fn publish_background(c: &Client, target: &Path) -> Out {
    tool(
        c,
        json!({
            "action": "execute",
            "name": "npm publish",
            "args": { "target": target },
            "run_in_background": true
        }),
    )
    .await
}

fn find_in_files(dir: &Path, needle: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(hit) = find_in_files(&p, needle) {
                return Some(hit);
            }
        } else if let Ok(bytes) = fs::read(&p)
            && String::from_utf8_lossy(&bytes).contains(needle)
        {
            return Some(p);
        }
    }
    None
}

const ALL_SECRETS: [&str; 6] = [
    TOKEN,
    TOKEN_KEY_2,
    TOKEN_OTHER_TOP,
    HOST_FILE_TOKEN,
    HOST_ENV_TOKEN,
    HOST_NODE_AUTH,
];

/// 秘密の露出の検出: 道具の結果・実行の記録（runs）・偽 npm と葉の記録・一時の置き場。
fn assert_no_leak(fx: &Fx, outs: &[&Out], what: &str) {
    for s in ALL_SECRETS {
        for o in outs {
            assert!(!o.json.contains(s), "{what}: 道具の結果に合成の値がある");
        }
        for dir in [&fx.runs, &fx.record, &fx.tmp] {
            if let Some(p) = find_in_files(dir, s) {
                panic!("{what}: file に合成の値がある: {}", p.display());
            }
        }
    }
}

/// 葉も npm も起きていない。
fn assert_nothing_started(fx: &Fx, what: &str) {
    let leaves = fx.leaves();
    assert!(leaves.is_empty(), "{what}: 葉が起きた: {leaves:?}");
    let npm = fx.npm_calls();
    assert!(npm.is_empty(), "{what}: npm が起きた: {npm:?}");
}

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
}

/// K-24: 葉の process の stdin は 1 行の JSON で、`credentials` の key は 3.4 の型と同じ。
fn assert_stdin(leaf: &Value, token: &str, target: &str, what: &str) {
    let s = &leaf["stdin"];
    assert!(
        s["kind"] == "fifo" || s["kind"] == "socket",
        "{what}: stdin が pipe でない: {leaf}"
    );
    assert_eq!(
        s["json"],
        json!(true),
        "{what}: stdin が JSON でない: {leaf}"
    );
    assert_eq!(
        s["newlines"],
        json!(1),
        "{what}: stdin が 1 行でない: {leaf}"
    );
    assert_eq!(s["endsWithNewline"], json!(true), "{what}: {leaf}");
    assert_eq!(
        s["topKeys"],
        json!(["credentialRef", "credentials"]),
        "{what}: {leaf}"
    );
    assert_eq!(s["credentialRef"], json!("npm"), "{what}: {leaf}");
    assert_eq!(
        s["credentialKeys"],
        json!([
            "expiresAt",
            "kind",
            "permission",
            "registry",
            "targetName",
            "targetType",
            "token"
        ]),
        "{what}: credentials の key が 3.4 の型と違う: {leaf}"
    );
    assert_eq!(
        s["fields"],
        json!({
            "kind": "granular",
            "registry": NPMJS,
            "targetType": "package",
            "targetName": target,
            "permission": "read-write",
            "expiresAt": EXPIRES,
        }),
        "{what}: {leaf}"
    );
    assert_eq!(
        s["tokenSha256"],
        json!(sha_hex(token)),
        "{what}: 渡った token が登録の値でない"
    );
    assert_eq!(
        leaf["credentialRootEnv"],
        json!([]),
        "{what}: 葉の env に保存の根がある: {leaf}"
    );
    assert_eq!(leaf["projectState"], json!("valid"), "{what}: {leaf}");
}

fn arg_after<'a>(args: &'a Value, flag: &str) -> Option<&'a str> {
    let a = args.as_array()?;
    let i = a.iter().position(|x| x.as_str() == Some(flag))?;
    a.get(i + 1)?.as_str()
}

/// 偽の npm が、登録の token だけで（host の認証を使わずに）ping 1 回・publish 1 回 起きた。
fn assert_npm_used(fx: &Fx, token: &str, target_dir: &Path, what: &str) {
    let all = fx.npm_calls();
    let pings = fx.records("npm-", ".ping.json");
    let pubs = fx.records("npm-", ".publish.json");
    assert_eq!(pings.len(), 1, "{what}: npm ping の回数: {all:?}");
    assert_eq!(pubs.len(), 1, "{what}: npm publish の回数: {all:?}");
    assert_eq!(
        all.len(),
        2,
        "{what}: npm の起動が ping・publish の他にある: {all:?}"
    );
    let host_rc = fx.home.join(".npmrc");
    for r in &all {
        let keys: Vec<String> = r["envKeys"]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| k.as_str().unwrap().to_lowercase())
            .collect();
        for banned in [
            "npm_token",
            "node_auth_token",
            "npm_config_userconfig",
            "superbash_credential_root",
        ] {
            assert!(
                !keys.iter().any(|k| k == banned),
                "{what}: npm の env に {banned} がある"
            );
        }
        assert_eq!(r["config"]["fromArg"], json!(true), "{what}: {r}");
        assert_ne!(
            r["config"]["path"].as_str(),
            host_rc.to_str(),
            "{what}: host の .npmrc を使った"
        );
        assert_eq!(
            arg_after(&r["args"], "--registry"),
            Some(NPMJS),
            "{what}: {r}"
        );
        let shas = r["config"]["tokenSha256"].as_array().unwrap();
        for host in [HOST_FILE_TOKEN, HOST_ENV_TOKEN, HOST_NODE_AUTH] {
            assert!(
                !shas.contains(&json!(sha_hex(host))),
                "{what}: npm の設定に host の認証がある"
            );
        }
    }
    // ping には token を渡さない
    assert_eq!(
        pings[0]["config"]["hasAuth"],
        json!(false),
        "{what}: {}",
        pings[0]
    );
    // publish は一時の設定 file（TMPDIR の下、所有者だけ）に、npmjs の token 1 項目だけ
    let p = &pubs[0];
    assert_eq!(
        p["config"]["exists"],
        json!(true),
        "{what}: 一時の設定 file が無い: {p}"
    );
    assert_eq!(
        p["config"]["authKeys"],
        json!(["//registry.npmjs.org/"]),
        "{what}: {p}"
    );
    assert_eq!(
        p["config"]["tokenSha256"],
        json!([sha_hex(token)]),
        "{what}: {p}"
    );
    assert_eq!(p["config"]["fileMode"], json!(0o600), "{what}: {p}");
    let rc = PathBuf::from(p["config"]["path"].as_str().unwrap());
    assert!(
        rc.starts_with(&fx.tmp),
        "{what}: 一時の設定 file が TMPDIR の下でない: {}",
        rc.display()
    );
    assert_eq!(
        p["args"][1].as_str(),
        target_dir.to_str(),
        "{what}: publish の対象: {p}"
    );
}

/// 同期の実行が成功し、葉が stdin を受け、合成の publish が登録の token で行われた。
fn assert_published(fx: &Fx, o: &Out, token: &str, name: &str, dir: &Path, what: &str) {
    assert!(!o.transport, "{what}: protocol の誤り: {}", o.json);
    let leaf_out = o
        .leaf()
        .unwrap_or_else(|| panic!("{what}: 葉の結果が無い: {}", o.json));
    assert_eq!(leaf_out["ok"], json!(true), "{what}: {}", o.json);
    assert_eq!(leaf_out["name"], json!(name), "{what}: {}", o.json);
    assert_eq!(leaf_out["registry"], json!(NPMJS), "{what}: {}", o.json);
    assert_eq!(o.exit_code(), Some(0), "{what}: {}", o.json);
    assert!(!o.error, "{what}: {}", o.json);
    let leaves = fx.leaves();
    assert_eq!(leaves.len(), 1, "{what}: 葉の起動の回数: {leaves:?}");
    assert_stdin(&leaves[0], token, name, what);
    assert_npm_used(fx, token, dir, what);
    assert_no_leak(fx, &[o], what);
}

// ---------- T1: 製品の宣言（製品に宣言が無い間は Red） ----------

/// T1: 製品の manifest の `npm publish` に、6.2 の前提の宣言 `targetBinding: {credentialRef: "npm"}` が在る。
#[test]
fn t1_product_manifest_declares_npm_target_binding() {
    let mut m = product_manifest();
    let leaf = npm_publish_mut(&mut m);
    assert_eq!(
        leaf["targetBinding"]["credentialRef"],
        json!("npm"),
        "製品の manifest の npm publish に targetBinding.credentialRef = npm が無い（targetBinding: {}）",
        leaf["targetBinding"]
    );
}

/// T1: 製品の manifest のまま、登録済みの資格情報で publish が成功する（K-24 と同じ期待）。
#[tokio::test]
async fn t1_product_manifest_as_is_delivers_registered_credential() {
    let fx = start("t165-product", Manifest::Product, false).await;
    fx.seed_npm(KEY_1, PKG_A, TOKEN);
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_published(&fx, &o, TOKEN, PKG_A, &fx.pkg_a, "製品の manifest のまま");
}

// ---------- T2: K-24・K-25・K-22b ----------

/// K-24: 登録の後に実行。葉の stdin に 1 行の JSON、合成の publish が成功する。
#[tokio::test]
async fn k24_registered_execute_passes_one_line_json_and_publishes() {
    let fx = start("t165-k24", Manifest::Declared, false).await;
    fx.seed_npm(KEY_1, PKG_A, TOKEN);
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_published(&fx, &o, TOKEN, PKG_A, &fx.pkg_a, "K-24");
}

/// K-25: background の実行でも、K-24 と同じ stdin が葉へ渡り、合成の publish が行われる。
#[tokio::test]
async fn k25_background_execute_passes_the_same_stdin() {
    let fx = start("t165-k25", Manifest::Declared, false).await;
    fx.seed_npm(KEY_1, PKG_A, TOKEN);
    let c = connect(&fx.url, Some(KEY_1)).await;
    let started = publish_background(&c, &fx.pkg_a).await;
    assert!(
        !started.transport && !started.error,
        "K-25: background の起動が誤りになった: {}",
        started.json
    );
    assert!(
        !started.value["structuredContent"]["id"].is_null(),
        "K-25: 起動の結果に id が無い: {}",
        started.json
    );
    let sc = &started.value["structuredContent"];
    let id = sc["id"].as_str().unwrap().to_string();
    let status_path = PathBuf::from(
        sc["status_path"]
            .as_str()
            .unwrap_or_else(|| panic!("K-25: status_path が無い: {}", started.json)),
    );
    let output_path = PathBuf::from(
        sc["output_path"]
            .as_str()
            .unwrap_or_else(|| panic!("K-25: output_path が無い: {}", started.json)),
    );
    // 既存の status file で終了を観測する（publish の記録や一時 dir の削除だけで成功と扱わない）
    let status: Value = common::wait_for(
        "K-25: background の終了",
        Duration::from_secs(60),
        || {
            let s: Value = serde_json::from_str(&fs::read_to_string(&status_path).ok()?).ok()?;
            (s["state"] != "running").then_some(s)
        },
    )
    .await;
    assert_eq!(status["state"], json!("exited"), "K-25: {status}");
    assert_eq!(status["exit_code"], json!(0), "K-25: {status}");
    // 終了の時点で、葉の後始末（一時の設定の dir の削除）は済んでいる
    let left = fs::read_dir(&fx.tmp).unwrap().count();
    assert_eq!(left, 0, "K-25: 一時の設定の dir が残っている");
    let leaves = fx.leaves();
    assert_eq!(leaves.len(), 1, "K-25: 葉の起動の回数: {leaves:?}");
    assert_stdin(&leaves[0], TOKEN, PKG_A, "K-25");
    assert_npm_used(&fx, TOKEN, &fx.pkg_a, "K-25");
    // 出力の非露出: output file・status file・read_background の結果に合成の値が無い
    let output = fs::read_to_string(&output_path)
        .unwrap_or_else(|e| panic!("K-25: output file を読めない: {e}"));
    let status_text = fs::read_to_string(&status_path).unwrap();
    for s in ALL_SECRETS {
        assert!(!output.contains(s), "K-25: output file に合成の値がある");
        assert!(
            !status_text.contains(s),
            "K-25: status file に合成の値がある"
        );
    }
    let read = tool(&c, json!({ "action": "read_background", "job_id": id })).await;
    assert!(
        !read.transport && !read.error,
        "K-25: read_background が誤りになった"
    );
    let rsc = &read.value["structuredContent"];
    assert_eq!(rsc["state"], json!("exited"), "K-25: read_background");
    assert_eq!(rsc["exit_code"], json!(0), "K-25: read_background");
    assert_no_leak(&fx, &[&started, &read], "K-25");
}

/// K-22b: 同じ接続元キーの、別の MCP セッション（別の initialize）でも、同じ資格情報を受け取る。
#[tokio::test]
async fn k22b_same_key_other_session_receives_the_same_credential() {
    let fx = start("t165-k22b", Manifest::Declared, false).await;
    fx.seed_npm(KEY_1, PKG_A, TOKEN);
    let first = connect(&fx.url, Some(KEY_1)).await;
    let o1 = publish(&first, &fx.pkg_a).await;
    assert_published(
        &fx,
        &o1,
        TOKEN,
        PKG_A,
        &fx.pkg_a,
        "K-22b（1 つ目のセッション）",
    );
    fx.clear_records();
    let second = connect(&fx.url, Some(KEY_1)).await;
    let o2 = publish(&second, &fx.pkg_a).await;
    assert_published(
        &fx,
        &o2,
        TOKEN,
        PKG_A,
        &fx.pkg_a,
        "K-22b（2 つ目のセッション）",
    );
}

// ---------- T3: K-20・K-21・K-22・K-22c・K-22d・K-26 ----------

/// K-20: 未登録で実行（host に npm login の状態が在る）。`not_registered`。葉も npm も起きない。
#[tokio::test]
async fn k20_unregistered_is_refused_without_host_fallback() {
    let fx = start("t165-k20", Manifest::Declared, false).await;
    assert!(fx.home.join(".npmrc").is_file());
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_code(&o, "not_registered", "K-20");
    assert_nothing_started(&fx, "K-20");
    assert_no_leak(&fx, &[&o], "K-20");
}

/// K-21: package a の資格情報で package b を publish。葉が起きて stdin を受け、終了 code 1 で断る。
/// npm は起動しない。Server の `not_registered` ではない。
#[tokio::test]
async fn k21_other_package_is_refused_by_the_leaf_without_npm() {
    let fx = start("t165-k21", Manifest::Declared, false).await;
    fx.seed_npm(KEY_1, PKG_A, TOKEN);
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_b).await;
    assert!(!o.transport, "K-21: protocol の誤り: {}", o.json);
    assert_ne!(o.code(), "not_registered", "K-21: {}", o.json);
    assert_eq!(o.exit_code(), Some(1), "K-21: 葉の終了 code: {}", o.json);
    let leaf_out = o
        .leaf()
        .unwrap_or_else(|| panic!("K-21: 葉の結果（既存の失敗の形）が無い: {}", o.json));
    assert_eq!(leaf_out["ok"], json!(false), "K-21: {}", o.json);
    assert!(leaf_out["error"].is_string(), "K-21: {}", o.json);
    let leaves = fx.leaves();
    assert_eq!(leaves.len(), 1, "K-21: 葉の起動の回数: {leaves:?}");
    assert_stdin(&leaves[0], TOKEN, PKG_A, "K-21");
    let npm = fx.npm_calls();
    assert!(npm.is_empty(), "K-21: npm が起きた: {npm:?}");
    assert_no_leak(&fx, &[&o], "K-21");
}

/// K-22: 別の接続元キーの登録だけがある。`not_registered`。他のキーの資格情報は渡らない。
#[tokio::test]
async fn k22_other_origin_key_is_not_supplied() {
    let fx = start("t165-k22", Manifest::Declared, false).await;
    fx.seed_npm(KEY_2, PKG_A, TOKEN_KEY_2);
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_code(&o, "not_registered", "K-22");
    assert_nothing_started(&fx, "K-22");
    assert_no_leak(&fx, &[&o], "K-22");
}

/// K-22c: 同じ接続元キーに、別のトップレベルの command（gitea・github）の登録だけがある。
/// その値は npm の葉へ渡らない。npm は起動しない。
/// 保存の軸は接続元キーと最上位 command 名（#96）なので、`not_registered`。葉も起きない。
#[tokio::test]
async fn k22c_other_top_command_credential_is_not_supplied() {
    let fx = start("t165-k22c", Manifest::Declared, false).await;
    // 値が渡れば葉の検査を通る形（npm の型）で置く。command 名だけが違う。
    for top in ["gitea", "github"] {
        fx.seed(KEY_1, top, &npm_credential(PKG_A, TOKEN_OTHER_TOP));
    }
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_code(&o, "not_registered", "K-22c");
    assert_nothing_started(&fx, "K-22c");
    assert_no_leak(&fx, &[&o], "K-22c");
}

/// K-22d: header が無い。`scope_unbound`。葉は起きない（登録が在っても fallback しない）。
#[tokio::test]
async fn k22d_missing_header_is_scope_unbound() {
    let fx = start("t165-k22d-missing", Manifest::Declared, false).await;
    fx.seed_npm(KEY_1, PKG_A, TOKEN);
    let c = connect(&fx.url, None).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_code(&o, "scope_unbound", "K-22d（header 無し）");
    assert_nothing_started(&fx, "K-22d（header 無し）");
    assert_no_leak(&fx, &[&o], "K-22d（header 無し）");
}

/// K-22d: header が型に合わない。`scope_invalid`。葉は起きない。
#[tokio::test]
async fn k22d_invalid_header_is_scope_invalid() {
    let fx = start("t165-k22d-invalid", Manifest::Declared, false).await;
    fx.seed_npm(KEY_1, PKG_A, TOKEN);
    // 先頭が英数字でない
    let c = connect(&fx.url, Some("-proj-k1")).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_code(&o, "scope_invalid", "K-22d（header 不正）");
    assert_nothing_started(&fx, "K-22d（header 不正）");
    assert_no_leak(&fx, &[&o], "K-22d（header 不正）");
}

/// K-26: `--sandbox` で実行。葉の env に `SUPERBASH_CREDENTIAL_ROOT` が無い。葉の側の process は
/// 保存の根へ書けない。一時の設定 file は作れる。仕組みが使えない時は skip。
#[tokio::test]
async fn k26_sandbox_hides_the_root_and_allows_the_temporary_config() {
    if let Err(e) = Mechanism::detect().and_then(|m| m.probe().map(|()| m)) {
        eprintln!("SKIP: sandbox が使えない: {e:#}");
        return;
    }
    let fx = start("t165-k26", Manifest::Declared, true).await;
    // 前提: 保存の根が既定の write（一時の dir）の中だと、書込の拒否を確かめられない
    let env_tmp = PathEnv::from_process().unwrap().tmpdir;
    for t in [env_tmp, PathBuf::from("/tmp"), PathBuf::from("/var/tmp")] {
        let t = t.canonicalize().unwrap_or(t);
        assert!(
            !fx.cred.starts_with(&t),
            "保存の根 {} が {} の中",
            fx.cred.display(),
            t.display()
        );
    }
    fx.seed_npm(KEY_1, PKG_A, TOKEN);
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    // 成功・stdin・一時の設定 file（TMPDIR の下に作れて、npm が読めた）・env に保存の根が無い事
    assert_published(&fx, &o, TOKEN, PKG_A, &fx.pkg_a, "K-26");
    let leaves = fx.leaves();
    assert_eq!(
        leaves[0]["sandbox"],
        json!(true),
        "K-26: sandbox の実行でない: {leaves:?}"
    );
    // 保存の根へは書けない（葉と同じ sandbox の中の process からの試み）
    for r in fx.npm_calls() {
        eprintln!(
            "K-26: 実行（SKIP でない）。leaf.sandbox={} npm.kind={} probe={}",
            leaves[0]["sandbox"], r["kind"], r["probe"]
        );
        assert_eq!(
            r["probe"]["wrote"],
            json!(false),
            "K-26: sandbox の中から保存の根へ書けた: {}",
            r["probe"]
        );
    }
    let stray: Vec<_> = fs::read_dir(&fx.cred)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("probe-"))
        .collect();
    assert!(
        stray.is_empty(),
        "K-26: 保存の根に file が出来た: {stray:?}"
    );
}
