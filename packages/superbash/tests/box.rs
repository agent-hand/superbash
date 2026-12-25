//! busybox 化（作法 5.4）: module のある tool は振り分けの file から動き、module の無い tool は今のまま動く。

mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use common::*;
use superbash::cli::AllowCmd;
use superbash::config::ToolConfig;
use superbash::fetch::fetch_toolset;
use superbash::generate::{DISPATCH_PATH, GenerateInput, WRAPPER_BIN, generate};

fn box_fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/box-tools")
}

fn generated(sb: &Sandbox, with_wrapper: bool) -> superbash::generate::Generated {
    let npm = sb.npm();
    let f = fetch_toolset(&npm, box_fixture().to_str().unwrap(), &sb.dir("w")).unwrap();
    let cfg = ToolConfig::load(&f.dir).unwrap();
    generate(
        &npm,
        &GenerateInput {
            toolset_dir: &f.dir,
            name: &f.name,
            version: &f.version,
            config: &cfg,
            allow: &AllowCmd::All,
            with_wrapper,
            root: &sb.dir("root"),
            tool_dirs: &Default::default(),
            toolconfig: None,
            selected: None,
        },
    )
    .unwrap()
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
    let g = generated(&sb, true);
    assert_eq!(g.bins["box-cli"], DISPATCH_PATH);
    assert_eq!(g.bins["plain-cli"], "tools/plain-cli/main.js");
    assert_eq!(g.bins[WRAPPER_BIN], "wrapper/run.js");
    let d = g.package_dir.join(DISPATCH_PATH);
    assert!(d.is_file());
    assert_ne!(d.metadata().unwrap().permissions().mode() & 0o111, 0);
    // 振り分けの file は citty を持たない
    let src = std::fs::read_to_string(d).unwrap();
    assert!(!src.contains("from 'citty'") && !src.contains("import('citty')"));
}

#[test]
fn package_without_module_has_no_dispatcher() {
    let sb = Sandbox::new("box-none");
    let npm = sb.npm();
    let f = fetch_toolset(&npm, fixture().to_str().unwrap(), &sb.dir("w")).unwrap();
    let cfg = ToolConfig::load(&f.dir).unwrap();
    let g = generate(
        &npm,
        &GenerateInput {
            toolset_dir: &f.dir,
            name: &f.name,
            version: &f.version,
            config: &cfg,
            allow: &AllowCmd::All,
            with_wrapper: true,
            root: &sb.dir("root"),
            tool_dirs: &Default::default(),
            toolconfig: None,
            selected: None,
        },
    )
    .unwrap();
    assert!(!g.package_dir.join("dispatch").exists());
}

#[test]
fn mcp_mode_wrapper_runs_module_tool_through_dispatcher() {
    let sb = Sandbox::new("box-mcp");
    let tgz = generated(&sb, true).tarball;

    let out = sb.npx(&tgz, WRAPPER_BIN, &["echo", r#"{"tag":"t","word":"--w"}"#]);
    let v = stdout_json(&out);
    assert_eq!(v["via"], "module");
    assert_eq!(
        v["argv"],
        serde_json::json!(["echo", "--tag", "t", "--", "--w"])
    );

    // 終了 code: 使い方の誤りは 2、その他は 1（module の run の返す数）
    let out = sb.npx(&tgz, WRAPPER_BIN, &["bad", "{}"]);
    assert_eq!(out.status.code(), Some(2));
    let out = sb.npx(&tgz, WRAPPER_BIN, &["fail", "{}"]);
    assert_eq!(out.status.code(), Some(1));

    // module の無い tool は entry を直に起動する（今のまま）
    let v = stdout_json(&sb.npx(&tgz, WRAPPER_BIN, &["plain", "{}"]));
    assert_eq!(v["via"], "entry");
    assert_eq!(v["argv"], serde_json::json!(["plain"]));
}

#[test]
fn dispatcher_selects_tool_by_first_argument_and_rejects_unknown() {
    let sb = Sandbox::new("box-first-arg");
    let g = generated(&sb, true);
    let d = g.package_dir.join(DISPATCH_PATH);
    let run = |args: &[&str]| Command::new(&d).args(args).output().unwrap();

    let v = stdout_json(&run(&["box-cli", "echo", "a"]));
    assert_eq!(v["argv"], serde_json::json!(["echo", "a"]));
    // module の無い tool・知らない名前・名前無しは使い方の誤り（2）
    for args in [&["plain-cli"][..], &["nope"], &[]] {
        let out = run(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty());
    }
}
