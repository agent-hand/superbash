mod common;

use common::*;
use superbash::cli::AllowCmd;
use superbash::config::ToolConfig;
use superbash::generate::{GenerateInput, WRAPPER_BIN, generate_exec_dir};

fn gen_bins(name: &str, allow: AllowCmd) -> Vec<String> {
    let sb = Sandbox::new(name);
    let dir = fixture();
    let cfg = ToolConfig::load(&dir).unwrap();
    let g = generate_exec_dir(
        &sb.npm(),
        &GenerateInput {
            toolset_dir: &dir,
            name: "example-tools",
            version: "1.2.0",
            config: &cfg,
            allow: &allow,
            root: &sb.dir("root"),
            tool_dirs: &Default::default(),
            toolconfig: None,
            selected: None,
        },
    )
    .unwrap();
    assert!(g.wrapper.is_file());
    let pj: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(g.package_root.join("package.json")).unwrap(),
    )
    .unwrap();
    let bin = pj["bin"].as_object().unwrap();
    // bin の指す file は実在し、tools は bin に出た物だけ写る
    for p in bin.values() {
        assert!(g.package_root.join(p.as_str().unwrap()).is_file(), "{p}");
    }
    assert!(g.package_root.join(".manifest/toolconfig.json").is_file());
    bin.keys().cloned().collect()
}

#[test]
fn allow_cmd_all_lists_every_tool_bin_and_wrapper() {
    assert_eq!(
        gen_bins("allow-all", AllowCmd::All),
        ["count-cli", "lint-cli", WRAPPER_BIN]
    );
}

#[test]
fn allow_cmd_list_limits_bins() {
    // lint と lint-list は同じ tool なので bin は 1 つ
    assert_eq!(
        gen_bins("allow-some", AllowCmd::parse(Some("lint,lint-list"))),
        ["lint-cli", WRAPPER_BIN]
    );
    assert_eq!(
        gen_bins("allow-count", AllowCmd::parse(Some("count"))),
        ["count-cli", WRAPPER_BIN]
    );
}

#[test]
fn allow_cmd_empty_has_no_command_bins() {
    assert_eq!(
        gen_bins("allow-none", AllowCmd::parse(Some(""))),
        [WRAPPER_BIN]
    );
}

#[test]
fn dependencies_are_copied_from_toolset_package_json() {
    let sb = Sandbox::new("deps");
    let npm = sb.npm();
    let ts = sb.root.join("ts");
    copy_dir(&fixture(), &ts);
    std::fs::write(
        ts.join("package.json"),
        r#"{"name":"example-tools","version":"1.2.0","dependencies":{"left-pad":"1.3.0"},"devDependencies":{"x":"1"}}"#,
    )
    .unwrap();
    let cfg = ToolConfig::load(&ts).unwrap();
    let g = generate_exec_dir(
        &npm,
        &GenerateInput {
            toolset_dir: &ts,
            name: "example-tools",
            version: "1.2.0",
            config: &cfg,
            allow: &AllowCmd::All,
            root: &sb.dir("root"),
            tool_dirs: &Default::default(),
            toolconfig: None,
            selected: None,
        },
    )
    .unwrap();
    let pj: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(g.package_root.join("package.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(pj["dependencies"]["left-pad"], "1.3.0");
    assert!(pj.get("devDependencies").is_none());
}
