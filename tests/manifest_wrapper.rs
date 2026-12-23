//! `.superbash.json` を選択・正規化した内部の toolconfig を、既存の生成と wrapper がそのまま読める事（#26 項番 4）。
//! 取得（fetch）は通さず、統合 fixture（tests/fixtures/manifest-tools）を toolset_dir に直に渡す。

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::*;
use serde_json::Value;
use superbash::cli::AllowCmd;
use superbash::config::ToolConfig;
use superbash::generate::{GenerateInput, Generated, SelectedInfo, WRAPPER_BIN, generate};
use superbash::manifest::{MANIFEST_PATH, ManifestError, Selected, select};

fn manifest_tools() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/manifest-tools")
}

fn text() -> String {
    fs::read_to_string(manifest_tools().join(MANIFEST_PATH)).unwrap()
}

fn build(sb: &Sandbox, version: Option<&str>) -> (Selected, Generated) {
    let sel = select(&text(), "manifest-tools", version).unwrap();
    let info = SelectedInfo {
        manifest_version: sel.version.clone(),
        shas: sel.shas.clone(),
    };
    let dir = manifest_tools();
    let g = generate(
        &sb.npm(),
        &GenerateInput {
            toolset_dir: &dir,
            name: "manifest-tools",
            version: "1.0.0",
            config: &sel.config,
            allow: &AllowCmd::All,
            with_wrapper: true,
            root: &sb.dir("root"),
            tool_dirs: &Default::default(),
            toolconfig: Some(&sel.toolconfig),
            selected: Some(&info),
        },
    )
    .unwrap();
    (sel, g)
}

fn run(sb: &Sandbox, tgz: &Path, name: &str, args: &str) -> (Vec<String>, std::process::Output) {
    let out = sb.npx(tgz, WRAPPER_BIN, &[name, args]);
    let argv = std::str::from_utf8(&out.stdout)
        .ok()
        .and_then(|s| serde_json::from_str(s.trim()).ok())
        .unwrap_or_default();
    (argv, out)
}

#[test]
fn default_version_is_generated_and_read_by_existing_wrapper() {
    let sb = Sandbox::new("mw-default");
    let (sel, g) = build(&sb, None);
    // 省略は安定版の最大（0.2.0-rc.1・nightly は選ばない）
    assert_eq!(sel.version, "0.1.1");
    assert!(sel.shas.is_empty());

    // 生成 package の内部 manifest は正規化した物そのままで、旧の読み込みと検査を通る
    let written: Value = serde_json::from_str(
        &fs::read_to_string(g.package_dir.join(".manifest/toolconfig.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(written, sel.toolconfig);
    let loaded = ToolConfig::load(&g.package_dir).unwrap();
    assert_eq!(
        serde_json::to_string(&loaded).unwrap(),
        serde_json::to_string(&sel.config).unwrap()
    );
    assert_eq!(loaded.commands.len(), 2);
    for c in &loaded.commands {
        assert!(c.tool.is_some(), "{}: tool が補われていない", c.name);
    }

    // wrapper は spec.in から argv を組む（旧と同じ規則）
    let (argv, out) = run(
        &sb,
        &g.tarball,
        "alpha-run",
        r#"{"fast":true,"target":"x"}"#,
    );
    assert_eq!(
        argv,
        ["run", "--fast", "--", "x"],
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let (argv, _) = run(&sb, &g.tarball, "alpha-run", "{}");
    assert_eq!(argv, ["run"]);
    let (argv, out) = run(&sb, &g.tarball, "beta-show", r#"{"item":"i"}"#);
    assert_eq!(
        (
            argv.first().map(String::as_str),
            argv.last().map(String::as_str)
        ),
        (Some("show"), Some("i")),
        "{argv:?} {}",
        String::from_utf8_lossy(&out.stderr)
    );
    // 必須の positional が無い・選んだ版に無い command は usage の誤り
    for (name, args) in [
        ("beta-show", "{}"),
        ("alpha-list", "{}"),
        ("beta-nightly-only", "{}"),
    ] {
        let (_, out) = run(&sb, &g.tarball, name, args);
        assert_eq!(out.status.code(), Some(2), "{name} {args}");
    }
    // 元の fixture を書き換えていない
    assert!(!manifest_tools().join(".manifest").exists());
}

#[test]
fn explicit_version_changes_what_the_wrapper_accepts() {
    let sb = Sandbox::new("mw-explicit");
    // v 付きの明示は 0.1.0 に当たる。0.1.0 は alpha だけで --fast も無い
    let (sel, g) = build(&sb, Some("v0.1.0"));
    assert_eq!(sel.version, "0.1.0");
    assert_eq!(sel.config.tools.keys().collect::<Vec<_>>(), ["alpha"]);
    let (argv, _) = run(&sb, &g.tarball, "alpha-run", r#"{"target":"x"}"#);
    assert_eq!(argv, ["run", "--", "x"]);
    for (name, args) in [
        ("alpha-run", r#"{"fast":true}"#),
        ("beta-show", r#"{"item":"i"}"#),
    ] {
        let (_, out) = run(&sb, &g.tarball, name, args);
        assert_eq!(out.status.code(), Some(2), "{name} {args}");
    }

    // 非 SemVer は明示した時だけ
    let (sel, g) = build(&sb, Some("nightly"));
    assert_eq!(sel.version, "nightly");
    let (argv, _) = run(&sb, &g.tarball, "beta-nightly-only", "{}");
    assert_eq!(argv, ["nightly"]);
}

#[test]
fn select_keeps_definition_order_and_reports_code() {
    // options は定義の順のまま Value に入る（wrapper の argv の順になる）
    let text = r#"[{"version":"1.0.0","toolset":[{"name":"t","entry":"main.js","sha":"ABCDEF0123456789ABCDEF0123456789ABCDEF01","commands":[{"name":"c","spec":{"subcommand":"c","in":{"options":{"zeta":{"flag":"--zeta","type":"boolean"},"alpha":{"flag":"--alpha","type":"boolean"}}}}}]}]}]"#;
    let sel = select(text, "pkg", None).unwrap();
    let via_value = serde_json::to_string(&sel.toolconfig).unwrap();
    assert_eq!(via_value, serde_json::to_string(&sel.config).unwrap());
    assert!(
        via_value.find("zeta").unwrap() < via_value.find("alpha").unwrap(),
        "{via_value}"
    );
    assert_eq!(sel.toolconfig["name"], "pkg");
    assert_eq!(sel.toolconfig["commands"][0]["tool"], "t");
    // sha は内部の toolconfig に入れず、小文字にして別に渡す
    assert!(!via_value.contains("sha"), "{via_value}");
    assert_eq!(
        sel.shas.get("t").map(String::as_str),
        Some("abcdef0123456789abcdef0123456789abcdef01")
    );

    // 失敗は ManifestError で、code を取り出せる
    for (version, code) in [
        (Some("9.9.9"), "version-not-found"),
        (Some("v"), "version-not-found"),
    ] {
        let e = select(&self::text(), "manifest-tools", version).unwrap_err();
        let m = e.downcast_ref::<ManifestError>().expect("ManifestError");
        assert_eq!(m.code.as_str(), code, "{version:?}: {e:#}");
    }
    let e = select("[]", "x", None).unwrap_err();
    assert_eq!(
        e.downcast_ref::<ManifestError>().unwrap().code.as_str(),
        "empty-manifest"
    );
}
