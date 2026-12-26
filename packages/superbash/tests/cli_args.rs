//! CLI の引数の試験（docs/exec-contract.md 7 章）。
//! binary を shell を通さずに直接起こす。network は使わない。

use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const REMOVED: [&str; 4] = [
    "--toolset-file",
    "--toolset-version",
    "--only-install",
    "--allow-cmd",
];

fn run(args: &[&str]) -> (Output, Duration) {
    let t = Instant::now();
    let out = Command::new(env!("CARGO_BIN_EXE_superbash"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("binary を起こせない");
    (out, t.elapsed())
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

#[test]
fn help_lists_server_options_only() {
    let (o, _) = run(&["--help"]);
    assert_eq!(o.status.code(), Some(0));
    let out = text(&o.stdout);
    for want in ["--sandbox", "--host", "--port", "接続の設定"] {
        assert!(out.contains(want), "--help に {want} が無い:\n{out}");
    }
    for gone in REMOVED.iter().chain(&["<TOOLSET>", "[TOOLSET]", "--sha"]) {
        assert!(!out.contains(gone), "--help に {gone} が残っている:\n{out}");
    }
}

#[test]
fn version_matches_package() {
    let (o, _) = run(&["--version"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(text(&o.stdout).contains(env!("CARGO_PKG_VERSION")));
    assert_eq!(env!("CARGO_PKG_VERSION"), "0.5.0");
}

/// 廃止した引数は、名前を挙げた誤りで即終了する（終了 code 2、待ち受けない）。
#[test]
fn removed_arguments_exit_2_with_explicit_error() {
    let cases: &[(&[&str], &str)] = &[
        (&["owner@repo"], "位置引数"),
        (&["./tests/fixtures/manifest-tools"], "位置引数"),
        (&["--port", "0", "t"], "位置引数"),
        (&["--sandbox", "--port", "0", "t"], "位置引数"),
        (&["--", "t"], "位置引数"),
        (&["--only-install"], "--only-install"),
        (&["--only-install", "t"], "--only-install"),
        (&["--port", "0", "--only-install"], "--only-install"),
        (&["--allow-cmd", "a,b"], "--allow-cmd"),
        (&["--allow-cmd="], "--allow-cmd"),
        (&["--toolset-file", "x.json"], "--toolset-file"),
        (
            &[
                "--toolset-file",
                "tests/fixtures/manifest-tools/.superbash.json",
            ],
            "--toolset-file",
        ),
        (&["--toolset-version", "1.0.0"], "--toolset-version"),
    ];
    for (args, want) in cases {
        let (o, d) = run(args);
        let err = text(&o.stderr);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {err}");
        assert!(o.stdout.is_empty(), "{args:?} の stdout が空でない");
        assert!(
            err.contains(want) && err.contains("廃止"),
            "{args:?} の誤りが廃止を名指ししない: {err}"
        );
        assert!(d < Duration::from_secs(5), "{args:?} が即終了しない: {d:?}");
    }
}

/// 知らない option・読めない値は、clap の誤りで即終了する（終了 code 2）。
#[test]
fn invalid_arguments_exit_2_immediately() {
    let cases: &[&[&str]] = &[&["--sha"], &["--port", "x"], &["--port"], &["--nope"]];
    for args in cases {
        let (o, d) = run(args);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {}", text(&o.stderr));
        assert!(o.stdout.is_empty(), "{args:?} の stdout が空でない");
        assert!(!o.stderr.is_empty(), "{args:?} の stderr が空");
        assert!(d < Duration::from_secs(5), "{args:?} が即終了しない: {d:?}");
    }
}

/// toolset の指定無しで起動し、待ち受けの 1 行を出す。実環境の npm の cache に触れないよう、環境は引き継がない。
/// 起動の 1 行（無ければ空）と、止めた後の stderr を返す。
fn listen(name: &str, args: &[&str]) -> (String, String) {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    fs::create_dir_all(root.join("home")).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_superbash"))
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("HOME", root.join("home"))
        .env("npm_config_cache", root.join("npm-cache"))
        .env("npm_config_prefix", root.join("prefix"))
        .env("npm_config_userconfig", root.join("home/.npmrc"))
        .env("npm_config_update_notifier", "false")
        .args(args)
        .current_dir(&root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("binary を起こせない");
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let _ = BufReader::new(stdout).read_line(&mut line);
        let _ = tx.send(line);
    });
    let line = rx.recv_timeout(Duration::from_secs(60)).unwrap_or_default();
    let _ = child.kill();
    let out = child.wait_with_output().unwrap();
    (line, text(&out.stderr))
}

fn assert_listening(line: &str, host: &str, err: &str) {
    let line = line.trim();
    let prefix = format!("superbash: listening on http://{host}:");
    assert!(
        line.starts_with(&prefix) && line.ends_with("/mcp"),
        "起動の 1 行が想定と違う: {line:?}\nstderr: {err}"
    );
    let port: u16 = line[prefix.len()..line.len() - "/mcp".len()]
        .parse()
        .unwrap();
    assert_ne!(port, 0);
}

#[test]
fn listens_without_toolset() {
    // toolset を渡さず、運用の引数（port）だけで待ち受ける。host は既定の 127.0.0.1
    let (line, err) = listen("cli-args-listen", &["--port", "0"]);
    assert_listening(&line, "127.0.0.1", &err);
}

#[test]
fn listens_with_host_option() {
    let (line, err) = listen("cli-args-listen-host", &["--host", "[::1]", "--port", "0"]);
    if line.is_empty() && err.contains("待ち受けられない") {
        eprintln!("SKIP: この環境は ::1 で待ち受けられない: {err}");
        return;
    }
    assert_listening(&line, "[::1]", &err);
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/manifest-tools")
}

#[test]
fn manifest_fixture_is_well_formed() {
    let root = fixture();
    let v: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join(".superbash.json")).unwrap()).unwrap();
    let arr = v.as_array().expect("最上位は配列");
    let versions: Vec<&str> = arr.iter().map(|e| e["version"].as_str().unwrap()).collect();
    assert_eq!(versions, ["0.1.0", "0.1.1", "0.2.0-rc.1", "nightly"]);
    for e in arr {
        let tools = e["toolset"].as_array().expect("toolset は配列");
        assert!(!tools.is_empty());
        for t in tools {
            let name = t["name"].as_str().unwrap();
            let entry = t["entry"].as_str().unwrap();
            assert!(t.get("sha").is_none(), "この fixture に sha は書かない");
            let p = root.join("tools").join(name).join(entry);
            let meta = fs::metadata(&p).unwrap_or_else(|_| panic!("{} が無い", p.display()));
            assert!(meta.is_file());
            assert!(
                meta.permissions().mode() & 0o111 != 0,
                "{} に実行権限が無い",
                p.display()
            );
        }
    }
    assert!(!root.join(".manifest").exists(), "旧 toolconfig は置かない");
}
