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
// 保存の根への write・list の試みは、ここではしない。この script は sandbox の外で動く（sandbox の内側は、
// wrapper が prefix を付けて起こした葉だけ）。試みは `LEAF_PROBE_MJS` が葉の process の中でする。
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

/// sandbox の内側の葉に被せる観測（K-26。Board bb-j4dnhx）。`start(.., sandboxed = true)` の時だけ、写しの
/// `dispatch/run.mjs`（wrapper が sandbox の prefix を付けて起こす program）の位置に置く。製品の振り分けの
/// file は写しの `dispatch/run-product.mjs` に在り、観測の後に同じ process の中で import する（argv・stdin・
/// 終了 code は製品のまま）。中継の script（`SHIM_JS`）は sandbox の外なので、保存の根への write・list の
/// 試みはここでする。製品の file は変えない。
const LEAF_PROBE_MJS: &str = r#"import fs from 'node:fs';
import path from 'node:path';
const env = process.env;
if (env.FAKE_PROBE_DIR && env.FAKE_RECORD) {
  const root = env.FAKE_PROBE_DIR;
  const rec = {
    root,
    tool: process.argv[2] === undefined ? null : process.argv[2],
    probe: { wrote: false, listed: false },
    control: { listedParent: false },
  };
  try {
    fs.writeFileSync(path.join(root, 'probe-' + process.pid), 'x');
    rec.probe.wrote = true;
  } catch (e) {
    rec.probe.writeError = (e && e.code) || 'error';
  }
  try {
    fs.readdirSync(root);
    rec.probe.listed = true;
  } catch (e) {
    rec.probe.listError = (e && e.code) || 'error';
  }
  // 対照: 保存の根の親は読める（list の失敗が、path の誤りでなく保存の根への拒否である事）
  try {
    fs.readdirSync(path.dirname(root));
    rec.control.listedParent = true;
  } catch (e) {
    rec.control.listParentError = (e && e.code) || 'error';
  }
  try {
    fs.writeFileSync(path.join(env.FAKE_RECORD, 'sandboxed-' + process.pid + '.json'), JSON.stringify(rec));
  } catch {
    // 記録できない時は、試験の側が「記録が無い」で落ちる
  }
}
await import('./run-product.mjs');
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
    if sandboxed {
        // sandbox の内側で動くのは、wrapper が prefix を付けて起こす `dispatch/run.mjs` だけ。
        // 写しの中でだけ、その位置に観測を置き、製品の振り分けの file は隣へ移して import させる。
        fs::rename(
            pkg.join("dispatch/run.mjs"),
            pkg.join("dispatch/run-product.mjs"),
        )
        .unwrap();
        write_exec(&pkg.join("dispatch/run.mjs"), &node, LEAF_PROBE_MJS);
    }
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

    /// sandbox の内側の葉の process（`LEAF_PROBE_MJS`）の記録。
    fn sandboxed(&self) -> Vec<Value> {
        self.records("sandboxed-", ".json")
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

/// 同期の実行が成功し、葉が stdin を受け、葉が登録先へ直接 publish した（Board bb-d623tk）。
/// 旧 `assert_published` の、旧外部 CLI（偽 npm の起動・一時の設定 file）と旧資格形式（granular＋npmjs）を
/// 前提にした期待だけを変えた物。結果の契約・stdin・host の認証を使わない事・非露出は保つ。
fn assert_published_direct(
    fx: &Fx,
    reg: &Registry,
    host: &Registry,
    o: &Out,
    token: &str,
    what: &str,
) {
    assert!(!o.transport, "{what}: protocol の誤り: {}", o.json);
    let leaf_out = o
        .leaf()
        .unwrap_or_else(|| panic!("{what}: 葉の結果が無い: {}", o.json));
    assert_eq!(leaf_out["ok"], json!(true), "{what}: {}", o.json);
    assert_eq!(leaf_out["name"], json!(PKG_A), "{what}: {}", o.json);
    // 確定仕様 14.1: 結果の registry は明示の `--registry` の値。無ければ null
    assert_eq!(leaf_out["registry"], Value::Null, "{what}: {}", o.json);
    assert_eq!(o.exit_code(), Some(0), "{what}: {}", o.json);
    assert!(!o.error, "{what}: {}", o.json);
    // 葉の起動は 1 回、stdin は 1 行の JSON（登録の値）
    assert_leaf_received_private(fx, reg, token, what);
    // 登録先へ ping 1 件と登録の token の PUT 1 件だけ。host の設定の受け口 0 件。PATH の合成の npm 0 件
    assert_direct_publish(fx, reg, host, token, what);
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
    let reg = start_registry_with(true);
    let host = start_registry_with(true);
    let fx = start("t165-product", Manifest::Product, false).await;
    point_host_registry_at(&fx, &host);
    fx.seed(KEY_1, "npm", &private_registry_credential(&reg, TOKEN));
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_published_direct(&fx, &reg, &host, &o, TOKEN, "製品の manifest のまま");
}

// ---------- T2: K-24・K-25・K-22b ----------

/// K-24: 登録の後に実行。葉の stdin に 1 行の JSON、合成の publish が成功する。
#[tokio::test]
async fn k24_registered_execute_passes_one_line_json_and_publishes() {
    let reg = start_registry_with(true);
    let host = start_registry_with(true);
    let fx = start("t165-k24", Manifest::Declared, false).await;
    point_host_registry_at(&fx, &host);
    fx.seed(KEY_1, "npm", &private_registry_credential(&reg, TOKEN));
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_published_direct(&fx, &reg, &host, &o, TOKEN, "K-24");
}

/// K-25: background の実行でも、K-24 と同じ stdin が葉へ渡り、合成の publish が行われる。
#[tokio::test]
async fn k25_background_execute_passes_the_same_stdin() {
    let reg = start_registry_with(true);
    let host = start_registry_with(true);
    let fx = start("t165-k25", Manifest::Declared, false).await;
    point_host_registry_at(&fx, &host);
    fx.seed(KEY_1, "npm", &private_registry_credential(&reg, TOKEN));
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
    // 終了の時点で、一時の置き場（TMPDIR）に葉の file は残っていない
    let left = fs::read_dir(&fx.tmp).unwrap().count();
    assert_eq!(left, 0, "K-25: 一時の置き場に file が残っている");
    let leaves = fx.leaves();
    assert_eq!(leaves.len(), 1, "K-25: 葉の起動の回数: {leaves:?}");
    assert_leaf_received_private(&fx, &reg, TOKEN, "K-25");
    assert_direct_publish(&fx, &reg, &host, TOKEN, "K-25");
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
    let reg = start_registry_with(true);
    let host = start_registry_with(true);
    let fx = start("t165-k22b", Manifest::Declared, false).await;
    point_host_registry_at(&fx, &host);
    fx.seed(KEY_1, "npm", &private_registry_credential(&reg, TOKEN));
    let first = connect(&fx.url, Some(KEY_1)).await;
    let o1 = publish(&first, &fx.pkg_a).await;
    assert_published_direct(&fx, &reg, &host, &o1, TOKEN, "K-22b（1 つ目のセッション）");
    fx.clear_records();
    reg.seen.lock().unwrap().clear();
    let second = connect(&fx.url, Some(KEY_1)).await;
    let o2 = publish(&second, &fx.pkg_a).await;
    assert_published_direct(&fx, &reg, &host, &o2, TOKEN, "K-22b（2 つ目のセッション）");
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
/// 保存の根へ書けない。仕組みが使えない時は skip。
/// 「一時の設定 file は作れる（U-3）」は旧外部 CLI に固有の期待なので見ない（Board bb-u807ik）。
/// 試験の名前は PR #167 との対応のために変えていない。資格情報を含む一時の設定 file が出来ない事は
/// `assert_direct_publish` で見る。
#[tokio::test]
async fn k26_sandbox_hides_the_root_and_allows_the_temporary_config() {
    if let Err(e) = Mechanism::detect().and_then(|m| m.probe().map(|()| m)) {
        eprintln!("SKIP: sandbox が使えない: {e:#}");
        return;
    }
    let reg = start_registry_with(true);
    let host = start_registry_with(true);
    let fx = start("t165-k26", Manifest::Declared, true).await;
    point_host_registry_at(&fx, &host);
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
    fx.seed(KEY_1, "npm", &private_registry_credential(&reg, TOKEN));
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    // 成功・stdin・登録先への直接の request・env に保存の根が無い事
    assert_published_direct(&fx, &reg, &host, &o, TOKEN, "K-26");
    let leaves = fx.leaves();
    assert_eq!(
        leaves[0]["sandbox"],
        json!(true),
        "K-26: sandbox の実行でない: {leaves:?}"
    );
    // 保存の根へは書けず、一覧も出来ない。試みるのは sandbox の内側の葉の process（wrapper が prefix を付けて
    // 起こした `dispatch/run.mjs` = `LEAF_PROBE_MJS`）。bb-d623tk で中継の script へ移した観測は sandbox の
    // 外だったので、実 sandbox の内側へ移した（Board bb-j4dnhx）。中継の script は、もう試みない。
    assert!(
        leaves[0]["probe"].is_null(),
        "K-26: sandbox の外の中継の script が保存の根を試した: {leaves:?}"
    );
    let inner = fx.sandboxed();
    eprintln!(
        "K-26: 実行（SKIP でない）。leaf.sandbox={} inner={inner:?}",
        leaves[0]["sandbox"]
    );
    assert_eq!(
        inner.len(),
        1,
        "K-26: sandbox の内側の葉の記録が 1 件でない: {inner:?}"
    );
    let probe = &inner[0]["probe"];
    assert!(
        probe.is_object(),
        "K-26: 保存の根への書込の試みの記録が無い: {inner:?}"
    );
    assert_eq!(
        inner[0]["root"],
        json!(fx.cred),
        "K-26: 試した path が保存の根でない: {inner:?}"
    );
    assert_eq!(
        probe["wrote"],
        json!(false),
        "K-26: sandbox の中から保存の根へ書けた: {probe}"
    );
    assert_eq!(
        probe["listed"],
        json!(false),
        "K-26: sandbox の中から保存の根を一覧できた: {probe}"
    );
    // 失敗の理由が拒否である事（path が無い等の別の失敗を、拒否と数えない）
    let denied = |v: &Value| v.as_str().is_some_and(|c| c == "EPERM" || c == "EACCES");
    assert!(
        denied(&probe["writeError"]),
        "K-26: 保存の根への書込の失敗が拒否でない: {probe}"
    );
    assert!(
        denied(&probe["listError"]),
        "K-26: 保存の根の一覧の失敗が拒否でない: {probe}"
    );
    // 対照: 保存の根の親は、同じ process から一覧できる
    assert_eq!(
        inner[0]["control"]["listedParent"],
        json!(true),
        "K-26: 対照（保存の根の親の一覧）が出来ない: {inner:?}"
    );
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

// ---------- #165 の更新の準備（Board bb-1c72dr）: 合成の registry と、npm の観測に依らない判定 ----------
//
// ここから下の `u165_*` は、偽 npm の argv・設定 file の観測（`assert_npm_used`）を判定に使わない。
// 上の既存の試験と assert は、この節を足した時点では変えていない（後の Board bb-d623tk で、旧 5 件の期待を直接 API へ変えた）。
// - `start_registry` は loopback の受け口で、届いた request を記録するだけ。応答の表は未確定
//   （#101・#106 の確定待ち）なので、どの request にも 500 と空の JSON を返し、応答に依る期待は置かない。
// - 拒否の系（K-20・K-22・K-22c・K-22d）は、識別子・葉 0・受け口への request 0・非露出で判定する。
//   今の葉は registry へ直接は繋がない（npm を子 process で起こす）ので、「request 0」は葉の直接 API の
//   実装（#111）の後に意味を持つ。今は、Server 自身と fallback の経路が受け口へ繋がない事だけを見ている。
// - 成功の系（K-24・K-22b・K-25・K-26）は、既決の部分（stdin の受渡し・接続元キー・background・sandbox）
//   だけを見る。publish の成否・registry への request の形・葉の終了 code は見ない。
// - manifest は `Manifest::Declared`（写しにだけ宣言を足した試験専用）。製品の manifest の不足は
//   `t1_*` の 2 件が Red で示す。

/// 合成の registry へ届いた request。head は小文字にしてある。
#[derive(Clone, Debug)]
struct Seen {
    method: String,
    path: String,
    head: String,
    body: String,
}

struct Registry {
    url: String,
    addr: std::net::SocketAddr,
    seen: Arc<std::sync::Mutex<Vec<Seen>>>,
}

impl Registry {
    fn requests(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }
}

/// 合成の registry（loopback）。request を記録するだけで、どの request にも 500 と空の JSON を返す。
fn start_registry() -> Registry {
    start_registry_with(false)
}

/// `answer_ok` の時だけ、確定仕様 14.12（C-3）の合成の応答を返す: `GET …/-/ping` に 200、PUT に 201、
/// 他は 404。本文はどれも空の JSON。`false` の時は、どの request にも 500 を返す。
fn start_registry_with(answer_ok: bool) -> Registry {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let seen: Arc<std::sync::Mutex<Vec<Seen>>> = Arc::new(std::sync::Mutex::new(Vec::new()));
    let record = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { continue };
            let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            let head_end = loop {
                if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    break Some(i + 4);
                }
                match s.read(&mut chunk) {
                    Ok(0) | Err(_) => break None,
                    Ok(n) => buf.extend_from_slice(&chunk[..n]),
                }
            };
            let Some(head_end) = head_end else { continue };
            let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
            let lower = head.to_lowercase();
            let len: usize = lower
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0);
            while buf.len() < head_end + len {
                match s.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => buf.extend_from_slice(&chunk[..n]),
                }
            }
            let body = String::from_utf8_lossy(&buf[head_end..]).to_string();
            let mut first = head.lines().next().unwrap_or("").split(' ');
            let method = first.next().unwrap_or("").to_string();
            let target = first.next().unwrap_or("");
            let path = target.split('?').next().unwrap_or("").to_string();
            let status = if !answer_ok {
                "500 Internal Server Error"
            } else if method == "GET" && path.ends_with("/-/ping") {
                "200 OK"
            } else if method == "PUT" {
                "201 Created"
            } else {
                "404 Not Found"
            };
            record.lock().unwrap().push(Seen {
                method,
                path,
                head: lower,
                body,
            });
            let _ = s.write_all(
                format!(
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{{}}"
                )
                .as_bytes(),
            );
        }
    });
    Registry {
        url: format!("http://{addr}"),
        addr,
        seen,
    }
}

/// 3.4 の型の合成の record で、registry だけを合成の受け口にした物。拒否の系の保存にだけ使う
/// （葉へ渡らない事を見る record。渡って使われれば、受け口に request が残る）。
fn npm_credential_at(reg: &Registry, target: &str, token: &str) -> Value {
    let mut v = npm_credential(target, token);
    v["registry"] = json!(format!("{}/", reg.url));
    v
}

/// host の設定（偽）の registry を合成の受け口へ向ける。host の設定へ fallback する経路が在れば、
/// 受け口に request が残る。
fn point_host_registry_at(fx: &Fx, reg: &Registry) {
    let rc = fx.home.join(".npmrc");
    let mut text = fs::read_to_string(&rc).unwrap();
    text.push_str(&format!(
        "registry={}/\n//{}/:_authToken={HOST_FILE_TOKEN}\n",
        reg.url, reg.addr
    ));
    fs::write(&rc, text).unwrap();
}

/// 拒否の確定条件: 識別子・葉 0・PATH の合成の npm 0・受け口への request 0・一時の置き場が空・非露出。
fn assert_refused_before_leaf(fx: &Fx, reg: &Registry, o: &Out, code: &str, what: &str) {
    assert_code(o, code, what);
    let leaves = fx.leaves();
    assert!(leaves.is_empty(), "{what}: 葉が起きた: {leaves:?}");
    let npm = fx.npm_calls();
    assert!(
        npm.is_empty(),
        "{what}: PATH の合成の npm が起きた: {npm:?}"
    );
    // head・body は出さない（値が載り得る）。method と path だけを示す。
    let seen: Vec<String> = reg
        .requests()
        .iter()
        .map(|s| format!("{} {}", s.method, s.path))
        .collect();
    assert!(
        seen.is_empty(),
        "{what}: 合成の registry に request が届いた: {seen:?}"
    );
    let left = fs::read_dir(&fx.tmp).unwrap().count();
    assert_eq!(left, 0, "{what}: 一時の置き場に file が出来た");
    assert_no_leak(fx, &[o], what);
}

/// 葉が 1 回だけ起き、stdin に登録の値が 1 行の JSON で渡った（npm・registry・publish の成否は見ない）。
fn assert_leaf_received(fx: &Fx, token: &str, target: &str, what: &str) -> Value {
    let leaves = fx.leaves();
    assert_eq!(leaves.len(), 1, "{what}: 葉の起動の回数: {leaves:?}");
    assert_stdin(&leaves[0], token, target, what);
    leaves[0].clone()
}

/// 受け口の自己確認: 届いた request が記録される（「request 0」の判定が空振りでない事）。応答の中身は見ない。
#[test]
fn u165_registry_fixture_records_requests() {
    use std::io::{Read, Write};
    let reg = start_registry();
    assert!(reg.requests().is_empty());
    let mut s = std::net::TcpStream::connect(reg.addr).unwrap();
    let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
    let body = "{\"probe\":1}";
    s.write_all(
        format!(
            "PUT /t165-probe?x=1 HTTP/1.1\r\nHost: {}\r\nX-T165-Probe: yes\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            reg.addr,
            body.len()
        )
        .as_bytes(),
    )
    .unwrap();
    let mut answer = Vec::new();
    let _ = s.read_to_end(&mut answer);
    let seen = reg.requests();
    assert_eq!(seen.len(), 1, "記録の件数: {seen:?}");
    assert_eq!(seen[0].method, "PUT");
    assert_eq!(seen[0].path, "/t165-probe");
    assert!(seen[0].head.contains("x-t165-probe: yes"), "{seen:?}");
    assert_eq!(seen[0].body, body);
}

/// K-20（更新）: 未登録。host の設定は合成の受け口を指す。`not_registered`、葉 0、request 0、非露出。
#[tokio::test]
async fn u165_k20_unregistered_reaches_neither_leaf_nor_registry() {
    let reg = start_registry();
    let fx = start("u165-k20", Manifest::Declared, false).await;
    point_host_registry_at(&fx, &reg);
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_refused_before_leaf(&fx, &reg, &o, "not_registered", "K-20（更新）");
}

/// K-22（更新）: 別の接続元キーの登録だけがある。`not_registered`、葉 0、request 0、非露出。
#[tokio::test]
async fn u165_k22_other_origin_key_reaches_neither_leaf_nor_registry() {
    let reg = start_registry();
    let fx = start("u165-k22", Manifest::Declared, false).await;
    point_host_registry_at(&fx, &reg);
    fx.seed(KEY_2, "npm", &npm_credential_at(&reg, PKG_A, TOKEN_KEY_2));
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_refused_before_leaf(&fx, &reg, &o, "not_registered", "K-22（更新）");
}

/// K-22c（更新）: 同じ接続元キーに、別の最上位 command（gitea・github）の登録だけがある。
/// `not_registered`、葉 0、request 0、非露出。
#[tokio::test]
async fn u165_k22c_other_top_command_reaches_neither_leaf_nor_registry() {
    let reg = start_registry();
    let fx = start("u165-k22c", Manifest::Declared, false).await;
    point_host_registry_at(&fx, &reg);
    for top in ["gitea", "github"] {
        fx.seed(KEY_1, top, &npm_credential_at(&reg, PKG_A, TOKEN_OTHER_TOP));
    }
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_refused_before_leaf(&fx, &reg, &o, "not_registered", "K-22c（更新）");
}

/// K-22d（更新）: header が無い。登録が在っても `scope_unbound`、葉 0、request 0、非露出。
#[tokio::test]
async fn u165_k22d_missing_header_reaches_neither_leaf_nor_registry() {
    let reg = start_registry();
    let fx = start("u165-k22d-missing", Manifest::Declared, false).await;
    point_host_registry_at(&fx, &reg);
    fx.seed(KEY_1, "npm", &npm_credential_at(&reg, PKG_A, TOKEN));
    let c = connect(&fx.url, None).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_refused_before_leaf(&fx, &reg, &o, "scope_unbound", "K-22d（更新・header 無し）");
}

/// K-22d（更新）: header が型に合わない。登録が在っても `scope_invalid`、葉 0、request 0、非露出。
#[tokio::test]
async fn u165_k22d_invalid_header_reaches_neither_leaf_nor_registry() {
    let reg = start_registry();
    let fx = start("u165-k22d-invalid", Manifest::Declared, false).await;
    point_host_registry_at(&fx, &reg);
    fx.seed(KEY_1, "npm", &npm_credential_at(&reg, PKG_A, TOKEN));
    let c = connect(&fx.url, Some("-proj-k1")).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_refused_before_leaf(&fx, &reg, &o, "scope_invalid", "K-22d（更新・header 不正）");
}

/// K-24（更新・既決の部分）: 登録の後の実行で、葉が 1 回起き、stdin に 1 行の JSON が渡る。
#[tokio::test]
async fn u165_k24_registered_execute_passes_one_line_json() {
    let fx = start("u165-k24", Manifest::Declared, false).await;
    fx.seed_npm(KEY_1, PKG_A, TOKEN);
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert!(!o.transport, "K-24（更新）: protocol の誤り: {}", o.json);
    assert_leaf_received(&fx, TOKEN, PKG_A, "K-24（更新）");
    assert_no_leak(&fx, &[&o], "K-24（更新）");
}

/// K-22b（更新・既決の部分）: 同じ接続元キーの別の MCP セッションでも、葉の stdin に同じ値が渡る。
#[tokio::test]
async fn u165_k22b_same_key_other_session_passes_the_same_stdin() {
    let fx = start("u165-k22b", Manifest::Declared, false).await;
    fx.seed_npm(KEY_1, PKG_A, TOKEN);
    let first = connect(&fx.url, Some(KEY_1)).await;
    let o1 = publish(&first, &fx.pkg_a).await;
    assert!(!o1.transport, "K-22b（更新）: protocol の誤り: {}", o1.json);
    assert_leaf_received(&fx, TOKEN, PKG_A, "K-22b（更新・1 つ目のセッション）");
    fx.clear_records();
    let second = connect(&fx.url, Some(KEY_1)).await;
    let o2 = publish(&second, &fx.pkg_a).await;
    assert!(!o2.transport, "K-22b（更新）: protocol の誤り: {}", o2.json);
    assert_leaf_received(&fx, TOKEN, PKG_A, "K-22b（更新・2 つ目のセッション）");
    assert_no_leak(&fx, &[&o1, &o2], "K-22b（更新）");
}

/// K-25（更新・既決の部分）: background の実行でも、葉の stdin に同じ値が渡り、出力に値が出ない。
/// 葉の終了 code は見ない（registry の応答に依る）。
#[tokio::test]
async fn u165_k25_background_execute_passes_the_same_stdin() {
    let fx = start("u165-k25", Manifest::Declared, false).await;
    fx.seed_npm(KEY_1, PKG_A, TOKEN);
    let c = connect(&fx.url, Some(KEY_1)).await;
    let started = publish_background(&c, &fx.pkg_a).await;
    assert!(
        !started.transport && !started.error,
        "K-25（更新）: background の起動が誤りになった: {}",
        started.json
    );
    let sc = &started.value["structuredContent"];
    let id = sc["id"]
        .as_str()
        .unwrap_or_else(|| panic!("K-25（更新）: id が無い: {}", started.json))
        .to_string();
    let status_path = PathBuf::from(
        sc["status_path"]
            .as_str()
            .unwrap_or_else(|| panic!("K-25（更新）: status_path が無い: {}", started.json)),
    );
    let output_path = PathBuf::from(
        sc["output_path"]
            .as_str()
            .unwrap_or_else(|| panic!("K-25（更新）: output_path が無い: {}", started.json)),
    );
    let status: Value = common::wait_for(
        "K-25（更新）: background の終了",
        Duration::from_secs(60),
        || {
            let s: Value = serde_json::from_str(&fs::read_to_string(&status_path).ok()?).ok()?;
            (s["state"] != "running").then_some(s)
        },
    )
    .await;
    assert_eq!(status["state"], json!("exited"), "K-25（更新）: {status}");
    assert_leaf_received(&fx, TOKEN, PKG_A, "K-25（更新）");
    let output = fs::read_to_string(&output_path)
        .unwrap_or_else(|e| panic!("K-25（更新）: output file を読めない: {e}"));
    let status_text = fs::read_to_string(&status_path).unwrap();
    for s in ALL_SECRETS {
        assert!(
            !output.contains(s),
            "K-25（更新）: output file に合成の値がある"
        );
        assert!(
            !status_text.contains(s),
            "K-25（更新）: status file に合成の値がある"
        );
    }
    let read = tool(&c, json!({ "action": "read_background", "job_id": id })).await;
    assert!(
        !read.transport && !read.error,
        "K-25（更新）: read_background が誤りになった"
    );
    assert_no_leak(&fx, &[&started, &read], "K-25（更新）");
}

/// K-26（更新・既決の部分）: `--sandbox` の実行で、葉の stdin に値が渡り、葉の env に保存の根が無い。
/// 「葉の側の process が保存の根へ書けない」の実測は、合成の npm の probe に依るので、ここでは見ない
/// （既存の `k26_*` が持つ）。仕組みが使えない時は skip。
#[tokio::test]
async fn u165_k26_sandbox_passes_stdin_and_hides_the_root() {
    if let Err(e) = Mechanism::detect().and_then(|m| m.probe().map(|()| m)) {
        eprintln!("SKIP: sandbox が使えない: {e:#}");
        return;
    }
    let fx = start("u165-k26", Manifest::Declared, true).await;
    fx.seed_npm(KEY_1, PKG_A, TOKEN);
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert!(!o.transport, "K-26（更新）: protocol の誤り: {}", o.json);
    // `assert_stdin` が、葉の env に保存の根が無い事（credentialRootEnv が空）も見る
    let leaf = assert_leaf_received(&fx, TOKEN, PKG_A, "K-26（更新）");
    eprintln!(
        "K-26（更新）: 実行（SKIP でない）。leaf.sandbox={}",
        leaf["sandbox"]
    );
    assert_eq!(
        leaf["sandbox"],
        json!(true),
        "K-26（更新）: sandbox の実行でない: {leaf}"
    );
    assert_no_leak(&fx, &[&o], "K-26（更新）");
}

// ---------- #101 の登録型（Board bb-bfye6m）: `private-registry` の合成 credential ----------
//
// 確定事項: 登録型は `kind: "private-registry"`・`registry`（登録先 URL）・`token`（server 発行の opaque）・
// `expiresAt: null`。loopback の合成 fixture の http URL は許容。
// ここから下の `u165_pr_*` は、その型の合成の record を使い、既決の部分だけを見る:
// 接続元キー・最上位 command・header の拒否（識別子・葉 0・受け口への request 0・非露出）と、
// stdin の受渡し（1 行の JSON・key・値）・background・sandbox。
// 実 HTTP の応答・直接 publish の詳細・葉の終了 code・受け口への request の形は見ない（#106 の確定待ち）。
// 「非 loopback の http の拒否」は登録の側の検査で、この file の範囲（実行時の受渡し）では見ない。
// 上の既存の試験と assert は、この節を足した時点では変えていない（後の Board bb-d623tk で、旧 5 件の期待を直接 API へ変えた）。

/// #101 の登録型の合成の record。registry は合成の受け口（loopback の http）。
fn private_registry_credential(reg: &Registry, token: &str) -> Value {
    json!({
        "kind": "private-registry",
        "registry": format!("{}/", reg.url),
        "token": token,
        "expiresAt": null,
    })
}

/// 葉の stdin は 1 行の JSON で、`credentials` は #101 の登録型（4 つの key）と同じ値。
fn assert_stdin_private(leaf: &Value, reg: &Registry, token: &str, what: &str) {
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
        json!(["expiresAt", "kind", "registry", "token"]),
        "{what}: credentials の key が #101 の登録型と違う: {leaf}"
    );
    assert_eq!(
        s["fields"],
        json!({
            "kind": "private-registry",
            "registry": format!("{}/", reg.url),
            "expiresAt": null,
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

/// 葉が 1 回だけ起き、stdin に #101 の登録型の値が渡った（npm・registry・publish の成否は見ない）。
fn assert_leaf_received_private(fx: &Fx, reg: &Registry, token: &str, what: &str) -> Value {
    let leaves = fx.leaves();
    assert_eq!(leaves.len(), 1, "{what}: 葉の起動の回数: {leaves:?}");
    assert_stdin_private(&leaves[0], reg, token, what);
    leaves[0].clone()
}

/// K-22（#101 の型）: 別の接続元キーの登録だけがある。`not_registered`、葉 0、request 0、非露出。
#[tokio::test]
async fn u165_pr_k22_other_origin_key_reaches_neither_leaf_nor_registry() {
    let reg = start_registry();
    let fx = start("u165-pr-k22", Manifest::Declared, false).await;
    point_host_registry_at(&fx, &reg);
    fx.seed(
        KEY_2,
        "npm",
        &private_registry_credential(&reg, TOKEN_KEY_2),
    );
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_refused_before_leaf(&fx, &reg, &o, "not_registered", "K-22（#101 の型）");
}

/// K-22c（#101 の型）: 同じ接続元キーに、別の最上位 command の登録だけがある。
/// `not_registered`、葉 0、request 0、非露出。
#[tokio::test]
async fn u165_pr_k22c_other_top_command_reaches_neither_leaf_nor_registry() {
    let reg = start_registry();
    let fx = start("u165-pr-k22c", Manifest::Declared, false).await;
    point_host_registry_at(&fx, &reg);
    for top in ["gitea", "github"] {
        fx.seed(
            KEY_1,
            top,
            &private_registry_credential(&reg, TOKEN_OTHER_TOP),
        );
    }
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_refused_before_leaf(&fx, &reg, &o, "not_registered", "K-22c（#101 の型）");
}

/// K-22d（#101 の型）: header が無い。登録が在っても `scope_unbound`、葉 0、request 0、非露出。
#[tokio::test]
async fn u165_pr_k22d_missing_header_reaches_neither_leaf_nor_registry() {
    let reg = start_registry();
    let fx = start("u165-pr-k22d-missing", Manifest::Declared, false).await;
    point_host_registry_at(&fx, &reg);
    fx.seed(KEY_1, "npm", &private_registry_credential(&reg, TOKEN));
    let c = connect(&fx.url, None).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_refused_before_leaf(
        &fx,
        &reg,
        &o,
        "scope_unbound",
        "K-22d（#101 の型・header 無し）",
    );
}

/// K-22d（#101 の型）: header が型に合わない。登録が在っても `scope_invalid`、葉 0、request 0、非露出。
#[tokio::test]
async fn u165_pr_k22d_invalid_header_reaches_neither_leaf_nor_registry() {
    let reg = start_registry();
    let fx = start("u165-pr-k22d-invalid", Manifest::Declared, false).await;
    point_host_registry_at(&fx, &reg);
    fx.seed(KEY_1, "npm", &private_registry_credential(&reg, TOKEN));
    let c = connect(&fx.url, Some("-proj-k1")).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_refused_before_leaf(
        &fx,
        &reg,
        &o,
        "scope_invalid",
        "K-22d（#101 の型・header 不正）",
    );
}

/// K-24（#101 の型・既決の部分）: 登録の後の実行で、葉が 1 回起き、stdin に登録型の 1 行の JSON が渡る。
#[tokio::test]
async fn u165_pr_k24_registered_execute_passes_one_line_json() {
    let reg = start_registry();
    let fx = start("u165-pr-k24", Manifest::Declared, false).await;
    fx.seed(KEY_1, "npm", &private_registry_credential(&reg, TOKEN));
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert!(
        !o.transport,
        "K-24（#101 の型）: protocol の誤り: {}",
        o.json
    );
    assert_leaf_received_private(&fx, &reg, TOKEN, "K-24（#101 の型）");
    assert_no_leak(&fx, &[&o], "K-24（#101 の型）");
}

/// K-22b（#101 の型・既決の部分）: 同じ接続元キーの別の MCP セッションでも、葉の stdin に同じ値が渡る。
#[tokio::test]
async fn u165_pr_k22b_same_key_other_session_passes_the_same_stdin() {
    let reg = start_registry();
    let fx = start("u165-pr-k22b", Manifest::Declared, false).await;
    fx.seed(KEY_1, "npm", &private_registry_credential(&reg, TOKEN));
    let first = connect(&fx.url, Some(KEY_1)).await;
    let o1 = publish(&first, &fx.pkg_a).await;
    assert!(
        !o1.transport,
        "K-22b（#101 の型）: protocol の誤り: {}",
        o1.json
    );
    assert_leaf_received_private(&fx, &reg, TOKEN, "K-22b（#101 の型・1 つ目のセッション）");
    fx.clear_records();
    let second = connect(&fx.url, Some(KEY_1)).await;
    let o2 = publish(&second, &fx.pkg_a).await;
    assert!(
        !o2.transport,
        "K-22b（#101 の型）: protocol の誤り: {}",
        o2.json
    );
    assert_leaf_received_private(&fx, &reg, TOKEN, "K-22b（#101 の型・2 つ目のセッション）");
    assert_no_leak(&fx, &[&o1, &o2], "K-22b（#101 の型）");
}

/// K-25（#101 の型・既決の部分）: background の実行でも、葉の stdin に同じ値が渡り、出力に値が出ない。
/// 葉の終了 code は見ない（registry の応答に依る）。
#[tokio::test]
async fn u165_pr_k25_background_execute_passes_the_same_stdin() {
    let reg = start_registry();
    let fx = start("u165-pr-k25", Manifest::Declared, false).await;
    fx.seed(KEY_1, "npm", &private_registry_credential(&reg, TOKEN));
    let c = connect(&fx.url, Some(KEY_1)).await;
    let started = publish_background(&c, &fx.pkg_a).await;
    assert!(
        !started.transport && !started.error,
        "K-25（#101 の型）: background の起動が誤りになった: {}",
        started.json
    );
    let sc = &started.value["structuredContent"];
    let id = sc["id"]
        .as_str()
        .unwrap_or_else(|| panic!("K-25（#101 の型）: id が無い: {}", started.json))
        .to_string();
    let status_path = PathBuf::from(
        sc["status_path"]
            .as_str()
            .unwrap_or_else(|| panic!("K-25（#101 の型）: status_path が無い: {}", started.json)),
    );
    let output_path = PathBuf::from(
        sc["output_path"]
            .as_str()
            .unwrap_or_else(|| panic!("K-25（#101 の型）: output_path が無い: {}", started.json)),
    );
    let status: Value = common::wait_for(
        "K-25（#101 の型）: background の終了",
        Duration::from_secs(60),
        || {
            let s: Value = serde_json::from_str(&fs::read_to_string(&status_path).ok()?).ok()?;
            (s["state"] != "running").then_some(s)
        },
    )
    .await;
    assert_eq!(
        status["state"],
        json!("exited"),
        "K-25（#101 の型）: {status}"
    );
    assert_leaf_received_private(&fx, &reg, TOKEN, "K-25（#101 の型）");
    let output = fs::read_to_string(&output_path)
        .unwrap_or_else(|e| panic!("K-25（#101 の型）: output file を読めない: {e}"));
    let status_text = fs::read_to_string(&status_path).unwrap();
    for s in ALL_SECRETS {
        assert!(
            !output.contains(s),
            "K-25（#101 の型）: output file に合成の値がある"
        );
        assert!(
            !status_text.contains(s),
            "K-25（#101 の型）: status file に合成の値がある"
        );
    }
    let read = tool(&c, json!({ "action": "read_background", "job_id": id })).await;
    assert!(
        !read.transport && !read.error,
        "K-25（#101 の型）: read_background が誤りになった"
    );
    assert_no_leak(&fx, &[&started, &read], "K-25（#101 の型）");
}

/// K-26（#101 の型・既決の部分）: `--sandbox` の実行で、葉の stdin に値が渡り、葉の env に保存の根が無い。
/// 仕組みが使えない時は skip。
#[tokio::test]
async fn u165_pr_k26_sandbox_passes_stdin_and_hides_the_root() {
    if let Err(e) = Mechanism::detect().and_then(|m| m.probe().map(|()| m)) {
        eprintln!("SKIP: sandbox が使えない: {e:#}");
        return;
    }
    let reg = start_registry();
    let fx = start("u165-pr-k26", Manifest::Declared, true).await;
    fx.seed(KEY_1, "npm", &private_registry_credential(&reg, TOKEN));
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert!(
        !o.transport,
        "K-26（#101 の型）: protocol の誤り: {}",
        o.json
    );
    let leaf = assert_leaf_received_private(&fx, &reg, TOKEN, "K-26（#101 の型）");
    eprintln!(
        "K-26（#101 の型）: 実行（SKIP でない）。leaf.sandbox={}",
        leaf["sandbox"]
    );
    assert_eq!(
        leaf["sandbox"],
        json!(true),
        "K-26（#101 の型）: sandbox の実行でない: {leaf}"
    );
    assert_no_leak(&fx, &[&o], "K-26（#101 の型）");
}

// ---------- 確定仕様 14.12（#106 afa8637e。Board bb-jep291）: 直接 API の Server 結合 ----------
//
// ここから下の `u165_d_*` は、Server → wrapper → 葉 → 合成の registry（loopback）の一続きを見る。
// - 登録は #101 の登録型（`private-registry`）。受け口は `start_registry_with(true)`（ping 200・PUT 201）。
// - 見る事: 登録先への request が、token の無い ping 1 件と、登録の token の付いた PUT 1 件だけ（A-2）。
//   host の設定（偽）が指す別の受け口への request 0 件。PATH の合成の npm 0 件。非露出。
// - 見ない事（#108・#111 の葉の試験の範囲）: 引数の誤り、宛先の不一致、lifecycle script、dry-run、
//   pack の中身、PATH の `tar`・`git`・`sh` の記録、PATH が空の実行、body の field の細部。
// - 葉の直接 API の実装（#111）がこの枝に入るまで、成功の系は Red である（今の葉は npm を子 process で起こす）。
// - manifest は `Manifest::Declared`（写しにだけ宣言を足した試験専用）。上の既存の試験と assert は、この節を足した時点では変えていない（後の Board bb-d623tk で、旧 5 件の期待を直接 API へ変えた）。

/// 同期の実行が成功した（葉の結果の形と終了 code）。
fn assert_direct_ok(o: &Out, what: &str) {
    assert!(!o.transport, "{what}: protocol の誤り: {}", o.json);
    let leaf_out = o
        .leaf()
        .unwrap_or_else(|| panic!("{what}: 葉の結果が無い: {}", o.json));
    assert_eq!(leaf_out["ok"], json!(true), "{what}: {}", o.json);
    assert_eq!(leaf_out["name"], json!(PKG_A), "{what}: {}", o.json);
    assert_eq!(leaf_out["version"], json!("1.0.0"), "{what}: {}", o.json);
    assert_eq!(o.exit_code(), Some(0), "{what}: {}", o.json);
    assert!(!o.error, "{what}: {}", o.json);
}

/// 葉が登録先へ直接出した request が、token の無い ping 1 件と、登録の token の付いた PUT 1 件だけ。
/// host の設定が指す受け口へは 0 件。PATH の合成の npm は 0 件。head・body は message に出さない。
fn assert_direct_publish(fx: &Fx, reg: &Registry, host: &Registry, token: &str, what: &str) {
    let seen = reg.requests();
    let lines: Vec<String> = seen
        .iter()
        .map(|s| format!("{} {}", s.method, s.path))
        .collect();
    assert_eq!(
        seen.len(),
        2,
        "{what}: 登録先への request が ping と PUT の 2 件でない: {lines:?}"
    );
    let auth = |s: &Seen| -> Vec<String> {
        s.head
            .lines()
            .filter(|l| l.starts_with("authorization:"))
            .map(|l| l.trim().to_string())
            .collect()
    };
    // 登録先の明示の一致（Board bb-u807ik）: 2 件とも、Host が登録の registry（loopback の受け口）と同じ
    let authority = reg
        .url
        .trim_start_matches("http://")
        .trim_end_matches('/')
        .to_lowercase();
    for r in &seen {
        let hosts: Vec<String> = r
            .head
            .lines()
            .filter(|l| l.starts_with("host:"))
            .map(|l| l.trim().to_string())
            .collect();
        assert_eq!(
            hosts,
            vec![format!("host: {authority}")],
            "{what}: request の Host が登録の registry でない: {} {}",
            r.method,
            r.path
        );
    }
    assert_eq!(lines[0], "GET /-/ping", "{what}: {lines:?}");
    assert!(
        auth(&seen[0]).is_empty(),
        "{what}: ping に Authorization が付いた"
    );
    assert_eq!(seen[1].method, "PUT", "{what}: {lines:?}");
    assert_eq!(
        seen[1].path.to_lowercase(),
        format!("/{}", PKG_A.replace('/', "%2f")).to_lowercase(),
        "{what}: {lines:?}"
    );
    // head は小文字で記録してあるので、token も小文字にして比べる（大文字と小文字の違いは見分けない）
    assert!(
        auth(&seen[1]) == vec![format!("authorization: bearer {}", token.to_lowercase())],
        "{what}: PUT の Authorization が、登録の token の 1 件でない"
    );
    let body: Value = serde_json::from_str(&seen[1].body)
        .unwrap_or_else(|_| panic!("{what}: PUT の body が JSON でない"));
    assert_eq!(body["name"], json!(PKG_A), "{what}: body の name");
    assert_eq!(
        body["dist-tags"]["latest"],
        json!("1.0.0"),
        "{what}: body の dist-tags"
    );
    assert!(
        body["versions"]["1.0.0"].is_object(),
        "{what}: body の versions に 1.0.0 が無い"
    );
    assert!(
        body["_attachments"]
            .as_object()
            .is_some_and(|a| a.len() == 1),
        "{what}: body の _attachments が 1 件でない"
    );
    // payload と attachment の対象が、publish の対象の package と同じ（中身は出さない）
    let version = &body["versions"]["1.0.0"];
    assert_eq!(version["name"], json!(PKG_A), "{what}: versions の name");
    assert_eq!(
        version["version"],
        json!("1.0.0"),
        "{what}: versions の version"
    );
    let attachments = body["_attachments"]
        .as_object()
        .unwrap_or_else(|| panic!("{what}: body の _attachments が無い"));
    for (key, a) in attachments {
        assert!(
            key.starts_with(PKG_A),
            "{what}: attachment の名前が対象の package でない: {key}"
        );
        assert!(
            a["data"].as_str().is_some_and(|d| !d.is_empty()),
            "{what}: attachment の中身が空: {key}"
        );
    }
    let stray: Vec<String> = host
        .requests()
        .iter()
        .map(|s| format!("{} {}", s.method, s.path))
        .collect();
    assert!(
        stray.is_empty(),
        "{what}: host の設定が指す受け口に request が届いた: {stray:?}"
    );
    let npm = fx.npm_calls();
    assert!(
        npm.is_empty(),
        "{what}: PATH の合成の npm が起きた: {npm:?}"
    );
    assert_no_credential_config_file(fx, what);
}

/// 直接 API では、資格情報を含む一時の設定 file（旧外部 CLI の一時の `.npmrc`）が出来ない（Board bb-u807ik）。
/// 旧の「mode 0600・TMPDIR の下・npm の引数」の検査の替わり。一時の置き場（偽の HOME と記録の置き場を除く）に、
/// 名前に npmrc を含む file も `_authToken` を含む file も無く、偽の HOME の `.npmrc` に登録の値が無い事を見る。
fn assert_no_credential_config_file(fx: &Fx, what: &str) {
    fn walk(dir: &Path, skip: &[&Path], out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for e in entries.flatten() {
            let p = e.path();
            if skip.iter().any(|s| p.starts_with(s)) {
                continue;
            }
            if p.is_dir() {
                walk(&p, skip, out);
                continue;
            }
            let named = p
                .file_name()
                .is_some_and(|n| n.to_string_lossy().to_lowercase().contains("npmrc"));
            let auth =
                fs::read(&p).is_ok_and(|b| String::from_utf8_lossy(&b).contains("_authToken"));
            if named || auth {
                out.push(p);
            }
        }
    }
    let mut hits = Vec::new();
    walk(
        &fx.tmp,
        &[fx.home.as_path(), fx.record.as_path()],
        &mut hits,
    );
    assert!(
        hits.is_empty(),
        "{what}: 資格情報を含み得る一時の設定 file が出来た: {hits:?}"
    );
    let host_rc = fs::read_to_string(fx.home.join(".npmrc")).unwrap_or_default();
    for t in [TOKEN, TOKEN_KEY_2, TOKEN_OTHER_TOP] {
        assert!(
            !host_rc.contains(t),
            "{what}: 偽の HOME の .npmrc に登録の値が書かれた"
        );
    }
}

/// 受け口の自己確認: `start_registry_with(true)` は ping に 200、PUT に 201、他に 404 を返し、記録する。
#[test]
fn u165_d_registry_fixture_answers_ping_and_put() {
    use std::io::{Read, Write};
    let reg = start_registry_with(true);
    let ask = |method: &str, path: &str| -> String {
        let mut s = std::net::TcpStream::connect(reg.addr).unwrap();
        let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
        s.write_all(
            format!(
                "{method} {path} HTTP/1.1\r\nHost: {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                reg.addr
            )
            .as_bytes(),
        )
        .unwrap();
        let mut answer = String::new();
        let _ = s.read_to_string(&mut answer);
        answer.lines().next().unwrap_or("").to_string()
    };
    assert_eq!(ask("GET", "/-/ping"), "HTTP/1.1 200 OK");
    assert_eq!(ask("PUT", "/t165-probe"), "HTTP/1.1 201 Created");
    assert_eq!(ask("GET", "/t165-probe"), "HTTP/1.1 404 Not Found");
    assert_eq!(reg.requests().len(), 3);
}

/// K-24（14.12）: 登録の後の実行。葉が登録先へ直接、ping 1 件と登録の token の PUT 1 件を出して成功する。
#[tokio::test]
async fn u165_d_k24_publish_reaches_the_registered_registry_directly() {
    let reg = start_registry_with(true);
    let host = start_registry_with(true);
    let fx = start("u165-d-k24", Manifest::Declared, false).await;
    point_host_registry_at(&fx, &host);
    fx.seed(KEY_1, "npm", &private_registry_credential(&reg, TOKEN));
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_direct_ok(&o, "K-24（14.12）");
    assert_leaf_received_private(&fx, &reg, TOKEN, "K-24（14.12）");
    assert_direct_publish(&fx, &reg, &host, TOKEN, "K-24（14.12）");
    assert_no_leak(&fx, &[&o], "K-24（14.12）");
}

/// K-25（14.12）: background の実行でも、同じ 2 件の request で成功し、出力に値が出ない。
#[tokio::test]
async fn u165_d_k25_background_publish_reaches_the_registry_directly() {
    let reg = start_registry_with(true);
    let host = start_registry_with(true);
    let fx = start("u165-d-k25", Manifest::Declared, false).await;
    point_host_registry_at(&fx, &host);
    fx.seed(KEY_1, "npm", &private_registry_credential(&reg, TOKEN));
    let c = connect(&fx.url, Some(KEY_1)).await;
    let started = publish_background(&c, &fx.pkg_a).await;
    assert!(
        !started.transport && !started.error,
        "K-25（14.12）: background の起動が誤りになった: {}",
        started.json
    );
    let sc = &started.value["structuredContent"];
    let id = sc["id"]
        .as_str()
        .unwrap_or_else(|| panic!("K-25（14.12）: id が無い: {}", started.json))
        .to_string();
    let status_path = PathBuf::from(
        sc["status_path"]
            .as_str()
            .unwrap_or_else(|| panic!("K-25（14.12）: status_path が無い: {}", started.json)),
    );
    let output_path = PathBuf::from(
        sc["output_path"]
            .as_str()
            .unwrap_or_else(|| panic!("K-25（14.12）: output_path が無い: {}", started.json)),
    );
    let status: Value = common::wait_for(
        "K-25（14.12）: background の終了",
        Duration::from_secs(60),
        || {
            let s: Value = serde_json::from_str(&fs::read_to_string(&status_path).ok()?).ok()?;
            (s["state"] != "running").then_some(s)
        },
    )
    .await;
    assert_eq!(status["state"], json!("exited"), "K-25（14.12）: {status}");
    assert_eq!(status["exit_code"], json!(0), "K-25（14.12）: {status}");
    assert_leaf_received_private(&fx, &reg, TOKEN, "K-25（14.12）");
    assert_direct_publish(&fx, &reg, &host, TOKEN, "K-25（14.12）");
    let output = fs::read_to_string(&output_path)
        .unwrap_or_else(|e| panic!("K-25（14.12）: output file を読めない: {e}"));
    let status_text = fs::read_to_string(&status_path).unwrap();
    for s in ALL_SECRETS {
        assert!(
            !output.contains(s),
            "K-25（14.12）: output file に合成の値がある"
        );
        assert!(
            !status_text.contains(s),
            "K-25（14.12）: status file に合成の値がある"
        );
    }
    let read = tool(&c, json!({ "action": "read_background", "job_id": id })).await;
    assert!(
        !read.transport && !read.error,
        "K-25（14.12）: read_background が誤りになった"
    );
    assert_no_leak(&fx, &[&started, &read], "K-25（14.12）");
}

/// K-26（14.12）: `--sandbox` の実行でも、葉が loopback の登録先へ同じ 2 件の request を出して成功する。
/// 仕組みが使えない時は skip。
#[tokio::test]
async fn u165_d_k26_sandbox_publish_reaches_the_registry_directly() {
    if let Err(e) = Mechanism::detect().and_then(|m| m.probe().map(|()| m)) {
        eprintln!("SKIP: sandbox が使えない: {e:#}");
        return;
    }
    let reg = start_registry_with(true);
    let host = start_registry_with(true);
    let fx = start("u165-d-k26", Manifest::Declared, true).await;
    point_host_registry_at(&fx, &host);
    fx.seed(KEY_1, "npm", &private_registry_credential(&reg, TOKEN));
    let c = connect(&fx.url, Some(KEY_1)).await;
    let o = publish(&c, &fx.pkg_a).await;
    assert_direct_ok(&o, "K-26（14.12）");
    let leaf = assert_leaf_received_private(&fx, &reg, TOKEN, "K-26（14.12）");
    eprintln!(
        "K-26（14.12）: 実行（SKIP でない）。leaf.sandbox={}",
        leaf["sandbox"]
    );
    assert_eq!(
        leaf["sandbox"],
        json!(true),
        "K-26（14.12）: sandbox の実行でない: {leaf}"
    );
    assert_direct_publish(&fx, &reg, &host, TOKEN, "K-26（14.12）");
    assert_no_leak(&fx, &[&o], "K-26（14.12）");
}
