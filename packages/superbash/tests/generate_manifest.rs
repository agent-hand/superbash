//! 新記法の生成（docs/toolset-manifest.md 6 章）。正規化した toolconfig を書く事、SHA で固定した tool の
//! 置き場を使う事、選んだ version と SHA が package.json と置き場の key に出る事、置き場の形の検査。
//! 選択・正規化（manifest）と取得（fetch）は通さず、生成の入力を直に組む。

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use common::*;
use serde_json::{Value, json};
use superbash::cli::AllowCmd;
use superbash::config::ToolConfig;
use superbash::generate::{GenerateInput, Generated, SelectedInfo, generate};

fn manifest_tools() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/manifest-tools")
}

/// fixture の 0.1.1 を正規化した形（内部の toolconfig）。
fn toolconfig(beta_entry: &str) -> Value {
    json!({
        "name": "manifest-tools",
        "tools": {
            "alpha": { "entry": "main.js" },
            "beta": { "entry": beta_entry }
        },
        "commands": [
            { "name": "alpha-run", "tool": "alpha", "spec": { "subcommand": "run" } },
            { "name": "beta-show", "tool": "beta", "spec": { "subcommand": "show" } }
        ]
    })
}

fn run_gen(
    sb: &Sandbox,
    tc: &Value,
    dirs: &BTreeMap<String, PathBuf>,
    sel: Option<&SelectedInfo>,
) -> anyhow::Result<Generated> {
    let cfg: ToolConfig = serde_json::from_value(tc.clone())?;
    generate(
        &sb.npm(),
        &GenerateInput {
            toolset_dir: &manifest_tools(),
            name: "manifest-tools",
            version: "1.0.0",
            config: &cfg,
            allow: &AllowCmd::All,
            with_wrapper: true,
            root: &sb.dir("root"),
            tool_dirs: dirs,
            toolconfig: Some(tc),
            selected: sel,
        },
    )
}

fn sel(version: &str, shas: &[(&str, &str)]) -> SelectedInfo {
    SelectedInfo {
        manifest_version: version.into(),
        shas: shas
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    }
}

fn read_json(p: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(p).unwrap()).unwrap()
}

#[test]
fn writes_given_toolconfig_pinned_tool_and_selection() {
    let sb = Sandbox::new("gm-write");
    let pinned = sb.dir("pinned").join("beta");
    fs::create_dir_all(&pinned).unwrap();
    let main = pinned.join("main.js");
    fs::write(&main, "#!/usr/bin/env node\nconsole.log('pinned');\n").unwrap();
    fs::set_permissions(&main, fs::Permissions::from_mode(0o755)).unwrap();
    let dirs = BTreeMap::from([("beta".to_string(), pinned)]);
    let sha = "a".repeat(40);
    let tc = toolconfig("main.js");

    let g = run_gen(&sb, &tc, &dirs, Some(&sel("0.1.1", &[("beta", &sha)]))).unwrap();
    assert!(g.tarball.is_file());
    assert_eq!(
        read_json(&g.package_dir.join(".manifest/toolconfig.json")),
        tc
    );
    ToolConfig::load(&g.package_dir).unwrap();

    let pj = read_json(&g.package_dir.join("package.json"));
    assert_eq!(pj["name"], "manifest-tools");
    assert_eq!(pj["version"], "1.0.0");
    assert_eq!(pj["superbash"]["manifestVersion"], "0.1.1");
    assert_eq!(pj["superbash"]["shas"], json!({ "beta": sha }));

    // beta は固定した置き場、alpha は toolset_dir の物（他の tool へ波及しない）
    let read =
        |t: &str| fs::read_to_string(g.package_dir.join("tools").join(t).join("main.js")).unwrap();
    assert!(read("beta").contains("pinned"));
    assert_eq!(
        read("alpha"),
        fs::read_to_string(manifest_tools().join("tools/alpha/main.js")).unwrap()
    );
    // 元の fixture に旧 toolconfig を作っていない
    assert!(!manifest_tools().join(".manifest").exists());
}

#[test]
fn selection_is_part_of_the_key_dir() {
    let sb = Sandbox::new("gm-key");
    let none = BTreeMap::new();
    let tc = toolconfig("main.js");
    let a = run_gen(&sb, &tc, &none, Some(&sel("0.1.1", &[]))).unwrap();
    let a2 = run_gen(&sb, &tc, &none, Some(&sel("0.1.1", &[]))).unwrap();
    let b = run_gen(&sb, &tc, &none, Some(&sel("0.2.0-rc.1", &[]))).unwrap();
    let c = run_gen(
        &sb,
        &tc,
        &none,
        Some(&sel("0.1.1", &[("beta", &"b".repeat(40))])),
    )
    .unwrap();
    assert_eq!(a.package_dir, a2.package_dir);
    assert_ne!(a.package_dir, b.package_dir);
    assert_ne!(a.package_dir, c.package_dir);
    assert!(a.tarball.is_file() && b.tarball.is_file() && c.tarball.is_file());
}

#[test]
fn rejects_entry_outside_tool_dir_and_symlinked_tool_dir() {
    let sb = Sandbox::new("gm-reject");
    let none = BTreeMap::new();
    let s = sel("0.1.1", &[]);

    // entry が tools/beta/ の外へ解ける
    let e = run_gen(&sb, &toolconfig("../alpha/main.js"), &none, Some(&s)).unwrap_err();
    assert!(format!("{e:#}").contains("beta"), "{e:#}");
    // entry が無い
    assert!(run_gen(&sb, &toolconfig("nope.js"), &none, Some(&s)).is_err());

    // tool の置き場が symlink
    let link = sb.dir("links").join("beta");
    std::os::unix::fs::symlink(manifest_tools().join("tools/beta"), &link).unwrap();
    let dirs = BTreeMap::from([("beta".to_string(), link)]);
    assert!(run_gen(&sb, &toolconfig("main.js"), &dirs, Some(&s)).is_err());

    // 失敗では置き場に key の dir を残さない（作業 dir も消える）
    let left: Vec<_> = fs::read_dir(sb.dir("root"))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert!(left.is_empty(), "{left:?}");
}
