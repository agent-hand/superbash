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
    assert_eq!(env!("CARGO_PKG_VERSION"), "0.5.0");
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

/// `--toolset-file` の定義 file から version を選び、`--only-install` で使い捨ての prefix へ入れる。
/// 実環境の npm の cache・prefix に触れないよう、環境は引き継がない。`prefix/bin` の名前（昇順）を返す。
fn only_install_from_file(name: &str, extra: &[&str]) -> (Output, Vec<String>) {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    fs::create_dir_all(root.join("home")).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_superbash"))
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("HOME", root.join("home"))
        .env("npm_config_cache", root.join("npm-cache"))
        .env("npm_config_prefix", root.join("prefix"))
        .env("npm_config_userconfig", root.join("home/.npmrc"))
        .env("npm_config_update_notifier", "false")
        .args([
            "--toolset-file",
            "tests/fixtures/manifest-tools/.superbash.json",
            "--only-install",
        ])
        .args(extra)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("binary を起こせない");
    let mut bins: Vec<String> = match fs::read_dir(root.join("prefix/bin")) {
        Ok(rd) => rd
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect(),
        Err(_) => Vec::new(),
    };
    bins.sort();
    (o, bins)
}

#[test]
fn toolset_file_only_install_selects_version() {
    // 省略: 最大の安定版（0.1.1）
    let (o, bins) = only_install_from_file("cli-args-file-default", &[]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    // bin は tool 名（command 名ではない。旧来の生成と同じ）
    assert_eq!(bins, ["alpha", "beta"]);

    // 明示: 0.1.0 は alpha だけ（先頭の v は SemVer の時だけ外す）
    let (o, bins) = only_install_from_file("cli-args-file-010", &["--toolset-version", "v0.1.0"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert_eq!(bins, ["alpha"]);

    // 無い version の明示: 終了 code 1、何も入れない
    let (o, bins) =
        only_install_from_file("cli-args-file-missing", &["--toolset-version", "9.9.9"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o.stderr));
    assert!(text(&o.stderr).contains("9.9.9"), "{}", text(&o.stderr));
    assert!(o.stdout.is_empty());
    assert!(bins.is_empty(), "{bins:?}");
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
