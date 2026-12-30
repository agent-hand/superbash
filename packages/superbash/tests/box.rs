//! busybox 化（作法 5.4）: module のある tool は振り分けの file から動き、module の無い tool は今のまま動く。

mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use common::*;
use superbash::generate::{DISPATCH_PATH, WRAPPER_BIN};
use superbash::prepared::PreparedToolset;

fn box_fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/box-tools")
}

fn generated(sb: &Sandbox) -> PreparedToolset {
    prepared_fixture(sb, &box_fixture())
}

/// 実行 dir の package.json の bin
fn bins(p: &PreparedToolset) -> serde_json::Value {
    let text = std::fs::read_to_string(p.package_root.join("package.json")).unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    v["bin"].clone()
}

fn stdout_json(o: &Output) -> serde_json::Value {
    assert!(
        o.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    serde_json::from_slice(&o.stdout).unwrap()
}

#[test]
fn bin_of_a_module_tool_points_to_the_dispatcher() {
    let sb = Sandbox::new("box-bins");
    let g = generated(&sb);
    assert_eq!(bins(&g)["box-cli"], DISPATCH_PATH);
    assert_eq!(bins(&g)["plain-cli"], "tools/plain-cli/main.js");
    assert_eq!(bins(&g)[WRAPPER_BIN], "wrapper/run.js");
    let d = g.package_root.join(DISPATCH_PATH);
    assert!(d.is_file());
    assert_ne!(d.metadata().unwrap().permissions().mode() & 0o111, 0);
    // 振り分けの file は citty を持たない
    let src = std::fs::read_to_string(d).unwrap();
    assert!(!src.contains("from 'citty'") && !src.contains("import('citty')"));
}

#[test]
fn package_without_module_has_no_dispatcher() {
    let sb = Sandbox::new("box-none");
    let g = prepared_fixture(&sb, &fixture());
    assert!(!g.package_root.join("dispatch").exists());
}

#[test]
fn mcp_mode_wrapper_runs_module_tool_through_dispatcher() {
    let sb = Sandbox::new("box-mcp");
    let pt = generated(&sb);

    let out = sb.wrapper(&pt, None, &["echo", r#"{"tag":"t","word":"--w"}"#]);
    let v = stdout_json(&out);
    assert_eq!(v["via"], "module");
    assert_eq!(
        v["argv"],
        serde_json::json!(["echo", "--tag", "t", "--", "--w"])
    );

    // 終了 code: 使い方の誤りは 2、その他は 1（module の run の返す数）
    let out = sb.wrapper(&pt, None, &["bad", "{}"]);
    assert_eq!(out.status.code(), Some(2));
    let out = sb.wrapper(&pt, None, &["fail", "{}"]);
    assert_eq!(out.status.code(), Some(1));

    // module の無い tool は entry を直に起動する（今のまま）
    let v = stdout_json(&sb.wrapper(&pt, None, &["plain", "{}"]));
    assert_eq!(v["via"], "entry");
    assert_eq!(v["argv"], serde_json::json!(["plain"]));
}

#[test]
fn dispatcher_selects_tool_by_first_argument_and_rejects_unknown() {
    let sb = Sandbox::new("box-first-arg");
    let g = generated(&sb);
    let d = g.package_root.join(DISPATCH_PATH);
    let run = |args: &[&str]| Command::new(&d).args(args).output().unwrap();

    let v = stdout_json(&run(&["box-cli", "echo", "a"]));
    assert_eq!(v["argv"], serde_json::json!(["echo", "a"]));
    // module の無い tool・知らない名前・名前無しは使い方の誤り（2）
    for args in [&["plain-cli"][..], &["nope"], &[]] {
        let out = run(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty());
    }
    // 呼ばれた link の名前では選ばない（第 1 引数だけ）
    let link = sb.root.join("box-cli");
    std::os::unix::fs::symlink(&d, &link).unwrap();
    let out = Command::new(&link).args(["echo", "a"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
}

/// Superbash の経路（wrapper・振り分けの file）では、project の状態の env が欠けても tool には `missing` が渡る
/// （tool が host の既存認証へ fallback する条件＝状態の env が無い、を作らない）。渡された値は書き換えない。
#[test]
fn project_state_is_never_absent_on_the_superbash_route() {
    const STATE: &str = "SUPERBASH_PROJECT_STATE";
    let sb = Sandbox::new("box-state");
    let pt = generated(&sb);

    // wrapper 経由（helper は env を引き継がないので、状態の env は無い）
    let v = stdout_json(&sb.wrapper(&pt, None, &["echo", r#"{"tag":"t","word":"w"}"#]));
    assert_eq!(v["via"], "module");
    assert_eq!(v["projectState"], "missing");

    // 振り分けの file を直に起こしても同じ
    let d = pt.package_root.join(DISPATCH_PATH);
    let out = Command::new(&d)
        .args(["box-cli", "echo", "a"])
        .env_remove(STATE)
        .output()
        .unwrap();
    assert_eq!(stdout_json(&out)["projectState"], "missing");

    // server が渡した値はそのまま届く（wrapper・振り分けの file は上書きしない）
    for state in ["valid", "invalid", "missing"] {
        let out = Command::new(&d)
            .args(["box-cli", "echo", "a"])
            .env(STATE, state)
            .output()
            .unwrap();
        assert_eq!(stdout_json(&out)["projectState"], state);
        let out = Command::new(&pt.node)
            .arg(&pt.wrapper)
            .args(["echo", r#"{"tag":"t","word":"w"}"#])
            .env(STATE, state)
            .current_dir(&sb.root)
            .output()
            .unwrap();
        assert_eq!(stdout_json(&out)["projectState"], state);
    }
}
