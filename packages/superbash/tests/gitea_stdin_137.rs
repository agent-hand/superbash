//! Issue #137 の追加の独立試験（A）: server（`Runner`）から起こした実物の gitea の葉は、stdin の資格情報が
//! 無い・空・不正な時に拒否で終わり、host の認証（`git credential fill`）へ進まず、API も呼ばない。
//! - 見る所は共通側: `Runner` の同期・background の受渡し（stdin と `SUPERBASH_PROJECT_STATE` の印）。
//!   葉の検査の細目（#110 の葉の試験）は重ねない。
//! - 値は全て合成。`git` は PATH の先頭に置いた合成の script（呼出しを記録し、合成の password を返す）、
//!   API は request を記録して 500 を返す listener。
//! - 対照: 葉の `cli.mjs` を `SUPERBASH_PROJECT_STATE` 無しで直接起こして（wrapper は印が無い時に `missing` を入れるので通さない）も、拒否で終わり、合成の git は呼ばれず
//!   API へ request は届かない（#112 の利用契約）。回数 0 の観測が仕掛けの不備でない事は、合成の git と API を試験から 1 回ずつ直接呼んで確かめる。
//!
//! PATH を書き換えるので、この file の test は 1 つにまとめる。

mod common;

use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::json;
use superbash::config::ToolConfig;
use superbash::credential::CredentialManager;
use superbash::mcp::exec::{PROJECT_ENV, PROJECT_STATE_ENV, ProjectScope, Runner};
use superbash::prepared::PreparedToolset;

const LONG: Duration = Duration::from_secs(60);
const LEAF: &str = "gitea repo create";
/// 合成の git が返す password（host の認証の代わり）
const HOST_SECRET: &str = "synthetic-host-secret-137-5f0a";
/// 不正な stdin の中に置く合成の token
const STDIN_SECRET: &str = "synthetic-stdin-secret-137-9d1e";

fn real_node() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|d| d.join("node"))
        .find(|p| p.is_absolute() && p.is_file())
        .expect("node が PATH に無い")
}

/// 実物の wrapper・commands の toolset の写し。
fn prepared(sb: &common::Sandbox) -> PreparedToolset {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let commands = manifest.join("../commands");
    assert!(
        commands.join("tools/gitea/dist/main.mjs").is_file(),
        "gitea の dist が無い。packages/commands を build してから実行する"
    );
    let root = sb.root.join("pkg");
    common::copy_dir(&commands.join(".manifest"), &root.join(".manifest"));
    common::copy_dir(&commands.join("tools"), &root.join("tools"));
    fs::copy(commands.join("package.json"), root.join("package.json")).unwrap();
    common::copy_dir(&manifest.join("wrapper"), &root.join("wrapper"));
    fs::create_dir_all(root.join("dispatch")).unwrap();
    fs::copy(
        manifest.join("wrapper/dispatch.mjs"),
        root.join("dispatch/run.mjs"),
    )
    .unwrap();
    PreparedToolset {
        key: "key-commands".into(),
        node: real_node(),
        wrapper: root.join("wrapper/run.js"),
        config: ToolConfig::load(&root).unwrap(),
        package_root: root,
    }
}

/// 合成の API。届いた request の先頭（小文字）を記録し、500 を返す。
fn start_api() -> (String, Arc<Mutex<Vec<String>>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let record = seen.clone();
    std::thread::spawn(move || {
        for stream in l.incoming() {
            let Ok(mut s) = stream else { continue };
            let _ = s.set_read_timeout(Some(Duration::from_millis(500)));
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                match s.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => buf.extend_from_slice(&chunk[..n]),
                }
            }
            record
                .lock()
                .unwrap()
                .push(String::from_utf8_lossy(&buf).to_lowercase());
            let _ = s.write_all(
                b"HTTP/1.1 500 Internal Server Error\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}",
            );
        }
    });
    (url, seen)
}

/// 合成の git の呼出しの記録（1 行 1 回）。記録の file が無い時だけ 0 回とし、他の読取りの失敗は試験の失敗にする。
fn git_calls(log: &Path) -> Vec<String> {
    match fs::read_to_string(log) {
        Ok(s) => s.lines().map(str::to_string).collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => panic!("合成の git の記録を読めない: {e}"),
    }
}

/// 合成の API を試験から 1 回直接呼び、応答を最後まで読む（timeout 付き）。
/// listener は接続を 1 本ずつ順に、記録してから応答する。応答を読み終えた時点で、これより前に届いた request は全て記録済み。
fn probe_api(url: &str, path: &str) {
    let mut s = std::net::TcpStream::connect(url.trim_start_matches("http://")).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    s.set_write_timeout(Some(Duration::from_secs(10))).unwrap();
    s.write_all(
        format!("GET {path} HTTP/1.1\r\nhost: probe\r\nconnection: close\r\n\r\n").as_bytes(),
    )
    .unwrap();
    let mut sink = Vec::new();
    s.read_to_end(&mut sink)
        .expect("仕掛け: 合成の API の応答を読めない");
    assert!(
        sink.starts_with(b"HTTP/1.1 500"),
        "仕掛け: 合成の API の応答が 500 でない: {}",
        String::from_utf8_lossy(&sink)
    );
}

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                out.extend(files_under(&p));
            } else {
                out.push(p);
            }
        }
    }
    out
}

#[tokio::test]
async fn a_missing_or_invalid_stdin_is_refused_without_host_fallback() {
    let sb = common::Sandbox::new("gitea_stdin_137");
    // 合成の git（host の認証の代わり）。呼ばれたら記録し、合成の password を返す
    let bin = sb.dir("fakebin");
    let log = sb.root.join("git-calls.log");
    let git = bin.join("git");
    fs::write(
        &git,
        format!(
            "#!/bin/sh\necho \"git $*\" >> '{}'\ncat >/dev/null\nprintf 'username=synthetic-user\\npassword={}\\n'\n",
            log.display(),
            HOST_SECRET
        ),
    )
    .unwrap();
    fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).unwrap();
    let mut paths = vec![bin.clone()];
    paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
    let path = std::env::join_paths(paths).unwrap();
    #[allow(unused_unsafe)]
    unsafe {
        std::env::set_var("PATH", &path);
    }

    let (url, seen) = start_api();
    let args = json!({ "repo": "example-user/x", "url": url }).to_string();
    let pt = prepared(&sb);

    // 仕掛けの確認: 合成の git と合成の API は、呼ばれれば記録する（この後の回数 0 の観測が、仕掛けの不備でない事の確認）
    let probe = std::process::Command::new("git")
        .args(["credential", "fill"])
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&probe.stdout).contains(HOST_SECRET),
        "仕掛け: PATH の先頭の合成の git が起きていない"
    );
    assert!(
        git_calls(&log)
            .iter()
            .any(|c| c.contains("credential fill")),
        "仕掛け: 合成の git の呼出しが記録されていない"
    );
    probe_api(&url, "/probe-before-direct");
    let got = seen.lock().unwrap().clone();
    assert!(
        got.len() == 1 && got[0].starts_with("get /probe-before-direct "),
        "仕掛け: 合成の API が request を記録していない: {got:?}"
    );
    fs::remove_file(&log).unwrap();
    seen.lock().unwrap().clear();

    // 対照: server の印（SUPERBASH_PROJECT_STATE）無しで葉の cli.mjs を直接起こしても（stdin 無し）、拒否で終わる。
    // 合成の git は呼ばれず、API へ request は届かない（#112 の利用契約: 直接起動でも host の認証へ進まない）
    let direct = std::process::Command::new(&pt.node)
        .arg(pt.package_root.join("tools/gitea/dist/cli.mjs"))
        .args(["repo", "create", "--url", url.as_str(), "example-user/x"])
        .env_remove(PROJECT_STATE_ENV)
        .env_remove(PROJECT_ENV)
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    let direct_out = format!(
        "{}{}",
        String::from_utf8_lossy(&direct.stdout),
        String::from_utf8_lossy(&direct.stderr)
    );
    assert_eq!(
        direct.status.code(),
        Some(4),
        "対照: 直接起動の終了 code が 4 でない: {direct_out}"
    );
    assert!(
        direct_out.contains(&format!(
            "{LEAF}: 登録済みの資格情報を使えない（invalid_input）"
        )),
        "対照: 直接起動が invalid_input でない: {direct_out}"
    );
    assert!(
        !direct_out.contains(HOST_SECRET) && !direct_out.contains(STDIN_SECRET),
        "対照: 直接起動の出力に合成の秘密が出ている"
    );
    let calls = git_calls(&log);
    assert!(
        calls.is_empty(),
        "対照: 直接起動で合成の git が呼ばれた（{} 回）: {calls:?} / {direct_out}",
        calls.len()
    );
    // 判定の確定: 直接起動の後に目印の request を 1 本送り、応答を読み終えてから数える（目印より前に届いた request は記録済み）
    probe_api(&url, "/probe-after-direct");
    let got = seen.lock().unwrap().clone();
    assert!(
        got.len() == 1 && got[0].starts_with("get /probe-after-direct "),
        "対照: 直接起動で API へ request が届いた（目印の他に {} 件）: {got:?} / {direct_out}",
        got.len().saturating_sub(1)
    );
    seen.lock().unwrap().clear();

    // server からの起動（Runner 経由）。共通の保存を渡し、保存の根は tool へ渡さない
    let cred = sb.dir("credentials");
    let runs = sb.dir("runs");
    let manager = Arc::new(CredentialManager::new(Some(cred.clone())));
    let runner =
        Runner::new(Arc::new(pt), runs.clone()).with_credentials(manager, Some(cred.clone()));

    let truncated = format!(
        "{{\"credentialRef\":\"gitea\",\"credentials\":{{\"access_token\":\"{STDIN_SECRET}\""
    );
    let lacking = format!(
        "{{\"credentialRef\":\"gitea\",\"credentials\":{{\"version\":1,\"access_token\":\"{STDIN_SECRET}\"}}}}\n"
    );
    let stdins: Vec<(&str, Option<Vec<u8>>)> = vec![
        ("stdin 無し", None),
        ("空", Some(Vec::new())),
        ("JSON でない", Some(b"not-json\n".to_vec())),
        ("途中で切れた JSON", Some(truncated.into_bytes())),
        ("項目の足りない JSON", Some(lacking.into_bytes())),
    ];
    let scopes = [
        ("missing", ProjectScope::Missing),
        ("valid", ProjectScope::Valid("proj-a".into())),
    ];
    let mut runs_done = 0;
    for (state, scope) in &scopes {
        assert_eq!(scope.state(), *state);
        for (what, stdin) in &stdins {
            // 同期
            let o = runner
                .run_scoped_stdin(LEAF, &args, LONG, scope, stdin.as_deref())
                .await
                .unwrap();
            let out = format!("{}{}", o.stdout, o.stderr);
            assert_eq!(
                o.exit_code,
                Some(4),
                "同期 state={state} {what}: 終了 code が 4 でない: {out}"
            );
            assert!(!o.timed_out, "同期 state={state} {what}: 時間切れ");
            assert!(
                out.contains("invalid_input"),
                "同期 state={state} {what}: invalid_input でない: {out}"
            );
            assert!(
                !out.contains(STDIN_SECRET) && !out.contains(HOST_SECRET),
                "同期 state={state} {what}: 出力に合成の秘密が出ている"
            );
            // background
            let bg = runner
                .start_background_scoped_stdin(LEAF, &args, scope, stdin.as_deref())
                .await
                .unwrap();
            let read = common::wait_for("job が終わる", Duration::from_secs(60), || {
                let read = runner.read_background(&bg.id, 0, 65536).unwrap();
                (read.status["state"] != "running").then_some(read)
            })
            .await;
            assert_eq!(
                read.status["exit_code"],
                json!(4),
                "background state={state} {what}: 終了 code が 4 でない: {} / {}",
                read.status,
                read.output
            );
            assert!(
                read.output.contains("invalid_input"),
                "background state={state} {what}: invalid_input でない: {}",
                read.output
            );
            assert!(
                !read.output.contains(STDIN_SECRET) && !read.output.contains(HOST_SECRET),
                "background state={state} {what}: 出力に合成の秘密が出ている"
            );
            runs_done += 2;
            // 毎回: host の認証へ進んでいない・API を呼んでいない
            let calls = git_calls(&log);
            assert!(
                calls.is_empty(),
                "state={state} {what}: 合成の git が呼ばれた（{} 回）: {calls:?}",
                calls.len()
            );
            let n = seen.lock().unwrap().len();
            assert_eq!(
                n, 0,
                "state={state} {what}: API へ request が届いた（{n} 件）"
            );
        }
    }
    assert_eq!(runs_done, 20);
    // 保存の根には何も出来ていない。実行の記録の置き場に合成の秘密が無い
    assert!(
        files_under(&cred).is_empty(),
        "保存の根に file が出来た: {:?}",
        files_under(&cred)
    );
    for f in files_under(&runs) {
        let text = String::from_utf8_lossy(&fs::read(&f).unwrap()).into_owned();
        assert!(
            !text.contains(STDIN_SECRET) && !text.contains(HOST_SECRET),
            "runs の file に合成の秘密がある: {}",
            f.display()
        );
    }
}
