//! `Runner` が `PreparedToolset` を受け、`<node> <wrapper>` を直に起動する（契約 5 章。#35）。
//! npm・npx を使わない最小の fixture（demo-tools の写しと wrapper）で確かめる。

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

/// 準備済みの dir を手で作る（生成した package と同じ並び。依存は無い）。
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

fn runner(sb: &common::Sandbox, p: PreparedToolset) -> Runner {
    Runner::new(Arc::new(p), sb.root.join("runs"))
}

const LONG: Duration = Duration::from_secs(60);

#[tokio::test]
async fn foreground_runs_node_and_wrapper_directly() {
    let sb = common::Sandbox::new("exec_runner_fg");
    let r = runner(&sb, prepared(&sb));
    assert_eq!(r.key(), "test-key");

    let ok = r.run("hello", r#"{"who":"sam"}"#, LONG).await.unwrap();
    assert_eq!(ok.stdout, "hello sam\n");
    assert_eq!(ok.stderr, "");
    assert_eq!(ok.exit_code, Some(0));
    assert!(!ok.timed_out);

    let ng = r.run("fail", "{}", LONG).await.unwrap();
    assert_eq!(ng.stderr, "boom\n");
    assert_eq!(ng.exit_code, Some(3));

    // 使い方の誤りは wrapper が 2 で返す（形は今のまま）
    let usage = r.run("nope", "{}", LONG).await.unwrap();
    assert_eq!(usage.exit_code, Some(2));
    assert!(usage.stderr.contains("command が無い"), "{}", usage.stderr);
}

#[tokio::test]
async fn foreground_timeout_still_stops_the_group() {
    let sb = common::Sandbox::new("exec_runner_timeout");
    let r = runner(&sb, prepared(&sb));
    let out = r
        .run("nap", r#"{"ms":60000}"#, Duration::from_millis(1500))
        .await
        .unwrap();
    assert!(out.timed_out);
    assert_eq!(out.exit_code, None);
    assert!(out.stdout.contains("started"), "{}", out.stdout);
    let pid: i32 = out
        .stdout
        .lines()
        .find_map(|l| l.strip_prefix("pid "))
        .unwrap()
        .parse()
        .unwrap();
    common::wait_until(
        "tool の process が止まる",
        Duration::from_secs(10),
        || !common::process_alive(pid),
    )
    .await;
}

#[tokio::test]
async fn background_uses_the_same_route() {
    let sb = common::Sandbox::new("exec_runner_bg");
    let r = runner(&sb, prepared(&sb));
    let bg = r.start_background("nap", r#"{"ms":200}"#).await.unwrap();
    assert!(bg.output.starts_with(sb.root.join("runs")));
    let read = common::wait_for("job が終わる", Duration::from_secs(30), || {
        let read = r.read_background(&bg.id, 0, 65536).unwrap();
        (read.status["state"] == "exited").then_some(read)
    })
    .await;
    assert_eq!(read.status["exit_code"], 0);
    assert!(read.output.contains("started"), "{}", read.output);
    assert!(read.output.contains("finished"), "{}", read.output);
}

#[tokio::test]
async fn missing_parts_are_explicit_errors_without_fallback() {
    let sb = common::Sandbox::new("exec_runner_missing");

    let mut p = prepared(&sb);
    p.node = sb.root.join("no-such-node");
    let r = runner(&sb, p);
    let e = r.run("hello", r#"{"who":"x"}"#, LONG).await.unwrap_err();
    assert!(format!("{e:#}").contains("node が無い"), "{e:#}");
    let e = r
        .start_background("hello", r#"{"who":"x"}"#)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("node が無い"), "{e:#}");
    // 起動できない指定では job の dir も作らない
    assert!(!sb.root.join("runs").exists());

    let p = prepared(&sb);
    fs::remove_file(&p.wrapper).unwrap();
    let e = runner(&sb, p)
        .run("hello", r#"{"who":"x"}"#, LONG)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("wrapper が無い"), "{e:#}");

    let mut p = prepared(&sb);
    p.package_root = sb.root.join("no-such-root");
    let e = runner(&sb, p)
        .run("hello", r#"{"who":"x"}"#, LONG)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("package_root が無い"), "{e:#}");

    let mut p = prepared(&sb);
    p.node = PathBuf::from("node");
    let e = runner(&sb, p)
        .run("hello", r#"{"who":"x"}"#, LONG)
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("絶対 path でない"), "{e:#}");
}
