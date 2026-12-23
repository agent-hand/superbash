//! CLI の引数の試験（設計 2 章、docs/toolset-manifest.md 2 章・7 章）。
//! binary を shell を通さずに直接起こす。npm・network は使わない。

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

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
fn help_lists_options_and_notation() {
    let (o, _) = run(&["--help"]);
    assert_eq!(o.status.code(), Some(0));
    let out = text(&o.stdout);
    for want in [
        "--toolset-file",
        "--toolset-version",
        "--only-install",
        "--allow-cmd",
        "--sandbox",
        "--host",
        "--port",
        "owner@repo",
    ] {
        assert!(out.contains(want), "--help に {want} が無い:\n{out}");
    }
    assert!(
        !out.contains("--sha"),
        "CLI に SHA の option は無い:\n{out}"
    );
}

#[test]
fn version_matches_package() {
    let (o, _) = run(&["--version"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(text(&o.stdout).contains(env!("CARGO_PKG_VERSION")));
    assert_eq!(env!("CARGO_PKG_VERSION"), "0.4.2");
}

#[test]
fn invalid_arguments_exit_2_immediately() {
    let cases: &[&[&str]] = &[
        &[],
        &["a", "b"],
        &["t", "--toolset-file", "x.json"],
        &["t", "--toolset-version", "1.0.0"],
        &["--toolset-version", "1.0.0"],
        &["--toolset-version", "", "--toolset-file", "x.json"],
        &["--sandbox", "--only-install", "t"],
        &["--sha", "abc", "t"],
    ];
    for args in cases {
        let (o, d) = run(args);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {}", text(&o.stderr));
        assert!(o.stdout.is_empty(), "{args:?} の stdout が空でない");
        assert!(!o.stderr.is_empty(), "{args:?} の stderr が空");
        assert!(d < Duration::from_secs(5), "{args:?} が即終了しない: {d:?}");
    }
}

/// 2.2 の接合後に成功する事を期待する（今は main.rs の仮の枝で終了 code 1）。
/// 接合後の期待: `--toolset-file` の定義 file から最大の安定版（0.1.1）を選び、
/// `--only-install` で置き場へ入れて終了 code 0。
#[test]
#[ignore = "2.2 の接合後に親が有効化"]
fn toolset_file_succeeds_after_wiring() {
    let (o, _) = run(&[
        "--toolset-file",
        "tests/fixtures/manifest-tools/.superbash.json",
        "--only-install",
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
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
