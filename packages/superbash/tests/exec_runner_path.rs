//! npx・npm を呼ぶと印を残して失敗する PATH でも `Runner` は成功し、
//! tool の親 process が `<node> <wrapper>` で始まる（#35 の 2.2）。
//! PATH を process 全体で書き換えるので、他の test と binary を分けている（test は 1 つだけ）。
#![cfg(target_os = "linux")]

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use superbash::config::ToolConfig;
use superbash::mcp::exec::Runner;
use superbash::prepared::PreparedToolset;

fn node() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|d| d.join("node"))
        .find(|p| p.is_absolute() && p.is_file())
        .expect("node が PATH に無い")
}

fn prepared(sb: &common::Sandbox) -> PreparedToolset {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = sb.root.join("pkg");
    common::copy_dir(&manifest.join("tests/fixtures/demo-tools"), &root);
    fs::create_dir_all(root.join("wrapper")).unwrap();
    fs::copy(manifest.join("wrapper/run.js"), root.join("wrapper/run.js")).unwrap();
    fs::set_permissions(
        root.join("tools/demo-cli/main.js"),
        fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    PreparedToolset {
        key: "test-key".into(),
        config: ToolConfig::load(&root).unwrap(),
        wrapper: root.join("wrapper/run.js"),
        package_root: root,
        node: node(),
    }
}

/// `/proc/<pid>/stat` の親の pid（comm に空白や括弧があってもよいよう、最後の `)` の後ろを読む）。
fn parent_pid(pid: i32) -> i32 {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
    let rest = &stat[stat.rfind(')').unwrap() + 1..];
    rest.split_whitespace().nth(1).unwrap().parse().unwrap()
}

fn cmdline(pid: i32) -> Vec<String> {
    let raw = fs::read(format!("/proc/{pid}/cmdline")).unwrap();
    raw.split(|b| *b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .collect()
}

#[tokio::test]
async fn no_npx_or_npm_and_child_starts_with_node() {
    let sb = common::Sandbox::new("exec_runner_path");
    let p = prepared(&sb);
    let (node, wrapper) = (p.node.clone(), p.wrapper.clone());

    // npx・npm は、呼ばれたら印を残して失敗する
    let stub = sb.dir("stub-bin");
    let marker = sb.root.join("npm-was-called");
    for name in ["npx", "npm"] {
        let f = stub.join(name);
        fs::write(
            &f,
            format!(
                "#!/bin/sh\necho \"$0 $*\" >> '{}'\nexit 97\n",
                marker.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&f, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let mut paths = vec![stub.clone()];
    paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
    // この binary の test はこれ 1 つで、他の thread が環境を読む前に書き換える
    #[allow(unused_unsafe)]
    unsafe {
        std::env::set_var("PATH", std::env::join_paths(paths).unwrap());
    }
    // 印が実際に働くこと（PATH の先頭が stub であること）を先に確かめる
    let st = std::process::Command::new("npx")
        .arg("probe")
        .status()
        .unwrap();
    assert_eq!(st.code(), Some(97));
    assert!(marker.exists());
    fs::remove_file(&marker).unwrap();

    let r = Runner::new(Arc::new(p), sb.root.join("runs"));

    // 引数は shell を通らない（空白・引用符・$ がそのまま届く）
    let who = "a b'\"$HOME;`id`";
    let args = serde_json::json!({ "who": who }).to_string();
    let out = r
        .run("hello", &args, Duration::from_secs(60))
        .await
        .unwrap();
    assert_eq!(out.exit_code, Some(0), "{}", out.stderr);
    assert_eq!(out.stdout, format!("hello {who}\n"));

    // background の tool の親が `<node> <wrapper> nap <args>` で始まる
    let bg = r.start_background("nap", r#"{"ms":4000}"#).await.unwrap();
    let pid: i32 = common::wait_for("tool の pid が出る", Duration::from_secs(30), || {
        let read = r.read_background(&bg.id, 0, 65536).unwrap();
        read.output
            .lines()
            .find_map(|l| l.strip_prefix("pid ").and_then(|v| v.parse().ok()))
    })
    .await;
    let argv = cmdline(parent_pid(pid));
    assert_eq!(argv[0], node.to_string_lossy(), "{argv:?}");
    assert_eq!(argv[1], wrapper.to_string_lossy(), "{argv:?}");
    assert_eq!(argv[2], "nap", "{argv:?}");

    common::wait_until("job が終わる", Duration::from_secs(30), || {
        r.read_background(&bg.id, 0, 65536).unwrap().status["state"] == "exited"
    })
    .await;
    assert!(
        !marker.exists(),
        "npx・npm が呼ばれた: {}",
        fs::read_to_string(&marker).unwrap_or_default()
    );
}
